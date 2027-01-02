//! Which change events keep their payload in the log behind the outbox's prune, which takes the outbox's copy.

use kernel::{ConsumerAbandonment, EventKind, RemediationTarget, Sensitivity};

use crate::fixtures::*;
use crate::harness::Proof;

/// Each change event in its order: its kind, then `=` where its payload is the outbox row's, `-` where it has none and
/// `?` where it has another.
fn logged(proof: &Proof) -> String {
    let events = "SELECT group_concat(change_kind||state,' ') FROM (
        SELECT e.change_kind,CASE WHEN e.payload IS NULL THEN '-' WHEN e.payload=o.payload THEN '=' ELSE '?' END AS state
        FROM change_event e JOIN outbox o USING(commit_seq,ordinal) ORDER BY commit_seq,ordinal)";
    proof.db().query_row(events, [], |row| row.get(0)).unwrap()
}

#[test]
fn an_ordinary_change_has_its_payload_in_the_outbox_alone() {
    let proof = Proof::open();
    let (batch, evidence) = (intent("batch"), ingest("one", b"one", Sensitivity::Normal));
    let write = |envelope: &mut kernel::Envelope<'_>, _: &[kernel::ArtifactHandle]| {
        envelope.insert_domain(root_domain())?;
        envelope.insert_decision(decision(1))?;
        envelope.insert_observation(observation(1, "decision-object-1"))?;
        envelope.record_admission(subject_request("decision-object-1", EventKind::Other))?;
        Ok(String::new())
    };
    let store = proof.store();
    (store.ingest_exact_artifacts_with(batch, vec![evidence], None, write)).unwrap();
    let kinds = "insert- insert- decision_insert- observation_insert- deny-";
    assert_eq!(logged(&proof), kinds);
    let whole = r#"{"change_kind":"decision_insert","object":{"object_id":"decision-object-1","object_kind":"decision","domain_id":"domain","source_kind":"fixture","source_id":"decision-lineage","source_revision":1,"created_commit_seq":1,"invalidated_commit_seq":null,"superseded_by":null,"sensitivity":"normal"},"replaced_object_id":null}"#;
    let same = format!("outbox WHERE object_kind='decision' AND CAST(payload AS TEXT)='{whole}'");
    assert_eq!(proof.count_table(&same), 1);
}

/// The log of an earlier build holds each payload. This build keeps those, and behind them that of each act on what is
/// stored, and the log tells of both once the outbox is empty and the store is opened anew.
#[test]
fn the_log_keeps_an_earlier_builds_payloads_and_that_of_each_act() {
    let mut proof = Proof::open();
    let mut approval = decision(1);
    approval.decision_kind = "adr_accepted".to_string();
    proof.commit(intent("earlier"), |envelope| {
        envelope.insert_domain(root_domain())?;
        envelope.insert_decision(approval)?;
        envelope.register_outbox_consumer("abandoned", 1)?;
        envelope.register_outbox_consumer("retired", 1)?;
        Ok(String::new())
    });
    let earlier = "UPDATE change_event AS e SET payload=o.payload FROM outbox o
                   WHERE (o.commit_seq,o.ordinal)=(e.commit_seq,e.ordinal)";
    assert_eq!(proof.db().execute(earlier, []), Ok(4));
    proof.restart();
    // Whoever hands in an artifact names the kind of its object, and may name that of an admission.
    let [first, _] = [Sensitivity::Normal, Sensitivity::Secret].map(|class| {
        let mut evidence = ingest("one", b"one", class);
        evidence.object_kind = "admission_decision".to_string();
        proof.store().ingest_artifact(evidence)
    });
    proof.commit(intent("acts"), |envelope| {
        let object_id = "decision-object-1".to_string();
        envelope.revoke_approval(&object_id, "withdrawn")?;
        let text = RemediationTarget::DecisionPayload { object_id };
        envelope.remediate_text(text, "operator-1", 42)?;
        envelope.retire_outbox_consumer("retired", 0, 42)?;
        let abandonment = ConsumerAbandonment {
            operator_id: "operator-1".to_string(),
            reason: "gone".to_string(),
            abandoned_at: 42,
            barrier_id: None,
        };
        envelope.abandon_outbox_consumer("abandoned", abandonment)?;
        Ok(String::new())
    });
    let deletion = deletion("delete", &first.unwrap().digest);
    proof.store().delete_artifact(deletion).unwrap();
    let kinds = "insert= decision_insert= consumer_register= consumer_register= insert- classify= approval_revoke= \
                 operator_remediation= consumer_deregister= consumer_abandon= artifact_deletion= artifact_deletion= \
                 artifact_deletion= artifact_deletion=";
    assert_eq!(logged(&proof), kinds);
    let tip = proof.tip();
    let live = proof.store().known_as_of(tip).unwrap().objects;
    let live: Vec<_> = live.iter().map(|object| &object.object_id).collect();
    assert_eq!(live, [DOMAIN_OBJECT]);

    let log = format!(
        "SELECT json_group_array(json_array(commit_seq,ordinal,hex(payload)) ORDER BY commit_seq,ordinal)
         FROM change_event WHERE commit_seq<={tip}"
    );
    let log = |proof: &Proof| {
        proof
            .db()
            .query_row(&log, [], |row| row.get::<_, String>(0))
    };
    let before = log(&proof);
    proof.commit(intent("reader"), |envelope| {
        envelope.register_outbox_consumer("reader", 42)?;
        Ok(String::new())
    });
    let store = proof.store();
    store.acknowledge_outbox("reader", tip + 1, 42).unwrap();
    store.prune_outbox().unwrap();
    assert_eq!(proof.count_table("outbox"), 0);
    proof.restart();
    assert_eq!(log(&proof), before);
}
