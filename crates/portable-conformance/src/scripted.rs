//! The scripted provider: a provider of the contract that keeps a case's statements in memory and answers Bind,
//! Find and Read by the contract's rules, with no daemon and no harness.
//!
//! It serves every case of the release, the `stale` cases among them: beside the workspace's memory it lists
//! [`DERIVED_SOURCE`], a copy of that memory served from derived state, which a case puts behind its records.
//! It differs from a real build where the contract is silent: its keys have another shape, and its revisions
//! start above 1 and skip numbers. It serves no write of the contract; `seed` is its test path, and nothing it
//! holds outlives the process.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::Read as _;
use std::time::{SystemTime, UNIX_EPOCH};

use portable_contract::{
    BindAnswer, BindBody, BindRequest, BindingScope, Capability, Coverage, FindAnswer, FindBody,
    FindRequest, FindResult, Freshness, Gap, MAX_LINEAGE_BYTES, MAX_SOURCE_KIND_BYTES,
    MAX_TEXT_FIELD_BYTES, Malformed, Operation, Provenance, RankEntry, ReadAnswer, ReadBody,
    ReadOutcome, ReadRequest, Refusal, Request, SERVED_VERSIONS, Scope, SourceReport,
    choose_version, decode_request, expired, query_terms, rank,
};

use crate::provider::{
    MEMORY_SOURCE, Memory, Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored,
};

/// A source served from derived state: a copy of the workspace's memory that Find searches. While a case holds the
/// copy behind the records, it answers `stale` to a binding whose own records the copy no longer matches.
pub const DERIVED_SOURCE: &str = "derived";

/// The rows of a binding's memory one Find reads, unless the case sets its own bound.
const DEFAULT_SCAN_BOUND: usize = 131_072;

/// The root under which the case's directories stand. The provider makes no file: a directory exists where a
/// workspace statement says it does.
const ROOT: &str = "/scripted";

/// The base of the revisions the provider gives.
const REVISION_BASE: u64 = 100_003;
/// The difference between the revisions that two consecutive values of the store's count give.
const REVISION_STEP: u64 = 7;

/// The scripted provider. A fresh store opens for each case, and each gateway holds at most one binding.
#[derive(Debug)]
pub struct ScriptedProvider {
    capabilities: Vec<Capability>,
    store: Store,
}

/// The memory a workspace reaches: its own, or the memory of the existing project at a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Owner {
    Workspace(String),
    Project(String),
}

#[derive(Debug, Clone)]
struct Row {
    owner: Owner,
    key: String,
    /// The store gives revisions in increasing order, so a higher revision is also a newer row.
    revision: u64,
    memory: Memory,
    live: bool,
}

#[derive(Debug)]
struct Binding {
    handle: String,
    owner: Owner,
    request: BindRequest,
}

#[derive(Debug, Default)]
struct Store {
    scan_bound: usize,
    owners: HashMap<String, Owner>,
    /// The directories a workspace statement made exist.
    directories: HashSet<String>,
    rows: Vec<Row>,
    /// How many keys and revisions the store has given.
    given: u64,
    gateways: HashMap<String, Binding>,
    unavailable: bool,
    /// The rows as the derived state holds them while it is behind.
    behind: Option<Vec<Row>>,
}

impl ScriptedProvider {
    /// A provider that lists Find and Read on `memory` and Find on [`DERIVED_SOURCE`].
    #[must_use]
    pub fn new() -> Self {
        let derived = Capability {
            source: DERIVED_SOURCE.into(),
            operations: vec![Operation::Find],
            candidates: false,
        };
        Self::listing(vec![memory_capability(), derived])
    }

    /// A provider whose Bind answer leaves out [`DERIVED_SOURCE`], as a real build of release 1 does; the
    /// `stale` cases are not served on it.
    #[must_use]
    pub fn without_derived_source() -> Self {
        Self::listing(vec![memory_capability()])
    }

    fn listing(capabilities: Vec<Capability>) -> Self {
        Self {
            capabilities,
            store: Store::opened(DEFAULT_SCAN_BOUND),
        }
    }

    fn lists(&self, source: &str, operation: Operation) -> bool {
        self.capabilities.iter().any(|capability| {
            capability.source == source && capability.operations.contains(&operation)
        })
    }

    /// The binding the gateway holds, when the request names its handle.
    fn binding(&self, gateway: &str, handle: &str) -> Option<&Binding> {
        (self.store.gateways.get(gateway)).filter(|binding| binding.handle == handle)
    }

    /// Whether the binding serves the operation on the source: the host allowed both, and the provider lists them.
    fn serves(&self, binding: &Binding, source: &str, operation: Operation) -> bool {
        binding.request.allows(operation)
            && binding
                .request
                .sources
                .iter()
                .any(|allowed| allowed == source)
            && self.lists(source, operation)
    }

    /// The next value of the store's count, which keys and revisions share so that each skips numbers.
    fn give(&mut self) -> u64 {
        self.store.given += 1;
        self.store.given
    }

    fn revision(&mut self) -> u64 {
        REVISION_BASE + REVISION_STEP * self.give()
    }

    /// The source's coverage, and the binding's rows of the source read up to the scan bound.
    fn scan(&self, binding: &Binding, source: &str, query: &str) -> (Coverage, Vec<&Row>) {
        let behind = self
            .store
            .behind
            .as_ref()
            .filter(|_| source == DERIVED_SOURCE);
        // Freshness rests on the binding's own rows alone: the copy is stale where they differ from it.
        let own = |rows: &'_ [Row]| -> Vec<(String, u64)> {
            (rows.iter())
                .filter(|row| row.visible_to(&binding.owner))
                .map(|row| (row.key.clone(), row.revision))
                .collect()
        };
        let freshness = if behind.is_some_and(|copy| own(copy) != own(&self.store.rows)) {
            Freshness::Stale
        } else {
            Freshness::Current
        };
        // A query with no term matches nothing, so the scan reads no row.
        if query_terms(query).is_empty() {
            return (Coverage::Complete { freshness }, Vec::new());
        }
        if self.store.unavailable {
            return (Coverage::Unavailable, Vec::new());
        }
        // A copy behind its records still never returns a record hidden since it was taken.
        let now_visible: HashSet<&str> = (self.store.rows.iter())
            .filter(|row| row.visible_to(&binding.owner))
            .map(|row| row.key.as_str())
            .collect();
        let rows = behind.unwrap_or(&self.store.rows);
        let mut visible = (rows.iter())
            .filter(|row| row.visible_to(&binding.owner) && now_visible.contains(row.key.as_str()));
        let read = visible.by_ref().take(self.store.scan_bound).collect();
        let coverage = if visible.next().is_some() {
            Coverage::Partial {
                gap: Gap::ScanBound,
                freshness,
            }
        } else {
            Coverage::Complete { freshness }
        };
        (coverage, read)
    }

    fn row(&mut self, key: &str, revision: u64) -> Result<&mut Row, ProviderError> {
        (self.store.rows.iter_mut())
            .find(|row| row.live && row.key == key && row.revision == revision)
            .ok_or_else(|| ProviderError(format!("no live memory holds {key:?} at {revision}")))
    }
}

impl Default for ScriptedProvider {
    fn default() -> Self {
        Self::new()
    }
}

fn memory_capability() -> Capability {
    Capability {
        source: MEMORY_SOURCE.into(),
        operations: vec![Operation::Find, Operation::Read],
        candidates: false,
    }
}

impl Row {
    /// Whether a binding of the owner may see the row, and every field of it lies within the contract's bounds.
    fn visible_to(&self, owner: &Owner) -> bool {
        let content = &self.memory.content;
        self.live
            && self.owner == *owner
            && [&content.category, &content.summary, &content.rationale]
                .iter()
                .all(|text| text.len() <= MAX_TEXT_FIELD_BYTES)
            && self.memory.writer.len() <= MAX_SOURCE_KIND_BYTES
            && self.memory.lineage.len() <= MAX_LINEAGE_BYTES
    }
}

/// The request the line decodes to, or the request id a refusal echoes.
fn decode(line: &[u8]) -> Result<Request, Option<String>> {
    decode_request(line).map_err(|Malformed { request_id }| request_id)
}

impl Owner {
    /// The memory a workspace reaches: the project's where the workspace is stated to be the existing project at
    /// its directory, else its own. A directory with no such statement identifies nothing.
    fn of(workspace: &str, directory: Option<&String>, existing_project: bool) -> Self {
        match directory {
            Some(directory) if existing_project => Self::Project(directory.clone()),
            _ => Self::Workspace(workspace.to_owned()),
        }
    }
}

impl Store {
    fn opened(scan_bound: usize) -> Self {
        Self {
            scan_bound,
            ..Self::default()
        }
    }
}

/// 256 bits drawn from the operating system's random source, the Unix random device, independent of Bind's
/// inputs, written as 64 hexadecimal digits.
fn random_handle() -> Result<String, ProviderError> {
    let mut bits = [0_u8; 32];
    (File::open("/dev/urandom").and_then(|mut source| source.read_exact(&mut bits)))
        .map_err(|error| ProviderError(format!("the random source failed: {error}")))?;
    Ok(bits.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn now_ms() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| {
        u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
    })
}

impl Provider for ScriptedProvider {
    fn build_identity(&self) -> String {
        concat!("scripted-provider-", env!("CARGO_PKG_VERSION")).into()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.store = Store::opened(scan_bound.map_or(DEFAULT_SCAN_BOUND, |bound| bound as usize));
        Ok(Opened { root: ROOT.into() })
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        match statement {
            Statement::Workspace {
                workspace,
                directory,
                existing_project,
                resolves,
            } => {
                let owner = Owner::of(workspace, directory.as_ref(), *existing_project);
                if *resolves {
                    self.store.directories.extend(directory.clone());
                }
                self.store.owners.insert(workspace.clone(), owner);
                Ok(None)
            }
            Statement::Put { workspace, memory } => {
                let owner = (self.store.owners.get(workspace).cloned())
                    .ok_or_else(|| ProviderError(format!("no statement names {workspace:?}")))?;
                let key = format!("scripted/{}", self.give());
                let revision = self.revision();
                self.store.rows.push(Row {
                    owner,
                    key: key.clone(),
                    revision,
                    memory: memory.clone(),
                    live: true,
                });
                Ok(Some(Stored { key, revision }))
            }
            Statement::Correct {
                key,
                revision,
                summary,
                rationale,
            } => {
                let corrected = self.revision();
                let row = self.row(key, *revision)?;
                row.revision = corrected;
                row.memory.content.summary.clone_from(summary);
                row.memory.content.rationale.clone_from(rationale);
                Ok(Some(Stored {
                    key: key.clone(),
                    revision: corrected,
                }))
            }
            Statement::Retire { key, revision } => {
                self.row(key, *revision)?.live = false;
                Ok(None)
            }
        }
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        match state {
            StoreState::Unavailable => self.store.unavailable = true,
            StoreState::Behind { source }
                if source == DERIVED_SOURCE && self.lists(source, Operation::Find) =>
            {
                self.store.behind = Some(self.store.rows.clone());
            }
            StoreState::Behind { source } => {
                return Err(ProviderError(format!(
                    "{source:?} is no source this provider serves from derived state"
                )));
            }
        }
        Ok(())
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let request = match decode(&sent.line()) {
            Ok(Request::Bind(request)) => request,
            Ok(_) => {
                return Err(ProviderError(
                    "a Bind line decoded as another request".into(),
                ));
            }
            Err(request_id) => {
                let body = BindBody::Refused {
                    refusal: Refusal::MalformedRequest,
                    versions: None,
                };
                return Ok(BindAnswer { request_id, body });
            }
        };
        let request_id = Some(request.request_id.clone());
        let refused = |refusal, versions| {
            let body = BindBody::Refused { refusal, versions };
            Ok(BindAnswer {
                request_id: request_id.clone(),
                body,
            })
        };
        if self.store.gateways.contains_key(gateway) {
            return refused(Refusal::AlreadyBound, None);
        }
        let Some(version) = choose_version(&request.versions, SERVED_VERSIONS) else {
            return refused(Refusal::UnsupportedVersion, Some(SERVED_VERSIONS.to_vec()));
        };
        let owner = Owner::of(
            &request.workspace,
            request.directory.as_ref(),
            request.existing_project,
        );
        if let Owner::Project(directory) = &owner
            && !self.store.directories.contains(directory)
        {
            return refused(Refusal::DirectoryUnresolved, None);
        }
        if self.store.unavailable {
            return refused(Refusal::DaemonUnreachable, None);
        }
        let handle = random_handle()?;
        let scope = BindingScope {
            workspace: request.workspace.clone(),
            principal: request.principal.clone(),
        };
        let binding = Binding {
            handle: handle.clone(),
            owner,
            request,
        };
        self.store.gateways.insert(gateway.to_owned(), binding);
        let body = BindBody::Bound {
            version,
            handle,
            capabilities: self.capabilities.clone(),
            scope,
        };
        Ok(BindAnswer { request_id, body })
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let now = now_ms();
        let refused = |request_id| {
            let body = FindBody::Refused {
                refusal: Refusal::MalformedRequest,
            };
            Ok(FindAnswer { request_id, body })
        };
        let request = match decode(&sent.line()) {
            Ok(Request::Find(request)) => request,
            Ok(_) => {
                return Err(ProviderError(
                    "a Find line decoded as another request".into(),
                ));
            }
            Err(request_id) => return refused(request_id),
        };
        // No source of this provider takes candidates, so the ranges step refuses them before the handle.
        if request.candidates.is_some() {
            return refused(Some(request.request_id));
        }
        let binding = self.binding(gateway, &request.handle);
        let mut scanned = Vec::new();
        let mut sources = Vec::new();
        for source in &request.sources {
            let coverage = match binding {
                Some(binding) if self.serves(binding, source, Operation::Find) => {
                    let (coverage, rows) = self.scan(binding, source, &request.query);
                    scanned.extend(rows.into_iter().map(|row| (source.as_str(), row)));
                    coverage
                }
                _ => Coverage::Denied,
            };
            let source = source.clone();
            sources.push(SourceReport { source, coverage });
        }
        // The expiry rule runs ahead of the ranking, so an expired memory never takes a place at the cut.
        scanned.retain(|(_, row)| {
            let content = &row.memory.content;
            !expired(&content.category, &content.summary, now)
        });
        let texts: Vec<String> = (scanned.iter())
            .map(|(_, row)| {
                format!(
                    "{}\n{}",
                    row.memory.content.summary, row.memory.content.rationale
                )
            })
            .collect();
        let entries: Vec<RankEntry<'_>> = (scanned.iter().zip(&texts))
            .map(|((_, row), text)| RankEntry {
                text,
                recency: row.revision,
                id: row.key.as_bytes(),
            })
            .collect();
        let results = rank(&request.query, request.limit as usize, &entries)
            .into_iter()
            .map(|position| {
                let (source, row) = scanned[position];
                FindResult {
                    source: source.to_owned(),
                    key: row.key.clone(),
                    revision: row.revision,
                    label: None,
                }
            })
            .collect();
        let body = FindBody::Found { results, sources };
        Ok(FindAnswer {
            request_id: Some(request.request_id),
            body,
        })
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let request = match decode(&sent.line()) {
            Ok(Request::Read(request)) => request,
            Ok(_) => {
                return Err(ProviderError(
                    "a Read line decoded as another request".into(),
                ));
            }
            Err(request_id) => {
                let body = ReadBody::Refused {
                    refusal: Refusal::MalformedRequest,
                };
                return Ok(ReadAnswer { request_id, body });
            }
        };
        // `denied` is decided from the binding alone, before any row is looked at.
        let binding = self
            .binding(gateway, &request.handle)
            .filter(|binding| self.serves(binding, &request.source, Operation::Read));
        let outcome = match binding {
            None => ReadOutcome::Denied,
            Some(_) if self.store.unavailable => ReadOutcome::Unavailable,
            Some(binding) => {
                let found = (self.store.rows.iter())
                    .find(|row| row.key == request.key && row.visible_to(&binding.owner));
                match found {
                    None => ReadOutcome::Missing,
                    Some(row) if row.revision == request.revision => ReadOutcome::Content {
                        revision: row.revision,
                        content: row.memory.content.clone(),
                        provenance: Provenance {
                            source_kind: row.memory.writer.clone(),
                            lineage: row.memory.lineage.clone(),
                            label: None,
                            scope: Scope::Workspace,
                        },
                    },
                    Some(row) => ReadOutcome::Changed {
                        key: row.key.clone(),
                        revision: row.revision,
                    },
                }
            }
        };
        Ok(ReadAnswer {
            request_id: Some(request.request_id),
            body: ReadBody::Answered(outcome),
        })
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.store.gateways.remove(gateway);
        Ok(())
    }
}
