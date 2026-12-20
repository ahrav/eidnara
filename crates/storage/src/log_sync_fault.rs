//! A file layer for tests that fails the sync of a SQLite write-ahead log on request.
//!
//! [`install_log_sync_faults`] registers, as the process's default, a copy of the default VFS
//! whose open gives each file opened as a log a copy of its methods table with its own sync.
//! That sync fails with `SQLITE_IOERR_FSYNC` while a [`LogSyncFault`] armed for a directory that
//! holds the log has failures left, and otherwise calls the default sync. The frames written
//! before a failed sync stay in the file, so a test can show what a reopen recovers from them.
//! The layer does not model a device that then loses them: power loss, or a cache that drops a
//! page whose write-back failed. Only connections opened after the install pass through the
//! layer, and a log outside every armed directory behaves as it does without it.
#![cfg(all(feature = "sqlite", feature = "test-support", unix))]

use std::ffi::{CStr, OsStr, c_char, c_int};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, Once, OnceLock, PoisonError};

use rusqlite::ffi;

/// What the layer keeps in a log's file buffer, past the default VFS's part of it: the log's
/// name, which SQLite keeps valid and unchanged until the file closes, and the methods table the
/// default VFS opened it with.
#[repr(C)]
struct LogSlot {
    name: *const c_char,
    default: *const ffi::sqlite3_io_methods,
}

/// The default VFS, and the offset of a log's [`LogSlot`] in its file buffer.
struct Layer {
    default: *mut ffi::sqlite3_vfs,
    slot: usize,
}

// SAFETY: the default VFS is registered for the process's life and SQLite calls it from any
// thread; the layer reads the pointer and never writes through it.
unsafe impl Send for Layer {}
// SAFETY: as for `Send`.
unsafe impl Sync for Layer {}

static LAYER: OnceLock<Layer> = OnceLock::new();

/// The methods tables made so far, keyed by the address of the default table each copies.
/// They live as long as the process, since an open log points at one.
static TABLES: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());

struct Armed {
    id: u64,
    directory: PathBuf,
    remaining: usize,
    failed: usize,
}

static ARMED: Mutex<Vec<Armed>> = Mutex::new(Vec::new());
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

fn armed() -> MutexGuard<'static, Vec<Armed>> {
    ARMED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn layer() -> &'static Layer {
    LAYER.get_or_init(|| {
        // SAFETY: `sqlite3_vfs_find` initializes the library and returns the registered default,
        // which SQLite keeps for the process's life.
        let default = unsafe { ffi::sqlite3_vfs_find(std::ptr::null()) };
        assert!(!default.is_null(), "SQLite has no default VFS");
        // SAFETY: `default` is a live, registered VFS.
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
/// # Panics
///
/// Panics when SQLite has no default VFS or refuses the registration.
pub fn install_log_sync_faults() {
    static REGISTERED: Once = Once::new();
    REGISTERED.call_once(|| {
        let layer = layer();
        // SAFETY: `layer.default` is a live, registered VFS.
        let mut vfs = unsafe { *layer.default };
        vfs.szOsFile = c_int::try_from(layer.slot + std::mem::size_of::<LogSlot>())
            .expect("a file size that fits");
        vfs.pNext = std::ptr::null_mut();
        vfs.zName = c"eidnara-log-sync-fault".as_ptr();
        vfs.xOpen = Some(open);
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
/// The logs under one armed directory share the count, and `usize::MAX` holds the fault for the
/// guard's whole life. A fault reaches only logs opened after [`install_log_sync_faults`].
///
/// # Panics
///
/// Panics when `directory` cannot be resolved.
#[must_use = "the fault is cleared when the guard drops"]
pub fn fail_log_syncs(directory: &Path, count: usize) -> LogSyncFault {
    let directory = std::fs::canonicalize(directory).expect("a directory the test owns");
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    armed().push(Armed {
        id,
        directory,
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
    /// How many log syncs this fault has failed so far.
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

/// Takes one failure from the first armed directory that holds `path`, if any has one left.
fn take_failure(path: &Path) -> bool {
    let mut armed = armed();
    let Some(entry) = armed
        .iter_mut()
        .find(|entry| entry.remaining > 0 && path.starts_with(&entry.directory))
    else {
        return false;
    };
    entry.remaining -= 1;
    entry.failed += 1;
    true
}

/// The layer's table for logs whose default table is `default`, made on first use: a copy with
/// this layer's sync.
fn log_methods(default: *const ffi::sqlite3_io_methods) -> *const ffi::sqlite3_io_methods {
    let mut tables = TABLES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, table)) = tables.iter().find(|(key, _)| *key == default as usize) {
        return *table as *const ffi::sqlite3_io_methods;
    }
    // SAFETY: `default` is the live table the default VFS gave an open file; SQLite's tables are
    // static.
    let mut methods = unsafe { *default };
    methods.xSync = Some(sync);
    let table: *const ffi::sqlite3_io_methods = Box::leak(Box::new(methods));
    tables.push((default as usize, table as usize));
    table
}

/// The [`LogSlot`] in `file`'s buffer.
///
/// # Safety
///
/// `file` is a buffer of the layer's `szOsFile` bytes, as SQLite allocates it.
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
    // SAFETY: a successful open leaves the buffer holding a file with its methods table.
    let methods = unsafe { (*file).pMethods };
    if methods.is_null() {
        return rc;
    }
    // SAFETY: the slot lies in the buffer, past the default VFS's part of it; SQLite names a log
    // by a nul-terminated full path that stays valid until the file closes.
    unsafe {
        log_slot(file).write(LogSlot {
            name: name.cast::<c_char>(),
            default: methods,
        });
        (*file).pMethods = log_methods(methods);
    }
    rc
}

unsafe extern "C" fn sync(file: *mut ffi::sqlite3_file, flags: c_int) -> c_int {
    // SAFETY: SQLite calls this sync only for a log the layer opened, whose slot it wrote, and
    // only before the log closes.
    let slot = unsafe { &*log_slot(file) };
    // SAFETY: as above, the name is the log's path, valid until the log closes.
    let name = unsafe { CStr::from_ptr(slot.name) };
    if take_failure(Path::new(OsStr::from_bytes(name.to_bytes()))) {
        return ffi::SQLITE_IOERR_FSYNC;
    }
    // SAFETY: the default table syncs the file the default VFS opened into this buffer.
    unsafe { ((*slot.default).xSync.expect("a log syncs"))(file, flags) }
}
