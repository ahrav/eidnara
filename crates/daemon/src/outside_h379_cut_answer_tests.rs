//! Outside seat h379 (explore, fields): what a cut leaves of an extraction answer that the host's account paid for.
//!
//! These are measurements, kept on the seat's own branch and run by hand:
//!
//! ```text
//! cargo test --locked -p daemon --lib h379_ -- --ignored --nocapture --test-threads=1
//! ```
//!
//! They drive the daemon's own handler (`memory.capture`, `memory.capture.next`, `memory.capture.submit`) with no
//! model. The scripted answer of an extraction holds one decision for each source of the work, in the work's order:
//! one memory for each rule that a user message states and none for an assistant's message. A row of a table is one
//! line that begins `H379|`.

use super::*;
use crate::memory_capture::CAPTURE_SYSTEM_PROMPT;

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

fn count(store: &MemoryStore, statement: &str) -> i64 {
    let read = store.with_conn_for_test(|conn| conn.query_row(statement, [], |row| row.get(0)));
    read.unwrap()
}

const NAMES: [&str; 10] = [
    "billing", "search", "ingest", "gateway", "auth", "mailer", "ledger", "router", "indexer",
    "planner",
];

/// A rule that a user states, new for each `i`, as one sentence.
fn rule(i: usize) -> String {
    let name = format!("{}{i}", NAMES[i % NAMES.len()]);
    match i % 5 {
        0 => format!("Use port {} for the {name} service in staging.", 4000 + i),
        1 => format!("Keep the {name} timeout at {} seconds.", 30 + i % 50),
        2 => format!("Deploy {name} from the release branch only."),
        3 => format!("Tests for {name} run with the flag --serial."),
        _ => format!("Log {name} errors at warn, not at error."),
    }
}

/// An assistant's text of about `bytes` bytes that states no rule.
fn reply(i: usize, bytes: usize) -> String {
    let name = format!("{}{i}", NAMES[i % NAMES.len()]);
    let mut text = String::new();
    let mut k = 0;
    while text.len() < bytes {
        let line = match (i + k) % 4 {
            0 => format!("I read {name}/src/lib.rs and the failing case passes an empty slice. "),
            1 => format!(
                "The function returns early at line {} before the counter is reset. ",
                40 + (i * 7 + k * 13) % 400
            ),
            2 => format!("I changed the loop and added a test named {name}_empty_input_{k}. "),
            _ => format!(
                "Running the suite now: {} passed, 0 failed. ",
                120 + (i * 3 + k) % 300
            ),
        };
        text.push_str(&line);
        k += 1;
    }
    text.trim_end().to_owned()
}

/// What a piece is made of: its turns, the rules that each typed message states, and the bytes of each reply.
#[derive(Clone, Copy)]
struct Shape {
    turns: usize,
    rules: usize,
    reply_bytes: usize,
}

impl Shape {
    fn sources(self) -> usize {
        self.turns * 2
    }

    fn stated(self) -> usize {
        self.turns * self.rules
    }
}

/// The rules that each typed message states, by the message's text.
type Rules = std::collections::HashMap<String, Vec<String>>;

type Message = (String, &'static str, String);

/// The two messages of turn `i`: what the user typed, which is its rules and nothing else, and the reply.
fn turn(shape: Shape, i: usize, rules: &mut Rules) -> Vec<Message> {
    let stated: Vec<String> = (0..shape.rules)
        .map(|k| rule(i * shape.rules + k))
        .collect();
    let typed = stated.join(" ");
    rules.insert(typed.clone(), stated);
    vec![
        (format!("ses-u{i}"), "user", typed),
        (
            format!("ses-a{i}"),
            "assistant",
            reply(i, shape.reply_bytes),
        ),
    ]
}

/// The scripted extractor's answer to `work`, and the place behind each of its decisions. The answer is written as a
/// model writes it, one decision behind the other with no white space.
fn scripted(work: &Value, rules: &Rules) -> (String, Vec<usize>) {
    let prompt = prompt_of(work);
    let mut answer = String::from("{\"version\":1,\"decisions\":[");
    let mut edges = Vec::new();
    for (index, message) in prompt["messages"].as_array().unwrap().iter().enumerate() {
        let stated = rules
            .get(message["text"].as_str().unwrap())
            .filter(|_| message["role"] == "user");
        let memories: Vec<Value> = stated
            .into_iter()
            .flatten()
            .map(|rule| json!({"category": "CONFIG_VALUES", "content": rule, "quote": rule, "speaker": "user"}))
            .collect();
        if index > 0 {
            answer.push(',');
        }
        answer.push_str(&json!({"message_id": message["id"], "memories": memories}).to_string());
        edges.push(answer.len());
    }
    answer.push_str("]}");
    (answer, edges)
}

/// What the host does with an answer that was cut, and what the daemon makes of it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Arm {
    /// The host hands back none of the text and names the cut by one of the words a plugin has for it. The tip.
    Word(&'static str),
    /// The host hands back the text as far as it came. The tip.
    Text,
    /// The host hands back the text, and the daemon keeps its whole decisions. The first prototype.
    Keep,
    /// As `Keep`, and the request behind a cut holds what the cut answer had room for. Both prototypes.
    KeepSized,
    /// The host hands back the text and names the cut beside it, and the daemon answers as the tip does: the text
    /// is dropped and the word stands.
    TextWord(&'static str),
    /// As `TextWord`, and the daemon keeps the whole decisions; where there is none, the word stands.
    KeepWord(&'static str),
}

impl Arm {
    fn name(self) -> String {
        match self {
            Self::Word(word) => format!("tip:{word}"),
            Self::Text => "tip:text".to_owned(),
            Self::Keep => "keep".to_owned(),
            Self::KeepSized => "keep+size".to_owned(),
            Self::TextWord(word) => format!("tip:text+{word}"),
            Self::KeepWord(word) => format!("keep+{word}"),
        }
    }

    fn keeps(self) -> bool {
        matches!(self, Self::Keep | Self::KeepSized | Self::KeepWord(_))
    }
}

fn set_arm(handler: &Handler, arm: Arm) {
    let mut state = handler.native_capture.lock().unwrap();
    state.keeps_cut_for_test = Some(arm.keeps());
    state.sizes_behind_cut_for_test = Some(arm == Arm::KeepSized);
}

/// Which answers are cut, and behind how many bytes.
#[derive(Clone, Copy)]
enum Cut {
    /// No answer.
    Never,
    /// The first answer alone.
    First(usize),
    /// Every answer that is longer, as a time limit or an output limit cuts it.
    Each(usize),
    /// No answer, and the host takes the first one for cut all the same, as where its limit ran out behind the
    /// answer's last byte.
    Called,
}

/// What one run asked of the host's model and what came of it.
#[derive(Default)]
struct Tally {
    calls: usize,
    cut_calls: usize,
    sources_asked: usize,
    most_sources: usize,
    /// The statement readings that the host's model answered, where table G turns them on. `calls` counts the
    /// extractions alone.
    reading_calls: usize,
    input_bytes: usize,
    /// The bytes of the answers as far as the model wrote them, and those of them that stood in a decision the
    /// daemon took.
    output_paid: usize,
    output_used: usize,
    /// The waits that the store held when the host asked again, each the time until its first source was due.
    waited_ms: i64,
    told: Vec<String>,
    last: String,
    stored_rules: usize,
    stored_sources: i64,
    given_up: i64,
    pending: i64,
    failures: i64,
    attempts: i64,
    summaries: Vec<String>,
    /// The product's own count of the project's extraction calls, as its status gives it: the calls, those of them
    /// with no report of their tokens, those it could not use, and the input and output tokens reported.
    meter: String,
}

const PENDING: &str = "commit_seq IS NULL AND abandoned_at_ms IS NULL";

/// Whether the route of a run reads each typed message for its standing statements ahead of its extraction
/// (`memory.statement_reading.enabled`, which is off by default). Table G sets it for its own runs.
static READS_STATEMENTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether a host that names a cut beside its text sends the counts of the call's opening with it, where it has no
/// report of the call's stop. Table H sets it for its own runs.
static SENDS_OPENING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The time until the first source that waits is due, by the store's own columns.
fn next_due_ms(store: &MemoryStore) -> i64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let due = count(
        store,
        &format!(
            "SELECT COALESCE(MIN(MAX(retry_at_ms,paused_until_ms)),0) FROM memory_capture_jobs WHERE {PENDING}"
        ),
    );
    (due - now).max(0)
}

/// Ends every wait that the store holds of a source: the clock does not run here.
fn end_waits(store: &MemoryStore) {
    sql(
        store,
        "UPDATE memory_capture_jobs SET retry_at_ms=0,paused_until_ms=0",
    );
}

/// The text of each memory that every reader of `project` is served, sorted.
fn summaries(handler: &Handler, project: &Path) -> Vec<String> {
    let read = kernel_routes::read::read_visible(
        &handler.kernel.kernel_store().unwrap(),
        &kernel_routes::ProjectBinding::new(project).read_by(None),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("memory"),
    );
    let decisions = read.unwrap().decisions.into_values();
    let mut summaries: Vec<String> = decisions.map(|decision| decision.payload.summary).collect();
    summaries.sort();
    summaries
}

/// The calls of one run at the most: a queue that a limit lets no arm empty is left there.
const MOST_CALLS: usize = 300;
/// The bytes of an answer ahead of its first decision.
const HEAD: usize = "{\"version\":1,\"decisions\":[".len();

/// The sources that the store took an answer for: those it committed and those whose plan it froze.
fn taken(store: &MemoryStore) -> i64 {
    count(
        store,
        "SELECT COUNT(*) FROM memory_capture_jobs WHERE commit_seq IS NOT NULL OR prepared_json IS NOT NULL",
    )
}

/// The first answer's layout, and how many sources the store had taken behind the first cut answer.
#[derive(Default)]
struct First {
    bytes: usize,
    edges: Vec<usize>,
    taken_behind_cut: Option<i64>,
}

/// One piece of `shape` offered turn by turn, and the host's model asked until the queue gives no work or
/// [`MOST_CALLS`] calls were made. The host asks again when the first source that waits is due.
async fn run(arm: Arm, shape: Shape, cut: Cut) -> (Tally, First) {
    run_on(arm, shape, cut, 0, "pi").await
}

/// As [`run`], on a project that holds `seeded` rules of an earlier session, and on a route of `harness`: `cli` is
/// the route of a contract host, which runs the work on a model of its own.
async fn run_on(arm: Arm, shape: Shape, cut: Cut, seeded: usize, harness: &str) -> (Tally, First) {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    set_arm(&handler, arm);
    let mut binding = binding_of(&project, harness, "ses");
    if READS_STATEMENTS.load(std::sync::atomic::Ordering::Relaxed) {
        binding.config.statement_reading = crate::config::StatementReadingConfig {
            enabled: true,
            ..Default::default()
        };
    }
    let host = Host::bind(&handler, 7, binding);
    let mut rules = Rules::new();
    for start in (0..seeded).step_by(16) {
        let messages: Vec<Message> = (start..seeded.min(start + 16))
            .map(|i| {
                let rule = rule(10_000 + i);
                rules.insert(rule.clone(), vec![rule.clone()]);
                (format!("seed-{i}"), "user", rule)
            })
            .collect();
        host.offer(&messages).await;
        loop {
            let work = host.next().await;
            if work["state"] != "work" {
                break;
            }
            let (answer, _) = scripted(&work, &rules);
            let told = host.submit(&work, json!({"output": answer})).await;
            assert_eq!(told["state"], "processed", "{told}");
        }
    }
    assert_eq!(summaries(&handler, &project).len(), seeded);
    for i in 0..shape.turns {
        host.offer(&turn(shape, i, &mut rules)).await;
    }
    let (mut tally, mut first) = (Tally::default(), First::default());
    loop {
        tally.waited_ms += next_due_ms(&store);
        end_waits(&store);
        let work = host.next().await;
        if work["state"] != "work" || tally.calls >= MOST_CALLS {
            tally.last = work["state"].as_str().unwrap_or("?").to_owned();
            break;
        }
        if work["system"] != CAPTURE_SYSTEM_PROMPT {
            // A statement reading of one typed message, which table G turns on: the scripted reader names each of
            // the message's rules as a lasting statement of the user. No reading is cut.
            let message = prompt_of(&work)["message"].as_str().unwrap().to_owned();
            let statements: Vec<Value> = (rules.get(&message).into_iter().flatten())
                .map(|rule| json!({"quote": rule, "holds": "lasting", "speaker": "user", "category": "CONFIG_VALUES"}))
                .collect();
            tally.reading_calls += 1;
            tally.input_bytes +=
                work["system"].as_str().unwrap().len() + work["prompt"].as_str().unwrap().len();
            let read = json!({"statements": statements}).to_string();
            let told = host.submit(&work, json!({"output": read})).await;
            assert_eq!(told["state"], "processed", "{told}");
            continue;
        }
        let (answer, edges) = scripted(&work, &rules);
        tally.calls += 1;
        tally.sources_asked += edges.len();
        tally.most_sources = tally.most_sources.max(edges.len());
        let asked = work["system"].as_str().unwrap().len() + work["prompt"].as_str().unwrap().len();
        tally.input_bytes += asked;
        // What the host says its call took, at four bytes a token, where its harness has a report: Pi has one for
        // a whole answer and for one cut at the output limit, and none at the time limit or at a broken stream.
        let usage = |output: usize| json!({"input": asked / 4, "output": output / 4, "cache_read": 0, "cache_write": 0});
        if tally.calls == 1 {
            (first.bytes, first.edges) = (answer.len(), edges.clone());
        }
        let limit = match cut {
            Cut::First(bytes) if tally.calls == 1 => bytes,
            Cut::Each(bytes) => bytes,
            _ => usize::MAX,
        };
        let called = matches!(cut, Cut::Called) && tally.calls == 1;
        if answer.len() <= limit && !called {
            tally.output_paid += answer.len();
            tally.output_used += answer.len();
            let whole = json!({"output": answer, "usage": usage(answer.len())});
            let told = host.submit(&work, whole).await;
            assert_eq!(told["state"], "processed", "{told}");
            continue;
        }
        let limit = limit.min(answer.len());
        let text = &answer[..limit];
        tally.cut_calls += 1;
        tally.output_paid += text.len();
        let mut fields = match arm {
            Arm::Word(word) => json!({"error": word}),
            Arm::TextWord(word) | Arm::KeepWord(word) => json!({"output": text, "cut": word}),
            _ => json!({"output": text}),
        };
        let reports = match arm {
            Arm::Word(word) | Arm::TextWord(word) | Arm::KeepWord(word) => word == "output_limit",
            _ => true,
        };
        if reports {
            fields["usage"] = usage(text.len());
        } else if matches!(arm, Arm::TextWord(_) | Arm::KeepWord(_))
            && SENDS_OPENING.load(std::sync::atomic::Ordering::Relaxed)
        {
            // The counts of the call's opening, which Pi's executor sends with a cut under its switch: the input
            // whole and one token of output.
            fields["usage"] =
                json!({"input": asked / 4, "output": 1, "cache_read": 0, "cache_write": 0});
        }
        let told = host.submit(&work, fields).await;
        if arm.keeps() {
            // The bytes of the decisions that closed ahead of the cut.
            let whole = edges.iter().filter(|&&edge| edge <= limit).count();
            let from = |index: usize| {
                index
                    .checked_sub(1)
                    .map_or(HEAD, |before| edges[before] + 1)
            };
            tally.output_used += (0..whole)
                .map(|index| edges[index] - from(index))
                .sum::<usize>();
        }
        tally
            .told
            .push(told["state"].as_str().unwrap_or("?").to_owned());
        first.taken_behind_cut.get_or_insert_with(|| taken(&store));
    }
    let jobs = |condition: &str| {
        count(
            &store,
            &format!("SELECT COUNT(*) FROM memory_capture_jobs WHERE {condition}"),
        )
    };
    tally.stored_sources = jobs("commit_seq IS NOT NULL");
    tally.given_up = jobs("commit_seq IS NULL AND abandoned_at_ms IS NOT NULL");
    tally.pending = jobs(PENDING);
    tally.failures = count(
        &store,
        "SELECT COALESCE(SUM(failures),0) FROM memory_capture_jobs",
    );
    tally.attempts = count(
        &store,
        "SELECT COALESCE(SUM(attempts),0) FROM memory_capture_jobs",
    );
    tally.summaries = summaries(&handler, &project);
    tally.meter = (handler.model_usage)
        .status(&binding_of(&project, harness, "ses"))
        .and_then(|status| serde_json::to_value(status).ok())
        .and_then(|status| {
            let rows = status["project"].as_array()?;
            let row = rows.iter().find(|row| row["kind"] == "extraction")?;
            Some(format!(
                "{}/{}/{}/{}/{}",
                row["calls"], row["unreported"], row["refused"], row["input"], row["output"]
            ))
        })
        .unwrap_or_else(|| "none".to_owned());
    tally.stored_rules = tally.summaries.len() - seeded;
    (tally, first)
}

/// The words that the first cut answers were told, the first three of them.
fn told(tally: &Tally) -> String {
    let first: Vec<&str> = tally.told.iter().take(3).map(String::as_str).collect();
    if first.is_empty() {
        "-".to_owned()
    } else {
        first.join(",")
    }
}

/// Table A: the first answer of one piece cut once, by the place of the cut and by what the host and the daemon do
/// with a cut answer. The later answers come whole.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h379, run by hand"]
async fn h379_table_a_one_cut_by_its_place() {
    let shape = Shape {
        turns: 8,
        rules: 2,
        reply_bytes: 600,
    };
    let (uncut, layout) = run(Arm::Text, shape, Cut::Never).await;
    assert_eq!(uncut.stored_rules, shape.stated());
    println!(
        "H379|A|uncut|sources={}|answer_bytes={}|calls={}|input_bytes={}|stored_rules={}|stored_sources={}",
        shape.sources(),
        layout.bytes,
        uncut.calls,
        uncut.input_bytes,
        uncut.stored_rules,
        uncut.stored_sources
    );
    println!(
        "H379|A|arm|place|cut_bytes|whole_at_cut|told|taken_behind_cut|calls|sources_asked|input_bytes|output_paid|output_used|stored_rules|stored_sources|given_up|pending|failures|attempts|waited_ms|same_as_uncut"
    );
    // The place behind the `k`th decision, and one inside the decision behind it.
    let edge = |k: usize| k.checked_sub(1).map_or(HEAD, |before| layout.edges[before]);
    let inside = |k: usize| (edge(k) + layout.edges[k]) / 2;
    let n = shape.sources();
    let places = [
        ("inside-1".to_owned(), inside(0)),
        ("behind-1".to_owned(), edge(1)),
        ("inside-2".to_owned(), inside(1)),
        ("behind-4".to_owned(), edge(4)),
        ("inside-5".to_owned(), inside(4)),
        ("behind-8".to_owned(), edge(8)),
        ("behind-12".to_owned(), edge(12)),
        (format!("inside-{n}"), inside(n - 1)),
        (format!("behind-{n}"), edge(n)),
        ("last-byte".to_owned(), layout.bytes - 1),
    ];
    let arms = [
        Arm::Word("output_limit"),
        Arm::Word("provider_unavailable"),
        Arm::Word("cancelled"),
        Arm::Text,
        Arm::Keep,
        Arm::KeepSized,
    ];
    for arm in arms {
        for (place, bytes) in &places {
            let (tally, first) = run(arm, shape, Cut::First(*bytes)).await;
            println!(
                "H379|A|{}|{place}|{bytes}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                arm.name(),
                layout.edges.iter().filter(|&&edge| edge <= *bytes).count(),
                told(&tally),
                first.taken_behind_cut.unwrap_or(-1),
                tally.calls,
                tally.sources_asked,
                tally.input_bytes,
                tally.output_paid,
                tally.output_used,
                tally.stored_rules,
                tally.stored_sources,
                tally.given_up,
                tally.pending,
                tally.failures,
                tally.attempts,
                tally.waited_ms,
                tally.summaries == uncut.summaries
            );
        }
    }
}

/// Table B: every answer that is longer than a limit is cut there, as a time limit at a model's rate or an output
/// limit cuts it, by the size of the piece, the limit and the arm.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h379, run by hand"]
async fn h379_table_b_a_limit_on_each_answer() {
    println!(
        "H379|B|sources|stated|answer_bytes|limit|limit_bytes|arm|told|calls|cut_calls|sources_asked|most_sources|input_bytes|output_paid|output_used|stored_rules|stored_sources|given_up|pending|failures|waited_ms|last"
    );
    for turns in [4, 8, 16] {
        let shape = Shape {
            turns,
            rules: 2,
            reply_bytes: 600,
        };
        let (uncut, layout) = run(Arm::Text, shape, Cut::Never).await;
        assert_eq!(uncut.stored_rules, shape.stated());
        let limits = [
            ("none", usize::MAX),
            ("3/4", layout.bytes * 3 / 4),
            ("1/2", layout.bytes / 2),
            ("1/4", layout.bytes / 4),
            ("1/8", layout.bytes / 8),
            ("under-one", 120),
        ];
        for (limit, bytes) in limits {
            for arm in [
                Arm::Word("output_limit"),
                Arm::Word("provider_unavailable"),
                Arm::Text,
                Arm::Keep,
                Arm::KeepSized,
            ] {
                let (tally, _) = run(arm, shape, Cut::Each(bytes)).await;
                println!(
                    "H379|B|{}|{}|{}|{limit}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                    shape.sources(),
                    shape.stated(),
                    layout.bytes,
                    if bytes == usize::MAX { 0 } else { bytes },
                    arm.name(),
                    told(&tally),
                    tally.calls,
                    tally.cut_calls,
                    tally.sources_asked,
                    tally.most_sources,
                    tally.input_bytes,
                    tally.output_paid,
                    tally.output_used,
                    tally.stored_rules,
                    tally.stored_sources,
                    tally.given_up,
                    tally.pending,
                    tally.failures,
                    tally.waited_ms,
                    tally.last
                );
            }
        }
    }
}

/// What the reader of a cut answer leaves to the tip's reader, and what it keeps: every decision that closed ahead
/// of the answer's end, with its own bytes, and no torn one.
#[test]
fn h379_the_reader_keeps_the_decisions_that_closed_and_no_other() {
    use crate::memory_capture::whole_decisions_of_cut as kept;
    let a = r#"{"message_id":"a","memories":[]}"#;
    // A quotation that holds what closes a decision is no end of one.
    let b = r#"{"message_id":"b","memories":[{"category":"NAMING","content":"x }]}","quote":"x }]}"}]}"#;
    let whole = format!(r#"{{"version":1,"decisions":[{a},{b}]}}"#);
    let only_a = format!(r#"{{"version":1,"decisions":[{a}]}}"#);
    // A whole answer, bare or in a fence that closes, is left to the tip's reader.
    assert_eq!(kept(&whole), None);
    assert_eq!(kept(&format!("```json\n{whole}\n```")), None);
    assert_eq!(
        kept(&format!("```json\n{}\n```", &whole[..whole.len() - 3])),
        None
    );
    // So is one that is no JSON for another cause than its end, and one that does not begin as an answer does.
    let unquoted = format!(r#"{{"version":1,"decisions":[{a},{{"message_id":b,"memories":[]}}"#);
    assert_eq!(kept(&unquoted), None);
    assert_eq!(kept(&format!("Here it is: {whole}")), None);
    assert_eq!(kept(&format!("{whole} and more")), None);
    assert_eq!(kept(&format!(r#"{{"decisions":[{a},"#)), None);
    assert_eq!(kept(&format!(r#"{{"version":"1","decisions":[{a},"#)), None);
    assert_eq!(kept(&format!(r#"[{a},"#)), None);
    assert_eq!(kept(""), None);
    // At every place of a cut, the decisions that closed ahead of it are kept, bare and behind an open fence.
    let behind_a = HEAD + a.len();
    let behind_b = behind_a + 1 + b.len();
    for end in 0..whole.len() {
        let expected = if end < behind_a {
            None
        } else if end < behind_b {
            Some(only_a.clone())
        } else {
            Some(whole.clone())
        };
        assert_eq!(kept(&whole[..end]), expected, "{end}");
        assert_eq!(
            kept(&format!("```json\n{}", &whole[..end])),
            expected,
            "{end}"
        );
    }
    // White space between the members, as a model that writes lines leaves it, is read as the tip reads it.
    let spaced = format!("{{\n  \"version\": 1,\n  \"decisions\": [\n    {a},\n    {b}\n  ");
    assert_eq!(kept(&spaced), Some(whole.clone()));
}

/// Table C: the first answer of a small piece cut at every place, with the daemon keeping the whole decisions. One
/// row: the places, those behind which the store holds other memories than behind the uncut answer, those at which
/// the store had taken another count of sources than the decisions that closed, those behind which a source was left
/// waiting or given up, and the most calls of a run.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h379, run by hand"]
async fn h379_table_c_a_cut_at_every_place() {
    let shape = Shape {
        turns: 3,
        rules: 2,
        reply_bytes: 200,
    };
    let step: usize = std::env::var("H379_STEP")
        .ok()
        .and_then(|step| step.parse().ok())
        .unwrap_or(1);
    for arm in [Arm::Keep, Arm::KeepSized] {
        let (uncut, layout) = run(arm, shape, Cut::Never).await;
        assert_eq!(uncut.stored_rules, shape.stated());
        let (mut places, mut differs, mut taken_not_whole, mut unsettled) = (0, 0, 0, 0);
        let (mut most_calls, mut failures) = (0, 0);
        for bytes in (1..layout.bytes).step_by(step) {
            let (tally, first) = run(arm, shape, Cut::First(bytes)).await;
            let whole = layout.edges.iter().filter(|&&edge| edge <= bytes).count();
            places += 1;
            differs += usize::from(tally.summaries != uncut.summaries);
            taken_not_whole += usize::from(first.taken_behind_cut != Some(whole as i64));
            unsettled += usize::from(
                tally.pending != 0
                    || tally.given_up != 0
                    || tally.stored_sources != shape.sources() as i64,
            );
            most_calls = most_calls.max(tally.calls);
            // A cut ahead of the first decision's end keeps nothing, and the tip's failure stands for each source.
            failures += usize::from(whole > 0 && tally.failures != 0);
        }
        println!(
            "H379|C|arm|sources|answer_bytes|places|differs_from_uncut|taken_not_whole|unsettled|failures_behind_a_kept_cut|most_calls"
        );
        println!(
            "H379|C|{}|{}|{}|{places}|{differs}|{taken_not_whole}|{unsettled}|{failures}|{most_calls}",
            arm.name(),
            shape.sources(),
            layout.bytes
        );
    }
}

/// Table D: the limit of table B on a project that already holds rules, which every later request carries as its
/// reference memories, and on the route of a contract host.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h379, run by hand"]
async fn h379_table_d_stored_rules_and_a_contract_host() {
    println!(
        "H379|D|harness|seeded|sources|answer_bytes|limit|limit_bytes|arm|told|calls|cut_calls|sources_asked|input_bytes|output_paid|output_used|stored_rules|stored_sources|given_up|pending|failures|waited_ms|last"
    );
    let shape = Shape {
        turns: 8,
        rules: 2,
        reply_bytes: 600,
    };
    for (harness, seeded) in [("pi", 0), ("pi", 64), ("cli", 0), ("cli", 64)] {
        let (uncut, layout) = run_on(Arm::Text, shape, Cut::Never, seeded, harness).await;
        assert_eq!(uncut.stored_rules, shape.stated());
        let limits = [
            ("none", usize::MAX),
            ("3/4", layout.bytes * 3 / 4),
            ("1/2", layout.bytes / 2),
            ("1/4", layout.bytes / 4),
        ];
        for (limit, bytes) in limits {
            for arm in [
                Arm::Word("output_limit"),
                Arm::Word("provider_unavailable"),
                Arm::Text,
                Arm::Keep,
                Arm::KeepSized,
            ] {
                let (tally, _) = run_on(arm, shape, Cut::Each(bytes), seeded, harness).await;
                println!(
                    "H379|D|{harness}|{seeded}|{}|{}|{limit}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                    shape.sources(),
                    layout.bytes,
                    if bytes == usize::MAX { 0 } else { bytes },
                    arm.name(),
                    told(&tally),
                    tally.calls,
                    tally.cut_calls,
                    tally.sources_asked,
                    tally.input_bytes,
                    tally.output_paid,
                    tally.output_used,
                    tally.stored_rules,
                    tally.stored_sources,
                    tally.given_up,
                    tally.pending,
                    tally.failures,
                    tally.waited_ms,
                    tally.last
                );
            }
        }
    }
}

/// Table E: the host names the cut beside the text that it hands back (`cut`), by the place of one cut, at a whole
/// answer that the host takes for cut, and under a limit that no typed message's decision fits.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h379, run by hand"]
async fn h379_table_e_the_cut_named_beside_the_text() {
    let shape = Shape {
        turns: 8,
        rules: 2,
        reply_bytes: 600,
    };
    let (uncut, layout) = run(Arm::Text, shape, Cut::Never).await;
    assert_eq!(uncut.stored_rules, shape.stated());
    println!(
        "H379|E|arm|place|cut_bytes|whole_at_cut|told|taken_behind_cut|calls|sources_asked|input_bytes|output_paid|output_used|stored_rules|stored_sources|given_up|pending|failures|attempts|waited_ms|same_as_uncut|last|meter_calls/unreported/refused/input_tokens/output_tokens"
    );
    let edge = |k: usize| k.checked_sub(1).map_or(HEAD, |before| layout.edges[before]);
    let inside = |k: usize| (edge(k) + layout.edges[k]) / 2;
    let n = shape.sources();
    let places = [
        ("inside-1".to_owned(), Cut::First(inside(0))),
        ("behind-1".to_owned(), Cut::First(edge(1))),
        ("behind-8".to_owned(), Cut::First(edge(8))),
        (format!("inside-{n}"), Cut::First(inside(n - 1))),
        ("last-byte".to_owned(), Cut::First(layout.bytes - 1)),
        ("whole-called-cut".to_owned(), Cut::Called),
        ("each-under-one".to_owned(), Cut::Each(120)),
    ];
    let arms = [
        Arm::Word("provider_unavailable"),
        Arm::TextWord("provider_unavailable"),
        Arm::KeepWord("provider_unavailable"),
        Arm::Word("output_limit"),
        Arm::TextWord("output_limit"),
        Arm::KeepWord("output_limit"),
        Arm::Word("cancelled"),
        Arm::TextWord("cancelled"),
        Arm::KeepWord("cancelled"),
        Arm::Text,
        Arm::Keep,
    ];
    for arm in arms {
        for (place, cut) in &places {
            let (tally, first) = run(arm, shape, *cut).await;
            let bytes = match cut {
                Cut::First(bytes) | Cut::Each(bytes) => *bytes,
                _ => layout.bytes,
            };
            println!(
                "H379|E|{}|{place}|{bytes}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                arm.name(),
                layout.edges.iter().filter(|&&edge| edge <= bytes).count(),
                told(&tally),
                first.taken_behind_cut.unwrap_or(-1),
                tally.calls,
                tally.sources_asked,
                tally.input_bytes,
                tally.output_paid,
                tally.output_used,
                tally.stored_rules,
                tally.stored_sources,
                tally.given_up,
                tally.pending,
                tally.failures,
                tally.attempts,
                tally.waited_ms,
                tally.summaries == uncut.summaries,
                tally.last,
                tally.meter
            );
        }
    }
}

/// A fresh handler with one piece of `turns` turns of two rules each offered and leased.
async fn leased(
    arm: Arm,
    turns: usize,
) -> (
    Handler,
    Arc<MemoryStore>,
    tempfile::TempDir,
    PathBuf,
    Rules,
    Value,
) {
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    set_arm(&handler, arm);
    let shape = Shape {
        turns,
        rules: 2,
        reply_bytes: 200,
    };
    let mut rules = Rules::new();
    let work = {
        let host = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
        for i in 0..turns {
            host.offer(&turn(shape, i, &mut rules)).await;
        }
        host.next().await
    };
    assert_eq!(work["state"], "work", "{work}");
    (handler, store, dir, project, rules, work)
}

/// The kept decisions of a cut answer can be no document where the whole answer is one: a whole answer that holds a
/// decision for each source once is forgiven a further row that names none of them, and a cut one cannot show that
/// it would have held them all. Such a kept part records no failure of the model, where the tip, handed the same
/// text, records one for each source.
#[tokio::test(flavor = "multi_thread")]
async fn h379_kept_decisions_that_are_no_document_record_no_failure() {
    let stray = "{\"message_id\":\"nobody\",\"memories\":[]},";
    let failures = |store: &MemoryStore| {
        count(
            store,
            "SELECT COALESCE(SUM(failures),0) FROM memory_capture_jobs",
        )
    };
    for (arm, expected) in [(Arm::Text, 4), (Arm::Keep, 0)] {
        // The whole answer with the stray row ahead of its decisions is taken whole.
        let (handler, store, _dir, project, rules, work) = leased(arm, 2).await;
        let host = Host::bind(&handler, 8, binding_of(&project, "pi", "ses"));
        let (answer, edges) = scripted(&work, &rules);
        let whole = format!("{}{stray}{}", &answer[..HEAD], &answer[HEAD..]);
        let told = host.submit(&work, json!({"output": whole})).await;
        assert_eq!(told["state"], "processed", "{told}");
        assert_eq!((taken(&store), failures(&store)), (4, 0));
        // Cut behind its first decision of a source, the stray row stands among what closed.
        let (handler, store, _dir, project, rules, work) = leased(arm, 2).await;
        let host = Host::bind(&handler, 8, binding_of(&project, "pi", "ses"));
        let cut = &whole[..edges[0] + stray.len()];
        let told = host.submit(&work, json!({"output": cut})).await;
        assert_eq!(told["state"], "processed", "{told}");
        assert_eq!((taken(&store), failures(&store)), (0, expected), "{arm:?}");
        // The sources are asked again, and whole answers store what the uncut answer stores.
        let mut calls = 0;
        loop {
            end_waits(&store);
            let work = host.next().await;
            if work["state"] != "work" {
                break;
            }
            calls += 1;
            let (answer, _) = scripted(&work, &rules);
            let told = host.submit(&work, json!({"output": answer})).await;
            assert_eq!(told["state"], "processed", "{told}");
        }
        assert_eq!(summaries(&handler, &project).len(), 4, "{arm:?}");
        // Behind the tip's failures each source goes out alone; behind an outcome that is not known, together.
        assert_eq!(calls, if arm == Arm::Keep { 1 } else { 4 }, "{arm:?}");
    }
}

/// A correction whose decision closed ahead of a cut replaces its target as it does in a whole answer, and the
/// sources behind the cut are asked again beside the corrected row: the store ends with the memories of the uncut
/// answer wherever the cut falls, and serves the old value at none.
#[tokio::test(flavor = "multi_thread")]
async fn h379_a_correction_ahead_of_a_cut_replaces_its_target_once() {
    let old = rule(0);
    let new = "Use port 5000 for the billing0 service in staging, not port 4000.".to_owned();
    // The scripted extractor: the correction names the stored row that holds the old value, where its request
    // offers that row, and every other typed message states its own rules.
    let answer_of = |work: &Value, rules: &Rules| {
        let prompt = prompt_of(work);
        let target = prompt["existing_memories"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|row| {
                row["content"]
                    .as_str()
                    .is_some_and(|text| text.contains(&old))
            })
            .map(|row| row["id"].clone());
        let mut answer = String::from("{\"version\":1,\"decisions\":[");
        let mut edges = Vec::new();
        for (index, message) in prompt["messages"].as_array().unwrap().iter().enumerate() {
            let text = message["text"].as_str().unwrap();
            let memories: Vec<Value> = if text == new {
                let mut memory = json!({"category": "CONFIG_VALUES", "content": new, "quote": new, "speaker": "user"});
                if let Some(target) = &target {
                    memory["replaces"] = target.clone();
                }
                vec![memory]
            } else {
                let stated = rules.get(text).filter(|_| message["role"] == "user");
                stated
                    .into_iter()
                    .flatten()
                    .map(|rule| json!({"category": "CONFIG_VALUES", "content": rule, "quote": rule, "speaker": "user"}))
                    .collect()
            };
            if index > 0 {
                answer.push(',');
            }
            answer
                .push_str(&json!({"message_id": message["id"], "memories": memories}).to_string());
            edges.push(answer.len());
        }
        answer.push_str("]}");
        (answer, edges)
    };
    // Which decisions of the first answer close ahead of its cut: all, none, the correction alone, and three.
    let mut stored = Vec::new();
    for whole in [usize::MAX, 0, 1, 3] {
        let (handler, store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
        set_arm(&handler, Arm::Keep);
        let host = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
        let mut rules = Rules::new();
        rules.insert(old.clone(), vec![old.clone()]);
        host.offer(&[("seed-0".to_owned(), "user", old.clone())])
            .await;
        let seed = host.next().await;
        let (answer, _) = answer_of(&seed, &rules);
        let told = host.submit(&seed, json!({"output": answer})).await;
        assert_eq!(told["state"], "processed", "{told}");
        assert_eq!(summaries(&handler, &project).len(), 1);
        let shape = Shape {
            turns: 3,
            rules: 2,
            reply_bytes: 200,
        };
        host.offer(&[
            ("ses-c".to_owned(), "user", new.clone()),
            ("ses-r".to_owned(), "assistant", reply(0, 200)),
        ])
        .await;
        for i in 1..shape.turns {
            host.offer(&turn(shape, i, &mut rules)).await;
        }
        let mut first = true;
        loop {
            end_waits(&store);
            let work = host.next().await;
            if work["state"] != "work" {
                break;
            }
            let (answer, edges) = answer_of(&work, &rules);
            let text = match (first, whole) {
                (true, 0) => &answer[..edges[0] - 1],
                (true, whole) if whole < edges.len() => &answer[..edges[whole - 1]],
                _ => &answer[..],
            };
            first = false;
            let told = host.submit(&work, json!({"output": text})).await;
            assert_eq!(told["state"], "processed", "{told}");
        }
        let served = summaries(&handler, &project);
        assert!(
            served.iter().any(|text| text.contains(&new)),
            "{whole}: {served:?}"
        );
        assert!(
            !served.iter().any(|text| text.contains(&old)),
            "{whole}: {served:?}"
        );
        stored.push(served);
    }
    assert_eq!(stored[0].len(), 5);
    assert!(
        stored.iter().all(|served| *served == stored[0]),
        "{stored:?}"
    );
}

/// The reader at every character's edge of an answer whose quotations hold escapes, text of several bytes a
/// character and the marks that close a decision: it keeps exactly the decisions that closed, and it reads no place
/// inside a character.
#[test]
fn h379_the_reader_keeps_by_the_edges_of_text_that_is_not_ascii() {
    use crate::memory_capture::whole_decisions_of_cut as kept;
    let decisions = [
        json!({"message_id": "m-é", "memories": [{"category": "NAMING", "content": "Der Dienst heißt „Zähler“.", "quote": "Der Dienst heißt „Zähler“."}]}).to_string(),
        json!({"message_id": "m2", "memories": [{"category": "CONFIG_VALUES", "content": "パスは \"C:\\tmp\\\" です }]}", "quote": "パスは \"C:\\tmp\\\" です }]}"}]}).to_string(),
        // An escape of a character that is two code units of UTF-16, written as a model may write it.
        "{\"message_id\":\"m3\",\"memories\":[{\"category\":\"NAMING\",\"content\":\"\\ud83d\\ude00 ok\",\"quote\":\"\\ud83d\\ude00 ok\"}]}".to_owned(),
        json!({"message_id": "m4", "memories": []}).to_string(),
    ];
    let whole = format!("{{\"version\":1,\"decisions\":[{}]}}", decisions.join(","));
    assert!(serde_json::from_str::<Value>(&whole).is_ok());
    assert_eq!(kept(&whole), None);
    // The place behind each decision.
    let mut edges = Vec::new();
    let mut at = HEAD;
    for decision in &decisions {
        at += decision.len();
        edges.push(at);
        at += 1;
    }
    let mut places = 0;
    for (end, _) in whole.char_indices() {
        let closed = edges.iter().filter(|&&edge| edge <= end).count();
        let expected = (closed > 0).then(|| {
            format!(
                "{{\"version\":1,\"decisions\":[{}]}}",
                decisions[..closed].join(",")
            )
        });
        assert_eq!(kept(&whole[..end]), expected, "{end}");
        places += 1;
    }
    assert!(places > 300, "{places}");
}

/// Table F: how far the rows of table B rest on the size of the messages. The same eight turns with replies of
/// 200 to 8,000 bytes and one to four rules a typed message, every answer cut at half of the first answer's length.
/// The instructions of an extraction are the same bytes in every request, so the smaller the messages, the more of a
/// later request is paid for a second time.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h379, run by hand"]
async fn h379_table_f_the_size_of_the_messages() {
    println!(
        "H379|F|reply_bytes|rules_a_message|sources_of_first_call|answer_bytes|limit_bytes|arm|calls|cut_calls|sources_asked|input_bytes|uncut_calls|uncut_input_bytes|stored_rules|stated|failures|last"
    );
    for (reply_bytes, rules) in [(200, 1), (600, 2), (3000, 2), (3000, 4), (8000, 2)] {
        let shape = Shape {
            turns: 8,
            rules,
            reply_bytes,
        };
        let (uncut, layout) = run(Arm::Text, shape, Cut::Never).await;
        assert_eq!(uncut.stored_rules, shape.stated());
        let limit = layout.bytes / 2;
        for arm in [
            Arm::Word("provider_unavailable"),
            Arm::Word("output_limit"),
            Arm::Keep,
            Arm::KeepSized,
        ] {
            let (tally, _) = run(arm, shape, Cut::Each(limit)).await;
            println!(
                "H379|F|{reply_bytes}|{rules}|{}|{}|{limit}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                layout.edges.len(),
                layout.bytes,
                arm.name(),
                tally.calls,
                tally.cut_calls,
                tally.sources_asked,
                tally.input_bytes,
                uncut.calls,
                uncut.input_bytes,
                tally.stored_rules,
                shape.stated(),
                tally.failures,
                tally.last
            );
        }
    }
}

/// The switch of the environment: with no override of the state, a daemon keeps the whole decisions of a cut
/// answer where `EIDNARA_CAPTURE_KEEP_CUT=1` stands in its environment, and none without it. Run once each way; the
/// row holds the variable's value and the sources that the store took of an answer cut behind its second decision.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h379, run by hand"]
async fn h379_the_switch_of_the_environment() {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    let host = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
    let shape = Shape {
        turns: 2,
        rules: 2,
        reply_bytes: 200,
    };
    let mut rules = Rules::new();
    for i in 0..shape.turns {
        host.offer(&turn(shape, i, &mut rules)).await;
    }
    let work = host.next().await;
    assert_eq!(work["state"], "work", "{work}");
    let (answer, edges) = scripted(&work, &rules);
    let told = host
        .submit(&work, json!({"output": &answer[..edges[1]]}))
        .await;
    println!(
        "H379|S|EIDNARA_CAPTURE_KEEP_CUT={}|told={}|taken={}|failures={}",
        std::env::var("EIDNARA_CAPTURE_KEEP_CUT").unwrap_or_else(|_| "unset".to_owned()),
        told["state"].as_str().unwrap_or("?"),
        taken(&store),
        count(
            &store,
            "SELECT COALESCE(SUM(failures),0) FROM memory_capture_jobs"
        ),
    );
}

/// Table G: the rows of table A on a route that reads each typed message for its standing statements ahead of its
/// extraction (`memory.statement_reading.enabled`, off by default). The scripted reader names each rule of a typed
/// message as a lasting statement of the user; the first extraction's answer is cut once, and no reading is cut.
/// Then the first answer of a small piece cut at every seventh place, with the daemon keeping, as table C counts it.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h379, run by hand"]
async fn h379_table_g_with_statement_readings() {
    READS_STATEMENTS.store(true, std::sync::atomic::Ordering::Relaxed);
    let shape = Shape {
        turns: 8,
        rules: 2,
        reply_bytes: 600,
    };
    let (uncut, layout) = run(Arm::Text, shape, Cut::Never).await;
    assert_eq!(uncut.stored_rules, shape.stated());
    println!(
        "H379|G|uncut|sources={}|answer_bytes={}|readings={}|extractions={}|input_bytes={}|stored_rules={}",
        shape.sources(),
        layout.bytes,
        uncut.reading_calls,
        uncut.calls,
        uncut.input_bytes,
        uncut.stored_rules
    );
    println!(
        "H379|G|arm|place|cut_bytes|whole_at_cut|told|taken_behind_cut|readings|extractions|sources_asked|input_bytes|stored_rules|stored_sources|given_up|pending|failures|same_as_uncut"
    );
    let edge = |k: usize| k.checked_sub(1).map_or(HEAD, |before| layout.edges[before]);
    let inside = |k: usize| (edge(k) + layout.edges[k]) / 2;
    let n = shape.sources();
    let places = [
        ("inside-1".to_owned(), inside(0)),
        ("behind-1".to_owned(), edge(1)),
        ("behind-8".to_owned(), edge(8)),
        (format!("inside-{n}"), inside(n - 1)),
        ("last-byte".to_owned(), layout.bytes - 1),
    ];
    for arm in [
        Arm::Word("provider_unavailable"),
        Arm::Word("output_limit"),
        Arm::Text,
        Arm::Keep,
    ] {
        for (place, bytes) in &places {
            let (tally, first) = run(arm, shape, Cut::First(*bytes)).await;
            println!(
                "H379|G|{}|{place}|{bytes}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                arm.name(),
                layout.edges.iter().filter(|&&edge| edge <= *bytes).count(),
                told(&tally),
                first.taken_behind_cut.unwrap_or(-1),
                tally.reading_calls,
                tally.calls,
                tally.sources_asked,
                tally.input_bytes,
                tally.stored_rules,
                tally.stored_sources,
                tally.given_up,
                tally.pending,
                tally.failures,
                tally.summaries == uncut.summaries
            );
        }
    }
    let small = Shape {
        turns: 3,
        rules: 2,
        reply_bytes: 200,
    };
    let (uncut, layout) = run(Arm::Keep, small, Cut::Never).await;
    let (mut places, mut differs, mut taken_not_whole, mut unsettled) = (0, 0, 0, 0);
    for bytes in (1..layout.bytes).step_by(7) {
        let (tally, first) = run(Arm::Keep, small, Cut::First(bytes)).await;
        let whole = layout.edges.iter().filter(|&&edge| edge <= bytes).count();
        places += 1;
        differs += usize::from(tally.summaries != uncut.summaries);
        taken_not_whole += usize::from(first.taken_behind_cut != Some(whole as i64));
        unsettled += usize::from(
            tally.pending != 0
                || tally.given_up != 0
                || tally.stored_sources != small.sources() as i64,
        );
    }
    println!(
        "H379|G|every-seventh-place|sources={}|answer_bytes={}|places={places}|differs_from_uncut={differs}|taken_not_whole={taken_not_whole}|unsettled={unsettled}",
        small.sources(),
        layout.bytes
    );
    READS_STATEMENTS.store(false, std::sync::atomic::Ordering::Relaxed);
}

/// Table H: the product's own count where a host that names a cut beside its text sends the counts of the call's
/// opening with it (the input whole, one token of output), as Pi's executor does under its switch. The word alone
/// stands beside it as the default branch's host sends it, with no report.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h379, run by hand"]
async fn h379_table_h_the_counts_of_the_opening() {
    SENDS_OPENING.store(true, std::sync::atomic::Ordering::Relaxed);
    let shape = Shape {
        turns: 8,
        rules: 2,
        reply_bytes: 600,
    };
    let (uncut, layout) = run(Arm::Text, shape, Cut::Never).await;
    assert_eq!(uncut.stored_rules, shape.stated());
    println!(
        "H379|H|arm|place|calls|input_bytes|input_bytes_over_four|stored_rules|failures|last|meter_calls/unreported/refused/input_tokens/output_tokens"
    );
    let places = [
        ("behind-8", Cut::First(layout.edges[7])),
        ("each-under-one", Cut::Each(120)),
    ];
    for arm in [
        Arm::Word("provider_unavailable"),
        Arm::TextWord("provider_unavailable"),
        Arm::KeepWord("provider_unavailable"),
        Arm::Word("cancelled"),
        Arm::TextWord("cancelled"),
        Arm::KeepWord("cancelled"),
    ] {
        for (place, cut) in places {
            let (tally, _) = run(arm, shape, cut).await;
            println!(
                "H379|H|{}|{place}|{}|{}|{}|{}|{}|{}|{}",
                arm.name(),
                tally.calls,
                tally.input_bytes,
                tally.input_bytes / 4,
                tally.stored_rules,
                tally.failures,
                tally.last,
                tally.meter
            );
        }
    }
    SENDS_OPENING.store(false, std::sync::atomic::Ordering::Relaxed);
}
