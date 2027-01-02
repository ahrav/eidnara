//! A move of one workspace's memory by `workspace export` and `workspace import`, at the edges at which it has to stop
//! ahead of its first write, and what it says of a line that the receiving store keeps in another way than the file.

use std::path::Path;

use portable_gateway::unmapped_root;
use rusqlite::Connection;
use serde_json::json;

use super::delete::put;
use super::export::*;
use super::files::start;
use super::import::NAMED;
use super::scene::*;
use super::show::put_for;
use super::support::gateway_process::private_dir;

/// Runs each statement of `sql`, a damage that no write of a daemon's does, on the Kernel store under `root`.
fn damage(root: &Path, sql: &str) {
    let raw = Connection::open(root.join(KERNEL_STORE)).unwrap();
    for sql in sql.split(';') {
        assert!(raw.execute(sql, []).unwrap() > 0, "{sql}");
    }
}

/// A record says three times who reads it: by the id of its scope, by that scope's terms and by the name that it stores.
/// Where one of the three says another than the rest, in each way that a damage can have it, the export ends and no file is
/// made; once it is healed the same export carries her record for her alone.
///
/// Rejects an export that reads the terms alone, in whose file her record stands as everyone's, and one that compares any
/// two of the three.
#[tokio::test]
async fn a_record_whose_own_metadata_disagree_on_its_reader_is_not_exported() {
    let state = private_dir();
    let root = root_of(&state);
    let daemon = start(&root);
    let project = unmapped_root(SUBJECT);
    put(&daemon, &project, "note", vec![insert("note", "note")]).await;
    put_for(&daemon, &project, "alice", &["hers".to_owned()]).await;
    set(&root, "archive", &NAMED);
    let shared = term_of(&project);
    let hers = format!("{shared}:{ALICE}");
    let to = root.join("memories");
    let scope =
        |of: &str, id: &str| format!("UPDATE decisions SET scope_id='{of}' WHERE object_id='{id}'");
    let name = |old: &str, new: &str| {
        format!(
            "UPDATE decisions SET decision_payload=CAST(replace(CAST(decision_payload AS TEXT),'{old}','{new}') AS BLOB) WHERE object_id='hers'"
        )
    };
    let term = |old: &str, new: &str| {
        format!("UPDATE scope_term SET exact_value='{new}' WHERE exact_value='{old}'")
    };
    let gone = format!("DELETE FROM scope_term WHERE exact_value='{ALICE}'");
    let back = format!(
        "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value) VALUES('{hers}',1,'entity','exact','{ALICE}')"
    );
    let [named, other, unnamed] = [
        "applies_to\":\"alice",
        "applies_to\":\"bob",
        "applied\":\"alice",
    ];
    for (damaged, healed) in [
        (
            format!("{gone};{}", name(named, unnamed)),
            format!("{back};{}", name(unnamed, named)),
        ),
        (gone, back),
        (scope(&shared, "hers"), scope(&hers, "hers")),
        (scope(&hers, "note"), scope(&shared, "note")),
        (term(ALICE, BOB), term(BOB, ALICE)),
        (name(named, other), name(other, named)),
        (name(named, unnamed), name(unnamed, named)),
    ] {
        damage(&root, &damaged);
        let ended = export_in(&root, &to);
        let file = std::fs::read_to_string(&to).unwrap_or_default();
        assert_eq!(
            ended,
            refused("export refused with store_unsupported"),
            "{damaged}: {file}"
        );
        damage(&root, &healed);
    }
    assert_eq!(export_in(&root, &to).0, 0);
    let rows = revisions(&std::fs::read_to_string(&to).unwrap());
    let owners = [0, 1].map(|at| (&rows[at]["object_id"], &rows[at]["own"]));
    assert_eq!(json!(owners), json!([["note", null], ["hers", ALICE]]));
    daemon.shutdown();
}
