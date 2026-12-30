//! The cases of `host_references` and of a name that begins `host_`: each fails on the scripted provider with one planted
//! fault, at the step that holds the rule the fault breaks, and Bind's check takes a capability of such a name alone.

use std::collections::{BTreeSet, HashMap};

use portable_conformance::{
    Case, CaseResult, Memory, Opened, Provider, ProviderError, ScriptedProvider, Sent, Statement,
    StoreState, Stored, fixtures_version_2_dir, run,
};
use portable_contract::{
    Attribution, BindAnswer, BindBody, BindRequest, Capability, Coverage, EndAnswer, EndRequest,
    FindAnswer, FindBody, FindRequest, FindResult, Freshness, Gap, Label, MemoryContent, Operation,
    ReachAnswer, ReachBody, ReachOutcome, ReachRequest, ReachSource, ReadAnswer, ReadBody,
    ReadOutcome, ReadRequest, ReferForm, Refusal, Retention, RetireForm, WriteAnswer, WriteBody,
    WriteForm, WriteOutcome, WriteRequest,
};
use serde_json::{Map, json};

const SOURCE: &str = "host_references";

/// One planted fault of the provider.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fault {
    /// A `reach` that names a source beginning `host_` is answered `reached`, or with this refusal.
    AnswersAHostName(Option<Refusal>),
    /// A Find reports a source that such a `reach` named as searched, though the `reach` answered `denied`.
    SearchesAHostName,
    /// A Read of an alias that a denied `reach` named beside a `host_` name answers `missing`.
    TellsAnUnmappedAlias,
    /// A `reach` is denied where a name holds `host`, or begins so.
    DeniesHostAnywhere,
    DeniesHostWithNoUnderscore,
    /// A `reach` of Bind's own workspace is refused as malformed ahead of the name that it gives, or one of a workspace that
    /// a statement maps as unresolved.
    ResolvesAheadOfTheName,
    ResolvesTheDirectoryFirst,
    /// Bind's answer lists this capability, in the place of its own of the source.
    Lists(&'static str, &'static [Operation], bool, Option<Retention>),
    /// The revision stands in the place of the `order`, or the count of the `write`s sent so far.
    OrdersByRevision,
    OrdersByArrival,
    /// A `write` whose `write_id` its gateway has sent before is answered as the first of them.
    TellsByWriteId,
    /// A `write` that is `written` names this key, or a revision so far above the one sent.
    WritesAnotherPair(Option<&'static str>, u64),
    /// The same `refer` sent again under its own `write_id`, or under another alone, is `changed`.
    ChangesAtAResend,
    ComparesTheWriteId,
    /// A `refer` at the standing order with the standing fields is `written` at any revision.
    PassesOverTheRevision,
    /// A `refer` is held to the order of its principal's key in another workspace.
    OrdersAcrossWorkspaces,
    /// A `refer` that is `changed` at the pair that stands takes effect all the same.
    TakesALateRefer,
    /// The order of a key ends with its `retire`, or at a restart behind one.
    ForgetsTheOrder,
    ForgetsAtARestart,
    /// A `changed` answer names another key than the one sent.
    NamesAnotherKey,
    /// An `end` of the source on a gateway retires what the gateway handed in.
    RetiresAtAnEnd,
    /// A `retire` that is `written` changes nothing, takes each key of its principal, or tells a retired key from others.
    KeepsARetired,
    RetiresEveryKey,
    MissesARetired,
    /// A `retire` that is `changed` or `missing` is answered `written`.
    RetiresAtAnyRevision,
    RetiresAnUnknownKey,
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
    SaysStaleWithNoTerm,
    /// A Find answers the references of another principal of the workspace, or of the principal in another workspace.
    FindsAcrossPrincipals,
    FindsAcrossWorkspaces,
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
    /// The scan bound holds for no reference, or counts those of every principal, of the principal in every workspace, or
    /// retired ones.
    BoundsNoReference,
    CountsEveryPrincipal,
    CountsEveryWorkspace,
    CountsRetired,
}

/// The scripted provider with the fault, and what it was sent.
struct Faulty {
    inner: ScriptedProvider,
    fault: Fault,
    /// Each gateway's Bind and handle.
    binds: HashMap<String, (BindRequest, String)>,
    writes: Vec<(String, WriteRequest, WriteBody)>,
    reached: BTreeSet<String>,
    scan_bound: usize,
    is_restarted: bool,
}

impl Faulty {
    fn new(fault: Fault) -> Self {
        Self {
            inner: ScriptedProvider::both_versions().with_write(),
            fault,
            binds: HashMap::new(),
            writes: Vec::new(),
            reached: BTreeSet::new(),
            scan_bound: usize::MAX,
            is_restarted: false,
        }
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
    })
}

fn retire(key: &str, revision: u64) -> WriteForm {
    let key = key.to_owned();
    WriteForm::Retire(RetireForm { key, revision })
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
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.is_restarted |= *state == StoreState::Restarted;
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
        let mut answer = self.inner.bind(gateway, sent)?;
        if let BindBody::Bound {
            capabilities,
            handle,
            ..
        } = &mut answer.body
        {
            let bound = (sent.request.clone(), handle.clone());
            self.binds.insert(gateway.to_owned(), bound);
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
        let own = self.binds[gateway].0.workspace.clone();
        let is_own = |entry: &ReachSource| entry.workspace == own;
        let is_mapped = |entry: &ReachSource| entry.existing_project;
        let outcome = ReachOutcome::Denied;
        let denied = ReachBody::Answered { outcome };
        let is_hosts = named().any(|source| source.starts_with("host_"));
        match self.fault {
            Fault::AnswersAHostName(refusal) if is_hosts => {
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
            Fault::DeniesHostAnywhere if named().any(|source| source.contains("host")) => {
                answer.body = denied;
            }
            Fault::DeniesHostWithNoUnderscore if named().any(|it| it.starts_with("host")) => {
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
                Fault::JoinsTheFields if form.fields.len() == 2 => {
                    form.fields = vec![form.fields.concat()]
                }
                _ => {}
            }
        }
        let mut answer = self.inner.write(gateway, &told)?;
        let (is_refer, sent_pair) = match &request.form {
            WriteForm::Refer(form) => (true, (form.key.clone(), form.revision)),
            WriteForm::Retire(form) => (false, (form.key.clone(), form.revision)),
            WriteForm::Correct(form) => (false, (form.key.clone(), form.revision)),
            WriteForm::Put(_) => (false, ("a-put".to_owned(), 1)),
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
                        && matches!(&write.form, WriteForm::Refer(it) if it.key == key)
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
            Fault::ForgetsTheOrder | Fault::ForgetsAtARestart
                if is_refer
                    && answer.body == missing
                    && (self.is_restarted || self.fault == Fault::ForgetsTheOrder) =>
            {
                answer.body =
                    self.sends(gateway, request, refer(&key, revision, 1000, &["delta"]))?;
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
            Fault::MissesARetired if is_retire && is_again && is_written => answer.body = missing,
            Fault::RetiresAtAnyRevision if is_retire && is_changed => answer.body = written,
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
        let mut answer = self.inner.find(gateway, sent)?;
        let own = self.binds[gateway].0.clone();
        let mut theirs: Vec<FindResult> = Vec::new();
        for (other, (bind, handle)) in &self.binds {
            let is_shared = match self.fault {
                Fault::FindsAcrossPrincipals => bind.workspace == own.workspace,
                Fault::FindsAcrossWorkspaces => bind.principal == own.principal,
                _ => false,
            };
            if is_shared && own.versions == [2] && bind.versions == [2] && other != gateway {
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
        results.extend(theirs);
        let referred = |write: &&(String, WriteRequest, WriteBody)| {
            matches!(write.1.form, WriteForm::Refer(_))
        };
        let handed_in = self.writes.iter().filter(referred);
        if self.fault == Fault::FindsForItsGatewayAlone {
            results.retain(|result| {
                handed_in.clone().any(|(on, write, _)| {
                    on == gateway
                        && matches!(&write.form, WriteForm::Refer(it) if it.key == result.key)
                })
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
                Fault::SaysStaleWithNoTerm if is_own => searched(Freshness::Stale),
                Fault::ServesVersion1 if is_own => searched(Freshness::Stale),
                Fault::SearchesAHostName
                    if report.source.starts_with("host_")
                        && self.reached.contains(&report.source) =>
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
                _ => {}
            }
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut answer = self.inner.read(gateway, sent)?;
        if self.fault == Fault::TellsAKeyBehind(self.writes.len()) && sent.request.source == SOURCE
        {
            answer.body = ReadBody::Answered(ReadOutcome::Missing);
        }
        let source = &sent.request.source;
        let is_beside = self.reached.contains(source) && !source.starts_with("host_");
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

/// Each fault with the case it fails and the step.
const ROWS: [(Fault, &str, usize); 60] = {
    use Operation::{Find, Write};
    let malformed = Refusal::MalformedRequest;
    let name = "reach-of-a-host-name";
    let capability = "reference-capability";
    let again = "reference-handed-in-again";
    let order = "reference-order";
    let bound = "reference-fields-bound";
    let forms = "reference-forms-of-each-source";
    let stale = "reference-stale";
    let own = "reference-of-its-principal";
    let read = "reference-read";
    let scan = "reference-under-a-scan-bound";
    [
        (Fault::AnswersAHostName(None), name, 8),
        (Fault::AnswersAHostName(Some(malformed)), name, 8),
        (Fault::SearchesAHostName, name, 9),
        (Fault::TellsAnUnmappedAlias, name, 14),
        (Fault::ResolvesAheadOfTheName, name, 15),
        (Fault::ResolvesTheDirectoryFirst, name, 20),
        (Fault::DeniesHostAnywhere, name, 16),
        (Fault::DeniesHostWithNoUnderscore, name, 16),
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
        (Fault::TellsByWriteId, again, 10),
        (Fault::FindsForItsGatewayAlone, again, 12),
        (Fault::ForgetsAtARestart, again, 19),
        (Fault::OrdersByRevision, order, 3),
        (Fault::OrdersByArrival, order, 3),
        (Fault::TakesALateRefer, order, 6),
        (Fault::PassesOverTheRevision, order, 3),
        (Fault::NamesAnotherKey, order, 3),
        (Fault::ComparesTheWriteId, order, 7),
        (Fault::TellsByWriteId, order, 9),
        (Fault::RetiresAtAnyRevision, order, 12),
        (Fault::RetiresAnUnknownKey, order, 13),
        (Fault::MissesARetired, order, 16),
        (Fault::ForgetsTheOrder, order, 18),
        (Fault::SendsALabel, order, 8),
        (Fault::TakesACandidatesBytes, bound, 3),
        (Fault::TakesASeventeenthField, bound, 4),
        (Fault::JoinsTheFields, bound, 8),
        (Fault::MakesAMemory, forms, 11),
        (Fault::HandsInAPut, forms, 11),
        (Fault::HandsInACorrect, forms, 11),
        (Fault::RetiresAtAnEnd, forms, 17),
        (Fault::SaysCurrent, stale, 3),
        (Fault::SaysStaleWithNoTerm, stale, 6),
        (Fault::PassesOverTheLoss, stale, 9),
        (Fault::SendsAProvenance, stale, 5),
        (Fault::FindsAcrossPrincipals, own, 7),
        (Fault::FindsAcrossWorkspaces, own, 8),
        (Fault::OrdersAcrossWorkspaces, own, 13),
        (Fault::ChangesAtAResend, own, 16),
        (Fault::ServesVersion1, own, 9),
        (Fault::RetiresAnUnknownKey, own, 11),
        (Fault::TellsAKeyBehind(0), read, 2),
        (Fault::TellsAKeyBehind(1), read, 5),
        (Fault::TellsAKeyBehind(2), read, 8),
        (Fault::SendsALabel, read, 4),
        (Fault::BoundsNoReference, scan, 8),
        (Fault::CountsEveryPrincipal, scan, 6),
        (Fault::CountsRetired, scan, 10),
        (Fault::CountsEveryWorkspace, scan, 14),
        (Fault::SaysCurrent, scan, 6),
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

/// The files of this suite, by their names less `.json`.
fn own_files() -> impl Iterator<Item = String> {
    let entries = std::fs::read_dir(fixtures_version_2_dir()).expect("the directory lists");
    let names = entries.map(|entry| entry.unwrap().path().file_stem().unwrap().to_owned());
    names
        .map(|name| name.into_string().unwrap())
        .filter(|name| name.starts_with("reference-") || name == "reach-of-a-host-name")
}

fn case_of(file: &str) -> Case {
    let path = fixtures_version_2_dir().join(file).with_extension("json");
    let text = std::fs::read(path).expect("the case file reads");
    serde_json::from_slice(&text).expect("the case file decodes")
}

fn one_result(provider: &mut dyn Provider, case: &Case) -> CaseResult {
    let mut report = run(provider, std::slice::from_ref(case), "references");
    report.cases.remove(0).result
}

/// Rejects a suite that takes every third capability, one that takes none, and one that takes `host_references` in another
/// form than the contract's.
#[test]
fn a_capability_of_version_2_is_of_memory_or_of_a_name_that_begins_host() {
    let case = json!({"name": "t", "steps": [{"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [2],
            "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}}]});
    let case: Case = serde_json::from_value(case).expect("it decodes");
    use Operation::{Find, Read, Write};
    let reference = Some(Retention::Reference);
    let durable = Some(Retention::Durable);
    let rows = [
        (Fault::Lists("host_x", &[Find], false, reference), true),
        (Fault::Lists("host_x", &[Find, Read], true, None), true),
        (Fault::Lists("other_x", &[Find], false, None), false),
        (Fault::Lists("x_host", &[Find], false, None), false),
        (Fault::Lists("hosts", &[Find], false, None), false),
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

/// Without a word of the case on the pairs, the suite's own rule holds a result to one that a `refer` handed in.
#[test]
fn a_result_of_another_pair_fails_a_case_that_states_none() {
    let mut case = serde_json::to_value(case_of("reference-capability")).expect("it encodes");
    case["steps"][3]["find"]["expect"] = json!({"count": 1});
    let case: Case = serde_json::from_value(case).expect("it decodes");
    let mut kept = ScriptedProvider::both_versions().with_write();
    assert_eq!(one_result(&mut kept, &case), CaseResult::Pass);
    for fault in [Fault::TrimsAKey, Fault::EndsARevisionEarly] {
        let result = one_result(&mut Faulty::new(fault), &case);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains("no pair")),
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

/// Bind's answer lists the source under version 2 alone, whichever the host asks for. Rejects a provider that lists it under
/// version 1 and denies each request of it there.
#[test]
fn bind_lists_host_references_under_version_2_alone() {
    let mut provider = ScriptedProvider::both_versions().with_write();
    provider.open(None).expect("a store opens");
    for (version, lists) in [(1, 0), (2, 1)] {
        let request = json!({"request_id": "b", "versions": [version], "workspace": "w", "principal": "p",
            "host_session": "s", "sources": [SOURCE], "operations": ["find", "write"]});
        let request = serde_json::from_value(request).expect("a Bind");
        let extra = Map::new();
        let answer = provider.bind(&format!("g-{version}"), &Sent { request, extra });
        let BindBody::Bound { capabilities, .. } = answer.expect("it completes").body else {
            panic!("version {version} is bound");
        };
        let listed = capabilities.iter().filter(|of| of.source == SOURCE).count();
        assert_eq!(listed, lists, "version {version}");
    }
}

/// Each row changes one member of a case that loads, and the loader refuses it. A capability under a name that begins
/// `host_` loads, which this crate need not know.
#[test]
fn the_loader_refuses_a_reference_that_no_answer_can_meet() {
    let mut named = serde_json::to_value(case_of("reference-capability")).expect("it encodes");
    named["capability"] = json!({"source": "host_x", "operation": "find"});
    let named: Case = serde_json::from_value(named).expect("it decodes");
    assert_eq!(named.check(), Ok(()));
    let (order, own) = ("reference-order", "reference-of-its-principal");
    let read = "reference-read";
    let pair = json!([{"key": "doc-9", "revision": 7}]);
    let twice = json!([{"key": "doc-1", "revision": 7}, {"key": "doc-1", "revision": 7}]);
    let current = json!([{"source": SOURCE, "outcome": "complete", "freshness": "current"}]);
    let rows = [
        // A pair that no `refer` handed in, or one twice, and references of a source that the Find does not search.
        (
            order,
            "/steps/8/find/expect/references",
            pair.clone(),
            "distinct pairs",
        ),
        (
            order,
            "/steps/8/find/expect/references",
            twice,
            "distinct pairs",
        ),
        (
            order,
            "/steps/3/write/expect/changed_reference",
            pair[0].clone(),
            "no answer",
        ),
        (
            order,
            "/steps/3/write/form/refer/key",
            json!("doc-2"),
            "no answer",
        ),
        (
            own,
            "/steps/9/find/expect",
            json!({"references": []}),
            "does not search",
        ),
        (order, "/steps/8/find/name", json!("n"), "joins no other"),
        // The words of a `write` of memory, and `denied` where the binding allows it.
        (order, "/steps/2/write/expect", json!("denied"), "no answer"),
        (
            order,
            "/steps/2/write/expect",
            json!({"refused": "record_protected"}),
            "no answer",
        ),
        (
            order,
            "/steps/2/write/expect",
            json!({"refused": "malformed_request"}),
            "no answer",
        ),
        (order, "/steps/2/write/source", json!("memory"), "no answer"),
        // A key and an order out of their bounds are refused as malformed.
        (
            order,
            "/steps/2/write/form/refer/key",
            json!(""),
            "malformed",
        ),
        (
            order,
            "/steps/2/write/form/refer/order",
            json!(1_u64 << 53),
            "malformed",
        ),
        (
            order,
            "/steps/12/write/form/retire/key/host/key",
            json!(""),
            "malformed",
        ),
        (read, "/steps/2/read/key/host/key", json!(""), "malformed"),
        // No build serves a Read of the source, and none vouches for it behind a term.
        (
            read,
            "/steps/2/read/expect",
            json!({"outcome": "missing"}),
            "answers denied",
        ),
        (own, "/steps/7/find/expect/sources", current, "stale"),
    ];
    for (file, at, value, words) in rows {
        let mut case = serde_json::to_value(case_of(file)).expect("a case encodes");
        match case.pointer_mut(at) {
            Some(member) => *member = value,
            None => {
                let (holder, member) = at.rsplit_once('/').expect("a member");
                case.pointer_mut(holder).expect("an object")[member] = value;
            }
        }
        let case: Case = serde_json::from_value(case).expect("it decodes");
        let refused = case.check().expect_err(at);
        assert!(refused.contains(words), "{file} {at}: {refused}");
    }
}
