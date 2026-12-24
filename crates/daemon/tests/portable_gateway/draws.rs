//! The generated sequences of `sequences.rs` on the gateway library, in process over one fixture daemon a seed, held
//! to the scripted provider with five draws the generator leaves out: a query with no term, a present `candidates`,
//! a deadline below the longest, a caution and a restart of the daemon. `race.rs` holds the sixth, a write that races
//! a call. The lane on a real build (`portable_build.rs`) runs the sequences as they are generated.
//!
//! Each draw changes the generator's own sequences and is counted at the answers it is drawn for, so a lane whose
//! seeds never reach them fails; a short deadline, whose cut rests on time, is counted at a Find with results to
//! lose. And each draw has a wrong gateway, the deadline's two: a [`Fault`] of [`Wrapped`], the one wrapper around the
//! library, that changes one answer. The sequences as they are generated pass it, and the draw's fail it.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use portable_conformance::{
    Caution, CautionStatement, CorrectStatement, FindCall, Opened, Provider, ProviderError,
    PutStatement, ReadCall, ScriptedProvider, Sent, Statement, Step, StoreState, Stored,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Candidate, Coverage, DEADLINE_MS, FindAnswer, FindBody,
    FindRequest, Freshness, Gap, Label, ReadAnswer, ReadBody, ReadOutcome, ReadRequest,
    query_terms,
};
use serde_json::Value;

use super::conformance::Library;
use super::sequences::{Difference, Rng, SEQUENCES, Sequence, generate, run};

/// The seeds of each draw's lane, 0 to one less.
pub(super) const SEEDS: u64 = 100;

/// The most seeds a fault's draw runs on until one fails it. Its pass of the sequences as they are generated runs
/// over the tree's own range, [`SEQUENCES`].
pub(super) const FAULT_SEEDS: u64 = 40;

/// What a draw changes of a generated sequence, or, for the restart, of the run.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Draw {
    /// Half of the Finds ask a query with no term.
    NoTerm,
    /// Half of the Finds carry `candidates`, an empty list or one entry.
    Candidates,
    /// Each Find and each Read has a deadline from 1 ms to the longest.
    Deadlines,
    /// Half of the puts and the corrections are followed by a caution on their memory. The sequence has no scan bound.
    Cautions,
    /// The daemon is killed and another started on its state before each Bind that finds no gateway bound, while the
    /// sequence has its store.
    Restarts,
}

/// The library with one answer wrong.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Fault {
    /// A Find whose query holds no term reports `partial` with `scan_bound`, as one that scans for it would.
    ScansForNoTerm,
    /// A Find that carries `candidates` is answered as one that carries none.
    TakesCandidates,
    /// A Find that its deadline cut returns its results beside the report of the cut.
    ResultsBesideACut,
    /// A Find that its deadline cut answers no results and `complete`.
    CompleteForACut,
    /// A Find labels a cautioned result as a memory under no caution.
    DropsTheCaution,
    /// A Read of a pair stored ahead of a restart answers `missing`.
    ForgetsAtARestart,
    /// A Read answers `missing` where a correction of its memory began while it ran.
    MissesARacedCorrection,
}

impl Draw {
    fn sequence(self, seed: u64) -> Sequence {
        let mut sequence = generate(seed);
        // A stream of the draw's own, so that the generator's steps stay those of its seed.
        let mut rng = Rng(!seed);
        match self {
            Self::NoTerm => finds(&mut sequence, |find| {
                if rng.chance(50) {
                    find.query = rng.pick(&["", " ", "?", "a", "- -"]).to_owned();
                }
            }),
            Self::Candidates => finds(&mut sequence, |find| {
                if rng.chance(50) {
                    let entry = Candidate {
                        source: find.sources[0].clone(),
                        key: "c-1".to_owned(),
                        revision: 0,
                        fields: vec![find.query.clone()],
                    };
                    find.candidates = Some(vec![entry; rng.below(2)]);
                }
            }),
            Self::Deadlines => {
                sequence.unmasked.deadlines = true;
                for step in &mut sequence.steps {
                    if let Step::Find(FindCall { deadline_ms, .. })
                    | Step::Read(ReadCall { deadline_ms, .. }) = step
                    {
                        *deadline_ms = rng.pick(&[1, 2, 3, 5, 10, 50, DEADLINE_MS.1]);
                    }
                }
            }
            Self::Cautions => {
                sequence.unmasked.cautions = true;
                sequence.scan_bound = None;
                let steps = std::mem::take(&mut sequence.steps);
                for step in steps {
                    let written = match &step {
                        Step::Put(PutStatement { memory, .. })
                        | Step::Correct(CorrectStatement { memory, .. }) => Some(memory.clone()),
                        _ => None,
                    };
                    sequence.steps.push(step);
                    if let Some(memory) = written.filter(|_| rng.chance(50)) {
                        let caution = rng.pick(&[Caution::Outdated, Caution::Disputed]);
                        let caution = CautionStatement { memory, caution };
                        sequence.steps.push(Step::Caution(caution));
                    }
                }
            }
            Self::Restarts => {}
        }
        sequence
    }

    /// Whether `answer`, the scripted provider's, is one the draw is there for. The restarts are counted by
    /// [`Wrapped`], which makes them.
    fn reached(self, step: &Step, answer: &Value) -> bool {
        let results = answer["results"].as_array().map_or(&[][..], Vec::as_slice);
        match (self, step) {
            (Self::NoTerm, Step::Find(find)) => {
                query_terms(&find.query).is_empty() && answer["sources"][0]["outcome"] == "complete"
            }
            (Self::Candidates, Step::Find(find)) => {
                find.candidates.is_some() && answer["refused"] == "malformed_request"
            }
            (Self::Deadlines, Step::Find(find)) => {
                find.deadline_ms < DEADLINE_MS.1 && !results.is_empty()
            }
            (Self::Cautions, Step::Find(_)) => {
                results.iter().any(|result| result["label"] != "inferred")
            }
            _ => false,
        }
    }
}

fn finds(sequence: &mut Sequence, mut change: impl FnMut(&mut FindCall)) {
    for step in &mut sequence.steps {
        if let Step::Find(find) = step {
            change(find);
        }
    }
}

/// The library with a [`Fault`], where it holds one, and with the restarts of [`Draw::Restarts`], where it makes them.
pub(super) struct Wrapped {
    inner: Library,
    fault: Option<Fault>,
    restarts: bool,
    store_lost: bool,
    /// The gateways that hold a binding.
    bound: HashSet<String>,
    /// Each pair the store returned, those of them it returned ahead of the last restart, and the Reads of such a
    /// pair that found its memory.
    stored: HashSet<(String, u64)>,
    ahead: HashSet<(String, u64)>,
    found_ahead: usize,
    /// The key of each correction in the order they were sent, which a wrapper and the one beside it share.
    corrected: Arc<Mutex<Vec<String>>>,
}

impl Wrapped {
    pub(super) fn new(fault: Option<Fault>) -> Self {
        Self::over(Library::new(), fault, Arc::default())
    }

    fn over(inner: Library, fault: Option<Fault>, corrected: Arc<Mutex<Vec<String>>>) -> Self {
        Self {
            inner,
            fault,
            restarts: false,
            store_lost: false,
            bound: HashSet::new(),
            stored: HashSet::new(),
            ahead: HashSet::new(),
            found_ahead: 0,
            corrected,
        }
    }

    /// A second set of gateways on the open store ([`Library::beside`]) under the same fault.
    pub(super) fn beside(&mut self) -> Self {
        let corrected = Arc::clone(&self.corrected);
        Self::over(self.inner.beside(), self.fault, corrected)
    }
}

impl Provider for Wrapped {
    fn build_identity(&self) -> String {
        let inner = self.inner.build_identity();
        (self.fault).map_or_else(|| inner.clone(), |fault| format!("{inner}, with {fault:?}"))
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.store_lost = false;
        self.bound.clear();
        self.stored.clear();
        self.ahead.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        if let Statement::Correct { key, .. } = statement {
            self.corrected.lock().unwrap().push(key.clone());
        }
        let stored = self.inner.seed(statement)?;
        (self.stored).extend(stored.iter().map(|pair| (pair.key.clone(), pair.revision)));
        Ok(stored)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.store_lost |= matches!(state, StoreState::Unavailable);
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        if self.restarts && !self.store_lost && self.bound.is_empty() {
            self.inner.restart();
            self.ahead.clone_from(&self.stored);
        }
        let answer = self.inner.bind(gateway, sent)?;
        if matches!(answer.body, BindBody::Bound { .. }) {
            self.bound.insert(gateway.to_owned());
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let mut sent = sent.clone();
        if self.fault == Some(Fault::TakesCandidates) {
            sent.request.candidates = None;
        }
        let mut answer = self.inner.find(gateway, &sent)?;
        let FindBody::Found { results, sources } = &mut answer.body else {
            return Ok(answer);
        };
        let freshness = Freshness::Current;
        let gap = Gap::Deadline;
        let ended = [Coverage::Partial { gap, freshness }, Coverage::Unavailable];
        let cut = sent.request.deadline_ms < DEADLINE_MS.1
            && !self.store_lost
            && (sources.iter()).any(|report| ended.contains(&report.coverage));
        match self.fault {
            Some(Fault::ScansForNoTerm) if query_terms(&sent.request.query).is_empty() => {
                for report in sources {
                    if let Coverage::Complete { freshness } = report.coverage {
                        let gap = Gap::ScanBound;
                        report.coverage = Coverage::Partial { gap, freshness };
                    }
                }
            }
            Some(Fault::ResultsBesideACut) if cut => {
                sent.request.deadline_ms = DEADLINE_MS.1;
                if let FindBody::Found { results: whole, .. } =
                    self.inner.find(gateway, &sent)?.body
                {
                    *results = whole;
                }
            }
            Some(Fault::CompleteForACut) if cut => {
                for report in sources {
                    if ended.contains(&report.coverage) {
                        report.coverage = Coverage::Complete { freshness };
                    }
                }
            }
            Some(Fault::DropsTheCaution) => {
                for result in results {
                    result.label = Some(Label::Inferred);
                }
            }
            _ => {}
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let ReadRequest { key, revision, .. } = &sent.request;
        let begun = self.corrected.lock().unwrap().len();
        let mut answer = self.inner.read(gateway, sent)?;
        let found = matches!(
            answer.body,
            ReadBody::Answered(ReadOutcome::Content { .. } | ReadOutcome::Changed { .. })
        );
        let ahead = found && self.ahead.contains(&(key.clone(), *revision));
        self.found_ahead += usize::from(ahead);
        let raced = found && self.corrected.lock().unwrap()[begun..].contains(key);
        if (self.fault == Some(Fault::ForgetsAtARestart) && ahead)
            || (self.fault == Some(Fault::MissesARacedCorrection) && raced)
        {
            answer.body = ReadBody::Answered(ReadOutcome::Missing);
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.bound.remove(gateway);
        self.inner.close(gateway)
    }
}

/// The scripted provider with its cautioned source, which lets it take a caution, answering as one that lists
/// `memory` alone: its Bind lists that source alone, and a binding reaches no derived source under that name.
struct Cautioned(ScriptedProvider);

impl Provider for Cautioned {
    fn build_identity(&self) -> String {
        self.0.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.0.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.0.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.0.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let mut sent = sent.clone();
        for source in &mut sent.request.sources {
            if source != "memory" {
                *source = "other".to_owned();
            }
        }
        let mut answer = self.0.bind(gateway, &sent)?;
        if let BindBody::Bound { capabilities, .. } = &mut answer.body {
            capabilities.retain(|capability| capability.source == "memory");
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.0.find(gateway, sent)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.0.read(gateway, sent)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.0.close(gateway)
    }
}

/// The sequences of the seeds `0..seeds` with `draw`, or as they are generated, on the scripted provider and on the
/// library with `fault`: how often they reached an answer the draw is there for, or the first difference.
fn compared(
    draw: Option<Draw>,
    fault: Option<Fault>,
    seeds: u64,
) -> Result<usize, Box<Difference>> {
    let mut library = Wrapped::new(fault);
    library.restarts = draw == Some(Draw::Restarts);
    let mut reached = 0;
    for seed in 0..seeds {
        let sequence = draw.map_or_else(|| generate(seed), |draw| draw.sequence(seed));
        let steps = sequence.steps.clone();
        let mut scripted: Box<dyn Provider> = if draw == Some(Draw::Cautions) {
            Box::new(Cautioned(ScriptedProvider::new()))
        } else {
            Box::new(ScriptedProvider::memory_only())
        };
        let (answers, _) = run(seed, sequence, scripted.as_mut(), &mut library)?;
        let answered = steps.iter().zip(&answers);
        reached += answered
            .filter(|(step, answer)| draw.is_some_and(|draw| draw.reached(step, answer)))
            .count();
    }
    Ok(reached + library.found_ahead)
}

/// A draw's lane: each of its sequences answers alike on the scripted provider and on the library, every answer
/// whole, but for the calls a deadline cut, and the draw occurs.
fn answers_alike(draw: Draw) {
    let reached = compared(Some(draw), None, SEEDS)
        .unwrap_or_else(|difference| panic!("with {draw:?} {difference}"));
    println!("{draw:?}: {SEEDS} sequences answer alike and reach it {reached} times");
    assert!(reached > 0, "no sequence reached what {draw:?} draws");
}

#[test]
fn queries_with_no_term_answer_alike() {
    answers_alike(Draw::NoTerm);
}

#[test]
fn finds_with_candidates_answer_alike() {
    answers_alike(Draw::Candidates);
}

#[test]
fn short_deadlines_answer_alike_or_as_the_deadline_rules_allow() {
    answers_alike(Draw::Deadlines);
}

#[test]
fn cautioned_memories_answer_alike() {
    answers_alike(Draw::Cautions);
}

#[test]
fn calls_across_restarts_answer_alike() {
    answers_alike(Draw::Restarts);
}

/// The sequences as they are generated find no difference between the scripted provider and the library with
/// `fault`.
pub(super) fn passes_the_generated_sequences(fault: Fault) {
    if let Err(difference) = compared(None, Some(fault), SEQUENCES) {
        panic!("as generated, with {fault:?}, {difference}");
    }
    println!("{fault:?}: the tree's sequences 0..{SEQUENCES}: 0 differ");
}

/// Each wrong gateway passes the sequences as they are generated and fails its draw's, in an answer and not in an
/// error. The draw stops at its first seed that differs; how many of them do rests, for a deadline, on the time each
/// call takes.
mod a_fault_passes_the_tree_s_sequences {
    use super::{Draw, FAULT_SEEDS, Fault, compared, passes_the_generated_sequences};

    fn and_fails(draw: Draw, fault: Fault) {
        passes_the_generated_sequences(fault);
        let Err(difference) = compared(Some(draw), Some(fault), FAULT_SEEDS) else {
            panic!("no sequence with {draw:?} sees {fault:?}");
        };
        assert_eq!(difference.what, "the answers", "{fault:?}: {difference}");
        let (seed, step) = (difference.seed, difference.step);
        println!("{fault:?}: with {draw:?} the sequence {seed} differs at step {step:?}");
    }

    #[test]
    fn and_a_query_with_no_term_fails_one_that_scans_for_it() {
        and_fails(Draw::NoTerm, Fault::ScansForNoTerm);
    }

    #[test]
    fn and_a_find_with_candidates_fails_one_that_takes_them() {
        and_fails(Draw::Candidates, Fault::TakesCandidates);
    }

    #[test]
    fn and_a_short_deadline_fails_one_that_returns_results_beside_a_cut() {
        and_fails(Draw::Deadlines, Fault::ResultsBesideACut);
    }

    #[test]
    fn and_a_short_deadline_fails_one_that_answers_complete_for_a_cut() {
        and_fails(Draw::Deadlines, Fault::CompleteForACut);
    }

    #[test]
    fn and_a_caution_fails_one_that_drops_it() {
        and_fails(Draw::Cautions, Fault::DropsTheCaution);
    }

    #[test]
    fn and_a_restart_fails_one_that_forgets_a_pair() {
        and_fails(Draw::Restarts, Fault::ForgetsAtARestart);
    }
}
