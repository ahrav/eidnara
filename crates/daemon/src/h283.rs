//! Outside seat h283 (explore, system): degradations planted for a calibration of the scores of
//! the comparison of memory means. Each stands behind the variable `H283_PLANT` and does nothing
//! while the variable is unset or names another plant. This module lands nowhere: it stands on
//! the seat's own branch for the runs behind its table.
//!
//! The plants of the daemon, by the value of the variable:
//!
//! - `capture-half-a`: capture drops the 2nd, 4th, ... distinct quotation that the extractor proposes.
//! - `capture-half-b`: capture drops the 1st, 3rd, ... one.
//! - `capture-none`: capture drops every one.
//! - `retrieval-reverse`: the delivered block holds its lines in the reverse order.
//! - `stale-clean`: the delivered block leaves out each line that holds one of the texts of
//!   `H283_DROP`, which a `|` separates.
//! - `fat-2000`: the delivered block ends with 4,800 bytes more, 2,000 tokens at 2.4 bytes a token.
//! - `slow-2s`: each call that a harness makes of the daemon waits two seconds more.
//! - `reindex`: each transform pass rebuilds every index of the two stores (`REINDEX`).
//! - `reindex-side`: each transform pass builds a search index of its own anew, in a file of its
//!   own under the state root (`eidnara/search/search.sqlite`), which is none of the two stores.
//!
//! - `selection-drop`: as `stale-clean`, named for the lines of current values that it leaves out.
//!
//! Every act of a plant is a line of `plant-<arm>.log` in the directory that `H283_LOG_DIR` names.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::Value;

pub(crate) fn plant() -> String {
    std::env::var("H283_PLANT").unwrap_or_default()
}

/// Whether the variable names the plant, alone or beside others that a `+` separates.
pub(crate) fn is(name: &str) -> bool {
    plant().split('+').any(|part| part == name)
}

fn state_root() -> Option<PathBuf> {
    let mut args = std::env::args();
    while let Some(arg) = args.next() {
        if arg == "--state-root" {
            return args.next().map(PathBuf::from);
        }
    }
    None
}

pub(crate) fn note(line: &str) {
    use std::io::Write;
    // The arm of a run stops its daemon and removes the state root, so the record stands in a
    // directory that the run names, under the name of the directory above the state root.
    let (Some(root), Ok(dir)) = (state_root(), std::env::var("H283_LOG_DIR")) else {
        return;
    };
    let arm = root
        .parent()
        .and_then(|arm| arm.file_name())
        .unwrap_or_default();
    let name = format!("plant-{}.log", arm.to_string_lossy());
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(PathBuf::from(dir).join(name));
    if let Ok(mut log) = log {
        let _ = writeln!(log, "{line}");
    }
}

static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Drops proposals of the extractor's answer by the place of each distinct quotation among those
/// seen since the daemon's start, so that a second parse of one answer drops the same ones.
pub(crate) fn drop_at_capture(rows: &mut [Value]) {
    let parity = if is("capture-half-a") {
        Some(1)
    } else if is("capture-half-b") {
        Some(0)
    } else if is("capture-none") {
        None
    } else {
        return;
    };
    for row in rows {
        let Some(memories) = row.get_mut("memories").and_then(Value::as_array_mut) else {
            continue;
        };
        memories.retain(|memory| {
            let quote = memory
                .get("quote")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
            let known = seen.iter().position(|earlier| earlier == quote);
            let at = known.unwrap_or_else(|| {
                seen.push(quote.to_string());
                seen.len() - 1
            });
            let dropped = parity.is_none_or(|parity| at % 2 == parity);
            if known.is_none() {
                let word = if dropped { "dropped" } else { "kept" };
                note(&format!("capture\t{at}\t{word}\t{quote}"));
            }
            !dropped
        });
    }
}

/// The texts whose lines `stale-clean` and `selection-drop` leave out of the delivered block.
pub(crate) fn dropped_lines() -> Vec<String> {
    if !is("stale-clean") && !is("selection-drop") {
        return Vec::new();
    }
    let given = std::env::var("H283_DROP").unwrap_or_default();
    given
        .split('|')
        .filter(|text| !text.is_empty())
        .map(str::to_string)
        .collect()
}

/// What `fat-2000` adds to the delivered block: 4,800 bytes with the line break ahead of them.
pub(crate) fn pad() -> Option<String> {
    is("fat-2000").then(|| format!("h283-pad {}", "x".repeat(4_800 - 1 - "h283-pad ".len())))
}

/// The calls of the driver's own, which a harness does not make.
const OF_THE_DRIVER: [&str; 2] = ["memory.capture.status", "session.status"];

pub(crate) async fn before_call(method: &str) {
    if is("slow-2s") && !OF_THE_DRIVER.contains(&method) {
        note(&format!("slow\t{method}"));
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

pub(crate) fn at_pass() {
    let Some(root) = state_root() else { return };
    let started = Instant::now();
    if is("reindex") {
        {
            for store in [
                "eidnara/context/store.db",
                "eidnara/context/kernel/kernel.sqlite",
            ] {
                let done = rusqlite::Connection::open(root.join(store)).and_then(|db| {
                    db.busy_timeout(Duration::from_secs(10))?;
                    db.execute_batch("REINDEX;")
                });
                let micros = started.elapsed().as_micros();
                note(&format!("reindex\t{store}\t{}\t{micros}", done.is_ok()));
            }
        }
    }
    if is("reindex-side") {
        {
            let dir = root.join("eidnara/search");
            let path = dir.join("search.sqlite");
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::remove_file(&path);
            let built = rusqlite::Connection::open(&path).and_then(|db| {
                db.execute_batch(
                    "CREATE TABLE entry(id INTEGER PRIMARY KEY, term TEXT NOT NULL);
                     CREATE INDEX entry_term ON entry(term);
                     BEGIN;
                     WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000)
                     INSERT INTO entry SELECT i, hex(randomblob(48)) FROM n;
                     COMMIT;",
                )
            });
            let bytes = std::fs::metadata(&path).map_or(0, |file| file.len());
            let micros = started.elapsed().as_micros();
            note(&format!(
                "reindex-side\t{bytes}\t{}\t{micros}",
                built.is_ok()
            ));
        }
    }
}
