//! Capture on the route of a contract host. The portable gateway opens it under the harness `cli`, and the host runs the
//! work that it takes on a model of its own. Beside it, what the daemon counts of the work of a plugin's route.

use super::memory_off_tests::set_archive;
use super::*;
use crate::config::{CaptureModels, StatementReadingConfig};
use crate::memory_capture::{
    CAPTURE_SYSTEM_PROMPT, STATEMENT_CHANGE_SYSTEM_PROMPT, STATEMENT_READING_SYSTEM_PROMPT,
};

const STATED: &str = "Use port 4321 for staging.";
const STATED_BY_THE_USER: &str = "User stated: Use port 4321 for staging.";

/// One route of a session, with the calls that its client makes.
struct Host<'h> {
    handler: &'h Handler,
    route: u16,
    session: String,
}

impl<'h> Host<'h> {
    fn bind(handler: &'h Handler, route: u16, binding: SessionBinding) -> Self {
        let session = binding.session.clone();
        handler.bind_route(test_route(route), binding);
        Self {
            handler,
            route,
            session,
        }
    }

    fn request(&self, method: &str, fields: Value) -> Value {
        let mut request = json!({"method": method, "session_id": self.session});
        let fields = fields.as_object().unwrap().clone();
        request.as_object_mut().unwrap().extend(fields);
        request
    }

    async fn offer(&self, id: &str, role: &str, text: &str) -> Value {
        let messages = json!({"messages": [{"id": id, "role": role, "text": text}]});
        let request = self.request("memory.capture", messages);
        let route = test_route(self.route);
        tool_body(self.handler.handle_memory_capture(route, &request).await)
    }

    async fn next(&self) -> Value {
        let request = self.request("memory.capture.next", json!({}));
        let route = test_route(self.route);
        tool_body(
            self.handler
                .handle_native_capture_next(route, &request)
                .await,
        )
    }

    async fn work(&self) -> Value {
        let work = self.next().await;
        assert_eq!(work["state"], "work", "{}: {work}", self.session);
        work
    }

    async fn submit(&self, fields: Value) -> PreparedOutcome {
        let request = self.request("memory.capture.submit", fields);
        let route = test_route(self.route);
        self.handler
            .handle_native_capture_submit(route, &request)
            .await
    }

    /// Answers `work` with `output`, and names a model where the work did.
    async fn answer(&self, work: &Value, output: &Value) -> Value {
        let mut fields = json!({"lease": work["lease"], "output": output.to_string()});
        if let Some(model) = work.get("model") {
            fields["model"] = model.clone();
        }
        tool_body(self.submit(fields).await)
    }
}

fn binding_of(project: &Path, harness: &str, session: &str) -> SessionBinding {
    SessionBinding {
        session: session.to_owned(),
        ..capture_binding(project, harness)
    }
}

async fn handler_on_a_kernel() -> (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    handler_with_store_and_kernel(Arc::default(), default_test_config()).await
}

fn prompt_of(work: &Value) -> Value {
    serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap()
}

/// The most that the portable contract says a piece of this build holds: the bytes of `system`, the bytes of `prompt` and
/// the output tokens, in the order of its sentence.
fn stated_ceilings() -> [u64; 3] {
    let document = include_str!("../../../docs/portable-contract.md");
    let document = document.split_whitespace().collect::<Vec<_>>().join(" ");
    let (_, stated) = (document.split_once("A piece of this build holds at most "))
        .expect("the sentence on the size of a piece");
    let (stated, _) = stated.split_once(". ").expect("the sentence's end");
    let figure = |word: &str| word.replace(',', "").parse().ok();
    let figures: Vec<u64> = stated.split(' ').filter_map(figure).collect();
    figures.try_into().expect("three figures")
}

/// The text of each message that `work` holds, in their order.
fn texts(work: &Value) -> Vec<String> {
    let messages = prompt_of(work)["messages"].clone();
    let messages = messages.as_array().unwrap().iter();
    messages
        .map(|message| message["text"].as_str().unwrap().to_owned())
        .collect()
}

/// The answer that takes `memories` out of each message of `work`.
fn extraction(work: &Value, memories: Value) -> Value {
    let prompt = prompt_of(work);
    let messages = prompt["messages"].as_array().unwrap().iter();
    let decisions: Vec<Value> = messages
        .map(|message| json!({"message_id": message["id"], "memories": memories}))
        .collect();
    json!({"version": 1, "decisions": decisions})
}

/// A memory of the words `quote`, which the answer says that the user spoke.
fn said_by_the_user(quote: &str) -> Value {
    json!([{"category": "CONFIG_VALUES", "content": quote, "quote": quote, "speaker": "user"}])
}

/// The payload of each memory that the search of `project` serves to `principal`.
fn served(
    handler: &Handler,
    project: &Path,
    principal: Option<&str>,
) -> Vec<kernel::DecisionPayload> {
    let read = kernel_routes::read::read_visible(
        &handler.kernel.kernel_store().unwrap(),
        &kernel_routes::ProjectBinding::new(project).read_by(principal),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("memory"),
    );
    let decisions = read.unwrap().decisions.into_values();
    decisions.map(|decision| decision.payload).collect()
}

/// The text of each memory that every reader of `project` is served.
fn summaries(handler: &Handler, project: &Path) -> Vec<String> {
    let served = served(handler, project, None).into_iter();
    served.map(|payload| payload.summary).collect()
}

/// The model that the rationale of each of these memories names.
fn models_of(handler: &Handler, project: &Path) -> Vec<Value> {
    let served = served(handler, project, None).into_iter();
    served
        .map(|payload| {
            let rationale: Value = serde_json::from_str(&payload.rationale).unwrap();
            rationale["model"].clone()
        })
        .collect()
}

fn sql(store: &MemoryStore, statement: &str) {
    store.execute_tag_sql_for_test(statement).unwrap();
}

/// The text that the queue holds of each source, in the order in which they came.
fn held_texts(store: &MemoryStore) -> Vec<String> {
    let read = store.with_conn_for_test(|conn| {
        conn.prepare("SELECT text FROM memory_capture_jobs ORDER BY rowid")?
            .query_map([], |row| row.get(0))?
            .collect()
    });
    read.unwrap()
}

/// Has the user's file name `models` at each look, until the last of them is left.
fn users_file(handler: &Handler, models: impl IntoIterator<Item = CaptureModels>) {
    *handler.named_models.lock().unwrap() = models.into_iter().collect();
}

fn named(chain: &[&str], reading: &StatementReadingConfig) -> CaptureModels {
    CaptureModels::Named {
        chain: chain.iter().map(|&model| model.to_owned()).collect(),
        reading: reading.clone(),
        reviewers: Vec::new(),
    }
}

fn reads_statements() -> StatementReadingConfig {
    StatementReadingConfig {
        enabled: true,
        model: Some("reader/model".to_owned()),
        changes: true,
    }
}

/// Answers the work of `host` until its queue gives none, which is three requests at the most. The first message states a rule and the second takes it back.
/// Returns what each work asked with the model that it named, and the answer behind the last one.
async fn drain(host: &Host<'_>) -> (Vec<(&'static str, Option<String>)>, Value) {
    let mut asked = Vec::new();
    loop {
        let work = host.next().await;
        if work["state"] != "work" {
            return (asked, work);
        }
        assert!(asked.len() < 3, "asked again: {asked:?}, {work}");
        let (kind, output) = match work["system"].as_str().unwrap() {
            STATEMENT_READING_SYSTEM_PROMPT => {
                let quote = "squash before merging";
                let states = !prompt_of(&work)["message"]
                    .as_str()
                    .unwrap()
                    .contains("from now on");
                let statement = json!({"quote": quote, "holds": "lasting", "speaker": "user", "category": "PROJECT_RULES"});
                let statements = if states { vec![statement] } else { Vec::new() };
                ("reading", json!({"statements": statements}))
            }
            STATEMENT_CHANGE_SYSTEM_PROMPT => ("changes", json!({"changes": []})),
            CAPTURE_SYSTEM_PROMPT => ("extraction", extraction(&work, json!([]))),
            other => panic!("no such work: {other}"),
        };
        // Each kind of work keeps to what the contract states of a piece: the three instructions and the three allowances.
        let held = |member: &str| work[member].as_str().unwrap().len() as u64;
        let tokens = work["max_output_tokens"].as_u64().unwrap();
        let sizes = [held("system"), held("prompt"), tokens];
        let within = (sizes.iter().zip(stated_ceilings())).all(|(size, most)| *size <= most);
        assert!(within, "{kind}: {sizes:?}");
        let model = work.as_object().unwrap().get("model");
        asked.push((kind, model.map(|model| model.as_str().unwrap().to_owned())));
        let taken = host.answer(&work, &output).await;
        assert_eq!(taken["state"], "processed", "{kind}: {taken}");
    }
}

/// Alone here: a lease without a chain, work without the member `model` for each kind of request, and a submit without
/// one that is taken. The rationale of a stored statement names the model that extracted it, and holds the empty string
/// for a host's. The plugin beside it gets no lease without a chain, and each of its requests names its model.
#[tokio::test]
async fn a_hosts_work_waits_for_no_chain_and_names_no_model() {
    let off = StatementReadingConfig::default();
    for (chain, reading) in [
        (&[][..], off.clone()),
        (&["chain/model"], off),
        (&[], reads_statements()),
        (&["chain/model"], reads_statements()),
    ] {
        for harness in [OBSERVATIONAL_HARNESS, "pi"] {
            let case = format!("{harness}, {chain:?}, {reading:?}");
            let (handler, _store, _dir, project) = handler_on_a_kernel().await;
            let mut binding = binding_of(&project, harness, "ses");
            binding.config.model_chain = chain.iter().map(|&model| model.to_owned()).collect();
            binding.config.statement_reading = reading.clone();
            users_file(&handler, [named(chain, &reading)]);
            let host = Host::bind(&handler, 7, binding);
            let is_host = harness == OBSERVATIONAL_HARNESS;
            for (id, text, kinds) in [
                (
                    "m1",
                    "House rules:\n- squash before merging",
                    &["reading", "extraction"][..],
                ),
                (
                    "m2",
                    "no squash before merging from now on",
                    &["reading", "changes", "extraction"],
                ),
            ] {
                let offered = host.offer(id, "user", text).await;
                assert_eq!(offered["state"], "accepted", "{case}: {offered}");
                let (asked, last) = drain(&host).await;
                if chain.is_empty() && !is_host {
                    assert_eq!(asked, [], "{case}");
                    assert_eq!(last["state"], "pending", "{case}: {last}");
                    continue;
                }
                let model_of = |kind: &str| match kind {
                    _ if is_host => None,
                    "extraction" => Some("chain/model".to_owned()),
                    _ => Some("reader/model".to_owned()),
                };
                let kinds = kinds
                    .iter()
                    .filter(|kind| reading.enabled || **kind == "extraction");
                let expected: Vec<_> = kinds.map(|&kind| (kind, model_of(kind))).collect();
                assert_eq!(asked, expected, "{case}, {id}");
                assert_eq!(last["state"], "ready", "{case}: {last}");
                if id == "m1" && reading.enabled {
                    let extracted_by = if is_host { "" } else { "chain/model" };
                    assert_eq!(models_of(&handler, &project), [extracted_by], "{case}");
                }
            }
        }
    }
}

/// Alone here: the user's file binds work that names no model. It turns the statement reading off while the reading is
/// made ready, so the reading goes to nobody, and the next request is the extraction. With capture off no message, no
/// answer and no request is taken.
#[tokio::test]
async fn the_users_switches_bind_work_that_names_no_model() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let mut binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
    binding.config.statement_reading = reads_statements();
    let host = Host::bind(&handler, 7, binding);
    let offered = host.offer("m1", "user", STATED).await;
    assert_eq!(offered["state"], "accepted", "{offered}");
    let off = StatementReadingConfig::default();
    users_file(
        &handler,
        [named(&[], &reads_statements()), named(&[], &off)],
    );
    let withheld = host.next().await;
    assert_eq!(withheld["state"], "pending", "{withheld}");
    let work = host.work().await;
    assert_eq!(work["system"], CAPTURE_SYSTEM_PROMPT);

    handler.capture_yeses.store(0, Ordering::SeqCst);
    let refused = host
        .offer("m2", "user", "Production listens on 8080.")
        .await;
    assert_eq!(refused, json!({"state": "disabled"}));
    let answered = host
        .answer(&work, &extraction(&work, said_by_the_user(STATED)))
        .await;
    assert_eq!(answered, json!({"state": "disabled"}));
    assert_eq!(host.next().await, json!({"state": "disabled"}));
    assert_eq!(summaries(&handler, &project), [""; 0]);
    assert_eq!(held_texts(&store), [STATED]);
}

/// Alone here: the same for the change reading, which the user's file turns off while the reading ahead of it stays on.
#[tokio::test]
async fn a_change_reading_goes_to_no_host_behind_the_users_no() {
    let (handler, _store, _dir, project) = handler_on_a_kernel().await;
    let mut binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
    binding.config.statement_reading = reads_statements();
    let host = Host::bind(&handler, 7, binding);
    host.offer("m1", "user", "House rules:\n- squash before merging")
        .await;
    drain(&host).await;
    host.offer("m2", "user", "no squash before merging from now on")
        .await;
    let reading = host.work().await;
    assert_eq!(reading["system"], STATEMENT_READING_SYSTEM_PROMPT);
    host.answer(&reading, &json!({"statements": []})).await;
    let no_changes = StatementReadingConfig {
        changes: false,
        ..reads_statements()
    };
    users_file(
        &handler,
        [named(&[], &reads_statements()), named(&[], &no_changes)],
    );
    let withheld = host.next().await;
    assert_eq!(withheld["state"], "pending", "{withheld}");
    assert_eq!(host.work().await["system"], CAPTURE_SYSTEM_PROMPT);
}

/// Alone here: the capture switch of the route itself. A second route of the host's session whose configuration has memory,
/// the promotion or the consent off takes no part, gets no work and stores no result, also under a lease that the first
/// route took while its switch was on: each call answers `disabled`. The first route's lease stands behind it, and on a
/// plugin's route it has ended. `kernel.commit` commits on a host's route whose memory
/// is off, and capture does not.
#[tokio::test]
async fn a_hosts_route_whose_capture_is_off_takes_no_part_and_stores_no_result() {
    type TurnOff = fn(&mut DaemonConfig);
    let switches: [(&str, TurnOff); 4] = [
        ("memory", |config| config.memory_enabled = false),
        ("promotion", |config| config.auto_promote = false),
        ("consent", |config| config.memory_auto_capture = false),
        ("a plugin's", |config| config.memory_auto_capture = false),
    ];
    for (switch, turn_off) in switches {
        let (handler, store, _dir, project) = handler_on_a_kernel().await;
        let (harness, left) = match switch {
            "a plugin's" => ("pi", "stale"),
            _ => (OBSERVATIONAL_HARNESS, "processed"),
        };
        let mut binding = binding_of(&project, harness, "ses");
        let on = Host::bind(&handler, 7, binding.clone());
        on.offer("m1", "user", STATED).await;
        let work = on.work().await;
        turn_off(&mut binding.config);
        let off = Host::bind(&handler, 8, binding);
        let disabled = json!({"state": "disabled"});
        let refused = off.offer("m2", "user", "Production listens on 8080.").await;
        assert_eq!(refused, disabled, "{switch}");
        assert_eq!(off.next().await, disabled, "{switch}");
        let output = extraction(&work, said_by_the_user(STATED));
        assert_eq!(off.answer(&work, &output).await, disabled, "{switch}");
        assert_eq!(summaries(&handler, &project), [""; 0], "{switch}");
        assert_eq!(held_texts(&store), [STATED], "{switch}");
        assert_eq!(on.answer(&work, &output).await["state"], left, "{switch}");
    }
}

/// Alone here: a look at the user's file gets no answer in time. Nothing is queued, stored or handed out behind it. On a
/// host's route each call answers `unavailable` and the lease stands, so the same result is taken once the file answers, and
/// no later than the lease's first end. A `work` that met such a look at its second counts as no attempt. On
/// a plugin's route it answers as a no does, and the lease has ended.
#[tokio::test]
async fn a_look_that_gets_no_answer_is_no_no_to_a_host_and_leaves_its_lease() {
    use crate::memory_capture::{UserConsent, switch::CaptureWord};
    for (harness, word, then, stored) in [
        (
            OBSERVATIONAL_HARNESS,
            "unavailable",
            "processed",
            &[STATED_BY_THE_USER][..],
        ),
        ("pi", "disabled", "stale", &[]),
    ] {
        let (mut handler, store, _dir, project) = handler_on_a_kernel().await;
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        let looks_answered = Arc::new(AtomicUsize::new(usize::MAX));
        let (answers, of_the_file) = (Arc::clone(&looks_answered), core.capture_consent.clone());
        core.capture_consent = UserConsent::of(move || {
            let left = |looks: usize| looks.checked_sub(1);
            match answers.try_update(Ordering::SeqCst, Ordering::SeqCst, left) {
                Ok(_) => of_the_file.word(),
                Err(_) => CaptureWord::Unanswered,
            }
        });
        let host = Host::bind(&handler, 7, binding_of(&project, harness, "ses"));
        host.offer("m1", "user", STATED).await;
        let work = host.work().await;
        let output = extraction(&work, said_by_the_user(STATED));
        looks_answered.store(0, Ordering::SeqCst);
        let refused = json!({ "state": word });
        assert_eq!(
            host.offer("m2", "user", "Production listens on 8080.")
                .await,
            refused
        );
        assert_eq!(host.answer(&work, &output).await, refused);
        assert_eq!(held_texts(&store), [STATED]);
        assert_eq!(summaries(&handler, &project), [""; 0]);
        looks_answered.store(usize::MAX, Ordering::SeqCst);
        assert_eq!(host.answer(&work, &output).await["state"], then);
        assert_eq!(summaries(&handler, &project), stored);
        host.offer("m3", "user", "Production listens on 8080.")
            .await;
        for ahead_of_the_silence in [0, 1] {
            looks_answered.store(ahead_of_the_silence, Ordering::SeqCst);
            assert_eq!(host.next().await, refused, "{ahead_of_the_silence}");
        }
        let key = capture_key(&project);
        let queued = store.pending_memory_captures(&key, harness, i64::MAX);
        assert_eq!(queued.unwrap().last().unwrap().attempts, 0);

        looks_answered.store(usize::MAX, Ordering::SeqCst);
        let work = host.work().await;
        let ages = |seconds| {
            let mut leases = handler.native_capture.lock().unwrap();
            leases.age_leases_for_test(Duration::from_secs(seconds));
        };
        ages(100);
        looks_answered.store(0, Ordering::SeqCst);
        assert_eq!(host.answer(&work, &output).await, refused);
        looks_answered.store(usize::MAX, Ordering::SeqCst);
        ages(80);
        assert_eq!(host.answer(&work, &output).await["state"], "stale");
    }
}

type Hook = Box<dyn FnOnce() + Send>;

/// A look at the user's file that waits at a gate: the next one, once a hook stands here. Each other look answers at once.
struct HeldLook(Arc<Mutex<Option<Hook>>>);

impl HeldLook {
    /// The held look answers as the file does, or gives no answer where `is_answered` does not hold.
    fn of(handler: &mut Handler, is_answered: bool) -> Self {
        use crate::memory_capture::{UserConsent, switch::CaptureWord};
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        let held = Self(Arc::default());
        let (hook, of_the_file) = (Arc::clone(&held.0), core.capture_consent.clone());
        core.capture_consent = UserConsent::of(move || {
            let hook = hook.lock().unwrap().take();
            let is_held = hook.is_some();
            if let Some(waits) = hook {
                waits();
            }
            if is_held && !is_answered {
                return CaptureWord::Unanswered;
            }
            of_the_file.word()
        });
        held
    }

    /// What `first` answers, held at its look until `meanwhile` has ended, and what that gives. A `first` that makes no look
    /// and a `meanwhile` that waits for it end the test at the watchdog, and the gate lets the look go either way.
    async fn during<A, B>(
        &self,
        first: impl Future<Output = A>,
        meanwhile: impl Future<Output = B>,
    ) -> (A, B) {
        use super::blocking_unit_tests::{BlockingGate, watchdog};
        let (mut gate, hook) = BlockingGate::new();
        *self.0.lock().unwrap() = Some(hook);
        let meanwhile = async {
            gate.wait_entered().await;
            let answer = watchdog(meanwhile).await;
            drop(gate);
            answer
        };
        tokio::join!(first, meanwhile)
    }
}

/// Alone here: a second answer under a lease whose first is still being settled. The first one, an output, is held at its
/// look at the user's file. A `cancelled` under the same lease is dropped meanwhile and answered `pending` with `settling`,
/// so that its sender is not told that it ended the lease. Where the look then says yes, the output is stored and the
/// lease is over. Where the look gets no answer, the lease stands, and the same `cancelled` then ends it: without the
/// member that answer reads as the one of an outcome that was settled.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_answer_under_a_lease_that_is_being_settled_is_dropped_and_says_so() {
    for (is_answered, first, then, stored) in [
        (true, "processed", "stale", &[STATED_BY_THE_USER][..]),
        (false, "unavailable", "pending", &[]),
    ] {
        let (mut handler, _store, _dir, project) = handler_on_a_kernel().await;
        let look = HeldLook::of(&mut handler, is_answered);
        let host = Host::bind(
            &handler,
            7,
            binding_of(&project, OBSERVATIONAL_HARNESS, "ses"),
        );
        host.offer("m1", "user", STATED).await;
        let work = host.work().await;
        let output = extraction(&work, said_by_the_user(STATED));
        let cancelled = || json!({"lease": work["lease"], "error": "cancelled"});
        let second = async { tool_body(host.submit(cancelled()).await) };
        let (settled, dropped) = look.during(host.answer(&work, &output), second).await;
        assert_eq!(dropped, json!({"state": "pending", "settling": true}));
        assert_eq!(settled["state"], first);
        assert_eq!(summaries(&handler, &project), stored);
        assert_eq!(
            tool_body(host.submit(cancelled()).await),
            json!({ "state": then })
        );
    }
}

/// Alone here: what a second answer meets ahead of the first one's settlement. The first is held at its look at the user's
/// file. On a binding of the same names whose capture is off the second is `disabled`, and once the lease has run out it is
/// `stale`: neither is dropped for the first one's sake, so neither holds `settling`. The answer ahead of the two is the
/// control. Rejects a daemon that asks whether the work is taken ahead of the binding's own no or of the lease's end.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bindings_own_no_and_the_leases_end_go_ahead_of_an_answer_that_is_being_settled() {
    let (mut handler, _store, _dir, project) = handler_on_a_kernel().await;
    let look = HeldLook::of(&mut handler, true);
    let mut binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
    let on = Host::bind(&handler, 7, binding.clone());
    binding.config.memory_auto_capture = false;
    let off = Host::bind(&handler, 8, binding);
    on.offer("m1", "user", STATED).await;
    let work = on.work().await;
    let output = extraction(&work, said_by_the_user(STATED));
    let cancelled = async |host: &Host<'_>| {
        let fields = json!({"lease": work["lease"], "error": "cancelled"});
        tool_body(host.submit(fields).await)
    };
    let meanwhile = async {
        let dropped = cancelled(&on).await;
        let of_the_off = cancelled(&off).await;
        let lease = Duration::from_secs(180);
        (handler.native_capture.lock().unwrap()).age_leases_for_test(lease);
        [dropped, of_the_off, cancelled(&on).await]
    };
    let (_, answers) = look.during(on.answer(&work, &output), meanwhile).await;
    let expected = [
        json!({"state": "pending", "settling": true}),
        json!({"state": "disabled"}),
        json!({"state": "stale"}),
    ];
    assert_eq!(answers, expected);
}

/// Alone here: a host's extraction that carries what a reading named. The user turns the reading off, or the change reading
/// alone, while the extraction is made ready. It goes to nobody and counts as no attempt, and the next one stores nothing of
/// what was turned off. With the switches as they were the statement is stored, and the change replaces it. A plugin's
/// extraction goes out with what it carries, as before.
#[tokio::test]
async fn a_hosts_extraction_carries_no_reading_that_the_user_turned_off() {
    const RULE: &str = "User stated: squash before merging";
    const CHANGED: &str = "User stated: no squash before merging from now on";
    let on = reads_statements();
    let no_changes = StatementReadingConfig {
        changes: false,
        ..reads_statements()
    };
    let off = StatementReadingConfig::default();
    let host = OBSERVATIONAL_HARNESS;
    for (harness, turned, behind_the_rule, behind_the_change) in [
        (host, &on, &[RULE][..], &[CHANGED][..]),
        (host, &no_changes, &[RULE], &[RULE]),
        (host, &off, &[], &[]),
        ("pi", &off, &[RULE], &[CHANGED]),
    ] {
        let case = format!("{harness}, {turned:?}");
        let chain: &[&str] = if harness == host {
            &[]
        } else {
            &["test/model"]
        };
        let goes_back = harness == host && turned != &on;
        let (handler, store, _dir, project) = handler_on_a_kernel().await;
        let mut binding = binding_of(&project, harness, "ses");
        binding.config.statement_reading = reads_statements();
        let host = Host::bind(&handler, 7, binding);
        let key = capture_key(&project);
        let extract = async || {
            users_file(&handler, [named(chain, &on), named(chain, turned)]);
            if goes_back {
                let withheld = host.next().await;
                assert_eq!(withheld["state"], "pending", "{case}: {withheld}");
                let queued = store.pending_memory_captures(&key, OBSERVATIONAL_HARNESS, i64::MAX);
                assert_eq!(queued.unwrap()[0].attempts, 0, "{case}");
            }
            let work = host.work().await;
            assert_eq!(work["system"], CAPTURE_SYSTEM_PROMPT, "{case}");
            let taken = host.answer(&work, &extraction(&work, json!([]))).await;
            assert_eq!(taken["state"], "processed", "{case}: {taken}");
            users_file(&handler, [named(chain, &on)]);
        };

        host.offer("m1", "user", "House rules:\n- squash before merging")
            .await;
        let reading = host.work().await;
        let statement = json!({"quote": "squash before merging", "holds": "lasting", "speaker": "user", "category": "PROJECT_RULES"});
        host.answer(&reading, &json!({"statements": [statement]}))
            .await;
        extract().await;
        assert_eq!(summaries(&handler, &project), behind_the_rule, "{case}");
        if behind_the_rule.is_empty() {
            continue;
        }

        let quote = "no squash before merging from now on";
        host.offer("m2", "user", quote).await;
        let reading = host.work().await;
        host.answer(&reading, &json!({"statements": []})).await;
        let changes = host.work().await;
        assert_eq!(changes["system"], STATEMENT_CHANGE_SYSTEM_PROMPT, "{case}");
        let change = json!({"quote": quote, "changes": "s1", "how": "replaces", "speaker": "user", "sure": true});
        host.answer(&changes, &json!({"changes": [change]})).await;
        extract().await;
        assert_eq!(summaries(&handler, &project), behind_the_change, "{case}");
    }
}

/// Alone here: a user's own file with `history_summarizer.disable` leaves a host no extraction, be the key there at the
/// claim or come while the work is made ready. The checkpoint is taken and its text waits, with no attempt counted, and a key
/// that is there at the claim has it write nothing. A file
/// that names no chain and has no such key gives the same host the work.
#[tokio::test]
async fn a_summarizer_that_the_user_turned_off_leaves_a_host_no_extraction() {
    use crate::memory_capture::UserConsent;
    for is_there_at_the_claim in [true, false] {
        let (mut handler, store, dir, project) = handler_on_a_kernel().await;
        let [no_chain, off] = [
            ("no-chain", "{}"),
            ("off", r#"{ "history_summarizer": { "disable": true } }"#),
        ]
        .map(|(name, document)| {
            let home = dir.path().join(name);
            std::fs::create_dir_all(home.join("eidnara")).unwrap();
            std::fs::write(home.join("eidnara/eidnara.jsonc"), document).unwrap();
            home.into_os_string()
        });
        // The file of each look, until the last of them is left.
        let files = Arc::new(Mutex::new(std::collections::VecDeque::from([
            no_chain.clone()
        ])));
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        let base = {
            let files = Arc::clone(&files);
            move || {
                let mut files = files.lock().unwrap();
                let file = files.front().cloned();
                if files.len() > 1 {
                    files.pop_front();
                }
                (file, None)
            }
        };
        core.capture_consent = UserConsent::of_user_file(base, &core.capture_switch).of_capture();
        let mut binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
        binding.config.model_chain = Vec::new();
        let host = Host::bind(&handler, 7, binding);
        let offered = host.offer("m1", "user", STATED).await;
        assert_eq!(offered["state"], "accepted", "{offered}");

        let first = if is_there_at_the_claim {
            &off
        } else {
            &no_chain
        };
        *files.lock().unwrap() = [first.clone(), off.clone()].into();
        if is_there_at_the_claim {
            sql(
                &store,
                "CREATE TRIGGER no_dispatch BEFORE UPDATE ON memory_capture_jobs BEGIN SELECT RAISE(ABORT,'written'); END",
            );
        }
        let withheld = host.next().await;
        sql(&store, "DROP TRIGGER IF EXISTS no_dispatch");
        assert_eq!(withheld["state"], "pending", "{withheld}");
        assert_eq!(withheld.get("lease"), None, "{withheld}");
        let key = capture_key(&project);
        let queued = store.pending_memory_captures(&key, OBSERVATIONAL_HARNESS, i64::MAX);
        let queued: Vec<_> = (queued.unwrap().into_iter())
            .map(|job| (job.text, job.attempts))
            .collect();
        assert_eq!(queued, [(STATED.to_owned(), 0)]);

        *files.lock().unwrap() = [no_chain].into();
        host.work().await;
    }
}

/// Alone here: a submit of an output that names a model for work that named none, be it a string or not, is refused, and the lease
/// stands for the submit without one. With source capture on and no principal named, the
/// memory says that its message has no descriptor, since a host has none to cite.
#[tokio::test]
async fn a_submit_that_names_a_model_is_refused_and_the_lease_stands() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let mut binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
    binding.config.source_capture_enabled = true;
    let host = Host::bind(&handler, 7, binding);
    host.offer("m1", "user", STATED).await;
    let work = host.work().await;
    let output = extraction(&work, said_by_the_user(STATED));
    for model in [json!("test/model"), json!(""), json!(1), Value::Null] {
        let named = json!({"lease": work["lease"], "model": model, "output": output.to_string()});
        let answer = host.submit(named).await;
        assert!(
            matches!(&answer, PreparedOutcome::Error { code, .. } if code == "invalid_params"),
            "{model}"
        );
    }
    assert_eq!(summaries(&handler, &project), [""; 0]);
    let taken = host.answer(&work, &output).await;
    assert_eq!(taken["state"], "processed", "{taken}");
    let stored = served(&handler, &project, None);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].summary, STATED_BY_THE_USER);
    let rationale: Value = serde_json::from_str(&stored[0].rationale).unwrap();
    assert_eq!(rationale["citation"], "descriptor_not_found", "{rationale}");
    assert_eq!(rationale["model"], "", "{rationale}");
    assert_eq!(
        held_texts(&store),
        [""],
        "a source that was read holds no text"
    );
}

/// Alone here: two hosts' sessions of one project share the lease and no source, also of one queued since the start,
/// and where both name one principal. The session that holds no lease answers under the other's token for nothing.
#[tokio::test]
async fn a_sessions_work_is_made_from_its_own_sources_alone() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let of_alice = |session| SessionBinding {
        principal: Some("alice".to_owned()),
        ..binding_of(&project, OBSERVATIONAL_HARNESS, session)
    };
    let bind = |route, session| Host::bind(&handler, route, of_alice(session));
    let (first, second) = (bind(7, "first"), bind(8, "second"));
    let (of_first, of_second) = (
        "The first host builds with make.",
        "The second host uses ninja.",
    );
    first.offer("m1", "user", of_first).await;
    second.offer("m1", "user", of_second).await;
    let waiting = handler.waiting_messages(&store, &of_alice("second"));
    let waiting = waiting.unwrap();
    assert_eq!(
        (&waiting["count"], &waiting["in_other_sessions"]),
        (&json!(2), &json!(1))
    );

    let work = second.work().await;
    assert_eq!(texts(&work), [of_second]);
    assert!(
        !work["prompt"].as_str().unwrap().contains(of_first),
        "{work}"
    );
    let held = first.next().await;
    assert_eq!(held["state"], "pending", "one lease for the queue: {held}");
    let output = extraction(&work, json!([]));
    assert_eq!(
        first.answer(&work, &output).await,
        json!({"state": "stale"}),
        "the lease is its session's, and stands"
    );
    assert_eq!(second.answer(&work, &output).await["state"], "processed");
    let done = second.next().await;
    assert_eq!(
        (&done["state"], &done["pending"]),
        (&json!("ready"), &json!(1)),
        "{done}"
    );
    assert_eq!(texts(&first.work().await), [of_first]);
}

/// Alone here: the window behind one whose sources all go behind the others keeps to the session too. The first session has
/// 32 of these at its head, which its next claim reads past, and behind them a source of each session waits.
#[tokio::test]
async fn a_session_reads_its_own_sources_alone_behind_a_window_that_got_no_answer() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let bind = |route, session| {
        let binding = binding_of(&project, OBSERVATIONAL_HARNESS, session);
        Host::bind(&handler, route, binding)
    };
    let (first, second) = (bind(7, "first"), bind(8, "second"));
    for n in 0..32 {
        let text = format!("Service {n} listens on port 80{n:02}.");
        first.offer(&format!("m{n}"), "user", &text).await;
    }
    sql(
        &store,
        "UPDATE memory_capture_jobs SET attempts=9,last_error='provider_unavailable'",
    );
    let (of_second, of_first) = ("The second host uses ninja.", "The first host uses make.");
    second.offer("fresh", "user", of_second).await;
    first.offer("fresh", "user", of_first).await;
    for (host, own) in [(&first, of_first), (&second, of_second)] {
        let work = host.work().await;
        let prompt = prompt_of(&work);
        let messages = prompt["messages"].as_array().unwrap().iter();
        let texts: Vec<_> = messages.map(|message| message["text"].as_str()).collect();
        assert_eq!(texts, [Some(own)], "{}", host.session);
        let output = extraction(&work, json!([]));
        assert_eq!(host.answer(&work, &output).await["state"], "processed");
    }
}

/// Alone here: a host's lease that ended. Its answer is stale and stores nothing, ahead of a later lease and behind one, and
/// the later lease publishes once, however often its answer comes.
#[tokio::test]
async fn the_answer_under_an_ended_lease_stores_nothing_and_the_later_one_publishes_once() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
    let host = Host::bind(&handler, 7, binding);
    host.offer("m1", "user", STATED).await;
    let first = host.work().await;
    handler.native_capture.lock().unwrap().expire_all_for_test();
    let output = extraction(&first, said_by_the_user(STATED));
    assert_eq!(
        host.answer(&first, &output).await,
        json!({"state": "stale"}),
        "the lease has ended, and no later one stands yet"
    );
    assert_eq!(summaries(&handler, &project), [""; 0]);
    // The first dispatch's wait is over by the end of a lease; the clock does not run here.
    sql(&store, "UPDATE memory_capture_jobs SET retry_at_ms=0");
    let second = host.work().await;
    assert_ne!(first["lease"], second["lease"]);
    let output = extraction(&second, said_by_the_user(STATED));
    assert_eq!(
        host.answer(&first, &output).await,
        json!({"state": "stale"})
    );
    assert_eq!(summaries(&handler, &project), [""; 0]);
    assert_eq!(held_texts(&store), [STATED]);

    let taken = host.answer(&second, &output).await;
    assert_eq!(taken["state"], "processed", "{taken}");
    assert_eq!(
        host.answer(&second, &output).await,
        json!({"state": "stale"})
    );
    assert_eq!(summaries(&handler, &project), [STATED_BY_THE_USER]);
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.completed, status.pending), (1, 0));
}

/// Alone here: an archive that outlasts a host's lease. Under the archive the answer is refused at 100 seconds of the
/// lease and again once its 180 have run out, and behind the restore the same answer is stale and stores nothing; the
/// gateway reads that word as `expired`. An archive that ends at 60 seconds of the lease is the control: it refuses the
/// answer twice as well, and behind its restore, two minutes ahead of the lease's end, the answer is processed, and the
/// statement stands.
#[tokio::test]
async fn the_answer_under_a_lease_that_ran_out_under_an_archive_is_stale_behind_the_restore() {
    for (ages, state, stored) in [
        ([100, 80], "stale", &[][..]),
        ([30, 30], "processed", &[STATED_BY_THE_USER][..]),
    ] {
        let (handler, _store, _dir, project) = handler_on_a_kernel().await;
        let binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
        let host = Host::bind(&handler, 7, binding);
        host.offer("m1", "user", STATED).await;
        let work = host.work().await;
        let output = extraction(&work, said_by_the_user(STATED));
        set_archive(&handler, &project, true).await;
        for seconds in ages {
            let aged = Duration::from_secs(seconds);
            (handler.native_capture.lock().unwrap()).age_leases_for_test(aged);
            let refused = host.answer(&work, &output).await;
            assert_eq!(refused, json!({"state": "disabled"}), "{seconds}");
        }
        assert_eq!(summaries(&handler, &project), [""; 0], "{state}");
        set_archive(&handler, &project, false).await;
        let answered = host.answer(&work, &output).await;
        assert_eq!(answered["state"], state, "{answered}");
        assert_eq!(summaries(&handler, &project), stored, "{state}");
    }
}

/// Alone here: a host's answer lays the words of a message of the role `assistant` to the user, and the memory is the
/// assistant's all the same. The same words in a message of the user's are the user's own.
#[tokio::test]
async fn a_message_of_the_assistant_never_becomes_the_users_statement() {
    for (role, summary) in [
        (
            "assistant",
            "Assistant reported: Use port 4321 for staging.",
        ),
        ("user", STATED_BY_THE_USER),
    ] {
        let (handler, _store, _dir, project) = handler_on_a_kernel().await;
        let binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
        let host = Host::bind(&handler, 7, binding);
        host.offer("m1", role, STATED).await;
        let work = host.work().await;
        let taken = host
            .answer(&work, &extraction(&work, said_by_the_user(STATED)))
            .await;
        assert_eq!(taken["state"], "processed", "{role}: {taken}");
        assert_eq!(summaries(&handler, &project), [summary], "{role}");
    }
}

/// Alone here: how a host's calls end a part. A failure is taken whatever model it names, as a plugin's is. The ninth failure of its model gives the part up with its text, and ten
/// calls that no model answered leave it for an eleventh. Each wait and each rest that the store holds is ended by the
/// test's own step.
#[tokio::test]
async fn nine_failures_of_a_hosts_model_give_a_part_up_and_ten_silent_calls_do_not() {
    for (error, calls, then, held) in [
        ("model_failed", 9, "ready", ""),
        ("provider_unavailable", 10, "work", STATED),
        ("cancelled", 10, "work", STATED),
    ] {
        let (handler, store, _dir, project) = handler_on_a_kernel().await;
        let binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
        let host = Host::bind(&handler, 7, binding);
        host.offer("m1", "user", STATED).await;
        for call in 1..=calls {
            let work = host.next().await;
            assert_eq!(work["state"], "work", "{error}, call {call}: {work}");
            let failed = json!({"lease": work["lease"], "error": error, "model": "hosts/own"});
            let answer = tool_body(host.submit(failed).await);
            assert_eq!(answer["state"], "pending", "{error}, call {call}: {answer}");
            sql(
                &store,
                "UPDATE memory_capture_jobs SET retry_at_ms=0,paused_until_ms=0",
            );
        }
        assert_eq!(held_texts(&store), [held], "{error}");
        assert_eq!(summaries(&handler, &project), [""; 0], "{error}");
        assert_eq!(host.next().await["state"], then, "{error}");
    }
}

/// Alone here: whose answer says something of a source that nobody was reached for. The caller of a host's route runs the
/// work on a model of its own, so an answer that one session's caller got says nothing of what another session's caller
/// can reach, and leaves the silence in doubt: behind two ends without an answer, an
/// answer for the other session's source and a third such end, the source rests for half an hour, and the next answer of
/// its own session ends that rest. On a plugin's route the same steps bring the six hours of a pause, which no answer
/// ends: there one answer speaks for the whole queue. Where the daemon has let go of what it held of the host's source, the
/// answer of its session still counts. Each dispatch's wait is set and ended by the test's own step, and a rest is left
/// as the daemon stored it.
#[tokio::test]
async fn an_answer_of_one_hosts_session_leaves_the_silence_of_anothers_in_doubt() {
    for (harness, rest_minutes) in [(OBSERVATIONAL_HARNESS, 30), ("pi", 6 * 60)] {
        let (handler, store, _dir, project) = handler_on_a_kernel().await;
        let bind = |route, session| {
            let binding = binding_of(&project, harness, session);
            Host::bind(&handler, route, binding)
        };
        let (silent, answered) = (bind(7, "silent"), bind(8, "answered"));
        let end_waits = || sql(&store, "UPDATE memory_capture_jobs SET retry_at_ms=0");
        let nobody_is_reached = async || {
            let work = silent.work().await;
            let failed = json!({"lease": work["lease"], "error": "provider_unavailable"});
            let answer = tool_body(silent.submit(failed).await);
            assert_eq!(answer["state"], "pending", "{harness}: {answer}");
        };
        let answer_for = async |host: &Host<'_>, text: &str| {
            host.offer("answered", "user", text).await;
            let work = host.work().await;
            let taken = host.answer(&work, &extraction(&work, json!([]))).await;
            assert_eq!(taken["state"], "processed", "{harness}: {taken}");
        };
        let key = capture_key(&project);
        let ripe_in = |minutes: i64| {
            let at_ms = now_ms() + minutes * 60 * 1000;
            let ripe = store.pending_memory_captures_for(&key, harness, at_ms, Some("silent"));
            ripe.unwrap().len()
        };

        silent.offer("m1", "user", STATED).await;
        nobody_is_reached().await;
        end_waits();
        nobody_is_reached().await;
        // The silent source waits for its dispatch, by the test's own step, so the work of the other session holds that
        // session's part alone, on a plugin's route too.
        let waits_until_ms = now_ms() + 100_000;
        let waits = format!("UPDATE memory_capture_jobs SET retry_at_ms={waits_until_ms}");
        sql(&store, &waits);
        answer_for(&answered, "Production listens on 8080.").await;
        end_waits();
        nobody_is_reached().await;
        assert_eq!(ripe_in(rest_minutes / 2), 0, "{harness}: the source rests");
        let rested = ripe_in(rest_minutes * 3 / 2);
        assert_eq!(rested, 1, "{harness}: for {rest_minutes} minutes");

        // An answer for a further part of the other session ends no rest, of either length.
        answer_for(&answered, "Staging listens on 8081.").await;
        end_waits();
        assert_eq!(ripe_in(0), 0, "{harness}: the other session's answer");
        answer_for(&silent, "The linter is clippy.").await;
        end_waits();
        let ended = usize::from(harness == OBSERVATIONAL_HARNESS);
        assert_eq!(ripe_in(0), ended, "{harness}: its session's answer");
        if ended == 0 {
            continue;
        }
        // Where the daemon holds nothing of the source any more, as behind a start, the store's record stands in for its
        // silent ends, under the same key: the answer of its own session still counts, so its next rest is a pause.
        handler
            .native_capture
            .lock()
            .unwrap()
            .forget_session("silent", &[key.clone()].into());
        for _ in 0..3 {
            nobody_is_reached().await;
            end_waits();
        }
        assert_eq!(ripe_in(3 * 60), 0, "six hours behind its session's answer");
    }
}

/// Alone here: the place of a host's source that rested three times while nobody was answered. It goes behind a newer
/// ripe part of its session. An answer for a part of another session gives it no place back, so the newer part is
/// leased alone; the answer for that part, which is of its own session, does, so the next work leads with it. Each wait
/// and each rest that the store holds is ended by the test's own step.
#[tokio::test]
async fn a_hosts_source_gets_its_place_back_by_an_answer_of_its_own_session_alone() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let bind = |route, session| {
        let binding = binding_of(&project, OBSERVATIONAL_HARNESS, session);
        Host::bind(&handler, route, binding)
    };
    let (silent, other) = (bind(7, "silent"), bind(8, "other"));
    let answer = async |host: &Host<'_>, work: &Value| {
        let taken = host.answer(work, &extraction(work, json!([]))).await;
        assert_eq!(taken["state"], "processed", "{}: {taken}", host.session);
    };
    let (old, newer, newest) = (
        STATED,
        "Production listens on 8080.",
        "The linter is clippy.",
    );
    silent.offer("old", "user", old).await;
    for end in 1..=9 {
        let work = silent.work().await;
        let failed = json!({"lease": work["lease"], "error": "provider_unavailable"});
        let pending = tool_body(silent.submit(failed).await);
        assert_eq!(pending["state"], "pending", "end {end}: {pending}");
        sql(
            &store,
            "UPDATE memory_capture_jobs SET retry_at_ms=0,paused_until_ms=0",
        );
    }
    silent.offer("newer", "user", newer).await;
    other
        .offer("m1", "user", "The other host uses ninja.")
        .await;
    answer(&other, &other.work().await).await;
    let work = silent.work().await;
    assert_eq!(texts(&work), [newer], "behind another session's answer");
    answer(&silent, &work).await;
    silent.offer("newest", "user", newest).await;
    let work = silent.work().await;
    assert_eq!(texts(&work), [old, newest], "behind its own session's");
}

/// Alone here: the bound of sixteen leases counts those of hosts and of plugins. With sixteen out for other projects, the
/// first a plugin's, a part of this one gets none, and it gets one as soon as one of them is over.
#[tokio::test]
async fn sixteen_leases_of_other_projects_leave_none_for_a_host() {
    let (handler, _store, dir, project) = handler_on_a_kernel().await;
    let mut leased = Vec::new();
    for n in 0..16 {
        let other = dir.path().join(format!("other-{n}"));
        std::fs::create_dir(&other).unwrap();
        let harness = if n == 0 { "pi" } else { OBSERVATIONAL_HARNESS };
        let binding = binding_of(&other, harness, &format!("other-{n}"));
        let host = Host::bind(&handler, 20 + n, binding);
        host.offer("m1", "user", STATED).await;
        let work = host.work().await;
        leased.push((host, work));
    }
    let binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
    let host = Host::bind(&handler, 7, binding);
    host.offer("m1", "user", STATED).await;
    let full = host.next().await;
    assert_eq!(full, json!({"state": "pending"}));
    let (other, work) = &leased[0];
    let output = extraction(work, json!([]));
    assert_eq!(other.answer(work, &output).await["state"], "processed");
    host.work().await;
}

/// Alone here: a host's work shows the stored memories of its workspace and none that one principal alone reads, on a
/// route of another principal and on one of none, nor one of another workspace. For a principal's own memories a plugin's route has
/// `a_drain_on_a_principals_route_lists_the_projects_memories_and_hers`.
#[tokio::test]
async fn a_hosts_work_shows_no_memory_of_another_principal_or_workspace() {
    const SHARED: &str = "The harbor lantern is lit at dusk.";
    const HERS: &str = "The harbor lantern key hangs behind the mark of alice.";
    const ELSEWHERE: &str = "The harbor lantern of the other workspace is broken.";
    let (handler, _store, dir, project) = handler_on_a_kernel().await;
    let other = dir.path().join("other");
    std::fs::create_dir(&other).unwrap();
    let lay = |project: &Path, rows: &[(&str, Option<&str>, &str)]| {
        let kernel = handler.kernel.kernel_store().unwrap();
        let project = kernel_routes::ProjectBinding::new(project);
        kernel_routes::project::tests::lay(&kernel, &project, rows);
    };
    lay(
        &project,
        &[("shared", None, SHARED), ("hers", Some("alice"), HERS)],
    );
    lay(&other, &[("elsewhere", None, ELSEWHERE)]);
    let of_alice = served(&handler, &project, Some("alice"));
    assert!(of_alice.iter().any(|memory| memory.summary == HERS));
    assert_eq!(summaries(&handler, &other), [ELSEWHERE]);

    for (route, session, principal) in [(7, "of-bob", Some("bob")), (8, "of-nobody", None)] {
        let binding = SessionBinding {
            principal: principal.map(str::to_owned),
            ..binding_of(&project, OBSERVATIONAL_HARNESS, session)
        };
        let host = Host::bind(&handler, route, binding);
        let asked = "Who has the key of the harbor lantern?";
        host.offer("m1", "user", asked).await;
        let work = host.work().await;
        let prompt = work["prompt"].as_str().unwrap();
        for (text, is_shown) in [(SHARED, true), (HERS, false), (ELSEWHERE, false)] {
            assert_eq!(prompt.contains(text), is_shown, "{session}: {text}");
        }
        let output = extraction(&work, json!([]));
        assert_eq!(host.answer(&work, &output).await["state"], "processed");
    }
}

/// Alone here: a plan is no leased work. One that a host's session froze and could not publish is published by the next
/// request of another session of its queue, which gets no work for it.
#[tokio::test]
async fn a_drain_publishes_the_frozen_plan_of_another_session() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let bind = |route, session| {
        let binding = binding_of(&project, OBSERVATIONAL_HARNESS, session);
        Host::bind(&handler, route, binding)
    };
    let (first, second) = (bind(7, "first"), bind(8, "second"));
    first.offer("m1", "user", STATED).await;
    let work = first.work().await;
    // The submission has no time to publish what it froze.
    let waits = |plan_commit_budget| crate::memory_capture::CaptureWaits {
        plan_commit_budget,
        ..crate::memory_capture::CaptureWaits::for_test()
    };
    let set = |waits| {
        handler
            .native_capture
            .lock()
            .unwrap()
            .set_waits_for_test(waits)
    };
    set(waits(Duration::ZERO));
    let output = extraction(&work, said_by_the_user(STATED));
    assert_eq!(first.answer(&work, &output).await["state"], "processed");
    assert_eq!(summaries(&handler, &project), [""; 0]);
    let key = capture_key(&project);
    assert_eq!(store.memory_capture_status(&key).unwrap().prepared, 1);
    set(crate::memory_capture::CaptureWaits::for_test());
    sql(&store, "UPDATE memory_capture_jobs SET retry_at_ms=0");
    let drained = second.next().await;
    assert_eq!(drained["state"], "ready", "{drained}");
    assert_eq!(summaries(&handler, &project), [STATED_BY_THE_USER]);
    assert_eq!(models_of(&handler, &project), [""]);
}

/// Alone here: a host's session is told of each source that waits for another one, from before a start of the daemon and
/// since, and gets none of them. With its own source alone in the queue it is told of no other. Its reply says since when
/// the oldest part waits where its configuration names no chain, and not where it names one.
#[tokio::test]
async fn a_hosts_status_counts_what_waits_for_other_sessions_whenever_it_came() {
    async fn waiting_of(host: &Host<'_>) -> Value {
        let request = host.request("session.status", json!({}));
        let route = test_route(host.route);
        let status = host.handler.handle_session_status_value(route, &request);
        tool_body(status.await)["waiting_messages"].clone()
    }
    let (handler, store, dir, project) = handler_on_a_kernel().await;
    let bind = |route, project: &Path, session| {
        let binding = binding_of(project, OBSERVATIONAL_HARNESS, session);
        Host::bind(&handler, route, binding)
    };
    let (first, second) = (bind(7, &project, "first"), bind(8, &project, "second"));
    let ahead_ms = now_ms();
    first.offer("m1", "user", STATED).await;
    let behind_ms = now_ms();
    store.restart_memory_capture_for_test();
    first
        .offer("m2", "user", "Production listens on 8080.")
        .await;
    let waiting = waiting_of(&second).await;
    assert_eq!(waiting["count"], 2, "{waiting}");
    assert_eq!(waiting["in_other_sessions"], 2, "{waiting}");
    let answer = second.next().await;
    assert_eq!(answer["state"], "ready", "{answer}");
    assert_eq!(answer["pending"], 2, "{answer}");
    // The reply dates what waits by the chain of the route's configuration alone, on a host's route as on a plugin's.
    assert_eq!(answer.get("oldest_unread_at_ms"), None, "{answer}");
    let mut chainless = binding_of(&project, OBSERVATIONAL_HARNESS, "chainless");
    chainless.config.model_chain = Vec::new();
    let answer = Host::bind(&handler, 10, chainless).next().await;
    let oldest = answer["oldest_unread_at_ms"].as_i64();
    assert!(
        oldest.is_some_and(|at_ms| (ahead_ms..=behind_ms).contains(&at_ms)),
        "the first part was queued between {ahead_ms} and {behind_ms}: {answer}"
    );

    let other = dir.path().join("other");
    std::fs::create_dir(&other).unwrap();
    let alone = bind(9, &other, "alone");
    alone.offer("m1", "user", STATED).await;
    let waiting = waiting_of(&alone).await;
    assert_eq!(waiting["count"], 1, "{waiting}");
    assert_eq!(waiting.get("in_other_sessions"), None, "{waiting}");
}

/// Alone here: a host's part that waits holds back the judging of a plugin's drain where both routes name nobody or one
/// principal, until the part is answered. The host's own drain behind the answer starts no run, over the same memory and
/// model that the plugin's drain then starts one for. Where the routes name two, or one and nobody, the part is of another
/// queue.
#[tokio::test]
async fn a_hosts_waiting_part_holds_back_the_judging_of_its_own_queue_alone() {
    let (alice, bob) = (Some("alice"), Some("bob"));
    for (of_host, of_plugin, held_back) in [
        (None, None, 1),
        (alice, alice, 1),
        (alice, None, 0),
        (alice, bob, 0),
    ] {
        let case = format!("{of_host:?} and {of_plugin:?}");
        let state = Arc::new(ProducerState::default());
        let (handler, _store, _dir, project) =
            handler_with_store_and_kernel(Arc::clone(&state), default_test_config()).await;
        let bind = |route, principal: Option<&str>, harness, session| {
            let mut binding = binding_of(&project, harness, session);
            binding.principal = principal.map(str::to_owned);
            // The one memory is judged, since it does not fit the block.
            binding.config.memory_budget_tokens = 1.0;
            Host::bind(&handler, route, binding)
        };
        let host = bind(7, of_host, OBSERVATIONAL_HARNESS, "host");
        let plugin = bind(8, of_plugin, "pi", "plugin");
        host.offer("m1", "user", "Which branch is tagged?").await;
        plugin.offer("m1", "user", STATED).await;
        let work = plugin.work().await;
        let output = extraction(&work, said_by_the_user(STATED));
        assert_eq!(plugin.answer(&work, &output).await["state"], "processed");
        let runs = async || {
            capture_consent_tests::settled(&handler).await;
            state.attempts.lock().unwrap().len()
        };
        let drained = plugin.next().await;
        assert_eq!(drained["state"], "ready", "{case}: {drained}");
        assert_eq!(drained["pending"], held_back, "{case}: {drained}");
        assert_eq!(runs().await, 1 - held_back, "{case}");
        // The part waits in either case: it is there to lease.
        let work = host.work().await;
        if held_back == 0 {
            continue;
        }
        let output = extraction(&work, json!([]));
        assert_eq!(host.answer(&work, &output).await["state"], "processed");
        for (route, started) in [(&host, 0), (&plugin, 1)] {
            let drained = route.next().await;
            assert_eq!(drained["state"], "ready", "{case}: {drained}");
            assert_eq!(drained["pending"], 0, "{case}: {drained}");
            assert_eq!(runs().await, started, "{case}, {}", route.session);
        }
    }
}

/// The project's rows of `model_usage` in the status of `host`, `null` where it has none.
async fn counted_for_the_project(host: &Host<'_>) -> Value {
    let request = host.request("session.status", json!({}));
    let answer = host.handler.dispatch_value(test_route(host.route), request);
    tool_body(answer.await)["model_usage"]["project"].clone()
}

/// The project's `extraction` row of `calls` calls that reported no tokens.
fn unreported_row(calls: u64, refused: u64) -> Value {
    json!([{"kind": "extraction", "calls": calls, "unreported": calls, "refused": refused}])
}

/// A plugin runs its extraction itself, and the daemon counts it by the submit that settles its lease. Each count is
/// worked by hand from the submits. Rejects a count kept in a plugin, one of a session or a harness, one ahead of the
/// lease's check, and a missing tally read as zeros.
#[tokio::test]
async fn a_plugins_extraction_is_counted_once_for_each_lease_and_read_by_each_session() {
    let (handler, _store, _dir, project) = handler_on_a_kernel().await;
    let plugin = Host::bind(&handler, 7, binding_of(&project, "pi", "first"));
    let other = Host::bind(&handler, 8, binding_of(&project, "opencode", "second"));
    assert_eq!(counted_for_the_project(&plugin).await, Value::Null);

    let usage = json!({"input": 31, "output": 17, "cache_read": 5, "cache_write": 2});
    let negative = json!({"input": -31, "output": 17, "cache_read": 5, "cache_write": 2});
    let fifth = json!({"input": 31, "output": 17, "cache_read": 5, "cache_write": 2, "total": 55});
    let row = |[calls, unreported, refused, reported]: [u64; 4]| {
        let mut row = json!({"kind": "extraction", "calls": calls, "unreported": unreported, "refused": refused});
        if reported > 0 {
            row["input"] = json!(31 * reported);
            row["output"] = json!(17 * reported);
            row["cache_read"] = json!(5 * reported);
            row["cache_write"] = json!(2 * reported);
        }
        json!([row])
    };
    // What the submit says beside its lease, the answer, and what it adds to the calls, the calls without a report, the
    // refused ones and the reported ones.
    let mut counts = [0; 4];
    for (index, (said, answer, added)) in [
        (json!({}), "processed", [1, 1, 0, 0]),
        (json!({"usage": usage}), "processed", [1, 0, 0, 1]),
        (json!({"usage": negative}), "processed", [1, 1, 0, 0]),
        (json!({"usage": fifth}), "processed", [1, 1, 0, 0]),
        (json!({"usage": 31}), "processed", [1, 1, 0, 0]),
        (
            json!({"error": "cancelled", "usage": usage}),
            "pending",
            [0; 4],
        ),
        (json!({"error": "provider_unavailable"}), "pending", [0; 4]),
        (
            json!({"error": "provider_unavailable", "usage": negative}),
            "pending",
            [0; 4],
        ),
        (
            json!({"error": "provider_unavailable", "usage": usage}),
            "pending",
            [1, 0, 0, 1],
        ),
        (json!({"error": "model_failed"}), "pending", [1, 1, 0, 0]),
        (json!({"error": "output_limit"}), "pending", [1, 1, 1, 0]),
        (
            json!({"error": "output_limit", "usage": usage}),
            "pending",
            [1, 0, 1, 1],
        ),
        (
            json!({"output": "no document", "usage": usage}),
            "processed",
            [1, 0, 1, 1],
        ),
        (
            json!({"output": json!({"version": 1, "decisions": []}).to_string()}),
            "processed",
            [1, 1, 1, 0],
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let case = said.to_string();
        for (count, added) in counts.iter_mut().zip(added) {
            *count += added;
        }
        plugin
            .offer(&format!("m{index}"), "user", "Now fix the test.")
            .await;
        let work = plugin.work().await;
        let mut fields = json!({"lease": work["lease"]});
        if said.get("error").is_none() {
            fields["model"] = work["model"].clone();
            fields["output"] = json!(extraction(&work, json!([])).to_string());
        }
        fields
            .as_object_mut()
            .unwrap()
            .extend(said.as_object().unwrap().clone());
        let settled = tool_body(plugin.submit(fields.clone()).await);
        assert_eq!(settled["state"], answer, "{case}: {settled}");
        assert_eq!(
            counted_for_the_project(&plugin).await,
            row(counts),
            "{case}"
        );
        let again = tool_body(plugin.submit(fields).await);
        assert_eq!(again["state"], "stale", "{case}: {again}");
        // A session of the other harness, on a route of its own, reads the same row, and the second submit is in none.
        assert_eq!(counted_for_the_project(&other).await, row(counts), "{case}");
    }
    let elsewhere = binding_of(&project.join("other-project"), "pi", "first");
    assert!(handler.model_usage.status(&elsewhere).is_none());
}

/// Rejects a count ahead of the check of the lease's model, an invalid report that takes its answer along, and a refusal
/// of an answer of which a part was taken.
#[tokio::test]
async fn an_invalid_report_costs_no_answer_and_a_part_taken_is_no_refusal() {
    let (handler, _store, _dir, project) = handler_on_a_kernel().await;
    let plugin = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
    plugin.offer("stated", "user", STATED).await;
    let work = plugin.work().await;
    let output = extraction(&work, said_by_the_user(STATED)).to_string();
    let invalid = json!({"input": -31, "output": 17, "cache_read": 5, "cache_write": 2});
    let mut fields =
        json!({"lease": work["lease"], "model": "other/model", "output": output, "usage": invalid});
    let refused = plugin.submit(fields.clone()).await;
    assert!(matches!(refused, PreparedOutcome::Error { .. }));
    assert_eq!(counted_for_the_project(&plugin).await, Value::Null);
    fields["model"] = work["model"].clone();
    let settled = tool_body(plugin.submit(fields).await);
    assert_eq!(settled["state"], "processed", "{settled}");
    assert_eq!(summaries(&handler, &project), [STATED_BY_THE_USER]);
    assert_eq!(counted_for_the_project(&plugin).await, unreported_row(1, 0));

    plugin.offer("m1", "user", "Now fix the test.").await;
    plugin.offer("m2", "user", "Then run it.").await;
    let work = plugin.work().await;
    let mut output = extraction(&work, json!([]));
    let decisions = output["decisions"].as_array_mut().unwrap();
    assert_eq!(decisions.len(), 2, "{work}");
    decisions.truncate(1);
    assert_eq!(plugin.answer(&work, &output).await["state"], "processed");
    assert_eq!(counted_for_the_project(&plugin).await, unreported_row(2, 0));
}

/// The parser's refusal stands also where the store then fails, and a store that fails refuses nothing. Rejects a refusal
/// that is noted behind the store's write, and one that takes the store's failure for it.
#[tokio::test]
async fn a_refused_answer_is_counted_so_where_the_store_fails_behind_it() {
    for (answer, refused) in [("no document", 1), ("no decision", 1), ("stated", 0)] {
        let (handler, store, _dir, project) = handler_on_a_kernel().await;
        let plugin = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
        plugin.offer("m1", "user", STATED).await;
        let work = plugin.work().await;
        sql(
            &store,
            "CREATE TRIGGER no_end BEFORE UPDATE ON memory_capture_jobs BEGIN SELECT RAISE(ABORT,'written'); END",
        );
        let output = match answer {
            "no document" => json!(answer),
            "no decision" => json!({"version": 1, "decisions": []}),
            _ => extraction(&work, said_by_the_user(STATED)),
        };
        let settled = plugin.answer(&work, &output).await;
        assert_eq!(settled["state"], "store_failed", "{settled}");
        assert_eq!(
            counted_for_the_project(&plugin).await,
            unreported_row(1, refused),
            "{answer}"
        );
    }
}

/// Rejects a count of an answer whose lease has ended, and one that then misses the lease that follows it.
#[tokio::test]
async fn a_plugins_answer_under_an_ended_lease_is_no_call() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let plugin = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
    plugin.offer("m1", "user", STATED).await;
    let first = plugin.work().await;
    handler.native_capture.lock().unwrap().expire_all_for_test();
    let usage = json!({"input": 31, "output": 17, "cache_read": 5, "cache_write": 2});
    let output = extraction(&first, json!([])).to_string();
    let fields =
        json!({"lease": first["lease"], "model": first["model"], "output": output, "usage": usage});
    let late = tool_body(plugin.submit(fields).await);
    assert_eq!(late["state"], "stale", "{late}");
    assert_eq!(counted_for_the_project(&plugin).await, Value::Null);
    sql(&store, "UPDATE memory_capture_jobs SET retry_at_ms=0");
    let second = plugin.work().await;
    let settled = plugin
        .answer(&second, &extraction(&second, json!([])))
        .await;
    assert_eq!(settled["state"], "processed", "{settled}");
    assert_eq!(counted_for_the_project(&plugin).await, unreported_row(1, 0));
}

/// The row adds up the calls of each harness and each principal of the project. Rejects a count under the key of the
/// capture queue, which each of the two has for itself, and a count of Pi's leases alone.
#[tokio::test]
async fn the_calls_of_two_harnesses_and_principals_are_one_row() {
    let (handler, _store, _dir, project) = handler_on_a_kernel().await;
    let bind = |route, harness, principal: Option<&str>| {
        let binding = SessionBinding {
            principal: principal.map(str::to_owned),
            ..binding_of(&project, harness, harness)
        };
        Host::bind(&handler, route, binding)
    };
    let pi = bind(7, "pi", Some("ada"));
    let opencode = bind(8, "opencode", Some("grace"));
    for (plugin, usage) in [
        (
            &pi,
            json!({"input": 31, "output": 17, "cache_read": 5, "cache_write": 2}),
        ),
        (
            &opencode,
            json!({"input": 100, "output": 40, "cache_read": 7, "cache_write": 1}),
        ),
    ] {
        plugin.offer("m1", "user", "Now fix the test.").await;
        let work = plugin.work().await;
        let output = extraction(&work, json!([])).to_string();
        let fields = json!({"lease": work["lease"], "model": work["model"], "output": output, "usage": usage});
        let settled = tool_body(plugin.submit(fields).await);
        assert_eq!(settled["state"], "processed", "{settled}");
    }
    let row = json!([{"kind": "extraction", "calls": 2, "unreported": 0, "refused": 0,
        "input": 131, "output": 57, "cache_read": 12, "cache_write": 3}]);
    for reader in [&pi, &opencode, &bind(9, "pi", None)] {
        assert_eq!(counted_for_the_project(reader).await, row);
    }
}

/// A statement reading and a change reading are calls of the same row, and an answer to one that the parser takes
/// nothing of is refused. Rejects a count of extractions alone, and a refusal that only the extraction's parser notes.
#[tokio::test]
async fn a_plugins_readings_are_counted_with_its_extractions() {
    let (handler, _store, _dir, project) = handler_on_a_kernel().await;
    let mut binding = binding_of(&project, "pi", "ses");
    binding.config.statement_reading = reads_statements();
    let plugin = Host::bind(&handler, 7, binding);
    let no_document = json!("no document");
    let no_statements = json!({"statements": []});

    plugin
        .offer("m1", "user", "House rules:\n- squash before merging")
        .await;
    let (asked, _) = drain(&plugin).await;
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(counted_for_the_project(&plugin).await, unreported_row(2, 0));

    plugin
        .offer("m2", "user", "no squash before merging from now on")
        .await;
    for (system, answer, counted) in [
        (
            STATEMENT_READING_SYSTEM_PROMPT,
            &no_statements,
            unreported_row(3, 0),
        ),
        (
            STATEMENT_CHANGE_SYSTEM_PROMPT,
            &no_document,
            unreported_row(4, 1),
        ),
    ] {
        let work = plugin.work().await;
        assert_eq!(work["system"], system);
        assert_eq!(plugin.answer(&work, answer).await["state"], "processed");
        assert_eq!(counted_for_the_project(&plugin).await, counted);
    }
    drain(&plugin).await;

    plugin.offer("m3", "user", "Now fix the test.").await;
    let work = plugin.work().await;
    assert_eq!(work["system"], STATEMENT_READING_SYSTEM_PROMPT);
    plugin.answer(&work, &no_document).await;
    assert_eq!(counted_for_the_project(&plugin).await, unreported_row(6, 2));
}

/// A contract host counts the work that it takes on its own meter. Rejects a host's lease counted for the project, with
/// its report or as a call without one; the plugin's lease beside it is counted.
#[tokio::test]
async fn a_hosts_lease_is_counted_for_no_project() {
    let (handler, _store, _dir, project) = handler_on_a_kernel().await;
    let host = Host::bind(
        &handler,
        7,
        binding_of(&project, OBSERVATIONAL_HARNESS, "host"),
    );
    let plugin = Host::bind(&handler, 8, binding_of(&project, "pi", "plugin"));
    let usage = json!({"input": 31, "output": 17, "cache_read": 5, "cache_write": 2});
    for (id, extra) in [("m1", json!({})), ("m2", json!({"usage": usage}))] {
        host.offer(id, "user", "Now fix the test.").await;
        let work = host.work().await;
        let mut fields =
            json!({"lease": work["lease"], "output": extraction(&work, json!([])).to_string()});
        let extra = extra.as_object().unwrap().clone();
        fields.as_object_mut().unwrap().extend(extra);
        let settled = tool_body(host.submit(fields).await);
        assert_eq!(settled["state"], "processed", "{settled}");
        assert_eq!(counted_for_the_project(&host).await, Value::Null, "{id}");
    }
    plugin.offer("m3", "user", "Now fix the test.").await;
    let work = plugin.work().await;
    plugin.answer(&work, &extraction(&work, json!([]))).await;
    assert_eq!(counted_for_the_project(&host).await, unreported_row(1, 0));
}

impl Host<'_> {
    /// The call by which the gateway has what waits under its session taken back, with `fields` beside its name.
    async fn drops(&self, fields: Value) -> PreparedOutcome {
        let request = self.request("memory.capture.drop", fields);
        let route = test_route(self.route);
        self.handler
            .handle_memory_capture_drop(route, &request)
            .await
    }

    async fn is_taken_back(&self) {
        let answer = tool_body(self.drops(json!({"session": true})).await);
        assert_eq!(answer, json!({"state": "dropped"}));
    }
}

/// What a session has in the queue goes with its text, a leased source, a waiting one and one whose plan was frozen and not
/// yet published, and the identities stay. The answer under the lease is stale, and another session's drain publishes
/// nothing of it. A hand-in of the same route behind the call stores nothing. A further route of the session takes a part as before, and hands it out. Rejects a call that leaves a frozen
/// plan, one that leaves the lease standing, and one that lets a late hand-in of the ended binding in.
#[tokio::test]
async fn a_session_that_is_taken_back_leaves_no_text_no_lease_and_no_plan() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let bind = |route, session| {
        let binding = binding_of(&project, OBSERVATIONAL_HARNESS, session);
        Host::bind(&handler, route, binding)
    };
    let (ended, further, other) = (bind(7, "ses"), bind(8, "ses"), bind(9, "other"));
    ended.offer("m1", "user", STATED).await;
    let work = ended.work().await;
    let waits = |plan_commit_budget| {
        let waits = crate::memory_capture::CaptureWaits {
            plan_commit_budget,
            ..crate::memory_capture::CaptureWaits::for_test()
        };
        let mut native = handler.native_capture.lock().unwrap();
        native.set_waits_for_test(waits);
    };
    waits(Duration::ZERO);
    let output = extraction(&work, said_by_the_user(STATED));
    assert_eq!(ended.answer(&work, &output).await["state"], "processed");
    let key = capture_key(&project);
    assert_eq!(store.memory_capture_status(&key).unwrap().prepared, 1);
    waits(crate::memory_capture::CaptureWaits::for_test().plan_commit_budget);
    further
        .offer("m2", "user", "Use port 4322 for tests.")
        .await;
    // No drain publishes the plan within the longest wait that the queue keeps to.
    let until = now_ms() + memory_store::memory_capture::MAX_CAPTURE_RETRY_WAIT_MS;
    sql(
        &store,
        &format!(
            "UPDATE memory_capture_jobs SET retry_at_ms={until} WHERE prepared_json IS NOT NULL"
        ),
    );
    let leased = ended.work().await;
    assert_eq!(texts(&leased), ["Use port 4322 for tests."]);
    further
        .offer("m3", "user", "Use port 4323 for demos.")
        .await;
    other.offer("m4", "user", "Use port 4324 for docs.").await;

    ended.is_taken_back().await;
    let left = ["", "", "", "Use port 4324 for docs."];
    assert_eq!(held_texts(&store), left);
    let output = extraction(&leased, said_by_the_user("Use port 4322 for tests."));
    let late = further.answer(&leased, &output).await;
    assert_eq!(late, json!({"state": "stale"}));
    sql(&store, "UPDATE memory_capture_jobs SET retry_at_ms=0");
    assert_eq!(texts(&other.work().await), ["Use port 4324 for docs."]);
    assert_eq!(summaries(&handler, &project), [""; 0]);
    let status = store.memory_capture_status(&key).unwrap();
    assert_eq!((status.pending, status.prepared, status.failed), (1, 0, 0));
    let overview = store.memory_capture_overview(now_ms(), &Default::default());
    assert_eq!(
        overview.unwrap().ended_since_open,
        0,
        "no session was deleted"
    );
    let behind = ended.offer("m5", "user", "Use port 4325 for builds.").await;
    assert_eq!(behind, json!({"state": "accepted", "jobs": []}));
    further
        .offer("m3", "user", "Use port 4323 for demos.")
        .await;
    assert_eq!(held_texts(&store), left);
    further.offer("m6", "user", "Use port 4326 for logs.").await;
    assert_eq!(
        held_texts(&store).last().unwrap(),
        "Use port 4326 for logs."
    );
}

/// A claim that looks for work in the place of a lease whose route is gone meets the end of either session. With the
/// session of the lease taken back its late answer is stale. With the claim's own taken back the other session's lease
/// stands again, and its answer is stored. Rejects a call that ends whichever lease the queue has, and one that passes
/// over the lease that a claim displaced.
#[tokio::test]
async fn a_take_back_beside_a_claim_ends_the_lease_of_its_own_session_alone() {
    for (taken_back, answers, stored) in [
        ("first", "stale", &[][..]),
        ("second", "processed", &[STATED_BY_THE_USER][..]),
    ] {
        let (handler, store, _dir, project) = handler_on_a_kernel().await;
        let bind = |route, session| {
            let binding = binding_of(&project, OBSERVATIONAL_HARNESS, session);
            Host::bind(&handler, route, binding)
        };
        let (first, second) = (bind(7, "first"), bind(8, "second"));
        first.offer("m1", "user", STATED).await;
        let leased = first.work().await;
        handler.unbind_route(test_route(7));
        let first = bind(9, "first");
        sql(&store, "UPDATE memory_capture_jobs SET retry_at_ms=0");
        let begun = Arc::new(tokio::sync::Notify::new());
        let (release, held) = std::sync::mpsc::channel::<()>();
        let (held, begins) = (Mutex::new(held), Arc::clone(&begun));
        handler.native_capture.lock().unwrap().preparing_for_test = Some(Arc::new(move || {
            begins.notify_one();
            let _ = held.lock().unwrap().recv();
        }));
        let mut claim = Box::pin(second.next());
        tokio::select! {
            claimed = &mut claim => panic!("the claim is held, {claimed}"),
            () = begun.notified() => {}
        }
        let ending = if taken_back == "first" {
            &first
        } else {
            &second
        };
        // The answer under the displaced lease waits for the claim, and the call that decides of it lets it go on.
        let output = extraction(&leased, said_by_the_user(STATED));
        let mut answered = Box::pin(first.answer(&leased, &output));
        tokio::select! {
            biased;
            answered = &mut answered => panic!("the answer waits, {answered}"),
            () = tokio::task::yield_now() => {}
        }
        ending.is_taken_back().await;
        let answered = tokio::time::timeout(TEST_WAIT_BUDGET, answered).await;
        let answered = answered.expect("the answer does not wait for the claim");
        assert_eq!(answered["state"], answers, "{taken_back}: {answered}");
        release.send(()).unwrap();
        let claimed = claim.await;
        handler.native_capture.lock().unwrap().preparing_for_test = None;
        assert_ne!(claimed["state"], "work", "{taken_back}: {claimed}");
        assert_eq!(summaries(&handler, &project), stored, "{taken_back}");
    }
}

/// Stops the first worker that comes to `step` until the sender is used, and says when it is there.
fn held_at(
    handler: &Handler,
    step: &'static str,
) -> (Arc<tokio::sync::Notify>, std::sync::mpsc::Sender<()>) {
    let begun = Arc::new(tokio::sync::Notify::new());
    let (release, held) = std::sync::mpsc::channel::<()>();
    let (held, begins) = (Mutex::new(Some(held)), Arc::clone(&begun));
    let stop = move |at: &'static str| {
        if at != step {
            return;
        }
        let first = held.lock().unwrap().take();
        if let Some(first) = first {
            begins.notify_one();
            let _ = first.recv();
        }
    };
    handler.native_capture.lock().unwrap().step_for_test = Some(Arc::new(stop));
    (begun, release)
}

/// A hand-in comes to the daemon ahead of the call and to the gate behind it: of the route that ended, of one whose
/// gateway is gone, and of one that stands. None stores its part, and one that comes behind the call stores its own. Rejects a hand-in that reads the word on its route as it begins, and
/// a word that goes to the ended route alone.
#[tokio::test]
async fn a_hand_in_that_a_take_back_overtakes_stores_nothing_from_whichever_route() {
    for from in ["the ended route", "a route that is gone", "a further route"] {
        let (handler, store, _dir, project) = handler_on_a_kernel().await;
        let bind = |route| {
            let binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
            Host::bind(&handler, route, binding)
        };
        let (ended, other) = (bind(7), bind(8));
        let from_here = if from == "the ended route" {
            &ended
        } else {
            &other
        };
        let (begun, release) = held_at(&handler, "a hand-in at the gate");
        let mut overtaken = Box::pin(from_here.offer("m1", "user", STATED));
        tokio::select! {
            answered = &mut overtaken => panic!("{from}: the hand-in is held, {answered}"),
            () = begun.notified() => {}
        }
        if from == "a route that is gone" {
            handler.unbind_route(test_route(8));
        }
        ended.is_taken_back().await;
        release.send(()).unwrap();
        assert_eq!(
            overtaken.await,
            json!({"state": "accepted", "jobs": []}),
            "{from}"
        );
        assert_eq!(held_texts(&store), [""; 0], "{from}");
        bind(9)
            .offer("m2", "user", "Use port 4322 for tests.")
            .await;
        assert_eq!(held_texts(&store), ["Use port 4322 for tests."], "{from}");
    }
}

/// An answer whose correction lacks a link leaves the quotation with the process until its source is settled. A call that
/// comes between the answer's look at the source and that leaves none. Rejects an answer that puts it back.
#[tokio::test]
async fn a_take_back_beside_an_answer_leaves_no_quotation_with_the_process() {
    for is_taken_back in [false, true] {
        let (handler, _store, _dir, project) = handler_on_a_kernel().await;
        let bind = |route| {
            let binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
            Host::bind(&handler, route, binding)
        };
        let (ended, further) = (bind(7), bind(8));
        further.offer("m1", "user", STATED).await;
        let work = further.work().await;
        let output = extraction(&work, said_by_the_user(STATED));
        further.answer(&work, &output).await;
        further
            .offer("m2", "user", "Use port 4322 for staging.")
            .await;
        let work = further.work().await;
        let mut memories = said_by_the_user("Use port 4322");
        memories[0]["replaces"] = prompt_of(&work)["existing_memories"][0]["id"].clone();
        memories[0]["lifetime"] = json!("lasting");
        handler.native_capture.lock().unwrap().set_waits_for_test(
            crate::memory_capture::CaptureWaits {
                plan_commit_budget: Duration::ZERO,
                ..crate::memory_capture::CaptureWaits::for_test()
            },
        );
        let (begun, release) = held_at(&handler, "links at hand");
        let output = extraction(&work, memories);
        let mut answered = Box::pin(further.answer(&work, &output));
        tokio::select! {
            answered = &mut answered => panic!("the answer is held, {answered}"),
            () = begun.notified() => {}
        }
        if is_taken_back {
            ended.is_taken_back().await;
        }
        release.send(()).unwrap();
        assert_eq!(answered.await["state"], "processed");
        let held = handler.native_capture.lock().unwrap().unlinked_for_test();
        let expected = if is_taken_back {
            &[][..]
        } else {
            &["Use port 4322"]
        };
        assert_eq!(held, expected, "{is_taken_back}");
    }
}

/// The gateway sends the call once more where it got no answer, and the first one can come to the gate last. It finds
/// itself done, and the part that a further route handed in meanwhile stays. Rejects a second sweep.
#[tokio::test]
async fn a_take_back_that_was_done_takes_nothing_more() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let bind = |route| {
        let binding = binding_of(&project, OBSERVATIONAL_HARNESS, "ses");
        Host::bind(&handler, route, binding)
    };
    let (ended, further) = (bind(7), bind(8));
    further.offer("m1", "user", STATED).await;
    let (begun, release) = held_at(&handler, "a take-back at the gate");
    let mut first = Box::pin(ended.is_taken_back());
    tokio::select! {
        () = &mut first => panic!("the first call is held"),
        () = begun.notified() => {}
    }
    ended.is_taken_back().await;
    further
        .offer("m2", "user", "Use port 4322 for tests.")
        .await;
    release.send(()).unwrap();
    first.await;
    assert_eq!(held_texts(&store), ["", "Use port 4322 for tests."]);
}

/// The call goes by the whole key. What a plugin queued under the same session, and what a host queued there for another
/// person, stays with its lease, and the answer under that lease is stored. What a route of the same key holds back until a
/// pass goes. Rejects a sweep by the session alone, and one that passes over what is held.
#[tokio::test]
async fn a_take_back_touches_no_other_harness_and_no_other_person() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let bind = |route, harness, person: &str, session| {
        let mut binding = binding_of(&project, harness, session);
        binding.principal = Some(person.to_owned());
        binding.config.transient_tools = crate::tests::transient_tests::listed(&["vault"]);
        Host::bind(&handler, route, binding)
    };
    let host = OBSERVATIONAL_HARNESS;
    let (hers, his) = (bind(7, host, "ada", "ses"), bind(8, host, "tovik", "ses"));
    hers.offer("m1", "user", STATED).await;
    let leased = hers.work().await;
    let ended = bind(9, host, "tovik", "ses");
    his.offer("m2", "assistant", "The port is 4323.").await;
    let held = || {
        let hold = handler.route_hold(test_route(8)).unwrap();
        crate::memory_capture::lock_hold(&hold).held_ids()
    };
    assert_eq!(held(), ["m2"]);
    ended.is_taken_back().await;
    assert_eq!(held(), [""; 0]);
    assert_eq!(held_texts(&store), [STATED]);
    let output = extraction(&leased, said_by_the_user(STATED));
    assert_eq!(hers.answer(&leased, &output).await["state"], "processed");
    assert_eq!(held_texts(&store), [""]);

    let (plugin, ended) = (bind(10, "pi", "ada", "pis"), bind(11, host, "ada", "pis"));
    plugin.offer("m3", "user", "Use port 4324 for docs.").await;
    ended.is_taken_back().await;
    assert_eq!(held_texts(&store), ["", "Use port 4324 for docs."]);
}

/// The form of the drop that takes one session back is a contract host's alone, and it stands alone: beside the members of
/// a user's drop, as another value, and on a plugin's route it is refused, and what waits stays. A user's drop on a
/// plugin's route is answered as before.
#[tokio::test]
async fn a_drop_of_one_session_is_a_hosts_alone_and_takes_no_other_member() {
    let (handler, store, _dir, project) = handler_on_a_kernel().await;
    let bind = |route, harness| Host::bind(&handler, route, binding_of(&project, harness, harness));
    let (host, plugin) = (bind(7, OBSERVATIONAL_HARNESS), bind(8, "pi"));
    for bound in [&host, &plugin] {
        bound.offer("m1", "user", STATED).await;
    }
    for (bound, fields) in [
        (&host, json!({"session": false})),
        (&host, json!({"session": "ses"})),
        (&host, json!({"session": true, "all": false})),
        (&host, json!({"session": true, "preview": true})),
        (
            &host,
            json!({"session": true, "through": "1-0000000000000000"}),
        ),
        (&plugin, json!({"session": true})),
    ] {
        let refused = error_code(bound.drops(fields.clone()).await);
        assert_eq!(refused, "invalid_params", "{fields}");
    }
    assert_eq!(held_texts(&store), [STATED, STATED]);
    let dropped = plugin.drops(json!({"all": false, "preview": false})).await;
    assert_eq!(tool_body(dropped)["count"], 1);
    assert_eq!(held_texts(&store), [STATED, ""]);
}
