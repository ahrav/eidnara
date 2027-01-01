//! Outside seat h493 (explore, fields): what a frozen plan's conflict at its commit charges the host's account.
//!
//! Capture's publication is optimistic: a claim reads the project's rows into a work's prompt, the host's model
//! answers, and the commit checks that each row the plan names is still the row the claim read. Where one moved,
//! the plan is released and the source "is extracted again": a further lease and a further model call. These tests
//! run that race on the daemon's own handler with a scripted model and count the works of each session, on the
//! default branch's road (`Arm::Tip`) and with the three steps of the seat's prototype (`PLAN_AGAIN_STEPS` in
//! `memory_capture/native.rs`), which plans a released
//! source again from the answer in hand where the request that it would be sent next is the request that was answered.
//!
//! The measurements are kept on the seat's own branch and run by hand:
//!
//! ```text
//! cargo test --locked -p daemon --lib h493_ -- --ignored --nocapture --test-threads=1
//! ```
//!
//! A row of a table is one line that begins `H493|`.

use super::*;
use sha2::{Digest, Sha256};

/// One route of a session, with the calls that its client makes.
struct Host<'h> {
    handler: &'h Handler,
    route: u16,
    session: String,
    /// The works that this host was handed, in order: each is one model call on its account.
    works: std::cell::RefCell<Vec<Value>>,
}

impl<'h> Host<'h> {
    fn bind(
        handler: &'h Handler,
        route: u16,
        project: &Path,
        harness: &str,
        session: &str,
    ) -> Self {
        let binding = SessionBinding {
            session: session.to_owned(),
            ..capture_binding(project, harness)
        };
        handler.bind_route(test_route(route), binding);
        Self {
            handler,
            route,
            session: session.to_owned(),
            works: Default::default(),
        }
    }

    fn request(&self, method: &str, fields: Value) -> Value {
        let mut request = json!({"method": method, "session_id": self.session});
        let fields = fields.as_object().unwrap().clone();
        request.as_object_mut().unwrap().extend(fields);
        request
    }

    /// One checkpoint of one message.
    async fn hand_in(&self, id: &str, role: &str, text: &str) {
        let messages = json!([{"id": id, "role": role, "text": text}]);
        self.checkpoint(messages).await;
    }

    /// One checkpoint of the texts of a turn: the first is of `role`, and each further one is the assistant's.
    async fn hand_in_turn(&self, turn: &str, role: &str, texts: &[&str]) {
        let message = |(at, text): (usize, &&str)| {
            let role = if at == 0 { role } else { "assistant" };
            json!({"id": format!("{turn}-m{}", at + 1), "role": role, "text": text})
        };
        let messages: Vec<Value> = texts.iter().enumerate().map(message).collect();
        self.checkpoint(json!(messages)).await;
    }

    async fn checkpoint(&self, messages: Value) {
        let request = self.request("memory.capture", json!({"messages": messages}));
        let route = test_route(self.route);
        let offered = tool_body(self.handler.handle_memory_capture(route, &request).await);
        assert_eq!(offered["state"], "accepted", "{offered}");
    }

    async fn next(&self) -> Value {
        let request = self.request("memory.capture.next", json!({}));
        let route = test_route(self.route);
        let work = tool_body(
            self.handler
                .handle_native_capture_next(route, &request)
                .await,
        );
        if work["state"] == "work" {
            self.works.borrow_mut().push(work.clone());
        }
        work
    }

    async fn submit(&self, work: &Value, output: &Value) -> Value {
        let mut fields = json!({"lease": work["lease"], "output": output.to_string()});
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

    fn calls(&self) -> usize {
        self.works.borrow().len()
    }

    /// The bytes of `system` and `prompt` over every work that the host was handed.
    fn request_bytes(&self) -> usize {
        let works = self.works.borrow();
        let bytes = |work: &Value| {
            work["system"].as_str().unwrap().len() + work["prompt"].as_str().unwrap().len()
        };
        works.iter().map(bytes).sum()
    }

    /// The works whose `system` and `prompt` an earlier work of the host held, byte for byte.
    fn repeated_requests(&self) -> usize {
        let works = self.works.borrow();
        let digests: Vec<String> = works.iter().map(digest).collect();
        (1..digests.len())
            .filter(|&at| digests[..at].contains(&digests[at]))
            .count()
    }
}

fn prompt_of(work: &Value) -> Value {
    serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap()
}

/// The first eight bytes of the SHA-256 of a work's `system`, a zero byte and its `prompt`.
fn digest(work: &Value) -> String {
    let mut hasher = Sha256::new();
    hasher.update(work["system"].as_str().unwrap().as_bytes());
    hasher.update([0]);
    hasher.update(work["prompt"].as_str().unwrap().as_bytes());
    let digest = hasher.finalize();
    let hex = digest.iter().take(8).map(|byte| format!("{byte:02x}"));
    hex.collect()
}

/// Ends every wait that the store holds of a source: the clock does not run here.
fn end_waits(store: &MemoryStore) {
    store
        .execute_tag_sql_for_test("UPDATE memory_capture_jobs SET retry_at_ms=0,paused_until_ms=0")
        .unwrap();
}

/// The rule that an earlier session stated.
const RULE: &str = "Deploys of the harbor run from tags.";
/// Two corrections of the rule, with two new values.
const FIX: &str = "Deploys of the harbor run from branches now, not from tags.";
const FIX_2: &str = "Deploys of the harbor run from signed releases now, not from tags.";
/// What an assistant reports of the repository, against the rule.
const SEEN: &str = "The deploy workflow of the harbor runs from branches.";
/// A rule of another matter.
const OTHER: &str = "The harbor cache expires after ten minutes.";
/// What every value of the rule's fact holds.
const FACT: &str = "Deploys of the harbor run from";

/// The scripted model: a function of the request alone, so that one request always gets one answer. It does what
/// the extractor's system prompt asks of the five sentences above. A user's correction replaces the offered row that
/// holds another value of the fact, and is a new memory where none is offered. A user's repeat of a value that an
/// offered row holds brings nothing while that row is uncontested, and names the row as its copy where it is
/// contested; where the offered row of the fact holds another value, the message states the fact anew and replaces
/// it. An assistant's report contests the offered row of the rule. Any other message brings an empty list.
fn model(work: &Value) -> Value {
    let prompt = prompt_of(work);
    let offered = prompt["existing_memories"].as_array().unwrap();
    let held = |words: &str| {
        let holds = |row: &&Value| row["content"].as_str().unwrap().contains(words);
        offered.iter().find(holds)
    };
    let stated = |quote: &str, row: Option<&Value>| {
        let category = row.map_or(json!("PROJECT_RULES"), |row| row["category"].clone());
        json!({"category": category, "content": quote, "quote": quote, "speaker": "user", "lifetime": "lasting"})
    };
    let decide = |message: &Value| {
        let text = message["text"].as_str().unwrap();
        let mut memories = Vec::new();
        if message["role"] == "user" {
            for said in [FIX, FIX_2, RULE, OTHER] {
                if !text.contains(said) {
                    continue;
                }
                let same = held(said);
                let fact = held(FACT).filter(|_| said != OTHER);
                match (same, fact) {
                    (Some(row), _) if row["contested"] == true => {
                        let mut memory = stated(said, Some(row));
                        memory["duplicate_of"] = row["id"].clone();
                        memories.push(memory);
                    }
                    (Some(_), _) => {}
                    (None, Some(row)) if row["can_replace"] == true => {
                        let mut memory = stated(said, Some(row));
                        memory["replaces"] = row["id"].clone();
                        memories.push(memory);
                    }
                    (None, _) => memories.push(stated(said, None)),
                }
            }
            // A sentence that opens with `Always` is a rule of a matter of its own.
            for said in text.split_inclusive(". ").map(str::trim) {
                if !said.starts_with("Always ") {
                    continue;
                }
                match held(said) {
                    Some(row) if row["contested"] == true => {
                        let mut memory = stated(said, Some(row));
                        memory["duplicate_of"] = row["id"].clone();
                        memories.push(memory);
                    }
                    Some(_) => {}
                    None => memories.push(stated(said, None)),
                }
            }
        } else if text.contains(SEEN) && held(SEEN).is_none() {
            let mut memory = json!({"category": "PROJECT_RULES", "content": SEEN, "quote": SEEN});
            if let Some(row) = held(RULE) {
                memory["contests"] = json!([row["id"]]);
            }
            memories.push(memory);
        }
        json!({"message_id": message["id"], "memories": memories})
    };
    let messages = prompt["messages"].as_array().unwrap();
    let decisions: Vec<Value> = messages.iter().map(decide).collect();
    json!({"version": 1, "decisions": decisions})
}

/// What `project` holds, in a form that two stores can be compared by, since a row's id differs from one store to
/// the next: the text of each memory that every reader is served on explicit search, with the records of a rewrite
/// that its rationale holds, sorted; behind them the lines that a later session is delivered, sorted too, since the
/// ids decide the order of rows that one commit wrote.
fn rows(handler: &Handler, project: &Path) -> Vec<String> {
    let binding = kernel_routes::ProjectBinding::new(project);
    let read = kernel_routes::read::read_visible(
        &handler.kernel.kernel_store().unwrap(),
        &binding.clone().read_by(None),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("memory"),
    );
    let marked = |decision: kernel::DecisionRow| {
        let rationale: Value =
            serde_json::from_str(&decision.payload.rationale).unwrap_or_default();
        let records = [
            "contested_by",
            "stated_again",
            "changed_by",
            "ended_by",
            "typed_before",
            "restates",
        ];
        let held: Vec<&str> = (records.into_iter())
            .filter(|record| rationale.get(record).is_some())
            .collect();
        format!("{} {{{}}}", decision.payload.summary, held.join(","))
    };
    let mut rows: Vec<String> = read.unwrap().decisions.into_values().map(marked).collect();
    rows.sort();
    let later =
        canonical_memory::read_project_memory(&handler.kernel, &binding, "a-later-session", 4000.0);
    let delivered = later.rows().iter();
    let lines = delivered.map(|row| format!("delivered: {}", without_ids(&row.text_and_mark())));
    let mut lines: Vec<String> = lines.collect();
    lines.sort();
    rows.extend(lines);
    rows
}

/// `text` with each row's id, `mem_` and 32 hexadecimal digits, as `mem_*`.
fn without_ids(text: &str) -> String {
    let mut parts = text.split("mem_");
    let mut plain = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let digits = part.bytes().take_while(u8::is_ascii_hexdigit).count();
        plain.push_str("mem_*");
        plain.push_str(&part[digits..]);
    }
    plain
}

/// The road of a source that a conflict released.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Arm {
    /// The default branch's: the source waits for its next extraction.
    Tip,
    /// The prototype's first step: the source is planned again from the answer in hand where every source of the
    /// answered request was released and the next request is the one that was answered, byte for byte.
    Step1,
    /// Its second step: also where the next request offers the same rows in another order.
    Step2,
    /// Its third step: also where some sources of the request were released, or the next request offers other rows,
    /// and each row that the answer names for a released source is offered again and shows what it showed.
    Step3,
}

const ARMS: [Arm; 4] = [Arm::Tip, Arm::Step1, Arm::Step2, Arm::Step3];

fn set_arm(handler: &Handler, arm: Arm) {
    let mut state = handler.native_capture.lock().unwrap();
    state.plan_again_steps_for_test = Some(arm as u8);
}

/// Which of the works that are out together is answered first.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Answered {
    /// The work of the message that arrived last.
    LaterFirst,
    /// The work of the message that arrived first.
    InOrder,
    /// In the first round as `LaterFirst`. Behind it no two works are out together: the sessions are asked one
    /// after the other, the later one first, and each is answered before the next is asked.
    LaterFirstThenAlone,
}

/// A message of a session of its own: the harness, the role and the text.
type Typed<'t> = (&'static str, &'static str, &'t str);

/// What one run of a scenario came to.
struct Outcome {
    /// The works that each session was handed, in the order of the messages' arrival.
    calls: Vec<usize>,
    /// The bytes of `system` and `prompt` over those works.
    bytes: usize,
    /// The works that held a request that their session had been handed before, byte for byte.
    repeated: usize,
    /// The sources that a submit left in the queue behind an answer that was read.
    released: usize,
    /// The rounds in which works were out together.
    rounds: usize,
    /// What the project holds at the end ([`rows`]).
    rows: Vec<String>,
}

impl Outcome {
    fn rows_digest(&self) -> String {
        let digest = Sha256::digest(format!("{:?}", self.rows).as_bytes());
        digest
            .iter()
            .take(6)
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    fn texts(&self) -> String {
        self.rows.join(" / ")
    }
}

/// Runs one scenario: an earlier session states [`RULE`]; then each of `typed` arrives in a session of its own, in
/// order. Every session that finds work takes it before any of them answers, so the works of a round are out
/// together; they are answered in `order`, and the rounds go on until no session finds work.
async fn run(typed: &[Typed<'_>], order: Answered, arm: Arm) -> Outcome {
    run_behind(&[RULE.to_owned()], typed, order, arm).await
}

/// [`run`], behind an earlier session that states each of `seeded` in a message of its own.
async fn run_behind(seeded: &[String], typed: &[Typed<'_>], order: Answered, arm: Arm) -> Outcome {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    set_arm(&handler, arm);
    let seed = Host::bind(&handler, 20, &project, "pi", "ses-seed");
    for (at, rule) in seeded.iter().enumerate() {
        seed.hand_in(&format!("seed-{at}"), "user", rule).await;
        let work = seed.next().await;
        assert_eq!(work["state"], "work", "{work}");
        let taken = seed.submit(&work, &model(&work)).await;
        assert_eq!(taken["state"], "processed", "{taken}");
        assert_eq!(seed.next().await["state"], "ready");
    }
    assert_eq!(rows(&handler, &project).len(), 2 * seeded.len());

    let mut hosts = Vec::new();
    // The sessions that hand their message in and never ask for work, as a harness that was closed: those whose
    // harness stands behind a `-`.
    let mut silent = Vec::new();
    for (at, (harness, role, text)) in typed.iter().enumerate() {
        let session = format!("ses-{at}");
        let (harness, is_silent) = match harness.strip_prefix('-') {
            Some(harness) => (harness, true),
            None => (*harness, false),
        };
        silent.push(is_silent);
        let host = Host::bind(&handler, 30 + at as u16, &project, harness, &session);
        let texts: Vec<&str> = text.split(THEN).collect();
        host.hand_in_turn(&session, role, &texts).await;
        hosts.push(host);
    }
    let completed = || {
        let status = store.memory_capture_status(&capture_key(&project)).unwrap();
        status.completed
    };
    let (mut released, mut rounds) = (0, 0);
    // In the order `LaterFirstThenAlone`, behind the first round: the session that is asked next, and how many
    // sessions in a row found no work.
    let (mut alone, mut idle) = (hosts.len(), 0);
    loop {
        end_waits(&store);
        let one_by_one = order == Answered::LaterFirstThenAlone && rounds > 0;
        let asked = if one_by_one {
            alone = (alone + hosts.len() - 1) % hosts.len();
            alone..alone + 1
        } else {
            0..hosts.len()
        };
        let mut out = Vec::new();
        for at in asked {
            if silent[at] {
                continue;
            }
            let work = hosts[at].next().await;
            if work["state"] == "work" {
                out.push((at, work));
            }
        }
        if out.is_empty() {
            idle += 1;
            if !one_by_one || idle == hosts.len() {
                break;
            }
            continue;
        }
        idle = 0;
        rounds += 1;
        assert!(rounds <= 12, "the queue does not drain");
        if order != Answered::InOrder {
            out.reverse();
        }
        for (at, work) in out {
            let sources = prompt_of(&work)["messages"].as_array().unwrap().len() as i64;
            let before = completed();
            let taken = hosts[at].submit(&work, &model(&work)).await;
            assert_eq!(taken["state"], "processed", "{taken}");
            released += usize::try_from(sources - (completed() - before)).unwrap();
            if std::env::var_os("H493_TRACE").is_some() {
                let (held, left) = (rows(&handler, &project), completed() - before);
                let prompt = &work["prompt"];
                println!("H493|trace|{arm:?}|round {rounds}|session {at}|{prompt}");
                let answer = model(&work);
                println!("H493|trace|{arm:?}|round {rounds}|session {at}|answer {answer}");
                println!(
                    "H493|trace|{arm:?}|round {rounds}|session {at}|left {left} of {sources}|{held:?}"
                );
            }
        }
    }
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    let unread: i64 = (typed.iter().zip(&silent))
        .filter(|(_, is_silent)| **is_silent)
        .map(|((_, _, text), _)| text.split(THEN).count() as i64)
        .sum();
    assert_eq!((status.pending, status.failed), (unread, 0));
    Outcome {
        calls: hosts.iter().map(Host::calls).collect(),
        bytes: hosts.iter().map(Host::request_bytes).sum(),
        repeated: hosts.iter().map(Host::repeated_requests).sum(),
        released,
        rounds,
        rows: rows(&handler, &project),
    }
}

fn outcome_row(table: &str, name: &str, order: Answered, arm: Arm, outcome: &Outcome) -> String {
    let calls: Vec<String> = outcome.calls.iter().map(usize::to_string).collect();
    format!(
        "H493|{table}|{name}|{order:?}|{arm:?}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        calls.join("+"),
        outcome.calls.iter().sum::<usize>(),
        outcome.bytes,
        outcome.repeated,
        outcome.released,
        outcome.rounds,
        outcome.rows.len(),
        outcome.rows_digest(),
        outcome.texts()
    )
}

const HEADER: &str = "scenario|answered|arm|calls_by_session|calls|request_bytes|repeated_requests|released_sources|rounds|rows|rows_digest|texts";

/// A user's message that repeats the stored rule beside a request, and one that corrects it.
const REPEATS: &str = "Deploys of the harbor run from tags. Now look at why the harbor test fails.";
const CORRECTS: &str = "Deploys of the harbor run from branches now, not from tags. Now look at why the harbor test fails.";
const CORRECTS_2: &str = "Deploys of the harbor run from signed releases now, not from tags. Now look at why the harbor test fails.";
const REPORTS: &str =
    "The deploy workflow of the harbor runs from branches. I changed nothing yet.";
const STATES_OTHER: &str =
    "The harbor cache expires after ten minutes. Now look at why the harbor test fails.";
/// Between the texts of one turn, which a session hands in with one checkpoint: what the user typed, then what the
/// assistant wrote.
const THEN: &str = "\u{1e}";
/// A turn in which the user repeats the rule, or corrects it, and the assistant answers.
const REPEATS_TURN: &str = "Deploys of the harbor run from tags. Now look at why the harbor test fails.\u{1e}The harbor test fails in its setup, where the fixture is read before it is written. I changed nothing yet.";
const CORRECTS_TURN: &str = "Deploys of the harbor run from branches now, not from tags. Now look at why the harbor test fails.\u{1e}The harbor test fails in its setup, where the fixture is read before it is written. I changed nothing yet.";
/// A repeat beside a word that holds a name by which a request names a row by its place, so that the request names
/// its rows by their ids.
const REPEATS_BY_IDS: &str =
    "Deploys of the harbor run from tags. Now look at why the arm1 build of the harbor fails.";

/// Table A: two messages that arrive in two sessions while one stored rule stands, by what each says of the rule, by
/// the queues they stand in, and by which work is answered first.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h493, run by hand"]
async fn h493_table_a_two_sessions() {
    println!("H493|A|{HEADER}");
    let scenarios: [(&str, [Typed<'_>; 2]); 12] = [
        (
            "repeat+repeat",
            [("pi", "user", REPEATS), ("opencode", "user", REPEATS)],
        ),
        (
            "repeat+repeat,cli",
            [("pi", "user", REPEATS), ("cli", "user", REPEATS)],
        ),
        (
            "correct+repeat",
            [("pi", "user", CORRECTS), ("opencode", "user", REPEATS)],
        ),
        (
            "repeat+correct",
            [("pi", "user", REPEATS), ("opencode", "user", CORRECTS)],
        ),
        (
            "correct+correct",
            [("pi", "user", CORRECTS), ("opencode", "user", CORRECTS_2)],
        ),
        (
            "repeat+report",
            [("pi", "user", REPEATS), ("opencode", "assistant", REPORTS)],
        ),
        (
            "correct+report",
            [("pi", "user", CORRECTS), ("opencode", "assistant", REPORTS)],
        ),
        (
            "repeat+other",
            [("pi", "user", REPEATS), ("opencode", "user", STATES_OTHER)],
        ),
        (
            "repeat+repeat,one queue",
            [("pi", "user", REPEATS), ("pi", "user", REPEATS)],
        ),
        (
            "turn(repeat)+turn(repeat)",
            [
                ("pi", "user", REPEATS_TURN),
                ("opencode", "user", REPEATS_TURN),
            ],
        ),
        (
            "turn(correct)+turn(repeat)",
            [
                ("pi", "user", CORRECTS_TURN),
                ("opencode", "user", REPEATS_TURN),
            ],
        ),
        (
            "repeat+repeat,by ids",
            [
                ("pi", "user", REPEATS_BY_IDS),
                ("opencode", "user", REPEATS_BY_IDS),
            ],
        ),
    ];
    for (name, typed) in scenarios {
        for order in [Answered::LaterFirst, Answered::InOrder] {
            for arm in ARMS {
                let outcome = run(&typed, order, arm).await;
                println!("{}", outcome_row("A", name, order, arm, &outcome));
            }
        }
    }
}

/// Table B: the same repeat in three sessions, one in each queue that a project has.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h493, run by hand"]
async fn h493_table_b_three_queues() {
    println!("H493|B|{HEADER}");
    let scenarios: [(&str, [Typed<'_>; 3]); 2] = [
        (
            "repeat x3",
            [
                ("pi", "user", REPEATS),
                ("opencode", "user", REPEATS),
                ("cli", "user", REPEATS),
            ],
        ),
        (
            "correct+repeat x2",
            [
                ("pi", "user", CORRECTS),
                ("opencode", "user", REPEATS),
                ("cli", "user", REPEATS),
            ],
        ),
    ];
    for (name, typed) in scenarios {
        for order in [Answered::LaterFirst, Answered::InOrder] {
            for arm in ARMS {
                let outcome = run(&typed, order, arm).await;
                println!("{}", outcome_row("B", name, order, arm, &outcome));
            }
        }
    }
}

/// A first look, on the default branch's road, with each step printed: two sessions of one project, one in each
/// harness, in which the user types the same standing rule that an earlier session stated. The session whose
/// message arrived second is answered first.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h493, run by hand"]
async fn h493_probe_repeat_race() {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    set_arm(&handler, Arm::Tip);
    let queue = || {
        let status = store.memory_capture_status(&capture_key(&project)).unwrap();
        let (pending, failed) = (status.pending, status.failed);
        format!(
            "pending={pending} failed={failed} completed={}",
            status.completed
        )
    };
    let seed = Host::bind(&handler, 8, &project, "pi", "ses-seed");
    seed.hand_in("seed-1", "user", RULE).await;
    let work = seed.next().await;
    assert_eq!(work["state"], "work", "{work}");
    let taken = seed.submit(&work, &model(&work)).await;
    assert_eq!(taken["state"], "processed", "{taken}");
    assert_eq!(seed.next().await["state"], "ready");
    println!("H493|probe|seeded|{:?}", rows(&handler, &project));

    let a = Host::bind(&handler, 9, &project, "pi", "ses-a");
    let b = Host::bind(&handler, 10, &project, "opencode", "ses-b");
    a.hand_in("a-1", "user", REPEATS).await;
    b.hand_in("b-1", "user", REPEATS).await;
    let work_a = a.next().await;
    let work_b = b.next().await;
    println!("H493|probe|work_a|{}|{}", work_a["state"], work_a["prompt"]);
    println!("H493|probe|work_b|{}|{}", work_b["state"], work_b["prompt"]);
    println!("H493|probe|answer_a|{}", model(&work_a));
    let taken_b = b.submit(&work_b, &model(&work_b)).await;
    println!("H493|probe|taken_b|{taken_b}|{}", queue());
    let taken_a = a.submit(&work_a, &model(&work_a)).await;
    println!("H493|probe|taken_a|{taken_a}|{}", queue());
    // A plugin's drain asks for work again at once behind `processed`, and ends where it is told `pending`.
    println!("H493|probe|asked_at_once_a|{}", a.next().await);
    end_waits(&store);
    let again = a.next().await;
    println!("H493|probe|again_a|{}|{}", again["state"], again["prompt"]);
    assert_eq!(again["state"], "work", "{again}");
    let same = work_a["prompt"] == again["prompt"] && work_a["system"] == again["system"];
    println!(
        "H493|probe|same_request|{}|{}|{same}",
        digest(&work_a),
        digest(&again)
    );
    let taken = a.submit(&again, &model(&again)).await;
    println!("H493|probe|taken_again_a|{taken}|{}", queue());
    end_waits(&store);
    println!("H493|probe|last_a|{}", a.next().await);
    println!("H493|probe|last_b|{}", b.next().await);
    println!("H493|probe|rows|{:?}", rows(&handler, &project));
    let (calls_a, calls_b) = (a.calls(), b.calls());
    let (bytes_a, bytes_b) = (a.request_bytes(), b.request_bytes());
    println!("H493|probe|calls|a={calls_a} b={calls_b}|bytes a={bytes_a} b={bytes_b}");
}

/// Two sessions repeat one stored rule, one in each harness, and the later message's work is answered first, so
/// the earlier one's plan meets a conflict at its commit. On the default branch's road the earlier session is
/// handed its request a second time, the same bytes, and pays two calls. With the prototype it pays one, and the
/// project holds what the second call leaves on the default branch's road. The test rejects a prototype that leaves
/// the source to a second call, and one that stores or delivers anything else than the road with the second call.
#[tokio::test(flavor = "multi_thread")]
async fn a_released_source_is_planned_again_from_its_answer_where_its_next_request_is_the_same() {
    let typed = [("pi", "user", REPEATS), ("opencode", "user", REPEATS)];
    let tip = run(&typed, Answered::LaterFirst, Arm::Tip).await;
    assert_eq!(
        (tip.calls.as_slice(), tip.repeated, tip.released),
        (&[2, 1][..], 1, 1)
    );
    let again = run(&typed, Answered::LaterFirst, Arm::Step1).await;
    assert_eq!(
        (again.calls.as_slice(), again.repeated, again.released),
        (&[1, 1][..], 0, 0)
    );
    assert_eq!(again.rows, tip.rows);
    // A correction that a later repeat overtakes is asked the same request again too, and is judged by the same
    // answer against the rewritten row.
    let typed = [("pi", "user", CORRECTS), ("opencode", "user", REPEATS)];
    let tip = run(&typed, Answered::LaterFirst, Arm::Tip).await;
    let again = run(&typed, Answered::LaterFirst, Arm::Step1).await;
    assert_eq!(
        (tip.calls.as_slice(), again.calls.as_slice()),
        (&[2, 1][..], &[1, 1][..])
    );
    assert_eq!(again.rows, tip.rows);
    // Where another session changed the value meanwhile, the next request differs, and the source is extracted
    // again on either road.
    let typed = [("pi", "user", REPEATS), ("opencode", "user", CORRECTS)];
    let tip = run(&typed, Answered::LaterFirst, Arm::Tip).await;
    let again = run(&typed, Answered::LaterFirst, Arm::Step1).await;
    assert_eq!(
        (tip.calls.as_slice(), again.calls.as_slice()),
        (&[2, 1][..], &[2, 1][..])
    );
    assert_eq!((tip.repeated, again.repeated), (0, 0));
    assert_eq!(again.rows, tip.rows);
}

/// A rule of a project, of a matter of its own for each `at`.
fn rule(at: usize) -> String {
    const NAMES: [&str; 10] = [
        "billing", "search", "ingest", "gateway", "mailer", "ledger", "router", "indexer",
        "planner", "exporter",
    ];
    let name = format!("{}{}", NAMES[at % NAMES.len()], at / NAMES.len());
    match at % 4 {
        0 => format!("Always run the {name} tests with the flag --serial."),
        1 => format!("Always deploy {name} from the release branch only."),
        2 => format!("Always log {name} errors at warn, not at error."),
        _ => format!("Always keep generated files under {name}/gen unedited."),
    }
}

/// Table C: a project that holds `seeded` rules, and two sessions, one in each harness, whose first message opens
/// with the same `repeated` of them ahead of a request, as a person's standing opening does. The later message's
/// work is answered first. A row's id differs from one store to the next, and the ids decide the order of rows that
/// one commit wrote anew, so each cell is run in twelve stores.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h493, run by hand"]
async fn h493_table_c_a_standing_opening() {
    println!(
        "H493|C|seeded|repeated|arm|stores|calls_of_first_session|stores_with_a_second_call|second_requests_of_the_same_bytes|request_bytes|rows_digests"
    );
    const STORES: usize = 12;
    for (seeded, repeated) in [(1, 1), (8, 1), (8, 3), (40, 1), (40, 3), (40, 8)] {
        let rules: Vec<String> = (0..seeded).map(rule).collect();
        // The rules that the opening repeats stand apart in the store.
        let step = seeded / repeated;
        let opening: Vec<&str> = (0..repeated).map(|at| rules[at * step].as_str()).collect();
        let opening = format!(
            "{} Now look at why the harbor test fails.",
            opening.join(" ")
        );
        let typed = [
            ("pi", "user", opening.as_str()),
            ("opencode", "user", opening.as_str()),
        ];
        for arm in ARMS {
            let (mut calls, mut second, mut same, mut bytes) = (0, 0, 0, 0);
            let mut digests = Vec::new();
            for _ in 0..STORES {
                let outcome = run_behind(&rules, &typed, Answered::LaterFirst, arm).await;
                assert_eq!(outcome.calls[1], 1);
                calls += outcome.calls[0];
                second += usize::from(outcome.calls[0] == 2);
                same += outcome.repeated;
                bytes += outcome.bytes;
                digests.push(outcome.rows_digest());
            }
            digests.sort();
            digests.dedup();
            println!(
                "H493|C|{seeded}|{repeated}|{arm:?}|{STORES}|{calls}|{second}|{same}|{bytes}|{}",
                digests.join(",")
            );
        }
    }
}

/// Two stored rules of one wording and two matters rank equally for a message that repeats both, so the newer stands
/// first in its request. A later session of another queue repeats the two in two messages, whose two commits write
/// the older rule anew last: the first session's next request offers the same rows in the other order. On the
/// default branch's road, and with the prototype's first step alone, the first session pays a second call; with the
/// second step it pays one, and the project holds what the second call leaves. The test rejects a second step that
/// reads the answer's names by their new places, which would name other rows than the model did, and one that takes
/// a request of other rows for the same.
#[tokio::test(flavor = "multi_thread")]
async fn a_released_source_whose_next_request_offers_the_same_rows_in_another_order_is_planned_again()
 {
    let rules: Vec<String> = (0..8).map(rule).collect();
    let (older, newer) = (&rules[0], &rules[4]);
    let ask = "Now look at why the harbor test fails.";
    let (both, first, second) = (
        format!("{newer} {older} {ask}"),
        format!("{newer} {ask}"),
        format!("{older} {ask}"),
    );
    let typed = [
        ("pi", "user", both.as_str()),
        ("opencode", "user", first.as_str()),
        ("opencode", "user", second.as_str()),
    ];
    let tip = run_behind(&rules, &typed, Answered::LaterFirst, Arm::Tip).await;
    assert_eq!(
        (tip.calls.as_slice(), tip.repeated, tip.released),
        (&[2, 1, 0][..], 0, 1)
    );
    let strict = run_behind(&rules, &typed, Answered::LaterFirst, Arm::Step1).await;
    assert_eq!(
        (strict.calls.as_slice(), strict.released),
        (&[2, 1, 0][..], 1)
    );
    let any_order = run_behind(&rules, &typed, Answered::LaterFirst, Arm::Step2).await;
    assert_eq!(
        (any_order.calls.as_slice(), any_order.released),
        (&[1, 1, 0][..], 0)
    );
    assert_eq!(strict.rows, tip.rows);
    assert_eq!(any_order.rows, tip.rows);
    // A request that offers a row of another text is no such request: the later session corrects the rule.
    let typed = [("pi", "user", REPEATS), ("opencode", "user", CORRECTS)];
    let tip = run(&typed, Answered::LaterFirst, Arm::Tip).await;
    let any_order = run(&typed, Answered::LaterFirst, Arm::Step2).await;
    assert_eq!(
        (tip.calls.as_slice(), any_order.calls.as_slice()),
        (&[2, 1][..], &[2, 1][..])
    );
    assert_eq!(any_order.rows, tip.rows);
}

/// A turn holds what the user typed and what the assistant wrote, and one request reads both. Where the turn of a
/// later session of another queue is answered first, the plan of the typed message is released and that of the
/// assistant's text commits, so the next request holds the typed message alone and is no request that was answered.
/// On the default branch's road, and with the first two steps of the prototype, the first session pays a second
/// call. With the third step it pays one, and the project holds what the second call leaves. The test rejects a
/// third step that plans again where a row that the released plan named shows another text now: there the project
/// must hold what a model's second reading brings, which the answer in hand does not.
#[tokio::test(flavor = "multi_thread")]
async fn a_released_source_of_a_turn_is_planned_again_where_the_rows_that_its_plan_named_show_the_same()
 {
    for first in [REPEATS_TURN, CORRECTS_TURN] {
        let typed = [("pi", "user", first), ("opencode", "user", REPEATS_TURN)];
        let tip = run(&typed, Answered::LaterFirst, Arm::Tip).await;
        assert_eq!(
            (tip.calls.as_slice(), tip.repeated, tip.released),
            (&[2, 1][..], 0, 1)
        );
        let second = run(&typed, Answered::LaterFirst, Arm::Step2).await;
        assert_eq!((second.calls.as_slice(), second.released), (&[2, 1][..], 1));
        let third = run(&typed, Answered::LaterFirst, Arm::Step3).await;
        assert_eq!((third.calls.as_slice(), third.released), (&[1, 1][..], 0));
        assert_eq!(second.rows, tip.rows);
        assert_eq!(third.rows, tip.rows);
    }
    // The later turn corrects the rule. The first turn's answer names no row, and its released plan named the rule
    // as the row that the typed message repeats: that row shows another text now.
    let typed = [
        ("pi", "user", REPEATS_TURN),
        ("opencode", "user", CORRECTS_TURN),
    ];
    let tip = run(&typed, Answered::LaterFirst, Arm::Tip).await;
    let third = run(&typed, Answered::LaterFirst, Arm::Step3).await;
    assert_eq!(
        (tip.calls.as_slice(), third.calls.as_slice()),
        (&[2, 1][..], &[2, 1][..])
    );
    assert_eq!(third.rows, tip.rows);
    assert!(
        tip.rows.iter().any(|row| row.contains("typed_before")),
        "{:?}",
        tip.rows
    );
}

/// Table D: every ordered pair of twelve kinds of a checkpoint, in Pi's queue and in OpenCode's, answered in both
/// orders, on the default branch's road and with the prototype's three steps. A kind is what the user types of the
/// rule (a repeat, one of two corrections, or a rule of another matter), alone or as a turn with what the assistant
/// writes behind it (a plain text, or a report against the rule). Where the two roads leave other rows, the default
/// branch's road is run once more with the works behind the first round answered one by one, which is the order in
/// which the prototype's commits fall.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h493, run by hand"]
async fn h493_table_d_every_pair() {
    let plain =
        "The harbor test fails in its setup, where the fixture is read before it is written.";
    let typed = [REPEATS, CORRECTS, CORRECTS_2, STATES_OTHER];
    let mut kinds: Vec<String> = typed.iter().map(|text| (*text).to_owned()).collect();
    for behind in [plain, REPORTS] {
        kinds.extend(typed.iter().map(|text| format!("{text}{THEN}{behind}")));
    }
    let (mut scenarios, mut released, mut fewer, mut other_rows) = (0, 0, 0, 0);
    let (mut as_one_by_one, mut more) = (0, 0);
    let (mut works, mut bytes) = ([0, 0], [0, 0]);
    for (first_kind, first) in kinds.iter().enumerate() {
        for (second_kind, second) in kinds.iter().enumerate() {
            for order in [Answered::LaterFirst, Answered::InOrder] {
                let typed = [
                    ("pi", "user", first.as_str()),
                    ("opencode", "user", second.as_str()),
                ];
                let tip = run(&typed, order, Arm::Tip).await;
                let step3 = run(&typed, order, Arm::Step3).await;
                scenarios += 1;
                released += usize::from(tip.released > 0);
                let (tip_works, step3_works): (usize, usize) =
                    (tip.calls.iter().sum(), step3.calls.iter().sum());
                fewer += usize::from(step3_works < tip_works);
                more += usize::from(step3_works > tip_works);
                works = [works[0] + tip_works, works[1] + step3_works];
                bytes = [bytes[0] + tip.bytes, bytes[1] + step3.bytes];
                if step3.rows == tip.rows {
                    continue;
                }
                other_rows += 1;
                let alone = run(&typed, Answered::LaterFirstThenAlone, Arm::Tip).await;
                let same = order == Answered::LaterFirst && alone.rows == step3.rows;
                as_one_by_one += usize::from(same);
                println!(
                    "H493|D|other rows|{first_kind}|{second_kind}|{order:?}|tip {:?}|step3 {:?}|tip one by one {:?}|{same}|tip: {}|step3: {}",
                    tip.calls,
                    step3.calls,
                    alone.calls,
                    tip.texts(),
                    step3.texts()
                );
            }
        }
    }
    println!(
        "H493|D|scenarios|with_a_released_source_on_the_tip|with_fewer_works_at_step_3|with_more_works_at_step_3|works_tip|works_step3|request_bytes_tip|request_bytes_step3|with_other_rows|of_those_the_rows_of_the_tip_answered_one_by_one"
    );
    println!(
        "H493|D|{scenarios}|{released}|{fewer}|{more}|{}|{}|{}|{}|{other_rows}|{as_one_by_one}",
        works[0], works[1], bytes[0], bytes[1]
    );
}

/// One scenario of table D with each answered work printed, on two arms: set `H493_TRACE`.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h493, run by hand"]
async fn h493_trace_two_turns_with_a_report() {
    let turn = format!("{REPEATS}{THEN}{REPORTS}");
    let typed = [
        ("pi", "user", turn.as_str()),
        ("opencode", "user", turn.as_str()),
    ];
    for arm in [Arm::Tip, Arm::Step3] {
        let outcome = run(&typed, Answered::LaterFirst, arm).await;
        println!(
            "H493|trace|{arm:?}|end|{:?}|{}",
            outcome.calls,
            outcome.texts()
        );
    }
}

/// Table E: one session that works. An older message of another queue waits unread, as that of a harness which was
/// closed before its message was read, or none does; then a turn arrives in Pi's queue.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement of the outside seat h493, run by hand"]
async fn h493_table_e_one_session_and_a_message_that_waits() {
    println!("H493|E|{HEADER}");
    let plain =
        "The harbor test fails in its setup, where the fixture is read before it is written.";
    let turns = [
        ("turn(repeat,report)", format!("{REPEATS}{THEN}{REPORTS}")),
        ("turn(repeat,plain)", format!("{REPEATS}{THEN}{plain}")),
        ("turn(correct,report)", format!("{CORRECTS}{THEN}{REPORTS}")),
        (
            "turn(other,report)",
            format!("{STATES_OTHER}{THEN}{REPORTS}"),
        ),
    ];
    for (name, turn) in &turns {
        for waits in [true, false] {
            let unread = (
                "-opencode",
                "user",
                "Now look at why the harbor test fails.",
            );
            let typed = [unread, ("pi", "user", turn.as_str())];
            let (typed, name) = match waits {
                true => (&typed[..], format!("unread+{name}")),
                false => (&typed[1..], (*name).to_owned()),
            };
            for arm in ARMS {
                let outcome = run(typed, Answered::InOrder, arm).await;
                println!(
                    "{}",
                    outcome_row("E", &name, Answered::InOrder, arm, &outcome)
                );
            }
        }
    }
}
