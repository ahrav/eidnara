//! The lane of generated sequences in memory, with no daemon: a seed names its sequence, two scripted providers
//! answer every sequence of the lane alike, and the scripted provider against a planted copy of itself differs at
//! some seed of the lane for each of twelve planted defects. Each defect is a wrapper that changes one request or
//! one answer of the scripted provider and breaks one record of the parent specification's catalog.
//!
//! The scripted provider is built without its derived source, as the lane drives it against a real build, so that
//! both providers list the same capabilities.

use std::collections::{HashMap, HashSet};

use portable_conformance::{
    KeyRef, Opened, Provider, ProviderError, ScriptedProvider, Sent, Statement, Step, StoreState,
    Stored,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Coverage, FindAnswer, FindBody, FindRequest, MemoryContent,
    REJECTED_APPROACH, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, expired,
};

use super::sequences::{SEQUENCES, Sequence, case_json, compare, generate};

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

fn now_ms() -> u64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |since| {
        u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
    })
}

impl Provider for Planted {
    fn build_identity(&self) -> String {
        format!("the scripted provider with {:?}", self.defect)
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        let inner = std::mem::take(&mut self.inner);
        *self = Self {
            inner,
            ..Self::new(self.defect)
        };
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
        let (limit, now) = (sent.request.limit as usize, now_ms());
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
                results
                    .retain(|result| !expired(REJECTED_APPROACH, &text(&result.key).summary, now));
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
            ) if expired(&content.category, &content.summary, now_ms()) => {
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

/// Whether the sequence corrects a memory twice and then reads the pair of its put.
fn reads_the_first_pair_of_a_second_correction(sequence: &Sequence) -> bool {
    let mut corrections: HashMap<&String, usize> = HashMap::new();
    sequence.steps.iter().any(|step| match step {
        Step::Correct(correct) => {
            *corrections.entry(&correct.memory).or_default() += 1;
            false
        }
        Step::Read(read) => {
            matches!(&read.key, KeyRef::First(memory) if corrections.get(memory) >= Some(&2))
        }
        _ => false,
    })
}

/// A state a sequence can reach, and whether one does.
type State = (&'static str, fn(&Sequence) -> bool);

/// A seed names its sequence: each seed of the lane gives the same steps twice, no two seeds give one sequence, and
/// the lane's seeds draw each state its comparisons rest on, the two rare ones among them, so that a generator
/// that reads a clock or a random source, or one that never reaches a state, fails here.
#[test]
fn a_seed_names_its_sequence_and_the_lanes_seeds_draw_each_state_they_compare() {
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
    fn any(sequence: &Sequence, holds: fn(&Step) -> bool) -> bool {
        sequence.steps.iter().any(holds)
    }
    let states: [State; 12] = [
        ("a scan bound", |sequence| sequence.scan_bound.is_some()),
        ("the loss of the store", |sequence| {
            (sequence.steps).contains(&Step::Store(StoreState::Unavailable))
        }),
        ("a mapped workspace", |sequence| {
            any(
                sequence,
                |step| matches!(step, Step::Workspace(w) if w.existing_project),
            )
        }),
        ("an unresolved workspace", |sequence| {
            any(
                sequence,
                |step| matches!(step, Step::Workspace(w) if w.unresolved),
            )
        }),
        ("a Bind of another version alone", |sequence| {
            any(
                sequence,
                |step| matches!(step, Step::Bind(bind) if !bind.versions.contains(&1)),
            )
        }),
        ("a narrow Bind", |sequence| {
            any(
                sequence,
                |step| matches!(step, Step::Bind(bind) if bind.sources != ["memory"] || bind.operations.len() < 2),
            )
        }),
        ("a close", |sequence| {
            any(sequence, |step| matches!(step, Step::Close(_)))
        }),
        ("a Read of an unwritten key", |sequence| {
            any(
                sequence,
                |step| matches!(step, Step::Read(read) if read.key == KeyRef::Unwritten),
            )
        }),
        ("a Read of a revision ahead", |sequence| {
            any(
                sequence,
                |step| matches!(step, Step::Read(read) if matches!(read.key, KeyRef::Ahead(_))),
            )
        }),
        ("a Read of the latest pair", |sequence| {
            any(
                sequence,
                |step| matches!(step, Step::Read(read) if matches!(read.key, KeyRef::Latest(_))),
            )
        }),
        (
            "a second correction with a Read of the first pair",
            reads_the_first_pair_of_a_second_correction,
        ),
        ("a decision that carries a past expiry line", |sequence| {
            any(sequence, |step| {
                matches!(step, Step::Put(put)
                    if put.category == "DECISION" && put.summary.ends_with("Expires at: 1000000000000"))
            })
        }),
    ];
    let missing: Vec<&str> = (states.iter())
        .filter(|(_, holds)| !sequences.iter().any(holds))
        .map(|(state, _)| *state)
        .collect();
    assert!(missing.is_empty(), "the lane's seeds draw no {missing:?}");
}

/// Two scripted providers answer every sequence of the lane alike: the comparison holds none of the handles, keys and
/// revision numbers, which differ between two stores of one provider, so a difference the lane reports is one of
/// the answers' meaning.
#[test]
fn two_scripted_providers_answer_every_sequence_of_the_lane_alike() {
    let (mut one, mut other) = (
        ScriptedProvider::memory_only(),
        ScriptedProvider::memory_only(),
    );
    for seed in 0..SEQUENCES {
        if let Err(difference) = compare(seed, &mut one, &mut other) {
            panic!("{difference}");
        }
    }
}

/// For each planted defect some seed of the lane differs between the scripted provider and its planted copy. The
/// failure names its seed and its step, holds both answers and prints the sequence as the steps of a case file, and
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
        let printed = difference.to_string();
        let step = difference.step.expect("a step differs");
        let case = serde_json::to_string_pretty(&case_json(seed, &difference.sequence))
            .expect("a case encodes");
        for (identity, answer) in &difference.answers {
            assert!(
                printed.contains(&format!("{identity}: {answer}")),
                "{defect:?}: {printed}"
            );
        }
        assert!(
            printed.contains(&format!("sequence {seed} differs at step {step}"))
                && printed.ends_with(&case),
            "{defect:?}: {printed}"
        );
    }
    assert!(
        unseen.is_empty(),
        "the lane's {SEQUENCES} sequences do not see {unseen:?}"
    );
}
