//! evprobe <data home copy>: every evidence row of the copy's Kernel, live or ended, with what
//! `KernelStore::read_artifact` answers for its evidence id and digest, whether its object file stands, and the
//! source descriptors that name it. One JSON line a row. The copy is opened as a store of its own, as the tree's
//! test `workspace_lifecycle/evidence.rs` opens a copied home.
use std::path::{Path, PathBuf};

use kernel::{ArtifactHandle, KernelStore};
use rusqlite::{Connection, OpenFlags};
use serde_json::json;

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut ahead_days: Option<i64> = None;
    if args.first().is_some_and(|first| first == "--collect") {
        ahead_days = Some(args[1].parse().expect("days ahead"));
        args.drain(..2);
    }
    let home = PathBuf::from(args.first().expect("the copy of a data home"));
    let kernel_root = home.join("eidnara/context/kernel");
    let database = kernel_root.join("kernel.sqlite");
    let rows = evidence_rows(&database);
    let store = KernelStore::open(&kernel_root);
    let store = match store {
        Ok(store) => store,
        Err(error) => {
            println!("{}", json!({"open": format!("{error:?}")}));
            std::process::exit(3);
        }
    };
    if let Some(days) = ahead_days {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("a clock")
            .as_millis() as i64;
        let then = now + days * 24 * 60 * 60 * 1000;
        let expiry = store.expire_harness_captures(then);
        let collected = store.run_staging_maintenance(then);
        println!(
            "{}",
            json!({"ahead_days": days, "expiry": format!("{expiry:?}"), "maintenance": format!("{collected:?}")})
        );
    }
    // The rows are read again behind a sweep, which ends rows.
    let rows = if ahead_days.is_some() { evidence_rows(&database) } else { rows };
    for row in rows {
        let handle = ArtifactHandle {
            digest: row.digest.clone(),
            evidence_id: row.evidence_id.clone(),
        };
        let read = match store.read_artifact(&handle) {
            Ok(bytes) => format!("bytes:{}", bytes.len()),
            Err(error) => format!("refused:{:?}", error.kind()),
        };
        let object = object_file(&kernel_root, &row.digest);
        println!(
            "{}",
            json!({
                "evidence_id": row.evidence_id,
                "object_id": row.object_id,
                "digest": row.digest,
                "bytes": row.byte_length,
                "class": row.retention_class,
                "retain_until": row.retain_until,
                "created": row.created,
                "ended": row.ended,
                "read": read,
                "object_file": object,
                "descriptors": row.descriptors,
                "cited_by": row.cited_by,
            })
        );
    }
}

struct Row {
    evidence_id: String,
    object_id: String,
    digest: String,
    byte_length: i64,
    retention_class: String,
    retain_until: Option<i64>,
    created: i64,
    ended: Option<i64>,
    descriptors: Vec<serde_json::Value>,
    cited_by: Vec<serde_json::Value>,
}

fn evidence_rows(database: &Path) -> Vec<Row> {
    let connection = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("the copy's kernel.sqlite");
    let mut statement = connection
        .prepare(
            "SELECT evidence_id,object_id,artifact_digest,byte_length,retention_class,retain_until,
                    created_commit_seq,invalidated_commit_seq
             FROM evidence_meta ORDER BY created_commit_seq,evidence_id",
        )
        .expect("evidence_meta");
    let rows = statement
        .query_map([], |row| {
            Ok(Row {
                evidence_id: row.get(0)?,
                object_id: row.get(1)?,
                digest: row.get(2)?,
                byte_length: row.get(3)?,
                retention_class: row.get(4)?,
                retain_until: row.get(5)?,
                created: row.get(6)?,
                ended: row.get(7)?,
                descriptors: Vec::new(),
                cited_by: Vec::new(),
            })
        })
        .expect("rows")
        .collect::<Result<Vec<_>, _>>()
        .expect("each row");
    let mut rows = rows;
    for row in &mut rows {
        let mut observations = connection
            .prepare(
                "SELECT object_id,observation_kind,observation_payload,created_commit_seq,invalidated_commit_seq
                 FROM observations WHERE evidence_id=?1 ORDER BY created_commit_seq",
            )
            .expect("observations");
        let found = observations
            .query_map([&row.evidence_id], |found| {
                let payload: Vec<u8> = found.get(2)?;
                Ok(json!({
                    "object_id": found.get::<_, String>(0)?,
                    "kind": found.get::<_, String>(1)?,
                    "identity": identity_of(&payload),
                    "created": found.get::<_, i64>(3)?,
                    "ended": found.get::<_, Option<i64>>(4)?,
                }))
            })
            .expect("observation rows")
            .collect::<Result<Vec<_>, _>>()
            .expect("each observation");
        for observation in found {
            let is_descriptor = observation["kind"].as_str().is_some_and(|kind| kind.contains("descriptor"));
            if is_descriptor {
                row.descriptors.push(observation);
            } else {
                row.cited_by.push(observation);
            }
        }
        // The other rows of the Kernel's own predicate (`EVIDENCE_CITED_SQL`): decisions, the events of decisions, edges.
        for (table, sql) in [
            (
                "decision",
                "SELECT object_id,decision_kind,invalidated_commit_seq FROM decisions WHERE evidence_id=?1",
            ),
            (
                "decision_event",
                "SELECT d.object_id,de.event_kind,d.invalidated_commit_seq FROM decision_events de
                 JOIN decisions d ON d.decision_id=de.decision_id WHERE de.evidence_id=?1",
            ),
            (
                "edge",
                "SELECT object_id,relation_id,invalidated_commit_seq FROM asserted_edges WHERE evidence_id=?1",
            ),
        ] {
            let mut citing = connection.prepare(sql).expect("citing rows");
            let found = citing
                .query_map([&row.evidence_id], |found| {
                    Ok(json!({
                        "table": table,
                        "object_id": found.get::<_, String>(0)?,
                        "kind": found.get::<_, String>(1)?,
                        "ended": found.get::<_, Option<i64>>(2)?,
                    }))
                })
                .expect("citing")
                .collect::<Result<Vec<_>, _>>()
                .expect("each citing row");
            row.cited_by.extend(found);
        }
    }
    rows
}

/// The identity fields of a source descriptor's payload, joined as `name=value`; the payload's first bytes where it is
/// no descriptor's.
fn identity_of(payload: &[u8]) -> String {
    let detail = serde_json::from_slice::<serde_json::Value>(payload)
        .ok()
        .and_then(|outer| outer["detail"].as_str().map(str::to_owned))
        .and_then(|detail| serde_json::from_str::<serde_json::Value>(&detail).ok());
    let Some(detail) = detail else {
        return String::from_utf8_lossy(payload).chars().take(120).collect();
    };
    let fields = detail["identity"].as_array().cloned().unwrap_or_default();
    fields
        .iter()
        .filter(|field| field[0] != "project_id")
        .map(|field| format!("{}={}", field[0].as_str().unwrap_or(""), field[1].as_str().unwrap_or("")))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether the object of `digest` stands under the copy's artifact tree, by any path that ends in the digest's shard
/// and rest.
fn object_file(kernel_root: &Path, digest: &str) -> String {
    let hex = digest.rsplit(':').next().unwrap_or(digest);
    if hex.len() < 3 {
        return "no-digest".to_owned();
    }
    let mut stack = vec![kernel_root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.to_string_lossy().replace('/', "").ends_with(hex) {
                let relative = path.strip_prefix(kernel_root).unwrap_or(&path);
                return format!("stands:{}", relative.display());
            }
        }
    }
    "absent".to_owned()
}
