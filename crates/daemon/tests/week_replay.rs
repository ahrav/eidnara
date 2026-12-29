//! The same week, played twice.
//!
//! A prototype of the outside seat `outside-explore-fields` (h262) of the portable memory interface campaign, kept on
//! the seat's own branch and in no pull request. It holds one scripted week of one project as a list of events with
//! their order and no times, plays it against a daemon in this process once at an even pace, and plays it again under
//! one change of timing. The two end states are compared by what a person and an agent are given, and not by ids.
//!
//! The method is the metamorphic relation of testers who have no answer key: nobody says here what the right store
//! is, and two ways of living the same week must end in the same one. The model is scripted and answers by the text
//! alone ([`scripted_answer`]), so a difference comes from the product and not from a model.
//!
//! The tests stand in the harness's place, as `capture_joint_faults.rs` does: they offer what a user typed through
//! `memory.capture`, take the work of `memory.capture.next` and answer it through `memory.capture.submit`. So the
//! real Pi and OpenCode processes above the wire, a kill of a daemon's process and the plugins' own memory tool are
//! not in a play; a restart here is the daemon's own shutdown and a start over the same data root.
//!
//! Three tests run by the environment alone and do nothing without it. `WEEK_CHANGE` names the change (`even`,
//! `faster`, `away`, `restart`, `lost`, `interleave`, `held`, `twice`, `clock`, `late`) and `WEEK_RUN` the variant of
//! it, from 0. `plays_one_week` prints one play's end state, `the_same_week_played_twice` how a play under the change
//! relates to the even play, and `cuts_the_week_down` the shortest week under which the part `WEEK_PART` still
//! relates as `WEEK_RELATION`, with a line that holds `WEEK_LINE`. `WEEK_SESSIONS` keeps the week's first sessions,
//! `WEEK_KEEP` the events of the keys it lists, `WEEK_PACE_MS` sets the even pace, `WEEK_OUT` names a directory for
//! the end states, and `WEEK_VERBOSE` prints each work and its answer.

#![cfg(unix)]

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use daemon::kernel_route_fixtures::route_identity;
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use serde_json::{Value, json};
use support::applied::applied_messages;
use support::kernel_daemon::{KernelDaemon, StartOptions, commit_request};

const MODEL: &str = "test/model";
/// The summarizer chain names the model that reads what the user typed. It is a setting of the user's tier alone,
/// which the environment names, so each test runs in a child of this binary with a configuration home of its own.
const USER_TIER: &str = r#"{"history_summarizer": {"model": "test/model"}, "memory": {"enabled": true, "auto_capture": true}}"#;
const CHILD: &str = "EIDNARA_TEST_WEEK_REPLAY_CHILD";

/// Whether this process is the parent of the test `name`: it then runs the test in a child whose user tier is
/// [`USER_TIER`], prints what the child printed, and fails where the child fails.
fn ran_in_a_child(name: &str) -> bool {
    ran_in_a_child_under(name, USER_TIER)
}

/// The user tier of the tests that turn the statement reading and its change reading on, which are off where the
/// user's file does not name them.
const READING_TIER: &str = r#"{"history_summarizer": {"model": "test/model"}, "memory": {"enabled": true, "auto_capture": true, "statement_reading": {"enabled": true, "changes": true}}}"#;

/// [`ran_in_a_child`] with `tier` as the user's configuration file.
fn ran_in_a_child_under(name: &str, tier: &str) -> bool {
    if std::env::var_os(CHILD).is_some() {
        return false;
    }
    let output = support::user_tier_child::run_with_user_tier(name, CHILD, tier);
    print!("{}", String::from_utf8_lossy(&output.stdout));
    true
}
const SESSIONS: usize = 12;
const HOUR_MS: i64 = 60 * 60 * 1000;
const DAY_MS: i64 = 24 * HOUR_MS;
/// The even pace of a play in microseconds an event: 20 ms where the environment asks for a play, and 2 ms in the
/// tests that assert, which play some dozens of weeks.
static EVEN_PACE_US: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(20_000);

/// Sets the pace of the tests that assert.
fn play_briskly() {
    EVEN_PACE_US.store(2_000, std::sync::atomic::Ordering::Relaxed);
}

/// What happens in a session, in the person's order.
#[derive(Clone, Debug, PartialEq)]
enum Act {
    /// The person types a message. The harness offers it for capture and drains the queue at the turn's end.
    Typed(String),
    /// The agent writes a note of the session with `eidnara_note`.
    Note(String),
    /// The agent writes a memory of its own with the memory tool, which commits it through `kernel.commit`.
    Memory(String),
    /// The person marks the standing memory of a topic stale.
    Mark(String),
    /// The person deletes the session of this number.
    Delete(usize),
    /// The session ends, and its harness drains the queue once more.
    End,
}

#[derive(Clone, Debug)]
struct Event {
    /// Stable across plays: the harness's own id of the message or of the command.
    key: String,
    /// 1 to 12. Odd sessions are Pi's, even ones OpenCode's.
    session: usize,
    act: Act,
}

fn harness_of(session: usize) -> &'static str {
    if session % 2 == 1 { "pi" } else { "opencode" }
}

fn session_id(session: usize) -> String {
    format!("week-session-{session:02}")
}

const TEMPLATES: [(&str, &str); 5] = [
    (
        "PROJECT_RULES",
        "use the prefix {v} for files of the {t} kind",
    ),
    (
        "CONSTRAINTS",
        "every job of the {t} group runs with the limit {v}",
    ),
    (
        "CONFIG_VALUES",
        "the service of the {t} team listens on the port named {v}",
    ),
    (
        "NAMING",
        "name each branch of the {t} team with the suffix {v}",
    ),
    ("CONFIG_VALUES", "keep the timeout of the {t} queue at {v}"),
];

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    let first = chars.next().unwrap().to_uppercase().to_string();
    format!("{first}{}", chars.as_str())
}

fn rule_body(rule: usize, value: &str) -> String {
    TEMPLATES[rule % 5]
        .1
        .replace("{v}", value)
        .replace("{t}", &format!("zq{rule:02}"))
}

/// The sentence that states rule `rule` first.
fn rule_text(rule: usize) -> String {
    let body = rule_body(rule, &format!("alpha{rule:02}"));
    // The first template reads as an order, the others as facts.
    if matches!(rule % 5, 0 | 3) {
        format!("Always {body}.")
    } else {
        format!("{}.", capitalized(&body))
    }
}

/// The sentence that corrects rule `rule`, naming the old value.
fn correction_text(rule: usize) -> String {
    format!(
        "From now on {}, not alpha{rule:02}.",
        rule_body(rule, &format!("beta{rule:02}"))
    )
}

fn plan_text(plan: usize) -> String {
    format!("The plan for this week is to migrate the tables of the pl{plan:02} group.")
}

fn ending_text(plan: usize) -> String {
    format!("The migration of the tables of the pl{plan:02} group is finished.")
}

struct Builder {
    events: Vec<Event>,
    session: usize,
    in_session: usize,
    chats: usize,
}

impl Builder {
    fn push(&mut self, act: Act) {
        self.in_session += 1;
        self.events.push(Event {
            key: format!("s{:02}-e{:02}", self.session, self.in_session),
            session: self.session,
            act,
        });
    }

    fn typed(&mut self, text: String) {
        self.push(Act::Typed(text));
    }

    /// A request for work in the turn at hand, which holds nothing to remember.
    fn chat(&mut self) {
        self.chats += 1;
        self.typed(format!(
            "Please run the test suite once more for step {}.",
            self.chats
        ));
    }
}

/// One week of one project: twelve sessions over two harnesses, thirty rules, ten corrections of which three correct
/// a rule that another session stated, four plans that are ended, two marks, a deleted session, a note a session.
fn the_week() -> Vec<Event> {
    let mut week = Builder {
        events: Vec::new(),
        session: 0,
        in_session: 0,
        chats: 0,
    };
    for session in 1..=SESSIONS {
        week.session = session;
        week.in_session = 0;
        week.chat();
        for rule in (1..=30).filter(|rule| (rule - 1) % SESSIONS + 1 == session) {
            week.typed(rule_text(rule));
            // The first seven rules are corrected in the session that stated them.
            if rule <= 7 {
                week.chat();
                week.typed(correction_text(rule));
            }
        }
        match session {
            2 | 8 => {
                let plan = if session == 2 { 1 } else { 4 };
                week.typed(plan_text(plan));
                week.chat();
                week.typed(ending_text(plan));
            }
            3 => week.typed(plan_text(2)),
            5 => week.typed(plan_text(3)),
            6 => week.typed(ending_text(2)),
            7 => week.typed(ending_text(3)),
            // Three corrections of a rule that another session stated: of the same harness, and of the other one.
            10 => week.typed(correction_text(8)),
            11 => week.typed(correction_text(10)),
            12 => week.typed(correction_text(9)),
            _ => {}
        }
        week.chat();
        week.push(Act::Note(format!(
            "Note of session {session:02}: check the list nt{session:02} before the next step."
        )));
        match session {
            7 => week.push(Act::Mark("zq14".to_owned())),
            9 => week.push(Act::Delete(4)),
            12 => week.push(Act::Mark("zq15".to_owned())),
            _ => {}
        }
        week.push(Act::End);
    }
    week.events
}

/// The topic a sentence of the week is about: `zq07` for a rule and its correction, `pl02` for a plan and its end.
fn topic(text: &str) -> Option<&str> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .find(|word| {
            word.len() == 4
                && (word.starts_with("zq") || word.starts_with("pl"))
                && word[2..].chars().all(|c| c.is_ascii_digit())
        })
}

fn category_of(text: &str) -> &'static str {
    match topic(text) {
        Some(topic) if topic.starts_with("zq") => {
            TEMPLATES[topic[2..].parse::<usize>().unwrap() % 5].0
        }
        _ => "CONSTRAINTS",
    }
}

fn is_correction(text: &str) -> bool {
    text.starts_with("From now on ")
}

fn is_ending(text: &str) -> bool {
    text.ends_with(" is finished.")
}

fn is_plan(text: &str) -> bool {
    text.starts_with("The plan for this week ")
}

/// A stored text without the label that says whose words it holds.
fn unlabeled(content: &str) -> &str {
    ["User stated: ", "Relayed text: ", "Assistant reported: "]
        .iter()
        .find_map(|label| content.strip_prefix(label))
        .unwrap_or(content)
}

fn names(content: &str, word: &str) -> bool {
    content
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|part| part == word)
}

/// The scripted model. It answers each kind of capture work by the text of the work alone, by the rules the
/// product's own prompts give a model: a statement is quoted whole as the user's, a sentence that opens "From now on"
/// replaces the stored statements of its topic that hold the old value it names, a sentence that ends "is finished."
/// replaces the stored plan of its topic, the same words as a stored statement of the user are a repeat, and a
/// request for work holds nothing. A plain statement never names a target: its words change nothing explicitly.
fn scripted_answer(work: &Value) -> String {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    if prompt.get("messages").is_some() {
        extraction_answer(&prompt)
    } else if prompt.get("delivered").is_some() {
        change_answer(&prompt)
    } else {
        reading_answer(&prompt)
    }
}

fn is_extraction(work: &Value) -> bool {
    work["system"]
        .as_str()
        .is_some_and(|system| system.starts_with("Extract durable project memory"))
}

fn reading_answer(prompt: &Value) -> String {
    let text = prompt["message"].as_str().unwrap();
    let lasting = topic(text).is_some_and(|topic| topic.starts_with("zq"));
    let statements: Vec<Value> = lasting
        .then(|| {
            json!({"quote": text, "holds": "lasting", "speaker": "user", "category": category_of(text)})
        })
        .into_iter()
        .collect();
    json!({"statements": statements}).to_string()
}

/// The value a correction says no longer holds: `alpha07` of "..., not alpha07.".
fn old_value(text: &str) -> Option<&str> {
    text.rsplit_once(", not ")
        .map(|(_, value)| value.trim_end_matches('.'))
}

fn change_answer(prompt: &Value) -> String {
    let text = prompt["message"].as_str().unwrap();
    let mut changes = Vec::new();
    if let (true, Some(topic), Some(old)) = (is_correction(text), topic(text), old_value(text)) {
        let delivered = prompt["delivered"].as_array().unwrap();
        // "Words that say the same as a delivered statement change none": a delivered statement is changed where
        // it holds the old value as its own, and not where it is this correction, which names that value too.
        let changed = delivered.iter().find(|row| {
            let shown = row["text"].as_str().unwrap_or("");
            names(shown, topic) && names(shown, old) && old_value(shown) != Some(old)
        });
        if let Some(row) = changed {
            changes.push(
                json!({"quote": text, "changes": row["id"], "how": "replaces",
                "speaker": "user", "sure": true}),
            );
        }
    }
    json!({"changes": changes}).to_string()
}

fn extraction_answer(prompt: &Value) -> String {
    let existing = prompt["existing_memories"].as_array().unwrap();
    let messages = prompt["messages"].as_array().unwrap();
    let texts: Vec<&str> = (messages.iter())
        .map(|message| message["text"].as_str().unwrap())
        .collect();
    // "Within the new messages, keep the latest adopted version of a corrected fact": a statement that a later
    // message of the same batch corrects, and a plan that one ends, is not kept.
    let settled_later = |at: usize| {
        let text = texts[at];
        topic(text).is_some_and(|topic| {
            texts[at + 1..].iter().any(|later| {
                names(later, topic)
                    && match old_value(later) {
                        Some(old) => is_correction(later) && names(text, old),
                        None => is_ending(later) && is_plan(text),
                    }
            })
        })
    };
    // "Use each replacement target at most once."
    let mut used = BTreeSet::new();
    let mut decisions = Vec::new();
    for (at, message) in messages.iter().enumerate() {
        let text = message["text"].as_str().unwrap();
        let mut memories = Vec::new();
        if let (Some(topic), false) = (topic(text), settled_later(at)) {
            let content = |row: &Value| row["content"].as_str().unwrap_or("").to_owned();
            let lifetime = if is_plan(text) {
                "current_work"
            } else if is_ending(text) {
                "status"
            } else {
                "lasting"
            };
            let mut memory = json!({"category": category_of(text), "content": text, "quote": text,
                "speaker": "user", "lifetime": lifetime});
            let repeat = existing.iter().find(|row| unlabeled(&content(row)) == text);
            if repeat.is_some_and(|row| row["user_statement"] == true) {
                // The project holds these words as the user's statement already.
            } else if is_correction(text) || is_ending(text) {
                let old = old_value(text);
                let targets: Vec<&Value> = existing
                    .iter()
                    .filter(|row| {
                        let held = content(row);
                        row["can_replace"] == true
                            && names(&held, topic)
                            && match old {
                                Some(old) => names(&held, old),
                                None => row["current_work"] == true,
                            }
                            && !used.contains(row["id"].as_str().unwrap())
                    })
                    .collect();
                if let Some(first) = targets.first() {
                    memory["replaces"] = first["id"].clone();
                    memory["category"] = first["category"].clone();
                    if targets.len() > 1 {
                        let further: Vec<&Value> =
                            targets[1..].iter().map(|row| &row["id"]).collect();
                        memory["also_replaces"] = json!(further);
                    }
                    used.extend(
                        targets
                            .iter()
                            .map(|row| row["id"].as_str().unwrap().to_owned()),
                    );
                } else if let Some(row) = repeat {
                    // The project holds these words without the user's name on them.
                    memory["duplicate_of"] = row["id"].clone();
                }
                memories.push(memory);
            } else {
                if let Some(row) = repeat {
                    memory["duplicate_of"] = row["id"].clone();
                } else if std::env::var_os("WEEK_MODEL_TAKES_THE_LAST_READ_FOR_THE_LAST_SAID")
                    .is_some()
                {
                    // The other reading a model can take: the prompt gives no time, so the message it is asked
                    // about is the user's newest word, and a stored statement of the topic with another value
                    // is what it changes.
                    let changed = existing.iter().find(|row| {
                        row["can_replace"] == true
                            && (row["user_statement"] == true || is_plan(text))
                            && names(&content(row), topic)
                    });
                    if let Some(row) = changed {
                        memory["replaces"] = row["id"].clone();
                    }
                }
                memories.push(memory);
            }
        }
        decisions.push(json!({"message_id": message["id"], "memories": memories}));
    }
    json!({"version": 1, "decisions": decisions}).to_string()
}

/// The change of timing under which a week is played.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Change {
    /// The reference: one event after the other at an even pace.
    Even,
    /// Ten times faster.
    Faster,
    /// The daemon is away for the first third: what was typed meanwhile is offered a session at a time once it is up.
    Away,
    /// A restart of the daemon between every two sessions.
    Restart,
    /// The answer to each tenth event is lost with the daemon, which starts again, and the harness sends it again.
    Lost,
    /// The sessions of the two harnesses run side by side.
    Interleave,
    /// The capture of one session is held back until two days behind the week's end.
    Held,
    /// The harness sends every message twice.
    Twice,
    /// The clock of one harness stands an hour ahead.
    Clock,
    /// The model answers late, once in five extractions: two events of the week pass first.
    Late,
    /// The same sessions in other harnesses: all in Pi, all in OpenCode, or the two swapped.
    Harness,
    /// The sessions in any order the person could have lived them in, event by event.
    Shuffle,
    /// The provider fails one model call in five, once: the harness reports it, and the daemon offers the message
    /// again behind its wait of a second.
    Failed,
}

impl Change {
    fn named(name: &str) -> Self {
        match name {
            "even" => Self::Even,
            "faster" => Self::Faster,
            "away" => Self::Away,
            "restart" => Self::Restart,
            "lost" => Self::Lost,
            "interleave" => Self::Interleave,
            "held" => Self::Held,
            "twice" => Self::Twice,
            "clock" => Self::Clock,
            "late" => Self::Late,
            "harness" => Self::Harness,
            "shuffle" => Self::Shuffle,
            "failed" => Self::Failed,
            other => panic!("no change is named {other}"),
        }
    }
}

/// The session whose capture a `held` play holds back: the one `WEEK_HELD` names, or the variant's own.
fn held_session(of_variant: usize) -> usize {
    std::env::var("WEEK_HELD").map_or(of_variant, |session| session.parse().unwrap())
}

fn now_ms() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    i64::try_from(since.as_millis()).unwrap()
}

/// The directory of the week's project. A test plays every week in the same one, so that a memory has the same id
/// in each play. Memory and capture are on in its configuration file.
fn project_dir() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join(".eidnara")).unwrap();
    let config = r#"{"memory": {"enabled": true, "auto_capture": true}}"#;
    std::fs::write(root.path().join(".eidnara/eidnara.jsonc"), config).unwrap();
    root
}

/// One play of a week: a daemon over one data root, and the harnesses' side of it.
struct Play {
    change: Change,
    run: usize,
    daemon: Option<KernelDaemon>,
    /// The project's directory, the same in every play of a process, so that a memory has the same id in each.
    project: std::path::PathBuf,
    routes: BTreeMap<usize, RouteHandle>,
    clock: support::stepped_clock::ClockSteps,
    /// A work whose answer the model gives late: its session, the work, and the events that pass first.
    late: Option<(usize, Value, usize)>,
    extractions: usize,
    /// The model's calls by kind, and what the daemon answered to each submit that was not `processed`.
    calls: BTreeMap<String, usize>,
    /// When each message was typed, by the host's clock.
    said: BTreeMap<String, i64>,
    trail: Vec<String>,
    verbose: bool,
    settling: bool,
}

impl Play {
    async fn start(change: Change, run: usize, project: &std::path::Path) -> Self {
        Self::start_over(change, run, project, None).await
    }

    /// [`Self::start`] over the data root `data`, which an earlier daemon left.
    async fn start_over(
        change: Change,
        run: usize,
        project: &std::path::Path,
        data: Option<tempfile::TempDir>,
    ) -> Self {
        let project = project.to_path_buf();
        let mut play = Self {
            change,
            run,
            daemon: None,
            project,
            routes: BTreeMap::new(),
            clock: support::stepped_clock::ClockSteps::default(),
            late: None,
            extractions: 0,
            calls: BTreeMap::new(),
            said: BTreeMap::new(),
            trail: Vec::new(),
            verbose: std::env::var_os("WEEK_VERBOSE").is_some(),
            settling: false,
        };
        play.boot(data).await;
        play
    }

    async fn boot(&mut self, data: Option<tempfile::TempDir>) {
        let options = StartOptions {
            data,
            harness: "pi".to_owned(),
            user_tier: true,
            project_config: Some(json!({"memory": {"enabled": true, "auto_capture": true}})),
            ..StartOptions::default()
        };
        self.daemon = Some(KernelDaemon::start_with(options).await);
        self.routes.clear();
    }

    /// Stops the daemon and starts it again over the same data root. The harnesses bind their sessions again.
    async fn restart(&mut self) {
        let data = self.daemon.take().unwrap().shutdown_keeping_data().await;
        self.late = None;
        self.boot(Some(data)).await;
    }

    fn daemon(&self) -> &KernelDaemon {
        self.daemon.as_ref().unwrap()
    }

    /// The harness a session runs in: Pi for the odd sessions of the week and OpenCode for the even ones; where the
    /// change is the harness itself, Pi for all, OpenCode for all, or the two swapped. The two sessions that read the
    /// end state keep theirs.
    fn harness(&self, session: usize) -> &'static str {
        match (session, self.change, self.run) {
            (0, ..) => "pi",
            (13, ..) => "opencode",
            (_, Change::Harness, 0) => "pi",
            (_, Change::Harness, 1) => "opencode",
            (session, Change::Harness, _) => harness_of(session + 1),
            (session, ..) => harness_of(session),
        }
    }

    /// The route of a session of the week, or of the session that reads the end state for a harness (0 for Pi, 13
    /// for OpenCode).
    async fn route(&mut self, session: usize) -> RouteHandle {
        if let Some(route) = self.routes.get(&session) {
            return *route;
        }
        let route = RouteHandle {
            channel: 100 + u16::try_from(session).unwrap(),
            epoch: 1,
        };
        let harness = match session {
            0 => "pi",
            13 => "opencode",
            session => self.harness(session),
        };
        let identity = route_identity(&self.project, harness, &session_id(session));
        let bound = self.daemon().handler().bind(route, identity).await;
        assert!(matches!(bound, BindOutcome::Accept));
        self.routes.insert(session, route);
        route
    }

    async fn call(&mut self, session: usize, mut request: Value) -> Value {
        let route = self.route(session).await;
        if request.get("method").is_some() {
            request["session_id"] = json!(session_id(session));
        }
        self.daemon().call_on(route, request).await
    }

    fn note(&mut self, line: String) {
        if self.verbose {
            println!("    {line}");
        }
        self.trail.push(line);
    }
}

impl Play {
    /// The time a harness gives a message: when it was typed, by the harness's own clock. The fourth variant sets
    /// OpenCode's clock half a minute behind, the fifth as far as `WEEK_SKEW_MS` says.
    fn said_at(&self, session: usize, key: &str) -> i64 {
        let ahead = match (self.change, self.run, self.harness(session)) {
            (Change::Clock, 0, "opencode") | (Change::Clock, 1, "pi") => HOUR_MS,
            (Change::Clock, 2, "opencode") => -HOUR_MS,
            (Change::Clock, 3, "opencode") => -30_000,
            (Change::Clock, 4, "opencode") => {
                std::env::var("WEEK_SKEW_MS").unwrap().parse().unwrap()
            }
            _ => 0,
        };
        self.said.get(key).copied().unwrap_or_else(now_ms) + ahead
    }

    /// The session whose harness ends before the model has read what it offered, in the later variants of a held
    /// capture: its text waits in the daemon's queue for the next drain of that harness.
    fn undrained(&self) -> Option<usize> {
        match (self.change, self.run) {
            (Change::Held, 3) => Some(held_session(10)),
            (Change::Held, 4) => Some(held_session(9)),
            (Change::Held, 5) => Some(held_session(3)),
            _ => None,
        }
    }

    /// Offers what the user typed in `session`, as one request of its harness.
    async fn offer(&mut self, session: usize, typed: &[(&str, &str)]) {
        let messages: Vec<Value> = typed
            .iter()
            .map(|(key, text)| {
                json!({"id": key, "role": "user", "text": text, "created_at_ms": self.said_at(session, key)})
            })
            .collect();
        let request = json!({"method": "memory.capture", "messages": messages});
        let answer = self.call(session, request).await;
        if answer["state"] != "accepted" {
            let keys: Vec<&str> = typed.iter().map(|(key, _)| *key).collect();
            self.note(format!("the offer of {keys:?} was answered {answer}"));
        }
    }

    /// The harness's drain at the end of a turn: it asks for work and answers it until the daemon names none.
    async fn drain(&mut self, session: usize) -> String {
        let harness = self.harness(session);
        let is_out = |(held, ..): &(usize, Value, usize)| self.harness(*held) == harness;
        if self.late.as_ref().is_some_and(is_out) {
            // The harness's one lease is out with the model.
            return "held".to_owned();
        }
        loop {
            let request = json!({"method": "memory.capture.next", "model": MODEL});
            let work = self.call(session, request).await;
            let state = work["state"].as_str().unwrap_or("none").to_owned();
            if state != "work" {
                if state != "ready" {
                    self.note(format!("a drain of session {session} ended {work}"));
                }
                return state;
            }
            let kind = if is_extraction(&work) {
                "extraction"
            } else if work["prompt"]
                .as_str()
                .unwrap()
                .starts_with("{\"delivered\"")
            {
                "change reading"
            } else {
                "statement reading"
            };
            *self.calls.entry(kind.to_owned()).or_default() += 1;
            if is_extraction(&work) {
                self.extractions += 1;
                if self.change == Change::Late
                    && !self.settling
                    && self.late.is_none()
                    && self.extractions % 5 == (self.run + 1) % 5
                {
                    // The fourth variant's answer comes twelve events late, the others' two.
                    let events = if self.run == 3 { 12 } else { 2 };
                    self.late = Some((session, work, events));
                    return "held".to_owned();
                }
                if self.change == Change::Failed
                    && !self.settling
                    && self.extractions % 5 == (self.run + 1) % 5
                {
                    // The provider fails this call, and the harness says so. The daemon offers the message again
                    // once its wait is over.
                    let request = json!({"method": "memory.capture.submit", "lease": work["lease"],
                        "error": "provider_unavailable"});
                    let failed = self.call(session, request).await;
                    *self.calls.entry("failed".to_owned()).or_default() += 1;
                    if self.verbose {
                        println!("    a failed call was answered {failed}");
                    }
                    continue;
                }
            }
            self.answer(session, &work).await;
        }
    }

    async fn answer(&mut self, session: usize, work: &Value) {
        let output = scripted_answer(work);
        if self.verbose {
            println!("    work: {}\n    answer: {output}", work["prompt"]);
        }
        let model = work.get("model").cloned().unwrap_or(json!(MODEL));
        let request = json!({"method": "memory.capture.submit", "lease": work["lease"], "model": model,
            "output": output});
        let submitted = self.call(session, request).await;
        if submitted["state"] != "processed" {
            self.note(format!(
                "a submit of session {session} was answered {submitted}"
            ));
        }
    }

    /// The rows a read of the project's memory serves a session, newest first: all of them, or those that hold a
    /// term of `matching`.
    async fn read(&mut self, session: usize, matching: Option<&str>) -> Vec<Value> {
        let project = self.project.to_str().unwrap().to_owned();
        let mut request = json!({"method": "kernel.read", "project_root": project, "surface": "explicit_search",
            "as_of": null, "gated": false});
        if let Some(query) = matching {
            request["matching"] = json!(query);
            request["decisions_of"] = json!("memory");
        }
        let mut rows = Vec::new();
        loop {
            let read = self.call(session, request.clone()).await;
            let page = read["rows"].as_array().cloned();
            rows.extend(page.unwrap_or_else(|| panic!("the read answers rows: {read}")));
            if read["next"].is_null() {
                return rows;
            }
            request["before"] = read["next"].clone();
        }
    }

    async fn rows(&mut self, session: usize) -> Vec<Value> {
        self.read(session, None).await
    }

    /// The person marks the standing memory of `topic` stale: the one whose text comes first.
    async fn mark(&mut self, session: usize, key: &str, topic: &str) {
        let mut held: Vec<(String, String)> = (self.rows(session).await.iter())
            .filter(|row| row["object"]["domain_id"] == "memory")
            .filter_map(|row| {
                let summary = row["decision"]["payload"]["summary"].as_str()?;
                let object_id = row["object"]["object_id"].as_str()?;
                names(summary, topic).then(|| (summary.to_owned(), object_id.to_owned()))
            })
            .collect();
        held.sort();
        let Some((summary, object_id)) = held.first().cloned() else {
            self.note(format!("the mark of {topic} found no memory"));
            return;
        };
        let project = self.project.clone();
        let operation = json!({"op": "disposition", "object_id": object_id, "event": "mark_stale"});
        let mut request = commit_request(&project, key, key, vec![operation]);
        request["intent"]["actor"] = json!(format!("user:{}", self.harness(session)));
        request["intent"]["cause"] = json!(format!("/eidnara-memory-mark mark_stale {topic}"));
        request["source_kind"] = json!("user");
        let answer = self.call(session, request).await;
        self.note(format!(
            "the mark of {summary:?} was answered {} {}",
            answer["state"], answer["dispositions"]
        ));
    }

    async fn deliver(&mut self, event: &Event) {
        let session = event.session;
        let twice = self.change == Change::Twice;
        match &event.act {
            Act::Typed(text) => {
                let typed = [(event.key.as_str(), text.as_str())];
                self.offer(session, &typed).await;
                if self.undrained() == Some(session) {
                    return;
                }
                if twice && self.run == 0 {
                    self.offer(session, &typed).await;
                }
                self.drain(session).await;
                if twice && self.run == 1 {
                    self.offer(session, &typed).await;
                    self.drain(session).await;
                }
                if twice && self.run == 3 {
                    // The harness sends the same text again under another id of its own.
                    let again = format!("{}-again", event.key);
                    self.offer(session, &[(again.as_str(), text.as_str())])
                        .await;
                    self.drain(session).await;
                }
            }
            Act::Note(text) => {
                let request = json!({"name": "eidnara_note", "command_id": event.key,
                    "arguments": {"action": "write", "content": text}});
                for _ in 0..if twice { 2 } else { 1 } {
                    let answer = self.call(session, request.clone()).await;
                    if answer["isError"] == true {
                        self.note(format!("the note {} was answered {answer}", event.key));
                    }
                }
            }
            Act::Memory(text) => {
                // The tool's commit carries the call's id as its key, so the same call sent again is the same commit.
                let spec = json!({
                    "decision_id": format!("agent-decision-{}", event.key),
                    "object_id": format!("agent-memory-{}", event.key),
                    "domain_id": "memory",
                    "decision_kind": "ARCHITECTURE",
                    "payload": {"summary": text, "rationale": "noted by the agent"},
                    "source_id": format!("agent-lineage-{}", event.key),
                    "source_revision": 1,
                });
                let operation = json!({"op": "insert_decision", "spec": spec});
                let request =
                    commit_request(&self.project, &event.key, &event.key, vec![operation]);
                for _ in 0..if twice { 2 } else { 1 } {
                    let answer = self.call(session, request.clone()).await;
                    if answer["state"]["kind"] != "available" {
                        self.note(format!("the memory {} was answered {answer}", event.key));
                    }
                }
            }
            Act::Mark(topic) => {
                for _ in 0..if twice { 2 } else { 1 } {
                    self.mark(session, &event.key, topic).await;
                }
            }
            Act::Delete(target) => {
                for _ in 0..if twice { 2 } else { 1 } {
                    let answer = self
                        .call(*target, json!({"method": "session.delete"}))
                        .await;
                    if answer["ok"] != true {
                        self.note(format!(
                            "the delete of session {target} was answered {answer}"
                        ));
                    }
                }
            }
            Act::End => {
                if self.undrained() != Some(session) {
                    self.drain(session).await;
                }
            }
        }
    }
}

/// One step of a play.
enum Step<'a> {
    Event(&'a Event),
    /// What the user typed in a session, offered as one request, and drained where `drain` says so.
    Batch {
        session: usize,
        typed: Vec<&'a Event>,
        drain: bool,
    },
    Drain(usize),
    Restart,
    Clock(i64),
}

/// A small generator with a seed, so a play can be repeated.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = (self.0)
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
}

/// Whether `event` answers `earlier`, an event of another session: a correction and an end answer the statement of
/// their topic, a mark every message about its topic, and a delete every event of the session it deletes. The person
/// cannot do it sooner.
fn answers(event: &Event, earlier: &Event) -> bool {
    let about = |topic: &str, statements_alone: bool| match &earlier.act {
        Act::Typed(text) => {
            names(text, topic) && !(statements_alone && (is_correction(text) || is_ending(text)))
        }
        _ => false,
    };
    match &event.act {
        Act::Typed(text) if is_correction(text) || is_ending(text) => {
            topic(text).is_some_and(|topic| about(topic, true))
        }
        Act::Mark(topic) => about(topic, false),
        Act::Delete(session) => earlier.session == *session,
        _ => false,
    }
}

fn is_typed(event: &&Event) -> bool {
    matches!(event.act, Act::Typed(_))
}

/// The order in which a play under `change` delivers the week.
fn schedule(week: &[Event], change: Change, run: usize) -> Vec<Step<'_>> {
    let mut steps = Vec::new();
    match change {
        Change::Even
        | Change::Faster
        | Change::Clock
        | Change::Late
        | Change::Harness
        | Change::Failed => {
            steps.extend(week.iter().map(Step::Event));
        }
        Change::Twice => {
            for event in week {
                // In the third variant the harness offers a session's whole transcript again at its end.
                let typed: Vec<&Event> = (week.iter())
                    .filter(|other| other.session == event.session)
                    .filter(is_typed)
                    .collect();
                if run == 2 && event.act == Act::End && !typed.is_empty() {
                    let session = event.session;
                    steps.push(Step::Batch {
                        session,
                        typed,
                        drain: true,
                    });
                }
                steps.push(Step::Event(event));
            }
        }
        Change::Away => {
            let (first, rest) = week.split_at(week.len() / 3);
            let mut waiting: BTreeMap<usize, Vec<&Event>> = BTreeMap::new();
            for event in first.iter().filter(is_typed) {
                waiting.entry(event.session).or_default().push(event);
            }
            let mut sessions: Vec<usize> = waiting.keys().copied().collect();
            // The third variant brings the sessions back in the other order.
            if run == 2 {
                sessions.reverse();
            }
            for &session in &sessions {
                let typed = waiting[&session].clone();
                // The second variant offers every session's text before any of it is read.
                steps.push(Step::Batch {
                    session,
                    typed,
                    drain: run != 1,
                });
            }
            if run == 1 {
                steps.extend(sessions.iter().map(|&session| Step::Drain(session)));
            }
            steps.extend(
                first
                    .iter()
                    .filter(|event| !is_typed(event))
                    .map(Step::Event),
            );
            steps.extend(rest.iter().map(Step::Event));
        }
        Change::Restart => {
            for event in week {
                steps.push(Step::Event(event));
                let behind = match run {
                    0 => event.session % 2 == 0,
                    1 => event.session % 2 == 1,
                    _ => true,
                };
                if event.act == Act::End && behind {
                    steps.push(Step::Restart);
                }
            }
        }
        Change::Lost => {
            for (index, event) in week.iter().enumerate() {
                steps.push(Step::Event(event));
                if (index + 1 + 3 * run).is_multiple_of(10) {
                    steps.push(Step::Restart);
                    steps.push(Step::Event(event));
                }
            }
        }
        Change::Interleave => {
            let mut random = Lcg(0x9e37_79b9_7f4a_7c15 ^ u64::try_from(run).unwrap());
            for pair in 0..SESSIONS / 2 {
                let mut sides = [1, 2].map(|side| {
                    let of_side = week.iter().filter(|event| event.session == 2 * pair + side);
                    of_side.collect::<std::collections::VecDeque<&Event>>()
                });
                while sides.iter().any(|side| !side.is_empty()) {
                    // A correction and an end follow the statement they answer, also where the other window made
                    // it: the person cannot say them sooner. Only the later session's can wait for the earlier's.
                    let waits = sides[1].front().is_some_and(|event| match &event.act {
                        Act::Typed(text) if is_correction(text) || is_ending(text) => sides[0]
                            .iter()
                            .any(|earlier| match (&earlier.act, topic(text)) {
                                (Act::Typed(stated), Some(topic)) => {
                                    names(stated, topic)
                                        && !is_correction(stated)
                                        && !is_ending(stated)
                                }
                                _ => false,
                            }),
                        _ => false,
                    });
                    let pick = match (sides[0].is_empty(), sides[1].is_empty()) {
                        (true, _) => 1,
                        (_, true) => 0,
                        _ if waits => 0,
                        _ => usize::try_from(random.next() % 2).unwrap(),
                    };
                    steps.push(Step::Event(sides[pick].pop_front().unwrap()));
                }
            }
        }
        Change::Shuffle => {
            // Any order in which the person could have lived the week: each session keeps its own order, and a
            // correction, an end, a mark and a delete come behind what they answer.
            let mut random = Lcg(0x2545_f491_4f6c_dd1d ^ u64::try_from(run).unwrap());
            let mut queues: BTreeMap<usize, std::collections::VecDeque<&Event>> = BTreeMap::new();
            for event in week {
                queues.entry(event.session).or_default().push_back(event);
            }
            loop {
                let ready: Vec<usize> = (queues.iter())
                    .filter(|(session, queue)| {
                        queue.front().is_some_and(|front| {
                            !queues.iter().any(|(other, waiting)| {
                                other != *session
                                    && waiting.iter().any(|earlier| answers(front, earlier))
                            })
                        })
                    })
                    .map(|(session, _)| *session)
                    .collect();
                if ready.is_empty() {
                    break;
                }
                let session = ready[usize::try_from(random.next()).unwrap() % ready.len()];
                steps.push(Step::Event(
                    queues.get_mut(&session).unwrap().pop_front().unwrap(),
                ));
            }
        }
        Change::Held if run >= 3 => {
            // The text reaches the daemon in time and waits there: [`Play::undrained`] names the session.
            steps.extend(week.iter().map(Step::Event));
        }
        Change::Held => {
            let held = held_session([8, 10, 3][run]);
            let is_held = |event: &&Event| event.session == held && is_typed(event);
            steps.extend(week.iter().filter(|event| !is_held(event)).map(Step::Event));
            let typed: Vec<&Event> = week.iter().filter(is_held).collect();
            steps.push(Step::Clock(2 * DAY_MS));
            if !typed.is_empty() {
                steps.push(Step::Batch {
                    session: held,
                    typed,
                    drain: true,
                });
            }
        }
    }
    steps
}

impl Play {
    async fn step(&mut self, step: &Step<'_>) {
        match step {
            Step::Event(event) => self.deliver(event).await,
            Step::Batch {
                session,
                typed,
                drain,
            } => {
                let typed: Vec<(&str, &str)> = (typed.iter())
                    .filter_map(|event| match &event.act {
                        Act::Typed(text) => Some((event.key.as_str(), text.as_str())),
                        _ => None,
                    })
                    .collect();
                self.offer(*session, &typed).await;
                if *drain {
                    self.drain(*session).await;
                }
            }
            Step::Drain(session) => {
                self.drain(*session).await;
            }
            Step::Restart => self.restart().await,
            Step::Clock(by_ms) => self.clock.step(*by_ms),
        }
        // The model's late answer arrives two events on, and the harness drains behind it.
        if let Some((session, work, left)) = self.late.take() {
            if left == 0 {
                self.answer(session, &work).await;
                self.drain(session).await;
            } else {
                self.late = Some((session, work, left - 1));
            }
        }
    }
}

/// The project's memory block of a served request, without its tags.
fn memory_block(served: &[Value]) -> Option<String> {
    fn find(value: &Value, block: &mut Option<String>) {
        match value {
            Value::String(text) => {
                let start = text.rfind("<project-memory>");
                let end = text.rfind("</project-memory>");
                if let (Some(start), Some(end)) = (start, end)
                    && start < end
                {
                    *block = Some(text[start + "<project-memory>".len()..end].to_owned());
                }
            }
            Value::Array(items) => items.iter().for_each(|item| find(item, block)),
            Value::Object(members) => members.values().for_each(|member| find(member, block)),
            _ => {}
        }
    }
    let mut block = None;
    served.iter().for_each(|message| find(message, &mut block));
    block
}

/// A line of the block without the handle ahead of it.
fn without_handle(line: &str) -> &str {
    match line.split_once(": ") {
        Some((handle, rest)) if !handle.is_empty() && !handle.contains(char::is_whitespace) => rest,
        _ => line,
    }
}

type QueueRow = (String, bool, bool);

impl Play {
    /// Lets what waits be read: the model's late answer arrives, and the next session of each harness drains until
    /// the daemon names no work, for eight seconds at most. Returns the word each drain ended with.
    async fn settle(&mut self) -> BTreeMap<String, String> {
        // No answer is late behind the week's end.
        self.settling = true;
        if let Some((session, work, _)) = self.late.take() {
            self.answer(session, &work).await;
        }
        let mut ends = BTreeMap::new();
        for (harness, session) in [("pi", 0), ("opencode", 13)] {
            let started = Instant::now();
            let state = loop {
                let state = self.drain(session).await;
                if state == "ready" || started.elapsed() > Duration::from_secs(8) {
                    break state;
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            };
            ends.insert(harness.to_owned(), state);
        }
        ends
    }

    /// The memory block of the first request of a new session, line by line, without the handles.
    async fn block(&mut self, session: usize) -> Vec<String> {
        let request = json!({
            "method": "transform",
            "kind": "transform",
            "boundary": null,
            "base_revision": "canonical-memory-base",
            "serializer_profile": "owned-llmrunner",
            "render_config": "week",
            "messages": [{"mid": "m1", "ordinal": 1, "ck": {
                "role": "user",
                "content": [{"kind": {"type": "text", "text": "What is left to do here?"}}],
                "meta": {"harness_id": "m1"},
            }}],
        });
        let response = self.call(session, request.clone()).await;
        assert_eq!(response["status"], "ok", "{response}");
        let mut request = request;
        request["session_id"] = json!(session_id(session));
        let block = memory_block(&applied_messages(&request, &response)).unwrap_or_default();
        if self.verbose {
            println!("    block of session {session}:\n{block}");
        }
        block
            .lines()
            .map(without_handle)
            .map(str::to_owned)
            .collect()
    }

    /// Every message of the capture queue: whether it is completed, and whether it is given up.
    fn queue(&self) -> Vec<QueueRow> {
        let store = self.daemon().memory_store().unwrap();
        let rows: Result<Vec<QueueRow>, _> = store.with_conn_for_test(|conn| {
            conn.prepare(
                "SELECT message_id,commit_seq IS NOT NULL,abandoned_at_ms IS NOT NULL \
                 FROM memory_capture_jobs ORDER BY message_id",
            )?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .collect()
        });
        rows.unwrap()
    }

    /// What each ended memory was followed by: the text it had, and the text that took its place, or none where it
    /// was retired. Read from the kernel store's file, since no route serves a row that has ended by its text.
    fn lineage(&self) -> Vec<Value> {
        let path = self.daemon().store().db_path_for_test().to_owned();
        let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
        let store = rusqlite::Connection::open_with_flags(path, flags).unwrap();
        let summary = |payload: Vec<u8>| -> Value {
            let payload: Value = serde_json::from_slice(&payload).unwrap_or(Value::Null);
            payload["summary"].clone()
        };
        let mut ended = store
            .prepare(
                "SELECT old.decision_payload,new.decision_payload FROM decisions old \
                 JOIN object_registry held ON held.object_id=old.object_id \
                 LEFT JOIN decisions new ON new.object_id=old.superseded_by \
                 WHERE held.domain_id='memory' AND old.invalidated_commit_seq IS NOT NULL",
            )
            .unwrap();
        let mut pairs: Vec<Value> = ended
            .query_map([], |row| {
                let (old, new): (Vec<u8>, Option<Vec<u8>>) = (row.get(0)?, row.get(1)?);
                Ok(json!({"was": summary(old), "is": new.map(summary)}))
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        pairs.sort_by_key(Value::to_string);
        pairs
    }

    /// The first five results of a search for `query`: the rows that the daemon's matching read serves, in the
    /// order of the contract's reference ranking over their texts. The gateway's Find joins the same two parts.
    async fn search(&mut self, query: &str) -> Vec<String> {
        let rows = self.read(0, Some(query)).await;
        let held: Vec<(String, u64, String)> = (rows.iter())
            .filter_map(|row| {
                let text = row["decision"]["payload"]["summary"].as_str()?;
                let recency = row["object"]["created_commit_seq"].as_u64()?;
                Some((
                    text.to_owned(),
                    recency,
                    row["object"]["object_id"].as_str()?.to_owned(),
                ))
            })
            .collect();
        let entries: Vec<portable_contract::RankEntry<'_>> = (held.iter())
            .map(|(text, recency, id)| portable_contract::RankEntry {
                text,
                recency: *recency,
                id: id.as_bytes(),
            })
            .collect();
        let ranked = portable_contract::rank(query, 5, &entries);
        ranked.into_iter().map(|at| held[at].0.clone()).collect()
    }

    /// What a person and an agent are given at the week's end, without ids.
    async fn end_state(&mut self) -> Value {
        let ends = self.settle().await;
        let mut blocks = serde_json::Map::new();
        for (harness, session) in [("pi", 0), ("opencode", 13)] {
            blocks.insert(harness.to_owned(), json!(self.block(session).await));
        }
        let served = self.rows(0).await;
        if self.verbose {
            println!(
                "    a row as it is served: {}",
                served.first().unwrap_or(&Value::Null)
            );
        }
        let rows: Vec<Value> = (served.iter())
            .filter(|row| row["object"]["domain_id"] == "memory")
            .map(|row| {
                json!({
                    "text": row["decision"]["payload"]["summary"],
                    "kind": row["decision"]["decision_kind"],
                    "visibility": row["visibility"],
                })
            })
            .collect();
        let mut search = serde_json::Map::new();
        for question in questions() {
            let found = self.search(&question).await;
            search.insert(question, json!(found));
        }
        let mut notes = serde_json::Map::new();
        for session in 1..=SESSIONS {
            let request = json!({"name": "eidnara_note", "arguments": {"action": "read"}});
            let answer = self.call(session, request).await;
            // A note's number is an id.
            let text = answer["content"][0]["text"].as_str().unwrap_or("");
            let lines: Vec<&str> = (text.lines())
                .map(|line| match line.split_once("**: ") {
                    Some((number, note)) if number.starts_with("- **#") => note,
                    _ => line,
                })
                .collect();
            notes.insert(format!("session {session:02}"), json!(lines));
        }
        let status = self
            .call(0, json!({"method": "memory.capture.status"}))
            .await;
        // A text that the harness sent again under another id is a message of the change, and none of the week.
        let queue: Vec<Value> = (self.queue().into_iter())
            .filter(|(message, ..)| !message.ends_with("-again"))
            .map(|(message, completed, given_up)| {
                let state = match (completed, given_up) {
                    (true, _) => "completed",
                    (_, true) => "given up",
                    _ => "waits",
                };
                json!([message, state])
            })
            .collect();
        json!({
            "blocks": blocks,
            "rows": rows,
            "lineage": self.lineage(),
            "search": search,
            "notes": notes,
            "waits": {"drains": ends, "pending": status["pending"], "failed": status["failed"], "queue": queue},
            "completed": status["completed"],
            "calls": self.calls,
            "trail": self.trail,
        })
    }
}

/// Twenty questions of the next session: sixteen about the topic of a rule, four about a plan. A question shares
/// more of its words with the rows of its topic than with any other row, so its first result is no tie: the
/// contract's ranking counts the distinct words a row holds and breaks a tie by recency, which follows arrival.
fn questions() -> Vec<String> {
    let asked = [
        "prefix for files of the {t} kind",
        "limit for the jobs of the {t} group",
        "port of the service of the {t} team",
        "suffix for a branch of the {t} team",
        "timeout of the {t} queue",
    ];
    let rules = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 14, 15, 16, 20, 28, 30];
    let mut questions: Vec<String> = (rules.iter())
        .map(|rule| {
            let about = asked[rule % 5].replace("{t}", &format!("zq{rule:02}"));
            format!("Which {about}?")
        })
        .collect();
    questions.extend((1..=4).map(|plan| {
        format!("Is the migration of the tables of the pl{plan:02} group still open?")
    }));
    questions
}

/// Plays `week` under `change` on a daemon of its own, for the project at `project`, and returns the end state.
async fn play(week: &[Event], change: Change, run: usize, project: &std::path::Path) -> Value {
    let mut play = Play::start(change, run, project).await;
    let even_ms = std::env::var("WEEK_PACE_MS").ok();
    let even_us = even_ms.map_or_else(
        || EVEN_PACE_US.load(std::sync::atomic::Ordering::Relaxed),
        |pace| pace.parse::<u64>().unwrap() * 1_000,
    );
    let pace = Duration::from_micros(if change == Change::Faster {
        even_us / 10
    } else {
        even_us
    });
    // The person types at the play's pace, in the week's order, or in the order of the two windows side by side.
    // A message that reaches the daemon later was still said then.
    let typed_in_order: Vec<&Event> = match change {
        Change::Interleave | Change::Shuffle => (schedule(week, change, run).iter())
            .filter_map(|step| match step {
                Step::Event(event) => Some(*event),
                _ => None,
            })
            .collect(),
        _ => week.iter().collect(),
    };
    let began = now_ms();
    for (at, event) in typed_in_order.iter().enumerate() {
        let since = pace.as_millis() * u128::try_from(at).unwrap();
        (play.said).insert(event.key.clone(), began + i64::try_from(since).unwrap());
    }
    for step in schedule(week, change, run) {
        play.step(&step).await;
        tokio::time::sleep(pace).await;
    }
    let state = play.end_state().await;
    play.daemon.take().unwrap().shutdown().await;
    state
}

/// The week the environment asks for: all of it, its first `WEEK_SESSIONS` sessions, or the events `WEEK_KEEP` names;
/// or, where `WEEK_SEED` is set, the week generated from that seed, of `WEEK_SESSIONS` sessions (six where unset) and
/// ten turns each.
fn asked_week() -> Vec<Event> {
    let sessions = std::env::var("WEEK_SESSIONS").ok();
    let sessions = sessions.map(|count| count.parse::<usize>().unwrap());
    let keep = std::env::var("WEEK_KEEP").ok();
    let keep: Option<BTreeSet<&str>> = keep.as_deref().map(|keys| keys.split(',').collect());
    let week = match std::env::var("WEEK_SEED") {
        Ok(seed) => generated_week(seed.parse().unwrap(), sessions.unwrap_or(6), 10),
        Err(_) => the_week(),
    };
    // `WEEK_AGENT_MEMORIES` adds one memory of the agent to each session.
    let week = match std::env::var_os("WEEK_AGENT_MEMORIES") {
        Some(_) => with_agent_memories(week),
        None => week,
    };
    (week.into_iter())
        .filter(|event| event.session <= sessions.unwrap_or(SESSIONS))
        .filter(|event| {
            keep.as_ref()
                .is_none_or(|keep| keep.contains(event.key.as_str()))
        })
        .collect()
}

/// The week with one memory of the agent a session, written with the memory tool ahead of the session's end.
fn with_agent_memories(week: Vec<Event>) -> Vec<Event> {
    let mut with = Vec::with_capacity(week.len() + SESSIONS);
    for event in week {
        if event.act == Act::End {
            let session = event.session;
            with.push(Event {
                key: format!("s{session:02}-agent"),
                session,
                act: Act::Memory(format!(
                    "The build of the am{session:02} module needs the flag fl{session:02}."
                )),
            });
        }
        with.push(event);
    }
    with
}

fn asked_change() -> (Change, usize) {
    let change = std::env::var("WEEK_CHANGE").map_or(Change::Even, |name| Change::named(&name));
    let run = std::env::var("WEEK_RUN").map_or(0, |run| run.parse().unwrap());
    (change, run)
}

/// Plays the asked week once under the asked change and prints its end state, or writes it to `WEEK_OUT`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn plays_one_week() {
    if std::env::var_os("WEEK_CHANGE").is_none() || ran_in_a_child("plays_one_week") {
        return;
    }
    let (change, run) = asked_change();
    let week = asked_week();
    let started = Instant::now();
    let project = project_dir();
    let state = play(&week, change, run, project.path()).await;
    println!(
        "played {} events under {change:?}, variant {run}, in {:.1?}",
        week.len(),
        started.elapsed()
    );
    let text = serde_json::to_string_pretty(&state).unwrap();
    match std::env::var("WEEK_OUT") {
        Ok(out) => {
            let name = format!("{change:?}-{run}-alone.json").to_lowercase();
            std::fs::write(std::path::Path::new(&out).join(name), text).unwrap();
        }
        Err(_) => println!("{text}"),
    }
}

/// A part of an end state as lines, in the order its surface gives them.
fn lines_of(value: &Value) -> Vec<String> {
    match value {
        Value::Array(items) => (items.iter())
            .map(|item| {
                item.as_str()
                    .map_or_else(|| item.to_string(), str::to_owned)
            })
            .collect(),
        Value::Object(members) => (members.iter())
            .flat_map(|(name, member)| {
                let lines = lines_of(member).into_iter();
                lines.map(move |line| format!("{name}: {line}"))
            })
            .collect(),
        other => vec![other.to_string()],
    }
}

/// The parts of an end state that two plays of one week are compared by.
fn parts(state: &Value) -> Vec<(&'static str, Vec<String>)> {
    let firsts: serde_json::Map<String, Value> = (state["search"].as_object().unwrap().iter())
        .map(|(question, found)| (question.clone(), json!([found.get(0)])))
        .collect();
    vec![
        ("block.pi", lines_of(&state["blocks"]["pi"])),
        ("block.opencode", lines_of(&state["blocks"]["opencode"])),
        ("rows", lines_of(&state["rows"])),
        ("lineage", lines_of(&state["lineage"])),
        ("search.first", lines_of(&Value::Object(firsts))),
        ("search.five", lines_of(&state["search"])),
        ("notes", lines_of(&state["notes"])),
        ("waits", lines_of(&state["waits"])),
    ]
}

/// How a play relates to the reference in each part: `equal`, `equal as a set` where the same lines stand in
/// another order, or `different`, with the lines that one of the two holds alone.
fn relations(reference: &Value, other: &Value) -> Vec<(&'static str, &'static str, Vec<String>)> {
    let pairs = parts(reference).into_iter().zip(parts(other));
    pairs
        .map(|((name, was), (_, is))| {
            if was == is {
                return (name, "equal", Vec::new());
            }
            let sorted = |lines: &[String]| {
                let mut lines = lines.to_vec();
                lines.sort();
                lines
            };
            if sorted(&was) == sorted(&is) {
                let at = was.iter().zip(&is).position(|(was, is)| was != is).unwrap();
                let first = format!(
                    "first at line {}: the reference has {:?}, this play {:?}",
                    at + 1,
                    was[at],
                    is[at]
                );
                return (name, "equal as a set", vec![first]);
            }
            let mut detail = Vec::new();
            let mut rest = is.clone();
            for line in &was {
                match rest.iter().position(|other| other == line) {
                    Some(at) => drop(rest.remove(at)),
                    None => detail.push(format!("- {line}")),
                }
            }
            detail.extend(rest.into_iter().map(|line| format!("+ {line}")));
            (name, "different", detail)
        })
        .collect()
}

/// Plays the asked week at an even pace and again under the asked change, and prints how the two end states relate.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_same_week_played_twice() {
    if std::env::var_os("WEEK_CHANGE").is_none() || ran_in_a_child("the_same_week_played_twice") {
        return;
    }
    let (change, run) = asked_change();
    let week = asked_week();
    let project = project_dir();
    let started = Instant::now();
    let reference = play(&week, Change::Even, 0, project.path()).await;
    let even_took = started.elapsed();
    let started = Instant::now();
    let other = play(&week, change, run, project.path()).await;
    println!(
        "WEEK {change:?} {run}: {} events, the reference in {even_took:.1?}, this play in {:.1?}",
        week.len(),
        started.elapsed()
    );
    for (part, relation, detail) in relations(&reference, &other) {
        println!("RELATION {change:?} {run} {part}: {relation}");
        for line in detail.iter().take(60) {
            println!("    {line}");
        }
    }
    println!(
        "CALLS {change:?} {run}: the reference {}, this play {}",
        reference["calls"], other["calls"]
    );
    for line in other["trail"].as_array().unwrap() {
        println!("TRAIL {change:?} {run}: {line}");
    }
    if let Ok(out) = std::env::var("WEEK_OUT") {
        let write = |name: String, state: &Value| {
            let text = serde_json::to_string_pretty(state).unwrap();
            std::fs::write(std::path::Path::new(&out).join(name), text).unwrap();
        };
        write(
            format!("{change:?}-{run}-reference.json").to_lowercase(),
            &reference,
        );
        write(format!("{change:?}-{run}.json").to_lowercase(), &other);
    }
}

/// Whether the part `part` of the end state relates as `wanted` between an even play of `week` and one under
/// `change`; `any` stands for every part.
async fn shows(
    week: &[Event],
    (change, run): (Change, usize),
    (part, wanted): (&str, &str),
    project: &std::path::Path,
) -> bool {
    let reference = play(week, Change::Even, 0, project).await;
    let other = play(week, change, run, project).await;
    let relations = relations(&reference, &other);
    // `WEEK_LINE` names words that one of the lines the two plays do not share has to hold.
    let line = std::env::var("WEEK_LINE").ok();
    let mut of_part = (relations.iter()).filter(|(name, ..)| part == "any" || *name == part);
    of_part.any(|(_, relation, detail)| {
        let holds = |words: &String| detail.iter().any(|line| line.contains(words.as_str()));
        *relation == wanted && line.as_ref().is_none_or(holds)
    })
}

/// Cuts the asked week down, by delta debugging, to a list of events from which no single one can go while the part
/// `WEEK_PART` of the end state still relates as `WEEK_RELATION` (`different` where unset) between the even play and
/// the asked change. Prints the events that are left and what the two plays of them end with.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cuts_the_week_down() {
    if std::env::var_os("WEEK_PART").is_none() || ran_in_a_child("cuts_the_week_down") {
        return;
    }
    let asked = asked_change();
    let part = std::env::var("WEEK_PART").unwrap();
    let wanted = std::env::var("WEEK_RELATION").unwrap_or_else(|_| "different".to_owned());
    let looked_for = (part.as_str(), wanted.as_str());
    let project = project_dir();
    let mut week = asked_week();
    let started = Instant::now();
    let mut probes = 1;
    assert!(
        shows(&week, asked, looked_for, project.path()).await,
        "the asked week does not show {part} as {wanted} under {asked:?}"
    );
    let mut pieces = 2;
    while week.len() >= 2 {
        let size = week.len().div_ceil(pieces);
        let mut cut = false;
        for start in (0..week.len()).step_by(size) {
            let kept = |(at, _): &(usize, &Event)| *at < start || *at >= start + size;
            let candidate: Vec<Event> = (week.iter().enumerate())
                .filter(kept)
                .map(|(_, event)| event.clone())
                .collect();
            probes += 1;
            if !candidate.is_empty() && shows(&candidate, asked, looked_for, project.path()).await {
                week = candidate;
                pieces = (pieces - 1).max(2);
                cut = true;
                break;
            }
        }
        if !cut {
            if size == 1 {
                break;
            }
            pieces = (pieces * 2).min(week.len());
        }
    }
    println!(
        "CUT {asked:?} {part} {wanted}: {} events left behind {probes} probes in {:.0?}",
        week.len(),
        started.elapsed()
    );
    for event in &week {
        println!(
            "  {} session {:02} ({}): {:?}",
            event.key,
            event.session,
            harness_of(event.session),
            event.act
        );
    }
    let keys: Vec<&str> = week.iter().map(|event| event.key.as_str()).collect();
    println!("  WEEK_KEEP={}", keys.join(","));
    let reference = play(&week, Change::Even, 0, project.path()).await;
    let other = play(&week, asked.0, asked.1, project.path()).await;
    for (name, relation, detail) in relations(&reference, &other) {
        println!("  {name}: {relation}");
        for line in detail.iter().take(30) {
            println!("      {line}");
        }
    }
}

/// A week from a seed: `sessions` sessions, alternately Pi's and OpenCode's, of `turns` turns each. A turn states a
/// new rule, corrects a rule that still holds its first value (its own session's or an earlier one's), opens a plan,
/// ends an open plan, or asks for work; each session ends with a note of the agent.
fn generated_week(seed: u64, sessions: usize, turns: usize) -> Vec<Event> {
    let mut random = Lcg(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut week = Builder {
        events: Vec::new(),
        session: 0,
        in_session: 0,
        chats: 0,
    };
    let (mut rules, mut plans) = (0, 0);
    let (mut uncorrected, mut open): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
    let pick = |from: &mut Vec<usize>, random: &mut Lcg| {
        let at = usize::try_from(random.next()).unwrap() % from.len();
        from.remove(at)
    };
    for session in 1..=sessions {
        week.session = session;
        week.in_session = 0;
        for _ in 0..turns {
            match random.next() % 8 {
                0..=2 => {
                    rules += 1;
                    uncorrected.push(rules);
                    week.typed(rule_text(rules));
                }
                3 | 4 if !uncorrected.is_empty() => {
                    let rule = pick(&mut uncorrected, &mut random);
                    week.typed(correction_text(rule));
                }
                5 => {
                    plans += 1;
                    open.push(plans);
                    week.typed(plan_text(plans));
                }
                6 if !open.is_empty() => {
                    let plan = pick(&mut open, &mut random);
                    week.typed(ending_text(plan));
                }
                _ => week.chat(),
            }
        }
        week.push(Act::Note(format!(
            "Note of session {session:02}: check the list nt{session:02} before the next step."
        )));
        week.push(Act::End);
    }
    week.events
}

/// The parts in which the play of `week` under `change` does not relate to the even play as `allowed` says, each
/// with the lines that one of the two holds alone.
async fn broken(
    week: &[Event],
    (change, run): (Change, usize),
    allowed: impl Fn(&str, &str) -> bool,
    project: &std::path::Path,
) -> Vec<String> {
    let reference = play(week, Change::Even, 0, project).await;
    let other = play(week, change, run, project).await;
    (relations(&reference, &other).into_iter())
        .filter(|(part, relation, _)| !allowed(part, relation))
        .map(|(part, relation, detail)| {
            format!(
                "{change:?} {run}, {part}: {relation}\n    {}",
                detail.join("\n    ")
            )
        })
        .collect()
}

/// The relation that is cheap enough to stand as a test: a generated week ends in the same store, in every part that
/// a person and an agent are given, when its harnesses send every message twice, send the same text again under
/// another id, lose each tenth answer with the daemon and send again, meet a restart behind every session, or run
/// ten times faster. Each of these keeps the order in which the daemon reads what was said, one message at a time.
///
/// A model's answer that comes two events late keeps that order too, and lets the messages typed meanwhile gather
/// in one batch. The extraction of a batch stores the latest version of a fact alone, as its prompt asks, so the
/// store can lack the row of a value that the same batch corrects. That play is held to what the next session is
/// given: the block, the notes and what waits.
///
/// A daemon that stores a second copy of a rule sent twice, that loses a correction over a restart, or that leaves a
/// message waiting behind a lost answer ends such a play in another store, and fails here with the lines that differ.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_generated_week_ends_the_same_under_each_change_that_keeps_the_order_of_reading() {
    const NAME: &str =
        "a_generated_week_ends_the_same_under_each_change_that_keeps_the_order_of_reading";
    if ran_in_a_child(NAME) {
        return;
    }
    play_briskly();
    let project = project_dir();
    let changes = [
        (Change::Twice, 0),
        (Change::Twice, 3),
        (Change::Lost, 0),
        (Change::Restart, 2),
        (Change::Late, 0),
        (Change::Faster, 0),
    ];
    let mut failures = Vec::new();
    for seed in 1..=2 {
        let week = generated_week(seed, 4, 8);
        for change in changes {
            let given = |part: &str, relation: &str| {
                let is_given = part.starts_with("block") || matches!(part, "notes" | "waits");
                relation == "equal" || (change.0 == Change::Late && !is_given)
            };
            failures.extend(broken(&week, change, given, project.path()).await);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Two harnesses side by side change the order in which the person says things, so the rows of a read, which go by
/// that order, may stand in another one, and the ties of a search are not compared; nothing else may differ.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_generated_week_ends_with_the_same_lines_where_two_harnesses_run_side_by_side() {
    const NAME: &str =
        "a_generated_week_ends_with_the_same_lines_where_two_harnesses_run_side_by_side";
    if ran_in_a_child(NAME) {
        return;
    }
    play_briskly();
    let project = project_dir();
    let mut failures = Vec::new();
    for seed in 1..=2 {
        let week = generated_week(seed, 4, 8);
        let same_lines = |part: &str, relation: &str| {
            relation == "equal"
                || part.starts_with("search")
                || (relation == "equal as a set" && part == "rows")
        };
        let side_by_side = (Change::Interleave, usize::try_from(seed).unwrap());
        failures.extend(broken(&week, side_by_side, same_lines, project.path()).await);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn typed(key: &str, session: usize, text: String) -> Event {
    Event {
        key: key.to_owned(),
        session,
        act: Act::Typed(text),
    }
}

/// The relations below do not hold on the default branch at `b4b24a32a`. Each is the shortest week that shows it.
///
/// The user states a rule in an OpenCode session that ends before its model has read the message, corrects the rule
/// in a Pi session, and opens OpenCode again. The message waited in OpenCode's queue, which Pi's drain does not
/// read, so the daemon reads the rule behind its correction. The next session of either harness is then given the
/// old value as a standing rule beside its correction, where the even play gives the correction alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_rule_read_behind_its_correction_does_not_stand_again() {
    if ran_in_a_child("a_rule_read_behind_its_correction_does_not_stand_again") {
        return;
    }
    let project = project_dir();
    let week = [
        typed("stated", 10, rule_text(10)),
        typed("corrected", 11, correction_text(10)),
    ];
    let blocks = |part: &str, relation: &str| !part.starts_with("block") || relation == "equal";
    let failures = broken(&week, (Change::Held, 3), blocks, project.path()).await;
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The same for a plan: the user states a plan in a Pi session whose capture reaches the daemon two days late, and
/// says in an OpenCode session that the work is finished. The next session is then given the plan as work the user
/// left open.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_plan_read_behind_its_end_is_not_open_again() {
    if ran_in_a_child("a_plan_read_behind_its_end_is_not_open_again") {
        return;
    }
    let project = project_dir();
    let week = [
        typed("planned", 3, plan_text(2)),
        typed("ended", 6, ending_text(2)),
    ];
    let blocks = |part: &str, relation: &str| !part.starts_with("block") || relation == "equal";
    let failures = broken(&week, (Change::Held, 2), blocks, project.path()).await;
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The block lists the work the user left open "newest first". The user states three plans in three sessions, and
/// the capture of the first session reaches the daemon two days late: the next session is then given the plan that
/// was said first as the newest one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn open_work_is_listed_by_when_it_was_said() {
    if ran_in_a_child("open_work_is_listed_by_when_it_was_said") {
        return;
    }
    let project = project_dir();
    let week = [
        typed("first", 3, plan_text(2)),
        typed("second", 5, plan_text(3)),
        typed("third", 8, plan_text(4)),
    ];
    let blocks = |part: &str, relation: &str| !part.starts_with("block") || relation == "equal";
    let failures = broken(&week, (Change::Held, 2), blocks, project.path()).await;
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A data root that a killed process left, as the temporary directory of this one.
fn adopted(left: &std::path::Path) -> tempfile::TempDir {
    let own = tempfile::tempdir().unwrap();
    std::fs::remove_dir(own.path()).unwrap();
    std::fs::rename(left, own.path()).unwrap();
    own
}

/// Plays the asked week from its step `WEEK_PART_FROM` on, at an even pace, in this process: a daemon and its
/// harnesses that [`a_week_with_a_kill_behind_each_tenth_event`] starts and kills. It names its data root, each step
/// before it takes it and once it is done, and writes the end state to `WEEK_STATE`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn plays_a_part_of_a_week() {
    let Ok(from) = std::env::var("WEEK_PART_FROM") else {
        return;
    };
    let from: usize = from.parse().unwrap();
    let project = std::path::PathBuf::from(std::env::var("WEEK_PROJECT").unwrap());
    let left = std::env::var("WEEK_DATA").ok();
    let data = left.map(|left| adopted(std::path::Path::new(&left)));
    let week = asked_week();
    let mut play = Play::start_over(Change::Even, 0, &project, data).await;
    println!("DATA {}", play.daemon().data_home().display());
    for (at, step) in schedule(&week, Change::Even, 0)
        .iter()
        .enumerate()
        .skip(from)
    {
        println!("AT {at}");
        play.step(step).await;
        println!("DONE {at}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let state = play.end_state().await;
    let text = serde_json::to_string(&state).unwrap();
    std::fs::write(std::env::var("WEEK_STATE").unwrap(), text).unwrap();
    play.daemon.take().unwrap().shutdown().await;
    println!("END");
}

/// Plays the asked week with the process of the daemon and its harnesses killed behind each tenth event: a child of
/// this test plays the week, and is killed within 40 ms of taking each tenth step, before, while or after the daemon
/// handles it. The next child starts a daemon over the data root that the killed one left and sends the same event
/// again. Prints how the end state relates to the even play's. `WEEK_KILL` names the seed of the delays.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_week_with_a_kill_behind_each_tenth_event() {
    use std::io::BufRead as _;
    const NAME: &str = "a_week_with_a_kill_behind_each_tenth_event";
    let Ok(seed) = std::env::var("WEEK_KILL") else {
        return;
    };
    if ran_in_a_child(NAME) {
        return;
    }
    let seed: u64 = seed.parse().unwrap();
    // `WEEK_KILL_EVERY` kills behind each step of that number, in the place of each tenth.
    let every: usize = std::env::var("WEEK_KILL_EVERY").map_or(10, |every| every.parse().unwrap());
    let mut random = Lcg(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let project = project_dir();
    let week = asked_week();
    let reference = play(&week, Change::Even, 0, project.path()).await;
    let state_file = project.path().join("end-state.json");
    let (mut from, mut left, mut kills) = (0, None::<String>, Vec::new());
    'children: loop {
        // The next step that ends a stretch of `every`, past the one that is sent again.
        let kill_at = (from / every + 1) * every - 1;
        let kill_at = if kill_at == from {
            kill_at + every
        } else {
            kill_at
        };
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args(["--exact", "plays_a_part_of_a_week", "--nocapture"])
            .env("WEEK_PART_FROM", from.to_string())
            .env("WEEK_PROJECT", project.path())
            .env("WEEK_STATE", &state_file)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null());
        if let Some(left) = &left {
            child.env("WEEK_DATA", left);
        }
        let mut child = child.spawn().unwrap();
        let lines = std::io::BufReader::new(child.stdout.take().unwrap()).lines();
        for line in lines.map_while(Result::ok) {
            if let Some(data) = line.strip_prefix("DATA ") {
                left = Some(data.to_owned());
            } else if line == format!("AT {kill_at}") {
                let delay = random.next() % 40;
                std::thread::sleep(Duration::from_millis(delay));
                child.kill().unwrap();
                child.wait().unwrap();
                kills.push(format!("step {kill_at} after {delay} ms"));
                from = kill_at;
                continue 'children;
            } else if line == "END" {
                child.wait().unwrap();
                break 'children;
            }
        }
        let status = child.wait().unwrap();
        panic!("the child that played from step {from} ended {status} with no end state");
    }
    let other: Value = serde_json::from_slice(&std::fs::read(&state_file).unwrap()).unwrap();
    println!(
        "KILLS {seed}: {} of {} steps: {}",
        kills.len(),
        week.len(),
        kills.join("; ")
    );
    for (part, relation, detail) in relations(&reference, &other) {
        println!("RELATION Kill {seed} {part}: {relation}");
        for line in detail.iter().take(60) {
            println!("    {line}");
        }
    }
    println!(
        "CALLS Kill {seed}: the reference {}, the last child {}",
        reference["calls"], other["calls"]
    );
    for line in other["trail"].as_array().unwrap() {
        println!("TRAIL Kill {seed}: {line}");
    }
}

/// One session, no second harness and nothing late: the user states a rule, the provider fails the model's call
/// for that message once, and the user corrects the rule before the daemon offers the message again. The queue
/// reads the correction first, since the rule waits behind its failed call, and the next session is given the old
/// value beside its correction.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_rule_whose_reading_failed_once_does_not_stand_again() {
    if ran_in_a_child("a_rule_whose_reading_failed_once_does_not_stand_again") {
        return;
    }
    play_briskly();
    let project = project_dir();
    let week = [
        typed("stated", 1, rule_text(3)),
        typed("corrected", 1, correction_text(3)),
    ];
    let blocks = |part: &str, relation: &str| !part.starts_with("block") || relation == "equal";
    let failures = broken(&week, (Change::Failed, 0), blocks, project.path()).await;
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The same for a plan and its end in one session.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_plan_whose_reading_failed_once_is_not_open_again() {
    if ran_in_a_child("a_plan_whose_reading_failed_once_is_not_open_again") {
        return;
    }
    play_briskly();
    let project = project_dir();
    let week = [
        typed("planned", 1, plan_text(1)),
        typed("ended", 1, ending_text(1)),
    ];
    let blocks = |part: &str, relation: &str| !part.starts_with("block") || relation == "equal";
    let failures = broken(&week, (Change::Failed, 0), blocks, project.path()).await;
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The window that a person can fall into: the model's answer for the message that states a rule cannot be read
/// three times in a row, with the waits between the calls passed, so the message rests for six hours. The user
/// corrects the rule an hour later, and the daemon reads the correction at once. Seven hours on the rule is read, and
/// the next session is given the old value beside its correction. The hours are the daemon's test clock.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_rule_that_rests_behind_three_failed_calls_does_not_stand_again() {
    if ran_in_a_child("a_rule_that_rests_behind_three_failed_calls_does_not_stand_again") {
        return;
    }
    play_briskly();
    let project = project_dir();
    let (rule, correction) = (rule_text(3), correction_text(3));
    let week = [
        typed("stated", 1, rule.clone()),
        typed("corrected", 1, correction.clone()),
    ];
    let reference = play(&week, Change::Even, 0, project.path()).await;

    let mut play = Play::start(Change::Even, 0, project.path()).await;
    play.offer(1, &[("stated", rule.as_str())]).await;
    for failure in 1..=3 {
        let request = json!({"method": "memory.capture.next", "model": MODEL});
        let work = play.call(1, request).await;
        assert_eq!(work["state"], "work", "call {failure}: {work}");
        let request = json!({"method": "memory.capture.submit", "lease": work["lease"], "error": "model_failed"});
        let failed = play.call(1, request).await;
        println!("call {failure} failed, and the daemon answered {failed}");
        // Past the longest wait between two calls, 128 s.
        play.clock.step(129_000);
    }
    play.clock.step(HOUR_MS);
    play.offer(1, &[("corrected", correction.as_str())]).await;
    let read = play.drain(1).await;
    println!(
        "an hour on, the drain behind the correction ended {read:?}; the queue: {:?}",
        play.queue()
    );
    play.clock.step(7 * HOUR_MS);
    let other = play.end_state().await;
    play.daemon.take().unwrap().shutdown().await;

    let failures: Vec<String> = (relations(&reference, &other).into_iter())
        .filter(|(part, relation, _)| part.starts_with("block") && *relation != "equal")
        .map(|(part, relation, detail)| {
            format!("{part}: {relation}\n    {}", detail.join("\n    "))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// With the statement reading on (`memory.statement_reading` of the user's file, with its change reading), a rule
/// and its correction that the daemon reads in one batch both stand. The session's harness ends before its model has
/// read either message, and the next drain of that harness reads the two together. The extraction of the batch keeps
/// the correction alone, as its prompt asks; the reading of the first message, which sees that message alone, calls
/// its sentence a statement of the user, and it is stored as a memory of its own. With the reading off the same two
/// plays end equal.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_rule_and_its_correction_read_in_one_batch_end_as_one_by_one_with_the_reading_on() {
    const NAME: &str =
        "a_rule_and_its_correction_read_in_one_batch_end_as_one_by_one_with_the_reading_on";
    if ran_in_a_child_under(NAME, READING_TIER) {
        return;
    }
    play_briskly();
    let project = project_dir();
    let week = [
        typed("stated", 3, rule_text(3)),
        typed("corrected", 3, correction_text(3)),
    ];
    let blocks = |part: &str, relation: &str| !part.starts_with("block") || relation == "equal";
    let failures = broken(&week, (Change::Held, 5), blocks, project.path()).await;
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The relation that holds with the reading off holds with it on: a generated week ends the same under each change
/// that keeps the order of reading.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_generated_week_ends_the_same_with_the_reading_on() {
    if ran_in_a_child_under(
        "a_generated_week_ends_the_same_with_the_reading_on",
        READING_TIER,
    ) {
        return;
    }
    play_briskly();
    let project = project_dir();
    let changes = [
        (Change::Twice, 0),
        (Change::Twice, 3),
        (Change::Lost, 0),
        (Change::Restart, 2),
        (Change::Faster, 0),
    ];
    let week = generated_week(1, 4, 8);
    let mut failures = Vec::new();
    for change in changes {
        let equal = |_: &str, relation: &str| relation == "equal";
        failures.extend(broken(&week, change, equal, project.path()).await);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The agent's own memories, written with the memory tool through `kernel.commit`, beside what the user types: a
/// generated week with one of them a session ends the same where each commit is sent twice, lost with the daemon and
/// sent again, or met by a restart, and with the same lines in any order the person could have lived the week in.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_generated_week_with_memories_of_the_agent_ends_the_same() {
    if ran_in_a_child("a_generated_week_with_memories_of_the_agent_ends_the_same") {
        return;
    }
    play_briskly();
    let project = project_dir();
    let week = with_agent_memories(generated_week(1, 4, 8));
    let mut failures = Vec::new();
    for change in [(Change::Twice, 0), (Change::Lost, 0), (Change::Restart, 2)] {
        let equal = |_: &str, relation: &str| relation == "equal";
        failures.extend(broken(&week, change, equal, project.path()).await);
    }
    let same_lines = |part: &str, relation: &str| {
        relation == "equal"
            || part.starts_with("search")
            || (relation == "equal as a set" && (part == "rows" || part.starts_with("block")))
    };
    failures.extend(broken(&week, (Change::Shuffle, 0), same_lines, project.path()).await);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
