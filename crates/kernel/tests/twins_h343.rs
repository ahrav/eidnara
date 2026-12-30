//! Outside seat h343 (explore, fields), not for landing: twins in the artifact store.
//!
//! Two evidence rows of two holders name one digest, as two names of a file system name one inode. Each test lets one
//! holder act and reads the other, then opens the store again. The reference is the link count: an unlink by one name
//! takes nothing from the other name, and the bytes go with the last link. The acts that the daemon's erase, its
//! delete of a session and the capture expiry use are scoped to one evidence row and keep that law. The store's own
//! `delete_artifact` is scoped to the digest also where the request names one evidence row, and its purge leaves a
//! tombstone that refuses the same bytes to every later holder.

#![cfg(feature = "test-support")]

mod source_fixture;

use std::time::{Duration, Instant};

use kernel::{
    ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest, ArtifactErrorKind,
    ArtifactHandle, ArtifactIngestRequest, KernelError, ProviderEgress, RepositoryProvenance,
    Sensitivity, is_forgotten_address,
};
use source_fixture::*;

const WORDS: &str = "quorblax twin the harbor opens at six";

struct Twins {
    fixture: Fixture,
    a: LedgerEntry,
    b: LedgerEntry,
}

/// Two holders publish the same words: two descriptors, two evidence rows, one digest, one object.
fn twins() -> Twins {
    let mut fixture = Fixture::open();
    fixture.publish("promoted_memory", "holder-a", 1, WORDS);
    fixture.publish("promoted_memory", "holder-b", 1, WORDS);
    let a = fixture.live_entry("promoted_memory", "holder-a").clone();
    let b = fixture.live_entry("promoted_memory", "holder-b").clone();
    assert_eq!(a.digest, b.digest, "two holders, one digest");
    assert_ne!(a.evidence_id, b.evidence_id, "two evidence rows");
    assert_eq!(
        fixture.count("SELECT COUNT(*) FROM evidence_meta WHERE invalidated_commit_seq IS NULL"),
        2
    );
    pass_consumer(&fixture);
    Twins { fixture, a, b }
}

/// The registered consumer passes every commit so far, as the daemon's claim publisher does in its next slice.
fn pass_consumer(fixture: &Fixture) {
    let tip = fixture.count("SELECT MAX(commit_seq) FROM commit_log");
    fixture.store.acknowledge_outbox(CONSUMER, tip, 1).unwrap();
}

fn read(fixture: &Fixture, entry: &LedgerEntry) -> Result<String, ArtifactErrorKind> {
    let handle = ArtifactHandle {
        digest: entry.digest.clone(),
        evidence_id: entry.evidence_id.clone(),
    };
    fixture
        .store
        .read_artifact(&handle)
        .map(|bytes| String::from_utf8(bytes).unwrap())
        .map_err(|error| error.kind())
}

fn evidence_object(entry: &LedgerEntry) -> String {
    entry
        .evidence_id
        .replacen("evidence-", "evidence-object-", 1)
}

/// The end of one holder as the daemon's erase makes it: its descriptor retired, then its evidence.
fn end_holder(fixture: &mut Fixture, entry: &LedgerEntry) {
    fixture.retire(&entry.object_id);
    let object = evidence_object(entry);
    fixture
        .store
        .commit(intent(&format!("retire-evidence-{object}")), |envelope| {
            envelope.retire_evidence(&object)?;
            Ok(String::new())
        })
        .unwrap();
    pass_consumer(fixture);
}

/// Asks the collector for the digest, as an erase does behind its commit. `true` says that no object stands.
fn ask_collector(fixture: &Fixture, digest: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    fixture
        .store
        .reclaim_artifact(digest, wall_ms(), deadline)
        .unwrap()
}

fn forget(fixture: &Fixture, entry: &LedgerEntry) -> Result<bool, KernelError> {
    let object = evidence_object(entry);
    let mut changed = false;
    let committed = fixture
        .store
        .commit(intent(&format!("forget-{object}")), |envelope| {
            changed = fixture.store.forget_artifact_address(envelope, &object)?;
            Ok(String::new())
        });
    committed.map(|_| changed)
}

fn stored_digest(fixture: &Fixture, entry: &LedgerEntry) -> String {
    fixture
        .inspect()
        .query_row(
            "SELECT artifact_digest FROM evidence_meta WHERE evidence_id=?1",
            [&entry.evidence_id],
            |row| row.get(0),
        )
        .unwrap()
}

fn deletion(kind: ArtifactDeletionKind, key: &str, evidence_id: &str) -> ArtifactDeletionRequest {
    ArtifactDeletionRequest {
        intent: intent(key),
        identity: ArtifactDeletionIdentity::EvidenceId(evidence_id.to_string()),
        kind,
        operator_id: audit(kind, "operator-1"),
        target_locator: audit(kind, "incident://1"),
        reason: audit(kind, "ordered by holder a"),
        deleted_at: wall_ms(),
    }
}

fn third_holder(fixture: &Fixture, key: &str) -> Result<ArtifactHandle, ArtifactErrorKind> {
    fixture
        .store
        .ingest_exact_artifact(ArtifactIngestRequest {
            intent: intent(&format!("artifact-{key}")),
            payload: WORDS.as_bytes().to_vec(),
            evidence_id: format!("evidence-{key}"),
            object_id: format!("evidence-object-{key}"),
            object_kind: "evidence".to_string(),
            domain_id: DOMAIN.to_string(),
            source_kind: "tool_output".to_string(),
            source_id: format!("native/{key}"),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: Some(RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: "abc123".to_string(),
            }),
        })
        .map_err(|error| error.kind())
}

/// The link count holds on the road that the daemon's erase takes: the end of one holder's rows, the collector asked
/// for the digest, the ended row's address overwritten. The twin reads its words through all of it and behind a
/// reopen, and the object goes with the last holder.
#[test]
fn the_end_of_one_holder_takes_nothing_from_its_twin_and_the_bytes_go_with_the_last() {
    let Twins { mut fixture, a, b } = twins();
    end_holder(&mut fixture, &a);
    assert!(
        !ask_collector(&fixture, &a.digest),
        "the object stands under the live twin"
    );
    assert_eq!(read(&fixture, &b).as_deref(), Ok(WORDS));
    assert_eq!(
        read(&fixture, &a),
        Err(ArtifactErrorKind::ReferenceUnavailable)
    );
    assert_eq!(
        forget(&fixture, &a),
        Ok(true),
        "the ended row's address is overwritten beside a live twin"
    );
    assert!(is_forgotten_address(&stored_digest(&fixture, &a)));
    assert_eq!(stored_digest(&fixture, &b), b.digest);
    let mut fixture = fixture.reopen();
    assert_eq!(read(&fixture, &b).as_deref(), Ok(WORDS), "behind a reopen");
    assert!(fixture.object_present(&b.digest));
    end_holder(&mut fixture, &b);
    assert!(
        ask_collector(&fixture, &b.digest),
        "the end of the last holder takes the bytes"
    );
    assert!(!fixture.object_present(&b.digest));
    let fixture = fixture.reopen();
    assert!(
        !fixture.object_present(&b.digest),
        "nothing comes back behind a reopen"
    );
}

/// The store's logical delete, named by holder A's evidence id alone, ends holder B's evidence row in the same commit:
/// the request's identity is resolved to the digest, and every live row of the digest is invalidated. B's descriptor
/// stays live over evidence that reads nothing. The bytes stand, and a third holder may bring the same words again.
#[test]
fn a_delete_named_by_one_holders_evidence_ends_the_twins_row_too() {
    let Twins { fixture, a, b } = twins();
    let request = deletion(ArtifactDeletionKind::Delete, "delete-a", &a.evidence_id);
    let result = fixture.store.delete_artifact(request).unwrap();
    assert_eq!(
        result.affected_object_ids,
        [evidence_object(&a), evidence_object(&b)],
        "the request named a's row, and b's row is ended with it"
    );
    let unavailable = Err(ArtifactErrorKind::ReferenceUnavailable);
    assert_eq!(read(&fixture, &a), unavailable);
    assert_eq!(
        read(&fixture, &b),
        unavailable,
        "the twin lost its evidence by an act it did not make"
    );
    assert!(
        fixture.object_present(&b.digest),
        "a delete is logical: the bytes stand"
    );
    let live = |table: &str| {
        fixture.count(&format!(
            "SELECT COUNT(*) FROM {table} WHERE invalidated_commit_seq IS NULL"
        ))
    };
    assert_eq!((live("evidence_meta"), live("observations")), (0, 2));
    let fixture = fixture.reopen();
    assert_eq!(read(&fixture, &b), unavailable, "behind a reopen");
    assert!(third_holder(&fixture, "holder-c").is_ok());
}

/// The store's purge, named by holder A's evidence id alone, unlinks the object that holder B's live row names and
/// leaves a tombstone of the digest: a holder that brings the same words later is refused, also behind a reopen.
#[test]
fn a_purge_named_by_one_holders_evidence_takes_the_twins_bytes_and_refuses_them_to_a_third() {
    let Twins { fixture, a, b } = twins();
    let request = deletion(ArtifactDeletionKind::Purge, "purge-a", &a.evidence_id);
    let result = fixture.store.delete_artifact(request).unwrap();
    assert_eq!(
        result.affected_object_ids,
        [evidence_object(&a), evidence_object(&b)]
    );
    let unavailable = Err(ArtifactErrorKind::ReferenceUnavailable);
    assert_eq!(read(&fixture, &b), unavailable);
    assert!(
        !fixture.object_present(&b.digest),
        "the twin's bytes are unlinked"
    );
    let blocked = Err(ArtifactErrorKind::ReAdmissionBlocked);
    assert_eq!(third_holder(&fixture, "holder-c").map(drop), blocked);
    let fixture = fixture.reopen();
    assert_eq!(read(&fixture, &b), unavailable, "behind a reopen");
    assert!(!fixture.object_present(&b.digest));
    assert_eq!(
        third_holder(&fixture, "holder-d").map(drop),
        blocked,
        "the tombstone outlives a reopen"
    );
}

/// Holder A's capture of the words runs out, as a session's message does at its 30 days, beside holder B's canonical
/// row of the same words. The sweep retires A's row alone, B reads its words, and the collector, asked for the digest
/// with every clock waived, leaves the object under B's live row.
#[test]
fn an_expiry_of_one_holders_capture_takes_nothing_from_its_twin() {
    let mut fixture = Fixture::open();
    let deadline = wall_ms() + 60_000;
    let capture = fixture
        .store
        .ingest_exact_artifact(ArtifactIngestRequest {
            intent: intent("artifact-messages-holder-a-1"),
            payload: WORDS.as_bytes().to_vec(),
            evidence_id: "evidence-messages-holder-a-1".to_string(),
            object_id: "evidence-object-messages-holder-a-1".to_string(),
            object_kind: "evidence".to_string(),
            domain_id: DOMAIN.to_string(),
            source_kind: "tool_output".to_string(),
            source_id: "native/messages-holder-a-1".to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: kernel::HARNESS_CAPTURE_RETENTION_CLASS.to_string(),
            retain_until: Some(deadline),
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: None,
        })
        .unwrap();
    fixture.publish_over(
        "messages",
        "holder-a",
        1,
        WORDS,
        (capture.evidence_id, capture.digest),
    );
    fixture.publish("promoted_memory", "holder-b", 1, WORDS);
    let a = fixture.live_entry("messages", "holder-a").clone();
    let b = fixture.live_entry("promoted_memory", "holder-b").clone();
    assert_eq!(a.digest, b.digest, "two holders, one digest");
    pass_consumer(&fixture);
    let swept = fixture.store.expire_harness_captures(deadline + 1).unwrap();
    assert_eq!((swept.retired, swept.retained), (1, 0));
    pass_consumer(&fixture);
    assert_eq!(
        read(&fixture, &a),
        Err(ArtifactErrorKind::ReferenceUnavailable)
    );
    assert_eq!(read(&fixture, &b).as_deref(), Ok(WORDS));
    assert!(
        !ask_collector(&fixture, &b.digest),
        "the object stands under the live twin"
    );
    let fixture = fixture.reopen();
    assert_eq!(read(&fixture, &b).as_deref(), Ok(WORDS), "behind a reopen");
    assert!(fixture.object_present(&b.digest));
}

/// A pin on one holder's row of the digest, taken while that holder alone held the words, keeps the file when both
/// holders have ended. So the later holder's end waits for a hold in which it has no part: its row's address cannot be
/// overwritten while the file stands and no live evidence names it. The wait ends with the hold.
#[test]
fn a_pin_on_one_holders_ended_row_keeps_the_other_holders_end_waiting() {
    let mut fixture = Fixture::open();
    fixture.publish("promoted_memory", "holder-a", 1, WORDS);
    let binding = fixture.binding();
    let hold = fixture.store.capture_source_hold(&binding, wide()).unwrap();
    fixture.publish("promoted_memory", "holder-b", 1, WORDS);
    let a = fixture.live_entry("promoted_memory", "holder-a").clone();
    let b = fixture.live_entry("promoted_memory", "holder-b").clone();
    assert_eq!(a.digest, b.digest, "two holders, one digest");
    assert_eq!(
        fixture.pin_refs(&hold.hold_id),
        std::slice::from_ref(&a.evidence_id),
        "the hold pins a's row alone"
    );
    pass_consumer(&fixture);
    end_holder(&mut fixture, &a);
    end_holder(&mut fixture, &b);
    assert!(
        !ask_collector(&fixture, &b.digest),
        "the file stands under the pin on a's ended row"
    );
    assert!(fixture.object_present(&b.digest));
    assert_eq!(
        forget(&fixture, &b),
        Err(KernelError::Conflict),
        "b's end is not complete while the file stands"
    );
    (fixture.store)
        .release_source_hold(&binding, &hold.hold_id, wall_ms())
        .unwrap();
    assert!(
        ask_collector(&fixture, &b.digest),
        "the file goes once the hold is released"
    );
    assert_eq!(
        (forget(&fixture, &b), forget(&fixture, &a)),
        (Ok(true), Ok(true))
    );
}

/// The same wait with a memory review's hold as the pin: a run of holder A's project holds A's row for its work, and
/// both holders end meanwhile. The review keeps its bytes, as it must, and holder B's end waits for a run of another
/// project: the collector leaves the file, and B's address cannot be overwritten until the run lets go.
#[test]
fn a_reviews_hold_in_one_project_keeps_the_other_holders_end_waiting() {
    let mut fixture = Fixture::open();
    fixture.publish("promoted_memory", "holder-a", 1, WORDS);
    fixture.publish("promoted_memory", "holder-b", 1, WORDS);
    let a = fixture.live_entry("promoted_memory", "holder-a").clone();
    let b = fixture.live_entry("promoted_memory", "holder-b").clone();
    let incarnation: String = fixture
        .inspect()
        .query_row(
            "SELECT database_incarnation_id FROM kernel_format_marker",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let binding = kernel::MemoryReviewerHoldBinding {
        project_digest: "0a".repeat(32),
        kernel_incarnation: incarnation,
        memstore_incarnation: "m".repeat(32),
        subject: "job-of-holder-a".to_string(),
        generation: 1,
    };
    let an_hour = wall_ms() + 60 * 60 * 1_000;
    let held = std::slice::from_ref(&a.evidence_id);
    let hold = fixture
        .store
        .acquire_execution_hold(&binding, held, an_hour)
        .unwrap();
    pass_consumer(&fixture);
    end_holder(&mut fixture, &a);
    end_holder(&mut fixture, &b);
    assert!(
        !ask_collector(&fixture, &b.digest),
        "the file stands for the review's run"
    );
    assert_eq!(
        forget(&fixture, &b),
        Err(KernelError::Conflict),
        "b's end waits for a run of a's project"
    );
    fixture
        .store
        .release_execution_hold(&hold.hold_id, &binding)
        .unwrap();
    assert!(
        ask_collector(&fixture, &b.digest),
        "the file goes once the run lets go"
    );
    assert_eq!(
        (forget(&fixture, &b), forget(&fixture, &a)),
        (Ok(true), Ok(true))
    );
}

/// What a memory review may read: a run of holder A's project holds A's live row, and holder B ends meanwhile. The
/// run's guard passes as before, with the row's digest and length. The store's delete, named by holder B's evidence,
/// takes the run's evidence with B's own.
#[test]
fn a_reviews_hold_reads_its_row_through_the_other_holders_end_and_loses_it_to_the_stores_delete() {
    let mut fixture = Fixture::open();
    fixture.publish("promoted_memory", "holder-a", 1, WORDS);
    fixture.publish("promoted_memory", "holder-b", 1, WORDS);
    let a = fixture.live_entry("promoted_memory", "holder-a").clone();
    let b = fixture.live_entry("promoted_memory", "holder-b").clone();
    let incarnation: String = fixture
        .inspect()
        .query_row(
            "SELECT database_incarnation_id FROM kernel_format_marker",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let binding = kernel::MemoryReviewerHoldBinding {
        project_digest: "0a".repeat(32),
        kernel_incarnation: incarnation,
        memstore_incarnation: "m".repeat(32),
        subject: "job-of-holder-a".to_string(),
        generation: 1,
    };
    let an_hour = wall_ms() + 60 * 60 * 1_000;
    let held = std::slice::from_ref(&a.evidence_id);
    let hold = fixture
        .store
        .acquire_execution_hold(&binding, held, an_hour)
        .unwrap();
    let guard = |fixture: &Fixture| {
        let kind = kernel::MemoryReviewerHoldKind::Execution;
        let facts =
            fixture
                .store
                .validate_held_evidence(&hold.hold_id, kind, &binding, held, wall_ms());
        facts
            .map(|facts| facts.len())
            .map_err(|error| format!("{error:?}"))
    };
    assert_eq!(
        (guard(&fixture), read(&fixture, &a).as_deref()),
        (Ok(1), Ok(WORDS))
    );
    pass_consumer(&fixture);
    end_holder(&mut fixture, &b);
    assert_eq!(
        (guard(&fixture), read(&fixture, &a).as_deref()),
        (Ok(1), Ok(WORDS)),
        "behind b's own end"
    );
    assert!(
        !ask_collector(&fixture, &a.digest),
        "the file stands under a's live row"
    );
    let third = third_holder(&fixture, "holder-c").unwrap();
    let request = deletion(ArtifactDeletionKind::Delete, "delete-c", &third.evidence_id);
    let result = fixture.store.delete_artifact(request).unwrap();
    assert!(
        result.affected_object_ids.contains(&evidence_object(&a)),
        "the run's row is ended with holder c's"
    );
    assert_eq!(
        guard(&fixture),
        Err("Refused(UnavailableEvidence)".to_string())
    );
    assert_eq!(
        read(&fixture, &a),
        Err(ArtifactErrorKind::ReferenceUnavailable)
    );
}
