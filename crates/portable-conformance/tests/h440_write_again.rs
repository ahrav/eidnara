//! Outside seat h440 (explore, fields): the contract's section "A write sent again" held to a model of its own
//! sentences, by three runs. This file is a seat's rig on a seat's branch and belongs to no tree that a ticket lands.
//!
//! 1. `the_scripted_provider_against_the_model`: every history of a small alphabet (a `write` of three writers, two
//!    `write_id`s and fourteen forms; an operator's erase and delete; a restart) up to a depth, run through the suite's
//!    scripted provider. Each answer is held to what the section says, and the last step's effect to a look at the store.
//! 2. `the_published_cases_by_rule`: the release's and version 2's case files run through the same shadow, which names
//!    the rule of the section that each `write` of a case exercises; the rules that the histories reach and no case does
//!    are listed.
//! 3. `the_wrong_providers_against_the_published_cases`: the scripted provider with one sentence broken, run against
//!    every published case and against the histories.
//!
//! The model keeps what the section keeps and nothing else: for each workspace identity, principal and `write_id` the
//! first write that took effect, and the keys whose text an operator erased. What a Read of a pair answers is asked of
//! the provider itself, since the contract states a `correct`'s and a `retire`'s `changed` and `missing` by that Read.
//!
//! Run: `H440_DEPTH=3 H440_OUT=<dir> cargo test --release -p portable-conformance --test h440_write_again -- --nocapture`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::sync::Mutex;
use std::time::Duration;

use portable_conformance::{
    CaseResult, Memory, Opened, Provider, ProviderError, Quotation, ScriptedProvider, Sent,
    SentCapture, Statement, StoreState, Stored, fixtures_dir, fixtures_version_2_dir, load_cases,
    run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, CaptureAnswer, CorrectForm, EndAnswer, EndRequest,
    FindAnswer, FindBody, FindRequest, LeasedWork, MemoryContent, PutForm, ReachAnswer,
    ReachRequest, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, RetireForm, WriteAnswer,
    WriteBody, WriteForm, WriteOutcome, WriteRequest,
};
use serde_json::Map;

const MEMORY: &str = "memory";
const REFERENCES: &str = "host_references";

/// The workspace identity, the principal and the `write_id`: what tells a write sent again.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Identity {
    owner: String,
    principal: String,
    write_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Put,
    Correct,
    Retire,
}

impl Kind {
    fn of(form: &WriteForm) -> Option<Self> {
        match form {
            WriteForm::Put(_) => Some(Self::Put),
            WriteForm::Correct(_) => Some(Self::Correct),
            WriteForm::Retire(_) => Some(Self::Retire),
            WriteForm::Refer(_) => None,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Put => "put",
            Self::Correct => "correct",
            Self::Retire => "retire",
        }
    }
}

/// The first write that took effect under an identity, and where it stood when it did.
#[derive(Clone, Debug)]
struct Receipt {
    form: WriteForm,
    pair: (String, u64),
    kind: Kind,
    restarts: u64,
    gateway: String,
    session: String,
    workspace: String,
    corrections: u64,
}

#[derive(Clone, Debug)]
struct Bound {
    handle: String,
    owner: String,
    workspace: String,
    principal: String,
    session: String,
    allows: bool,
    lost: bool,
}

/// One `write` as the shadow saw it: the rules it exercises, what the section says of it where the model can say, and
/// what the provider answered.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Seen {
    tags: Vec<String>,
    predicted: Option<String>,
    actual: String,
}

/// One sentence of the section broken, in a provider that is otherwise the scripted one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Mutant {
    /// The receipt of a `put` or a `correct` goes with the text that an operator's erase takes, so the same write sent
    /// again is a first one: a `put` stores its text anew.
    ErasePutsBack,
    /// The same behind an operator's delete of the workspace's memory.
    DeletePutsBack,
    /// A `retire` sent again behind an erase of its record is refused with `write_id_reused`.
    RefusesARetireBehindAnErase,
    /// Two `write_id`s that differ in the case of their letters alone are one.
    FoldsTheCase,
    /// Two `write_id`s that differ in spaces at their end alone are one.
    TrimsTheEnd,
    /// Two `write_id`s that differ in how a letter and its accent are written, as one code point or as two, are one.
    ComposesTheLetters,
    /// Two `write_id`s that are equal in their first bytes, this many, are one.
    CutsAt(usize),
    /// A write under a spent `write_id` whose text differs from the first in letter case or in spaces at its ends alone is
    /// answered as the first.
    FoldsTheText,
    /// A `write_id` is looked up ahead of the line's shape: a line that is malformed under a spent one is answered as the
    /// first write was.
    AnswersAheadOfTheShape,
    /// A `write_id` is looked up ahead of the handle: the same write under the handle of another gateway's binding is
    /// answered as the first time where the gateway's own binding has written under it.
    AnswersUnderAnyHandle,
    /// A `write` that was `denied` spends its `write_id`.
    SpendsOnDenied,
    /// A `write` that was `unavailable`, at a store that was lost, spends its `write_id`: sent again at a store that
    /// stands it is refused with `write_id_reused`, which tells its caller that it took effect.
    SpendsOnUnavailable,
    /// A `write` that was `missing` spends its `write_id` for another pair or form.
    SpendsOnMissing,
    /// A `correct` sent again behind a retirement of its record answers `missing`, as a Read of its pair does.
    MissesACorrectBehindARetire,
    /// A `refer` that was written spends its `write_id` for `memory`.
    RefersSpend,
    /// Two controls, which the published cases hold: each write is a first one, and the receipts end at a restart.
    TellsNoResend,
    ForgetsAtARestart,
}

const MUTANTS: [Mutant; 20] = [
    Mutant::ErasePutsBack,
    Mutant::DeletePutsBack,
    Mutant::RefusesARetireBehindAnErase,
    Mutant::FoldsTheCase,
    Mutant::TrimsTheEnd,
    Mutant::ComposesTheLetters,
    Mutant::CutsAt(64),
    Mutant::CutsAt(32),
    Mutant::CutsAt(16),
    Mutant::CutsAt(8),
    Mutant::FoldsTheText,
    Mutant::AnswersAheadOfTheShape,
    Mutant::AnswersUnderAnyHandle,
    Mutant::SpendsOnDenied,
    Mutant::SpendsOnUnavailable,
    Mutant::SpendsOnMissing,
    Mutant::MissesACorrectBehindARetire,
    Mutant::RefersSpend,
    Mutant::TellsNoResend,
    Mutant::ForgetsAtARestart,
];

/// What a mutant does with a `write` ahead of the provider.
enum Route {
    Same,
    Under(String),
    Direct(WriteBody),
}

/// A provider with the model beside it. With no mutant it forwards every call as it stands, and asks one Read of its
/// own ahead of a `correct` or a `retire` that the model takes for a first one.
struct Shadow<P> {
    inner: P,
    mutant: Option<Mutant>,
    owners: HashMap<String, String>,
    gateways: HashMap<String, Bound>,
    ended: HashSet<String>,
    receipts: HashMap<Identity, Receipt>,
    vain: HashMap<Identity, BTreeSet<&'static str>>,
    owner_of: HashMap<String, String>,
    corrections: HashMap<String, u64>,
    retired: HashSet<String>,
    erased: HashSet<String>,
    restarts: u64,
    unavailable: bool,
    log: Vec<Seen>,
    reborn: HashSet<Identity>,
    spent: HashSet<Identity>,
    missed: HashMap<Identity, WriteForm>,
    referred: HashSet<Identity>,
    sends: u64,
}

fn owner(workspace: &str, directory: Option<&String>, existing_project: bool) -> String {
    match directory {
        Some(directory) if existing_project => format!("project:{directory}"),
        _ => format!("workspace:{workspace}"),
    }
}

fn plain<T>(request: T) -> Sent<T> {
    Sent {
        request,
        extra: Map::new(),
    }
}

fn word(body: &WriteBody) -> &'static str {
    match body {
        WriteBody::Refused { refusal } => match refusal {
            Refusal::WriteIdReused => "write_id_reused",
            Refusal::RecordProtected => "record_protected",
            Refusal::MalformedRequest => "malformed_request",
            _ => "refused_otherwise",
        },
        WriteBody::Answered(WriteOutcome::Written { .. }) => "written",
        WriteBody::Answered(WriteOutcome::Changed { .. }) => "changed",
        WriteBody::Answered(WriteOutcome::Missing) => "missing",
        WriteBody::Answered(WriteOutcome::Denied) => "denied",
        WriteBody::Answered(_) => "unavailable",
    }
}

fn pair_of(form: &WriteForm) -> Option<(&String, u64)> {
    match form {
        WriteForm::Correct(CorrectForm { key, revision, .. })
        | WriteForm::Retire(RetireForm { key, revision }) => Some((key, *revision)),
        WriteForm::Put(_) | WriteForm::Refer(_) => None,
    }
}

/// The form with each member of its text in small letters and without the spaces at its ends.
fn folded(form: &WriteForm) -> WriteForm {
    let fold = |content: &MemoryContent| MemoryContent {
        category: content.category.trim().to_lowercase(),
        summary: content.summary.trim().to_lowercase(),
        rationale: content.rationale.trim().to_lowercase(),
    };
    match form {
        WriteForm::Put(PutForm { content }) => WriteForm::Put(PutForm {
            content: fold(content),
        }),
        WriteForm::Correct(CorrectForm {
            key,
            revision,
            content,
        }) => WriteForm::Correct(CorrectForm {
            key: key.clone(),
            revision: *revision,
            content: fold(content),
        }),
        other => other.clone(),
    }
}

/// What the provider's own Read says of a pair.
enum Pair {
    Content,
    Changed,
    Missing,
    Unknown,
}

impl<P: Provider> Shadow<P> {
    fn new(inner: P, mutant: Option<Mutant>) -> Self {
        Self {
            inner,
            mutant,
            owners: HashMap::new(),
            gateways: HashMap::new(),
            ended: HashSet::new(),
            receipts: HashMap::new(),
            vain: HashMap::new(),
            owner_of: HashMap::new(),
            corrections: HashMap::new(),
            retired: HashSet::new(),
            erased: HashSet::new(),
            restarts: 0,
            unavailable: false,
            log: Vec::new(),
            reborn: HashSet::new(),
            spent: HashSet::new(),
            missed: HashMap::new(),
            referred: HashSet::new(),
            sends: 0,
        }
    }

    /// An operator took the text of these records.
    fn erase(&mut self, keys: Vec<String>, by: Mutant) {
        for key in keys {
            if self.mutant == Some(by) {
                let gone: Vec<Identity> = (self.receipts.iter())
                    .filter(|(_, receipt)| receipt.kind != Kind::Retire && receipt.pair.0 == key)
                    .map(|(identity, _)| identity.clone())
                    .collect();
                self.reborn.extend(gone);
            }
            self.erased.insert(key);
        }
    }

    fn asked(&mut self, gateway: &str, handle: &str, key: &str, revision: u64) -> Pair {
        let request = ReadRequest {
            request_id: "h440-pair".into(),
            handle: handle.into(),
            source: MEMORY.into(),
            key: key.into(),
            revision,
            deadline_ms: 1000,
        };
        match (self.inner.read(gateway, &plain(request))).map(|answer| answer.body) {
            Ok(ReadBody::Answered(ReadOutcome::Content { .. })) => Pair::Content,
            Ok(ReadBody::Answered(ReadOutcome::Changed { .. })) => Pair::Changed,
            Ok(ReadBody::Answered(ReadOutcome::Missing)) => Pair::Missing,
            _ => Pair::Unknown,
        }
    }

    /// Which pair a `written` names, by what the model holds.
    fn detail(
        &self,
        form: &WriteForm,
        receipt: Option<&Receipt>,
        key: &str,
        revision: u64,
    ) -> &'static str {
        if receipt.is_some_and(|receipt| receipt.pair.0 == key && receipt.pair.1 == revision) {
            return "first-pair";
        }
        match form {
            WriteForm::Put(_) if !self.owner_of.contains_key(key) => "new-pair",
            WriteForm::Put(_) => "a-standing-key",
            WriteForm::Correct(CorrectForm {
                key: sent,
                revision: at,
                ..
            }) if sent == key && revision > *at => "its-pair",
            WriteForm::Retire(RetireForm {
                key: sent,
                revision: at,
            }) if sent == key && revision == *at => "its-pair",
            _ => "another-pair",
        }
    }

    /// What the section says of a `write` of `memory` on a binding that allows it and whose store stands: the rules it
    /// exercises, the answer, and the form's kind where the write is a first one that may take effect.
    fn judged(
        &mut self,
        gateway: &str,
        bound: &Bound,
        identity: &Identity,
        receipt: Option<&Receipt>,
        form: &WriteForm,
    ) -> (Vec<String>, Option<String>, Option<Kind>) {
        let mut tags = Vec::new();
        let Some(sent_kind) = Kind::of(form) else {
            return (
                vec!["denied.refer-of-memory".into()],
                Some("denied".into()),
                None,
            );
        };
        if let Some(receipt) = receipt {
            let kind = receipt.kind.word();
            let key = &receipt.pair.0;
            let is_same = receipt.form == *form;
            let is_erased = self.erased.contains(key);
            // "After an erase of a record's text ... a `put` or a `correct` that wrote any revision of that record is
            // refused with `write_id_reused`, whatever form, pair or content it sends".
            if is_erased && receipt.kind != Kind::Retire {
                let members = if is_same { "same" } else { "other" };
                tags.push(format!("erased.{kind}.{members}-members"));
                return (tags, Some("write_id_reused".into()), None);
            }
            // "with a different form, pair or content, is refused with `write_id_reused`".
            if !is_same {
                let what = if sent_kind != receipt.kind {
                    "form"
                } else if pair_of(form) != pair_of(&receipt.form) {
                    "pair"
                } else {
                    "content"
                };
                tags.push(format!("again.other.{what}"));
                if is_erased {
                    tags.push("again.other+erased-since".into());
                }
                return (tags, Some("write_id_reused".into()), None);
            }
            // "it answers `written` with the first write's key and revision"; "A `retire` sent again with the same
            // members is not refused on account of that erase."
            tags.push(format!("again.same.{kind}"));
            let since = [
                (self.restarts > receipt.restarts, "restart"),
                (gateway != receipt.gateway, "other-gateway"),
                (bound.session != receipt.session, "other-host-session"),
                (bound.workspace != receipt.workspace, "other-workspace-id"),
                (
                    self.corrections.get(key).copied().unwrap_or(0) > receipt.corrections,
                    "corrected-since",
                ),
                (
                    receipt.kind != Kind::Retire && self.retired.contains(key),
                    "retired-since",
                ),
                (is_erased, "erased-since"),
            ];
            let since = since.iter().filter(|(holds, _)| *holds);
            tags.extend(since.map(|(_, what)| format!("again.same.{kind}+{what}")));
            return (tags, Some("written:first-pair".into()), None);
        }
        // "A write that took no effect does not spend a new `write_id`"; "Two principals that send one `write_id` under
        // one workspace name different writes."
        for word in self.vain.get(identity).into_iter().flatten() {
            tags.push(format!("anew.after-{word}"));
        }
        let others = |same_owner: bool| {
            self.receipts.keys().any(|other| {
                other.write_id == identity.write_id
                    && (other.owner == identity.owner) == same_owner
                    && (other.principal == identity.principal) != same_owner
            })
        };
        if others(true) {
            tags.push("id.written-under-by-another-principal".into());
        }
        if others(false) {
            tags.push("id.written-under-in-another-workspace".into());
        }
        let kind = sent_kind.word();
        let (tag, predicted) = match pair_of(form) {
            None => (format!("first.{kind}"), Some("written:new-pair")),
            Some((key, revision)) => match self.asked(gateway, &bound.handle, key, revision) {
                Pair::Content => (format!("first.{kind}"), Some("written:its-pair")),
                Pair::Changed => ("noeffect.changed".to_owned(), Some("changed")),
                Pair::Missing => ("noeffect.missing".to_owned(), Some("missing")),
                Pair::Unknown => ("pair-not-readable".to_owned(), None),
            },
        };
        let first = (tag.starts_with("first.") || tag == "pair-not-readable").then_some(sent_kind);
        tags.insert(0, tag);
        (tags, predicted.map(str::to_owned), first)
    }

    /// What the mutant does with the `write` ahead of the provider.
    fn route(
        &self,
        request: &WriteRequest,
        bound: Option<&Bound>,
        identity: Option<&Identity>,
        receipt: Option<&Receipt>,
    ) -> Route {
        let Some(mutant) = self.mutant else {
            return Route::Same;
        };
        let under = |suffix: String| {
            let mut base = request.write_id.clone();
            while base.len() + suffix.len() > 128 {
                base.pop();
            }
            Route::Under(base + &suffix)
        };
        let reused = || {
            let refusal = Refusal::WriteIdReused;
            Route::Direct(WriteBody::Refused { refusal })
        };
        let is_allowed = bound.is_some_and(|bound| bound.allows && !bound.lost)
            && !self.unavailable
            && request.source == MEMORY;
        let is_first = is_allowed && receipt.is_none();
        match (mutant, identity) {
            (Mutant::ErasePutsBack | Mutant::DeletePutsBack, Some(identity))
                if self.reborn.contains(identity) =>
            {
                under("~h440".into())
            }
            (Mutant::RefusesARetireBehindAnErase, _) => match receipt {
                Some(receipt)
                    if is_allowed
                        && receipt.kind == Kind::Retire
                        && receipt.form == request.form
                        && self.erased.contains(&receipt.pair.0) =>
                {
                    reused()
                }
                _ => Route::Same,
            },
            (Mutant::MissesACorrectBehindARetire, _) => match receipt {
                Some(receipt)
                    if is_allowed
                        && receipt.kind == Kind::Correct
                        && receipt.form == request.form
                        && self.retired.contains(&receipt.pair.0) =>
                {
                    Route::Direct(WriteBody::Answered(WriteOutcome::Missing))
                }
                _ => Route::Same,
            },
            (Mutant::FoldsTheText, _) => match receipt {
                Some(receipt)
                    if is_allowed
                        && receipt.form != request.form
                        && folded(&receipt.form) == folded(&request.form) =>
                {
                    let (key, revision) = receipt.pair.clone();
                    Route::Direct(WriteBody::Answered(WriteOutcome::Written { key, revision }))
                }
                _ => Route::Same,
            },
            (Mutant::FoldsTheCase, _) => Route::Under(request.write_id.to_lowercase()),
            (Mutant::TrimsTheEnd, _) => {
                let trimmed = request.write_id.trim_end_matches(' ');
                match trimmed.is_empty() {
                    true => Route::Same,
                    false => Route::Under(trimmed.to_owned()),
                }
            }
            (Mutant::ComposesTheLetters, _) => {
                Route::Under(request.write_id.replace("e\u{301}", "\u{e9}"))
            }
            (Mutant::CutsAt(bytes), _) => {
                let mut cut = request.write_id.clone();
                while cut.len() > bytes {
                    cut.pop();
                }
                Route::Under(cut)
            }
            (Mutant::SpendsOnDenied | Mutant::SpendsOnUnavailable, Some(identity))
                if is_first && self.spent.contains(identity) =>
            {
                reused()
            }
            (Mutant::SpendsOnMissing, Some(identity))
                if is_first
                    && (self.missed.get(identity)).is_some_and(|form| *form != request.form) =>
            {
                reused()
            }
            (Mutant::RefersSpend, Some(identity))
                if is_first && self.referred.contains(identity) =>
            {
                reused()
            }
            (Mutant::TellsNoResend, _) => under(format!("~{}", self.sends)),
            (Mutant::ForgetsAtARestart, _) => under(format!("~r{}", self.restarts)),
            _ => Route::Same,
        }
    }
}

impl<P: Provider> Provider for Shadow<P> {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn passed_over(&self) -> Vec<String> {
        self.inner.passed_over()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        let (mutant, log, sends) = (self.mutant, std::mem::take(&mut self.log), self.sends);
        let inner = self.inner.open(scan_bound);
        // A fresh store holds nothing of the last one; the log and the count of sends are the run's.
        self.owners.clear();
        self.gateways.clear();
        self.ended.clear();
        self.receipts.clear();
        self.vain.clear();
        self.owner_of.clear();
        self.corrections.clear();
        self.retired.clear();
        self.erased.clear();
        self.reborn.clear();
        self.spent.clear();
        self.missed.clear();
        self.referred.clear();
        (self.restarts, self.unavailable) = (0, false);
        (self.mutant, self.log, self.sends) = (mutant, log, sends);
        inner
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let stored = self.inner.seed(statement)?;
        match statement {
            Statement::Workspace {
                workspace,
                directory,
                existing_project,
                ..
            } => {
                let owner = owner(workspace, directory.as_ref(), *existing_project);
                self.owners.insert(workspace.clone(), owner);
            }
            Statement::Put { workspace, .. } => {
                if let (Some(stored), Some(owner)) = (&stored, self.owners.get(workspace)) {
                    self.owner_of.insert(stored.key.clone(), owner.clone());
                }
            }
            Statement::Correct { key, .. } => {
                *self.corrections.entry(key.clone()).or_default() += 1
            }
            Statement::Retire { key, .. } => {
                self.retired.insert(key.clone());
            }
            Statement::Erase { key, .. } => self.erase(vec![key.clone()], Mutant::ErasePutsBack),
            Statement::Delete { workspace } => {
                let owner = format!("workspace:{workspace}");
                let keys = self.owner_of.iter().filter(|(_, of)| **of == owner);
                let keys = keys.map(|(key, _)| key.clone()).collect();
                self.erase(keys, Mutant::DeletePutsBack);
            }
            Statement::Caution { .. } | Statement::Hide { .. } => {}
        }
        Ok(stored)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)?;
        match state {
            StoreState::Unavailable => self.unavailable = true,
            StoreState::Restarted => {
                self.unavailable = false;
                self.restarts += 1;
                self.gateways
                    .values_mut()
                    .for_each(|bound| bound.lost = true);
            }
            StoreState::Behind { .. } => {}
        }
        Ok(())
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let answer = self.inner.bind(gateway, sent)?;
        if let BindBody::Bound {
            version, handle, ..
        } = &answer.body
        {
            let request = &sent.request;
            let allows = *version == 2
                && request.operations.iter().any(|word| word == "write")
                && request.sources.iter().any(|source| source == MEMORY);
            let bound = Bound {
                handle: handle.clone(),
                owner: owner(
                    &request.workspace,
                    request.directory.as_ref(),
                    request.existing_project,
                ),
                workspace: request.workspace.clone(),
                principal: request.principal.clone(),
                session: request.host_session.clone(),
                allows,
                lost: false,
            };
            self.gateways.insert(gateway.to_owned(), bound);
        }
        Ok(answer)
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        self.inner.reach(gateway, request)
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        // "Without `source`, `end` ends the binding. The handle then names no binding: each later request ... answers
        // `denied`". An `end` of a source leaves `memory` as it stands.
        let answer = self.inner.end(gateway, request)?;
        let ended = portable_contract::EndBody::Answered {
            outcome: portable_contract::EndOutcome::Ended,
        };
        if answer.body == ended && request.request.source.is_none() {
            self.ended.insert(gateway.to_owned());
        }
        Ok(answer)
    }

    fn write(
        &mut self,
        gateway: &str,
        sent: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        self.sends += 1;
        let request = &sent.request;
        let bound = (self.gateways.get(gateway))
            .filter(|bound| bound.handle == request.handle)
            .cloned();
        let identity = bound.as_ref().map(|bound| Identity {
            owner: bound.owner.clone(),
            principal: bound.principal.clone(),
            write_id: request.write_id.clone(),
        });
        let receipt = (identity.as_ref())
            .and_then(|identity| self.receipts.get(identity))
            .cloned();
        let is_memory = request.source == MEMORY;
        let (mut tags, mut predicted, mut first) = (Vec::new(), None, None);
        // The first write under this `write_id` of the gateway's own binding, whatever handle the line names: "it is the
        // same answer ... for a `write_id` that was sent before and one that never was".
        let of_the_gateway = (self.gateways.get(gateway))
            .map(|bound| Identity {
                owner: bound.owner.clone(),
                principal: bound.principal.clone(),
                write_id: request.write_id.clone(),
            })
            .and_then(|identity| self.receipts.get(&identity))
            .cloned();
        let spent = if of_the_gateway.is_some() && is_memory {
            "+spent-write-id"
        } else {
            ""
        };
        match &bound {
            None => {
                tags.push(format!("denied.no-binding-under-the-handle{spent}"));
                predicted = Some("denied".to_owned());
            }
            Some(_) if self.ended.contains(gateway) => {
                tags.push(format!("behind-an-end{spent}"));
                predicted = Some("denied".into());
            }
            // "no other source passes this step for a `write`".
            Some(_) if !is_memory && request.source != REFERENCES => {
                tags.push("denied.another-source".into());
                predicted = Some("denied".into());
            }
            Some(_) if !is_memory => {
                let source = if request.source == REFERENCES {
                    REFERENCES
                } else {
                    "another"
                };
                tags.push(format!("source.{source}"));
            }
            Some(bound) if !bound.allows => {
                tags.push(format!("denied.binding-does-not-allow{spent}"));
                predicted = Some("denied".into());
            }
            Some(bound) if bound.lost || self.unavailable => {
                tags.push("unavailable.store-lost".into());
                predicted = Some("unavailable".into());
            }
            Some(bound) => {
                let identity = identity.as_ref().expect("a bound gateway has an identity");
                (tags, predicted, first) =
                    self.judged(gateway, bound, identity, receipt.as_ref(), &request.form);
            }
        }
        // Behind an `end` the model does not say what the binding allows, so a mutant leaves the write as it is.
        let known = bound.as_ref().filter(|_| !self.ended.contains(gateway));
        let route = self.route(request, known, identity.as_ref(), receipt.as_ref());
        let mut answer = match route {
            Route::Same => self.inner.write(gateway, sent)?,
            Route::Under(write_id) => {
                let mut other = sent.clone();
                other.request.write_id = write_id;
                self.inner.write(gateway, &other)?
            }
            Route::Direct(body) => WriteAnswer {
                request_id: Some(request.request_id.clone()),
                body,
            },
        };
        if self.mutant == Some(Mutant::AnswersUnderAnyHandle)
            && bound.is_none()
            && word(&answer.body) == "denied"
            && let Some(receipt) =
                (of_the_gateway.as_ref()).filter(|receipt| receipt.form == request.form)
        {
            let (key, revision) = receipt.pair.clone();
            answer.body = WriteBody::Answered(WriteOutcome::Written { key, revision });
        }
        if self.mutant == Some(Mutant::AnswersAheadOfTheShape)
            && word(&answer.body) == "malformed_request"
            && let Some(receipt) = &receipt
        {
            let (key, revision) = receipt.pair.clone();
            answer.body = WriteBody::Answered(WriteOutcome::Written { key, revision });
        }
        let said = word(&answer.body);
        let actual = match &answer.body {
            WriteBody::Answered(WriteOutcome::Written { key, revision }) => {
                let detail = self.detail(&request.form, receipt.as_ref(), key, *revision);
                format!("written:{detail}")
            }
            _ => said.to_owned(),
        };
        if said == "malformed_request" {
            (tags, predicted, first) = (vec!["malformed".into()], None, None);
        } else if said == "record_protected" && predicted.as_deref() == Some("written:its-pair") {
            // "A provider may protect records from a `write`".
            tags.push("noeffect.protected".into());
            (predicted, first) = (Some(actual.clone()), None);
        }
        if let (Some(bound), Some(identity)) = (&bound, &identity)
            && said != "malformed_request"
        {
            match (&answer.body, first) {
                (WriteBody::Answered(WriteOutcome::Written { key, revision }), Some(kind))
                    if is_memory =>
                {
                    match kind {
                        Kind::Put => drop(self.owner_of.insert(key.clone(), bound.owner.clone())),
                        Kind::Correct => *self.corrections.entry(key.clone()).or_default() += 1,
                        Kind::Retire => drop(self.retired.insert(key.clone())),
                    }
                    let receipt = Receipt {
                        form: request.form.clone(),
                        pair: (key.clone(), *revision),
                        kind,
                        restarts: self.restarts,
                        gateway: gateway.to_owned(),
                        session: bound.session.clone(),
                        workspace: bound.workspace.clone(),
                        corrections: self.corrections.get(key).copied().unwrap_or(0),
                    };
                    self.receipts.insert(identity.clone(), receipt);
                }
                _ if is_memory && receipt.is_none() && said != "written" => {
                    self.vain.entry(identity.clone()).or_default().insert(said);
                }
                _ => {}
            }
            match self.mutant {
                Some(Mutant::SpendsOnDenied) if said == "denied" && known.is_some() => {
                    self.spent.insert(identity.clone());
                }
                Some(Mutant::SpendsOnUnavailable) if said == "unavailable" && is_memory => {
                    self.spent.insert(identity.clone());
                }
                Some(Mutant::SpendsOnMissing) if said == "missing" && is_memory => {
                    self.missed
                        .entry(identity.clone())
                        .or_insert_with(|| request.form.clone());
                }
                Some(Mutant::RefersSpend) if said == "written" && request.source == REFERENCES => {
                    self.referred.insert(identity.clone());
                }
                _ => {}
            }
        }
        self.log.push(Seen {
            tags,
            predicted,
            actual,
        });
        Ok(answer)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        self.inner.capture(gateway, request)
    }

    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        self.inner.infer(work, answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.inner.find(gateway, request)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.inner.read(gateway, request)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.gateways.remove(gateway);
        self.ended.remove(gateway);
        self.inner.close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        self.inner.bind_wait()
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The histories.

/// The writers of a history: a gateway, its workspace, its principal and its host session. The first two share a workspace;
/// the fourth lists no `write`; the fifth is the first under another host session; the last two bind two workspace names of
/// one existing project, which are one workspace identity.
const WRITERS: [(&str, &str, &str, &str); 7] = [
    ("gb", "a", "bob", "s"),
    ("gc", "a", "carol", "s"),
    ("gd", "b", "bob", "s"),
    ("ge", "a", "bob", "s"),
    ("gf", "a", "bob", "t"),
    ("gp", "p1", "dora", "s"),
    ("gq", "p2", "dora", "s"),
];
/// The fourth writer's binding lists no `write`: it is bob in `a` once more, and each `write` on it is `denied`.
const READER: &str = "ge";
/// The directory of the existing project that the workspaces `p1` and `p2` are.
const PROJECT: &str = "shop";
/// The two texts of a history's writes. Those of the mutant that folds a text differ in letter case and in a space at the
/// end alone.
fn texts_for(mutant: Option<Mutant>) -> [&'static str; 2] {
    match mutant {
        Some(Mutant::FoldsTheText) => ["delta x-ray", "Delta X-ray "],
        _ => ["delta x-ray", "delta yankee"],
    }
}
const UNWRITTEN: (&str, u64) = ("scripted/h440-no-write-put-this", 100_003);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Target {
    /// The memory that a statement put into workspace `a` ahead of the history.
    Seeded,
    /// The first record that a `put` of the history started in workspace `a`, or a key that nothing wrote.
    Put,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum At {
    Latest,
    First,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Form {
    Put(usize),
    Correct(Target, At, usize),
    Retire(Target, At),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Op {
    Write {
        writer: usize,
        id: usize,
        form: Form,
    },
    Erase(Target),
    Delete,
    Restart,
    /// The store is lost until a restart: each `write` that would reach it answers `unavailable`.
    Lose,
}

fn alphabet(writers: usize) -> Vec<Op> {
    let mut forms = vec![Form::Put(0), Form::Put(1)];
    for target in [Target::Seeded, Target::Put] {
        for at in [At::Latest, At::First] {
            forms.extend([
                Form::Correct(target, at, 0),
                Form::Correct(target, at, 1),
                Form::Retire(target, at),
            ]);
        }
    }
    let mut ops = Vec::new();
    for writer in 0..writers {
        for id in 0..2 {
            ops.extend(forms.iter().map(|form| Op::Write {
                writer,
                id,
                form: *form,
            }));
        }
    }
    ops.extend([
        Op::Erase(Target::Seeded),
        Op::Erase(Target::Put),
        Op::Delete,
        Op::Restart,
    ]);
    // The lost store is a step of its own choice, so that the tables without it stand as they were written.
    if setting("H440_LOSE", 0) == 1 {
        ops.push(Op::Lose);
    }
    ops
}

fn show(op: &Op) -> String {
    let target = |target: &Target| match target {
        Target::Seeded => "S",
        Target::Put => "P",
    };
    match op {
        Op::Write { writer, id, form } => {
            let (gateway, workspace, principal, _) = WRITERS[*writer];
            let form = match form {
                Form::Put(text) => format!("put({})", ["x", "y"][*text]),
                Form::Correct(of, at, text) => {
                    format!("correct({}@{at:?},{})", target(of), ["x", "y"][*text])
                }
                Form::Retire(of, at) => format!("retire({}@{at:?})", target(of)),
            };
            format!("{gateway}({principal}@{workspace}):w{}:{form}", id + 1)
        }
        Op::Erase(of) => format!("erase({})", target(of)),
        Op::Delete => "delete(a)".into(),
        Op::Restart => "restart".into(),
        Op::Lose => "lose".into(),
    }
}

/// What a look at the store shows: each record that a Find of the texts' common term returns to bob in `a` and in `b`,
/// under its gateway and key, with its revision and the summary that a Read of it answers.
type Look = BTreeMap<String, (u64, String)>;

struct World<P> {
    shadow: Shadow<P>,
    ids: [String; 2],
    /// The directory of the existing project that two of the writers bind.
    project: String,
    handles: HashMap<&'static str, String>,
    seeded: (String, u64),
    put: Option<(String, u64)>,
    heads: HashMap<String, u64>,
    binds: u64,
    /// Whether the store is lost, from a step that loses it to a restart.
    lost: bool,
}

impl<P: Provider> World<P> {
    fn new(provider: P, mutant: Option<Mutant>, ids: &[String; 2]) -> Self {
        let mut shadow = Shadow::new(provider, mutant);
        let root = shadow.open(None).expect("the store opens").root;
        let project = format!("{}/{PROJECT}", root.trim_end_matches('/'));
        for workspace in ["a", "b"] {
            shadow
                .seed(&Statement::workspace(workspace))
                .expect("a workspace");
        }
        for workspace in ["p1", "p2"] {
            let mapped = Statement::Workspace {
                workspace: workspace.into(),
                directory: Some(project.clone()),
                existing_project: true,
                resolves: true,
                has_repository: true,
            };
            shadow.seed(&mapped).expect("a mapped workspace");
        }
        let content = MemoryContent {
            category: "DECISION".into(),
            summary: "delta sierra".into(),
            rationale: "the memory that a statement put".into(),
        };
        let memory = Memory {
            content,
            writer: "assistant".into(),
            lineage: "eidnara_memory".into(),
            author: None,
            own: false,
        };
        let put = Statement::Put {
            workspace: "a".into(),
            memory,
        };
        let stored = shadow.seed(&put).expect("a put").expect("a pair");
        let mut world = Self {
            shadow,
            ids: ids.clone(),
            project,
            handles: HashMap::new(),
            seeded: (stored.key, stored.revision),
            put: None,
            heads: HashMap::new(),
            binds: 0,
            lost: false,
        };
        world.bind_all();
        world
    }

    fn bind_all(&mut self) {
        for (gateway, workspace, principal, session) in WRITERS {
            self.binds += 1;
            let words: &[&str] = match gateway == READER {
                true => &["find", "read"],
                false => &["find", "read", "write"],
            };
            let request = BindRequest {
                request_id: format!("h440-bind-{}", self.binds),
                versions: vec![2],
                workspace: workspace.into(),
                principal: principal.into(),
                host_session: session.into(),
                sources: vec![MEMORY.into()],
                operations: words.iter().map(|word| (*word).to_owned()).collect(),
                directory: workspace.starts_with('p').then(|| self.project.clone()),
                existing_project: workspace.starts_with('p'),
            };
            let answer = self.shadow.bind(gateway, &plain(request)).expect("a bind");
            let BindBody::Bound { handle, .. } = answer.body else {
                panic!("a history's bind is refused: {answer:?}");
            };
            self.handles.insert(gateway, handle);
        }
    }

    fn pair(&self, target: Target, at: At) -> (String, u64) {
        let (key, first) = match target {
            Target::Seeded => self.seeded.clone(),
            Target::Put => (self.put.clone()).unwrap_or((UNWRITTEN.0.into(), UNWRITTEN.1)),
        };
        let revision = match at {
            At::First => first,
            At::Latest => self.heads.get(&key).copied().unwrap_or(first),
        };
        (key, revision)
    }

    fn form(&self, form: &Form) -> WriteForm {
        let content = |text: &usize| MemoryContent {
            category: "DECISION".into(),
            summary: texts_for(self.shadow.mutant)[*text].into(),
            rationale: "a history's text".into(),
        };
        match form {
            Form::Put(text) => WriteForm::Put(PutForm {
                content: content(text),
            }),
            Form::Correct(target, at, text) => {
                let (key, revision) = self.pair(*target, *at);
                let content = content(text);
                WriteForm::Correct(CorrectForm {
                    key,
                    revision,
                    content,
                })
            }
            Form::Retire(target, at) => {
                let (key, revision) = self.pair(*target, *at);
                WriteForm::Retire(RetireForm { key, revision })
            }
        }
    }

    /// Takes one step. `None` where the step cannot be taken: an erase of a record that is not live. A `write` returns
    /// what the shadow saw of it.
    fn apply(&mut self, op: &Op) -> Option<Option<Seen>> {
        match op {
            Op::Write { writer, id, form } => {
                let (gateway, workspace, ..) = WRITERS[*writer];
                let request = WriteRequest {
                    request_id: format!("h440-write-{}", self.shadow.sends),
                    handle: self.handles[gateway].clone(),
                    source: MEMORY.into(),
                    write_id: self.ids[*id].clone(),
                    deadline_ms: 5000,
                    form: self.form(form),
                };
                let answer = self
                    .shadow
                    .write(gateway, &plain(request))
                    .expect("a write is answered");
                let seen = self.shadow.log.pop().expect("the shadow saw the write");
                match &answer.body {
                    WriteBody::Answered(WriteOutcome::Written { key, revision }) => {
                        if seen.actual == "written:new-pair"
                            && workspace == "a"
                            && self.put.is_none()
                        {
                            self.put = Some((key.clone(), *revision));
                        }
                        if seen.actual == "written:its-pair" && matches!(form, Form::Correct(..)) {
                            self.heads.insert(key.clone(), *revision);
                        }
                    }
                    WriteBody::Answered(WriteOutcome::Changed { key, revision }) => {
                        self.heads.insert(key.clone(), *revision);
                    }
                    _ => {}
                }
                Some(Some(seen))
            }
            Op::Erase(target) => {
                let (key, revision) = self.pair(*target, At::Latest);
                let erase = Statement::Erase { key, revision };
                self.shadow.seed(&erase).ok().map(|_| None)
            }
            Op::Delete => {
                let workspace = "a".into();
                let delete = Statement::Delete { workspace };
                self.shadow.seed(&delete).ok().map(|_| None)
            }
            Op::Lose => {
                // Once: a store that is lost is not lost again.
                if self.lost {
                    return None;
                }
                self.shadow
                    .set_store(&StoreState::Unavailable)
                    .expect("the loss of the store");
                self.lost = true;
                Some(None)
            }
            Op::Restart => {
                self.lost = false;
                self.shadow
                    .set_store(&StoreState::Restarted)
                    .expect("a restart");
                for (gateway, ..) in WRITERS {
                    self.shadow.close(gateway).expect("a close");
                }
                self.bind_all();
                Some(None)
            }
        }
    }

    fn look(&mut self) -> Look {
        let mut look = Look::new();
        // A lost store shows nothing; the step that weighs it leaves the look out.
        if self.lost {
            return look;
        }
        for gateway in ["gb", "gd", "gp"] {
            let handle = self.handles[gateway].clone();
            let find = FindRequest {
                request_id: "h440-look".into(),
                handle: handle.clone(),
                query: "delta".into(),
                sources: vec![MEMORY.into()],
                limit: 20,
                deadline_ms: 1000,
                candidates: None,
            };
            let answer = self.shadow.find(gateway, &plain(find)).expect("a find");
            let FindBody::Found { results, .. } = answer.body else {
                panic!("a look's find is refused: {:?}", answer.body);
            };
            for result in results {
                let read = ReadRequest {
                    request_id: "h440-look".into(),
                    handle: handle.clone(),
                    source: MEMORY.into(),
                    key: result.key.clone(),
                    revision: result.revision,
                    deadline_ms: 1000,
                };
                let answer = self.shadow.read(gateway, &plain(read)).expect("a read");
                let summary = match answer.body {
                    ReadBody::Answered(ReadOutcome::Content { content, .. }) => content.summary,
                    other => format!("{other:?}"),
                };
                look.insert(
                    format!("{gateway}/{}", result.key),
                    (result.revision, summary),
                );
            }
        }
        look
    }
}

/// How two looks differ, in words that name no key: `+1 x-ray` a record more, `-1` one fewer, `~1 yankee` one whose
/// revision or text moved.
fn moved(before: &Look, after: &Look) -> String {
    let mut words = Vec::new();
    for (key, (_, summary)) in after {
        if !before.contains_key(key) {
            words.push(format!("+1 {summary:?}"));
        }
    }
    for key in before.keys() {
        if !after.contains_key(key) {
            words.push(format!("-1 in {}", &key[..2]));
        }
    }
    for (key, (revision, summary)) in after {
        match before.get(key) {
            Some((was, _)) if was < revision => words.push(format!("~1 {summary:?}")),
            Some(other) if *other != (*revision, summary.clone()) => {
                words.push(format!("?1 {summary:?}"))
            }
            _ => {}
        }
    }
    words.sort();
    match words.is_empty() {
        true => "nothing".into(),
        false => words.join(", "),
    }
}

/// What the section has the last step of a history move in the store, in the words of [`moved`].
fn due(op: &Op, seen: Option<&Seen>, before: &Look, mutant: Option<Mutant>) -> Option<String> {
    let texts = texts_for(mutant);
    let nothing = || Some("nothing".to_owned());
    match (op, seen) {
        (Op::Write { form, .. }, Some(seen)) => match (seen.predicted.as_deref()?, form) {
            ("written:new-pair", Form::Put(text)) => Some(format!("+1 {:?}", texts[*text])),
            ("written:its-pair", Form::Correct(_, _, text)) => {
                Some(format!("~1 {:?}", texts[*text]))
            }
            ("written:its-pair", Form::Retire(..)) => Some("-1 in gb".into()),
            _ => nothing(),
        },
        (Op::Erase(_), _) => Some("-1 in gb".into()),
        (Op::Delete, _) => {
            let gone = before.keys().filter(|key| key.starts_with("gb/")).count();
            match gone {
                0 => nothing(),
                gone => Some(vec!["-1 in gb"; gone].join(", ")),
            }
        }
        _ => nothing(),
    }
}

#[derive(Default)]
struct Tally {
    histories: u64,
    writes: u64,
    agreed: u64,
    /// By the rules a `write` exercises, what the section says of it and what the provider answered: how many last
    /// steps, and the shortest history among them.
    parted: BTreeMap<(String, String, String), (u64, String)>,
    /// By the step's rules, what was due in the store and what moved.
    effects: BTreeMap<(String, String, String), (u64, String)>,
    /// How many last steps exercised each rule.
    rules: BTreeMap<String, u64>,
}

impl Tally {
    fn note(
        into: &mut BTreeMap<(String, String, String), (u64, String)>,
        class: (String, String, String),
        history: &[Op],
    ) {
        // The shortest history of the class, and of two as short the first in the order of their words, so that a run's
        // table does not turn on which worker came first.
        let shown = history.iter().map(show).collect::<Vec<_>>().join(" ; ");
        let entry = into.entry(class).or_insert_with(|| (0, shown.clone()));
        entry.0 += 1;
        if Self::ahead(&shown, &entry.1) {
            entry.1 = shown;
        }
    }

    fn ahead(history: &str, of: &str) -> bool {
        let steps = |history: &str| history.matches(" ; ").count();
        (steps(history), history) < (steps(of), of)
    }

    fn merge(&mut self, other: Tally) {
        self.histories += other.histories;
        self.writes += other.writes;
        self.agreed += other.agreed;
        for (into, from) in [
            (&mut self.parted, other.parted),
            (&mut self.effects, other.effects),
        ] {
            for (class, (count, history)) in from {
                let entry = into.entry(class).or_insert_with(|| (0, history.clone()));
                entry.0 += count;
                if Self::ahead(&history, &entry.1) {
                    entry.1 = history;
                }
            }
        }
        for (rule, count) in other.rules {
            *self.rules.entry(rule).or_default() += count;
        }
    }
}

struct Explorer<'a, P> {
    make: &'a (dyn Fn() -> P + Sync),
    mutant: Option<Mutant>,
    ids: &'a [String; 2],
    ops: &'a [Op],
    depth: usize,
}

impl<P: Provider> Explorer<'_, P> {
    /// Runs the history from an empty store and weighs its last step. `false` where that step cannot be taken.
    fn weigh(&self, history: &[Op], tally: &mut Tally) -> bool {
        let mut world = World::new((self.make)(), self.mutant, self.ids);
        let (last, ahead) = history.split_last().expect("a history has a step");
        for op in ahead {
            world
                .apply(op)
                .expect("a step that was taken before is taken again");
        }
        let before = world.look();
        let was_lost = world.lost;
        let Some(seen) = world.apply(last) else {
            return false;
        };
        let after = world.look();
        let is_seen = !was_lost && !world.lost;
        tally.histories += 1;
        let rules = seen
            .as_ref()
            .map_or_else(|| show(last), |seen| seen.tags.join(" "));
        if let Some(seen) = &seen {
            tally.writes += 1;
            for rule in &seen.tags {
                *tally.rules.entry(rule.clone()).or_default() += 1;
            }
            match &seen.predicted {
                Some(predicted) if *predicted == seen.actual => tally.agreed += 1,
                Some(predicted) => {
                    let class = (rules.clone(), predicted.clone(), seen.actual.clone());
                    Tally::note(&mut tally.parted, class, history);
                }
                None => {
                    let class = (
                        rules.clone(),
                        "(the model names none)".into(),
                        seen.actual.clone(),
                    );
                    Tally::note(&mut tally.parted, class, history);
                }
            }
        }
        let was = moved(&before, &after);
        if is_seen
            && let Some(due) = due(last, seen.as_ref(), &before, self.mutant)
            && due != was
        {
            Tally::note(&mut tally.effects, (rules, due, was), history);
        }
        true
    }

    fn descend(&self, history: &mut Vec<Op>, tally: &mut Tally) {
        for op in self.ops {
            history.push(*op);
            if self.weigh(history, tally) && history.len() < self.depth {
                self.descend(history, tally);
            }
            history.pop();
        }
    }

    /// Every history of at most `depth` steps, each weighed once, as the last step of its own prefix.
    fn explore(&self) -> Tally {
        let total = Mutex::new(Tally::default());
        std::thread::scope(|scope| {
            for op in self.ops {
                let total = &total;
                scope.spawn(move || {
                    let mut tally = Tally::default();
                    let mut history = vec![*op];
                    if self.weigh(&history, &mut tally) && self.depth > 1 {
                        self.descend(&mut history, &mut tally);
                    }
                    total.lock().expect("no worker panicked").merge(tally);
                });
            }
        });
        total.into_inner().expect("no worker panicked")
    }
}

fn scripted() -> ScriptedProvider {
    ScriptedProvider::optional_operations().with_write()
}

/// Two `write_id`s that the mutant takes for one, and that the section takes for two.
fn ids_for(mutant: Option<Mutant>) -> [String; 2] {
    let long = |last: char| {
        let mut id = "h440-".repeat(26);
        id.truncate(127);
        id.push(last);
        id
    };
    match mutant {
        Some(Mutant::FoldsTheCase) => ["h440-id-a".into(), "h440-id-A".into()],
        Some(Mutant::TrimsTheEnd) => ["h440-id".into(), "h440-id ".into()],
        Some(Mutant::ComposesTheLetters) => ["h440-caf\u{e9}".into(), "h440-cafe\u{301}".into()],
        Some(Mutant::CutsAt(_)) => [long('a'), long('b')],
        _ => ["w1".into(), "w2".into()],
    }
}

fn histories(mutant: Option<Mutant>, depth: usize, writers: usize) -> Tally {
    let ids = ids_for(mutant);
    let ops = alphabet(writers);
    let explorer = Explorer {
        make: &scripted,
        mutant,
        ids: &ids,
        ops: &ops,
        depth,
    };
    explorer.explore()
}

fn render(title: &str, tally: &Tally) -> String {
    let mut text = String::new();
    let parted: u64 = tally.parted.values().map(|(count, _)| count).sum();
    let effects: u64 = tally.effects.values().map(|(count, _)| count).sum();
    writeln!(text, "## {title}").unwrap();
    writeln!(
        text,
        "histories {} | last steps that are a write {} | answers as the section says {} | answers that part {} | effects that part {}",
        tally.histories, tally.writes, tally.agreed, parted, effects
    )
    .unwrap();
    for (name, classes) in [
        ("answers that part", &tally.parted),
        ("effects that part", &tally.effects),
    ] {
        writeln!(text, "\n### {name}: count | rules of the last step | the section | the provider | shortest history").unwrap();
        for ((rules, due, was), (count, history)) in classes {
            writeln!(text, "{count} | {rules} | {due} | {was} | {history}").unwrap();
        }
    }
    text
}

/// The published case files, version 2's ahead of the release's, run through a shadow of the scripted provider.
fn published(mutant: Option<Mutant>) -> (Vec<(String, CaseResult)>, Vec<Seen>) {
    let mut cases = load_cases(&fixtures_version_2_dir()).expect("version 2's cases load");
    cases.extend(load_cases(&fixtures_dir()).expect("the release's cases load"));
    let mut shadow = Shadow::new(scripted(), mutant);
    let report = run(&mut shadow, &cases, "h440");
    let results = report
        .cases
        .into_iter()
        .map(|case| (case.name, case.result));
    (results.collect(), shadow.log)
}

/// The mark, in a record's name, of a run whose histories can lose the store.
fn lost() -> &'static str {
    match setting("H440_LOSE", 0) {
        1 => "-with-a-lost-store",
        _ => "",
    }
}

fn setting(name: &str, default: usize) -> usize {
    (std::env::var(name).ok())
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn keep(name: &str, text: &str) {
    println!("{text}");
    if let Ok(dir) = std::env::var("H440_OUT") {
        std::fs::write(format!("{dir}/{name}"), text).expect("the record is written");
    }
}

/// The scripted provider against the model, over every history of the depth.
#[test]
fn the_scripted_provider_against_the_model() {
    let (depth, writers) = (setting("H440_DEPTH", 2), setting("H440_WRITERS", 4));
    let tally = histories(None, depth, writers);
    let title = format!(
        "the scripted provider against the model: depth {depth}, {writers} writers, {} steps to choose from",
        alphabet(writers).len()
    );
    let mut text = render(&title, &tally);
    writeln!(text, "\n### rules that a last step exercised: count | rule").unwrap();
    for (rule, count) in &tally.rules {
        writeln!(text, "{count} | {rule}").unwrap();
    }
    keep(
        &format!(
            "model-vs-scripted-depth-{depth}-writers-{writers}{}.txt",
            lost()
        ),
        &text,
    );
}

/// The published cases by the rule of the section that each of their `write`s exercises, beside the rules that the
/// histories reach.
#[test]
fn the_published_cases_by_rule() {
    let (depth, writers) = (setting("H440_DEPTH", 2), setting("H440_WRITERS", 4));
    let (results, log) = published(None);
    let passed = results
        .iter()
        .filter(|(_, result)| *result == CaseResult::Pass)
        .count();
    let named = log.iter().filter(|seen| seen.predicted.is_some()).count();
    let mut text = format!(
        "## the published cases through the shadow of the scripted provider\ncases {} | passed {passed} | writes seen {} | writes of which the model names an answer {named}\n",
        results.len(),
        log.len()
    );
    for (name, result) in &results {
        if *result != CaseResult::Pass {
            writeln!(text, "not passed: {name}: {result:?}").unwrap();
        }
    }
    let mut parted = BTreeMap::<(String, String, String), u64>::new();
    let mut rules = BTreeMap::<String, u64>::new();
    for seen in &log {
        for rule in &seen.tags {
            *rules.entry(rule.clone()).or_default() += 1;
        }
        if let Some(predicted) = &seen.predicted
            && *predicted != seen.actual
        {
            let class = (seen.tags.join(" "), predicted.clone(), seen.actual.clone());
            *parted.entry(class).or_default() += 1;
        }
    }
    writeln!(text, "\n### writes of the cases whose answer parts from the model: count | rules | the section | the provider").unwrap();
    for ((rule, due, was), count) in &parted {
        writeln!(text, "{count} | {rule} | {due} | {was}").unwrap();
    }
    let reached = histories(None, depth, writers).rules;
    // The seat's own case files, through the same shadow.
    let own = own_cases();
    let mut shadow = Shadow::new(scripted(), None);
    let report = run(&mut shadow, &own, "h440");
    let own_passed = (report.cases.iter())
        .filter(|case| case.result == CaseResult::Pass)
        .count();
    let mut own_rules = BTreeMap::<String, u64>::new();
    for rule in shadow.log.iter().flat_map(|seen| &seen.tags) {
        *own_rules.entry(rule.clone()).or_default() += 1;
    }
    let all: BTreeSet<&String> = (reached.keys())
        .chain(rules.keys())
        .chain(own_rules.keys())
        .collect();
    writeln!(
        text,
        "\n### rule | last steps of the histories (depth {depth}, {writers} writers) | writes of the published cases | writes of the seat's {} cases ({own_passed} pass)",
        own.len()
    )
    .unwrap();
    let (mut unheld, mut still) = (0, 0);
    for rule in all {
        let count = |of: &BTreeMap<String, u64>| of.get(rule).copied().unwrap_or(0);
        let (in_histories, in_cases, in_own) = (count(&reached), count(&rules), count(&own_rules));
        let mark = match (in_cases, in_own) {
            (0, 0) => "  <- no case",
            (0, _) => "  <- no published case",
            _ => "",
        };
        unheld += u64::from(in_cases == 0 && in_histories > 0);
        still += u64::from(in_cases == 0 && in_own == 0 && in_histories > 0);
        writeln!(
            text,
            "{rule} | {in_histories} | {in_cases} | {in_own}{mark}"
        )
        .unwrap();
    }
    writeln!(
        text,
        "\nrules that the histories reach and no published case exercises: {unheld}; of these, with the seat's cases still none: {still}"
    )
    .unwrap();
    keep(
        &format!("published-cases-by-rule-depth-{depth}-writers-{writers}.txt"),
        &text,
    );
}

/// Each wrong provider against the published cases and against the histories.
#[test]
fn the_wrong_providers_against_the_published_cases() {
    let (depth, writers) = (setting("H440_MUTANT_DEPTH", 2), setting("H440_WRITERS", 4));
    let mut text = format!(
        "## each wrong provider: published cases that fail | last steps of the histories (depth {depth}) whose answer or effect parts from the section\n"
    );
    let only = std::env::var("H440_MUTANT").ok();
    for mutant in MUTANTS {
        if (only.as_ref()).is_some_and(|only| !format!("{mutant:?}").contains(only.as_str())) {
            continue;
        }
        let (results, _) = published(Some(mutant));
        let failed: Vec<String> = (results.iter())
            .filter_map(|(name, result)| match result {
                CaseResult::Fail { step, reason } => {
                    let reason: String = reason.chars().take(160).collect();
                    Some(format!("    fails {name:.90?} at step {step:?}: {reason}"))
                }
                _ => None,
            })
            .collect();
        let passed = results
            .iter()
            .filter(|(_, result)| *result == CaseResult::Pass)
            .count();
        let tally = histories(Some(mutant), depth, writers);
        let answers: u64 = tally.parted.values().map(|(count, _)| count).sum();
        let effects: u64 = tally.effects.values().map(|(count, _)| count).sum();
        let verdict = if failed.is_empty() {
            "PASSES EVERY PUBLISHED CASE"
        } else {
            "held by the published cases"
        };
        writeln!(
            text,
            "\n{mutant:?}: {verdict}: cases passed {passed} of {}, failed {} | histories {}: answers that part {answers}, effects that part {effects}",
            results.len(),
            failed.len(),
            tally.histories
        )
        .unwrap();
        for line in failed.iter().take(4) {
            writeln!(text, "{line}").unwrap();
        }
        // The whole table of the mutant's histories, in a file of its own.
        if let Ok(dir) = std::env::var("H440_OUT") {
            let name = format!("{mutant:?}").replace(['(', ')'], "-");
            let whole = render(
                &format!("{mutant:?} against the model: depth {depth}"),
                &tally,
            );
            let path = format!("{dir}/wrong-provider-{name}-depth-{depth}{}.txt", lost());
            std::fs::write(path, whole).expect("the record is written");
        }
        for ((rules, due, was), (count, history)) in tally.effects.iter().take(3) {
            writeln!(
                text,
                "    effect: {count} | {rules} | due {due} | moved {was} | {history}"
            )
            .unwrap();
        }
        for ((rules, due, was), (count, history)) in tally.parted.iter().take(3) {
            writeln!(
                text,
                "    answer: {count} | {rules} | section {due} | provider {was} | {history}"
            )
            .unwrap();
        }
    }
    let only = only.map_or_else(String::new, |only| format!("-{only}-alone"));
    keep(
        &format!("wrong-providers-depth-{depth}{}{only}.txt", lost()),
        &text,
    );
}

/// Three cases that would hold the section's sentences on an erase, as the suite's own loader judges them: a `put` sent
/// again behind an erase of its record, a `correct` sent again behind an erase of the record it corrected, and a `retire`
/// sent again behind an erase of the record it retired. The run reports what the loader says of each.
#[test]
fn the_loader_takes_no_case_of_the_erase_rule() {
    let bind = serde_json::json!({"bind": {"gateway": "g", "workspace": "a", "principal": "bob", "host_session": "s", "versions": [2], "sources": ["memory"], "operations": ["find", "read", "write"], "expect": {"bound": {}}}});
    let seeded = serde_json::json!({"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "delta echo", "rationale": "the text ahead of the write", "writer": "assistant", "lineage": "eidnara_memory"}});
    let write = |form: serde_json::Value| serde_json::json!({"write": {"gateway": "g", "source": "memory", "write_id": "a-first-lamp", "deadline_ms": 5000, "form": form, "name": "sent", "expect": {"written": {"memory": if form.get("put").is_some() { "new" } else { "kept" }}}}});
    let content = serde_json::json!({"category": "DECISION", "summary": "delta foxtrot", "rationale": "the text of the write"});
    let forms = [
        (
            "put",
            serde_json::json!({"put": {"content": content}}),
            "new",
            serde_json::json!({"refused": "write_id_reused"}),
        ),
        (
            "correct",
            serde_json::json!({"correct": {"key": {"latest": "kept"}, "content": content}}),
            "kept",
            serde_json::json!({"refused": "write_id_reused"}),
        ),
        (
            "retire",
            serde_json::json!({"retire": {"key": {"latest": "kept"}}}),
            "kept",
            serde_json::json!({"written": {"memory": "kept"}}),
        ),
    ];
    let mut text = String::from(
        "## what the loader says of a case that sends a write again behind an erase of its record\n",
    );
    for (form, sent, erased, expect) in forms {
        let steps = serde_json::json!([
            {"workspace": {"name": "a"}},
            seeded,
            bind,
            write(sent),
            {"close": {"gateway": "g"}},
            {"erase": {"memory": erased}},
            bind,
            {"write": {"gateway": "g", "again": "sent", "expect": expect}},
        ]);
        let case = serde_json::json!({"name": format!("h440: a {form} sent again behind an erase of its record"), "steps": steps});
        let case: portable_conformance::Case =
            serde_json::from_value(case).expect("the case decodes");
        let report = run(&mut scripted(), &[case], "h440");
        writeln!(text, "{form}: {:?}", report.cases[0].result).unwrap();
    }
    keep("loader-on-the-erase-rule.txt", &text);
}

/// The seat's own case files: four that the loader of the default branch takes as they stand, and three behind an erase
/// or a delete that the loader takes with the prototype of this branch alone.
fn own_cases() -> Vec<portable_conformance::Case> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../outside/h440");
    let mut cases = load_cases(&root.join("cases")).expect("the seat's cases load");
    match load_cases(&root.join("cases-behind-an-erase")) {
        Ok(behind) => cases.extend(behind),
        Err(refused) => println!("the loader refuses the cases behind an erase: {refused:?}"),
    }
    cases
}

/// Each of the seat's case files on the scripted provider and on each wrong provider.
#[test]
fn the_new_cases_against_the_wrong_providers() {
    let cases = own_cases();
    let on = |mutant: Option<Mutant>| {
        let mut shadow = Shadow::new(scripted(), mutant);
        let report = run(&mut shadow, &cases, "h440");
        let parted = (shadow.log.iter())
            .filter(|seen| {
                seen.predicted
                    .as_ref()
                    .is_some_and(|predicted| *predicted != seen.actual)
            })
            .count();
        (report.cases, parted)
    };
    let mut text = format!("## the seat's {} case files\n", cases.len());
    let (plain, parted) = on(None);
    writeln!(
        text,
        "\non the scripted provider (writes whose answer parts from the model: {parted}):"
    )
    .unwrap();
    for case in &plain {
        let name: String = case.name.chars().take(70).collect();
        writeln!(text, "    {:?} | {name}", case.result).unwrap();
    }
    for mutant in MUTANTS {
        let (results, _) = on(Some(mutant));
        let failed: Vec<String> = (results.iter())
            .filter_map(|case| match &case.result {
                CaseResult::Fail { step, reason } => {
                    let name: String = case.name.chars().take(60).collect();
                    let reason: String = reason.chars().take(150).collect();
                    Some(format!("    fails {name:?} at step {step:?}: {reason}"))
                }
                _ => None,
            })
            .collect();
        writeln!(
            text,
            "\n{mutant:?}: fails {} of the {} new cases",
            failed.len(),
            cases.len()
        )
        .unwrap();
        for line in failed {
            writeln!(text, "{line}").unwrap();
        }
    }
    keep("new-cases-against-the-wrong-providers.txt", &text);
}

/// The seat's case files through a program on the scripted provider, as the tree's own test runs version 2's: `env` in
/// the client's place hands every line on, so each request and each answer crosses the contract's line form twice. Each
/// case has the result of the run at the interface: a `write_id` of 128 bytes, one with a space at its end and one with an
/// accent in two code points reach the provider as the case writes them.
#[cfg(unix)]
#[test]
fn the_new_cases_give_the_same_results_through_a_program() {
    let cases = own_cases();
    let direct = run(&mut scripted(), &cases, "h440");
    let scratch = std::env::temp_dir().join(format!("h440-through-{}", std::process::id()));
    std::fs::create_dir(&scratch).expect("a scratch directory of the seat's own");
    let program = vec!["env".into()];
    let mut provider =
        portable_conformance::ThroughProgram::new(scripted(), program, Vec::new(), scratch.clone());
    let through = run(&mut provider, &cases, "h440");
    let ended = provider.into_inner().map(drop);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let differ = portable_conformance::comparison(&direct, &through);
    let passed = |report: &portable_conformance::Report| {
        (report.cases.iter())
            .filter(|case| case.result == CaseResult::Pass)
            .count()
    };
    let text = format!(
        "## the seat's {} case files through a program (`env`) on the scripted provider\nat the interface: {} pass | through the program: {} pass | cases whose results differ: {differ:?} | each program ended: {}\n",
        cases.len(),
        passed(&direct),
        passed(&through),
        ended.is_ok()
    );
    keep("new-cases-through-a-program.txt", &text);
    assert_eq!(differ, Vec::<String>::new());
    assert_eq!(passed(&through), cases.len());
}

/// With the prototype, what the loader and the scripted provider say of three cases behind an erase of a text that a `put`
/// wrote: the `put` sent again that expects `written`, another text under its `write_id` that expects `written`, and the
/// same text under a new `write_id`, which is a first write and stores the text anew.
#[test]
fn behind_an_erase_the_loader_takes_written_under_a_new_write_id_alone() {
    let bind = serde_json::json!({"bind": {"gateway": "g", "workspace": "a", "principal": "bob", "host_session": "s", "versions": [2], "sources": ["memory"], "operations": ["find", "read", "write"], "expect": {"bound": {}}}});
    let put = |write_id: &str, rationale: &str, expect: serde_json::Value| serde_json::json!({"write": {"gateway": "g", "source": "memory", "write_id": write_id, "deadline_ms": 5000, "form": {"put": {"content": {"category": "DECISION", "summary": "delta echo", "rationale": rationale}}}, "expect": expect}});
    let written = |memory: &str| serde_json::json!({"written": {"memory": memory}});
    let mut first = put("a-first-lamp", "the first text", written("new"));
    first["write"]["name"] = "sent".into();
    let behind = [
        (
            "the put sent again, expected written",
            serde_json::json!({"write": {"gateway": "g", "again": "sent", "expect": written("new")}}),
        ),
        (
            "another text under its write_id, expected written",
            put("a-first-lamp", "another text", written("other")),
        ),
        (
            "the same text under a new write_id, expected written",
            put("a-second-lamp", "the first text", written("anew")),
        ),
    ];
    let mut text = String::from(
        "## behind an erase of the text that a put wrote, what the loader and the scripted provider say\n",
    );
    for (name, step) in behind {
        let steps = serde_json::json!([
            {"workspace": {"name": "a"}},
            bind,
            first,
            {"close": {"gateway": "g"}},
            {"erase": {"memory": "new"}},
            bind,
            step,
        ]);
        let case = serde_json::json!({"name": name, "steps": steps});
        let case: portable_conformance::Case =
            serde_json::from_value(case).expect("the case decodes");
        let report = run(&mut scripted(), &[case], "h440");
        writeln!(text, "{name}: {:?}", report.cases[0].result).unwrap();
    }
    keep("loader-behind-an-erase.txt", &text);
}

// ---------------------------------------------------------------------------------------------------------------------
// The histories as case files: each history written in the case grammar with the model's answers as its expectations,
// then loaded and run by the suite itself on the scripted provider. A history that the loader refuses is one that the
// grammar cannot state, or one of which the loader and the model say different things.

/// The writers of a history that is written as a case: the loader takes four gateways bound at once.
const CASE_WRITERS: usize = 4;

/// The history as a case file, or `None` where a step of it cannot be taken or the model names no answer.
fn as_case(history: &[Op], writers: usize, of: Option<Mutant>) -> Option<serde_json::Value> {
    use serde_json::json;
    // The `write_id`s and the texts that the wrong provider `of` takes for one; the model takes them for two.
    let ids = ids_for(of);
    let mut world = World::new(scripted(), None, &ids);
    let bind = |writer: usize| {
        let (gateway, workspace, principal, session) = WRITERS[writer];
        let operations: &[&str] = match gateway == READER {
            true => &["find", "read"],
            false => &["find", "read", "write"],
        };
        json!({"bind": {"gateway": gateway, "workspace": workspace, "principal": principal, "host_session": session, "versions": [2], "sources": ["memory"], "operations": operations, "expect": {"bound": {}}}})
    };
    let mut steps = vec![
        json!({"workspace": {"name": "a"}}),
        json!({"workspace": {"name": "b"}}),
        json!({"put": {"memory": "S", "workspace": "a", "category": "DECISION", "summary": "delta sierra", "rationale": "the memory that a statement put", "writer": "assistant", "lineage": "eidnara_memory"}}),
    ];
    steps.extend((0..writers).map(bind));
    // The case's name of each key, and of each first write that took effect its own name and its memory's.
    let mut names = HashMap::from([(world.seeded.0.clone(), "S".to_owned())]);
    let mut firsts = HashMap::<Identity, (String, String)>::new();
    for (number, op) in history.iter().enumerate() {
        let named = |world: &World<ScriptedProvider>, target: &Target| match target {
            Target::Seeded => Some("S".to_owned()),
            Target::Put => world.put.as_ref().map(|(key, _)| names[key].clone()),
        };
        match op {
            Op::Write { writer, id, form } => {
                let (gateway, workspace, principal, _) = WRITERS[*writer];
                let identity = Identity {
                    owner: format!("workspace:{workspace}"),
                    principal: principal.into(),
                    write_id: ids[*id].clone(),
                };
                let sent = world.form(form);
                let receipt = world.shadow.receipts.get(&identity);
                let is_again = receipt.is_some_and(|receipt| receipt.form == sent);
                let key = |target: &Target, at: &At| match (named(&world, target), at) {
                    (None, _) => json!("unwritten"),
                    (Some(name), At::Latest) => json!({"latest": name}),
                    (Some(name), At::First) => json!({"first": name}),
                };
                let content = |text: &usize| json!({"category": "DECISION", "summary": texts_for(of)[*text], "rationale": "a history's text"});
                let (line, target) = match form {
                    Form::Put(text) => (json!({"put": {"content": content(text)}}), None),
                    Form::Correct(target, at, text) => (
                        json!({"correct": {"key": key(target, at), "content": content(text)}}),
                        named(&world, target),
                    ),
                    Form::Retire(target, at) => (
                        json!({"retire": {"key": key(target, at)}}),
                        named(&world, target),
                    ),
                };
                let seen = world.apply(op)??;
                let predicted = seen.predicted?;
                let expect = match predicted.as_str() {
                    "written:new-pair" => {
                        let name = format!("m{number}");
                        let key = world.shadow.receipts.get(&identity)?.pair.0.clone();
                        names.insert(key, name.clone());
                        firsts.insert(identity.clone(), (format!("w{number}"), name.clone()));
                        json!({"written": {"memory": name}})
                    }
                    "written:its-pair" => {
                        firsts.insert(identity.clone(), (format!("w{number}"), target.clone()?));
                        json!({"written": {"memory": target?}})
                    }
                    "written:first-pair" => {
                        json!({"written": {"memory": firsts.get(&identity)?.1}})
                    }
                    "changed" => json!({"changed": {"memory": target?}}),
                    "missing" => json!({"missing": {}}),
                    "denied" => json!("denied"),
                    "unavailable" => json!("unavailable"),
                    "write_id_reused" => json!({"refused": "write_id_reused"}),
                    _ => return None,
                };
                steps.push(match is_again {
                    true => json!({"write": {"gateway": gateway, "again": firsts.get(&identity)?.0, "expect": expect}}),
                    false => {
                        let mut call = json!({"write": {"gateway": gateway, "source": "memory", "write_id": ids[*id], "deadline_ms": 5000, "form": line, "expect": expect}});
                        if predicted.starts_with("written:") {
                            call["write"]["name"] = json!(format!("w{number}"));
                        }
                        call
                    }
                });
            }
            Op::Erase(target) => {
                let name = named(&world, target);
                world.apply(op)?;
                steps.push(json!({"erase": {"memory": name?}}));
            }
            Op::Delete => {
                world.apply(op)?;
                steps.push(json!({"delete": {"workspace": "a"}}));
            }
            Op::Lose => {
                world.apply(op)?;
                steps.push(json!({"store": "unavailable"}));
            }
            Op::Restart => {
                world.apply(op)?;
                let closes =
                    (0..writers).map(|writer| json!({"close": {"gateway": WRITERS[writer].0}}));
                steps.extend(closes);
                steps.push(json!({"store": "restarted"}));
                steps.extend((0..writers).map(bind));
            }
        }
    }
    // A case that ends at a lost store ends there: no Find shows what stands.
    if world.lost {
        let name = history.iter().map(show).collect::<Vec<_>>().join(" ; ");
        return Some(json!({"name": name, "steps": steps}));
    }
    let look = world.look();
    let live = look.keys().filter_map(|key| key.strip_prefix("gb/"));
    let live: Vec<&String> = live.filter_map(|key| names.get(key)).collect();
    let mut expect = json!({"count": live.len(), "sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}]});
    if !live.is_empty() {
        expect["includes"] = json!(live);
    }
    steps.push(json!({"find": {"gateway": "gb", "query": "delta", "sources": ["memory"], "limit": 20, "deadline_ms": 1000, "expect": expect}}));
    let name = history.iter().map(show).collect::<Vec<_>>().join(" ; ");
    Some(json!({"name": name, "steps": steps}))
}

/// What the suite says of a case, without the names and the numbers that differ from history to history.
fn class_of(result: &CaseResult) -> String {
    let plain = |reason: &str| {
        let mut text = String::new();
        let (mut quoted, mut digits) = (false, false);
        for letter in reason.chars() {
            match letter {
                '"' => {
                    quoted = !quoted;
                    text.push(if quoted { '_' } else { ' ' });
                }
                _ if quoted => {}
                '0'..='9' if !digits => text.push('#'),
                '0'..='9' => {}
                other => text.push(other),
            }
            digits = letter.is_ascii_digit();
        }
        text.chars().take(230).collect::<String>()
    };
    match result {
        CaseResult::Pass => "passes".into(),
        CaseResult::Fail { step: None, reason } => {
            format!("the loader refuses it: {}", plain(reason))
        }
        CaseResult::Fail {
            step: Some(_),
            reason,
        } => format!("the run fails: {}", plain(reason)),
        CaseResult::NotServed { .. } => "is not served".into(),
    }
}

/// Every history of exactly `H440_CASE_DEPTH` steps over four writers, written as a case with the model's answers and
/// run by the suite on the scripted provider.
#[test]
fn the_histories_as_cases_through_the_loader() {
    let depth = setting("H440_CASE_DEPTH", 2);
    let writers = setting("H440_CASE_WRITERS", CASE_WRITERS).min(CASE_WRITERS);
    let ops = alphabet(writers);
    let total = Mutex::new((0u64, BTreeMap::<String, (u64, String)>::new()));
    fn leaves(
        ops: &[Op],
        writers: usize,
        depth: usize,
        history: &mut Vec<Op>,
        into: &mut (u64, BTreeMap<String, (u64, String)>),
    ) {
        if history.len() == depth {
            let Some(case) = as_case(history, writers, None) else {
                return;
            };
            let name = case["name"].as_str().unwrap_or_default().to_owned();
            let class = match serde_json::from_value::<portable_conformance::Case>(case) {
                Ok(case) => class_of(&run(&mut scripted(), &[case], "h440").cases[0].result),
                Err(error) => format!("the case does not decode: {error}"),
            };
            into.0 += 1;
            let entry = into.1.entry(class).or_insert_with(|| (0, name.clone()));
            entry.0 += 1;
            if name < entry.1 {
                entry.1 = name;
            }
            return;
        }
        for op in ops {
            history.push(*op);
            leaves(ops, writers, depth, history, into);
            history.pop();
        }
    }
    std::thread::scope(|scope| {
        for first in &ops {
            let (ops, total) = (&ops, &total);
            scope.spawn(move || {
                let mut own = (0, BTreeMap::new());
                leaves(ops, writers, depth, &mut vec![*first], &mut own);
                let mut total = total.lock().expect("no worker panicked");
                total.0 += own.0;
                for (class, (count, name)) in own.1 {
                    let entry = total.1.entry(class).or_insert_with(|| (0, name.clone()));
                    entry.0 += count;
                    if name < entry.1 {
                        entry.1 = name;
                    }
                }
            });
        }
    });
    let (cases, classes) = total.into_inner().expect("no worker panicked");
    let mut text = format!(
        "## the histories of {depth} steps over {writers} writers as case files, with the model's answers, on the scripted provider\ncases {cases}\n\n### count | what the suite says | a history of the class\n"
    );
    for (class, (count, name)) in &classes {
        writeln!(text, "{count} | {class} | {name}").unwrap();
    }
    keep(
        &format!(
            "histories-as-cases-depth-{depth}-writers-{writers}{}.txt",
            lost()
        ),
        &text,
    );
}

/// The same generated cases against each wrong provider: how many of the cases of `H440_CASE_DEPTH` steps the suite
/// fails on it, and the first of them. The cases carry the two `write_id`s and the two texts that the wrong provider takes
/// for one. A wrong provider that needs a step the histories do not hold (a lost store, a malformed line, another
/// gateway's handle, a `refer`) fails none.
#[test]
fn the_histories_as_cases_against_the_wrong_providers() {
    let depth = setting("H440_CASE_DEPTH", 2);
    let writers = setting("H440_CASE_WRITERS", CASE_WRITERS).min(CASE_WRITERS);
    let ops = alphabet(writers);
    fn leaves(
        ops: &[Op],
        writers: usize,
        depth: usize,
        mutant: Mutant,
        history: &mut Vec<Op>,
        into: &mut (u64, u64, Option<(String, String)>),
    ) {
        if history.len() < depth {
            for op in ops {
                history.push(*op);
                leaves(ops, writers, depth, mutant, history, into);
                history.pop();
            }
            return;
        }
        let Some(case) = as_case(history, writers, Some(mutant)) else {
            return;
        };
        let name = case["name"].as_str().unwrap_or_default().to_owned();
        let Ok(case) = serde_json::from_value::<portable_conformance::Case>(case) else {
            return;
        };
        let mut wrong = Shadow::new(scripted(), Some(mutant));
        let result = run(&mut wrong, &[case], "h440").cases.remove(0).result;
        // A case that the loader refuses fails on every provider, and is none of the wrong provider's.
        if matches!(result, CaseResult::Fail { step: None, .. }) {
            return;
        }
        into.0 += 1;
        if result != CaseResult::Pass {
            into.1 += 1;
            if into.2.as_ref().is_none_or(|(first, _)| name < *first) {
                into.2 = Some((name, class_of(&result)));
            }
        }
    }
    let mut text = format!(
        "## each wrong provider against the histories of {depth} steps over {writers} writers as case files\n\n### wrong provider | cases that the loader takes | cases that the suite fails on it | the first of them, and what the suite says\n"
    );
    let only = std::env::var("H440_MUTANT").ok();
    for mutant in MUTANTS {
        if (only.as_ref()).is_some_and(|only| !format!("{mutant:?}").contains(only.as_str())) {
            continue;
        }
        let total = Mutex::new((0u64, 0u64, None::<(String, String)>));
        std::thread::scope(|scope| {
            for first in &ops {
                let (ops, total) = (&ops, &total);
                scope.spawn(move || {
                    let mut own = (0, 0, None);
                    leaves(ops, writers, depth, mutant, &mut vec![*first], &mut own);
                    let mut total = total.lock().expect("no worker panicked");
                    total.0 += own.0;
                    total.1 += own.1;
                    if let Some((name, class)) = own.2
                        && total.2.as_ref().is_none_or(|(first, _)| name < *first)
                    {
                        total.2 = Some((name, class));
                    }
                });
            }
        });
        let (cases, failed, first) = total.into_inner().expect("no worker panicked");
        let first = first.map_or_else(
            || "none".to_owned(),
            |(name, class)| format!("{name} | {class}"),
        );
        writeln!(text, "{mutant:?} | {cases} | {failed} | {first}").unwrap();
    }
    let only = only.map_or_else(String::new, |only| format!("-{only}-alone"));
    keep(
        &format!(
            "histories-as-cases-against-the-wrong-providers-depth-{depth}-writers-{writers}{}{only}.txt",
            lost()
        ),
        &text,
    );
}
