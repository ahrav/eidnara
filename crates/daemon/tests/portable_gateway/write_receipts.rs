//! What the daemon's commit answers that the gateway's `write` rests on, asked over the internal client with no gateway: a
//! replay goes by the key and the digest alone, a probe with one token at snapshot 0 writes nothing for any id, and a
//! route that names a principal, as every binding of version 2 opens one, changes no record that capture wrote for the
//! project.

use std::path::Path;

use daemon::kernel_route_fixtures::{commit_request, sha256_hex};
use host_runtime::ClientRoute;
use serde_json::{Value, json};

use super::captured::{REPORTED, capture};
use super::support::direct_host::try_request_json;
use super::write_effects::object_of;
use super::{ALPHA_ROOT, BETA_ROOT, Daemon, insert_decision, request_json, route_on};

const SESSION: &str = "s-1";

/// A route at `ws-alpha`'s root as the gateway opens one for a binding of version 2.
pub(super) async fn named_route(
    daemon: &Daemon,
    harness: &str,
    session: &str,
    principal: Option<&str>,
) -> ClientRoute {
    let root = Path::new(ALPHA_ROOT);
    route_on(&daemon.client, root, [harness, session], principal).await
}

/// The answer to `operation` alone under `key` and the digest of `digested`, with a token at snapshot 0 for `probed`.
async fn commit(
    daemon: &Daemon,
    route: ClientRoute,
    [key, digested]: [&str; 2],
    operation: Value,
    probed: Option<&str>,
) -> Value {
    let root = Path::new(ALPHA_ROOT);
    let tokens = probed.map(|id| json!({"object_id": id, "known_as_of": 0}));
    let tokens = Vec::from_iter(tokens);
    let mut request = commit_request(root, SESSION, key, vec![operation], tokens);
    request["intent"]["request_digest"] = json!(sha256_hex(digested.as_bytes()));
    request_json(&daemon.client, route, request).await
}

fn insert(object_id: &str) -> Value {
    insert_decision(object_id, "the first text", json!({}))
}

fn supersede(replaced: &str, object_id: &str, lineage: &str) -> Value {
    let extra = json!({"source_id": lineage, "source_revision": 2});
    let mut operation = insert_decision(object_id, "the later text", extra);
    operation["op"] = json!("supersede_decision");
    operation["replaced_object_id"] = json!(replaced);
    operation
}

fn retire(object_id: &str) -> Value {
    json!({"op": "retire_decision", "object_id": object_id})
}

fn state(kind: &str, reason: &str) -> Value {
    json!({"state": {"kind": kind, "reason": reason}})
}

/// A key and a digest that are spent replay the first commit whatever operation comes under them, and with another digest
/// the key is refused. Under a new key a probe is refused by what became of its id and moves no tip, and under a spent one
/// it is answered as the commit was.
#[tokio::test]
async fn a_receipt_answers_ahead_of_the_operation_and_a_probe_of_any_id_writes_nothing() {
    let daemon = Daemon::start().await;
    let beta = Path::new(BETA_ROOT);
    daemon.plugin_put(beta, "foreign").await;
    let route = named_route(&daemon, "cli", SESSION, Some("p-1")).await;
    let first = commit(&daemon, route, ["k-1", "a"], insert("one"), None).await;
    let sends = [
        (
            ["k-2", "a"],
            supersede("one", "one-later", "eidnara_memory"),
        ),
        (["k-3", "a"], insert("gone")),
        (["k-4", "a"], retire("gone")),
        // An object whose id is the operation key of the look-ups below.
        (["k-5", "a"], insert("k-9")),
    ];
    let mut receipts = vec![(["k-1", "a"], first)];
    for (identity, operation) in sends {
        let answer = commit(&daemon, route, identity, operation, None).await;
        receipts.push((identity, answer));
    }
    let tip = daemon.tip().await;
    for (identity, mut receipt) in receipts {
        assert_eq!(receipt["receipt"]["replayed"], false, "{receipt}");
        receipt["receipt"]["replayed"] = json!(true);
        for probed in [None, Some("unwritten")] {
            let again = commit(&daemon, route, identity, insert("another"), probed).await;
            assert_eq!(again, receipt, "{identity:?} {probed:?}");
            let other = [identity[0], "another"];
            let refused = commit(&daemon, route, other, insert("another"), probed).await;
            assert_eq!(refused, state("invalid", "operation_key_reused"));
        }
    }
    for (id, refusal) in [
        ("one-later", state("conflict", "known_as_of_advanced")),
        ("one", state("conflict", "superseded")),
        ("gone", state("conflict", "retracted")),
        ("unwritten", state("invalid", "not_found")),
        ("foreign", state("invalid", "not_found")),
        ("k-9", state("conflict", "known_as_of_advanced")),
    ] {
        for operation in [supersede(id, "another", "eidnara_memory"), retire(id)] {
            let look_up = commit(&daemon, route, ["k-9", "a"], operation.clone(), Some(""));
            let answer = commit(&daemon, route, ["k-9", "a"], operation, Some(id)).await;
            assert_eq!(answer, refusal, "{id}");
            // The gateway's own token names the empty id, which no object has, so no record's state decides over it, also
            // where an object holds the operation key as its id, as the last row's does: a token of that key is a conflict.
            assert_eq!(look_up.await, state("invalid", "not_found"), "{id}");
        }
    }
    assert_eq!(daemon.tip().await, tip);
}

/// Under its own lineage, a record that capture wrote for the project, with no approval behind it, is changed by a route that
/// names no principal and by none that names one.
#[tokio::test]
async fn a_captured_record_is_changed_by_a_route_that_names_no_principal_alone() {
    let daemon = Daemon::start().await;
    capture(&daemon).await;
    let captured = object_of(&daemon, &format!("Assistant reported: {REPORTED}"));
    let named = named_route(&daemon, "cli", SESSION, Some("p-1")).await;
    let unnamed = daemon.route(Path::new(ALPHA_ROOT), "cli", SESSION).await;
    let later = supersede(&captured, "later", "memory_capture");
    let tip = daemon.tip().await;
    for operation in [later.clone(), retire(&captured)] {
        let answer = commit(&daemon, named, ["k-1", "a"], operation, None).await;
        assert_eq!(answer, state("invalid", "admission_policy"));
    }
    assert_eq!(daemon.tip().await, tip);
    let answer = commit(&daemon, unnamed, ["k-1", "a"], later, None).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    let answer = commit(&daemon, unnamed, ["k-2", "a"], retire("later"), None).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
}

/// Each of `principal_keys` is spent for the route's principal in every project, by the commit that it came with: under it another
/// commit of any project is refused, and so is a probe, and nothing is written. A commit that is refused spends neither of
/// its keys. One that its own receipt answers is answered so, and spends the key where that is new; where another commit
/// spent it, it is refused. Another principal's key is another, and so is an operation key. A preview, an operation on a
/// reference and a route that names no principal take none, and no commit takes three, a blank one or a `null`. A key that
/// is given twice is one.
#[tokio::test]
async fn principal_keys_are_spent_in_every_project_by_the_commit_that_they_came_with() {
    let daemon = Daemon::start().await;
    let send = async |root: &str, principal, [key, principal_key]: [&str; 2], more: Value| {
        let root = Path::new(root);
        let route = route_on(&daemon.client, root, ["cli", SESSION], principal).await;
        let mut request = commit_request(root, SESSION, key, vec![insert(key)], vec![]);
        request["principal_keys"] = json!([principal_key]);
        let more = more.as_object().unwrap().clone();
        request.as_object_mut().unwrap().extend(more);
        let answer = try_request_json(&daemon.client, route, request).await;
        answer.unwrap_or_else(|error| json!(error.code()))
    };
    let (me, none) = (Some("p-1"), json!({}));
    let probe = json!({"tokens": [{"object_id": "", "known_as_of": 0}]});
    let refused = send(ALPHA_ROOT, me, ["k-1", "c-1"], probe.clone()).await;
    assert_eq!(refused, state("invalid", "not_found"));
    for is_again in [false, true] {
        let answer = send(ALPHA_ROOT, me, ["k-1", "c-1"], none.clone()).await;
        assert_eq!(answer["receipt"]["replayed"], is_again, "{answer}");
    }
    let tip = daemon.tip().await;
    for root in [ALPHA_ROOT, BETA_ROOT] {
        for more in [&none, &probe] {
            let answer = send(root, me, ["k-2", "c-1"], more.clone()).await;
            assert_eq!(answer, state("invalid", "operation_key_reused"), "{root}");
        }
    }
    let mark = json!({"op": "disposition", "object_id": "k-1", "event": "mark_stale"});
    let preview = json!({"operations": [mark], "preview": true});
    let three = json!({"principal_keys": ["c-3", "c-4", "c-5"]});
    let retire = json!({"op": "retire_reference", "key": "k", "revision": 1, "order": 1});
    let reference = json!({"operations": [retire]});
    for (principal, principal_key, more) in [
        (me, "c-3", &preview),
        (me, " ", &none),
        (me, "c-3", &three),
        (me, "c-3", &reference),
        (None, "c-3", &none),
    ] {
        let answer = send(ALPHA_ROOT, principal, ["k-3", principal_key], more.clone()).await;
        assert_eq!(
            answer,
            state("invalid", "invalid_input"),
            "{principal_key:?}"
        );
    }
    let null = json!({"principal_keys": null});
    let answer = send(ALPHA_ROOT, me, ["k-3", "c-3"], null).await;
    assert_eq!(answer, "host.invalid_params");
    assert_eq!(daemon.tip().await, tip);
    let twice = json!({"principal_keys": ["c-9", "c-9"]});
    for (principal, keys, more) in [
        (Some("p-2"), ["k-4", "c-1"], &none),
        (me, ["c-1", "k-1"], &none),
        (me, ["k-9", "c-9"], &twice),
    ] {
        let answer = send(BETA_ROOT, principal, keys, more.clone()).await;
        assert_eq!(answer["receipt"]["replayed"], false, "{answer}");
    }
    let replayed = |answer: &Value| answer["receipt"]["replayed"].as_bool();
    let without = commit_request(
        Path::new(ALPHA_ROOT),
        SESSION,
        "k-5",
        vec![insert("k-5")],
        vec![],
    );
    let route = named_route(&daemon, "cli", SESSION, me).await;
    let first = request_json(&daemon.client, route, without).await;
    assert_eq!(replayed(&first), Some(false), "{first}");
    for (root, keys, expected) in [
        (ALPHA_ROOT, ["k-5", "c-1"], None),
        (ALPHA_ROOT, ["k-5", "c-5"], Some(true)),
        (BETA_ROOT, ["k-6", "c-5"], None),
        (ALPHA_ROOT, ["k-5", "c-5"], Some(true)),
    ] {
        let answer = send(root, me, keys, none.clone()).await;
        assert_eq!(replayed(&answer), expected, "{keys:?} {answer}");
        let is_reused = answer == state("invalid", "operation_key_reused");
        assert_eq!(is_reused, expected.is_none(), "{keys:?} {answer}");
    }
}
