//! A stub provider for the suite's own tests: it keeps statements in memory and answers Bind, Find and Read by
//! the contract's rules, closely enough for the sample cases. The keys, handles and revisions it issues are
//! recorded, so a test can show that no case file holds one.

use std::collections::HashMap;

use portable_conformance::{
    Memory, Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, BindingScope, Capability, Coverage, FindAnswer, FindBody,
    FindRequest, FindResult, Freshness, Gap, MemoryContent, Operation, Provenance, ReadAnswer,
    ReadBody, ReadOutcome, ReadRequest, Refusal, SERVED_VERSIONS, Scope, SourceReport,
    choose_version,
};

pub const BUILD: &str = "stub-build-1";

/// The capabilities the stub lists on the run's Bind with this number, counted from 0.
pub type Listing = fn(usize) -> Vec<Capability>;

/// Find and Read on `memory`, and nothing on the derived source.
pub fn memory_only(_bind: usize) -> Vec<Capability> {
    vec![capability("memory")]
}

pub fn capability(source: &str) -> Capability {
    Capability {
        source: source.into(),
        operations: vec![Operation::Find, Operation::Read],
        candidates: false,
    }
}

pub struct Stub {
    listing: Listing,
    binds: usize,
    /// Every call of the interface, `build_identity` aside.
    pub calls: usize,
    pub issued_keys: Vec<String>,
    pub issued_handles: Vec<String>,
    pub issued_revisions: Vec<u64>,
    scan_bound: Option<u32>,
    /// A workspace's scope: its existing project's directory, or its own id.
    scopes: HashMap<String, String>,
    rows: Vec<Row>,
    gateways: HashMap<String, Binding>,
    unavailable: bool,
    behind: Option<String>,
    /// A wrong provider for the isolation case: every binding sees every workspace's rows.
    pub leaky: bool,
    /// A wrong provider for the scan-bound case: it reads every row whatever the bound.
    pub unbounded: bool,
    /// A wrong provider for every case: its answers carry another request id than the one sent.
    pub wrong_id: bool,
    /// A wrong provider for the ranking case: it ranks the results the wrong way round.
    pub reversed: bool,
    /// A wrong provider for the correction case: it answers content at any revision the caller holds.
    pub any_revision: bool,
    /// A wrong provider for the restart case: closing a gateway loses the store's rows.
    pub forgets_on_close: bool,
    /// A wrong provider for the isolation case's Reads: a Read sees every workspace's rows.
    pub leaky_reads: bool,
    /// A wrong provider for provenance: a Read answers another lineage than the writer chose.
    pub wrong_lineage: bool,
    /// A wrong provider for provenance: a Read answers another source kind than the writer.
    pub wrong_source_kind: bool,
    /// A wrong provider for provenance: a Read answers a scope word this crate does not know.
    pub foreign_scope: bool,
    /// A wrong provider for the principal: the binding's scope names another principal.
    pub wrong_principal: bool,
    /// A wrong provider for Bind's other refusals: `already_bound` comes with served versions.
    pub versions_on_refusal: bool,
    /// A wrong provider for retirement: a Find still returns a retired memory.
    pub finds_retired: bool,
    /// The directories a workspace statement asked to leave absent.
    unresolved: Vec<String>,
    /// A wrong provider for Bind: `unsupported_version` lists the request's own versions as served.
    pub overlapping_versions: bool,
    /// A wrong provider for ranking: a Find answers each result one revision ahead of its record.
    pub results_ahead: bool,
    /// A wrong provider for content: a Read answers another summary than the record holds.
    pub wrong_summary: bool,
    /// A wrong provider for `changed`: it names a revision one ahead of the record's.
    pub changed_ahead: bool,
    /// A wrong provider for Bind: the binding's version is one the request did not offer.
    pub unoffered_version: bool,
    /// A wrong provider for the result bounds: a Find adds a result of a source nobody asked for.
    pub foreign_result: bool,
    /// A wrong provider for Bind: `unsupported_version` comes without the served versions.
    pub unlisted_versions: bool,
    /// Every request id the stub received, in order.
    pub received_ids: Vec<String>,
}

struct Row {
    scope: String,
    key: String,
    revision: u64,
    memory: Memory,
    live: bool,
}

struct Binding {
    handle: String,
    scope: String,
    request: BindRequest,
    listed: Vec<Capability>,
}

impl Stub {
    pub fn new(listing: Listing) -> Self {
        Self {
            listing,
            binds: 0,
            calls: 0,
            issued_keys: Vec::new(),
            issued_handles: Vec::new(),
            issued_revisions: Vec::new(),
            scan_bound: None,
            scopes: HashMap::new(),
            rows: Vec::new(),
            gateways: HashMap::new(),
            unavailable: false,
            behind: None,
            leaky: false,
            unbounded: false,
            wrong_id: false,
            reversed: false,
            any_revision: false,
            forgets_on_close: false,
            leaky_reads: false,
            wrong_lineage: false,
            wrong_source_kind: false,
            foreign_scope: false,
            wrong_principal: false,
            versions_on_refusal: false,
            finds_retired: false,
            overlapping_versions: false,
            results_ahead: false,
            wrong_summary: false,
            changed_ahead: false,
            unoffered_version: false,
            unresolved: Vec::new(),
            foreign_result: false,
            unlisted_versions: false,
            received_ids: Vec::new(),
        }
    }

    /// A revision no earlier statement was given; revisions skip numbers, as a provider's may.
    fn revision(&mut self) -> u64 {
        let revision = 7001 + 13 * self.issued_revisions.len() as u64;
        self.issued_revisions.push(revision);
        revision
    }

    fn row(&mut self, key: &str) -> Result<&mut Row, ProviderError> {
        self.rows
            .iter_mut()
            .find(|row| row.key == key)
            .ok_or_else(|| ProviderError(format!("no row holds the key {key:?}")))
    }

    fn answered_id(&mut self, sent: &str) -> String {
        self.received_ids.push(sent.to_owned());
        if self.wrong_id {
            format!("{sent}-other")
        } else {
            sent.to_owned()
        }
    }

    /// The binding a request names, when its handle is the gateway's and the binding allows the operation.
    fn binding(&self, gateway: &str, handle: &str, operation: Operation) -> Option<&Binding> {
        self.gateways
            .get(gateway)
            .filter(|binding| binding.handle == handle && binding.request.allows(operation))
    }
}

impl Binding {
    fn serves(&self, source: &str, operation: Operation) -> bool {
        self.request.sources.iter().any(|allowed| allowed == source)
            && self.listed.iter().any(|capability| {
                capability.source == source && capability.operations.contains(&operation)
            })
    }
}

fn scope_of(workspace: &str, directory: Option<&String>, existing_project: bool) -> String {
    match directory {
        Some(directory) if existing_project => format!("project {directory}"),
        _ => format!("workspace {workspace}"),
    }
}

impl Provider for Stub {
    fn build_identity(&self) -> String {
        BUILD.into()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.calls += 1;
        self.scan_bound = scan_bound;
        self.scopes.clear();
        self.rows.clear();
        self.gateways.clear();
        self.unresolved.clear();
        self.unavailable = false;
        self.behind = None;
        Ok(Opened {
            root: "/stub/root".into(),
        })
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.calls += 1;
        match statement {
            Statement::Workspace {
                workspace,
                directory,
                existing_project,
                resolves,
            } => {
                if !resolves {
                    self.unresolved.extend(directory.clone());
                }
                let scope = scope_of(workspace, directory.as_ref(), *existing_project);
                self.scopes.insert(workspace.clone(), scope);
                Ok(None)
            }
            Statement::Put { workspace, memory } => {
                let key = format!("stub-key-{}", self.issued_keys.len());
                self.issued_keys.push(key.clone());
                let revision = self.revision();
                self.rows.push(Row {
                    scope: self.scopes[workspace].clone(),
                    key: key.clone(),
                    revision,
                    memory: memory.clone(),
                    live: true,
                });
                Ok(Some(Stored { key, revision }))
            }
            Statement::Correct {
                key,
                summary,
                rationale,
                ..
            } => {
                let revision = self.revision();
                let row = self.row(key)?;
                row.revision = revision;
                row.memory.content.summary.clone_from(summary);
                row.memory.content.rationale.clone_from(rationale);
                Ok(Some(Stored {
                    key: key.clone(),
                    revision,
                }))
            }
            Statement::Retire { key, .. } => {
                self.row(key)?.live = false;
                Ok(None)
            }
        }
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.calls += 1;
        match state {
            StoreState::Unavailable => self.unavailable = true,
            StoreState::Behind { source } => self.behind = Some(source.clone()),
        }
        Ok(())
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.calls += 1;
        let request = &sent.request;
        let request_id = self.answered_id(&request.request_id);
        let answer = |body| BindAnswer {
            request_id: Some(request_id.clone()),
            body,
        };
        let refused = |refusal, versions| answer(BindBody::Refused { refusal, versions });
        if !sent.extra.is_empty() {
            return Ok(refused(Refusal::MalformedRequest, None));
        }
        if self.gateways.contains_key(gateway) {
            let versions = self.versions_on_refusal.then(|| SERVED_VERSIONS.to_vec());
            return Ok(refused(Refusal::AlreadyBound, versions));
        }
        let Some(version) = choose_version(&request.versions, SERVED_VERSIONS) else {
            let mut served = (!self.unlisted_versions).then(|| SERVED_VERSIONS.to_vec());
            if self.overlapping_versions {
                served = Some(request.versions.clone());
            }
            return Ok(refused(Refusal::UnsupportedVersion, served));
        };
        let handle = format!("stub-handle-{}", self.issued_handles.len());
        self.issued_handles.push(handle.clone());
        let listed = (self.listing)(self.binds);
        self.binds += 1;
        let mapped = request.existing_project == Some(true);
        if mapped
            && request
                .directory
                .as_ref()
                .is_some_and(|d| self.unresolved.contains(d))
        {
            return Ok(refused(Refusal::DirectoryUnresolved, None));
        }
        let binding = Binding {
            handle: handle.clone(),
            scope: scope_of(&request.workspace, request.directory.as_ref(), mapped),
            request: request.clone(),
            listed: listed.clone(),
        };
        self.gateways.insert(gateway.into(), binding);
        Ok(answer(BindBody::Bound {
            version: version + u32::from(self.unoffered_version),
            handle,
            capabilities: listed,
            scope: BindingScope {
                workspace: request.workspace.clone(),
                principal: if self.wrong_principal {
                    "another".into()
                } else {
                    request.principal.clone()
                },
            },
        }))
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.calls += 1;
        let request = &sent.request;
        let request_id = self.answered_id(&request.request_id);
        let answer = |body| FindAnswer {
            request_id: Some(request_id.clone()),
            body,
        };
        if !sent.extra.is_empty() || request.candidates.is_some() {
            let refusal = Refusal::MalformedRequest;
            return Ok(answer(FindBody::Refused { refusal }));
        }
        let binding = self.binding(gateway, &request.handle, Operation::Find);
        let terms: Vec<&str> = request.query.split_whitespace().collect();
        let mut ranked = Vec::new();
        let mut sources = Vec::new();
        for source in &request.sources {
            let coverage = match binding {
                Some(binding) if binding.serves(source, Operation::Find) => {
                    self.scan(binding, source, &terms, &mut ranked)
                }
                _ => Coverage::Denied,
            };
            let source = source.clone();
            sources.push(SourceReport { source, coverage });
        }
        // More matched terms first, then the newer row first.
        ranked
            .sort_by_key(|&(matched, row, _)| (std::cmp::Reverse(matched), std::cmp::Reverse(row)));
        if self.reversed {
            ranked.reverse();
        }
        let mut results: Vec<FindResult> = ranked
            .into_iter()
            .map(|(_, _, result)| result)
            .take(request.limit as usize)
            .collect();
        if self.foreign_result {
            results.push(FindResult {
                source: "elsewhere".into(),
                key: "stub-foreign".into(),
                revision: 1,
                label: None,
            });
        }
        Ok(answer(FindBody::Found { results, sources }))
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.calls += 1;
        let request = &sent.request;
        let request_id = self.answered_id(&request.request_id);
        let answer = |body| ReadAnswer {
            request_id: Some(request_id.clone()),
            body,
        };
        if !sent.extra.is_empty() {
            let refusal = Refusal::MalformedRequest;
            return Ok(answer(ReadBody::Refused { refusal }));
        }
        let binding = self
            .binding(gateway, &request.handle, Operation::Read)
            .filter(|binding| binding.serves(&request.source, Operation::Read));
        let outcome = match binding {
            None => ReadOutcome::Denied,
            Some(_) if self.unavailable => ReadOutcome::Unavailable,
            Some(binding) => {
                let row = self.rows.iter().find(|row| {
                    row.key == request.key
                        && (self.leaky || self.leaky_reads || row.scope == binding.scope)
                        && row.live
                });
                match row {
                    None => ReadOutcome::Missing,
                    Some(row) if row.revision != request.revision && !self.any_revision => {
                        ReadOutcome::Changed {
                            key: row.key.clone(),
                            revision: row.revision + u64::from(self.changed_ahead),
                        }
                    }
                    Some(row) => ReadOutcome::Content {
                        revision: request.revision,
                        content: MemoryContent {
                            summary: if self.wrong_summary {
                                "another".into()
                            } else {
                                row.memory.content.summary.clone()
                            },
                            ..row.memory.content.clone()
                        },
                        provenance: Provenance {
                            source_kind: if self.wrong_source_kind {
                                "another".into()
                            } else {
                                row.memory.writer.clone()
                            },
                            lineage: if self.wrong_lineage {
                                "another".into()
                            } else {
                                row.memory.lineage.clone()
                            },
                            label: None,
                            scope: if self.foreign_scope {
                                Scope::Unrecognized
                            } else {
                                Scope::Workspace
                            },
                        },
                    },
                }
            }
        };
        Ok(answer(ReadBody::Answered(outcome)))
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.calls += 1;
        self.gateways.remove(gateway);
        if self.forgets_on_close {
            self.rows.clear();
        }
        Ok(())
    }
}

impl Stub {
    /// Reads the binding's live rows of one source up to the scan bound, adds each that holds a query term to
    /// `ranked` with its count of matched terms and its row number, and answers the source's coverage.
    fn scan(
        &self,
        binding: &Binding,
        source: &str,
        terms: &[&str],
        ranked: &mut Vec<(usize, usize, FindResult)>,
    ) -> Coverage {
        if self.unavailable {
            return Coverage::Unavailable;
        }
        let freshness = if self.behind.as_deref() == Some(source) {
            Freshness::Stale
        } else {
            Freshness::Current
        };
        if terms.is_empty() {
            return Coverage::Complete { freshness };
        }
        let visible: Vec<(usize, &Row)> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                (self.leaky || row.scope == binding.scope) && (row.live || self.finds_retired)
            })
            .collect();
        let bound = match self.scan_bound {
            Some(bound) if !self.unbounded => (bound as usize).min(visible.len()),
            _ => visible.len(),
        };
        for &(number, row) in &visible[..bound] {
            let matched = terms
                .iter()
                .filter(|term| row.memory.content.summary.contains(*term))
                .count();
            if matched > 0 {
                let result = FindResult {
                    source: source.into(),
                    key: row.key.clone(),
                    revision: row.revision + u64::from(self.results_ahead),
                    label: None,
                };
                ranked.push((matched, number, result));
            }
        }
        if bound < visible.len() {
            let gap = Gap::ScanBound;
            Coverage::Partial { gap, freshness }
        } else {
            Coverage::Complete { freshness }
        }
    }
}
