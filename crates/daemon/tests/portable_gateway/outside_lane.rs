//! An outside seat's lanes (h76, attack, review): Find and Read through the gateway library over the fixture daemon,
//! in process, held to the conformance crate's scripted provider past the 24 seeds of the tree's own lane. Each test
//! is ignored and takes its seeds from `OUTSIDE_SEED_FROM` and `OUTSIDE_SEED_TO`; a run names a release build of the
//! fixture in `EIDNARA_DIRECT_HOST_FIXTURE_BIN`, since the fixture's own build serializes the starts of every shard.
//!
//! - The generated sequences of `sequences.rs`, as the tree draws them.
//! - Wider sequences in the same vocabulary of steps, by `OUTSIDE_MODE`: `texts` (words of other scripts and cases,
//!   rejected approaches whose lines take other forms, queries with no term), `chains` (60 to 200 steps over two to
//!   four memories), `pages` (16 to 44 memories of up to 480 KiB), `rows` (`OUTSIDE_ROWS` memories, 9,000 unless
//!   set), `walk` (150 to 270 memories of 480 KiB) and `edges` (a present `candidates` member, a query with no
//!   term). `OUTSIDE_CLIENT` puts the contract crate's client in front of the second provider.
//! - The same sequences with deadlines below the longest, where the library's answer is taken as the scripted
//!   provider's or as one the deadline rules allow (`sequences::relaxed`). This test sets a switch of the whole
//!   process, so it runs alone.
//! - Cycles of writes, a Bind, calls and a close, with the daemon ended and started again on its state between them.
//! - Cautions and hides, which the tree masks for want of a route to a real build: the library takes each as a
//!   disposition operation of `kernel.commit` through a plugin's route, and the scripted provider through its
//!   cautioned source. This test sets a switch of the whole process too.
//!
//! `outside_race.rs` holds the lane of writes that race the calls.

use std::time::Instant;

use portable_conformance::{
    BindCall, BindExpect, CorrectStatement, FindCall, FindExpect, KeyRef, Provider, PutStatement,
    ReadCall, ReadExpect, RetireStatement, ScriptedProvider, Step, ThroughClient, Variation,
    WorkspaceStatement,
};
use portable_contract::{Client, DEADLINE_MS};
use serde_json::Map;

use super::conformance::Library;
use super::sequences::{self, Rng, Sequence};

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn seeds() -> (u64, u64) {
    (env("OUTSIDE_SEED_FROM", 0), env("OUTSIDE_SEED_TO", 24))
}

/// A difference in a few thousand characters: the step, what differs and both answers, cut.
fn brief(difference: &sequences::Difference) -> String {
    let cut = |text: String| -> String { text.chars().take(700).collect() };
    let step = difference.step.map(|at| {
        let step = serde_json::to_string(&difference.sequence.steps[at]).expect("a step encodes");
        (at, cut(step))
    });
    let [(first, one), (second, other)] = &difference.answers;
    format!(
        "seed {} step {:?} in {}\n  {first}: {}\n  {second}: {}",
        difference.seed,
        step,
        difference.what,
        cut(one.to_string()),
        cut(other.to_string())
    )
}

#[test]
#[ignore = "the outside seat's lane; run with OUTSIDE_SEED_FROM and OUTSIDE_SEED_TO"]
fn outside_generated_sequences_answer_alike_on_the_scripted_provider_and_the_library() {
    let (from, to) = seeds();
    let mut library = Library::new();
    let began = Instant::now();
    let mut differing = Vec::new();
    for seed in from..to {
        let mut scripted = ScriptedProvider::memory_only();
        if let Err(difference) = sequences::compare(seed, &mut scripted, &mut library) {
            println!("OUTSIDE-DIFFERENCE seed {seed}\n{difference}\nOUTSIDE-END seed {seed}");
            differing.push(seed);
        }
    }
    println!(
        "OUTSIDE-SUMMARY seeds {from}..{to}: {} differ {:?} in {:.1} s",
        differing.len(),
        differing,
        began.elapsed().as_secs_f64()
    );
    assert!(differing.is_empty(), "seeds {differing:?} differ");
}

const WORDS: [&str; 8] = [
    "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel",
];

struct Draw(Rng);

impl Draw {
    fn below(&mut self, bound: usize) -> usize {
        (self.0.next() % bound as u64) as usize
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.0.next() % 100 < percent
    }

    fn pick<T: Clone>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())].clone()
    }

    fn words(&mut self, fewest: usize, most: usize) -> String {
        let count = fewest + self.below(most - fewest + 1);
        let chosen: Vec<&str> = (0..count).map(|_| self.pick(&WORDS)).collect();
        chosen.join(" ")
    }
}

fn workspace(name: &str, directory: Option<&str>, existing_project: bool) -> Step {
    Step::Workspace(WorkspaceStatement {
        name: name.to_owned(),
        directory: directory.map(str::to_owned),
        existing_project,
        unresolved: false,
    })
}

fn bind(gateway: &str, workspace: &str) -> Step {
    Step::Bind(BindCall {
        gateway: gateway.to_owned(),
        workspace: workspace.to_owned(),
        principal: "p1".to_owned(),
        host_session: "s1".to_owned(),
        versions: vec![1],
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        extra: Map::new(),
        expect: BindExpect::Bound { version: None },
    })
}

fn put(name: &str, workspace: &str, category: &str, summary: String, rationale: String) -> Step {
    Step::Put(PutStatement {
        lineage: format!("l-{name}"),
        memory: name.to_owned(),
        workspace: workspace.to_owned(),
        category: category.to_owned(),
        summary,
        rationale,
        writer: "assistant".to_owned(),
    })
}

fn correct(name: &str, summary: String, rationale: String) -> Step {
    Step::Correct(CorrectStatement {
        memory: name.to_owned(),
        summary,
        rationale,
    })
}

fn retire(name: &str) -> Step {
    Step::Retire(RetireStatement {
        memory: name.to_owned(),
    })
}

fn find(gateway: &str, query: String, limit: u32) -> Step {
    Step::Find(FindCall {
        gateway: gateway.to_owned(),
        query,
        sources: vec!["memory".to_owned()],
        limit,
        deadline_ms: DEADLINE_MS.1,
        candidates: None,
        handle_of: None,
        extra: Map::new(),
        name: None,
        expect: FindExpect::default(),
    })
}

fn read(gateway: &str, key: KeyRef) -> Step {
    Step::Read(ReadCall {
        gateway: gateway.to_owned(),
        source: "memory".to_owned(),
        key,
        deadline_ms: DEADLINE_MS.1,
        handle_of: None,
        extra: Map::new(),
        name: None,
        expect: ReadExpect::default(),
    })
}

/// What a wide generator keeps of a memory it put.
struct Kept {
    name: String,
    workspace: &'static str,
    live: bool,
}

/// A text of about `bytes` bytes: words, then a filler that holds no word and no term of a drawn query.
fn padded(draw: &mut Draw, bytes: usize, filler: &str) -> String {
    let mut text = draw.words(1, 3);
    if bytes > text.len() {
        text.push(' ');
        text.push_str(&filler.repeat((bytes - text.len()) / filler.len()));
    }
    text
}

/// A store of more than one page of `kernel.read`: 16 to 44 memories of up to 480 KiB each in two workspaces, a
/// tenth of them rejected approaches past their expiry, with corrections, retirements, Finds of one to three words at
/// limits of 1 to 5 and 32, and Reads, behind and between the puts.
fn pages(seed: u64) -> Sequence {
    let mut draw = Draw(Rng(seed ^ 0x7061_6765));
    let mut steps = vec![
        workspace("a", None, false),
        workspace("b", None, false),
        bind("g1", "a"),
        bind("g2", "b"),
    ];
    let filler = draw.pick(&["~", "~", "\u{e9}", "\"", "\\", "\n"]);
    let sizes = [0, 1_000, 100 * 1024, 300 * 1024, 480 * 1024, 480 * 1024];
    let mut kept: Vec<Kept> = Vec::new();
    let length = 30 + draw.below(50);
    for _ in 0..length {
        let live: Vec<usize> = (0..kept.len()).filter(|&at| kept[at].live).collect();
        let roll = draw.below(100);
        let step = if roll < 45 || kept.is_empty() {
            let name = format!("k{}", kept.len() + 1);
            let workspace = if draw.chance(80) { "a" } else { "b" };
            let size = draw.pick(&sizes) / filler.len().max(1);
            let (category, summary) = if draw.chance(10) {
                let summary = format!(
                    "Trigger: {}\nRejected strategy: retry\nRejection reason: loops\nExpires at: 1000000000000",
                    padded(&mut draw, size, filler)
                );
                ("REJECTED_APPROACH", summary)
            } else {
                ("DECISION", padded(&mut draw, size, filler))
            };
            kept.push(Kept {
                name: name.clone(),
                workspace,
                live: true,
            });
            put(&name, workspace, category, summary, draw.words(0, 2))
        } else if roll < 55 && !live.is_empty() {
            let at = draw.pick(&live);
            let size = draw.pick(&sizes) / filler.len().max(1);
            let summary = padded(&mut draw, size, filler);
            correct(&kept[at].name, summary, draw.words(0, 2))
        } else if roll < 60 && !live.is_empty() {
            let at = draw.pick(&live);
            kept[at].live = false;
            retire(&kept[at].name)
        } else if roll < 90 {
            let gateway = if draw.chance(80) { "g1" } else { "g2" };
            let limit = if draw.chance(15) {
                32
            } else {
                1 + draw.below(5) as u32
            };
            find(gateway, draw.words(1, 3), limit)
        } else {
            let at = draw.below(kept.len());
            let gateway = if kept[at].workspace == "a" {
                "g1"
            } else {
                "g2"
            };
            let name = kept[at].name.clone();
            let key = match draw.below(4) {
                0 => KeyRef::First(name),
                1 => KeyRef::Ahead(name),
                _ => KeyRef::Latest(name),
            };
            read(gateway, key)
        };
        steps.push(step);
    }
    for limit in [1, 2, 3, 5, 32] {
        steps.push(find("g1", draw.words(1, 2), limit));
    }
    Sequence {
        scan_bound: None,
        steps,
    }
}

/// Long chains: two to four memories of one workspace, each corrected many times, with Reads of the first pair,
/// the latest pair and a revision ahead, Finds between them, and retirements near the end with Reads behind them.
fn chains(seed: u64) -> Sequence {
    let mut draw = Draw(Rng(seed ^ 0x6368_6169));
    let mut steps = vec![
        workspace("a", None, false),
        workspace("m", Some("d1"), true),
        workspace("n", Some("d1"), true),
        bind("g1", "a"),
        bind("g2", "m"),
        bind("g3", "n"),
    ];
    let gateway_of = |workspace: &str, other: bool| match (workspace, other) {
        ("a", _) => "g1",
        (_, false) => "g2",
        (_, true) => "g3",
    };
    let mut kept: Vec<Kept> = Vec::new();
    for at in 0..2 + draw.below(3) {
        let workspace = draw.pick(&["a", "m", "n"]);
        let name = format!("k{}", at + 1);
        steps.push(put(
            &name,
            workspace,
            "DECISION",
            draw.words(1, 3),
            draw.words(0, 2),
        ));
        kept.push(Kept {
            name,
            workspace,
            live: true,
        });
    }
    let length = 60 + draw.below(140);
    for position in 0..length {
        let live: Vec<usize> = (0..kept.len()).filter(|&at| kept[at].live).collect();
        let roll = draw.below(100);
        let at = draw.below(kept.len());
        let gateway = gateway_of(kept[at].workspace, draw.chance(50));
        let step = if roll < 60 && !live.is_empty() {
            let at = draw.pick(&live);
            correct(&kept[at].name, draw.words(1, 3), draw.words(0, 2))
        } else if roll < 62 && position * 10 > length * 8 && !live.is_empty() {
            let at = draw.pick(&live);
            kept[at].live = false;
            retire(&kept[at].name)
        } else if roll < 75 {
            let limit = 1 + draw.below(5) as u32;
            find(gateway, draw.words(1, 3), limit)
        } else {
            let name = kept[at].name.clone();
            let key = match draw.below(6) {
                0 | 1 => KeyRef::First(name),
                2 => KeyRef::Ahead(name),
                3 => KeyRef::Unwritten,
                _ => KeyRef::Latest(name),
            };
            // One Read in ten goes to a gateway of another workspace.
            let gateway = if draw.chance(10) {
                draw.pick(&["g1", "g2", "g3"])
            } else {
                gateway
            };
            read(gateway, key)
        };
        steps.push(step);
    }
    for memory in &kept {
        steps.push(read(
            gateway_of(memory.workspace, false),
            KeyRef::First(memory.name.clone()),
        ));
        steps.push(read(
            gateway_of(memory.workspace, true),
            KeyRef::Latest(memory.name.clone()),
        ));
    }
    Sequence {
        scan_bound: None,
        steps,
    }
}

/// Words outside the eight: other scripts and cases, words that lowering changes in length, and short pieces.
const WIDE_WORDS: [&str; 28] = [
    "alpha",
    "Bravo",
    "CHARLIE",
    "delta",
    "\u{c9}clair",
    "\u{e9}CLAIR",
    "stra\u{df}e",
    "STRASSE",
    "\u{130}stanbul",
    "istanbul",
    "\u{39f}\u{394}\u{39f}\u{3a3}",
    "\u{3bf}\u{3b4}\u{3bf}\u{3c2}",
    "\u{8a9e}\u{8a00}",
    "\u{8a9e}",
    "snake_case",
    "x1",
    "a",
    "42",
    "\u{212a}elvin",
    "kelvin",
    "na\u{ef}ve",
    "nai\u{308}ve",
    "\u{1c5}emal",
    "\u{fb01}sh",
    "\u{1d49c}bc",
    "\u{10400}\u{10401}",
    "\u{10428}\u{10429}",
    "x\u{1f600}y",
];

/// What stands between two words of a wide text.
const JOINS: [&str; 10] = [
    " ", "  ", "\t", "\n", "\r\n", "-", ".", "/", "\u{a0}", "\u{feff}",
];

fn wide_text(draw: &mut Draw, fewest: usize, most: usize) -> String {
    let count = fewest + draw.below(most - fewest + 1);
    let mut text = String::new();
    for at in 0..count {
        if at > 0 {
            text.push_str(draw.pick(&JOINS));
        }
        text.push_str(draw.pick(&WIDE_WORDS));
    }
    text
}

/// The `Expires at` values a wide rejected approach carries: past, last, and forms the rule refuses or takes.
const EXPIRES: [&str; 12] = [
    "1000000000000",
    "9007199254740991",
    "9007199254740992",
    "0",
    "1",
    "0001000000000000",
    "+1000000000000",
    "1000000000000.0",
    "1e12",
    " 1000000000000 ",
    "\u{feff}1000000000000",
    "",
];

/// Texts and queries outside the eight words: memories whose words differ in case and script, rejected approaches
/// whose lines take other forms, and queries with no term.
fn texts(seed: u64) -> Sequence {
    let mut draw = Draw(Rng(seed ^ 0x7465_7874));
    let mut steps = vec![workspace("a", None, false), bind("g1", "a")];
    let mut kept: Vec<Kept> = Vec::new();
    let length = 30 + draw.below(40);
    for _ in 0..length {
        let live: Vec<usize> = (0..kept.len()).filter(|&at| kept[at].live).collect();
        let roll = draw.below(100);
        let step = if roll < 35 || kept.is_empty() {
            let name = format!("k{}", kept.len() + 1);
            let (category, summary) = if draw.chance(35) {
                let end = draw.pick(&["\n", "\r\n"]);
                let mut lines = vec![
                    format!(
                        "Trigger{}: {}",
                        draw.pick(&["", " ", "\u{a0}"]),
                        wide_text(&mut draw, 1, 2)
                    ),
                    "Rejected strategy: retry".to_owned(),
                    format!(
                        "Rejection reason:{}",
                        draw.pick(&[" loops", "loops", " ", ""])
                    ),
                ];
                if draw.chance(20) {
                    lines.push(String::new());
                }
                if draw.chance(15) {
                    lines.push(
                        draw.pick(&["Trigger: again", "Note: other", "no colon here", ": lead"])
                            .to_owned(),
                    );
                }
                lines.push(format!(
                    "Expires at:{}{}",
                    draw.pick(&[" ", "", "\t"]),
                    draw.pick(&EXPIRES)
                ));
                let category = if draw.chance(75) {
                    "REJECTED_APPROACH"
                } else {
                    "DECISION"
                };
                (category, lines.join(end))
            } else {
                (
                    draw.pick(&["DECISION", "PATTERN"]),
                    wide_text(&mut draw, 1, 4),
                )
            };
            kept.push(Kept {
                name: name.clone(),
                workspace: "a",
                live: true,
            });
            put(&name, "a", category, summary, wide_text(&mut draw, 0, 2))
        } else if roll < 45 && !live.is_empty() {
            let at = draw.pick(&live);
            correct(
                &kept[at].name,
                wide_text(&mut draw, 1, 4),
                wide_text(&mut draw, 0, 2),
            )
        } else if roll < 50 && !live.is_empty() {
            let at = draw.pick(&live);
            kept[at].live = false;
            retire(&kept[at].name)
        } else if roll < 85 {
            let query = match draw.below(10) {
                0 => draw
                    .pick(&["", " ", "?", "a", "\u{8a9e}", "\u{e9}", "- -", "\u{1f600}"])
                    .to_owned(),
                1 => draw.pick(&WIDE_WORDS).to_uppercase(),
                2 => draw.pick(&WIDE_WORDS).to_lowercase(),
                _ => wide_text(&mut draw, 1, 3),
            };
            let limit = if draw.chance(30) {
                32
            } else {
                1 + draw.below(5) as u32
            };
            find("g1", query, limit)
        } else {
            let name = kept[draw.below(kept.len())].name.clone();
            let key = match draw.below(4) {
                0 => KeyRef::First(name),
                _ => KeyRef::Latest(name),
            };
            read("g1", key)
        };
        steps.push(step);
    }
    Sequence {
        scan_bound: None,
        steps,
    }
}

/// The wide lane: the sequences of `OUTSIDE_MODE` (`pages`, `chains` or `texts`) for the seeds the environment
/// names, each on the scripted provider and on the library.
#[test]
#[ignore = "the outside seat's wide lane; run with OUTSIDE_MODE, OUTSIDE_SEED_FROM and OUTSIDE_SEED_TO"]
fn outside_wide_sequences_answer_alike_on_the_scripted_provider_and_the_library() {
    let (from, to) = seeds();
    let mode = std::env::var("OUTSIDE_MODE").unwrap_or_else(|_| "chains".to_owned());
    let generate: fn(u64) -> Sequence = match mode.as_str() {
        "pages" => pages,
        "chains" => chains,
        "texts" => texts,
        "rows" => rows,
        "edges" => edges,
        "walk" => walk,
        other => panic!("no mode {other:?}"),
    };
    let mut library = second();
    let began = Instant::now();
    let mut differing = Vec::new();
    for seed in from..to {
        let mut scripted = ScriptedProvider::memory_only();
        let started = Instant::now();
        let sequence = generate(seed);
        let steps = sequence.steps.len();
        if let Err(difference) = sequences::run(seed, sequence, &mut scripted, library.as_mut()) {
            println!(
                "OUTSIDE-DIFFERENCE {mode} {}\nOUTSIDE-END",
                brief(&difference)
            );
            differing.push(seed);
        }
        println!(
            "OUTSIDE-SEED {mode} {seed}: {steps} steps in {:.1} s",
            started.elapsed().as_secs_f64()
        );
    }
    println!(
        "OUTSIDE-SUMMARY {mode} seeds {from}..{to}: {} differ {:?} in {:.1} s",
        differing.len(),
        differing,
        began.elapsed().as_secs_f64()
    );
    assert!(differing.is_empty(), "seeds {differing:?} differ");
}

/// `sequence` with each Find's and each Read's deadline drawn from `deadlines`, by the seed.
fn with_deadlines(seed: u64, mut sequence: Sequence, deadlines: &[u32]) -> Sequence {
    let mut draw = Draw(Rng(seed ^ 0x6465_6164));
    for step in &mut sequence.steps {
        match step {
            Step::Find(find) => find.deadline_ms = draw.pick(deadlines),
            Step::Read(read) => read.deadline_ms = draw.pick(deadlines),
            _ => {}
        }
    }
    sequence
}

/// The deadline lane: the lane's own sequences, the chains and the pages with deadlines below the longest, each on
/// the scripted provider, which holds no request to a deadline, and on the library, whose answer is taken where it
/// is the scripted provider's or one the deadline rules allow (`sequences::relaxed`).
#[test]
#[ignore = "the outside seat's deadline lane; run with OUTSIDE_MODE, OUTSIDE_SEED_FROM and OUTSIDE_SEED_TO"]
fn outside_deadline_sequences_answer_as_the_deadline_rules_allow() {
    use std::sync::atomic::Ordering;
    let (from, to) = seeds();
    let mode = std::env::var("OUTSIDE_MODE").unwrap_or_else(|_| "lane".to_owned());
    let short = [1, 1, 2, 3, 5, 10, 50, DEADLINE_MS.1];
    let long = [1, 3, 10, 20, 40, 80, 200, DEADLINE_MS.1];
    let generate = |seed: u64| match mode.as_str() {
        "lane" => with_deadlines(seed, sequences::generate(seed), &short),
        "chains" => with_deadlines(seed, chains(seed), &short),
        "texts" => with_deadlines(seed, texts(seed), &short),
        "pages" => with_deadlines(seed, pages(seed), &long),
        "walk" => walk(seed),
        other => panic!("no mode {other:?}"),
    };
    sequences::RELAX.store(true, Ordering::Relaxed);
    let mut library = second();
    let began = Instant::now();
    let mut differing = Vec::new();
    for seed in from..to {
        let mut scripted = ScriptedProvider::memory_only();
        let started = Instant::now();
        let sequence = generate(seed);
        let steps = sequence.steps.len();
        if let Err(difference) = sequences::run(seed, sequence, &mut scripted, library.as_mut()) {
            println!(
                "OUTSIDE-DIFFERENCE deadline-{mode} {}\nOUTSIDE-END",
                brief(&difference)
            );
            differing.push(seed);
        }
        println!(
            "OUTSIDE-SEED deadline-{mode} {seed}: {steps} steps in {:.1} s",
            started.elapsed().as_secs_f64()
        );
    }
    println!(
        "OUTSIDE-SUMMARY deadline-{mode} seeds {from}..{to}: {} differ {:?} in {:.1} s, {} Finds and {} Reads \
         answered under the deadline rules",
        differing.len(),
        differing,
        began.elapsed().as_secs_f64(),
        sequences::RELAXED[0].load(Ordering::Relaxed),
        sequences::RELAXED[1].load(Ordering::Relaxed),
    );
    assert!(differing.is_empty(), "seeds {differing:?} differ");
}

/// A store of more rows than one page of `kernel.read` holds: `OUTSIDE_ROWS` memories (9,000 unless set) of a few
/// words each, in two workspaces that share them unevenly, a few of them holding one of three rare words, with
/// corrections and retirements among them; then Finds of common and rare words at limits of 1 to 5 and 32 on both
/// workspaces, and Reads.
fn rows(seed: u64) -> Sequence {
    let mut draw = Draw(Rng(seed ^ 0x726f_7773));
    let total = env("OUTSIDE_ROWS", 9_000) as usize;
    let share_of_a = draw.pick(&[1u64, 10, 50, 90, 99]);
    let rare = ["zulu", "yankee", "xray"];
    let mut steps = vec![
        workspace("a", None, false),
        workspace("b", None, false),
        bind("g1", "a"),
        bind("g2", "b"),
    ];
    let mut kept: Vec<Kept> = Vec::new();
    let text = |draw: &mut Draw| {
        let mut text = draw.words(1, 3);
        if draw.chance(1) {
            text.push(' ');
            text.push_str(draw.pick(&rare));
        }
        text
    };
    let query = |draw: &mut Draw| match draw.below(6) {
        0 => draw.pick(&rare).to_owned(),
        1 => format!("{} {}", draw.pick(&rare), draw.pick(&WORDS)),
        2 => format!("{} {}", draw.pick(&rare), draw.pick(&rare)),
        _ => draw.words(1, 3),
    };
    for position in 0..total {
        let live: Vec<usize> = (0..kept.len()).filter(|&at| kept[at].live).collect();
        let roll = draw.below(1_000);
        let step = if roll < 10 && !live.is_empty() {
            let at = draw.pick(&live);
            correct(&kept[at].name, text(&mut draw), String::new())
        } else if roll < 15 && !live.is_empty() {
            let at = draw.pick(&live);
            kept[at].live = false;
            retire(&kept[at].name)
        } else {
            let name = format!("k{}", kept.len() + 1);
            let workspace = if draw.chance(share_of_a) { "a" } else { "b" };
            kept.push(Kept {
                name: name.clone(),
                workspace,
                live: true,
            });
            put(&name, workspace, "DECISION", text(&mut draw), String::new())
        };
        steps.push(step);
        // A few Finds while the store grows past each thousand rows.
        if position % 1_000 == 999 {
            for gateway in ["g1", "g2"] {
                let limit = if draw.chance(25) {
                    32
                } else {
                    1 + draw.below(5) as u32
                };
                steps.push(find(gateway, query(&mut draw), limit));
            }
        }
    }
    for _ in 0..40 {
        let gateway = draw.pick(&["g1", "g2"]);
        let limit = if draw.chance(25) {
            32
        } else {
            1 + draw.below(5) as u32
        };
        steps.push(find(gateway, query(&mut draw), limit));
    }
    for _ in 0..10 {
        let at = draw.below(kept.len());
        let gateway = if kept[at].workspace == "a" {
            "g1"
        } else {
            "g2"
        };
        steps.push(read(gateway, KeyRef::Latest(kept[at].name.clone())));
    }
    Sequence {
        scan_bound: None,
        steps,
    }
}

/// The lane's own sequence of `seed` with what the lane's generator never draws of a Find: a present `candidates`
/// member, empty or with one entry, on one Find in four, and, in a sequence that never loses its store, a query with
/// no term on one Find in six.
fn edges(seed: u64) -> Sequence {
    let mut draw = Draw(Rng(seed ^ 0x6564_6765));
    let mut sequence = sequences::generate(seed);
    let loses = (sequence.steps.iter()).any(|step| matches!(step, Step::Store(_)));
    for step in &mut sequence.steps {
        let Step::Find(find) = step else {
            continue;
        };
        if draw.chance(25) {
            let entry = portable_contract::Candidate {
                source: find.sources[0].clone(),
                key: "c-1".to_owned(),
                revision: 0,
                fields: vec![find.query.clone()],
            };
            find.candidates = Some(if draw.chance(50) {
                Vec::new()
            } else {
                vec![entry]
            });
        }
        if !loses && draw.chance(17) {
            find.query = draw
                .pick(&["", " ", "?", "a", "- -", "\u{8a9e}", "\u{e9}"])
                .to_owned();
        }
    }
    sequence
}

/// The second provider of a wide run, by `OUTSIDE_CLIENT`: the library alone; the library behind the contract
/// crate's client (`plain`), with every variation of the answer lines a later build may send (`varied`); or the
/// scripted provider behind that client under every variation (`scripted-varied`), with no daemon.
fn second() -> Box<dyn Provider> {
    let client = std::env::var("OUTSIDE_CLIENT").unwrap_or_else(|_| "none".to_owned());
    match client.as_str() {
        "none" => Box::new(Library::new()),
        "plain" => Box::new(ThroughClient::new(Library::new(), Client::new)),
        "varied" => {
            Box::new(ThroughClient::new(Library::new(), Client::new).varied(&Variation::ALL))
        }
        "scripted-varied" => Box::new(
            ThroughClient::new(ScriptedProvider::memory_only(), Client::new)
                .varied(&Variation::ALL),
        ),
        other => panic!("no client {other:?}"),
    }
}

/// The library behind a daemon that is ended and started again on the same state: before each Bind that finds no
/// gateway of the store bound, by the draws of `Rng`, the daemon is ended by SIGKILL, or by SIGTERM first, and
/// another is started on the store it left.
struct Restarts {
    inner: Library,
    draw: Draw,
    bound: std::collections::HashSet<String>,
    restarts: usize,
}

impl Provider for Restarts {
    fn build_identity(&self) -> String {
        format!(
            "{}, its daemon ended and started again",
            self.inner.build_identity()
        )
    }

    fn open(
        &mut self,
        scan_bound: Option<u32>,
    ) -> Result<portable_conformance::Opened, portable_conformance::ProviderError> {
        self.bound.clear();
        self.inner.open(scan_bound)
    }

    fn seed(
        &mut self,
        statement: &portable_conformance::Statement,
    ) -> Result<Option<portable_conformance::Stored>, portable_conformance::ProviderError> {
        self.inner.seed(statement)
    }

    fn set_store(
        &mut self,
        state: &portable_conformance::StoreState,
    ) -> Result<(), portable_conformance::ProviderError> {
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &portable_conformance::Sent<portable_contract::BindRequest>,
    ) -> Result<portable_contract::BindAnswer, portable_conformance::ProviderError> {
        if self.bound.is_empty() && self.draw.chance(80) {
            let graceful = self.draw.chance(30);
            self.inner.restart(graceful);
            self.restarts += 1;
        }
        let answer = self.inner.bind(gateway, sent)?;
        if matches!(answer.body, portable_contract::BindBody::Bound { .. }) {
            self.bound.insert(gateway.to_owned());
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &portable_conformance::Sent<portable_contract::FindRequest>,
    ) -> Result<portable_contract::FindAnswer, portable_conformance::ProviderError> {
        self.inner.find(gateway, sent)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &portable_conformance::Sent<portable_contract::ReadRequest>,
    ) -> Result<portable_contract::ReadAnswer, portable_conformance::ProviderError> {
        self.inner.read(gateway, sent)
    }

    fn close(&mut self, gateway: &str) -> Result<(), portable_conformance::ProviderError> {
        self.bound.remove(gateway);
        self.inner.close(gateway)
    }
}

/// Cycles of writes, a Bind of one gateway, Finds and Reads on it, and its close: three to six of them over one
/// store, the later ones correcting, retiring and reading the memories of the earlier ones, in an unmapped workspace
/// and a mapped one.
fn cycles(seed: u64) -> Sequence {
    let mut draw = Draw(Rng(seed ^ 0x6379_636c));
    let mut steps = vec![
        workspace("a", None, false),
        workspace("m", Some("d1"), true),
    ];
    let mut kept: Vec<Kept> = Vec::new();
    for _ in 0..3 + draw.below(4) {
        for _ in 0..3 + draw.below(8) {
            let live: Vec<usize> = (0..kept.len()).filter(|&at| kept[at].live).collect();
            let roll = draw.below(100);
            let step = if roll < 55 || live.is_empty() {
                let name = format!("k{}", kept.len() + 1);
                let workspace = draw.pick(&["a", "m"]);
                kept.push(Kept {
                    name: name.clone(),
                    workspace,
                    live: true,
                });
                put(
                    &name,
                    workspace,
                    "DECISION",
                    draw.words(1, 3),
                    draw.words(0, 2),
                )
            } else if roll < 85 {
                let at = draw.pick(&live);
                correct(&kept[at].name, draw.words(1, 3), draw.words(0, 2))
            } else {
                let at = draw.pick(&live);
                kept[at].live = false;
                retire(&kept[at].name)
            };
            steps.push(step);
        }
        let bound_to = draw.pick(&["a", "m"]);
        steps.push(bind("g1", bound_to));
        for _ in 0..4 + draw.below(10) {
            let step = if draw.chance(45) || kept.is_empty() {
                let limit = if draw.chance(20) {
                    32
                } else {
                    1 + draw.below(5) as u32
                };
                find("g1", draw.words(1, 3), limit)
            } else {
                let name = kept[draw.below(kept.len())].name.clone();
                let key = match draw.below(5) {
                    0 | 1 => KeyRef::First(name),
                    2 => KeyRef::Ahead(name),
                    _ => KeyRef::Latest(name),
                };
                read("g1", key)
            };
            steps.push(step);
        }
        steps.push(Step::Close(portable_conformance::CloseCall {
            gateway: "g1".to_owned(),
        }));
    }
    Sequence {
        scan_bound: None,
        steps,
    }
}

/// The restart lane: the cycles of each seed on the scripted provider, which nothing restarts, and on the library
/// whose daemon is ended and started again between cycles.
#[test]
#[ignore = "the outside seat's restart lane; run with OUTSIDE_SEED_FROM and OUTSIDE_SEED_TO"]
fn outside_cycles_answer_alike_across_restarts_of_the_daemon() {
    let (from, to) = seeds();
    let began = Instant::now();
    let mut differing = Vec::new();
    let mut restarting = Restarts {
        inner: Library::new(),
        draw: Draw(Rng(from)),
        bound: std::collections::HashSet::new(),
        restarts: 0,
    };
    for seed in from..to {
        let mut scripted = ScriptedProvider::memory_only();
        if let Err(difference) = sequences::run(seed, cycles(seed), &mut scripted, &mut restarting)
        {
            println!(
                "OUTSIDE-DIFFERENCE restart {}\nOUTSIDE-END",
                brief(&difference)
            );
            differing.push(seed);
        }
        println!(
            "OUTSIDE-SEED restart {seed}: {} restarts so far",
            restarting.restarts
        );
    }
    println!(
        "OUTSIDE-SUMMARY restart seeds {from}..{to}: {} differ {:?} in {:.1} s, {} restarts",
        differing.len(),
        differing,
        began.elapsed().as_secs_f64(),
        restarting.restarts
    );
    assert!(differing.is_empty(), "seeds {differing:?} differ");
}

/// A store whose payloads pass 64 MiB: 150 to 270 memories of 480 KiB each in one workspace, three in a hundred
/// holding one of two rare words, with a few corrections and retirements; then Finds of the rare words and of the
/// common ones at limits of 1 to 5 and 32, and Reads.
fn walk(seed: u64) -> Sequence {
    let mut draw = Draw(Rng(seed ^ 0x7761_6c6b));
    let rare = ["zulu", "yankee"];
    let mut steps = vec![workspace("a", None, false), bind("g1", "a")];
    let mut kept: Vec<Kept> = Vec::new();
    let text = |draw: &mut Draw| {
        let mut text = draw.words(1, 3);
        if draw.chance(3) {
            text.push(' ');
            text.push_str(draw.pick(&rare));
        }
        text.push(' ');
        text.push_str(&"~".repeat(480 * 1024));
        text
    };
    let query = |draw: &mut Draw| match draw.below(5) {
        0 => draw.pick(&rare).to_owned(),
        1 => format!("{} {}", draw.pick(&rare), draw.pick(&WORDS)),
        2 => format!("{} {}", rare[0], rare[1]),
        _ => draw.words(1, 3),
    };
    let total = 150 + draw.below(120);
    for position in 0..total {
        let live: Vec<usize> = (0..kept.len()).filter(|&at| kept[at].live).collect();
        let roll = draw.below(100);
        let step = if roll < 4 && !live.is_empty() {
            let at = draw.pick(&live);
            correct(&kept[at].name, text(&mut draw), String::new())
        } else if roll < 7 && !live.is_empty() {
            let at = draw.pick(&live);
            kept[at].live = false;
            retire(&kept[at].name)
        } else {
            let name = format!("k{}", kept.len() + 1);
            kept.push(Kept {
                name: name.clone(),
                workspace: "a",
                live: true,
            });
            put(&name, "a", "DECISION", text(&mut draw), String::new())
        };
        steps.push(step);
        if position % 50 == 49 {
            let limit = if draw.chance(25) {
                32
            } else {
                1 + draw.below(5) as u32
            };
            steps.push(find("g1", query(&mut draw), limit));
        }
    }
    for _ in 0..12 {
        let limit = if draw.chance(25) {
            32
        } else {
            1 + draw.below(5) as u32
        };
        steps.push(find("g1", query(&mut draw), limit));
    }
    for _ in 0..4 {
        let name = kept[draw.below(kept.len())].name.clone();
        steps.push(read("g1", KeyRef::Latest(name)));
    }
    Sequence {
        scan_bound: None,
        steps,
    }
}

/// The scripted provider with its cautioned source, whose Bind answers list `memory` alone, as the library's do, so
/// that it takes a caution and a hide while its Bind answers compare with the library's.
struct Cautioned(ScriptedProvider);

impl Provider for Cautioned {
    fn build_identity(&self) -> String {
        self.0.build_identity()
    }

    fn open(
        &mut self,
        scan_bound: Option<u32>,
    ) -> Result<portable_conformance::Opened, portable_conformance::ProviderError> {
        self.0.open(scan_bound)
    }

    fn seed(
        &mut self,
        statement: &portable_conformance::Statement,
    ) -> Result<Option<portable_conformance::Stored>, portable_conformance::ProviderError> {
        self.0.seed(statement)
    }

    fn set_store(
        &mut self,
        state: &portable_conformance::StoreState,
    ) -> Result<(), portable_conformance::ProviderError> {
        self.0.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &portable_conformance::Sent<portable_contract::BindRequest>,
    ) -> Result<portable_contract::BindAnswer, portable_conformance::ProviderError> {
        let mut answer = self.0.bind(gateway, sent)?;
        if let portable_contract::BindBody::Bound { capabilities, .. } = &mut answer.body {
            capabilities.retain(|capability| capability.source == "memory");
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &portable_conformance::Sent<portable_contract::FindRequest>,
    ) -> Result<portable_contract::FindAnswer, portable_conformance::ProviderError> {
        self.0.find(gateway, sent)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &portable_conformance::Sent<portable_contract::ReadRequest>,
    ) -> Result<portable_contract::ReadAnswer, portable_conformance::ProviderError> {
        self.0.read(gateway, sent)
    }

    fn close(&mut self, gateway: &str) -> Result<(), portable_conformance::ProviderError> {
        self.0.close(gateway)
    }
}

/// Cautions and hides among puts, corrections and retirements of two workspaces, with Finds and Reads between them.
/// Where `OUTSIDE_MARKS` is `plain`, a memory that holds a caution is not corrected and holds no second caution, so
/// each label is one the case format fixes; where it is `all`, both happen.
fn marks(seed: u64) -> Sequence {
    let mut draw = Draw(Rng(seed ^ 0x6d61_726b));
    let all = std::env::var("OUTSIDE_MARKS").is_ok_and(|value| value == "all");
    let mut steps = vec![
        workspace("a", None, false),
        workspace("m", Some("d1"), true),
        bind("g1", "a"),
        bind("g2", "m"),
    ];
    // `OUTSIDE_NO_BOUND` leaves the scan bound out, for a build that counts other rows against it than the scripted
    // provider does.
    let bounded = draw.chance(25).then(|| 1 + draw.below(4) as u32);
    let scan_bound = bounded.filter(|_| std::env::var("OUTSIDE_NO_BOUND").is_err());
    let mut kept: Vec<(Kept, bool)> = Vec::new();
    for _ in 0..30 + draw.below(40) {
        let live: Vec<usize> = (0..kept.len()).filter(|&at| kept[at].0.live).collect();
        let plain: Vec<usize> = (live.iter().copied())
            .filter(|&at| all || !kept[at].1)
            .collect();
        let roll = draw.below(100);
        let step = if roll < 25 || kept.is_empty() {
            let name = format!("k{}", kept.len() + 1);
            let workspace = draw.pick(&["a", "a", "m"]);
            let stored = Kept {
                name: name.clone(),
                workspace,
                live: true,
            };
            kept.push((stored, false));
            put(
                &name,
                workspace,
                "DECISION",
                draw.words(1, 3),
                draw.words(0, 2),
            )
        } else if roll < 35 && !plain.is_empty() {
            let at = draw.pick(&plain);
            kept[at].1 = false;
            correct(&kept[at].0.name, draw.words(1, 3), draw.words(0, 2))
        } else if roll < 40 && !live.is_empty() {
            let at = draw.pick(&live);
            kept[at].0.live = false;
            retire(&kept[at].0.name)
        } else if roll < 52 && !plain.is_empty() {
            let at = draw.pick(&plain);
            kept[at].1 = true;
            Step::Caution(portable_conformance::CautionStatement {
                memory: kept[at].0.name.clone(),
                caution: draw.pick(&[
                    portable_conformance::Caution::Outdated,
                    portable_conformance::Caution::Disputed,
                ]),
            })
        } else if roll < 58 && !live.is_empty() {
            let at = draw.pick(&live);
            kept[at].0.live = false;
            Step::Hide(portable_conformance::HideStatement {
                memory: kept[at].0.name.clone(),
            })
        } else if roll < 82 {
            let gateway = draw.pick(&["g1", "g1", "g2"]);
            let limit = if draw.chance(20) {
                32
            } else {
                1 + draw.below(5) as u32
            };
            find(
                gateway,
                draw.words(1, 3),
                limit.max(scan_bound.map_or(0, |rows| rows + 1)),
            )
        } else {
            let at = draw.below(kept.len());
            let gateway = if kept[at].0.workspace == "a" {
                "g1"
            } else {
                "g2"
            };
            let name = kept[at].0.name.clone();
            let key = match draw.below(4) {
                0 => KeyRef::First(name),
                1 => KeyRef::Ahead(name),
                _ => KeyRef::Latest(name),
            };
            read(gateway, key)
        };
        steps.push(step);
    }
    Sequence { scan_bound, steps }
}

/// The marks lane: cautions and hides on the scripted provider, which takes them through its cautioned source, and
/// on the library, which takes them as disposition operations of `kernel.commit` through a plugin's route.
#[test]
#[ignore = "the outside seat's marks lane; run with OUTSIDE_MARKS, OUTSIDE_SEED_FROM and OUTSIDE_SEED_TO"]
fn outside_cautions_and_hides_answer_alike_on_the_scripted_provider_and_the_library() {
    let (from, to) = seeds();
    sequences::MARKS.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut library = Library::new();
    let began = Instant::now();
    let mut differing = Vec::new();
    for seed in from..to {
        let mut scripted = Cautioned(ScriptedProvider::new());
        if let Err(difference) = sequences::run(seed, marks(seed), &mut scripted, &mut library) {
            println!(
                "OUTSIDE-DIFFERENCE marks {}\nOUTSIDE-END",
                brief(&difference)
            );
            if std::env::var("OUTSIDE_FULL").is_ok() {
                println!("{difference}");
            }
            differing.push(seed);
        }
    }
    println!(
        "OUTSIDE-SUMMARY marks seeds {from}..{to}: {} differ {:?} in {:.1} s",
        differing.len(),
        differing,
        began.elapsed().as_secs_f64()
    );
    assert!(differing.is_empty(), "seeds {differing:?} differ");
}
