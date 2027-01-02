//! LC2 and LC3 through a gateway process on the fixture daemon.

use std::collections::BTreeMap;
use std::path::Path;

use portable_gateway::unmapped_root;
use rusqlite::types::ValueRef;
use serde_json::{Value, json};

use super::files::{commit, send, start};
use super::scene::*;
use super::support::gateway_process::{GatewayProcess, bind, find, handle_of, read};

/// The table that holds the store's own position, which each commit moves, and no workspace's row.
pub const OF_THE_STORE: [&str; 1] = ["sqlite_sequence"];

/// [`rows_of`] the Kernel store.
pub fn rows(root: &Path) -> BTreeMap<String, Vec<String>> {
    rows_of(&kernel(root))
}

/// The rows of every table of `store`, each as one line, by table, but for the position of the alignment projection: the
/// daemon's maintenance moves it at a time of its own behind a corrected or retired memory.
pub fn rows_of(store: &rusqlite::Connection) -> BTreeMap<String, Vec<String>> {
    let list = |sql: &str| -> Vec<String> {
        let mut statement = store.prepare(sql).expect("a query of the schema");
        let names = statement.query_map([], |row| row.get(0));
        names.expect("names").map(|name| name.unwrap()).collect()
    };
    let tables = list(
        "SELECT name FROM sqlite_master WHERE type='table' AND name<>'alignment_projection_state' ORDER BY name",
    );
    (tables.into_iter())
        .map(|table| {
            let mut statement = store
                .prepare(&format!("SELECT * FROM \"{table}\""))
                .unwrap();
            let columns = statement.column_count();
            let line = |row: &rusqlite::Row<'_>| {
                let cells = (0..columns).map(|column| match row.get_ref(column).unwrap() {
                    ValueRef::Text(text) | ValueRef::Blob(text) => {
                        String::from_utf8_lossy(text).into_owned()
                    }
                    other => format!("{other:?}"),
                });
                Ok(cells.collect::<Vec<_>>().join("|"))
            };
            let lines = statement.query_map([], line).unwrap();
            let lines = lines.map(Result::unwrap).collect();
            (table, lines)
        })
        .collect()
}

/// The answer lines to a fixed list of Finds and Reads in `workspace`, by a gateway of their own.
pub fn answers(
    root: &Path,
    workspace: &str,
    queries: &[&str],
    keys: &[(&str, u64)],
) -> Vec<String> {
    let mut gateway = GatewayProcess::start(root, &[]);
    let handle = handle_of(&gateway.exchange(&bind("b-1", workspace)), "b-1");
    let finds = (queries.iter().enumerate())
        .map(|(at, query)| find(&format!("f-{at}"), &handle, query))
        .collect::<Vec<_>>();
    let reads = (keys.iter().enumerate())
        .map(|(at, (key, revision))| read(&format!("r-{at}"), &handle, key, *revision));
    let lines = (finds.into_iter().chain(reads))
        .map(|line| {
            gateway.send(line.to_string().as_bytes());
            gateway.answer_line()
        })
        .collect();
    assert_eq!(gateway.finish().0, 0);
    lines
}

pub fn parsed(lines: &[String]) -> Vec<Value> {
    let line = |line: &String| serde_json::from_str(line).expect("an answer line is JSON");
    lines.iter().map(line).collect()
}

pub fn missing(answer: &Value) -> bool {
    answer["outcome"] == "missing" && answer.as_object().is_some_and(|answer| answer.len() == 2)
}

/// Two workspaces hold records of equal words. The erase in one leaves each row that stood in any table of the Kernel
/// store but those of its own record, and the other workspace's Finds and Reads answer byte for byte as before. The
/// erased key answers in its own workspace as a retired and an unwritten one do.
#[tokio::test]
async fn an_erase_leaves_the_other_workspace_as_it_was_and_its_own_key_missing() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start(&root);
    let (ours, theirs) = (unmapped_root("workspace-a"), unmapped_root("workspace-b"));
    let written = "the shared words of both notes";
    for (project, prefix) in [(&ours, "a"), (&theirs, "b")] {
        let id = |name: &str| format!("{prefix}-{name}");
        let put = |name: &str, summary: &str| json!({"op": "insert_decision", "spec": spec(&id(name), 1, summary, "")});
        for (key, operations) in [
            (
                "write",
                vec![put("note", written), put("kept", "the kept words")],
            ),
            ("retired", vec![put("retired", "the retired words")]),
            (
                "retire",
                vec![json!({"op": "retire_decision", "object_id": id("retired")})],
            ),
            (
                "correct",
                vec![supersede(
                    &id("note"),
                    &id("note-2"),
                    2,
                    "shared words, corrected",
                )],
            ),
        ] {
            let answer = send(&daemon, project, commit(project, key, operations)).await;
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
        }
    }
    let queries = ["shared words", "kept", "retired", "corrected"];
    let theirs_keys = [
        ("b-note", 1),
        ("b-note", 2),
        ("b-kept", 1),
        ("b-retired", 1),
    ];
    let before = answers(&root, "workspace-b", &queries, &theirs_keys);
    let control = &parsed(&before)[0]["results"][0]["key"];
    assert_eq!(control, "b-note", "{before:?}");
    let served = answers(&root, "workspace-a", &["corrected"], &[("a-note", 2)]);
    let served = parsed(&served);
    assert_eq!(served[0]["results"][0]["key"], "a-note", "{served:?}");
    assert_eq!(served[1]["outcome"], "content", "{served:?}");
    let rows_before = rows(&root);

    let request = commit(&ours, "erase", vec![erase("a-note-2")]);
    let answer = send(&daemon, &ours, request).await;
    assert_eq!(erased(&answer), &done());

    let rows_after = rows(&root);
    assert_eq!(
        answers(&root, "workspace-b", &queries, &theirs_keys),
        before
    );
    let mut changed = BTreeMap::new();
    for (table, lines) in &rows_before {
        if OF_THE_STORE.contains(&table.as_str()) {
            continue;
        }
        for line in lines
            .iter()
            .filter(|line| !rows_after[table].contains(line))
        {
            *changed.entry(table.as_str()).or_insert(0) += 1;
            assert!(line.contains("a-note"), "a row of {table} changed: {line}");
        }
    }
    for (table, lines) in &rows_after {
        for line in lines
            .iter()
            .filter(|line| !rows_before[table].contains(line))
        {
            assert!(!line.contains("b-"), "a row of {table} is new: {line}");
        }
    }
    // Both payloads, and the head's retirement in its two rows.
    assert_eq!(
        changed,
        BTreeMap::from([("decisions", 2), ("object_registry", 1)])
    );

    let keys = [
        ("a-note", 1),
        ("a-note", 2),
        ("a-retired", 1),
        ("a-never", 1),
    ];
    let own = answers(
        &root,
        "workspace-a",
        &["shared corrected", "redacted operator"],
        &keys,
    );
    let own = parsed(&own);
    for find in &own[..2] {
        assert_eq!(find["results"], json!([]), "{find}");
    }
    assert!(own[2..].iter().all(missing), "{own:?}");
    daemon.shutdown();
}
