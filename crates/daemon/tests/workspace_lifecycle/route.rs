//! The operation's refusals and answers on the route, with the Kernel store open in the test's process.

use std::path::Path;

use daemon::attestation_verifier::attest::Identity;
use daemon::claim_sources::ClaimMaterializer;
use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{
    admission, decision_spec_in_domain, ensure_domain, ensure_route_scope, intent,
    memory_decision_spec, place_decision_under, read_request,
};
use kernel::{
    AnchorSpec, AnchorValue, DecisionAttribution, DecisionSpec, Envelope, EventKind, KernelError,
    Sensitivity, SourceClass, TaintClass,
};
use serde_json::{Value, json};

use super::claims::{NOW, materialize, traces};
use super::scene::*;
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, commit_request, object_ids, retire_decision, state_kind, state_reason,
};
use super::workspaces::{OF_THE_STORE, rows};

pub async fn write(daemon: &KernelDaemon, key: &str, operations: Vec<Value>) -> Value {
    let answer = daemon.commit(key, operations).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    answer
}

/// [`write`] of one operation with a `deadline_ms` of its own.
pub async fn write_within(
    daemon: &KernelDaemon,
    key: &str,
    operation: Value,
    deadline_ms: u64,
) -> Value {
    let mut request = commit_request(daemon.project(), key, key, vec![operation]);
    request["deadline_ms"] = json!(deadline_ms);
    let answer = daemon.call(request).await;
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
    let operations = vec![supersede("one-1", "one-2", 2, &prose("oneagain", 12))];
    write(&daemon, "one-2", operations).await;
    let merged = prose("merged", 12);
    let merge = |from: &str| supersede(from, "m-1", 3, &merged);
    write(&daemon, "merge", vec![merge("one-2"), merge("two-1")]).await;
    let operations = vec![supersede("m-1", "m-2", 4, &prose("again", 12))];
    write(&daemon, "m-2", operations).await;
    write(&daemon, "fold-1", vec![first("fold-1")]).await;
    let operations = vec![supersede("fold-1", "m-2", 4, "unused")];
    write(&daemon, "fold", operations).await;
    write(&daemon, "whole-1", vec![first("whole-1")]).await;
    let whole = supersede("whole-1", "whole-2", 5, &prose("wholeagain", 12));
    write(&daemon, "whole-2", vec![whole]).await;
    let operations = vec![supersede("m-2", "whole-2", 5, "unused")];
    write(&daemon, "into", operations).await;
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
/// project that was then folded into this one: neither is named. It also corrected a record of this project into the
/// other one: an erase of that record is refused and changes no row, since its newest revision is not this project's.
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
    write(&daemon, "ours", vec![ours, insert("left-1", "left")]).await;
    // The kernel folds under one scope alone. A store of an earlier build can hold these folds, so the rows are moved.
    let ids = ["ours-1", "theirs-1"].map(str::to_owned);
    let rows = daemon.store().object_states(&ids).unwrap().1;
    let [scope, other] = [0, 1].map(|row| rows[row].as_ref().unwrap().scope_id.clone().unwrap());
    let place = |id: &str, to: &str| place_decision_under(&daemon.store(), id, to);
    ["theirs-1", "theirs-2"]
        .iter()
        .for_each(|id| place(id, &scope));
    place("left-1", &other);
    let folded = daemon.store().commit(intent("fold"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        let (_, other) = ensure_route_scope(envelope, elsewhere.path())?;
        let decision = |id: &str, scope: &str, revision, summary: &str| DecisionSpec {
            decision_id: format!("dec-{id}"),
            source_kind: "assistant".to_string(),
            source_id: "eidnara_memory".to_string(),
            source_revision: revision,
            ..memory_decision_spec(id, scope, "DECISION", summary)
        };
        envelope.supersede_decision("theirs-1", decision("ours-1", &scope, 3, ""))?;
        envelope.supersede_decision("theirs-2", decision("moved", &scope, 2, ""))?;
        envelope.supersede_decision("left-1", decision("left-2", &other, 2, "theirs now"))?;
        Ok(String::new())
    });
    folded.expect("the kernel folds across scopes");
    ["theirs-1", "theirs-2"]
        .iter()
        .for_each(|id| place(id, &other));
    place("left-1", &scope);
    let operations = vec![supersede("moved", "ours-1", 3, "unused")];
    write(&daemon, "moved", operations).await;
    let root = daemon.data_home();
    let foreign = payload(root, "theirs-1");
    let left = |id: &str| payload(root, id)["summary"].clone();
    let stands = || (daemon.tip(), left("left-1"), left("left-2"));
    let stood = (daemon.tip(), json!(prose("left", 12)), json!("theirs now"));
    assert_eq!(stands(), stood);
    // The chain of the first record starts in the other project, as `kernel.chain` reads it, and that of the second
    // ends there.
    for id in ["moved", "left-1"] {
        let refused = daemon.commit(&format!("erase-{id}"), vec![erase(id)]).await;
        assert_eq!(state_reason(&refused), Some("not_found"), "{id}");
    }
    assert_eq!(stands(), stood);

    let answer = write(&daemon, "erase", vec![erase("ours-1")]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(payload(root, "theirs-1"), foreign);
}

/// Writes the user's statement record `id` as capture does; `digit` tells its message from another's.
pub fn state(
    envelope: &mut Envelope<'_>,
    scope: &str,
    id: &str,
    digit: usize,
    said: &str,
) -> Result<(), KernelError> {
    ensure_domain(envelope, "memory")?;
    ensure_domain(envelope, "user-statements")?;
    envelope.insert_decision(DecisionSpec {
        source_kind: "user".to_string(),
        source_id: format!("memory_capture_statement:{digit:0>32}"),
        ..decision_spec_in_domain(id, scope, "user-statements", "adr_accepted", said)
    })?;
    let user = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
    let accepted = admission(id, EventKind::AcceptedAdr, None, user);
    envelope.record_admission(accepted).map(drop)
}

pub fn approve(envelope: &mut Envelope<'_>, id: &str, statement: &str) -> Result<(), KernelError> {
    let model = (SourceClass::ModelInference, TaintClass::AssistantInference);
    let mut approved = admission(id, EventKind::Approve, None, model);
    approved.event.approval_object_id = Some(statement.to_string());
    envelope.record_admission(approved).map(drop)
}

/// A captured statement's approval is a second decision with the text, and the verifier's attestation a third. The
/// first revision was approved by a statement that the correction retired, and attested; the two behind it were
/// approved by one live statement. The erase overwrites and retires them all, and names them nowhere.
#[tokio::test]
async fn an_erase_takes_each_copy_of_a_revision_that_the_daemon_wrote() {
    let daemon = KernelDaemon::start().await;
    ClaimMaterializer::register(&daemon.store(), NOW).unwrap();
    let (first, second) = (prose("first", 12), prose("second", 12));
    let commit = "a".repeat(40);
    let attestation = Identity::of("mem-1", &commit);
    // Each revision with the statement that approves it, and whether that statement is new with it.
    let revisions = [
        ("mem-1", "stm-1", true, &first),
        ("mem-2", "stm-2", true, &second),
        ("mem-3", "stm-2", false, &second),
    ];
    for (at, (memory, statement, new, said)) in revisions.into_iter().enumerate() {
        let captured = daemon.store().commit(intent(memory), |envelope| {
            let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
            if new {
                state(envelope, &scope, statement, at, said)?;
            }
            let mut spec = DecisionSpec {
                source_kind: "model".to_string(),
                source_id: "memory_capture".to_string(),
                source_revision: at as i64 + 1,
                ..memory_decision_spec(memory, &scope, "DECISION", said)
            };
            if at == 0 {
                envelope.insert_anchor(AnchorSpec {
                    anchor_id: "anchor".to_string(),
                    object_id: "anchor-object".to_string(),
                    domain_id: "memory".to_string(),
                    source_kind: "assistant".to_string(),
                    source_id: "memory_capture".to_string(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                    value: AnchorValue::ReachableFrom {
                        oid: commit.clone(),
                        captures: vec![],
                    },
                })?;
                spec.anchor_id = Some("anchor".to_string());
                envelope.insert_decision(spec)?;
                envelope.insert_decision(DecisionSpec {
                    decision_id: attestation.decision_id.clone(),
                    source_kind: "verifier".to_string(),
                    source_id: attestation.source_id.clone(),
                    ..memory_decision_spec(&attestation.object_id, &scope, "DECISION", said)
                })?;
                approve(envelope, &attestation.object_id, statement)?;
            } else {
                envelope.supersede_decision(revisions[at - 1].0, spec)?;
            }
            approve(envelope, memory, statement)?;
            if at == 1 {
                envelope.retire_decision("stm-1")?;
            }
            Ok(String::new())
        });
        captured.unwrap();
    }
    let copies = [
        "stm-1",
        "stm-2",
        "mem-1",
        "mem-2",
        "mem-3",
        &attestation.object_id,
    ];
    let texts = needles(daemon.data_home(), &copies);
    materialize(&daemon.store());
    for text in [&first, &second] {
        assert!(traces(daemon.data_home(), &[text]).1 > 0);
    }

    for statement in ["stm-1", "stm-2"] {
        let refused = daemon.commit("name-it", vec![erase(statement)]).await;
        assert_eq!(state_reason(&refused), Some("invalid_input"));
    }
    let answer = write(&daemon, "erase", vec![erase("mem-2")]).await;
    assert_eq!(answer["erase"], pending("claim_artifacts"));
    materialize(&daemon.store());
    let again = write(&daemon, "erase", vec![erase("mem-2")]).await;
    assert_eq!(again["erase"], done());
    let token = json!([{"object_id": "mem-3", "known_as_of": answer["receipt"]["commit_seq"]}]);
    assert_eq!(answer["tokens"], token);
    // Ahead of the receipt's look-up.
    let refused = daemon.commit("erase", vec![erase("stm-2")]).await;
    assert_eq!(state_reason(&refused), Some("invalid_input"));
    assert_gone(daemon.data_home(), &texts);
    assert_eq!(traces(daemon.data_home(), &[&first, &second]), (0, 0));
    let live = "SELECT COUNT(*) FROM decisions WHERE invalidated_commit_seq IS NULL";
    let live = kernel(daemon.data_home()).query_row(live, [], |row| row.get::<_, i64>(0));
    assert_eq!(live, Ok(0));
}

/// An erase of a memory takes the statement record that approved it out of each read as well, with both names that it
/// stored: at a commit noted ahead of the erase and at the tip, the plain page, the read by its id and the matching page of
/// its domain answer without it, where each held it before. It rejects an erase that takes the names from the revisions
/// alone, and a read that leaves out memories alone.
#[tokio::test]
async fn an_erase_takes_the_statement_record_out_of_each_read_with_its_names() {
    let daemon = KernelDaemon::start().await;
    let captured = daemon.store().commit(intent("capture"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        ensure_domain(envelope, "memory")?;
        ensure_domain(envelope, "user-statements")?;
        let names = DecisionAttribution {
            author: Some("alice".to_string()),
            applies_to: Some("alice".to_string()),
        };
        let said = decision_spec_in_domain(
            "stm",
            &scope,
            "user-statements",
            "adr_accepted",
            "the pier opens at six",
        );
        let statement = DecisionSpec {
            source_kind: "user".to_string(),
            source_id: format!("memory_capture_statement:{:0>32}", 0),
            ..said
        };
        envelope.insert_attributed_decision(statement, names)?;
        let user = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
        envelope.record_admission(admission("stm", EventKind::AcceptedAdr, None, user))?;
        envelope.insert_decision(DecisionSpec {
            source_kind: "model".to_string(),
            source_id: "memory_capture".to_string(),
            ..memory_decision_spec("mem", &scope, "DECISION", "the pier opens at six")
        })?;
        approve(envelope, "mem", "stm")?;
        Ok(String::new())
    });
    captured.unwrap();
    let noted = daemon.tip();
    let reads = async |as_of: i64| {
        let mut matching = read_request(daemon.project(), SESSION, "explicit_search", Some(as_of));
        matching["matching"] = json!("pier redacted");
        matching["decisions_of"] = json!("user-statements");
        let answers = [
            daemon.read("explicit_search", Some(as_of), None).await,
            daemon
                .read("explicit_search", Some(as_of), Some(&["stm"]))
                .await,
            daemon.call(matching).await,
        ];
        answers.map(|answer| {
            assert_eq!(state_kind(&answer), "available", "{answer}");
            object_ids(&answer)
        })
    };
    let stored = json!({"summary": "the pier opens at six", "rationale": "", "author": "alice", "applies_to": "alice"});
    assert_eq!(payload(daemon.data_home(), "stm"), stored);
    let ids = |ids: &[&str]| -> Vec<String> { ids.iter().map(|id| (*id).to_owned()).collect() };
    let whole = [ids(&["mem", "stm"]), ids(&["stm"]), ids(&["stm"])];
    assert_eq!(reads(noted).await, whole);

    write(&daemon, "erase", vec![erase("mem")]).await;
    assert_eq!(payload(daemon.data_home(), "stm"), marker());
    for as_of in [noted, daemon.tip()] {
        assert_eq!(
            reads(as_of).await,
            [ids(&[]), ids(&[]), ids(&[])],
            "{as_of}"
        );
    }
}

/// A direct writer approved a record of this project by a statement of another one. The erase takes neither.
#[tokio::test]
async fn an_erase_reaches_no_statement_record_of_another_project() {
    let daemon = KernelDaemon::start().await;
    let elsewhere = tempfile::tempdir().unwrap();
    let captured = daemon.store().commit(intent("capture"), |envelope| {
        let (_, theirs) = ensure_route_scope(envelope, elsewhere.path())?;
        let (_, ours) = ensure_route_scope(envelope, daemon.project())?;
        state(envelope, &theirs, "stm", 0, "theirs")?;
        envelope.insert_decision(memory_decision_spec("mem", &ours, "DECISION", "ours"))?;
        approve(envelope, "mem", "stm")?;
        Ok(String::new())
    });
    captured.unwrap();
    let before = daemon.tip();
    let refused = daemon.commit("erase", vec![erase("mem")]).await;
    assert_eq!(state_reason(&refused), Some("not_found"));
    assert_eq!(daemon.tip(), before);
    assert_eq!(payload(daemon.data_home(), "stm")["summary"], "theirs");
}

/// A direct writer had a record approved by a decision that capture did not write: an accepted ADR of the project's
/// memory. It is no statement record, so the erase takes the record alone and leaves the approval its text and its
/// standing. In `an_erase_takes_each_copy_of_a_revision_that_the_daemon_wrote` the approval is a statement record, and
/// goes.
#[tokio::test]
async fn an_erase_leaves_an_approval_that_is_no_statement_record() {
    let daemon = KernelDaemon::start().await;
    let captured = daemon.store().commit(intent("capture"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        ensure_domain(envelope, "memory")?;
        envelope.insert_decision(DecisionSpec {
            source_kind: "user".to_string(),
            ..memory_decision_spec("adr", &scope, "adr_accepted", "the approval's words")
        })?;
        let user = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
        let accepted = admission("adr", EventKind::AcceptedAdr, None, user);
        envelope.record_admission(accepted)?;
        envelope.insert_decision(memory_decision_spec(
            "mem",
            &scope,
            "DECISION",
            "the record's words",
        ))?;
        approve(envelope, "mem", "adr")?;
        Ok(String::new())
    });
    captured.unwrap();
    let root = daemon.data_home();
    let answer = write(&daemon, "erase", vec![erase("mem")]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(payload(root, "mem"), marker());
    assert_eq!(payload(root, "adr")["summary"], "the approval's words");
    let live = "SELECT group_concat(object_id) FROM decisions WHERE invalidated_commit_seq IS NULL";
    let live = kernel(root).query_row(live, [], |row| row.get::<_, String>(0));
    assert_eq!(live.as_deref(), Ok("adr"));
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
    // The key is spent by an ordinary commit and by an erase, which keep their receipts apart.
    write(&daemon, "spent", vec![insert("gone", "gone")]).await;
    write(&daemon, "spent", vec![erase("gone")]).await;
    let tip = daemon.tip();
    let named = |operator: &str| json!({"op": "erase_decision", "object_id": "note", "operator_id": operator});
    let shapes = [
        vec![erase("note"), erase("note")],
        vec![erase("note"), retire_decision("note")],
        vec![named("")],
        vec![named("  ")],
        vec![named(&"o".repeat(513))],
        vec![named(&"\u{e9}".repeat(257))],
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

/// The digest that the store keeps of an erase and of a delete is the one that every build keeps, worked by
/// `sha256sum` over the JSON text of the caller's digest, the record and the operator, so a request that an earlier
/// build applied replays on this one. Rejects a change of that text.
#[tokio::test]
async fn an_erase_and_a_delete_keep_their_stored_digests() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "write", vec![insert("note", "note")]).await;
    let of_project = json!({"op": "erase_project", "operator_id": OPERATOR});
    for (key, operation, digest) in [
        (
            "erase",
            erase("note"),
            "2843c06c811d56ca7af5f42d2d92cedb69235a2508ab21f45cbdd6c368a15488",
        ),
        (
            "delete",
            of_project,
            "dcb9bb2f67c372c3ddb9aba9e50c45e4409cacfc18b761c9ea5d241b1c4a633b",
        ),
    ] {
        let answer = write(&daemon, key, vec![operation]).await;
        let seq = answer["receipt"]["commit_seq"].as_i64();
        let sql = "SELECT request_digest FROM commit_log WHERE commit_seq=?1";
        let store = kernel(daemon.data_home());
        let stored: String = store.query_row(sql, [seq], |row| row.get(0)).unwrap();
        assert_eq!(stored, digest, "{key}");
    }
}

/// A caller's digest says nothing of its operations. An erase under the key and the digest of an erase of another
/// record, or by another operator, is refused as a reused key and leaves the record it names as it stood. The receipt
/// of an ordinary commit answers for no erase.
#[tokio::test]
async fn an_erase_under_the_receipt_of_another_request_clears_nothing() {
    let daemon = KernelDaemon::start().await;
    ClaimMaterializer::register(&daemon.store(), NOW).unwrap();
    let operations = vec![insert("note", "note"), insert("other", "other")];
    write(&daemon, "write", operations).await;
    materialize(&daemon.store());
    write(&daemon, "erase", vec![erase("other")]).await;
    materialize(&daemon.store());
    let texts = needles(daemon.data_home(), &["note"]);
    let before = (daemon.tip(), standing(daemon.data_home(), &texts));
    let refused = daemon.commit("erase", vec![erase("note")]).await;
    assert_eq!(state_reason(&refused), Some("operation_key_reused"));
    let another =
        json!({"op": "erase_decision", "object_id": "other", "operator_id": "operator-2"});
    let refused = daemon.commit("erase", vec![another]).await;
    assert_eq!(state_reason(&refused), Some("operation_key_reused"));
    assert_eq!((daemon.tip(), standing(daemon.data_home(), &texts)), before);

    let answer = write(&daemon, "write", vec![erase("note")]).await;
    assert_eq!(answer["receipt"]["replayed"], false);
    assert_eq!(payload(daemon.data_home(), "note"), marker());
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

/// Behind an erase: a read at an earlier `as_of` serves no row; the erase, repeated under its key, is replayed,
/// and the write that made the record, repeated under its own, is refused as a reused key, and neither writes anything;
/// an erase under a new key makes a commit that changes no row; and the record takes no successor.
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
    assert_eq!(
        (state_kind(&after), &after["rows"]),
        ("available", &json!([]))
    );
    assert_eq!(payload(daemon.data_home(), "note"), marker());
    let events = || events(daemon.data_home());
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
    let rewritten = daemon.commit("write", vec![insert("note", "note")]).await;
    assert_eq!(rewritten, reused());
    assert_eq!((daemon.tip(), events()), (tip, wrote.clone()));

    let anew = write(&daemon, "erase-anew", vec![erase("note")]).await;
    assert_eq!((&anew["erase"], &anew["tokens"]), (&done(), &json!([])));
    assert_eq!((daemon.tip(), events()), (tip + 1, wrote));
    let successor = supersede("note", "note-2", 2, "a successor");
    let refused = daemon.commit("succeed", vec![successor]).await;
    assert_eq!(state_reason(&refused), Some("not_found"));
    assert_gone(daemon.data_home(), &texts);
}

/// Every change event of the store under `root`: its commit and its kind.
fn events(root: &Path) -> Vec<(i64, String)> {
    let store = kernel(root);
    let sql = "SELECT commit_seq,change_kind FROM change_event ORDER BY commit_seq,ordinal";
    let mut statement = store.prepare(sql).unwrap();
    let rows = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap();
    rows.map(Result::unwrap).collect()
}

/// The whole answer to a send under a reused key.
pub fn reused() -> Value {
    json!({"state": {"kind": "invalid", "reason": "operation_key_reused"}})
}

/// A mark of the record `object_id`.
fn mark(object_id: &str) -> Value {
    json!({"op": "disposition", "object_id": object_id, "event": "mark_stale"})
}

/// A preview under `key` and the digest of `seed`. It takes dispositions alone, and judges none where its key has a
/// receipt, so any one does.
pub fn preview_under(daemon: &KernelDaemon, key: &str, seed: &str) -> Value {
    let mut request = commit_request(daemon.project(), key, seed, vec![mark("other")]);
    request["preview"] = json!(true);
    request
}

/// Behind a record's erase, a send under the key of the write that made it gets one answer, whatever it holds: the
/// digest of the erased text is told from no other, by a commit or by a preview. The write of a second record of the
/// project, which stands, replays by both. The row of the receipt keeps the digest that was sent. No answer of the
/// route holds a digest that the store keeps of a key: not the standing write's first answer, its replay or its
/// preview, and not a read.
#[tokio::test]
async fn a_write_sent_again_behind_its_erase_answers_one_word_whatever_it_holds() {
    let daemon = KernelDaemon::start().await;
    let commit_body = |key: &str, seed: &str, operation: Value| {
        commit_request(daemon.project(), key, seed, vec![operation])
    };
    let first = commit_body("write", "the note", insert("note", "note"));
    let written = daemon.call(first.clone()).await;
    assert_eq!(written["receipt"]["replayed"], false, "{written}");
    let second = commit_body("beside", "the other", insert("other", "other"));
    let stands = daemon.call(second.clone()).await;
    assert_eq!(stands["receipt"]["replayed"], false, "{stands}");
    write(&daemon, "erase", vec![erase("note")]).await;
    // Another commit moves the tip past the derived rows, so a replay that brought them to it would show.
    write(&daemon, "erase-again", vec![erase("note")]).await;
    let behind = (daemon.tip(), events(daemon.data_home()));
    let every_row = rows(daemon.data_home());

    let same = daemon.call(first.clone()).await;
    let guess = commit_body("write", "a guess", insert("note", "guess"));
    let guessed = daemon.call(guess).await;
    assert_eq!([same, guessed], [reused(), reused()]);
    for seed in ["the note", "a guess"] {
        let previewed = daemon.call(preview_under(&daemon, "write", seed)).await;
        assert_eq!(previewed, reused(), "{seed}");
    }
    assert_eq!(rows(daemon.data_home()), every_row);
    let sql = "SELECT request_digest FROM operation_receipts WHERE commit_seq=?1";
    let stored: String = kernel(daemon.data_home())
        .query_row(sql, [written["receipt"]["commit_seq"].as_i64()], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(first["intent"]["request_digest"], stored);

    let replayed = json!({"commit_seq": stands["receipt"]["commit_seq"], "replayed": true});
    let again = daemon.call(second.clone()).await;
    assert_eq!(again["receipt"], replayed);
    let previewed = daemon
        .call(preview_under(&daemon, "beside", "the other"))
        .await;
    assert_eq!(previewed["receipt"], replayed);
    assert_eq!((daemon.tip(), events(daemon.data_home())), behind);

    let store = kernel(daemon.data_home());
    let mut digests = store
        .prepare("SELECT request_digest FROM operation_receipts")
        .unwrap();
    let digests = digests
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap();
    let digests: Vec<String> = digests.map(Result::unwrap).collect();
    // The digest that the standing write was sent under is among them, in the 64 digits that an answer would hold.
    let sent = second["intent"]["request_digest"].as_str().unwrap();
    assert!(sent.len() == 64 && digests.iter().any(|digest| digest == sent));
    let read = daemon.read("explicit_search", None, None).await;
    assert_eq!(object_ids(&read), ["other"]);
    for answer in [&stands, &again, &previewed, &read] {
        let answer = answer.to_string();
        let held = digests
            .iter()
            .any(|digest| answer.contains(digest.as_str()));
        assert!(!held, "{answer}");
    }
}

/// A marked key is one producer's, and it answers for any operation behind the checks that stand ahead of the receipt.
/// A digest of another form and a route whose memory is off are refused by those checks; the retirement of another
/// record under the write's own digest is refused as a reused key and retires nothing; and another producer's write
/// under the same key is applied.
#[tokio::test]
async fn a_marked_key_answers_for_its_producer_behind_the_checks_ahead_of_the_receipt() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "write", vec![insert("note", "note")]).await;
    write(&daemon, "beside", vec![insert("other", "other")]).await;
    write(&daemon, "erase", vec![erase("note")]).await;
    let invalid = |reason: &str| json!({"state": {"kind": "invalid", "reason": reason}});
    let sent =
        |operation: Value| commit_request(daemon.project(), "write", "write", vec![operation]);

    let mut malformed = sent(insert("note", "note"));
    let digest = malformed["intent"]["request_digest"].as_str().unwrap();
    malformed["intent"]["request_digest"] = json!(digest.to_uppercase());
    assert_eq!(daemon.call(malformed).await, invalid("invalid_input"));
    let retired = daemon.call(sent(retire_decision("other"))).await;
    assert_eq!(retired, reused());
    let served = daemon.read("explicit_search", None, None).await;
    assert_eq!(object_ids(&served), ["other"]);

    let mut anew = sent(insert("new", "new"));
    anew["intent"]["producer"] = json!("another-producer");
    let anew = daemon.call(anew).await;
    assert_eq!(anew["receipt"]["replayed"], false, "{anew}");

    let config = daemon.project().join(".eidnara");
    std::fs::create_dir_all(&config).unwrap();
    let off = json!({"memory": {"enabled": false}}).to_string();
    std::fs::write(config.join("eidnara.jsonc"), off).unwrap();
    let route = daemon.bind_another(9, "pi").await;
    let refused = daemon.call_on(route, sent(insert("note", "note"))).await;
    assert_eq!(refused, invalid("admission_policy"));
}

/// The key of a fold is marked by the erase of the survivor, whose row the fold left as it was, and not by the erase of
/// the record that was folded.
#[tokio::test]
async fn the_key_of_a_fold_is_marked_by_the_erase_of_its_survivor_alone() {
    let daemon = KernelDaemon::start().await;
    for (erased, marked) in [("survivor", true), ("folded", false)] {
        let id = |name: &str| format!("{erased}-{name}");
        let survivor = spec(&id("survivor"), 2, &prose("survivor", 12), "");
        let made = vec![
            insert(&id("folded"), "folded"),
            json!({"op": "insert_decision", "spec": survivor}),
        ];
        write(&daemon, &id("write"), made).await;
        let fold = vec![supersede(&id("folded"), &id("survivor"), 2, "unused")];
        let first = write(&daemon, &id("fold"), fold.clone()).await;
        assert_eq!(first["merged"], json!([id("survivor")]), "{first}");
        write(&daemon, &id("erase"), vec![erase(&id(erased))]).await;
        let again = daemon.commit(&id("fold"), fold).await;
        if marked {
            assert_eq!(again, reused());
        } else {
            let replayed = json!({"commit_seq": first["receipt"]["commit_seq"], "replayed": true});
            assert_eq!(again["receipt"], replayed, "{again}");
        }
    }
}

/// A commit that wrote no text of the record, a mark or a retirement alone, replays behind the erase and changes no row
/// of any table but those of the store's own position.
#[tokio::test]
async fn a_retirement_and_a_mark_sent_again_behind_the_erase_replay() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "write", vec![insert("note", "note")]).await;
    let mut sent = Vec::new();
    for (key, operation) in [("mark", mark("note")), ("retire", retire_decision("note"))] {
        let first = write(&daemon, key, vec![operation.clone()]).await;
        sent.push((key, operation, first["receipt"]["commit_seq"].clone()));
    }
    write(&daemon, "erase", vec![erase("note")]).await;
    let stands = || {
        let mut rows = rows(daemon.data_home());
        rows.retain(|table, _| !OF_THE_STORE.contains(&table.as_str()));
        rows
    };
    let behind = stands();
    assert!(behind["decisions"].len() == 1, "the scan reads the record");
    for (key, operation, commit_seq) in sent {
        let again = daemon.commit(key, vec![operation]).await;
        let replayed = json!({"commit_seq": commit_seq, "replayed": true});
        assert_eq!(again["receipt"], replayed, "{key}: {again}");
    }
    assert_eq!(stands(), behind);
}

/// While each reader is held, the write sent again gets the one answer under any digest, since the look-up of its receipt
/// asks in its own transaction whether the text was erased. A preview needs a reader, and under any digest it answers
/// the store's failure and no receipt.
#[tokio::test]
async fn a_write_sent_again_answers_no_receipt_where_the_erase_cannot_be_read() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "write", vec![insert("note", "note")]).await;
    write(&daemon, "erase", vec![erase("note")]).await;
    let store = daemon.store();
    let (hold, held) = tokio::sync::oneshot::channel();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let readers = std::thread::spawn(move || {
        store.with_readers_held_for_test(|| {
            hold.send(()).unwrap();
            let _ = released.recv();
        });
    });
    held.await.unwrap();
    let again = daemon.commit("write", vec![insert("note", "note")]).await;
    assert_eq!(again, reused());
    let busy = json!({"state": {"kind": "unavailable", "reason": "store_busy"}});
    let guess = vec![insert("note", "guess")];
    let guess = daemon
        .commit_with_digest_seed("write", "a guess", guess)
        .await;
    assert_eq!(guess, reused());
    for seed in ["write", "a guess"] {
        let mut preview = preview_under(&daemon, "write", seed);
        preview["deadline_ms"] = json!(100);
        assert_eq!(daemon.call(preview).await, busy, "{seed}");
    }
    drop(release);
    readers.join().unwrap();
}

/// An erase marks the key of each commit that made a revision of the record, whichever revision it named, and the key
/// of a commit that wrote the record beside another one.
#[tokio::test]
async fn the_key_of_each_revision_is_marked() {
    let daemon = KernelDaemon::start().await;
    for named in [0, 1] {
        let ids = [1, 2].map(|revision| format!("record-{named}-{revision}"));
        let [first, second] = &ids;
        let made = [
            (first, insert(first, "first")),
            (second, supersede(first, second, 2, &prose("second", 12))),
        ];
        for (key, operation) in made.clone() {
            write(&daemon, key, vec![operation]).await;
        }
        let erased = &ids[named];
        write(&daemon, &format!("erase-{named}"), vec![erase(erased)]).await;
        for (key, operation) in made {
            let again = daemon.commit(key, vec![operation]).await;
            assert_eq!(again, reused(), "{key} behind an erase of {erased}");
        }
    }
    let pair = vec![insert("left", "left"), insert("right", "right")];
    write(&daemon, "pair", pair.clone()).await;
    write(&daemon, "erase-right", vec![erase("right")]).await;
    assert_eq!(daemon.commit("pair", pair).await, reused());
}
