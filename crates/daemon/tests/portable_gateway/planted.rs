//! The lane of generated sequences in memory, with no daemon: a seed names its sequence, the mask holds the steps
//! it names alone, two scripted providers answer every sequence of the lane alike and reach each state the lane
//! compares, and the scripted provider against a planted copy of itself differs at some seed of the lane for each of
//! twelve planted defects and for a change of each member of an answer. Each defect is a wrapper that changes one
//! request or one answer of the scripted provider and breaks one record of the parent specification's catalog.
//!
//! The scripted provider is built to list `memory` alone, as the lane drives it against a real build, and the runner
//! compares what a Bind lists for `memory`.

use std::collections::{HashMap, HashSet};

use portable_conformance::{
    BindExpect, Case, Caution, CautionStatement, CloseCall, CorrectStatement, FindCall, FindExpect,
    HideStatement, KeyRef, Opened, Provider, ProviderError, PutStatement, ReadCall, ReadExpect,
    ScriptedProvider, Sent, Statement, Step, StoreState, Stored, WorkspaceStatement,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Coverage, DEADLINE_MS, FindAnswer, FindBody, FindRequest,
    HANDLE_BYTES, KEY_BYTES, MAX_LINEAGE_BYTES, MAX_REVISION, MAX_TEXT_FIELD_BYTES, MemoryContent,
    REJECTED_APPROACH, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, expired,
};

use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use super::sequences::{
    EXPIRIES, MASK, Rng, SEQUENCES, Sequence, Unmasked, case_json, compare, cut, generate, run,
};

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
    /// No defect of the twelve: one member of an answer changed, the row of [`members`] at this place.
    Alters(usize),
    /// No defect of the twelve: `changed` names the key of another memory that stands at the same revision, which no
    /// one value of a row gives. The other memory holds that revision at the same place, so the answer differs in
    /// the memory it names alone.
    ChangedNamesAnother,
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

/// What a failure of the lane names where two answers differ, and where an answer holds a provider's error.
const ANSWERS: &str = "the answers";
const ERROR: &str = "a provider's error";

/// One change of a member of an answer: the kind of step that is answered, as a case file names it, the member's
/// place in the answer's line, the value put there, and what the lane then fails with.
type Member = (&'static str, &'static str, Value, &'static str);

/// The members of an answer that no defect of the twelve changes, each with a value the scripted provider never
/// gives there (for a correction's revision, the one it gives a put). In a place, `*` takes each entry of a list
/// and `member=word` goes on only in an object whose member is that word. The answer of a put and of a correction
/// is the stored pair. The comparison holds each member whose row fails with the answers, and the test rejects a
/// comparison that leaves one out; the runner's bounds hold each whose row fails with a provider's
/// error: the request id an answer echoes, both ends of a handle's and of a key's length, a revision's range, and
/// one key for one memory, which every put under one key breaks at the second. A key's length is changed in a
/// correction's pair, since every put under one key out of its bounds fails at the second put also where the
/// runner holds no length.
fn members() -> Vec<Member> {
    let another = || json!("another");
    vec![
        ("put", "key", another(), ERROR),
        ("put", "revision", json!(MAX_REVISION + 1), ERROR),
        ("correct", "key", json!(""), ERROR),
        ("correct", "key", json!("k".repeat(KEY_BYTES.1 + 1)), ERROR),
        ("correct", "key", another(), ANSWERS),
        ("correct", "revision", json!(100_003), ANSWERS),
        ("bind", "request_id", another(), ERROR),
        ("bind", "handle", json!(""), ERROR),
        (
            "bind",
            "handle",
            json!("h".repeat(HANDLE_BYTES.1 + 1)),
            ERROR,
        ),
        ("bind", "version", json!(2), ANSWERS),
        ("bind", "capabilities", json!([]), ANSWERS),
        ("bind", "capabilities/*/source", another(), ANSWERS),
        (
            "bind",
            "capabilities/*/operations",
            json!(["find"]),
            ANSWERS,
        ),
        (
            "bind",
            "capabilities/*",
            json!({"source": "memory", "operations": ["find", "read"], "candidates": true}),
            ANSWERS,
        ),
        ("bind", "scope/workspace", another(), ANSWERS),
        ("bind", "scope/principal", another(), ANSWERS),
        ("bind", "versions", json!([9]), ANSWERS),
        ("find", "request_id", another(), ERROR),
        ("find", "results/*/source", another(), ANSWERS),
        ("find", "results/*/revision", json!(1), ANSWERS),
        ("find", "results/*/label", json!("outdated"), ANSWERS),
        (
            "find",
            "results/*/provenance/scope",
            json!("principal"),
            ANSWERS,
        ),
        ("find", "sources/*/source", another(), ANSWERS),
        ("find", "sources/*/gap", json!("deadline"), ANSWERS),
        ("find", "sources/*/freshness", json!("stale"), ANSWERS),
        ("read", "request_id", another(), ERROR),
        ("read", "outcome=content/revision", json!(1), ANSWERS),
        ("read", "content/category", another(), ANSWERS),
        ("read", "content/summary", another(), ANSWERS),
        ("read", "content/rationale", another(), ANSWERS),
        ("read", "provenance/source_kind", another(), ANSWERS),
        ("read", "provenance/lineage", another(), ANSWERS),
        ("read", "provenance/label", json!("outdated"), ANSWERS),
        ("read", "provenance/scope", json!("principal"), ANSWERS),
    ]
}

/// `answer` with the member at `place` replaced by `to`, in each object of its line that holds one there.
fn altered<T: Serialize + DeserializeOwned>(answer: &T, place: &str, to: &Value) -> T {
    fn set(value: &mut Value, place: &[&str], to: &Value) {
        let Some((member, rest)) = place.split_first() else {
            *value = to.clone();
            return;
        };
        if let Some((name, word)) = member.split_once('=') {
            if value[name] == *word {
                set(value, rest, to);
            }
        } else if *member == "*" {
            let entries = value.as_array_mut().into_iter().flatten();
            entries.for_each(|entry| set(entry, rest, to));
        } else if let Some(held) = value.get_mut(*member) {
            set(held, rest, to);
        }
    }
    let mut line = serde_json::to_value(answer).expect("an answer encodes");
    set(&mut line, &place.split('/').collect::<Vec<_>>(), to);
    serde_json::from_value(line).expect("the changed answer decodes")
}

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
    /// The gateways a call started and no close ended: the wrapper refuses a close of any other, as the provider
    /// interface says the suite sends none. Of those, the gateways whose answer found the store lost: the wrapper
    /// refuses any call on one but its close, since a gateway of release 1 exits once its daemon is lost.
    started: HashSet<String>,
    lost: HashSet<String>,
    store_lost: bool,
}

impl Planted {
    fn new(defect: Defect) -> Self {
        Self {
            inner: ScriptedProvider::memory_only().with_version_2(),
            defect,
            revisions: HashMap::new(),
            texts: HashMap::new(),
            first_bind: HashMap::new(),
            refused: HashSet::new(),
            handles: HashMap::new(),
            started: HashSet::new(),
            lost: HashSet::new(),
            store_lost: false,
        }
    }

    /// Starts the gateway at a call, and refuses a call on one whose answer found the store lost.
    fn call(&mut self, gateway: &str) -> Result<(), ProviderError> {
        if self.lost.contains(gateway) {
            return Err(ProviderError(format!(
                "{gateway:?} ended behind the loss of the store"
            )));
        }
        self.started.insert(gateway.to_owned());
        Ok(())
    }

    /// The gateway a call goes to: the one its handle was given on, under the defect that lets a foreign handle
    /// serve, else its own.
    fn served_by(&self, gateway: &str, handle: &str) -> String {
        match self.handles.get(handle) {
            Some(holder) if self.defect == Defect::ForeignHandleServes => holder.clone(),
            _ => gateway.to_owned(),
        }
    }

    /// The answer of a step of `kind`, with the member changed that the defect's row of [`members`] names there.
    fn alter<T: Serialize + DeserializeOwned>(&self, kind: &str, answer: T) -> T {
        let Defect::Alters(at) = self.defect else {
            return answer;
        };
        match &members()[at] {
            (of, place, to, _) if *of == kind => altered(&answer, place, to),
            _ => answer,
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
        *self = Self::new(self.defect);
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let stored = self.inner.seed(statement)?;
        let kind = match (statement, &stored) {
            (Statement::Put { memory, .. }, Some(stored)) => {
                self.revisions
                    .insert(stored.key.clone(), vec![stored.revision]);
                self.texts
                    .insert(stored.key.clone(), memory.content.clone());
                "put"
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
                "correct"
            }
            _ => return Ok(stored),
        };
        Ok(stored.map(|Stored { key, revision }| {
            let pair = self.alter(kind, json!({"key": key, "revision": revision}));
            Stored {
                key: pair["key"].as_str().expect("a key").to_owned(),
                revision: pair["revision"].as_u64().expect("a revision"),
            }
        }))
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)?;
        self.store_lost |= matches!(state, StoreState::Unavailable);
        Ok(())
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.call(gateway)?;
        let (mut sent, asked) = (sent.clone(), sent.request.clone());
        match self.defect {
            Defect::DirectoryMaps if asked.directory.is_some() => {
                sent.request.existing_project = true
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
        if self.defect == Defect::RebindKeepsFirst
            && matches!(answer.body, BindBody::Bound { .. })
            && let Some(first) = self.first_bind.get(gateway)
        {
            let mut again = sent.clone();
            again.request.workspace.clone_from(&first.workspace);
            again.request.directory.clone_from(&first.directory);
            again.request.existing_project = first.existing_project;
            self.inner.close(gateway)?;
            answer = self.inner.bind(gateway, &again)?;
        }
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
        Ok(self.alter("bind", answer))
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.call(gateway)?;
        let served_by = self.served_by(gateway, &sent.request.handle);
        let mut answer = self.inner.find(&served_by, sent)?;
        let FindBody::Found { results, sources } = &mut answer.body else {
            return Ok(answer);
        };
        if self.store_lost
            && (sources.iter()).any(|report| report.coverage == Coverage::Unavailable)
        {
            self.lost.insert(gateway.to_owned());
        }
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
        Ok(self.alter("find", answer))
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.call(gateway)?;
        let served_by = self.served_by(gateway, &sent.request.handle);
        let mut answer = self.inner.read(&served_by, sent)?;
        if self.store_lost && answer.body == ReadBody::Answered(ReadOutcome::Unavailable) {
            self.lost.insert(gateway.to_owned());
        }
        let asked = &sent.request;
        match (&answer.body, self.defect) {
            (ReadBody::Answered(ReadOutcome::Changed { key, .. }), Defect::ChangedOneHop) => {
                let held = &self.revisions[key];
                if held.len() >= 3 && held[0] == asked.revision {
                    let (key, revision) = (key.clone(), held[1]);
                    answer.body = ReadBody::Answered(ReadOutcome::Changed { key, revision });
                }
            }
            (
                ReadBody::Answered(ReadOutcome::Changed { key, revision }),
                Defect::ChangedNamesAnother,
            ) => {
                let another = (self.revisions.iter())
                    .filter(|(other, held)| *other != key && held.last() == Some(revision))
                    .map(|(other, _)| other.clone())
                    .min();
                if let Some(key) = another {
                    let revision = *revision;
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
        Ok(self.alter("read", answer))
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        if !self.started.remove(gateway) {
            return Err(ProviderError(format!(
                "{gateway:?} is no gateway a call started and no close ended"
            )));
        }
        self.refused.remove(gateway);
        self.lost.remove(gateway);
        self.inner.close(gateway)
    }
}

/// SplitMix64 gives the published reference outputs from the state 0: the vectors come from an implementation over
/// big integers outside this code.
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

/// A seed names its sequence: each seed of the lane gives the same steps twice, no two seeds give one sequence, and
/// the seed alone sets the state. The first workspaces of sequence 0 are worked by hand from the reference outputs
/// above, 35, 0 and 79 modulo 100: `b` names `d1` (35 < 50), the mapped pair is drawn (0 < 50), and `n` maps `d2`.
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
    let workspace = |name: &str, directory: Option<&str>, existing_project| {
        Step::Workspace(WorkspaceStatement {
            name: name.to_owned(),
            directory: directory.map(str::to_owned),
            existing_project,
            unresolved: false,
        })
    };
    let first = [
        workspace("a", None, false),
        workspace("b", Some("d1"), false),
        workspace("m", Some("d1"), true),
        workspace("n", Some("d2"), true),
    ];
    assert_eq!(sequences[0].steps[..4], first);
}

/// Each entry of the mask holds each kind of step it names and no other entry does, and a put and a correction with
/// every field at its bound hold none, so that the runner refuses a masked step and lets the steps up to the bounds
/// through.
#[test]
fn each_entry_of_the_mask_holds_the_steps_it_names_alone() {
    let drawn = generate(0).steps;
    let first = |kind: fn(&Step) -> bool| {
        drawn
            .iter()
            .find(|step| kind(step))
            .cloned()
            .expect("sequence 0 draws it")
    };
    let (Step::Put(put), Step::Find(find), Step::Read(read)) = (
        first(|step| matches!(step, Step::Put(_))),
        first(|step| matches!(step, Step::Find(_))),
        first(|step| matches!(step, Step::Read(_))),
    ) else {
        unreachable!("each step is of its kind")
    };
    let over = "x".repeat(MAX_TEXT_FIELD_BYTES + 1);
    let memory = put.memory.clone();
    let writer = |writer: &str| {
        Step::Put(PutStatement {
            writer: writer.into(),
            ..put.clone()
        })
    };
    let find_at = |deadline_ms| {
        Step::Find(FindCall {
            deadline_ms,
            ..find.clone()
        })
    };
    let read_at = |deadline_ms| {
        Step::Read(ReadCall {
            deadline_ms,
            ..read.clone()
        })
    };
    let masked = [
        (writer("bot"), 0),
        (
            Step::Put(PutStatement {
                category: over.clone(),
                ..put.clone()
            }),
            1,
        ),
        (
            Step::Put(PutStatement {
                summary: over.clone(),
                ..put.clone()
            }),
            1,
        ),
        (
            Step::Put(PutStatement {
                rationale: over.clone(),
                ..put.clone()
            }),
            1,
        ),
        (
            Step::Put(PutStatement {
                lineage: "l".repeat(MAX_LINEAGE_BYTES + 1),
                ..put.clone()
            }),
            1,
        ),
        (
            Step::Correct(CorrectStatement {
                memory: memory.clone(),
                summary: over.clone(),
                rationale: String::new(),
            }),
            1,
        ),
        (
            Step::Correct(CorrectStatement {
                memory: memory.clone(),
                summary: String::new(),
                rationale: over,
            }),
            1,
        ),
        (
            Step::Caution(CautionStatement {
                memory: memory.clone(),
                caution: Caution::Outdated,
            }),
            2,
        ),
        (Step::Hide(HideStatement { memory }), 2),
        (find_at(DEADLINE_MS.0), 3),
        (find_at(DEADLINE_MS.1 - 1), 3),
        (read_at(DEADLINE_MS.0), 3),
        (read_at(DEADLINE_MS.1 - 1), 3),
    ];
    let holding = |step: &Step| {
        (0..MASK.len())
            .filter(|&entry| (MASK[entry].holds)(step, Unmasked::default()))
            .collect::<Vec<_>>()
    };
    for (step, entry) in &masked {
        assert_eq!(holding(step), [*entry], "{step:?}");
    }
    let at_bound = "x".repeat(MAX_TEXT_FIELD_BYTES);
    let admitted = [
        Step::Put(PutStatement {
            category: at_bound.clone(),
            summary: at_bound.clone(),
            rationale: at_bound.clone(),
            lineage: "l".repeat(MAX_LINEAGE_BYTES),
            ..put.clone()
        }),
        Step::Correct(CorrectStatement {
            memory: put.memory.clone(),
            summary: at_bound.clone(),
            rationale: at_bound,
        }),
        writer("assistant"),
        writer("memory_classifier"),
        writer("model"),
        writer("user"),
        find_at(DEADLINE_MS.1),
        read_at(DEADLINE_MS.1),
    ];
    for step in &admitted {
        assert_eq!(holding(step), Vec::<usize>::new(), "{step:?}");
    }
}

/// One step of a sequence with the first provider's answer to it.
type Answered<'a> = (&'a Step, &'a Value);

/// Whether one answered step of a sequence reaches a state, read beside what the steps before it did.
type State = (&'static str, fn(Answered<'_>, &Reached) -> bool);

/// What the steps of a sequence before the present one did: the corrections of each memory, the memories retired,
/// the decisions put with a past expiry line, the workspace of each memory, the workspace each gateway is bound to,
/// the memory each workspace reaches (its own, or the existing project's at its directory), and the sequence's scan
/// bound.
#[derive(Default)]
struct Reached {
    corrections: HashMap<String, usize>,
    retired: HashSet<String>,
    lapsed_decisions: HashSet<String>,
    homes: HashMap<String, String>,
    bindings: HashMap<String, String>,
    owners: HashMap<String, String>,
    scan_bound: Option<u32>,
}

impl Reached {
    /// Takes in one answered step, once the states have been read at it.
    fn after(&mut self, (step, answer): Answered<'_>) {
        match step {
            Step::Workspace(statement) => {
                let owner = match &statement.directory {
                    Some(directory) if statement.existing_project => format!("project {directory}"),
                    _ => format!("workspace {}", statement.name),
                };
                self.owners.insert(statement.name.clone(), owner);
            }
            Step::Put(put) => {
                self.homes.insert(put.memory.clone(), put.workspace.clone());
                let lapsed = format!("Expires at: {}", EXPIRIES[0]);
                if put.category == "DECISION" && put.summary.ends_with(&lapsed) {
                    self.lapsed_decisions.insert(put.memory.clone());
                }
            }
            Step::Correct(correct) => {
                *self.corrections.entry(correct.memory.clone()).or_default() += 1;
                self.lapsed_decisions.remove(&correct.memory);
            }
            Step::Retire(retire) => drop(self.retired.insert(retire.memory.clone())),
            Step::Bind(bind) if answer["bound"].is_object() => {
                self.bindings
                    .insert(bind.gateway.clone(), bind.workspace.clone());
            }
            Step::Close(close) => drop(self.bindings.remove(&close.gateway)),
            _ => {}
        }
    }

    /// Whether the Read asks through its own gateway's binding for a memory of that binding's workspace.
    fn own(&self, read: &ReadCall, memory: &str) -> bool {
        read.handle_of.is_none()
            && (self.bindings.get(&read.gateway))
                .is_some_and(|workspace| self.homes.get(memory) == Some(workspace))
    }

    /// Whether the Find goes through its own gateway's binding, and that binding reaches as many live memories as the
    /// scan bound reads, each of which holds a term of the query, as the runner requires under a scan bound.
    fn at_the_bound(&self, find: &FindCall) -> bool {
        let owner = |workspace: &String| self.owners.get(workspace);
        let Some(reached) = (self.bindings.get(&find.gateway)).filter(|_| find.handle_of.is_none())
        else {
            return false;
        };
        let live = (self.homes.iter())
            .filter(|(memory, home)| {
                !self.retired.contains(*memory) && owner(home) == owner(reached)
            })
            .count();
        self.scan_bound
            .is_some_and(|rows| live > 0 && live == rows as usize)
    }
}

fn refused(step: &Step, answer: &Value, word: &str) -> bool {
    matches!(step, Step::Bind(_)) && answer["refused"] == word
}

fn read_outcome(answer: &Value) -> &str {
    answer["outcome"]["outcome"].as_str().unwrap_or("")
}

/// Whether a Find's answer holds a source report that `holds`.
fn reports(step: &Step, answer: &Value, holds: fn(&Value) -> bool) -> bool {
    matches!(step, Step::Find(_))
        && (answer["sources"].as_array()).is_some_and(|reports| reports.iter().any(holds))
}

/// The states the lane's comparisons rest on, each read from an answer of the scripted provider.
const STATES: [State; 17] = [
    ("a Find that the scan bound cuts", |(step, answer), _| {
        reports(step, answer, |report| {
            report["outcome"] == "partial" && report["gap"] == "scan_bound"
        })
    }),
    (
        "a Find that reads as many rows as the scan bound, complete",
        |(step, answer), reached| {
            matches!(step, Step::Find(find) if reached.at_the_bound(find))
                && reports(step, answer, |report| {
                    report["source"] == "memory" && report["outcome"] == "complete"
                })
        },
    ),
    (
        "a close of a gateway the runner closed behind the loss",
        |(step, answer), _| matches!(step, Step::Close(_)) && answer == "closed already",
    ),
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
        reports(step, answer, |report| report["outcome"] == "unavailable")
    }),
    ("a Read that reads the lost store", |(step, answer), _| {
        matches!(step, Step::Read(_)) && read_outcome(answer) == "unavailable"
    }),
    (
        "a Bind of another version alone refused",
        |(step, answer), _| refused(step, answer, "unsupported_version"),
    ),
    (
        "a Bind of an unresolved workspace refused",
        |(step, answer), _| refused(step, answer, "directory_unresolved"),
    ),
    ("a Bind behind the loss refused", |(step, answer), _| {
        refused(step, answer, "daemon_unreachable")
    }),
    ("a Bind on a bound gateway refused", |(step, answer), _| {
        refused(step, answer, "already_bound")
    }),
    ("a mapped workspace bound", |(step, answer), _| {
        matches!(step, Step::Bind(bind) if ["m", "n"].contains(&bind.workspace.as_str()))
            && answer["bound"].is_object()
    }),
    ("a narrow Bind bound", |(step, answer), _| {
        matches!(step, Step::Bind(bind) if !bind.sources.iter().any(|source| source == "memory")
            || bind.operations.len() < 2)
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
            let Step::Read(ReadCall {
                key: KeyRef::First(memory),
                ..
            }) = step
            else {
                return false;
            };
            reached.corrections.get(memory) >= Some(&2) && read_outcome(answer) == "changed"
        },
    ),
    (
        "a Read of a retired memory through its workspace's binding missing",
        |(step, answer), reached| {
            let Step::Read(
                read @ ReadCall {
                    key: KeyRef::Latest(memory),
                    ..
                },
            ) = step
            else {
                return false;
            };
            reached.retired.contains(memory)
                && reached.own(read, memory)
                && read_outcome(answer) == "missing"
        },
    ),
];

/// `Planted::new(Defect::Inert)` must preserve the scripted provider's answers for every generated sequence across
/// separate stores. The wrapper accepts a gateway close only if `started` contains that gateway, and the set is
/// empty after each sequence, so the runner closes every gateway a sequence opened.
/// The comparison holds none of the handles and keys, which differ between two stores of the scripted provider (its
/// revisions do not, and the real-build lane holds the revisions to the sequence's names). The answers of the lane's
/// seeds reach each state the lane compares, the rare ones among them, so that a generator that never reaches a
/// state fails here. And the loader takes each sequence's printed case with these answers as its expectations: a
/// seed that draws a Find or a Read with the handle of a gateway that holds no binding fails here, since the loader
/// refuses that member, and so does a printed case without a close of the runner's or with one that reached neither
/// provider.
#[test]
fn the_scripted_provider_answers_every_sequence_alike_and_reaches_each_state_the_lane_compares() {
    let mut reached = [false; STATES.len()];
    for seed in 0..SEQUENCES {
        let mut inert = Planted::new(Defect::Inert);
        let (answers, closed) = compare(
            seed,
            &mut ScriptedProvider::memory_only().with_version_2(),
            &mut inert,
        )
        .unwrap_or_else(|difference| panic!("{difference}"));
        assert!(
            inert.started.is_empty(),
            "sequence {seed} left {:?} open",
            inert.started
        );
        let sequence = generate(seed);
        let printed = case_json(seed, &sequence, &closed);
        loaded(&printed, &sequence.steps, &answers, &closed);
        let mut before = Reached {
            scan_bound: sequence.scan_bound,
            ..Reached::default()
        };
        for answered in sequence.steps.iter().zip(&answers) {
            for (at, (_, holds)) in STATES.iter().enumerate() {
                reached[at] |= holds(answered, &before);
            }
            before.after(answered);
        }
    }
    let missing: Vec<&str> = (STATES.iter().zip(reached))
        .filter(|(_, reached)| !reached)
        .map(|((state, _), _)| *state)
        .collect();
    assert!(missing.is_empty(), "the lane's seeds reach no {missing:?}");
}

/// Whether a defect can first show at a step: a call whose answer the defect's change reaches. The workspace defects
/// change a Bind's request and show at a later Find or Read, since the wrapper's Bind answer names the workspace the
/// host asked for; the handle defect changes which binding serves a Find or a Read.
fn shows_at(defect: Defect, step: &Step) -> bool {
    match defect {
        Defect::ChangedOneHop
        | Defect::StaleContent
        | Defect::ExpiredReadsMissing
        | Defect::ChangedNamesAnother => {
            matches!(step, Step::Read(_))
        }
        Defect::DropsLastAtLimit
        | Defect::SwapsTopTwo
        | Defect::CompleteUnderBound
        | Defect::ExpiryForAnyCategory
        | Defect::CaseSensitive => matches!(step, Step::Find(_)),
        Defect::RefusedBindBinds => matches!(step, Step::Bind(_)),
        Defect::DirectoryMaps | Defect::RebindKeepsFirst | Defect::ForeignHandleServes => {
            matches!(step, Step::Find(_) | Step::Read(_))
        }
        Defect::Alters(at) => {
            let step = serde_json::to_value(step).expect("a step encodes");
            step.get(members()[at].0).is_some()
        }
        Defect::Inert => false,
    }
}

/// For each planted defect some seed of the lane differs between the scripted provider and its planted copy, in the
/// answers and at a call the defect's change reaches. The failure names its seed and its step, holds both answers and
/// prints the steps that ran as a case file under the sequence's scan bound, which the loader takes whole with the
/// first provider's answers as its expectations, and the seed fails again at the same step on a second run.
#[test]
fn the_lane_fails_on_each_of_the_twelve_planted_defects_and_again_on_its_seed() {
    let mut unseen = Vec::new();
    for defect in DEFECTS {
        let differs = |seed| {
            compare(
                seed,
                &mut ScriptedProvider::memory_only().with_version_2(),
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
        assert_eq!(difference.what, ANSWERS, "{defect:?}: {difference}");
        assert!(
            shows_at(defect, &generated[step]),
            "{defect:?} shows at another call: {difference}"
        );
        let shown = difference.to_string();
        for (identity, answer) in &difference.answers {
            assert!(
                shown.contains(&format!("{identity}: {answer}")),
                "{defect:?}: {shown}"
            );
        }
        let case = difference.case();
        let printed = serde_json::to_string_pretty(&case).expect("a case encodes");
        assert!(
            shown.contains(&format!("sequence {seed} differs at step {step}"))
                && shown.ends_with(&printed),
            "{defect:?}: {shown}"
        );
        // The first provider answers the steps that ran as it answers them beside itself.
        let memory_only = || ScriptedProvider::memory_only().with_version_2();
        let (answers, _) =
            compare(seed, &mut memory_only(), &mut memory_only()).expect("one provider twice");
        let (ran, closed) = (&generated[..=step], &difference.closed);
        let whole = loaded(&case, ran, &answers[..=step], closed);
        let bound = difference.sequence.scan_bound;
        assert_eq!(whole.scan_bound, bound, "{defect:?}");
    }
    assert!(
        unseen.is_empty(),
        "the lane's {SEQUENCES} sequences do not see {unseen:?}"
    );
}

/// The lane fails on a change of each member of an answer that [`members`] names, a Find result's label and the
/// label of a Read's content among them, and on a `changed` that names another memory: for each some sequence of
/// the lane first differs at a step of its kind and with what its row says. So the comparison leaves out no member
/// of an answer, and the runner holds each answer to its request and to the contract's bounds.
#[test]
fn the_lane_fails_on_a_change_of_each_member_of_an_answer() {
    let rows = (members().into_iter().enumerate())
        .map(|(at, row)| (Defect::Alters(at), row.3, format!("{row:?}")));
    let another = (
        Defect::ChangedNamesAnother,
        ANSWERS,
        "the memory a changed outcome names".to_owned(),
    );
    for (defect, what, change) in rows.chain([another]) {
        let shows = |seed| {
            let (mut scripted, mut planted) = (
                ScriptedProvider::memory_only().with_version_2(),
                Planted::new(defect),
            );
            let difference = compare(seed, &mut scripted, &mut planted).err()?;
            let step = &difference.sequence.steps[difference.step?];
            Some(difference.what == what && shows_at(defect, step))
        };
        assert!(
            (0..SEQUENCES).any(|seed| shows(seed) == Some(true)),
            "no sequence of the lane first fails with {what} at a step that shows {change}"
        );
    }
}

/// A sequence is held to every entry of the mask but the ones its own draws take: a hide is refused beside any draw,
/// and a caution and a deadline below the longest in a sequence that names no draw or the other one.
#[test]
fn the_runner_refuses_a_masked_step() {
    let memory = || "k1".to_owned();
    let hide = Step::Hide(HideStatement { memory: memory() });
    let caution = Step::Caution(CautionStatement {
        memory: memory(),
        caution: Caution::Outdated,
    });
    let mut short = find("g1");
    short["find"]["deadline_ms"] = json!(DEADLINE_MS.1 - 1);
    let short: Step = serde_json::from_value(short).expect("a Find");
    let let_through = |cautions, deadlines| Unmasked {
        cautions,
        deadlines,
    };
    for (step, unmasked) in [
        (&hide, let_through(false, false)),
        (&hide, let_through(true, true)),
        (&caution, let_through(false, false)),
        (&caution, let_through(false, true)),
        (&short, let_through(false, false)),
        (&short, let_through(true, false)),
    ] {
        let mut sequence = Sequence {
            unmasked,
            ..generate(0)
        };
        sequence.steps.insert(1, step.clone());
        let memory_only = || ScriptedProvider::memory_only().with_version_2();
        let refused = std::panic::catch_unwind(|| {
            drop(run(0, &sequence, &mut memory_only(), &mut memory_only()));
        })
        .expect_err("the runner refuses the step");
        let said = refused.downcast_ref::<String>().expect("a message");
        assert!(
            said.contains("which the lane does not draw"),
            "{step:?} beside {unmasked:?}: {said}"
        );
    }
}

/// PC5: the contract's deadline rules as the runner holds an answer to them ([`cut`]): what a call with time to spare
/// gives, the answer of the same call at a deadline of 1 ms, and whether the rules allow it. At the longest deadline
/// the runner takes no answer by these rules.
#[test]
fn the_runner_takes_the_answers_the_deadline_rules_allow_a_cut_call() {
    let whole = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    let gap =
        |gap| json!({"source": "memory", "outcome": "partial", "gap": gap, "freshness": "current"});
    let (deadline, bound) = (gap("deadline"), gap("scan_bound"));
    let lost = json!({"source": "memory", "outcome": "unavailable"});
    let denied = json!({"source": "other", "outcome": "denied"});
    let denied_lost = json!({"source": "other", "outcome": "unavailable"});
    let (one, none) = (json!([{"memory": "k1"}]), json!([]));
    let finds = [
        ((&one, json!([whole])), (&none, json!([deadline])), true),
        ((&one, json!([whole])), (&none, json!([lost])), true),
        ((&one, json!([bound])), (&none, json!([bound])), true),
        ((&one, json!([bound])), (&none, json!([deadline])), true),
        ((&one, json!([bound])), (&none, json!([lost])), true),
        ((&one, json!([bound])), (&none, json!([whole])), false),
        (
            (&one, json!([whole, denied])),
            (&none, json!([lost, denied])),
            true,
        ),
        (
            (&none, json!([whole, denied])),
            (&none, json!([whole, denied])),
            true,
        ),
        ((&one, json!([whole])), (&none, json!([whole])), false),
        ((&one, json!([whole])), (&one, json!([deadline])), false),
        (
            (&one, json!([whole])),
            (&none, json!([gap("read_interrupted")])),
            false,
        ),
        ((&one, json!([whole])), (&none, json!([])), false),
        (
            (&none, json!([denied])),
            (&none, json!([denied_lost])),
            false,
        ),
        ((&none, json!([lost])), (&none, json!([deadline])), false),
    ];
    let found = |(results, sources)| json!({"results": results, "sources": sources});
    let outcome = |word| json!({"outcome": {"outcome": word}});
    let refused = json!({"refused": "malformed_request"});
    let mut finds: Vec<_> = (finds.into_iter())
        .map(|(exact, got, allowed)| (found(exact), found(got), allowed))
        .collect();
    finds.push((refused.clone(), found((&none, json!([lost]))), false));
    let reads = vec![
        (outcome("content"), outcome("unavailable"), true),
        (outcome("missing"), outcome("unavailable"), true),
        (outcome("changed"), outcome("unavailable"), true),
        (outcome("denied"), outcome("unavailable"), false),
        (outcome("content"), outcome("missing"), false),
        (refused, outcome("unavailable"), false),
    ];
    let read = json!({"read": {"gateway": "g1", "source": "memory", "key": "unwritten",
        "deadline_ms": DEADLINE_MS.1, "expect": {}}});
    let mut no_term = find("g1");
    no_term["find"]["query"] = json!("");
    let empty = |report: &Value| found((&none, json!([report])));
    let no_terms = vec![
        (empty(&whole), empty(&lost), true),
        (empty(&whole), empty(&deadline), false),
    ];
    for (mut call, kind, cases) in [
        (find("g1"), "find", finds),
        (no_term, "find", no_terms),
        (read, "read", reads),
    ] {
        let longest: Step = serde_json::from_value(call.clone()).expect("a call");
        call[kind]["deadline_ms"] = json!(1);
        let short: Step = serde_json::from_value(call).expect("a call");
        for (exact, got, allowed) in cases {
            assert_eq!(
                cut(&short, &exact, &got),
                allowed,
                "{exact} answered as {got}"
            );
            assert!(!cut(&longest, &exact, &got), "{exact} answered as {got}");
        }
    }
}

/// A sequence written by hand, its steps as a case file states them.
fn written(scan_bound: Option<u32>, steps: Value) -> Sequence {
    let steps = serde_json::from_value(steps).expect("the steps of a case file");
    let unmasked = Unmasked::default();
    Sequence {
        scan_bound,
        steps,
        unmasked,
    }
}

/// A Bind of the workspace `a` that the store accepts, as a case file states it.
fn bind(gateway: &str) -> Value {
    json!({"bind": {"gateway": gateway, "workspace": "a", "principal": "p1", "host_session": "s1", "versions": [1],
        "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}})
}

/// A Find of `alpha` in the memory source with the limit 1, as a case file states it.
fn find(gateway: &str) -> Value {
    json!({"find": {"gateway": gateway, "query": "alpha", "sources": ["memory"], "limit": 1,
        "deadline_ms": DEADLINE_MS.1, "expect": {}}})
}

/// Two memories of one word and a Find of it with the limit 1 under a scan bound of 1: a real build, which holds
/// one row of every term ahead of an older one, answers `complete`, and the scripted provider `partial` with
/// `scan_bound`. The contract allows both, so the runner refuses the sequence before either provider sees it.
#[test]
#[should_panic(expected = "a limit at or under its sequence's scan bound")]
fn the_runner_refuses_a_find_at_or_under_its_sequence_s_scan_bound() {
    let put = |memory: &str| {
        json!({"put": {"memory": memory, "workspace": "a", "category": "DECISION", "summary": "alpha",
            "rationale": "", "writer": "assistant", "lineage": memory}})
    };
    let steps = json!([{"workspace": {"name": "a"}}, put("k1"), put("k2"), bind("g1"), find("g1")]);
    let memory_only = || ScriptedProvider::memory_only().with_version_2();
    let sequence = written(Some(1), steps);
    drop(run(0, &sequence, &mut memory_only(), &mut memory_only()));
}

/// Two memories under a scan bound of 1, one of them without the word a Find asks for: a real build counts the one
/// record that holds the word and answers `complete`, and the scripted provider counts both and answers `partial` with
/// `scan_bound`. The contract allows both, so the runner refuses the sequence before either provider sees it.
#[test]
#[should_panic(expected = "holds no term of the memory of step 2")]
fn the_runner_refuses_a_memory_with_no_term_of_a_find_under_a_scan_bound() {
    let put = |memory: &str, summary: &str| {
        json!({"put": {"memory": memory, "workspace": "a", "category": "DECISION", "summary": summary,
            "rationale": "", "writer": "assistant", "lineage": memory}})
    };
    let mut asked = find("g1");
    asked["find"]["limit"] = json!(2);
    let steps = json!([{"workspace": {"name": "a"}}, put("k1", "alpha"), put("k2", "bravo"), bind("g1"), asked]);
    let memory_only = || ScriptedProvider::memory_only().with_version_2();
    let sequence = written(Some(1), steps);
    drop(run(0, &sequence, &mut memory_only(), &mut memory_only()));
}

/// A word or a list of an answer as the contract's type, where the answer holds one.
fn word<T: DeserializeOwned>(value: &Value) -> Option<T> {
    serde_json::from_value(value.clone()).ok()
}

/// The step with the first provider's answer as its expectation: a Bind's refusal, a Find's count and reports, a
/// Read's outcome and the memory that content and `changed` name.
fn expecting(step: &Step, answer: &Value) -> Step {
    let mut step = step.clone();
    match &mut step {
        Step::Bind(bind) => {
            if let Some(refusal) = word(&answer["refused"]) {
                bind.expect = BindExpect::Refused(refusal);
            }
        }
        Step::Find(find) => {
            find.expect = FindExpect {
                count: answer["results"].as_array().map(Vec::len),
                sources: word(&answer["sources"]),
                ..FindExpect::default()
            };
        }
        Step::Read(read) => {
            let outcome = &answer["outcome"];
            let memory = match (&read.key, read_outcome(answer)) {
                (KeyRef::First(memory) | KeyRef::Latest(memory), "content") => Some(memory.clone()),
                (_, "changed") => word(&outcome["memory"]),
                _ => None,
            };
            read.expect = ReadExpect {
                outcome: word(&outcome["outcome"]),
                memory,
                ..ReadExpect::default()
            };
        }
        _ => {}
    }
    step
}

/// The printed case of `steps` as the loader takes it: each call's expectation put back as the first provider's
/// answer gives it, the whole decoded as a case that holds the steps the providers saw, which leave out a close that
/// answered `closed already` and hold each close of the runner's behind its step, and that the loader's check takes.
fn loaded(printed: &Value, steps: &[Step], answers: &[Value], closed: &[(usize, String)]) -> Case {
    let mut ran = Vec::new();
    for (at, (step, answer)) in steps.iter().zip(answers).enumerate() {
        if answer != "closed already" {
            ran.push(expecting(step, answer));
        }
        for (_, gateway) in closed.iter().filter(|(behind, _)| *behind == at) {
            let gateway = gateway.clone();
            ran.push(Step::Close(CloseCall { gateway }));
        }
    }
    let mut case = printed.clone();
    let slots = case["steps"].as_array_mut().into_iter().flatten();
    for (slot, step) in slots.zip(&ran) {
        let whole = serde_json::to_value(step).expect("a step encodes");
        if let Some((kind, call)) = whole.as_object().and_then(|step| step.iter().next())
            && let Some(expect) = call.get("expect")
        {
            slot[kind]["expect"] = expect.clone();
        }
    }
    let case: Case = serde_json::from_value(case)
        .unwrap_or_else(|error| panic!("the printed case decodes as no case, {error}: {printed}"));
    assert_eq!(
        case.steps, ran,
        "the printed steps are those the providers saw"
    );
    if let Err(reason) = case.check() {
        panic!("the loader refuses the printed case, {reason}: {printed}");
    }
    case
}

/// Behind the loss a Find's `unavailable` ends its gateway, and the Bind that follows goes to a gateway the runner
/// closed. The printed case holds that close behind the Find: the loader takes it with the lane's answers as its
/// expectations, and the suite, which runs it on the scripted provider, meets each of them again. A printed case
/// without the close binds a bound gateway, and the loader refuses its `daemon_unreachable`.
#[test]
fn a_printed_case_holds_the_runner_s_close_and_runs_the_steps_of_its_sequence() {
    let workspace = json!({"workspace": {"name": "a"}});
    let lost = json!({"store": "unavailable"});
    let steps = json!([workspace, bind("g1"), lost, find("g1"), bind("g1")]);
    let sequence = written(None, steps);
    let memory_only = || ScriptedProvider::memory_only().with_version_2();
    let (answers, closed) = run(0, &sequence, &mut memory_only(), &mut memory_only())
        .unwrap_or_else(|difference| panic!("{difference}"));
    assert_eq!(closed, [(3, "g1".to_owned())]);
    let printed = case_json(0, &sequence, &closed);
    let case = loaded(&printed, &sequence.steps, &answers, &closed);
    let report = portable_conformance::run(&mut memory_only(), &[case], "");
    assert!(report.passed, "{report:?}");
}

#[test]
fn a_provider_s_error_fails_the_lane_also_where_both_providers_give_it() {
    let mut steps = generate(0).steps;
    let put = (steps.iter())
        .position(|step| matches!(step, Step::Put(_)))
        .expect("a put");
    steps.truncate(put + 1);
    steps.insert(put, Step::Store(StoreState::Unavailable));
    let sequence = Sequence {
        scan_bound: None,
        steps,
        unmasked: Unmasked::default(),
    };
    let memory_only = || ScriptedProvider::memory_only().with_version_2();
    let difference =
        run(0, &sequence, &mut memory_only(), &mut memory_only()).expect_err("a put fails");
    assert_eq!((difference.step, difference.what), (Some(put + 1), ERROR));
}
