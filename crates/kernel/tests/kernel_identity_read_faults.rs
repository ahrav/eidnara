//! A read of the store's log that fails under a statement of the identity check at an open.
//!
//! This file holds one test, which so has a process of its own under every runner. The bundled SQLite keeps one page
//! cache for all the connections of a process, and a connection whose cache is full takes the page that any of them
//! used longest ago. The test has the classifying connection read its pages anew at each statement, so no other
//! test's connections may lend it theirs.

use kernel::{KernelError, KernelStore};
use rusqlite::Connection;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use std::fs;

/// A read that fails under a statement of the identity check makes the store unavailable, and no store that this
/// build cannot use, at each statement that reads the file: the check of the pages, whose compiling reads the
/// schema, and the five behind it, which read again what a cache smaller than the store has let go. The main file
/// keeps its bytes, the open adds nothing to the log, and the store opens once its log can be read.
///
/// The failed read is a short read of the log. `VACUUM` puts every page of the store into the log, where a reader's
/// snapshot holds them, and the log is cut to its header ahead of the first statement or when the statement named
/// is compiled. Behind the first statement the cache of the classifying connection holds one page, and the next
/// statement behind the cut is denied, so a statement that met no failed read fails its case too. With the same cache
/// and the whole log, the store opens.
///
/// Fails a statement whose failed read is told as a store whose identity cannot be established.
#[test]
fn a_short_read_of_the_log_under_any_statement_of_the_identity_check_is_an_io_failure() {
    const SMALL_CACHE: &str = "PRAGMA cache_size=1; PRAGMA shrink_memory;";
    const MARKER: (&str, &str) = ("kernel_format_marker", "format_epoch");
    // A statement behind the first is known by a column it is the first to read, and the inventory's by the marker's
    // rows read ahead of it. Behind none, the log is cut ahead of the first statement. The authorizer has the
    // schema's table under its older name.
    let statements: [(&str, &[(&str, &str)]); 6] = [
        ("the check of the pages", &[]),
        ("the marker's presence", &[("sqlite_master", "name")]),
        ("the marker's rows", &[MARKER]),
        ("the inventory", &[MARKER, ("sqlite_master", "name")]),
        ("the digest", &[("sqlite_master", "sql")]),
        ("the commit position", &[("commit_log", "commit_seq")]),
    ];
    for (statement, reads) in statements {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        drop(KernelStore::open(&root).unwrap());
        let (main, log) = (root.join("kernel.sqlite"), root.join("kernel.sqlite-wal"));
        let reader = Connection::open(&main).unwrap();
        let snapshot = "BEGIN; SELECT COUNT(*) FROM commit_log;";
        reader.execute_batch(snapshot).unwrap();
        let vacuumed = Connection::open(&main).and_then(|writer| writer.execute_batch("VACUUM;"));
        vacuumed.unwrap();
        let [kept_main, kept_log] = [&main, &log].map(|file| fs::read(file).unwrap());
        assert!(kept_log.len() > kept_main.len(), "the log holds every page");

        let cut_log = log.clone();
        let cut = move || {
            let log = fs::OpenOptions::new().write(true).open(&cut_log).unwrap();
            log.set_len(32).unwrap();
        };
        KernelStore::before_next_classification_for_test(move |conn| {
            let mut ahead = reads;
            if ahead.is_empty() {
                return cut();
            }
            conn.execute_batch(SMALL_CACHE).unwrap();
            let compiled = move |context: AuthContext<'_>| match context.action {
                AuthAction::Read {
                    table_name,
                    column_name,
                } if ahead.first() == Some(&(table_name, column_name)) => {
                    ahead = &ahead[1..];
                    if ahead.is_empty() {
                        cut();
                    }
                    Authorization::Allow
                }
                // Behind the cut the statement named has run to its end: the next one, or the commit, is refused.
                AuthAction::Select | AuthAction::Pragma { .. } | AuthAction::Transaction { .. }
                    if ahead.is_empty() =>
                {
                    Authorization::Deny
                }
                _ => Authorization::Allow,
            };
            conn.authorizer(Some(compiled)).unwrap();
        });
        assert_eq!(
            KernelStore::open(&root).map(drop),
            Err(KernelError::Io),
            "{statement}"
        );
        assert_eq!(fs::read(&log).unwrap(), kept_log[..32], "{statement}");
        assert_eq!(fs::read(&main).unwrap(), kept_main, "{statement}");

        fs::write(&log, &kept_log).unwrap();
        KernelStore::before_next_classification_for_test(|conn| {
            conn.execute_batch(SMALL_CACHE).unwrap();
        });
        assert_eq!(KernelStore::open(&root).map(drop), Ok(()), "{statement}");
    }
}
