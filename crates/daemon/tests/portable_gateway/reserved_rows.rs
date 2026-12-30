//! The rows a route makes for itself, against a caller's row under their ids. A commit's first write for a project
//! makes the project's scope row under `project:` and the digest of its root, and a commit's first write in a domain
//! makes the domain's row under `domain:` and the domain's id. `kernel.commit` refuses a caller's row under an id of
//! the verifier, the named-file recorder and the block-order marks, since such a row would occupy the writer's id
//! for good; these tests hold it to the same for the ids the route itself derives, and to one answer for every
//! reserved id, held or not. The caller here is a client on a
//! plugin's route, and in the test of every reserved prefix also on a route of the harness `cli`, that names its own
//! object id, which the product's plugins and the seeding function never do.

use std::path::Path;

use daemon::kernel_route_fixtures::{commit_request, ingest_begin_request, intent};
use host_runtime::{RouteTarget, TargetKind};
use kernel::{DomainSpec, KernelStore, Sensitivity};
use portable_gateway::{SeedMemory, SeedStanding, SeedStatement, seed, seed_as, unmapped_root};
use serde_json::{Value, json};

use super::{
    ALPHA_ROOT, BETA_ROOT, BETA_SCOPE, Daemon, bind_request, insert_decision, memory_off, put,
    request_json, route_identity, scope_of, seeded,
};

/// The id of the scope of the rows that `p-1` alone reads in `ws-beta`: [`BETA_SCOPE`], and `principal:` with
/// `{ printf 'eidnara.principal.v1'; printf '\0\0\0\0\0\0\0\003'; printf 'p-1'; } | sha256sum`.
const BETA_OWN_SCOPE: &str = concat!(
    "project:a8fd1279298605d569883dd1b969d1af3d84e8c7510e4e13ccfb0386e6cdc825",
    ":principal:f258001786e35b2d9119c1a2fe4c68972711b11e91f9bf356338540f6411ebe3"
);

/// The daemon's answer to a decision under `object_id`, with `extra` in its spec, committed through a plugin's
/// route of the workspace `ws-alpha`.
async fn written_under(daemon: &Daemon, object_id: &str, extra: Value) -> Value {
    let alpha = Path::new(ALPHA_ROOT);
    let route = daemon.route(alpha, "opencode", "plugin-session").await;
    let operation = insert_decision(object_id, "a caller's row", extra);
    let answer = daemon
        .commit_answer(route, alpha, "plugin-session", object_id, vec![operation])
        .await;
    daemon
        .client
        .close_route(route)
        .await
        .expect("route closes");
    answer
}

/// A workspace's first write stands whatever a route of another workspace committed before it, and so does the first
/// note that a principal of the workspace writes for itself: the route named the id of the workspace's scope and the
/// id of that principal's, which the note then stands under. The control is a third workspace, which no row names
/// and which writes behind the same commits.
#[tokio::test]
async fn a_row_of_another_route_under_a_workspaces_scope_id_does_not_stop_its_first_write() {
    let daemon = Daemon::start().await;
    for id in [BETA_SCOPE, BETA_OWN_SCOPE] {
        written_under(&daemon, id, json!({})).await;
    }
    let config = daemon.config();
    let memory = put("m", "the first memory of the workspace");
    let control = seed(
        &config,
        &bind_request("s", &[1], "ws-gamma", "p-1"),
        &memory,
    )
    .await;
    assert!(control.is_ok(), "{control:?}");
    let first = seed(&config, &bind_request("s", &[1], "ws-beta", "p-1"), &memory).await;
    assert!(
        first.is_ok(),
        "the workspace writes nothing behind another route's row: {first:?}"
    );
    let own = SeedStatement::Put {
        name: "m",
        memory: SeedMemory::tool("DECISION", "the first note of the principal's own"),
        writer: "p-1",
    };
    let request = bind_request("s", &[1], "ws-beta", "p-1");
    let own = seed_as(&config, &request, &own, SeedStanding::Own).await;
    let own = own.unwrap_or_else(|refused| {
        panic!("the principal writes no note of its own behind another route's row: {refused:?}")
    });
    let beta = Path::new(BETA_ROOT);
    let mut identity = route_identity(beta, "opencode", "reader");
    identity.principal = Some("p-1".to_owned());
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let route = daemon.client.open_route(target, identity).await.unwrap();
    let served = daemon.served(route, beta, "reader").await;
    let own = (own.object_id, BETA_OWN_SCOPE.to_owned());
    assert!(served.contains(&own), "{served:?}");
}

/// The answer to a row under a scope's id does not tell a workspace that has written from one that has not.
#[tokio::test]
async fn a_row_under_a_scope_id_answers_alike_for_a_written_and_an_unwritten_workspace() {
    let daemon = Daemon::start().await;
    seeded(
        &daemon,
        "ws-gamma",
        &put("m", "kept by a workspace that has written"),
    )
    .await;
    let written = scope_of(&unmapped_root("ws-gamma"));
    let standing = written_under(&daemon, &written, json!({})).await;
    let unwritten = written_under(&daemon, BETA_SCOPE, json!({})).await;
    assert_eq!(
        standing["state"], unwritten["state"],
        "a written workspace: {standing}; an unwritten one: {unwritten}"
    );
}

/// On a store that holds no memory yet, the first memory of any workspace stands whatever row a route committed
/// under the id of the memory domain's row.
#[tokio::test]
async fn a_row_of_a_route_under_the_memory_domains_id_does_not_stop_every_memory() {
    let daemon = Daemon::start().await;
    written_under(&daemon, "domain:memory", json!({"domain_id": "other"})).await;
    let config = daemon.config();
    let memory = put("m", "the first memory of the store");
    let first = seed(&config, &bind_request("s", &[1], "ws-beta", "p-1"), &memory).await;
    assert!(
        first.is_ok(),
        "no workspace writes a memory behind a route's row: {first:?}"
    );
}

/// Every prefix of `is_writer_reserved_id`, written out by hand: the scope and domain rows', the verifier's, the
/// named-file recorder's, the block-order marks', a host's reference's, a source publication's evidence, a capture job's
/// anchor, a captured file and a memory's classification.
const RESERVED: [&str; 19] = [
    "project:",
    "domain:",
    "verattest:",
    "verattestdec:",
    "verwitness:",
    "verwitnessobj:",
    "nfu_",
    "dnf_",
    "nfd_",
    "bom_",
    "bod_",
    "bor_",
    "hrp_",
    "hrd_",
    "hrr_",
    "srcev-object:",
    "anchorobj_",
    "curcapobj:",
    "memory-classification:",
];

/// The wire document's list of the reserved prefixes is the one that the test below holds the daemon to, in the
/// document's order.
#[test]
fn the_wire_documents_list_of_reserved_prefixes_is_the_one_held_here() {
    let document = include_str!("../../../../docs/host-wire-protocol.md");
    let (_, list) = document
        .split_once("The reserved id prefixes for these checks are")
        .expect("the sentence stands in the document");
    let (list, _) = list.split_once('.').expect("the sentence ends");
    let listed: Vec<&str> = list.split('`').skip(1).step_by(2).collect();
    assert_eq!(listed, RESERVED);
}

fn successor(replaced: &str, object_id: &str, decision_id: &str) -> Value {
    let extra = json!({"decision_id": decision_id, "source_revision": 2});
    let mut operation = insert_decision(object_id, "a successor", extra);
    operation["op"] = json!("supersede_decision");
    operation["replaced_object_id"] = json!(replaced);
    operation
}

fn observation(object_id: &str, observation_id: &str) -> Value {
    json!({"op": "insert_observation", "spec": {
        "observation_id": observation_id,
        "object_id": object_id,
        "domain_id": "memory",
        "observation_kind": "code_present",
        "payload": {"summary": "code present", "classification": "code_present"},
        "observed_at": 1,
        "source_id": "eidnara_memory",
        "source_revision": 1,
    }})
}

fn refused(reason: &str) -> Value {
    json!({"state": {"kind": "invalid", "reason": reason}})
}

/// Each commit that names a reserved id for a row of its own, and an artifact ingest that does, answers
/// `invalid_input` whether a row holds the id as its object id or none does, and writes nothing. A commit answers so
/// through a plugin's route and through one of the harness `cli`, which the seeding function binds, for a row alone
/// and for one between two rows that name no reserved id. The held rows are laid
/// in the store ahead of the daemon's start, as a build that took them left them; the control is one more beside them,
/// under an id that is not reserved, which the daemon knows as held. Each commit is sent under a key that the caller's
/// first write has used, so the answer comes ahead of the receipt's look-up.
#[tokio::test]
async fn a_reserved_id_answers_alike_held_or_not_at_a_commit_and_an_ingest() {
    let Daemon {
        fixture,
        client,
        _state,
        ..
    } = Daemon::start().await;
    client.close().await.expect("client closes");
    fixture.shutdown();
    let store = KernelStore::open(_state.path().join("eidnara/context/kernel")).unwrap();
    let held = |envelope: &mut kernel::Envelope<'_>| {
        for prefix in RESERVED.into_iter().chain([""]) {
            let id = format!("{prefix}held");
            envelope.insert_domain(DomainSpec {
                domain_id: format!("of-{id}"),
                object_id: id.clone(),
                name: id.clone(),
                source_kind: "fixture".to_owned(),
                source_id: id,
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
        }
        Ok(String::new())
    };
    store.commit(intent("held"), held).unwrap();
    drop(store);
    let daemon = Daemon::start_over(_state).await;
    let first = written_under(&daemon, "first", json!({})).await;
    assert_eq!(first["state"]["kind"], "available", "{first}");
    let control = written_under(&daemon, "held", json!({})).await;
    assert_eq!(control, refused("already_exists"));

    let (alpha, session) = (Path::new(ALPHA_ROOT), "plugin-session");
    let route = daemon.route(alpha, "opencode", session).await;
    let seeding = daemon.route(alpha, "cli", session).await;
    let tip = daemon.tip().await;
    let begin = async |upload: &str, object_id: &str| {
        let mut begin = ingest_begin_request(alpha, session, upload, b"text", 1);
        begin["request"]["object_id"] = json!(object_id);
        request_json(&daemon.client, route, begin).await
    };
    // A route holds one upload. This one is resumed behind each refused begin, so none of them started another.
    let begun = begin("upload", "free").await;
    assert_eq!(begun["state"]["kind"], "available", "{begun}");
    assert!(begun.get("received_pages").is_none(), "{begun}");
    // The key is a used one through each route: a row under no reserved id is refused by its receipt.
    for through in [route, seeding] {
        let free = insert_decision("free", "a row", json!({}));
        let answer = daemon
            .commit_answer(through, alpha, session, "first", vec![free])
            .await;
        assert_eq!(answer, refused("operation_key_reused"));
    }
    for id in RESERVED
        .iter()
        .flat_map(|prefix| ["held", "free"].map(|end| format!("{prefix}{end}")))
    {
        for operation in [
            insert_decision(&id, "a row", json!({"decision_id": "free"})),
            insert_decision("free", "a row", json!({"decision_id": id})),
            successor("first", &id, "free"),
            successor("first", "free", &id),
            observation(&id, "free"),
            observation("free", &id),
        ] {
            let sent = operation.to_string();
            let ahead = insert_decision("ahead", "a row", json!({}));
            for (which, through) in [("a plugin's route", route), ("a cli route", seeding)] {
                for operations in [
                    vec![operation.clone()],
                    vec![ahead.clone(), operation.clone(), ahead.clone()],
                ] {
                    let count = operations.len();
                    let answer = daemon
                        .commit_answer(through, alpha, session, "first", operations)
                        .await;
                    assert_eq!(answer, refused("invalid_input"), "{which}, {count}: {sent}");
                }
            }
        }
        assert_eq!(
            begin("another", &id).await,
            refused("invalid_input"),
            "{id}"
        );
        let resumed = begin("upload", "free").await;
        assert_eq!(resumed["received_pages"], 0, "{id}: {resumed}");
    }
    assert_eq!(daemon.tip().await, tip, "a refused row wrote");
}

/// An insert under a held id that is not reserved answers `already_exists`, alike for a live and a retired holder in
/// the route's own project and in another. The successor id of a correction answers `not_found` for a holder of
/// another project and `already_exists` for an own retired one. None writes.
#[tokio::test]
async fn an_insert_under_a_held_id_answers_already_exists_for_an_own_and_a_foreign_holder() {
    let daemon = Daemon::start().await;
    let (alpha, beta) = (Path::new(ALPHA_ROOT), Path::new(BETA_ROOT));
    for (root, whose) in [(alpha, "own"), (beta, "foreign")] {
        let ids = [format!("{whose}-live"), format!("{whose}-retired")];
        let rows = ids
            .each_ref()
            .map(|id| insert_decision(id, "a row", json!({})));
        daemon.commit(root, "rows", rows.into()).await;
        let retire = json!({"op": "retire_decision", "object_id": ids[1]});
        daemon.commit(root, "retire", vec![retire]).await;
    }
    let route = daemon.route(alpha, "opencode", "plugin-session").await;
    let tip = daemon.tip().await;
    let insert = |id: &str| insert_decision(id, "another row", json!({"decision_id": "free"}));
    for (operation, reason) in [
        (insert("own-live"), "already_exists"),
        (insert("own-retired"), "already_exists"),
        (insert("foreign-live"), "already_exists"),
        (insert("foreign-retired"), "already_exists"),
        (observation("own-live", "free"), "already_exists"),
        (observation("own-retired", "free"), "already_exists"),
        (observation("foreign-live", "free"), "already_exists"),
        (observation("foreign-retired", "free"), "already_exists"),
        (
            successor("own-live", "own-retired", "free"),
            "already_exists",
        ),
        (successor("own-live", "foreign-live", "free"), "not_found"),
        (
            successor("own-live", "foreign-retired", "free"),
            "not_found",
        ),
    ] {
        let sent = operation.to_string();
        let answer = daemon
            .commit_answer(route, alpha, "plugin-session", &sent, vec![operation])
            .await;
        assert_eq!(answer, refused(reason), "{sent}");
    }
    assert_eq!(daemon.tip().await, tip, "a refused row wrote");
}

/// Two of the checks that stand ahead of a commit's reserved ids: memory turned off for a route of another harness than
/// `cli`, and a class above the derived one. Each answers with its own reason for a reserved id as for a free one.
#[tokio::test]
async fn a_commits_earlier_checks_answer_ahead_of_a_reserved_id() {
    let daemon = Daemon::start().await;
    let off = memory_off::checkout(&daemon, "off");
    let tier = memory_off::project_tier(&daemon, &off);
    memory_off::switch_memory(&daemon, &off, &tier, memory_off::OFF).await;
    let over = json!({"asserted_source_class": "explicit_user"});
    for (root, asserted, reason) in [
        (&*off, json!({}), "admission_policy"),
        (Path::new(ALPHA_ROOT), over, "class_over_declared"),
    ] {
        let route = daemon.route(root, "opencode", "plugin-session").await;
        for id in ["project:reserved", "free"] {
            let operation = insert_decision(id, "a row", json!({}));
            let mut request = commit_request(root, "plugin-session", id, vec![operation], vec![]);
            let members = request.as_object_mut().unwrap();
            members.extend(asserted.as_object().unwrap().clone());
            let answer = request_json(&daemon.client, route, request).await;
            assert_eq!(answer, refused(reason), "{id}");
        }
    }
}
