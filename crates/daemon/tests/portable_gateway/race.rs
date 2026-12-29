//! The sixth draw of `draws.rs`: writes that race calls. One thread writes to one workspace's memory while another
//! sends Reads and Finds of it through the gateway library over one fixture daemon, and each answer is held to the
//! scripted provider's at one of the states the call could have read, or to a form the contract allows a call that a
//! write crossed: a Read that answers `unavailable` where its memory moved, and a Find that leaves out results that
//! moved, with `partial` and `read_interrupted`. The reader sends its calls in turn, so no answer is of a state older
//! than one before it.
//!
//! A Find that returns a result corrected before its answer was made equals a state the call could have read, so this
//! lane does not tell the two apart; the tests over the gateway's seam hold that rule (`scripted.rs`).

use std::ops::RangeInclusive;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use portable_conformance::{Memory, Provider, ScriptedProvider, Statement, Stored};
use portable_contract::{
    Coverage, DEADLINE_MS, FindBody, FindRequest, FindResult, Freshness, Gap, MemoryContent,
    ReadBody, ReadOutcome, ReadRequest, SourceReport,
};

use super::draws::{FAULT_SEEDS, Fault, SEEDS, Wrapped, passes_the_generated_sequences, taken};
use super::sequences::{Rng, sent, words};
use super::{bind_request, handle_of};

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

/// 4 to 11 memories, 15 to 34 writes, which keep the lane's races near a minute, a Read of each first memory and six
/// Finds. Half of the races send most writes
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
                author: None,
                own: false,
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
fn opened(provider: &mut dyn Provider, race: &Race) -> Pairs {
    provider.open(None).expect("a store opens");
    let workspace = Statement::Workspace {
        workspace: WORKSPACE.to_owned(),
        directory: None,
        existing_project: false,
        resolves: true,
        has_repository: true,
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
    let answer = provider.bind("g", &sent(request)).expect("a Bind");
    assert_eq!(answer.request_id.as_deref(), Some("b"));
    handle_of(&answer)
}

/// The answer to `call`, the `number`th of its gateway, whose request id it echoes.
fn ask(
    provider: &mut dyn Provider,
    handle: &str,
    first: &[Stored],
    call: &Call,
    number: usize,
) -> Answer {
    let request_id = format!("r{number}");
    let (echoed, answer) = match call {
        Call::Read(at) => {
            let Stored { key, revision } = first[*at].clone();
            let request = ReadRequest {
                request_id: request_id.clone(),
                handle: handle.to_owned(),
                source: "memory".to_owned(),
                key,
                revision,
                deadline_ms: DEADLINE_MS.1,
            };
            let answer = provider.read("g", &sent(request)).expect("a Read");
            (answer.request_id, Answer::Read(answer.body))
        }
        Call::Find(query, limit) => {
            let request = FindRequest {
                request_id: request_id.clone(),
                handle: handle.to_owned(),
                query: query.clone(),
                sources: vec!["memory".to_owned()],
                limit: *limit,
                deadline_ms: DEADLINE_MS.1,
                candidates: None,
            };
            let answer = provider.find("g", &sent(request)).expect("a Find");
            (answer.request_id, Answer::Find(answer.body))
        }
    };
    assert_eq!(echoed, Some(request_id), "{call:?} answered {answer:?}");
    answer
}

/// `answer` with each pair in names both providers share: the memory's place as its key, and the revision's place
/// among those the memory held. A key no write returned is marked as unknown, which no place is, and such a revision
/// takes no place.
fn named(mut answer: Answer, call: &Call, pairs: &Pairs) -> Answer {
    let version = |at: usize, revision: u64| {
        let place = pairs[at].iter().position(|pair| pair.revision == revision);
        place.map_or(u64::MAX, |place| place as u64)
    };
    let name = |key: &mut String, revision: &mut u64| {
        if let Some(at) = pairs.iter().position(|held| held[0].key == *key) {
            *key = at.to_string();
            *revision = version(at, *revision);
        } else {
            *key = format!("unknown:{key}");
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
    let mut pairs = opened(&mut scripted, race);
    let handle = bound(&mut scripted);
    let first: Vec<Stored> = pairs.iter().map(|held| held[0].clone()).collect();
    let mut number = 0;
    let mut answers = |scripted: &mut ScriptedProvider, pairs: &Pairs| -> Vec<Answer> {
        (race.calls.iter())
            .map(|call| {
                number += 1;
                named(ask(scripted, &handle, &first, call, number), call, pairs)
            })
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
/// it ended, its answer, and whether the library's fault changed that.
struct Asked {
    call: usize,
    ended: usize,
    begun: usize,
    answer: Answer,
    faulted: bool,
}

/// What an answer is: one of a state in its call's window, a form the contract allows a call that a write crossed, or
/// neither.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Verdict {
    OfAState,
    Excused,
    Wrong,
}

/// The report of a Find that left a result out.
fn interrupted() -> Vec<SourceReport> {
    let (gap, freshness) = (Gap::ReadInterrupted, Freshness::Current);
    vec![SourceReport {
        source: "memory".to_owned(),
        coverage: Coverage::Partial { gap, freshness },
    }]
}

/// KR1: the verdict on each answer of `asked`, the calls of one reader in turn, and the oldest state of the window it was
/// judged in. A call reads no state older than the oldest that an answer before it can be of, so that state narrows the
/// later windows.
fn judged(race: &Race, states: &[Vec<Answer>], asked: &[Asked]) -> Vec<(Verdict, usize)> {
    let mut oldest = 0;
    let verdict = |asked: &Asked| {
        let from = oldest.max(asked.ended);
        let window = from..=asked.begun;
        let answers = |state: &usize| states[*state][asked.call] == asked.answer;
        if let Some(state) = window.clone().find(answers) {
            // An answer the fault made up tells of no state.
            oldest = if asked.faulted { oldest } else { state };
            (Verdict::OfAState, from)
        } else if excused(race, states, asked, window) {
            (Verdict::Excused, from)
        } else {
            (Verdict::Wrong, from)
        }
    };
    asked.iter().map(verdict).collect()
}

/// Whether the answer is a form the contract allows a call that a write of `window` crossed.
fn excused(
    race: &Race,
    states: &[Vec<Answer>],
    asked: &Asked,
    window: RangeInclusive<usize>,
) -> bool {
    let moved = |from: usize, to: usize, memory: usize| {
        let crossing = &race.writes[from..to];
        crossing.iter().any(|write| write.moves() == Some(memory))
    };
    match (&asked.answer, &race.calls[asked.call]) {
        (Answer::Read(body), Call::Read(memory)) => {
            *body == ReadBody::Answered(ReadOutcome::Unavailable)
                && moved(*window.start(), asked.begun, *memory)
        }
        (Answer::Find(FindBody::Found { results, sources }), _) => {
            // The results of the state the scan read, in their order, but for those whose memory a write moved between
            // it and one later state, at which the results were checked.
            let checked_at = |scan: usize, checked: usize| {
                let Answer::Find(FindBody::Found { results: whole, .. }) =
                    &states[scan][asked.call]
                else {
                    return false;
                };
                let stands = |result: &&FindResult| {
                    !moved(scan, checked, result.key.parse().expect("a place"))
                };
                results.len() < whole.len() && whole.iter().filter(stands).eq(results)
            };
            *sources == interrupted()
                && (window.clone())
                    .any(|scan| (scan..=asked.begun).any(|checked| checked_at(scan, checked)))
        }
        _ => false,
    }
}

/// What the race of a seed gave: each wrong answer and whether the fault made it, the answers that are excused, and the
/// Reads with a correction of their memory in their window.
struct Raced {
    wrong: Vec<(bool, String)>,
    excused: usize,
    crossed: usize,
}

/// The writes of a race as its two threads count them: how many have begun and how many have ended.
#[derive(Default)]
struct Progress {
    begun: AtomicUsize,
    ended: AtomicUsize,
}

impl Progress {
    /// Makes the write of `number`, counted from 1: begun ahead of it and ended behind it.
    fn write(&self, number: usize, write: impl FnOnce()) {
        self.begun.store(number, SeqCst);
        write();
        self.ended.store(number, SeqCst);
    }

    /// What `call` answers, behind the writes that had ended when it began and ahead of those that had begun when it
    /// ended: the first and the last state its answer can be of.
    fn call<T>(&self, call: impl FnOnce() -> T) -> (usize, usize, T) {
        let ended = self.ended.load(SeqCst);
        let answer = call();
        (ended, self.begun.load(SeqCst), answer)
    }
}

/// Runs the race of `seed` on the library with `fault`.
fn raced(seed: u64, fault: Option<Fault>) -> Raced {
    let race = drawn(seed);
    let mut library = Wrapped::new(fault);
    let mut pairs = opened(&mut library, &race);
    let first: Vec<Stored> = pairs.iter().map(|held| held[0].clone()).collect();
    let mut reader = library.beside();
    let handle = bound(&mut reader);
    let progress = Progress::default();
    let mut asked: Vec<Asked> = Vec::new();
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| {
            for (number, step) in (1..).zip(&race.writes) {
                progress.write(number, || write(&mut library, &mut pairs, step));
            }
        });
        // The last round begins behind the last write.
        let mut last = false;
        while !last {
            last = writer.is_finished();
            for (at, call) in race.calls.iter().enumerate() {
                let number = asked.len();
                let (ended, begun, answer) =
                    progress.call(|| ask(&mut reader, &handle, &first, call, number));
                asked.push(Asked {
                    call: at,
                    ended,
                    begun,
                    answer,
                    faulted: reader.acted,
                });
            }
        }
    });
    for asked in &mut asked {
        asked.answer = named(asked.answer.clone(), &race.calls[asked.call], &pairs);
    }
    let states = states(&race);
    let verdicts = judged(&race, &states, &asked);
    let mut raced = Raced {
        wrong: Vec::new(),
        excused: 0,
        crossed: 0,
    };
    for (asked, (verdict, from)) in asked.iter().zip(verdicts) {
        let call = &race.calls[asked.call];
        let crossing = &race.writes[asked.ended..asked.begun];
        raced.crossed += usize::from(crossing.iter().any(|write| {
            matches!((write, call), (Write::Correct(at, _), Call::Read(read)) if at == read)
        }));
        raced.excused += usize::from(verdict == Verdict::Excused);
        if verdict == Verdict::Wrong {
            let window: Vec<&Answer> = (states[from..=asked.begun].iter())
                .map(|state| &state[asked.call])
                .collect();
            let said = format!(
                "seed {seed}: {call:?} behind {} writes, crossed by {crossing:?}, answered\n  {:?}\n  and the states \
                 {from} and later of its window answer\n  {window:?}",
                asked.ended, asked.answer
            );
            raced.wrong.push((asked.faulted, said));
        }
    }
    raced
}

/// KR1 and the rule of one state: over the races of the lane's seeds each answer is one of a state in its call's
/// window or a form the contract allows a call that a write crossed, and Reads have corrections of their memory in their
/// windows. `read.rs` places a correction between the two calls of one Read.
#[test]
fn calls_that_writes_race_answer_from_one_state() {
    let races = taken(SEEDS);
    let (mut crossed, mut excused) = (0, 0);
    for seed in 0..races {
        let raced = raced(seed, None);
        let wrong: Vec<String> = raced.wrong.into_iter().map(|(_, said)| said).collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        crossed += raced.crossed;
        excused += raced.excused;
    }
    println!("{races} races, {crossed} Reads crossed by a correction, {excused} answers excused");
    assert!(crossed > 0, "no correction crossed a Read of its memory");
}

/// The reader's notes of a call, by hand: a call's window runs from the writes that had ended when it began to those
/// that had begun when it ended. So a write that a call crosses, at either end or whole, is in the call's window, and a
/// write that ended ahead of the call is behind the window's start: a reader that noted no write as ended would take an
/// answer of a state older than the call, which is KR1's own counterexample.
#[test]
fn a_call_s_window_holds_the_writes_that_cross_it_and_none_that_ended_ahead_of_it() {
    let progress = Progress::default();
    assert_eq!(progress.call(|| ()), (0, 0, ()), "ahead of any write");
    let whole = progress.call(|| progress.write(1, || ()));
    assert_eq!(whole, (0, 1, ()), "a write inside the call");
    progress.write(2, || {
        assert_eq!(progress.call(|| ()), (1, 2, ()), "a call inside a write");
    });
    assert_eq!(progress.call(|| ()), (2, 2, ()), "behind both writes");
}

/// A race of the memories 0 and 1 of one text, a Read of each and a Find of both, with `writes`, and its states.
fn small(writes: Vec<Write>) -> (Race, Vec<Vec<Answer>>) {
    let text = || "alpha".to_owned();
    let race = Race {
        base: vec![text(), text()],
        writes,
        calls: vec![Call::Read(0), Call::Read(1), Call::Find(text(), 5)],
    };
    let states = states(&race);
    (race, states)
}

/// KR1: [`judged`] by the contract's words, a call at a time. A Read of a memory that moved may answer `unavailable`,
/// and a Find may leave out what moved ahead of one moment, where the write crossed the call. An answer of a state is
/// taken in that state's window alone. No answer leaves out another memory, reports a gap beside every result or none
/// beside a missing one.
#[test]
fn a_race_allows_a_crossed_call_the_forms_of_the_contract_alone() {
    use Verdict::{Excused, OfAState, Wrong};
    let corrected = small(vec![Write::Correct(0, "alpha".to_owned())]);
    let retired = small(vec![Write::Retire(0), Write::Retire(1)]);
    let Answer::Find(FindBody::Found { results, sources }) = &corrected.1[0][2] else {
        panic!("a Find with results: {:?}", corrected.1[0][2]);
    };
    let [one, zero] = &results[..] else {
        panic!("both memories, the later put first: {results:?}");
    };
    let find = |results: &[&FindResult], sources: &[SourceReport]| {
        Answer::Find(FindBody::Found {
            results: results.iter().copied().cloned().collect(),
            sources: sources.to_vec(),
        })
    };
    let read = |outcome| Answer::Read(ReadBody::Answered(outcome));
    let unavailable = || read(ReadOutcome::Unavailable);
    let gap = interrupted();
    let (before, behind) = (corrected.1[0][0].clone(), corrected.1[1][0].clone());
    for ((race, states), call, ended, begun, answer, verdict) in [
        (&corrected, 2, 0, 1, find(&[one], &gap), Excused),
        (&corrected, 2, 0, 0, find(&[one], &gap), Wrong),
        (&corrected, 2, 1, 1, find(&[one], &gap), Wrong),
        (&corrected, 2, 0, 1, find(&[zero], &gap), Wrong),
        (&corrected, 2, 0, 1, find(&[one, zero], &gap), Wrong),
        (&corrected, 2, 0, 1, find(&[one], sources), Wrong),
        (&corrected, 2, 0, 1, find(&[one], &[]), Wrong),
        (&retired, 2, 0, 2, find(&[one], &gap), Excused),
        (&retired, 2, 0, 2, find(&[], &gap), Excused),
        (&retired, 2, 0, 2, find(&[zero], &gap), Wrong),
        (&corrected, 0, 0, 1, unavailable(), Excused),
        (&corrected, 0, 0, 0, unavailable(), Wrong),
        (&corrected, 0, 1, 1, unavailable(), Wrong),
        (&corrected, 1, 0, 1, unavailable(), Wrong),
        (&retired, 0, 0, 1, unavailable(), Excused),
        (&retired, 0, 1, 1, unavailable(), Wrong),
        (&corrected, 0, 0, 1, read(ReadOutcome::Missing), Wrong),
        (&corrected, 0, 0, 1, before.clone(), OfAState),
        (&corrected, 0, 0, 1, behind.clone(), OfAState),
        (&corrected, 0, 1, 1, before.clone(), Wrong),
        (&corrected, 0, 0, 0, behind.clone(), Wrong),
    ] {
        let said = format!("{:?} in {ended}..={begun}: {answer:?}", race.calls[call]);
        let asked = Asked {
            call,
            ended,
            begun,
            answer,
            faulted: false,
        };
        assert_eq!(judged(race, states, &[asked]), [(verdict, ended)], "{said}");
    }
    // Each answer has a verdict of its own in its window, and the reader sent the calls in turn. An answer of the later
    // state rules the older one out for the call behind it, unless the fault made it.
    let unread = unavailable();
    for (answers, faulted, last) in [
        ([&before, &behind], false, (OfAState, 0)),
        ([&behind, &before], false, (Wrong, 1)),
        ([&behind, &before], true, (OfAState, 0)),
        ([&before, &unread], false, (Excused, 0)),
        ([&behind, &unread], false, (Wrong, 1)),
    ] {
        let asked = answers.map(|answer| Asked {
            call: 0,
            ended: 0,
            begun: 1,
            answer: answer.clone(),
            faulted,
        });
        let (race, states) = &corrected;
        assert_eq!(judged(race, states, &asked), [(OfAState, 0), last]);
    }
}

/// A key no write returned names no memory, also where it is spelled as a memory's place.
#[test]
fn a_key_that_no_write_returned_is_no_memory_of_the_race() {
    let (key, revision) = ("mem_a".to_owned(), 7);
    let pairs: Pairs = vec![vec![Stored { key, revision }]];
    let changed = |key: &str, revision| {
        let key = key.to_owned();
        Answer::Read(ReadBody::Answered(ReadOutcome::Changed { key, revision }))
    };
    let found = |key: &str, revision| {
        let result = FindResult {
            source: "memory".to_owned(),
            key: key.to_owned(),
            revision,
            label: None,
            provenance: None,
        };
        Answer::Find(FindBody::Found {
            results: vec![result],
            sources: Vec::new(),
        })
    };
    let (read, find) = (Call::Read(0), Call::Find(String::new(), 1));
    assert_eq!(named(changed("mem_a", 7), &read, &pairs), changed("0", 0));
    assert_ne!(named(changed("0", 0), &read, &pairs), changed("0", 0));
    assert_eq!(named(found("mem_a", 7), &find, &pairs), found("0", 0));
    assert_ne!(named(found("0", 0), &find, &pairs), found("0", 0));
}

/// KR1: the race's wrong gateway passes the sequences as they are generated, and some race fails it, in answers that
/// the fault made and in no other.
#[test]
fn a_fault_passes_the_tree_s_sequences_and_a_race_fails_one_that_misses_a_correction() {
    let fault = Fault::MissesARacedCorrection;
    passes_the_generated_sequences(fault);
    let failed = (0..FAULT_SEEDS)
        .map(|seed| raced(seed, Some(fault)).wrong)
        .find(|wrong| !wrong.is_empty());
    for (faulted, said) in failed.unwrap_or_else(|| panic!("no race sees {fault:?}")) {
        assert!(faulted, "{fault:?} is not what differs: {said}");
        println!("{fault:?}: {said}");
    }
}
