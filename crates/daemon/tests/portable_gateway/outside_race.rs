//! An outside seat's race lane (h76, attack, review): writes of one workspace's memory run on one task while Finds
//! and Reads of it run on `OUTSIDE_READERS` others (one unless set), each through a gateway of its own on the
//! gateway library over the fixture daemon, and each answer is held to the scripted provider's answer at one of
//! the states the call could have read, or to a form the contract allows a call that a write crossed: a Find that
//! leaves out results a later write changed, with `partial` and `read_interrupted`, and a Read that answers
//! `unavailable`. `OUTSIDE_RACE_BASE` and `OUTSIDE_RACE_BYTES` set the memories the race begins with and the bytes
//! each holds, so a scan reads more than one page.
//!
//! The lane cannot tell a Find that returns a result corrected or retired before its answer was made from one that
//! read the earlier state, since both equal a state the call could have read; the tree's seam tests hold that rule.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Instant;

use portable_conformance::{Memory, Provider, ScriptedProvider, Sent, Statement, Stored};
use portable_contract::{
    BindBody, FindAnswer, FindBody, FindRequest, MemoryContent, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest,
};
use portable_gateway::{Gateway, Received, SeedMemory, SeedStatement, Written};
use serde_json::{Map, Value, json};

use super::conformance::admitted;
use super::sequences::Rng;
use super::{Daemon, bind_request};

const WORDS: [&str; 6] = ["alpha", "bravo", "charlie", "delta", "echo", "foxtrot"];

fn below(rng: &mut Rng, bound: usize) -> usize {
    (rng.next() % bound as u64) as usize
}

fn words(rng: &mut Rng, fewest: usize, most: usize) -> String {
    let count = fewest + below(rng, most - fewest + 1);
    let chosen: Vec<&str> = (0..count).map(|_| WORDS[below(rng, WORDS.len())]).collect();
    chosen.join(" ")
}

/// A write of the race: a put of a new memory, or a correction or a retirement of the memory at a place.
#[derive(Debug, Clone)]
enum Write {
    Put(String),
    Correct(usize, String),
    Retire(usize),
}

/// A call of the race: a Find, or a Read of a memory's pair as it stood when the race began.
#[derive(Debug, Clone)]
enum Probe {
    Find(String, u32),
    Read(usize),
}

/// The names both sides give what a provider returned: each memory's pairs in the order they were written.
#[derive(Default)]
struct Names {
    pairs: Vec<Vec<Stored>>,
}

impl Names {
    fn memory(&self, key: &str) -> Value {
        let at = (self.pairs.iter())
            .position(|pairs| pairs.first().is_some_and(|first| first.key == key));
        at.map_or_else(|| json!({"unknown_key": key}), |at| json!(at))
    }

    fn version(&self, key: &str, revision: u64) -> Value {
        let pairs =
            (self.pairs.iter()).find(|pairs| pairs.first().is_some_and(|first| first.key == key));
        pairs
            .and_then(|pairs| pairs.iter().position(|pair| pair.revision == revision))
            .map_or_else(|| json!({"unknown_revision": revision}), |at| json!(at))
    }

    fn found(&self, answer: &FindAnswer) -> Value {
        match &answer.body {
            FindBody::Refused { refusal } => json!({"refused": refusal}),
            FindBody::Found { results, sources } => {
                let results: Vec<Value> = (results.iter())
                    .map(|result| {
                        json!({"memory": self.memory(&result.key),
                            "version": self.version(&result.key, result.revision), "label": result.label})
                    })
                    .collect();
                json!({"results": results, "sources": sources})
            }
        }
    }

    fn read(&self, asked: &str, answer: &ReadAnswer) -> Value {
        match &answer.body {
            ReadBody::Refused { refusal } => json!({"refused": refusal}),
            ReadBody::Answered(ReadOutcome::Content {
                revision,
                content,
                provenance,
            }) => {
                json!({"outcome": "content", "version": self.version(asked, *revision), "text": content,
                    "provenance": provenance})
            }
            ReadBody::Answered(ReadOutcome::Changed { key, revision }) => {
                json!({"outcome": "changed", "memory": self.memory(key), "version": self.version(key, *revision)})
            }
            ReadBody::Answered(outcome) => json!(outcome),
        }
    }
}

/// A race of `seed`: the texts of its first memories, its writes in order, and its calls.
struct Plan {
    base: Vec<String>,
    writes: Vec<Write>,
    probes: Vec<Probe>,
}

fn plan(seed: u64) -> Plan {
    let mut rng = Rng(seed ^ 0x7261_6365);
    // With `OUTSIDE_RACE_BYTES` set, each memory of the race, and half of its later texts, holds that many bytes
    // of filler behind its words, and the race begins with `OUTSIDE_RACE_BASE` memories, so a scan reads more
    // than one page.
    let read = |name: &str| {
        std::env::var(name)
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
    };
    let pad = read("OUTSIDE_RACE_BYTES").unwrap_or(0);
    let most = read("OUTSIDE_RACE_BASE").unwrap_or(4 + below(&mut rng, 8));
    let base: Vec<String> = (0..most)
        .map(|_| {
            let text = words(&mut rng, 1, 3);
            if pad > 0 {
                format!("{text} {}", "~".repeat(pad))
            } else {
                text
            }
        })
        .collect();
    let mut live: Vec<usize> = (0..base.len()).collect();
    let mut count = base.len();
    // Half of the races write to two memories nearly alone, so one record moves at lookup after lookup.
    let hot = (below(&mut rng, 2) == 0)
        .then(|| [below(&mut rng, base.len()), below(&mut rng, base.len())]);
    let mut writes = Vec::new();
    for _ in 0..20 + below(&mut rng, 40) {
        let roll = below(&mut rng, 100);
        let pick = |rng: &mut Rng, live: &[usize]| match hot {
            Some(hot) if below(rng, 100) < 85 => hot[below(rng, 2)],
            _ => live[below(rng, live.len())],
        };
        if roll < 70 && !live.is_empty() {
            let at = pick(&mut rng, &live);
            if live.contains(&at) {
                writes.push(Write::Correct(at, padded(&mut rng, pad)));
                continue;
            }
        }
        if roll < 80 && live.len() > 2 {
            let at = pick(&mut rng, &live);
            if live.contains(&at) && hot.is_none_or(|hot| !hot.contains(&at)) {
                live.retain(|&kept| kept != at);
                writes.push(Write::Retire(at));
                continue;
            }
        }
        writes.push(Write::Put(padded(&mut rng, pad)));
        live.push(count);
        count += 1;
    }
    // The first pairs of at most twelve memories are read, so a race over a large store still turns to its Finds.
    let mut probes: Vec<Probe> = (0..base.len().min(12)).map(Probe::Read).collect();
    for _ in 0..6 {
        let limit = if below(&mut rng, 4) == 0 {
            32
        } else {
            1 + below(&mut rng, 5) as u32
        };
        probes.push(Probe::Find(words(&mut rng, 1, 2), limit));
    }
    Plan {
        base,
        writes,
        probes,
    }
}

fn find_request(handle: &str, query: &str, limit: u32) -> FindRequest {
    FindRequest {
        request_id: "f".to_owned(),
        handle: handle.to_owned(),
        query: query.to_owned(),
        sources: vec!["memory".to_owned()],
        limit,
        deadline_ms: 5_000,
        candidates: None,
    }
}

fn read_request(handle: &str, pair: &Stored) -> ReadRequest {
    ReadRequest {
        request_id: "r".to_owned(),
        handle: handle.to_owned(),
        source: "memory".to_owned(),
        key: pair.key.clone(),
        revision: pair.revision,
        deadline_ms: 5_000,
    }
}

fn sent<T>(request: T) -> Sent<T> {
    Sent {
        request,
        extra: Map::new(),
    }
}

/// The scripted provider's answer to each call at each state: before any write, and behind each write in order.
fn expected(plan: &Plan) -> Vec<Vec<Value>> {
    let mut provider = ScriptedProvider::memory_only();
    provider.open(None).expect("the scripted store opens");
    let workspace = "race".to_owned();
    let stated = Statement::Workspace {
        workspace: workspace.clone(),
        directory: None,
        existing_project: false,
        resolves: true,
    };
    provider.seed(&stated).expect("a workspace");
    let mut names = Names::default();
    let put = |provider: &mut ScriptedProvider, names: &mut Names, text: &str| {
        let at = names.pairs.len();
        let content = MemoryContent {
            category: "DECISION".to_owned(),
            summary: text.to_owned(),
            rationale: String::new(),
        };
        let memory = Memory {
            content,
            writer: "assistant".to_owned(),
            lineage: format!("l-{at}"),
        };
        let statement = Statement::Put {
            workspace: "race".to_owned(),
            memory,
        };
        let stored = provider.seed(&statement).expect("a put").expect("a pair");
        names.pairs.push(vec![stored]);
    };
    for text in &plan.base {
        put(&mut provider, &mut names, text);
    }
    let bound = provider
        .bind("g", &sent(bind_request("b", &[1], &workspace, "p-1")))
        .expect("a Bind");
    let BindBody::Bound { handle, .. } = bound.body else {
        panic!("the scripted provider refused the Bind");
    };
    let firsts: Vec<Stored> = names.pairs.iter().map(|pairs| pairs[0].clone()).collect();
    let answers = |provider: &mut ScriptedProvider, names: &Names| -> Vec<Value> {
        (plan.probes.iter())
            .map(|probe| match probe {
                Probe::Find(query, limit) => {
                    let request = find_request(&handle, query, *limit);
                    names.found(&provider.find("g", &sent(request)).expect("a Find"))
                }
                Probe::Read(at) => {
                    let request = read_request(&handle, &firsts[*at]);
                    names.read(
                        &firsts[*at].key,
                        &provider.read("g", &sent(request)).expect("a Read"),
                    )
                }
            })
            .collect()
    };
    let mut states = vec![answers(&mut provider, &names)];
    for write in &plan.writes {
        match write {
            Write::Put(text) => put(&mut provider, &mut names, text),
            Write::Correct(at, text) => {
                let Stored { key, revision } = names.pairs[*at].last().expect("a pair").clone();
                let statement = Statement::Correct {
                    key,
                    revision,
                    summary: text.clone(),
                    rationale: String::new(),
                };
                let stored = provider
                    .seed(&statement)
                    .expect("a correction")
                    .expect("a pair");
                names.pairs[*at].push(stored);
            }
            Write::Retire(at) => {
                let Stored { key, revision } = names.pairs[*at].last().expect("a pair").clone();
                provider
                    .seed(&Statement::Retire { key, revision })
                    .expect("a retirement");
            }
        }
        states.push(answers(&mut provider, &names));
    }
    states
}

/// A call's raw answer on the library, with the writes that had ended when it began and had begun when it ended.
enum Raw {
    Find(FindAnswer),
    Read(String, ReadAnswer),
}

/// The memories a write of the race touches after the state `from`, up to the write `to`.
fn touched(plan: &Plan, from: usize, to: usize) -> Vec<Value> {
    (plan.writes[from..to].iter())
        .filter_map(|write| match write {
            Write::Correct(at, _) | Write::Retire(at) => Some(json!(at)),
            Write::Put(_) => None,
        })
        .collect()
}

/// Whether `got`, answered by a call that began behind `began` writes and ended with `ended` begun, is an answer of
/// one state in that window, or a form the contract allows a call that a write crossed.
fn allowed(
    plan: &Plan,
    states: &[Vec<Value>],
    probe: usize,
    began: usize,
    ended: usize,
    got: &Value,
) -> bool {
    if (began..=ended).any(|state| states[state][probe] == *got) {
        return true;
    }
    match &plan.probes[probe] {
        Probe::Read(_) => got == &json!({"outcome": "unavailable"}),
        Probe::Find(..) => {
            let interrupted = got["sources"][0]["outcome"] == "partial"
                && got["sources"][0]["gap"] == "read_interrupted";
            let Some(results) = got["results"].as_array() else {
                return false;
            };
            interrupted
                && (began..=ended).any(|state| {
                    let whole = states[state][probe]["results"].as_array().expect("results");
                    let changed = touched(plan, state, ended);
                    // The results in order, each of the state's, and each one left out changed behind the state.
                    let mut rest = results.iter().peekable();
                    let kept = whole.iter().all(|result| {
                        if rest.peek() == Some(&result) {
                            rest.next();
                            true
                        } else {
                            changed.contains(&result["memory"])
                        }
                    });
                    kept && rest.peek().is_none()
                })
        }
    }
}

async fn race(seed: u64) -> Vec<String> {
    let plan = plan(seed);
    let states = expected(&plan);
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let workspace = format!("race{seed}");
    let seeder = bind_request("seed", &[1], &workspace, "seeder");
    let mut heads: Vec<Written> = Vec::new();
    let mut names = Names::default();
    for (at, text) in plan.base.iter().enumerate() {
        let lineage = format!("l-{at}");
        let memory = SeedMemory {
            category: "DECISION",
            summary: text,
            rationale: "",
            source_kind: "assistant",
            lineage: &lineage,
        };
        let statement = SeedStatement::Put {
            name: &format!("put-{at}"),
            memory,
            writer: "seeder",
        };
        let head = admitted(&config, &seeder, &statement).await.expect("a put");
        names.pairs.push(vec![Stored {
            key: head.object_id.clone(),
            revision: head.revision,
        }]);
        heads.push(head);
    }
    // One gateway for each reader, each under a principal of its own, so each holds a session of its own.
    let readers = std::env::var("OUTSIDE_READERS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(1usize);
    let mut gateways = Vec::new();
    for reader in 0..readers {
        let mut gateway = Gateway::new(config.clone());
        let bound = gateway
            .bind(&bind_request("b", &[1], &workspace, &format!("p-{reader}")))
            .await;
        let BindBody::Bound { handle, .. } = bound.body else {
            panic!("the library refused the Bind: {:?}", bound.body);
        };
        gateways.push((gateway, handle));
    }
    let firsts: Vec<Stored> = names.pairs.iter().map(|pairs| pairs[0].clone()).collect();
    let (begun, ended, done) = (
        Arc::new(AtomicUsize::new(0)),
        Arc::new(AtomicUsize::new(0)),
        Arc::new(AtomicBool::new(false)),
    );
    let writer = {
        let (begun, ended, done) = (Arc::clone(&begun), Arc::clone(&ended), Arc::clone(&done));
        let (writes, config, seeder) = (plan.writes.clone(), config.clone(), seeder.clone());
        let mut pairs = names.pairs.clone();
        tokio::spawn(async move {
            for (number, write) in writes.iter().enumerate() {
                begun.store(number + 1, Ordering::SeqCst);
                match write {
                    Write::Put(text) => {
                        let at = pairs.len();
                        let lineage = format!("l-{at}");
                        let memory = SeedMemory {
                            category: "DECISION",
                            summary: text,
                            rationale: "",
                            source_kind: "assistant",
                            lineage: &lineage,
                        };
                        let statement = SeedStatement::Put {
                            name: &format!("put-{at}"),
                            memory,
                            writer: "seeder",
                        };
                        let head = admitted(&config, &seeder, &statement).await.expect("a put");
                        pairs.push(vec![Stored {
                            key: head.object_id.clone(),
                            revision: head.revision,
                        }]);
                        heads.push(head);
                    }
                    Write::Correct(at, text) => {
                        let lineage = format!("l-{at}");
                        let memory = SeedMemory {
                            category: "DECISION",
                            summary: text,
                            rationale: "",
                            source_kind: "assistant",
                            lineage: &lineage,
                        };
                        let statement = SeedStatement::Correct {
                            predecessor: &heads[*at],
                            memory,
                            writer: "seeder",
                        };
                        let head = admitted(&config, &seeder, &statement)
                            .await
                            .expect("a correction");
                        let key = pairs[*at][0].key.clone();
                        pairs[*at].push(Stored {
                            key,
                            revision: head.revision,
                        });
                        heads[*at] = head;
                    }
                    Write::Retire(at) => {
                        let statement = SeedStatement::Retire {
                            memory: &heads[*at],
                            writer: "seeder",
                        };
                        admitted(&config, &seeder, &statement)
                            .await
                            .expect("a retirement");
                    }
                }
                ended.store(number + 1, Ordering::SeqCst);
            }
            done.store(true, Ordering::SeqCst);
            pairs
        })
    };
    let plan = Arc::new(plan);
    let firsts = Arc::new(firsts);
    let mut tasks = Vec::new();
    for (gateway, handle) in gateways {
        let (plan, firsts) = (Arc::clone(&plan), Arc::clone(&firsts));
        let (begun, ended, done) = (Arc::clone(&begun), Arc::clone(&ended), Arc::clone(&done));
        tasks.push(tokio::spawn(async move {
            let mut calls: Vec<(usize, usize, usize, Raw)> = Vec::new();
            let mut last_round = false;
            while !last_round {
                last_round = done.load(Ordering::SeqCst);
                for (number, probe) in plan.probes.iter().enumerate() {
                    let began = ended.load(Ordering::SeqCst);
                    let raw = match probe {
                        Probe::Find(query, limit) => Raw::Find(
                            gateway
                                .find(&find_request(&handle, query, *limit), Received::now())
                                .await,
                        ),
                        Probe::Read(at) => {
                            let answer = gateway
                                .read(&read_request(&handle, &firsts[*at]), Instant::now())
                                .await;
                            Raw::Read(firsts[*at].key.clone(), answer)
                        }
                    };
                    calls.push((number, began, begun.load(Ordering::SeqCst), raw));
                }
            }
            gateway.close().await;
            calls
        }));
    }
    let mut calls: Vec<(usize, usize, usize, Raw)> = Vec::new();
    for task in tasks {
        calls.extend(task.await.expect("a reader ends"));
    }
    names.pairs = writer.await.expect("the writer ends");
    let mut faults = Vec::new();
    let (mut crossed, mut later, mut interrupted, mut unavailable) = (0, 0, 0, 0);
    for (number, began, ended, raw) in &calls {
        let got = match raw {
            Raw::Find(answer) => names.found(answer),
            Raw::Read(key, answer) => names.read(key, answer),
        };
        crossed += usize::from(began != ended);
        later += usize::from(states[*began][*number] != got);
        interrupted += usize::from(got["sources"][0]["gap"] == "read_interrupted");
        unavailable += usize::from(got == json!({"outcome": "unavailable"}));
        if !allowed(&plan, &states, *number, *began, *ended, &got) {
            let window: Vec<&Value> = (*began..=*ended)
                .map(|state| &states[state][*number])
                .collect();
            faults.push(format!(
                "seed {seed} call {:?} behind {began} writes, {ended} begun at its end\n  got: {got}\n  the states' answers: {window:?}\n  the writes it crossed: {:?}",
                plan.probes[*number],
                &plan.writes[*began..*ended]
            ));
        }
    }
    println!(
        "OUTSIDE-RACE seed {seed}: {} writes, {} calls, {crossed} with a write in their window, {later} not the \
         answer of the state they began at, {interrupted} Finds interrupted, {unavailable} Reads unavailable, {} faults",
        plan.writes.len(),
        calls.len(),
        faults.len()
    );
    faults
}

#[test]
#[ignore = "the outside seat's race lane; run with OUTSIDE_SEED_FROM and OUTSIDE_SEED_TO"]
fn outside_writes_racing_calls_answer_from_one_state() {
    let read = |name: &str, default: u64| {
        std::env::var(name)
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(default)
    };
    let (from, to) = (read("OUTSIDE_SEED_FROM", 0), read("OUTSIDE_SEED_TO", 4));
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .expect("a runtime");
    let began = Instant::now();
    let mut differing = Vec::new();
    for seed in from..to {
        let faults = runtime.block_on(race(seed));
        for fault in faults.iter().take(3) {
            println!("OUTSIDE-DIFFERENCE race {fault}\nOUTSIDE-END");
        }
        if !faults.is_empty() {
            differing.push(seed);
        }
    }
    println!(
        "OUTSIDE-SUMMARY race seeds {from}..{to}: {} differ {:?} in {:.1} s",
        differing.len(),
        differing,
        began.elapsed().as_secs_f64()
    );
    assert!(differing.is_empty(), "seeds {differing:?} differ");
}

/// One to three words, and behind them, in half of the draws, `pad` bytes that hold no word.
fn padded(rng: &mut Rng, pad: usize) -> String {
    let text = words(rng, 1, 3);
    if pad > 0 && below(rng, 2) == 0 {
        format!("{text} {}", "~".repeat(pad))
    } else {
        text
    }
}
