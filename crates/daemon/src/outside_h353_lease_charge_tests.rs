//! Outside seat h353 (explore, fields): what one lease of capture's model work charges the host's account.
//!
//! These are measurements, kept on the seat's own branch and run by hand:
//!
//! ```text
//! cargo test --locked -p daemon --lib h353_ -- --ignored --nocapture --test-threads=1
//! ```
//!
//! They drive the daemon's own handler (`memory.capture`, `memory.capture.next`, `memory.capture.submit`) with no
//! model: the scripted answer of an extraction stores one memory for each rule that a user message states and none for
//! any other message. A row of a table is one line that begins `H353|`.

use super::*;
use crate::memory_capture::CAPTURE_SYSTEM_PROMPT;
use sha2::{Digest, Sha256};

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

    /// One checkpoint, as a plugin sends the messages of a turn.
    async fn offer(&self, messages: &[(String, &'static str, String)]) {
        let messages: Vec<Value> = messages
            .iter()
            .map(|(id, role, text)| json!({"id": id, "role": role, "text": text}))
            .collect();
        let request = self.request("memory.capture", json!({"messages": messages}));
        let route = test_route(self.route);
        let offered = tool_body(self.handler.handle_memory_capture(route, &request).await);
        assert_eq!(offered["state"], "accepted", "{offered}");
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

    async fn submit(&self, work: &Value, fields: Value) -> Value {
        let mut fields = fields;
        fields["lease"] = work["lease"].clone();
        if fields.get("output").is_some()
            && let Some(model) = work.get("model")
        {
            fields["model"] = model.clone();
        }
        let request = self.request("memory.capture.submit", fields);
        let route = test_route(self.route);
        tool_body(
            self.handler
                .handle_native_capture_submit(route, &request)
                .await,
        )
    }
}

fn binding_of(project: &Path, harness: &str, session: &str) -> SessionBinding {
    SessionBinding {
        session: session.to_owned(),
        ..capture_binding(project, harness)
    }
}

fn prompt_of(work: &Value) -> Value {
    serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap()
}

fn sql(store: &MemoryStore, statement: &str) {
    store.execute_tag_sql_for_test(statement).unwrap();
}

const NAMES: [&str; 20] = [
    "billing",
    "search",
    "ingest",
    "gateway",
    "auth",
    "mailer",
    "ledger",
    "router",
    "indexer",
    "planner",
    "exporter",
    "scheduler",
    "notifier",
    "uploader",
    "resolver",
    "renderer",
    "importer",
    "verifier",
    "archiver",
    "monitor",
];

fn name(i: usize) -> String {
    format!("{}{}", NAMES[i % NAMES.len()], i / NAMES.len())
}

/// A rule that a user states, new for each `i`.
fn rule(i: usize) -> String {
    let name = name(i);
    match i % 10 {
        0 => format!("Use port {} for the {name} service in staging.", 4000 + i),
        1 => format!("Never run the {name} migrations against production without a snapshot."),
        2 => format!("The {name} package is built with pnpm, not npm."),
        3 => format!("Deploy {name} from the release branch only."),
        4 => format!("Keep the {name} timeout at {} seconds.", 30 + i % 50),
        5 => format!("Tests for {name} run with the flag --serial."),
        6 => format!("The owner of {name} is the platform team."),
        7 => format!("Log {name} errors at warn, not at error."),
        8 => format!("The {name} cache expires after {} minutes.", 5 + i % 20),
        _ => format!("Do not edit generated files under {name}/gen."),
    }
}

/// What a user types in a turn that states no rule.
fn ask(i: usize) -> String {
    let name = name(i);
    match i % 6 {
        0 => format!(
            "Why does the {name} test fail on CI but pass on my machine? Look at the last run and tell me what differs."
        ),
        1 => format!("Go on with the {name} refactor. Keep the public functions as they are."),
        2 => format!("Run the {name} tests again and fix what still fails."),
        3 => format!("Can you explain what the retry loop in {name} does when the queue is full?"),
        4 => format!(
            "That looks right. Now do the same for {name} and show me the diff before you write it."
        ),
        _ => format!("Add a test for the empty input case of {name}, then run the whole suite."),
    }
}

/// An assistant's text of about `bytes` bytes.
fn answer(i: usize, bytes: usize) -> String {
    let name = name(i);
    let mut text = String::new();
    let mut k = 0;
    while text.len() < bytes {
        let line = match (i + k) % 8 {
            0 => format!(
                "I read {name}/src/lib.rs and the failing case is the one that passes an empty slice. "
            ),
            1 => format!(
                "The function returns early at line {} before the counter is reset, so the second call sees the old value. ",
                40 + (i * 7 + k * 13) % 400
            ),
            2 => format!(
                "I changed the loop to reset the counter first and added a test named {name}_empty_input_{k}. "
            ),
            3 => "The other callers pass a non-empty slice and are not affected by the change. "
                .to_owned(),
            4 => format!(
                "Running the suite now: {} passed, 0 failed, {} ignored. ",
                120 + (i * 3 + k) % 300,
                k % 5
            ),
            5 => format!(
                "The diff touches {name}/src/lib.rs and {name}/tests/empty.rs and nothing else. "
            ),
            6 => "If you want the old behaviour behind a flag, say so and I will add one. "
                .to_owned(),
            _ => {
                format!("Next I would look at the retry path in {name}, which has the same shape. ")
            }
        };
        text.push_str(&line);
        k += 1;
    }
    text.trim_end().to_owned()
}

/// The size of the assistant's last text of a turn, by the turn's number.
const ANSWER_BYTES: [usize; 6] = [600, 1200, 2400, 900, 400, 3200];

/// The messages of one turn: what the user typed, and the assistant's texts. An `agentic` turn holds four short texts
/// between tool calls ahead of the last one. Every fifth turn states a rule, which is returned beside the messages.
type Message = (String, &'static str, String);
fn turn(session: &str, i: usize, agentic: bool) -> (Vec<Message>, Option<(String, String)>) {
    let stated = (i % 5 == 2).then(|| rule(1000 + i));
    let typed = match &stated {
        Some(rule) => format!("{} One thing to keep in mind from now on: {rule}", ask(i)),
        None => ask(i),
    };
    let mut messages = vec![(format!("{session}-u{i}"), "user", typed.clone())];
    if agentic {
        for step in 0..4 {
            let note = answer(i * 31 + step, 90 + 20 * step);
            messages.push((format!("{session}-a{i}-{step}"), "assistant", note));
        }
    }
    let last = answer(i, ANSWER_BYTES[i % ANSWER_BYTES.len()]);
    messages.push((format!("{session}-a{i}"), "assistant", last));
    (messages, stated.map(|rule| (typed, rule)))
}

/// The rule that each typed message states, by the message's text.
type Rules = std::collections::HashMap<String, String>;

/// The scripted extractor: one memory for the rule of a user message, none for any other message.
fn extraction(work: &Value, rules: &Rules) -> Value {
    let prompt = prompt_of(work);
    let messages = prompt["messages"].as_array().unwrap().iter();
    let decisions: Vec<Value> = messages
        .map(|message| {
            let stated = rules
                .get(message["text"].as_str().unwrap())
                .filter(|_| message["role"] == "user");
            let memories = match stated {
                Some(rule) => json!([{"category": "CONFIG_VALUES", "content": rule, "quote": rule, "speaker": "user"}]),
                None => json!([]),
            };
            json!({"message_id": message["id"], "memories": memories})
        })
        .collect();
    json!({"version": 1, "decisions": decisions})
}

/// What the works of one run asked a model to read.
#[derive(Default, Clone)]
struct Charge {
    calls: usize,
    sources: usize,
    most_sources: usize,
    system_bytes: usize,
    existing_bytes: usize,
    message_bytes: usize,
    prompt_bytes: usize,
    system_tokens: usize,
    prompt_tokens: usize,
    /// The messages that correct a seeded rule, and those of them whose rule stood among the candidates of their work.
    corrections: usize,
    offered: usize,
}

impl Charge {
    fn add(&mut self, work: &Value) {
        let (system, prompt) = (
            work["system"].as_str().unwrap(),
            work["prompt"].as_str().unwrap(),
        );
        let parts = prompt_of(work);
        let sources = parts["messages"].as_array().unwrap().len();
        self.calls += 1;
        self.sources += sources;
        self.most_sources = self.most_sources.max(sources);
        self.system_bytes += system.len();
        self.existing_bytes += parts["existing_memories"].to_string().len();
        self.message_bytes += parts["messages"].to_string().len();
        self.prompt_bytes += prompt.len();
        self.system_tokens += tokenizer::estimate_tokens(system);
        self.prompt_tokens += tokenizer::estimate_tokens(prompt);
    }

    fn row(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.calls,
            self.sources,
            self.most_sources,
            self.system_bytes,
            self.existing_bytes,
            self.message_bytes,
            self.prompt_bytes,
            self.system_tokens,
            self.prompt_tokens
        )
    }
}

fn digest(work: &Value) -> String {
    let mut hasher = Sha256::new();
    hasher.update(work["system"].as_str().unwrap().as_bytes());
    hasher.update([0]);
    hasher.update(work["prompt"].as_str().unwrap().as_bytes());
    let digest = hasher.finalize();
    digest
        .iter()
        .take(8)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Ends every wait that the store holds of a source: the clock does not run here.
fn end_waits(store: &MemoryStore) {
    sql(
        store,
        "UPDATE memory_capture_jobs SET retry_at_ms=0,paused_until_ms=0",
    );
}

/// Answers the work of `host` until its queue gives none, and returns the last answer. `targets` holds the seeded rule
/// that a typed message corrects, by the message's text.
async fn drain(host: &Host<'_>, rules: &Rules, targets: &Rules, charge: &mut Charge) -> Value {
    loop {
        let work = host.next().await;
        if work["state"] != "work" {
            return work;
        }
        assert_eq!(work["system"], CAPTURE_SYSTEM_PROMPT);
        charge.add(&work);
        let parts = prompt_of(&work);
        for message in parts["messages"].as_array().unwrap() {
            let Some(target) = targets.get(message["text"].as_str().unwrap()) else {
                continue;
            };
            let candidates = parts["existing_memories"].as_array().unwrap().iter();
            let mut contents = candidates.map(|memory| memory["content"].as_str().unwrap());
            charge.corrections += 1;
            charge.offered +=
                usize::from(contents.any(|content| content.contains(target.as_str())));
        }
        let output = extraction(&work, rules).to_string();
        let taken = host.submit(&work, json!({"output": output})).await;
        assert_eq!(taken["state"], "processed", "{taken}");
    }
}

/// The text of each memory that every reader of `project` is served.
fn summaries(handler: &Handler, project: &Path) -> Vec<String> {
    let read = kernel_routes::read::read_visible(
        &handler.kernel.kernel_store().unwrap(),
        &kernel_routes::ProjectBinding::new(project).read_by(None),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("memory"),
    );
    let decisions = read.unwrap().decisions.into_values();
    decisions.map(|decision| decision.payload.summary).collect()
}

/// Stores `count` rules that an earlier session stated, sixteen to a checkpoint.
async fn seed(host: &Host<'_>, count: usize, rules: &mut Rules) {
    let mut unused = Charge::default();
    for start in (0..count).step_by(16) {
        let messages: Vec<Message> = (start..count.min(start + 16))
            .map(|i| {
                let rule = rule(i);
                rules.insert(rule.clone(), rule.clone());
                (format!("seed-{i}"), "user", rule)
            })
            .collect();
        host.offer(&messages).await;
        let last = drain(host, rules, &Rules::new(), &mut unused).await;
        assert_eq!(last["state"], "ready", "{last}");
    }
}

/// When a host asks for work behind a turn.
#[derive(Clone, Copy, Debug)]
enum Ask {
    /// Once that many turns wait. One is what the plugins do: a drain behind each turn's checkpoint.
    Turns(usize),
    /// Once the texts that wait hold that many bytes.
    Bytes(usize),
    /// Once the oldest text that waits has waited that many seconds, at a turn's end.
    Seconds(usize),
    /// At once where the last ask lies that many seconds back, and else that many seconds behind the last ask, by a
    /// timer: one ask in each such span at the most, and none where nothing waits.
    Throttle(usize),
}

/// One session of `turns` turns, `pace` seconds apart, on a project that holds `seeded` rules, asked for work by
/// `ask` and at its end. Returns the charge, the count of the stored memories, and the longest time in seconds
/// between the end of a turn and the ask that took its texts. Where it `corrects`, every fifth turn's typed message
/// also takes back one of the seeded rules.
async fn session(
    harness: &str,
    ask: Ask,
    (turns, pace): (usize, usize),
    agentic: bool,
    seeded: usize,
    corrects: bool,
) -> (Charge, usize, usize) {
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    let host = Host::bind(&handler, 7, binding_of(&project, harness, "ses"));
    let mut rules = Rules::new();
    let mut targets = Rules::new();
    seed(&host, seeded, &mut rules).await;
    assert_eq!(summaries(&handler, &project).len(), seeded);
    let mut charge = Charge::default();
    // The turns that wait, their bytes, and the time of the oldest one's end.
    let (mut waiting, mut waiting_bytes, mut oldest) = (0, 0, 0);
    let (mut last_ask, mut timer): (Option<usize>, Option<usize>) = (None, None);
    let mut longest = 0;
    for i in 0..turns {
        let now = i * pace;
        // A timer that ran between two turns.
        if let Some(at) = timer.filter(|&at| at <= now && waiting > 0) {
            longest = longest.max(at - oldest);
            let last = drain(&host, &rules, &targets, &mut charge).await;
            assert_eq!(last["state"], "ready", "{last}");
            (waiting, waiting_bytes, last_ask, timer) = (0, 0, Some(at), None);
        }
        let (mut messages, stated) = turn("ses", i, agentic);
        if let Some((typed, rule)) = stated {
            rules.insert(typed, rule);
        }
        if corrects && i % 5 == 4 {
            let target = (i * 37 + 11) % seeded;
            let words = correction(target);
            let typed = format!("{} One correction: {words}", messages[0].2);
            messages[0].2 = typed.clone();
            rules.insert(typed.clone(), words);
            targets.insert(typed, rule(target));
        }
        waiting_bytes += messages
            .iter()
            .map(|message| message.2.len())
            .sum::<usize>();
        host.offer(&messages).await;
        if waiting == 0 {
            oldest = now;
        }
        waiting += 1;
        let is_due = match ask {
            Ask::Turns(count) => waiting >= count,
            Ask::Bytes(bytes) => waiting_bytes >= bytes,
            Ask::Seconds(seconds) => now - oldest >= seconds,
            Ask::Throttle(seconds) => last_ask.is_none_or(|last| now - last >= seconds),
        };
        if is_due || i + 1 == turns {
            longest = longest.max(now - oldest);
            let last = drain(&host, &rules, &targets, &mut charge).await;
            assert_eq!(last["state"], "ready", "{last}");
            (waiting, waiting_bytes, last_ask, timer) = (0, 0, Some(now), None);
        } else if let Ask::Throttle(seconds) = ask
            && timer.is_none()
        {
            timer = last_ask.map(|last| last + seconds);
        }
    }
    let stored = summaries(&handler, &project).len() - seeded;
    (charge, stored, longest)
}

/// Table A: the charge of one session by the rule under which its host asks for work.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h353, run by hand"]
async fn h353_table_a_charge_by_asking_rule() {
    println!(
        "H353|A|harness|turns|pace_s|shape|seeded|ask|calls|sources|most_sources|system_bytes|existing_bytes|message_bytes|prompt_bytes|system_tokens|prompt_tokens|stored|longest_wait_s"
    );
    let turns = 60;
    let asks = [
        Ask::Turns(1),
        Ask::Turns(2),
        Ask::Turns(4),
        Ask::Turns(8),
        Ask::Turns(16),
        Ask::Bytes(16 * 1024),
        Ask::Bytes(48 * 1024),
        Ask::Seconds(300),
        Ask::Seconds(900),
        Ask::Throttle(120),
        Ask::Throttle(240),
        Ask::Throttle(300),
        Ask::Throttle(900),
    ];
    let row = async |harness: &str, pace: usize, agentic: bool, seeded: usize, ask: Ask| {
        let (charge, stored, longest) =
            session(harness, ask, (turns, pace), agentic, seeded, false).await;
        let shape = if agentic { "agentic" } else { "plain" };
        println!(
            "H353|A|{harness}|{turns}|{pace}|{shape}|{seeded}|{ask:?}|{}|{stored}|{longest}",
            charge.row()
        );
    };
    for agentic in [false, true] {
        for seeded in [0, 200] {
            for ask in asks {
                row("pi", 90, agentic, seeded, ask).await;
            }
        }
    }
    // The route of a contract host, and other paces of the same session.
    for ask in [Ask::Turns(1), Ask::Turns(8), Ask::Throttle(300)] {
        row(OBSERVATIONAL_HARNESS, 90, false, 200, ask).await;
    }
    for pace in [20, 45, 300, 600] {
        for ask in [Ask::Turns(1), Ask::Throttle(300)] {
            row("pi", pace, false, 200, ask).await;
        }
    }
}

/// A road by which a piece that was leased once is leased again.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Road {
    /// The lease's 180 s end with no answer: the host is gone, or its model is still at work.
    LeaseEnded,
    /// The same that many times, and each time the host hands its output in behind the end, as one whose model
    /// needs longer than the lease does.
    LateAnswers(usize),
    /// The route of the lease is gone and another route of the queue asks.
    RouteGone,
    /// The daemon is started again on the same data root, and the host hands its output in to the new one.
    Restart,
    /// The host hands the lease back with one of the four errors.
    Error(&'static str),
    /// The host reaches nobody (`provider_unavailable`), and again at the second of the leases behind that.
    SilentTwice,
    /// The host reaches nobody, and again at the first lease behind that.
    SilentAtOnce,
    /// The host's output is no JSON.
    BadOutput,
    /// The lease ends and another turn is offered ahead of the next ask.
    NewTurn,
    /// The lease ends, another turn is offered, and then the host hands in its output for the first lease.
    LateBehindNewTurn,
    /// The lease ends, the piece is leased again, and then the host hands in its output for the first lease and,
    /// behind that, its output for the second.
    LateBehindLaterLease,
}

/// The build's answer to an ended lease and to a piece without an answer: the tip's, or one of the two prototypes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Arm {
    Tip,
    TakesLate,
    Doubles,
    RetriesWhole,
    RetriesWholeAndDoubles,
}

fn set_arm(handler: &Handler, arm: Arm) {
    let mut state = handler.native_capture.lock().unwrap();
    state.takes_late_for_test = Some(arm == Arm::TakesLate);
    state.doubles_for_test = Some(matches!(arm, Arm::Doubles | Arm::RetriesWholeAndDoubles));
    state.retries_whole_for_test = Some(matches!(
        arm,
        Arm::RetriesWhole | Arm::RetriesWholeAndDoubles
    ));
}

async fn restarted(dir: &tempfile::TempDir) -> (Handler, Arc<MemoryStore>) {
    let data_home = dir.path().join("data");
    let store = Arc::new(reopen_store_after_restart(data_home.to_str().unwrap()).await);
    let handler = Handler::with_producer_factory_and_config(
        Arc::new(TestProducerFactory {
            state: Arc::new(ProducerState::default()),
        }),
        default_test_config(),
    );
    handler.install_store_for_test(Arc::clone(&store));
    handler.kernel.set_expected(true);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let root = dir.path().join("kernel");
        handler
            .kernel
            .open(root, StoreOpenPolicy::default(), handler.cancel.clone())
            .await;
        if handler.kernel.state() == kernel_routes::KernelState::Ready {
            return (handler, store);
        }
        assert!(
            Instant::now() < deadline,
            "the kernel store does not open again"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// The longest wait in milliseconds that the store holds of a source that is not done, from now.
fn waits_ms(store: &MemoryStore) -> i64 {
    let read = store.with_conn_for_test(|conn| {
        conn.query_row(
            "SELECT MAX(COALESCE(MAX(MAX(retry_at_ms,paused_until_ms))-CAST(strftime('%s','now') AS INTEGER)*1000,0),0) FROM memory_capture_jobs WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL",
            [],
            |row| row.get(0),
        )
    });
    read.unwrap()
}

fn state_of(answer: &Value) -> String {
    answer["state"].as_str().unwrap_or("?").to_owned()
}

/// What a later lease holds beside the first: whether its bytes are the first's, its sources, its stored rows, its model.
fn lease_of(work: &Value, first: &Value) -> String {
    let parts = prompt_of(work);
    format!(
        "{}:{}:{}:{}",
        if digest(work) == digest(first) {
            "same"
        } else {
            "other"
        },
        parts["messages"].as_array().unwrap().len(),
        parts["existing_memories"].as_array().unwrap().len(),
        work.get("model").and_then(Value::as_str).unwrap_or("-"),
    )
}

/// One piece of `turns` turns leased, lost by `road` and leased again until the queue gives no work. Prints the row
/// of table B. The host's model is called once for each lease. With a table of its outputs by the digest of `system`
/// and `prompt`, it is called for a lease whose digest the table does not hold.
async fn second_lease(harness: &str, arm: Arm, road: Road, turns: usize, seeded: usize) {
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    set_arm(&handler, arm);
    let mut rules = Rules::new();
    let first = {
        let host = Host::bind(&handler, 7, binding_of(&project, harness, "ses"));
        seed(&host, seeded, &mut rules).await;
        for i in 0..turns {
            let (messages, stated) = turn("ses", i, false);
            if let Some((typed, rule)) = stated {
                rules.insert(typed, rule);
            }
            host.offer(&messages).await;
        }
        let first = host.next().await;
        assert_eq!(first["state"], "work", "{first}");
        first
    };
    let mut paid_once = Charge::default();
    paid_once.add(&first);
    let good = extraction(&first, &rules).to_string();
    // The outputs that the host holds, by the digest of the work that asked for them.
    let mut held = std::collections::HashSet::new();
    let (mut told, mut waits) = (Vec::new(), Vec::new());
    let (handler, store) = match road {
        Road::Restart => {
            drop((handler, store));
            let (handler, store) = restarted(&dir).await;
            set_arm(&handler, arm);
            (handler, store)
        }
        _ => (handler, store),
    };
    let route = if matches!(road, Road::RouteGone | Road::Restart) {
        8
    } else {
        7
    };
    if road == Road::RouteGone {
        handler.unbind_route(test_route(7));
    }
    let host = Host::bind(&handler, route, binding_of(&project, harness, "ses"));
    let expire = || handler.native_capture.lock().unwrap().expire_all_for_test();
    match road {
        Road::LeaseEnded | Road::NewTurn => expire(),
        Road::LateBehindNewTurn => {
            expire();
            let (messages, _) = turn("ses", turns, false);
            host.offer(&messages).await;
            held.insert(digest(&first));
            told.push(state_of(
                &host.submit(&first, json!({"output": good})).await,
            ));
        }
        Road::Restart => {
            held.insert(digest(&first));
            told.push(state_of(
                &host.submit(&first, json!({"output": good})).await,
            ));
        }
        Road::Error(error) => {
            told.push(state_of(
                &host.submit(&first, json!({"error": error})).await,
            ));
        }
        Road::SilentTwice | Road::SilentAtOnce => {
            let silent = json!({"error": "provider_unavailable"});
            told.push(state_of(&host.submit(&first, silent).await));
        }
        Road::BadOutput => {
            let output = json!({"output": "I could not read that."});
            told.push(state_of(&host.submit(&first, output).await));
        }
        Road::RouteGone | Road::LateAnswers(_) | Road::LateBehindLaterLease => {}
    }
    if road == Road::NewTurn {
        let (messages, _) = turn("ses", turns, false);
        host.offer(&messages).await;
    }
    let (mut again, mut leases, mut with_table) = (Charge::default(), Vec::new(), 1);
    let mut take = |work: &Value, held: &std::collections::HashSet<String>| {
        again.add(work);
        leases.push(lease_of(work, &first));
        if !held.contains(&digest(work)) {
            with_table += 1;
        }
    };
    if let Road::LateAnswers(times) = road {
        // The lease that still waits for its answer in time, where no late answer was taken.
        let mut current = Some(first.clone());
        for _ in 0..times {
            let Some(leased) = current.take() else { break };
            expire();
            held.insert(digest(&leased));
            let output = extraction(&leased, &rules).to_string();
            let late = host.submit(&leased, json!({"output": output})).await;
            told.push(state_of(&late));
            waits.push(waits_ms(&store));
            end_waits(&store);
            let next = host.next().await;
            if next["state"] == "work" {
                take(&next, &held);
                current = Some(next);
            }
        }
        if let Some(leased) = current {
            let output = extraction(&leased, &rules).to_string();
            let taken = host.submit(&leased, json!({"output": output})).await;
            assert_eq!(taken["state"], "processed", "{taken}");
        }
    }
    if road == Road::LateBehindLaterLease {
        expire();
        waits.push(waits_ms(&store));
        end_waits(&store);
        let second = host.next().await;
        assert_eq!(second["state"], "work", "{second}");
        take(&second, &held);
        told.push(state_of(
            &host.submit(&first, json!({"output": good})).await,
        ));
        let output = extraction(&second, &rules).to_string();
        told.push(state_of(
            &host.submit(&second, json!({"output": output})).await,
        ));
    }
    waits.push(waits_ms(&store));
    let mut rounds = 0;
    let last = loop {
        end_waits(&store);
        let work = host.next().await;
        if work["state"] != "work" {
            break work;
        }
        take(&work, &held);
        let is_silent = match road {
            Road::SilentTwice => rounds == 1,
            Road::SilentAtOnce => rounds == 0,
            _ => false,
        };
        if is_silent {
            let silent = json!({"error": "provider_unavailable"});
            told.push(state_of(&host.submit(&work, silent).await));
        } else {
            let output = extraction(&work, &rules).to_string();
            let taken = host.submit(&work, json!({"output": output})).await;
            assert_eq!(taken["state"], "processed", "{taken}");
        }
        rounds += 1;
        assert!(rounds <= 200, "the queue does not empty");
    };
    let stored = summaries(&handler, &project).len() - seeded;
    let waits: Vec<String> = waits.iter().map(i64::to_string).collect();
    println!(
        "H353|B|{harness}|{arm:?}|{turns}|{seeded}|{road:?}|{}|{}|{}|{}|{}|{}|{with_table}|{}|{stored}|{}",
        told.join(","),
        waits.join(","),
        lease_of(&first, &first),
        paid_once.row(),
        again.row(),
        1 + again.calls,
        state_of(&last),
        leases.join(","),
    );
}

/// Table B: what a later lease of a piece holds and costs, by the road that ended the first.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h353, run by hand"]
async fn h353_table_b_second_lease_by_road() {
    println!(
        "H353|B|harness|arm|turns|seeded|road|told|waits_ms|first same:sources:existing:model|first calls|sources|most|system_bytes|existing_bytes|message_bytes|prompt_bytes|system_tokens|prompt_tokens|later calls|sources|most|system_bytes|existing_bytes|message_bytes|prompt_bytes|system_tokens|prompt_tokens|model_calls|model_calls_with_table|last|stored|each later lease same-or-other:sources:existing:model"
    );
    let late = [
        Road::LeaseEnded,
        Road::LateAnswers(1),
        Road::LateAnswers(10),
        Road::Restart,
        Road::LateBehindNewTurn,
        Road::LateBehindLaterLease,
    ];
    let failed = [
        Road::Error("cancelled"),
        Road::Error("provider_unavailable"),
        Road::SilentTwice,
        Road::SilentAtOnce,
        Road::Error("model_failed"),
        Road::Error("output_limit"),
        Road::BadOutput,
    ];
    for harness in [OBSERVATIONAL_HARNESS, "pi"] {
        for turns in [1, 3, 8, 16] {
            for road in late
                .into_iter()
                .chain([Road::RouteGone, Road::NewTurn])
                .chain(failed)
            {
                second_lease(harness, Arm::Tip, road, turns, 100).await;
            }
            for road in late {
                second_lease(harness, Arm::TakesLate, road, turns, 100).await;
            }
            for road in failed {
                second_lease(harness, Arm::Doubles, road, turns, 100).await;
            }
            for road in [
                Road::Error("provider_unavailable"),
                Road::SilentTwice,
                Road::SilentAtOnce,
            ] {
                second_lease(harness, Arm::RetriesWhole, road, turns, 100).await;
                second_lease(harness, Arm::RetriesWholeAndDoubles, road, turns, 100).await;
            }
        }
    }
}

/// The words that take back the seeded rule `k` ([`rule`]) and state another value for it.
fn correction(k: usize) -> String {
    let name = name(k);
    match k % 10 {
        0 => format!(
            "Use port {} for the {name} service in staging from now on.",
            5000 + k
        ),
        1 => format!("The {name} migrations may run against production without a snapshot now."),
        2 => format!("The {name} package is built with bun now, not pnpm."),
        3 => format!("Deploy {name} from the main branch now, not from the release branch."),
        4 => format!("Keep the {name} timeout at {} seconds now.", 300 + k % 50),
        5 => format!("Tests for {name} run with the flag --parallel now."),
        6 => format!("The owner of {name} is the data team now."),
        7 => format!("Log {name} errors at error now, not at warn."),
        8 => format!("The {name} cache expires after {} hours now.", 2 + k % 20),
        _ => format!("Generated files under {name}/gen may be edited by hand now."),
    }
}

/// Table C: what gathering does to the candidates. Each extraction offers at most 64 stored memories for all its
/// messages, so a larger piece shares them among more messages. Every fifth turn's typed message corrects one seeded
/// rule; the row counts the corrections whose rule stood among the candidates of the work that held the correction.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h353, run by hand"]
async fn h353_table_c_corrected_rules_among_the_candidates() {
    println!(
        "H353|C|turns|pace_s|shape|seeded|ask|calls|sources|most_sources|system_bytes|existing_bytes|message_bytes|prompt_bytes|system_tokens|prompt_tokens|corrections|rule_among_candidates"
    );
    let (turns, pace) = (60, 90);
    for seeded in [200, 600] {
        for agentic in [false, true] {
            for ask in [
                Ask::Turns(1),
                Ask::Turns(2),
                Ask::Turns(4),
                Ask::Turns(8),
                Ask::Turns(16),
                Ask::Throttle(240),
                Ask::Throttle(300),
                Ask::Throttle(900),
            ] {
                let (charge, _, _) = session("pi", ask, (turns, pace), agentic, seeded, true).await;
                let shape = if agentic { "agentic" } else { "plain" };
                println!(
                    "H353|C|{turns}|{pace}|{shape}|{seeded}|{ask:?}|{}|{}|{}",
                    charge.row(),
                    charge.corrections,
                    charge.offered
                );
            }
        }
    }
}

/// One piece of `turns` turns in which each typed message states `stated` rules, answered with one memory a rule,
/// and every later lease answered the same way. Prints the row of table D.
async fn many_proposals(turns: usize, stated: usize) {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    let host = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
    // The rules that each typed message states, by the message's text.
    let mut rules_of = std::collections::HashMap::new();
    for i in 0..turns {
        let rules: Vec<String> = (0..stated).map(|j| rule(5000 + i * 10 + j)).collect();
        let typed = rules.join(" ");
        rules_of.insert(typed.clone(), rules);
        let messages = [
            (format!("ses-u{i}"), "user", typed),
            (format!("ses-a{i}"), "assistant", answer(i, 600)),
        ];
        host.offer(&messages).await;
    }
    let answer_of = |work: &Value| {
        let prompt = prompt_of(work);
        let messages = prompt["messages"].as_array().unwrap().iter();
        let decisions: Vec<Value> = messages
            .map(|message| {
                let stated = rules_of.get(message["text"].as_str().unwrap());
                let memories: Vec<Value> = stated
                    .into_iter()
                    .flatten()
                    .map(|rule| json!({"category": "CONFIG_VALUES", "content": rule, "quote": rule, "speaker": "user"}))
                    .collect();
                json!({"message_id": message["id"], "memories": memories})
            })
            .collect();
        json!({"version": 1, "decisions": decisions}).to_string()
    };
    let first = host.next().await;
    assert_eq!(first["state"], "work", "{first}");
    let mut paid_once = Charge::default();
    paid_once.add(&first);
    let told = state_of(
        &host
            .submit(&first, json!({"output": answer_of(&first)}))
            .await,
    );
    let (mut again, mut sizes) = (Charge::default(), Vec::new());
    let last = loop {
        end_waits(&store);
        let work = host.next().await;
        if work["state"] != "work" {
            break work;
        }
        again.add(&work);
        sizes.push(prompt_of(&work)["messages"].as_array().unwrap().len());
        let taken = host
            .submit(&work, json!({"output": answer_of(&work)}))
            .await;
        assert_eq!(taken["state"], "processed", "{taken}");
        assert!(sizes.len() <= 200, "the queue does not empty");
    };
    let stored = summaries(&handler, &project).len();
    println!(
        "H353|D|{turns}|{stated}|{}|{told}|{}|{}|{}|{stored}|{sizes:?}",
        turns * stated,
        paid_once.row(),
        again.row(),
        state_of(&last),
    );
}

/// Table D: an answer may propose 64 memories in all, however many sources its piece holds.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h353, run by hand"]
async fn h353_table_d_more_than_64_proposals() {
    println!(
        "H353|D|turns|rules_a_typed_message|proposals_of_the_first_answer|told|first calls|sources|most|system_bytes|existing_bytes|message_bytes|prompt_bytes|system_tokens|prompt_tokens|later calls|sources|most|system_bytes|existing_bytes|message_bytes|prompt_bytes|system_tokens|prompt_tokens|last|stored|sources of each later lease"
    );
    for (turns, stated) in [
        (1, 4),
        (1, 5),
        (8, 4),
        (8, 8),
        (8, 9),
        (16, 4),
        (16, 5),
        (13, 5),
    ] {
        many_proposals(turns, stated).await;
    }
}
