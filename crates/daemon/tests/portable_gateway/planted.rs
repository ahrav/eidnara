//! The lane of generated sequences in memory, with no daemon: a seed names its sequence, the mask holds the steps
//! it names alone, two scripted providers answer every sequence of the lane alike and reach each state the lane
//! compares, and the scripted provider against a planted copy of itself differs at some seed of the lane for each of
//! twelve planted defects. Each defect is a wrapper that changes one request or one answer of the scripted provider
//! and breaks one record of the parent specification's catalog.
//!
//! The scripted provider is built without its derived source, as the lane drives it against a real build, so that
//! both providers list the same capabilities.

use std::collections::{HashMap, HashSet};

use portable_conformance::{
    Caution, CautionStatement, FindCall, KeyRef, Opened, Provider, ProviderError, PutStatement,
    ScriptedProvider, Sent, Statement, Step, StoreState, Stored,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Coverage, DEADLINE_MS, FindAnswer, FindBody, FindRequest,
    MAX_TEXT_FIELD_BYTES, MemoryContent, REJECTED_APPROACH, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest, Refusal, expired,
};

use serde_json::Value;

use super::sequences::{MASK, Rng, SEQUENCES, Sequence, case_json, compare, generate};

/// A defect planted in the scripted provider; each breaks the catalog record its line names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Defect {
    /// KR1: `changed` names the revision one correction behind the asked one, where the record was corrected at
    /// least twice and the Read asks its first revision, and not the current one.
    ChangedOneHop,
    /// KR1: a Read of the current key at another revision answers the current content, where it is `changed`.
    StaleContent,
    /// FD2: a Find whose results reach its limit of three or more leaves out the last.
    DropsLastAtLimit,
    /// FD2: a Find with three or more results swaps the first two.
    SwapsTopTwo,
    /// FD3: a Find that the scan bound cuts reports `complete`.
    CompleteUnderBound,
    /// IS1: a Bind that names a directory with no statement that it is the existing project there reaches the
    /// project at that directory.
    DirectoryMaps,
    /// FD4: the expiry rule reads every category as a rejected approach.
    ExpiryForAnyCategory,
    /// RT1: a Read of an expired rejected approach answers `missing`.
    ExpiredReadsMissing,
    /// RT1: a Find keeps a result only where its text holds a word of the query in the query's own case.
    CaseSensitive,
    /// IS1: a gateway that is closed and bound again serves the workspace of its first binding.
    RebindKeepsFirst,
    /// PC1: a gateway whose Bind was refused answers its next Bind `already_bound`.
    RefusedBindBinds,
    /// PC4, IS2: a Find or a Read that carries another gateway's handle is served by that gateway's binding.
    ForeignHandleServes,
    /// No defect: the wrapper alone, which answers as the scripted provider does; no entry of [`DEFECTS`].
    Inert,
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

/// The scripted provider with one planted defect, and what the wrapper keeps to plant it.
struct Planted {
    inner: ScriptedProvider,
    defect: Defect,
    /// The revisions each key held, in order, and its current text.
    revisions: HashMap<String, Vec<u64>>,
    texts: HashMap<String, MemoryContent>,
    /// Each gateway's first accepted Bind, the gateways whose last Bind was refused, and the gateway each handle was
    /// given on.
    first_bind: HashMap<String, BindRequest>,
    refused: HashSet<String>,
    handles: HashMap<String, String>,
}

impl Planted {
    fn new(defect: Defect) -> Self {
        Self {
            inner: ScriptedProvider::memory_only(),
            defect,
            revisions: HashMap::new(),
            texts: HashMap::new(),
            first_bind: HashMap::new(),
            refused: HashSet::new(),
            handles: HashMap::new(),
        }
    }

    /// The gateway a call goes to: the one its handle was given on, under the defect that lets a foreign handle
    /// serve, else its own.
    fn served_by(&self, gateway: &str, handle: &str) -> String {
        match self.handles.get(handle) {
            Some(holder) if self.defect == Defect::ForeignHandleServes => holder.clone(),
            _ => gateway.to_owned(),
        }
    }
}

/// The instant the planted defects read expiry at: between the two expiries the generator writes.
const NOW_MS: u64 = 2_000_000_000_000;

impl Provider for Planted {
    fn build_identity(&self) -> String {
        format!("the scripted provider with {:?}", self.defect)
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.revisions.clear();
        self.texts.clear();
        self.first_bind.clear();
        self.refused.clear();
        self.handles.clear();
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
                (self.revisions.entry(stored.key.clone()).or_default()).push(stored.revision);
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
    ) -> Result<BindAnswer, ProviderError> {
        let (mut sent, asked) = (sent.clone(), sent.request.clone());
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
                let body = BindBody::Refused {
                    refusal: Refusal::AlreadyBound,
                    versions: None,
                };
                return Ok(BindAnswer {
                    request_id: Some(asked.request_id),
                    body,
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
            BindBody::Refused { refusal, .. } if *refusal != Refusal::AlreadyBound => {
                self.refused.insert(gateway.to_owned());
            }
            BindBody::Refused { .. } => {}
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let served_by = self.served_by(gateway, &sent.request.handle);
        let mut answer = self.inner.find(&served_by, sent)?;
        let FindBody::Found { results, sources } = &mut answer.body else {
            return Ok(answer);
        };
        let limit = sent.request.limit as usize;
        let text = |key: &String| self.texts.get(key).expect("a stored text");
        match self.defect {
            Defect::DropsLastAtLimit if results.len() == limit && limit >= 3 => drop(results.pop()),
            Defect::SwapsTopTwo if results.len() >= 3 => results.swap(0, 1),
            Defect::CompleteUnderBound => {
                for report in sources {
                    if let Coverage::Partial { freshness, .. } = report.coverage {
                        report.coverage = Coverage::Complete { freshness };
                    }
                }
            }
            Defect::ExpiryForAnyCategory => {
                results.retain(|result| {
                    !expired(REJECTED_APPROACH, &text(&result.key).summary, NOW_MS)
                });
            }
            Defect::CaseSensitive => {
                let words: Vec<&str> = sent.request.query.split_whitespace().collect();
                results.retain(|result| {
                    let text = text(&result.key);
                    (words.iter())
                        .any(|word| text.summary.contains(word) || text.rationale.contains(word))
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
    ) -> Result<ReadAnswer, ProviderError> {
        let served_by = self.served_by(gateway, &sent.request.handle);
        let mut answer = self.inner.read(&served_by, sent)?;
        let asked = &sent.request;
        match (&answer.body, self.defect) {
            (ReadBody::Answered(ReadOutcome::Changed { key, .. }), Defect::ChangedOneHop) => {
                let held = &self.revisions[key];
                if held.len() >= 3 && held[0] == asked.revision {
                    let (key, revision) = (key.clone(), held[1]);
                    answer.body = ReadBody::Answered(ReadOutcome::Changed { key, revision });
                }
            }
            (ReadBody::Answered(ReadOutcome::Changed { key, revision }), Defect::StaleContent)
                if *key == asked.key =>
            {
                let mut again = sent.clone();
                again.request.revision = *revision;
                answer.body = self.inner.read(&served_by, &again)?.body;
            }
            (
                ReadBody::Answered(ReadOutcome::Content { content, .. }),
                Defect::ExpiredReadsMissing,
            ) if expired(&content.category, &content.summary, NOW_MS) => {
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

/// SplitMix64 gives the published reference outputs from the state 0, so the generator's word of state is the
/// reference function's and not a value of the process: the vectors come from an implementation over big integers
/// outside this code.
#[test]
fn the_generator_s_word_of_state_gives_splitmix64_s_reference_outputs() {
    let mut rng = Rng(0);
    let outputs = [rng.next(), rng.next(), rng.next()];
    assert_eq!(
        outputs,
        [
            0xE220_A839_7B1D_CDAF,
            0x6E78_9E6A_A1B9_65F4,
            0x06C4_5D18_8009_454F
        ]
    );
}

/// A seed names its sequence: each seed of the lane gives the same steps twice, and no two seeds give one sequence.
#[test]
fn a_seed_names_its_sequence() {
    let sequences: Vec<Sequence> = (0..SEQUENCES).map(generate).collect();
    for (seed, sequence) in (0..SEQUENCES).zip(&sequences) {
        assert_eq!(generate(seed), *sequence, "seed {seed} names one sequence");
    }
    let distinct: HashSet<String> = sequences
        .iter()
        .map(|sequence| format!("{sequence:?}"))
        .collect();
    assert_eq!(
        distinct.len(),
        sequences.len(),
        "two seeds of the lane name one sequence"
    );
}

/// Each entry of the mask holds the kind of step it names and no other entry does, and a step the generator draws
/// holds none, so that the runner refuses a masked step and lets every drawn one through.
#[test]
fn each_entry_of_the_mask_holds_the_step_it_names_alone() {
    let drawn = generate(0).steps;
    let put = drawn.iter().find_map(|step| match step {
        Step::Put(put) => Some(put.clone()),
        _ => None,
    });
    let find = drawn.iter().find_map(|step| match step {
        Step::Find(find) => Some(find.clone()),
        _ => None,
    });
    let (put, find) = (
        put.expect("sequence 0 puts"),
        find.expect("sequence 0 finds"),
    );
    let masked = [
        Step::Put(PutStatement {
            writer: "bot".into(),
            ..put.clone()
        }),
        Step::Put(PutStatement {
            summary: "x".repeat(MAX_TEXT_FIELD_BYTES + 1),
            ..put.clone()
        }),
        Step::Caution(CautionStatement {
            memory: put.memory.clone(),
            caution: Caution::Outdated,
        }),
        Step::Find(FindCall {
            deadline_ms: DEADLINE_MS.0,
            ..find
        }),
    ];
    for (at, step) in masked.iter().enumerate() {
        let holding: Vec<usize> = (0..MASK.len())
            .filter(|&entry| (MASK[entry].holds)(step))
            .collect();
        assert_eq!(holding, [at], "{step:?}");
    }
    for step in &drawn {
        assert!(MASK.iter().all(|entry| !(entry.holds)(step)), "{step:?}");
    }
}

/// One step of a sequence with the first provider's answer to it.
type Answered<'a> = (&'a Step, &'a Value);

/// Whether one answered step of a sequence reaches a state; the memories the steps before it retired, and those it
/// put as a decision with a past expiry line, stand beside it.
type State = (&'static str, fn(Answered<'_>, &Reached) -> bool);

/// What the steps of a sequence before the present one did to its memories.
#[derive(Default)]
struct Reached {
    corrections: HashMap<String, usize>,
    retired: HashSet<String>,
    lapsed_decisions: HashSet<String>,
}

fn refused(answer: &Value, word: &str) -> bool {
    answer["refused"] == word
}

fn read_outcome(answer: &Value) -> &str {
    let outcome = &answer["outcome"];
    (outcome["outcome"].as_str()).unwrap_or_else(|| {
        outcome
            .as_object()
            .and_then(|o| o.keys().next())
            .map_or("", String::as_str)
    })
}

fn source_outcome(answer: &Value, word: &str) -> bool {
    (answer["sources"].as_array())
        .is_some_and(|reports| reports.iter().any(|report| report["outcome"] == word))
}

/// The states the lane's comparisons rest on, each read from an answer of the scripted provider.
const STATES: [State; 15] = [
    ("a Find that the scan bound cuts", |(step, answer), _| {
        matches!(step, Step::Find(_)) && source_outcome(answer, "partial")
    }),
    (
        "a Find that finds a decision with a past expiry line",
        |(step, answer), reached| {
            matches!(step, Step::Find(_))
                && (answer["results"].as_array()).is_some_and(|results| {
                    (results.iter()).any(|result| {
                        (result["memory"].as_str())
                            .is_some_and(|m| reached.lapsed_decisions.contains(m))
                    })
                })
        },
    ),
    ("a Find that reads the lost store", |(step, answer), _| {
        matches!(step, Step::Find(_)) && source_outcome(answer, "unavailable")
    }),
    ("a Read that reads the lost store", |(step, answer), _| {
        matches!(step, Step::Read(_)) && read_outcome(answer) == "unavailable"
    }),
    (
        "a Bind of another version alone refused",
        |(_, answer), _| refused(answer, "unsupported_version"),
    ),
    (
        "a Bind of an unresolved workspace refused",
        |(_, answer), _| refused(answer, "directory_unresolved"),
    ),
    ("a Bind behind the loss refused", |(_, answer), _| {
        refused(answer, "daemon_unreachable")
    }),
    ("a Bind on a bound gateway refused", |(_, answer), _| {
        refused(answer, "already_bound")
    }),
    ("a mapped workspace bound", |(step, answer), _| {
        matches!(step, Step::Bind(bind) if ["m", "n"].contains(&bind.workspace.as_str()))
            && answer["bound"].is_object()
    }),
    ("a narrow Bind bound", |(step, answer), _| {
        matches!(step, Step::Bind(bind) if bind.sources != ["memory"] || bind.operations.len() < 2)
            && answer["bound"].is_object()
    }),
    ("a Read of an unwritten key missing", |(step, answer), _| {
        matches!(step, Step::Read(read) if read.key == KeyRef::Unwritten)
            && read_outcome(answer) == "missing"
    }),
    ("a Read of a revision ahead changed", |(step, answer), _| {
        matches!(step, Step::Read(read) if matches!(read.key, KeyRef::Ahead(_)))
            && read_outcome(answer) == "changed"
    }),
    (
        "a Read of the latest pair answered with content",
        |(step, answer), _| {
            matches!(step, Step::Read(read) if matches!(read.key, KeyRef::Latest(_)))
                && read_outcome(answer) == "content"
        },
    ),
    (
        "a Read of the first pair of a memory corrected twice changed",
        |(step, answer), reached| {
            matches!(step, Step::Read(read) if matches!(&read.key, KeyRef::First(m) if reached.corrections.get(m) >= Some(&2)))
                && read_outcome(answer) == "changed"
        },
    ),
    (
        "a Read of a retired memory missing",
        |(step, answer), reached| {
            matches!(step, Step::Read(read) if matches!(&read.key, KeyRef::Latest(m) if reached.retired.contains(m)))
                && read_outcome(answer) == "missing"
        },
    ),
];

/// Two scripted providers, and the scripted provider beside its planted wrapper with no defect, answer every sequence
/// of the lane alike, so that a difference the lane reports is one of the answers' meaning and no wrapper's: the
/// comparison holds none of the handles and keys, which differ between two stores of the scripted provider (its
/// revisions do not, and the real-build lane holds the revisions to the sequence's names). The answers of the lane's
/// seeds reach each state the lane compares, the two rare ones among them, so that a generator that never reaches
/// a state fails here.
#[test]
fn the_scripted_provider_answers_every_sequence_alike_and_reaches_each_state_the_lane_compares() {
    let mut reached = [false; STATES.len()];
    for seed in 0..SEQUENCES {
        let memory_only = ScriptedProvider::memory_only;
        let answers = compare(seed, &mut memory_only(), &mut memory_only())
            .unwrap_or_else(|difference| panic!("{difference}"));
        if let Err(difference) = compare(seed, &mut memory_only(), &mut Planted::new(Defect::Inert))
        {
            panic!("{difference}");
        }
        let mut before = Reached::default();
        for answered in generate(seed).steps.iter().zip(&answers) {
            for (at, (_, holds)) in STATES.iter().enumerate() {
                reached[at] |= holds(answered, &before);
            }
            match answered.0 {
                Step::Put(put)
                    if put.category == "DECISION"
                        && put.summary.ends_with("Expires at: 1000000000000") =>
                {
                    before.lapsed_decisions.insert(put.memory.clone());
                }
                Step::Correct(correct) => {
                    *before
                        .corrections
                        .entry(correct.memory.clone())
                        .or_default() += 1;
                    before.lapsed_decisions.remove(&correct.memory);
                }
                Step::Retire(retire) => drop(before.retired.insert(retire.memory.clone())),
                _ => {}
            }
        }
    }
    let missing: Vec<&str> = (STATES.iter().zip(reached))
        .filter(|(_, reached)| !reached)
        .map(|((state, _), _)| *state)
        .collect();
    assert!(missing.is_empty(), "the lane's seeds reach no {missing:?}");
}

/// The kinds of step at which a defect can first show: the call whose request or answer it changes.
fn shows_at(defect: Defect) -> &'static [&'static str] {
    match defect {
        Defect::ChangedOneHop | Defect::StaleContent | Defect::ExpiredReadsMissing => &["read"],
        Defect::DropsLastAtLimit
        | Defect::SwapsTopTwo
        | Defect::CompleteUnderBound
        | Defect::ExpiryForAnyCategory
        | Defect::CaseSensitive => &["find"],
        Defect::RefusedBindBinds => &["bind"],
        Defect::DirectoryMaps | Defect::RebindKeepsFirst | Defect::ForeignHandleServes => {
            &["find", "read"]
        }
        Defect::Inert => &[],
    }
}

/// For each planted defect some seed of the lane differs between the scripted provider and its planted copy, at a
/// call whose request or answer the defect changes. The failure names its seed and its step, holds both answers and
/// prints the sequence as the steps of a case file, each of which is the generated step less its expectation, and
/// the seed fails again at the same step on a second run.
#[test]
fn the_lane_fails_on_each_of_the_twelve_planted_defects_and_again_on_its_seed() {
    let mut unseen = Vec::new();
    for defect in DEFECTS {
        let differs = |seed| {
            compare(
                seed,
                &mut ScriptedProvider::memory_only(),
                &mut Planted::new(defect),
            )
            .err()
        };
        let Some((seed, difference)) = (0..SEQUENCES).find_map(|seed| Some((seed, differs(seed)?)))
        else {
            unseen.push(defect);
            continue;
        };
        let again = differs(seed)
            .unwrap_or_else(|| panic!("{defect:?}: seed {seed} passes on its second run"));
        assert_eq!(
            (again.step, &again.answers),
            (difference.step, &difference.answers),
            "{defect:?}"
        );
        let step = difference.step.expect("a step differs");
        let generated = &difference.sequence.steps;
        let kind = serde_json::to_value(&generated[step]).expect("a step encodes");
        let kind = kind
            .as_object()
            .and_then(|kind| kind.keys().next())
            .expect("a step's kind");
        assert!(
            shows_at(defect).contains(&kind.as_str()),
            "{defect:?} shows at a {kind}: {difference}"
        );
        let printed = difference.to_string();
        for (identity, answer) in &difference.answers {
            assert!(
                printed.contains(&format!("{identity}: {answer}")),
                "{defect:?}: {printed}"
            );
        }
        let case = case_json(seed, &difference.sequence);
        let shown = serde_json::to_string_pretty(&case).expect("a case encodes");
        assert!(
            printed.contains(&format!("sequence {seed} differs at step {step}"))
                && printed.ends_with(&shown),
            "{defect:?}: {printed}"
        );
        let steps = case["steps"].as_array().expect("the case's steps");
        assert_eq!(steps.len(), generated.len(), "{defect:?}");
        for (printed, generated) in steps.iter().zip(generated) {
            let (mut restored, whole) = (
                printed.clone(),
                serde_json::to_value(generated).expect("a step encodes"),
            );
            if let Some((kind, call)) = whole.as_object().and_then(|step| step.iter().next())
                && let Some(expect) = call.get("expect")
            {
                restored[kind]["expect"] = expect.clone();
            }
            assert_eq!(
                serde_json::from_value::<Step>(restored).ok().as_ref(),
                Some(generated),
                "{defect:?}"
            );
        }
    }
    assert!(
        unseen.is_empty(),
        "the lane's {SEQUENCES} sequences do not see {unseen:?}"
    );
}
