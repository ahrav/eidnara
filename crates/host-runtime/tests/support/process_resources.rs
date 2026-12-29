//! R13).
//!
//! Counts open file descriptors, mapped memory regions, threads, and RSS for
//! one pid through one interface. Linux reads `/proc/<pid>/fd`,
//! `/proc/<pid>/maps`, and `/proc/<pid>/task`; macOS uses the public
//! `libproc` selectors `PROC_PIDLISTFDS`, `PROC_PIDREGIONINFO`, and
//! `PROC_PIDLISTTHREADS`. Short, unsupported, or permission-denied
//! observations FAIL with a bounded error naming only the counter kind —
//! a counter is never silently dropped (R13). Errors carry no paths,
//! addresses, or provider data (R17).
//!
//! Linux self-observation includes the enumeration descriptor; its constant bias does not affect deltas or envelope comparisons.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceCounts {
    pub fds: u64,
    pub mapped_regions: u64,
    pub threads: u64,
    pub rss_bytes: u64,
}

impl ResourceCounts {
    /// Counter kind/value pairs for uniform envelope comparisons.
    pub fn counters(&self) -> [(&'static str, u64); 4] {
        [
            ("fds", self.fds),
            ("mapped_regions", self.mapped_regions),
            ("threads", self.threads),
            ("rss_bytes", self.rss_bytes),
        ]
    }
}

#[derive(Clone, Copy)]
pub struct ObserveError {
    counter: &'static str,
}

impl fmt::Debug for ObserveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ObserveError({})", self.counter)
    }
}

impl fmt::Display for ObserveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "process resource observation failed for counter {}",
            self.counter
        )
    }
}

impl std::error::Error for ObserveError {}

fn fail(counter: &'static str) -> ObserveError {
    ObserveError { counter }
}

/// Observes all counters for `pid`, failing the whole observation if
/// any single counter cannot be read exactly.
pub fn observe(pid: u32) -> Result<ResourceCounts, ObserveError> {
    Ok(ResourceCounts {
        fds: count_fds(pid)?,
        mapped_regions: count_mapped_regions(pid)?,
        threads: count_threads(pid)?,
        rss_bytes: resident_bytes(pid)?,
    })
}

const POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(25);

/// As many short-lived threads as one cycle of a test on this runtime can hold at once. For the
/// crash cycle: the victim's and the probe's host endpoints, the probe's client bridge, and one
/// spare for a thread a failed connect attempt leaves exiting. A later test whose cycle holds more
/// finds out when its envelope fails once, with mapped regions above the baseline and threads equal.
const CYCLE_THREADS: usize = 4;

/// Task completion can wake a serial caller before its blocking worker becomes idle.
/// A single blocking worker queues the next operation instead of expanding the resource baseline.
/// Tokio's default retires an idle blocking worker after 10 s, the callers' wait budget, which
/// would lower the thread count against the baseline; this runtime keeps its worker.
pub fn serial_blocking_runtime() -> tokio::runtime::Runtime {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let threads = std::sync::Arc::new(AtomicUsize::new(0));
    let created = threads.clone();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(1)
        .thread_keep_alive(std::time::Duration::MAX)
        .thread_name_fn(move || {
            created.fetch_add(1, Ordering::SeqCst);
            "tokio-rt-worker".to_owned()
        })
        .enable_all()
        .build()
        .expect("resource test runtime");
    let (started, running) = std::sync::mpsc::sync_channel(1);
    let (release, held) = std::sync::mpsc::channel::<()>();
    let first = runtime.spawn_blocking(move || {
        started.send(()).unwrap();
        let _ = held.recv();
    });
    // The pool starts its tasks in order and the two worker loops are queued ahead of this task,
    // so it starts only once all three runtime threads run; the warm-up below never precedes them.
    running
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("blocking worker starts");
    let next = runtime.spawn_blocking(|| {});
    drop(release);
    runtime.block_on(first).expect("held worker joins");
    runtime.block_on(next).expect("queued operation joins");
    assert_eq!(
        threads.load(Ordering::SeqCst),
        3,
        "resource tests require two async workers and one blocking worker"
    );
    // glibc reuses the stacks (within its stack-cache size) and the malloc arenas of exited threads
    // for later threads instead of unmapping them, so a cycle holding more threads at once than any
    // before the baseline can add mappings that no wait removes. Holding that many first puts the
    // peak into the baseline.
    hold_threads_at_once(CYCLE_THREADS);
    runtime
}

/// Keeps `count` allocating threads alive at once; each spawns and joins the next, so a failed
/// spawn panics through every join instead of leaving a thread waiting.
fn hold_threads_at_once(count: usize) {
    if count > 0 {
        std::thread::spawn(move || {
            std::hint::black_box(vec![0u8; 64]);
            hold_threads_at_once(count - 1);
        })
        .join()
        .expect("held thread joins");
    }
}

/// Waits for `future` on the calling thread, with no runtime thread behind the wait. A test that
/// shares its process with other resource tests takes their common permit this way before it
/// builds `serial_blocking_runtime`, so that runtime's threads and warm-up never start inside
/// another test's measured window.
pub fn wait_on_calling_thread<F: std::future::Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("current-thread runtime")
        .block_on(future)
}

/// Returns a baseline for `pid` once three consecutive samples are identical.
/// Requiring three matching samples rejects counters still changing between
/// polls.
///
/// Uses Tokio sleep to avoid blocking a runtime worker thread while polling.
pub async fn stabilize(pid: u32, within: std::time::Duration) -> ResourceCounts {
    let deadline = std::time::Instant::now() + within;
    let mut previous = None;
    let mut repeats = 0;
    loop {
        let counts = observe(pid).expect("observe process resources");
        if previous == Some(counts) {
            repeats += 1;
            if repeats == 2 {
                return counts;
            }
        } else {
            previous = Some(counts);
            repeats = 0;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "resource counters did not stabilize"
        );
        tokio::time::sleep(POLL_INTERVAL).await;
    }
}

/// Descriptors, regions, and threads must equal `baseline`; RSS may exceed
/// `baseline.rss_bytes` by at most `rss_tolerance` bytes.
///
///
/// `context` names the caller's iteration so a ratcheting leak reports which
/// cycle exceeded the envelope rather than only that one did.
///
/// Uses Tokio sleep to avoid blocking a runtime worker thread while polling.
pub async fn await_envelope(
    pid: u32,
    baseline: ResourceCounts,
    rss_tolerance: u64,
    within: std::time::Duration,
    context: &str,
) {
    let deadline = std::time::Instant::now() + within;
    loop {
        let counts = observe(pid).expect("observe process resources");
        if counts.fds == baseline.fds
            && counts.mapped_regions == baseline.mapped_regions
            && counts.threads == baseline.threads
            && counts.rss_bytes <= baseline.rss_bytes.saturating_add(rss_tolerance)
        {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "{context}: resources did not return to envelope: \
             baseline={baseline:?} actual={counts:?}"
        );
        tokio::time::sleep(POLL_INTERVAL).await;
    }
}

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------

#[cfg(target_os = "linux")]
fn count_dir_entries(path: &str, counter: &'static str) -> Result<u64, ObserveError> {
    let entries = std::fs::read_dir(path).map_err(|_| fail(counter))?;
    let mut count = 0u64;
    for entry in entries {
        entry.map_err(|_| fail(counter))?;
        count += 1;
    }
    Ok(count)
}

#[cfg(target_os = "linux")]
fn count_fds(pid: u32) -> Result<u64, ObserveError> {
    count_dir_entries(&format!("/proc/{pid}/fd"), "fds")
}

#[cfg(target_os = "linux")]
fn count_mapped_regions(pid: u32) -> Result<u64, ObserveError> {
    let maps =
        std::fs::read_to_string(format!("/proc/{pid}/maps")).map_err(|_| fail("mapped_regions"))?;
    let count = maps.lines().filter(|line| !line.is_empty()).count();
    u64::try_from(count).map_err(|_| fail("mapped_regions"))
}

#[cfg(target_os = "linux")]
fn count_threads(pid: u32) -> Result<u64, ObserveError> {
    count_dir_entries(&format!("/proc/{pid}/task"), "threads")
}

#[cfg(target_os = "linux")]
fn resident_bytes(pid: u32) -> Result<u64, ObserveError> {
    let status =
        std::fs::read_to_string(format!("/proc/{pid}/status")).map_err(|_| fail("rss_bytes"))?;
    let kib = status
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))
        .and_then(|value| value.split_whitespace().next())
        .and_then(|value| value.parse::<u64>().ok())
        .ok_or_else(|| fail("rss_bytes"))?;
    kib.checked_mul(1024).ok_or_else(|| fail("rss_bytes"))
}

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------

#[cfg(target_os = "macos")]
mod libproc {
    use std::ffi::c_void;
    use std::os::raw::c_int;

    /// XNU declares the `proc_pidinfo` selectors in `bsd/sys/proc_info.h`.
    pub const PROC_PIDLISTFDS: c_int = 1;
    pub const PROC_PIDLISTTHREADS: c_int = 6;
    pub const PROC_PIDREGIONINFO: c_int = 7;
    pub const PROC_PIDTASKINFO: c_int = 4;

    /// `proc_info.h` declares `struct proc_fdinfo`.
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct ProcFdInfo {
        pub proc_fd: i32,
        pub proc_fdtype: u32,
    }

    /// `proc_info.h` declares `struct proc_regioninfo`.
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct ProcRegionInfo {
        pub pri_protection: u32,
        pub pri_max_protection: u32,
        pub pri_inheritance: u32,
        pub pri_flags: u32,
        pub pri_offset: u64,
        pub pri_behavior: u32,
        pub pri_user_wired_count: u32,
        pub pri_user_tag: u32,
        pub pri_pages_resident: u32,
        pub pri_pages_shared_now_private: u32,
        pub pri_pages_swapped_out: u32,
        pub pri_pages_dirtied: u32,
        pub pri_ref_count: u32,
        pub pri_shadow_depth: u32,
        pub pri_share_mode: u32,
        pub pri_private_pages_resident: u32,
        pub pri_shared_pages_resident: u32,
        pub pri_obj_id: u32,
        pub pri_depth: u32,
        pub pri_address: u64,
        pub pri_size: u64,
    }

    #[repr(C)]
    pub struct ProcTaskInfo {
        pub virtual_size: u64,
        pub resident_size: u64,
        pub total_user: u64,
        pub total_system: u64,
        pub threads_user: u64,
        pub threads_system: u64,
        pub policy: i32,
        pub faults: i32,
        pub pageins: i32,
        pub cow_faults: i32,
        pub messages_sent: i32,
        pub messages_received: i32,
        pub syscalls_mach: i32,
        pub syscalls_unix: i32,
        pub context_switches: i32,
        pub thread_count: i32,
        pub running_threads: i32,
        pub priority: i32,
    }

    extern "C" {
        /// `proc_pidinfo` is a public `libproc.h` entry point that the `libc` crate does not expose.
        pub fn proc_pidinfo(
            pid: c_int,
            flavor: c_int,
            arg: u64,
            buffer: *mut c_void,
            buffersize: c_int,
        ) -> c_int;
    }
}

/// `LIST_ENTRY_HINT` sets the fallback initial capacity; the growth loop establishes completeness.
/// `LIST_ENTRY_HINT` sets the fallback initial capacity; the growth loop establishes completeness.
#[cfg(target_os = "macos")]
const LIST_ENTRY_HINT: usize = 64;

/// The loop grows the buffer until `returned < capacity`, which proves the list was not truncated.
/// Non-multiple results fail instead of dropping entries.
#[cfg(target_os = "macos")]
fn count_list_entries(
    pid: u32,
    flavor: std::os::raw::c_int,
    entry_size: usize,
    counter: &'static str,
) -> Result<u64, ObserveError> {
    use libproc::proc_pidinfo;
    let pid = i32::try_from(pid).map_err(|_| fail(counter))?;
    // A NULL buffer is a size query only for `PROC_PIDLISTFDS`.
    // `PROC_PIDLISTTHREADS` returns `ENOMEM` when `buffersize < size`.
    // A nonpositive probe uses the fallback hint; the subsequent sized call determines whether the observation succeeds.
    let probed = unsafe { proc_pidinfo(pid, flavor, 0, std::ptr::null_mut(), 0) };
    let hint = if probed > 0 {
        probed as usize
    } else {
        LIST_ENTRY_HINT.saturating_mul(entry_size)
    };
    let mut capacity = hint.saturating_add(16 * entry_size);
    for _ in 0..8 {
        let buffer_size = std::os::raw::c_int::try_from(capacity).map_err(|_| fail(counter))?;
        let mut buffer = vec![0u8; capacity];
        let returned =
            unsafe { proc_pidinfo(pid, flavor, 0, buffer.as_mut_ptr().cast(), buffer_size) };
        if returned <= 0 {
            return Err(fail(counter));
        }
        let returned = returned as usize;
        if returned % entry_size != 0 {
            return Err(fail(counter));
        }
        if returned < capacity {
            return u64::try_from(returned / entry_size).map_err(|_| fail(counter));
        }
        // The list may be truncated when the result exactly fills the buffer.
        capacity = capacity.saturating_mul(2);
    }
    Err(fail(counter))
}

#[cfg(target_os = "macos")]
fn count_fds(pid: u32) -> Result<u64, ObserveError> {
    count_list_entries(
        pid,
        libproc::PROC_PIDLISTFDS,
        std::mem::size_of::<libproc::ProcFdInfo>(),
        "fds",
    )
}

#[cfg(target_os = "macos")]
fn count_threads(pid: u32) -> Result<u64, ObserveError> {
    // PROC_PIDLISTTHREADS returns one uint64_t thread id per thread.
    count_list_entries(
        pid,
        libproc::PROC_PIDLISTTHREADS,
        std::mem::size_of::<u64>(),
        "threads",
    )
}

#[cfg(target_os = "macos")]
fn count_mapped_regions(pid: u32) -> Result<u64, ObserveError> {
    use libproc::{PROC_PIDREGIONINFO, ProcRegionInfo, proc_pidinfo};
    let counter = "mapped_regions";
    let pid = i32::try_from(pid).map_err(|_| fail(counter))?;
    let size = std::mem::size_of::<ProcRegionInfo>();
    let buffer_size = std::os::raw::c_int::try_from(size).map_err(|_| fail(counter))?;
    let mut address = 0u64;
    let mut count = 0u64;
    for _ in 0..1_000_000u32 {
        let mut info: ProcRegionInfo = unsafe { std::mem::zeroed() };
        let returned = unsafe {
            proc_pidinfo(
                pid,
                PROC_PIDREGIONINFO,
                address,
                (&mut info as *mut ProcRegionInfo).cast(),
                buffer_size,
            )
        };
        if returned <= 0 {
            return if count > 0 {
                Ok(count)
            } else {
                Err(fail(counter))
            };
        }
        if (returned as usize) < size {
            return Err(fail(counter));
        }
        count += 1;
        let next = info
            .pri_address
            .checked_add(info.pri_size)
            .ok_or_else(|| fail(counter))?;
        if next <= address {
            // A non-advancing address can query the same region repeatedly.
            return Err(fail(counter));
        }
        address = next;
    }
    Err(fail(counter))
}

#[cfg(target_os = "macos")]
fn resident_bytes(pid: u32) -> Result<u64, ObserveError> {
    use libproc::{PROC_PIDTASKINFO, ProcTaskInfo, proc_pidinfo};
    let counter = "rss_bytes";
    let pid = i32::try_from(pid).map_err(|_| fail(counter))?;
    let size = std::mem::size_of::<ProcTaskInfo>();
    let mut info = std::mem::MaybeUninit::<ProcTaskInfo>::uninit();
    let returned = unsafe {
        proc_pidinfo(
            pid,
            PROC_PIDTASKINFO,
            0,
            info.as_mut_ptr().cast(),
            i32::try_from(size).map_err(|_| fail(counter))?,
        )
    };
    if returned as usize != size {
        return Err(fail(counter));
    }
    Ok(unsafe { info.assume_init() }.resident_size)
}

// ---------------------------------------------------------------------------
// Other platforms: unsupported observations fail, never silently zero.
// ---------------------------------------------------------------------------

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn count_fds(_pid: u32) -> Result<u64, ObserveError> {
    Err(fail("fds"))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn count_mapped_regions(_pid: u32) -> Result<u64, ObserveError> {
    Err(fail("mapped_regions"))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn count_threads(_pid: u32) -> Result<u64, ObserveError> {
    Err(fail("threads"))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn resident_bytes(_pid: u32) -> Result<u64, ObserveError> {
    Err(fail("rss_bytes"))
}
