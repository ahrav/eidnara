//! `daemon::store_look::look` reads the stores under a data root and writes nothing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use daemon::store_look::{look, opens_all};
use rusqlite::Connection;

/// Every entry under `root` with its bytes, a directory with none.
fn tree(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut entries = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                entries.insert(path.clone(), None);
                pending.push(path);
            } else {
                entries.insert(path.clone(), std::fs::read(&path).ok());
            }
        }
    }
    entries
}

/// A data root whose two stores this build made and closed.
fn closed_root() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let data_home = dir.path().to_str().unwrap();
    drop(memory_store::MemoryStore::open(&daemon::dev_descriptor_at(data_home)).unwrap());
    drop(kernel::KernelStore::open(dir.path().join("eidnara/context/kernel")).unwrap());
    dir
}

fn memory_file(root: &Path) -> PathBuf {
    root.join("eidnara/context/store.db")
}

fn store<'a>(report: &'a serde_json::Value, name: &str) -> &'a serde_json::Value {
    report["stores"]
        .as_array()
        .unwrap()
        .iter()
        .find(|store| store["store"] == name)
        .unwrap()
}

/// A look through an ordinary connection would make a `-shm` beside a store in WAL mode and take its locks; one that
/// opened the store as the daemon does would claim its fence. The tree is compared whole, names and bytes.
#[test]
fn a_look_leaves_every_name_and_byte_under_the_root() {
    let dir = closed_root();
    let before = tree(dir.path());
    let report = look(dir.path(), None, 0);
    assert_eq!(tree(dir.path()), before);
    assert_eq!(store(&report, "memory")["baseline"]["opens"], true);
    assert_eq!(store(&report, "kernel")["baseline"]["opens"], true);
    assert!(opens_all(&report));
}

/// A look that judged a store by its file's presence, or by the SQLite header alone, would say that it opens.
#[test]
fn a_store_of_another_baseline_is_named_as_one_this_build_refuses() {
    let dir = closed_root();
    let other = "0".repeat(64);
    let conn = Connection::open(memory_file(dir.path())).unwrap();
    conn.execute(
        "UPDATE format_marker SET baseline_sha256 = ?1 WHERE id = 0",
        [&other],
    )
    .unwrap();
    drop(conn);
    let report = look(dir.path(), None, 0);
    let memory = store(&report, "memory");
    assert_eq!(memory["baseline"]["stored"], other);
    assert_eq!(memory["baseline"]["opens"], false);
    assert_eq!(memory["next_start"], serde_json::json!([]));
    assert_eq!(store(&report, "kernel")["baseline"]["opens"], true);
    assert!(!opens_all(&report));
}

/// Three texts beside summaries and two sources of one harness that wait, one of them eight days old against a
/// bound of seven: the look names what a start deletes and which waiting source is past the bound, by counts
/// worked by hand. A read source and an abandoned one are not waiting.
#[test]
fn the_rows_an_earlier_build_left_are_counted_for_the_next_start() {
    let dir = closed_root();
    let day_ms = 24 * 60 * 60 * 1000_i64;
    let now_ms = 100 * day_ms;
    let conn = Connection::open(memory_file(dir.path())).unwrap();
    for seq in 1..=3 {
        conn.execute(
            "INSERT INTO chunk_transcripts (session_id, history_segment_seq, start_ordinal, end_ordinal, created_at_ms, transcript_deflate)
             VALUES ('s', ?1, ?1, ?1, 0, x'00')",
            [seq],
        )
        .unwrap();
    }
    let job = "INSERT INTO memory_capture_jobs (job_id, project, harness, session_id, message_id, role, text, last_error, commit_seq, abandoned_at_ms, created_at_ms)
               VALUES (?1, 'p', 'pi', 's', ?1, 'user', ?2, ?3, ?4, ?5, ?6)";
    type Row<'a> = (
        &'a str,
        &'a str,
        Option<&'a str>,
        Option<i64>,
        Option<i64>,
        i64,
    );
    let rows: [Row<'_>; 4] = [
        ("waits", "a rule", None, None, None, now_ms - day_ms),
        (
            "waits-long",
            "an old rule",
            None,
            None,
            None,
            now_ms - 8 * day_ms,
        ),
        ("read", "", None, Some(7), None, now_ms - day_ms),
        (
            "given-up",
            "",
            Some("source_expired"),
            None,
            Some(now_ms),
            now_ms - 9 * day_ms,
        ),
    ];
    for (id, text, error, commit, abandoned, created) in rows {
        conn.execute(
            job,
            rusqlite::params![id, text, error, commit, abandoned, created],
        )
        .unwrap();
    }
    drop(conn);
    let report = look(dir.path(), None, now_ms);
    assert_eq!(
        store(&report, "memory")["next_start"],
        serde_json::json!([
            {"rows": "chunk_transcripts", "count": 3, "act": "deleted, eight rows a pass"},
            {
                "rows": "memory_capture_jobs",
                "harness": "pi",
                "count": 2,
                "oldest_ms": now_ms - 8 * day_ms,
                "past_the_bound": 1,
                "act": "waits for its project's next request; past the bound, abandoned and its text cleared",
            },
        ])
    );
}

/// The payload that last started here is named from the root's own records, and compared with the asking program.
#[test]
fn the_payload_that_last_started_is_named_and_compared_with_the_asking_program() {
    let dir = closed_root();
    let lifecycle = dir.path().join("eidnara/lifecycle");
    let digest = "a".repeat(64);
    std::fs::create_dir_all(lifecycle.join("generations").join(&digest)).unwrap();
    std::fs::write(
        lifecycle.join("current-profile.json"),
        format!(r#"{{"schema":1,"current":"{digest}"}}"#),
    )
    .unwrap();
    std::fs::write(
        lifecycle
            .join("generations")
            .join(&digest)
            .join("manifest.json"),
        r#"{"schema":1,"files":[{"path":"payload/bin/eidnara-host","sha256":"launcher-sum"}]}"#,
    )
    .unwrap();
    let other = look(dir.path(), Some("another-sum"), 0);
    assert_eq!(other["last_payload"]["digest"], digest);
    assert_eq!(other["last_payload"]["is_this_program"], false);
    let same = look(dir.path(), Some("launcher-sum"), 0);
    assert_eq!(same["last_payload"]["is_this_program"], true);
}

/// A look that compared the marker row alone would say that such a store opens; the open compares the whole schema,
/// and so does the look, for each of the two stores.
#[test]
fn a_store_with_this_builds_marker_and_one_more_table_is_refused() {
    for file in [
        "eidnara/context/store.db",
        "eidnara/context/kernel/kernel.sqlite",
    ] {
        let dir = closed_root();
        let conn = Connection::open(dir.path().join(file)).unwrap();
        conn.execute_batch("CREATE TABLE stray (x)").unwrap();
        drop(conn);
        let report = look(dir.path(), None, 0);
        let (changed, other) = if file.ends_with("store.db") {
            ("memory", "kernel")
        } else {
            ("kernel", "memory")
        };
        assert_eq!(
            store(&report, changed)["baseline"]["opens"],
            false,
            "{file}"
        );
        assert_eq!(
            store(&report, changed)["baseline"]["stored"],
            store(&report, changed)["baseline"]["this_build"],
            "{file}: the marker is this build's"
        );
        assert_eq!(store(&report, other)["baseline"]["opens"], true, "{file}");
        assert!(!opens_all(&report), "{file}");
    }
}

/// A root with no record has no daemon to name; a record whose process stands names a daemon in whose way the look
/// stands, and one whose process is gone names a daemon that was ended without a stop. This test's own process is the
/// one that stands; no process has the highest id a Linux kernel can give plus one.
#[test]
fn a_daemons_record_is_named_with_whether_its_process_stands() {
    let dir = closed_root();
    assert_eq!(look(dir.path(), None, 0)["daemon"], serde_json::Value::Null);
    let run = dir.path().join("eidnara/run");
    std::fs::create_dir_all(&run).unwrap();
    let record = |pid: u64| {
        std::fs::write(
            run.join("host-lifecycle.json"),
            format!(r#"{{"phase":"running","pid":{pid},"payload_manifest_digest":"d"}}"#),
        )
        .unwrap();
        look(dir.path(), None, 0)["daemon"].clone()
    };
    let own = u64::from(std::process::id());
    assert_eq!(
        record(own),
        serde_json::json!({"phase": "running", "pid": own, "process_stands": true, "payload_manifest_digest": "d"})
    );
    let none = (1_u64 << 22) + 1;
    assert_eq!(record(none)["process_stands"], false);
}
