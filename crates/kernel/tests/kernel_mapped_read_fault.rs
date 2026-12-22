#![cfg(target_os = "linux")]
//! A read behind a page that the store's file no longer holds.
//!
//! Each pooled reader maps the database file (`READER_MMAP_BYTES` in `crates/kernel/src/open.rs`), so a page of
//! that file reaches a read with no system call. A fault on a mapped page that the kernel cannot serve therefore
//! has no error to return: the kernel raises `SIGBUS`, and the process that holds the store ends, with every
//! route and every project it serves. A device's read error behind a page that is not cached is such a fault, and
//! a test cannot make one without privilege. The file shortened under the mapping is the other, and this test
//! makes that one. A positioned read of the same file returns an error, or a short page, to the store.
//!
//! The store's process here is a child of the test, this binary run again, so that its end is the test's to read.
//! The test asks one thing of the read behind the fault: it returns, with rows or with an error, and its process
//! lives. On the tree the test was written against, the child ends by `SIGBUS`.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use kernel::{CommitIntent, DomainSpec, KernelError, KernelStore, Sensitivity};
use rusqlite::Connection;

/// The domains the store holds, enough that the file holds pages past its first.
const RECORDS: i64 = 64;

/// The bytes the file keeps behind the fault: one page of the smallest size SQLite writes by default.
const KEPT_BYTES: u64 = 4_096;

/// The store's root, which the child reads from its environment; without it the child's test is a direct run.
const CHILD_ROOT: &str = "KERNEL_MAPPED_READ_FAULT_ROOT";

/// The mark of a line the child writes for the parent.
const SAID: &str = "mapped-read-fault:";

const WAIT: Duration = Duration::from_secs(60);

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "mapped-read-fault".to_string(),
        operation_key: key.to_string(),
        request_digest: "d".repeat(64),
        actor: "test".to_string(),
        cause: "mapped-read-fault".to_string(),
    }
}

fn insert_domain(store: &KernelStore, index: i64) -> Result<(), KernelError> {
    let receipt = store.commit(intent(&format!("domain-{index}")), |envelope| {
        envelope.insert_domain(DomainSpec {
            domain_id: format!("domain-{index}"),
            object_id: format!("object-{index}"),
            name: format!("name-{index}"),
            source_kind: "fixture".to_string(),
            source_id: format!("source-{index}"),
            source_revision: index,
            sensitivity: Sensitivity::Normal,
        })?;
        Ok(String::new())
    });
    receipt.map(|_| ())
}

fn objects() -> Vec<String> {
    (0..RECORDS)
        .map(|index| format!("object-{index}"))
        .collect()
}

fn say(line: &str) {
    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "{SAID} {line}").unwrap();
    stdout.flush().unwrap();
}

/// The store's process: run again by the parent with `--exact`; a direct run returns early. It reads the store
/// through its pooled readers, says it is ready, waits for one line of its input, reads once more and says how
/// that read ended.
#[test]
fn store_child_run_again_by_the_parent() {
    let Some(root) = std::env::var_os(CHILD_ROOT) else {
        return;
    };
    let store = KernelStore::open(PathBuf::from(root)).unwrap();
    let ids = objects();
    // More reads than the pool holds readers, so every reader has read the pages the last read visits.
    for _ in 0..8 {
        let (_, states) = store.object_states(&ids).unwrap();
        assert!(
            states.iter().all(Option::is_some),
            "the store holds every record"
        );
    }
    say("ready");
    let mut go = String::new();
    std::io::stdin().lock().read_line(&mut go).unwrap();
    match store.object_states(&ids) {
        Ok(_) => say("read returned rows"),
        Err(_) => say("read returned an error"),
    }
}

/// A store whose file was shortened under its readers answers the next read, and its process lives.
///
/// The wrong implementation this rejects: a reader that takes the file's pages from a mapping, whose fault on a
/// page the file no longer holds ends the process by `SIGBUS` before the read can return anything.
#[test]
fn a_read_behind_a_page_the_file_no_longer_holds_returns_and_its_process_lives() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("store");
    let db = {
        let store = KernelStore::open(&root).unwrap();
        for index in 0..RECORDS {
            insert_domain(&store, index).unwrap();
        }
        store.db_path_for_test().to_path_buf()
    };
    // Every page moves from the log into the file, so the child's reads take them from the file.
    {
        let connection = Connection::open(&db).unwrap();
        let busy: i64 = connection
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
            .unwrap();
        assert_eq!(busy, 0, "the checkpoint ran to its end");
    }
    let whole = std::fs::metadata(&db).unwrap().len();
    assert!(
        whole >= 8 * KEPT_BYTES,
        "the file holds {whole} bytes, too few to lose a page a read visits"
    );

    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "store_child_run_again_by_the_parent",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD_ROOT, &root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (lines, said) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            // The test runner writes the test's name ahead of its first line, on that line.
            if let Some((_, line)) = line.split_once(SAID) {
                let _ = lines.send(line.trim().to_owned());
            }
        }
    });
    let ready = said.recv_timeout(WAIT);
    if ready.as_deref() != Ok("ready") {
        let _ = child.kill();
        let status = child.wait().unwrap();
        panic!("the store's process did not read its store: {ready:?}, {status}");
    }

    std::fs::OpenOptions::new()
        .write(true)
        .open(&db)
        .unwrap()
        .set_len(KEPT_BYTES)
        .unwrap();
    // The write fails where the child has ended already; its status below says how.
    let _ = child.stdin.take().unwrap().write_all(b"go\n");

    let until = Instant::now() + WAIT;
    let status = loop {
        match child.try_wait().unwrap() {
            Some(status) => break status,
            None if Instant::now() < until => std::thread::sleep(Duration::from_millis(5)),
            None => {
                let _ = child.kill();
                let _ = child.wait();
                panic!("the store's process neither answered the read nor ended");
            }
        }
    };
    let answer = said.recv_timeout(Duration::from_secs(5)).ok();
    assert!(
        status.signal().is_none(),
        "the store's process was ended by signal {:?} at a read behind a page its file no longer holds, \
         with {} of {whole} bytes left; the read said {answer:?}",
        status.signal(),
        KEPT_BYTES
    );
    assert!(status.success(), "the store's process ended with {status}");
    assert!(
        answer
            .as_deref()
            .is_some_and(|said| said.starts_with("read returned")),
        "the read behind the fault returned nothing: {answer:?}"
    );
}
