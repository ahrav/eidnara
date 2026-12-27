//! The erase of one record's text: which rows make the record, and what of it stands outside them behind the commit.
//!
//! `docs/host-wire-protocol.md` states the operation, its refusals and its answers in Section 7.16.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use kernel::applicability::EvalBudget;
use kernel::source_identity::identity_digest;
use kernel::{
    CommitIntent, Envelope, KernelError, KernelStore, ObjectRow, ObjectState, RemediationTarget,
    SupersessionPredecessor, SupersessionPredecessors, forgotten_artifact_address,
};
use serde_json::{Value, json};

use super::commit::{caller_target, names_bound_project, scoped_object_state};
use super::project::{ProjectBinding, ScopeFilter};
use crate::attestation_verifier::attest::Identity;
use crate::claim_sources::{CLAIM_CONSUMER, published_ids};
use crate::harness_sources::retire_descriptors;
use crate::memory_capture::{STATEMENT_DOMAIN_ID, approving_statement};
use crate::search_replacement::selection::residue::built_from;

const PRODUCER: &str = "eidnara-daemon/kernel-erase";
/// How long each read behind the commit waits for a reader, also where the request's deadline has passed: the commit
/// stands, and its answer needs them.
const READ_WAIT: Duration = Duration::from_secs(5);

/// The decisions whose chain starts at one first id, as `kernel.chain` walks it.
#[derive(Default)]
struct Record {
    /// Oldest first; each passed the bound project's scope test.
    revisions: Vec<ObjectRow>,
    /// The other decisions that hold a revision's text: the statement records on whose approval one was admitted, and
    /// the verifier's attestations of one.
    copies: Vec<ObjectRow>,
    /// The first ids of the records merged or folded into this one, and of the one it was merged or folded into.
    joined: BTreeSet<String>,
}

/// The decision a caller may name in an erase. A statement record is refused as a row of the daemon's own domains is:
/// it goes with the memory it approves.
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
            let revision = target(envelope, filter, &id)?.object;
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
            let mut copies: Vec<_> = approving_statement(envelope, &id)?.into_iter().collect();
            if let Some(commit) = envelope.anchored_commit(&id)? {
                let attestation = envelope.object_state(&Identity::of(&id, &commit).object_id)?;
                copies.extend(attestation.map(|state| state.object));
            }
            for copy in copies {
                if !record.copies.contains(&copy) {
                    scoped_object_state(envelope, filter, &copy.object_id)?;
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
    data_home: Option<&Path>,
    deadline: Instant,
) -> Result<Value, KernelError> {
    let (_, record) = store.preview(Instant::now() + READ_WAIT, |preview| {
        Record::read(preview, &mut ScopeFilter::new(project), object_id)
    })?;
    // The claim consumer's checkpoint is read ahead of the artifacts: behind it the consumer publishes nothing more of
    // the record. Read the other way round, a late publication could land between the two.
    let budget = EvalBudget::new(Some(Instant::now() + READ_WAIT), Arc::default());
    let consumer = store
        .capture_consumer_tip_within_budget(&budget, CLAIM_CONSUMER)
        .ok();
    let passed = consumer.as_ref().is_some_and(|read| {
        let written = commit_seq..=read.target.through_commit;
        (read.consumer_checkpoint).is_none_or(|checkpoint| written.contains(&checkpoint))
    });
    // The artifacts are asked ahead of the projection's files: a build whose snapshot holds one of them pins it until
    // its own files stand. The checkpoint comes behind the commits of this step.
    let (artifacts_gone, clean_from) =
        clear_claims(store, &record, commit_seq, deadline).unwrap_or((false, commit_seq));
    let log_is_empty = store.checkpoint_truncate(deadline) == Ok(true);
    let projection_is_clean = data_home
        .zip(consumer)
        .is_some_and(|(home, read)| built_from(home, &read, clean_from).unwrap_or(false));
    let cause = if !projection_is_clean {
        "search_projection"
    } else if !passed || !artifacts_gone {
        "claim_artifacts"
    } else if !log_is_empty {
        "write_ahead_log"
    } else {
        // Each fact of `done` holds, so no later call has to ask for an artifact by its address. Where rows are
        // overwritten, the log holds them as they were until it is emptied once more.
        match forget_addresses(store, &record, commit_seq, deadline) {
            Ok(false) => return Ok(json!({"state": "done", "joined": record.joined})),
            Ok(true) if store.checkpoint_truncate(deadline) == Ok(true) => {
                return Ok(json!({"state": "done", "joined": record.joined}));
            }
            Ok(true) => "write_ahead_log",
            Err(_) => "claim_artifacts",
        }
    };
    Ok(json!({"state": "pending", "cause": cause, "joined": record.joined}))
}

/// Overwrites the artifact's address and length in each retired evidence row that the claim materializer published
/// from the record, and answers whether it made a commit for it. A claim's artifact holds the record's text and nothing
/// else, and an artifact's address is the SHA-256 of its bytes: the address and the length of an erased text would let
/// a holder of the store test a guess of it. Evidence of another record that names the same bytes keeps its row, and
/// the artifact with it while that evidence lives.
fn forget_addresses(
    store: &KernelStore,
    record: &Record,
    commit_seq: i64,
    deadline: Instant,
) -> Result<bool, KernelError> {
    let (_, evidence) = published_ids(record.revisions.iter().chain(&record.copies))?;
    let owed = |envelope: &Envelope<'_>| -> Result<Vec<&String>, KernelError> {
        let mut rows = Vec::new();
        for id in &evidence {
            if let Some(standing) = envelope.evidence_standing(id)?
                && !standing.live_evidence.contains(id)
                && standing.artifact_digest != forgotten_artifact_address(id)
            {
                rows.push(id);
            }
        }
        Ok(rows)
    };
    let (tip, rows) = store.preview(Instant::now() + READ_WAIT, |preview| owed(preview))?;
    if rows.is_empty() {
        return Ok(false);
    }
    let intent = CommitIntent {
        producer: PRODUCER.to_owned(),
        operation_key: format!("addresses:{commit_seq}@{tip}"),
        request_digest: identity_digest(evidence.join("\u{1f}").as_bytes()),
        actor: "daemon".to_owned(),
        cause: "erased record artifact addresses".to_owned(),
    };
    store.commit_before(deadline, intent, |envelope| {
        for id in owed(&*envelope)? {
            envelope.forget_artifact_address(id)?;
        }
        Ok(String::new())
    })?;
    Ok(true)
}

/// Retires the source descriptors and the evidence that the claim materializer published from the record, and has the
/// collector reclaim each artifact that evidence names. The flag it returns is set where each artifact that is left is
/// named by other live evidence. The number is the first commit that a clean projection can be built from: the later of
/// `commit_seq` and the last commit that ended a descriptor of the record.
fn clear_claims(
    store: &KernelStore,
    record: &Record,
    commit_seq: i64,
    deadline: Instant,
) -> Result<(bool, i64), KernelError> {
    let (descriptors, evidence) = published_ids(record.revisions.iter().chain(&record.copies))?;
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
                // A row whose address an earlier call overwrote names no artifact.
                if standing.artifact_digest != forgotten_artifact_address(id) {
                    digests.insert(standing.artifact_digest);
                }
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
        store.commit_before(deadline, intent, |envelope| {
            retire_descriptors(envelope, &descriptors)?;
            for id in &evidence {
                // Evidence that another live row cites stays, and its artifact with it.
                let standing = envelope.evidence_standing(id)?;
                if standing.is_some_and(|standing| standing.retirable) {
                    envelope.retire_evidence(id)?;
                }
            }
            Ok(String::new())
        })?;
    }
    let held: BTreeSet<String> = digests
        .into_iter()
        .filter(|digest| store.reclaim_artifact(digest, crate::now_ms(), deadline) != Ok(true))
        .collect();
    let (_, (stands, end)) = store.preview(Instant::now() + READ_WAIT, |preview| {
        let mut stands = false;
        for id in &evidence {
            stands |= preview.evidence_standing(id)?.is_some_and(|standing| {
                held.contains(&standing.artifact_digest)
                    && standing
                        .live_evidence
                        .iter()
                        .all(|id| evidence.contains(id))
            });
        }
        let mut end = commit_seq;
        for id in &descriptors {
            if let Some(state) = preview.object_state(id)? {
                end = end.max(state.object.invalidated_commit_seq.unwrap_or(i64::MAX));
            }
        }
        Ok((stands, end))
    })?;
    Ok((!stands, end))
}
