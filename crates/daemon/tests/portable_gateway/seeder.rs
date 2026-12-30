//! The test seeder itself, the example `test_seeder`: what it prints, how it ends and when it writes. The other tests take
//! a memory from it, so what is held here is what they rest on.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use super::Daemon;
use super::process::{place_marker, started};
use crate::support::gateway_process::{
    bind, ended, handle_of, private_dir, put, read, seeding_command, test_seeder,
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

/// A device that refuses every write.
fn full_device() -> std::fs::File {
    let device = std::fs::OpenOptions::new().write(true).open("/dev/full");
    device.expect("/dev/full")
}

/// The memories that the seeding functions stored, by the cause of the commits that made them.
fn stored(root: &Path) -> Vec<String> {
    let store = rusqlite::Connection::open_with_flags(
        root.join("eidnara/context/kernel/kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .expect("the kernel's store opens");
    let mut objects = store
        .prepare(
            "SELECT o.object_id FROM object_registry o JOIN commit_log c \
             ON c.commit_seq = o.created_commit_seq WHERE o.object_kind = 'decision' AND c.cause = 'portable_seed'",
        )
        .expect("the objects are read");
    let ids = objects.query_map([], |row| row.get(0));
    ids.and_then(Iterator::collect).expect("the objects' rows")
}

/// A statement under a marked data root prints the pair that a Read then answers, as one line and nothing beside it, and
/// the statement sent again in parts prints the same pair and writes nothing. With no marker the daemon's store stays as
/// it was. A standard output that refuses the pair's line ends the seeder with 1 and one line that says the statement was
/// written. Rejects a seeder that writes without the marker, that prints a second line or a line with no end, that stores
/// more than the one memory, or that gives a repeat a new pair.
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
    assert!(printed.ends_with('\n'), "the line has no end: {printed:?}");
    let pair: Value = serde_json::from_str(&printed).expect("a JSON line");
    let key = pair["object_id"].as_str().expect("an object id");
    assert_eq!(pair, json!({"object_id": key, "revision": 1}));
    let written = daemon.tip().await;
    assert!(written > tip, "the put wrote");
    assert_eq!(stored(root), [key], "the put stored one memory");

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
    assert_eq!(gateway.finish().0, 0);

    daemon.await_live_connections(1).await;
    let unprinted = seeding_command(root, &put(WORKSPACE, "hook", SUMMARY))
        .stdout(full_device())
        .output()
        .expect("the test seeder runs");
    assert_eq!(unprinted.status.code(), Some(1), "{unprinted:?}");
    let (_, _, said) =
        failed("the statement was written, and its line was not printed: no storage space");
    assert_eq!(String::from_utf8_lossy(&unprinted.stderr), said);
    assert_eq!(stored(root).len(), 2, "the unprinted put stored its memory");
}

/// Where no daemon runs, the seeder ends with 1 and the one line of the refusal, for a malformed statement with the
/// decoder's reason, which holds no text of the statement, and for other arguments or a data root that is not absolute
/// with a reason of its own. A standard error that refuses the line changes no status. Rejects a seeder that takes a
/// valid statement behind another word, that drops a part, or that panics on an argument.
#[test]
fn a_refused_statement_root_or_argument_ends_with_one_line_and_1() {
    let root = private_dir();
    let managed = root.path().join("eidnara");
    std::fs::create_dir(&managed).expect("the managed directory");
    std::fs::write(managed.join("portable-seeding.marker"), b"").expect("the marker");
    let refused = "rejected (seeding_publication_foreign); nothing was written";
    let statement = put(WORKSPACE, "lantern", SUMMARY);
    assert_eq!(seeded(root.path(), &statement), failed(refused));
    let unsaid = (seeding_command(root.path(), &statement).stdout(Stdio::null()))
        .stderr(full_device())
        .status();
    assert_eq!(unsaid.expect("the test seeder runs").code(), Some(1));
    let relative = "XDG_DATA_HOME=\"pinned-data\" is not an absolute path; a harness given this value goes by $HOME/.local/share";
    assert_eq!(
        seeded(Path::new("pinned-data"), &statement),
        failed(relative)
    );

    let whole = OsStr::new(&statement);
    let [gateway, seed, other] = ["gateway", "--seed", "--other"].map(OsStr::new);
    for args in [
        &[other, seed, whole][..],
        &[gateway],
        &[gateway, other, whole],
        &[gateway, seed, whole, other, OsStr::new(" ")],
        &[gateway, seed, whole, seed],
        &[gateway, seed, whole, seed, OsStr::from_bytes(b"\xff")],
    ] {
        let mut command = Command::new(test_seeder());
        (command.args(args).env_clear()).env("XDG_DATA_HOME", root.path());
        let usage = "takes gateway --seed <part> [--seed <part>]... alone, in UTF-8";
        assert_eq!(ended(command), failed(usage), "{args:?}");
    }

    let memory = json!({"category": "FACT", "summary": SUMMARY});
    let malformed =
        json!({"workspace": WORKSPACE, "write": {"put": {"name": "lantern", "memory": memory}}});
    let reason =
        "the statement does not decode: write.put.memory.rationale is required and missing";
    let ended = seeded(root.path(), &malformed.to_string());
    assert_eq!(ended, failed(reason));
}

/// I5: cargo builds the seeder only with the feature `test-support`, by the crate's manifest as cargo reads it. The
/// control is `tool_caller`, an example under no feature, which the same reading shows as one. Rejects a manifest that
/// declares the seeder under no feature or under another.
#[test]
fn cargo_builds_the_seeder_with_test_support_alone() {
    let read = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--locked", "--no-deps"])
        .current_dir(super::workspace_root())
        .output()
        .expect("cargo metadata runs");
    assert!(read.status.success(), "{read:?}");
    let metadata: Value = serde_json::from_slice(&read.stdout).expect("metadata JSON");
    let packages = metadata["packages"].as_array().expect("packages");
    let targets = (packages.iter())
        .filter(|package| package["name"] == "daemon")
        .flat_map(|package| package["targets"].as_array().expect("targets"));
    let mut needed: Vec<(&str, &Value)> = targets
        .filter_map(|target| Some((target["name"].as_str()?, &target["required-features"])))
        .filter(|(name, _)| ["test_seeder", "tool_caller"].contains(name))
        .collect();
    needed.sort_unstable_by_key(|(name, _)| *name);
    let gated = json!(["test-support"]);
    assert_eq!(
        needed,
        [("test_seeder", &gated), ("tool_caller", &Value::Null)]
    );
}
