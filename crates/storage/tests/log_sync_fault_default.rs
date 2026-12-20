#![cfg(all(feature = "sqlite", feature = "test-support", unix))]
//! The log sync fault layer wraps SQLite's built-in `unix` VFS alone. This binary holds one test,
//! since the test makes another VFS the process's default.

use rusqlite::ffi;
use storage::log_sync_fault::install_log_sync_faults;

#[test]
fn the_fault_layer_refuses_a_default_vfs_other_than_the_built_in_unix_vfs() {
    // SAFETY: each C string literal supplies a valid NUL-terminated VFS name for its call.
    let (unix, other) = unsafe {
        (
            ffi::sqlite3_vfs_find(c"unix".as_ptr()),
            ffi::sqlite3_vfs_find(c"unix-none".as_ptr()),
        )
    };
    assert!(!unix.is_null() && !other.is_null());
    // SAFETY: `other` is SQLite's built-in `unix-none` VFS, registered for the process's life.
    assert_eq!(
        unsafe { ffi::sqlite3_vfs_register(other, 1) },
        ffi::SQLITE_OK
    );

    // SAFETY: this process registers SQLite's own VFSes alone, and unregisters and frees none.
    assert!(std::panic::catch_unwind(|| unsafe { install_log_sync_faults() }).is_err());
    // SAFETY: the C string literal supplies a valid NUL-terminated VFS name for the call.
    let layer = unsafe { ffi::sqlite3_vfs_find(c"eidnara-log-sync-fault".as_ptr()) };
    assert!(layer.is_null(), "a refused install registers no layer");

    // SAFETY: the built-in `unix` VFS that `unix` names stays valid throughout its registration.
    assert_eq!(
        unsafe { ffi::sqlite3_vfs_register(unix, 1) },
        ffi::SQLITE_OK
    );
    // SAFETY: as for the refused install above; the default is the built-in `unix` VFS again.
    unsafe { install_log_sync_faults() };
    // SAFETY: the C string literal supplies a valid NUL-terminated VFS name for the call.
    let layer = unsafe { ffi::sqlite3_vfs_find(c"eidnara-log-sync-fault".as_ptr()) };
    assert!(
        !layer.is_null(),
        "an install behind a refused one registers the layer"
    );
}
