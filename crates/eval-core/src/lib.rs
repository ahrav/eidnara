//! Functions take values and return values; the runner shell owns processes,
//! stores, clocks, and paths.

#![forbid(unsafe_code)]

/// An identifier or name that is empty or whitespace names nothing.
pub(crate) fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// Variant names and fields are the message; callers match on the variant.
macro_rules! debug_display {
    ($($error:ty),*) => {$(
        impl std::fmt::Display for $error {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                std::fmt::Debug::fmt(self, f)
            }
        }
        impl std::error::Error for $error {}
    )*};
}

mod access;
mod anchor;
mod answer;
mod campaign;
mod capture;
mod cassette;
mod ceiling;
mod censoring;
mod census;
mod checkpoint;
mod claim;
mod compare;
mod compare_report;
pub mod decimal;
mod eligibility;
mod event;
mod failure_class;
mod fault;
mod generator;
mod governance;
mod growth;
mod identity;
mod injection;
mod judge;
mod ledger;
mod manifest;
mod markers;
mod occurrence;
mod pairs;
mod qualification;
mod reducer;
mod render;
mod report;
mod residue;
mod scale;
mod shrink;
mod stale;
mod statistics;
mod stream;
mod task;
mod witness;

pub use access::{AccessError, AccessRecord, MemoryRead, MemoryWrite, WriteKey, excludes};
pub use anchor::{
    ANCHOR_CORPUS_DIGEST_PROTOCOL, ANCHOR_CORPUS_SCHEMA, ANCHOR_ENTRY_DIGEST_PROTOCOL,
    Affordability, AnchorCorpus, AnchorEntry, AnchorError, ClassifiedControl, Contamination,
    ControlRefused, ControlVerdict, CutoffAudit, CutoffRefused, Family, InsufficiencyProof,
    InsufficiencyRefused, NoRepositoryControl, PILOT_COMPOSITION, PairAccounting, Preparation,
    ProviderProfile, RealHistorySettings, RealHistorySkip, RealHistoryUnsupported,
    RepositoryComparison, SettingsRefused, TIME_STUDY_TASKS, TimeStudyRefused, anchor_set,
    classify_control, future_answers, time_study,
};
pub use campaign::{
    Approval, Ceilings, DisabledReason, Envelope, EnvelopeExceeded, PrefixRebill, ProfileError,
    RUN_PROFILE_DIGEST_PROTOCOL, RUN_PROFILE_SCHEMA, Resource, RunProfile, SampleError,
    SampleLedger, SampleRecord, Scale, SkipReason, TaskBudgets, TaskUsage, Terminal, TerminalRates,
    UnsupportedReason, parse_run_profile,
};
pub use capture::{CAPTURE_CONFIG_KEY, CaptureDeclaration, CaptureSwitch, WriteKeyScheme};
pub use cassette::{
    BACKEND_COVERED_FIELDS, BackendRecord, Boundary, CASSETTE_GENERATOR_VERSION, CASSETTE_SCHEMA,
    COVERED_FIELDS_VERSION, Cassette, CassetteError, CassetteFile, CassetteMiss, Entry, Location,
    Lookup, MissClass, OPENCODE_COVERED_FIELDS, OPENCODE_HEADER_ALLOWLIST, OpenCodeRequest,
    canonical_decimal_f64, request_digest,
};
pub use ceiling::{CeilingDeclaration, CeilingError, CeilingKind, parse_ceiling_declaration};
pub use censoring::{
    Attempt, BoundMethod, Counter, FailureRate, LatencySummary, P99_MIN_RUNS, PassK, PassKBounds,
    Percentile, PercentileBound, pass_k,
};
pub use census::{
    Construction, EvaluatedSurface, HintBounds, Reachability, SURFACE1_HINT_BOUNDS,
    SURFACE1_STAGES, Surface1Stage,
};
pub use checkpoint::{
    AGING_REPORT_SCHEMA, AGING_RESULT_DIGEST_PROTOCOL, AgingReport, AgingReportError,
    CHECKPOINT_DIGEST_PROTOCOL, Checkpoint, CheckpointRefused, ConstructionKind, Death, Descriptor,
    Divergence, GUARD_DIGEST_PROTOCOL, GenerationState, GuardComparison, HistoricalRows,
    LIVE_DIGEST_PROTOCOL, LiveRows, PrefixRefused, ProjectionConstruction, ProjectionRows,
    QuiescenceReceipt, Reopened, RestoreRefused, Segment, StateSnapshot, StoreFamily,
    StoreIntegrity, StoreQuiescence, TombstoneReason, Unenumerated, WalCheckpoint, WindowDeaths,
    WorkCounter, historical_diff, live_digest, parse_aging_report,
};
pub use claim::{
    AnchorRole, AnchorSet, AnchorTask, AnchorVerdict, ClaimClass, ClaimDerivation,
    TransferCriterion, UnmetClause, WorldProvenance, derive_claim_class,
};
pub use compare::*;
pub use compare_report::*;
pub use eligibility::*;
pub use event::*;
pub use failure_class::{
    Cell, Delivery, DurableState, FAILURE_CLASS_TABLE_DIGEST, FAILURE_CLASS_TABLE_PROTOCOL,
    FailureClass, Outcome, Slice, cells, classify, serialize_table, table_digest,
};
pub use fault::{
    APPLICATION_CRASH, ArtifactDeletionFaultKind, ArtifactGcFaultKind, ArtifactIngestFaultKind,
    BarrierReceipt, BarrierRefused, BatchFaultKind, CoverageRefused, CutCoverage,
    DispatchFaultKind, Effect, EffectLedger, EffectOutcome, EffectRefused, EffectState,
    EpisodeRefused, Expected, ExpectedRefusal, FAULT_REPORT_SCHEMA, FaultAction, FaultEpisode,
    FaultProfile, FaultReport, FaultReportError, FaultScope, Heal, HealthyCore, KillLabel, Lane,
    LaneProgress, LivenessRefused, LivenessReport, MaterializationFaultKind, PublicationFaultKind,
    RecordedRefusal, RestoreFaultKind, SIGKILL, SearchEpisodeFault, TEST_BINARY_CHILD,
    cut_receipts, parse_fault_report, validate_episodes,
};
pub use generator::*;
pub use governance::{ArmError, ArmRecord, GovernanceArms, HistoryPolicy, pair_set_digest};
pub use growth::{
    CampaignResources, GROWTH_REPORT_SCHEMA, GrowthBounds, GrowthContract, GrowthLedger,
    GrowthMode, GrowthRefused, GrowthReport, GrowthReportError, HeadroomSample, IsolationRefused,
    MixIncomplete, Operation, QuiescenceProgress, ResourceSample, ReviewerQuota, StoreBytes,
    SwarmMix, digests_match_serial, isolated, parse_growth_report,
};
pub use identity::{
    BUILD_PROTOCOL, BinaryDigest, BuildRecord, IdentityError, RUN_ID_PROTOCOL, RunIdentity,
    eval_run_id, zero_bytes_sha256,
};
pub use injection::{
    AxisValue, Carrier, INJECTION_CANARY_PROTOCOL, InjectionCase, InjectionError,
    InjectionObservation, InjectionScore, LaterSession, SideEffect, StageValue, TaskSet,
    plan_injection_cases, score_injection,
};
pub use judge::{
    ARM_IDENTIFICATION_CEILING_PERCENT, ARM_TOKENS, BlindedPrompt, BlindingRefused,
    CALIBRATION_DIGEST_PROTOCOL, CalibrationRefused, CalibrationSet, HUMAN_SAMPLE_FLOOR_PERCENT,
    HUMAN_SAMPLE_MIN_PAIRS, JUDGE_SCHEMA, JudgeCall, JudgeIdentity, JudgeRefused, LIVE_REPLAYABLE,
    LIVE_SETTINGS_DIGEST_PROTOCOL, LIVE_SLICE_SCHEMA, LiveSettings, LiveSettingsRefused,
    LiveSliceRefused, LiveSliceReport, LiveTask, LiveTaskReport, Order, Pair as JudgedPair,
    PairJudgment, PermutationCheck, PermutationRefused, Preference, RESIDUAL_REPORT_SCHEMA,
    RUBRIC_DIGEST_PROTOCOL, RawVerdict, ResidualRefused, ResidualReport, Rubric, SamplingPlan,
    blind, judge_pairs, live_slice,
};
pub use ledger::{
    CHAIN_STAGES, ChainStage, Completed, Evidence, Ledger, LedgerError,
    MAX_CANDIDATES_PER_STAGE_OBSERVATION, Observation, Presence, Required, Stage, StageKind,
    StageVerdict,
};
pub use manifest::{
    ArmRates, Attestation, CLAIM_BOUNDARY_EXCLUSIONS, CLAIM_BOUNDARY_SCHEMA, ClaimBoundary,
    ComponentVersions, Cut, CutOutcome, CutReceipt, DROPPED_FIELDS, ExecutionMode, Ingestion,
    MANIFEST_DIGEST_PROTOCOL, MANIFEST_SCHEMA, Manifest, ManifestError, MemoryReviewerModelCalls,
    REQUIRED_FIELDS, RecencyBaseline, ResourceLimits, RunStatus, TokenizerProfile,
    is_canonical_decimal, parse_capture_declaration, parse_manifest,
};
pub use markers::*;
pub use occurrence::*;
pub use pairs::{
    ArmKind, Baseline, BaselineContrast, BaselineFailure, BaselineVerdict,
    NATURAL_FRESH_ENTITY_TAG, PAIRING_POLICY_VERSION, Pair, PairError, PairSet, PairSetInput,
    RECENCY_BASELINE_VERSION, StopCondition, Suite, Task, TaskRole, check_recency_baseline,
    compile_pair_set, recency_bound,
};
pub use qualification::{
    ACTIVE_WINDOW, BacklogSample, Case, CaseResult, DIRTY_SOURCE_SUFFIX, Environment,
    FAKE_MODEL_LATENCY_MS, GateFailure, HostShortfall, LineageViolation, MESSAGE_TOKENS, OutageRun,
    OutageSchedule, Phase, Publication, QUALIFICATION_SEED, QualificationReport, RawRange,
    Repetition, Shape, StoreObservation, WITNESSES, WitnessRun, audit_lineage, catalog,
    check_witness_runs, frozen_arrival,
};
pub use reducer::*;
pub use render::*;
pub use report::{
    CampaignGates, Claims, Established, GatedBlocks, PREFIX_REBILL_KEY, ReportError, ReportOutcome,
    SUITE_B_REPORT_SCHEMA, SuiteBReport, Suppression, parse_report, reachability_of,
};
pub use residue::{
    CLOCK_FIELD_KEEP_ALLOWLIST, ObservationSchema, ResidueEntry, ResidueError, Rule, SemanticTrace,
    TRACE_DIGEST_PROTOCOL, is_clock_named, is_never_kept,
};
pub use scale::{
    ArtifactIdentity, BoundaryState, CohortManifest, DriverIdentity, Flatness, Histogram,
    HistogramBucket, HostManifest, MIN_RATIO_SESSIONS, OpenLoopCounts, PassOutcome, PassRow,
    RATIO_GATE, RATIO_REPLICATES, RatioClaim, RatioWithheld, RefusalRate, RefusalReason,
    SCALE_REPORT_SCHEMA, ScaleHarness, ScaleInputs, ScaleReport, ScaleReportError, ScaleTier,
    SessionSummary, StageSummary, StateSummary, TierRatio, TierSummary, WindowCohort, WindowMix,
    bucket_index, bucket_upper_bound, parse_pass_row, parse_scale_report,
};
pub use shrink::{
    CandidateRecord, CandidateVerdict, Element, FailurePredicate, History,
    MAX_OUTSTANDING_REPLAY_EFFECTS, MAX_REPLAY_ATTEMPTS, Minimality, NotEstablishedReason, Oracle,
    OracleRefused, PredicateRefused, ReplayEffects, ReplayOutcome, ReplayRefused, ReplayRequest,
    SCENARIO_DIGEST_PROTOCOL, SHRINK_REPORT_SCHEMA, Scenario, ShrinkRefused, ShrinkReport,
    ShrinkReportError, Transformation, UnknownReason, WitnessClass, classify_replay,
    parse_shrink_report, shrink,
};
pub use stale::{
    ACKNOWLEDGEMENT, Arms, Block, CaptureError, FactPair, FactTurn, FactWorld, Grade, HistoryAt,
    M1_PLACEHOLDER, MAX_SUBJECTS, McNemar, McNemarError, PRECEDENCE_SENTENCE, PartText,
    STALE_CAPTURE_SCHEMA, STALE_EXPORT_SCHEMA, STALE_WORLD_SCHEMA, SegmentTiers, ServedSpan,
    StaleCapture, StaleDelivery, StaleExport, StalePair, Unlocatable, carries, export_capture,
    fact_world, grade, locate, mcnemar, merge_exports, with_parts,
};
pub use statistics::{
    ANALYSIS_FAMILY_SCHEMA, Analysis, AnalysisFamily, ArmResult, BlockedReason, CampaignProfile,
    CensorReason, ClusterKey, ClusteringUnit, FrozenFamily, GATE_ENDPOINTS, GateVerdict, Gates,
    ICC_THRESHOLD, ITEM_COUNT_THRESHOLD, IccPilot, Interval, IntervalMethod, IntervalOutcome,
    IntervalWithheld, LivenessBounds, MAX_BOOTSTRAP_DRAWS, MAX_BOOTSTRAP_REPLICATES,
    MIN_BOOTSTRAP_REPLICATES, MultiplicityCorrection, PAIR_TABLE_DIGEST_PROTOCOL, PAIRED_ARMS,
    PairCounts, PairOutcome, PairedReport, PilotObservation, ProfileRates, Ratio, StatisticsError,
    StoppingRule, analyze, arm_miss_asymmetry, cluster_bootstrap_interval, intraclass_correlation,
    pair_table_digest, parse_analysis_family, parse_campaign_profile, run_icc_pilot,
};
pub use stream::*;
pub use task::{
    AdequacyEvidence, AdequacyRefused, AdmissionRefused, AgentTrace, Canary, CanaryVerdict,
    ContainmentRefused, ContainmentReport, Files, GeneratedTask, HIDDEN_TEST_PREFIX, HiddenOutcome,
    HiddenResults, HiddenTest, SuiteDAdmission, TASK_DIGEST_PROTOCOL, TASK_GENERATOR_VERSION,
    TASK_MANIFEST, TASK_SCHEMA, TOOL_OUTPUT_ENV, TOOL_SCRIPT, TaskCorpus, TaskError, WrongFix,
    check_adequacy, generate_tasks, hidden_terminal, observe_agent, task_terminal,
};
pub use witness::{
    Generation, MultiplicityRecipe, OriginalFailure, WITNESS_DIGEST_PROTOCOL, WITNESS_SCHEMA,
    WitnessError, WitnessPackage, parse_witness, residue_drift,
};
