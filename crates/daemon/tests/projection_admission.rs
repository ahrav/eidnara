//! Exercises projection admission from the persisted records through a real hook's effect.

mod support;

use std::fs;
use std::num::NonZeroUsize;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::sync::Arc;
use std::time::Duration;

use daemon::coverage::{ProjectionCoverage, observe_coverage};
use daemon::message_cleanup::{CleanupBounds, CleanupStop, MessageCleanup};
use daemon::projection_admission::{
    ADMISSION_DIR, AdmissionInputs, Closed, EVIDENCE_RECORD, InputRefusal, MANIFEST_RECORD,
    ProjectionAdmission, Refresh, SelectedProjection,
};
use daemon::projection_gates::{
    APPROVED_OBSERVERS, COMPRESSED_ACTIVATION_ID, COMPRESSION_CRITERIA, CompressionRecord, Denial,
    EntryPoint, Gate, HARNESSES, HookGate, InvalidationIdentity, ManifestRefusal, ProjectionHook,
    Renewal, ResourceEvidence, TRACE_STAGES, VECTOR_LIMITS,
};
use daemon::projection_lifecycle::{MAX_RECORD_BYTES, ProjectionLifecycle};
use daemon::vector_admission::{
    DELTA_LIMIT, DISK_LIMIT, Ledger, RESIDENT_LIMIT, Refusal, ResourceClass,
};
use kernel::applicability::EvalBudget;
use kernel::{ArtifactDestination, ProjectScope};
use retrieval::ProjectionIdentity;
use retrieval::coverage::CoverageBounds;
use serde_json::{Value, json};
use support::embedding_fixtures::{
    Corpus, PROJECT, generation, kernel_incarnation_id, occurrence_of, tombstone,
};
use support::kernel_daemon::KernelDaemon;
use support::projection_gate::{
    HEAP_BYTES, LAG_LIMIT, LIMIT, campaign_json, empty_coverage, fixture_limit, identity,
    invalidation_json, manifest_json, passed_run_json, passing_evaluator, test_binding,
    write_record, write_records,
};

/// Refreshes `admission` for `identity` with an empty projection's coverage observed at `tip`.
fn refresh_at(admission: &ProjectionAdmission, identity: &ProjectionIdentity, tip: i64) -> Refresh {
    let coverage = empty_coverage(identity, tip);
    admission.refresh(Some(SelectedProjection {
        identity,
        coverage: Some(&coverage),
    }))
}

fn refresh_with(
    admission: &ProjectionAdmission,
    identity: &ProjectionIdentity,
    coverage: Option<&ProjectionCoverage>,
) -> Refresh {
    admission.refresh(Some(SelectedProjection { identity, coverage }))
}

/// Every hook's verdict at every entry point.
fn verdicts(gate: &HookGate) -> Vec<Result<(), Denial>> {
    ProjectionHook::ALL
        .iter()
        .flat_map(|hook| {
            EntryPoint::ALL
                .iter()
                .map(|entry| gate.admit(*hook, *entry).map(|_| ()))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn all_denied(gate: &HookGate, expected: impl Fn(ProjectionHook) -> Denial) {
    for (hook, verdict) in ProjectionHook::ALL.iter().flat_map(|hook| {
        EntryPoint::ALL
            .iter()
            .map(move |entry| (*hook, gate.admit(*hook, *entry).map(|_| ())))
    }) {
        assert_eq!(verdict, Err(expected(hook)), "{hook:?}");
    }
}

fn unbounded() -> EvalBudget {
    EvalBudget::new(
        Some(std::time::Instant::now() + Duration::from_secs(30)),
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
    )
}

/// The reader accepts only the caller's own owner-only regular records under an owner-only directory, under the size cap and of their schemas, and maps them onto the evaluator the test support builds by hand; the manifest's own refusals pass through, and a harness or capability the contract does not name refuses the campaign record.
#[test]
fn records_must_be_the_callers_own_regular_files_of_their_schemas() {
    let root = settled_scratch_home();
    let home = root.path();
    let identity = identity("k", 8);
    let manifest = manifest_json(&identity, &ProjectionHook::ALL);
    let campaign = campaign_json(&identity);

    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Missing(MANIFEST_RECORD)
    );
    assert_eq!(
        fs::symlink_metadata(home.join(ADMISSION_DIR))
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::NotFound
    );
    let missing_home = home.join("missing");
    assert_eq!(
        AdmissionInputs::read(&missing_home).unwrap_err(),
        InputRefusal::Missing(MANIFEST_RECORD)
    );
    assert_eq!(
        fs::symlink_metadata(&missing_home).unwrap_err().kind(),
        std::io::ErrorKind::NotFound
    );
    write_record(
        home,
        MANIFEST_RECORD,
        &serde_json::to_vec(&manifest).unwrap(),
    );
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Missing(EVIDENCE_RECORD)
    );
    write_records(home, &manifest, &campaign);
    let mut expected = passing_evaluator(&identity, 10, &ProjectionHook::ALL);
    for (name, limit) in expected.manifest.limits.iter_mut() {
        *limit = fixture_limit(name);
    }
    expected.evidence.resource = Some(ResourceEvidence {
        observer: APPROVED_OBSERVERS[0].to_owned(),
        decoded_heap_high_water_bytes: HEAP_BYTES,
    });
    // The records carry no vector limits, no compressed-activation flag, and no campaign, and the daemon names no binding of its own.
    for name in VECTOR_LIMITS {
        expected.manifest.limits.remove(name);
    }
    expected.manifest.compressed_activation = false;
    expected.evidence.compression = CompressionRecord::Absent;
    expected.binding = None;
    assert_eq!(
        AdmissionInputs::read(home)
            .unwrap()
            .evaluator(&identity, Some(empty_coverage(&identity, 10))),
        expected,
        "the records map onto the hand-built evaluator"
    );

    let dir = home.join(ADMISSION_DIR);
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o750)).unwrap();
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Unreadable {
            record: MANIFEST_RECORD,
            reason: "destination is not owner-only".to_owned(),
        },
        "a directory others may search is not trusted"
    );
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).unwrap();
    let elsewhere = settled_scratch_home();
    fs::rename(&dir, elsewhere.path().join("moved")).unwrap();
    std::os::unix::fs::symlink(elsewhere.path().join("moved"), &dir).unwrap();
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Unreadable {
            record: MANIFEST_RECORD,
            reason: "managed directory component".to_owned(),
        },
        "a symlinked directory is not followed"
    );
    fs::remove_file(&dir).unwrap();
    fs::rename(elsewhere.path().join("moved"), &dir).unwrap();
    AdmissionInputs::read(home).unwrap();

    let evidence_path = dir.join(EVIDENCE_RECORD);
    fs::set_permissions(&evidence_path, fs::Permissions::from_mode(0o640)).unwrap();
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Refused {
            record: EVIDENCE_RECORD,
            reason: "not the caller's own owner-only regular file",
        }
    );
    fs::set_permissions(&evidence_path, fs::Permissions::from_mode(0o600)).unwrap();
    fs::remove_file(&evidence_path).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&evidence_path)
        .unwrap();
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Refused {
            record: EVIDENCE_RECORD,
            reason: "not the caller's own owner-only regular file",
        },
        "a directory in place of the record"
    );
    fs::remove_dir(&evidence_path).unwrap();
    std::os::unix::fs::symlink(
        home.join(ADMISSION_DIR).join(MANIFEST_RECORD),
        &evidence_path,
    )
    .unwrap();
    assert!(
        matches!(
            AdmissionInputs::read(home).unwrap_err(),
            InputRefusal::Unreadable { record, .. } if record == EVIDENCE_RECORD
        ),
        "a symlink is not followed"
    );
    fs::remove_file(&evidence_path).unwrap();

    let mut padded = serde_json::to_vec(&campaign).unwrap();
    padded.resize(MAX_RECORD_BYTES as usize, b' ');
    write_record(home, EVIDENCE_RECORD, &padded);
    AdmissionInputs::read(home).expect("a record of exactly the cap is read");
    padded.push(b' ');
    write_record(home, EVIDENCE_RECORD, &padded);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Refused {
            record: EVIDENCE_RECORD,
            reason: "over the size cap",
        }
    );
    write_record(home, EVIDENCE_RECORD, b"{ not json");
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Malformed(EVIDENCE_RECORD)
    );

    let mut extra_field = campaign.clone();
    extra_field["approval_digest"] = json!("abc");
    write_records(home, &manifest, &extra_field);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Malformed(EVIDENCE_RECORD),
        "campaign provenance stays outside the record"
    );
    let mut bad_outcome = campaign.clone();
    bad_outcome["harness_runs"]["pi"] = json!({ "outcome": "skipped" });
    write_records(home, &manifest, &bad_outcome);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Malformed(EVIDENCE_RECORD)
    );
    let mut unbound_pass = campaign.clone();
    unbound_pass["harness_runs"]["pi"] = json!({ "outcome": "passed" });
    write_records(home, &manifest, &unbound_pass);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Malformed(EVIDENCE_RECORD),
        "a passed run names the identity it ran under"
    );
    let mut annotated_run = campaign.clone();
    annotated_run["harness_runs"]["pi"]["run_id"] = json!("r1");
    write_records(home, &manifest, &annotated_run);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Malformed(EVIDENCE_RECORD),
        "run provenance stays outside the record"
    );
    let mut unknown_harness = campaign.clone();
    unknown_harness["harness_runs"]["cursor"] = passed_run_json(&identity);
    write_records(home, &manifest, &unknown_harness);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::UnknownHarness("cursor".to_owned())
    );
    let mut long_harness = campaign.clone();
    long_harness["harness_runs"][format!("{}\n{}", "h".repeat(70), "tail")] =
        passed_run_json(&identity);
    write_records(home, &manifest, &long_harness);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::UnknownHarness("h".repeat(64)),
        "a refusal echoes a bounded, escaped prefix of the key"
    );
    let mut unknown_capability = campaign.clone();
    unknown_capability["capabilities"]["pi"]["host_mural_rendering"] = json!("supported");
    write_records(home, &manifest, &unknown_capability);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::UnknownCapability("host_mural_rendering".to_owned())
    );

    let mut missing_limit = manifest.clone();
    missing_limit["limits"]
        .as_object_mut()
        .unwrap()
        .remove("pending_bytes");
    write_records(home, &missing_limit, &campaign);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Manifest(ManifestRefusal::MissingLimit("pending_bytes".to_owned()))
    );
    let mut text_limit = manifest.clone();
    text_limit["limits"]["pending_bytes"] = json!("64");
    write_records(home, &text_limit, &campaign);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Manifest(ManifestRefusal::NonNumericLimit("pending_bytes".to_owned()))
    );
    let mut old_protocol = manifest.clone();
    old_protocol["protocol_version"] = json!("limits.v0");
    write_records(home, &old_protocol, &campaign);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Manifest(ManifestRefusal::ProtocolMismatch {
            manifest: "limits.v0".to_owned(),
            identity: "limits.v1".to_owned(),
        }),
        "a changed limit ships under a new protocol version on both records"
    );

    let mut long_protocol = manifest.clone();
    long_protocol["protocol_version"] = json!(format!("{}\n{}", "v".repeat(70), "tail"));
    write_records(home, &long_protocol, &campaign);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Manifest(ManifestRefusal::ProtocolMismatch {
            manifest: "v".repeat(64),
            identity: "limits.v1".to_owned(),
        }),
        "a manifest refusal echoes the same bounded prefix a campaign refusal does"
    );
    let mut unknown_hook = manifest.clone();
    unknown_hook["hooks"]["hook\nname\u{1b}[31m"] = json!({ "enabled": true });
    write_records(home, &unknown_hook, &campaign);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Manifest(ManifestRefusal::UnknownHook(
            "hook\\nname\\u{1b}[31m".to_owned()
        )),
        "a manifest key is escaped before it reaches a log line"
    );
    let mut unknown_limit = manifest.clone();
    unknown_limit["limits"][format!("{}\n", "l".repeat(70))] = json!(1);
    write_records(home, &unknown_limit, &campaign);
    assert_eq!(
        AdmissionInputs::read(home).unwrap_err(),
        InputRefusal::Manifest(ManifestRefusal::UnknownLimit("l".repeat(64)))
    );
}

/// AC2, AC3: a refresh without both records, or without a selected projection, leaves the gate closed; valid records with a selected projection admit every hook at every entry point, and each invalid dimension of the campaign record, the manifest's flags, or the live coverage denies every hook without a single grant in the ledger.
#[test]
fn refresh_installs_only_for_valid_records_and_a_selected_projection() {
    let root = settled_scratch_home();
    let home = root.path();
    let current = identity("k", 8);
    let admission = ProjectionAdmission::for_home(home);
    let gate = Arc::clone(admission.gate());

    assert_eq!(
        admission.refresh(None),
        Refresh::Closed(Closed::NoProjection),
        "nothing selected is decided before any record is read"
    );
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Closed(Closed::Inputs(InputRefusal::Missing(MANIFEST_RECORD)))
    );
    all_denied(&gate, |_| Denial::NoManifest);

    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &campaign_json(&current),
    );
    assert_eq!(
        admission.refresh(None),
        Refresh::Closed(Closed::NoProjection)
    );
    all_denied(&gate, |_| Denial::NoManifest);

    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Kept)
    );
    assert!(verdicts(&gate).iter().all(Result::is_ok));
    let granted = gate
        .ledger()
        .iter()
        .filter(|entry| entry.verdict.is_ok())
        .count();
    assert_eq!(granted, ProjectionHook::ALL.len() * EntryPoint::ALL.len());
    // The records carry no compressed-activation flag and no campaign: compressed activation refuses while every hook admits.
    assert_eq!(
        gate.admit_compressed_activation().unwrap_err(),
        Denial::CompressionDisabled
    );

    let mut other_epoch = current.clone();
    other_epoch.generation_epoch += 1;
    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &campaign_json(&other_epoch),
    );
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Invalidated)
    );
    all_denied(&gate, |_| Denial::EvidenceIdentity);

    write_records(
        home,
        &manifest_json(&other_epoch, &ProjectionHook::ALL),
        &campaign_json(&current),
    );
    let _ = refresh_at(&admission, &current, 10);
    all_denied(&gate, |_| Denial::ManifestIdentity);

    write_records(
        home,
        &manifest_json(&current, &[]),
        &campaign_json(&current),
    );
    let _ = refresh_at(&admission, &current, 10);
    all_denied(&gate, Denial::Disabled);

    let mut failed_run = campaign_json(&current);
    failed_run["harness_runs"]["pi"] = json!({ "outcome": "failed" });
    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &failed_run,
    );
    let _ = refresh_at(&admission, &current, 10);
    all_denied(&gate, |_| {
        Denial::Failed(Gate::BothHarness, "pi".to_owned())
    });

    let mut earlier_run = campaign_json(&current);
    earlier_run["harness_runs"]["pi"] = passed_run_json(&{
        let mut earlier = current.clone();
        earlier.generation_epoch -= 1;
        earlier
    });
    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &earlier_run,
    );
    let _ = refresh_at(&admission, &current, 10);
    all_denied(&gate, |_| Denial::EvidenceIdentity);

    let mut unmeasured = campaign_json(&current);
    unmeasured["resource"] = Value::Null;
    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &unmeasured,
    );
    let _ = refresh_at(&admission, &current, 10);
    all_denied(&gate, |_| Denial::Missing(Gate::Resource));

    let mut over_limit = campaign_json(&current);
    over_limit["resource"]["decoded_heap_high_water_bytes"] = json!(LIMIT + 1);
    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &over_limit,
    );
    let _ = refresh_at(&admission, &current, 10);
    all_denied(&gate, |_| Denial::LimitExceeded {
        limit: "decoded_heap_high_water_bytes".to_owned(),
        observed: LIMIT + 1,
        max: LIMIT,
    });

    let mut charge_observer = campaign_json(&current);
    charge_observer["resource"]["observer"] = json!("logical-admission-charges");
    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &charge_observer,
    );
    let _ = refresh_at(&admission, &current, 10);
    all_denied(&gate, |_| {
        Denial::UnapprovedObserver("logical-admission-charges".to_owned())
    });

    let mut long_observer = campaign_json(&current);
    long_observer["resource"]["observer"] =
        json!(format!("{}\n{}", "o".repeat(60), "x".repeat(200)));
    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &long_observer,
    );
    let _ = refresh_at(&admission, &current, 10);
    all_denied(&gate, |_| {
        Denial::UnapprovedObserver(format!("{}\\n{}", "o".repeat(60), "x".repeat(3)))
    });

    let mut unproved = campaign_json(&current);
    unproved["capabilities"]["opencode"]
        .as_object_mut()
        .unwrap()
        .remove("durable_session_identity");
    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &unproved,
    );
    let _ = refresh_at(&admission, &current, 10);
    all_denied(&gate, |_| Denial::Unsupported {
        harness: "opencode".to_owned(),
        capability: "durable_session_identity".to_owned(),
    });

    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &campaign_json(&current),
    );
    let _ = refresh_with(&admission, &current, None);
    all_denied(&gate, |_| Denial::Missing(Gate::ClassCoverage));

    let mut stale = empty_coverage(&current, 20);
    stale.report.checkpoint.checkpoint_commit_seq = 20 - LAG_LIMIT as i64 - 1;
    let _ = refresh_with(&admission, &current, Some(&stale));
    all_denied(&gate, |_| Denial::Stale {
        lag: LAG_LIMIT as i64 + 1,
        max: LAG_LIMIT,
    });
    // The lifecycle owner's work was admitted over the stale family, so evidence that refuses that work as well withdraws the grants issued before it.
    assert_eq!(
        refresh_with(&admission, &current, None),
        Refresh::Installed(Renewal::Invalidated)
    );

    let ledger = gate.ledger();
    assert_eq!(
        ledger.iter().filter(|entry| entry.verdict.is_ok()).count(),
        granted,
        "no denied dimension produced a grant"
    );
}

/// AC2, AC4: fresh coverage that still admits the running work keeps its grant; a manifest that withdraws a hook, or coverage that has gone stale, cancels every grant issued before it.
#[test]
fn renewal_keeps_grants_fresh_evidence_admits_and_cancels_withdrawn_ones() {
    let root = settled_scratch_home();
    let home = root.path();
    let current = identity("k", 8);
    let admission = ProjectionAdmission::for_home(home);
    let gate = admission.gate();
    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &campaign_json(&current),
    );
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Kept)
    );
    let grant = gate
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Startup)
        .unwrap();

    assert_eq!(
        refresh_at(&admission, &current, 13),
        Refresh::Installed(Renewal::Kept)
    );
    assert!(!grant.invalidated.is_cancelled());
    gate.check_limits(&grant, &(&current).into(), &[("pending_count", 1)])
        .unwrap();

    write_records(
        home,
        &manifest_json(
            &current,
            &ProjectionHook::ALL
                .into_iter()
                .filter(|hook| *hook != ProjectionHook::GitLeases)
                .collect::<Vec<_>>(),
        ),
        &campaign_json(&current),
    );
    assert_eq!(
        refresh_at(&admission, &current, 13),
        Refresh::Installed(Renewal::Invalidated),
        "a withdrawn hook cancels grants even for hooks still enabled"
    );
    assert!(grant.invalidated.is_cancelled());
    assert_eq!(
        gate.check_limits(&grant, &(&current).into(), &[("pending_count", 1)]),
        Err(Denial::Invalidated)
    );
    let grant = gate
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    assert_eq!(
        gate.admit(ProjectionHook::GitLeases, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::Disabled(ProjectionHook::GitLeases)
    );

    let mut stale = empty_coverage(&current, 30);
    stale.report.checkpoint.checkpoint_commit_seq = 30 - LAG_LIMIT as i64 - 1;
    assert_eq!(
        refresh_with(&admission, &current, Some(&stale)),
        Refresh::Installed(Renewal::Invalidated),
        "a startup grant does not survive coverage that fell behind"
    );
    assert!(grant.invalidated.is_cancelled());
    assert_eq!(
        gate.admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::Stale {
            lag: LAG_LIMIT as i64 + 1,
            max: LAG_LIMIT
        }
    );

    assert_eq!(
        refresh_at(&admission, &current, 30),
        Refresh::Installed(Renewal::Kept),
        "no grant was outstanding to invalidate"
    );
    let grant = gate
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    let mut tightened = manifest_json(&current, &ProjectionHook::ALL);
    tightened["limits"]["pending_count"] = json!(LIMIT - 1);
    write_records(home, &tightened, &campaign_json(&current));
    assert_eq!(
        refresh_at(&admission, &current, 30),
        Refresh::Installed(Renewal::Invalidated),
        "a changed limit cancels grants even when it denies no hook"
    );
    assert!(grant.invalidated.is_cancelled());

    let grant = gate
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    assert_eq!(
        admission.refresh(None),
        Refresh::Closed(Closed::NoProjection)
    );
    assert!(
        grant.invalidated.is_cancelled(),
        "deselection cancels grants"
    );
    assert_eq!(
        gate.admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::NoManifest
    );

    assert_eq!(
        refresh_at(&admission, &current, 30),
        Refresh::Installed(Renewal::Kept)
    );
    let grant = gate
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    fs::remove_file(home.join(ADMISSION_DIR).join(EVIDENCE_RECORD)).unwrap();
    assert_eq!(
        refresh_at(&admission, &current, 30),
        Refresh::Closed(Closed::Inputs(InputRefusal::Missing(EVIDENCE_RECORD)))
    );
    assert!(grant.invalidated.is_cancelled());
    assert_eq!(
        gate.admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::NoManifest
    );
}

#[test]
fn refresh_closes_an_existing_grant_if_its_resolved_ancestor_is_now_a_link() {
    let scratch = settled_scratch_home();
    let ancestor = scratch.path().join("tree");
    let home = ancestor.join("data");
    fs::create_dir_all(&home).unwrap();
    let current = identity("k", 8);
    write_records(
        &home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &campaign_json(&current),
    );
    let admission = ProjectionAdmission::for_home(&home);
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Kept)
    );
    let grant = admission
        .gate()
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Startup)
        .unwrap();

    let moved = scratch.path().join("moved");
    fs::rename(&ancestor, &moved).unwrap();
    std::os::unix::fs::symlink(&moved, &ancestor).unwrap();
    assert!(matches!(
        refresh_at(&admission, &current, 10),
        Refresh::Closed(Closed::Inputs(InputRefusal::Unreadable {
            record: MANIFEST_RECORD,
            ..
        }))
    ));
    assert!(grant.invalidated.is_cancelled());
    all_denied(admission.gate(), |_| Denial::NoManifest);
    assert!(
        AdmissionInputs::read(&moved.join("data"))
            .unwrap()
            .applies_to(&current)
    );
}

/// AC2, AC4: a disabled gate takes the refreshed evaluator for cleanup and recovery but admits nothing until authorized recovery, and a closed owner refreshes nothing.
#[test]
fn a_disabled_gate_and_a_closed_owner_admit_nothing_after_a_refresh() {
    let root = settled_scratch_home();
    let home = root.path();
    let current = identity("k", 8);
    let admission = ProjectionAdmission::for_home(home);
    let gate = admission.gate();
    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &campaign_json(&current),
    );
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Kept)
    );
    let grant = gate
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    ProjectionLifecycle::open(home)
        .unwrap()
        .disable(gate, 1_000)
        .unwrap();
    assert!(grant.invalidated.is_cancelled());
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Disabled)
    );
    all_denied(gate, |_| Denial::RecoveryRequired);

    admission.close();
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Closed(Closed::ShutDown)
    );
    assert_eq!(
        gate.admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::RecoveryRequired
    );
}

/// AC4: the records persist across a restart but the grant does not: a reopened owner denies until it refreshes, and the refreshed evaluator equals the one the records described before. The running daemon binds its owner to the store's data home, starts closed, and stays closed when no family is selected, whatever the records say.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_reopens_the_gate_closed_until_it_refreshes() {
    let root = settled_scratch_home();
    let home = root.path();
    let current = identity("k", 8);
    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &campaign_json(&current),
    );
    let before = {
        let admission = ProjectionAdmission::for_home(home);
        let _ = refresh_at(&admission, &current, 10);
        admission
            .gate()
            .admit(ProjectionHook::GitIngest, EntryPoint::Dispatch)
            .unwrap();
        AdmissionInputs::read(home)
            .unwrap()
            .evaluator(&current, Some(empty_coverage(&current, 10)))
    };
    let admission = ProjectionAdmission::for_home(home);
    assert_eq!(
        admission
            .gate()
            .admit(ProjectionHook::GitIngest, EntryPoint::Startup)
            .unwrap_err(),
        Denial::NoManifest
    );
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Kept)
    );
    assert_eq!(
        AdmissionInputs::read(home)
            .unwrap()
            .evaluator(&current, Some(empty_coverage(&current, 10))),
        before
    );

    let daemon = KernelDaemon::start_in(settled_scratch_home(), None).await;
    let data_home = daemon.data_home().to_owned();
    // The owner binds after the kernel reports ready, so the accessor may trail the start by a moment.
    let started = std::time::Instant::now();
    let owner = loop {
        if let Some(owner) = daemon.handler().search_lifecycle() {
            break owner;
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "a SQLite store binds the admission owner"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    let admission = owner.admission();
    all_denied(admission.gate(), |_| Denial::NoManifest);
    write_records(
        &data_home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &campaign_json(&current),
    );
    assert_eq!(
        admission.refresh(None),
        Refresh::Closed(Closed::NoProjection),
        "records alone select no family"
    );
    all_denied(admission.gate(), |_| Denial::NoManifest);
    assert_eq!(
        refresh_at(admission, &current, 0),
        Refresh::Installed(Renewal::Kept)
    );
    let grant = admission
        .gate()
        .admit(ProjectionHook::MessageCleanup, EntryPoint::Dispatch)
        .unwrap();
    daemon.shutdown().await;
    assert!(grant.invalidated.is_cancelled(), "shutdown closes the gate");
}

/// AC1: valid records with coverage observed on a real projection let message cleanup inspect the projection; the same slice under records that enable no hook inspects nothing, so an evaluator that always denied would fail this control.
#[test]
fn record_fed_evidence_reaches_message_cleanup_and_all_disabled_records_reach_nothing() {
    let root = settled_scratch_home();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let retired = corpus.publish("retired", "retired text");
    let (projection, rows) = corpus.bootstrap(home);
    tombstone(
        &projection,
        occurrence_of(&rows, &retired),
        corpus.tip() + 1,
    );
    let incarnation = kernel_incarnation_id(home);
    let current = support::embedding_fixtures::identity(&incarnation);
    let coverage: ProjectionCoverage = observe_coverage(
        &projection,
        &corpus.kernel,
        &incarnation,
        &ProjectScope::new(PROJECT).unwrap(),
        ArtifactDestination::Remote,
        &generation(),
        CoverageBounds {
            max_live_per_class: NonZeroUsize::new(64).unwrap(),
            max_tombstoned_per_class: NonZeroUsize::new(64).unwrap(),
        },
    )
    .unwrap()
    .unwrap();
    let admission = ProjectionAdmission::for_home(home);
    let bounds = CleanupBounds {
        page_rows: NonZeroUsize::new(4).unwrap(),
        max_pages: NonZeroUsize::new(4).unwrap(),
        max_reclaimed: NonZeroUsize::new(4).unwrap(),
    };

    write_records(
        home,
        &manifest_json(&current, &[]),
        &campaign_json(&current),
    );
    assert_eq!(
        refresh_with(&admission, &current, Some(&coverage)),
        Refresh::Installed(Renewal::Kept)
    );
    let report = MessageCleanup::new(&projection, incarnation.clone(), i64::MAX)
        .run_slice(admission.gate(), bounds, &unbounded())
        .unwrap();
    assert_eq!(
        report.stop,
        Some(CleanupStop::Denied(Denial::Disabled(
            ProjectionHook::MessageCleanup
        )))
    );
    assert_eq!(report.inspected, 0);

    write_records(
        home,
        &manifest_json(&current, &ProjectionHook::ALL),
        &campaign_json(&current),
    );
    assert_eq!(
        refresh_with(&admission, &current, Some(&coverage)),
        Refresh::Installed(Renewal::Invalidated)
    );
    let report = MessageCleanup::new(&projection, incarnation, i64::MAX)
        .run_slice(admission.gate(), bounds, &unbounded())
        .unwrap();
    assert_eq!(report.stop, None, "the admitted slice ran to its end");
    assert!(report.inspected > 0, "the slice inspected the projection");
    let ledger = admission.gate().ledger();
    assert_eq!(ledger.len(), 2);
    assert_eq!(
        ledger[0].verdict,
        Err(Denial::Disabled(ProjectionHook::MessageCleanup))
    );
    assert_eq!(ledger[1].verdict, Ok(()));
}

/// A campaign record that carries a passing compression section under `identity` and the given vector limits.
fn compression_json(identity: &ProjectionIdentity, limits: u64) -> Value {
    let traces: serde_json::Map<String, Value> = HARNESSES
        .iter()
        .map(|harness| {
            (
                (*harness).to_owned(),
                json!({ "kind": "real", "stages": TRACE_STAGES }),
            )
        })
        .collect();
    let criteria: serde_json::Map<String, Value> = COMPRESSION_CRITERIA
        .iter()
        .map(|criterion| ((*criterion).to_owned(), json!("passed")))
        .collect();
    let vector_limits: serde_json::Map<String, Value> = VECTOR_LIMITS
        .iter()
        .map(|name| ((*name).to_owned(), json!(limits)))
        .collect();
    json!({
        "identity": invalidation_json(identity),
        "binding": {
            "build": "eidnara-test-build",
            "corpus_sha256": "c".repeat(64),
            "quantizer_recipe": "scalar-int8-symmetric.v1",
            "hardware": "test-hardware",
            "harnesses": { "opencode": "test", "pi": "test" },
        },
        "limits": vector_limits,
        "criteria": criteria,
        "traces": traces,
        "revoked": false,
    })
}

#[test]
fn a_recorded_campaign_and_flag_reach_the_evaluator_but_never_authorize_without_the_daemons_binding()
 {
    let dir = settled_scratch_home();
    let home = dir.path();
    let current = identity("k", 8);
    let admission = ProjectionAdmission::for_home(home);
    let gate = admission.gate();

    let mut manifest = manifest_json(&current, &ProjectionHook::ALL);
    manifest["hooks"][COMPRESSED_ACTIVATION_ID] = json!({ "enabled": true });
    for name in VECTOR_LIMITS {
        manifest["limits"][name] = json!(LIMIT);
    }
    let mut campaign = campaign_json(&current);
    campaign["compression"] = compression_json(&current, LIMIT);
    write_records(home, &manifest, &campaign);
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Kept)
    );
    assert!(verdicts(gate).iter().all(Result::is_ok));
    // Every recorded dimension is present and passing, and the flag is on; only the daemon's own binding is missing, so production stays refused.
    assert_eq!(
        gate.admit_compressed_activation().unwrap_err(),
        Denial::Missing(Gate::Compression)
    );
    let inputs = AdmissionInputs::read(home).unwrap();
    let mut evaluator = inputs.evaluator(&current, Some(empty_coverage(&current, 10)));
    assert!(evaluator.manifest.compressed_activation);
    assert!(matches!(
        evaluator.evidence.compression,
        CompressionRecord::Campaign(_)
    ));
    assert!(evaluator.binding.is_none());
    // The missing binding is the only refusal.
    evaluator.binding = Some(test_binding());
    assert_eq!(evaluator.judge_compressed_activation(), Ok(()));

    // Malformed compression evidence denies compressed activation but leaves hook admission open.
    let hook_grant = gate
        .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Explicit)
        .unwrap();
    let malformed = Denial::Failed(
        Gate::Compression,
        "the compression section is malformed".to_owned(),
    );
    campaign["compression"]["traces"]["other"] = json!({ "kind": "real", "stages": TRACE_STAGES });
    write_records(home, &manifest, &campaign);
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Kept)
    );
    assert!(!hook_grant.invalidated.is_cancelled());
    assert!(verdicts(gate).iter().all(Result::is_ok));
    assert_eq!(gate.admit_compressed_activation().unwrap_err(), malformed);
    campaign["compression"] = json!({ "revoked": false });
    write_records(home, &manifest, &campaign);
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Kept)
    );
    assert!(verdicts(gate).iter().all(Result::is_ok));
    assert_eq!(gate.admit_compressed_activation().unwrap_err(), malformed);
    assert_eq!(
        AdmissionInputs::read(home)
            .unwrap()
            .evaluator(&current, Some(empty_coverage(&current, 10)))
            .evidence
            .compression,
        CompressionRecord::Malformed
    );
}

/// A durable `Disabled` record written under another owner denies compressed activation the way it denies every hook, before any hook admission has latched this owner's gate.
#[test]
fn a_durable_disabled_record_denies_compressed_activation_before_any_hook_observes_it() {
    let dir = settled_scratch_home();
    let home = dir.path();
    let current = identity("k", 8);
    let mut manifest = manifest_json(&current, &ProjectionHook::ALL);
    manifest["hooks"][COMPRESSED_ACTIVATION_ID] = json!({ "enabled": true });
    for name in VECTOR_LIMITS {
        manifest["limits"][name] = json!(LIMIT);
    }
    let mut campaign = campaign_json(&current);
    campaign["compression"] = compression_json(&current, LIMIT);
    write_records(home, &manifest, &campaign);
    {
        let writer = ProjectionAdmission::for_home(home);
        assert_eq!(
            refresh_at(&writer, &current, 10),
            Refresh::Installed(Renewal::Kept)
        );
        ProjectionLifecycle::open(home)
            .unwrap()
            .disable(writer.gate(), 1_000)
            .unwrap();
    }

    let admission = ProjectionAdmission::for_home(home);
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Kept)
    );
    assert_eq!(
        admission.gate().admit_compressed_activation().unwrap_err(),
        Denial::RecoveryRequired,
        "the durable stop is observed by activation itself, not only by a hook admission"
    );
    assert_eq!(
        admission
            .gate()
            .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Explicit)
            .unwrap_err(),
        Denial::RecoveryRequired
    );
}

/// The ledger's limit names are the manifest parser's: vector limits read from the admission record bound reservations and delta admission through the ledger at the exact values the record carries.
#[test]
fn parsed_vector_limits_bound_the_ledger() {
    let dir = settled_scratch_home();
    let home = dir.path();
    let current = identity("k", 8);
    let admission = ProjectionAdmission::for_home(home);
    let gate = admission.gate();
    let mut manifest = manifest_json(&current, &ProjectionHook::ALL);
    manifest["limits"][RESIDENT_LIMIT] = json!(100);
    manifest["limits"][DISK_LIMIT] = json!(100);
    manifest["limits"][DELTA_LIMIT] = json!(1);
    write_records(home, &manifest, &campaign_json(&current));
    assert_eq!(
        refresh_at(&admission, &current, 10),
        Refresh::Installed(Renewal::Kept)
    );
    let grant = gate
        .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Explicit)
        .unwrap();
    let ledger = Ledger::new(Arc::clone(gate), InvalidationIdentity::from(&current));
    let _held = ledger.reserve(&grant, ResourceClass::Text, 100).unwrap();
    assert_eq!(
        ledger.reserve(&grant, ResourceClass::Text, 1).unwrap_err(),
        Refusal::Denied(Denial::LimitExceeded {
            limit: RESIDENT_LIMIT.to_owned(),
            observed: 101,
            max: 100
        })
    );
    assert_eq!(ledger.admit_deltas(&grant, 1), Ok(()));
    assert_eq!(
        ledger.admit_deltas(&grant, 2).unwrap_err(),
        Denial::LimitExceeded {
            limit: DELTA_LIMIT.to_owned(),
            observed: 2,
            max: 1
        }
    );
}

fn settled_scratch_home() -> tempfile::TempDir {
    tempfile::tempdir_in(fs::canonicalize(std::env::temp_dir()).unwrap()).unwrap()
}

/// Installation applies the daemon's own parse, refuses a mismatched pair or a malformed record without touching the installed records, and publishes owner-only files that the daemon then reads back.
#[test]
fn installation_validates_and_publishes_owner_only_records() {
    use daemon::projection_admission::{InstallRefusal, install};

    let home = settled_scratch_home();
    let identity = support::embedding_fixtures::identity("installed-kernel");
    let manifest = serde_json::to_vec(&manifest_json(&identity, &ProjectionHook::ALL)).unwrap();
    let campaign = serde_json::to_vec(&campaign_json(&identity)).unwrap();
    install(home.path(), &manifest, &campaign).unwrap();
    let dir = home.path().join(ADMISSION_DIR);
    assert_eq!(
        fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
        0o700
    );
    for record in [MANIFEST_RECORD, EVIDENCE_RECORD] {
        assert_eq!(
            fs::metadata(dir.join(record)).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    let inputs = AdmissionInputs::read(home.path()).unwrap();
    assert!(inputs.applies_to(&identity));

    let mut other = identity.clone();
    other.embedding_model = "another-model".to_owned();
    let mismatched = serde_json::to_vec(&campaign_json(&other)).unwrap();
    assert_eq!(
        install(home.path(), &manifest, &mismatched),
        Err(InstallRefusal::IdentityMismatch)
    );
    assert!(matches!(
        install(home.path(), b"{", &campaign),
        Err(InstallRefusal::Inputs(InputRefusal::Malformed(
            MANIFEST_RECORD
        )))
    ));
    let oversized = vec![b' '; MAX_RECORD_BYTES as usize + 1];
    assert!(matches!(
        install(home.path(), &oversized, &campaign),
        Err(InstallRefusal::TooLarge { .. })
    ));
    assert!(
        AdmissionInputs::read(home.path())
            .unwrap()
            .applies_to(&identity)
    );

    // A second valid pair replaces the first.
    let mut next = identity.clone();
    next.generation_epoch += 1;
    install(
        home.path(),
        &serde_json::to_vec(&manifest_json(&next, &ProjectionHook::ALL)).unwrap(),
        &serde_json::to_vec(&campaign_json(&next)).unwrap(),
    )
    .unwrap();
    let reinstalled = AdmissionInputs::read(home.path()).unwrap();
    assert!(reinstalled.applies_to(&next) && !reinstalled.applies_to(&identity));

    // A directory the daemon would refuse is refused before anything is written.
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(
        install(home.path(), &manifest, &campaign),
        Err(InstallRefusal::Directory(_))
    ));
    let linked = settled_scratch_home();
    let target = settled_scratch_home();
    fs::set_permissions(target.path(), fs::Permissions::from_mode(0o700)).unwrap();
    std::os::unix::fs::symlink(target.path(), linked.path().join(ADMISSION_DIR)).unwrap();
    assert!(matches!(
        install(linked.path(), &manifest, &campaign),
        Err(InstallRefusal::Directory(_))
    ));
    assert!(fs::read_dir(target.path()).unwrap().next().is_none());
}

#[test]
fn installation_creates_missing_roots_only_beneath_admitted_parents() {
    use daemon::projection_admission::{InstallRefusal, install};

    let sandbox = settled_scratch_home();
    let identity = support::embedding_fixtures::identity("installed-kernel");
    let manifest = serde_json::to_vec(&manifest_json(&identity, &ProjectionHook::ALL)).unwrap();
    let campaign = serde_json::to_vec(&campaign_json(&identity)).unwrap();
    let original = sandbox.path().join("empty");
    fs::create_dir(&original).unwrap();
    let link = sandbox.path().join("unresolved");
    std::os::unix::fs::symlink(&original, &link).unwrap();
    for home in [&link, &link.join("data")] {
        assert!(matches!(
            install(home, &manifest, &campaign),
            Err(InstallRefusal::Directory(_))
        ));
        assert!(fs::read_dir(&original).unwrap().next().is_none());
    }
    let unsafe_ancestor = sandbox.path().join("shared");
    fs::create_dir(&unsafe_ancestor).unwrap();
    fs::set_permissions(&unsafe_ancestor, fs::Permissions::from_mode(0o777)).unwrap();
    let refused = install(&unsafe_ancestor.join("data"), &manifest, &campaign).unwrap_err();
    let InstallRefusal::Directory(detail) = refused else {
        panic!("expected a directory refusal, got {refused:?}");
    };
    assert!(
        detail.contains(unsafe_ancestor.to_str().unwrap()),
        "{detail}"
    );
    assert!(
        !detail.contains(unsafe_ancestor.join("data").to_str().unwrap()),
        "{detail}"
    );
    assert!(fs::read_dir(&unsafe_ancestor).unwrap().next().is_none());
    assert_eq!(
        fs::metadata(&unsafe_ancestor).unwrap().permissions().mode() & 0o777,
        0o777,
    );

    let home = sandbox.path().join("new").join("data");
    install(&home, &manifest, &campaign).unwrap();
    assert!(AdmissionInputs::read(&home).unwrap().applies_to(&identity));
}

#[test]
fn installation_does_not_repair_an_existing_inaccessible_ancestor() {
    use daemon::projection_admission::{InstallRefusal, install};

    if rustix::process::geteuid().is_root() {
        return;
    }
    let scratch = settled_scratch_home();
    let ancestor = scratch.path().join("no-access");
    fs::create_dir(&ancestor).unwrap();
    let current = identity("k", 8);
    let manifest = serde_json::to_vec(&manifest_json(&current, &ProjectionHook::ALL)).unwrap();
    let campaign = serde_json::to_vec(&campaign_json(&current)).unwrap();
    fs::set_permissions(&ancestor, fs::Permissions::from_mode(0o000)).unwrap();
    let open = fs::File::open(&ancestor);
    let home = ancestor.join("data");
    let read = AdmissionInputs::read(&home);
    let result = install(&home, &manifest, &campaign);
    let mode = fs::metadata(&ancestor).unwrap().permissions().mode() & 0o777;
    fs::set_permissions(&ancestor, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(
        read.unwrap_err(),
        InputRefusal::Unreadable {
            record: MANIFEST_RECORD,
            reason: "open_component: PermissionDenied".to_owned(),
        },
    );
    assert_eq!(
        open.unwrap_err().kind(),
        std::io::ErrorKind::PermissionDenied
    );
    assert!(
        matches!(result, Err(InstallRefusal::Write { replaced, reason })
        if replaced.is_empty() && reason.contains(ancestor.to_str().unwrap()))
    );
    assert_eq!(mode, 0o000);
    assert!(fs::read_dir(&ancestor).unwrap().next().is_none());
}

#[test]
fn installation_publishes_and_cleans_up_in_the_admitted_directory() {
    use daemon::projection_admission::{InstallRefusal, install_with_admitted_directory_for_test};

    for fail_promotion in [false, true] {
        let home = settled_scratch_home();
        let current = identity("k", 8);
        let manifest = serde_json::to_vec(&manifest_json(&current, &ProjectionHook::ALL)).unwrap();
        let campaign = serde_json::to_vec(&campaign_json(&current)).unwrap();
        let named = home.path().join(ADMISSION_DIR);
        let held = home.path().join("held");
        let result =
            install_with_admitted_directory_for_test(home.path(), &manifest, &campaign, || {
                fs::rename(&named, &held).unwrap();
                fs::DirBuilder::new().mode(0o700).create(&named).unwrap();
                if fail_promotion {
                    // A record cannot be renamed over a directory. This fails after its temp was written.
                    fs::create_dir(held.join(EVIDENCE_RECORD)).unwrap();
                }
            });
        assert_eq!(fs::read(held.join(MANIFEST_RECORD)).unwrap(), manifest);
        assert!(fs::read_dir(&named).unwrap().next().is_none());
        assert_eq!(
            fs::read_dir(&held).unwrap().count(),
            2,
            "no staging temp remains"
        );
        if fail_promotion {
            assert!(matches!(result, Err(InstallRefusal::Write { replaced, .. })
                if replaced == [MANIFEST_RECORD]));
            assert!(held.join(EVIDENCE_RECORD).is_dir());
        } else {
            result.unwrap();
            assert_eq!(fs::read(held.join(EVIDENCE_RECORD)).unwrap(), campaign);
        }
    }
}

#[test]
fn concurrent_installations_are_serialized_by_the_directory_lock() {
    use daemon::projection_admission::install;

    let home = settled_scratch_home();
    let identity = support::embedding_fixtures::identity("installed-kernel");
    let manifest = serde_json::to_vec(&manifest_json(&identity, &ProjectionHook::ALL)).unwrap();
    let campaign = serde_json::to_vec(&campaign_json(&identity)).unwrap();
    install(home.path(), &manifest, &campaign).unwrap();
    let dir = fs::File::open(home.path().join(ADMISSION_DIR)).unwrap();
    rustix::fs::flock(&dir, rustix::fs::FlockOperation::LockExclusive).unwrap();
    let installer = std::thread::spawn({
        let home = home.path().to_path_buf();
        move || install(&home, &manifest, &campaign)
    });
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        !installer.is_finished(),
        "the installer published under another holder's lock"
    );
    rustix::fs::flock(&dir, rustix::fs::FlockOperation::Unlock).unwrap();
    installer.join().unwrap().unwrap();
}

#[test]
#[ignore = "launched by `installation_repairs_the_modes_a_umask_narrowed`"]
fn umask_installation_child() {
    use daemon::projection_admission::install;

    let home = std::path::PathBuf::from(std::env::var("UMASK_CHILD_HOME").unwrap());
    let identity = support::embedding_fixtures::identity("installed-kernel");
    let manifest = serde_json::to_vec(&manifest_json(&identity, &ProjectionHook::ALL)).unwrap();
    let campaign = serde_json::to_vec(&campaign_json(&identity)).unwrap();
    rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o100));
    install(&home, &manifest, &campaign).unwrap();
    let dir = home.join(ADMISSION_DIR);
    assert_eq!(
        fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
        0o700
    );
    rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o400));
    install(&home, &manifest, &campaign).unwrap();
    for record in [MANIFEST_RECORD, EVIDENCE_RECORD] {
        assert_eq!(
            fs::metadata(dir.join(record)).unwrap().permissions().mode() & 0o777,
            0o600,
            "{record}"
        );
    }
    assert!(AdmissionInputs::read(&home).unwrap().applies_to(&identity));
}

#[test]
fn installation_repairs_the_modes_a_umask_narrowed() {
    let home = settled_scratch_home();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "umask_installation_child", "--ignored"])
        .env("UMASK_CHILD_HOME", home.path())
        .status()
        .unwrap();
    assert!(status.success(), "{status}");
}
