#![cfg(feature = "test-support")]
//! Deterministic CAS protocol fault battery.
//!
//! This suite proves process-crash and injected-error behavior on the developer
//! filesystem. It does not prove power-loss ordering, torn-write handling, or
//! cold-device persistence.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use kernel::commit_refusal::StorageRefusal;
use kernel::{
    ArtifactDeletionFault, ArtifactDeletionHook, ArtifactDeletionIdentity, ArtifactDeletionKind,
    ArtifactDeletionRequest, ArtifactErrorKind, ArtifactGcFault, ArtifactIngestFault,
    ArtifactIngestHook, ArtifactIngestRequest, ArtifactStorageStep, CommitIntent, DomainSpec,
    KernelError, KernelStore, ProviderEgress, RepositoryProvenance, Sensitivity,
};
use rusqlite::{Connection, params};
use rustix::io::Errno;
use sha2::{Digest, Sha256};

#[path = "support/canonical_state.rs"]
mod canonical_state;

use canonical_state::{scan_objects, scan_unexpected_objects};

#[path = "support/file_size_limit_child.rs"]
mod file_size_limit_child;

use file_size_limit_child::in_a_child_that_ignores_sigxfsz;

const DAY_MS: i64 = 24 * 60 * 60 * 1_000;
const CHILD_MODE: &str = "EIDNARA_CAS_FAULT_CHILD_MODE";
const CHILD_ROOT: &str = "EIDNARA_CAS_FAULT_CHILD_ROOT";
const CHILD_BARRIER: &str = "EIDNARA_CAS_CRASH_BARRIER";
const RESERVATION_CRASH_POINT: &str = "ingest.035.reservation.commit.after";
const INGEST_CRASH_POINT: &str = "ingest.070.object.rename.after";
const PURGE_CRASH_POINT: &str = "purge.020.reference.commit.after";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Driver {
    ReturnValue,
    ProcessKill,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProtocolPoint {
    id: &'static str,
    operation: &'static str,
    persistent_edge: &'static str,
    driver: Driver,
}

const PROTOCOL: &[ProtocolPoint] = &[
    ProtocolPoint {
        id: "ingest.010.tmp.write.before",
        operation: "ingest",
        persistent_edge: "write redacted bytes to owner-only temp",
        driver: Driver::ReturnValue,
    },
    ProtocolPoint {
        id: "ingest.020.tmp.fsync.before",
        operation: "ingest",
        persistent_edge: "fsync complete temp bytes",
        driver: Driver::ReturnValue,
    },
    ProtocolPoint {
        id: "ingest.030.reservation.commit.before",
        operation: "ingest",
        persistent_edge: "commit live hash reservation",
        driver: Driver::ReturnValue,
    },
    ProtocolPoint {
        id: "ingest.035.reservation.commit.after",
        operation: "ingest",
        persistent_edge: "live reservation committed before the object is published",
        driver: Driver::ProcessKill,
    },
    ProtocolPoint {
        id: "ingest.040.object.rename.before",
        operation: "ingest",
        persistent_edge: "rename temp to final hash path",
        driver: Driver::ReturnValue,
    },
    ProtocolPoint {
        id: "ingest.050.object.directories-fsync.after",
        operation: "ingest",
        persistent_edge: "sync destination shard and temp directory",
        driver: Driver::ReturnValue,
    },
    ProtocolPoint {
        id: "ingest.060.reference.commit.before",
        operation: "ingest",
        persistent_edge: "consume reservation and publish canonical reference",
        driver: Driver::ReturnValue,
    },
    ProtocolPoint {
        id: "ingest.070.object.rename.after",
        operation: "ingest",
        persistent_edge: "published object exists before reference commit",
        driver: Driver::ProcessKill,
    },
    ProtocolPoint {
        id: "delete.010.reference.commit.before",
        operation: "delete",
        persistent_edge: "invalidate references and publish propagation barrier",
        driver: Driver::ReturnValue,
    },
    ProtocolPoint {
        id: "purge.010.intent.append-fsync.before",
        operation: "purge",
        persistent_edge: "append and fsync purge intent",
        driver: Driver::ReturnValue,
    },
    ProtocolPoint {
        id: "purge.020.reference.commit.after",
        operation: "purge",
        persistent_edge: "tombstone and pending unlink committed",
        driver: Driver::ProcessKill,
    },
    ProtocolPoint {
        id: "purge.030.object.unlink.before",
        operation: "purge",
        persistent_edge: "unlink object and sync shard",
        driver: Driver::ReturnValue,
    },
    ProtocolPoint {
        id: "gc.010.reclaim-reservation.commit.after",
        operation: "gc",
        persistent_edge: "commit reclaiming reservation",
        driver: Driver::ReturnValue,
    },
    ProtocolPoint {
        id: "gc.020.object.unlink.before",
        operation: "gc",
        persistent_edge: "unlink unreferenced object and sync shard",
        driver: Driver::ReturnValue,
    },
    ProtocolPoint {
        id: "gc.030.reclaim-clear.commit.before",
        operation: "gc",
        persistent_edge: "clear reclaiming reservation after unlink",
        driver: Driver::ReturnValue,
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct SemanticState {
    canonical_refs: Vec<(String, String, String, i64, Option<i64>)>,
    reservations: Vec<(String, String)>,
    tombstones: Vec<String>,
    pending_unlinks: Vec<String>,
    barriers: Vec<(String, String, i64, bool)>,
    barrier_consumers: Vec<(String, String, i64, Option<i64>, bool)>,
    objects: Vec<(String, u64)>,
    /// Anything under `artifacts/objects` that no valid shard holds.
    ///
    /// `scan_objects` skips a non-canonical shard, so a fault that misplaces a file would
    /// otherwise leave `objects` and `usage_bytes` unchanged.
    unexpected_objects: Vec<(u64, String, String, u64)>,
    usage_bytes: u64,
}

impl SemanticState {
    fn read(root: &Path) -> Self {
        let connection = Connection::open(root.join("kernel.sqlite")).unwrap();
        let canonical_refs = rows(
            &connection,
            "SELECT evidence_id,artifact_digest,artifact_reference,created_commit_seq,invalidated_commit_seq FROM evidence_meta ORDER BY evidence_id",
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        );
        let reservations = rows(
            &connection,
            "SELECT artifact_digest,state FROM artifact_ingestion_reservations ORDER BY artifact_digest,reservation_id",
            |row| Ok((row.get(0)?, row.get(1)?)),
        );
        let tombstones = rows(
            &connection,
            "SELECT artifact_digest FROM artifact_purge_tombstones ORDER BY artifact_digest",
            |row| row.get(0),
        );
        let pending_unlinks = rows(
            &connection,
            "SELECT artifact_digest FROM artifact_pending_unlinks ORDER BY artifact_digest",
            |row| row.get(0),
        );
        let barriers = rows(
            &connection,
            "SELECT barrier_id,artifact_digest,delete_commit_seq,completed_at IS NOT NULL FROM deletion_backfill_barriers ORDER BY barrier_id",
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        );
        let barrier_consumers = rows(
            &connection,
            "SELECT bc.barrier_id,bc.consumer_id,bc.required_checkpoint_commit_seq,c.checkpoint_commit_seq,EXISTS(SELECT 1 FROM consumer_abandonments a WHERE a.barrier_id=bc.barrier_id AND a.consumer_id=bc.consumer_id) FROM deletion_backfill_barrier_consumers bc LEFT JOIN outbox_consumers c USING(consumer_id) ORDER BY bc.barrier_id,bc.consumer_id",
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        );
        let objects = scan_objects(root);
        let unexpected_objects = scan_unexpected_objects(root);
        let usage_bytes = objects.iter().map(|(_, bytes)| bytes).sum();
        Self {
            canonical_refs,
            reservations,
            tombstones,
            pending_unlinks,
            barriers,
            barrier_consumers,
            objects,
            unexpected_objects,
            usage_bytes,
        }
    }

    /// A minted barrier id is unique per run, so two runs of the same operation
    /// never agree on it. Cross-run convergence rests on every other field.
    fn without_minted_barrier_ids(mut self) -> Self {
        const MINTED: &str = "<minted>";
        for barrier in &mut self.barriers {
            barrier.0 = MINTED.to_string();
        }
        for consumer in &mut self.barrier_consumers {
            consumer.0 = MINTED.to_string();
        }
        self.barriers.sort();
        self.barrier_consumers.sort();
        self
    }
}

fn rows<T>(
    connection: &Connection,
    sql: &str,
    map: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> Vec<T> {
    connection
        .prepare(sql)
        .unwrap()
        .query_map([], map)
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
}

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "cas-fault-battery".into(),
        operation_key: key.into(),
        request_digest: format!("{:x}", Sha256::digest(key.as_bytes())),
        actor: "test".into(),
        cause: "fault-proof".into(),
    }
}

fn seed_domain(store: &KernelStore) {
    store
        .commit(intent("domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain".into(),
                object_id: "domain-object".into(),
                name: "fixture".into(),
                source_kind: "fixture".into(),
                source_id: "domain".into(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok("domain".into())
        })
        .unwrap();
}

fn ingest_request(key: &str, payload: &[u8]) -> ArtifactIngestRequest {
    ArtifactIngestRequest {
        intent: intent(key),
        payload: payload.to_vec(),
        evidence_id: format!("evidence-{key}"),
        object_id: format!("object-{key}"),
        object_kind: "evidence".into(),
        domain_id: "domain".into(),
        source_kind: "repository".into(),
        source_id: format!("src/{key}"),
        source_revision: 1,
        media_type: "text/plain".into(),
        retention_class: "canonical".into(),
        retain_until: None,
        asserted_sensitivity: Sensitivity::Normal,
        provider_egress: ProviderEgress::RemoteAllowed,
        provenance: Some(RepositoryProvenance {
            repository_id: "repo".into(),
            revision: "abc123".into(),
        }),
    }
}

fn purge_request(key: &str, digest: &str) -> ArtifactDeletionRequest {
    ArtifactDeletionRequest {
        intent: intent(key),
        identity: ArtifactDeletionIdentity::Digest(digest.into()),
        kind: ArtifactDeletionKind::Purge,
        operator_id: Some("operator".into()),
        target_locator: Some("incident://fault-proof".into()),
        reason: Some("proof".into()),
        deleted_at: 42,
    }
}

fn object_path(root: &Path, digest: &str) -> PathBuf {
    root.join("artifacts/objects")
        .join(&digest[..2])
        .join(&digest[2..])
}

fn scan_temp_names(root: &Path) -> Vec<String> {
    let mut names = fs::read_dir(root.join("artifacts/tmp"))
        .unwrap()
        .filter_map(|entry| {
            let entry = entry.unwrap();
            entry
                .file_type()
                .unwrap()
                .is_file()
                .then(|| entry.file_name().to_string_lossy().into_owned())
        })
        .collect::<Vec<_>>();
    names.sort();
    names
}

/// `KernelStore::open` sweeps `artifacts/tmp`, so a leaked temp is only
/// observable before the next open.
fn assert_no_leaked_temps(root: &Path, context: &str) {
    assert_eq!(
        scan_temp_names(root),
        Vec::<String>::new(),
        "{context} leaked a temp file"
    );
}

fn assert_semantic_oracle(root: &Path) -> SemanticState {
    let store = KernelStore::open(root).unwrap();
    let reconciled_usage = store.artifact_budget_facts().unwrap().usage_bytes;
    drop(store);
    let state = SemanticState::read(root);
    // The shared scanner routes a non-shard entry here instead of failing on a hash mismatch,
    // so the anomaly is only caught if the oracle looks.
    assert!(
        state.unexpected_objects.is_empty(),
        "stray entries under artifacts/objects: {:?}",
        state.unexpected_objects
    );
    for (_, digest, reference, _, invalidated) in &state.canonical_refs {
        if invalidated.is_none() {
            assert_eq!(
                reference,
                &format!("objects/{}/{}", &digest[..2], &digest[2..])
            );
            assert!(
                object_path(root, digest).is_file(),
                "live canonical reference lacks object {digest}"
            );
        }
    }
    for digest in &state.tombstones {
        assert!(
            !object_path(root, digest).exists(),
            "acknowledged purge resurrected {digest}"
        );
    }
    assert_eq!(reconciled_usage, state.usage_bytes);
    state
}

fn recover_twice(root: &Path) -> SemanticState {
    let first = assert_semantic_oracle(root);
    let second = assert_semantic_oracle(root);
    assert_eq!(first, second, "second recovery changed semantic state");
    first
}

fn assert_drives(driven: &[&str], driver: Driver, operations: &[&str]) {
    let declared = PROTOCOL
        .iter()
        .filter(|point| point.driver == driver && operations.contains(&point.operation))
        .collect::<Vec<_>>();
    let expected = declared
        .iter()
        .map(|point| point.id)
        .collect::<std::collections::BTreeSet<_>>();
    let driven = driven
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        driven,
        expected,
        "{operations:?}/{driver:?} coverage drifted from the declared protocol: {}",
        declared
            .iter()
            .map(|point| format!("{} = {}", point.id, point.persistent_edge))
            .collect::<Vec<_>>()
            .join("; ")
    );
}

#[test]
fn protocol_descriptor_ids_are_unique() {
    let ids = PROTOCOL
        .iter()
        .map(|point| point.id)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(), PROTOCOL.len());
}

#[test]
fn return_value_fault_table_latches_eio_and_never_publishes_a_reference() {
    let mut driven = Vec::new();
    for (point, fault) in [
        ("ingest.010.tmp.write.before", ArtifactIngestFault::Write),
        ("ingest.020.tmp.fsync.before", ArtifactIngestFault::FileSync),
        (
            "ingest.030.reservation.commit.before",
            ArtifactIngestFault::ReservationCommit,
        ),
        (
            "ingest.040.object.rename.before",
            ArtifactIngestFault::Rename,
        ),
        (
            "ingest.050.object.directories-fsync.after",
            ArtifactIngestFault::AfterDirectorySync,
        ),
        (
            "ingest.060.reference.commit.before",
            ArtifactIngestFault::AfterEvents,
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let error = store
            .ingest_artifact_with_fault_for_test(ingest_request(point, point.as_bytes()), fault)
            .unwrap_err();
        assert!(
            matches!(
                error.kind(),
                ArtifactErrorKind::IngestionFailClosed | ArtifactErrorKind::ReferenceCommit
            ),
            "{point}: {error}"
        );
        let state = SemanticState::read(root.path());
        assert!(state.canonical_refs.is_empty(), "{point}");
        assert!(
            state.objects.is_empty(),
            "{point} left an unreferenced object: {:?}",
            state.objects
        );
        assert!(
            state.reservations.is_empty(),
            "{point} left a reservation: {:?}",
            state.reservations
        );
        assert_no_leaked_temps(root.path(), point);
        // The two transaction faults leave the store usable; the rest fail closed.
        if fault == ArtifactIngestFault::ReservationCommit
            || fault == ArtifactIngestFault::AfterEvents
        {
            store
                .ingest_artifact(ingest_request(&format!("usable-{point}"), b"usable"))
                .unwrap_or_else(|error| panic!("{point} left the store unusable: {error}"));
        } else {
            assert_eq!(
                store
                    .ingest_artifact(ingest_request("latched", b"latched"))
                    .unwrap_err()
                    .kind(),
                ArtifactErrorKind::IngestionFailClosed,
                "{point}"
            );
        }
        driven.push(point);
    }
    assert_drives(&driven, Driver::ReturnValue, &["ingest"]);
}

#[test]
fn purge_and_gc_fault_table_preserves_pending_work_and_converges() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(ingest_request("unlink", b"unlink"))
        .unwrap();
    let error = store
        .delete_artifact_with_fault_for_test(
            purge_request("purge-unlink", &handle.digest),
            ArtifactDeletionFault::Unlink,
        )
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::PurgeUnlinkPending);
    drop(store);
    let recovered = recover_twice(root.path());
    assert!(recovered.tombstones.contains(&handle.digest));

    let mut driven = Vec::new();
    for (point, fault) in [
        (
            "gc.010.reclaim-reservation.commit.after",
            ArtifactGcFault::AfterReclaiming,
        ),
        ("gc.020.object.unlink.before", ArtifactGcFault::Unlink),
        (
            "gc.030.reclaim-clear.commit.before",
            ArtifactGcFault::AfterUnlink,
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let handle = store.ingest_artifact(ingest_request("gc", b"gc")).unwrap();
        store
            .delete_artifact(ArtifactDeletionRequest {
                kind: ArtifactDeletionKind::Delete,
                operator_id: None,
                target_locator: None,
                reason: None,
                ..purge_request("delete", &handle.digest)
            })
            .unwrap();
        let deleted_at: i64 = Connection::open(root.path().join("kernel.sqlite"))
            .unwrap()
            .query_row("SELECT MAX(recorded_at) FROM commit_log", [], |row| {
                row.get(0)
            })
            .unwrap();
        let outcome =
            store.run_staging_maintenance_with_fault_for_test(deleted_at + 15 * DAY_MS, fault);
        match fault {
            ArtifactGcFault::AfterReclaiming
            | ArtifactGcFault::FenceRaisedBeforeUnlink
            | ArtifactGcFault::AfterUnlink => {
                assert!(outcome.is_err(), "{fault:?} did not abort the pass");
            }
            ArtifactGcFault::Unlink => {
                let result =
                    outcome.unwrap_or_else(|error| panic!("{fault:?} aborted the pass: {error:?}"));
                assert!(
                    result.artifact_gc.failed_candidates >= 1,
                    "{fault:?} was not counted as a failed candidate"
                );
            }
        }
        drop(store);
        let recovered = recover_twice(root.path());
        assert!(
            !recovered
                .objects
                .iter()
                .any(|(digest, _)| digest == &handle.digest),
            "{fault:?}"
        );
        assert!(
            !recovered
                .reservations
                .iter()
                .any(|(digest, _)| digest == &handle.digest),
            "{fault:?}"
        );
        driven.push(point);
    }
    assert_drives(&driven, Driver::ReturnValue, &["gc"]);
}

/// The capture pre-screen refuses a unit terminally only on this answer, so it must be true for
/// both monotone tables and false for a digest whose reservation is only reclaiming, and the
/// preview it runs in must leave the store as it found it. A pending unlink references its
/// tombstone, so the pending-unlink digest carries both rows.
#[test]
fn readmission_preview_names_tombstoned_and_pending_unlink_digests_and_writes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let purged = store
        .ingest_artifact(ingest_request("purged", b"purged"))
        .unwrap();
    store
        .delete_artifact(purge_request("purge-purged", &purged.digest))
        .unwrap();
    let pending = store
        .ingest_artifact(ingest_request("pending", b"pending"))
        .unwrap();
    let live = store
        .ingest_artifact(ingest_request("live", b"live"))
        .unwrap();
    let reclaiming = store
        .ingest_artifact(ingest_request("reclaiming", b"reclaiming"))
        .unwrap();
    store
        .delete_artifact(ArtifactDeletionRequest {
            kind: ArtifactDeletionKind::Delete,
            operator_id: None,
            target_locator: None,
            reason: None,
            ..purge_request("delete-reclaiming", &reclaiming.digest)
        })
        .unwrap();
    let deleted_at: i64 = Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .query_row("SELECT MAX(recorded_at) FROM commit_log", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert!(
        store
            .run_staging_maintenance_with_fault_for_test(
                deleted_at + 15 * DAY_MS,
                ArtifactGcFault::AfterReclaiming,
            )
            .is_err()
    );
    let error = store
        .delete_artifact_with_fault_for_test(
            purge_request("purge-pending", &pending.digest),
            ArtifactDeletionFault::AfterCommit,
        )
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::PurgeUnlinkPending);
    let before = SemanticState::read(root.path());
    assert!(before.tombstones.contains(&purged.digest));
    assert!(!before.pending_unlinks.contains(&purged.digest));
    assert!(before.pending_unlinks.contains(&pending.digest));
    assert!(
        before
            .reservations
            .contains(&(reclaiming.digest.clone(), "Reclaiming".to_owned()))
    );
    let tip = store.tip().unwrap();
    let unknown = format!("{:x}", Sha256::digest(b"never ingested"));
    let (_, answers) = store
        .preview(
            std::time::Instant::now() + Duration::from_secs(5),
            |preview| {
                [
                    &purged.digest,
                    &pending.digest,
                    &live.digest,
                    &reclaiming.digest,
                    &unknown,
                ]
                .into_iter()
                .map(|digest| preview.artifact_readmission_blocked(digest))
                .collect::<Result<Vec<bool>, _>>()
            },
        )
        .unwrap();
    assert_eq!(answers, [true, true, false, false, false]);
    assert_eq!(store.tip().unwrap(), tip);
    assert_eq!(SemanticState::read(root.path()), before);
}

#[test]
fn deletion_return_faults_separate_intent_envelope_and_unlink_outcomes() {
    let mut driven = Vec::new();
    for (point, kind, fault, expected, committed) in [
        (
            "purge.010.intent.append-fsync.before",
            ArtifactDeletionKind::Purge,
            ArtifactDeletionFault::IntentAppend,
            ArtifactErrorKind::PurgeIntent,
            false,
        ),
        (
            "delete.010.reference.commit.before",
            ArtifactDeletionKind::Delete,
            ArtifactDeletionFault::BeforeCommit,
            ArtifactErrorKind::ReferenceCommit,
            false,
        ),
        (
            "purge.030.object.unlink.before",
            ArtifactDeletionKind::Purge,
            ArtifactDeletionFault::Unlink,
            ArtifactErrorKind::PurgeUnlinkPending,
            true,
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let handle = store
            .ingest_artifact(ingest_request("deletion-fault", b"deletion fault"))
            .unwrap();
        let request = match kind {
            ArtifactDeletionKind::Purge => purge_request("purge-fault", &handle.digest),
            ArtifactDeletionKind::Delete => ArtifactDeletionRequest {
                kind: ArtifactDeletionKind::Delete,
                operator_id: None,
                target_locator: None,
                reason: None,
                ..purge_request("delete-fault", &handle.digest)
            },
        };
        let error = store
            .delete_artifact_with_fault_for_test(request, fault)
            .unwrap_err();
        assert_eq!(error.kind(), expected, "{fault:?}");
        let state = SemanticState::read(root.path());
        assert_eq!(
            state.tombstones.contains(&handle.digest),
            committed,
            "{fault:?}"
        );
        assert_eq!(
            state.pending_unlinks.contains(&handle.digest),
            committed,
            "{fault:?}"
        );
        // A rolled-back deletion must leave the reference live, not half-invalidated.
        if !committed {
            assert!(
                state
                    .canonical_refs
                    .iter()
                    .any(|(_, digest, _, _, invalidated)| digest == &handle.digest
                        && invalidated.is_none()),
                "{fault:?} invalidated a reference without committing"
            );
            assert!(state.barriers.is_empty(), "{fault:?} published a barrier");
        }
        driven.push(point);
    }
    assert_drives(&driven, Driver::ReturnValue, &["delete", "purge"]);
}

#[test]
fn fixed_seed_selected_failpoints_replay_the_full_lifecycle() {
    let faults = [
        ArtifactIngestFault::Write,
        ArtifactIngestFault::FileSync,
        ArtifactIngestFault::ReservationCommit,
        ArtifactIngestFault::Rename,
        ArtifactIngestFault::AfterDirectorySync,
        ArtifactIngestFault::AfterEvents,
    ];
    for (run, fault) in faults.into_iter().enumerate() {
        let run = i64::try_from(run).unwrap();
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        assert!(
            store
                .ingest_artifact_with_fault_for_test(
                    ingest_request(&format!("fault-{run}"), b"lifecycle"),
                    fault
                )
                .is_err()
        );
        drop(store);

        let store = KernelStore::open(root.path()).unwrap();
        let first = store
            .ingest_artifact(ingest_request(&format!("first-{run}"), b"lifecycle"))
            .unwrap();
        let deletion = store
            .delete_artifact(ArtifactDeletionRequest {
                kind: ArtifactDeletionKind::Delete,
                operator_id: None,
                target_locator: None,
                reason: None,
                ..purge_request(&format!("delete-{run}"), &first.digest)
            })
            .unwrap();
        let recorded_at: i64 = Connection::open(root.path().join("kernel.sqlite"))
            .unwrap()
            .query_row(
                "SELECT recorded_at FROM commit_log WHERE commit_seq=?1",
                [deletion.commit_seq],
                |row| row.get(0),
            )
            .unwrap();
        store
            .run_staging_maintenance(recorded_at + 15 * DAY_MS)
            .unwrap();
        assert!(
            !object_path(root.path(), &first.digest).exists(),
            "run {run}, {fault:?}"
        );

        let second = store
            .ingest_artifact(ingest_request(&format!("second-{run}"), b"lifecycle"))
            .unwrap();
        let purge = store
            .delete_artifact(purge_request(&format!("purge-{run}"), &second.digest))
            .unwrap();
        store
            .commit(intent(&format!("clear-{run}")), |envelope| {
                envelope.abandon_deletion_barrier(
                    &purge.barrier_id,
                    "operator",
                    "no consumers",
                    100 + run,
                )?;
                Ok("cleared".into())
            })
            .unwrap();
        assert!(store.deletion_barrier(&purge.barrier_id).unwrap().cleared);
        assert!(!object_path(root.path(), &second.digest).exists());
        drop(store);
        recover_twice(root.path());
    }
}

#[test]
fn commit_failure_cleanup_preserves_a_surviving_dedup_reservation() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = b"shared reservation";
    let digest = format!("{:x}", Sha256::digest(payload));
    let db = root.path().join("kernel.sqlite");
    let error = store.ingest_artifact_with_protocol_hook_for_test(
        ingest_request("failing", payload),
        Some(ArtifactIngestFault::AfterEvents),
        |hook| if hook == ArtifactIngestHook::AfterPublish {
            Connection::open(&db).unwrap().execute(
                "INSERT INTO artifact_ingestion_reservations(reservation_id,artifact_digest,artifact_reference,state,writer_epoch,created_at,heartbeat_at,lease_expires_at) VALUES ('survivor',?1,?2,'Live',?3,0,0,?4)",
                params![digest, format!("objects/{}/{}", &digest[..2], &digest[2..]), i64::try_from(store.lease_epoch()).unwrap(), i64::MAX],
            ).unwrap();
        },
    ).unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::ReferenceCommit);
    assert!(object_path(root.path(), &digest).is_file());
    assert_eq!(
        SemanticState::read(root.path()).reservations,
        vec![(digest, "Live".into())]
    );
}

#[test]
fn startup_leaves_reservations_whose_digest_still_has_reference_history() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(ingest_request("startup-history", b"startup history"))
        .unwrap();
    store
        .delete_artifact(ArtifactDeletionRequest {
            kind: ArtifactDeletionKind::Delete,
            operator_id: None,
            target_locator: None,
            reason: None,
            ..purge_request("startup-history-delete", &handle.digest)
        })
        .unwrap();
    insert_stale_live_reservation(root.path(), &handle.digest, store.lease_epoch());
    drop(store);

    let reopened = KernelStore::open(root.path()).unwrap();
    assert!(object_path(root.path(), &handle.digest).is_file());
    assert_eq!(
        SemanticState::read(root.path()).reservations,
        vec![(handle.digest, "Live".into())],
        "invalidated reference history must not be classified at startup"
    );
    drop(reopened);
}

#[test]
fn expired_reference_history_reclaims_past_a_prior_epoch_reservation_lease() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(ingest_request("stale-lease", b"stale lease"))
        .unwrap();
    let deletion = store
        .delete_artifact(ArtifactDeletionRequest {
            kind: ArtifactDeletionKind::Delete,
            operator_id: None,
            target_locator: None,
            reason: None,
            ..purge_request("stale-lease-delete", &handle.digest)
        })
        .unwrap();
    let deleted_at: i64 = Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT recorded_at FROM commit_log WHERE commit_seq=?1",
            [deletion.commit_seq],
            |row| row.get(0),
        )
        .unwrap();
    insert_stale_live_reservation(root.path(), &handle.digest, store.lease_epoch());
    drop(store);

    let store = KernelStore::open(root.path()).unwrap();
    store
        .run_staging_maintenance(deleted_at + 15 * DAY_MS)
        .unwrap();
    let state = SemanticState::read(root.path());
    assert!(
        !object_path(root.path(), &handle.digest).is_file(),
        "unexpired lease from a dead writer blocked reclamation"
    );
    assert!(
        state.reservations.is_empty(),
        "reclaimed digest left a reservation: {:?}",
        state.reservations
    );
    drop(store);
    recover_twice(root.path());
}

#[test]
fn startup_retires_a_live_reservation_whose_bytes_are_already_gone() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(ingest_request("retire", b"retire"))
        .unwrap();
    let deletion = store
        .delete_artifact(ArtifactDeletionRequest {
            kind: ArtifactDeletionKind::Delete,
            operator_id: None,
            target_locator: None,
            reason: None,
            ..purge_request("retire-delete", &handle.digest)
        })
        .unwrap();
    let deleted_at: i64 = Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT recorded_at FROM commit_log WHERE commit_seq=?1",
            [deletion.commit_seq],
            |row| row.get(0),
        )
        .unwrap();
    store
        .run_staging_maintenance(deleted_at + 15 * DAY_MS)
        .unwrap();
    assert!(!object_path(root.path(), &handle.digest).exists());

    // A re-ingest that crashes after its reservation commits leaves this row with
    // invalidated history and no bytes on disk.
    insert_stale_live_reservation(root.path(), &handle.digest, store.lease_epoch());
    drop(store);

    let reopened = KernelStore::open(root.path()).unwrap();
    let state = SemanticState::read(root.path());
    assert!(
        state.reservations.is_empty(),
        "reservation with no bytes survived recovery: {:?}",
        state.reservations
    );
    drop(reopened);
    recover_twice(root.path());
}

fn insert_stale_live_reservation(root: &Path, digest: &str, lease_epoch: u64) {
    Connection::open(root.join("kernel.sqlite"))
        .unwrap()
        .execute(
            "INSERT INTO artifact_ingestion_reservations(
                 reservation_id,artifact_digest,artifact_reference,state,writer_epoch,
                 created_at,heartbeat_at,lease_expires_at
             ) VALUES ('prior-live',?1,?2,'Live',?3,1,1,?4)",
            params![
                digest,
                format!("objects/{}/{}", &digest[..2], &digest[2..]),
                i64::try_from(lease_epoch).unwrap(),
                i64::MAX
            ],
        )
        .unwrap();
}

#[test]
fn crash_windows_recover_idempotently_and_match_no_crash_execution() {
    let crashed = tempfile::tempdir().unwrap();
    run_crash_child(crashed.path(), "post-rename");
    let crashed_state = recover_twice(crashed.path());

    let expected = tempfile::tempdir().unwrap();
    let store = KernelStore::open(expected.path()).unwrap();
    seed_domain(&store);
    drop(store);
    assert_eq!(
        crashed_state.without_minted_barrier_ids(),
        recover_twice(expected.path()).without_minted_barrier_ids()
    );

    let crashed = tempfile::tempdir().unwrap();
    run_crash_child(crashed.path(), "post-purge-commit");
    let crashed_state = recover_twice(crashed.path());

    let expected = tempfile::tempdir().unwrap();
    let store = KernelStore::open(expected.path()).unwrap();
    seed_domain(&store);
    let expected_handle = store
        .ingest_artifact(ingest_request("purge-target", b"purge target"))
        .unwrap();
    store
        .delete_artifact(purge_request("purge-crash", &expected_handle.digest))
        .unwrap();
    drop(store);
    assert_eq!(
        crashed_state.without_minted_barrier_ids(),
        recover_twice(expected.path()).without_minted_barrier_ids()
    );

    let crashed = tempfile::tempdir().unwrap();
    run_crash_child(crashed.path(), "post-reservation");
    // The reservation is durable and no object was published, so recovery must
    // reclaim it rather than wait out the lease.
    let pre_recovery = SemanticState::read(crashed.path());
    assert_eq!(
        pre_recovery.reservations,
        vec![(reservation_digest(), "Live".into())],
        "crash left no live reservation to recover"
    );
    assert!(
        pre_recovery.objects.is_empty(),
        "crash published an object before the rename: {:?}",
        pre_recovery.objects
    );
    assert!(pre_recovery.canonical_refs.is_empty());
    let crashed_state = recover_twice(crashed.path());
    assert!(
        crashed_state.reservations.is_empty(),
        "recovery left the reservation behind: {:?}",
        crashed_state.reservations
    );
    assert!(crashed_state.objects.is_empty());

    assert_drives(
        &[
            RESERVATION_CRASH_POINT,
            INGEST_CRASH_POINT,
            PURGE_CRASH_POINT,
        ],
        Driver::ProcessKill,
        &["ingest", "purge"],
    );
}

fn reservation_digest() -> String {
    format!("{:x}", Sha256::digest(b"crash reservation"))
}

/// Re-executed by `run_crash_child` with `--exact`; a direct run returns early.
#[test]
fn crash_child_entrypoint_reexecuted_by_the_parent() {
    let Ok(mode) = std::env::var(CHILD_MODE) else {
        return;
    };
    let root = PathBuf::from(std::env::var_os(CHILD_ROOT).unwrap());
    let store = KernelStore::open(&root).unwrap();
    seed_domain(&store);
    match mode.as_str() {
        "post-rename" => {
            let _ = store.ingest_artifact_with_protocol_hook_for_test(
                ingest_request("crash-ingest", b"crash ingest"),
                None,
                |hook| {
                    if hook == ArtifactIngestHook::AfterPublish {
                        crash_barrier(INGEST_CRASH_POINT)
                    }
                },
            );
        }
        "post-reservation" => {
            let _ = store.ingest_artifact_with_protocol_hook_for_test(
                ingest_request("crash-reservation", b"crash reservation"),
                None,
                |hook| {
                    if hook == ArtifactIngestHook::AfterReservation {
                        crash_barrier(RESERVATION_CRASH_POINT)
                    }
                },
            );
        }
        "post-purge-commit" => {
            let handle = store
                .ingest_artifact(ingest_request("purge-target", b"purge target"))
                .unwrap();
            let _ = store.delete_artifact_with_hook_for_test(
                purge_request("purge-crash", &handle.digest),
                |hook| {
                    if hook == ArtifactDeletionHook::AfterCommit {
                        crash_barrier(PURGE_CRASH_POINT)
                    }
                },
            );
        }
        other => panic!("unknown child mode {other}"),
    }
    panic!("child crossed crash barrier");
}

fn crash_barrier(point: &str) -> ! {
    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "{CHILD_BARRIER} {point}").unwrap();
    stdout.flush().unwrap();
    drop(stdout);
    loop {
        std::thread::park();
    }
}

fn run_crash_child(root: &Path, mode: &str) {
    let mut child = ChildGuard(
        Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "crash_child_entrypoint_reexecuted_by_the_parent",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(CHILD_MODE, mode)
            .env(CHILD_ROOT, root)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let stdout = child.0.stdout.take().unwrap();
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let line = BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
            .find(|line| line.contains(CHILD_BARRIER));
        let _ = tx.send(line);
    });
    rx.recv_timeout(Duration::from_secs(60))
        .expect("child barrier timeout")
        .expect("child exited before barrier");
}

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

/// The public read of the latch: false before any fault, at the capacity warning and behind a full device, which
/// recovers by itself; true behind one failed file sync, with that first failure kept as its place and its errno;
/// false on the store opened again. A wrong reading that the capacity warning or a capacity refusal sets, or that a
/// later mapped failure clears or renames, fails here.
#[test]
fn the_latch_read_names_the_first_failed_sync_until_the_store_is_opened_again() {
    // A store at 80 percent of its artifact cap warns, and the warning is not the latch.
    let warned_root = tempfile::tempdir().unwrap();
    let warned = KernelStore::open_with_artifact_cap_for_test(warned_root.path(), 10).unwrap();
    seed_domain(&warned);
    warned
        .ingest_artifact(ingest_request("at-the-warning", b"12345678"))
        .unwrap();
    let facts = warned.facts(1).unwrap();
    assert!(
        facts.artifact_budget.warn,
        "the store is at the capacity warning"
    );
    assert!(!facts.artifact_ingestion_fail_closed);
    assert!(!warned.artifact_ingestion_fail_closed());
    drop(warned);

    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let latched = |store: &KernelStore| {
        let sampled = store.facts(1).unwrap().artifact_ingestion_fail_closed;
        assert_eq!(sampled, store.artifact_ingestion_fail_closed());
        sampled
    };
    assert!(!latched(&store));
    assert_eq!(store.artifact_latch_cause(), None);

    let handle = store
        .ingest_artifact(ingest_request("before-full", b"full device"))
        .unwrap();
    let full = store
        .delete_artifact_with_fault_for_test(
            purge_request("purge-full", &handle.digest),
            ArtifactDeletionFault::IntentStorageExhausted,
        )
        .unwrap_err();
    assert_eq!(full.kind(), ArtifactErrorKind::StorageExhausted);
    assert!(!latched(&store), "a full device latches nothing");
    assert_eq!(store.artifact_latch_cause(), None);

    let failed = store
        .ingest_artifact_with_fault_for_test(
            ingest_request("failed-sync", b"failed sync"),
            ArtifactIngestFault::FileSync,
        )
        .unwrap_err();
    assert_eq!(failed.kind(), ArtifactErrorKind::IngestionFailClosed);
    assert!(latched(&store));
    let cause = store.artifact_latch_cause().unwrap().to_owned();
    assert!(
        cause.starts_with("crates/kernel/src/cas/ingest.rs:") && cause.ends_with("(os error 5)"),
        "{cause}"
    );
    // A later failed call the store maps: a purge, which the latch does not gate, failing at its intent append.
    let purge = store
        .delete_artifact_with_fault_for_test(
            purge_request("purge-after-latch", &handle.digest),
            ArtifactDeletionFault::IntentAppend,
        )
        .unwrap_err();
    assert_eq!(
        purge.kind(),
        ArtifactErrorKind::PurgeIntent,
        "the purge reached the mapping"
    );
    assert_eq!(store.artifact_latch_cause(), Some(cause.as_str()));
    assert!(latched(&store));
    drop(store);

    let reopened = KernelStore::open(root.path()).unwrap();
    assert!(!latched(&reopened));
    assert_eq!(reopened.artifact_latch_cause(), None);
}

/// A latch that no mapped failure set names no cause, also once a later failure passes the store's mapping: here the
/// store latches behind the after-directory-sync test fault, which latches with no mapped failure, and a purge then
/// fails at its intent append.
/// A cause recorded whenever none is held, latched or not, fails here.
#[test]
fn a_latch_set_with_no_mapped_failure_names_none_behind_a_later_failure() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(ingest_request("kept", b"kept object"))
        .unwrap();
    store
        .ingest_artifact_with_fault_for_test(
            ingest_request("after-sync", b"after directory sync"),
            ArtifactIngestFault::AfterDirectorySync,
        )
        .unwrap_err();
    assert!(store.artifact_ingestion_fail_closed());
    assert_eq!(store.artifact_latch_cause(), None);
    let purge = store
        .delete_artifact_with_fault_for_test(
            purge_request("purge-after-latch", &handle.digest),
            ArtifactDeletionFault::IntentAppend,
        )
        .unwrap_err();
    assert_eq!(
        purge.kind(),
        ArtifactErrorKind::PurgeIntent,
        "the purge reached the mapping"
    );
    assert!(store.artifact_ingestion_fail_closed());
    assert_eq!(store.artifact_latch_cause(), None);
}

/// Sets this process's soft file-size limit to `bytes`, and to its hard limit for `None`.
fn limit_file_size(bytes: Option<u64>) {
    use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
    let maximum = getrlimit(Resource::Fsize).maximum;
    let current = bytes.or(maximum);
    setrlimit(Resource::Fsize, Rlimit { current, maximum }).unwrap();
}

/// What `call` answers under a file-size limit of `bytes`, which is lifted behind the call.
fn under_a_file_size_limit<T>(bytes: u64, call: impl FnOnce() -> T) -> T {
    limit_file_size(Some(bytes));
    let answered = call();
    limit_file_size(None);
    answered
}

/// Holds a store behind a write that a file-size limit refused to no latch, to the state it had `before` the write
/// (its references, reservations and objects, and the entries under `artifacts/objects` that no shard holds) and to no
/// temporary file.
fn assert_the_refusal_latched_and_left_nothing(
    store: &KernelStore,
    root: &Path,
    before: &SemanticState,
) {
    assert_eq!(store.artifact_latch_cause(), None);
    assert!(!store.artifact_ingestion_fail_closed());
    assert_eq!(&SemanticState::read(root), before);
    assert_no_leaked_temps(root, "the refused write");
}

/// A payload write that the process's file-size limit cuts reads `StorageExhausted`, as on a full device: it latches
/// nothing, leaves the store's state as it was and no temporary file, and the same ingest is served once the limit is
/// lifted. A classifier that takes `EFBIG` for a fault of the store fails here, and so does an ingest that leaves a
/// reservation or an entry outside the shards behind the refusal.
#[test]
fn an_ingest_past_the_file_size_limit_is_exhaustion_and_is_served_behind_the_limit() {
    const NAME: &str =
        "an_ingest_past_the_file_size_limit_is_exhaustion_and_is_served_behind_the_limit";
    if !in_a_child_that_ignores_sigxfsz(NAME) {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let before = SemanticState::read(root.path());
    let payload = vec![b'x'; 3 * 1024 * 1024];
    let ingest = || store.ingest_artifact(ingest_request("past-the-limit", &payload));
    let refused = under_a_file_size_limit(2 * 1024 * 1024, ingest);
    assert_eq!(
        refused.unwrap_err().kind(),
        ArtifactErrorKind::StorageExhausted
    );
    assert_the_refusal_latched_and_left_nothing(&store, root.path(), &before);

    let handle = ingest().unwrap();
    let size = payload.len() as u64;
    let served = SemanticState::read(root.path());
    assert_eq!(served.objects, [(handle.digest, size)]);
    assert_eq!(served.canonical_refs.len(), 1);
}

/// A batch ingest whose staging write the file-size limit cuts latches nothing and leaves the store as it was, with no
/// temporary file of the request it cut or of the one it staged ahead of it, and the same batch is served once the
/// limit is lifted. A batch answers its I/O error in both classes, so the latch tells them apart: a classifier that
/// takes `EFBIG` for a fault of the store latches here, and the batch behind the limit is refused.
#[test]
fn a_batch_ingest_past_the_file_size_limit_latches_nothing_and_is_served_behind_the_limit() {
    const NAME: &str =
        "a_batch_ingest_past_the_file_size_limit_latches_nothing_and_is_served_behind_the_limit";
    if !in_a_child_that_ignores_sigxfsz(NAME) {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let before = SemanticState::read(root.path());
    let past_the_limit = vec![b'x'; 3 * 1024 * 1024];
    let batch = || {
        let requests = vec![
            ingest_request("batch-inside-the-limit", b"inside the limit"),
            ingest_request("batch-past-the-limit", &past_the_limit),
        ];
        store.ingest_exact_artifacts_with(intent("batch"), requests, None, |_, _| {
            Ok("batched".into())
        })
    };
    let refused = under_a_file_size_limit(2 * 1024 * 1024, batch);
    assert_eq!(refused.unwrap_err(), kernel::KernelError::Io);
    assert_the_refusal_latched_and_left_nothing(&store, root.path(), &before);

    assert!(!batch().unwrap().replayed);
    let served = SemanticState::read(root.path());
    assert_eq!((served.canonical_refs.len(), served.objects.len()), (2, 2));
}

/// A purge whose intent append the file-size limit refuses reads `StorageExhausted`: it latches nothing and leaves the
/// store as it was, with the artifact's reference live, and the same purge is served once the limit is lifted. The
/// limit is no byte, which the append is the purge's first write to meet. A classifier that takes `EFBIG` for a fault
/// of the store answers `PurgeIntent` and latches here.
#[test]
fn a_purge_whose_intent_append_the_file_size_limit_refuses_is_exhaustion_and_is_served_behind_the_limit()
 {
    const NAME: &str = "a_purge_whose_intent_append_the_file_size_limit_refuses_is_exhaustion_and_is_served_behind_the_limit";
    if !in_a_child_that_ignores_sigxfsz(NAME) {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(ingest_request("purged", b"purged behind the limit"))
        .unwrap();
    let before = SemanticState::read(root.path());
    let purge = || store.delete_artifact(purge_request("purge-past-the-limit", &handle.digest));
    let refused = under_a_file_size_limit(0, purge);
    assert_eq!(
        refused.unwrap_err().kind(),
        ArtifactErrorKind::StorageExhausted
    );
    assert_the_refusal_latched_and_left_nothing(&store, root.path(), &before);

    purge().unwrap();
    let served = SemanticState::read(root.path());
    assert!(!object_path(root.path(), &handle.digest).exists());
    assert_eq!(served.tombstones, [handle.digest]);
}

fn log_length(root: &Path) -> u64 {
    fs::metadata(root.join("kernel.sqlite-wal")).unwrap().len()
}

/// An ingest whose reservation's commit the file-size limit refuses, with the payload's own file inside the limit,
/// reads `StorageExhausted`: it latches nothing and leaves the store as it was and no temporary file, and the same
/// ingest is stored once the limit is lifted. An ingest that answers `ReferenceCommit` for every engine error fails
/// here: no caller sends that one again.
#[test]
fn an_ingest_whose_reservation_a_file_size_limit_refuses_is_retriable_and_is_stored_behind_the_limit()
 {
    const NAME: &str = "an_ingest_whose_reservation_a_file_size_limit_refuses_is_retriable_and_is_stored_behind_the_limit";
    if !in_a_child_that_ignores_sigxfsz(NAME) {
        return;
    }
    let (root, store) = seeded_store();
    let before = SemanticState::read(root.path());
    let ingest = || store.ingest_artifact(ingest_request("small", b"inside the limit"));
    let limit = log_length(root.path()) + 1;
    assert!(limit > 16, "the payload's own file fits");
    let refused = under_a_file_size_limit(limit, ingest).unwrap_err();
    let grown = log_length(root.path());
    assert_eq!(
        grown, limit,
        "the refused write is the log's, up to the limit"
    );
    assert_eq!(
        store.refused_commits(),
        None,
        "the reservation is no intent commit"
    );
    assert_eq!(refused.kind(), ArtifactErrorKind::StorageExhausted);
    assert!(refused.is_retriable());
    assert_the_refusal_latched_and_left_nothing(&store, root.path(), &before);

    let handle = ingest().unwrap();
    assert_eq!(store.read_artifact(&handle).unwrap(), b"inside the limit");
    let served = SemanticState::read(root.path());
    assert_eq!((served.canonical_refs.len(), served.objects.len()), (1, 1));
}

/// The limit falls to the log's length behind the reservation's commit. It refuses the reference of a new ingest and
/// then the cleanup that would remove the reservation; a stored ingest sent again replays its receipt, which writes
/// nothing, and the limit refuses the release alone. Each leaves its reservation `Live`. A purge of the artifact, stored
/// ahead of both, completes on the open store with no artifact write between, and no reservation stands behind it.
/// A purge under the limit, whose own removal of the reservation is refused, comes first and writes no intent, which
/// the limit has room for: a store that forgets the reservation there keeps it, and the purge behind the limit is
/// refused. The refused reference's cause is the engine's word, `io_error`.
#[test]
fn a_reservation_whose_removal_a_file_size_limit_refuses_is_in_no_purges_way_behind_the_limit() {
    const NAME: &str = "a_reservation_whose_removal_a_file_size_limit_refuses_is_in_no_purges_way_behind_the_limit";
    if !in_a_child_that_ignores_sigxfsz(NAME) {
        return;
    }
    for (key, answer, cause) in [
        (
            "new",
            Err(ArtifactErrorKind::StorageExhausted),
            Some(StorageRefusal::IoError),
        ),
        ("stored", Ok(()), None),
    ] {
        let (root, store) = seeded_store();
        let handle = store
            .ingest_artifact(ingest_request("stored", CLEANED))
            .unwrap();
        let answered = store.ingest_artifact_with_protocol_hook_for_test(
            ingest_request(key, CLEANED),
            None,
            |at| {
                if at == ArtifactIngestHook::AfterReservation {
                    limit_file_size(Some(log_length(root.path())));
                }
            },
        );
        let live = [(handle.digest.clone(), "Live".to_string())];
        assert_eq!(SemanticState::read(root.path()).reservations, live, "{key}");
        let refused = store.refused_commits().map(|run| run.cause);
        assert_eq!(refused, cause, "{key}");
        assert!(!store.artifact_ingestion_fail_closed(), "{key}");

        let purge = || store.delete_artifact(purge_request("purge", &handle.digest));
        assert!(purge().is_err(), "{key}: a purge under the limit");
        let intents = fs::read(root.path().join("purge-intent.jsonl")).unwrap();
        assert_eq!(intents, b"", "{key}");
        assert_eq!(SemanticState::read(root.path()).reservations, live, "{key}");
        limit_file_size(None);
        let purged = purge();
        assert_eq!(SemanticState::read(root.path()).reservations, [], "{key}");
        purged.unwrap();
        assert!(!object_path(root.path(), &handle.digest).exists(), "{key}");
        let answered = answered.map(drop).map_err(|error| error.kind());
        assert_eq!(answered, answer, "{key}");
    }
}

fn seeded_store() -> (tempfile::TempDir, KernelStore) {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    (root, store)
}

/// Has every later `step` of `store` refused with `errno`, or none of them.
fn refuse(store: &KernelStore, step: ArtifactStorageStep, errno: Option<Errno>) {
    store.on_storage_step_for_test(step, move || errno.map(Errno::raw_os_error));
}

/// Ingests `payloads` as one batch under `key`, each with a request of its own.
fn ingest_batch(store: &KernelStore, key: &str, payloads: &[&[u8]]) -> Result<(), KernelError> {
    let requests = (payloads.iter().enumerate())
        .map(|(index, payload)| ingest_request(&format!("{key}-{index}"), payload))
        .collect();
    store
        .ingest_exact_artifacts_with(intent(key), requests, None, |_, _| Ok("batched".into()))
        .map(drop)
}

/// The latest time a commit of the store recorded, in milliseconds.
fn last_commit_ms(root: &Path) -> i64 {
    let connection = Connection::open(root.join("kernel.sqlite")).unwrap();
    let latest = "SELECT MAX(recorded_at) FROM commit_log";
    connection.query_row(latest, [], |row| row.get(0)).unwrap()
}

/// Both codes of a refused descriptor at the create of a temporary file, in a single ingest and in a batch behind
/// the first file: the call is refused, nothing is left, and the next ingest is stored. `ENFILE`, a full table of
/// the system, is here alone: the tests of `kernel_artifact_usage_descriptors` reach `EMFILE` by a real shortage.
#[test]
fn a_temporary_refused_for_lack_of_a_descriptor_latches_nothing() {
    for errno in [Errno::MFILE, Errno::NFILE] {
        for batched in [false, true] {
            let case = format!("{errno:?}, batched {batched}");
            let (root, store) = seeded_store();
            let mut creates = 0;
            store.on_storage_step_for_test(ArtifactStorageStep::TempCreate, move || {
                creates += 1;
                (creates == if batched { 2 } else { 1 }).then_some(errno.raw_os_error())
            });
            if batched {
                let refused = ingest_batch(&store, "refused", &[b"first", b"second"]);
                assert_eq!(refused.unwrap_err(), KernelError::Io, "{case}");
            } else {
                let refused = store.ingest_artifact(ingest_request("refused", b"first"));
                let kind = refused.unwrap_err().kind();
                assert_eq!(kind, ArtifactErrorKind::IngestionFailClosed, "{case}");
            }
            assert!(!store.artifact_ingestion_fail_closed(), "{case}");
            assert_no_leaked_temps(root.path(), &case);
            let state = SemanticState::read(root.path());
            assert_eq!(state.canonical_refs, [], "{case}");
            assert_eq!(state.reservations, [], "{case}");
            assert_eq!(state.objects, [], "{case}");
            store
                .ingest_artifact(ingest_request("next", b"first"))
                .unwrap_or_else(|error| panic!("{case}: {error}"));
        }
    }
}

/// The codes of a refused descriptor latch the store at a sync and at a rename, which need no descriptor: a store
/// that exempts the codes wherever they come from takes the next ingest here.
#[test]
fn the_codes_of_a_refused_descriptor_latch_at_a_sync_and_at_a_rename() {
    for step in [
        ArtifactStorageStep::PublishSync,
        ArtifactStorageStep::Rename,
    ] {
        for errno in [Errno::MFILE, Errno::NFILE] {
            for batched in [false, true] {
                let (_root, store) = seeded_store();
                refuse(&store, step, Some(errno));
                if batched {
                    ingest_batch(&store, "refused", &[b"refused"]).unwrap_err();
                } else {
                    let request = ingest_request("refused", b"refused");
                    store.ingest_artifact(request).unwrap_err();
                }
                refuse(&store, step, None);
                let cause = store.artifact_latch_cause().unwrap_or("not latched");
                let code = format!("(os error {})", errno.raw_os_error());
                assert!(
                    cause.ends_with(&code),
                    "{step:?}, {errno:?}, batched {batched}: {cause}"
                );
                let next = store.ingest_artifact(ingest_request("next", b"next"));
                let kind = next.unwrap_err().kind();
                assert_eq!(kind, ArtifactErrorKind::IngestionFailClosed);
            }
        }
    }
}

/// `MFILE` or `NFILE` at `Unlink` or `UnlinkSync` during garbage collection latches the store.
#[test]
fn the_codes_of_a_refused_descriptor_latch_at_the_collectors_removal() {
    for step in [ArtifactStorageStep::Unlink, ArtifactStorageStep::UnlinkSync] {
        for errno in [Errno::MFILE, Errno::NFILE] {
            let (root, store) = seeded_store();
            let handle = store
                .ingest_artifact(ingest_request("reclaimed", b"reclaimed"))
                .unwrap();
            store
                .delete_artifact(ArtifactDeletionRequest {
                    kind: ArtifactDeletionKind::Delete,
                    operator_id: None,
                    target_locator: None,
                    reason: None,
                    ..purge_request("delete", &handle.digest)
                })
                .unwrap();
            assert!(!store.artifact_ingestion_fail_closed());
            refuse(&store, step, Some(errno));
            let past_grace = last_commit_ms(root.path()) + 15 * DAY_MS;
            let pass = store.run_staging_maintenance(past_grace).unwrap();
            assert_eq!(pass.artifact_gc.failed_candidates, 1, "{step:?}, {errno:?}");
            let object = object_path(root.path(), &handle.digest);
            let kept = step == ArtifactStorageStep::Unlink;
            assert_eq!(object.exists(), kept, "{step:?}, {errno:?}");
            assert!(
                store.artifact_ingestion_fail_closed(),
                "{step:?}, {errno:?}"
            );
        }
    }
}

/// `MFILE` or `NFILE` at `Unlink` or `UnlinkSync` during a purge latches the store: a purge that maps the failure of
/// its removal with no latch leaves the store open here.
#[test]
fn the_codes_of_a_refused_descriptor_latch_at_a_purges_removal() {
    for step in [ArtifactStorageStep::Unlink, ArtifactStorageStep::UnlinkSync] {
        for errno in [Errno::MFILE, Errno::NFILE] {
            let case = format!("{step:?}, {errno:?}");
            let (root, store) = seeded_store();
            let handle = store
                .ingest_artifact(ingest_request("purged", b"purged"))
                .unwrap();
            refuse(&store, step, Some(errno));
            let refused = store.delete_artifact(purge_request("purge", &handle.digest));
            let kind = refused.unwrap_err().kind();
            assert_eq!(kind, ArtifactErrorKind::PurgeUnlinkPending, "{case}");
            let kept = step == ArtifactStorageStep::Unlink;
            let object = object_path(root.path(), &handle.digest);
            assert_eq!(object.exists(), kept, "{case}");
            let cause = store.artifact_latch_cause().unwrap_or("not latched");
            let code = format!("(os error {})", errno.raw_os_error());
            assert!(cause.ends_with(&code), "{case}: {cause}");
        }
    }
}

const CLEANED: &[u8] = b"cleaned behind a refused sync";

/// A store behind an ingest of [`CLEANED`] whose directories' sync a full device refused, and whose cleanup was
/// refused at `step` with `errno`, with the removal of its reservation `rolled_back` or committed.
fn behind_a_refused_cleanup(
    step: ArtifactStorageStep,
    errno: Errno,
    rolled_back: bool,
) -> (tempfile::TempDir, KernelStore) {
    let (root, store) = seeded_store();
    let steps = [
        (ArtifactStorageStep::PublishSync, Some(Errno::NOSPC)),
        (step, Some(errno)),
        (
            ArtifactStorageStep::CleanupCommit,
            rolled_back.then_some(Errno::NOSPC),
        ),
    ];
    for (step, errno) in steps {
        refuse(&store, step, errno);
    }
    let refused = store.ingest_artifact(ingest_request("cleaned", CLEANED));
    let kind = refused.unwrap_err().kind();
    assert_eq!(kind, ArtifactErrorKind::StorageExhausted);
    for (step, _) in steps {
        refuse(&store, step, None);
    }
    let state = SemanticState::read(root.path());
    assert_eq!(state.canonical_refs, []);
    let kept = step == ArtifactStorageStep::Unlink;
    assert_eq!(state.objects.len(), usize::from(kept), "{step:?}");
    assert_eq!(state.reservations.len(), usize::from(rolled_back));
    (root, store)
}

/// The cleanup of a failed reference on a full device: the object's entry kept, or removed with its shard's sync
/// refused, and the removal of the reservation committed, or rolled back. None latches, and none does harm: a second
/// ingest of the digest is stored and reads back equal, a collector pass behind the grace reclaims the file, and a
/// store opened again recovers and ingests. A reservation whose removal rolled back leaves with the store's next
/// artifact write, a collector pass that finds no file among them, or with the next open.
#[test]
fn a_cleanup_refused_for_lack_of_space_latches_nothing_and_leaves_nothing_in_the_way() {
    for step in [ArtifactStorageStep::Unlink, ArtifactStorageStep::UnlinkSync] {
        for errno in [Errno::NOSPC, Errno::DQUOT] {
            for rolled_back in [false, true] {
                let case = format!("{step:?}, {errno:?}, rolled back {rolled_back}");
                let again = |root: &Path, store: &KernelStore| {
                    let handle = store
                        .ingest_artifact(ingest_request("again", CLEANED))
                        .unwrap_or_else(|error| panic!("{case}: {error}"));
                    assert_eq!(store.read_artifact(&handle).unwrap(), CLEANED, "{case}");
                    let state = SemanticState::read(root);
                    assert_eq!(state.canonical_refs.len(), 1, "{case}");
                    let counted = store.artifact_budget_facts().unwrap().usage_bytes;
                    assert_eq!(counted, state.usage_bytes, "{case}");
                };

                let (root, store) = behind_a_refused_cleanup(step, errno, rolled_back);
                assert!(!store.artifact_ingestion_fail_closed(), "{case}");
                again(root.path(), &store);
                drop(store);
                recover_twice(root.path());

                let (root, store) = behind_a_refused_cleanup(step, errno, rolled_back);
                let past_grace = last_commit_ms(root.path()) + DAY_MS;
                let pass = store.run_staging_maintenance(past_grace).unwrap();
                let kept = step == ArtifactStorageStep::Unlink;
                assert_eq!(
                    pass.artifact_gc.reclaimed_objects,
                    usize::from(kept),
                    "{case}"
                );
                let state = SemanticState::read(root.path());
                assert_eq!(state.objects, [], "{case}");
                assert_eq!(state.reservations, [], "{case}");
                assert!(!store.artifact_ingestion_fail_closed(), "{case}");

                let (root, store) = behind_a_refused_cleanup(step, errno, rolled_back);
                drop(store);
                let state = recover_twice(root.path());
                assert_eq!(state.reservations, [], "{case}");
                again(root.path(), &KernelStore::open(root.path()).unwrap());
            }
        }
    }
}

/// The `Live` reservation that a rolled back cleanup leaves is gone behind the next ingest of its artifact, so a purge
/// on the open store completes. A store that keeps it refuses the purge until its one-hour lease expires or the store
/// reopens.
#[test]
fn a_reservation_left_by_a_rolled_back_cleanup_leaves_with_the_next_ingest_and_a_purge_completes() {
    let (root, store) = behind_a_refused_cleanup(ArtifactStorageStep::Unlink, Errno::NOSPC, true);
    let handle = store
        .ingest_artifact(ingest_request("again", CLEANED))
        .unwrap();
    assert_eq!(SemanticState::read(root.path()).reservations, []);
    store
        .delete_artifact(purge_request("purge", &handle.digest))
        .unwrap();
    assert!(!object_path(root.path(), &handle.digest).exists());
}

/// A process killed behind its reservation leaves a `Live` row with an hour's lease, which the next open keeps where
/// the artifact has invalidated references alone. The open store does not owe that row: a purge of the artifact, stored
/// again by then, is refused beside it and changes nothing. The open that finds the artifact referenced removes the
/// row, and the same purge completes.
#[test]
fn another_processs_live_reservation_refuses_a_purge_until_the_next_open_removes_it() {
    let payload = b"crash reservation";
    let digest = reservation_digest();
    let (root, store) = seeded_store();
    store
        .ingest_artifact(ingest_request("first", payload))
        .unwrap();
    store
        .delete_artifact(ArtifactDeletionRequest {
            kind: ArtifactDeletionKind::Delete,
            operator_id: None,
            target_locator: None,
            reason: None,
            ..purge_request("delete", &digest)
        })
        .unwrap();
    drop(store);
    run_crash_child(root.path(), "post-reservation");

    let store = KernelStore::open(root.path()).unwrap();
    store
        .ingest_artifact(ingest_request("again", payload))
        .unwrap();
    let object = object_path(root.path(), &digest);
    let purge = ArtifactDeletionRequest {
        deleted_at: last_commit_ms(root.path()),
        ..purge_request("purge", &digest)
    };
    let before = SemanticState::read(root.path());
    assert_eq!(before.reservations, [(digest.clone(), "Live".into())]);
    let refused = store.delete_artifact(purge.clone()).unwrap_err();
    assert_eq!(refused.kind(), ArtifactErrorKind::ReferenceCommit);
    assert!(object.exists());
    assert_eq!(SemanticState::read(root.path()), before);
    drop(store);

    let store = KernelStore::open(root.path()).unwrap();
    assert_eq!(SemanticState::read(root.path()).reservations, []);
    store.delete_artifact(purge).unwrap();
    assert!(!object.exists());
    assert_eq!(SemanticState::read(root.path()).tombstones, [digest]);
}

/// Cleanup clears both reservations. An `Unlink` failure leaves the shared object in place; an `UnlinkSync` failure
/// occurs after removal.
#[test]
fn a_batchs_cleanup_latches_only_for_a_failure_other_than_exhausted_storage() {
    for step in [ArtifactStorageStep::Unlink, ArtifactStorageStep::UnlinkSync] {
        for (errno, latches) in [
            (Errno::NOSPC, false),
            (Errno::DQUOT, false),
            (Errno::IO, true),
        ] {
            let case = format!("{step:?}, {errno:?}");
            let (root, store) = seeded_store();
            refuse(&store, ArtifactStorageStep::PublishSync, Some(Errno::NOSPC));
            refuse(&store, step, Some(errno));
            let refused = ingest_batch(&store, "cleaned", &[CLEANED, CLEANED]);
            assert_eq!(refused.unwrap_err(), KernelError::Io, "{case}");
            refuse(&store, ArtifactStorageStep::PublishSync, None);
            refuse(&store, step, None);
            let state = SemanticState::read(root.path());
            assert_eq!(state.canonical_refs, [], "{case}");
            assert_eq!(state.reservations, [], "{case}");
            let kept = step == ArtifactStorageStep::Unlink;
            assert_eq!(state.objects.len(), usize::from(kept), "{case}");
            assert_eq!(store.artifact_ingestion_fail_closed(), latches, "{case}");
            let next = ingest_batch(&store, "next", &[CLEANED]);
            assert_eq!(next.is_err(), latches, "{case}");
        }
    }
}

/// A refused batch of two payloads leaves a `Live` reservation for each cleanup that rolls back, and the next batch
/// removes them. A store that remembers one of two, that forgets both where one cleanup commits, or that pays its debts
/// ahead of a single ingest alone, keeps a row here.
#[test]
fn the_reservations_a_refused_batch_leaves_are_gone_behind_the_next_batch() {
    for rolled_back in [1, 2] {
        let (root, store) = seeded_store();
        refuse(&store, ArtifactStorageStep::PublishSync, Some(Errno::NOSPC));
        let mut cleanups = 0;
        store.on_storage_step_for_test(ArtifactStorageStep::CleanupCommit, move || {
            cleanups += 1;
            (cleanups <= rolled_back).then_some(Errno::NOSPC.raw_os_error())
        });
        assert!(ingest_batch(&store, "refused", &[b"first", b"second"]).is_err());
        refuse(&store, ArtifactStorageStep::PublishSync, None);
        let left = SemanticState::read(root.path()).reservations;
        assert_eq!(left.len(), rolled_back);
        ingest_batch(&store, "next", &[b"third"]).unwrap();
        assert_eq!(SemanticState::read(root.path()).reservations, []);
    }
}

/// A release that commits behind a refused cleanup of the same batch settles its own reservation alone: the other stays
/// owed and is gone behind the next batch. A batch is cleaned last to first, so the new payload's cleanup is refused
/// ahead of the stored one's release. A release that forgets every debt keeps the row here.
#[test]
fn a_release_that_commits_leaves_a_refused_cleanups_reservation_owed() {
    let (root, store) = seeded_store();
    store
        .ingest_artifact(ingest_request("stored", CLEANED))
        .unwrap();
    let steps = [
        ArtifactStorageStep::PublishSync,
        ArtifactStorageStep::CleanupCommit,
    ];
    for step in steps {
        refuse(&store, step, Some(Errno::NOSPC));
    }
    assert!(ingest_batch(&store, "refused", &[CLEANED, b"new"]).is_err());
    for step in steps {
        refuse(&store, step, None);
    }
    let new = format!("{:x}", Sha256::digest(b"new"));
    let left = SemanticState::read(root.path()).reservations;
    assert_eq!(left, [(new, "Live".to_string())]);
    ingest_batch(&store, "next", &[b"third"]).unwrap();
    assert_eq!(SemanticState::read(root.path()).reservations, []);
}

/// A panic of a batch's own operation leaves its reservations `Live` with no cleanup behind them, and the store still
/// removes them ahead of its next artifact write, here a purge.
#[test]
fn the_reservations_of_a_batch_whose_operation_panics_are_in_no_purges_way() {
    let (root, store) = seeded_store();
    let handle = store
        .ingest_artifact(ingest_request("stored", CLEANED))
        .unwrap();
    let requests = vec![
        ingest_request("one", CLEANED),
        ingest_request("two", CLEANED),
    ];
    let batch = std::panic::AssertUnwindSafe(|| {
        store.ingest_exact_artifacts_with(intent("batch"), requests, None, |_, _| {
            panic!("the operation panics")
        })
    });
    assert!(std::panic::catch_unwind(batch).is_err());
    assert_eq!(SemanticState::read(root.path()).reservations.len(), 2);
    store
        .delete_artifact(purge_request("purge", &handle.digest))
        .unwrap();
    assert_eq!(SemanticState::read(root.path()).reservations, []);
}

/// A reservation that an ingest leaves between the collector's snapshot and its first candidate is gone behind the
/// pass that reclaims another object. A collector that pays its debts at its start alone keeps it.
#[test]
fn a_reservation_left_inside_a_collectors_pass_is_gone_behind_its_next_reclaim() {
    let (root, store) = behind_a_refused_cleanup(ArtifactStorageStep::Unlink, Errno::NOSPC, false);
    let past_grace = last_commit_ms(root.path()) + DAY_MS;
    let mut left = 0;
    let pass = store
        .run_staging_maintenance_with_hook_for_test(past_grace, || {
            leave_an_owed_reservation(&store);
            left = SemanticState::read(root.path()).reservations.len();
        })
        .unwrap();
    assert_eq!(left, 1);
    assert_eq!(pass.artifact_gc.reclaimed_objects, 1);
    assert_eq!(SemanticState::read(root.path()).reservations, []);
}

/// An ingest whose directories' sync and whose cleanup's commit a full device refuses: its `Live` reservation stays.
fn leave_an_owed_reservation(store: &KernelStore) {
    let steps = [
        ArtifactStorageStep::PublishSync,
        ArtifactStorageStep::CleanupCommit,
    ];
    for step in steps {
        refuse(store, step, Some(Errno::NOSPC));
    }
    store
        .ingest_artifact(ingest_request("owed", b"owed"))
        .unwrap_err();
    for step in steps {
        refuse(store, step, None);
    }
}

/// A fence that another opener raised reaches the caller as `FenceLost` also where a removal is owed, whose own fence
/// check meets it first: it ends the collector's pass at the candidate, and a batch ahead of its operation. A removal
/// that answers `Io` there has the pass count the candidate as failed and go on to the next.
#[test]
fn a_lost_fence_met_at_an_owed_removal_ends_a_collectors_pass_and_a_batch() {
    let (root, store) = behind_a_refused_cleanup(ArtifactStorageStep::Unlink, Errno::NOSPC, false);
    let past_grace = last_commit_ms(root.path()) + DAY_MS;
    let pass = store.run_staging_maintenance_with_hook_for_test(past_grace, || {
        leave_an_owed_reservation(&store);
        let raise = "UPDATE writer_fence SET writer_epoch=writer_epoch+1 WHERE id=0";
        let beside = Connection::open(root.path().join("kernel.sqlite")).unwrap();
        assert_eq!(beside.execute(raise, []), Ok(1));
    });
    assert_eq!(pass.unwrap_err(), KernelError::FenceLost);
    let state = SemanticState::read(root.path());
    assert_eq!((state.objects.len(), state.reservations.len()), (1, 1));
    let batch = ingest_batch(&store, "batch", &[b"batched"]);
    assert_eq!(batch, Err(KernelError::FenceLost));
}

/// The removal takes the rows the store owes and no other: a `Live` row of the same digest that it does not owe stays,
/// an owed row that the collector took over stays, and a store whose fence another opener raised removes none.
#[test]
fn the_removal_of_owed_reservations_takes_no_other_row() {
    let owing = || behind_a_refused_cleanup(ArtifactStorageStep::Unlink, Errno::NOSPC, true);
    let digest = format!("{:x}", Sha256::digest(CLEANED));
    let beside = |root: &Path| Connection::open(root.join("kernel.sqlite")).unwrap();
    let left = |root: &Path| -> Vec<(String, String)> {
        rows(
            &beside(root),
            "SELECT reservation_id,state FROM artifact_ingestion_reservations",
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    };

    let (root, store) = owing();
    insert_stale_live_reservation(root.path(), &digest, store.lease_epoch());
    store
        .ingest_artifact(ingest_request("other", b"another payload"))
        .unwrap();
    assert_eq!(left(root.path()), [("prior-live".into(), "Live".into())]);

    for (takes, state, kind) in [
        (
            "UPDATE artifact_ingestion_reservations SET state='Reclaiming',reclaim_started_at=1",
            "Reclaiming",
            ArtifactErrorKind::ReclaimInProgress,
        ),
        (
            "UPDATE writer_fence SET writer_epoch=writer_epoch+1 WHERE id=0",
            "Live",
            ArtifactErrorKind::ReferenceCommit,
        ),
    ] {
        let (root, store) = owing();
        let [(owed, _)] = &left(root.path())[..] else {
            panic!("one owed row");
        };
        assert_eq!(beside(root.path()).execute(takes, []), Ok(1));
        let refused = store.ingest_artifact(ingest_request("again", CLEANED));
        assert_eq!(refused.unwrap_err().kind(), kind);
        assert_eq!(left(root.path()), [(owed.clone(), state.to_string())]);
    }
}

/// The class of a refused reference is the refusal's own: it is exhausted storage where the limit is lifted behind the
/// refusal and ahead of the ingest's answer, here by the store's observer, and where the root was moved behind the
/// open and an empty directory stands at its old path. An ingest that reads the limit at its end fails the first, and
/// one that measures the log at the path the store was opened by fails the second. The write that the limit refused
/// left no whole commit, so the bytes that the ingest added are gone; an ingest that keeps them for every refused
/// write but the engine's full device fails here.
#[test]
fn a_refused_references_class_outlasts_a_lifted_limit_and_a_moved_root() {
    const NAME: &str = "a_refused_references_class_outlasts_a_lifted_limit_and_a_moved_root";
    if !in_a_child_that_ignores_sigxfsz(NAME) {
        return;
    }
    for moved in [false, true] {
        let parent = tempfile::tempdir().unwrap();
        let (opened, stands) = (parent.path().join("opened"), parent.path().join("stands"));
        let store = KernelStore::open(&opened).unwrap();
        seed_domain(&store);
        let root = if moved {
            fs::rename(&opened, &stands).unwrap();
            fs::create_dir(&opened).unwrap();
            stands
        } else {
            store.observe_refused_commits(|_, _| limit_file_size(None));
            opened
        };
        let refused = store.ingest_artifact_with_protocol_hook_for_test(
            ingest_request("refused", b"refused"),
            None,
            |at| {
                if at == ArtifactIngestHook::AfterReservation {
                    limit_file_size(Some(log_length(&root)));
                }
            },
        );
        let limit = rustix::process::getrlimit(rustix::process::Resource::Fsize);
        let lifted = limit.current == limit.maximum;
        assert_eq!(lifted, !moved, "the observer alone lifts the limit");
        limit_file_size(None);
        let cause = store.refused_commits().map(|run| run.cause);
        assert_eq!(cause, Some(StorageRefusal::IoError), "moved {moved}");
        let kind = refused.unwrap_err().kind();
        assert_eq!(kind, ArtifactErrorKind::StorageExhausted, "moved {moved}");
        let added = format!("{:x}", Sha256::digest(b"refused"));
        assert!(!object_path(&root, &added).exists(), "moved {moved}");
    }
}

/// Every other failure of the cleanup's removal latches as before, the codes of a refused descriptor among them.
#[test]
fn a_cleanup_that_fails_for_another_reason_latches_the_store() {
    for step in [ArtifactStorageStep::Unlink, ArtifactStorageStep::UnlinkSync] {
        for (errno, rolled_back) in [
            (Errno::IO, false),
            (Errno::IO, true),
            (Errno::MFILE, false),
            (Errno::NFILE, false),
        ] {
            let (_root, store) = behind_a_refused_cleanup(step, errno, rolled_back);
            assert!(
                store.artifact_ingestion_fail_closed(),
                "{step:?}, {errno:?}, rolled back {rolled_back}"
            );
            let next = store.ingest_artifact(ingest_request("next", b"next"));
            let kind = next.unwrap_err().kind();
            assert_eq!(kind, ArtifactErrorKind::IngestionFailClosed);
        }
    }
}

/// A full device refuses the rename of a batch's second new shard behind the first's, which latches nothing. Where the
/// object tree's sync behind the first rename fails for another reason, that failure is the one reported, and it
/// latches: a report of the full device in its place drops the failure of a sync that the next request relies on.
/// When the shard rename and object-tree sync fail with `Errno::IO` and `Errno::NOSPC` in either order, the store records
/// `Errno::IO` as the latch cause.
#[test]
fn a_full_device_at_a_new_shards_rename_hides_no_failed_sync_of_the_object_tree() {
    for (rename_failure, sync_failure, latches) in [
        (Errno::NOSPC, None, false),
        (Errno::NOSPC, Some(Errno::IO), true),
        (Errno::IO, Some(Errno::NOSPC), true),
    ] {
        let case = format!("rename {rename_failure:?}, sync {sync_failure:?}");
        let (root, store) = seeded_store();
        let mut renames = 0;
        store.on_storage_step_for_test(ArtifactStorageStep::NewShardRename, move || {
            renames += 1;
            (renames == 2).then_some(rename_failure.raw_os_error())
        });
        let syncs = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&syncs);
        store.on_storage_step_for_test(ArtifactStorageStep::ObjectTreeSync, move || {
            seen.fetch_add(1, Ordering::SeqCst);
            sync_failure.map(Errno::raw_os_error)
        });
        let refused = ingest_batch(&store, "refused", &[b"first", b"second"]);
        assert_eq!(refused.unwrap_err(), KernelError::Io, "{case}");
        assert_eq!(syncs.load(Ordering::SeqCst), 1, "{case}");
        let shards = fs::read_dir(root.path().join("artifacts/objects")).unwrap();
        assert_eq!(
            shards.count(),
            1,
            "{case}: one rename landed and nothing else is left"
        );
        assert_eq!(store.artifact_ingestion_fail_closed(), latches, "{case}");
        let cause = store.artifact_latch_cause().unwrap_or_default();
        assert_eq!(cause.ends_with("(os error 5)"), latches, "{case}: {cause}");
    }
}

/// Two payloads whose digests lie in one shard, and that shard's name.
fn two_payloads_of_one_shard() -> (Vec<u8>, Vec<u8>, String) {
    let mut seen = std::collections::BTreeMap::new();
    for number in 0_u32.. {
        let payload = format!("payload {number}").into_bytes();
        let shard = format!("{:x}", Sha256::digest(&payload))[..2].to_string();
        if let Some(earlier) = seen.insert(shard.clone(), payload.clone()) {
            return (earlier, payload, shard);
        }
    }
    unreachable!("256 shards hold no more than 256 payloads apart")
}

#[test]
fn a_scan_of_a_shard_held_under_another_name_owes_no_sync_of_the_object_tree() {
    let (root, store) = seeded_store();
    let objects = root.path().join("artifacts/objects");
    let (first, second, shard) = two_payloads_of_one_shard();
    let moved = store
        .ingest_artifact(ingest_request("moved", b"in another shard"))
        .unwrap();
    assert_ne!(moved.digest[..2], shard);
    store
        .ingest_artifact(ingest_request("first", &first))
        .unwrap();
    let free = (0..=u8::MAX)
        .map(|number| format!("{number:02x}"))
        .find(|name| !objects.join(name).exists())
        .unwrap();
    fs::rename(objects.join(&moved.digest[..2]), objects.join(free)).unwrap();

    let syncs = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&syncs);
    store.on_storage_step_for_test(ArtifactStorageStep::ObjectTreeSync, move || {
        seen.fetch_add(1, Ordering::SeqCst);
        None
    });
    store.run_staging_maintenance(0).unwrap();
    store
        .ingest_artifact(ingest_request("second", &second))
        .unwrap();
    assert_eq!(syncs.load(Ordering::SeqCst), 0);
}

/// How the request reaches a shard whose entry in the object tree no sync covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reach {
    Single,
    Batch,
    /// A single ingest whose new shard another writer creates first, so that it opens that one.
    Taken,
    /// A single ingest through a shard that stands when the handle opens.
    Standing,
    /// A single ingest behind a read, which opened the shard first.
    BehindARead,
    /// A single ingest behind a collector's scan, which opened the shard first.
    BehindAScan,
}

fn holds_open(directory: &Path) -> bool {
    let directory = fs::canonicalize(directory).unwrap();
    fs::read_dir("/proc/self/fd")
        .unwrap()
        .any(|entry| fs::read_link(entry.unwrap().path()).is_ok_and(|held| held == directory))
}

/// A new shard's rename lands, or a shard stands when the handle opens, and the object tree's sync behind it is
/// refused, so a power loss may drop the entry.
/// The same request sent again, with that sync still refused, is refused again, and stored once the sync lands:
/// a store that takes the shard it finds as durable commits a reference inside the fault. One sync settles a shard
/// for the handle's life. The device is full, which latches nothing, so each refusal is the sync's own.
#[test]
fn no_reference_commits_through_a_shard_whose_entry_no_sync_covers() {
    for reach in [
        Reach::Single,
        Reach::Batch,
        Reach::Taken,
        Reach::Standing,
        Reach::BehindARead,
        Reach::BehindAScan,
    ] {
        let (root, store) = seeded_store();
        let (lost_bytes, payload, shard) = two_payloads_of_one_shard();
        let shard = root.path().join("artifacts/objects").join(shard);
        // An earlier object of the shard, so that a read of it opens whatever shard stands there. Behind the reopen the
        // shard is gone, as behind a power loss, but in the form in which it stands.
        let lost = store
            .ingest_artifact(ingest_request("lost", &lost_bytes))
            .unwrap();
        drop(store);
        if reach != Reach::Standing {
            fs::remove_dir_all(&shard).unwrap();
        }
        let store = KernelStore::open(root.path()).unwrap();
        // The handle has synced the object tree once, as any handle that has stored something has: a sync ahead of
        // the open of a shard covers nothing of it.
        store
            .ingest_artifact(ingest_request("settled", b"in another shard"))
            .unwrap();

        let syncs = Arc::new(AtomicUsize::new(0));
        let refuse_tree_sync = |errno: Option<Errno>| {
            let syncs = Arc::clone(&syncs);
            store.on_storage_step_for_test(ArtifactStorageStep::ObjectTreeSync, move || {
                syncs.fetch_add(1, Ordering::SeqCst);
                errno.map(Errno::raw_os_error)
            });
        };
        let send = || match reach {
            Reach::Batch => ingest_batch(&store, "sent", &[&payload]).map_err(|error| {
                assert_eq!(error, KernelError::Io);
            }),
            _ => store
                .ingest_artifact(ingest_request("sent-0", &payload))
                .map(drop)
                .map_err(|error| assert_eq!(error.kind(), ArtifactErrorKind::StorageExhausted)),
        };
        let referenced = || {
            let state = SemanticState::read(root.path());
            (state.canonical_refs.iter())
                .filter(|(evidence, ..)| evidence == "evidence-sent-0")
                .count()
        };

        let taken = Arc::new(AtomicUsize::new(0));
        if reach == Reach::Taken {
            let (shard, taken) = (shard.clone(), Arc::clone(&taken));
            store.on_storage_step_for_test(ArtifactStorageStep::NewShardOpen, move || {
                fs::DirBuilder::new().mode(0o700).create(&shard).unwrap();
                taken.fetch_add(1, Ordering::SeqCst);
                None
            });
        }
        refuse_tree_sync(Some(Errno::NOSPC));
        let objects = root.path().join("artifacts/objects");
        let synced_ahead = Arc::new(Mutex::new(None));
        let at_rename = Arc::clone(&synced_ahead);
        store.on_storage_step_for_test(ArtifactStorageStep::Rename, move || {
            *at_rename.lock().unwrap() = kernel::last_synced_directory_for_test();
            None
        });
        assert!(send().is_err(), "{reach:?}: the first request");
        if reach == Reach::Taken {
            assert_eq!(
                taken.load(Ordering::SeqCst),
                1,
                "no other writer came first"
            );
        }
        assert!(
            shard.is_dir(),
            "{reach:?}: the shard stands with its entry unsynced"
        );
        let opened_first = matches!(reach, Reach::BehindARead | Reach::BehindAScan);
        if opened_first {
            assert!(!holds_open(&shard), "{reach:?}");
        }
        match reach {
            Reach::Single | Reach::Batch | Reach::Taken | Reach::Standing => {}
            Reach::BehindARead => {
                let read = store.read_artifact(&lost).unwrap_err();
                assert_eq!(read.kind(), ArtifactErrorKind::MissingObject);
            }
            Reach::BehindAScan => {
                store.run_staging_maintenance(0).unwrap();
            }
        }
        if opened_first {
            assert!(holds_open(&shard), "{reach:?}");
        }
        assert!(
            send().is_err(),
            "{reach:?}: the same request committed with the object tree's sync unmade"
        );
        assert_eq!(referenced(), 0, "{reach:?}");
        assert!(!store.artifact_ingestion_fail_closed(), "{reach:?}");
        assert_eq!(*synced_ahead.lock().unwrap(), None, "{reach:?}");

        refuse_tree_sync(None);
        let before = syncs.load(Ordering::SeqCst);
        assert!(send().is_ok(), "{reach:?}: once the sync lands");
        let tree = fs::metadata(&objects).unwrap();
        assert_eq!(
            *synced_ahead.lock().unwrap(),
            Some((tree.dev(), tree.ino())),
            "{reach:?}: the object was published behind the sync of another directory"
        );
        assert_eq!(referenced(), 1, "{reach:?}");
        store
            .ingest_artifact(ingest_request("lost-again", &lost_bytes))
            .unwrap();
        let made = syncs.load(Ordering::SeqCst) - before;
        assert_eq!(made, 1, "{reach:?}: one sync settles the shard");
    }
}
