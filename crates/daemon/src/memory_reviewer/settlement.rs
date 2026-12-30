//! Settlement of one MemoryReviewer run across the Kernel and Memory Store, and the read that follows it.
//!
//! Settlement copies the run's attempt terminals out of the Memory Store, releases that read, and derives the unknown-disclosure scalar before anything else; an unknown attempt or a truncated disclosure permits only a content-free terminal. It then revalidates the full disclosed union through the Kernel at the current clock, stages and seals the proposal at the provisional identity the run reserved and moves retention from the execution hold to a review hold, all in one Kernel envelope, and only then completes the task lease and receipt in the Memory Store's fenced transaction. That completion is the store's to decide: a receipt cancelled before it, or completed at or after its run deadline, records `cancelled` or `expired` in place of whatever the run produced, and settlement reads the receipt back to report what was recorded. A receipt that another generation already owns writes nothing, so a late worker's staged result stays private: fenced before or after its hold transfer, the row keeps its original queue deadline and expires there, and the loser releases the review hold it transferred. Completed staging is not selection.
//!
//! Reads follow the same copy-then-enter order in reverse: the completed receipt is copied and the Memory Store released before the Kernel is entered; the Kernel row must match every selected field and both incarnations; the review hold must be live; and every disclosed input is revalidated before content is returned. Completion never freezes eligibility.

use kernel::{
    ArtifactDestination, EvidenceReference, KernelStore, MemoryReviewerHold,
    MemoryReviewerHoldBinding, MemoryReviewerHoldError, MemoryReviewerHoldKind,
    MemoryReviewerHoldRefusal, PolicyDependencies, REVIEW_EXPIRY_MAX_MS, ReviewBinding,
    ReviewDependencies, ReviewOwner, ReviewPayload, ReviewProposal, ReviewReadError,
    ReviewReadRefusal, ReviewStageError, ReviewStageRefusal, ReviewStagedReference,
    ReviewStagedRow, ReviewStagingSpec, StagingTerminalState, provisional_result_identity,
};
use memory_store::memory_reviewer_ledger::{
    AbstainReason, MAX_RECEIPT_PAGE, MemoryReviewerAttempt, MemoryReviewerAttemptTerminal,
    MemoryReviewerReceipt, MemoryReviewerReceiptTerminal, ReceiptCompletion, ResultSelection,
};
use memory_store::{LeaseCompleteOutcome, MemoryStore};

use super::broker::{EvidenceBroker, HeldUnder, QuestionTemplate, RefusalCode, check_render};
use super::dependencies::{self, Revalidation, Verdict};

/// Producer recorded on settled proposals.
pub const SETTLEMENT_PRODUCER: &str = "memory_reviewer-settlement";

/// The task lease the settling worker holds. The completion id is derived from the job and generation, so a retried settlement replays instead of completing twice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskClaim {
    pub claim_id: String,
    pub worker_instance: String,
    pub slot: i64,
}

/// What the run produced: a proposal to publish, the model's own decision not to conclude, a run that spent its rounds or requests without concluding, or a run the broker refused before the model saw its subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunResult {
    Proposal(Box<ReviewProposal>),
    Declined,
    Exhausted,
    Refused(RefusalCode),
}

/// How one settlement ended in the Memory Store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled {
    /// The completed receipt selects this staged proposal.
    Published(ReviewStagedReference),
    /// A content-free abstention completed the receipt.
    Abstained(AbstainReason),
    /// An attempt's outcome is unknown; the receipt records that and nothing publishes.
    Unknown,
    /// The receipt was cancelled before this completion; the Memory Store recorded that in place of what the run produced.
    Cancelled,
    /// The completion came at or after the run deadline; the Memory Store recorded that in place of what the run produced.
    Expired,
}

/// Why a settlement wrote no completion. Nothing here carries proposal content.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SettlementError {
    /// The receipt is not in progress at this generation under this claim; another generation owns the job.
    #[error("fenced")]
    Fenced,
    /// A different proposal already occupies the provisional identity.
    #[error("conflicting_content")]
    ConflictingContent,
    /// The staging binding names another project or job than the run's hold; nothing was staged.
    #[error("binding_mismatch")]
    BindingMismatch,
    /// The Kernel refused the staging or hold transfer for a reason other than conflict.
    #[error("kernel {0}")]
    Kernel(String),
    #[error("store {0}")]
    Store(String),
}

/// Everything settlement needs beyond the broker: both stores, the job's review binding, the worker's claim, and the ledger clock.
pub struct Settlement<'a> {
    pub store: &'a KernelStore,
    pub ledger: &'a MemoryStore,
    /// The Memory Store project the job, receipt, and attempt rows live under: the authority key, which is not the Kernel project digest the hold and binding are scoped by.
    pub project: &'a str,
    /// The job's staging binding, owned by the run's job in the run's project; its owner is replaced by the proposal owner for this generation.
    pub binding: &'a ReviewBinding,
    pub claim: &'a TaskClaim,
    pub now_ms: &'a (dyn Fn() -> i64 + Sync),
    /// Runs after the Kernel work and before the Memory Store completion, so a test can interleave a takeover in the crash window between the two stores.
    #[cfg(any(test, feature = "test-support"))]
    pub before_completion_for_test: Option<&'a dyn Fn()>,
}

struct Opened {
    attempts: Vec<MemoryReviewerAttempt>,
    now: i64,
    review: MemoryReviewerHoldBinding,
    recovered: Option<MemoryReviewerHold>,
}

impl Settlement<'_> {
    /// Settles one run. The broker is the run's own; its binding names the job, generation, execution hold, and incarnations.
    pub fn settle(
        &self,
        broker: &EvidenceBroker,
        result: RunResult,
    ) -> Result<Settled, SettlementError> {
        let run = &broker.binding().hold;
        let Opened {
            attempts,
            now,
            review,
            recovered,
        } = self.open(broker)?;
        // Q8 and Q27: the staged proposal carries the job's immutable queue deadline. Selection never moves it; a selected result is read against its selection time and its live review hold.
        let queue_deadline_at = self
            .ledger
            .lookup_memory_reviewer_job(self.project, &run.subject)
            .map_err(store)?
            .ok_or(SettlementError::Fenced)?
            .queue_deadline_ms;
        let content_free = |completion: ContentFree| {
            self.complete_without_content(
                broker,
                completion,
                recovered.as_ref().map(|hold| (&review, hold)),
            )
        };
        if disclosure_unknown(&attempts) || broker.ledger.is_uncertain() {
            return content_free(ContentFree::Unknown);
        }
        if broker.ledger.is_partial() {
            return content_free(ContentFree::Abstained(AbstainReason::PartialDisclosure));
        }
        let proposal = match result {
            RunResult::Declined => {
                return content_free(ContentFree::Abstained(AbstainReason::ModelDeclined));
            }
            RunResult::Exhausted => {
                return content_free(ContentFree::Abstained(AbstainReason::BudgetExhausted));
            }
            RunResult::Refused(code) => {
                return match Verdict::from_refusal(code) {
                    Verdict::Abstain(reason) => content_free(ContentFree::Abstained(reason)),
                    Verdict::Store(error) => Err(SettlementError::Store(error)),
                };
            }
            RunResult::Proposal(proposal) => proposal,
        };
        let held_under = match &recovered {
            Some(hold) => HeldUnder::Review {
                hold,
                binding: &review,
            },
            None => HeldUnder::Execution(broker.binding()),
        };
        let disclosed = match self.revalidate_union(broker, held_under, now) {
            Ok(disclosed) => disclosed,
            Err(Verdict::Abstain(reason)) => {
                return content_free(ContentFree::Abstained(reason));
            }
            Err(Verdict::Store(error)) => return Err(SettlementError::Store(error)),
        };
        let payload = match bind_dependencies(broker, *proposal, &disclosed) {
            Ok(payload) => payload,
            Err(reason) => return content_free(ContentFree::Abstained(reason)),
        };
        // The record joins the row to the completed marker whose response it is; a proposal with no completed marker at this generation is not a response the ledger accounts for.
        let Some(record) = dependencies::record(broker, &attempts, run.generation)
            .map_err(SettlementError::Store)?
        else {
            return content_free(ContentFree::Abstained(AbstainReason::ExpectationChanged));
        };
        let (reference, review_hold) = match recovered {
            Some(hold) => (
                self.stage(run, queue_deadline_at, payload, record, now)?.0,
                hold,
            ),
            None => {
                self.stage_with_retention(broker, &review, queue_deadline_at, payload, record, now)?
            }
        };
        self.publish(run, &review, &review_hold, reference)
    }

    /// Adopts the durable result a lost run of this generation left behind, without its broker, aliases, or transcript. The sealed row at the provisional identity is revalidated from its dependency record under the review hold the lost run transferred, or under this run's execution hold when it had not; an admissible result publishes exactly as a live settlement would, and a result that no longer stands abstains on the reason revalidation names. With no sealed row the receipt completes `unknown`: the markers that brought the caller here prove a request left the host, and a failed or cancelled marker's transcript is as gone as an unterminated one's, so none of them admits continuing. No model request is made on any path.
    pub fn adopt(&self, broker: &EvidenceBroker) -> Result<Settled, SettlementError> {
        let run = &broker.binding().hold;
        let Opened {
            attempts,
            now,
            review,
            recovered,
        } = self.open(broker)?;
        let content_free = |completion: ContentFree| {
            self.complete_without_content(
                broker,
                completion,
                recovered.as_ref().map(|hold| (&review, hold)),
            )
        };
        if disclosure_unknown(&attempts) {
            return content_free(ContentFree::Unknown);
        }
        let Some(reference) = self
            .store
            .sealed_review_reference(&review.subject)
            .map_err(kernel)?
        else {
            return content_free(ContentFree::Unknown);
        };
        let binding = proposal_binding(self.binding, run);
        let row = match self.store.read_review_input(&reference, &binding, now) {
            Ok(row) => row,
            Err(ReviewReadError::Refused(_)) => {
                return content_free(ContentFree::Abstained(AbstainReason::ExpectationChanged));
            }
            Err(error) => return Err(kernel(error)),
        };
        // Retention still on the execution side belongs to a hold this run acquired or recovered, which may cover nothing: the lost run's hold grew as it read, and a released one was replaced empty. The disclosed inputs are extended onto it first, so the revalidation below judges coverage the way the live run's did and a retired input refuses through the same path.
        if recovered.is_none() {
            // No hold at all: the execution cutoff passed before this run could acquire one and retention never reached a review hold, so the inputs the row was judged on are unprotected and the result cannot be published within its budget.
            if broker.binding().hold_id.is_empty() {
                return content_free(ContentFree::Abstained(AbstainReason::BudgetExhausted));
            }
            let ReviewPayload::Proposal(proposal) = &row.payload else {
                return content_free(ContentFree::Abstained(AbstainReason::ExpectationChanged));
            };
            let disclosed: Vec<String> = proposal
                .policy_dependencies
                .disclosed_inputs
                .iter()
                .map(|input| input.evidence_id.clone())
                .collect();
            if let Err(error) =
                self.store
                    .extend_execution_hold(&broker.binding().hold_id, run, &disclosed)
            {
                return match Verdict::from_hold(error) {
                    Verdict::Abstain(reason) => content_free(ContentFree::Abstained(reason)),
                    Verdict::Store(error) => Err(SettlementError::Store(error)),
                };
            }
        }
        let hold = match &recovered {
            Some(hold) => HeldUnder::Review {
                hold,
                binding: &review,
            },
            None => HeldUnder::Execution(broker.binding()),
        };
        let revalidation = Revalidation {
            store: self.store,
            run,
            job_binding: self.binding,
            hold,
            destination: broker.binding().destination,
            now,
            staged_at: now,
        };
        match dependencies::revalidate(&revalidation, &reference, &row, &attempts) {
            Ok(_) => {}
            Err(Verdict::Abstain(reason)) => {
                return content_free(ContentFree::Abstained(reason));
            }
            Err(Verdict::Store(error)) => return Err(SettlementError::Store(error)),
        }
        let review_hold = match recovered {
            Some(hold) => hold,
            None => self.transfer_retention(broker, &review, row.lifecycle.created_at)?,
        };
        self.publish(run, &review, &review_hold, reference)
    }

    /// The state every settlement path opens on: the receipt copied, the binding checked against the run, the attempts at this job, the clock, and the review-hold binding at the generation's provisional identity with the hold when retention already moved there. A settlement retried after its Kernel envelope committed finds retention on the review hold, and every later check runs under that hold instead of the released execution hold.
    fn open(&self, broker: &EvidenceBroker) -> Result<Opened, SettlementError> {
        let run = &broker.binding().hold;
        self.copy_receipt(run)?;
        // The binding's project and job must be the run's own: the row is staged under this binding's scope and lineage, and only that job's receipt may select it.
        if self.binding.project_digest != run.project_digest
            || !matches!(&self.binding.owner, ReviewOwner::Job { job_id } if *job_id == run.subject)
        {
            return Err(SettlementError::BindingMismatch);
        }
        let attempts = self
            .ledger
            .list_memory_reviewer_attempts(self.project, &run.subject)
            .map_err(store)?;
        let now = (self.now_ms)();
        let identity = provisional_result_identity(&run.subject, run.generation);
        let review = MemoryReviewerHoldBinding {
            subject: identity.candidate_id,
            ..run.clone()
        };
        let recovered = self
            .store
            .lookup_review_hold(&review, now)
            .map_err(kernel)?;
        Ok(Opened {
            attempts,
            now,
            review,
            recovered,
        })
    }

    /// The Memory Store's fenced completion selecting `reference`. A fenced completion means another generation owns the receipt: the staged row stays private, and the retention this generation moved to review is released so a losing result holds nothing past its own settlement. A completion the store recorded as cancelled or expired selected nothing either, and releases the same hold.
    fn publish(
        &self,
        run: &MemoryReviewerHoldBinding,
        review: &MemoryReviewerHoldBinding,
        review_hold: &MemoryReviewerHold,
        reference: ReviewStagedReference,
    ) -> Result<Settled, SettlementError> {
        let selection = ResultSelection {
            candidate_id: reference.candidate_id.clone(),
            payload_digest: reference.payload_digest.clone(),
            project_digest: run.project_digest.clone(),
        };
        match self.complete(run, ReceiptCompletion::Complete(selection))? {
            // The completion id proves this claim completed the receipt, not what it recorded: a replay may have selected other content, and the store may have recorded a cancellation or the deadline instead of the selection.
            LeaseCompleteOutcome::Applied { .. } | LeaseCompleteOutcome::Replayed { .. } => {
                // A terminal that is not this reference means the hold protects a row nothing selects. A read-back that failed decided nothing: the receipt may select this row, readers need the hold to reach it, and a retry is fenced by the terminal, so the hold stays.
                let settled = self.recorded(run, Some(reference));
                if !matches!(
                    settled,
                    Ok(Settled::Published(_)) | Err(SettlementError::Store(_))
                ) {
                    self.release_review_hold(run, review, review_hold);
                }
                settled
            }
            LeaseCompleteOutcome::Conflict { kind } => {
                if !conflict_ends_claim(kind) {
                    return Err(retry_later(kind));
                }
                self.release_review_hold(run, review, review_hold);
                Err(SettlementError::Fenced)
            }
        }
    }

    /// What the receipt records once this run's completion id has completed it, by this write or an earlier one. A selection must be this generation's `published` reference; any other content at a publication, or content where a content-free terminal was reported, conflicts. `cancelled` and `expired` are the store's own terminals and stand whatever the run produced.
    fn recorded(
        &self,
        run: &MemoryReviewerHoldBinding,
        published: Option<ReviewStagedReference>,
    ) -> Result<Settled, SettlementError> {
        let receipt = self
            .ledger
            .lookup_memory_reviewer_receipt(self.project, &run.subject)
            .map_err(store)?
            .ok_or(SettlementError::ConflictingContent)?;
        let selects = |reference: &ReviewStagedReference| {
            receipt
                .selected
                .as_ref()
                .is_some_and(|(generation, selection)| {
                    *generation == run.generation
                        && selection.candidate_id == reference.candidate_id
                        && selection.payload_digest == reference.payload_digest
                })
        };
        match (receipt.terminal, receipt.abstained_reason, published) {
            (Some(MemoryReviewerReceiptTerminal::Complete), _, Some(reference))
                if selects(&reference) =>
            {
                Ok(Settled::Published(reference))
            }
            (Some(MemoryReviewerReceiptTerminal::Abstained), Some(reason), None) => {
                Ok(Settled::Abstained(reason))
            }
            (Some(MemoryReviewerReceiptTerminal::Unknown), _, None) => Ok(Settled::Unknown),
            (Some(MemoryReviewerReceiptTerminal::Cancelled), _, _) => Ok(Settled::Cancelled),
            (Some(MemoryReviewerReceiptTerminal::Expired), _, _) => Ok(Settled::Expired),
            _ => Err(SettlementError::ConflictingContent),
        }
    }

    /// The receipt must be in progress at the run's generation under the worker's claim and bound to the run's incarnations.
    fn copy_receipt(&self, run: &MemoryReviewerHoldBinding) -> Result<(), SettlementError> {
        let receipt = self
            .ledger
            .lookup_memory_reviewer_receipt(self.project, &run.subject)
            .map_err(store)?
            .ok_or(SettlementError::Fenced)?;
        if receipt.terminal.is_some()
            || receipt.generation != run.generation
            || receipt.claim_id != self.claim.claim_id
            || receipt.kernel_incarnation_id != run.kernel_incarnation
            || receipt.database_incarnation_id != run.memstore_incarnation
        {
            return Err(SettlementError::Fenced);
        }
        Ok(())
    }

    /// A content-free completion: the receipt records the terminal, then the hold that still protects the run's evidence is released on that trusted terminal. Nothing is staged.
    fn complete_without_content(
        &self,
        broker: &EvidenceBroker,
        completion: ContentFree,
        recovered: Option<(&MemoryReviewerHoldBinding, &MemoryReviewerHold)>,
    ) -> Result<Settled, SettlementError> {
        let run = &broker.binding().hold;
        let completion = match completion {
            ContentFree::Unknown => ReceiptCompletion::Unknown,
            ContentFree::Abstained(reason) => ReceiptCompletion::Abstained(reason),
        };
        let settled = match self.complete(run, completion)? {
            // The completion id is the run's, whatever it recorded: a replay reports the reason the earlier write recorded, and the store's own cancelled or expired terminal stands over what the run derived. Any of those is a trusted terminal to release retention on; recorded content is not.
            LeaseCompleteOutcome::Applied { .. } | LeaseCompleteOutcome::Replayed { .. } => {
                self.recorded(run, None)?
            }
            // Another generation owns the receipt: this one can never complete, so the review hold it had moved retention to is released as the publication path does. Its execution hold ends only on a trusted terminal or at the run cutoff.
            LeaseCompleteOutcome::Conflict { kind } => {
                if !conflict_ends_claim(kind) {
                    return Err(retry_later(kind));
                }
                if let Some((review, hold)) = recovered {
                    self.release_review_hold(run, review, hold);
                }
                return Err(SettlementError::Fenced);
            }
        };
        match recovered {
            Some((review, hold)) => self.release_review_hold(run, review, hold),
            None if broker.binding().hold_id.is_empty() => {}
            None => match self
                .store
                .release_execution_hold(&broker.binding().hold_id, run)
            {
                Ok(())
                | Err(MemoryReviewerHoldError::Refused(
                    MemoryReviewerHoldRefusal::Released | MemoryReviewerHoldRefusal::Expired,
                )) => {}
                Err(error) => {
                    reportln! {
                        "daemon: memory_reviewer settlement could not release execution hold for {}/{} generation {}: {error}",
                        self.project, run.subject, run.generation
                    }
                }
            },
        }
        Ok(settled)
    }

    fn release_review_hold(
        &self,
        run: &MemoryReviewerHoldBinding,
        review: &MemoryReviewerHoldBinding,
        hold: &MemoryReviewerHold,
    ) {
        if let Err(error) = self.store.release_review_hold(&hold.hold_id, review) {
            reportln! {
                "daemon: memory_reviewer settlement could not release review hold for {}/{} generation {}: {error}",
                self.project, run.subject, run.generation
            }
        }
    }

    /// The clock is sampled at the completion itself, so Kernel work between the copy and this write never lets a lapsed lease complete on stale time.
    fn complete(
        &self,
        run: &MemoryReviewerHoldBinding,
        completion: ReceiptCompletion,
    ) -> Result<LeaseCompleteOutcome, SettlementError> {
        #[cfg(any(test, feature = "test-support"))]
        if let Some(hook) = self.before_completion_for_test {
            hook();
        }
        self.ledger
            .complete_memory_reviewer_receipt(
                self.project,
                &run.subject,
                &self.claim.claim_id,
                &format!(
                    "memory_reviewer-settlement:{}:{}",
                    run.subject, run.generation
                ),
                &self.claim.worker_instance,
                self.claim.slot,
                run.generation,
                &run.kernel_incarnation,
                &completion,
                (self.now_ms)(),
            )
            .map_err(store)
    }

    /// Every disclosed alias, cited or not, is re-judged at `now` under `hold`; the evidence ids they name are then validated as one held batch. Returns those ids, sorted.
    fn revalidate_union(
        &self,
        broker: &EvidenceBroker,
        hold: HeldUnder<'_>,
        now: i64,
    ) -> Result<Vec<String>, Verdict> {
        let mut evidence = Vec::new();
        for alias in broker.ledger.disclosed() {
            match broker.revalidate_under(self.store, alias.as_str(), now, now, hold) {
                Ok(Some(id)) => evidence.push(id),
                Ok(None) => {}
                Err(refusal) => return Err(Verdict::from_refusal(refusal.code)),
            }
        }
        evidence.sort();
        evidence.dedup();
        self.store
            .validate_held_evidence(hold.hold_id(), hold.kind(), hold.binding(), &evidence, now)
            .map_err(Verdict::from_hold)?;
        Ok(evidence)
    }

    /// Stages and seals the proposal and moves retention from the execution hold to the review hold in one Kernel envelope. A refused transfer leaves the sealed row committed, as separate staging and transfer would. A run an earlier attempt of this settlement already sealed takes [`Self::stage`]'s adoption path and its own transfer.
    fn stage_with_retention(
        &self,
        broker: &EvidenceBroker,
        review: &MemoryReviewerHoldBinding,
        queue_deadline_at: i64,
        payload: ReviewPayload,
        dependencies: ReviewDependencies,
        now: i64,
    ) -> Result<(ReviewStagedReference, MemoryReviewerHold), SettlementError> {
        let run = &broker.binding().hold;
        let spec = self.staging_spec(
            run,
            queue_deadline_at,
            payload.clone(),
            dependencies.clone(),
            now,
        );
        match self
            .store
            .stage_sealed_review_proposal(spec, &broker.binding().hold_id, run, review)
        {
            Ok(sealed) => Ok((sealed.reference, sealed.review_hold.map_err(kernel)?)),
            Err(ReviewStageError::Refused(ReviewStageRefusal::Terminal)) => {
                let (reference, created_at) =
                    self.stage(run, queue_deadline_at, payload, dependencies, now)?;
                Ok((
                    reference,
                    self.transfer_retention(broker, review, created_at)?,
                ))
            }
            Err(ReviewStageError::Refused(ReviewStageRefusal::Changed)) => {
                Err(SettlementError::ConflictingContent)
            }
            Err(error) => Err(kernel(error)),
        }
    }

    /// The staging request for this generation's proposal at its provisional identity.
    fn staging_spec(
        &self,
        run: &MemoryReviewerHoldBinding,
        queue_deadline_at: i64,
        payload: ReviewPayload,
        dependencies: ReviewDependencies,
        now: i64,
    ) -> ReviewStagingSpec {
        let identity = provisional_result_identity(&run.subject, run.generation);
        ReviewStagingSpec {
            extraction_run_id: identity.extraction_run_id,
            candidate_id: identity.candidate_id,
            producer: SETTLEMENT_PRODUCER.to_string(),
            binding: proposal_binding(self.binding, run),
            payload,
            recorded_at: now,
            queue_deadline_at,
            dependencies: Some(dependencies),
        }
    }

    /// Stages the proposal at the provisional identity and seals its run; returns the reference and the row's creation time. A row already sealed by an earlier attempt of this settlement is adopted when its bytes and its dependency record are this settlement's; different bytes or another record at the identity conflict.
    fn stage(
        &self,
        run: &MemoryReviewerHoldBinding,
        queue_deadline_at: i64,
        payload: ReviewPayload,
        dependencies: ReviewDependencies,
        now: i64,
    ) -> Result<(ReviewStagedReference, i64), SettlementError> {
        let identity = provisional_result_identity(&run.subject, run.generation);
        let binding = proposal_binding(self.binding, run);
        let staged = self.store.stage_review_input(self.staging_spec(
            run,
            queue_deadline_at,
            payload.clone(),
            dependencies.clone(),
            now,
        ));
        let reference = match staged {
            Ok(reference) => reference,
            Err(ReviewStageError::Refused(ReviewStageRefusal::Changed)) => {
                return Err(SettlementError::ConflictingContent);
            }
            Err(ReviewStageError::Refused(ReviewStageRefusal::Terminal)) => {
                // The run is already sealed: only the same bytes at the identity count as this settlement's result.
                let reference = ReviewStagedReference {
                    database_incarnation_id: run.kernel_incarnation.clone(),
                    candidate_id: identity.candidate_id.clone(),
                    payload_digest: payload.digest().map_err(kernel)?,
                };
                return match self.store.read_review_input(&reference, &binding, now) {
                    // The record is part of what this settlement staged: a row carrying another, or none, is not its result, whatever its bytes.
                    Ok(row) if row.dependencies.as_ref() != Some(&dependencies) => {
                        Err(SettlementError::ConflictingContent)
                    }
                    Ok(row) => Ok((reference, row.lifecycle.created_at)),
                    Err(ReviewReadError::Refused(ReviewReadRefusal::Changed)) => {
                        Err(SettlementError::ConflictingContent)
                    }
                    Err(error) => Err(kernel(error)),
                };
            }
            Err(other) => return Err(kernel(other)),
        };
        self.store
            .finish_staging_run(
                &identity.extraction_run_id,
                StagingTerminalState::Completed,
                now,
            )
            .map_err(kernel)?;
        let created_at = self
            .store
            .read_review_input(&reference, &binding, now)
            .map_err(kernel)?
            .lifecycle
            .created_at;
        Ok((reference, created_at))
    }

    /// One Kernel envelope moves retention from the execution hold to the review hold owned by `review`, expiring seven days after the result's creation.
    fn transfer_retention(
        &self,
        broker: &EvidenceBroker,
        review: &MemoryReviewerHoldBinding,
        created_at: i64,
    ) -> Result<MemoryReviewerHold, SettlementError> {
        let binding = broker.binding();
        self.store
            .transfer_execution_to_review(
                &binding.hold_id,
                &binding.hold,
                review,
                created_at.saturating_add(REVIEW_EXPIRY_MAX_MS),
            )
            .map_err(kernel)
    }
}

/// The ledger dates every write at or after its newest event and leaves a completion dated before that for the worker to repeat once its clock has caught up; that claim is still live. Every other conflict means this claim can never complete the receipt.
fn conflict_ends_claim(kind: &str) -> bool {
    kind != "clock_behind"
}

fn retry_later(kind: &str) -> SettlementError {
    SettlementError::Store(format!(
        "completion refused: {kind}; retry once the clock has caught up"
    ))
}

/// Q20: the marker-derived scalar. An attempt without a terminal at settlement is as unknown as one recorded unknown.
fn disclosure_unknown(attempts: &[MemoryReviewerAttempt]) -> bool {
    attempts.iter().any(|attempt| {
        matches!(
            attempt.terminal,
            None | Some((MemoryReviewerAttemptTerminal::Unknown, _))
        )
    })
}

/// The two completions settlement records without staging anything.
enum ContentFree {
    Unknown,
    Abstained(AbstainReason),
}

/// The job's binding under the proposal owner for `run`'s generation.
fn proposal_binding(job: &ReviewBinding, run: &MemoryReviewerHoldBinding) -> ReviewBinding {
    ReviewBinding {
        owner: ReviewOwner::Proposal {
            job_id: run.subject.clone(),
            generation: run.generation,
        },
        ..job.clone()
    }
}

/// The model text is render-checked, every citation must name disclosed evidence under a disclosed alias, and the policy dependencies are the broker's, never the model's. The bound payload then passes the Kernel's own payload rules, so a secret in any model-controlled field, or a shape the Kernel would refuse, abstains instead of leaving the receipt in progress behind a staging refusal no retry can pass.
fn bind_dependencies(
    broker: &EvidenceBroker,
    mut proposal: ReviewProposal,
    disclosed: &[String],
) -> Result<ReviewPayload, AbstainReason> {
    for text in proposal.new_text.iter().chain(&proposal.limitations) {
        if check_render(text.as_bytes(), None).is_err() {
            return Err(AbstainReason::Secret);
        }
    }
    let cited: Vec<&str> = proposal
        .support
        .iter()
        .chain(&proposal.contradictions)
        .map(|reference| reference.evidence_id.as_str())
        .collect();
    if cited.iter().any(|evidence_id| {
        disclosed
            .binary_search_by(|d| d.as_str().cmp(evidence_id))
            .is_err()
    }) {
        return Err(AbstainReason::UndisclosedCitation);
    }
    // A span names the alias the model saw the bytes under: it must be an alias this run disclosed, that alias must resolve to the evidence the citation names, and the offsets must lie within one range rendered under it.
    let anchored = |reference: &EvidenceReference| {
        reference.span.as_ref().is_none_or(|span| {
            broker
                .aliases
                .resolve(&span.alias)
                .ok()
                .filter(|(alias, _)| broker.ledger.covers(alias, span.start, span.end))
                .is_some_and(|(_, expectation)| {
                    expectation.evidence_id() == Some(reference.evidence_id.as_str())
                })
        })
    };
    if !proposal
        .support
        .iter()
        .chain(&proposal.contradictions)
        .all(anchored)
    {
        return Err(AbstainReason::UndisclosedCitation);
    }
    let disclosed_inputs: Vec<EvidenceReference> = disclosed
        .iter()
        .map(|evidence_id| EvidenceReference {
            evidence_id: evidence_id.clone(),
            span: None,
        })
        .collect();
    let uncited_disclosed_inputs = disclosed_inputs
        .iter()
        .filter(|input| !cited.contains(&input.evidence_id.as_str()))
        .cloned()
        .collect();
    let mut ancestry: Vec<String> = broker
        .ledger
        .union()
        .members()
        .filter_map(|member| member.owner_id.clone())
        .collect();
    ancestry.sort();
    ancestry.dedup();
    proposal.policy_dependencies = PolicyDependencies {
        question_template: proposal.policy_dependencies.question_template,
        disclosed_inputs,
        uncited_disclosed_inputs,
        ancestry,
    };
    // The Kernel's own payload rules, run here so a proposal that could never be staged completes the receipt instead of failing every retry the same way. The dependencies above are settlement's; anything else these rules reject is the model's.
    let payload = ReviewPayload::Proposal(Box::new(proposal));
    match payload.encode() {
        Err(ReviewStageRefusal::SecretDetected) => Err(AbstainReason::Secret),
        Err(ReviewStageRefusal::Invalid) => Err(AbstainReason::InvalidProposal),
        _ => Ok(payload),
    }
}

fn store(error: impl std::fmt::Display) -> SettlementError {
    SettlementError::Store(error.to_string())
}

fn kernel(error: impl std::fmt::Display) -> SettlementError {
    SettlementError::Kernel(error.to_string())
}

/// One completed job's content-free outcome, as the receipt alone reports it (Q28: an abstention lists with no Kernel row).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewOutcome {
    pub causal_identity: String,
    pub generation: u64,
    pub terminal: MemoryReviewerReceiptTerminal,
    pub abstained_reason: Option<AbstainReason>,
    /// Set when the receipt selects a result; content is read separately.
    pub selected: bool,
}

/// One bounded page of completed outcomes and the cursor for the next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewOutcomePage {
    pub outcomes: Vec<ReviewOutcome>,
    pub next: Option<String>,
}

/// A selected proposal whose every selected field and dependency passed the Kernel at the read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedProposal {
    pub reference: ReviewStagedReference,
    pub proposal: ReviewProposal,
    /// The review hold's expiry: the sole source of the review deadline.
    pub review_expires_at: i64,
}

/// Why a selected proposal was not returned. `NotSelected` covers receipts that are missing, in progress, or completed without a selection; what an acceptance answers with it besides, [`accept_selected_proposal`] says.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ReadRefusal {
    #[error("not_selected")]
    NotSelected,
    /// The receipt belongs to another Memory Store or Kernel incarnation than the live pair.
    #[error("incarnation_mismatch")]
    IncarnationMismatch,
    /// The receipt's selection and generation disagree.
    #[error("selection_mismatch")]
    SelectionMismatch,
    /// The Kernel row does not match the selected fields or is no longer readable.
    #[error("kernel {0}")]
    Kernel(ReviewReadRefusal),
    /// The review hold is gone: the review deadline passed or the hold was released or degraded.
    #[error("review_expired")]
    ReviewExpired,
    /// A disclosed input no longer passes the Kernel's checks.
    #[error("dependency {0}")]
    Dependency(RefusalCode),
    #[error("store {0}")]
    Store(String),
}

/// Completed outcomes for `project`, at most `limit` (capped at [`MAX_RECEIPT_PAGE`]), after `after`. One Memory Store read, released before return.
pub fn list_review_outcomes(
    ledger: &MemoryStore,
    project: &str,
    after: Option<&str>,
    limit: usize,
) -> Result<ReviewOutcomePage, ReadRefusal> {
    let limit = limit.clamp(1, MAX_RECEIPT_PAGE);
    let receipts = ledger
        .list_completed_memory_reviewer_receipts(project, after, limit)
        .map_err(|error| ReadRefusal::Store(error.to_string()))?;
    let next = (receipts.len() == limit)
        .then(|| {
            receipts
                .last()
                .map(|receipt| receipt.causal_identity.clone())
        })
        .flatten();
    let outcomes = receipts
        .into_iter()
        .filter_map(|receipt| {
            Some(ReviewOutcome {
                causal_identity: receipt.causal_identity,
                generation: receipt.generation,
                terminal: receipt.terminal?,
                abstained_reason: receipt.abstained_reason,
                selected: receipt.selected.is_some(),
            })
        })
        .collect();
    Ok(ReviewOutcomePage { outcomes, next })
}

/// What a reader or acceptor copies from the job's completed receipt before it enters the Kernel: the selected row's reference, the run binding the row and its holds are owned under, and the completion time the row's queue deadline is judged against.
struct CopiedSelection {
    reference: ReviewStagedReference,
    run: MemoryReviewerHoldBinding,
    selected_at: i64,
}

/// `copy_selected_receipt` copies the selection under the live Memory Store incarnation and completes all Memory Store reads before returning.
fn copy_selected_receipt(
    ledger: &MemoryStore,
    project: &str,
    causal_identity: &str,
) -> Result<CopiedSelection, ReadRefusal> {
    let receipt = lookup_receipt(ledger, project, causal_identity)?;
    let live_memstore = ledger
        .memory_reviewer_store_incarnation()
        .map_err(|error| ReadRefusal::Store(error.to_string()))?;
    copy_selection(receipt, &live_memstore, causal_identity)
}

fn lookup_receipt(
    ledger: &MemoryStore,
    project: &str,
    causal_identity: &str,
) -> Result<MemoryReviewerReceipt, ReadRefusal> {
    ledger
        .lookup_memory_reviewer_receipt(project, causal_identity)
        .map_err(|error| ReadRefusal::Store(error.to_string()))?
        .ok_or(ReadRefusal::NotSelected)
}

/// `receipt` must be complete with a selection at its own generation and provisional identity, under Memory Store incarnation `live_memstore`.
fn copy_selection(
    receipt: MemoryReviewerReceipt,
    live_memstore: &str,
    causal_identity: &str,
) -> Result<CopiedSelection, ReadRefusal> {
    let (selected_generation, selection, selected_at) =
        match (receipt.terminal, receipt.selected, receipt.completed_at_ms) {
            (
                Some(MemoryReviewerReceiptTerminal::Complete),
                Some((generation, selection)),
                Some(at),
            ) => (generation, selection, at),
            _ => return Err(ReadRefusal::NotSelected),
        };
    if receipt.database_incarnation_id != live_memstore {
        return Err(ReadRefusal::IncarnationMismatch);
    }
    if selected_generation != receipt.generation
        || selection.candidate_id
            != provisional_result_identity(causal_identity, receipt.generation).candidate_id
    {
        return Err(ReadRefusal::SelectionMismatch);
    }
    Ok(CopiedSelection {
        reference: ReviewStagedReference {
            database_incarnation_id: receipt.kernel_incarnation_id.clone(),
            candidate_id: selection.candidate_id,
            payload_digest: selection.payload_digest,
        },
        run: MemoryReviewerHoldBinding {
            project_digest: selection.project_digest,
            kernel_incarnation: receipt.kernel_incarnation_id,
            memstore_incarnation: receipt.database_incarnation_id,
            subject: causal_identity.to_string(),
            generation: receipt.generation,
        },
        selected_at,
    })
}

/// Ends the review hold of the proposal `receipt` selects, after the Kernel settled that proposal: the settlement is the decision the hold kept the evidence for, so the hold's place in the project's allowance returns at once. Returns whether a live hold was released; a hold that already ended is left as it is.
pub fn release_settled_review_hold(
    store: &KernelStore,
    receipt: MemoryReviewerReceipt,
    live_memstore: &str,
    causal_identity: &str,
    now: i64,
) -> Result<bool, String> {
    let CopiedSelection { reference, run, .. } =
        copy_selection(receipt, live_memstore, causal_identity)
            .map_err(|refusal| refusal.to_string())?;
    let review = MemoryReviewerHoldBinding {
        subject: reference.candidate_id,
        ..run
    };
    let Some(hold) = store
        .lookup_review_hold(&review, now)
        .map_err(|error| error.to_string())?
    else {
        return Ok(false);
    };
    match store.release_review_hold(&hold.hold_id, &review) {
        Ok(()) => Ok(true),
        Err(MemoryReviewerHoldError::Refused(
            MemoryReviewerHoldRefusal::Released | MemoryReviewerHoldRefusal::Expired,
        )) => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}

/// Reads the proposal the job's completed receipt selects. The proposal row carries the binding its settlement staged it under; the read requires that binding to name the selection's project digest and this job's generation as the proposal owner, and a row bound otherwise is a scope mismatch. The row's queue deadline is judged against the receipt's completion time, which the Memory Store fenced against that same deadline, so a result selected while its queue was live stays readable afterward exactly as long as its review hold is live and every disclosed input still passes local policy.
pub fn read_selected_proposal(
    store: &KernelStore,
    ledger: &MemoryStore,
    project: &str,
    causal_identity: &str,
    now: i64,
) -> Result<SelectedProposal, ReadRefusal> {
    read_selected_proposal_inner(store, ledger, project, causal_identity, now, None)
}

/// [`read_selected_proposal`] with `after_hold_lookup` run between the review-hold lookup and the evidence validation under it, so a test can end the hold inside that window.
#[cfg(any(test, feature = "test-support"))]
pub fn read_selected_proposal_with_hook_for_test(
    store: &KernelStore,
    ledger: &MemoryStore,
    project: &str,
    causal_identity: &str,
    now: i64,
    after_hold_lookup: &dyn Fn(),
) -> Result<SelectedProposal, ReadRefusal> {
    read_selected_proposal_inner(
        store,
        ledger,
        project,
        causal_identity,
        now,
        Some(after_hold_lookup),
    )
}

fn read_selected_proposal_inner(
    store: &KernelStore,
    ledger: &MemoryStore,
    project: &str,
    causal_identity: &str,
    now: i64,
    after_hold_lookup: Option<&dyn Fn()>,
) -> Result<SelectedProposal, ReadRefusal> {
    let copied = copy_selected_receipt(ledger, project, causal_identity)?;
    let attempts = ledger
        .list_memory_reviewer_attempts(project, causal_identity)
        .map_err(|error| ReadRefusal::Store(error.to_string()))?;
    // The Memory Store is released; everything below is the Kernel's.
    let CopiedSelection {
        reference,
        run,
        selected_at,
    } = copied;
    let selection_candidate = reference.candidate_id.clone();
    let refused = |error| match error {
        ReviewReadError::Refused(ReviewReadRefusal::IncarnationMismatch) => {
            ReadRefusal::IncarnationMismatch
        }
        // The row's deadline is judged against the selection time: a selection dated at or after the queue deadline is one the Memory Store could not have recorded, so it is a selection the read cannot trust.
        ReviewReadError::Refused(ReviewReadRefusal::Expired) => ReadRefusal::SelectionMismatch,
        ReviewReadError::Refused(refusal) => ReadRefusal::Kernel(refusal),
        ReviewReadError::Invalid => ReadRefusal::SelectionMismatch,
        ReviewReadError::Store(error) => ReadRefusal::Store(error.to_string()),
    };
    let row = store
        .read_selected_review_input(&reference, selected_at)
        .map_err(refused)?;
    if row.binding.project_digest != run.project_digest
        || row.binding.owner
            != (ReviewOwner::Proposal {
                job_id: run.subject.clone(),
                generation: run.generation,
            })
    {
        return Err(ReadRefusal::Kernel(ReviewReadRefusal::ScopeMismatch));
    }
    // Review rows are classified `Sensitive` by construction; a row the Kernel classifies `Secret` (including a stored class this build does not recognize) is refused as a local read rather than returned on the strength of that construction.
    if row.sensitivity == kernel::Sensitivity::Secret {
        return Err(ReadRefusal::Dependency(RefusalCode::PolicyBlocked));
    }
    let ReviewPayload::Proposal(proposal) = row.payload.clone() else {
        return Err(ReadRefusal::Kernel(ReviewReadRefusal::DecodeRefused));
    };
    let review = MemoryReviewerHoldBinding {
        subject: selection_candidate,
        ..run.clone()
    };
    let hold = store
        .lookup_review_hold(&review, now)
        .map_err(|error| match error {
            MemoryReviewerHoldError::Store(error) => ReadRefusal::Store(error.to_string()),
            MemoryReviewerHoldError::Refused(_) => ReadRefusal::ReviewExpired,
        })?
        .ok_or(ReadRefusal::ReviewExpired)?;
    if let Some(hook) = after_hold_lookup {
        hook();
    }
    // Every persisted member, cited or not, is revalidated for a local reader from the row's own record: kind, revision, owner, owner revision, scope, and current egress, with the run's broker long gone.
    let job_binding = ReviewBinding {
        owner: ReviewOwner::Job {
            job_id: causal_identity.to_string(),
        },
        ..row.binding.clone()
    };
    let revalidation = Revalidation {
        store,
        run: &run,
        job_binding: &job_binding,
        hold: HeldUnder::Review {
            hold: &hold,
            binding: &review,
        },
        destination: ArtifactDestination::Local,
        now,
        staged_at: selected_at,
    };
    if let Err(verdict) = dependencies::revalidate(&revalidation, &reference, &row, &attempts) {
        // Every member is judged under the hold, so a hold that ended after the lookup above refuses through the members. That is the same review expiry the lookup would have reported a moment later (it excludes released, purge-degraded, and expired holds alike), and it is reported as such rather than as the member refusal it surfaced through.
        if let Verdict::Abstain(_) = &verdict {
            match store.validate_held_evidence(
                &hold.hold_id,
                MemoryReviewerHoldKind::Review,
                &review,
                &[],
                now,
            ) {
                Err(MemoryReviewerHoldError::Refused(
                    MemoryReviewerHoldRefusal::Missing
                    | MemoryReviewerHoldRefusal::Released
                    | MemoryReviewerHoldRefusal::PurgeDegraded
                    | MemoryReviewerHoldRefusal::Expired,
                )) => return Err(ReadRefusal::ReviewExpired),
                Err(MemoryReviewerHoldError::Store(error)) => {
                    return Err(ReadRefusal::Store(error.to_string()));
                }
                Ok(_) | Err(MemoryReviewerHoldError::Refused(_)) => {}
            }
        }
        return Err(match verdict {
            Verdict::Abstain(AbstainReason::OwnerSensitive) => {
                ReadRefusal::Dependency(RefusalCode::PolicyBlocked)
            }
            Verdict::Abstain(AbstainReason::WrongScope) => {
                ReadRefusal::Dependency(RefusalCode::Scope)
            }
            Verdict::Abstain(_) => ReadRefusal::Dependency(RefusalCode::ExpectationChanged),
            Verdict::Store(error) => ReadRefusal::Store(error),
        });
    }
    Ok(SelectedProposal {
        reference,
        proposal: *proposal,
        review_expires_at: hold.expires_at,
    })
}

/// Producer of the caller intent an acceptance commits under; the caller's own key is scoped under its project and job.
const ACCEPTANCE_PRODUCER: &str = "eidnara-daemon/review-accept";

/// Why an acceptance was neither applied nor replayed: the receipt refused as it refuses a read, or the Kernel refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcceptRefusal {
    Receipt(ReadRefusal),
    Kernel(kernel::AcceptanceRefusal),
}

/// How long an acceptance waits for a Kernel reader each time it asks whether the settled memory was erased.
const ERASE_READ_BUDGET: std::time::Duration = std::time::Duration::from_secs(5);

/// Whether the memory that the selected proposal's settlement wrote was erased since. Both names come from the job's receipt and none from the caller, so each failure is the store's.
fn settled_memory_erased(
    store: &KernelStore,
    run: &MemoryReviewerHoldBinding,
    selected: &ReviewStagedReference,
) -> Result<bool, AcceptRefusal> {
    let budget = kernel::applicability::EvalBudget::new(
        Some(std::time::Instant::now() + ERASE_READ_BUDGET),
        Default::default(),
    );
    store
        .settled_memory_remediated(&budget, run, selected)
        .map_err(|error| AcceptRefusal::Receipt(ReadRefusal::Store(error.to_string())))
}

/// The template an acceptance names: the one the proposal was written under, which the selected row records. A settled proposal replays before any revision is compared, so a row the Kernel refuses to read names the fact-set template. A read the store fails is the acceptance's store refusal, which a caller retries.
fn accepted_template(
    selected: Result<ReviewStagedRow, ReviewReadError>,
) -> Result<QuestionTemplate, AcceptRefusal> {
    Ok(match selected {
        Ok(row) => match row.payload {
            ReviewPayload::Proposal(proposal) => {
                QuestionTemplate::of_staged(proposal.policy_dependencies.question_template)
            }
            _ => QuestionTemplate::ExtractedFacts,
        },
        Err(ReviewReadError::Store(error)) => {
            return Err(AcceptRefusal::Receipt(ReadRefusal::Store(
                error.to_string(),
            )));
        }
        Err(ReviewReadError::Refused(_) | ReviewReadError::Invalid) => {
            QuestionTemplate::ExtractedFacts
        }
    })
}

/// Accepts the proposal the job's completed `receipt` selects, the copy the caller read from the Memory Store and released before this call. `expected` names the Kernel and Memory Store incarnations the acceptance runs under; a receipt bound to a different incarnation yields `IncarnationMismatch`, no receipt yields `NotSelected`, a receipt that selects another proposal than `read`, the reference the caller's `review.read` returned, yields `NotSelected` before the Kernel's acceptance runs, and that acceptance refuses `Unavailable` before reading anything else when the Kernel's live incarnation is not the expected one. Behind an erase of the memory that the selected proposal's settlement wrote, every call yields `NotSelected`, or `Store` where the Kernel cannot tell or cannot record it: the Kernel is asked for that before `read` is compared, so neither answer tells whether `read`, whose digest covers the erased text, is the selected reference. It is asked once more behind every acceptance that did not write the settlement itself, a refusal of a proposal that was never settled among them, since an erase can commit while the call waits for the writer; a restore in between that brings back a store without the erase brings back the text, and the settlement is answered. The Kernel replays an existing settlement for its own target before checking the review hold, queue deadline, or payload; otherwise, it applies the selected proposal at `target` in one envelope. Creates use the project's scope, `project:<digest>`. The caller intent's identity is the run's project digest, the job's causal identity, and the digest of `operation_key`; reusing the key for a different target causes a conflict.
pub fn accept_selected_proposal(
    store: &KernelStore,
    receipt: Option<MemoryReviewerReceipt>,
    expected: (&str, &str),
    causal_identity: &str,
    operation_key: &str,
    read: &ReviewStagedReference,
    target: &kernel::ProposalTarget,
) -> Result<kernel::AcceptanceOutcome, AcceptRefusal> {
    let (live_kernel, live_memstore) = expected;
    let CopiedSelection {
        reference,
        run,
        selected_at,
    } = receipt
        .ok_or(ReadRefusal::NotSelected)
        .and_then(|receipt| copy_selection(receipt, live_memstore, causal_identity))
        .map_err(AcceptRefusal::Receipt)?;
    if run.kernel_incarnation != live_kernel {
        return Err(AcceptRefusal::Receipt(ReadRefusal::IncarnationMismatch));
    }
    let erased = settled_memory_erased(store, &run, &reference)?;
    if erased || *read != reference {
        return Err(AcceptRefusal::Receipt(ReadRefusal::NotSelected));
    }
    let scope_id = format!("project:{}", run.project_digest);
    let question = accepted_template(store.read_selected_review_input(&reference, selected_at))?;
    let acceptance = kernel::ProposalAcceptance {
        intent: caller_intent(&run, causal_identity, operation_key, target),
        run,
        proposal: reference,
        selected_at,
        target: target.clone(),
        question_template_revision: question.revision(),
        scope_id: Some(scope_id),
    };
    // Asked inside the settlement's own commit, so no archive comes between the question and the write.
    let digest = &acceptance.run.project_digest;
    let admits = |envelope: &kernel::Envelope<'_>| {
        let error = kernel::KernelError::AdmissionPolicy;
        crate::kernel_routes::archive::refuse_write(envelope, digest, error)
    };
    let accepted = store.accept_review_proposal(&acceptance, admits);
    let applied = matches!(&accepted, Ok(outcome) if !outcome.replayed);
    if !applied && settled_memory_erased(store, &acceptance.run, &acceptance.proposal)? {
        return Err(AcceptRefusal::Receipt(ReadRefusal::NotSelected));
    }
    accepted.map_err(|error| match error {
        kernel::AcceptanceError::Refused(refusal) => AcceptRefusal::Kernel(refusal),
        kernel::AcceptanceError::Store(error) => {
            AcceptRefusal::Receipt(ReadRefusal::Store(error.to_string()))
        }
    })
}

/// The caller's commit intent: its identity is hex text only, the run's project digest, the job's causal identity, and the SHA-256 of the caller's key, since the Kernel refuses an identity in which its secret scanner finds a match; the request digest covers the causal identity and target.
fn caller_intent(
    run: &MemoryReviewerHoldBinding,
    causal_identity: &str,
    operation_key: &str,
    target: &kernel::ProposalTarget,
) -> kernel::CommitIntent {
    use sha2::Digest;
    let request = serde_json::json!({
        "causal_identity": causal_identity,
        "target": target,
    })
    .to_string();
    kernel::CommitIntent {
        producer: ACCEPTANCE_PRODUCER.to_string(),
        operation_key: format!(
            "{}#{causal_identity}#{:x}",
            run.project_digest,
            sha2::Sha256::digest(operation_key.as_bytes())
        ),
        request_digest: format!("{:x}", sha2::Sha256::digest(request.as_bytes())),
        actor: "memory-reviewer".to_string(),
        cause: "explicit acceptance".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A store failure of the selected row's read is the acceptance's store refusal, so the caller retries; a row the Kernel refuses to read names the fact-set template, under which a settled proposal replays.
    #[test]
    fn a_store_failure_reading_the_selected_row_refuses_the_acceptance_as_a_store_failure() {
        let failed = accepted_template(Err(ReviewReadError::Store(kernel::KernelError::Busy)));
        assert!(
            matches!(failed, Err(AcceptRefusal::Receipt(ReadRefusal::Store(_)))),
            "{failed:?}"
        );
        for refusal in [ReviewReadRefusal::Missing, ReviewReadRefusal::Expired] {
            assert_eq!(
                accepted_template(Err(ReviewReadError::Refused(refusal))).ok(),
                Some(QuestionTemplate::ExtractedFacts)
            );
        }
    }

    /// The caller intent's identity carries the run's project digest, the causal identity, and the key's digest as hex, whatever bytes the key holds, so a key or project the Kernel's secret scanner would match cannot make it `invalid`; two keys yield two identities and one key yields one.
    #[test]
    fn the_caller_intent_identity_is_hex_whatever_the_key_and_project_hold() {
        let run = MemoryReviewerHoldBinding {
            project_digest: "a".repeat(64),
            kernel_incarnation: "b".repeat(32),
            memstore_incarnation: "c".repeat(32),
            subject: "d".repeat(64),
            generation: 1,
        };
        let target = kernel::ProposalTarget::StagedCandidate {
            candidate_id: "cand-1".to_string(),
        };
        let identity = |key: &str| caller_intent(&run, &run.subject, key, &target).operation_key;
        let hex = |text: &str| text.bytes().all(|byte| byte.is_ascii_hexdigit());
        for key in ["caller-1", "AKIAQ7RSTUVWXYZ23456", &"k".repeat(128)] {
            let identity = identity(key);
            let parts: Vec<&str> = identity.split('#').collect();
            assert_eq!(parts.len(), 3, "{identity}");
            assert_eq!(parts[0], run.project_digest);
            assert_eq!(parts[1], run.subject);
            assert!(parts[2].len() == 64 && hex(parts[2]), "{identity}");
            assert!(!identity.contains(key), "{identity}");
        }
        assert_eq!(identity("caller-1"), identity("caller-1"));
        assert_ne!(identity("caller-1"), identity("caller-2"));
        let other_target = kernel::ProposalTarget::StagedCandidate {
            candidate_id: "cand-2".to_string(),
        };
        assert_ne!(
            caller_intent(&run, &run.subject, "caller-1", &target).request_digest,
            caller_intent(&run, &run.subject, "caller-1", &other_target).request_digest
        );
    }
}
