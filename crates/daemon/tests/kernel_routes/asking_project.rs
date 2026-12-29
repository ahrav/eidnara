//! What a route is told of bytes, and which evidence it may cite, by what its own project holds of them.

use super::*;

/// The digest that the daemon names the project of `route` by.
fn digest_of(daemon: &Daemon, route: RouteHandle) -> String {
    daemon.handler.project_digest_for_test(route).unwrap()
}

/// Ingests `payload` as the evidence `evidence-{key}` under the operation key that a route of the project `holder`
/// gives the store. Returns the digest.
fn ingest_for(daemon: &Daemon, holder: &str, key: &str, payload: &str, class: HeldClass) -> String {
    let mut request = ingest_request(key, payload.as_bytes(), class.1);
    request.provider_egress = class.2;
    request.intent = intent(&format!("{holder}:artifact_ingest:{key}"));
    let handle = daemon.store().ingest_artifact(request).unwrap();
    assert_eq!(handle.evidence_id, format!("evidence-{key}"));
    handle.digest
}

/// Lays `evidence_id` in the row of the route's decision `index` by hand, as an earlier build's route took a citation of
/// another project's evidence.
fn cite_by_hand(store: &kernel::KernelStore, index: i64, evidence_id: &str) {
    let db = rusqlite::Connection::open(store.db_path_for_test()).unwrap();
    let cite = "UPDATE decisions SET evidence_id=?1 WHERE object_id=?2";
    let object_id = format!("decision-object-{index}");
    assert_eq!(db.execute(cite, [evidence_id, &object_id]).unwrap(), 1);
}

/// Bytes that another project alone holds, in each class and behind a purge, answer the egress decision and the batch
/// as bytes that nobody holds. The answers are written out. Two owners of the route's own that a store of an earlier
/// build can hold ask for the egress decision as well: one cites the other project's evidence by its events and one by
/// its own row, so the decision reads the facts of all but the purged bytes, whose evidence row the purge ended. The
/// project's own
/// secret is refused for `local` by both, which rejects a reader that answers each question as for bytes that nobody
/// holds.
#[tokio::test]
async fn bytes_the_project_does_not_hold_are_bytes_nobody_holds() {
    use Sensitivity::{Normal, Secret, Sensitive};
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let (their_route, _) = daemon.bind_project("project-b").await;
    let (ours, theirs) = (
        digest_of(&daemon, daemon.route),
        digest_of(&daemon, their_route),
    );
    let own = [1, 2, 10, 11, 12, 13, 14].map(insert_decision).to_vec();
    assert_state(&daemon.commit("own", own, vec![]).await, "available", None);

    let allowed = ProviderEgress::RemoteAllowed;
    // The bytes, their digest, and the owner whose own row cites them.
    let mut asked = vec![("nobody's", "a".repeat(64), 1)];
    for (name, sensitivity, egress, owner) in [
        ("normal", Normal, allowed, 10),
        ("local-only", Normal, ProviderEgress::LocalOnly, 11),
        ("sensitive", Sensitive, allowed, 12),
        ("secret", Secret, allowed, 13),
        ("purged", Normal, allowed, 14),
    ] {
        let payload = format!("made-up bytes, {name}");
        let class = (name, sensitivity, egress);
        let digest = ingest_for(&daemon, &theirs, name, &payload, class);
        let cited = store.commit(intent(&format!("event-{name}")), |envelope| {
            let event = kernel::DecisionEventSpec {
                event_kind: "cited".to_string(),
                payload: kernel::DecisionEventPayload {
                    summary: "cited".to_string(),
                },
                evidence_id: Some(format!("evidence-{name}")),
                recorded_at: 1,
            };
            envelope.append_decision_event("decision-2", event)?;
            Ok(String::new())
        });
        cited.unwrap();
        cite_by_hand(&store, owner, &format!("evidence-{name}"));
        if name == "purged" {
            purge(&daemon, &digest);
        }
        asked.push((name, digest, owner));
    }
    let secret = ("secret", Secret, allowed);
    let own_secret = ingest_for(&daemon, &ours, "own-secret", "made-up bytes, own", secret);
    let cites = vec![citing_decision(3, "evidence-own-secret")];
    let cites = daemon.commit("cites-own-secret", cites, vec![]).await;
    assert_state(&cites, "available", None);

    let recorder = Recorder(std::sync::atomic::AtomicUsize::new(0));
    let verdict = async |owner: i64, digest: &str, destination: &str| {
        let candidate = json!({
            "object_id": format!("decision-object-{owner}"),
            "source_revision": owner,
            "artifact_digest": digest,
        });
        let request = eligibility_request(&daemon.project, SESSION, destination, vec![candidate]);
        let answer = daemon.call(daemon.route, request).await;
        assert_state(&answer, "available", None);
        answer["verdicts"][0]["verdict"].clone()
    };
    let mut report = String::new();
    for (held, digest, citer) in &asked {
        for (destination, word, judged) in [
            ("local", "wrong_scope", "ok"),
            ("remote", "unknown_sensitive", "provider_sensitive"),
        ] {
            // The first cites nothing, the second the other project's evidence by its events. The class of evidence
            // that an owner's own row cites is the owner's too, so the batch is not asked under the third.
            for owner in [1, 2, *citer] {
                for asserted in ["normal", "sensitive", "secret"] {
                    let object = format!("decision-object-{owner}");
                    let answer = daemon
                        .egress(&recorder, digest, destination, asserted, &object)
                        .await;
                    if answer != refused(word) {
                        report += &format!(
                            "egress: {held}, {destination}, asserted {asserted}, owner {owner}: {answer}\n"
                        );
                    }
                }
                if owner > 2 {
                    continue;
                }
                let answer = verdict(owner, digest, destination).await;
                if answer != json!(judged) {
                    report += &format!("batch: {held}, {destination}, owner {owner}: {answer}\n");
                }
            }
        }
    }
    assert!(report.is_empty(), "{report}");
    let answer = daemon
        .egress(
            &recorder,
            &own_secret,
            "local",
            "secret",
            "decision-object-3",
        )
        .await;
    assert_eq!(answer, refused("secret"));
    let answer = verdict(1, &own_secret, "local").await;
    assert_eq!(answer, json!("provider_sensitive"));
    assert_eq!(recorder.requests(), 0);
    daemon.handler.shutdown().await.unwrap();
}

/// A new decision, a successor and an observation that cite evidence which another project ingested answer as ones that
/// cite an id never written, and write nothing: where no row cites it, where the holder's own record cites it, behind
/// that record's retirement, and where a live record of the project itself cites it, as an earlier build took one. The
/// project cites its own evidence, and evidence whose row names no holder, as before. It rejects a check of the live
/// citing rows alone, and one that lets such a row speak ahead of the holder.
#[tokio::test]
async fn a_record_cites_a_reference_of_its_own_holder_alone() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let (their_route, their_root) = daemon.bind_project("project-b").await;
    let (ours, theirs) = (
        digest_of(&daemon, daemon.route),
        digest_of(&daemon, their_route),
    );
    let normal = ("normal", Sensitivity::Normal, ProviderEgress::RemoteAllowed);
    for (holder, key) in [
        (&theirs, "uncited"),
        (&theirs, "cited"),
        (&theirs, "retired"),
        (&theirs, "cited-here"),
        (&ours, "own"),
    ] {
        let payload = format!("made-up bytes, {key}");
        ingest_for(&daemon, holder, key, &payload, normal);
    }
    let unnamed = ingest_request("unnamed", b"made-up bytes, unnamed", Sensitivity::Normal);
    store.ingest_artifact(unnamed).unwrap();
    // The first seven are superseded below, one for each evidence id. The observations implement the eighth, and the
    // ninth cites the other project's evidence.
    let own = (1..=9).map(insert_decision).collect();
    let own = daemon.commit("own", own, vec![]).await;
    assert_state(&own, "available", None);
    cite_by_hand(&store, 9, "evidence-cited-here");
    let rows = vec![
        citing_decision(20, "evidence-cited"),
        citing_decision(21, "evidence-retired"),
    ];
    let retire = json!({"op": "retire_decision", "object_id": "decision-object-21"});
    for (key, operations) in [("rows", rows), ("retire", vec![retire])] {
        let answer = commit_b(&daemon, their_route, &their_root, key, operations).await;
        assert_state(&answer, "available", None);
    }

    let citing = |index: i64, evidence: &str| {
        let evidence = format!("evidence-{evidence}");
        let mut successor = decision_spec(40 + index);
        successor["evidence_id"] = json!(evidence);
        let mut observation = observation_implementing(50 + index, "decision-object-8");
        observation["spec"]["evidence_id"] = json!(evidence);
        [
            ("decision", citing_decision(30 + index, &evidence)),
            ("successor", supersede_decision(index, successor)),
            ("observation", observation),
        ]
    };
    let before = write_counts(&daemon);
    let mut report = String::new();
    for (index, evidence) in [
        (1, "never-written"),
        (2, "uncited"),
        (3, "cited"),
        (4, "retired"),
        (5, "cited-here"),
    ] {
        for (form, operation) in citing(index, evidence) {
            let key = format!("{evidence}, {form}");
            let answer = daemon.commit(&key, vec![operation], vec![]).await;
            if answer != json!({"state": {"kind": "invalid", "reason": "not_found"}}) {
                report += &format!("{key}: {}\n", answer["state"]);
            }
        }
    }
    assert!(report.is_empty(), "{report}");
    assert_eq!(write_counts(&daemon), before);
    for (index, evidence) in [(6, "own"), (7, "unnamed")] {
        for (form, operation) in citing(index, evidence) {
            let key = format!("{evidence}, {form}");
            let taken = daemon.commit(&key, vec![operation], vec![]).await;
            assert_state(&taken, "available", None);
        }
    }
    daemon.handler.shutdown().await.unwrap();
}
