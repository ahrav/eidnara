//! An observation's dependency on a row of another project. `kernel.commit` answers `not_found` to an operation
//! that replaces, retires or marks another project's row, as to one that names a row never written, and holds the
//! two projected dependency kinds to the bound project, so that no answer tells a route what another project holds.
//! A dependency of any other kind is taken on any live row of the store. This test holds such a dependency to the
//! same answer on another project's row as on a row never written. The caller is a client on a plugin's route that
//! writes an observation, which the product's plugins do not do for a model's word.

use std::path::Path;

use portable_gateway::{SeedStatement, unmapped_root};
use serde_json::{Value, json};

use super::{ALPHA_ROOT, BETA_SCOPE, Daemon, put, scope_of, seeded};

/// The state the daemon answers to an observation of the workspace `ws-alpha` that depends on `object_id` by a
/// kind no projection reads.
async fn depending_on(daemon: &Daemon, index: usize, object_id: &str) -> Value {
    let alpha = Path::new(ALPHA_ROOT);
    let route = daemon.route(alpha, "opencode", "plugin-session").await;
    let observation = json!({
        "op": "insert_observation",
        "spec": {
            "observation_id": format!("observation-{index}"),
            "object_id": format!("observation-object-{index}"),
            "domain_id": "memory",
            "observation_kind": "code_present",
            "payload": {"summary": "code present", "classification": "code_present"},
            "observed_at": 1,
            "dependencies": [{"dependency_object_id": object_id, "dependency_kind": "cites"}],
            "source_id": "eidnara_memory",
            "source_revision": 1,
        },
    });
    let key = format!("observe-{index}");
    let answer = daemon
        .commit_answer(route, alpha, "plugin-session", &key, vec![observation])
        .await;
    daemon
        .client
        .close_route(route)
        .await
        .expect("route closes");
    answer["state"].clone()
}

/// A dependency on another workspace's live memory, on its retired memory, on its scope row and on the scope row of
/// a workspace that has not written answers as one on an id never written. The control is a dependency on the
/// route's own live memory, which is taken.
#[tokio::test]
async fn a_dependency_on_another_workspaces_row_answers_as_one_on_a_row_never_written() {
    let daemon = Daemon::start().await;
    let own = seeded(&daemon, "ws-alpha", &put("own", "kept by this workspace")).await;
    let live = seeded(
        &daemon,
        "ws-gamma",
        &put("live", "kept by a third workspace"),
    )
    .await;
    let gone = seeded(
        &daemon,
        "ws-gamma",
        &put("gone", "retired by a third workspace"),
    )
    .await;
    let retire = SeedStatement::Retire {
        memory: &gone,
        writer: "agent:test",
    };
    seeded(&daemon, "ws-gamma", &retire).await;
    let written_scope = scope_of(&unmapped_root("ws-gamma"));

    let control = depending_on(&daemon, 0, &own.object_id).await;
    assert_eq!(control["kind"], "available", "{control}");
    let unwritten = depending_on(&daemon, 1, "never-written").await;
    assert_eq!(unwritten["reason"], "not_found", "{unwritten}");
    let others = [
        ("another workspace's live memory", live.object_id.as_str()),
        (
            "another workspace's retired memory",
            gone.object_id.as_str(),
        ),
        (
            "the scope row of a workspace that has written",
            &written_scope,
        ),
        ("the scope row of a workspace that has not", BETA_SCOPE),
    ];
    let mut told = Vec::new();
    for (index, (what, object_id)) in others.into_iter().enumerate() {
        let answer = depending_on(&daemon, index + 2, object_id).await;
        if answer != unwritten {
            told.push(format!("{what}: {answer}"));
        }
    }
    assert!(
        told.is_empty(),
        "answers that differ from a row never written, {unwritten}: {told:?}"
    );
}
