//! A stub provider for the suite's own tests: it keeps statements in memory and answers Bind, Find and Read by
//! the contract's rules, closely enough for the sample cases. It labels a memory with its stated caution, else
//! `inferred`, and a bounded scan reads the rows latest write first. The keys, handles and revisions it issues are
//! recorded, so a test can show that no case file holds one. It takes a restart of the store in every state, drops every
//! binding at it and keeps a lost store lost.

use std::collections::HashMap;

use portable_conformance::{
    Caution, Memory, NO_BINDING, Opened, Provider, ProviderError, Sent, Statement, StoreState,
    Stored, UNWRITTEN_KEY,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, BindingScope, CONTRACT_VERSION, Candidate, Capability,
    Coverage, FindAnswer, FindBody, FindRequest, FindResult, Freshness, Gap, Label, MAX_REVISION,
    Malformed, MemoryContent, Operation, Provenance, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest, Refusal, Scope, SourceReport, Unsupported, UnsupportedReason, choose_version,
    decode_request,
};

pub const BUILD: &str = "stub-build-1";

/// The capabilities the stub lists on an accepted Bind, given the Bind's zero-based index among the run's
/// accepted Binds.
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
        retention: None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Leaky,
    /// The rows of every workspace, each a revision ahead of its row.
    LeakyAhead,
    LeakyReads,
    UnavailableForeign,
    Unbounded,
    WrongId,
    WrongFindId,
    WrongReadId,
    Reversed,
    OverLimit,
    ResultsAhead,
    ResultOutOfBounds,
    ForeignResult,
    DropsReports,
    FindsRetired,
    ResultsWhenLost,
    /// Each report says that the binding reached no memory, also beside a result.
    ReachesNoMemory,
    /// A Find that searches as before while the store is unavailable and reports itself `current`, as a source of a store
    /// of its own does.
    SearchesWhenLost,
    CompleteWhenLost,
    CurrentWhenBehind,
    ServesMalformedFind,
    RefusesFind,
    MisjudgesCandidates,
    OtherFindRefusal,
    SwapsReports,
    PartialWhenCut,
    AnyRevision,
    ContentAtOtherRevision,
    WrongSummary,
    WrongRationale,
    WrongCategory,
    WrongLineage,
    WrongSourceKind,
    ForeignScope,
    ChangedAhead,
    ChangedOtherKey,
    ChangedSentPair,
    LongChangedKey,
    LongLineage,
    LongSourceKind,
    DeniesMissing,
    /// Content for a key no row holds.
    InventsContent,
    /// A changed answer, under an invented pair, for a key no row holds.
    InventsChange,
    /// The request id it was sent, on the answer to a line it could not read.
    EchoesUnread,
    MissingWhenLost,
    /// A Read answered from the rows while the store is unavailable.
    ReadsWhenLost,
    ServesMalformedRead,
    RefusesRead,
    ForgetsOnClose,
    /// No row behind a restart of the store.
    ForgetsOnRestart,
    /// Each retired or hidden row live again behind a close.
    RevivesOnClose,
    /// Each retired or hidden row live again behind a restart of the store.
    RevivesOnRestart,
    /// The row written last gone behind a restart of the store, a retirement of it with it.
    LosesTheLatestOnRestart,
    /// The rows in the opposite order behind a restart of the store, so the one put last ranks as the oldest.
    ReordersOnRestart,
    UnofferedVersion,
    /// Each Bind bound at version 1, whatever versions it offers.
    BindsAtVersion1,
    BindsLowest,
    WrongPrincipal,
    WrongWorkspace,
    /// A bound answer names a reason under `unsupported` that the contract does not define.
    SendsAnUnknownReason,
    ServesClosed,
    /// No fault: a handle, each key and the served versions of a refusal at the most the contract allows.
    AtBounds,
    /// No fault: a bound of no correction, so the key of a corrected memory of the binding reads `unavailable`.
    FollowsNoCorrection,
    EmptyKey,
    EmptyHandle,
    LongHandle,
    UnlistedVersions,
    OverlappingVersions,
    ZeroVersion,
    EmptyVersions,
    VersionsOnRefusal,
    BindsTwice,
    OtherRefusal,
    RefusesBinds,
    /// Each Bind refused behind the choice of the version, with a list of versions that such a refusal never holds.
    ListsVersionsBehindTheChoice,
    Rekeys,
    KeepsRevision,
    SharedKey,
    StoresNoPair,
    /// An erase or a delete is applied and answers a pair.
    StoresAtAnAct,
    CorrectsToNoPair,
    RevisionOutOfBounds,
    LongKey,
    LongScope,
    StopsAtLimit,
    ContentAhead,
    ReusesRevision,
    RevisionAtMax,
    MiscasedSource,
    RepeatsResult,
    UnknownGap,
    IgnoresGrant,
    DeniesGranted,
    DropsRefusalIds,
    /// `inferred` for every memory, whatever caution is stated of it.
    FixedLabel,
    /// No label for any memory.
    NoLabel,
    /// A bounded scan that reads the rows in the order they were put, not latest write first.
    OldOrder,
    /// A bounded scan that reads the rows in the reverse of the order they were put, which a correction does not
    /// move.
    ReversedList,
    /// A bounded scan that ranks every visible row by the terms it matches and then cuts the ranking at the bound.
    RanksBeforeBound,
    /// The handle of the run's first Bind, issued again by each later Bind.
    ReusesHandle,
    /// The handle the suite sends on a gateway no Bind has bound.
    IssuesNoBinding,
    /// `already_bound` in place of `malformed_request` for a malformed Read.
    OtherReadRefusal,
    /// No fault: a bounded scan that vouches for its cut, `complete`, once it holds `limit` rows that each hold every
    /// term and each of a later put than every row past the bound, as the gateway vouches where no row is corrected.
    VouchesAtLimit,
    /// A bounded scan that answers `complete` wherever the Find's limit passes the bound, and `partial` with
    /// `scan_bound` at or below it where the scan stops at the bound.
    VouchesAboveBound,
    /// Each put and correction a revision one below the last, and `changed` for a Read of a hidden or retired key at
    /// a revision other than its put's or its latest.
    Downward,
    /// Each result of a source that takes candidates a revision ahead of its candidate.
    CandidateAhead,
    /// Each result of a source that takes candidates on `memory`, at its candidate's key and revision.
    CandidateOnMemory,
    /// Each result of a source that takes candidates under another key than its candidate's.
    CandidateRekeyed,
    /// The candidates of earlier Finds, ranked beside each later one's.
    KeepsCandidates,
    /// The candidates of the last Find ahead of a close, ranked beside those of a Find behind it.
    KeepsCandidatesPastAClose,
    /// The candidates of the last Find ahead of a restart of the store, ranked beside those of a Find behind it.
    KeepsCandidatesPastARestart,
    /// Each candidate as the first Find that carried its key gave it.
    ReusesAKey,
    /// Each result of a bounded or unbounded scan at the revision its row's put returned.
    ResultsAtPut,
    /// `ResultsAtPut` for the row of the first put alone.
    FirstAtPut,
    /// `ResultsAtPut` on `memory` alone.
    MemoryAtPut,
    /// `ResultsAtPut`, with the lag of the source behind on every other scanned source's report in place of its own.
    LagElsewhere,
    /// `ResultsAtPut`, with a scan that its bound cut short reported under the gap `deadline`.
    AtPutByDeadline,
}

pub struct Stub {
    listing: Listing,
    binds: usize,
    pub calls: usize,
    /// The call of the interface that fails, by its name.
    pub fails: Option<&'static str>,
    /// The `open` of the run, counted from 1, that fails.
    pub fails_open: Option<usize>,
    opens: usize,
    pub fault: Option<Fault>,
    pub root: String,
    /// The versions the stub serves.
    pub served: Vec<u32>,
    /// The request of the run, counted from 1, that the stub refuses for its versions, as a build of version 1 alone does, whatever
    /// else is wrong with it.
    pub refuses_request: Option<usize>,
    /// The request of the run, counted from 1, that the stub answers under another request id.
    pub misaddresses_request: Option<usize>,
    pub unwritten_keys: bool,
    pub issued_keys: Vec<String>,
    pub issued_handles: Vec<String>,
    pub issued_revisions: Vec<u64>,
    pub received_ids: Vec<String>,
    pub received_handles: Vec<String>,
    /// The revision of each Read the stub was sent.
    pub received_revisions: Vec<u64>,
    /// The body of the last Find the stub answered with results, kept across cases.
    pub found: Option<FindBody>,
    scan_bound: Option<u32>,
    scopes: HashMap<String, String>,
    rows: Vec<Row>,
    /// How many puts and corrections the store has applied.
    writes: u64,
    gateways: HashMap<String, Binding>,
    unavailable: bool,
    behind: Option<String>,
    unresolved: Vec<String>,
    /// Each candidate the case's Finds carried, once, or under `KeepsCandidatesPastAClose` and
    /// `KeepsCandidatesPastARestart` those of the last Find ahead of a close or a restart; whether a gateway of the case
    /// was closed, and whether the case restarted the store.
    carried: Vec<Candidate>,
    closed: bool,
    restarted: bool,
}

struct Row {
    scope: String,
    key: String,
    revision: u64,
    put_revision: u64,
    memory: Memory,
    live: bool,
    /// The sequence number of the row's latest put or correction.
    written: u64,
    caution: Option<Caution>,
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
            fails: None,
            fails_open: None,
            opens: 0,
            fault: None,
            root: "/stub/root".into(),
            served: vec![CONTRACT_VERSION],
            refuses_request: None,
            misaddresses_request: None,
            unwritten_keys: false,
            issued_keys: Vec::new(),
            issued_handles: Vec::new(),
            issued_revisions: Vec::new(),
            received_ids: Vec::new(),
            received_handles: Vec::new(),
            received_revisions: Vec::new(),
            found: None,
            scan_bound: None,
            scopes: HashMap::new(),
            rows: Vec::new(),
            writes: 0,
            gateways: HashMap::new(),
            unavailable: false,
            behind: None,
            unresolved: Vec::new(),
            carried: Vec::new(),
            closed: false,
            restarted: false,
        }
    }

    fn is(&self, fault: Fault) -> bool {
        self.fault == Some(fault)
    }

    fn write(&mut self) -> u64 {
        self.writes += 1;
        self.writes
    }

    /// The label an answer of the row carries: its stated caution, else `inferred`.
    fn label(&self, row: &Row) -> Option<Label> {
        match self.fault {
            Some(Fault::NoLabel) => None,
            Some(Fault::FixedLabel) => Some(Label::Inferred),
            _ => Some(row.caution.map_or(Label::Inferred, Caution::label)),
        }
    }

    fn revive(&mut self) {
        self.rows.iter_mut().for_each(|row| row.live = true);
    }

    fn called(&mut self, call: &'static str) -> Result<(), ProviderError> {
        self.calls += 1;
        if self.fails == Some(call) {
            return Err(ProviderError(format!("the stub's {call} broke")));
        }
        Ok(())
    }

    fn revision(&mut self) -> u64 {
        let revision = if self.is(Fault::RevisionOutOfBounds) {
            MAX_REVISION + 1
        } else if self.is(Fault::RevisionAtMax) {
            MAX_REVISION - self.issued_revisions.len() as u64
        } else if self.is(Fault::Downward) {
            9001 - self.issued_revisions.len() as u64
        } else {
            7001 + 13 * self.issued_revisions.len() as u64
        };
        self.issued_revisions.push(revision);
        revision
    }

    fn key(&mut self) -> String {
        let key = match self.issued_keys.len() {
            _ if self.is(Fault::LongKey) => "k".repeat(513),
            _ if self.is(Fault::EmptyKey) => String::new(),
            n if self.is(Fault::AtBounds) => format!("{n:k>512}"),
            0 if self.unwritten_keys => UNWRITTEN_KEY.to_owned(),
            n if self.unwritten_keys => format!("{UNWRITTEN_KEY}-{n}"),
            n => format!("stub-key-{n}"),
        };
        self.issued_keys.push(key.clone());
        key
    }

    fn row(&mut self, key: &str, revision: u64) -> Result<&mut Row, ProviderError> {
        self.rows
            .iter_mut()
            .find(|row| row.key == key && row.revision == revision)
            .ok_or_else(|| ProviderError(format!("no row holds {key:?} at revision {revision}")))
    }

    fn receive(&mut self, sent_id: &str, line: &[u8], wrong: bool) -> (Option<String>, bool) {
        self.received_ids.push(sent_id.to_owned());
        let (id, malformed) = match decode_request(line) {
            Ok(request) => (Some(request.request_id().to_owned()), false),
            Err(Malformed { request_id: None }) if self.is(Fault::EchoesUnread) => {
                (Some(sent_id.to_owned()), true)
            }
            Err(Malformed { request_id }) => (request_id, true),
        };
        let misaddressed = self.misaddresses_request == Some(self.received_ids.len());
        if wrong || misaddressed || self.is(Fault::WrongId) {
            (id.map(|id| format!("{id}-other")), malformed)
        } else {
            (id, malformed)
        }
    }

    fn binding(&self, gateway: &str, handle: &str, operation: Operation) -> Option<&Binding> {
        self.gateways.get(gateway).filter(|binding| {
            (binding.handle == handle)
                && (binding.request.allows(operation) || self.is(Fault::IgnoresGrant))
                && !self.is(Fault::DeniesGranted)
        })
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

fn pick(wrong_one: bool, wrong: &str, right: &str) -> String {
    if wrong_one { wrong } else { right }.to_owned()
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
        self.called("open")?;
        self.opens += 1;
        if self.fails_open == Some(self.opens) {
            return Err(ProviderError("the stub's open broke".into()));
        }
        self.scan_bound = scan_bound;
        self.scopes.clear();
        self.rows.clear();
        self.writes = 0;
        self.gateways.clear();
        self.unresolved.clear();
        self.carried.clear();
        self.closed = false;
        self.restarted = false;
        self.unavailable = false;
        self.behind = None;
        Ok(Opened {
            root: self.root.clone(),
        })
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        match statement {
            Statement::Workspace {
                workspace,
                directory,
                existing_project,
                resolves,
                has_repository: _,
            } => {
                self.called("workspace")?;
                if !resolves {
                    self.unresolved.extend(directory.clone());
                }
                let scope = scope_of(workspace, directory.as_ref(), *existing_project);
                self.scopes.insert(workspace.clone(), scope);
                Ok(None)
            }
            Statement::Put { workspace, memory } => {
                self.called("put")?;
                let key = match self.rows.first() {
                    Some(first) if self.is(Fault::SharedKey) => first.key.clone(),
                    _ => self.key(),
                };
                let revision = self.revision();
                let written = self.write();
                self.rows.push(Row {
                    scope: self.scopes[workspace].clone(),
                    key: key.clone(),
                    revision,
                    put_revision: revision,
                    memory: memory.clone(),
                    live: true,
                    written,
                    caution: None,
                });
                Ok((!self.is(Fault::StoresNoPair)).then_some(Stored { key, revision }))
            }
            Statement::Correct {
                key,
                revision: held,
                summary,
                rationale,
            } => {
                self.called("correct")?;
                self.row(key, *held)?;
                let rekeys = self.is(Fault::Rekeys);
                let put_revision = self.row(key, *held)?.put_revision;
                let revision = match self.fault {
                    Some(Fault::KeepsRevision) => *held,
                    Some(Fault::ReusesRevision) if put_revision != *held => put_revision,
                    _ => self.revision(),
                };
                let written = self.write();
                let row = self.row(key, *held)?;
                row.revision = revision;
                row.written = written;
                row.caution = None;
                row.memory.content.summary.clone_from(summary);
                row.memory.content.rationale.clone_from(rationale);
                if rekeys {
                    row.key = format!("{key}-rekeyed");
                }
                let stored = Stored {
                    key: row.key.clone(),
                    revision,
                };
                Ok((!self.is(Fault::CorrectsToNoPair)).then_some(stored))
            }
            Statement::Retire { key, revision } => {
                self.called("retire")?;
                self.row(key, *revision)?.live = false;
                Ok(None)
            }
            Statement::Erase { key, revision } => {
                self.called("erase")?;
                let row = self.row(key, *revision)?;
                if row.memory.own {
                    return Err(ProviderError("an own memory is erased".into()));
                }
                row.live = false;
                let pair = Stored {
                    key: key.clone(),
                    revision: *revision,
                };
                Ok(self.is(Fault::StoresAtAnAct).then_some(pair))
            }
            Statement::Delete { workspace } => {
                self.called("delete")?;
                let scope = (self.scopes.get(workspace))
                    .filter(|scope| scope.starts_with("workspace "))
                    .ok_or_else(|| ProviderError("a delete of no stated workspace".into()))?;
                let taken = self.rows.iter_mut().filter(|row| row.scope == *scope);
                taken.for_each(|row| row.live = false);
                let pair = Stored {
                    key: "deleted".into(),
                    revision: 1,
                };
                Ok(self.is(Fault::StoresAtAnAct).then_some(pair))
            }
            Statement::Caution {
                key,
                revision,
                caution,
            } => {
                self.called("caution")?;
                self.row(key, *revision)?.caution = Some(*caution);
                Ok(None)
            }
            Statement::Hide { key, revision } => {
                self.called("hide")?;
                self.row(key, *revision)?.live = false;
                Ok(None)
            }
        }
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.called("set_store")?;
        match state {
            StoreState::Unavailable => self.unavailable = true,
            StoreState::Restarted => {
                self.gateways.clear();
                self.restarted = true;
                if self.is(Fault::ForgetsOnRestart) {
                    self.rows.clear();
                }
                if self.is(Fault::RevivesOnRestart) {
                    self.revive();
                }
                if self.is(Fault::LosesTheLatestOnRestart) {
                    let latest = self.rows.iter().map(|row| row.written).max();
                    self.rows.retain(|row| Some(row.written) != latest);
                }
                if self.is(Fault::ReordersOnRestart) {
                    self.rows.reverse();
                }
            }
            StoreState::Behind { source } => self.behind = Some(source.clone()),
            StoreState::Paused | StoreState::Resumed => {
                return Err(ProviderError("the stub pauses no store".into()));
            }
        }
        Ok(())
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.called("bind")?;
        let request = &sent.request;
        let (request_id, malformed) = self.receive(&request.request_id, &sent.line(), false);
        let answer = |body| BindAnswer {
            request_id: request_id.clone(),
            body,
        };
        let refused = |refusal, versions| answer(BindBody::Refused { refusal, versions });
        if self.refuses_request == Some(self.received_ids.len()) {
            let versions = Some(vec![CONTRACT_VERSION]);
            return Ok(refused(Refusal::UnsupportedVersion, versions));
        }
        if malformed {
            return Ok(refused(Refusal::MalformedRequest, None));
        }
        if self.gateways.contains_key(gateway) && !self.is(Fault::BindsTwice) {
            if self.is(Fault::OtherRefusal) {
                return Ok(refused(Refusal::DaemonUnreachable, None));
            }
            let versions = self.is(Fault::VersionsOnRefusal).then(|| vec![999_999]);
            return Ok(refused(Refusal::AlreadyBound, versions));
        }
        if self.is(Fault::ListsVersionsBehindTheChoice) {
            return Ok(refused(Refusal::DaemonUnreachable, Some(vec![1])));
        }
        if self.is(Fault::RefusesBinds) {
            return Ok(refused(Refusal::DaemonUnreachable, None));
        }
        let shared = (request.versions.iter()).filter(|version| self.served.contains(version));
        let chosen = match self.fault {
            Some(Fault::BindsLowest) => shared.min().copied(),
            Some(Fault::BindsAtVersion1) => Some(CONTRACT_VERSION),
            _ => choose_version(&request.versions, &self.served),
        };
        let Some(version) = chosen else {
            let served = match self.fault {
                Some(Fault::UnlistedVersions) => None,
                Some(Fault::OverlappingVersions) => Some(request.versions.clone()),
                Some(Fault::ZeroVersion) => Some(vec![0]),
                Some(Fault::EmptyVersions) => Some(vec![]),
                Some(Fault::AtBounds) => Some(std::iter::once(1).chain(101..=115).collect()),
                _ => Some(self.served.clone()),
            };
            return Ok(refused(Refusal::UnsupportedVersion, served));
        };
        let mapped = request.existing_project;
        if mapped
            && request
                .directory
                .as_ref()
                .is_some_and(|d| self.unresolved.contains(d))
        {
            return Ok(refused(Refusal::DirectoryUnresolved, None));
        }
        let handle = match self.fault {
            Some(Fault::EmptyHandle) => String::new(),
            Some(Fault::LongHandle) => "h".repeat(129),
            Some(Fault::AtBounds) => format!("{:h>128}", self.issued_handles.len()),
            Some(Fault::ReusesHandle) => "stub-handle-reused".into(),
            Some(Fault::IssuesNoBinding) => NO_BINDING.into(),
            _ => format!("stub-handle-{}", self.issued_handles.len()),
        };
        self.issued_handles.push(handle.clone());
        let mut listed = (self.listing)(self.binds);
        if self.is(Fault::MiscasedSource) {
            listed.push(capability("Memory"));
        }
        self.binds += 1;
        let binding = Binding {
            handle: handle.clone(),
            scope: scope_of(&request.workspace, request.directory.as_ref(), mapped),
            request: request.clone(),
            listed: listed.clone(),
        };
        self.gateways.insert(gateway.into(), binding);
        let principal = match self.fault {
            Some(Fault::WrongPrincipal) => "another".into(),
            Some(Fault::LongScope) => "p".repeat(257),
            _ => request.principal.clone(),
        };
        Ok(answer(BindBody::Bound {
            version: version + u32::from(self.is(Fault::UnofferedVersion)),
            handle,
            capabilities: listed,
            unsupported: (self.is(Fault::SendsAnUnknownReason).then_some(Unsupported {
                operation: Operation::Capture,
                reason: UnsupportedReason::Unrecognized,
            }))
            .into_iter()
            .collect(),
            scope: BindingScope {
                workspace: pick(
                    self.is(Fault::WrongWorkspace),
                    "another",
                    &request.workspace,
                ),
                principal,
            },
        }))
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.called("find")?;
        let request = &sent.request;
        self.received_handles.push(request.handle.clone());
        let wrong = self.is(Fault::WrongFindId);
        let (request_id, malformed) = self.receive(&request.request_id, &sent.line(), wrong);
        let answer = |body| FindAnswer {
            request_id: request_id.clone(),
            body,
        };
        let listed = (self.listing)(0);
        let takes = |source: &String| (listed.iter()).any(|c| c.source == *source && c.candidates);
        let passes = request.candidates.as_ref().is_none_or(|candidates| {
            request.sources.iter().any(takes) && candidates.iter().all(|entry| takes(&entry.source))
        });
        let misjudged = request.candidates.is_some() && self.is(Fault::MisjudgesCandidates);
        if (malformed && !self.is(Fault::ServesMalformedFind))
            || passes == misjudged
            || self.is(Fault::RefusesFind)
        {
            let refusal = if self.is(Fault::OtherFindRefusal) {
                Refusal::AlreadyBound
            } else {
                Refusal::MalformedRequest
            };
            let request_id = request_id.filter(|_| !self.is(Fault::DropsRefusalIds));
            let body = FindBody::Refused { refusal };
            return Ok(FindAnswer { request_id, body });
        }
        if self.is(Fault::KeepsCandidatesPastAClose) && !self.closed
            || self.is(Fault::KeepsCandidatesPastARestart) && !self.restarted
        {
            self.carried.clear();
        }
        for entry in request.candidates.iter().flatten() {
            if !self.carried.contains(entry) {
                self.carried.push(entry.clone());
            }
        }
        let keeps = self.is(Fault::KeepsCandidates)
            || self.closed && self.is(Fault::KeepsCandidatesPastAClose)
            || self.restarted && self.is(Fault::KeepsCandidatesPastARestart);
        let candidates = match &request.candidates {
            Some(_) if keeps => Some(self.carried.clone()),
            Some(sent) if self.is(Fault::ReusesAKey) => {
                let first = |entry: &Candidate| {
                    let mut carried = self.carried.iter();
                    (carried.find(|held| held.key == entry.key).cloned()).expect("carried")
                };
                Some(sent.iter().map(first).collect())
            }
            sent => sent.clone(),
        };
        let binding = self.binding(gateway, &request.handle, Operation::Find);
        let terms: Vec<&str> = request.query.split_whitespace().collect();
        let mut ranked = Vec::new();
        let mut sources = Vec::new();
        for source in &request.sources {
            let coverage = match (binding, &candidates) {
                (Some(binding), Some(candidates))
                    if takes(source) && binding.serves(source, Operation::Find) =>
                {
                    let own = candidates.iter().filter(|entry| entry.source == *source);
                    for (number, entry) in own.enumerate() {
                        let matches =
                            |term: &&&str| entry.fields.iter().any(|f| f.contains(**term));
                        let (key, revision) = (entry.key.clone(), entry.revision);
                        let key = if self.is(Fault::CandidateRekeyed) {
                            format!("{key}-moved")
                        } else {
                            key
                        };
                        let revision = revision + u64::from(self.is(Fault::CandidateAhead));
                        let source = if self.is(Fault::CandidateOnMemory) {
                            "memory".into()
                        } else {
                            source.clone()
                        };
                        let label = None;
                        let result = FindResult {
                            source,
                            key,
                            revision,
                            label,
                            provenance: None,
                        };
                        ranked.push((terms.iter().filter(matches).count(), number, result));
                    }
                    ranked.retain(|(matched, _, _)| *matched > 0);
                    let freshness = Freshness::Current;
                    Coverage::Complete { freshness }
                }
                // A source that takes candidates answers from them alone: with none, it finds nothing.
                (Some(binding), None)
                    if takes(source) && binding.serves(source, Operation::Find) =>
                {
                    let freshness = Freshness::Current;
                    Coverage::Complete { freshness }
                }
                (Some(binding), _) if binding.serves(source, Operation::Find) => {
                    self.scan(binding, source, &terms, request.limit as usize, &mut ranked)
                }
                _ => Coverage::Denied,
            };
            let source = source.clone();
            sources.push(SourceReport {
                source,
                coverage,
                reaches_no_memory: self.is(Fault::ReachesNoMemory),
            });
        }
        ranked
            .sort_by_key(|&(matched, row, _)| (std::cmp::Reverse(matched), std::cmp::Reverse(row)));
        if self.is(Fault::Reversed) {
            ranked.reverse();
        }
        if self.is(Fault::SwapsReports) {
            sources.reverse();
        }
        if self.is(Fault::PartialWhenCut) && ranked.len() > request.limit as usize {
            let (gap, freshness) = (Gap::ScanBound, Freshness::Current);
            sources[0].coverage = Coverage::Partial { gap, freshness };
        }
        let limit = if self.is(Fault::OverLimit) {
            usize::MAX
        } else {
            request.limit as usize
        };
        let mut results: Vec<FindResult> = ranked
            .into_iter()
            .map(|(_, _, result)| result)
            .take(limit)
            .collect();
        if let ([first, .., last], Some(Fault::RepeatsResult)) = (&mut results[..], self.fault) {
            last.clone_from(first);
        }
        if let Some(first) = results.first_mut() {
            match self.fault {
                Some(Fault::ForeignResult) => first.source = "elsewhere".into(),
                Some(Fault::ResultOutOfBounds) => first.revision = MAX_REVISION + 1,
                _ => {}
            }
        }
        if self.is(Fault::DropsReports) {
            sources.clear();
        }
        let body = FindBody::Found { results, sources };
        self.found = Some(body.clone());
        Ok(answer(body))
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.called("read")?;
        let request = &sent.request;
        self.received_handles.push(request.handle.clone());
        self.received_revisions.push(request.revision);
        let wrong = self.is(Fault::WrongReadId);
        let (request_id, malformed) = self.receive(&request.request_id, &sent.line(), wrong);
        let answer = |body| ReadAnswer {
            request_id: request_id.clone(),
            body,
        };
        if (malformed && !self.is(Fault::ServesMalformedRead)) || self.is(Fault::RefusesRead) {
            let refusal = if self.is(Fault::OtherReadRefusal) {
                Refusal::AlreadyBound
            } else {
                Refusal::MalformedRequest
            };
            return Ok(answer(ReadBody::Refused { refusal }));
        }
        let binding = self
            .binding(gateway, &request.handle, Operation::Read)
            .filter(|binding| binding.serves(&request.source, Operation::Read));
        let outcome = match binding {
            None => ReadOutcome::Denied,
            Some(_) if self.unavailable && self.is(Fault::MissingWhenLost) => ReadOutcome::Missing,
            Some(_) if self.unavailable && !self.is(Fault::ReadsWhenLost) => {
                ReadOutcome::Unavailable
            }
            Some(binding)
                if self.is(Fault::UnavailableForeign)
                    && (self.rows.iter()).any(|row| {
                        row.key == request.key && row.live && row.scope != binding.scope
                    }) =>
            {
                ReadOutcome::Unavailable
            }
            Some(binding)
                if self.is(Fault::FollowsNoCorrection)
                    && (self.rows.iter()).any(|row| {
                        row.key == request.key
                            && row.scope == binding.scope
                            && row.revision != row.put_revision
                    }) =>
            {
                ReadOutcome::Unavailable
            }
            Some(binding) => {
                let row = self.rows.iter().find(|row| {
                    row.key == request.key
                        && (self.is(Fault::LeakyReads) || row.scope == binding.scope)
                        && row.live
                });
                match row {
                    None if self.is(Fault::DeniesMissing) => ReadOutcome::Denied,
                    None if self.is(Fault::Downward) => {
                        let gone = |row: &&Row| row.key == request.key && !row.live;
                        let held = |row: &&Row| {
                            [row.put_revision, row.revision].contains(&request.revision)
                        };
                        match self.rows.iter().find(gone) {
                            Some(row) if !held(&row) => self.changed(row),
                            _ => ReadOutcome::Missing,
                        }
                    }
                    None if self.is(Fault::InventsContent) => ReadOutcome::Content {
                        revision: request.revision,
                        content: MemoryContent {
                            category: "c".into(),
                            summary: "invented".into(),
                            rationale: "r".into(),
                        },
                        provenance: Provenance {
                            source_kind: "w".into(),
                            lineage: "l".into(),
                            label: None,
                            scope: Scope::Workspace,
                            author: None,
                            applies_to: None,
                        },
                    },
                    None if self.is(Fault::InventsChange) => ReadOutcome::Changed {
                        key: format!("{}-moved", request.key),
                        revision: request.revision + 1,
                    },
                    None => ReadOutcome::Missing,
                    Some(row)
                        if row.revision != request.revision
                            && !self.is(Fault::AnyRevision)
                            && !(self.is(Fault::ContentAhead)
                                && request.revision > row.revision) =>
                    {
                        self.changed(row)
                    }
                    Some(_) if self.is(Fault::ChangedSentPair) => ReadOutcome::Changed {
                        key: request.key.clone(),
                        revision: request.revision,
                    },
                    Some(row) => self.content(request.revision, row),
                }
            }
        };
        Ok(answer(ReadBody::Answered(outcome)))
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.called("close")?;
        self.closed = true;
        if !self.is(Fault::ServesClosed) {
            self.gateways.remove(gateway);
        }
        if self.is(Fault::ForgetsOnClose) {
            self.rows.clear();
        }
        if self.is(Fault::RevivesOnClose) {
            self.revive();
        }
        Ok(())
    }
}

impl Stub {
    /// Under `VouchesAtLimit`, whether the rows read up to the bound hold `limit` rows of every term, each put after
    /// every row the bound leaves unread, so that no unread row can rank above the cut; under `VouchesAboveBound`,
    /// whether the limit passes the bound.
    fn vouches(
        &self,
        visible: &[(usize, &Row)],
        bound: usize,
        terms: &[&str],
        limit: usize,
    ) -> bool {
        if self.is(Fault::VouchesAboveBound) {
            return limit > bound;
        } else if !self.is(Fault::VouchesAtLimit) {
            return false;
        }
        let (read, unread) = visible.split_at(bound);
        let whole =
            |row: &Row| (terms.iter()).all(|term| row.memory.content.summary.contains(*term));
        let held: Vec<usize> = (read.iter())
            .filter(|(_, row)| whole(row))
            .map(|(n, _)| *n)
            .collect();
        held.len() >= limit && (unread.iter()).all(|(n, _)| held.iter().all(|held| n < held))
    }

    fn changed(&self, row: &Row) -> ReadOutcome {
        let key = if self.is(Fault::ChangedOtherKey) {
            format!("{}-other", row.key)
        } else if self.is(Fault::LongChangedKey) {
            "k".repeat(513)
        } else {
            row.key.clone()
        };
        let revision = row.revision + u64::from(self.is(Fault::ChangedAhead));
        ReadOutcome::Changed { key, revision }
    }

    fn content(&self, revision: u64, row: &Row) -> ReadOutcome {
        let mut content = row.memory.content.clone();
        if self.is(Fault::WrongSummary) {
            content.summary = "another".into();
        }
        if self.is(Fault::WrongRationale) {
            content.rationale = "another".into();
        }
        if self.is(Fault::WrongCategory) {
            content.category = "another".into();
        }
        let long = "l".repeat(4097);
        let pick = |fault, wrong: &str, right: &str| pick(self.is(fault), wrong, right);
        let lineage = pick(Fault::WrongLineage, "another", &row.memory.lineage);
        let source_kind = pick(Fault::WrongSourceKind, "another", &row.memory.writer);
        ReadOutcome::Content {
            revision: revision + u64::from(self.is(Fault::ContentAtOtherRevision)),
            content,
            provenance: Provenance {
                source_kind: pick(Fault::LongSourceKind, &long, &source_kind),
                lineage: pick(Fault::LongLineage, &long, &lineage),
                label: self.label(row),
                scope: if self.is(Fault::ForeignScope) {
                    Scope::Unrecognized
                } else {
                    Scope::Workspace
                },
                author: None,
                applies_to: None,
            },
        }
    }

    fn scan(
        &self,
        binding: &Binding,
        source: &str,
        terms: &[&str],
        limit: usize,
        ranked: &mut Vec<(usize, usize, FindResult)>,
    ) -> Coverage {
        if terms.is_empty() {
            let freshness = Freshness::Current;
            return Coverage::Complete { freshness };
        }
        let behind = self.behind.as_deref();
        let stale = match self.fault {
            Some(Fault::CurrentWhenBehind) => false,
            Some(Fault::SearchesWhenLost) if self.unavailable => false,
            Some(Fault::LagElsewhere) => behind.is_some_and(|lags| lags != source),
            _ => behind == Some(source),
        };
        let freshness = if stale {
            Freshness::Stale
        } else {
            Freshness::Current
        };
        let lost = self.unavailable && !self.is(Fault::SearchesWhenLost);
        if lost && self.is(Fault::CompleteWhenLost) {
            return Coverage::Complete { freshness };
        }
        if lost && !self.is(Fault::ResultsWhenLost) {
            return Coverage::Unavailable;
        }
        let leaky = self.is(Fault::Leaky) || self.is(Fault::LeakyAhead);
        let mut visible: Vec<(usize, &Row)> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                (leaky || row.scope == binding.scope) && (row.live || self.is(Fault::FindsRetired))
            })
            .collect();
        if self.is(Fault::ReversedList) {
            visible.reverse();
        } else if !self.is(Fault::OldOrder) {
            visible.sort_by_key(|(_, row)| std::cmp::Reverse(row.written));
        }
        if self.is(Fault::RanksBeforeBound) {
            let matched = |row: &Row| {
                let summary = &row.memory.content.summary;
                terms.iter().filter(|term| summary.contains(**term)).count()
            };
            visible.sort_by_key(|(_, row)| std::cmp::Reverse(matched(row)));
        }
        let bound = match self.scan_bound {
            Some(bound) if !self.is(Fault::Unbounded) => (bound as usize).min(visible.len()),
            _ => visible.len(),
        };
        for &(number, row) in &visible[..bound] {
            if self.is(Fault::StopsAtLimit) && ranked.len() >= limit {
                break;
            }
            let matched = terms
                .iter()
                .filter(|term| row.memory.content.summary.contains(*term))
                .count();
            if matched > 0 {
                let result = FindResult {
                    source: source.into(),
                    provenance: None,
                    key: row.key.clone(),
                    revision: match self.fault {
                        Some(
                            Fault::ResultsAtPut | Fault::LagElsewhere | Fault::AtPutByDeadline,
                        ) => row.put_revision,
                        Some(Fault::FirstAtPut) if number == 0 => row.put_revision,
                        Some(Fault::MemoryAtPut) if source == "memory" => row.put_revision,
                        Some(Fault::ResultsAhead | Fault::LeakyAhead) => row.revision + 1,
                        _ => row.revision,
                    },
                    label: self.label(row),
                };
                ranked.push((matched, number, result));
            }
        }
        if lost {
            Coverage::Unavailable
        } else if bound < visible.len() && !self.vouches(&visible, bound, terms, limit) {
            let gap = match self.fault {
                Some(Fault::UnknownGap) => Gap::Unrecognized,
                Some(Fault::AtPutByDeadline) => Gap::Deadline,
                _ => Gap::ScanBound,
            };
            Coverage::Partial { gap, freshness }
        } else {
            Coverage::Complete { freshness }
        }
    }
}
