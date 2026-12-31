//! What the tests share: the operations, the needles of a record, and the scan for them.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Child, Command, ExitStatus};

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use rustix::process::{Pid, Signal, kill_process};
use serde_json::{Value, json};

use super::support::data_files::{holding, rows_holding};
use super::support::gateway_process::ended;

/// The Kernel store, by its path below the data root.
pub const KERNEL_STORE: &str = "eidnara/context/kernel/kernel.sqlite";
/// Its write-ahead log.
pub const KERNEL_LOG: &str = "eidnara/context/kernel/kernel.sqlite-wal";

pub const OPERATOR: &str = "operator-1";

/// `count` words that no other text of the tests holds and no secret scanner knows.
pub fn prose(tag: &str, count: usize) -> String {
    let words: Vec<String> = (0..count).map(|word| format!("{tag}{word:04}")).collect();
    words.join(" ")
}

pub fn spec(object_id: &str, revision: i64, summary: &str, rationale: &str) -> Value {
    json!({
        "decision_id": format!("dec-{object_id}"),
        "object_id": object_id,
        "domain_id": "memory",
        "decision_kind": "DECISION",
        "payload": {"summary": summary, "rationale": rationale},
        "source_id": "eidnara_memory",
        "source_revision": revision,
    })
}

/// A record's first revision, whose two texts are of `tag`'s words.
pub fn insert(object_id: &str, tag: &str) -> Value {
    let (summary, rationale) = (prose(tag, 12), prose(&format!("{tag}why"), 12));
    json!({"op": "insert_decision", "spec": spec(object_id, 1, &summary, &rationale)})
}

pub fn supersede(replaced: &str, object_id: &str, revision: i64, summary: &str) -> Value {
    json!({
        "op": "supersede_decision",
        "replaced_object_id": replaced,
        "spec": spec(object_id, revision, summary, ""),
    })
}

pub fn erase(object_id: &str) -> Value {
    json!({"op": "erase_decision", "object_id": object_id, "operator_id": OPERATOR})
}

/// The member `erase` of an answer whose state is `available`.
pub fn erased(answer: &Value) -> &Value {
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    &answer["erase"]
}

/// The one line that a `workspace` command left on standard error, less its end, which has to name `root`.
pub fn without_root(root: &Path, stderr: &str) -> String {
    let end = format!("; data root: {}\n", root.display());
    let said = stderr.strip_suffix(&end);
    let said = said.unwrap_or_else(|| panic!("{stderr:?} does not end with {end:?}"));
    format!("{said}\n")
}

/// Runs `command`, a `workspace` command under `root`: its status, its standard output, and its line [`without_root`].
pub fn ended_under(root: &Path, command: Command) -> (i32, String, String) {
    let (status, stdout, stderr) = ended(command);
    (status, stdout, without_root(root, &stderr))
}

/// Sends `signal` to `child`, whose end nobody has waited for, so that the process id is still its own.
pub fn send_signal(child: &Child, signal: Signal) {
    kill_process(Pid::from_child(child), signal).expect("the process takes the signal");
}

/// Waits for `child`, a `workspace` command under `root`: its end, its standard output, and its line [`without_root`].
pub fn waited(root: &Path, child: Child) -> (ExitStatus, String, String) {
    let output = child.wait_with_output().expect("the command ends");
    let [stdout, stderr] =
        [output.stdout, output.stderr].map(|bytes| String::from_utf8(bytes).expect("UTF-8 output"));
    assert_ne!(stderr, "", "no line: {}", output.status);
    (output.status, stdout, without_root(root, &stderr))
}

pub fn done() -> Value {
    json!({"state": "done", "joined": []})
}

pub fn pending(cause: &str) -> Value {
    json!({"state": "pending", "cause": cause, "joined": []})
}

/// The Kernel store under `root`, opened to be read.
pub fn kernel(root: &Path) -> Connection {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY;
    Connection::open_with_flags(root.join(KERNEL_STORE), flags).expect("the Kernel store opens")
}

/// One number of the Kernel store.
pub fn count(root: &Path, sql: &str) -> i64 {
    kernel(root).query_row(sql, [], |row| row.get(0)).unwrap()
}

/// The stored payload of the decision `object_id`.
pub fn payload(root: &Path, object_id: &str) -> Value {
    let sql = "SELECT decision_payload FROM decisions WHERE object_id=?1";
    let bytes: Option<Vec<u8>> = (kernel(root).query_row(sql, [object_id], |row| row.get(0)))
        .optional()
        .expect("a read of the decision");
    let bytes = bytes.unwrap_or_else(|| panic!("no decision {object_id}"));
    serde_json::from_slice(&bytes).expect("a JSON payload")
}

pub fn marker() -> Value {
    json!({"summary": "[redacted:operator]", "rationale": ""})
}

/// Pieces of one stored text. A file holds a long text in pages, so no file need hold it whole.
pub struct Needles {
    of: String,
    pieces: Vec<String>,
}

/// The needles of each text that the decisions `ids` store now. The scan of the store's rows finds each piece in its
/// decision, so that it could find one where a later scan must find none.
pub fn needles(root: &Path, ids: &[&str]) -> Vec<Needles> {
    const PIECE: usize = 40;
    let store = kernel(root);
    let mut needles = Vec::new();
    for id in ids {
        let payload = payload(root, id);
        for member in ["summary", "rationale"] {
            let text = payload[member].as_str().expect("a text");
            let step = (text.len() / 6).max(PIECE);
            let pieces: Vec<String> = (0..text.len().saturating_sub(PIECE - 1))
                .step_by(step)
                .map(|at| text[at..at + PIECE].to_owned())
                .collect();
            for piece in &pieces {
                let held = rows_holding(&store, piece);
                let stored = held.iter().any(|(table, _)| table == "decisions");
                assert!(stored, "{id}.{member} in {held:?}");
            }
            if !pieces.is_empty() {
                let of = format!("{id}.{member}");
                needles.push(Needles { of, pieces });
            }
        }
    }
    assert!(!needles.is_empty(), "{ids:?} store no text");
    needles
}

/// The files under `root` that hold a piece of a text, each with the texts.
pub fn standing(root: &Path, needles: &[Needles]) -> BTreeSet<(String, String)> {
    let pieces: Vec<(&str, &str)> = (needles.iter())
        .flat_map(|text| (text.pieces.iter()).map(|piece| (text.of.as_str(), piece.as_str())))
        .collect();
    let found = holding(
        root,
        &pieces.iter().map(|(_, piece)| *piece).collect::<Vec<_>>(),
    );
    (pieces.iter().zip(found))
        .flat_map(|((of, _), files)| files.into_iter().map(|file| (file, (*of).to_owned())))
        .collect()
}

/// Asserts that `file` holds each text, so that a later scan of it could find one.
pub fn assert_holds(root: &Path, needles: &[Needles], file: &str) {
    let standing = standing(root, needles);
    for text in needles {
        let held = (file.to_owned(), text.of.clone());
        assert!(standing.contains(&held), "{held:?} not in {standing:?}");
    }
}

/// Asserts that no file and no row of the Kernel store holds a piece of a text.
pub fn assert_gone(root: &Path, needles: &[Needles]) {
    assert_eq!(standing(root, needles), BTreeSet::new());
    let store = kernel(root);
    for piece in needles.iter().flat_map(|text| &text.pieces) {
        assert_eq!(rows_holding(&store, piece), []);
    }
}
