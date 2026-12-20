//! The two providers of the conformance crate's interface against each other: a prototype of an outside seat
//! of the campaign, no check of the repository's.
//!
//! A case file compares one provider with expectations written by hand. Here a generator writes the steps, in
//! the vocabulary of the case format, and each step goes to the scripted provider and to the gateway library
//! over the fixture daemon; what the two answer is compared after the values the contract leaves to a provider
//! (handles, keys, revision numbers) are replaced by the case's own names. A sequence stops at its first
//! difference, which is printed with its seed.
//!
//! Both tests are ignored: they start one fixture daemon for each sequence. Run them by name:
//!
//! ```text
//! H14_SEEDS=0..400 H14_THREADS=8 cargo test --locked -p daemon --test portable_gateway -- \
//!     --ignored --nocapture differential::generated_sequences
//! H14_SEEDS=17..18 cargo test --locked -p daemon --test portable_gateway -- \
//!     --ignored --nocapture differential::generated_sequences
//! ```
//!
//! One seed prints its steps as the `steps` of a case file, without expectations, and both providers' answers
//! step by step. `H14_MASK` takes generator features to leave out, separated by commas, so that a known
//! difference does not end every sequence that reaches it: `free_writer`, `scan_bound`, `lineage_reuse`,
//! `expiry`, `mapped`, `unavailable`, `narrow_bind`, `long_text`, `big_text`, `odd_text`, `odd_query`; and `label`, which leaves the labels
//! out of the comparison and counts them. `H14_EXTRA` takes `hidden`, `deadline`, `restart` and `merge`: steps that
//! hide a memory from every binding, deadlines of 1 to 21 ms on half of the Finds and Reads, steps that end the
//! store's daemon and start another over the same stores, and steps that merge two memories into one.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use portable_conformance::{
    CaseResult, Memory, NO_BINDING, Provider, ProviderError, ScriptedProvider, Sent, Statement,
    StoreState, Stored, UNWRITTEN_KEY, fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindBody, BindRequest, FindBody, FindRequest, MAX_REVISION, MemoryContent, ReadBody,
    ReadOutcome, ReadRequest,
};
use serde_json::{Map, Value, json};

use super::conformance::{Hidden, Library};

/// SplitMix64: a generator with one word of state, so a seed names its whole sequence.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }

    fn pick<'a, T: ?Sized>(&mut self, items: &[&'a T]) -> &'a T {
        items[self.below(items.len())]
    }
}

/// The pair a Read sends, in the case format's words.
#[derive(Debug, Clone)]
enum Key {
    First(String),
    Latest(String),
    Ahead(String),
    Unwritten,
}

/// One step of a generated sequence, in the case format's vocabulary.
#[derive(Debug, Clone)]
enum Step {
    Workspace {
        name: String,
        directory: Option<String>,
        existing_project: bool,
        unresolved: bool,
    },
    Put {
        memory: String,
        workspace: String,
        category: String,
        summary: String,
        rationale: String,
        writer: String,
        lineage: String,
    },
    Correct {
        memory: String,
        summary: String,
        rationale: String,
    },
    Retire {
        memory: String,
    },
    /// Hides the memory from every binding; no step of the case format.
    Hide {
        memory: String,
        secret: bool,
    },
    /// Ends the store's daemon and starts another over the same stores; no step of the case format.
    Restart {
        crash: bool,
    },
    /// Merges two memories into the survivor `memory`; no step of the case format.
    Merge {
        first: String,
        second: String,
        memory: String,
        workspace: String,
        category: String,
        lineage: String,
        summary: String,
        rationale: String,
    },
    StoreUnavailable,
    Bind {
        gateway: String,
        workspace: String,
        principal: String,
        host_session: String,
        versions: Vec<u32>,
        sources: Vec<String>,
        operations: Vec<String>,
    },
    Find {
        gateway: String,
        handle_of: Option<String>,
        query: String,
        sources: Vec<String>,
        limit: u32,
        deadline_ms: u32,
    },
    Read {
        gateway: String,
        handle_of: Option<String>,
        source: String,
        key: Key,
        deadline_ms: u32,
    },
    Close {
        gateway: String,
    },
}

/// The deadline a generated Find or Read carries unless `H14_EXTRA` asks for short ones: long beside the
/// fixture's work, so no answer under it is the deadline's.
const DEADLINE_MS: u32 = 5000;

/// The short deadlines, in milliseconds, around the time one call to the fixture daemon takes.
const SHORT_DEADLINES_MS: [u32; 7] = [1, 2, 3, 5, 8, 13, 21];

impl Step {
    /// The step as a case file writes it, without the expectation a case's call carries.
    fn case_json(&self) -> Value {
        let handle = |call: &mut Value, handle_of: &Option<String>| {
            if let Some(other) = handle_of {
                call["handle_of"] = json!(other);
            }
        };
        match self {
            Self::Workspace {
                name,
                directory,
                existing_project,
                unresolved,
            } => {
                let mut workspace = json!({"name": name});
                if let Some(directory) = directory {
                    workspace["directory"] = json!(directory);
                }
                if *existing_project {
                    workspace["existing_project"] = json!(true);
                }
                if *unresolved {
                    workspace["unresolved"] = json!(true);
                }
                json!({"workspace": workspace})
            }
            Self::Put {
                memory,
                workspace,
                category,
                summary,
                rationale,
                writer,
                lineage,
            } => json!({"put": {"memory": memory, "workspace": workspace, "category": category,
                "summary": summary, "rationale": rationale, "writer": writer, "lineage": lineage}}),
            Self::Correct {
                memory,
                summary,
                rationale,
            } => json!({"correct": {"memory": memory, "summary": summary, "rationale": rationale}}),
            Self::Retire { memory } => json!({"retire": {"memory": memory}}),
            Self::Hide { memory, secret } => {
                let by = if *secret {
                    "the class secret"
                } else {
                    "a rejection"
                };
                json!({"hide": {"memory": memory, "by": by}})
            }
            Self::Restart { crash } => {
                let by = if *crash { "a kill" } else { "a shutdown" };
                json!({"restart": {"by": by}})
            }
            Self::Merge {
                first,
                second,
                memory,
                summary,
                rationale,
                ..
            } => json!({"merge": {"memories": [first, second], "memory": memory,
                "summary": summary, "rationale": rationale}}),
            Self::StoreUnavailable => json!({"store": "unavailable"}),
            Self::Bind {
                gateway,
                workspace,
                principal,
                host_session,
                versions,
                sources,
                operations,
            } => {
                json!({"bind": {"gateway": gateway, "workspace": workspace, "principal": principal,
                "host_session": host_session, "versions": versions, "sources": sources,
                "operations": operations}})
            }
            Self::Find {
                gateway,
                handle_of,
                query,
                sources,
                limit,
                deadline_ms,
            } => {
                let mut find = json!({"gateway": gateway, "query": query, "sources": sources,
                    "limit": limit, "deadline_ms": deadline_ms});
                handle(&mut find, handle_of);
                json!({"find": find})
            }
            Self::Read {
                gateway,
                handle_of,
                source,
                key,
                deadline_ms,
            } => {
                let key = match key {
                    Key::First(memory) => json!({"first": memory}),
                    Key::Latest(memory) => json!({"latest": memory}),
                    Key::Ahead(memory) => json!({"ahead": memory}),
                    Key::Unwritten => json!("unwritten"),
                };
                let mut read = json!({"gateway": gateway, "source": source, "key": key,
                    "deadline_ms": deadline_ms});
                handle(&mut read, handle_of);
                json!({"read": read})
            }
            Self::Close { gateway } => json!({"close": {"gateway": gateway}}),
        }
    }
}

/// The generator features a run leaves out, as `H14_MASK` names them.
#[derive(Debug, Clone, Default)]
struct Mask(HashSet<String>, Pages, Extra);

/// What `H14_EXTRA` adds to the sequences, by the names `hidden` and `deadline`, separated by commas. Neither is
/// in the case format's vocabulary, and each draws from the generator, so a seed names another sequence with one
/// of them on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Extra {
    /// A step that hides a memory from every binding: the library rejects its head or corrects it into a
    /// successor of the class `secret`, and the scripted provider, which has no hidden record, retires it.
    hidden: bool,
    /// Half of the Finds and Reads carry a deadline of 1 to 21 ms, which can end the library's work.
    deadline: bool,
    /// A step that ends the store's daemon, by a kill or by its shutdown, and starts another over the same
    /// stores; every gateway ends with it.
    restart: bool,
    /// A step that merges two memories of one workspace and lineage into one survivor. The library commits the
    /// merge; the scripted provider has none, so the harness puts the survivor, retires the two and holds the
    /// document's sentence for it: a Read of a merged key answers `changed` naming the survivor's current pair
    /// where Read serves the survivor, and what the survivor's own Read answers otherwise.
    merge: bool,
}

/// Whether a run asks for sequences whose scans pass one page, as `H14_PAGES` does when it is set: every put
/// then goes to the workspace `a` with 500 KiB of text, every Bind names `a`, and a sequence holds three times
/// the steps, so that the workspace's rows pass the 8 MiB of rows one `kernel.read` answers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Pages(bool);

impl Mask {
    fn from_env() -> Self {
        let names = std::env::var("H14_MASK").unwrap_or_default();
        Self(
            names
                .split(',')
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .collect(),
            Pages(std::env::var("H14_PAGES").is_ok()),
            {
                let extra = std::env::var("H14_EXTRA").unwrap_or_default();
                let named = |name: &str| extra.split(',').any(|word| word == name);
                Extra {
                    hidden: named("hidden"),
                    deadline: named("deadline"),
                    restart: named("restart"),
                    merge: named("merge"),
                }
            },
        )
    }

    fn on(&self, feature: &str) -> bool {
        !self.0.contains(feature)
    }
}

/// A generated sequence: the scan bound its store opens with, and its steps.
struct Sequence {
    scan_bound: Option<u32>,
    steps: Vec<Step>,
}

const WORDS: [&str; 8] = [
    "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel",
];

/// An instant long past and the contract's last instant, as an `Expires at` line counts them, and a value that is
/// no count.
const EXPIRIES: [&str; 3] = ["1000000000000", "9007199254740991", "soon"];

fn words(rng: &mut Rng, fewest: usize, most: usize) -> String {
    let count = fewest + rng.below(most - fewest + 1);
    let chosen: Vec<&str> = (0..count).map(|_| rng.pick(&WORDS)).collect();
    chosen.join(" ")
}

/// What the generator remembers of a memory it put.
struct Put {
    name: String,
    workspace: String,
    lineage: String,
    category: String,
    writer: String,
    live: bool,
}

/// Categories and summaries a writer may choose that the release's case files do not hold: white space at the
/// ends, a carriage return and a tab, a letter composed and decomposed, a character outside the basic plane,
/// control characters, no text at all, text shaped like a credential, and categories outside the three the case
/// files name.
const ODD_TEXTS: [(&str, &str); 11] = [
    ("DECISION", "  alpha bravo  "),
    ("DECISION", "alpha\r\nbravo\tcharlie"),
    ("DECISION", "caf\u{e9} cafe\u{301} alpha"),
    ("DECISION", "alpha \u{1F600} bravo"),
    ("DECISION", "alpha \u{1} bravo"),
    ("DECISION", "alpha\u{0}bravo"),
    ("DECISION", ""),
    ("DECISION", "alpha AKIAIOSFODNN7EXAMPLE bravo"),
    ("DECISION", "alpha -----BEGIN RSA PRIVATE KEY----- bravo"),
    ("NOTE", "alpha bravo"),
    ("decision", "alpha bravo"),
];

fn text(rng: &mut Rng, mask: &Mask, big: bool) -> (String, String, String) {
    let rationale = words(rng, 0, 2);
    if big && (mask.1.0 || rng.chance(50)) {
        // Text behind the words that stays under the contract's bound of 512 KiB on a text field.
        let filler = if mask.1.0 { 500 * 1024 } else { 300 * 1024 };
        let summary = format!("{} {}", words(rng, 1, 3), "y".repeat(filler));
        return ("DECISION".to_owned(), summary, rationale);
    }
    if mask.on("odd_text") && rng.chance(8) {
        let (category, summary) = ODD_TEXTS[rng.below(ODD_TEXTS.len())];
        return (category.to_owned(), summary.to_owned(), rationale);
    }
    if mask.on("long_text") && rng.chance(3) {
        // One byte over the contract's bound on a text field.
        return ("DECISION".to_owned(), "x".repeat(512 * 1024 + 1), rationale);
    }
    if mask.on("expiry") && rng.chance(20) {
        let reason = if rng.chance(85) {
            "\nRejection reason: it loops"
        } else {
            ""
        };
        let summary = format!(
            "Trigger: {}\nRejected strategy: retry the step{reason}\nExpires at: {}",
            words(rng, 1, 2),
            rng.pick(&EXPIRIES)
        );
        let category = if rng.chance(85) {
            "REJECTED_APPROACH"
        } else {
            "DECISION"
        };
        return (category.to_owned(), summary, rationale);
    }
    let category = if rng.chance(85) {
        "DECISION"
    } else {
        "PATTERN"
    };
    (category.to_owned(), words(rng, 1, 3), rationale)
}

fn query(rng: &mut Rng, mask: &Mask) -> String {
    if mask.on("odd_query") && rng.chance(20) {
        let word = rng.pick(&WORDS);
        return match rng.below(7) {
            0 => String::new(),
            1 => "?! --".to_owned(),
            2 => "zulu".to_owned(),
            3 => word.to_uppercase(),
            4 => format!("{word},{}", rng.pick(&WORDS)),
            5 => word[..3].to_owned(),
            _ => format!("{word} {word} trigger"),
        };
    }
    words(rng, 1, 3)
}

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|&item| item.to_owned()).collect()
}

/// The sequence of `seed`: two unmapped workspaces and at times a third, in half of the sequences two workspaces
/// mapped to existing projects and at times one whose directory does not resolve, then 14 to 31 steps drawn by
/// fixed weights from puts, corrections, retirements, Binds, Finds, Reads and closes on two gateways, and at most
/// one statement that the store is unavailable, with no write behind it. Two gateways and the seeding function's
/// connection stay under the five connections a daemon serves.
fn generate(seed: u64, mask: &Mask) -> Sequence {
    let mut rng = Rng(seed);
    let mut steps = Vec::new();
    let workspace =
        |name: &str, directory: Option<&str>, existing_project: bool, unresolved| Step::Workspace {
            name: name.to_owned(),
            directory: directory.map(str::to_owned),
            existing_project,
            unresolved,
        };
    let mut writable = vec!["a", "b"];
    let mut bindable = vec!["a", "b"];
    steps.push(workspace("a", None, false, false));
    steps.push(workspace("b", rng.chance(50).then_some("d1"), false, false));
    if rng.chance(30) {
        // A workspace whose id differs from another's by a letter's case alone.
        steps.push(workspace("A", None, false, false));
        writable.push("A");
        bindable.push("A");
    }
    if mask.on("mapped") && rng.chance(50) {
        steps.push(workspace("m", Some("d1"), true, false));
        let directory = if rng.chance(50) { "d1" } else { "d2" };
        steps.push(workspace("n", Some(directory), true, false));
        writable.extend(["m", "n"]);
        bindable.extend(["m", "n"]);
        if rng.chance(30) {
            steps.push(workspace("x", Some("d3"), true, true));
            bindable.push("x");
        }
    }
    let scan_bound = (mask.on("scan_bound") && rng.chance(20)).then(|| 1 + rng.below(4) as u32);
    let big = mask.1.0 || (mask.on("big_text") && rng.chance(10));
    if mask.1.0 {
        writable = vec!["a"];
        bindable = vec!["a"];
    }
    let unavailable_at = (mask.on("unavailable") && rng.chance(15)).then(|| 60 + rng.below(40));
    let mut unavailable = false;
    let mut puts: Vec<Put> = Vec::new();
    // The memories a merge took, which four Reads in ten ask for where the sequence merges.
    let mut merged: Vec<String> = Vec::new();
    let mut started: Vec<&str> = Vec::new();
    // The workspace of each gateway's latest Bind, which the generator takes as its binding's, right or not.
    let mut bound: HashMap<&str, String> = HashMap::new();
    let length = (14 + rng.below(18)) * if mask.1.0 { 3 } else { 1 };
    for position in 0..length {
        if !unavailable && unavailable_at.is_some_and(|at| position * 100 / length >= at) {
            unavailable = true;
            steps.push(Step::StoreUnavailable);
            continue;
        }
        if mask.2.restart && !unavailable && rng.chance(6) {
            started.clear();
            bound.clear();
            steps.push(Step::Restart {
                crash: rng.chance(50),
            });
            continue;
        }
        if mask.2.merge && !unavailable && rng.chance(10) {
            // The first two live memories that one successor can take: an assistant's, of one workspace and
            // one lineage.
            let pair = (0..puts.len()).find_map(|one| {
                (one + 1..puts.len())
                    .find(|&other| {
                        let (one, other) = (&puts[one], &puts[other]);
                        one.live
                            && other.live
                            && one.workspace == other.workspace
                            && one.lineage == other.lineage
                            && one.writer == "assistant"
                            && other.writer == "assistant"
                    })
                    .map(|other| (one, other))
            });
            if let Some((one, other)) = pair {
                let name = format!("m{}", puts.len() + 1);
                let survivor = Put {
                    name: name.clone(),
                    workspace: puts[one].workspace.clone(),
                    lineage: puts[one].lineage.clone(),
                    category: puts[one].category.clone(),
                    writer: "assistant".to_owned(),
                    live: true,
                };
                steps.push(Step::Merge {
                    first: puts[one].name.clone(),
                    second: puts[other].name.clone(),
                    memory: name,
                    workspace: survivor.workspace.clone(),
                    category: survivor.category.clone(),
                    lineage: survivor.lineage.clone(),
                    summary: words(&mut rng, 1, 3),
                    rationale: words(&mut rng, 0, 2),
                });
                merged.extend([puts[one].name.clone(), puts[other].name.clone()]);
                puts[one].live = false;
                puts[other].live = false;
                puts.push(survivor);
                continue;
            }
        }
        let mut gateway = rng.pick(&["g1", "g2"]);
        let mut other = if gateway == "g1" { "g2" } else { "g1" };
        // Three calls in four go to a gateway that holds a binding, where one does.
        if !bound.contains_key(gateway) && bound.contains_key(other) && rng.chance(75) {
            std::mem::swap(&mut gateway, &mut other);
        }
        let reached = bound.get(gateway).cloned();
        let handle_of = rng.chance(5).then(|| other.to_owned());
        let live: Vec<usize> = (0..puts.len()).filter(|&at| puts[at].live).collect();
        let deadline_ms = if mask.2.deadline && rng.chance(50) {
            SHORT_DEADLINES_MS[rng.below(SHORT_DEADLINES_MS.len())]
        } else {
            DEADLINE_MS
        };
        let roll = rng.below(100);
        let early = position * 3 < length;
        let both_bound = bound.contains_key(gateway) && bound.contains_key(other);
        let step = match roll {
            _ if !unavailable && (roll < 22 || (early && roll < 40)) => {
                let name = format!("m{}", puts.len() + 1);
                // Half of the puts go to a workspace a gateway is bound to, where one is.
                let workspace = match &reached {
                    Some(workspace) if workspace != "x" && rng.chance(50) => workspace.clone(),
                    _ => rng.pick(&writable).to_owned(),
                };
                let (category, summary, rationale) = text(&mut rng, mask, big);
                let earlier: Vec<&Put> = (puts.iter())
                    .filter(|put| put.workspace == workspace)
                    .collect();
                let lineage = if mask.2.merge && rng.chance(60) {
                    // One lineage for most of a workspace's memories, so that two of them can take one successor.
                    "shared".to_owned()
                } else if mask.on("lineage_reuse") && !earlier.is_empty() && rng.chance(10) {
                    earlier[rng.below(earlier.len())].lineage.clone()
                } else {
                    format!("l-{name}")
                };
                let writer = match rng.below(100) {
                    _ if mask.2.merge && rng.chance(80) => "assistant",
                    0..5 if mask.on("free_writer") => "agent:pi",
                    5..9 => "model",
                    0..30 => "user",
                    _ => "assistant",
                };
                puts.push(Put {
                    name: name.clone(),
                    workspace: workspace.clone(),
                    lineage: lineage.clone(),
                    category: category.clone(),
                    writer: writer.to_owned(),
                    live: true,
                });
                Step::Put {
                    memory: name,
                    workspace,
                    category,
                    summary,
                    rationale,
                    writer: writer.to_owned(),
                    lineage,
                }
            }
            _ if !unavailable && roll < 40 && !live.is_empty() => {
                let at = live[rng.below(live.len())];
                if rng.chance(65) {
                    Step::Correct {
                        memory: puts[at].name.clone(),
                        summary: words(&mut rng, 1, 3),
                        rationale: words(&mut rng, 0, 2),
                    }
                } else {
                    puts[at].live = false;
                    let memory = puts[at].name.clone();
                    if mask.2.hidden && rng.chance(60) {
                        let secret = rng.chance(50);
                        Step::Hide { memory, secret }
                    } else {
                        Step::Retire { memory }
                    }
                }
            }
            _ if (40..52).contains(&roll) && (!both_bound || rng.chance(25))
                || (position >= 3 && bound.is_empty()) =>
            {
                // A Bind goes to a gateway with no binding, where one has none, but for one in ten.
                let free = if bound.contains_key(gateway) && rng.chance(90) {
                    other
                } else {
                    gateway
                };
                let step = bind(&mut rng, mask, free, &bindable);
                if let Step::Bind { workspace, .. } = &step {
                    bound.entry(free).or_insert_with(|| workspace.clone());
                }
                step
            }
            _ if (52..56).contains(&roll) && !started.is_empty() => {
                let at = rng.below(started.len());
                let closed = started.remove(at);
                bound.remove(closed);
                Step::Close {
                    gateway: closed.to_owned(),
                }
            }
            _ if roll < 80 || puts.is_empty() => Step::Find {
                gateway: gateway.to_owned(),
                handle_of,
                query: query(&mut rng, mask),
                sources: list(match rng.below(20) {
                    0 => &["memory", "other"],
                    1 => &["derived"],
                    2 => &["derived", "memory"],
                    _ => &["memory"],
                }),
                limit: if rng.chance(10) {
                    32
                } else {
                    1 + rng.below(5) as u32
                },
                deadline_ms,
            },
            _ => {
                // Two Reads in three ask for a memory of the workspace the gateway is bound to, where it holds one.
                let near: Vec<usize> = (0..puts.len())
                    .filter(|&at| reached.as_ref() == Some(&puts[at].workspace))
                    .collect();
                let at = if !near.is_empty() && rng.chance(67) {
                    near[rng.below(near.len())]
                } else {
                    rng.below(puts.len())
                };
                let memory = if mask.2.merge && !merged.is_empty() && rng.chance(40) {
                    merged[rng.below(merged.len())].clone()
                } else {
                    puts[at].name.clone()
                };
                Step::Read {
                    gateway: gateway.to_owned(),
                    handle_of,
                    source: (if rng.chance(8) { "derived" } else { "memory" }).to_owned(),
                    key: match rng.below(10) {
                        0 => Key::Unwritten,
                        1 | 2 => Key::First(memory),
                        3 => Key::Ahead(memory),
                        _ => Key::Latest(memory),
                    },
                    deadline_ms,
                }
            }
        };
        if let Step::Bind { gateway, .. }
        | Step::Find { gateway, .. }
        | Step::Read { gateway, .. } = &step
        {
            let name = if gateway == "g1" { "g1" } else { "g2" };
            if !started.contains(&name) {
                started.push(name);
            }
        }
        steps.push(step);
    }
    Sequence { scan_bound, steps }
}

fn bind(rng: &mut Rng, mask: &Mask, gateway: &str, bindable: &[&str]) -> Step {
    let narrow = mask.on("narrow_bind");
    Step::Bind {
        gateway: gateway.to_owned(),
        workspace: rng.pick(bindable).to_owned(),
        principal: rng.pick(&["p1", "p2"]).to_owned(),
        host_session: rng.pick(&["s1", "s2"]).to_owned(),
        versions: match rng.below(40) {
            0 if narrow => vec![2],
            1 if narrow => vec![3, 2],
            2 | 3 => vec![2, 1],
            _ => vec![1],
        },
        sources: list(match rng.below(40) {
            0 if narrow => &["derived"],
            1 if narrow => &["other"],
            2 | 3 => &["memory", "derived"],
            _ => &["memory"],
        }),
        operations: list(match rng.below(40) {
            0 | 1 if narrow => &["find"],
            2 | 3 if narrow => &["read"],
            4 if narrow => &["write"],
            5 | 6 => &["find", "read", "write"],
            _ => &["find", "read"],
        }),
    }
}

/// A provider the sequences drive: a provider of the contract that can also take a memory out of every
/// binding's sight, each by its own means.
trait Driven: Provider {
    /// Hides the memory stored under `key` at `revision`, its latest.
    fn hide(&mut self, key: &str, revision: u64, secret: bool) -> Result<(), ProviderError>;

    /// Restarts the store's daemon, which ends the gateways `gateways` names with it. The scripted provider has
    /// no daemon: its gateways end, and its records stay.
    fn restart(&mut self, crash: bool, gateways: &[&str]) -> Result<(), ProviderError>;

    /// Merges the memories under two pairs, each its memory's latest, into one survivor with the text given,
    /// and answers the survivor's pair; `None` from a provider that has no merge.
    fn merge(
        &mut self,
        _first: (&str, u64),
        _second: (&str, u64),
        _summary: &str,
        _rationale: &str,
    ) -> Result<Option<Stored>, ProviderError> {
        Ok(None)
    }
}

/// Ends each gateway `gateways` names, as a daemon's restart ends the gateways of a build.
fn close_all(provider: &mut dyn Provider, gateways: &[&str]) -> Result<(), ProviderError> {
    gateways
        .iter()
        .try_for_each(|gateway| provider.close(gateway))
}

impl Driven for Library {
    fn hide(&mut self, key: &str, revision: u64, secret: bool) -> Result<(), ProviderError> {
        let how = if secret {
            Hidden::Secret
        } else {
            Hidden::Rejected
        };
        Library::hide(self, key, revision, how)
    }

    fn restart(&mut self, crash: bool, _gateways: &[&str]) -> Result<(), ProviderError> {
        Library::restart(self, crash)
    }

    fn merge(
        &mut self,
        first: (&str, u64),
        second: (&str, u64),
        summary: &str,
        rationale: &str,
    ) -> Result<Option<Stored>, ProviderError> {
        Library::merge(self, first, second, summary, rationale).map(Some)
    }
}

/// The scripted provider holds no hidden record: a hidden memory is one it no longer has.
fn retire(provider: &mut dyn Provider, key: &str, revision: u64) -> Result<(), ProviderError> {
    let key = key.to_owned();
    (provider.seed(&Statement::Retire { key, revision })).map(|_| ())
}

impl Driven for ScriptedProvider {
    fn hide(&mut self, key: &str, revision: u64, _secret: bool) -> Result<(), ProviderError> {
        retire(self, key, revision)
    }

    fn restart(&mut self, _crash: bool, gateways: &[&str]) -> Result<(), ProviderError> {
        close_all(self, gateways)
    }
}

impl Driven for Planted {
    fn hide(&mut self, key: &str, revision: u64, _secret: bool) -> Result<(), ProviderError> {
        retire(self, key, revision)
    }

    fn restart(&mut self, _crash: bool, gateways: &[&str]) -> Result<(), ProviderError> {
        close_all(self, gateways)
    }
}

/// One provider as a sequence drives it: the provider, and what it gave for the case's names.
struct Side<'a> {
    provider: &'a mut dyn Driven,
    root: String,
    workspaces: HashMap<String, (Option<String>, bool)>,
    /// The pairs the provider returned for each memory, the put's first.
    pairs: HashMap<String, Vec<Stored>>,
    /// The memory each key names.
    names: HashMap<String, String>,
    handles: HashMap<String, String>,
    requests: u64,
    /// The provider's own words for each call it failed, by step.
    errors: BTreeMap<usize, String>,
    /// The survivor each merged memory went into, where the provider has no merge and the harness holds the
    /// document's sentence in its place.
    moved: HashMap<String, String>,
    /// Whether an answer's labels are compared. Without it they are counted in `labels` and left out.
    compare_labels: bool,
    /// How many Find results and Read contents carried each label word, `none` for those with no label.
    labels: BTreeMap<String, usize>,
}

impl<'a> Side<'a> {
    fn open(provider: &'a mut dyn Driven, scan_bound: Option<u32>, compare_labels: bool) -> Self {
        let root = provider.open(scan_bound).expect("a store opens").root;
        Self {
            provider,
            root,
            workspaces: HashMap::new(),
            pairs: HashMap::new(),
            names: HashMap::new(),
            handles: HashMap::new(),
            requests: 0,
            errors: BTreeMap::new(),
            moved: HashMap::new(),
            compare_labels,
            labels: BTreeMap::new(),
        }
    }

    /// The memory a merged memory's record now stands in, through every merge behind it.
    fn survivor(&self, memory: &str) -> Option<String> {
        let mut survivor = self.moved.get(memory)?;
        while let Some(next) = self.moved.get(survivor) {
            survivor = next;
        }
        Some(survivor.clone())
    }

    /// Counts the label of one Find result or Read content, and answers it where labels are compared.
    fn label(&mut self, call: &str, label: Option<portable_contract::Label>) -> Value {
        let label = json!(label);
        let word = label.as_str().unwrap_or("none");
        *self.labels.entry(format!("{call} {word}")).or_default() += 1;
        if self.compare_labels {
            label
        } else {
            Value::Null
        }
    }

    fn request_id(&mut self) -> String {
        self.requests += 1;
        format!("r{}", self.requests)
    }

    fn handle(&self, gateway: &str) -> String {
        (self.handles.get(gateway)).map_or_else(|| NO_BINDING.to_owned(), Clone::clone)
    }

    /// The pair the memory's latest put or correction returned, or none where the provider failed its put.
    fn latest(&self, memory: &str) -> Option<Stored> {
        self.pairs
            .get(memory)
            .and_then(|pairs| pairs.last())
            .cloned()
    }

    /// The place of `revision` among the pairs the provider returned for `memory`: 0 for the put's.
    fn version(&self, memory: &str, revision: u64) -> Value {
        (self.pairs.get(memory))
            .and_then(|pairs| pairs.iter().position(|pair| pair.revision == revision))
            .map_or_else(
                || json!("a revision the provider never returned"),
                |at| json!(at),
            )
    }

    fn memory(&self, key: &str) -> Value {
        (self.names.get(key)).map_or_else(
            || json!("a key the provider never returned"),
            |name| json!(name),
        )
    }

    fn failed(&mut self, at: usize, error: ProviderError) -> Value {
        self.errors.insert(at, error.0);
        json!({"provider_error": true})
    }

    fn stored(&mut self, at: usize, memory: &str, statement: &Statement) -> Value {
        match self.provider.seed(statement) {
            Ok(Some(stored)) => {
                let pairs = self.pairs.entry(memory.to_owned()).or_default();
                let same_key = pairs.first().is_none_or(|first| first.key == stored.key);
                let fresh = pairs.iter().all(|pair| pair.revision != stored.revision);
                pairs.push(stored.clone());
                self.names.insert(stored.key, memory.to_owned());
                json!({"stored": {"same_key": same_key, "fresh_revision": fresh}})
            }
            Ok(None) => json!({"stored": null}),
            Err(error) => self.failed(at, error),
        }
    }

    /// Sends `step` and answers what the provider gave, with the case's names in place of the provider's values.
    fn step(&mut self, at: usize, step: &Step) -> Value {
        match step {
            Step::Workspace {
                name,
                directory,
                existing_project,
                unresolved,
            } => {
                let directory = directory
                    .as_ref()
                    .map(|name| format!("{}/{name}", self.root));
                (self.workspaces).insert(name.clone(), (directory.clone(), *existing_project));
                let statement = Statement::Workspace {
                    workspace: name.clone(),
                    directory,
                    existing_project: *existing_project,
                    resolves: !unresolved,
                };
                match self.provider.seed(&statement) {
                    Ok(_) => json!({"stored": null}),
                    Err(error) => self.failed(at, error),
                }
            }
            Step::Put {
                memory,
                workspace,
                category,
                summary,
                rationale,
                writer,
                lineage,
            } => {
                let content = MemoryContent {
                    category: category.clone(),
                    summary: summary.clone(),
                    rationale: rationale.clone(),
                };
                let statement = Statement::Put {
                    workspace: workspace.clone(),
                    memory: Memory {
                        content,
                        writer: writer.clone(),
                        lineage: lineage.clone(),
                    },
                };
                self.stored(at, memory, &statement)
            }
            Step::Correct {
                memory,
                summary,
                rationale,
            } => {
                let Some(Stored { key, revision }) = self.latest(memory) else {
                    return json!({"skipped": "the memory has no pair"});
                };
                let statement = Statement::Correct {
                    key,
                    revision,
                    summary: summary.clone(),
                    rationale: rationale.clone(),
                };
                self.stored(at, memory, &statement)
            }
            Step::Retire { memory } => {
                let Some(Stored { key, revision }) = self.latest(memory) else {
                    return json!({"skipped": "the memory has no pair"});
                };
                match self.provider.seed(&Statement::Retire { key, revision }) {
                    Ok(_) => json!({"stored": null}),
                    Err(error) => self.failed(at, error),
                }
            }
            Step::Hide { memory, secret } => {
                let Some(Stored { key, revision }) = self.latest(memory) else {
                    return json!({"skipped": "the memory has no pair"});
                };
                match self.provider.hide(&key, revision, *secret) {
                    Ok(()) => json!({"stored": null}),
                    Err(error) => self.failed(at, error),
                }
            }
            Step::Merge {
                first,
                second,
                memory,
                workspace,
                category,
                lineage,
                summary,
                rationale,
            } => {
                let (Some(one), Some(other)) = (self.latest(first), self.latest(second)) else {
                    return json!({"skipped": "a memory has no pair"});
                };
                let pairs = ((&*one.key, one.revision), (&*other.key, other.revision));
                match self.provider.merge(pairs.0, pairs.1, summary, rationale) {
                    Ok(Some(stored)) => {
                        self.pairs.insert(memory.clone(), vec![stored.clone()]);
                        self.names.insert(stored.key, memory.clone());
                        json!({"stored": {"same_key": true, "fresh_revision": true}})
                    }
                    Ok(None) => {
                        let content = MemoryContent {
                            category: category.clone(),
                            summary: summary.clone(),
                            rationale: rationale.clone(),
                        };
                        let put = Statement::Put {
                            workspace: workspace.clone(),
                            memory: Memory {
                                content,
                                writer: "assistant".to_owned(),
                                lineage: lineage.clone(),
                            },
                        };
                        let answer = self.stored(at, memory, &put);
                        for Stored { key, revision } in [one, other] {
                            if let Err(error) =
                                self.provider.seed(&Statement::Retire { key, revision })
                            {
                                return self.failed(at, error);
                            }
                        }
                        self.moved.insert(first.clone(), memory.clone());
                        self.moved.insert(second.clone(), memory.clone());
                        answer
                    }
                    Err(error) => self.failed(at, error),
                }
            }
            Step::Restart { crash } => {
                self.handles.clear();
                match self.provider.restart(*crash, &["g1", "g2"]) {
                    Ok(()) => json!({"stored": null}),
                    Err(error) => self.failed(at, error),
                }
            }
            Step::StoreUnavailable => match self.provider.set_store(&StoreState::Unavailable) {
                Ok(()) => json!({"stored": null}),
                Err(error) => self.failed(at, error),
            },
            Step::Bind {
                gateway,
                workspace,
                principal,
                host_session,
                versions,
                sources,
                operations,
            } => {
                let (directory, existing_project) = self.workspaces[workspace].clone();
                let request = BindRequest {
                    request_id: self.request_id(),
                    versions: versions.clone(),
                    workspace: workspace.clone(),
                    principal: principal.clone(),
                    host_session: host_session.clone(),
                    sources: sources.clone(),
                    operations: operations.clone(),
                    directory,
                    existing_project,
                };
                let sent = Sent {
                    request,
                    extra: Map::new(),
                };
                match self.provider.bind(gateway, &sent) {
                    Ok(answer) => match answer.body {
                        BindBody::Bound {
                            version,
                            handle,
                            capabilities,
                            scope,
                        } => {
                            self.handles.insert(gateway.clone(), handle);
                            json!({"bound": {"version": version, "capabilities": capabilities,
                                "scope": scope}})
                        }
                        BindBody::Refused { refusal, versions } => {
                            json!({"refused": refusal, "versions": versions})
                        }
                    },
                    Err(error) => self.failed(at, error),
                }
            }
            Step::Find {
                gateway,
                handle_of,
                query,
                sources,
                limit,
                deadline_ms,
            } => {
                let request = FindRequest {
                    request_id: self.request_id(),
                    handle: self.handle(handle_of.as_ref().unwrap_or(gateway)),
                    query: query.clone(),
                    sources: sources.clone(),
                    limit: *limit,
                    deadline_ms: *deadline_ms,
                    candidates: None,
                };
                let sent = Sent {
                    request,
                    extra: Map::new(),
                };
                match self.provider.find(gateway, &sent) {
                    Ok(answer) => match answer.body {
                        FindBody::Refused { refusal } => json!({"refused": refusal}),
                        FindBody::Found { results, sources } => {
                            let results: Vec<Value> = (results.iter())
                                .map(|result| {
                                    let memory = self.memory(&result.key);
                                    let version = (memory.as_str()).map_or(Value::Null, |name| {
                                        self.version(name, result.revision)
                                    });
                                    let label = self.label("find", result.label);
                                    json!({"source": result.source, "memory": memory,
                                        "version": version, "label": label})
                                })
                                .collect();
                            json!({"results": results, "sources": sources})
                        }
                    },
                    Err(error) => self.failed(at, error),
                }
            }
            Step::Read {
                gateway,
                handle_of,
                source,
                key,
                deadline_ms,
            } => {
                let step_key = key;
                let pair = match key {
                    Key::Unwritten => Some((UNWRITTEN_KEY.to_owned(), 0)),
                    Key::First(memory) => (self.pairs.get(memory))
                        .and_then(|pairs| pairs.first())
                        .map(|pair| (pair.key.clone(), pair.revision)),
                    Key::Latest(memory) => {
                        (self.latest(memory)).map(|pair| (pair.key, pair.revision))
                    }
                    Key::Ahead(memory) => self.latest(memory).map(|pair| {
                        let ahead = if pair.revision == MAX_REVISION {
                            MAX_REVISION - 1
                        } else {
                            pair.revision + 1
                        };
                        (pair.key, ahead)
                    }),
                };
                let Some((key, revision)) = pair else {
                    return json!({"skipped": "the memory has no pair"});
                };
                // A merged key on a provider that has no merge: the Read goes to the survivor's current pair,
                // and its content stands for `changed` naming that pair.
                let moved = match &step_key {
                    Key::First(memory) | Key::Latest(memory) | Key::Ahead(memory) => {
                        self.survivor(memory)
                    }
                    Key::Unwritten => None,
                };
                let (key, revision) = match moved.as_deref().and_then(|name| self.latest(name)) {
                    Some(latest) => (latest.key, latest.revision),
                    None => (key, revision),
                };
                let asked = self.names.get(&key).cloned();
                let request = ReadRequest {
                    request_id: self.request_id(),
                    handle: self.handle(handle_of.as_ref().unwrap_or(gateway)),
                    source: source.clone(),
                    key,
                    revision,
                    deadline_ms: *deadline_ms,
                };
                let sent = Sent {
                    request,
                    extra: Map::new(),
                };
                match self.provider.read(gateway, &sent) {
                    Ok(answer) => match answer.body {
                        ReadBody::Refused { refusal } => json!({"refused": refusal}),
                        ReadBody::Answered(ReadOutcome::Content {
                            revision,
                            content,
                            provenance,
                        }) => {
                            let version = (asked.as_deref())
                                .map_or(Value::Null, |name| self.version(name, revision));
                            if let Some(survivor) = &moved {
                                return json!({"outcome": "changed", "memory": survivor, "version": version});
                            }
                            let label = self.label("read", provenance.label);
                            json!({"outcome": "content", "version": version, "content": content,
                                "provenance": {"source_kind": provenance.source_kind,
                                    "lineage": provenance.lineage, "label": label,
                                    "scope": provenance.scope}})
                        }
                        ReadBody::Answered(ReadOutcome::Changed { key, revision }) => {
                            let memory = self.memory(&key);
                            let version = (memory.as_str())
                                .map_or(Value::Null, |name| self.version(name, revision));
                            json!({"outcome": "changed", "memory": memory, "version": version})
                        }
                        ReadBody::Answered(outcome) => json!(outcome),
                    },
                    Err(error) => self.failed(at, error),
                }
            }
            Step::Close { gateway } => {
                self.handles.remove(gateway);
                match self.provider.close(gateway) {
                    Ok(()) => json!({"closed": true}),
                    Err(error) => self.failed(at, error),
                }
            }
        }
    }
}

/// Where two providers first answered a sequence's step differently.
#[derive(Debug, Clone)]
struct Difference {
    seed: u64,
    at: usize,
    class: String,
    scripted: Value,
    library: Value,
    /// The providers' own words where one failed the call.
    errors: [Option<String>; 2],
}

/// What a sequence gave: how many steps both providers answered alike, and the first they did not.
struct Outcome {
    alike: usize,
    difference: Option<Difference>,
    /// The label counts of the scripted provider and of the library.
    labels: [BTreeMap<String, usize>; 2],
    /// How many steps both providers answered alike, by the step's kind and the answer's words.
    answers: BTreeMap<String, usize>,
}

/// The kind of a step and the words of an answer both providers gave to it.
fn answer_words(step: &Step, answer: &Value) -> String {
    let case = step.case_json();
    let kind = (case.as_object())
        .and_then(|step| step.keys().next())
        .map_or("step", String::as_str);
    if let Some(results) = answer["results"].as_array() {
        let found = if results.is_empty() {
            "no result"
        } else {
            "results"
        };
        return format!("{kind} {} with {found}", reports(answer));
    }
    format!("{kind} {}", word(answer))
}

/// A word for a provider's answer to a step, for the class of a difference.
fn word(answer: &Value) -> String {
    if answer["provider_error"] == json!(true) {
        return "the provider fails the call".to_owned();
    }
    for member in ["refused", "outcome"] {
        if let Some(word) = answer[member].as_str() {
            return word.to_owned();
        }
    }
    if answer["bound"].is_object() {
        return "bound".to_owned();
    }
    if answer["stored"].is_object() {
        return format!("stored {}", answer["stored"]);
    }
    "answered".to_owned()
}

/// The outcome words of a Find's reports, as `complete/current` or `partial/scan_bound/current`.
fn reports(answer: &Value) -> String {
    let reports = answer["sources"].as_array().cloned().unwrap_or_default();
    let words: Vec<String> = (reports.iter())
        .map(|report| {
            let parts = ["outcome", "gap", "freshness"];
            let said: Vec<&str> = (parts.iter())
                .filter_map(|part| report[part].as_str())
                .collect();
            said.join("/")
        })
        .collect();
    words.join(" ")
}

/// The class of a difference: the step's kind, and what each provider answered in the contract's words.
fn class(step: &Step, scripted: &Value, library: &Value) -> String {
    let case = step.case_json();
    let kind = (case.as_object())
        .and_then(|step| step.keys().next())
        .map_or("step", String::as_str);
    let both = |member: &str| !scripted[member].is_null() && !library[member].is_null();
    if both("results") {
        if scripted["sources"] != library["sources"] {
            return format!(
                "find: the reports differ, {} against {}",
                reports(scripted),
                reports(library)
            );
        }
        let named = |answer: &Value| -> Vec<String> {
            let results = answer["results"].as_array().cloned().unwrap_or_default();
            (results.iter())
                .map(|result| result["memory"].to_string())
                .collect()
        };
        let (first, second) = (named(scripted), named(library));
        let (mut sorted_first, mut sorted_second) = (first.clone(), second.clone());
        sorted_first.sort();
        sorted_second.sort();
        let what = if sorted_first != sorted_second {
            "the results name other memories"
        } else if first != second {
            "the same memories stand in another order"
        } else {
            "a result's version or label differs"
        };
        return format!("find: {what}, under {}", reports(scripted));
    }
    if both("bound") {
        return "bind: both bind, and the answers differ".to_owned();
    }
    if scripted["outcome"] == library["outcome"] && both("outcome") {
        return format!(
            "read: both answer {}, and the answers differ",
            word(scripted)
        );
    }
    format!("{kind}: {} against {}", word(scripted), word(library))
}

/// The form of a library answer that a short deadline ended, where the scripted provider answered in full: a
/// Read `unavailable` where the scripted provider read the store; a Find with no result whose reports equal the
/// scripted provider's but for searched sources that report `unavailable` or `partial` with the gap `deadline`.
/// `None` for equal answers and for every other pair, a deadline answer that carries results among them.
fn ended_by_deadline(scripted: &Value, library: &Value) -> Option<String> {
    let read = ["content", "changed", "missing"];
    if library["outcome"] == "unavailable"
        && (scripted["outcome"].as_str()).is_some_and(|word| read.contains(&word))
    {
        return Some("read ended by its deadline: unavailable".to_owned());
    }
    let (full, cut) = (
        scripted["sources"].as_array()?,
        library["sources"].as_array()?,
    );
    let no_result = library["results"].as_array()?.is_empty();
    if !no_result || full.len() != cut.len() || full == cut {
        return None;
    }
    let mut forms = Vec::new();
    for (full, cut) in full.iter().zip(cut) {
        if full == cut {
            continue;
        }
        let searched = ["complete", "partial"].contains(&full["outcome"].as_str()?);
        let form = match (cut["outcome"].as_str()?, cut["gap"].as_str()) {
            ("unavailable", _) => "unavailable",
            ("partial", Some("deadline")) => "partial with the gap deadline",
            _ => return None,
        };
        if !searched || full["source"] != cut["source"] {
            return None;
        }
        forms.push(form);
    }
    Some(format!("find ended by its deadline: {}", forms.join(", ")))
}

/// Runs the sequence of `seed` on both providers, each on a fresh store, up to its first difference.
fn run_sequence(
    seed: u64,
    mask: &Mask,
    scripted: &mut dyn Driven,
    library: &mut Library,
    trace: bool,
) -> Outcome {
    let sequence = generate(seed, mask);
    if trace {
        let steps: Vec<Value> = sequence.steps.iter().map(Step::case_json).collect();
        let case = json!({"name": format!("generated sequence {seed}"),
            "scan_bound": sequence.scan_bound, "steps": steps});
        println!(
            "{}",
            serde_json::to_string_pretty(&case).expect("a case encodes")
        );
    }
    let compare_labels = mask.on("label");
    let mut first = Side::open(scripted, sequence.scan_bound, compare_labels);
    let mut second = Side::open(library, sequence.scan_bound, compare_labels);
    let mut answers: BTreeMap<String, usize> = BTreeMap::new();
    for (at, step) in sequence.steps.iter().enumerate() {
        let (scripted, library) = (first.step(at, step), second.step(at, step));
        if trace {
            println!("step {at}: {}", step.case_json());
            println!("  scripted: {scripted}\n  library:  {library}");
        }
        // A deadline that ended the library's work, where the scripted provider holds no request to its
        // deadline: counted by its form, and no difference.
        let short = matches!(step, Step::Find { deadline_ms, .. } | Step::Read { deadline_ms, .. }
            if *deadline_ms < DEADLINE_MS);
        if short && let Some(ended) = ended_by_deadline(&scripted, &library) {
            *answers.entry(ended).or_default() += 1;
            continue;
        }
        if scripted != library {
            let difference = Difference {
                seed,
                at,
                class: class(step, &scripted, &library),
                scripted,
                library,
                errors: [first.errors.remove(&at), second.errors.remove(&at)],
            };
            return Outcome {
                alike: at,
                difference: Some(difference),
                labels: [first.labels, second.labels],
                answers,
            };
        }
        *answers.entry(answer_words(step, &scripted)).or_default() += 1;
    }
    Outcome {
        alike: sequence.steps.len(),
        difference: None,
        labels: [first.labels, second.labels],
        answers,
    }
}

/// The seeds `H14_SEEDS` names as `from..to`, or the first 24.
fn seeds() -> (u64, u64) {
    let range = std::env::var("H14_SEEDS").unwrap_or_else(|_| "0..24".to_owned());
    let (from, to) = range.split_once("..").expect("H14_SEEDS is from..to");
    (
        from.parse().expect("a first seed"),
        to.parse().expect("a last seed"),
    )
}

/// A provider's words for a failed call, shortened and without the ids that differ from run to run.
fn failure_words(error: &str) -> String {
    let plain: String = (error.chars())
        .filter(|letter| !letter.is_ascii_digit())
        .take(90)
        .collect();
    plain.replace('\n', " ")
}

/// What makes the provider that stands in the scripted provider's place for one sequence.
type Scripted = Arc<dyn Fn() -> Box<dyn Driven> + Send + Sync>;

/// Runs the sequences of the seeds `from..to` on `threads` threads, each sequence on a provider of `scripted`
/// and a library of its own, and answers each seed's outcome in the seeds' order.
fn run_seeds(
    from: u64,
    to: u64,
    threads: u64,
    mask: &Mask,
    trace: bool,
    scripted: &Scripted,
) -> Vec<(u64, Outcome)> {
    let next = Arc::new(AtomicU64::new(from));
    let outcomes: Arc<Mutex<Vec<(u64, Outcome)>>> = Arc::new(Mutex::new(Vec::new()));
    let workers: Vec<_> = (0..threads.min(to - from))
        .map(|_| {
            let (next, outcomes, mask) = (Arc::clone(&next), Arc::clone(&outcomes), mask.clone());
            let scripted = Arc::clone(scripted);
            std::thread::spawn(move || {
                loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed >= to {
                        break;
                    }
                    // Fresh providers for each sequence, so a panic of the fixture's helpers costs one sequence.
                    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let mut scripted = scripted();
                        let mut library = Library::new();
                        run_sequence(seed, &mask, &mut *scripted, &mut library, trace)
                    }));
                    let outcome = ran.unwrap_or_else(|_| Outcome {
                        labels: Default::default(),
                        answers: BTreeMap::new(),
                        alike: 0,
                        difference: Some(Difference {
                            seed,
                            at: 0,
                            class: "harness: a helper of the fixture panicked".to_owned(),
                            scripted: Value::Null,
                            library: Value::Null,
                            errors: [None, None],
                        }),
                    });
                    outcomes.lock().expect("the outcomes").push((seed, outcome));
                }
            })
        })
        .collect();
    for worker in workers {
        worker.join().expect("a worker ends");
    }
    let mut outcomes = std::mem::take(&mut *outcomes.lock().expect("the outcomes"));
    outcomes.sort_by_key(|(seed, _)| *seed);
    outcomes
}

/// Runs the sequences of `H14_SEEDS` on `H14_THREADS` threads, each with a scripted provider and a library of
/// its own, and prints how many ran alike to their end and each class of first difference with its seeds. With
/// one seed it prints the sequence and both providers' answers. It asserts nothing about the differences: it is
/// a measurement, and `H14_REPORT` names a file that takes each difference as one JSON line.
#[test]
#[ignore = "an outside seat's prototype: it starts one fixture daemon for each generated sequence"]
fn generated_sequences() {
    let (from, to) = seeds();
    let threads: u64 =
        std::env::var("H14_THREADS").map_or(4, |count| count.parse().expect("a count"));
    let mask = Mask::from_env();
    let trace = to - from == 1;
    if std::env::var("H14_PRINT_ONLY").is_ok() {
        // The sequences alone, one line each, with no provider started.
        for seed in from..to {
            let sequence = generate(seed, &mask);
            let steps: Vec<Value> = sequence.steps.iter().map(Step::case_json).collect();
            println!(
                "{}",
                json!({"seed": seed, "scan_bound": sequence.scan_bound, "steps": steps})
            );
        }
        return;
    }
    let scripted: Scripted = Arc::new(|| Box::new(ScriptedProvider::without_derived_source()));
    let outcomes = run_seeds(from, to, threads, &mask, trace, &scripted);
    let alike_steps: usize = outcomes.iter().map(|(_, outcome)| outcome.alike).sum();
    let mut classes: BTreeMap<String, Vec<&Difference>> = BTreeMap::new();
    for (_, outcome) in &outcomes {
        if let Some(difference) = &outcome.difference {
            let mut class = difference.class.clone();
            if let Some(error) = difference.errors.iter().flatten().next() {
                class = format!("{class} ({})", failure_words(error));
            }
            classes.entry(class).or_default().push(difference);
        }
    }
    let differing: usize = classes.values().map(Vec::len).sum();
    println!(
        "sequences {from}..{to} with mask {:?}, {:?} and {:?}: {} ran, {} alike to their end, {} differed; {} steps alike",
        mask.0,
        mask.1,
        mask.2,
        outcomes.len(),
        outcomes.len() - differing,
        differing,
        alike_steps
    );
    for (class, differences) in &classes {
        let seeds: Vec<String> = (differences.iter().take(12))
            .map(|difference| difference.seed.to_string())
            .collect();
        println!(
            "{:5}  {class}  seeds {}",
            differences.len(),
            seeds.join(" ")
        );
    }
    let mut answers: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, outcome) in &outcomes {
        for (words, count) in &outcome.answers {
            *answers.entry(words).or_default() += count;
        }
    }
    println!("steps both providers answered alike, by kind and answer:");
    for (words, count) in &answers {
        println!("{count:7}  {words}");
    }
    for (side, name) in ["scripted", "library"].iter().enumerate() {
        let mut labels: BTreeMap<&str, usize> = BTreeMap::new();
        for (_, outcome) in &outcomes {
            for (word, count) in &outcome.labels[side] {
                *labels.entry(word).or_default() += count;
            }
        }
        println!("labels the {name} provider answered: {labels:?}");
    }
    if let Ok(path) = std::env::var("H14_REPORT") {
        let lines: Vec<String> = (classes.iter())
            .flat_map(|(class, differences)| {
                let mask = &mask;
                differences.iter().map(move |difference| {
                    let sequence = generate(difference.seed, mask);
                    let steps: Vec<Value> = (sequence.steps.iter())
                        .take(difference.at + 1)
                        .map(Step::case_json)
                        .collect();
                    json!({"seed": difference.seed, "step_index": difference.at, "class": class,
                        "scan_bound": sequence.scan_bound, "steps": steps,
                        "scripted": difference.scripted, "library": difference.library,
                        "errors": difference.errors})
                    .to_string()
                })
            })
            .collect();
        std::fs::write(path, lines.join("\n") + "\n").expect("the report is written");
    }
}

/// Runs every case file of the conformance crate, or of the directory `H14_CASES` names, through the gateway
/// library and prints each case's result. It asserts nothing: it shows which case files of one branch the library
/// of another passes.
#[test]
#[ignore = "an outside seat's prototype: it starts one fixture daemon for each case file"]
fn the_case_files_through_the_library() {
    let dir = std::env::var("H14_CASES").map_or_else(|_| fixtures_dir(), std::path::PathBuf::from);
    let cases = load_cases(&dir).expect("the case files load");
    let mut library = Library::new();
    let report = run(&mut library, &cases, "outside-h14");
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for case in &report.cases {
        let word = match &case.result {
            CaseResult::Pass => "pass",
            CaseResult::Fail { .. } => "fail",
            CaseResult::NotServed { .. } => "not served",
        };
        *counts.entry(word).or_default() += 1;
        println!("{word}: {}", case.name);
        if let CaseResult::Fail { step, reason } = &case.result {
            println!("    at step {step:?}: {reason}");
        }
    }
    println!("{counts:?}");
}

/// Puts a summary of each size of `H14_SIZES` (bytes, separated by commas) through both providers, with a writer
/// of `H14_WRITER` (`assistant` unless set), and prints what each answered: the sizes and writers a store takes.
#[test]
#[ignore = "an outside seat's prototype: it starts a fixture daemon"]
fn a_put_of_each_size_through_both_providers() {
    let sizes = std::env::var("H14_SIZES").unwrap_or_else(|_| "1024,524288,524289".to_owned());
    let writer = std::env::var("H14_WRITER").unwrap_or_else(|_| "assistant".to_owned());
    let mut scripted = ScriptedProvider::without_derived_source();
    let mut library = Library::new();
    let mut sides = [
        Side::open(&mut scripted, None, true),
        Side::open(&mut library, None, true),
    ];
    let workspace = Step::Workspace {
        name: "a".to_owned(),
        directory: None,
        existing_project: false,
        unresolved: false,
    };
    for side in &mut sides {
        side.step(0, &workspace);
    }
    for (at, size) in sizes.split(',').enumerate() {
        let bytes: usize = size.parse().expect("a size in bytes");
        let put = Step::Put {
            memory: format!("m{at}"),
            workspace: "a".to_owned(),
            category: "DECISION".to_owned(),
            summary: "x".repeat(bytes),
            rationale: String::new(),
            writer: writer.clone(),
            lineage: format!("l{at}"),
        };
        let answers: Vec<String> = (sides.iter_mut())
            .map(|side| {
                let answer = side.step(at + 1, &put);
                let error = side.errors.remove(&(at + 1)).unwrap_or_default();
                format!("{} {error}", word(&answer))
            })
            .collect();
        println!(
            "{bytes} bytes by {writer}: scripted: {} | library: {}",
            answers[0], answers[1]
        );
    }
}

/// Binds `H14_GATEWAYS` gateways (6 unless set) of one workspace one after another on both providers, with a put
/// ahead of each Bind where `H14_PUT_BETWEEN` is set, and prints each answer: how many bindings one store serves
/// at once.
#[test]
#[ignore = "an outside seat's prototype: it starts a fixture daemon"]
fn binds_in_a_row_through_both_providers() {
    let gateways: usize =
        std::env::var("H14_GATEWAYS").map_or(6, |count| count.parse().expect("a count"));
    let put_between = std::env::var("H14_PUT_BETWEEN").is_ok();
    let mut scripted = ScriptedProvider::without_derived_source();
    let mut library = Library::new();
    let mut sides = [
        Side::open(&mut scripted, None, true),
        Side::open(&mut library, None, true),
    ];
    let mut steps = vec![Step::Workspace {
        name: "a".to_owned(),
        directory: None,
        existing_project: false,
        unresolved: false,
    }];
    for number in 1..=gateways {
        if put_between {
            steps.push(Step::Put {
                memory: format!("m{number}"),
                workspace: "a".to_owned(),
                category: "DECISION".to_owned(),
                summary: "alpha".to_owned(),
                rationale: String::new(),
                writer: "assistant".to_owned(),
                lineage: format!("l{number}"),
            });
        }
        steps.push(Step::Bind {
            gateway: format!("g{number}"),
            workspace: "a".to_owned(),
            principal: "p".to_owned(),
            host_session: "s".to_owned(),
            versions: vec![1],
            sources: list(&["memory"]),
            operations: list(&["find", "read"]),
        });
    }
    for (at, step) in steps.iter().enumerate() {
        let answers: Vec<String> = (sides.iter_mut())
            .map(|side| {
                let answer = side.step(at, step);
                let error = side.errors.remove(&at).unwrap_or_default();
                format!("{} {error}", word(&answer))
            })
            .collect();
        let case = step.case_json();
        let kind = case
            .as_object()
            .and_then(|step| step.keys().next())
            .expect("a step's kind");
        println!(
            "step {at} {kind}: scripted: {} | library: {}",
            answers[0], answers[1]
        );
    }
}

/// A provider that answers as `inner` does with one planted defect: every Find result and every Read content
/// carries `label`, whatever caution the record has.
struct Relabeled<'a> {
    inner: &'a mut dyn Provider,
    label: Option<portable_contract::Label>,
}

impl Provider for Relabeled<'_> {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(
        &mut self,
        scan_bound: Option<u32>,
    ) -> Result<portable_conformance::Opened, ProviderError> {
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<portable_contract::BindAnswer, ProviderError> {
        self.inner.bind(gateway, request)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<portable_contract::FindAnswer, ProviderError> {
        let mut answer = self.inner.find(gateway, request)?;
        if let FindBody::Found { results, .. } = &mut answer.body {
            for result in results {
                result.label = self.label;
            }
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<portable_contract::ReadAnswer, ProviderError> {
        let mut answer = self.inner.read(gateway, request)?;
        if let ReadBody::Answered(ReadOutcome::Content { provenance, .. }) = &mut answer.body {
            provenance.label = self.label;
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
}

/// The result of each case of `cases` on `provider`, as one word and the failure's words.
fn results(provider: &mut dyn Provider, cases: &[portable_conformance::Case]) -> Vec<String> {
    (run(provider, cases, "outside-h14").cases.iter())
        .map(|case| match &case.result {
            CaseResult::Pass => "pass".to_owned(),
            CaseResult::Fail { step, reason } => {
                format!("fail at step {step:?}: {}", failure_words(reason))
            }
            CaseResult::NotServed { .. } => "not served".to_owned(),
        })
        .collect()
}

/// Runs the release's case files on each provider as it stands and with every label replaced by `disputed`, and
/// prints how many cases changed their result: a case file that held a label would change.
#[test]
#[ignore = "an outside seat's prototype: it starts one fixture daemon for each case file, twice"]
fn the_case_files_with_every_label_replaced() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let label = Some(portable_contract::Label::Disputed);
    let mut scripted = ScriptedProvider::new();
    let mut library = Library::new();
    let providers: [(&str, &mut dyn Provider); 2] = [
        ("scripted provider", &mut scripted),
        ("gateway library", &mut library),
    ];
    for (name, provider) in providers {
        let plain = results(&mut *provider, &cases);
        let relabeled = results(
            &mut Relabeled {
                inner: provider,
                label,
            },
            &cases,
        );
        let mut changed = 0;
        for (at, case) in cases.iter().enumerate() {
            if plain[at] != relabeled[at] {
                changed += 1;
                println!(
                    "{name}: {}\n    as it stands: {}\n    relabeled:    {}",
                    case.name, plain[at], relabeled[at]
                );
            }
        }
        let passed = plain.iter().filter(|result| *result == "pass").count();
        println!(
            "{name}: {} cases, {passed} pass as it stands, {changed} change their result with every label `disputed`",
            cases.len()
        );
    }
}

/// Runs the case files of `portable_gateway/differential/`, one for each class of difference a case file can
/// state, on both providers and prints each result. A file passes on one provider and fails on the other.
#[test]
#[ignore = "an outside seat's prototype: it starts one fixture daemon for each case file"]
fn the_classes_as_case_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/portable_gateway/differential");
    let cases = load_cases(&dir).expect("the case files load");
    let scripted = results(&mut ScriptedProvider::without_derived_source(), &cases);
    let library = results(&mut Library::new(), &cases);
    for (at, case) in cases.iter().enumerate() {
        println!(
            "{}\n    scripted provider: {}\n    gateway library:   {}",
            case.name, scripted[at], library[at]
        );
    }
}

/// A defect planted in a provider, to measure which check sees it: the case files, the generated sequences, both
/// or neither. Each breaks one sentence of the contract document and leaves the rest of the provider as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Defect {
    /// `changed` names the revision one correction behind the asked one, where the record was corrected at least
    /// twice, and not the current one.
    ChangedOneHop,
    /// A Read of the current key at an earlier revision answers the current content, where it is `changed`.
    StaleContent,
    /// A Find whose results reach its limit of three or more leaves out the last.
    DropsLastAtLimit,
    /// A Find with three or more results swaps the first two.
    SwapsTopTwo,
    /// A Find that the scan bound cuts reports `complete`.
    CompleteUnderBound,
    /// A Bind that names a directory with no statement reaches the project at that directory.
    DirectoryMaps,
    /// The expiry rule reads every category as a rejected approach.
    ExpiryForAnyCategory,
    /// A Read of an expired rejected approach answers `missing`.
    ExpiredReadsMissing,
    /// A Find keeps a result only where its text holds a word of the query in the query's own case.
    CaseSensitive,
    /// A gateway that is closed and bound again serves the workspace of its first binding.
    RebindKeepsFirst,
    /// A gateway whose Bind was refused answers its next Bind `already_bound`.
    RefusedBindBinds,
    /// A Find or a Read that carries another gateway's handle is served by that gateway's binding.
    ForeignHandleServes,
}

const DEFECTS: [Defect; 12] = [
    Defect::ChangedOneHop,
    Defect::StaleContent,
    Defect::DropsLastAtLimit,
    Defect::SwapsTopTwo,
    Defect::CompleteUnderBound,
    Defect::DirectoryMaps,
    Defect::ExpiryForAnyCategory,
    Defect::ExpiredReadsMissing,
    Defect::CaseSensitive,
    Defect::RebindKeepsFirst,
    Defect::RefusedBindBinds,
    Defect::ForeignHandleServes,
];

/// A provider that answers as `inner` does but for one planted defect.
struct Planted {
    inner: Box<dyn Provider>,
    defect: Defect,
    /// The revisions each key held, in order, and its current text.
    revisions: HashMap<String, Vec<u64>>,
    texts: HashMap<String, MemoryContent>,
    first_bind: HashMap<String, BindRequest>,
    refused: HashSet<String>,
    /// The gateway each handle was given to.
    handles: HashMap<String, String>,
}

impl Planted {
    fn new(inner: Box<dyn Provider>, defect: Defect) -> Self {
        Self {
            inner,
            defect,
            revisions: HashMap::new(),
            texts: HashMap::new(),
            first_bind: HashMap::new(),
            refused: HashSet::new(),
            handles: HashMap::new(),
        }
    }

    fn now_ms() -> u64 {
        let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        since.map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
    }

    /// The gateway a call goes to: the one whose binding holds the call's handle, under the defect that lets a
    /// foreign handle serve.
    fn served_by<'a>(&'a self, gateway: &'a str, handle: &str) -> &'a str {
        match self.handles.get(handle) {
            Some(holder) if self.defect == Defect::ForeignHandleServes => holder,
            _ => gateway,
        }
    }
}

impl Provider for Planted {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(
        &mut self,
        scan_bound: Option<u32>,
    ) -> Result<portable_conformance::Opened, ProviderError> {
        *self = Self::new(
            std::mem::replace(&mut self.inner, Box::new(ScriptedProvider::new())),
            self.defect,
        );
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let stored = self.inner.seed(statement)?;
        match (statement, &stored) {
            (Statement::Put { memory, .. }, Some(stored)) => {
                self.revisions
                    .insert(stored.key.clone(), vec![stored.revision]);
                self.texts
                    .insert(stored.key.clone(), memory.content.clone());
            }
            (
                Statement::Correct {
                    summary, rationale, ..
                },
                Some(stored),
            ) => {
                self.revisions
                    .entry(stored.key.clone())
                    .or_default()
                    .push(stored.revision);
                if let Some(text) = self.texts.get_mut(&stored.key) {
                    text.summary.clone_from(summary);
                    text.rationale.clone_from(rationale);
                }
            }
            _ => {}
        }
        Ok(stored)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<portable_contract::BindAnswer, ProviderError> {
        let mut sent = sent.clone();
        let asked = sent.request.clone();
        match self.defect {
            Defect::DirectoryMaps if asked.directory.is_some() => {
                sent.request.existing_project = true
            }
            Defect::RebindKeepsFirst => {
                if let Some(first) = self.first_bind.get(gateway) {
                    sent.request.workspace.clone_from(&first.workspace);
                    sent.request.directory.clone_from(&first.directory);
                    sent.request.existing_project = first.existing_project;
                }
            }
            Defect::RefusedBindBinds if self.refused.contains(gateway) => {
                return Ok(portable_contract::BindAnswer {
                    request_id: Some(asked.request_id),
                    body: BindBody::Refused {
                        refusal: portable_contract::Refusal::AlreadyBound,
                        versions: None,
                    },
                });
            }
            _ => {}
        }
        let mut answer = self.inner.bind(gateway, &sent)?;
        match &mut answer.body {
            BindBody::Bound { handle, scope, .. } => {
                self.handles.insert(handle.clone(), gateway.to_owned());
                self.first_bind
                    .entry(gateway.to_owned())
                    .or_insert(asked.clone());
                // The answer names the workspace the host asked for, whatever the defect bound.
                scope.workspace = asked.workspace;
            }
            BindBody::Refused { refusal, .. } => {
                if *refusal != portable_contract::Refusal::AlreadyBound {
                    self.refused.insert(gateway.to_owned());
                }
            }
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<portable_contract::FindAnswer, ProviderError> {
        let served_by = self.served_by(gateway, &sent.request.handle).to_owned();
        let mut answer = self.inner.find(&served_by, sent)?;
        let FindBody::Found { results, sources } = &mut answer.body else {
            return Ok(answer);
        };
        let limit = sent.request.limit as usize;
        match self.defect {
            Defect::DropsLastAtLimit if results.len() == limit && limit >= 3 => {
                results.pop();
            }
            Defect::SwapsTopTwo if results.len() >= 3 => results.swap(0, 1),
            Defect::CompleteUnderBound => {
                for report in sources {
                    if let portable_contract::Coverage::Partial { freshness, .. } = report.coverage
                    {
                        report.coverage = portable_contract::Coverage::Complete { freshness };
                    }
                }
            }
            Defect::ExpiryForAnyCategory => {
                let now = Self::now_ms();
                results.retain(|result| {
                    (self.texts.get(&result.key)).is_none_or(|text| {
                        !portable_contract::expired(
                            portable_contract::REJECTED_APPROACH,
                            &text.summary,
                            now,
                        )
                    })
                });
            }
            Defect::CaseSensitive => {
                let words: Vec<&str> = sent.request.query.split_whitespace().collect();
                results.retain(|result| {
                    (self.texts.get(&result.key)).is_none_or(|text| {
                        (words.iter()).any(|word| {
                            text.summary.contains(word) || text.rationale.contains(word)
                        })
                    })
                });
            }
            _ => {}
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<portable_contract::ReadAnswer, ProviderError> {
        let served_by = self.served_by(gateway, &sent.request.handle).to_owned();
        let mut answer = self.inner.read(&served_by, sent)?;
        let asked = &sent.request;
        match (&answer.body, self.defect) {
            (ReadBody::Answered(ReadOutcome::Changed { key, .. }), Defect::ChangedOneHop) => {
                let held = self.revisions.get(key).cloned().unwrap_or_default();
                if held.len() >= 3 && held.first() == Some(&asked.revision) {
                    let (key, revision) = (key.clone(), held[1]);
                    answer.body = ReadBody::Answered(ReadOutcome::Changed { key, revision });
                }
            }
            (ReadBody::Answered(ReadOutcome::Changed { key, revision }), Defect::StaleContent)
                if *key == asked.key =>
            {
                let mut again = sent.clone();
                again.request.revision = *revision;
                let request_id = answer.request_id.clone();
                answer = self.inner.read(&served_by, &again)?;
                answer.request_id = request_id;
            }
            (
                ReadBody::Answered(ReadOutcome::Content { content, .. }),
                Defect::ExpiredReadsMissing,
            ) if portable_contract::expired(
                &content.category,
                &content.summary,
                Self::now_ms(),
            ) =>
            {
                answer.body = ReadBody::Answered(ReadOutcome::Missing);
            }
            _ => {}
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.refused.remove(gateway);
        self.inner.close(gateway)
    }
}

/// Plants each defect of [`DEFECTS`], or the one `H14_DEFECT` names by its position, in the scripted provider
/// and prints what sees it: how many of the release's case files fail on the provider with the defect, how many
/// of the two case files of `portable_gateway/differential_gaps/`, and how many of the sequences of `H14_SEEDS`
/// end at a difference between it and the library, with the first such seed. The sequences run with the labels, the free writer and the over-bound text left out, the classes in
/// which the two providers differ with no defect planted.
#[test]
#[ignore = "an outside seat's prototype: it starts one fixture daemon for each generated sequence"]
fn planted_defects() {
    let (from, to) = seeds();
    let threads: u64 =
        std::env::var("H14_THREADS").map_or(4, |count| count.parse().expect("a count"));
    let only: Option<usize> = std::env::var("H14_DEFECT")
        .ok()
        .map(|at| at.parse().expect("a position"));
    let mask = Mask(
        list(&["free_writer", "long_text", "label"])
            .into_iter()
            .collect(),
        Pages(false),
        Extra::default(),
    );
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    // Two case files for the two defects that no case file of the release fails on.
    let gaps_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/portable_gateway/differential_gaps");
    let gaps = load_cases(&gaps_dir).expect("the gap case files load");
    let failing =
        |results: Vec<String>| (results.iter()).filter(|result| *result != "pass").count();
    println!(
        "the {} gap case files with no defect planted: {} fail on the scripted provider, {} on the library",
        gaps.len(),
        failing(results(&mut ScriptedProvider::new(), &gaps)),
        failing(results(&mut Library::new(), &gaps))
    );
    for (at, defect) in DEFECTS.into_iter().enumerate() {
        if only.is_some_and(|only| only != at) {
            continue;
        }
        let mut planted = Planted::new(Box::new(ScriptedProvider::new()), defect);
        let gaps_failing = failing(results(&mut planted, &gaps));
        let failing = (results(&mut planted, &cases).iter())
            .filter(|result| result.starts_with("fail"))
            .count();
        let scripted: Scripted = Arc::new(move || {
            Box::new(Planted::new(
                Box::new(ScriptedProvider::without_derived_source()),
                defect,
            ))
        });
        let outcomes = run_seeds(from, to, threads, &mask, false, &scripted);
        let differing: Vec<u64> = (outcomes.iter())
            .filter(|(_, outcome)| outcome.difference.is_some())
            .map(|(seed, _)| *seed)
            .collect();
        let first = (outcomes.iter())
            .find_map(|(_, outcome)| outcome.difference.as_ref())
            .map_or_else(String::new, |difference| {
                format!(", first seed {}: {}", difference.seed, difference.class)
            });
        println!(
            "{at:2} {defect:?}: {failing} of {} case files fail, {gaps_failing} of the {} gap case files; {} of {} sequences differ{first}",
            cases.len(),
            gaps.len(),
            differing.len(),
            outcomes.len()
        );
    }
}

/// Sends 100 Finds at each short deadline to the library, over three matching memories under a scan bound of
/// two (or with no bound where `H14_NO_BOUND` is set), and prints how many answers took each form: the forms a
/// deadline gives a Find whose scan has met its bound.
#[test]
#[ignore = "an outside seat's prototype: it starts a fixture daemon"]
fn a_deadline_behind_a_bounded_scan() {
    let scan_bound = std::env::var("H14_NO_BOUND").is_err().then_some(2);
    let mut library = Library::new();
    let mut side = Side::open(&mut library, scan_bound, false);
    let mut steps = vec![Step::Workspace {
        name: "a".to_owned(),
        directory: None,
        existing_project: false,
        unresolved: false,
    }];
    for name in ["one", "two", "three"] {
        steps.push(Step::Put {
            memory: name.to_owned(),
            workspace: "a".to_owned(),
            category: "DECISION".to_owned(),
            summary: format!("oscar {name}"),
            rationale: String::new(),
            writer: "assistant".to_owned(),
            lineage: name.to_owned(),
        });
    }
    steps.push(Step::Bind {
        gateway: "g".to_owned(),
        workspace: "a".to_owned(),
        principal: "p".to_owned(),
        host_session: "s".to_owned(),
        versions: vec![1],
        sources: list(&["memory"]),
        operations: list(&["find", "read"]),
    });
    for (at, step) in steps.iter().enumerate() {
        side.step(at, step);
    }
    for deadline_ms in SHORT_DEADLINES_MS.into_iter().chain([DEADLINE_MS]) {
        let find = Step::Find {
            gateway: "g".to_owned(),
            handle_of: None,
            query: "oscar".to_owned(),
            sources: list(&["memory"]),
            limit: 5,
            deadline_ms,
        };
        let mut forms: BTreeMap<String, usize> = BTreeMap::new();
        for _ in 0..100 {
            let answer = side.step(steps.len(), &find);
            let results = answer["results"].as_array().map_or(0, Vec::len);
            *forms
                .entry(format!("{} with {results} results", reports(&answer)))
                .or_default() += 1;
        }
        println!("deadline {deadline_ms} ms: {forms:?}");
    }
}
