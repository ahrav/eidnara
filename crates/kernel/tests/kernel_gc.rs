//! Integration coverage for artifact reclamation, retention, and crash recovery.
//!
//! Fixture timestamps are integer milliseconds. Tests exercise writer fencing,
//! capture-pin grace, reservation expiry, capacity recovery, and per-candidate
//! failure isolation against temporary stores.

#![cfg(feature = "test-support")]

use std::fs::{self, File, FileTimes};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::{Duration, UNIX_EPOCH};

use kernel::{
    ArtifactErrorKind, ArtifactGcFault, ArtifactIngestRequest, CommitIntent, DomainSpec,
    KernelError, KernelStore, ProviderEgress, RepositoryProvenance, Sensitivity,
};
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

mod source_fixture;

const HOUR_MS: i64 = 60 * 60 * 1_000;
const DAY_MS: i64 = 24 * HOUR_MS;

fn intent(key: &str, payload: &[u8]) -> CommitIntent {
    CommitIntent {
        producer: "kernel-gc-test".to_string(),
        operation_key: key.to_string(),
        request_digest: format!("{:x}", Sha256::digest(payload)),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn seed_domain(store: &KernelStore) {
    store
        .commit(intent("domain", b"domain"), |envelope| {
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

fn request(key: &str, payload: &[u8]) -> ArtifactIngestRequest {
    ArtifactIngestRequest {
        intent: intent(key, payload),
        payload: payload.to_vec(),
        evidence_id: format!("evidence-{key}"),
        object_id: format!("evidence-object-{key}"),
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

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap()
}

fn object_path(root: &std::path::Path, digest: &str) -> std::path::PathBuf {
    root.join("artifacts/objects")
        .join(&digest[..2])
        .join(&digest[2..])
}

fn write_object(root: &std::path::Path, digest: &str, bytes: &[u8]) {
    let path = object_path(root, digest);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::set_permissions(path.parent().unwrap(), fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(path, bytes).unwrap();
}

fn invalidate(root: &std::path::Path, evidence_id: &str, recorded_at: i64) {
    let connection = Connection::open(root.join("kernel.sqlite")).unwrap();
    let next: i64 = connection
        .query_row(
            "SELECT COALESCE(MAX(commit_seq),0)+1 FROM commit_log",
            [],
            |row| row.get(0),
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO commit_log(commit_seq,transaction_id,writer_epoch,producer,operation_key,request_digest,recorded_at,actor,cause)
             VALUES (?1,?2,1,'test',?2,?3,?4,'test','invalidate')",
            params![next, format!("invalidate-{evidence_id}"), "a".repeat(64), recorded_at],
        )
        .unwrap();
    connection
        .execute(
            "UPDATE evidence_meta SET invalidated_commit_seq=?1 WHERE evidence_id=?2",
            params![next, evidence_id],
        )
        .unwrap();
}

#[test]
fn referenced_and_recently_invalidated_artifacts_survive() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let referenced = store
        .ingest_artifact(request("referenced", b"referenced"))
        .unwrap();
    let recent = store.ingest_artifact(request("recent", b"recent")).unwrap();
    invalidate(root.path(), &recent.evidence_id, 0);

    let result = store.run_staging_maintenance(13 * DAY_MS).unwrap();

    assert_eq!(result.artifact_gc.reclaimed_objects, 0);
    assert!(object_path(root.path(), &referenced.digest).exists());
    assert!(object_path(root.path(), &recent.digest).exists());
}

#[test]
fn invalidated_artifact_reclaims_after_grace_but_backward_clock_keeps_it() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store.ingest_artifact(request("old", b"old")).unwrap();
    invalidate(root.path(), &handle.evidence_id, DAY_MS);

    assert_eq!(
        store
            .run_staging_maintenance(DAY_MS - 1)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        0
    );
    assert_eq!(
        store
            .run_staging_maintenance(16 * DAY_MS)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        1
    );
    assert!(!object_path(root.path(), &handle.digest).exists());
}

#[test]
fn retain_until_is_an_absolute_floor_not_an_extra_grace_start() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let mut retained = request("retain-until", b"retained");
    retained.retain_until = Some(20 * DAY_MS);
    let handle = store.ingest_artifact(retained).unwrap();
    invalidate(root.path(), &handle.evidence_id, 0);

    assert_eq!(
        store
            .run_staging_maintenance(20 * DAY_MS - 1)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        0
    );
    assert_eq!(
        store
            .run_staging_maintenance(20 * DAY_MS)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        1
    );
}

#[test]
fn overflowing_grace_deadline_keeps_artifact() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(request("overflow", b"overflow"))
        .unwrap();
    invalidate(root.path(), &handle.evidence_id, i64::MAX - 1);

    assert_eq!(
        store
            .run_staging_maintenance(i64::MAX)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        0
    );
    assert!(object_path(root.path(), &handle.digest).exists());
}

#[test]
fn active_capture_pin_and_pin_release_grace_protect_artifact() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store.ingest_artifact(request("pinned", b"pinned")).unwrap();
    invalidate(root.path(), &handle.evidence_id, 0);
    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    let commit_seq: i64 = connection
        .query_row("SELECT MAX(commit_seq) FROM commit_log", [], |row| {
            row.get(0)
        })
        .unwrap();
    connection
        .execute(
            "INSERT INTO capture_pins(capture_pin_id,pin_kind,owner_id,commit_seq,lease_epoch,writer_epoch,created_at,expires_at)
             VALUES ('pin','backup','test',?1,?2,?2,0,?3)",
            params![commit_seq, i64::try_from(store.lease_epoch()).unwrap(), 30 * DAY_MS],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO capture_pin_refs(capture_pin_id,evidence_id,expires_at) VALUES ('pin',?1,?2)",
            params![handle.evidence_id, 30 * DAY_MS],
        )
        .unwrap();
    drop(connection);

    assert_eq!(
        store
            .run_staging_maintenance(20 * DAY_MS)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        0
    );
    store.release_capture_pin("pin", 20 * DAY_MS).unwrap();
    assert_eq!(
        store
            .run_staging_maintenance(33 * DAY_MS)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        0
    );
    assert_eq!(
        store
            .run_staging_maintenance(35 * DAY_MS)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        1
    );
    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM capture_pins WHERE capture_pin_id='pin'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        1
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM capture_pin_refs WHERE capture_pin_id='pin'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
}

#[test]
fn maintenance_preserves_only_the_grace_remaining_after_pin_expiry() {
    for (first_sweep_days, reclaimed_first) in [(5, 0), (20, 1)] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let handle = store.ingest_artifact(request("reaped", b"reaped")).unwrap();
        invalidate(root.path(), &handle.evidence_id, 0);
        let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
        let commit_seq: i64 = connection
            .query_row("SELECT MAX(commit_seq) FROM commit_log", [], |row| {
                row.get(0)
            })
            .unwrap();
        connection
        .execute(
            "INSERT INTO capture_pins(capture_pin_id,pin_kind,owner_id,commit_seq,lease_epoch,writer_epoch,created_at,expires_at)
             VALUES ('stale-pin','backup','test',?1,?2,?2,0,1)",
            params![commit_seq, i64::try_from(store.lease_epoch()).unwrap()],
        )
        .unwrap();
        connection
            .execute(
                "INSERT INTO capture_pin_refs(capture_pin_id,evidence_id,expires_at)
             VALUES ('stale-pin',?1,1)",
                [&handle.evidence_id],
            )
            .unwrap();
        drop(connection);

        assert_eq!(
            store
                .run_staging_maintenance(first_sweep_days * DAY_MS)
                .unwrap()
                .artifact_gc
                .reclaimed_objects,
            reclaimed_first
        );
        assert_eq!(
            object_path(root.path(), &handle.digest).exists(),
            reclaimed_first == 0
        );
        assert_eq!(
            store
                .run_staging_maintenance(35 * DAY_MS)
                .unwrap()
                .artifact_gc
                .reclaimed_objects,
            1 - reclaimed_first
        );
    }
}

#[test]
fn reservation_honors_stored_and_renewed_lease_expiry() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let payload = b"reserved";
    let digest = format!("{:x}", Sha256::digest(payload));
    write_object(root.path(), &digest, payload);
    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    connection.execute(
        "INSERT INTO artifact_ingestion_reservations(reservation_id,artifact_digest,artifact_reference,state,writer_epoch,created_at,heartbeat_at,lease_expires_at)
         VALUES ('reservation',?1,?2,'Live',?3,0,0,?4)",
        params![digest, format!("objects/{}/{}", &digest[..2], &digest[2..]), i64::try_from(store.lease_epoch()).unwrap(), HOUR_MS],
    ).unwrap();
    drop(connection);

    assert_eq!(
        store
            .run_staging_maintenance(59 * 60 * 1_000)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        0
    );
    Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE artifact_ingestion_reservations
             SET heartbeat_at=?1,lease_expires_at=?2 WHERE reservation_id='reservation'",
            params![59 * 60 * 1_000, 2 * HOUR_MS],
        )
        .unwrap();
    assert_eq!(
        store
            .run_staging_maintenance(61 * 60 * 1_000)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        0
    );
    assert_eq!(
        store
            .run_staging_maintenance(2 * HOUR_MS + 1)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        1
    );
}

#[test]
fn re_reference_between_snapshot_and_recheck_survives() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = b"race";
    let old = store.ingest_artifact(request("old-race", payload)).unwrap();
    invalidate(root.path(), &old.evidence_id, 0);

    let result = store
        .run_staging_maintenance_with_hook_for_test(15 * DAY_MS, || {
            store.ingest_artifact(request("new-race", payload)).unwrap();
        })
        .unwrap();

    assert_eq!(result.artifact_gc.reclaimed_objects, 0);
    assert!(object_path(root.path(), &old.digest).exists());
}

#[test]
fn reclaiming_blocks_delayed_commit_and_startup_converges() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = b"crash";
    let old = store
        .ingest_artifact(request("crash-old", payload))
        .unwrap();
    invalidate(root.path(), &old.evidence_id, 0);

    assert!(
        store
            .run_staging_maintenance_with_fault_for_test(
                15 * DAY_MS,
                ArtifactGcFault::AfterReclaiming
            )
            .is_err()
    );
    let error = store
        .ingest_artifact(request("delayed", payload))
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::ReclaimInProgress);
    assert!(error.is_retriable());
    assert!(object_path(root.path(), &old.digest).exists());
    drop(store);

    let _reopened = KernelStore::open(root.path()).unwrap();
    assert!(!object_path(root.path(), &old.digest).exists());
}

#[test]
fn a_held_shard_renamed_to_another_name_is_not_reclaimed_under_it() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    // Ingesting opens and holds the shard; the artifact stays referenced.
    let live = store
        .ingest_artifact(request("renamed-shard", b"still live"))
        .unwrap();
    let held = &live.digest[..2];
    let other = if held == "00" { "01" } else { "00" };
    let objects = root.path().join("artifacts/objects");
    fs::rename(objects.join(held), objects.join(other)).unwrap();

    // Read by name, the directory now looks like shard `other`, and the object's
    // name completes a digest under it that no evidence row references. The
    // store holds the directory under the name it was created with, so the scan
    // does not treat it as `other` and its orphan grace never applies.
    let now = now_ms() + 2 * HOUR_MS;
    let result = store.run_staging_maintenance(now).unwrap();
    assert_eq!(
        result.artifact_gc.reclaimed_objects, 0,
        "a live artifact was reclaimed under a renamed shard"
    );
    assert!(
        objects.join(other).join(&live.digest[2..]).exists(),
        "the live artifact's bytes were unlinked"
    );
    assert_eq!(store.read_artifact(&live).unwrap(), b"still live");
}

#[test]
fn a_fence_raised_before_the_unlink_leaves_the_bytes_in_place() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let old = store
        .ingest_artifact(request("fenced-out", b"fenced out"))
        .unwrap();
    invalidate(root.path(), &old.evidence_id, 0);
    // The store owes a truncation of its log from its open on, which a pass whose own step met the lost fence must
    // not run.
    let tries = count_truncations(&store);

    // Between deciding the digest is reclaimable and unlinking it, another
    // opener raises the durable fence. A successor may restore a history that
    // references these bytes, so the fenced-out pass must not remove them.
    let error = store
        .run_staging_maintenance_with_fault_for_test(
            15 * DAY_MS,
            ArtifactGcFault::FenceRaisedBeforeUnlink,
        )
        .unwrap_err();
    assert_eq!(error, KernelError::FenceLost);
    assert_eq!(tries.load(SeqCst), 0);
    assert!(
        object_path(root.path(), &old.digest).exists(),
        "a fenced-out pass unlinked the artifact"
    );
}

/// Counts the truncating checkpoints of `store`'s log from here on.
fn count_truncations(store: &KernelStore) -> Arc<AtomicUsize> {
    let tries = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&tries);
    store.on_storage_step_for_test(kernel::ArtifactStorageStep::LogTruncate, move || {
        counted.fetch_add(1, SeqCst);
        None
    });
    tries
}

/// A reclaim row whose digest is no artifact digest names no object, and one whose digest does not decode fails the
/// walk's read. Neither passes in silence: the first counts as a candidate that failed at each pass, the second fails
/// the pass, and behind either the pass runs no truncation of the log, which the store owes from its open on. It stays
/// owed: once the row is gone, a pass counts no failure and tries it. Rejects a walk that skips such a row, a pass that
/// truncates behind it, and one that takes the truncation for paid behind the failure.
#[test]
fn a_reclaim_row_whose_digest_fails_holds_the_owed_truncation() {
    let zs = format!("'{}'", "Z".repeat(64));
    for (digest, failed) in [
        (zs.as_str(), Ok(1)),
        ("CAST(x'ff' AS TEXT)", Err(KernelError::Io)),
    ] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
        let rows = format!(
            "INSERT INTO artifact_purge_tombstones
               (artifact_digest,artifact_reference,operator_id,reason,purged_at,commit_seq)
               SELECT {digest},'objects/zz/z','operator','secret',1,MAX(commit_seq) FROM commit_log;
             INSERT INTO artifact_pending_unlinks(artifact_digest,artifact_reference,created_at)
               VALUES ({digest},'objects/zz/z',1);"
        );
        connection.execute_batch(&rows).unwrap();
        let tries = count_truncations(&store);
        let pass = store.run_staging_maintenance(1);
        let counted = pass.map(|pass| pass.artifact_gc.failed_candidates);
        assert_eq!((counted, tries.load(SeqCst)), (failed, 0), "{digest}");
        let gone = "DELETE FROM artifact_pending_unlinks";
        connection.execute_batch(gone).unwrap();
        let pass = store.run_staging_maintenance(1).unwrap();
        let counted = pass.artifact_gc.failed_candidates;
        assert_eq!((counted, tries.load(SeqCst)), (0, 1), "{digest}");
    }
}

#[test]
fn pending_purge_unlinks_a_live_reference_and_sweeps_its_digest_temps() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store.ingest_artifact(request("purge", b"purge")).unwrap();
    seed_pending_unlink(root.path(), &handle.digest);
    let leftover = root
        .path()
        .join("artifacts/tmp")
        .join(format!(".artifact-{}-7.tmp", handle.digest));
    fs::write(&leftover, b"purge").unwrap();

    assert_eq!(
        store
            .run_staging_maintenance(1)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        1
    );
    assert!(!object_path(root.path(), &handle.digest).exists());
    assert!(
        !leftover.exists(),
        "resumed purge left plaintext under artifacts/tmp"
    );
    assert_eq!(
        Connection::open(root.path().join("kernel.sqlite"))
            .unwrap()
            .query_row("SELECT COUNT(*) FROM artifact_pending_unlinks", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap(),
        0
    );
}

#[test]
fn reclaim_frees_capacity_for_next_write() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open_with_artifact_cap_for_test(root.path(), 4).unwrap();
    seed_domain(&store);
    let old = store.ingest_artifact(request("full", b"1234")).unwrap();
    invalidate(root.path(), &old.evidence_id, 0);

    let error = store
        .ingest_artifact(request("cap-blocked", b"x"))
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::Capacity);
    // Reclamation frees the bytes, so the caller retrying after maintenance succeeds.
    assert!(error.is_retriable());
    store.run_staging_maintenance(15 * DAY_MS).unwrap();
    store
        .ingest_artifact(request("replacement", b"5678"))
        .unwrap();
    assert_eq!(store.artifact_budget_facts().unwrap().usage_bytes, 4);
}

#[test]
fn ingestion_and_reclaim_keep_the_count_without_walking_the_object_tree() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open_with_artifact_cap_for_test(root.path(), 6).unwrap();
    seed_domain(&store);
    let walks = || store.artifact_census_walks_for_test();
    let opened = walks();
    assert_eq!(opened, 1, "a clean open walks once");
    let first = store.ingest_artifact(request("one", b"12")).unwrap();
    store.ingest_artifact(request("two", b"34")).unwrap();
    store.ingest_artifact(request("two-again", b"34")).unwrap();
    let error = store.ingest_artifact(request("over", b"5678")).unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::Capacity);
    assert_eq!(error.usage(), Some(4));
    assert_eq!(store.artifact_budget_facts().unwrap().usage_bytes, 4);
    assert_eq!(walks(), opened, "admission and facts read the count");

    invalidate(root.path(), &first.evidence_id, 0);
    store.run_staging_maintenance(15 * DAY_MS).unwrap();
    assert_eq!(walks(), opened + 1, "maintenance reconciles with one walk");
    store.ingest_artifact(request("three", b"5678")).unwrap();
    assert_eq!(walks(), opened + 1, "the reclaim subtracted its bytes");
    assert_eq!(store.artifact_budget_facts().unwrap().usage_bytes, 6);
    let error = store.ingest_artifact(request("full", b"9")).unwrap_err();
    assert_eq!(error.usage(), Some(6));
}

#[test]
fn facts_read_the_count_and_abandon_a_fallback_walk_once_cancelled() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    store.ingest_artifact(request("one", b"1234")).unwrap();
    store.ingest_artifact(request("two", b"56")).unwrap();

    let complete = store.facts_unless(1, &[], &|| false).unwrap().unwrap();
    assert_eq!(complete.artifact_budget.usage_bytes, 6);
    assert_eq!(complete, store.facts(1).unwrap());
    // A held count is read without a walk, so cancellation is never polled.
    let held = store.facts_unless(1, &[], &|| true).unwrap().unwrap();
    assert_eq!(held.artifact_budget.usage_bytes, 6);

    // Without a count the sampler walks, polling before every entry at both
    // levels, so a cancellation raised after the first poll still ends the
    // walk without a total.
    store.forget_artifact_usage_for_test();
    let polls = std::cell::Cell::new(0_u32);
    let cancelled = || {
        polls.set(polls.get() + 1);
        polls.get() > 1
    };
    assert_eq!(store.facts_unless(1, &[], &cancelled).unwrap(), None);
    assert_eq!(polls.get(), 2, "walk stopped at the first true poll");
    // Two objects in distinct shards: a full walk polls the two shard entries,
    // the `.`/`..` entries at each level, and every object.
    let polls = std::cell::Cell::new(0_u32);
    let counting = || {
        polls.set(polls.get() + 1);
        false
    };
    assert_eq!(
        store
            .facts_unless(1, &[], &counting)
            .unwrap()
            .unwrap()
            .artifact_budget
            .usage_bytes,
        6
    );
    assert!(
        polls.get() >= 4,
        "only {} polls for two shards",
        polls.get()
    );
    assert_eq!(store.facts_unless(1, &[], &|| true).unwrap(), None);
}

#[test]
fn orphan_mtime_grace_and_budget_facts_are_reconciled_from_objects() {
    let root = tempfile::tempdir().unwrap();
    drop(KernelStore::open_with_artifact_cap_for_test(root.path(), 10).unwrap());
    let fresh_digest = "a".repeat(64);
    let old_digest = "b".repeat(64);
    for (digest, bytes) in [
        (&fresh_digest, b"12".as_slice()),
        (&old_digest, b"345678".as_slice()),
    ] {
        write_object(root.path(), digest, bytes);
    }
    File::options()
        .write(true)
        .open(object_path(root.path(), &old_digest))
        .unwrap()
        .set_times(FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(1)))
        .unwrap();
    // Objects placed while no store is open are counted by the next open's walk.
    let store = KernelStore::open_with_artifact_cap_for_test(root.path(), 10).unwrap();

    let facts = store.facts(2 * HOUR_MS).unwrap();
    assert_eq!(facts.artifact_budget.usage_bytes, 8);
    assert_eq!(facts.artifact_budget.cap_bytes, 10);
    assert!(facts.artifact_budget.warn);
    assert_eq!(
        store
            .run_staging_maintenance(2 * HOUR_MS)
            .unwrap()
            .artifact_gc
            .reclaimed_bytes,
        6
    );
    assert!(object_path(root.path(), &fresh_digest).exists());
    assert!(!object_path(root.path(), &old_digest).exists());
    assert_eq!(
        store
            .facts(2 * HOUR_MS)
            .unwrap()
            .artifact_budget
            .usage_bytes,
        2
    );
}

fn seed_pending_unlink(root: &std::path::Path, digest: &str) {
    let connection = Connection::open(root.join("kernel.sqlite")).unwrap();
    let commit_seq: i64 = connection
        .query_row("SELECT MAX(commit_seq) FROM commit_log", [], |row| {
            row.get(0)
        })
        .unwrap();
    let reference = format!("objects/{}/{}", &digest[..2], &digest[2..]);
    connection
        .execute(
            "INSERT INTO artifact_purge_tombstones(artifact_digest,artifact_reference,operator_id,reason,purged_at,commit_seq)
             VALUES (?1,?2,'operator','secret',1,?3)",
            params![digest, reference, commit_seq],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO artifact_pending_unlinks(artifact_digest,artifact_reference,created_at)
             VALUES (?1,?2,1)",
            params![digest, reference],
        )
        .unwrap();
}

#[test]
fn natural_orphan_reclaim_recovers_without_an_mtime_snapshot() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let digest = format!("{:x}", Sha256::digest(b"orphan"));
    write_object(root.path(), &digest, b"orphan");
    File::options()
        .write(true)
        .open(object_path(root.path(), &digest))
        .unwrap()
        .set_times(FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(1)))
        .unwrap();
    assert_eq!(
        store.run_staging_maintenance_with_fault_for_test(
            2 * HOUR_MS,
            ArtifactGcFault::AfterReclaiming
        ),
        Err(KernelError::Fault)
    );
    assert!(object_path(root.path(), &digest).exists());
    drop(store);

    let _reopened = KernelStore::open(root.path()).unwrap();
    assert!(!object_path(root.path(), &digest).exists());
    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM artifact_ingestion_reservations",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
}

/// Replaces an expected object file with a directory so unlink fails for only
/// that digest. Parent shard permissions match normal object storage.
fn poison_object_path(root: &std::path::Path, digest: &str) {
    let path = object_path(root, digest);
    fs::create_dir_all(&path).unwrap();
    fs::set_permissions(path.parent().unwrap(), fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn one_unreclaimable_candidate_does_not_starve_the_rest() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open_with_artifact_cap_for_test(root.path(), 1024).unwrap();
    seed_domain(&store);
    let poison_digest = "a".repeat(64);
    let orphan_digest = "b".repeat(64);
    poison_object_path(root.path(), &poison_digest);
    seed_pending_unlink(root.path(), &poison_digest);
    write_object(root.path(), &orphan_digest, b"orphan");
    File::options()
        .write(true)
        .open(object_path(root.path(), &orphan_digest))
        .unwrap()
        .set_times(FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(1)))
        .unwrap();

    let result = store.run_staging_maintenance(2 * HOUR_MS).unwrap();

    assert_eq!(result.artifact_gc.failed_candidates, 1);
    assert_eq!(result.artifact_gc.reclaimed_objects, 1);
    assert_eq!(result.artifact_gc.reclaimed_bytes, 6);
    assert!(!object_path(root.path(), &orphan_digest).exists());
    assert!(object_path(root.path(), &poison_digest).exists());
}

#[test]
fn an_unreclaimable_candidate_does_not_block_store_open() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let poison_digest = "c".repeat(64);
    poison_object_path(root.path(), &poison_digest);
    seed_pending_unlink(root.path(), &poison_digest);
    drop(store);

    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(
        reopened
            .run_staging_maintenance(HOUR_MS)
            .unwrap()
            .artifact_gc
            .failed_candidates,
        1
    );
}

#[test]
fn reclaimed_digests_stop_being_gc_candidates() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(request("settled", b"settled"))
        .unwrap();
    invalidate(root.path(), &handle.evidence_id, 0);

    assert_eq!(
        store
            .run_staging_maintenance(15 * DAY_MS)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        1
    );
    assert!(!object_path(root.path(), &handle.digest).exists());

    // A digest whose bytes and control rows are already gone must not re-enter the
    // write path on every later pass.
    let reservations_before: i64 = Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM artifact_ingestion_reservations",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let commits_before: i64 = Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .query_row("SELECT COUNT(*) FROM commit_log", [], |row| row.get(0))
        .unwrap();

    for pass in 1..=3 {
        let result = store.run_staging_maintenance(15 * DAY_MS + pass).unwrap();
        assert_eq!(result.artifact_gc.reclaimed_objects, 0);
        assert_eq!(result.artifact_gc.failed_candidates, 0);
    }

    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM artifact_ingestion_reservations",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        reservations_before
    );
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*) FROM commit_log", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        commits_before
    );
}

#[test]
fn released_pin_references_are_pruned_after_the_reclaim_grace() {
    const GRACE_MS: i64 = 14 * 24 * HOUR_MS;
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store.ingest_artifact(request("pinned", b"pinned")).unwrap();
    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    let commit_seq: i64 = connection
        .query_row("SELECT MAX(commit_seq) FROM commit_log", [], |row| {
            row.get(0)
        })
        .unwrap();
    connection
        .execute(
            "INSERT INTO capture_pins(capture_pin_id,pin_kind,owner_id,commit_seq,lease_epoch,writer_epoch,created_at,expires_at)
             VALUES ('pin-1','backup','owner',?1,1,1,0,1)",
            params![commit_seq],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO capture_pin_refs(capture_pin_id,evidence_id) VALUES ('pin-1',?1)",
            params![handle.evidence_id],
        )
        .unwrap();
    drop(connection);

    // Expiry releases the pin, but the artifact stays live so reclamation never
    // touches its references.
    store.run_capture_pin_maintenance(2).unwrap();
    let inspect = || {
        Connection::open(root.path().join("kernel.sqlite"))
            .unwrap()
            .query_row("SELECT COUNT(*) FROM capture_pin_refs", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap()
    };
    assert_eq!(inspect(), 1);

    store.run_capture_pin_maintenance(GRACE_MS).unwrap();
    assert_eq!(inspect(), 1, "pruned inside the grace window");

    store.run_capture_pin_maintenance(GRACE_MS + 3).unwrap();
    assert_eq!(inspect(), 0, "released reference outlived the grace window");
    assert!(object_path(root.path(), &handle.digest).exists());
    // The pin row itself is the durable audit record and survives the prune.
    assert_eq!(
        Connection::open(root.path().join("kernel.sqlite"))
            .unwrap()
            .query_row("SELECT COUNT(*) FROM capture_pins", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
}

#[test]
fn ordinary_reclaim_leaves_a_concurrent_ingest_staging_alone() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(request("stage-race", b"stage-race"))
        .unwrap();
    invalidate(root.path(), &handle.evidence_id, 0);

    // A same-digest ingest that has staged its bytes and is waiting for the writer.
    let staged = root
        .path()
        .join("artifacts/tmp")
        .join(format!(".artifact-{}-99.tmp", handle.digest));
    fs::write(&staged, b"stage-race").unwrap();

    assert_eq!(
        store
            .run_staging_maintenance(15 * DAY_MS)
            .unwrap()
            .artifact_gc
            .reclaimed_objects,
        1
    );

    assert!(!object_path(root.path(), &handle.digest).exists());
    assert!(
        staged.exists(),
        "ordinary reclaim swept a concurrent ingest's staged bytes"
    );
}

fn reclaimed(store: &KernelStore, digest: &str, now: i64) -> Result<bool, KernelError> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    store.reclaim_artifact(digest, now, deadline)
}

/// The one-artifact reclaim waits for no clock of an ended row, neither a grace nor a retention deadline, and keeps an
/// artifact under each hold a collection keeps it under: it is asked once under the hold and once behind it. The clock
/// does not move between the two, and a collection at that time still keeps the artifact.
#[test]
fn a_named_artifact_is_reclaimed_ahead_of_its_grace_and_under_no_hold() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let now = now_ms();
    let held = |digest: &str| {
        assert_eq!(reclaimed(&store, digest, now), Ok(false));
        assert!(object_path(root.path(), digest).exists());
    };
    let lifted = |digest: &str| {
        let collected = store.run_staging_maintenance(now).unwrap().artifact_gc;
        assert_eq!(collected.reclaimed_objects, 0, "a collection keeps it");
        assert_eq!(reclaimed(&store, digest, now), Ok(true));
        assert!(!object_path(root.path(), digest).exists());
    };

    let live = store.ingest_artifact(request("live", b"live")).unwrap();
    held(&live.digest);
    invalidate(root.path(), &live.evidence_id, now);
    let soon = || std::time::Instant::now() + std::time::Duration::from_millis(50);
    let under_a_writer = store.commit(intent("writer", b"writer"), |_| {
        let waited = store.reclaim_artifact(&live.digest, now, soon());
        assert_eq!(waited, Ok(false), "the wait for the writer ends");
        Ok(String::new())
    });
    under_a_writer.unwrap();
    lifted(&live.digest);
    let gone = store.reclaim_artifact(&live.digest, now, std::time::Instant::now());
    assert_eq!(gone, Ok(true), "a passed deadline hides no absence");

    // Two rows of one digest, one kept for an hour more and one past its deadline: the live one holds the bytes, and no deadline does.
    let mut dated = request("dated", b"dated");
    dated.retain_until = Some(now + HOUR_MS);
    let mut twin = request("twin", b"dated");
    twin.retain_until = Some(now - HOUR_MS);
    let dated = store.ingest_artifact(dated).unwrap();
    let twin = store.ingest_artifact(twin).unwrap();
    assert_eq!(twin.digest, dated.digest);
    invalidate(root.path(), &dated.evidence_id, now);
    held(&dated.digest);
    invalidate(root.path(), &twin.evidence_id, now);
    lifted(&dated.digest);

    let pinned = store.ingest_artifact(request("pinned", b"pinned")).unwrap();
    invalidate(root.path(), &pinned.evidence_id, now);
    let evidence = [pinned.evidence_id];
    insert_backup_pin(root.path(), &store, "pin", now + DAY_MS, &evidence);
    held(&pinned.digest);
    store.release_capture_pin("pin", now).unwrap();
    lifted(&pinned.digest);

    let reserved = store
        .ingest_artifact(request("reserved", b"reserved"))
        .unwrap();
    invalidate(root.path(), &reserved.evidence_id, now);
    let reservations = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    let epoch = i64::try_from(store.lease_epoch()).unwrap();
    let digest = &reserved.digest;
    reservations
        .execute(
            "INSERT INTO artifact_ingestion_reservations(reservation_id,artifact_digest,artifact_reference,state,writer_epoch,created_at,heartbeat_at,lease_expires_at)
             VALUES ('ingest',?1,?2,'Live',?3,0,0,?4)",
            params![digest, format!("objects/{}/{}", &digest[..2], &digest[2..]), epoch, now + HOUR_MS],
        )
        .unwrap();
    held(digest);
    reservations
        .execute("DELETE FROM artifact_ingestion_reservations", [])
        .unwrap();
    lifted(digest);

    let orphan = format!("{:x}", Sha256::digest(b"orphan"));
    write_object(root.path(), &orphan, b"orphan");
    lifted(&orphan);
    assert_eq!(
        reclaimed(&store, "no digest", now),
        Err(KernelError::InvalidInput)
    );
}

/// The consumers' horizon stands: an artifact that a source descriptor cited stays until each registered consumer has
/// passed the descriptor, and while none is registered.
#[test]
fn a_named_artifact_waits_for_the_consumers_of_its_descriptor() {
    use source_fixture::{CONSUMER, Fixture, intent, wall_ms};
    let mut fixture = Fixture::open();
    let mut unreferenced = |key: &str| {
        let descriptor = fixture.publish("canonical_claims", key, 1, key);
        fixture.retire(&descriptor);
        let evidence = format!("evidence-object-canonical_claims-{key}-1");
        fixture
            .store
            .commit(intent(&format!("retire-{evidence}")), |envelope| {
                envelope.retire_evidence(&evidence)?;
                Ok(String::new())
            })
            .unwrap();
        fixture.ledger[&descriptor].digest.clone()
    };
    let (behind, unasked) = (unreferenced("behind"), unreferenced("unasked"));
    let damaged = unreferenced("damaged");
    let store = &fixture.store;
    let acknowledge = || {
        let tip = store.tip().unwrap();
        store.acknowledge_outbox(CONSUMER, tip, 1).unwrap();
    };
    let change = |key: &str, change: fn(&mut kernel::Envelope<'_>) -> Result<(), KernelError>| {
        let change = |envelope: &mut kernel::Envelope<'_>| change(envelope).map(|()| String::new());
        store.commit(intent(key), change).unwrap();
    };

    assert_eq!(reclaimed(store, &behind, wall_ms()), Ok(false));
    acknowledge();
    assert_eq!(reclaimed(store, &behind, wall_ms()), Ok(true));
    change("leave", |envelope| {
        envelope.deregister_outbox_consumer(CONSUMER, 1)
    });
    assert_eq!(reclaimed(store, &unasked, wall_ms()), Ok(false));
    change("join", |envelope| {
        envelope.register_outbox_consumer(CONSUMER, 1).map(drop)
    });
    acknowledge();
    assert_eq!(reclaimed(store, &unasked, wall_ms()), Ok(true));

    // A checkpoint above the tip is damage and says nothing of what was read, until a commit has that number. A sound one
    // beside it does not stand in for it.
    change("join beside", |envelope| {
        envelope.register_outbox_consumer("sound", 1).map(drop)
    });
    let tip = store.tip().unwrap();
    store.acknowledge_outbox("sound", tip, 1).unwrap();
    Connection::open(fixture.root.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE outbox_consumers SET checkpoint_commit_seq=?1 WHERE consumer_id=?2",
            params![tip + 1, CONSUMER],
        )
        .unwrap();
    assert_eq!(reclaimed(store, &damaged, wall_ms()), Ok(false));
    change("one more", |_| Ok(()));
    assert_eq!(reclaimed(store, &damaged, wall_ms()), Ok(true));
}

/// A store whose fence another opener raised removes nothing.
#[test]
fn a_named_artifact_stays_behind_a_lost_fence() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let old = store.ingest_artifact(request("old", b"old")).unwrap();
    invalidate(root.path(), &old.evidence_id, 0);
    store.invalidate_writer_fence_for_test().unwrap();
    assert_eq!(
        reclaimed(&store, &old.digest, now_ms()),
        Err(KernelError::FenceLost)
    );
    assert!(object_path(root.path(), &old.digest).exists());
}

/// The one-artifact reclaim leaves a temporary entry of the digest and says that the store still holds it, and it
/// writes no tombstone: the same bytes are published again. A purge would refuse them.
#[test]
fn a_named_artifact_leaves_its_staged_bytes_and_can_be_published_again() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let first = store.ingest_artifact(request("first", b"bytes")).unwrap();
    invalidate(root.path(), &first.evidence_id, 0);
    let staged = root
        .path()
        .join("artifacts/tmp")
        .join(format!(".artifact-{}-99.tmp", first.digest));
    fs::write(&staged, b"bytes").unwrap();

    assert_eq!(reclaimed(&store, &first.digest, now_ms()), Ok(false));
    assert!(!object_path(root.path(), &first.digest).exists());
    assert!(staged.exists());
    fs::remove_file(&staged).unwrap();
    assert_eq!(reclaimed(&store, &first.digest, now_ms()), Ok(true));

    let again = store.ingest_artifact(request("again", b"bytes")).unwrap();
    assert_eq!(again.digest, first.digest);
    assert_eq!(store.read_artifact(&again).unwrap(), b"bytes");
}

/// A reclaim that failed behind its unlink left the digest `Reclaiming`, which refuses the same bytes. The next one
/// ends that, though the file is gone, and says that the artifact is not settled where the writer is not free.
#[test]
fn a_named_reclaim_ends_what_a_failed_one_left() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let first = store.ingest_artifact(request("first", b"bytes")).unwrap();
    invalidate(root.path(), &first.evidence_id, 0);
    store.on_storage_step_for_test(kernel::ArtifactStorageStep::UnlinkSync, || {
        Some(rustix::io::Errno::NOSPC.raw_os_error())
    });
    assert_eq!(
        reclaimed(&store, &first.digest, now_ms()),
        Err(KernelError::Io)
    );
    assert!(!object_path(root.path(), &first.digest).exists());
    store.on_storage_step_for_test(kernel::ArtifactStorageStep::UnlinkSync, || None);
    let late = store.reclaim_artifact(&first.digest, now_ms(), std::time::Instant::now());
    assert_eq!(late, Ok(false));
    assert_eq!(reclaimed(&store, &first.digest, now_ms()), Ok(true));
    let shard = object_path(root.path(), &first.digest);
    let shard = fs::metadata(shard.parent().unwrap()).unwrap();
    let synced = kernel::last_synced_directory_for_test();
    assert_eq!(synced, Some((shard.dev(), shard.ino())));
    store.ingest_artifact(request("again", b"bytes")).unwrap();
}

fn insert_backup_pin(
    root: &std::path::Path,
    store: &KernelStore,
    pin_id: &str,
    expires_at: i64,
    evidence_ids: &[String],
) {
    let mut connection = Connection::open(root.join("kernel.sqlite")).unwrap();
    let tx = connection.transaction().unwrap();
    let commit_seq: i64 = tx
        .query_row("SELECT MAX(commit_seq) FROM commit_log", [], |row| {
            row.get(0)
        })
        .unwrap();
    tx.execute(
        "INSERT INTO capture_pins(capture_pin_id,pin_kind,owner_id,commit_seq,lease_epoch,writer_epoch,created_at,expires_at)
         VALUES (?1,'backup','test',?2,?3,?3,0,?4)",
        params![pin_id, commit_seq, i64::try_from(store.lease_epoch()).unwrap(), expires_at],
    )
    .unwrap();
    for evidence_id in evidence_ids {
        tx.execute(
            "INSERT INTO capture_pin_refs(capture_pin_id,evidence_id,expires_at) VALUES (?1,?2,?3)",
            params![pin_id, evidence_id, expires_at],
        )
        .unwrap();
    }
    tx.commit().unwrap();
}

fn pin_ref_rows(root: &std::path::Path, filter: &str) -> i64 {
    Connection::open(root.join("kernel.sqlite"))
        .unwrap()
        .query_row(
            &format!("SELECT COUNT(*) FROM capture_pin_refs WHERE {filter}"),
            [],
            |row| row.get(0),
        )
        .unwrap()
}

#[test]
fn released_references_collapse_to_the_latest_release_per_evidence() {
    for later_first in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let handle = store.ingest_artifact(request("shared", b"shared")).unwrap();
        invalidate(root.path(), &handle.evidence_id, 0);
        let evidence = [handle.evidence_id.clone()];
        insert_backup_pin(root.path(), &store, "early", 30 * DAY_MS, &evidence);
        insert_backup_pin(root.path(), &store, "late", 30 * DAY_MS, &evidence);
        let releases = [("early", 10 * DAY_MS), ("late", 20 * DAY_MS)];
        let order: Vec<_> = if later_first {
            releases.iter().rev().collect()
        } else {
            releases.iter().collect()
        };
        for (pin_id, released_at) in order {
            store.release_capture_pin(pin_id, *released_at).unwrap();
        }

        let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
        let survivors: Vec<(String, i64)> = connection
            .prepare("SELECT capture_pin_id,released_at FROM capture_pin_refs")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(survivors, [("late".to_string(), 20 * DAY_MS)]);
        let pins: i64 = connection
            .query_row("SELECT COUNT(*) FROM capture_pins", [], |row| row.get(0))
            .unwrap();
        assert_eq!(pins, 2, "pin rows are audit records and survive");
        drop(connection);

        // The deadline still follows the latest release: 20 days plus the 14-day grace.
        assert_eq!(
            store
                .run_staging_maintenance(33 * DAY_MS)
                .unwrap()
                .artifact_gc
                .reclaimed_objects,
            0
        );
        assert_eq!(
            store
                .run_staging_maintenance(35 * DAY_MS)
                .unwrap()
                .artifact_gc
                .reclaimed_objects,
            1
        );
    }
}

#[test]
fn repeated_captures_keep_references_bounded_by_evidence() {
    const EVIDENCE: usize = 200;
    const CYCLES: usize = 50;
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let evidence: Vec<String> = (0..EVIDENCE)
        .map(|index| {
            let key = format!("e{index}");
            store
                .ingest_artifact(request(&key, key.as_bytes()))
                .unwrap()
                .evidence_id
        })
        .collect();
    // A long-lived pin stays active throughout; its rows must never collapse.
    insert_backup_pin(root.path(), &store, "active", 100 * DAY_MS, &evidence);
    for cycle in 0..CYCLES {
        let pin_id = format!("cycle-{cycle}");
        let at = i64::try_from(cycle).unwrap() + 1;
        if cycle % 2 == 0 {
            insert_backup_pin(root.path(), &store, &pin_id, 100 * DAY_MS, &evidence);
            // Release instants are caller-supplied and need not be monotonic.
            let released_at = if cycle % 4 == 0 { at } else { 1_000 - at };
            store.release_capture_pin(&pin_id, released_at).unwrap();
        } else {
            insert_backup_pin(root.path(), &store, &pin_id, at, &evidence);
            store.run_capture_pin_maintenance(at).unwrap();
        }
    }

    let evidence_rows = i64::try_from(EVIDENCE).unwrap();
    assert_eq!(
        pin_ref_rows(root.path(), "released_at IS NULL"),
        evidence_rows
    );
    assert_eq!(
        pin_ref_rows(root.path(), "released_at IS NOT NULL"),
        evidence_rows,
        "one released reference per evidence"
    );
    // The survivor carries the latest release: cycle 2 released at 1000-3.
    assert_eq!(
        pin_ref_rows(root.path(), "released_at IS NOT NULL AND released_at<>997"),
        0
    );
}

/// With each pooled reader held, here by two previews of one thread, a named reclaim ends its wait and leaves the artifact, and behind them it takes it. It rejects a look that waits for a reader without an end.
#[test]
fn a_named_reclaim_ends_its_wait_for_a_reader() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let ended = store.ingest_artifact(request("ended", b"ended")).unwrap();
    invalidate(root.path(), &ended.evidence_id, now_ms());
    let soon = || std::time::Instant::now() + std::time::Duration::from_secs(5);
    let under_the_readers = store.preview(soon(), |_| {
        store.preview(soon(), |_| {
            let passed = std::time::Instant::now();
            assert_eq!(
                store.reclaim_artifact(&ended.digest, now_ms(), passed),
                Ok(false)
            );
            Ok(())
        })
    });
    under_the_readers.unwrap();
    assert!(object_path(root.path(), &ended.digest).exists());
    assert_eq!(reclaimed(&store, &ended.digest, now_ms()), Ok(true));
}
