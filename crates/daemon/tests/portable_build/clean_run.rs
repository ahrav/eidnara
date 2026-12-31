//! The host's resumed task held against a clean run of itself, on a real build (outside seat h399, explore, fields): the
//! instruments of a measurement, each run by name, and one test of the prototype that they measure.
//!
//! A build system holds an incremental rebuild to one rule: what it makes is what a clean build makes. It keeps the rule
//! by recording each question a step asked together with its answer, a directory listing beside the files that the step
//! read, so that a file that appears later under the listing rebuilds the step. The example `resumed_task` saves the pair
//! that it read and its query, and at its second start it reads the pair again; it asks the query again only where the
//! pair reads `missing` or `outdated`. Each history here states a decision in a project of its own, stops the task at its
//! half-way line, plays its changes through the build's seeding mode and the operator's erase, and then runs three tasks
//! to their ends: the stopped one, started again; one that was begun and is started again with the prototype's option
//! `--listing`, which saves what its query named and asks the query again; and a clean one with a state file of its own.
//! One line a history says what each printed, and what a person who made the changes expects to stand.
//!
//! This build serves each record that its seeding writes as `inferred`, so no history here holds a record with no label:
//! the first half takes the first result, and a second start that finds again takes none.

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use portable_conformance::{BuildProvider, Memory, Provider as _, Statement, StoreState, Stored};
use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION, Client, DEADLINE_MS, FindBody, FindRequest,
    LIMIT, MemoryContent, ReadBody, ReadOutcome, ReadRequest, Reply,
};
use serde_json::{Value, json};

use super::resumed_task::{Task, ended, is_of_the_log};
use super::{BIN, Build, example};

const QUERY: &str = "kiln glaze";
const DECISION: &str = "fire each kiln glaze at the amber mark";
const INTERIM: &str = "fire each kiln glaze at the ochre mark";
const CORRECTION: &str = "fire each kiln glaze at the cobalt mark";
/// A correction that holds one of the query's two words.
const ONE_WORD: &str = "every glaze firing goes to the cobalt mark from now on";
/// A correction that holds neither of the query's words.
const NO_WORD: &str = "the cobalt mark is where each firing stops from now on";
/// A record on another subject that holds both of the query's words.
const UNRELATED: &str = "keep the kiln glaze buckets on the lower shelf";
const RATIONALE: &str = "the shelves warp beyond it";
/// A record on another subject that holds neither of the query's words (seat h447's worlds with `H447_AHEAD`).
const AHEAD: &str = "the drying racks stay by the north wall";

/// One change between the task's two starts.
#[derive(Clone, Copy)]
enum Act {
    /// A correction of the decision's record, which keeps its key.
    Correct(&'static str),
    /// A record of its own beside the decision's, on the decision's subject.
    Restate(&'static str),
    /// A record of its own on another subject.
    Other(&'static str),
    /// The retirement of the decision's record.
    Retire,
    /// An operator's erase of the decision's record.
    Erase,
}

/// The kinds of history, each with its name in the table.
const KINDS: &[(&str, &[Act])] = &[
    ("nothing changed", &[]),
    ("corrected, the key kept", &[Act::Correct(CORRECTION)]),
    (
        "corrected twice, the key kept",
        &[Act::Correct(INTERIM), Act::Correct(CORRECTION)],
    ),
    (
        "corrected under its key in words that hold one of the query's two",
        &[Act::Correct(ONE_WORD)],
    ),
    (
        "corrected under its key in words that hold none of the query's",
        &[Act::Correct(NO_WORD)],
    ),
    (
        "the correction is a record of its own beside the decision",
        &[Act::Restate(CORRECTION)],
    ),
    (
        "the correction is a record of its own, in words that hold one of the query's two",
        &[Act::Restate(ONE_WORD)],
    ),
    (
        "the correction is a record of its own, in words that hold none of the query's",
        &[Act::Restate(NO_WORD)],
    ),
    (
        "a record on another subject holds the query's words",
        &[Act::Other(UNRELATED)],
    ),
    (
        "corrected under its key, and a record on another subject holds the query's words",
        &[Act::Correct(CORRECTION), Act::Other(UNRELATED)],
    ),
    ("retired", &[Act::Retire]),
    (
        "retired, then the correction stated as a new record",
        &[Act::Retire, Act::Restate(CORRECTION)],
    ),
    (
        "the correction stated as a new record, then the decision retired",
        &[Act::Restate(CORRECTION), Act::Retire],
    ),
    (
        "retired, and a record on another subject holds the query's words",
        &[Act::Retire, Act::Other(UNRELATED)],
    ),
    ("erased", &[Act::Erase]),
    (
        "erased, then the correction stated as a new record",
        &[Act::Erase, Act::Restate(CORRECTION)],
    ),
];

/// What one start of a task left: its status, the record that it printed, and what it said beside its gateway's log.
struct Ended {
    code: i32,
    printed: Option<Value>,
    said: Vec<String>,
    /// How long the start that printed took, or the one that failed.
    millis: u128,
    /// The same in microseconds, 0 where the start was not timed so.
    micros: u128,
}

impl Ended {
    /// The summary that the task printed, or what it said where it printed none or, with seat h447's option, a result
    /// that holds no record.
    fn shows(&self) -> String {
        match (&self.printed, self.used()) {
            (_, Some(summary)) => summary.to_owned(),
            (Some(_), None) => format!("no record ({})", self.said.join("; ")),
            (None, None) => format!("no result ({})", self.said.join("; ")),
        }
    }

    /// The summary of the record that the task printed as the one it uses.
    fn used(&self) -> Option<&str> {
        (self.printed.as_ref()).and_then(|printed| printed["content"]["summary"].as_str())
    }

    fn told(&self) -> &str {
        (self.printed.as_ref())
            .and_then(|printed| printed["told"].as_str())
            .unwrap_or("-")
    }

    /// The pair and the label that the task printed.
    fn record(&self) -> Value {
        match &self.printed {
            Some(printed) => {
                json!([printed["key"], printed["revision"], printed["label"]])
            }
            None => Value::Null,
        }
    }

    /// The summaries of the records that the saved query names since the first half, as the prototype prints them:
    /// each of them, or those alone that it names ahead of the record that the task used.
    fn since(&self, ahead_alone: bool) -> Vec<String> {
        let since = (self.printed.as_ref()).and_then(|printed| printed["named_since"].as_array());
        (since.into_iter().flatten())
            .filter(|record| !ahead_alone || record["ahead"] == true)
            .map(|record| {
                record["content"]["summary"]
                    .as_str()
                    .expect("a summary")
                    .to_owned()
            })
            .collect()
    }
    /// How near each record that the saved query names since is to the task's record, in the hundredths that the
    /// prototype prints, in the order of [`Ended::since`].
    fn alike(&self) -> Vec<u64> {
        let since = (self.printed.as_ref()).and_then(|printed| printed["named_since"].as_array());
        (since.into_iter().flatten())
            .map(|record| record["alike"].as_u64().expect("hundredths"))
            .collect()
    }

    /// The summaries of the records that were made behind the saved pair, as seat h447's prototype prints them, the
    /// newest first.
    fn made(&self) -> Vec<String> {
        let made = (self.printed.as_ref()).and_then(|printed| printed["made_since"].as_array());
        (made.into_iter().flatten())
            .map(|record| {
                record["content"]["summary"]
                    .as_str()
                    .expect("a summary")
                    .to_owned()
            })
            .collect()
    }

    /// How near each record of [`Ended::made`] is to the task's record, in hundredths, in that order.
    fn made_alike(&self) -> Vec<u64> {
        let made = (self.printed.as_ref()).and_then(|printed| printed["made_since"].as_array());
        (made.into_iter().flatten())
            .map(|record| record["alike"].as_u64().expect("hundredths"))
            .collect()
    }

    /// Whether the prototype says that more was made since than it names.
    fn made_cut(&self) -> bool {
        (self.printed.as_ref()).is_some_and(|printed| printed["made_since_cut"] == true)
    }
}

/// The task's command line with the example's leading `options` ahead of its principal.
fn command_with(task: &Task, options: &[&str]) -> Command {
    let mut command = Command::new(task.program);
    command.args(options);
    if let Some(principal) = task.principal {
        command.args(["--principal", principal]);
    }
    command
        .args([task.state_file, task.directory])
        .args([task.query, BIN, "gateway"])
        .env_clear()
        .env("XDG_DATA_HOME", task.data_root);
    command
}

/// Starts the task again, or for the first time behind a first half that ended, to its end.
fn second_start(task: &Task, listing: bool) -> Ended {
    second_start_with(task, if listing { &["--listing"] } else { &[] })
}

/// [`second_start`] with the example's leading `options`.
fn second_start_with(task: &Task, options: &[&str]) -> Ended {
    let began = Instant::now();
    let (code, mut printed, mut said) = ended(command_with(task, options));
    let (millis, micros) = (began.elapsed().as_millis(), began.elapsed().as_micros());
    said.retain(|line| !is_of_the_log(line));
    assert!(printed.len() <= 1, "{printed:?}");
    Ended {
        code,
        printed: printed.pop(),
        said,
        millis,
        micros,
    }
}

/// Runs the first half of a task to its half-way line, where it is killed. Where the first half ends by itself, as it
/// does where its Find names no result, that end is the task's.
fn first_half(task: &Task, listing: bool) -> Result<(), Ended> {
    first_half_with(task, if listing { &["--listing"] } else { &[] })
}

/// [`first_half`] with the example's leading `options`.
fn first_half_with(task: &Task, options: &[&str]) -> Result<(), Ended> {
    let began = Instant::now();
    let mut child = command_with(task, options)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the task starts");
    let mut errors = BufReader::new(child.stderr.take().expect("standard error"));
    let mut said = Vec::new();
    let half_way = loop {
        let mut line = String::new();
        if errors.read_line(&mut line).expect("standard error reads") == 0 {
            break false;
        }
        if line.starts_with("resumed_task: half way;") {
            break true;
        }
        said.push(line.trim_end().to_owned());
    };
    if !half_way {
        let status = child.wait().expect("the task's status");
        said.retain(|line| !is_of_the_log(line));
        return Err(Ended {
            code: status.code().expect("an exit code"),
            printed: None,
            said,
            millis: began.elapsed().as_millis(),
            micros: 0,
        });
    }
    let input = child.stdin.as_mut().expect("standard input");
    input
        .write_all(&[b'\n'; 1 << 17])
        .expect("the task reads its input");
    child.kill().expect("the task takes the signal");
    child.wait().expect("the task's status");
    Ok(())
}

/// Runs a task from its start to the end of its second start.
fn clean_run(task: &Task) -> Ended {
    match first_half(task, false) {
        Ok(()) => second_start(task, false),
        Err(ended) => ended,
    }
}

/// States a memory of the project `name`.
fn put(provider: &mut BuildProvider, name: &str, summary: &str) -> Stored {
    put_with(provider, name, summary, RATIONALE)
}

/// States a memory of the project `name` with this rationale.
fn put_with(provider: &mut BuildProvider, name: &str, summary: &str, rationale: &str) -> Stored {
    let memory = Memory {
        content: MemoryContent {
            category: "DECISION".to_owned(),
            summary: summary.to_owned(),
            rationale: rationale.to_owned(),
        },
        writer: "assistant".to_owned(),
        lineage: "test".to_owned(),
        author: None,
        own: false,
    };
    let workspace = name.to_owned();
    let stored = provider.seed(&Statement::Put { workspace, memory });
    stored.expect("the memory is seeded").expect("a pair")
}

/// Plays `acts` on the decision's record `head` and returns the text that a person who made them expects to stand, the
/// last statement on the subject whose record was not taken out, and whether it stands in the decision's own record.
fn play(
    provider: &mut BuildProvider,
    name: &str,
    mut head: Stored,
    acts: &[Act],
) -> Option<(&'static str, bool)> {
    // Each statement on the subject, in the order of stating, with whether it stands in the decision's own record.
    let mut stated: Vec<(&'static str, bool)> = vec![(DECISION, true)];
    for act in acts {
        match *act {
            Act::Correct(summary) => {
                let correct = Statement::Correct {
                    key: head.key.clone(),
                    revision: head.revision,
                    summary: summary.to_owned(),
                    rationale: RATIONALE.to_owned(),
                };
                let corrected = provider.seed(&correct).expect("the memory is corrected");
                head = corrected.expect("a pair");
                stated.push((summary, true));
            }
            Act::Restate(summary) => {
                put(provider, name, summary);
                stated.push((summary, false));
            }
            Act::Other(summary) => {
                put(provider, name, summary);
            }
            Act::Retire | Act::Erase => {
                let Stored { key, revision } = head.clone();
                let gone = match act {
                    Act::Retire => Statement::Retire { key, revision },
                    _ => Statement::Erase { key, revision },
                };
                provider.seed(&gone).expect("the memory is taken out");
                stated.retain(|(_, of_the_decision)| !of_the_decision);
            }
        }
    }
    stated.last().copied()
}

/// A real build under a data root of its own, in which each history has a project of its own.
struct World {
    /// Ahead of the build, so that a history that fails stops its daemon while the data root still stands.
    provider: BuildProvider,
    build: Build,
    root: String,
    program: std::path::PathBuf,
    lines: Vec<String>,
    /// With `H447_AHEAD` set: a record on another subject, which holds no word of the query, is stated behind each
    /// decision and ahead of the first halves, so that the decision is not the newest record when the task stops.
    ahead: bool,
}

impl World {
    fn open() -> Self {
        let build = Build::new();
        let mut provider = build.provider();
        let root = provider.open(None).expect("the build starts").root;
        let program = example("resumed_task");
        Self {
            provider,
            build,
            root,
            program,
            lines: Vec::new(),
            ahead: std::env::var_os("H447_AHEAD").is_some(),
        }
    }

    /// States the project `name` and the decision in it, and returns the project's directory and the decision's pair.
    fn decided(&mut self, name: &str, has_repository: bool) -> (String, Stored) {
        let directory = format!("{}/{name}", self.root);
        let stated = Statement::Workspace {
            workspace: name.to_owned(),
            directory: Some(directory.clone()),
            existing_project: true,
            resolves: true,
            has_repository,
        };
        self.provider.seed(&stated).expect("the project is stated");
        let head = put(&mut self.provider, name, DECISION);
        if self.ahead {
            put(&mut self.provider, name, AHEAD);
        }
        (directory, head)
    }

    /// Plays one history in the project `name` and prints its line: the decision, the first halves of the task and of
    /// the task with the listing, `acts`, a restart of the daemon where `restarts`, and the three ends.
    fn history(
        &mut self,
        name: &str,
        named: &str,
        acts: &[Act],
        has_repository: bool,
        restarts: bool,
    ) {
        let (directory, head) = self.decided(name, has_repository);
        let data_root = self.build.data_root();
        let scratch = self.build.scratch.path().to_owned();
        let [state_file, listing_state, clean_state, mark_state] =
            ["state", "listing", "clean", "mark"]
                .map(|kind| scratch.join(format!("{name}.{kind}")));
        let task = Task {
            program: &self.program,
            principal: None,
            state_file: &state_file,
            directory: Path::new(&directory),
            query: QUERY,
            data_root: &data_root,
        };
        let listing = Task {
            state_file: &listing_state,
            ..task
        };
        // Seat h447's arm: a task of its own, begun and started again with the mark.
        let marking = Task {
            state_file: &mark_state,
            ..task
        };
        task.stopped_half_way();
        let begun = first_half(&listing, true);
        assert!(begun.is_ok(), "{name}: the first half with the listing");
        let begun = first_half_with(&marking, &["--since"]);
        assert!(begun.is_ok(), "{name}: the first half with the mark");
        let state_bytes = [&state_file, &listing_state, &mark_state]
            .map(|file| std::fs::metadata(file).expect("a state file").len());
        let stands = play(&mut self.provider, name, head, acts);
        if restarts {
            let restarted = self.provider.set_store(&StoreState::Restarted);
            restarted.expect("the daemon is restarted");
        }
        let resumed = second_start(&task, false);
        let marked = second_start_with(&marking, &["--since"]);
        let listed = second_start(&listing, true);
        let clean = clean_run(&Task {
            state_file: &clean_state,
            ..task
        });
        let expected = stands.map_or("no result".to_owned(), |(text, _)| text.to_owned());
        let stands_in = match stands {
            None => "no record",
            Some((_, true)) => "the decision's record",
            Some((_, false)) => "a record of its own",
        };
        // How many of the query's words the statement that stands holds.
        let words = stands.map(|(text, _)| {
            (QUERY.split_whitespace())
                .filter(|word| text.contains(word))
                .count()
        });
        let met = |ended: &Ended| match ended.used() {
            Some(summary) => summary == expected,
            None => expected == "no result",
        };
        let (since, since_ahead) = (listed.since(false), listed.since(true));
        // The prototype's result holds what the person expects, in its record or among those named since.
        let holds = met(&listed) || since.contains(&expected);
        let holds_ahead = met(&listed) || since_ahead.contains(&expected);
        // The same for the mark: in the task's record or among the records made since.
        let made = marked.made();
        let marked_holds = met(&marked) || made.contains(&expected);
        // The records that the mark names and that are not the statement a person expects to stand.
        let made_other = made.iter().filter(|text| **text != expected).count();
        let same = resumed.code == clean.code
            && resumed.record() == clean.record()
            && resumed.printed.as_ref().map(|it| &it["content"])
                == clean.printed.as_ref().map(|it| &it["content"]);
        let line = json!({
            "kind": named, "place": if has_repository { "checkout" } else { "folder" }, "restarted": restarts,
            "ahead_world": self.ahead,
            "expected": expected, "stands_in": stands_in, "words": words, "state_bytes": state_bytes,
            "resumed": {"code": resumed.code, "told": resumed.told(), "shows": resumed.shows(),
                "record": resumed.record(), "ms": resumed.millis, "meets": met(&resumed)},
            "listed": {"code": listed.code, "told": listed.told(), "shows": listed.shows(),
                "record": listed.record(), "ms": listed.millis, "meets": met(&listed),
                "since": since, "holds": holds, "since_ahead": since_ahead, "holds_ahead": holds_ahead,
                "alike": listed.alike(), "said": listed.said},
            "marked": {"code": marked.code, "told": marked.told(), "shows": marked.shows(),
                "record": marked.record(), "ms": marked.millis, "meets": met(&marked),
                "made": made, "holds": marked_holds, "made_other": made_other, "cut": marked.made_cut(),
                "alike": marked.made_alike(), "said": marked.said},
            "clean": {"code": clean.code, "shows": clean.shows(), "record": clean.record(),
                "ms": clean.millis, "meets": met(&clean)},
            "same": same,
        });
        println!("H447 {line}");
        self.lines.push(line.to_string());
    }

    /// Stops the daemon and, with `H447_RECORDS` or `H399_RECORDS` set, writes the lines to that file as well.
    fn close(mut self) {
        self.provider.stop().expect("the daemon stops");
        let records = std::env::var_os("H447_RECORDS").or_else(|| std::env::var_os("H399_RECORDS"));
        if let Some(records) = records {
            std::fs::write(records, self.lines.join("\n") + "\n").expect("the records are written");
        }
    }
}

/// Every kind of history in a checkout and in a folder with no repository, each with the daemon restarted behind its
/// changes and without.
#[test]
#[ignore = "a measurement of outside seat h399: run it by name"]
fn a_resumed_task_beside_a_clean_run_of_itself() {
    let mut world = World::open();
    for (kind, (named, acts)) in KINDS.iter().enumerate() {
        for has_repository in [true, false] {
            for restarts in [false, true] {
                let name = format!("k{kind}-{has_repository}-{restarts}");
                world.history(&name, named, acts, has_repository, restarts);
            }
        }
    }
    world.close();
}

/// The marks that the statements of a generated history name, one a step, so that no two of its texts are equal.
const MARKS: [&str; 3] = ["cobalt", "ochre", "umber"];

/// The acts that a generated history draws from, each by its name and the text of its step's mark. An erase is left
/// out: it reads as a retirement here, and it takes seconds.
fn drawn(act: usize, step: usize) -> (&'static str, Act) {
    let mark = MARKS[step];
    let text = |text: String| -> &'static str { Box::leak(text.into_boxed_str()) };
    let both = || text(format!("fire each kiln glaze at the {mark} mark"));
    let one = || {
        text(format!(
            "every glaze firing goes to the {mark} mark from now on"
        ))
    };
    let none = || {
        text(format!(
            "the {mark} mark is where each firing stops from now on"
        ))
    };
    match act {
        0 => ("corrected", Act::Correct(both())),
        1 => ("corrected in one of the query's words", Act::Correct(one())),
        2 => (
            "corrected in none of the query's words",
            Act::Correct(none()),
        ),
        3 => ("restated", Act::Restate(both())),
        4 => ("restated in one of the query's words", Act::Restate(one())),
        5 => (
            "restated in none of the query's words",
            Act::Restate(none()),
        ),
        6 => (
            "another subject",
            Act::Other(text(format!(
                "keep the kiln glaze buckets beside the {mark} shelf"
            ))),
        ),
        _ => ("retired", Act::Retire),
    }
}

/// How many acts [`drawn`] knows; the last is the retirement, behind which the decision's record takes no act.
const DRAWN: usize = 8;

/// Every history of one and of two acts, and `H399_THREES` (40 where unset) of three that a fixed sequence draws, in a
/// checkout and a folder by turns, each fourth with the daemon restarted.
#[test]
#[ignore = "a measurement of outside seat h399: run it by name"]
fn generated_histories_of_a_resumed_task_beside_a_clean_run() {
    let allowed = |acts: &[usize]| {
        let retired = acts.iter().position(|act| *act == DRAWN - 1);
        // Behind its retirement the decision's record is neither corrected nor retired again.
        retired.is_none_or(|at| acts[at + 1..].iter().all(|act| (3..=6).contains(act)))
    };
    let mut histories: Vec<Vec<usize>> = (0..DRAWN).map(|act| vec![act]).collect();
    for first in 0..DRAWN {
        histories.extend((0..DRAWN).map(|second| vec![first, second]));
    }
    let threes = std::env::var("H399_THREES").map_or(40, |count| count.parse().expect("a count"));
    // A linear congruential sequence with the constants of Knuth's MMIX, so that every run draws the same histories.
    let mut state = 399_u64;
    let mut draw = || {
        state =
            (state.wrapping_mul(6_364_136_223_846_793_005)).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).expect("31 bits") % DRAWN
    };
    let mut drawn_threes = 0;
    while drawn_threes < threes {
        let three = vec![draw(), draw(), draw()];
        if allowed(&three) && !histories.contains(&three) {
            histories.push(three);
            drawn_threes += 1;
        }
    }
    histories.retain(|acts| allowed(acts));
    let mut world = World::open();
    for (at, history) in histories.iter().enumerate() {
        let steps: Vec<(&str, Act)> = (history.iter().enumerate())
            .map(|(step, act)| drawn(*act, step))
            .collect();
        let named: Vec<&str> = steps.iter().map(|(named, _)| *named).collect();
        let acts: Vec<Act> = steps.iter().map(|(_, act)| *act).collect();
        world.history(
            &format!("g{at}"),
            &named.join(", then "),
            &acts,
            at % 2 == 0,
            at % 4 == 3,
        );
    }
    world.close();
}

/// What a second start costs with the listing and without, in a project that holds `H399_FILL` records (1,000 where
/// unset) beside the decision, none of which holds a word of the query: the two second starts by turns, `H399_TURNS`
/// times (20 where unset), and the same once a correction stands beside the decision as a record of its own.
#[test]
#[ignore = "a measurement of outside seat h399: run it by name"]
fn the_listing_s_cost_in_a_project_of_many_records() {
    let count = |name: &str, unset: usize| {
        std::env::var(name).map_or(unset, |count| count.parse().expect("a count"))
    };
    let (fill, turns) = (count("H399_FILL", 1_000), count("H399_TURNS", 20));
    let mut world = World::open();
    let (directory, _) = world.decided("many", true);
    let filled = Instant::now();
    for record in 0..fill {
        let summary = format!(
            "ledger entry {record} files the invoice under drawer {}",
            record % 97
        );
        put(&mut world.provider, "many", &summary);
    }
    let fill_millis = filled.elapsed().as_millis();
    let data_root = world.build.data_root();
    let scratch = world.build.scratch.path().to_owned();
    let [state_file, listing_state] =
        ["state", "listing"].map(|kind| scratch.join(format!("many.{kind}")));
    let program = world.program.clone();
    let task = Task {
        program: &program,
        principal: None,
        state_file: &state_file,
        directory: Path::new(&directory),
        query: QUERY,
        data_root: &data_root,
    };
    let listing = Task {
        state_file: &listing_state,
        ..task
    };
    task.stopped_half_way();
    assert!(
        first_half(&listing, true).is_ok(),
        "the first half with the listing"
    );
    let timed = |stage: &str| {
        let (mut plain, mut listed) = (Vec::new(), Vec::new());
        for _ in 0..turns {
            plain.push(second_start(&task, false).millis);
            listed.push(second_start(&listing, true).millis);
        }
        let line = json!({"cost": stage, "records": fill + 1, "fill_ms": fill_millis, "turns": turns,
            "plain_ms": plain, "listed_ms": listed});
        println!("H399 {line}");
        line.to_string()
    };
    let unchanged = timed("nothing changed");
    put(&mut world.provider, "many", CORRECTION);
    let beside = timed("the correction is a record of its own beside the decision");
    world.lines.extend([unchanged, beside]);
    world.close();
}

/// The memories and the questions of the repository's paraphrase set, read from the test that owns them: each question
/// with the index of the memory that answers it.
fn paraphrase_set() -> (Vec<String>, Vec<(String, usize)>) {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/e2e-tests/tests/fixture-production-search.test.ts");
    let text = std::fs::read_to_string(file).expect("the paraphrase set");
    // The entries of the array that `opens` declares, one a line, each without its comma.
    let entries = |opens: &str| -> Vec<&str> {
        let rest = &text[text.find(opens).expect("the array")..];
        let body = &rest[..rest.find("\n];").expect("the array's end")];
        (body.lines().skip(1))
            .map(|line| line.trim().trim_end_matches(','))
            .collect()
    };
    let memories = (entries("const MEMORIES").into_iter())
        .map(|entry| serde_json::from_str(entry).expect("a memory"))
        .collect();
    let questions = (entries("const QUESTIONS").into_iter())
        .map(|entry| serde_json::from_str(entry).expect("a question and its memory"))
        .collect();
    (memories, questions)
}

/// What the listing names where nothing was corrected: the repository's sixty memories of one web service and its 24
/// questions in other words. In a project that holds the first 12, 24, 36 or 48 memories, a task with the listing is begun
/// for each question whose memory is among them; the other memories are stated; and each task is started again. Every
/// record that a task names since is one that no correction made. With `H399_KEYWORDS` set, each task asks the two
/// longest words of its question's memory in the question's place, as a host that keeps a short query would.
#[test]
#[ignore = "a measurement of outside seat h399: run it by name"]
fn the_listing_on_the_repository_s_paraphrase_set() {
    let (memories, mut questions) = paraphrase_set();
    assert_eq!((memories.len(), questions.len()), (60, 24));
    if std::env::var_os("H399_KEYWORDS").is_some() {
        for (asks, answer) in &mut questions {
            let mut words: Vec<&str> = (memories[*answer].split(|c: char| !c.is_alphanumeric()))
                .filter(|word| word.len() >= 4)
                .collect();
            // The longest first, and of two of one length the one that stands first.
            words.sort_by_key(|word| std::cmp::Reverse(word.len()));
            words.dedup();
            *asks = words[..2].join(" ");
        }
    }
    let mut world = World::open();
    let program = world.program.clone();
    let data_root = world.build.data_root();
    let scratch = world.build.scratch.path().to_owned();
    for held in [12, 24, 36, 48] {
        let name = format!("p{held}");
        let directory = format!("{}/{name}", world.root);
        let stated = Statement::Workspace {
            workspace: name.clone(),
            directory: Some(directory.clone()),
            existing_project: true,
            resolves: true,
            has_repository: true,
        };
        world.provider.seed(&stated).expect("the project is stated");
        for memory in &memories[..held] {
            put_with(&mut world.provider, &name, memory, "");
        }
        let state_of = |question: usize| scratch.join(format!("{name}-q{question}.listing"));
        // The first half of a question's task with the listing, whose own end is returned, or its second start.
        let half = |question: usize, second: bool| -> Option<Ended> {
            let state_file = state_of(question);
            let task = Task {
                program: &program,
                principal: None,
                state_file: &state_file,
                directory: Path::new(&directory),
                query: &questions[question].0,
                data_root: &data_root,
            };
            match second {
                true => Some(second_start(&task, true)),
                false => first_half(&task, true).err(),
            }
        };
        // A question whose Find names no result among the memories that the project holds begins no task.
        let asked: Vec<usize> = (0..questions.len())
            .filter(|question| questions[*question].1 < held)
            .filter(|question| {
                let ended = half(*question, false).map(|ended| ended.said);
                if let Some(said) = &ended {
                    let asks = &questions[*question].0;
                    let line = json!({"paraphrase": asks, "held": held, "first_half_said": said});
                    println!("H399 {line}");
                }
                ended.is_none()
            })
            .collect();
        for memory in &memories[held..] {
            put_with(&mut world.provider, &name, memory, "");
        }
        for question in asked {
            let state_file = state_of(question);
            let saved = std::fs::read_to_string(&state_file).expect("the state file");
            let saved: Value = serde_json::from_str(&saved).expect("the state is JSON");
            let ended = half(question, true).expect("a second start");
            let (asks, answer) = &questions[question];
            let line = json!({
                "paraphrase": asks, "held": held, "added": memories.len() - held,
                "listing_keys": saved["named"].as_array().map(Vec::len), "state_bytes": state_file.metadata().expect("the state file").len(),
                "used_answers": ended.shows() == memories[*answer], "told": ended.told(), "code": ended.code,
                "named_since": ended.since(false).len(), "ahead": ended.since(true).len(), "ms": ended.millis,
                "alike": ended.alike(),
            });
            println!("H399 {line}");
            world.lines.push(line.to_string());
        }
    }
    world.close();
}

/// The prototype by itself: a task with the listing saves the keys that its query named beside its pair; started again
/// behind a statement that is a record of its own, it prints the record that it used, told `content`, and names the new
/// record since, ahead of its record and 77 hundredths alike (7 of the 9 words that either summary holds); behind a
/// correction under its key it prints the correction, told `changed`, and the new record stands behind it. A task that
/// asks its query again only behind `missing`, one that names a record that the first half's query named, one that
/// prints the newer record in the place of the one it used, and one that calls every record ahead each fail here.
#[test]
fn a_task_with_the_listing_names_the_record_that_was_stated_beside_the_one_it_used() {
    let mut world = World::open();
    let data_root = world.build.data_root();
    let scratch = world.build.scratch.path().to_owned();
    let program = world.program.clone();
    let (directory, head) = world.decided("beside", true);
    let unrelated = put(&mut world.provider, "beside", UNRELATED);
    let state_file = scratch.join("beside.listing");
    let task = Task {
        program: &program,
        principal: None,
        state_file: &state_file,
        directory: Path::new(&directory),
        query: QUERY,
        data_root: &data_root,
    };
    assert!(first_half(&task, true).is_ok());
    let saved = std::fs::read_to_string(&state_file).expect("the state file");
    let saved: Value = serde_json::from_str(&saved).expect("the state is JSON");
    // The newer record stands first, and the first half read it: each record here has a label.
    let state = json!({"source": "memory", "key": unrelated.key, "revision": 1, "query": QUERY,
        "named": [unrelated.key, head.key]});
    assert_eq!(saved, state);
    let record = |told: &str, key: &str, revision: u64, summary: &str| {
        json!({"told": told, "source": "memory", "key": key, "revision": revision, "label": "inferred",
            "content": {"category": "DECISION", "summary": summary, "rationale": RATIONALE}})
    };
    let ended = second_start(&task, true);
    let unchanged = record("content", &unrelated.key, 1, UNRELATED);
    assert_eq!((ended.code, ended.printed), (0, Some(unchanged.clone())));

    let restated = put(
        &mut world.provider,
        "beside",
        "keep the kiln glaze buckets on the upper shelf",
    );
    let ended = second_start(&task, true);
    let mut since = record(
        "content",
        &restated.key,
        1,
        "keep the kiln glaze buckets on the upper shelf",
    );
    since["ahead"] = true.into();
    since["alike"] = 77.into();
    let mut beside = unchanged;
    beside["named_since"] = json!([since]);
    assert_eq!((ended.code, ended.printed), (0, Some(beside)));
    let said = "resumed_task: the saved query names records that it did not name at the first half";
    assert_eq!(ended.said, [said]);

    let correct = Statement::Correct {
        key: unrelated.key.clone(),
        revision: unrelated.revision,
        summary: "keep the kiln glaze buckets in the dry store".to_owned(),
        rationale: RATIONALE.to_owned(),
    };
    (world.provider.seed(&correct)).expect("the memory is corrected");
    let ended = second_start(&task, true);
    let printed = ended.printed.expect("a result");
    assert_eq!(printed["told"], "changed");
    assert_eq!(
        printed["content"]["summary"],
        "keep the kiln glaze buckets in the dry store"
    );
    // The restated record stands behind the corrected one now, which is the newer of the two.
    assert_eq!(printed["named_since"][0]["key"], restated.key.as_str());
    assert_eq!(printed["named_since"][0]["ahead"], false);
    assert_eq!(printed["named_since"].as_array().map(Vec::len), Some(1));
    world.close();
}

/// A third road by which a correction is a record of its own (seat h386's): the decision is the project's, and the
/// correction is stated under a person's name, which keeps it for her alone and leaves the project's record as it is. In
/// a checkout and in a folder, the three tasks are run under her name, where version 2 reaches her record, and under
/// none, where nothing does.
#[test]
#[ignore = "a measurement of outside seat h399: run it by name"]
fn a_correction_kept_under_a_name_beside_the_project_s_decision() {
    let mut world = World::open();
    let program = world.program.clone();
    let data_root = world.build.data_root();
    let scratch = world.build.scratch.path().to_owned();
    for has_repository in [true, false] {
        for principal in [Some("alice"), None] {
            let name = format!("n-{has_repository}-{}", principal.is_some());
            let (directory, _) = world.decided(&name, has_repository);
            let [state_file, listing_state, clean_state] =
                ["state", "listing", "clean"].map(|kind| scratch.join(format!("{name}.{kind}")));
            let task = Task {
                program: &program,
                principal,
                state_file: &state_file,
                directory: Path::new(&directory),
                query: QUERY,
                data_root: &data_root,
            };
            let listing = Task {
                state_file: &listing_state,
                ..task
            };
            for (begun, with_listing) in [(&task, false), (&listing, true)] {
                let ended = first_half(begun, with_listing)
                    .err()
                    .map(|ended| ended.said);
                assert_eq!(ended, None, "{name}: a first half");
            }
            // Seat h447's arm: a task of its own with the mark.
            let mark_state = scratch.join(format!("{name}.mark"));
            let marking = Task {
                state_file: &mark_state,
                ..task
            };
            let begun = first_half_with(&marking, &["--since"]);
            assert!(begun.is_ok(), "{name}: the first half with the mark");
            let own = Memory {
                content: MemoryContent {
                    category: "DECISION".to_owned(),
                    summary: CORRECTION.to_owned(),
                    rationale: RATIONALE.to_owned(),
                },
                writer: "assistant".to_owned(),
                lineage: "test".to_owned(),
                author: Some("alice".to_owned()),
                own: true,
            };
            let workspace = name.clone();
            let stated = world.provider.seed(&Statement::Put {
                workspace,
                memory: own,
            });
            stated.expect("her correction is seeded");
            let resumed = second_start(&task, false);
            let listed = second_start(&listing, true);
            let marked = second_start_with(&marking, &["--since"]);
            let clean = clean_run(&Task {
                state_file: &clean_state,
                ..task
            });
            let line = json!({
                "road": "the correction is kept under a name beside the project's decision",
                "place": if has_repository { "checkout" } else { "folder" },
                "task_under": principal.unwrap_or("no name"),
                "resumed": {"code": resumed.code, "told": resumed.told(), "shows": resumed.shows()},
                "listed": {"code": listed.code, "told": listed.told(), "shows": listed.shows(),
                    "since": listed.since(false), "since_ahead": listed.since(true), "alike": listed.alike()},
                "marked": {"code": marked.code, "told": marked.told(), "shows": marked.shows(),
                    "made": marked.made(), "alike": marked.made_alike(), "cut": marked.made_cut()},
                "clean": {"code": clean.code, "shows": clean.shows()},
            });
            println!("H447 {line}");
            world.lines.push(line.to_string());
        }
    }
    world.close();
}

// The road by time (outside seat h447, explore, fields): a mark is a pair that the task holds, and the prototype's
// gateway names what was made behind it. The histories above run it as the arm `marked`; the instruments below are its
// own.

/// A memory of the project `name` that is kept for `person` alone.
fn put_own(provider: &mut BuildProvider, name: &str, person: &str, summary: &str) -> Stored {
    let memory = Memory {
        content: MemoryContent {
            category: "DECISION".to_owned(),
            summary: summary.to_owned(),
            rationale: RATIONALE.to_owned(),
        },
        writer: "assistant".to_owned(),
        lineage: "test".to_owned(),
        author: Some(person.to_owned()),
        own: true,
    };
    let workspace = name.to_owned();
    let stored = provider.seed(&Statement::Put { workspace, memory });
    stored.expect("the memory is seeded").expect("a pair")
}

/// The query of a Find that carries the mark `key` at `revision`, as the example sends it.
fn mark_query(key: &str, revision: u64) -> String {
    format!("\u{1e}since\u{1e}{revision}\u{1e}{key}")
}

/// A gateway of this build that is bound, under version 1 and no person's name, to the project at `directory`.
struct Bound {
    client: Client,
    handle: String,
}

impl Bound {
    fn to(data_root: &Path, directory: &str) -> Self {
        let mut gateway = Command::new(BIN);
        gateway
            .arg("gateway")
            .env_clear()
            .env("XDG_DATA_HOME", data_root);
        let mut client = Client::spawn(&mut gateway).expect("the gateway starts");
        let bind = BindRequest {
            request_id: String::new(),
            versions: vec![CONTRACT_VERSION],
            workspace: "h447".to_owned(),
            principal: "h447".to_owned(),
            host_session: "h447".to_owned(),
            sources: vec!["memory".to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: Some(directory.to_owned()),
            existing_project: true,
        };
        let BindReply::Answer(answer) =
            client.bind(bind, portable_conformance::REFERENCE_BIND_WAIT)
        else {
            panic!("the Bind got no answer");
        };
        let BindBody::Bound { handle, .. } = answer.body else {
            panic!("the Bind was refused");
        };
        Self { client, handle }
    }

    /// What a Find of `query` answers within `limit`: the pairs of its results in their order and the report of its
    /// source as JSON, and how many microseconds the call took.
    fn find(&mut self, query: &str, limit: u32) -> (Vec<(String, u64)>, Value, u128) {
        let find = FindRequest {
            request_id: String::new(),
            handle: self.handle.clone(),
            query: query.to_owned(),
            sources: vec!["memory".to_owned()],
            limit,
            deadline_ms: DEADLINE_MS.1,
            candidates: None,
        };
        let began = Instant::now();
        let reply = self.client.find(find);
        let micros = began.elapsed().as_micros();
        let Reply::Answer(answer) = reply else {
            panic!("the Find got no answer");
        };
        let FindBody::Found { results, sources } = answer.body else {
            panic!("the Find was refused");
        };
        let pairs = results.into_iter().map(|found| (found.key, found.revision));
        let report = serde_json::to_value(&sources[0]).expect("a report");
        (pairs.collect(), report, micros)
    }

    fn close(self) {
        let _ = self.client.close(Duration::from_secs(10));
    }
}

/// The prototype of the mark by itself. A task that is begun with `--since` saves, beside its pair, the pair of the
/// newest record that stood behind its own, though that record holds no word of its query. Started again, it names
/// nothing while nothing was made; nothing of a record that another project holds or that is kept for another person;
/// then a statement that is a record of its own and holds none of the query's words, 18 hundredths alike (3 of the 16
/// words that either summary holds), which neither a Read of the saved pair nor a Find of the saved query names; then,
/// the newest first, the mark's own record once it is corrected; and behind a correction under the task's key the
/// correction, told `changed`, which it does not name a second time. A mark that the binding may not see and a key
/// that was never written are answered alike, `unavailable` and no result, and so is the pair of a retired record. A
/// gateway that names what was made ahead of the mark, one that names a hidden record, one that tells a hidden mark
/// from an unwritten one and a task that names its own record twice each fail here.
#[test]
fn a_task_with_a_mark_names_what_was_made_behind_it_whatever_its_words() {
    let mut world = World::open();
    let data_root = world.build.data_root();
    let scratch = world.build.scratch.path().to_owned();
    let program = world.program.clone();
    let (directory, head) = world.decided("marked", true);
    let older = put(&mut world.provider, "marked", AHEAD);
    let state_file = scratch.join("marked.mark");
    let task = Task {
        program: &program,
        principal: None,
        state_file: &state_file,
        directory: Path::new(&directory),
        query: QUERY,
        data_root: &data_root,
    };
    assert!(first_half_with(&task, &["--since"]).is_ok());
    let saved = std::fs::read_to_string(&state_file).expect("the state file");
    let saved: Value = serde_json::from_str(&saved).expect("the state is JSON");
    let state = json!({"source": "memory", "key": head.key, "revision": 1, "query": QUERY,
        "mark": {"key": older.key, "revision": 1}});
    assert_eq!(saved, state);
    let record = |told: &str, key: &str, revision: u64, summary: &str| {
        json!({"told": told, "source": "memory", "key": key, "revision": revision, "label": "inferred",
            "content": {"category": "DECISION", "summary": summary, "rationale": RATIONALE}})
    };
    let unchanged = record("content", &head.key, 1, DECISION);
    let ended = second_start_with(&task, &["--since"]);
    assert_eq!((ended.code, ended.printed), (0, Some(unchanged.clone())));
    assert_eq!(ended.said, Vec::<String>::new());

    world.decided("elsewhere", true);
    let hidden = put_own(
        &mut world.provider,
        "marked",
        "bob",
        "bob alone fires at the umber mark",
    );
    let ended = second_start_with(&task, &["--since"]);
    assert_eq!((ended.code, ended.printed), (0, Some(unchanged.clone())));

    let restated = put(&mut world.provider, "marked", NO_WORD);
    let ended = second_start_with(&task, &["--since"]);
    let mut made = record("content", &restated.key, 1, NO_WORD);
    made["alike"] = 18.into();
    let mut beside = unchanged.clone();
    beside["made_since"] = json!([made.clone()]);
    assert_eq!((ended.code, ended.printed), (0, Some(beside)));
    let said = "resumed_task: records were made behind the saved mark";
    assert_eq!(ended.said, [said]);
    // The road by name and the road by words name none of it.
    let plain = second_start(&task, false);
    assert_eq!((plain.code, plain.printed), (0, Some(unchanged.clone())));
    let mut bound = Bound::to(&data_root, &directory);
    let (by_words, report, _) = bound.find(QUERY, LIMIT.1);
    assert_eq!(by_words, [(head.key.clone(), 1)]);
    let complete = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    assert_eq!(report, complete);
    // A mark that the binding may not see, and one that was never written.
    let unavailable = json!({"source": "memory", "outcome": "unavailable"});
    for key in [hidden.key.as_str(), "never-written"] {
        let (named, report, _) = bound.find(&mark_query(key, 1), LIMIT.1);
        assert_eq!((named, &report), (vec![], &unavailable), "{key}");
    }
    // The decision's pair as a mark names the two records of the project that were made behind it, the newest first.
    let (named, report, _) = bound.find(&mark_query(&head.key, 1), LIMIT.1);
    assert_eq!(named, [(restated.key.clone(), 1), (older.key.clone(), 1)]);
    assert_eq!(report, complete);
    bound.close();

    let correct = |key: &str, revision: u64, summary: &str| Statement::Correct {
        key: key.to_owned(),
        revision,
        summary: summary.to_owned(),
        rationale: RATIONALE.to_owned(),
    };
    let moved = "the drying racks stay by the south wall";
    let corrected = world.provider.seed(&correct(&older.key, 1, moved));
    corrected.expect("the mark's record is corrected");
    let ended = second_start_with(&task, &["--since"]);
    let printed = ended.printed.expect("a result");
    let texts = |printed: &Value| -> Vec<String> {
        let made = printed["made_since"]
            .as_array()
            .expect("records made since");
        let text = |record: &Value| record["content"]["summary"].as_str().map(str::to_owned);
        made.iter()
            .map(|record| text(record).expect("a summary"))
            .collect()
    };
    assert_eq!(texts(&printed), [moved, NO_WORD]);
    assert_eq!(printed["made_since"][0]["key"], older.key.as_str());
    assert_eq!(printed["made_since"][0]["revision"], 2);

    let corrected = world.provider.seed(&correct(&head.key, 1, CORRECTION));
    corrected.expect("the decision is corrected");
    let ended = second_start_with(&task, &["--since"]);
    let printed = ended.printed.expect("a result");
    assert_eq!(printed["told"], "changed");
    assert_eq!(printed["content"]["summary"], CORRECTION);
    assert_eq!(texts(&printed), [moved, NO_WORD]);

    // The decision is retired: its pair reads `missing` and is no mark, and the saved mark still names what was made.
    let retire = Statement::Retire {
        key: head.key.clone(),
        revision: 2,
    };
    world
        .provider
        .seed(&retire)
        .expect("the decision is retired");
    // The tip's task has no result then; the task with the mark prints what was made since, and no record.
    let plain = second_start(&task, false);
    assert_eq!((plain.code, plain.printed), (1, None));
    let ended = second_start_with(&task, &["--since"]);
    let printed = ended.printed.expect("a result");
    assert_eq!((ended.code, &printed["told"]), (0, &json!("missing")));
    assert_eq!((printed.get("key"), printed.get("content")), (None, None));
    assert_eq!(texts(&printed), [moved, NO_WORD]);
    let mut bound = Bound::to(&data_root, &directory);
    let (named, report, _) = bound.find(&mark_query(&head.key, 1), LIMIT.1);
    assert_eq!((named, &report), (vec![], &unavailable));
    let (named, report, _) = bound.find(&mark_query(&older.key, 1), LIMIT.1);
    assert_eq!(named, [(older.key.clone(), 2), (restated.key.clone(), 1)]);
    assert_eq!(report, complete);
    bound.close();
    world.close();
}

/// What a second start costs by each road as the project grows and as more is made since. The project holds
/// `H447_FILL` records (1,000 where unset) beside the decision, none of which holds a word of the query; the three tasks
/// are begun (the tip's, the one with the listing, the one with the mark); and for each count of `H447_SINCE` (`0,1,10,100`
/// where unset) that many records on other subjects stand behind the first halves. At each count the four second
/// starts run by turns, `H447_TURNS` times (20 where unset): the tip's task twice, which gives the spread of the same
/// arm against itself, the listing and the mark. Then, on one gateway that is bound once, a Find of the saved query and
/// a Find of the mark are asked by turns, each call timed alone and the saved query's twice, and behind them a Find of
/// two words that each record made since holds and no other record does.
#[test]
#[ignore = "a measurement of outside seat h447: run it by name"]
fn the_mark_s_cost_by_project_size_and_by_records_since() {
    let count = |name: &str, unset: usize| {
        std::env::var(name).map_or(unset, |count| count.parse().expect("a count"))
    };
    let (fill, turns) = (count("H447_FILL", 1_000), count("H447_TURNS", 20));
    let since = std::env::var("H447_SINCE").unwrap_or_else(|_| "0,1,10,100".to_owned());
    let since: Vec<usize> = (since.split(','))
        .map(|count| count.parse().expect("a count"))
        .collect();
    let mut world = World::open();
    let (directory, head) = world.decided("many", true);
    let filled = Instant::now();
    for record in 0..fill {
        let summary = format!(
            "ledger entry {record} files the invoice under drawer {}",
            record % 97
        );
        put(&mut world.provider, "many", &summary);
    }
    let fill_millis = filled.elapsed().as_millis();
    let data_root = world.build.data_root();
    let scratch = world.build.scratch.path().to_owned();
    let [state_file, listing_state, mark_state] =
        ["state", "listing", "mark"].map(|kind| scratch.join(format!("many.{kind}")));
    let program = world.program.clone();
    let task = Task {
        program: &program,
        principal: None,
        state_file: &state_file,
        directory: Path::new(&directory),
        query: QUERY,
        data_root: &data_root,
    };
    let listing = Task {
        state_file: &listing_state,
        ..task
    };
    let marking = Task {
        state_file: &mark_state,
        ..task
    };
    task.stopped_half_way();
    assert!(
        first_half(&listing, true).is_ok(),
        "the listing's first half"
    );
    let begun = Instant::now();
    assert!(
        first_half_with(&marking, &["--since"]).is_ok(),
        "the mark's first half"
    );
    let mark_first_half_ms = begun.elapsed().as_millis();
    let saved = std::fs::read_to_string(&mark_state).expect("the state file");
    let saved: Value = serde_json::from_str(&saved).expect("the state is JSON");
    let mark = mark_query(
        saved["mark"]["key"].as_str().unwrap_or(&head.key),
        saved["mark"]["revision"].as_u64().unwrap_or(head.revision),
    );
    let mut written = 0;
    for stage in since {
        while written < stage {
            let summary = format!(
                "shelf tag {written} names the batch on rack {}",
                written % 13
            );
            put(&mut world.provider, "many", &summary);
            written += 1;
        }
        let (mut plain, mut again, mut listed, mut marked) = (vec![], vec![], vec![], vec![]);
        let mut named = (0, false);
        for _ in 0..turns {
            plain.push(second_start(&task, false).micros);
            again.push(second_start(&task, false).micros);
            listed.push(second_start(&listing, true).micros);
            let ended = second_start_with(&marking, &["--since"]);
            named = (ended.made().len(), ended.made_cut());
            marked.push(ended.micros);
        }
        let mut bound = Bound::to(&data_root, &directory);
        let (mut words, mut words_again, mut by_mark) = (vec![], vec![], vec![]);
        // A Find of two words that every record made since holds and no other record does, which names the same
        // records as the mark does, were the words known.
        let mut since_words = vec![];
        let mut results = (0, 0, 0);
        for _ in 0..turns {
            let (found, _, micros) = bound.find(QUERY, LIMIT.1);
            words.push(micros);
            words_again.push(bound.find(QUERY, LIMIT.1).2);
            let (made, _, micros) = bound.find(&mark, LIMIT.1);
            by_mark.push(micros);
            let (same, _, micros) = bound.find("shelf tag", LIMIT.1);
            since_words.push(micros);
            results = (found.len(), made.len(), same.len());
        }
        bound.close();
        let line = json!({"cost": "by size and since", "records": fill + 1, "fill_ms": fill_millis,
            "since": stage, "turns": turns, "mark_first_half_ms": mark_first_half_ms,
            "plain_us": plain, "plain_again_us": again, "listed_us": listed, "marked_us": marked,
            "marked_made": named.0, "marked_cut": named.1,
            "find_words_us": words, "find_words_again_us": words_again, "find_mark_us": by_mark,
            "find_since_words_us": since_words, "find_words_results": results.0,
            "find_mark_results": results.1, "find_since_words_results": results.2});
        println!("H447 {line}");
        world.lines.push(line.to_string());
    }
    world.close();
}

impl Bound {
    /// How many microseconds a Read of the pair took, and whether it answered content.
    fn read(&mut self, key: &str, revision: u64) -> (bool, u128) {
        let read = ReadRequest {
            request_id: String::new(),
            handle: self.handle.clone(),
            source: "memory".to_owned(),
            key: key.to_owned(),
            revision,
            deadline_ms: DEADLINE_MS.1,
        };
        let began = Instant::now();
        let reply = self.client.read(read);
        let micros = began.elapsed().as_micros();
        let Reply::Answer(answer) = reply else {
            panic!("the Read got no answer");
        };
        let ReadBody::Answered(outcome) = answer.body else {
            panic!("the Read was refused");
        };
        (matches!(outcome, ReadOutcome::Content { .. }), micros)
    }
}

/// Where the time of a Find of a mark goes in a project of `H447_FILL` records (1,000 where unset) beside the decision:
/// on one gateway that is bound once, `H447_TURNS` times (20 where unset) by turns, a Read of the decision's pair, the
/// oldest record; a Read of the newest record's pair; a Find of the newest record's pair as a mark, behind which no
/// record was made; and a Find of the query, which names the decision. With `H447_WAIT_MS`, the Find of the mark is
/// asked that many times once more behind a wait of so many milliseconds: the daemon makes rows of its own behind a
/// fill (observations of the memory domain, 452 of them within 20 s of 4,000 records in one run), which a page that
/// read the surface down to the mark served and paid for, and which a page that walks the decisions passes by.
#[test]
#[ignore = "a measurement of outside seat h447: run it by name"]
fn the_parts_of_a_find_of_a_mark_by_project_size() {
    let count = |name: &str, unset: usize| {
        std::env::var(name).map_or(unset, |count| count.parse().expect("a count"))
    };
    let (fill, turns) = (count("H447_FILL", 1_000), count("H447_TURNS", 20));
    let mut world = World::open();
    let (directory, head) = world.decided("parts", true);
    let mut newest = head.clone();
    for record in 0..fill {
        let summary = format!(
            "ledger entry {record} files the invoice under drawer {}",
            record % 97
        );
        newest = put(&mut world.provider, "parts", &summary);
    }
    let data_root = world.build.data_root();
    let mut bound = Bound::to(&data_root, &directory);
    let (mut oldest_read, mut newest_read, mut by_mark, mut by_words) =
        (vec![], vec![], vec![], vec![]);
    for _ in 0..turns {
        oldest_read.push(bound.read(&head.key, head.revision).1);
        newest_read.push(bound.read(&newest.key, newest.revision).1);
        by_mark.push(
            bound
                .find(&mark_query(&newest.key, newest.revision), LIMIT.1)
                .2,
        );
        by_words.push(bound.find(QUERY, LIMIT.1).2);
    }
    let mut later = vec![];
    if let Ok(wait) = std::env::var("H447_WAIT_MS") {
        std::thread::sleep(Duration::from_millis(wait.parse().expect("milliseconds")));
        for _ in 0..turns {
            let mark = mark_query(&newest.key, newest.revision);
            later.push(bound.find(&mark, LIMIT.1).2);
        }
    }
    bound.close();
    let line = json!({"parts": "of a Find of a mark", "records": fill + 1, "turns": turns,
        "read_oldest_us": oldest_read, "read_newest_us": newest_read, "find_mark_us": by_mark,
        "find_mark_later_us": later, "find_words_us": by_words});
    println!("H447 {line}");
    world.lines.push(line.to_string());
    world.close();
}

/// Replaces each key that `value` holds under a member `key` by its place in the order in which the keys first stand
/// in `seen`, since two stores give one record two keys.
fn without_keys(value: &mut Value, seen: &mut Vec<String>) {
    match value {
        Value::Object(members) => {
            for (name, member) in members.iter_mut() {
                if name == "key"
                    && let Value::String(key) = member
                {
                    *member = json!(format!("key {}", place_of(key, seen)));
                } else {
                    without_keys(member, seen);
                }
            }
        }
        Value::Array(entries) => {
            for entry in entries {
                without_keys(entry, seen);
            }
        }
        _ => {}
    }
}

/// The place of `key` in `seen`, at whose end a key that is new to it stands.
fn place_of(key: &str, seen: &mut Vec<String>) -> usize {
    let place = seen.iter().position(|known| known == key);
    place.unwrap_or_else(|| {
        seen.push(key.to_owned());
        seen.len() - 1
    })
}

/// Two stores take one history as the task's binding sees it: a decision, a record on another subject, the first half
/// of a task with a mark, then a record that holds the query's words, a correction of the decision under its key, and
/// a statement in none of the query's words. The second store also takes, ahead of the first half and behind each
/// act, a record of another project and a record that is kept for another person, neither of which the binding may
/// see. The state that the first half saved, the status, the result and the lines of the second start, and a Find of
/// the decision's first pair as a mark (each result's place and revision, and the source's report) are the same in
/// both stores, each key replaced by its place. A page that served a hidden record, counted one against its limit,
/// took one for the newest record at the first half or ended at one fails here.
#[test]
fn twin_stores_that_differ_in_hidden_records_answer_a_mark_alike() {
    let play = |hidden: bool| {
        let mut world = World::open();
        let data_root = world.build.data_root();
        let scratch = world.build.scratch.path().to_owned();
        let program = world.program.clone();
        let (directory, head) = world.decided("twin", true);
        if hidden {
            world.decided("other", true);
        }
        let mut notes = 0;
        let mut beside = |world: &mut World| {
            if hidden {
                notes += 1;
                let (other, own) = (
                    format!("the other project keeps note {notes}"),
                    format!("bob alone keeps note {notes}"),
                );
                put(&mut world.provider, "other", &other);
                put_own(&mut world.provider, "twin", "bob", &own);
            }
        };
        put(&mut world.provider, "twin", AHEAD);
        beside(&mut world);
        let state_file = scratch.join("twin.mark");
        let task = Task {
            program: &program,
            principal: None,
            state_file: &state_file,
            directory: Path::new(&directory),
            query: QUERY,
            data_root: &data_root,
        };
        assert!(first_half_with(&task, &["--since"]).is_ok());
        let saved = std::fs::read_to_string(&state_file).expect("the state file");
        let mut saved: Value = serde_json::from_str(&saved).expect("the state is JSON");
        beside(&mut world);
        put(&mut world.provider, "twin", UNRELATED);
        beside(&mut world);
        let correct = Statement::Correct {
            key: head.key.clone(),
            revision: head.revision,
            summary: CORRECTION.to_owned(),
            rationale: RATIONALE.to_owned(),
        };
        (world.provider.seed(&correct)).expect("the decision is corrected");
        beside(&mut world);
        put(&mut world.provider, "twin", NO_WORD);
        beside(&mut world);
        let ended = second_start_with(&task, &["--since"]);
        let made = ended.made();
        let mut printed = ended.printed.expect("a result");
        let mut bound = Bound::to(&data_root, &directory);
        let (named, report, _) = bound.find(&mark_query(&head.key, 1), LIMIT.1);
        bound.close();
        world.close();
        let mut seen = Vec::new();
        without_keys(&mut saved, &mut seen);
        without_keys(&mut printed, &mut seen);
        let named: Vec<(usize, u64)> = (named.iter())
            .map(|(key, revision)| (place_of(key, &mut seen), *revision))
            .collect();
        (saved, ended.code, printed, ended.said, made, named, report)
    };
    let (plain, twin) = (play(false), play(true));
    assert_eq!(plain, twin);
    // The history is one in which the mark has something to name: the two records made since, the newest first, beside
    // the correction that the task uses; and the decision's first pair names four, its own correction among them.
    let (saved, code, printed, _, made, named, report) = plain;
    assert_eq!(saved["mark"], json!({"key": "key 1", "revision": 1}));
    assert_eq!((code, &printed["told"]), (0, &json!("changed")));
    assert_eq!(made, [NO_WORD, UNRELATED]);
    assert_eq!(named, [(2, 1), (0, 2), (3, 1), (1, 1)]);
    let complete = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    assert_eq!(report, complete);
}

/// A record of a generated history as the model holds it: its key, each of its revisions beside the place of the act
/// that made it, and whether it was retired.
struct Modelled {
    key: String,
    revisions: Vec<(u64, usize)>,
    retired: bool,
}

/// What a Find of a mark names, held against a model of the history in forty generated histories, each in a project
/// of its own in one store. A history is 6 to 11 acts that a fixed sequence draws: a record of the project, a record
/// kept for another person, a correction of a record that stands, or a retirement of one. Then every pair that the
/// history ever gave, the superseded ones among them, is asked as a mark. The model says: the pair of a retired
/// record names nothing and its source answers `unavailable`; any other pair names each record that stands whose
/// newest revision an act behind the pair's made, by its key and that revision, the newest first, and its source
/// answers `complete`. A page that ended at the wrong commit for a superseded revision, that named a retired record,
/// a record kept for another person or a record of another project, that missed a correction or that gave another
/// order fails here.
#[test]
fn a_mark_names_what_a_model_of_its_history_names() {
    let mut world = World::open();
    let data_root = world.build.data_root();
    // A linear congruential sequence with the constants of Knuth's MMIX, so that every run draws the same histories.
    let mut state = 447_u64;
    let mut draw = |below: usize| {
        state =
            (state.wrapping_mul(6_364_136_223_846_793_005)).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).expect("31 bits") % below
    };
    let complete = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    let unavailable = json!({"source": "memory", "outcome": "unavailable"});
    let (mut marks, mut named_in_all, mut retired_marks, mut superseded_marks) = (0, 0, 0, 0);
    for history in 0..40 {
        let name = format!("m{history}");
        let directory = format!("{}/{name}", world.root);
        let stated = Statement::Workspace {
            workspace: name.clone(),
            directory: Some(directory.clone()),
            existing_project: true,
            resolves: true,
            has_repository: history % 2 == 0,
        };
        world.provider.seed(&stated).expect("the project is stated");
        let mut records: Vec<Modelled> = Vec::new();
        for act in 0..6 + draw(6) {
            let standing: Vec<usize> = (0..records.len())
                .filter(|at| !records[*at].retired)
                .collect();
            let chosen = standing.get(draw(standing.len().max(1))).copied();
            match (draw(7), chosen) {
                (0..=2, _) | (_, None) => {
                    let summary = format!("history {history} states note {act}");
                    let stored = put(&mut world.provider, &name, &summary);
                    records.push(Modelled {
                        key: stored.key,
                        revisions: vec![(stored.revision, act)],
                        retired: false,
                    });
                }
                (3, _) => {
                    let summary = format!("history {history} keeps note {act} for bob");
                    put_own(&mut world.provider, &name, "bob", &summary);
                }
                (4 | 5, Some(at)) => {
                    let record = &mut records[at];
                    let (revision, _) = *record.revisions.last().expect("a revision");
                    let correct = Statement::Correct {
                        key: record.key.clone(),
                        revision,
                        summary: format!("history {history} corrects a note at {act}"),
                        rationale: RATIONALE.to_owned(),
                    };
                    let corrected = world.provider.seed(&correct).expect("a correction");
                    let corrected = corrected.expect("a pair");
                    assert_eq!(corrected.key, record.key, "a correction keeps its key");
                    record.revisions.push((corrected.revision, act));
                }
                (_, Some(at)) => {
                    let record = &mut records[at];
                    let (revision, _) = *record.revisions.last().expect("a revision");
                    let key = record.key.clone();
                    let retire = Statement::Retire { key, revision };
                    world.provider.seed(&retire).expect("a retirement");
                    record.retired = true;
                }
            }
        }
        let newest = |record: &Modelled| *record.revisions.last().expect("a revision");
        let mut bound = Bound::to(&data_root, &directory);
        for record in &records {
            for (revision, made) in &record.revisions {
                let mut behind: Vec<&Modelled> = (records.iter())
                    .filter(|other| !record.retired && !other.retired && newest(other).1 > *made)
                    .collect();
                behind.sort_by_key(|other| std::cmp::Reverse(newest(other).1));
                let expected: Vec<(String, u64)> = (behind.iter())
                    .map(|other| (other.key.clone(), newest(other).0))
                    .collect();
                let word = if record.retired {
                    &unavailable
                } else {
                    &complete
                };
                let (named, report, _) = bound.find(&mark_query(&record.key, *revision), LIMIT.1);
                let place = format!("history {history}, a mark at revision {revision}");
                assert_eq!((&named, &report), (&expected, word), "{place}");
                marks += 1;
                named_in_all += named.len();
                retired_marks += usize::from(record.retired);
                superseded_marks += usize::from(!record.retired && *revision != newest(record).0);
            }
        }
        bound.close();
    }
    // The histories are no empty ones: marks of each kind were asked, and records were named.
    assert!(named_in_all > 0 && retired_marks > 0 && superseded_marks > 0);
    let line = json!({"marks": marks, "named": named_in_all, "retired_marks": retired_marks,
        "superseded_marks": superseded_marks});
    println!("H447 {line}");
    world.lines.push(line.to_string());
    world.close();
}

/// What a Find of a mark costs a quiet project beside a loud one in the same store. The quiet project holds the
/// decision and 100 records, and its newest record is the mark, behind which nothing of its own is made. The Find of
/// the mark is timed `H447_TURNS` times (20 where unset) on one gateway: at once; behind `H447_FILL` records (2,000
/// where unset) that another project of the store states; and then behind one record that is kept for another person
/// in the quiet project itself, which gives that project a second scope.
#[test]
#[ignore = "a measurement of outside seat h447: run it by name"]
fn the_mark_s_cost_beside_a_loud_neighbour() {
    let count = |name: &str, unset: usize| {
        std::env::var(name).map_or(unset, |count| count.parse().expect("a count"))
    };
    let (fill, turns) = (count("H447_FILL", 2_000), count("H447_TURNS", 20));
    let mut world = World::open();
    let (directory, head) = world.decided("quiet", true);
    let mut newest = head;
    for record in 0..100 {
        let summary = format!("ledger entry {record} files the invoice under drawer {record}");
        newest = put(&mut world.provider, "quiet", &summary);
    }
    let mark = mark_query(&newest.key, newest.revision);
    let data_root = world.build.data_root();
    let timed = |stage: &str| {
        let mut bound = Bound::to(&data_root, &directory);
        let (mut by_mark, mut by_words, mut named) = (vec![], vec![], 0);
        for _ in 0..turns {
            let (made, _, micros) = bound.find(&mark, LIMIT.1);
            by_mark.push(micros);
            by_words.push(bound.find(QUERY, LIMIT.1).2);
            named = made.len();
        }
        bound.close();
        let line = json!({"neighbour": stage, "loud_records": fill, "turns": turns, "named": named,
            "find_mark_us": by_mark, "find_words_us": by_words});
        println!("H447 {line}");
        line.to_string()
    };
    let alone = timed("the quiet project alone");
    world.decided("loud", true);
    for record in 0..fill {
        let summary = format!("shelf tag {record} names the batch on rack {record}");
        put(&mut world.provider, "loud", &summary);
    }
    let beside = timed("behind the loud project's records");
    put_own(
        &mut world.provider,
        "quiet",
        "bob",
        "bob alone keeps a note",
    );
    let two_scopes = timed("and behind a record kept for another person in the quiet project");
    world.lines.extend([alone, beside, two_scopes]);
    world.close();
}
