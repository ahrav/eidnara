#![cfg(feature = "test-support")]
//! The store's list of the objects that a commit took back or changed (`crates/kernel/src/taken_back.rs`).

use kernel::{
    AdmissionEvent, AdmissionRequest, CommitIntent, DecisionPayload, DecisionSpec, DomainSpec,
    Envelope, EventKind, KernelError, KernelStore, Sensitivity, SourceClass, TaintClass,
};

// The first 16 bytes of the SHA-256 of each id, by `printf '%s' <id> | sha256sum`.
const DOMAIN: &str = "1349a4a879fef77c2aa5d7f301bb762f";
const FIRST: &str = "6d4f5b6710d6e514242eb417cc4dcbb5";
const SECOND: &str = "16feece28ad52aeb3cc3d752f4c0052a";

fn commit(
    store: &KernelStore,
    key: &str,
    operation: impl FnOnce(&mut Envelope<'_>) -> Result<(), KernelError>,
) -> bool {
    let intent = CommitIntent {
        producer: "kernel-taken-back-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    };
    let receipt = store.commit(intent, |envelope| {
        operation(envelope).map(|()| String::new())
    });
    receipt.unwrap().replayed
}

fn decision(index: i64) -> DecisionSpec {
    DecisionSpec {
        decision_id: format!("decision-{index}"),
        object_id: format!("decision-object-{index}"),
        domain_id: "domain".to_string(),
        proposition_id: None,
        scope_id: None,
        anchor_id: None,
        evidence_id: None,
        decision_kind: "architecture".to_string(),
        payload: DecisionPayload {
            summary: format!("decision {index}"),
            rationale: format!("reason {index}"),
        },
        source_kind: "fixture".to_string(),
        source_id: "decision-lineage".to_string(),
        source_revision: index,
        sensitivity: Sensitivity::Normal,
    }
}

fn mark_stale(envelope: &mut Envelope<'_>, object_id: &str) -> Result<(), KernelError> {
    let request = AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object_id.to_string()),
        source_class: Some(SourceClass::TrustedLocalCode),
        taint_class: Some(TaintClass::CurrentCode),
        event: AdmissionEvent {
            kind: EventKind::MarkStale,
            trigger_object_id: None,
            approval_object_id: None,
            evidence_id: None,
            reason: "marked".to_string(),
        },
    };
    envelope.record_admission(request).map(|_| ())
}

/// The entries of the list in `root`, behind the 16 bytes of its making.
fn entries(root: &std::path::Path) -> Vec<String> {
    let bytes = std::fs::read(root.join("taken-back")).unwrap();
    let hex = |entry: &[u8]| entry.iter().map(|byte| format!("{byte:02x}")).collect();
    bytes[16..].chunks(16).map(hex).collect()
}

/// A list that named the new version of a correction, an admission decision in the place of its subject, an object
/// that the commit itself made, or nothing at a replay, would cut a block that holds the memory still, or keep one
/// whose memory is gone.
#[test]
fn a_commit_lists_what_it_took_back_or_changed_and_nothing_that_it_made() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    commit(&store, "made", |envelope| {
        envelope.insert_domain(DomainSpec {
            domain_id: "domain".to_string(),
            object_id: "domain-object".to_string(),
            name: "fixture".to_string(),
            source_kind: "fixture".to_string(),
            source_id: "domain".to_string(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
        })?;
        envelope.insert_decision(decision(1))?;
        mark_stale(envelope, "domain-object")
    });
    assert_eq!(entries(root.path()), [] as [&str; 0]);

    commit(&store, "corrected", |envelope| {
        envelope
            .correct_decision("decision-object-1", decision(2))
            .map(|_| ())
    });
    assert_eq!(entries(root.path()), [FIRST]);

    commit(&store, "marked", |envelope| {
        mark_stale(envelope, "domain-object")
    });
    let retire =
        |envelope: &mut Envelope<'_>| envelope.retire_decision("decision-object-2").map(|_| ());
    assert!(!commit(&store, "retired", retire));
    assert_eq!(entries(root.path()), [FIRST, DOMAIN, SECOND]);

    assert!(commit(&store, "retired", retire));
    assert_eq!(entries(root.path()), [FIRST, DOMAIN, SECOND, SECOND]);

    // An act that changes no row names its object itself, under the name that an answer gives for it.
    store
        .record_taken_back(&["domain-object".to_string()])
        .unwrap();
    assert_eq!(entries(root.path()).last().unwrap(), DOMAIN);
    assert_eq!(kernel::taken_back_entry("domain-object"), DOMAIN);
}

/// A list that an open kept past its bound would grow without end, and one kept with a cut entry would shift every
/// later one. A list made anew under the same first bytes would read, to a holder of an older answer, as one that
/// nothing was appended to.
#[test]
fn an_open_makes_a_list_anew_that_is_over_its_bound_or_cut_and_keeps_any_other() {
    let root = tempfile::tempdir().unwrap();
    let list = root.path().join("taken-back");
    let store = KernelStore::open(root.path()).unwrap();
    store
        .record_taken_back(&["domain-object".to_string()])
        .unwrap();
    drop(store);
    let kept = std::fs::read(&list).unwrap();
    assert_eq!(kept.len(), 32);

    drop(KernelStore::open(root.path()).unwrap());
    assert_eq!(std::fs::read(&list).unwrap(), kept);

    for unusable in [vec![0; (1 << 20) + 16], kept[..20].to_vec()] {
        std::fs::write(&list, unusable).unwrap();
        drop(KernelStore::open(root.path()).unwrap());
        let made = std::fs::read(&list).unwrap();
        assert_eq!(made.len(), 16);
        assert_ne!(made, kept[..16]);
    }
}
