//! The case format: one JSON file holds one case, and every file of a directory is read and checked before
//! any case runs.
//!
//! A case names its workspaces, memories, gateways and directories by case-local names and never holds a key,
//! a handle or a revision of a provider. Every object is closed: a file with an unknown statement, an unknown
//! field or word, a name used before it is declared or an expectation that no answer can meet is refused.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};

use portable_contract::{
    BindRequest, Candidate, FindRequest, Operation, ReadRequest, Refusal, SourceReport,
    decode_request,
};
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::provider::{Sent, StoreState};

/// One case.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    /// The capability the case needs. A case that names one is not served when the first accepted Bind answer
    /// of the case does not list it; a case that names none always runs.
    #[serde(default)]
    pub capability: Option<Needed>,
    /// The most rows of a binding's memory one Find reads, set through the provider when the case opens.
    #[serde(default)]
    pub scan_bound: Option<u32>,
    pub steps: Vec<Step>,
}

/// A source and an operation that a provider's Bind answer lists in its capabilities.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Needed {
    pub source: String,
    pub operation: Operation,
}

/// One step of a case, run in the file's order: a setup statement, a store state or a call.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Workspace(WorkspaceStatement),
    Put(PutStatement),
    Correct(CorrectStatement),
    Retire(RetireStatement),
    Store(StoreState),
    Bind(BindCall),
    Find(FindCall),
    Read(ReadCall),
    Close(CloseCall),
}

/// A workspace the case's Binds name. `directory` is one path component under the provider's root, and
/// `existing_project` states that the workspace is the existing project there. With `unresolved`, the provider
/// leaves the directory absent, so that a mapped Bind of it is refused.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceStatement {
    pub name: String,
    #[serde(default)]
    pub directory: Option<String>,
    #[serde(default)]
    pub existing_project: bool,
    #[serde(default)]
    pub unresolved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutStatement {
    pub memory: String,
    pub workspace: String,
    pub category: String,
    pub summary: String,
    pub rationale: String,
    pub writer: String,
    pub lineage: String,
}

/// A correction keeps the memory's category and gives it new text.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorrectStatement {
    pub memory: String,
    pub summary: String,
    pub rationale: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetireStatement {
    pub memory: String,
}

/// A Bind on a gateway. The workspace's id, directory and statement come from its workspace statement.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindCall {
    pub gateway: String,
    pub workspace: String,
    pub principal: String,
    pub host_session: String,
    pub versions: Vec<u32>,
    pub sources: Vec<String>,
    pub operations: Vec<String>,
    /// Members the line's request object holds besides the request's own fields; none shares a field's name.
    #[serde(default)]
    pub extra: Map<String, Value>,
    pub expect: BindExpect,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum BindExpect {
    /// A handle for one of the request's versions, with the scope the request named.
    Bound {
        #[serde(default)]
        version: Option<u32>,
    },
    /// A refusal with this word; with `unsupported_version`, the answer also lists served versions that share
    /// none with the request's.
    Refused(#[serde(deserialize_with = "closed")] Refusal),
}

/// A Find on a gateway, with the handle of the gateway's binding, or one that names no binding.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindCall {
    pub gateway: String,
    pub query: String,
    pub sources: Vec<String>,
    pub limit: u32,
    pub deadline_ms: u32,
    #[serde(default)]
    pub candidates: Option<Vec<Candidate>>,
    /// Another gateway whose binding's handle the call sends in place of its own gateway's.
    #[serde(default)]
    pub handle_of: Option<String>,
    #[serde(default)]
    pub extra: Map<String, Value>,
    /// The call's name, by which a later Find compares its answer with this one's.
    #[serde(default)]
    pub name: Option<String>,
    pub expect: FindExpect,
}

/// What a Find's answer holds. Results name memories; an order is expected only between two of them.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindExpect {
    #[serde(default, deserialize_with = "closed")]
    pub refused: Option<Refusal>,
    /// How many results the answer holds.
    #[serde(default)]
    pub count: Option<usize>,
    /// Memories each found under its current key and revision.
    #[serde(default)]
    pub includes: Vec<String>,
    /// Memories found under no key they were ever stored under.
    #[serde(default)]
    pub excludes: Vec<String>,
    /// Pairs of memories, the first ranked ahead of the second.
    #[serde(default)]
    pub before: Vec<(String, String)>,
    /// One report for each requested source, in the request's order, in the contract's own form.
    #[serde(default, deserialize_with = "closed")]
    pub sources: Option<Vec<SourceReport>>,
    /// An earlier Find whose answer this one equals in every field but the request id.
    #[serde(default)]
    pub equal_to: Option<String>,
}

/// A Read on a gateway of the pair a key reference names.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadCall {
    pub gateway: String,
    pub source: String,
    pub key: KeyRef,
    pub deadline_ms: u32,
    /// Another gateway whose binding's handle the call sends in place of its own gateway's.
    #[serde(default)]
    pub handle_of: Option<String>,
    #[serde(default)]
    pub extra: Map<String, Value>,
    #[serde(default)]
    pub name: Option<String>,
    pub expect: ReadExpect,
}

/// The key and revision a Read sends: a pair a provider stored for a memory, or a key no provider wrote.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyRef {
    /// The pair the memory's put returned.
    First(String),
    /// The pair its latest put or correction returned.
    Latest(String),
    Unwritten,
}

/// What a Read's answer holds: a refusal, an outcome word, or the answer of an earlier Read.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadExpect {
    #[serde(default, deserialize_with = "closed")]
    pub refused: Option<Refusal>,
    #[serde(default)]
    pub outcome: Option<ReadWord>,
    /// With `content`, the memory whose latest text and revision the answer holds; with `changed`, the memory
    /// whose latest key and revision it names.
    #[serde(default)]
    pub memory: Option<String>,
    #[serde(default)]
    pub equal_to: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadWord {
    Content,
    Changed,
    Missing,
    Denied,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseCall {
    pub gateway: String,
}

/// Decodes a value of the contract's open types only where it encodes back to the same JSON, so that an unknown
/// word, a missing word or an unknown field is refused rather than read as its fallback.
fn closed<'de, D: Deserializer<'de>, T: Serialize + DeserializeOwned>(
    deserializer: D,
) -> Result<T, D::Error> {
    let value = Value::deserialize(deserializer)?;
    let decoded: T = serde_json::from_value(value.clone()).map_err(D::Error::custom)?;
    match serde_json::to_value(&decoded) {
        Ok(encoded) if encoded == value => Ok(decoded),
        _ => Err(D::Error::custom(format!(
            "{value} is no value the contract defines"
        ))),
    }
}

/// A case file the suite refuses, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseError {
    pub file: PathBuf,
    pub reason: String,
}

impl fmt::Display for CaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.file.display(), self.reason)
    }
}

impl std::error::Error for CaseError {}

/// Reads and checks every case file of `dir`, in the order of their names, and refuses the whole set at the
/// first file that fails. A directory with no case file, or with an entry other than a `.json` file, is refused.
pub fn load_cases(dir: &Path) -> Result<Vec<Case>, CaseError> {
    let refuse = |file: &Path, reason: String| CaseError {
        file: file.to_path_buf(),
        reason,
    };
    let listed: Result<Vec<PathBuf>, _> = std::fs::read_dir(dir).and_then(|entries| {
        entries
            .map(|entry| entry.map(|entry| entry.path()))
            .collect()
    });
    let mut files = listed.map_err(|error| refuse(dir, error.to_string()))?;
    files.sort();
    if files.is_empty() {
        return Err(refuse(dir, "the directory holds no case file".into()));
    }
    let mut names = HashSet::new();
    let mut cases = Vec::new();
    for file in files {
        let case = load_case(&file).map_err(|reason| refuse(&file, reason))?;
        if !names.insert(case.name.clone()) {
            let reason = format!("a second case is named {:?}", case.name);
            return Err(refuse(&file, reason));
        }
        cases.push(case);
    }
    Ok(cases)
}

fn load_case(file: &Path) -> Result<Case, String> {
    if !file.is_file() || file.extension().is_none_or(|extension| extension != "json") {
        return Err("a case directory holds `.json` files alone".into());
    }
    let text = std::fs::read(file).map_err(|error| error.to_string())?;
    let case: Case = serde_json::from_slice(&text).map_err(|error| error.to_string())?;
    case.check()?;
    Ok(case)
}

const BIND_FIELDS: [&str; 9] = [
    "request_id",
    "versions",
    "workspace",
    "principal",
    "host_session",
    "sources",
    "operations",
    "directory",
    "existing_project",
];
const FIND_FIELDS: [&str; 7] = [
    "request_id",
    "handle",
    "query",
    "sources",
    "limit",
    "deadline_ms",
    "candidates",
];
const READ_FIELDS: [&str; 6] = [
    "request_id",
    "handle",
    "source",
    "key",
    "revision",
    "deadline_ms",
];

/// What a case has declared up to a step.
#[derive(Default)]
struct Declared {
    workspaces: HashSet<String>,
    memories: HashSet<String>,
    corrected: HashSet<String>,
    retired: HashSet<String>,
    bound: HashSet<String>,
    /// Whether each directory a workspace names resolves.
    directories: HashMap<String, bool>,
    finds: HashSet<String>,
    reads: HashSet<String>,
    /// Whether an earlier Bind is expected to be accepted, which classes the case as served or not.
    classed: bool,
}

impl Declared {
    /// A memory that was put and not retired.
    fn live(&self, memory: &str) -> Result<(), String> {
        known(&self.memories, memory)?;
        if self.retired.contains(memory) {
            return Err(format!("{memory:?} is retired"));
        }
        Ok(())
    }
}

impl Case {
    /// Refuses a case whose names, statements or expectations no provider's answers can meet.
    pub fn check(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("the case has no name".into());
        }
        if self.scan_bound == Some(0) {
            return Err("a scan bound of 0 reads no row".into());
        }
        let accepts_a_bind = self.steps.iter().any(|step| {
            let Step::Bind(bind) = step else { return false };
            matches!(bind.expect, BindExpect::Bound { .. })
        });
        if self.capability.is_some() && !accepts_a_bind {
            return Err("the case names a capability and expects no Bind to be accepted".into());
        }
        let mut declared = Declared::default();
        for (index, step) in self.steps.iter().enumerate() {
            self.check_step(step, &mut declared)
                .map_err(|reason| format!("step {index}: {reason}"))?;
        }
        Ok(())
    }

    fn check_step(&self, step: &Step, declared: &mut Declared) -> Result<(), String> {
        match step {
            Step::Workspace(statement) => {
                if !(1..=200).contains(&statement.name.len()) {
                    return Err("a workspace name holds 1 to 200 bytes".into());
                }
                new_name(&mut declared.workspaces, &statement.name)?;
                if let Some(directory) = &statement.directory {
                    let resolves = !statement.unresolved;
                    if *declared
                        .directories
                        .entry(directory.clone())
                        .or_insert(resolves)
                        != resolves
                    {
                        return Err(format!("{directory:?} both resolves and does not"));
                    }
                }
                match statement.directory.as_deref() {
                    None if statement.existing_project || statement.unresolved => {
                        return Err(
                            "an existing project or an unresolved one needs a directory".into()
                        );
                    }
                    Some("" | "." | "..") => return Err("a directory is a name".into()),
                    Some(directory) if directory.len() > 255 => {
                        return Err("a directory name holds at most 255 bytes".into());
                    }
                    Some(directory) if directory.contains(['/', '\0']) => {
                        return Err(format!("{directory:?} is not one path component"));
                    }
                    _ => {}
                }
            }
            Step::Put(put) => {
                known(&declared.workspaces, &put.workspace)?;
                new_name(&mut declared.memories, &put.memory)?;
            }
            Step::Correct(correct) => {
                declared.live(&correct.memory)?;
                declared.corrected.insert(correct.memory.clone());
            }
            Step::Retire(retire) => {
                declared.live(&retire.memory)?;
                declared.retired.insert(retire.memory.clone());
            }
            Step::Store(StoreState::Unavailable) => {}
            Step::Store(StoreState::Behind { source }) => {
                let needed = Needed {
                    source: source.clone(),
                    operation: Operation::Find,
                };
                if self.capability.as_ref() != Some(&needed) || !declared.classed {
                    return Err(format!(
                        "a store behind on {source:?} needs the case to name Find on it and to follow \
                         the Bind that classes the case"
                    ));
                }
            }
            Step::Bind(bind) => bind.check(declared)?,
            Step::Close(close) => {
                declared.bound.remove(&close.gateway);
            }
            Step::Find(find) => {
                extra_ok(&find.extra, &FIND_FIELDS)?;
                find.expect.check(find, declared)?;
                let unnamed_empty = find.expect == FindExpect::default();
                named(&mut declared.finds, find.name.as_ref(), unnamed_empty)?;
            }
            Step::Read(read) => {
                extra_ok(&read.extra, &READ_FIELDS)?;
                read.expect.check(read, declared)?;
                let unnamed_empty = read.expect == ReadExpect::default();
                named(&mut declared.reads, read.name.as_ref(), unnamed_empty)?;
            }
        }
        Ok(())
    }
}

impl BindCall {
    fn check(&self, declared: &mut Declared) -> Result<(), String> {
        known(&declared.workspaces, &self.workspace)?;
        extra_ok(&self.extra, &BIND_FIELDS)?;
        // The workspace id the suite sends, and its directory (a root of at most 3,840 bytes and a name of at most
        // 255) with the statement, are always in range, so the placeholder leaves the directory out.
        let request = BindRequest {
            request_id: "r".into(),
            versions: self.versions.clone(),
            workspace: format!("case-0-{}", self.workspace),
            principal: self.principal.clone(),
            host_session: self.host_session.clone(),
            sources: self.sources.clone(),
            operations: self.operations.clone(),
            directory: None,
            existing_project: false,
        };
        let line = Sent {
            request,
            extra: self.extra.clone(),
        }
        .line();
        let malformed = BindExpect::Refused(Refusal::MalformedRequest);
        if decode_request(&line).is_ok() == (self.expect == malformed) {
            return Err(
                "a Bind expects malformed_request exactly when its request is malformed".into(),
            );
        }
        if let BindExpect::Bound { version } = self.expect {
            if version.is_some_and(|version| !self.versions.contains(&version)) {
                return Err("a binding's version is one of the request's".into());
            }
            if !declared.bound.insert(self.gateway.clone()) {
                return Err(format!("{:?} holds a binding already", self.gateway));
            }
            declared.classed = true;
        }
        Ok(())
    }
}

impl FindExpect {
    /// Whether the expectation holds anything that only a found answer can meet.
    pub(crate) fn expects_results(&self) -> bool {
        self.count.is_some()
            || !self.includes.is_empty()
            || !self.excludes.is_empty()
            || !self.before.is_empty()
            || self.sources.is_some()
    }

    fn check(&self, find: &FindCall, declared: &Declared) -> Result<(), String> {
        if self
            .refused
            .is_some_and(|refusal| refusal != Refusal::MalformedRequest)
        {
            return Err("Find refuses with malformed_request alone".into());
        }
        if self.refused.is_some() && self.expects_results() {
            return Err("a refused Find holds no results and no sources".into());
        }
        let ranked = self
            .before
            .iter()
            .flat_map(|(first, second)| [first, second]);
        let found: HashSet<&String> = self.includes.iter().chain(ranked).collect();
        for memory in &found {
            declared.live(memory)?;
        }
        for memory in &self.excludes {
            known(&declared.memories, memory)?;
        }
        if let Some(excluded) = self.excludes.iter().find(|memory| found.contains(memory)) {
            return Err(format!("{excluded:?} is both expected and excluded"));
        }
        if self.before.iter().any(|(first, second)| first == second) {
            return Err("a memory cannot rank ahead of itself".into());
        }
        let fewest = self.count.unwrap_or(found.len());
        if fewest < found.len() || fewest > find.limit as usize {
            return Err("the expected results cannot fit the count and the limit".into());
        }
        let named = self.sources.iter().flatten().map(|report| &report.source);
        if self.sources.is_some() && !named.eq(&find.sources) {
            return Err("the expected reports name the requested sources in order".into());
        }
        handle_of_ok(find.handle_of.as_ref(), declared)?;
        let request = FindRequest {
            request_id: "r".into(),
            handle: "h".into(),
            query: find.query.clone(),
            sources: find.sources.clone(),
            limit: find.limit,
            deadline_ms: find.deadline_ms,
            candidates: find.candidates.clone(),
        };
        let line = Sent {
            request,
            extra: find.extra.clone(),
        }
        .line();
        // A provider refuses `candidates` it does not serve, so such a Find may be refused whatever its line.
        let may_be_refused = find.candidates.is_some();
        meetable(&line, self.refused, self.expects_results(), may_be_refused)?;
        earlier(&declared.finds, self.equal_to.as_ref())
    }
}

impl ReadExpect {
    fn check(&self, read: &ReadCall, declared: &Declared) -> Result<(), String> {
        if self
            .refused
            .is_some_and(|refusal| refusal != Refusal::MalformedRequest)
        {
            return Err("Read refuses with malformed_request alone".into());
        }
        if self.refused.is_some() && self.outcome.is_some() {
            return Err("a refused Read holds no outcome".into());
        }
        if let KeyRef::First(memory) | KeyRef::Latest(memory) = &read.key {
            known(&declared.memories, memory)?;
        }
        match (self.outcome, &self.memory) {
            (Some(ReadWord::Content), Some(memory)) => {
                declared.live(memory)?;
                let current = read.key == KeyRef::Latest(memory.clone())
                    || (read.key == KeyRef::First(memory.clone())
                        && !declared.corrected.contains(memory));
                if !current {
                    return Err("content names the memory read at its latest pair".into());
                }
            }
            // A pair answers `changed` for its own memory only once a correction has moved it on.
            (Some(ReadWord::Changed), Some(memory)) => {
                declared.live(memory)?;
                if read.key != KeyRef::First(memory.clone()) || !declared.corrected.contains(memory)
                {
                    return Err("changed names a corrected memory read at its first pair".into());
                }
            }
            (Some(ReadWord::Content | ReadWord::Changed), None) | (_, Some(_)) => {
                return Err("content and changed name a memory, and no other outcome does".into());
            }
            _ => {}
        }
        handle_of_ok(read.handle_of.as_ref(), declared)?;
        let request = ReadRequest {
            request_id: "r".into(),
            handle: "h".into(),
            source: read.source.clone(),
            key: "k".into(),
            revision: 0,
            deadline_ms: read.deadline_ms,
        };
        let line = Sent {
            request,
            extra: read.extra.clone(),
        }
        .line();
        meetable(&line, self.refused, self.outcome.is_some(), false)?;
        earlier(&declared.reads, self.equal_to.as_ref())
    }
}

/// A call's line, with placeholder ids, that the contract's decoding refuses can meet a refusal alone; one it
/// accepts can meet no refusal, unless the provider may refuse it for its capabilities.
fn meetable(
    line: &[u8],
    refused: Option<Refusal>,
    answered: bool,
    may_be_refused: bool,
) -> Result<(), String> {
    match (decode_request(line).is_ok(), refused) {
        (false, None) if answered => {
            Err("the call's request is malformed, so it is refused".into())
        }
        (true, Some(_)) if !may_be_refused => Err("the call's request is well formed".into()),
        _ => Ok(()),
    }
}

/// A call's handle may come from another gateway only while that gateway is expected to hold a binding.
fn handle_of_ok(gateway: Option<&String>, declared: &Declared) -> Result<(), String> {
    gateway.map_or(Ok(()), |gateway| known(&declared.bound, gateway))
}

fn new_name(names: &mut HashSet<String>, name: &str) -> Result<(), String> {
    if names.insert(name.to_owned()) {
        Ok(())
    } else {
        Err(format!("{name:?} is declared twice"))
    }
}

/// Declares a call's name; an unnamed call must expect something of its answer.
fn named(names: &mut HashSet<String>, name: Option<&String>, empty: bool) -> Result<(), String> {
    match name {
        Some(name) => new_name(names, name),
        None if empty => Err("an unnamed call expects nothing of its answer".into()),
        None => Ok(()),
    }
}

fn known(names: &HashSet<String>, name: &str) -> Result<(), String> {
    if names.contains(name) {
        Ok(())
    } else {
        Err(format!("{name:?} is not declared before this step"))
    }
}

fn earlier(names: &HashSet<String>, name: Option<&String>) -> Result<(), String> {
    name.map_or(Ok(()), |name| known(names, name))
}

fn extra_ok(extra: &Map<String, Value>, fields: &[&str]) -> Result<(), String> {
    match extra
        .keys()
        .find(|member| fields.contains(&member.as_str()))
    {
        Some(member) => Err(format!(
            "{member:?} is a field of the request, not an extra member"
        )),
        None => Ok(()),
    }
}
