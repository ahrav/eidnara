//! Ten defects of a provider, each planted over the scripted provider by a wrapper that changes one request or one
//! answer, as `crates/daemon/tests/portable_gateway/planted.rs` plants the tree's own twelve. Each is of a class that one
//! change of `outside_h392` aims at, and each was written before any run said which of them the case files show as they
//! stand. The wrapper keeps what it needs of the statements and the Binds it has seen.

use std::collections::{HashMap, HashSet};

use portable_conformance::{ScriptedProvider, Statement, Stored};
use portable_contract::{BindRequest, FindBody, FindRequest, MemoryContent, ReadBody};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// Each second Find of a binding answers its results in the opposite order, where the contract has equal records,
    /// query and limit give equal results in equal order.
    UnstableOrder,
    /// A binding of a workspace, principal and host session that was bound before, since the store's last restart,
    /// answers a Read of a pair as the first Read of that pair answered: a session's cache that outlives its binding.
    SessionReuse,
    /// The limit is cut ahead of the workspace: where a record of another workspace holds a term of the query, a Find
    /// of `memory` whose results reach its limit leaves out the last.
    NeighbourTakesAPlace,
    /// A Bind is served by the first workspace stated whose id is the opening of the Bind's own id.
    PrefixScope,
    /// A Find is answered what the Find just ahead of it was answered, where both hold the same query, limit and
    /// sources and no other call stands between: a cache whose key lacks the binding.
    QueryCache,
    /// The reports of a Find stand in the order of the sources' names, not in the request's.
    SourcesOrder,
    /// A binding allows `find` only where it stands first in Bind's `operations`, and `read` only where it stands
    /// second, or first of one.
    PositionalOperations,
    /// A query with a space at an end, or with two in a row, is taken to hold no term.
    SpaceTerm,
    /// A query that holds a word twice ranks its first two results in the opposite order: it scores a word by its
    /// count in the query.
    RepeatedTerm,
    /// A record whose category and texts an earlier record of another workspace holds is left out of every Find: a
    /// store that keeps equal bytes once.
    TwinDedup,
    /// No defect: the wrapper alone.
    None,
}

pub const FAULTS: [Fault; 10] = [
    Fault::UnstableOrder,
    Fault::SessionReuse,
    Fault::NeighbourTakesAPlace,
    Fault::PrefixScope,
    Fault::QueryCache,
    Fault::SourcesOrder,
    Fault::PositionalOperations,
    Fault::SpaceTerm,
    Fault::RepeatedTerm,
    Fault::TwinDedup,
];

/// A record as a statement left it: the project it lies in, its text, and its place among the writes.
struct Record {
    project: String,
    content: MemoryContent,
    at: u64,
    live: bool,
}

/// The query, the limit and the sources of a Find.
type Asked = (String, u32, Vec<String>);
/// A workspace, a principal and a host session.
type Session = (String, String, String);
/// A session's Binds since the store's last restart, and what each pair was first read as in it.
type Held = (u32, HashMap<(String, u64), ReadBody>);

/// The scripted provider with one planted fault, and what the wrapper keeps to plant it.
pub struct Faulty {
    pub(super) inner: ScriptedProvider,
    pub(super) fault: Fault,
    /// The workspace ids in the order of their statements, and the project of each: its directory where the statement
    /// maps an existing project, else its own id.
    pub(super) stated: Vec<String>,
    projects: HashMap<String, String>,
    records: HashMap<String, Record>,
    writes: u64,
    /// The Bind that bound each gateway, as the case sent it, and the gateways that sent a `reach`.
    pub(super) bound: HashMap<String, BindRequest>,
    pub(super) reached: HashSet<String>,
    /// The Finds that each gateway's binding has answered.
    finds: HashMap<String, u64>,
    /// For each session since the store's last restart, its Binds and what each pair was first read as.
    pub(super) sessions: HashMap<Session, Held>,
    pub(super) last_find: Option<(Asked, FindBody)>,
}

impl Faulty {
    pub fn new(inner: ScriptedProvider, fault: Fault) -> Self {
        Self {
            inner,
            fault,
            stated: Vec::new(),
            projects: HashMap::new(),
            records: HashMap::new(),
            writes: 0,
            bound: HashMap::new(),
            reached: HashSet::new(),
            finds: HashMap::new(),
            sessions: HashMap::new(),
            last_find: None,
        }
    }

    /// Forgets the case that ended.
    pub(super) fn opened(&mut self) {
        self.stated.clear();
        self.projects.clear();
        self.records.clear();
        self.writes = 0;
        self.bound.clear();
        self.reached.clear();
        self.finds.clear();
        self.sessions.clear();
        self.last_find = None;
    }

    /// Takes in a statement that the scripted provider has applied.
    pub(super) fn seeded(&mut self, statement: &Statement, stored: Option<&Stored>) {
        self.last_find = None;
        self.writes += 1;
        let at = self.writes;
        match statement {
            Statement::Workspace {
                workspace,
                directory,
                existing_project,
                ..
            } => {
                let mapped = directory.clone().filter(|_| *existing_project);
                (self.projects).insert(
                    workspace.clone(),
                    mapped.unwrap_or_else(|| workspace.clone()),
                );
                self.stated.push(workspace.clone());
            }
            Statement::Put { workspace, memory } => {
                let project = self.projects.get(workspace).unwrap_or(workspace).clone();
                let content = memory.content.clone();
                if let Some(stored) = stored {
                    let record = Record {
                        project,
                        content,
                        at,
                        live: true,
                    };
                    self.records.insert(stored.key.clone(), record);
                }
            }
            Statement::Correct {
                key,
                summary,
                rationale,
                ..
            } => {
                if let Some(record) = self.records.get_mut(key) {
                    record.content.summary.clone_from(summary);
                    record.content.rationale.clone_from(rationale);
                    record.at = at;
                }
            }
            Statement::Retire { key, .. }
            | Statement::Erase { key, .. }
            | Statement::Hide { key, .. } => {
                if let Some(record) = self.records.get_mut(key) {
                    record.live = false;
                }
            }
            Statement::Delete { workspace } => {
                let project = self.projects.get(workspace).unwrap_or(workspace).clone();
                let of_it = self
                    .records
                    .values_mut()
                    .filter(|record| record.project == project);
                of_it.for_each(|record| record.live = false);
            }
            Statement::Caution { .. } => {}
        }
    }

    fn project_of(&self, gateway: &str) -> Option<String> {
        let bind = self.bound.get(gateway)?;
        let mapped = bind.directory.clone().filter(|_| bind.existing_project);
        Some(mapped.unwrap_or_else(|| bind.workspace.clone()))
    }

    /// Changes the results and the reports of a Find that the scripted provider answered, as the fault has it.
    pub(super) fn found(&mut self, gateway: &str, request: &FindRequest, body: &mut FindBody) {
        let count = self.finds.entry(gateway.to_owned()).or_default();
        *count += 1;
        let second = count.is_multiple_of(2);
        let FindBody::Found { results, sources } = body else {
            return;
        };
        let words = || request.query.split(' ').filter(|word| !word.is_empty());
        let lowered: Vec<String> = words().map(str::to_ascii_lowercase).collect();
        match self.fault {
            Fault::UnstableOrder if second => results.reverse(),
            Fault::SourcesOrder => sources.sort_by(|one, other| one.source.cmp(&other.source)),
            Fault::RepeatedTerm => {
                let twice =
                    (lowered.iter().enumerate()).any(|(at, word)| lowered[..at].contains(word));
                if twice && results.len() > 1 {
                    results.swap(0, 1);
                }
            }
            Fault::NeighbourTakesAPlace => {
                let own = self.project_of(gateway);
                let holds = |record: &Record| {
                    let texts = [&record.content.summary, &record.content.rationale];
                    let texts = texts.map(|text| text.to_ascii_lowercase());
                    lowered
                        .iter()
                        .any(|word| texts.iter().any(|text| text.contains(word.as_str())))
                };
                let beside = |record: &Record| record.live && Some(&record.project) != own.as_ref();
                let neighbour = self
                    .records
                    .values()
                    .any(|record| beside(record) && holds(record));
                let of_memory = request.sources == ["memory"] && !self.reached.contains(gateway);
                if of_memory && neighbour && results.len() == request.limit as usize {
                    results.pop();
                }
            }
            Fault::TwinDedup => {
                let records = &self.records;
                let kept_once = |key: &String| {
                    let earlier = |mine: &Record, other: &Record| {
                        other.project != mine.project
                            && other.at < mine.at
                            && other.content == mine.content
                    };
                    (records.get(key))
                        .is_some_and(|mine| records.values().any(|other| earlier(mine, other)))
                };
                results.retain(|result| !kept_once(&result.key));
            }
            _ => {}
        }
    }
}
