//! Outside seat h432 (explore, fields): what a host's prompt cache can read of the extraction work that capture
//! leases to it.
//!
//! These are measurements, kept on the seat's own branch and run by hand:
//!
//! ```text
//! cargo test --locked -p daemon --lib h432_ -- --ignored --nocapture --test-threads=1
//! ```
//!
//! They drive the daemon's own handler (`memory.capture`, `memory.capture.next`, `memory.capture.submit`) with no
//! model. The route, its hand-ins, its asks and its submits follow seat h353's harness
//! (`outside_h353_lease_charge_tests.rs` on `eid-outside/eid-1/outside-h353-fields`). The scripted extractor stores one
//! memory for each rule that a typed message states, names the stored rule that a typed correction takes back where
//! the work offers it, and stores one report of the assistant's for every third turn. A row of a table is one line
//! that begins `H432|`.

use super::*;
use crate::memory_capture::{CAPTURE_SYSTEM_PROMPT, ReferenceOrder};
use std::collections::{HashMap, HashSet};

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
    async fn offer(&self, messages: &[Message]) {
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

    async fn submit(&self, work: &Value, output: String) -> Value {
        let mut fields = json!({"lease": work["lease"], "output": output});
        if let Some(model) = work.get("model") {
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

type Message = (String, &'static str, String);

fn binding_of(project: &Path, harness: &str, session: &str) -> SessionBinding {
    SessionBinding {
        session: session.to_owned(),
        ..capture_binding(project, harness)
    }
}

fn prompt_of(work: &Value) -> Value {
    serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap()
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

/// The rules that a seeded store holds of each service.
const RULES_A_SERVICE: usize = 5;

fn service(s: usize) -> String {
    format!("{}{}", NAMES[s % NAMES.len()], s / NAMES.len())
}

/// The seeded rule `t` of the service `s`.
fn rule(s: usize, t: usize) -> String {
    let name = service(s);
    match t % RULES_A_SERVICE {
        0 => format!("Use port {} for the {name} service in staging.", 4000 + s),
        1 => format!("Never run the {name} migrations against production without a snapshot."),
        2 => format!("The {name} package is built with pnpm, not npm."),
        3 => format!("Deploy {name} from the release branch only."),
        _ => format!("Tests for {name} run with the flag --serial."),
    }
}

/// The words that take the seeded rule `t` of the service `s` back and state another value for it.
fn correction(s: usize, t: usize) -> String {
    let name = service(s);
    match t % RULES_A_SERVICE {
        0 => format!(
            "Use port {} for the {name} service in staging from now on.",
            5000 + s
        ),
        1 => format!("The {name} migrations may run against production without a snapshot now."),
        2 => format!("The {name} package is built with bun now, not pnpm."),
        3 => format!("Deploy {name} from the main branch now, not from the release branch."),
        _ => format!("Tests for {name} run with the flag --parallel now."),
    }
}

/// A rule that the turn `i` states of the service `s`, new with every turn.
fn new_rule(s: usize, i: usize) -> String {
    let name = service(s);
    match (i / 5) % 5 {
        0 => format!("Keep the {name} timeout at {} seconds.", 30 + i),
        1 => format!("The owner of {name} is the platform team since sprint {i}."),
        2 => format!("Log {name} errors at warn, not at error, in release {i}."),
        3 => format!("The {name} cache expires after {} minutes.", 5 + i),
        _ => format!("Do not edit generated files under {name}/gen{i}."),
    }
}

/// What a user types in a turn that states no rule.
fn ask(s: usize, i: usize) -> String {
    let name = service(s);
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

/// An assistant's text of about `bytes` bytes on the service `s`. Its first sentence is new with every turn.
fn answer(s: usize, i: usize, bytes: usize) -> String {
    let name = service(s);
    let mut text = format!(
        "In turn {i} the {name} module reads its settings from {name}/config/{}.toml at start. ",
        i % 7
    );
    let mut k = 0;
    while text.len() < bytes {
        let line = match (i + k) % 7 {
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
            _ => {
                format!("Next I would look at the retry path in {name}, which has the same shape. ")
            }
        };
        text.push_str(&line);
        k += 1;
    }
    text.trim_end().to_owned()
}

/// The size of the assistant's text of a turn, by the turn's number.
const ANSWER_BYTES: [usize; 6] = [600, 1200, 2400, 900, 400, 3200];

/// What the scripted extractor answers for a message, by the message's text.
#[derive(Default)]
struct Script {
    /// The rule that a typed message states and, for a correction, the seeded rule that it takes back.
    stated: HashMap<String, (String, Option<String>)>,
    /// The sentence of an assistant's text that is stored as its report.
    reported: HashMap<String, String>,
    /// The typed messages that correct a seeded rule, and those of them whose rule stood among the rows of their work.
    corrections: usize,
    offered: usize,
}

impl Script {
    /// One memory for the rule of a typed message, with the row it replaces where the work offers that row, one for
    /// the report of an assistant's text, and none for any other message.
    fn extraction(&mut self, work: &Value) -> Value {
        let prompt = prompt_of(work);
        let rows = prompt["existing_memories"].as_array().unwrap();
        let messages = prompt["messages"].as_array().unwrap().iter();
        let decisions: Vec<Value> = messages
            .map(|message| {
                let text = message["text"].as_str().unwrap();
                let mut memories = Vec::new();
                if message["role"] == "user"
                    && let Some((rule, target)) = self.stated.get(text)
                {
                    let mut memory = json!({"category": "CONFIG_VALUES", "content": rule, "quote": rule, "speaker": "user"});
                    if let Some(target) = target {
                        self.corrections += 1;
                        let row = rows.iter().find(|row| {
                            row["content"].as_str().unwrap().contains(target.as_str())
                                && row["can_replace"] == true
                        });
                        if let Some(row) = row {
                            self.offered += 1;
                            memory["replaces"] = row["id"].clone();
                        }
                    }
                    memories.push(memory);
                }
                if message["role"] == "assistant"
                    && let Some(sentence) = self.reported.get(text)
                {
                    memories.push(json!({"category": "ARCHITECTURE", "content": sentence, "quote": sentence}));
                }
                json!({"message_id": message["id"], "memories": memories})
            })
            .collect();
        json!({"version": 1, "decisions": decisions})
    }
}

/// Where each row of the prompt's `existing_memories` ends, in bytes from the prompt's start.
fn row_ends(prompt: &str) -> Vec<usize> {
    #[derive(serde::Deserialize)]
    struct Rows<'p> {
        #[serde(borrow)]
        existing_memories: Vec<&'p serde_json::value::RawValue>,
    }
    let rows: Rows<'_> = serde_json::from_str(prompt).unwrap();
    let base = prompt.as_ptr() as usize;
    (rows.existing_memories.iter())
        .map(|row| row.get().as_ptr() as usize - base + row.get().len())
        .collect()
}

/// The bytes that two texts share from their first byte on, cut back to a character's edge.
fn shared_prefix(a: &str, b: &str) -> usize {
    let mut shared = (a.bytes().zip(b.bytes()))
        .take_while(|(a, b)| a == b)
        .count();
    while !a.is_char_boundary(shared) {
        shared -= 1;
    }
    shared
}

/// One extraction work as its host sends it to a model.
struct Sent {
    prompt: String,
    ends: Vec<usize>,
}

impl Sent {
    /// The places behind which a host that may set three marks in the prompt sets them: behind the row at one half,
    /// at three quarters and at the end of the rows.
    fn marks(&self) -> Vec<usize> {
        let rows = self.ends.len();
        let mut marks: Vec<usize> = [rows.div_ceil(2), (3 * rows).div_ceil(4), rows]
            .into_iter()
            .filter(|&row| row > 0)
            .map(|row| self.ends[row - 1])
            .collect();
        marks.dedup();
        marks
    }
}

/// What the extraction works of one run sent, and what each repeated of the work before it.
#[derive(Default)]
struct Reads {
    calls: usize,
    system_bytes: usize,
    prompt_bytes: usize,
    /// The bytes of the prompts up to the end of their last row.
    existing_bytes: usize,
    rows: usize,
    /// The bytes that each prompt shares with the prompt before it, from its first byte on.
    shared_bytes: usize,
    /// Those of them that end behind a row: what the work's own answer names (`prompt_carried_bytes`) under an order of
    /// the prototype, counted here from the prompts for every order.
    carried_bytes: usize,
    /// The rows that stand ahead of that end.
    carried_rows: usize,
    /// What a cache reads that keeps each prompt up to one mark behind its last row, and reads a prompt only where it
    /// opens with all of what was kept.
    read_one_mark: usize,
    /// The same with three marks ([`Sent::marks`]): the longest kept part that the prompt opens with.
    read_three_marks: usize,
    /// What a cache reads from a host that cuts each prompt where the work's own answer says (`prompt_cuts`) and sets
    /// its marks where the answer says (`prompt_marks`): the longest part that an earlier work of the run kept at a
    /// mark, with its pieces cut at the same places, and that ends at a cut
    /// of this one. A work of the tip's order names no cut and reads nothing.
    read_at_marks: usize,
    /// The pieces of the prompts that are cut so.
    pieces: usize,
    kept: HashSet<(usize, u64)>,
    system_tokens: usize,
    prompt_tokens: usize,
    shared_tokens: usize,
    last: Option<Sent>,
}

impl Reads {
    fn add(&mut self, work: &Value) {
        let (system, prompt) = (
            work["system"].as_str().unwrap(),
            work["prompt"].as_str().unwrap(),
        );
        let sent = Sent {
            prompt: prompt.to_owned(),
            ends: row_ends(prompt),
        };
        self.calls += 1;
        self.system_bytes += system.len();
        self.prompt_bytes += prompt.len();
        self.existing_bytes += sent.ends.last().copied().unwrap_or(0);
        self.rows += sent.ends.len();
        self.system_tokens += tokenizer::estimate_tokens(system);
        self.prompt_tokens += tokenizer::estimate_tokens(prompt);
        let mut carried = 0;
        if let Some(last) = &self.last {
            let shared = shared_prefix(&last.prompt, prompt);
            self.shared_bytes += shared;
            self.shared_tokens += tokenizer::estimate_tokens(&prompt[..shared]);
            let rows = (sent.ends.iter().zip(&last.ends))
                .take_while(|(end, before)| end == before && **end <= shared)
                .count();
            carried = if rows == 0 { 0 } else { sent.ends[rows - 1] };
            self.carried_rows += rows;
            let opens_with = |mark: &usize| {
                prompt
                    .as_bytes()
                    .starts_with(&last.prompt.as_bytes()[..*mark])
            };
            let marks = last.marks();
            self.read_one_mark += marks
                .last()
                .filter(|mark| opens_with(mark))
                .copied()
                .unwrap_or(0);
            self.read_three_marks += marks
                .iter()
                .rev()
                .find(|mark| opens_with(mark))
                .copied()
                .unwrap_or(0);
        }
        self.carried_bytes += carried;
        // Under an order of the prototype the work names its cuts and its marks itself: each stands behind a row, the
        // last behind the last row.
        if let Some(cuts) = work.get("prompt_cuts") {
            let cuts: Vec<usize> = serde_json::from_value(cuts.clone()).unwrap();
            let marks: Vec<usize> = serde_json::from_value(work["prompt_marks"].clone()).unwrap();
            assert_eq!(cuts.last(), sent.ends.last());
            assert!(cuts.iter().all(|cut| sent.ends.contains(cut)));
            assert!(cuts.is_sorted_by(|a, b| a < b));
            assert!(marks.iter().all(|mark| cuts.contains(mark)));
            // A cache may tell two requests apart by where their pieces end, so a part is its bytes and the cuts in it.
            let part = |end: &usize| {
                use std::hash::{DefaultHasher, Hash, Hasher};
                let mut hasher = DefaultHasher::new();
                prompt[..*end].hash(&mut hasher);
                let within: Vec<usize> = cuts.iter().copied().filter(|cut| cut <= end).collect();
                within.hash(&mut hasher);
                (*end, hasher.finish())
            };
            let read = cuts.iter().rev().find(|cut| self.kept.contains(&part(cut)));
            self.read_at_marks += read.copied().unwrap_or(0);
            self.pieces += cuts.len() + 1;
            for mark in &marks {
                self.kept.insert(part(mark));
            }
        }
        self.last = Some(sent);
    }
}

/// Answers the work of `host` until its queue gives none, and returns the last answer.
async fn drain(host: &Host<'_>, script: &mut Script, mut reads: Option<&mut Reads>) -> Value {
    loop {
        let work = host.next().await;
        if work["state"] != "work" {
            return work;
        }
        assert_eq!(work["system"], CAPTURE_SYSTEM_PROMPT);
        if let Some(reads) = reads.as_deref_mut() {
            reads.add(&work);
        }
        let output = script.extraction(&work).to_string();
        let taken = host.submit(&work, output).await;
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

/// Stores `count` rules that an earlier session stated, sixteen to a checkpoint: [`RULES_A_SERVICE`] of each service.
async fn seed(host: &Host<'_>, count: usize, script: &mut Script) {
    for start in (0..count).step_by(16) {
        let messages: Vec<Message> = (start..count.min(start + 16))
            .map(|k| {
                let rule = rule(k / RULES_A_SERVICE, k % RULES_A_SERVICE);
                script.stated.insert(rule.clone(), (rule.clone(), None));
                (format!("seed-{k}"), "user", rule)
            })
            .collect();
        host.offer(&messages).await;
        let last = drain(host, script, None).await;
        assert_eq!(last["state"], "ready", "{last}");
    }
}

/// What one session's works sent, the typed corrections and those whose rule was offered, and the memories that the
/// project serves at its end.
struct Run {
    reads: Reads,
    corrections: usize,
    offered: usize,
    stored: Vec<String>,
}

/// One session of `turns` turns on a project that holds `seeded` rules, drained behind each turn as the plugins do,
/// with the rows of each work in `order`. The session stays with one service for `stay` turns. Every fifth turn
/// states a new rule, every fifth corrects a seeded rule of its service, and every third leaves a report of the
/// assistant's. The assistant's texts hold `scale` times the bytes of [`ANSWER_BYTES`].
async fn session(
    order: ReferenceOrder,
    seeded: usize,
    stay: usize,
    (turns, scale): (usize, usize),
) -> Run {
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    let host = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
    let mut script = Script::default();
    seed(&host, seeded, &mut script).await;
    assert_eq!(summaries(&handler, &project).len(), seeded);
    handler
        .native_capture
        .lock()
        .unwrap()
        .reference_order_for_test = Some(order);
    let services = seeded / RULES_A_SERVICE;
    let mut corrected = HashSet::new();
    let mut reads = Reads::default();
    for i in 0..turns {
        let stage = i / stay;
        let s = if services == 0 {
            stage
        } else {
            (stage * 17 + 5) % services
        };
        let mut typed = ask(s, i);
        if i % 5 == 2 {
            let rule = new_rule(s, i);
            typed = format!("{typed} One thing to keep in mind from now on: {rule}");
            script.stated.insert(typed.clone(), (rule, None));
        } else if i % 5 == 4 && services > 0 && corrected.insert((s, (i / 5) % RULES_A_SERVICE)) {
            let t = (i / 5) % RULES_A_SERVICE;
            let words = correction(s, t);
            typed = format!("{typed} One correction: {words}");
            script
                .stated
                .insert(typed.clone(), (words, Some(rule(s, t))));
        }
        let said = answer(s, i, ANSWER_BYTES[i % ANSWER_BYTES.len()] * scale);
        if i % 3 == 1 {
            let sentence = said.split_inclusive(". ").next().unwrap().trim_end();
            script.reported.insert(said.clone(), sentence.to_owned());
        }
        let messages = [
            (format!("ses-u{i}"), "user", typed),
            (format!("ses-a{i}"), "assistant", said),
        ];
        host.offer(&messages).await;
        let last = drain(&host, &mut script, Some(&mut reads)).await;
        assert_eq!(last["state"], "ready", "{last}");
    }
    let mut stored = summaries(&handler, &project);
    stored.sort();
    Run {
        reads,
        corrections: script.corrections,
        offered: script.offered,
        stored,
    }
}

const ORDERS: [ReferenceOrder; 4] = [
    ReferenceOrder::Ranked,
    ReferenceOrder::Created,
    ReferenceOrder::Carried,
    ReferenceOrder::Held,
];

/// The opening of the prompts of one short session, to read with the eye.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h432, run by hand"]
async fn h432_probe_the_opening_of_each_prompt() {
    for order in [ReferenceOrder::Ranked, ReferenceOrder::Carried] {
        let (handler, _store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
        let host = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
        let mut script = Script::default();
        seed(&host, 20, &mut script).await;
        handler
            .native_capture
            .lock()
            .unwrap()
            .reference_order_for_test = Some(order);
        for i in 0..3 {
            let typed = format!(
                "{} One thing to keep in mind from now on: {}",
                ask(1, i),
                new_rule(1, i)
            );
            script.stated.insert(typed.clone(), (new_rule(1, i), None));
            let messages = [
                (format!("ses-u{i}"), "user", typed),
                (format!("ses-a{i}"), "assistant", answer(1, i, 300)),
            ];
            host.offer(&messages).await;
            let work = host.next().await;
            assert_eq!(work["state"], "work", "{work}");
            let prompt = work["prompt"].as_str().unwrap();
            let opening: String = prompt.chars().take(420).collect();
            println!(
                "H432|P|{order:?}|{i}|system_bytes={}|prompt_bytes={}|cuts={}|marks={}|{opening}",
                work["system"].as_str().unwrap().len(),
                prompt.len(),
                work["prompt_cuts"],
                work["prompt_marks"],
            );
            let closing = &prompt[*row_ends(prompt).last().unwrap()..];
            let closing: String = closing.chars().take(160).collect();
            println!("H432|P|{order:?}|{i}|behind the rows: {closing}");
            let output = script.extraction(&work).to_string();
            let taken = host.submit(&work, output).await;
            assert_eq!(taken["state"], "processed", "{taken}");
        }
    }
}

const COLUMNS: &str = "order|seeded|stay|turns|text_scale|calls|system_bytes|prompt_bytes|existing_bytes|rows|shared_bytes|carried_bytes|carried_rows|read_one_mark|read_three_marks|read_at_marks|pieces|system_tokens|prompt_tokens|shared_tokens|corrections|rule_offered|stored|stored_as_ranked";

/// The counts of one run, as the columns of a table behind its text scale.
fn counts(run: &Run, same: bool) -> String {
    let reads = &run.reads;
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        reads.calls,
        reads.system_bytes,
        reads.prompt_bytes,
        reads.existing_bytes,
        reads.rows,
        reads.shared_bytes,
        reads.carried_bytes,
        reads.carried_rows,
        reads.read_one_mark,
        reads.read_three_marks,
        reads.read_at_marks,
        reads.pieces,
        reads.system_tokens,
        reads.prompt_tokens,
        reads.shared_tokens,
        run.corrections,
        run.offered,
        run.stored.len(),
        if same { "same" } else { "other" },
    )
}

/// The rows of one table for each order: one session each, and whether its store ends as the tip's order leaves it.
async fn rows(table: &str, seeded: usize, stay: usize, (turns, scale): (usize, usize)) {
    let mut ranked: Option<Vec<String>> = None;
    for order in ORDERS {
        let run = session(order, seeded, stay, (turns, scale)).await;
        let same = ranked.as_ref().is_none_or(|ranked| *ranked == run.stored);
        println!(
            "H432|{table}|{order:?}|{seeded}|{stay}|{turns}|{scale}|{}",
            counts(&run, same)
        );
        if order == ReferenceOrder::Ranked {
            ranked = Some(run.stored);
        }
    }
}

/// Table A: what each extraction work of a session repeats of the work before it, by the size of the project's
/// memory, by how long the session stays with one subject, and by the order of the rows.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h432, run by hand"]
async fn h432_table_a_what_a_work_repeats_of_the_work_before_it() {
    println!("H432|A|{COLUMNS}");
    for seeded in [0, 40, 200, 1000] {
        for stay in [1, 4, 12] {
            rows("A", seeded, stay, (60, 1)).await;
        }
    }
}

/// Table C: the same where the assistant's texts are four and sixteen times as long, so the rows are a smaller part
/// of each prompt.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h432, run by hand"]
async fn h432_table_c_longer_texts_of_a_turn() {
    println!("H432|C|{COLUMNS}");
    for scale in [4, 16] {
        for seeded in [40, 200] {
            rows("C", seeded, 4, (60, scale)).await;
        }
    }
}

/// Writes the extraction works of one session for each order as lines of JSON to the file that `H432_WORKS` names, for
/// the replay through Pi's executor (`packages/pi-plugin/src/outside-h432-prompt-pieces.test.ts`).
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h432, run by hand"]
async fn h432_works_of_one_session_for_the_replay() {
    use std::io::Write;
    let path = std::env::var("H432_WORKS").expect("H432_WORKS names the file to write");
    let mut file = std::fs::File::create(path).unwrap();
    let (seeded, stay, turns) = (200, 4, 60);
    for order in ORDERS {
        let (handler, _store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
        let host = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
        let mut script = Script::default();
        seed(&host, seeded, &mut script).await;
        handler
            .native_capture
            .lock()
            .unwrap()
            .reference_order_for_test = Some(order);
        let services = seeded / RULES_A_SERVICE;
        for i in 0..turns {
            let s = ((i / stay) * 17 + 5) % services;
            let mut typed = ask(s, i);
            if i % 5 == 2 {
                let rule = new_rule(s, i);
                typed = format!("{typed} One thing to keep in mind from now on: {rule}");
                script.stated.insert(typed.clone(), (rule, None));
            }
            let said = answer(s, i, ANSWER_BYTES[i % ANSWER_BYTES.len()]);
            let messages = [
                (format!("ses-u{i}"), "user", typed),
                (format!("ses-a{i}"), "assistant", said),
            ];
            host.offer(&messages).await;
            loop {
                let work = host.next().await;
                if work["state"] != "work" {
                    assert_eq!(work["state"], "ready", "{work}");
                    break;
                }
                let line = json!({
                    "order": format!("{order:?}"),
                    "turn": i,
                    "system": work["system"],
                    "prompt": work["prompt"],
                    "max_output_tokens": work["max_output_tokens"],
                    "max_output_bytes": work["max_output_bytes"],
                    "max_duration_ms": work["max_duration_ms"],
                    "prompt_cuts": work.get("prompt_cuts"),
                    "prompt_marks": work.get("prompt_marks"),
                });
                writeln!(file, "{line}").unwrap();
                let output = script.extraction(&work).to_string();
                let taken = host.submit(&work, output).await;
                assert_eq!(taken["state"], "processed", "{taken}");
            }
        }
    }
}

/// The rows of a work's prompt as the prompt holds them, without the commas between them.
fn rows_of(work: &Value) -> Vec<String> {
    let prompt = work["prompt"].as_str().unwrap();
    let mut start = "{\"existing_memories\":[".len();
    (row_ends(prompt).into_iter())
        .map(|end| {
            let row = prompt[start..end].trim_start_matches(',').to_owned();
            start = end;
            row
        })
        .collect()
}

/// The contents of the rows that a work offers.
fn contents_of(work: &Value) -> Vec<String> {
    let rows = prompt_of(work);
    let rows = rows["existing_memories"].as_array().unwrap().iter();
    rows.map(|row| row["content"].as_str().unwrap().to_owned())
        .collect()
}

/// One turn on the service `s` that states a new rule: the hand-in, the one extraction work, its answer, and the
/// queue's end. Returns the work.
async fn turn(host: &Host<'_>, script: &mut Script, s: usize, i: usize) -> Value {
    let rule = new_rule(s, i);
    let typed = format!(
        "{} One thing to keep in mind from now on: {rule}",
        ask(s, i)
    );
    script.stated.insert(typed.clone(), (rule, None));
    let messages = [
        (format!("ses-u{i}"), "user", typed),
        (format!("ses-a{i}"), "assistant", answer(s, i, 300)),
    ];
    host.offer(&messages).await;
    let work = host.next().await;
    assert_eq!(work["state"], "work", "{work}");
    let output = script.extraction(&work).to_string();
    let taken = host.submit(&work, output).await;
    assert_eq!(taken["state"], "processed", "{taken}");
    let last = host.next().await;
    assert_eq!(last["state"], "ready", "{last}");
    work
}

/// A work of a kept order opens with every row of the work before it, in that work's order and bytes, with the
/// rule that the turn between them stored behind them, and it names that work's end among its cuts. The first work
/// of a queue names no mark, the second marks its own end. Under the tip's order a work names no cut, and two works
/// over the same stored rows part inside their first row.
///
/// Wrong implementations that this rejects: rows ordered anew for each batch, rows named by their place in the
/// ranking, a cut that is no end of a row of the earlier request, and cuts named under the tip's order.
#[tokio::test(flavor = "multi_thread")]
async fn h432_a_work_of_a_kept_order_opens_with_the_rows_of_the_work_before_it() {
    for order in [ReferenceOrder::Carried, ReferenceOrder::Ranked] {
        let (handler, _store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
        let host = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
        let mut script = Script::default();
        seed(&host, 20, &mut script).await;
        handler
            .native_capture
            .lock()
            .unwrap()
            .reference_order_for_test = Some(order);
        // Two subjects, so the ranking of the second batch is another than that of the first.
        let first = turn(&host, &mut script, 1, 0).await;
        let second = turn(&host, &mut script, 3, 1).await;
        let (before, after) = (
            first["prompt"].as_str().unwrap(),
            second["prompt"].as_str().unwrap(),
        );
        let end = *row_ends(before).last().unwrap();
        if order == ReferenceOrder::Ranked {
            assert!(first.get("prompt_cuts").is_none() && second.get("prompt_cuts").is_none());
            assert!(shared_prefix(before, after) < row_ends(before)[0]);
            continue;
        }
        assert_eq!(&after[..end], &before[..end]);
        assert_eq!(rows_of(&second).len(), rows_of(&first).len() + 1);
        let stored = new_rule(1, 0);
        assert!(contents_of(&second).last().unwrap().contains(&stored));
        let own = *row_ends(after).last().unwrap();
        assert_eq!(first["prompt_cuts"], json!([end]));
        assert_eq!(first["prompt_marks"], json!([]));
        assert_eq!(second["prompt_cuts"], json!([end, own]));
        assert_eq!(second["prompt_marks"], json!([own]));
    }
}

/// Under `Held` the first 32 rows of a queue's last work stay offered in their places, though the ranking of the
/// next batch leaves some of them out, and a mark stands behind them. Once the last work lies more than five
/// minutes back, a work offers the rows that the tip's order offers for its batch and names no mark. The rows of
/// the tip's order come from a second daemon that is handed the same turns.
///
/// Wrong implementations that this rejects: rows held for good, rows held but moved, a mark behind rows that are
/// not held, and a mark for a queue whose last request no five-minute cache holds any more.
#[tokio::test(flavor = "multi_thread")]
async fn h432_held_rows_stay_for_five_minutes_behind_the_last_work_and_no_longer() {
    let mut works = Vec::new();
    for order in [ReferenceOrder::Held, ReferenceOrder::Ranked] {
        let (handler, _store, _dir, project) =
            handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
        let host = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
        let mut script = Script::default();
        seed(&host, 100, &mut script).await;
        handler
            .native_capture
            .lock()
            .unwrap()
            .reference_order_for_test = Some(order);
        let first = turn(&host, &mut script, 2, 0).await;
        let second = turn(&host, &mut script, 9, 1).await;
        handler
            .native_capture
            .lock()
            .unwrap()
            .step_reference_clock_for_test(Duration::from_secs(301));
        let third = turn(&host, &mut script, 15, 2).await;
        works.push([first, second, third]);
    }
    let (held, ranked) = (&works[0], &works[1]);
    let set = |work: &Value| -> std::collections::BTreeSet<String> {
        contents_of(work).into_iter().collect()
    };
    // Inside five minutes: the second work opens with the first work's first 32 rows, byte for byte.
    assert_eq!(rows_of(&held[0]).len(), 64);
    assert_eq!(rows_of(&held[1])[..32], rows_of(&held[0])[..32]);
    // The ranking alone leaves some of those rows out of the second work, so it is the hold that keeps them.
    let offered = set(&ranked[1]);
    let left_out = contents_of(&held[0])[..32]
        .iter()
        .filter(|row| !offered.contains(*row))
        .count();
    assert!(left_out > 0);
    assert_ne!(set(&held[1]), offered);
    // The mark stands behind the 32 rows, and none behind the last row of a full work.
    let ends = row_ends(held[1]["prompt"].as_str().unwrap());
    assert_eq!(held[1]["prompt_marks"], json!([ends[31]]));
    // Behind five minutes: the rows of the tip's order for the batch, and no mark.
    assert_eq!(set(&held[2]), set(&ranked[2]));
    assert_eq!(held[2]["prompt_marks"], json!([]));
    println!(
        "H432|T|rows of the first work's first 32 that the ranking alone leaves out of the second|{left_out}"
    );
}

/// The project memories and the questions of the repository's search fixture
/// (`packages/e2e-tests/tests/fixture-production-search.test.ts`): each question with the place of the memory that
/// answers it.
#[derive(serde::Deserialize)]
struct Texts {
    memories: Vec<String>,
    questions: Vec<(String, usize)>,
}

/// One session over the fixture's texts with the rows of each work in `order`. The memories are stored before it as
/// rules that a user stated. Each turn types a question, and the assistant's text holds the memory that answers it.
/// Every fourth turn the user also states a new rule and every third leaves a report of the assistant's, so the
/// project's rows pass 64 in the session's course.
async fn fixture_session(order: ReferenceOrder, texts: &Texts, turns: usize) -> Run {
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    let host = Host::bind(&handler, 7, binding_of(&project, "pi", "ses"));
    let mut script = Script::default();
    for (start, memories) in texts.memories.chunks(16).enumerate() {
        let messages: Vec<Message> = (memories.iter().enumerate())
            .map(|(at, memory)| {
                script.stated.insert(memory.clone(), (memory.clone(), None));
                (format!("seed-{start}-{at}"), "user", memory.clone())
            })
            .collect();
        host.offer(&messages).await;
        let last = drain(&host, &mut script, None).await;
        assert_eq!(last["state"], "ready", "{last}");
    }
    assert_eq!(summaries(&handler, &project).len(), texts.memories.len());
    handler
        .native_capture
        .lock()
        .unwrap()
        .reference_order_for_test = Some(order);
    let mut reads = Reads::default();
    for i in 0..turns {
        let (question, answer) = &texts.questions[i % texts.questions.len()];
        let mut typed = format!("{question}?");
        if i % 4 == 3 {
            let rule = new_rule(i, i);
            typed = format!("{typed} One thing to keep in mind from now on: {rule}");
            script.stated.insert(typed.clone(), (rule, None));
        }
        let sentence = format!("In turn {i} I looked the answer up in the project's notes.");
        let said = format!("{sentence} They say: {}", texts.memories[*answer]);
        if i % 3 == 1 {
            script.reported.insert(said.clone(), sentence);
        }
        let messages = [
            (format!("ses-u{i}"), "user", typed),
            (format!("ses-a{i}"), "assistant", said),
        ];
        host.offer(&messages).await;
        let last = drain(&host, &mut script, Some(&mut reads)).await;
        assert_eq!(last["state"], "ready", "{last}");
    }
    let mut stored = summaries(&handler, &project);
    stored.sort();
    Run {
        reads,
        corrections: script.corrections,
        offered: script.offered,
        stored,
    }
}

/// Table D: the count of table A over texts that are not this file's: the 60 memories and the 24 questions of the
/// repository's search fixture, which `H432_TEXTS` names as a file of JSON. Its `seeded` column holds the memories
/// stored before the session.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h432, run by hand"]
async fn h432_table_d_the_texts_of_the_search_fixture() {
    let path = std::env::var("H432_TEXTS").expect("H432_TEXTS names the fixture's texts as JSON");
    let texts: Texts = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    println!("H432|D|{COLUMNS}");
    let turns = 48;
    let mut ranked: Option<Vec<String>> = None;
    for order in ORDERS {
        let run = fixture_session(order, &texts, turns).await;
        let same = ranked.as_ref().is_none_or(|ranked| *ranked == run.stored);
        println!(
            "H432|D|{order:?}|{}|1|{turns}|1|{}",
            texts.memories.len(),
            counts(&run, same)
        );
        if order == ReferenceOrder::Ranked {
            ranked = Some(run.stored);
        }
    }
}
