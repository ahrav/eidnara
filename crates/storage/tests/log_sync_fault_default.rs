#![cfg(all(feature = "sqlite", feature = "test-support", unix))]
//! The log sync fault layer wraps SQLite's built-in `unix` VFS alone. This binary holds one test,
//! since the test registers another VFS as the process's default.

use rusqlite::ffi;
use storage::log_sync_fault::install_log_sync_faults;

#[test]
fn the_fault_layer_refuses_a_default_vfs_other_than_the_built_in_unix_vfs() {
    // SAFETY: the C string literal supplies a valid NUL-terminated VFS name for the call.
    let unix = unsafe { ffi::sqlite3_vfs_find(c"unix".as_ptr()) };
    assert!(!unix.is_null());
    // SAFETY: `unix` points to SQLite's process-lifetime VFS. `Box::leak` keeps the copy alive
    // throughout its registration.
    let rc = unsafe {
        let mut other = *unix;
        other.pNext = std::ptr::null_mut();
        other.zName = c"another-default".as_ptr();
        ffi::sqlite3_vfs_register(Box::leak(Box::new(other)), 1)
    };
    assert_eq!(rc, ffi::SQLITE_OK);

    assert!(std::panic::catch_unwind(install_log_sync_faults).is_err());
    // SAFETY: the C string literal supplies a valid NUL-terminated VFS name for the call.
    let layer = unsafe { ffi::sqlite3_vfs_find(c"eidnara-log-sync-fault".as_ptr()) };
    assert!(layer.is_null(), "a refused install registers no layer");

    // SAFETY: the built-in `unix` VFS that `unix` names stays valid throughout its registration.
    assert_eq!(
        unsafe { ffi::sqlite3_vfs_register(unix, 1) },
        ffi::SQLITE_OK
    );
    install_log_sync_faults();
    // SAFETY: the C string literal supplies a valid NUL-terminated VFS name for the call.
    let layer = unsafe { ffi::sqlite3_vfs_find(c"eidnara-log-sync-fault".as_ptr()) };
    assert!(
        !layer.is_null(),
        "an install behind a refused one registers the layer"
    );
}
