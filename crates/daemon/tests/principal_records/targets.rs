//! What a commit answers of a target, evidence or an anchor outside its route's scope.

use daemon::kernel_route_fixtures::{
    ingest_request, intent, memory_decision_spec, seed_domain, sha256_hex,
};
use kernel::{AnchorSpec, AnchorValue, Sensitivity};

use super::*;

pub(super) fn observe(key: &str, target: &str, kind: &str) -> Value {
    json!({"op": "insert_observation", "spec": {
        "observation_id": format!("o-{key}"), "object_id": format!("oo-{key}"), "domain_id": "memory",
        "observation_kind": "code_present", "payload": {"summary": "s", "classification": "code_present"},
        "observed_at": 1, "source_id": "lineage", "source_revision": 1,
        "dependencies": [{"dependency_object_id": target, "dependency_kind": kind}]}})
}

fn disposition(target: &str, event: &str, extra: Value) -> Value {
    merged(
        json!({"op": "disposition", "object_id": target, "event": event}),
        extra,
    )
}

/// Each way a commit names `target`, less the id of a new row: the way's name, its operation and its tokens. Some
/// hold a second fault, which an own row would answer with another refusal.
fn naming(target: &str) -> Vec<(String, Value, Vec<Value>)> {
    let file = json!({"evidence_ref": {"path": "src/a.rs", "git_object_id": "a".repeat(40)}});
    let approval = json!({"approval_object_id": target});
    let mut before_time = observe("early", target, "about");
    before_time["spec"]["observed_at"] = json!(-1);
    let stale_successor = supersede(target, row("next", 0, "next"));
    let erase = json!({"op": "erase_decision", "object_id": target, "operator_id": "operator"});
    let mut ways = vec![
        ("erases", erase),
        ("retires", retire_decision(target)),
        ("supersedes", supersede(target, row("next", 9, "next"))),
        ("supersedes with no newer revision", stale_successor),
        ("marks stale", disposition(target, "mark_stale", json!({}))),
        ("disputes", disposition(target, "mark_disputed", file)),
        ("approves by", disposition("own", "mark_stale", approval)),
        ("depends on ahead of time", before_time),
    ]
    .into_iter()
    .map(|(way, operation)| (way.to_owned(), operation, vec![]))
    .collect::<Vec<_>>();
    for kind in [
        "implements",
        "applicability_target",
        "about",
        "cites",
        "any other",
    ] {
        let operation = observe("dep", target, kind);
        ways.push((format!("depends on, {kind}"), operation, vec![]));
    }
    // A dependency behind one on an own row is judged as the first is.
    let mut behind = observe("behind", "own", "cites");
    let second = json!({"dependency_object_id": target, "dependency_kind": "cites"});
    let dependencies = behind["spec"]["dependencies"].as_array_mut();
    dependencies.unwrap().push(second);
    ways.push(("depends on, behind an own row".to_owned(), behind, vec![]));
    let token = json!({"object_id": target, "known_as_of": 1});
    let operation = insert(row("t", 1, "t"));
    ways.push(("holds a token of".to_owned(), operation, vec![token]));
    ways
}

/// RM4. A row of another project, live or retired, a record that another principal alone reads, a scope's row and a
/// domain's row answer each commit that names one as an id never written does, the whole answer alike, and nothing
/// is written. Each row's own reader is taken in the same history.
#[tokio::test]
async fn a_target_outside_the_routes_scope_answers_as_an_id_never_written() {
    let daemon = KernelDaemon::start().await;
    let elsewhere = daemon.data_home().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let bob = Reader::open(&daemon, 22, daemon.project(), "b", Some("bob")).await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    let other = Reader::open(&daemon, 24, &elsewhere, "e", None).await;
    let gone = |id: &str| vec![retire_decision(id)];
    let rows = |of: &str| ["live", "gone"].map(|id| row(&format!("{of}-{id}"), 1, id));
    let hers = rows("hers").map(|row| insert(alone(row))).to_vec();
    let theirs = rows("theirs").map(insert).to_vec();
    none.committed("own", vec![insert(row("own", 1, "own"))])
        .await;
    alice.committed("hers", hers).await;
    alice.committed("hers-gone", gone("hers-gone")).await;
    other.committed("theirs", theirs).await;
    other.committed("theirs-gone", gone("theirs-gone")).await;

    let scope = format!("project:{}", daemon.project_digest());
    let her_scope = format!("{scope}:{ALICE}");
    let outside = [
        "hers-live",
        "hers-gone",
        "theirs-live",
        "theirs-gone",
        &scope,
        &her_scope,
        "domain:memory",
    ];
    let states = daemon.store().object_states(&outside.map(str::to_owned));
    assert!(states.unwrap().1.iter().all(Option::is_some));
    let tip = daemon.tip();
    for reader in [&bob, &none] {
        let send = async |key: String, (_, operation, tokens): (String, Value, Vec<Value>)| {
            let mut request = commit_request(reader.root, &key, &key, vec![operation]);
            request["session_id"] = json!(reader.session);
            request["tokens"] = json!(tokens);
            daemon.call_on(reader.route, request).await
        };
        // An id that is none is malformed, of any kind, and also behind one that the route may not name.
        for (index, malformed) in [" ", "AKIAQ7RSTUVWXYZ23456"].into_iter().enumerate() {
            let alone = observe("alone", malformed, "about");
            let mut behind = observe("behind", "hers-live", "cites");
            let first = &behind["spec"]["dependencies"][0];
            behind["spec"]["dependencies"] = json!([first, alone["spec"]["dependencies"][0]]);
            for operation in [alone, behind] {
                let key = operation["spec"]["object_id"].to_string();
                let operation = (String::new(), operation, vec![]);
                let answer = send(format!("{key} {index}"), operation).await;
                assert_eq!(answer, refused("invalid_input"), "{key} {malformed:?}");
            }
        }
        for (index, unwritten) in naming("never-written").into_iter().enumerate() {
            let way = unwritten.0.clone();
            let unwritten = send(format!("{index}-never"), unwritten).await;
            assert_eq!(unwritten, refused("not_found"), "{way}");
            for target in outside {
                let named = naming(target).swap_remove(index);
                let answer = send(format!("{index}-{target}"), named).await;
                assert_eq!(answer, unwritten, "{} {way} {target}", reader.session);
            }
        }
    }
    assert_eq!(daemon.tip(), tip, "a refused commit writes nothing");
    for (reader, target) in [
        (&alice, "hers-live"),
        (&other, "theirs-live"),
        (&none, "own"),
    ] {
        let taken = vec![observe(target, target, "cites"), retire_decision(target)];
        reader.committed(target, taken).await;
    }
    daemon.shutdown().await;
}

/// `operation` whose new row names `id` under `member`.
fn citing(member: &str, id: &str, mut operation: Value) -> Value {
    operation["spec"][member] = json!(id);
    operation
}

/// Lays down evidence, an anchor and a live citer of both, each named after the row `of` and under its scope.
/// The evidence is classed above the rows that cite nothing.
fn lay_cited(store: &kernel::KernelStore, of: &str) {
    let rows = store.decisions_for_objects_as_of(&[of.to_owned()], store.tip().unwrap());
    let scope = rows.unwrap().remove(0).scope_id.unwrap();
    let evidence = ingest_request(of, of.as_bytes(), Sensitivity::Sensitive);
    store.ingest_artifact(evidence).unwrap();
    let anchor = AnchorSpec {
        anchor_id: format!("anchor-{of}"),
        object_id: format!("anchor-object-{of}"),
        domain_id: "memory".into(),
        source_kind: "repo".into(),
        source_id: format!("anchor-{of}"),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
        value: AnchorValue::ReachableFrom {
            oid: "a".repeat(40),
            captures: Vec::new(),
        },
    };
    let mut citer = memory_decision_spec(&format!("{of}-citer"), &scope, "NAMING", "cites");
    citer.evidence_id = Some(format!("evidence-{of}"));
    citer.anchor_id = Some(format!("anchor-{of}"));
    let written = store.commit(intent(&format!("cite-{of}")), |envelope| {
        envelope.insert_anchor(anchor)?;
        envelope.insert_decision(citer)?;
        Ok(String::new())
    });
    written.unwrap();
}

/// OQ6. A new row cites evidence that its route reads a citer of, or that no scoped row cites yet, and names an
/// anchor that a row its route reads names. Any other of the two answers as an id never written, at the same point
/// among the kernel's checks: behind those of a malformed row, and not at all where the row folds and cites nothing.
#[tokio::test]
async fn a_new_row_cites_no_evidence_and_no_anchor_of_another_reader() {
    let daemon = KernelDaemon::start().await;
    let elsewhere = daemon.data_home().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    let other = Reader::open(&daemon, 24, &elsewhere, "e", None).await;
    // The own row stands in the domain of the fixture's evidence, so the store holds that domain.
    let mut own = row("own", 1, "own");
    own["domain_id"] = json!("domain");
    let hers = insert(alone(row("hers", 1, "hers")));
    let theirs = insert(row("theirs", 1, "theirs"));
    none.committed("own", vec![insert(own)]).await;
    alice.committed("hers", vec![hers]).await;
    other.committed("theirs", vec![theirs]).await;
    let store = daemon.store();
    for of in ["own", "hers", "theirs"] {
        lay_cited(&store, of);
    }
    let free = ingest_request("free", b"free", Sensitivity::Normal);
    store.ingest_artifact(free).unwrap();
    // A blank evidence row and a blank anchor row, live, which no writer lays down: neither stands in for an id that
    // the route may not cite.
    let db = rusqlite::Connection::open(store.db_path_for_test()).unwrap();
    for (table, key, id) in [
        ("evidence_meta", "evidence_id", "evidence-own"),
        ("anchors", "anchor_id", "anchor-own"),
    ] {
        db.execute_batch(&format!(
            "CREATE TEMP TABLE row AS SELECT * FROM {table} WHERE {key}='{id}';
             CREATE TEMP TABLE object AS SELECT * FROM object_registry
              WHERE object_id=(SELECT object_id FROM row);
             UPDATE object SET object_id='blank-{table}', source_id='blank-{table}';
             UPDATE row SET {key}='', object_id='blank-{table}';
             INSERT INTO object_registry SELECT * FROM object;
             INSERT INTO {table} SELECT * FROM row;
             DROP TABLE row; DROP TABLE object;"
        ))
        .unwrap();
    }

    let mut observes = observe("new", "own", "about");
    observes["spec"]["dependencies"] = json!([]);
    let mut supersedes = supersede("own", row("new", 2, "new"));
    supersedes["spec"]["domain_id"] = json!("domain");
    let ways = [insert(row("new", 1, "new")), supersedes, observes];
    let mut later = row("later", 3, "later");
    later["domain_id"] = json!("domain");
    none.committed("later", vec![insert(later.clone())]).await;
    let tip = daemon.tip();
    // An anchor id that holds a secret is no id: each way refuses it as malformed, a fold too, which cites nothing.
    let fold = supersede("own", later);
    for operation in ways.iter().chain([&fold]) {
        let key = format!("secret {operation}");
        let operation = citing("anchor_id", "AKIAQ7RSTUVWXYZ23456", operation.clone());
        let answer = none.commit(&key, vec![operation]).await;
        assert_eq!(answer, refused("invalid_input"), "{key}");
    }
    for (member, prefix) in [("evidence_id", "evidence"), ("anchor_id", "anchor")] {
        for sound in &ways {
            let mut malformed = sound.clone();
            malformed["spec"]["source_id"] = json!(" ");
            for (operation, reason) in [(sound, "not_found"), (&malformed, "invalid_input")] {
                for of in ["never", "hers", "theirs"] {
                    let id = format!("{prefix}-{of}");
                    let key = format!("{} {reason} {id}", sound["op"]);
                    let operation = citing(member, &id, operation.clone());
                    let answer = none.commit(&key, vec![operation]).await;
                    assert_eq!(answer, refused(reason), "{key}");
                }
            }
        }
    }
    assert_eq!(daemon.tip(), tip, "a refused commit writes nothing");
    // A fold keeps the survivor's row and cites nothing, so its answer tells nothing of the evidence it names.
    let survivor = row("survivor", 5, "survivor");
    none.committed("survivor", vec![insert(survivor.clone())])
        .await;
    for of in ["never", "theirs"] {
        let source = format!("folds-{of}");
        let fold = supersede(&source, survivor.clone());
        let fold = citing("evidence_id", &format!("evidence-{of}"), fold);
        let folded = insert(row(&source, 1, "folds"));
        none.committed(&source, vec![folded]).await;
        none.committed(&format!("fold-{of}"), vec![fold]).await;
    }
    // Its own evidence and anchor, evidence that no row cites yet, and alice's by alice.
    let cites = |of: &str, row: Value| {
        let named = citing("anchor_id", &format!("anchor-{of}"), insert(row));
        citing("evidence_id", &format!("evidence-{of}"), named)
    };
    let free = citing(
        "evidence_id",
        "evidence-free",
        insert(row("free", 1, "free")),
    );
    let own = cites("own", row("cites-own", 1, "own"));
    let hers = cites("hers", alone(row("cites-hers", 1, "hers")));
    none.committed("cites", vec![own, free]).await;
    alice.committed("cites", vec![hers]).await;
    // An anchor that an observation of the route alone still names stays the route's to name.
    let seen = citing("anchor_id", "anchor-own", ways[2].clone());
    none.committed("seen", vec![seen]).await;
    let retired = ["own-citer", "cites-own"].map(retire_decision).to_vec();
    none.committed("retired", retired).await;
    let named = row("names-own", 1, "own");
    let named = citing("anchor_id", "anchor-own", insert(named));
    none.committed("names-own", vec![named]).await;
    // One whose every row of the route is retired is the route's no longer.
    let retired = ["hers-citer", "cites-hers"].map(retire_decision).to_vec();
    alice.committed("retired", retired).await;
    let named = insert(alone(row("names-hers", 1, "hers")));
    let named = citing("anchor_id", "anchor-hers", named);
    let answer = alice.commit("names-hers", vec![named]).await;
    assert_eq!(answer, refused("not_found"));
    daemon.shutdown().await;
}

/// An egress decision on a principal's bytes tells their class to a route that names her, and answers each other reader
/// of the project as for bytes that nobody holds, where her record cites them by its own row and where it cites them by
/// an event alone. Each reader is asked twice, and between the two her scope loses the row of its `entity` term and
/// holds its id and its project term: the owner is judged by the scope's id first. Rejects an owner's test that goes
/// by the stored terms alone, which tells bob and the route of nobody `under_declared` there.
#[tokio::test]
async fn an_egress_decision_tells_another_reader_nothing_of_a_principals_bytes() {
    let daemon = KernelDaemon::start().await;
    seed_domain(&daemon.store());
    let alice = Reader::open(&daemon, 21, daemon.project(), "a", Some("alice")).await;
    let bob = Reader::open(&daemon, 22, daemon.project(), "b", Some("bob")).await;
    let none = Reader::open(&daemon, 23, daemon.project(), "n", None).await;
    let hers = insert(alone(row("hers", 1, "hers")));
    alice.committed("hers", vec![hers]).await;
    lay_cited(&daemon.store(), "hers");
    let by_an_event = ingest_request("event", b"hers by an event", Sensitivity::Sensitive);
    let by_an_event = daemon.store().ingest_artifact(by_an_event).unwrap();
    let event = kernel::DecisionEventSpec {
        event_kind: "cited".into(),
        payload: kernel::DecisionEventPayload {
            summary: "cited".into(),
        },
        evidence_id: Some(by_an_event.evidence_id),
        recorded_at: 1,
    };
    let appended = daemon.store().commit(intent("event-hers"), |envelope| {
        envelope.append_decision_event("d-hers", event)?;
        Ok(String::new())
    });
    appended.unwrap();
    let readers = [
        (&alice, "under_declared", "under_declared"),
        (&bob, "wrong_scope", "unknown_sensitive"),
        (&none, "wrong_scope", "unknown_sensitive"),
    ];
    let db = rusqlite::Connection::open(daemon.store().db_path_for_test()).unwrap();
    for (nth, (reader, local, remote)) in readers.iter().chain(&readers).enumerate() {
        if nth == readers.len() {
            let lost = "DELETE FROM scope_term WHERE dimension='entity'";
            assert_eq!(db.execute(lost, []), Ok(1));
        }
        for (digest, owner) in [
            (sha256_hex(b"hers"), "hers-citer"),
            (by_an_event.digest.clone(), "hers"),
        ] {
            for (destination, reason) in [("local", local), ("remote", remote)] {
                let question = json!({
                    "artifact_digest": digest, "owning_object_id": owner,
                    "destination": destination, "asserted_sensitivity": "normal",
                });
                let answer = reader.call("kernel.egress.decide", question).await;
                let expected =
                    json!({"state": {"kind": "available"}, "decision": {"refused": reason}});
                assert_eq!(
                    answer, expected,
                    "{nth}: {}, {owner}, {destination}",
                    reader.session
                );
            }
        }
    }
    daemon.shutdown().await;
}
