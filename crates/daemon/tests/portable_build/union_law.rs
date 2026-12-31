//! Outside seat h475 (explore, fields), for the source's statement O4.1. A prototype and its measurement, kept on the
//! seat's own branch: a host ranks a permitted set of its own records that is larger than one Find carries (1,024
//! candidates) or answers (32 results), on a real build, by Finds alone.
//!
//! The idea is a database's: a top-k under an order that reads each record alone passes through a union,
//! `top_k(A ∪ B) = top_k(top_k(A) ∪ top_k(B))`. So a host restricts before the ranking in batches of one request each
//! and plays the batches' winners against each other ([`Host::ranked`]), lists past the limit by taking the answered
//! candidates out of the next request ([`Host::listed`]), and refills a place that its own late check empties. The
//! oracle is this file's own ranking, written from the contract document's sentence on the default branch's build and
//! not from the product's code: more distinct terms first, of equals a memory ahead of a candidate, the newer memory
//! first, then the candidate whose key is lower in byte order.
//!
//! The sizes come from `OUTSIDE_H475_SIZES`; a table is printed and, where `OUTSIDE_H475_TABLE` names a file, added to it.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use portable_conformance::{BuildProvider, Launch, Memory, Provider as _, Statement};
use portable_contract::{MAX_CANDIDATE_FIELDS_TOTAL_BYTES, MAX_CANDIDATES, MemoryContent};
use serde_json::{Value, json};
use sha2::Digest as _;

use super::Build;
use super::gateway_process::{GatewayProcess, bind, handle_of, private_dir};

const HOSTED: &str = "host_records";
const LIMIT: usize = 32;

/// SplitMix64: the draws of one seed are the same on every run.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next() % bound as u64).expect("a small draw")
    }
}

/// 343 made-up words of six ASCII letters, none of them a stop word of the build and none inside another.
fn vocabulary() -> Vec<String> {
    let syllables = ["ba", "ce", "di", "fo", "gu", "ka", "le"];
    let mut words = Vec::new();
    for first in syllables {
        for second in syllables {
            for third in syllables {
                words.push(format!("{first}{second}{third}"));
            }
        }
    }
    words
}

/// One record of the host's own: what a candidate carries.
#[derive(Debug, Clone)]
struct Record {
    key: String,
    revision: u64,
    fields: Vec<String>,
}

/// A word of the vocabulary, its place drawn with a cubic skew: a few words are drawn most of the time and most
/// words seldom.
fn skewed<'w>(draw: &mut Draw, words: &'w [String]) -> &'w String {
    let unit = draw.below(1 << 20) as f64 / f64::from(1 << 20);
    &words[(unit * unit * unit * words.len() as f64) as usize]
}

/// `count` records of [`skewed`] words, so a few words stand in most records and most words in few. A heavy record
/// fills the 4,096 bytes that a candidate's fields may hold together.
fn records(draw: &mut Draw, count: usize, words: &[String], heavy: bool) -> Vec<Record> {
    let word = |draw: &mut Draw| skewed(draw, words);
    (0..count)
        .map(|at| {
            let (fields, each) = if heavy {
                (4, MAX_CANDIDATE_FIELDS_TOTAL_BYTES / 4 / 7)
            } else {
                (1 + draw.below(3), 3 + draw.below(8))
            };
            let fields = (0..fields)
                .map(|_| {
                    let text: Vec<&str> = (0..each).map(|_| word(draw).as_str()).collect();
                    text.join(" ")
                })
                .collect();
            Record {
                key: format!("{:012x}-{at}", draw.next() >> 16),
                revision: draw.next() >> 12,
                fields,
            }
        })
        .collect()
}

/// A query of one to five distinct words of the vocabulary, every second one drawn evenly and the others from the
/// vocabulary's first tenth, which most records hold: ASCII letters and spaces alone, so each term is one whole run of
/// its letters by the contract's rule "No term".
fn query(draw: &mut Draw, words: &[String]) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    for _ in 0..=draw.below(5) {
        let among = if draw.below(2) == 0 {
            words.len()
        } else {
            words.len() / 10
        };
        let word = &words[draw.below(among)];
        if !terms.contains(word) {
            terms.push(word.clone());
        }
    }
    terms
}

/// One place of an answer: the source, the key and the revision.
type Hit = (String, String, u64);

/// What the oracle orders a list entry by, the lesser first: the terms held taken from the most (so more stand first),
/// 0 for a memory and 1 for a candidate, the memory's place of writing taken from the most (so the newer stands first),
/// and the key's bytes.
type Order<'a> = (usize, u8, usize, &'a [u8]);

/// How many of `terms` one of the record's fields holds; no term is found across two fields.
fn held(record: &Record, terms: &[String]) -> usize {
    let holds = |term: &&String| {
        record
            .fields
            .iter()
            .any(|field| field.contains(term.as_str()))
    };
    terms.iter().filter(holds).count()
}

/// A memory of the binding as the oracle knows it: its key and revision, its summary, and its place in the order of
/// writing, where a later one is newer.
#[derive(Debug, Clone)]
struct Kept {
    key: String,
    revision: u64,
    summary: String,
    written: usize,
}

/// The oracle: the one ranked list that the document's sentence gives for `set` beside `memories`, cut at `limit`.
fn oracle(set: &[&Record], memories: &[Kept], terms: &[String], limit: usize) -> Vec<Hit> {
    let mut list: Vec<(Order<'_>, Hit)> = Vec::new();
    for memory in memories {
        let count = terms
            .iter()
            .filter(|term| memory.summary.contains(term.as_str()))
            .count();
        if count > 0 {
            let order = (
                usize::MAX - count,
                0,
                usize::MAX - memory.written,
                memory.key.as_bytes(),
            );
            list.push((
                order,
                ("memory".to_owned(), memory.key.clone(), memory.revision),
            ));
        }
    }
    for record in set {
        let count = held(record, terms);
        if count > 0 {
            let order = (usize::MAX - count, 1, 0, record.key.as_bytes());
            list.push((
                order,
                (HOSTED.to_owned(), record.key.clone(), record.revision),
            ));
        }
    }
    list.sort_by(|one, other| one.0.cmp(&other.0));
    list.into_iter().take(limit).map(|(_, hit)| hit).collect()
}

/// What the host's Finds cost.
#[derive(Debug, Default, Clone, Copy)]
struct Cost {
    finds: u64,
    bytes: u64,
    /// The Finds with a source's report that was not `complete` and `current`.
    short: u64,
}

/// The host: one bound gateway of a real build and the count of what it sent.
struct Host {
    gateway: GatewayProcess,
    handle: String,
    cost: Cost,
}

impl Host {
    /// One Find of `candidates` over `sources` under a deadline: its results, and each source's report as its outcome
    /// word with its gap, such as `partial deadline`. A result of the host's records is one of the candidates sent, at the
    /// revision sent.
    fn asked(
        &mut self,
        terms: &[String],
        limit: usize,
        sources: &[&str],
        candidates: &[&Record],
        deadline_ms: u32,
    ) -> (Vec<Hit>, Vec<String>) {
        let sent: Vec<Value> = (candidates.iter())
            .map(|record| json!({"source": HOSTED, "key": record.key, "revision": record.revision, "fields": record.fields}))
            .collect();
        let id = format!("f-{}", self.cost.finds);
        let mut request = json!({"find": {"request_id": id, "handle": self.handle, "query": terms.join(" "),
            "sources": sources, "limit": limit, "deadline_ms": deadline_ms}});
        // A Find of no source that takes candidates carries no such member: the ranges step refuses it there.
        if sources.contains(&HOSTED) {
            request["find"]["candidates"] = json!(sent);
        }
        let line = request.to_string();
        self.cost.finds += 1;
        self.cost.bytes += line.len() as u64 + 1;
        self.gateway.send(line.as_bytes());
        let answer = self.gateway.answer();
        assert_eq!(answer["request_id"], id, "{answer}");
        let reports = answer["sources"].as_array().expect("the reports");
        let whole =
            |report: &Value| report["outcome"] == "complete" && report["freshness"] == "current";
        if !reports.iter().all(whole) {
            self.cost.short += 1;
        }
        let word = |report: &Value| {
            let outcome = report["outcome"].as_str().expect("an outcome");
            let gap = report["gap"]
                .as_str()
                .map_or(String::new(), |gap| format!(" {gap}"));
            format!("{outcome}{gap}")
        };
        let reports = reports.iter().map(word).collect();
        let revisions: HashMap<&str, u64> = candidates
            .iter()
            .map(|record| (record.key.as_str(), record.revision))
            .collect();
        let results = answer["results"].as_array().expect("the results");
        let results = (results.iter())
            .map(|result| {
                let source = result["source"].as_str().expect("a source").to_owned();
                let key = result["key"].as_str().expect("a key").to_owned();
                let revision = result["revision"].as_u64().expect("a revision");
                if source == HOSTED {
                    assert_eq!(
                        revisions.get(key.as_str()),
                        Some(&revision),
                        "a result that no candidate gave"
                    );
                }
                (source, key, revision)
            })
            .collect();
        (results, reports)
    }

    /// The results of one Find of `candidates` over `sources` under the longest deadline.
    fn find(
        &mut self,
        terms: &[String],
        limit: usize,
        sources: &[&str],
        candidates: &[&Record],
    ) -> Vec<Hit> {
        self.asked(terms, limit, sources, candidates, 5000).0
    }

    /// The prototype. The best `limit` of `set`, whatever its size, in rank order: each batch of at most `batch`
    /// candidates (1,024 fit one request) is ranked by a Find of the host's records alone, the batches' results are the
    /// next round's candidates, and the round that fits one batch is asked over `last`, the sources of the answer the
    /// host wants. A round of n candidates above `batch` leaves at most `limit` for each batch, so the rounds end where
    /// a batch holds at least twice the limit.
    fn ranked(
        &mut self,
        terms: &[String],
        limit: usize,
        set: &[&Record],
        last: &[&str],
        batch: usize,
    ) -> Vec<Hit> {
        assert!(batch >= 2 * limit && batch <= MAX_CANDIDATES);
        let mut round: Vec<&Record> = set.to_vec();
        while round.len() > batch {
            let by_key: HashMap<&str, &Record> = round
                .iter()
                .map(|record| (record.key.as_str(), *record))
                .collect();
            let mut winners = Vec::new();
            for batch in round.chunks(batch) {
                for (_, key, _) in self.find(terms, limit, &[HOSTED], batch) {
                    winners.push(by_key[key.as_str()]);
                }
            }
            round = winners;
        }
        self.find(terms, limit, last, &round)
    }

    /// Every record of `set` that holds a term, in rank order: a Find, then the same Find without the candidates that
    /// were answered, until one answers nothing. `set` fits one request.
    fn listed(&mut self, terms: &[String], set: &[&Record]) -> Vec<Hit> {
        let (mut left, mut list): (Vec<&Record>, Vec<Hit>) = (set.to_vec(), Vec::new());
        loop {
            let page = self.find(terms, LIMIT, &[HOSTED], &left);
            if page.is_empty() {
                return list;
            }
            let answered: HashSet<&str> = page.iter().map(|(_, key, _)| key.as_str()).collect();
            left.retain(|record| !answered.contains(record.key.as_str()));
            list.extend(page.iter().cloned());
        }
    }

    fn spent(&mut self) -> Cost {
        std::mem::take(&mut self.cost)
    }
}

/// The tournament over several gateways at once: a round's batches are dealt to `hosts` in turn, each host asks its
/// batches one behind another on a thread of its own, and the first host asks the round that fits one request over
/// `last`. The answer is [`Host::ranked`]'s: a batch's results do not depend on which gateway ranked it.
fn ranked_by(
    hosts: &mut [Host],
    terms: &[String],
    limit: usize,
    set: &[&Record],
    last: &[&str],
) -> Vec<Hit> {
    let mut round: Vec<&Record> = set.to_vec();
    while round.len() > MAX_CANDIDATES {
        let by_key: HashMap<&str, &Record> = round
            .iter()
            .map(|record| (record.key.as_str(), *record))
            .collect();
        let batches: Vec<&[&Record]> = round.chunks(MAX_CANDIDATES).collect();
        let (dealt, batches) = (hosts.len(), &batches);
        let mut won: Vec<(usize, Vec<Hit>)> = std::thread::scope(|scope| {
            let asked: Vec<_> = (hosts.iter_mut().enumerate())
                .map(|(first, host)| {
                    scope.spawn(move || {
                        let own = (first..batches.len()).step_by(dealt);
                        own.map(|at| (at, host.find(terms, limit, &[HOSTED], batches[at])))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            let joined = asked
                .into_iter()
                .map(|thread| thread.join().expect("a host's thread"));
            joined.flatten().collect()
        });
        won.sort_by_key(|(at, _)| *at);
        let keys = won
            .iter()
            .flat_map(|(_, hits)| hits.iter().map(|(_, key, _)| key));
        round = keys.map(|key| by_key[key.as_str()]).collect();
    }
    hosts[0].find(terms, limit, last, &round)
}

/// A second principal of the binding's workspace, and a second workspace: what they keep is hidden from the binding.
const OTHER_PRINCIPAL: &str = "p-2";
const OTHER_WORKSPACE: &str = "ws-union-other";

/// Seeds one memory of `summary` in `workspace`: shared, or with `own_of` the own memory of that principal.
fn put(provider: &mut BuildProvider, workspace: &str, summary: &str, own_of: Option<&str>) {
    let memory = Memory {
        content: MemoryContent {
            category: "FACT".to_owned(),
            summary: summary.to_owned(),
            rationale: String::new(),
        },
        writer: "assistant".to_owned(),
        lineage: "test".to_owned(),
        author: own_of.map(str::to_owned),
        own: own_of.is_some(),
    };
    let put = Statement::Put {
        workspace: workspace.to_owned(),
        memory,
    };
    provider.seed(&put).expect("the memory is seeded");
}

/// Where the gateways of the build under test start: the program and the data root.
struct Place {
    program: PathBuf,
    root: PathBuf,
}

impl Place {
    /// The daemon crate's own binary over the data root of `build`.
    fn of(build: &Build) -> Self {
        Self {
            program: PathBuf::from(super::BIN),
            root: build.data_root(),
        }
    }
}

/// The shipped binary of a release, where `OUTSIDE_H475_SHIPPED` names its unpacked package: the directory that holds
/// `payload/bin/eidnara-host` and `payload-manifest.json`. The daemon starts as the README's block for a build starts
/// it, with the payload directory and the SHA-256 of the manifest without its last byte, under a data root of the
/// test's own and in an environment that holds nothing else.
struct Shipped {
    scratch: tempfile::TempDir,
    package: PathBuf,
}

impl Shipped {
    fn named() -> Option<Self> {
        let package = PathBuf::from(std::env::var_os("OUTSIDE_H475_SHIPPED")?);
        let scratch = private_dir();
        (std::fs::DirBuilder::new().mode(0o700))
            .create(scratch.path().join("data"))
            .expect("the data root");
        Some(Self { scratch, package })
    }

    fn place(&self) -> Place {
        let root = std::fs::canonicalize(self.scratch.path().join("data"));
        Place {
            program: self.package.join("payload/bin/eidnara-host"),
            root: root.expect("the data root resolves"),
        }
    }

    fn provider(&self) -> BuildProvider {
        let manifest = std::fs::read(self.package.join("payload-manifest.json"));
        let manifest = manifest.expect("the payload's manifest");
        let digest = format!(
            "{:x}",
            sha2::Sha256::digest(&manifest[..manifest.len() - 1])
        );
        let place = self.place();
        let launch = Launch {
            launcher: place.program,
            start_args: vec![
                "--payload-dir".into(),
                self.package.clone().into_os_string(),
                "--payload-manifest-digest".into(),
                digest.into(),
            ],
            env: Vec::new(),
        };
        BuildProvider::new(launch, &place.root).expect("the provider")
    }
}

/// A gateway of the build bound to `workspace` for `principal` under `version`, over both sources, in an environment
/// that holds the data root and nothing else.
fn bound(place: &Place, workspace: &str, principal: &str, version: u32) -> Host {
    let mut command = Command::new(&place.program);
    command
        .arg("gateway")
        .env_clear()
        .env("XDG_DATA_HOME", &place.root);
    let mut gateway = GatewayProcess::spawn(command);
    let mut request = bind("b-1", workspace);
    request["bind"]["sources"] = json!(["memory", HOSTED]);
    request["bind"]["principal"] = json!(principal);
    request["bind"]["versions"] = json!([version]);
    let handle = handle_of(&gateway.exchange(&request), "b-1");
    Host {
        gateway,
        handle,
        cost: Cost::default(),
    }
}

/// A real build's daemon, a gateway bound to `workspace` over both sources, and the memories seeded there: `memories`
/// summaries, each a made-up word of its own beside words of the vocabulary, with the key and the revision that a Find
/// of that word answers.
///
/// Behind them, and so newer, stand as many records that the binding may not see, of each of two kinds: the own
/// memories of a second principal of the workspace, and the memories of a second workspace. Each holds six to nine
/// words of the vocabulary, more than a visible one, so it would stand ahead of the visible memories and of most
/// candidates if it were ranked. The controls: the binding finds none of them by its own word, a binding of version 2
/// for the second principal finds the first kind, and a binding of the second workspace the second.
fn hosted(
    mut provider: BuildProvider,
    place: &Place,
    workspace: &str,
    memories: usize,
    draw: &mut Draw,
    words: &[String],
) -> (BuildProvider, Host, Vec<Kept>) {
    provider.open(None).expect("the build starts");
    let mut text = |least: usize| -> String {
        let text: Vec<&str> = (0..least + draw.below(4))
            .map(|_| skewed(draw, words).as_str())
            .collect();
        text.join(" ")
    };
    let mut summaries = Vec::new();
    if memories > 0 {
        for stated in [workspace, OTHER_WORKSPACE] {
            provider
                .seed(&Statement::workspace(stated))
                .expect("the workspace is stated");
        }
    }
    for written in 0..memories {
        let summary = format!("zq{written:03}mark {}", text(3));
        put(&mut provider, workspace, &summary, None);
        summaries.push(summary);
    }
    for written in 0..memories {
        let own = format!("zh{written:03}mark {}", text(6));
        put(&mut provider, workspace, &own, Some(OTHER_PRINCIPAL));
        let other = format!("zo{written:03}mark {}", text(6));
        put(&mut provider, OTHER_WORKSPACE, &other, None);
    }
    let mut host = bound(place, workspace, "p-1", 1);
    let mut kept = Vec::new();
    for (written, summary) in summaries.into_iter().enumerate() {
        let found = host.find(&[format!("zq{written:03}mark")], 2, &["memory"], &[]);
        assert_eq!(found.len(), 1, "one memory holds the word");
        let (_, key, revision) = found[0].clone();
        kept.push(Kept {
            key,
            revision,
            summary,
            written,
        });
    }
    if memories > 0 {
        let mut second = bound(place, workspace, OTHER_PRINCIPAL, 2);
        let mut other = bound(place, OTHER_WORKSPACE, "p-1", 1);
        for written in 0..memories {
            let (own, outside) = (format!("zh{written:03}mark"), format!("zo{written:03}mark"));
            for hidden in [&own, &outside] {
                let found = host.find(std::slice::from_ref(hidden), 2, &["memory"], &[]);
                assert_eq!(
                    found,
                    Vec::<Hit>::new(),
                    "the binding finds a hidden record"
                );
            }
            assert_eq!(second.find(&[own], 2, &["memory"], &[]).len(), 1);
            assert_eq!(other.find(&[outside], 2, &["memory"], &[]).len(), 1);
        }
    }
    host.spent();
    (provider, host, kept)
}

/// The rows of the table: a size, a road, and what the road's cases gave.
#[derive(Default)]
struct Row {
    cases: u64,
    differ: u64,
    /// The places of the oracle's answers that the road's answers lack, and the oracle's places in all.
    lacked: u64,
    places: u64,
    /// The places of the road's answers that a memory holds.
    memories: u64,
    cost: Cost,
    took: Vec<Duration>,
}

impl Row {
    fn add(&mut self, got: &[Hit], wanted: &[Hit], cost: Cost, took: Duration) {
        self.cases += 1;
        self.differ += u64::from(got != wanted);
        self.lacked += wanted.iter().filter(|hit| !got.contains(hit)).count() as u64;
        self.places += wanted.len() as u64;
        self.memories += got.iter().filter(|(source, ..)| source == "memory").count() as u64;
        self.cost.finds += cost.finds;
        self.cost.bytes += cost.bytes;
        self.cost.short += cost.short;
        self.took.push(took);
    }

    /// The row as a line of the table: cases, cases that differ from the oracle, the oracle's places that the road's
    /// answers lack, then for one case the Finds and the request bytes (means) and the time (median and longest).
    fn line(&mut self, size: &str, road: &str) -> String {
        self.took.sort();
        let cases = self.cases.max(1);
        let median = self
            .took
            .get(self.took.len() / 2)
            .copied()
            .unwrap_or_default();
        let longest = self.took.last().copied().unwrap_or_default();
        format!(
            "| {size} | {road} | {} | {} | {} of {} | {} | {:.1} | {} | {} | {:.1} | {:.1} |",
            self.cases,
            self.differ,
            self.lacked,
            self.places,
            self.memories,
            self.cost.finds as f64 / cases as f64,
            self.cost.bytes / cases,
            self.cost.short,
            median.as_secs_f64() * 1000.0,
            longest.as_secs_f64() * 1000.0,
        )
    }
}

/// The table of one test: its rows in the order they were first named.
#[derive(Default)]
struct Table {
    rows: Vec<((String, &'static str), Row)>,
}

impl Table {
    fn row(&mut self, size: &str, road: &'static str) -> &mut Row {
        let found = self
            .rows
            .iter()
            .position(|((of, named), _)| of == size && *named == road);
        let at = found.unwrap_or_else(|| {
            self.rows.push(((size.to_owned(), road), Row::default()));
            self.rows.len() - 1
        });
        &mut self.rows[at].1
    }

    /// Prints the table under `title` and adds it to the file that `OUTSIDE_H475_TABLE` names.
    fn print(&mut self, title: &str) {
        let mut text = format!("\n### {title}\n\n");
        text.push_str("| records | road | cases | differ | places lacked | places of memory | Finds a case | request bytes a case | reports not complete | ms median | ms longest |\n");
        text.push_str("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |\n");
        for ((size, road), row) in &mut self.rows {
            writeln!(text, "{}", row.line(size, road)).expect("a line");
        }
        println!("{text}");
        if let Some(path) = std::env::var_os("OUTSIDE_H475_TABLE") {
            let file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path);
            file.and_then(|mut file| file.write_all(text.as_bytes()))
                .expect("the table's file");
        }
    }

    fn differing(&self, roads: &[&str]) -> u64 {
        let of = self
            .rows
            .iter()
            .filter(|((_, road), _)| roads.contains(road));
        of.map(|(_, row)| row.differ + row.cost.short).sum()
    }
}

/// The sizes of `OUTSIDE_H475_SIZES`, separated by commas, a heavy one behind an `h`; else three small ones.
fn sizes() -> Vec<(usize, bool)> {
    let named = std::env::var("OUTSIDE_H475_SIZES").unwrap_or_else(|_| "600,3000,h1500".to_owned());
    (named.split(','))
        .map(|size| {
            let heavy = size.starts_with('h');
            let count = size.trim_start_matches('h').parse().expect("a size");
            (count, heavy)
        })
        .collect()
}

/// The cases of one size: `OUTSIDE_H475_CASES`, else six.
fn cases() -> usize {
    let named = std::env::var("OUTSIDE_H475_CASES");
    named.map_or(6, |cases| cases.parse().expect("a count of cases"))
}

fn label(count: usize, heavy: bool) -> String {
    format!("{count}{}", if heavy { " of 4,084 bytes" } else { "" })
}

const ONE: &str = "one Find of the whole set";
const NAIVE: &str = "one Find of the last 1,024";
const FIRST: &str = "tournament, first run";
const SECOND: &str = "tournament, second run";
const BESIDE_ONE: &str = "one Find of the whole set beside memory";
const BESIDE: &str = "tournament beside memory";
const HELD: &str = "tournament of the records that hold a word of the query";
const SPREAD: &str = "tournament over 8 gateways at once";

/// The law at sizes above one request, alone and beside the binding's memory. Each case is one generated query over one
/// generated set. The tournament's answer is the oracle's in every case, twice, and so is the answer of one Find where
/// the set fits one; the host that cuts its set to 1,024 records first is the comparison, and its row may differ. The
/// oracle knows the binding's 48 memories and none of the 96 newer records that [`hosted`] hides from it, so a hidden
/// record that took a place, or changed the count of an answer, shows as a case that differs.
#[test]
fn a_permitted_set_above_one_request_ranks_as_one_ranking_of_it_does() {
    let build = Build::new();
    permitted_sets(build.provider(), &Place::of(&build));
}

/// The body of the test above, over the build that `provider` starts and whose gateways start at `place`.
fn permitted_sets(provider: BuildProvider, place: &Place) {
    let words = vocabulary();
    let mut draw = Draw(475);
    let (mut provider, mut host, memories) =
        hosted(provider, place, "ws-union", 48, &mut draw, &words);
    // Eight more gateways of the same binding, for the tournament that asks its batches at once.
    let mut gateways: Vec<Host> = (0..8).map(|_| bound(place, "ws-union", "p-1", 1)).collect();
    let mut table = Table::default();
    for (count, heavy) in sizes() {
        let made = Instant::now();
        let owned = records(&mut draw, count, &words, heavy);
        let set: Vec<&Record> = owned.iter().collect();
        let size = label(count, heavy);
        eprintln!("{size}: made in {:?}", made.elapsed());
        for _ in 0..cases() {
            let terms = query(&mut draw, &words);
            let wanted = oracle(&set, &[], &terms, LIMIT);
            let beside = oracle(&set, &memories, &terms, LIMIT);
            let mut timed = |host: &mut Host,
                             road: &'static str,
                             wanted: &[Hit],
                             ask: &dyn Fn(&mut Host) -> Vec<Hit>| {
                let began = Instant::now();
                let got = ask(host);
                let took = began.elapsed();
                table.row(&size, road).add(&got, wanted, host.spent(), took);
            };
            if count <= MAX_CANDIDATES {
                timed(&mut host, ONE, &wanted, &|host| {
                    host.find(&terms, LIMIT, &[HOSTED], &set)
                });
                timed(&mut host, BESIDE_ONE, &beside, &|host| {
                    host.find(&terms, LIMIT, &["memory", HOSTED], &set)
                });
            }
            let last = &set[count.saturating_sub(MAX_CANDIDATES)..];
            timed(&mut host, NAIVE, &wanted, &|host| {
                host.find(&terms, LIMIT, &[HOSTED], last)
            });
            timed(&mut host, FIRST, &wanted, &|host| {
                host.ranked(&terms, LIMIT, &set, &[HOSTED], MAX_CANDIDATES)
            });
            timed(&mut host, SECOND, &wanted, &|host| {
                host.ranked(&terms, LIMIT, &set, &[HOSTED], MAX_CANDIDATES)
            });
            timed(&mut host, BESIDE, &beside, &|host| {
                host.ranked(&terms, LIMIT, &set, &["memory", HOSTED], MAX_CANDIDATES)
            });
            // The host restricts by its own search first: a record that holds no word of the query is no result.
            timed(&mut host, HELD, &wanted, &|host| {
                let holding: Vec<&Record> = (set.iter().copied())
                    .filter(|record| held(record, &terms) > 0)
                    .collect();
                host.ranked(&terms, LIMIT, &holding, &[HOSTED], MAX_CANDIDATES)
            });
            if count > MAX_CANDIDATES {
                let began = Instant::now();
                let got = ranked_by(&mut gateways, &terms, LIMIT, &set, &[HOSTED]);
                let took = began.elapsed();
                let mut cost = Cost::default();
                for spent in gateways.iter_mut().map(Host::spent) {
                    cost.finds += spent.finds;
                    cost.bytes += spent.bytes;
                    cost.short += spent.short;
                }
                table.row(&size, SPREAD).add(&got, &wanted, cost, took);
            }
        }
    }
    table.print(
        "A permitted set above one request (limit 32; 48 memories in the binding, 96 hidden from it)",
    );
    drop((host, gateways));
    provider.stop().expect("the daemon stops");
    assert_eq!(
        table.differing(&[ONE, BESIDE_ONE, FIRST, SECOND, BESIDE, HELD, SPREAD]),
        0,
        "a road parts from the oracle"
    );
}

/// A host lists every matching record of a set in rank order, past the limit of one answer, and refills the places
/// that its own check of an answer's records empties: both by sending the Find again without some candidates.
#[test]
fn a_host_lists_past_the_limit_and_refills_a_place_that_its_own_check_empties() {
    let build = Build::new();
    listed_and_refilled(build.provider(), &Place::of(&build));
}

/// The body of the test above, over the build that `provider` starts and whose gateways start at `place`.
fn listed_and_refilled(provider: BuildProvider, place: &Place) {
    const LISTED: &str = "listed to the end, 32 a Find";
    const REFILLED: &str = "every third result gone at the host's check, asked again";
    let words = vocabulary();
    let mut draw = Draw(4750);
    let (mut provider, mut host, _) = hosted(provider, place, "ws-list", 0, &mut draw, &words);
    let mut table = Table::default();
    for count in [200, MAX_CANDIDATES] {
        let owned = records(&mut draw, count, &words, false);
        let set: Vec<&Record> = owned.iter().collect();
        let size = label(count, false);
        for _ in 0..cases() {
            let terms = query(&mut draw, &words);
            let began = Instant::now();
            let got = host.listed(&terms, &set);
            let took = began.elapsed();
            let wanted = oracle(&set, &[], &terms, usize::MAX);
            table
                .row(&size, LISTED)
                .add(&got, &wanted, host.spent(), took);

            let began = Instant::now();
            let first = host.find(&terms, LIMIT, &[HOSTED], &set);
            let gone: HashSet<&str> = first
                .iter()
                .step_by(3)
                .map(|(_, key, _)| key.as_str())
                .collect();
            let left: Vec<&Record> = set
                .iter()
                .copied()
                .filter(|record| !gone.contains(record.key.as_str()))
                .collect();
            let got = host.find(&terms, LIMIT, &[HOSTED], &left);
            let took = began.elapsed();
            let wanted = oracle(&left, &[], &terms, LIMIT);
            table
                .row(&size, REFILLED)
                .add(&got, &wanted, host.spent(), took);
        }
    }
    table.print("Past the limit, and a place refilled");
    drop(host);
    provider.stop().expect("the daemon stops");
    assert_eq!(
        table.differing(&[LISTED, REFILLED]),
        0,
        "a road parts from the oracle"
    );
}

/// One Find at the bounds of one request, timed: 1,024 candidates whose fields hold 4,084 bytes each, under queries of
/// 5, 39, 40 and 343 words of the vocabulary and of 1,365 terms of two characters (4,094 bytes), each asked five times
/// with the longest deadline. Then the line bound: fields of 4,096 bytes that JSON writes as six bytes each.
#[test]
fn a_find_at_the_bounds_of_one_request_is_timed() {
    let build = Build::new();
    at_the_bounds(build.provider(), &Place::of(&build));
}

/// The body of the test above, over the build that `provider` starts and whose gateways start at `place`.
fn at_the_bounds(provider: BuildProvider, place: &Place) {
    let words = vocabulary();
    let mut draw = Draw(47500);
    let (mut provider, mut host, _) = hosted(provider, place, "ws-bounds", 0, &mut draw, &words);
    let owned = records(&mut draw, MAX_CANDIDATES, &words, true);
    let set: Vec<&Record> = owned.iter().collect();
    let mut table = Table::default();
    let spread = |count: usize| -> Vec<String> {
        words
            .iter()
            .step_by(words.len() / count)
            .take(count)
            .cloned()
            .collect()
    };
    let letters: Vec<char> = ('a'..='z').chain('0'..='9').chain(['_']).collect();
    let pairs: Vec<String> = (letters.iter())
        .flat_map(|first| letters.iter().map(move |second| format!("{first}{second}")))
        .take(1365)
        .collect();
    assert_eq!(pairs.join(" ").len(), 4094);
    let queries: [(&'static str, Vec<String>, bool); 5] = [
        ("5 words", spread(5), true),
        ("39 words", spread(39), true),
        ("40 words", spread(40), true),
        ("343 words", words.clone(), true),
        ("1,365 terms of two characters", pairs, false),
    ];
    for (road, terms, compared) in &queries {
        for _ in 0..5 {
            let began = Instant::now();
            let got = host.find(terms, LIMIT, &[HOSTED], &set);
            let took = began.elapsed();
            // The oracle knows the build's words for a term of letters alone; of the two-character terms it counts the places.
            let wanted = if *compared {
                oracle(&set, &[], terms, LIMIT)
            } else {
                got.clone()
            };
            assert_eq!(got.len(), LIMIT, "{road}");
            table
                .row("1024 of 4,084 bytes", road)
                .add(&got, &wanted, host.spent(), took);
        }
    }
    table.print("One Find at the bounds of one request (deadline 5,000 ms)");

    // The line bound. A field of 4,096 bytes of U+0001 is 24,576 bytes of a line.
    let control = "\u{1}".repeat(MAX_CANDIDATE_FIELDS_TOTAL_BYTES);
    let escaped = |count: usize| -> String {
        let sent: Vec<Value> = (0..count)
            .map(|at| json!({"source": HOSTED, "key": format!("k-{at}"), "revision": 1, "fields": [control]}))
            .collect();
        json!({"find": {"request_id": "f-line", "handle": host.handle, "query": "bacedi", "sources": [HOSTED],
            "limit": LIMIT, "deadline_ms": 5000, "candidates": sent}})
        .to_string()
    };
    let mut said = String::new();
    for count in [MAX_CANDIDATES, 683, 682, 600] {
        let line = escaped(count);
        let began = Instant::now();
        host.gateway.send(line.as_bytes());
        let answer = host.gateway.answer();
        writeln!(said, "- {count} candidates of 4,096 bytes of U+0001, a line of {} bytes: `{answer}` in {:.1} ms",
            line.len() + 1, began.elapsed().as_secs_f64() * 1000.0).expect("a line");
    }
    println!("\n{said}");
    if let Some(path) = std::env::var_os("OUTSIDE_H475_TABLE") {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path);
        file.and_then(|mut file| file.write_all(format!("\n{said}").as_bytes()))
            .expect("the table's file");
    }
    drop(host);
    provider.stop().expect("the daemon stops");
    assert_eq!(
        table.differing(&["5 words", "39 words", "40 words", "343 words"]),
        0,
        "a Find parts from the oracle"
    );
}

/// The law with no oracle, so that any provider can be held to it: over a set that fits one request, one Find and a
/// tournament of batches of 100 answer the same sources, keys and revisions in the same order, alone and beside the
/// binding's memory. The rows against the document's order say which order the build keeps; a provider with another
/// order of its own fails them and may still keep the law. The control row asks the same Find for the second principal,
/// who sees the 48 records that are hidden from the first: where its answer is another, a hidden record holds the query.
#[test]
fn one_find_and_a_tournament_of_small_batches_answer_alike() {
    let build = Build::new();
    small_batches(build.provider(), &Place::of(&build));
}

/// The body of the test above, over the build that `provider` starts and whose gateways start at `place`.
fn small_batches(provider: BuildProvider, place: &Place) {
    const ALONE: &str = "tournament of batches of 100 against one Find";
    const JOINT: &str = "tournament of batches of 100 against one Find, beside memory";
    const ORDER: &str = "one Find against the document's order";
    const JOINT_ORDER: &str = "one Find against the document's order, beside memory";
    const SEEN: &str =
        "control: the same Find for the second principal against the first one, beside memory";
    const LATER_ORDER: &str =
        "one Find under version 2 against the one under version 1, beside memory";
    const LATER: &str =
        "tournament of batches of 100 against one Find, under version 2, beside memory";
    let words = vocabulary();
    let mut draw = Draw(47_500_000);
    let (mut provider, mut host, memories) =
        hosted(provider, place, "ws-law", 48, &mut draw, &words);
    // The control of the hidden records: the second principal, under version 2, sees its own 48 beside the shared ones.
    let mut second = bound(place, "ws-law", OTHER_PRINCIPAL, 2);
    // The first principal under version 2 of the contract: the same records are visible to it.
    let mut newer = bound(place, "ws-law", "p-1", 2);
    let mut table = Table::default();
    for count in [300, 1000] {
        let owned = records(&mut draw, count, &words, false);
        let set: Vec<&Record> = owned.iter().collect();
        let size = label(count, false);
        for _ in 0..4 * cases() {
            let terms = query(&mut draw, &words);
            for (sources, law, order, kept) in [
                (&[HOSTED][..], ALONE, ORDER, &[][..]),
                (&["memory", HOSTED][..], JOINT, JOINT_ORDER, &memories[..]),
            ] {
                let one = host.find(&terms, LIMIT, sources, &set);
                table.row(&size, order).add(
                    &one,
                    &oracle(&set, kept, &terms, LIMIT),
                    host.spent(),
                    Duration::ZERO,
                );
                let began = Instant::now();
                let played = host.ranked(&terms, LIMIT, &set, sources, 100);
                table
                    .row(&size, law)
                    .add(&played, &one, host.spent(), began.elapsed());
                if sources.len() == 2 {
                    let seen = second.find(&terms, LIMIT, sources, &set);
                    table
                        .row(&size, SEEN)
                        .add(&seen, &one, second.spent(), Duration::ZERO);
                    let later = newer.find(&terms, LIMIT, sources, &set);
                    table
                        .row(&size, LATER_ORDER)
                        .add(&later, &one, newer.spent(), Duration::ZERO);
                    let began = Instant::now();
                    let played = newer.ranked(&terms, LIMIT, &set, sources, 100);
                    table
                        .row(&size, LATER)
                        .add(&played, &later, newer.spent(), began.elapsed());
                }
            }
        }
    }
    table.print(
        "One Find against a tournament of small batches (limit 32; 48 memories in the binding, 96 hidden from it)",
    );
    drop((host, second, newer));
    provider.stop().expect("the daemon stops");
    assert!(
        table.differing(&[SEEN]) > 0,
        "the records hidden from the binding would move no answer if it saw them"
    );
    assert_eq!(
        table.differing(&[ALONE, JOINT, LATER, LATER_ORDER]),
        0,
        "the tournament parts from the one Find"
    );
    assert_eq!(
        table.differing(&[ORDER, JOINT_ORDER]),
        0,
        "the one Find parts from the document's order"
    );
}

/// The conformance crate's lane with no oracle, run on a real build: 96 cases, one Find of a set against Finds over its
/// parts of 100, alone and beside the workspace's memory.
#[test]
fn a_real_build_answers_a_set_in_parts_as_it_answers_it_whole() {
    let build = Build::new();
    let mut provider = build.provider();
    let ran = super::parts_law::parts_from_the_whole(&mut provider);
    provider.stop().expect("the daemon stops");
    assert_eq!(ran, (96, 0));
}

/// The seat's case file of a record that another principal keeps for itself beside the host's records, on a real build.
#[test]
fn another_principals_own_record_takes_no_place_among_the_hosts_records_on_a_real_build() {
    let build = Build::new();
    let mut provider = build.provider();
    super::parts_law::passes_the_seats_cases(&mut provider);
    provider.stop().expect("the daemon stops");
}

/// Under a deadline that ends inside its work, a Find of the host's records answers its whole list or nothing, and a
/// Find of both sources answers one of the forms the document names: the one list; the candidates' own best where no
/// memory was ranked; the candidates of the one list with the memories' places empty; or nothing. Each answer is
/// sorted by its reports and its form, and one that fits no form fails the test.
#[test]
fn under_a_short_deadline_the_hosts_records_are_answered_whole_or_not_at_all() {
    let build = Build::new();
    short_deadlines(build.provider(), &Place::of(&build));
}

/// The body of the test above, over the build that `provider` starts and whose gateways start at `place`.
fn short_deadlines(provider: BuildProvider, place: &Place) {
    let words = vocabulary();
    let mut draw = Draw(475_475);
    let (mut provider, mut host, memories) =
        hosted(provider, place, "ws-deadline", 48, &mut draw, &words);
    let light = records(&mut draw, MAX_CANDIDATES, &words, false);
    let heavy = records(&mut draw, MAX_CANDIDATES, &words, true);
    let mut forms: BTreeMap<(String, &'static str, String, &'static str), Vec<u32>> =
        BTreeMap::new();
    for (size, owned) in [
        (label(MAX_CANDIDATES, false), &light),
        (label(MAX_CANDIDATES, true), &heavy),
    ] {
        let set: Vec<&Record> = owned.iter().collect();
        for deadline in [1, 2, 3, 4, 5, 6, 8, 10, 12, 14, 16, 18, 20, 25, 40] {
            for _ in 0..4 * cases() {
                let terms = query(&mut draw, &words);
                let alone = oracle(&set, &[], &terms, LIMIT);
                let joint = oracle(&set, &memories, &terms, LIMIT);
                let hosted = |(source, ..): &&Hit| source == HOSTED;
                let cut: Vec<Hit> = joint.iter().filter(hosted).cloned().collect();

                let (got, reports) = host.asked(&terms, LIMIT, &[HOSTED], &set, deadline);
                let form = match reports[0].as_str() {
                    "complete" if got == alone => "the whole list",
                    "unavailable" if got.is_empty() => "no result",
                    _ => "OUTSIDE the document",
                };
                let seen = (size.clone(), "host_records", reports.join(", "), form);
                forms.entry(seen).or_default().push(deadline);

                let both = ["memory", HOSTED];
                let (got, reports) = host.asked(&terms, LIMIT, &both, &set, deadline);
                let form = match (reports[0].as_str(), reports[1].as_str()) {
                    ("complete", "complete") if got == joint => "the one list",
                    (memory, "complete") if memory != "complete" && got == alone => {
                        "the candidates' own best, no memory ranked"
                    }
                    (memory, "complete") if memory != "complete" && got == cut => {
                        "the candidates of the one list, the memories' places empty"
                    }
                    ("unavailable", "unavailable") if got.is_empty() => "no result",
                    _ => "OUTSIDE the document",
                };
                let seen = (
                    size.clone(),
                    "memory, host_records",
                    reports.join(", "),
                    form,
                );
                forms.entry(seen).or_default().push(deadline);
            }
        }
    }
    host.spent();
    let mut text =
        "\n### Under a short deadline (1,024 candidates, limit 32, deadlines of 1 to 40 ms)\n\n"
            .to_owned();
    text.push_str(
        "| records | sources | reports | form of the results | Finds | deadlines, ms |\n",
    );
    text.push_str("| --- | --- | --- | --- | --- | --- |\n");
    for ((size, sources, reports, form), deadlines) in &forms {
        let (least, most) = (deadlines.iter().min(), deadlines.iter().max());
        let (least, most) = (least.expect("a deadline"), most.expect("a deadline"));
        let count = deadlines.len();
        writeln!(
            text,
            "| {size} | {sources} | {reports} | {form} | {count} | {least} to {most} |"
        )
        .expect("a line");
    }
    println!("{text}");
    if let Some(path) = std::env::var_os("OUTSIDE_H475_TABLE") {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path);
        file.and_then(|mut file| file.write_all(text.as_bytes()))
            .expect("the table's file");
    }
    drop(host);
    provider.stop().expect("the daemon stops");
    let outside: Vec<_> = forms
        .keys()
        .filter(|seen| seen.3.starts_with("OUTSIDE"))
        .collect();
    assert_eq!(outside, Vec::<&(String, &str, String, &str)>::new());
}

/// The lanes above on the shipped binary of a release, each under a data root of its own: the conformance crate's lane
/// and the seat's case file through the build provider, the lane with no oracle, the sizes of `OUTSIDE_H475_SIZES`, the
/// listing and the refill, the Finds at the bounds of one request and the Finds under a short deadline.
/// The test runs where `OUTSIDE_H475_SHIPPED` names the release's unpacked package and says so where it does not.
#[test]
fn the_shipped_binary_of_a_release_keeps_the_law() {
    let Some(shipped) = Shipped::named() else {
        eprintln!("OUTSIDE_H475_SHIPPED names no package: the shipped binary was not run");
        return;
    };
    let mut provider = shipped.provider();
    let ran = super::parts_law::parts_from_the_whole(&mut provider);
    super::parts_law::passes_the_seats_cases(&mut provider);
    provider.stop().expect("the daemon stops");
    assert_eq!(ran, (96, 0));
    let shipped = Shipped::named().expect("the package named above");
    small_batches(shipped.provider(), &shipped.place());
    let shipped = Shipped::named().expect("the package named above");
    permitted_sets(shipped.provider(), &shipped.place());
    let shipped = Shipped::named().expect("the package named above");
    listed_and_refilled(shipped.provider(), &shipped.place());
    let shipped = Shipped::named().expect("the package named above");
    at_the_bounds(shipped.provider(), &shipped.place());
    let shipped = Shipped::named().expect("the package named above");
    short_deadlines(shipped.provider(), &shipped.place());
}

/// The document's second exception, counted on a real build beside a host's records: a memory among the results of the
/// state a Find searched that is corrected while the Find runs "is left out with no record in its place", and its
/// source reports `partial` with `read_interrupted`. A second gateway of the workspace corrects eight memories in turn,
/// without a pause, while the first asks one Find of both sources again and again. The eight hold all three words of
/// the query and no candidate holds more than two, so the one list is the eight and the best 24 candidates, of at least
/// 32 that hold a word. Each answer is sorted by its reports and its form; one that fits no form fails the test. The
/// writer needs the gateway's `write`, which the release of 29 December does not serve, so the shipped binary does not
/// run this test.
#[test]
fn a_memory_corrected_under_a_find_leaves_its_place_empty_and_no_candidate_takes_it() {
    let build = Build::new();
    corrected_under_a_find(build.provider(), &Place::of(&build));
}

/// The body of the test above, over the build that `provider` starts and whose gateways start at `place`.
fn corrected_under_a_find(provider: BuildProvider, place: &Place) {
    let words = vocabulary();
    let mut draw = Draw(4_750_475);
    let (mut provider, mut host, _) = hosted(provider, place, "ws-race", 0, &mut draw, &words);
    let terms: Vec<String> = words[..3].to_vec();
    let owned = records(&mut draw, MAX_CANDIDATES, &words, false);
    let set: Vec<&Record> = (owned.iter())
        .filter(|record| held(record, &terms) < terms.len())
        .collect();
    let alone = oracle(&set, &[], &terms, LIMIT);
    assert_eq!(
        alone.len(),
        LIMIT,
        "fewer candidates than the limit hold a word"
    );

    // The writer: a gateway of version 2 for the same principal, which puts the eight memories and then corrects them.
    let mut command = Command::new(&place.program);
    command
        .arg("gateway")
        .env_clear()
        .env("XDG_DATA_HOME", &place.root);
    let mut writer = GatewayProcess::spawn(command);
    let mut request = bind("b-w", "ws-race");
    request["bind"]["versions"] = json!([2]);
    request["bind"]["operations"] = json!(["find", "write"]);
    let handle = handle_of(&writer.exchange(&request), "b-w");
    let mut written = 0_u64;
    let mut write = |writer: &mut GatewayProcess, form: Value| -> (String, u64) {
        written += 1;
        let mut request = json!({"write": {"request_id": format!("w-{written}"), "handle": handle,
            "source": "memory", "write_id": format!("id-{written}"), "deadline_ms": 5000}});
        let (name, body) = form
            .as_object()
            .expect("a form")
            .iter()
            .next()
            .expect("one form");
        request["write"][name] = body.clone();
        let answer = writer.exchange(&request);
        assert_eq!(answer["outcome"], "written", "{answer}");
        let key = answer["key"].as_str().expect("a key").to_owned();
        (key, answer["revision"].as_u64().expect("a revision"))
    };
    let content = |turn: u64| {
        json!({"category": "FACT", "rationale": "",
        "summary": format!("{} turn {turn}", terms.join(" "))})
    };
    let mut pairs: Vec<(String, u64)> = (0..8)
        .map(|at| write(&mut writer, json!({"put": {"content": content(at)}})))
        .collect();
    let keys: HashSet<String> = pairs.iter().map(|(key, _)| key.clone()).collect();

    let stop = std::sync::atomic::AtomicBool::new(false);
    let mut forms: BTreeMap<(String, &'static str), u64> = BTreeMap::new();
    let corrections = std::thread::scope(|scope| {
        let correcting = scope.spawn(|| {
            let mut turn = 8;
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                for pair in &mut pairs {
                    turn += 1;
                    let form = json!({"correct": {"key": pair.0, "revision": pair.1, "content": content(turn)}});
                    pair.1 = write(&mut writer, form).1;
                }
            }
            turn - 8
        });
        for _ in 0..500 * cases() {
            let (got, reports) = host.asked(&terms, LIMIT, &["memory", HOSTED], &set, 5000);
            let memories: Vec<&Hit> = got
                .iter()
                .filter(|(source, ..)| source == "memory")
                .collect();
            let candidates: Vec<Hit> =
                (got.iter().filter(|(source, ..)| source == HOSTED).cloned()).collect();
            let own = memories.iter().all(|(_, key, _)| keys.contains(key));
            let ahead = got
                .iter()
                .take(memories.len())
                .all(|(source, ..)| source == "memory");
            let cut = candidates == alone[..LIMIT - 8];
            let form = match (reports[0].as_str(), reports[1].as_str(), memories.len()) {
                ("complete", "complete", 8) if own && ahead && cut => {
                    "the one list: 8 memories, 24 candidates"
                }
                ("partial read_interrupted", "complete", 7) if own && ahead && cut => {
                    "1 place empty: 7 memories, the same 24 candidates"
                }
                ("partial read_interrupted", "complete", 0..=6) if own && ahead && cut => {
                    "2 or more places empty, the same 24 candidates"
                }
                _ => "OUTSIDE the document",
            };
            *forms.entry((reports.join(", "), form)).or_default() += 1;
        }
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        correcting.join().expect("the writer's thread")
    });
    host.spent();
    let mut text = format!(
        "\n### A memory corrected under a Find of both sources ({corrections} corrections meanwhile; limit 32)\n\n"
    );
    text.push_str(
        "| reports of memory, host_records | form of the results | Finds |\n| --- | --- | --- |\n",
    );
    for ((reports, form), count) in &forms {
        writeln!(text, "| {reports} | {form} | {count} |").expect("a line");
    }
    println!("{text}");
    if let Some(path) = std::env::var_os("OUTSIDE_H475_TABLE") {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path);
        file.and_then(|mut file| file.write_all(text.as_bytes()))
            .expect("the table's file");
    }
    drop(host);
    provider.stop().expect("the daemon stops");
    let outside: Vec<_> = forms
        .keys()
        .filter(|seen| seen.1.starts_with("OUTSIDE"))
        .collect();
    assert_eq!(outside, Vec::<&(String, &str)>::new());
}
