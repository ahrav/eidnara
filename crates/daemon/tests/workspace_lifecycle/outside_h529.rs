//! Outside seat h529's prototype, for the source's statement O4.2: the level of the references that a reader handed in,
//! which `kernel.project.show` answers where it is asked with `references`. The daemon keeps it in memory, moves it at
//! each commit of a reference and reads it from the reader's rows where it keeps none. These tests hold the kept level
//! to what a read of the rows gives and to the definition, which they work with no code of the daemon's.

use std::collections::BTreeMap;

use daemon::kernel_route_fixtures::route_request;
use host_runtime::RouteHandle;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::delete::{bind_as, delete};
use super::scene::*;
use super::support::kernel_daemon::{KernelDaemon, SESSION, commit_request};

/// The fields of each key that stands, as the test keeps them.
type Standing = BTreeMap<&'static str, Vec<&'static str>>;

/// What an operation does to what stands: the key, and its fields where it then stands.
type Change = Option<(&'static str, Option<Vec<&'static str>>)>;

/// The answer's member for `standing`, by the definition: the exclusive or, over the references, of the SHA-256 of the
/// key and then each field, each behind its length in bytes as a little-endian u64; and how many stand.
fn level_of(standing: &Standing) -> Value {
    let mut whole = [0u8; 32];
    for (key, fields) in standing {
        let mut hasher = Sha256::new();
        for part in std::iter::once(key).chain(fields) {
            hasher.update((part.len() as u64).to_le_bytes());
            hasher.update(part.as_bytes());
        }
        for (held, byte) in whole.iter_mut().zip(hasher.finalize()) {
            *held ^= byte;
        }
    }
    let level: String = whole.iter().map(|byte| format!("{byte:02x}")).collect();
    json!({"level": level, "count": standing.len()})
}

async fn alice(daemon: &KernelDaemon) -> RouteHandle {
    bind_as(daemon, 8, daemon.project(), "test", SESSION, Some("alice")).await
}

/// The member `references` of the answer to an ask on `route`.
async fn asked(daemon: &KernelDaemon, route: RouteHandle) -> Value {
    let mut ask = route_request("kernel.project.show", SESSION, daemon.project());
    ask["references"] = json!(true);
    let mut answer = daemon.call_on(route, ask).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    answer["references"].take()
}

/// The outcome of `operation`, sent under the operation key `key`.
async fn sent(daemon: &KernelDaemon, route: RouteHandle, key: &str, operation: Value) -> String {
    let request = commit_request(daemon.project(), key, key, vec![operation]);
    let answer = daemon.call_on(route, request).await;
    let outcome = answer["reference"]["outcome"].as_str();
    outcome.unwrap_or_else(|| panic!("{answer}")).to_owned()
}

fn refer(key: &str, revision: i64, order: i64, fields: &[&str]) -> Value {
    json!({"op": "refer_reference", "key": key, "revision": revision, "order": order, "fields": fields})
}

fn retire(key: &str, revision: i64) -> Value {
    json!({"op": "retire_reference", "key": key, "revision": revision})
}

/// The level of one reference is the digest of its key and its field, and an ask without the member answers as before.
/// The digest is of `printf '\013\0\0\0\0\0\0\0lanternquay\015\0\0\0\0\0\0\0cobaltmooring' | sha256sum`.
///
/// Rejects a digest over the texts without their lengths, one that takes in the revision or the order, and a member
/// that every ask gets.
#[tokio::test]
async fn the_level_of_one_reference_is_the_digest_of_its_key_and_its_field() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let none = "0000000000000000000000000000000000000000000000000000000000000000";
    assert_eq!(
        asked(&daemon, alice).await,
        json!({"level": none, "count": 0})
    );
    let operation = refer("lanternquay", 3, 7, &["cobaltmooring"]);
    assert_eq!(sent(&daemon, alice, "refer", operation).await, "done");
    let one = "99a0bab6a19538695de0b09f79c505c260d423ed167892d58ac76f5fb211dc77";
    assert_eq!(
        asked(&daemon, alice).await,
        json!({"level": one, "count": 1})
    );
    let plain = route_request("kernel.project.show", SESSION, daemon.project());
    let answer = daemon.call_on(alice, plain).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    assert_eq!(answer.get("references"), None, "{answer}");
}

/// Behind each operation the level that the daemon kept and moved is the one that a daemon started anew reads from the
/// rows, and both are the level of what then stands: a first hand-in, one over an earlier one with other fields, an
/// equal one, one under the order that stands, a `retire` of another revision, a `retire`, its repeat, a hand-in at a
/// retired order and one above it, and a hand-in with no field. Another principal's level is of none throughout, and
/// behind the project's delete so is this one's, kept and read.
///
/// Rejects a move that leaves the earlier fields in, one that counts an operation which wrote nothing, a level shared
/// by two principals, and one that outlives a delete.
#[tokio::test]
async fn the_kept_level_is_the_level_of_the_rows_behind_each_operation() {
    let mut daemon = KernelDaemon::start().await;
    let mut standing = Standing::new();
    let steps: [(Value, &str, Change); 10] = [
        (
            refer("lanternquay", 1, 5, &["cobaltmooring"]),
            "done",
            Some(("lanternquay", Some(vec!["cobaltmooring"]))),
        ),
        (
            refer("russethalyard", 1, 6, &["mapleoar", "tinbuoy"]),
            "done",
            Some(("russethalyard", Some(vec!["mapleoar", "tinbuoy"]))),
        ),
        (
            refer("lanternquay", 2, 9, &["slatewinch"]),
            "done",
            Some(("lanternquay", Some(vec!["slatewinch"]))),
        ),
        (refer("lanternquay", 2, 9, &["slatewinch"]), "done", None),
        (refer("lanternquay", 3, 8, &["amberkeel"]), "stands", None),
        (retire("russethalyard", 4), "stands", None),
        (
            retire("russethalyard", 1),
            "done",
            Some(("russethalyard", None)),
        ),
        (retire("russethalyard", 1), "done", None),
        (refer("russethalyard", 2, 6, &["mapleoar"]), "retired", None),
        (
            refer("russethalyard", 2, 7, &[]),
            "done",
            Some(("russethalyard", Some(vec![]))),
        ),
    ];
    let mut route = alice(&daemon).await;
    for (number, (operation, outcome, change)) in steps.into_iter().enumerate() {
        // The ask ahead of the operation makes the daemon keep a level, which the operation then moves.
        assert_eq!(
            asked(&daemon, route).await,
            level_of(&standing),
            "ahead of step {number}"
        );
        let key = format!("step-{number}");
        assert_eq!(
            sent(&daemon, route, &key, operation).await,
            outcome,
            "step {number}"
        );
        match change {
            Some((key, Some(fields))) => drop(standing.insert(key, fields)),
            Some((key, None)) => drop(standing.remove(key)),
            None => {}
        }
        assert_eq!(
            asked(&daemon, route).await,
            level_of(&standing),
            "kept behind step {number}"
        );
        let bob = bind_as(&daemon, 9, daemon.project(), "test", SESSION, Some("bob")).await;
        assert_eq!(
            asked(&daemon, bob).await,
            level_of(&Standing::new()),
            "step {number}"
        );
        let data = daemon.shutdown_keeping_data().await;
        daemon = KernelDaemon::start_in(data, None).await;
        route = alice(&daemon).await;
        assert_eq!(
            asked(&daemon, route).await,
            level_of(&standing),
            "read behind step {number}"
        );
    }
    assert_eq!(standing.len(), 2);
    let request = commit_request(daemon.project(), "delete", "delete", vec![delete()]);
    let deleted = daemon.call_on(route, request).await;
    assert_eq!(erased(&deleted), &done());
    assert_eq!(
        asked(&daemon, route).await,
        level_of(&Standing::new()),
        "kept behind the delete"
    );
    let data = daemon.shutdown_keeping_data().await;
    let daemon = KernelDaemon::start_in(data, None).await;
    let route = alice(&daemon).await;
    assert_eq!(
        asked(&daemon, route).await,
        level_of(&Standing::new()),
        "read behind the delete"
    );
}

/// Behind a restore of the store under a daemon that runs, the level is that of the rows which the restore brought back,
/// and a hand-in behind it moves that one. The level that the daemon kept ahead of the restore is of a history that the
/// store no longer has.
///
/// Rejects a level that is kept across a restore.
#[tokio::test]
async fn a_restore_of_the_store_leaves_no_level_of_the_rows_it_took() {
    use std::os::unix::fs::PermissionsExt as _;
    let daemon = KernelDaemon::start().await;
    let route = alice(&daemon).await;
    let first = refer("lanternquay", 1, 5, &["cobaltmooring"]);
    assert_eq!(sent(&daemon, route, "first", first).await, "done");
    let mut standing = Standing::from([("lanternquay", vec!["cobaltmooring"])]);
    let of_the_copy = level_of(&standing);
    assert_eq!(asked(&daemon, route).await, of_the_copy);
    let destination = tempfile::tempdir().unwrap();
    let private = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(destination.path(), private).unwrap();
    let backup = daemon
        .store()
        .backup(kernel::BackupRequest {
            destination_directory: destination.path().to_path_buf(),
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(30),
            capture_pin_expires_at: None,
        })
        .unwrap();
    let second = refer("russethalyard", 1, 6, &["mapleoar"]);
    assert_eq!(sent(&daemon, route, "second", second.clone()).await, "done");
    standing.insert("russethalyard", vec!["mapleoar"]);
    assert_eq!(asked(&daemon, route).await, level_of(&standing));
    daemon.store().restore(&backup.destination_path).unwrap();
    assert_eq!(
        asked(&daemon, route).await,
        of_the_copy,
        "behind the restore"
    );
    assert_eq!(sent(&daemon, route, "third", second).await, "done");
    assert_eq!(
        asked(&daemon, route).await,
        level_of(&standing),
        "behind a hand-in"
    );
}
