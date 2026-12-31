//! Seat h424's measurement (outside seat, explore, statement O2.5), kept on its own branch and in no tree that a ticket
//! lands: what the file of `eidnara-host workspace export` holds of a note behind each way from "kept for one person"
//! to "the workspace's": the README's two commits, and the same two operations in one commit.
//!
//! Run it as `cargo test --locked -p daemon --test workspace_lifecycle outside_h424 -- --nocapture`. Each line that
//! begins `H424` is a cell of the seat's table.

use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::files::{commit, send_as, start};
use super::scene::{OPERATOR, ended_under, spec};
use super::support::gateway_process::workspace_command;

const SUBJECT: &str = "workspace-h424";

/// `printf 'eidnara.principal.v1\0\0\0\0\0\0\0\5alice' | sha256sum`, the term of alice as the file holds it.
const ALICE: &str = "principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5";

fn note(id: &str, text: &str, own: bool) -> Value {
    let mut spec = spec(id, 1, text, "");
    if own {
        spec["principal_only"] = json!(true);
    }
    json!({"op": "insert_decision", "spec": spec})
}

fn retire(id: &str) -> Value {
    json!({"op": "retire_decision", "object_id": id})
}

/// The file holds, for either way, the retired record that alice alone read, with its words and her term under `own`,
/// and the workspace's record with her term under `author` alone. Nothing in the file joins the two records.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn outside_h424_what_an_export_holds_behind_each_way() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start(&root);
    let project = unmapped_root(SUBJECT);
    let alice = async |key: &str, operations: Vec<Value>| {
        let request = commit(&project, key, operations);
        let answer = send_as(&daemon, &project, Some("alice"), request).await;
        assert_eq!(answer["state"]["kind"], "available", "{key}: {answer}");
    };
    let road = "Open every report in the viewer qvx31.";
    alice("r-own", vec![note("r-own", road, true)]).await;
    alice("r-copy", vec![note("r-ours", road, false)]).await;
    alice("r-retire", vec![retire("r-own")]).await;
    let moved = "Quote the ticket in each commit qvx32.";
    alice("m-own", vec![note("m-own", moved, true)]).await;
    alice(
        "m-move",
        vec![note("m-ours", moved, false), retire("m-own")],
    )
    .await;

    let named = ["--workspace", SUBJECT, "--operator", OPERATOR];
    let (status, stdout, stderr) = ended_under(&root, workspace_command(&root, "archive", &named));
    assert_eq!(status, 0, "archive: {stdout}{stderr}");
    let to = state.path().join("h424-export.jsonl");
    let args = [&named[..], &["--to", to.to_str().unwrap()]].concat();
    let (status, stdout, stderr) = ended_under(&root, workspace_command(&root, "export", &args));
    assert_eq!(status, 0, "export: {stdout}{stderr}");
    println!("H424 export | the command's line | {}", stdout.trim_end());
    let file = std::fs::read_to_string(&to).expect("the file");
    let mut seen = Vec::new();
    for line in file.lines() {
        let shown = line.replace(ALICE, "<alice's term>");
        println!("H424 export | file | {shown}");
        let Ok(revision) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if let Some(id) = revision["object_id"].as_str() {
            let own = revision.get("own").is_some();
            let author = revision.get("author").is_some();
            let state = revision["state"].as_str().unwrap_or("?").to_owned();
            seen.push((
                id.to_owned(),
                state,
                own,
                author,
                revision.get("replaces").is_some(),
            ));
        }
    }
    let line =
        |id: &str, state: &str, own: bool| (id.to_owned(), state.to_owned(), own, true, false);
    assert_eq!(
        seen,
        [
            line("r-own", "retired", true),
            line("r-ours", "live", false),
            line("m-own", "retired", true),
            line("m-ours", "live", false),
        ]
    );
    drop(daemon);
}
