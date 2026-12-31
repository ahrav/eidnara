//! The suite: it runs checked cases against a provider and reports each as passed, failed or not served.
//!
//! Each call uses a fresh request id. The answer's id must match the id the contract decoder reads from the sent
//! line: the sent id, or none for a line refused unread. The suite sends each call once and waits for its
//! answer. The provider bounds that wait: Find, Read, `write` and `capture` by the request's deadline plus the client's grace,
//! to which `ThroughProgram` adds its program's own time of 2 s, and each other call by a provider-set timeout. Behind an answer its gateway may end behind, a provider over a process
//! first waits a bound of its own for that gateway's exit, ahead of the next call's wait.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use portable_contract::{
    Attribution, BindBody, BindRequest, BindingScope, CONTRACT_VERSION, CONTRACT_VERSION_2,
    Capability, CaptureBody, CaptureOutcome, Coverage, EndBody, EndOutcome, EndRequest, FindBody,
    FindRequest, FindResult, Freshness, HANDLE_BYTES, HOST_RECORDS_SOURCE, HOST_REFERENCES_SOURCE,
    KEY_BYTES, LeasedWork, MAX_LINEAGE_BYTES, MAX_LIST_ENTRIES, MAX_REVISION,
    MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES, MAX_WORK_OUTPUT_BYTES, Malformed, MemoryContent,
    NAME_BYTES, Operation, PutForm, ReachBody, ReachOutcome, ReachRequest, ReachSource, ReadBody,
    ReadOutcome, ReadRequest, Refusal, ResultForm, Retention, Scope, SourceReport, WriteBody,
    WriteForm, WriteOutcome, WriteRequest, choose_version, decode_answer, decode_request,
};
use serde::Serialize;
use serde_json::Map;

use crate::case::{
    BindCall, BindExpect, CaptureCall, CaptureCallForm, CaptureExpect, Case, CaseError, EndCall,
    EndExpect, FindCall, FindExpect, Grant, HostPair, KeyRef, MEMORY_SOURCE, Needed, ReachCall,
    ReachExpect, ReadCall, ReadWord, Step, WorkspaceStatement, WriteCall, WriteCallForm,
    WriteExpect, WriteStep, holds_alike, load_cases, may_name, named_by_version_2, one_report,
    source_name, takes_form,
};
use crate::provider::{
    Caution, FAR_END_FAILED, MAX_ROOT_BYTES, Memory, PROGRAM_FAILED, Provider, ProviderError, Sent,
    Statement, StoreState, Stored,
};

/// What a build of version 1 alone answers to each request of version 2.
const MALFORMED: Refusal = Refusal::MalformedRequest;

/// The handle the suite sends on a gateway that no Bind has bound. No provider issues it. A closed gateway's calls
/// send the handle the close ended.
pub const NO_BINDING: &str = "conformance-no-binding";

/// Starting with `UNWRITTEN_KEY`, the suite selects a key that no put of the case returned and no `refer` handed in.
pub const UNWRITTEN_KEY: &str = "conformance-unwritten";

/// How the summary of a statement opens that a provider stored as the user's own.
pub(crate) const USER_STATED: &str = "User stated:";

/// The `result` of a step that names no piece, whose `work_id` no provider gives out.
pub(crate) fn unleased() -> ResultForm {
    ResultForm {
        work_id: "conformance-no-lease".into(),
        output: "conformance-no-output".into(),
    }
}

/// The request ids of a run are this prefix and the count of the requests it has sent, so the shortest is 13 bytes.
pub(crate) const REQUEST_IDS: &str = "conformance-";

/// A run's report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[must_use = "a report does not mean that the run passed; read `passed`"]
pub struct Report {
    /// The version of the contract that the release states, whatever versions the run bound.
    pub contract_version: u32,
    /// The versions of the Bind answers that the run accepted, each once, in rising order, also of a case that failed at a
    /// later step. A case that lacks a capability adds the version of its Bind. Empty where the run accepted none.
    pub bound_versions: BTreeSet<u32>,
    /// The build identity the provider supplied.
    pub build: String,
    /// The revision of the host the run served, as the caller passed it in.
    pub host_revision: String,
    pub cases: Vec<CaseReport>,
    /// Every case that was not served, with the first capability it lacks: the one it names, then, by its first step that
    /// needs one of these, an operation on `memory` that a Bind expects under `unsupported`, Find on `CAUTIONED_SOURCE`
    /// where it states a caution or hides a memory, `write` on its source or `capture` on `memory` where a binding allows one
    /// and Read on `memory` where a Find states `user_stated`, else the first that its Finds and then its Reads need. The case may
    /// lack others, and `listed_but_not_served` weighs each. A case that failed at a step is listed with a version where the run's
    /// answers show that the build serves none of the versions of which the case needs one, also where it serves another
    /// that the case needs.
    pub not_served: Vec<NotServed>,
    /// The cases that were not served although a Bind answer of the run, of the version that the case's own Bind answer
    /// is of, lists a capability which that answer lacked. Any of them fails the run.
    pub listed_but_not_served: Vec<NotServed>,
    /// The run passes exactly when at least one case passes, no case fails and `listed_but_not_served` is empty.
    pub passed: bool,
    /// The places of the build's answers that this crate's decoding does not keep and the provider passed over, each by its
    /// path in the line, as `results[0].more`: the first of each line, each place once, in the order of its first sighting.
    /// A place is a member or a word of a later build, a member beside such a word that its fallback does not carry, or a
    /// fault of the build, such as a `handle` beside a `refusal`. Empty under the strict reading of `BuildProvider`, its
    /// default.
    pub passed_over: Vec<String>,
    /// Outside seat h427, a prototype: the rules that the answers of two cases broke between them, under `run_asking`
    /// alone, each with both cases. Any of them fails the run. Absent from the report's JSON where it is empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub across_cases: Vec<AcrossCases>,
}

/// A rule that holds between the answers of two cases of a run, and the two cases whose answers broke it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AcrossCases {
    /// The case whose answer the run held first.
    pub first: String,
    /// The case whose answer is not as the first's.
    pub later: String,
    pub rule: String,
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
    /// `Fail` records the reason for failure and the failing step's zero-based index in `steps`. The index is
    /// `None` when `Case::check` refuses the case or the store could not be opened.
    Fail {
        step: Option<usize>,
        reason: String,
    },
    NotServed {
        capability: Lacked,
    },
}

/// What a case that was not served lacked: a capability that its first accepted Bind answer did not list, or a version of the
/// contract. The version is the lowest of the first set, in the order of the case's steps, of which the case needs one
/// and the run's answers show none served.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Lacked {
    Capability(Needed),
    Version { version: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotServed {
    pub case: String,
    pub capability: Lacked,
}

/// Reads and checks every case file of `dir` as [`load_cases`] does, then runs them all; a refused file or directory
/// stops the suite before any call.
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
/// refuses such a pair. An empty run fails.
pub fn run(provider: &mut dyn Provider, cases: &[Case], host_revision: &str) -> Report {
    report(provider, cases, host_revision, Case::needs, false)
}

/// Outside seat h427, a prototype beside [`run`]: runs the cases as `run` does and, where a failed case needs a version
/// of the contract of which no answer of the run has told, asks the build once which versions it serves, behind the
/// last case. A case's verdict then does not hang on the cases that ran beside it. The request is one Bind on a store
/// and a gateway of its own that offers a version no build serves; a run in which no failed case needs to know sends
/// nothing more than `run` does.
pub fn run_asking(provider: &mut dyn Provider, cases: &[Case], host_revision: &str) -> Report {
    report(provider, cases, host_revision, Case::needs, true)
}

/// Runs cases as [`run`] does, with no check of the case: each case needs the capability it names alone, and a case
/// that `Case::check` refuses runs its steps, so a test sees how a provider answers a case the loader refuses.
#[cfg(test)]
pub(crate) fn run_unchecked(
    provider: &mut dyn Provider,
    cases: &[Case],
    host_revision: &str,
) -> Report {
    report(
        provider,
        cases,
        host_revision,
        |case| Ok(case.capability.iter().cloned().collect()),
        false,
    )
}

fn report(
    provider: &mut dyn Provider,
    cases: &[Case],
    host_revision: &str,
    needs: fn(&Case) -> Result<Vec<Needed>, String>,
    asks: bool,
) -> Report {
    let mut run = Run {
        provider,
        sent: 0,
        bound: BTreeSet::new(),
        listed: HashSet::new(),
        lacking: BTreeMap::new(),
        shown: BTreeSet::new(),
        passed_by: BTreeSet::new(),
        versions_listed: false,
        issued_handles: HashMap::new(),
        issued_work: HashMap::from([(unleased().work_id, usize::MAX)]),
        classes: HashMap::new(),
        further: None,
        asks,
        across: Vec::new(),
    };
    let mut reports: Vec<CaseReport> = cases
        .iter()
        .enumerate()
        .map(|(number, case)| CaseReport {
            name: case.name.clone(),
            result: run.case(number, case, needs(case)),
        })
        .collect();
    // Outside seat h427, a prototype behind `run_asking`: where a failed case needs a version of which no answer of the
    // run has told, the run asks the build once, so that the case's verdict does not hang on the cases that ran beside it.
    let untold = |report: &CaseReport, case: &Case| {
        matches!(report.result, CaseResult::Fail { step: Some(_), .. })
            && (case.needed_versions()).is_ok_and(|sets| run.is_untold(&sets))
    };
    if asks
        && reports
            .iter()
            .zip(cases)
            .any(|(report, case)| untold(report, case))
    {
        run.ask_versions(cases.len());
    }
    // Behind the last case, since the answers of any case tell which versions the build serves. A failure ahead of the first
    // step stays: the loader refused the case, or its store did not open, which can be the fault of the case before it.
    for (number, (report, case)) in reports.iter_mut().zip(cases).enumerate() {
        if matches!(report.result, CaseResult::Fail { step: Some(_), .. })
            && let Ok(sets) = case.needed_versions()
            && let Some(version) = run.unserved_version(&sets)
        {
            let capability = Lacked::Version { version };
            report.result = CaseResult::NotServed { capability };
            run.lacking.insert(number, Vec::new());
        }
    }
    let cases = reports;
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
        .zip(run.lacking.values())
        .filter(|(_, lacking)| lacking.iter().any(|needed| run.listed.contains(needed)))
        .map(|(case, _)| case.clone())
        .collect();
    let across_cases: Vec<AcrossCases> = (run.across.iter())
        .map(|(first, later, rule)| AcrossCases {
            first: cases[*first].name.clone(),
            later: cases[*later].name.clone(),
            rule: rule.clone(),
        })
        .collect();
    let passed = listed_but_not_served.is_empty()
        && across_cases.is_empty()
        && cases.iter().any(|case| case.result == CaseResult::Pass)
        && !cases
            .iter()
            .any(|case| matches!(case.result, CaseResult::Fail { .. }));
    Report {
        contract_version: CONTRACT_VERSION,
        bound_versions: run.bound,
        build: run.provider.build_identity(),
        host_revision: host_revision.to_owned(),
        cases,
        not_served,
        listed_but_not_served,
        passed,
        passed_over: run.provider.passed_over(),
        across_cases,
    }
}

struct Run<'p> {
    provider: &'p mut dyn Provider,
    /// Request ids sent so far in the run.
    sent: u64,
    /// Every version an accepted Bind answer of the run bound, also one that listed nothing and so added nothing to
    /// `listed`.
    bound: BTreeSet<u32>,
    /// Every capability a Bind answer of the run listed, also one that a later check of its step refused, with the version it
    /// bound: a build lists the same for every binding of one version.
    listed: HashSet<(u32, Needed)>,
    /// For each case that was not served, by its number in the run, every capability its Bind answer lacked, with its
    /// version, and none where the case lacks a version.
    lacking: BTreeMap<usize, Vec<(u32, Needed)>>,
    /// The versions that a Bind was bound at, of those it offered and also where a later check of its step refused the answer,
    /// or that a refusal listed, and version 2 where the answer to a `reach`, an `end`, a `write` or a `capture` showed it. The
    /// build serves them, whatever another answer told.
    shown: BTreeSet<u32>,
    /// The versions above the bound one that the same Bind offered beside it, which the build then does not serve.
    passed_by: BTreeSet<u32>,
    /// Whether a refusal listed the versions served, so that the build serves no other.
    versions_listed: bool,
    /// Every handle an accepted Bind answer of the run issued, which no later one, of any case, issues again, with the
    /// number of the case that drew it.
    issued_handles: HashMap<String, usize>,
    /// Every `work_id` that a `work` of the run was answered, which no later one, of any case, is answered again, and that
    /// of [`unleased`], each with the number of its case.
    issued_work: HashMap<String, usize>,
    /// The retention class that the run's first capability of a source under version 2 names, or that it names none: a
    /// constant of the build, which every later one names alike. With the number of the case that named it.
    classes: HashMap<String, (Option<Retention>, usize)>,
    /// The operations beside Find and Read that `memory` lists in the run's first bound answer, which each later one of
    /// either version lists alike, with the number of that answer's case.
    further: Option<(HashSet<Operation>, usize)>,
    /// Outside seat h427, a prototype behind `run_asking`: whether a rule that two cases' answers break between them is
    /// the run's finding, which fails the run and names both cases, and no failure of the later case.
    asks: bool,
    /// Those findings, each once: the numbers of the first case and of the later one, and the rule.
    across: Vec<(usize, usize, String)>,
}

/// What one case has learned so far: its names' values, the pairs the provider stored and the answers it
/// named.
struct CaseState {
    number: usize,
    root: String,
    /// The capabilities the case needs, until the first accepted Bind answer classes the case.
    pending: Option<Vec<Needed>>,
    workspaces: HashMap<String, BindTarget>,
    memories: HashMap<String, Remembered>,
    handles: HashMap<String, String>,
    /// What each gateway's binding allows.
    grants: HashMap<String, Grant>,
    /// By version, the source-and-operation pairs, and the sources listed with `candidates`, of the case's first
    /// accepted Bind answer of that version, which every later one of it lists alike.
    listings: BTreeMap<u32, (HashSet<Needed>, HashSet<String>)>,
    /// Whether the store is unavailable, from the store state that says so to a restart.
    unavailable: bool,
    /// The sources a store state has put behind, which depend on the store as `memory` does.
    behind: HashSet<String>,
    /// The versions the build serves, once an `unsupported_version` refusal of the case has listed them.
    served: Option<Vec<u32>>,
    /// Whether the build serves a version, for each that a binding of the case has shown served or not, and version 2
    /// where the answer to a `reach`, an `end`, a `write` or a `capture` has.
    versions: BTreeMap<u32, bool>,
    finds: HashMap<String, FindBody>,
    reads: HashMap<String, ReadBody>,
    /// Each named `write` as it was sent, with its answer.
    writes: HashMap<String, (WriteRequest, WriteBody)>,
    /// Each key of `host_references` that a `write` was `written` under, the newest last, with the names of its gateway's
    /// binding and the revision that stands behind it, `None` behind a `retire`.
    references: Vec<([String; 3], String, Option<u64>)>,
    /// The leased work of each `work` step that named its piece.
    pieces: HashMap<String, LeasedWork>,
    /// The text of each part that an `offer` of the case held, with the names of its gateway's binding, or with three empty
    /// ones where the `offer` was denied, which are no binding's. The parts of one answered `malformed_request` are not kept.
    offered: Vec<([String; 3], String)>,
    /// Each quotation of a `result` that was `taken`, with the workspace whose memory may hold it since.
    quoted: Vec<(String, String)>,
    /// Outside seat h427, a prototype: the further operations of `memory` that the case's first bound answer lists, and
    /// the retention class that its first capability of a source under version 2 names. Under `run_asking` each later
    /// answer of the case is held to them, apart from what the run holds between two cases.
    further: Option<HashSet<Operation>>,
    classes: HashMap<String, Option<Retention>>,
    /// The handles and the work ids that the case's own answers issued, so that one issued twice inside the case is
    /// told from one that another case issued first.
    own_handles: HashSet<String>,
    own_work: HashSet<String>,
}

struct BindTarget {
    id: String,
    directory: Option<String>,
    statement: WorkspaceStatement,
}

struct Remembered {
    memory: Memory,
    /// The case's name of the workspace the memory belongs to: the one its put named, or that of the binding of a `write`.
    home: String,
    /// The key the put returned, which every correction keeps.
    key: String,
    /// The revision the put returned.
    first: u64,
    /// The revision of the latest put or correction.
    latest: u64,
    /// Every revision the put and the corrections returned, which no later correction gives again.
    issued: Vec<u64>,
    /// The revisions whose text, as the put or correction that returned them gave it, passes a field's bound.
    past_bound: HashSet<u64>,
    /// The latest revision when a store state last put a copy of `memory` behind, at which the copy may answer, and its
    /// author.
    copied: Option<(u64, Option<String>)>,
    /// The caution stated of the memory since its latest correction, which every answer that holds it carries.
    caution: Option<Caution>,
    /// Whether a hide, a retirement or an erase named the memory or a delete its workspace, so that every binding reads it
    /// as an unwritten key.
    gone: bool,
    /// Whether the source kind and the lineage are the provider's choice, since a `write` put the memory, and no Read has
    /// answered them yet: the first that does states them for every later one.
    is_unstated: bool,
}

impl Remembered {
    /// Moves the memory to the pair that a correction gave it, by a statement or by a `write`, and to its text.
    fn corrected(&mut self, stored: Stored, content: MemoryContent) -> Result<(), String> {
        let Stored { key, revision } = stored;
        if key != self.key {
            return Err(
                "a correction keeps its key, and the provider gave the memory another".into(),
            );
        }
        if self.issued.contains(&revision) {
            return Err(
                "a correction gives the memory another revision, and the provider kept its own"
                    .into(),
            );
        }
        self.latest = revision;
        self.issued.push(revision);
        self.caution = None;
        self.memory.content = content;
        let held = &self.memory;
        if !within_bounds(&held.content, &held.writer, &held.lineage) {
            self.past_bound.insert(revision);
        }
        Ok(())
    }
}

/// The words of the report for a failure, with its party first: the provider, unless the text opens with another.
pub(crate) fn failed(ProviderError(said): ProviderError) -> String {
    if said.starts_with(PROGRAM_FAILED) || said.starts_with(FAR_END_FAILED) {
        said
    } else {
        format!("the provider failed: {said}")
    }
}

/// Returns the request id the answer must echo, if any, and whether `decode_request` rejects the line.
pub(crate) fn judged(line: &[u8]) -> (Option<String>, bool) {
    match decode_request(line) {
        Ok(request) => (Some(request.request_id().to_owned()), false),
        Err(Malformed { request_id }) => (request_id, true),
    }
}

/// Refuses an answer that holds a word the contract decodes and never sends, such as an unknown scope or gap.
fn encodes(body: &impl Serialize) -> Result<(), String> {
    match serde_json::to_value(body) {
        Ok(_) => Ok(()),
        Err(_) => Err("the answer holds a word the contract never sends".into()),
    }
}

fn echoed(expected: Option<&str>, answered: Option<&str>) -> Result<(), String> {
    if answered == expected {
        Ok(())
    } else {
        Err(format!(
            "the answer's request id is {answered:?}, not {expected:?}"
        ))
    }
}

/// Whether a Find's result is a candidate the request supplied, by its source, key and revision together.
fn supplied(request: &FindRequest, result: &FindResult) -> bool {
    (request.candidates.iter().flatten()).any(|entry| {
        (&entry.source, &entry.key, entry.revision)
            == (&result.source, &result.key, result.revision)
    })
}

/// The revision [`KeyRef::Ahead`] sends for a memory whose latest revision is `latest` and which has held each of
/// `held`: the first upward from `latest` that it never held, or, where every one up to `MAX_REVISION` is held, the
/// first downward from `MAX_REVISION`. Every runner of a case's steps sends this revision.
///
/// # Panics
///
/// Where `latest` and `held` together hold every revision of the range, which no memory of a case does.
#[must_use]
pub fn ahead_revision(latest: u64, held: &[u64]) -> u64 {
    let unheld = |revision: &u64| *revision != latest && !held.contains(revision);
    let upward = (latest.saturating_add(1)..=MAX_REVISION).find(unheld);
    let revision = upward.or_else(|| (0..=MAX_REVISION).rev().find(unheld));
    revision.expect("a memory holds few revisions")
}

/// Whether each text field, the source kind and the lineage lie within the contract's bounds, past which no provider
/// serves a memory.
fn within_bounds(content: &MemoryContent, source_kind: &str, lineage: &str) -> bool {
    [&content.category, &content.summary, &content.rationale]
        .iter()
        .all(|text| text.len() <= MAX_TEXT_FIELD_BYTES)
        && source_kind.len() <= MAX_SOURCE_KIND_BYTES
        && lineage.len() <= MAX_LINEAGE_BYTES
}

/// The contract's bound that a key and a revision a provider gave leave, by its name.
fn pair_bounds(key: &str, revision: u64) -> Result<(), String> {
    let (fewest, most) = KEY_BYTES;
    if !(fewest..=most).contains(&key.len()) {
        let bytes = key.len();
        Err(format!(
            "a key of {bytes} bytes, outside KEY_BYTES, {fewest} to {most} bytes"
        ))
    } else if revision > MAX_REVISION {
        Err(format!(
            "the revision {revision}, over MAX_REVISION, {MAX_REVISION}"
        ))
    } else {
        Ok(())
    }
}

impl Run<'_> {
    fn case(
        &mut self,
        number: usize,
        case: &Case,
        needs: Result<Vec<Needed>, String>,
    ) -> CaseResult {
        let opened = needs.and_then(|needs| {
            let root = self.provider.open(case.scan_bound).map_err(failed)?.root;
            if !root.starts_with('/') {
                Err("the provider's root is not an absolute path".to_owned())
            } else if root.len() > MAX_ROOT_BYTES {
                Err(format!(
                    "the provider's root is longer than {MAX_ROOT_BYTES} bytes"
                ))
            } else if root.contains('\0') {
                Err("the provider's root holds a NUL byte".to_owned())
            } else {
                Ok((root, needs))
            }
        });
        let (root, needs) = match opened {
            Ok(opened) => opened,
            Err(reason) => return CaseResult::Fail { step: None, reason },
        };
        let mut state = CaseState {
            number,
            root,
            pending: Some(needs),
            workspaces: HashMap::new(),
            memories: HashMap::new(),
            handles: HashMap::new(),
            grants: HashMap::new(),
            listings: BTreeMap::new(),
            unavailable: false,
            behind: HashSet::new(),
            finds: HashMap::new(),
            served: None,
            versions: BTreeMap::new(),
            reads: HashMap::new(),
            writes: HashMap::new(),
            references: Vec::new(),
            pieces: HashMap::new(),
            offered: Vec::new(),
            quoted: Vec::new(),
            further: None,
            classes: HashMap::new(),
            own_handles: HashSet::new(),
            own_work: HashSet::new(),
        };
        for (index, step) in case.steps.iter().enumerate() {
            match self.step(&mut state, step) {
                Ok(None) => {}
                Ok(Some(needed)) => {
                    let capability = Lacked::Capability(needed);
                    return CaseResult::NotServed { capability };
                }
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
        format!("{REQUEST_IDS}{}", self.sent)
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
                    statement: statement.clone(),
                };
                self.provider
                    .seed(&Statement::Workspace {
                        workspace: target.id.clone(),
                        directory: target.directory.clone(),
                        existing_project: statement.existing_project,
                        resolves: !statement.unresolved,
                        has_repository: !statement.without_repository,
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
                    author: put.author.clone(),
                    own: put.own,
                };
                let workspace = state.workspaces[&put.workspace].id.clone();
                let statement = Statement::Put {
                    workspace,
                    memory: memory.clone(),
                };
                let stored = self.stored(&statement)?;
                state.remember(&put.memory, &put.workspace, memory, stored)?;
            }
            Step::Correct(correct) => {
                let memory = state.memories.get_mut(&correct.memory).expect("checked");
                let statement = Statement::Correct {
                    key: memory.key.clone(),
                    revision: memory.latest,
                    summary: correct.summary.clone(),
                    rationale: correct.rationale.clone(),
                };
                let content = MemoryContent {
                    category: memory.memory.content.category.clone(),
                    summary: correct.summary.clone(),
                    rationale: correct.rationale.clone(),
                };
                memory.corrected(self.stored(&statement)?, content)?;
            }
            Step::Retire(retire) => {
                let memory = state.memories.get_mut(&retire.memory).expect("checked");
                let statement = Statement::Retire {
                    key: memory.key.clone(),
                    revision: memory.latest,
                };
                self.provider.seed(&statement).map_err(failed)?;
                memory.gone = true;
            }
            Step::Erase(erase) => {
                let memory = state.memories.get_mut(&erase.memory).expect("checked");
                let statement = Statement::Erase {
                    key: memory.key.clone(),
                    revision: memory.latest,
                };
                self.operated(&statement)?;
                memory.gone = true;
            }
            Step::Delete(delete) => {
                let workspace = state.workspaces[&delete.workspace].id.clone();
                self.operated(&Statement::Delete { workspace })?;
                (state.memories.values_mut())
                    .filter(|memory| memory.home == delete.workspace)
                    .for_each(|memory| memory.gone = true);
                (state.quoted).retain(|(home, _)| *home != delete.workspace);
            }
            Step::Caution(caution) => {
                let memory = state.memories.get_mut(&caution.memory).expect("checked");
                let statement = Statement::Caution {
                    key: memory.key.clone(),
                    revision: memory.latest,
                    caution: caution.caution,
                };
                self.provider.seed(&statement).map_err(failed)?;
                memory.caution = Some(caution.caution);
            }
            Step::Hide(hide) => {
                let memory = state.memories.get_mut(&hide.memory).expect("checked");
                let statement = Statement::Hide {
                    key: memory.key.clone(),
                    revision: memory.latest,
                };
                self.provider.seed(&statement).map_err(failed)?;
                memory.gone = true;
            }
            Step::Store(store) => {
                match store {
                    StoreState::Unavailable => state.unavailable = true,
                    StoreState::Restarted => {
                        state.unavailable = false;
                        (state.grants.values_mut()).for_each(|grant| grant.lost = true);
                    }
                    StoreState::Behind { source } => {
                        state.behind.insert(source.clone());
                        if source == MEMORY_SOURCE {
                            let memories = state.memories.values_mut();
                            memories.for_each(|memory| {
                                memory.copied = Some((memory.latest, memory.memory.author.clone()));
                            });
                        }
                    }
                }
                self.provider.set_store(store).map_err(failed)?;
            }
            Step::Bind(bind) => return self.bind(state, bind),
            Step::Reach(reach) => self.reach(state, reach)?,
            Step::End(end) => self.end(state, end)?,
            Step::Write(write) => self.write(state, write)?,
            Step::Capture(capture) => self.capture(state, capture)?,
            Step::Find(find) => self.find(state, find)?,
            Step::Read(read) => self.read(state, read)?,
            // A call on the gateway sends the closed handle after this, so a close that ends nothing is seen.
            Step::Close(close) => {
                self.provider.close(&close.gateway).map_err(failed)?;
                state.grants.remove(&close.gateway);
            }
        }
        Ok(None)
    }

    /// Sends an erase or a delete, which stores nothing under a pair.
    fn operated(&mut self, act: &Statement) -> Result<(), String> {
        match self.provider.seed(act).map_err(failed)? {
            None => Ok(()),
            Some(_) => Err("the provider stored a memory at an erase or a delete".into()),
        }
    }

    fn stored(&mut self, statement: &Statement) -> Result<Stored, String> {
        let stored = self
            .provider
            .seed(statement)
            .map_err(failed)?
            .ok_or_else(|| "the provider stored the memory under no key and revision".to_owned())?;
        pair_bounds(&stored.key, stored.revision)
            .map_err(|bound| format!("the provider stored the memory under {bound}"))?;
        Ok(stored)
    }
}

/// The operations of a set as `{Capture, Write}`, in the order of their words, so that two runs write one reason.
fn in_one_order(operations: &HashSet<Operation>) -> String {
    let mut words: Vec<String> = (operations.iter())
        .map(|operation| format!("{operation:?}"))
        .collect();
    words.sort();
    format!("{{{}}}", words.join(", "))
}

impl Run<'_> {
    /// A rule that holds between two answers of a run, which the later one broke. It fails the later answer's case. Under
    /// `run_asking` (outside seat h427, a prototype) an answer that breaks it against the answer of another case fails
    /// the run and no case: the report names both cases, and the later case goes on, judged by its own answers.
    fn between(&mut self, first: usize, later: usize, rule: String) -> Result<(), String> {
        if !self.asks || first == later || first == usize::MAX {
            return Err(rule);
        }
        let found = (first, later, rule);
        if !self.across.contains(&found) {
            self.across.push(found);
        }
        Ok(())
    }

    /// Keeps what the answer to a Bind that came to the choice of the version tells of those served, whatever the case
    /// expects of it. A bound answer tells of the higher ones only where its words, its handle and its scope pass the
    /// checks that [`Run::bind`] makes of them behind this one.
    fn hear(&mut self, sent: &BindRequest, body: &BindBody) {
        match body {
            BindBody::Bound {
                version,
                handle,
                scope,
                ..
            } if sent.versions.contains(version) => {
                self.shown.insert(*version);
                let is_whole = encodes(body).is_ok()
                    && (HANDLE_BYTES.0..=HANDLE_BYTES.1).contains(&handle.len())
                    && handle != NO_BINDING
                    && !self.issued_handles.contains_key(handle)
                    && (&scope.workspace, &scope.principal) == (&sent.workspace, &sent.principal);
                (self.passed_by).extend(sent.versions.iter().filter(|v| is_whole && *v > version));
            }
            BindBody::Bound { .. } => {}
            BindBody::Refused { refusal, versions } => {
                self.shown.extend(versions.iter().flatten());
                let list = served_versions(&sent.versions, *refusal, versions.as_deref());
                self.versions_listed |= versions.is_some() && list.is_ok();
            }
        }
    }

    /// An answer other than `malformed_request` shows version 2 served, and `malformed_request` tells nothing. One that a
    /// provider makes up in the place of a gateway that has ended counts too, which can keep a case failed.
    fn saw_version_2(&mut self, is_shown: bool) {
        (self.shown).extend(is_shown.then_some(CONTRACT_VERSION_2));
    }

    /// The lowest version of the first set of which the run saw every version unserved and none served.
    fn unserved_version(&self, sets: &[Vec<u32>]) -> Option<u32> {
        let told = |version: &u32| self.versions_listed || self.passed_by.contains(version);
        let unserved = |version: &u32| told(version) && !self.shown.contains(version);
        let set = sets.iter().find(|set| set.iter().all(unserved))?;
        set.iter().min().copied()
    }

    /// Whether the run's answers leave open that the build serves none of a set: no set is told unserved, and of one set no
    /// version was shown served.
    fn is_untold(&self, sets: &[Vec<u32>]) -> bool {
        let unshown = |set: &&Vec<u32>| !set.iter().any(|version| self.shown.contains(version));
        self.unserved_version(sets).is_none() && sets.iter().any(|set| unshown(&set))
    }

    /// Asks the build which versions it serves: on a store and a gateway of its own, behind the last case, one Bind that
    /// offers one version that no build serves, whose `unsupported_version` refusal lists the served ones. Only that
    /// refusal is heard, under the request id the suite sent and with a list that passes the checks the suite makes of
    /// one. Any other answer, or a provider that fails, tells nothing, and the failed cases stay failed.
    fn ask_versions(&mut self, number: usize) {
        if self.provider.open(None).is_err() {
            return;
        }
        let workspace = format!("case-{number}-versions");
        let stated = Statement::Workspace {
            workspace: workspace.clone(),
            directory: None,
            existing_project: false,
            resolves: true,
            has_repository: true,
        };
        if self.provider.seed(&stated).is_err() {
            return;
        }
        let request = BindRequest {
            request_id: self.request_id(),
            versions: vec![u32::MAX],
            workspace,
            principal: "conformance".into(),
            host_session: "conformance".into(),
            sources: vec![MEMORY_SOURCE.into()],
            operations: vec!["find".into(), "read".into()],
            directory: None,
            existing_project: false,
        };
        let sent = Sent {
            request,
            extra: Map::new(),
        };
        let Ok(answer) = self.provider.bind("versions", &sent) else {
            return;
        };
        let (id, _) = judged(&sent.line());
        let unsupported = Refusal::UnsupportedVersion;
        let is_checked = matches!(
            &answer.body,
            BindBody::Refused { refusal, versions: Some(served) } if *refusal == unsupported
                && served_versions(&sent.request.versions, unsupported, Some(served.as_slice())).is_ok()
        );
        if is_checked
            && echoed(id.as_deref(), answer.request_id.as_deref()).is_ok()
            && encodes(&answer.body).is_ok()
        {
            self.hear(&sent.request, &answer.body);
        }
    }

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
            existing_project: target.statement.existing_project,
        };
        let sent = Sent {
            request,
            extra: bind.extra.clone(),
        };
        let answer = self.provider.bind(&bind.gateway, &sent).map_err(failed)?;
        let (id, malformed) = judged(&sent.line());
        echoed(id.as_deref(), answer.request_id.as_deref())?;
        if !malformed && !state.grants.contains_key(&bind.gateway) {
            self.hear(&sent.request, &answer.body);
        }
        encodes(&answer.body)?;
        let request = sent.request;
        match (&bind.expect, answer.body) {
            (
                BindExpect::Bound {
                    version,
                    retention,
                    unsupported: stated,
                },
                BindBody::Bound {
                    version: bound,
                    handle,
                    capabilities,
                    unsupported,
                    scope,
                },
            ) => {
                if !request.versions.contains(&bound) {
                    return Err(format!(
                        "the binding's version {bound} is none of the request's"
                    ));
                }
                let highest =
                    |served: &Vec<u32>| choose_version(&request.versions, served) == Some(bound);
                if !state.served.as_ref().is_none_or(highest) {
                    let served = state.served.as_deref().unwrap_or_default();
                    return Err(format!(
                        "the binding's version {bound} is not the highest of the request's among {served:?}, which a refusal of the case listed as served"
                    ));
                }
                if version.is_some_and(|version| version != bound) {
                    return Err(format!(
                        "the binding's version {bound} is not the expected one"
                    ));
                }
                for &offered in request.versions.iter().filter(|&&offered| offered >= bound) {
                    state.shows_version(offered, offered == bound)?;
                }
                let (fewest, most) = HANDLE_BYTES;
                if !(fewest..=most).contains(&handle.len()) {
                    let bytes = handle.len();
                    return Err(format!(
                        "the binding's handle holds {bytes} bytes, outside HANDLE_BYTES, {fewest} to {most}"
                    ));
                }
                if handle == NO_BINDING {
                    return Err(
                        "the binding's handle is the one the suite sends where no Bind bound"
                            .into(),
                    );
                }
                let earlier = self.issued_handles.get(&handle).copied();
                self.issued_handles
                    .entry(handle.clone())
                    .or_insert(state.number);
                // A handle that the case itself drew before is the case's own break, whichever case drew it first.
                let again = !state.own_handles.insert(handle.clone());
                if let Some(first) = earlier {
                    let rule = "the binding's handle is one an earlier Bind of the run issued";
                    let first = if again { state.number } else { first };
                    self.between(first, state.number, rule.into())?;
                }
                let (fewest, most) = NAME_BYTES;
                let names = [&scope.workspace, &scope.principal];
                if names
                    .iter()
                    .any(|name| !(fewest..=most).contains(&name.len()))
                {
                    return Err(format!(
                        "the binding's scope holds a name outside NAME_BYTES, {fewest} to {most} bytes"
                    ));
                }
                let named = BindingScope {
                    workspace: request.workspace,
                    principal: request.principal,
                };
                if scope != named {
                    return Err("the binding's scope is not the one Bind named".into());
                }
                if capabilities
                    .iter()
                    .any(|capability| !source_name(&capability.source))
                {
                    return Err("the binding lists a capability of no source name".into());
                }
                let fits = |c: &Capability| match c.source.as_str() {
                    HOST_RECORDS_SOURCE => c.candidates && c.operations == [Operation::Find],
                    HOST_REFERENCES_SOURCE => {
                        use Operation::{Find, Write};
                        !c.candidates && matches!(c.operations[..], [Find, Write] | [Write, Find])
                    }
                    source => named_by_version_2(source),
                };
                if bound == CONTRACT_VERSION_2 && !capabilities.iter().all(fits) {
                    return Err("a binding of version 2 lists a name that is an alias of the host's, `host_records` without candidates or with more than Find, or `host_references` with candidates or with other operations than Find and `write`".into());
                }
                let offered = listed(&capabilities);
                for Capability {
                    source, retention, ..
                } in &capabilities
                {
                    if !may_name(source, *retention, bound == CONTRACT_VERSION_2) {
                        return Err(format!(
                            "the capability of {source:?} with the retention class {retention:?} is none that the contract gives under version {bound}"
                        ));
                    }
                    if bound == CONTRACT_VERSION_2 {
                        // Under `run_asking` the case's own bindings are held to each other first, so that a case
                        // whose bindings disagree fails by itself, whichever case drew the run's first.
                        let own = *(state.classes.entry(source.clone())).or_insert(*retention);
                        if self.asks && own != *retention {
                            return Err(format!(
                                "a retention class is a constant of the build, and the capability of {source:?} names another than the case's first"
                            ));
                        }
                        let (class, first) = *(self.classes.entry(source.clone()))
                            .or_insert((*retention, state.number));
                        if class != *retention {
                            let rule = format!(
                                "a retention class is a constant of the build, and the capability of {source:?} names another than the run's first"
                            );
                            self.between(first, state.number, rule)?;
                        }
                    }
                }
                let is_listed = |operation: Operation| {
                    let source = MEMORY_SOURCE.into();
                    offered.contains(&Needed { source, operation })
                };
                let further: HashSet<Operation> = (offered.iter())
                    .filter(|needed| needed.source == MEMORY_SOURCE)
                    .map(|needed| needed.operation)
                    .filter(|operation| !matches!(operation, Operation::Find | Operation::Read))
                    .collect();
                let own = state.further.get_or_insert_with(|| further.clone());
                if self.asks && *own != further {
                    return Err(format!(
                        "a build lists each further operation of `memory` for every binding of either version, and this one lists {}, not the case's first {}",
                        in_one_order(&further),
                        in_one_order(own),
                    ));
                }
                let (first, drew) =
                    (self.further).get_or_insert_with(|| (further.clone(), state.number));
                if *first != further {
                    let rule = format!(
                        "a build lists each further operation of `memory` for every binding of either version, and this one lists {}, not the run's first {}",
                        in_one_order(&further),
                        in_one_order(first),
                    );
                    let drew = *drew;
                    self.between(drew, state.number, rule)?;
                }
                // Ahead of the needs: a build that does not serve the case is held to this all the same.
                let expected: Vec<_> = (stated.iter().copied())
                    .filter(|entry| is_listed(entry.operation))
                    .collect();
                if !holds_alike(&unsupported, &expected) {
                    return Err(format!(
                        "expected the binding's `unsupported` to hold {expected:?}, what the case states of the operations that `memory` lists, it holds {unsupported:?}"
                    ));
                }
                let mut taking = HashSet::new();
                for capability in capabilities.iter().filter(|c| c.candidates) {
                    let find = Needed {
                        source: capability.source.clone(),
                        operation: Operation::Find,
                    };
                    if !offered.contains(&find) {
                        return Err(
                            "the binding lists candidates for a source it serves no Find on".into(),
                        );
                    }
                    taking.insert(find.source);
                }
                state.handles.insert(bind.gateway.clone(), handle);
                let grant = Grant::new(bind, Some(bound));
                state.grants.insert(bind.gateway.clone(), grant);
                self.listed
                    .extend(offered.iter().map(|needed| (bound, needed.clone())));
                let listing = (offered.clone(), taking);
                let first = state.listings.entry(bound);
                if *first.or_insert_with(|| listing.clone()) != listing {
                    return Err("the build's capabilities are the same for every binding of one version, and this Bind answer lists others than the case's first of its version".into());
                }
                if state
                    .listings
                    .values()
                    .any(|(_, other)| *other != listing.1)
                {
                    return Err("which sources take candidates is the same for every binding of a build, and this Bind answer lists others than an earlier one of the case, of another version".into());
                }
                let needs = state.pending.take().into_iter().flatten();
                let lacking: Vec<Needed> = needs.filter(|n| !offered.contains(n)).collect();
                let first = lacking.first().cloned();
                if first.is_some() {
                    self.bound.insert(bound);
                    let lacking = lacking.into_iter().map(|needed| (bound, needed));
                    self.lacking.insert(state.number, lacking.collect());
                    return Ok(first);
                }
                // Behind the needs, since a case that the build does not serve is no failure.
                for (source, expected) in retention {
                    let Some(listed) = capabilities.iter().find(|c| c.source == *source) else {
                        return Err(format!(
                            "the case expects the retention class of {source:?}, which no capability lists"
                        ));
                    };
                    let named = listed.retention;
                    if named != *expected {
                        return Err(format!(
                            "the retention class of {source:?} is {named:?}, not {expected:?}"
                        ));
                    }
                }
                self.bound.insert(bound);
                Ok(None)
            }
            (BindExpect::Refused(expected), BindBody::Refused { refusal, versions })
                if *expected == refusal =>
            {
                served_versions(&request.versions, refusal, versions.as_deref())?;
                if let Some(served) = versions {
                    let same = |other: &Vec<u32>| {
                        served.iter().all(|v| other.contains(v))
                            && other.iter().all(|v| served.contains(v))
                    };
                    if !state.served.as_ref().is_none_or(same) {
                        return Err("two refusals of the case list other served versions".into());
                    }
                    state.served = Some(served);
                    for (version, served) in state.versions.clone() {
                        state.shows_version(version, served)?;
                    }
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

    /// `Case::check` lets a case expect only an answer that some build gives to this `reach` on this binding. Where the
    /// binding does not allow it, the answer shows whether the build serves version 2.
    fn reach(&mut self, state: &mut CaseState, reach: &ReachCall) -> Result<(), String> {
        let sources = reach.sources.iter().map(|entry| {
            let target = &state.workspaces[&entry.workspace];
            ReachSource {
                source: entry.source.clone(),
                workspace: target.id.clone(),
                directory: target.directory.clone(),
                existing_project: target.statement.existing_project,
            }
        });
        let request = ReachRequest {
            request_id: self.request_id(),
            handle: state.handle(reach.handle_of.as_ref().unwrap_or(&reach.gateway)),
            sources: sources.collect(),
        };
        let extra = Map::new();
        let sent = Sent { request, extra };
        let answer = self.provider.reach(&reach.gateway, &sent).map_err(failed)?;
        self.saw_version_2(answer.body != ReachBody::Refused { refusal: MALFORMED });
        let (id, malformed) = judged(&sent.line());
        echoed(id.as_deref(), answer.request_id.as_deref())?;
        encodes(&answer.body)?;
        let answered = |outcome| ReachBody::Answered { outcome };
        let expected = match reach.expect {
            ReachExpect::Reached => answered(ReachOutcome::Reached),
            ReachExpect::Denied => answered(ReachOutcome::Denied),
            ReachExpect::Refused(refusal) => ReachBody::Refused { refusal },
        };
        if answer.body != expected {
            return Err(format!(
                "expected the `reach` to answer {expected:?}, it answers {:?}",
                answer.body
            ));
        }
        let own = (reach.handle_of.as_ref()).is_none_or(|other| *other == reach.gateway);
        let allows = |grant: &Grant| own && grant.takes(&reach.sources);
        if !malformed && !state.grants.get(&reach.gateway).is_some_and(allows) {
            // A build of version 1 alone gives `malformed_request` and no other answer.
            let refusal = Refusal::MalformedRequest;
            let served = answer.body != ReachBody::Refused { refusal };
            state.shows_version(CONTRACT_VERSION_2, served)?;
        }
        if reach.expect == ReachExpect::Reached
            && let Some(grant) = state.grants.get_mut(&reach.gateway)
        {
            grant.set_aliases(&reach.sources);
        }
        Ok(())
    }

    /// Holds an `end` to its case as [`Run::reach`] holds a `reach`, and ends what it names in what the run holds each
    /// later call of the gateway to.
    fn end(&mut self, state: &mut CaseState, end: &EndCall) -> Result<(), String> {
        let request = EndRequest {
            request_id: self.request_id(),
            handle: state.handle(end.handle_of.as_ref().unwrap_or(&end.gateway)),
            source: end.source.clone(),
        };
        let extra = Map::new();
        let sent = Sent { request, extra };
        let answer = self.provider.end(&end.gateway, &sent).map_err(failed)?;
        self.saw_version_2(answer.body != EndBody::Refused { refusal: MALFORMED });
        let (id, malformed) = judged(&sent.line());
        echoed(id.as_deref(), answer.request_id.as_deref())?;
        encodes(&answer.body)?;
        let answered = |outcome| EndBody::Answered { outcome };
        let expected = match end.expect {
            EndExpect::Ended => answered(EndOutcome::Ended),
            EndExpect::Denied => answered(EndOutcome::Denied),
            EndExpect::Refused(refusal) => EndBody::Refused { refusal },
        };
        if answer.body != expected {
            return Err(format!(
                "expected the `end` to answer {expected:?}, it answers {:?}",
                answer.body
            ));
        }
        if end.expect == EndExpect::Ended {
            // The run's own binding decides: the loader can read its version from this expectation alone.
            let grant = state.grants.get_mut(&end.gateway);
            let grant = grant.filter(|grant| grant.takes_end());
            let own = grant.ok_or("it answers `ended`, which its binding does not allow")?;
            own.end(end.source.as_ref());
        } else if !malformed {
            // Not allowed, so a build of version 2 denied it and one of version 1 alone refused it.
            state.shows_version(CONTRACT_VERSION_2, end.expect == EndExpect::Denied)?;
        }
        Ok(())
    }

    /// Holds a `write` to its case, and to `denied` exactly where its binding does not allow it, and moves the memory of one
    /// that is `written`. A build that answers one `denied` serves version 2, which defines it. One that is sent again is held
    /// to the first answer where it is `written`, and moves nothing.
    fn write(&mut self, state: &mut CaseState, write: &WriteStep) -> Result<(), String> {
        let request_id = self.request_id();
        let (gateway, handle_of, expect, request) = match write {
            WriteStep::Call(write) => {
                let handle = state.handle(write.handle_of.as_ref().unwrap_or(&write.gateway));
                let request = write.request(request_id, handle, |key| state.pair(key));
                (
                    &write.gateway,
                    write.handle_of.as_ref(),
                    &write.expect,
                    request,
                )
            }
            WriteStep::Again(again) => {
                let request = WriteRequest {
                    request_id,
                    handle: state.handle(&again.gateway),
                    ..state.writes[&again.again].0.clone()
                };
                (&again.gateway, None, &again.expect, request)
            }
        };
        let extra = Map::new();
        let sent = Sent { request, extra };
        let answer = self.provider.write(gateway, &sent).map_err(failed)?;
        self.saw_version_2(answer.body != WriteBody::Refused { refusal: MALFORMED });
        let (id, malformed) = judged(&sent.line());
        echoed(id.as_deref(), answer.request_id.as_deref())?;
        encodes(&answer.body)?;
        let is_met = match (expect, &answer.body) {
            (
                WriteExpect::ChangedReference(pair),
                WriteBody::Answered(WriteOutcome::Changed { key, revision }),
            ) => (&pair.key, pair.revision) == (key, *revision),
            (WriteExpect::Refused(expected), WriteBody::Refused { refusal }) => expected == refusal,
            (expected, WriteBody::Answered(outcome)) => matches!(
                (expected, outcome),
                (
                    WriteExpect::Written { .. } | WriteExpect::WrittenReference,
                    WriteOutcome::Written { .. }
                ) | (WriteExpect::Changed { .. }, WriteOutcome::Changed { .. })
                    | (WriteExpect::Missing { .. }, WriteOutcome::Missing)
                    | (WriteExpect::Denied, WriteOutcome::Denied)
                    | (WriteExpect::Unavailable, WriteOutcome::Unavailable)
            ),
            _ => false,
        };
        if !is_met {
            let answered = match &answer.body {
                WriteBody::Refused { refusal } => format!("the refusal {refusal:?}"),
                WriteBody::Answered(outcome) => write_word(outcome).to_owned(),
            };
            return Err(format!(
                "expected the `write` to answer {expect:?}, it answers {answered}"
            ));
        }
        if let WriteBody::Answered(outcome) = &answer.body {
            names_its_pair(&sent.request.form, outcome)?;
        }
        if malformed {
            return Ok(());
        }
        let WriteRequest { source, form, .. } = &sent.request;
        let allowed =
            takes_form(source, form) && state.allows(gateway, handle_of, source, Operation::Write);
        if allowed == (*expect == WriteExpect::Denied) {
            return Err(
                "a `write` answers denied exactly where its binding does not allow it".into(),
            );
        }
        state.shows_version(CONTRACT_VERSION_2, true)?;
        match write {
            WriteStep::Call(write) => {
                if let WriteBody::Answered(outcome) = &answer.body {
                    state.took_effect(write, outcome)?;
                }
                if let Some(name) = &write.name {
                    (state.writes).insert(name.clone(), (sent.request, answer.body));
                }
            }
            WriteStep::Again(again) => {
                let is_written = matches!(expect, WriteExpect::Written { .. });
                if is_written && answer.body != state.writes[&again.again].1 {
                    return Err(
                        "the `write` sent again answers another pair than it did the first time"
                            .into(),
                    );
                }
            }
        }
        Ok(())
    }

    /// Holds a `capture` to its case and to its binding as [`Run::write`] holds a `write`.
    fn capture(&mut self, state: &mut CaseState, capture: &CaptureCall) -> Result<(), String> {
        let (gateway, handle_of) = (&capture.gateway, capture.handle_of.as_ref());
        let handle = state.handle(handle_of.unwrap_or(gateway));
        let result = match &capture.form {
            CaptureCallForm::Result {
                piece: Some(piece),
                answer,
            } => {
                let work = &state.pieces[piece];
                // A provider may leave a part of `tool` out of its piece, so one quotation that stands there is enough.
                if !answer.is_empty() && !answer.iter().any(|of| holds(work, &of.quote)) {
                    return Err(format!("the piece {piece:?} holds none of the quotations"));
                }
                let output = self.provider.infer(work, answer).map_err(failed)?;
                if output.len() > MAX_WORK_OUTPUT_BYTES {
                    return Err("the stand-in's output is past the contract's bound".into());
                }
                let work_id = work.work_id.clone();
                ResultForm { work_id, output }
            }
            _ => unleased(),
        };
        let sent = capture.sent(self.request_id(), handle, &result);
        let answer = self.provider.capture(gateway, &sent).map_err(failed)?;
        self.saw_version_2(answer.body != CaptureBody::Refused { refusal: MALFORMED });
        let (id, malformed) = judged(&sent.line());
        echoed(id.as_deref(), answer.request_id.as_deref())?;
        encodes(&answer.body)?;
        // A provider in process answers with no line, whose decoding would hold leased work to its bounds.
        let line = serde_json::to_vec(&answer).expect("its body encodes");
        if decode_answer(&line).as_ref() != Some(&answer) {
            return Err("the `capture`'s answer holds a value out of the contract's bounds".into());
        }
        let answered = match &answer.body {
            CaptureBody::Refused { refusal } => CaptureExpect::Refused(*refusal),
            CaptureBody::Answered(outcome) => match outcome {
                CaptureOutcome::Accepted => CaptureExpect::Accepted,
                CaptureOutcome::Idle => CaptureExpect::Idle,
                CaptureOutcome::Work(_) => CaptureExpect::Work,
                CaptureOutcome::Taken => CaptureExpect::Taken,
                CaptureOutcome::Expired => CaptureExpect::Expired,
                CaptureOutcome::Denied => CaptureExpect::Denied,
                CaptureOutcome::Unavailable => CaptureExpect::Unavailable,
                _ => return Err("the `capture` answers a word this suite does not know".into()),
            },
        };
        if answered != capture.expect {
            return Err(format!(
                "expected the `capture` to answer {:?}, it answers {answered:?}",
                capture.expect
            ));
        }
        if malformed {
            return Ok(());
        }
        if state.allows(gateway, handle_of, MEMORY_SOURCE, Operation::Capture)
            == (answered == CaptureExpect::Denied)
        {
            return Err(
                "a `capture` answers denied exactly where its binding does not allow it".into(),
            );
        }
        state.shows_version(CONTRACT_VERSION_2, true)?;
        let names = state.grants.get(gateway).map(Grant::names);
        let names = names.unwrap_or_default();
        let CaptureBody::Answered(outcome) = answer.body else {
            return Ok(());
        };
        match (&capture.form, outcome) {
            (CaptureCallForm::Offer { parts }, outcome) => {
                // No piece may hold the parts of a denied `offer`, so they stand under no binding's names.
                let of = match outcome {
                    CaptureOutcome::Denied => <[String; 3]>::default(),
                    _ => names,
                };
                let texts = parts.iter().filter_map(|part| part.get("text")?.as_str());
                let texts = texts.map(|text| (of.clone(), text.to_owned()));
                state.offered.extend(texts);
            }
            (CaptureCallForm::Work { piece }, CaptureOutcome::Work(work)) => {
                let earlier = self.issued_work.get(&work.work_id).copied();
                (self.issued_work.entry(work.work_id.clone())).or_insert(state.number);
                let again = !state.own_work.insert(work.work_id.clone());
                if let Some(first) = earlier {
                    let rule = "the `work_id` names an earlier lease of the run, or none of it";
                    let first = if again { state.number } else { first };
                    self.between(first, state.number, rule.into())?;
                }
                state.holds_its_own_parts(gateway, &work)?;
                state.pieces.extend(piece.clone().map(|of| (of, work)));
            }
            (CaptureCallForm::Result { answer, .. }, CaptureOutcome::Taken) => {
                let quotes = answer.iter();
                let quotes = quotes.map(|of| (names[0].clone(), of.quote.clone()));
                state.quoted.extend(quotes);
            }
            _ => {}
        }
        Ok(())
    }
}

/// Whether the text stands in the leased work as it is.
fn holds(work: &LeasedWork, text: &str) -> bool {
    !text.is_empty() && (work.system.contains(text) || work.prompt.contains(text))
}

fn names_its_pair(form: &WriteForm, outcome: &WriteOutcome) -> Result<(), String> {
    let (key, revision, is_written) = match outcome {
        WriteOutcome::Written { key, revision } => (key, *revision, true),
        WriteOutcome::Changed { key, revision } => (key, *revision, false),
        _ => return Ok(()),
    };
    pair_bounds(key, revision).map_err(|bound| format!("the `write`'s answer names {bound}"))?;
    let is_its_own = match form {
        WriteForm::Put(_) => is_written,
        // A pair at the last revision has no next one, so its `correct` is refused.
        WriteForm::Correct(sent) if is_written => {
            *key == sent.key && ![revision, MAX_REVISION].contains(&sent.revision)
        }
        WriteForm::Correct(sent) => (key, revision) != (&sent.key, sent.revision),
        WriteForm::Retire(sent) => ((key, revision) == (&sent.key, sent.revision)) == is_written,
        WriteForm::Refer(sent) => *key == sent.key && (!is_written || revision == sent.revision),
    };
    is_its_own
        .then_some(())
        .ok_or_else(|| "the `write`'s answer names a pair that its form rules out".into())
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

/// Only an `unsupported_version` refusal carries served versions: 1 to 16 positive versions disjoint from the
/// offered versions.
fn served_versions(
    offered: &[u32],
    refusal: Refusal,
    served: Option<&[u32]>,
) -> Result<(), String> {
    match (refusal == Refusal::UnsupportedVersion, served) {
        (false, None) => Ok(()),
        (false, Some(_)) => Err(format!("{refusal:?} comes with served versions")),
        (true, None) => Err("unsupported_version comes without the served versions".into()),
        (true, Some(served))
            if !(1..=MAX_LIST_ENTRIES).contains(&served.len()) || served.contains(&0) =>
        {
            Err("the served versions are not 1 to 16 positive versions".into())
        }
        (true, Some(served)) if choose_version(offered, served).is_some() => {
            Err("the served versions share one with the request's".into())
        }
        (true, Some(_)) => Ok(()),
    }
}

impl CaseState {
    /// Refuses leased work that holds the text of a part which another workspace, principal or host session handed in, or
    /// whose `offer` was denied, unless a part of its own holds that text too, or a quotation that its binding's memory may
    /// hold since. The text is sought in `system` and in `prompt` as it stands: a provider that writes it in another form,
    /// an escaped one, passes unseen, and one whose own words hold it fails. A memory that the case put is no excuse. So a
    /// case that asks for work gives each part a sentence that no memory and no provider's instructions hold.
    fn holds_its_own_parts(&self, gateway: &str, work: &LeasedWork) -> Result<(), String> {
        let names = self.grants.get(gateway).map(Grant::names);
        let own = |text: &str| {
            (self.offered.iter()).any(|(of, it)| Some(of) == names.as_ref() && it.contains(text))
                || (self.quoted.iter()).any(|(of, it)| self.keeps(gateway, of) && it.contains(text))
        };
        if (self.offered.iter()).any(|(_, text)| holds(work, text) && !own(text)) {
            return Err("the leased work holds a part that another workspace, principal or host session handed in, or whose `offer` was denied".into());
        }
        Ok(())
    }

    /// Whether the memory of the gateway's binding may hold a statement that no step of the case names.
    fn may_hold_a_quotation(&self, gateway: &str) -> bool {
        (self.quoted.iter()).any(|(of, _)| self.keeps(gateway, of))
    }

    /// Whether the workspace's memory is that of the gateway's binding: two workspaces of one project have one.
    fn keeps(&self, gateway: &str, workspace: &str) -> bool {
        let stated = |name: &str| &self.workspaces[name].statement;
        let grant = self.grants.get(gateway);
        grant.is_some_and(|grant| grant.source(workspace, stated) == Some(MEMORY_SOURCE))
    }

    /// Whether the names are of the workspace identity and the principal of the gateway's binding.
    fn shares(&self, gateway: &str, [workspace, principal, _]: &[String; 3]) -> bool {
        self.keeps(gateway, workspace) && self.grants[gateway].principal == *principal
    }

    /// Holds a result of `host_references` to a pair that stands for the binding, by the `write`s that were `written`, with
    /// no label and no provenance, and its source to a word that does not vouch for it.
    fn holds_reference(
        &self,
        gateway: &str,
        result: &FindResult,
        sources: &[SourceReport],
    ) -> Result<(), String> {
        let mut newest = self.references.iter().rev();
        let last = newest.find(|(of, key, _)| *key == result.key && self.shares(gateway, of));
        if last.and_then(|(_, _, stands)| *stands) != Some(result.revision) {
            return Err("a result of `host_references` is no pair that stands for its binding's workspace and principal".into());
        }
        let mut own = sources.iter().filter(|it| it.source == result.source);
        let is_vouched = own.any(|it| match &it.coverage {
            Coverage::Complete { freshness } | Coverage::Partial { freshness, .. } => {
                *freshness == Freshness::Current
            }
            _ => false,
        });
        let is_bare = result.label.is_none() && result.provenance.is_none();
        (is_bare && !is_vouched).then_some(()).ok_or_else(|| "a result of `host_references` carries a label or a provenance, or stands beside `current`".into())
    }

    /// Keeps a memory that a statement or a `write` put, under the pair the provider gave it.
    fn remember(
        &mut self,
        name: &str,
        home: &str,
        memory: Memory,
        Stored { key, revision }: Stored,
    ) -> Result<&mut Remembered, String> {
        if self.memories.values().any(|other| other.key == key) {
            return Err("the provider stored the memory under another memory's key".into());
        }
        let past = !within_bounds(&memory.content, &memory.writer, &memory.lineage);
        let remembered = Remembered {
            memory,
            home: home.to_owned(),
            key,
            first: revision,
            latest: revision,
            issued: vec![revision],
            past_bound: past.then_some(revision).into_iter().collect(),
            copied: None,
            caution: None,
            gone: false,
            is_unstated: false,
        };
        let entry = self.memories.entry(name.to_owned());
        Ok(entry.insert_entry(remembered).into_mut())
    }

    /// Moves the memory that a `write` names by the effect its answer states, so that each later step is held to the
    /// record as the `write` left it, and holds `changed` to the head's pair. The record's author is the principal of the
    /// binding, in whose name the revision is written.
    fn took_effect(&mut self, write: &WriteCall, outcome: &WriteOutcome) -> Result<(), String> {
        match (&write.expect, outcome) {
            (WriteExpect::Written { memory }, WriteOutcome::Written { key, revision }) => {
                let (key, revision) = (key.clone(), *revision);
                let grant = &self.grants[&write.gateway];
                let (home, author) = (grant.workspace.clone(), Some(grant.principal.clone()));
                let stored = Stored { key, revision };
                match &write.form {
                    WriteCallForm::Put(PutForm { content }) => {
                        let content = content.clone();
                        let (writer, lineage) = (String::new(), String::new());
                        let own = false;
                        let put = Memory {
                            content,
                            writer,
                            lineage,
                            author,
                            own,
                        };
                        self.remember(memory, &home, put, stored)?.is_unstated = true;
                    }
                    WriteCallForm::Correct { content, .. } => {
                        let corrected = self.memories.get_mut(memory).expect("checked");
                        corrected.corrected(stored, content.clone())?;
                        corrected.memory.author = author;
                    }
                    WriteCallForm::Retire { .. } => {
                        self.memories.get_mut(memory).expect("checked").gone = true;
                    }
                    WriteCallForm::Refer { .. } => {}
                }
            }
            (WriteExpect::WrittenReference, WriteOutcome::Written { key, revision }) => {
                let is_refer = matches!(write.form, WriteCallForm::Refer { .. });
                let names = self.grants[&write.gateway].names();
                (self.references).push((names, key.clone(), is_refer.then_some(*revision)));
            }
            (WriteExpect::Changed { memory }, WriteOutcome::Changed { key, revision }) => {
                let head = &self.memories[memory];
                if (key, *revision) != (&head.key, head.latest) {
                    return Err("the `changed` answer names another pair than the head's".into());
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Whether the call's handle is its own gateway's binding, and both what the binding allows and the Bind answer's
    /// capabilities, those of `memory` for an alias a `reach` mapped, allow the operation on the source.
    fn allows(
        &self,
        gateway: &String,
        handle_of: Option<&String>,
        source: &str,
        operation: Operation,
    ) -> bool {
        let own = handle_of.is_none_or(|other| other == gateway);
        self.grants.get(gateway).is_some_and(|grant| {
            let needed = grant.needs(source, operation);
            let listing = grant
                .version
                .and_then(|version| self.listings.get(&version));
            own && grant.allows(source, operation)
                && listing.is_some_and(|(offered, _)| offered.contains(&needed))
        })
    }

    /// The sources that take candidates, one set for every binding of a build, so for a gateway that holds a binding and
    /// for one that holds none alike. `None` ahead of the case's first accepted Bind.
    fn taking(&self) -> Option<&HashSet<String>> {
        self.listings.values().next().map(|(_, taking)| taking)
    }

    /// Keeps what an answer shows of a version, and refuses what another answer of the case rules out.
    fn shows_version(&mut self, version: u32, served: bool) -> Result<(), String> {
        let known = *self.versions.entry(version).or_insert(served);
        let listed = (self.served.as_ref()).is_none_or(|list| list.contains(&version) == served);
        if known != served || !listed {
            return Err(format!(
                "the answers of the case show version {version} both served and not served"
            ));
        }
        Ok(())
    }

    fn handle(&self, gateway: &str) -> String {
        self.handles
            .get(gateway)
            .map_or_else(|| NO_BINDING.to_owned(), Clone::clone)
    }

    /// `rank` locates the memory's latest pair within the results of the sources of records, where the request supplied no
    /// candidate of that pair. A result under a source that does not reach its memory has failed the step ahead of it.
    fn rank(
        &self,
        gateway: &str,
        request: &FindRequest,
        results: &[FindResult],
        memory: &str,
    ) -> Option<usize> {
        let memory = &self.memories[memory];
        results.iter().position(|result| {
            self.of_records(gateway, &result.source)
                && result.key == memory.key
                && result.revision == memory.latest
                && !supplied(request, result)
        })
    }

    /// Whether the store is lost to a call on the gateway: unavailable, or restarted under the gateway's binding.
    fn lost_to(&self, gateway: &str) -> bool {
        self.unavailable || self.grants.get(gateway).is_some_and(|grant| grant.lost)
    }

    /// Whether the source answers from the records of a workspace, as `Grant::of_records` says.
    fn of_records(&self, gateway: &str, source: &str) -> bool {
        (self.grants.get(gateway)).map_or(source == MEMORY_SOURCE, |grant| grant.of_records(source))
    }

    /// Whether the gateway's binding reaches the memory through the records that the source answers from: one of the
    /// workspace that the source stands for, or of one mapped to the same directory, which names one project.
    fn reaches(&self, gateway: &str, source: &str, memory: &Remembered) -> bool {
        let Some(grant) = self.grants.get(gateway) else {
            return true;
        };
        let reader = memory.memory.author.as_ref().filter(|_| memory.memory.own);
        if !grant.reads(reader) {
            return false;
        }
        let stated = |name: &str| &self.workspaces[name].statement;
        grant.source(&memory.home, stated) == Some(grant.records_source(source))
    }

    /// What an answer on the gateway says of who finds and reads the memory at the revision, who wrote it and whom it applies
    /// to, and `None` on another binding than one of version 2. The author is the one that a statement's put names, or the
    /// principal whose `write` gave the revision; a copy of `memory` keeps that of its own.
    fn attribution(
        &self,
        gateway: &str,
        memory: &Remembered,
        revision: u64,
    ) -> Option<Attribution> {
        let grant = self.grants.get(gateway)?;
        let own = memory.memory.own;
        let copied = (memory.copied.iter()).find(|(at, _)| *at == revision);
        let author = copied.map_or(&memory.memory.author, |(_, author)| author);
        (grant.version == Some(CONTRACT_VERSION_2)).then(|| Attribution {
            scope: if own {
                Scope::Principal
            } else {
                Scope::Workspace
            },
            author: author.clone(),
            applies_to: author.clone().filter(|_| own),
        })
    }

    /// The key and the revision that a call sends for the key reference.
    fn pair(&self, key: &KeyRef) -> (String, u64) {
        match key {
            KeyRef::First(memory) => {
                let memory = &self.memories[memory];
                (memory.key.clone(), memory.first)
            }
            KeyRef::Latest(memory) => {
                let memory = &self.memories[memory];
                (memory.key.clone(), memory.latest)
            }
            KeyRef::Ahead(memory) => {
                let memory = &self.memories[memory];
                (
                    memory.key.clone(),
                    ahead_revision(memory.latest, &memory.issued),
                )
            }
            KeyRef::Unwritten => (self.unwritten_key(), 0),
            KeyRef::Host(HostPair { key, revision }) => (key.clone(), *revision),
        }
    }

    fn unwritten_key(&self) -> String {
        let mut stored: HashSet<&str> = self.memories.values().map(|m| m.key.as_str()).collect();
        stored.extend(self.references.iter().map(|(_, key, _)| key.as_str()));
        std::iter::once(UNWRITTEN_KEY.to_owned())
            .chain((1..).map(|n| format!("{UNWRITTEN_KEY}-{n}")))
            .find(|key| !stored.contains(key.as_str()))
            .expect("the case holds finitely many keys")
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
        let (id, malformed) = judged(&sent.line());
        echoed(id.as_deref(), answer.request_id.as_deref())?;
        encodes(&answer.body)?;
        // A Find's candidates pass only where each names a source that takes them and the Find asks one that does.
        let request = &sent.request;
        let taking = state.taking();
        let passes = request.candidates.as_ref().zip(taking);
        let passes = passes.map(|(candidates, takes)| {
            request.sources.iter().any(|source| takes.contains(source))
                && candidates.iter().all(|entry| takes.contains(&entry.source))
        });
        match &answer.body {
            FindBody::Refused { .. } if !malformed && request.candidates.is_none() => {
                return Err("a well-formed Find with no candidates is refused".into());
            }
            FindBody::Refused { .. } if !malformed && passes == Some(true) => {
                return Err("a Find with candidates that the build takes is refused".into());
            }
            FindBody::Found { .. } if malformed => {
                return Err("a malformed Find is answered".into());
            }
            FindBody::Found { .. } if passes == Some(false) => {
                return Err(
                    "a Find with candidates that the build does not take is answered".into(),
                );
            }
            _ => {}
        }
        if let FindBody::Found { sources, .. } = &answer.body {
            let allowed = |source: &String| {
                state.allows(
                    &find.gateway,
                    find.handle_of.as_ref(),
                    source,
                    Operation::Find,
                )
            };
            if sources
                .iter()
                .any(|report| allowed(&report.source) == (report.coverage == Coverage::Denied))
            {
                return Err(
                    "a source is reported denied exactly where the binding does not allow Find on it"
                        .into(),
                );
            }
        }
        // Every source returns a seeded memory under the key its put returned, so a key names the memory on each
        // source. A result equal to a candidate the request supplied is the host's own; a source that takes candidates
        // answers from them alone, and any other result names a key a put returned, or is a statement that a Find with
        // `user_stated` counts, of a memory the binding reaches,
        // that no hide, retirement, erase or delete took and whose head lies within its fields' bounds. A result of
        // `host_references` is a pair that stands, as `CaseState::holds_reference` judges here with its provenance. A source of
        // records, `memory` or
        // an alias a `reach` mapped, returns it with the returned revision within those bounds too, at its latest
        // revision or, for `memory` alone and only where the answer reports
        // `memory` as `stale`, at the revision it held when a copy of `memory` last fell behind. The results of one answer
        // do not mix the two: all are at the latest revisions, or all at those of that copy, which `StoreState::Behind`
        // keeps as the records stood. All at the latest pass beside `stale` too, since the run does not see which state
        // was searched. `current` says that the state searched is not behind the records visible to the binding. Once the
        // store is lost, none of `memory`, `host_references` and a source put behind holds a result or reports that it
        // was read; `complete` with `current` stays open, since the provider may find no term in the query. The revision
        // is judged behind `found` and ahead of the joins, the loss, the mix and the provenance behind the joins, so an answer that
        // breaks several rules keeps the reason of the first one judged.
        let (mut any_lost, mut unheld, mut of_records, mut of_copy) = (false, false, true, true);
        let counts = find.expect.user_stated.is_some() && state.may_hold_a_quotation(&find.gateway);
        if let FindBody::Found { results, sources } = &answer.body {
            let hosted = |result: &&FindResult| supplied(&sent.request, result);
            if (results.iter().filter(hosted)).any(|result| result.label.is_some()) {
                return Err("a result that the request supplied carries a label, the store's caution on a record of its own".into());
            }
            let stale = sources.iter().any(|report| match &report.coverage {
                Coverage::Complete { freshness } | Coverage::Partial { freshness, .. } => {
                    report.source == MEMORY_SOURCE && *freshness == Freshness::Stale
                }
                _ => false,
            });
            let taking = |source: &String| taking.is_some_and(|takes| takes.contains(source));
            let of_lost = |source: &String| {
                state.lost_to(&find.gateway)
                    && (source == HOST_REFERENCES_SOURCE
                        || state.of_records(&find.gateway, source)
                        || state.behind.contains(source))
            };
            any_lost |= sources.iter().any(|report| {
                let read = match &report.coverage {
                    Coverage::Complete { freshness } => *freshness == Freshness::Stale,
                    Coverage::Partial { .. } => true,
                    _ => false,
                };
                read && of_lost(&report.source)
            });
            for result in results
                .iter()
                .filter(|result| !supplied(&sent.request, result))
            {
                if taking(&result.source) {
                    return Err(
                        "a result of a source that takes candidates is none the request supplied"
                            .into(),
                    );
                }
                let recorded = state.of_records(&find.gateway, &result.source);
                any_lost |= of_lost(&result.source);
                if result.source == HOST_REFERENCES_SOURCE {
                    state.holds_reference(&find.gateway, result, sources)?;
                    continue;
                }
                let barred = |m: &Remembered| {
                    let past = m.past_bound.contains(&m.latest)
                        || recorded && m.past_bound.contains(&result.revision);
                    m.gone || !state.reaches(&find.gateway, &result.source, m) || past
                };
                match (state.memories.values()).find(|m| m.key == result.key) {
                    // What a `result` left; `Run::user_stated` holds it below.
                    None if counts && result.source == MEMORY_SOURCE => {}
                    None => {
                        return Err("a result names a key no put of the case returned".into());
                    }
                    Some(memory) if barred(memory) => {
                        return Err("a result is hidden or retired, past a field's bound, or lies in a workspace the binding does not reach by the result's source".into());
                    }
                    Some(memory) if result.source == MEMORY_SOURCE => {
                        let latest = memory.latest == result.revision;
                        let copy = memory.copied.as_ref();
                        let copied = stale && copy.is_some_and(|(at, _)| *at == result.revision);
                        unheld |= !(latest || copied);
                        of_records &= latest;
                        of_copy &= copied;
                    }
                    Some(memory) => unheld |= recorded && memory.latest != result.revision,
                }
            }
        }
        found(
            state,
            &find.gateway,
            &sent.request,
            &find.expect,
            &answer.body,
        )?;
        if unheld {
            return Err("a result of memory names a revision its memory never held, or one it no longer holds in its records or in the copy of memory the Find may read".into());
        }
        if let Some(longer) = &find.expect.prefix_of {
            prefix(
                &state.finds[longer],
                &answer.body,
                sent.request.limit,
                longer,
            )?;
        }
        if let Some(earlier) = &find.expect.equal_to
            && state.finds[earlier] != answer.body
        {
            return Err(format!("the answer differs from the answer of {earlier:?}"));
        }
        if any_lost {
            return Err("a Find of an unavailable store finds no memory and reads none".into());
        }
        if !(of_records || of_copy) {
            return Err("the results of memory are neither all from its records nor all from the copy of memory behind them".into());
        }
        // Each other result names a memory's key, as judged above, or is read below. A reference is judged above, whatever
        // memory holds its key as well.
        let attributed = |result: &FindResult| {
            let mut memories = state.memories.values();
            let memory = memories.find(|m| m.key == result.key && !supplied(&sent.request, result));
            result.source == HOST_REFERENCES_SOURCE
                || counts && memory.is_none()
                || result.provenance
                    == memory.and_then(|m| state.attribution(&find.gateway, m, result.revision))
        };
        if let FindBody::Found { results, .. } = &answer.body
            && !results.iter().all(attributed)
        {
            return Err("a result's provenance is not its memory's scope, author and applicability, which a binding of version 2 is sent, or stands on a binding of version 1 or on a candidate".into());
        }
        if let Some(stated) = find.expect.user_stated
            && let FindBody::Found { results, .. } = &answer.body
            && let opens = self.user_stated(&find.gateway, &sent.request, results)?
            && opens != stated
        {
            return Err(format!(
                "{opens} of the results read with a summary that opens with {USER_STATED:?}, not {stated}"
            ));
        }
        if let Some(name) = &find.name {
            state.finds.insert(name.clone(), answer.body);
        }
        Ok(())
    }

    /// Reads each result of the Find, holds it to a content of its pair in the contract's bounds under the result's label
    /// and names, and counts those whose summary opens with [`USER_STATED`].
    fn user_stated(
        &mut self,
        gateway: &str,
        find: &FindRequest,
        results: &[FindResult],
    ) -> Result<usize, String> {
        let mut opens = 0;
        for result in results {
            let request = ReadRequest {
                request_id: self.request_id(),
                handle: find.handle.clone(),
                source: result.source.clone(),
                key: result.key.clone(),
                revision: result.revision,
                deadline_ms: find.deadline_ms,
            };
            let extra = Map::new();
            let sent = Sent { request, extra };
            let read = self.provider.read(gateway, &sent).map_err(failed)?;
            echoed(Some(&sent.request.request_id), read.request_id.as_deref())?;
            match read.body {
                ReadBody::Answered(ReadOutcome::Content {
                    revision,
                    content,
                    provenance,
                }) if revision == result.revision
                    && within_bounds(&content, &provenance.source_kind, &provenance.lineage)
                    && provenance.label == result.label
                    && Some(provenance.attribution()) == result.provenance =>
                {
                    opens += usize::from(content.summary.starts_with(USER_STATED));
                }
                _ => return Err("a Read of a result answers no content of its pair under the result's label and names".into()),
            }
        }
        Ok(opens)
    }
}

/// Checks that a Find's answer holds the first `limit` results and the reports of the longer Find's answer, as
/// `one_report` compares reports.
fn prefix(longer: &FindBody, body: &FindBody, limit: u32, name: &str) -> Result<(), String> {
    let (
        FindBody::Found { results, sources },
        FindBody::Found {
            results: all,
            sources: reports,
        },
    ) = (body, longer)
    else {
        return Err(format!("the answer or the answer of {name:?} is refused"));
    };
    let first = &all[..all.len().min(limit as usize)];
    if results != first || !one_report(sources, reports, false) {
        return Err(format!(
            "the answer is not the first {limit} results and the reports of {name:?}"
        ));
    }
    Ok(())
}

/// Checks a Find's answer against what the case expects of its refusal, results and sources.
fn found(
    state: &CaseState,
    gateway: &str,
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
    if results.len() > request.limit as usize {
        return Err(format!(
            "the answer holds {} results, over the limit",
            results.len()
        ));
    }
    if !sources
        .iter()
        .map(|report| &report.source)
        .eq(&request.sources)
    {
        return Err("the reports do not name the requested sources in order".into());
    }
    let searched = |source: &str| {
        sources.iter().any(|report| {
            report.source == source
                && matches!(
                    report.coverage,
                    Coverage::Complete { .. } | Coverage::Partial { .. }
                )
        })
    };
    if results.iter().any(|result| !searched(&result.source)) {
        return Err("a result names a source that its report does not show searched".into());
    }
    for result in results {
        pair_bounds(&result.key, result.revision)
            .map_err(|bound| format!("a result names {bound}"))?;
    }
    let records: HashSet<(&str, &str)> = results
        .iter()
        .map(|result| (result.source.as_str(), result.key.as_str()))
        .collect();
    if records.len() < results.len() {
        return Err("the answer lists one record twice".into());
    }
    if let Some(count) = expect.count
        && results.len() != count
    {
        return Err(format!(
            "the answer holds {} results, not {count}",
            results.len()
        ));
    }
    let rank = |memory: &str| state.rank(gateway, request, results, memory);
    if let Some(memory) = (expect.includes.iter()).find(|memory| rank(memory).is_none()) {
        return Err(format!(
            "{memory:?} is not found under its current key and revision"
        ));
    }
    for (memory, word) in &expect.labels {
        let Some(at) = rank(memory) else {
            return Err(format!(
                "{memory:?} is not found under its current key and revision"
            ));
        };
        if results[at].label != word.label() {
            return Err(format!(
                "{memory:?} is found with another label than {}",
                serde_json::json!(word)
            ));
        }
    }
    // A memory under a stated caution carries its word in each result of its key from a source of records, whatever the
    // case states of it; a candidate the request supplied is the host's own record.
    let seeded = |result: &&FindResult| {
        state.of_records(gateway, &result.source) && !supplied(request, result)
    };
    let cautioned = |result: &FindResult| {
        (state.memories.values()).any(|memory| {
            memory.key == result.key
                && memory
                    .caution
                    .is_some_and(|caution| result.label != Some(caution.label()))
        })
    };
    if (results.iter()).filter(seeded).any(cautioned) {
        return Err("a memory under a stated caution is found with another label".into());
    }
    let found_under_its_key = |memory: &str| {
        let key = &state.memories[memory].key;
        (results.iter())
            .filter(seeded)
            .any(|result| result.key == *key)
    };
    if let Some(memory) = expect
        .excludes
        .iter()
        .find(|memory| found_under_its_key(memory))
    {
        return Err(format!("{memory:?} is found"));
    }
    let listed = &expect.all_or_none;
    let all = listed.iter().all(|memory| rank(memory).is_some());
    if !all && listed.iter().any(|memory| found_under_its_key(memory)) {
        return Err(format!("{listed:?} are neither all found nor all absent"));
    }
    if let Some(expected) = &expect.references {
        let of_source = |result: &&FindResult| result.source == HOST_REFERENCES_SOURCE;
        let named = results
            .iter()
            .filter(of_source)
            .map(|it| (&it.key, it.revision));
        let expected = expected.iter().map(|it| (&it.key, it.revision));
        let (named, expected): (BTreeSet<_>, BTreeSet<_>) = (named.collect(), expected.collect());
        if named != expected {
            return Err(format!("the references are {named:?}, not {expected:?}"));
        }
    }
    for (first, second) in &expect.before {
        match (rank(first), rank(second)) {
            (Some(ahead), Some(behind)) if ahead < behind => {}
            (Some(_), Some(_)) => {
                return Err(format!("{first:?} does not rank ahead of {second:?}"));
            }
            _ => {
                return Err(format!(
                    "{first:?} or {second:?} is not found under its current key and revision"
                ));
            }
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
        let (key, revision) = state.pair(&read.key);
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
        let (id, malformed) = judged(&sent.line());
        echoed(id.as_deref(), answer.request_id.as_deref())?;
        encodes(&answer.body)?;
        match &answer.body {
            ReadBody::Refused { .. } if !malformed => {
                return Err("a well-formed Read is refused".into());
            }
            ReadBody::Answered(_) if malformed => {
                return Err("a malformed Read is answered".into());
            }
            _ => {}
        }
        let (gateway, handle_of) = (&read.gateway, read.handle_of.as_ref());
        let allowed = state.allows(gateway, handle_of, &sent.request.source, Operation::Read);
        if matches!(&answer.body, ReadBody::Answered(outcome) if allowed == (*outcome == ReadOutcome::Denied))
        {
            return Err("a Read answers denied exactly where its binding does not allow it".into());
        }
        let of_records = state.of_records(gateway, &sent.request.source);
        let behind = state.lost_to(gateway) && allowed && of_records;
        if behind && matches!(&answer.body, ReadBody::Answered(o) if *o != ReadOutcome::Unavailable)
        {
            return Err("a Read of memory behind the loss of the store answers unavailable".into());
        }
        read_met(state, &sent.request, read, &answer.body)?;
        if let Some(earlier) = &read.expect.equal_to
            && state.reads[earlier] != answer.body
        {
            return Err(format!("the answer differs from the answer of {earlier:?}"));
        }
        // The answer passed, so it is of the record: the first for a `put` of a `write` states its source kind and lineage.
        if of_records
            && let ReadBody::Answered(ReadOutcome::Content { provenance, .. }) = &answer.body
            && let Some(memory) = (state.memories.values_mut()).find(|m| m.key == sent.request.key)
            && memory.is_unstated
        {
            memory.is_unstated = false;
            memory.memory.writer.clone_from(&provenance.source_kind);
            memory.memory.lineage.clone_from(&provenance.lineage);
        }
        if let Some(name) = &read.name {
            state.reads.insert(name.clone(), answer.body);
        }
        Ok(())
    }
}

fn read_met(
    state: &CaseState,
    request: &ReadRequest,
    read: &ReadCall,
    body: &ReadBody,
) -> Result<(), String> {
    let expect = &read.expect;
    let outcome = match (body, expect.refused) {
        (ReadBody::Refused { refusal }, Some(expected)) if *refusal == expected => return Ok(()),
        (ReadBody::Refused { .. }, None) if expect.outcome.is_none() => return Ok(()),
        (ReadBody::Refused { refusal }, _) => {
            return Err(format!("the Read is refused with {refusal:?}"));
        }
        (ReadBody::Answered(_), Some(expected)) => {
            return Err(format!(
                "expected the refusal {expected:?}, the Read is answered"
            ));
        }
        (ReadBody::Answered(outcome), None) => outcome,
    };
    if !outcome_in_range(outcome) {
        return Err("the Read's answer holds a value out of bounds".into());
    }
    match outcome {
        ReadOutcome::Content { revision, .. } if *revision != request.revision => {
            return Err("the content's revision is not the one the Read sent".into());
        }
        ReadOutcome::Changed { key, revision }
            if *key == request.key && *revision == request.revision =>
        {
            return Err("the changed answer names the pair the Read sent".into());
        }
        _ => {}
    }
    let source = request.source.as_str();
    let of_records = state.of_records(&read.gateway, source);
    // A Read of a memory's own key, also one that the case writes out, is held to the pair the suite remembers, whatever
    // the case states of it.
    let own = (state.memories.values()).find(|memory| of_records && memory.key == request.key);
    match (outcome, own) {
        (ReadOutcome::Content { .. } | ReadOutcome::Changed { .. }, Some(memory))
            if memory.gone
                || !state.reaches(&read.gateway, source, memory)
                || memory.past_bound.contains(&memory.latest) =>
        {
            return Err("a memory that is hidden, retired or of a workspace the binding does not reach reads as an unwritten key, as does one whose head passes a field's bound, neither content nor changed".into());
        }
        (ReadOutcome::Content { .. }, Some(memory)) if request.revision != memory.latest => {
            return Err("the content's revision is not the memory's latest".into());
        }
        (ReadOutcome::Changed { key, .. }, Some(memory)) if *key != memory.key => {
            return Err("a correction keeps its key, and the changed answer names another".into());
        }
        (ReadOutcome::Changed { revision, .. }, Some(memory)) if *revision != memory.latest => {
            return Err(
                "the changed answer names another revision than the memory's latest".into(),
            );
        }
        (ReadOutcome::Missing, Some(memory))
            if !(memory.gone || memory.past_bound.contains(&memory.latest))
                && state.reaches(&read.gateway, source, memory) =>
        {
            return Err(
                "a live memory that the binding reaches by the Read's source is not missing".into(),
            );
        }
        (ReadOutcome::Content { .. } | ReadOutcome::Changed { .. }, None)
            if matches!(read.key, KeyRef::Unwritten | KeyRef::Host(_)) && of_records =>
        {
            return Err("no record stands under the unwritten key or one of the host's, so its Read answers neither content nor changed".into());
        }
        _ => {}
    }
    // The content of a memory's own key is held to its text and provenance, whatever the case states of it.
    let held = own.filter(|_| matches!(outcome, ReadOutcome::Content { .. }));
    let Some(word) = expect.outcome.or(held.map(|_| ReadWord::Content)) else {
        return Ok(());
    };
    let memory = expect.memory.as_ref().map(|memory| &state.memories[memory]);
    let memory = memory.or(held);
    if memory.is_some() && !of_records {
        return Err("the Read names a memory of the case and asks another source".into());
    }
    match (outcome, word, memory) {
        (
            ReadOutcome::Content {
                content,
                provenance,
                ..
            },
            ReadWord::Content,
            Some(remembered),
        ) => {
            let memory = &remembered.memory;
            // A stated label, and the memory's stated caution, each hold the provenance's label.
            let stated = expect
                .label
                .is_some_and(|word| provenance.label != word.label());
            let cautioned = (remembered.caution)
                .is_some_and(|caution| provenance.label != Some(caution.label()));
            if *content != memory.content {
                Err("the content is not the memory's text".into())
            } else if stated || cautioned {
                Err("the provenance's label is not the one the memory is served with".into())
            } else if !remembered.is_unstated && provenance.source_kind != memory.writer {
                Err("the provenance's source kind is not the memory's writer".into())
            } else if !remembered.is_unstated && provenance.lineage != memory.lineage {
                Err("the provenance's lineage is not the memory's".into())
            } else {
                // A binding of version 1 is sent neither member, and each record it reads has the scope `workspace`.
                let expected = state.attribution(&read.gateway, remembered, request.revision);
                if provenance.attribution() == expected.unwrap_or(Attribution::WORKSPACE) {
                    Ok(())
                } else {
                    Err("the provenance's scope, author and applicability are not the memory's, or not those of the binding's version".into())
                }
            }
        }
        (ReadOutcome::Changed { .. }, ReadWord::Changed, Some(_))
        | (ReadOutcome::Missing, ReadWord::Missing, None)
        | (ReadOutcome::Denied, ReadWord::Denied, None)
        | (ReadOutcome::Unavailable, ReadWord::Unavailable, None) => Ok(()),
        (outcome, word, _) => Err(format!(
            "the Read answers {}, not {word:?}",
            outcome_word(outcome)
        )),
    }
}

fn outcome_in_range(outcome: &ReadOutcome) -> bool {
    match outcome {
        ReadOutcome::Content {
            revision,
            content,
            provenance,
        } => {
            *revision <= MAX_REVISION
                && within_bounds(content, &provenance.source_kind, &provenance.lineage)
        }
        ReadOutcome::Changed { key, revision } => pair_bounds(key, *revision).is_ok(),
        _ => true,
    }
}

/// The word of a `write`'s answer, without the pair, which differs between two runs of one provider.
fn write_word(outcome: &WriteOutcome) -> &'static str {
    match outcome {
        WriteOutcome::Written { .. } => "written",
        WriteOutcome::Changed { .. } => "changed",
        WriteOutcome::Missing => "missing",
        WriteOutcome::Denied => "denied",
        _ => "unavailable",
    }
}

fn outcome_word(outcome: &ReadOutcome) -> &'static str {
    match outcome {
        ReadOutcome::Content { .. } => "content",
        ReadOutcome::Changed { .. } => "changed",
        ReadOutcome::Missing => "missing",
        ReadOutcome::Denied => "denied",
        _ => "unavailable",
    }
}
