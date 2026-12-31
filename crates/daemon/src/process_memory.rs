#![cfg_attr(not(all(target_os = "linux", target_env = "gnu")), allow(dead_code))]

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use serde_json::{Value, json};

/// One glibc malloc arena for each SQLite connection the default route holds open: the memory
/// store's, the kernel store's writer, and its two readers.
pub const C_HEAP_ARENAS: usize = 4;
/// The size of one glibc arena heap.
pub const C_HEAP_RELEASE_THRESHOLD_BYTES: u64 = 64 * 1024 * 1024;
/// The host probes health every 50 ms while a component starts and every 30 s afterwards.
/// One second between checks keeps every steady probe and one in twenty of the startup probes.
const HEALTH_CHECK_SPACING: std::time::Duration = std::time::Duration::from_secs(1);

static ARENA_LIMIT_SET: AtomicBool = AtomicBool::new(false);
static RELEASING: AtomicBool = AtomicBool::new(false);
static RELEASES: Releases = Releases {
    resident_floor: AtomicU64::new(0),
    free_floor: AtomicU64::new(0),
    count: AtomicU64::new(0),
    resident_drop_bytes: AtomicU64::new(0),
};

/// The floors a release is judged against and the totals the status reports.
#[derive(Default)]
struct Releases {
    resident_floor: AtomicU64,
    free_floor: AtomicU64,
    count: AtomicU64,
    resident_drop_bytes: AtomicU64,
}

/// Freed C-heap bytes, where glibc reports them, and anonymous resident bytes at one instant.
#[derive(Debug, Clone, Copy)]
struct HeapReading {
    free_bytes: Option<u64>,
    resident_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CHeap {
    pub in_use_bytes: u64,
    pub free_bytes: u64,
    pub mmapped_bytes: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProcessMemory {
    pub rss_anon_bytes: Option<u64>,
    pub rss_file_bytes: Option<u64>,
    pub rss_shmem_bytes: Option<u64>,
    pub threads: Option<u64>,
    pub c_heap: Option<CHeap>,
}

impl ProcessMemory {
    pub fn sample() -> Self {
        let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        Self {
            rss_anon_bytes: status_field(&status, "RssAnon").map(kib),
            rss_file_bytes: status_field(&status, "RssFile").map(kib),
            rss_shmem_bytes: status_field(&status, "RssShmem").map(kib),
            threads: status_field(&status, "Threads"),
            c_heap: c_heap(),
        }
    }

    fn heap_reading(&self) -> Option<HeapReading> {
        Some(HeapReading {
            free_bytes: self.c_heap.map(|heap| heap.free_bytes),
            resident_bytes: self.rss_anon_bytes?,
        })
    }

    pub fn to_json(&self) -> Value {
        let releases = RELEASES.count.load(Ordering::Acquire);
        let resident_drop_bytes = RELEASES.resident_drop_bytes.load(Ordering::Relaxed);
        json!({
            "rss_anon_bytes": self.rss_anon_bytes,
            "rss_file_bytes": self.rss_file_bytes,
            "rss_shmem_bytes": self.rss_shmem_bytes,
            "threads": self.threads,
            "c_heap": self.c_heap.map(|heap| json!({
                "in_use_bytes": heap.in_use_bytes,
                "free_bytes": heap.free_bytes,
                "mmapped_bytes": heap.mmapped_bytes,
            })),
            "c_heap_arena_limit": ARENA_LIMIT_SET.load(Ordering::Relaxed).then_some(C_HEAP_ARENAS),
            "c_heap_releases": releases,
            "c_heap_release_resident_drop_bytes": resident_drop_bytes,
        })
    }
}

fn kib(value: u64) -> u64 {
    value.saturating_mul(1024)
}

fn status_field(status: &str, name: &str) -> Option<u64> {
    status
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn c_heap() -> Option<CHeap> {
    type Mallinfo2 = unsafe extern "C" fn() -> libc::mallinfo2;
    static MALLINFO2: std::sync::OnceLock<Option<Mallinfo2>> = std::sync::OnceLock::new();
    let mallinfo2 = (*MALLINFO2.get_or_init(|| {
        // SAFETY: `dlsym` reads the NUL-terminated name and returns null when no loaded object exports it.
        #[allow(unsafe_code)]
        let symbol = unsafe { libc::dlsym(libc::RTLD_DEFAULT, c"mallinfo2".as_ptr()) };
        if symbol.is_null() {
            return None;
        }
        // SAFETY: a non-null `mallinfo2` symbol is glibc's `struct mallinfo2 mallinfo2(void)`.
        #[allow(unsafe_code)]
        let function = unsafe { std::mem::transmute::<*mut libc::c_void, Mallinfo2>(symbol) };
        Some(function)
    }))?;
    // SAFETY: `mallinfo2` takes no arguments and returns its totals by value.
    #[allow(unsafe_code)]
    let info = unsafe { mallinfo2() };
    Some(CHeap {
        in_use_bytes: info.uordblks as u64,
        free_bytes: info.fordblks as u64,
        mmapped_bytes: info.hblkhd as u64,
    })
}

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
fn c_heap() -> Option<CHeap> {
    None
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub fn limit_c_heap_arenas() {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let variable =
        |name: &str| std::env::var_os(name).map(|value| value.to_string_lossy().into_owned());
    let operator_set = arena_limit_is_operator_set(
        variable("MALLOC_ARENA_MAX").as_deref(),
        variable("GLIBC_TUNABLES").as_deref(),
    );
    if status_field(&status, "Threads") != Some(1) || operator_set {
        return;
    }
    // SAFETY: `mallopt` takes two integers, and the `Threads` count read above is 1, so no thread reads the limit during the write.
    #[allow(unsafe_code)]
    let set = unsafe { libc::mallopt(libc::M_ARENA_MAX, C_HEAP_ARENAS as libc::c_int) == 1 };
    ARENA_LIMIT_SET.store(set, Ordering::Relaxed);
}

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
pub fn limit_c_heap_arenas() {}

fn arena_limit_is_operator_set(
    malloc_arena_max: Option<&str>,
    glibc_tunables: Option<&str>,
) -> bool {
    let sets_arena_max = |tunable: &str| {
        tunable
            .split_once('=')
            .is_some_and(|(name, value)| name == "glibc.malloc.arena_max" && !value.is_empty())
    };
    malloc_arena_max.is_some_and(|value| !value.is_empty())
        || glibc_tunables.is_some_and(|tunables| tunables.split(':').any(sets_arena_max))
}

/// An allocator that writes zeros over a block before it gives the block back to `A`.
///
/// A window's text stands in the process only while a value holds it: what the daemon drops (a pass's request, a
/// session's kept window at the route's end, a listed tool's result behind the fold) would otherwise stay readable
/// in freed memory until other work wrote over it, and a core record of the process would take it. A reallocation
/// is an allocation, a copy and a cleared free, since `A` may move the block and leave the old bytes behind.
pub struct ClearOnFree<A>(pub A);

/// A block of this size or more is cleared by giving its whole pages back to the kernel, and is written over at its
/// two ends alone: zeros written over a large block's unused capacity would make every page of it resident.
const DISCARD_FROM_BYTES: usize = 64 * 1024;

/// The system's page size, read at the first large block; 0 until then, and where the system names none.
static PAGE_BYTES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Leaves zeros in the `size` bytes at `ptr`, a live block of an allocator that maps private anonymous memory, as
/// mimalloc and glibc do: the kernel answers a later read of a discarded page of such a mapping with zeros. Where
/// the kernel refuses the discard, the block is written over whole.
#[allow(unsafe_code)]
unsafe fn clear(ptr: *mut u8, size: usize) {
    #[cfg(target_os = "linux")]
    if size >= DISCARD_FROM_BYTES {
        let mut page = PAGE_BYTES.load(Ordering::Relaxed);
        if page == 0 {
            // SAFETY: `sysconf` takes one integer and reads no memory of the caller's.
            page = usize::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).unwrap_or(0);
            PAGE_BYTES.store(page, Ordering::Relaxed);
        }
        let head = if page.is_power_of_two() {
            ptr.align_offset(page)
        } else {
            usize::MAX
        };
        if head < size {
            let whole = (size - head) & !(page - 1);
            // SAFETY: the `whole` bytes from `ptr + head` are whole pages inside the block, which its caller still
            // holds; the two writes cover the block's bytes ahead of them and behind them.
            unsafe {
                if whole > 0 && libc::madvise(ptr.add(head).cast(), whole, libc::MADV_DONTNEED) == 0
                {
                    std::ptr::write_bytes(ptr, 0, head);
                    std::ptr::write_bytes(ptr.add(head + whole), 0, size - head - whole);
                    return;
                }
            }
        }
    }
    // SAFETY: the caller holds `size` bytes at `ptr`.
    unsafe { std::ptr::write_bytes(ptr, 0, size) };
}

// SAFETY: every block comes from `A` and goes back to `A` with the layout it was allocated with. The caller of
// `dealloc` and of `realloc` guarantees that `ptr` is a live block of `layout`, so the zeros stay inside the block;
// the copy reads no more than the old block holds and writes no more than the new one does, and the two blocks are
// distinct allocations.
#[allow(unsafe_code)]
unsafe impl<A: std::alloc::GlobalAlloc> std::alloc::GlobalAlloc for ClearOnFree<A> {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        unsafe { self.0.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: std::alloc::Layout) -> *mut u8 {
        unsafe { self.0.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        unsafe {
            clear(ptr, layout.size());
            self.0.dealloc(ptr, layout);
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new_size: usize) -> *mut u8 {
        let Ok(new_layout) = std::alloc::Layout::from_size_align(new_size, layout.align()) else {
            return std::ptr::null_mut();
        };
        let new = unsafe { self.0.alloc(new_layout) };
        if !new.is_null() {
            unsafe {
                std::ptr::copy_nonoverlapping(ptr, new, layout.size().min(new_size));
                clear(ptr, layout.size());
                self.0.dealloc(ptr, layout);
            }
        }
        new
    }
}

fn lowered(floor: &AtomicU64, now: u64) -> u64 {
    floor.fetch_min(now, Ordering::Relaxed).min(now)
}

/// Freed bytes or resident bytes have grown one threshold past their floor since the last release.
/// `free_bytes` is `None` where glibc lacks `mallinfo2`; resident growth alone decides there.
fn release_is_due(
    free_bytes: Option<u64>,
    free_floor: u64,
    resident_bytes: u64,
    resident_floor: u64,
) -> bool {
    let grew = |now: u64, floor: u64| now.saturating_sub(floor) >= C_HEAP_RELEASE_THRESHOLD_BYTES;
    match free_bytes {
        Some(free) => {
            free >= C_HEAP_RELEASE_THRESHOLD_BYTES
                && (grew(free, free_floor) || grew(resident_bytes, resident_floor))
        }
        None => grew(resident_bytes, resident_floor),
    }
}

impl Releases {
    /// Lowers each floor to its reading, then judges the reading against the floors.
    fn is_due(&self, now: HeapReading) -> bool {
        let resident_floor = lowered(&self.resident_floor, now.resident_bytes);
        let free_floor = now
            .free_bytes
            .map_or(0, |free| lowered(&self.free_floor, free));
        release_is_due(
            now.free_bytes,
            free_floor,
            now.resident_bytes,
            resident_floor,
        )
    }

    /// Resets the floors after a trim.
    ///
    /// The freed-byte floor is the lower of the two readings, so bytes freed while the trim ran
    /// count as growth at the next check.
    fn reset_floors(&self, before: HeapReading, after: HeapReading) {
        self.resident_floor
            .store(after.resident_bytes, Ordering::Relaxed);
        let free_floor = after.free_bytes.map_or(0, |after| {
            before.free_bytes.map_or(after, |before| before.min(after))
        });
        self.free_floor.store(free_floor, Ordering::Relaxed);
    }

    /// Counts a trim as a release when it reported work and resident memory fell across it.
    ///
    /// The count is published after the drop total, so a reader that sees the count sees its bytes.
    fn count(&self, before: HeapReading, after: HeapReading, trimmed: bool) {
        let dropped = before.resident_bytes.saturating_sub(after.resident_bytes);
        if trimmed && dropped > 0 {
            self.resident_drop_bytes
                .fetch_add(dropped, Ordering::Relaxed);
            self.count.fetch_add(1, Ordering::Release);
        }
    }
}

/// Whether a health probe at `now_ms` starts a check: the first probe, and each probe at least
/// one spacing after the probe that last started one.
fn health_check_is_spaced(last_ms: &AtomicU64, now_ms: u64) -> bool {
    let last = last_ms.load(Ordering::Relaxed);
    let spaced =
        last == u64::MAX || now_ms.saturating_sub(last) >= HEALTH_CHECK_SPACING.as_millis() as u64;
    spaced
        && last_ms
            .compare_exchange(last, now_ms, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
}

/// Whether the health probe running now starts a release check.
pub fn health_probe_starts_a_check() -> bool {
    static STARTED: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    static LAST_MS: AtomicU64 = AtomicU64::new(u64::MAX);
    let now_ms = STARTED
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_millis() as u64;
    health_check_is_spaced(&LAST_MS, now_ms)
}

/// Runs one trim when a release is due and reports whether it ran one.
///
/// A check that cannot read the process's resident memory runs no trim and leaves the floors.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
pub fn release_free_c_heap_when_due() -> bool {
    if RELEASING.swap(true, Ordering::AcqRel) {
        return false;
    }
    let due = ProcessMemory::sample()
        .heap_reading()
        .filter(|before| RELEASES.is_due(*before));
    let trim = due.map(|before| {
        // SAFETY: `malloc_trim` takes one integer and releases pages of free chunks only.
        #[allow(unsafe_code)]
        let trimmed = unsafe { libc::malloc_trim(0) } == 1;
        let after = ProcessMemory::sample().heap_reading().unwrap_or(before);
        RELEASES.reset_floors(before, after);
        (before, after, trimmed)
    });
    RELEASING.store(false, Ordering::Release);
    if let Some((before, after, trimmed)) = trim {
        RELEASES.count(before, after, trimmed);
    }
    trim.is_some()
}

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
pub fn release_free_c_heap_when_due() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    const THRESHOLD: u64 = C_HEAP_RELEASE_THRESHOLD_BYTES;

    #[test]
    fn status_fields_parse_their_first_number() {
        let status = "Name:\tdaemon\nRssAnon:\t   2048 kB\nRssFile:\t 16 kB\nThreads:\t9\n";
        assert_eq!(status_field(status, "RssAnon"), Some(2048));
        assert_eq!(status_field(status, "RssFile"), Some(16));
        assert_eq!(status_field(status, "Threads"), Some(9));
        assert_eq!(status_field(status, "RssShmem"), None);
        assert_eq!(status_field(status, "Rss"), None);
    }

    #[test]
    fn a_release_is_due_once_freed_or_resident_bytes_grow_one_threshold_past_their_floor() {
        let floor = 500 * 1024 * 1024;
        assert!(!release_is_due(Some(floor), floor, floor, floor));
        assert!(!release_is_due(
            Some(floor),
            floor,
            floor + THRESHOLD - 1,
            floor
        ));
        assert!(release_is_due(Some(floor), floor, floor + THRESHOLD, floor));
        assert!(!release_is_due(
            Some(floor + THRESHOLD - 1),
            floor,
            floor,
            floor
        ));
        assert!(release_is_due(Some(floor + THRESHOLD), floor, floor, floor));
        assert!(release_is_due(Some(THRESHOLD), 0, 0, 0));
    }

    #[test]
    fn freed_bytes_under_one_threshold_start_no_release() {
        assert!(!release_is_due(Some(THRESHOLD - 1), 0, THRESHOLD * 8, 0));
    }

    #[test]
    fn resident_growth_alone_decides_where_glibc_reports_no_heap() {
        assert!(!release_is_due(None, 0, THRESHOLD - 1, 0));
        assert!(release_is_due(None, 0, THRESHOLD, 0));
    }

    #[test]
    fn a_floor_follows_a_reading_down_and_stays_when_the_reading_rises() {
        let floor = AtomicU64::new(500);
        assert_eq!(lowered(&floor, 300), 300);
        assert_eq!(lowered(&floor, 400), 300);
        assert_eq!(floor.load(Ordering::Relaxed), 300);
    }

    const MIB: u64 = 1024 * 1024;

    fn record(releases: &Releases, before: HeapReading, after: HeapReading, trimmed: bool) {
        releases.reset_floors(before, after);
        releases.count(before, after, trimmed);
    }

    fn reading(free_bytes: Option<u64>, resident_bytes: u64) -> HeapReading {
        HeapReading {
            free_bytes,
            resident_bytes,
        }
    }

    #[test]
    fn a_reading_under_its_floor_lowers_the_floor_the_next_reading_is_judged_against() {
        let releases = Releases {
            resident_floor: AtomicU64::new(500 * MIB),
            ..Releases::default()
        };
        assert!(!releases.is_due(reading(None, 300 * MIB)));
        assert!(releases.is_due(reading(None, 300 * MIB + THRESHOLD)));

        let releases = Releases {
            free_floor: AtomicU64::new(900 * MIB),
            ..Releases::default()
        };
        assert!(!releases.is_due(reading(Some(300 * MIB), 0)));
        assert!(releases.is_due(reading(Some(300 * MIB + THRESHOLD), 0)));
    }

    #[test]
    fn a_release_that_lowers_resident_memory_is_counted_and_resets_the_floors() {
        let releases = Releases::default();
        let before = reading(Some(300 * MIB), 800 * MIB);
        assert!(releases.is_due(before));
        record(&releases, before, reading(Some(280 * MIB), 520 * MIB), true);

        assert_eq!(releases.count.load(Ordering::Relaxed), 1);
        assert_eq!(
            releases.resident_drop_bytes.load(Ordering::Relaxed),
            280 * MIB
        );
        assert_eq!(releases.free_floor.load(Ordering::Relaxed), 280 * MIB);
        assert_eq!(releases.resident_floor.load(Ordering::Relaxed), 520 * MIB);
        assert!(!releases.is_due(reading(Some(280 * MIB), 520 * MIB)));
        assert!(releases.is_due(reading(Some(280 * MIB + THRESHOLD), 520 * MIB)));
    }

    #[test]
    fn a_trim_that_returns_no_pages_resets_the_floors_and_is_not_counted() {
        for (after_resident, trimmed) in [(800 * MIB, true), (700 * MIB, false)] {
            let releases = Releases::default();
            let before = reading(Some(300 * MIB), 800 * MIB);
            assert!(releases.is_due(before));
            let after = reading(Some(300 * MIB), after_resident);
            record(&releases, before, after, trimmed);

            assert_eq!(releases.count.load(Ordering::Relaxed), 0);
            assert_eq!(releases.resident_drop_bytes.load(Ordering::Relaxed), 0);
            assert!(!releases.is_due(after));
        }
    }

    #[test]
    fn bytes_freed_while_a_release_runs_count_as_growth_for_the_next_check() {
        let releases = Releases::default();
        let before = reading(Some(100 * MIB), 400 * MIB);
        assert!(releases.is_due(before));
        let after = reading(Some(100 * MIB + THRESHOLD), 300 * MIB);
        record(&releases, before, after, true);

        assert_eq!(releases.free_floor.load(Ordering::Relaxed), 100 * MIB);
        assert!(releases.is_due(after));
    }

    #[test]
    fn where_glibc_reports_no_heap_a_release_leaves_the_freed_byte_floor_at_zero() {
        let releases = Releases::default();
        let before = reading(None, 400 * MIB);
        assert!(releases.is_due(before));
        record(&releases, before, reading(None, 300 * MIB), true);

        assert_eq!(releases.free_floor.load(Ordering::Relaxed), 0);
        assert_eq!(releases.resident_floor.load(Ordering::Relaxed), 300 * MIB);
    }

    #[test]
    fn a_health_probe_starts_a_check_at_most_once_per_spacing() {
        let spacing = HEALTH_CHECK_SPACING.as_millis() as u64;
        let last = AtomicU64::new(u64::MAX);
        assert!(health_check_is_spaced(&last, 0));
        assert!(!health_check_is_spaced(&last, 50));
        assert!(!health_check_is_spaced(&last, spacing - 1));
        assert!(health_check_is_spaced(&last, spacing));
        assert!(!health_check_is_spaced(&last, spacing + 50));
        assert!(health_check_is_spaced(&last, 2 * spacing));
    }

    #[test]
    fn a_process_status_without_a_resident_figure_gives_no_heap_reading() {
        let unreadable = ProcessMemory::default();
        assert!(unreadable.heap_reading().is_none());
        let readable = ProcessMemory {
            rss_anon_bytes: Some(7),
            ..ProcessMemory::default()
        };
        let reading = readable.heap_reading().expect("a reading");
        assert_eq!((reading.free_bytes, reading.resident_bytes), (None, 7));
    }

    #[test]
    fn an_operator_arena_setting_is_read_from_either_glibc_variable() {
        assert!(!arena_limit_is_operator_set(None, None));
        assert!(!arena_limit_is_operator_set(
            None,
            Some("glibc.malloc.tcache_count=0")
        ));
        assert!(arena_limit_is_operator_set(Some("8"), None));
        assert!(!arena_limit_is_operator_set(Some(""), None));
        assert!(arena_limit_is_operator_set(
            None,
            Some("glibc.malloc.arena_max=8")
        ));
        assert!(arena_limit_is_operator_set(
            None,
            Some("glibc.malloc.tcache_count=0:glibc.malloc.arena_max=2")
        ));
        assert!(!arena_limit_is_operator_set(
            None,
            Some("glibc.malloc.arena_maximum=8:glibc.malloc.arena_max=")
        ));
    }

    /// Gives out the system allocator's blocks and takes down, of each block that comes back, its size and whether
    /// every byte of it read zero.
    struct Witness<'a>(&'a std::sync::Mutex<Vec<(usize, bool)>>);

    // SAFETY: each block is the system allocator's and goes back to it with its layout; the read covers the
    // `layout.size()` bytes of a block that is still live when `dealloc` is entered.
    #[allow(unsafe_code)]
    unsafe impl std::alloc::GlobalAlloc for Witness<'_> {
        unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
            unsafe { std::alloc::System.alloc(layout) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
            let cleared = unsafe { std::slice::from_raw_parts(ptr, layout.size()) }
                .iter()
                .all(|byte| *byte == 0);
            self.0
                .lock()
                .expect("witness")
                .push((layout.size(), cleared));
            unsafe { std::alloc::System.dealloc(ptr, layout) }
        }
    }

    /// Fails for an allocator that hands a free or a reallocation on as it came: the inner allocator then gets the
    /// 64 bytes, or the 4,096 that a reallocation left, with what the block held; and for one that gives a large
    /// block's whole pages back and leaves the bytes ahead of them and behind them.
    #[test]
    #[allow(unsafe_code)]
    fn a_block_goes_back_to_its_allocator_as_zeros_also_where_a_reallocation_moved_it() {
        use std::alloc::{GlobalAlloc, Layout};

        let returned = std::sync::Mutex::new(Vec::new());
        let allocator = ClearOnFree(Witness(&returned));
        let layout = |size| Layout::from_size_align(size, 8).expect("layout");
        // SAFETY: each block is written within its size, read within what was written, and given back once with
        // the layout it has.
        unsafe {
            let block = allocator.alloc(layout(64));
            assert!(!block.is_null());
            std::ptr::write_bytes(block, 0xA5, 64);
            let grown = allocator.realloc(block, layout(64), 4096);
            assert!(!grown.is_null());
            assert!(
                std::slice::from_raw_parts(grown, 64)
                    .iter()
                    .all(|byte| *byte == 0xA5)
            );
            std::ptr::write_bytes(grown, 0x5A, 4096);
            let shrunk = allocator.realloc(grown, layout(4096), 16);
            assert!(!shrunk.is_null());
            assert!(
                std::slice::from_raw_parts(shrunk, 16)
                    .iter()
                    .all(|byte| *byte == 0x5A)
            );
            allocator.dealloc(shrunk, layout(16));
            // A large block that starts and ends inside a page: its whole pages go back to the kernel, and its two
            // ends are written over.
            let large = allocator.alloc(layout(1_048_676));
            assert!(!large.is_null());
            std::ptr::write_bytes(large, 0xC3, 1_048_676);
            allocator.dealloc(large, layout(1_048_676));
        }
        assert_eq!(
            *returned.lock().expect("witness"),
            [(64, true), (4096, true), (16, true), (1_048_676, true)]
        );
    }
}
