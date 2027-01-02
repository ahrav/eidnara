use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::mpsc;

use kernel::source_identity::OccurrenceClass;
use kernel::{
    AdmissionEvent, AdmissionRequest, ArtifactHandle, CommitIntent, DecisionPayload, DecisionSpec,
    DomainSpec, EventKind, KernelStore, LiveDescriptor, SourceClass, TaintClass,
};
use memory_store::contradiction_candidates::StoredCandidate;

use super::*;
use crate::contradiction_candidates::pass::{Descriptor, PassBounds, score_publication};
use crate::contradiction_candidates::scorer::{CandidateInput, score_descriptor};
use crate::contradiction_candidates::{Candidates, Checkpoint, Count as CandidateCount};
use crate::kernel_routes::read::MAX_READ_OBJECT_IDS;

const SESSION: &str = "ses";
const TOPIC: &str = "kernel snapshot ledger quorum lease";

fn candidate_config(capture: bool, candidates: bool) -> DaemonConfig {
    let mut config = default_test_config();
    config.model_chain.clear();
    config.source_capture_enabled = capture;
    config.contradiction_candidates_enabled = candidates;
    config
}

async fn candidate_handler(
    config: DaemonConfig,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::new(ProducerState::default()), config.clone()).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
    bound.config = config;
    handler.bind_route(test_route(7), bound);
    (handler, store, dir, project)
}

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "candidate-pass-test".to_owned(),
        operation_key: key.to_owned(),
        request_digest: kernel::source_identity::identity_digest(key.as_bytes()),
        actor: "test".to_owned(),
        cause: "fixture".to_owned(),
    }
}

fn admission(object_id: &str, kind: EventKind) -> AdmissionRequest {
    AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object_id.to_owned()),
        source_class: Some(SourceClass::TrustedLocalCode),
        taint_class: Some(TaintClass::CurrentCode),
        event: AdmissionEvent {
            kind,
            trigger_object_id: None,
            approval_object_id: None,
            evidence_id: None,
            reason: "fixture".to_owned(),
        },
    }
}

fn memory_domain() -> DomainSpec {
    DomainSpec {
        domain_id: crate::canonical_memory::MEMORY_DOMAIN_ID.to_owned(),
        object_id: "memory-domain".to_owned(),
        name: "memory".to_owned(),
        source_kind: "fixture".to_owned(),
        source_id: "memory".to_owned(),
        source_revision: 1,
        sensitivity: kernel::Sensitivity::Normal,
    }
}

fn seed(
    kernel: &KernelStore,
    project: &kernel_routes::ProjectBinding,
    decisions: &[(&str, &str, EventKind)],
) {
    kernel
        .commit(intent(&format!("seed-{}", decisions[0].0)), |envelope| {
            if !envelope.domain_exists(crate::canonical_memory::MEMORY_DOMAIN_ID)? {
                envelope.insert_domain(memory_domain())?;
            }
            let scope = project.scope_spec(crate::canonical_memory::MEMORY_DOMAIN_ID);
            if envelope.scope_terms(&scope.scope_id)?.is_none() {
                envelope.insert_scope(scope)?;
            }
            for (name, summary, _) in decisions {
                envelope.insert_decision(DecisionSpec {
                    decision_id: format!("decision-{name}"),
                    object_id: format!("object-{name}"),
                    domain_id: crate::canonical_memory::MEMORY_DOMAIN_ID.to_owned(),
                    proposition_id: None,
                    scope_id: Some(project.scope_id()),
                    anchor_id: None,
                    evidence_id: None,
                    decision_kind: "architecture".to_owned(),
                    payload: DecisionPayload {
                        summary: (*summary).to_owned(),
                        rationale: "fixture".to_owned(),
                    },
                    source_kind: "fixture".to_owned(),
                    source_id: format!("lineage-{name}"),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                envelope
                    .record_admission(admission(&format!("object-{name}"), EventKind::Other))?;
            }
            Ok(String::new())
        })
        .unwrap();
    for (name, _, kind) in decisions {
        if *kind != EventKind::Other {
            kernel
                .commit(intent(&format!("event-{name}")), |envelope| {
                    envelope.record_admission(admission(&format!("object-{name}"), *kind))?;
                    Ok(String::new())
                })
                .unwrap();
        }
    }
}

fn opencode_user(id: &str, created: u64, text: &str) -> Value {
    json!({
        "info": { "id": id, "sessionID": SESSION, "role": "user", "time": { "created": created } },
        "parts": [{ "type": "text", "text": text }],
    })
}

fn window(index: u64, text: &str) -> Vec<Value> {
    vec![opencode_user(
        &format!("msg_{index:03}"),
        1_700_000_000_000 + index * 1_000,
        text,
    )]
}

fn publish(handler: &Handler, project: &Path, window: &[Value], candidates: bool) {
    let project = kernel_routes::ProjectBinding::new(project);
    publish_as(handler, project, window, candidates);
}

/// [`publish`] of a window whose pass is offered the reading `project`.
fn publish_as(
    handler: &Handler,
    project: kernel_routes::ProjectBinding,
    window: &[Value],
    candidates: bool,
) {
    let offer = source_capture::Offer {
        profile: SerializerProfile::OpencodeAiSdk,
        session_id: SESSION.to_owned(),
        project,
        window: window.iter().cloned().map(Arc::new).collect(),
        epoch: handler.source_capture.epoch(),
        documents: None,
        candidates,
        transient_tools: Default::default(),
        transient_answers: TransientAnswers::default(),
    };
    handler
        .capture_after_response(offer)
        .expect("a charged window")
        .run();
}

/// Waits until the publication and its pass are over. The publication's task spawns the pass on the same tracker before it ends, so the tracker is empty only once both are.
async fn settle(handler: &Handler) {
    for _ in 0..1_000 {
        if handler.tasks.is_empty() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the publication or its pass never finished");
}

/// Runs a transform of the user's `text` on route 7 as the transport does, its capture behind the response, and waits
/// until the publication and its pass are over.
async fn transform_and_settle(handler: &Handler, text: &str) {
    let captured = transform_on_and_settle(handler, 7, window(0, text)).await;
    assert!(captured, "capture runs after the response");
}

/// The same of the window `native` on the route `channel`. Returns whether the response had a capture behind it.
async fn transform_on_and_settle(handler: &Handler, channel: u16, native: Vec<Value>) -> bool {
    let messages: Vec<IngressMessage> = codec::decode_opencode(&native)
        .messages
        .into_iter()
        .map(|mut message| {
            message.ck.meta.created_at_ms = Some(1_000 + message.ordinal as i64);
            message
        })
        .collect();
    let mut request = request_with_usage(messages, 1_000, 200_000);
    request["serializer_profile"] = json!("opencode-aisdk");
    request["native_messages"] = json!(native);
    request["base_revision"] = json!("base-0");
    let request = handler.test_client_prepare_request(request);
    let mut outcome = handler
        .handle_transform_for_test(test_route(channel), request)
        .await;
    let capture = outcome.take_after_response();
    let PreparedOutcome::Response(output) = outcome else {
        panic!("the transform gave no response");
    };
    let mut bytes = Vec::new();
    output.measure().unwrap().write_to(&mut bytes).unwrap();
    let answer: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(answer["status"], "ok", "{answer}");
    let captured = capture.is_some();
    if let Some(capture) = capture {
        capture.run();
    }
    settle(handler).await;
    captured
}

async fn until(handler: &Handler, name: &str, value: u64) {
    for _ in 0..1_000 {
        if counts(handler)[name] == value {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("{name} never reached {value}: {}", counts(handler));
}

fn counts(handler: &Handler) -> Value {
    handler.contradiction_candidates.report()
}

fn capture_report(handler: &Handler) -> Value {
    handler.source_capture.report(false, now_ms())
}

fn rows(store: &MemoryStore) -> Vec<StoredCandidate> {
    let mut rows: Vec<StoredCandidate> = store
        .candidate_sweep_page(0, 100_000)
        .unwrap()
        .into_iter()
        .map(|(_, row)| row)
        .collect();
    rows.sort_by(|a, b| {
        (&a.evidence_id, &a.decision_object_id).cmp(&(&b.evidence_id, &b.decision_object_id))
    });
    rows
}

fn kernel_of(handler: &Handler) -> Arc<KernelStore> {
    handler.kernel.kernel_store().unwrap()
}

fn live_messages(kernel: &KernelStore) -> Vec<LiveDescriptor> {
    kernel
        .live_source_descriptors(
            OccurrenceClass::Messages,
            kernel.tip().unwrap(),
            None,
            NonZeroUsize::new(64).unwrap(),
            &kernel::applicability::EvalBudget::unbounded(),
        )
        .unwrap()
        .rows
}

fn retained_text(kernel: &KernelStore, row: &LiveDescriptor) -> String {
    let handle = ArtifactHandle {
        digest: row.detail.artifact_digest.clone(),
        evidence_id: row.detail.evidence_id.clone(),
    };
    String::from_utf8(kernel.read_artifact(&handle).unwrap()).unwrap()
}

fn park(handler: &Handler) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (entered_tx, entered) = mpsc::channel();
    let (release, release_rx) = mpsc::channel::<()>();
    let release_rx = Mutex::new(release_rx);
    *handler.contradiction_candidates.before_pass.lock().unwrap() = Some(Arc::new(move || {
        let _ = entered_tx.send(());
        let _ = release_rx.lock().unwrap().recv();
    }));
    (entered, release)
}

fn unhook(handler: &Handler) {
    *handler.contradiction_candidates.before_pass.lock().unwrap() = None;
}

fn entered(receiver: &mpsc::Receiver<()>) {
    receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the pass reached its hook");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_route_without_consent_offers_no_pass_and_writes_no_row() {
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, false)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    seed(
        &kernel_of(&handler),
        &binding,
        &[("one", TOPIC, EventKind::Other)],
    );
    for index in 0..3 {
        publish(
            &handler,
            &project,
            &window(index, &format!("{TOPIC} note {index}")),
            false,
        );
        settle(&handler).await;
    }
    assert_eq!(capture_report(&handler)["units_published"], 3);
    assert!(
        counts(&handler)
            .as_object()
            .unwrap()
            .values()
            .all(|value| value == 0),
        "{}",
        counts(&handler)
    );
    assert!(rows(&store).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pass_starts_only_after_the_job_releases_the_slot_and_the_gate() {
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    seed(
        &kernel_of(&handler),
        &binding,
        &[("one", TOPIC, EventKind::Other)],
    );
    let (publishing_tx, publishing) = mpsc::channel();
    let (go, go_rx) = mpsc::channel::<()>();
    let go_rx = Mutex::new(go_rx);
    *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(move || {
        let _ = publishing_tx.send(());
        let _ = go_rx.lock().unwrap().recv();
    }));
    let gate = Arc::clone(&handler.capture_commit_gate);
    let capture = Arc::clone(&handler.source_capture);
    let observed = Arc::new(Mutex::new(None));
    let seen = Arc::clone(&observed);
    *handler.contradiction_candidates.before_pass.lock().unwrap() = Some(Arc::new(move || {
        *seen.lock().unwrap() = Some((capture.is_idle(), gate.try_lock().is_ok()));
    }));
    let scoring_gate = Arc::clone(&handler.capture_commit_gate);
    let scoring = Arc::new(Mutex::new(Vec::new()));
    let scored = Arc::clone(&scoring);
    *handler
        .contradiction_candidates
        .before_descriptor
        .lock()
        .unwrap() = Some(Arc::new(move |_| {
        scored.lock().unwrap().push(scoring_gate.try_lock().is_ok());
    }));
    publish(
        &handler,
        &project,
        &window(0, &format!("{TOPIC} first")),
        true,
    );
    publishing
        .recv_timeout(Duration::from_secs(10))
        .expect("the job reached its publish hook");
    assert_eq!(counts(&handler)["offered"], 0);
    assert!(rows(&store).is_empty());
    go.send(()).unwrap();
    settle(&handler).await;
    *handler.source_capture.before_publish.lock().unwrap() = None;
    unhook(&handler);
    assert_eq!(
        *observed.lock().unwrap(),
        Some((true, true)),
        "the pass runs with the slot released and the commit gate free"
    );
    let block = counts(&handler);
    for (name, value) in [
        ("offered", 1),
        ("admitted", 1),
        ("completed", 1),
        ("active", 0),
    ] {
        assert_eq!(block[name], value, "{name}: {block}");
    }
    assert_eq!(rows(&store).len(), 1);
    publish(
        &handler,
        &project,
        &window(0, &format!("{TOPIC} first")),
        true,
    );
    settle(&handler).await;
    assert_eq!(
        counts(&handler)["offered"],
        1,
        "a repeated window is a memo hit, publishes nothing, and offers no pass"
    );
    assert_eq!(
        capture_report(&handler)["completed"],
        2,
        "each job still ends in exactly one terminal count"
    );
    let before = rows(&store);
    handler.source_capture.forget_memo_for_test();
    publish(
        &handler,
        &project,
        &window(0, &format!("{TOPIC} first")),
        true,
    );
    settle(&handler).await;
    assert!(capture_report(&handler)["units_replayed"].as_u64().unwrap() >= 1);
    assert_eq!(
        counts(&handler)["completed"],
        2,
        "a replayed unit is scored again"
    );
    let after = rows(&store);
    assert_eq!(after.len(), before.len());
    for (earlier, later) in before.iter().zip(&after) {
        assert_eq!(
            (&earlier.evidence_id, &earlier.decision_object_id),
            (&later.evidence_id, &later.decision_object_id)
        );
        assert!(later.publish_tip >= earlier.publish_tip);
    }
    *handler
        .contradiction_candidates
        .before_descriptor
        .lock()
        .unwrap() = None;
    let scoring = scoring.lock().unwrap();
    assert!(
        !scoring.is_empty() && scoring.iter().all(|free| *free),
        "the commit gate is free while each descriptor is scored"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_second_offer_while_a_pass_runs_is_refused_and_a_cancel_still_ends_the_pass() {
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    seed(
        &kernel_of(&handler),
        &binding,
        &[("one", TOPIC, EventKind::Other)],
    );
    let (reached, release) = park(&handler);
    publish(
        &handler,
        &project,
        &window(0, &format!("{TOPIC} first")),
        true,
    );
    entered(&reached);
    publish(
        &handler,
        &project,
        &window(1, &format!("{TOPIC} second")),
        true,
    );
    until(&handler, "refused_pass_busy", 1).await;
    assert_eq!(counts(&handler)["active"], 1);
    release.send(()).unwrap();
    settle(&handler).await;
    assert_eq!(
        rows(&store).len(),
        1,
        "the refused publication wrote nothing"
    );
    assert_eq!(counts(&handler)["active"], 0);
    unhook(&handler);

    let cancel = handler.cancel.clone();
    *handler
        .contradiction_candidates
        .before_descriptor
        .lock()
        .unwrap() = Some(Arc::new(move |index| {
        if index == 1 {
            cancel.cancel();
            // The async side raises the budget's interrupt once it observes the cancel.
            std::thread::sleep(Duration::from_millis(300));
        }
    }));
    let mut native = window(2, &format!("{TOPIC} third"));
    native.extend(window(3, &format!("{TOPIC} fourth")));
    native.extend(window(4, &format!("{TOPIC} fifth")));
    publish(&handler, &project, &native, true);
    until(&handler, "budget_exhausted", 1).await;
    until(&handler, "active", 0).await;
    *handler
        .contradiction_candidates
        .before_descriptor
        .lock()
        .unwrap() = None;
    assert_eq!(counts(&handler)["descriptors_unscored"], 2);
    assert_eq!(
        rows(&store).len(),
        2,
        "the cancelled pass wrote the rows of its first descriptor only"
    );
}

/// The pass budget runs from admission, so a pass queued behind a saturated blocking pool for longer than its budget ends `deadline` as soon as it runs, writes nothing, and releases the permit it held while queued.
#[test]
fn a_pass_queued_past_its_budget_ends_at_the_deadline_it_was_admitted_under() {
    let counts = a_pass_queued_past_its_budget(|_| {});
    assert_eq!(counts["deadline"], 1, "{counts}");
    assert_eq!(counts["completed"], 0, "{counts}");
    assert_eq!(counts["descriptors_unscored"], 1, "{counts}");
    assert_eq!(counts["active"], 0, "{counts}");
    assert!(
        counts["pass_ms_last"].as_u64().unwrap() >= 600,
        "the pass's wall time runs from its admission: {counts}"
    );
}

/// The deadline a queued pass was admitted under names its end whatever the Kernel's state when the pass starts.
#[test]
fn a_pass_queued_past_its_budget_ends_at_the_deadline_when_the_kernel_is_gone_too() {
    let counts = a_pass_queued_past_its_budget(|handler| {
        handler
            .kernel
            .mark_unavailable(kernel_routes::UnavailableKind::Store);
    });
    assert_eq!(counts["deadline"], 1, "{counts}");
    assert_eq!(counts["kernel_unavailable"], 0, "{counts}");
    assert_eq!(counts["descriptors_unscored"], 1, "{counts}");
    assert_eq!(counts["active"], 0, "{counts}");
}

/// Queues one admitted pass behind a full blocking pool for 600 ms under a 200 ms budget, runs `before_release` while it waits, releases the pool, and returns the candidate counts once the pass settles.
fn a_pass_queued_past_its_budget(before_release: impl Fn(&Handler)) -> Value {
    const BLOCKING_THREADS: usize = 8;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .max_blocking_threads(BLOCKING_THREADS)
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
        let binding = kernel_routes::ProjectBinding::new(&project);
        seed(
            &kernel_of(&handler),
            &binding,
            &[("one", TOPIC, EventKind::Other)],
        );
        *handler.contradiction_candidates.test_bounds.lock().unwrap() = Some(PassBounds {
            budget: Duration::from_millis(200),
            ..PassBounds::default()
        });
        // `before_publish` enqueues `BLOCKING_THREADS` occupiers from the job's closure, ahead of the pass the job settles.
        let released = Arc::new(AtomicBool::new(false));
        let occupiers = Arc::clone(&released);
        let runtime = tokio::runtime::Handle::current();
        *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(move || {
            for _ in 0..BLOCKING_THREADS {
                let released = Arc::clone(&occupiers);
                runtime.spawn_blocking(move || {
                    while !released.load(std::sync::atomic::Ordering::Relaxed) {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                });
            }
        }));
        publish(
            &handler,
            &project,
            &window(0, &format!("{TOPIC} first")),
            true,
        );
        until(&handler, "admitted", 1).await;
        *handler.source_capture.before_publish.lock().unwrap() = None;
        tokio::time::sleep(Duration::from_millis(600)).await;
        assert_eq!(
            counts(&handler)["active"],
            1,
            "the queued pass holds the permit"
        );
        assert!(rows(&store).is_empty(), "the pass has not run");
        before_release(&handler);
        released.store(true, std::sync::atomic::Ordering::Relaxed);
        settle(&handler).await;
        let counts = counts(&handler);
        assert!(
            rows(&store).is_empty(),
            "a pass past its budget writes nothing"
        );
        drop(handler);
        counts
    })
}

struct Core {
    dir: tempfile::TempDir,
    kernel: Arc<KernelStore>,
    store: Arc<MemoryStore>,
    project: kernel_routes::ProjectBinding,
    counts: Candidates,
    /// The interrupt of every budget `score` builds, so a hook can stop the pass between checks.
    interrupt: Arc<AtomicBool>,
}

impl Core {
    fn open(bounds: PassBounds) -> Self {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("kernel")).unwrap();
        let kernel = Arc::new(KernelStore::open(dir.path().join("kernel")).unwrap());
        let store = Arc::new(MemoryStore::open_for_test(dir.path(), "pass"));
        let project = kernel_routes::ProjectBinding::new(&dir.path().join("project"));
        kernel
            .commit(intent("domain"), |envelope| {
                envelope.insert_domain(memory_domain())?;
                Ok(String::new())
            })
            .unwrap();
        let counts = Candidates::default();
        *counts.test_bounds.lock().unwrap() = Some(bounds);
        Self {
            dir,
            kernel,
            store,
            project,
            counts,
            interrupt: Arc::new(AtomicBool::new(false)),
        }
    }

    fn descriptor(&self, name: &str, text: &str) -> Descriptor {
        let payload = text.as_bytes().to_vec();
        let mut request = intent(&format!("evidence-{name}"));
        request.request_digest = kernel::source_identity::identity_digest(&payload);
        let handle = self
            .kernel
            .ingest_exact_artifact(kernel::ArtifactIngestRequest {
                intent: request,
                payload,
                evidence_id: format!("srcev:{name}"),
                object_id: format!("srcev-object:{name}"),
                object_kind: "evidence".to_owned(),
                domain_id: crate::canonical_memory::MEMORY_DOMAIN_ID.to_owned(),
                source_kind: "messages".to_owned(),
                source_id: format!("native/{name}"),
                source_revision: 1,
                media_type: "text/plain".to_owned(),
                retention_class: "canonical".to_owned(),
                retain_until: None,
                asserted_sensitivity: kernel::Sensitivity::Normal,
                provider_egress: kernel::ProviderEgress::LocalOnly,
                provenance: None,
            })
            .unwrap();
        Descriptor {
            evidence_id: handle.evidence_id,
            text: text.to_owned(),
        }
    }

    fn score(&self, descriptors: &[Descriptor]) -> CandidateCount {
        let budget = kernel::applicability::EvalBudget::new(
            Some(Instant::now() + self.counts.bounds().budget),
            Arc::clone(&self.interrupt),
        );
        let tip = self.kernel.tip().unwrap();
        let jobs = self.store.memory_reviewer_status_facts().unwrap();
        let end = score_publication(
            &self.kernel,
            &self.store,
            &self.project,
            descriptors,
            &self.counts,
            &budget,
            now_ms(),
        );
        assert_eq!(self.kernel.tip().unwrap(), tip, "a pass commits nothing");
        assert_eq!(self.store.memory_reviewer_status_facts().unwrap(), jobs);
        end
    }

    fn count(&self, name: &str) -> u64 {
        self.counts.report()[name].as_u64().unwrap()
    }

    fn rows_for(&self, evidence_id: &str) -> Vec<String> {
        rows(&self.store)
            .into_iter()
            .filter(|row| row.evidence_id == evidence_id)
            .map(|row| row.decision_object_id)
            .collect()
    }

    fn interrupt_at(&self, stop: Checkpoint) {
        let interrupt = Arc::clone(&self.interrupt);
        *self.counts.before_check.lock().unwrap() = Some(Arc::new(move |check| {
            if check == stop {
                interrupt.store(true, Ordering::Release);
            }
        }));
    }
}

#[test]
fn the_candidate_set_keeps_the_newest_scope_matched_decisions_of_the_project_and_counts_the_cut() {
    let core = Core::open(PassBounds {
        decisions: 4,
        ..PassBounds::default()
    });
    for decision in [
        ("oldest", TOPIC, EventKind::Other),
        ("older", TOPIC, EventKind::Other),
        ("stale", TOPIC, EventKind::MarkStale),
        ("disputed", TOPIC, EventKind::MarkDisputed),
        ("contradicted", TOPIC, EventKind::Contradict),
        ("active", TOPIC, EventKind::Other),
        ("newest", TOPIC, EventKind::Other),
    ] {
        seed(&core.kernel, &core.project, &[decision]);
    }
    let other = kernel_routes::ProjectBinding::new(&core.dir.path().join("other"));
    seed(
        &core.kernel,
        &other,
        &[("foreign", TOPIC, EventKind::Other)],
    );
    let descriptor = core.descriptor("d0", TOPIC);
    assert_eq!(
        core.score(std::slice::from_ref(&descriptor)),
        CandidateCount::Completed
    );
    assert_eq!(
        core.count("candidates_truncated"),
        2,
        "the count is the decisions cut, not the passes that cut"
    );
    let mut kept = core.rows_for(&descriptor.evidence_id);
    kept.sort();
    assert_eq!(
        kept,
        [
            "object-active",
            "object-disputed",
            "object-newest",
            "object-stale"
        ],
        "explicit search hides the contradicted one, the two oldest are cut, and the other project's is never read"
    );
    assert_eq!(core.count("summaries_loaded"), 4);
}

#[test]
fn a_superseded_decision_is_never_scored_and_the_default_bounds_are_the_named_constants() {
    use crate::contradiction_candidates::pass::{
        CANDIDATE_PASS_BUDGET, CANDIDATES_PER_PASS, MAX_CANDIDATE_DECISIONS,
        MAX_CANDIDATE_ROWS_PER_PROJECT, MAX_CANDIDATE_SUMMARY_BYTES,
    };
    assert_eq!(
        PassBounds::default(),
        PassBounds {
            rows_per_pass: CANDIDATES_PER_PASS,
            decisions: MAX_CANDIDATE_DECISIONS,
            summary_bytes: MAX_CANDIDATE_SUMMARY_BYTES,
            rows_per_project: MAX_CANDIDATE_ROWS_PER_PROJECT,
            budget: CANDIDATE_PASS_BUDGET,
        }
    );
    assert_eq!(
        (
            CANDIDATES_PER_PASS,
            MAX_CANDIDATE_DECISIONS,
            MAX_CANDIDATE_ROWS_PER_PROJECT
        ),
        (64, 4096, 4096)
    );
    let core = Core::open(PassBounds::default());
    seed(
        &core.kernel,
        &core.project,
        &[("replaced", TOPIC, EventKind::Other)],
    );
    let successor = DecisionSpec {
        decision_id: "decision-replacement".to_owned(),
        object_id: "object-replacement".to_owned(),
        domain_id: crate::canonical_memory::MEMORY_DOMAIN_ID.to_owned(),
        proposition_id: None,
        scope_id: Some(core.project.scope_id()),
        anchor_id: None,
        evidence_id: None,
        decision_kind: "architecture".to_owned(),
        payload: DecisionPayload {
            summary: "unrelated wording about another subject entirely".to_owned(),
            rationale: "fixture".to_owned(),
        },
        source_kind: "fixture".to_owned(),
        source_id: "lineage-replaced".to_owned(),
        source_revision: 2,
        sensitivity: kernel::Sensitivity::Normal,
    };
    core.kernel
        .commit(intent("supersede"), |envelope| {
            envelope.correct_decision("object-replaced", successor)?;
            Ok(String::new())
        })
        .unwrap();
    let descriptor = core.descriptor("d0", TOPIC);
    core.score(std::slice::from_ref(&descriptor));
    assert!(core.rows_for(&descriptor.evidence_id).is_empty());
    assert_eq!(
        core.count("summaries_loaded"),
        0,
        "the replaced decision is no longer served, and its replacement has no admission of its own"
    );
}

#[test]
fn the_summary_byte_cut_skips_payloads_before_any_load() {
    let core = Core::open(PassBounds::default());
    seed(
        &core.kernel,
        &core.project,
        &[
            ("first", TOPIC, EventKind::Other),
            ("second", TOPIC, EventKind::Other),
            ("third", TOPIC, EventKind::Other),
        ],
    );
    let (_, size) = core
        .kernel
        .decision_payload_sizes_as_of(&["object-first".to_owned()], core.kernel.tip().unwrap())
        .unwrap()[0];
    *core.counts.test_bounds.lock().unwrap() = Some(PassBounds {
        summary_bytes: size + size / 2,
        ..PassBounds::default()
    });
    let descriptor = core.descriptor("d0", TOPIC);
    core.score(std::slice::from_ref(&descriptor));
    assert_eq!(core.count("summaries_loaded"), 1);
    assert_eq!(core.count("summaries_cut_bytes"), 2 * size);
    assert!(core.count("summaries_cut_bytes") > 0);
    assert_eq!(core.rows_for(&descriptor.evidence_id).len(), 1);
}

#[test]
fn an_oversize_descriptor_writes_nothing_and_an_unscorable_summary_leaves_the_others() {
    let core = Core::open(PassBounds::default());
    let huge = format!("{TOPIC} {}", "word ".repeat(2_000));
    seed(
        &core.kernel,
        &core.project,
        &[
            ("plain", TOPIC, EventKind::Other),
            ("huge", &huge, EventKind::Other),
            ("stopwords", "the and with from this", EventKind::Other),
        ],
    );
    let oversize = Descriptor {
        evidence_id: "srcev:oversize".to_owned(),
        text: "x".repeat(65_537),
    };
    let scored = core.descriptor("d1", TOPIC);
    assert_eq!(
        core.score(&[oversize.clone(), scored.clone()]),
        CandidateCount::Completed
    );
    assert_eq!(core.count("descriptors_refused_oversize"), 1);
    assert!(core.rows_for(&oversize.evidence_id).is_empty());
    assert_eq!(
        core.count("summaries_unscorable"),
        2,
        "the over-bound summary and the one the floor empties"
    );
    assert_eq!(core.rows_for(&scored.evidence_id), ["object-plain"]);
}

#[test]
fn a_deadline_during_the_third_descriptor_leaves_the_first_two() {
    let core = Core::open(PassBounds {
        budget: Duration::from_millis(500),
        ..PassBounds::default()
    });
    let names: Vec<String> = (0..5).map(|index| format!("c{index}")).collect();
    let decisions: Vec<(&str, &str, EventKind)> = names
        .iter()
        .map(|name| (name.as_str(), TOPIC, EventKind::Other))
        .collect();
    seed(&core.kernel, &core.project, &decisions);
    let descriptors: Vec<Descriptor> = (0..5)
        .map(|index| core.descriptor(&format!("d{index}"), &format!("{TOPIC} {index}")))
        .collect();
    *core.counts.before_descriptor.lock().unwrap() = Some(Arc::new(|index| {
        if index == 2 {
            std::thread::sleep(Duration::from_millis(700));
        }
    }));
    assert_eq!(core.score(&descriptors), CandidateCount::Deadline);
    for (index, descriptor) in descriptors.iter().enumerate() {
        assert_eq!(
            core.rows_for(&descriptor.evidence_id).len(),
            if index < 2 { 4 } else { 0 },
            "descriptor {index}"
        );
    }
    assert_eq!(core.count("descriptors_unscored"), 3);
    assert_eq!(core.count("deadline"), 1);
}

#[test]
fn a_budget_spent_before_the_pass_writes_nothing_and_counts_every_descriptor() {
    let core = Core::open(PassBounds {
        budget: Duration::ZERO,
        ..PassBounds::default()
    });
    seed(
        &core.kernel,
        &core.project,
        &[("one", TOPIC, EventKind::Other)],
    );
    let descriptors: Vec<Descriptor> = (0..3)
        .map(|index| core.descriptor(&format!("d{index}"), TOPIC))
        .collect();
    assert_eq!(core.score(&descriptors), CandidateCount::Deadline);
    assert!(rows(&core.store).is_empty());
    assert_eq!(core.count("descriptors_unscored"), 3);
    assert_eq!(core.count("deadline"), 1);
}

#[test]
fn the_row_caps_hold_per_descriptor_per_pass_and_per_project_and_a_replay_keeps_the_rows() {
    let names: Vec<String> = (0..5).map(|index| format!("c{index}")).collect();
    let decisions: Vec<(&str, &str, EventKind)> = names
        .iter()
        .map(|name| (name.as_str(), TOPIC, EventKind::Other))
        .collect();
    let core = Core::open(PassBounds {
        rows_per_pass: 6,
        ..PassBounds::default()
    });
    seed(&core.kernel, &core.project, &decisions);
    let first = core.descriptor("d0", TOPIC);
    let second = core.descriptor("d1", &format!("{TOPIC} again"));
    core.score(&[first.clone(), second.clone()]);
    assert_eq!(
        core.rows_for(&first.evidence_id).len(),
        4,
        "K + 1 overlaps keep K"
    );
    assert_eq!(
        core.rows_for(&second.evidence_id).len(),
        2,
        "M cuts in publish order"
    );
    assert_eq!(core.count("rows_written"), 6);
    assert_eq!(core.count("dropped_at_cap"), 2);
    let before = rows(&core.store);
    seed(
        &core.kernel,
        &core.project,
        &[(
            "later",
            "unrelated wording elsewhere entirely",
            EventKind::Other,
        )],
    );
    core.score(&[first.clone(), second.clone()]);
    let after = rows(&core.store);
    assert_eq!(after.len(), before.len());
    for (earlier, later) in before.iter().zip(&after) {
        assert_eq!(
            (&earlier.evidence_id, &earlier.decision_object_id),
            (&later.evidence_id, &later.decision_object_id)
        );
        assert!(later.publish_tip > earlier.publish_tip);
    }
    let full = core.descriptor("d2", &format!("{TOPIC} third"));
    *core.counts.test_bounds.lock().unwrap() = Some(PassBounds {
        rows_per_pass: 4,
        ..PassBounds::default()
    });
    core.score(&[full.clone(), first.clone()]);
    assert_eq!(core.rows_for(&full.evidence_id).len(), 4);
    assert_eq!(
        core.rows_for(&first.evidence_id).len(),
        4,
        "a descriptor past the pass cap keeps the rows it already holds"
    );
    // A descriptor past the pass cap retains its rows even with zero candidates at this tip: an empty write would replace those rows.
    let unmatched = Descriptor {
        evidence_id: first.evidence_id.clone(),
        text: "zebra giraffe hippopotamus".to_owned(),
    };
    seed(
        &core.kernel,
        &core.project,
        &[("newer", "some other subject", EventKind::Other)],
    );
    assert_eq!(
        core.score(&[full.clone(), unmatched]),
        CandidateCount::Completed
    );
    assert_eq!(
        core.rows_for(&first.evidence_id).len(),
        4,
        "a descriptor past the pass cap with no candidates keeps the rows it already holds"
    );
    assert_eq!(core.count("rows_written"), 6 + 6 + 4 + 4);

    let capped = Core::open(PassBounds {
        rows_per_project: 3,
        ..PassBounds::default()
    });
    seed(&capped.kernel, &capped.project, &decisions);
    let descriptor = capped.descriptor("d0", TOPIC);
    capped.score(std::slice::from_ref(&descriptor));
    assert_eq!(rows(&capped.store).len(), 3);
    assert_eq!(capped.count("dropped_at_cap"), 1);
}

#[test]
fn each_descriptor_keeps_the_top_k_that_score_descriptor_ranks_over_the_loaded_summaries() {
    let core = Core::open(PassBounds::default());
    let words = [
        "kernel",
        "snapshot",
        "ledger",
        "quorum",
        "lease",
        "writer",
        "HTTPServer",
        "config_loader",
        "École",
        "cache",
        "eviction",
        "replica",
        "fsync",
        "journal",
        "the",
        "and",
    ];
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = |bound: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % bound as u64) as usize
    };
    let summaries: Vec<(String, String)> = (0..60)
        .map(|index| {
            let length = 3 + next(6);
            let text: Vec<&str> = (0..length).map(|_| words[next(words.len())]).collect();
            (format!("s{index:02}"), text.join(" "))
        })
        .collect();
    let seeded: Vec<(&str, &str, EventKind)> = summaries
        .iter()
        .map(|(name, summary)| (name.as_str(), summary.as_str(), EventKind::Other))
        .collect();
    seed(&core.kernel, &core.project, &seeded);
    let texts: Vec<String> = (0..6)
        .map(|index| {
            let length = 4 + next(10);
            let text: Vec<&str> = (0..length).map(|_| words[next(words.len())]).collect();
            format!("{} {index}", text.join(" "))
        })
        .chain(["x".repeat(65_537), String::new()])
        .collect();
    let descriptors: Vec<Descriptor> = texts
        .iter()
        .enumerate()
        .map(|(index, text)| core.descriptor(&format!("d{index}"), text))
        .collect();
    assert_eq!(core.score(&descriptors), CandidateCount::Completed);
    let ids: Vec<(String, String)> = summaries
        .iter()
        .map(|(name, _)| (format!("object-{name}"), format!("decision-{name}")))
        .collect();
    let inputs: Vec<CandidateInput<'_>> = ids
        .iter()
        .zip(&summaries)
        .map(|((object, decision), (_, summary))| CandidateInput {
            decision_object_id: object,
            decision_id: decision,
            summary,
        })
        .collect();
    let mut written = 0;
    for descriptor in &descriptors {
        let expected: Vec<(String, u32, u32)> = score_descriptor(&descriptor.text, &inputs)
            .map(|scored| scored.candidates)
            .unwrap_or_default()
            .into_iter()
            .map(|kept| {
                (
                    kept.decision_object_id,
                    u32::try_from(kept.matched_terms).unwrap(),
                    u32::try_from(kept.decision_terms).unwrap(),
                )
            })
            .collect();
        let mut held: Vec<(String, u32, u32)> = rows(&core.store)
            .into_iter()
            .filter(|row| row.evidence_id == descriptor.evidence_id)
            .map(|row| {
                (
                    row.decision_object_id,
                    row.matched_terms,
                    row.decision_terms,
                )
            })
            .collect();
        let mut sorted = expected.clone();
        sorted.sort();
        held.sort();
        assert_eq!(held, sorted, "{}", descriptor.text);
        written += expected.len();
    }
    assert!(written > 8, "the fixture produces candidates: {written}");
    assert_eq!(core.count("rows_written"), written as u64);
    assert_eq!(core.count("descriptors_analyzed"), 7);
    assert_eq!(core.count("descriptors_refused_oversize"), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_rerun_from_the_retained_bytes_at_one_tip_rebuilds_the_rows_and_the_kernel_is_untouched()
{
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let kernel = kernel_of(&handler);
    seed(
        &kernel,
        &binding,
        &[
            ("one", TOPIC, EventKind::Other),
            (
                "two",
                "snapshot ledger quorum lease renewal",
                EventKind::Other,
            ),
        ],
    );
    let mut native = window(0, &format!("{TOPIC} first"));
    native.extend(window(1, "snapshot ledger quorum lease renewal second"));
    let (reached, release) = park(&handler);
    publish(&handler, &project, &native, true);
    entered(&reached);
    let tip = kernel.tip().unwrap();
    let jobs = store.memory_reviewer_status_facts().unwrap();
    release.send(()).unwrap();
    settle(&handler).await;
    unhook(&handler);
    assert_eq!(kernel.tip().unwrap(), tip, "the pass commits nothing");
    assert_eq!(store.memory_reviewer_status_facts().unwrap(), jobs);
    let written = rows(&store);
    assert!(written.len() >= 2, "{written:?}");
    assert!(written.iter().all(|row| row.publish_tip == tip));

    store.truncate_contradiction_candidates_for_test().unwrap();
    let descriptors: Vec<Descriptor> = live_messages(&kernel)
        .iter()
        .map(|row| Descriptor {
            evidence_id: row.detail.evidence_id.clone(),
            text: retained_text(&kernel, row),
        })
        .collect();
    let mut retained: Vec<&str> = descriptors.iter().map(|row| row.text.as_str()).collect();
    retained.sort_unstable();
    let first_text = format!("{TOPIC} first");
    let mut published = vec![
        first_text.as_str(),
        "snapshot ledger quorum lease renewal second",
    ];
    published.sort_unstable();
    assert_eq!(
        retained, published,
        "the Kernel retained exactly the texts the pass scored"
    );
    let counts = Candidates::default();
    let budget = kernel::applicability::EvalBudget::unbounded();
    assert_eq!(
        score_publication(
            &kernel,
            &store,
            &binding,
            &descriptors,
            &counts,
            &budget,
            now_ms()
        ),
        CandidateCount::Completed
    );
    let strip = |rows: Vec<StoredCandidate>| -> Vec<StoredCandidate> {
        rows.into_iter()
            .map(|row| StoredCandidate {
                created_at_ms: 0,
                ..row
            })
            .collect()
    };
    assert_eq!(
        strip(rows(&store)),
        strip(written),
        "the rows scored from the retained bytes equal the rows the pass wrote"
    );
}

/// The review grants the candidates and the classifier's work, and source capture too where no key of its own does. All that it grants rests on a route that bound ahead of the project's no until the no is taken out, and the route still reads the candidates that are there. A route that binds behind the no has none of them. Source capture with a key of its own goes on in both. Rejects a no to the review that leaves an open route one of the three, and one that takes the user's own source capture.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_projects_no_to_the_review_takes_back_what_the_review_granted() {
    for keeps_sources in [false, true] {
        projects_no_to_the_review(keeps_sources).await;
    }
}

async fn projects_no_to_the_review(keeps_sources: bool) {
    let (mut handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::new(ProducerState::default()), default_test_config())
            .await;
    let home = dir.path().join("home");
    for above in [&home.join("eidnara"), &project.join(".eidnara")] {
        std::fs::create_dir_all(above).unwrap();
    }
    let own = json!({
        "memory_reviewer": { "enabled": true, "model": "test/reviewer", "classifier": "test/classifier" },
        "source_capture": { "enabled": keeps_sources },
    });
    std::fs::write(home.join("eidnara/eidnara.jsonc"), own.to_string()).unwrap();
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    core.fixed_config = None;
    core.tier_reader = crate::config::tiers_with_the_users_in(&home);
    let kernel = kernel_of(&handler);
    let binding = kernel_routes::ProjectBinding::new(&project);
    seed(&kernel, &binding, &[("one", TOPIC, EventKind::Other)]);
    activate_memories_authority(&store, &project);

    let (ahead, behind) = (7, 8);
    for channel in [ahead, behind] {
        if channel == behind {
            let no = r#"{ "memory_reviewer": { "enabled": false } }"#;
            std::fs::write(project.join(".eidnara/eidnara.jsonc"), no).unwrap();
        }
        let identity = kernel_route_fixtures::route_identity(&project, "opencode", SESSION);
        let bound = handler.bind(test_route(channel), identity).await;
        assert!(matches!(bound, BindOutcome::Accept));
    }

    let ask = candidates_request(&project, json!({ "decision_object_id": "object-one" }));
    let page = route_call_on(&handler, ahead, ask.clone()).await.unwrap();
    assert_eq!(page["kind"], "page", "{page}");
    assert_eq!(
        route_call_on(&handler, behind, ask).await,
        Ok(json!({ "kind": "terminal", "terminal": "disabled" }))
    );
    for (channel, at) in [(behind, 0), (ahead, 1)] {
        let said = window(at, "said under the no");
        let captured = transform_on_and_settle(&handler, channel, said).await;
        assert_eq!(captured, keeps_sources, "{channel}");
    }
    let kept = live_messages(&kernel).len();
    assert_eq!(kept > 0, keeps_sources);
    assert_eq!(counts(&handler)["offered"], 0);

    let next = json!({
        "method": crate::memory_reviewer::classifier_wire::NEXT,
        "session_id": SESSION, "classifier": "test/classifier",
    });
    for channel in [ahead, behind] {
        assert_eq!(
            route_call_on(&handler, channel, next.clone()).await,
            Ok(json!({ "state": "disabled" }))
        );
    }
    let malformed = json!({
        "method": crate::memory_reviewer::classifier_wire::SUBMIT,
        "session_id": SESSION, "classifier": "test/classifier", "lease": 7, "error": "cancelled",
    });
    assert_eq!(
        route_call_on(&handler, behind, malformed.clone()).await,
        Ok(json!({ "state": "disabled" }))
    );

    std::fs::remove_file(project.join(".eidnara/eidnara.jsonc")).unwrap();
    for (channel, state) in [(ahead, "ready"), (behind, "disabled")] {
        assert_eq!(
            route_call_on(&handler, channel, next.clone()).await,
            Ok(json!({ "state": state }))
        );
    }
    assert_eq!(
        route_call_on(&handler, ahead, malformed).await,
        Err("invalid_params".to_owned())
    );
    for (channel, at, offered) in [(behind, 2, 0), (ahead, 3, 1)] {
        let said = window(at, "said without it");
        let captured = transform_on_and_settle(&handler, channel, said).await;
        assert_eq!(captured, keeps_sources || channel == ahead, "{channel}");
        assert_eq!(counts(&handler)["offered"], offered, "{channel}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_route_consent_reaches_the_pass_through_a_transform() {
    for consent in [false, true] {
        let (handler, store, _dir, project) = handler_with_store_and_kernel(
            Arc::new(ProducerState::default()),
            candidate_config(true, !consent),
        )
        .await;
        let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
        bound.config = candidate_config(true, consent);
        handler.bind_route(test_route(7), bound);
        let binding = kernel_routes::ProjectBinding::new(&project);
        seed(
            &kernel_of(&handler),
            &binding,
            &[("one", TOPIC, EventKind::Other)],
        );
        transform_and_settle(&handler, &format!("{TOPIC} from a transform")).await;
        assert_eq!(capture_report(&handler)["units_published"], 1);
        assert_eq!(
            counts(&handler)["offered"],
            u64::from(consent),
            "consent {consent}"
        );
        assert_eq!(counts(&handler)["completed"], u64::from(consent));
        assert_eq!(rows(&store).len(), usize::from(consent));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_panicking_pass_releases_its_permit_and_charge_and_shutdown_waits_for_a_parked_pass() {
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    seed(
        &kernel_of(&handler),
        &binding,
        &[("one", TOPIC, EventKind::Other)],
    );
    *handler.contradiction_candidates.before_pass.lock().unwrap() =
        Some(Arc::new(|| panic!("injected pass panic")));
    publish(
        &handler,
        &project,
        &window(0, &format!("{TOPIC} first")),
        true,
    );
    until(&handler, "worker_panicked", 1).await;
    settle(&handler).await;
    unhook(&handler);
    assert_eq!(counts(&handler)["active"], 0);
    assert_eq!(capture_report(&handler)["retained_bytes"], 0);
    assert!(rows(&store).is_empty());

    let job_charge = Arc::new(AtomicU64::new(0));
    let observed = Arc::clone(&job_charge);
    let capture = Arc::clone(&handler.source_capture);
    *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(move || {
        let held = capture.report(false, now_ms())["retained_bytes"]
            .as_u64()
            .unwrap();
        observed.store(held, std::sync::atomic::Ordering::Relaxed);
    }));
    let (reached, release) = park(&handler);
    let text = format!("{TOPIC} second");
    publish(&handler, &project, &window(1, &text), true);
    entered(&reached);
    *handler.source_capture.before_publish.lock().unwrap() = None;
    let held = capture_report(&handler)["retained_bytes"].as_u64().unwrap();
    let job = job_charge.load(std::sync::atomic::Ordering::Relaxed);
    assert!(
        held > text.len() as u64 && held < job,
        "the parked pass holds a charge for its kept text ({held} bytes), below the job's {job}"
    );
    let core = Arc::clone(&handler.core);
    let shutdown =
        tokio::spawn(async move { CompositeComponent::shutdown(&Handler { core }).await });
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(
        !shutdown.is_finished(),
        "shutdown waits for the parked pass"
    );
    release.send(()).unwrap();
    shutdown.await.unwrap().unwrap();
    assert_eq!(counts(&handler)["active"], 0);
    assert_eq!(capture_report(&handler)["retained_bytes"], 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn publish_latency_with_candidates_on_stays_within_the_off_baseline() {
    const RUNS: u64 = 12;
    let mut medians = Vec::new();
    for enabled in [false, true] {
        let (handler, _store, _dir, project) =
            candidate_handler(candidate_config(true, enabled)).await;
        let binding = kernel_routes::ProjectBinding::new(&project);
        let decisions: Vec<(String, String)> = (0..2_000)
            .map(|index| (format!("seeded-{index}"), format!("{TOPIC} {index} topic")))
            .collect();
        let refs: Vec<(&str, &str, EventKind)> = decisions
            .iter()
            .map(|(name, summary)| (name.as_str(), summary.as_str(), EventKind::Other))
            .collect();
        seed(&kernel_of(&handler), &binding, &refs);
        // The flag-on arm records each publication that commits while a pass is running.
        let overlapped = Arc::new(AtomicU64::new(0));
        let seen = Arc::clone(&overlapped);
        let candidates = Arc::clone(&handler.contradiction_candidates);
        *handler.source_capture.before_publish.lock().unwrap() = Some(Arc::new(move || {
            if candidates.report()["active"] == 1 {
                seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }));
        let mut samples = Vec::new();
        for run in 0..RUNS {
            let batch = |offset: u64, word: &str| -> Vec<Value> {
                (0..8)
                    .flat_map(|unit| {
                        window(
                            offset + run * 8 + unit,
                            &format!("{TOPIC} {run} {unit} {word}"),
                        )
                    })
                    .collect()
            };
            let parked = enabled.then(|| park(&handler));
            publish(&handler, &project, &batch(0, "topic"), enabled);
            if let Some((reached, release)) = &parked {
                entered(reached);
                unhook(&handler);
                release.send(()).unwrap();
            } else {
                while !handler.source_capture.is_idle() {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            }
            // The flag-on arm measures only the publications that committed beside a running pass; the first publication of a run precedes its pass.
            if !enabled {
                samples.push(
                    capture_report(&handler)["publish_ms_last"]
                        .as_u64()
                        .unwrap(),
                );
            }
            let overlaps_before = overlapped.load(std::sync::atomic::Ordering::Relaxed);
            publish(&handler, &project, &batch(10_000, "beside"), enabled);
            while !handler.source_capture.is_idle() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            let beside = overlapped.load(std::sync::atomic::Ordering::Relaxed) > overlaps_before;
            if !enabled || beside {
                samples.push(
                    capture_report(&handler)["publish_ms_last"]
                        .as_u64()
                        .unwrap(),
                );
            }
            settle(&handler).await;
        }
        samples.sort_unstable();
        let median = samples[samples.len() / 2];
        let overlaps = overlapped.load(std::sync::atomic::Ordering::Relaxed);
        eprintln!(
            "candidate pass {}: publication hold median {median} ms, p90 {} ms, max {} ms over {} publications; pass_ms_max {}; publications beside a running pass {overlaps}",
            if enabled { "on" } else { "off" },
            samples[samples.len() * 9 / 10],
            samples[samples.len() - 1],
            samples.len(),
            counts(&handler)["pass_ms_max"],
        );
        medians.push(median);
        if enabled {
            assert!(overlaps > 0, "no publication committed while a pass ran");
            assert_eq!(
                samples.len() as u64,
                overlaps,
                "the flag-on samples are the publications beside a running pass"
            );
        }
    }
    assert!(
        medians[1] <= medians[0].saturating_mul(3) + 50,
        "median publication hold beside a running pass {} ms, with candidates off {} ms",
        medians[1],
        medians[0]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn equal_texts_in_one_batch_cite_one_evidence_row_and_the_pass_scores_it_once() {
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    seed(
        &kernel_of(&handler),
        &binding,
        &[("one", TOPIC, EventKind::Other)],
    );
    let text = format!("{TOPIC} repeated");
    let mut native = window(0, &text);
    native.extend(window(1, &text));
    publish(&handler, &project, &native, true);
    settle(&handler).await;
    assert_eq!(
        capture_report(&handler)["units_published"],
        2,
        "both units published"
    );
    let counts = counts(&handler);
    assert_eq!(counts["descriptors_analyzed"], 1, "{counts}");
    assert_eq!(counts["rows_written"], 1, "{counts}");
    assert_eq!(rows(&store).len(), 1);
}

#[test]
fn a_decision_row_that_disagrees_with_its_registry_row_ends_the_pass_and_keeps_the_held_rows() {
    let core = Core::open(PassBounds::default());
    seed(
        &core.kernel,
        &core.project,
        &[
            ("one", TOPIC, EventKind::Other),
            ("two", TOPIC, EventKind::Other),
        ],
    );
    let descriptor = core.descriptor("d0", TOPIC);
    assert_eq!(
        core.score(std::slice::from_ref(&descriptor)),
        CandidateCount::Completed
    );
    let held = core.rows_for(&descriptor.evidence_id);
    assert_eq!(held.len(), 2);
    rusqlite::Connection::open(core.dir.path().join("kernel").join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE decisions SET invalidated_commit_seq=created_commit_seq+1 WHERE object_id='object-two'",
            [],
        )
        .unwrap();
    assert_eq!(
        core.score(std::slice::from_ref(&descriptor)),
        CandidateCount::KernelUnavailable
    );
    assert_eq!(core.count("kernel_unavailable"), 1);
    assert_eq!(core.count("descriptors_unscored"), 1);
    assert_eq!(
        core.rows_for(&descriptor.evidence_id),
        held,
        "the pass writes nothing over the held rows"
    );
}

#[test]
fn a_pass_stopped_during_the_scan_counts_the_summaries_the_analyzer_refused_before_the_stop() {
    let core = Core::open(PassBounds::default());
    // The first check inside the scan comes after 256 summaries; the refused ones sit before it.
    let names: Vec<String> = (0..260).map(|index| format!("c{index:03}")).collect();
    let decisions: Vec<(&str, &str, EventKind)> = names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let summary = if index % 100 == 7 {
                "the and with from this"
            } else {
                TOPIC
            };
            (name.as_str(), summary, EventKind::Other)
        })
        .collect();
    seed(&core.kernel, &core.project, &decisions);
    let descriptor = core.descriptor("d0", TOPIC);
    core.interrupt_at(Checkpoint::Scanned(256));
    assert_eq!(
        core.score(std::slice::from_ref(&descriptor)),
        CandidateCount::BudgetExhausted
    );
    assert_eq!(core.count("summaries_loaded"), 260);
    assert_eq!(
        core.count("summaries_unscorable"),
        3,
        "the stopwords-only summaries at positions 7, 107, and 207 were refused before the stop at 256"
    );
    assert_eq!(core.count("descriptors_unscored"), 1);
    assert!(core.rows_for(&descriptor.evidence_id).is_empty());
}

#[test]
fn a_pass_stopped_between_payload_chunks_counts_the_summaries_already_loaded() {
    let core = Core::open(PassBounds::default());
    let names: Vec<String> = (0..70).map(|index| format!("c{index:03}")).collect();
    let decisions: Vec<(&str, &str, EventKind)> = names
        .iter()
        .map(|name| (name.as_str(), TOPIC, EventKind::Other))
        .collect();
    seed(&core.kernel, &core.project, &decisions);
    let descriptor = core.descriptor("d0", TOPIC);
    core.interrupt_at(Checkpoint::Loaded(MAX_READ_OBJECT_IDS));
    assert_eq!(
        core.score(std::slice::from_ref(&descriptor)),
        CandidateCount::BudgetExhausted
    );
    assert_eq!(
        core.count("summaries_loaded"),
        MAX_READ_OBJECT_IDS as u64,
        "the first chunk was loaded before the stop"
    );
    assert_eq!(core.count("summaries_unscorable"), 0);
    assert_eq!(core.count("descriptors_unscored"), 1);
    assert!(core.rows_for(&descriptor.evidence_id).is_empty());
}

#[test]
fn a_restore_between_the_reads_and_the_write_ends_the_pass_and_keeps_the_held_rows() {
    use std::os::unix::fs::PermissionsExt;
    let core = Core::open(PassBounds::default());
    seed(
        &core.kernel,
        &core.project,
        &[
            ("one", TOPIC, EventKind::Other),
            ("two", TOPIC, EventKind::Other),
        ],
    );
    let descriptor = core.descriptor("d0", TOPIC);
    assert_eq!(
        core.score(std::slice::from_ref(&descriptor)),
        CandidateCount::Completed
    );
    let held = core.rows_for(&descriptor.evidence_id);
    assert_eq!(held.len(), 2);
    let later = core.descriptor("d1", &format!("{TOPIC} later"));
    let destination = tempfile::tempdir().unwrap();
    std::fs::set_permissions(destination.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let backup = core
        .kernel
        .backup(kernel::BackupRequest {
            destination_directory: destination.path().to_path_buf(),
            deadline: Instant::now() + Duration::from_secs(30),
            capture_pin_expires_at: None,
        })
        .unwrap();
    // The restore lands after every Kernel read of the pass and before its first write; it swaps in the backup of this same tip, so the incarnation changes while the tip holds.
    let backup_path = backup.destination_path.clone();
    let kernel = Arc::clone(&core.kernel);
    *core.counts.before_descriptor.lock().unwrap() = Some(Arc::new(move |_| {
        kernel.restore(&backup_path).unwrap();
    }));
    assert_eq!(
        core.score(&[descriptor.clone(), later.clone()]),
        CandidateCount::KernelUnavailable
    );
    assert_eq!(core.count("kernel_unavailable"), 1);
    assert_eq!(core.count("descriptors_unscored"), 2);
    assert_eq!(
        core.rows_for(&descriptor.evidence_id),
        held,
        "the pass writes nothing computed against the replaced history"
    );
    assert!(core.rows_for(&later.evidence_id).is_empty());
}

#[test]
fn a_write_behind_a_held_store_connection_ends_at_the_pass_deadline() {
    let core = Core::open(PassBounds {
        budget: Duration::from_millis(500),
        rows_per_pass: 2,
        ..PassBounds::default()
    });
    seed(
        &core.kernel,
        &core.project,
        &[
            ("one", TOPIC, EventKind::Other),
            ("two", TOPIC, EventKind::Other),
            ("three", TOPIC, EventKind::Other),
            ("four", TOPIC, EventKind::Other),
        ],
    );
    let descriptor = core.descriptor("d0", TOPIC);
    // Another store user holds the sole connection for well past the budget.
    let (held, holding) = mpsc::channel::<()>();
    let (release, released) = mpsc::channel::<()>();
    let store = Arc::clone(&core.store);
    let holder = std::thread::spawn(move || {
        store
            .with_conn_for_test(|_| {
                held.send(()).unwrap();
                released.recv_timeout(Duration::from_secs(20)).unwrap();
                Ok(())
            })
            .unwrap();
    });
    holding.recv_timeout(Duration::from_secs(10)).unwrap();
    // `Core::score` reads the store around the pass, so the pass runs directly here while the connection is held.
    let budget = kernel::applicability::EvalBudget::new(
        Some(Instant::now() + core.counts.bounds().budget),
        Arc::clone(&core.interrupt),
    );
    let started = Instant::now();
    let end = score_publication(
        &core.kernel,
        &core.store,
        &core.project,
        std::slice::from_ref(&descriptor),
        &core.counts,
        &budget,
        now_ms(),
    );
    let waited = started.elapsed();
    release.send(()).unwrap();
    holder.join().unwrap();
    assert_eq!(end, CandidateCount::Deadline);
    assert!(
        waited < Duration::from_secs(5),
        "the write waited {waited:?} for a connection held past the deadline"
    );
    assert_eq!(core.count("deadline"), 1);
    assert_eq!(core.count("descriptors_analyzed"), 1);
    assert_eq!(
        core.count("descriptors_unscored"),
        0,
        "the descriptor was scored; the deadline names the write that did not land"
    );
    assert_eq!(
        core.count("dropped_at_cap"),
        0,
        "the two rows cut at M belong to a write that never landed"
    );
    assert!(core.rows_for(&descriptor.evidence_id).is_empty());
}

/// The window batch's publications are durable and memoized once their commit lands, so a document capture that ends the job `deadline` afterwards still offers them to a pass; a later capture replays them without a pass.
#[tokio::test]
async fn a_job_whose_document_capture_ends_in_deadline_still_offers_its_published_units() {
    use crate::project_docs::{DocumentRead, admit_document_paths};
    use crate::source_capture::REPOSITORY_WALK_BUDGET;
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let kernel = kernel_of(&handler);
    let binding = kernel_routes::ProjectBinding::new(&project);
    seed(&kernel, &binding, &[("one", TOPIC, EventKind::Other)]);
    std::fs::write(project.join("ARCHITECTURE.md"), "# Architecture\n").unwrap();
    super::source_corpus::git(&project, &["init", "-q", "-b", "main"]).unwrap();
    super::source_corpus::git(&project, &["add", "-A"]).unwrap();
    super::source_corpus::git(&project, &["commit", "-q", "-m", "documents"]).unwrap();
    // The repository walk's own deadline passes inside the hook, so the identity derivation reports its budget and the document batch ends `deadline` after the window batch committed.
    *handler
        .source_capture
        .before_repository_derivation
        .lock()
        .unwrap() = Some(Arc::new(|| {
        std::thread::sleep(REPOSITORY_WALK_BUDGET + Duration::from_millis(200));
    }));
    let path = admit_document_paths(&["ARCHITECTURE.md"])
        .unwrap()
        .remove(0);
    let reads = Arc::new(crate::project_docs::DocumentReads::default());
    let mut docs = crate::project_docs::ProjectDocs {
        reads: vec![(path, DocumentRead::Text("# Architecture\n".to_owned()))],
        ..Default::default()
    };
    crate::project_docs::leave_reads(Some(&reads), &mut docs);
    let offer = source_capture::Offer {
        profile: SerializerProfile::OpencodeAiSdk,
        session_id: SESSION.to_owned(),
        project: binding,
        window: window(1, TOPIC).iter().cloned().map(Arc::new).collect(),
        epoch: handler.source_capture.epoch(),
        documents: Some(reads),
        candidates: true,
        transient_tools: Default::default(),
        transient_answers: TransientAnswers::default(),
    };
    handler
        .capture_after_response(offer)
        .expect("a charged window")
        .run();
    settle(&handler).await;
    let capture = capture_report(&handler);
    assert_eq!(capture["deadline"], 1, "{capture}");
    assert_eq!(capture["documents_refused"], 1, "{capture}");
    assert_eq!(capture["units_published"], 1, "{capture}");
    let report = counts(&handler);
    assert_eq!(report["offered"], 1, "{report}");
    assert_eq!(report["completed"], 1, "{report}");
    assert_eq!(rows(&store).len(), 1, "the published unit was scored");
}

/// Holds every Kernel reader from the pass's `stop` checkpoint until well past a 500 ms budget and runs one pass; the Kernel read that follows the checkpoint must end at the budget.
fn a_kernel_read_behind_held_readers_ends_at_the_pass_deadline(stop: Checkpoint) {
    let core = Core::open(PassBounds {
        budget: Duration::from_millis(500),
        ..PassBounds::default()
    });
    seed(
        &core.kernel,
        &core.project,
        &[("one", TOPIC, EventKind::Other)],
    );
    let descriptor = core.descriptor("d0", TOPIC);
    let held = Arc::new(std::sync::Barrier::new(2));
    let kernel = Arc::clone(&core.kernel);
    let holder = Arc::new(std::sync::Mutex::new(None));
    let (holder_slot, barrier) = (Arc::clone(&holder), Arc::clone(&held));
    *core.counts.before_check.lock().unwrap() = Some(Arc::new(move |check| {
        if check == stop {
            let (kernel, barrier) = (Arc::clone(&kernel), Arc::clone(&barrier));
            *holder_slot.lock().unwrap() = Some(std::thread::spawn(move || {
                kernel.hold_readers_for_test(&barrier, Duration::from_secs(3));
            }));
            held.wait();
        }
    }));
    // `Core::score` reads the Kernel tip around the pass, so the pass runs directly here while the readers are held.
    let budget = kernel::applicability::EvalBudget::new(
        Some(Instant::now() + core.counts.bounds().budget),
        Arc::clone(&core.interrupt),
    );
    let started = Instant::now();
    let end = score_publication(
        &core.kernel,
        &core.store,
        &core.project,
        std::slice::from_ref(&descriptor),
        &core.counts,
        &budget,
        now_ms(),
    );
    let waited = started.elapsed();
    holder.lock().unwrap().take().unwrap().join().unwrap();
    assert_eq!(end, CandidateCount::Deadline, "{stop:?}");
    assert!(
        waited < Duration::from_secs(2),
        "the read after {stop:?} waited {waited:?} behind held readers"
    );
    assert_eq!(core.count("deadline"), 1);
    assert_eq!(core.count("descriptors_unscored"), 1);
    assert!(core.rows_for(&descriptor.evidence_id).is_empty());
}

#[test]
fn a_visible_decision_read_behind_held_kernel_readers_ends_at_the_pass_deadline() {
    a_kernel_read_behind_held_readers_ends_at_the_pass_deadline(Checkpoint::Captured);
}

#[test]
fn a_scope_term_read_behind_held_kernel_readers_ends_at_the_pass_deadline() {
    a_kernel_read_behind_held_readers_ends_at_the_pass_deadline(Checkpoint::Judged(0));
}

#[test]
fn a_payload_size_read_behind_held_kernel_readers_ends_at_the_pass_deadline() {
    a_kernel_read_behind_held_readers_ends_at_the_pass_deadline(Checkpoint::Kept(1));
}

fn activate_memories_authority(store: &MemoryStore, root: &Path) {
    let project = "git:candidates";
    let preparing = store
        .authority_begin_prepare("ctx", project, "memories")
        .unwrap();
    let checksum = store
        .authority_seed_checksum("ctx", project, "memories")
        .unwrap();
    store
        .authority_verify_prepare(
            "ctx",
            project,
            "memories",
            preparing.generation,
            &checksum,
            &checksum,
        )
        .unwrap();
    store
        .authority_ack_prepare("ctx", project, "memories", preparing.generation)
        .unwrap();
    store
        .bind_authority_route("ctx", project, root.to_str().unwrap())
        .unwrap();
}

fn candidates_request(project: &Path, body: Value) -> Value {
    let mut request = json!({
        "method": "review.candidates",
        "session_id": SESSION,
        "project_root": project.to_str().unwrap(),
    });
    for (key, value) in body.as_object().unwrap() {
        request[key] = value.clone();
    }
    request
}

async fn route_call(handler: &Handler, request: Value) -> Result<Value, String> {
    route_call_on(handler, 7, request).await
}

async fn route_call_on(handler: &Handler, channel: u16, request: Value) -> Result<Value, String> {
    match handler
        .dispatch_value_for_test(test_route(channel), request)
        .await
    {
        PreparedOutcome::Response(output) => {
            let mut bytes = Vec::new();
            output.measure().unwrap().write_to(&mut bytes).unwrap();
            Ok(serde_json::from_slice(&bytes).unwrap())
        }
        PreparedOutcome::Error { code, .. } => Err(code),
        PreparedOutcome::Streamed => panic!("the route streamed"),
    }
}

fn ingest(kernel: &KernelStore, key: &str) -> String {
    let payload = format!("descriptor {key}").into_bytes();
    let mut request = intent(&format!("evidence-{key}"));
    request.request_digest = kernel::source_identity::identity_digest(&payload);
    kernel
        .ingest_exact_artifact(kernel::ArtifactIngestRequest {
            intent: request,
            payload,
            evidence_id: format!("srcev:{key}"),
            object_id: format!("srcev-object:{key}"),
            object_kind: "evidence".to_owned(),
            domain_id: crate::canonical_memory::MEMORY_DOMAIN_ID.to_owned(),
            source_kind: "messages".to_owned(),
            source_id: format!("native/{key}"),
            source_revision: 1,
            media_type: "text/plain".to_owned(),
            retention_class: "canonical".to_owned(),
            retain_until: None,
            asserted_sensitivity: kernel::Sensitivity::Normal,
            provider_egress: kernel::ProviderEgress::LocalOnly,
            provenance: None,
        })
        .unwrap()
        .evidence_id
}

fn write_row(
    store: &MemoryStore,
    project: &kernel_routes::ProjectBinding,
    evidence: &str,
    decision: &str,
    matched: u32,
    (incarnation, digest, tip): (&str, &str, i64),
) {
    let object = format!("object-{decision}");
    let id = format!("decision-{decision}");
    store
        .replace_candidates_for_descriptor(
            &memory_store::contradiction_candidates::DescriptorCandidates {
                project_digest: project.digest(),
                evidence_id: evidence,
                publish_tip: tip,
                kernel_incarnation_id: incarnation,
                matcher_digest: digest,
                created_at_ms: now_ms(),
                rows: &[memory_store::contradiction_candidates::CandidateScore {
                    decision_object_id: &object,
                    decision_id: &id,
                    matched_terms: matched,
                    decision_terms: 5,
                }],
            },
            memory_store::contradiction_candidates::CandidateCaps {
                per_descriptor: 4,
                per_project: 4096,
            },
        )
        .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn review_candidates_pages_live_rows_and_answers_each_terminal() {
    let (handler, store, dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let kernel = kernel_of(&handler);
    seed(
        &kernel,
        &binding,
        &[
            ("one", TOPIC, EventKind::Other),
            ("replaced", TOPIC, EventKind::Other),
            ("empty", TOPIC, EventKind::Other),
            ("ctl\u{1}", TOPIC, EventKind::Other),
        ],
    );
    let ask = |body: Value| route_call(&handler, candidates_request(&project, body));
    assert_eq!(
        ask(json!({ "decision_object_id": "object-one" })).await,
        Ok(json!({ "kind": "terminal", "terminal": "disabled" })),
        "a root without MODULE memories authority"
    );
    activate_memories_authority(&store, &project);
    let incarnation = kernel
        .capture_identified_commit_read_target_within_budget(
            &kernel::applicability::EvalBudget::unbounded(),
        )
        .unwrap()
        .database_incarnation_id;
    let digest = crate::contradiction_candidates::scorer::matcher_digest();
    let evidence: Vec<String> = (0..70)
        .map(|index| ingest(&kernel, &format!("e{index}")))
        .collect();
    let retired = ingest(&kernel, "retired");
    let tip = kernel.tip().unwrap();
    for (index, evidence) in evidence.iter().enumerate() {
        write_row(
            &store,
            &binding,
            evidence,
            "one",
            3 + u32::from(index < 35),
            (&incarnation, digest, tip),
        );
    }
    write_row(
        &store,
        &binding,
        &retired,
        "one",
        5,
        (&incarnation, digest, tip),
    );
    let replaced_evidence = ingest(&kernel, "replaced");
    write_row(
        &store,
        &binding,
        &replaced_evidence,
        "replaced",
        5,
        (&incarnation, digest, tip),
    );
    let foreign = ingest(&kernel, "foreign");
    let stale = ingest(&kernel, "stale");
    let tip = kernel.tip().unwrap();
    write_row(
        &store,
        &binding,
        &foreign,
        "one",
        3,
        (&"0".repeat(32), digest, tip),
    );
    write_row(
        &store,
        &binding,
        &stale,
        "one",
        3,
        (&incarnation, &"f".repeat(64), tip),
    );
    let future = ingest(&kernel, "future");
    kernel
        .commit(intent("retire-evidence"), |envelope| {
            envelope.retire_evidence("srcev-object:retired")?;
            Ok(String::new())
        })
        .unwrap();
    let tip = kernel.tip().unwrap();
    write_row(
        &store,
        &binding,
        &future,
        "one",
        3,
        (&incarnation, digest, tip + 1),
    );

    let jobs = store.memory_reviewer_status_facts().unwrap();
    let written = rows(&store);
    let first = ask(json!({ "decision_object_id": "object-one", "limit": 65 }))
        .await
        .unwrap();
    assert_eq!(first["kind"], "page");
    assert_eq!(first["as_of"], tip);
    assert_eq!(kernel.tip().unwrap(), tip, "the read commits nothing");
    assert_eq!(store.memory_reviewer_status_facts().unwrap(), jobs);
    let items = first["items"].as_array().unwrap();
    let keys: Vec<&str> = items[0]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut keys = keys;
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "created_at_ms",
            "decision_id",
            "decision_object_id",
            "decision_terms",
            "evidence_id",
            "matched_terms",
            "publish_tip",
            "score"
        ]
    );
    let first_filtered = counts(&handler)["read_filtered_stale"].as_u64().unwrap();
    assert_eq!(
        items.len() as u64 + first_filtered,
        64,
        "a limit of 65 clamps to 64 rows, each listed or filtered"
    );
    let scores: Vec<&Value> = items.iter().map(|item| &item["score"]).collect();
    assert!(
        items[..35].iter().all(|item| item["score"] == 8000),
        "{scores:?}"
    );
    assert!(
        items
            .iter()
            .all(|item| item["evidence_id"] != json!(retired))
    );
    assert!(first["next"].is_string());
    let second = ask(json!({
        "decision_object_id": "object-one",
        "limit": 64,
        "after": first["next"],
    }))
    .await
    .unwrap();
    assert_eq!(second["items"].as_array().unwrap().len(), 70 - items.len());
    assert_eq!(second["next"], Value::Null);
    assert_eq!(
        counts(&handler)["read_filtered_stale"],
        4,
        "the retired, foreign-incarnation, stale-digest, and future-tip rows"
    );
    assert_eq!(rows(&store), written, "the read deletes no stale row");
    let walked: Vec<&Value> = items
        .iter()
        .chain(second["items"].as_array().unwrap())
        .collect();
    let mut ordered = walked.clone();
    ordered.sort_by(|left, right| {
        let key = |item: &Value| {
            (
                std::cmp::Reverse(item["score"].as_u64()),
                std::cmp::Reverse(item["created_at_ms"].as_u64()),
                item["evidence_id"].as_str().unwrap().to_owned(),
            )
        };
        key(left).cmp(&key(right))
    });
    assert_eq!(
        walked, ordered,
        "the walk follows the documented page order"
    );
    let listed: std::collections::BTreeSet<&str> = walked
        .iter()
        .map(|item| item["evidence_id"].as_str().unwrap())
        .collect();
    let expected: std::collections::BTreeSet<&str> = evidence.iter().map(String::as_str).collect();
    assert_eq!(
        listed, expected,
        "the pages are disjoint and cover every live row"
    );
    let filtered = counts(&handler)["read_filtered_stale"].as_u64().unwrap();
    let smallest = ask(json!({ "decision_object_id": "object-one", "limit": 0 }))
        .await
        .unwrap();
    assert!(smallest["next"].is_string());
    assert_eq!(
        smallest["items"].as_array().unwrap().len() as u64
            + counts(&handler)["read_filtered_stale"].as_u64().unwrap()
            - filtered,
        1,
        "a limit of zero clamps to one row"
    );
    let past_the_word: Value =
        serde_json::from_str(r#"{"decision_object_id":"object-one","limit":18446744073709551616}"#)
            .unwrap();
    assert_eq!(
        ask(past_the_word).await.unwrap(),
        first,
        "a limit past the machine word clamps to the page bound"
    );
    let two_as_float: Value =
        serde_json::from_str(r#"{"decision_object_id":"object-one","limit":2.0}"#).unwrap();
    assert_eq!(
        ask(two_as_float).await.unwrap(),
        ask(json!({ "decision_object_id": "object-one", "limit": 2 }))
            .await
            .unwrap(),
        "an integral float spelling is the integer it names"
    );
    for spelling in [json!(-1), json!(2.5), json!("2"), json!(true)] {
        assert_eq!(
            ask(json!({ "decision_object_id": "object-one", "limit": spelling })).await,
            Err("invalid_params".to_owned()),
            "a limit spelled {spelling} is the caller's input"
        );
    }
    assert_eq!(
        ask(json!({ "decision_object_id": "object-one", "limit": null }))
            .await
            .unwrap(),
        first,
        "a null limit is an absent one"
    );

    kernel
        .commit(intent("supersede-replaced"), |envelope| {
            envelope.correct_decision(
                "object-replaced",
                DecisionSpec {
                    decision_id: "decision-successor".to_owned(),
                    object_id: "object-successor".to_owned(),
                    domain_id: crate::canonical_memory::MEMORY_DOMAIN_ID.to_owned(),
                    proposition_id: None,
                    scope_id: Some(binding.scope_id()),
                    anchor_id: None,
                    evidence_id: None,
                    decision_kind: "architecture".to_owned(),
                    payload: DecisionPayload {
                        summary: "a successor".to_owned(),
                        rationale: "fixture".to_owned(),
                    },
                    source_kind: "fixture".to_owned(),
                    source_id: "lineage-replaced".to_owned(),
                    source_revision: 2,
                    sensitivity: kernel::Sensitivity::Normal,
                },
            )?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        ask(json!({ "decision_object_id": "object-replaced" })).await,
        Ok(json!({ "kind": "terminal", "terminal": "not_live" })),
        "rows exist for the replaced decision"
    );
    let empty = ask(json!({ "decision_object_id": "object-empty" }))
        .await
        .unwrap();
    assert_eq!(
        empty,
        json!({ "kind": "page", "as_of": kernel.tip().unwrap(), "items": [], "next": null }),
        "an eligible decision with no rows"
    );
    assert_eq!(
        ask(json!({ "decision_object_id": "object-ctl\u{1}" })).await,
        Ok(json!({ "kind": "page", "as_of": kernel.tip().unwrap(), "items": [], "next": null })),
        "a live decision whose id the candidate writer cannot store has no rows"
    );
    assert_eq!(
        ask(json!({ "decision_object_id": "object-missing" })).await,
        Ok(json!({ "kind": "terminal", "terminal": "not_live" }))
    );
    for body in [
        json!({ "decision_object_id": "object-one", "extra": 1 }),
        json!({ "decision_object_id": "object-one", "after": "not-a-cursor" }),
        json!({ "decision_object_id": "object-one", "after": 42 }),
        json!({ "decision_object_id": "" }),
        json!({}),
    ] {
        assert_eq!(
            ask(body.clone()).await,
            Err("invalid_params".to_owned()),
            "{body}"
        );
    }
    let elsewhere = project.parent().unwrap().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let refused = route_call(
        &handler,
        candidates_request(&elsewhere, json!({ "decision_object_id": "object-one" })),
    )
    .await
    .unwrap();
    assert_eq!(refused["state"]["kind"], "invalid");
    assert_eq!(refused["state"]["reason"], "project_mismatch");
    let refused = route_call(
        &handler,
        candidates_request(&elsewhere, json!({ "extra": 1 })),
    )
    .await
    .unwrap();
    assert_eq!(
        refused["state"]["reason"], "project_mismatch",
        "the scope is judged before the body"
    );

    let rebind = |harness: &str, enabled: bool| {
        let mut bound = binding_with_harness(project.to_str().unwrap(), harness, SESSION);
        bound.config = candidate_config(true, enabled);
        handler.bind_route(test_route(7), bound);
    };
    rebind(crate::OBSERVATIONAL_HARNESS, true);
    let observed = ask(json!({ "decision_object_id": "object-one" }))
        .await
        .unwrap();
    assert_eq!(observed["kind"], "page", "an observational route reads");

    let path = find_file(dir.path(), "store.db");
    let rename = |from: &str, to: &str| {
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch(&format!("ALTER TABLE {from} RENAME TO {to}"))
            .unwrap();
    };
    rename(
        "contradiction_candidates",
        "contradiction_candidates_hidden",
    );
    rebind("opencode", false);
    let filtered = counts(&handler)["read_filtered_stale"].clone();
    // The statement ledger records every statement the store runs, so a flag-off read's statement on either candidate table shows in it.
    store.start_statement_work_ledger();
    assert_eq!(
        ask(json!({ "decision_object_id": "object-one" })).await,
        Ok(json!({ "kind": "terminal", "terminal": "disabled" })),
        "a false flag answers before any table statement"
    );
    assert_eq!(
        ask(json!({ "decision_object_id": "object-one", "after": 42 })).await,
        Ok(json!({ "kind": "terminal", "terminal": "disabled" })),
        "a false flag answers before a non-string cursor is judged"
    );
    let candidate_statements = |work: Vec<storage::StatementWork>| {
        work.into_iter()
            .map(|statement| statement.sql)
            .filter(|sql| sql.contains("contradiction_candidate"))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        candidate_statements(store.take_statement_work()),
        Vec::<String>::new(),
        "two flag-off reads run no statement on a candidate table"
    );
    assert_eq!(counts(&handler)["read_filtered_stale"], filtered);
    rebind("opencode", true);
    assert_eq!(
        ask(json!({ "decision_object_id": "object-one" })).await,
        Ok(json!({ "kind": "terminal", "terminal": "store_unavailable" })),
        "the hidden table fails the read a true flag runs"
    );
    for after in [json!("not-a-cursor"), json!(42)] {
        assert_eq!(
            ask(json!({ "decision_object_id": "object-one", "after": after })).await,
            Ok(json!({ "kind": "terminal", "terminal": "store_unavailable" })),
            "the store terminal is judged before the cursor spelling {after}"
        );
    }
    rename(
        "contradiction_candidates_hidden",
        "contradiction_candidates",
    );
    // The control: with the table in place, a flag-on read runs a statement the ledger sees on it.
    store.start_statement_work_ledger();
    assert_eq!(
        ask(json!({ "decision_object_id": "object-one" }))
            .await
            .unwrap()["kind"],
        "page"
    );
    assert!(
        !candidate_statements(store.take_statement_work()).is_empty(),
        "a flag-on read runs a candidate-table statement"
    );
}

/// With one of the two Kernel readers held for the whole request, every Kernel
/// read the route makes takes the free reader inside the read budget: two
/// requests, which start their reader rotation on opposite readers, both
/// answer while the hold lasts.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn review_candidates_reads_scope_terms_inside_its_budget_beside_a_held_reader() {
    const HOLD: Duration = Duration::from_secs(8);
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let kernel = kernel_of(&handler);
    seed(&kernel, &binding, &[("one", TOPIC, EventKind::Other)]);
    activate_memories_authority(&store, &project);
    let held = Arc::new(std::sync::Barrier::new(2));
    let holder = {
        let kernel = Arc::clone(&kernel);
        let held = Arc::clone(&held);
        std::thread::spawn(move || kernel.hold_first_reader_for_test(&held, HOLD))
    };
    held.wait();
    let started = Instant::now();
    for _ in 0..2 {
        let answer = tokio::time::timeout(
            HOLD,
            route_call(
                &handler,
                candidates_request(&project, json!({ "decision_object_id": "object-one" })),
            ),
        )
        .await
        .expect("the read answers while the reader is held");
        assert_eq!(answer.unwrap()["kind"], "page");
    }
    assert!(
        started.elapsed() < Duration::from_secs(4),
        "two reads waited {:?} beside the held reader",
        started.elapsed()
    );
    holder.join().unwrap();
}

/// A restore between the claim-standing read and the scope-terms read swaps in
/// a history without the decision's scope; the read answers the Kernel's
/// conflict state for the stale target, so the live decision is never judged
/// `not_live` against mixed histories.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn review_candidates_refuses_a_target_whose_history_a_restore_replaced_before_the_scope_read()
{
    use std::os::unix::fs::PermissionsExt;
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let kernel = kernel_of(&handler);
    activate_memories_authority(&store, &project);
    let destination = tempfile::tempdir().unwrap();
    std::fs::set_permissions(destination.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    let backup = kernel
        .backup(kernel::BackupRequest {
            destination_directory: destination.path().to_path_buf(),
            deadline: Instant::now() + Duration::from_secs(30),
            capture_pin_expires_at: None,
        })
        .unwrap();
    seed(&kernel, &binding, &[("one", TOPIC, EventKind::Other)]);
    let ask = |body: Value| route_call(&handler, candidates_request(&project, body));
    assert_eq!(
        ask(json!({ "decision_object_id": "object-one" }))
            .await
            .unwrap()["kind"],
        "page",
        "the seeded decision is live before the restore"
    );
    let backup_path = backup.destination_path.clone();
    let restored = Arc::clone(&kernel);
    *handler
        .contradiction_candidates
        .before_scope_read
        .lock()
        .unwrap() = Some(Arc::new(move || {
        restored.restore(&backup_path).unwrap();
    }));
    let answer = ask(json!({ "decision_object_id": "object-one" })).await;
    *handler
        .contradiction_candidates
        .before_scope_read
        .lock()
        .unwrap() = None;
    assert_ne!(
        answer,
        Ok(json!({ "kind": "terminal", "terminal": "not_live" })),
        "a live decision is not judged against the restored history's scopes"
    );
    assert_eq!(
        answer.as_ref().unwrap()["state"]["kind"],
        "conflict",
        "{answer:?}"
    );
}

/// The route's memories authority begins draining after the read's entry
/// check and before its page read; the page read judges authority again in
/// the connection that reads the page, so the read answers `disabled`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn review_candidates_answers_disabled_when_authority_drains_before_the_page_read() {
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let kernel = kernel_of(&handler);
    seed(&kernel, &binding, &[("one", TOPIC, EventKind::Other)]);
    activate_memories_authority(&store, &project);
    let ask = |body: Value| route_call(&handler, candidates_request(&project, body));
    assert_eq!(
        ask(json!({ "decision_object_id": "object-one" }))
            .await
            .unwrap()["kind"],
        "page",
        "the route holds MODULE authority before the drain"
    );
    let draining = Arc::clone(&store);
    *handler
        .contradiction_candidates
        .before_scope_read
        .lock()
        .unwrap() = Some(Arc::new(move || {
        draining
            .authority_begin_drain("ctx", "git:candidates", "memories", "lease", i64::MAX, 0)
            .unwrap();
    }));
    let answer = ask(json!({ "decision_object_id": "object-one" })).await;
    *handler
        .contradiction_candidates
        .before_scope_read
        .lock()
        .unwrap() = None;
    assert_eq!(
        answer,
        Ok(json!({ "kind": "terminal", "terminal": "disabled" })),
        "the page read runs under the authority its connection sees"
    );
}

/// The route's memories authority begins draining after the read's entry
/// check while the decision is judged; a decision that is not live answers
/// `disabled`, the terminal the contract puts before `not_live`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn review_candidates_answers_disabled_when_authority_drains_before_a_not_live_judgment() {
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let kernel = kernel_of(&handler);
    seed(&kernel, &binding, &[("replaced", TOPIC, EventKind::Other)]);
    kernel
        .commit(intent("supersede-replaced"), |envelope| {
            envelope.correct_decision(
                "object-replaced",
                DecisionSpec {
                    decision_id: "decision-successor".to_owned(),
                    object_id: "object-successor".to_owned(),
                    domain_id: crate::canonical_memory::MEMORY_DOMAIN_ID.to_owned(),
                    proposition_id: None,
                    scope_id: Some(binding.scope_id()),
                    anchor_id: None,
                    evidence_id: None,
                    decision_kind: "architecture".to_owned(),
                    payload: DecisionPayload {
                        summary: "a successor".to_owned(),
                        rationale: "fixture".to_owned(),
                    },
                    source_kind: "fixture".to_owned(),
                    source_id: "lineage-replaced".to_owned(),
                    source_revision: 2,
                    sensitivity: kernel::Sensitivity::Normal,
                },
            )?;
            Ok(String::new())
        })
        .unwrap();
    activate_memories_authority(&store, &project);
    let ask = |body: Value| route_call(&handler, candidates_request(&project, body));
    assert_eq!(
        ask(json!({ "decision_object_id": "object-replaced" })).await,
        Ok(json!({ "kind": "terminal", "terminal": "not_live" })),
        "a superseded decision is not live under MODULE authority"
    );
    let draining = Arc::clone(&store);
    *handler
        .contradiction_candidates
        .before_scope_read
        .lock()
        .unwrap() = Some(Arc::new(move || {
        draining
            .authority_begin_drain("ctx", "git:candidates", "memories", "lease", i64::MAX, 0)
            .unwrap();
    }));
    let answer = ask(json!({ "decision_object_id": "object-replaced" })).await;
    *handler
        .contradiction_candidates
        .before_scope_read
        .lock()
        .unwrap() = None;
    assert_eq!(
        answer,
        Ok(json!({ "kind": "terminal", "terminal": "disabled" })),
        "an authority that drained during the judgment answers before not_live"
    );
}

/// The read's budget runs from its admission, so a read queued behind a
/// saturated blocking pool for longer than its budget answers
/// `store_unavailable` as soon as it runs.
#[test]
fn review_candidates_queued_past_its_budget_answers_at_the_deadline_it_was_admitted_under() {
    const BLOCKING_THREADS: usize = 4;
    const BUDGET: Duration = Duration::from_millis(200);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .max_blocking_threads(BLOCKING_THREADS)
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
        let binding = kernel_routes::ProjectBinding::new(&project);
        seed(
            &kernel_of(&handler),
            &binding,
            &[("one", TOPIC, EventKind::Other)],
        );
        activate_memories_authority(&store, &project);
        *handler.contradiction_candidates.read_budget.lock().unwrap() = Some(BUDGET);
        let released = Arc::new(AtomicBool::new(false));
        for _ in 0..BLOCKING_THREADS {
            let released = Arc::clone(&released);
            tokio::task::spawn_blocking(move || {
                while !released.load(std::sync::atomic::Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(5));
                }
            });
        }
        tokio::spawn({
            let released = Arc::clone(&released);
            async move {
                tokio::time::sleep(BUDGET * 3).await;
                released.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        });
        assert_eq!(
            route_call(
                &handler,
                candidates_request(&project, json!({ "decision_object_id": "object-one" })),
            )
            .await,
            Ok(json!({ "kind": "terminal", "terminal": "store_unavailable" })),
            "a read that runs after its budget answers at the bound"
        );
        drop(handler);
    });
}

/// The candidate store's connection is held for longer than the read budget;
/// the read answers `store_unavailable` at its bound in place of waiting the
/// hold out.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn review_candidates_answers_store_unavailable_when_the_store_connection_outlasts_its_budget()
{
    const HOLD: Duration = Duration::from_secs(9);
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let kernel = kernel_of(&handler);
    seed(&kernel, &binding, &[("one", TOPIC, EventKind::Other)]);
    activate_memories_authority(&store, &project);
    let held = Arc::new(std::sync::Barrier::new(2));
    let holder = {
        let store = Arc::clone(&store);
        let held = Arc::clone(&held);
        std::thread::spawn(move || {
            store
                .with_conn_for_test(|_| {
                    held.wait();
                    std::thread::sleep(HOLD);
                    Ok(())
                })
                .unwrap();
        })
    };
    held.wait();
    let started = Instant::now();
    let answer = tokio::time::timeout(
        HOLD,
        route_call(
            &handler,
            candidates_request(&project, json!({ "decision_object_id": "object-one" })),
        ),
    )
    .await
    .expect("the read answers while the connection is held");
    assert_eq!(
        answer,
        Ok(json!({ "kind": "terminal", "terminal": "store_unavailable" })),
        "a connection held past the budget answers the store terminal"
    );
    assert!(
        started.elapsed() < Duration::from_secs(7),
        "the read waited {:?} on the held connection",
        started.elapsed()
    );
    holder.join().unwrap();
}

pub(super) fn find_file(root: &Path, name: &str) -> PathBuf {
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.file_name().is_some_and(|file| file == name) {
                return path;
            }
        }
    }
    panic!("no {name} under {}", root.display());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn review_candidates_answers_the_store_and_kernel_states_before_any_page() {
    let (starting, _store, _dir, project) = handler_with_store(
        Arc::new(ProducerState::default()),
        candidate_config(true, true),
    );
    let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
    bound.config = candidate_config(true, true);
    starting.bind_route(test_route(7), bound);
    let answer = route_call(
        &starting,
        candidates_request(&project, json!({ "decision_object_id": "object-one" })),
    )
    .await
    .unwrap();
    assert_eq!(answer["state"]["kind"], "unavailable", "{answer}");
    assert_eq!(answer["state"]["reason"], "store_starting", "{answer}");
    assert!(answer.get("items").is_none());

    let blocked = _dir.path().join("kernel-is-a-file");
    std::fs::write(&blocked, b"").unwrap();
    starting.kernel.set_expected(true);
    starting
        .kernel
        .open(
            blocked,
            short_store_open_policy(Duration::from_millis(60)),
            starting.cancel.clone(),
        )
        .await;
    let answer = route_call(
        &starting,
        candidates_request(&project, json!({ "decision_object_id": "object-one" })),
    )
    .await
    .unwrap();
    assert_eq!(answer["state"]["kind"], "unavailable", "{answer}");
    assert_eq!(answer["state"]["reason"], "store_unavailable", "{answer}");
    assert!(answer.get("items").is_none());

    let dir = tempfile::tempdir().unwrap();
    let storeless = Handler::with_producer_factory_config_resolver(
        Arc::new(TestProducerFactory {
            state: Arc::new(ProducerState::default()),
        }),
        candidate_config(true, true),
        Arc::new(MissingSessionResolver),
    );
    storeless.kernel.set_expected(true);
    storeless
        .kernel
        .open(
            dir.path().join("kernel"),
            StoreOpenPolicy::default(),
            storeless.cancel.clone(),
        )
        .await;
    let root = dir.path().join("project");
    std::fs::create_dir_all(&root).unwrap();
    let mut bound = binding_with_harness(root.to_str().unwrap(), "opencode", SESSION);
    bound.config = candidate_config(true, true);
    storeless.bind_route(test_route(7), bound);
    assert_eq!(
        route_call(
            &storeless,
            candidates_request(&root, json!({ "decision_object_id": "object-one" })),
        )
        .await,
        Ok(json!({ "kind": "terminal", "terminal": "store_unavailable" }))
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_listed_candidate_confirms_through_dispute_while_its_evidence_lives() {
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let kernel = kernel_of(&handler);
    activate_memories_authority(&store, &project);
    seed(
        &kernel,
        &binding,
        &[
            ("confirmed", TOPIC, EventKind::Other),
            (
                "expired",
                "harbor lighthouse ferry anchor dock",
                EventKind::Other,
            ),
        ],
    );
    publish(
        &handler,
        &project,
        &window(0, &format!("{TOPIC} first")),
        true,
    );
    settle(&handler).await;
    publish(
        &handler,
        &project,
        &window(1, "harbor lighthouse ferry anchor dock second"),
        true,
    );
    settle(&handler).await;
    let ask = |decision: &str| {
        route_call(
            &handler,
            candidates_request(&project, json!({ "decision_object_id": decision })),
        )
    };
    // The control for the ledger below: the listings run statements on the candidate table.
    store.start_statement_work_ledger();
    let listed = ask("object-confirmed").await.unwrap();
    let confirmed_row = listed["items"][0].clone();
    let expired_row = ask("object-expired").await.unwrap()["items"][0].clone();
    let candidate_statements = |work: Vec<storage::StatementWork>| {
        work.into_iter()
            .map(|statement| statement.sql)
            .filter(|sql| sql.contains("contradiction_candidate"))
            .collect::<Vec<_>>()
    };
    assert!(
        !candidate_statements(store.take_statement_work()).is_empty(),
        "the listings run candidate-table statements"
    );
    // Each row cites the descriptor of the message whose text overlaps its decision.
    let evidence_of_message = |message: &str| {
        live_messages(&kernel)
            .into_iter()
            .find(|descriptor| {
                descriptor
                    .detail
                    .identity
                    .contains(&("message_id".to_owned(), message.to_owned()))
            })
            .map(|descriptor| descriptor.detail.evidence_id)
            .unwrap_or_else(|| panic!("{message} is published"))
    };
    assert_eq!(
        confirmed_row["evidence_id"],
        evidence_of_message("msg_000"),
        "{confirmed_row} cites the first window's descriptor"
    );
    assert_eq!(
        expired_row["evidence_id"],
        evidence_of_message("msg_001"),
        "{expired_row} cites the second window's descriptor"
    );
    let dispute = |row: &Value, key: &str| {
        crate::kernel_route_fixtures::commit_request(
            &project,
            SESSION,
            key,
            vec![json!({
                "op": "disposition",
                "object_id": row["decision_object_id"],
                "event": "mark_disputed",
                "evidence_id": row["evidence_id"],
            })],
            vec![],
        )
    };
    let kept = rows(&store)
        .into_iter()
        .find(|row| row.decision_object_id == "object-expired")
        .unwrap();
    store.truncate_contradiction_candidates_for_test().unwrap();
    // The statement ledger records every statement the store runs, so a confirm that read a candidate table would show in it.
    store.start_statement_work_ledger();
    let applied = route_call(&handler, dispute(&confirmed_row, "confirm-1"))
        .await
        .unwrap();
    assert_eq!(
        candidate_statements(store.take_statement_work()),
        Vec::<String>::new(),
        "the confirm runs no statement on a candidate table"
    );
    write_row(
        &store,
        &binding,
        &kept.evidence_id,
        "expired",
        kept.matched_terms,
        (
            &kept.kernel_incarnation_id,
            &kept.matcher_digest,
            kept.publish_tip,
        ),
    );
    assert_eq!(applied["state"]["kind"], "available", "{applied}");
    assert_eq!(applied["dispositions"][0]["disposition"], "disputed");

    let later = now_ms() + 31 * 24 * 60 * 60 * 1000;
    kernel.expire_harness_captures(later).unwrap();
    let filtered = counts(&handler)["read_filtered_stale"].as_u64().unwrap();
    let after = ask("object-expired").await.unwrap();
    assert_eq!(
        after["items"],
        json!([]),
        "the retired evidence's row is left out"
    );
    assert_eq!(
        counts(&handler)["read_filtered_stale"].as_u64().unwrap(),
        filtered + 1
    );
    let refused = route_call(&handler, dispute(&expired_row, "confirm-2"))
        .await
        .unwrap();
    assert_eq!(refused["state"]["kind"], "invalid", "{refused}");
    assert_eq!(refused["state"]["reason"], "not_found");
}

#[test]
fn the_confirm_path_never_reads_the_candidate_table() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/kernel_routes");
    for name in ["commit.rs", "dispute.rs"] {
        let text = std::fs::read_to_string(root.join(name)).unwrap();
        for token in [
            "candidates_for_decision",
            "contradiction_candidates",
            "candidate_sweep_page",
            "replace_candidates_for_descriptor",
            "delete_candidates_as_read",
            "candidate_rows_and_bytes",
        ] {
            assert!(!text.contains(token), "{name} names {token}");
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_publication_without_consent_runs_no_candidate_table_statement() {
    let (handler, store, dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    seed(
        &kernel_of(&handler),
        &binding,
        &[("one", TOPIC, EventKind::Other)],
    );
    let path = find_file(dir.path(), "store.db");
    let rename = |from: &str, to: &str| {
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch(&format!("ALTER TABLE {from} RENAME TO {to}"))
            .unwrap();
    };
    rename(
        "contradiction_candidates",
        "contradiction_candidates_hidden",
    );
    // The statement ledger records every statement the store runs, so a statement on either candidate table shows in it whatever its outcome.
    store.start_statement_work_ledger();
    for index in 0..3 {
        publish(
            &handler,
            &project,
            &window(index, &format!("{TOPIC} note {index}")),
            false,
        );
        settle(&handler).await;
    }
    let candidate_statements = |work: Vec<storage::StatementWork>| {
        work.into_iter()
            .map(|statement| statement.sql)
            .filter(|sql| sql.contains("contradiction_candidate"))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        candidate_statements(store.take_statement_work()),
        Vec::<String>::new(),
        "three consent-off publications run no statement on a candidate table"
    );
    assert_eq!(capture_report(&handler)["units_published"], 3);
    assert!(
        counts(&handler)
            .as_object()
            .unwrap()
            .values()
            .all(|value| value == 0),
        "{}",
        counts(&handler)
    );
    publish(
        &handler,
        &project,
        &window(3, &format!("{TOPIC} note 3")),
        true,
    );
    settle(&handler).await;
    assert_eq!(
        counts(&handler)["store_unavailable"],
        1,
        "the hidden table fails the pass a consenting publication runs: {}",
        counts(&handler)
    );
    rename(
        "contradiction_candidates_hidden",
        "contradiction_candidates",
    );
    assert!(rows(&store).is_empty());
    // The control: with the table in place, a consenting publication's pass runs statements the ledger sees on it.
    store.start_statement_work_ledger();
    publish(
        &handler,
        &project,
        &window(4, &format!("{TOPIC} note 4")),
        true,
    );
    settle(&handler).await;
    assert!(
        !candidate_statements(store.take_statement_work()).is_empty(),
        "the consenting publication's pass runs a candidate-table statement"
    );
    assert_eq!(rows(&store).len(), 1);
}

/// A page body is the canonical `serde_json` encoding of its own value, keys in
/// lexicographic order and no whitespace, which is the encoding of a `json!`
/// page with the same fields.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn review_candidates_encodes_a_page_as_its_canonical_json_value() {
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let kernel = kernel_of(&handler);
    seed(&kernel, &binding, &[("one", TOPIC, EventKind::Other)]);
    activate_memories_authority(&store, &project);
    let incarnation = kernel
        .capture_identified_commit_read_target_within_budget(
            &kernel::applicability::EvalBudget::unbounded(),
        )
        .unwrap()
        .database_incarnation_id;
    let digest = crate::contradiction_candidates::scorer::matcher_digest();
    let evidence: Vec<String> = ["first", "second", "third"]
        .into_iter()
        .map(|key| ingest(&kernel, key))
        .collect();
    let tip = kernel.tip().unwrap();
    for (matched, evidence) in (3..).zip(&evidence) {
        write_row(
            &store,
            &binding,
            evidence,
            "one",
            matched,
            (&incarnation, digest, tip),
        );
    }
    let mut next = Value::Null;
    for expected in [2, 1] {
        let request = candidates_request(
            &project,
            json!({ "decision_object_id": "object-one", "limit": 2, "after": next }),
        );
        let PreparedOutcome::Response(output) = handler
            .dispatch_value_for_test(test_route(7), request)
            .await
        else {
            panic!("the read answers a page");
        };
        let mut bytes = Vec::new();
        output.measure().unwrap().write_to(&mut bytes).unwrap();
        let page: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(page["items"].as_array().unwrap().len(), expected, "{page}");
        assert_eq!(bytes, serde_json::to_vec(&page).unwrap());
        next = page["next"].clone();
    }
    assert_eq!(next, Value::Null);
}

/// Seeds `decisions` as live pasted blocks (`PASTED_TEXT`) of the project, each an eligible memory decision but for its kind.
fn seed_pasted(
    kernel: &KernelStore,
    project: &kernel_routes::ProjectBinding,
    decisions: &[(&str, &str)],
) {
    kernel
        .commit(intent(&format!("seed-{}", decisions[0].0)), |envelope| {
            if !envelope.domain_exists(crate::canonical_memory::MEMORY_DOMAIN_ID)? {
                envelope.insert_domain(memory_domain())?;
            }
            let scope = project.scope_spec(crate::canonical_memory::MEMORY_DOMAIN_ID);
            if envelope.scope_terms(&scope.scope_id)?.is_none() {
                envelope.insert_scope(scope)?;
            }
            for (name, summary) in decisions {
                envelope.insert_decision(DecisionSpec {
                    decision_id: format!("decision-{name}"),
                    object_id: format!("object-{name}"),
                    domain_id: crate::canonical_memory::MEMORY_DOMAIN_ID.to_owned(),
                    proposition_id: None,
                    scope_id: Some(project.scope_id()),
                    anchor_id: None,
                    evidence_id: None,
                    decision_kind: "PASTED_TEXT".to_owned(),
                    payload: DecisionPayload {
                        summary: (*summary).to_owned(),
                        rationale: "fixture".to_owned(),
                    },
                    source_kind: "fixture".to_owned(),
                    source_id: format!("lineage-{name}"),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                envelope
                    .record_admission(admission(&format!("object-{name}"), EventKind::Other))?;
            }
            Ok(String::new())
        })
        .unwrap();
}

/// Four pasted blocks whose every term is a term of [`PASTED_MESSAGE`], so each scores the whole of its terms against it.
fn four_pasted_blocks(kernel: &KernelStore, project: &kernel_routes::ProjectBinding) {
    let pastes: Vec<(String, String)> = (0..4)
        .map(|run| {
            (
                format!("paste{run}"),
                format!("From a user message: {TOPIC} writer journal {run}"),
            )
        })
        .collect();
    let pasted: Vec<(&str, &str)> = pastes
        .iter()
        .map(|(name, summary)| (name.as_str(), summary.as_str()))
        .collect();
    seed_pasted(kernel, project, &pasted);
}

const PASTED_MESSAGE: &str =
    "from a user message kernel snapshot ledger quorum lease writer journal";

/// A pasted block gets no scored place of a descriptor. A descriptor keeps its four best-scoring decisions, and a pasted log repeats the words of the message it came from, so four pasted blocks would outscore the statement the message bears on and leave it no row. The pass passes them, and the statement, which holds one term the message lacks, keeps its row.
#[test]
fn pasted_blocks_take_no_scored_place_from_a_statement() {
    let core = Core::open(PassBounds::default());
    four_pasted_blocks(&core.kernel, &core.project);
    seed(
        &core.kernel,
        &core.project,
        &[("rule", &format!("{TOPIC} eviction"), EventKind::Other)],
    );
    let descriptor = core.descriptor("d0", PASTED_MESSAGE);
    assert_eq!(core.score(&[descriptor]), CandidateCount::Completed);
    let held: Vec<String> = rows(&core.store)
        .into_iter()
        .map(|row| row.decision_object_id)
        .collect();
    assert_eq!(held, ["object-rule"]);
}

/// A pasted block is still a row of the window of newest decisions a pass reads before it judges them: the window is cut over registry rows, which carry no decision kind. With a window of four and four pasted blocks newer than the statement, the statement is outside the window and gets no row.
#[test]
fn pasted_blocks_are_rows_of_the_newest_decisions_window() {
    let core = Core::open(PassBounds {
        decisions: 4,
        ..PassBounds::default()
    });
    seed(
        &core.kernel,
        &core.project,
        &[("rule", &format!("{TOPIC} eviction"), EventKind::Other)],
    );
    four_pasted_blocks(&core.kernel, &core.project);
    let descriptor = core.descriptor("d0", PASTED_MESSAGE);
    assert_eq!(core.score(&[descriptor]), CandidateCount::Completed);
    assert!(rows(&core.store).is_empty());
    assert_eq!(core.count("candidates_truncated"), 1);
}

/// A pasted block is judged by the one rule the pass, the read and the sweep share. A row that names one, as a build without the rule could have written, is read as `not_live` and removed by the sweep, and the statement's row beside it is read and kept.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pasted_block_reads_as_not_live_and_the_sweep_removes_its_row() {
    let (handler, store, _dir, project) = candidate_handler(candidate_config(true, true)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    let kernel = kernel_of(&handler);
    seed_pasted(
        &kernel,
        &binding,
        &[("paste", &format!("From a user message: {TOPIC}"))],
    );
    seed(&kernel, &binding, &[("rule", TOPIC, EventKind::Other)]);
    activate_memories_authority(&store, &project);
    let incarnation = kernel
        .capture_identified_commit_read_target_within_budget(
            &kernel::applicability::EvalBudget::unbounded(),
        )
        .unwrap()
        .database_incarnation_id;
    let digest = crate::contradiction_candidates::scorer::matcher_digest();
    let (for_paste, for_rule) = (ingest(&kernel, "e0"), ingest(&kernel, "e1"));
    let tip = kernel.tip().unwrap();
    write_row(
        &store,
        &binding,
        &for_paste,
        "paste",
        4,
        (&incarnation, digest, tip),
    );
    write_row(
        &store,
        &binding,
        &for_rule,
        "rule",
        4,
        (&incarnation, digest, tip),
    );
    let held = || -> Vec<String> {
        rows(&store)
            .into_iter()
            .map(|row| row.decision_object_id)
            .collect()
    };
    assert_eq!(held(), ["object-paste", "object-rule"]);
    let ask = |decision: &str| {
        route_call(
            &handler,
            candidates_request(&project, json!({ "decision_object_id": decision })),
        )
    };
    assert_eq!(
        ask("object-paste").await,
        Ok(json!({ "kind": "terminal", "terminal": "not_live" }))
    );
    let page = ask("object-rule").await.unwrap();
    assert_eq!(page["kind"], "page", "{page}");
    assert_eq!(page["items"].as_array().unwrap().len(), 1, "{page}");
    crate::contradiction_candidates::sweep::CandidateSweep::default().run(
        &store,
        Some(&kernel),
        true,
        &handler.contradiction_candidates,
        now_ms(),
        &|| false,
    );
    assert_eq!(held(), ["object-rule"]);
}

/// A publication is scored against the project's own memories: one of the same text that one principal alone reads
/// takes no row, where a transform on a route that names nobody offers the pass. A pass that is offered her reading
/// scores hers.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pass_scores_no_memory_that_one_principal_alone_reads() {
    let config = candidate_config(true, true);
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::new(ProducerState::default()), config.clone()).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
    bound.config = config;
    let reader = bound.kernel_project.clone().read_by(Some("alice"));
    handler.bind_route(test_route(7), bound);
    let binding = kernel_routes::ProjectBinding::new(&project);
    let kernel = kernel_of(&handler);
    kernel_routes::project::tests::lay_shared_and_hers(&kernel, &binding, TOPIC);
    let scored = || {
        let rows = rows(&store).into_iter();
        rows.map(|row| row.decision_object_id).collect::<Vec<_>>()
    };
    transform_and_settle(&handler, &format!("{TOPIC} note")).await;
    assert_eq!(scored(), ["object-shared"], "{}", counts(&handler));
    let again = window(1, &format!("{TOPIC} again"));
    publish_as(&handler, reader, &again, true);
    settle(&handler).await;
    let scored = scored();
    assert!(scored.contains(&"object-hers".to_owned()), "{scored:?}");
}

/// What the memory review takes for a project stays when the review is turned off, so
/// `contradiction_candidates.enabled` alone then answers a page, and for a project that the review never took up it
/// answers none.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_candidate_switch_alone_serves_a_project_that_the_review_once_took_up() {
    const REVIEW: &str = r#"{ "memory_reviewer": { "enabled": true, "model": "test/reviewer" } }"#;
    const SWITCH: &str = r#"{ "contradiction_candidates": { "enabled": true } }"#;
    let (handler, store, dir, project) = candidate_handler(candidate_config(false, false)).await;
    let binding = kernel_routes::ProjectBinding::new(&project);
    seed(
        &kernel_of(&handler),
        &binding,
        &[("one", TOPIC, EventKind::Other)],
    );
    let user = dir.path().join("eidnara.jsonc");
    for (step, text, kind) in [
        ("the switch alone, ahead of the review", SWITCH, "terminal"),
        ("the review with a model", REVIEW, "page"),
        ("both off again", "{}", "terminal"),
        ("the switch alone, behind the review", SWITCH, "page"),
    ] {
        std::fs::write(&user, text).unwrap();
        let config = crate::config::ConfigCache::default().effective_for_paths(&user, &project);
        let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
        bound.config = config.clone();
        handler.bind_route(test_route(7), bound);
        // The listing of a pass, which takes the project up where the review is on.
        memory_reviewer::worker::module_projects(&store, &handler.bindings, Some(&config));
        let request = candidates_request(&project, json!({ "decision_object_id": "object-one" }));
        let answer = route_call(&handler, request).await.unwrap();
        assert_eq!(answer["kind"], kind, "{step}: {answer}");
        if kind == "terminal" {
            assert_eq!(answer["terminal"], "disabled", "{step}");
        }
    }
}
