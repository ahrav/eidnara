//! Exercises the daemon's lifecycle owner from a recorded request through selection, completion, pinned reads, disable, authorized recovery, and restart, then the same convergence through a running daemon.

mod support;

use std::io::BufRead as _;
use std::num::{NonZeroU64, NonZeroUsize};
use std::os::unix::fs::{MetadataExt, PermissionsExt as _};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use daemon::identity_sweep::IdentitySweeper;
use daemon::kernel_route_fixtures::sha256_hex;
use daemon::projection_admission::{ADMISSION_DIR, EVIDENCE_RECORD, InputRefusal, MANIFEST_RECORD};
use daemon::projection_gates::{Denial, EntryPoint, Gate, ProjectionHook};
use daemon::projection_lifecycle::{
    Cause, ConsumerBinding, ControlState, LifecycleRequest, ProjectionLifecycle, RecoveryTarget,
    Transition,
};
use daemon::search_catchup::{
    Blocked, CatchUpConsumer, EpisodeBounds, EpisodeEnd, EpisodeEvent, SearchCatchUp,
};
use daemon::search_lifecycle_owner::{
    IDENTITY_CONTRACT_VERSION, PROJECTION_POLICY_VERSION, SearchLifecycleOwner, SliceEvent,
    SliceOutcome, SpecRefusal,
};
use daemon::search_replacement::BuildError;
use daemon::search_replacement::selection::SearchReader;
use daemon::search_replacement::selection::disable::DisableEvent;
use daemon::search_replacement::selection::recovery::RecoveryProgress;
use daemon::search_replacement::selection::retirement::RetirementEvent;
use daemon::search_writer::QuarantineKind;
use host_runtime::SecondaryComponent;
use host_runtime::lifecycle::LifecycleTransactionLock;
use host_runtime::local_embeddings::LaneInfo;
use host_runtime::local_embeddings::{
    LocalEmbeddingsComponent, LocalEmbeddingsConfig, LocalEmbeddingsLimits, LocalEmbeddingsStatus,
};
use kernel::applicability::EvalBudget;
use kernel::source_identity::OccurrenceClass;
use kernel::{
    ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest, ArtifactDestination,
    CommitPageBounds, KernelStore, ProjectScope, SourceHoldAdmission, SourceHoldBinding,
    SourcePageBounds,
};
use retrieval::batch::BatchBounds;
use retrieval::exact::{
    Authority, CertificateRefusal, CompletenessCertificate, ExactProof, ExactQuery,
    ProofInvalidation, RequestIntent, Resolution, ResolveBounds, ResolveRefusal, ResolveRequest,
    resolve, validate_for_use,
};
use retrieval::lexical::{LexicalBounds, RetrievalBounds, analyze_segments, compile, scan};
use retrieval::{PersistBounds, ProjectionIdentity};
use serde_json::Value;
use support::data_files::holding;
use support::embedding_fixtures::{
    Corpus, GENERATION, TestEngine, budget, component, identity, kernel_incarnation_id,
};
use support::in_process_host::{lifecycle_state, start_host, watchdog};
use support::kernel_daemon::KernelDaemon;
use support::projection_gate::{
    LAG_LIMIT, LIMIT, campaign_json, manifest_json, manifest_json_with, write_records,
};
use tokio_util::sync::CancellationToken;

/// The consumer the rebuilt family registers; the corpus fixture already registers `search`.
const CONSUMER: &str = "search-lifecycle";

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

fn slice_budget() -> EvalBudget {
    budget(Duration::from_secs(20))
}

fn lane() -> LocalEmbeddingsComponent {
    component(&TestEngine::new(), LocalEmbeddingsLimits::default())
}

fn owner(home: &Path, kernel: &Arc<KernelStore>) -> SearchLifecycleOwner {
    SearchLifecycleOwner::for_home(home, Arc::clone(kernel), lane())
}

/// A rebuild of an unregistered home under this test's consumer and the fixture generation.
fn rebuild(home: &Path) -> LifecycleRequest {
    LifecycleRequest {
        transition: Transition::Rebuilding,
        selected_generation: "unregistered".to_owned(),
        kernel_incarnation_id: kernel_incarnation_id(home),
        consumer: ConsumerBinding {
            consumer_id: CONSUMER.to_owned(),
            generation_id: GENERATION.to_owned(),
        },
        cause: Cause::DeletedAfterPruning,
        attempt_id: "rebuild-attempt".to_owned(),
        recovery_target: None,
        allowance: 3,
        deadline: now() + 60_000,
        authorization_ref: None,
    }
}

fn records(home: &Path) {
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json(&identity, &ProjectionHook::ALL),
        &campaign_json(&identity),
    );
}

fn control(home: &Path) -> ControlState {
    support::flock::open_lifecycle(home).read()
}

/// The identity constants agree with the frozen construction contract and the source policy the fixtures were built under.
#[test]
fn identity_constants_match_the_construction_contract() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../kernel/tests/fixtures/search-projection/construction-contracts.json");
    let contracts: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(
        contracts["identity_contract_version"],
        IDENTITY_CONTRACT_VERSION
    );
    assert_eq!(
        PROJECTION_POLICY_VERSION,
        support::embedding_fixtures::POLICY
    );
}

#[test]
fn every_recorded_cause_keeps_the_name_a_lifecycle_record_stores() {
    for (cause, name) in [
        (Cause::Corruption, "Corruption"),
        (Cause::SchemaMismatch, "SchemaMismatch"),
        (Cause::TokenizerMismatch, "TokenizerMismatch"),
        (Cause::AnalysisMismatch, "AnalysisMismatch"),
        (Cause::EmbeddingModelMismatch, "EmbeddingModelMismatch"),
        (Cause::ProjectionPolicyMismatch, "ProjectionPolicyMismatch"),
        (Cause::IdentityContractMismatch, "IdentityContractMismatch"),
        (Cause::LimitProtocolMismatch, "LimitProtocolMismatch"),
        (Cause::KernelRestored, "KernelRestored"),
        (Cause::DeletedAfterPruning, "DeletedAfterPruning"),
        (Cause::DisabledRecovery, "DisabledRecovery"),
        (Cause::Registration, "Registration"),
        (Cause::CatchUpHoldLost, "CatchUpHoldLost"),
    ] {
        assert_eq!(serde_json::to_value(cause).unwrap(), name);
        assert_eq!(serde_json::from_value::<Cause>(name.into()).unwrap(), cause);
    }
}

/// AC1, AC2: without records or a ready lane the owner closes admission and refuses requests; with both, a recorded rebuild reaches Current only across successive slices, the selected family serves pinned reads whose coverage the gate then judges, and withholding the second slice leaves the record short of Current.
#[test]
fn a_recorded_rebuild_reaches_current_across_scheduled_slices() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let object = corpus.publish("kept", "kept text");
    let owner = owner(home, &corpus.kernel);

    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Closed(SpecRefusal::Inputs(InputRefusal::Missing(_)))
    ));
    assert!(matches!(
        owner.request(&rebuild(home), now(), &slice_budget()),
        Err(BuildError::Intent(_))
    ));
    assert_eq!(control(home), ControlState::Absent);

    records(home);
    let disabled_lane = SearchLifecycleOwner::for_home(
        home,
        Arc::clone(&corpus.kernel),
        LocalEmbeddingsComponent::unsupported("no lane"),
    );
    assert!(matches!(
        disabled_lane.run_slice(&slice_budget()),
        SliceOutcome::Closed(SpecRefusal::LaneNotReady("disabled"))
    ));

    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Unregistered
    ));
    assert!(matches!(
        owner.pin(&slice_budget()),
        Err(BuildError::Invalid(_))
    ));
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap()
        .expect("a rebuild is recorded");
    assert!(matches!(control(home), ControlState::Intent(_)));

    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Advanced(RecoveryProgress::Selected)),
        "{outcome:?}"
    );
    assert!(
        matches!(control(home), ControlState::Intent(_)),
        "one slice selects; it does not publish Current"
    );
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Advanced(RecoveryProgress::Current)
    ));
    assert!(matches!(control(home), ControlState::Current(_)));
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));

    let reader = owner.pin(&slice_budget()).unwrap();
    let coverage = reader.coverage(&slice_budget()).unwrap();
    assert_eq!(coverage.class(OccurrenceClass::Messages).lexical, 1);
    assert_eq!(coverage.checkpoint.checkpoint_commit_seq, corpus.tip());
    let rows: Vec<String> = reader
        .read(&slice_budget(), |conn| {
            Ok(conn
                .prepare("SELECT source_object_id FROM occurrences")?
                .query_map([], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()?)
        })
        .unwrap();
    assert_eq!(rows, vec![object]);
    let grant = owner
        .admission()
        .gate()
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    assert!(!grant.invalidated.is_cancelled());

    std::fs::remove_file(home.join(ADMISSION_DIR).join(EVIDENCE_RECORD)).unwrap();
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Closed(SpecRefusal::Inputs(InputRefusal::Missing(EVIDENCE_RECORD)))
    ));
    assert!(
        grant.invalidated.is_cancelled(),
        "withdrawn records cancel grants"
    );
    assert!(matches!(
        owner.pin(&slice_budget()),
        Err(BuildError::Invalid(_))
    ));
}

/// AC2, AC4: a restarted owner resumes the Current record without a new request and without renewing its allowance; a kernel of another incarnation is refused rather than adopted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_resumes_current_and_refuses_another_kernel() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let before = {
        let owner = owner(home, &corpus.kernel);
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Unregistered
        ));
        owner
            .request(&rebuild(home), now(), &slice_budget())
            .unwrap();
        for _ in 0..2 {
            assert!(matches!(
                owner.run_slice(&slice_budget()),
                SliceOutcome::Advanced(_)
            ));
        }
        owner.shutdown().await.unwrap();
        match control(home) {
            ControlState::Current(intent) => intent,
            state => panic!("not Current: {state:?}"),
        }
    };

    let owner = owner(home, &corpus.kernel);
    assert_eq!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Startup)
            .unwrap_err(),
        Denial::NoManifest,
        "a restart starts closed"
    );
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    let after = match control(home) {
        ControlState::Current(intent) => intent,
        state => panic!("not Current: {state:?}"),
    };
    assert_eq!(after.episodes, before.episodes, "a restart renews nothing");
    assert_eq!(after.attempt_id, before.attempt_id);
    owner.pin(&slice_budget()).unwrap();

    let other = tempfile::tempdir().unwrap();
    let other_corpus = Corpus::open(other.path());
    other_corpus.seed();
    let foreign = SearchLifecycleOwner::for_home(home, Arc::clone(&other_corpus.kernel), lane());
    assert!(matches!(
        foreign.run_slice(&slice_budget()),
        SliceOutcome::Blocked(reason) if reason.contains("identity")
    ));
    assert!(matches!(
        foreign.pin(&slice_budget()),
        Err(BuildError::Invalid(_) | BuildError::Mutation(_) | BuildError::Denied(_))
    ));
}

/// AC2, AC6: disable closes admission before anything is written, reconciles the consumer, leaves the record Disabled across a restart, and only an authorized recovery request reopens it; that recovery then reaches Current across slices.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn disable_persists_across_restart_and_authorized_recovery_reaches_current() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().to_owned();
    let corpus = Corpus::open(&home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(&home);
    let owner = Arc::new(owner(&home, &corpus.kernel));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(&home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    let staged = match control(&home) {
        ControlState::Current(intent) => intent.staged_seed_digest.unwrap(),
        state => panic!("not Current: {state:?}"),
    };
    let mut events = Vec::new();
    owner
        .disable(&slice_budget(), &mut |event| events.push(event))
        .await
        .unwrap();
    assert!(matches!(
        events.first(),
        Some(DisableEvent::AdmissionClosed)
    ));
    assert!(matches!(control(&home), ControlState::Disabled(_)));
    assert_eq!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::RecoveryRequired
    );
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Disabled
    ));
    assert!(owner.pin(&slice_budget()).is_err());

    let restarted = SearchLifecycleOwner::for_home(&home, Arc::clone(&corpus.kernel), lane());
    assert!(matches!(
        restarted.run_slice(&slice_budget()),
        SliceOutcome::Disabled
    ));
    assert!(restarted.pin(&slice_budget()).is_err());

    let mut recovery = rebuild(&home);
    recovery.transition = Transition::AuthorizedRecovery;
    recovery.cause = Cause::DisabledRecovery;
    recovery.selected_generation = staged;
    recovery.attempt_id = "recovery-attempt".to_owned();
    recovery.consumer.consumer_id = "search-recovered".to_owned();
    recovery.consumer.generation_id = "gen-2".to_owned();
    recovery.authorization_ref = Some("operator:recovery-ticket".to_owned());
    restarted
        .request(&recovery, now(), &slice_budget())
        .unwrap();
    assert!(matches!(control(&home), ControlState::Intent(_)));
    for _ in 0..2 {
        assert!(matches!(
            restarted.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    assert!(matches!(control(&home), ControlState::Current(_)));
    let reader = restarted.pin(&slice_budget()).unwrap();
    assert_eq!(reader.consumer().consumer_id, "search-recovered");
}

/// AC1: a recorded rebuild converges to Current through the running daemon's scheduled slices alone, and the daemon's pinned access serves the family until shutdown closes it.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn the_running_daemon_converges_a_recorded_rebuild_and_pins_it() {
    let data = tempfile::tempdir().unwrap();
    let home = data.path().to_owned();
    let home = home.as_path();
    let kernel_root = home.join("eidnara").join("context");
    // The kernel the daemon opens lives under the managed directory; a store opened here first seeds it so the request can name its incarnation.
    {
        let seed = KernelStore::open(kernel_root.join("kernel")).unwrap();
        drop(seed);
    }
    let incarnation = kernel_incarnation_id(&kernel_root);
    let identity = identity(&incarnation);
    write_records(
        home,
        &manifest_json(&identity, &ProjectionHook::ALL),
        &campaign_json(&identity),
    );
    let mut request = rebuild(&kernel_root);
    request.kernel_incarnation_id = incarnation;
    support::flock::open_lifecycle(home)
        .record(&support::projection_gate::open_gate(), &request, now())
        .unwrap();

    let daemon = KernelDaemon::start_in(data, None).await;
    let started = Instant::now();
    let owner = loop {
        if let Some(owner) = daemon.handler().search_lifecycle() {
            break owner;
        }
        assert!(started.elapsed() < Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    // The daemon's slice holds the lifecycle writer lock while it runs, so a probe that lands inside a slice retries.
    let mut observed = None;
    loop {
        if let Ok(lifecycle) = ProjectionLifecycle::open(home) {
            observed = Some(lifecycle.read());
            if matches!(observed, Some(ControlState::Current(_))) {
                break;
            }
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "scheduled slices did not reach Current: {observed:?}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let reader = tokio::task::spawn_blocking({
        let owner = Arc::clone(&owner);
        move || owner.pin(&slice_budget())
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(reader.consumer().consumer_id, CONSUMER);
    drop(reader);
    daemon.shutdown().await;
    assert_eq!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::NoManifest,
        "shutdown closes admission"
    );
    assert!(owner.pin(&slice_budget()).is_err());
}

/// AC1, AC7: an active record bounds every slice by its own deadline, so a caller's unbounded budget still yields the finite budget selection requires, a record about to expire starts nothing and consumes no episode, and a restart between selection and completion resumes the same record without renewing its allowance.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn slices_are_bounded_by_the_records_deadline_and_a_restart_renews_nothing() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());

    // Recorded with half a second past the start margin; by the time the slice runs, only the margin is left.
    let mut expiring = rebuild(home);
    expiring.deadline = now() + 1_500;
    owner.request(&expiring, now(), &slice_budget()).unwrap();
    std::thread::sleep(Duration::from_millis(600));
    // A slowed run that starts past the deadline finds the renewable record expired; either way no episode starts.
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Blocked(_))
            || (matches!(outcome, SliceOutcome::Expired) && now() > expiring.deadline),
        "{outcome:?}"
    );
    let ControlState::Intent(intent) = control(home) else {
        panic!("the expiring record stays recorded");
    };
    assert_eq!(
        intent.episodes.consumed, 0,
        "no episode was spent inside the margin"
    );
    std::thread::sleep(Duration::from_millis(600));
    std::fs::remove_dir_all(home.join("search-lifecycle")).unwrap();

    let mut short = rebuild(home);
    short.deadline = now() + 8_000;
    owner.request(&short, now(), &slice_budget()).unwrap();
    let outcome = owner.run_slice(&EvalBudget::unbounded());
    assert!(
        matches!(outcome, SliceOutcome::Advanced(RecoveryProgress::Selected)),
        "{outcome:?}"
    );
    let ControlState::Intent(selected) = control(home) else {
        panic!("one slice selects only");
    };
    owner.shutdown().await.unwrap();

    let resumed = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane());
    assert!(matches!(
        resumed.run_slice(&EvalBudget::unbounded()),
        SliceOutcome::Advanced(RecoveryProgress::Current)
    ));
    let ControlState::Current(done) = control(home) else {
        panic!("the resumed record reached Current");
    };
    assert_eq!(done.attempt_id, selected.attempt_id);
    assert_eq!(done.episodes.allowance, selected.episodes.allowance);
    assert_eq!(done.episodes.deadline, selected.episodes.deadline);
    assert!(done.episodes.consumed > selected.episodes.consumed);
    assert!(done.episodes.consumed <= done.episodes.allowance);
}

/// A Current family within the freshness limit catches up in the next slice under the hold its checkpoint names and is at the tip afterwards; after the kernel lease changes, the hold is dead, so a slice asks for a rebuild, at the tip and behind a commit alike, while the family still serves; and a family that trails the kernel past the freshness limit is refused to readers on its own coverage while the owner's slice still runs its episode.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_current_family_catches_up_under_its_hold_until_the_lease_changes() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));

    let later = corpus.publish("later", "later text");
    let outcome = owner.run_slice(&slice_budget());
    let SliceOutcome::CaughtUp(report) = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(report.end, EpisodeEnd::ReachedTarget);
    assert!(report.batches_applied >= 1);
    assert_eq!(report.acknowledged_through, corpus.tip());
    let reader = owner.pin(&slice_budget()).unwrap();
    assert_eq!(
        reader
            .coverage(&slice_budget())
            .unwrap()
            .checkpoint
            .checkpoint_commit_seq,
        corpus.tip()
    );
    let rows: Vec<String> = reader
        .read(&slice_budget(), |conn| {
            Ok(conn
                .prepare("SELECT source_object_id FROM occurrences ORDER BY created_commit_seq")?
                .query_map([], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()?)
        })
        .unwrap();
    assert_eq!(rows.last(), Some(&later));
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        Some(corpus.tip()),
        "the kernel acknowledged only what the projection applied"
    );
    drop(reader);
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    owner.shutdown().await.unwrap();
    drop(owner);

    drop(corpus);
    let corpus = Corpus::open(home);
    let restarted = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane());
    let outcome = restarted.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    corpus.publish("after-restart", "text");
    let outcome = restarted.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    restarted
        .pin(&slice_budget())
        .expect("a family within the freshness limit still serves");
}

/// A catch-up window with more than `export_page_rows` rows spans as many export pages as its rows need and reaches the target.
#[test]
fn a_catch_up_window_spans_the_pages_its_rows_need() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("export_page_rows", 1)]),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));

    for index in 0..2 {
        corpus.publish(&format!("later-{index}"), "later text");
    }
    let outcome = owner.run_slice(&slice_budget());
    let SliceOutcome::CaughtUp(report) = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(report.end, EpisodeEnd::ReachedTarget, "{report:?}");
    assert_eq!(report.acknowledged_through, corpus.tip());
}

/// The owner refuses a rebuild request for another kernel incarnation without creating a control record and accepts the following request for its own incarnation.
#[test]
fn a_rebuild_request_naming_another_kernel_incarnation_records_nothing() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());

    let mut foreign = rebuild(home);
    foreign.kernel_incarnation_id = "another-kernel".to_owned();
    assert!(
        owner.request(&foreign, now(), &slice_budget()).is_err(),
        "a request for another kernel is refused"
    );
    assert!(matches!(control(home), ControlState::Absent));
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .expect("the refused request left nothing to conflict with");
    assert!(matches!(control(home), ControlState::Intent(_)));
}

/// With an unbounded caller budget, `supervisor_slice_ms` bounds the slice's wait for a kernel reader.
#[test]
fn a_slice_bounds_its_kernel_reader_wait_by_the_manifest_deadline() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("supervisor_slice_ms", 500)],
        ),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    let held = std::sync::Barrier::new(2);
    let waited = std::thread::scope(|scope| {
        scope.spawn(|| {
            corpus
                .kernel
                .hold_readers_for_test(&held, Duration::from_secs(4))
        });
        held.wait();
        let started = Instant::now();
        let outcome = owner.run_slice(&EvalBudget::unbounded());
        (started.elapsed(), outcome)
    });
    let (waited, outcome) = waited;
    assert!(
        waited < Duration::from_secs(2),
        "the slice waited {waited:?} for a kernel reader: {outcome:?}"
    );
    assert!(
        matches!(outcome, SliceOutcome::Closed(SpecRefusal::Kernel(_))),
        "{outcome:?}"
    );
}

/// A second handler on the same data home opens the kernel once the first one shuts down, while the first handler stays alive with a lifecycle owner bound.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn shutdown_releases_the_owners_kernel_lease_to_a_successor() {
    use daemon::kernel_routes::KernelState;
    use host_runtime::{CompositeComponent, HostInit, PrimaryComponent};

    let first = KernelDaemon::start().await;
    let started = Instant::now();
    while first.handler().search_lifecycle().is_none() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "no owner bound"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let descriptor = daemon::dev_descriptor_at(first.data_home().to_str().unwrap());
    let second = daemon::Handler::new();
    second.disable_background_samplers_for_test();
    PrimaryComponent::initialize(
        &second,
        HostInit {
            host_capabilities: Vec::new(),
            storage: Some(serde_json::to_value(&descriptor).unwrap()),
        },
    )
    .await
    .unwrap();
    PrimaryComponent::activate(&second).await.unwrap();

    CompositeComponent::shutdown(first.handler()).await.unwrap();
    let started = Instant::now();
    while second.kernel_state() != KernelState::Ready {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the successor stayed {:?} while the first handler is alive",
            second.kernel_state()
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    CompositeComponent::shutdown(&second).await.unwrap();
    drop(first);
}

fn episode_bounds() -> EpisodeBounds {
    let admission = SourceHoldAdmission {
        max_references: NonZeroUsize::new(64).unwrap(),
        max_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
    };
    EpisodeBounds {
        commits: CommitPageBounds {
            max_commits: NonZeroUsize::new(64).unwrap(),
            max_rows: NonZeroUsize::new(64).unwrap(),
            max_payload_bytes: NonZeroU64::new(1 << 20).unwrap(),
        },
        hold_admission: admission,
        source_page: SourcePageBounds {
            max_rows: NonZeroUsize::new(64).unwrap(),
            max_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
            max_decoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
            max_row_bytes: NonZeroU64::new(1 << 16).unwrap(),
        },
        max_source_pages: NonZeroUsize::new(8).unwrap(),
        max_source_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
        batch: BatchBounds {
            persist: PersistBounds {
                max_records: NonZeroUsize::new(64).unwrap(),
                max_payload_bytes: NonZeroUsize::new(1 << 16).unwrap(),
                max_tuple_bytes: NonZeroUsize::new(2048).unwrap(),
            },
            max_source_bytes: NonZeroUsize::new(1 << 16).unwrap(),
            max_local_mutations: NonZeroUsize::new(64).unwrap(),
            max_pending: NonZeroUsize::new(64).unwrap(),
        },
    }
}

fn current_owner(home: &Path, corpus: &Corpus) -> SearchLifecycleOwner {
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    owner
}

/// An at-tip family whose kernel acknowledgement trails its local prefix certifies nothing for exact lookup, and the next slice acknowledges it even with no new commits, after which it certifies the tip.
#[test]
fn an_at_tip_family_still_reconciles_a_lost_acknowledgement() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);

    corpus.publish("later", "later text");
    // The window commits locally and the budget ends before the acknowledgement.
    {
        let budget = slice_budget();
        let reader = owner.pin(&budget).unwrap();
        let checkpoint = reader.coverage(&budget).unwrap().checkpoint;
        let consumer = CatchUpConsumer {
            binding: SourceHoldBinding {
                consumer_id: reader.consumer().consumer_id.clone(),
                lease_epoch: corpus.kernel.lease_epoch(),
                source_policy_version: PROJECTION_POLICY_VERSION.to_owned(),
            },
            hold_id: checkpoint.hold_id,
            kernel_incarnation_id: kernel_incarnation_id(home),
            generation_id: Some(reader.consumer().generation_id.clone()),
        };
        let report = SearchCatchUp::new(&corpus.kernel, reader.projection())
            .with_budget(budget.clone())
            .run_episode(&consumer, &episode_bounds(), now(), &mut |event| {
                if matches!(event, EpisodeEvent::LocalReleased { .. }) {
                    budget.cancel();
                }
            })
            .unwrap();
        assert_eq!(report.end, EpisodeEnd::Blocked(Blocked::Cancelled));
    }
    let local = owner
        .pin(&slice_budget())
        .unwrap()
        .coverage(&slice_budget())
        .unwrap()
        .checkpoint
        .checkpoint_commit_seq;
    assert_eq!(local, corpus.tip());
    let acknowledged = corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap();
    assert!(acknowledged < Some(local), "{acknowledged:?} >= {local}");
    let reader = owner.pin(&slice_budget()).unwrap();
    assert!(
        matches!(
            reader.completeness_certificate(&corpus.kernel, &slice_budget()),
            Err(BuildError::Invalid(
                "the family's consumer has not acknowledged its checkpoint"
            ))
        ),
        "a checkpoint at the tip that its consumer has not acknowledged certifies nothing"
    );
    drop(reader);

    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(&outcome, SliceOutcome::CaughtUp(report) if report.acknowledged_through == local),
        "{outcome:?}"
    );
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        Some(local)
    );
    let certificate = owner
        .pin(&slice_budget())
        .unwrap()
        .completeness_certificate(&corpus.kernel, &slice_budget())
        .unwrap();
    assert_eq!(certificate.complete_through_commit_seq, local);
    assert_eq!(certificate.projection.checkpoint_commit_seq, local);
}

/// A rebuild recorded over a Current family whose supervisor runs hands that supervisor back before the replacement is built, and then completes.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_rebuild_over_a_maintained_family_stops_maintenance_first() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    let owner = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane())
        .with_roster(Arc::new(|| {
            vec![("project:a".to_owned(), ProjectScope::new(PROJECT).unwrap())]
        }));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    drive(&owner, 40, || published(&owner).len() == 1).await;
    assert!(
        owner.maintenance().is_some(),
        "the lone project is maintained"
    );
    let ControlState::Current(current) = control(home) else {
        panic!("the first rebuild reached Current");
    };

    let mut again = rebuild(home);
    again.selected_generation = current.staged_seed_digest.clone().unwrap();
    again.consumer.consumer_id = "search-lifecycle-again".to_owned();
    again.attempt_id = "rebuild-again".to_owned();
    owner.request(&again, now(), &slice_budget()).unwrap();
    let slices = drive(&owner, 12, || {
        matches!(control(home), ControlState::Current(done) if done.attempt_id == "rebuild-again")
    })
    .await;
    assert!(slices < 12, "the second rebuild reached Current");
    owner.shutdown().await.unwrap();
}

/// A lone project's supervisor is handed back once its episode grant expires, so a row created after `B_recovery_ms` is still embedded.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_lone_supervisor_is_renewed_when_its_grant_expires() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("B_recovery_ms", 8_000)]),
        &campaign_json(&identity),
    );
    let owner = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane())
        .with_roster(Arc::new(|| {
            vec![("project:a".to_owned(), ProjectScope::new(PROJECT).unwrap())]
        }));
    let _ = owner.run_slice(&slice_budget());
    // The record's deadline is capped by `B_recovery_ms`, and both must outlast
    // construction and the first embed under a loaded test run (3 s did not).
    let mut short = rebuild(home);
    short.deadline = now() + 8_000;
    owner.request(&short, now(), &slice_budget()).unwrap();
    for _ in 0..2 {
        let outcome = owner.run_slice(&slice_budget());
        assert!(matches!(outcome, SliceOutcome::Advanced(_)), "{outcome:?}");
    }
    drive(&owner, 40, || published(&owner).len() == 1).await;
    let first = owner.maintenance().expect("the lone project is maintained");

    tokio::time::sleep(Duration::from_millis(8_200)).await;
    let later = corpus.publish("later", "later text");
    let slices = drive(&owner, 30, || published(&owner).len() == 2).await;
    assert!(
        slices < 30,
        "the later row was embedded: {:?}",
        published(&owner)
    );
    assert!(published(&owner).contains(&later));
    let renewed = owner.maintenance().expect("a supervisor is running");
    assert_eq!(renewed.scope, first.scope);
    owner.shutdown().await.unwrap();
}

/// A Current family under one-commit windows with `count` later rows, so a catch-up episode crosses many boundaries.
fn owner_with_many_windows(home: &Path, corpus: &Corpus, count: usize) -> SearchLifecycleOwner {
    corpus.publish("kept", "kept text");
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("catchup_batch_commits", 1), ("catchup_lag_commits", 1_000)],
        ),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    for index in 0..count {
        corpus.publish(&format!("later-{index}"), "later text");
    }
    owner
}

/// Pauses the episode at the second window's first boundary: the returned receiver fires once, then the episode waits for one message on the returned sender. Both waits are bounded, so a missing window fails the test instead of hanging it.
fn pause_at_second_window(
    owner: &SearchLifecycleOwner,
) -> (std::sync::mpsc::Receiver<()>, std::sync::mpsc::Sender<()>) {
    let (reached_tx, reached_rx) = std::sync::mpsc::channel();
    let (release_tx, release_rx) = std::sync::mpsc::channel();
    let release_rx = std::sync::Mutex::new(release_rx);
    let windows = std::sync::atomic::AtomicUsize::new(0);
    owner.tap_slice_events_for_test(move |event| {
        if matches!(
            event,
            SliceEvent::Episode(EpisodeEvent::HoldExtensionRequested { .. })
        ) && windows.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 1
        {
            let _ = reached_tx.send(());
            let _ = release_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10));
        }
    });
    (reached_rx, release_tx)
}

const PAUSE_WAIT: Duration = Duration::from_secs(20);

/// Closing the gate cancels a running catch-up episode before it acknowledges every pending window.
#[test]
fn a_revoked_grant_stops_a_running_catch_up_episode() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = owner_with_many_windows(home, &corpus, 8);
    let tip = corpus.tip();
    let (reached, release) = pause_at_second_window(&owner);

    let outcome = std::thread::scope(|scope| {
        let slice = scope.spawn(|| owner.run_slice(&slice_budget()));
        reached
            .recv_timeout(PAUSE_WAIT)
            .expect("the episode reached the second window");
        owner.admission().gate().close();
        release.send(()).expect("the paused episode is waiting");
        slice.join().unwrap()
    });
    let SliceOutcome::CaughtUp(report) = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(
        report.end,
        EpisodeEnd::Blocked(Blocked::Cancelled),
        "{report:?}"
    );
    assert_eq!(report.batches_applied, 1, "{report:?}");
    assert!(report.acknowledged_through < tip, "{report:?}");
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        Some(report.acknowledged_through),
        "nothing was acknowledged after the revocation"
    );
}

/// A rebuild request under a manifest whose limits cannot bound a replacement is refused without a control record, and the request records once the manifest can.
#[test]
fn a_rebuild_request_under_unboundable_limits_records_nothing() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("retry_attempts", 2)]),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Unregistered
    ));
    assert!(
        owner
            .request(&rebuild(home), now(), &slice_budget())
            .is_err(),
        "limits that refuse every slice refuse the request"
    );
    assert!(matches!(control(home), ControlState::Absent));

    records(home);
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    assert!(matches!(control(home), ControlState::Intent(_)));
}

/// Disabling a home that has run a slice but registered no family persists the stop and completes; there is no family to reconcile.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn disabling_an_unregistered_home_completes() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Unregistered
    ));
    owner
        .disable(&slice_budget(), &mut |_| {})
        .await
        .expect("nothing to reconcile");
    assert!(matches!(control(home), ControlState::Disabled(_)));
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Disabled
    ));
}

/// A rebuild request whose deadline lies further out than its transition's bound is refused without a control record.
#[test]
fn a_rebuild_request_past_its_transition_bound_records_nothing() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    let mut far = rebuild(home);
    far.deadline = now() + i64::try_from(LIMIT).unwrap() + 10_000;
    assert!(
        owner.request(&far, now(), &slice_budget()).is_err(),
        "a deadline past `B_recovery_ms` is refused"
    );
    assert!(matches!(control(home), ControlState::Absent));
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    assert!(matches!(control(home), ControlState::Intent(_)));
}

/// A manifest that lowers the coverage bounds without changing the identity takes effect on the next slice: the selected family is judged and pinned under the new bounds.
#[test]
fn a_manifest_that_changes_the_coverage_bounds_refreshes_the_selection() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("export_page_rows", 2)]),
        &campaign_json(&identity),
    );
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(
            outcome,
            SliceOutcome::Current | SliceOutcome::Advanced(RecoveryProgress::Current)
        ),
        "{outcome:?}"
    );
    owner
        .pin(&slice_budget())
        .expect("the family is admitted under the new bounds");
}

/// A slice that hands the supervisor back because its inputs were refused closes admission first, so nothing runs under the old records while the supervisor drains.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_refused_manifest_closes_admission_before_maintenance_drains() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    let owner = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane())
        .with_roster(Arc::new(|| {
            vec![("project:a".to_owned(), ProjectScope::new(PROJECT).unwrap())]
        }));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    drive(&owner, 40, || published(&owner).len() == 1).await;
    assert!(owner.maintenance().is_some());

    std::fs::remove_dir_all(home.join(ADMISSION_DIR)).unwrap();
    let outcome = owner.run_slice(&slice_budget());
    let SliceOutcome::RotateMaintenance(handle) = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::NoManifest,
        "the old records admit nothing once they are gone"
    );
    assert!(owner.pin(&slice_budget()).is_err());
    owner.stop_maintenance(&handle).await.unwrap();
    owner.shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_pin_refused_while_maintenance_drains_names_the_records_refusal() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    let owner = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane())
        .with_roster(Arc::new(|| {
            vec![("project:a".to_owned(), ProjectScope::new(PROJECT).unwrap())]
        }));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    drive(&owner, 40, || published(&owner).len() == 1).await;
    assert!(owner.maintenance().is_some());

    support::projection_gate::write_record(
        home,
        daemon::projection_admission::MANIFEST_RECORD,
        b"{\"protocol_version\": malformed",
    );
    let outcome = owner.run_slice(&slice_budget());
    let SliceOutcome::RotateMaintenance(handle) = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(owner.admission_state(), Err("records_malformed"));
    let refused = owner
        .pin(&slice_budget())
        .err()
        .expect("the gate is closed");
    assert_eq!(owner.pin_refusal(&refused), "records_malformed");
    owner.stop_maintenance(&handle).await.unwrap();
    owner.shutdown().await.unwrap();
}

#[test]
fn a_slice_refused_on_the_lane_names_the_lane_in_status_and_pin_refusals() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = SearchLifecycleOwner::for_home(
        home,
        Arc::clone(&corpus.kernel),
        LocalEmbeddingsComponent::unsupported("no lane"),
    );
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Closed(SpecRefusal::LaneNotReady("disabled"))
    ));
    assert_eq!(owner.admission_state(), Err("lane_not_ready"));
    let refused = owner
        .pin(&slice_budget())
        .err()
        .expect("no family is selected");
    assert_eq!(owner.pin_refusal(&refused), "lane_not_ready");

    std::fs::remove_dir_all(home.join(ADMISSION_DIR)).unwrap();
    assert!(matches!(
        owner.request(&rebuild(home), now(), &slice_budget()),
        Err(BuildError::Intent(
            daemon::projection_lifecycle::IntentRefusal::Denied(Denial::NoManifest)
        ))
    ));
    assert_eq!(owner.admission_state(), Err("no_manifest"));
}

/// The bundle directory does not exist, so a load that began would leave the lane disabled and no longer idle. The runtime's one blocking thread is held, so a load that has begun stays at its start until the test lets it run.
#[test]
fn a_slice_asks_for_the_model_only_behind_both_admission_records() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .unwrap();
    let _entered = runtime.enter();
    let (release, held) = std::sync::mpsc::channel::<()>();
    runtime.spawn_blocking(move || held.recv());
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let lane = LocalEmbeddingsComponent::new(Some(LocalEmbeddingsConfig {
        bundle_dir: home.join("no-bundle"),
        bundle_manifest_sha256: None,
        ort_library: home.join("no-runtime"),
        ort_library_sha256: "ab".repeat(32),
        limits: LocalEmbeddingsLimits::default(),
    }));
    runtime
        .block_on(SecondaryComponent::initialize(&lane))
        .unwrap();
    let owner = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane.clone());
    let stays_idle = |records: &str| {
        let outcome = owner.run_slice(&slice_budget());
        assert!(
            matches!(
                outcome,
                SliceOutcome::Closed(SpecRefusal::Inputs(InputRefusal::Missing(_)))
            ),
            "{records}: {outcome:?}"
        );
        assert!(
            matches!(lane.status(), LocalEmbeddingsStatus::Idle),
            "{records}: {:?}",
            lane.status()
        );
    };
    stays_idle("no record");
    records(home);
    std::fs::remove_file(home.join(ADMISSION_DIR).join(EVIDENCE_RECORD)).unwrap();
    stays_idle("the manifest alone");

    records(home);
    // An operator's request reads the same records, is refused as before, and is no need.
    assert!(
        owner
            .request(&rebuild(home), now(), &slice_budget())
            .is_err()
    );
    assert!(matches!(lane.status(), LocalEmbeddingsStatus::Idle));

    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(
            outcome,
            SliceOutcome::Closed(SpecRefusal::LaneNotReady("starting"))
        ),
        "{outcome:?}"
    );
    assert!(matches!(lane.status(), LocalEmbeddingsStatus::Starting));
    drop(release);
    runtime.block_on(lane.load_for_test());
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(
            outcome,
            SliceOutcome::Closed(SpecRefusal::LaneNotReady("disabled"))
        ),
        "{outcome:?}"
    );
}

#[test]
fn a_kernel_tip_unread_after_preparation_is_named_in_status() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Unregistered
    ));
    assert_eq!(owner.admission_state(), Err("no_family"));

    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let budget = EvalBudget::new(
        Some(Instant::now() + Duration::from_secs(20)),
        Arc::clone(&cancel),
    );
    owner.tap_slice_events_for_test(move |event| {
        if matches!(event, SliceEvent::Prepared { .. }) {
            cancel.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    });
    let outcome = owner.run_slice(&budget);
    assert!(matches!(outcome, SliceOutcome::Blocked(_)), "{outcome:?}");
    assert_eq!(owner.admission_state(), Err("kernel_unreadable"));
}

/// A slice holds the manager, and a prose request that meets it cannot tell whether a family is selected. It keeps its lane, since the pin behind it waits for the slice.
#[test]
fn a_held_manager_may_hold_a_family_and_a_free_one_without_a_family_does_not() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let (reached_tx, reached) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let release_rx = std::sync::Mutex::new(release_rx);
    owner.tap_slice_events_for_test(move |event| {
        if matches!(event, SliceEvent::Prepared { .. }) {
            let _ = reached_tx.send(());
            let _ = release_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10));
        }
    });
    let (held, outcome) = std::thread::scope(|scope| {
        let slice = scope.spawn(|| owner.run_slice(&slice_budget()));
        let paused = reached.recv_timeout(Duration::from_secs(10));
        let held = owner.may_hold_family();
        drop(release);
        paused.expect("the slice prepares");
        (held, slice.join().unwrap())
    });
    assert!(matches!(outcome, SliceOutcome::Unregistered), "{outcome:?}");
    assert!(held, "a slice had the manager");
    assert!(!owner.may_hold_family(), "no family is selected");
}

#[test]
fn status_reports_no_family_until_a_family_is_selected() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    assert!(!owner.may_hold_family(), "no slice has run");
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Unregistered
    ));
    let refused = owner
        .pin(&slice_budget())
        .err()
        .expect("no family is selected");
    assert_eq!(owner.pin_refusal(&refused), "no_family");
    assert_eq!(owner.admission_state(), Err("no_family"));
    assert!(!owner.may_hold_family());
}

#[test]
fn a_selected_family_that_refuses_its_pin_is_named_apart_from_no_family() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    let staged = match control(home) {
        ControlState::Current(intent) => intent.staged_seed_digest.unwrap(),
        state => panic!("not Current: {state:?}"),
    };
    owner.pin(&slice_budget()).unwrap();
    assert!(owner.may_hold_family());

    std::fs::remove_file(
        home.join("search-families")
            .join(&staged)
            .join("bootstrap.json"),
    )
    .unwrap();
    assert_eq!(owner.admission_state(), Ok(()));
    let refused = owner
        .pin(&slice_budget())
        .err()
        .expect("the certificate is gone");
    assert_eq!(owner.pin_refusal(&refused), "family_refused");
}

#[test]
fn a_refused_request_over_an_unbounded_record_names_the_limits() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(control(home), ControlState::Current(_)));

    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("retry_attempts", 2)]),
        &campaign_json(&identity),
    );
    let mut foreign = rebuild(home);
    foreign.kernel_incarnation_id = "another-kernel".to_owned();
    assert!(matches!(
        owner.request(&foreign, now(), &slice_budget()),
        Err(BuildError::Invalid(_))
    ));
    assert_eq!(owner.admission_state(), Err("limits_unbounded"));
}

/// A Current family whose catch-up hold died with the earlier lease asks for a rebuild and still rotates its supervisor when the roster changes.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_blocked_catch_up_still_reconciles_maintenance() {
    use support::embedding_fixtures::{PROJECT, PROJECT_B};
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    let roster = Arc::new(std::sync::Mutex::new(vec![(
        "project:a".to_owned(),
        ProjectScope::new(PROJECT).unwrap(),
    )]));
    let owner = {
        let roster = Arc::clone(&roster);
        SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane())
            .with_roster(Arc::new(move || roster.lock().unwrap().clone()))
    };
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    let slices = drive(&owner, 40, || published(&owner).len() == 1).await;
    assert!(slices < 40, "the supervisor published the row");
    owner.shutdown().await.unwrap();
    drop(owner);

    // The restarted owner's dead hold cannot extend, so the slice asks for a rebuild while the family continues serving.
    drop(corpus);
    let corpus = Corpus::open(home);
    let owner = {
        let roster = Arc::clone(&roster);
        SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane())
            .with_roster(Arc::new(move || roster.lock().unwrap().clone()))
    };
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    let first = owner.maintenance().expect("the lone project is maintained");
    assert_eq!(*first.scope, ProjectScope::new(PROJECT).unwrap());
    corpus.publish("later", "later text");
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );

    *roster.lock().unwrap() = vec![(
        "project:b".to_owned(),
        ProjectScope::new(PROJECT_B).unwrap(),
    )];
    let outcome = owner.run_slice(&slice_budget());
    let SliceOutcome::RotateMaintenance(handle) = outcome else {
        panic!("a project off the roster loses its supervisor: {outcome:?}");
    };
    owner.stop_maintenance(&handle).await.unwrap();
    owner.shutdown().await.unwrap();
}

/// The source object ids of the selected family's live occurrences.
fn indexed_objects(owner: &SearchLifecycleOwner) -> Vec<String> {
    owner
        .pin(&slice_budget())
        .unwrap()
        .read(&slice_budget(), |conn| {
            Ok(conn
                .prepare("SELECT source_object_id FROM occurrences ORDER BY source_object_id")?
                .query_map([], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()?)
        })
        .unwrap()
}

fn current_attempt(home: &Path) -> Option<(String, Cause)> {
    match control(home) {
        ControlState::Current(intent) => Some((intent.attempt_id, intent.cause)),
        _ => None,
    }
}

/// Builds a Current family over the published rows through a recorded rebuild, shuts its owner down, and returns the family's database path.
async fn converge_once(home: &Path, corpus: &Corpus) -> std::path::PathBuf {
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    let slices = drive(&owner, 20, || current_attempt(home).is_some()).await;
    assert!(slices < 20, "the first rebuild reached Current");
    let path = owner
        .pin(&slice_budget())
        .unwrap()
        .projection()
        .path()
        .to_owned();
    owner.shutdown().await.unwrap();
    path
}

/// Drives `owner` as the slice loop does: a slice asking for a rebuild records it through `request_rebuild`.
async fn drive_recording(
    owner: &SearchLifecycleOwner,
    limit: usize,
    mut done: impl FnMut() -> bool,
) -> usize {
    for slice in 1..=limit {
        if done() {
            return slice - 1;
        }
        match owner.run_slice(&slice_budget()) {
            SliceOutcome::RotateMaintenance(handle) => {
                owner.stop_maintenance(&handle).await.unwrap();
            }
            SliceOutcome::Rebuild(cause) => {
                owner
                    .request_rebuild(cause, now(), &slice_budget())
                    .unwrap()
                    .expect("a Current record takes the rebuild");
            }
            SliceOutcome::Blocked(reason) => panic!("blocked: {reason}"),
            _ => {}
        }
        tokio::time::sleep(Duration::from_millis(60)).await;
    }
    limit
}

/// A store of schema version 8 holds every lexical row in one table. While either admission record names that version, each slice is blocked and no reader is served. Once both are written anew for this version the next slice asks for a rebuild, which reads every row from the Kernel again. Its cause here is the damage alone: the store's certificate is this build's, where that of a version 8 build names version 8 and the cause is `SchemaMismatch`.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_family_of_schema_version_8_is_rebuilt_once_its_records_name_this_version() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    let family = converge_once(home, &corpus).await;
    let (before, _) = current_attempt(home).unwrap();
    let raw = rusqlite::Connection::open(&family).unwrap();
    raw.execute_batch(
        "INSERT INTO lexical(rowid,original,parts,occurrence_id)
             SELECT rowid,original,parts,occurrence_id FROM lexical_others;
         DROP TABLE lexical_others;
         UPDATE format_marker SET baseline_sha256=hex(zeroblob(32));
         UPDATE projection_identity SET schema_version=8;",
    )
    .unwrap();
    let expected: Vec<String> = raw
        .prepare("SELECT source_object_id FROM occurrences ORDER BY source_object_id")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    drop(raw);
    let new = identity(&kernel_incarnation_id(home));
    let mut old = new.clone();
    old.schema_version = 8;
    drop(corpus);
    let corpus = Corpus::open(home);
    let owner = owner(home, &corpus.kernel);
    for (manifest, refusal) in [(&old, "the manifest's identity"), (&new, "the evidence")] {
        let manifest = manifest_json(manifest, &ProjectionHook::ALL);
        write_records(home, &manifest, &campaign_json(&old));
        for _ in 0..2 {
            let outcome = owner.run_slice(&slice_budget());
            assert!(
                matches!(&outcome, SliceOutcome::Blocked(reason) if reason.contains(refusal)),
                "{outcome:?}"
            );
            assert!(owner.pin(&slice_budget()).is_err());
        }
    }

    records(home);
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::Corruption)),
        "{outcome:?}"
    );
    let rebuilt = || current_attempt(home).is_some_and(|(attempt, _)| attempt != before);
    assert!(drive_recording(&owner, 20, rebuilt).await < 20);
    assert_eq!(indexed_objects(&owner), expected);
    owner.shutdown().await.unwrap();
}

/// AC1: after a restart the selected family's catch-up hold belongs to the dead lease, so the first slice asks for a rebuild with no commit behind the restart, and a commit made after it is reached by that rebuild. Withholding the recording leaves the record on its old attempt and the commit unindexed; recording it converges to a Current family that holds every row and whose consumer acknowledged the tip.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_restarted_family_that_trails_the_kernel_rebuilds_to_current() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let first = corpus.publish("a-row", "alpha text");
    records(home);
    converge_once(home, &corpus).await;
    let (before, _) = current_attempt(home).unwrap();

    drop(corpus);
    let corpus = Corpus::open(home);
    let owner = owner(home, &corpus.kernel);
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    let later = corpus.publish("later", "later text");
    for _ in 0..3 {
        let outcome = owner.run_slice(&slice_budget());
        assert!(
            matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
            "{outcome:?}"
        );
    }
    assert_eq!(
        current_attempt(home).unwrap().0,
        before,
        "an unrecorded rebuild changes nothing"
    );
    assert!(!indexed_objects(&owner).contains(&later));
    let stale_epoch = owner
        .pin(&slice_budget())
        .unwrap()
        .inventory_epoch(&corpus.kernel);

    owner
        .request_rebuild(Cause::CatchUpHoldLost, now(), &slice_budget())
        .unwrap()
        .expect("a Current record takes the rebuild");
    let recorded = control(home);
    assert!(
        owner
            .request_rebuild(Cause::CatchUpHoldLost, now(), &slice_budget())
            .unwrap()
            .is_none(),
        "a repeated request over the recorded intent records nothing"
    );
    assert_eq!(control(home), recorded);
    let slices = drive_recording(&owner, 20, || {
        current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
    })
    .await;
    assert!(slices < 20, "the recorded rebuild reached Current");
    assert_eq!(
        current_attempt(home).unwrap(),
        (
            "rebuild-search-projection-1".to_owned(),
            Cause::CatchUpHoldLost
        )
    );
    let indexed = indexed_objects(&owner);
    assert!(
        indexed.contains(&first) && indexed.contains(&later),
        "{indexed:?}"
    );
    let reader = owner.pin(&slice_budget()).unwrap();
    assert_eq!(reader.consumer().consumer_id, "search-projection-1");
    assert_ne!(
        reader.inventory_epoch(&corpus.kernel),
        stale_epoch,
        "a replacement under one lease moves the inventory epoch"
    );
    drop(reader);
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        None,
        "retirement deregisters the replaced family's consumer"
    );
    // The replacement's own retirement commits move the tip once more; the new family's hold catches up to it.
    let mut settled = false;
    for _ in 0..10 {
        if matches!(owner.run_slice(&slice_budget()), SliceOutcome::Current) {
            settled = true;
            break;
        }
    }
    assert!(settled, "the rebuilt family settles at the tip");
    assert_eq!(
        corpus
            .kernel
            .outbox_consumer_checkpoint("search-projection-1")
            .unwrap(),
        Some(corpus.tip())
    );
    owner.shutdown().await.unwrap();
}

/// A tokenizer fingerprint other than the fixture lane's.
const RETOKENIZED: &str = "b3c5d7e9f1a02345b3c5d7e9f1a02345b3c5d7e9f1a02345b3c5d7e9f1a02345";

/// AC1: within one lease, a Current family whose catch-up hold was released asks for a `CatchUpHoldLost` rebuild once a commit leaves it behind the tip, and the recorded rebuild reaches Current holding that commit.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_released_catch_up_hold_asks_for_a_rebuild_within_one_lease() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    let slices = drive(&owner, 20, || current_attempt(home).is_some()).await;
    assert!(slices < 20, "the rebuild reached Current");
    let hold_id = owner
        .pin(&slice_budget())
        .unwrap()
        .completeness_certificate(&corpus.kernel, &slice_budget())
        .unwrap()
        .projection
        .hold_id;
    corpus
        .kernel
        .release_source_hold(
            &SourceHoldBinding {
                consumer_id: CONSUMER.to_owned(),
                lease_epoch: corpus.kernel.lease_epoch(),
                source_policy_version: support::embedding_fixtures::POLICY.to_owned(),
            },
            &hold_id,
            now(),
        )
        .unwrap();
    let later = corpus.publish("later", "later text");
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    let (before, _) = current_attempt(home).unwrap();
    let slices = drive_recording(&owner, 20, || {
        current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
    })
    .await;
    assert!(slices < 20, "the recorded rebuild reached Current");
    assert_eq!(current_attempt(home).unwrap().1, Cause::CatchUpHoldLost);
    assert!(indexed_objects(&owner).contains(&later));
    owner.shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_commit_between_selection_and_retirement_still_completes_the_rebuild() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let first = corpus.publish("a-row", "alpha text");
    records(home);
    converge_once(home, &corpus).await;
    let (before, _) = current_attempt(home).unwrap();

    drop(corpus);
    let corpus = Corpus::open(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    corpus.publish("later", "later text");
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    owner
        .request_rebuild(Cause::CatchUpHoldLost, now(), &slice_budget())
        .unwrap()
        .expect("a Current record takes the rebuild");
    let mut selected = false;
    for _ in 0..10 {
        match owner.run_slice(&slice_budget()) {
            SliceOutcome::Advanced(RecoveryProgress::Selected) => {
                selected = true;
                break;
            }
            SliceOutcome::Blocked(reason) => panic!("blocked: {reason}"),
            _ => {}
        }
    }
    assert!(selected, "the replacement was selected");
    // More commits than the freshness limit land after selection, so the completion runs over a replacement that trails the kernel past the limit.
    let raced = corpus.publish("raced", "raced text");
    for index in 0..LAG_LIMIT {
        corpus.publish(&format!("raced-{index}"), "raced text");
    }

    let slices = drive_recording(&owner, 20, || {
        current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
    })
    .await;
    assert!(
        slices < 20,
        "the rebuild reached Current past the raced commit"
    );
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        None,
        "retirement deregisters the replaced family's consumer"
    );
    let mut settled = false;
    for _ in 0..10 {
        if matches!(owner.run_slice(&slice_budget()), SliceOutcome::Current) {
            settled = true;
            break;
        }
    }
    assert!(settled, "the rebuilt family settles at the tip");
    let indexed = indexed_objects(&owner);
    assert!(
        indexed.contains(&first) && indexed.contains(&raced),
        "{indexed:?}"
    );
    owner.shutdown().await.unwrap();
}

/// Changes one dimension of the lane and of the identity its records name.
type LaneChange = fn(&mut LaneInfo, &mut ProjectionIdentity);

/// AC1: a restart under a lane that differs from the one the selected seed was built under, in its tokenizer, its embedding model, or its table epoch, asks for the rebuild that dimension names. Each converges to a Current family under the running identity: the next slice over it asks for nothing more.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_restart_under_another_lane_rebuilds_with_the_dimension_it_changed() {
    let cases: [(LaneChange, Cause); 3] = [
        (
            |lane, identity| {
                lane.fingerprint = RETOKENIZED.to_owned();
                identity.tokenizer_fingerprint = RETOKENIZED.to_owned();
            },
            Cause::TokenizerMismatch,
        ),
        (
            |lane, identity| {
                lane.model = "another-test-model".to_owned();
                identity.embedding_model = "another-test-model".to_owned();
            },
            Cause::EmbeddingModelMismatch,
        ),
        (
            |lane, identity| {
                lane.table_epoch = 2;
                identity.generation_epoch = 2;
            },
            Cause::EmbeddingModelMismatch,
        ),
    ];
    for (change, cause) in cases {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let corpus = Corpus::open(home);
        corpus.seed();
        let first = corpus.publish("a-row", "alpha text");
        records(home);
        converge_once(home, &corpus).await;
        let (before, _) = current_attempt(home).unwrap();

        let mut lane = support::embedding_fixtures::lane(support::embedding_fixtures::FINGERPRINT);
        let mut running = identity(&kernel_incarnation_id(home));
        change(&mut lane, &mut running);
        write_records(
            home,
            &manifest_json(&running, &ProjectionHook::ALL),
            &campaign_json(&running),
        );
        let owner = SearchLifecycleOwner::for_home(
            home,
            Arc::clone(&corpus.kernel),
            support::embedding_fixtures::component_with_lane(
                &TestEngine::new(),
                LocalEmbeddingsLimits::default(),
                lane,
            ),
        );
        let outcome = owner.run_slice(&slice_budget());
        assert!(
            matches!(&outcome, SliceOutcome::Rebuild(asked) if *asked == cause),
            "{cause:?}: {outcome:?}"
        );
        let slices = drive_recording(&owner, 20, || {
            current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
        })
        .await;
        assert!(slices < 20, "the {cause:?} rebuild reached Current");
        assert_eq!(current_attempt(home).unwrap().1, cause);
        assert!(indexed_objects(&owner).contains(&first));
        for _ in 0..3 {
            let outcome = owner.run_slice(&slice_budget());
            assert!(
                matches!(outcome, SliceOutcome::Current | SliceOutcome::CaughtUp(_)),
                "the rebuilt family runs under the running identity: {outcome:?}"
            );
        }
        owner.shutdown().await.unwrap();
    }
}

/// Runs `owner` through the slice that selects the recorded replacement, shuts it down ahead of the one that completes it, and returns the unfinished record.
async fn stop_behind_the_selection(
    home: &Path,
    owner: SearchLifecycleOwner,
) -> daemon::projection_lifecycle::LifecycleIntent {
    loop {
        match owner.run_slice(&slice_budget()) {
            SliceOutcome::Advanced(RecoveryProgress::Selected) => break,
            SliceOutcome::RotateMaintenance(handle) => {
                owner.stop_maintenance(&handle).await.unwrap();
            }
            outcome => panic!("not selected: {outcome:?}"),
        }
    }
    owner.shutdown().await.unwrap();
    let ControlState::Intent(unfinished) = control(home) else {
        panic!("the record is unfinished");
    };
    unfinished
}

/// A daemon that stops behind the slice that selects a replacement and starts again once the record's deadline has passed renews the record. The next slice completes the selected replacement as it stands. One that was staged and not yet selected is discarded and built anew. Either way the record keeps its attempt, the replaced family is gone with its receipt written, which a later disable asks for, and a row committed while the daemon was stopped is found.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_staged_rebuild_found_lapsed_by_a_start_is_renewed_and_completed() {
    for selected in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let corpus = Corpus::open(home);
        corpus.seed();
        let row = corpus.publish("a-row", "alpha text");
        records(home);
        let replaced = converge_once(home, &corpus).await;
        let first = owner(home, &corpus.kernel);
        let _ = first.run_slice(&slice_budget());
        let recorded = first.request_rebuild(Cause::OperatorRequest, now(), &slice_budget());
        assert!(recorded.unwrap().is_some());
        let unfinished = stop_behind_the_selection(home, first).await;
        let staged = unfinished.staged_seed_digest.as_ref().unwrap();
        let staged = home.join("search-families").join(staged);
        support::projection_gate::lapse_staged_record(home);
        if !selected {
            select_the_replaced_family(home, &unfinished);
        }
        let later = corpus.publish("b-row", "beta text");

        let owner = owner(home, &corpus.kernel);
        let outcome = owner.run_slice(&slice_budget());
        assert!(matches!(outcome, SliceOutcome::Expired), "{outcome:?}");
        let renewed = owner.renew_expired_rebuild(&slice_budget()).unwrap();
        assert!(renewed.unwrap().episodes.deadline > now());
        assert_eq!(staged.exists(), selected);
        if selected {
            let outcome = owner.run_slice(&slice_budget());
            assert!(
                matches!(outcome, SliceOutcome::Advanced(RecoveryProgress::Current)),
                "{outcome:?}"
            );
        }
        let found = || {
            current_attempt(home).is_some()
                && matches!(owner.run_slice(&slice_budget()), SliceOutcome::Current)
        };
        assert!(drive(&owner, 20, found).await < 20);
        let (attempt, cause) = current_attempt(home).unwrap();
        assert_eq!((attempt, cause), (unfinished.attempt_id, unfinished.cause));
        let indexed = indexed_objects(&owner);
        assert!(indexed.contains(&row) && indexed.contains(&later));
        assert!(!replaced.exists());
        let old = corpus.kernel.outbox_consumer_checkpoint(CONSUMER);
        assert_eq!(old.unwrap(), None);
        owner.disable(&slice_budget(), &mut |_| {}).await.unwrap();
    }
}

/// Points the selector back at the family that `unfinished` replaces, as a stop behind the staging and ahead of the selection leaves it.
fn select_the_replaced_family(
    home: &Path,
    unfinished: &daemon::projection_lifecycle::LifecycleIntent,
) {
    let selector = home.join("eidnara/lifecycle/search-profile.json");
    let value = serde_json::json!({"schema": 1, "current": unfinished.selected_generation});
    std::fs::write(selector, value.to_string()).unwrap();
}

/// Opens an owner over `home` whose tokenizer, and the records that admit `hooks`, are of another identity than the fixture's.
fn retokenized_owner(
    home: &Path,
    corpus: &Corpus,
    hooks: &[ProjectionHook],
) -> SearchLifecycleOwner {
    let mut running = identity(&kernel_incarnation_id(home));
    running.tokenizer_fingerprint = RETOKENIZED.to_owned();
    write_records(
        home,
        &manifest_json(&running, hooks),
        &campaign_json(&running),
    );
    let mut lane = support::embedding_fixtures::lane(support::embedding_fixtures::FINGERPRINT);
    lane.fingerprint = RETOKENIZED.to_owned();
    SearchLifecycleOwner::for_home(
        home,
        Arc::clone(&corpus.kernel),
        support::embedding_fixtures::component_with_lane(
            &TestEngine::new(),
            LocalEmbeddingsLimits::default(),
            lane,
        ),
    )
}

/// A replacement of another identity is completed unopened within the bounds of its record alone. Each refusal leaves the record, the replaced family and its consumer as they were: an allowance that earlier slices spent, a record that the certificate does not name, a hook that the running records do not admit, and a Kernel that does not know the replacement's consumer, as one restored from a copy made before the selection.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_replacement_of_another_identity_is_completed_within_its_records_bounds_alone() {
    for (case, refusal) in [
        ("spent", "allowance"),
        ("another operation", "selected operation differs"),
        ("no bootstrap", "embedding.bootstrap is not enabled"),
        ("restored", "selected consumer checkpoint mismatch"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let corpus = Corpus::open(home);
        corpus.seed();
        corpus.publish("a-row", "alpha text");
        records(home);
        let replaced = converge_once(home, &corpus).await;
        let first = owner(home, &corpus.kernel);
        let _ = first.run_slice(&slice_budget());
        let recorded = first.request_rebuild(Cause::OperatorRequest, now(), &slice_budget());
        assert!(recorded.unwrap().is_some());
        let unfinished = stop_behind_the_selection(home, first).await;
        let mut hooks = ProjectionHook::ALL.to_vec();
        match case {
            "spent" => {
                rewrite_record(home, |it| it.episodes.consumed = it.episodes.allowance);
            }
            "another operation" => {
                rewrite_record(home, |it| it.episodes.deadline -= 1);
            }
            "no bootstrap" => hooks.retain(|hook| *hook != ProjectionHook::EmbeddingBootstrap),
            _ => {
                let consumer = &unfinished.consumer.consumer_id;
                let reached = corpus.kernel.outbox_consumer_checkpoint(consumer);
                let commit = kernel::CommitIntent {
                    producer: "test".to_owned(),
                    operation_key: "forget".to_owned(),
                    request_digest: "0".repeat(64),
                    actor: "test".to_owned(),
                    cause: "a kernel that does not know the consumer".to_owned(),
                };
                let forgotten = corpus.kernel.commit(commit, |envelope| {
                    envelope.retire_outbox_consumer(consumer, reached.unwrap().unwrap(), now())?;
                    Ok(String::new())
                });
                forgotten.unwrap();
            }
        }
        let stood = control(home);
        let owner = retokenized_owner(home, &corpus, &hooks);
        let outcome = owner.run_slice(&slice_budget());
        assert!(
            matches!(&outcome, SliceOutcome::Blocked(reason) if reason.contains(refusal)),
            "{case}: {outcome:?}"
        );
        assert_eq!(control(home), stood, "{case}");
        assert!(replaced.exists(), "{case}");
        let old = corpus.kernel.outbox_consumer_checkpoint(CONSUMER);
        assert!(old.unwrap().is_some(), "{case}");
        owner.shutdown().await.unwrap();
    }
}

/// The family that an unopened completion, or the discard ahead of a renewal, removes keeps every file while a reader has it open: the slice, or the renewal, is refused, and the next one behind the reader goes through.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_family_that_a_reader_has_open_is_not_removed() {
    for selected in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let corpus = Corpus::open(home);
        corpus.seed();
        corpus.publish("a-row", "alpha text");
        records(home);
        let replaced = converge_once(home, &corpus).await;
        let first = owner(home, &corpus.kernel);
        let _ = first.run_slice(&slice_budget());
        let recorded = first.request_rebuild(Cause::OperatorRequest, now(), &slice_budget());
        assert!(recorded.unwrap().is_some());
        let unfinished = stop_behind_the_selection(home, first).await;
        let families = home.join("search-families");
        let removed = if selected {
            families.join(&unfinished.selected_generation)
        } else {
            support::projection_gate::lapse_staged_record(home);
            select_the_replaced_family(home, &unfinished);
            families.join(unfinished.staged_seed_digest.as_ref().unwrap())
        };
        assert!(!selected || replaced.starts_with(&removed));
        let files = || {
            let entries = std::fs::read_dir(removed.join("search")).unwrap();
            let named = entries.map(|entry| entry.unwrap().file_name());
            named
                .filter(|name| name.to_string_lossy().starts_with("search.sqlite"))
                .collect::<std::collections::BTreeSet<_>>()
        };
        let reader = daemon::search_projection::SearchProjection::open(&removed).unwrap();
        let stood = files();
        assert!(stood.len() > 1, "the reader's journals stand: {stood:?}");
        let owner = retokenized_owner(home, &corpus, &ProjectionHook::ALL);
        let step = || match owner.run_slice(&slice_budget()) {
            SliceOutcome::Advanced(RecoveryProgress::Current) => Ok(()),
            SliceOutcome::Expired => match owner.renew_expired_rebuild(&slice_budget()) {
                Ok(Some(_)) => Ok(()),
                refused => Err(format!("{refused:?}")),
            },
            outcome => Err(format!("{outcome:?}")),
        };
        let refused = step().unwrap_err();
        assert!(refused.to_lowercase().contains("lease"), "{refused}");
        assert_eq!(files(), stood);
        drop(reader);
        step().unwrap();
        assert!(!removed.join("search/search.sqlite").exists());
        owner.shutdown().await.unwrap();
    }
}

/// A daemon that stops between the slice that selects a replacement and the one that completes it leaves a record whose family only a build of the same identity opens. A start under another identity completes the record unopened, and the next slice asks for the rebuild its identity earns: where the replacement was the home's first build, where it replaced a family, which is then removed and whose consumer is retired, and where an authorized recovery built it. A cut that leaves the record as it was behind every other step changes nothing. A rebuild whose deadline has passed is renewed first, and an authorized recovery waits for its operator. A replacement that was staged and not yet selected is built anew under its own record, a lapsed one once it is renewed. Of all the consumers the rebuilt family's alone stays registered.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_replacement_selected_under_another_identity_is_rebuilt() {
    for (built_by, lapsed) in [
        ("a first build", false),
        ("a rebuild", false),
        ("a rebuild", true),
        ("a rebuild, unselected", false),
        ("a rebuild, unselected", true),
        ("a recovery", false),
        ("a recovery", true),
    ] {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let corpus = Corpus::open(home);
        corpus.seed();
        let row = corpus.publish("a-row", "alpha text");
        records(home);
        let mut replaced = None;
        if built_by != "a first build" {
            replaced = Some(converge_once(home, &corpus).await);
        }
        let first = owner(home, &corpus.kernel);
        let _ = first.run_slice(&slice_budget());
        let recorded = match built_by {
            "a first build" => first.request(&rebuild(home), now(), &slice_budget()),
            "a rebuild" | "a rebuild, unselected" => {
                first.request_rebuild(Cause::OperatorRequest, now(), &slice_budget())
            }
            _ => {
                first.disable(&slice_budget(), &mut |_| {}).await.unwrap();
                first.request_authorized_recovery("operator:back", now(), &slice_budget())
            }
        };
        assert!(recorded.unwrap().is_some());
        let unfinished = stop_behind_the_selection(home, first).await;
        let record = home.join("search-lifecycle/intent.json");
        if lapsed {
            support::projection_gate::lapse_staged_record(home);
        }
        let unfinished_record = std::fs::read(&record).unwrap();
        let owner = retokenized_owner(home, &corpus, &ProjectionHook::ALL);
        if built_by == "a rebuild, unselected" {
            select_the_replaced_family(home, &unfinished);
        }
        if built_by != "a recovery" && lapsed {
            let outcome = owner.run_slice(&slice_budget());
            assert!(matches!(outcome, SliceOutcome::Expired), "{outcome:?}");
            let renewed = owner.renew_expired_rebuild(&slice_budget()).unwrap();
            assert!(renewed.is_some());
        }
        if built_by == "a rebuild, unselected" {
            assert!(drive(&owner, 20, || current_attempt(home).is_some()).await < 20);
            let (attempt, cause) = current_attempt(home).unwrap();
            assert_eq!((attempt, cause), (unfinished.attempt_id, unfinished.cause));
            assert!(indexed_objects(&owner).contains(&row));
            owner.shutdown().await.unwrap();
            continue;
        }
        if built_by == "a recovery" && lapsed {
            let outcome = owner.run_slice(&slice_budget());
            assert!(
                matches!(&outcome, SliceOutcome::Blocked(reason) if reason == "the record's deadline has passed"),
                "{outcome:?}"
            );
            assert_eq!(std::fs::read(&record).unwrap(), unfinished_record);
            owner.shutdown().await.unwrap();
            continue;
        }
        let unfinished_record = std::fs::read(&record).unwrap();
        for cut in [true, false] {
            let outcome = owner.run_slice(&slice_budget());
            assert!(
                matches!(outcome, SliceOutcome::Advanced(RecoveryProgress::Current)),
                "{built_by}, lapsed {lapsed}: {outcome:?}"
            );
            assert!(matches!(control(home), ControlState::Current(_)));
            assert!(replaced.as_ref().is_none_or(|path| !path.exists()));
            if cut {
                std::fs::write(&record, &unfinished_record).unwrap();
            }
        }
        let rebuilt =
            || current_attempt(home).is_some_and(|(attempt, _)| attempt != unfinished.attempt_id);
        assert!(drive_recording(&owner, 20, rebuilt).await < 20);
        assert_eq!(current_attempt(home).unwrap().1, Cause::TokenizerMismatch);
        assert!(indexed_objects(&owner).contains(&row));
        let ControlState::Current(current) = control(home) else {
            panic!("the rebuild is current");
        };
        let registered = |consumer: &str| {
            let checkpoint = corpus.kernel.outbox_consumer_checkpoint(consumer);
            checkpoint.unwrap().is_some()
        };
        assert!(registered(&current.consumer.consumer_id));
        assert!(!registered(&unfinished.consumer.consumer_id));
        assert!(!registered(CONSUMER));
        owner.shutdown().await.unwrap();
    }
}

/// AC1: a restart over a selected family whose payload bytes were damaged asks for a `Corruption` rebuild, which converges to a Current family holding the canonical row again.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_restart_over_a_damaged_family_rebuilds_for_corruption() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let first = corpus.publish("a-row", "alpha text");
    records(home);
    let path = converge_once(home, &corpus).await;
    let (before, _) = current_attempt(home).unwrap();
    let raw = rusqlite::Connection::open(&path).unwrap();
    assert!(
        raw.execute("UPDATE payloads SET bytes=zeroblob(length(bytes))", [])
            .unwrap()
            >= 1
    );
    drop(raw);

    let owner = owner(home, &corpus.kernel);
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::Corruption)),
        "{outcome:?}"
    );
    let slices = drive_recording(&owner, 20, || {
        current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
    })
    .await;
    assert!(slices < 20, "the corruption rebuild reached Current");
    assert_eq!(current_attempt(home).unwrap().1, Cause::Corruption);
    assert!(indexed_objects(&owner).contains(&first));
    let reader = owner.pin(&slice_budget()).unwrap();
    assert_ne!(
        reader.projection().path(),
        path,
        "the rebuilt family is a new database"
    );
    let damaged: i64 = reader
        .read(&slice_budget(), |conn| {
            Ok(conn.query_row(
                "SELECT count(*) FROM payloads WHERE bytes=zeroblob(length(bytes))",
                [],
                |row| row.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(damaged, 0, "the rebuilt family serves the canonical bytes");
    drop(reader);
    owner.shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_restart_over_a_family_missing_a_canonical_row_rebuilds_for_corruption() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let first = corpus.publish("a-row", "alpha text");
    let second = corpus.publish("b-row", "beta text");
    records(home);
    let path = converge_once(home, &corpus).await;
    let (before, _) = current_attempt(home).unwrap();
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute_batch(&format!(
        "CREATE TEMP TABLE lost AS SELECT occurrence_id FROM occurrences WHERE source_object_id='{second}';
         DELETE FROM exact_associations WHERE occurrence_id IN (SELECT occurrence_id FROM lost);
         DELETE FROM occurrence_vectors WHERE occurrence_id IN (SELECT occurrence_id FROM lost);
         DELETE FROM embedding_jobs WHERE occurrence_id IN (SELECT occurrence_id FROM lost);
         DELETE FROM occurrence_tombstones WHERE occurrence_id IN (SELECT occurrence_id FROM lost);
         DELETE FROM lexical_others WHERE occurrence_id IN (SELECT occurrence_id FROM lost);
         DELETE FROM occurrences WHERE occurrence_id IN (SELECT occurrence_id FROM lost);"
    ))
    .unwrap();
    assert_eq!(raw.changes(), 1, "one occurrence was removed");
    drop(raw);

    let owner = owner(home, &corpus.kernel);
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::Corruption)),
        "{outcome:?}"
    );
    let slices = drive_recording(&owner, 20, || {
        current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
    })
    .await;
    assert!(slices < 20, "the corruption rebuild reached Current");
    assert_eq!(current_attempt(home).unwrap().1, Cause::Corruption);
    let indexed = indexed_objects(&owner);
    assert!(
        indexed.contains(&first) && indexed.contains(&second),
        "{indexed:?}"
    );
    owner.shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_family_quarantined_while_selected_records_its_corruption_rebuild() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let first = corpus.publish("a-row", "alpha text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    let slices = drive(&owner, 20, || current_attempt(home).is_some()).await;
    assert!(slices < 20, "the rebuild reached Current");
    let (before, _) = current_attempt(home).unwrap();
    let reader = owner.pin(&slice_budget()).unwrap();
    let path = reader.projection().path().to_owned();
    reader
        .projection()
        .enter_quarantine_for_test(QuarantineKind::Integrity, &"damaged in place");
    drop(reader);

    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::Corruption)),
        "{outcome:?}"
    );
    owner
        .request_rebuild(Cause::Corruption, now(), &slice_budget())
        .unwrap()
        .expect("a Current record takes the rebuild");
    let slices = drive_recording(&owner, 20, || {
        current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
    })
    .await;
    assert!(slices < 20, "the corruption rebuild reached Current");
    assert_eq!(current_attempt(home).unwrap().1, Cause::Corruption);
    assert!(indexed_objects(&owner).contains(&first));
    assert_ne!(
        owner.pin(&slice_budget()).unwrap().projection().path(),
        path,
        "the rebuilt family is a new database"
    );
    owner.shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_quarantined_family_keeps_earning_its_rebuild_until_one_is_recorded() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    let slices = drive(&owner, 20, || current_attempt(home).is_some()).await;
    assert!(slices < 20, "the rebuild reached Current");
    let reader = owner.pin(&slice_budget()).unwrap();
    reader
        .projection()
        .enter_quarantine_for_test(QuarantineKind::Integrity, &"damaged in place");
    drop(reader);

    for slice in 0..3 {
        let outcome = owner.run_slice(&slice_budget());
        assert!(
            matches!(outcome, SliceOutcome::Rebuild(Cause::Corruption)),
            "slice {slice} without a recorded rebuild: {outcome:?}"
        );
        assert!(
            owner.pin(&slice_budget()).is_err(),
            "slice {slice} serves the quarantined family"
        );
    }
    owner.shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_same_lineage_kernel_restore_records_a_rebuild_of_the_current_family() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let (before, _) = current_attempt(home).unwrap();
    let backup_dir = tempfile::tempdir().unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(backup_dir.path(), std::fs::Permissions::from_mode(0o700))
            .unwrap();
    }
    let manifest = corpus
        .kernel
        .backup(kernel::BackupRequest {
            destination_directory: backup_dir.path().to_path_buf(),
            deadline: Instant::now() + Duration::from_secs(10),
            capture_pin_expires_at: None,
        })
        .unwrap();
    corpus.kernel.restore(&manifest.destination_path).unwrap();

    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::KernelRestored)),
        "a restored kernel earns a rebuild: {outcome:?}"
    );
    let slices = drive_recording(&owner, 20, || {
        current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
    })
    .await;
    assert!(slices < 20, "the rebuild reached Current");
    assert!(owner.pin(&slice_budget()).is_ok());
    owner.shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_restore_behind_the_selected_checkpoint_records_a_kernel_restore_rebuild() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let (before, _) = current_attempt(home).unwrap();
    let backup_dir = tempfile::tempdir().unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(backup_dir.path(), std::fs::Permissions::from_mode(0o700))
            .unwrap();
    }
    let manifest = corpus
        .kernel
        .backup(kernel::BackupRequest {
            destination_directory: backup_dir.path().to_path_buf(),
            deadline: Instant::now() + Duration::from_secs(10),
            capture_pin_expires_at: None,
        })
        .unwrap();
    for index in 0..2 {
        corpus.publish(&format!("later-{index}"), "later text");
    }
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::CaughtUp(_)),
        "catch-up moves the family past the backup: {outcome:?}"
    );
    corpus.kernel.restore(&manifest.destination_path).unwrap();

    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::KernelRestored)),
        "a restored kernel behind the selected checkpoint earns a rebuild: {outcome:?}"
    );
    let slices = drive_recording(&owner, 20, || {
        current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
    })
    .await;
    assert!(slices < 20, "the rebuild reached Current");
    assert!(owner.pin(&slice_budget()).is_ok());
    owner.shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_restore_predating_the_current_consumer_still_rebuilds_to_current() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let backup_dir = tempfile::tempdir().unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(backup_dir.path(), std::fs::Permissions::from_mode(0o700))
            .unwrap();
    }
    let manifest = corpus
        .kernel
        .backup(kernel::BackupRequest {
            destination_directory: backup_dir.path().to_path_buf(),
            deadline: Instant::now() + Duration::from_secs(10),
            capture_pin_expires_at: None,
        })
        .unwrap();
    let owner = current_owner(home, &corpus);
    let (before, _) = current_attempt(home).unwrap();
    corpus.kernel.restore(&manifest.destination_path).unwrap();

    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::KernelRestored)),
        "a restored kernel earns a rebuild: {outcome:?}"
    );
    let slices = drive_recording(&owner, 20, || {
        current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
    })
    .await;
    assert!(slices < 20, "the rebuild reached Current");
    assert!(owner.pin(&slice_budget()).is_ok());
    owner.shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_current_family_whose_coverage_turns_corrupt_records_its_corruption_rebuild() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let (before, _) = current_attempt(home).unwrap();
    let path = owner
        .pin(&slice_budget())
        .unwrap()
        .projection()
        .path()
        .to_owned();
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.busy_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(
        raw.execute("DELETE FROM projection_checkpoint", [])
            .unwrap(),
        1,
        "the open family loses its checkpoint row"
    );
    drop(raw);

    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::Corruption)),
        "a family whose coverage cannot be observed earns a corruption rebuild: {outcome:?}"
    );
    let slices = drive_recording(&owner, 20, || {
        current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
    })
    .await;
    assert!(slices < 20, "the corruption rebuild reached Current");
    assert_eq!(current_attempt(home).unwrap().1, Cause::Corruption);
    assert_ne!(
        owner.pin(&slice_budget()).unwrap().projection().path(),
        path,
        "the rebuilt family is a new database"
    );
    owner.shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_current_family_over_its_coverage_bound_blocks_without_a_corruption_rebuild() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    let identity = identity(&kernel_incarnation_id(home));
    let bounded = |rows| {
        manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("export_page_rows", rows)],
        )
    };
    write_records(home, &bounded(1), &campaign_json(&identity));
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    let slices = drive(&owner, 20, || current_attempt(home).is_some()).await;
    assert!(slices < 20, "the rebuild reached Current");
    let (before, _) = current_attempt(home).unwrap();
    let projection = Arc::clone(owner.pin(&slice_budget()).unwrap().projection());
    let path = projection.path().to_owned();

    for index in 0..2 {
        corpus.publish(&format!("later-{index}"), "later text");
    }
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::CaughtUp(_)),
        "catch-up moves the family past its one-row class bound: {outcome:?}"
    );

    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Blocked(_)),
        "a family over its coverage bound is blocked: {outcome:?}"
    );
    assert!(
        projection.quarantine().is_none(),
        "a coverage bound refusal leaves the family unquarantined"
    );
    assert_eq!(current_attempt(home).unwrap().0, before);
    drop(projection);

    write_records(home, &bounded(64), &campaign_json(&identity));
    let slices = drive(&owner, 20, || owner.pin(&slice_budget()).is_ok()).await;
    assert!(slices < 20, "the raised bound serves the family again");
    assert_eq!(
        owner.pin(&slice_budget()).unwrap().projection().path(),
        path,
        "the same family serves after the reload"
    );
    assert_eq!(current_attempt(home).unwrap().0, before);
    owner.shutdown().await.unwrap();
}

const EXACT_BOUNDS: ResolveBounds = ResolveBounds {
    page_rows: NonZeroUsize::new(16).unwrap(),
    max_rows: NonZeroUsize::new(64).unwrap(),
    max_pages: NonZeroUsize::new(8).unwrap(),
    max_retained: NonZeroUsize::new(16).unwrap(),
    max_retained_bytes: NonZeroUsize::new(64 * 1024).unwrap(),
};

/// Resolves the whole-request exact query for `object` on `reader` under `certificate`, presenting `epoch` as the current inventory epoch.
fn resolve_object(
    reader: &SearchReader,
    kernel: &KernelStore,
    object: &str,
    certificate: &CompletenessCertificate,
    epoch: &str,
) -> Result<Resolution, ResolveRefusal> {
    let project = memory_project();
    let request = ResolveRequest {
        query: ExactQuery::CanonicalObject(object.as_bytes()),
        intent: RequestIntent::WholeRequest,
        certificate,
        authority: Authority {
            project: &project,
            destination: ArtifactDestination::Local,
            inventory_epoch: epoch,
        },
        bounds: EXACT_BOUNDS,
    };
    let mut resolved = None;
    reader
        .read(&slice_budget(), |conn| {
            resolved = Some(resolve(conn, kernel, &request, &slice_budget()));
            Ok(())
        })
        .unwrap();
    resolved.unwrap()
}

/// Validates `proof` for final use on `reader`, presenting `epoch` as the current inventory epoch.
fn use_proof(
    reader: &SearchReader,
    kernel: &KernelStore,
    proof: &ExactProof,
    epoch: &str,
) -> Result<(), ProofInvalidation> {
    let project = memory_project();
    let mut validated = None;
    reader
        .read(&slice_budget(), |conn| {
            validated = Some(validate_for_use(
                conn,
                kernel,
                proof,
                Authority {
                    project: &project,
                    destination: ArtifactDestination::Local,
                    inventory_epoch: epoch,
                },
                &slice_budget(),
            ));
            Ok(())
        })
        .unwrap();
    validated.unwrap().unwrap()
}

/// The project the seeded memory scope's exact project term names.
fn memory_project() -> ProjectScope {
    ProjectScope::new(&"e".repeat(64)).unwrap()
}

/// Waits for a slice of the running daemon's owner at whose start its selected family pins, has a source hold that the daemon's own lease captured, certifies its inventory, and proves the canonical object `object` under that certificate, and holds the slice there: no claim source commits and no catch-up moves the family behind the proof until the next call on the same daemon or the daemon's end. A family of an earlier lease is passed over, though it proves the object where no commit came behind its checkpoint: the first slice behind a restart asks for its replacement, which is another file, so a reader of the old one would see no catch-up.
async fn daemon_certified(daemon: &KernelDaemon, object: &str) -> (SearchReader, ExactProof) {
    let (kernel, object) = (daemon.store(), object.to_owned());
    let certified = move |owner: &SearchLifecycleOwner| {
        let reader = owner.pin(&slice_budget()).ok()?;
        let capture = reader.handoff().replacement_capture.as_deref();
        capture.filter(|capture| capture.lease_epoch == kernel.lease_epoch())?;
        let certificate = reader
            .completeness_certificate(&kernel, &slice_budget())
            .ok()?;
        let epoch = reader.inventory_epoch(&kernel);
        let proof = resolve_object(&reader, &kernel, &object, &certificate, &epoch)
            .ok()?
            .proof?;
        Some((reader, proof))
    };
    daemon.hold_slice(certified).await
}

/// The source objects whose occurrences a direct FTS5 probe for `term` hits on `reader`, within `bounds`.
fn lexical_objects(reader: &SearchReader, term: &str, bounds: RetrievalBounds) -> Vec<String> {
    let analysis = analyze_segments(
        &[term],
        LexicalBounds {
            max_input_bytes: NonZeroUsize::new(256).unwrap(),
            max_atoms: NonZeroUsize::new(8).unwrap(),
        },
    )
    .unwrap();
    let probes = compile(&analysis);
    reader
        .read(&slice_budget(), |conn| {
            let budget = slice_budget();
            let mut scanned = scan(conn, &probes, bounds, &budget)
                .map_err(|_| retrieval::ProjectionError::CorruptRow)?;
            assert!(scanned.hits() <= bounds.max_accepted.get());
            let mut objects = Vec::new();
            for occurrence in scanned
                .hit_ids(&budget)
                .map_err(|_| retrieval::ProjectionError::CorruptRow)?
            {
                objects.push(conn.query_row(
                    "SELECT source_object_id FROM occurrences WHERE occurrence_id=?1",
                    [occurrence],
                    |row| row.get::<_, String>(0),
                )?);
            }
            objects.sort();
            Ok(objects)
        })
        .unwrap()
}

/// The bounds of a lexical probe over a few rows.
fn probe_bounds() -> RetrievalBounds {
    RetrievalBounds {
        max_probes: NonZeroUsize::new(4).unwrap(),
        scan_rows: NonZeroUsize::new(8).unwrap(),
        max_accepted: NonZeroUsize::new(8).unwrap(),
        batch_rows: NonZeroUsize::new(8).unwrap(),
        qualifying_matches: NonZeroUsize::new(8).unwrap(),
        rank_budget: NonZeroUsize::new(16).unwrap(),
    }
}

/// AC8: once a recorded rebuild reaches Current, a direct FTS5 probe through the real engine over the selected family returns exactly the authored rows whose text holds the term, within the declared bound. The family certifies its inventory at the tip under its epoch; a restart moves that epoch, and a later commit withholds the certificate until the family covers the new tip.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_current_family_answers_direct_fts_probes_with_the_authored_rows() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let alpha = corpus.publish("alpha-row", "alpha harbor text");
    let beta = corpus.publish("beta-row", "beta harbor text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    let slices = drive(&owner, 20, || current_attempt(home).is_some()).await;
    assert!(slices < 20, "the rebuild reached Current");
    let reader = owner.pin(&slice_budget()).unwrap();
    let bounds = probe_bounds();
    assert_eq!(
        lexical_objects(&reader, "alpha", bounds),
        vec![alpha.clone()]
    );
    let mut both = vec![alpha, beta];
    both.sort();
    assert_eq!(lexical_objects(&reader, "harbor", bounds), both);
    assert!(lexical_objects(&reader, "absent", bounds).is_empty());

    let certificate = reader
        .completeness_certificate(&corpus.kernel, &slice_budget())
        .unwrap();
    assert_eq!(certificate.complete_through_commit_seq, corpus.tip());
    assert_eq!(
        certificate.inventory_epoch,
        reader.inventory_epoch(&corpus.kernel)
    );
    corpus.publish("gamma-row", "gamma text");
    assert!(
        matches!(
            reader.completeness_certificate(&corpus.kernel, &slice_budget()),
            Err(BuildError::Invalid("the family trails the kernel tip"))
        ),
        "a family behind the tip certifies nothing"
    );
    drop(reader);
    owner.shutdown().await.unwrap();
    drop(owner);

    drop(corpus);
    let corpus = Corpus::open(home);
    let restarted = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane());
    assert!(
        restarted.pin(&slice_budget()).is_err(),
        "nothing is pinned or certified before the restarted owner reopens the family"
    );
    let _ = restarted.run_slice(&slice_budget());
    let reader = restarted.pin(&slice_budget()).unwrap();
    assert_ne!(
        reader.inventory_epoch(&corpus.kernel),
        certificate.inventory_epoch,
        "the restart moves the inventory epoch"
    );
    assert!(
        matches!(
            reader.completeness_certificate(&corpus.kernel, &slice_budget()),
            Err(BuildError::Invalid("the family trails the kernel tip"))
        ),
        "the reopened family trails the commit made before the restart and certifies nothing"
    );
    drop(reader);
    restarted.shutdown().await.unwrap();
}

/// A pass prunes every outbox row ahead of the family's registration, and a search of the family that registers behind it finds what was committed before the prune.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_search_consumer_registered_behind_a_prune_catches_up() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let alpha = corpus.publish("alpha-row", "alpha harbor text");
    corpus
        .kernel
        .acknowledge_outbox("search", corpus.tip(), now())
        .unwrap();
    let store_dir = tempfile::tempdir().unwrap();
    let store = memory_store::MemoryStore::open_for_test(
        store_dir.path(),
        "eidnara-search-behind-a-prune-test",
    );
    let retained = || corpus.kernel.facts(now()).unwrap().retained_outbox_rows;
    assert!(retained() > 0);
    let pass = daemon::memory_reviewer::lifecycle::sweep_and_sample(
        &store,
        Some(&corpus.kernel),
        now(),
        None,
        &|| false,
    );
    assert!(pass.unwrap().healthy);
    assert_eq!(retained(), 0, "the one consumer had read every row");

    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    let slices = drive(&owner, 20, || current_attempt(home).is_some()).await;
    assert!(slices < 20, "the rebuild reached Current");
    let reader = owner.pin(&slice_budget()).unwrap();
    let eight = NonZeroUsize::new(8).unwrap();
    let bounds = RetrievalBounds {
        max_probes: eight,
        scan_rows: eight,
        max_accepted: eight,
        batch_rows: eight,
        qualifying_matches: eight,
        rank_budget: eight,
    };
    assert_eq!(lexical_objects(&reader, "alpha", bounds), [alpha]);
    drop(reader);
    owner.shutdown().await.unwrap();
}

/// AC8: through the running daemon, an exact query for a memory proves its one target under the family's completeness certificate. A daemon restart invalidates that proof and certificate: the pre-restart proof fails final use under the restarted epoch, the pre-restart certificate is refused, and only the restarted family's fresh certificate proves the target again. A commit after that invalidates the fresh proof: as a change of the canonical store while the held loop leaves the family behind the commit, and as a change of the projection once the loop's catch-up has taken the family to it.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_daemon_restart_invalidates_exact_proofs_until_the_inventory_is_certified_again() {
    let data = tempfile::tempdir().unwrap();
    let home = data.path().to_owned();
    let kernel_root = home.join("eidnara").join("context");
    {
        let seed = KernelStore::open(kernel_root.join("kernel")).unwrap();
        seed_memories(
            &seed,
            "project:registered",
            &["registered-1", "registered-2"],
        );
        drop(seed);
    }
    let identity = identity(&kernel_incarnation_id(&kernel_root));
    write_records(
        &home,
        &manifest_json(&identity, &ProjectionHook::ALL),
        &campaign_json(&identity),
    );
    let daemon = KernelDaemon::start_with(support::kernel_daemon::StartOptions {
        data: Some(data),
        claim_sources: true,
        ..support::kernel_daemon::StartOptions::default()
    })
    .await;
    let (reader, proof) = daemon_certified(&daemon, "registered-1").await;
    let certificate = proof.certificate().clone();
    let kernel = daemon.store();
    let epoch = reader.inventory_epoch(&kernel);
    assert_eq!(proof.target_id(), "registered-1");
    assert_eq!(use_proof(&reader, &kernel, &proof, &epoch), Ok(()));
    drop((reader, kernel));
    let data = daemon.shutdown_keeping_data().await;

    let restarted = KernelDaemon::start_with(support::kernel_daemon::StartOptions {
        data: Some(data),
        claim_sources: true,
        ..support::kernel_daemon::StartOptions::default()
    })
    .await;
    let (reader, fresh) = daemon_certified(&restarted, "registered-1").await;
    let fresh = fresh.certificate().clone();
    let kernel = restarted.store();
    let current = reader.inventory_epoch(&kernel);
    assert_ne!(current, epoch, "the restart moves the inventory epoch");
    assert_eq!(
        use_proof(&reader, &kernel, &proof, &current),
        Err(ProofInvalidation::InventoryEpochChanged)
    );
    assert!(matches!(
        resolve_object(&reader, &kernel, "registered-1", &certificate, &current),
        Err(ResolveRefusal::Certificate(
            CertificateRefusal::InventoryEpochMismatch { .. }
        ))
    ));
    let proof = resolve_object(&reader, &kernel, "registered-1", &fresh, &current)
        .unwrap()
        .proof
        .expect("the restarted family proves again under its own certificate");
    assert_eq!(use_proof(&reader, &kernel, &proof, &current), Ok(()));
    kernel
        .commit(
            kernel::CommitIntent {
                producer: "test".to_string(),
                operation_key: "seed:after-certificate".to_string(),
                request_digest: "c".repeat(64),
                actor: "test".to_string(),
                cause: "seed".to_string(),
            },
            |envelope| {
                envelope.insert_decision(seed_decision("registered-3", "project:registered"))?;
                admitted(envelope, "registered-3")?;
                Ok(String::new())
            },
        )
        .unwrap();
    let refused = use_proof(&reader, &kernel, &proof, &current);
    assert!(
        matches!(refused, Err(ProofInvalidation::CanonicalChanged { .. })),
        "{refused:?}"
    );
    // The loop goes on until the family proves the new memory, so its catch-up has moved the checkpoint that the proof was made at.
    daemon_certified(&restarted, "registered-3").await;
    assert_eq!(
        use_proof(&reader, &kernel, &proof, &current),
        Err(ProofInvalidation::ProjectionChanged)
    );
    drop((reader, kernel));
    restarted.shutdown().await;
}

/// Cancelling the caller's budget while a catch-up episode waits for a kernel reader ends the slice promptly.
#[test]
fn caller_cancellation_interrupts_a_catch_up_waiting_for_a_kernel_reader() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = owner_with_many_windows(home, &corpus, 8);
    let (reached, release) = pause_at_second_window(&owner);

    let budget = slice_budget();
    let held = std::sync::Barrier::new(2);
    let (waited, outcome) = std::thread::scope(|scope| {
        let slice = {
            let budget = budget.clone();
            scope.spawn(move || owner.run_slice(&budget))
        };
        reached
            .recv_timeout(PAUSE_WAIT)
            .expect("the episode reached the second window");
        // The readers are held before the episode resumes, so its next kernel read waits on the pool.
        scope.spawn(|| {
            corpus
                .kernel
                .hold_readers_for_test(&held, Duration::from_secs(3))
        });
        held.wait();
        release.send(()).expect("the paused episode is waiting");
        std::thread::sleep(Duration::from_millis(150));
        let cancelled = Instant::now();
        budget.cancel();
        let outcome = slice.join().unwrap();
        (cancelled.elapsed(), outcome)
    });
    assert!(
        waited < Duration::from_millis(1_500),
        "the slice ran {waited:?} after cancellation: {outcome:?}"
    );
    assert!(
        matches!(&outcome, SliceOutcome::CaughtUp(report) if report.end == EpisodeEnd::Blocked(Blocked::Cancelled)),
        "{outcome:?}"
    );
}

/// A manifest that lowers a maintenance limit without changing the identity or coverage bounds hands the running supervisor back so the next one starts under the new bounds. The gate still holds the manifest the supervisor's bounds came from when it is handed back: a grant under the new manifest is never issued while a supervisor runs under the old bounds.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_manifest_that_changes_the_maintenance_bounds_rotates_the_supervisor() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    let owner = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane())
        .with_roster(Arc::new(|| {
            vec![("project:a".to_owned(), ProjectScope::new(PROJECT).unwrap())]
        }));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    drive(&owner, 40, || published(&owner).len() == 1).await;
    assert!(owner.maintenance().is_some());

    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("pending_count", 100)]),
        &campaign_json(&identity),
    );
    let outcome = owner.run_slice(&slice_budget());
    let SliceOutcome::RotateMaintenance(handle) = outcome else {
        panic!("changed maintenance bounds hand the supervisor back: {outcome:?}");
    };
    let gate = owner.admission().gate();
    let expected = daemon::projection_gates::InvalidationIdentity::from(&identity);
    let grant = gate
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    assert!(
        gate.check_limits(&grant, &expected, &[("pending_count", LIMIT)])
            .is_ok(),
        "the gate keeps the manifest the running supervisor's bounds came from until it is stopped"
    );
    owner.stop_maintenance(&handle).await.unwrap();
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Current), "{outcome:?}");
    assert!(
        owner.maintenance().is_some(),
        "a supervisor restarts under the new bounds"
    );
    let grant = gate
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    assert!(
        gate.check_limits(&grant, &expected, &[("pending_count", LIMIT)])
            .is_err(),
        "the slice that starts the new supervisor installs the manifest its bounds came from"
    );
    owner.shutdown().await.unwrap();
}

/// A manifest that lowers `B_recovery_ms` alone hands the running supervisor back: its episode grant would otherwise keep the older, later deadline.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_manifest_that_lowers_the_recovery_bound_rotates_the_supervisor() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    let owner = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane())
        .with_roster(Arc::new(|| {
            vec![("project:a".to_owned(), ProjectScope::new(PROJECT).unwrap())]
        }));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    drive(&owner, 40, || published(&owner).len() == 1).await;
    assert!(owner.maintenance().is_some());

    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("B_recovery_ms", 500_000)],
        ),
        &campaign_json(&identity),
    );
    let outcome = owner.run_slice(&slice_budget());
    let SliceOutcome::RotateMaintenance(handle) = outcome else {
        panic!("a lowered recovery bound hands the supervisor back: {outcome:?}");
    };
    owner.stop_maintenance(&handle).await.unwrap();
    owner.shutdown().await.unwrap();
}

/// Holds the selected family's projection connection on another thread for `hold`, so anything reading the projection waits.
fn hold_projection<'scope>(
    scope: &'scope std::thread::Scope<'scope, '_>,
    reader: &'scope daemon::search_replacement::selection::SearchReader,
    held: &'scope std::sync::Barrier,
    hold: Duration,
) {
    scope.spawn(move || {
        reader
            .read(&budget(Duration::from_secs(30)), |_| {
                held.wait();
                std::thread::sleep(hold);
                Ok(())
            })
            .unwrap();
    });
}

/// A slice on an active record whose deadline is nearer than the slice bound ends by that deadline even while the projection connection is held.
#[test]
fn a_slice_ends_by_the_records_deadline_while_the_projection_is_held() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let ControlState::Current(current) = control(home) else {
        panic!("the rebuild reached Current");
    };
    let mut again = rebuild(home);
    again.selected_generation = current.staged_seed_digest.clone().unwrap();
    again.consumer.consumer_id = "search-lifecycle-again".to_owned();
    again.attempt_id = "rebuild-again".to_owned();
    again.deadline = now() + 2_500;
    owner.request(&again, now(), &slice_budget()).unwrap();

    let reader = owner.pin(&slice_budget()).unwrap();
    let held = std::sync::Barrier::new(2);
    let (waited, outcome) = std::thread::scope(|scope| {
        hold_projection(scope, &reader, &held, Duration::from_secs(6));
        held.wait();
        let started = Instant::now();
        let outcome = owner.run_slice(&slice_budget());
        (started.elapsed(), (outcome, now()))
    });
    let (outcome, ended) = outcome;
    assert!(
        waited < Duration::from_secs(4),
        "the slice ran {waited:?} on a record with 2.5 s left: {outcome:?}"
    );
    assert!(
        matches!(outcome, SliceOutcome::Blocked(_))
            || (matches!(outcome, SliceOutcome::Expired) && ended > again.deadline),
        "{outcome:?}"
    );
}

#[test]
fn a_cancelled_certificate_issuance_stops_waiting_for_a_held_projection() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let reader = owner.pin(&slice_budget()).unwrap();
    reader
        .completeness_certificate(&corpus.kernel, &slice_budget())
        .expect(
            "the current family certifies its inventory, so issuance reaches its projection read",
        );

    let issuance = budget(Duration::from_secs(30));
    let held = std::sync::Barrier::new(2);
    let (waited, certified) = std::thread::scope(|scope| {
        hold_projection(scope, &reader, &held, Duration::from_secs(4));
        held.wait();
        let cancel = issuance.clone();
        scope.spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            cancel.cancel();
        });
        let started = Instant::now();
        let certified = reader.completeness_certificate(&corpus.kernel, &issuance);
        (started.elapsed(), certified)
    });
    assert!(
        waited < Duration::from_secs(2),
        "issuance waited {waited:?} for a held connection after its budget was cancelled: {certified:?}"
    );
    assert!(
        matches!(
            certified,
            Err(BuildError::Projection(
                daemon::search_projection::SearchProjectionError::Store(
                    storage::StoreError::Deadline
                )
            ))
        ),
        "{certified:?}"
    );
}

/// A pin with a short budget returns within that budget while a slice holds the owner across a long projection read.
#[test]
fn a_pin_waits_for_the_owner_only_within_its_budget() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let reader = owner.pin(&slice_budget()).unwrap();
    let held = std::sync::Barrier::new(2);
    let (waited, pinned) = std::thread::scope(|scope| {
        hold_projection(scope, &reader, &held, Duration::from_secs(4));
        held.wait();
        // The slice takes `managed` and then waits for the held projection connection.
        scope.spawn(|| owner.run_slice(&slice_budget()));
        std::thread::sleep(Duration::from_millis(200));
        let started = Instant::now();
        let pinned = owner.pin(&budget(Duration::from_millis(300)));
        (started.elapsed(), pinned.map(|_| ()))
    });
    assert!(
        waited < Duration::from_secs(2),
        "the pin waited {waited:?} for the owner: {pinned:?}"
    );
    assert!(pinned.is_err(), "{pinned:?}");
}

/// A catch-up episode that applied batches is reported as such even when maintenance cannot start afterwards, so the loop reschedules without idling.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn catch_up_progress_is_reported_when_maintenance_cannot_start() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    let identity = identity(&kernel_incarnation_id(home));
    let without_backfill: Vec<ProjectionHook> = ProjectionHook::ALL
        .iter()
        .copied()
        .filter(|hook| *hook != ProjectionHook::EmbeddingBackfill)
        .collect();
    write_records(
        home,
        &manifest_json(&identity, &without_backfill),
        &campaign_json(&identity),
    );
    let owner = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane())
        .with_roster(Arc::new(|| {
            vec![("project:a".to_owned(), ProjectScope::new(PROJECT).unwrap())]
        }));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    corpus.publish("later", "later text");
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(&outcome, SliceOutcome::CaughtUp(report) if report.batches_applied >= 1 && report.end == EpisodeEnd::ReachedTarget),
        "{outcome:?}"
    );
    assert!(owner.maintenance().is_none(), "backfill is disabled");
    owner.shutdown().await.unwrap();
}

/// A slice on a record with 600 ms remaining returns a deadline block while a projection connection is held.
#[test]
fn a_slice_inside_the_deadline_margin_is_bounded_by_the_record_deadline() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let ControlState::Current(current) = control(home) else {
        panic!("the rebuild reached Current");
    };
    let mut again = rebuild(home);
    again.selected_generation = current.staged_seed_digest.clone().unwrap();
    again.consumer.consumer_id = "search-lifecycle-again".to_owned();
    again.attempt_id = "rebuild-again".to_owned();
    // Recorded outside the start margin, then waited into it: the slice starts with about 600 ms left.
    again.deadline = now() + 1_600;
    owner.request(&again, now(), &slice_budget()).unwrap();
    std::thread::sleep(Duration::from_millis(1_000));
    let remaining = again.deadline - now();
    assert!(
        remaining < 1_000,
        "the slice starts inside the margin with {remaining} ms left"
    );

    let reader = owner.pin(&slice_budget()).unwrap();
    let held = std::sync::Barrier::new(2);
    let (waited, outcome) = std::thread::scope(|scope| {
        hold_projection(scope, &reader, &held, Duration::from_secs(5));
        held.wait();
        let started = Instant::now();
        let outcome = owner.run_slice(&slice_budget());
        (started.elapsed(), (outcome, now()))
    });
    let (outcome, ended) = outcome;
    assert!(
        waited < Duration::from_secs(2),
        "the slice ran {waited:?} on a record with 600 ms left: {outcome:?}"
    );
    // A slowed run that starts past the deadline finds the renewable record expired; either way no work starts.
    assert!(
        matches!(&outcome, SliceOutcome::Blocked(reason) if reason.contains("deadline"))
            || (matches!(outcome, SliceOutcome::Expired) && ended > again.deadline),
        "{outcome:?}"
    );
}

/// A rebuild request records an `Explicit` admission entry.
#[test]
fn a_rebuild_request_is_admitted_as_an_explicit_action() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    let entries: Vec<EntryPoint> = owner
        .admission()
        .gate()
        .ledger()
        .iter()
        .filter(|entry| entry.hook == ProjectionHook::EmbeddingBootstrap && entry.verdict.is_ok())
        .map(|entry| entry.entry)
        .collect();
    assert!(
        entries.contains(&EntryPoint::Explicit),
        "the request's admission is recorded as explicit: {entries:?}"
    );
}

/// A request made after the admission records are gone is refused and closes the gate, even though an earlier slice installed evidence.
#[test]
fn a_request_without_current_records_is_refused_and_closes_admission() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let ControlState::Current(current) = control(home) else {
        panic!("the rebuild reached Current");
    };
    let mut again = rebuild(home);
    again.selected_generation = current.staged_seed_digest.clone().unwrap();
    again.consumer.consumer_id = "search-lifecycle-again".to_owned();
    again.attempt_id = "rebuild-again".to_owned();

    std::fs::remove_dir_all(home.join(ADMISSION_DIR)).unwrap();
    assert!(
        matches!(
            owner.request(&again, now(), &slice_budget()),
            Err(BuildError::Intent(_))
        ),
        "withdrawn records refuse the request"
    );
    assert!(
        matches!(control(home), ControlState::Current(done) if done.attempt_id == current.attempt_id),
        "nothing was recorded"
    );
    assert_eq!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload)
            .unwrap_err(),
        Denial::NoManifest
    );
}

/// A window whose rows were each created and invalidated inside it applies in one batch: two mutations per source row fit the mutation bound.
#[test]
fn a_window_of_rows_created_and_invalidated_within_it_catches_up() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[
                ("local_transaction_bytes", 131_200),
                ("catchup_lag_commits", 1_000),
            ],
        ),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));

    // Five created-and-invalidated rows produce 10 mutations against an eight-row batch.
    let objects: Vec<String> = (0..5)
        .map(|index| corpus.publish(&format!("brief-{index}"), "brief text"))
        .collect();
    for object in &objects {
        corpus.retire(object);
    }
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(&outcome, SliceOutcome::CaughtUp(report) if report.end == EpisodeEnd::ReachedTarget && report.acknowledged_through == corpus.tip()),
        "{outcome:?}"
    );
}

/// A window is never wider than the rows one batch admits, so a run of single-row commits beyond the batch capacity splits across windows and catches up.
#[test]
fn commit_pages_are_bounded_by_the_batch_row_capacity() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[
                ("local_transaction_bytes", 131_200),
                ("catchup_lag_commits", 1_000),
            ],
        ),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));

    // Nine rows against an eight-row batch.
    for index in 0..9 {
        corpus.publish(&format!("many-{index}"), "many text");
    }
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(&outcome, SliceOutcome::CaughtUp(report) if report.end == EpisodeEnd::ReachedTarget && report.acknowledged_through == corpus.tip() && report.batches_applied >= 2),
        "{outcome:?}"
    );
}

/// The evidence a slice installs and the bounds it runs under come from one manifest read: a manifest replaced mid-slice takes effect on the next slice.
#[test]
fn a_slice_installs_the_manifest_it_derived_its_bounds_from() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let identity = identity(&kernel_incarnation_id(home));
    // The slice pauses after it has read the records and before it refreshes admission.
    let (reached_tx, reached) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let release_rx = std::sync::Mutex::new(release_rx);
    let paused = std::sync::atomic::AtomicBool::new(false);
    owner.tap_slice_events_for_test(move |event| {
        if matches!(event, SliceEvent::Prepared { .. })
            && !paused.swap(true, std::sync::atomic::Ordering::SeqCst)
        {
            let _ = reached_tx.send(());
            let _ = release_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10));
        }
    });
    let outcome = std::thread::scope(|scope| {
        let slice = scope.spawn(|| owner.run_slice(&slice_budget()));
        reached
            .recv_timeout(PAUSE_WAIT)
            .expect("the slice read the records");
        write_records(
            home,
            &manifest_json_with(
                &identity,
                &ProjectionHook::ALL,
                &[("catchup_batch_source_bytes", 1_024)],
            ),
            &campaign_json(&identity),
        );
        release.send(()).expect("the paused slice is waiting");
        slice.join().unwrap()
    });
    assert!(matches!(outcome, SliceOutcome::Current), "{outcome:?}");
    let gate = owner.admission().gate();
    let grant = gate
        .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Dispatch)
        .unwrap();
    let expected = daemon::projection_gates::InvalidationIdentity::from(&identity);
    assert!(
        gate.check_limits(&grant, &expected, &[("catchup_batch_source_bytes", LIMIT)])
            .is_ok(),
        "the slice installed the manifest it read at its start"
    );
    let _ = owner.run_slice(&slice_budget());
    let grant = gate
        .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Dispatch)
        .unwrap();
    assert!(
        gate.check_limits(&grant, &expected, &[("catchup_batch_source_bytes", LIMIT)])
            .is_err(),
        "the next slice installs the replaced manifest"
    );
}

/// A rebuild over a family that trails the target by more commit pages than a window has source pages still retires the old consumer and completes.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn retirement_verifies_a_long_commit_span_page_by_page() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let first = owner_with_many_windows(home, &corpus, 0);
    first.shutdown().await.unwrap();
    drop(first);

    drop(corpus);
    let corpus = Corpus::open(home);
    let owner = owner(home, &corpus.kernel);
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    // The dead hold cannot extend, so the family trails the target commits until the rebuild below.
    for index in 0..50 {
        corpus.publish(&format!("trail-{index}"), "trail text");
    }
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    let ControlState::Current(current) = control(home) else {
        panic!("the first rebuild reached Current");
    };
    let mut again = rebuild(home);
    again.selected_generation = current.staged_seed_digest.clone().unwrap();
    again.consumer.consumer_id = "search-lifecycle-again".to_owned();
    again.attempt_id = "rebuild-again".to_owned();
    owner.request(&again, now(), &slice_budget()).unwrap();
    let slices = drive(&owner, 20, || {
        matches!(control(home), ControlState::Current(done) if done.attempt_id == "rebuild-again")
    })
    .await;
    assert!(slices < 20, "the second rebuild reached Current");
    owner.shutdown().await.unwrap();
}

/// A request made after a manifest reload disabled its hook is refused, even though the previous slice's evidence admitted it.
#[test]
fn a_request_is_judged_on_the_records_it_reads_not_on_cached_evidence() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let ControlState::Current(current) = control(home) else {
        panic!("the rebuild reached Current");
    };
    let identity = identity(&kernel_incarnation_id(home));
    let without_bootstrap: Vec<ProjectionHook> = ProjectionHook::ALL
        .iter()
        .copied()
        .filter(|hook| *hook != ProjectionHook::EmbeddingBootstrap)
        .collect();
    write_records(
        home,
        &manifest_json(&identity, &without_bootstrap),
        &campaign_json(&identity),
    );
    let mut again = rebuild(home);
    again.selected_generation = current.staged_seed_digest.clone().unwrap();
    again.consumer.consumer_id = "search-lifecycle-again".to_owned();
    again.attempt_id = "rebuild-again".to_owned();
    assert!(
        matches!(
            owner.request(&again, now(), &slice_budget()),
            Err(BuildError::Intent(_))
        ),
        "a disabled hook refuses the request"
    );
    assert!(
        matches!(control(home), ControlState::Current(done) if done.attempt_id == current.attempt_id),
        "nothing was recorded"
    );
}

/// Builds a Current family for `PROJECT` whose lone supervisor holds a native call the test controls.
fn owner_with_held_maintenance(
    home: &Path,
    corpus: &Corpus,
    engine: &Arc<TestEngine>,
) -> SearchLifecycleOwner {
    use support::embedding_fixtures::PROJECT;
    corpus.publish("held-row", "held text");
    records(home);
    let scope = ProjectScope::new(PROJECT).unwrap();
    let owner = SearchLifecycleOwner::for_home(
        home,
        Arc::clone(&corpus.kernel),
        component(engine, LocalEmbeddingsLimits::default()),
    )
    .with_roster(Arc::new(move || {
        vec![("project:a".to_owned(), scope.clone())]
    }));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Current), "{outcome:?}");
    let started = Instant::now();
    while engine.calls() == 0 {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the supervisor submits the row"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    owner
}

/// Runs `disable` on its own thread and reports its events; the thread ends when the disable returns.
fn disable_on_a_thread(
    owner: &Arc<SearchLifecycleOwner>,
    budget: EvalBudget,
) -> (
    std::thread::JoinHandle<Result<(), BuildError>>,
    std::sync::mpsc::Receiver<DisableEvent>,
) {
    let (events, received) = std::sync::mpsc::channel();
    let owner = Arc::clone(owner);
    let thread = std::thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(owner.disable(&budget, &mut |event| {
                let _ = events.send(event);
            }))
    });
    (thread, received)
}

/// A shutdown that overlaps a disable waits for it within the drain grace and reports the disable unresolved otherwise; a resolved disable lets a later shutdown complete.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn shutdown_waits_for_an_in_flight_disable() {
    use daemon::search_lifecycle_owner::ShutdownUnresolved;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let engine = TestEngine::new();
    let held = engine.block_calls();
    let _release_on_unwind = support::embedding_fixtures::GateGuard(Arc::clone(&held));
    let owner = Arc::new(owner_with_held_maintenance(home, &corpus, &engine));
    owner.set_drain_grace_for_test(Duration::from_millis(300));

    // The disable joins the supervisor, whose native call is held, so it stays in reconciliation.
    let (disabling, events) = disable_on_a_thread(&owner, slice_budget());
    let started = Instant::now();
    loop {
        let event = events
            .recv_timeout(Duration::from_secs(10))
            .expect("the disable reaches its drain");
        if event == DisableEvent::DrainStarted {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    let outcome = owner.shutdown().await;
    assert!(
        matches!(outcome, Err(ShutdownUnresolved::Disabling)),
        "a disable still reconciling is not a resolved shutdown: {outcome:?}"
    );
    TestEngine::release(&held);
    let _ = disabling.join().unwrap();
    owner.shutdown().await.unwrap();
    assert!(matches!(control(home), ControlState::Disabled(_)));
}

/// A shutdown that waits for a disable and then drains the supervisor it hands back spends one drain grace in total.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn shutdown_spends_one_grace_across_the_disable_wait_and_the_drain() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let engine = TestEngine::new();
    let held = engine.block_calls();
    let _release_on_unwind = support::embedding_fixtures::GateGuard(Arc::clone(&held));
    let owner = Arc::new(owner_with_held_maintenance(home, &corpus, &engine));
    owner.set_drain_grace_for_test(Duration::from_millis(1_500));

    // The disable's own budget ends after 800 ms, so it hands the manager back while the native call is still held.
    let (disabling, events) = disable_on_a_thread(&owner, budget(Duration::from_millis(800)));
    loop {
        let event = events
            .recv_timeout(Duration::from_secs(10))
            .expect("the disable reaches its drain");
        if event == DisableEvent::DrainStarted {
            break;
        }
    }
    let started = Instant::now();
    let outcome = owner.shutdown().await;
    let waited = started.elapsed();
    TestEngine::release(&held);
    let _ = disabling.join().unwrap();
    let _ = owner.shutdown().await;
    assert!(
        matches!(
            outcome,
            Err(daemon::search_lifecycle_owner::ShutdownUnresolved::Drain(_))
        ),
        "the handed-back supervisor is drained and its held call outlives the grace: {outcome:?}"
    );
    assert!(
        waited < Duration::from_millis(1_900),
        "shutdown waited {waited:?} against a 1.5 s grace"
    );
}

/// An active record that expires after selection keeps the evidence a cleanup needs, so a disable that follows reconciles the selected family.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_expired_record_keeps_the_evidence_a_disable_needs() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    // Four seconds leaves construction three past the start margin under a loaded test run; the record still expires before the next slice.
    let mut short = rebuild(home);
    short.deadline = now() + 4_000;
    owner.request(&short, now(), &slice_budget()).unwrap();
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Advanced(RecoveryProgress::Selected)
    ));
    tokio::time::sleep(Duration::from_millis(4_100)).await;
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Expired), "{outcome:?}");
    owner
        .disable(&slice_budget(), &mut |_| {})
        .await
        .expect("the records still approve the cleanup");
    assert!(matches!(control(home), ControlState::Disabled(_)));
}

/// A refresh that returns inside the deadline margin starts no recovery work and consumes no episode.
#[test]
fn a_refresh_that_ends_inside_the_margin_starts_no_recovery() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let ControlState::Current(current) = control(home) else {
        panic!("the rebuild reached Current");
    };
    let mut again = rebuild(home);
    again.selected_generation = current.staged_seed_digest.clone().unwrap();
    again.consumer.consumer_id = "search-lifecycle-again".to_owned();
    again.attempt_id = "rebuild-again".to_owned();
    again.deadline = now() + 2_500;
    owner.request(&again, now(), &slice_budget()).unwrap();

    let reader = owner.pin(&slice_budget()).unwrap();
    let held = std::sync::Barrier::new(2);
    let (outcome, ended) = std::thread::scope(|scope| {
        hold_projection(scope, &reader, &held, Duration::from_millis(1_800));
        held.wait();
        (owner.run_slice(&slice_budget()), now())
    });
    // A slowed run that starts past the deadline finds the renewable record expired; either way no episode starts.
    assert!(
        matches!(&outcome, SliceOutcome::Blocked(reason) if reason == "the record's deadline has passed")
            || (matches!(outcome, SliceOutcome::Expired) && ended > again.deadline),
        "{outcome:?}"
    );
    let ControlState::Intent(intent) = control(home) else {
        panic!("the record stays active");
    };
    assert_eq!(
        intent.episodes.consumed, 0,
        "no episode starts inside the margin"
    );
}

/// A reload that lowers the drain grace and forces a rotation is the grace the next drain uses once the records are gone, even when the first drain did not resolve.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_drain_bound_read_on_the_rotation_path_is_retained() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("held-row", "held text");
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("physical_drain_ms", 60_000)],
        ),
        &campaign_json(&identity),
    );
    let engine = TestEngine::new();
    let held = engine.block_calls();
    let _release_on_unwind = support::embedding_fixtures::GateGuard(Arc::clone(&held));
    let scope = ProjectScope::new(PROJECT).unwrap();
    let owner = SearchLifecycleOwner::for_home(
        home,
        Arc::clone(&corpus.kernel),
        component(&engine, LocalEmbeddingsLimits::default()),
    )
    .with_roster(Arc::new(move || {
        vec![("project:a".to_owned(), scope.clone())]
    }));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Current), "{outcome:?}");
    let started = Instant::now();
    while engine.calls() == 0 {
        assert!(started.elapsed() < Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    // The reload lowers the grace and changes the coverage bounds, so the slice hands the supervisor back before it prepares.
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("physical_drain_ms", 500), ("export_page_rows", 2)],
        ),
        &campaign_json(&identity),
    );
    let SliceOutcome::RotateMaintenance(handle) = owner.run_slice(&slice_budget()) else {
        panic!("changed bounds hand the supervisor back");
    };
    assert!(owner.stop_maintenance(&handle).await.is_err());
    std::fs::remove_dir_all(home.join(ADMISSION_DIR)).unwrap();
    let SliceOutcome::RotateMaintenance(handle) = owner.run_slice(&slice_budget()) else {
        panic!("refused records hand the supervisor back");
    };
    let started = Instant::now();
    let stopped = owner.stop_maintenance(&handle).await;
    let waited = started.elapsed();
    TestEngine::release(&held);
    let _ = owner.shutdown().await;
    assert!(stopped.is_err(), "{stopped:?}");
    assert!(
        waited < Duration::from_secs(2),
        "the drain waited {waited:?} against the reloaded 500 ms grace"
    );
}

/// A partial reload whose manifest names another identity than the campaign is not an approved grace: a stop keeps the grace the last applicable records approved.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_partial_reload_does_not_change_the_drain_grace() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("held-row", "held text");
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("physical_drain_ms", 60_000)],
        ),
        &campaign_json(&identity),
    );
    let engine = TestEngine::new();
    let held = engine.block_calls();
    let _release_on_unwind = support::embedding_fixtures::GateGuard(Arc::clone(&held));
    let scope = ProjectScope::new(PROJECT).unwrap();
    let owner = SearchLifecycleOwner::for_home(
        home,
        Arc::clone(&corpus.kernel),
        component(&engine, LocalEmbeddingsLimits::default()),
    )
    .with_roster(Arc::new(move || {
        vec![("project:a".to_owned(), scope.clone())]
    }));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Current), "{outcome:?}");
    let started = Instant::now();
    while engine.calls() == 0 {
        assert!(started.elapsed() < Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    // Only the manifest is reloaded: it names a new protocol version, which the campaign does not, and a much shorter grace.
    let mut renewed = identity.clone();
    renewed.limit_manifest_protocol_version = "limits.v2".to_owned();
    write_records(
        home,
        &manifest_json_with(
            &renewed,
            &ProjectionHook::ALL,
            &[("physical_drain_ms", 500)],
        ),
        &campaign_json(&identity),
    );
    let SliceOutcome::RotateMaintenance(handle) = owner.run_slice(&slice_budget()) else {
        panic!("a changed identity hands the supervisor back");
    };
    let stop = owner.stop_maintenance(&handle);
    let stopped = tokio::time::timeout(Duration::from_secs(3), stop).await;
    TestEngine::release(&held);
    let _ = owner.shutdown().await;
    assert!(
        stopped.is_err(),
        "the stop took the unapproved 500 ms rather than the approved minute: {stopped:?}"
    );
}

/// Stopping a supervisor after the admission records disappear waits the grace the last readable manifest approved, not the scheduler's idle delay.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_drain_after_the_records_vanish_keeps_the_approved_grace() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("held-row", "held text");
    records(home);
    let engine = TestEngine::new();
    let held = engine.block_calls();
    let _release_on_unwind = support::embedding_fixtures::GateGuard(Arc::clone(&held));
    let scope = ProjectScope::new(PROJECT).unwrap();
    let owner = SearchLifecycleOwner::for_home(
        home,
        Arc::clone(&corpus.kernel),
        component(&engine, LocalEmbeddingsLimits::default()),
    )
    .with_roster(Arc::new(move || {
        vec![("project:a".to_owned(), scope.clone())]
    }));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Current), "{outcome:?}");
    let started = Instant::now();
    while engine.calls() == 0 {
        assert!(started.elapsed() < Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    // A reload approves a short drain grace, one slice reads it, then the records vanish.
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("physical_drain_ms", 500)],
        ),
        &campaign_json(&identity),
    );
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Current), "{outcome:?}");
    std::fs::remove_dir_all(home.join(ADMISSION_DIR)).unwrap();
    let SliceOutcome::RotateMaintenance(handle) = owner.run_slice(&slice_budget()) else {
        panic!("refused records hand the supervisor back");
    };
    let started = Instant::now();
    let stopped = owner.stop_maintenance(&handle).await;
    let waited = started.elapsed();
    TestEngine::release(&held);
    let _ = owner.shutdown().await;
    assert!(
        stopped.is_err(),
        "the held call outlives the grace: {stopped:?}"
    );
    assert!(
        waited < Duration::from_secs(2),
        "the drain waited {waited:?} against a 500 ms grace"
    );
}

/// Cancelling the loop while it drains a handed-back supervisor leaves that drain to the owner's shutdown, so the two together spend one grace.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_cancelled_loop_leaves_the_drain_to_shutdown() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let engine = TestEngine::new();
    let held = engine.block_calls();
    let _release_on_unwind = support::embedding_fixtures::GateGuard(Arc::clone(&held));
    let roster = Arc::new(std::sync::Mutex::new(vec![(
        "project:a".to_owned(),
        ProjectScope::new(support::embedding_fixtures::PROJECT).unwrap(),
    )]));
    corpus.publish("held-row", "held text");
    records(home);
    let owner = {
        let roster = Arc::clone(&roster);
        Arc::new(
            SearchLifecycleOwner::for_home(
                home,
                Arc::clone(&corpus.kernel),
                component(&engine, LocalEmbeddingsLimits::default()),
            )
            .with_roster(Arc::new(move || roster.lock().unwrap().clone())),
        )
    };
    owner.set_drain_grace_for_test(Duration::from_millis(1_500));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    let started = Instant::now();
    while engine.calls() == 0 {
        assert!(started.elapsed() < Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // An emptied roster makes the next slice hand the supervisor back, and the loop begins draining it.
    roster.lock().unwrap().clear();
    let (draining, drain_started) = std::sync::mpsc::channel();
    owner.tap_slice_events_for_test(move |event| {
        if let SliceEvent::Draining(grace) = event {
            let _ = draining.send(*grace);
        }
    });
    let cancel = tokio_util::sync::CancellationToken::new();
    let loop_task = tokio::spawn(daemon::search_lifecycle_owner::run_slices(
        Arc::clone(&owner),
        cancel.clone(),
    ));
    let grace =
        tokio::task::spawn_blocking(move || drain_started.recv_timeout(Duration::from_secs(10)))
            .await
            .unwrap()
            .expect("the loop begins draining the handed-back supervisor");
    assert_eq!(grace, Duration::from_millis(1_500));
    let cancelled = Instant::now();
    cancel.cancel();
    tokio::time::timeout(Duration::from_millis(500), loop_task)
        .await
        .expect("a cancelled loop leaves the drain rather than finishing it")
        .unwrap();
    let shut = owner.shutdown().await;
    let waited = cancelled.elapsed();
    TestEngine::release(&held);
    let _ = owner.shutdown().await;
    assert!(shut.is_err(), "the held call outlives the grace: {shut:?}");
    assert!(
        waited < Duration::from_millis(2_200),
        "cancellation and shutdown spent {waited:?} against a 1.5 s grace"
    );
}

/// A request made after a reload changed the projection identity, before any slice rotated the selection, is judged under the new identity rather than denied on the old family's evidence.
#[test]
fn a_request_after_an_identity_change_is_judged_under_the_new_identity() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    let ControlState::Current(current) = control(home) else {
        panic!("the first rebuild reached Current");
    };

    // The reload ships a new protocol version, which is part of the identity; the open family is foreign under it.
    let mut renewed = identity(&kernel_incarnation_id(home));
    renewed.limit_manifest_protocol_version = "limits.v2".to_owned();
    write_records(
        home,
        &manifest_json(&renewed, &ProjectionHook::ALL),
        &campaign_json(&renewed),
    );
    let mut request = rebuild(home);
    request.selected_generation = current.staged_seed_digest.clone().unwrap();
    request.consumer.consumer_id = "search-lifecycle-again".to_owned();
    request.attempt_id = "rebuild-under-limits-v2".to_owned();
    let outcome = owner.request(&request, now(), &slice_budget());
    assert!(outcome.is_ok(), "{outcome:?}");
}

/// A request that finds the manager held by a running slice waits only as long as its own budget allows.
#[test]
fn a_request_waiting_for_a_running_slice_ends_with_its_budget() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    // The slice pauses after preparing, holding the manager, until the test releases it.
    let (reached_tx, reached) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let release_rx = std::sync::Mutex::new(release_rx);
    owner.tap_slice_events_for_test(move |event| {
        if matches!(event, SliceEvent::Prepared { .. }) {
            let _ = reached_tx.send(());
            let _ = release_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10));
        }
    });
    let outcome = std::thread::scope(|scope| {
        let slice = scope.spawn(|| owner.run_slice(&slice_budget()));
        reached
            .recv_timeout(Duration::from_secs(10))
            .expect("the slice reaches its pause");
        let started = Instant::now();
        let outcome = owner.request(&rebuild(home), now(), &budget(Duration::from_millis(200)));
        let waited = started.elapsed();
        release.send(()).unwrap();
        let _ = slice.join().unwrap();
        (outcome, waited)
    });
    assert!(
        matches!(outcome.0, Err(BuildError::Expired)),
        "{:?}",
        outcome.0
    );
    assert!(
        outcome.1 < Duration::from_secs(2),
        "the request waited {:?} on a 200 ms budget",
        outcome.1
    );
}

/// A slice that finds the manager held waits only as long as its own budget allows, so a cancelled slice returns without waiting for the holder.
#[test]
fn a_slice_waiting_for_the_manager_ends_with_its_budget() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    // A request pauses at its preflight tap while holding the manager, until the test releases it.
    let (reached_tx, reached) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let release_rx = std::sync::Mutex::new(release_rx);
    owner.tap_slice_events_for_test(move |event| {
        if matches!(event, SliceEvent::Prepared { .. }) {
            let _ = reached_tx.send(());
            let _ = release_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10));
        }
    });
    let outcome = std::thread::scope(|scope| {
        let holder = scope.spawn(|| owner.run_slice(&slice_budget()));
        reached
            .recv_timeout(Duration::from_secs(10))
            .expect("the first slice reaches its pause");
        let short = budget(Duration::from_millis(200));
        short.cancel();
        let started = Instant::now();
        let outcome = owner.run_slice(&short);
        let waited = started.elapsed();
        release.send(()).unwrap();
        let _ = holder.join().unwrap();
        (outcome, waited)
    });
    assert!(
        matches!(outcome.0, SliceOutcome::Blocked(_)),
        "{:?}",
        outcome.0
    );
    assert!(
        outcome.1 < Duration::from_secs(2),
        "the cancelled slice waited {:?} for the manager",
        outcome.1
    );
}

/// A disable that finds the manager held waits only as long as its own budget allows.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_disable_waiting_for_the_manager_ends_with_its_budget() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = Arc::new(owner(home, &corpus.kernel));
    // A slice pauses at its preparation tap while holding the manager, until the test releases it.
    let (reached_tx, reached) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let release_rx = std::sync::Mutex::new(release_rx);
    owner.tap_slice_events_for_test(move |event| {
        if matches!(event, SliceEvent::Prepared { .. }) {
            let _ = reached_tx.send(());
            let _ = release_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10));
        }
    });
    let holder = {
        let owner = Arc::clone(&owner);
        std::thread::spawn(move || owner.run_slice(&slice_budget()))
    };
    tokio::task::spawn_blocking(move || reached.recv_timeout(Duration::from_secs(10)))
        .await
        .unwrap()
        .expect("the slice reaches its pause");
    let started = Instant::now();
    let outcome = owner
        .disable(&budget(Duration::from_millis(200)), &mut |_| {})
        .await;
    let waited = started.elapsed();
    release.send(()).unwrap();
    let _ = holder.join().unwrap();
    assert!(matches!(outcome, Err(BuildError::Expired)), "{outcome:?}");
    assert!(
        waited < Duration::from_secs(2),
        "the disable waited {waited:?} on a 200 ms budget"
    );
}

/// A scheduled slice, whose budget carries no deadline of its own, waits for a held manager no longer than the manifest's slice bound.
#[test]
fn a_scheduled_slice_waits_for_the_manager_within_the_slice_bound() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("supervisor_slice_ms", 300)],
        ),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    let (reached_tx, reached) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let release_rx = std::sync::Mutex::new(release_rx);
    owner.tap_slice_events_for_test(move |event| {
        if matches!(event, SliceEvent::Prepared { .. }) {
            let _ = reached_tx.send(());
            let _ = release_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10));
        }
    });
    let outcome = std::thread::scope(|scope| {
        let holder = scope.spawn(|| owner.run_slice(&slice_budget()));
        reached
            .recv_timeout(Duration::from_secs(10))
            .expect("the first slice reaches its pause");
        let scheduled = EvalBudget::new(None, Arc::new(std::sync::atomic::AtomicBool::new(false)));
        let started = Instant::now();
        let outcome = owner.run_slice(&scheduled);
        let waited = started.elapsed();
        release.send(()).unwrap();
        let _ = holder.join().unwrap();
        (outcome, waited)
    });
    assert!(
        matches!(outcome.0, SliceOutcome::Blocked(_)),
        "{:?}",
        outcome.0
    );
    assert!(
        outcome.1 < Duration::from_secs(2),
        "the scheduled slice waited {:?} against a 300 ms slice bound",
        outcome.1
    );
}

/// The slice bound runs from the slice's start: the deadline fixed before the wait for a held manager is the one the work runs under, and a reload during the wait cannot move it later.
#[test]
fn the_slice_bound_covers_the_wait_for_the_manager_and_the_work() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("supervisor_slice_ms", 1_000)],
        ),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    // The first slice pauses at its preparation tap, holding the manager, until the second slice has fixed its deadline and the test releases it; the tap reports each slice's pre-lock and prepared deadlines.
    let (events_tx, events) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let release_rx = std::sync::Mutex::new(release_rx);
    let paused = std::sync::atomic::AtomicBool::new(false);
    owner.tap_slice_events_for_test(move |event| match event {
        SliceEvent::Waiting { deadline } => {
            let _ = events_tx.send(("waiting", *deadline));
        }
        SliceEvent::Prepared { deadline } => {
            let _ = events_tx.send(("prepared", *deadline));
            if !paused.swap(true, std::sync::atomic::Ordering::SeqCst) {
                let _ = release_rx
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(10));
            }
        }
        _ => {}
    });
    let next = |label: &str| loop {
        let (kind, deadline) = events
            .recv_timeout(Duration::from_secs(10))
            .expect("a slice event");
        if kind == label {
            return deadline.expect("a slice budget carries a deadline");
        }
    };
    std::thread::scope(|scope| {
        let holder = scope.spawn(|| owner.run_slice(&slice_budget()));
        next("waiting");
        next("prepared");
        let second = scope.spawn(|| owner.run_slice(&slice_budget()));
        let fixed = next("waiting");
        // A reload raising the bound while the second slice waits does not extend the deadline it fixed.
        write_records(
            home,
            &manifest_json_with(
                &identity,
                &ProjectionHook::ALL,
                &[("supervisor_slice_ms", 5_000)],
            ),
            &campaign_json(&identity),
        );
        std::thread::sleep(Duration::from_millis(300));
        release.send(()).unwrap();
        let prepared = next("prepared");
        let _ = holder.join().unwrap();
        let _ = second.join().unwrap();
        assert!(
            prepared <= fixed,
            "the prepared deadline moved {:?} past the one fixed before the wait",
            prepared.saturating_duration_since(fixed)
        );
    });
}

/// An operation whose budget is already over gets no manager even when it is free: a cancelled disable disables nothing.
#[tokio::test]
async fn an_expired_disable_does_not_take_a_free_manager() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    let expired = slice_budget();
    expired.cancel();
    let outcome = owner.disable(&expired, &mut |_| {}).await;
    assert!(matches!(outcome, Err(BuildError::Expired)), "{outcome:?}");
    assert!(
        !matches!(control(home), ControlState::Disabled(_)),
        "an expired disable persisted a stop"
    );
}

/// Disabling an owner with no family after its admission records are gone persists the stop and completes: there is no cleanup that would need the manifest's bounds.
#[tokio::test]
async fn a_disable_with_no_family_completes_without_admission_records() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    std::fs::remove_dir_all(home.join(ADMISSION_DIR)).unwrap();
    let outcome = owner.disable(&slice_budget(), &mut |_| {}).await;
    assert!(outcome.is_ok(), "{outcome:?}");
    assert!(matches!(control(home), ControlState::Disabled(_)));
}

/// A rebuild requested before any scheduled slice has run is judged on the records just read, not on the gate's initial closed state; a manifest no slice could prepare under is refused and records nothing.
#[test]
fn a_request_before_the_first_slice_is_judged_on_the_records() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    // Nine rows bound a replacement but not the coverage report a slice would read, so no slice could prepare under this manifest.
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("local_transaction_rows", 9)],
        ),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    let outcome = owner.request(&rebuild(home), now(), &slice_budget());
    assert!(
        matches!(outcome, Err(BuildError::Invalid(_))),
        "{outcome:?}"
    );
    assert!(matches!(control(home), ControlState::Absent));

    records(home);
    let outcome = owner.request(&rebuild(home), now(), &slice_budget());
    assert!(outcome.is_ok(), "{outcome:?}");
}

/// A request refused because the reloaded manifest cannot bound a slice closes admission on that manifest: the earlier grants are cancelled and readers are refused, while the lifecycle record is unchanged.
#[test]
fn a_request_refused_on_the_manifest_closes_admission() {
    // Nine rows or one row bound no coverage report; a zero slice bound runs no slice at all; a hundred thousand transaction bytes cannot bound the Current family's own replacement.
    for (name, value) in [
        ("local_transaction_rows", 9),
        ("local_transaction_rows", 1),
        ("supervisor_slice_ms", 0),
        ("local_transaction_bytes", 100_000),
    ] {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let corpus = Corpus::open(home);
        corpus.seed();
        records(home);
        let owner = owner(home, &corpus.kernel);
        let _ = owner.run_slice(&slice_budget());
        owner
            .request(&rebuild(home), now(), &slice_budget())
            .unwrap();
        for _ in 0..2 {
            let _ = owner.run_slice(&slice_budget());
        }
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Current
        ));
        let grant = owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap();
        let ControlState::Current(current) = control(home) else {
            panic!("the rebuild reached Current");
        };

        let identity = identity(&kernel_incarnation_id(home));
        write_records(
            home,
            &manifest_json_with(&identity, &ProjectionHook::ALL, &[(name, value)]),
            &campaign_json(&identity),
        );
        let mut again = rebuild(home);
        again.selected_generation = current.staged_seed_digest.clone().unwrap();
        again.consumer.consumer_id = "search-lifecycle-again".to_owned();
        again.attempt_id = "rebuild-again".to_owned();
        let outcome = owner.request(&again, now(), &slice_budget());
        assert!(
            matches!(outcome, Err(BuildError::Invalid(_))),
            "{name}={value}: {outcome:?}"
        );
        assert!(
            grant.invalidated.is_cancelled(),
            "{name}={value}: a manifest no slice could prepare under cancels the earlier grants"
        );
        let pinned = owner.pin(&slice_budget());
        assert!(
            pinned.is_err(),
            "{name}={value}: a closed gate admits no reader: {:?}",
            pinned.err()
        );
        assert!(
            matches!(control(home), ControlState::Current(done) if done.attempt_id == current.attempt_id),
            "{name}={value}"
        );
    }
}

/// A request refused for its own sizing, with no change to the records, leaves the healthy family's admission as it is.
#[test]
fn a_request_refused_for_its_own_sizing_leaves_admission_open() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    // Three retry attempts afford one attempt per episode for an allowance of three, and none for four.
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("retry_attempts", 3)]),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    let grant = owner
        .admission()
        .gate()
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    let ControlState::Current(current) = control(home) else {
        panic!("the rebuild reached Current");
    };

    let mut oversized = rebuild(home);
    oversized.allowance = 4;
    oversized.selected_generation = current.staged_seed_digest.clone().unwrap();
    oversized.consumer.consumer_id = "search-lifecycle-again".to_owned();
    oversized.attempt_id = "rebuild-again".to_owned();
    let outcome = owner.request(&oversized, now(), &slice_budget());
    assert!(
        matches!(outcome, Err(BuildError::Invalid(_))),
        "{outcome:?}"
    );
    assert!(
        !grant.invalidated.is_cancelled(),
        "a request's own sizing refusal cancels no grant"
    );
    assert!(owner.pin(&slice_budget()).is_ok());
    assert!(
        matches!(control(home), ControlState::Current(done) if done.attempt_id == current.attempt_id)
    );
}

/// A reload that no longer bounds the Current family's own operation revokes its grants but still admits a replacement that fits the reduced limits.
#[test]
fn a_replacement_that_fits_reduced_limits_is_recorded_when_the_current_operation_no_longer_does() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    let grant = owner
        .admission()
        .gate()
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    let ControlState::Current(current) = control(home) else {
        panic!("the rebuild reached Current");
    };

    // Two retry attempts afford no checkpoint attempt per episode for the family's allowance of three, and one for an allowance of two.
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("retry_attempts", 2)]),
        &campaign_json(&identity),
    );
    let mut smaller = rebuild(home);
    smaller.allowance = 2;
    smaller.selected_generation = current.staged_seed_digest.clone().unwrap();
    smaller.consumer.consumer_id = "search-lifecycle-again".to_owned();
    smaller.attempt_id = "rebuild-again".to_owned();
    // A replacement that fits the limits but asks for a deadline past its transition's bound is refused, and the family whose operation no longer fits is left with admission closed, as its next slice would leave it.
    let mut too_long = smaller.clone();
    too_long.deadline = now() + 2 * i64::try_from(LIMIT).unwrap();
    let outcome = owner.request(&too_long, now(), &slice_budget());
    assert!(
        matches!(outcome, Err(BuildError::Invalid(_))),
        "{outcome:?}"
    );
    assert!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .is_err(),
        "no fresh grant while the recorded operation does not fit"
    );
    assert!(owner.pin(&slice_budget()).is_err());
    assert!(
        matches!(control(home), ControlState::Current(done) if done.attempt_id == current.attempt_id)
    );

    let outcome = owner.request(&smaller, now(), &slice_budget());
    assert!(outcome.is_ok(), "{outcome:?}");
    assert!(
        grant.invalidated.is_cancelled(),
        "the family's own operation no longer fits, so its grants are revoked"
    );
    assert!(
        matches!(control(home), ControlState::Intent(intent) if intent.attempt_id == "rebuild-again")
    );
}

/// A request refused for its own sizing still installs the records it read: a hook the reload withdrew loses its grant.
#[test]
fn a_refused_request_still_installs_the_records_it_read() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("retry_attempts", 3)]),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    let backfill = owner
        .admission()
        .gate()
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    let ControlState::Current(current) = control(home) else {
        panic!("the rebuild reached Current");
    };

    // The reload withdraws the backfill hook and still bounds the family; the request's allowance of four exceeds what three retry attempts afford.
    let without_backfill: Vec<ProjectionHook> = ProjectionHook::ALL
        .iter()
        .copied()
        .filter(|hook| *hook != ProjectionHook::EmbeddingBackfill)
        .collect();
    write_records(
        home,
        &manifest_json_with(&identity, &without_backfill, &[("retry_attempts", 3)]),
        &campaign_json(&identity),
    );
    let mut oversized = rebuild(home);
    oversized.allowance = 4;
    oversized.selected_generation = current.staged_seed_digest.clone().unwrap();
    oversized.consumer.consumer_id = "search-lifecycle-again".to_owned();
    oversized.attempt_id = "rebuild-again".to_owned();
    let outcome = owner.request(&oversized, now(), &slice_budget());
    assert!(
        matches!(outcome, Err(BuildError::Invalid(_))),
        "{outcome:?}"
    );
    assert!(
        backfill.invalidated.is_cancelled(),
        "the withdrawn hook's grant is cancelled by the records the request read"
    );
    assert!(
        matches!(control(home), ControlState::Current(done) if done.attempt_id == current.attempt_id)
    );
}

/// A request naming another kernel is refused only after the records are installed: a reload that withdrew a hook cancels the running grant through that request too, rather than waiting for the next scheduled slice.
#[test]
fn a_foreign_kernel_request_still_installs_the_reloaded_records() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[]),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    let backfill = owner
        .admission()
        .gate()
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();
    let without_backfill: Vec<ProjectionHook> = ProjectionHook::ALL
        .iter()
        .copied()
        .filter(|hook| *hook != ProjectionHook::EmbeddingBackfill)
        .collect();
    write_records(
        home,
        &manifest_json_with(&identity, &without_backfill, &[]),
        &campaign_json(&identity),
    );
    let mut foreign = rebuild(home);
    foreign.kernel_incarnation_id = "another-kernel".to_owned();
    let outcome = owner.request(&foreign, now(), &slice_budget());
    assert!(
        matches!(&outcome, Err(BuildError::Invalid(reason)) if reason.contains("another kernel incarnation")),
        "{outcome:?}"
    );
    assert!(
        backfill.invalidated.is_cancelled(),
        "the withdrawn hook's grant is cancelled by the records the refused request read"
    );
    assert!(matches!(control(home), ControlState::Absent));
}

/// A request for another kernel installs the reloaded records but does not reopen admission over a recorded operation those records can no longer bound: the gate a slice closed on that operation stays closed.
#[test]
fn a_foreign_kernel_request_keeps_an_unfit_operation_closed() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    assert!(matches!(control(home), ControlState::Intent(_)));
    // The recorded rebuild carries an allowance of 3; a reload lowers the attempts it may take to 2, so the next slice closes admission on it.
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("retry_attempts", 2)]),
        &campaign_json(&identity),
    );
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Closed(_)), "{outcome:?}");
    let denied = || {
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .is_err()
    };
    assert!(denied(), "the slice closed admission on the unfit record");

    let mut foreign = rebuild(home);
    foreign.kernel_incarnation_id = "another-kernel".to_owned();
    let outcome = owner.request(&foreign, now(), &slice_budget());
    assert!(
        matches!(&outcome, Err(BuildError::Invalid(reason)) if reason.contains("another kernel incarnation")),
        "{outcome:?}"
    );
    assert!(
        denied(),
        "a refused foreign request must not reopen admission over an operation the records cannot bound"
    );
    assert!(owner.pin(&slice_budget()).is_err());
}

/// A reload that lowers the transition's duration bound below an active record's own duration stops that record's slices: the record's duration is charged against the bound at every admission.
#[test]
fn a_lowered_duration_bound_blocks_an_active_record() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    // Recorded with a minute's deadline under a generous bound; the request stamps the record at its own clock, so the charged duration is read back from the record rather than assumed. The reload allows one second.
    let recorded_at = now();
    let mut request = rebuild(home);
    request.deadline = recorded_at + 60_000;
    owner
        .request(&request, recorded_at, &slice_budget())
        .unwrap();
    let ControlState::Intent(intent) = control(home) else {
        panic!("the request records an intent");
    };
    let charged = intent.episodes.deadline - intent.recorded_at;
    assert!(
        charged > 1_000,
        "the record's duration {charged} exceeds the lowered bound"
    );
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("B_recovery_ms", 1_000)]),
        &campaign_json(&identity),
    );
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(&outcome, SliceOutcome::Blocked(reason) if *reason == format!("B_recovery_ms observed at {charged}, above 1000")),
        "{outcome:?}"
    );
    assert!(matches!(control(home), ControlState::Intent(_)));
    assert!(owner.pin(&slice_budget()).is_err(), "no family was opened");
    assert!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .is_err(),
        "a record the reloaded bound no longer fits keeps admission closed, as every slice refuses it"
    );
}

/// A record a reloaded duration bound no longer fits keeps its records installed with no coverage, as an expired record does: ordinary hooks are denied on the missing coverage rather than on a missing manifest, so a cleanup that follows still finds its envelope.
#[test]
fn a_duration_refusal_keeps_the_evidence_a_cleanup_needs() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    let recorded_at = now();
    let mut request = rebuild(home);
    request.deadline = recorded_at + 60_000;
    owner
        .request(&request, recorded_at, &slice_budget())
        .unwrap();
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("B_recovery_ms", 30_000)],
        ),
        &campaign_json(&identity),
    );
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(&outcome, SliceOutcome::Blocked(reason) if reason.starts_with("B_recovery_ms observed at")),
        "{outcome:?}"
    );
    assert_eq!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::Missing(Gate::ClassCoverage),
        "the records stay installed without coverage; a cleanup keeps its envelope"
    );
}

/// A request for another kernel over an active record whose duration a reloaded bound no longer fits leaves admission closed, as the slice that refused the record left it.
#[test]
fn a_foreign_kernel_request_keeps_a_record_over_the_duration_bound_closed() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    let recorded_at = now();
    let mut request = rebuild(home);
    request.deadline = recorded_at + 60_000;
    owner
        .request(&request, recorded_at, &slice_budget())
        .unwrap();
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(
            &identity,
            &ProjectionHook::ALL,
            &[("B_recovery_ms", 30_000)],
        ),
        &campaign_json(&identity),
    );
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(&outcome, SliceOutcome::Blocked(reason) if reason.starts_with("B_recovery_ms observed at")),
        "{outcome:?}"
    );
    let denial = || {
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap_err()
    };
    assert_eq!(denial(), Denial::Missing(Gate::ClassCoverage));
    let mut foreign = rebuild(home);
    foreign.kernel_incarnation_id = "another-kernel".to_owned();
    let outcome = owner.request(&foreign, now(), &slice_budget());
    assert!(
        matches!(&outcome, Err(BuildError::Invalid(reason)) if reason.contains("another kernel incarnation")),
        "{outcome:?}"
    );
    assert!(matches!(control(home), ControlState::Intent(_)));
    assert_eq!(
        denial(),
        Denial::Missing(Gate::ClassCoverage),
        "a refused foreign request leaves the gate as the slice did: the records installed without coverage, so a cleanup keeps its envelope"
    );
    assert!(owner.pin(&slice_budget()).is_err());
}

/// A request whose deadline leaves no time past the start margin is refused rather than recorded for every slice to refuse inside the margin.
#[test]
fn a_request_inside_the_start_margin_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    let at = now();
    let mut request = rebuild(home);
    request.deadline = at + 900;
    let outcome = owner.request(&request, at, &slice_budget());
    assert!(
        matches!(outcome, Err(BuildError::Invalid(_))),
        "{outcome:?}"
    );
    assert!(matches!(control(home), ControlState::Absent));
}

/// A request that waits for a held manager is judged at the clock after the wait: one that entered with time past the margin but spent it waiting is refused, not recorded for every slice to refuse.
#[test]
fn a_request_that_waited_for_the_manager_is_judged_after_the_wait() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = Arc::new(owner(home, &corpus.kernel));
    let _ = owner.run_slice(&slice_budget());
    // A slice holds the manager at its preparation tap until released; the timed hold starts only once the request has taken its entry clock reading inside `request`, so the wait is charged against this request's own deadline whatever the scheduling of either thread.
    let (reached_tx, reached) = std::sync::mpsc::channel();
    let (entering_tx, entering) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let release_rx = std::sync::Mutex::new(release_rx);
    owner.tap_slice_events_for_test(move |event| match event {
        SliceEvent::Prepared { .. } => {
            let _ = reached_tx.send(());
            let _ = release_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10));
        }
        SliceEvent::RequestEntered => {
            let _ = entering_tx.send(());
        }
        _ => {}
    });
    let holder = {
        let owner = Arc::clone(&owner);
        std::thread::spawn(move || owner.run_slice(&slice_budget()))
    };
    reached
        .recv_timeout(Duration::from_secs(10))
        .expect("the slice reaches its pause");
    let requester = {
        let owner = Arc::clone(&owner);
        let home = home.to_path_buf();
        std::thread::spawn(move || {
            let at = now();
            let mut request = rebuild(&home);
            request.deadline = at + 1_500;
            owner.request(&request, at, &budget(Duration::from_secs(5)))
        })
    };
    entering
        .recv_timeout(Duration::from_secs(10))
        .expect("the request enters");
    std::thread::sleep(Duration::from_millis(1_200));
    release.send(()).unwrap();
    let _ = holder.join().unwrap();
    let outcome = requester.join().unwrap();
    assert!(
        matches!(&outcome, Err(BuildError::Invalid(reason)) if reason.contains("start margin")),
        "{outcome:?}"
    );
    assert!(matches!(control(home), ControlState::Absent));
}

/// A request whose deadline has already arrived is refused rather than recorded for the next slice to find expired.
#[test]
fn a_request_with_no_remaining_duration_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    let at = now();
    let mut request = rebuild(home);
    request.deadline = at;
    let outcome = owner.request(&request, at, &slice_budget());
    assert!(
        matches!(outcome, Err(BuildError::Invalid(_))),
        "{outcome:?}"
    );
    assert!(matches!(control(home), ControlState::Absent));
}

/// A replay of an authorized recovery whose record was renamed into place but whose directory sync failed reconciles that record even after its deadline: it records nothing new and asks for no time, so no time is required of it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_replay_after_the_deadline_still_reconciles_the_record() {
    use daemon::projection_lifecycle::IntentRefusal;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let outcome = owner.run_slice(&slice_budget());
        assert!(matches!(outcome, SliceOutcome::Advanced(_)), "{outcome:?}");
    }
    let staged = match control(home) {
        ControlState::Current(intent) => intent.staged_seed_digest.unwrap(),
        state => panic!("not Current: {state:?}"),
    };
    owner.disable(&slice_budget(), &mut |_| {}).await.unwrap();
    assert!(matches!(control(home), ControlState::Disabled(_)));
    // Observed through one handle opened now: opening syncs the directory, and a later open would repair the injected failure before the replay reaches it.
    let lifecycle = support::flock::open_lifecycle(home);

    // The recovery's record is renamed into place, then its directory sync fails once: durability is unknown.
    owner.fail_next_recovery_directory_sync_for_test();
    let at = now();
    let mut recovery = rebuild(home);
    recovery.transition = Transition::AuthorizedRecovery;
    recovery.cause = Cause::DisabledRecovery;
    recovery.selected_generation = staged;
    recovery.attempt_id = "recovery-attempt".to_owned();
    recovery.consumer.consumer_id = "search-recovered".to_owned();
    recovery.consumer.generation_id = "gen-2".to_owned();
    recovery.authorization_ref = Some("operator:recovery-ticket".to_owned());
    recovery.deadline = at + 2_000;
    let unknown = owner.request(&recovery, at, &slice_budget());
    assert!(
        matches!(
            unknown,
            Err(BuildError::Intent(IntentRefusal::DurabilityUnknown(_)))
        ),
        "{unknown:?}"
    );
    let ControlState::Intent(before) = lifecycle.read() else {
        panic!("the recovery record is visible");
    };
    assert_eq!(before.attempt_id, "recovery-attempt");
    assert_eq!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload)
            .unwrap_err(),
        Denial::RecoveryRequired,
        "the gate stays latched while durability is unknown"
    );

    // The same request after the deadline reconciles the visible record, reopening admission without a fresh deadline or allowance.
    let replayed = owner.request(&recovery, at + 2_500, &slice_budget());
    assert!(replayed.is_ok(), "{replayed:?}");
    owner
        .admission()
        .gate()
        .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload)
        .expect("reconciliation reopens admission");
    let ControlState::Intent(after) = lifecycle.read() else {
        panic!("the reconciled record is visible");
    };
    assert_eq!(
        after, before,
        "reconciliation preserves the record's accounting"
    );
}

/// A refused request made while the lifecycle record is unreadable leaves admission closed, as the next slice would.
#[test]
fn a_refused_request_over_an_unreadable_record_closes_admission() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("retry_attempts", 3)]),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    let grant = owner
        .admission()
        .gate()
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .unwrap();

    // The record becomes unreadable; a request with an allowance three retry attempts cannot afford is refused.
    std::fs::write(home.join("search-lifecycle").join("intent.json"), b"{").unwrap();
    let mut oversized = rebuild(home);
    oversized.allowance = 4;
    oversized.attempt_id = "rebuild-again".to_owned();
    let outcome = owner.request(&oversized, now(), &slice_budget());
    assert!(outcome.is_err(), "{outcome:?}");
    assert!(
        grant.invalidated.is_cancelled(),
        "an unreadable record leaves no grant live"
    );
    assert!(owner.pin(&slice_budget()).is_err());
}

/// A request recorded while the slice loop idles wakes the loop, so the next slice begins well within the idle period rather than after it.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_request_wakes_an_idle_slice_loop() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = Arc::new(owner(home, &corpus.kernel));
    let (events_tx, events) = std::sync::mpsc::channel();
    owner.tap_slice_events_for_test(move |event| match event {
        SliceEvent::Idle => {
            let _ = events_tx.send(("idle", Instant::now()));
        }
        SliceEvent::Waiting { .. } => {
            let _ = events_tx.send(("waiting", Instant::now()));
        }
        _ => {}
    });
    let cancel = tokio_util::sync::CancellationToken::new();
    let loop_task = tokio::spawn(daemon::search_lifecycle_owner::run_slices(
        Arc::clone(&owner),
        cancel.clone(),
    ));
    // The loop's own idle event is the precondition: the first slice has finished and the idle wait has begun before the request is recorded. The slice events are the observation, since reading the record would contend for the lifecycle lock a slice holds.
    let events = tokio::task::spawn_blocking(move || {
        loop {
            let (kind, _) = events
                .recv_timeout(Duration::from_secs(10))
                .expect("the loop reaches its idle wait");
            if kind == "idle" {
                return events;
            }
        }
    })
    .await
    .unwrap();
    // The records arrive during the idle wait, so the loop's own registration cannot record first.
    records(home);
    let requested = Instant::now();
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    // The next slice must begin after the request and within its deadline; an event queued from before the request does not count.
    let began = tokio::task::spawn_blocking(move || {
        loop {
            match events.recv_timeout(Duration::from_millis(2_000)) {
                Ok(("waiting", at)) if at >= requested => return Some(at),
                Ok(_) => continue,
                Err(_) => return None,
            }
        }
    })
    .await
    .unwrap();
    cancel.cancel();
    loop_task.await.unwrap();
    let _ = owner.shutdown().await;
    let began = began.expect("no slice began within two seconds of the request; the loop idles for five seconds otherwise");
    assert!(began.duration_since(requested) < Duration::from_secs(2));
}

/// A disable wakes the idle slice loop before `SLICE_IDLE` expires; the status then reports `progress.checkpoint` as `None`.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_disable_wakes_an_idle_slice_loop() {
    use daemon::search_lifecycle_owner::SLICE_IDLE;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = Arc::new(owner(home, &corpus.kernel));
    let (events_tx, events) = std::sync::mpsc::channel();
    owner.tap_slice_events_for_test(move |event| match event {
        SliceEvent::Idle => {
            let _ = events_tx.send(("idle", Instant::now()));
        }
        SliceEvent::Waiting { .. } => {
            let _ = events_tx.send(("waiting", Instant::now()));
        }
        _ => {}
    });
    let cancel = tokio_util::sync::CancellationToken::new();
    let loop_task = tokio::spawn(daemon::search_lifecycle_owner::run_slices(
        Arc::clone(&owner),
        cancel.clone(),
    ));
    let started = Instant::now();
    loop {
        let (progress, tip) = owner.progress(&slice_budget());
        if matches!(owner.lifecycle_record(), ControlState::Current(_))
            && progress.checkpoint == tip
        {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the loop's family did not reach the tip: {progress:?}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let current = Instant::now();
    let (idle, events) = tokio::task::spawn_blocking(move || {
        loop {
            let idle = loop {
                match events.recv_timeout(Duration::from_secs(20)) {
                    Ok(("idle", at)) if at >= current => break at,
                    Ok(_) => continue,
                    Err(_) => panic!("the loop reaches an idle wait over the Current family"),
                }
            };
            let woken_at_once = events.recv_timeout(Duration::from_millis(500)).is_ok();
            if !woken_at_once {
                return (idle, events);
            }
        }
    })
    .await
    .unwrap();
    owner
        .disable(&slice_budget(), &mut |_| {})
        .await
        .expect("the disable reconciles");
    let began = tokio::task::spawn_blocking(move || {
        loop {
            match events.recv_timeout(SLICE_IDLE * 2) {
                Ok(("waiting", at)) if at >= idle => return at,
                Ok(_) => continue,
                Err(_) => panic!("a slice begins after the disable"),
            }
        }
    })
    .await
    .unwrap();
    assert!(
        began.duration_since(idle) < SLICE_IDLE - Duration::from_secs(1),
        "the next slice began {:?} after the idle wait started; the loop idles for five seconds unwoken",
        began.duration_since(idle)
    );
    let started = Instant::now();
    loop {
        let (progress, _) = owner.progress(&slice_budget());
        // A slice can note a held control lock in the same moment the checkpoint clears.
        if progress.checkpoint.is_none() && progress.blocked.is_none() {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the woken slice kept the checkpoint: {progress:?}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    cancel.cancel();
    loop_task.await.unwrap();
    let _ = owner.shutdown().await;
}

/// The status reports the commit the loop's family has applied while the family is Current, and reports none once a slice finds the record disabled: a disabled record serves no family for a lag to describe.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_disabled_record_reports_no_checkpoint() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = Arc::new(owner(home, &corpus.kernel));
    let cancel = tokio_util::sync::CancellationToken::new();
    let loop_task = tokio::spawn(daemon::search_lifecycle_owner::run_slices(
        Arc::clone(&owner),
        cancel.clone(),
    ));
    let started = Instant::now();
    loop {
        let (progress, tip) = owner.progress(&slice_budget());
        // `control` takes the record lock. A slice that wants it then sets `blocked`, so the
        // tip and an unblocked progress have to be the same read.
        if matches!(control(home), ControlState::Current(_))
            && progress.checkpoint == tip
            && progress.blocked.is_none()
        {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the loop's family did not reach the tip: {progress:?}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    owner
        .disable(&slice_budget(), &mut |_| {})
        .await
        .expect("the disable reconciles");
    let started = Instant::now();
    loop {
        let (progress, _) = owner.progress(&slice_budget());
        // Same as the wait above: the clear and an unblocked progress are one read.
        if progress.checkpoint.is_none() && progress.blocked.is_none() {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "a slice over the disabled record kept the checkpoint: {progress:?}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    cancel.cancel();
    loop_task.await.unwrap();
    let _ = owner.shutdown().await;
}

/// A slice that finds a disable reconciling clears the status checkpoint before that disable completes.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_slice_that_finds_a_disable_reconciling_reports_no_checkpoint() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = Arc::new(current_owner(home, &corpus));
    let (progress, _) = owner.progress(&slice_budget());
    assert!(progress.checkpoint.is_some(), "{progress:?}");

    let (entered_tx, entered_rx) = std::sync::mpsc::channel();
    let (exit_tx, exit_rx) = std::sync::mpsc::channel();
    let probe = {
        let owner = Arc::clone(&owner);
        tokio::task::spawn_blocking(move || {
            entered_rx.recv().unwrap();
            let slice = owner.run_slice(&slice_budget());
            let (progress, _) = owner.progress(&slice_budget());
            exit_tx.send(()).unwrap();
            (slice, progress)
        })
    };
    let mut notified = false;
    owner
        .disable(&slice_budget(), &mut move |event| {
            if matches!(event, DisableEvent::IntentPersisted) && !notified {
                notified = true;
                entered_tx.send(()).unwrap();
                exit_rx.recv().unwrap();
            }
        })
        .await
        .expect("the disable reconciles");
    let (slice, progress) = probe.await.unwrap();
    assert!(matches!(slice, SliceOutcome::Disabled), "{slice:?}");
    assert_eq!(progress.checkpoint, None, "{progress:?}");
    let _ = owner.shutdown().await;
}

/// A slice that finds the record disabled clears the status checkpoint when it cannot read the kernel tip.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_slice_over_a_disabled_record_with_the_kernel_unread_reports_no_checkpoint() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    owner
        .disable(&slice_budget(), &mut |_| {})
        .await
        .expect("the disable reconciles");
    assert!(matches!(control(home), ControlState::Disabled(_)));
    let (progress, _) = owner.progress(&slice_budget());
    assert!(
        progress.checkpoint.is_some(),
        "no slice has run since the disable: {progress:?}"
    );

    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let budget = EvalBudget::new(
        Some(Instant::now() + Duration::from_secs(20)),
        Arc::clone(&cancel),
    );
    owner.tap_slice_events_for_test(move |event| {
        if matches!(event, SliceEvent::Prepared { .. }) {
            cancel.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    });
    let outcome = owner.run_slice(&budget);
    assert!(matches!(outcome, SliceOutcome::Blocked(_)), "{outcome:?}");
    let (progress, _) = owner.progress(&slice_budget());
    assert_eq!(progress.checkpoint, None, "{progress:?}");
    let _ = owner.shutdown().await;
}

/// A request made after a reload that changes the identity while the old family's supervisor still runs does not open admission under the new identity over that supervisor: it closes admission, refuses, and leaves the rotation to the next slice.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_request_over_running_foreign_maintenance_closes_admission_until_rotation() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    let owner = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane())
        .with_roster(Arc::new(|| {
            vec![("project:a".to_owned(), ProjectScope::new(PROJECT).unwrap())]
        }));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    drive(&owner, 40, || published(&owner).len() == 1).await;
    assert!(owner.maintenance().is_some());
    let ControlState::Current(current) = control(home) else {
        panic!("the rebuild reached Current");
    };

    // The reload changes the identity; the running supervisor belongs to the old one.
    let mut renewed = identity(&kernel_incarnation_id(home));
    renewed.limit_manifest_protocol_version = "limits.v2".to_owned();
    write_records(
        home,
        &manifest_json(&renewed, &ProjectionHook::ALL),
        &campaign_json(&renewed),
    );
    let mut request = rebuild(home);
    request.selected_generation = current.staged_seed_digest.clone().unwrap();
    request.consumer.consumer_id = "search-lifecycle-again".to_owned();
    request.attempt_id = "rebuild-under-limits-v2".to_owned();
    let outcome = owner.request(&request, now(), &slice_budget());
    assert!(
        matches!(outcome, Err(BuildError::Invalid(_))),
        "{outcome:?}"
    );
    assert!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .is_err(),
        "the running supervisor is admitted under nothing until the rotation"
    );
    assert!(
        matches!(control(home), ControlState::Current(done) if done.attempt_id == current.attempt_id),
        "the refused request recorded nothing"
    );
    let SliceOutcome::RotateMaintenance(handle) = owner.run_slice(&slice_budget()) else {
        panic!("the next slice hands the foreign supervisor back");
    };
    owner.stop_maintenance(&handle).await.unwrap();
    // Once the rotation is done, the same request is judged under the new identity and recorded: the closure was for the rotation, not for good.
    let _ = owner.run_slice(&slice_budget());
    let outcome = owner.request(&request, now(), &slice_budget());
    assert!(outcome.is_ok(), "{outcome:?}");
    assert!(
        matches!(control(home), ControlState::Intent(intent) if intent.attempt_id == "rebuild-under-limits-v2")
    );
    owner.shutdown().await.unwrap();
}

/// A shutdown that finds the manager held by a slice waits for it only within the drain grace and reports the holder rather than blocking past the grace.
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn shutdown_reports_a_manager_held_past_the_grace() {
    use daemon::search_lifecycle_owner::ShutdownUnresolved;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = Arc::new(owner(home, &corpus.kernel));
    owner.set_drain_grace_for_test(Duration::from_millis(300));
    // A slice pauses at its preparation tap while holding the manager, until the test releases it.
    let (reached_tx, reached) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let release_rx = std::sync::Mutex::new(release_rx);
    owner.tap_slice_events_for_test(move |event| {
        if matches!(event, SliceEvent::Prepared { .. }) {
            let _ = reached_tx.send(());
            let _ = release_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(10));
        }
    });
    let holder = {
        let owner = Arc::clone(&owner);
        std::thread::spawn(move || owner.run_slice(&slice_budget()))
    };
    tokio::task::spawn_blocking(move || reached.recv_timeout(Duration::from_secs(10)))
        .await
        .unwrap()
        .expect("the slice reaches its pause");
    // Shutdown and a ticking task share the one worker of this runtime; the ticks advance only while shutdown's wait yields.
    let ticks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let ticker = tokio::spawn({
        let ticks = Arc::clone(&ticks);
        async move {
            loop {
                tokio::time::sleep(Duration::from_millis(20)).await;
                ticks.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
        }
    });
    let started = Instant::now();
    let outcome = owner.shutdown().await;
    let waited = started.elapsed();
    let ticked = ticks.load(std::sync::atomic::Ordering::SeqCst);
    ticker.abort();
    release.send(()).unwrap();
    let _ = holder.join().unwrap();
    assert!(
        matches!(outcome, Err(ShutdownUnresolved::Held)),
        "{outcome:?}"
    );
    assert!(
        ticked >= 5,
        "the worker ran {ticked} ticks while shutdown waited; a blocking wait would run none"
    );
    assert!(
        waited < Duration::from_secs(2),
        "shutdown waited {waited:?} for the held manager against a 300 ms grace"
    );
    owner.shutdown().await.unwrap();
}

/// The component reports an owner that did not drain: its selection, connection, and lease stay bound, so the composite must not take the primary as cleanly shut down. A later shutdown that finds the manager free releases it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_component_reports_an_owner_that_did_not_drain() {
    use host_runtime::CompositeComponent;
    let data = tempfile::tempdir().unwrap();
    let home = data.path().to_owned();
    let kernel_root = home.join("eidnara").join("context");
    {
        let seed = KernelStore::open(kernel_root.join("kernel")).unwrap();
        drop(seed);
    }
    let identity = identity(&kernel_incarnation_id(&kernel_root));
    write_records(
        &home,
        &manifest_json(&identity, &ProjectionHook::ALL),
        &campaign_json(&identity),
    );
    let daemon = KernelDaemon::start_in(data, None).await;
    let started = Instant::now();
    let owner = loop {
        if let Some(owner) = daemon.handler().search_lifecycle() {
            break owner;
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "no owner bound"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    owner.set_drain_grace_for_test(Duration::from_millis(300));
    // A slice outside the component's tasks holds the manager at its preparation tap until released. The tap pauses that thread only: the component's own slice loop must stay free to end when shutdown cancels it.
    let (reached_tx, reached) = std::sync::mpsc::channel();
    let (release, release_rx) = std::sync::mpsc::channel::<()>();
    let release_rx = std::sync::Mutex::new(release_rx);
    let holder_id = Arc::new(std::sync::Mutex::new(None));
    owner.tap_slice_events_for_test({
        let holder_id = Arc::clone(&holder_id);
        move |event| {
            if matches!(event, SliceEvent::Prepared { .. })
                && *holder_id.lock().unwrap() == Some(std::thread::current().id())
            {
                let _ = reached_tx.send(());
                let _ = release_rx
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(10));
            }
        }
    });
    let holder = {
        let owner = Arc::clone(&owner);
        std::thread::spawn(move || {
            *holder_id.lock().unwrap() = Some(std::thread::current().id());
            owner.run_slice(&slice_budget())
        })
    };
    tokio::task::spawn_blocking(move || reached.recv_timeout(Duration::from_secs(10)))
        .await
        .unwrap()
        .expect("the slice reaches its pause");

    let outcome = CompositeComponent::shutdown(daemon.handler()).await;
    let error = outcome.expect_err("a held manager is reported, not logged away");
    assert!(error.0.contains("did not drain"), "{error}");
    assert!(
        daemon.handler().search_lifecycle().is_some(),
        "the owner stays bound while it holds resources"
    );

    release.send(()).unwrap();
    let _ = holder.join().unwrap();
    CompositeComponent::shutdown(daemon.handler())
        .await
        .unwrap();
    assert!(daemon.handler().search_lifecycle().is_none());
}

/// A host whose maintenance slice outlasts the drain grace its records approve reads `stopping` until the slice has
/// ended. The owner's shutdown gives up on such a slice, so a host that waits for its tasks alone ends, and reads
/// `stopped`, while the slice still holds the kernel store.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_host_reads_stopped_only_once_a_slice_held_past_its_drain_grace_has_ended() {
    use host_runtime::{Client, LifecycleState, RouteTarget, TargetKind, runtime_dir_path};
    let data = tempfile::tempdir().unwrap();
    let home = data.path().canonicalize().unwrap();
    let kernel_root = home.join("eidnara").join("context");
    drop(KernelStore::open(kernel_root.join("kernel")).unwrap());
    let identity = identity(&kernel_incarnation_id(&kernel_root));
    let approve = |limits: &[(&str, u64)]| {
        let manifest = manifest_json_with(&identity, &ProjectionHook::ALL, limits);
        write_records(&home, &manifest, &campaign_json(&identity));
    };
    approve(&[]);
    support::flock::open_lifecycle(&home)
        .record(
            &support::projection_gate::open_gate(),
            &rebuild(&kernel_root),
            now(),
        )
        .unwrap();
    let handler = daemon::Handler::new().with_local_embeddings(lane());
    let core = handler.core_for_test();
    let stop = CancellationToken::new();
    let mut host = start_host(&home, handler, stop.clone()).await;
    // Maintenance runs for the one project that a route binds.
    let connection = runtime_dir_path(Some(&home))
        .unwrap()
        .join(host_runtime::CONNECTION_FILE_NAME);
    let client = Client::connect(connection).await.unwrap();
    let project = home.join("project");
    std::fs::create_dir(&project).unwrap();
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let route = daemon::kernel_route_fixtures::route_identity(&project, "test", "held-slice");
    let _route = client.open_route(target, route).await.unwrap();
    let maintenance = watchdog(async {
        loop {
            let owner = core.search_lifecycle();
            if let Some(handle) = owner.and_then(|owner| owner.maintenance()) {
                break handle;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    let (reached_tx, reached) = std::sync::mpsc::channel();
    let (release, held) = std::sync::mpsc::channel::<()>();
    let held = std::sync::Mutex::new(held);
    maintenance.before_pass_for_test(move || {
        let _ = reached_tx.send(());
        let _ = held.lock().unwrap().recv_timeout(Duration::from_secs(20));
    });
    tokio::task::spawn_blocking(move || reached.recv_timeout(Duration::from_secs(20)))
        .await
        .unwrap()
        .expect("a slice reaches its pause");

    approve(&[("physical_drain_ms", 500)]);
    stop.cancel();
    let early = tokio::time::timeout(Duration::from_secs(3), &mut host).await;
    let beside = lifecycle_state(&home);
    release.send(()).expect("the slice is still held");
    assert_eq!(
        (early.is_ok(), beside),
        (false, LifecycleState::Stopping),
        "whether the host ended, and its state, while the slice still ran"
    );
    watchdog(host).await.unwrap().expect("the host stops");
    assert_eq!(lifecycle_state(&home), LifecycleState::Stopped);
}

/// A grace of nothing still releases an uncontended manager: shutdown takes a free manager at once and only waits, within the grace, for a held one.
#[tokio::test]
async fn shutdown_with_no_grace_releases_a_free_manager() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner.set_drain_grace_for_test(Duration::ZERO);
    owner.shutdown().await.unwrap();
    owner.shutdown().await.unwrap();
}

/// A Current family that trails the kernel past the freshness limit is judged on its own coverage. While the slice runs the family's catch-up episode, a hook asked for on another thread, as a reader's pin or a supervisor's dispatch is, is refused as stale, and the slice's own thread is admitted as lifecycle work. The episode applies the commits the family trails by, and readers pin it again at the tip once the slice ends.
#[test]
fn a_current_family_that_trails_the_kernel_past_the_limit_is_refused_to_readers_and_caught_up() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));

    let checkpoint = owner
        .pin(&slice_budget())
        .unwrap()
        .coverage(&slice_budget())
        .unwrap()
        .checkpoint
        .checkpoint_commit_seq;
    for index in 0..=LAG_LIMIT {
        corpus.publish(&format!("later-{index}"), "later text");
    }
    let lag = corpus.tip() - checkpoint;
    assert!(lag > i64::try_from(LAG_LIMIT).unwrap());
    // At the episode's first event, the gate is asked for a maintenance hook from the slice's thread and from another thread.
    type Verdicts = (Result<(), Denial>, Result<(), Denial>);
    let during: Arc<std::sync::Mutex<Option<Verdicts>>> = Arc::default();
    let observed = Arc::clone(&during);
    let gate = Arc::clone(owner.admission().gate());
    owner.tap_slice_events_for_test(move |event| {
        let mut observed = observed.lock().unwrap();
        if !matches!(event, SliceEvent::Episode(_)) || observed.is_some() {
            return;
        }
        let admit = || {
            gate.admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
                .map(drop)
        };
        let here = admit();
        let elsewhere = std::thread::scope(|scope| scope.spawn(admit).join().unwrap());
        *observed = Some((here, elsewhere));
    });
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(&outcome, SliceOutcome::CaughtUp(report) if report.batches_applied > 0),
        "{outcome:?}"
    );
    let (here, elsewhere) = during
        .lock()
        .unwrap()
        .take()
        .expect("the slice ran an episode");
    assert_eq!(here, Ok(()), "the slice's own thread is admitted");
    assert_eq!(
        elsewhere,
        Err(Denial::Stale {
            lag,
            max: LAG_LIMIT
        }),
        "another thread is refused while the family trails"
    );
    // The slice observed the family again after its episode, so readers and maintenance are admitted at the tip.
    assert_eq!(
        owner
            .pin(&slice_budget())
            .unwrap()
            .coverage(&slice_budget())
            .unwrap()
            .checkpoint
            .checkpoint_commit_seq,
        corpus.tip()
    );
    owner
        .admission()
        .gate()
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .expect("the caught-up family is fresh");
}

/// A Current family that trails the kernel past the freshness limit and whose hold belongs to an earlier lease cannot catch up, so the slice asks for a rebuild. The rebuild is recorded, built, selected, and completed while its predecessor stays past the limit, and the replacement serves the commits the predecessor lacked.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_restarted_family_past_the_freshness_limit_rebuilds_to_current() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    converge_once(home, &corpus).await;
    let (before, _) = current_attempt(home).unwrap();

    drop(corpus);
    let corpus = Corpus::open(home);
    let owner = owner(home, &corpus.kernel);
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    let later: Vec<String> = (0..=LAG_LIMIT)
        .map(|index| corpus.publish(&format!("later-{index}"), "later text"))
        .collect();
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    assert_eq!(
        owner.admission_state(),
        Err("coverage_stale"),
        "readers are refused on the family that trails past the limit"
    );
    let slices = drive_recording(&owner, 20, || {
        current_attempt(home).is_some_and(|(attempt, _)| attempt != before)
    })
    .await;
    assert!(
        slices < 20,
        "the rebuild of the stale family reached Current"
    );
    assert_eq!(current_attempt(home).unwrap().1, Cause::CatchUpHoldLost);
    let indexed = indexed_objects(&owner);
    for object in &later {
        assert!(
            indexed.contains(object),
            "{object} is served after the rebuild"
        );
    }
    assert_eq!(owner.admission_state(), Ok(()));
    owner.shutdown().await.unwrap();
}

/// Disabling `EmbeddingBootstrap` blocks that hook without stopping the coverage observation the enabled hooks are judged on; restoring the manifest re-admits it in the same process.
#[test]
fn admission_recovers_in_process_after_the_gate_denies_the_selected_family() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));

    let identity = identity(&kernel_incarnation_id(home));
    let without_bootstrap: Vec<ProjectionHook> = ProjectionHook::ALL
        .iter()
        .copied()
        .filter(|hook| *hook != ProjectionHook::EmbeddingBootstrap)
        .collect();
    write_records(
        home,
        &manifest_json(&identity, &without_bootstrap),
        &campaign_json(&identity),
    );
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Blocked(_)), "{outcome:?}");
    let gate = owner.admission().gate();
    assert_eq!(
        gate.admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::Disabled(ProjectionHook::EmbeddingBootstrap)
    );
    gate.admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .expect("a hook that stays enabled is judged on the family's own coverage");

    records(home);
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Current), "{outcome:?}");
    gate.admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Dispatch)
        .expect("the restored manifest admits the family again");
    owner.pin(&slice_budget()).unwrap();
}

/// A family recovered under `AuthorizedRecovery` reads through `EmbeddingBackfill`; the status surface judges that hook as a reader's pin does, so disabling it in the manifest refuses both.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_judges_the_recovered_family_on_its_transition_hook() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().to_owned();
    let corpus = Corpus::open(&home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(&home);
    let owner = owner(&home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(&home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    let staged = match control(&home) {
        ControlState::Current(intent) => intent.staged_seed_digest.unwrap(),
        state => panic!("not Current: {state:?}"),
    };
    owner.disable(&slice_budget(), &mut |_| {}).await.unwrap();
    let mut recovery = rebuild(&home);
    recovery.transition = Transition::AuthorizedRecovery;
    recovery.cause = Cause::DisabledRecovery;
    recovery.selected_generation = staged;
    recovery.attempt_id = "recovery-attempt".to_owned();
    recovery.consumer.consumer_id = "search-recovered".to_owned();
    recovery.consumer.generation_id = "gen-2".to_owned();
    recovery.authorization_ref = Some("operator:recovery-ticket".to_owned());
    owner.request(&recovery, now(), &slice_budget()).unwrap();
    for _ in 0..2 {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    assert!(matches!(control(&home), ControlState::Current(_)));
    assert_eq!(owner.admission_state(), Ok(()));
    owner.pin(&slice_budget()).unwrap();

    let identity = identity(&kernel_incarnation_id(&home));
    let without_backfill: Vec<ProjectionHook> = ProjectionHook::ALL
        .iter()
        .copied()
        .filter(|hook| *hook != ProjectionHook::EmbeddingBackfill)
        .collect();
    write_records(
        &home,
        &manifest_json(&identity, &without_backfill),
        &campaign_json(&identity),
    );
    let _ = owner.run_slice(&slice_budget());
    let refused = owner
        .pin(&slice_budget())
        .err()
        .expect("the disabled transition hook refuses the pin");
    assert_eq!(owner.pin_refusal(&refused), "hook_disabled");
    assert_eq!(owner.admission_state(), Err("hook_disabled"));
}

/// An active record past its deadline starts nothing. The slice still judges admission on the current observation, so it denies a selected family that trails the kernel instead of serving it on pre-deadline evidence.
#[test]
fn an_expired_active_record_is_still_judged_on_the_current_observation() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());

    let mut short = rebuild(home);
    short.deadline = now() + 5_000;
    owner.request(&short, now(), &slice_budget()).unwrap();
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Advanced(RecoveryProgress::Selected)),
        "{outcome:?}"
    );
    let gate = owner.admission().gate();
    gate.admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .expect("the selected family is fresh");

    // The kernel moves past the family, then the slice runs inside the deadline margin, where no slice starts work. The commits land before the wait so the slice starts right after it, inside the margin rather than past the deadline.
    for index in 0..=LAG_LIMIT {
        corpus.publish(&format!("later-{index}"), "later text");
    }
    let until_margin = short.deadline - 1_000 - now();
    std::thread::sleep(Duration::from_millis(
        u64::try_from(until_margin).unwrap_or(0) + 50,
    ));
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(&outcome, SliceOutcome::Blocked(reason) if reason.contains("deadline")),
        "{outcome:?}"
    );
    assert!(matches!(control(home), ControlState::Intent(_)));
    let denial = gate
        .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
        .expect_err("the expired slice observed the family against the moved kernel");
    assert!(matches!(denial, Denial::Stale { .. }), "{denial:?}");
    assert!(owner.pin(&slice_budget()).is_err());
}

/// A completed record whose family this owner already holds is reopened and revalidated once; an idle slice judges it on its coverage and kernel without taking the lifecycle transaction or writing under the lifecycle directory.
#[test]
fn an_idle_slice_on_a_held_current_family_reopens_nothing() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));

    let lifecycle_dir = home.join("search-lifecycle");
    let changed_at = |path: &Path| {
        let metadata = std::fs::metadata(path).unwrap();
        (metadata.ctime(), metadata.ctime_nsec())
    };
    let before = changed_at(&lifecycle_dir);
    // Another lifecycle transaction holds the exclusive lock a reopen takes; an idle slice needs none of it.
    let transaction = LifecycleTransactionLock::acquire_exclusive(Some(home)).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Current), "{outcome:?}");
    assert_eq!(
        changed_at(&lifecycle_dir),
        before,
        "an idle slice writes nothing under the lifecycle directory"
    );
    drop(transaction);
    owner.pin(&slice_budget()).unwrap();
}

/// AC2: a corrupt control record is unavailable, closes admission, and pins nothing; an owner that has run no slice refuses a disable and an authorized recovery; and while a disable reconciles, a concurrent slice and pin see the family as disabled rather than rebuilding a second manager over it.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn corrupt_records_and_reconciling_disables_admit_nothing() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().to_owned();
    let corpus = Corpus::open(&home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(&home);
    let fresh = owner(&home, &corpus.kernel);
    assert!(matches!(
        fresh.disable(&slice_budget(), &mut |_| {}).await,
        Err(BuildError::Invalid(_))
    ));
    let mut recovery = rebuild(&home);
    recovery.transition = Transition::AuthorizedRecovery;
    recovery.cause = Cause::DisabledRecovery;
    recovery.authorization_ref = Some("operator:ticket".to_owned());
    assert!(matches!(
        fresh.request(&recovery, now(), &slice_budget()),
        Err(BuildError::Invalid(_))
    ));

    let owner = Arc::new(owner(&home, &corpus.kernel));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(&home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));

    let (entered, exited) = (std::sync::mpsc::channel(), std::sync::mpsc::channel());
    let (entered_tx, entered_rx) = entered;
    let (exit_tx, exit_rx) = exited;
    let probe = {
        let owner = Arc::clone(&owner);
        tokio::task::spawn_blocking(move || {
            entered_rx.recv().unwrap();
            let slice = owner.run_slice(&slice_budget());
            let pin = owner.pin(&slice_budget()).err();
            exit_tx.send(()).unwrap();
            (slice, pin)
        })
    };
    let mut notified = false;
    owner
        .disable(&slice_budget(), &mut move |event| {
            if matches!(event, DisableEvent::IntentPersisted) && !notified {
                notified = true;
                entered_tx.send(()).unwrap();
                exit_rx.recv().unwrap();
            }
        })
        .await
        .unwrap();
    let (slice, pin) = probe.await.unwrap();
    assert!(matches!(slice, SliceOutcome::Disabled), "{slice:?}");
    assert!(matches!(pin, Some(BuildError::Invalid(_))), "{pin:?}");
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Disabled
    ));

    std::fs::write(home.join("search-lifecycle").join("intent.json"), b"{").unwrap();
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Unavailable(_)
    ));
    assert!(matches!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::NoManifest | Denial::RecoveryRequired
    ));
    assert!(owner.pin(&slice_budget()).is_err());
}

/// A manifest whose limits cannot bound one slice refuses the specification and closes admission, naming the limit, instead of recording work every slice would then deny.
#[test]
fn limits_too_small_to_bound_a_slice_refuse_the_specification() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    let owner = owner(home, &corpus.kernel);
    for (overrides, expected) in [
        (
            &[("local_transaction_rows", 9)][..],
            SpecRefusal::TooSmall("local_transaction_rows"),
        ),
        (
            &[("export_page_rows", 0)][..],
            SpecRefusal::TooSmall("export_page_rows"),
        ),
        (
            &[("supervisor_slice_ms", 0)][..],
            SpecRefusal::TooSmall("supervisor_slice_ms"),
        ),
    ] {
        write_records(
            home,
            &manifest_json_with(&identity, &ProjectionHook::ALL, overrides),
            &campaign_json(&identity),
        );
        let outcome = owner.run_slice(&slice_budget());
        assert!(
            matches!(&outcome, SliceOutcome::Closed(refusal) if *refusal == expected),
            "{overrides:?}: {outcome:?}"
        );
    }
    records(home);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for (overrides, expected) in [
        (
            &[("retry_attempts", 2)][..],
            SpecRefusal::LimitRange("retry_attempts"),
        ),
        (
            &[("local_transaction_bytes", 100_000)][..],
            SpecRefusal::LimitRange("local_transaction_bytes"),
        ),
        (
            &[("capture_disk_bytes", 10 * 65_536)][..],
            SpecRefusal::LimitRange("capture_disk_bytes"),
        ),
        (
            &[("B_recovery_ms", 5)][..],
            SpecRefusal::LimitRange("B_recovery_ms"),
        ),
    ] {
        write_records(
            home,
            &manifest_json_with(&identity, &ProjectionHook::ALL, overrides),
            &campaign_json(&identity),
        );
        let outcome = owner.run_slice(&slice_budget());
        assert!(
            matches!(&outcome, SliceOutcome::Closed(refusal) if *refusal == expected),
            "{overrides:?}: {outcome:?}"
        );
        assert!(matches!(control(home), ControlState::Intent(_)));
        assert_eq!(owner.admission_state(), Err("limits_unbounded"));
        let refused = owner
            .pin(&slice_budget())
            .err()
            .expect("the gate is closed");
        assert_eq!(owner.pin_refusal(&refused), "limits_unbounded");
    }
}

/// Vectors published in the selected family, keyed by source object.
fn published(owner: &SearchLifecycleOwner) -> Vec<String> {
    owner
        .pin(&slice_budget())
        .unwrap()
        .read(&slice_budget(), |conn| {
            Ok(conn
                .prepare(
                    "SELECT o.source_object_id FROM occurrence_vectors v JOIN occurrences o USING(occurrence_id) ORDER BY o.source_object_id",
                )?
                .query_map([], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()?)
        })
        .unwrap()
}

/// Runs slices until `done` holds or `limit` slices ran, joining every supervisor a slice hands back as the daemon's loop does.
async fn drive(
    owner: &SearchLifecycleOwner,
    limit: usize,
    mut done: impl FnMut() -> bool,
) -> usize {
    for slice in 1..=limit {
        if done() {
            return slice - 1;
        }
        match owner.run_slice(&slice_budget()) {
            SliceOutcome::RotateMaintenance(handle) => {
                owner.stop_maintenance(&handle).await.unwrap();
            }
            SliceOutcome::Blocked(reason) => panic!("blocked: {reason}"),
            _ => {}
        }
        tokio::time::sleep(Duration::from_millis(60)).await;
    }
    limit
}

/// AC1, S1, S2: with two bound projects each holding pending rows, one supervisor at a time rotates between them by tenure, and both projects' rows are embedded within a bounded number of slices; a project that leaves the roster loses its supervisor at the next slice, a lone project keeps its supervisor past the tenure, and no roster starts nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn maintenance_rotates_one_supervisor_across_bound_projects() {
    use support::embedding_fixtures::{PROJECT, PROJECT_B, SCOPE_B};
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let a = corpus.publish("a-row", "alpha text");
    let b = corpus.publish_scoped("b-row", "beta text", SCOPE_B);
    records(home);
    let engine = TestEngine::new();
    let roster = Arc::new(std::sync::Mutex::new(vec![
        ("project:a".to_owned(), ProjectScope::new(PROJECT).unwrap()),
        (
            "project:b".to_owned(),
            ProjectScope::new(PROJECT_B).unwrap(),
        ),
    ]));
    let owner = {
        let roster = Arc::clone(&roster);
        SearchLifecycleOwner::for_home(
            home,
            Arc::clone(&corpus.kernel),
            component(&engine, LocalEmbeddingsLimits::default()),
        )
        .with_roster(Arc::new(move || roster.lock().unwrap().clone()))
    };
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Advanced(_)
        ));
    }
    assert!(
        owner.maintenance().is_none(),
        "nothing starts before Current is observed"
    );

    let slices = drive(&owner, 40, || published(&owner).len() == 2).await;
    assert!(slices <= 40, "both projects embedded within the bound");
    assert_eq!(published(&owner), {
        let mut both = vec![a.clone(), b.clone()];
        both.sort();
        both
    });
    assert!(engine.calls() >= 2);

    roster.lock().unwrap().truncate(1);
    let live = owner.maintenance();
    drive(&owner, 12, || {
        owner
            .maintenance()
            .is_none_or(|current| *current.scope == ProjectScope::new(PROJECT).unwrap())
    })
    .await;
    let last = owner.run_slice(&slice_budget());
    let lone = owner
        .maintenance()
        .unwrap_or_else(|| panic!("the lone project keeps a supervisor: {last:?}"));
    assert_eq!(*lone.scope, ProjectScope::new(PROJECT).unwrap());
    assert!(
        live.is_none_or(|earlier| {
            *earlier.scope != ProjectScope::new(PROJECT_B).unwrap() || {
                owner
                    .maintenance()
                    .is_some_and(|c| c.scope != earlier.scope)
            }
        }),
        "the unbound project's supervisor is gone"
    );
    for _ in 0..(daemon::search_lifecycle_owner::MAINTENANCE_TENURE_SLICES + 2) {
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Current
        ));
    }
    assert!(
        owner.maintenance().is_some(),
        "a lone tenant is not rotated"
    );

    roster.lock().unwrap().clear();
    let SliceOutcome::RotateMaintenance(handle) = owner.run_slice(&slice_budget()) else {
        panic!("an emptied roster hands the supervisor back");
    };
    owner.stop_maintenance(&handle).await.unwrap();
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    assert!(owner.maintenance().is_none());
    owner.shutdown().await.unwrap();
}

/// AC8, S3, S4: shutdown while the supervisor holds a native call waits for the grace and reports the drain unresolved without dropping the manager, then joins once the call returns; a disable while maintenance runs closes admission first and reconciles through the same supervisor, so nothing starts a second one.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn shutdown_and_disable_join_the_running_supervisor() {
    use support::embedding_fixtures::PROJECT;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("held-row", "held text");
    records(home);
    let engine = TestEngine::new();
    let held = engine.block_calls();
    let scope = ProjectScope::new(PROJECT).unwrap();
    let make_owner = || {
        let scope = scope.clone();
        let owner = SearchLifecycleOwner::for_home(
            home,
            Arc::clone(&corpus.kernel),
            component(&engine, LocalEmbeddingsLimits::default()),
        )
        .with_roster(Arc::new(move || {
            vec![("project:a".to_owned(), scope.clone())]
        }));
        owner.set_drain_grace_for_test(Duration::from_millis(300));
        owner
    };
    let owner = make_owner();
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let _ = owner.run_slice(&slice_budget());
    }
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Current), "{outcome:?}");
    let started = Instant::now();
    while engine.calls() == 0 {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the supervisor submits the row"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let unresolved = owner.shutdown().await;
    assert!(unresolved.is_err(), "a held native call outlives the grace");
    assert!(
        owner.maintenance().is_some(),
        "an unresolved supervisor keeps its manager and task"
    );
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Disabled
    ));
    TestEngine::release(&held);
    owner.shutdown().await.unwrap();
    assert!(
        owner.maintenance().is_none(),
        "the released call let the supervisor join"
    );

    let owner = make_owner();
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Current
    ));
    assert!(owner.maintenance().is_some());
    let mut events = Vec::new();
    owner
        .disable(&slice_budget(), &mut |event| events.push(event))
        .await
        .unwrap();
    assert!(matches!(
        events.first(),
        Some(DisableEvent::AdmissionClosed)
    ));
    assert!(events.contains(&DisableEvent::WorkersJoined));
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Disabled
    ));
    assert!(owner.maintenance().is_none());
}

fn seed_decision(object: &str, scope: &str) -> kernel::DecisionSpec {
    kernel::DecisionSpec {
        decision_id: format!("{object}-decision"),
        object_id: object.to_string(),
        domain_id: "memory".to_string(),
        proposition_id: None,
        scope_id: Some(scope.to_string()),
        anchor_id: None,
        evidence_id: None,
        decision_kind: "PROJECT_RULES".to_string(),
        payload: kernel::DecisionPayload {
            summary: format!("Remember {object}."),
            rationale: String::new(),
        },
        source_kind: "assistant".to_string(),
        source_id: format!("{object}-lineage"),
        source_revision: 1,
        sensitivity: kernel::Sensitivity::Normal,
    }
}

fn admitted(envelope: &mut kernel::Envelope<'_>, object: &str) -> Result<(), kernel::KernelError> {
    envelope.record_admission(kernel::AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object.to_string()),
        source_class: Some(kernel::SourceClass::ExplicitUser),
        taint_class: Some(kernel::TaintClass::UserExplicit),
        event: kernel::AdmissionEvent {
            kind: kernel::EventKind::Other,
            trigger_object_id: None,
            approval_object_id: None,
            evidence_id: None,
            reason: "fixture".to_string(),
        },
    })?;
    Ok(())
}

fn claim_descriptor_count(store: &KernelStore) -> usize {
    let tip = store.tip().unwrap();
    store
        .live_source_descriptors(
            OccurrenceClass::CanonicalClaims,
            tip,
            None,
            NonZeroUsize::new(256).unwrap(),
            &EvalBudget::unbounded(),
        )
        .unwrap()
        .rows
        .len()
}

/// Memories committed before the daemon first starts, and memories committed while it runs, reach the canonical-claim source descriptors through the daemon's scheduled maintenance alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn the_running_daemon_publishes_memories_from_before_and_after_it_started() {
    let data = tempfile::tempdir().unwrap();
    let kernel_root = data.path().join("eidnara").join("context").join("kernel");
    const SCOPE: &str = "project:seeded";
    {
        let seed = KernelStore::open(&kernel_root).unwrap();
        seed.commit(
            kernel::CommitIntent {
                producer: "test".to_string(),
                operation_key: "seed".to_string(),
                request_digest: "a".repeat(64),
                actor: "test".to_string(),
                cause: "seed".to_string(),
            },
            |envelope| {
                envelope.insert_domain(kernel::DomainSpec {
                    domain_id: "memory".to_string(),
                    object_id: "domain:memory".to_string(),
                    name: "memory".to_string(),
                    source_kind: "kernel_route".to_string(),
                    source_id: "domain:memory".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                envelope.insert_scope(kernel::ScopeSpec {
                    scope_id: SCOPE.to_string(),
                    object_id: SCOPE.to_string(),
                    source_id: SCOPE.to_string(),
                    domain_id: "memory".to_string(),
                    source_kind: "kernel_route".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                    terms: vec![kernel::ScopeTermSpec {
                        dimension: kernel::Dimension::Project.as_str().to_string(),
                        operator: "exact".to_string(),
                        exact_value: Some("b".repeat(64)),
                        ..kernel::ScopeTermSpec::default()
                    }],
                })?;
                for object in ["before-1", "before-2", "before-3"] {
                    envelope.insert_decision(seed_decision(object, SCOPE))?;
                    admitted(envelope, object)?;
                }
                Ok(String::new())
            },
        )
        .unwrap();
    }

    let daemon = KernelDaemon::start_with(support::kernel_daemon::StartOptions {
        data: Some(data),
        claim_sources: true,
        ..support::kernel_daemon::StartOptions::default()
    })
    .await;
    let store = daemon.store();
    let started = Instant::now();
    while claim_descriptor_count(&store) < 3 {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "maintenance did not publish the memories that predate it"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(claim_descriptor_count(&store), 3);

    store
        .commit(
            kernel::CommitIntent {
                producer: "test".to_string(),
                operation_key: "later".to_string(),
                request_digest: "b".repeat(64),
                actor: "test".to_string(),
                cause: "later".to_string(),
            },
            |envelope| {
                envelope.insert_decision(seed_decision("after-1", SCOPE))?;
                admitted(envelope, "after-1")?;
                Ok(String::new())
            },
        )
        .unwrap();
    let started = Instant::now();
    while claim_descriptor_count(&store) < 4 {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "maintenance did not publish a memory committed while it ran"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(claim_descriptor_count(&store), 4);
    let owner = daemon.handler().search_lifecycle().unwrap();
    assert_eq!(
        owner.claim_progress(),
        daemon::claim_sources::ClaimProgress::Changes
    );
    assert!(
        store
            .outbox_consumer_checkpoint(daemon::claim_sources::CLAIM_CONSUMER)
            .unwrap()
            .is_some()
    );
    daemon.shutdown().await;
    assert_eq!(
        store
            .outbox_consumer_checkpoint(daemon::claim_sources::CLAIM_CONSUMER)
            .unwrap(),
        None,
        "a clean stop removes the caught-up claim consumer"
    );
}

/// A source backlog several scan pages long advances a bounded page per claim slice while lifecycle slices keep running between them.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_large_source_backlog_shares_the_maintenance_loop_with_lifecycle_slices() {
    let data = tempfile::tempdir().unwrap();
    let kernel_root = data.path().join("eidnara").join("context").join("kernel");
    const SCOPE: &str = "project:backlog";
    const DECISIONS: usize = 200;
    {
        let seed = KernelStore::open(&kernel_root).unwrap();
        seed.commit(
            kernel::CommitIntent {
                producer: "test".to_string(),
                operation_key: "seed".to_string(),
                request_digest: "a".repeat(64),
                actor: "test".to_string(),
                cause: "seed".to_string(),
            },
            |envelope| {
                envelope.insert_domain(kernel::DomainSpec {
                    domain_id: "memory".to_string(),
                    object_id: "domain:memory".to_string(),
                    name: "memory".to_string(),
                    source_kind: "kernel_route".to_string(),
                    source_id: "domain:memory".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                envelope.insert_scope(kernel::ScopeSpec {
                    scope_id: SCOPE.to_string(),
                    object_id: SCOPE.to_string(),
                    source_id: SCOPE.to_string(),
                    domain_id: "memory".to_string(),
                    source_kind: "kernel_route".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                    terms: vec![kernel::ScopeTermSpec {
                        dimension: kernel::Dimension::Project.as_str().to_string(),
                        operator: "exact".to_string(),
                        exact_value: Some("c".repeat(64)),
                        ..kernel::ScopeTermSpec::default()
                    }],
                })?;
                for index in 0..DECISIONS {
                    let object = format!("backlog-{index:03}");
                    envelope.insert_decision(seed_decision(&object, SCOPE))?;
                    admitted(envelope, &object)?;
                }
                Ok(String::new())
            },
        )
        .unwrap();
    }

    // The runner starts paused, so the tap observes every claim slice of the backlog.
    let daemon = KernelDaemon::start_in(data, None).await;
    let started = Instant::now();
    let owner = loop {
        if let Some(owner) = daemon.handler().search_lifecycle() {
            break owner;
        }
        assert!(started.elapsed() < Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(1)).await;
    };
    let observed = Arc::new(std::sync::Mutex::new(Vec::new()));
    let tap_owner = Arc::downgrade(&owner);
    let tap_observed = Arc::clone(&observed);
    owner.tap_slice_events_for_test(move |event| {
        if let SliceEvent::Waiting { .. } = event
            && let Some(owner) = tap_owner.upgrade()
        {
            tap_observed.lock().unwrap().push(owner.claim_progress());
        }
    });
    daemon.handler().resume_claim_sources_for_test();
    let store = daemon.store();
    while claim_descriptor_count(&store) < DECISIONS {
        assert!(
            started.elapsed() < Duration::from_secs(120),
            "the backlog did not drain"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(claim_descriptor_count(&store), DECISIONS);
    let observed = observed.lock().unwrap().clone();
    assert!(
        observed.iter().any(|progress| matches!(
            progress,
            daemon::claim_sources::ClaimProgress::Bootstrap { after: Some(_), .. }
        )),
        "a lifecycle slice ran while the scan was mid-backlog: {observed:?}"
    );
    daemon.shutdown().await;
}

/// Installed records alone register the projection: the running daemon records the first build, reaches Current over the memories the claim-source runner published, and a restart serves the registered family without a request until the rebuild that its slice loop records for the dead catch-up hold is selected. A memory committed after the restart reaches the projection by that rebuild or by the new family's catch-up.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn installed_records_register_the_projection_and_a_restart_resumes_it() {
    let data = tempfile::tempdir().unwrap();
    let home = data.path().to_owned();
    let kernel_root = home.join("eidnara").join("context");
    {
        let seed = KernelStore::open(kernel_root.join("kernel")).unwrap();
        seed_memories(
            &seed,
            "project:registered",
            &["registered-1", "registered-2"],
        );
        drop(seed);
    }
    let incarnation = kernel_incarnation_id(&kernel_root);
    let identity = identity(&incarnation);
    write_records(
        &home,
        &manifest_json(&identity, &ProjectionHook::ALL),
        &campaign_json(&identity),
    );
    // One handle polls the record: `read` takes no lock, while each `open` takes the directory's flock and can refuse a daemon write that spends an episode of the record's allowance.
    let lifecycle = support::flock::open_lifecycle(&home);
    let daemon = KernelDaemon::start_with(support::kernel_daemon::StartOptions {
        data: Some(data),
        claim_sources: true,
        ..support::kernel_daemon::StartOptions::default()
    })
    .await;
    let started = Instant::now();
    let current = loop {
        if let ControlState::Current(intent) = lifecycle.read() {
            break intent;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "installed records did not register a current projection"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert_eq!(current.cause, Cause::Registration);
    assert_eq!(
        current.consumer.consumer_id,
        daemon::search_lifecycle_owner::REGISTERED_CONSUMER
    );
    // The claim-source runner publishes the seeded memories in batched commits that may land after the registration build; the Current family catches up to them in later slices while this daemon runs.
    let owner = daemon.handler().search_lifecycle().unwrap();
    loop {
        let reader = tokio::task::spawn_blocking({
            let owner = Arc::clone(&owner);
            move || owner.pin(&slice_budget())
        })
        .await
        .unwrap()
        .unwrap();
        let live = reader
            .projection()
            .read(|conn| {
                retrieval::eligibility::live_candidates(conn, None, NonZeroUsize::new(64).unwrap())
            })
            .unwrap();
        if live.len() >= 2 {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the registered projection never caught up to the published memories: {live:?}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(owner);
    let data = daemon.shutdown_keeping_data().await;

    let restarted = KernelDaemon::start_with(support::kernel_daemon::StartOptions {
        data: Some(data),
        claim_sources: true,
        ..support::kernel_daemon::StartOptions::default()
    })
    .await;
    let started = Instant::now();
    let owner = loop {
        if let Some(owner) = restarted.handler().search_lifecycle() {
            break owner;
        }
        assert!(started.elapsed() < Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    let reader = loop {
        let pinned = tokio::task::spawn_blocking({
            let owner = Arc::clone(&owner);
            move || owner.pin(&slice_budget())
        })
        .await
        .unwrap();
        if let Ok(reader) = pinned {
            break reader;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the restarted daemon did not resume its current projection"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    // The first daemon's catch-up hold died with its lease, so the restarted daemon's slice loop may already have selected the replacement it records through the next consumer; the record match below names which family this is.
    let consumer = reader.consumer().consumer_id.clone();
    assert!(
        consumer == daemon::search_lifecycle_owner::REGISTERED_CONSUMER
            || consumer == "search-projection-1",
        "the restarted daemon pinned {consumer}"
    );
    // The resumed projection still serves the memories the first daemon caught up to.
    loop {
        let live = reader
            .projection()
            .read(|conn| {
                retrieval::eligibility::live_candidates(conn, None, NonZeroUsize::new(64).unwrap())
            })
            .unwrap();
        if live.len() >= 2 {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the projection never served the published memories: {live:?}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(reader);
    // A slice has opened the family by now. The record is the registered one, read ahead of the recording that follows that slice, or its replacement, which the slice asked for.
    let settled = loop {
        match lifecycle.read() {
            ControlState::Intent(_) => {}
            state => break state,
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the restart's replacement did not complete"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    match settled {
        ControlState::Current(resumed) if resumed.attempt_id == current.attempt_id => {
            assert_eq!(
                resumed, current,
                "the restart resumed the registered record unchanged"
            );
        }
        ControlState::Current(replacing) => {
            assert_eq!(replacing.cause, Cause::CatchUpHoldLost);
            assert_eq!(replacing.attempt_id, "rebuild-search-projection-1");
            assert_eq!(replacing.consumer.consumer_id, "search-projection-1");
            assert_eq!(
                Some(&replacing.selected_generation),
                current.staged_seed_digest.as_ref()
            );
        }
        other => panic!("the restart left {other:?}"),
    }
    // The registered family's catch-up hold died with the first daemon's lease, so the slice loop records a rebuild on its own, and a memory committed after the restart is served behind it.
    restarted
        .store()
        .commit(
            kernel::CommitIntent {
                producer: "test".to_string(),
                operation_key: "seed:after-restart".to_string(),
                request_digest: "c".repeat(64),
                actor: "test".to_string(),
                cause: "seed".to_string(),
            },
            |envelope| {
                envelope.insert_decision(seed_decision("after-restart-1", "project:registered"))?;
                admitted(envelope, "after-restart-1")?;
                Ok(String::new())
            },
        )
        .unwrap();
    let rebuilt = loop {
        if let ControlState::Current(intent) = lifecycle.read()
            && intent.attempt_id != current.attempt_id
        {
            break intent;
        }
        assert!(
            started.elapsed() < Duration::from_secs(120),
            "the restarted daemon did not rebuild its trailing projection"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert_eq!(rebuilt.cause, Cause::CatchUpHoldLost);
    assert_eq!(
        rebuilt.selected_generation,
        current.staged_seed_digest.unwrap()
    );
    loop {
        let pinned = tokio::task::spawn_blocking({
            let owner = Arc::clone(&owner);
            move || owner.pin(&slice_budget())
        })
        .await
        .unwrap();
        if let Ok(reader) = pinned {
            let bounds = RetrievalBounds {
                max_probes: NonZeroUsize::new(4).unwrap(),
                scan_rows: NonZeroUsize::new(8).unwrap(),
                max_accepted: NonZeroUsize::new(8).unwrap(),
                batch_rows: NonZeroUsize::new(8).unwrap(),
                qualifying_matches: NonZeroUsize::new(8).unwrap(),
                rank_budget: NonZeroUsize::new(16).unwrap(),
            };
            // Only `after-restart-1`'s summary holds `restart`; its canonical claim and promoted memory are two descriptors, none shared with the registered memories. The replacement may be selected before the commit and reach it by catch-up, so the wait is for those descriptors.
            let restarted = lexical_objects(&reader, "restart", bounds);
            if restarted.len() >= 2 {
                assert_eq!(reader.consumer().consumer_id, rebuilt.consumer.consumer_id);
                let registered = lexical_objects(&reader, "registered", bounds);
                assert_eq!(restarted.len(), 2, "{restarted:?}");
                assert_eq!(registered.len(), 4, "{registered:?}");
                assert!(
                    restarted.iter().all(|object| !registered.contains(object)),
                    "the memory committed after the restart is indexed"
                );
                break;
            }
        }
        assert!(
            started.elapsed() < Duration::from_secs(120),
            "the rebuilt projection never served the memory committed after the restart"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    restarted.shutdown().await;
}

fn seed_memories(store: &KernelStore, scope: &str, objects: &[&str]) {
    store
        .commit(
            kernel::CommitIntent {
                producer: "test".to_string(),
                operation_key: format!("seed:{scope}"),
                request_digest: "d".repeat(64),
                actor: "test".to_string(),
                cause: "seed".to_string(),
            },
            |envelope| {
                envelope.insert_domain(kernel::DomainSpec {
                    domain_id: "memory".to_string(),
                    object_id: "domain:memory".to_string(),
                    name: "memory".to_string(),
                    source_kind: "kernel_route".to_string(),
                    source_id: "domain:memory".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                envelope.insert_scope(kernel::ScopeSpec {
                    scope_id: scope.to_string(),
                    object_id: scope.to_string(),
                    source_id: scope.to_string(),
                    domain_id: "memory".to_string(),
                    source_kind: "kernel_route".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                    terms: vec![kernel::ScopeTermSpec {
                        dimension: kernel::Dimension::Project.as_str().to_string(),
                        operator: "exact".to_string(),
                        exact_value: Some("e".repeat(64)),
                        ..kernel::ScopeTermSpec::default()
                    }],
                })?;
                for object in objects {
                    envelope.insert_decision(seed_decision(object, scope))?;
                    admitted(envelope, object)?;
                }
                Ok(String::new())
            },
        )
        .unwrap();
}

/// Records that deny the bootstrap hook register nothing, whatever the slice loop retries.
#[test]
fn records_that_deny_the_bootstrap_register_nothing() {
    use daemon::projection_lifecycle::IntentRefusal;

    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    let enabled: Vec<_> = ProjectionHook::ALL
        .iter()
        .copied()
        .filter(|hook| *hook != ProjectionHook::EmbeddingBootstrap)
        .collect();
    let mut stale = identity.clone();
    stale.generation_epoch += 1;
    let mut failed = campaign_json(&identity);
    failed["harness_runs"]["pi"] = serde_json::json!({"outcome": "failed"});
    let owner = owner(home, &corpus.kernel);
    for (case, manifest, campaign) in [
        (
            "bootstrap hook disabled",
            manifest_json(&identity, &enabled),
            campaign_json(&identity),
        ),
        (
            "stale identity",
            manifest_json(&stale, &ProjectionHook::ALL),
            campaign_json(&stale),
        ),
        (
            "failed harness run",
            manifest_json(&identity, &ProjectionHook::ALL),
            failed,
        ),
    ] {
        write_records(home, &manifest, &campaign);
        owner.run_slice(&slice_budget());
        assert!(
            owner.register_projection(now(), &slice_budget()).is_err(),
            "{case}"
        );
        assert_eq!(control(home), ControlState::Absent, "{case}");
        assert!(
            owner
                .admission()
                .gate()
                .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Dispatch)
                .is_err(),
            "{case}"
        );
    }
    // A malformed manifest is refused as absent approval.
    std::fs::write(home.join("search-admission/runtime-manifest.json"), b"{").unwrap();
    assert!(matches!(
        owner.register_projection(now(), &slice_budget()),
        Err(BuildError::Intent(IntentRefusal::Denied(
            Denial::NoManifest
        )))
    ));
    assert_eq!(control(home), ControlState::Absent);
}

#[test]
fn a_registration_takes_the_largest_allowance_the_installed_limits_bound() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("retry_attempts", 2)]),
        &campaign_json(&identity),
    );
    let owner = owner(home, &corpus.kernel);
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Unregistered
    ));
    owner.register_projection(now(), &slice_budget()).unwrap();
    match control(home) {
        ControlState::Intent(intent) => assert_eq!(intent.episodes.allowance, 2),
        other => panic!("{other:?}"),
    }
}

/// Without installed records the daemon records nothing and hooks stay closed.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn absent_records_register_nothing() {
    let data = tempfile::tempdir().unwrap();
    let home = data.path().to_owned();
    let daemon = KernelDaemon::start_with(support::kernel_daemon::StartOptions {
        data: Some(data),
        claim_sources: true,
        ..support::kernel_daemon::StartOptions::default()
    })
    .await;
    let started = Instant::now();
    let owner = loop {
        if let Some(owner) = daemon.handler().search_lifecycle() {
            break owner;
        }
        assert!(started.elapsed() < Duration::from_secs(10));
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    let refused = tokio::task::spawn_blocking({
        let owner = Arc::clone(&owner);
        move || owner.register_projection(now(), &slice_budget())
    })
    .await
    .unwrap();
    assert!(refused.is_err(), "{refused:?}");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(control(&home), ControlState::Absent);
    assert_eq!(
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBackfill, EntryPoint::Dispatch)
            .unwrap_err(),
        Denial::NoManifest
    );
    daemon.shutdown().await;
}

/// A daemon over installed records, Current over two seeded memories with the claim-source runner paused, and a route bound with harness `cli` for the operator surface.
async fn operator_daemon() -> (KernelDaemon, host_runtime::RouteHandle, std::path::PathBuf) {
    operator_daemon_with(&[]).await
}

async fn operator_daemon_with(
    limits: &[(&str, u64)],
) -> (KernelDaemon, host_runtime::RouteHandle, std::path::PathBuf) {
    let data = tempfile::tempdir().unwrap();
    let home = data.path().to_owned();
    let kernel_root = home.join("eidnara").join("context");
    {
        let seed = KernelStore::open(kernel_root.join("kernel")).unwrap();
        seed_memories(&seed, "project:operator", &["operator-1", "operator-2"]);
        drop(seed);
    }
    let identity = identity(&kernel_incarnation_id(&kernel_root));
    write_records(
        &home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, limits),
        &campaign_json(&identity),
    );
    let daemon = KernelDaemon::start_with(support::kernel_daemon::StartOptions {
        data: Some(data),
        claim_sources: true,
        ..support::kernel_daemon::StartOptions::default()
    })
    .await;
    let route = daemon.bind_another(2, "cli").await;
    let status = operator_status(&daemon, route).await;
    let started = Instant::now();
    let mut status = status;
    while status["record"]["state"] != "current" {
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the projection never reached Current: {status}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
        status = operator_status(&daemon, route).await;
    }
    daemon.handler().pause_claim_sources_for_test();
    let consumer = status["record"]["consumer_id"]
        .as_str()
        .expect("a Current record names its consumer")
        .to_owned();
    reaches_the_tip(&daemon, &consumer).await;
    (daemon, route, home)
}

/// Polls until `consumer`'s checkpoint is the kernel tip. A disable deregisters its consumer only at the tip, and a rebuild's retirement commit lands after the record turns Current.
async fn reaches_the_tip(daemon: &KernelDaemon, consumer: &str) {
    let store = daemon.store();
    let started = Instant::now();
    while store.outbox_consumer_checkpoint(consumer).unwrap() != Some(store.tip().unwrap()) {
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the Current family's consumer never reached the kernel tip, so a disable would answer that the consumer has not reached the commit-log tip"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn operator_call(
    daemon: &KernelDaemon,
    route: host_runtime::RouteHandle,
    method: &str,
    body: Value,
) -> Value {
    daemon
        .call_on(
            route,
            support::kernel_daemon::envelope(method, daemon.project(), body),
        )
        .await
}

async fn operator_status(daemon: &KernelDaemon, route: host_runtime::RouteHandle) -> Value {
    operator_call(
        daemon,
        route,
        "search.lifecycle.status",
        serde_json::json!({}),
    )
    .await
}

/// Polls the operator status until its record is Current under `consumer`.
async fn current_under(
    daemon: &KernelDaemon,
    route: host_runtime::RouteHandle,
    consumer: &str,
) -> Value {
    let started = Instant::now();
    loop {
        let status = operator_status(daemon, route).await;
        if status["record"]["state"] == "current" && status["record"]["consumer_id"] == consumer {
            return status;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the record never became Current under {consumer}: {status}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// The operator surface drives the lifecycle record through a `cli` route: a rebuild of the Current family completes through the next consumer under `OperatorRequest`, a disable closes admission and leaves a Disabled record with its consumer deregistered, and only an authorized recovery brings the projection back, through a new consumer. Requests that do not apply to the record answer a terminal and change nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn the_operator_surface_rebuilds_disables_and_recovers_the_projection() {
    let (daemon, route, _home) = operator_daemon().await;
    let status = operator_status(&daemon, route).await;
    assert_eq!(status["kind"], "status");
    assert_eq!(status["admission"]["state"], "admitted", "{status}");
    assert_eq!(status["record"]["cause"], "Registration");
    let empty = serde_json::json!({});

    let rebuilt = operator_call(&daemon, route, "search.lifecycle.rebuild", empty.clone()).await;
    assert_eq!(rebuilt["kind"], "recorded", "{rebuilt}");
    assert_eq!(rebuilt["attempt_id"], "rebuild-search-projection-1");
    let current = current_under(&daemon, route, "search-projection-1").await;
    assert_eq!(current["record"]["cause"], "OperatorRequest");
    reaches_the_tip(&daemon, "search-projection-1").await;
    assert_eq!(
        operator_call(
            &daemon,
            route,
            "search.lifecycle.recover",
            serde_json::json!({ "authorization_ref": "operator:early" }),
        )
        .await["terminal"],
        "not_disabled"
    );
    assert_eq!(
        operator_call(
            &daemon,
            route,
            "search.lifecycle.abandon",
            serde_json::json!({ "operator_id": "op", "reason": "nothing pending" }),
        )
        .await["terminal"],
        "nothing_to_abandon"
    );

    let disabled = operator_call(&daemon, route, "search.lifecycle.disable", empty.clone()).await;
    assert_eq!(disabled["kind"], "disabled", "{disabled}");
    assert_eq!(disabled["record"]["state"], "disabled");
    assert_eq!(disabled["record"]["consumer_id"], "search-projection-1");
    assert_eq!(disabled["record"]["deregistered"], true);
    let status = operator_status(&daemon, route).await;
    assert_eq!(status["admission"]["state"], "refused", "{status}");
    assert_eq!(
        operator_call(&daemon, route, "search.lifecycle.rebuild", empty.clone()).await["terminal"],
        "not_current"
    );
    let malformed = operator_call(
        &daemon,
        route,
        "search.lifecycle.recover",
        serde_json::json!({ "authorization_ref": "not a reference" }),
    )
    .await;
    assert_eq!(malformed["terminal"], "refused", "{malformed}");
    assert!(matches!(
        daemon
            .outcome_on(
                route,
                support::kernel_daemon::envelope(
                    "search.lifecycle.disable",
                    daemon.project(),
                    serde_json::json!({ "extra": true }),
                ),
            )
            .await,
        daemon::dispatch::PreparedOutcome::Error { ref code, .. } if code == "invalid_params"
    ));
    assert_eq!(
        operator_status(&daemon, route).await["record"]["state"],
        "disabled"
    );

    let recovered = operator_call(
        &daemon,
        route,
        "search.lifecycle.recover",
        serde_json::json!({ "authorization_ref": "operator:ticket-1" }),
    )
    .await;
    assert_eq!(recovered["kind"], "recorded", "{recovered}");
    assert_eq!(recovered["attempt_id"], "recovery-search-projection-2");
    let current = current_under(&daemon, route, "search-projection-2").await;
    assert_eq!(current["record"]["transition"], "AuthorizedRecovery");
    assert_eq!(current["record"]["cause"], "DisabledRecovery");
    assert_eq!(current["admission"]["state"], "admitted", "{current}");
    daemon.shutdown().await;
}

/// Dropping one status request per blocking-pool thread exposes pool exhaustion if cancelled tip reads keep waiting for held kernel readers.
#[test]
fn a_cancelled_status_request_stops_waiting_for_a_kernel_reader() {
    const BLOCKING_THREADS: usize = 16;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(3)
        .max_blocking_threads(BLOCKING_THREADS)
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let (daemon, route, _home) = operator_daemon().await;
        let kernel = daemon.store();
        let held = Arc::new(std::sync::Barrier::new(2));
        let (release, released) = std::sync::mpsc::channel::<()>();
        let holder = std::thread::spawn({
            let (kernel, held) = (Arc::clone(&kernel), Arc::clone(&held));
            move || {
                kernel.with_readers_held_for_test(|| {
                    held.wait();
                    let _ = released.recv_timeout(Duration::from_secs(60));
                });
            }
        });
        tokio::task::block_in_place(|| held.wait());
        for _ in 0..BLOCKING_THREADS {
            // The timeout drops the request's future while its tip read waits for a reader.
            let answered = tokio::time::timeout(
                Duration::from_millis(250),
                operator_status(&daemon, route),
            )
            .await;
            assert!(
                answered.is_err(),
                "a status answered while every kernel reader was held: {answered:?}"
            );
        }
        let probe = tokio::time::timeout(
            Duration::from_secs(5),
            tokio::task::spawn_blocking(|| ()),
        )
        .await;
        release.send(()).unwrap();
        holder.join().unwrap();
        assert!(
            probe.is_ok(),
            "the tip reads of {BLOCKING_THREADS} dropped status requests still hold the blocking pool"
        );
        let status = operator_status(&daemon, route).await;
        assert_eq!(
            status["progress"]["tip"],
            serde_json::json!(kernel.tip().unwrap()),
            "{status}"
        );
        daemon.shutdown().await;
    });
}

/// A commit that lands before the disable deregisters its consumer leaves the consumer pending, since a default disable never abandons. The operator's audited abandonment releases it, a retry after a lost answer runs the disable's cleanup, and the record ends deregistered.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_operator_abandonment_releases_a_consumer_the_disable_left_pending() {
    let (daemon, route, _home) = operator_daemon().await;
    let owner = daemon.handler().search_lifecycle().unwrap();
    let consumer = leave_the_disable_pending(&daemon, route).await;

    // The first abandonment commits and its answer is lost before the disable's cleanup runs; the retry finds the consumer released and completes the cleanup.
    let first = owner
        .abandon_disabled_consumer(
            "operator-1",
            "the tip outran the disable",
            1,
            &slice_budget(),
        )
        .unwrap()
        .expect("an eligible record");
    assert_eq!(first.consumer_id, consumer);
    assert!(
        first.settled.is_none(),
        "the disable's cleanup is still to run"
    );
    assert!(
        daemon
            .store()
            .outbox_consumer_checkpoint(&consumer)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        operator_status(&daemon, route).await["record"]["deregistered"],
        false
    );
    let abandon =
        serde_json::json!({ "operator_id": "operator-1", "reason": "the tip outran the disable" });
    let abandoned =
        operator_call(&daemon, route, "search.lifecycle.abandon", abandon.clone()).await;
    assert_eq!(abandoned["kind"], "abandoned", "{abandoned}");
    assert_eq!(abandoned["consumer_id"], consumer.as_str());
    assert_eq!(abandoned["record"]["deregistered"], true, "{abandoned}");
    assert!(
        daemon
            .store()
            .outbox_consumer_checkpoint(&consumer)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        operator_call(&daemon, route, "search.lifecycle.abandon", abandon).await["terminal"],
        "nothing_to_abandon",
        "a deregistered record leaves nothing to abandon"
    );
    daemon.shutdown().await;
}

/// An abandonment and an authorized recovery over the same Disabled record serialize on the manager. A recorded authorized recovery survives abandonment cleanup; a refused recovery leaves the record deregistered.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_abandonment_serializes_with_a_concurrent_authorized_recovery() {
    let (daemon, route, _home) = operator_daemon().await;
    let owner = daemon.handler().search_lifecycle().unwrap();
    let consumer = leave_the_disable_pending(&daemon, route).await;
    type Recovered = Result<Option<String>, String>;
    let recovery: Arc<std::sync::Mutex<Option<Recovered>>> = Arc::default();
    owner.tap_slice_events_for_test({
        let owner = Arc::downgrade(&owner);
        let recovery = Arc::clone(&recovery);
        move |event| {
            if !matches!(event, SliceEvent::AbandonmentAuthorized) {
                return;
            }
            let Some(owner) = owner.upgrade() else {
                return;
            };
            let recovered = owner
                .request_authorized_recovery(
                    "operator:race",
                    now(),
                    &budget(Duration::from_millis(500)),
                )
                .map(|recorded| recorded.map(|recorded| recorded.intent.attempt_id))
                .map_err(|error| error.to_string());
            *recovery.lock().unwrap() = Some(recovered);
        }
    });
    let abandoned = operator_call(
        &daemon,
        route,
        "search.lifecycle.abandon",
        serde_json::json!({ "operator_id": "operator-1", "reason": "the tip outran the disable" }),
    )
    .await;
    let recovered = recovery
        .lock()
        .unwrap()
        .take()
        .expect("the tap observed the abandonment");
    let status = operator_status(&daemon, route).await;
    match recovered {
        Ok(Some(attempt_id)) => {
            assert_ne!(
                status["record"]["state"], "disabled",
                "the cleanup persisted a Disabled record over the recovery: {status}"
            );
            assert_eq!(status["record"]["attempt_id"], attempt_id, "{status}");
        }
        Ok(None) => panic!("the record was Disabled when the recovery read it: {status}"),
        Err(refusal) => {
            assert_eq!(abandoned["kind"], "abandoned", "{abandoned}");
            assert_eq!(abandoned["consumer_id"], consumer.as_str());
            assert_eq!(
                status["record"]["deregistered"], true,
                "recovery refused ({refusal}) and the abandonment's cleanup incomplete: {status}"
            );
        }
    }
    daemon.shutdown().await;
}

/// An abandonment waits for the disable to release the local family: a disable a pinned reader holds back leaves the consumer registered with no recorded prefix, and the abandonment answers `nothing_to_abandon` and releases nothing. Once the reader is gone, the disable completes, and a retried recovery under the same reference reports the recovery already recorded.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_abandonment_waits_for_the_local_release_and_retries_replay() {
    let (daemon, route, _home) = operator_daemon().await;
    let owner = daemon.handler().search_lifecycle().unwrap();
    let reader = tokio::task::spawn_blocking({
        let owner = Arc::clone(&owner);
        move || owner.pin(&slice_budget())
    })
    .await
    .unwrap()
    .unwrap();
    let held = operator_call(
        &daemon,
        route,
        "search.lifecycle.disable",
        serde_json::json!({}),
    )
    .await;
    assert_eq!(held["terminal"], "refused", "{held}");
    let status = operator_status(&daemon, route).await;
    assert_eq!(status["record"]["state"], "disabled", "{status}");
    assert_eq!(status["record"]["through"], Value::Null);
    let consumer = status["record"]["consumer_id"].as_str().unwrap().to_owned();
    let early = operator_call(
        &daemon,
        route,
        "search.lifecycle.abandon",
        serde_json::json!({ "operator_id": "operator-1", "reason": "too early" }),
    )
    .await;
    assert_eq!(early["terminal"], "nothing_to_abandon", "{early}");
    assert!(
        daemon
            .store()
            .outbox_consumer_checkpoint(&consumer)
            .unwrap()
            .is_some()
    );
    drop(reader);
    let disabled = operator_call(
        &daemon,
        route,
        "search.lifecycle.disable",
        serde_json::json!({}),
    )
    .await;
    assert_eq!(disabled["record"]["deregistered"], true, "{disabled}");

    let recover = serde_json::json!({ "authorization_ref": "operator:ticket-2" });
    let first = operator_call(&daemon, route, "search.lifecycle.recover", recover.clone()).await;
    assert_eq!(
        (first["kind"].as_str(), &first["replayed"]),
        (Some("recorded"), &Value::Bool(false)),
        "{first}"
    );
    let retried = operator_call(&daemon, route, "search.lifecycle.recover", recover).await;
    if retried["kind"] == "recorded" {
        assert_eq!(retried["replayed"], true, "{retried}");
        assert_eq!(retried["attempt_id"], first["attempt_id"]);
    } else {
        // The slice loop may already have completed the recovery.
        assert_eq!(retried["terminal"], "not_disabled", "{retried}");
    }
    let other = operator_call(
        &daemon,
        route,
        "search.lifecycle.recover",
        serde_json::json!({ "authorization_ref": "operator:another" }),
    )
    .await;
    assert_eq!(other["terminal"], "not_disabled", "{other}");
    daemon.shutdown().await;
}

/// An operator rebuild of a record that is not Current answers `not_current` and leaves the idle slice loop asleep until its own idle period ends.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_rebuild_of_a_record_that_is_not_current_leaves_the_slice_loop_idle() {
    let (daemon, route, _home) = operator_daemon().await;
    let disabled = operator_call(
        &daemon,
        route,
        "search.lifecycle.disable",
        serde_json::json!({}),
    )
    .await;
    assert_eq!(disabled["kind"], "disabled", "{disabled}");
    let owner = daemon.handler().search_lifecycle().unwrap();
    let (events, mut observed) = tokio::sync::mpsc::unbounded_channel();
    owner.tap_slice_events_for_test(move |event| {
        let idle = match event {
            SliceEvent::Idle => true,
            SliceEvent::Waiting { .. } => false,
            _ => return,
        };
        let _ = events.send(idle);
    });
    // The loop enters its next idle wait within one idle period, and the window below ends well before that wait does.
    let idle = tokio::time::timeout(daemon::search_lifecycle_owner::SLICE_IDLE * 3, async {
        while observed.recv().await != Some(true) {}
    })
    .await;
    assert!(idle.is_ok(), "the slice loop never entered its idle wait");
    let answer = operator_call(
        &daemon,
        route,
        "search.lifecycle.rebuild",
        serde_json::json!({}),
    )
    .await;
    assert_eq!(answer["terminal"], "not_current", "{answer}");
    let woke = tokio::time::timeout(Duration::from_secs(1), async {
        while observed.recv().await != Some(false) {}
    })
    .await;
    assert!(
        woke.is_err(),
        "a rebuild that recorded nothing started a slice"
    );
    daemon.shutdown().await;
}

async fn leave_the_disable_pending(
    daemon: &KernelDaemon,
    route: host_runtime::RouteHandle,
) -> String {
    let owner = daemon.handler().search_lifecycle().unwrap();
    let store = daemon.store();
    let mut committed = false;
    let pending = owner
        .disable(&slice_budget(), &mut move |event| {
            if event == DisableEvent::BeforeDeregister && !committed {
                committed = true;
                let intent = daemon::kernel_route_fixtures::intent("outrun-the-disable");
                store.commit(intent, |_| Ok(String::new())).unwrap();
            }
        })
        .await;
    assert!(
        matches!(
            pending,
            Err(BuildError::Kernel(kernel::KernelError::ConsumerPending))
        ),
        "{pending:?}"
    );
    let status = operator_status(daemon, route).await;
    assert_eq!(status["record"]["state"], "disabled");
    assert_eq!(status["record"]["deregistered"], false, "{status}");
    assert!(status["record"]["through"].is_i64(), "{status}");
    let consumer = status["record"]["consumer_id"].as_str().unwrap().to_owned();
    assert!(
        daemon
            .store()
            .outbox_consumer_checkpoint(&consumer)
            .unwrap()
            .is_some()
    );
    consumer
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_operator_disable_completes_under_a_cleanup_bound_shorter_than_its_request() {
    let (daemon, route, _home) = operator_daemon_with(&[("B_recovery_ms", 10_000)]).await;
    let disabled = operator_call(
        &daemon,
        route,
        "search.lifecycle.disable",
        serde_json::json!({}),
    )
    .await;
    assert_eq!(disabled["kind"], "disabled", "{disabled}");
    assert_eq!(disabled["record"]["deregistered"], true, "{disabled}");
    daemon.shutdown().await;
}

/// An abandonment behind the cleanup envelope's end releases the consumer with its source hold and marks the record in the same call, without the disable's cleanup: it answers so also where the admission records, which that cleanup reads, cannot be read. The consumer is the one the record names, which a rebuild has given another name than a first registration's, and the commit is keyed by it. The answer holds the consumer's id and the record alone, and the stored record is the one that stood, marked. An authorized recovery is then recorded, and a retry finds nothing to abandon.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_abandonment_after_the_cleanup_envelope_ends_releases_the_consumer_and_marks_the_record()
{
    let (daemon, route, home) = operator_daemon_with(&[("B_recovery_ms", 6_000)]).await;
    let rebuild = serde_json::json!({});
    let rebuilt = operator_call(&daemon, route, "search.lifecycle.rebuild", rebuild).await;
    assert_eq!(rebuilt["kind"], "recorded", "{rebuilt}");
    current_under(&daemon, route, "search-projection-1").await;
    reaches_the_tip(&daemon, "search-projection-1").await;
    let consumer = leave_the_disable_pending(&daemon, route).await;
    assert_eq!(consumer, "search-projection-1");
    envelope_ends(&home).await;
    assert!(live_source_holds(&home, &consumer) > 0);
    let ControlState::Disabled(mut marked) = control(&home) else {
        panic!("a Disabled record");
    };
    marked.deregistered = true;
    let abandon =
        serde_json::json!({ "operator_id": "operator-1", "reason": "after the envelope" });
    let (records, aside) = (home.join(ADMISSION_DIR), home.join("records-aside"));
    std::fs::rename(&records, &aside).unwrap();
    let late = operator_call(&daemon, route, "search.lifecycle.abandon", abandon.clone()).await;
    std::fs::rename(&aside, &records).unwrap();
    let answer = serde_json::json!({
        "kind": "abandoned",
        "consumer_id": consumer,
        "record": {
            "state": "disabled",
            "consumer_id": consumer,
            "through": marked.through,
            "deregistered": true,
        },
    });
    assert_eq!(late, answer);
    assert_eq!(control(&home), ControlState::Disabled(marked));
    assert_eq!(
        daemon.store().outbox_consumer_checkpoint(&consumer),
        Ok(None)
    );
    assert_eq!(live_source_holds(&home, &consumer), 0);
    let keyed = "SELECT COUNT(*) FROM commit_log WHERE operation_key=?1";
    let keyed: i64 = kernel_rows(&home)
        .query_row(keyed, [format!("abandon-{consumer}")], |row| row.get(0))
        .unwrap();
    assert_eq!(keyed, 1);
    let retried = operator_call(&daemon, route, "search.lifecycle.abandon", abandon).await;
    assert_eq!(retried["terminal"], "nothing_to_abandon", "{retried}");
    // A slice of the daemon's that ran while the records were aside dropped the selection a recovery needs.
    let (owner, started) = (daemon.handler().search_lifecycle().unwrap(), Instant::now());
    while !matches!(owner.run_slice(&slice_budget()), SliceOutcome::Disabled) {
        assert!(started.elapsed() < Duration::from_secs(10));
    }
    let recovered = operator_call(
        &daemon,
        route,
        "search.lifecycle.recover",
        serde_json::json!({ "authorization_ref": "operator:after-expiry" }),
    )
    .await;
    assert_eq!(recovered["kind"], "recorded", "{recovered}");
    daemon.shutdown().await;
}

/// A call that starts inside the envelope and whose release waits for the kernel's writer into the envelope's last second marks the record, since that second is not enough for the cleanup.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_abandonment_whose_release_waits_into_the_last_second_marks_the_record() {
    let (daemon, route, home) = operator_daemon_with(&[("B_recovery_ms", 6_000)]).await;
    leave_the_disable_pending(&daemon, route).await;
    let owner = daemon.handler().search_lifecycle().unwrap();
    let last_second = envelope_end(&home) - 500;
    let (held, wait) = std::sync::mpsc::channel();
    let holder = std::thread::spawn({
        let store = daemon.store();
        move || {
            let _writer = store.hold_classification_change_for_test();
            held.send(()).unwrap();
            std::thread::sleep(until(last_second));
        }
    });
    wait.recv().unwrap();
    assert!(last_second - now() > 1_500, "the call starts inside");
    let abandoned = owner
        .abandon_disabled_consumer("operator-1", "a slow release", now(), &slice_budget())
        .unwrap()
        .expect("an eligible record");
    assert!(now() >= last_second);
    let ControlState::Disabled(marked) = control(&home) else {
        panic!("a Disabled record");
    };
    assert!(marked.deregistered);
    assert_eq!(abandoned.settled, Some(marked));
    holder.join().unwrap();
    daemon.shutdown().await;
}

/// A first call releases the consumer inside the envelope and the disable's cleanup does not run. A retry with over a second of the envelope left leaves that cleanup to run again. The retry behind the envelope's end marks the record and abandons nothing a second time; the next one finds nothing to abandon.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_late_retry_of_a_released_consumer_marks_the_record_and_abandons_once() {
    let (daemon, route, home) = operator_daemon_with(&[("B_recovery_ms", 6_000)]).await;
    let owner = daemon.handler().search_lifecycle().unwrap();
    let consumer = leave_the_disable_pending(&daemon, route).await;
    let first = owner
        .abandon_disabled_consumer("operator-1", "the first call", 1, &slice_budget())
        .unwrap()
        .expect("an eligible record");
    assert!(first.settled.is_none(), "it ran inside the envelope");
    let recorded = abandonments(&home, &consumer);
    assert_eq!(recorded.len(), 1);
    assert_eq!(
        operator_status(&daemon, route).await["record"]["deregistered"],
        false
    );
    // Another reason than the stored commit's: a retry that reached the commit would be refused as a conflict.
    let abandon = serde_json::json!({ "operator_id": "operator-1", "reason": "another call" });
    // Inside the envelope a retry runs the disable's cleanup, and one that cannot read the admission records is refused.
    let (records, aside) = (home.join(ADMISSION_DIR), home.join("records-aside"));
    std::fs::rename(&records, &aside).unwrap();
    let early = operator_call(&daemon, route, "search.lifecycle.abandon", abandon.clone()).await;
    std::fs::rename(&aside, &records).unwrap();
    assert_eq!(early["terminal"], "refused", "{early}");
    // Until one second ahead of the envelope's end a retry leaves the cleanup to run, as the first call did.
    let end = envelope_end(&home);
    tokio::time::sleep(until(end - 1_800)).await;
    let inside = owner
        .abandon_disabled_consumer("operator-1", "another call", now(), &slice_budget())
        .unwrap()
        .expect("an eligible record");
    let left = end - now();
    assert!(left > 1_100, "it ended inside, with {left} ms left");
    assert!(inside.settled.is_none(), "over a second was left");
    envelope_ends(&home).await;
    let retried = operator_call(&daemon, route, "search.lifecycle.abandon", abandon.clone()).await;
    assert_eq!(retried["kind"], "abandoned", "{retried}");
    assert_eq!(retried["consumer_id"], consumer.as_str());
    assert_eq!(retried["record"]["deregistered"], true, "{retried}");
    assert_eq!(abandonments(&home, &consumer), recorded);
    let again = operator_call(&daemon, route, "search.lifecycle.abandon", abandon).await;
    assert_eq!(again["terminal"], "nothing_to_abandon", "{again}");
    daemon.shutdown().await;
}

/// Nothing is released for a record of another kernel, for one with no cleanup envelope, or while another holder has the record's directory locked. A consumer registered again behind the abandonment that a retry replays is refused inside the envelope and behind its end, and behind the envelope's end a record of another kernel stays unmarked also where this kernel holds no such consumer.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_abandonment_settles_no_record_whose_consumer_it_cannot_tell_released() {
    let (daemon, route, home) = operator_daemon_with(&[("B_recovery_ms", 6_000)]).await;
    let owner = daemon.handler().search_lifecycle().unwrap();
    let store = daemon.store();
    let consumer = leave_the_disable_pending(&daemon, route).await;
    let stood = control(&home);
    let ControlState::Disabled(disabled) = &stood else {
        panic!("a Disabled record");
    };
    let abandon = serde_json::json!({ "operator_id": "operator-1", "reason": "released once" });
    let record = home.join("search-lifecycle/intent.json");
    let written = std::fs::read_to_string(&record).unwrap();
    // The refusal's reason for a record of these bytes, which stand unchanged behind it.
    let refusal = async |bytes: &str| {
        std::fs::write(&record, bytes).unwrap();
        let answer =
            operator_call(&daemon, route, "search.lifecycle.abandon", abandon.clone()).await;
        assert_eq!(answer["terminal"], "refused", "{answer}");
        assert_eq!(std::fs::read_to_string(&record).unwrap(), bytes);
        std::fs::write(&record, &written).unwrap();
        answer["reason"].as_str().unwrap().to_owned()
    };
    let kernel = &disabled.handoff.as_ref().unwrap().kernel_incarnation_id;
    let foreign = written.replace(kernel, &"0".repeat(32));
    let another_kernel = BuildError::from(retrieval::ProjectionError::IdentityMismatch).to_string();
    assert_eq!(refusal(&foreign).await, another_kernel);
    let mut bare: Value = serde_json::from_str(&written).unwrap();
    bare["episodes"] = Value::Null;
    let reason = refusal(&bare.to_string()).await;
    assert!(reason.contains("missing cleanup envelope"), "{reason}");
    let directory = std::fs::File::open(home.join("search-lifecycle")).unwrap();
    rustix::fs::flock(&directory, rustix::fs::FlockOperation::LockExclusive).unwrap();
    refusal(&written).await;
    drop(directory);
    assert_eq!(abandonments(&home, &consumer), []);

    let first = owner
        .abandon_disabled_consumer("operator-1", "released once", 1, &slice_budget())
        .unwrap()
        .expect("an eligible record");
    assert!(first.settled.is_none(), "it ran inside the envelope");
    let register = daemon::kernel_route_fixtures::intent("register-again");
    let registered = store.commit(register, |envelope| {
        envelope.register_outbox_consumer(&consumer, now())?;
        Ok(String::new())
    });
    registered.unwrap();
    let reason = refusal(&written).await;
    assert!(reason.contains("registered again"), "{reason}");
    assert!(envelope_end(&home) - now() > 1_500, "it ran inside");
    envelope_ends(&home).await;
    let reason = refusal(&written).await;
    assert!(reason.contains("registered again"), "{reason}");

    let release = daemon::kernel_route_fixtures::intent("release-again");
    let released = store.commit(release, |envelope| {
        let abandonment = kernel::ConsumerAbandonment {
            operator_id: "test".to_owned(),
            reason: "test".to_owned(),
            abandoned_at: 1,
            barrier_id: None,
        };
        envelope.abandon_outbox_consumer(&consumer, abandonment)?;
        Ok(String::new())
    });
    released.unwrap();
    assert_eq!(refusal(&foreign).await, another_kernel);
    daemon.shutdown().await;
}

/// The kernel is restored between an abandonment's snapshot and its commit. The call neither releases the restored kernel's consumer nor takes that kernel's word that the consumer is gone; the next call reads the restored history and settles the record.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_abandonment_is_refused_where_the_kernel_is_restored_behind_its_snapshot() {
    use std::os::unix::fs::PermissionsExt;
    let (daemon, route, home) = operator_daemon().await;
    let owner = daemon.handler().search_lifecycle().unwrap();
    let store = daemon.store();
    let consumer = leave_the_disable_pending(&daemon, route).await;
    let backups = tempfile::tempdir().unwrap();
    std::fs::set_permissions(backups.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let restore: Arc<std::sync::Mutex<Option<std::path::PathBuf>>> = Arc::default();
    owner.tap_slice_events_for_test({
        let (store, restore) = (Arc::clone(&store), Arc::clone(&restore));
        move |event| {
            if matches!(event, SliceEvent::AbandonmentAuthorized)
                && let Some(backup) = restore.lock().unwrap().take()
            {
                store.restore(&backup).unwrap();
            }
        }
    });
    let stood = control(&home);
    let abandon = || {
        let body = serde_json::json!({ "operator_id": "operator-1", "reason": "restored" });
        operator_call(&daemon, route, "search.lifecycle.abandon", body)
    };
    for released in [false, true] {
        let backup = store.backup(kernel::BackupRequest {
            destination_directory: backups.path().to_path_buf(),
            deadline: Instant::now() + Duration::from_secs(10),
            capture_pin_expires_at: None,
        });
        *restore.lock().unwrap() = Some(backup.unwrap().destination_path);
        let refused = abandon().await;
        assert_eq!(refused["terminal"], "refused", "{refused}");
        assert_eq!(control(&home), stood);
        let checkpoint = store.outbox_consumer_checkpoint(&consumer).unwrap();
        assert_eq!(checkpoint.is_none(), released);
        if !released {
            owner
                .abandon_disabled_consumer("operator-1", "restored", 1, &slice_budget())
                .unwrap()
                .expect("an eligible record");
        }
    }
    let settled = abandon().await;
    assert_eq!(settled["record"]["deregistered"], true, "{settled}");
    daemon.shutdown().await;
}

/// The disable's consumer stands behind the tip and the family's files are gone. A memory written since is published by the production materializer, so its descriptor stands above that consumer's checkpoint, and an erase of it stays `pending` behind the claim consumer's run. The abandonment behind the envelope's end lets the same request reach `done` with the artifact gone, and a recovery is recorded afterwards.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_erase_held_by_a_disabled_consumer_is_done_behind_a_late_abandonment() {
    let (daemon, route, home) = operator_daemon_with(&[("B_recovery_ms", 6_000)]).await;
    let store = daemon.store();
    let consumer = leave_the_disable_pending(&daemon, route).await;
    let checkpoint = store.outbox_consumer_checkpoint(&consumer).unwrap();
    for files in ["search-families", "eidnara/lifecycle/generations"] {
        std::fs::remove_dir_all(home.join(files)).unwrap();
    }
    // The daemon's runner is paused, so another owner over the same store runs its slices.
    let runner = owner(&home, &store);
    let publish = || {
        let (claims, started) = (daemon::claim_sources::CLAIM_CONSUMER, Instant::now());
        while store.outbox_consumer_checkpoint(claims).unwrap() != Some(store.tip().unwrap()) {
            let slice = runner.run_claim_slice(&slice_budget(), now());
            assert!(started.elapsed() < Duration::from_secs(60), "{slice:?}");
        }
    };
    let text = "wren ".repeat(12);
    let written = serde_json::json!({ "op": "insert_decision", "spec": {
        "decision_id": "erased-decision",
        "object_id": "erased",
        "domain_id": "memory",
        "decision_kind": "DECISION",
        "payload": { "summary": text, "rationale": "" },
        "source_id": "eidnara_memory",
        "source_revision": 1,
    }});
    let answer = daemon.commit("write", vec![written]).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    publish();
    let digest = daemon::kernel_route_fixtures::sha256_hex(text.as_bytes());
    let objects = "eidnara/context/kernel/artifacts/objects";

    let erase = || {
        let erase = serde_json::json!({ "op": "erase_decision", "object_id": "erased", "operator_id": "operator-1" });
        daemon.commit("erase", vec![erase])
    };
    erase().await;
    publish();
    let pending =
        serde_json::json!({ "state": "pending", "cause": "claim_artifacts", "joined": [] });
    assert_eq!(erase().await["erase"], pending);
    envelope_ends(&home).await;
    assert_eq!(erase().await["erase"], pending);
    let artifact = format!("{objects}/{}/{}", &digest[..2], &digest[2..]);
    assert_eq!(holding(&home, &[&text]), [[artifact.as_str()]]);

    let abandoned = operator_call(
        &daemon,
        route,
        "search.lifecycle.abandon",
        serde_json::json!({ "operator_id": "operator-1", "reason": "an erase waits" }),
    )
    .await;
    assert_eq!(abandoned["kind"], "abandoned", "{abandoned}");
    assert_eq!(abandoned["record"]["deregistered"], true, "{abandoned}");
    let answer = erase().await;
    assert_eq!(
        answer["erase"],
        serde_json::json!({ "state": "done", "joined": [] })
    );
    assert_eq!(answer["receipt"]["replayed"], true);
    assert_eq!(holding(&home, &[&text]), [Vec::<String>::new()]);
    assert!(!home.join(&artifact).try_exists().unwrap());
    let audit = (
        "operator-1".to_owned(),
        "an erase waits".to_owned(),
        checkpoint.unwrap(),
    );
    assert_eq!(abandonments(&home, &consumer), [audit]);
    let recovered = operator_call(
        &daemon,
        route,
        "search.lifecycle.recover",
        serde_json::json!({ "authorization_ref": "operator:after-the-erase" }),
    )
    .await;
    assert_eq!(recovered["kind"], "recorded", "{recovered}");
    daemon.shutdown().await;
}

/// When the cleanup envelope of the Disabled record under `home` ends.
fn envelope_end(home: &Path) -> i64 {
    let ControlState::Disabled(disabled) = control(home) else {
        panic!("a Disabled record");
    };
    disabled.episodes.expect("a cleanup envelope").deadline
}

fn until(ends: i64) -> Duration {
    Duration::from_millis(u64::try_from(ends - now()).unwrap_or(0) + 1)
}

async fn envelope_ends(home: &Path) {
    tokio::time::sleep(until(envelope_end(home))).await;
}

fn kernel_rows(home: &Path) -> rusqlite::Connection {
    rusqlite::Connection::open_with_flags(
        home.join("eidnara/context/kernel/kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
}

/// The operator, the reason, and the checkpoint of each abandonment of `consumer` that the audit holds.
fn abandonments(home: &Path, consumer: &str) -> Vec<(String, String, i64)> {
    kernel_rows(home)
        .prepare(
            "SELECT operator_id,reason,last_checkpoint_commit_seq FROM consumer_abandonments
             WHERE consumer_id=?1",
        )
        .unwrap()
        .query_map([consumer], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

/// How many source holds of `consumer` stand unreleased.
fn live_source_holds(home: &Path, consumer: &str) -> i64 {
    kernel_rows(home)
        .query_row(
            "SELECT COUNT(*) FROM capture_pins
             WHERE pin_kind='source_hold' AND owner_id GLOB ?1 || char(31) || '*' AND released_at IS NULL",
            [consumer],
            |row| row.get(0),
        )
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_retried_operator_recovery_reopens_the_admission_an_unsynced_record_latched() {
    use daemon::projection_lifecycle::IntentRefusal;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    for _ in 0..2 {
        let outcome = owner.run_slice(&slice_budget());
        assert!(matches!(outcome, SliceOutcome::Advanced(_)), "{outcome:?}");
    }
    assert!(matches!(control(home), ControlState::Current(_)));
    owner.disable(&slice_budget(), &mut |_| {}).await.unwrap();
    let admit = || {
        owner
            .admission()
            .gate()
            .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload)
            .map(|_| ())
    };

    owner.fail_next_recovery_directory_sync_for_test();
    let unknown = owner.request_authorized_recovery("operator:unsynced", now(), &slice_budget());
    assert!(
        matches!(
            unknown,
            Err(BuildError::Intent(IntentRefusal::DurabilityUnknown(_)))
        ),
        "{unknown:?}"
    );
    assert_eq!(admit(), Err(Denial::RecoveryRequired));

    let replayed = owner
        .request_authorized_recovery("operator:unsynced", now(), &slice_budget())
        .unwrap()
        .expect("the recovery is recorded");
    assert!(replayed.replayed);
    assert_eq!(admit(), Ok(()), "the replay reopens admission");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_operator_recovery_of_an_unfinished_build_keeps_its_registered_consumer() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("kept", "kept text");
    records(home);
    let owner = owner(home, &corpus.kernel);
    let _ = owner.run_slice(&slice_budget());
    let recorded = owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap()
        .expect("the rebuild is recorded")
        .intent;
    // This commit reproduces the build's pre-construction consumer registration.
    register_as_the_attempt_does(&corpus, &recorded);
    let unfinished = owner.disable(&slice_budget(), &mut |_| {}).await;
    assert!(unfinished.is_err(), "{unfinished:?}");
    assert!(matches!(control(home), ControlState::Disabled(_)));
    assert!(
        corpus
            .kernel
            .outbox_consumer_checkpoint(CONSUMER)
            .unwrap()
            .is_some()
    );

    let recorded = owner
        .request_authorized_recovery("operator:unfinished", now(), &slice_budget())
        .expect("the recovery of the unfinished build is recorded")
        .expect("the record is Disabled");
    assert_eq!(recorded.intent.consumer.consumer_id, CONSUMER);
    assert!(!recorded.replayed);
    for _ in 0..4 {
        if matches!(control(home), ControlState::Current(_)) {
            break;
        }
        let _ = owner.run_slice(&slice_budget());
    }
    match control(home) {
        ControlState::Current(intent) => assert_eq!(intent.consumer.consumer_id, CONSUMER),
        state => panic!("the recovery did not reach Current: {state:?}"),
    }
}

/// Replaces the active record with `change` applied, by rename at owner-only mode as the lifecycle writes it, and returns the record written.
fn rewrite_record(
    home: &Path,
    change: impl FnOnce(&mut daemon::projection_lifecycle::LifecycleIntent),
) -> daemon::projection_lifecycle::LifecycleIntent {
    let ControlState::Intent(mut intent) = control(home) else {
        panic!("an active record");
    };
    change(&mut intent);
    let dir = home.join("search-lifecycle");
    let temp = dir.join("intent.step.tmp");
    std::fs::write(&temp, serde_json::to_vec(&intent).unwrap()).unwrap();
    std::fs::set_permissions(&temp, std::os::unix::fs::PermissionsExt::from_mode(0o600)).unwrap();
    std::fs::rename(&temp, dir.join("intent.json")).unwrap();
    assert_eq!(control(home), ControlState::Intent(intent.clone()));
    intent
}

/// Steps the wall clock past the active record's deadline, as a host suspend or a clock step longer than the time left does. The record's timestamps move back by the time left plus one second, which is the record a forward step of the clock leaves behind, and the record keeps its own duration.
fn step_clock_past_deadline(home: &Path) -> daemon::projection_lifecycle::LifecycleIntent {
    rewrite_record(home, |intent| {
        let step = intent.episodes.deadline - now() + 1_000;
        intent.episodes.deadline -= step;
        intent.recorded_at -= step;
    })
}

/// Commits the registration a construction of `intent` commits, under the same operation key and digest, so the record names a consumer its attempt registered.
fn register_as_the_attempt_does(
    corpus: &Corpus,
    intent: &daemon::projection_lifecycle::LifecycleIntent,
) {
    use sha2::Digest as _;
    corpus
        .kernel
        .commit(
            kernel::CommitIntent {
                producer: "search-replacement".to_owned(),
                operation_key: intent.attempt_id.clone(),
                request_digest: format!(
                    "{:x}",
                    sha2::Sha256::digest(intent.consumer.consumer_id.as_bytes())
                ),
                actor: "daemon".to_owned(),
                cause: "replacement capture".to_owned(),
            },
            |envelope| {
                envelope.register_outbox_consumer(&intent.consumer.consumer_id, now())?;
                Ok(String::new())
            },
        )
        .unwrap();
}

/// A rebuild whose attempt registered its consumer and spent its allowance, and whose deadline a wall-clock step then passes, as a host suspend longer than `B_recovery_ms` does, reports itself expired with every hook denied. Renewing it keeps the attempt and the consumer that attempt registered, grants the allowance again and a fresh deadline, and the renewed rebuild reaches Current holding a commit made after the step, with that consumer at the kernel tip and the replaced family's consumer retired.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_rebuild_expired_by_a_clock_step_is_renewed_and_its_consumer_reaches_the_tip() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let recorded = owner
        .request_rebuild(Cause::CatchUpHoldLost, now(), &slice_budget())
        .unwrap()
        .expect("a Current record takes the rebuild")
        .intent;
    assert_eq!(recorded.consumer.consumer_id, "search-projection-1");
    register_as_the_attempt_does(&corpus, &recorded);
    let registered = corpus
        .kernel
        .outbox_consumer_checkpoint("search-projection-1")
        .unwrap();
    assert!(registered.is_some());

    let fixed = corpus.tip();
    rewrite_record(home, |intent| {
        intent.episodes.consumed = intent.episodes.allowance;
        intent.recovery_target = Some(RecoveryTarget { commit_seq: fixed });
    });
    let recorded = step_clock_past_deadline(home);
    assert_eq!(recorded.episodes.consumed, recorded.episodes.allowance);
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Expired), "{outcome:?}");
    assert_eq!(control(home), ControlState::Intent(recorded.clone()));
    assert!(
        owner.pin(&slice_budget()).is_err(),
        "an expired record admits no reader"
    );
    // More commits than the freshness limit land before the renewal, so it is admitted over a loaded predecessor that trails the kernel past the limit.
    let later = corpus.publish("later", "later text");
    for index in 0..LAG_LIMIT {
        corpus.publish(&format!("later-{index}"), "later text");
    }

    let renewed = owner
        .renew_expired_rebuild(&slice_budget())
        .unwrap()
        .expect("the expired rebuild is renewed");
    assert_eq!(
        renewed,
        daemon::projection_lifecycle::LifecycleIntent {
            episodes: daemon::projection_lifecycle::EpisodeAccounting {
                consumed: 0,
                deadline: renewed.episodes.deadline,
                ..recorded.episodes
            },
            recorded_at: renewed.recorded_at,
            ..recorded.clone()
        },
        "only the episode accounting and the recording time change"
    );
    assert_eq!(renewed.cause, Cause::CatchUpHoldLost);
    assert_eq!(
        renewed.episodes.deadline - renewed.recorded_at,
        i64::try_from(LIMIT).unwrap()
    );
    assert!(renewed.recorded_at > recorded.episodes.deadline);
    assert_eq!(control(home), ControlState::Intent(renewed.clone()));
    assert!(
        owner
            .renew_expired_rebuild(&slice_budget())
            .unwrap()
            .is_none(),
        "a record whose deadline is ahead is not renewed"
    );

    let slices = drive_recording(&owner, 20, || {
        matches!(control(home), ControlState::Current(ref current) if current.attempt_id == renewed.attempt_id)
    })
    .await;
    assert!(slices < 20, "the renewed rebuild reached Current");
    let mut settled = false;
    for _ in 0..10 {
        if matches!(owner.run_slice(&slice_budget()), SliceOutcome::Current) {
            settled = true;
            break;
        }
    }
    assert!(settled, "the rebuilt family settles at the tip");
    assert!(indexed_objects(&owner).contains(&later));
    assert_eq!(
        corpus
            .kernel
            .outbox_consumer_checkpoint("search-projection-1")
            .unwrap(),
        Some(corpus.tip())
    );
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        None,
        "retirement deregisters the replaced family's consumer"
    );
    owner.shutdown().await.unwrap();
}

/// An unselected rebuild whose fixed target the kernel tip has passed, as one whose first capture was lost after it fixed the target, releases the target before its next capture and reaches Current at a later target, holding the commit that moved the tip.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_unselected_rebuild_behind_the_tip_releases_its_target_and_completes() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let ControlState::Current(current) = control(home) else {
        panic!("the first rebuild reached Current");
    };
    let fixed = corpus.tip();
    let mut again = rebuild(home);
    again.selected_generation = current.staged_seed_digest.clone().unwrap();
    again.consumer.consumer_id = "search-lifecycle-again".to_owned();
    again.attempt_id = "rebuild-again".to_owned();
    again.recovery_target = Some(RecoveryTarget { commit_seq: fixed });
    owner.request(&again, now(), &slice_budget()).unwrap();
    let later = corpus.publish("later", "later text");
    assert!(corpus.tip() > fixed);

    let slices = drive_recording(&owner, 20, || {
        matches!(control(home), ControlState::Current(ref current) if current.attempt_id == "rebuild-again")
    })
    .await;
    assert!(slices < 20, "the rebuild reached Current");
    let ControlState::Current(done) = control(home) else {
        unreachable!()
    };
    assert!(
        done.recovery_target
            .is_some_and(|target| target.commit_seq > fixed),
        "{done:?}"
    );
    assert!(indexed_objects(&owner).contains(&later));
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        None
    );
    owner.shutdown().await.unwrap();
}

/// The directory of the store's generations, the replaced seeds and the staging temps among them.
const SEEDS: &str = "eidnara/lifecycle/generations";
const TEMP: &str = "tmp-0123456789abcdef";

fn seeds(home: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(home.join(SEEDS)).unwrap();
    let names = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<String> = names.collect();
    names.sort();
    names
}

fn selected_seed(home: &Path) -> String {
    match control(home) {
        ControlState::Current(intent) => intent.staged_seed_digest.unwrap(),
        state => panic!("not Current: {state:?}"),
    }
}

/// Runs one slice, which has to bring the recorded attempt to `progress`. A slice that hands a supervisor back is run
/// again once that is joined.
async fn advance(owner: &SearchLifecycleOwner, progress: RecoveryProgress) {
    loop {
        match owner.run_slice(&slice_budget()) {
            SliceOutcome::RotateMaintenance(handle) => {
                owner.stop_maintenance(&handle).await.unwrap();
            }
            SliceOutcome::Advanced(reached) if reached == progress => return,
            outcome => panic!("no {progress:?}: {outcome:?}"),
        }
    }
}

/// A rebuild, and an authorized recovery behind a disable, that were killed twice: a stager's temp stands ahead of the
/// attempt, and goes with its stage. Then the process ends inside the removal of the replaced seed, with the replaced
/// family's database gone: the seed stands under a temp's name without its report, and the record is an intent. The next
/// start's first slice brings the record to Current, no temp is left, and the family answers for each published row. It
/// rejects a stage that leaves a temp, and a replay that finds the digest gone and leaves the temp, which holds every
/// later erase at `pending`.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_rebuild_cut_at_the_removal_of_the_replaced_seed_goes_on_at_the_next_start() {
    for recovered in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let corpus = Corpus::open(home);
        corpus.seed();
        let owner = Arc::new(current_owner(home, &corpus));
        let mut published = indexed_objects(&owner);
        let later = corpus.publish("later", "later text");
        published.push(later.clone());
        published.sort();
        let replaced = selected_seed(home);
        let temp = home.join(SEEDS).join(TEMP);
        std::fs::create_dir(&temp).unwrap();
        std::fs::write(temp.join("search.sqlite"), b"").unwrap();
        let recorded = if recovered {
            // The family passes the last commit, so that the disable releases its consumer.
            let caught_up = owner.run_slice(&slice_budget());
            assert!(
                matches!(caught_up, SliceOutcome::CaughtUp(_)),
                "{caught_up:?}"
            );
            if let Some(handle) = owner.maintenance() {
                owner.stop_maintenance(&handle).await.unwrap();
            }
            owner.disable(&slice_budget(), &mut |_| {}).await.unwrap();
            owner.request_authorized_recovery("operator:recovery-ticket", now(), &slice_budget())
        } else {
            owner.request_rebuild(Cause::OperatorRequest, now(), &slice_budget())
        };
        recorded.unwrap().expect("the attempt is recorded");
        advance(&owner, RecoveryProgress::Selected).await;
        assert!(!temp.exists(), "recovered: {recovered}");
        owner.shutdown().await.unwrap();
        // The slice that was cut charged its episode ahead of the removal, and the next start renews none.
        let cut = rewrite_record(home, |intent| intent.episodes.consumed += 1);
        assert_eq!(cut.episodes.consumed, 2);
        drop((owner, corpus));
        std::fs::rename(home.join(SEEDS).join(&replaced), &temp).unwrap();
        std::fs::remove_file(temp.join("seed-report.json")).unwrap();
        let family = home.join("search-families").join(&replaced);
        std::fs::remove_file(family.join("search/search.sqlite")).unwrap();

        let corpus = Corpus::open(home);
        let restarted = SearchLifecycleOwner::for_home(home, Arc::clone(&corpus.kernel), lane());
        advance(&restarted, RecoveryProgress::Current).await;
        let selected = selected_seed(home);
        assert_ne!(selected, replaced);
        assert_eq!(seeds(home), [selected], "recovered: {recovered}");
        assert_eq!(indexed_objects(&restarted), published);
        let reader = restarted.pin(&slice_budget()).unwrap();
        assert_eq!(lexical_objects(&reader, "later", probe_bounds()), [later]);
        drop(reader);
        restarted.shutdown().await.unwrap();
    }
}

/// The last line of the child's standard error.
const REBUILT: &str = "the child's rebuild is current";
/// Names the child role in the environment of the process that its parent starts.
const STUCK_TEMP_CHILD: &str = "EIDNARA_STUCK_TEMP_TEST_CHILD";

/// Rebuilds a Current family beside a staging temp that cannot be removed, and reports the end.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
#[ignore = "a role of a_rebuild_beside_a_temp_that_cannot_be_removed_reaches_current_and_names_it"]
async fn child_rebuilds_beside_a_temp_that_cannot_be_removed() {
    if std::env::var_os(STUCK_TEMP_CHILD).is_none() {
        return;
    }
    // A rebuild that stalls, or a last line that is lost, ends the child and so its parent's read.
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(90));
        std::process::exit(1);
    });
    if rustix::process::geteuid().is_root() {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    let replaced = selected_seed(home);
    let inner = home.join(SEEDS).join(TEMP).join("in");
    std::fs::create_dir_all(&inner).unwrap();
    std::fs::write(inner.join("file"), b"").unwrap();
    let mode = |mode| std::fs::Permissions::from_mode(mode);
    std::fs::set_permissions(&inner, mode(0o500)).unwrap();

    let recorded = owner.request_rebuild(Cause::OperatorRequest, now(), &slice_budget());
    recorded
        .unwrap()
        .expect("a Current record takes the rebuild");
    advance(&owner, RecoveryProgress::Selected).await;
    advance(&owner, RecoveryProgress::Current).await;
    let selected = selected_seed(home);
    assert_ne!(selected, replaced);
    assert_eq!(seeds(home), [selected, TEMP.to_owned()]);
    owner.shutdown().await.unwrap();
    std::fs::set_permissions(&inner, mode(0o700)).unwrap();
    host_runtime::reportln!("{REBUILT}");
    // The lines are written on a thread of their own, which ends with the process.
    let _ = std::io::stdin().read_line(&mut String::new());
}

/// A temp that cannot be removed stops no rebuild, and each of the rebuild's two sweeps, the stage's and the one behind
/// the replaced seed, reports it in one line that names the temp and no path. A sweep that left nothing, as those of the
/// first build, reports nothing. It rejects a `?` on the removal of a temp, a sweep whose failure nobody is told, and a
/// report of no failure.
#[test]
fn a_rebuild_beside_a_temp_that_cannot_be_removed_reaches_current_and_names_it() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "child_rebuilds_beside_a_temp_that_cannot_be_removed",
        ])
        .args(["--ignored", "--nocapture"])
        .env(STUCK_TEMP_CHILD, "1")
        .stdin(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let input = child.stdin.take().unwrap();
    let lines = std::io::BufReader::new(child.stderr.take().unwrap()).lines();
    let mut lines = lines.map(Result::unwrap);
    let reports: Vec<String> = (lines.by_ref())
        .take_while(|line| !line.ends_with(REBUILT))
        .collect();
    drop(input);
    let rest: Vec<String> = lines.collect();
    assert!(child.wait().unwrap().success(), "{reports:#?} {rest:#?}");
    let line = format!(
        "search rebuild: a leftover staging directory could not be removed and is left; an erase can answer pending \
         until it is gone ({TEMP})"
    );
    // Behind the time at the head of each line.
    let is_the_line = |report: &&String| report.split_once(' ').is_some_and(|it| it.1 == line);
    assert_eq!(
        reports.iter().filter(is_the_line).count(),
        2,
        "{reports:#?}"
    );
    let leftover = |report: &&String| report.contains("leftover");
    assert_eq!(reports.iter().filter(leftover).count(), 2, "{reports:#?}");
}

/// A disable beside a temp that cannot be removed: the replaced seed, whose removal met such a file, or a stager's, with
/// the seed removed well; and the seed's again, behind a rebuild that went on beside it to Current. Each sending is
/// refused behind the removal, with no receipt but the rebuild's own and no deregistration. Once the temp can go, a disable
/// retires the replaced family, and ends where its own consumer stands at the tip. It rejects a disable that goes on beside
/// a temp as a rebuild does, one that is refused at its first sending alone, and one that takes the rebuild's receipt for
/// a removal.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_disable_is_refused_while_a_temp_that_cannot_be_removed_stands() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    for (case, stagers, rebuilt) in [
        ("the seed's", false, false),
        ("a stager's", true, false),
        ("the seed's, behind the rebuild", false, true),
    ] {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let corpus = Corpus::open(home);
        corpus.seed();
        let owner = current_owner(home, &corpus);
        let replaced = home.join(SEEDS).join(selected_seed(home));
        let recorded = owner.request_rebuild(Cause::OperatorRequest, now(), &slice_budget());
        recorded.unwrap().expect("the attempt is recorded");
        advance(&owner, RecoveryProgress::Selected).await;
        let temp = home.join(SEEDS).join(TEMP);
        if stagers {
            std::fs::create_dir(&temp).unwrap();
        } else {
            std::fs::rename(&replaced, &temp).unwrap();
        }
        std::fs::create_dir(temp.join("in")).unwrap();
        std::fs::write(temp.join("in/file"), b"").unwrap();
        let mode = |mode| {
            let mode = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(temp.join("in"), mode).unwrap();
        };
        mode(0o500);
        let own = "search-projection-1";
        let consumer = |id| corpus.kernel.outbox_consumer_checkpoint(id).unwrap();
        if rebuilt {
            advance(&owner, RecoveryProgress::Current).await;
            drive(&owner, 20, || consumer(own) == Some(corpus.tip())).await;
        }
        let families = home.join("search-families");
        let receipts = || {
            let family = match control(home) {
                ControlState::Disabled(disabled) => disabled.handoff.unwrap(),
                state => panic!("{case}: {state:?}"),
            };
            let family = families.join(family.staged_seed_digest.unwrap());
            let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
            let family = family.join("search/search.sqlite");
            let family = rusqlite::Connection::open_with_flags(family, flags).unwrap();
            let count = "SELECT COUNT(*) FROM retirement_receipts";
            let count = family.query_row(count, [], |row| row.get::<_, i64>(0));
            count.unwrap()
        };

        for _ in 0..2 {
            let mut events = Vec::new();
            let (budget, mut note) = (slice_budget(), |event| events.push(event));
            let ended = owner.disable(&budget, &mut note).await;
            assert!(
                matches!(ended, Err(BuildError::Invalid(_))),
                "{case}: {ended:?}"
            );
            let last = match rebuilt {
                true => RetirementEvent::LocalReleased,
                false => RetirementEvent::Removed,
            };
            let last = DisableEvent::Retirement(last);
            assert_eq!(events.last(), Some(&last), "{case}: {ended:?}");
            assert_eq!(receipts(), i64::from(rebuilt), "{case}");
            // The selected seed and the temp: a seed that was removed beside it left no temp of its own.
            assert_eq!(seeds(home).len(), 2, "{case}");
        }
        mode(0o700);
        let ended = owner.disable(&slice_budget(), &mut |_| {}).await;
        if rebuilt {
            ended.unwrap();
            assert_eq!(consumer(own), None);
        } else {
            // It releases the replaced family's consumer in a commit, behind which its own consumer trails the tip.
            let pending = kernel::KernelError::ConsumerPending;
            assert!(matches!(ended, Err(BuildError::Kernel(error)) if error == pending));
        }
        assert_eq!(receipts(), 1, "{case}");
        assert_eq!((consumer(CONSUMER), temp.exists()), (None, false), "{case}");
        owner.shutdown().await.unwrap();
    }
}

/// Where a disable sweeps: behind the look at its budget, so that one that is cancelled at the removal leaves a temp that
/// comes to stand there, and not inside the receipt's transaction, so that a temp which comes to stand ahead of the
/// receipt's commit is met by the sweep behind it. Each temp can be removed.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_disable_sweeps_behind_its_look_at_the_budget_and_outside_the_receipts_transaction() {
    for cancelled in [true, false] {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let corpus = Corpus::open(home);
        corpus.seed();
        let owner = current_owner(home, &corpus);
        let recorded = owner.request_rebuild(Cause::OperatorRequest, now(), &slice_budget());
        recorded.unwrap().expect("the attempt is recorded");
        advance(&owner, RecoveryProgress::Selected).await;
        let temp = home.join(SEEDS).join(TEMP);
        let budget = slice_budget();
        let mut behind_the_receipt = None;
        let mut note = |event| match event {
            DisableEvent::Retirement(RetirementEvent::Removed) if cancelled => {
                std::fs::create_dir(&temp).unwrap();
                budget.cancel();
            }
            DisableEvent::Retirement(RetirementEvent::BeforeReceiptCommit) => {
                std::fs::create_dir(&temp).unwrap();
            }
            DisableEvent::Retirement(RetirementEvent::LocalReleased) => {
                behind_the_receipt = Some(temp.exists());
            }
            _ => {}
        };
        let ended = owner.disable(&budget, &mut note).await;
        let expected = match cancelled {
            true => matches!(ended, Err(BuildError::Expired)),
            // Its own consumer trails the commit that released the replaced family's.
            false => {
                matches!(&ended, Err(BuildError::Kernel(error)) if *error == kernel::KernelError::ConsumerPending)
            }
        };
        assert!(expected, "cancelled: {cancelled}, {ended:?}");
        assert_eq!(behind_the_receipt, (!cancelled).then_some(true));
        assert_eq!(temp.exists(), cancelled);
        owner.shutdown().await.unwrap();
    }
}

/// An expired rebuild persisted across a daemon restart is renewed by the restarted daemon's slice loop, which drives it to Current with its consumer at the kernel tip.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn the_slice_loop_renews_an_expired_rebuild_found_after_a_restart() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    corpus.publish("a-row", "alpha text");
    records(home);
    converge_once(home, &corpus).await;

    // A restart ends the family's hold and earns a rebuild, which is recorded behind a commit and left unfinished at the next restart.
    drop(corpus);
    let corpus = Corpus::open(home);
    let first = owner(home, &corpus.kernel);
    let outcome = first.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    let later = corpus.publish("later", "later text");
    let outcome = first.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
        "{outcome:?}"
    );
    let recorded = first
        .request_rebuild(Cause::CatchUpHoldLost, now(), &slice_budget())
        .unwrap()
        .expect("a Current record takes the rebuild")
        .intent;
    register_as_the_attempt_does(&corpus, &recorded);
    first.shutdown().await.unwrap();
    drop(first);
    drop(corpus);

    let recorded = step_clock_past_deadline(home);
    let corpus = Corpus::open(home);
    let restarted = Arc::new(owner(home, &corpus.kernel));
    assert!(matches!(
        restarted.run_slice(&slice_budget()),
        SliceOutcome::Expired
    ));
    assert_eq!(control(home), ControlState::Intent(recorded.clone()));

    // The record the loop holds when it first waits idle shows whether the expiry was renewed before any idle period.
    let (first_idle, at_first_idle) = std::sync::mpsc::sync_channel(1);
    let observed_home = home.to_owned();
    restarted.tap_slice_events_for_test(move |event| {
        if matches!(event, SliceEvent::Idle) {
            let _ = first_idle.try_send(control(&observed_home));
        }
    });
    let cancel = tokio_util::sync::CancellationToken::new();
    let loop_task = tokio::spawn(daemon::search_lifecycle_owner::run_slices(
        Arc::clone(&restarted),
        cancel.clone(),
    ));
    let at_idle =
        tokio::task::spawn_blocking(move || at_first_idle.recv_timeout(Duration::from_secs(60)))
            .await
            .unwrap()
            .expect("the loop waits idle once the rebuild settles");
    assert_ne!(
        at_idle,
        ControlState::Intent(recorded.clone()),
        "the loop renewed the expired record before its first idle wait"
    );
    let started = Instant::now();
    loop {
        if let ControlState::Current(current) = control(home)
            && current.attempt_id == recorded.attempt_id
            && corpus
                .kernel
                .outbox_consumer_checkpoint(&recorded.consumer.consumer_id)
                .unwrap()
                == Some(corpus.tip())
        {
            assert!(
                current.recorded_at > recorded.episodes.deadline,
                "{current:?}"
            );
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the renewed rebuild did not reach Current: {:?}",
            control(home)
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    cancel.cancel();
    loop_task.await.unwrap();
    // The status surface counts what this process's loop did: one renewal of the record it inherited, and its completion.
    let (progress, tip) = restarted.progress(&slice_budget());
    assert_eq!(
        (
            progress.rebuilds_recorded,
            progress.rebuilds_renewed,
            progress.rebuilds_completed
        ),
        (0, 1, 1),
        "{progress:?}"
    );
    assert_eq!(tip, Some(corpus.tip()));
    let mut settled = false;
    for _ in 0..10 {
        if matches!(restarted.run_slice(&slice_budget()), SliceOutcome::Current) {
            settled = true;
            break;
        }
    }
    assert!(settled, "the rebuilt family settles at the tip");
    assert!(indexed_objects(&restarted).contains(&later));
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        None
    );
    restarted.shutdown().await.unwrap();
}

/// A record stamped ahead of the wall clock, as one recorded before the clock stepped back, has lapsed: the slice reports it expired, and the renewal stamps it again from the current clock with one `B_recovery_ms` ahead, so the step back extends the rebuild by nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_rebuild_recorded_ahead_of_a_clock_stepped_back_is_renewed_from_the_current_clock() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    owner
        .request_rebuild(Cause::CatchUpHoldLost, now(), &slice_budget())
        .unwrap()
        .expect("a Current record takes the rebuild");
    let ahead = rewrite_record(home, |intent| {
        intent.recorded_at += 600_000;
        intent.episodes.deadline += 600_000;
    });
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Expired), "{outcome:?}");
    let before = now();
    let renewed = owner
        .renew_expired_rebuild(&slice_budget())
        .unwrap()
        .expect("the lapsed rebuild is renewed");
    assert!(renewed.recorded_at >= before && renewed.recorded_at < ahead.recorded_at);
    assert_eq!(
        renewed.episodes.deadline - renewed.recorded_at,
        i64::try_from(LIMIT).unwrap()
    );
    let slices = drive_recording(&owner, 20, || {
        matches!(control(home), ControlState::Current(ref current) if current.attempt_id == renewed.attempt_id)
    })
    .await;
    assert!(slices < 20, "the renewed rebuild reached Current");
    owner.shutdown().await.unwrap();
}

/// An authorized recovery whose deadline passes keeps the bound its operator authorized: the slice reports the deadline, the renewal declines it, and the record's bytes stay as written.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_expired_authorized_recovery_is_left_for_the_operator() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    owner
        .disable(&slice_budget(), &mut |_| {})
        .await
        .expect("the Current family disables");
    owner
        .request_authorized_recovery("operator:expiring", now(), &slice_budget())
        .unwrap()
        .expect("the record is Disabled");
    let recovery = step_clock_past_deadline(home);
    assert_eq!(recovery.transition, Transition::AuthorizedRecovery);
    let record = home.join("search-lifecycle").join("intent.json");
    let bytes = std::fs::read(&record).unwrap();
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(&outcome, SliceOutcome::Blocked(reason) if reason.contains("deadline")),
        "{outcome:?}"
    );
    assert!(
        owner
            .renew_expired_rebuild(&slice_budget())
            .unwrap()
            .is_none()
    );
    assert_eq!(std::fs::read(&record).unwrap(), bytes);
    owner.shutdown().await.unwrap();
}

/// A rebuild that expires while it holds a staged seed the selector does not name discards that seed and is renewed without it, and the renewed attempt builds anew.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_expired_rebuild_holding_an_unselected_staged_seed_is_renewed_without_it() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    owner
        .request_rebuild(Cause::CatchUpHoldLost, now(), &slice_budget())
        .unwrap()
        .expect("a Current record takes the rebuild");
    rewrite_record(home, |intent| {
        intent.staged_seed_digest = Some("e".repeat(64));
    });
    let staged = step_clock_past_deadline(home);
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Expired), "{outcome:?}");
    let renewed = owner.renew_expired_rebuild(&slice_budget()).unwrap();
    let renewed = renewed.expect("the lapsed rebuild is renewed");
    assert_eq!(renewed.attempt_id, staged.attempt_id);
    assert_eq!(renewed.staged_seed_digest, None);
    assert!(drive(&owner, 20, || current_attempt(home).is_some()).await < 20);
    assert_eq!(current_attempt(home).unwrap().0, staged.attempt_id);
    owner.shutdown().await.unwrap();
}

/// A renewal whose lifecycle write is refused, here because another holder has the lifecycle directory locked, leaves the expired record as it was and installs the records with no coverage again, so no reader pins the expired record; the renewal succeeds once the lock is released. The same holds where the record names a staged seed that the renewal discards first.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_refused_renewal_leaves_the_expired_record_and_admits_no_reader() {
    for staged in [None, Some("e".repeat(64))] {
        let root = tempfile::tempdir().unwrap();
        let home = root.path();
        let corpus = Corpus::open(home);
        corpus.seed();
        let owner = current_owner(home, &corpus);
        owner
            .request_rebuild(Cause::CatchUpHoldLost, now(), &slice_budget())
            .unwrap()
            .expect("a Current record takes the rebuild");
        rewrite_record(home, |intent| intent.staged_seed_digest = staged);
        step_clock_past_deadline(home);
        assert!(matches!(
            owner.run_slice(&slice_budget()),
            SliceOutcome::Expired
        ));
        let record = home.join("search-lifecycle").join("intent.json");
        let bytes = std::fs::read(&record).unwrap();
        let held = std::fs::File::open(home.join("search-lifecycle")).unwrap();
        rustix::fs::flock(&held, rustix::fs::FlockOperation::NonBlockingLockExclusive).unwrap();
        assert!(owner.renew_expired_rebuild(&slice_budget()).is_err());
        assert_eq!(std::fs::read(&record).unwrap(), bytes);
        assert!(
            owner.pin(&slice_budget()).is_err(),
            "the expired record admits no reader"
        );
        drop(held);
        assert!(
            owner
                .renew_expired_rebuild(&slice_budget())
                .unwrap()
                .is_some()
        );
        owner.shutdown().await.unwrap();
    }
}

/// A manifest whose `B_recovery_ms` lies within the one-second start margin leaves a renewal no time any slice could start in, so the renewal is refused before admission is touched: the expired record stays as written and admits no reader.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_renewal_with_no_time_past_the_start_margin_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = current_owner(home, &corpus);
    owner
        .request_rebuild(Cause::CatchUpHoldLost, now(), &slice_budget())
        .unwrap()
        .expect("a Current record takes the rebuild");
    step_clock_past_deadline(home);
    assert!(matches!(
        owner.run_slice(&slice_budget()),
        SliceOutcome::Expired
    ));
    let identity = identity(&kernel_incarnation_id(home));
    write_records(
        home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, &[("B_recovery_ms", 1_000)]),
        &campaign_json(&identity),
    );
    let record = home.join("search-lifecycle").join("intent.json");
    let bytes = std::fs::read(&record).unwrap();
    let refused = owner.renew_expired_rebuild(&slice_budget());
    assert!(
        matches!(&refused, Err(BuildError::Invalid(reason)) if reason.contains("start margin")),
        "{refused:?}"
    );
    assert_eq!(std::fs::read(&record).unwrap(), bytes);
    assert!(owner.pin(&slice_budget()).is_err());
    owner.shutdown().await.unwrap();
}

/// The selected family's database, opened beside the daemon's own connection.
fn beside(owner: &SearchLifecycleOwner) -> rusqlite::Connection {
    let reader = owner.pin(&slice_budget()).unwrap();
    let beside = rusqlite::Connection::open(reader.projection().path()).unwrap();
    beside.busy_timeout(Duration::from_secs(5)).unwrap();
    beside
}

/// The occurrence ids of the family's tombstoned messages, in order.
fn tombstoned(family: &rusqlite::Connection) -> Vec<String> {
    let rows = "SELECT o.occurrence_id FROM occurrences o JOIN occurrence_tombstones t USING(occurrence_id)
                WHERE o.class='messages' ORDER BY 1";
    let mut rows = family.prepare(rows).unwrap();
    let rows = rows.query_map([], |row| row.get(0)).unwrap();
    rows.map(Result::unwrap).collect()
}

/// Deletes the finished job rows of tombstoned occurrences except `keep`'s, as the supervisor's sweep does.
fn sweep_jobs(owner: &SearchLifecycleOwner, keep: Option<&str>) {
    let reader = owner.pin(&slice_budget()).unwrap();
    let swept = reader.projection().write(|conn| {
        let limit = NonZeroUsize::new(1024).unwrap();
        let mut found = retrieval::identity_sweep::candidates(conn, limit, None)?.candidates;
        found.retain(|candidate| Some(candidate.occurrence_id.as_str()) != keep);
        retrieval::identity_sweep::reclaim(conn, &found)
    });
    swept.unwrap();
}

/// Runs slices until one finds the family at the tip.
fn settle(owner: &SearchLifecycleOwner) {
    for _ in 0..20 {
        match owner.run_slice(&slice_budget()) {
            SliceOutcome::Current => return,
            SliceOutcome::CaughtUp(_) => {}
            outcome => panic!("{outcome:?}"),
        }
    }
    panic!("the family does not settle");
}

/// While the embedding job of a deleted message runs, its obsolete job row keeps the message's row. Once the job has
/// ended and the supervisor has swept its row, a slice reclaims the message, and the payload it alone referenced. A
/// sweep ahead of the call's end leaves the row, and the payload that a live message references as well stays. It
/// rejects a cleanup that passes over a job at work, a sweep that does, and a cleanup that takes a payload with its
/// first occurrence.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_deleted_message_leaves_once_the_job_that_kept_it_has_ended() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let roster = Arc::new(std::sync::Mutex::new(Vec::new()));
    let engine = TestEngine::new();
    // The host's job table answers for the last ended job alone, so the end of the next one lets go of it.
    let limits = LocalEmbeddingsLimits {
        max_retained_jobs: 1,
        ..LocalEmbeddingsLimits::default()
    };
    records(home);
    let bound = Arc::clone(&roster);
    let owner = SearchLifecycleOwner::for_home(
        home,
        Arc::clone(&corpus.kernel),
        component(&engine, limits),
    )
    .with_roster(Arc::new(move || bound.lock().unwrap().clone()));
    let _ = owner.run_slice(&slice_budget());
    owner
        .request(&rebuild(home), now(), &slice_budget())
        .unwrap();
    let slices = drive(&owner, 20, || current_attempt(home).is_some()).await;
    assert!(slices < 20, "the first rebuild reached Current");
    let twin = corpus.publish("twin", "the shared words");
    let shares = corpus.publish("shares", "the shared words");
    settle(&owner);
    let family = beside(&owner);
    let texts = || {
        let texts = "SELECT CAST(bytes AS TEXT) FROM payloads WHERE bytes LIKE 'the %' ORDER BY 1";
        let mut texts = family.prepare(texts).unwrap();
        let texts = texts.query_map([], |row| row.get::<_, String>(0)).unwrap();
        texts.map(Result::unwrap).collect::<Vec<_>>()
    };
    let state = |object: &str| {
        let state = "SELECT j.state FROM embedding_jobs j JOIN occurrences o USING(occurrence_id)
                     WHERE o.source_object_id=?1";
        family
            .query_row(state, [object], |row| row.get::<_, String>(0))
            .ok()
    };
    let embedded = |object: &str| state(object).as_deref() == Some("embedded");
    let project = (
        "project:a".to_owned(),
        ProjectScope::new(support::embedding_fixtures::PROJECT).unwrap(),
    );
    roster.lock().unwrap().push(project.clone());
    let slices = drive(&owner, 400, || embedded(&twin) && embedded(&shares)).await;
    assert!(slices < 400, "both are embedded");
    roster.lock().unwrap().clear();
    let slices = drive(&owner, 20, || owner.maintenance().is_none()).await;
    assert!(slices < 20, "the supervisor is joined");

    // The lone message's job is the one that waits when the gate is set, so the call that the gate holds is its call.
    corpus.retire(&shares);
    let alone = corpus.publish("alone", "the lone words");
    settle(&owner);
    assert_eq!(texts(), ["the lone words", "the shared words"]);
    let held = support::embedding_fixtures::GateGuard(engine.block_calls());
    let calls = engine.calls();
    roster.lock().unwrap().push(project);
    settle(&owner);
    let started = Instant::now();
    // The row is admitted behind the call's start.
    while engine.calls() == calls || state(&alone).as_deref() != Some("admitted") {
        assert!(started.elapsed() < PAUSE_WAIT, "{:?}", state(&alone));
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    corpus.retire(&alone);
    for _ in 0..3 {
        settle(&owner);
        // The supervisor waits for the call here; one whose wait has ended sweeps while the host still runs it.
        let reader = owner.pin(&slice_budget()).unwrap();
        let mut sweeper = IdentitySweeper::new(reader.projection(), owner.embeddings());
        let limit = NonZeroUsize::new(1024).unwrap();
        let swept = sweeper.run_sweep(limit, &slice_budget()).unwrap();
        assert_eq!(swept.held.len(), 1, "{swept:?}");
        drop(reader);
        assert_eq!(state(&alone).as_deref(), Some("obsolete"));
        assert_eq!(texts(), ["the lone words", "the shared words"]);
    }
    drop(held);
    corpus.publish("next", "next text");
    let slices = drive(&owner, 400, || tombstoned(&family).is_empty()).await;
    assert!(slices < 400, "a slice reclaims both: {:?}", state(&alone));
    assert_eq!(texts(), ["the shared words"]);
    assert!(indexed_objects(&owner).contains(&twin));
    owner.shutdown().await.unwrap();
}

/// Under a manifest whose hooks leave message cleanup out, and under no manifest, a slice reclaims nothing: under the
/// first the family still catches up, and under none admission closes. Under the manifest that enables the hook a slice
/// that catches up leaves the row, and the next one, at the tip, reclaims it. It rejects a caller that reclaims ahead of
/// the hook's gate or in a slice that did not find the family at the tip, and one whose refusal ends the other work.
#[test]
fn message_cleanup_waits_for_its_hook_and_the_other_work_goes_on() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let gone = corpus.publish("gone", "gone text");
    let owner = current_owner(home, &corpus);
    let identity = identity(&kernel_incarnation_id(home));
    let others: Vec<_> = (ProjectionHook::ALL.into_iter())
        .filter(|hook| *hook != ProjectionHook::MessageCleanup)
        .collect();
    let without = manifest_json(&identity, &others);
    write_records(home, &without, &campaign_json(&identity));
    corpus.retire(&gone);
    settle(&owner);
    sweep_jobs(&owner, None);
    let family = beside(&owner);
    assert_eq!(tombstoned(&family).len(), 1);

    let later = corpus.publish("later", "later text");
    settle(&owner);
    settle(&owner);
    assert_eq!(tombstoned(&family).len(), 1);
    assert!(indexed_objects(&owner).contains(&later));

    // One slice, which catches up and so leaves the row that stands below its checkpoint.
    let catch_up = || {
        let outcome = owner.run_slice(&slice_budget());
        assert!(matches!(outcome, SliceOutcome::CaughtUp(_)), "{outcome:?}");
        assert_eq!(tombstoned(&family).len(), 1);
    };
    records(home);
    corpus.publish("latest", "latest text");
    catch_up();
    settle(&owner);
    assert_eq!(tombstoned(&family), Vec::<String>::new());

    // The hook stands enabled and the next row is eligible when the manifest goes.
    corpus.retire(&later);
    catch_up();
    sweep_jobs(&owner, None);
    std::fs::remove_file(home.join(ADMISSION_DIR).join(MANIFEST_RECORD)).unwrap();
    let outcome = owner.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Closed(_)), "{outcome:?}");
    assert_eq!(tombstoned(&family).len(), 1);
    records(home);
    // The slice that refused closed the family; the next one reopens it and finds it at the tip.
    settle(&owner);
    assert_eq!(tombstoned(&family), Vec::<String>::new());
}

/// The daemon's cancellation lands between two pages of a cleanup: the committed page stands, the loop ends, and the
/// next slice goes on behind the page. A row of that page that its job kept then waits for the pass behind. It rejects
/// a slice that runs on once cancelled, one that undoes the page, and one that begins the scan again each time.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_message_cleanup_cancelled_between_two_pages_goes_on_behind_the_page() {
    const PAGE: usize = 64;
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let owner = Arc::new(current_owner(home, &corpus));
    owner.pause_claim_sources();
    let gone: Vec<String> = (0..PAGE + 6)
        .map(|index| corpus.publish(&format!("gone-{index}"), "gone text"))
        .collect();
    settle(&owner);
    gone.iter().for_each(|object| corpus.retire(object));
    settle(&owner);
    let family = beside(&owner);
    let ended = tombstoned(&family);
    assert_eq!(ended.len(), PAGE + 6);
    sweep_jobs(&owner, Some(&ended[0]));

    let cancel = CancellationToken::new();
    let (cancelled, observed) = std::sync::mpsc::channel();
    let observed = std::sync::Mutex::new(observed);
    let stop = cancel.clone();
    let ended_by_the_loop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let saw = Arc::clone(&ended_by_the_loop);
    owner.tap_slice_events_for_test(move |event| match event {
        SliceEvent::MessageCleanupPage => {
            stop.cancel();
            // The loop has cancelled the slice's budget once it says so.
            let said = observed.lock().unwrap().recv_timeout(PAUSE_WAIT);
            saw.store(said.is_ok(), std::sync::atomic::Ordering::SeqCst);
        }
        SliceEvent::Cancelled => {
            let _ = cancelled.send(());
        }
        _ => {}
    });
    let loops = daemon::search_lifecycle_owner::run_slices(Arc::clone(&owner), cancel);
    let ended_in_time = tokio::time::timeout(3 * PAUSE_WAIT, loops).await;
    ended_in_time.expect("the loop ends with the cancellation");
    assert!(ended_by_the_loop.load(std::sync::atomic::Ordering::SeqCst));
    let left: Vec<String> = [&ended[..1], &ended[PAGE..]].concat();
    assert_eq!(tombstoned(&family), left, "the first page and no other");

    owner.tap_slice_events_for_test(|_| {});
    sweep_jobs(&owner, None);
    settle(&owner);
    assert_eq!(tombstoned(&family), ended[..1], "the rest behind the page");
    settle(&owner);
    assert_eq!(tombstoned(&family), Vec::<String>::new());
    owner.shutdown().await.unwrap();
}

/// A cleanup that meets a damaged family quarantines it and reports nothing, and the next slice asks for the rebuild.
/// It rejects a caller that drops the error, which leaves the family to serve.
#[test]
fn a_message_cleanup_over_a_damaged_family_earns_its_corruption_rebuild() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let gone = corpus.publish("gone", "gone text");
    let owner = current_owner(home, &corpus);
    corpus.retire(&gone);
    settle(&owner);
    sweep_jobs(&owner, None);
    beside(&owner)
        .execute_batch("DROP TABLE exact_associations")
        .unwrap();
    settle(&owner);
    let outcome = owner.run_slice(&slice_budget());
    assert!(
        matches!(outcome, SliceOutcome::Rebuild(Cause::Corruption)),
        "{outcome:?}"
    );
}

/// The first commit behind the family deletes an artifact, which no catch-up episode propagates, so each episode is
/// refused ahead of the hold. Under the lease of its hold the family stays blocked there. Behind a restart the first
/// slice asks for the rebuild all the same, and the consumer's acknowledgement stands ahead of the deletion. It rejects
/// a slice that tells the hold's lease from the episode's end alone, which keeps the old family and its seed. The same
/// holds where a hook that the catch-up asks is left out of the manifest, so that no episode runs.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_restart_asks_for_the_rebuild_where_the_next_commit_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let home = root.path();
    let corpus = Corpus::open(home);
    corpus.seed();
    let first = current_owner(home, &corpus);
    let acknowledged = corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap();
    let deletion = ArtifactDeletionRequest {
        intent: support::embedding_fixtures::intent("delete-artifact"),
        identity: ArtifactDeletionIdentity::Digest(sha256_hex(b"kept text")),
        kind: ArtifactDeletionKind::Delete,
        operator_id: None,
        target_locator: None,
        reason: None,
        deleted_at: now(),
    };
    corpus.kernel.delete_artifact(deletion).unwrap();
    let refused = |outcome: &SliceOutcome| {
        matches!(outcome, SliceOutcome::CaughtUp(report)
            if matches!(report.end, EpisodeEnd::Blocked(Blocked::DeletionUnpropagated { .. })))
    };
    let outcome = first.run_slice(&slice_budget());
    assert!(refused(&outcome), "{outcome:?}");
    let identity = identity(&kernel_incarnation_id(home));
    let others: Vec<_> = (ProjectionHook::ALL.into_iter())
        .filter(|hook| *hook != ProjectionHook::GitDurableRows)
        .collect();
    let without = manifest_json(&identity, &others);
    write_records(home, &without, &campaign_json(&identity));
    let outcome = first.run_slice(&slice_budget());
    assert!(matches!(outcome, SliceOutcome::Blocked(_)), "{outcome:?}");
    first.shutdown().await.unwrap();
    drop(first);
    drop(corpus);

    for hooks in [&ProjectionHook::ALL[..], &others] {
        let manifest = manifest_json(&identity, hooks);
        write_records(home, &manifest, &campaign_json(&identity));
        let corpus = Corpus::open(home);
        let owner = owner(home, &corpus.kernel);
        let outcome = owner.run_slice(&slice_budget());
        assert!(
            matches!(outcome, SliceOutcome::Rebuild(Cause::CatchUpHoldLost)),
            "{outcome:?}"
        );
        let stands = corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap();
        assert_eq!(stands, acknowledged);
        owner.shutdown().await.unwrap();
    }
}
