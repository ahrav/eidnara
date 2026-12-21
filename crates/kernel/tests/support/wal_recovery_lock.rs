use rusqlite::Connection;

/// What a connection outside the pool holds while it recovers the WAL index: the index's write, checkpoint and
/// recovery locks, taken through the file's own lock method as SQLite's recovery takes them, over an index whose
/// header needs recovery. While it is held a reader's first statement answers `SQLITE_BUSY`; once it goes, the
/// next reader recovers the header itself and reads on. The lock stands for the connections of this process alone:
/// closing the descriptor the header is damaged through drops the process's file locks on the index, and SQLite's
/// own table of the index's locks, which the process's connections share, goes on refusing them.
pub struct WalRecoveryLock {
    holder: Connection,
}

impl WalRecoveryLock {
    /// The write, checkpoint and recovery locks are the index's first three.
    const HELD: std::ffi::c_int = 3;

    fn shm_lock(&self, flags: std::ffi::c_int) -> std::ffi::c_int {
        use rusqlite::ffi;
        let mut file: *mut ffi::sqlite3_file = std::ptr::null_mut();
        // SAFETY: `holder` is an open connection whose main database is in WAL mode and has read through its
        // index, so the file-pointer control yields its live `sqlite3_file`, whose method table carries
        // `xShmLock`; the call names locks inside the index's eight.
        unsafe {
            let rc = ffi::sqlite3_file_control(
                self.holder.handle(),
                c"main".as_ptr(),
                ffi::SQLITE_FCNTL_FILE_POINTER,
                (&raw mut file).cast(),
            );
            assert_eq!(rc, ffi::SQLITE_OK);
            let lock = (*(*file).pMethods)
                .xShmLock
                .expect("a WAL database's file locks its index");
            lock(file, 0, Self::HELD, flags | ffi::SQLITE_SHM_EXCLUSIVE)
        }
    }

    pub fn hold(root: &std::path::Path) -> Self {
        use std::os::unix::fs::FileExt;
        let holder = Connection::open(root.join("kernel.sqlite")).unwrap();
        holder
            .query_row("SELECT COUNT(*) FROM commit_log", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap();
        let lock = Self { holder };
        assert_eq!(
            lock.shm_lock(rusqlite::ffi::SQLITE_SHM_LOCK),
            rusqlite::ffi::SQLITE_OK
        );
        // The header's second copy no longer equals its first, as a writer that died between the two leaves it,
        // so a reader must recover the index before it reads. The store is this process's alone.
        std::fs::OpenOptions::new()
            .write(true)
            .open(root.join("kernel.sqlite-shm"))
            .unwrap()
            .write_all_at(&[0; 48], 48)
            .unwrap();
        lock
    }

    pub fn release(self) {
        assert_eq!(
            self.shm_lock(rusqlite::ffi::SQLITE_SHM_UNLOCK),
            rusqlite::ffi::SQLITE_OK
        );
    }
}
