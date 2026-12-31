//! Semantic kernel: the durable store that owns its own SQLite connections,
//! fences every write against the lease epoch, and exposes commit envelopes,
//! admission, CAS artifacts, scope algebra, and backup as one API.

#![forbid(unsafe_code)]

pub mod sqlite_runtime;

mod admission;
mod anchor;
mod anchor_write;
pub mod applicability;
mod backup;
mod cas;
mod claim_causality;
mod claim_facts;
mod commit_read;
mod commit_record;
pub mod commit_refusal;
mod consumer_obligations;
mod current_input;
mod durable_fs;
mod eligibility;
mod envelope;
mod evidence_holder;
mod evidence_liveness;
mod facts;
mod local_file;
mod memory_reviewer_hold;
mod object_write;
pub(crate) mod open;
mod outbox;
mod pooled;
mod redaction;
mod retention;
mod review_acceptance;
mod review_staging;
pub mod schema;
mod scope;
mod slice;
mod snapshot_read;
mod source_descriptor;
mod source_export;
mod source_hold;
pub mod source_identity;
mod use_outcome;
pub mod write_observer;

pub use admission::{
    AdmissionDecision, AdmissionDomainSpec, AdmissionEvent, AdmissionRequest, ChunkDecision,
    ChunkRow, DecisionContent, Disposition, DisputeReporter, EffectiveMaturity, EgressCandidate,
    EgressSnapshot, Evaluation, EvaluationInputs, EventKind, MatchingCandidate, MatchingDecisions,
    Maturity, Outcome, POLICY_REVISION, PriorDecision, ScopeListSlot, ScopeTermFilter,
    ScopesThatCanMatch, ServedClass, ServedRow, ServingPosition, SourceClass, Surface,
    SurfaceVisibility, TaintClass, VisibilityRow, VisibleAsOf, VisibleChunk, VisibleRow,
    WalkBounds, evaluate_admission, served_visibility_row, surface_visibility,
};
pub use anchor::{
    ANCHOR_CAPTURE_SCHEMA, AnchorCapture, AnchorCondition, AnchorDecodeError, AnchorEvaluation,
    AnchorKind, AnchorRowSpec, ContextDependency, GitCondition, PatchIdCapture, QueryContext,
    encode_anchor_captures, evaluate_non_git,
};
pub use anchor_write::{
    ANCHOR_INSERT_KIND, AnchorSpec, AnchorValidationError, AnchorValue, AnchorWriteOutcome,
    validate_anchor, validate_anchor_row,
};
#[cfg(all(target_os = "linux", feature = "test-support"))]
pub use backup::filesystem_is_unsafe_for_test;
#[cfg(all(target_os = "macos", feature = "test-support"))]
pub use backup::filesystem_name_is_unsafe_for_test;
pub use backup::{BackupManifest, BackupRequest};
#[cfg(feature = "test-support")]
pub use backup::{
    RestoreFault, RestorePhase, owner_is_current_for_test, restore_marker_is_valid_for_test,
    sensitivity_bearing_tables_for_test, verify_backup_with_deadline_for_test,
};
/// Seat h418's second prototype switch (research alone): whether a collection looks at each object under one read of the store and takes to the writer only those that the read shows no live row for. `0` is off, `1` is on, and `2`, which stands, takes the word of the variable `H418_LOOK_FIRST` of the environment, where `1` is on and anything else, or no word, is off: the default branch's behaviour.
pub static H418_LOOK_FIRST: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);
pub use cas::ENDED_ARTIFACTS_BYTES_BOUND;
pub use cas::{
    ARTIFACT_DELETION_SOURCE_KIND, ArtifactDeletionIdentity, ArtifactDeletionKind,
    ArtifactDeletionRequest, ArtifactDeletionResult, ArtifactDestination, ArtifactEgressFacts,
    ArtifactEligibility, ArtifactError, ArtifactErrorKind, ArtifactGcResult, ArtifactHandle,
    ArtifactIngestRequest, BarrierConsumerStatus, DeletionBarrierStatus, EligibilityDeniedReason,
    MAX_PAYLOAD_BYTES, MAX_TEXT_FIELD_BYTES, ProviderEgress, exact_text_refusal,
    is_forgotten_address,
};
#[cfg(feature = "test-support")]
pub use cas::{
    ArtifactDeletionFault, ArtifactDeletionHook, ArtifactGcFault, ArtifactIngestFault,
    ArtifactIngestHook, ArtifactStorageStep,
};
pub use cas::{HARNESS_CAPTURE_RETENTION_CLASS, MEMORY_REVIEWER_CAPTURE_RETENTION_CLASS};
pub use claim_causality::{
    CLAIM_CAUSALITY_DETAIL_VERSION, CLAIM_CAUSALITY_KIND, CausalClass, CausalEvidence,
    CausalOperation, CausalReading, CausalRecord, ClaimCausalityError, ClaimCausalityOutcome,
    ClaimCausalityRequest, DERIVED_FROM_DEPENDENCY_KIND, MAX_DERIVATION_PARENTS, ParentReference,
    UnknownReason,
};
pub use claim_facts::{
    AdmissionFacts, ClaimDecisionFacts, ClaimFactBounds, ClaimFacts, ClaimFactsError,
    ClaimFactsSnapshot, ClaimOccurrence, ClaimStanding, DecisionStanding, ExcludedRepresentation,
    MAX_CLAIM_OBJECT_ID_BYTES, RepresentationExclusion, ServedFacts, ServedStanding,
    SupportingApproval,
};
pub use commit_read::{
    CommitPage, CommitPageBounds, CommitReadError, CommitReadIncarnation, CommitReadRequest,
    CommitReadTarget, CommitSpan, CompleteCommit, IdentifiedCommitReadTarget, PageEnd,
};
pub use consumer_obligations::{ConsumerObligation, ConsumerObligationError};
pub use current_input::{
    CurrentInputDescriptor, CurrentInputExpectation, CurrentInputGuard, EligibilityBinding,
    StaleCurrentInput, StaleInput,
};
#[cfg(feature = "test-support")]
pub use durable_fs::last_synced_directory_for_test;
pub use eligibility::{
    EligibilityBatch, EligibilityCandidate, EligibilityVerdict, MAX_ELIGIBILITY_CANDIDATES,
    MAX_ELIGIBILITY_OBJECT_ID_BYTES, ProjectScope, SelectedOccurrence, SurfaceEligibilityBatch,
    SurfaceEligibilityWithClaims, SurfaceVerdict,
};
pub use envelope::{
    AlignmentProjectionSpec, CommitIntent, CommitReceipt, DependentObservationQuery, DomainSpec,
    Envelope, KnownAsOf, LoggedCommit, OPERATOR_REDACTION_PLACEHOLDER, ObjectRow, ObjectState,
    Preview, ProjectDecisionCount, ProjectRevision, RemediationTarget, RepositoryProvenance,
    Sensitivity, StagingCandidateRow, StagingCandidateSpec, SupersessionPredecessor,
    SupersessionPredecessors, SupersessionRow, TokenCheck, TokenConflict,
};
pub use evidence_liveness::{EvidenceLiveness, EvidenceLivenessError, MAX_EVIDENCE_LIVENESS_IDS};
pub use facts::{ArtifactBudgetFacts, KernelFacts, MAIN_FILE_WARN_BYTES, OutboxLag};
pub use local_file::{
    CaptureExpiry, LOCAL_FILE_DETAIL_VERSION, LOCAL_FILE_KIND, LOCAL_FILE_SOURCE_KIND,
    LocalFileCapture, LocalFileCaptureRequest, LocalFileDetail, MAX_EXPIRED_CAPTURES_PER_CALL,
    local_file_capture_id,
};
pub use memory_reviewer_hold::{
    ActiveReviewHold, HeldEvidence, MAX_ACTIVE_MEMORY_REVIEWER_HOLDS_PER_HOST,
    MAX_ACTIVE_MEMORY_REVIEWER_HOLDS_PER_PROJECT, MAX_MEMORY_REVIEWER_HOLD_REFERENCES,
    MAX_RUN_BUFFER_BYTES, MEMORY_REVIEWER_EXECUTION_HOLD_KIND, MEMORY_REVIEWER_REVIEW_HOLD_KIND,
    MemoryReviewerHold, MemoryReviewerHoldBinding, MemoryReviewerHoldError, MemoryReviewerHoldKind,
    MemoryReviewerHoldRefusal, REVIEW_EXPIRY_MAX_MS, RunBufferMap, RunBufferRefusal,
    SealedReviewProposal,
};
#[cfg(feature = "test-support")]
pub use open::{ClassificationChange, OpenPhase};
pub use open::{
    KernelError, KernelStore, kernel_baseline_digest, reads_within, store_refused_by_its_record,
};
pub use outbox::{ConsumerAbandonment, ConsumerTipSnapshot, OutboxEntry, OutboxPruneResult};
pub use redaction::is_clean_identity;
pub use retention::{
    STAGING_DELETE_BATCH_RUNS, STAGING_RETENTION_MS, StagingMaintenanceResult, StagingTerminalState,
};
pub use review_acceptance::{
    ACCEPTED_OBJECT_ID_PREFIX, ACCEPTED_SOURCE_KIND, AcceptanceError, AcceptanceOutcome,
    AcceptanceRefusal, AdmittedState, ProposalAcceptance, SETTLEMENT_PRODUCER, SETTLEMENT_VERSION,
    Settlement, SettlementEffect,
};
pub use review_staging::{
    ByteRange, CanonicalTarget, EvidenceReference, ExtractedFact, MAX_FACT_SPANS,
    MAX_REVIEW_DEPENDENCIES_BYTES, MAX_REVIEW_FACTS, MAX_REVIEW_IDENTITY_BYTES,
    MAX_REVIEW_LIMITATIONS, MAX_REVIEW_PAYLOAD_BYTES, MAX_REVIEW_REFERENCE_SOURCES,
    MAX_REVIEW_REFERENCES, MAX_REVIEW_TEXT_BYTES, ManifestReference, PolicyDependencies,
    ProposalAction, ProposalTarget, ProvisionalResultIdentity, REVIEW_DEPENDENCIES_VERSION,
    REVIEW_PAYLOAD_VERSION, REVIEW_PROPOSAL_KIND, REVIEW_QUEUE_LIFETIME_MS, REVIEW_SUBJECT_KIND,
    REVIEW_WITNESS_KIND, ReviewBinding, ReviewDependencies, ReviewLifecycle, ReviewOwner,
    ReviewPayload, ReviewProposal, ReviewQuestionTemplate, ReviewReadError, ReviewReadRefusal,
    ReviewStageError, ReviewStageRefusal, ReviewStagedReference, ReviewStagedRow,
    ReviewStagingSpec, ReviewSubject, SourceDependency, SourceSpan, SubjectOrigin,
    TRANSIENT_DIGEST, Uncertainty, provisional_result_identity,
};
pub use scope::{
    CanonicalScope, Dimension, GraphOracle, MatchOutcome, ScopeFormError, ScopeMatchContext,
    ScopeSpec, ScopeTermSpec, ScopeTermsError, ScopeWriteOutcome, TermValue, UnknownGraph,
    VersionSpec, coerce_version, is_lower_hex_oid, scope_equivalent, scope_matches, scope_overlaps,
    scope_subsumes,
};
pub use slice::{
    ALIGNMENT_DEPENDENCY_KIND, APPROVAL_REVOKE_KIND, AlignmentRebuild, AlignmentRow,
    AlignmentSnapshot, DECISION_CHANGE_KINDS, DECISION_CORRECT_KIND, DECISION_EVENT_APPEND_KIND,
    DECISION_INSERT_KIND, DECISION_RETIRE_KIND, DecisionAttribution, DecisionEventOutcome,
    DecisionEventPayload, DecisionEventSpec, DecisionPage, DecisionPayload, DecisionRow,
    DecisionSpec, DecisionWriteOutcome, EvidenceStanding, LINKED_EVENT_WINDOW, LinkedEvidence,
    OPERATOR_REMEDIATION_KIND, ObservationDependencySpec, ObservationPayload, ObservationRow,
    ObservationSpec, ObservationWriteOutcome, PagedDecision, PayloadScan, RetirementOutcome,
    SliceSnapshot, StoredDecision,
};
pub use snapshot_read::SnapshotRead;
pub use source_descriptor::{
    CitingDescriptor, LiveDescriptor, LiveDescriptorPage, MAX_DESCRIPTORS_PER_COMMIT,
    SOURCE_DESCRIPTOR_DETAIL_VERSION, SOURCE_DESCRIPTOR_KIND, SourceDescriptorDetail,
    SourceDescriptorError, SourceDescriptorOutcome, SourceDescriptorPolicy,
    SourceDescriptorRequest, TOOL_OUTCOME_VERSION, ToolOutcome, ToolStatus, check_outcome,
    descriptor_object_id,
};
pub use source_export::{
    ExportWindow, PageBound, SourceCursor, SourceExportError, SourcePage, SourcePageBounds,
    SourcePageCharge, SourceRow,
};
#[cfg(feature = "test-support")]
pub use source_hold::SourceHoldCheckPhase;
pub use source_hold::{
    HeldCursor, HeldDescriptor, HeldPage, MAX_ACTIVE_SOURCE_HOLDS_PER_CONSUMER,
    MAX_SOURCE_HOLD_LIFETIME_MS, SourceHold, SourceHoldAdmission, SourceHoldBinding,
    SourceHoldBounds, SourceHoldError, SourceHoldInvalidity,
};
pub use use_outcome::{
    MAX_EXPIRED_USE_OUTCOMES_PER_CALL, ServedCounts, ServedSession, SessionRole,
    USE_OUTCOME_RETENTION_CLASS, USE_OUTCOME_RETENTION_MS, UseOutcomeExpiry, UseOutcomeRecord,
    UseOutcomeServe, UseOutcomeSpec, served_set_digest, use_outcome_id,
};

/// `Connection::execute` and `Connection::query_row` prepare their statement
/// on every call; these run the same statement through the connection's
/// prepared-statement cache instead.
pub(crate) trait CachedSql {
    fn execute_cached<P: rusqlite::Params>(&self, sql: &str, params: P) -> rusqlite::Result<usize>;

    fn query_row_cached<T, P, F>(&self, sql: &str, params: P, f: F) -> rusqlite::Result<T>
    where
        P: rusqlite::Params,
        F: FnOnce(&rusqlite::Row<'_>) -> rusqlite::Result<T>;
}

impl CachedSql for rusqlite::Connection {
    fn execute_cached<P: rusqlite::Params>(&self, sql: &str, params: P) -> rusqlite::Result<usize> {
        self.prepare_cached(sql)?.execute(params)
    }

    fn query_row_cached<T, P, F>(&self, sql: &str, params: P, f: F) -> rusqlite::Result<T>
    where
        P: rusqlite::Params,
        F: FnOnce(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    {
        self.prepare_cached(sql)?.query_row(params, f)
    }
}

/// A constraint violation is permanent and a lock wait is retryable, so collapsing both into `Io` would make either untreatable.
/// An error of the corrupt class answers `Io` as every other unnamed code does, and is noted by [`note_corrupt`], as [`commit_refusal`] notes a storage error.
pub(crate) fn map_sqlite(error: rusqlite::Error) -> KernelError {
    note_corrupt(&error);
    commit_refusal::note(&error);
    let rusqlite::Error::SqliteFailure(failure, _) = &error else {
        return KernelError::Io;
    };
    match failure.code {
        rusqlite::ffi::ErrorCode::OperationInterrupted => KernelError::Deadline,
        rusqlite::ffi::ErrorCode::ConstraintViolation => KernelError::Conflict,
        rusqlite::ffi::ErrorCode::DatabaseBusy | rusqlite::ffi::ErrorCode::DatabaseLocked => {
            KernelError::Busy
        }
        _ => KernelError::Io,
    }
}

/// Notes an engine error of the corrupt class, and no other, for the calling thread, so that the pooled connection it
/// met is replaced before a later use. A site that answers an engine error in a type of its own calls this first, and
/// [`commit_refusal::note`] too where an intent commit runs it.
pub(crate) fn note_corrupt(error: &rusqlite::Error) {
    use rusqlite::ffi::ErrorCode;
    if let Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) = error.sqlite_error_code() {
        pooled::note_corrupt_class();
    }
}

/// The mapping of a site that answers `Io` for every engine error, a lock wait among them: it notes what
/// [`map_sqlite`] notes. A new statement takes [`map_sqlite`], unless the read it serves documents `Io` for that
/// failure or has a mapping of its own.
pub(crate) fn map_sqlite_to_io(error: rusqlite::Error) -> KernelError {
    note_corrupt(&error);
    commit_refusal::note(&error);
    KernelError::Io
}

/// Wall-clock milliseconds since the Unix epoch, saturating rather than failing so
/// a clock before the epoch cannot abort a durable write.
fn current_time_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| i64::try_from(duration.as_millis()).unwrap_or(i64::MAX))
        .map_or(0, |now| now.saturating_add(wall_clock_step_ms()))
}

/// The milliseconds a test has stepped the wall clock by through [`test_clock::step`], which
/// every kernel timestamp and expiry adds to the system clock; zero in a build without
/// `test-support`. A caller that judges its own deadlines against kernel expiries adds the
/// same step, so both are judged on one clock.
pub fn wall_clock_step_ms() -> i64 {
    #[cfg(feature = "test-support")]
    return test_clock::offset_ms();
    #[cfg(not(feature = "test-support"))]
    0
}

/// A step of the wall clock every kernel timestamp and expiry reads, while monotonic time keeps
/// its pace: what a host suspend, an NTP correction, or an operator's clock change does to a
/// running process. The step is process-wide, so a test binary that steps it runs those tests
/// serially.
#[cfg(feature = "test-support")]
pub mod test_clock {
    use std::sync::atomic::{AtomicI64, Ordering};

    static OFFSET_MS: AtomicI64 = AtomicI64::new(0);

    /// Moves the wall clock by `step_ms`; a negative step moves it back.
    pub fn step(step_ms: i64) {
        OFFSET_MS.fetch_add(step_ms, Ordering::SeqCst);
    }

    /// The sum of every step so far, in milliseconds.
    pub(crate) fn offset_ms() -> i64 {
        OFFSET_MS.load(Ordering::SeqCst)
    }
}

/// Admits a decision's object id and lineage as an earlier build did, up to the redaction scan's 512 KiB, for a
/// test that holds a store that build wrote; only a build with `test-support` can admit them.
pub mod earlier_build_ids {
    #[cfg(feature = "test-support")]
    use std::cell::Cell;

    #[cfg(feature = "test-support")]
    thread_local! {
        static ADMITTED: Cell<bool> = const { Cell::new(false) };
    }

    /// Runs `write` on this thread with each decision's object id and lineage admitted as an earlier build
    /// admitted them.
    #[cfg(feature = "test-support")]
    pub fn admit<T>(write: impl FnOnce() -> T) -> T {
        struct Restore(bool);
        impl Drop for Restore {
            fn drop(&mut self) {
                ADMITTED.with(|admitted| admitted.set(self.0));
            }
        }
        let _restore = Restore(ADMITTED.with(|admitted| admitted.replace(true)));
        write()
    }

    /// Whether `admit` runs on this thread; never in a build without `test-support`.
    pub(crate) fn admitted() -> bool {
        #[cfg(feature = "test-support")]
        return ADMITTED.with(Cell::get);
        #[cfg(not(feature = "test-support"))]
        false
    }
}
