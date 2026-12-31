mod support;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

use host_runtime::{
    BindOutcome, CancellationToken, CompositeComponent, HealthReport, HealthStatus, HostConfig,
    HostError, HostHandler, HostInit, InitError, ManifestSnapshot, MemoryOff, MemoryOffCause,
    MemoryOffTier, PrimaryComponent, RequestCtx, RequestOutcome, RouteHandle, RouteIdentity,
    RouteTarget, RunnerQuestion, SecondaryComponent, ShutdownError, StaticComposite,
};

use support::raw_client;

const ROOT: &str = "/workspace/project";
const BUDGET: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq)]
enum Ev {
    Initialized,
    Bind(RouteHandle),
    Request(RouteHandle),
    RouteGone(RouteHandle),
    Shutdown,
}

/// Holds a question as a disk that stalls holds a read: until the stall ends, and for no longer than `longest`, or
/// `BUDGET` without it, so that a host that waits for the answer fails its test and does not hang it.
#[derive(Default)]
struct Stall {
    on: Mutex<bool>,
    /// How many questions may still pass while the stall is on.
    passes: AtomicUsize,
    ended: Condvar,
    questions: AtomicUsize,
    longest: OnceLock<Duration>,
    /// Whether a join has brought the runner, so that a question finds one.
    is_brought: AtomicBool,
}

impl Stall {
    fn set(&self, on: bool) {
        *self.on.lock().expect("stall lock") = on;
        self.ended.notify_all();
    }

    /// Returns once a question was asked. The thread of a question can begin behind the answer that did without it.
    async fn asked(&self) {
        let asked = async {
            while self.questions.load(Ordering::SeqCst) == 0 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        };
        let asked = tokio::time::timeout(BUDGET, asked).await;
        asked.expect("the host asks the question");
    }

    fn let_one_pass(&self) {
        let _on = self.on.lock().expect("stall lock");
        self.passes.fetch_add(1, Ordering::SeqCst);
        self.ended.notify_all();
    }

    fn pass(&self) {
        self.questions.fetch_add(1, Ordering::SeqCst);
        let on = self.on.lock().expect("stall lock");
        let longest = *self.longest.get().unwrap_or(&BUDGET);
        let waited = self.ended.wait_timeout_while(on, longest, |on| {
            let passes = self.passes.load(Ordering::SeqCst) > 0;
            if *on && passes {
                self.passes.fetch_sub(1, Ordering::SeqCst);
            }
            *on && !passes
        });
        drop(waited.expect("stall lock"));
    }
}

/// Says whether the host at `root` held its instance lock as the last component with this value was dropped.
struct LockAtDrop {
    root: PathBuf,
    was_held: std::sync::mpsc::Sender<bool>,
}

fn holds_instance_lock(root: &Path) -> bool {
    let observed = host_runtime::probe_lifecycle(Some(root), &Default::default());
    !observed.expect("the root is probed").instance_lock_free
}

impl Drop for LockAtDrop {
    fn drop(&mut self) {
        let _ = self.was_held.send(holds_instance_lock(&self.root));
    }
}

#[derive(Clone)]
struct FakeComponent {
    id: &'static str,
    role: &'static str,
    /// The harness that this component knows to have no runner, with the reason.
    without_runner: Option<(&'static str, &'static str)>,
    runner_question: Arc<Stall>,
    /// What this component says of each route that it bound.
    memory_off: Option<MemoryOff>,
    dropped: Option<Arc<LockAtDrop>>,
    disabled: Arc<AtomicBool>,
    health: Arc<Mutex<HealthReport>>,
    shutdown_error: Arc<Mutex<Option<String>>>,
    initialize_barrier: Arc<tokio::sync::Barrier>,
    events: Arc<Mutex<Vec<Ev>>>,
    /// `fake_trio` shares an ID-tagged timeline across all three components so cross-component ordering is observable.
    timeline: Arc<Mutex<Vec<(&'static str, Ev)>>>,
}

impl FakeComponent {
    fn new(id: &'static str, role: &'static str) -> Self {
        Self {
            id,
            role,
            without_runner: None,
            runner_question: Arc::default(),
            memory_off: None,
            dropped: None,
            disabled: Arc::new(AtomicBool::new(false)),
            health: Arc::new(Mutex::new(HealthReport::ok())),
            shutdown_error: Arc::new(Mutex::new(None)),
            initialize_barrier: Arc::new(tokio::sync::Barrier::new(1)),
            events: Arc::new(Mutex::new(Vec::new())),
            timeline: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn disable(&self) {
        self.disabled.store(true, Ordering::SeqCst);
        *self.health.lock().expect("health lock") = HealthReport {
            status: HealthStatus::Degraded,
            detail: Some("artifact_invalid".to_owned()),
            metrics: None,
        };
    }

    fn with_initialize_barrier(mut self, barrier: Arc<tokio::sync::Barrier>) -> Self {
        self.initialize_barrier = barrier;
        self
    }

    fn set_health(&self, status: HealthStatus, detail: &str) {
        *self.health.lock().expect("health lock") = HealthReport {
            status,
            detail: Some(detail.to_owned()),
            metrics: None,
        };
    }

    fn fail_shutdown(&self, detail: &str) {
        *self.shutdown_error.lock().expect("shutdown error lock") = Some(detail.to_owned());
    }

    fn events(&self) -> Vec<Ev> {
        self.events.lock().expect("events lock").clone()
    }

    fn timeline(&self) -> Vec<(&'static str, Ev)> {
        self.timeline.lock().expect("timeline lock").clone()
    }

    fn push(&self, event: Ev) {
        self.timeline
            .lock()
            .expect("timeline lock")
            .push((self.id, event.clone()));
        self.events.lock().expect("events lock").push(event);
    }
}

impl CompositeComponent for FakeComponent {
    fn manifest(&self) -> ManifestSnapshot {
        ManifestSnapshot {
            module_id: self.id.to_owned(),
            module_version: "0.0.1".to_owned(),
            provides: vec![serde_json::json!({"role": self.role})],
            control_ops: Vec::new(),
        }
    }

    fn harness_unavailable(&self, identity: &RouteIdentity) -> Option<RunnerQuestion> {
        let stall = Arc::clone(&self.runner_question);
        let reason = self
            .without_runner
            .and_then(|(harness, reason)| (harness == identity.harness).then_some(reason));
        Some(Box::new(move || {
            stall.pass();
            reason.filter(|_| !stall.is_brought.load(Ordering::SeqCst))
        }))
    }

    fn memory_off(&self, route: RouteHandle) -> Option<MemoryOff> {
        let is_bound = self.events().contains(&Ev::Bind(route));
        self.memory_off.clone().filter(|_| is_bound)
    }

    async fn bind(&self, route: RouteHandle, _identity: RouteIdentity) -> BindOutcome {
        self.push(Ev::Bind(route));
        if self.disabled.load(Ordering::SeqCst) {
            return BindOutcome::Reject {
                code: "artifact_invalid".to_owned(),
                message: "bundle is missing or invalid".to_owned(),
            };
        }
        BindOutcome::Accept
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        self.push(Ev::Request(ctx.route));
        let body = serde_json::json!({"served_by": self.id});
        let encoded = serde_json::to_vec(&body).expect("body serializes");
        let Ok(mut output) = ctx.reserve_output(encoded.len()).await else {
            return RequestOutcome::error("internal_error", "reservation failed");
        };
        output
            .extend_from_slice(&encoded)
            .expect("reservation matches body");
        RequestOutcome::Response {
            body: output,
            binary: false,
        }
    }

    async fn route_gone(&self, route: RouteHandle) {
        self.push(Ev::RouteGone(route));
    }

    async fn health(&self) -> HealthReport {
        self.health.lock().expect("health lock").clone()
    }

    async fn shutdown(&self) -> Result<(), ShutdownError> {
        self.push(Ev::Shutdown);
        match self
            .shutdown_error
            .lock()
            .expect("shutdown error lock")
            .take()
        {
            Some(detail) => Err(ShutdownError(detail)),
            None => Ok(()),
        }
    }
}

impl PrimaryComponent for FakeComponent {
    async fn initialize(&self, _init: HostInit) -> Result<(), InitError> {
        self.initialize_barrier.wait().await;
        self.push(Ev::Initialized);
        Ok(())
    }
}

impl SecondaryComponent for FakeComponent {
    async fn initialize(&self) -> Result<(), InitError> {
        self.initialize_barrier.wait().await;
        self.push(Ev::Initialized);
        Ok(())
    }
}

fn fake_trio() -> (FakeComponent, FakeComponent, FakeComponent) {
    let primary = FakeComponent::new("context", "tool_provider");
    let mut secondary = FakeComponent::new("local_embeddings", "management_surface");
    let mut tertiary = FakeComponent::new("model_execution", "management_surface");
    secondary.timeline = primary.timeline.clone();
    tertiary.timeline = primary.timeline.clone();
    (primary, secondary, tertiary)
}

#[tokio::test]
async fn independent_component_initializers_overlap() {
    let barrier = Arc::new(tokio::sync::Barrier::new(3));
    let primary = FakeComponent::new("context", "tool_provider")
        .with_initialize_barrier(Arc::clone(&barrier));
    let secondary = FakeComponent::new("local_embeddings", "management_surface")
        .with_initialize_barrier(Arc::clone(&barrier));
    let tertiary = FakeComponent::new("model_execution", "management_surface")
        .with_initialize_barrier(barrier);
    let composite = StaticComposite::new(primary.clone(), secondary.clone(), tertiary.clone())
        .expect("distinct ids");

    tokio::time::timeout(BUDGET, composite.initialize(HostInit::default()))
        .await
        .expect("all three initializers enter the barrier")
        .expect("initialization succeeds");

    assert_eq!(primary.events(), vec![Ev::Initialized]);
    assert_eq!(secondary.events(), vec![Ev::Initialized]);
    assert_eq!(tertiary.events(), vec![Ev::Initialized]);
}

async fn request_served_by(client: &mut raw_client::RawClient, channel: u16, epoch: u32) -> String {
    let corr = client.next_corr();
    client
        .send_frame(
            raw_client::TY_REQUEST,
            raw_client::FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            b"{}",
        )
        .await
        .expect("send routed request");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.corr, corr);
    frame.json()["served_by"]
        .as_str()
        .expect("served_by field")
        .to_owned()
}

#[tokio::test]
async fn three_target_catalog_lists_all_modules_deterministically() {
    let (primary, secondary, tertiary) = fake_trio();
    let composite = StaticComposite::new(primary, secondary, tertiary).expect("distinct ids");
    let host = support::CompositeTestHost::start(composite, |_config| {}).await;
    let mut client = host.client().await;

    let corr = client
        .control(&serde_json::json!({"op": "catalog.list"}))
        .await
        .expect("send catalog.list");
    let frame = client.frame_within(BUDGET).await.expect("catalog");
    assert_eq!(frame.corr, corr);
    let body = frame.json();
    let modules = body["modules"].as_array().expect("modules array");
    assert_eq!(modules.len(), 3);
    assert_eq!(modules[0]["module_id"], "context");
    assert_eq!(modules[0]["roles"][0]["role"], "tool_provider");
    assert_eq!(modules[1]["module_id"], "local_embeddings");
    assert_eq!(modules[1]["roles"][0]["role"], "management_surface");
    assert_eq!(modules[2]["module_id"], "model_execution");
    assert_eq!(modules[2]["roles"][0]["role"], "management_surface");
    // `wake.create` is excluded because no composite module implements a control operation.
    support::assert_control_ops(&body["modules"], &[]);

    for (filter, expected) in [
        ("context", 1),
        ("local_embeddings", 1),
        ("model_execution", 1),
        ("unknown", 0),
    ] {
        let corr = client
            .control(&serde_json::json!({"op": "catalog.list", "module_id": filter}))
            .await
            .expect("send filtered catalog.list");
        let frame = client.frame_within(BUDGET).await.expect("catalog");
        assert_eq!(frame.corr, corr);
        let body = frame.json();
        let modules = body["modules"].as_array().expect("modules").len();
        assert_eq!(modules, expected, "filter {filter}");
        if expected == 1 {
            assert_eq!(body["modules"][0]["module_id"], filter);
            support::assert_control_ops(&body["modules"], &[]);
        }
    }

    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn all_supported_targets_dispatch_to_their_component() {
    let (primary, secondary, tertiary) = fake_trio();
    let composite = StaticComposite::new(primary.clone(), secondary.clone(), tertiary.clone())
        .expect("distinct ids");
    let host = support::CompositeTestHost::start(composite, |_config| {}).await;
    let mut client = host.client().await;

    let (context_channel, context_epoch) = client
        .route_open_target("tool_provider", "context", ROOT, "opencode", "s1")
        .await
        .expect("context binds");
    let (sy_channel, sy_epoch) = client
        .route_open_target(
            "management_surface",
            "local_embeddings",
            ROOT,
            "opencode",
            "s1",
        )
        .await
        .expect("local_embeddings binds");
    let (br_channel, br_epoch) = client
        .route_open_target(
            "management_surface",
            "model_execution",
            ROOT,
            "opencode",
            "s1",
        )
        .await
        .expect("model_execution binds");
    assert_ne!(context_channel, sy_channel, "channels are host-global");
    assert_ne!(context_channel, br_channel);
    assert_ne!(sy_channel, br_channel);

    assert_eq!(
        request_served_by(&mut client, context_channel, context_epoch).await,
        "context"
    );
    assert_eq!(
        request_served_by(&mut client, sy_channel, sy_epoch).await,
        "local_embeddings"
    );
    assert_eq!(
        request_served_by(&mut client, br_channel, br_epoch).await,
        "model_execution"
    );
    for component in [&primary, &secondary, &tertiary] {
        assert_eq!(
            component
                .events()
                .iter()
                .filter(|event| matches!(event, Ev::Request(_)))
                .count(),
            1,
            "{} must serve exactly its own request",
            component.id
        );
    }

    host.shutdown().await.expect("graceful shutdown");
}

/// The answer to a `route.open` names the reason for the request's harness, whichever component knows it and whatever
/// the target is. The route is bound all the same.
#[tokio::test]
async fn a_route_answer_says_that_the_host_has_no_runner_for_its_harness() {
    for knowing in 0..3 {
        let (mut primary, mut secondary, mut tertiary) = fake_trio();
        [&mut primary, &mut secondary, &mut tertiary][knowing].without_runner =
            Some(("pi", "descriptor_absent"));
        let composite = StaticComposite::new(primary, secondary, tertiary).expect("distinct ids");
        let host = support::CompositeTestHost::start(composite, |_config| {}).await;
        let mut client = host.client().await;
        for (kind, module) in [
            ("tool_provider", "context"),
            ("management_surface", "model_execution"),
        ] {
            for (harness, expected) in [("pi", Some("descriptor_absent")), ("opencode", None)] {
                let answer = if expected.is_some() {
                    client
                        .route_open_without_runner(kind, module, ROOT, harness)
                        .await
                } else {
                    let none = serde_json::Map::new();
                    client
                        .route_open_answer(kind, module, ROOT, harness, "first", none)
                        .await
                };
                let answer = answer.expect("the route binds without a runner too");
                assert_eq!(
                    answer
                        .get("harness_unavailable")
                        .and_then(serde_json::Value::as_str),
                    expected,
                    "component {knowing}, {module}, {harness}"
                );
            }
        }
        drop(client);
        host.shutdown().await.expect("graceful");
    }
}

/// The answer to an accepted `route.open` of the Context target names the file that turned the route's memory off, and one
/// of another target never does. Rejects a question ahead of the bind, a member that another component can add, and one
/// that is lost on the way to the wire.
#[tokio::test]
async fn a_route_answer_names_the_file_that_turned_its_memory_off() {
    let (mut primary, mut secondary, tertiary) = fake_trio();
    let off = |tier, file: &str| MemoryOff {
        cause: MemoryOffCause::Switch,
        tier,
        file: file.to_owned(),
    };
    primary.memory_off = Some(off(MemoryOffTier::User, "eidnara.json"));
    secondary.memory_off = Some(off(MemoryOffTier::Project, "eidnara.jsonc"));
    let composite = StaticComposite::new(primary, secondary, tertiary).expect("distinct ids");
    let host = support::CompositeTestHost::start(composite, |_config| {}).await;
    let mut client = host.client().await;
    let named = serde_json::json!({"cause": "switch", "tier": "user", "file": "eidnara.json"});
    for (kind, module, expected) in [
        ("tool_provider", "context", Some(named)),
        ("management_surface", "local_embeddings", None),
        ("management_surface", "model_execution", None),
    ] {
        let none = serde_json::Map::new();
        let answer = client
            .route_open_answer(kind, module, ROOT, "opencode", "first", none)
            .await
            .expect("the route binds with its memory off too");
        assert_eq!(answer.get("memory_off"), expected.as_ref(), "{module}");
    }
    drop(client);
    host.shutdown().await.expect("graceful");
}

/// Opens a route of Pi, or of another `harness`, whatever the question about its runner does.
async fn open_context(
    client: &mut raw_client::RawClient,
    harness: &str,
    session: &str,
) -> serde_json::Value {
    client
        .route_open_answer(
            "tool_provider",
            "context",
            ROOT,
            harness,
            session,
            serde_json::Map::new(),
        )
        .await
        .expect("the route binds whatever the question does")
}

/// A route whose question is late says what the host last found for its harness, and that a question found out late too.
/// A late question that finds a runner ends it. The word is of the one harness, and a host that found nothing yet says
/// none.
#[tokio::test]
async fn a_route_whose_question_is_late_says_what_the_host_last_found() {
    let (mut primary, secondary, tertiary) = fake_trio();
    primary.without_runner = Some(("pi", "descriptor_absent"));
    let stall = Arc::clone(&primary.runner_question);
    stall.longest.set(12 * BUDGET).expect("set once");
    let composite = StaticComposite::new(primary, secondary, tertiary).expect("distinct ids");
    let host = support::CompositeTestHost::start(composite, |_config| {}).await;
    let mut client = host.client().await;
    let said = |answer: serde_json::Value| answer.get("harness_unavailable").cloned();

    stall.set(true);
    assert_eq!(said(open_context(&mut client, "pi", "first").await), None);
    // From here on each question hangs until the next one may pass, so no route has an answer of its own in time.
    for (is_brought, expected) in [(false, Some("descriptor_absent")), (true, None)] {
        stall.is_brought.store(is_brought, Ordering::SeqCst);
        stall.let_one_pass();
        let expected = expected.map(serde_json::Value::from);
        tokio::time::timeout(BUDGET, async {
            while said(open_context(&mut client, "pi", "next").await) != expected {}
        })
        .await
        .expect("the late question tells the next route");
        for unknown in ["opencode", "another"] {
            let answer = open_context(&mut client, unknown, "other").await;
            assert_eq!(said(answer), None, "{unknown}");
        }
    }

    stall.set(false);
    drop(client);
    host.shutdown().await.expect("graceful");
}

/// A host whose first question about the runner hangs opens the route without the member and goes on serving. One question
/// hangs for all routes, and the member comes once that ends.
#[tokio::test]
async fn a_question_about_the_runner_that_hangs_costs_a_route_answer_its_member_alone() {
    let (mut primary, secondary, tertiary) = fake_trio();
    primary.without_runner = Some(("pi", "descriptor_absent"));
    let stall = Arc::clone(&primary.runner_question);
    let composite = StaticComposite::new(primary, secondary, tertiary).expect("distinct ids");
    let host = support::CompositeTestHost::start(composite, |_config| {}).await;
    let mut client = host.client().await;

    stall.set(true);
    for session in ["first", "second"] {
        let answer = open_context(&mut client, "pi", session).await;
        assert_eq!(answer.get("harness_unavailable"), None, "{session}");
        let channel = answer["route_channel"].as_u64().expect("a channel");
        let epoch = answer["route_epoch"].as_u64().expect("an epoch");
        let served = request_served_by(
            &mut client,
            u16::try_from(channel).expect("a channel of the wire"),
            u32::try_from(epoch).expect("an epoch of the wire"),
        )
        .await;
        assert_eq!(served, "context", "{session}");
    }
    stall.asked().await;
    assert_eq!(
        stall.questions.load(Ordering::SeqCst),
        1,
        "the second route asks no question beside the one that hangs"
    );

    stall.set(false);
    let told = tokio::time::timeout(BUDGET, async {
        loop {
            let answer = open_context(&mut client, "pi", "third").await;
            if let Some(reason) = answer.get("harness_unavailable") {
                break reason.clone();
            }
        }
    })
    .await
    .expect("the question is answered again");
    assert_eq!(told, "descriptor_absent");

    drop(client);
    host.shutdown().await.expect("graceful");
}

/// A question that hangs keeps nothing of the host. The shutdown drops the components while the instance lock is held,
/// and then gives the lock up, so that a host that takes the root next meets none of them.
#[tokio::test]
async fn a_question_about_the_runner_that_hangs_keeps_no_component_past_the_instance_lock() {
    let root = support::temp_data_root();
    let (was_held, dropped) = std::sync::mpsc::channel();
    let (mut primary, secondary, tertiary) = fake_trio();
    primary.without_runner = Some(("pi", "descriptor_absent"));
    primary.dropped = Some(Arc::new(LockAtDrop {
        root: root.path().to_path_buf(),
        was_held,
    }));
    let stall = Arc::clone(&primary.runner_question);
    stall.longest.set(12 * BUDGET).expect("set once");
    stall.set(true);
    let composite = StaticComposite::new(primary, secondary, tertiary).expect("distinct ids");
    let host = support::CompositeTestHost::start(composite, |config| {
        config.data_dir = Some(root.path().to_path_buf());
    })
    .await;
    let mut client = host.client().await;
    client
        .route_open_answer(
            "tool_provider",
            "context",
            ROOT,
            "pi",
            "first",
            serde_json::Map::new(),
        )
        .await
        .expect("the route binds while the question hangs");
    stall.asked().await;
    drop(client);
    host.shutdown().await.expect("graceful");

    let at_drop = dropped.try_recv();
    let is_held = holds_instance_lock(root.path());
    let hangs = *stall.on.lock().expect("stall lock");
    let questions = stall.questions.load(Ordering::SeqCst);
    stall.set(false);
    assert_eq!((questions, hangs), (1, true), "the question still hangs");
    assert_eq!(at_drop, Ok(true), "dropped while the lock was held");
    assert!(!is_held, "the host gave the lock up");
}

/// A question that hangs does not hold the process: a runtime that is dropped waits for the jobs of its blocking pool,
/// and a daemon that was told to stop ends by dropping its runtime.
#[test]
fn a_question_about_the_runner_that_hangs_does_not_hold_the_end_of_the_runtime() {
    let (mut primary, secondary, tertiary) = fake_trio();
    primary.without_runner = Some(("pi", "descriptor_absent"));
    let stall = Arc::clone(&primary.runner_question);
    let composite = StaticComposite::new(primary, secondary, tertiary).expect("distinct ids");
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime");
    // Far longer than the host needs to end, so the question still hangs as the runtime goes.
    stall.longest.set(12 * BUDGET).expect("set once");
    stall.set(true);
    runtime.block_on(async {
        let host = support::CompositeTestHost::start(composite, |_config| {}).await;
        let mut client = host.client().await;
        client
            .route_open_answer(
                "tool_provider",
                "context",
                ROOT,
                "pi",
                "first",
                serde_json::Map::new(),
            )
            .await
            .expect("the route binds while the question hangs");
        stall.asked().await;
        drop(client);
        host.shutdown().await.expect("graceful");
    });
    assert_eq!(
        stall.questions.load(Ordering::SeqCst),
        1,
        "a question hangs"
    );

    let (end, ended) = std::sync::mpsc::channel();
    let ending = std::thread::spawn(move || {
        drop(runtime);
        let _ = end.send(());
    });
    let in_time = ended.recv_timeout(BUDGET);
    stall.set(false);
    ending.join().expect("the runtime ends");
    in_time.expect("the runtime ends while the question hangs");
}

#[tokio::test]
async fn wrong_role_pairings_reject_without_any_bind() {
    let (primary, secondary, tertiary) = fake_trio();
    let composite = StaticComposite::new(primary.clone(), secondary.clone(), tertiary.clone())
        .expect("distinct ids");
    let host = support::CompositeTestHost::start(composite, |_config| {}).await;
    let mut client = host.client().await;

    for (kind, module, expected) in [
        ("tool_provider", "local_embeddings", "target_unavailable"),
        ("tool_provider", "model_execution", "target_unavailable"),
        ("management_surface", "context", "target_unavailable"),
        ("management_surface", "thalamus", "unknown_module"),
        ("tool_provider", "thalamus", "unknown_module"),
        ("internal_service", "model_execution", "target_unavailable"),
        ("mystery_kind", "context", "target_unavailable"),
    ] {
        let err = client
            .route_open_target(kind, module, ROOT, "opencode", "s1")
            .await
            .expect_err("unroutable pairing must reject");
        assert_eq!(err, expected, "{kind}/{module}");
    }

    for component in [&primary, &secondary, &tertiary] {
        assert!(
            component
                .events()
                .iter()
                .all(|event| *event == Ev::Initialized),
            "no bind may run on {}",
            component.id
        );
    }

    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn disabled_children_reject_binds_with_one_route_gone_each_and_keep_primary_routable() {
    let (primary, secondary, tertiary) = fake_trio();
    secondary.disable();
    tertiary.disable();
    let composite = StaticComposite::new(primary.clone(), secondary.clone(), tertiary.clone())
        .expect("distinct ids");
    let host = support::CompositeTestHost::start(composite, |_config| {}).await;
    let mut client = host.client().await;

    for (module, child) in [
        ("local_embeddings", &secondary),
        ("model_execution", &tertiary),
    ] {
        let err = client
            .route_open_target("management_surface", module, ROOT, "opencode", "s1")
            .await
            .expect_err("a disabled child rejects its bind");
        assert_eq!(err, "artifact_invalid", "{module}");

        // The rejected bind still owes exactly one route-gone to the same child.
        let deadline = tokio::time::Instant::now() + BUDGET;
        loop {
            let gones = child
                .events()
                .iter()
                .filter(|event| matches!(event, Ev::RouteGone(_)))
                .count();
            if gones == 1 {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "route-gone did not reach the rejecting {module} child"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    let mut rejected_handles = Vec::new();
    for child in [&secondary, &tertiary] {
        let events = child.events();
        let [Ev::Initialized, Ev::Bind(bound), Ev::RouteGone(gone)] = events.as_slice() else {
            panic!(
                "{} must see exactly one bind and one route-gone: {events:?}",
                child.id
            );
        };
        assert_eq!(
            bound, gone,
            "{}: route-gone carries the rejected handle",
            child.id
        );
        rejected_handles.push(*bound);
    }
    assert_ne!(
        rejected_handles[0], rejected_handles[1],
        "each rejected bind has its own handle"
    );
    assert!(
        primary
            .events()
            .iter()
            .all(|event| *event == Ev::Initialized),
        "the primary must not observe a rejected handle"
    );

    let (channel, epoch) = client
        .route_open_target("tool_provider", "context", ROOT, "opencode", "s1")
        .await
        .expect("context stays routable");
    assert_eq!(
        request_served_by(&mut client, channel, epoch).await,
        "context"
    );

    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn a_closed_route_handle_cannot_dispatch_to_stale_child_ownership() {
    let (primary, secondary, tertiary) = fake_trio();
    let composite = StaticComposite::new(primary.clone(), secondary.clone(), tertiary.clone())
        .expect("distinct ids");
    let host = support::CompositeTestHost::start(composite, |_config| {}).await;
    let mut client = host.client().await;

    let (channel, epoch) = client
        .route_open_target(
            "management_surface",
            "model_execution",
            ROOT,
            "opencode",
            "s1",
        )
        .await
        .expect("model_execution binds");
    client
        .send_frame(
            raw_client::TY_GOODBYE,
            raw_client::FLAGS_PURE_HEADER,
            channel,
            epoch,
            0,
            &[],
        )
        .await
        .expect("route goodbye");
    let deadline = tokio::time::Instant::now() + BUDGET;
    loop {
        if tertiary
            .events()
            .iter()
            .any(|event| matches!(event, Ev::RouteGone(_)))
        {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "route-gone did not complete"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    // The stale handle must be refused at the host, not routed to any child.
    let corr = client.next_corr();
    client
        .send_frame(
            raw_client::TY_REQUEST,
            raw_client::FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            b"{}",
        )
        .await
        .expect("send stale request");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.error_code(), "unknown_channel");
    for component in [&primary, &secondary, &tertiary] {
        assert!(
            !component
                .events()
                .iter()
                .any(|event| matches!(event, Ev::Request(_))),
            "{} must not serve the stale handle",
            component.id
        );
    }

    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn shutdown_runs_after_route_cleanup_and_orders_children() {
    let (primary, secondary, tertiary) = fake_trio();
    let composite = StaticComposite::new(primary.clone(), secondary.clone(), tertiary.clone())
        .expect("distinct ids");
    let host = support::CompositeTestHost::start(composite, |_config| {}).await;
    let mut client = host.client().await;

    for (kind, module) in [
        ("tool_provider", "context"),
        ("management_surface", "local_embeddings"),
        ("management_surface", "model_execution"),
    ] {
        client
            .route_open_target(kind, module, ROOT, "opencode", "s1")
            .await
            .expect("route binds");
    }

    host.shutdown().await.expect("graceful shutdown");

    for component in [&primary, &secondary, &tertiary] {
        let events = component.events();
        let gone = events
            .iter()
            .position(|event| matches!(event, Ev::RouteGone(_)))
            .expect("route-gone recorded");
        let shutdown = events
            .iter()
            .position(|event| *event == Ev::Shutdown)
            .expect("shutdown recorded");
        assert!(
            gone < shutdown,
            "{}: route cleanup precedes shutdown",
            component.id
        );
        assert_eq!(
            events
                .iter()
                .filter(|event| **event == Ev::Shutdown)
                .count(),
            1,
            "{}: shutdown runs exactly once",
            component.id
        );
    }
    // The composite drains ModelExecution before LocalEmbeddings before the primary.
    let timeline = primary.timeline();
    let shutdown_at = |id: &str| {
        timeline
            .iter()
            .position(|(component, event)| *component == id && *event == Ev::Shutdown)
            .expect("shutdown recorded in the shared timeline")
    };
    assert!(
        shutdown_at("model_execution") < shutdown_at("local_embeddings"),
        "model_execution shuts down before local_embeddings"
    );
    assert!(
        shutdown_at("local_embeddings") < shutdown_at("context"),
        "local_embeddings shuts down before the primary"
    );
}

#[tokio::test]
async fn health_aggregates_with_deterministic_precedence() {
    let (primary, secondary, tertiary) = fake_trio();
    let composite = StaticComposite::new(primary.clone(), secondary.clone(), tertiary.clone())
        .expect("distinct ids");

    let report = composite.health().await;
    assert_eq!(report.status, HealthStatus::Ok);

    tertiary.set_health(HealthStatus::Degraded, "model_execution degraded");
    let report = composite.health().await;
    assert_eq!(report.status, HealthStatus::Degraded);
    assert_eq!(report.detail.as_deref(), Some("model_execution degraded"));

    // Equal optional severities always report the earlier catalog entry.
    secondary.set_health(HealthStatus::Degraded, "local_embeddings degraded");
    let report = composite.health().await;
    assert_eq!(
        report.detail.as_deref(),
        Some("local_embeddings degraded"),
        "local_embeddings wins the tie against model_execution deterministically"
    );

    tertiary.set_health(HealthStatus::Failing, "model_execution failing");
    let report = composite.health().await;
    assert_eq!(report.status, HealthStatus::Failing);
    assert_eq!(report.detail.as_deref(), Some("model_execution failing"));

    primary.set_health(HealthStatus::Failing, "primary failing");
    let report = composite.health().await;
    assert_eq!(
        report.detail.as_deref(),
        Some("primary failing"),
        "the mandatory component wins severity ties"
    );
}

#[tokio::test]
async fn duplicate_component_ids_are_refused_at_construction() {
    let left = FakeComponent::new("context", "tool_provider");
    let middle = FakeComponent::new("context", "management_surface");
    let right = FakeComponent::new("model_execution", "management_surface");
    assert!(StaticComposite::new(left, middle, right).is_err());

    let left = FakeComponent::new("context", "tool_provider");
    let middle = FakeComponent::new("local_embeddings", "management_surface");
    let right = FakeComponent::new("local_embeddings", "management_surface");
    assert!(StaticComposite::new(left, middle, right).is_err());

    let left = FakeComponent::new("context", "tool_provider");
    let middle = FakeComponent::new("local_embeddings", "management_surface");
    let right = FakeComponent::new("context", "management_surface");
    assert!(StaticComposite::new(left, middle, right).is_err());
}

struct BadManifestHandler {
    manifests: Vec<ManifestSnapshot>,
}

impl HostHandler for BadManifestHandler {
    fn manifests(&self) -> Vec<ManifestSnapshot> {
        self.manifests.clone()
    }

    async fn initialize(&self, _init: HostInit) -> Result<(), InitError> {
        Ok(())
    }

    async fn bind(
        &self,
        _route: RouteHandle,
        _target: RouteTarget,
        _identity: RouteIdentity,
    ) -> BindOutcome {
        BindOutcome::Accept
    }

    async fn handle(&self, _ctx: RequestCtx) -> RequestOutcome {
        RequestOutcome::error("internal_error", "unreachable")
    }

    async fn route_gone(&self, _route: RouteHandle) {}

    async fn health(&self) -> HealthReport {
        HealthReport::ok()
    }

    async fn shutdown(&self) {}
}

fn manifest(module_id: &str, roles: &[&str]) -> ManifestSnapshot {
    ManifestSnapshot {
        module_id: module_id.to_owned(),
        module_version: "0.0.1".to_owned(),
        provides: roles
            .iter()
            .map(|role| serde_json::json!({"role": role}))
            .collect(),
        control_ops: Vec::new(),
    }
}

async fn expect_init_failure(manifests: Vec<ManifestSnapshot>) {
    let data_root = tempfile::tempdir().expect("temp data root");
    let publication = support::connection_file(data_root.path());
    let config = HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        ..Default::default()
    };
    let result = host_runtime::run(
        BadManifestHandler { manifests },
        config,
        CancellationToken::new(),
    )
    .await;
    assert!(
        matches!(result, Err(HostError::InitFailed(_))),
        "invalid manifest sets must fail before publication"
    );
    assert!(!publication.exists(), "invalid manifests must not publish");
}

#[tokio::test]
async fn invalid_manifest_sets_fail_before_publication() {
    expect_init_failure(Vec::new()).await;
    expect_init_failure(vec![
        manifest("a", &["tool_provider"]),
        manifest("b", &["management_surface"]),
        manifest("c", &["management_surface"]),
        manifest("d", &["management_surface"]),
    ])
    .await;
    expect_init_failure(vec![
        manifest("dup", &["tool_provider"]),
        manifest("dup", &["management_surface"]),
    ])
    .await;
    expect_init_failure(vec![manifest("a", &["mystery_role"])]).await;
    expect_init_failure(vec![manifest("a", &["tool_provider", "tool_provider"])]).await;
    expect_init_failure(vec![manifest("a", &[])]).await;
    expect_init_failure(vec![manifest("a", &["management_surface"])]).await;
}

/// The child panics during shutdown; the composite drains every later child before surfacing the failure.
struct PanickingShutdownChild {
    id: &'static str,
    shutdown_entered: Arc<AtomicBool>,
}

impl CompositeComponent for PanickingShutdownChild {
    fn manifest(&self) -> ManifestSnapshot {
        ManifestSnapshot {
            module_id: self.id.to_owned(),
            module_version: "0.0.1".to_owned(),
            provides: vec![serde_json::json!({"role": "management_surface"})],
            control_ops: Vec::new(),
        }
    }

    async fn bind(&self, _route: RouteHandle, _identity: RouteIdentity) -> BindOutcome {
        BindOutcome::Accept
    }

    async fn handle(&self, _ctx: RequestCtx) -> RequestOutcome {
        RequestOutcome::error("internal_error", "unreachable")
    }

    async fn route_gone(&self, _route: RouteHandle) {}

    async fn health(&self) -> HealthReport {
        HealthReport::ok()
    }

    async fn shutdown(&self) -> Result<(), ShutdownError> {
        self.shutdown_entered.store(true, Ordering::SeqCst);
        panic!("SECRET-SHUTDOWN-PAYLOAD-51ab");
    }
}

impl SecondaryComponent for PanickingShutdownChild {
    async fn initialize(&self) -> Result<(), InitError> {
        Ok(())
    }
}

#[tokio::test]
async fn a_panicking_model_execution_shutdown_still_drains_later_children_and_redacts() {
    let (primary, secondary, _tertiary) = fake_trio();
    let shutdown_entered = Arc::new(AtomicBool::new(false));
    let model_execution = PanickingShutdownChild {
        id: "model_execution",
        shutdown_entered: Arc::clone(&shutdown_entered),
    };
    let composite = StaticComposite::new(primary.clone(), secondary.clone(), model_execution)
        .expect("distinct ids");

    let joined = tokio::spawn(async move { composite.shutdown().await }).await;
    let err = joined.expect_err("the composite must surface the model_execution failure");
    assert!(err.is_panic(), "the surfaced failure is a panic");
    let payload = err.into_panic();
    let message = payload
        .downcast_ref::<String>()
        .expect("composed failure message")
        .clone();
    assert_eq!(
        message, "model_execution shutdown panicked",
        "one deterministic redacted failure"
    );
    assert!(shutdown_entered.load(Ordering::SeqCst));
    // ModelExecution drains first, so both later children must still have drained.
    assert!(
        secondary.events().contains(&Ev::Shutdown),
        "local_embeddings must drain despite the model_execution panic"
    );
    assert!(
        primary.events().contains(&Ev::Shutdown),
        "the primary must drain despite the model_execution panic"
    );
}

#[tokio::test]
async fn an_erroring_model_execution_shutdown_still_drains_later_children_and_redacts() {
    let (primary, secondary, tertiary) = fake_trio();
    tertiary.fail_shutdown("SECRET-DETAIL-77");
    let composite = StaticComposite::new(primary.clone(), secondary.clone(), tertiary.clone())
        .expect("distinct ids");

    let joined = tokio::spawn(async move { composite.shutdown().await }).await;
    let err = joined.expect_err("the composite must surface the model_execution failure");
    assert!(err.is_panic());
    let payload = err.into_panic();
    let message = payload
        .downcast_ref::<String>()
        .expect("composed failure message")
        .clone();
    assert!(
        !message.contains("SECRET-DETAIL-77"),
        "the typed error detail must be redacted: {message}"
    );
    assert_eq!(
        message,
        "model_execution shutdown failed (16 bytes of detail redacted)"
    );
    for component in [&primary, &secondary, &tertiary] {
        assert!(
            component.events().contains(&Ev::Shutdown),
            "{} must drain despite the model_execution error",
            component.id
        );
    }
}

#[tokio::test]
async fn a_child_shutdown_failure_makes_the_host_incarnation_non_graceful() {
    let (primary, secondary, tertiary) = fake_trio();
    tertiary.fail_shutdown("late model_execution cleanup fault");
    let composite =
        StaticComposite::new(primary.clone(), secondary.clone(), tertiary).expect("distinct ids");
    let host = support::CompositeTestHost::start(composite, |_config| {}).await;

    // The composite surfaces a collected shutdown failure only after every child drains.
    // The host marks the incarnation non-graceful while retaining the instance fence.
    let result = host.shutdown().await;
    assert!(
        matches!(result, Err(HostError::LifecycleFatal(_))),
        "a child shutdown failure must not report graceful completion: {result:?}"
    );
    for component in [&primary, &secondary] {
        assert!(
            component.events().contains(&Ev::Shutdown),
            "{} must still drain",
            component.id
        );
    }
}

/// The child panics during health probing; the composite reports the fault instead of unwinding into the host's fatal path.
/// The composite reports a child health-probe panic instead of unwinding into the host's fatal path.
struct PanickingHealthChild {
    id: &'static str,
    health_entered: Arc<AtomicBool>,
}

impl CompositeComponent for PanickingHealthChild {
    fn manifest(&self) -> ManifestSnapshot {
        ManifestSnapshot {
            module_id: self.id.to_owned(),
            module_version: "0.0.1".to_owned(),
            provides: vec![serde_json::json!({"role": "management_surface"})],
            control_ops: Vec::new(),
        }
    }

    async fn bind(&self, _route: RouteHandle, _identity: RouteIdentity) -> BindOutcome {
        BindOutcome::Accept
    }

    async fn handle(&self, _ctx: RequestCtx) -> RequestOutcome {
        RequestOutcome::error("internal_error", "unreachable")
    }

    async fn route_gone(&self, _route: RouteHandle) {}

    async fn health(&self) -> HealthReport {
        self.health_entered.store(true, Ordering::SeqCst);
        panic!("child health panic");
    }

    async fn shutdown(&self) -> Result<(), ShutdownError> {
        Ok(())
    }
}

impl SecondaryComponent for PanickingHealthChild {
    async fn initialize(&self) -> Result<(), InitError> {
        Ok(())
    }
}

#[tokio::test]
async fn a_panicking_optional_child_health_reports_failing_without_skipping_other_children() {
    let (primary, secondary, _tertiary) = fake_trio();
    let health_entered = Arc::new(AtomicBool::new(false));
    let composite = StaticComposite::new(
        primary.clone(),
        secondary.clone(),
        PanickingHealthChild {
            id: "model_execution",
            health_entered: Arc::clone(&health_entered),
        },
    )
    .expect("distinct ids");

    let report = composite.health().await;
    assert!(health_entered.load(Ordering::SeqCst));
    assert_eq!(report.status, HealthStatus::Failing);
    assert_eq!(
        report.detail.as_deref(),
        Some("model_execution health check panicked")
    );

    // The composite continues polling other children after ModelExecution's health probe panics.
    // severity.
    secondary.set_health(HealthStatus::Degraded, "local_embeddings degraded");
    let report = composite.health().await;
    assert_eq!(
        report.detail.as_deref(),
        Some("model_execution health check panicked"),
        "the caught fault outranks a merely degraded sibling"
    );

    primary.set_health(HealthStatus::Failing, "primary failing");
    let report = composite.health().await;
    assert_eq!(
        report.detail.as_deref(),
        Some("primary failing"),
        "the mandatory component still wins severity ties"
    );

    // The secondary slot runs its own probe boundary, so a panic there must be caught the same way.
    let (primary, _secondary, tertiary) = fake_trio();
    let health_entered = Arc::new(AtomicBool::new(false));
    let composite = StaticComposite::new(
        primary.clone(),
        PanickingHealthChild {
            id: "local_embeddings",
            health_entered: Arc::clone(&health_entered),
        },
        tertiary,
    )
    .expect("distinct ids");

    let report = composite.health().await;
    assert!(health_entered.load(Ordering::SeqCst));
    assert_eq!(report.status, HealthStatus::Failing);
    assert_eq!(
        report.detail.as_deref(),
        Some("local_embeddings health check panicked")
    );
}
