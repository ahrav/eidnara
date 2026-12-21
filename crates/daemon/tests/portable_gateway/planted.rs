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
    Caution, CautionStatement, CorrectStatement, FindCall, HideStatement, KeyRef, Opened, Provider,
    ProviderError, PutStatement, ReadCall, ScriptedProvider, Sent, Statement, Step, StoreState,
    Stored, WorkspaceStatement,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Coverage, DEADLINE_MS, FindAnswer, FindBody, FindRequest,
    Label, MAX_LINEAGE_BYTES, MAX_TEXT_FIELD_BYTES, MemoryContent, REJECTED_APPROACH, ReadAnswer,
    ReadBody, ReadOutcome, ReadRequest, Refusal, expired,
};

use serde_json::Value;

use super::sequences::{
    EXPIRIES, MASK, Rng, SEQUENCES, Sequence, case_json, compare, generate, run,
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
    RelabelsFind,
    RelabelsRead,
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
            inner: ScriptedProvider::memory_only(),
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
        Ok(answer)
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
            Defect::RelabelsFind => {
                (results.iter_mut()).for_each(|result| result.label = Some(Label::Outdated))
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
        self.call(gateway)?;
        let served_by = self.served_by(gateway, &sent.request.handle);
        let mut answer = self.inner.read(&served_by, sent)?;
        if self.store_lost && answer.body == ReadBody::Answered(ReadOutcome::Unavailable) {
            self.lost.insert(gateway.to_owned());
        }
        if self.defect == Defect::RelabelsRead
            && let ReadBody::Answered(ReadOutcome::Content { provenance, .. }) = &mut answer.body
        {
            provenance.label = Some(Label::Outdated);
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

/// Each entry of the mask holds each kind of step it names and no other entry does, and a put at the text bound
/// holds none, so that the runner refuses a masked step and lets the steps up to the bounds through.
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
            .filter(|&entry| (MASK[entry].holds)(step))
            .collect::<Vec<_>>()
    };
    for (step, entry) in &masked {
        assert_eq!(holding(step), [*entry], "{step:?}");
    }
    let admitted = [
        Step::Put(PutStatement {
            summary: "x".repeat(MAX_TEXT_FIELD_BYTES),
            ..put.clone()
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
    /// scan bound reads.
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
/// state fails here.
#[test]
fn the_scripted_provider_answers_every_sequence_alike_and_reaches_each_state_the_lane_compares() {
    let mut reached = [false; STATES.len()];
    for seed in 0..SEQUENCES {
        let mut inert = Planted::new(Defect::Inert);
        let answers = compare(seed, &mut ScriptedProvider::memory_only(), &mut inert)
            .unwrap_or_else(|difference| panic!("{difference}"));
        assert!(
            inert.started.is_empty(),
            "sequence {seed} left {:?} open",
            inert.started
        );
        let sequence = generate(seed);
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
        Defect::ChangedOneHop | Defect::StaleContent | Defect::ExpiredReadsMissing => {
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
        Defect::RelabelsFind => matches!(step, Step::Find(_)),
        Defect::RelabelsRead => matches!(step, Step::Read(_)),
        Defect::Inert => false,
    }
}

/// For each planted defect some seed of the lane differs between the scripted provider and its planted copy, in the
/// answers and at a call the defect's change reaches. The failure names its seed and its step, holds both answers and
/// prints the sequence as the steps of a case file, each of which with its expectation put back is the generated
/// step, and the seed fails again at the same step on a second run.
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
        assert_eq!(difference.what, "the answers", "{defect:?}: {difference}");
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
        let case = case_json(seed, &difference.sequence);
        let printed = serde_json::to_string_pretty(&case).expect("a case encodes");
        assert!(
            shown.contains(&format!("sequence {seed} differs at step {step}"))
                && shown.ends_with(&printed),
            "{defect:?}: {shown}"
        );
        let printed_steps = case["steps"].as_array().expect("the case's steps");
        assert_eq!(printed_steps.len(), generated.len(), "{defect:?}");
        for (printed_step, generated_step) in printed_steps.iter().zip(generated) {
            let whole = serde_json::to_value(generated_step).expect("a step encodes");
            let mut restored = printed_step.clone();
            if let Some((kind, call)) = whole.as_object().and_then(|step| step.iter().next())
                && let Some(expect) = call.get("expect")
            {
                restored[kind]["expect"] = expect.clone();
            }
            let restored = serde_json::from_value::<Step>(restored).ok();
            assert_eq!(restored.as_ref(), Some(generated_step), "{defect:?}");
        }
    }
    assert!(
        unseen.is_empty(),
        "the lane's {SEQUENCES} sequences do not see {unseen:?}"
    );
}

/// The lane treats Find result labels and Read content labels as part of the answer.
#[test]
fn the_lane_compares_the_label_of_a_find_result_and_of_a_read_s_content() {
    for defect in [Defect::RelabelsFind, Defect::RelabelsRead] {
        let difference = (0..SEQUENCES)
            .find_map(|seed| {
                compare(
                    seed,
                    &mut ScriptedProvider::memory_only(),
                    &mut Planted::new(defect),
                )
                .err()
            })
            .unwrap_or_else(|| panic!("the lane's sequences do not see {defect:?}"));
        let step = &difference.sequence.steps[difference.step.expect("a step differs")];
        assert!(
            difference.what == "the answers" && shows_at(defect, step),
            "{defect:?}: {difference}"
        );
    }
}

#[test]
#[should_panic(expected = "which the lane does not draw")]
fn the_runner_refuses_a_masked_step() {
    let mut steps = generate(0).steps;
    steps.insert(
        1,
        Step::Hide(HideStatement {
            memory: "k1".into(),
        }),
    );
    let sequence = Sequence {
        scan_bound: None,
        steps,
    };
    let memory_only = ScriptedProvider::memory_only;
    drop(run(0, sequence, &mut memory_only(), &mut memory_only()));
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
    };
    let memory_only = ScriptedProvider::memory_only;
    let difference =
        run(0, sequence, &mut memory_only(), &mut memory_only()).expect_err("a put fails");
    assert_eq!(
        (difference.step, difference.what),
        (Some(put + 1), "a provider's error")
    );
}
