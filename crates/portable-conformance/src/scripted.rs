//! The scripted provider: a provider of the contract that keeps a case's statements in memory and answers Bind,
//! Find and Read by the contract's rules, with no daemon and no harness. It serves version 1, and where
//! [`ScriptedProvider::both_versions`] makes it, version 2 with its `reach`, its `end` and its records of one principal as
//! well, where it answers each `write` `denied`, but for the references of [`ScriptedProvider::with_references`]
//! and but for a `write` of the form `refer` where it keeps none, which it refuses as a form it does not define.
//!
//! It serves every case of the release, the `stale` cases among them: beside the workspace's memory it lists
//! [`DERIVED_SOURCE`], a copy of that memory served from derived state, which a case puts behind its records,
//! [`CAUTIONED_SOURCE`], through which it serves a caution and a hide, and [`HOST_RECORDS_SOURCE`], the candidates a
//! Find carries. It labels each memory with its stated caution, else `inferred`, as a build of release 1 labels a
//! memory written through the daemon's commit.
//! It holds no request to a deadline: a Find or a Read is worked to its end, whatever its `deadline_ms`, so no case and
//! no generated sequence rests on an answer of it that a deadline cuts.
//! It differs from a real build where the contract is silent: its keys have another shape, its revisions
//! start above 1 and skip numbers, it ranks by every term of a query, where the gateway may leave stop words out
//! beside another term, and it answers `scan_bound` whenever a visible row lies past its scan bound,
//! where the gateway answers `complete` for results it can vouch for at the bound. And it answers and matches a
//! rationale as the case states it, where the gateway answers and matches what was said in one that has the form of
//! the product's capture's own record; no case of the release states one. It holds no request to its deadline. It
//! serves no `write` of the contract to `memory`; `seed` is its test path, and nothing it holds outlives the process.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

use portable_contract::{
    Attribution, BindAnswer, BindBody, BindRequest, BindingScope, CONTRACT_VERSION,
    CONTRACT_VERSION_2, Candidate, Capability, Coverage, EndAnswer, EndBody, EndOutcome,
    EndRequest, FindAnswer, FindBody, FindRequest, FindResult, Freshness, Gap, HOST_RECORDS_SOURCE,
    HOST_REFERENCES_SOURCE, Label, MAX_LINEAGE_BYTES, MAX_REVISION, MAX_SOURCE_KIND_BYTES,
    MAX_TEXT_FIELD_BYTES, Malformed, NAME_BYTES, Operation, Provenance, RankEntry, ReachAnswer,
    ReachBody, ReachOutcome, ReachRequest, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal,
    Retention, Scope, SourceReport, WriteAnswer, WriteBody, WriteForm, WriteOutcome, WriteRequest,
    choose_version, decode_request, expired, query_terms, rank,
};

use crate::case::{CAUTIONED_SOURCE, END_WORD, MEMORY_SOURCE, REACH_WORD, of_contract};
use crate::provider::{
    Caution, Memory, OWN_WITHOUT_AUTHOR, Opened, Provider, ProviderError, Sent, Statement,
    StoreState, Stored,
};

/// A source served from derived state: a copy of the memory the binding reaches, which Find searches. While a case
/// holds the copy behind the records, each Find whose query holds a term compares the binding's own visible records
/// with the copy and answers `stale` where they differ. A copied record the binding may no longer see is removed
/// before the scan bound, the ranking and the cut, so it sets no gap and its place goes to the next record; a copied
/// record corrected since is found by the copy's text. A Find with no term reads no record and answers `current`.
pub const DERIVED_SOURCE: &str = "derived";

/// The rows of a source's memory one Find reads, unless the case sets its own bound.
const DEFAULT_SCAN_BOUND: usize = 131_072;

/// The root under which the case's directories stand. The provider makes no file: a directory exists where a
/// workspace statement says it does.
const ROOT: &str = "/scripted";

/// The revision a put gives a memory.
const FIRST_REVISION: u64 = 100_003;
/// What each correction adds to the memory's revision.
const REVISION_STEP: u64 = 7;

/// The scripted provider. A fresh store opens for each case, and each gateway holds at most one binding.
/// Keys and handles are drawn from `getrandom`, and where the operating system's random source fails, a put or
/// a Bind returns a `ProviderError`, a Bind leaves the gateway unbound, and the case fails.
#[derive(Debug)]
pub struct ScriptedProvider {
    versions: &'static [u32],
    /// What a binding of version 1 lists, with the retention class that one of version 2 names beside it.
    capabilities: Vec<Capability>,
    /// Who finds and reads a reference, where the provider keeps references at all.
    references: Option<ReferenceReaders>,
    store: Store,
}

/// Who finds and reads a reference that a principal handed in. A prototype of the outside seat h224.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceReaders {
    /// The principal that handed it in, alone: the one reader for whom the host is known to have read the record.
    Principal,
    /// Every principal of the workspace, as a memory of the workspace is read.
    Workspace,
}

/// A reference the store holds: the host's own key and revision of a record of its own, and the metadata the host
/// permits. The store holds no content of the record, no length of it and no digest of it.
#[derive(Debug, Clone)]
struct Reference {
    owner: Owner,
    /// The principal that handed it in.
    principal: String,
    key: String,
    revision: u64,
    /// The permitted metadata: a Find matches it, and no answer returns it.
    fields: Vec<String>,
    /// The store-wide sequence number of its latest hand-in, which orders the references a bounded scan reads.
    written: u64,
}

/// A `write` that took effect, kept to answer the same `write` sent again.
#[derive(Debug, Clone)]
struct Effect {
    owner: Owner,
    principal: String,
    write_id: String,
    form: WriteForm,
    key: String,
    revision: u64,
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
    revision: u64,
    /// The store-wide sequence number of the row's latest write. It orders recency in the ranking and the rows a
    /// bounded scan reads, latest first, and no answer carries it, so a write to a memory with another owner
    /// shifts no key, revision or answer of a binding. Workspaces mapped to one project share its memory, so the
    /// owner and not the workspace keeps two memories apart.
    written: u64,
    memory: Memory,
    live: bool,
    /// The caution stated since the row's latest correction.
    caution: Option<Caution>,
}

#[derive(Debug)]
struct Binding {
    handle: String,
    version: u32,
    /// The memory of Bind's own workspace.
    owner: Owner,
    /// The memory each alias reaches that no `end` named.
    aliases: HashMap<String, Owner>,
    /// The Bind, whose `sources` lose each that an `end` named, and whose `operations` lose `reach` once one has mapped the
    /// binding.
    request: BindRequest,
}

#[derive(Debug, Default)]
struct Store {
    scan_bound: usize,
    owners: HashMap<String, Owner>,
    /// The directories a workspace statement made exist.
    directories: HashSet<String>,
    rows: Vec<Row>,
    /// How many puts and corrections the store has applied.
    writes: u64,
    /// The binding of each bound gateway, `None` once an `end` has ended it: the gateway then takes no other.
    gateways: HashMap<String, Option<Binding>>,
    unavailable: bool,
    /// The rows as the derived state holds them while it is behind.
    behind: Option<Vec<Row>>,
    /// The references that hosts handed in.
    references: Vec<Reference>,
    /// The writes of references that took effect.
    effects: Vec<Effect>,
}

impl ScriptedProvider {
    /// A provider that lists Find and Read on `memory`, Find on [`DERIVED_SOURCE`], Find on [`CAUTIONED_SOURCE`],
    /// which serves the binding's memory as `memory` does, and Find with candidates on [`HOST_RECORDS_SOURCE`].
    #[must_use]
    pub fn new() -> Self {
        let find_on = |source: &str| Capability {
            source: source.into(),
            operations: vec![Operation::Find],
            candidates: false,
            retention: None,
        };
        Self::listing(vec![
            memory_capability(),
            find_on(DERIVED_SOURCE),
            find_on(CAUTIONED_SOURCE),
            Capability {
                candidates: true,
                retention: Some(Retention::Transient),
                ..find_on(HOST_RECORDS_SOURCE)
            },
        ])
    }

    /// A provider whose Bind answer lists `memory` alone, as a real build of release 1 does; the `stale` cases, the
    /// cases of the host's own records and the cases that state a caution or hide a memory are not served on it, and it
    /// serves neither statement.
    #[must_use]
    pub fn memory_only() -> Self {
        Self::listing(vec![memory_capability()])
    }

    /// The provider of [`new`](Self::new), which serves version 2 of the contract beside version 1. A binding of
    /// version 1 lists what `new` lists; one of version 2 lists `memory` and [`HOST_RECORDS_SOURCE`] alone, since every
    /// other source name of its Bind is an alias the host chose, and names the first `durable` and the second
    /// `transient`. One of version 1 names no retention class.
    #[must_use]
    pub fn both_versions() -> Self {
        Self::new().with_version_2()
    }

    /// The same provider, which serves version 2 of the contract beside version 1, as
    /// [`both_versions`](Self::both_versions) states.
    #[must_use]
    pub fn with_version_2(self) -> Self {
        Self {
            versions: &[CONTRACT_VERSION, CONTRACT_VERSION_2],
            ..self
        }
    }

    /// The provider of [`both_versions`](Self::both_versions), which keeps references to records that a host owns. A
    /// prototype of the outside seat h224: on a binding of version 2 it lists [`HOST_REFERENCES_SOURCE`] with Find,
    /// Read and `write` and the retention class `reference`. A `write` of the form `refer` hands a reference in, and
    /// one of the form `retire` takes it back; a Find answers a reference as it answers a candidate, with the host's
    /// key and revision as stored; a Read of the current pair answers `reference` and no content. An alias that a
    /// `reach` mapped under the source's name stays an alias.
    #[must_use]
    pub fn with_references(readers: ReferenceReaders) -> Self {
        let mut provider = Self::both_versions();
        provider.capabilities.push(Capability {
            source: HOST_REFERENCES_SOURCE.into(),
            operations: vec![Operation::Find, Operation::Read, Operation::Write],
            candidates: false,
            retention: Some(Retention::Reference),
        });
        provider.references = Some(readers);
        provider
    }

    fn listing(capabilities: Vec<Capability>) -> Self {
        Self {
            versions: &[CONTRACT_VERSION],
            capabilities,
            references: None,
            store: Store::opened(DEFAULT_SCAN_BOUND),
        }
    }

    /// What the provider lists on a binding of the version: for version 2 the sources that the contract names alone, as
    /// [`both_versions`](Self::both_versions) says, and the references, which version 2 alone can name by their class.
    fn listed(&self, version: u32) -> impl Iterator<Item = &Capability> {
        (self.capabilities.iter()).filter(move |of| {
            if of.source == HOST_REFERENCES_SOURCE {
                version == CONTRACT_VERSION_2
            } else {
                version == CONTRACT_VERSION || of_contract(&of.source)
            }
        })
    }

    fn lists(&self, version: u32, source: &str, operation: Operation) -> bool {
        self.listed(version).any(|capability| {
            capability.source == source && capability.operations.contains(&operation)
        })
    }

    /// Whether the source takes the candidates a Find carries, which is one answer for both versions.
    fn takes(&self, source: &str) -> bool {
        (self.capabilities.iter())
            .any(|capability| capability.candidates && capability.source == source)
    }

    /// The binding the gateway holds, when the request names its handle and no `end` has ended it.
    fn binding(&self, gateway: &str, handle: &str) -> Option<&Binding> {
        let binding = self.store.gateways.get(gateway)?.as_ref();
        binding.filter(|binding| binding.handle == handle)
    }

    /// Whether the binding serves the operation on the source: the host allowed both, and the provider lists them. An
    /// alias that a `reach` mapped is served as `memory` is.
    fn serves(&self, binding: &Binding, source: &str, operation: Operation) -> bool {
        let alias = binding.aliases.contains_key(source);
        let listed = if alias { MEMORY_SOURCE } else { source };
        binding.request.allows(operation)
            && binding.names(source)
            && self.lists(binding.version, listed, operation)
    }

    /// The answer of a `reach`, an `end` or a `write` that does nothing for its form or for the versions served: under the
    /// id a malformed line yields, and for a well-formed one under its own where the provider serves version 1 alone.
    fn unserved(&self, line: &[u8], request_id: &str) -> Option<Option<String>> {
        let serves = self.versions.contains(&CONTRACT_VERSION_2);
        malformed(line).or((!serves).then(|| Some(request_id.to_owned())))
    }

    /// The memory a workspace reaches, or the word that refuses it: for Bind's own workspace and for an entry of
    /// `reach` alike.
    fn resolved(
        &self,
        workspace: &str,
        directory: Option<&String>,
        existing_project: bool,
    ) -> Result<Owner, Refusal> {
        let owner = Owner::of(workspace, directory, existing_project);
        if let Owner::Project(directory) = &owner
            && !self.store.directories.contains(directory)
        {
            return Err(Refusal::DirectoryUnresolved);
        }
        if self.store.unavailable {
            return Err(Refusal::DaemonUnreachable);
        }
        Ok(owner)
    }

    /// The memory each alias of a well-formed `reach` would reach, or the answer of a `reach` that maps nothing.
    fn mapping(
        &self,
        gateway: &str,
        request: &ReachRequest,
    ) -> Result<HashMap<String, Owner>, ReachBody> {
        let allowed = |binding: &&Binding| {
            binding.takes(REACH_WORD)
                && (request.sources.iter()).all(|entry| binding.names(&entry.source))
        };
        let Some(binding) = self.binding(gateway, &request.handle).filter(allowed) else {
            let outcome = ReachOutcome::Denied;
            return Err(ReachBody::Answered { outcome });
        };
        let mut aliases = HashMap::new();
        for entry in &request.sources {
            let (directory, mapped) = (entry.directory.as_ref(), entry.existing_project);
            let owner = (self.resolved(&entry.workspace, directory, mapped))
                .map_err(|refusal| ReachBody::Refused { refusal })?;
            if owner == binding.owner || aliases.values().any(|other| *other == owner) {
                let refusal = Refusal::MalformedRequest;
                return Err(ReachBody::Refused { refusal });
            }
            aliases.insert(entry.source.clone(), owner);
        }
        Ok(aliases)
    }

    fn next_write(&mut self) -> u64 {
        self.store.writes += 1;
        self.store.writes
    }

    /// Whether the source is the binding's references: the provider keeps them, and no `reach` mapped an alias under
    /// the source's name.
    fn refers(&self, binding: &Binding, source: &str) -> bool {
        self.references.is_some()
            && source == HOST_REFERENCES_SOURCE
            && !binding.aliases.contains_key(source)
    }

    /// Whether the binding finds and reads the reference: one of its own workspace and, where a reference is its
    /// principal's own, of its own principal.
    fn reads(&self, binding: &Binding, held: &Reference) -> bool {
        held.owner == binding.owner
            && (self.references == Some(ReferenceReaders::Workspace)
                || held.principal == binding.request.principal)
    }

    /// The source's coverage and the references the binding may find, up to the scan bound, the latest handed in
    /// first. The freshness speaks of the references handed in: the provider cannot tell whether one is behind the
    /// host's record, so `current` says nothing of that record.
    fn held(&self, binding: &Binding, query: &str) -> (Coverage, Vec<&Reference>) {
        let freshness = Freshness::Current;
        if query_terms(query).is_empty() {
            return (Coverage::Complete { freshness }, Vec::new());
        }
        if self.store.unavailable {
            return (Coverage::Unavailable, Vec::new());
        }
        let mut held: Vec<&Reference> = (self.store.references.iter())
            .filter(|held| self.reads(binding, held))
            .collect();
        held.sort_by_key(|held| Reverse(held.written));
        let coverage = if held.len() > self.store.scan_bound {
            held.truncate(self.store.scan_bound);
            let gap = Gap::ScanBound;
            Coverage::Partial { gap, freshness }
        } else {
            Coverage::Complete { freshness }
        };
        (coverage, held)
    }

    /// What a well-formed `write` does and answers: on the binding's references a `refer` hands one in and a `retire`
    /// takes one back, and every other `write` is denied.
    fn written(&mut self, gateway: &str, request: &WriteRequest) -> WriteBody {
        let denied = WriteBody::Answered(WriteOutcome::Denied);
        let (key, revision, fields) = match &request.form {
            WriteForm::Refer(refer) => (&refer.key, refer.revision, Some(&refer.fields)),
            WriteForm::Retire(retire) => (&retire.key, retire.revision, None),
            WriteForm::Put(_) | WriteForm::Correct(_) => return denied,
        };
        let serving = (self.binding(gateway, &request.handle)).filter(|binding| {
            self.refers(binding, &request.source)
                && self.serves(binding, &request.source, Operation::Write)
        });
        let Some(binding) = serving else {
            return denied;
        };
        if self.store.unavailable {
            return WriteBody::Answered(WriteOutcome::Unavailable);
        }
        let (owner, principal) = (binding.owner.clone(), binding.request.principal.clone());
        // A write sent again takes no further effect, and one sent again as another write is refused.
        let sent_before = (self.store.effects.iter()).find(|effect| {
            effect.owner == owner
                && effect.principal == principal
                && effect.write_id == request.write_id
        });
        if let Some(effect) = sent_before {
            return if effect.form == request.form {
                let (key, revision) = (effect.key.clone(), effect.revision);
                WriteBody::Answered(WriteOutcome::Written { key, revision })
            } else {
                let refusal = Refusal::WriteIdReused;
                WriteBody::Refused { refusal }
            };
        }
        let shared = self.references == Some(ReferenceReaders::Workspace);
        let place = (self.store.references.iter()).position(|held| {
            held.key == *key && held.owner == owner && (shared || held.principal == principal)
        });
        let outcome = match (fields, place) {
            // The host names the current revision of its record, so a reference to that record is replaced.
            (Some(fields), place) => {
                let reference = Reference {
                    owner: owner.clone(),
                    principal: principal.clone(),
                    key: key.clone(),
                    revision,
                    fields: fields.clone(),
                    written: self.next_write(),
                };
                match place {
                    Some(place) => self.store.references[place] = reference,
                    None => self.store.references.push(reference),
                }
                let key = key.clone();
                WriteOutcome::Written { key, revision }
            }
            (None, None) => WriteOutcome::Missing,
            (None, Some(place)) if self.store.references[place].revision != revision => {
                let revision = self.store.references[place].revision;
                let key = key.clone();
                WriteOutcome::Changed { key, revision }
            }
            (None, Some(place)) => {
                self.store.references.remove(place);
                let key = key.clone();
                WriteOutcome::Written { key, revision }
            }
        };
        if matches!(outcome, WriteOutcome::Written { .. }) {
            self.store.effects.push(Effect {
                owner,
                principal,
                write_id: request.write_id.clone(),
                form: request.form.clone(),
                key: key.clone(),
                revision,
            });
        }
        WriteBody::Answered(outcome)
    }

    /// The source's coverage, and the binding's rows of the source read up to the scan bound, latest write first.
    fn scan(&self, binding: &Binding, source: &str, query: &str) -> (Coverage, Vec<&Row>) {
        // A query with no term matches nothing, so the scan reads no row and compares none: the report is
        // `complete` and `current`, also for a copy that is behind.
        if query_terms(query).is_empty() {
            let freshness = Freshness::Current;
            return (Coverage::Complete { freshness }, Vec::new());
        }
        let owner = binding.reached(source);
        let visible = |row: &&Row| row.visible_to(owner, binding.reader());
        // An alias may carry the copy's name, from which nothing follows.
        let behind = (self.store.behind.as_ref())
            .filter(|_| source == DERIVED_SOURCE && !binding.aliases.contains_key(source));
        // Freshness rests on the rows the source reaches alone: the copy is stale where they differ from it.
        let own = |rows: &'_ [Row]| -> Vec<(String, u64)> {
            (rows.iter())
                .filter(visible)
                .map(|row| (row.key.clone(), row.revision))
                .collect()
        };
        let freshness = if behind.is_some_and(|copy| own(copy) != own(&self.store.rows)) {
            Freshness::Stale
        } else {
            Freshness::Current
        };
        if self.store.unavailable {
            return (Coverage::Unavailable, Vec::new());
        }
        // A copy behind its records still never returns a record hidden since it was taken.
        let now_visible: Option<HashSet<&str>> = behind.map(|_| {
            (self.store.rows.iter())
                .filter(visible)
                .map(|row| row.key.as_str())
                .collect()
        });
        let rows = behind.unwrap_or(&self.store.rows);
        let mut visible: Vec<&Row> = (rows.iter())
            .filter(|row| {
                visible(row)
                    && (now_visible.as_ref()).is_none_or(|keys| keys.contains(row.key.as_str()))
            })
            .collect();
        visible.sort_by_key(|row| Reverse(row.written));
        let coverage = if visible.len() > self.store.scan_bound {
            visible.truncate(self.store.scan_bound);
            Coverage::Partial {
                gap: Gap::ScanBound,
                freshness,
            }
        } else {
            Coverage::Complete { freshness }
        };
        (coverage, visible)
    }

    fn row(&mut self, key: &str, revision: u64) -> Result<&mut Row, ProviderError> {
        (self.store.rows.iter_mut())
            .find(|row| row.live && row.key == key && row.revision == revision)
            .ok_or_else(|| ProviderError(format!("no live memory holds {key:?} at {revision}")))
    }

    /// The row a caution or a hide names, where the provider lists the source that serves both.
    fn marked(&mut self, key: &str, revision: u64) -> Result<&mut Row, ProviderError> {
        if !self.lists(CONTRACT_VERSION, CAUTIONED_SOURCE, Operation::Find) {
            return Err(ProviderError(format!(
                "{CAUTIONED_SOURCE:?} is no source this provider serves"
            )));
        }
        self.row(key, revision)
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
        retention: Some(Retention::Durable),
    }
}

impl Binding {
    /// Whether the binding is of version 2 and its Bind's `operations` list the word.
    fn takes(&self, word: &str) -> bool {
        let mut operations = self.request.operations.iter();
        self.version == CONTRACT_VERSION_2 && operations.any(|listed| listed == word)
    }

    /// Whether Bind's `sources` lists the source and no `end` named it.
    fn names(&self, source: &str) -> bool {
        (self.request.sources.iter()).any(|allowed| allowed == source)
    }

    /// The memory a served source reads: an alias's own, or that of Bind's workspace.
    fn reached(&self, source: &str) -> &Owner {
        self.aliases.get(source).unwrap_or(&self.owner)
    }

    /// The principal whose own rows the binding sees: Bind's, under version 2 alone.
    fn reader(&self) -> Option<&String> {
        (self.version == CONTRACT_VERSION_2).then_some(&self.request.principal)
    }
}

impl Row {
    /// Whether a binding of the owner may see the row, one that is a principal's own where the binding's `reader` is that
    /// principal alone, and every field of it lies within the contract's bounds.
    fn visible_to(&self, owner: &Owner, reader: Option<&String>) -> bool {
        let content = &self.memory.content;
        self.live
            && self.owner == *owner
            && (!self.memory.own || reader.is_some() && reader == self.memory.author.as_ref())
            && (reader.is_none()
                || (self.memory.author.iter())
                    .all(|name| (NAME_BYTES.0..=NAME_BYTES.1).contains(&name.len())))
            && [&content.category, &content.summary, &content.rationale]
                .iter()
                .all(|text| text.len() <= MAX_TEXT_FIELD_BYTES)
            && self.memory.writer.len() <= MAX_SOURCE_KIND_BYTES
            && self.memory.lineage.len() <= MAX_LINEAGE_BYTES
    }

    /// The label every answer that holds the row carries.
    fn label(&self) -> Label {
        self.caution.map_or(Label::Inferred, Caution::label)
    }

    /// What a Read answers of the row beside its text, with the names and the row's own scope where the binding is sent them.
    fn provenance(&self, is_attributed: bool) -> Provenance {
        let stated = is_attributed.then(|| self.attribution());
        let stated = stated.unwrap_or(Attribution::WORKSPACE);
        Provenance {
            source_kind: self.memory.writer.clone(),
            lineage: self.memory.lineage.clone(),
            label: Some(self.label()),
            scope: stated.scope,
            author: stated.author,
            applies_to: stated.applies_to,
        }
    }

    /// What an answer under version 2 says of who sees the row, who wrote it and whom it applies to.
    fn attribution(&self) -> Attribution {
        let Memory { author, own, .. } = &self.memory;
        let (scope, applies_to) = if *own {
            (Scope::Principal, author.clone())
        } else {
            (Scope::Workspace, None)
        };
        Attribution {
            scope,
            author: author.clone(),
            applies_to,
        }
    }
}

impl Reference {
    /// What an answer says of who finds the reference and who handed it in.
    fn attribution(&self, shared: bool) -> Attribution {
        let author = Some(self.principal.clone());
        let (scope, applies_to) = if shared {
            (Scope::Workspace, None)
        } else {
            (Scope::Principal, author.clone())
        };
        Attribution {
            scope,
            author,
            applies_to,
        }
    }
}

/// An outer `None` means the line decoded. For a malformed line, the inner `Option` carries the request id when
/// the line yielded one.
fn malformed(line: &[u8]) -> Option<Option<String>> {
    decode_request(line)
        .err()
        .map(|Malformed { request_id }| request_id)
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

fn random_hex() -> Result<String, ProviderError> {
    let mut bits = [0_u8; 32];
    getrandom::getrandom(&mut bits)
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
        // A store that cannot be reached takes no write, as a provider over a real store cannot make one.
        if self.store.unavailable && !matches!(statement, Statement::Workspace { .. }) {
            return Err(ProviderError(
                "the store is unavailable and takes no write".into(),
            ));
        }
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
            Statement::Put { memory, .. } if memory.own && memory.author.is_none() => {
                Err(ProviderError(OWN_WITHOUT_AUTHOR.into()))
            }
            Statement::Put { workspace, memory } => {
                let owner = (self.store.owners.get(workspace).cloned())
                    .ok_or_else(|| ProviderError(format!("no statement names {workspace:?}")))?;
                // Key generation is independent of write order.
                let key = format!("scripted/{}", random_hex()?);
                if self.store.rows.iter().any(|row| row.key == key) {
                    return Err(ProviderError("the random source repeated a key".into()));
                }
                let written = self.next_write();
                self.store.rows.push(Row {
                    owner,
                    key: key.clone(),
                    revision: FIRST_REVISION,
                    written,
                    memory: memory.clone(),
                    live: true,
                    caution: None,
                });
                Ok(Some(Stored {
                    key,
                    revision: FIRST_REVISION,
                }))
            }
            Statement::Correct {
                key,
                revision,
                summary,
                rationale,
            } => {
                let corrected = (self.row(key, *revision)?.revision)
                    .checked_add(REVISION_STEP)
                    .filter(|corrected| *corrected <= MAX_REVISION)
                    .ok_or_else(|| ProviderError(format!("{key:?} has no revision left")))?;
                let written = self.next_write();
                let row = self.row(key, *revision)?;
                row.revision = corrected;
                row.written = written;
                row.caution = None;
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
            Statement::Caution {
                key,
                revision,
                caution,
            } => {
                self.marked(key, *revision)?.caution = Some(*caution);
                Ok(None)
            }
            Statement::Hide { key, revision } => {
                self.marked(key, *revision)?.live = false;
                Ok(None)
            }
        }
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        match state {
            StoreState::Unavailable => self.store.unavailable = true,
            StoreState::Restarted => self.store.gateways.clear(),
            StoreState::Behind { source }
                if source == DERIVED_SOURCE
                    && self.lists(CONTRACT_VERSION, source, Operation::Find) =>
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
        if let Some(request_id) = malformed(&sent.line()) {
            let body = BindBody::Refused {
                refusal: Refusal::MalformedRequest,
                versions: None,
            };
            return Ok(BindAnswer { request_id, body });
        }
        let request = sent.request.clone();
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
        let Some(version) = choose_version(&request.versions, self.versions) else {
            return refused(Refusal::UnsupportedVersion, Some(self.versions.to_vec()));
        };
        let directory = request.directory.as_ref();
        let owner = match self.resolved(&request.workspace, directory, request.existing_project) {
            Ok(owner) => owner,
            Err(refusal) => return refused(refusal, None),
        };
        let handle = random_hex()?;
        let scope = BindingScope {
            workspace: request.workspace.clone(),
            principal: request.principal.clone(),
        };
        let binding = Binding {
            handle: handle.clone(),
            version,
            owner,
            aliases: HashMap::new(),
            request,
        };
        (self.store.gateways).insert(gateway.to_owned(), Some(binding));
        // A binding of version 1 names no retention class.
        let named = |of: &Capability| Capability {
            retention: of.retention.filter(|_| version == CONTRACT_VERSION_2),
            ..of.clone()
        };
        let body = BindBody::Bound {
            version,
            handle,
            capabilities: self.listed(version).map(named).collect(),
            scope,
        };
        Ok(BindAnswer { request_id, body })
    }

    fn reach(
        &mut self,
        gateway: &str,
        sent: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let request = &sent.request;
        if let Some(request_id) = self.unserved(&sent.line(), &request.request_id) {
            let refusal = Refusal::MalformedRequest;
            let body = ReachBody::Refused { refusal };
            return Ok(ReachAnswer { request_id, body });
        }
        let body = match self.mapping(gateway, request) {
            Ok(aliases) => {
                let binding = self.store.gateways.get_mut(gateway).expect("it is bound");
                let binding = binding.as_mut().expect("its binding stands");
                binding.aliases = aliases;
                binding.request.operations.retain(|word| word != REACH_WORD);
                let outcome = ReachOutcome::Reached;
                ReachBody::Answered { outcome }
            }
            Err(body) => body,
        };
        let request_id = Some(request.request_id.clone());
        Ok(ReachAnswer { request_id, body })
    }

    fn end(&mut self, gateway: &str, sent: &Sent<EndRequest>) -> Result<EndAnswer, ProviderError> {
        let request = &sent.request;
        if let Some(request_id) = self.unserved(&sent.line(), &request.request_id) {
            let refusal = Refusal::MalformedRequest;
            let body = EndBody::Refused { refusal };
            return Ok(EndAnswer { request_id, body });
        }
        let allowed = |binding: &&Binding| binding.takes(END_WORD);
        let allowed = self.binding(gateway, &request.handle).filter(allowed);
        let outcome = if allowed.is_some() {
            let held = self.store.gateways.get_mut(gateway).expect("it is bound");
            match (&request.source, &mut *held) {
                (Some(source), Some(binding)) => {
                    binding.request.sources.retain(|listed| listed != source);
                    binding.aliases.remove(source);
                }
                _ => *held = None,
            }
            EndOutcome::Ended
        } else {
            EndOutcome::Denied
        };
        let request_id = Some(request.request_id.clone());
        let body = EndBody::Answered { outcome };
        Ok(EndAnswer { request_id, body })
    }

    fn write(
        &mut self,
        gateway: &str,
        sent: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let own = &sent.request.request_id;
        // A provider that keeps no references does not define the form `refer`, and refuses its line.
        let undefined =
            self.references.is_none() && matches!(sent.request.form, WriteForm::Refer(_));
        let (request_id, body) = match self.unserved(&sent.line(), own) {
            Some(request_id) => {
                let refusal = Refusal::MalformedRequest;
                (request_id, WriteBody::Refused { refusal })
            }
            None if undefined => {
                let refusal = Refusal::MalformedRequest;
                (Some(own.clone()), WriteBody::Refused { refusal })
            }
            None => (Some(own.clone()), self.written(gateway, &sent.request)),
        };
        Ok(WriteAnswer { request_id, body })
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
        if let Some(request_id) = malformed(&sent.line()) {
            return refused(request_id);
        }
        let request = &sent.request;
        // The ranges step refuses candidates the capabilities do not take before the handle.
        if let Some(entries) = &request.candidates
            && !(request.sources.iter().any(|source| self.takes(source))
                && entries.iter().all(|entry| self.takes(&entry.source)))
        {
            return refused(Some(request.request_id.clone()));
        }
        let binding = self.binding(gateway, &request.handle);
        let mut scanned = Vec::new();
        let mut candidates: Vec<(usize, &Candidate)> = Vec::new();
        let mut references: Vec<(usize, &Reference)> = Vec::new();
        let mut sources = Vec::new();
        for (place, source) in request.sources.iter().enumerate() {
            let serving = binding.filter(|it| self.serves(it, source, Operation::Find));
            let coverage = match serving {
                None => Coverage::Denied,
                Some(_) if self.takes(source) => {
                    let entries = request.candidates.iter().flatten();
                    candidates.extend(entries.map(|entry| (place, entry)));
                    let freshness = Freshness::Current;
                    Coverage::Complete { freshness }
                }
                Some(binding) if self.refers(binding, source) => {
                    let (coverage, held) = self.held(binding, &request.query);
                    references.extend(held.into_iter().map(|held| (place, held)));
                    coverage
                }
                Some(binding) => {
                    let (coverage, rows) = self.scan(binding, source, &request.query);
                    scanned.extend(rows.into_iter().map(|row| (place, row)));
                    coverage
                }
            };
            let source = source.clone();
            sources.push(SourceReport { source, coverage });
        }
        // A Find that saw the store lost answers nothing of any source it searched, the candidates among them.
        if (sources.iter()).any(|report| report.coverage == Coverage::Unavailable) {
            candidates.clear();
            references.clear();
            for report in &mut sources {
                if report.coverage != Coverage::Denied {
                    report.coverage = Coverage::Unavailable;
                }
            }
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
            .chain(candidates.iter().map(|(_, entry)| entry.matched_text()))
            .chain(references.iter().map(|(_, held)| held.fields.join("\n")))
            .collect();
        // A write is numbered from 1, so a memory stands ahead of a candidate that holds as many terms. Equal ranks take
        // the order of the Find's sources, and then the keys' byte order. A reference ranks as a candidate does.
        let orders: Vec<(u64, Vec<u8>)> = (scanned.iter())
            .map(|&(place, row)| (row.written, place, &row.key))
            .chain((candidates.iter()).map(|&(place, entry)| (0, place, &entry.key)))
            .chain((references.iter()).map(|&(place, held)| (0, place, &held.key)))
            .map(|(recency, place, key)| (recency, [&place.to_be_bytes(), key.as_bytes()].concat()))
            .collect();
        let entries: Vec<RankEntry<'_>> = (orders.iter().zip(&texts))
            .map(|((recency, id), text)| RankEntry {
                text,
                recency: *recency,
                id,
            })
            .collect();
        let shared = self.references == Some(ReferenceReaders::Workspace);
        let results = rank(&request.query, request.limit as usize, &entries)
            .into_iter()
            .map(|position| {
                let behind = position.checked_sub(scanned.len() + candidates.len());
                if let Some(&(place, held)) = behind.and_then(|at| references.get(at)) {
                    return FindResult {
                        source: request.sources[place].clone(),
                        key: held.key.clone(),
                        revision: held.revision,
                        label: None,
                        provenance: Some(held.attribution(shared)),
                    };
                }
                let Some(&(place, row)) = scanned.get(position) else {
                    let (_, entry) = candidates[position - scanned.len()];
                    return FindResult {
                        source: entry.source.clone(),
                        key: entry.key.clone(),
                        revision: entry.revision,
                        label: None,
                        provenance: None,
                    };
                };
                let record = (self.store.rows.iter()).find(|record| record.key == row.key);
                FindResult {
                    source: request.sources[place].clone(),
                    key: row.key.clone(),
                    revision: row.revision,
                    label: Some(record.unwrap_or(row).label()),
                    provenance: binding.and_then(Binding::reader).map(|_| row.attribution()),
                }
            })
            .collect();
        let body = FindBody::Found { results, sources };
        Ok(FindAnswer {
            request_id: Some(request.request_id.clone()),
            body,
        })
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        if let Some(request_id) = malformed(&sent.line()) {
            let body = ReadBody::Refused {
                refusal: Refusal::MalformedRequest,
            };
            return Ok(ReadAnswer { request_id, body });
        }
        let request = &sent.request;
        // `denied` is decided from the binding alone, before any row is looked at.
        let binding = self
            .binding(gateway, &request.handle)
            .filter(|binding| self.serves(binding, &request.source, Operation::Read));
        let outcome = match binding {
            None => ReadOutcome::Denied,
            Some(_) if self.store.unavailable => ReadOutcome::Unavailable,
            Some(binding) if self.refers(binding, &request.source) => {
                let held = (self.store.references.iter())
                    .find(|held| held.key == request.key && self.reads(binding, held));
                match held {
                    None => ReadOutcome::Missing,
                    Some(held) if held.revision == request.revision => ReadOutcome::Reference {
                        revision: held.revision,
                    },
                    Some(held) => ReadOutcome::Changed {
                        key: held.key.clone(),
                        revision: held.revision,
                    },
                }
            }
            Some(binding) => {
                let owner = binding.reached(&request.source);
                let found = (self.store.rows.iter())
                    .find(|row| row.key == request.key && row.visible_to(owner, binding.reader()));
                match found {
                    None => ReadOutcome::Missing,
                    Some(row) if row.revision == request.revision => ReadOutcome::Content {
                        revision: row.revision,
                        content: row.memory.content.clone(),
                        provenance: row.provenance(binding.reader().is_some()),
                    },
                    Some(row) => ReadOutcome::Changed {
                        key: row.key.clone(),
                        revision: row.revision,
                    },
                }
            }
        };
        Ok(ReadAnswer {
            request_id: Some(request.request_id.clone()),
            body: ReadBody::Answered(outcome),
        })
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.store.gateways.remove(gateway);
        Ok(())
    }
}
