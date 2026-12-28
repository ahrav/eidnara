//! The test seeder itself, the example `test_seeder`: what it prints, how it ends and when it writes. The other tests take
//! a memory from it, so what is held here is what they rest on.

use std::path::Path;

use serde_json::{Value, json};

use super::Daemon;
use super::process::{place_marker, started};
use crate::support::gateway_process::{
    bind, ended, handle_of, private_dir, put, read, seeding_command,
};

const WORKSPACE: &str = "ws-test-seeder";
const SUMMARY: &str = "the lantern rests under the third stair";

/// The seeder's one line for a failure whose own text is `reason`.
fn failed(reason: &str) -> (i32, String, String) {
    let line = format!("eidnara-host gateway: seeding {reason}\n");
    (1, String::new(), line)
}

fn seeded(root: &Path, statement: &str) -> (i32, String, String) {
    ended(seeding_command(root, statement))
}

/// A statement under a marked data root prints the pair that a Read then answers, as one line and nothing beside it, and
/// the statement sent again in parts prints the same pair and writes nothing. With no marker the daemon's store stays as
/// it was. Rejects a seeder that writes without the marker, that prints a second line, or that gives a repeat a new pair.
#[tokio::test]
async fn a_marked_root_takes_one_memory_and_an_unmarked_one_takes_none() {
    let daemon = Daemon::start().await;
    let root = daemon.fixture.root();
    let statement = put(WORKSPACE, "lantern", SUMMARY);
    let tip = daemon.tip().await;
    let refused = "rejected (seeding_marker_absent); nothing was written";
    assert_eq!(seeded(root, &statement), failed(refused));
    assert_eq!(daemon.tip().await, tip, "a put with no marker wrote");

    place_marker(&daemon);
    let (status, printed, said) = seeded(root, &statement);
    assert_eq!((status, &*said), (0, ""));
    assert_eq!(printed.lines().count(), 1, "{printed}");
    let pair: Value = serde_json::from_str(&printed).expect("a JSON line");
    let key = pair["object_id"].as_str().expect("an object id");
    assert_eq!(pair, json!({"object_id": key, "revision": 1}));
    let written = daemon.tip().await;
    assert!(written > tip, "the put wrote");

    let (head, tail) = statement.split_at(statement.len() / 2);
    daemon.await_live_connections(1).await;
    let mut parts = seeding_command(root, head);
    parts.args(["--seed", tail]);
    assert_eq!(ended(parts), (0, printed.clone(), String::new()));
    assert_eq!(daemon.tip().await, written, "the repeat wrote");

    let mut gateway = started(&daemon, &[]).await;
    let handle = handle_of(&gateway.exchange(&bind("b-1", WORKSPACE)), "b-1");
    let content = gateway.exchange(&read("r-1", &handle, key, 1));
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(content["content"]["summary"], SUMMARY, "{content}");
}

/// Where no daemon runs, the seeder ends with 1 and the one line of the refusal, and for a malformed statement with the
/// decoder's reason, which holds no text of the statement. Rejects a seeder with a status or a line of its own for either.
#[test]
fn a_root_with_no_daemon_and_a_malformed_statement_end_with_one_line_and_1() {
    let root = private_dir();
    let managed = root.path().join("eidnara");
    std::fs::create_dir(&managed).expect("the managed directory");
    std::fs::write(managed.join("portable-seeding.marker"), b"").expect("the marker");
    let refused = "rejected (seeding_publication_foreign); nothing was written";
    let statement = put(WORKSPACE, "lantern", SUMMARY);
    assert_eq!(seeded(root.path(), &statement), failed(refused));

    let memory = json!({"category": "FACT", "summary": SUMMARY});
    let malformed =
        json!({"workspace": WORKSPACE, "write": {"put": {"name": "lantern", "memory": memory}}});
    let reason =
        "the statement does not decode: write.put.memory.rationale is required and missing";
    let ended = seeded(root.path(), &malformed.to_string());
    assert_eq!(ended, failed(reason));
}
