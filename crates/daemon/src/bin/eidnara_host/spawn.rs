//! Spawns detached daemons for `eidnara-host start` and `restart`.
//!
//! This module contains `fork`, session separation, stdio redirection, descriptor
//! closure, and descriptor-based re-exec so `host-runtime` can deny unsafe code.
//! Production re-execs the retained launcher descriptor for the selected staged
//! generation. Debug test fixtures may re-exec the running test executable only
//! when `EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1`.
#![allow(unsafe_code)]
#![deny(clippy::undocumented_unsafe_blocks, unsafe_op_in_unsafe_fn)]

use std::ffi::{CString, OsString};
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// `message` never includes native error text. Pre-exec child failures report the child's `errno` in `child_error`.
#[derive(Debug)]
pub struct SpawnError {
    pub message: &'static str,
    pub child_error: Option<std::io::Error>,
    /// Whether `child_error` is that of the `exec` itself and of no call ahead of it.
    pub at_exec: bool,
}

impl SpawnError {
    const fn new(message: &'static str) -> Self {
        Self {
            message,
            child_error: None,
            at_exec: false,
        }
    }
}

/// `MAX_ENVELOPE_BYTES` matches pipe capacity so the post-fork write cannot block when the child never execs.
pub const MAX_ENVELOPE_BYTES: usize = 64 * 1024;
/// Environment variables the served daemon inherits from the launcher: the two that locate the
/// user-tier `eidnara.jsonc`, and `TZ` when it is set and not empty. An empty `TZ` is not handed
/// on, because the date library reads that as UTC.
pub const CONFIG_ENV_NAMES: [&str; 3] = ["XDG_CONFIG_HOME", "HOME", "TZ"];
/// Private launch mode, set only when a stopped start reused a check. Older binaries ignore it.
pub(super) const CHECKED_START_ENV: &str = "EIDNARA_CHECKED_GENERATION_START";

/// The child places the executable at this descriptor and execs it through the descriptor path.
const EXE_SLOT: libc::c_int = 3;

/// The child writes its `errno` as this many little-endian bytes before `_exit`, negated where a call ahead of `exec` failed.
const ERRNO_BYTES: usize = std::mem::size_of::<libc::c_int>();

fn cvt(ret: libc::c_int, what: &'static str) -> Result<libc::c_int, SpawnError> {
    if ret < 0 {
        Err(SpawnError::new(what))
    } else {
        Ok(ret)
    }
}

/// A daemon that starts on a log of this size sets it aside as `eidnara.log.1`, in the place of the one before it. A
/// daemon holds its log open for its life, so what one writes until its end has no bound.
const MAX_LOG_BYTES: u64 = 16 << 20;

/// Opens an owner-only regular log file without following links, a new one where the old one is full.
///
/// Existing files must have one link, belong to the effective user, and grant no
/// group or other permissions. The returned descriptor has mode `0o600`.
fn open_log(log_path: &Path) -> Result<OwnedFd, SpawnError> {
    let (file, len) = open_log_file(log_path)?;
    if len < MAX_LOG_BYTES {
        return Ok(file);
    }
    let mut older = log_path.as_os_str().to_owned();
    older.push(".1");
    // A full log is better than none, and no reason to refuse a start. The caller holds the lifecycle lock, so no other
    // start does the same at once.
    if std::fs::rename(log_path, &older).is_err() {
        return Ok(file);
    }
    if let Ok((fresh, _)) = open_log_file(log_path) {
        return Ok(fresh);
    }
    // A volume that has no room for a new file takes the full log back at its place, so the next start finds it. The log
    // that `older` named before is gone by then.
    let _ = std::fs::rename(&older, log_path);
    Ok(file)
}

/// The log at `log_path`, made where there is none, and its length.
fn open_log_file(log_path: &Path) -> Result<(OwnedFd, u64), SpawnError> {
    let file = OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        // `O_NONBLOCK` keeps a planted FIFO at this name from hanging the open;
        // `O_NONBLOCK` does not bypass the regular-file check.
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK)
        .open(log_path)
        .map_err(|_| SpawnError::new("daemon log open failed"))?;
    let meta = file
        .metadata()
        .map_err(|_| SpawnError::new("daemon log stat failed"))?;
    // SAFETY: geteuid never fails and has no memory effects.
    let euid = unsafe { libc::geteuid() };
    // `nlink == 1` rejects hard links: another name could receive the daemon's stdout and stderr and share the inode re-moded below.
    if !meta.is_file() || meta.nlink() != 1 || meta.uid() != euid || meta.mode() & 0o077 != 0 {
        return Err(SpawnError::new("daemon log failed security checks"));
    }
    // `umask` can create the log as `0000`; it passes the group/other-mode check and writes through the open descriptor, but future opens fail. `fchmod` normalizes the validated descriptor without reopening `log_path`.
    // SAFETY: `file` is a live descriptor for the validated regular file we own, and `fchmod` has no memory effects.
    if unsafe { libc::fchmod(file.as_raw_fd(), 0o600) } < 0 {
        return Err(SpawnError::new("daemon log chmod failed"));
    }
    Ok((OwnedFd::from(file), meta.len()))
}

/// Child-side sources must sit above every `dup2` destination the child writes (fds 0 through 2, and fd 3 for the executable) because `dup2` overwrites them.
fn relocate_at_least(fd: OwnedFd, floor: libc::c_int) -> Result<OwnedFd, SpawnError> {
    if fd.as_raw_fd() >= floor {
        return Ok(fd);
    }
    // SAFETY: `fd` is a live owned descriptor; `F_DUPFD_CLOEXEC` returns a new owned descriptor at or above `floor`, or -1.
    let raw = unsafe { libc::fcntl(fd.as_raw_fd(), libc::F_DUPFD_CLOEXEC, floor) };
    let raw = cvt(raw, "descriptor relocation failed")?;
    // SAFETY: `raw` was returned by `F_DUPFD_CLOEXEC` and is owned here; `fd` is dropped at scope exit.
    Ok(unsafe { OwnedFd::from_raw_fd(raw) })
}

fn relocate_above_stderr(fd: OwnedFd) -> Result<OwnedFd, SpawnError> {
    relocate_at_least(fd, EXE_SLOT)
}

fn cloexec_pipe(what: &'static str) -> Result<(OwnedFd, OwnedFd), SpawnError> {
    let mut pipe_fds = [0 as libc::c_int; 2];
    #[cfg(target_os = "linux")]
    {
        // SAFETY: `pipe2` writes exactly two descriptors into the two-element array.
        let ret = unsafe { libc::pipe2(pipe_fds.as_mut_ptr(), libc::O_CLOEXEC) };
        cvt(ret, what)?;
    }
    #[cfg(target_os = "macos")]
    {
        // SAFETY: `pipe` writes exactly two descriptors into the two-element array.
        let ret = unsafe { libc::pipe(pipe_fds.as_mut_ptr()) };
        cvt(ret, what)?;
    }
    // SAFETY: the descriptors were just returned by pipe2/pipe and are owned here.
    let (read_end, write_end) = unsafe {
        (
            OwnedFd::from_raw_fd(pipe_fds[0]),
            OwnedFd::from_raw_fd(pipe_fds[1]),
        )
    };
    // `pipe` cannot atomically set `FD_CLOEXEC`, so another thread can inherit the pipe ends by execing before the flag is set.
    #[cfg(target_os = "macos")]
    for fd in [read_end.as_raw_fd(), write_end.as_raw_fd()] {
        // SAFETY: `fd` is owned by `read_end` or `write_end` and open for this call.
        cvt(
            unsafe { libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) },
            what,
        )?;
    }
    Ok((read_end, write_end))
}

/// The pre-5.9 close fallback closes descriptors through this number.
///
/// When `rlim_cur` is at most `CLAMP`, the fallback closes through `rlim_cur`.
/// Resolve the ceiling before `fork` to avoid querying resource limits in the child.
fn close_fallback_ceiling() -> libc::c_int {
    // `RLIM_INFINITY` and soft limits above `CLAMP` are clamped to `CLAMP`.
    const CLAMP: u64 = 1 << 20;
    const FLOOR: u64 = 8192;
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `getrlimit` writes only to the caller-provided struct and has no other memory effects.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) } < 0 {
        return FLOOR as libc::c_int;
    }
    // `rlim_t` widths differ across supported targets; compare `rlim_cur` as `u64`.
    #[allow(clippy::unnecessary_cast)]
    let soft = limit.rlim_cur as u64;
    soft.clamp(FLOOR, CLAMP) as libc::c_int
}

/// The fallback sweep stops at `ceiling`, so an inherited descriptor above it would otherwise survive into the daemon.
/// `read_dir` allocates and is not async-signal-safe, so only the parent may call this; the child walks the returned slice.
#[cfg(target_os = "linux")]
fn descriptors_above(ceiling: libc::c_int) -> Vec<libc::c_int> {
    let Ok(entries) = std::fs::read_dir("/proc/self/fd") else {
        return Vec::new();
    };
    let mut fds: Vec<libc::c_int> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().to_str()?.parse::<libc::c_int>().ok())
        .filter(|fd| *fd > ceiling)
        .collect();
    fds.sort_unstable();
    fds.dedup();
    fds
}

#[cfg(not(target_os = "linux"))]
fn descriptors_above(_ceiling: libc::c_int) -> Vec<libc::c_int> {
    Vec::new()
}

/// # Safety
///
/// Reading `errno` through its thread-local pointer is async-signal-safe and touches no shared state.
unsafe fn errno() -> libc::c_int {
    #[cfg(target_os = "linux")]
    // SAFETY: `__errno_location` returns a valid pointer to the calling thread's `errno`.
    unsafe {
        *libc::__errno_location()
    }
    #[cfg(target_os = "macos")]
    // SAFETY: `__error` returns a valid pointer to the calling thread's `errno`.
    unsafe {
        *libc::__error()
    }
}

/// The parent distinguishes an exec from a pre-exec failure by whether the status pipe carries bytes before end of file.
///
/// # Safety
///
/// The forked child calls this function after `fork`; `status_w` is the open status-pipe write end.
/// Uses only `write` and `_exit`, both async-signal-safe, on a stack buffer.
unsafe fn child_fail(status_w: libc::c_int, exit_code: libc::c_int) -> ! {
    // SAFETY: The child reads its thread-local `errno` immediately after the failing call.
    let code = unsafe { errno() };
    // 127 is the code of the `exec` alone.
    let bytes = if exit_code == 127 { code } else { -code }.to_le_bytes();
    // SAFETY: `bytes` is a live `ERRNO_BYTES`-byte stack buffer; `write` reads no more than that length.
    unsafe {
        libc::write(status_w, bytes.as_ptr().cast(), ERRNO_BYTES);
    }
    // SAFETY: `_exit` terminates the child without running exit handlers or unwinding.
    unsafe { libc::_exit(exit_code) }
}

/// `exec` closes the child's `FD_CLOEXEC` write end, so end of file means the child reached `exec`.
fn await_child_status(status_r: OwnedFd) -> Result<(), SpawnError> {
    let mut reader = std::fs::File::from(status_r);
    let mut buf = [0u8; ERRNO_BYTES];
    let mut filled = 0;
    while filled < ERRNO_BYTES {
        match reader.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Err(SpawnError::new("child status pipe read failed")),
        }
    }
    match filled {
        0 => Ok(()),
        ERRNO_BYTES => Err(SpawnError {
            message: "daemon child failed before exec",
            child_error: Some(std::io::Error::from_raw_os_error(
                libc::c_int::from_le_bytes(buf).abs(),
            )),
            at_exec: libc::c_int::from_le_bytes(buf) > 0,
        }),
        // A truncated status means the child died mid-write; treat it as an unknown pre-exec failure.
        _ => Err(SpawnError::new("daemon child failed before exec")),
    }
}

/// Production callers must supply a retained launcher descriptor.
/// A successful return proves only that the child reached `exec`; callers must wait for publication evidence before treating the daemon as ready.
///
/// # Errors
///
/// Child setup and `exec` failures carry the child's `errno` in `child_error`; launcher-side failures leave it `None`.
/// The launcher's fork child. The parent never reaps it on the success path, so the PID stays bound to this child for the parent's lifetime.
pub struct SpawnedChild {
    pid: libc::pid_t,
}

impl SpawnedChild {
    /// The child's PID. While this process holds the child unreaped, no other process can carry it, so a lifecycle record naming it was written by this child.
    pub fn pid(&self) -> u32 {
        self.pid as u32
    }

    /// Whether the child has ended, left unreaped so its PID stays its own until [`Self::terminate`] reaps it.
    pub fn has_exited(&self) -> bool {
        use rustix::process::{Pid, WaitId, WaitIdOptions, waitid};
        let options = WaitIdOptions::EXITED | WaitIdOptions::NOHANG | WaitIdOptions::NOWAIT;
        Pid::from_raw(self.pid).is_some_and(|pid| {
            // Some kernels report a stopped child to `EXITED` alone, so the status itself must read ended.
            waitid(WaitId::Pid(pid), options)
                .is_ok_and(|status| status.is_some_and(|s| s.exited() || s.killed() || s.dumped()))
        })
    }

    /// Sends `SIGTERM`, waits up to `grace` for the child to exit, then sends `SIGKILL` and reaps it.
    ///
    /// Returns whether the child was reaped. The child is this process's unreaped fork child, so
    /// its PID cannot have been reused by another process.
    pub fn terminate(self, grace: std::time::Duration) -> bool {
        // SAFETY: `kill` has no memory effects; `pid` names this process's unreaped child.
        unsafe {
            libc::kill(self.pid, libc::SIGTERM);
        }
        let deadline = std::time::Instant::now() + grace;
        loop {
            let mut status: libc::c_int = 0;
            // SAFETY: `status` is a live `c_int`; `waitpid` writes only to it.
            let reaped = unsafe { libc::waitpid(self.pid, &mut status, libc::WNOHANG) };
            if reaped == self.pid {
                return true;
            }
            if reaped < 0 {
                return false;
            }
            if std::time::Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        // SAFETY: as above; the child ignored `SIGTERM` for the whole grace window.
        unsafe {
            libc::kill(self.pid, libc::SIGKILL);
        }
        let mut status: libc::c_int = 0;
        // SAFETY: `status` is a live `c_int`; a `SIGKILL`ed child exits, so this wait is bounded.
        let reaped = unsafe { libc::waitpid(self.pid, &mut status, 0) };
        reaped == self.pid
    }
}

pub fn spawn_detached(
    log_path: &Path,
    envelope: &[u8],
    generation_launcher: Option<OwnedFd>,
    checked_start: bool,
) -> Result<SpawnedChild, SpawnError> {
    if envelope.len() > MAX_ENVELOPE_BYTES {
        return Err(SpawnError::new("startup envelope exceeds size bound"));
    }
    let log_fd = relocate_above_stderr(open_log(log_path)?)?;
    let exe_fd = match generation_launcher {
        Some(fd) => relocate_above_stderr(fd)?,
        None if test_self_exec_allowed() => {
            #[cfg(target_os = "linux")]
            let path = Path::new("/proc/self/exe").to_path_buf();
            #[cfg(target_os = "macos")]
            let path = std::env::current_exe()
                .map_err(|_| SpawnError::new("test executable path unavailable"))?;
            let exe = std::fs::File::open(path)
                .map_err(|_| SpawnError::new("test executable open failed"))?;
            let exe_meta = exe
                .metadata()
                .map_err(|_| SpawnError::new("executable stat failed"))?;
            // SAFETY: geteuid never fails and has no memory effects.
            let euid = unsafe { libc::geteuid() };
            // The launcher rejects other-writable executables because any user can modify the retained inode before `exec`.
            if !exe_meta.is_file() || exe_meta.uid() != euid || exe_meta.mode() & 0o002 != 0 {
                return Err(SpawnError::new("executable failed identity checks"));
            }
            relocate_above_stderr(OwnedFd::from(exe))?
        }
        None => return Err(SpawnError::new("verified generation launcher is required")),
    };

    let (pipe_r, pipe_w) = cloexec_pipe("envelope pipe creation failed")?;
    // `pipe_r` must not occupy a `dup2` destination slot because `dup2(0, 0)` preserves `FD_CLOEXEC`.
    let pipe_r = relocate_above_stderr(pipe_r)?;
    // The status pipe write end must survive the child's `dup2` calls onto fds 0 through 3 and the close sweep from fd 4.
    let (status_r, status_w) = cloexec_pipe("child status pipe creation failed")?;
    let status_w = relocate_at_least(status_w, EXE_SLOT + 1)?;
    let status_w_raw = status_w.as_raw_fd();

    // `fork` must follow initialization of all non-async-signal-safe child state; with Tokio workers alive, the child may call only async-signal-safe, nonallocating functions until `exec`.
    let argv0 = CString::new("eidnara-host").expect("static argv");
    let argv1 = CString::new("serve").expect("static argv");
    let argv: [*const libc::c_char; 3] = [argv0.as_ptr(), argv1.as_ptr(), std::ptr::null()];
    // glibc's `fexecve` falls back to `snprintf` plus `execve` when `execveat` is unavailable or seccomp-blocked, and `snprintf` is not async-signal-safe.
    // The kernel resolves this path before closing `FD_CLOEXEC` descriptors, so fd 3 keeps the flag and does not leak into the daemon.
    #[cfg(target_os = "linux")]
    let exe_path = CString::new("/proc/self/fd/3").expect("static exe path");
    #[cfg(target_os = "macos")]
    let exe_path = CString::new("/dev/fd/3").expect("static exe path");
    // The daemon's environment is otherwise empty: credentials travel in the envelope and
    // the data root in the lifecycle record. The two variables that name the user configuration
    // file pass through, and `TZ` when it is set, because the guidance date is the machine's
    // zone unless the shell's zone is handed on.
    let mut config_env = config_env(CONFIG_ENV_NAMES.map(|name| (name, std::env::var_os(name))));
    if checked_start {
        config_env.push(CString::new(format!("{CHECKED_START_ENV}=1")).expect("static env"));
    }
    let mut envp: Vec<*const libc::c_char> =
        config_env.iter().map(|entry| entry.as_ptr()).collect();
    envp.push(std::ptr::null());
    let root = CString::new("/").expect("static path");
    let close_ceiling = close_fallback_ceiling();
    let descriptors_above_ceiling = descriptors_above(close_ceiling);
    // `exec` preserves blocked signals, so the child must clear its signal mask before `exec`.
    // An ignored `SIGCHLD` disposition auto-reaps child processes before Tokio can wait for them.
    // A blocked `SIGTERM` leaves the daemon unable to observe its termination signal.
    // SAFETY: `sigset_t` is a plain bit set for which the all-zero pattern is valid; `sigemptyset` overwrites it below.
    let mut empty_mask: libc::sigset_t = unsafe { std::mem::zeroed() };
    // SAFETY: `sigemptyset` writes only to the caller-provided set and has no other memory effects.
    unsafe {
        libc::sigemptyset(&mut empty_mask);
    }
    // SAFETY: `sigset_t` is a plain bit set for which the all-zero pattern is valid; `sigfillset` overwrites it below.
    let mut full_mask: libc::sigset_t = unsafe { std::mem::zeroed() };
    // SAFETY: `sigfillset` writes only to the caller-provided set and has no other memory effects.
    unsafe {
        libc::sigfillset(&mut full_mask);
    }
    // SAFETY: `sigset_t` is a plain bit set for which the all-zero pattern is valid; `pthread_sigmask` overwrites it with the saved mask below.
    let mut saved_mask: libc::sigset_t = unsafe { std::mem::zeroed() };
    // `max_signal` must be resolved before `fork` so the child makes no library call that could consult allocator or lock state.
    #[cfg(target_os = "linux")]
    let max_signal = libc::SIGRTMAX();
    // Darwin has no realtime signals or `libc::NSIG`; resetting signals above the highest named signal only returns `EINVAL`.
    #[cfg(not(target_os = "linux"))]
    let max_signal = libc::SIGUSR2;

    // An ignored `SIGCHLD` survives `exec` from the launcher's parent and makes the kernel reap the fork child the moment it exits, which frees its PID while `SpawnedChild::terminate` may still signal it. The default disposition keeps the child waitable until this process reaps it.
    // SAFETY: `SIG_DFL` is valid for `SIGCHLD` and does not access Rust memory.
    unsafe {
        libc::signal(libc::SIGCHLD, libc::SIG_DFL);
    }
    // Blocking every signal across `fork` keeps inherited handlers (std's `SIGSEGV` alternate-stack handler, Tokio's signal driver) from running in the child's copy of the address space before the child resets dispositions.
    // SAFETY: `full_mask` and `saved_mask` are initialized; `pthread_sigmask` writes only to `saved_mask`.
    let blocked = unsafe { libc::pthread_sigmask(libc::SIG_SETMASK, &full_mask, &mut saved_mask) };
    cvt(blocked, "signal mask block failed")?;
    // SAFETY: the child uses only async-signal-safe operations on preallocated descriptors and buffers before `exec`; the parent restores its signal mask immediately.
    let pid = unsafe { libc::fork() };
    if pid != 0 {
        // SAFETY: `saved_mask` was written by the successful `pthread_sigmask` above; this branch runs in the parent on both fork outcomes.
        unsafe {
            libc::pthread_sigmask(libc::SIG_SETMASK, &saved_mask, std::ptr::null_mut());
        }
    }
    if pid < 0 {
        return Err(SpawnError::new("fork failed"));
    }
    if pid == 0 {
        // SAFETY: `fork` leaves the child with one thread and copies of the parent's descriptors.
        // Every call is async-signal-safe libc on values resolved before `fork`: no allocation, no Rust I/O, no formatting, no unwinding.
        // Every failure diverges through `child_fail`, which writes `errno` and calls `_exit`; the final `child_fail` runs only if `execve` returns.
        // `status_w_raw` is at least fd 4, so no `dup2` below overwrites it, and the close sweep skips it.
        unsafe {
            // A new session detaches the daemon from the launcher's controlling terminal and process group.
            if libc::setsid() < 0 {
                child_fail(status_w_raw, 125);
            }
            libc::umask(0o077);
            if libc::chdir(root.as_ptr()) < 0 {
                child_fail(status_w_raw, 125);
            }
            // Reset every resettable disposition, then unblock all signals so the daemon does not inherit the launcher's signal state.
            // `SIGKILL` and `SIGSTOP` cannot be reset; `signal` returns `EINVAL` for both and the loop ignores it.
            for signum in 1..=max_signal {
                libc::signal(signum, libc::SIG_DFL);
            }
            libc::sigprocmask(libc::SIG_SETMASK, &empty_mask, std::ptr::null_mut());
            // The daemon has no terminal: stdin carries the envelope and both output streams go to the log.
            if libc::dup2(pipe_r.as_raw_fd(), 0) < 0
                || libc::dup2(log_fd.as_raw_fd(), 1) < 0
                || libc::dup2(log_fd.as_raw_fd(), 2) < 0
            {
                child_fail(status_w_raw, 125);
            }
            // `dup2` clears `FD_CLOEXEC` on its destination, and a launcher descriptor already at fd 3 may lack the flag, so the flag is set explicitly in both cases.
            if exe_fd.as_raw_fd() != EXE_SLOT && libc::dup2(exe_fd.as_raw_fd(), EXE_SLOT) < 0 {
                child_fail(status_w_raw, 125);
            }
            if libc::fcntl(EXE_SLOT, libc::F_SETFD, libc::FD_CLOEXEC) < 0 {
                child_fail(status_w_raw, 125);
            }
            // The status pipe write end is skipped so `exec` can close it and signal success.
            #[cfg(target_os = "linux")]
            let closed_range = {
                let below = status_w_raw as u32;
                let above = below + 1;
                (below == 4 || libc::syscall(libc::SYS_close_range, 4u32, below - 1, 0u32) >= 0)
                    && libc::syscall(libc::SYS_close_range, above, u32::MAX, 0u32) >= 0
            };
            #[cfg(not(target_os = "linux"))]
            let closed_range = false;
            if !closed_range {
                for fd in 4..=close_ceiling {
                    if fd != status_w_raw {
                        libc::close(fd);
                    }
                }
                for &fd in descriptors_above_ceiling.iter() {
                    if fd != status_w_raw {
                        libc::close(fd);
                    }
                }
            }
            libc::execve(exe_path.as_ptr(), argv.as_ptr(), envp.as_ptr());
            child_fail(status_w_raw, 127);
        }
    }

    // Closing the parent's copies prevents them from keeping the child's pipe ends open.
    drop(pipe_r);
    drop(exe_fd);
    drop(log_fd);
    drop(status_w);
    // The child needs no envelope bytes before `exec`, so waiting for its status first cannot deadlock.
    await_child_status(status_r)?;
    let mut writer = std::fs::File::from(pipe_w);
    writer
        .write_all(envelope)
        .and_then(|()| writer.flush())
        .map_err(|_| SpawnError::new("startup envelope delivery failed"))?;
    Ok(SpawnedChild { pid })
}

pub(super) fn test_self_exec_allowed() -> bool {
    #[cfg(debug_assertions)]
    {
        std::env::var_os("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC").is_some_and(|value| value == "1")
    }
    #[cfg(not(debug_assertions))]
    {
        false
    }
}

/// The launcher ignores `SIGPIPE` so a child that dies before consuming the envelope causes a write error instead of a fatal signal.
pub fn ignore_sigpipe() {
    // SAFETY: `SIG_IGN` is valid for `SIGPIPE` and does not access Rust memory.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_IGN);
    }
}

static ANSWERED_FOR: AtomicBool = AtomicBool::new(false);

extern "C" fn note_the_answer(_signal: libc::c_int) {
    ANSWERED_FOR.store(true, Ordering::Relaxed);
}

/// From here on `SIGUSR1` tells this process that its caller answers in a moment that there is no daemon: `TELL_AHEAD_MS` in `native-launcher.ts`. Ahead of this call the signal ends the process.
pub fn hear_of_the_answer() {
    // SAFETY: the handler stores to an atomic and does nothing else, which is async-signal-safe. `signal` has an interrupted call begin anew.
    unsafe {
        libc::signal(
            libc::SIGUSR1,
            note_the_answer as *const () as libc::sighandler_t,
        );
    }
}

/// Whether the caller has said that by now. This process ends its daemon then, as soon as it asks.
pub fn was_answered_for() -> bool {
    ANSWERED_FOR.load(Ordering::Relaxed)
}

/// Ends this process in `seconds` by `SIGALRM`, whatever it does then. A daemon that it forks does not inherit the timer.
pub fn end_after(seconds: u32) {
    // SAFETY: `alarm` takes a number of seconds and does not access Rust memory.
    unsafe {
        libc::alarm(seconds);
    }
}

/// Every subcommand ignores `SIGXFSZ` so a write or a truncation that a file-size limit refuses returns `EFBIG` instead of ending the process.
/// The launcher resets every disposition in the daemon it starts, so the daemon's own start makes this call.
/// Any other program that the process starts inherits the ignored signal across `exec`.
pub fn ignore_sigxfsz() {
    // SAFETY: `SIG_IGN` is valid for `SIGXFSZ` and does not access Rust memory.
    unsafe {
        libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
    }
}

/// Returns glibc's runtime version string, such as `2.34`, when it is valid UTF-8.
#[cfg(target_env = "gnu")]
pub fn glibc_version() -> Option<String> {
    // SAFETY: `gnu_get_libc_version` returns a pointer to glibc's process-lifetime static version string.
    let raw = unsafe { libc::gnu_get_libc_version() };
    if raw.is_null() {
        return None;
    }
    // SAFETY: `raw` is non-null and names a NUL-terminated string that glibc never frees or mutates.
    let version = unsafe { std::ffi::CStr::from_ptr(raw) };
    version.to_str().ok().map(str::to_owned)
}

#[cfg(not(target_env = "gnu"))]
pub fn glibc_version() -> Option<String> {
    None
}

/// The `NAME=value` entries the served daemon inherits. The path names pass only when the value
/// is an absolute path. `TZ` passes when it is set and not empty, including a name that is not a path.
fn config_env(vars: [(&str, Option<OsString>); CONFIG_ENV_NAMES.len()]) -> Vec<CString> {
    vars.into_iter()
        .filter_map(|(name, value)| {
            let value = value?;
            if value.is_empty() {
                return None;
            }
            let allowed = name == "TZ" || Path::new(&value).is_absolute();
            allowed
                .then(|| CString::new([name.as_bytes(), b"=", value.as_bytes()].concat()).ok())
                .flatten()
        })
        .collect()
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn a_full_log_is_set_aside_by_the_next_start_and_one_below_the_bound_is_not() {
        use std::io::Write as _;
        use std::os::unix::fs::PermissionsExt as _;
        let root = tempfile::tempdir().unwrap();
        let log = root.path().join("eidnara.log");
        let older = root.path().join("eidnara.log.1");
        let write = |words: &str| {
            let mut file = std::fs::File::from(open_log(&log).unwrap());
            file.write_all(words.as_bytes()).unwrap();
        };
        let grow = |len: u64| {
            let file = OpenOptions::new().write(true).open(&log).unwrap();
            file.set_len(len).unwrap();
        };
        write("first\n");
        grow(MAX_LOG_BYTES - 1);
        write("x");
        assert!(!older.exists());
        assert_eq!(std::fs::metadata(&log).unwrap().len(), MAX_LOG_BYTES);

        write("second\n");
        assert_eq!(std::fs::read(&log).unwrap(), b"second\n");
        assert_eq!(std::fs::metadata(&older).unwrap().len(), MAX_LOG_BYTES);
        let mode = std::fs::metadata(&log).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);

        // The next full one takes the place of the one before it, and where it cannot, the lines go on.
        grow(MAX_LOG_BYTES + 1);
        write("third\n");
        assert_eq!(std::fs::metadata(&older).unwrap().len(), MAX_LOG_BYTES + 1);
        std::fs::remove_file(&older).unwrap();
        std::fs::create_dir(&older).unwrap();
        grow(MAX_LOG_BYTES);
        write("fourth\n");
        assert_eq!(std::fs::metadata(&log).unwrap().len(), MAX_LOG_BYTES + 7);
    }

    #[test]
    fn config_env_forwards_only_absolute_values_in_declared_order() {
        let forwarded = config_env([
            ("XDG_CONFIG_HOME", Some("/etc/xdg".into())),
            ("HOME", Some("/home/user".into())),
            ("TZ", Some("America/Los_Angeles".into())),
        ]);
        assert_eq!(
            forwarded,
            [
                CString::new("XDG_CONFIG_HOME=/etc/xdg").unwrap(),
                CString::new("HOME=/home/user").unwrap(),
                CString::new("TZ=America/Los_Angeles").unwrap()
            ]
        );
        let dropped = config_env([
            ("XDG_CONFIG_HOME", Some("relative/xdg".into())),
            ("HOME", Some(OsString::new())),
            ("TZ", Some(OsString::new())),
        ]);
        assert!(dropped.is_empty());
        let bytes = |name: &[u8]| std::ffi::OsStr::from_bytes(name).to_owned();
        let no_utf8 = config_env([
            ("XDG_CONFIG_HOME", Some(bytes(b"/etc/\xff"))),
            ("HOME", Some(bytes(b"/home/\xff"))),
            ("TZ", Some(bytes(b"zone-\xff"))),
        ]);
        assert_eq!(
            no_utf8,
            [
                CString::new(b"XDG_CONFIG_HOME=/etc/\xff").unwrap(),
                CString::new(b"HOME=/home/\xff").unwrap(),
                CString::new(b"TZ=zone-\xff").unwrap()
            ]
        );
        let relative = ("XDG_CONFIG_HOME", Some(bytes(b"relative-\xff")));
        assert!(config_env([relative, ("HOME", None), ("TZ", None)]).is_empty());
        let zone_only = config_env([
            ("XDG_CONFIG_HOME", None),
            ("HOME", Some("relative".into())),
            ("TZ", Some("America/Los_Angeles".into())),
        ]);
        assert_eq!(zone_only, [CString::new("TZ=America/Los_Angeles").unwrap()]);
        assert!(config_env([("XDG_CONFIG_HOME", None), ("HOME", None), ("TZ", None)]).is_empty());
        // The preparation-lead override reaches only fixture daemons, which inherit their parent's environment.
        assert!(!CONFIG_ENV_NAMES.contains(&daemon::boundary::PREPARE_LEAD_ENV));
    }

    /// The bytes are written by hand, as a child of this architecture writes them. Rejects a refused call ahead of the
    /// `exec` read as a refused `exec`, and the other way round.
    #[test]
    fn a_childs_errno_says_whether_its_exec_failed_or_a_call_ahead_of_it() {
        for (bytes, at_exec) in [([13, 0, 0, 0], true), ([243, 255, 255, 255], false)] {
            let (status_r, status_w) = cloexec_pipe("pipe").expect("pipe");
            std::fs::File::from(status_w)
                .write_all(&bytes)
                .expect("status");
            let failed = await_child_status(status_r).expect_err("a child that failed");
            let errno = failed.child_error.and_then(|error| error.raw_os_error());
            assert_eq!((errno, failed.at_exec), (Some(13), at_exec));
        }
    }

    #[test]
    fn descriptors_above_lists_only_open_descriptors_past_the_ceiling() {
        let held = std::fs::File::open("/proc/self/exe").expect("open self");
        let fd = held.as_raw_fd();
        assert!(descriptors_above(fd - 1).contains(&fd));
        assert!(!descriptors_above(fd).contains(&fd));
        let listed = descriptors_above(2);
        assert!(
            listed.windows(2).all(|pair| pair[0] < pair[1]),
            "sorted and deduplicated"
        );
    }

    // `SpawnedChild::terminate` reaps each child through `waitpid`, so the `std::process::Child` handles are never waited on themselves.
    #[expect(clippy::zombie_processes)]
    #[test]
    fn terminate_reaps_a_child_that_honors_sigterm_and_one_that_ignores_it() {
        use std::process::{Command, Stdio};
        use std::time::{Duration, Instant};

        let polite = Command::new("sleep")
            .arg("30")
            .stdin(Stdio::null())
            .spawn()
            .expect("sleep spawns");
        let started = Instant::now();
        assert!(
            SpawnedChild {
                pid: polite.id() as libc::pid_t
            }
            .terminate(Duration::from_secs(5))
        );
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "SIGTERM ends `sleep` at once"
        );

        let stubborn = Command::new("sh")
            .args(["-c", "trap '' TERM; sleep 30"])
            .stdin(Stdio::null())
            .spawn()
            .expect("sh spawns");
        // Give the shell time to install its trap before the signal arrives.
        std::thread::sleep(Duration::from_millis(200));
        let started = Instant::now();
        assert!(
            SpawnedChild {
                pid: stubborn.id() as libc::pid_t
            }
            .terminate(Duration::from_millis(300))
        );
        let elapsed = started.elapsed();
        assert!(
            elapsed >= Duration::from_millis(300) && elapsed < Duration::from_secs(5),
            "the grace window elapses, then SIGKILL reaps the child: {elapsed:?}"
        );
    }

    // `SpawnedChild::terminate` reaps each child through `waitpid`, so the `std::process::Child` handles are never waited on themselves.
    #[expect(clippy::zombie_processes)]
    #[test]
    fn has_exited_reads_an_ended_child_and_leaves_it_for_terminate_to_reap() {
        use std::process::{Command, Stdio};
        use std::time::{Duration, Instant};

        let running = Command::new("sleep")
            .arg("30")
            .stdin(Stdio::null())
            .spawn()
            .expect("sleep spawns");
        let running = SpawnedChild {
            pid: running.id() as libc::pid_t,
        };
        assert!(!running.has_exited(), "a sleeping child has not ended");
        assert!(running.terminate(Duration::from_secs(5)));

        let ended = Command::new("true")
            .stdin(Stdio::null())
            .spawn()
            .expect("true spawns");
        let ended = SpawnedChild {
            pid: ended.id() as libc::pid_t,
        };
        let started = Instant::now();
        while !ended.has_exited() {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "`true` never ended"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            ended.has_exited(),
            "a second read finds the child still unreaped"
        );
        assert!(
            ended.terminate(Duration::from_secs(5)),
            "terminate reaps it"
        );

        let killed = Command::new("sleep")
            .arg("30")
            .stdin(Stdio::null())
            .spawn()
            .expect("sleep spawns");
        let killed = SpawnedChild {
            pid: killed.id() as libc::pid_t,
        };
        // SAFETY: `kill` has no memory effects; `pid` names this test's unreaped child.
        unsafe {
            libc::kill(killed.pid, libc::SIGKILL);
        }
        let started = Instant::now();
        while !killed.has_exited() {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "a killed child reads ended"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            killed.terminate(Duration::from_secs(5)),
            "terminate reaps it"
        );
    }
}
