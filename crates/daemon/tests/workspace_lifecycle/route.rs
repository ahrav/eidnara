//! The operation's refusals and answers on the route, with the Kernel store open in the test's process.

use daemon::claim_sources::ClaimMaterializer;
use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{
    admission, decision_spec_in_domain, ensure_domain, ensure_route_scope, intent,
    memory_decision_spec,
};
use kernel::{DecisionSpec, EventKind, SourceClass, TaintClass};
use serde_json::{Value, json};

use super::claims::{NOW, materialize};
use super::scene::*;
use super::support::kernel_daemon::{
    KernelDaemon, commit_request, object_ids, retire_decision, state_kind, state_reason,
};

pub async fn write(daemon: &KernelDaemon, key: &str, operations: Vec<Value>) -> Value {
    let answer = daemon.commit(key, operations).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    answer
}

/// The chain of the design's OQ6: two records merged into `m`, `m` corrected, a third folded into it, and it folded
/// into a fourth. The erase names a revision in its middle, takes the two revisions of `m` alone, and names the four
/// others by their first ids.
#[tokio::test]
async fn an_erase_takes_one_record_and_names_those_joined_to_it() {
    let daemon = KernelDaemon::start().await;
    let first = |id: &str| insert(id, &format!("{id}text"));
    let others = ["one-1", "one-2", "two-1", "fold-1", "whole-1", "whole-2"];
    write(&daemon, "one", vec![first("one-1"), first("two-1")]).await;
    write(
        &daemon,
        "one-2",
        vec![supersede("one-1", "one-2", 2, &prose("oneagain", 12))],
    )
    .await;
    let merged = prose("merged", 12);
    let merge = |from: &str| supersede(from, "m-1", 3, &merged);
    write(&daemon, "merge", vec![merge("one-2"), merge("two-1")]).await;
    write(
        &daemon,
        "m-2",
        vec![supersede("m-1", "m-2", 4, &prose("again", 12))],
    )
    .await;
    write(&daemon, "fold-1", vec![first("fold-1")]).await;
    write(
        &daemon,
        "fold",
        vec![supersede("fold-1", "m-2", 4, "unused")],
    )
    .await;
    write(&daemon, "whole-1", vec![first("whole-1")]).await;
    let whole = supersede("whole-1", "whole-2", 5, &prose("wholeagain", 12));
    write(&daemon, "whole-2", vec![whole]).await;
    write(
        &daemon,
        "into",
        vec![supersede("m-2", "whole-2", 5, "unused")],
    )
    .await;
    let root = daemon.data_home();
    let texts = needles(root, &["m-1", "m-2"]);
    let kept: Vec<Value> = others.iter().map(|id| payload(root, id)).collect();

    let answer = write(&daemon, "erase", vec![erase("m-1")]).await;
    let joined = json!(["fold-1", "one-1", "two-1", "whole-1"]);
    assert_eq!(answer["erase"], json!({"state": "done", "joined": joined}));
    assert_eq!(answer["tokens"], json!([]), "no revision was live");
    assert_gone(root, &texts);
    assert_eq!(
        [payload(root, "m-1"), payload(root, "m-2")],
        [marker(), marker()]
    );
    let left: Vec<Value> = others.iter().map(|id| payload(root, id)).collect();
    assert_eq!(left, kept);
    let served = daemon.read("explicit_search", None, None).await;
    assert_eq!(object_ids(&served), ["whole-2"]);
    // A record is named for its own link alone, and not for one of a record it is joined to.
    let answer = write(&daemon, "erase-one", vec![erase("one-1")]).await;
    assert_eq!(answer["erase"], json!({"state": "done", "joined": ["m-1"]}));
}

/// A direct writer folded a record of another project into this one, and corrected a second into a record of this
/// project that was then folded into this one: neither is named.
#[tokio::test]
async fn an_erase_names_no_joined_record_of_another_project() {
    let daemon = KernelDaemon::start().await;
    let elsewhere = tempfile::tempdir().unwrap();
    let route = daemon.bind_root(9, elsewhere.path()).await;
    let theirs = vec![insert("theirs-1", "theirs"), insert("theirs-2", "moved")];
    let request = commit_request(elsewhere.path(), "theirs", "theirs", theirs);
    let answer = daemon.call_on(route, request).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    let ours = json!({"op": "insert_decision", "spec": spec("ours-1", 3, &prose("ours", 12), "")});
    write(&daemon, "ours", vec![ours]).await;
    let folded = daemon.store().commit(intent("fold"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        let ours = |id: &str, revision| DecisionSpec {
            decision_id: format!("dec-{id}"),
            source_kind: "assistant".to_string(),
            source_id: "eidnara_memory".to_string(),
            source_revision: revision,
            ..memory_decision_spec(id, &scope, "DECISION", "")
        };
        envelope.supersede_decision("theirs-1", ours("ours-1", 3))?;
        envelope.supersede_decision("theirs-2", ours("moved", 2))?;
        Ok(String::new())
    });
    folded.expect("the kernel folds across scopes");
    write(
        &daemon,
        "moved",
        vec![supersede("moved", "ours-1", 3, "unused")],
    )
    .await;
    let foreign = payload(daemon.data_home(), "theirs-1");
    // The chain of that record starts in the other project, as `kernel.chain` reads it.
    let refused = daemon.commit("erase-moved", vec![erase("moved")]).await;
    assert_eq!(state_reason(&refused), Some("not_found"));

    let answer = write(&daemon, "erase", vec![erase("ours-1")]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(payload(daemon.data_home(), "theirs-1"), foreign);
}

/// A captured statement's approval is a second decision with the text. The first revision was approved by a statement
/// that the correction retired, and the two behind it by one live statement. The erase overwrites and retires both
/// statements, and names them nowhere.
#[tokio::test]
async fn an_erase_takes_each_statement_record_that_approved_a_revision() {
    let daemon = KernelDaemon::start().await;
    let (first, second) = (prose("first", 12), prose("second", 12));
    // Each revision with the statement that approves it, and whether that statement is new with it.
    let revisions = [
        ("mem-1", "stm-1", true, &first),
        ("mem-2", "stm-2", true, &second),
        ("mem-3", "stm-2", false, &second),
    ];
    for (at, (memory, statement, new, said)) in revisions.into_iter().enumerate() {
        let captured = daemon.store().commit(intent(memory), |envelope| {
            let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
            ensure_domain(envelope, "memory")?;
            ensure_domain(envelope, "user-statements")?;
            if new {
                let user = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
                envelope.insert_decision(DecisionSpec {
                    source_kind: "user".to_string(),
                    source_id: format!("memory_capture_statement:{at:0>32}"),
                    ..decision_spec_in_domain(
                        statement,
                        &scope,
                        "user-statements",
                        "adr_accepted",
                        said,
                    )
                })?;
                envelope.record_admission(admission(
                    statement,
                    EventKind::AcceptedAdr,
                    None,
                    user,
                ))?;
            }
            let spec = DecisionSpec {
                source_kind: "model".to_string(),
                source_id: "memory_capture".to_string(),
                source_revision: at as i64 + 1,
                ..memory_decision_spec(memory, &scope, "DECISION", said)
            };
            match at {
                0 => envelope.insert_decision(spec).map(drop)?,
                _ => envelope
                    .supersede_decision(revisions[at - 1].0, spec)
                    .map(drop)?,
            }
            let model = (SourceClass::ModelInference, TaintClass::AssistantInference);
            let mut approved = admission(memory, EventKind::Approve, None, model);
            approved.event.approval_object_id = Some(statement.to_string());
            envelope.record_admission(approved)?;
            if at == 1 {
                envelope.retire_decision("stm-1")?;
            }
            Ok(String::new())
        });
        captured.unwrap();
    }
    let texts = needles(
        daemon.data_home(),
        &["stm-1", "stm-2", "mem-1", "mem-2", "mem-3"],
    );

    for statement in ["stm-1", "stm-2"] {
        let refused = daemon.commit("name-it", vec![erase(statement)]).await;
        assert_eq!(state_reason(&refused), Some("invalid_input"));
    }
    let answer = write(&daemon, "erase", vec![erase("mem-2")]).await;
    assert_eq!(answer["erase"], done());
    let token = json!([{"object_id": "mem-3", "known_as_of": answer["receipt"]["commit_seq"]}]);
    assert_eq!(answer["tokens"], token);
    assert_gone(daemon.data_home(), &texts);
    let live = "SELECT COUNT(*) FROM decisions WHERE invalidated_commit_seq IS NULL";
    let live = kernel(daemon.data_home()).query_row(live, [], |row| row.get::<_, i64>(0));
    assert_eq!(live, Ok(0));
}

/// Each refusal writes nothing, and the ones of the request's shape or of the row's domain are given also under an
/// operation key that a commit has spent, where a look-up of the receipt would answer that commit.
#[tokio::test]
async fn an_erase_is_refused_ahead_of_the_receipt() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "note", vec![insert("note", "note")]).await;
    for (domain, id) in [("named-files", "file"), ("block-order", "order")] {
        let written = daemon.store().commit(intent(domain), |envelope| {
            let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
            ensure_domain(envelope, domain)?;
            envelope.insert_decision(decision_spec_in_domain(
                id, &scope, domain, "record", "record",
            ))?;
            Ok(String::new())
        });
        written.unwrap();
    }
    write(&daemon, "spent", vec![insert("spent", "spent")]).await;
    let tip = daemon.tip();
    let named = |operator: &str| json!({"op": "erase_decision", "object_id": "note", "operator_id": operator});
    let shapes = [
        vec![erase("note"), erase("note")],
        vec![erase("note"), retire_decision("note")],
        vec![named("")],
        vec![named("  ")],
        vec![named(&"o".repeat(513))],
        vec![erase("file")],
        vec![erase("order")],
    ];
    for operations in shapes {
        for key in ["fresh", "spent"] {
            let answer = daemon.commit(key, operations.clone()).await;
            assert_eq!(
                answer,
                json!({"state": {"kind": "invalid", "reason": "invalid_input"}})
            );
        }
    }
    let mut preview = commit_request(daemon.project(), "spent", "spent", vec![erase("note")]);
    preview["preview"] = json!(true);
    assert_eq!(
        state_reason(&daemon.call(preview).await),
        Some("invalid_input")
    );
    let mut malformed = commit_request(daemon.project(), "fresh", "fresh", vec![erase("note")]);
    malformed["intent"]["request_digest"] = json!("no digest");
    assert_eq!(
        state_reason(&daemon.call(malformed).await),
        Some("invalid_input")
    );
    let elsewhere = tempfile::tempdir().unwrap();
    let route = daemon.bind_root(9, elsewhere.path()).await;
    for id in ["note", "file", "never-written"] {
        let request = commit_request(elsewhere.path(), id, id, vec![erase(id)]);
        let answer = daemon.call_on(route, request).await;
        assert_eq!(
            answer,
            json!({"state": {"kind": "invalid", "reason": "not_found"}})
        );
    }
    let answer = daemon
        .commit("no-decision", vec![erase("domain:memory")])
        .await;
    assert_eq!(state_reason(&answer), Some("not_found"));
    assert_eq!(daemon.tip(), tip);
    assert_eq!(
        payload(daemon.data_home(), "note")["summary"],
        prose("note", 12)
    );
    let longest = write(&daemon, "longest", vec![named(&"o".repeat(512))]).await;
    assert_eq!(longest["erase"], done());
}

/// A caller's digest says nothing of its operations. An erase under the key and the digest of another request, a write,
/// the erase of another record or the same erase by another operator, is refused as a reused key, and leaves the record it names as it stood.
#[tokio::test]
async fn an_erase_under_the_receipt_of_another_request_clears_nothing() {
    let daemon = KernelDaemon::start().await;
    ClaimMaterializer::register(&daemon.store(), NOW).unwrap();
    write(
        &daemon,
        "write",
        vec![insert("note", "note"), insert("other", "other")],
    )
    .await;
    materialize(&daemon.store());
    write(&daemon, "erase", vec![erase("other")]).await;
    materialize(&daemon.store());
    let texts = needles(daemon.data_home(), &["note"]);
    let before = (daemon.tip(), standing(daemon.data_home(), &texts));
    for key in ["write", "erase"] {
        let refused = daemon.commit(key, vec![erase("note")]).await;
        assert_eq!(
            state_reason(&refused),
            Some("operation_key_reused"),
            "{refused}"
        );
    }
    let another =
        json!({"op": "erase_decision", "object_id": "other", "operator_id": "operator-2"});
    let refused = daemon.commit("erase", vec![another]).await;
    assert_eq!(state_reason(&refused), Some("operation_key_reused"));
    assert_eq!((daemon.tip(), standing(daemon.data_home(), &texts)), before);
}

/// An operation the daemon does not know is refused with an error and no state, as a daemon that predates the erase
/// refuses that one: nothing is written, and the key stays free.
#[tokio::test]
async fn an_unknown_operation_is_refused_by_an_error_and_spends_no_key() {
    let daemon = KernelDaemon::start().await;
    let tip = daemon.tip();
    let unknown = json!({"op": "forget_decision_entirely", "object_id": "note"});
    let request = commit_request(daemon.project(), "key", "key", vec![unknown]);
    let refused = daemon.outcome(request).await;
    assert!(
        matches!(&refused, PreparedOutcome::Error { code, .. } if *code == "invalid_params"),
        "the operation was answered"
    );
    assert_eq!(daemon.tip(), tip);
    let answer = write(&daemon, "key", vec![insert("note", "note")]).await;
    assert_eq!(answer["receipt"]["replayed"], false);
}

/// Behind an erase: a read at an earlier `as_of` answers the marker; the erase and the write that made the record,
/// each repeated under its key, are replayed and write nothing; an erase under a new key makes a commit that changes
/// no row; and the record takes no successor.
#[tokio::test]
async fn a_repeated_erase_and_a_repeated_write_take_effect_once() {
    let daemon = KernelDaemon::start().await;
    let written = write(&daemon, "write", vec![insert("note", "note")]).await;
    let stood = written["receipt"]["commit_seq"].as_i64();
    let texts = needles(daemon.data_home(), &["note"]);
    let summary = |read: &Value| read["rows"][0]["decision"]["payload"].clone();
    let before = daemon.read("explicit_search", stood, None).await;
    assert_eq!(summary(&before), payload(daemon.data_home(), "note"));

    let first = write(&daemon, "erase", vec![erase("note")]).await;
    let after = daemon.read("explicit_search", stood, None).await;
    assert_eq!(summary(&after), marker(), "{after}");
    let events = || -> Vec<(i64, String)> {
        let store = kernel(daemon.data_home());
        let sql = "SELECT commit_seq,change_kind FROM change_event ORDER BY commit_seq,ordinal";
        let mut statement = store.prepare(sql).unwrap();
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap();
        rows.map(Result::unwrap).collect()
    };
    let (tip, wrote) = (daemon.tip(), events());
    let erased_at = first["receipt"]["commit_seq"].as_i64().unwrap();
    let kinds = ["operator_remediation", "decision_retire"];
    assert_eq!(
        wrote[wrote.len() - 2..],
        kinds.map(|kind| (erased_at, kind.to_string()))
    );

    let again = write(&daemon, "erase", vec![erase("note")]).await;
    let receipt = json!({"commit_seq": erased_at, "replayed": true});
    assert_eq!((&again["erase"], &again["receipt"]), (&done(), &receipt));
    let rewritten = write(&daemon, "write", vec![insert("note", "note")]).await;
    assert_eq!(
        rewritten["receipt"],
        json!({"commit_seq": stood, "replayed": true})
    );
    assert_eq!((daemon.tip(), events()), (tip, wrote.clone()));

    let anew = write(&daemon, "erase-anew", vec![erase("note")]).await;
    assert_eq!((&anew["erase"], &anew["tokens"]), (&done(), &json!([])));
    assert_eq!((daemon.tip(), events()), (tip + 1, wrote));
    let successor = supersede("note", "note-2", 2, "a successor");
    let refused = daemon.commit("succeed", vec![successor]).await;
    assert_eq!(state_reason(&refused), Some("not_found"));
    assert_gone(daemon.data_home(), &texts);
}
