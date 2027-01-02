#![cfg(feature = "test-support")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::{Arc, mpsc};

use kernel::{
    ArtifactDeletionFault, ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest,
    ArtifactDestination, ArtifactEligibility, ArtifactErrorKind, ArtifactIngestRequest,
    CommitIntent, ConsumerAbandonment, DomainSpec, EligibilityDeniedReason, KernelStore,
    ProviderEgress, RepositoryProvenance, Sensitivity,
};
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "kernel-deletion-test".to_string(),
        operation_key: key.to_string(),
        request_digest: format!("{:x}", Sha256::digest(key.as_bytes())),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn seed_domain(store: &KernelStore) {
    store
        .commit(intent("domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain".to_string(),
                object_id: "domain-object".to_string(),
                name: "fixture".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok("domain".to_string())
        })
        .unwrap();
}

fn ingest(store: &KernelStore, key: &str, payload: &[u8]) -> kernel::ArtifactHandle {
    store.ingest_artifact(ingest_request(key, payload)).unwrap()
}

fn ingest_request(key: &str, payload: &[u8]) -> ArtifactIngestRequest {
    ArtifactIngestRequest {
        intent: intent(key),
        payload: payload.to_vec(),
        evidence_id: format!("evidence-{key}"),
        object_id: format!("object-{key}"),
        object_kind: "evidence".to_string(),
        domain_id: "domain".to_string(),
        source_kind: "repository".to_string(),
        source_id: format!("src/{key}"),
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
    }
}

fn delete_request(key: &str, digest: &str, kind: ArtifactDeletionKind) -> ArtifactDeletionRequest {
    ArtifactDeletionRequest {
        intent: intent(&format!("deletion-{key}")),
        identity: ArtifactDeletionIdentity::Digest(digest.to_string()),
        kind,
        operator_id: (kind == ArtifactDeletionKind::Purge).then(|| "operator-1".to_string()),
        target_locator: (kind == ArtifactDeletionKind::Purge)
            .then(|| "incident://secret-1".to_string()),
        reason: (kind == ArtifactDeletionKind::Purge).then(|| "secret".to_string()),
        deleted_at: 42,
    }
}

fn inspect(root: &std::path::Path) -> Connection {
    Connection::open(root.join("kernel.sqlite")).unwrap()
}

/// The producer the store commits deletion receipts under.
fn derived_deletion_producer() -> String {
    format!("{}deletion", CommitIntent::RESERVED_PRODUCER_PREFIX)
}

/// The key the store derives for a deletion committed on behalf of `intent`.
fn derived_deletion_key(intent: &CommitIntent) -> String {
    format!(
        "{}:{}#{}:{}#delete",
        intent.producer.len(),
        intent.producer,
        intent.operation_key.len(),
        intent.operation_key
    )
}

fn object_path(root: &std::path::Path, digest: &str) -> std::path::PathBuf {
    root.join("artifacts/objects")
        .join(&digest[..2])
        .join(&digest[2..])
}

fn tree_entries(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut entries = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path.clone());
            }
            entries.push(path.strip_prefix(root).unwrap().to_path_buf());
        }
    }
    entries.sort();
    entries
}

#[test]
fn deletion_invalidates_every_reference_in_one_commit_and_emits_complete_target_work() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = b"shared";
    let handles = [
        ingest(&store, "one", payload),
        ingest(&store, "two", payload),
        ingest(&store, "three", payload),
    ];
    store
        .commit(intent("register-consumers"), |envelope| {
            envelope.register_outbox_consumer("search", 1)?;
            envelope.register_outbox_consumer("vectors", 1)?;
            Ok("registered".to_string())
        })
        .unwrap();

    let result = store
        .delete_artifact(delete_request(
            "delete",
            &handles[0].digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    assert_eq!(result.affected_object_ids.len(), 3);
    assert!(object_path(root.path(), &handles[0].digest).exists());

    let connection = inspect(root.path());
    let invalidations: Vec<(String, i64, i64)> = connection
        .prepare(
            "SELECT e.object_id,e.invalidated_commit_seq,o.invalidated_commit_seq
             FROM evidence_meta e JOIN object_registry o USING(object_id)
             WHERE e.artifact_digest=?1 ORDER BY e.object_id",
        )
        .unwrap()
        .query_map([&handles[0].digest], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(
        invalidations
            .iter()
            .all(
                |(_, evidence_seq, object_seq)| *evidence_seq == result.commit_seq
                    && *object_seq == result.commit_seq
            )
    );

    let mut statement = connection
        .prepare("SELECT payload FROM outbox WHERE commit_seq=?1 ORDER BY ordinal")
        .unwrap();
    let payloads: Vec<serde_json::Value> = statement
        .query_map([result.commit_seq], |row| row.get::<_, Vec<u8>>(0))
        .unwrap()
        .map(|row| serde_json::from_slice(&row.unwrap()).unwrap())
        .collect();
    assert_eq!(payloads.len(), 4);
    let mut targets = payloads
        .iter()
        .map(|payload| payload["audit"]["target_class"].as_str().unwrap())
        .collect::<Vec<_>>();
    targets.sort_unstable();
    assert_eq!(
        targets,
        [
            "admission_state",
            "derived_support",
            "embeddings",
            "retrieval_documents"
        ]
    );
    for payload in payloads {
        let audit = &payload["audit"];
        assert_eq!(audit["deletion_kind"], "delete");
        assert_eq!(audit["digest"], handles[0].digest);
        assert_eq!(audit["deletion_commit_seq"], result.commit_seq);
        assert_eq!(audit["barrier_id"], result.barrier_id);
        assert_eq!(audit["sensitivity"], "normal");
        assert_eq!(audit["affected_object_ids"].as_array().unwrap().len(), 3);
    }
}

#[test]
fn barrier_uses_recorded_consumers_and_requires_explicit_empty_set_abandonment() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "barrier", b"barrier");
    store
        .commit(intent("register-search"), |envelope| {
            envelope.register_outbox_consumer("search", 1)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let deletion = store
        .delete_artifact(delete_request(
            "delete-barrier",
            &handle.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    assert!(
        !store
            .deletion_barrier(&deletion.barrier_id)
            .unwrap()
            .cleared
    );
    store
        .commit(intent("register-later"), |envelope| {
            envelope.register_outbox_consumer("later", 2)?;
            Ok("registered".to_string())
        })
        .unwrap();
    store
        .acknowledge_outbox("search", deletion.commit_seq, 3)
        .unwrap();
    let status = store.deletion_barrier(&deletion.barrier_id).unwrap();
    assert!(status.cleared);
    assert_eq!(status.consumers.len(), 1);

    let second = ingest(&store, "empty", b"empty");
    store
        .commit(intent("abandon-search"), |envelope| {
            envelope.abandon_outbox_consumer(
                "search",
                ConsumerAbandonment {
                    operator_id: "operator-2".to_string(),
                    reason: "retired".to_string(),
                    abandoned_at: 10,
                    barrier_id: None,
                },
            )?;
            envelope.abandon_outbox_consumer(
                "later",
                ConsumerAbandonment {
                    operator_id: "operator-2".to_string(),
                    reason: "retired".to_string(),
                    abandoned_at: 10,
                    barrier_id: None,
                },
            )?;
            Ok("abandoned".to_string())
        })
        .unwrap();
    let empty = store
        .delete_artifact(delete_request(
            "delete-empty",
            &second.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    assert!(!store.deletion_barrier(&empty.barrier_id).unwrap().cleared);
    store
        .commit(intent("abandon-empty"), |envelope| {
            envelope.abandon_deletion_barrier(
                &empty.barrier_id,
                "operator-3",
                "no consumers",
                11,
            )?;
            Ok("abandoned".to_string())
        })
        .unwrap();
    assert!(store.deletion_barrier(&empty.barrier_id).unwrap().cleared);
}

#[test]
fn retirement_leaves_a_barrier_past_the_certificate_to_the_successor() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "barrier", b"barrier");
    let registered = store
        .commit(intent("register-both"), |envelope| {
            envelope.register_outbox_consumer("retiring", 1)?;
            envelope.register_outbox_consumer("successor", 1)?;
            Ok("registered".to_string())
        })
        .unwrap()
        .commit_seq;
    store.acknowledge_outbox("retiring", registered, 2).unwrap();
    store
        .acknowledge_outbox("successor", registered, 2)
        .unwrap();
    let deletion = store
        .delete_artifact(delete_request(
            "after-certificate",
            &handle.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    assert!(deletion.commit_seq > registered);
    store
        .commit(intent("retire"), |envelope| {
            envelope.retire_outbox_consumer("retiring", registered, 3)?;
            Ok("retired".to_string())
        })
        .unwrap();
    let status = store.deletion_barrier(&deletion.barrier_id).unwrap();
    assert!(
        !status.cleared,
        "the successor registered before the deletion still owes the barrier: {status:?}"
    );
    assert_eq!(status.consumers.len(), 2);
    store
        .acknowledge_outbox("successor", deletion.commit_seq, 4)
        .unwrap();
    assert!(
        store
            .deletion_barrier(&deletion.barrier_id)
            .unwrap()
            .cleared
    );
}

#[test]
fn barrier_specific_consumer_abandonment_records_operator_barrier_and_time() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "abandon", b"abandon");
    store
        .commit(intent("register-abandon"), |envelope| {
            envelope.register_outbox_consumer("search", 1)?;
            envelope.register_outbox_consumer("vectors", 1)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let deletion = store
        .delete_artifact(delete_request(
            "delete-abandon",
            &handle.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    store
        .acknowledge_outbox("search", deletion.commit_seq, 7)
        .unwrap();
    store
        .commit(intent("abandon-vectors"), |envelope| {
            envelope.abandon_outbox_consumer(
                "vectors",
                ConsumerAbandonment {
                    operator_id: "operator-9".to_string(),
                    reason: "retired".to_string(),
                    abandoned_at: 8,
                    barrier_id: Some(deletion.barrier_id.clone()),
                },
            )?;
            Ok("abandoned".to_string())
        })
        .unwrap();
    let status = store.deletion_barrier(&deletion.barrier_id).unwrap();
    assert!(status.cleared);
    let vectors = status
        .consumers
        .iter()
        .find(|consumer| consumer.consumer_id == "vectors")
        .unwrap();
    assert_eq!(vectors.abandoned_by.as_deref(), Some("operator-9"));
    assert_eq!(vectors.abandoned_at, Some(8));
    let facts: (String, String, i64) = inspect(root.path())
        .query_row(
            "SELECT barrier_id,operator_id,abandoned_at FROM consumer_abandonments
             WHERE consumer_id='vectors'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(facts, (deletion.barrier_id, "operator-9".to_string(), 8));
}

#[test]
fn caller_supplied_evidence_id_selects_the_digest_and_reissue_has_no_effects() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "identity", b"identity");
    let mut request = delete_request(
        "delete-identity",
        &handle.digest,
        ArtifactDeletionKind::Delete,
    );
    request.identity = ArtifactDeletionIdentity::EvidenceId("evidence-identity".to_string());
    let first = store.delete_artifact(request).unwrap();
    assert_eq!(first.digest, handle.digest);
    assert!(!first.affected_object_ids.is_empty());
    let counts = |root: &std::path::Path| -> (i64, i64, i64) {
        inspect(root)
            .query_row(
                "SELECT (SELECT COUNT(*) FROM commit_log),
                        (SELECT COUNT(*) FROM change_event),
                        (SELECT COUNT(*) FROM outbox)",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap()
    };
    let (commits_before, events_before, outbox_before) = counts(root.path());
    let second = store
        .delete_artifact(delete_request(
            "delete-identity-reissue",
            &handle.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    assert!(second.already_applied);
    assert_eq!(second.commit_seq, first.commit_seq);
    // The reissue changes nothing about the artifact: no change event, no outbox
    // row. It does record its own receipt, which is one commit-log row.
    assert_eq!(
        counts(root.path()),
        (commits_before + 1, events_before, outbox_before)
    );
}

/// A deletion that is durable and whose commit record's write failed is acknowledged neither by its own answer nor by
/// a repeat's, which is answered from what the first one left. Once the write passes, the repeat reports the one
/// commit, and a purge's bytes are gone: by the repeat, or by maintenance where it sweeps ahead of the repeat.
#[test]
fn a_deletion_whose_commit_record_was_not_written_is_acknowledged_by_no_answer_until_it_is() {
    use ArtifactDeletionKind::{Delete, Purge};
    for (kind, sweeps_again) in [(Delete, false), (Purge, false), (Purge, true)] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        store
            .commit(intent("consumer"), |envelope| {
                envelope.register_outbox_consumer("search", 1)?;
                Ok(String::new())
            })
            .unwrap();
        let handle = ingest(&store, "unrecorded", b"unrecorded");
        let deleted_at = store.tip().unwrap() + 1;
        let delete = || store.delete_artifact(delete_request("gone", &handle.digest, kind));
        store.fail_commit_record_writes_for_test(true);
        for _ in 0..2 {
            let answered = delete().map_err(|error| error.kind()).unwrap_err();
            assert_eq!(answered, ArtifactErrorKind::ReferenceCommit, "{kind:?}");
            assert_eq!(store.tip().unwrap(), deleted_at, "{kind:?}: one commit");
        }
        // The refusal of a digest that was never taken in proves no commit, so it does not wait for the record.
        let never = store.delete_artifact(delete_request(
            "never",
            &"0".repeat(64),
            ArtifactDeletionKind::Delete,
        ));
        let never = never.map_err(|error| error.kind()).unwrap_err();
        assert_eq!(never, ArtifactErrorKind::ReferenceUnavailable, "{kind:?}");
        // Nor does maintenance unlink the bytes of a purge that a lost log could still take back. The sweep takes the
        // purge's bytes up and gives them up at the record, the one write that fails here; a delete's are withheld
        // ahead of it.
        let swept = store.run_staging_maintenance(4).unwrap();
        assert_eq!(swept.artifact_gc.reclaimed_objects, 0, "{kind:?}");
        let given_up = usize::from(kind == ArtifactDeletionKind::Purge);
        assert_eq!(swept.artifact_gc.failed_candidates, given_up, "{kind:?}");
        assert!(object_path(root.path(), &handle.digest).exists());
        store.fail_commit_record_writes_for_test(false);
        let repeat = if kind == ArtifactDeletionKind::Delete {
            // The deletion's barrier completes and the same bytes are taken in again ahead of the repeat.
            store.acknowledge_outbox("search", deleted_at, 3).unwrap();
            ingest(&store, "taken-in-again", b"unrecorded");
            let tip = store.tip().unwrap();
            let repeat = delete().unwrap();
            assert_eq!(store.tip().unwrap(), tip, "a replay commits nothing");
            let barriers = "SELECT group_concat(barrier_id) FROM deletion_backfill_barriers";
            let barrier: String = inspect(root.path())
                .query_row(barriers, [], |row| row.get(0))
                .unwrap();
            assert_eq!(repeat.barrier_id, barrier, "the one it committed");
            repeat
        } else {
            if sweeps_again {
                // The same sweep takes the purge's bytes once the record takes its write: the record alone stopped it.
                let swept = store.run_staging_maintenance(4).unwrap().artifact_gc;
                assert_eq!((swept.reclaimed_objects, swept.failed_candidates), (1, 0));
                assert!(!object_path(root.path(), &handle.digest).exists());
            }
            let repeat = delete().unwrap();
            assert_eq!(store.tip().unwrap(), deleted_at, "a replay commits nothing");
            repeat
        };
        assert_eq!(
            (repeat.already_applied, repeat.commit_seq),
            (true, deleted_at)
        );
        assert_eq!(repeat.affected_object_ids, ["object-unrecorded"]);
        let kept = object_path(root.path(), &handle.digest).exists();
        assert_eq!(kept, kind == ArtifactDeletionKind::Delete, "{kind:?}");
    }
}

#[test]
fn purge_tombstones_unlinks_degrades_pins_and_is_idempotent() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "purge", b"purge me");
    let connection = inspect(root.path());
    let commit_seq: i64 = connection
        .query_row("SELECT MAX(commit_seq) FROM commit_log", [], |row| {
            row.get(0)
        })
        .unwrap();
    connection
        .execute(
            "INSERT INTO capture_pins(capture_pin_id,pin_kind,owner_id,commit_seq,lease_epoch,writer_epoch,created_at)
             VALUES ('pin','backup','owner',?1,1,1,1)",
            [commit_seq],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO capture_pin_refs(capture_pin_id,evidence_id) VALUES ('pin',?1)",
            [&handle.evidence_id],
        )
        .unwrap();
    drop(connection);

    let result = store
        .delete_artifact(delete_request(
            "purge",
            &handle.digest,
            ArtifactDeletionKind::Purge,
        ))
        .unwrap();
    assert!(!object_path(root.path(), &handle.digest).exists());
    assert_eq!(
        store
            .artifact_eligibility(&handle, ArtifactDestination::Local)
            .unwrap(),
        ArtifactEligibility::Denied(EligibilityDeniedReason::Tombstoned)
    );
    assert_eq!(
        store
            .ingest_artifact(ArtifactIngestRequest {
                intent: intent("purge-readmit"),
                payload: b"purge me".to_vec(),
                evidence_id: "readmit".to_string(),
                object_id: "readmit-object".to_string(),
                object_kind: "evidence".to_string(),
                domain_id: "domain".to_string(),
                source_kind: "repository".to_string(),
                source_id: "readmit".to_string(),
                source_revision: 1,
                media_type: "text/plain".to_string(),
                retention_class: "canonical".to_string(),
                retain_until: None,
                asserted_sensitivity: Sensitivity::Normal,
                provider_egress: ProviderEgress::RemoteAllowed,
                provenance: None,
            })
            .unwrap_err()
            .kind(),
        ArtifactErrorKind::ReAdmissionBlocked
    );
    let connection = inspect(root.path());
    let facts: (i64, i64, String, String, i64) = connection
        .query_row(
            "SELECT
                (SELECT COUNT(*) FROM artifact_purge_tombstones WHERE artifact_digest=?1),
                (SELECT COUNT(*) FROM artifact_pending_unlinks WHERE artifact_digest=?1),
                (SELECT operator_id FROM artifact_purge_tombstones WHERE artifact_digest=?1),
                (SELECT reason FROM artifact_purge_tombstones WHERE artifact_digest=?1),
                (SELECT purge_degraded_at FROM capture_pins WHERE capture_pin_id='pin')",
            [&handle.digest],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(
        facts,
        (1, 0, "operator-1".to_string(), "secret".to_string(), 42)
    );
    let commits_before: i64 = connection
        .query_row("SELECT COUNT(*) FROM commit_log", [], |row| row.get(0))
        .unwrap();
    drop(connection);
    let shard = object_path(root.path(), &handle.digest)
        .parent()
        .unwrap()
        .to_path_buf();
    fs::remove_dir(&shard).unwrap();
    let artifacts_before = tree_entries(&root.path().join("artifacts"));
    let replay = store
        .delete_artifact(delete_request(
            "purge-reissue",
            &handle.digest,
            ArtifactDeletionKind::Purge,
        ))
        .unwrap();
    assert!(replay.already_applied);
    assert_eq!(replay.commit_seq, result.commit_seq);
    assert!(!shard.exists());
    assert_eq!(
        tree_entries(&root.path().join("artifacts")),
        artifacts_before
    );
    assert_eq!(
        inspect(root.path())
            .query_row("SELECT COUNT(*) FROM commit_log", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        commits_before
    );
    let intent_log = fs::read_to_string(root.path().join("purge-intent.jsonl")).unwrap();
    assert!(intent_log.contains(&handle.digest));
    assert!(intent_log.contains("incident://secret-1"));
    assert!(!intent_log.contains("purge me"));
    let audit_payload: String = inspect(root.path())
        .query_row(
            "SELECT CAST(payload AS TEXT) FROM change_event
             WHERE commit_seq=?1 AND change_kind='artifact_deletion' LIMIT 1",
            [result.commit_seq],
            |row| row.get(0),
        )
        .unwrap();
    assert!(audit_payload.contains("\"operator_id\":\"operator-1\""));
    assert!(audit_payload.contains("\"target_locator\":\"incident://secret-1\""));
    assert!(audit_payload.contains("\"deleted_at\":42"));
}

#[test]
fn artifact_byte_length_agrees_with_read_artifact_on_liveness() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "length", b"eight by");
    assert_eq!(store.artifact_byte_length(&handle).unwrap(), Some(8));
    let unknown = kernel::ArtifactHandle {
        digest: handle.digest.clone(),
        evidence_id: "evidence-other".to_string(),
    };
    assert_eq!(store.artifact_byte_length(&unknown).unwrap(), None);
    assert_eq!(
        store.read_artifact(&unknown).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceUnavailable
    );
    // A tombstone with the evidence row still marked live is the state `read_artifact` defends against; the length lookup applies the same liveness rule.
    let connection = inspect(root.path());
    let commit_seq: i64 = connection
        .query_row("SELECT MAX(commit_seq) FROM commit_log", [], |row| {
            row.get(0)
        })
        .unwrap();
    connection
        .execute(
            "INSERT INTO artifact_purge_tombstones(artifact_digest,artifact_reference,operator_id,reason,purged_at,commit_seq)
             VALUES (?1,?2,'operator-1','secret',42,?3)",
            params![&handle.digest, format!("sha256:{}", handle.digest), commit_seq],
        )
        .unwrap();
    drop(connection);
    assert_eq!(
        store.read_artifact(&handle).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceUnavailable
    );
    assert_eq!(store.artifact_byte_length(&handle).unwrap(), None);
}

/// Only a damaged database holds a length below zero. It rejects an answer of 0, which a caller takes for a small
/// text, and one of no length, which a caller takes for a changed source. It asks over -1 and over the least length
/// that a row holds, which rejects a refusal of -1 alone. The 0 of an empty text stays a size, and the damaged row of
/// an ended capture is no reference, as every ended one: that rejects a length that is judged ahead of liveness.
#[test]
fn a_stored_length_below_zero_is_no_size() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "length", b"eight by");
    for below_zero in [-1, i64::MIN] {
        let edited = inspect(root.path()).execute(
            "UPDATE evidence_meta SET byte_length=?2 WHERE evidence_id=?1",
            params![&handle.evidence_id, below_zero],
        );
        assert_eq!(edited.unwrap(), 1);
        let kind = store
            .artifact_byte_length(&handle)
            .map_err(|error| error.kind());
        let unavailable = Err(ArtifactErrorKind::ReferenceUnavailable);
        assert_eq!(kind, unavailable, "a stored length of {below_zero}");
    }
    let empty = ingest(&store, "empty", b"");
    assert_eq!(store.artifact_byte_length(&empty).unwrap(), Some(0));
    let ended = store.commit(intent("ends"), |envelope| {
        envelope.retire_evidence("object-length")?;
        Ok(String::new())
    });
    ended.unwrap();
    assert_eq!(store.artifact_byte_length(&handle).unwrap(), None);
}

/// `has_live_evidence` ends at the first live capture of a digest, with an ended one on each side of the live ones in
/// the order of the read, which is that of their evidence ids. It rejects a read of the id of each live capture, and
/// one that judges by the first row or by the last alone. Over the ended captures alone it answers that none is live,
/// beside a live capture of other bytes: that rejects a read that does not ask for liveness, and one that names no
/// digest.
#[test]
fn a_look_under_live_evidence_costs_the_same_however_many_captures_hold_the_bytes() {
    let steps = |captures: usize| {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        ingest(&store, "elsewhere", b"another text");
        let mut digest = ingest(&store, "ended", b"one text").digest;
        ingest(&store, "past", b"one text");
        let retired = store.commit(intent("retire"), |envelope| {
            envelope.retire_evidence("object-ended")?;
            envelope.retire_evidence("object-past")?;
            Ok(String::new())
        });
        retired.unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let ended = store.preview(deadline, |preview| preview.has_live_evidence(&digest));
        assert!(!ended.unwrap().1);
        for index in 0..captures {
            digest = ingest(&store, &format!("held-{index}"), b"one text").digest;
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let read = store.preview(deadline, |preview| {
            assert_eq!(preview.live_evidence_of(&digest)?.len(), captures);
            preview.sqlite_steps_for_test(|envelope| envelope.has_live_evidence(&digest))
        });
        let (_, (steps, live)) = read.unwrap();
        assert!(live);
        steps
    };
    let (one, many) = (steps(1), steps(200));
    assert!(
        0 < one && many <= one + one / 4,
        "a look over 200 live captures took {many} SQLite steps; over 1, {one}"
    );
}

#[test]
fn purge_removes_actual_digest_temp_from_concurrent_dedup_ingest() {
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(KernelStore::open(root.path()).unwrap());
    seed_domain(&store);
    let payload = b"concurrent purge";
    let handle = ingest(&store, "concurrent-original", payload);
    let (name_tx, name_rx) = mpsc::sync_channel(1);
    let (resume_tx, resume_rx) = mpsc::sync_channel(1);
    let ingest_store = Arc::clone(&store);
    let ingest_thread = std::thread::spawn(move || {
        ingest_store.ingest_artifact_with_temp_hook_for_test(
            ingest_request("concurrent-dedup", payload),
            |name| {
                name_tx.send(name.to_string()).unwrap();
                resume_rx.recv().unwrap();
            },
        )
    });
    let temp_name = name_rx.recv().unwrap();
    assert!(temp_name.starts_with(&format!(".artifact-{}-", handle.digest)));
    let temp_path = root.path().join("artifacts/tmp").join(&temp_name);
    assert!(temp_path.exists());

    store
        .delete_artifact(delete_request(
            "purge-concurrent",
            &handle.digest,
            ArtifactDeletionKind::Purge,
        ))
        .unwrap();
    assert!(!temp_path.exists());
    resume_tx.send(()).unwrap();
    assert_eq!(
        ingest_thread.join().unwrap().unwrap_err().kind(),
        ArtifactErrorKind::ReAdmissionBlocked
    );
}

#[test]
fn purge_intent_failure_has_no_commit_and_commit_before_unlink_recovers_on_reopen() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "crash", b"crash window");
    let before: i64 = inspect(root.path())
        .query_row("SELECT COUNT(*) FROM commit_log", [], |row| row.get(0))
        .unwrap();
    let error = store
        .delete_artifact_with_fault_for_test(
            delete_request("intent-fail", &handle.digest, ArtifactDeletionKind::Purge),
            ArtifactDeletionFault::IntentAppend,
        )
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::PurgeIntent);
    assert!(!error.is_retriable());
    assert_eq!(
        inspect(root.path())
            .query_row("SELECT COUNT(*) FROM commit_log", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        before
    );
    assert_eq!(
        store
            .ingest_artifact(ingest_request("latched-after-intent", b"other"))
            .unwrap_err()
            .kind(),
        ArtifactErrorKind::IngestionFailClosed
    );
    drop(store);
    let store = KernelStore::open(root.path()).unwrap();

    let error = store
        .delete_artifact_with_fault_for_test(
            delete_request("after-commit", &handle.digest, ArtifactDeletionKind::Purge),
            ArtifactDeletionFault::AfterCommit,
        )
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::PurgeUnlinkPending);
    assert!(object_path(root.path(), &handle.digest).exists());
    let readmit = store.ingest_artifact(ArtifactIngestRequest {
        intent: intent("crash-readmit"),
        payload: b"crash window".to_vec(),
        evidence_id: "crash-readmit".to_string(),
        object_id: "crash-readmit-object".to_string(),
        object_kind: "evidence".to_string(),
        domain_id: "domain".to_string(),
        source_kind: "repository".to_string(),
        source_id: "crash-readmit".to_string(),
        source_revision: 1,
        media_type: "text/plain".to_string(),
        retention_class: "canonical".to_string(),
        retain_until: None,
        asserted_sensitivity: Sensitivity::Normal,
        provider_egress: ProviderEgress::RemoteAllowed,
        provenance: None,
    });
    assert_eq!(
        readmit.unwrap_err().kind(),
        ArtifactErrorKind::ReAdmissionBlocked
    );
    drop(store);
    let reopened = KernelStore::open(root.path()).unwrap();
    assert!(!object_path(root.path(), &handle.digest).exists());
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT COUNT(*) FROM artifact_pending_unlinks WHERE artifact_digest=?1",
                [&handle.digest],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
    drop(reopened);
}

#[test]
fn purge_storage_exhaustion_is_retriable_and_does_not_latch_ingestion() {
    for (suffix, fault) in [
        ("intent", ArtifactDeletionFault::IntentStorageExhausted),
        ("unlink", ArtifactDeletionFault::UnlinkStorageExhausted),
    ] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let handle = ingest(&store, &format!("capacity-{suffix}"), b"capacity");
        let error = store
            .delete_artifact_with_fault_for_test(
                delete_request(
                    &format!("purge-capacity-{suffix}"),
                    &handle.digest,
                    ArtifactDeletionKind::Purge,
                ),
                fault,
            )
            .unwrap_err();
        assert_eq!(error.kind(), ArtifactErrorKind::StorageExhausted);
        assert!(error.is_retriable());
        store
            .ingest_artifact(ingest_request(
                &format!("healthy-after-{suffix}"),
                suffix.as_bytes(),
            ))
            .unwrap();
    }
}

#[test]
fn non_capacity_purge_unlink_failure_latches_ingestion_and_keeps_pending_work() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "unlink-failure", b"unlink failure");
    let error = store
        .delete_artifact_with_fault_for_test(
            delete_request(
                "purge-unlink-failure",
                &handle.digest,
                ArtifactDeletionKind::Purge,
            ),
            ArtifactDeletionFault::Unlink,
        )
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::PurgeUnlinkPending);
    assert!(error.is_retriable());
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT COUNT(*) FROM artifact_pending_unlinks WHERE artifact_digest=?1",
                [&handle.digest],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        1
    );
    assert_eq!(
        store
            .ingest_artifact(ingest_request("latched-after-unlink", b"other"))
            .unwrap_err()
            .kind(),
        ArtifactErrorKind::IngestionFailClosed
    );
}

#[test]
fn purge_unreferenced_present_object_works() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let bytes = b"orphan purge";
    let digest = format!("{:x}", Sha256::digest(bytes));
    let path = object_path(root.path(), &digest);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::set_permissions(path.parent().unwrap(), fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(&path, bytes).unwrap();

    let result = store
        .delete_artifact(delete_request(
            "purge-orphan",
            &digest,
            ArtifactDeletionKind::Purge,
        ))
        .unwrap();
    assert!(result.affected_object_ids.is_empty());
    assert!(!path.exists());
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT COUNT(*) FROM artifact_purge_tombstones WHERE artifact_digest=?1",
                [&digest],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        1
    );
}

#[test]
fn purge_reissue_after_simulated_restore_recreates_control_facts_and_effects() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "restore", b"restored secret");
    let first = store
        .delete_artifact(delete_request(
            "purge-restore-first",
            &handle.digest,
            ArtifactDeletionKind::Purge,
        ))
        .unwrap();
    let connection = inspect(root.path());
    connection
        .execute_batch(
            "DROP TRIGGER artifact_purge_tombstones_no_delete;
             DROP TRIGGER artifact_purge_tombstones_no_update;",
        )
        .unwrap();
    connection
        .execute(
            "DELETE FROM artifact_purge_tombstones WHERE artifact_digest=?1",
            [&handle.digest],
        )
        .unwrap();
    drop(connection);
    let path = object_path(root.path(), &handle.digest);
    fs::write(&path, b"restored secret").unwrap();

    let second = store
        .delete_artifact(delete_request(
            "purge-restore-second",
            &handle.digest,
            ArtifactDeletionKind::Purge,
        ))
        .unwrap();
    assert!(!second.already_applied);
    assert!(second.commit_seq > first.commit_seq);
    assert!(!path.exists());
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT COUNT(*) FROM artifact_purge_tombstones WHERE artifact_digest=?1",
                [&handle.digest],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        1
    );
}

#[test]
fn abandoning_a_consumer_clears_every_barrier_it_blocks() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let first = ingest(&store, "multi-one", b"multi-one");
    let second = ingest(&store, "multi-two", b"multi-two");
    store
        .commit(intent("register-multi"), |envelope| {
            envelope.register_outbox_consumer("search", 1)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let first_deletion = store
        .delete_artifact(delete_request(
            "multi-one",
            &first.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    let second_deletion = store
        .delete_artifact(delete_request(
            "multi-two",
            &second.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    for barrier in [&first_deletion.barrier_id, &second_deletion.barrier_id] {
        assert!(!store.deletion_barrier(barrier).unwrap().cleared);
    }

    store
        .commit(intent("abandon-multi"), |envelope| {
            envelope.abandon_outbox_consumer(
                "search",
                ConsumerAbandonment {
                    operator_id: "operator-1".to_string(),
                    reason: "retired".to_string(),
                    abandoned_at: 20,
                    barrier_id: None,
                },
            )?;
            Ok("abandoned".to_string())
        })
        .unwrap();

    for barrier in [&first_deletion.barrier_id, &second_deletion.barrier_id] {
        let status = store.deletion_barrier(barrier).unwrap();
        assert!(status.cleared, "barrier {barrier} stayed blocked");
        assert!(status.completed_at.is_some());
        assert_eq!(status.consumers.len(), 1);
        assert_eq!(
            status.consumers[0].abandoned_by.as_deref(),
            Some("operator-1")
        );
    }
}

#[test]
fn abandonment_does_not_satisfy_a_later_deletion_of_the_same_digest() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "generation", b"generation");
    store
        .commit(intent("register-generation"), |envelope| {
            envelope.register_outbox_consumer("search", 1)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let first = store
        .delete_artifact(delete_request(
            "generation-one",
            &handle.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    store
        .commit(intent("abandon-generation"), |envelope| {
            envelope.abandon_outbox_consumer(
                "search",
                ConsumerAbandonment {
                    operator_id: "operator-1".to_string(),
                    reason: "retired".to_string(),
                    abandoned_at: 9,
                    barrier_id: Some(first.barrier_id.clone()),
                },
            )?;
            Ok("abandoned".to_string())
        })
        .unwrap();
    assert!(store.deletion_barrier(&first.barrier_id).unwrap().cleared);

    let readmitted = ingest(&store, "generation-again", b"generation");
    assert_eq!(readmitted.digest, handle.digest);
    store
        .commit(intent("register-generation-again"), |envelope| {
            envelope.register_outbox_consumer("search", 10)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let second = store
        .delete_artifact(delete_request(
            "generation-two",
            &handle.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();

    let status = store.deletion_barrier(&second.barrier_id).unwrap();
    assert!(
        !status.cleared,
        "an abandonment recorded for an earlier deletion cleared a later one"
    );
    assert_eq!(status.consumers.len(), 1);
    assert_eq!(status.consumers[0].abandoned_by, None);
    assert!(!status.consumers[0].satisfied);

    store
        .acknowledge_outbox("search", second.commit_seq, 12)
        .unwrap();
    assert!(store.deletion_barrier(&second.barrier_id).unwrap().cleared);
}

#[test]
fn purge_audit_fields_are_redacted_in_every_durable_sink_and_recorded_in_the_ledger() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "redact-purge", b"redact-purge");
    let secret = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678";
    let mut request = delete_request("redact", &handle.digest, ArtifactDeletionKind::Purge);
    request.operator_id = Some(format!("operator {secret}"));
    request.target_locator = Some(format!("incident://{secret}"));
    request.reason = Some(format!("leaked {secret}"));

    store.delete_artifact(request).unwrap();

    let intent_log = fs::read_to_string(root.path().join("purge-intent.jsonl")).unwrap();
    assert!(
        !intent_log.contains(secret),
        "purge intent log retained the raw credential"
    );
    assert!(intent_log.contains(&handle.digest));

    let connection = inspect(root.path());
    let (operator_id, reason): (String, String) = connection
        .query_row(
            "SELECT operator_id,reason FROM artifact_purge_tombstones WHERE artifact_digest=?1",
            [&handle.digest],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert!(
        !operator_id.contains(secret),
        "tombstone kept the credential"
    );
    assert!(!reason.contains(secret), "tombstone kept the credential");

    let audits: Vec<Option<Vec<u8>>> = connection
        .prepare("SELECT payload FROM change_event UNION ALL SELECT payload FROM outbox")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    for payload in audits.into_iter().flatten() {
        assert!(
            !String::from_utf8_lossy(&payload).contains(secret),
            "a change's payload retained the raw credential"
        );
    }
    let told = "SELECT COUNT(*) FROM change_event e JOIN outbox o USING(commit_seq,ordinal)
                WHERE e.change_kind='artifact_deletion' AND e.payload=o.payload
                  AND CAST(e.payload AS TEXT) ->> '$.audit.operator_id'=?1";
    let told = connection.query_row(told, [&operator_id], |row| row.get(0));
    assert_eq!(told, Ok(4), "the log tells each target of the purge");

    let recorded: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM durable_text_redactions WHERE field_name IN
             ('operator_id','target_locator','reason')",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(
        recorded > 0,
        "redacted purge audit text left no ledger rows"
    );
}

#[test]
fn a_replayed_deletion_reports_the_generation_it_committed() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "replay", b"replay");
    let request = delete_request("replay", &handle.digest, ArtifactDeletionKind::Delete);
    let first = store.delete_artifact(request.clone()).unwrap();
    assert!(!first.already_applied);
    assert_eq!(first.affected_object_ids, vec!["object-replay".to_string()]);

    // A fresh reference for the same digest is live and was never invalidated.
    let readmitted = ingest(&store, "replay-again", b"replay");
    assert_eq!(readmitted.digest, handle.digest);

    let replayed = store.delete_artifact(request).unwrap();

    assert!(replayed.already_applied);
    assert_eq!(replayed.commit_seq, first.commit_seq);
    assert_eq!(replayed.barrier_id, first.barrier_id);
    assert_eq!(
        replayed.affected_object_ids, first.affected_object_ids,
        "a replay reported objects the original deletion never invalidated"
    );
    assert!(
        !replayed
            .affected_object_ids
            .contains(&"object-replay-again".to_string())
    );
    assert!(
        inspect(root.path())
            .query_row(
                "SELECT invalidated_commit_seq IS NULL FROM evidence_meta WHERE object_id=?1",
                ["object-replay-again"],
                |row| row.get::<_, bool>(0),
            )
            .unwrap(),
        "the re-admitted reference should still be live"
    );
}

#[test]
fn deregistering_a_caught_up_consumer_clears_its_barrier_and_keeps_its_acknowledgement() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "ack-audit", b"ack-audit");
    store
        .commit(intent("register-ack-audit"), |envelope| {
            envelope.register_outbox_consumer("search", 1)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let deletion = store
        .delete_artifact(delete_request(
            "ack-audit",
            &handle.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    assert!(
        !store
            .deletion_barrier(&deletion.barrier_id)
            .unwrap()
            .cleared
    );
    store
        .acknowledge_outbox("search", deletion.commit_seq, 5)
        .unwrap();
    store
        .commit(intent("deregister-ack-audit"), |envelope| {
            envelope.deregister_outbox_consumer("search", 6)?;
            Ok("deregistered".to_string())
        })
        .unwrap();

    let status = store.deletion_barrier(&deletion.barrier_id).unwrap();
    assert!(status.cleared);
    assert!(status.completed_at.is_some());
    assert_eq!(status.consumers.len(), 1);
    assert!(
        status.consumers[0].satisfied,
        "a cleared barrier reported its acknowledged consumer as unsatisfied"
    );
    assert!(status.consumers[0].checkpoint_commit_seq.is_some());
}

#[test]
fn a_conflicting_operation_key_is_rejected_on_the_idempotent_deletion_short_circuit() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "short-circuit", b"short-circuit");
    let request = delete_request(
        "short-circuit",
        &handle.digest,
        ArtifactDeletionKind::Delete,
    );
    assert!(
        !store
            .delete_artifact(request.clone())
            .unwrap()
            .already_applied
    );

    // The artifact now has no live references, so a replay takes the idempotent
    // short-circuit rather than reaching `commit_with_writer`.
    let mut replay = request.clone();
    assert!(
        store
            .delete_artifact(replay.clone())
            .unwrap()
            .already_applied
    );

    replay.intent.request_digest = format!("{:x}", Sha256::digest(b"a different request"));
    assert_eq!(
        store.delete_artifact(replay).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceCommit,
        "a reused operation key with a different digest was accepted as an idempotent replay"
    );
}

#[test]
fn a_conflicting_operation_key_leaves_no_durable_purge_record() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let first = ingest(&store, "conflict-one", b"conflict-one");
    let second = ingest(&store, "conflict-two", b"conflict-two");
    store
        .delete_artifact(delete_request(
            "conflict",
            &first.digest,
            ArtifactDeletionKind::Purge,
        ))
        .unwrap();

    // Same producer and operation key, different request digest.
    let mut reused = delete_request("conflict", &second.digest, ArtifactDeletionKind::Purge);
    reused.intent.request_digest = format!("{:x}", Sha256::digest(b"a different request"));
    assert_eq!(
        store.delete_artifact(reused).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceCommit
    );

    let log = fs::read_to_string(root.path().join("purge-intent.jsonl")).unwrap();
    assert!(
        !log.contains(&second.digest),
        "a rejected purge left a durable intent record"
    );
    assert!(object_path(root.path(), &second.digest).exists());
}

#[test]
fn a_caller_cannot_seat_a_deletion_receipt_ahead_of_the_deletion() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let first = ingest(&store, "seated-1", b"seated");
    store
        .delete_artifact(delete_request(
            "seated-first",
            &first.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    // The digest is referenced again while its barrier from the first delete is
    // still open, which is what a forged receipt would have to name.
    let second = ingest(&store, "seated-2", b"seated");
    assert_eq!(second.digest, first.digest);
    let barrier_id: String = inspect(root.path())
        .query_row(
            "SELECT barrier_id FROM deletion_backfill_barriers
             WHERE artifact_digest=?1 AND completed_at IS NULL",
            [&first.digest],
            |row| row.get(0),
        )
        .unwrap();

    // Through the public commit API, a caller seats a receipt under the exact
    // producer, key, and request digest the coming deletion will use, whose
    // result reads as a completed deletion of this digest.
    let request = delete_request("seated-second", &first.digest, ArtifactDeletionKind::Delete);
    let forged = serde_json::json!({
        "digest": first.digest,
        "barrier_id": barrier_id,
        "kind": "delete",
        "affected_object_ids": [],
        "applied_commit_seq": null,
    })
    .to_string();
    store
        .commit(request.intent.clone(), |_| Ok(forged.clone()))
        .unwrap();

    let result = store.delete_artifact(request).unwrap();
    assert!(
        !result.already_applied,
        "the forged receipt was replayed in place of the deletion"
    );
    assert!(
        result
            .affected_object_ids
            .contains(&"object-seated-2".to_string()),
        "{:?}",
        result.affected_object_ids
    );
    let live: i64 = inspect(root.path())
        .query_row(
            "SELECT COUNT(*) FROM evidence_meta
             WHERE artifact_digest=?1 AND invalidated_commit_seq IS NULL",
            [&first.digest],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(live, 0, "the re-ingested reference survived the deletion");
}

#[test]
fn a_foreign_receipt_replay_never_unlinks_the_artifact() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "foreign", b"foreign");
    let request = delete_request("foreign", &handle.digest, ArtifactDeletionKind::Purge);

    // A receipt under the store's own key for this intent that does not describe
    // a deletion. Only the store commits under the reserved producer, so this
    // stands in for a corrupted or foreign store, not for anything a caller can do.
    let connection = inspect(root.path());
    let commit_seq: i64 = connection
        .query_row("SELECT MAX(commit_seq) FROM commit_log", [], |row| {
            row.get(0)
        })
        .unwrap();
    connection
        .execute(
            "INSERT INTO operation_receipts(
                 receipt_id,producer,operation_key,request_digest,commit_seq,result_payload,created_at
             ) VALUES ('foreign-receipt',?1,?2,?3,?4,CAST('unrelated-result' AS BLOB),1)",
            params![
                derived_deletion_producer(),
                derived_deletion_key(&request.intent),
                request.intent.request_digest,
                commit_seq
            ],
        )
        .unwrap();
    drop(connection);

    assert_eq!(
        store.delete_artifact(request).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceCommit
    );

    assert!(
        object_path(root.path(), &handle.digest).exists(),
        "a foreign receipt replay unlinked the artifact"
    );
    let connection = inspect(root.path());
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM artifact_purge_tombstones WHERE artifact_digest=?1",
                [&handle.digest],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
    assert!(
        connection
            .query_row(
                "SELECT invalidated_commit_seq IS NULL FROM evidence_meta WHERE artifact_digest=?1",
                [&handle.digest],
                |row| row.get::<_, bool>(0),
            )
            .unwrap()
    );
}

#[test]
fn a_delete_receipt_cannot_authorize_a_purge_unlink() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "kind-bind", b"kind-bind");
    let delete = delete_request("kind-bind", &handle.digest, ArtifactDeletionKind::Delete);
    store.delete_artifact(delete.clone()).unwrap();

    // Same digest becomes live again.
    let readmitted = ingest(&store, "kind-bind-again", b"kind-bind");
    assert_eq!(readmitted.digest, handle.digest);
    assert!(object_path(root.path(), &handle.digest).exists());

    // Purge reusing the Delete operation's intent: the barrier id is digest-derived
    // and therefore identical, so only the kind distinguishes them.
    let mut purge = delete.clone();
    purge.kind = ArtifactDeletionKind::Purge;
    purge.operator_id = Some("operator-1".to_string());
    purge.target_locator = Some("incident://secret-1".to_string());
    purge.reason = Some("secret".to_string());

    assert_eq!(
        store.delete_artifact(purge).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceCommit
    );

    assert!(
        object_path(root.path(), &handle.digest).exists(),
        "a Delete receipt authorized a Purge unlink"
    );
    let connection = inspect(root.path());
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM artifact_purge_tombstones WHERE artifact_digest=?1",
                [&handle.digest],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
    assert!(
        connection
            .query_row(
                "SELECT invalidated_commit_seq IS NULL FROM evidence_meta WHERE object_id=?1",
                ["object-kind-bind-again"],
                |row| row.get::<_, bool>(0),
            )
            .unwrap()
    );
}

#[test]
fn abandoning_two_colliding_consumer_ids_in_one_commit_succeeds() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "collide", b"collide");
    let barrier_consumer = "x";
    store
        .commit(intent("register-collide"), |envelope| {
            envelope.register_outbox_consumer(barrier_consumer, 1)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let deletion = store
        .delete_artifact(delete_request(
            "collide",
            &handle.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    // A consumer whose id is the delimiter-join of the first consumer and the barrier.
    let colliding = format!("{barrier_consumer}:{}", deletion.barrier_id);
    store
        .commit(intent("register-colliding"), |envelope| {
            envelope.register_outbox_consumer(&colliding, 1)?;
            Ok("registered".to_string())
        })
        .unwrap();

    store
        .commit(intent("abandon-both"), |envelope| {
            for id in [barrier_consumer, colliding.as_str()] {
                envelope.abandon_outbox_consumer(
                    id,
                    ConsumerAbandonment {
                        operator_id: "operator-1".to_string(),
                        reason: "retired".to_string(),
                        abandoned_at: 20,
                        barrier_id: None,
                    },
                )?;
            }
            Ok("abandoned".to_string())
        })
        .unwrap();

    assert!(
        store
            .deletion_barrier(&deletion.barrier_id)
            .unwrap()
            .cleared
    );
}

#[test]
fn purging_after_a_completed_delete_barrier_mints_a_new_barrier() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "purge-after-clear", b"purge-after-clear");
    store
        .commit(intent("register-search"), |envelope| {
            envelope.register_outbox_consumer("search", 1)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let deletion = store
        .delete_artifact(delete_request(
            "soft-delete",
            &handle.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    store
        .acknowledge_outbox("search", deletion.commit_seq, 5)
        .unwrap();
    assert!(
        store
            .deletion_barrier(&deletion.barrier_id)
            .unwrap()
            .cleared,
        "the soft deletion barrier must complete before the purge"
    );

    // The digest is never re-ingested, so the purge sees no live objects and the
    // only barrier for the digest is the completed one.
    let purge = store
        .delete_artifact(delete_request(
            "hard-purge",
            &handle.digest,
            ArtifactDeletionKind::Purge,
        ))
        .unwrap();

    assert_ne!(
        purge.barrier_id, deletion.barrier_id,
        "a purge must not reuse the completed barrier's primary key"
    );
    assert!(
        !object_path(root.path(), &handle.digest).exists(),
        "the purge committed its intent but left the artifact bytes in place"
    );
}

#[test]
fn every_invalid_purge_request_is_refused_before_its_intent_is_durable() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    // An accepted purge first proves the log records digests at all, so the
    // unchanged log asserted below is a refusal rather than an unread log.
    let accepted = ingest(&store, "good-intent", b"good-intent");
    store
        .delete_artifact(delete_request(
            "good-intent",
            &accepted.digest,
            ArtifactDeletionKind::Purge,
        ))
        .unwrap();
    let handle = ingest(&store, "identity-gate", b"identity-gate");
    let log = root.path().join("purge-intent.jsonl");
    let before = fs::read_to_string(&log).expect("purge intent log is readable");
    assert!(
        before.contains(&accepted.digest),
        "an accepted purge is recorded as a durable intent"
    );

    for mutate in [
        (|request: &mut ArtifactDeletionRequest| request.intent.producer = String::new())
            as fn(&mut ArtifactDeletionRequest),
        |request: &mut ArtifactDeletionRequest| request.intent.operation_key = String::new(),
        |request: &mut ArtifactDeletionRequest| {
            request.intent.producer =
                "producer sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678".to_string();
        },
        |request: &mut ArtifactDeletionRequest| {
            request.intent.operation_key =
                "key sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678".to_string();
        },
        |request: &mut ArtifactDeletionRequest| {
            request.intent.request_digest = "not-a-digest".to_string();
        },
        |request: &mut ArtifactDeletionRequest| {
            request.identity = ArtifactDeletionIdentity::EvidenceId("e".repeat(4096));
        },
    ] {
        let mut request =
            delete_request("identity-gate", &handle.digest, ArtifactDeletionKind::Purge);
        mutate(&mut request);
        assert_eq!(
            store.delete_artifact(request).unwrap_err().kind(),
            ArtifactErrorKind::InvalidInput
        );
        assert_eq!(
            fs::read_to_string(&log).expect("purge intent log is readable"),
            before,
            "a rejected purge left a durable intent behind"
        );
    }

    assert!(object_path(root.path(), &handle.digest).exists());
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT COUNT(*) FROM artifact_purge_tombstones WHERE artifact_digest=?1",
                [&handle.digest],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
}

#[test]
fn a_purge_retires_an_expired_live_reservation() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "stranded", b"stranded");

    // A crash between the replayed-classification commit and the best-effort
    // release leaves a `Live` reservation whose lease has since expired.
    inspect(root.path())
        .execute(
            "INSERT INTO artifact_ingestion_reservations(
                 reservation_id,artifact_digest,artifact_reference,state,writer_epoch,
                 created_at,heartbeat_at,lease_expires_at
             ) VALUES ('stranded-reservation',?1,?2,'Live',1,1,1,2)",
            rusqlite::params![
                handle.digest,
                format!("objects/{}/{}", &handle.digest[..2], &handle.digest[2..])
            ],
        )
        .unwrap();

    let purge = store
        .delete_artifact(delete_request(
            "stranded",
            &handle.digest,
            ArtifactDeletionKind::Purge,
        ))
        .unwrap();

    assert_eq!(purge.digest, handle.digest);
    assert!(
        !object_path(root.path(), &handle.digest).exists(),
        "the stranded reservation blocked the purge tombstone"
    );
}

#[test]
fn a_receipt_for_another_artifact_is_rejected_on_the_idempotent_deletion_short_circuit() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let first = ingest(&store, "bind-one", b"bind-one");
    let second = ingest(&store, "bind-two", b"bind-two");
    let first_request = delete_request("bind", &first.digest, ArtifactDeletionKind::Delete);
    store.delete_artifact(first_request.clone()).unwrap();
    store
        .delete_artifact(delete_request(
            "bind-second",
            &second.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();

    // Same producer, operation key, and request digest as the first deletion,
    // aimed at an artifact that a different operation already deleted. The
    // target has no live references, so this reaches the short-circuit.
    let mut foreign = first_request.clone();
    foreign.identity = ArtifactDeletionIdentity::Digest(second.digest.clone());
    assert_eq!(
        store.delete_artifact(foreign).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceCommit,
        "a receipt bound to another artifact's barrier replayed as this deletion"
    );

    // The same intent as a Purge is a different deletion kind under the same barrier.
    let mut wrong_kind = first_request.clone();
    wrong_kind.kind = ArtifactDeletionKind::Purge;
    wrong_kind.operator_id = Some("operator-1".to_string());
    wrong_kind.target_locator = Some("incident://secret-1".to_string());
    wrong_kind.reason = Some("secret".to_string());
    assert_eq!(
        store.delete_artifact(wrong_kind).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceCommit,
        "a Delete receipt replayed as a Purge on the short-circuit"
    );
    assert!(object_path(root.path(), &first.digest).exists());

    // The genuine replay still short-circuits and reports its own deletion.
    let replayed = store.delete_artifact(first_request).unwrap();
    assert!(replayed.already_applied);
    assert_eq!(replayed.digest, first.digest);
}

#[test]
fn a_short_circuited_replay_reports_the_outcome_its_own_receipt_committed() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "cycle", b"cycle");
    let first_request = delete_request("cycle-first", &handle.digest, ArtifactDeletionKind::Delete);
    let first = store.delete_artifact(first_request.clone()).unwrap();
    assert_eq!(first.affected_object_ids, vec!["object-cycle".to_string()]);

    // A second deletion cycle under the same digest: the open barrier is reused
    // and its commit sequence advances past the first deletion's.
    let readmitted = ingest(&store, "cycle-again", b"cycle");
    assert_eq!(readmitted.digest, handle.digest);
    let second = store
        .delete_artifact(delete_request(
            "cycle-second",
            &handle.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();
    assert!(second.commit_seq > first.commit_seq);
    assert_eq!(second.barrier_id, first.barrier_id);
    assert!(
        second
            .affected_object_ids
            .contains(&"object-cycle-again".to_string())
    );

    // No live references remain, so the first intent takes the short-circuit.
    let replayed = store.delete_artifact(first_request).unwrap();
    assert!(replayed.already_applied);
    assert_eq!(
        replayed.commit_seq, first.commit_seq,
        "a replay reported a later deletion's commit sequence"
    );
    assert_eq!(
        replayed.affected_object_ids, first.affected_object_ids,
        "a replay reported objects the first deletion never invalidated"
    );
    assert_eq!(replayed.barrier_id, first.barrier_id);
    assert_eq!(replayed.digest, handle.digest);
}

#[test]
fn a_secret_bearing_evidence_selector_cannot_reach_a_placeholder_named_artifact() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    // An artifact whose evidence id is the literal placeholder a redacted
    // Anthropic key collapses to.
    let mut placeholder = ingest_request("placeholder", b"placeholder payload");
    placeholder.evidence_id = "evidence-<ANTHROPIC_API_KEY_REDACTED>".to_string();
    let handle = store.ingest_artifact(placeholder).unwrap();
    assert!(object_path(root.path(), &handle.digest).exists());

    let secret = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678";
    let mut purge = delete_request("by-secret", &handle.digest, ArtifactDeletionKind::Purge);
    purge.identity = ArtifactDeletionIdentity::EvidenceId(format!("evidence-{secret}"));
    assert_eq!(
        store.delete_artifact(purge).unwrap_err().kind(),
        ArtifactErrorKind::InvalidInput,
        "a redacted selector reached the placeholder-named artifact"
    );
    assert!(object_path(root.path(), &handle.digest).exists());
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT COUNT(*) FROM artifact_purge_tombstones WHERE artifact_digest=?1",
                [&handle.digest],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
    assert_eq!(
        store.read_artifact(&handle).unwrap(),
        b"placeholder payload"
    );
}

#[test]
fn a_retried_noop_delete_does_not_invalidate_references_ingested_since() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = ingest(&store, "first", b"retried noop");
    let first = store
        .delete_artifact(delete_request(
            "delete-first",
            &handle.digest,
            ArtifactDeletionKind::Delete,
        ))
        .unwrap();

    // A second request under its own key finds nothing left to delete. Its
    // response is lost, so the caller will retry it verbatim.
    let noop_request = delete_request("delete-noop", &handle.digest, ArtifactDeletionKind::Delete);
    let noop = store.delete_artifact(noop_request.clone()).unwrap();
    assert!(noop.already_applied);
    assert_eq!(noop.commit_seq, first.commit_seq);
    assert_eq!(noop.barrier_id, first.barrier_id);

    // The bytes come back under a fresh reference before the retry arrives.
    let readmitted = ingest(&store, "second", b"retried noop");
    assert_eq!(readmitted.digest, handle.digest);

    let retried = store.delete_artifact(noop_request).unwrap();
    assert_eq!(
        retried, noop,
        "the retry must report what the request observed"
    );
    assert!(
        inspect(root.path())
            .query_row(
                "SELECT invalidated_commit_seq IS NULL FROM evidence_meta WHERE object_id=?1",
                ["object-second"],
                |row| row.get::<_, bool>(0),
            )
            .unwrap(),
        "a retried no-op deleted a reference that did not exist when it first succeeded"
    );
    assert_eq!(store.read_artifact(&readmitted).unwrap(), b"retried noop");
}
