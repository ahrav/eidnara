use rusqlite::{Connection, OpenFlags};

/// A connection of another opener that holds a read transaction on the kernel store `database`. A store closed while
/// it stands leaves its log as it is: the store's writer is not the family's last connection, and this one, which is
/// read-only, can neither checkpoint the log nor remove it when it is dropped behind that close.
pub fn reader_across_a_close(database: &std::path::Path) -> Connection {
    let reader = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    reader
        .execute_batch("BEGIN; SELECT COUNT(*) FROM commit_log;")
        .unwrap();
    reader
}
