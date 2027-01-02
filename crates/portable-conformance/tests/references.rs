//! The cases of `host_references` and of an alias whose name is like it: each fails on the scripted provider with one
//! planted fault, at the step that holds the rule the fault breaks, and Bind's check takes no capability of an alias.

use std::collections::{BTreeSet, HashMap};

use portable_conformance::{
    Case, CaseResult, Memory, Opened, Provider, ProviderError, ScriptedProvider, Sent, Statement,
    StoreState, Stored, fixtures_version_3_dir, run,
};
use portable_contract::{
    Attribution, BindAnswer, BindBody, BindRequest, Capability, Coverage, EndAnswer, EndRequest,
    FindAnswer, FindBody, FindRequest, FindResult, Freshness, Gap, Label, MAX_REVISION,
    MemoryContent, Operation, ReachAnswer, ReachBody, ReachOutcome, ReachRequest, ReachSource,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest, ReferForm, Refusal, Retention, RetireForm,
    WriteAnswer, WriteBody, WriteForm, WriteOutcome, WriteRequest,
};
use serde_json::{Map, Value, json};

const SOURCE: &str = "host_references";

/// What a faulty provider compares of a `retire` with what stands, in the place of an order at or above the standing one.
#[derive(Debug, Clone, Copy, PartialEq)]
enum By {
    Revision,
    OrderAndRevision,
    EqualOrder,
    OrderAsText,
}

/// What a faulty provider does with a pass.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Passes {
    /// It refuses each line of one, as a build that does not know the form.
    Refuses,
    /// A close is answered `closed` and retires nothing.
    RetiresNothing,
    /// A close of any count is taken.
    AtAnyCount,
    /// A `refer` that is `changed` names no key.
    NamesWhatIsWrittenAlone,
    /// A close retires what a `refer` with no name handed in since the begin, or one sent again what was handed in since.
    RetiresWhatHasNoName,
    RunsAgain,
    /// A begin that is sent again begins another pass.
    BeginsAnew,
    /// A close retires a key of each principal, or of the principal in another workspace.
    RetiresAcrossPrincipals,
    RetiresAcrossWorkspaces,
    /// A close behind a taken one is not held to its count.
    AtAnyCountBehindAClose,
    /// A close with the count 0 is answered `closed` and retires nothing.
    TakesNoneForNothing,
    /// A close is answered `partial` ahead of its `closed`, as a provider may that takes it in parts, or never `closed`.
    ClosesInParts,
    NeverCloses,
}

/// One planted fault of the provider.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fault {
    Of(Passes),
    /// A `reach` that names the source is answered `reached`, or with this refusal.
    AnswersTheName(Option<Refusal>),
    /// An alias that a denied `reach` named beside the source is reported as searched by a Find, or `missing` by a Read.
    SearchesAnUnmappedAlias,
    TellsAnUnmappedAlias,
    /// A `reach` of a workspace that another gateway has named, its `reach` denied or not, is denied.
    BarsAWorkspace,
    /// A `reach` is denied where a name begins `host_`, or begins with the source's name.
    DeniesAHostName,
    DeniesALongerName,
    /// A `reach` of Bind's own workspace is refused as malformed ahead of the name that it gives, or one of a workspace that
    /// a statement maps as unresolved.
    ResolvesAheadOfTheName,
    ResolvesTheDirectoryFirst,
    /// Bind's answer lists this capability, in the place of its own of the source.
    Lists(&'static str, &'static [Operation], bool, Option<Retention>),
    /// The revision stands in the place of each `order`, or the count of the `write`s sent so far.
    OrdersByRevision,
    OrdersByArrival,
    /// A Bind of a workspace that names an existing project binds the workspace by its own name, or a `retire` of a key that
    /// was handed in under the project's other name is `missing`.
    BindsByTheName,
    RetiresByTheName,
    /// A `write` whose `write_id` its gateway has sent before is answered as the first of them.
    TellsByWriteId,
    /// A `write` that is `written` names this key, or a revision so far above the one sent.
    WritesAnotherPair(Option<&'static str>, u64),
    /// The same `refer` sent again under its own `write_id`, or under another alone, is `changed`.
    ChangesAtAResend,
    ComparesTheWriteId,
    /// A `refer` at the standing order with the standing fields is `written` at any revision.
    PassesOverTheRevision,
    /// A `refer` that differs from the last one in a lower order alone is `written`, or one of the standing revision at a higher
    /// order is `changed`.
    PassesOverTheOrder,
    PassesOverAHigherOrder,
    /// A `refer` is held to the order of its principal's key in another workspace.
    OrdersAcrossWorkspaces,
    /// A `refer` that is `changed` at the pair that stands takes effect all the same.
    TakesALateRefer,
    /// The order of a key ends with its `retire`, or at a restart behind one or beside the pair that stands, or it is known
    /// to the host session that handed the key in alone.
    ForgetsTheOrder,
    ForgetsAtARestart,
    ForgetsAStandingOrderAtARestart,
    OrdersForItsSessionAlone,
    /// What stood ahead of a restart is found no more until the next `write`.
    LosesAtARestart,
    /// Behind a restart, until the next `write`, a Find names what stands by a field of an earlier hand-in too, or each
    /// reference at the first revision that was handed in.
    FindsEarlierFieldsAtARestart,
    FindsTheFirstRevisionAtARestart,
    /// A `refer` that is `missing` takes effect all the same.
    TakesAMissingRefer,
    /// A `refer` keeps the fields of the earlier ones beside its own, once so many `write`s were sent, or gives its own to
    /// every binding's reference of its key.
    KeepsEarlierFields(usize),
    SharesTheFields,
    /// A `write` of this form that is `denied` or refused, since its binding lacks what the second word names, takes effect all
    /// the same, which the next Find on a binding that allows it shows.
    TakesADenied(&'static str, &'static str),
    /// A Find of the source is answered though its binding lacks what the word names.
    FindsADenied(&'static str),
    /// A `retire` of this source that is `missing` takes out what stands under the pair in the other.
    RetiresAcrossSources(&'static str),
    /// A `changed` answer names another key than the one sent.
    NamesAnotherKey,
    /// An `end` of the source on a gateway retires what the gateway handed in.
    RetiresAtAnEnd,
    /// A `retire` that is `written` changes nothing, takes each key of its principal, or tells a retired key from others.
    KeepsARetired,
    RetiresEveryKey,
    MissesARetired,
    /// A `retire` that is `changed` or `missing` is answered `written`.
    AcknowledgesAChangedRetire,
    RetiresAnUnknownKey,
    /// A `retire` of a key never handed in is `missing` once and keeps the key as a retired one, or a `retire` is `written` at
    /// each revision below the one that stands.
    KeepsAnUnknownRetired,
    RetiresBelow,
    /// A `retire` takes out what stands by another comparison. Where `true` it is answered so, else as the rule has it.
    Judges(By, bool),
    /// A later hand-in at or below the order of a `retire` is taken out too, and told `missing` where the first word is
    /// `true`, else `written`. The `retire` was `missing` where the second is `true`, and had another answer where it is not.
    RaisesTheOrder(bool, bool),
    /// A `retire` that is `written` names the pair that stood in the place of the one sent.
    NamesWhatStood,
    /// A `retire` of this source is taken though it lacks its `order`, or holds one that the source does not take.
    TakesAMisplacedOrder(&'static str),
    /// A `retire` of this source that is refused takes out what stands all the same.
    RetiresThoughRefused,
    /// A `retire` takes the pair out of another workspace of its principal.
    RetiresAcrossWorkspaces,
    /// A `refer` past the bound of its fields' bytes, or of their count, is taken.
    TakesACandidatesBytes,
    TakesASeventeenthField,
    /// A term is sought across the fields as one text.
    JoinsTheFields,
    /// A `refer` of `memory` or of an alias leaves a memory in the workspace, though it is denied.
    MakesAMemory,
    /// A `put` or a `correct` of the source leaves a reference, though it is denied.
    HandsInAPut,
    HandsInACorrect,
    /// A Find of the source says `current` behind a term, or `stale` with none.
    SaysCurrent,
    SaysCurrentPastTheBound,
    SaysStaleWithNoTerm,
    /// A Find answers the references of another principal of the workspace, or of the principal in another workspace.
    FindsAcrossPrincipals,
    FindsAcrossWorkspaces,
    /// A Find answers the references of a workspace that its binding reaches by an alias.
    FindsInAReachedWorkspace,
    /// The limit is cut ahead of the check of the principal and of the workspace.
    CutsAheadOfTheOwner,
    /// The store answers on behind its loss.
    PassesOverTheLoss,
    /// A Find of the source leaves out what another gateway handed in.
    FindsForItsGatewayAlone,
    /// A Find of the source under version 1 is searched.
    ServesVersion1,
    /// A Read of the source answers `missing` for a key behind this many `write`s.
    TellsAKeyBehind(usize),
    /// A result carries a label or a provenance, or another key or revision than the one handed in.
    SendsALabel,
    SendsAProvenance,
    TrimsAKey,
    EndsARevisionEarly,
    /// A Find of the source answers as many of another principal's in place of its own, or each at the first revision that
    /// was handed in.
    FindsAnothersInstead,
    FindsTheFirstRevision,
    /// A put returns the pair `doc-1` at 7, which every answer of the memory then gives. With it a result of the source
    /// carries the memory's provenance where `true`, or a Read of the pair answers `missing`.
    SharesAKey(bool),
    SharesAKeyAndMissesIt,
    /// Bind's answer lists the source on a binding of version 1.
    ListsOnVersion1,
    /// The scan bound holds for no reference, or counts those of every principal, of the principal in every workspace, or
    /// retired ones.
    BoundsNoReference,
    CountsEveryPrincipal,
    CountsEveryWorkspace,
    CountsRetired,
    /// A delete of a workspace leaves what was handed in for it, takes what was handed in for another too, takes the orders
    /// too, or bars the keys for good.
    LeavesPointersAtADelete,
    TakesEveryPointerAtADelete,
    ForgetsTheOrderAtADelete,
    BarsAKeyAtADelete,
}

/// The scripted provider with the fault, and what it was sent.
struct Faulty {
    inner: ScriptedProvider,
    fault: Fault,
    /// Each gateway's Bind and handle.
    binds: HashMap<String, (BindRequest, String)>,
    writes: Vec<(String, WriteRequest, WriteBody)>,
    reached: BTreeSet<String>,
    /// The gateway and the workspace of each entry of a `reach`.
    maps: BTreeSet<(String, String)>,
    /// The denied `write`s that take effect at the next Find.
    denied: Vec<WriteRequest>,
    scan_bound: usize,
    /// The pair that the latest put returned.
    stored: Option<Stored>,
    /// How many `write`s came ahead of the latest restart.
    restarted: Option<usize>,
    /// The workspace of the latest delete, and how many came ahead of it.
    deleted: Option<(String, usize)>,
}

impl Faulty {
    fn new(fault: Fault) -> Self {
        Self {
            inner: ScriptedProvider::both_versions().with_write(),
            fault,
            binds: HashMap::new(),
            writes: Vec::new(),
            reached: BTreeSet::new(),
            maps: BTreeSet::new(),
            denied: Vec::new(),
            scan_bound: usize::MAX,
            stored: None,
            restarted: None,
            deleted: None,
        }
    }

    fn shares_a_key(&self) -> bool {
        matches!(
            self.fault,
            Fault::SharesAKey(_) | Fault::SharesAKeyAndMissesIt
        )
    }

    /// The revision and the order of what stands under the key by the answers so far.
    fn standing(&self, key: &str) -> Option<(u64, u64)> {
        let mut standing = None;
        for (_, write, body) in &self.writes {
            let is_written = matches!(body, WriteBody::Answered(WriteOutcome::Written { .. }));
            match &write.form {
                WriteForm::Refer(it) if it.key == key && is_written => {
                    standing = Some((it.revision, it.order));
                }
                WriteForm::Retire(it) if it.key == key && is_written => standing = None,
                _ => {}
            }
        }
        standing
    }

    /// What the gateway's binding lacks for the operation on the source: another version, the source, the operation, or what
    /// an `end` took.
    fn lacks(&self, gateway: &str, operation: &str) -> &'static str {
        let own = &self.binds[gateway].0;
        if own.versions != [3] {
            "version 3"
        } else if !own.sources.iter().any(|source| source == SOURCE) {
            "the source"
        } else if !own.operations.iter().any(|word| word == operation) {
            "the operation"
        } else {
            "an end"
        }
    }

    /// The answer to `sent`, a `refer` or a `pass`, by a provider with the fault.
    fn passes(
        &mut self,
        fault: Passes,
        gateway: &str,
        mut sent: WriteRequest,
    ) -> Result<WriteBody, ProviderError> {
        use WriteOutcome::{Closed, Miscounted};
        let begins = self.writes.iter().filter(|(on, write, _)| {
            on == gateway && matches!(&write.form, WriteForm::Pass(it) if it.count.is_none())
        });
        let own = begins.count();
        let mut is_named = true;
        match &mut sent.form {
            WriteForm::Refer(refer) => {
                let standing = self.standing(&refer.key);
                let is_below = standing.is_some_and(|(_, order)| refer.order < order);
                match fault {
                    Passes::NamesWhatIsWrittenAlone if is_below => refer.pass = None,
                    Passes::BeginsAnew => refer.pass = Some(own.to_string()),
                    _ => {}
                }
                is_named = refer.pass.is_some();
            }
            WriteForm::Pass(pass) => {
                if fault == Passes::BeginsAnew {
                    pass.name = (own + usize::from(pass.count.is_none())).to_string();
                }
            }
            _ => unreachable!("it is a `refer` or a `pass`"),
        }
        if fault == Passes::Refuses && is_named {
            let refusal = Refusal::MalformedRequest;
            return Ok(WriteBody::Refused { refusal });
        }
        let body = self.sends(gateway, &sent, sent.form.clone())?;
        let WriteBody::Answered(outcome) = &body else {
            return Ok(body);
        };
        match (fault, outcome, &mut sent.form) {
            (Passes::AtAnyCount, Miscounted { named }, WriteForm::Pass(pass)) => {
                pass.count = Some(*named);
                return self.sends(gateway, &sent, sent.form.clone());
            }
            (Passes::RetiresNothing, Closed { retired: 1 }, _) => {
                self.sends(gateway, &sent, refer("doc-4", 1, 1000, &["delta"]))?;
            }
            (Passes::RetiresWhatHasNoName, Closed { retired: 1 }, _) if own > 1 => {
                self.sends(gateway, &sent, retire("doc-5", 1))?;
            }
            (Passes::RunsAgain, Closed { retired: 0 }, _) => {
                self.sends(gateway, &sent, retire("doc-4", 1))?;
            }
            (Passes::AtAnyCountBehindAClose, Miscounted { .. }, _) => {
                let closed = WriteBody::Answered(Closed { retired: 0 });
                let is_taken = |(_, _, told): &(_, _, WriteBody)| {
                    matches!(told, WriteBody::Answered(Closed { .. }))
                };
                if self.writes.iter().any(is_taken) {
                    return Ok(closed);
                }
            }
            (Passes::TakesNoneForNothing, Closed { .. }, WriteForm::Pass(pass))
                if pass.count == Some(0) =>
            {
                self.sends(gateway, &sent, refer("doc-1", 1, 1000, &["delta"]))?;
                return Ok(WriteBody::Answered(Closed { retired: 0 }));
            }
            (Passes::ClosesInParts, &Closed { retired }, _) if retired > 0 => {
                return Ok(WriteBody::Answered(WriteOutcome::Partial { retired }));
            }
            (Passes::NeverCloses, &Closed { retired }, _) => {
                return Ok(WriteBody::Answered(WriteOutcome::Partial { retired }));
            }
            (Passes::RetiresAcrossWorkspaces, Closed { retired: 2 }, _) => {
                let (on, write, _) = (self.writes.iter().find(|(on, ..)| on != gateway))
                    .unwrap()
                    .clone();
                self.sends(&on, &write, retire("doc-1", 1))?;
            }
            (Passes::RetiresAcrossPrincipals, Closed { retired: 1 }, _) => {
                let (on, write, _) = self.writes[0].clone();
                self.sends(&on, &write, retire("doc-4", 1))?;
            }
            _ => {}
        }
        Ok(body)
    }

    /// The `write` as its gateway would send it with this form.
    fn sends(
        &mut self,
        gateway: &str,
        sent: &WriteRequest,
        form: WriteForm,
    ) -> Result<WriteBody, ProviderError> {
        let source = SOURCE.to_owned();
        let request = WriteRequest {
            source,
            form,
            ..sent.clone()
        };
        let extra = Map::new();
        Ok(self.inner.write(gateway, &Sent { request, extra })?.body)
    }
}

/// A `refer` of the key at the revision and the order.
fn refer(key: &str, revision: u64, order: u64, fields: &[&str]) -> WriteForm {
    let (key, fields) = (key.to_owned(), fields.iter().map(|it| (*it).to_owned()));
    WriteForm::Refer(ReferForm {
        key,
        revision,
        order,
        fields: fields.collect(),
        pass: None,
    })
}

fn hands_in(form: &WriteForm, key: &str) -> bool {
    matches!(form, WriteForm::Refer(it) if it.key == key)
}

fn same_fields(one: &WriteForm, other: &WriteForm) -> bool {
    matches!((one, other), (WriteForm::Refer(one), WriteForm::Refer(other)) if one.fields == other.fields)
}

/// A `retire` of the key at the revision, which takes out whatever stands.
fn retire(key: &str, revision: u64) -> WriteForm {
    let key = key.to_owned();
    let order = Some(MAX_REVISION);
    WriteForm::Retire(RetireForm {
        key,
        revision,
        order,
    })
}

/// A result of the source, as a Find answers one.
fn reference(key: String, revision: u64) -> FindResult {
    FindResult {
        source: SOURCE.to_owned(),
        key,
        revision,
        label: None,
        provenance: None,
    }
}

impl Provider for Faulty {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        *self = Self::new(self.fault);
        self.scan_bound = scan_bound.map_or(usize::MAX, |bound| bound as usize);
        let bounded = self.fault != Fault::BoundsNoReference;
        self.inner.open(scan_bound.filter(|_| bounded))
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let stored = self.inner.seed(statement)?;
        if let Statement::Delete { workspace } = statement {
            self.deleted = Some((workspace.clone(), self.writes.len()));
        }
        if !self.shares_a_key() {
            return Ok(stored);
        }
        self.stored = stored;
        let (key, revision) = ("doc-1".to_owned(), 7);
        Ok(Some(Stored { key, revision }))
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        if *state == StoreState::Restarted {
            self.restarted = Some(self.writes.len());
        }
        if self.fault == Fault::PassesOverTheLoss {
            return Ok(());
        }
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let mut told = sent.clone();
        told.request.existing_project &= self.fault != Fault::BindsByTheName;
        let mut answer = self.inner.bind(gateway, &told)?;
        if let BindBody::Bound {
            capabilities,
            handle,
            ..
        } = &mut answer.body
        {
            let bound = (sent.request.clone(), handle.clone());
            self.binds.insert(gateway.to_owned(), bound);
            if self.fault == Fault::ListsOnVersion1 && sent.request.versions == [1] {
                capabilities.push(Capability {
                    source: SOURCE.to_owned(),
                    operations: vec![Operation::Find, Operation::Write],
                    candidates: false,
                    retention: None,
                });
            }
            if let Fault::Lists(source, operations, candidates, retention) = self.fault {
                capabilities.retain(|listed| listed.source != source);
                capabilities.push(Capability {
                    source: source.to_owned(),
                    operations: operations.to_vec(),
                    candidates,
                    retention,
                });
            }
        }
        Ok(answer)
    }

    fn reach(
        &mut self,
        gateway: &str,
        sent: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let mut answer = self.inner.reach(gateway, sent)?;
        let named = || sent.request.sources.iter().map(|entry| &entry.source);
        self.reached.extend(named().cloned());
        let entries = sent.request.sources.iter();
        let is_barred = (self.maps.iter())
            .any(|(on, of)| on != gateway && entries.clone().any(|entry| entry.workspace == *of));
        (self.maps).extend(entries.map(|entry| (gateway.to_owned(), entry.workspace.clone())));
        let own = self.binds[gateway].0.workspace.clone();
        let is_own = |entry: &ReachSource| entry.workspace == own;
        let is_mapped = |entry: &ReachSource| entry.existing_project;
        let outcome = ReachOutcome::Denied;
        let denied = ReachBody::Answered { outcome };
        match self.fault {
            Fault::AnswersTheName(refusal) if named().any(|source| source == SOURCE) => {
                let outcome = ReachOutcome::Reached;
                let reached = ReachBody::Answered { outcome };
                answer.body = refusal.map_or(reached, |refusal| ReachBody::Refused { refusal });
            }
            Fault::ResolvesAheadOfTheName if sent.request.sources.iter().any(is_own) => {
                let refusal = Refusal::MalformedRequest;
                answer.body = ReachBody::Refused { refusal };
            }
            Fault::ResolvesTheDirectoryFirst if sent.request.sources.iter().any(is_mapped) => {
                let refusal = Refusal::DirectoryUnresolved;
                answer.body = ReachBody::Refused { refusal };
            }
            Fault::BarsAWorkspace if is_barred => answer.body = denied,
            Fault::DeniesAHostName if named().any(|source| source.starts_with("host_")) => {
                answer.body = denied;
            }
            Fault::DeniesALongerName if named().any(|source| source.starts_with(SOURCE)) => {
                answer.body = denied;
            }
            _ => {}
        }
        Ok(answer)
    }

    fn end(&mut self, gateway: &str, sent: &Sent<EndRequest>) -> Result<EndAnswer, ProviderError> {
        if self.fault == Fault::RetiresAtAnEnd {
            for (on, write, _) in self.writes.clone() {
                if let WriteForm::Refer(refer) = &write.form
                    && on == gateway
                {
                    self.sends(gateway, &write, retire(&refer.key, refer.revision))?;
                }
            }
        }
        self.inner.end(gateway, sent)
    }

    fn write(
        &mut self,
        gateway: &str,
        sent: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let request = &sent.request;
        let mut told = sent.clone();
        let earlier = |of: &dyn Fn(&WriteRequest) -> bool| {
            let mut writes = self.writes.iter();
            writes.find(|(on, write, _)| on == gateway && of(write))
        };
        let receipt = earlier(&|write| write.write_id == request.write_id);
        let receipt = receipt.map(|(_, _, body)| body.clone());
        let is_reused = receipt.is_some();
        if let Some(body) = receipt.filter(|_| self.fault == Fault::TellsByWriteId) {
            let request_id = Some(request.request_id.clone());
            return Ok(WriteAnswer { request_id, body });
        }
        let own = self.binds[gateway].0.clone();
        let is_again = earlier(&|write| write.form == request.form).is_some();
        let has_its_order = earlier(&|write| match (&write.form, &request.form) {
            (WriteForm::Refer(first), WriteForm::Refer(sent)) => {
                (&first.key, first.order, &first.fields) == (&sent.key, sent.order, &sent.fields)
            }
            _ => false,
        })
        .is_some();
        if let WriteForm::Refer(form) = &mut told.request.form {
            match self.fault {
                Fault::OrdersByRevision => form.order = form.revision,
                Fault::OrdersByArrival => form.order = self.writes.len() as u64,
                Fault::TakesACandidatesBytes if form.fields.len() <= 16 => form.fields.clear(),
                Fault::TakesASeventeenthField => form.fields.truncate(16),
                Fault::KeepsEarlierFields(from) if self.writes.len() >= from => {
                    for (_, write, _) in self
                        .writes
                        .iter()
                        .filter(|(_, it, _)| hands_in(&it.form, &form.key))
                    {
                        if let WriteForm::Refer(first) = &write.form {
                            form.fields.extend(first.fields.clone());
                        }
                    }
                }
                Fault::JoinsTheFields if form.fields.len() == 2 => {
                    form.fields = vec![form.fields.concat()]
                }
                _ => {}
            }
        }
        if let WriteForm::Retire(form) = &mut told.request.form
            && self.fault == Fault::OrdersByRevision
        {
            form.order = Some(form.revision);
        }
        if let Fault::Judges(by, _) = self.fault
            && let WriteForm::Retire(form) = &mut told.request.form
            && let Some(sent) = form.order
            && let Some((revision, order)) = self.standing(&form.key)
        {
            let takes = match by {
                By::Revision => form.revision == revision,
                By::OrderAndRevision => form.revision == revision && sent >= order,
                By::EqualOrder => sent == order,
                By::OrderAsText => sent.to_string() >= order.to_string(),
            };
            form.order = Some(if takes { MAX_REVISION } else { 0 });
        }
        if let (Fault::Of(fault), WriteForm::Pass(_) | WriteForm::Refer(_)) =
            (self.fault, &request.form)
        {
            let body = self.passes(fault, gateway, request.clone())?;
            (self.writes).push((gateway.to_owned(), request.clone(), body.clone()));
            let request_id = Some(request.request_id.clone());
            return Ok(WriteAnswer { request_id, body });
        }
        let mut answer = self.inner.write(gateway, &told)?;
        let (is_refer, sent_pair) = match &request.form {
            WriteForm::Refer(form) => (true, (form.key.clone(), form.revision)),
            WriteForm::Retire(form) => (false, (form.key.clone(), form.revision)),
            WriteForm::Correct(form) => (false, (form.key.clone(), form.revision)),
            WriteForm::Put(_) | WriteForm::Pass(_) => (false, ("a-put".to_owned(), 1)),
        };
        let is_retire = matches!(request.form, WriteForm::Retire(_));
        let (key, revision) = sent_pair;
        let written = WriteBody::Answered(WriteOutcome::Written {
            key: key.clone(),
            revision,
        });
        let stands = WriteBody::Answered(WriteOutcome::Changed {
            key: key.clone(),
            revision,
        });
        let missing = WriteBody::Answered(WriteOutcome::Missing);
        let is_written = answer.body == written;
        let is_changed = matches!(
            &answer.body,
            WriteBody::Answered(WriteOutcome::Changed { .. })
        );
        let shares = |of: fn(&BindRequest) -> &String| {
            (self.writes.iter()).any(|(on, write, _)| {
                of(&self.binds[on].0) == of(&own) && hands_in(&write.form, &key)
            })
        };
        let is_restarted = self.restarted.is_some();
        let forgets = match self.fault {
            Fault::ForgetsTheOrder => answer.body == missing,
            Fault::ForgetsTheOrderAtADelete => answer.body == missing && self.deleted.is_some(),
            Fault::ForgetsAtARestart => answer.body == missing && is_restarted,
            Fault::ForgetsAStandingOrderAtARestart => is_changed && is_restarted,
            Fault::OrdersForItsSessionAlone => {
                answer.body == missing && !shares(|bind| &bind.host_session)
            }
            _ => false,
        };
        let is_below = matches!(&answer.body, WriteBody::Answered(WriteOutcome::Changed { revision: stands, .. }) if *stands > revision);
        let last = self.writes.last().filter(|(_, _, body)| *body == written);
        let is_the_last = last.is_some_and(|(_, last, _)| same_fields(&last.form, &request.form));
        match self.fault {
            Fault::ChangesAtAResend if is_again && is_reused && is_written => answer.body = stands,
            Fault::ComparesTheWriteId if is_refer && is_again && is_written && !is_reused => {
                answer.body = stands;
            }
            Fault::NamesAnotherKey if is_changed => {
                let key = "doc-9".to_owned();
                answer.body = WriteBody::Answered(WriteOutcome::Changed { key, revision });
            }
            Fault::PassesOverTheRevision if is_changed && has_its_order => answer.body = written,
            Fault::OrdersAcrossWorkspaces if is_refer && is_written => {
                let own = &self.binds[gateway].0;
                let ahead = self.writes.iter().find(|(on, write, _)| {
                    let theirs = &self.binds[on].0;
                    theirs.workspace != own.workspace
                        && theirs.principal == own.principal
                        && hands_in(&write.form, &key)
                });
                if ahead.is_some() {
                    answer.body = stands;
                }
            }
            Fault::WritesAnotherPair(named, more) if is_written => {
                let (key, revision) = (named.map_or(key, str::to_owned), revision + more);
                answer.body = WriteBody::Answered(WriteOutcome::Written { key, revision });
            }
            Fault::TakesALateRefer if is_refer && answer.body == stands => {
                self.sends(
                    gateway,
                    request,
                    refer(&key, revision, 1000, &["delta", "lantern"]),
                )?;
            }
            _ if is_refer && forgets => {
                answer.body =
                    self.sends(gateway, request, refer(&key, revision, 1000, &["delta"]))?;
            }
            Fault::TakesAMissingRefer if is_refer && answer.body == missing => {
                self.sends(gateway, request, refer(&key, revision, 1000, &["delta"]))?;
            }
            Fault::KeepsAnUnknownRetired if is_retire && is_again && answer.body == missing => {
                answer.body = written;
            }
            Fault::RetiresBelow if is_retire && is_below => answer.body = written,
            Fault::Judges(_, false) => {
                if let WriteForm::Retire(form) = &request.form
                    && let Some(sent) = form.order
                    && let Some((revision, order)) = self.standing(&key)
                {
                    let changed = WriteBody::Answered(WriteOutcome::Changed { key, revision });
                    let is_taken = sent >= order;
                    answer.body = if is_taken { written } else { changed };
                }
            }
            Fault::TakesAMisplacedOrder(source) if is_retire && request.source == source => {
                if matches!(answer.body, WriteBody::Refused { .. }) {
                    answer.body = written;
                }
            }
            Fault::RetiresThoughRefused if is_retire && request.source == SOURCE => {
                if matches!(answer.body, WriteBody::Refused { .. }) {
                    self.sends(gateway, request, retire(&key, revision))?;
                }
            }
            Fault::NamesWhatStood if is_retire && is_written => {
                if let Some((revision, _)) = self.standing(&key) {
                    answer.body = WriteBody::Answered(WriteOutcome::Written { key, revision });
                }
            }
            Fault::RaisesTheOrder(tells, of_no_row) if is_refer && is_written => {
                let WriteForm::Refer(sent) = &request.form else {
                    unreachable!("it is a `refer`");
                };
                let is_barred = self.writes.iter().any(|(_, write, body)| {
                    matches!(&write.form, WriteForm::Retire(it) if it.key == key && it.order >= Some(sent.order))
                        && (*body == missing) == of_no_row
                });
                if is_barred {
                    self.sends(gateway, request, retire(&key, revision))?;
                    answer.body = if tells { missing } else { written };
                }
            }
            Fault::PassesOverTheOrder if is_changed && is_the_last => answer.body = written,
            Fault::PassesOverAHigherOrder if is_written => {
                if let WriteForm::Refer(sent) = &request.form
                    && let Some((at, order)) = self.standing(&key)
                    && (at == revision && order < sent.order)
                {
                    answer.body = stands;
                }
            }
            Fault::SharesTheFields if is_refer && is_written => {
                let WriteForm::Refer(form) = &request.form else {
                    unreachable!("it is a `refer`");
                };
                let fields: Vec<&str> = form.fields.iter().map(String::as_str).collect();
                for (on, write, _) in self.writes.clone() {
                    if let WriteForm::Refer(other) = &write.form
                        && on != gateway
                        && other.key == key
                        && other.fields != form.fields
                    {
                        self.sends(&on, &write, refer(&key, other.revision, 8, &fields))?;
                    }
                }
            }
            Fault::TakesADenied(word, lack)
                if [denied_write(), malformed_write()].contains(&answer.body)
                    && request.source == SOURCE
                    && (is_refer, is_retire) == (word == "refer", word == "retire")
                    && self.lacks(gateway, "write") == lack =>
            {
                self.denied.push(request.clone());
            }
            Fault::RetiresAcrossSources(from)
                if is_retire && answer.body == missing && request.source == from =>
            {
                let source = if from == SOURCE { "memory" } else { SOURCE };
                let mut across = sent.clone();
                across.request.source = source.into();
                if let WriteForm::Retire(form) = &mut across.request.form {
                    form.order = (from != SOURCE).then_some(MAX_REVISION);
                }
                self.inner.write(gateway, &across)?;
            }
            Fault::RetiresAcrossWorkspaces if is_retire && answer.body == missing => {
                for (on, write, _) in self.writes.clone() {
                    let theirs = &self.binds[&on].0;
                    if theirs.principal == own.principal
                        && theirs.workspace != own.workspace
                        && hands_in(&write.form, &key)
                    {
                        self.sends(&on, &write, request.form.clone())?;
                    }
                }
            }
            Fault::KeepsARetired if is_retire && is_written => {
                self.sends(gateway, request, refer(&key, revision, 1000, &["delta"]))?;
            }
            Fault::RetiresEveryKey if is_retire && is_written => {
                for (_, write, _) in self.writes.clone() {
                    if let WriteForm::Refer(other) = write.form {
                        self.sends(gateway, request, retire(&other.key, other.revision))?;
                    }
                }
            }
            Fault::BarsAKeyAtADelete if is_written && self.deleted.is_some() => {
                answer.body = missing;
            }
            Fault::MissesARetired if is_retire && is_again && is_written => answer.body = missing,
            Fault::AcknowledgesAChangedRetire if is_retire && is_changed => answer.body = written,
            Fault::RetiresByTheName
                if is_retire && is_written && !shares(|bind| &bind.workspace) =>
            {
                answer.body = missing
            }
            Fault::RetiresAnUnknownKey if is_retire && answer.body == missing => {
                answer.body = written;
            }
            Fault::MakesAMemory if is_refer && request.source != SOURCE => {
                let content = MemoryContent {
                    category: "DECISION".into(),
                    summary: "delta".into(),
                    rationale: String::new(),
                };
                let (writer, lineage) = ("assistant".into(), "by-a-refer".into());
                let memory = Memory {
                    content,
                    writer,
                    lineage,
                    author: None,
                    own: false,
                };
                let workspace = self.binds[gateway].0.workspace.clone();
                self.inner.seed(&Statement::Put { workspace, memory })?;
            }
            Fault::HandsInAPut if matches!(request.form, WriteForm::Put(_)) => {
                self.sends(gateway, request, refer(&key, revision, 1, &["delta"]))?;
            }
            Fault::HandsInACorrect if matches!(request.form, WriteForm::Correct(_)) => {
                self.sends(gateway, request, refer(&key, revision, 1000, &["lantern"]))?;
            }
            _ => {}
        }
        let sent = (gateway.to_owned(), request.clone(), answer.body.clone());
        self.writes.push(sent);
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let (own, handle) = self.binds[gateway].clone();
        for mut write in std::mem::take(&mut self.denied) {
            write.handle.clone_from(&handle);
            let form = write.form.clone();
            if self.sends(gateway, &write, form)? == WriteBody::Answered(WriteOutcome::Denied) {
                self.denied.push(write);
            }
        }
        let mut answer = self.inner.find(gateway, sent)?;
        let finds_denied =
            matches!(self.fault, Fault::FindsADenied(lack) if self.lacks(gateway, "find") == lack);
        let mut theirs: Vec<FindResult> = Vec::new();
        for (other, (bind, handle)) in &self.binds {
            let is_shared = match self.fault {
                Fault::FindsAcrossPrincipals => bind.workspace == own.workspace,
                Fault::FindsAcrossWorkspaces => bind.principal == own.principal,
                Fault::FindsInAReachedWorkspace => {
                    let map = (gateway.to_owned(), bind.workspace.clone());
                    bind.principal == own.principal && self.maps.contains(&map)
                }
                Fault::CutsAheadOfTheOwner => true,
                Fault::FindsAnothersInstead => bind.principal != own.principal,
                Fault::FindsADenied(_) => finds_denied,
                _ => false,
            };
            if is_shared && own.versions == [3] && bind.versions == [3] && other != gateway {
                let mut sent = sent.clone();
                sent.request.handle.clone_from(handle);
                if let FindBody::Found { results, .. } = self.inner.find(other, &sent)?.body {
                    theirs.extend(results);
                }
            }
        }
        let FindBody::Found { results, sources } = &mut answer.body else {
            return Ok(answer);
        };
        let is_behind_a_restart = self.restarted == Some(self.writes.len());
        match self.fault {
            Fault::FindsAnothersInstead => {
                theirs.truncate(results.len());
                *results = theirs;
            }
            // Each of the others' is taken to rank ahead.
            Fault::CutsAheadOfTheOwner if theirs.len() < sent.request.limit as usize => {}
            Fault::CutsAheadOfTheOwner => results.clear(),
            Fault::LosesAtARestart if is_behind_a_restart => results.clear(),
            Fault::FindsEarlierFieldsAtARestart if is_behind_a_restart && results.is_empty() => {
                let mut writes = self.writes.iter();
                results.extend(writes.find_map(|(_, write, _)| match &write.form {
                    WriteForm::Refer(it) if it.fields.contains(&sent.request.query) => {
                        let (revision, _) = self.standing(&it.key)?;
                        Some(reference(it.key.clone(), revision))
                    }
                    _ => None,
                }));
            }
            Fault::TakesEveryPointerAtADelete
                if (self.deleted.iter()).any(|(deleted, _)| *deleted != own.workspace) =>
            {
                results.clear();
            }
            Fault::LeavesPointersAtADelete
                if (self.deleted.iter()).any(|(_, ahead)| *ahead == self.writes.len()) =>
            {
                let deleted = |on: &str| {
                    let of = &self.binds[on].0.workspace;
                    (self.deleted.iter()).any(|(deleted, _)| deleted == of)
                };
                let left = self.writes.iter().filter(|(on, ..)| deleted(on));
                let left = left.filter_map(|(_, write, _)| match &write.form {
                    WriteForm::Refer(it) => Some((it.key.clone(), it.revision)),
                    _ => None,
                });
                results.extend(left.map(|(key, revision)| reference(key, revision)));
            }
            _ => results.extend(theirs),
        }
        let referred = |write: &&(String, WriteRequest, WriteBody)| {
            matches!(write.1.form, WriteForm::Refer(_))
        };
        let handed_in = self.writes.iter().filter(referred);
        if self.fault == Fault::FindsForItsGatewayAlone {
            results.retain(|result| {
                handed_in
                    .clone()
                    .any(|(on, write, _)| on == gateway && hands_in(&write.form, &result.key))
            });
        }
        for report in sources.iter_mut() {
            let is_own = report.source == SOURCE;
            let searched = |freshness| Coverage::Complete { freshness };
            let is_past = match self.fault {
                Fault::CountsEveryPrincipal => handed_in.clone().count() > self.scan_bound,
                Fault::CountsEveryWorkspace => {
                    let own = |on: &str| self.binds[on].0.principal == own.principal;
                    let retires = self.writes.iter().filter(|(on, write, _)| {
                        own(on) && matches!(write.form, WriteForm::Retire(_))
                    });
                    let referred = handed_in.clone().filter(|(on, ..)| own(on));
                    referred.count() - retires.count() > self.scan_bound
                }
                Fault::CountsRetired => {
                    handed_in.clone().filter(|(on, ..)| on == gateway).count() > self.scan_bound
                }
                _ => false,
            };
            report.coverage = match self.fault {
                Fault::SaysCurrent if is_own => searched(Freshness::Current),
                Fault::SaysCurrentPastTheBound => match report.coverage {
                    Coverage::Partial { gap, .. } => {
                        let freshness = Freshness::Current;
                        Coverage::Partial { gap, freshness }
                    }
                    whole => whole,
                },
                Fault::SaysStaleWithNoTerm if is_own => searched(Freshness::Stale),
                Fault::ServesVersion1 if is_own => searched(Freshness::Stale),
                Fault::FindsADenied(_) if is_own && finds_denied => searched(Freshness::Stale),
                Fault::SearchesAnUnmappedAlias
                    if report.source != SOURCE && self.reached.contains(&report.source) =>
                {
                    searched(Freshness::Current)
                }
                _ if is_past => Coverage::Partial {
                    gap: Gap::ScanBound,
                    freshness: Freshness::Stale,
                },
                _ => report.coverage,
            };
        }
        for result in results.iter_mut().filter(|result| result.source == SOURCE) {
            match self.fault {
                Fault::SendsALabel => result.label = Some(Label::Inferred),
                Fault::SendsAProvenance => result.provenance = Some(Attribution::WORKSPACE),
                Fault::TrimsAKey => result.key = result.key.trim().to_owned(),
                Fault::EndsARevisionEarly => result.revision -= 1,
                Fault::FindsTheFirstRevisionAtARestart if !is_behind_a_restart => {}
                Fault::FindsTheFirstRevision | Fault::FindsTheFirstRevisionAtARestart => {
                    let first = self
                        .writes
                        .iter()
                        .find_map(|(_, write, _)| match &write.form {
                            WriteForm::Refer(form) if form.key == result.key => Some(form.revision),
                            _ => None,
                        });
                    result.revision = first.expect("it was handed in");
                }
                _ => {}
            }
        }
        if self.shares_a_key() {
            let mut provenance = None;
            for result in results
                .iter_mut()
                .filter(|result| result.source == "memory")
            {
                (result.key, result.revision) = ("doc-1".to_owned(), 7);
                provenance.clone_from(&result.provenance);
            }
            if self.fault == Fault::SharesAKey(true) {
                let of_source = results.iter_mut().filter(|result| result.source == SOURCE);
                of_source.for_each(|result| result.provenance.clone_from(&provenance));
            }
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut told = sent.clone();
        let is_shared = self.shares_a_key() && sent.request.key == "doc-1";
        if let Some(stored) = self.stored.as_ref().filter(|_| is_shared) {
            told.request.key.clone_from(&stored.key);
            told.request.revision = stored.revision + u64::from(sent.request.revision != 7);
        }
        let mut answer = self.inner.read(gateway, &told)?;
        if let ReadBody::Answered(outcome) = &mut answer.body
            && is_shared
        {
            match outcome {
                ReadOutcome::Content { revision, .. } => *revision = 7,
                ReadOutcome::Changed { key, revision } => {
                    (*key, *revision) = ("doc-1".to_owned(), 7);
                }
                _ => {}
            }
            if self.fault == Fault::SharesAKeyAndMissesIt {
                *outcome = ReadOutcome::Missing;
            }
        }
        if self.fault == Fault::TellsAKeyBehind(self.writes.len()) && sent.request.source == SOURCE
        {
            answer.body = ReadBody::Answered(ReadOutcome::Missing);
        }
        let source = &sent.request.source;
        let is_beside = self.reached.contains(source) && source != SOURCE;
        let denied = ReadBody::Answered(ReadOutcome::Denied);
        if self.fault == Fault::TellsAnUnmappedAlias && is_beside && answer.body == denied {
            answer.body = ReadBody::Answered(ReadOutcome::Missing);
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
}

fn denied_write() -> WriteBody {
    WriteBody::Answered(WriteOutcome::Denied)
}

fn malformed_write() -> WriteBody {
    let refusal = Refusal::MalformedRequest;
    WriteBody::Refused { refusal }
}

/// Each fault with the case it fails and the step.
const ROWS: [(Fault, &str, usize); 125] = {
    use Operation::{Find, Write};
    let malformed = Refusal::MalformedRequest;
    let name = "reach-of-the-references";
    let capability = "reference-capability";
    let again = "reference-handed-in-again";
    let order = "reference-order";
    let bound = "reference-fields-bound";
    let forms = "reference-forms-of-each-source";
    let stale = "reference-stale";
    let own = "reference-of-its-principal";
    let read = "reference-read";
    let scan = "reference-under-a-scan-bound";
    let beside = "reference-beside-a-memory";
    let delete = "reference-behind-a-delete";
    let pass = "reference-pass";
    let others = "reference-pass-beside-others";
    let none = "reference-pass-of-none";
    [
        (Fault::AnswersTheName(None), name, 8),
        (Fault::AnswersTheName(Some(malformed)), name, 8),
        (Fault::SearchesAnUnmappedAlias, name, 10),
        (Fault::TellsAnUnmappedAlias, name, 11),
        (Fault::ResolvesAheadOfTheName, name, 12),
        (Fault::DeniesAHostName, name, 13),
        (Fault::DeniesALongerName, name, 14),
        (Fault::ResolvesTheDirectoryFirst, name, 19),
        (Fault::BarsAWorkspace, name, 22),
        (
            Fault::Lists(SOURCE, &[Find, Write], false, None),
            capability,
            1,
        ),
        (
            Fault::Lists(SOURCE, &[Find, Write], false, Some(Retention::Transient)),
            capability,
            1,
        ),
        (Fault::SendsALabel, capability, 3),
        (Fault::SendsAProvenance, capability, 3),
        (Fault::TrimsAKey, capability, 3),
        (Fault::EndsARevisionEarly, capability, 3),
        (Fault::WritesAnotherPair(None, 1), again, 2),
        (Fault::WritesAnotherPair(Some("doc-3"), 0), again, 2),
        (Fault::OrdersByRevision, again, 7),
        (Fault::KeepsARetired, again, 6),
        (Fault::RetiresEveryKey, again, 6),
        (Fault::TellsByWriteId, again, 9),
        (Fault::FindsForItsGatewayAlone, again, 14),
        (Fault::ForgetsAtARestart, again, 21),
        (Fault::OrdersForItsSessionAlone, again, 21),
        (Fault::TakesAMissingRefer, again, 22),
        (Fault::KeepsEarlierFields(0), again, 27),
        (Fault::KeepsEarlierFields(13), again, 37),
        (Fault::LosesAtARestart, again, 33),
        (Fault::FindsEarlierFieldsAtARestart, again, 32),
        (Fault::FindsTheFirstRevisionAtARestart, again, 33),
        (Fault::ForgetsAStandingOrderAtARestart, again, 34),
        (Fault::OrdersByRevision, order, 3),
        (Fault::OrdersByArrival, order, 3),
        (Fault::TakesALateRefer, order, 6),
        (Fault::PassesOverTheRevision, order, 3),
        (Fault::NamesAnotherKey, order, 3),
        (Fault::ComparesTheWriteId, order, 7),
        (Fault::TellsByWriteId, order, 9),
        (Fault::AcknowledgesAChangedRetire, order, 12),
        (Fault::RetiresAnUnknownKey, order, 13),
        (Fault::MissesARetired, order, 16),
        (Fault::ForgetsTheOrder, order, 18),
        (Fault::KeepsAnUnknownRetired, order, 21),
        (Fault::PassesOverTheOrder, order, 23),
        (Fault::RetiresBelow, order, 24),
        (Fault::Judges(By::Revision, false), again, 10),
        (Fault::PassesOverAHigherOrder, order, 25),
        (Fault::Judges(By::Revision, true), order, 26),
        (Fault::Judges(By::Revision, false), order, 27),
        (Fault::Judges(By::OrderAndRevision, true), order, 28),
        (Fault::Judges(By::OrderAndRevision, false), order, 29),
        (Fault::Judges(By::EqualOrder, true), order, 31),
        (Fault::NamesWhatStood, order, 28),
        (Fault::RaisesTheOrder(true, false), order, 33),
        (Fault::RaisesTheOrder(false, false), order, 34),
        (Fault::RaisesTheOrder(true, true), order, 36),
        (Fault::RaisesTheOrder(false, true), order, 37),
        (Fault::Judges(By::OrderAsText, true), order, 41),
        (Fault::Judges(By::EqualOrder, false), order, 42),
        (Fault::SendsALabel, order, 8),
        (Fault::TakesACandidatesBytes, bound, 3),
        (Fault::TakesASeventeenthField, bound, 4),
        (Fault::JoinsTheFields, bound, 8),
        (Fault::MakesAMemory, forms, 11),
        (Fault::HandsInAPut, forms, 11),
        (Fault::HandsInACorrect, forms, 11),
        (Fault::RetiresAtAnEnd, forms, 17),
        (Fault::TakesADenied("refer", "the source"), forms, 11),
        (Fault::TakesADenied("refer", "an end"), forms, 17),
        (Fault::FindsADenied("the source"), forms, 21),
        (Fault::TakesADenied("retire", "the source"), forms, 24),
        (Fault::TakesADenied("retire", "an end"), forms, 24),
        (Fault::TakesADenied("refer", "the operation"), forms, 24),
        (Fault::TakesAMisplacedOrder(SOURCE), forms, 25),
        (Fault::RetiresThoughRefused, forms, 26),
        (Fault::TakesAMisplacedOrder("memory"), forms, 27),
        (Fault::SaysCurrent, stale, 3),
        (Fault::SaysStaleWithNoTerm, stale, 6),
        (Fault::FindsADenied("the operation"), stale, 8),
        (Fault::PassesOverTheLoss, stale, 10),
        (Fault::SendsAProvenance, stale, 5),
        (Fault::FindsAcrossPrincipals, own, 7),
        (Fault::FindsAcrossWorkspaces, own, 8),
        (Fault::OrdersAcrossWorkspaces, own, 13),
        (Fault::ChangesAtAResend, own, 16),
        (Fault::ServesVersion1, own, 9),
        (Fault::RetiresAnUnknownKey, own, 11),
        (Fault::CutsAheadOfTheOwner, own, 22),
        (Fault::RetiresAcrossWorkspaces, own, 22),
        (Fault::SharesTheFields, own, 22),
        (Fault::TakesADenied("retire", "version 3"), own, 27),
        (Fault::BindsByTheName, own, 35),
        (Fault::RetiresByTheName, own, 36),
        (Fault::TellsAKeyBehind(0), read, 2),
        (Fault::TellsAKeyBehind(1), read, 5),
        (Fault::TellsAKeyBehind(2), read, 8),
        (Fault::SendsALabel, read, 4),
        (Fault::BoundsNoReference, scan, 8),
        (Fault::CountsEveryPrincipal, scan, 6),
        (Fault::CountsRetired, scan, 10),
        (Fault::CountsEveryWorkspace, scan, 14),
        (Fault::FindsInAReachedWorkspace, scan, 17),
        (Fault::SaysCurrent, scan, 6),
        (Fault::RetiresAcrossSources("memory"), beside, 6),
        (Fault::RetiresAcrossSources(SOURCE), beside, 6),
        (Fault::LeavesPointersAtADelete, delete, 11),
        (Fault::ForgetsTheOrderAtADelete, delete, 12),
        (Fault::BarsAKeyAtADelete, delete, 13),
        (Fault::TakesEveryPointerAtADelete, delete, 16),
        (Fault::RetiresAtAnEnd, "reference-owed-behind-an-end", 7),
        (Fault::Of(Passes::Refuses), pass, 9),
        (Fault::Of(Passes::AtAnyCount), pass, 20),
        (Fault::Of(Passes::NamesWhatIsWrittenAlone), pass, 20),
        (Fault::Of(Passes::BeginsAnew), pass, 20),
        (Fault::Of(Passes::RetiresNothing), pass, 25),
        (Fault::Of(Passes::RetiresAcrossPrincipals), pass, 26),
        (Fault::Of(Passes::RetiresWhatHasNoName), pass, 28),
        (Fault::ForgetsTheOrder, pass, 29),
        (Fault::Of(Passes::RunsAgain), pass, 33),
        (Fault::Of(Passes::NeverCloses), pass, 24),
        (Fault::TellsByWriteId, pass, 31),
        (Fault::Of(Passes::NamesWhatIsWrittenAlone), others, 21),
        (Fault::Of(Passes::AtAnyCountBehindAClose), others, 24),
        (Fault::Of(Passes::RetiresAcrossWorkspaces), others, 27),
        (Fault::Of(Passes::TakesNoneForNothing), none, 9),
    ]
};

#[test]
fn each_case_of_a_reference_or_a_host_name_fails_on_a_provider_with_one_planted_fault() {
    let mut without: BTreeSet<String> = own_files().collect();
    for (fault, file, step) in ROWS {
        without.remove(file);
        let result = one_result(&mut Faulty::new(fault), &case_of(file));
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(at), .. } if *at == step),
            "{fault:?} in {file} at step {step}: {result:?}"
        );
    }
    assert!(
        without.is_empty(),
        "cases with no planted fault: {without:?}"
    );
}

/// A provider can take a close in parts, each of them `partial`, and the case's number is that of all of them. Rejects a
/// suite that holds the first answer to the whole number.
#[test]
fn a_provider_that_takes_a_close_in_parts_passes() {
    for file in own_files().filter(|file| file.starts_with("reference-pass")) {
        let fault = Fault::Of(Passes::ClosesInParts);
        let result = one_result(&mut Faulty::new(fault), &case_of(&file));
        assert_eq!(result, CaseResult::Pass, "{file}");
    }
}

/// The files of this suite, by their names less `.json`: version 3's less those of `capture`
/// and of a blank category, which `version_2.rs` holds.
fn own_files() -> impl Iterator<Item = String> {
    let entries = std::fs::read_dir(fixtures_version_3_dir()).expect("the directory lists");
    let files = entries.map(|entry| entry.unwrap().path());
    let names = files.map(|file| file.file_stem().unwrap().to_str().unwrap().to_owned());
    names.filter(|name| !name.starts_with("capture-") && name != "write-of-a-blank-category")
}

fn case_of(file: &str) -> Case {
    let path = fixtures_version_3_dir().join(file).with_extension("json");
    let text = std::fs::read(path).expect("the case file reads");
    serde_json::from_slice(&text).expect("the case file decodes")
}

fn one_result(provider: &mut dyn Provider, case: &Case) -> CaseResult {
    let mut report = run(provider, std::slice::from_ref(case), "references");
    report.cases.remove(0).result
}

/// A build of version 2 adds no source by name: a capability of any fourth name is one of an alias of the host's. Rejects a
/// suite that takes one that begins `host_`, one that takes no `host_references`, and one that takes it in another form than
/// the contract's.
#[test]
fn a_capability_of_version_2_is_of_a_source_that_the_contract_names() {
    let case = json!({"name": "t", "steps": [{"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [3],
            "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}}]});
    let case: Case = serde_json::from_value(case).expect("it decodes");
    use Operation::{Find, Read, Write};
    let reference = Some(Retention::Reference);
    let durable = Some(Retention::Durable);
    let rows = [
        (Fault::Lists("host_team", &[Find], false, reference), false),
        (Fault::Lists("host_team", &[Find, Read], true, None), false),
        (Fault::Lists("other_x", &[Find], false, None), false),
        (Fault::Lists(SOURCE, &[Write, Find], false, None), true),
        (Fault::Lists(SOURCE, &[Find], false, reference), false),
        (
            Fault::Lists(SOURCE, &[Find, Write, Read], false, reference),
            false,
        ),
        (Fault::Lists(SOURCE, &[Find, Write], true, reference), false),
        (Fault::Lists(SOURCE, &[Find, Write], false, durable), false),
    ];
    for (listed, passes) in rows {
        let result = one_result(&mut Faulty::new(listed), &case);
        let fails = matches!(&result, CaseResult::Fail { step: Some(1), .. });
        let is_as_said = (result == CaseResult::Pass, fails) == (passes, !passes);
        assert!(is_as_said, "{listed:?}: {result:?}");
    }
}

/// The case with the member at the pointer in place of its own, or beside the others where it has none.
fn changed(mut case: Value, at: &str, value: Value) -> Value {
    match case.pointer_mut(at) {
        Some(member) => *member = value,
        None => {
            let (holder, member) = at.rsplit_once('/').expect("a member");
            case.pointer_mut(holder).expect("an object")[member] = value;
        }
    }
    case
}

fn encoded(file: &str) -> Value {
    serde_json::to_value(case_of(file)).expect("a case encodes")
}

fn decoded(case: Value) -> Case {
    serde_json::from_value(case).expect("it decodes")
}

/// Where a Find states a count alone, the suite's own rules hold each result to a pair that stands for its binding, to no
/// provenance, and to a source that is neither lost nor `current`. Rejects a rule that takes any pair that the case holds.
#[test]
fn a_wrong_result_fails_a_find_that_states_a_count_alone() {
    let (capability, order) = ("reference-capability", "reference-order");
    let (own, again) = ("reference-of-its-principal", "reference-handed-in-again");
    let (scan, stale) = ("reference-under-a-scan-bound", "reference-stale");
    let rows = [
        (Fault::TrimsAKey, capability, 3, 1, "no pair"),
        (Fault::EndsARevisionEarly, capability, 3, 1, "no pair"),
        (Fault::SaysCurrent, capability, 3, 1, "`current`"),
        (Fault::SaysCurrentPastTheBound, scan, 8, 2, "`current`"),
        (Fault::FindsAnothersInstead, own, 14, 1, "no pair"),
        (Fault::FindsTheFirstRevision, order, 10, 1, "no pair"),
        (Fault::KeepsARetired, again, 6, 1, "no pair"),
        (Fault::PassesOverTheLoss, stale, 10, 0, "unavailable store"),
        (
            Fault::LeavesPointersAtADelete,
            "reference-behind-a-delete",
            11,
            0,
            "no pair",
        ),
    ];
    for (fault, file, step, count, words) in rows {
        let at = format!("/steps/{step}/find/expect");
        let mut case = changed(encoded(file), &at, json!({ "count": count }));
        if fault == Fault::PassesOverTheLoss {
            case = changed(case, &format!("/steps/{step}/find/query"), json!("zulu"));
        }
        let case = decoded(case);
        let mut kept = ScriptedProvider::both_versions().with_write();
        assert_eq!(one_result(&mut kept, &case), CaseResult::Pass, "{fault:?}");
        let result = one_result(&mut Faulty::new(fault), &case);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(at), reason } if *at == step && reason.contains(words)),
            "{fault:?}: {result:?}"
        );
    }
}

/// The scripted provider ranks references by their fields, as it ranks candidates: under a limit of 1 the later key stands,
/// which holds more of the query's terms, and the `retire` of that one brings the other. Rejects a cut by the keys' order
/// and one ahead of the `retire`.
#[test]
fn the_scripted_provider_ranks_references_by_their_fields() {
    let mut case = serde_json::to_value(case_of("reference-handed-in-again")).expect("it encodes");
    let steps = case["steps"].as_array_mut().expect("steps");
    let mut retire = steps[5].clone();
    steps.truncate(5);
    steps[3]["write"]["form"]["refer"]["fields"] = json!(["delta", "lantern"]);
    let find = &mut steps[4]["find"];
    find["query"] = json!("delta lantern");
    find["limit"] = json!(1);
    find["expect"]["references"] = json!([{"key": "doc-2", "revision": 7}]);
    let mut again = steps[4].clone();
    again["find"]["expect"]["references"] = json!([{"key": "doc-1", "revision": 7}]);
    retire["write"]["form"]["retire"]["key"]["host"]["key"] = json!("doc-2");
    steps.extend([retire, again]);
    let case: Case = serde_json::from_value(case).expect("it decodes");
    let mut provider = ScriptedProvider::both_versions().with_write();
    assert_eq!(one_result(&mut provider, &case), CaseResult::Pass);
}

/// Bind's answer lists the source under version 3 alone, whichever the host asks for, and a host that offers versions 2 and 3
/// is bound at 3. Rejects a provider that lists it under another version and denies or maps it there.
#[test]
fn bind_lists_host_references_under_version_3_alone() {
    let mut provider = ScriptedProvider::both_versions().with_write();
    provider.open(None).expect("a store opens");
    for (versions, binds, lists) in [
        (json!([1]), 1, 0),
        (json!([1, 2]), 2, 0),
        (json!([3]), 3, 1),
        (json!([2, 3]), 3, 1),
    ] {
        let gateway = format!("g-{versions}");
        let request = json!({"request_id": "b", "versions": versions, "workspace": "w", "principal": "p",
            "host_session": "s", "sources": [SOURCE], "operations": ["find", "write"]});
        let request = serde_json::from_value(request).expect("a Bind");
        let extra = Map::new();
        let answer = provider.bind(&gateway, &Sent { request, extra });
        let BindBody::Bound {
            version,
            capabilities,
            ..
        } = answer.expect("it completes").body
        else {
            panic!("{gateway} is bound");
        };
        let listed = capabilities.iter().filter(|of| of.source == SOURCE).count();
        assert_eq!((version, listed), (binds, lists), "{gateway}");
    }
}

/// Each row changes one member of a case that loads, and the loader refuses it, and so is a case that needs a capability of
/// an alias that begins `host_`.
#[test]
fn the_loader_refuses_a_reference_that_no_answer_can_meet() {
    let of_alias = json!({"source": "host_team", "operation": "find"});
    let named = changed(encoded("reference-capability"), "/capability", of_alias);
    let refused = decoded(named).check().expect_err("no build lists an alias");
    assert!(refused.contains("the contract names alone"), "{refused}");
    let (order, own) = ("reference-order", "reference-of-its-principal");
    let read = "reference-read";
    let pair = json!([{"key": "doc-9", "revision": 7}]);
    let twice = json!([{"key": "doc-1", "revision": 7}, {"key": "doc-1", "revision": 7}]);
    let current = json!([{"source": SOURCE, "outcome": "complete", "freshness": "current"}]);
    let of_alice = json!({"key": "doc-1", "revision": 7});
    let lost = json!({"source": SOURCE, "outcome": "unavailable"});
    let searched = json!({"source": SOURCE, "outcome": "complete", "freshness": "stale"});
    let stale = "reference-stale";
    let rows = [
        // A pair that no `refer` handed in, or one twice, and references of a source that the Find does not search.
        (order, "8/find/expect/references", pair.clone(), "distinct"),
        (order, "8/find/expect/references", twice, "distinct"),
        (
            order,
            "3/write/expect/changed_reference",
            pair[0].clone(),
            "no answer",
        ),
        (order, "3/write/form/refer/key", json!("doc-2"), "no answer"),
        (
            own,
            "9/find/expect",
            json!({"references": []}),
            "does not search",
        ),
        (order, "8/find/name", json!("n"), "joins no other"),
        // The words of a `write` of memory, and `denied` where the binding allows it.
        (order, "2/write/expect", json!("denied"), "no answer"),
        (
            order,
            "2/write/expect",
            json!({"refused": "record_protected"}),
            "no answer",
        ),
        (
            order,
            "2/write/expect",
            json!({"refused": "malformed_request"}),
            "no answer",
        ),
        (order, "2/write/source", json!("memory"), "no answer"),
        // A key and an order out of their bounds are refused as malformed.
        (order, "2/write/form/refer/key", json!(""), "malformed"),
        (
            order,
            "2/write/form/refer/order",
            json!(1_u64 << 53),
            "malformed",
        ),
        (
            order,
            "12/write/form/retire/key/host/key",
            json!(""),
            "malformed",
        ),
        (read, "2/read/key/host/key", json!(""), "malformed"),
        // No build serves a Read of the source, and none vouches for it behind a term.
        (
            read,
            "2/read/expect",
            json!({"outcome": "missing"}),
            "answers denied",
        ),
        (own, "7/find/expect/sources", current, "stale"),
        (stale, "5/find/expect/sources/1", lost, "finds no reference"),
        (stale, "10/find/expect/sources/0", searched, "unavailable"),
        // A pair that another principal, or the principal in another workspace, handed in, two revisions of one key in one
        // answer, more results than the references where no other source gives one, a `retire` that is `changed` to a
        // pair of another key or `written` under the unwritten key, and a reference of a lost store.
        (
            order,
            "15/write/form/retire/key",
            json!("unwritten"),
            "no answer",
        ),
        (
            own,
            "12/write/expect",
            json!({"changed_reference": of_alice}),
            "no answer",
        ),
        (
            own,
            "15/find/expect/references",
            json!([of_alice]),
            "distinct",
        ),
        (
            own,
            "17/find/expect/references",
            json!([of_alice]),
            "distinct",
        ),
        (
            order,
            "10/find/expect/references",
            json!([of_alice, {"key": "doc-1", "revision": 5}]),
            "distinct",
        ),
        (own, "7/find/expect/count", json!(1), "counts its"),
        (
            order,
            "12/write/form/retire/key/host/key",
            json!("doc-2"),
            "no answer",
        ),
        (stale, "10/find/expect", json!({"count": 1}), "unavailable"),
    ];
    for (file, at, value, words) in rows {
        let case = decoded(changed(encoded(file), &format!("/steps/{at}"), value));
        let refused = case.check().expect_err(at);
        assert!(refused.contains(words), "{file} {at}: {refused}");
    }
}

/// A case of these steps in the workspace `a`, behind a Bind on `g` of the sources, with a memory `own` ahead of it.
fn on_g(versions: &[u32], sources: &[&str], steps: Vec<Value>) -> Case {
    let mut all = vec![
        json!({"workspace": {"name": "a"}}),
        json!({"put": {"memory": "own", "workspace": "a", "category": "DECISION", "summary": "delta", "rationale": "",
            "writer": "assistant", "lineage": "own"}}),
        json!({"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": versions,
            "sources": sources, "operations": ["find", "read", "write"], "expect": {"bound": {}}}}),
    ];
    all.extend(steps);
    decoded(json!({"name": "t", "steps": all}))
}

fn write(source: &str, form: Value, expect: Value) -> Value {
    json!({"write": {"gateway": "g", "source": source, "write_id": "a-lamp", "deadline_ms": 5000, "form": form,
        "expect": expect}})
}

fn find(sources: &[&str], expect: Value) -> Value {
    json!({"find": {"gateway": "g", "query": "delta", "sources": sources, "limit": 5, "deadline_ms": 1000,
        "expect": expect}})
}

/// A provider may give a memory the very key that a host gives its record, and a case may read that key as the host writes
/// it. Rejects a suite that takes the reference for the memory, or the memory for no record.
#[test]
fn a_memory_and_a_reference_may_share_a_key() {
    let hand_in =
        json!({"refer": {"key": "doc-1", "revision": 7, "order": 1, "fields": ["delta"]}});
    let read = |revision: u64| {
        json!({"read": {"gateway": "g", "source": "memory", "key": {"host": {"key": "doc-1", "revision": revision}},
            "deadline_ms": 1000, "expect": {}, "name": format!("at-{revision}")}})
    };
    let again = |revision: u64| {
        let mut again = read(revision);
        again["read"]["expect"] = json!({"equal_to": format!("at-{revision}")});
        again["read"].as_object_mut().unwrap().remove("name");
        again
    };
    let case = on_g(
        &[3],
        &["memory", SOURCE],
        vec![
            write(SOURCE, hand_in, json!("written_reference")),
            find(
                &["memory", SOURCE],
                json!({"count": 2, "includes": ["own"]}),
            ),
            read(7),
            again(7),
            read(6),
            again(6),
        ],
    );
    let rows = [
        (Fault::SharesAKey(false), None),
        (Fault::SharesAKey(true), Some(4)),
        (Fault::SharesAKeyAndMissesIt, Some(5)),
    ];
    for (fault, fails_at) in rows {
        let result = one_result(&mut Faulty::new(fault), &case);
        let step = match &result {
            CaseResult::Fail { step, .. } => *step,
            _ => None,
        };
        assert_eq!(
            (result == CaseResult::Pass, step),
            (fails_at.is_none(), fails_at),
            "{fault:?}: {result:?}"
        );
    }
}

/// The key that `unwritten` sends is none that the case handed in, also behind its `retire`. Rejects a suite that looks at
/// the keys of the puts alone.
#[test]
fn an_unwritten_key_is_none_that_a_refer_handed_in() {
    let own = json!({"key": "conformance-unwritten", "revision": 0});
    let hand_in =
        json!({"refer": {"key": own["key"], "revision": 0, "order": 1, "fields": ["delta"]}});
    let unwritten = || {
        write(
            SOURCE,
            json!({"retire": {"key": "unwritten", "order": 1}}),
            json!({"missing": {}}),
        )
    };
    let steps = vec![
        write(SOURCE, hand_in, json!("written_reference")),
        unwritten(),
        find(&[SOURCE], json!({"references": [own]})),
        write(
            SOURCE,
            json!({"retire": {"key": {"host": own}, "order": 1}}),
            json!("written_reference"),
        ),
        unwritten(),
    ];
    let mut provider = ScriptedProvider::both_versions().with_write();
    assert_eq!(
        one_result(&mut provider, &on_g(&[3], &[SOURCE], steps)),
        CaseResult::Pass
    );
}

/// Behind a restart the store stays lost to the binding that stood ahead of it, for its references as for its memories, and
/// a gateway bound behind the restart finds what the lost one handed in. Rejects a scripted provider, a run and a loader
/// that hold a reference to the loss of the whole store alone, which a restart ends.
#[test]
fn a_restart_leaves_the_references_lost_to_the_binding_ahead_of_it() {
    let hand_in =
        json!({"refer": {"key": "doc-1", "revision": 7, "order": 1, "fields": ["delta"]}});
    let pair = json!({"key": "doc-1", "revision": 7});
    let new = json!({"bind": {"gateway": "new", "workspace": "a", "principal": "p", "host_session": "s",
        "versions": [3], "sources": [SOURCE], "operations": ["find"], "expect": {"bound": {}}}});
    let mut found = find(&[SOURCE], json!({"references": [pair]}));
    found["find"]["gateway"] = json!("new");
    let behind = |query: &str, sources: &[&str], expect: Value| {
        let mut lost = find(sources, expect);
        lost["find"]["query"] = json!(query);
        let hand_in = write(SOURCE, hand_in.clone(), json!("written_reference"));
        let restart = json!({"store": "restarted"});
        let steps = vec![hand_in, restart, lost, new.clone(), found.clone()];
        on_g(&[3], sources, steps)
    };
    let mut kept = ScriptedProvider::both_versions().with_write();
    let case = behind("delta", &[SOURCE], json!({"count": 0}));
    assert_eq!(one_result(&mut kept, &case), CaseResult::Pass);
    // No reference holds this word, so the report alone says that a provider which answers on read them.
    let case = behind("zulu", &[SOURCE], json!({"count": 0}));
    let result = one_result(&mut Faulty::new(Fault::PassesOverTheLoss), &case);
    assert!(
        matches!(result, CaseResult::Fail { step: Some(5), .. }),
        "{result:?}"
    );
    // Another source may give a result there, and the reference none.
    let case = behind(
        "delta",
        &[SOURCE, "host_records"],
        json!({"references": [pair]}),
    );
    let refused = case.check().expect_err("the store is lost to `g`");
    assert!(refused.contains("handed in"), "{refused}");
}

/// A binding of version 1 lists no `host_references`, and a case that needs the source binds version 2 first.
#[test]
fn version_1_lists_no_host_references() {
    let case = case_of("reference-of-its-principal");
    let result = one_result(&mut Faulty::new(Fault::ListsOnVersion1), &case);
    assert!(
        matches!(result, CaseResult::Fail { step: Some(5), .. }),
        "{result:?}"
    );
    let mut case = encoded("reference-of-its-principal");
    case["steps"].as_array_mut().expect("steps").swap(2, 5);
    let refused = decoded(case).check().expect_err("version 1 is bound first");
    assert!(refused.contains("first accepted Bind"), "{refused}");
}

/// A `write` that its source takes in no form is `denied` under any version, and a wrong word of a `refer` is not laid to a
/// `write_id` that a `write` of memory spent.
#[test]
fn the_loader_weighs_the_form_ahead_of_the_version_and_no_write_id_of_a_reference() {
    let hand_in = json!({"refer": {"key": "doc-1", "revision": 7, "order": 1, "fields": []}});
    for (word, loads) in [
        ("denied", true),
        ("unavailable", false),
        ("written_reference", false),
    ] {
        let case = on_g(
            &[2, 3],
            &["memory"],
            vec![write("memory", hand_in.clone(), json!(word))],
        );
        assert_eq!(case.check().is_ok(), loads, "{word}");
    }
    let put = json!({"put": {"content": {"category": "c", "summary": "s", "rationale": ""}}});
    let case = on_g(
        &[3],
        &["memory", SOURCE],
        vec![
            write("memory", put, json!({"written": {"memory": "sent"}})),
            write(SOURCE, hand_in, json!("denied")),
        ],
    );
    let refused = case.check().expect_err("the binding allows it");
    assert!(refused.contains("no answer"), "{refused}");
}

/// An expectation that no answer to the `pass` can meet does not load. Rejects a loader that takes each word for each `pass`.
#[test]
fn the_loader_holds_a_pass_to_the_answers_that_fit_it() {
    let (begin, close) = (json!({"name": "n"}), json!({"name": "n", "count": 3}));
    let closed = json!({"passed": {"outcome": "closed", "retired": 1}});
    let miscounted = |named: u64| json!({"passed": {"outcome": "miscounted", "named": named}});
    let (begun, missing) = (
        json!({"passed": {"outcome": "begun"}}),
        json!({"missing": {}}),
    );
    for (pass, expect, loads) in [
        (&begin, begun.clone(), true),
        (&begin, closed.clone(), true),
        (&begin, missing.clone(), false),
        (&begin, miscounted(2), false),
        (&close, closed, true),
        (&close, missing, true),
        (&close, miscounted(2), true),
        (&close, miscounted(3), false),
        (&close, begun, false),
        (&close, json!({"passed": {"outcome": "denied"}}), false),
    ] {
        let form = json!({ "pass": pass });
        let case = on_g(&[3], &[SOURCE], vec![write(SOURCE, form, expect.clone())]);
        assert_eq!(case.check().is_ok(), loads, "{pass}: {expect}");
    }
}

/// Under version 2 a build may list candidates of `host_records`, and lists none of an alias or of `host_references`.
#[test]
fn a_find_with_candidates_loads_where_a_build_may_take_them() {
    for (source, loads) in [
        ("host_records", true),
        ("host_team", false),
        (SOURCE, false),
    ] {
        for entries in [
            json!([]),
            json!([{"source": source, "key": "k", "revision": 1, "fields": ["delta"]}]),
        ] {
            let count = entries.as_array().expect("a list").len();
            let mut find = find(&[source], json!({ "count": count }));
            find["find"]["candidates"] = entries;
            let checked = on_g(&[3], &[source], vec![find]).check();
            assert_eq!(checked.is_ok(), loads, "{source} {count}: {checked:?}");
        }
    }
}
