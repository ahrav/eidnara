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

/// The entries of the list in `root`, behind the 16 bytes of its name.
fn entries(root: &std::path::Path) -> Vec<String> {
    let bytes = std::fs::read(root.join("taken-back")).unwrap();
    let hex = |entry: &[u8]| entry.iter().map(|byte| format!("{byte:02x}")).collect();
    bytes[16..].chunks(16).map(hex).collect()
}

/// A list that named the new version of a correction, an admission decision in the place of its subject, or an object
/// that the commit itself made, would cut a row that holds the memory still, or keep one whose memory is gone. One
/// that had its entry only behind the commit would keep a rule of a commit that stood while its answer was lost. One
/// that had it only ahead would keep it for a reader that noted the list between the entry and the commit, with an
/// answer from before the commit. One with no entry at a replay would keep it where the first answer was lost with
/// the entry behind its commit, and one that read at a replay a payload which the change log no longer keeps would fail
/// the replay.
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
    assert_eq!(entries(root.path()), [FIRST, FIRST]);

    commit(&store, "marked", |envelope| {
        mark_stale(envelope, "domain-object")
    });
    let retire =
        |envelope: &mut Envelope<'_>| envelope.retire_decision("decision-object-2").map(|_| ());
    assert!(!commit(&store, "retired", retire));
    let listed = [FIRST, FIRST, DOMAIN, DOMAIN, SECOND, SECOND];
    assert_eq!(entries(root.path()), listed);

    assert!(commit(&store, "retired", retire));
    let listed = [listed.as_slice(), &[SECOND]].concat();
    assert_eq!(entries(root.path()), listed);

    // A commit that fails behind its changes had its first entry, which 16 bytes of ones and the entry once more void,
    // and leaves the store as it was.
    let intent = CommitIntent {
        producer: "kernel-taken-back-test".to_string(),
        operation_key: "failed".to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    };
    let failed = store.commit_with_fault_after_events_for_test(intent, |envelope| {
        mark_stale(envelope, "domain-object").map(|()| String::new())
    });
    assert_eq!(failed.unwrap_err(), KernelError::Fault);
    const VOID: &str = "ffffffffffffffffffffffffffffffff";
    let listed = [listed.as_slice(), &[DOMAIN, VOID, DOMAIN]].concat();
    assert_eq!(entries(root.path()), listed);
    assert!(!commit(&store, "failed", |envelope| mark_stale(
        envelope,
        "domain-object"
    )));

    // An act that changes no row names its object itself, under the name that an answer gives for it.
    store
        .record_taken_back(&["domain-object".to_string()])
        .unwrap();
    let listed = [listed.as_slice(), &[DOMAIN, DOMAIN, DOMAIN]].concat();
    assert_eq!(entries(root.path()), listed);
    assert_eq!(kernel::taken_back_entry("domain-object"), DOMAIN);

    // Behind the outbox's prune an ordinary event holds no payload, and a replay of its commit names nothing more: the
    // entries ahead of that commit named it. A replay that read each payload as there would fail.
    let reader = CommitIntent {
        producer: "kernel-taken-back-test".to_string(),
        operation_key: "reader".to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    };
    let reader = store.commit(reader, |envelope| {
        envelope.register_outbox_consumer("reader", 42)?;
        Ok(String::new())
    });
    let tip = reader.unwrap().commit_seq;
    store.acknowledge_outbox("reader", tip, 42).unwrap();
    store.prune_outbox().unwrap();
    let listed = entries(root.path());
    assert!(commit(&store, "marked", |envelope| mark_stale(
        envelope,
        "domain-object"
    )));
    assert_eq!(entries(root.path()), listed);
}

/// A list that an open kept past its bound would grow without end, and one kept with a cut entry would shift every
/// later one. A list made anew under the same name would read, to a holder of an older answer, as one that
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

/// A list that kept its name across a restore would read, to a holder of an answer of the store before, as one that
/// nothing was appended to, though the store that it is of is another. A name that the store gave otherwise than the
/// file has it would make every reader's list one of another store. A list that a restore named anew only behind its
/// last step would keep its name where the process ends between the displacement and that step.
#[test]
fn a_restore_names_the_list_anew_and_the_store_names_it_as_the_file_has_it() {
    use std::os::unix::fs::PermissionsExt as _;
    let root = tempfile::tempdir().unwrap();
    let destination = tempfile::tempdir().unwrap();
    std::fs::set_permissions(destination.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let named = |store: &KernelStore| {
        let bytes = std::fs::read(root.path().join("taken-back")).unwrap();
        let hex: String = bytes[..16]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        // The store names the list by its first bytes and by the inode number of its file, as `stat` gives it.
        use std::os::unix::fs::MetadataExt as _;
        let inode = std::fs::metadata(root.path().join("taken-back"))
            .unwrap()
            .ino();
        let list = format!("{hex}{inode:016x}");
        assert_eq!(store.taken_back_list().unwrap(), list);
        (hex, bytes.len())
    };
    let backup = store
        .backup(kernel::BackupRequest {
            destination_directory: destination.path().to_path_buf(),
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(600),
            capture_pin_expires_at: None,
        })
        .unwrap();
    store
        .record_taken_back(&["domain-object".to_string()])
        .unwrap();
    let (before, length) = named(&store);
    assert_eq!(length, 32);

    // A restore that ends ahead of the displacement leaves the list as it is: the store that stands was never out of
    // its place. One that ends behind it names the list anew though the old store is put back: a process exit there
    // would leave the backup standing, and the list may not read as the one of the store before.
    let fault = |fault| store.restore_with_fault_for_test(&backup.destination_path, fault);
    fault(kernel::RestoreFault::BeforeDisplace).unwrap_err();
    assert_eq!(named(&store), (before.clone(), 32));
    fault(kernel::RestoreFault::AfterDisplace).unwrap_err();
    let (displaced, length) = named(&store);
    assert_eq!(length, 16);
    assert_ne!(displaced, before);

    store
        .record_taken_back(&["domain-object".to_string()])
        .unwrap();
    store.restore(&backup.destination_path).unwrap();
    let (after, length) = named(&store);
    assert_eq!(length, 16);
    assert_ne!(after, displaced);
    assert_ne!(after, before);
}
