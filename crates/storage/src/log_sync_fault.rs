//! A file layer for tests that fails the syncs or the writes of a SQLite write-ahead log on request.
//!
//! [`install_log_sync_faults`] registers, as the process's default, a copy of SQLite's built-in
//! `unix` VFS. For each file opened as a log, the layer's `xOpen` copies the file's methods table
//! and installs the layer's `xSync` and `xWrite` in the copy. The layer wraps the built-in `unix` VFS alone:
//! that VFS lives for the process, its callbacks other than `xOpen` ignore the VFS they are
//! handed, and its methods tables are static. The layer's `xSync` fails with
//! `SQLITE_IOERR_FSYNC` where the first [`LogSyncFault`] of syncs, in arming order, that is armed for a directory that
//! holds the log and has failures left has no sync left to pass ([`fail_log_syncs_behind`]), and otherwise calls the
//! default sync; its
//! `xWrite` fails with `SQLITE_FULL`, and
//! writes nothing, as a full device does, or with `SQLITE_CORRUPT` for [`corrupt_log_writes`], the
//! class of a corrupt page, which models no device. The layer keeps every frame written
//! before a failed sync for recovery on reopen: it models a powered device whose cache keeps
//! each page across a failed sync. Only connections opened after the install pass through the
//! layer, and the layer calls the default methods for a log outside every armed directory.
#![cfg(all(feature = "sqlite", feature = "test-support", unix))]

use std::ffi::{CStr, OsStr, c_char, c_int, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, Once, OnceLock, PoisonError};

use rusqlite::ffi;

/// What the layer keeps in a log's file buffer, past the default VFS's part of it: the log's
/// name, which SQLite keeps valid and unchanged until the file closes, the methods table the
/// default VFS opened it with, and the log's own table, at which its `pMethods` points.
struct LogSlot {
    name: *const c_char,
    default: *const ffi::sqlite3_io_methods,
    methods: ffi::sqlite3_io_methods,
}

/// The built-in `unix` VFS, and the offset of a log's [`LogSlot`] in its file buffer.
struct Layer {
    default: *mut ffi::sqlite3_vfs,
    slot: usize,
}

// SAFETY: the built-in `unix` VFS is registered for the process's life and SQLite calls it from
// any thread; the layer reads the pointer and never writes through it.
unsafe impl Send for Layer {}
// SAFETY: as for `Send`.
unsafe impl Sync for Layer {}

static LAYER: OnceLock<Layer> = OnceLock::new();

/// The call on a log that an armed fault fails.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Call {
    Sync,
    Write,
}

struct Armed {
    id: u64,
    call: Call,
    /// What a failed call answers.
    code: c_int,
    directory: PathBuf,
    /// Calls that pass ahead of the first failure.
    passing: usize,
    remaining: usize,
    failed: usize,
}

static ARMED: Mutex<Vec<Armed>> = Mutex::new(Vec::new());
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

fn armed() -> MutexGuard<'static, Vec<Armed>> {
    ARMED.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The layer, resolved by the first call whose check passes. Every call up to it is the
/// installer's, so the dereferences of the resolution stand under the installer's contract.
fn layer() -> &'static Layer {
    LAYER.get_or_init(|| {
        // SAFETY: `sqlite3_vfs_find` initializes the library and returns a registered VFS or null.
        let (default, unix, unix_none) = unsafe {
            (
                ffi::sqlite3_vfs_find(std::ptr::null()),
                ffi::sqlite3_vfs_find(c"unix".as_ptr()),
                ffi::sqlite3_vfs_find(c"unix-none".as_ptr()),
            )
        };
        // SAFETY: each dereference follows a null check of a registered VFS, which the
        // installer's contract keeps registered and alive.
        let built_in = !default.is_null()
            && default == unix
            && !unix_none.is_null()
            && unsafe {
                (*default).iVersion >= 3
                    && (*default).xOpen.map(|open| open as usize)
                        == (*unix_none).xOpen.map(|open| open as usize)
            };
        assert!(
            built_in,
            "the log sync fault layer wraps only SQLite's built-in unix VFS, as the default"
        );
        // SAFETY: `default` is the built-in `unix` VFS, registered for the process's life.
        let size = usize::try_from(unsafe { (*default).szOsFile }).expect("a nonnegative size");
        let align = std::mem::align_of::<LogSlot>();
        Layer {
            default,
            slot: size.div_ceil(align) * align,
        }
    })
}

/// Registers the layer as the process's default VFS, once; later calls do nothing. Call it
/// before the store under test opens its connections.
///
/// # Safety
///
/// For the life of the process, each VFS registered under one of SQLite's built-in names is
/// SQLite's own, and no VFS that is the default or stands under `unix` or `unix-none` is
/// unregistered or freed, during this call or after it. The layer keeps the default VFS's
/// pointer, opens through it and forwards its other callbacks unchanged, which holds for the
/// built-in `unix` VFS alone. The check before registration refuses the defaults it can tell
/// apart; no check inside this function can detect a process that replaces `unix` with a VFS of
/// its own that keeps SQLite's open and version, or both built-in names with VFSes of its own
/// that share an open, or one that frees a VFS the check or the layer reads.
///
/// # Panics
///
/// Panics before registration when the default VFS is not the one registered as `unix`, is below
/// version 3 (the layer forwards the version 3 methods), or does not share its open with the VFS
/// registered as `unix-none`, the pair SQLite's built-in unix VFSes form. Panics as well when
/// SQLite refuses the registration, which leaves the install closed for the process, so later
/// calls panic too.
pub unsafe fn install_log_sync_faults() {
    static REGISTERED: Once = Once::new();
    let layer = layer();
    REGISTERED.call_once(|| {
        let unix = layer.default;
        // SAFETY: `unix` is the built-in `unix` VFS, registered for the process's life. The record
        // update copies the fields it does not name, which SQLite leaves unchanged after a
        // registration; it names `pNext`, so it never reads the list link that SQLite writes
        // when it registers another VFS.
        let vfs = unsafe {
            ffi::sqlite3_vfs {
                szOsFile: c_int::try_from(layer.slot + std::mem::size_of::<LogSlot>())
                    .expect("a file size that fits"),
                pNext: std::ptr::null_mut(),
                zName: c"eidnara-log-sync-fault".as_ptr(),
                xOpen: Some(open),
                ..*unix
            }
        };
        let vfs = Box::leak(Box::new(vfs));
        // SAFETY: `vfs` is leaked, so it outlives every connection that opens through it, and the
        // layer it opens through is set before it is registered.
        let rc = unsafe { ffi::sqlite3_vfs_register(vfs, 1) };
        assert_eq!(
            rc,
            ffi::SQLITE_OK,
            "SQLite refused the log sync fault layer"
        );
    });
}

/// Fails the next `count` syncs of the logs under `directory`, until the guard drops.
///
/// Logs under `directory` share the guard's `count` failures, and each failure consumes one, even
/// when `count` is `usize::MAX`. Every sync of such a log draws from the count: a commit's sync of
/// its frames, the header sync that follows a log reset before the first frame (a failure there
/// leaves no frame of that commit in the log), and a checkpoint's sync of the log. Only logs of
/// connections opened after [`install_log_sync_faults`] are reached. Where armed directories
/// overlap, each failure is taken from the first armed guard, in arming order, that holds the log
/// and has one left, and that guard's `failed` counts it. `directory` can also be the path of one log that stands by then:
/// the guard holds that log alone.
///
/// # Panics
///
/// Panics when `directory` cannot be resolved.
#[must_use = "the fault is cleared when the guard drops"]
pub fn fail_log_syncs(directory: &Path, count: usize) -> LogSyncFault {
    fail_log_syncs_behind(directory, 0, count)
}

/// Fails syncs as [`fail_log_syncs`] does, behind the next `passing` syncs of those logs that reach this guard, which it
/// hands to the default sync. A commit that restarts the log syncs its header first and its frames last: where the
/// first passes, the frames stand under a synced header.
///
/// A sync reaches the first armed guard of syncs, in arming order, that holds the log and has a failure left, whether
/// that guard fails it or passes it. So an earlier guard takes a sync ahead of this one and leaves `passing` as it is,
/// and while this guard has syncs left to pass, a later one fails none. A guard armed with a `count` of 0 is reached by
/// no sync and passes none. A guard holds a log by the path that `directory` resolved to when it was armed: a test
/// leaves that directory in its place while the guard stands.
///
/// # Panics
///
/// Panics when `directory` cannot be resolved.
#[must_use = "the fault is cleared when the guard drops"]
pub fn fail_log_syncs_behind(directory: &Path, passing: usize, count: usize) -> LogSyncFault {
    let code = ffi::SQLITE_IOERR_FSYNC;
    arm(Call::Sync, code, directory, passing, count)
}

/// Fails the next `count` writes of the logs under `directory` with `SQLITE_FULL`, until the guard drops, counted
/// as [`fail_log_syncs`] counts syncs. A commit writes its frames, and a transaction whose pages outgrow the
/// connection's cache writes some of them ahead of its commit.
///
/// # Panics
///
/// Panics when `directory` cannot be resolved.
#[must_use = "the fault is cleared when the guard drops"]
pub fn fail_log_writes(directory: &Path, count: usize) -> LogSyncFault {
    arm(Call::Write, ffi::SQLITE_FULL, directory, 0, count)
}

/// Fails writes as [`fail_log_writes`] does, each with `SQLITE_CORRUPT`: the commit that writes the frame answers
/// the class of a corrupt page.
///
/// # Panics
///
/// Panics when `directory` cannot be resolved.
#[must_use = "the fault is cleared when the guard drops"]
pub fn corrupt_log_writes(directory: &Path, count: usize) -> LogSyncFault {
    arm(Call::Write, ffi::SQLITE_CORRUPT, directory, 0, count)
}

fn arm(call: Call, code: c_int, directory: &Path, passing: usize, count: usize) -> LogSyncFault {
    let directory = std::fs::canonicalize(directory).expect("a directory the test owns");
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    armed().push(Armed {
        id,
        call,
        code,
        directory,
        passing,
        remaining: count,
        failed: 0,
    });
    LogSyncFault { id }
}

/// An armed fault; dropping it clears the fault.
#[derive(Debug)]
pub struct LogSyncFault {
    id: u64,
}

impl LogSyncFault {
    /// Returns the number of failures charged to this guard.
    #[must_use]
    pub fn failed(&self) -> usize {
        armed()
            .iter()
            .find(|entry| entry.id == self.id)
            .map_or(0, |entry| entry.failed)
    }
}

impl Drop for LogSyncFault {
    fn drop(&mut self) {
        armed().retain(|entry| entry.id != self.id);
    }
}

/// Takes one failure of `call` from the first armed directory that holds the log `name`, if any has one left, and
/// answers its code. A call that such a directory still lets pass takes none.
fn take_failure(call: Call, name: &CStr) -> Option<c_int> {
    let path = Path::new(OsStr::from_bytes(name.to_bytes()));
    let mut armed = armed();
    let entry = armed.iter_mut().find(|entry| {
        entry.call == call && entry.remaining > 0 && path.starts_with(&entry.directory)
    })?;
    if entry.passing > 0 {
        entry.passing -= 1;
        return None;
    }
    entry.remaining -= 1;
    entry.failed += 1;
    Some(entry.code)
}

/// The [`LogSlot`] in `file`'s buffer.
///
/// # Safety
///
/// `file` is a buffer of the layer's `szOsFile` bytes whose base is aligned for a [`LogSlot`], as
/// SQLite allocates a log's file; the slot's rounded offset keeps that alignment.
unsafe fn log_slot(file: *mut ffi::sqlite3_file) -> *mut LogSlot {
    // SAFETY: the slot lies inside the buffer the layer sized, aligned for a `LogSlot`.
    unsafe { file.cast::<u8>().add(layer().slot).cast() }
}

unsafe extern "C" fn open(
    _vfs: *mut ffi::sqlite3_vfs,
    name: ffi::sqlite3_filename,
    file: *mut ffi::sqlite3_file,
    flags: c_int,
    out_flags: *mut c_int,
) -> c_int {
    let default = layer().default;
    // SAFETY: the default VFS opens into the same buffer, which is at least its own size; it is
    // handed its own VFS, whose application data its open reads.
    let rc = unsafe {
        ((*default).xOpen.expect("the default VFS opens files"))(
            default, name, file, flags, out_flags,
        )
    };
    if rc != ffi::SQLITE_OK || flags & ffi::SQLITE_OPEN_WAL == 0 {
        return rc;
    }
    // SAFETY: a successful open leaves the buffer holding a file with the `unix` VFS's static
    // methods table.
    let methods = unsafe { (*file).pMethods };
    // SAFETY: the slot lies in the buffer, past the default VFS's part of it, and is written
    // whole before `pMethods` points into it. SQLite names a log by a nul-terminated full path
    // that stays valid until the file closes, and frees the buffer after its close has called
    // the slot's `xClose` and cleared `pMethods`.
    unsafe {
        let slot = log_slot(file);
        slot.write(LogSlot {
            name,
            default: methods,
            methods: ffi::sqlite3_io_methods {
                xSync: Some(sync),
                xWrite: Some(write),
                ..*methods
            },
        });
        (*file).pMethods = &raw const (*slot).methods;
    }
    rc
}

unsafe extern "C" fn sync(file: *mut ffi::sqlite3_file, flags: c_int) -> c_int {
    // SAFETY: SQLite calls this sync only for a log the layer opened, whose slot it wrote, and
    // only before the log closes.
    let slot = unsafe { &*log_slot(file) };
    // SAFETY: as above, the name is the log's path, valid until the log closes.
    if let Some(code) = take_failure(Call::Sync, unsafe { CStr::from_ptr(slot.name) }) {
        return code;
    }
    // SAFETY: the default table syncs the file the default VFS opened into this buffer.
    unsafe { ((*slot.default).xSync.expect("a log syncs"))(file, flags) }
}

unsafe extern "C" fn write(
    file: *mut ffi::sqlite3_file,
    bytes: *const c_void,
    amount: c_int,
    offset: ffi::sqlite3_int64,
) -> c_int {
    // SAFETY: SQLite calls this write only for a log the layer opened, whose slot it wrote, and
    // only before the log closes.
    let slot = unsafe { &*log_slot(file) };
    // SAFETY: as above, the name is the log's path, valid until the log closes.
    if let Some(code) = take_failure(Call::Write, unsafe { CStr::from_ptr(slot.name) }) {
        return code;
    }
    // SAFETY: the default table writes the caller's `amount` bytes to the file the default VFS
    // opened into this buffer.
    unsafe { ((*slot.default).xWrite.expect("a log is written"))(file, bytes, amount, offset) }
}
