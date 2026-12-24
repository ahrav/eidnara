//! The sixth draw of `draws.rs`: writes that race calls. One thread writes to one workspace's memory while another
//! sends Reads and Finds of it through the gateway library over one fixture daemon, and each answer is held to the
//! scripted provider's at one of the states the call could have read, or to a form the contract allows a call that a
//! write crossed: a Read that answers `unavailable` where its memory moved, and a Find that leaves out results that
//! moved, with `partial` and `read_interrupted`.
//!
//! A Find that returns a result corrected before its answer was made equals a state the call could have read, so this
//! lane does not tell the two apart; the tests over the gateway's seam hold that rule (`scripted.rs`).

use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use portable_conformance::{Memory, Provider, ScriptedProvider, Statement, Stored};
use portable_contract::{
    BindBody, Coverage, DEADLINE_MS, FindBody, FindRequest, FindResult, Freshness, Gap,
    MemoryContent, ReadBody, ReadOutcome, ReadRequest, SourceReport,
};

use super::bind_request;
use super::draws::{FAULT_SEEDS, Fault, SEEDS, Wrapped, passes_the_generated_sequences};
use super::sequences::{Rng, sent, words};

/// A write of the race: a put, or a correction or a retirement of the memory at a place.
#[derive(Debug)]
enum Write {
    Put(String),
    Correct(usize, String),
    Retire(usize),
}

impl Write {
    /// The memory the write moves.
    fn moves(&self) -> Option<usize> {
        match self {
            Self::Put(_) => None,
            Self::Correct(at, _) | Self::Retire(at) => Some(*at),
        }
    }
}

/// A call of the race: a Read of a memory's first pair, or a Find.
#[derive(Debug)]
enum Call {
    Read(usize),
    Find(String, u32),
}

/// A call's answer.
#[derive(Debug, Clone, PartialEq)]
enum Answer {
    Read(ReadBody),
    Find(FindBody),
}

/// The race of a seed: the memories it begins with, its writes in order, and the calls its reader repeats.
struct Race {
    base: Vec<String>,
    writes: Vec<Write>,
    calls: Vec<Call>,
}

/// 4 to 11 memories, 15 to 34 writes, a Read of each first memory and six Finds. Half of the races send most writes
/// to one or two memories, so that one record moves at lookup after lookup.
fn drawn(seed: u64) -> Race {
    let mut rng = Rng(seed);
    let base: Vec<String> = (0..4 + rng.below(8))
        .map(|_| words(&mut rng, 1, 3))
        .collect();
    let mut live: Vec<usize> = (0..base.len()).collect();
    let hot = rng.chance(50).then(|| [rng.pick(&live), rng.pick(&live)]);
    let mut count = base.len();
    let writes = (0..15 + rng.below(20))
        .map(|_| {
            let roll = rng.below(100);
            let at = match hot {
                Some(hot) if rng.chance(85) => rng.pick(&hot),
                _ => rng.pick(&live),
            };
            if roll < 70 {
                Write::Correct(at, words(&mut rng, 1, 3))
            } else if roll < 80 && live.len() > 2 && hot.is_none_or(|hot| !hot.contains(&at)) {
                live.retain(|&kept| kept != at);
                Write::Retire(at)
            } else {
                live.push(count);
                count += 1;
                Write::Put(words(&mut rng, 1, 3))
            }
        })
        .collect();
    let finds = (0..6).map(|_| Call::Find(words(&mut rng, 1, 2), rng.pick(&[1, 2, 3, 5, 32])));
    let calls = (0..base.len()).map(Call::Read).chain(finds).collect();
    Race {
        base,
        writes,
        calls,
    }
}

const WORKSPACE: &str = "race";

/// The pairs a provider returned for each memory, in the order of their puts, the put's own pair first.
type Pairs = Vec<Vec<Stored>>;

fn write(provider: &mut dyn Provider, pairs: &mut Pairs, write: &Write) {
    let latest = |at: usize| pairs[at].last().expect("a put's pair").clone();
    let statement = match write {
        Write::Put(text) => Statement::Put {
            workspace: WORKSPACE.to_owned(),
            memory: Memory {
                content: MemoryContent {
                    category: "DECISION".to_owned(),
                    summary: text.clone(),
                    rationale: String::new(),
                },
                writer: "assistant".to_owned(),
                lineage: format!("l-{}", pairs.len()),
            },
        },
        Write::Correct(at, text) => {
            let Stored { key, revision } = latest(*at);
            Statement::Correct {
                key,
                revision,
                summary: text.clone(),
                rationale: String::new(),
            }
        }
        Write::Retire(at) => {
            let Stored { key, revision } = latest(*at);
            Statement::Retire { key, revision }
        }
    };
    match (write, provider.seed(&statement)) {
        (Write::Put(_), Ok(Some(pair))) => pairs.push(vec![pair]),
        (Write::Correct(at, _), Ok(Some(pair))) => pairs[*at].push(pair),
        (Write::Retire(_), Ok(None)) => {}
        (_, answer) => panic!("{write:?} answered {answer:?}"),
    }
}

/// Opens a store with the memories the race begins with.
fn begun(provider: &mut dyn Provider, race: &Race) -> Pairs {
    provider.open(None).expect("a store opens");
    let workspace = Statement::Workspace {
        workspace: WORKSPACE.to_owned(),
        directory: None,
        existing_project: false,
        resolves: true,
    };
    provider.seed(&workspace).expect("a workspace");
    let mut pairs = Pairs::new();
    for text in &race.base {
        write(provider, &mut pairs, &Write::Put(text.clone()));
    }
    pairs
}

fn bound(provider: &mut dyn Provider) -> String {
    let request = bind_request("b", &[1], WORKSPACE, "p-1");
    match provider.bind("g", &sent(request)).expect("a Bind").body {
        BindBody::Bound { handle, .. } => handle,
        refused @ BindBody::Refused { .. } => panic!("{refused:?}"),
    }
}

fn ask(provider: &mut dyn Provider, handle: &str, first: &[Stored], call: &Call) -> Answer {
    match call {
        Call::Read(at) => {
            let Stored { key, revision } = first[*at].clone();
            let request = ReadRequest {
                request_id: "r".to_owned(),
                handle: handle.to_owned(),
                source: "memory".to_owned(),
                key,
                revision,
                deadline_ms: DEADLINE_MS.1,
            };
            Answer::Read(provider.read("g", &sent(request)).expect("a Read").body)
        }
        Call::Find(query, limit) => {
            let request = FindRequest {
                request_id: "f".to_owned(),
                handle: handle.to_owned(),
                query: query.clone(),
                sources: vec!["memory".to_owned()],
                limit: *limit,
                deadline_ms: DEADLINE_MS.1,
                candidates: None,
            };
            Answer::Find(provider.find("g", &sent(request)).expect("a Find").body)
        }
    }
}

/// `answer` with each pair in names both providers share: the memory's place as its key, and the revision's place
/// among those the memory held. A key no write returned keeps its own bytes, and such a revision takes no place.
fn named(mut answer: Answer, call: &Call, pairs: &Pairs) -> Answer {
    let version = |at: usize, revision: u64| {
        let place = pairs[at].iter().position(|pair| pair.revision == revision);
        place.map_or(u64::MAX, |place| place as u64)
    };
    let name = |key: &mut String, revision: &mut u64| {
        if let Some(at) = pairs.iter().position(|held| held[0].key == *key) {
            *key = at.to_string();
            *revision = version(at, *revision);
        }
    };
    match (&mut answer, call) {
        (Answer::Find(FindBody::Found { results, .. }), _) => {
            for FindResult { key, revision, .. } in results {
                name(key, revision);
            }
        }
        (Answer::Read(ReadBody::Answered(outcome)), Call::Read(at)) => match outcome {
            ReadOutcome::Content { revision, .. } => *revision = version(*at, *revision),
            ReadOutcome::Changed { key, revision } => name(key, revision),
            _ => {}
        },
        _ => {}
    }
    answer
}

/// The scripted provider's answer to each call at each state: ahead of any write, and behind each in turn.
fn states(race: &Race) -> Vec<Vec<Answer>> {
    let mut scripted = ScriptedProvider::memory_only();
    let mut pairs = begun(&mut scripted, race);
    let handle = bound(&mut scripted);
    let first: Vec<Stored> = pairs.iter().map(|held| held[0].clone()).collect();
    let answers = |scripted: &mut ScriptedProvider, pairs: &Pairs| -> Vec<Answer> {
        (race.calls.iter())
            .map(|call| named(ask(scripted, &handle, &first, call), call, pairs))
            .collect()
    };
    let mut states = vec![answers(&mut scripted, &pairs)];
    for step in &race.writes {
        write(&mut scripted, &mut pairs, step);
        states.push(answers(&mut scripted, &pairs));
    }
    states
}

/// A call as the reader sent it: its place, the writes that had ended when it began, the writes that had begun when
/// it ended, and its answer.
struct Asked {
    call: usize,
    ended: usize,
    begun: usize,
    answer: Answer,
}

/// The report of a Find that left a result out.
fn interrupted() -> Vec<SourceReport> {
    let (gap, freshness) = (Gap::ReadInterrupted, Freshness::Current);
    vec![SourceReport {
        source: "memory".to_owned(),
        coverage: Coverage::Partial { gap, freshness },
    }]
}

/// Whether the answer is one of a state in the call's window, or a form the contract allows a call that a write
/// crossed.
fn allowed(race: &Race, states: &[Vec<Answer>], asked: &Asked) -> bool {
    let Asked {
        call,
        ended,
        begun,
        answer,
    } = asked;
    let moved = |from: usize, memory: usize| {
        let crossing = &race.writes[from..*begun];
        crossing.iter().any(|write| write.moves() == Some(memory))
    };
    let mut window = *ended..=*begun;
    if window.clone().any(|state| states[state][*call] == *answer) {
        return true;
    }
    match (answer, &race.calls[*call]) {
        (Answer::Read(body), Call::Read(memory)) => {
            *body == ReadBody::Answered(ReadOutcome::Unavailable) && moved(*ended, *memory)
        }
        (Answer::Find(FindBody::Found { results, sources }), _) => {
            // The state's results in their order, but for one or more whose memory a write moved behind that state.
            let left_out = |state: usize| {
                let Answer::Find(FindBody::Found { results: whole, .. }) = &states[state][*call]
                else {
                    return false;
                };
                let mut kept = results.iter().peekable();
                let accounted = whole.iter().all(|result| {
                    kept.next_if_eq(&result).is_some()
                        || moved(state, result.key.parse().expect("a place"))
                });
                accounted && kept.next().is_none() && results.len() < whole.len()
            };
            *sources == interrupted() && window.any(left_out)
        }
        _ => false,
    }
}

/// Runs the race of `seed` on the library with `fault`: each answer that is not [`allowed`], and how many Reads a
/// correction of their memory crossed.
fn raced(seed: u64, fault: Option<Fault>) -> (Vec<String>, usize) {
    let race = drawn(seed);
    let mut library = Wrapped::new(fault);
    let mut pairs = begun(&mut library, &race);
    let first: Vec<Stored> = pairs.iter().map(|held| held[0].clone()).collect();
    let mut reader = library.beside();
    let handle = bound(&mut reader);
    let (begun, ended) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let mut calls = Vec::new();
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| {
            for (number, step) in (1..).zip(&race.writes) {
                begun.store(number, SeqCst);
                write(&mut library, &mut pairs, step);
                ended.store(number, SeqCst);
            }
        });
        // The last round begins behind the last write.
        let mut last = false;
        while !last {
            last = writer.is_finished();
            for (number, call) in race.calls.iter().enumerate() {
                let ended = ended.load(SeqCst);
                let answer = ask(&mut reader, &handle, &first, call);
                let begun = begun.load(SeqCst);
                calls.push(Asked {
                    call: number,
                    ended,
                    begun,
                    answer,
                });
            }
        }
    });
    let states = states(&race);
    let (mut wrong, mut crossed) = (Vec::new(), 0);
    for mut asked in calls {
        let call = &race.calls[asked.call];
        asked.answer = named(asked.answer, call, &pairs);
        let crossing = &race.writes[asked.ended..asked.begun];
        crossed += usize::from(crossing.iter().any(|write| {
            matches!((write, call), (Write::Correct(at, _), Call::Read(read)) if at == read)
        }));
        if !allowed(&race, &states, &asked) {
            let window: Vec<&Answer> = (states[asked.ended..=asked.begun].iter())
                .map(|state| &state[asked.call])
                .collect();
            wrong.push(format!(
                "seed {seed}: {call:?} behind {} writes, crossed by {crossing:?}, answered\n  {:?}\n  and the states \
                 of its window answer\n  {window:?}",
                asked.ended, asked.answer
            ));
        }
    }
    (wrong, crossed)
}

/// KR1 and the rule of one state: over the races of the lane's seeds each answer is one of a state in its call's
/// window or a form the contract allows a call that a write crossed, and corrections cross Reads of their memory.
#[test]
fn calls_that_writes_race_answer_from_one_state() {
    let mut crossed = 0;
    for seed in 0..SEEDS {
        let (wrong, reads) = raced(seed, None);
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        crossed += reads;
    }
    println!("{SEEDS} races, {crossed} Reads crossed by a correction");
    assert!(crossed > 0, "no correction crossed a Read of its memory");
}

/// [`allowed`] over calls that a correction of the first of two memories crossed or did not: a Find that leaves out
/// the memory that moved, and a Read of it that answers `unavailable`, are allowed where the write crossed the call,
/// and no answer that leaves out the other memory, reports a gap beside every result or none beside a missing one.
#[test]
fn a_race_allows_a_crossed_call_the_forms_of_the_contract_alone() {
    let text = || "alpha".to_owned();
    let race = Race {
        base: vec![text(), text()],
        writes: vec![Write::Correct(0, text())],
        calls: vec![Call::Read(0), Call::Read(1), Call::Find(text(), 5)],
    };
    let states = states(&race);
    let Answer::Find(FindBody::Found { results, sources }) = &states[0][2] else {
        panic!("a Find with results: {:?}", states[0][2]);
    };
    let [other, moved] = &results[..] else {
        panic!("both memories, the later put first: {results:?}");
    };
    let find = |results: &[&FindResult], sources: &[SourceReport]| {
        Answer::Find(FindBody::Found {
            results: results.iter().copied().cloned().collect(),
            sources: sources.to_vec(),
        })
    };
    let read = |outcome| Answer::Read(ReadBody::Answered(outcome));
    let gap = interrupted();
    for (call, begun, answer, allows) in [
        (2, 1, find(&[other], &gap), true),
        (2, 0, find(&[other], &gap), false),
        (2, 1, find(&[moved], &gap), false),
        (2, 1, find(&[other, moved], &gap), false),
        (2, 1, find(&[other], sources), false),
        (2, 1, find(&[other], &[]), false),
        (0, 1, read(ReadOutcome::Unavailable), true),
        (0, 0, read(ReadOutcome::Unavailable), false),
        (1, 1, read(ReadOutcome::Unavailable), false),
        (0, 1, read(ReadOutcome::Missing), false),
    ] {
        let asked = Asked {
            call,
            ended: 0,
            begun,
            answer,
        };
        let said = format!(
            "{:?} crossed by {begun}: {:?}",
            race.calls[call], asked.answer
        );
        assert_eq!(allowed(&race, &states, &asked), allows, "{said}");
    }
}

#[test]
fn a_fault_passes_the_tree_s_sequences_and_a_race_fails_one_that_misses_a_correction() {
    let fault = Fault::MissesARacedCorrection;
    passes_the_generated_sequences(fault);
    let failed = (0..FAULT_SEEDS).find_map(|seed| raced(seed, Some(fault)).0.pop());
    let wrong = failed.unwrap_or_else(|| panic!("no race sees {fault:?}"));
    println!("{fault:?}: {wrong}");
}
