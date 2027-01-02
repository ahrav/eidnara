//! The erase of one record's text: which rows make the record, and what of it stands outside them behind the commit;
//! and the same for every record of a project.
//!
//! `docs/host-wire-protocol.md` states the two operations, their refusals and their answers in Sections 7.16 and 7.17.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use context_core::redaction::redact_durable_text;
use kernel::applicability::EvalBudget;
use kernel::source_identity::identity_digest;
use kernel::{
    CommitIntent, CommitReadIncarnation, ConsumerTipSnapshot, Envelope, KernelError, KernelStore,
    OPERATOR_REDACTION_PLACEHOLDER, ObjectRow, ObjectState, RemediationTarget, StoredDecision,
    SupersessionPredecessor, SupersessionPredecessors, is_forgotten_address,
};
use memory_store::erase_cut::{OwedCut, Until};
use memory_store::erased_words::{ErasedWords, sealed};
use memory_store::memory_capture::OperatorAct;
use memory_store::{MemoryStore, MemoryStoreError, marked_root};
use serde_json::{Value, json};
use storage::StoreError;

use super::commit::{DEFAULT_DEADLINE, caller_target, names_bound_project, scoped_object_state};
use super::project::{ProjectBinding, ScopeFilter};
use super::wait_write_gate;
use crate::attestation_verifier::attest::Identity;
use crate::claim_sources::{CLAIM_CONSUMER, PUBLISHED_OBJECTS, published_ids};
use crate::harness_sources::{retire_descriptors, retire_uncited_evidence};
use crate::memory_capture::{
    CommitGate, DeletedSessions, STATEMENT_DOMAIN_ID, approving_statement,
};
use crate::request_budget::SharedBudget;
use crate::search_replacement::selection::residue::built_from;
use crate::source_capture;

pub(crate) const PRODUCER: &str = "eidnara-daemon/kernel-erase";
/// The kind of the step that retires a record's claims ([`retire_claims`]), which leads its operation key.
pub(crate) const CLAIMS: &str = "claims";
/// How long each read behind the commit waits for a reader, also where the request's deadline has passed: the commit
/// stands, and its answer needs them. The repeated looks of [`await_consumer`] have the end of its wait instead.
pub(super) const READ_WAIT: Duration = Duration::from_secs(5);
/// How long the first try at the Memory Store's log waits: no longer than lets a thread that was held up try at all.
const LOG_TRY: Duration = Duration::from_millis(100);
/// The length of a store's file up to which the call of an erase writes its pages anew. Each other request of the store waits
/// for the whole of that.
const REWRITTEN_IN_A_CALL: u64 = 256 << 20;
/// How long no request has to have been under way ahead of the rewrite of a longer file.
const QUIET: Duration = Duration::from_secs(60);
/// How long the store's writer is free behind a batch: another commit that waits asks for it once a millisecond.
const WRITER_TURN: Duration = Duration::from_millis(3);
/// The objects that one commit of a project's retirement retires at most, since a consumer takes a commit whole, and
/// about as many as one of the overwrite writes. The commit of one record holds everything published from it, and no
/// capture past this number.
const COMMIT_OBJECTS: usize = 256;
/// The decisions of a project whose claims one commit retires.
const CLAIMED_DECISIONS: usize = COMMIT_OBJECTS / PUBLISHED_OBJECTS;

/// The decisions whose chain starts at one first id, as `kernel.chain` walks it.
#[derive(Default)]
struct Record {
    /// Oldest first; each passed the bound project's scope test.
    revisions: Vec<ObjectRow>,
    /// The other decisions under the record's own scope that hold a revision's text: the statement records on whose
    /// approval one was admitted, and the verifier's attestations of one. A statement record under another scope that the
    /// route reads, as the workspace's behind a principal's memory, is none: another record may rest on it.
    copies: Vec<ObjectRow>,
    /// The first ids of the records merged or folded into this one, and of the one it was merged or folded into.
    joined: BTreeSet<String>,
}

/// The decision a caller may name in an erase. A statement record is refused as a row of the daemon's own domains is:
/// it goes with the memory of its own scope that it approves.
fn target(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    object_id: &str,
) -> Result<ObjectState, KernelError> {
    let state = caller_target(envelope, filter, object_id)?;
    if state.object.domain_id == STATEMENT_DOMAIN_ID {
        return Err(KernelError::InvalidInput);
    }
    if state.object.object_kind != "decision" {
        return Err(KernelError::NotFound);
    }
    Ok(state)
}

/// Refuses an `object_id` that no erase may name, ahead of the receipt's look-up. One that names no decision of the
/// project passes: the commit answers it, or the receipt does.
pub(super) fn refuse_target(
    store: &KernelStore,
    project: &ProjectBinding,
    object_id: &str,
    deadline: Instant,
) -> Result<(), KernelError> {
    let named = store.preview(deadline, |preview| {
        target(preview, &mut ScopeFilter::new(project), object_id)
    });
    match named {
        Ok(_) | Err(KernelError::NotFound) => Ok(()),
        Err(error) => Err(error),
    }
}

/// The texts of the stored decision `object_id`, `None` behind an erase: its summary and its rationale. Of a captured message
/// the rationale is a record, of which the user's words count, and the line ahead of them only together with them, since
/// other messages have it too. Where the scanner of today masks a part of a text, so was the line that a session was shown,
/// and the part itself is answered [`sealed`].
fn stored_texts(
    envelope: &Envelope<'_>,
    object_id: &str,
) -> Result<Option<Vec<String>>, KernelError> {
    let stored = envelope.decision_content(object_id)?.stored_payload;
    let stored = StoredDecision::decode(&stored).map_err(|_| KernelError::Fault)?;
    if stored.summary == OPERATOR_REDACTION_PLACEHOLDER && stored.rationale.is_empty() {
        return Ok(None);
    }
    let record: Value = serde_json::from_str(&stored.rationale).unwrap_or_default();
    let of = |member: &Value| member.as_str().map(str::to_owned);
    let mut texts = match portable_gateway::said(&stored.rationale) {
        Some(said) => vec![said, of(&record["quote"]).unwrap_or_default()],
        None => {
            let members = record
                .as_object()
                .into_iter()
                .flat_map(|record| record.values());
            let whole = stored.rationale.into_owned();
            members.filter_map(of).chain([whole]).collect()
        }
    };
    texts.extend((stored.summary != OPERATOR_REDACTION_PLACEHOLDER).then(|| stored.summary.into()));
    let masked = texts.iter().map(|text| redact_durable_text(text).text);
    let masked: Vec<_> = masked.filter(|masked| !texts.contains(masked)).collect();
    let texts = texts.iter().map(|text| sealed(text)).collect();
    Ok(Some([texts, masked].concat()))
}

/// Whom the rows under the scope `scope_id` of the project are served to, by the terms of the scope: the root of the sessions,
/// as the Memory Store keeps it, and their capture queues. They are the project's, or those of each person that the rows are
/// kept for.
fn readers(
    envelope: &Envelope<'_>,
    project: &ProjectBinding,
    scope_id: Option<&str>,
) -> Result<Vec<(String, String)>, KernelError> {
    let terms = scope_id.map(|id| envelope.scope_terms(id)).transpose()?;
    let terms = terms.flatten().unwrap_or_default();
    let (root, digest) = (project.root(), project.digest());
    let text = |root: &Path| root.to_string_lossy().into_owned();
    let Some(term) = terms.iter().find(|term| term.dimension == "entity") else {
        return Ok(vec![(text(root), digest.to_owned())]);
    };
    let persons = (term.exact_value.iter()).chain(term.set_values.iter().flatten());
    let of = |person: &String| {
        (
            text(&marked_root(root, person)),
            format!("{digest}:{person}"),
        )
    };
    let readers = Vec::from_iter(persons.map(of));
    // A term that names nobody tells no reader.
    let names = !readers.is_empty();
    names.then_some(readers).ok_or(KernelError::InvalidInput)
}

/// What the erase of the decisions `ids` will owe, without those whose text was overwritten.
fn owed_of(
    envelope: &Envelope<'_>,
    project: &ProjectBinding,
    ids: &BTreeSet<&str>,
) -> Result<Vec<OwedCut>, KernelError> {
    let mut owed = Vec::new();
    for object_id in ids {
        let Some(state) = envelope.object_state(object_id)? else {
            continue;
        };
        let is_live = state.object.invalidated_commit_seq.is_none();
        // A live one can have the marker for its own text. Its row tells that this build erased it.
        let none = || is_live.then(Vec::new);
        let Some(texts) = stored_texts(envelope, object_id)?.or_else(none) else {
            continue;
        };
        let readers = readers(envelope, project, state.scope_id.as_deref())?;
        owed.extend(readers.into_iter().map(|(root, queue)| OwedCut {
            root,
            queue,
            record: (*object_id).to_owned(),
            texts: json!(texts).to_string(),
        }));
    }
    Ok(owed)
}

/// The ids of those of `rows` that hold a memory's words.
fn memories(rows: &[ObjectRow]) -> BTreeSet<&str> {
    let of_memories = |row: &&ObjectRow| !super::is_daemon_record_domain(&row.domain_id);
    let rows = rows.iter().filter(of_memories);
    rows.map(|row| &*row.object_id).collect()
}

fn ids_of(rows: Vec<ObjectRow>) -> Vec<String> {
    rows.into_iter().map(|row| row.object_id).collect()
}

/// What the erases of a daemon wait for each other by.
#[derive(Default)]
pub(crate) struct EraseGates {
    /// From ahead of the read of what an erase will owe until its commit has ended. So nobody takes what another one stored
    /// for a commit that is still to come, and nobody stores again what was paid.
    begun: Mutex<()>,
    /// While what is owed is paid. It holds why the pages of a store were not written anew the last time, which is told once.
    paid: Mutex<String>,
    /// The requests under way, and when the last one ended.
    requests: Mutex<(usize, Option<Instant>)>,
}

impl EraseGates {
    /// Called as a request comes in, which holds the answer until its own.
    pub(crate) fn request(&self) -> UnderWay<'_> {
        self.requests().0 += 1;
        UnderWay(self)
    }

    fn requests(&self) -> MutexGuard<'_, (usize, Option<Instant>)> {
        self.requests.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The length of a store's file up to which its pages are written anew now: of any length where no request has been under
    /// way for [`QUIET`], since each one would wait for the whole of it.
    pub(crate) fn rewritten_now(&self) -> u64 {
        let (under_way, ended) = *self.requests();
        let is_quiet = under_way == 0 && ended.is_none_or(|ended| ended.elapsed() >= QUIET);
        if is_quiet {
            u64::MAX
        } else {
            REWRITTEN_IN_A_CALL
        }
    }
}

/// A request of the daemon, until it is dropped.
pub(crate) struct UnderWay<'a>(&'a EraseGates);

impl Drop for UnderWay<'_> {
    fn drop(&mut self) {
        let mut requests = self.0.requests();
        *requests = (requests.0 - 1, Some(Instant::now()));
    }
}

/// An erase from ahead of its commit until that has ended, with what it will owe. No message of the queues is published
/// meanwhile: one that holds the record's words would bring them back behind the commit.
pub(super) struct Begun<'a> {
    owed: Vec<OwedCut>,
    gate: MutexGuard<'a, DeletedSessions>,
    _begun: MutexGuard<'a, ()>,
}

impl<'a> Begun<'a> {
    /// Stores ahead of the commit that erases `object_id` what it will owe the sessions that were served the record: the
    /// texts of its revisions cut out of what is stored of them. Where an earlier run overwrote a text, what that run still
    /// owes stands.
    pub(super) fn new(
        store: &KernelStore,
        waiting: &'a WaitingMessages,
        project: &ProjectBinding,
        object_id: &str,
        budget: &SharedBudget,
    ) -> Result<Self, KernelError> {
        let rows = |preview: &Envelope<'_>| {
            match Record::read(preview, &mut ScopeFilter::new(project), object_id) {
                // The commit answers it.
                Err(KernelError::NotFound) => Ok(Vec::new()),
                record => record.map(|it| [it.revisions, it.copies].concat()),
            }
        };
        Self::of(store, waiting, project, budget, rows).map(|(begun, _)| begun)
    }

    /// The same for the `rows` that a commit will overwrite, with the ids of them all. A row of the daemon's own domains, as
    /// a list of files, holds no memory's words.
    fn of(
        store: &KernelStore,
        waiting: &'a WaitingMessages,
        project: &ProjectBinding,
        budget: &SharedBudget,
        rows: impl FnOnce(&Envelope<'_>) -> Result<Vec<ObjectRow>, KernelError>,
    ) -> Result<(Self, Vec<String>), KernelError> {
        let memory = waiting.store.as_ref().ok_or(KernelError::Busy)?;
        let is_over = || budget.is_exhausted();
        let begun = hold(&waiting.erases.begun, &is_over).ok_or(KernelError::Deadline)?;
        let (_, (owed, ids)) = store.preview(budget.deadline(), |preview| {
            let rows = rows(preview)?;
            Ok((owed_of(preview, project, &memories(&rows))?, ids_of(rows)))
        })?;
        // Ahead of what is stored: nobody would take that back behind a wait that failed.
        let gate = waiting.hold_gate(&is_over).ok_or(KernelError::Deadline)?;
        memory.owe_cuts(&owed, budget.deadline()).map_err(|error| {
            reportln!("daemon: an erase could not be begun in the Memory Store: {error}");
            KernelError::Busy
        })?;
        let begun = Self {
            owed,
            gate,
            _begun: begun,
        };
        Ok((begun, ids))
    }

    /// The decisions whose texts are stored.
    pub(super) fn ids(&self) -> BTreeSet<String> {
        self.owed.iter().map(|owed| owed.record.clone()).collect()
    }

    /// Abandons the waiting messages that would bring the record back, behind the commit that `is_applied`, or takes back what
    /// was stored ahead of one that failed.
    pub(super) fn end(self, store: &KernelStore, waiting: &WaitingMessages, is_applied: bool) {
        let Some(memory) = &waiting.store else {
            return;
        };
        if is_applied {
            let until: Until = (Instant::now() + LOG_TRY, &|| false);
            for owed in &self.owed {
                // What fails here is paid with the rest.
                let _ =
                    waiting.abandon_holders(memory, &self.gate, (&owed.queue, &owed.texts), until);
            }
            return;
        }
        let deadline = Instant::now() + READ_WAIT;
        let stands = erased_of(store, self.owed).map(|(_, stands)| stands);
        if stands.is_ok_and(|owed| {
            !owed.is_empty() && memory.settle_cuts(&owed, false, deadline).is_ok()
        }) {
            let _ = memory.truncate_log(Some(Instant::now() + LOG_TRY));
        }
    }
}

/// Waits for `gate`, until `is_over` ends the wait.
fn hold<'a, T>(gate: &'a Mutex<T>, is_over: &dyn Fn() -> bool) -> Option<MutexGuard<'a, T>> {
    wait_write_gate(is_over, || match gate.try_lock() {
        Ok(guard) => Some(guard),
        Err(TryLockError::Poisoned(error)) => Some(error.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    })
}

/// Those of `owed` whose decision was overwritten, and the others.
fn erased_of(
    store: &KernelStore,
    owed: Vec<OwedCut>,
) -> Result<(Vec<OwedCut>, Vec<OwedCut>), KernelError> {
    let (_, parts) = store.preview(Instant::now() + READ_WAIT, |preview| {
        let (mut erased, mut others) = (Vec::new(), Vec::new());
        for owed in owed {
            let stands = preview.object_state(&owed.record)?.is_some();
            let is_erased = stands && stored_texts(preview, &owed.record)?.is_none();
            if is_erased { &mut erased } else { &mut others }.push(owed);
        }
        Ok((erased, others))
    })?;
    Ok(parts)
}

/// The objects superseded into `object_id` by the commit `at`, or by any commit.
fn superseded_into(
    envelope: &Envelope<'_>,
    object_id: &str,
    at: Option<i64>,
) -> Result<Vec<SupersessionPredecessor>, KernelError> {
    let mut rows = usize::MAX;
    match envelope.supersession_predecessors(object_id, at, &mut rows)? {
        SupersessionPredecessors::Read(predecessors) => Ok(predecessors),
        SupersessionPredecessors::RowsSpent => Err(KernelError::Fault),
    }
}

/// The first id of the decision `id`, which the commit `created` made: the walk goes back while exactly one object was
/// superseded into the current one by the commit that created it. `None` where it meets a row of another project.
fn first_id(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    (mut id, mut created): (String, i64),
) -> Result<Option<String>, KernelError> {
    loop {
        let mut behind = superseded_into(envelope, &id, Some(created))?;
        for other in &behind {
            if !names_bound_project(envelope, filter, other.scope_id.as_deref())? {
                return Ok(None);
            }
        }
        let Some(before) = behind.pop().filter(|_| behind.is_empty()) else {
            return Ok(Some(id));
        };
        (id, created) = (before.object_id, before.created_commit_seq);
    }
}

impl Record {
    fn read(
        envelope: &Envelope<'_>,
        filter: &mut ScopeFilter,
        object_id: &str,
    ) -> Result<Self, KernelError> {
        let named = target(envelope, filter, object_id)?.object;
        let named = (named.object_id, named.created_commit_seq);
        let mut next = first_id(envelope, filter, named)?;
        if next.is_none() {
            return Err(KernelError::NotFound);
        }
        let mut record = Self::default();
        while let Some(id) = next.take() {
            let state = target(envelope, filter, &id)?;
            let revision = state.object;
            // Every decision linked with this one but the revision before it.
            let mut linked = superseded_into(envelope, &id, None)?;
            let before = record.revisions.last().map(|row| &row.object_id);
            linked.retain(|other| Some(&other.object_id) != before);
            if let Some(successor) = &revision.superseded_by {
                let row = envelope
                    .supersession_row(successor)?
                    .ok_or(KernelError::NotFound)?;
                let created = Some(row.created_commit_seq);
                if created == revision.invalidated_commit_seq
                    && superseded_into(envelope, successor, created)?.len() == 1
                {
                    next = Some(successor.clone());
                } else {
                    linked.push(SupersessionPredecessor {
                        object_id: successor.clone(),
                        created_commit_seq: row.created_commit_seq,
                        scope_id: row.scope_id.map(Into::into),
                    });
                }
            }
            for other in linked {
                if names_bound_project(envelope, filter, other.scope_id.as_deref())? {
                    let other = (other.object_id, other.created_commit_seq);
                    record.joined.extend(first_id(envelope, filter, other)?);
                }
            }
            let statement = approving_statement(envelope, &id)?;
            let mut copies: Vec<_> = statement.map(|state| state.object).into_iter().collect();
            if let Some(commit) = envelope.anchored_commit(&id)? {
                let attestation = envelope.object_state(&Identity::of(&id, &commit).object_id)?;
                copies.extend(attestation.map(|state| state.object));
            }
            for copy in copies {
                if record.copies.contains(&copy) {
                    continue;
                }
                // A copy that the route does not read ends the erase; one that stands under another scope stays.
                let held = scoped_object_state(envelope, filter, &copy.object_id)?;
                if held.scope_id == state.scope_id {
                    record.copies.push(copy);
                }
            }
            record.revisions.push(revision);
        }
        Ok(record)
    }
}

/// Overwrites the text of the record `object_id` names in each revision and in each copy the daemon wrote of
/// one, retires what is live of them, and returns the revision it retired. One that holds a text and is not among the
/// decisions `owed` was written since [`Begun`] read them: nobody could look for its words, so nothing is changed. Each text goes ahead of its row's
/// retirement, one row a statement, so that no statement's journal of old pages leaves memory.
pub(super) fn erase(
    envelope: &mut Envelope<'_>,
    filter: &mut ScopeFilter,
    object_id: &str,
    operator_id: &str,
    owed: &BTreeSet<String>,
) -> Result<Option<String>, KernelError> {
    let record = Record::read(envelope, filter, object_id)?;
    for row in record.revisions.iter().chain(&record.copies) {
        let is_owed = owed.contains(&row.object_id);
        if !is_owed && stored_texts(envelope, &row.object_id)?.is_some() {
            return Err(KernelError::Busy);
        }
    }
    let erased_at = crate::now_ms();
    for row in record.revisions.iter().chain(&record.copies) {
        let target = RemediationTarget::DecisionPayload {
            object_id: row.object_id.clone(),
        };
        envelope.remediate_text(target, operator_id, erased_at)?;
    }
    // Each revision but the last was left through its successor, so no other is live.
    let head = record.revisions.last().filter(|row| is_live(row));
    let copies = record.copies.iter().filter(|row| is_live(row));
    for row in head.into_iter().chain(copies) {
        envelope.retire_decision(&row.object_id)?;
    }
    Ok(head.map(|row| row.object_id.clone()))
}

fn is_live(row: &ObjectRow) -> bool {
    row.invalidated_commit_seq.is_none()
}

/// Clears what an applied erase left outside the record's rows and answers the reply's `erase` member. It runs on
/// each call, a replay among them, and stores nothing of its answer.
pub(super) fn settle(
    store: &KernelStore,
    project: &ProjectBinding,
    (object_id, commit_seq): (&str, i64),
    waiting: &WaitingMessages,
    data_home: Option<&Path>,
    budget: &SharedBudget,
) -> Result<Value, KernelError> {
    let read = store.preview(Instant::now() + READ_WAIT, |preview| {
        Record::read(preview, &mut ScopeFilter::new(project), object_id)
    });
    // The erase stands. Where its rows cannot be read, each start of the project goes, and the ids are told alone.
    let (_, record) = read.inspect_err(|_| waiting.drop_starts(project, |_| true))?;
    let decisions: Vec<_> = (record.revisions.into_iter())
        .chain(record.copies)
        .collect();
    waiting.drop_starts(project, |id| {
        decisions.iter().any(|row| row.object_id == id)
    });
    // The erase stands, so its steps ask nothing of a cancel; it ends the wait for the consumer alone.
    let until: Until = (budget.deadline(), &|| false);
    let cut = waiting.cut_out(store, &memories(&decisions), until);
    let behind = consumer_behind(store, commit_seq.max(ended_last(store, project)), budget);
    let emptied = |within| waiting.empties_log(until.0.min(Instant::now() + within));
    let of = (&*decisions, project, false);
    let cause = left_outside(store, of, behind, data_home, emptied, until);
    let cause = cause.or_else(|| {
        cut.0
            .then(|| waiting.pages_left(store, cut, until))
            .flatten()
    });
    Ok(erase_member(cause, cut, &record.joined))
}

/// The answer of [`WaitingMessages::cut_out`].
type Cut = (bool, Option<bool>);

/// The reply's `erase` for the `cause` of [`left_outside`] and what became of the cut.
fn erase_member(
    cause: Option<&str>,
    (is_cut, is_unsearched): Cut,
    joined: &BTreeSet<String>,
) -> Value {
    let cause = match cause {
        None | Some("write_ahead_log" | "store_pages") if !is_cut || is_unsearched.is_none() => {
            Some("session_history")
        }
        cause => cause,
    };
    let mut erase = match cause {
        None => json!({"state": "done", "joined": joined}),
        Some(cause) => json!({"state": "pending", "cause": cause, "joined": joined}),
    };
    if is_unsearched == Some(true) {
        erase["session_history"] = json!("not_searched");
    }
    erase
}

/// The newest commit that ended a source message of the project for an erase. Where that cannot be read no projection is known
/// to be clean.
fn ended_last(store: &KernelStore, project: &ProjectBinding) -> i64 {
    let under = source_capture::erased_under(project.digest());
    let newest = store.preview(Instant::now() + READ_WAIT, |preview| {
        preview.newest_commit_under(source_capture::PRODUCER, &under)
    });
    newest.map_or(i64::MAX, |(_, newest)| newest.unwrap_or(0))
}

/// Clears what the overwritten `decisions` left outside their rows, those of one record or of the `whole` project, and names
/// the first cause for which a file may still hold a text of theirs, or a row its address. `commit_seq` is the commit
/// that the claim consumer must have passed and a projection's snapshot must hold; `consumer` is the read that says so
/// ([`consumer_behind`]). Where `stopped` says so, the claims' step ends early and no checkpoint runs. Only where no
/// cause is left are the addresses overwritten: until then a repeat finds a late publication, an ingest in flight and an
/// unreadable object file by them. `memory_log_emptied` says whether this call truncated the Memory Store's log
/// within the time that it is given, or `true` where none is open; a failure is a cause like the Kernel's. An erase truncates
/// when it is asked, behind the claims' step, since a held log can spend the deadline; a project's delete has already.
fn left_outside(
    store: &KernelStore,
    of: (&[ObjectRow], &ProjectBinding, bool),
    (commit_seq, consumer): ConsumerBehind,
    data_home: Option<&Path>,
    memory_log_emptied: impl Fn(Duration) -> bool,
    (deadline, stopped): Until,
) -> Option<&'static str> {
    // The claim consumer's checkpoint is read ahead of the artifacts: behind it the consumer publishes nothing more of
    // the decisions. Read the other way round, a late publication could land between the two.
    let passed = consumer.as_ref().is_some_and(|read| {
        let written = commit_seq..=read.target.through_commit;
        (read.consumer_checkpoint).is_none_or(|checkpoint| written.contains(&checkpoint))
    });
    // The artifacts are asked ahead of the projection's files: a build whose snapshot holds one of them pins it until
    // its own files stand. The checkpoint comes behind the commits of this step.
    let (artifacts_gone, clean_from, addressed) =
        clear_claims(store, of, commit_seq, (deadline, stopped)).unwrap_or((
            false,
            commit_seq,
            Vec::new(),
        ));
    let truncated = || !stopped() && store.checkpoint_truncate(deadline) == Ok(true);
    // The Memory Store's log is tried ahead of the wait for a held log of the Kernel, which can spend the deadline, and is
    // waited for behind it: a held log of one store keeps no text in the log of the other. Each other call of the Memory
    // Store waits behind that wait, so it is no longer than one for a read of the rows.
    let tried = memory_log_emptied(LOG_TRY);
    let log_is_empty = truncated() & (tried || memory_log_emptied(READ_WAIT));
    let history = consumer.as_ref().map(|read| read.target.incarnation);
    let projection_is_clean = data_home
        .zip(consumer)
        .is_some_and(|(home, read)| built_from(home, &read, clean_from).unwrap_or(false));
    if !projection_is_clean {
        Some("search_projection")
    } else if !passed || !artifacts_gone {
        Some("claim_artifacts")
    } else if !log_is_empty {
        Some("write_ahead_log")
    } else if addressed.is_empty() {
        None
    } else if forget_addresses(store, &addressed, history, commit_seq, (deadline, stopped)).is_err()
    {
        Some("claim_artifacts")
    } else {
        // The store's file holds the rows as they were until the log is moved into it.
        (!truncated()).then_some("write_ahead_log")
    }
}

/// The commit that the claim consumer must have passed, and the read of its checkpoint that decides, `None` for one that
/// failed.
type ConsumerBehind = (i64, Option<ConsumerTipSnapshot>);

/// Waits for the claim consumer to pass `commit_seq` as [`await_consumer`] does, on the store's own reads.
fn consumer_behind(store: &KernelStore, commit_seq: i64, budget: &SharedBudget) -> ConsumerBehind {
    let read = |budget: &_| store.capture_consumer_tip_within_budget(budget, CLAIM_CONSUMER);
    (commit_seq, await_consumer(read, commit_seq, budget))
}

/// Reads the claim consumer's checkpoint with `read`, and again while it lags behind `commit_seq`, until the budget is
/// spent or what is left of it is what a request with the default deadline has in all: that is for the steps behind this
/// one. Where the wait ends with the consumer still behind, one more read is the answer, as the only one is of a request
/// that has no time to wait; `None` where that one failed. A checkpoint above the tip is damage and no lag: it ends the
/// wait, since a later tip could make it read as passed. So does the history of a store that was restored meanwhile, and
/// the first read then stands.
fn await_consumer(
    read: impl Fn(&EvalBudget) -> Result<ConsumerTipSnapshot, KernelError>,
    commit_seq: i64,
    budget: &SharedBudget,
) -> Option<ConsumerTipSnapshot> {
    let settled = || {
        let until = EvalBudget::new(Some(Instant::now() + READ_WAIT), Arc::default());
        read(&until).ok()
    };
    let lags = |it: &ConsumerTipSnapshot| it.consumer_checkpoint.is_some_and(|at| at < commit_seq);
    let first = settled()?;
    let end = budget.deadline().checked_sub(DEFAULT_DEADLINE);
    let Some(end) = end.filter(|end| lags(&first) && Instant::now() < *end) else {
        return Some(first);
    };
    let is_first = |it: &ConsumerTipSnapshot| it.target.incarnation == first.target.incarnation;
    // Linked, so that its end spends no more than itself; the request's cancel ends it, also inside a look.
    let looks = budget.eval().linked().bounded_by(end);
    let seen = wait_write_gate(&|| looks.is_exhausted(), || match read(&looks) {
        Ok(look) => (!lags(&look) || !is_first(&look)).then_some(Some(look)),
        Err(_) => Some(None),
    });
    let last = seen.flatten().or_else(settled)?;
    Some(if is_first(&last) { last } else { first })
}

/// What is owed by the root and the queue that it is owed to.
type DueCuts = BTreeMap<(String, String), Vec<OwedCut>>;

/// The queue of captured messages that wait to become records, the gate that its publications take, what is held of
/// the messages for the sessions they came from, and the routes, which hold those that no pass has shown.
#[derive(Clone, Default)]
pub(crate) struct WaitingMessages {
    pub(crate) store: Option<Arc<MemoryStore>>,
    pub(super) erases: Arc<EraseGates>,
    pub(super) gate: Arc<CommitGate>,
    pub(super) held: Arc<Mutex<crate::memory_capture::NativeCaptureState>>,
    pub(super) routes: Arc<Mutex<crate::RouteBindings>>,
}

impl WaitingMessages {
    /// Drops the starts of kept-out sentences that wait to be told, where `is_erased` names their memory or their row.
    fn drop_starts(&self, project: &ProjectBinding, is_erased: impl Fn(&str) -> bool) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.drop_starts(project.digest(), is_erased);
    }

    /// The gate that an enqueue and a publication hold too: a message stands whole ahead of its holder's write or behind
    /// it. It is taken ahead of the Kernel's writer, as a publication takes it. `None` where `is_over` ended the wait.
    pub(super) fn hold_gate(
        &self,
        is_over: &dyn Fn() -> bool,
    ) -> Option<MutexGuard<'_, DeletedSessions>> {
        hold(&self.gate, is_over)
    }

    /// Abandons the waiting messages of `project` that `act` names, under the gate that the caller holds. Answers whether it
    /// found one; `None` where the budget ended, the write failed or no store is open.
    pub(super) fn abandon_by(
        &self,
        _gate: &MutexGuard<'_, DeletedSessions>,
        act: OperatorAct,
        project: &str,
        budget: &SharedBudget,
    ) -> Option<bool> {
        let (store, stopped) = (self.store.as_ref()?, || budget.is_exhausted());
        let (now_ms, deadline) = (crate::now_ms(), budget.deadline());
        store
            .abandon_captures_of_project(project, act, now_ms, deadline, &stopped)
            .inspect_err(|error| {
                reportln!("daemon: a project's waiting messages could not be abandoned: {error}")
            })
            .ok()
    }

    /// Pays what erases owe the stored sessions: those of the decisions `ids`, or at a maintenance pass each that answered
    /// `pending` or whose daemon ended behind its commit. Answers whether nothing is left of them. Of the texts that it reads
    /// no log tells.
    pub(crate) fn pay_cuts(
        &self,
        kernel: &KernelStore,
        ids: Option<&BTreeSet<&str>>,
        until: Until,
    ) -> bool {
        let is_over = || until.1() || Instant::now() >= until.0;
        let (Some(memory), Some(_paid)) = (&self.store, hold(&self.erases.paid, &is_over)) else {
            return false;
        };
        let unpaid = |error: MemoryStoreError| {
            reportln!("daemon: an erase still owes the stored sessions its cut: {error}");
            false
        };
        let (due, mut are_paid) = match self.due_cuts(memory, kernel, ids, until) {
            Ok(due) => due,
            Err(error) => return unpaid(error),
        };
        for ((root, queue), owed) in due {
            let paid = self.pay_cut((memory, kernel), (&root, &queue), &owed, until);
            are_paid &= paid.unwrap_or_else(unpaid);
        }
        are_paid
    }

    /// What is owed of the overwritten ones of the decisions `ids`, or of all, by whom it was served to, since one search of
    /// their sessions finds the texts of them all. Forgets what was stored ahead of a commit that never came, where no erase
    /// is between the two. Answers too whether nothing is owed of the others.
    fn due_cuts(
        &self,
        memory: &MemoryStore,
        kernel: &KernelStore,
        ids: Option<&BTreeSet<&str>>,
        until: Until,
    ) -> Result<(DueCuts, bool), MemoryStoreError> {
        let begun = self.erases.begun.try_lock();
        let mut owed = memory.owed_cuts(until.0)?;
        owed.retain(|owed| ids.is_none_or(|ids| ids.contains(&*owed.record)));
        let (erased, others) = erased_of(kernel, owed).map_err(|_| StoreError::Deadline)?;
        if !matches!(begun, Err(TryLockError::WouldBlock)) {
            memory.settle_cuts(&others, false, until.0)?;
        }
        let mut due = DueCuts::new();
        for owed in erased {
            let readers = (owed.root.clone(), owed.queue.clone());
            due.entry(readers).or_default().push(owed);
        }
        Ok((due, others.is_empty()))
    }

    /// Pays what the erase of the decisions `ids` owes. Answers whether the cut is made, and whether an earlier release erased
    /// one of them, which searched no session, or `None` where that cannot be told.
    fn cut_out(&self, kernel: &KernelStore, ids: &BTreeSet<&str>, until: Until) -> Cut {
        (
            self.pay_cuts(kernel, Some(ids), until),
            self.was_never_cut(ids),
        )
    }

    /// The cause of an erase that nothing else holds back, where a page of a store's file can still hold what was overwritten.
    fn pages_left(&self, kernel: &KernelStore, cut: Cut, until: Until) -> Option<&'static str> {
        let memory = self.store.as_ref().filter(|_| cut.1 == Some(true));
        let is_noted = memory.is_none_or(|memory| memory.owe_pages(until.0).is_ok());
        let is_rewritten = is_noted && self.rewrite_pages(kernel, REWRITTEN_IN_A_CALL, until);
        (!is_rewritten).then_some("store_pages")
    }

    /// [`Self::rewrite_pages`] at a maintenance pass.
    pub(crate) fn rewrite_when_quiet(&self, kernel: &KernelStore, until: Until) {
        self.rewrite_pages(kernel, self.erases.rewritten_now(), until);
    }

    /// Writes the pages of both stores anew behind the erases that have cut since the last time, where neither file is longer
    /// than `most` bytes. Answers whether nothing is owed.
    fn rewrite_pages(&self, kernel: &KernelStore, most: u64, until: Until) -> bool {
        let is_over = || until.1() || Instant::now() >= until.0;
        let (Some(memory), Some(mut told)) = (&self.store, hold(&self.erases.paid, &is_over))
        else {
            return false;
        };
        let rewrite = || -> Result<bool, String> {
            let said = |error: MemoryStoreError| error.to_string();
            let Some(cut) = memory.pages_owed(until.0).map_err(said)? else {
                return Ok(true);
            };
            let is_rewritten = kernel.rewrite_pages(most, until.0)?
                && memory.rewrite_pages(most, until.0).map_err(said)?;
            if is_rewritten {
                memory.note_rewritten(cut, until.0).map_err(said)?;
                memory.truncate_log(Some(until.0)).map_err(said)?;
            }
            Ok(is_rewritten)
        };
        let failed = match rewrite() {
            Ok(is_rewritten) => {
                told.clear();
                return is_rewritten;
            }
            Err(error) => error,
        };
        if *told != failed {
            reportln!("daemon: a store's pages were not written anew behind an erase: {failed}");
            *told = failed;
        }
        false
    }

    fn empties_log(&self, deadline: Instant) -> bool {
        let memory = self.store.as_ref();
        memory.is_none_or(|memory| memory.truncate_log(Some(deadline)).is_ok())
    }

    /// Whether an earlier release erased one of the decisions `ids`, which searched no session. `None` where that cannot be
    /// read.
    fn was_never_cut(&self, ids: &BTreeSet<&str>) -> Option<bool> {
        let (memory, ids) = (self.store.as_ref()?, Vec::from_iter(ids.iter().copied()));
        memory.was_never_cut(&ids, Instant::now() + READ_WAIT).ok()
    }

    /// Cuts the texts of `owed` out of the stored state of the sessions of `root`, and abandons each message that waits in
    /// `queue` and would bring a memory back, behind the last pass that can still write one.
    fn pay_cut(
        &self,
        (memory, kernel): (&MemoryStore, &KernelStore),
        (root, queue): (&str, &str),
        owed: &[OwedCut],
        until: Until,
    ) -> Result<bool, MemoryStoreError> {
        let texts = owed.iter().map(|owed| serde_json::from_str(&owed.texts));
        let texts = texts.collect::<Result<Vec<Vec<String>>, _>>();
        let unreadable = || MemoryStoreError::Serde("its texts".to_owned());
        let texts = texts.map_err(|_| unreadable())?;
        let texts = json!(texts.concat()).to_string();
        let is_over = || until.1() || Instant::now() >= until.0;
        if !memory.await_passes(root, until) {
            return Ok(false);
        }
        let Some(gate) = self.hold_gate(&is_over) else {
            return Ok(false);
        };
        self.abandon_holders(memory, &gate, (queue, &texts), until)?;
        drop(gate);
        // A session that names its person gives no source message and nothing to review, so the queue of the project alone is
        // asked about.
        let is_cut = memory.cut_sessions(root, &texts, until)?
            && (queue.contains(':') || {
                let erased = ErasedWords::new(&texts).map_err(|_| unreadable())?;
                let holds = |staged: &str| erased.cut_json(staged).is_some();
                let ended = source_capture::retire_erased(kernel, queue, &erased, until);
                let blanked = kernel.blank_staged_reviews(queue, &holds, until.0);
                ended
                    .and_then(|ended| blanked.map(|()| ended))
                    .map_err(|_| StoreError::Deadline)?
            });
        if is_cut {
            memory.settle_cuts(owed, true, until.0)?;
        }
        Ok(is_cut)
    }

    /// Abandons each message that waits in `queue`, or is held for it, and holds one of the `texts`. Under the gate no
    /// publication of such a message stands half done.
    fn abandon_holders(
        &self,
        memory: &MemoryStore,
        _gate: &MutexGuard<'_, DeletedSessions>,
        (queue, texts): (&str, &str),
        until: Until,
    ) -> Result<(), MemoryStoreError> {
        let erased = ErasedWords::new(texts);
        let erased = erased.map_err(|_| MemoryStoreError::Serde("its texts".to_owned()))?;
        let routes = self.routes.lock().unwrap_or_else(PoisonError::into_inner);
        routes.drop_held_of(queue, |text| erased.cut(text).is_some());
        drop(routes);
        let (act, now_ms) = (OperatorAct::Erase { texts }, crate::now_ms());
        memory.abandon_captures_of_project(queue, act, now_ms, until.0, until.1)?;
        Ok(())
    }

    /// Abandons each message of `project` that waits and truncates the log that still holds its text. Answers whether it
    /// found one and whether the log was truncated; `None` where the budget ended ahead of either step, the write failed
    /// or no store is open.
    fn abandon(&self, project: &str, budget: &SharedBudget) -> Option<(bool, bool)> {
        let store = self.store.as_ref()?;
        let found = {
            let gate = self.hold_gate(&|| budget.is_exhausted())?;
            let routes = self.routes.lock().unwrap_or_else(PoisonError::into_inner);
            routes.drop_held_of(project, |_| true);
            drop(routes);
            self.abandon_by(&gate, OperatorAct::Delete, project, budget)?
        };
        (!budget.is_exhausted()).then(|| (found, store.truncate_write_ahead_log().is_ok()))
    }
}

/// The key of a batch of the project's delete, or with no `batch` the prefix of every one. No route of the project makes
/// such a key of a caller's: `erase_batch` stands where the family of its request does.
fn batch_key(project: &ProjectBinding, batch: &str) -> String {
    format!("{}:erase_batch:{batch}", project.digest())
}

/// Takes one batch of the project's decisions in a commit of its own, behind what it will owe the sessions ([`Begun`]).
/// Answers `false` where none was left to take; that commit is rolled back, since a later one would be what the claim
/// consumer has to pass. So is one that finds other decisions than those whose texts are owed: the next batch takes them.
fn take_batch(
    store: &KernelStore,
    project: &ProjectBinding,
    (operator_id, commit_seq): (&str, i64),
    waiting: &WaitingMessages,
    budget: &SharedBudget,
) -> Result<bool, KernelError> {
    let tip = store.snapshot_tip_within_budget(budget.eval())?;
    let next = |preview: &Envelope<'_>| preview.next_remediated(project.scope());
    // The request's commit stands, and the batch is left to a repeat.
    let begun = Begun::of(store, waiting, project, budget, next);
    let (begun, next) = begun.map_err(|_| KernelError::Deadline)?;
    let operation_key = batch_key(project, &format!("{commit_seq}@{tip}"));
    let intent = CommitIntent {
        producer: PRODUCER.to_owned(),
        request_digest: identity_digest(operation_key.as_bytes()),
        operation_key,
        actor: "daemon".to_owned(),
        cause: "deleted project's records".to_owned(),
    };
    let (mut none_left, mut moved, mut overwrote) = (false, false, false);
    let stopped = || budget.is_exhausted();
    let taken =
        store.commit_with_cancellable_wait(budget.eval(), stopped, intent, false, |envelope| {
            let found = ids_of(envelope.next_remediated(project.scope())?);
            moved = next != found;
            if moved {
                return Err(KernelError::NotFound);
            }
            let at = crate::now_ms();
            none_left = envelope.remediate_project(project.scope(), operator_id, at)? == 0;
            if none_left {
                return Err(KernelError::NotFound);
            }
            overwrote = true;
            Ok(String::new())
        });
    begun.end(store, waiting, taken.is_ok());
    if none_left || moved {
        return Ok(moved);
    }
    // Whatever the commit answers: one that stands can answer an error.
    if overwrote {
        store.owe_log_truncation();
    }
    // Behind a stored batch that moved nothing the tip would name the same key again, until the deadline.
    if taken?.commit_seq <= tip {
        return Err(KernelError::Deadline);
    }
    Ok(true)
}

/// Takes every record of the project, those of each principal among them, and answers the reply's `erase` member. It
/// runs behind the request's commit `commit_seq` on each call, a replay among them.
pub(super) fn erase_project(
    store: &KernelStore,
    project: &ProjectBinding,
    by @ (_, commit_seq): (&str, i64),
    waiting: &WaitingMessages,
    data_home: Option<&Path>,
    budget: &SharedBudget,
) -> Result<Value, KernelError> {
    let answer = |cause, cut| Ok(erase_member(cause, cut, &BTreeSet::new()));
    let abandoned = waiting.abandon(project.digest(), budget);
    loop {
        // Each batch refuses a spent budget ahead of its commit, which is the check between two of them.
        #[cfg(test)]
        crate::memory_capture::step_for_test(&waiting.held, "batch");
        let taken = take_batch(store, project, by, waiting, budget);
        // Behind each batch and ahead of each way out, since a sentence that was kept out during the batches is erased by
        // one of them too. The starts of rows that no batch took yet go along, and their ids are told alone.
        waiting.drop_starts(project, |_| true);
        match taken {
            Ok(true) => std::thread::sleep(WRITER_TURN),
            Ok(false) => break,
            Err(KernelError::Deadline) => return answer(Some("records"), (false, None)),
            Err(error) => return Err(error),
        }
    }
    let Some((found, log_is_truncated)) = abandoned else {
        return answer(Some("records"), (false, None));
    };
    let (_, (decisions, newest)) = store.preview(Instant::now() + READ_WAIT, |preview| {
        let decisions = preview.remediated_decisions(project.scope())?;
        let newest = preview.newest_commit_under(PRODUCER, &batch_key(project, ""))?;
        Ok((decisions, newest))
    })?;
    // Of a project that the store holds nothing of, nothing was removed: a projection's file is asked only whether it can
    // be of the store's present history, since a restore can have taken the project's rows and left their file.
    let ended = if decisions.is_empty() && newest.is_none() && !found {
        0
    } else {
        // A record that an erase of its own retired behind the newest batch is in no batch, and the consumer can still
        // publish what it read of it ahead of that.
        let retired = decisions
            .iter()
            .filter_map(|row| row.invalidated_commit_seq);
        retired.chain(newest).fold(commit_seq, i64::max)
    };
    let until: Until = (budget.deadline(), &|| budget.is_exhausted());
    let cut = waiting.cut_out(store, &memories(&decisions), until);
    let behind = consumer_behind(store, ended.max(ended_last(store, project)), budget);
    // The cut writes into the log again.
    let emptied =
        |within| log_is_truncated && waiting.empties_log(until.0.min(Instant::now() + within));
    let of = (&*decisions, project, true);
    let cause = left_outside(store, of, behind, data_home, emptied, until);
    let cause = cause.or_else(|| {
        cut.0
            .then(|| waiting.pages_left(store, cut, until))
            .flatten()
    });
    answer(cause, cut)
}

/// Retires the source descriptors and the evidence that the claim materializer published from the decisions, those of a
/// record in one commit and of a project in one for each [`CLAIMED_DECISIONS`], and each harness capture that they cited
/// and no live row cites, and has the collector reclaim each artifact that this evidence names, or a source message that
/// an erase of the `project` ended by its words ([`source_capture::retire_erased`]). The flag it returns
/// speaks of the published evidence and of those messages: it is set where each artifact of them that is left is named by
/// other live evidence and no live row cites the evidence of a `whole` project. The number is the first commit that a clean projection can
/// be built from: the later of `commit_seq` and the last commit that ended a descriptor of theirs. The ids are those of
/// the retired published evidence that still holds its artifact's address.
fn clear_claims(
    store: &KernelStore,
    (decisions, project, whole): (&[ObjectRow], &ProjectBinding, bool),
    commit_seq: i64,
    (deadline, stopped): Until,
) -> Result<(bool, i64, Vec<String>), KernelError> {
    let width = if whole { CLAIMED_DECISIONS } else { usize::MAX };
    let mut digests = BTreeSet::new();
    for decisions in decisions.chunks(width) {
        if stopped() {
            return Err(KernelError::Deadline);
        }
        digests.extend(retire_claims(
            store,
            decisions,
            commit_seq,
            (deadline, stopped),
        )?);
    }
    let under = source_capture::erased_under(project.digest());
    let (_, messages) = store.preview(Instant::now() + READ_WAIT, |preview| {
        preview.artifacts_ended_under(source_capture::PRODUCER, &under)
    })?;
    digests.extend(messages.iter().cloned());
    let mut held = BTreeSet::new();
    for digest in digests {
        if stopped() {
            return Err(KernelError::Deadline);
        }
        if store.reclaim_artifact(&digest, crate::now_ms(), deadline) != Ok(true) {
            held.insert(digest);
        }
    }
    let (_, evidence) = published_ids(decisions.iter())?;
    let own: HashSet<&String> = evidence.iter().collect();
    let (mut stands, mut end, mut addressed) = (false, commit_seq, Vec::new());
    let (_, ()) = store.preview(Instant::now() + READ_WAIT, |preview| {
        for digest in messages.iter().filter(|digest| held.contains(*digest)) {
            stands |= preview.live_evidence_of(digest)?.is_empty();
        }
        Ok(())
    })?;
    // A reader and a look at a stop for each part, since a project's ids are many.
    for decisions in decisions.chunks(width) {
        if stopped() {
            return Err(KernelError::Deadline);
        }
        let (descriptors, evidence) = published_ids(decisions.iter())?;
        store.preview(Instant::now() + READ_WAIT, |preview| {
            for id in evidence {
                let Some(standing) = preview.evidence_standing(&id)? else {
                    continue;
                };
                let is_held = held.contains(&standing.artifact_digest);
                stands |= whole && standing.live
                    || is_held
                        && (preview.live_evidence_of(&standing.artifact_digest)?.iter())
                            .all(|id| own.contains(id));
                if !standing.live && !is_forgotten_address(&standing.artifact_digest) {
                    addressed.push(id);
                }
            }
            for id in &descriptors {
                if let Some(state) = preview.object_state(id)? {
                    end = end.max(state.object.invalidated_commit_seq.unwrap_or(i64::MAX));
                }
            }
            Ok(())
        })?;
    }
    Ok((!stands, end, addressed))
}

/// Overwrites the address and the length in the rows of the retired `evidence`, each with the descriptors that
/// cite it, in the `history` of the store that they were read in. A commit whose rows another call has overwritten
/// meanwhile is rolled back.
fn forget_addresses(
    store: &KernelStore,
    evidence: &[String],
    history: Option<CommitReadIncarnation>,
    commit_seq: i64,
    until: Until,
) -> Result<(), KernelError> {
    let history = history.ok_or(KernelError::NotFound)?;
    for (index, evidence) in evidence.chunks(COMMIT_OBJECTS / 2).enumerate() {
        if index > 0 {
            std::thread::sleep(WRITER_TURN);
        }
        let (tip, ()) = store.preview(until.0, |_| Ok(()))?;
        let mut none_owed = false;
        let step = ("addresses", evidence);
        let forgot = commit_owed(store, step, (commit_seq, tip), until, |envelope| {
            store.require_incarnation(history)?;
            let mut changed = false;
            for id in evidence {
                changed |= store.forget_artifact_address(envelope, id)?;
            }
            none_owed = !changed;
            changed.then(String::new).ok_or(KernelError::NotFound)
        });
        if !none_owed {
            store.owe_log_truncation();
            forgot?;
        }
    }
    Ok(())
}

/// The retirement of [`clear_claims`], in one commit where any is owed, and in further ones for the captures past
/// [`COMMIT_OBJECTS`], each under a key of the tip ahead of it. Returns the digests of the artifacts that the evidence
/// names: of the captures those that this call ends or that ended before, so that a repeat asks again for a file that a
/// hold kept, and none that a live row cited at the read. The collector asks again.
fn retire_claims(
    store: &KernelStore,
    decisions: &[ObjectRow],
    commit_seq: i64,
    until: Until,
) -> Result<BTreeSet<String>, KernelError> {
    let (descriptors, mut evidence) = published_ids(decisions.iter())?;
    let (mut tip, read) = store.preview(Instant::now() + READ_WAIT, |preview| {
        let mut owed = false;
        for id in &descriptors {
            let state = preview.object_state(id)?;
            owed |= state.is_some_and(|state| is_live(&state.object));
        }
        let mut digests = BTreeSet::new();
        for id in &evidence {
            if let Some(standing) = preview.evidence_standing(id)? {
                owed |= standing.retirable;
                if !is_forgotten_address(&standing.artifact_digest) {
                    digests.insert(standing.artifact_digest);
                }
            }
        }
        let mut captures = BTreeSet::new();
        for row in decisions {
            for (id, standing) in preview.uncited_captures_of_decision(&row.object_id)? {
                digests.insert(standing.artifact_digest);
                if standing.retirable {
                    captures.insert(id);
                }
            }
        }
        Ok((owed, digests, Vec::from_iter(captures)))
    })?;
    let (owed, digests, captures) = read;
    let room = COMMIT_OBJECTS.saturating_sub(descriptors.len() + evidence.len());
    let (within, over) = captures.split_at(room.min(captures.len()));
    evidence.extend_from_slice(within);
    let first = (owed || !within.is_empty()).then_some((&descriptors[..], &evidence[..]));
    let further = over.chunks(COMMIT_OBJECTS).map(|ids| (&[][..], ids));
    for (descriptors, evidence) in first.into_iter().chain(further) {
        let step = (CLAIMS, evidence);
        tip = commit_owed(store, step, (commit_seq, tip), until, |envelope| {
            retire_descriptors(envelope, descriptors)?;
            retire_uncited_evidence(envelope, evidence)?;
            Ok(String::new())
        })?;
    }
    Ok(digests)
}

/// Commits a step that the erase behind `commit_seq` owes for `evidence`, under a key of its `kind`, which a later tip
/// makes anew, and returns its sequence. A receipt that stood at that tip already is none of this step's, and `Conflict`.
fn commit_owed(
    store: &KernelStore,
    (kind, evidence): (&str, &[String]),
    (commit_seq, tip): (i64, i64),
    (deadline, stopped): Until,
    operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
) -> Result<i64, KernelError> {
    let intent = CommitIntent {
        producer: PRODUCER.to_owned(),
        operation_key: format!("{kind}:{commit_seq}@{tip}"),
        request_digest: identity_digest(evidence.join("\u{1f}").as_bytes()),
        actor: "daemon".to_owned(),
        cause: "erased record retirement".to_owned(),
    };
    let budget = EvalBudget::new(Some(deadline), Arc::default());
    let receipt = store.commit_with_cancellable_wait(&budget, stopped, intent, false, operation)?;
    if receipt.commit_seq <= tip {
        return Err(KernelError::Conflict);
    }
    Ok(receipt.commit_seq)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use host_runtime::CancelSignal;
    use kernel::{ArtifactStorageStep, Sensitivity};
    use rusqlite::Connection;
    use tokio_util::sync::CancellationToken;

    use super::*;
    use crate::kernel_route_fixtures::{
        DOMAIN, ensure_domain, ensure_route_scope, ingest_request, intent, memory_decision_spec,
        seed_domain,
    };
    use crate::request_budget::RequestBudget;

    /// A receipt of the retirement's own key and digest stands at the tip already, of a commit that retired nothing. It is
    /// no proof that the cited capture ended: the step fails, and at a later tip it retires the capture. It rejects a loop
    /// that takes any receipt for a retirement.
    #[test]
    fn a_stored_receipt_that_retired_nothing_is_no_retirement() {
        let dir = tempfile::tempdir().unwrap();
        let store = KernelStore::open(dir.path().join("kernel")).unwrap();
        let project = dir.path().to_owned();
        let mut scope = String::new();
        let seeded = store.commit(intent("seed"), |envelope| {
            ensure_domain(envelope, "memory")?;
            scope = ensure_route_scope(envelope, &project)?.1;
            Ok(String::new())
        });
        seeded.unwrap();
        let request = kernel::ArtifactIngestRequest {
            domain_id: "memory".to_owned(),
            retention_class: kernel::HARNESS_CAPTURE_RETENTION_CLASS.to_owned(),
            retain_until: Some(crate::now_ms() + 60_000),
            ..ingest_request("said", b"made-up words", kernel::Sensitivity::Normal)
        };
        let capture = request.object_id.clone();
        let cited = store.ingest_artifact(request).unwrap();
        let noted = store.commit(intent("note"), |envelope| {
            envelope.insert_decision(kernel::DecisionSpec {
                evidence_id: Some(cited.evidence_id.clone()),
                ..memory_decision_spec("note", &scope, "DECISION", "noted")
            })?;
            Ok(String::new())
        });
        noted.unwrap();
        let retired = store.commit(intent("retire"), |envelope| {
            envelope.retire_decision("note")?;
            Ok(String::new())
        });
        let erased_at = retired.unwrap().commit_seq;
        let (_, note) = store.object_states(&["note".to_owned()]).unwrap();
        let note = [note[0].clone().unwrap().object];
        let mut evidence = published_ids(note.iter()).unwrap().1;
        evidence.push(capture.clone());
        let spent = |tip: i64| CommitIntent {
            producer: PRODUCER.to_owned(),
            request_digest: identity_digest(evidence.join("\u{1f}").as_bytes()),
            ..intent(&format!("claims:{erased_at}@{tip}"))
        };
        store
            .commit(spent(erased_at + 1), |_| Ok(String::new()))
            .unwrap();

        let until: Until = (Instant::now() + READ_WAIT, &|| false);
        let is_owed = || {
            let read = store.preview(until.0, |preview| preview.evidence_standing(&capture));
            read.unwrap().1.unwrap().retirable
        };
        let refused = retire_claims(&store, &note, erased_at, until);
        assert_eq!((refused, is_owed()), (Err(KernelError::Conflict), true));
        store
            .commit(intent("later"), |_| Ok(String::new()))
            .unwrap();
        assert!(retire_claims(&store, &note, erased_at, until).is_ok());
        assert!(!is_owed());
        // The retirement's own receipt answers the intent built here, so the refusal above was of a receipt with its digest.
        let replay = store.commit(spent(erased_at + 2), |_| Ok(String::new()));
        assert!(replay.unwrap().replayed);
    }

    /// Another writer that asks for the store once a millisecond, as each commit does, gets it between every two commits of
    /// the overwrite. The store has no writer beside the two, so a turn passes that one by only where the machine kept it
    /// from asking for as long as the turn lasts: a loaded machine excuses a turn and fails nothing within the two minutes
    /// of the test. It rejects an overwrite that takes the writer again at once, and one that a commit of another writer
    /// behind its look at the tip fails.
    #[test]
    fn the_overwrite_gives_another_writer_a_turn_between_its_commits() {
        const TURN: Duration = Duration::from_millis(3);
        let dir = tempfile::tempdir().unwrap();
        let store = &KernelStore::open(dir.path()).unwrap();
        seed_domain(store);
        let until = Instant::now() + Duration::from_secs(120);
        let retired = |key: &str| {
            let text = format!("The text of {key}.");
            let request = ingest_request(key, text.as_bytes(), kernel::Sensitivity::Normal);
            let id = request.object_id.clone();
            let digest = store.ingest_artifact(request).unwrap().digest;
            let retired = store.commit(intent(&format!("retire-{key}")), |envelope| {
                envelope.retire_evidence(&id)?;
                Ok(String::new())
            });
            retired.unwrap();
            let gone = store.reclaim_artifact(&digest, crate::now_ms(), until);
            assert_eq!(gone, Ok(true));
            id
        };
        let read = store.capture_commit_read_target().unwrap();
        let forget = |evidence: &[String], stopped: &dyn Fn() -> bool| {
            forget_addresses(store, evidence, Some(read.incarnation), 1, (until, stopped))
        };
        let is_beside = std::cell::Cell::new(false);
        // The first look at a stop stands behind the look at the tip and ahead of the writer.
        let overtaken = forget(&[retired("overtaken")], &|| {
            if !is_beside.replace(true) {
                store
                    .commit(intent("beside"), |_| Ok(String::new()))
                    .unwrap();
            }
            false
        });
        assert_eq!((overtaken, is_beside.get()), (Ok(()), true));
        // The overwrite's own commit stands behind that one, under the key of the tip ahead of both.
        let writer = rusqlite::Connection::open(dir.path().join("kernel.sqlite")).unwrap();
        let newest = "SELECT operation_key FROM commit_log ORDER BY commit_seq DESC LIMIT 1";
        let newest: String = writer.query_row(newest, [], |row| row.get(0)).unwrap();
        let looked_at = store.tip().unwrap() - 2;
        assert_eq!(newest, format!("addresses:1@{looked_at}"));

        // Each part is one row, named over and over.
        let part = |part: u32| vec![retired(&format!("part-{part}")); COMMIT_OBJECTS / 2];
        let evidence: Vec<String> = (0..12).flat_map(part).collect();
        let ahead = store.tip().unwrap();
        writer.busy_timeout(Duration::ZERO).unwrap();
        let mut asked = Instant::now();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                let (mut stood, mut away) = (0, Duration::ZERO);
                while stood < 12 {
                    assert!(asked < until, "{stood} commits");
                    std::thread::sleep(Duration::from_millis(1));
                    let before = std::mem::replace(&mut asked, Instant::now());
                    let is_ours = store.writer_is_free_for_test()
                        && writer.execute_batch("BEGIN IMMEDIATE").is_ok();
                    // From the start of the last try to the end of this one: only such a span can hold a whole turn that
                    // no try took, and one that holds several is as long as all of them.
                    let span = before.elapsed();
                    if span >= TURN {
                        away += span;
                    }
                    if is_ours {
                        let tip = "SELECT MAX(commit_seq) FROM commit_log";
                        let tip: i64 = writer.query_row(tip, [], |row| row.get(0)).unwrap();
                        writer.execute_batch("ROLLBACK").unwrap();
                        let stand = u32::try_from(tip - ahead).unwrap();
                        let missed = stand.saturating_sub(stood + 1);
                        assert!(away >= TURN * missed, "{missed} turns in {away:?}");
                        (stood, away) = (stand, Duration::ZERO);
                    }
                }
            });
            // A machine that stops the other writer inside its turn for five seconds makes the store busy.
            while let Err(error) = forget(&evidence, &|| false) {
                assert_eq!(error, KernelError::Busy);
            }
        });
        assert_eq!(store.tip().unwrap(), ahead + 12);
    }

    /// A store with every evidence object that the claim materializer can have published of `records` decisions, three of
    /// each and all of one text, and the rows of those decisions.
    fn published(dir: &Path, records: usize) -> (KernelStore, Vec<ObjectRow>) {
        let store = KernelStore::open(dir).unwrap();
        seed_domain(&store);
        let decision = |record| ObjectRow {
            object_id: format!("row-{record}"),
            object_kind: "decision".to_owned(),
            domain_id: DOMAIN.to_owned(),
            source_kind: "fixture".to_owned(),
            source_id: "fixture".to_owned(),
            source_revision: 1,
            created_commit_seq: 1,
            invalidated_commit_seq: Some(1),
            superseded_by: None,
            sensitivity: Sensitivity::Normal,
        };
        let decisions: Vec<_> = (0..records).map(decision).collect();
        for id in published_ids(decisions.iter()).unwrap().1 {
            let mut request = ingest_request(&id, b"The erased text.", Sensitivity::Normal);
            request.object_id = id;
            store.ingest_artifact(request).unwrap();
        }
        (store, decisions)
    }

    /// One read of the claim consumer, for a call that does not wait for it, behind the commit 1.
    fn behind(store: &KernelStore) -> ConsumerBehind {
        let budget = EvalBudget::unbounded();
        let read = store.capture_consumer_tip_within_budget(&budget, CLAIM_CONSUMER);
        (1, read.ok())
    }

    /// How many rows of evidence are overwritten, and how many hold a length.
    fn overwritten(store: &Connection) -> (i64, i64) {
        let sql = "SELECT SUM(byte_length=0),SUM(byte_length>0) FROM evidence_meta";
        let counts = store.query_row(sql, [], |row| Ok((row.get(0)?, row.get(1)?)));
        counts.unwrap()
    }

    fn log_len(store: &Path) -> u64 {
        let log = std::fs::metadata(store.join("kernel.sqlite-wal"));
        log.unwrap().len()
    }

    /// A cancel that arrives while the overwrite waits for the writer between two of its commits ends the call there, though
    /// the writer is free right behind it: the rows of the commit ahead of it are overwritten, the last one holds the
    /// address, and the repeat takes it. The step's own looks at the stop are the signal: the first one behind the first
    /// commit takes the writer, and the one behind the step's first vain try at it gives the cancel. It rejects an overwrite
    /// that asks for no stop, one that tries again behind the cancel, and a checkpoint behind it.
    #[test]
    fn a_cancel_ends_the_overwrite_between_two_of_its_commits() {
        let dir = tempfile::tempdir().unwrap();
        // One row more than a commit takes.
        let (store, decisions) = published(dir.path(), 43);
        let writer = Connection::open(store.db_path_for_test()).unwrap();
        let left = |stopped: &dyn Fn() -> bool| {
            let until = (Instant::now() + Duration::from_secs(120), stopped);
            left_outside(
                &store,
                (&decisions, &ProjectBinding::new(dir.path()), true),
                behind(&store),
                Some(dir.path()),
                |_| true,
                until,
            )
        };
        // The tries that the store had made in vain when the writer was taken, and the looks that were told of the cancel.
        let (taken, told) = (Cell::new(None), Cell::new(0));
        let cancelled = || {
            let tries = store.writer_wait_polls_for_test();
            if taken.get().is_none() && overwritten(&writer).0 > 0 {
                writer.execute_batch("BEGIN IMMEDIATE").unwrap();
                taken.set(Some(tries));
            }
            if told.get() == 0 {
                if taken.get().is_none_or(|taken| tries == taken) {
                    return false;
                }
                writer.execute_batch("ROLLBACK").unwrap();
            }
            told.set(told.get() + 1);
            assert!(told.get() < 10, "it asks on and on behind the cancel");
            true
        };
        assert_eq!(left(&cancelled), Some("claim_artifacts"));
        assert_eq!((told.get() > 0, overwritten(&writer)), (true, (128, 1)));
        assert!(log_len(dir.path()) > 0, "no checkpoint runs behind it");
        assert_eq!((left(&|| false), overwritten(&writer)), (None, (129, 0)));
    }

    /// The deadline passes between the overwrite's last commit and the second checkpoint: the rows are overwritten, the
    /// checkpoint does not run, and the cause is the log. The repeat writes nothing and finds no cause. The test waits the
    /// deadline out at that very point, which is the checkpoint that finds the rows overwritten. Where a loaded machine
    /// spends the deadline ahead of the overwrite's commit, no row is overwritten and the next try has twice the time. It
    /// rejects a `done` by the commit alone where the checkpoint could not run.
    #[test]
    fn a_deadline_between_the_overwrite_and_its_checkpoint_is_pending() {
        let dir = tempfile::tempdir().unwrap();
        let (store, decisions) = published(dir.path(), 1);
        let reader = || Connection::open(store.db_path_for_test()).unwrap();
        let left = |deadline: Instant| {
            let until: Until = (deadline, &|| false);
            left_outside(
                &store,
                (&decisions, &ProjectBinding::new(dir.path()), false),
                behind(&store),
                Some(dir.path()),
                |_| true,
                until,
            )
        };
        let late = (0..10).find_map(|doubled| {
            let deadline = Instant::now() + Duration::from_millis(250 << doubled);
            let rows = reader();
            store.on_storage_step_for_test(ArtifactStorageStep::LogTruncate, move || {
                if overwritten(&rows).0 > 0 {
                    std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
                }
                None
            });
            let cause = left(deadline);
            (overwritten(&reader()).0 > 0).then_some(cause)
        });
        assert_eq!(late, Some(Some("write_ahead_log")));
        assert_eq!(overwritten(&reader()), (3, 0));
        assert!(log_len(dir.path()) > 0, "the checkpoint did not run");
        let tip = store.tip().unwrap();
        let again = left(Instant::now() + Duration::from_secs(120));
        assert_eq!((again, store.tip().unwrap()), (None, tip));
        assert_eq!(log_len(dir.path()), 0);
    }

    /// No route reaches a Kernel store without an open Memory Store; the arm answers that messages can be left. With
    /// one, a call that waits for the gate ends with its deadline or its cancel, and leaves the message and the gate.
    #[test]
    fn a_step_that_cannot_reach_the_queue_leaves_the_delete_pending_with_records() {
        let dir = tempfile::tempdir().unwrap();
        let kernel = KernelStore::open(dir.path().join("kernel")).unwrap();
        let project = ProjectBinding::new(dir.path());
        let queue = Arc::new(MemoryStore::open_for_test(dir.path(), "queue"));
        let source = memory_store::memory_capture::CaptureSource {
            project: project.digest(),
            harness: "pi",
            session_id: "session",
            message_id: "m-1",
            role: "user",
            text: "Use port 4321 for staging.",
        };
        queue.enqueue_memory_capture(source, 1).unwrap();
        let gate = Arc::<CommitGate>::default();
        let asked = |store: Option<&Arc<MemoryStore>>, within_ms: u64, cancelled: bool| {
            let token = CancellationToken::new();
            let budget = RequestBudget::derive(
                CancelSignal::observing(token.clone()),
                Some(within_ms),
                Some(Duration::from_secs(30)),
            )
            .unwrap();
            if cancelled {
                token.cancel();
            }
            let waiting = WaitingMessages {
                store: store.cloned(),
                gate: Arc::clone(&gate),
                ..WaitingMessages::default()
            };
            let by = ("operator", 2);
            let home = Some(dir.path());
            erase_project(&kernel, &project, by, &waiting, home, budget.shared()).unwrap()
        };
        let records = json!({"state": "pending", "cause": "records", "joined": []});
        assert_eq!(asked(None, 30_000, false), records);
        let pending = || {
            queue
                .memory_capture_status(project.digest())
                .unwrap()
                .pending
        };
        let held = gate.lock().unwrap();
        let asked_at = Instant::now();
        assert_eq!(asked(Some(&queue), 100, false), records);
        assert_eq!(asked(Some(&queue), 30_000, true), records);
        assert!(asked_at.elapsed() < Duration::from_secs(20));
        assert_eq!(pending(), 1);
        drop(held);
        // A gate that another holder's panic poisoned is taken as every holder takes it.
        let poisoned = std::thread::scope(|scope| {
            let holder = scope.spawn(|| {
                let _held = gate.lock();
                panic!("poisons the gate");
            });
            holder.join()
        });
        assert!(poisoned.is_err() && gate.is_poisoned());
        // The consumer stands at its registration, ahead of the request's commit: the call that found the message is pending
        // for it, with a deadline that leaves no time to wait, and the next one finds nothing.
        crate::claim_sources::ClaimMaterializer::register(&kernel, 1).unwrap();
        let found = asked(Some(&queue), 5_000, false);
        assert_eq!(found["cause"], "claim_artifacts");
        assert_eq!(asked(Some(&queue), 30_000, false)["state"], "done");
        assert_eq!(pending(), 0);
    }

    /// The wait on scripted reads, the erase's commit at 5 and the tip at 9. Each row holds what the reads answer in turn and the
    /// place of the read that the wait has to answer, `None` for no answer. A wait that ends at another read answers another
    /// place, or finds no read left.
    #[test]
    fn the_wait_answers_the_read_that_decides() {
        let dir = tempfile::tempdir().unwrap();
        let read = |name: &str| {
            let store = KernelStore::open(dir.path().join(name)).unwrap();
            let budget = EvalBudget::unbounded();
            store.capture_consumer_tip_within_budget(&budget, CLAIM_CONSUMER)
        };
        let (own, other) = (read("own").unwrap(), read("other").unwrap());
        assert_ne!(own.target.incarnation, other.target.incarnation);
        let at = |checkpoint| {
            let mut read = own.clone();
            (read.target.through_commit, read.consumer_checkpoint) = (9, checkpoint);
            Ok(read)
        };
        let elsewhere = |checkpoint| {
            let mut read = other.clone();
            (read.target.through_commit, read.consumer_checkpoint) = (9, checkpoint);
            Ok(read)
        };
        let failed = || Err(KernelError::Deadline);
        let (behind, passed, above) = (|| at(Some(4)), || at(Some(5)), || at(Some(10)));
        let cancel = usize::MAX;
        for (row, within_ms, cancelled_at, reads, answer) in [
            (
                "passed at once",
                30_000,
                cancel,
                vec![passed(), behind()],
                Some(0),
            ),
            (
                "none is registered",
                30_000,
                cancel,
                vec![at(None), behind()],
                Some(0),
            ),
            (
                "the look that passed",
                30_000,
                cancel,
                vec![behind(), behind(), passed(), behind()],
                Some(2),
            ),
            (
                "deregistered meanwhile",
                30_000,
                cancel,
                vec![behind(), at(None), behind()],
                Some(1),
            ),
            (
                "the default deadline",
                5_000,
                cancel,
                vec![behind(), passed()],
                Some(0),
            ),
            (
                "above the tip at once",
                30_000,
                cancel,
                vec![above(), passed()],
                Some(0),
            ),
            (
                "above the tip meanwhile",
                30_000,
                cancel,
                vec![behind(), above(), passed()],
                Some(1),
            ),
            (
                "another history",
                30_000,
                cancel,
                vec![behind(), elsewhere(Some(5)), passed()],
                Some(0),
            ),
            (
                "another history behind the wait",
                30_000,
                cancel,
                vec![behind(), failed(), elsewhere(None)],
                Some(0),
            ),
            (
                "a first read that fails",
                30_000,
                cancel,
                vec![failed(), passed()],
                None,
            ),
            (
                "a look that fails",
                30_000,
                cancel,
                vec![behind(), failed(), passed()],
                Some(2),
            ),
            (
                "a look and the read behind it that fail",
                30_000,
                cancel,
                vec![behind(), failed(), failed()],
                None,
            ),
            (
                "a cancel, and a pass behind it",
                30_000,
                1,
                vec![behind(), behind(), passed()],
                Some(2),
            ),
            (
                "a cancel ends the looks",
                30_000,
                1,
                vec![behind(), behind(), behind(), passed()],
                Some(2),
            ),
        ] {
            let idle = CancelSignal::observing(CancellationToken::new());
            let budget =
                RequestBudget::derive(idle, Some(within_ms), Some(Duration::from_secs(30)))
                    .unwrap();
            let budget = budget.shared();
            let next = std::cell::Cell::new(0);
            let read = |_: &EvalBudget| {
                let place = next.replace(next.get() + 1);
                if place == cancelled_at {
                    // As the bridge of the request does.
                    budget.eval().cancel();
                }
                let mut read = reads[place].clone()?;
                // Tells the places apart.
                read.database_incarnation_id = place.to_string();
                Ok(read)
            };
            let answered = await_consumer(read, 5, budget);
            let place = answered.map(|read| read.database_incarnation_id);
            assert_eq!(place, answer.map(|place: usize| place.to_string()), "{row}");
        }
    }

    /// Where the record behind a commit cannot be read, no start of the project says whether it was erased, so each goes.
    /// Those of another project stay. The lock of the held repeats is poisoned here, as a holder that panicked leaves it:
    /// the erase stands, so its clear goes past that.
    #[test]
    fn an_erased_record_that_cannot_be_read_takes_each_start_of_its_project() {
        let dir = tempfile::tempdir().unwrap();
        let kernel = KernelStore::open(dir.path().join("kernel")).unwrap();
        let project = ProjectBinding::new(dir.path());
        let waiting = WaitingMessages::default();
        let other = ProjectBinding::new(&dir.path().join("kernel"));
        std::thread::scope(|scope| {
            let holder = scope.spawn(|| {
                let mut held = waiting.held.lock().unwrap();
                held.hold_start_for_test(project.digest(), "own");
                held.hold_start_for_test(&format!("{}:principal:a", project.digest()), "person's");
                held.hold_start_for_test(other.digest(), "elsewhere");
                panic!("a holder of the lock panics in this test");
            });
            assert!(holder.join().is_err());
        });
        assert!(waiting.held.is_poisoned());
        let idle = CancelSignal::observing(CancellationToken::new());
        let budget = RequestBudget::derive(idle, Some(5_000), Some(READ_WAIT)).unwrap();
        let budget = budget.shared();
        let settled = settle(&kernel, &project, ("absent", 1), &waiting, None, budget);
        assert_eq!(settled, Err(KernelError::NotFound));
        let held = waiting.held.lock().unwrap_or_else(PoisonError::into_inner);
        assert_eq!(held.held_starts_for_test(), ["elsewhere"]);
        assert_eq!(
            held.held_repeats_for_test(),
            ["own", "person's", "elsewhere"]
        );
    }
    /// Where no Memory Store is open, nothing is asked of its log, and nobody can search its sessions: an erase is refused ahead
    /// of its commit, and one that stands is `pending` for the cut. It rejects a store that is absent read as a log that was not
    /// emptied, and as sessions that hold nothing.
    #[test]
    fn an_erase_with_no_memory_store_open_asks_nothing_of_its_log() {
        let dir = tempfile::tempdir().unwrap();
        let kernel = KernelStore::open(dir.path().join("kernel")).unwrap();
        let project = ProjectBinding::new(dir.path());
        let noted = kernel.commit(intent("note"), |envelope| {
            ensure_domain(envelope, "memory")?;
            let scope = ensure_route_scope(envelope, dir.path())?.1;
            envelope.insert_decision(memory_decision_spec("note", &scope, "DECISION", "noted"))?;
            Ok(String::new())
        });
        noted.unwrap();
        let erased = kernel.commit(intent("erase"), |envelope| {
            let owed = BTreeSet::from(["note".to_owned()]);
            let filter = &mut ScopeFilter::new(&project);
            erase(envelope, filter, "note", "operator", &owed)?;
            Ok(String::new())
        });
        let waiting = WaitingMessages::default();
        let idle = CancelSignal::observing(CancellationToken::new());
        let budget = RequestBudget::derive(idle, Some(5_000), Some(READ_WAIT)).unwrap();
        let (record, home) = (("note", erased.unwrap().commit_seq), Some(dir.path()));
        let settled = settle(&kernel, &project, record, &waiting, home, budget.shared());
        let pending = json!({"state": "pending", "cause": "session_history", "joined": []});
        assert_eq!(settled, Ok(pending));
        // A new one is refused ahead of its commit.
        let idle = CancelSignal::observing(CancellationToken::new());
        let budget = RequestBudget::derive(idle, Some(5_000), Some(READ_WAIT)).unwrap();
        let begun = Begun::new(&kernel, &waiting, &project, "note", budget.shared());
        assert_eq!(begun.err(), Some(KernelError::Busy));
    }

    /// A batch that stands can answer an error, here as the record of the answered commits refuses its write. The delete
    /// ends there, and what the batch overwrote is owed a truncation. Rejects a mark behind a batch that answered alone.
    #[test]
    fn a_batch_that_stands_behind_an_error_owes_the_truncation() {
        let dir = tempfile::tempdir().unwrap();
        let kernel = KernelStore::open(dir.path().join("kernel")).unwrap();
        let project = ProjectBinding::new(dir.path());
        let noted = kernel.commit(intent("note"), |envelope| {
            ensure_domain(envelope, "memory")?;
            let scope = ensure_route_scope(envelope, dir.path())?.1;
            envelope.insert_decision(memory_decision_spec("note", &scope, "DECISION", "noted"))?;
            Ok(String::new())
        });
        let by = ("operator", noted.unwrap().commit_seq);
        let soon = Instant::now() + Duration::from_secs(20);
        assert_eq!(kernel.checkpoint_truncate(soon), Ok(true));
        assert!(!kernel.owes_log_truncation());
        let memory = Arc::new(MemoryStore::open_for_test(dir.path(), "erase"));
        let store = Some(Arc::clone(&memory));
        let waiting = WaitingMessages {
            store,
            ..WaitingMessages::default()
        };
        let idle = CancelSignal::observing(CancellationToken::new());
        let budget = RequestBudget::derive(idle, Some(5_000), Some(READ_WAIT)).unwrap();
        kernel.fail_commit_record_writes_for_test(true);
        let ended = erase_project(&kernel, &project, by, &waiting, None, budget.shared());
        assert_eq!(ended, Err(KernelError::Io));
        let taken = kernel.preview(soon, |read| read.remediated_decisions(project.scope()));
        assert_eq!(taken.unwrap().1.len(), 1, "the batch stands");
        assert!(kernel.owes_log_truncation());
        // The maintenance makes the cut.
        assert_eq!(memory.owed_cuts(soon).unwrap().len(), 1);
    }

    /// A write of another comes between the read of a batch's rows and the batch's commit, and the project has one memory more
    /// then: the batch takes none of the two, and the next one both. Rejects a batch that overwrites a memory whose text it
    /// stored nowhere.
    #[test]
    fn a_batch_that_finds_another_memory_takes_none() {
        let dir = tempfile::tempdir().unwrap();
        let (kernel, memory, project, waiting) = noted_and_served(dir.path(), "noted");
        let later = kernel.commit(intent("later"), |envelope| {
            let scope = ensure_route_scope(envelope, &dir.path().join("kernel"))?.1;
            envelope.insert_decision(memory_decision_spec("later", &scope, "DECISION", "said"))?;
            Ok(String::new())
        });
        let by = ("operator", later.unwrap().commit_seq);
        let budget = budget();
        let take = || take_batch(&kernel, &project, by, &waiting, budget.shared());
        let owed = || memory.owed_cuts(Instant::now() + READ_WAIT).unwrap().len();
        let writer = Connection::open(kernel.db_path_for_test()).unwrap();
        writer.execute_batch("BEGIN IMMEDIATE").unwrap();
        let ahead = kernel.writer_wait_polls_for_test();
        std::thread::scope(|scope| {
            let taken = scope.spawn(take);
            while kernel.writer_wait_polls_for_test() == ahead {
                assert!(!taken.is_finished(), "the batch waits for the writer");
                std::thread::yield_now();
            }
            let moved = "UPDATE decisions SET scope_id=(SELECT scope_id FROM decisions WHERE object_id='note')
                          WHERE object_id='later'; COMMIT";
            writer.execute_batch(moved).unwrap();
            assert_eq!(taken.join().unwrap(), Ok(true));
        });
        let texts = |id: &str| {
            let read = kernel.preview(Instant::now() + READ_WAIT, |it| stored_texts(it, id));
            read.unwrap().1
        };
        assert!(texts("note").is_some() && texts("later").is_some());
        assert_eq!((owed(), take(), owed()), (0, Ok(true), 2));
        assert_eq!((texts("note"), texts("later")), (None, None));
    }

    /// A Kernel store with the memory `note`, which says `said`, and a Memory Store with a session `open` of the project whose
    /// stored block says it too.
    fn noted_and_served(
        dir: &Path,
        said: &str,
    ) -> (
        KernelStore,
        Arc<MemoryStore>,
        ProjectBinding,
        WaitingMessages,
    ) {
        let kernel = KernelStore::open(dir.join("kernel")).unwrap();
        let memory = Arc::new(MemoryStore::open_for_test(dir, "erase"));
        let project = ProjectBinding::new(dir);
        let noted = kernel.commit(intent("note"), |envelope| {
            ensure_domain(envelope, "memory")?;
            let scope = ensure_route_scope(envelope, dir)?.1;
            envelope.insert_decision(memory_decision_spec("note", &scope, "DECISION", said))?;
            Ok(String::new())
        });
        noted.unwrap();
        let mut core = cache_stability::CoreState::empty();
        core.frozen_units.push(cache_stability::FrozenUnit {
            key: "m0".to_owned(),
            kind: "m0".to_owned(),
            frozen_payload: format!("They say: {said}"),
            durability_class: cache_stability::DurabilityClass::Lineage,
            reset_rule: String::new(),
        });
        memory
            .commit("open", None, &core, &Default::default())
            .unwrap();
        let root = project.root().display().to_string().replace('\'', "''");
        let root = format!(
            "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('open','{root}',1)"
        );
        memory.execute_tag_sql_for_test(&root).unwrap();
        let waiting = WaitingMessages {
            store: Some(Arc::clone(&memory)),
            ..WaitingMessages::default()
        };
        (kernel, memory, project, waiting)
    }

    fn budget() -> RequestBudget {
        let idle = CancelSignal::observing(CancellationToken::new());
        RequestBudget::derive(idle, Some(5_000), Some(READ_WAIT)).unwrap()
    }

    fn erase_note(
        kernel: &KernelStore,
        project: &ProjectBinding,
        key: &str,
        owed: &BTreeSet<String>,
    ) -> Result<i64, KernelError> {
        let erased = kernel.commit(intent(key), |envelope| {
            let filter = &mut ScopeFilter::new(project);
            erase(envelope, filter, "note", "operator", owed)?;
            Ok(String::new())
        });
        erased.map(|receipt| receipt.commit_seq)
    }

    /// The maintenance pays what an erase left owed, and nothing for an erase whose commit never came: what was stored ahead of
    /// it is left while an erase is between the two and forgotten behind that, and the session keeps its words. Rejects a cut
    /// for a memory that stands, one that is owed for ever, and a maintenance that takes what a commit still needs.
    #[test]
    fn the_maintenance_pays_for_what_was_erased_alone() {
        let dir = tempfile::tempdir().unwrap();
        let said = "The staging deploy port is 4321.";
        let (kernel, memory, project, waiting) = noted_and_served(dir.path(), said);
        let until = || Instant::now() + READ_WAIT;
        let budget = budget();
        let begin = || Begun::new(&kernel, &waiting, &project, "note", budget.shared()).unwrap();
        let pay = || waiting.pay_cuts(&kernel, None, (until(), &|| false));
        let owed = || memory.owed_cuts(until()).unwrap();
        let says = || {
            let core = memory.load("open").unwrap().core;
            core.frozen_units[0].frozen_payload.contains("4321")
        };
        let begun = begin();
        let stored = begun.owed.clone();
        assert_eq!((pay(), says(), owed()), (false, true, stored.clone()));
        // A commit that failed takes it back at once, and one whose daemon ended leaves it to the maintenance.
        begun.end(&kernel, &waiting, false);
        assert_eq!((says(), owed()), (true, vec![]));
        memory.owe_cuts(&stored, until()).unwrap();
        assert_eq!((pay(), says(), owed()), (false, true, vec![]));

        let begun = begin();
        let erased = erase_note(&kernel, &project, "erase", &begun.ids());
        erased.unwrap();
        // One that stands behind an error takes nothing back.
        begun.end(&kernel, &waiting, false);
        assert_eq!(owed(), stored);
        // Nobody can tell whether a row that does not read was overwritten, so what it owes stays.
        let db = rusqlite::Connection::open(kernel.db_path_for_test()).unwrap();
        let payload = |payload: Vec<u8>| {
            let was = db.query_row("SELECT decision_payload FROM decisions", [], |row| {
                row.get(0)
            });
            let write = "UPDATE decisions SET decision_payload=?1";
            db.execute(write, [payload]).unwrap();
            was.unwrap()
        };
        let overwritten = payload(b"{".to_vec());
        assert_eq!((pay(), says(), owed()), (false, true, stored));
        payload(overwritten);
        assert_eq!((pay(), says(), owed()), (true, false, vec![]));
    }

    /// An erase that does not get the queues' gate in its time has stored nothing. Rejects one that leaves what it stored to the
    /// maintenance, which holds each message of the project until then.
    #[test]
    fn an_erase_without_the_queues_gate_stores_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let (kernel, memory, project, waiting) = noted_and_served(dir.path(), "noted");
        let _publishes = waiting.gate.lock().unwrap();
        let idle = CancelSignal::observing(CancellationToken::new());
        let budget = RequestBudget::derive(idle, Some(200), Some(READ_WAIT)).unwrap();
        let begun = Begun::new(&kernel, &waiting, &project, "note", budget.shared());
        assert_eq!(begun.err(), Some(KernelError::Deadline));
        assert_eq!(memory.owed_cuts(Instant::now() + READ_WAIT).unwrap(), []);
    }

    /// A memory that is kept for a set of persons is looked for in the sessions of each, and in no other's. Rejects an erase
    /// that is refused, and one that goes over the whole project.
    #[test]
    fn the_sessions_of_each_person_of_a_set_are_searched() {
        let dir = tempfile::tempdir().unwrap();
        let (kernel, _, project, _) = noted_and_served(dir.path(), "noted");
        let of_two = kernel.commit(intent("two"), |envelope| {
            let mut scope = project.scope_spec("memory");
            for id in [
                &mut scope.scope_id,
                &mut scope.object_id,
                &mut scope.source_id,
            ] {
                *id = "two".to_owned();
            }
            scope.terms.push(kernel::ScopeTermSpec {
                dimension: "entity".to_owned(),
                operator: "set".to_owned(),
                set_values: Some(vec!["alice".to_owned(), "bob".to_owned()]),
                ..kernel::ScopeTermSpec::default()
            });
            envelope.insert_scope(scope)?;
            Ok(String::new())
        });
        of_two.unwrap();
        let read = kernel.preview(Instant::now() + READ_WAIT, |preview| {
            readers(preview, &project, Some("two"))
        });
        let queues = read.unwrap().1.into_iter().map(|(_, queue)| queue);
        let of = |person: &str| format!("{}:{person}", project.digest());
        assert_eq!(
            queues.collect::<BTreeSet<_>>(),
            BTreeSet::from(["alice", "bob"].map(of))
        );
    }

    /// A revision whose texts are not stored is overwritten by no erase: the commit changes nothing of the record. Rejects an
    /// erase that goes by what it read ahead of its commit.
    #[test]
    fn an_erase_overwrites_no_text_that_it_will_not_look_for() {
        let dir = tempfile::tempdir().unwrap();
        let (kernel, _memory, project, _waiting) = noted_and_served(dir.path(), "noted");
        let refused = erase_note(&kernel, &project, "erase", &BTreeSet::new());
        assert_eq!(refused, Err(KernelError::Busy));
        let (_, texts) = kernel
            .preview(Instant::now() + READ_WAIT, |preview| {
                stored_texts(preview, "note")
            })
            .unwrap();
        assert!(texts.unwrap().contains(&"noted".to_owned()));
    }

    /// A page that an earlier build freed in either store holds the words until the erase, and none behind its `done`, this
    /// build's erase or an earlier release's. A reader with a snapshot of a store, or a file over the bound, leaves the erase
    /// `pending`, and the maintenance finishes it. Rejects an erase that writes the pages of one store alone, one that says
    /// `done` ahead of them, and one that leaves an earlier release's to nobody.
    #[test]
    fn behind_done_no_freed_page_of_a_store_holds_the_words() {
        for is_earlier in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let said = "The lanternquay port is 4321.";
            let (kernel, memory, project, waiting) = noted_and_served(dir.path(), said);
            let files = [
                kernel.db_path_for_test().to_owned(),
                dir.path().join(crate::STORE_FILE_NAME),
            ];
            let freed = "PRAGMA secure_delete=OFF; CREATE TABLE earlier(said);
                         INSERT INTO earlier SELECT 'mapleoar' || hex(zeroblob(2000)) FROM json_each('[1,2,3,4,5,6,7,8,9]');
                         DROP TABLE earlier; PRAGMA wal_checkpoint(TRUNCATE)";
            for file in &files {
                Connection::open(file)
                    .unwrap()
                    .execute_batch(freed)
                    .unwrap();
            }
            let holds = || {
                files.clone().map(|file| {
                    let bytes = std::fs::read(file).unwrap();
                    bytes.windows(8).any(|part| part == b"mapleoar")
                })
            };
            assert_eq!(holds(), [true, true]);
            let budget = budget();
            let begun = Begun::new(&kernel, &waiting, &project, "note", budget.shared()).unwrap();
            let erased = erase_note(&kernel, &project, "erase", &begun.ids()).unwrap();
            begun.end(&kernel, &waiting, true);
            if is_earlier {
                let stored = "DELETE FROM facade_mutation_ledger";
                memory.execute_tag_sql_for_test(stored).unwrap();
            }
            let home = Some(dir.path());
            let asked = || {
                let budget = self::budget();
                settle(
                    &kernel,
                    &project,
                    ("note", erased),
                    &waiting,
                    home,
                    budget.shared(),
                )
                .unwrap()
            };
            let until = || (Instant::now() + READ_WAIT, &(|| false) as &dyn Fn() -> bool);
            waiting.cut_out(&kernel, &BTreeSet::from(["note"]), until());
            // The file of this build's erase is over the bound; an earlier release's is owed nothing until it is asked for.
            assert_eq!(waiting.rewrite_pages(&kernel, 4096, until()), is_earlier);
            // The log is empty as the reader begins, so nothing but the rewrite waits for its end.
            assert_eq!(kernel.checkpoint_truncate(until().0), Ok(true));
            let reader = Connection::open(&files[0]).unwrap();
            let snapshot = "BEGIN; SELECT count(*) FROM decisions";
            reader.execute_batch(snapshot).unwrap();
            let held = asked();
            assert_eq!(
                (&held["state"], &held["cause"]),
                (&json!("pending"), &json!("store_pages")),
                "{held}"
            );
            assert!(
                holds()[0],
                "the reader holds the log that replaces the page"
            );
            reader.execute_batch("COMMIT").unwrap();
            if is_earlier {
                waiting.rewrite_when_quiet(&kernel, until());
                assert_eq!(holds(), [false, false]);
            }
            assert_eq!(asked()["state"], "done");
            assert_eq!(holds(), [false, false]);
            assert_eq!(memory.pages_owed(until().0).unwrap(), None);
        }
    }

    /// The pages of a longer file wait until no request has been under way for a minute. Rejects a rewrite beside a request,
    /// and one right behind it.
    #[test]
    fn a_longer_store_waits_for_a_quiet_minute() {
        let gates = EraseGates::default();
        assert_eq!(gates.rewritten_now(), u64::MAX);
        let (one, other) = (gates.request(), gates.request());
        assert_eq!(gates.rewritten_now(), REWRITTEN_IN_A_CALL);
        drop(one);
        gates.requests().1 = Instant::now().checked_sub(QUIET);
        assert_eq!(gates.rewritten_now(), REWRITTEN_IN_A_CALL);
        drop(other);
        assert_eq!(gates.rewritten_now(), REWRITTEN_IN_A_CALL);
        gates.requests().1 = Instant::now().checked_sub(QUIET);
        assert_eq!(gates.rewritten_now(), u64::MAX);
    }

    /// The reads of memories, the leases of requests for capture and the sweep of candidates keep row ids in memory, and
    /// SQLite's documentation lets `VACUUM` change those of a table without an integer key. The version that the workspace
    /// builds changes none of a table that has an index. Each table of both stores that has one gets rows with gaps between
    /// them, and each row keeps its number. Rejects a version of the engine that gives new ones.
    #[test]
    fn no_row_of_either_store_gets_another_number() {
        let dir = tempfile::tempdir().unwrap();
        let (kernel, memory, ..) = noted_and_served(dir.path(), "noted");
        let files = [
            kernel.db_path_for_test().to_owned(),
            dir.path().join(crate::STORE_FILE_NAME),
        ];
        drop((kernel, memory));
        let mut filled = BTreeSet::new();
        for file in files {
            let db = Connection::open(&file).unwrap();
            db.execute_batch("PRAGMA foreign_keys=OFF; PRAGMA ignore_check_constraints=ON")
                .unwrap();
            let names = |sql: &str| -> Vec<String> {
                let mut names = db.prepare(sql).unwrap();
                let names = names.query_map([], |row| row.get(0)).unwrap();
                names.map(Result::unwrap).collect()
            };
            for trigger in names("SELECT name FROM sqlite_schema WHERE type='trigger'") {
                db.execute_batch(&format!("DROP TRIGGER {trigger}"))
                    .unwrap();
            }
            let indexed =
                "SELECT DISTINCT it.name FROM pragma_table_list it JOIN pragma_index_list(it.name)
                            WHERE it.type='table' AND it.wr=0 AND it.name NOT LIKE 'sqlite_%'";
            let indexed = names(indexed);
            let numbers = |table: &String| {
                let numbers = format!(
                    "SELECT group_concat(rowid) FROM (SELECT rowid FROM {table} ORDER BY rowid)"
                );
                db.query_row(&numbers, [], |row| row.get::<_, Option<String>>(0))
                    .unwrap()
            };
            for table in &indexed {
                let of = "SELECT CASE type WHEN 'INTEGER' THEN '?1' WHEN 'REAL' THEN '?1' WHEN 'BLOB' THEN 'CAST(?1 AS BLOB)'
                                 ELSE 'CAST(?1 AS TEXT)' END FROM pragma_table_info('{table}')";
                let values = names(&of.replace("{table}", table)).join(", ");
                let columns = names(&format!("SELECT name FROM pragma_table_info('{table}')"));
                let insert = format!(
                    "INSERT INTO {table}({}) VALUES ({values})",
                    columns.join(", ")
                );
                for number in [1_005, 1_006, 1_900] {
                    db.execute(&insert, [number]).unwrap();
                    let moved =
                        format!("UPDATE {table} SET rowid=?1 WHERE rowid=last_insert_rowid()");
                    db.execute(&moved, [number]).unwrap();
                }
            }
            let before: Vec<_> = indexed.iter().map(numbers).collect();
            let directory = file.parent().unwrap();
            assert_eq!(storage::rewrite_pages(&db, directory, u64::MAX), Ok(true));
            assert_eq!(indexed.iter().map(numbers).collect::<Vec<_>>(), before);
            filled.extend(indexed);
        }
        for kept in [
            "object_registry",
            "decisions",
            "observations",
            "memory_capture_jobs",
            "contradiction_candidates",
        ] {
            assert!(filled.contains(kept), "{kept}");
        }
    }

    /// Of an erase that an earlier release made nothing was owed and no session was searched. The repeat is `done` as it was
    /// there, and says so. Where that cannot be read it is `pending`. Rejects an answer that says nothing of it, and a `done`
    /// where nobody could ask.
    #[test]
    fn a_repeat_behind_an_earlier_releases_erase_says_that_no_session_was_searched() {
        let dir = tempfile::tempdir().unwrap();
        let (kernel, memory, project, waiting) = noted_and_served(dir.path(), "noted");
        let owed = BTreeSet::from(["note".to_owned()]);
        let erased = erase_note(&kernel, &project, "erase", &owed).unwrap();
        let budget = budget();
        let asked = || {
            let (record, home) = (("note", erased), Some(dir.path()));
            settle(&kernel, &project, record, &waiting, home, budget.shared()).unwrap()
        };
        let unsearched = json!({"state": "done", "joined": [], "session_history": "not_searched"});
        assert_eq!(asked(), unsearched);
        // Another erase is being paid for as long as this call lasts.
        let paid = waiting.erases.paid.lock().unwrap();
        let held = json!({"state": "pending", "cause": "session_history", "joined": [], "session_history": "not_searched"});
        assert_eq!(asked(), held);
        drop(paid);
        let unreadable = "ALTER TABLE facade_mutation_ledger RENAME TO gone";
        memory.execute_tag_sql_for_test(unreadable).unwrap();
        assert_eq!(asked()["cause"], "session_history");
        // The cut reads the same rows ahead of this question, which fails by itself too.
        assert_eq!(waiting.was_never_cut(&BTreeSet::from(["note"])), None);
    }

    /// A memory can have the marker for its own text. Its erase looks for nothing, and is this build's all the same. Rejects one
    /// that is taken for an earlier release's.
    #[test]
    fn the_erase_of_a_memory_that_says_the_marker_is_this_builds_own() {
        let dir = tempfile::tempdir().unwrap();
        let (kernel, _, project, waiting) =
            noted_and_served(dir.path(), OPERATOR_REDACTION_PLACEHOLDER);
        let budget = budget();
        let begun = Begun::new(&kernel, &waiting, &project, "note", budget.shared()).unwrap();
        let erased = erase_note(&kernel, &project, "erase", &begun.ids()).unwrap();
        begun.end(&kernel, &waiting, true);
        let (record, home) = (("note", erased), Some(dir.path()));
        let erase = settle(&kernel, &project, record, &waiting, home, budget.shared());
        assert_eq!(erase, Ok(json!({"state": "done", "joined": []})));
    }

    /// What is looked for of a decision: the words of a captured message and the line ahead of them, that line never alone;
    /// each text of another rationale that is a JSON object, and the whole; beside a literal marker the rationale; and a text
    /// that the scanner of today masks as a session was shown it, too. Rejects a rationale that is read as a captured
    /// message's because it is an object, and a live decision that is taken for an erased one.
    #[test]
    fn each_text_of_a_decision_is_looked_for() {
        let dir = tempfile::tempdir().unwrap();
        let (kernel, ..) = noted_and_served(dir.path(), "noted");
        let texts = |summary: &str, rationale: &str| {
            let db = rusqlite::Connection::open(kernel.db_path_for_test()).unwrap();
            let payload = json!({"summary": summary, "rationale": rationale}).to_string();
            db.execute(
                "UPDATE decisions SET decision_payload=?1",
                [payload.as_bytes()],
            )
            .unwrap();
            let read = kernel.preview(Instant::now() + READ_WAIT, |preview| {
                stored_texts(preview, "note")
            });
            read.unwrap().1
        };
        let captured =
            json!({"source": "memory_capture", "lead": "House rules:", "quote": "Use tabs."});
        let captured = captured.to_string();
        assert_eq!(
            texts("Tabs it is.", &captured).unwrap(),
            ["House rules: […] Use tabs.", "Use tabs.", "Tabs it is."]
        );
        let other = r#"{"instruction":"Keep the relay offline"}"#;
        assert_eq!(
            texts("Deployment", other).unwrap(),
            ["Keep the relay offline", other, "Deployment"]
        );
        let marker = OPERATOR_REDACTION_PLACEHOLDER;
        assert_eq!(texts(marker, "Use tabs.").unwrap(), ["Use tabs."]);
        assert_eq!(texts(marker, ""), None);
        let secret = "password=hunter2-correct-horse";
        let of_secret = texts(secret, "").unwrap();
        assert!(of_secret.contains(&sealed(secret)) && !of_secret.concat().contains(secret));
        assert!(
            of_secret.iter().any(|text| text.contains("<REDACTED:")),
            "{of_secret:?}"
        );
    }
}
