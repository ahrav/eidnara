//! One look at the stores under a data root that writes nothing: for each store file, whether this build opens
//! it, and what this build's next start does to rows that an earlier build left there.
//!
//! A store carries the digest of its baseline and no name of the build that wrote a row, so two builds of one
//! baseline open each other's files without a word. The look answers ahead of a start what the start would only
//! show afterwards. It opens each file with [`storage::immutable_uri`]: no lock is taken, no `-shm` is made, a
//! `-wal` that stands beside the file is left unread and reported, and no byte under the root changes.

use std::path::{Path, PathBuf};

use memory_store::memory_capture::CAPTURE_UNPREPARED_MAX_AGE_MS;
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};

use crate::DEFAULT_MODULE_ID;

/// The file of the Memory Store under `data_root`, as [`crate::dev_descriptor_at`] names it.
fn memory_store_path(data_root: &Path) -> PathBuf {
    data_root
        .join("eidnara")
        .join(DEFAULT_MODULE_ID)
        .join("store.db")
}

fn immutable(path: &Path) -> rusqlite::Result<Connection> {
    Connection::open_with_flags(
        storage::immutable_uri(path),
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI,
    )
}

fn bytes_of(path: &Path) -> Option<u64> {
    std::fs::metadata(path).ok().map(|file| file.len())
}

/// The file's size, the size of a log beside it, the baseline digest it stores beside this build's, the verdict of
/// `opens`, which is the judgement of the store's own open, and `next`'s account of what a start would do, where the
/// store opens. A refusal is given in the store's own words.
fn store(
    name: &str,
    path: &Path,
    marker_sql: &str,
    this_build: Option<String>,
    opens: impl FnOnce(&Connection) -> Result<(), String>,
    next: impl FnOnce(&Connection) -> rusqlite::Result<Vec<Value>>,
) -> Value {
    let Some(bytes) = bytes_of(path) else {
        return json!({"store": name, "path": path, "state": "absent"});
    };
    let mut log = path.as_os_str().to_owned();
    log.push("-wal");
    let log_bytes = bytes_of(Path::new(&log)).unwrap_or(0);
    let read = immutable(path).and_then(|conn| {
        let stored: Option<String> = conn.query_row(marker_sql, [], |row| row.get(0)).ok();
        let refusal = opens(&conn).err();
        let next_start = if refusal.is_none() {
            next(&conn)?
        } else {
            Vec::new()
        };
        Ok((stored, refusal, next_start))
    });
    match read {
        Ok((stored, refusal, next_start)) => json!({
            "store": name,
            "path": path,
            // A log that holds frames says that the last daemon did not close the store; its rows are not counted here.
            "state": if log_bytes > 0 { "log_stands" } else { "closed" },
            "bytes": bytes,
            "log_bytes": log_bytes,
            "baseline": {"stored": stored, "this_build": this_build, "opens": refusal.is_none(), "refusal": refusal},
            "next_start": next_start,
        }),
        Err(error) => json!({
            "store": name,
            "path": path,
            "state": "unreadable",
            "bytes": bytes,
            "log_bytes": log_bytes,
            "error": error.to_string(),
        }),
    }
}

/// What this build's start does to the rows of the Memory Store that an earlier build left: the texts beside the
/// summaries, which `MemoryStore::delete_some_old_texts` deletes, and the sources that wait to be read for memory.
fn memory_next_start(conn: &Connection, now_ms: i64) -> rusqlite::Result<Vec<Value>> {
    let mut acts = Vec::new();
    let old_texts: i64 = conn.query_row("SELECT count(*) FROM chunk_transcripts", [], |row| {
        row.get(0)
    })?;
    if old_texts > 0 {
        acts.push(json!({"rows": "chunk_transcripts", "count": old_texts, "act": "deleted, eight rows a pass"}));
    }
    let bound = now_ms.saturating_sub(CAPTURE_UNPREPARED_MAX_AGE_MS);
    let mut waiting = conn.prepare(
        "SELECT harness, count(*), min(created_at_ms), sum(created_at_ms < ?1) FROM memory_capture_jobs
          WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL GROUP BY harness ORDER BY harness",
    )?;
    let rows = waiting.query_map([bound], |row| {
        Ok(json!({
            "rows": "memory_capture_jobs",
            "harness": row.get::<_, String>(0)?,
            "count": row.get::<_, i64>(1)?,
            "oldest_ms": row.get::<_, i64>(2)?,
            "past_the_bound": row.get::<_, i64>(3)?,
            "act": "waits for its project's next request; past the bound, abandoned and its text cleared",
        }))
    })?;
    for row in rows {
        acts.push(row?);
    }
    Ok(acts)
}

/// The payload that last started a daemon under `data_root`, by `lifecycle/current-profile.json` and that
/// generation's manifest: the one trace on disk of which build ran here.
fn last_payload(data_root: &Path, this_program_sha256: Option<&str>) -> Value {
    let lifecycle = data_root.join("eidnara").join("lifecycle");
    let read = |path: PathBuf| -> Option<Value> {
        serde_json::from_slice(&std::fs::read(path).ok()?).ok()
    };
    let Some(digest) = read(lifecycle.join(host_runtime::generation::CURRENT_PROFILE_NAME))
        .and_then(|profile| profile["current"].as_str().map(str::to_owned))
    else {
        return Value::Null;
    };
    let launcher = read(
        lifecycle
            .join("generations")
            .join(&digest)
            .join("manifest.json"),
    )
    .and_then(|manifest| manifest["files"][0]["sha256"].as_str().map(str::to_owned));
    let is_this_program = launcher
        .as_deref()
        .zip(this_program_sha256)
        .map(|(launcher, own)| launcher == own);
    json!({"digest": digest, "launcher_sha256": launcher, "is_this_program": is_this_program})
}

/// The record that a daemon keeps under the root while it runs, and whether its process still stands. A stop removes
/// `run/host-lifecycle.json`, so a record that is read names a daemon that runs, behind whose logs the counts of this
/// look stand, or one that was ended without a stop. The kernel may have given the process id to another program.
fn daemon_record(data_root: &Path) -> Value {
    let read = std::fs::read(data_root.join("eidnara/run/host-lifecycle.json"));
    let Some(record) = read
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
    else {
        return Value::Null;
    };
    let pid = record["pid"].as_u64();
    let stands = pid.is_some_and(|pid| Path::new("/proc").join(pid.to_string()).exists());
    json!({
        "phase": record["phase"],
        "pid": pid,
        "process_stands": stands,
        "payload_manifest_digest": record["payload_manifest_digest"],
    })
}

/// The look at `data_root`. `this_program_sha256` is the SHA-256 of the program that asks, where it could read its
/// own file; `now_ms` dates the waiting sources.
pub fn look(data_root: &Path, this_program_sha256: Option<&str>, now_ms: i64) -> Value {
    let memory = memory_store_path(data_root);
    let kernel = memory.with_file_name("kernel").join("kernel.sqlite");
    json!({
        "schema": "eidnara.stores/v1",
        "data_root": data_root,
        "daemon": daemon_record(data_root),
        "last_payload": last_payload(data_root, this_program_sha256),
        "stores": [
            store(
                "memory",
                &memory,
                "SELECT baseline_sha256 FROM format_marker WHERE id = 0",
                Some(memory_store::baseline_digest()),
                |conn| memory_store::verify_closed_store(conn).map_err(|refusal| refusal.to_string()),
                |conn| memory_next_start(conn, now_ms),
            ),
            store(
                "kernel",
                &kernel,
                "SELECT schema_digest FROM kernel_format_marker WHERE singleton = 1",
                kernel::kernel_baseline_digest().ok().map(str::to_owned),
                |_| match kernel::closed_store_is_this_builds(&kernel) {
                    Ok(true) => Ok(()),
                    Ok(false) => Err("the schema is not this build's".to_owned()),
                    Err(error) => Err(format!("{error:?}")),
                },
                |_| Ok(Vec::new()),
            ),
        ],
    })
}

/// Whether each store that stands under the root is one this build opens.
pub fn opens_all(look: &Value) -> bool {
    look["stores"].as_array().is_some_and(|stores| {
        stores
            .iter()
            .all(|store| store["state"] == "absent" || store["baseline"]["opens"] == true)
    })
}
