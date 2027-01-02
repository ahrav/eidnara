//! Generated call sequences held to two providers at once: a seeded generator writes steps in the case format's
//! vocabulary, and a runner sends each step to two providers through the conformance crate's provider interface
//! alone and compares their answers once the values the contract leaves to a provider (handles, keys and revision
//! numbers) are replaced by the sequence's own names. Labels are compared.
//!
//! Two test roots include this file by its path: `portable_gateway.rs`, whose `planted.rs` holds the lane in memory
//! and whose `draws.rs` runs it on the gateway library in process with the draws a sequence can name, and
//! `portable_build.rs`, which holds it on a real build and compiles for Linux on x86-64 with glibc alone. `race.rs` of
//! the first takes the random source, the words and `sent` alone. So the
//! file reaches into neither root, and each of its public items serves `compare`, which both roots call.
//!
//! A sequence holds workspace statements (unmapped, mapped to an existing project, unresolved), puts, corrections,
//! retirements, Binds (some narrow, some of another version), closes, Finds and Reads (of the first pair, the latest
//! pair, a revision ahead and an unwritten key) on at most two gateways. Some set a scan bound of 1 to 4, and each
//! Find of such a sequence asks for more results than its bound; some lose the store once, and no write follows the
//! loss. The workspace ids carry the seed, so one real-build provider, which refuses an id stated twice over its
//! life, serves every sequence of a run.
//!
//! A seed names the same steps on every run, and the lane runs the seeds `0..SEQUENCES` in order each time, so a
//! seed that fails in memory fails again on the next run, and a rerun of the lane on a real build repeats its
//! seeds in their order. The generator draws no step that an entry of [`MASK`] names, and the runner fails a
//! sequence that holds one before either provider sees it; of two Bind answers it compares the capabilities listed for
//! `memory` alone, since two may list different sources, no other difference between two answers is filtered, and an answer that holds a provider's error fails the lane also where both providers give it. A sequence that names a
//! draw ([`Unmasked`]) holds the steps of that draw past the mask, and a call whose drawn deadline cut it may answer
//! what the deadline rules allow ([`cut`]); the generator's sequences name no draw. Two rules of the runner
//! stand beside the mask. It fails in the same way a sequence whose Find asks for no more results than its scan
//! bound: a provider that vouches for its results at the bound may answer such a Find `complete` and another
//! `partial` with `scan_bound`, and the contract allows both. It fails also a sequence with a scan bound that holds a
//! memory and a Find whose query has terms and none of them in that memory's text: a build counts the records that
//! hold a term it takes from the query against its bound, and the scripted provider every visible record, and the
//! contract allows both. The
//! generator gives every text and every query of such a sequence one word in common. And behind a gateway's first `unavailable` for the
//! lost store it closes that gateway on both providers and drops the handle it held, since a gateway of release 1
//! exits once its daemon is lost. A generated close of a gateway that no call started since its last close, as one
//! that rule ended, answers `closed already` and reaches neither provider, which closes only a gateway that a call
//! started and no close ended.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;

use portable_conformance::{
    BindCall, BindExpect, CloseCall, CorrectStatement, FindCall, FindExpect, KeyRef, Memory,
    NO_BINDING, Provider, ProviderError, PutStatement, ReadCall, ReadExpect, RetireStatement, Sent,
    Statement, Step, StoreState, Stored, UNWRITTEN_KEY, WorkspaceStatement, ahead_revision,
};
use portable_contract::{
    BindBody, BindRequest, Coverage, DEADLINE_MS, FindBody, FindRequest, HANDLE_BYTES, KEY_BYTES,
    MAX_LINEAGE_BYTES, MAX_REVISION, MAX_TEXT_FIELD_BYTES, MemoryContent, ReadBody, ReadOutcome,
    ReadRequest, matched_terms, query_terms,
};
use serde_json::{Map, Value, json};

/// How many sequences the lane runs: the seeds 0 to one less. The count is the smallest at which the lane in memory
/// sees each planted defect, rounded up to a multiple of 8, and its run on a real build stays within the ticket's
/// working budget of ten minutes of its CI job. A change to the generator's draws moves every seed, so it
/// measures the count again, and the counts of `draws.rs` beside it, whose draws build on these sequences.
pub const SEQUENCES: u64 = 24;

/// What the lane does not draw, and who owns the difference it would show.
pub struct Masked {
    pub not_drawn: &'static str,
    pub owner: &'static str,
    /// Whether a step is one the entry names, in a sequence with these draws.
    pub holds: fn(&Step, Unmasked) -> bool,
}

/// The store accepts these `writer` values.
const STORED_WRITERS: [&str; 4] = ["assistant", "memory_classifier", "model", "user"];

/// The generator uses the writers named in the release's case files and selects `user` with 30% probability per put.
const DRAWN_WRITERS: [&str; 2] = ["assistant", "user"];

/// The mask: the four kinds of step the lane leaves out, each with its owner.
pub const MASK: [Masked; 4] = [
    Masked {
        not_drawn: "a writer word the product's store refuses",
        owner: "the rule that shared case files name words the product stores",
        holds: |step, _| matches!(step, Step::Put(put) if !STORED_WRITERS.contains(&put.writer.as_str())),
    },
    Masked {
        not_drawn: "a text field over its bound",
        owner: "the contract document's sentence that a provider serves no record whose field falls outside its \
                bound, where a build's store refuses the put",
        holds: |step, _| match step {
            Step::Put(put) => {
                [&put.category, &put.summary, &put.rationale]
                    .iter()
                    .any(|text| text.len() > MAX_TEXT_FIELD_BYTES)
                    || put.lineage.len() > MAX_LINEAGE_BYTES
            }
            Step::Correct(correct) => {
                correct.summary.len() > MAX_TEXT_FIELD_BYTES
                    || correct.rationale.len() > MAX_TEXT_FIELD_BYTES
            }
            _ => false,
        },
    },
    Masked {
        not_drawn: "a statement that puts a caution on a memory or hides one",
        owner: "the wait for a route by which a test brings a real build to either",
        holds: |step, unmasked| match step {
            Step::Caution(_) => !unmasked.cautions,
            Step::Hide(_) => true,
            _ => false,
        },
    },
    Masked {
        not_drawn: "a deadline below the contract's longest",
        owner: "the scripted provider, which holds no request to a deadline",
        holds: |step, unmasked| match step {
            _ if unmasked.deadlines => false,
            Step::Find(find) => find.deadline_ms < DEADLINE_MS.1,
            Step::Read(read) => read.deadline_ms < DEADLINE_MS.1,
            _ => false,
        },
    },
];

/// SplitMix64: one word of state, so a seed names its whole sequence.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }

    pub fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }

    pub fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}

/// A generated sequence: the scan bound its store opens with, its steps, and the draws it names.
#[derive(Debug, Clone, PartialEq)]
pub struct Sequence {
    pub scan_bound: Option<u32>,
    pub steps: Vec<Step>,
    pub unmasked: Unmasked,
}

/// The draws a sequence names, each of which lets its own steps through [`MASK`]. The generator names none, so its
/// sequences are held to the whole mask.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Unmasked {
    /// Cautions, on two providers that take one. A hide stays masked.
    pub cautions: bool,
    /// Deadlines below the longest, on a first provider that holds no request to one: the second provider's answer
    /// is taken where it is the first's or one the deadline rules allow ([`cut`]).
    pub deadlines: bool,
}

/// PC5: whether the deadline rules allow `got` for a call with a deadline below the longest, where `exact` is its
/// answer with time to spare: a Find with no results whose every source reports `unavailable` or `partial` with the gap
/// `deadline` where it was searched, or what `exact` reports, and a Read that is not denied and answers
/// `unavailable`. A report of `complete` beside no results is taken only where `exact` holds no result either, and the
/// gap `deadline` only for a query with a term, since a source reads no page for another.
pub fn cut(step: &Step, exact: &Value, got: &Value) -> bool {
    match step {
        Step::Find(find) if find.deadline_ms < DEADLINE_MS.1 => {
            let none = json!([]);
            let paged = !query_terms(&find.query).is_empty();
            let (Some(whole), Some(reports)) =
                (exact["sources"].as_array(), got["sources"].as_array())
            else {
                return false;
            };
            let allowed = |(whole, report): (&Value, &Value)| {
                // A look for a waiting message that the deadline cut says that it could not tell.
                let [mut whole, mut report] = [whole.clone(), report.clone()];
                for report in [&mut whole, &mut report] {
                    report.as_object_mut().map(|it| it.remove("waiting"));
                }
                let source = &whole["source"];
                let searched = ["complete", "partial"]
                    .map(Value::from)
                    .contains(&whole["outcome"]);
                let lost = json!({"source": source, "outcome": "unavailable"});
                let late = json!({"source": source, "outcome": "partial", "gap": "deadline", "freshness": "current"});
                (searched && (report == lost || (paged && report == late)))
                    || (whole == report
                        && (exact["results"] == none || whole["outcome"] != "complete"))
            };
            got["results"] == none
                && whole.len() == reports.len()
                && whole.iter().zip(reports).all(allowed)
        }
        Step::Read(read) if read.deadline_ms < DEADLINE_MS.1 => {
            let outcome = &exact["outcome"]["outcome"];
            outcome.is_string()
                && outcome != "denied"
                && *got == json!({"outcome": {"outcome": "unavailable"}})
        }
        _ => false,
    }
}

/// The words a generated text and query draw. None of them, and not [`SHARED`], is a stop word, which the gateway may
/// leave out of a query's terms and the scripted provider counts.
const WORDS: [&str; 8] = [
    "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel",
];

/// An instant long past and the contract's last instant, as an `Expires at` line counts them.
pub const EXPIRIES: [&str; 2] = ["1000000000000", "9007199254740991"];

pub fn words(rng: &mut Rng, fewest: usize, most: usize) -> String {
    let count = fewest + rng.below(most - fewest + 1);
    let chosen: Vec<&str> = (0..count).map(|_| rng.pick(&WORDS)).collect();
    chosen.join(" ")
}

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|&item| item.to_owned()).collect()
}

/// A put's category, summary and rationale. One summary in five carries the lines of a rejected approach with an
/// expiry, and two in five of those belong to a decision, which no expiry hides, so that a decision that carries a
/// past expiry line is drawn often.
fn text(rng: &mut Rng) -> (String, String, String) {
    let rationale = words(rng, 0, 2);
    if rng.chance(20) {
        let category = if rng.chance(60) {
            "REJECTED_APPROACH"
        } else {
            "DECISION"
        };
        let expires = if rng.chance(70) {
            EXPIRIES[0]
        } else {
            EXPIRIES[1]
        };
        let summary = format!(
            "Trigger: {}\nRejected strategy: retry the step\nRejection reason: it loops\nExpires at: {expires}",
            words(rng, 1, 2)
        );
        return (category.to_owned(), summary, rationale);
    }
    let category = if rng.chance(85) {
        "DECISION"
    } else {
        "PATTERN"
    };
    (category.to_owned(), words(rng, 1, 3), rationale)
}

/// A query of one to three words; about one in seven is one word in capitals, which matches as the word does.
fn query(rng: &mut Rng) -> String {
    if rng.chance(15) {
        return rng.pick(&WORDS).to_uppercase();
    }
    words(rng, 1, 3)
}

/// The word every text and every query of a sequence with a scan bound holds, and none of another sequence.
const SHARED: &str = "india";

/// `words` with [`SHARED`] behind them where the sequence carries a scan bound.
fn shared(words: String, bounded: bool) -> String {
    if bounded {
        format!("{words} {SHARED}")
    } else {
        words
    }
}

fn workspace(
    name: &str,
    directory: Option<&str>,
    existing_project: bool,
    unresolved: bool,
) -> Step {
    Step::Workspace(WorkspaceStatement {
        name: name.to_owned(),
        directory: directory.map(str::to_owned),
        existing_project,
        unresolved,
        without_repository: false,
    })
}

/// What the generator keeps of a memory it put.
struct Drawn {
    name: String,
    workspace: &'static str,
    corrections: usize,
    live: bool,
}

/// The other of the two gateways.
fn other(gateway: &'static str) -> &'static str {
    if gateway == "g1" { "g2" } else { "g1" }
}

/// The sequence of `seed`: two unmapped workspaces, one of them naming a directory in half of the sequences, and in
/// half two workspaces mapped to existing projects, at times with one whose directory does not resolve; then 14 to
/// 31 steps drawn by fixed weights. Two rare states are drawn more often: a second correction of one memory, with a
/// Read of its first pair, and a decision that carries a past expiry line ([`text`]); and a Read of a retired memory
/// of the binding's workspace is drawn on purpose.
pub fn generate(seed: u64) -> Sequence {
    let mut rng = Rng(seed);
    let mut steps = vec![workspace("a", None, false, false)];
    steps.push(workspace("b", rng.chance(50).then_some("d1"), false, false));
    let (mut writable, mut bindable) = (vec!["a", "b"], vec!["a", "b"]);
    if rng.chance(50) {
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
    let scan_bound = rng.chance(25).then(|| 1 + rng.below(4) as u32);
    let length = 14 + rng.below(18);
    let lost_at = rng
        .chance(15)
        .then(|| (length * (60 + rng.below(40)) / 100).min(length - 2));
    let mut lost = false;
    let mut puts: Vec<Drawn> = Vec::new();
    // The gateways a call started and no close ended, and the workspace of each Bind the store accepts.
    let mut started: Vec<String> = Vec::new();
    let mut bound: HashMap<&str, &str> = HashMap::new();
    for position in 0..length {
        if lost_at == Some(position) {
            lost = true;
            steps.push(Step::Store(StoreState::Unavailable));
            continue;
        }
        let mut gateway = rng.pick(&["g1", "g2"]);
        // A call drawn to a gateway with no binding moves to the other in three cases of four, where that one holds a
        // binding.
        if !bound.contains_key(gateway) && bound.contains_key(other(gateway)) && rng.chance(75) {
            gateway = other(gateway);
        }
        // Another gateway's handle goes only where that gateway holds a binding: behind the loss the runner ends a
        // gateway the generator cannot tell of, so the draw is made and left unused there.
        let foreign = rng.chance(10) && !lost && bound.contains_key(other(gateway));
        let handle_of = foreign.then(|| other(gateway).to_owned());
        let live: Vec<usize> = (0..puts.len()).filter(|&at| puts[at].live).collect();
        let roll = rng.below(100);
        let both_bound = bound.contains_key(gateway) && bound.contains_key(other(gateway));
        let step = match roll {
            _ if !lost && (roll < 22 || (position * 3 < length && roll < 40)) => {
                let name = format!("k{}", puts.len() + 1);
                // Half of the puts go to the workspace the gateway is bound to, where it is bound.
                let workspace = match bound.get(gateway) {
                    Some(&workspace) if rng.chance(50) => workspace,
                    _ => rng.pick(&writable),
                };
                let (category, summary, rationale) = text(&mut rng);
                let writer = DRAWN_WRITERS[usize::from(rng.chance(30))];
                puts.push(Drawn {
                    name: name.clone(),
                    workspace,
                    corrections: 0,
                    live: true,
                });
                Step::Put(PutStatement {
                    lineage: format!("l-{name}"),
                    memory: name,
                    workspace: workspace.to_owned(),
                    category,
                    summary,
                    rationale: shared(rationale, scan_bound.is_some()),
                    writer: writer.to_owned(),
                    author: None,
                    own: false,
                })
            }
            _ if !lost && roll < 40 && !live.is_empty() => {
                let corrected: Vec<usize> = (live.iter().copied())
                    .filter(|&at| puts[at].corrections > 0)
                    .collect();
                if rng.chance(65) {
                    // Half of the corrections take a memory corrected before, so a second correction is drawn often.
                    let at = if !corrected.is_empty() && rng.chance(50) {
                        rng.pick(&corrected)
                    } else {
                        rng.pick(&live)
                    };
                    puts[at].corrections += 1;
                    Step::Correct(CorrectStatement {
                        memory: puts[at].name.clone(),
                        summary: words(&mut rng, 1, 3),
                        rationale: shared(words(&mut rng, 0, 2), scan_bound.is_some()),
                    })
                } else {
                    let at = rng.pick(&live);
                    puts[at].live = false;
                    Step::Retire(RetireStatement {
                        memory: puts[at].name.clone(),
                    })
                }
            }
            _ if (40..52).contains(&roll) && (!both_bound || rng.chance(25))
                || (!lost && position >= 3 && bound.is_empty()) =>
            {
                // A Bind goes to a gateway with no binding, where one has none, but for one in ten.
                let free = if bound.contains_key(gateway) && rng.chance(90) {
                    other(gateway)
                } else {
                    gateway
                };
                let workspace = rng.pick(&bindable);
                let versions = match rng.below(20) {
                    0 => vec![3],
                    1 => vec![4, 3],
                    2 | 3 => vec![2, 1],
                    _ => vec![1],
                };
                // The store accepts a Bind ahead of the loss that offers version 1 and names a workspace that resolves,
                // on a gateway that holds no binding.
                if versions.contains(&1) && workspace != "x" && !lost && !bound.contains_key(free) {
                    bound.insert(free, workspace);
                }
                Step::Bind(BindCall {
                    gateway: free.to_owned(),
                    workspace: workspace.to_owned(),
                    principal: rng.pick(&["p1", "p2"]).to_owned(),
                    host_session: rng.pick(&["s1", "s2"]).to_owned(),
                    versions,
                    sources: list(match rng.below(20) {
                        0 => &["derived"],
                        1 => &["other"],
                        2 => &["memory", "derived"],
                        _ => &["memory"],
                    }),
                    operations: list(match rng.below(20) {
                        0 => &["find"],
                        1 => &["read"],
                        _ => &["find", "read"],
                    }),
                    extra: Map::new(),
                    expect: BindExpect::Bound {
                        version: None,
                        retention: BTreeMap::new(),
                        unsupported: Vec::new(),
                    },
                })
            }
            _ if (52..56).contains(&roll) && !started.is_empty() => {
                let closed = started.remove(rng.below(started.len()));
                bound.remove(closed.as_str());
                Step::Close(CloseCall { gateway: closed })
            }
            _ if roll < 80 || puts.is_empty() => Step::Find(FindCall {
                gateway: gateway.to_owned(),
                query: shared(query(&mut rng), scan_bound.is_some()),
                sources: list(match rng.below(20) {
                    0 => &["memory", "other"],
                    1 => &["derived"],
                    _ => &["memory"],
                }),
                // Above the sequence's scan bound, where it carries one: at or under it two providers may differ.
                limit: if rng.chance(10) {
                    32
                } else {
                    1 + rng.below(5) as u32
                }
                .max(scan_bound.map_or(0, |rows| rows + 1)),
                deadline_ms: DEADLINE_MS.1,
                candidates: None,
                handle_of,
                extra: Map::new(),
                name: None,
                expect: FindExpect::default(),
            }),
            _ => {
                // Two Reads in three ask for a memory of the workspace the gateway is bound to, where it holds one.
                let near: Vec<usize> = (0..puts.len())
                    .filter(|&at| bound.get(gateway) == Some(&puts[at].workspace))
                    .collect();
                let twice: Vec<usize> = (near.iter().copied())
                    .filter(|&at| puts[at].corrections >= 2)
                    .collect();
                let retired: Vec<usize> = (near.iter().copied())
                    .filter(|&at| !puts[at].live)
                    .collect();
                let key = if !twice.is_empty() && rng.chance(40) {
                    KeyRef::First(puts[rng.pick(&twice)].name.clone())
                } else if !retired.is_empty() && rng.chance(25) {
                    // A retired memory of the binding's workspace, which reads as missing.
                    KeyRef::Latest(puts[rng.pick(&retired)].name.clone())
                } else {
                    let at = if !near.is_empty() && rng.chance(67) {
                        rng.pick(&near)
                    } else {
                        rng.below(puts.len())
                    };
                    let memory = puts[at].name.clone();
                    match rng.below(10) {
                        0 => KeyRef::Unwritten,
                        1 | 2 => KeyRef::First(memory),
                        3 => KeyRef::Ahead(memory),
                        _ => KeyRef::Latest(memory),
                    }
                };
                Step::Read(ReadCall {
                    gateway: gateway.to_owned(),
                    source: (if rng.chance(8) { "derived" } else { "memory" }).to_owned(),
                    key,
                    deadline_ms: DEADLINE_MS.1,
                    handle_of,
                    extra: Map::new(),
                    name: None,
                    expect: ReadExpect::default(),
                })
            }
        };
        if let Some(gateway) = starts(&step)
            && !started.contains(gateway)
        {
            started.push(gateway.clone());
        }
        steps.push(step);
    }
    Sequence {
        scan_bound,
        steps,
        unmasked: Unmasked::default(),
    }
}

fn starts(step: &Step) -> Option<&String> {
    match step {
        Step::Bind(BindCall { gateway, .. })
        | Step::Find(FindCall { gateway, .. })
        | Step::Read(ReadCall { gateway, .. }) => Some(gateway),
        _ => None,
    }
}

/// One provider as a sequence drives it, with what it gave for the sequence's names.
struct Side<'a> {
    provider: &'a mut dyn Provider,
    seed: u64,
    root: String,
    /// The id, the directory and the statement each workspace of the sequence was given.
    workspaces: HashMap<String, (String, Option<String>, bool)>,
    /// The pairs the provider returned for each memory, the put's first, and the memory each key names.
    pairs: HashMap<String, Vec<Stored>>,
    names: HashMap<String, String>,
    handles: HashMap<String, String>,
    requests: u64,
    store_lost: bool,
    /// The gateway of the last call, where its answer found the store lost.
    lost_on: Option<String>,
    /// The gateways a call started and no close ended.
    started: HashSet<String>,
}

/// `request` as the runner sends it, with no member beyond the contract's.
pub fn sent<T>(request: T) -> Sent<T> {
    let extra = Map::new();
    Sent { request, extra }
}

fn failed(error: &ProviderError) -> Value {
    json!({"provider_error": error.0})
}

fn unechoed(answered: Option<&str>, sent: &str) -> Option<Value> {
    (answered != Some(sent)).then(|| {
        failed(&ProviderError(format!(
            "the answer's request id is {answered:?}, not {sent:?}"
        )))
    })
}

impl<'a> Side<'a> {
    fn open(
        provider: &'a mut dyn Provider,
        seed: u64,
        scan_bound: Option<u32>,
    ) -> Result<Self, Value> {
        let root = provider
            .open(scan_bound)
            .map_err(|error| failed(&error))?
            .root;
        Ok(Self {
            provider,
            seed,
            root,
            workspaces: HashMap::new(),
            pairs: HashMap::new(),
            names: HashMap::new(),
            handles: HashMap::new(),
            requests: 0,
            store_lost: false,
            lost_on: None,
            started: HashSet::new(),
        })
    }

    fn request_id(&mut self) -> String {
        self.requests += 1;
        format!("r{}", self.requests)
    }

    /// The handle of the gateway's binding, or one that names no binding.
    fn handle(&self, gateway: &str) -> String {
        (self.handles.get(gateway)).map_or_else(|| NO_BINDING.to_owned(), Clone::clone)
    }

    /// The memory a key names, in the sequence's names, or the key itself where the provider never returned it, so
    /// that two keys the providers never returned stay apart.
    fn memory(&self, key: &str) -> Value {
        (self.names.get(key)).map_or_else(|| json!({"unknown_key": key}), |name| json!(name))
    }

    /// The place of `revision` among the pairs the provider returned for the memory `key` names, 0 for the put's, or
    /// the revision itself where the provider never returned it.
    fn version(&self, key: &str, revision: u64) -> Value {
        (self.names.get(key))
            .and_then(|name| self.pairs.get(name))
            .and_then(|pairs| pairs.iter().position(|pair| pair.revision == revision))
            .map_or_else(|| json!({"unknown_revision": revision}), |at| json!(at))
    }

    fn latest(&self, memory: &str) -> Option<Stored> {
        self.pairs
            .get(memory)
            .and_then(|pairs| pairs.last())
            .cloned()
    }

    /// Seeds a put or a correction of `memory`. `key_kept` is true for the first pair of `memory` and for a pair
    /// under that first pair's key, and `revision_new` is true for a revision `memory` has not held. The provider
    /// must return a pair whose key length lies in `KEY_BYTES.0..=KEY_BYTES.1` and whose revision is at most
    /// `MAX_REVISION`. Within the sequence, each key identifies only one memory. `stored` reports a provider error
    /// for any violation.
    fn stored(&mut self, memory: &str, statement: &Statement) -> Value {
        match self.provider.seed(statement) {
            Ok(Some(stored))
                if (KEY_BYTES.0..=KEY_BYTES.1).contains(&stored.key.len())
                    && stored.revision <= MAX_REVISION
                    && (self.names.get(&stored.key)).is_none_or(|named| named == memory) =>
            {
                let pairs = self.pairs.entry(memory.to_owned()).or_default();
                let kept = pairs.first().is_none_or(|first| first.key == stored.key);
                let fresh = pairs.iter().all(|pair| pair.revision != stored.revision);
                pairs.push(stored.clone());
                self.names.insert(stored.key, memory.to_owned());
                json!({"stored": {"key_kept": kept, "revision_new": fresh}})
            }
            Ok(_) => failed(&ProviderError(
                "a put or a correction stored no pair within the contract's bounds and under its own key".into(),
            )),
            Err(error) => failed(&error),
        }
    }

    /// Seeds a statement that returns no pair; one that returns a pair is a provider's error.
    fn stated(&mut self, statement: &Statement) -> Value {
        match self.provider.seed(statement) {
            Ok(None) => json!("stated"),
            Ok(Some(_)) => failed(&ProviderError(
                "a statement of no memory stored a pair".into(),
            )),
            Err(error) => failed(&error),
        }
    }

    /// `close` calls `provider.close` for a gateway in `started` and returns `closed already` for any other.
    fn close(&mut self, gateway: &str) -> Value {
        if !self.started.remove(gateway) {
            return json!("closed already");
        }
        match self.provider.close(gateway) {
            Ok(()) => json!("closed"),
            Err(error) => failed(&error),
        }
    }
}

impl Side<'_> {
    /// Sends `step` and answers what the provider gave, in the sequence's names.
    fn step(&mut self, step: &Step) -> Value {
        self.lost_on = None;
        if let Some(gateway) = starts(step) {
            self.started.insert(gateway.clone());
        }
        match step {
            Step::Workspace(statement) => {
                let id = format!("seq{}-{}", self.seed, statement.name);
                let directory =
                    (statement.directory.as_ref()).map(|name| format!("{}/{name}", self.root));
                let entry = (id.clone(), directory.clone(), statement.existing_project);
                self.workspaces.insert(statement.name.clone(), entry);
                self.stated(&Statement::Workspace {
                    workspace: id,
                    directory,
                    existing_project: statement.existing_project,
                    resolves: !statement.unresolved,
                    has_repository: !statement.without_repository,
                })
            }
            Step::Put(put) => {
                let workspace = self.workspaces[&put.workspace].0.clone();
                let content = MemoryContent {
                    category: put.category.clone(),
                    summary: put.summary.clone(),
                    rationale: put.rationale.clone(),
                };
                let memory = Memory {
                    content,
                    writer: put.writer.clone(),
                    lineage: put.lineage.clone(),
                    author: put.author.clone(),
                    own: put.own,
                };
                self.stored(&put.memory, &Statement::Put { workspace, memory })
            }
            Step::Correct(correct) => {
                let Stored { key, revision } =
                    self.latest(&correct.memory).expect("a stored memory");
                let statement = Statement::Correct {
                    key,
                    revision,
                    summary: correct.summary.clone(),
                    rationale: correct.rationale.clone(),
                };
                self.stored(&correct.memory, &statement)
            }
            Step::Retire(retire) => {
                let Stored { key, revision } =
                    self.latest(&retire.memory).expect("a stored memory");
                self.stated(&Statement::Retire { key, revision })
            }
            Step::Store(state) => match self.provider.set_store(state) {
                Ok(()) => {
                    self.store_lost |= matches!(state, StoreState::Unavailable);
                    json!("set")
                }
                Err(error) => failed(&error),
            },
            Step::Bind(bind) => self.bind(bind),
            Step::Find(find) => self.find(find),
            Step::Read(read) => self.read(read),
            Step::Close(close) => self.close(&close.gateway),
            Step::Caution(stated) => {
                let Stored { key, revision } =
                    self.latest(&stated.memory).expect("a stored memory");
                let caution = stated.caution;
                self.stated(&Statement::Caution {
                    key,
                    revision,
                    caution,
                })
            }
            Step::Hide(_) => unreachable!("the mask holds every hide"),
            Step::Erase(_) | Step::Delete(_) => unreachable!("no sequence draws an operator's act"),
            Step::Reach(_) | Step::End(_) | Step::Write(_) => {
                unreachable!("no sequence draws a `reach`, an `end` or a `write`")
            }
            Step::Capture(_) | Step::Lapse(_) => {
                unreachable!("no sequence draws a `capture`")
            }
        }
    }

    fn bind(&mut self, bind: &BindCall) -> Value {
        let (workspace, directory, existing_project) = self.workspaces[&bind.workspace].clone();
        let request_id = self.request_id();
        let request = BindRequest {
            request_id: request_id.clone(),
            versions: bind.versions.clone(),
            workspace,
            principal: bind.principal.clone(),
            host_session: bind.host_session.clone(),
            sources: bind.sources.clone(),
            operations: bind.operations.clone(),
            directory,
            existing_project,
        };
        let sent = sent(request);
        let answer = match self.provider.bind(&bind.gateway, &sent) {
            Ok(answer) => answer,
            Err(error) => return failed(&error),
        };
        if let Some(error) = unechoed(answer.request_id.as_deref(), &request_id) {
            return error;
        }
        match answer.body {
            BindBody::Bound {
                version,
                handle,
                mut capabilities,
                unsupported,
                scope,
            } => {
                // Two providers may list different sources, so they are compared in what they list for `memory`.
                capabilities.retain(|capability| capability.source == "memory");
                let (fewest, most) = HANDLE_BYTES;
                if !(fewest..=most).contains(&handle.len()) {
                    return failed(&ProviderError(format!(
                        "the binding's handle holds {} bytes, outside HANDLE_BYTES, {fewest} to {most}",
                        handle.len()
                    )));
                }
                self.handles.insert(bind.gateway.clone(), handle);
                json!({"bound": {"version": version, "capabilities": capabilities, "unsupported": unsupported,
                    "scope": scope}})
            }
            BindBody::Refused { refusal, versions } => {
                json!({"refused": refusal, "versions": versions})
            }
        }
    }

    fn find(&mut self, find: &FindCall) -> Value {
        let request_id = self.request_id();
        let request = FindRequest {
            request_id: request_id.clone(),
            handle: self.handle(find.handle_of.as_ref().unwrap_or(&find.gateway)),
            query: find.query.clone(),
            sources: find.sources.clone(),
            limit: find.limit,
            deadline_ms: find.deadline_ms,
            candidates: find.candidates.clone(),
        };
        let sent = sent(request);
        let answer = match self.provider.find(&find.gateway, &sent) {
            Ok(answer) => answer,
            Err(error) => return failed(&error),
        };
        if let Some(error) = unechoed(answer.request_id.as_deref(), &request_id) {
            return error;
        }
        match answer.body {
            FindBody::Refused { refusal } => json!({"refused": refusal}),
            FindBody::Found { results, sources } => {
                // A query with no term answers `complete` of a lost store, and the runner asks the provider that
                // holds no request to a deadline, so an `unavailable` source read the lost store.
                if self.store_lost
                    && (sources.iter()).any(|report| report.coverage == Coverage::Unavailable)
                {
                    self.lost_on = Some(find.gateway.clone());
                }
                let results: Vec<Value> = (results.iter())
                    .map(|result| {
                        json!({"source": result.source, "memory": self.memory(&result.key),
                            "version": self.version(&result.key, result.revision), "label": result.label,
                            "provenance": result.provenance})
                    })
                    .collect();
                json!({"results": results, "sources": sources})
            }
        }
    }

    fn read(&mut self, read: &ReadCall) -> Value {
        let latest = |memory: &String| self.latest(memory).expect("a stored memory");
        let (key, revision) = match &read.key {
            KeyRef::Unwritten => {
                let unwritten = std::iter::once(UNWRITTEN_KEY.to_owned())
                    .chain((1..).map(|n| format!("{UNWRITTEN_KEY}-{n}")))
                    .find(|key| !self.names.contains_key(key))
                    .expect("a sequence holds finitely many keys");
                (unwritten, 0)
            }
            KeyRef::First(memory) => {
                let first = &self.pairs[memory][0];
                (first.key.clone(), first.revision)
            }
            KeyRef::Latest(memory) => {
                let Stored { key, revision } = latest(memory);
                (key, revision)
            }
            KeyRef::Ahead(memory) => {
                let Stored { key, revision } = latest(memory);
                let held: Vec<u64> = self.pairs[memory]
                    .iter()
                    .map(|pair| pair.revision)
                    .collect();
                (key, ahead_revision(revision, &held))
            }
            // The host's own pair goes out as the case writes it, to both providers alike.
            KeyRef::Host(pair) => (pair.key.clone(), pair.revision),
        };
        let request_id = self.request_id();
        let request = ReadRequest {
            request_id: request_id.clone(),
            handle: self.handle(read.handle_of.as_ref().unwrap_or(&read.gateway)),
            source: read.source.clone(),
            key,
            revision,
            deadline_ms: read.deadline_ms,
        };
        let sent = sent(request);
        let answer = match self.provider.read(&read.gateway, &sent) {
            Ok(answer) => answer,
            Err(error) => return failed(&error),
        };
        if let Some(error) = unechoed(answer.request_id.as_deref(), &request_id) {
            return error;
        }
        let outcome = match answer.body {
            ReadBody::Refused { refusal } => return json!({"refused": refusal}),
            ReadBody::Answered(outcome) => outcome,
        };
        let answered = match outcome {
            ReadOutcome::Content {
                revision: at,
                content,
                provenance,
            } => {
                let version = self.version(&sent.request.key, at);
                json!({"outcome": "content", "version": version, "text": content, "provenance": provenance})
            }
            ReadOutcome::Changed { key, revision: at } => {
                json!({"outcome": "changed", "memory": self.memory(&key), "version": self.version(&key, at)})
            }
            ReadOutcome::Unavailable if self.store_lost => {
                self.lost_on = Some(read.gateway.clone());
                json!(outcome)
            }
            outcome => json!(outcome),
        };
        json!({"outcome": answered})
    }
}

/// A step as a case file holds it, a call without the expectation the case format asks of it.
fn printed(step: &Step) -> Value {
    let mut value = serde_json::to_value(step).expect("a step encodes");
    if let Some(call) = value
        .as_object_mut()
        .and_then(|step| step.values_mut().next())
    {
        call.as_object_mut().map(|call| call.remove("expect"));
    }
    value
}

/// The sequence as the steps of a case file, as the providers saw it: its calls without the expectation the case
/// format asks of them, each close of `closed`, which the runner made, behind the step it followed, and no generated
/// close of a gateway that no call started since its last close, which reached neither provider.
pub fn case_json(seed: u64, sequence: &Sequence, closed: &[(usize, String)]) -> Value {
    let (mut steps, mut started) = (Vec::new(), HashSet::new());
    for (at, step) in sequence.steps.iter().enumerate() {
        started.extend(starts(step).map(String::as_str));
        if !matches!(step, Step::Close(close) if !started.remove(close.gateway.as_str())) {
            steps.push(printed(step));
        }
        for (_, gateway) in closed.iter().filter(|(behind, _)| *behind == at) {
            started.remove(gateway.as_str());
            let gateway = gateway.clone();
            steps.push(printed(&Step::Close(CloseCall { gateway })));
        }
    }
    let mut case = json!({"name": format!("generated sequence {seed}"), "steps": steps});
    if let Some(rows) = sequence.scan_bound {
        case["scan_bound"] = json!(rows);
    }
    case
}

/// Where two providers first answered a sequence differently.
#[derive(Debug)]
pub struct Difference {
    pub seed: u64,
    /// The step, or `None` for the open of the sequence's store.
    pub step: Option<usize>,
    /// The runner reports a step-answer mismatch, an error from either provider, or a close failure.
    pub what: &'static str,
    /// Each provider's build identity and its answer.
    pub answers: [(String, Value); 2],
    pub sequence: Sequence,
    /// The gateways the runner closed behind the loss up to the step, each with the step it closed behind.
    pub closed: Vec<(usize, String)>,
}

impl Difference {
    /// The steps that ran, up to the one that differs, as [`case_json`] prints them, so that the first provider
    /// answered each printed step; every step where no store opened.
    pub fn case(&self) -> Value {
        let ran = self.step.map_or(usize::MAX, |at| at + 1);
        let mut cut = self.sequence.clone();
        cut.steps.truncate(ran);
        case_json(self.seed, &cut, &self.closed)
    }
}

impl fmt::Display for Difference {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let step = self.step.map_or_else(
            || "the open of its store".to_owned(),
            |at| format!("step {at}"),
        );
        writeln!(
            formatter,
            "sequence {} differs at {step}, in {}:",
            self.seed, self.what
        )?;
        if let Some(at) = self.step {
            let step = printed(&self.sequence.steps[at]);
            writeln!(formatter, "  the step: {step}")?;
        }
        for (identity, answer) in &self.answers {
            writeln!(formatter, "  {identity}: {answer}")?;
        }
        for (at, gateway) in &self.closed {
            writeln!(
                formatter,
                "  the runner closed {gateway:?} behind step {at}"
            )?;
        }
        let case = serde_json::to_string_pretty(&self.case()).expect("a case encodes");
        write!(
            formatter,
            "the steps that ran as the steps of a case file, each call without its expectation and each close of the \
             runner's behind the step it followed:\n{case}"
        )
    }
}

/// What two providers answered alike: the first provider's answers, one for each step, and the gateways the runner
/// closed behind the loss, each with the step it closed behind.
pub type Agreed = (Vec<Value>, Vec<(usize, String)>);

/// Runs the sequence of `seed` on both providers, each on a store it opens for the sequence, and returns what the
/// two answered alike, or the first difference between the two providers' answers.
///
/// # Panics
///
/// Where the sequence holds a step that an entry of [`MASK`] names, a Find whose limit lies at or under its scan
/// bound, or, under a scan bound, a memory with no term of a Find's query ([`unshared`]), before either provider sees
/// it.
pub fn compare(
    seed: u64,
    first: &mut dyn Provider,
    second: &mut dyn Provider,
) -> Result<Agreed, Box<Difference>> {
    run(seed, &generate(seed), first, second)
}

/// The first memory's step and the first Find's of a sequence with a scan bound where the query has terms and the
/// memory's text holds none of them.
fn unshared(sequence: &Sequence) -> Option<[usize; 2]> {
    sequence.scan_bound?;
    let steps = || sequence.steps.iter().enumerate();
    let texts: Vec<(usize, String)> = steps()
        .filter_map(|(at, step)| {
            let (summary, rationale) = match step {
                Step::Put(put) => (&put.summary, &put.rationale),
                Step::Correct(correct) => (&correct.summary, &correct.rationale),
                _ => return None,
            };
            Some((at, format!("{summary}\n{rationale}")))
        })
        .collect();
    steps().find_map(|(find, step)| {
        let Step::Find(call) = step else { return None };
        let terms = query_terms(&call.query);
        let (memory, _) = (texts.iter())
            .find(|(_, text)| !terms.is_empty() && matched_terms(&terms, text) == 0)?;
        Some([*memory, find])
    })
}

/// [`compare`] for a `sequence` of the caller's, whose draws let their steps through the mask.
pub fn run(
    seed: u64,
    sequence: &Sequence,
    first: &mut dyn Provider,
    second: &mut dyn Provider,
) -> Result<Agreed, Box<Difference>> {
    for (at, step) in sequence.steps.iter().enumerate() {
        let masked = |entry: &&Masked| (entry.holds)(step, sequence.unmasked);
        if let Some(entry) = MASK.iter().find(masked) {
            panic!(
                "step {at} of sequence {seed} is {}, which the lane does not draw ({})",
                entry.not_drawn, entry.owner
            );
        }
        if let (Step::Find(find), Some(rows)) = (step, sequence.scan_bound)
            && find.limit <= rows
        {
            panic!(
                "step {at} of sequence {seed} is a Find with a limit at or under its sequence's scan bound, which \
                 one provider may answer complete and another partial"
            );
        }
    }
    if let Some([memory, find]) = unshared(sequence) {
        panic!(
            "step {find} of sequence {seed} is a Find whose query holds no term of the memory of step {memory}, which \
             one provider may count against the sequence's scan bound and another may not"
        );
    }
    let identities = [first.build_identity(), second.build_identity()];
    let differ = |step, what, [one, other]: [Value; 2], closed: &[(usize, String)]| {
        let [first, second] = identities.clone();
        Box::new(Difference {
            seed,
            step,
            what,
            answers: [(first, one), (second, other)],
            sequence: sequence.clone(),
            closed: closed.to_vec(),
        })
    };
    let opened = [
        Side::open(first, seed, sequence.scan_bound),
        Side::open(second, seed, sequence.scan_bound),
    ];
    let mut sides = match opened {
        [Ok(first), Ok(second)] => [first, second],
        [first, second] => {
            let answer =
                |side: Result<Side<'_>, Value>| side.err().unwrap_or_else(|| json!("opened"));
            return Err(differ(
                None,
                "a provider's error",
                [answer(first), answer(second)],
                &[],
            ));
        }
    };
    let (mut agreed, mut closed) = (Vec::new(), Vec::new());
    for (at, step) in sequence.steps.iter().enumerate() {
        let answers = sides.each_mut().map(|side| side.step(step));
        // No answer of the contract holds a provider's error, so one fails the lane also where both providers fail.
        if answers
            .iter()
            .any(|answer| answer.get("provider_error").is_some())
        {
            return Err(differ(Some(at), "a provider's error", answers, &closed));
        }
        if answers[0] != answers[1] && !cut(step, &answers[0], &answers[1]) {
            return Err(differ(Some(at), "the answers", answers, &closed));
        }
        // Equal answers found the store lost on both providers or on neither, and beside an answer that a deadline
        // cut the first provider, which holds none, tells of the loss.
        if let Some(gateway) = sides[0].lost_on.clone() {
            let ends = sides.each_mut().map(|side| {
                side.handles.remove(&gateway);
                side.close(&gateway)
            });
            if ends.iter().any(|answer| *answer != json!("closed")) {
                let what = "the runner's close of a gateway behind the loss";
                return Err(differ(Some(at), what, ends, &closed));
            }
            closed.push((at, gateway));
        }
        let [answer, _] = answers;
        agreed.push(answer);
    }
    let mut open: Vec<String> = sides[0].started.iter().cloned().collect();
    open.sort();
    for gateway in open {
        let ends = sides.each_mut().map(|side| side.close(&gateway));
        if ends.iter().any(|answer| *answer != json!("closed")) {
            let what = "the close of a gateway open at the sequence's end";
            let last = sequence.steps.len().checked_sub(1);
            return Err(differ(last, what, ends, &closed));
        }
    }
    Ok((agreed, closed))
}
