//! The generated sequences of `sequences.rs` on the gateway library, in process over one fixture daemon a seed, held
//! to the scripted provider with five draws the generator leaves out: a query with no term, a present `candidates`,
//! a deadline below the longest, a caution and a restart of the daemon. `race.rs` holds the sixth, a write that races
//! a call. The lane on a real build (`portable_build.rs`) runs the sequences as they are generated.
//!
//! Each draw changes the generator's own sequences and is counted at the answers it is drawn for, so a lane whose
//! seeds never reach them fails; a short deadline, whose cut rests on time, is counted at a Find with results to
//! lose. The deadlines run a second time on a clock that ends each budget at a drawn reading: there no timer chooses
//! a cut, and each form of a cut call is held to occur. And each draw has a wrong gateway, the deadline's two: a
//! [`Fault`] of [`Wrapped`], the one wrapper around the library, that changes one answer. The sequences as they are
//! generated pass it, and the draw's fail it.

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

/// The seeds of each draw's lane and of the race (`race.rs`), 0 to one less: a measured working value, at which each of
/// those tests ends well inside the 180 s that nextest, by `.config/nextest.toml`, gives it. A change to a draw, to the
/// race or to this count measures their times again.
pub(super) const SEEDS: u64 = 100;

/// The most seeds a fault's draw, or the race under its fault, runs on until one fails it, well above the first that
/// does, which is the 13th for the restart. The fault's pass of the sequences as they are generated runs over the tree's
/// own range, [`SEQUENCES`].
pub(super) const FAULT_SEEDS: u64 = 40;

/// How many of `whole` seeds this run takes, from 0: each of them under nextest, which CI's workspace test jobs run, and one
/// in seven where the tests of the binary share one process, as in CI's stable job, whose time bound is near. A lane
/// of 100 seeds then takes 14, and the 13th is the first at which a restart is reached.
pub(super) fn taken(whole: u64) -> u64 {
    if std::env::var_os("NEXTEST").is_some() {
        whole
    } else {
        whole / 7
    }
}

/// What a draw changes of a generated sequence, or, for the restart, of the run. Where the parent specification's
/// catalog holds a record for it, the line names the record. Each draw holds CF1 as well.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Draw {
    /// FD3: half of the Finds ask a query with no term.
    NoTerm,
    /// Half of the Finds carry `candidates`, an empty list or one entry.
    Candidates,
    /// PC5: each Find and each Read has a deadline from 1 ms to the longest.
    Deadlines,
    /// PC5: the sequences of [`Draw::Deadlines`], with the budget of each such call ended by the gateway's clock at
    /// a drawn reading ([`Library::short_calls_end`]), so that a cut falls at each place where a call reads its clock,
    /// as behind its last call to the daemon, and rests on no timer.
    Readings,
    /// Half of the puts and the corrections are followed by a caution on their memory, directly or behind some of the
    /// calls that follow, so that a memory is answered both ahead of its caution and behind it. The sequence has no
    /// scan bound.
    Cautions,
    /// KR3: the daemon is killed and another started on its state before each Bind that finds no gateway bound, while
    /// the sequence has its store.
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
    /// A Read answers `missing` where a correction of its memory was under way when it began or began while it ran.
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
            Self::Deadlines | Self::Readings => {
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
                let mut waiting: Option<Step> = None;
                for step in steps {
                    let written = match &step {
                        Step::Put(PutStatement { memory, .. })
                        | Step::Correct(CorrectStatement { memory, .. }) => Some(memory.clone()),
                        _ => None,
                    };
                    // A caution waits behind calls alone, so its memory still stands at the revision it was drawn for.
                    let call = matches!(
                        step,
                        Step::Bind(_) | Step::Find(_) | Step::Read(_) | Step::Close(_)
                    );
                    if !call || rng.chance(50) {
                        sequence.steps.extend(waiting.take());
                    }
                    sequence.steps.push(step);
                    if let Some(memory) = written.filter(|_| rng.chance(50)) {
                        let caution = rng.pick(&[Caution::Outdated, Caution::Disputed]);
                        waiting = Some(Step::Caution(CautionStatement { memory, caution }));
                    }
                }
                sequence.steps.extend(waiting);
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
            (Self::Deadlines | Self::Readings, Step::Find(find)) => {
                find.deadline_ms < DEADLINE_MS.1 && !results.is_empty()
            }
            (Self::Cautions, Step::Find(_)) => (results.iter())
                .any(|result| result["label"] == "outdated" || result["label"] == "disputed"),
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
    /// The calls with a deadline below the longest that the library answered while the store stood, by their forms.
    short: Short,
    /// Whether the fault changed the last call, in its request or in its answer.
    pub(super) acted: bool,
    corrected: Arc<Mutex<Corrections>>,
}

/// How many calls with a deadline below the longest the library answered in each form, while the store stood: the
/// Finds that report `unavailable`, the Finds that report the gap `deadline`, the Reads that answer `unavailable`,
/// which are the forms of a cut call, and the Finds that hold results.
#[derive(Debug, Default, Clone, Copy)]
struct Short {
    finds_unavailable: usize,
    finds_late: usize,
    reads_unavailable: usize,
    finds_with_results: usize,
}

/// The corrections a wrapper and the one beside it sent: the key of each in their order, and how many have ended.
#[derive(Default)]
struct Corrections {
    sent: Vec<String>,
    ended: usize,
}

impl Wrapped {
    pub(super) fn new(fault: Option<Fault>) -> Self {
        Self::over(Library::new(), fault, Arc::default())
    }

    fn over(inner: Library, fault: Option<Fault>, corrected: Arc<Mutex<Corrections>>) -> Self {
        Self {
            inner,
            fault,
            restarts: false,
            store_lost: false,
            bound: HashSet::new(),
            stored: HashSet::new(),
            ahead: HashSet::new(),
            found_ahead: 0,
            short: Short::default(),
            acted: false,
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
        let mut identity = self.inner.build_identity();
        if self.restarts {
            identity += ", its daemon restarted ahead of each Bind that finds no gateway bound";
        }
        if let Some(fault) = self.fault {
            identity += &format!(", with {fault:?}");
        }
        identity
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.store_lost = false;
        self.bound.clear();
        self.stored.clear();
        self.ahead.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.acted = false;
        let corrects = matches!(statement, Statement::Correct { .. });
        if let Statement::Correct { key, .. } = statement {
            self.corrected.lock().unwrap().sent.push(key.clone());
        }
        let stored = self.inner.seed(statement)?;
        self.corrected.lock().unwrap().ended += usize::from(corrects);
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
        self.acted = false;
        if self.restarts && !self.store_lost && self.bound.is_empty() {
            let ended = self.inner.daemon_pid();
            self.inner.restart();
            assert_ne!(
                self.inner.daemon_pid(),
                ended,
                "the restart left the daemon in place"
            );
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
        self.acted =
            self.fault == Some(Fault::TakesCandidates) && sent.request.candidates.take().is_some();
        let mut answer = self.inner.find(gateway, &sent)?;
        let given = answer.clone();
        let FindBody::Found { results, sources } = &mut answer.body else {
            return Ok(answer);
        };
        let freshness = Freshness::Current;
        let gap = Gap::Deadline;
        let ended = [Coverage::Partial { gap, freshness }, Coverage::Unavailable];
        let short = sent.request.deadline_ms < DEADLINE_MS.1 && !self.store_lost;
        let reports = |form| short && sources.iter().any(|report| report.coverage == form);
        let [late, unavailable] = ended.map(reports);
        let cut = late || unavailable;
        self.short.finds_late += usize::from(late);
        self.short.finds_unavailable += usize::from(unavailable);
        self.short.finds_with_results += usize::from(short && !results.is_empty());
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
                sent.request.request_id += "-again";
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
                    if matches!(result.label, Some(Label::Outdated | Label::Disputed)) {
                        result.label = Some(Label::Inferred);
                    }
                }
            }
            _ => {}
        }
        self.acted |= answer != given;
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let ReadRequest {
            key,
            revision,
            deadline_ms,
            ..
        } = &sent.request;
        let ended = self.corrected.lock().unwrap().ended;
        let mut answer = self.inner.read(gateway, sent)?;
        self.short.reads_unavailable += usize::from(
            *deadline_ms < DEADLINE_MS.1
                && !self.store_lost
                && answer.body == ReadBody::Answered(ReadOutcome::Unavailable),
        );
        let found = matches!(
            answer.body,
            ReadBody::Answered(ReadOutcome::Content { .. } | ReadOutcome::Changed { .. })
        );
        let ahead = found && self.ahead.contains(&(key.clone(), *revision));
        self.found_ahead += usize::from(ahead);
        let raced = found && self.corrected.lock().unwrap().sent[ended..].contains(key);
        self.acted = (self.fault == Some(Fault::ForgetsAtARestart) && ahead)
            || (self.fault == Some(Fault::MissesARacedCorrection) && raced);
        if self.acted {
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
        sent.request.sources.retain(|source| source == "memory");
        if sent.request.sources.is_empty() {
            sent.request.sources.push("other".to_owned());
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

/// The sequences of the seeds `0..seeds` with `draw`, or as they are generated, on the scripted provider and on
/// `library`: how often they reached an answer the draw is there for, or the first difference.
fn compared(
    draw: Option<Draw>,
    library: &mut Wrapped,
    seeds: u64,
) -> Result<usize, Box<Difference>> {
    library.restarts = draw == Some(Draw::Restarts);
    // A fault of a cut Find then acts on any host, and the lane with no fault keeps the time its calls take.
    library.inner.short_finds_spent = draw == Some(Draw::Deadlines) && library.fault.is_some();
    let mut reached = 0;
    for seed in 0..seeds {
        // A stream of the seed's own, so that a seed's sequence ends at the same readings in every run.
        library.inner.short_calls_end = (draw == Some(Draw::Readings)).then_some(Rng(seed));
        let sequence = draw.map_or_else(|| generate(seed), |draw| draw.sequence(seed));
        let mut scripted: Box<dyn Provider> = if draw == Some(Draw::Cautions) {
            Box::new(Cautioned(ScriptedProvider::both_versions()))
        } else {
            Box::new(ScriptedProvider::memory_only().with_version_2())
        };
        let (answers, _) = run(seed, &sequence, scripted.as_mut(), library)?;
        let answered = sequence.steps.iter().zip(&answers);
        reached += answered
            .filter(|(step, answer)| draw.is_some_and(|draw| draw.reached(step, answer)))
            .count();
    }
    Ok(reached + library.found_ahead)
}

/// A draw's lane: each of its sequences answers alike on the scripted provider and on the library, every answer
/// whole, but for the calls a deadline cut, and the draw occurs. How many calls the library cut rests on the time each
/// takes, so that count is printed and held to nothing.
fn answers_alike(draw: Draw) {
    let (seeds, mut library) = (taken(SEEDS), Wrapped::new(None));
    let reached = compared(Some(draw), &mut library, seeds)
        .unwrap_or_else(|difference| panic!("with {draw:?} {difference}"));
    println!("{draw:?}: {seeds} sequences answer alike and reach it {reached} times");
    let Short {
        finds_unavailable,
        finds_late,
        reads_unavailable,
        finds_with_results,
    } = library.short;
    if draw == Draw::Deadlines {
        let finds = finds_unavailable + finds_late;
        println!("{draw:?}: the library cut {finds} Finds and {reads_unavailable} Reads");
    }
    if draw == Draw::Readings {
        println!(
            "{draw:?}: {finds_unavailable} Finds answer unavailable, {finds_late} the gap deadline and \
             {reads_unavailable} Reads unavailable, and {finds_with_results} Finds answer results"
        );
        // The clock alone ends these budgets, so each form of a cut call occurs on every host, and so does a call
        // that its draw left whole.
        let forms = [
            finds_unavailable,
            finds_late,
            reads_unavailable,
            finds_with_results,
        ];
        assert!(!forms.contains(&0), "a form did not occur: {forms:?}");
    }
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

/// PC5 where no timer chooses the cut: the gateway's clock ends the budget of each call with a short deadline at a
/// drawn reading, the first among them and the last a Find makes, behind its last call to the daemon. Each answer is
/// the scripted provider's or a form the deadline rules allow, and each form occurs. A gateway that answers its
/// results beside the gap, or no results and `complete`, where its budget ends behind its last call fails this, and
/// passes [`short_deadlines_answer_alike_or_as_the_deadline_rules_allow`] unless a timer ends a budget there.
#[test]
fn deadlines_that_end_at_a_reading_of_the_clock_answer_alike_or_as_the_deadline_rules_allow() {
    answers_alike(Draw::Readings);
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
    let seeds = taken(SEQUENCES);
    if let Err(difference) = compared(None, &mut Wrapped::new(Some(fault)), seeds) {
        panic!("as generated, with {fault:?}, {difference}");
    }
    println!("{fault:?}: the tree's sequences 0..{seeds}: 0 differ");
}

/// Each wrong gateway passes the sequences as they are generated and fails its draw's, in an answer that the fault
/// changed. The draw stops at its first seed that differs. For the two faults of a cut Find the library receives each
/// Find of a short deadline with its budget spent, so these tests hold the report `unavailable` and rest on no timer.
mod a_fault_passes_the_tree_s_sequences {
    use super::{Draw, FAULT_SEEDS, Fault, Wrapped, compared, passes_the_generated_sequences};

    fn and_fails(draw: Draw, fault: Fault) {
        passes_the_generated_sequences(fault);
        let mut library = Wrapped::new(Some(fault));
        let Err(difference) = compared(Some(draw), &mut library, FAULT_SEEDS) else {
            panic!("no sequence with {draw:?} sees {fault:?}");
        };
        // The comparison stops behind the library's answer to the step that differs.
        let caught = library.acted && difference.what == "the answers";
        assert!(caught, "{fault:?} is not what differs: {difference}");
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
