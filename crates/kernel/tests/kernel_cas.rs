//! These tests cover artifact ingestion, policy, durability, and filesystem hardening.

#![cfg(feature = "test-support")]

use std::fs;
use std::os::unix::fs::PermissionsExt;

use kernel::{
    ArtifactDestination, ArtifactEgressFacts, ArtifactEligibility, ArtifactErrorKind,
    ArtifactHandle, ArtifactIngestFault, ArtifactIngestRequest, CommitIntent, DomainSpec,
    EligibilityDeniedReason, KernelError, KernelStore, MAX_PAYLOAD_BYTES, ProjectScope,
    ProviderEgress, RepositoryProvenance, Sensitivity, is_forgotten_address,
};
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

const SECRET: &str = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678";
const MIB: usize = 1024 * 1024;

fn assert_send_sync<T: Send + Sync>() {}

fn intent(key: &str, payload: &[u8]) -> CommitIntent {
    CommitIntent {
        producer: "kernel-cas-test".to_string(),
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

fn request(key: &str, payload: Vec<u8>) -> ArtifactIngestRequest {
    ArtifactIngestRequest {
        intent: intent(key, &payload),
        payload,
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

fn artifact_path(root: &std::path::Path, digest: &str) -> std::path::PathBuf {
    root.join("artifacts/objects")
        .join(&digest[..2])
        .join(&digest[2..])
}

fn invalidate_evidence(store: &KernelStore, root: &std::path::Path, evidence_id: &str) {
    // invalidated_commit_seq must reference a commit strictly later than the one
    // that created the row, so take a real later sequence rather than reusing
    // created_commit_seq.
    let commit_seq = store
        .commit(
            intent(&format!("invalidate-{evidence_id}"), evidence_id.as_bytes()),
            |_| Ok(evidence_id.to_string()),
        )
        .unwrap()
        .commit_seq;
    let connection = Connection::open(root.join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "UPDATE evidence_meta SET invalidated_commit_seq=?2 WHERE evidence_id=?1",
            params![evidence_id, commit_seq],
        )
        .unwrap();
}

/// An unreadable entry panics so a secret-absence scan cannot pass vacuously.
fn tree_bytes(path: &std::path::Path) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut pending = vec![path.to_path_buf()];
    while let Some(path) = pending.pop() {
        let metadata = fs::symlink_metadata(&path)
            .unwrap_or_else(|error| panic!("stat {}: {error}", path.display()));
        if metadata.is_dir() {
            pending.extend(
                fs::read_dir(&path)
                    .unwrap_or_else(|error| panic!("read_dir {}: {error}", path.display()))
                    .map(|entry| entry.unwrap().path()),
            );
        } else if metadata.is_file() {
            bytes.extend(
                fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display())),
            );
        }
    }
    assert!(!bytes.is_empty(), "no file bytes under {}", path.display());
    bytes
}

#[test]
fn ingest_publishes_sharded_redacted_bytes_and_commits_live_reference() {
    assert_send_sync::<KernelStore>();
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = format!("prefix {SECRET} suffix").into_bytes();

    let handle = store.ingest_artifact(request("happy", payload)).unwrap();
    let stored = store.read_artifact(&handle).unwrap();

    assert!(
        !stored
            .windows(SECRET.len())
            .any(|window| window == SECRET.as_bytes())
    );
    assert_eq!(format!("{:x}", Sha256::digest(&stored)), handle.digest);
    assert_eq!(
        fs::read(artifact_path(root.path(), &handle.digest)).unwrap(),
        stored
    );
    assert_eq!(
        fs::metadata(root.path().join("artifacts"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    assert!(
        !tree_bytes(root.path())
            .windows(SECRET.len())
            .any(|window| window == SECRET.as_bytes())
    );

    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    let row: (i64, i64, String, String) = connection
        .query_row(
            "SELECT (SELECT COUNT(*) FROM evidence_meta WHERE evidence_id=?1 AND invalidated_commit_seq IS NULL),
                    (SELECT COUNT(*) FROM artifact_ingestion_reservations WHERE artifact_digest=?2),
                    detector_id,secret_type
             FROM evidence_meta WHERE evidence_id=?1",
            params![handle.evidence_id, handle.digest],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        row,
        (
            1,
            0,
            "eidnara-secret-scanner".to_string(),
            "anthropic_api_key".to_string()
        )
    );
}

fn live_reservations(root: &std::path::Path) -> i64 {
    Connection::open(root.join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM artifact_ingestion_reservations",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

fn temp_entries(root: &std::path::Path) -> usize {
    fs::read_dir(root.join("artifacts/tmp"))
        .map(|entries| entries.count())
        .unwrap_or(0)
}

/// UTF-8 payload of `total` bytes made of neutral lines, with `line` inserted
/// at the first line boundary at or before `target_offset`.
fn large_text_payload(total: usize, target_offset: usize, line: &str) -> (Vec<u8>, usize) {
    const FILLER: &str = "plain filler line without any credential words 0123\n";
    let mut text = String::with_capacity(total + FILLER.len() + line.len());
    while text.len() + FILLER.len() <= target_offset {
        text.push_str(FILLER);
    }
    let offset = text.len();
    text.push_str(line);
    text.push('\n');
    while text.len() < total {
        text.push_str(FILLER);
    }
    text.truncate(total);
    (text.into_bytes(), offset)
}

#[test]
fn payload_limit_is_inclusive_at_the_artifact_cap() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);

    assert_eq!(MAX_PAYLOAD_BYTES, 64 * MIB);
    // Direct redaction would replace text this long with one placeholder; the
    // windowed payload scan keeps the bytes and finds nothing to redact.
    let (payload, _) = large_text_payload(MAX_PAYLOAD_BYTES, 0, "first");
    assert!(payload.len() > context_core::redaction::MAX_REDACTABLE_BYTES);
    let handle = store
        .ingest_artifact(request("limit", payload.clone()))
        .unwrap();
    assert_eq!(store.read_artifact(&handle).unwrap(), payload);
    assert_eq!(
        store
            .artifact_eligibility(&handle, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEligibility::Allowed
    );

    let (payload, _) = large_text_payload(MAX_PAYLOAD_BYTES + 1, 0, "first");
    let error = store
        .ingest_artifact(request("over-limit", payload))
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::PayloadTooLarge);
    assert_eq!(live_reservations(root.path()), 0);
    assert_eq!(temp_entries(root.path()), 0);
}

#[test]
fn cap_sized_payload_is_redacted_in_windows_and_the_digest_names_the_redacted_bytes() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);

    let secret_line = format!("key {SECRET} tail");
    let (payload, offset) = large_text_payload(MAX_PAYLOAD_BYTES, 40 * MIB, &secret_line);
    assert_eq!(payload.len(), MAX_PAYLOAD_BYTES);
    let handle = store
        .ingest_artifact(request("deep-secret", payload.clone()))
        .unwrap();

    let stored = store.read_artifact(&handle).unwrap();
    assert!(
        !stored
            .windows(SECRET.len())
            .any(|window| window == SECRET.as_bytes())
    );
    assert!(
        stored
            .windows(b"<ANTHROPIC_API_KEY_REDACTED>".len())
            .any(|window| window == b"<ANTHROPIC_API_KEY_REDACTED>")
    );
    assert_eq!(handle.digest, format!("{:x}", Sha256::digest(&stored)));
    assert_eq!(
        stored.len(),
        payload.len() - SECRET.len() + "<ANTHROPIC_API_KEY_REDACTED>".len()
    );
    // Bytes on either side of the placeholder are untouched.
    assert_eq!(&stored[..offset + 4], &payload[..offset + 4]);

    let (detector, secret_type, redaction_offset): (String, String, i64) =
        Connection::open(root.path().join("kernel.sqlite"))
            .unwrap()
            .query_row(
                "SELECT detector_id,secret_type,source_utf8_offset FROM durable_text_redactions
                 WHERE owner_kind='evidence' AND owner_id=?1",
                [handle.evidence_id.as_str()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
    assert_eq!(detector, "eidnara-secret-scanner");
    assert_eq!(secret_type, "anthropic_api_key");
    assert_eq!(redaction_offset, i64::try_from(offset + 4).unwrap());
    assert!(
        !tree_bytes(root.path())
            .windows(SECRET.len())
            .any(|window| window == SECRET.as_bytes())
    );
}

#[test]
fn cap_sized_binary_payload_is_inspected_whole() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);

    // Every 0xff widens to a three-byte replacement character, so the inspected
    // text is three times the payload; the windowed scan still covers it.
    let mut clean = vec![0xff_u8; 2 * MIB];
    clean[MIB] = b'\n';
    let handle = store
        .ingest_artifact(request("wide-binary", clean.clone()))
        .unwrap();
    assert_eq!(store.read_artifact(&handle).unwrap(), clean);
    assert_eq!(
        store
            .artifact_eligibility(&handle, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEligibility::Denied(EligibilityDeniedReason::SensitiveRemote)
    );

    let mut leaking = vec![0xff_u8; 2 * MIB];
    leaking[MIB..MIB + SECRET.len()].copy_from_slice(SECRET.as_bytes());
    let error = store
        .ingest_artifact(request("wide-binary-secret", leaking))
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::UnredactableSecret);
    assert_eq!(live_reservations(root.path()), 0);
}

#[test]
fn unproven_normal_and_non_utf8_are_clamped_sensitive() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let mut unproven = request("unproven", b"clean".to_vec());
    unproven.provenance = None;
    let unproven = store.ingest_artifact(unproven).unwrap();
    let binary = store
        .ingest_artifact(request("binary", vec![0xff, 0xfe, 0xfd]))
        .unwrap();

    for handle in [&unproven, &binary] {
        assert_eq!(
            store
                .artifact_eligibility(handle, ArtifactDestination::Remote)
                .unwrap(),
            ArtifactEligibility::Denied(EligibilityDeniedReason::SensitiveRemote)
        );
        assert_eq!(
            store
                .artifact_eligibility(handle, ArtifactDestination::Local)
                .unwrap(),
            ArtifactEligibility::Allowed
        );
    }
}

#[test]
fn cap_error_reports_usage_and_cap_and_counts_an_invalidated_retained_object() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open_with_artifact_cap_for_test(root.path(), 8).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(request("within-cap", b"12345678".to_vec()))
        .unwrap();
    let error = store
        .ingest_artifact(request("over-cap", b"9".to_vec()))
        .unwrap_err();

    assert_eq!(error.kind(), ArtifactErrorKind::Capacity);
    assert_eq!(error.usage(), Some(8));
    assert_eq!(error.cap(), Some(8));
    assert_eq!(store.read_artifact(&handle).unwrap(), b"12345678");

    // Invalidating the only reference retains the object bytes, and retained
    // bytes still count against the cap.
    invalidate_evidence(&store, root.path(), &handle.evidence_id);
    let error = store
        .ingest_artifact(request("over-retained-cap", b"9".to_vec()))
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::Capacity);
    assert_eq!(error.usage(), Some(8));
}

fn make_fifo(path: &std::path::Path) {
    let made = std::process::Command::new("mkfifo")
        .arg("-m")
        .arg("600")
        .arg(path)
        .status()
        .unwrap();
    assert!(made.success(), "mkfifo failed");
}

#[test]
fn read_rejects_missing_corrupt_oversized_and_fifo_swapped_objects() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);

    for (key, swap, expected) in [
        (
            "missing",
            (|path: &std::path::Path| fs::remove_file(path).unwrap()) as fn(&std::path::Path),
            ArtifactErrorKind::MissingObject,
        ),
        (
            "corrupt",
            |path: &std::path::Path| fs::write(path, b"wrong").unwrap(),
            ArtifactErrorKind::CorruptObject,
        ),
        (
            "fifo-swap",
            |path: &std::path::Path| {
                fs::remove_file(path).unwrap();
                make_fifo(path);
            },
            ArtifactErrorKind::MissingObject,
        ),
        (
            "oversize",
            |path: &std::path::Path| fs::write(path, vec![b'z'; 64 * MIB + 1]).unwrap(),
            ArtifactErrorKind::CorruptObject,
        ),
    ] {
        let handle = store
            .ingest_artifact(request(key, format!("{key} payload").into_bytes()))
            .unwrap();
        swap(&artifact_path(root.path(), &handle.digest));
        assert_eq!(
            store.read_artifact(&handle).unwrap_err().kind(),
            expected,
            "{key}"
        );
    }
}

#[test]
fn read_rejects_malformed_digests_without_path_derivation() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();

    for digest in ["abc".to_string(), format!("{}g", "a".repeat(63))] {
        let handle = ArtifactHandle {
            digest,
            evidence_id: "untrusted".to_string(),
        };
        assert_eq!(
            store.read_artifact(&handle).unwrap_err().kind(),
            ArtifactErrorKind::InvalidInput
        );
    }
}

#[test]
fn eligibility_matrix_includes_secret_unknown_and_tombstone() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let normal = store
        .ingest_artifact(request("normal", b"public".to_vec()))
        .unwrap();
    let mut sensitive_request = request("sensitive", b"private".to_vec());
    sensitive_request.asserted_sensitivity = Sensitivity::Sensitive;
    let sensitive = store.ingest_artifact(sensitive_request).unwrap();
    let mut secret_request = request("secret", b"classified".to_vec());
    secret_request.asserted_sensitivity = Sensitivity::Secret;
    let secret = store.ingest_artifact(secret_request).unwrap();

    assert_eq!(
        store
            .artifact_eligibility(&normal, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEligibility::Allowed
    );
    assert_eq!(
        store
            .artifact_eligibility(&sensitive, ArtifactDestination::Local)
            .unwrap(),
        ArtifactEligibility::Allowed
    );
    assert_eq!(
        store
            .artifact_eligibility(&sensitive, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEligibility::Denied(EligibilityDeniedReason::SensitiveRemote)
    );
    assert_eq!(
        store
            .artifact_eligibility(&secret, ArtifactDestination::Local)
            .unwrap(),
        ArtifactEligibility::Denied(EligibilityDeniedReason::Secret)
    );
    assert_eq!(
        store
            .artifact_eligibility(&secret, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEligibility::Denied(EligibilityDeniedReason::Secret)
    );
    let unknown = ArtifactHandle {
        digest: "a".repeat(64),
        evidence_id: "absent".to_string(),
    };
    assert_eq!(
        store
            .artifact_eligibility(&unknown, ArtifactDestination::Local)
            .unwrap(),
        ArtifactEligibility::Allowed
    );
    assert_eq!(
        store
            .artifact_eligibility(&unknown, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEligibility::Denied(EligibilityDeniedReason::UnknownSensitive)
    );

    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    let commit_seq: i64 = connection
        .query_row("SELECT MAX(commit_seq) FROM commit_log", [], |row| {
            row.get(0)
        })
        .unwrap();
    connection.execute(
        "INSERT INTO artifact_purge_tombstones(artifact_digest,artifact_reference,operator_id,reason,purged_at,commit_seq) VALUES (?1,?2,'operator','test',1,?3)",
        params![normal.digest, format!("objects/{}/{}", &normal.digest[..2], &normal.digest[2..]), commit_seq],
    ).unwrap();
    assert_eq!(
        store
            .artifact_eligibility(&normal, ArtifactDestination::Local)
            .unwrap(),
        ArtifactEligibility::Denied(EligibilityDeniedReason::Tombstoned)
    );
    assert_eq!(
        store
            .artifact_eligibility(&normal, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEligibility::Denied(EligibilityDeniedReason::Tombstoned)
    );
    assert_eq!(
        store
            .ingest_artifact(request("tombstone-reingest", b"public".to_vec()))
            .unwrap_err()
            .kind(),
        ArtifactErrorKind::ReAdmissionBlocked
    );
}

#[test]
fn egress_facts_carry_the_eligibility_verdict_and_the_stored_class() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let mut checked = 0;
    for (index, &sensitivity) in Sensitivity::ALL.iter().enumerate() {
        for (offset, &egress) in ProviderEgress::ALL.iter().enumerate() {
            let key = format!("class-{index}-{offset}");
            let mut ingest = request(&key, format!("payload {key}").into_bytes());
            ingest.asserted_sensitivity = sensitivity;
            ingest.provider_egress = egress;
            let handle = store.ingest_artifact(ingest).unwrap();
            for &destination in ArtifactDestination::ALL {
                let facts = store.artifact_egress_facts(&handle, destination).unwrap();
                assert_eq!(
                    facts,
                    ArtifactEgressFacts {
                        eligibility: store.artifact_eligibility(&handle, destination).unwrap(),
                        stored_class: Some((sensitivity, egress)),
                    },
                    "{sensitivity:?} {egress:?} to {destination:?}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(
        checked,
        Sensitivity::ALL.len() * ProviderEgress::ALL.len() * ArtifactDestination::ALL.len()
    );

    // Two references over the same bytes fold to the stricter class.
    let payload = b"shared bytes".to_vec();
    let merged = store
        .ingest_artifact(request("merged-normal", payload.clone()))
        .unwrap();
    let mut stricter = request("merged-sensitive", payload);
    stricter.asserted_sensitivity = Sensitivity::Sensitive;
    stricter.provider_egress = ProviderEgress::LocalOnly;
    let second = store.ingest_artifact(stricter).unwrap();
    assert_eq!(second.digest, merged.digest);
    assert_eq!(
        fs::read_dir(artifact_path(root.path(), &merged.digest).parent().unwrap())
            .unwrap()
            .count(),
        1
    );
    for handle in [&merged, &second] {
        assert_eq!(
            store
                .artifact_egress_facts(handle, ArtifactDestination::Remote)
                .unwrap(),
            ArtifactEgressFacts {
                eligibility: ArtifactEligibility::Denied(EligibilityDeniedReason::SensitiveRemote),
                stored_class: Some((Sensitivity::Sensitive, ProviderEgress::LocalOnly)),
            }
        );
    }

    let other_payload = b"same public bytes".to_vec();
    let open = store
        .ingest_artifact(request("egress-open", other_payload.clone()))
        .unwrap();
    let mut local_only = request("egress-local", other_payload);
    local_only.provider_egress = ProviderEgress::LocalOnly;
    store.ingest_artifact(local_only).unwrap();
    assert_eq!(
        store
            .artifact_egress_facts(&open, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEgressFacts {
            eligibility: ArtifactEligibility::Denied(EligibilityDeniedReason::ProviderRestricted),
            stored_class: Some((Sensitivity::Normal, ProviderEgress::LocalOnly)),
        }
    );

    let unknown = ArtifactHandle {
        digest: "a".repeat(64),
        evidence_id: "absent".to_string(),
    };
    for &destination in ArtifactDestination::ALL {
        assert_eq!(
            store.artifact_egress_facts(&unknown, destination).unwrap(),
            ArtifactEgressFacts {
                eligibility: store.artifact_eligibility(&unknown, destination).unwrap(),
                stored_class: None,
            }
        );
    }
    assert_eq!(
        store
            .artifact_egress_facts(&unknown, ArtifactDestination::Remote)
            .unwrap()
            .eligibility,
        ArtifactEligibility::Denied(EligibilityDeniedReason::UnknownSensitive)
    );
}

/// The scopes of three projects: W, X and Y.
fn three_projects() -> [ProjectScope; 3] {
    ["a", "b", "c"].map(|digit| ProjectScope::new(&digit.repeat(64)).unwrap())
}

/// [`request`] under the operation key that a route of `holder` gives the store.
fn held(holder: &ProjectScope, key: &str, payload: &[u8]) -> ArtifactIngestRequest {
    let mut ingest = request(key, payload.to_vec());
    ingest.intent.operation_key = format!("{}:artifact_ingest:{key}", holder.digest());
    ingest
}

type Facts = (ArtifactEligibility, Option<(Sensitivity, ProviderEgress)>);

/// What `project` reads of `handle`'s bytes for each destination: the verdict and the stored class.
fn read_by(store: &KernelStore, project: &ProjectScope, handle: &ArtifactHandle) -> [Facts; 3] {
    [
        ArtifactDestination::Local,
        ArtifactDestination::Remote,
        ArtifactDestination::ConfiguredModel,
    ]
    .map(|destination| {
        let facts = store.artifact_egress_facts_for(project, handle, destination);
        let facts = facts.unwrap();
        (facts.eligibility, facts.stored_class)
    })
}

const UNKNOWN: Facts = (
    ArtifactEligibility::Denied(EligibilityDeniedReason::UnknownSensitive),
    None,
);

/// The answer for bytes that nobody holds, for the three destinations of [`read_by`].
const NOBODYS: [Facts; 3] = [(ArtifactEligibility::Allowed, None), UNKNOWN, UNKNOWN];

const TOMBSTONED: [Facts; 3] = [(
    ArtifactEligibility::Denied(EligibilityDeniedReason::Tombstoned),
    None,
); 3];

fn purge(store: &KernelStore, handle: &ArtifactHandle) {
    let purged = store.delete_artifact(kernel::ArtifactDeletionRequest {
        intent: intent(&format!("purge-{}", handle.evidence_id), b"purge"),
        identity: kernel::ArtifactDeletionIdentity::Digest(handle.digest.clone()),
        kind: kernel::ArtifactDeletionKind::Purge,
        operator_id: Some("operator".to_string()),
        target_locator: Some("incident://made-up".to_string()),
        reason: Some("purged".to_string()),
        deleted_at: 1,
    });
    purged.unwrap();
}

/// A purge is told to a project that held the bytes, also where its reference had ended ahead of the purge, and to no
/// other: that one reads what it reads of bytes nobody holds. A reader that names a principal of the project reads as
/// the project does. It rejects a tombstone read by the digest alone, one that is hidden from every project or from one
/// whose reference ended first, and a holder compared with the reader's whole scope.
#[test]
fn tombstoned_is_told_to_a_project_that_held_the_bytes_alone() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let [w, x, y] = three_projects();
    let bytes = b"made-up bytes that two projects hold";
    let handle = store.ingest_artifact(held(&w, "w", bytes)).unwrap();
    store.ingest_artifact(held(&x, "x", bytes)).unwrap();
    retire(&store, "evidence-object-x");
    let ahead_of_it = read_by(&store, &y, &handle);
    purge(&store, &handle);
    let behind_it = read_by(&store, &y, &handle);
    assert_eq!([ahead_of_it, behind_it], [NOBODYS, NOBODYS]);
    assert_eq!(read_by(&store, &w, &handle), TOMBSTONED);
    assert_eq!(read_by(&store, &x, &handle), TOMBSTONED);
    let hers = w.with_entity("principal:hers");
    assert_eq!(read_by(&store, &hers, &handle), TOMBSTONED);
}

/// A project whose one reference to purged bytes had its address overwritten since reads them as bytes that nobody held, for
/// each destination: the store no longer says that the project had them. It rejects a purge that is told by anything but
/// the rows that name the bytes.
#[test]
fn a_purge_is_told_to_no_project_whose_address_was_overwritten() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let [w, _, _] = three_projects();
    let handle = hold(
        &store,
        &w,
        "w",
        b"made-up bytes purged and overwritten",
        OPEN,
    );
    purge(&store, &handle);
    assert_eq!(read_by(&store, &w, &handle), TOMBSTONED);
    assert_eq!(forget(&store, "forget", "evidence-object-w"), Ok(true));
    assert_eq!(read_by(&store, &w, &handle), NOBODYS);
}

/// A purge is told by a reference that still names the bytes: a project whose one ended reference had its address
/// overwritten ahead of the purge reads what it reads of bytes nobody holds, and the project whose reference stands is
/// told. It rejects a reader that finds a project's past reference by anything but the address.
#[test]
fn a_purge_is_told_by_no_reference_whose_address_was_overwritten() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let [w, x, _] = three_projects();
    let bytes = b"made-up bytes that one project had erased";
    let handle = store.ingest_artifact(held(&w, "w", bytes)).unwrap();
    store.ingest_artifact(held(&x, "x", bytes)).unwrap();
    retire(&store, "evidence-object-x");
    let forgot = forget(&store, "forget-x", "evidence-object-x");
    assert_eq!(forgot, Ok(true));
    purge(&store, &handle);
    assert_eq!(read_by(&store, &w, &handle), TOMBSTONED);
    assert_eq!(read_by(&store, &x, &handle), NOBODYS);
}

/// What a reference gave the project's other references to the bytes while it counted stays with them once its address
/// is overwritten, on either axis. It rejects an overwrite that gives the rows beside it their own classes back.
#[test]
fn an_overwritten_reference_leaves_its_class_on_the_references_beside_it() {
    let both = (Sensitivity::Secret, ProviderEgress::LocalOnly);
    for class in [LOCAL_ONLY, both] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let [w, _, _] = three_projects();
        let bytes = b"made-up bytes beside an overwritten reference";
        hold(&store, &w, "first", bytes, class);
        let handle = hold(&store, &w, "beside", bytes, OPEN);
        retire(&store, "evidence-object-first");
        let forgot = forget(&store, "forget", "evidence-object-first");
        assert_eq!(forgot, Ok(true));
        let [local, remote, _] = read_by(&store, &w, &handle);
        let denied = ArtifactEligibility::Denied;
        let expected = if class == both {
            [denied(EligibilityDeniedReason::Secret); 2]
        } else {
            let restricted = denied(EligibilityDeniedReason::ProviderRestricted);
            [ArtifactEligibility::Allowed, restricted]
        };
        assert_eq!(
            [local, remote],
            expected.map(|verdict| (verdict, Some(class)))
        );
    }
}

/// A class that is no text, as damage leaves one, is the strictest to the project whose row carries it, live or behind
/// a purge, and nothing to another. It rejects a read that decodes a row's class as text ahead of the holder.
#[test]
fn a_damaged_class_is_the_strictest_to_its_holder_and_nothing_to_another() {
    const DAMAGED: &str = "CAST(x'ff' AS TEXT)";
    for column in ["sensitivity_class", "provider_egress_class"] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let [w, x, _] = three_projects();
        let handle = store.ingest_artifact(held(&x, "x", b"made-up bytes under a damaged class"));
        let handle = handle.unwrap();
        let db = Connection::open(root.path().join("kernel.sqlite")).unwrap();
        let lay = |class: &str| {
            let lay = format!("UPDATE evidence_meta SET {column}={class}");
            assert_eq!(db.execute(&lay, []).unwrap(), 1);
        };
        // An evidence id that is no text fails the read that has to know whose the row is, live or behind a purge.
        let lay_id = |id: &str| {
            let lay = format!("UPDATE evidence_meta SET evidence_id={id}");
            assert_eq!(db.execute(&lay, []).unwrap(), 1);
        };
        let unread = || {
            lay_id(DAMAGED);
            let unread = store.artifact_egress_facts_for(&w, &handle, ArtifactDestination::Remote);
            lay_id("'evidence-x'");
            unread.unwrap_err().kind()
        };
        assert_eq!(unread(), ArtifactErrorKind::ReferenceUnavailable);
        lay(DAMAGED);
        let reason = if column == "sensitivity_class" {
            EligibilityDeniedReason::Secret
        } else {
            EligibilityDeniedReason::ProviderRestricted
        };
        let [_, remote, _] = read_by(&store, &x, &handle);
        assert_eq!(remote.0, ArtifactEligibility::Denied(reason));
        assert_eq!(read_by(&store, &w, &handle), NOBODYS, "{column}");
        // No purge runs over a damaged class, so the damage comes behind it.
        lay("''");
        purge(&store, &handle);
        assert_eq!(unread(), ArtifactErrorKind::ReferenceUnavailable);
        lay(DAMAGED);
        assert_eq!(read_by(&store, &x, &handle), TOMBSTONED, "{column}");
        assert_eq!(read_by(&store, &w, &handle), NOBODYS, "{column}");
    }
}

/// A class that is no text, as damage leaves one, enters no fold of another project's ingest and fails none, and the
/// holder's own next reference takes it as the strictest. It rejects a fold that decodes the classes of every row as
/// text, and one that passes over the damaged row.
#[test]
fn a_damaged_class_governs_its_holders_next_reference_alone() {
    for (column, strictest) in [
        ("sensitivity_class", SECRET_CLASS),
        ("provider_egress_class", LOCAL_ONLY),
    ] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let [w, x, _] = three_projects();
        let bytes = b"made-up bytes under a damaged class";
        hold(&store, &x, "x", bytes, OPEN);
        let db = Connection::open(root.path().join("kernel.sqlite")).unwrap();
        let lay = format!("UPDATE evidence_meta SET {column}=CAST(x'ff' AS TEXT)");
        assert_eq!(db.execute(&lay, []).unwrap(), 1);
        for (holder, key, class) in [(&w, "w", OPEN), (&x, "x-next", strictest)] {
            hold(&store, holder, key, bytes, OPEN);
            assert_eq!(class_of(root.path(), key), stored(class), "{column}, {key}");
        }
    }
}

/// A project's ended reference that was the stricter, on either axis, governs what it reads where the one live row of the
/// bytes names no holder: that row was not written by the project's ingest. Another project reads the row's own class. It
/// rejects a reader that rests on live rows alone.
#[test]
fn an_ended_reference_governs_a_live_row_of_no_readable_holder() {
    for class in [SECRET_CLASS, LOCAL_ONLY] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let [w, x, _] = three_projects();
        let bytes = b"made-up bytes behind an ended reference";
        let handle = store.ingest_artifact(request("unnamed", bytes.to_vec()));
        let handle = handle.unwrap();
        hold(&store, &w, "w", bytes, class);
        let governed = read_by(&store, &w, &handle);
        retire(&store, "evidence-object-w");
        assert_eq!(class_of(root.path(), "unnamed"), stored(OPEN));
        let open = (ArtifactEligibility::Allowed, Some(OPEN));
        assert_eq!(read_by(&store, &x, &handle), [open; 3]);
        // A reader that names no project is answered by every row's class.
        let of_all = store.artifact_egress_facts(&handle, ArtifactDestination::Remote);
        assert_eq!(of_all.unwrap().stored_class, Some(class));
        let behind_it = read_by(&store, &w, &handle);
        assert_eq!(behind_it, governed);
        assert_eq!(behind_it[0].1, Some(class));
        assert_ne!(behind_it[1].0, ArtifactEligibility::Allowed);
    }
}

/// A repeat with a stricter class stands for the row of its own holder: with another project as its holder it is refused
/// and writes nothing. Sent again with no holder it tightens every row, also where an equal class was committed for one
/// holder's rows before, and where a looser row came behind that. It rejects a receipt that answers for rows it never
/// tightened.
#[test]
fn a_repeat_tightens_the_rows_it_is_asked_about() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let [w, x, y] = three_projects();
    let bytes = b"made-up bytes of a repeated request";
    hold(&store, &w, "w", bytes, OPEN);
    hold(&store, &x, "x", bytes, OPEN);
    let repeat = declared(&w, "w", bytes, SECRET_CLASS);
    let tip = store.tip().unwrap();
    let of_another = store.ingest_artifact_held_by(repeat.clone(), &x);
    let refused = of_another.unwrap_err().kind();
    assert_eq!(refused, ArtifactErrorKind::ReferenceCommit);
    assert_eq!(store.tip().unwrap(), tip);
    store.ingest_artifact_held_by(repeat.clone(), &w).unwrap();
    let class = |key| class_of(root.path(), key);
    assert_eq!(
        (class("w"), class("x")),
        (stored(SECRET_CLASS), stored(OPEN))
    );
    store.ingest_artifact(repeat.clone()).unwrap();
    assert_eq!(class("x"), stored(SECRET_CLASS));
    hold(&store, &y, "y", bytes, OPEN);
    assert_eq!(class_of(root.path(), "y"), stored(OPEN));
    store.ingest_artifact(repeat).unwrap();
    assert_eq!(class_of(root.path(), "y"), stored(SECRET_CLASS));
}

/// A project whose every reference has ended reads what it reads of bytes nobody holds, whatever the live reference of
/// another project says. The later ingest writes its class onto the ended row too, so a fold over ended rows reads
/// `secret` here as a fold over the other project's live row does.
#[test]
fn a_project_whose_references_are_all_ended_reads_no_live_reference() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let [w, x, _] = three_projects();
    let bytes = b"made-up bytes that one project let go of";
    let handle = store.ingest_artifact(held(&w, "w", bytes)).unwrap();
    let open = Some((Sensitivity::Normal, ProviderEgress::RemoteAllowed));
    let allowed = [(ArtifactEligibility::Allowed, open); 3];
    assert_eq!(read_by(&store, &w, &handle), allowed);
    retire(&store, "evidence-object-w");
    let mut theirs = held(&x, "x", bytes);
    theirs.asserted_sensitivity = Sensitivity::Secret;
    store.ingest_artifact(theirs).unwrap();
    assert_eq!(read_by(&store, &w, &handle), NOBODYS);
    let secret = Some((Sensitivity::Secret, ProviderEgress::RemoteAllowed));
    let denied = ArtifactEligibility::Denied(EligibilityDeniedReason::Secret);
    assert_eq!(read_by(&store, &x, &handle), [(denied, secret); 3]);
}

/// The strictest of the project's own rows on each axis is what it reads, whichever row the store lists first, and
/// another project's stricter row beside them adds nothing. An ingest writes one class onto every row of its holder,
/// so the classes are laid by hand. It rejects a fold that ends at the first row it counts, or that passes over a row
/// which tightens one axis alone, and one that keeps another project's sensitivity out and lets its provider
/// restriction in.
#[test]
fn a_projects_own_rows_fold_to_the_strictest_on_each_axis() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let [w, x, _] = three_projects();
    let bytes = b"made-up bytes under differing classes";
    let handle = store.ingest_artifact(held(&w, "1", bytes)).unwrap();
    store.ingest_artifact(held(&x, "2", bytes)).unwrap();
    store.ingest_artifact(held(&w, "3", bytes)).unwrap();
    let db = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    let lay = |classes: [[&str; 2]; 3]| {
        for (id, [sensitivity, egress]) in ["evidence-1", "evidence-2", "evidence-3"]
            .into_iter()
            .zip(classes)
        {
            let laid = db.execute(
                "UPDATE evidence_meta SET sensitivity_class=?1,provider_egress_class=?2 WHERE evidence_id=?3",
                [sensitivity, egress, id],
            );
            assert_eq!(laid.unwrap(), 1);
        }
    };
    let (sensitive, local_only) = (["sensitive", "remote_allowed"], ["normal", "local_only"]);
    for [first, last] in [[sensitive, local_only], [local_only, sensitive]] {
        lay([first, ["secret", "local_only"], last]);
        let class = Some((Sensitivity::Sensitive, ProviderEgress::LocalOnly));
        let remote = ArtifactEligibility::Denied(EligibilityDeniedReason::SensitiveRemote);
        let folded = [
            (ArtifactEligibility::Allowed, class),
            (remote, class),
            (ArtifactEligibility::Allowed, class),
        ];
        assert_eq!(read_by(&store, &w, &handle), folded, "{first:?} first");
    }
    let normal = ["normal", "remote_allowed"];
    lay([normal, local_only, normal]);
    let open = Some((Sensitivity::Normal, ProviderEgress::RemoteAllowed));
    let allowed = [(ArtifactEligibility::Allowed, open); 3];
    assert_eq!(read_by(&store, &w, &handle), allowed);
    let restricted = ArtifactEligibility::Denied(EligibilityDeniedReason::ProviderRestricted);
    assert_eq!(read_by(&store, &x, &handle)[1].0, restricted);
}

/// A live reference whose row names no holder keeps its class for each project, and its purge is told to each: the
/// store cannot say whose it is, so it is hidden from nobody. It rejects a read that skips such a row, and a fold that
/// leaves one out once it has ended or writes a project's class onto it.
#[test]
fn a_reference_with_no_readable_holder_is_read_by_every_project() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let [w, x, y] = three_projects();
    let none_of_its_own = ProjectScope::new(&"9".repeat(64)).unwrap();
    let mut unnamed = request("unnamed", b"made-up bytes of no named holder".to_vec());
    unnamed.asserted_sensitivity = Sensitivity::Sensitive;
    let handle = store.ingest_artifact(unnamed).unwrap();
    let class = Some((Sensitivity::Sensitive, ProviderEgress::RemoteAllowed));
    let remote = ArtifactEligibility::Denied(EligibilityDeniedReason::SensitiveRemote);
    let sensitive = [
        (ArtifactEligibility::Allowed, class),
        (remote, class),
        (ArtifactEligibility::Allowed, class),
    ];
    for project in [&w, &x] {
        assert_eq!(read_by(&store, project, &handle), sensitive);
    }
    // The fold reads it ahead of this project's rows, by its id, and their stricter class governs as well.
    let bytes = b"made-up bytes of no named holder";
    hold(&store, &y, "y-local", bytes, LOCAL_ONLY);
    hold(&store, &y, "y-next", bytes, OPEN);
    let both = (Sensitivity::Sensitive, ProviderEgress::LocalOnly);
    assert_eq!(class_of(root.path(), "y-next"), stored(both));
    // Ended, it still governs a project's next reference, and nobody's ingest writes it.
    retire(&store, "evidence-object-unnamed");
    hold(&store, &w, "after", bytes, OPEN);
    let kept = (Sensitivity::Sensitive, ProviderEgress::RemoteAllowed);
    assert_eq!(class_of(root.path(), "after"), stored(kept));
    hold(&store, &x, "stricter", bytes, SECRET_CLASS);
    assert_eq!(class_of(root.path(), "unnamed"), stored(kept));
    purge(&store, &handle);
    for project in [&w, &x, &none_of_its_own] {
        assert_eq!(read_by(&store, project, &handle), TOMBSTONED);
    }
}

/// A sensitivity and a provider permission.
type Class = (Sensitivity, ProviderEgress);

const OPEN: Class = (Sensitivity::Normal, ProviderEgress::RemoteAllowed);
const SECRET_CLASS: Class = (Sensitivity::Secret, ProviderEgress::RemoteAllowed);
const LOCAL_ONLY: Class = (Sensitivity::Normal, ProviderEgress::LocalOnly);

/// [`held`] declared at `class`.
fn declared(
    holder: &ProjectScope,
    key: &str,
    payload: &[u8],
    class: Class,
) -> ArtifactIngestRequest {
    ArtifactIngestRequest {
        asserted_sensitivity: class.0,
        provider_egress: class.1,
        ..held(holder, key, payload)
    }
}

/// Ingests `payload` for `holder`, as its route does, declared at `class`.
fn hold(
    store: &KernelStore,
    holder: &ProjectScope,
    key: &str,
    payload: &[u8],
    class: Class,
) -> ArtifactHandle {
    let ingested = store.ingest_artifact_held_by(declared(holder, key, payload, class), holder);
    ingested.unwrap()
}

/// The class stored in the evidence row of `key`.
fn class_of(root: &std::path::Path, key: &str) -> (String, String) {
    let db = Connection::open(root.join("kernel.sqlite")).unwrap();
    db.query_row(
        "SELECT sensitivity_class,provider_egress_class FROM evidence_meta WHERE evidence_id=?1",
        [format!("evidence-{key}")],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap()
}

/// `class` as a row stores it.
fn stored((sensitivity, egress): Class) -> (String, String) {
    let egress = match egress {
        ProviderEgress::RemoteAllowed => "remote_allowed",
        ProviderEgress::LocalOnly => "local_only",
    };
    (sensitivity.as_str().to_owned(), egress.to_owned())
}

/// The object, the kind and the audited class of a change.
type Change = (String, String, Option<(String, String)>);

/// Each change that the outbox holds, which it then lets go of.
fn changes(store: &KernelStore) -> Vec<Change> {
    let pending = store.pending_outbox(64).unwrap();
    if let Some(last) = pending.last() {
        assert!(last.commit_boundary);
        store
            .mark_outbox_published_through(last.outbox_position, 1)
            .unwrap();
    }
    pending
        .iter()
        .map(|entry| {
            let change: serde_json::Value = serde_json::from_slice(&entry.payload).unwrap();
            let text = |value: &serde_json::Value| value.as_str().map(str::to_owned);
            let audit = &change["audit"];
            let class = text(&audit["sensitivity"]).zip(text(&audit["provider_egress"]));
            let kind = text(&change["change_kind"]).unwrap();
            (entry.object_id.clone(), kind, class)
        })
        .collect()
}

/// A project's class for its bytes stands behind each road by which it could be lowered: a laxer reference, one that
/// another principal of the project writes, a replay of the stricter ingest with a laxer class, the retirement, the
/// deletion and the expiry of the stricter reference, and a reopen. The project's next reference is born under it. It
/// rejects a fold over live rows alone, one that ends with the stricter reference, and one by the writer's whole scope.
#[test]
fn a_holder_cannot_lower_its_own_class() {
    let [w, _, _] = three_projects();
    let hers = w.clone().with_entity("principal:hers");
    let bytes = b"made-up bytes that one project declared strictly";
    for class in [SECRET_CLASS, LOCAL_ONLY] {
        for road in [
            "a laxer reference",
            "another principal's",
            "a replay",
            "a retirement",
            "a deletion",
            "an expiry",
            "a reopen",
        ] {
            let case = format!("{road} behind {class:?}");
            let root = tempfile::tempdir().unwrap();
            let mut store = KernelStore::open(root.path()).unwrap();
            seed_domain(&store);
            let mut strict = declared(&w, "strict", bytes, class);
            let until = i64::MAX - 1;
            strict.retention_class = "harness_capture".to_owned();
            strict.retain_until = Some(until);
            store.ingest_artifact_held_by(strict.clone(), &w).unwrap();
            let mut writer = &w;
            match road {
                "a laxer reference" => {}
                "another principal's" => writer = &hers,
                "a replay" => {
                    (strict.asserted_sensitivity, strict.provider_egress) = OPEN;
                    store.ingest_artifact_held_by(strict, &w).unwrap();
                }
                "a retirement" => retire(&store, "evidence-object-strict"),
                "a deletion" => {
                    let deleted = store.delete_artifact(kernel::ArtifactDeletionRequest {
                        intent: intent("delete", b"delete"),
                        identity: kernel::ArtifactDeletionIdentity::EvidenceId(
                            "evidence-strict".to_owned(),
                        ),
                        kind: kernel::ArtifactDeletionKind::Delete,
                        operator_id: None,
                        target_locator: None,
                        reason: None,
                        deleted_at: 1,
                    });
                    deleted.unwrap();
                }
                "an expiry" => {
                    assert_eq!(store.expire_harness_captures(until).unwrap().retired, 1);
                }
                "a reopen" => {
                    drop(store);
                    store = KernelStore::open(root.path()).unwrap();
                }
                _ => unreachable!("{road}"),
            }
            let later = hold(&store, writer, "later", bytes, OPEN);
            for key in ["strict", "later"] {
                assert_eq!(class_of(root.path(), key), stored(class), "{case}, {key}");
            }
            let answers = read_by(&store, &w, &later);
            assert_eq!(answers.map(|(_, read)| read), [Some(class); 3], "{case}");
        }
    }
}

/// Another project's reference to the same bytes, stricter on either axis, writes no change of this project's object:
/// the outbox holds that reference's own insert alone, this project's rows keep their class, live and ended, and it is
/// answered as before, also behind the retirement of the other's. Its next reference is born under its own class. The
/// project's own stricter reference is the control: each live row of its own is reclassified, and none of the other's.
/// It rejects a fold by holder whose write is by digest, and a fold by digest whose write is the holder's.
#[test]
fn another_holders_reference_changes_no_answer_and_writes_no_change() {
    let insert = |key: &str| (format!("evidence-object-{key}"), "insert".to_owned(), None);
    let [w, x, _] = three_projects();
    let bytes = b"made-up bytes that two projects hold under two classes";
    for class in [
        (Sensitivity::Sensitive, ProviderEgress::RemoteAllowed),
        SECRET_CLASS,
        LOCAL_ONLY,
    ] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        hold(&store, &w, "ended", bytes, OPEN);
        retire(&store, "evidence-object-ended");
        let handle = hold(&store, &w, "w", bytes, OPEN);
        changes(&store);
        let holds = |state: &str| {
            for key in ["ended", "w"] {
                let row = class_of(root.path(), key);
                assert_eq!(row, stored(OPEN), "{class:?}, {state}, {key}");
            }
            let allowed = [(ArtifactEligibility::Allowed, Some(OPEN)); 3];
            assert_eq!(read_by(&store, &w, &handle), allowed, "{class:?}, {state}");
        };

        hold(&store, &x, "x", bytes, class);
        assert_eq!(changes(&store), [insert("x")], "{class:?}");
        holds("the other holds them");
        assert_eq!(class_of(root.path(), "x"), stored(class));
        retire(&store, "evidence-object-x");
        changes(&store);
        holds("the other's reference ended");
        hold(&store, &w, "again", bytes, OPEN);
        assert_eq!(changes(&store), [insert("again")], "{class:?}");
        holds("declared again");
        assert_eq!(class_of(root.path(), "again"), stored(OPEN));

        hold(&store, &x, "x-lax", bytes, OPEN);
        changes(&store);
        let strictest = (Sensitivity::Secret, ProviderEgress::LocalOnly);
        hold(&store, &w, "strict", bytes, strictest);
        let classify = |key: &str| {
            let object = format!("evidence-object-{key}");
            (object, "classify".to_owned(), Some(stored(strictest)))
        };
        let own = [classify("again"), classify("w"), insert("strict")];
        assert_eq!(changes(&store), own, "{class:?}");
        assert_eq!(class_of(root.path(), "ended"), stored(strictest));
        for key in ["x", "x-lax"] {
            assert_eq!(class_of(root.path(), key), stored(class), "{key}");
        }
    }
}

/// A secret that a scan finds in one project's ingest makes that project's rows secret and no other's: in a payload,
/// whose redacted form another project holds, and in a media type beside bytes that are clean. The replay of a commit of
/// the build before finds one in bytes that stand stored, and those are secret for each holder, for a reference that
/// names none and for one that has ended. What else it declares stays with its own project, as the class of a replay
/// under the committed digest does, and a repeat of it writes nothing. It rejects a detected class that is written by
/// digest at each ingest, and a replay that tightens its own project's rows alone or gives the others its whole class.
#[test]
fn only_a_secret_found_in_stored_bytes_crosses_holders() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let [w, x, y] = three_projects();
    let token = short_token();

    let text = format!("made-up text with {token} in it").into_bytes();
    let theirs = hold(&store, &x, "x-text", &text, OPEN);
    assert_eq!(class_of(root.path(), "x-text"), stored(SECRET_CLASS));
    let redacted = store.read_artifact(&theirs).unwrap();
    assert_ne!(redacted, text);
    let own = hold(&store, &w, "w-text", &redacted, OPEN);
    assert_eq!(own.digest, theirs.digest);
    assert_eq!(class_of(root.path(), "w-text"), stored(OPEN));

    let clean = b"made-up clean bytes";
    hold(&store, &w, "w-clean", clean, OPEN);
    let mut typed = declared(&x, "x-clean", clean, OPEN);
    typed.media_type = format!("text/{token}");
    store.ingest_artifact_held_by(typed, &x).unwrap();
    assert_eq!(class_of(root.path(), "x-clean"), stored(SECRET_CLASS));
    assert_eq!(class_of(root.path(), "w-clean"), stored(OPEN));

    let raw = format!("upload with {token}, please").into_bytes();
    let earlier = |holder: Option<&ProjectScope>, key: &str| {
        let bytes = vec![b'x'; raw.len()];
        let first = match holder {
            Some(holder) => hold(&store, holder, key, &bytes, OPEN),
            None => store.ingest_artifact(request(key, bytes)).unwrap(),
        };
        committed_by_the_build_before(root.path(), &first, &raw)
    };
    let digest = earlier(Some(&x), "x-old");
    earlier(None, "unnamed-old");
    let y_old = hold(&store, &y, "y-old", &vec![b'x'; raw.len()], LOCAL_ONLY);
    committed_by_the_build_before(root.path(), &y_old, &raw);
    retire(&store, "evidence-object-y-old");
    earlier(Some(&w), "w-old");
    changes(&store);
    let replayed = ArtifactIngestRequest {
        intent: declared(&x, "x-old", &vec![b'x'; raw.len()], OPEN).intent,
        ..declared(&x, "x-old", &raw, LOCAL_ONLY)
    };
    let again = store.ingest_artifact_held_by(replayed.clone(), &x).unwrap();
    assert_eq!(again.digest, digest);
    let tip = store.tip().unwrap();
    let of_another = store.ingest_artifact_held_by(replayed.clone(), &w);
    let refused = of_another.unwrap_err().kind();
    assert_eq!(refused, ArtifactErrorKind::ReferenceCommit);
    assert_eq!(store.tip().unwrap(), tip);
    let both = (Sensitivity::Secret, ProviderEgress::LocalOnly);
    let expected = [
        ("unnamed-old", SECRET_CLASS),
        ("w-old", SECRET_CLASS),
        ("x-old", both),
    ];
    let classify = expected.map(|(key, class)| {
        let object = format!("evidence-object-{key}");
        (object, "classify".to_owned(), Some(stored(class)))
    });
    assert_eq!(changes(&store), classify);
    for (key, class) in expected.into_iter().chain([("y-old", both)]) {
        assert_eq!(class_of(root.path(), key), stored(class), "{key}");
    }
    let tip = store.tip().unwrap();
    store.ingest_artifact_held_by(replayed.clone(), &x).unwrap();
    assert_eq!(store.tip().unwrap(), tip);
    // A row that comes behind the repeat is not of its receipt: the next one writes it, and it alone.
    earlier(Some(&w), "w-late");
    assert_eq!(class_of(root.path(), "w-late"), stored(OPEN));
    changes(&store);
    store.ingest_artifact_held_by(replayed.clone(), &x).unwrap();
    let object = "evidence-object-w-late".to_owned();
    let late = (object, "classify".to_owned(), Some(stored(SECRET_CLASS)));
    assert_eq!(changes(&store), [late]);
    // Sent with no holder, the same repeat owes each row its provider permission as well.
    store.ingest_artifact(replayed).unwrap();
    for (key, _) in expected {
        assert_eq!(class_of(root.path(), key), stored(both), "{key}");
    }

    // The digests agree here, so nothing was found in stored bytes.
    let shared = b"made-up bytes that a replay declares secret";
    hold(&store, &w, "w-shared", shared, OPEN);
    hold(&store, &x, "x-shared", shared, OPEN);
    hold(&store, &x, "x-shared", shared, SECRET_CLASS);
    assert_eq!(class_of(root.path(), "x-shared"), stored(SECRET_CLASS));
    assert_eq!(class_of(root.path(), "w-shared"), stored(OPEN));
}

/// A row that an earlier build's fold left stricter than its project declared, laid here by hand, keeps that class, and
/// the project's next reference is born under it. Another project's row and its next reference are untouched. It rejects
/// a fold that leaves such rows out.
#[test]
fn old_rows_govern_their_own_workspaces_new_references() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let [w, x, _] = three_projects();
    let bytes = b"made-up bytes under an earlier build's class";
    hold(&store, &w, "w-old", bytes, OPEN);
    hold(&store, &x, "x-old", bytes, OPEN);
    let left = (Sensitivity::Secret, ProviderEgress::LocalOnly);
    let (sensitivity, egress) = stored(left);
    let db = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    let laid = db.execute(
        "UPDATE evidence_meta SET sensitivity_class=?1,provider_egress_class=?2
         WHERE evidence_id='evidence-w-old'",
        [sensitivity, egress],
    );
    assert_eq!(laid.unwrap(), 1);
    hold(&store, &w, "w-new", bytes, OPEN);
    hold(&store, &x, "x-new", bytes, OPEN);
    for (key, class) in [
        ("w-old", left),
        ("w-new", left),
        ("x-old", OPEN),
        ("x-new", OPEN),
    ] {
        assert_eq!(class_of(root.path(), key), stored(class), "{key}");
    }
}

/// The configured model is the destination a user chose for memory work. It
/// reads every stored class a local reader does, whatever the provider-egress
/// class, and is refused a secret and bytes that carry no stored class.
#[test]
fn the_configured_model_reads_every_class_short_of_secret() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let destination = ArtifactDestination::ConfiguredModel;
    assert!(!ArtifactDestination::ALL.contains(&destination));
    for (index, &sensitivity) in Sensitivity::ALL.iter().enumerate() {
        assert_eq!(
            sensitivity.denies_destination(destination),
            (sensitivity == Sensitivity::Secret).then_some(EligibilityDeniedReason::Secret),
            "{sensitivity:?}"
        );
        for (offset, &egress) in ProviderEgress::ALL.iter().enumerate() {
            let key = format!("configured-{index}-{offset}");
            let mut ingest = request(&key, format!("payload {key}").into_bytes());
            ingest.asserted_sensitivity = sensitivity;
            ingest.provider_egress = egress;
            let handle = store.ingest_artifact(ingest).unwrap();
            let want = if sensitivity == Sensitivity::Secret {
                ArtifactEligibility::Denied(EligibilityDeniedReason::Secret)
            } else {
                ArtifactEligibility::Allowed
            };
            assert_eq!(
                store.artifact_egress_facts(&handle, destination).unwrap(),
                ArtifactEgressFacts {
                    eligibility: want,
                    stored_class: Some((sensitivity, egress)),
                },
                "{sensitivity:?} {egress:?}"
            );
            // The remote rule is the one the stored class had before: only normal, remote-allowed bytes pass.
            assert_eq!(
                store
                    .artifact_eligibility(&handle, ArtifactDestination::Remote)
                    .unwrap()
                    == ArtifactEligibility::Allowed,
                sensitivity == Sensitivity::Normal && egress == ProviderEgress::RemoteAllowed,
                "{sensitivity:?} {egress:?} remote"
            );
        }
    }
    let unclassed = ArtifactHandle {
        digest: "b".repeat(64),
        evidence_id: "absent".to_string(),
    };
    assert_eq!(
        store
            .artifact_egress_facts(&unclassed, destination)
            .unwrap()
            .eligibility,
        ArtifactEligibility::Denied(EligibilityDeniedReason::UnknownSensitive)
    );
}

/// Repeated object ids and digests must produce the same per-candidate
/// results as one read per candidate, in candidate order.
#[test]
fn egress_candidates_line_up_by_index_when_ids_and_digests_repeat() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let normal = store
        .ingest_artifact(request("normal", b"public".to_vec()))
        .unwrap();
    let mut sensitive_request = request("sensitive", b"private".to_vec());
    sensitive_request.asserted_sensitivity = Sensitivity::Sensitive;
    let sensitive = store.ingest_artifact(sensitive_request).unwrap();
    let unknown_digest = "a".repeat(64);
    let normal_object = "evidence-object-normal".to_string();
    let sensitive_object = "evidence-object-sensitive".to_string();

    // "never-written" has no registry row; `unknown_digest` has no artifact.
    let candidates: Vec<(String, Option<String>)> = vec![
        (normal_object.clone(), Some(normal.digest.clone())),
        (sensitive_object.clone(), Some(sensitive.digest.clone())),
        (normal_object.clone(), Some(sensitive.digest.clone())),
        ("never-written".to_string(), Some(normal.digest.clone())),
        (sensitive_object, None),
        ("never-written".to_string(), Some(unknown_digest.clone())),
        (normal_object, Some(unknown_digest)),
    ];

    for &destination in ArtifactDestination::ALL {
        let (snapshot, batch) = store.egress_candidates(&candidates, destination).unwrap();
        assert_eq!(batch.len(), candidates.len(), "{destination:?}");
        for (index, candidate) in candidates.iter().enumerate() {
            let (single_snapshot, single) = store
                .egress_candidates(std::slice::from_ref(candidate), destination)
                .unwrap();
            assert_eq!(single_snapshot, snapshot, "{destination:?} #{index}");
            assert_eq!(batch[index], single[0], "{destination:?} #{index}");
        }
        assert_eq!(batch[0].state, batch[2].state, "{destination:?}");
        assert!(batch[0].state.is_some(), "{destination:?}");
        assert_eq!(batch[0].artifact, batch[3].artifact, "{destination:?}");
        assert_eq!(batch[1].artifact, batch[2].artifact, "{destination:?}");
        assert_eq!(batch[5].artifact, batch[6].artifact, "{destination:?}");
        assert_ne!(batch[0].artifact, batch[1].artifact, "{destination:?}");
        assert!(batch[3].state.is_none(), "{destination:?}");
        assert!(batch[4].artifact.is_none(), "{destination:?}");
    }
}

#[test]
fn commit_failure_cleans_reference_and_errors_never_leak_payload() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = format!("payload {SECRET}").into_bytes();
    let error = store
        .ingest_artifact_with_fault_for_test(
            request("fault", payload),
            ArtifactIngestFault::AfterEvents,
        )
        .unwrap_err();

    assert_eq!(error.kind(), ArtifactErrorKind::ReferenceCommit);
    assert!(!error.to_string().contains(SECRET));
    assert!(!format!("{error:?}").contains(SECRET));
    assert!(
        !tree_bytes(root.path())
            .windows(SECRET.len())
            .any(|window| window == SECRET.as_bytes()),
        "a failed commit left the raw payload on disk"
    );
    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM evidence_meta WHERE evidence_id='evidence-fault'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM artifact_ingestion_reservations",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
}

/// A first ingest that is durable and whose commit record's write failed answers a failure and keeps the object its
/// reference names; its repeat answers the handle.
#[test]
fn a_first_ingest_whose_commit_record_was_not_written_keeps_its_object() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let ingest = || store.ingest_artifact(request("unrecorded", b"unrecorded".to_vec()));
    let tip = store.tip().unwrap() + 1;
    store.fail_commit_record_writes_for_test(true);
    let refused = ingest().map_err(|error| error.kind());
    assert_eq!(refused.map(drop), Err(ArtifactErrorKind::ReferenceCommit));
    // Ahead of the repeat, which would put missing bytes back.
    let digest = format!("{:x}", Sha256::digest(b"unrecorded"));
    let object = artifact_path(root.path(), &digest);
    assert_eq!(fs::read(object).unwrap(), b"unrecorded");
    store.fail_commit_record_writes_for_test(false);
    let handle = ingest().unwrap();
    assert_eq!(store.tip().unwrap(), tip, "one reference");
    assert!(artifact_path(root.path(), &handle.digest).is_file());
}

#[test]
fn failed_repopulation_commit_keeps_invalidated_retained_object_bytes() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = b"retained dedup bytes".to_vec();
    let existing = store
        .ingest_artifact(request("dedup-existing", payload.clone()))
        .unwrap();
    invalidate_evidence(&store, root.path(), &existing.evidence_id);
    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    let commit_seq: i64 = connection
        .query_row(
            "SELECT created_commit_seq FROM evidence_meta WHERE evidence_id=?1",
            [&existing.evidence_id],
            |row| row.get(0),
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO capture_pins(
                 capture_pin_id,pin_kind,owner_id,commit_seq,lease_epoch,writer_epoch,
                 created_at,expires_at
             ) VALUES ('retained-pin','backup','test',?1,?2,?2,1,1000)",
            params![commit_seq, i64::try_from(store.lease_epoch()).unwrap()],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO capture_pin_refs(capture_pin_id,evidence_id,expires_at)
             VALUES ('retained-pin',?1,1000)",
            [&existing.evidence_id],
        )
        .unwrap();
    drop(connection);
    let object_path = artifact_path(root.path(), &existing.digest);
    fs::remove_file(&object_path).unwrap();
    assert!(!object_path.exists());

    let error = store
        .ingest_artifact_with_fault_for_test(
            request("dedup-failed", payload),
            ArtifactIngestFault::AfterEvents,
        )
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::ReferenceCommit);
    assert!(object_path.is_file());
}

#[test]
fn a_failed_ingest_removes_its_bytes_before_another_writer_can_take_over() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let fence_before: i64 = Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get(0),
        )
        .unwrap();

    // The ingest publishes new bytes and then fails. While the failed reference
    // is cleaned up, another connection tries to raise the fence between the
    // fence check and the unlink. The cleanup holds the write lock across both,
    // so the attempt finds the database busy and the fence is unchanged.
    let error = store
        .ingest_artifact_with_fault_for_test(
            request("taken-over", b"taken over".to_vec()),
            ArtifactIngestFault::TakeoverBeforeCleanupUnlink,
        )
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::IngestionFailClosed);
    let fence_after: i64 = Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        fence_after, fence_before,
        "another writer raised the fence between the cleanup's fence check and its unlink"
    );
    let digest = format!("{:x}", Sha256::digest(b"taken over"));
    assert!(
        !root
            .path()
            .join("artifacts/objects")
            .join(&digest[..2])
            .join(&digest[2..])
            .exists(),
        "the failed ingest left its bytes behind"
    );
}

#[test]
fn directory_sync_failure_latches_ingestion_but_keeps_reads_available() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let healthy = store
        .ingest_artifact(request("before-fault", b"healthy".to_vec()))
        .unwrap();

    let error = store
        .ingest_artifact_with_fault_for_test(
            request("fsync-fault", b"faulted".to_vec()),
            ArtifactIngestFault::AfterDirectorySync,
        )
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::IngestionFailClosed);
    assert_eq!(
        store
            .ingest_artifact(request("after-fault", b"blocked".to_vec()))
            .unwrap_err()
            .kind(),
        ArtifactErrorKind::IngestionFailClosed
    );
    assert_eq!(store.read_artifact(&healthy).unwrap(), b"healthy");

    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM evidence_meta WHERE evidence_id='evidence-fsync-fault'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
}

#[test]
fn reopen_reclaims_stale_temps() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    drop(store);
    let stale = root.path().join("artifacts/tmp/.stale.tmp");
    fs::write(&stale, b"stale").unwrap();
    fs::set_permissions(&stale, fs::Permissions::from_mode(0o600)).unwrap();

    let _store = KernelStore::open(root.path()).unwrap();
    assert!(!stale.exists());
}

fn staged_entries(root: &std::path::Path) -> usize {
    fs::read_dir(root.join("artifacts/tmp")).unwrap().count()
}

fn published_objects(root: &std::path::Path) -> Vec<String> {
    let mut names = Vec::new();
    let mut pending = vec![root.join("artifacts/objects")];
    while let Some(path) = pending.pop() {
        for entry in fs::read_dir(path).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                pending.push(entry.path());
            } else {
                names.push(entry.file_name().into_string().unwrap());
            }
        }
    }
    names.sort();
    names
}

fn reservation_count(root: &std::path::Path) -> i64 {
    Connection::open(root.join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM artifact_ingestion_reservations",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

#[test]
fn repeated_fence_loss_stages_no_surviving_payload() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    store.invalidate_writer_fence_for_test().unwrap();

    for attempt in 0..3 {
        let error = store
            .ingest_artifact(request(&format!("fence-{attempt}"), vec![b'p'; 4 * 1024]))
            .unwrap_err();
        assert_eq!(error.kind(), ArtifactErrorKind::ReferenceCommit);
    }

    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(published_objects(root.path()), Vec::<String>::new());
}

#[test]
fn replayed_intent_returns_the_committed_reference() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = b"replayed payload".to_vec();

    let first = store
        .ingest_artifact(request("replay", payload.clone()))
        .unwrap();
    let second = store.ingest_artifact(request("replay", payload)).unwrap();

    assert_eq!(second.digest, first.digest);
    assert_eq!(second.evidence_id, first.evidence_id);
    assert_eq!(
        store.read_artifact(&second).unwrap(),
        b"replayed payload".to_vec()
    );
    assert_eq!(published_objects(root.path()).len(), 1);
    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(reservation_count(root.path()), 0);
}

#[test]
fn replayed_intent_over_different_bytes_publishes_no_unreferenced_object() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let pinned = format!("{:x}", Sha256::digest(b"pinned-request"));

    let mut first = request("replay-mismatch", b"committed bytes".to_vec());
    first.intent.request_digest = pinned.clone();
    let handle = store.ingest_artifact(first).unwrap();
    let published = published_objects(root.path());

    let mut second = request("replay-mismatch", b"divergent bytes".to_vec());
    second.intent.request_digest = pinned;
    second.evidence_id = "evidence-replay-divergent".to_string();
    second.object_id = "evidence-object-replay-divergent".to_string();
    let error = store.ingest_artifact(second).unwrap_err();

    assert_eq!(error.kind(), ArtifactErrorKind::InvalidInput);
    assert_eq!(published_objects(root.path()), published);
    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(reservation_count(root.path()), 0);
    assert_eq!(
        store.read_artifact(&handle).unwrap(),
        b"committed bytes".to_vec()
    );
}

/// Puts `bytes` in the place of what `handle` names, as a build whose scanner left them so
/// committed them, and returns their digest. `bytes` are as many as the object holds. The row
/// names no scanner, as each row of the build before.
fn committed_by_the_build_before(
    root: &std::path::Path,
    handle: &ArtifactHandle,
    bytes: &[u8],
) -> String {
    let digest = format!("{:x}", Sha256::digest(bytes));
    let (now, then) = (
        artifact_path(root, &handle.digest),
        artifact_path(root, &digest),
    );
    let mode = fs::metadata(&now).unwrap().permissions();
    fs::remove_file(&now).unwrap();
    plant_shard_entry(root, &digest, |path| fs::write(path, bytes).unwrap());
    fs::set_permissions(&then, mode).unwrap();
    let changed = Connection::open(root.join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE evidence_meta SET artifact_digest=?2,artifact_reference=?3,detector_version=NULL
             WHERE evidence_id=?1 AND byte_length=?4",
            params![
                handle.evidence_id,
                digest,
                format!("objects/{}/{}", &digest[..2], &digest[2..]),
                i64::try_from(bytes.len()).unwrap()
            ],
        )
        .unwrap();
    assert_eq!(changed, 1);
    digest
}

/// A token whose placeholder is longer than itself.
fn short_token() -> String {
    ["ya29.", "a0AfH6SMBq7Zt3Kp1Lm9"].concat()
}

/// A payload is committed by a build whose scanner leaves a token in it, and its request comes
/// again after the upgrade. The commit is acknowledged under its own digest, whose bytes are
/// denied as secret from then on, and nothing is published beside it. Other bytes under the
/// same intent are still refused.
#[test]
fn a_payload_the_build_before_committed_is_replayed_under_its_digest() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let token = short_token();
    let raw = format!("upload with {token}, please").into_bytes();
    let sent = |payload: Vec<u8>| ArtifactIngestRequest {
        intent: intent("upgrade", &raw),
        ..request("upgrade", payload)
    };
    let first = store.ingest_artifact(sent(vec![b'x'; raw.len()])).unwrap();
    let digest = committed_by_the_build_before(root.path(), &first, &raw);
    let published = published_objects(root.path());

    let again = store.ingest_artifact(sent(raw.clone())).unwrap();
    assert_eq!(again.digest, digest);
    assert_eq!(again.evidence_id, first.evidence_id);
    assert_eq!(
        store
            .artifact_eligibility(&again, ArtifactDestination::Local)
            .unwrap(),
        ArtifactEligibility::Denied(EligibilityDeniedReason::Secret)
    );

    let other = format!("download with {token}, please").into_bytes();
    let error = store.ingest_artifact(sent(other)).unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::InvalidInput);

    assert_eq!(published_objects(root.path()), published);
    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(reservation_count(root.path()), 0);

    // The class is merged already, so nothing would be written: the fence is asked all the same.
    store.invalidate_writer_fence_for_test().unwrap();
    let error = store.ingest_artifact(sent(raw.clone())).unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::ReferenceCommit);
}

/// The bytes of such a commit are read before it is acknowledged, as on every other replay. Where
/// they are damaged the request is refused, and nothing is published or replaced.
#[test]
fn a_damaged_payload_of_the_build_before_is_not_acknowledged() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let raw = format!("upload with {}, please", short_token()).into_bytes();
    let sent = |payload: Vec<u8>| ArtifactIngestRequest {
        intent: intent("damaged", &raw),
        ..request("damaged", payload)
    };
    let first = store.ingest_artifact(sent(vec![b'x'; raw.len()])).unwrap();
    let digest = committed_by_the_build_before(root.path(), &first, &raw);
    let published = published_objects(root.path());
    let object = artifact_path(root.path(), &digest);

    for damaged in [
        raw[..raw.len() - 1].to_vec(),
        vec![b'x'; raw.len()],
        Vec::new(),
    ] {
        fs::write(&object, &damaged).unwrap();
        let error = store.ingest_artifact(sent(raw.clone())).unwrap_err();
        assert_eq!(error.kind(), ArtifactErrorKind::CorruptObject);
        assert_eq!(fs::read(&object).unwrap(), damaged);
    }
    assert_eq!(published_objects(root.path()), published);
    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(reservation_count(root.path()), 0);

    fs::write(&object, &raw).unwrap();
    let again = store.ingest_artifact(sent(raw.clone())).unwrap();
    assert_eq!(again.digest, digest);
}

/// Where the object of such a commit is gone the request is told so: nothing is staged in its
/// place, since the bytes that came can hold a credential. A purged digest is named as purged,
/// also once its object is unlinked.
#[test]
fn an_absent_payload_of_the_build_before_is_named_and_not_written_again() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let raw = format!("upload with {}, please", short_token()).into_bytes();
    let sent = |payload: Vec<u8>| ArtifactIngestRequest {
        intent: intent("absent", &raw),
        ..request("absent", payload)
    };
    let first = store.ingest_artifact(sent(vec![b'x'; raw.len()])).unwrap();
    let digest = committed_by_the_build_before(root.path(), &first, &raw);
    fs::remove_file(artifact_path(root.path(), &digest)).unwrap();
    let staged = store.staged_artifacts_for_test();

    let error = store.ingest_artifact(sent(raw.clone())).unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::MissingObject);

    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "INSERT INTO artifact_purge_tombstones(artifact_digest,artifact_reference,operator_id,reason,purged_at,commit_seq)
             SELECT ?1,?2,'operator','test',1,MAX(commit_seq) FROM commit_log",
            params![digest, format!("objects/{}/{}", &digest[..2], &digest[2..])],
        )
        .unwrap();
    let error = store.ingest_artifact(sent(raw.clone())).unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::ReAdmissionBlocked);

    assert_eq!(store.staged_artifacts_for_test(), staged);
    assert!(published_objects(root.path()).is_empty());
    assert_eq!(reservation_count(root.path()), 0);
}

/// The answer to such a request rests on the receipt of that commit, so it is given only behind
/// the record of the tip: by a replay that finds its class merged and commits nothing, and by a
/// refusal.
#[test]
fn a_replay_of_the_build_before_is_answered_behind_the_record_of_the_tip() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let raw = format!("upload with {}, please", short_token()).into_bytes();
    let sent = |payload: Vec<u8>| ArtifactIngestRequest {
        intent: intent("recorded", &raw),
        ..request("recorded", payload)
    };
    let first = store.ingest_artifact(sent(vec![b'x'; raw.len()])).unwrap();
    let digest = committed_by_the_build_before(root.path(), &first, &raw);
    let (object, aside) = (
        artifact_path(root.path(), &digest),
        root.path().join("aside"),
    );
    let merged = store.tip().unwrap() + 1;

    // The first attempt merges the class in a commit that is durable and not recorded. The second
    // has nothing left to commit, and the third would name the object as missing.
    store.fail_commit_record_writes_for_test(true);
    for attempt in ["the merge of the class", "its repeat", "its object gone"] {
        if attempt == "its object gone" {
            fs::rename(&object, &aside).unwrap();
        }
        let error = store.ingest_artifact(sent(raw.clone())).unwrap_err();
        assert_eq!(
            error.kind(),
            ArtifactErrorKind::ReferenceCommit,
            "{attempt}"
        );
        assert_eq!(store.tip().unwrap(), merged, "{attempt}");
    }
    store.fail_commit_record_writes_for_test(false);

    let error = store.ingest_artifact(sent(raw.clone())).unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::MissingObject);
    let record = fs::read(root.path().join("acknowledged-commits")).unwrap();
    let slot = |at: usize| i64::from_le_bytes(record[at..at + 8].try_into().unwrap());
    assert_eq!(slot(0).max(slot(16)), merged);

    fs::rename(&aside, &object).unwrap();
    let again = store.ingest_artifact(sent(raw.clone())).unwrap();
    assert_eq!(again.digest, digest);
    assert_eq!(store.tip().unwrap(), merged, "the replay commits nothing");
}

/// An operation of another kind can name evidence that an earlier commit wrote. Its receipt proves no
/// ingest: a request under its intent is refused, though its bytes are those of the evidence, whose
/// class stays. This holds for a row of this build and for one of the build before.
#[test]
fn a_receipt_that_names_evidence_of_another_commit_replays_no_ingest() {
    for by_the_build_before in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let raw = format!("upload with {}, please", short_token()).into_bytes();
        let neutral = vec![b'x'; raw.len()];
        let mut written = store
            .ingest_artifact(request("written", neutral.clone()))
            .unwrap();
        let payload = if by_the_build_before {
            written.digest = committed_by_the_build_before(root.path(), &written, &raw);
            raw
        } else {
            neutral
        };
        let named = ArtifactIngestRequest {
            asserted_sensitivity: Sensitivity::Secret,
            ..request("named", payload)
        };
        store
            .commit(named.intent.clone(), |_| Ok(written.evidence_id.clone()))
            .unwrap();
        let (tip, published) = (store.tip().unwrap(), published_objects(root.path()));

        let error = store.ingest_artifact(named).unwrap_err();
        assert_eq!(
            error.kind(),
            ArtifactErrorKind::InvalidInput,
            "{by_the_build_before}"
        );
        assert_eq!(
            store
                .artifact_eligibility(&written, ArtifactDestination::Local)
                .unwrap(),
            ArtifactEligibility::Allowed
        );
        assert_eq!(store.tip().unwrap(), tip);
        assert_eq!(published_objects(root.path()), published);
        assert_eq!(staged_entries(root.path()), 0);
        assert_eq!(reservation_count(root.path()), 0);
    }
}

/// This build stored a text that held the placeholder of a token. The request comes again with
/// the token in its place, of which the build before left that very text. The row is no row of
/// that build, so these are other bytes under the same intent, and the class of the first stays.
/// The same row without the mark of this build is taken for one of that build.
#[test]
fn a_row_this_build_wrote_is_no_commit_of_the_build_before() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let sentence = |token: &str| format!("Upload with {token}, please.").into_bytes();
    let stored = sentence("<REDACTED:secret>Rc6Hd0J");
    let edited = sentence(&["glpat-", "q8Zt3Kp1Lm9Xw2Vb7Ny4", "Rc6Hd0J"].concat());
    let sent = |payload: &[u8]| ArtifactIngestRequest {
        intent: intent("marked", &stored),
        ..request("marked", payload.to_vec())
    };
    let class = |handle: &ArtifactHandle| {
        store
            .artifact_eligibility(handle, ArtifactDestination::Local)
            .unwrap()
    };
    let first = store.ingest_artifact(sent(&stored)).unwrap();
    assert_eq!(first.digest, format!("{:x}", Sha256::digest(&stored)));
    let published = published_objects(root.path());

    let error = store.ingest_artifact(sent(&edited)).unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::InvalidInput);
    assert_eq!(class(&first), ArtifactEligibility::Allowed);
    assert_eq!(published_objects(root.path()), published);
    assert_eq!(store.earlier_payload_scans_for_test(), 0);

    Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .execute("UPDATE evidence_meta SET detector_version=NULL", [])
        .unwrap();
    assert_eq!(store.ingest_artifact(sent(&edited)).unwrap(), first);
    assert_eq!(
        class(&first),
        ArtifactEligibility::Denied(EligibilityDeniedReason::Secret)
    );
    assert_eq!(store.earlier_payload_scans_for_test(), 1);
}

/// A payload with a token in it that comes for the first time, or again to this build, is
/// scanned by the rules of this build alone.
#[test]
fn a_payload_no_build_before_committed_is_not_scanned_as_it_did() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let raw = format!("upload with {}, please", short_token()).into_bytes();
    let first = store
        .ingest_artifact(request("first", raw.clone()))
        .unwrap();
    assert_eq!(store.ingest_artifact(request("first", raw)).unwrap(), first);
    assert_eq!(store.earlier_payload_scans_for_test(), 0);
}

/// The placeholder takes a payload of the full size past the cap. That is no matter to a commit
/// the build before made of it, and a new request is refused.
#[test]
fn a_payload_that_redaction_takes_past_the_cap_is_still_replayed() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let line = format!("upload with {}, please", short_token());
    let (raw, _) = large_text_payload(MAX_PAYLOAD_BYTES, 40 * MIB, &line);
    let (neutral, _) = large_text_payload(MAX_PAYLOAD_BYTES, 0, "first");
    let first = store
        .ingest_artifact(ArtifactIngestRequest {
            intent: intent("full", &raw),
            ..request("full", neutral)
        })
        .unwrap();
    let digest = committed_by_the_build_before(root.path(), &first, &raw);

    let again = store.ingest_artifact(request("full", raw.clone())).unwrap();
    assert_eq!(again.digest, digest);
    let error = store.ingest_artifact(request("new", raw)).unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::PayloadTooLarge);
}

#[test]
fn invalidated_classification_still_restricts_re_admission_of_identical_bytes() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = b"classified by assertion".to_vec();

    let mut asserted = request("classified", payload.clone());
    asserted.asserted_sensitivity = Sensitivity::Secret;
    let first = store.ingest_artifact(asserted).unwrap();
    invalidate_evidence(&store, root.path(), &first.evidence_id);

    let mut relaxed = request("reclassified", payload);
    relaxed.asserted_sensitivity = Sensitivity::Normal;
    let second = store.ingest_artifact(relaxed).unwrap();

    assert_eq!(second.digest, first.digest);
    assert_eq!(
        store
            .artifact_eligibility(&second, ArtifactDestination::Local)
            .unwrap(),
        ArtifactEligibility::Denied(EligibilityDeniedReason::Secret)
    );
}

#[test]
fn malformed_intent_digest_is_rejected_before_staging() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);

    let mut malformed = request("malformed-intent", b"payload".to_vec());
    malformed.intent.request_digest = "not-a-digest".to_string();
    let error = store.ingest_artifact(malformed).unwrap_err();

    assert_eq!(error.kind(), ArtifactErrorKind::InvalidInput);
    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(published_objects(root.path()), Vec::<String>::new());
    assert_eq!(reservation_count(root.path()), 0);
}

#[test]
fn uninspectable_payload_never_persists_a_recognized_secret() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let mut payload = vec![0xff, 0xfe];
    payload.extend_from_slice(format!("prefix {SECRET} suffix").as_bytes());

    let error = store
        .ingest_artifact(request("binary-secret", payload))
        .unwrap_err();

    assert_eq!(error.kind(), ArtifactErrorKind::UnredactableSecret);
    assert!(!format!("{error}").contains(SECRET));
    assert!(
        !tree_bytes(root.path())
            .windows(SECRET.len())
            .any(|window| window == SECRET.as_bytes())
    );
    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(published_objects(root.path()), Vec::<String>::new());
}

fn plant_shard_entry(root: &std::path::Path, digest: &str, plant: impl FnOnce(&std::path::Path)) {
    let shard = root.join("artifacts/objects").join(&digest[..2]);
    fs::create_dir_all(&shard).unwrap();
    fs::set_permissions(&shard, fs::Permissions::from_mode(0o700)).unwrap();
    plant(&shard.join(&digest[2..]));
}

#[test]
fn an_unverifiable_object_at_the_digest_path_is_neither_admitted_nor_replaced() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);

    // Each planted entry passes the publish step as "already exists" and then
    // fails verification; the ingest must neither reference it nor remove it.
    for (key, plant, expected) in [
        (
            "symlink",
            (|root: &std::path::Path, digest: &str, payload: &[u8]| {
                let outside = root.join("outside-the-cas");
                fs::write(&outside, payload).unwrap();
                plant_shard_entry(root, digest, |object| {
                    std::os::unix::fs::symlink(&outside, object).unwrap();
                });
            }) as fn(&std::path::Path, &str, &[u8]),
            ArtifactErrorKind::MissingObject,
        ),
        (
            "hardlink",
            |root: &std::path::Path, digest: &str, payload: &[u8]| {
                let outside = root.join("outside-alias");
                fs::write(&outside, payload).unwrap();
                fs::set_permissions(&outside, fs::Permissions::from_mode(0o600)).unwrap();
                plant_shard_entry(root, digest, |object| {
                    fs::hard_link(&outside, object).unwrap();
                });
            },
            ArtifactErrorKind::MissingObject,
        ),
        (
            "fifo",
            |root: &std::path::Path, digest: &str, _payload: &[u8]| {
                plant_shard_entry(root, digest, make_fifo);
            },
            ArtifactErrorKind::MissingObject,
        ),
        (
            "oversize-verify",
            |root: &std::path::Path, digest: &str, _payload: &[u8]| {
                plant_shard_entry(root, digest, |object| {
                    // An ingest never stores more than the payload cap, so an
                    // oversized object at this digest is store corruption, not
                    // a collision.
                    fs::write(object, vec![b'z'; 64 * MIB + 1]).unwrap();
                    fs::set_permissions(object, fs::Permissions::from_mode(0o600)).unwrap();
                });
            },
            ArtifactErrorKind::CorruptObject,
        ),
    ] {
        let payload = format!("{key} bait").into_bytes();
        let digest = format!("{:x}", Sha256::digest(&payload));
        plant(root.path(), &digest, &payload);

        let error = store.ingest_artifact(request(key, payload)).unwrap_err();

        assert_eq!(error.kind(), expected, "{key}");
        let references: i64 = Connection::open(root.path().join("kernel.sqlite"))
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM evidence_meta WHERE artifact_digest=?1",
                [&digest],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(references, 0, "{key}");
        assert_eq!(reservation_count(root.path()), 0, "{key}");
        assert_eq!(staged_entries(root.path()), 0, "{key}");
        assert!(
            fs::symlink_metadata(artifact_path(root.path(), &digest)).is_ok(),
            "{key}: a pre-existing entry is never replaced"
        );
    }
}

#[test]
fn secret_in_an_identity_or_provenance_field_is_refused_rather_than_redacted() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);

    for mutate in [
        (|r: &mut ArtifactIngestRequest| r.evidence_id = format!("evidence key={SECRET}"))
            as fn(&mut ArtifactIngestRequest),
        |r: &mut ArtifactIngestRequest| r.object_id = format!("object key={SECRET}"),
        |r: &mut ArtifactIngestRequest| r.object_kind = format!("evidence key={SECRET}"),
        |r: &mut ArtifactIngestRequest| r.source_kind = format!("repository key={SECRET}"),
        |r: &mut ArtifactIngestRequest| r.source_id = format!("src key={SECRET}"),
        |r: &mut ArtifactIngestRequest| {
            r.provenance = Some(RepositoryProvenance {
                repository_id: format!("repo key={SECRET}"),
                revision: "abc123".to_string(),
            })
        },
        |r: &mut ArtifactIngestRequest| {
            r.provenance = Some(RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: format!("abc key={SECRET}"),
            })
        },
    ] {
        let mut tainted = request("identity-secret", b"identity payload".to_vec());
        mutate(&mut tainted);
        let error = store.ingest_artifact(tainted).unwrap_err();
        assert_eq!(error.kind(), ArtifactErrorKind::InvalidInput);
    }

    assert!(
        !tree_bytes(root.path())
            .windows(SECRET.len())
            .any(|window| window == SECRET.as_bytes())
    );
    assert_eq!(reservation_count(root.path()), 0);
    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(published_objects(root.path()), Vec::<String>::new());
}

#[test]
fn secret_in_artifact_metadata_raises_the_classification_and_reaches_the_ledger() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);

    let mut tainted = request("metadata-secret", b"clean payload".to_vec());
    tainted.media_type = format!("text/plain; key={SECRET}");
    tainted.retention_class = format!("canonical token={SECRET}");
    let handle = store.ingest_artifact(tainted).unwrap();

    assert_eq!(
        store
            .artifact_eligibility(&handle, ArtifactDestination::Local)
            .unwrap(),
        ArtifactEligibility::Denied(EligibilityDeniedReason::Secret)
    );
    assert!(
        !tree_bytes(root.path())
            .windows(SECRET.len())
            .any(|window| window == SECRET.as_bytes())
    );

    let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
    let mut statement = connection
        .prepare(
            "SELECT field_name FROM durable_text_redactions
             WHERE owner_kind='evidence' AND owner_id=?1 ORDER BY field_name",
        )
        .unwrap();
    let fields = statement
        .query_map([&handle.evidence_id], |row| row.get::<_, String>(0))
        .unwrap()
        .map(|row| row.unwrap())
        .collect::<Vec<_>>();
    for expected in ["media_type", "retention_class"] {
        assert!(
            fields.iter().any(|field| field == expected),
            "evidence ledger is missing {expected}: {fields:?}"
        );
    }
}

#[test]
fn oversized_text_fields_are_rejected_before_staging() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);

    for mutate in [
        (|r: &mut ArtifactIngestRequest| r.intent.cause = "key=a ".repeat(4000))
            as fn(&mut ArtifactIngestRequest),
        |r: &mut ArtifactIngestRequest| r.media_type = "key=a ".repeat(4000),
        |r: &mut ArtifactIngestRequest| r.evidence_id = "key=a ".repeat(4000),
        |r: &mut ArtifactIngestRequest| r.object_id = "key=a ".repeat(4000),
        |r: &mut ArtifactIngestRequest| r.object_kind = "key=a ".repeat(4000),
        |r: &mut ArtifactIngestRequest| r.domain_id = "key=a ".repeat(4000),
        |r: &mut ArtifactIngestRequest| r.source_kind = "key=a ".repeat(4000),
        |r: &mut ArtifactIngestRequest| r.source_id = "key=a ".repeat(4000),
        |r: &mut ArtifactIngestRequest| {
            r.provenance = Some(RepositoryProvenance {
                repository_id: "r".repeat(4000),
                revision: "abc123".to_string(),
            })
        },
        |r: &mut ArtifactIngestRequest| {
            r.provenance = Some(RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: "v".repeat(4000),
            })
        },
    ] {
        let mut flooded = request("text-flood", b"small payload".to_vec());
        mutate(&mut flooded);
        let error = store.ingest_artifact(flooded).unwrap_err();

        assert_eq!(error.kind(), ArtifactErrorKind::TextFieldTooLong);
    }

    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(published_objects(root.path()), Vec::<String>::new());
    assert_eq!(reservation_count(root.path()), 0);
}

#[test]
fn detection_dense_payloads_are_rejected_before_staging_on_both_scan_paths() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);

    // The short flood takes the direct redaction path; the long one exceeds
    // the direct limit and takes the windowed scan instead.
    let mut windowed = String::new();
    while windowed.len() < 2 * context_core::redaction::MAX_REDACTABLE_BYTES {
        windowed.push_str("password=hunter-two-");
        windowed.push_str(&windowed.len().to_string());
        windowed.push('\n');
    }
    for (key, payload) in [
        ("detection-flood", "key=a ".repeat(5000).into_bytes()),
        ("windowed-detection-flood", windowed.into_bytes()),
    ] {
        let error = store.ingest_artifact(request(key, payload)).unwrap_err();
        assert_eq!(error.kind(), ArtifactErrorKind::DetectionLimit, "{key}");
    }

    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(published_objects(root.path()), Vec::<String>::new());
    assert_eq!(reservation_count(root.path()), 0);
}

#[test]
fn usage_totaling_skips_symlinks_and_nested_directories_under_objects() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open_with_artifact_cap_for_test(root.path(), 4096).unwrap();
    seed_domain(&store);
    let first = store
        .ingest_artifact(request("usage-base", b"usage base".to_vec()))
        .unwrap();

    // The external symlink target and the nested file exceed the cap;
    // counting either would refuse the next ingest.
    let objects = root.path().join("artifacts/objects");
    std::os::unix::fs::symlink(&objects, objects.join("zz")).unwrap();
    let outside = root.path().join("outside-bulk");
    fs::write(&outside, vec![b'q'; 8192]).unwrap();
    std::os::unix::fs::symlink(&outside, objects.join("zy")).unwrap();
    let nested = objects.join("zx/nested");
    fs::create_dir_all(&nested).unwrap();
    fs::write(nested.join("bulk"), vec![b'q'; 8192]).unwrap();

    let second = store
        .ingest_artifact(request("usage-after", b"usage after".to_vec()))
        .unwrap();

    assert_ne!(first.digest, second.digest);
    assert_eq!(
        store.read_artifact(&second).unwrap(),
        b"usage after".to_vec()
    );
}

#[test]
fn swapped_objects_directory_is_not_followed_when_reading() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(request("swap-read", b"swap read bytes".to_vec()))
        .unwrap();
    assert_eq!(store.read_artifact(&handle).unwrap(), b"swap read bytes");

    let artifacts = root.path().join("artifacts");
    let objects = artifacts.join("objects");
    let shard = &handle.digest[..2];
    let name = &handle.digest[2..];

    let foreign = root.path().join("foreign-objects");
    fs::create_dir(&foreign).unwrap();
    fs::set_permissions(&foreign, fs::Permissions::from_mode(0o700)).unwrap();
    let foreign_shard = foreign.join(shard);
    fs::create_dir(&foreign_shard).unwrap();
    fs::set_permissions(&foreign_shard, fs::Permissions::from_mode(0o700)).unwrap();
    // The foreign copy differs from the stored bytes so a read that followed
    // the swapped pathname would be observable.
    let foreign_object = foreign_shard.join(name);
    fs::write(&foreign_object, b"foreign bytes at the same digest").unwrap();
    fs::set_permissions(&foreign_object, fs::Permissions::from_mode(0o600)).unwrap();

    fs::rename(&objects, artifacts.join("objects-real")).unwrap();
    std::os::unix::fs::symlink(&foreign, &objects).unwrap();

    // The store holds the `objects` descriptor it opened, so the read resolves
    // below the original tree wherever its pathname now points.
    assert_eq!(store.read_artifact(&handle).unwrap(), b"swap read bytes");
}

#[test]
fn a_replaced_objects_directory_does_not_receive_an_ingest() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let artifacts = root.path().join("artifacts");
    let objects = artifacts.join("objects");
    let original = artifacts.join("objects-real");

    // A same-UID process renames `objects` away and puts another owner-only
    // directory in its place. The replacement passes every ownership check a
    // fresh open would apply.
    fs::rename(&objects, &original).unwrap();
    fs::create_dir(&objects).unwrap();
    fs::set_permissions(&objects, fs::Permissions::from_mode(0o700)).unwrap();

    let handle = store
        .ingest_artifact(request(
            "diverted",
            b"bytes the reference must reach".to_vec(),
        ))
        .unwrap();
    let shard = &handle.digest[..2];
    let name = &handle.digest[2..];
    assert!(
        original.join(shard).join(name).is_file(),
        "the ingest left the tree the store opened"
    );
    assert!(
        !objects.join(shard).exists(),
        "the ingest published into the replacement directory"
    );

    // Swapping the original back leaves the committed reference with its bytes.
    fs::remove_dir(&objects).unwrap();
    fs::rename(&original, &objects).unwrap();
    assert_eq!(
        store.read_artifact(&handle).unwrap(),
        b"bytes the reference must reach"
    );
    drop(store);
    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(
        reopened.read_artifact(&handle).unwrap(),
        b"bytes the reference must reach"
    );
}

#[test]
fn a_secret_longer_than_the_match_bound_rejects_the_payload_instead_of_storing_it() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);

    // A PEM body past the scanner's match bound cannot be described as a
    // finding; the scan reports the limit and the payload is refused rather
    // than stored in cleartext with no detections.
    let body_line = "MIIEpAIBAAKCAQEA7bq2k0v9xR3sY1nQ4dJ6fH8zL2mW5cP0uT9eG7iK3oB1aV\n";
    let mut pem = String::from("-----BEGIN RSA PRIVATE KEY-----\n");
    while pem.len() < secret_scanner::MAX_MATCH_BYTES + body_line.len() {
        pem.push_str(body_line);
    }
    pem.push_str("-----END RSA PRIVATE KEY-----");
    assert!(pem.len() > secret_scanner::MAX_MATCH_BYTES);

    for (key, payload) in [
        ("text", format!("prefix\n{pem}\nsuffix\n").into_bytes()),
        ("binary", {
            let mut bytes = format!("\u{fffd}{pem}\n").into_bytes();
            bytes[0] = 0xff;
            bytes
        }),
    ] {
        let error = store.ingest_artifact(request(key, payload)).unwrap_err();
        assert_eq!(error.kind(), ArtifactErrorKind::UnredactableSecret, "{key}");
    }
    assert_eq!(live_reservations(root.path()), 0);
    assert!(
        !tree_bytes(root.path())
            .windows(body_line.len())
            .any(|window| window == body_line.as_bytes())
    );
}

#[test]
fn an_open_store_keeps_publishing_into_the_tree_it_opened() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("store");
    let store = KernelStore::open(&root).unwrap();
    seed_domain(&store);

    // A same-UID process moves the store root aside and puts another owner-only
    // tree at the same pathname after the store is open.
    let moved = parent.path().join("moved-store");
    fs::rename(&root, &moved).unwrap();
    for directory in [
        root.clone(),
        root.join("artifacts"),
        root.join("artifacts/objects"),
        root.join("artifacts/tmp"),
    ] {
        fs::create_dir(&directory).unwrap();
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).unwrap();
    }

    let handle = store
        .ingest_artifact(request("anchored", b"anchored payload".to_vec()))
        .unwrap();

    assert_eq!(
        published_objects(&root),
        Vec::<String>::new(),
        "an ingest published bytes into a directory swapped in after the open"
    );
    assert_eq!(
        published_objects(&moved),
        vec![handle.digest[2..].to_string()]
    );
    // The evidence row committed to the database the store opened, which moved
    // with the tree that received the bytes.
    let references: i64 = Connection::open(moved.join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM evidence_meta WHERE artifact_digest=?1",
            [&handle.digest],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(references, 1);
}

#[test]
fn a_replayed_stricter_classification_reaches_the_served_surface() {
    use kernel::{AdmissionEvent, AdmissionRequest, EventKind, SourceClass, Surface, TaintClass};

    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = b"served then tightened".to_vec();
    let handle = store
        .ingest_artifact(request("served", payload.clone()))
        .unwrap();
    // The evidence object earns labeled standing while it is classified normal.
    store
        .commit(intent("admit-served", b"admit"), |envelope| {
            envelope.record_admission(AdmissionRequest {
                candidate_id: None,
                subject_object_id: Some("evidence-object-served".to_string()),
                source_class: Some(SourceClass::TrustedLocalCode),
                taint_class: Some(TaintClass::CurrentCode),
                event: AdmissionEvent {
                    kind: EventKind::Other,
                    trigger_object_id: None,
                    approval_object_id: None,
                    evidence_id: Some(handle.evidence_id.clone()),
                    reason: "fixture".to_string(),
                },
            })?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    let served_before = store.visible_as_of(Surface::ExplicitSearch, tip).unwrap();
    assert!(
        served_before
            .rows
            .iter()
            .any(|row| row.object.object_id == "evidence-object-served"),
        "the fixture must serve before the replay: {served_before:?}"
    );

    // An idempotent replay tightens the artifact to secret. The tightening is a
    // change of its own, so it commits one log row; repeating it commits none.
    // While the store cannot record that row's position, neither answers: the
    // repeat's own receipt is an earlier commit's, and the answer rests on this one.
    let mut stricter = request("served", payload.clone());
    stricter.asserted_sensitivity = Sensitivity::Secret;
    store.fail_commit_record_writes_for_test(true);
    for attempt in ["the tightening", "its repeat"] {
        let refused = store.ingest_artifact(stricter.clone()).unwrap_err();
        assert_eq!(
            refused.kind(),
            ArtifactErrorKind::ReferenceCommit,
            "{attempt}"
        );
    }
    store.fail_commit_record_writes_for_test(false);
    let replayed = store.ingest_artifact(stricter.clone()).unwrap();
    assert_eq!(replayed.digest, handle.digest);
    let tightened_tip = store.tip().unwrap();
    assert_eq!(tightened_tip, tip + 1, "a tightening replay is one commit");
    store.ingest_artifact(stricter).unwrap();
    assert_eq!(
        store.tip().unwrap(),
        tightened_tip,
        "a repeated tightening commits nothing"
    );
    let mut same = request("served", payload);
    same.asserted_sensitivity = Sensitivity::Normal;
    store.ingest_artifact(same).unwrap();
    assert_eq!(
        store.tip().unwrap(),
        tightened_tip,
        "a looser replay commits nothing"
    );
    assert_ne!(
        store
            .artifact_eligibility(&handle, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEligibility::Allowed
    );

    let served_after = store
        .visible_as_of(Surface::ExplicitSearch, tightened_tip)
        .unwrap();
    assert!(
        !served_after
            .rows
            .iter()
            .any(|row| row.object.object_id == "evidence-object-served"),
        "a secret artifact stayed served after the replay"
    );
}

#[test]
fn intents_that_split_the_same_text_differently_derive_distinct_classification_keys() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    // `a` + `b#c` and `a#b` + `c` concatenate to the same text. Each names its
    // own artifact, and each is later replayed with the same tightening, so the
    // two derived classification commits must not share a key.
    let split = |producer: &str, key: &str, payload: &[u8]| {
        let mut request = request(&format!("{producer}-{key}"), payload.to_vec());
        request.intent.producer = producer.to_string();
        request.intent.operation_key = key.to_string();
        request
    };
    let first = split("a", "b#c", b"first artifact");
    let second = split("a#b", "c", b"second artifact");
    let first_handle = store.ingest_artifact(first.clone()).unwrap();
    let second_handle = store.ingest_artifact(second.clone()).unwrap();
    assert_ne!(first_handle.digest, second_handle.digest);

    let mut first_secret = first;
    first_secret.asserted_sensitivity = Sensitivity::Secret;
    store.ingest_artifact(first_secret).unwrap();
    let mut second_secret = second;
    second_secret.asserted_sensitivity = Sensitivity::Secret;
    store
        .ingest_artifact(second_secret)
        .expect("the second tightening must not collide with the first receipt");
    for handle in [&first_handle, &second_handle] {
        assert_ne!(
            store
                .artifact_eligibility(handle, ArtifactDestination::Remote)
                .unwrap(),
            ArtifactEligibility::Allowed,
            "{} was not tightened",
            handle.digest
        );
    }
}

#[test]
fn a_classification_tightening_reaches_the_outbox_for_every_row_it_changes() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = b"one payload, two references".to_vec();
    let first = store
        .ingest_artifact(request("first", payload.clone()))
        .unwrap();
    // Everything published so far is acknowledged; what follows is exactly what
    // a publisher would see after the tightening.
    let published = store.pending_outbox(64).unwrap();
    let last = published.last().unwrap();
    assert!(last.commit_boundary);
    store
        .mark_outbox_published_through(last.outbox_position, 1)
        .unwrap();

    // A replay of the first reference asserting `Secret` tightens the digest.
    let mut stricter = request("first", payload.clone());
    stricter.asserted_sensitivity = Sensitivity::Secret;
    assert_eq!(
        store.ingest_artifact(stricter).unwrap().digest,
        first.digest
    );

    let pending = store.pending_outbox(64).unwrap();
    let classify: Vec<_> = pending
        .iter()
        .filter(|entry| {
            serde_json::from_slice::<serde_json::Value>(&entry.payload).unwrap()["change_kind"]
                == "classify"
        })
        .collect();
    assert_eq!(classify.len(), 1, "{pending:?}");
    assert_eq!(classify[0].object_id, "evidence-object-first");
    assert_eq!(classify[0].sensitivity, Sensitivity::Secret);
    assert!(classify[0].commit_boundary);
    let audit = serde_json::from_slice::<serde_json::Value>(&classify[0].payload).unwrap();
    assert_eq!(audit["audit"]["sensitivity"], "secret");
    assert_eq!(audit["audit"]["artifact_digest"], first.digest.as_str());
    let result = |key: &str| -> String {
        let sql = "SELECT CAST(result_payload AS TEXT) FROM operation_receipts
                   WHERE operation_key LIKE ?1 ORDER BY commit_seq DESC LIMIT 1";
        let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
        connection.query_row(sql, [key], |row| row.get(0)).unwrap()
    };
    let classified = format!("classify:{}:secret:remote_allowed", first.digest);
    let key = "%#classify:secret:remote_allowed:evidence-object-first";
    assert_eq!(result(key), classified);
    store
        .mark_outbox_published_through(classify[0].outbox_position, 2)
        .unwrap();

    // A second reference to the same bytes asserting `LocalOnly` tightens the
    // first reference's egress as well; both the new insert and the sibling's
    // reclassification are published in that commit. Its event tells the digest,
    // and its receipt the evidence alone.
    let mut second = request("second", payload);
    second.provider_egress = ProviderEgress::LocalOnly;
    store.ingest_artifact(second).unwrap();
    let pending = store.pending_outbox(64).unwrap();
    let kinds: Vec<(String, String)> = pending
        .iter()
        .map(|entry| {
            let payload = serde_json::from_slice::<serde_json::Value>(&entry.payload).unwrap();
            (
                entry.object_id.clone(),
                payload["change_kind"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("evidence-object-first".to_string(), "classify".to_string()),
            ("evidence-object-second".to_string(), "insert".to_string()),
        ]
    );
    let audit = serde_json::from_slice::<serde_json::Value>(&pending[0].payload).unwrap();
    assert_eq!(audit["audit"]["artifact_digest"], first.digest.as_str());
    assert_eq!(result("second"), "evidence-second");
    let egress: Vec<String> = Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .prepare("SELECT provider_egress_class FROM evidence_meta ORDER BY evidence_id")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert_eq!(egress, vec!["local_only", "local_only"]);
}

#[test]
fn evidence_retirement_preserves_tightened_classification() {
    for sensitivity in [Sensitivity::Sensitive, Sensitivity::Secret] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let payload = b"classified evidence".to_vec();
        store
            .ingest_artifact(request("first", payload.clone()))
            .unwrap();
        let mut stricter = request("first", payload);
        stricter.asserted_sensitivity = sensitivity;
        store.ingest_artifact(stricter).unwrap();
        let connection = Connection::open(root.path().join("kernel.sqlite")).unwrap();
        let stored: String = connection.query_row(
            "SELECT sensitivity_class FROM evidence_meta WHERE object_id='evidence-object-first'",
            [], |row| row.get(0)).unwrap();
        assert_eq!(stored, sensitivity.as_str());
        let retired = store
            .commit(intent("retire", b"retire"), |envelope| {
                envelope.retire_evidence("evidence-object-first")?;
                Ok(String::new())
            })
            .unwrap();
        let pending = store.pending_outbox(64).unwrap();
        let changes: Vec<_> = pending
            .iter()
            .filter(|entry| entry.commit_seq == retired.commit_seq)
            .collect();
        assert_eq!(changes.len(), 1);
        let change = changes[0];
        let payload: serde_json::Value = serde_json::from_slice(&change.payload).unwrap();
        assert_eq!(payload["change_kind"], "evidence_retire");
        assert_eq!(change.object_id, "evidence-object-first");
        assert_eq!(
            change.sensitivity, sensitivity,
            "outbox must preserve the evidence class"
        );
        assert_eq!(
            payload["object"]["sensitivity"],
            sensitivity.as_str(),
            "payload must preserve the evidence class"
        );
    }
}

#[test]
fn a_tightening_asserted_while_no_reference_is_live_governs_the_next_one() {
    use kernel::{ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest};

    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = b"classified after deletion".to_vec();
    let handle = store
        .ingest_artifact(request("gone", payload.clone()))
        .unwrap();
    store
        .delete_artifact(ArtifactDeletionRequest {
            intent: intent("delete-gone", b"delete"),
            identity: ArtifactDeletionIdentity::Digest(handle.digest.clone()),
            kind: ArtifactDeletionKind::Delete,
            operator_id: None,
            target_locator: None,
            reason: None,
            deleted_at: 42,
        })
        .unwrap();
    let tip = store.tip().unwrap();

    // Only a deleted row remains for the digest. A replay tightening it has no
    // live object to publish a change for, but the class is still a fact about
    // the bytes and is committed.
    let mut stricter = request("gone", payload.clone());
    stricter.asserted_sensitivity = Sensitivity::Secret;
    stricter.provider_egress = ProviderEgress::LocalOnly;
    assert_eq!(
        store.ingest_artifact(stricter).unwrap().digest,
        handle.digest
    );
    assert_eq!(store.tip().unwrap(), tip + 1);
    let stored: (String, String) = Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT sensitivity_class,provider_egress_class FROM evidence_meta
             WHERE evidence_id='evidence-gone'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(stored, ("secret".to_string(), "local_only".to_string()));

    // The next reference to the same bytes, asserting nothing stricter than
    // normal, inherits the tightened class rather than reopening remote egress.
    let next = store.ingest_artifact(request("back", payload)).unwrap();
    assert_eq!(next.digest, handle.digest);
    assert_ne!(
        store
            .artifact_eligibility(&next, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEligibility::Allowed,
        "a deleted-then-tightened digest served remotely again"
    );
}

#[test]
fn a_caller_cannot_reach_the_classification_receipt_namespace() {
    use kernel::{ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest};

    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let payload = b"namespace payload".to_vec();
    let first = request("first", payload.clone());
    let handle = store.ingest_artifact(first.clone()).unwrap();

    // Every caller-facing entry refuses an intent under the store's reserved
    // producer, so no caller can plant a receipt where the tightening looks.
    let mut reserved = first.intent.clone();
    reserved.producer = format!("{}classification", CommitIntent::RESERVED_PRODUCER_PREFIX);
    assert_eq!(
        store
            .commit(reserved.clone(), |_| Ok("forged".to_string()))
            .unwrap_err(),
        kernel::KernelError::InvalidInput
    );
    let budget = kernel::applicability::EvalBudget::unbounded();
    let beside = (first.intent.clone(), vec![reserved.clone()]);
    let forged = |_: &mut kernel::Envelope<'_>| Ok("forged".to_string());
    assert_eq!(
        store
            .commit_with_cancellable_wait(&budget, || false, beside, true, forged)
            .unwrap_err(),
        kernel::KernelError::InvalidInput
    );
    let mut reserved_ingest = request("reserved", b"other".to_vec());
    reserved_ingest.intent.producer = reserved.producer.clone();
    assert_eq!(
        store.ingest_artifact(reserved_ingest).unwrap_err().kind(),
        ArtifactErrorKind::InvalidInput
    );
    assert_eq!(
        store
            .delete_artifact(ArtifactDeletionRequest {
                intent: reserved,
                identity: ArtifactDeletionIdentity::Digest(handle.digest.clone()),
                kind: ArtifactDeletionKind::Delete,
                operator_id: None,
                target_locator: None,
                reason: None,
                deleted_at: 1,
            })
            .unwrap_err()
            .kind(),
        ArtifactErrorKind::InvalidInput
    );

    // A caller writing the derived-looking key under its own producer, with the
    // same request digest and the exact result string the tightening records,
    // occupies nothing the tightening consults.
    let mut lookalike = first.intent.clone();
    lookalike.operation_key = format!(
        "{}#{}#classify:secret:remote_allowed:{}",
        first.intent.producer, first.intent.operation_key, first.object_id
    );
    let expected_result = format!("classify:{}:secret:remote_allowed", handle.digest);
    store.commit(lookalike, |_| Ok(expected_result)).unwrap();

    let mut stricter = first;
    stricter.asserted_sensitivity = Sensitivity::Secret;
    store.ingest_artifact(stricter).unwrap();
    assert_ne!(
        store
            .artifact_eligibility(&handle, ArtifactDestination::Remote)
            .unwrap(),
        ArtifactEligibility::Allowed,
        "the tightening was replayed against a caller's receipt"
    );
}

#[test]
fn a_replaced_shard_directory_does_not_receive_an_ingest() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    // The first ingest binds its shard to the store; a second payload in the
    // same shard is found by trying digests until one shares the first's prefix.
    let first_payload = b"shard-bound payload".to_vec();
    let first = store
        .ingest_artifact(request("shard-first", first_payload.clone()))
        .unwrap();
    let prefix = first.digest[..2].to_string();
    let second_payload = (0u32..)
        .map(|nonce| format!("same-shard payload {nonce}").into_bytes())
        .find(|payload| format!("{:x}", Sha256::digest(payload)).starts_with(&prefix))
        .unwrap();

    // A same-UID process renames the shard away and puts another owner-only
    // directory in its place; it passes every ownership check a fresh open
    // would apply.
    let objects = root.path().join("artifacts/objects");
    let shard = objects.join(&prefix);
    let moved = objects.join(format!("{prefix}-moved"));
    fs::rename(&shard, &moved).unwrap();
    fs::create_dir(&shard).unwrap();
    fs::set_permissions(&shard, fs::Permissions::from_mode(0o700)).unwrap();

    let second = store
        .ingest_artifact(request("shard-second", second_payload.clone()))
        .unwrap();
    assert_eq!(&second.digest[..2], prefix.as_str());
    assert!(
        moved.join(&second.digest[2..]).is_file(),
        "the ingest left the shard the store bound"
    );
    assert!(
        !shard.join(&second.digest[2..]).exists(),
        "the ingest published into the replacement shard"
    );
    // Reads resolve through the same held shard, so the committed reference
    // still has its bytes whatever the pathname now names.
    assert_eq!(store.read_artifact(&second).unwrap(), second_payload);
    assert_eq!(store.read_artifact(&first).unwrap(), first_payload);

    // Swapping the original back leaves both references intact for a fresh open.
    fs::remove_dir(&shard).unwrap();
    fs::rename(&moved, &shard).unwrap();
    drop(store);
    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(reopened.read_artifact(&second).unwrap(), second_payload);
}

mod source_fixture;

use kernel::source_identity::Occurrence;
use kernel::{
    ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest, BackupRequest,
    SourceDescriptorPolicy, SourceDescriptorRequest,
};

/// A row of the build before whose address was overwritten answers no handle for the payload that build committed. The
/// request is refused ahead of its publication. It rejects a
/// replay that rests on the receipt alone.
#[test]
fn a_forgotten_address_is_no_payload_of_the_build_before() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let raw = format!("upload with {}, please", short_token()).into_bytes();
    let sent = |payload: Vec<u8>| ArtifactIngestRequest {
        intent: intent("forgotten", &raw),
        ..request("forgotten", payload)
    };
    let first = store.ingest_artifact(sent(vec![b'x'; raw.len()])).unwrap();
    let digest = committed_by_the_build_before(root.path(), &first, &raw);
    fs::remove_file(artifact_path(root.path(), &digest)).unwrap();
    let forgot = store.commit(intent("forget", b"forget"), |envelope| {
        envelope.retire_evidence("evidence-object-forgotten")?;
        store.forget_artifact_address(envelope, "evidence-object-forgotten")?;
        Ok(String::new())
    });
    forgot.unwrap();

    let error = store.ingest_artifact(sent(raw.clone())).unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::InvalidInput);
    assert_eq!(store.earlier_payload_scans_for_test(), 1);
    assert!(published_objects(root.path()).is_empty());
    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(reservation_count(root.path()), 0);
}

/// What the row of the evidence `evidence_id` tells of its artifact: digest, reference and length.
fn address_of(root: &std::path::Path, evidence_id: &str) -> (String, String, i64) {
    let sql = "SELECT artifact_digest,artifact_reference,byte_length FROM evidence_meta
               WHERE evidence_id=?1";
    let connection = Connection::open(root.join("kernel.sqlite")).unwrap();
    let read = |row: &rusqlite::Row<'_>| Ok((row.get(0)?, row.get(1)?, row.get(2)?));
    connection.query_row(sql, [evidence_id], read).unwrap()
}

/// Overwrites the address of the evidence object `object_id` in a commit of its own.
fn forget(store: &KernelStore, key: &str, object_id: &str) -> Result<bool, KernelError> {
    let mut forgot = false;
    let commit = store.commit(source_fixture::intent(key), |envelope| {
        forgot = store.forget_artifact_address(envelope, object_id)?;
        Ok(String::new())
    });
    commit.map(|_| forgot)
}

fn retire(store: &KernelStore, object_id: &str) {
    let retired = store.commit(
        source_fixture::intent(&format!("end-{object_id}")),
        |envelope| {
            envelope.retire_evidence(object_id)?;
            Ok(String::new())
        },
    );
    retired.unwrap();
}

/// Has the fixture's one consumer pass every commit.
fn pass(store: &KernelStore) {
    let tip = store.tip().unwrap();
    store
        .acknowledge_outbox(source_fixture::CONSUMER, tip, 1)
        .unwrap();
}

/// The address goes from evidence that is retired, once, and from each descriptor that cites it, whose ids stay as they
/// are, also where one is the digest. It rejects an overwrite that a caller can aim at live evidence, one of every row
/// that names the digest or of every retired one, one of a descriptor's half alone, one that reaches its ids, a second
/// write of an overwritten row, one that stands as a change of the evidence, and one that waits for a descriptor of other
/// evidence of the bytes.
#[test]
fn an_artifact_address_is_forgotten_in_retired_evidence_alone() {
    let mut fixture = source_fixture::Fixture::open();
    let store = std::sync::Arc::clone(&fixture.store);
    let root = fixture.root.path().to_owned();
    let (text, object_id) = ("The gateway listens on 48213.", "evidence-object-note");
    let digest = format!("{:x}", Sha256::digest(text));
    let named = store.ingest_exact_artifact(ArtifactIngestRequest {
        evidence_id: digest.clone(),
        ..request("note", text.as_bytes().to_vec())
    });
    let evidence = (named.unwrap().evidence_id, digest.clone());
    assert_eq!(evidence.0, digest);
    let (twin, ended) = (fixture.retain("twin", text), fixture.retain("ended", text));
    let mut descriptors =
        vec![fixture.publish_over("canonical_claims", "note", 1, text, evidence.clone())];
    let of_the_digest = store.commit(source_fixture::intent("of-the-digest"), |envelope| {
        let published = envelope.publish_source_descriptor(&SourceDescriptorRequest {
            occurrence: Occurrence {
                class: "promoted_memory",
                identity: &[("decision_object_id", &digest)],
                revision: "1",
                representation: "summary",
                span: None,
            },
            source_policy: SourceDescriptorPolicy::Native,
            domain_id: "domain",
            scope_id: None,
            evidence_id: &evidence.0,
            artifact_digest: &digest,
            buffer: text,
            sensitivity: Sensitivity::Normal,
            observed_at: 1,
            expected_head: None,
            outcome: None,
        });
        Ok(published.unwrap().object_id)
    });
    descriptors.push(of_the_digest.unwrap().result);
    let handle = |(evidence_id, digest): &(String, String)| ArtifactHandle {
        digest: digest.clone(),
        evidence_id: evidence_id.clone(),
    };

    // The consumer has passed each descriptor, and no pin stands: the row is refused for being live, and for that alone.
    pass(&store);
    let stood = address_of(&root, &evidence.0);
    assert_eq!(
        forget(&store, "live", object_id),
        Err(KernelError::Conflict)
    );
    assert_eq!(
        forget(&store, "unknown", "note"),
        Err(KernelError::NotFound)
    );
    assert_eq!(address_of(&root, &evidence.0), stood);
    let read = store.read_artifact(&handle(&evidence)).unwrap();
    assert_eq!(read, text.as_bytes());

    let retired = store.commit(source_fixture::intent("retire"), |envelope| {
        for descriptor in &descriptors {
            envelope.retire_observation(descriptor)?;
        }
        envelope.retire_evidence(object_id)?;
        envelope.retire_evidence("evidence-object-ended")?;
        Ok(String::new())
    });
    retired.unwrap();
    pass(&store);
    // A descriptor that cites the twin's evidence, and that no consumer has passed, is none of this row's.
    fixture.publish_over("canonical_claims", "twin", 1, text, twin.clone());
    assert_eq!(forget(&store, "retired", object_id), Ok(true));
    let id = format!("{:x}", Sha256::digest(object_id));
    let address = format!("{}{}", &id[..32], "0".repeat(32));
    let reference = format!("objects/{}/{}", &address[..2], &address[2..]);
    assert_eq!(
        address_of(&root, &evidence.0),
        (address.clone(), reference, 0)
    );
    let connection = Connection::open(root.join("kernel.sqlite")).unwrap();
    let payload = "SELECT json_extract(CAST(observation_payload AS TEXT),'$.detail')
                   FROM observations WHERE object_id=?1";
    for descriptor in &descriptors {
        let detail: String = connection
            .query_row(payload, [descriptor], |row| row.get(0))
            .unwrap();
        let detail: serde_json::Value = serde_json::from_str(&detail).unwrap();
        assert_eq!(detail["artifact_digest"], address);
        assert_eq!(detail["payload_id"], address);
        assert_eq!(detail["evidence_id"], digest);
        let wait = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let (_, cited) = store
            .preview(wait, |preview| {
                preview.source_descriptor_evidence(descriptor)
            })
            .unwrap();
        assert_eq!(cited, Some((digest.clone(), object_id.to_owned())));
    }
    let events = "SELECT COUNT(*) FROM change_event
                  WHERE commit_seq=(SELECT MAX(commit_seq) FROM commit_log)";
    let events: i64 = connection.query_row(events, [], |row| row.get(0)).unwrap();
    assert_eq!(events, 0);
    // A mark of the test's own, which a second write of the row would take away.
    let mark = "UPDATE evidence_meta SET byte_length=7 WHERE object_id=?1";
    assert_eq!(connection.execute(mark, [object_id]), Ok(1));
    assert_eq!(forget(&store, "again", object_id), Ok(false));
    assert_eq!(address_of(&root, &evidence.0).2, 7);

    let others = [&twin, &ended].map(|(evidence, _)| address_of(&root, evidence));
    assert_eq!(others, [stood.clone(), stood]);
    let read = store.read_artifact(&handle(&twin)).unwrap();
    assert_eq!(read, text.as_bytes());
    // The bytes that one would guess the value is a digest of: the object's id.
    let (_, guess) = fixture.retain("guess", object_id);
    assert!(artifact_path(&root, &guess).exists());
    assert!(!artifact_path(&root, &address).exists());

    // A purge of the evidence names no artifact, and leaves no tombstone of the value.
    let purge = store.delete_artifact(ArtifactDeletionRequest {
        intent: source_fixture::intent("purge"),
        identity: ArtifactDeletionIdentity::EvidenceId(digest.clone()),
        kind: ArtifactDeletionKind::Purge,
        operator_id: Some("operator-1".to_string()),
        target_locator: Some("incident://1".to_string()),
        reason: Some("secret".to_string()),
        deleted_at: 1,
    });
    let refused = purge.unwrap_err().kind();
    assert_eq!(refused, ArtifactErrorKind::ReferenceUnavailable);
    assert_eq!(
        store.read_artifact(&handle(&twin)).unwrap(),
        text.as_bytes()
    );

    assert!(is_forgotten_address(&address));
    let zeros = "0".repeat(32);
    for other in [
        digest,
        zeros.clone(),
        format!("{address}0"),
        format!("{}{zeros}", "g".repeat(32)),
        format!("{}{zeros}", "A".repeat(32)),
    ] {
        assert!(!is_forgotten_address(&other), "{other}");
    }
}

/// While the artifact is found by the row, the row keeps its address: under the pin of a backup, until each registered
/// consumer has passed the row's descriptor where other live evidence keeps the object, and where an object or another
/// entry stands at the path, or the path cannot be read, and no live evidence names it. With the reason gone the overwrite
/// is made. It rejects an overwrite that takes an object's directory that it cannot read for a removed object, and a
/// reclaim of the one artifact that reports an entry that is no file as removed.
#[test]
fn an_address_is_kept_while_the_artifact_is_found_by_it() {
    let text = "The gateway listens on 48213.";
    for kept_by in [
        "a pin",
        "a consumer",
        "no consumer",
        "an object",
        "a directory",
        "a link",
        "a closed shard",
    ] {
        let mut fixture = source_fixture::Fixture::open();
        let store = std::sync::Arc::clone(&fixture.store);
        let root = fixture.root.path().to_owned();
        let evidence = fixture.retain("note", text);
        let descriptor =
            fixture.publish_over("canonical_claims", "note", 1, text, evidence.clone());
        let destination = tempfile::tempdir().unwrap();
        fs::set_permissions(destination.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let pin = (kept_by == "a pin").then(|| {
            let backup = store.backup(BackupRequest {
                destination_directory: destination.path().to_owned(),
                deadline: std::time::Instant::now() + std::time::Duration::from_secs(30),
                capture_pin_expires_at: None,
            });
            backup.unwrap().capture_pin_id.unwrap()
        });
        if ["a pin", "a consumer", "no consumer"].contains(&kept_by) {
            fixture.retain("twin", text);
        }
        fixture.retire(&descriptor);
        retire(&store, "evidence-object-note");
        match kept_by {
            "a consumer" => {}
            "no consumer" => {
                pass(&store);
                let gone = store.commit(intent("deregister", b"d"), |envelope| {
                    envelope.deregister_outbox_consumer(source_fixture::CONSUMER, 1)?;
                    Ok(String::new())
                });
                gone.unwrap();
            }
            _ => pass(&store),
        }
        let path = artifact_path(&root, &evidence.1);
        if ["a directory", "a link", "a closed shard"].contains(&kept_by) {
            fs::remove_file(&path).unwrap();
        }
        let shard = |mode| {
            fs::set_permissions(path.parent().unwrap(), fs::Permissions::from_mode(mode)).unwrap();
        };
        match kept_by {
            "a directory" => fs::create_dir(&path).unwrap(),
            "a link" => std::os::unix::fs::symlink("nowhere", &path).unwrap(),
            "a closed shard" => {
                let root = rustix::process::geteuid().is_root();
                assert!(!root, "the mode stops no look of root's");
                shard(0o000);
            }
            _ => {}
        }
        if kept_by == "a directory" || kept_by == "a link" {
            let wait = std::time::Instant::now() + std::time::Duration::from_secs(5);
            let removed = store.reclaim_artifact(&evidence.1, 1, wait);
            assert_eq!(removed, Ok(false), "{kept_by}");
        }

        let stood = address_of(&root, &evidence.0);
        let kept = forget(&store, "kept", "evidence-object-note");
        if kept_by == "a closed shard" {
            // Ahead of the assertion, so that a failure leaves a directory that can be removed.
            shard(0o700);
        }
        assert_eq!(kept, Err(KernelError::Conflict), "{kept_by}");
        assert_eq!(address_of(&root, &evidence.0), stood, "{kept_by}");
        match kept_by {
            "a pin" => store.release_capture_pin(&pin.unwrap(), 1).unwrap(),
            "a consumer" => pass(&store),
            "no consumer" => {
                let registered = store.commit(intent("register", b"r"), |envelope| {
                    envelope.register_outbox_consumer(source_fixture::CONSUMER, 1)?;
                    Ok(String::new())
                });
                registered.unwrap();
                pass(&store);
            }
            "a directory" => fs::remove_dir(&path).unwrap(),
            "a closed shard" => {}
            _ => fs::remove_file(&path).unwrap(),
        }
        let gone = forget(&store, "gone", "evidence-object-note");
        assert_eq!(gone, Ok(true), "{kept_by}");
    }
}

/// A descriptor of a part of the bytes tells the part's digest and place, which no overwrite reaches: the row and the
/// descriptor keep what they hold. A row whose reference is of another object is damage, and is kept to be found.
#[test]
fn an_address_that_an_overwrite_would_leave_in_part_is_kept() {
    let text = "The gateway listens on 48213.";
    let outcome = r#"json_set(d,'$.outcome',json('{"version":1,"status":"completed","tool_name":"t","byte_length":29}'))"#;
    for (span, damage, refused) in [
        (Some((0, 11)), "", KernelError::Conflict),
        (None, outcome, KernelError::Conflict),
        (None, "reference", KernelError::CorruptCanonicalRow),
        (
            None,
            "json_set(d,'$.payload_id',printf('%064d',7))",
            KernelError::CorruptCanonicalRow,
        ),
        (
            None,
            "json_set(d,'$.artifact_digest',printf('%064d',7))",
            KernelError::CorruptCanonicalRow,
        ),
    ] {
        let mut fixture = source_fixture::Fixture::open();
        let store = std::sync::Arc::clone(&fixture.store);
        let root = fixture.root.path().to_owned();
        let evidence = fixture.retain("note", text);
        let descriptor =
            fixture.publish_span("canonical_claims", "note", 1, text, span, evidence.clone());
        fixture.retire(&descriptor);
        retire(&store, "evidence-object-note");
        pass(&store);
        fs::remove_file(artifact_path(&root, &evidence.1)).unwrap();
        let connection = Connection::open(root.join("kernel.sqlite")).unwrap();
        let changed = match damage {
            "" => 1,
            "reference" => {
                let other = "UPDATE evidence_meta SET artifact_reference='objects/00/00'";
                connection.execute(other, []).unwrap()
            }
            detail => {
                let of = format!(
                    "UPDATE observations SET observation_payload=CAST(json_set(CAST(observation_payload AS TEXT),'$.detail',
                         (SELECT {detail}||'' FROM (SELECT json_extract(CAST(observation_payload AS TEXT),'$.detail') AS d)))
                     AS BLOB) WHERE object_id=?1"
                );
                connection.execute(&of, [&descriptor]).unwrap()
            }
        };
        assert_eq!(changed, 1);
        let payload = || -> Vec<u8> {
            let sql = "SELECT observation_payload FROM observations WHERE object_id=?1";
            connection
                .query_row(sql, [&descriptor], |row| row.get(0))
                .unwrap()
        };
        let stood = (address_of(&root, &evidence.0), payload());
        let kept = forget(&store, "kept", "evidence-object-note");
        assert_eq!(kept, Err(refused), "{damage}");
        assert_eq!((address_of(&root, &evidence.0), payload()), stood);
    }
}

/// An ingest under a receipt whose evidence had its address overwritten is refused ahead of its publication, alone and in
/// a batch, so that no file is left where a retired row of other evidence names the bytes. That row stands as it was.
#[test]
fn an_ingest_under_a_forgotten_receipt_publishes_nothing_beside_a_retired_twin() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let sent = || request("note", b"The gateway listens on 48213.".to_vec());
    let first = store.ingest_exact_artifact(sent()).unwrap();
    let twin = store
        .ingest_exact_artifact(request("twin", sent().payload))
        .unwrap();
    retire(&store, "evidence-object-note");
    retire(&store, "evidence-object-twin");
    let path = artifact_path(root.path(), &first.digest);
    fs::remove_file(&path).unwrap();
    assert_eq!(forget(&store, "forget", "evidence-object-note"), Ok(true));
    let stood = address_of(root.path(), &twin.evidence_id);

    let alone = store.ingest_exact_artifact(sent()).unwrap_err();
    assert_eq!(alone.kind(), ArtifactErrorKind::InvalidInput);
    assert!(!path.exists());
    let mut refused = None;
    let batch = store.ingest_exact_artifacts_held_with(
        source_fixture::intent("batch"),
        vec![(sent(), None)],
        None,
        &mut refused,
        |_, _| Ok(String::new()),
    );
    assert_eq!(batch.unwrap_err(), KernelError::Conflict);
    assert_eq!(refused, Some(ArtifactErrorKind::InvalidInput));
    assert!(!path.exists());
    assert_eq!(staged_entries(root.path()), 0);
    assert_eq!(reservation_count(root.path()), 0);
    assert_eq!(address_of(root.path(), &twin.evidence_id), stood);
    // Another request under the key is told so, as ever.
    let other = ArtifactIngestRequest {
        intent: intent("note", b"other bytes"),
        ..sent()
    };
    let reused = store.ingest_exact_artifact(other).unwrap_err();
    assert_eq!(reused.kind(), ArtifactErrorKind::OperationKeyReused);
}

#[test]
fn the_class_rule_for_a_destination_has_one_source() {
    use kernel::{ArtifactDestination, EligibilityDeniedReason, Sensitivity};
    let table = [
        (Sensitivity::Normal, ArtifactDestination::Local, None),
        (Sensitivity::Normal, ArtifactDestination::Remote, None),
        (Sensitivity::Sensitive, ArtifactDestination::Local, None),
        (
            Sensitivity::Sensitive,
            ArtifactDestination::Remote,
            Some(EligibilityDeniedReason::SensitiveRemote),
        ),
        (
            Sensitivity::Secret,
            ArtifactDestination::Local,
            Some(EligibilityDeniedReason::Secret),
        ),
        (
            Sensitivity::Secret,
            ArtifactDestination::Remote,
            Some(EligibilityDeniedReason::Secret),
        ),
    ];
    for (sensitivity, destination, expected) in table {
        assert_eq!(
            sensitivity.denies_destination(destination),
            expected,
            "{sensitivity:?} to {destination:?}"
        );
    }
}
