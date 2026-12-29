//! The erase of one record's text: which rows make the record, and what of it stands outside them behind the commit;
//! and the same for every record of a project.
//!
//! `docs/host-wire-protocol.md` states the two operations, their refusals and their answers in Sections 7.16 and 7.17.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use kernel::applicability::EvalBudget;
use kernel::source_identity::identity_digest;
use kernel::{
    CommitIntent, ConsumerTipSnapshot, Envelope, KernelError, KernelStore, ObjectRow, ObjectState,
    RemediationTarget, SupersessionPredecessor, SupersessionPredecessors,
};
use memory_store::MemoryStore;
use serde_json::{Value, json};

use super::commit::{DEFAULT_DEADLINE, caller_target, names_bound_project, scoped_object_state};
use super::project::{ProjectBinding, ScopeFilter};
use super::wait_write_gate;
use crate::attestation_verifier::attest::Identity;
use crate::claim_sources::{CLAIM_CONSUMER, PUBLISHED_OBJECTS, published_ids};
use crate::harness_sources::{retire_descriptors, retire_uncited_evidence};
use crate::memory_capture::{CommitGate, STATEMENT_DOMAIN_ID, approving_statement};
use crate::request_budget::SharedBudget;
use crate::search_replacement::selection::residue::built_from;

const PRODUCER: &str = "eidnara-daemon/kernel-erase";
/// How long each read behind the commit waits for a reader, also where the request's deadline has passed: the commit
/// stands, and its answer needs them. The repeated looks of [`await_consumer`] have the end of its wait instead.
const READ_WAIT: Duration = Duration::from_secs(5);
/// How long the store's writer is free behind a batch: another commit that waits asks for it once a millisecond.
const WRITER_TURN: Duration = Duration::from_millis(3);
/// The decisions of a project whose claims one commit retires, so that it retires at most 256 objects.
const CLAIMED_DECISIONS: usize = 256 / PUBLISHED_OBJECTS;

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
/// one, retires what is live of them, and returns the revision it retired. Each text goes ahead of its row's
/// retirement, one row a statement, so that no statement's journal of old pages leaves memory.
pub(super) fn erase(
    envelope: &mut Envelope<'_>,
    filter: &mut ScopeFilter,
    object_id: &str,
    operator_id: &str,
) -> Result<Option<String>, KernelError> {
    let record = Record::read(envelope, filter, object_id)?;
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
    let cause = left_outside(store, &decisions, false, commit_seq, data_home, budget);
    Ok(erase_member(cause, &record.joined))
}

fn erase_member(cause: Option<&str>, joined: &BTreeSet<String>) -> Value {
    match cause {
        None => json!({"state": "done", "joined": joined}),
        Some(cause) => json!({"state": "pending", "cause": cause, "joined": joined}),
    }
}

/// The deadline of the waits behind the commit, and whether to end between two of their steps.
type Until<'a> = (Instant, &'a dyn Fn() -> bool);

/// Clears what the overwritten `decisions` left outside their rows, those of one record or of a whole `project`, and names
/// the first cause for which a file may still hold a text of theirs. `commit_seq` is the commit
/// that the claim consumer must have passed and a projection's snapshot must hold. Where the `budget` of a project's delete
/// is spent, the claims' step ends early and no checkpoint runs; an erase of one record goes on behind a cancel.
fn left_outside(
    store: &KernelStore,
    decisions: &[ObjectRow],
    project: bool,
    commit_seq: i64,
    data_home: Option<&Path>,
    budget: &SharedBudget,
) -> Option<&'static str> {
    let deadline = budget.deadline();
    let stopped = &|| project && budget.is_exhausted();
    // The claim consumer's checkpoint is read ahead of the artifacts: behind it the consumer publishes nothing more of
    // the decisions. Read the other way round, a late publication could land between the two.
    let consumer = await_consumer(store, commit_seq, budget);
    let passed = (consumer.as_ref()).is_some_and(|read| has_passed(read, commit_seq));
    // The artifacts are asked ahead of the projection's files: a build whose snapshot holds one of them pins it until
    // its own files stand. The checkpoint comes behind the commits of this step.
    let (artifacts_gone, clean_from) =
        clear_claims(store, decisions, project, commit_seq, (deadline, stopped))
            .unwrap_or((false, commit_seq));
    let log_is_empty = !stopped() && store.checkpoint_truncate(deadline) == Ok(true);
    let projection_is_clean = data_home
        .zip(consumer)
        .is_some_and(|(home, read)| built_from(home, &read, clean_from).unwrap_or(false));
    if !projection_is_clean {
        Some("search_projection")
    } else if !passed || !artifacts_gone {
        Some("claim_artifacts")
    } else if !log_is_empty {
        Some("write_ahead_log")
    } else {
        None
    }
}

/// Whether no claim consumer is registered, or the one that is stands from `commit_seq` to the tip.
fn has_passed(read: &ConsumerTipSnapshot, commit_seq: i64) -> bool {
    let written = commit_seq..=read.target.through_commit;
    (read.consumer_checkpoint).is_none_or(|checkpoint| written.contains(&checkpoint))
}

/// Reads the claim consumer's checkpoint, and again while the consumer has yet to pass `commit_seq`, until the budget is
/// spent or what is left of it is what a request with the default deadline has in all: that is for the steps behind this
/// one. Answers the last read that worked, `None` where the first one failed.
fn await_consumer(
    store: &KernelStore,
    commit_seq: i64,
    budget: &SharedBudget,
) -> Option<ConsumerTipSnapshot> {
    let read = |budget: &_| store.capture_consumer_tip_within_budget(budget, CLAIM_CONSUMER);
    let first = EvalBudget::new(Some(Instant::now() + READ_WAIT), Arc::default());
    let mut last = read(&first).ok()?;
    let end = budget.deadline().checked_sub(DEFAULT_DEADLINE);
    if let Some(end) = end.filter(|_| !has_passed(&last, commit_seq)) {
        // Linked, so that its end spends no more than itself; the request's cancel ends it, also inside a look.
        let looks = budget.eval().linked().bounded_by(end);
        // A look that fails ends the wait too.
        wait_write_gate(&|| looks.is_exhausted(), || match read(&looks) {
            Ok(next) => {
                last = next;
                has_passed(&last, commit_seq).then_some(())
            }
            Err(_) => Some(()),
        });
    }
    Some(last)
}

/// The queue of captured messages that wait to become records, the gate that its publications take, and what is held of
/// the messages for the sessions they came from.
pub(super) struct WaitingMessages {
    pub(super) store: Option<Arc<MemoryStore>>,
    pub(super) gate: Arc<CommitGate>,
    pub(super) held: Arc<Mutex<crate::memory_capture::NativeCaptureState>>,
}

impl WaitingMessages {
    /// Drops the starts of kept-out sentences that wait to be told, where `is_erased` names their memory or their row.
    fn drop_starts(&self, project: &ProjectBinding, is_erased: impl Fn(&str) -> bool) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.drop_starts(project.digest(), is_erased);
    }

    /// Abandons each message of `project` that waits and truncates the log that still holds its text. Answers whether it
    /// found one and whether the log was truncated; `None` where the budget ended ahead of either step, the write failed
    /// or no store is open.
    fn abandon(&self, project: &str, budget: &SharedBudget) -> Option<(bool, bool)> {
        let store = self.store.as_ref()?;
        let found = {
            // An enqueue and a publication hold the gate too: a message stands whole ahead of this or behind it.
            let stopped = || budget.is_exhausted();
            let _gate = wait_write_gate(&stopped, || match self.gate.try_lock() {
                Ok(guard) => Some(guard),
                Err(TryLockError::Poisoned(error)) => Some(error.into_inner()),
                Err(TryLockError::WouldBlock) => None,
            })?;
            let deadline = budget.deadline();
            store
                .abandon_captures_of_project(project, crate::now_ms(), deadline, &stopped)
                .ok()?
        };
        (!budget.is_exhausted()).then(|| (found, store.truncate_write_ahead_log().is_ok()))
    }
}

/// The key of a batch of the project's delete, or with no `batch` the prefix of every one. No route of the project makes
/// such a key of a caller's: `erase_batch` stands where the family of its request does.
fn batch_key(project: &ProjectBinding, batch: &str) -> String {
    format!("{}:erase_batch:{batch}", project.digest())
}

/// Takes one batch of the project's decisions in a commit of its own. Answers `false` where none was left to take; that
/// commit is rolled back, since a later one would be what the claim consumer has to pass.
fn take_batch(
    store: &KernelStore,
    project: &ProjectBinding,
    (operator_id, commit_seq): (&str, i64),
    budget: &SharedBudget,
) -> Result<bool, KernelError> {
    let tip = store.snapshot_tip_within_budget(budget.eval())?;
    let operation_key = batch_key(project, &format!("{commit_seq}@{tip}"));
    let intent = CommitIntent {
        producer: PRODUCER.to_owned(),
        request_digest: identity_digest(operation_key.as_bytes()),
        operation_key,
        actor: "daemon".to_owned(),
        cause: "deleted project's records".to_owned(),
    };
    let mut none_left = false;
    let stopped = || budget.is_exhausted();
    let taken =
        store.commit_with_cancellable_wait(budget.eval(), stopped, intent, false, |envelope| {
            let at = crate::now_ms();
            none_left = envelope.remediate_project(project.scope(), operator_id, at)? == 0;
            if none_left {
                return Err(KernelError::NotFound);
            }
            Ok(String::new())
        });
    if none_left {
        return Ok(false);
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
    let answer = |cause| Ok(erase_member(cause, &BTreeSet::new()));
    let abandoned = waiting.abandon(project.digest(), budget);
    loop {
        // Each batch refuses a spent budget ahead of its commit, which is the check between two of them.
        #[cfg(test)]
        crate::memory_capture::step_for_test(&waiting.held, "batch");
        let taken = take_batch(store, project, by, budget);
        // Behind each batch and ahead of each way out, since a sentence that was kept out during the batches is erased by
        // one of them too. The starts of rows that no batch took yet go along, and their ids are told alone.
        waiting.drop_starts(project, |_| true);
        match taken {
            Ok(true) => std::thread::sleep(WRITER_TURN),
            Ok(false) => break,
            Err(KernelError::Deadline) => return answer(Some("records")),
            Err(error) => return Err(error),
        }
    }
    let Some((found, log_is_truncated)) = abandoned else {
        return answer(Some("records"));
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
    let outside = left_outside(store, &decisions, true, ended, data_home, budget);
    answer(outside.or((!log_is_truncated).then_some("write_ahead_log")))
}

/// Retires the source descriptors and the evidence that the claim materializer published from the decisions, those of a
/// record in one commit and of a project in one for each [`CLAIMED_DECISIONS`], and has the collector reclaim each
/// artifact that evidence names. The flag it returns is set where each artifact that is left is named by other live
/// evidence and no live row cites the evidence of a project. The number is the first commit that a clean projection can
/// be built from: the later of `commit_seq` and the last commit that ended a descriptor of theirs.
fn clear_claims(
    store: &KernelStore,
    decisions: &[ObjectRow],
    project: bool,
    commit_seq: i64,
    (deadline, stopped): Until,
) -> Result<(bool, i64), KernelError> {
    let width = if project {
        CLAIMED_DECISIONS
    } else {
        usize::MAX
    };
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
    let (mut stands, mut end) = (false, commit_seq);
    // A reader and a look at a stop for each part, since a project's ids are many.
    for decisions in decisions.chunks(width) {
        if stopped() {
            return Err(KernelError::Deadline);
        }
        let (descriptors, evidence) = published_ids(decisions.iter())?;
        store.preview(Instant::now() + READ_WAIT, |preview| {
            for id in &evidence {
                let Some(standing) = preview.evidence_standing(id)? else {
                    continue;
                };
                let is_held = held.contains(&standing.artifact_digest);
                if project || is_held {
                    let live = preview.live_evidence_of(&standing.artifact_digest)?;
                    stands |= project && live.contains(id)
                        || is_held && live.iter().all(|id| own.contains(id));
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
    Ok((!stands, end))
}

/// The retirement of [`clear_claims`], in one commit where any is owed. Returns the digests of the artifacts that the
/// evidence names.
fn retire_claims(
    store: &KernelStore,
    decisions: &[ObjectRow],
    commit_seq: i64,
    (deadline, stopped): Until,
) -> Result<BTreeSet<String>, KernelError> {
    let (descriptors, evidence) = published_ids(decisions.iter())?;
    let (tip, (owed, digests)) = store.preview(Instant::now() + READ_WAIT, |preview| {
        let mut owed = false;
        for id in &descriptors {
            let state = preview.object_state(id)?;
            owed |= state.is_some_and(|state| is_live(&state.object));
        }
        let mut digests = BTreeSet::new();
        for id in &evidence {
            if let Some(standing) = preview.evidence_standing(id)? {
                owed |= standing.retirable;
                digests.insert(standing.artifact_digest);
            }
        }
        Ok((owed, digests))
    })?;
    if owed {
        let intent = CommitIntent {
            producer: PRODUCER.to_owned(),
            operation_key: format!("claims:{commit_seq}@{tip}"),
            request_digest: identity_digest(evidence.join("\u{1f}").as_bytes()),
            actor: "daemon".to_owned(),
            cause: "erased record retirement".to_owned(),
        };
        let budget = EvalBudget::new(Some(deadline), Arc::default());
        store.commit_with_cancellable_wait(&budget, stopped, intent, false, |envelope| {
            retire_descriptors(envelope, &descriptors)?;
            retire_uncited_evidence(envelope, &evidence)?;
            Ok(String::new())
        })?;
    }
    Ok(digests)
}

#[cfg(test)]
mod tests {
    use host_runtime::CancelSignal;
    use tokio_util::sync::CancellationToken;

    use super::*;
    use crate::request_budget::RequestBudget;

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
                held: Arc::default(),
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

    /// Where the record behind a commit cannot be read, no start of the project says whether it was erased, so each goes.
    /// Those of another project stay. The lock of the held repeats is poisoned here, as a holder that panicked leaves it:
    /// the erase stands, so its clear goes past that.
    #[test]
    fn an_erased_record_that_cannot_be_read_takes_each_start_of_its_project() {
        let dir = tempfile::tempdir().unwrap();
        let kernel = KernelStore::open(dir.path().join("kernel")).unwrap();
        let project = ProjectBinding::new(dir.path());
        let waiting = WaitingMessages {
            store: None,
            gate: Arc::default(),
            held: Arc::default(),
        };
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
}
