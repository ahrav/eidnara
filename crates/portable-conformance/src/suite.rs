//! The suite: it runs checked cases against a provider and reports each as passed, failed or not served.
//!
//! Every call carries a fresh request id, and the suite expects that id on the answer. The suite sends each
//! call once and repeats none on its own.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use portable_contract::{
    BindBody, BindRequest, BindingScope, CONTRACT_VERSION, Capability, FindBody, FindRequest,
    FindResult, MAX_DIRECTORY_BYTES, MAX_LIST_ENTRIES, MemoryContent, ReadBody, ReadOutcome,
    ReadRequest, Refusal, Scope, choose_version,
};
use serde::Serialize;

use crate::case::{
    BindCall, BindExpect, Case, CaseError, FindCall, FindExpect, KeyRef, Needed, ReadCall,
    ReadExpect, ReadWord, Step, load_cases,
};
use crate::provider::{Memory, Provider, ProviderError, Sent, Statement, Stored};

/// The handle the suite sends on a gateway that holds no binding. No provider issues it.
pub const NO_BINDING: &str = "conformance-no-binding";

/// The key the suite sends for a key no provider wrote. No provider issues it.
pub const UNWRITTEN_KEY: &str = "conformance-unwritten";

/// A run's report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub contract_version: u32,
    /// The build identity the provider supplied.
    pub build: String,
    /// The revision of the host the run served, as the caller passed it in.
    pub host_revision: String,
    pub cases: Vec<CaseReport>,
    /// Every case that was not served, with the capability the provider's Bind answer did not list.
    pub not_served: Vec<NotServed>,
    /// The cases that were not served although another Bind answer of the run listed their capability. Any of
    /// them fails the run.
    pub listed_but_not_served: Vec<NotServed>,
    /// Whether no case failed and every case of a listed capability ran.
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CaseReport {
    pub name: String,
    #[serde(flatten)]
    pub result: CaseResult,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum CaseResult {
    Pass,
    /// The step that failed, or none where the case failed its check or the store could not be opened, and why.
    Fail {
        step: Option<usize>,
        reason: String,
    },
    NotServed {
        capability: Needed,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotServed {
    pub case: String,
    pub capability: Needed,
}

/// Reads and checks every case file of `dir`, then runs them all; a refused file stops the suite before any
/// call.
#[must_use = "the report says whether the run passed"]
pub fn run_dir(
    provider: &mut dyn Provider,
    dir: &Path,
    host_revision: &str,
) -> Result<Report, CaseError> {
    let cases = load_cases(dir)?;
    Ok(run(provider, &cases, host_revision))
}

/// Runs cases in their order, each on a store of its own. A case that `Case::check` refuses fails before any call
/// of its own. The report lists the cases by position, so two cases of one name both stand in it; `load_cases`
/// refuses such a pair.
#[must_use = "the report says whether the run passed"]
pub fn run(provider: &mut dyn Provider, cases: &[Case], host_revision: &str) -> Report {
    let mut run = Run {
        provider,
        sent: 0,
        listed: HashSet::new(),
    };
    let cases: Vec<CaseReport> = cases
        .iter()
        .enumerate()
        .map(|(number, case)| CaseReport {
            name: case.name.clone(),
            result: run.case(number, case),
        })
        .collect();
    let not_served: Vec<NotServed> = cases
        .iter()
        .filter_map(|report| match &report.result {
            CaseResult::NotServed { capability } => Some(NotServed {
                case: report.name.clone(),
                capability: capability.clone(),
            }),
            _ => None,
        })
        .collect();
    let listed_but_not_served: Vec<NotServed> = not_served
        .iter()
        .filter(|case| run.listed.contains(&case.capability))
        .cloned()
        .collect();
    let passed = listed_but_not_served.is_empty()
        && cases.iter().any(|case| case.result == CaseResult::Pass)
        && !cases
            .iter()
            .any(|case| matches!(case.result, CaseResult::Fail { .. }));
    Report {
        contract_version: CONTRACT_VERSION,
        build: run.provider.build_identity(),
        host_revision: host_revision.to_owned(),
        cases,
        not_served,
        listed_but_not_served,
        passed,
    }
}

struct Run<'p> {
    provider: &'p mut dyn Provider,
    /// Request ids sent so far in the run.
    sent: u64,
    /// Every capability an accepted Bind answer of the run listed.
    listed: HashSet<Needed>,
}

/// What one case has learned so far: its names' values, the pairs the provider stored and the answers it
/// named.
struct CaseState<'c> {
    case: &'c Case,
    number: usize,
    root: String,
    workspaces: HashMap<String, BindTarget>,
    memories: HashMap<String, Remembered>,
    handles: HashMap<String, String>,
    finds: HashMap<String, FindBody>,
    reads: HashMap<String, ReadBody>,
    /// Whether an accepted Bind answer has classed the case as served.
    served: bool,
}

struct BindTarget {
    id: String,
    directory: Option<String>,
    existing_project: bool,
}

struct Remembered {
    memory: Memory,
    /// The pair of each put and correction, in order.
    pairs: Vec<Stored>,
}

impl Remembered {
    fn latest(&self) -> &Stored {
        self.pairs.last().expect("a put stores a pair")
    }
}

fn failed(error: ProviderError) -> String {
    format!("the provider failed: {error}")
}

fn echoed(sent: &str, answered: Option<&str>) -> Result<(), String> {
    if answered == Some(sent) {
        Ok(())
    } else {
        Err(format!(
            "the answer's request id is {answered:?}, not {sent:?}"
        ))
    }
}

impl Run<'_> {
    fn case(&mut self, number: usize, case: &Case) -> CaseResult {
        let opened = case.check().and_then(|()| {
            let opened = self.provider.open(case.scan_bound).map_err(failed)?;
            if opened.root.starts_with('/') && opened.root.len() <= MAX_DIRECTORY_BYTES - 256 {
                Ok(opened.root)
            } else {
                Err("the provider's root is not an absolute path of at most 3,840 bytes".to_owned())
            }
        });
        let root = match opened {
            Ok(root) => root,
            Err(reason) => return CaseResult::Fail { step: None, reason },
        };
        let mut state = CaseState {
            case,
            number,
            root,
            workspaces: HashMap::new(),
            memories: HashMap::new(),
            handles: HashMap::new(),
            finds: HashMap::new(),
            reads: HashMap::new(),
            served: false,
        };
        for (index, step) in case.steps.iter().enumerate() {
            match self.step(&mut state, step) {
                Ok(None) => {}
                Ok(Some(capability)) => return CaseResult::NotServed { capability },
                Err(reason) => {
                    return CaseResult::Fail {
                        step: Some(index),
                        reason,
                    };
                }
            }
        }
        CaseResult::Pass
    }

    fn request_id(&mut self) -> String {
        self.sent += 1;
        format!("conformance-{}", self.sent)
    }

    /// Runs one step; `Some` names the capability that leaves the case not served.
    fn step(&mut self, state: &mut CaseState, step: &Step) -> Result<Option<Needed>, String> {
        match step {
            Step::Workspace(statement) => {
                let target = BindTarget {
                    id: format!("case-{}-{}", state.number, statement.name),
                    directory: statement
                        .directory
                        .as_ref()
                        .map(|name| format!("{}/{name}", state.root.trim_end_matches('/'))),
                    existing_project: statement.existing_project,
                };
                self.provider
                    .seed(&Statement::Workspace {
                        workspace: target.id.clone(),
                        directory: target.directory.clone(),
                        existing_project: target.existing_project,
                        resolves: !statement.unresolved,
                    })
                    .map_err(failed)?;
                state.workspaces.insert(statement.name.clone(), target);
            }
            Step::Put(put) => {
                let content = MemoryContent {
                    category: put.category.clone(),
                    summary: put.summary.clone(),
                    rationale: put.rationale.clone(),
                };
                let memory = Memory {
                    content,
                    writer: put.writer.clone(),
                    lineage: put.lineage.clone(),
                };
                let workspace = state.workspaces[&put.workspace].id.clone();
                let statement = Statement::Put {
                    workspace,
                    memory: memory.clone(),
                };
                let pairs = vec![self.stored(&statement)?];
                let remembered = Remembered { memory, pairs };
                state.memories.insert(put.memory.clone(), remembered);
            }
            Step::Correct(correct) => {
                let memory = state.memories.get_mut(&correct.memory).expect("checked");
                let Stored { key, revision } = memory.latest().clone();
                let statement = Statement::Correct {
                    key,
                    revision,
                    summary: correct.summary.clone(),
                    rationale: correct.rationale.clone(),
                };
                memory.pairs.push(self.stored(&statement)?);
                let content = &mut memory.memory.content;
                content.summary.clone_from(&correct.summary);
                content.rationale.clone_from(&correct.rationale);
            }
            Step::Retire(retire) => {
                let Stored { key, revision } = state.memories[&retire.memory].latest().clone();
                self.provider
                    .seed(&Statement::Retire { key, revision })
                    .map_err(failed)?;
            }
            Step::Store(store) => self.provider.set_store(store).map_err(failed)?,
            Step::Bind(bind) => return self.bind(state, bind),
            Step::Find(find) => self.find(state, find)?,
            Step::Read(read) => self.read(state, read)?,
            Step::Close(close) => {
                self.provider.close(&close.gateway).map_err(failed)?;
                state.handles.remove(&close.gateway);
            }
        }
        Ok(None)
    }

    fn stored(&mut self, statement: &Statement) -> Result<Stored, String> {
        self.provider
            .seed(statement)
            .map_err(failed)?
            .ok_or_else(|| "the provider stored the memory under no key and revision".to_owned())
    }
}

impl Run<'_> {
    fn bind(&mut self, state: &mut CaseState, bind: &BindCall) -> Result<Option<Needed>, String> {
        let target = &state.workspaces[&bind.workspace];
        let request = BindRequest {
            request_id: self.request_id(),
            versions: bind.versions.clone(),
            workspace: target.id.clone(),
            principal: bind.principal.clone(),
            host_session: bind.host_session.clone(),
            sources: bind.sources.clone(),
            operations: bind.operations.clone(),
            directory: target.directory.clone(),
            existing_project: target.existing_project.then_some(true),
        };
        let sent = Sent {
            request,
            extra: bind.extra.clone(),
        };
        let answer = self.provider.bind(&bind.gateway, &sent).map_err(failed)?;
        let request = sent.request;
        echoed(&request.request_id, answer.request_id.as_deref())?;
        match (&bind.expect, answer.body) {
            (
                BindExpect::Bound { version },
                BindBody::Bound {
                    version: bound,
                    handle,
                    capabilities,
                    scope,
                },
            ) => {
                if !request.versions.contains(&bound)
                    || version.is_some_and(|version| version != bound)
                {
                    return Err(format!("the binding's version is {bound}"));
                }
                let named = BindingScope {
                    workspace: request.workspace,
                    principal: request.principal,
                };
                if scope != named {
                    return Err("the binding's scope is not the one Bind named".into());
                }
                state.handles.insert(bind.gateway.clone(), handle);
                let listed = listed(&capabilities);
                self.listed.extend(listed.iter().cloned());
                if !state.served {
                    state.served = true;
                    if let Some(needed) = &state.case.capability
                        && !listed.contains(needed)
                    {
                        return Ok(Some(needed.clone()));
                    }
                }
                Ok(None)
            }
            (BindExpect::Refused(expected), BindBody::Refused { refusal, versions })
                if *expected == refusal =>
            {
                let unsupported = refusal == Refusal::UnsupportedVersion;
                let fits = match &versions {
                    Some(served) => {
                        unsupported
                            && (1..=MAX_LIST_ENTRIES).contains(&served.len())
                            && choose_version(&request.versions, served).is_none()
                    }
                    None => !unsupported,
                };
                if !fits {
                    return Err("served versions come with unsupported_version alone".into());
                }
                Ok(None)
            }
            (expected, BindBody::Bound { .. }) => {
                Err(format!("expected {expected:?}, it is bound"))
            }
            (expected, BindBody::Refused { refusal, .. }) => {
                Err(format!("expected {expected:?}, it is {refusal:?}"))
            }
        }
    }
}

/// Each source and operation a Bind answer's capabilities list.
fn listed(capabilities: &[Capability]) -> HashSet<Needed> {
    capabilities
        .iter()
        .flat_map(|capability| {
            capability.operations.iter().map(|&operation| Needed {
                source: capability.source.clone(),
                operation,
            })
        })
        .collect()
}

impl CaseState<'_> {
    fn handle(&self, gateway: &str) -> String {
        self.handles
            .get(gateway)
            .map_or_else(|| NO_BINDING.to_owned(), Clone::clone)
    }

    /// The rank of the memory's latest pair among the results.
    fn rank(&self, results: &[FindResult], memory: &str) -> Option<usize> {
        let latest = self.memories[memory].latest();
        results
            .iter()
            .position(|result| result.key == latest.key && result.revision == latest.revision)
    }
}

impl Run<'_> {
    fn find(&mut self, state: &mut CaseState, find: &FindCall) -> Result<(), String> {
        let request = FindRequest {
            request_id: self.request_id(),
            handle: state.handle(find.handle_of.as_ref().unwrap_or(&find.gateway)),
            query: find.query.clone(),
            sources: find.sources.clone(),
            limit: find.limit,
            deadline_ms: find.deadline_ms,
            candidates: find.candidates.clone(),
        };
        let sent = Sent {
            request,
            extra: find.extra.clone(),
        };
        let answer = self.provider.find(&find.gateway, &sent).map_err(failed)?;
        echoed(&sent.request.request_id, answer.request_id.as_deref())?;
        found(state, &sent.request, &find.expect, &answer.body)?;
        if let Some(earlier) = &find.expect.equal_to
            && state.finds[earlier] != answer.body
        {
            return Err(format!("the answer differs from the answer of {earlier:?}"));
        }
        if let Some(name) = &find.name {
            state.finds.insert(name.clone(), answer.body);
        }
        Ok(())
    }
}

/// Checks a Find's answer against what the case expects of its refusal, results and sources.
fn found(
    state: &CaseState,
    request: &FindRequest,
    expect: &FindExpect,
    body: &FindBody,
) -> Result<(), String> {
    let (results, sources) = match (expect.refused, body) {
        (Some(expected), FindBody::Refused { refusal }) if expected == *refusal => return Ok(()),
        (None, FindBody::Found { results, sources }) => (results, sources),
        (None, FindBody::Refused { .. }) if !expect.expects_results() => return Ok(()),
        (_, FindBody::Refused { refusal }) => {
            return Err(format!("the answer refuses with {refusal:?}"));
        }
        (Some(expected), FindBody::Found { .. }) => {
            return Err(format!(
                "expected the refusal {expected:?}, the answer holds results"
            ));
        }
    };
    let foreign = results
        .iter()
        .any(|result| !request.sources.contains(&result.source));
    if results.len() > request.limit as usize || foreign {
        return Err("the results pass the limit or name a source the Find did not ask for".into());
    }
    if let Some(count) = expect.count
        && results.len() != count
    {
        return Err(format!(
            "the answer holds {} results, not {count}",
            results.len()
        ));
    }
    if let Some(memory) = expect
        .includes
        .iter()
        .find(|memory| state.rank(results, memory).is_none())
    {
        return Err(format!(
            "{memory:?} is not found under its current key and revision"
        ));
    }
    let ever_stored = |memory: &str| {
        let pairs = &state.memories[memory].pairs;
        results
            .iter()
            .any(|result| pairs.iter().any(|pair| pair.key == result.key))
    };
    if let Some(memory) = expect.excludes.iter().find(|memory| ever_stored(memory)) {
        return Err(format!("{memory:?} is found"));
    }
    for (first, second) in &expect.before {
        match (state.rank(results, first), state.rank(results, second)) {
            (Some(ahead), Some(behind)) if ahead < behind => {}
            _ => return Err(format!("{first:?} does not rank ahead of {second:?}")),
        }
    }
    if let Some(expected) = &expect.sources
        && sources != expected
    {
        return Err(format!("the reports are {sources:?}, not {expected:?}"));
    }
    Ok(())
}

impl Run<'_> {
    fn read(&mut self, state: &mut CaseState, read: &ReadCall) -> Result<(), String> {
        let (key, revision) = match &read.key {
            KeyRef::First(memory) => {
                let first = &state.memories[memory].pairs[0];
                (first.key.clone(), first.revision)
            }
            KeyRef::Latest(memory) => {
                let latest = state.memories[memory].latest();
                (latest.key.clone(), latest.revision)
            }
            KeyRef::Unwritten => (UNWRITTEN_KEY.to_owned(), 0),
        };
        let request = ReadRequest {
            request_id: self.request_id(),
            handle: state.handle(read.handle_of.as_ref().unwrap_or(&read.gateway)),
            source: read.source.clone(),
            key,
            revision,
            deadline_ms: read.deadline_ms,
        };
        let sent = Sent {
            request,
            extra: read.extra.clone(),
        };
        let answer = self.provider.read(&read.gateway, &sent).map_err(failed)?;
        echoed(&sent.request.request_id, answer.request_id.as_deref())?;
        let expect = &read.expect;
        if !read_met(state, expect, &answer.body) {
            return Err(format!("the answer does not meet {expect:?}"));
        }
        if let Some(earlier) = &expect.equal_to
            && state.reads[earlier] != answer.body
        {
            return Err(format!("the answer differs from the answer of {earlier:?}"));
        }
        if let Some(name) = &read.name {
            state.reads.insert(name.clone(), answer.body);
        }
        Ok(())
    }
}

/// Whether a Read's answer meets what the case expects of its refusal and its outcome.
fn read_met(state: &CaseState, expect: &ReadExpect, body: &ReadBody) -> bool {
    let memory = expect.memory.as_ref().map(|memory| &state.memories[memory]);
    let (outcome, word) = match (body, expect.refused, expect.outcome) {
        (ReadBody::Refused { refusal }, Some(expected), _) => return *refusal == expected,
        (_, None, None) => return true,
        (ReadBody::Answered(outcome), None, Some(word)) => (outcome, word),
        _ => return false,
    };
    match (outcome, word, memory) {
        (
            ReadOutcome::Content {
                revision,
                content,
                provenance,
            },
            ReadWord::Content,
            Some(remembered),
        ) => {
            let memory = &remembered.memory;
            *revision == remembered.latest().revision
                && *content == memory.content
                && provenance.source_kind == memory.writer
                && provenance.lineage == memory.lineage
                && provenance.scope == Scope::Workspace
        }
        (ReadOutcome::Changed { key, revision }, ReadWord::Changed, Some(memory)) => {
            *key == memory.latest().key && *revision == memory.latest().revision
        }
        (ReadOutcome::Missing, ReadWord::Missing, None)
        | (ReadOutcome::Denied, ReadWord::Denied, None)
        | (ReadOutcome::Unavailable, ReadWord::Unavailable, None) => true,
        _ => false,
    }
}
