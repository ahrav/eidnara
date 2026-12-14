//! This module reads JSONC config for autonomous history_summarizer firing.
//!
//! The reader loads user and project tiers directly without a daemon config plane.
//! Every key it consumes is a [`ConfigKey`] with one [`TierClass`]: the user
//! tier sets any key; project values apply only as their class permits.
//! Model selection, memory and user-profile budgets, history_summarizer context and cache
//! TTL, unattended task schedules, docs injection, and source capture are user-only.
//! Projects may only raise the execute threshold or close the user-memory gate.
//! No environment variable supplies a configuration value.
//!
//! The summarizer chain, the admission verdict, and [`DaemonConfig::eidnara_folds`] match the
//! TypeScript plugin loader for every input the shared parity fixture
//! (`packages/opencode-plugin/src/config/__fixtures__/fold-authority-parity.json`) covers. Each
//! tier is `eidnara.jsonc`, or `eidnara.json` when no `.jsonc` file exists. The four chain keys
//! take literal model ids: a blank value, or one holding a `{env:` or `{file:` reference, is
//! excluded with a warning. An unresolved configuration keeps the last admitted tier documents,
//! or a rejected tier's settings outside `history_summarizer` and `compaction` when none was
//! admitted, and leaves folding to the host's native compaction.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use serde_json::Value;

/// `DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE` must equal the TypeScript config schema's default, because the daemon reads config without the plugin.
pub const DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE: f64 = 65.0;
/// `DEFAULT_MEMORY_BUDGET_TOKENS` must equal the TypeScript schema default of 4,000 tokens.
pub const DEFAULT_MEMORY_BUDGET_TOKENS: f64 = 4_000.0;
/// `DEFAULT_USER_PROFILE_BUDGET_TOKENS` must remain 4,000 tokens so Rust and the TypeScript renderer use the same default.
pub const DEFAULT_USER_PROFILE_BUDGET_TOKENS: f64 = 4_000.0;
/// The 90% cap reserves the final 10% of the usable window for mid-turn input growth because output capacity is already reserved.
const MAX_EXECUTE_THRESHOLD_PERCENTAGE: f64 = 90.0;
pub const MIN_HISTORY_SUMMARIZER_CHUNK_TOKENS: usize = 8_000;
pub const MAX_HISTORY_SUMMARIZER_CHUNK_TOKENS: usize = 50_000;
/// `DEFAULT_HISTORY_SUMMARIZER_CONTEXT_LIMIT_TOKENS` matches the TypeScript history_summarizer fallback when no model catalog value is available.
/// The explicit config override still wins when a binding supplies one.
pub const DEFAULT_HISTORY_SUMMARIZER_CONTEXT_LIMIT_TOKENS: usize = 128_000;
/// The auto-search defaults match the TypeScript `memory.auto_search` schema.
pub const DEFAULT_AUTO_SEARCH_SCORE_THRESHOLD: f64 = 0.6;
pub const DEFAULT_AUTO_SEARCH_MIN_PROMPT_CHARS: usize = 20;
/// The terse_text_compression defaults match the TypeScript `terse_text_compression` schema.
pub const DEFAULT_TERSE_TEXT_COMPRESSION_MIN_SIZE: usize = 500;

/// Derives the history_summarizer producer budget as 25 percent of context capacity, in tokens.
///
/// Rounds to the nearest token, then clamps the result to 8,000 through 50,000 tokens. This
/// matches the TypeScript runner.
pub fn derive_history_summarizer_chunk_tokens(context_limit_tokens: usize) -> usize {
    (((context_limit_tokens as f64) * 0.25).round() as usize).clamp(
        MIN_HISTORY_SUMMARIZER_CHUNK_TOKENS,
        MAX_HISTORY_SUMMARIZER_CHUNK_TOKENS,
    )
}

#[derive(Debug, Clone, PartialEq)]
pub struct AutoSearchConfig {
    pub enabled: bool,
    pub score_threshold: f64,
    pub min_prompt_chars: usize,
}

impl Default for AutoSearchConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            score_threshold: DEFAULT_AUTO_SEARCH_SCORE_THRESHOLD,
            min_prompt_chars: DEFAULT_AUTO_SEARCH_MIN_PROMPT_CHARS,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerseTextCompressionConfig {
    pub enabled: bool,
    pub min_size: usize,
}

impl Default for TerseTextCompressionConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            min_size: DEFAULT_TERSE_TEXT_COMPRESSION_MIN_SIZE,
        }
    }
}

/// The longest classifier reference the user tier may name: the attempt ledger records the reference as a request's model.
pub const MAX_CLASSIFIER_REF_BYTES: usize = memory_store::memory_reviewer_ledger::MAX_MODEL_BYTES;

/// What the MemoryReviewer worker does with a proposal it publishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReviewApply {
    /// The proposal waits for `review.accept`; the worker writes nothing to a memory.
    Propose,
    /// A change proposal inside the action rule lowers its target's standing, and the change can be undone: a replaced memory takes a `mark_disputed` disposition, which leaves it on explicit search as a labeled row, and a user statement a later statement replaces in part stays delivered with its line marked contested. Every other proposal writes nothing. This is the mode a user gets with the switch alone: `propose` changes nothing until a reader accepts, and a session has no such reader.
    #[default]
    Contest,
    /// The worker accepts the proposal through the Kernel acceptance path `review.accept` uses.
    Apply,
}

impl ReviewApply {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Propose => "propose",
            Self::Contest => "contest",
            Self::Apply => "apply",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        [Self::Propose, Self::Contest, Self::Apply]
            .into_iter()
            .find(|mode| mode.as_str() == value)
    }
}

/// What the switch reviews.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReviewScope {
    /// Once a session has ended (ten minutes after its last message, when a newer session starts, or when a caller drains the worker) the review model reads the session's user messages beside the statements the project delivers and names each one a message changed (`memory_reviewer::change_detection`). Stored memories are not reviewed one by one.
    #[default]
    Session,
    /// Each stored memory is reviewed when later evidence may bear on it: stage 1 decides whether it changed and the review model writes a proposal (`memory_reviewer::review_cycle`).
    Memory,
}

impl ReviewScope {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Session => "session",
            Self::Memory => "memory",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        [Self::Session, Self::Memory]
            .into_iter()
            .find(|scope| scope.as_str() == value)
    }
}

/// The user tier's MemoryReviewer switch and its settings.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MemoryReviewerConfig {
    /// User-only consent to review the project's memories with the configured model through the host's model execution, as `review` says: by default each session that ended is read beside the delivered statements and the changes a later user message makes are written; under `review: memory` or `apply: propose` the worker selects memories, sends each with its evidence, and records a proposal. The switch stands in for the deployment owner's activation record.
    pub enabled: bool,
    /// The `provider/model` every review request names: each session review request under `review: session`, and each proposal request under `review: memory` or `apply: propose`; absent, the first model of the History Summarizer's chain.
    pub model: Option<String>,
    /// The `provider/model` of the small chat model that decides stage 1 of each review: whether later evidence may change the memory. Absent, [`default_stage1_model`] derives it from the review model.
    pub stage1_model: Option<String>,
    pub apply: ReviewApply,
    /// The `provider/model` of the typed classifier that decides stage 1 in the chat model's place, as the harness names it (`typesafe/jev-latest`). It decides while a harness of the project answers classifier work; otherwise the stage-1 chat model decides.
    pub classifier: Option<String>,
    /// What the switch reviews: each session at its end, or each stored memory on later evidence.
    pub review: ReviewScope,
}

/// The user tier's statement-reading switch and its model.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StatementReadingConfig {
    /// Whether capture reads a user message that reaches it whole for its standing statements, in a request of its own before the message is extracted. User-only: the request sends the message's redacted text to the configured model, under the same consent as extraction (`memory.auto_capture`).
    pub enabled: bool,
    /// The `provider/model` a reading request names; absent, the model that extracts the message.
    pub model: Option<String>,
    /// Whether a user message that got a statement reading gets one more request, its change reading, which shows the message beside the statements the project delivers and names the words that replace or narrow one of them. It takes effect only with `enabled`.
    pub changes: bool,
}

/// The chat model that decides stage 1 of a project's reviews.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stage1Model {
    /// The `provider/model` a stage-1 request names.
    pub reference: String,
    /// Whether [`default_stage1_model`] derived the reference from the review model's name. A derived reference is a guess at the host's catalog, which the worker drops when its first request fails.
    pub derived: bool,
}

/// The stage-1 model for a project that names none, derived from its review model. Stage 1 answers four closed questions about a few short texts, which a provider's small model does at a fraction of the review model's price. The repository names models only by explicit `provider/model` references and has no table of model tiers, so the rule reads the reference itself: a Claude model's id carries its tier as the word after `claude-`, and the same id with `haiku` in that place names the small model of the same provider, route and generation (`amazon-bedrock/global.anthropic.claude-opus-5-5` gives `amazon-bedrock/global.anthropic.claude-haiku-5-5`). Any other reference is returned as it is, so the review model answers the stage-1 request itself.
pub fn default_stage1_model(review_model: &str) -> Stage1Model {
    const FAMILY: &str = "claude-";
    const SMALL_TIER: &str = "haiku";
    // The family word is read in the model part alone, so a provider whose own name holds it keeps its name.
    let model_start = review_model.find('/').map_or(0, |at| at + 1);
    let derived = review_model[model_start..].rfind(FAMILY).and_then(|at| {
        let tier_start = model_start + at + FAMILY.len();
        let tier = review_model[tier_start..].split('-').next()?;
        let named = !tier.is_empty() && tier.bytes().all(|byte| byte.is_ascii_lowercase());
        (named && tier != SMALL_TIER).then(|| {
            format!(
                "{}{SMALL_TIER}{}",
                &review_model[..tier_start],
                &review_model[tier_start + tier.len()..]
            )
        })
    });
    match derived {
        Some(reference) => Stage1Model {
            reference,
            derived: true,
        },
        None => Stage1Model {
            reference: review_model.to_string(),
            derived: false,
        },
    }
}

/// Whether the `<project-memory>` block of a Pi or OpenCode session numbers
/// its lines (`DaemonConfig::memory_numbered_block`). Off in this build: a
/// block opens each line that stands for a stored object with its object id.
pub(crate) const NUMBERED_BLOCK: bool = false;

#[derive(Debug, Clone, PartialEq)]
pub struct DaemonConfig {
    pub model_chain: Vec<String>,
    pub execute_threshold_percentage: f64,
    /// Compaction resolution determines the component that controls request context-window compaction.
    pub compaction_enabled: bool,
    pub memory_enabled: bool,
    /// User-only switch for the automatic `<project-memory>` and user-profile
    /// blocks.
    pub memory_auto_inject: bool,
    /// Whether a Pi or OpenCode session's `<project-memory>` block opens each
    /// line that stands for a stored object with its number in the block in
    /// place of its object id; the block's note then says that
    /// `eidnara_search` on an entry's words returns the matching entries
    /// with their ids. No tier sets it: it holds
    /// [`NUMBERED_BLOCK`], the build's choice of object ids, and is a field so
    /// the read of each pass takes it with the rest of the binding's
    /// configuration and a test can build a binding of either form.
    pub memory_numbered_block: bool,
    /// Only the user can grant consent. Consent covers unattended extraction from completed conversation text, the pasted blocks `memory_pasted_text` stores, and a Pi session's named-file records. It also covers a primary Pi session's failed-command records when `memory_enabled`, `auto_promote`, and `source_capture_enabled` are all true, and the background model calls that judge stored lasting statements as standing or episode once a capture queue is drained (`block_order`).
    pub memory_auto_capture: bool,
    /// User-only consent, on by default, to store fenced blocks of a user message, each with the paragraph before it, as project memories for explicit search, at most four a message (`memory_capture::native::pasted_text`). The daemon selects and copies the redacted text itself, with no additional model call and no model's judgement of the copy when it is stored: the message still goes through the ordinary extraction call, and the memories that call returns do not decide this one, so a request in the message not to keep it does not apply to the copy. Capture does not read this field of a route's saved settings. Each request that queues a source (a `memory.capture` request, or the transform request whose capture checkpoint queues it) reads the key from the user document anew (`pasted_text_consent`, which says what reads as off) once, waiting for its read a bounded time, and its sources hold on only when it names the configuration base the daemon reads under, the client's own reading it sends is on, and the read answers on (`memory_capture::PastedTextKey`): the capture queue is shared by the sessions and clients of a project and harness, so each source keeps its own request's answer, whichever client extracts it and whenever a route was bound. A submission freezes a source's pasted blocks only when the source holds on, and the frozen plan carries that answer through its publication; neither asks. After the user turns the key off, a request that reads the document after the change answers off; a source whose request read on before the change can still store its blocks, and a plan frozen before a restart is published as frozen, while a source waiting unfrozen at a restart holds no answer and stores none. Turning the key off erases no stored memory. The blocks are found in the redacted text the queue holds, where a redaction placeholder at the start of a line outside a block is a line that makes the message store none. A memory review selects no such memory and names none as contesting a statement; during the review of another memory the review model can be shown an excerpt of one and can then read it whole. Session deletion leaves the memory in place as it leaves any captured memory, and it has no retention deadline. The key acts only where `memory_enabled`, `auto_promote`, and `memory_auto_capture` permit capture.
    pub memory_pasted_text: bool,
    /// User-only consent to retain the exact bytes of message text and tool results as
    /// kernel source descriptors. Capture also requires `memory_enabled` and a session that is not a subagent's.
    /// With `auto_promote` and `memory_auto_capture` it is also the consent to record a failed command of a Pi session from its tool result, as a project memory fact that session deletion leaves in place and that has no retention deadline.
    pub source_capture_enabled: bool,
    /// User-only consent to score each settled source publication against the project's live
    /// memory decisions and keep the overlaps as derived candidate rows, and to sweep those rows.
    pub contradiction_candidates_enabled: bool,
    /// User-only consent to run the attestation verifier's bounded background pass over the
    /// project's live decisions; read again at the start of every pass.
    pub verifier_enabled: bool,
    /// The MemoryReviewer switch. An enabled switch also sets `source_capture_enabled` and `contradiction_candidates_enabled`, whose rows are the evidence a review starts from.
    pub memory_reviewer: MemoryReviewerConfig,
    /// The statement reading of capture.
    pub statement_reading: StatementReadingConfig,
    /// Auto-search hint controls operate independently at transform time.
    pub auto_search: AutoSearchConfig,
    /// TerseTextCompression compression uses deterministic age-tier controls.
    pub terse_text_compression: TerseTextCompressionConfig,
    /// `auto_promote` mirrors the TS auto-promote switch; false drops facts and a Pi session's named-file records.
    pub auto_promote: bool,
    /// The privacy gate controls whether history_summarizer user observations may be collected for later review and promotion.
    pub user_memory_collection_enabled: bool,
    /// The five-field cron expression that schedules the MemoryClassifier
    /// `review-user-memories` task; `None` leaves the task disabled. Only the
    /// user tier can set it, and a value that is not a valid cron expression is
    /// refused with a warning rather than enabling the task on a guess.
    pub memory_classifier_review_user_memories_schedule: Option<String>,
    pub history_summarizer_context_limit_tokens: usize,
    pub memory_budget_tokens: f64,
    pub user_profile_budget_tokens: f64,
    /// The m0 baseline option controls whether the frozen m0 baseline includes the canonical project-docs block.
    pub inject_docs: bool,
    /// The user-tier `project_docs.files` list: the documents the prompt block reads and source capture retains, in order.
    pub project_doc_files: Vec<crate::project_docs::DocumentPath>,
    /// The overlay option controls temporal gap overlays when the active wire surface supports overlays.
    pub temporal_awareness: bool,
    /// Contains trusted user-tier guidance text resolved during route binding.
    /// Relative override paths resolve from the user config directory.
    pub prompt_surface_guidance_override: Option<String>,
    pub smart_drops: bool,
    pub cache_ttl: String,
    /// Per-model TTL overrides use exact, bare, dash-stripped, provider-wildcard, then default matching.
    pub cache_ttl_by_model: std::collections::BTreeMap<String, String>,
    pub admission: ConfigAdmission,
    /// The user-tier file this resolution read, or would read when it does not exist.
    pub user_config_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ConfigAdmission {
    #[default]
    Admitted,
    Unresolved {
        reason: String,
    },
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            model_chain: Vec::new(),
            execute_threshold_percentage: DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE,
            compaction_enabled: true,
            memory_enabled: true,
            memory_auto_inject: true,
            memory_numbered_block: NUMBERED_BLOCK,
            memory_auto_capture: true,
            memory_pasted_text: true,
            source_capture_enabled: false,
            contradiction_candidates_enabled: false,
            verifier_enabled: false,
            memory_reviewer: MemoryReviewerConfig::default(),
            statement_reading: StatementReadingConfig::default(),
            auto_search: AutoSearchConfig::default(),
            terse_text_compression: TerseTextCompressionConfig::default(),
            auto_promote: true,
            user_memory_collection_enabled: false,
            memory_classifier_review_user_memories_schedule: None,
            history_summarizer_context_limit_tokens:
                DEFAULT_HISTORY_SUMMARIZER_CONTEXT_LIMIT_TOKENS,
            memory_budget_tokens: DEFAULT_MEMORY_BUDGET_TOKENS,
            user_profile_budget_tokens: DEFAULT_USER_PROFILE_BUDGET_TOKENS,
            inject_docs: true,
            project_doc_files: crate::project_docs::default_document_paths(),
            temporal_awareness: true,
            prompt_surface_guidance_override: None,
            smart_drops: false,
            cache_ttl: "5m".to_string(),
            cache_ttl_by_model: std::collections::BTreeMap::new(),
            admission: ConfigAdmission::Admitted,
            user_config_path: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheTtlProvenance {
    Explicit,
    Default,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedCacheTtl {
    pub value: String,
    pub provenance: CacheTtlProvenance,
}

impl DaemonConfig {
    /// The `provider/model` a review request names while the switch is on: the reviewer's own model, or the first model of the History Summarizer's chain. `None` with the switch off or with no model configured, which leaves the worker with nothing to dispatch for the project.
    pub fn memory_reviewer_model(&self) -> Option<&str> {
        if !self.memory_reviewer.enabled || self.admission != ConfigAdmission::Admitted {
            return None;
        }
        self.memory_reviewer
            .model
            .as_deref()
            .or_else(|| self.model_chain.first().map(String::as_str))
    }

    /// The chat model that decides stage 1 while the switch is on: the one the user tier names, or the default derived from the review model.
    pub fn memory_reviewer_stage1_model(&self) -> Option<Stage1Model> {
        let review_model = self.memory_reviewer_model()?;
        Some(match &self.memory_reviewer.stage1_model {
            Some(reference) => Stage1Model {
                reference: reference.clone(),
                derived: false,
            },
            None => default_stage1_model(review_model),
        })
    }

    /// The typed classifier that decides stage 1 while the switch is on, when the user tier names one.
    pub fn memory_reviewer_classifier(&self) -> Option<&str> {
        self.memory_reviewer_model()
            .and(self.memory_reviewer.classifier.as_deref())
    }

    pub fn eidnara_folds(&self) -> bool {
        self.admission == ConfigAdmission::Admitted
            && self.compaction_enabled
            && !self.model_chain.is_empty()
    }

    /// The resolver preserves whether the model walk matched an entry while resolving the effective cache TTL.
    ///
    /// The default TTL schedules host-side expiry but does not set provider cache markers.
    pub fn resolve_cache_ttl_with_provenance(&self, model_key: Option<&str>) -> ResolvedCacheTtl {
        let explicit = |value: &String| ResolvedCacheTtl {
            value: value.clone(),
            provenance: CacheTtlProvenance::Explicit,
        };
        let default = || ResolvedCacheTtl {
            value: self.cache_ttl.clone(),
            provenance: CacheTtlProvenance::Default,
        };

        // The matcher checks the exact key before splitting so a configured bare key matches before fallback to the default TTL.
        if let Some(ttl) = model_key.and_then(|key| self.cache_ttl_by_model.get(key)) {
            return explicit(ttl);
        }
        let Some(model_key) = model_key else {
            return default();
        };
        // A bare key walks the same dash-stripped ladder as a qualified one,
        // without the provider-qualified and wildcard rungs, so the same model
        // resolves the same TTL whether or not its provider prefix is present.
        let (provider, mut model_id) = match model_key.split_once('/') {
            Some((provider, model_id)) => {
                if provider.is_empty() || model_id.is_empty() {
                    return default();
                }
                (Some(provider), model_id)
            }
            None => (None, model_key),
        };
        if model_id.is_empty() {
            return default();
        }

        loop {
            if let Some(provider) = provider {
                let exact = format!("{provider}/{model_id}");
                if let Some(ttl) = self.cache_ttl_by_model.get(&exact) {
                    return explicit(ttl);
                }
            }
            if let Some(ttl) = self.cache_ttl_by_model.get(model_id) {
                return explicit(ttl);
            }

            let Some(last_dash) = model_id.rfind('-').filter(|index| *index > 0) else {
                break;
            };
            model_id = &model_id[..last_dash];
        }

        if let Some(provider) = provider
            && let Some(ttl) = self.cache_ttl_by_model.get(&format!("{provider}/*"))
        {
            return explicit(ttl);
        }
        default()
    }

    /// Resolves the effective cache TTL and discards whether it came from an explicit model rule.
    pub fn resolve_cache_ttl(&self, model_key: Option<&str>) -> String {
        self.resolve_cache_ttl_with_provenance(model_key).value
    }
}

#[derive(Debug, Clone, Default)]
struct TierConfig {
    path: PathBuf,
    /// The stamp of the opened descriptor whose bytes `value` holds. A cache hit needs `settled`
    /// and the `lstat` stamp of `path` equal to it, so a rewrite that restores the mtime reloads.
    stamp: Option<FileStamp>,
    /// True when the read file kept the `lstat` stamp of `path` and its ctime preceded the read by [`RECENT_CHANGE_MARGIN`].
    settled: bool,
    value: Option<Value>,
    /// Records an unreadable file or malformed JSONC. A missing file records nothing.
    warning: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ConfigCache {
    user: TierConfig,
    project: TierConfig,
    admitted_user: Option<Option<Value>>,
    admitted_projects: std::collections::VecDeque<(PathBuf, Option<Value>)>,
    merged: Option<MergedConfig>,
}

const ADMITTED_PROJECT_CAPACITY: usize = 8;

/// Upper bound on the bytes the merged-config memo retains: two tiers and one
/// guidance override at their read limits, with room for the derived strings.
/// A merge whose estimate exceeds it is served without being memoized.
pub const MERGED_CONFIG_RETAINED_BYTES_BOUND: u64 = 4 << 20;

/// A source changed within this long before a load is not memoized: a
/// filesystem stamps times from a coarse clock, so a second rewrite inside the
/// same tick could keep every `stat` field the memo compares.
const RECENT_CHANGE_MARGIN: std::time::Duration = std::time::Duration::from_secs(1);

/// The `stat` fields any rewrite, rename, or relink of a path changes.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FileStamp {
    dev: u64,
    ino: u64,
    len: u64,
    mtime: (i64, i64),
    ctime: (i64, i64),
}

impl FileStamp {
    fn of(metadata: &fs::Metadata) -> Self {
        use std::os::unix::fs::MetadataExt;
        Self {
            dev: metadata.dev(),
            ino: metadata.ino(),
            len: metadata.len(),
            mtime: (metadata.mtime(), metadata.mtime_nsec()),
            ctime: (metadata.ctime(), metadata.ctime_nsec()),
        }
    }
}

/// A file the merge read, named by its path and the stamp of the entry at that
/// path. The stamp does not follow a final symlink, as the bounded reads open
/// with `NOFOLLOW`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SourceIdentity {
    path: PathBuf,
    stamp: Option<FileStamp>,
}

impl SourceIdentity {
    fn of(path: &Path) -> Self {
        Self::lstat(path.to_path_buf()).0
    }

    /// The identity of `path` and whether `path` exists as [`Path::exists`]
    /// reports it, following a final symlink; only a symlink costs a second
    /// `stat`.
    fn lstat(path: PathBuf) -> (Self, bool) {
        let metadata = fs::symlink_metadata(&path).ok();
        let exists = metadata
            .as_ref()
            .is_some_and(|metadata| !metadata.is_symlink() || path.exists());
        let stamp = metadata.as_ref().map(FileStamp::of);
        (Self { path, stamp }, exists)
    }

    fn is_current(&self) -> bool {
        self.stamp
            == fs::symlink_metadata(&self.path)
                .ok()
                .as_ref()
                .map(FileStamp::of)
    }

    /// This stamp comes from `lstat` before the read, while the tier records
    /// the stamp of the file it holds. They differ for a dangling link, for a
    /// link whose target carries the cached mtime, for a file created or
    /// removed between the two calls, and for a directory exchanged under the
    /// path between the two calls, so the memo is keyed only on the file whose
    /// contents it holds.
    fn describes(&self, tier: &TierConfig) -> bool {
        tier.warning.is_none() && self.stamp == tier.stamp
    }

    /// Whether the entry's ctime, which every write, rename, and attribute
    /// change moves to the current time, is before `settled_before`, compared
    /// in whole nanoseconds since the epoch.
    fn changed_before(&self, settled_before: std::time::SystemTime) -> bool {
        let Ok(limit) = settled_before.duration_since(std::time::UNIX_EPOCH) else {
            return false;
        };
        let limit = (
            i64::try_from(limit.as_secs()).unwrap_or(i64::MAX),
            i64::from(limit.subsec_nanos()),
        );
        self.stamp.as_ref().is_none_or(|stamp| stamp.ctime < limit)
    }
}

/// The last merge with the identities of every file it read. A load whose
/// user tier, project tier, and guidance override all keep their identities
/// is served from it, with its warnings emitted again. The project tier's path
/// lies below its project root, so it also names the root.
#[derive(Debug, Clone)]
struct MergedConfig {
    user: Option<SourceIdentity>,
    project: SourceIdentity,
    guidance: Option<SourceIdentity>,
    effective: Arc<DaemonConfig>,
    warnings: Vec<String>,
}

impl MergedConfig {
    /// The user and project identities come from the load; the guidance
    /// override is stamped here because its path derives from the memoized
    /// user tier.
    fn serves(&self, user: Option<&SourceIdentity>, project: &SourceIdentity) -> bool {
        self.user.as_ref() == user
            && self.project == *project
            && self
                .guidance
                .as_ref()
                .is_none_or(SourceIdentity::is_current)
    }

    /// Bytes the memo holds, counting each heap allocation at its capacity
    /// rounded up to 16 bytes plus 16 bytes of allocator overhead.
    fn retained_bytes(&self) -> u64 {
        const MAP_ENTRY_NODE_BYTES: usize = 3 * std::mem::size_of::<(String, String)>();
        fn allocation(capacity: usize) -> usize {
            if capacity == 0 {
                0
            } else {
                capacity.next_multiple_of(16) + 16
            }
        }
        fn strings(values: &Vec<String>) -> usize {
            allocation(values.capacity() * std::mem::size_of::<String>())
                + values
                    .iter()
                    .map(|value| allocation(value.capacity()))
                    .sum::<usize>()
        }
        let path = |path: &Path| allocation(path.as_os_str().len());
        let identity = |identity: &SourceIdentity| path(&identity.path);
        let DaemonConfig {
            model_chain,
            execute_threshold_percentage: _,
            compaction_enabled: _,
            memory_enabled: _,
            memory_auto_inject: _,
            memory_numbered_block: _,
            memory_auto_capture: _,
            memory_pasted_text: _,
            source_capture_enabled: _,
            contradiction_candidates_enabled: _,
            verifier_enabled: _,
            memory_reviewer,
            statement_reading,
            auto_search: _,
            terse_text_compression: _,
            auto_promote: _,
            user_memory_collection_enabled: _,
            memory_classifier_review_user_memories_schedule,
            history_summarizer_context_limit_tokens: _,
            memory_budget_tokens: _,
            user_profile_budget_tokens: _,
            inject_docs: _,
            project_doc_files,
            temporal_awareness: _,
            prompt_surface_guidance_override,
            smart_drops: _,
            cache_ttl,
            cache_ttl_by_model,
            admission,
            user_config_path,
        } = &*self.effective;
        let optional = |value: &Option<String>| {
            value
                .as_ref()
                .map_or(0, |value| allocation(value.capacity()))
        };
        let bytes = std::mem::size_of::<Self>()
            + allocation(std::mem::size_of::<DaemonConfig>() + 2 * std::mem::size_of::<usize>())
            + self.user.as_ref().map_or(0, identity)
            + identity(&self.project)
            + self.guidance.as_ref().map_or(0, identity)
            + strings(&self.warnings)
            + strings(model_chain)
            + allocation(
                project_doc_files.capacity()
                    * std::mem::size_of::<crate::project_docs::DocumentPath>(),
            )
            + project_doc_files
                .iter()
                .map(|path| allocation(path.as_str().len()))
                .sum::<usize>()
            + optional(memory_classifier_review_user_memories_schedule)
            + optional(&memory_reviewer.model)
            + optional(&memory_reviewer.stage1_model)
            + optional(&memory_reviewer.classifier)
            + optional(&statement_reading.model)
            + optional(prompt_surface_guidance_override)
            + allocation(cache_ttl.capacity())
            + cache_ttl_by_model
                .iter()
                .map(|(model, ttl)| {
                    allocation(model.capacity()) + allocation(ttl.capacity()) + MAP_ENTRY_NODE_BYTES
                })
                .sum::<usize>()
            + match admission {
                ConfigAdmission::Admitted => 0,
                ConfigAdmission::Unresolved { reason } => allocation(reason.capacity()),
            }
            + user_config_path.as_deref().map_or(0, path);
        u64::try_from(bytes).unwrap_or(u64::MAX)
    }
}

impl ConfigCache {
    /// Loads user config from the platform path and project config below `project_root`.
    /// Warnings go to stderr.
    pub fn effective_for_project(&mut self, project_root: &Path) -> Arc<DaemonConfig> {
        let (effective, warnings) = self.effective_for_env(
            std::env::var("XDG_CONFIG_HOME").ok().as_deref(),
            std::env::var("HOME").ok().as_deref(),
            project_root,
        );
        emit_warnings(warnings);
        effective
    }

    /// The key is user-tier only, so the merge names the filesystem root as its project and its
    /// result holds for every project root.
    pub fn verifier_enabled(&mut self, xdg_config_home: Option<&str>, home: Option<&str>) -> bool {
        const _: () = assert!(matches!(
            ConfigKey::VerifierEnabled.tier_class(),
            TierClass::UserOnly
        ));
        let user = user_config_base_from(xdg_config_home, home).map(discover_tier);
        self.effective_from_sources(user, Path::new("/"))
            .0
            .verifier_enabled
    }

    /// The configuration the user tier gives alone, which decides every user-tier-only key for every project: the merge names the filesystem root as its project. Tier warnings are left to the routes' loads, which report them on every bind.
    pub fn user_tier(
        &mut self,
        xdg_config_home: Option<&str>,
        home: Option<&str>,
    ) -> Arc<DaemonConfig> {
        let user = user_config_base_from(xdg_config_home, home).map(discover_tier);
        self.effective_from_sources(user, Path::new("/")).0
    }

    /// The daemon-level `contradiction_candidates.enabled`: the user tier's value over the
    /// default. A project tier cannot set the key, so the merge names the filesystem root as its
    /// project and its result holds for every project. Tier warnings are left to the routes'
    /// loads, which report them on every bind.
    pub fn contradiction_candidates_enabled(&mut self) -> bool {
        let user = user_config_base_from(
            std::env::var("XDG_CONFIG_HOME").ok().as_deref(),
            std::env::var("HOME").ok().as_deref(),
        )
        .map(discover_tier);
        self.contradiction_candidates_enabled_from(user)
    }

    fn contradiction_candidates_enabled_from(&mut self, user: Option<SourceIdentity>) -> bool {
        const _: () = assert!(matches!(
            ConfigKey::ContradictionCandidatesEnabled.tier_class(),
            TierClass::UserOnly
        ));
        self.effective_from_sources(user, Path::new("/"))
            .0
            .contradiction_candidates_enabled
    }

    /// Loads and merges config from explicit user and project paths.
    ///
    /// Each tier is cached by path and [`FileStamp`]. User values apply first, then permitted
    /// project values. User guidance paths resolve relative to `user_path`.
    #[cfg(test)]
    pub fn effective_for_paths(&mut self, user_path: &Path, project_root: &Path) -> DaemonConfig {
        let (effective, warnings) = self.effective_with_warnings(Some(user_path), project_root);
        emit_warnings(warnings);
        effective
    }

    fn effective_for_env(
        &mut self,
        xdg_config_home: Option<&str>,
        home: Option<&str>,
        project_root: &Path,
    ) -> (Arc<DaemonConfig>, Vec<String>) {
        let user = user_config_base_from(xdg_config_home, home).map(discover_tier);
        self.effective_from_sources(user, project_root)
    }

    #[cfg(test)]
    fn effective_with_warnings(
        &mut self,
        user_path: Option<&Path>,
        project_root: &Path,
    ) -> (DaemonConfig, Vec<String>) {
        let (effective, warnings) =
            self.effective_from_sources(user_path.map(SourceIdentity::of), project_root);
        (Arc::unwrap_or_clone(effective), warnings)
    }

    /// Tier read failures are reported on every load so a long-running daemon keeps
    /// surfacing a config file it cannot use. A load whose sources all keep the
    /// identities the last merge recorded returns that merge and its warnings;
    /// a merge with a source that could not be read, or that changed within
    /// [`RECENT_CHANGE_MARGIN`], is never memoized, so it is read again.
    fn effective_from_sources(
        &mut self,
        user_identity: Option<SourceIdentity>,
        project_root: &Path,
    ) -> (Arc<DaemonConfig>, Vec<String>) {
        let project_identity = discover_tier(project_root.join(".eidnara/eidnara"));
        let settled_before = std::time::SystemTime::now()
            .checked_sub(RECENT_CHANGE_MARGIN)
            .unwrap_or(std::time::UNIX_EPOCH);
        let user_path = user_identity
            .as_ref()
            .map(|identity| identity.path.as_path());
        if let Some(merged) = &self.merged
            && merged.serves(user_identity.as_ref(), &project_identity)
        {
            return (Arc::clone(&merged.effective), merged.warnings.clone());
        }
        self.merged = None;
        let user = match user_path {
            Some(user_path) => read_tier_cached(&mut self.user, user_path.to_path_buf()),
            None => None,
        };
        let project = read_tier_cached(&mut self.project, project_identity.path.clone());
        let mut user_rejections: Vec<String> = user_path
            .and(self.user.warning.clone())
            .into_iter()
            .collect();
        if let Some(user) = &user {
            authority_rejections(user, true, &mut user_rejections);
        }
        let mut project_rejections: Vec<String> = self.project.warning.iter().cloned().collect();
        if let Some(project) = &project {
            authority_rejections(project, false, &mut project_rejections);
        }
        let user = if user_rejections.is_empty() {
            self.admitted_user = Some(user.clone());
            user
        } else {
            match &self.admitted_user {
                Some(admitted) => admitted.clone(),
                None => user.as_ref().and_then(without_authority_blocks),
            }
        };
        let retained = self
            .admitted_projects
            .iter()
            .position(|(root, _)| root == project_root)
            .and_then(|index| self.admitted_projects.remove(index))
            .map(|(_, project)| project);
        let (project, admitted_project) = if project_rejections.is_empty() {
            (project.clone(), Some(project))
        } else if let Some(retained) = retained {
            (retained.clone(), Some(retained))
        } else {
            (project.as_ref().and_then(without_authority_blocks), None)
        };
        if let Some(admitted_project) = admitted_project {
            if self.admitted_projects.len() == ADMITTED_PROJECT_CAPACITY {
                self.admitted_projects.pop_front();
            }
            self.admitted_projects
                .push_back((project_root.to_path_buf(), admitted_project));
        }

        let (mut effective, mut warnings) =
            merge_tiers_with_warnings(user.as_ref(), project.as_ref());
        effective.user_config_path = user_path.map(Path::to_path_buf);
        for tier in [&self.user, &self.project] {
            warnings.extend(tier.warning.iter().cloned());
        }
        let guidance_path =
            user_path.and_then(|user_path| guidance_override_path(user.as_ref(), user_path));
        // The identity is taken before the read, so a rewrite racing the read
        // leaves a stale identity that the next load does not match.
        let guidance = guidance_path.as_deref().map(SourceIdentity::of);
        let guidance_read = guidance_path
            .as_deref()
            .and_then(|path| resolve_user_guidance_override(&mut effective, path, &mut warnings));
        let rejections = [user_rejections, project_rejections].concat();
        if !rejections.is_empty() {
            let reason = rejections.join("; ");
            warnings.push(format!(
                "configuration unresolved ({reason}); the last admitted tier documents stay in effect and the host's native compaction owns folding"
            ));
            effective.admission = ConfigAdmission::Unresolved { reason };
        }
        // A read failure of any source is retried by the next load, and a
        // source changed within the margin is read again until it settles.
        let sources_read = user_identity
            .as_ref()
            .is_none_or(|identity| identity.describes(&self.user))
            && project_identity.describes(&self.project)
            && guidance
                .as_ref()
                .is_none_or(|identity| identity.stamp.is_some() && identity.stamp == guidance_read);
        let settled = [
            user_identity.as_ref(),
            Some(&project_identity),
            guidance.as_ref(),
        ]
        .into_iter()
        .flatten()
        .all(|identity| identity.changed_before(settled_before));
        let effective = Arc::new(effective);
        if sources_read && settled {
            let merged = MergedConfig {
                user: user_identity,
                project: project_identity,
                guidance,
                effective: Arc::clone(&effective),
                warnings: warnings.clone(),
            };
            if merged.retained_bytes() <= MERGED_CONFIG_RETAINED_BYTES_BOUND {
                self.merged = Some(merged);
            }
        }
        (effective, warnings)
    }
}

/// The user's `memory.pasted_text.enabled` as one read of the user document gives it, for
/// capture, which asks once for each request that queues sources and names the daemon's
/// configuration base (`memory_capture::PastedTextKey::request_answer`); a submission uses the
/// answer each source holds, and a publication the frozen plan. On
/// ([`PastedTextConsent::On`]) only after a clean read that leaves the key on; opted out
/// ([`PastedTextConsent::OptedOut`]) only after a clean read of the key `false` in its own
/// place, which capture reads as off; off on every other doubt.
///
/// The document is read anew at each call: `eidnara.jsonc` under the user configuration base
/// (folded as the plugins fold a `..`, [`fold_config_base`]; a base that holds one is read
/// where the file system resolves it as well, where every other setting is read, and on needs
/// both), and `eidnara.json` only when the first name is not found; an answer read from there
/// stands only while `eidnara.jsonc` is still not found after it. No cache and no merge memo is
/// asked, so a file rewritten or replaced under the modification time and length it had is
/// read as the file it is. No project tier is read.
///
/// - No user document, and a document without the key, give the key's default. So does an
///   environment that names no absolute configuration base.
/// - The base variable taken (an absolute `XDG_CONFIG_HOME`, else an absolute `HOME`, as the
///   plugins take it) gives off when it is no clean text: no UTF-8, or holding U+FFFD, which
///   Node and Bun put in place of such bytes. The variable not taken is not looked at. The
///   launcher passes an absolute value on as the bytes it holds, so the daemon sees such a
///   value.
/// - A name that cannot be opened for another reason than that it is not found gives off: a
///   link at the name, a path that cannot be looked up, a file that cannot be read. So do a
///   file that is no regular file or is over the read bound, and one whose stamp after the
///   read differs from the stamp before it, which a rewrite during the read leaves
///   ([`consent_in`]).
/// - So does a document that is no JSONC or that the user tier's authority checks reject,
///   a reference key at the top of the file among them ([`consent_of`]).
/// - So does a document that holds `memory` or `memory.pasted_text` as anything but an object;
///   the key with a value that is no boolean; a member of `memory.pasted_text` other than
///   `enabled`; a key of `memory` written as an `{env:}` or `{file:}` reference; a member that
///   neither the plugins' schema nor a setting of the daemon names where the members are fixed,
///   at the top or inside a block ([`holds_an_unknown_member`]); and `memory.enabled`,
///   `memory.auto_capture`, or `memory.auto_promote` with any value but `true`, unless the key
///   itself is `false` beside it, which is still the user's opt-out.
///
/// Each read is a sample: a document changed after it is read at the next call. A name the
/// open reports not found is absent unless a directory on the way to it cannot be reached, a
/// link whose target is not there or an entry whose state cannot be taken, which gives off
/// ([`consent_in`]). Two windows stay open: a save that leaves no document under either name
/// for the whole of the read, as an editor that moves the file aside before it writes it again
/// can, and a configuration directory on a volume that is not mounted, which reads as an empty
/// directory; each reads as no document and gives the default.
pub(crate) fn pasted_text_consent(
    xdg_config_home: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> PastedTextConsent {
    pasted_text_enabled_observing(xdg_config_home, home, || (), |_| ())
}

/// Whether [`pasted_text_consent`] reads on, for the tests of its rules.
#[cfg(test)]
fn pasted_text_enabled(
    xdg_config_home: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> bool {
    pasted_text_consent(xdg_config_home, home) == PastedTextConsent::On
}

/// What one read of the user's `memory.pasted_text.enabled` ([`pasted_text_consent`]) gives,
/// in the three values a capture client sends of its own read (`pasted_text_reading`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PastedTextConsent {
    /// A clean read whose document leaves the key at its default, on, or sets it `true`.
    On,
    /// A clean read of a document that sets the key `false`, in its own place: the user's
    /// affirmative opt-out, which capture reads as off.
    OptedOut,
    /// Any other read: a doubt, or a default of off.
    Off,
}

impl PastedTextConsent {
    /// The reading of several places that each hold the user's word: on when every one is on,
    /// opted out when any one is.
    fn of_all(readings: impl IntoIterator<Item = Self>) -> Self {
        readings
            .into_iter()
            .fold(Self::On, |all, reading| match (all, reading) {
                (Self::OptedOut, _) | (_, Self::OptedOut) => Self::OptedOut,
                (Self::On, Self::On) => Self::On,
                _ => Self::Off,
            })
    }

    fn of_default(default: bool) -> Self {
        if default { Self::On } else { Self::Off }
    }
}

/// [`pasted_text_consent`], with `between` called after `eidnara.jsonc` is found missing and
/// before `eidnara.json` is opened, and `before_place` with the place's index before each place
/// after the first is read, for a test that moves the files there.
fn pasted_text_enabled_observing(
    xdg_config_home: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
    between: impl FnOnce(),
    mut before_place: impl FnMut(usize),
) -> PastedTextConsent {
    const _: () = assert!(matches!(
        ConfigKey::MemoryPastedTextEnabled.tier_class(),
        TierClass::UserOnly
    ));
    let default = DaemonConfig::default().memory_pasted_text;
    // The base is taken as the plugins take it: `XDG_CONFIG_HOME` when it is an absolute path,
    // judged on its first byte, which a lossy decoding keeps, and `HOME` otherwise; the variable
    // not taken is not looked at. The taken variable must be clean text. A value that is no
    // UTF-8 names a directory every other setting takes for unset; and the plugins start the
    // launcher from Node or Bun, which hand on such a value with U+FFFD in place of the bytes
    // they could not read, so a value that holds U+FFFD may name another directory than the
    // user's. Neither is a place where the absence of a document is the user's word, so either
    // gives off. A path that holds the character for itself reads off too.
    fn absolute(value: Option<&std::ffi::OsStr>) -> Option<&std::ffi::OsStr> {
        use std::os::unix::ffi::OsStrExt;
        value.filter(|value| value.as_bytes().first() == Some(&b'/'))
    }
    let taken = absolute(xdg_config_home).or(absolute(home));
    if taken.is_some_and(|value| {
        value
            .to_str()
            .is_none_or(|text| text.contains(char::REPLACEMENT_CHARACTER))
    }) {
        return PastedTextConsent::Off;
    }
    let Some(written) = user_config_base_from(xdg_config_home, home) else {
        return PastedTextConsent::of_default(default);
    };
    // A base that holds `..` names two places: folded as the plugins fold it, and as the file
    // system resolves it, where the daemon reads every other setting. An opt-out at either
    // holds. They are read one after the other, so an opt-out moved from the second place to
    // the first between the two reads would be missed by both: the first is read again before
    // on is answered. Those reads are samples too, and repeated moves are not seen. An opt-out
    // read cleanly at any place is the user's.
    let folded = fold_config_base(&written);
    let mut places = vec![folded];
    if !places.contains(&written) {
        places.push(written);
    }
    let first = consent_under(&places[0], default, between);
    if first != PastedTextConsent::On || places.len() == 1 {
        return first;
    }
    // Every place but the last is read again after the last, so an opt-out moved once from a
    // later place to an earlier one during the pass is found where it went.
    let mut readings = vec![first];
    for (index, place) in places.iter().enumerate().skip(1) {
        before_place(index);
        let reading = consent_under(place, default, || ());
        readings.push(reading);
        if reading != PastedTextConsent::On {
            return PastedTextConsent::of_all(readings);
        }
    }
    readings.extend(
        places[..places.len() - 1]
            .iter()
            .map(|place| consent_under(place, default, || ())),
    );
    PastedTextConsent::of_all(readings)
}

/// The key as the user document under `base`, the document's path less its extension, gives
/// it: `eidnara.jsonc`, and `eidnara.json` only when the first name is not found.
fn consent_under(base: &Path, default: bool, between: impl FnOnce()) -> PastedTextConsent {
    consent_under_observing(base, default, between, || ())
}

/// [`consent_under`], with `before_recheck` called after `eidnara.json` is read and before the
/// last look for `eidnara.jsonc`, for a test that changes the directories there.
fn consent_under_observing(
    base: &Path,
    default: bool,
    between: impl FnOnce(),
    before_recheck: impl FnOnce(),
) -> PastedTextConsent {
    let mut jsonc = base.as_os_str().to_owned();
    jsonc.push(".jsonc");
    let jsonc = PathBuf::from(jsonc);
    if let Some(consent) = consent_in(&jsonc, default) {
        return consent;
    }
    between();
    let consent = consent_in(&jsonc.with_extension("json"), default)
        .unwrap_or(PastedTextConsent::of_default(default));
    before_recheck();
    // The two names were looked up one after the other. An `eidnara.json` renamed to
    // `eidnara.jsonc` between them was missed by both, so an answer read there stands only
    // while `eidnara.jsonc` is still cleanly absent: not found, and not under a directory that
    // cannot be reached ([`unreachable_ancestor`]). The check is a sample too: it does not see
    // both names absent at once, as an editor that moves the file aside before it writes it
    // again leaves them, and that moment reads as no document.
    if fs::symlink_metadata(&jsonc).is_err_and(|error| {
        error.kind() == io::ErrorKind::NotFound && !unreachable_ancestor(&jsonc)
    }) {
        consent
    } else {
        PastedTextConsent::Off
    }
}

/// What the user document at `path` says of `memory.pasted_text.enabled`: `None` when its open
/// reports that it is not found, and otherwise the document's answer ([`consent_of`]), off for
/// a name that cannot be opened or read. A name that is not found under a directory that
/// cannot be reached, a link on the way to it whose target is not there or whose state cannot
/// be taken, reads off ([`unreachable_ancestor`]): the document may be there for the user and
/// not for this read.
///
/// The read is the bounded read of every configuration file, which refuses a link at the
/// name, a FIFO, and anything else that is no regular file. The stamp of the entry at the
/// path after the read (device, inode, length, modification and change times) must be the
/// stamp of the file the read opened: a rewrite in place during the read can join the start
/// of one version to the end of another, and such a read gives `false`, as does a stamp that
/// cannot be taken. Both stamps are samples, and a rewrite that keeps every field, as two
/// writes of one length within one tick of a coarse clock can, is not seen.
fn consent_in(path: &Path, default: bool) -> Option<PastedTextConsent> {
    consent_in_observing(path, default, read_opened_file, || ())
}

/// Whether a directory on the way to `path` cannot be reached: a link whose target is not
/// there, or an entry whose state cannot be taken for another reason than that it is not
/// found. A directory that is simply missing can be reached, and its document is absent.
fn unreachable_ancestor(path: &Path) -> bool {
    path.ancestors()
        .skip(1)
        .any(|dir| match fs::symlink_metadata(dir) {
            Ok(meta) => meta.file_type().is_symlink() && fs::metadata(dir).is_err(),
            Err(error) => error.kind() != io::ErrorKind::NotFound,
        })
}

/// [`consent_in`], reading the opened file with `read`, and with `after_read` called between
/// the read and the second stamp, for a test that fails the read or rewrites the file there.
/// Only the open's not-found is absence: a failure of the read after the open, a not-found
/// one included, is a file that cannot be read.
fn consent_in_observing(
    path: &Path,
    default: bool,
    read: impl FnOnce(&fs::File, u64) -> io::Result<(Vec<u8>, FileStamp)>,
    after_read: impl FnOnce(),
) -> Option<PastedTextConsent> {
    let file = match open_config_file(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return unreachable_ancestor(path).then_some(PastedTextConsent::Off);
        }
        Err(_) => return Some(PastedTextConsent::Off),
    };
    let read = read(&file, MAX_CONFIG_TIER_BYTES).and_then(|(bytes, before)| {
        after_read();
        // A read whose length is not the length the open found is no clean read either.
        if bytes.len() as u64 == before.len && FileStamp::of(&fs::symlink_metadata(path)?) == before
        {
            Ok(bytes)
        } else {
            Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the document changed while it was read",
            ))
        }
    });
    Some(consent_of(read, default))
}

/// The key as the bytes read from a user document give it: `default` for a document without
/// the key, opted out for the key `false` in a document read cleanly, and off for a read that
/// failed and for every other document [`pasted_text_consent`] reads as off.
fn consent_of(read: io::Result<Vec<u8>>, default: bool) -> PastedTextConsent {
    let Ok(Ok(raw)) = read.map(String::from_utf8) else {
        return PastedTextConsent::Off;
    };
    let stripped = strip_jsonc(&raw);
    // A member written twice in one object leaves only its last value in the parsed document, so
    // an opt-out or a reference key in the first would not be seen: such a document reads as off.
    if serde_json::from_str::<NoDuplicateMembers>(&stripped).is_err() {
        return PastedTextConsent::Off;
    }
    let Ok(user) = serde_json::from_str::<Value>(&stripped) else {
        return PastedTextConsent::Off;
    };
    let mut rejections = Vec::new();
    authority_rejections(&user, true, &mut rejections);
    if !rejections.is_empty() {
        return PastedTextConsent::Off;
    }
    // A reference key anywhere, and the key written anywhere but in its own place, may hold the
    // opt-out the user meant ([`holds_a_misplaced_key`]).
    if holds_a_misplaced_key(&user, &mut Vec::new()) {
        return PastedTextConsent::Off;
    }
    // A member that nothing names where the members are fixed may be a misspelled or misplaced
    // switch or key, such as a flat `pasted_text_enabled`, a `memroy` block or a `pasted_txt`
    // inside `memory.auto_search`; the plugins refuse such a file ([`holds_an_unknown_member`]).
    if holds_an_unknown_member(&user, Some(plugin_config_schema()), &mut Vec::new()) {
        return PastedTextConsent::Off;
    }
    // The plugin's own switch at the top of the document: a value that is not `true` withdraws
    // the consent this key rests on, as the capture switches below do.
    let plugin_off = user
        .get("enabled")
        .is_some_and(|value| value.as_bool() != Some(true));
    // `memory`, then `pasted_text`, then `enabled`: an entry on the way that is absent leaves
    // the default, and one that is present and is no object gives off.
    let Some(memory) = user.get("memory") else {
        return if plugin_off {
            PastedTextConsent::Off
        } else {
            PastedTextConsent::of_default(default)
        };
    };
    let Some(memory) = memory.as_object() else {
        return PastedTextConsent::Off;
    };
    // The three switches capture needs (`memory_capture::capture_enabled`). Capture reads them
    // from the settings a route saved when it was bound, where a value of another type than a
    // boolean reads as the default, on. A value in the user's document that is not `true`
    // withdraws the consent this key rests on, also for a route bound before it was written;
    // the key's own `false` beside it is still the user's opt-out.
    let withdrawn = plugin_off
        || ["enabled", "auto_capture", "auto_promote"]
            .iter()
            .any(|switch| {
                memory
                    .get(*switch)
                    .is_some_and(|value| value.as_bool() != Some(true))
            });
    let Some(entry) = memory.get("pasted_text") else {
        return if withdrawn {
            PastedTextConsent::Off
        } else {
            PastedTextConsent::of_default(default)
        };
    };
    let Some(entry) = entry.as_object() else {
        return PastedTextConsent::Off;
    };
    // `enabled` is the block's one member. Another one is a reference the plugins expand, a
    // misspelled `enabled`, or a member this build does not know, and none of them is read as
    // the user's consent.
    if entry.keys().any(|key| key != "enabled") {
        return PastedTextConsent::Off;
    }
    match entry.get("enabled").map(Value::as_bool) {
        Some(Some(false)) => PastedTextConsent::OptedOut,
        Some(None) => PastedTextConsent::Off,
        _ if withdrawn => PastedTextConsent::Off,
        None => PastedTextConsent::of_default(default),
        Some(Some(true)) => PastedTextConsent::On,
    }
}

/// The user configuration base [`pasted_text_consent`] reads, as text a plugin can name it in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ConfigBaseText {
    /// No variable gives a base: the key takes its default.
    None,
    /// The base holds bytes that are no UTF-8 text, which no plugin can name.
    Unrepresentable,
    /// The base folded as the plugins fold it (`fold_config_base`), as a plugin names it.
    Text(String),
}

/// The base [`pasted_text_consent`] reads under `XDG_CONFIG_HOME` and `HOME`, folded as the
/// plugins fold the base they read (`eidnaraUserConfigBasePath`), so that a plugin that resolves
/// the same file names it in the same text.
pub(crate) fn pasted_text_config_base(
    xdg_config_home: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
) -> ConfigBaseText {
    match user_config_base_from(xdg_config_home, home) {
        None => ConfigBaseText::None,
        Some(written) => match fold_config_base(&written).into_os_string().into_string() {
            Ok(text) => ConfigBaseText::Text(text),
            Err(_) => ConfigBaseText::Unrepresentable,
        },
    }
}

/// `base` folded as the plugins' `path.join` folds it, by the text alone: a `.` is dropped and
/// a `..` removes the name before it, never above the root. It names the file the plugins read,
/// also where the file system would follow a link before the `..` or fail on a missing name
/// before it.
fn fold_config_base(base: &Path) -> PathBuf {
    let mut folded = PathBuf::new();
    for component in base.components() {
        match component {
            std::path::Component::ParentDir => {
                folded.pop();
            }
            std::path::Component::CurDir => {}
            named => folded.push(named),
        }
    }
    folded
}

/// A CWD-relative fallback would let the untrusted project tree supply user-tier-only keys, so empty and relative values yield no user tier.
///
/// The values are taken as the bytes they hold: a value that is no UTF-8 text names its
/// directory like any other.
fn user_config_base_from<V: AsRef<std::ffi::OsStr> + ?Sized>(
    xdg_config_home: Option<&V>,
    home: Option<&V>,
) -> Option<PathBuf> {
    fn absolute<V: AsRef<std::ffi::OsStr> + ?Sized>(value: Option<&V>) -> Option<&Path> {
        value
            .map(|value| Path::new(value.as_ref()))
            .filter(|path| !path.as_os_str().is_empty() && path.is_absolute())
    }
    if let Some(xdg) = absolute(xdg_config_home) {
        return Some(xdg.join("eidnara/eidnara"));
    }
    Some(absolute(home)?.join(".config/eidnara/eidnara"))
}

/// `base` ends in a name without an extension, so appending `.jsonc` names the
/// same path as `with_extension("jsonc")`.
fn discover_tier(base: PathBuf) -> SourceIdentity {
    let mut jsonc = base.into_os_string();
    jsonc.push(".jsonc");
    let (jsonc, exists) = SourceIdentity::lstat(jsonc.into());
    if exists {
        return jsonc;
    }
    let (json, exists) = SourceIdentity::lstat(jsonc.path.with_extension("json"));
    if exists { json } else { jsonc }
}

/// Largest config tier file read. A project controls its own `.eidnara`
/// directory, so the read is bounded before the daemon allocates for it.
const MAX_CONFIG_TIER_BYTES: u64 = 1 << 20;

/// Largest guidance override file read; the same order as a config tier.
const MAX_GUIDANCE_OVERRIDE_BYTES: u64 = 1 << 20;

/// Reads at most `MAX_CONFIG_TIER_BYTES` from `path`; a longer file is an
/// `InvalidData` error and reports as an ignored tier, not as absent.
fn read_bounded_config(path: &Path) -> io::Result<(String, FileStamp)> {
    let (bytes, stamp) = read_bounded_file(path, MAX_CONFIG_TIER_BYTES)?;
    let text = String::from_utf8(bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok((text, stamp))
}

/// Reads at most `limit` bytes from `path` and returns them with the stamp of
/// the opened file; a longer file is `InvalidData`. The bound is enforced on
/// bytes read, not on a size sampled beforehand, so a file growing under the
/// read cannot exceed it.
fn read_bounded_file(path: &Path, limit: u64) -> io::Result<(Vec<u8>, FileStamp)> {
    read_opened_file(&open_config_file(path)?, limit)
}

/// Opens `path` for a bounded read, without following a link at it.
fn open_config_file(path: &Path) -> io::Result<fs::File> {
    // A FIFO or device at a project-controlled path would block the open or
    // the read while the config mutex is held; `NONBLOCK` keeps the open from
    // waiting on a writer and the descriptor's own type settles what was
    // reached before any byte is read.
    Ok(rustix::fs::open(
        path,
        rustix::fs::OFlags::RDONLY
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::NONBLOCK
            | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    )
    .map_err(io::Error::from)?
    .into())
}

/// The bounded read of [`read_bounded_file`] on the file [`open_config_file`] opened.
fn read_opened_file(file: &fs::File, limit: u64) -> io::Result<(Vec<u8>, FileStamp)> {
    use std::io::Read;

    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not a regular file",
        ));
    }
    // Sized from the opened file's length, so a file that holds still is read in one call plus the call that sees its end.
    let mut raw = Vec::with_capacity(
        usize::try_from(metadata.len().min(limit))
            .unwrap_or(0)
            .saturating_add(1),
    );
    file.take(limit + 1).read_to_end(&mut raw)?;
    if raw.len() as u64 > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("config file exceeds {limit} bytes"),
        ));
    }
    Ok((raw, FileStamp::of(&metadata)))
}

/// Whether a failed tier read reads as a missing tier: the read reports `NotFound`, or the `NOFOLLOW` open reports `ELOOP` and `fs::exists` then finds no file at the final link's target, as tier discovery reads a dangling link, and a link removed between that open and `fs::exists` reads the same. Every other failure sets `warning`, and a tier holding a warning is read again at each lookup.
fn reads_as_missing(error: &io::Error, path: &Path) -> bool {
    error.kind() == io::ErrorKind::NotFound
        || (error.raw_os_error() == Some(libc::ELOOP) && fs::exists(path).ok() == Some(false))
}

fn read_tier_cached(cache: &mut TierConfig, path: PathBuf) -> Option<Value> {
    let identity = SourceIdentity::of(&path);
    let settled = SystemTime::now() - RECENT_CHANGE_MARGIN;
    if cache.path == path && cache.settled && identity.describes(cache) {
        return cache.value.clone();
    }
    cache.path = path.clone();
    let shown = path.display();
    (cache.value, cache.stamp, cache.warning) = match read_bounded_config(&path) {
        Ok((raw, stamp)) => match serde_json::from_str(&strip_jsonc(&raw)) {
            Ok(value) => (Some(value), Some(stamp), None),
            Err(error) => (
                None,
                None,
                Some(format!(
                    "config file {shown} is not valid JSONC ({error}); ignoring it"
                )),
            ),
        },
        Err(error) if reads_as_missing(&error, &path) => (None, None, None),
        Err(error) => (
            None,
            None,
            Some(format!(
                "config file {shown} could not be read ({error}); ignoring it"
            )),
        ),
    };
    cache.settled = cache.stamp == identity.stamp && identity.changed_before(settled);
    cache.value.clone()
}

#[cfg(test)]
fn merge_tiers(user: Option<&Value>, project: Option<&Value>) -> DaemonConfig {
    let (cfg, warnings) = merge_tiers_with_warnings(user, project);
    emit_warnings(warnings);
    cfg
}

fn emit_warnings(warnings: Vec<String>) {
    for warning in warnings {
        eprintln!("daemon: config warning: {warning}");
    }
}

/// The guidance override file the user tier names; a relative path resolves
/// from the user config directory.
fn guidance_override_path(user: Option<&Value>, user_config_path: &Path) -> Option<PathBuf> {
    let configured_path = user
        .and_then(|value| value.pointer(ConfigKey::PromptSurfaceGuidanceOverridePath.pointer()))
        .and_then(Value::as_str)
        .filter(|configured_path| !configured_path.is_empty())?;
    let configured_path = Path::new(configured_path);
    Some(if configured_path.is_absolute() {
        configured_path.to_path_buf()
    } else {
        user_config_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(configured_path)
    })
}

/// Applies the override at `path` and returns the stamp of the file it read,
/// or `None` with a warning pushed.
fn resolve_user_guidance_override(
    cfg: &mut DaemonConfig,
    path: &Path,
    warnings: &mut Vec<String>,
) -> Option<FileStamp> {
    cfg.prompt_surface_guidance_override = None;
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            warnings.push(format!(
                "prompt_surface.guidance_override_path ({}) could not be read ({error}); using built-in guidance.",
                path.display()
            ));
            return None;
        }
    };
    if !metadata.is_file() {
        warnings.push(format!(
            "prompt_surface.guidance_override_path ({}) is not a file; using built-in guidance.",
            path.display()
        ));
        return None;
    }

    if metadata.len() > MAX_GUIDANCE_OVERRIDE_BYTES {
        warnings.push(format!(
            "prompt_surface.guidance_override_path ({}) exceeds {MAX_GUIDANCE_OVERRIDE_BYTES} bytes; using built-in guidance.",
            path.display()
        ));
        return None;
    }
    let (bytes, stamp) = match read_bounded_file(path, MAX_GUIDANCE_OVERRIDE_BYTES) {
        Ok(read) => read,
        Err(error) => {
            warnings.push(format!(
                "prompt_surface.guidance_override_path ({}) could not be read ({error}); using built-in guidance.",
                path.display()
            ));
            return None;
        }
    };
    let content = String::from_utf8_lossy(&bytes).into_owned();
    if content.trim().is_empty() {
        warnings.push(format!(
            "prompt_surface.guidance_override_path ({}) is empty; using built-in guidance.",
            path.display()
        ));
        return None;
    }

    let markers = guidance_marker_count(&content);
    if markers != 1 {
        warnings.push(format!(
            "prompt_surface.guidance_override_path ({}) must contain exactly one {:?} section marker; found {markers}. Using built-in guidance.",
            path.display(),
            GUIDANCE_MARKER
        ));
        return None;
    }

    cfg.prompt_surface_guidance_override = Some(content);
    Some(stamp)
}

const GUIDANCE_MARKER: &str = "## Eidnara";

fn guidance_marker_count(content: &str) -> usize {
    content
        .split('\n')
        .filter(|line| {
            let line = line.strip_suffix('\r').unwrap_or(line);
            line.strip_prefix(GUIDANCE_MARKER)
                .is_some_and(|suffix| suffix.bytes().all(|byte| matches!(byte, b' ' | b'\t')))
        })
        .count()
}

/// Who may set a configuration key. Every key the tier merge consumes carries
/// exactly one class; the project tier is applied through this class only.
#[derive(Debug, Clone, Copy)]
pub enum TierClass {
    /// The project tier is ignored with a warning.
    UserOnly,
    /// The project tier overrides the user tier.
    ProjectAllowed,
    /// The project tier may only raise the bar: a higher threshold or a closed
    /// gate. `tighter(before, after)` decides whether the project's value moved
    /// the effective config in that direction; any other change is ignored with
    /// a warning.
    ProjectRaiseOnly {
        tighter: fn(&DaemonConfig, &DaemonConfig) -> bool,
    },
}

/// Every JSON pointer the tier merge reads. A key is read by `apply_key` and
/// classified by `tier_class`; both matches are exhaustive, so a variant added
/// without a read or a classification does not compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigKey {
    HistorySummarizerModuleModel,
    HistorySummarizerModuleFallbackModels,
    HistorySummarizerModel,
    HistorySummarizerFallbackModels,
    ExecuteThresholdPercentage,
    CompactionEnabled,
    MemoryEnabled,
    MemoryAutoInjectEnabled,
    MemoryAutoCapture,
    MemoryPastedTextEnabled,
    SourceCaptureEnabled,
    ContradictionCandidatesEnabled,
    VerifierEnabled,
    MemoryReviewerEnabled,
    MemoryReviewerModel,
    MemoryReviewerStage1Model,
    MemoryReviewerApply,
    MemoryReviewerClassifier,
    MemoryReviewerReview,
    MemoryStatementReadingEnabled,
    MemoryStatementReadingModel,
    MemoryStatementReadingChanges,
    AutoSearchEnabled,
    AutoSearchScoreThreshold,
    AutoSearchMinPromptChars,
    TerseTextCompressionEnabled,
    TerseTextCompressionMinChars,
    MemoryInjectionBudgetTokens,
    MemoryBudgetTokens,
    UserProfileBudgetTokens,
    MemoryAutoPromote,
    MemoryClassifierReviewUserMemoriesSchedule,
    UserMemoriesEnabled,
    HistorySummarizerContextLimitTokens,
    SmartDrops,
    MemoryClassifierInjectDocs,
    ProjectDocsFiles,
    TemporalAwareness,
    PromptSurfaceGuidanceOverrideText,
    PromptSurfaceGuidanceOverridePath,
    CacheTtl,
}

impl ConfigKey {
    /// Application order. `MemoryClassifierReviewUserMemoriesSchedule` follows
    /// `UserMemoriesEnabled` so a schedule wins when a tier sets both. Every
    /// other key that defers to a sibling (`HistorySummarizerModel` to
    /// `HistorySummarizerModuleModel`, `MemoryBudgetTokens` to
    /// `MemoryInjectionBudgetTokens`) checks the sibling's presence in the tier.
    pub const ALL: &'static [Self] = &[
        Self::HistorySummarizerModuleModel,
        Self::HistorySummarizerModuleFallbackModels,
        Self::HistorySummarizerModel,
        Self::HistorySummarizerFallbackModels,
        Self::ExecuteThresholdPercentage,
        Self::CompactionEnabled,
        Self::MemoryEnabled,
        Self::MemoryAutoInjectEnabled,
        Self::MemoryAutoCapture,
        Self::MemoryPastedTextEnabled,
        Self::SourceCaptureEnabled,
        Self::ContradictionCandidatesEnabled,
        Self::VerifierEnabled,
        Self::MemoryReviewerEnabled,
        Self::MemoryReviewerModel,
        Self::MemoryReviewerStage1Model,
        Self::MemoryReviewerApply,
        Self::MemoryReviewerClassifier,
        Self::MemoryReviewerReview,
        Self::MemoryStatementReadingEnabled,
        Self::MemoryStatementReadingModel,
        Self::MemoryStatementReadingChanges,
        Self::AutoSearchEnabled,
        Self::AutoSearchScoreThreshold,
        Self::AutoSearchMinPromptChars,
        Self::TerseTextCompressionEnabled,
        Self::TerseTextCompressionMinChars,
        Self::MemoryInjectionBudgetTokens,
        Self::MemoryBudgetTokens,
        Self::UserProfileBudgetTokens,
        Self::MemoryAutoPromote,
        Self::UserMemoriesEnabled,
        Self::MemoryClassifierReviewUserMemoriesSchedule,
        Self::HistorySummarizerContextLimitTokens,
        Self::SmartDrops,
        Self::MemoryClassifierInjectDocs,
        Self::ProjectDocsFiles,
        Self::TemporalAwareness,
        Self::PromptSurfaceGuidanceOverrideText,
        Self::PromptSurfaceGuidanceOverridePath,
        Self::CacheTtl,
    ];

    pub const fn pointer(self) -> &'static str {
        match self {
            Self::HistorySummarizerModuleModel => "/history_summarizer/module_model",
            Self::HistorySummarizerModuleFallbackModels => {
                "/history_summarizer/module_fallback_models"
            }
            Self::HistorySummarizerModel => "/history_summarizer/model",
            Self::HistorySummarizerFallbackModels => "/history_summarizer/fallback_models",
            Self::ExecuteThresholdPercentage => "/execute_threshold_percentage",
            Self::CompactionEnabled => "/compaction/enabled",
            Self::MemoryEnabled => "/memory/enabled",
            Self::MemoryAutoInjectEnabled => "/memory/auto_inject/enabled",
            Self::MemoryAutoCapture => "/memory/auto_capture",
            Self::MemoryPastedTextEnabled => "/memory/pasted_text/enabled",
            Self::SourceCaptureEnabled => "/source_capture/enabled",
            Self::ContradictionCandidatesEnabled => "/contradiction_candidates/enabled",
            Self::VerifierEnabled => "/verifier/enabled",
            Self::MemoryReviewerEnabled => "/memory_reviewer/enabled",
            Self::MemoryReviewerModel => "/memory_reviewer/model",
            Self::MemoryReviewerStage1Model => "/memory_reviewer/stage1_model",
            Self::MemoryReviewerApply => "/memory_reviewer/apply",
            Self::MemoryReviewerClassifier => "/memory_reviewer/classifier",
            Self::MemoryReviewerReview => "/memory_reviewer/review",
            Self::MemoryStatementReadingEnabled => "/memory/statement_reading/enabled",
            Self::MemoryStatementReadingModel => "/memory/statement_reading/model",
            Self::MemoryStatementReadingChanges => "/memory/statement_reading/changes",
            Self::AutoSearchEnabled => "/memory/auto_search/enabled",
            Self::AutoSearchScoreThreshold => "/memory/auto_search/score_threshold",
            Self::AutoSearchMinPromptChars => "/memory/auto_search/min_prompt_chars",
            Self::TerseTextCompressionEnabled => "/terse_text_compression/enabled",
            Self::TerseTextCompressionMinChars => "/terse_text_compression/min_chars",
            Self::MemoryInjectionBudgetTokens => "/memory/injection_budget_tokens",
            Self::MemoryBudgetTokens => "/memory/budget_tokens",
            Self::UserProfileBudgetTokens => "/memory/user_profile_budget_tokens",
            Self::MemoryAutoPromote => "/memory/auto_promote",
            Self::MemoryClassifierReviewUserMemoriesSchedule => {
                "/memory_classifier/tasks/review-user-memories/schedule"
            }
            Self::UserMemoriesEnabled => "/user_memories/enabled",
            Self::HistorySummarizerContextLimitTokens => "/history_summarizer/context_limit_tokens",
            Self::SmartDrops => "/smart_drops",
            Self::MemoryClassifierInjectDocs => "/memory_classifier/inject_docs",
            Self::ProjectDocsFiles => "/project_docs/files",
            Self::TemporalAwareness => "/temporal_awareness",
            Self::PromptSurfaceGuidanceOverrideText => "/prompt_surface/guidance_override_text",
            Self::PromptSurfaceGuidanceOverridePath => "/prompt_surface/guidance_override_path",
            Self::CacheTtl => "/cache_ttl",
        }
    }

    /// Whether this key can select a model, spend model budget, run an
    /// unattended task, widen what such a task reads, or retain conversation
    /// bytes. Privileged keys are
    /// never `ProjectAllowed`; a `const` assertion below checks that at compile
    /// time.
    ///
    /// `cache_ttl` is the idle interval after which the history_summarizer fires on its
    /// own (`scheduler::should_execute`), so it spends model budget.
    pub const fn privileged(self) -> bool {
        match self {
            Self::HistorySummarizerModuleModel
            | Self::HistorySummarizerModuleFallbackModels
            | Self::HistorySummarizerModel
            | Self::HistorySummarizerFallbackModels
            | Self::MemoryInjectionBudgetTokens
            | Self::MemoryBudgetTokens
            | Self::UserProfileBudgetTokens
            | Self::HistorySummarizerContextLimitTokens
            | Self::MemoryClassifierReviewUserMemoriesSchedule
            | Self::UserMemoriesEnabled
            | Self::MemoryClassifierInjectDocs
            | Self::ProjectDocsFiles
            | Self::MemoryAutoCapture
            | Self::MemoryPastedTextEnabled
            | Self::SourceCaptureEnabled
            | Self::ContradictionCandidatesEnabled
            | Self::VerifierEnabled
            | Self::MemoryReviewerEnabled
            | Self::MemoryReviewerModel
            | Self::MemoryReviewerStage1Model
            | Self::MemoryReviewerApply
            | Self::MemoryReviewerClassifier
            | Self::MemoryReviewerReview
            | Self::MemoryStatementReadingEnabled
            | Self::MemoryStatementReadingModel
            | Self::MemoryStatementReadingChanges
            | Self::CacheTtl => true,
            Self::ExecuteThresholdPercentage
            | Self::CompactionEnabled
            | Self::MemoryEnabled
            | Self::MemoryAutoInjectEnabled
            | Self::AutoSearchEnabled
            | Self::AutoSearchScoreThreshold
            | Self::AutoSearchMinPromptChars
            | Self::TerseTextCompressionEnabled
            | Self::TerseTextCompressionMinChars
            | Self::MemoryAutoPromote
            | Self::SmartDrops
            | Self::TemporalAwareness
            | Self::PromptSurfaceGuidanceOverrideText
            | Self::PromptSurfaceGuidanceOverridePath => false,
        }
    }

    pub const fn tier_class(self) -> TierClass {
        match self {
            Self::HistorySummarizerModuleModel
            | Self::HistorySummarizerModuleFallbackModels
            | Self::HistorySummarizerModel
            | Self::HistorySummarizerFallbackModels
            | Self::CompactionEnabled
            | Self::MemoryAutoInjectEnabled
            | Self::MemoryInjectionBudgetTokens
            | Self::MemoryBudgetTokens
            | Self::UserProfileBudgetTokens
            | Self::MemoryClassifierReviewUserMemoriesSchedule
            | Self::HistorySummarizerContextLimitTokens
            | Self::MemoryClassifierInjectDocs
            | Self::ProjectDocsFiles
            | Self::MemoryAutoCapture
            | Self::MemoryPastedTextEnabled
            | Self::SourceCaptureEnabled
            | Self::ContradictionCandidatesEnabled
            | Self::VerifierEnabled
            | Self::MemoryReviewerEnabled
            | Self::MemoryReviewerModel
            | Self::MemoryReviewerStage1Model
            | Self::MemoryReviewerApply
            | Self::MemoryReviewerClassifier
            | Self::MemoryReviewerReview
            | Self::MemoryStatementReadingEnabled
            | Self::MemoryStatementReadingModel
            | Self::MemoryStatementReadingChanges
            | Self::PromptSurfaceGuidanceOverrideText
            | Self::PromptSurfaceGuidanceOverridePath
            | Self::CacheTtl => TierClass::UserOnly,
            Self::MemoryEnabled
            | Self::AutoSearchEnabled
            | Self::AutoSearchScoreThreshold
            | Self::AutoSearchMinPromptChars
            | Self::TerseTextCompressionEnabled
            | Self::TerseTextCompressionMinChars
            | Self::MemoryAutoPromote
            | Self::SmartDrops
            | Self::TemporalAwareness => TierClass::ProjectAllowed,
            Self::ExecuteThresholdPercentage => TierClass::ProjectRaiseOnly {
                tighter: |before, after| {
                    after.execute_threshold_percentage > before.execute_threshold_percentage
                },
            },
            Self::UserMemoriesEnabled => TierClass::ProjectRaiseOnly {
                tighter: |before, after| {
                    before.user_memory_collection_enabled && !after.user_memory_collection_enabled
                },
            },
        }
    }
}

/// Every privileged key denies the project tier. A privileged key classified
/// `ProjectAllowed` fails to compile.
const _: () = {
    let mut index = 0;
    while index < ConfigKey::ALL.len() {
        let key = ConfigKey::ALL[index];
        assert!(
            !(key.privileged() && matches!(key.tier_class(), TierClass::ProjectAllowed)),
            "a privileged configuration key is project-allowed"
        );
        index += 1;
    }
};

pub(crate) fn merge_tiers_with_warnings(
    user: Option<&Value>,
    project: Option<&Value>,
) -> (DaemonConfig, Vec<String>) {
    let mut cfg = DaemonConfig::default();
    let mut warnings = Vec::new();

    if let Some(user) = user {
        for key in ConfigKey::ALL {
            apply_key(&mut cfg, user, *key, &mut warnings);
        }
    }

    if let Some(project) = project {
        for key in ConfigKey::ALL {
            if project.pointer(key.pointer()).is_none() {
                continue;
            }
            match key.tier_class() {
                TierClass::UserOnly => warnings.push(format!(
                    "ignoring {} from project tier; setting is user-tier only",
                    key.pointer()
                )),
                TierClass::ProjectAllowed => apply_key(&mut cfg, project, *key, &mut warnings),
                TierClass::ProjectRaiseOnly { tighter } => {
                    let mut candidate = cfg.clone();
                    apply_key(&mut candidate, project, *key, &mut warnings);
                    if tighter(&cfg, &candidate) {
                        cfg = candidate;
                    } else if candidate != cfg {
                        warnings.push(format!(
                            "ignoring {} from project tier; project tier may only raise it",
                            key.pointer()
                        ));
                    }
                }
            }
        }
    }

    cfg.execute_threshold_percentage = cfg
        .execute_threshold_percentage
        .clamp(1.0, MAX_EXECUTE_THRESHOLD_PERCENTAGE);
    dedup_preserving_order(&mut cfg.model_chain);
    // A review starts from the message blocks a memory cites and from later source text that overlaps it, so the switch carries the two consents that produce those rows.
    if cfg.memory_reviewer.enabled {
        cfg.source_capture_enabled = true;
        cfg.contradiction_candidates_enabled = true;
    }
    (cfg, warnings)
}

/// Read one key from `tier` into `cfg`. Absent or malformed leaves leave `cfg`
/// unchanged.
fn apply_key(cfg: &mut DaemonConfig, tier: &Value, key: ConfigKey, warnings: &mut Vec<String>) {
    let pointer = key.pointer();
    match key {
        ConfigKey::HistorySummarizerModuleModel => {
            let models = chain_models(tier, pointer, warnings);
            cfg.model_chain.extend(models);
        }
        ConfigKey::HistorySummarizerModuleFallbackModels => {
            let models = chain_models(tier, pointer, warnings);
            if module_model_selected(tier) {
                cfg.model_chain.extend(models);
            }
        }
        ConfigKey::HistorySummarizerModel | ConfigKey::HistorySummarizerFallbackModels => {
            let models = chain_models(tier, pointer, warnings);
            if !module_model_selected(tier) {
                cfg.model_chain.extend(models);
            }
        }
        ConfigKey::ExecuteThresholdPercentage => {
            if let Some(threshold) = number_at(tier, pointer) {
                cfg.execute_threshold_percentage = threshold;
            }
        }
        ConfigKey::CompactionEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.compaction_enabled = enabled;
            }
        }
        ConfigKey::MemoryEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.memory_enabled = enabled;
            }
        }
        ConfigKey::MemoryAutoInjectEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.memory_auto_inject = enabled;
            }
        }
        ConfigKey::MemoryAutoCapture => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.memory_auto_capture = enabled;
            }
        }
        ConfigKey::MemoryPastedTextEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.memory_pasted_text = enabled;
            }
        }
        ConfigKey::SourceCaptureEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.source_capture_enabled = enabled;
            }
        }
        ConfigKey::ContradictionCandidatesEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.contradiction_candidates_enabled = enabled;
            }
        }
        ConfigKey::VerifierEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.verifier_enabled = enabled;
            }
        }
        ConfigKey::MemoryReviewerEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.memory_reviewer.enabled = enabled;
            }
        }
        ConfigKey::MemoryStatementReadingEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.statement_reading.enabled = enabled;
            }
        }
        ConfigKey::MemoryStatementReadingChanges => {
            if let Some(changes) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.statement_reading.changes = changes;
            }
        }
        ConfigKey::MemoryStatementReadingModel => {
            if let Some(model) = tier.pointer(pointer).and_then(Value::as_str) {
                // A reading work item names this model, so the model meets the bounds capture applies to every model a work item names.
                match model_reference(model) {
                    Ok(model)
                        if model.is_none_or(crate::memory_capture::valid_capture_model) =>
                    {
                        cfg.statement_reading.model = model.map(ToOwned::to_owned);
                    }
                    _ => warnings.push(format!(
                        "ignoring {pointer}: expected a literal provider/model of at most 512 bytes without control characters or {{env:}} or {{file:}} references; readings use the model that extracts the message"
                    )),
                }
            }
        }
        ConfigKey::MemoryReviewerModel => {
            if let Some(model) = tier.pointer(pointer).and_then(Value::as_str) {
                // The host's model execution takes a canonical `provider/model`; any other spelling leaves the History Summarizer's model in place.
                match model_reference(model) {
                    Ok(model) => cfg.memory_reviewer.model = model.map(ToOwned::to_owned),
                    Err(()) => warnings.push(format!(
                        "ignoring {pointer}: expected a literal provider/model without {{env:}} or {{file:}} references; reviews use the history summarizer's model"
                    )),
                }
            }
        }
        ConfigKey::MemoryReviewerStage1Model => {
            if let Some(model) = tier.pointer(pointer).and_then(Value::as_str) {
                match model_reference(model) {
                    Ok(model) => cfg.memory_reviewer.stage1_model = model.map(ToOwned::to_owned),
                    Err(()) => warnings.push(format!(
                        "ignoring {pointer}: expected a literal provider/model without {{env:}} or {{file:}} references; stage 1 uses the default derived from the review model"
                    )),
                }
            }
        }
        ConfigKey::MemoryReviewerApply => {
            if let Some(mode) = tier.pointer(pointer).and_then(Value::as_str) {
                match ReviewApply::parse(mode) {
                    Some(mode) => cfg.memory_reviewer.apply = mode,
                    None => warnings.push(format!(
                        "ignoring {pointer}: expected propose, contest, or apply; the mode stays contest"
                    )),
                }
            }
        }
        ConfigKey::MemoryReviewerReview => {
            if let Some(scope) = tier.pointer(pointer).and_then(Value::as_str) {
                match ReviewScope::parse(scope) {
                    Some(scope) => cfg.memory_reviewer.review = scope,
                    None => warnings.push(format!(
                        "ignoring {pointer}: expected session or memory; the switch reviews each session at its end"
                    )),
                }
            }
        }
        ConfigKey::MemoryReviewerClassifier => {
            if let Some(classifier) = tier.pointer(pointer).and_then(Value::as_str) {
                // A harness looks a classifier up by provider and model id, so only the literal `provider/model` form names one.
                match model_reference(classifier) {
                    Ok(None) => {}
                    Ok(Some(classifier))
                        if classifier.len() <= MAX_CLASSIFIER_REF_BYTES
                            && !classifier.chars().any(char::is_control) =>
                    {
                        cfg.memory_reviewer.classifier = Some(classifier.to_string());
                    }
                    _ => warnings.push(format!(
                        "ignoring {pointer}: expected a literal provider/model of at most {MAX_CLASSIFIER_REF_BYTES} bytes without control characters or {{env:}} or {{file:}} references; the stage-1 chat model decides each review"
                    )),
                }
            }
        }
        ConfigKey::AutoSearchEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.auto_search.enabled = enabled;
            }
        }
        ConfigKey::AutoSearchScoreThreshold => {
            if let Some(threshold) = number_at(tier, pointer) {
                cfg.auto_search.score_threshold = threshold.clamp(0.3, 0.95);
            }
        }
        ConfigKey::AutoSearchMinPromptChars => {
            if let Some(min_prompt_chars) = positive_usize_at(tier, pointer) {
                cfg.auto_search.min_prompt_chars = min_prompt_chars.clamp(5, 500);
            }
        }
        ConfigKey::TerseTextCompressionEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.terse_text_compression.enabled = enabled;
            }
        }
        ConfigKey::TerseTextCompressionMinChars => {
            if let Some(min_chars) = positive_usize_at(tier, pointer) {
                cfg.terse_text_compression.min_size = min_chars.clamp(100, 10_000);
            }
        }
        ConfigKey::MemoryInjectionBudgetTokens => {
            if let Some(budget) = number_at(tier, pointer) {
                cfg.memory_budget_tokens = budget.max(1.0);
            }
        }
        ConfigKey::MemoryBudgetTokens => {
            if number_at(tier, ConfigKey::MemoryInjectionBudgetTokens.pointer()).is_none()
                && let Some(budget) = number_at(tier, pointer)
            {
                cfg.memory_budget_tokens = budget.max(1.0);
            }
            if tier.pointer(pointer).is_some() {
                warnings.push(
                    "deprecated key /memory/budget_tokens in user tier; use /memory/injection_budget_tokens"
                        .to_string(),
                );
            }
        }
        ConfigKey::UserProfileBudgetTokens => {
            if let Some(budget) = number_at(tier, pointer) {
                cfg.user_profile_budget_tokens = budget.max(1.0);
            }
        }
        ConfigKey::MemoryAutoPromote => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.auto_promote = enabled;
            }
        }
        ConfigKey::MemoryClassifierReviewUserMemoriesSchedule => {
            if let Some(schedule) = tier.pointer(pointer).and_then(Value::as_str) {
                let schedule = schedule.trim();
                cfg.user_memory_collection_enabled = !schedule.is_empty();
                if schedule.is_empty() {
                    cfg.memory_classifier_review_user_memories_schedule = None;
                } else if crate::conditional_note_evaluation::is_valid_conditional_note_cron(
                    schedule,
                ) {
                    cfg.memory_classifier_review_user_memories_schedule =
                        Some(schedule.to_string());
                } else {
                    cfg.memory_classifier_review_user_memories_schedule = None;
                    warnings.push(format!(
                        "ignoring {pointer}: not a five-field cron expression; the task stays unscheduled"
                    ));
                }
            }
        }
        ConfigKey::UserMemoriesEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.user_memory_collection_enabled = enabled;
            }
        }
        ConfigKey::HistorySummarizerContextLimitTokens => {
            if let Some(limit) = positive_usize_at(tier, pointer) {
                cfg.history_summarizer_context_limit_tokens = limit;
            }
        }
        ConfigKey::SmartDrops => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.smart_drops = enabled;
            }
        }
        ConfigKey::MemoryClassifierInjectDocs => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.inject_docs = enabled;
            }
        }
        ConfigKey::ProjectDocsFiles => {
            if let Some(value) = tier.pointer(pointer) {
                // The warning names the pointer and an index only: a configured path is the user's own text and stays out of logs.
                let entries: Option<Vec<&str>> = value
                    .as_array()
                    .and_then(|items| items.iter().map(Value::as_str).collect());
                match entries {
                    None => warnings.push(format!(
                        "ignoring {pointer}: not an array of strings; the default documents are read"
                    )),
                    Some(entries) => match crate::project_docs::admit_document_paths(&entries) {
                        Ok(files) => cfg.project_doc_files = files,
                        Err(index) => warnings.push(format!(
                            "ignoring {pointer}: entry {index} is not an admissible document path; the default documents are read"
                        )),
                    },
                }
            }
        }
        ConfigKey::TemporalAwareness => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.temporal_awareness = enabled;
            }
        }
        ConfigKey::PromptSurfaceGuidanceOverrideText => {
            if let Some(guidance) = tier
                .pointer(pointer)
                .and_then(Value::as_str)
                .filter(|value| !value.trim().is_empty())
            {
                let markers = guidance_marker_count(guidance);
                if markers == 1 {
                    cfg.prompt_surface_guidance_override = Some(guidance.to_string());
                } else {
                    warnings.push(format!(
                        "prompt_surface.guidance_override_text must contain exactly one {GUIDANCE_MARKER:?} section marker; found {markers}. Using built-in guidance."
                    ));
                }
            }
        }
        // The path is resolved against the user config directory in
        // `resolve_user_guidance_override`, which runs after the merge.
        ConfigKey::PromptSurfaceGuidanceOverridePath => {}
        ConfigKey::CacheTtl => match tier.pointer(pointer) {
            Some(Value::String(cache_ttl)) => {
                if !cache_ttl.trim().is_empty() {
                    cfg.cache_ttl = cache_ttl.trim().to_string();
                }
            }
            Some(Value::Object(map)) => {
                for (key, value) in map {
                    let Some(ttl) = value.as_str() else { continue };
                    if ttl.trim().is_empty() {
                        continue;
                    }
                    if key == "default" {
                        cfg.cache_ttl = ttl.trim().to_string();
                    } else {
                        cfg.cache_ttl_by_model
                            .insert(key.clone(), ttl.trim().to_string());
                    }
                }
            }
            _ => {}
        },
    }
}

/// A repeated model would spend a bounded fallback attempt on a provider that already failed.
fn dedup_preserving_order(chain: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    chain.retain(|model| seen.insert(model.clone()));
}

fn literal_chain_model(value: &str) -> Option<&str> {
    let value = value.trim_matches(is_ecmascript_whitespace);
    (!value.is_empty() && !has_variable_reference(value)).then_some(value)
}

/// A `provider/model` reference a `memory_reviewer` key names: `Ok(None)` for a blank value, which leaves the key unset, and `Err` for a value outside the canonical form or one that holds an `{env:}` or `{file:}` reference. The daemon reads the key as written and resolves no reference, so a reference would name no model.
fn model_reference(value: &str) -> Result<Option<&str>, ()> {
    let value = value.trim_matches(is_ecmascript_whitespace);
    if value.is_empty() {
        return Ok(None);
    }
    let canonical = value
        .split_once('/')
        .is_some_and(|(provider, model)| !provider.is_empty() && !model.is_empty());
    if canonical && !has_variable_reference(value) {
        Ok(Some(value))
    } else {
        Err(())
    }
}

pub(crate) fn has_variable_reference(text: &str) -> bool {
    text.contains("{env:") || text.contains("{file:")
}

fn is_ecmascript_whitespace(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

fn chain_models(tier: &Value, pointer: &str, warnings: &mut Vec<String>) -> Vec<String> {
    let values: Vec<&str> = match tier.pointer(pointer) {
        Some(Value::String(value)) => vec![value],
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    values
        .into_iter()
        .filter_map(|value| {
            let model = literal_chain_model(value);
            if model.is_none() {
                warnings.push(format!(
                    "ignoring a {pointer} value: summarizer chain keys take a literal, non-blank model id without {{env:}} or {{file:}} references"
                ));
            }
            model.map(ToOwned::to_owned)
        })
        .collect()
}

fn module_model_selected(tier: &Value) -> bool {
    tier.pointer(ConfigKey::HistorySummarizerModuleModel.pointer())
        .and_then(Value::as_str)
        .and_then(literal_chain_model)
        .is_some()
}

const AUTHORITY_BLOCKS: [&str; 2] = ["history_summarizer", "compaction"];

fn without_authority_blocks(tier: &Value) -> Option<Value> {
    let mut entries = tier.as_object()?.clone();
    for block in AUTHORITY_BLOCKS {
        entries.remove(block);
    }
    Some(Value::Object(entries))
}

const PLUGIN_CONFIG_SCHEMA: &str = include_str!("../../../assets/eidnara.schema.json");

/// The plugins' configuration schema, parsed once.
fn plugin_config_schema() -> &'static Value {
    static SCHEMA: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    SCHEMA.get_or_init(|| {
        serde_json::from_str(PLUGIN_CONFIG_SCHEMA).expect("the plugin config schema asset parses")
    })
}

fn known_block_key(block: &str, key: &str) -> bool {
    plugin_config_schema()
        .get("properties")
        .and_then(|properties| properties.get(block))
        .and_then(|block| block.get("properties"))
        .is_some_and(|properties| properties.get(key).is_some())
}

/// The member name serde_json reads a number from when its number type keeps the written text.
const SERDE_NUMBER_TOKEN: &str = "$serde_json::private::Number";

/// A JSON document in which no object holds a member twice, or a member named by one of
/// serde_json's private tokens. Deserializing a document that does fails, at any depth of
/// objects and arrays; nothing of the document is kept.
struct NoDuplicateMembers;

impl<'de> serde::Deserialize<'de> for NoDuplicateMembers {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(NoDuplicateMembersVisitor)
    }
}

struct NoDuplicateMembersVisitor;

impl<'de> serde::de::Visitor<'de> for NoDuplicateMembersVisitor {
    type Value = NoDuplicateMembers;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a JSON value with no member written twice in one object")
    }

    fn visit_bool<E>(self, _: bool) -> Result<Self::Value, E> {
        Ok(NoDuplicateMembers)
    }

    fn visit_i64<E>(self, _: i64) -> Result<Self::Value, E> {
        Ok(NoDuplicateMembers)
    }

    fn visit_u64<E>(self, _: u64) -> Result<Self::Value, E> {
        Ok(NoDuplicateMembers)
    }

    fn visit_f64<E>(self, _: f64) -> Result<Self::Value, E> {
        Ok(NoDuplicateMembers)
    }

    fn visit_str<E>(self, _: &str) -> Result<Self::Value, E> {
        Ok(NoDuplicateMembers)
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(NoDuplicateMembers)
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(
        self,
        mut items: A,
    ) -> Result<Self::Value, A::Error> {
        while items.next_element::<NoDuplicateMembers>()?.is_some() {}
        Ok(NoDuplicateMembers)
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(
        self,
        mut members: A,
    ) -> Result<Self::Value, A::Error> {
        let mut seen = std::collections::HashSet::new();
        while let Some(name) = members.next_key::<String>()? {
            // serde_json reads an object whose one member is named by one of its private tokens
            // as the raw text, or the number, in that member's string, so the document parsed
            // after this check would hold a value the user did not write there.
            if name == crate::metered_decode::RAW_VALUE_TOKEN || name == SERDE_NUMBER_TOKEN {
                return Err(serde::de::Error::custom("a member named by a parser token"));
            }
            if !seen.insert(name) {
                return Err(serde::de::Error::custom("a member written twice"));
            }
            members.next_value::<NoDuplicateMembers>()?;
        }
        Ok(NoDuplicateMembers)
    }
}

/// Whether `value`, a user document or a part of one at `path`, holds the key that stores pasted
/// blocks written where the daemon does not read it, or a key it cannot read, at any depth of
/// objects and arrays alike:
///
/// - a key written as an `{env:}` or `{file:}` reference: the plugins expand it before they
///   check it, and the daemon cannot tell what it names;
/// - a key holding U+E000, the private-use character the plugins' substitution marks its
///   placeholders with, which they would restore into another name;
/// - a key one of whose parts between `/` and `.`, folded to lower case with `-` and `_` left
///   out, is `pastedtext`, at any place but `memory.pasted_text` itself: a misplaced or
///   misspelled opt-out, such as `pastedText` under `memory`, a `pasted_text` at the top or
///   inside another block, or a key spelled as the pointer `memory/pasted_text/enabled`. A name
///   that only holds the word among others, such as `my-pasted-text-helper`, is another name.
///
/// The walk does not model the plugins' schema, so it reads every place alike. A misspelling
/// that does not hold the name, such as `pasted_txt`, is not seen.
fn holds_a_misplaced_key(value: &Value, path: &mut Vec<String>) -> bool {
    match value {
        Value::Object(entries) => entries.iter().any(|(name, member)| {
            // Each part of the name between `/` and `.`, folded, is compared whole, so a pointer
            // or a dotted path spelled as one key is read by its parts, and a custom name that
            // only holds the word, such as a command `my-pasted-text-helper`, is left alone.
            let names_the_key = name.split(['/', '.']).any(|part| {
                part.chars()
                    .filter(|character| !matches!(character, '-' | '_'))
                    .flat_map(char::to_lowercase)
                    .eq("pastedtext".chars())
            });
            let at_the_key = path.len() == 1 && path[0] == "memory" && name == "pasted_text";
            if has_variable_reference(name)
                || name.contains('\u{e000}')
                || (names_the_key && !at_the_key)
            {
                return true;
            }
            path.push(name.clone());
            let held = holds_a_misplaced_key(member, path);
            path.pop();
            held
        }),
        Value::Array(items) => items.iter().any(|item| holds_a_misplaced_key(item, path)),
        _ => false,
    }
}

/// The members of the top of a user document that the plugins drop with a warning instead of
/// refusing the file (`REMOVED_CONFIG_KEYS` of the plugins' schema).
const REMOVED_CONFIG_KEYS: &[&str] = &["transform_mode"];

/// Whether `value`, a part of a user document at `path`, holds a member that nothing names at a
/// place where the members are fixed: an object of the plugins' schema (`schema`) that admits no
/// other member, or a block only a daemon setting names (`schema` is `None`), where a member is
/// known when the schema names it, a setting's pointer runs through it ([`ConfigKey::ALL`]), or,
/// at the top, the plugins drop it ([`REMOVED_CONFIG_KEYS`]). A map of names the user chooses,
/// such as `command`, admits every name, and each entry is checked against the schema the map
/// gives it. The members of a free-form object are not looked at. A value that hides the members
/// it stands in for is a doubt too: a value that is no object where the schema reads only an
/// object or on the way to a daemon setting, an object where the schema reads no object, and an
/// array where it reads no array. A scalar of another type elsewhere holds no member and keeps its
/// reading. A step into a map entry or an array item is written `*` in `path`, so no setting's
/// pointer runs through it.
fn holds_an_unknown_member(value: &Value, schema: Option<&Value>, path: &mut Vec<String>) -> bool {
    // A value that is no object where the schema reads only an object, a block or a map of
    // names the user chooses, or on the way to a daemon setting, hides the members it stands in
    // for: an array there may hold the misspelled key.
    if !value.is_object() {
        let requires_an_object = match schema {
            Some(schema) => {
                schema.get("anyOf").is_none()
                    && schema.get("type").and_then(Value::as_str) == Some("object")
            }
            None => leads_to_a_setting(path),
        };
        if requires_an_object {
            return true;
        }
    }
    let within = |member: &Value, schema: Option<&Value>, step: &str, path: &mut Vec<String>| {
        path.push(step.to_owned());
        let held = holds_an_unknown_member(member, schema, path);
        path.pop();
        held
    };
    match value {
        Value::Object(entries) => match schema.map(object_schema) {
            // A block only a daemon setting names: its members are the settings' own.
            None => entries.iter().any(|(name, member)| {
                path.push(name.clone());
                let unknown = !names_a_setting(path) || holds_an_unknown_member(member, None, path);
                path.pop();
                unknown
            }),
            Some(Some(ObjectSchema::Fixed(properties))) => entries.iter().any(|(name, member)| {
                let named = properties.get(name);
                path.push(name.clone());
                let by_setting = names_a_setting(path);
                let removed = path.len() == 1 && REMOVED_CONFIG_KEYS.contains(&name.as_str());
                let unknown = !(named.is_some() || by_setting || removed)
                    || (!removed && holds_an_unknown_member(member, named, path));
                path.pop();
                unknown
            }),
            Some(Some(ObjectSchema::Map { properties, entry })) => {
                entries.iter().any(|(name, member)| {
                    match properties.and_then(|properties| properties.get(name)) {
                        Some(named) => within(member, Some(named), name, path),
                        None => within(member, Some(entry), "*", path),
                    }
                })
            }
            Some(Some(ObjectSchema::FreeForm)) => false,
            // An object where the schema reads none: nothing names its members.
            Some(None) => true,
        },
        Value::Array(items) => match schema {
            // An array in a block only a daemon setting names: a setting's own value, or a doubt.
            None => !is_a_setting(path),
            Some(schema) => match array_schema(schema) {
                // An array where the schema reads none: nothing names its items' members.
                None => true,
                Some(array) => match array.get("items") {
                    Some(item) => items
                        .iter()
                        .any(|member| within(member, Some(item), "*", path)),
                    None => false,
                },
            },
        },
        _ => false,
    }
}

/// The alternative of `schema` that reads an array, `None` when it reads none. Of the
/// alternatives of an `anyOf`, the first that reads an array decides.
fn array_schema(schema: &Value) -> Option<&Value> {
    if let Some(alternatives) = schema.get("anyOf").and_then(Value::as_array) {
        return alternatives.iter().find_map(array_schema);
    }
    let reads_an_array = schema.get("type").and_then(Value::as_str) == Some("array")
        || schema.get("items").is_some();
    reads_an_array.then_some(schema)
}

/// How a schema node reads an object.
enum ObjectSchema<'a> {
    /// The members the node names, and no other.
    Fixed(&'a serde_json::Map<String, Value>),
    /// The members the node names, each with its own schema, and names the user chooses, each
    /// read against `entry`.
    Map {
        properties: Option<&'a serde_json::Map<String, Value>>,
        entry: &'a Value,
    },
    /// Any member: the node holds no list of members.
    FreeForm,
}

/// How `schema` reads an object value, `None` when it reads no object. Of the alternatives of an
/// `anyOf`, the first that reads an object decides.
fn object_schema(schema: &Value) -> Option<ObjectSchema<'_>> {
    static NO_MEMBERS: std::sync::OnceLock<serde_json::Map<String, Value>> =
        std::sync::OnceLock::new();
    if let Some(alternatives) = schema.get("anyOf").and_then(Value::as_array) {
        return alternatives.iter().find_map(object_schema);
    }
    let properties = schema.get("properties").and_then(Value::as_object);
    let reads_an_object =
        schema.get("type").and_then(Value::as_str) == Some("object") || properties.is_some();
    if !reads_an_object {
        return None;
    }
    match schema.get("additionalProperties") {
        Some(Value::Bool(false)) => {
            Some(ObjectSchema::Fixed(properties.unwrap_or_else(|| {
                NO_MEMBERS.get_or_init(serde_json::Map::new)
            })))
        }
        Some(entry @ Value::Object(_)) => Some(ObjectSchema::Map { properties, entry }),
        _ => Some(ObjectSchema::FreeForm),
    }
}

/// Whether a setting the daemon reads has its pointer at or below the member at `path`.
/// Whether the member at `path` is a setting the daemon reads, not a block above one.
fn is_a_setting(path: &[String]) -> bool {
    ConfigKey::ALL.iter().any(|key| {
        key.pointer()
            .trim_start_matches('/')
            .split('/')
            .eq(path.iter().map(String::as_str))
    })
}

/// Whether a setting's pointer runs past `path`, so that the value there is a block.
fn leads_to_a_setting(path: &[String]) -> bool {
    ConfigKey::ALL.iter().any(|key| {
        let mut parts = key.pointer().trim_start_matches('/').split('/');
        path.iter().all(|step| parts.next() == Some(step.as_str())) && parts.next().is_some()
    })
}

fn names_a_setting(path: &[String]) -> bool {
    ConfigKey::ALL.iter().any(|key| {
        let mut parts = key.pointer().trim_start_matches('/').split('/');
        path.iter().all(|step| parts.next() == Some(step.as_str()))
    })
}

fn authority_rejections(tier: &Value, user_tier: bool, rejections: &mut Vec<String>) {
    let tier_name = if user_tier { "user" } else { "project" };
    let Some(entries) = tier.as_object() else {
        rejections.push(format!("the {tier_name} tier is not a JSON object"));
        return;
    };
    if user_tier {
        let blocks = AUTHORITY_BLOCKS
            .iter()
            .filter_map(|block| entries.get(*block).and_then(Value::as_object));
        if entries
            .keys()
            .chain(blocks.flat_map(|block| block.keys()))
            .any(|key| has_variable_reference(key))
        {
            rejections.push("a user-tier key holds a {env:} or {file:} reference".to_string());
        }
    }
    for block in AUTHORITY_BLOCKS {
        match tier.get(block) {
            Some(Value::Object(entries)) => {
                for key in entries.keys().filter(|key| !known_block_key(block, key)) {
                    rejections.push(format!("unknown key {block}.{key} in the {tier_name} tier"));
                }
            }
            Some(_) if user_tier => {
                rejections.push(format!("{block} in the user tier is not an object"));
            }
            _ => {}
        }
    }
    if !user_tier {
        return;
    }
    let pointer = ConfigKey::CompactionEnabled.pointer();
    if tier
        .pointer(pointer)
        .is_some_and(|value| !value.is_boolean())
    {
        rejections.push(format!("{pointer} is not a literal boolean"));
    }
    for key in [
        ConfigKey::HistorySummarizerModuleModel,
        ConfigKey::HistorySummarizerModel,
    ] {
        if tier
            .pointer(key.pointer())
            .is_some_and(|value| !value.is_string())
        {
            rejections.push(format!("{} is not a string", key.pointer()));
        }
    }
    for key in [
        ConfigKey::HistorySummarizerModuleFallbackModels,
        ConfigKey::HistorySummarizerFallbackModels,
    ] {
        let valid = match tier.pointer(key.pointer()) {
            None | Some(Value::String(_)) => true,
            Some(Value::Array(items)) => items.iter().all(Value::is_string),
            Some(_) => false,
        };
        if !valid {
            rejections.push(format!(
                "{} is not a string or an array of strings",
                key.pointer()
            ));
        }
    }
}

fn positive_usize_at(value: &Value, pointer: &str) -> Option<usize> {
    value
        .pointer(pointer)
        .and_then(Value::as_u64)
        .and_then(|v| usize::try_from(v).ok())
        .filter(|v| *v > 0)
}

fn number_at(value: &Value, pointer: &str) -> Option<f64> {
    value
        .pointer(pointer)
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite())
}

/// Normalizes JSONC syntax to JSON without validating the result.
///
/// Preserves comment markers and escapes inside strings. A block comment becomes one space so
/// the tokens around it stay separate (`1/*c*/2` must not become `12`). An unterminated block
/// comment is kept verbatim so the JSON parser rejects it.
///
/// A trailing comma is removed only after a value. A comma directly after `[` or `{` remains so
/// `[,]` fails to parse, matching `jsonc-parser`.
pub fn strip_jsonc(input: &str) -> String {
    let chars: Vec<char> = input
        .strip_prefix('\u{feff}')
        .unwrap_or(input)
        .chars()
        .collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    while i < chars.len() {
        let c = chars[i];
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if c == '"' {
            in_string = true;
            out.push(c);
            i += 1;
            continue;
        }
        let next = chars.get(i + 1).copied().unwrap_or('\0');
        if c == '/' && next == '/' {
            while i < chars.len() && !is_line_terminator(chars[i]) {
                i += 1;
            }
            continue;
        }
        if c == '/' && next == '*' {
            match block_comment_end(&chars, i + 2) {
                Some(end) => {
                    out.push(' ');
                    i = end;
                }
                None => {
                    out.extend(&chars[i..]);
                    i = chars.len();
                }
            }
            continue;
        }
        if c == ',' {
            let mut k = i + 1;
            loop {
                while k < chars.len() && chars[k].is_whitespace() {
                    k += 1;
                }
                if k + 1 < chars.len() && chars[k] == '/' && chars[k + 1] == '/' {
                    k += 2;
                    while k < chars.len() && !is_line_terminator(chars[k]) {
                        k += 1;
                    }
                    continue;
                }
                if k + 1 < chars.len() && chars[k] == '/' && chars[k + 1] == '*' {
                    match block_comment_end(&chars, k + 2) {
                        Some(end) => {
                            k = end;
                            continue;
                        }
                        None => break,
                    }
                }
                break;
            }
            if k < chars.len()
                && matches!(chars[k], '}' | ']')
                && !matches!(out.trim_end().chars().next_back(), Some('[' | '{'))
            {
                i += 1;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Line terminators, matching the set `jsonc-parser` treats as ending a line comment.
fn is_line_terminator(c: char) -> bool {
    matches!(c, '\n' | '\r')
}

/// Index just past the `*/` that closes a block comment whose body starts at `start`.
fn block_comment_end(chars: &[char], start: usize) -> Option<usize> {
    let mut i = start;
    while i + 1 < chars.len() {
        if chars[i] == '*' && chars[i + 1] == '/' {
            return Some(i + 2);
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod cache_ttl_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn per_model_cache_ttl_object_shape_parses_and_resolves() {
        let user = json!({
            "cache_ttl": {
                "default": "10m",
                "anthropic/claude-opus-4-8": "300m",
                "gpt-5.6-sol": "30m"
            }
        });
        let cfg = merge_tiers(Some(&user), None);
        assert_eq!(cfg.cache_ttl, "10m");
        assert_eq!(
            cfg.resolve_cache_ttl(Some("anthropic/claude-opus-4-8")),
            "300m"
        );
        // Bare model id matches a provider-prefixed request key.
        assert_eq!(cfg.resolve_cache_ttl(Some("openai/gpt-5.6-sol")), "30m");
        assert_eq!(cfg.resolve_cache_ttl(Some("unknown/model")), "10m");
        assert_eq!(cfg.resolve_cache_ttl(None), "10m");
        // A bare key with an exact config entry must not fall back to the default TTL.
        assert_eq!(cfg.resolve_cache_ttl(Some("gpt-5.6-sol")), "30m");
        // A bare key walks the dash ladder like a qualified one.
        assert_eq!(cfg.resolve_cache_ttl(Some("gpt-5.6-sol-mini")), "30m");
        assert_eq!(
            cfg.resolve_cache_ttl(Some("openai/gpt-5.6-sol-mini")),
            "30m"
        );
    }

    #[test]
    fn provenance_distinguishes_an_explicit_value_equal_to_the_default() {
        let mut cfg = DaemonConfig::default();
        cfg.cache_ttl_by_model.insert(
            "anthropic/claude-haiku-4-5".to_string(),
            cfg.cache_ttl.clone(),
        );

        let explicit = cfg.resolve_cache_ttl_with_provenance(Some("anthropic/claude-haiku-4-5"));
        let fallback = cfg.resolve_cache_ttl_with_provenance(Some("anthropic/claude-nova-6-0"));
        assert_eq!(explicit.value, fallback.value);
        assert_eq!(explicit.provenance, CacheTtlProvenance::Explicit);
        assert_eq!(fallback.provenance, CacheTtlProvenance::Default);
    }

    #[test]
    fn cache_ttl_resolution_matches_shared_typescript_vectors() {
        let vectors: serde_json::Value =
            serde_json::from_str(include_str!("../testdata/cache-ttl-routing-vectors.json"))
                .unwrap();
        assert!(
            !vectors["cases"].as_array().unwrap().is_empty(),
            "cache-ttl routing vectors fixture must not be empty"
        );
        let mut cfg = DaemonConfig {
            cache_ttl: vectors["default"].as_str().unwrap().to_string(),
            ..DaemonConfig::default()
        };
        cfg.cache_ttl_by_model = vectors["models"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(key, value)| (key.clone(), value.as_str().unwrap().to_string()))
            .collect();

        for case in vectors["cases"].as_array().unwrap() {
            assert_eq!(
                cfg.resolve_cache_ttl(case["modelKey"].as_str()),
                case["expected"].as_str().unwrap(),
                "shared vector {}",
                case["name"].as_str().unwrap()
            );
        }
    }

    #[test]
    fn string_cache_ttl_shape_still_parses() {
        let user = json!({ "cache_ttl": "45m" });
        let cfg = merge_tiers(Some(&user), None);
        assert_eq!(cfg.cache_ttl, "45m");
        assert_eq!(
            cfg.resolve_cache_ttl(Some("anthropic/claude-opus-4-8")),
            "45m"
        );
    }

    #[test]
    fn project_tier_cannot_set_cache_ttl() {
        let project = json!({ "cache_ttl": { "default": "600m" } });
        let cfg = merge_tiers(None, Some(&project));
        assert_eq!(cfg.cache_ttl, "5m");
        assert!(cfg.cache_ttl_by_model.is_empty());
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    /// A tier file past the read cap is reported as an ignored tier, so a
    /// project-controlled config cannot make the daemon allocate for it.
    #[test]
    fn an_oversized_tier_file_is_ignored_with_a_warning() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("eidnara.jsonc");
        let mut body = String::from("{\"pad\":\"");
        body.push_str(&"x".repeat(MAX_CONFIG_TIER_BYTES as usize));
        body.push_str("\"}");
        std::fs::write(&path, body).unwrap();
        let mut cache = TierConfig::default();
        assert_eq!(read_tier_cached(&mut cache, path.clone()), None);
        assert!(
            cache
                .warning
                .as_deref()
                .is_some_and(|warning| warning.contains("exceeds")),
            "{:?}",
            cache.warning
        );

        std::fs::write(&path, "{\"ok\":true}").unwrap();
        let mut cache = TierConfig::default();
        assert_eq!(
            read_tier_cached(&mut cache, path),
            Some(serde_json::json!({"ok": true}))
        );

        // A FIFO at the tier path is refused without blocking on a writer.
        #[cfg(unix)]
        {
            let fifo = dir.path().join("fifo.jsonc");
            rustix::fs::mkfifoat(
                rustix::fs::CWD,
                &fifo,
                rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR,
            )
            .unwrap();
            let mut cache = TierConfig::default();
            assert_eq!(read_tier_cached(&mut cache, fifo), None);
            assert!(
                cache
                    .warning
                    .as_deref()
                    .is_some_and(|warning| warning.contains("not a regular file")),
                "{:?}",
                cache.warning
            );
        }
    }

    #[test]
    fn user_config_path_prefers_xdg_config_home_over_home() {
        for (xdg, home, expected) in [
            (
                Some("/xdg"),
                Some("/home/u"),
                Some(PathBuf::from("/xdg/eidnara/eidnara")),
            ),
            (
                None,
                Some("/home/u"),
                Some(PathBuf::from("/home/u/.config/eidnara/eidnara")),
            ),
            // An empty or relative XDG_CONFIG_HOME would resolve the trusted
            // user tier against the process working directory, so it is
            // treated as unset.
            (
                Some(""),
                Some("/home/u"),
                Some(PathBuf::from("/home/u/.config/eidnara/eidnara")),
            ),
            (
                Some("rel/config"),
                Some("/home/u"),
                Some(PathBuf::from("/home/u/.config/eidnara/eidnara")),
            ),
            // Without a usable home there is no user tier at all rather than
            // a CWD-relative one.
            (None, None, None),
            (Some(""), Some(""), None),
            (None, Some("rel/home"), None),
        ] {
            assert_eq!(
                user_config_base_from(xdg, home),
                expected,
                "xdg={xdg:?} home={home:?}"
            );
        }
    }

    #[test]
    fn tier_policy_ignores_project_models_and_rejects_project_lowering() {
        let user = serde_json::json!({
            "history_summarizer": { "model": "cheap", "fallback_models": ["fallback"] },
            "execute_threshold_percentage": 80,
            "memory": { "enabled": false }
        });
        let project = serde_json::json!({
            "history_summarizer": { "model": "expensive", "fallback_models": ["expensive2"] },
            "execute_threshold_percentage": 40,
            "memory": { "enabled": true }
        });
        let cfg = merge_tiers(Some(&user), Some(&project));
        assert_eq!(cfg.model_chain, vec!["cheap", "fallback"]);
        assert_eq!(cfg.execute_threshold_percentage, 80.0);
        assert!(cfg.memory_enabled);
    }

    #[test]
    fn project_threshold_may_only_raise() {
        let user = serde_json::json!({ "execute_threshold_percentage": 70 });
        let project = serde_json::json!({ "execute_threshold_percentage": 91 });
        let cfg = merge_tiers(Some(&user), Some(&project));
        assert_eq!(cfg.execute_threshold_percentage, 90.0);
    }

    #[test]
    fn default_threshold_and_memory_budget_match_typescript_schema() {
        let cfg = merge_tiers(None, None);
        assert_eq!(cfg.execute_threshold_percentage, 65.0);
        assert_eq!(DEFAULT_MEMORY_BUDGET_TOKENS, 4_000.0);
        assert_eq!(cfg.memory_budget_tokens, 4_000.0);
    }

    #[test]
    fn memory_injection_budget_uses_standard_key_and_deprecated_user_fallback() {
        let standard_user = serde_json::json!({
            "memory": { "injection_budget_tokens": 3_000, "budget_tokens": 9_000 }
        });
        let standard_project = serde_json::json!({
            "memory": { "injection_budget_tokens": 3_500 }
        });
        let (standard, warnings) =
            merge_tiers_with_warnings(Some(&standard_user), Some(&standard_project));
        assert_eq!(
            standard.memory_budget_tokens, 3_000.0,
            "the injection budget bounds input tokens per request; the project tier cannot change it"
        );
        assert!(warnings.iter().any(|warning| {
            warning.contains("/memory/budget_tokens") && warning.contains("deprecated")
        }));
        assert!(
            warnings.iter().any(|warning| {
                warning.contains("/memory/injection_budget_tokens")
                    && warning.contains("project tier")
                    && warning.contains("user-tier only")
            }),
            "{warnings:?}"
        );

        let legacy_user = serde_json::json!({ "memory": { "budget_tokens": 3_250 } });
        let (legacy, warnings) = merge_tiers_with_warnings(Some(&legacy_user), None);
        assert_eq!(legacy.memory_budget_tokens, 3_250.0);
        assert!(warnings.iter().any(|warning| {
            warning.contains("/memory/budget_tokens")
                && warning.contains("user tier")
                && warning.contains("/memory/injection_budget_tokens")
        }));
    }

    #[test]
    fn rust_only_budget_leaves_are_user_tier_only_and_warn_when_project_supplies_them() {
        let user = serde_json::json!({
            "memory": {
                "injection_budget_tokens": 5_000,
                "user_profile_budget_tokens": 2_500
            },
            "history_summarizer": { "context_limit_tokens": 64_000 }
        });
        let project = serde_json::json!({
            "memory": {
                "budget_tokens": 19_000,
                "user_profile_budget_tokens": 12_000
            },
            "history_summarizer": { "context_limit_tokens": 200_000 }
        });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), Some(&project));

        assert_eq!(cfg.memory_budget_tokens, 5_000.0);
        assert_eq!(cfg.user_profile_budget_tokens, 2_500.0);
        assert_eq!(cfg.history_summarizer_context_limit_tokens, 64_000);
        for key in [
            "/memory/budget_tokens",
            "/memory/user_profile_budget_tokens",
            "/history_summarizer/context_limit_tokens",
        ] {
            assert!(
                warnings.iter().any(|warning| {
                    warning.contains(key)
                        && warning.contains("project tier")
                        && warning.contains("user-tier only")
                }),
                "missing warning for {key}: {warnings:?}"
            );
        }
    }

    #[test]
    fn compaction_enabled_defaults_true_and_is_user_tier_only() {
        assert!(merge_tiers(None, None).compaction_enabled);

        let user = serde_json::json!({ "compaction": { "enabled": false } });
        let project = serde_json::json!({ "compaction": { "enabled": true } });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), Some(&project));
        assert!(!cfg.compaction_enabled);
        assert!(warnings.iter().any(|warning| {
            warning.contains("/compaction/enabled") && warning.contains("project tier")
        }));

        let (project_only, warnings) = merge_tiers_with_warnings(None, Some(&project));
        assert!(project_only.compaction_enabled);
        assert_eq!(warnings.len(), 1);
    }

    #[test]
    fn auto_search_and_terse_text_compression_config_follow_user_then_project_tiers() {
        let user = serde_json::json!({
            "memory": { "auto_search": {
                "enabled": false,
                "score_threshold": 0.4,
                "min_prompt_chars": 100
            }},
            "terse_text_compression": { "enabled": true, "min_chars": 900 }
        });
        let project = serde_json::json!({
            "memory": { "auto_search": {
                "enabled": true,
                "score_threshold": 0.8,
                "min_prompt_chars": 50
            }},
            "terse_text_compression": { "enabled": false, "min_chars": 700 }
        });
        let cfg = merge_tiers(Some(&user), Some(&project));
        assert_eq!(
            cfg.auto_search,
            AutoSearchConfig {
                enabled: true,
                score_threshold: 0.8,
                min_prompt_chars: 50,
            }
        );
        assert_eq!(
            cfg.terse_text_compression,
            TerseTextCompressionConfig {
                enabled: false,
                min_size: 700,
            }
        );

        assert_eq!(
            merge_tiers(None, None).auto_search,
            AutoSearchConfig::default()
        );
        assert_eq!(
            merge_tiers(None, None).terse_text_compression,
            TerseTextCompressionConfig::default()
        );
    }

    #[test]
    fn history_summarizer_budget_derivation_clamps_at_both_bounds() {
        assert_eq!(derive_history_summarizer_chunk_tokens(1), 8_000);
        assert_eq!(derive_history_summarizer_chunk_tokens(32_000), 8_000);
        assert_eq!(derive_history_summarizer_chunk_tokens(128_000), 32_000);
        assert_eq!(derive_history_summarizer_chunk_tokens(200_000), 50_000);
        assert_eq!(derive_history_summarizer_chunk_tokens(400_000), 50_000);
    }

    #[test]
    fn docs_injection_is_user_tier_only_and_temporal_flag_follows_project_tier() {
        let user = serde_json::json!({
            "memory_classifier": { "inject_docs": false },
            "temporal_awareness": false
        });
        let project = serde_json::json!({
            "memory_classifier": { "inject_docs": true },
            "temporal_awareness": true
        });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), Some(&project));
        assert!(
            !cfg.inject_docs,
            "project tier must not re-enable docs injection"
        );
        assert!(cfg.temporal_awareness);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(
            warnings[0].contains("/memory_classifier/inject_docs")
                && warnings[0].contains("user-tier only")
        );
        let defaults = merge_tiers(None, None);
        assert!(defaults.inject_docs);
        assert!(defaults.temporal_awareness);
    }

    #[test]
    fn guidance_override_accepts_resolved_user_text_and_ignores_project_injection() {
        let user = serde_json::json!({
            "prompt_surface": {
                "guidance_override_text": "## Eidnara\n\nTrusted user guidance."
            }
        });
        let project = serde_json::json!({
            "prompt_surface": {
                "guidance_override_text": "## Eidnara\n\nProject injection.",
                "guidance_override_path": "/repo/untrusted.md"
            }
        });

        let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), Some(&project));

        assert_eq!(
            cfg.prompt_surface_guidance_override.as_deref(),
            Some("## Eidnara\n\nTrusted user guidance.")
        );
        assert_eq!(warnings.len(), 2);
        assert!(
            warnings
                .iter()
                .all(|warning| warning.contains("user-tier only"))
        );
    }

    #[test]
    fn inline_guidance_override_requires_exactly_one_marker_like_the_file_form() {
        for (text, markers) in [
            ("Just prose, no marker.", 0),
            ("## Eidnara\n\n## Eidnara\n", 2),
        ] {
            let user = serde_json::json!({
                "prompt_surface": { "guidance_override_text": text }
            });
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
            assert!(cfg.prompt_surface_guidance_override.is_none());
            assert_eq!(warnings.len(), 1, "{warnings:?}");
            assert!(
                warnings[0].contains(&format!("found {markers}"))
                    && warnings[0].contains("guidance_override_text"),
                "{}",
                warnings[0]
            );
        }
    }

    #[test]
    fn guidance_override_path_resolves_relative_to_user_config_directory() {
        let dir = tempfile::tempdir().unwrap();
        let user_path = dir.path().join("eidnara.jsonc");
        let guidance_path = dir.path().join("guidance.md");
        let guidance = "## Eidnara\r\n\r\nTrusted route guidance.\r\n";
        fs::write(&guidance_path, guidance).unwrap();
        fs::write(
            &user_path,
            r#"{
                "prompt_surface": {
                    "guidance_override_path": "guidance.md"
                }
            }"#,
        )
        .unwrap();

        let mut cache = ConfigCache::default();
        let cfg = cache.effective_for_paths(&user_path, dir.path());

        assert_eq!(
            cfg.prompt_surface_guidance_override.as_deref(),
            Some(guidance)
        );
    }

    #[test]
    fn guidance_override_invalid_and_missing_files_warn_and_fall_back() {
        let dir = tempfile::tempdir().unwrap();
        let user_path = dir.path().join("eidnara.jsonc");
        let invalid_path = dir.path().join("invalid.md");
        fs::write(
            &invalid_path,
            "## Eidnara\n\nFirst.\n## Eidnara \t\n\nSecond.",
        )
        .unwrap();

        let oversized_path = dir.path().join("oversized.md");
        let mut oversized = String::from("## Eidnara\n\n");
        oversized.push_str(&"x".repeat(MAX_GUIDANCE_OVERRIDE_BYTES as usize));
        fs::write(&oversized_path, oversized).unwrap();

        for (configured_path, expected_warning) in [
            (
                "invalid.md",
                "must contain exactly one \"## Eidnara\" section marker; found 2",
            ),
            ("missing.md", "could not be read"),
            ("oversized.md", "exceeds"),
        ] {
            let user = serde_json::json!({
                "prompt_surface": {
                    "guidance_override_path": configured_path,
                    "guidance_override_text": "## Eidnara\n\nStale text"
                }
            });
            let (mut cfg, mut warnings) = merge_tiers_with_warnings(Some(&user), None);

            let path = guidance_override_path(Some(&user), &user_path).unwrap();
            resolve_user_guidance_override(&mut cfg, &path, &mut warnings);

            assert!(cfg.prompt_surface_guidance_override.is_none());
            assert_eq!(warnings.len(), 1);
            assert!(warnings[0].contains(expected_warning), "{}", warnings[0]);
            assert!(
                warnings[0]
                    .to_ascii_lowercase()
                    .contains("using built-in guidance")
            );
        }
    }

    #[test]
    fn guidance_marker_validation_matches_the_typescript_line_rule() {
        assert_eq!(guidance_marker_count("## Eidnara"), 1);
        assert_eq!(guidance_marker_count("## Eidnara \t\r\nbody"), 1);
        assert_eq!(guidance_marker_count("prefix ## Eidnara\nbody"), 0);
        assert_eq!(guidance_marker_count("## Eidnara extra\nbody"), 0);
    }

    #[test]
    fn history_summarizer_gates_follow_tiers_but_context_limit_remains_user_tier_only() {
        let user = serde_json::json!({
            "memory": { "auto_promote": false },
            "memory_classifier": { "tasks": { "review-user-memories": { "schedule": "daily" } } },
            "history_summarizer": { "context_limit_tokens": 128000 }
        });
        let project = serde_json::json!({
            "memory": { "auto_promote": true },
            "user_memories": { "enabled": false },
            "history_summarizer": { "context_limit_tokens": 64000 }
        });
        assert!(merge_tiers(Some(&user), None).user_memory_collection_enabled);
        let cfg = merge_tiers(Some(&user), Some(&project));
        assert!(cfg.auto_promote);
        assert!(
            !cfg.user_memory_collection_enabled,
            "project tier may lower the user-memory gate"
        );
        assert_eq!(cfg.history_summarizer_context_limit_tokens, 128_000);
        let legacy_disabled = serde_json::json!({
            "user_memories": { "enabled": false }
        });
        assert!(!merge_tiers(Some(&legacy_disabled), None).user_memory_collection_enabled);
    }

    #[test]
    fn project_tier_cannot_raise_the_user_memory_gate() {
        let closed_user = serde_json::json!({ "user_memories": { "enabled": false } });
        for project in [
            serde_json::json!({ "user_memories": { "enabled": true } }),
            serde_json::json!({
                "memory_classifier": { "tasks": { "review-user-memories": { "schedule": "daily" } } }
            }),
            serde_json::json!({
                "memory_classifier": { "tasks": { "review-user-memories": { "schedule": "daily" } } },
                "user_memories": { "enabled": true }
            }),
        ] {
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&closed_user), Some(&project));
            assert!(!cfg.user_memory_collection_enabled, "{project}");
            assert!(!warnings.is_empty(), "{project}");
            assert!(
                warnings
                    .iter()
                    .all(|warning| warning.contains("project tier")),
                "{warnings:?}"
            );
        }
        // A project-tier `false` that matches the user tier changes nothing and warns nothing.
        let (cfg, warnings) = merge_tiers_with_warnings(
            Some(&closed_user),
            Some(&serde_json::json!({ "user_memories": { "enabled": false } })),
        );
        assert!(!cfg.user_memory_collection_enabled);
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    /// `history_summarizer.model`, `memory.injection_budget_tokens`, and `cache_ttl` are
    /// removed by `stripUnsafeProjectConfigFields`; keep both lists aligned.
    #[test]
    fn privileged_keys_are_the_model_budget_and_schedule_levers() {
        let privileged: Vec<ConfigKey> = ConfigKey::ALL
            .iter()
            .copied()
            .filter(|key| key.privileged())
            .collect();
        assert_eq!(
            privileged,
            vec![
                ConfigKey::HistorySummarizerModuleModel,
                ConfigKey::HistorySummarizerModuleFallbackModels,
                ConfigKey::HistorySummarizerModel,
                ConfigKey::HistorySummarizerFallbackModels,
                ConfigKey::MemoryAutoCapture,
                ConfigKey::MemoryPastedTextEnabled,
                ConfigKey::SourceCaptureEnabled,
                ConfigKey::ContradictionCandidatesEnabled,
                ConfigKey::VerifierEnabled,
                ConfigKey::MemoryReviewerEnabled,
                ConfigKey::MemoryReviewerModel,
                ConfigKey::MemoryReviewerStage1Model,
                ConfigKey::MemoryReviewerApply,
                ConfigKey::MemoryReviewerClassifier,
                ConfigKey::MemoryReviewerReview,
                ConfigKey::MemoryStatementReadingEnabled,
                ConfigKey::MemoryStatementReadingModel,
                ConfigKey::MemoryStatementReadingChanges,
                ConfigKey::MemoryInjectionBudgetTokens,
                ConfigKey::MemoryBudgetTokens,
                ConfigKey::UserProfileBudgetTokens,
                ConfigKey::UserMemoriesEnabled,
                ConfigKey::MemoryClassifierReviewUserMemoriesSchedule,
                ConfigKey::HistorySummarizerContextLimitTokens,
                ConfigKey::MemoryClassifierInjectDocs,
                ConfigKey::ProjectDocsFiles,
                ConfigKey::CacheTtl,
            ]
        );
        for key in privileged {
            assert!(
                !matches!(key.tier_class(), TierClass::ProjectAllowed),
                "{key:?} is privileged and project-allowed"
            );
        }
    }

    /// The default reads the tier word of a Claude reference and writes `haiku` in its place, keeping the provider, the inference-profile prefix and the version. A reference with no tier word in that place, a Haiku reference, and a model of another family come back unchanged.
    #[test]
    fn the_stage_one_default_is_the_haiku_of_a_claude_review_model() {
        for (review, small) in [
            (
                "amazon-bedrock/global.anthropic.claude-opus-5-5",
                "amazon-bedrock/global.anthropic.claude-haiku-5-5",
            ),
            (
                "amazon-bedrock/us.anthropic.claude-sonnet-4-5-20250929-v1:0",
                "amazon-bedrock/us.anthropic.claude-haiku-4-5-20250929-v1:0",
            ),
            ("anthropic/claude-sonnet-4-5", "anthropic/claude-haiku-4-5"),
        ] {
            assert_eq!(
                default_stage1_model(review),
                Stage1Model {
                    reference: small.to_string(),
                    derived: true,
                }
            );
        }
        for own in [
            "anthropic/claude-haiku-4-5",
            "anthropic/claude-3-5-sonnet-20241022",
            "openai/gpt-5",
            "prov/claude-",
            "claude-max-proxy/gpt-5",
        ] {
            assert_eq!(
                default_stage1_model(own),
                Stage1Model {
                    reference: own.to_string(),
                    derived: false,
                },
                "{own}"
            );
        }
    }

    #[test]
    fn contradiction_candidates_default_off_and_only_the_user_tier_enables_them() {
        assert!(!DaemonConfig::default().contradiction_candidates_enabled);
        let on = serde_json::json!({ "contradiction_candidates": { "enabled": true } });
        assert!(
            merge_tiers_with_warnings(Some(&on), None)
                .0
                .contradiction_candidates_enabled
        );
        let (cfg, warnings) = merge_tiers_with_warnings(None, Some(&on));
        assert!(!cfg.contradiction_candidates_enabled);
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("/contradiction_candidates/enabled")),
            "{warnings:?}"
        );
    }

    /// The review switch is one user-tier key. Off, a configuration names no review model and
    /// leaves source capture and candidates as their own keys set them. On, it names the model
    /// reviews run under and the model that decides stage 1, carries the two consents a review
    /// reads from, and contests a changed memory until the user picks another mode.
    #[test]
    fn the_review_switch_is_user_tier_only_and_carries_its_model_and_evidence_consents() {
        let off = DaemonConfig::default();
        assert!(!off.memory_reviewer.enabled);
        assert_eq!(off.memory_reviewer.apply, ReviewApply::Contest);
        assert_eq!(off.memory_reviewer_stage1_model(), None);
        assert_eq!(off.memory_reviewer_model(), None);

        let summarizer = serde_json::json!({
            "history_summarizer": { "module_model": "prov/summarizer" },
            "memory_reviewer": { "enabled": true },
        });
        let cfg = merge_tiers(Some(&summarizer), None);
        assert!(cfg.memory_reviewer.enabled);
        assert_eq!(cfg.memory_reviewer_model(), Some("prov/summarizer"));
        assert_eq!(
            cfg.memory_reviewer.apply,
            ReviewApply::Contest,
            "the switch alone contests"
        );
        assert_eq!(
            cfg.memory_reviewer_stage1_model(),
            Some(Stage1Model {
                reference: "prov/summarizer".to_string(),
                derived: false,
            }),
            "a review model outside the Claude family answers stage 1 itself"
        );
        assert!(cfg.source_capture_enabled && cfg.contradiction_candidates_enabled);

        let own = serde_json::json!({
            "history_summarizer": { "module_model": "prov/summarizer" },
            "memory_reviewer": { "enabled": true, "model": "prov/reviewer", "apply": "contest" },
        });
        let cfg = merge_tiers(Some(&own), None);
        assert_eq!(cfg.memory_reviewer_model(), Some("prov/reviewer"));
        assert_eq!(cfg.memory_reviewer.apply, ReviewApply::Contest);
        assert_eq!(cfg.memory_reviewer_classifier(), None);

        // A classifier named in provider/model form decides each review first; one named while the switch is off decides nothing.
        let classified = serde_json::json!({
            "history_summarizer": { "module_model": "prov/summarizer" },
            "memory_reviewer": { "enabled": true, "classifier": " typesafe/jev-latest " },
        });
        assert_eq!(
            merge_tiers(Some(&classified), None).memory_reviewer_classifier(),
            Some("typesafe/jev-latest")
        );
        let unswitched = serde_json::json!({
            "history_summarizer": { "module_model": "prov/summarizer" },
            "memory_reviewer": { "classifier": "typesafe/jev-latest" },
        });
        assert_eq!(
            merge_tiers(Some(&unswitched), None).memory_reviewer_classifier(),
            None
        );

        // A named stage-1 model decides stage 1; unnamed, a Claude review model gives the Haiku of its provider, route and generation.
        let staged = serde_json::json!({
            "memory_reviewer": { "enabled": true, "model": "prov/reviewer", "stage1_model": " prov/small " },
        });
        assert_eq!(
            merge_tiers(Some(&staged), None).memory_reviewer_stage1_model(),
            Some(Stage1Model {
                reference: "prov/small".to_string(),
                derived: false,
            })
        );
        let claude = serde_json::json!({
            "memory_reviewer": { "enabled": true, "model": "amazon-bedrock/global.anthropic.claude-opus-5-5", "apply": "propose" },
        });
        let cfg = merge_tiers(Some(&claude), None);
        assert_eq!(cfg.memory_reviewer.apply, ReviewApply::Propose);
        assert_eq!(
            cfg.memory_reviewer.review,
            ReviewScope::Session,
            "a switch reviews each session by default"
        );
        let per_memory = serde_json::json!({
            "memory_reviewer": { "enabled": true, "model": "prov/reviewer", "review": "memory" },
        });
        assert_eq!(
            merge_tiers(Some(&per_memory), None).memory_reviewer.review,
            ReviewScope::Memory
        );
        assert_eq!(
            cfg.memory_reviewer_stage1_model(),
            Some(Stage1Model {
                reference: "amazon-bedrock/global.anthropic.claude-haiku-5-5".to_string(),
                derived: true,
            })
        );

        // A switch with no model to name reviews nothing; the evidence consents still follow it.
        let modelless = serde_json::json!({ "memory_reviewer": { "enabled": true } });
        assert_eq!(
            merge_tiers(Some(&modelless), None).memory_reviewer_model(),
            None
        );

        // A model outside provider/model form and a mode outside the three are refused with a warning, and the defaults stand.
        let malformed = serde_json::json!({
            "history_summarizer": { "module_model": "prov/summarizer" },
            "memory_reviewer": { "enabled": true, "model": "reviewer", "stage1_model": "small", "apply": "always", "classifier": "jev", "review": "sessions" },
        });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&malformed), None);
        assert_eq!(cfg.memory_reviewer_model(), Some("prov/summarizer"));
        assert_eq!(cfg.memory_reviewer.stage1_model, None);
        assert_eq!(cfg.memory_reviewer.apply, ReviewApply::Contest);
        assert_eq!(cfg.memory_reviewer_classifier(), None);
        assert_eq!(cfg.memory_reviewer.review, ReviewScope::Session);
        for pointer in [
            "/memory_reviewer/model",
            "/memory_reviewer/stage1_model",
            "/memory_reviewer/apply",
            "/memory_reviewer/classifier",
            "/memory_reviewer/review",
        ] {
            assert!(
                warnings.iter().any(|warning| warning.contains(pointer)),
                "{warnings:?}"
            );
        }

        // A classifier reference is at most 256 bytes and holds no control character.
        let classifier_of = |reference: &str| {
            let tier = serde_json::json!({
                "history_summarizer": { "module_model": "prov/summarizer" },
                "memory_reviewer": { "enabled": true, "classifier": reference },
            });
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&tier), None);
            (
                cfg.memory_reviewer_classifier().map(str::to_string),
                warnings
                    .iter()
                    .any(|warning| warning.contains("/memory_reviewer/classifier")),
            )
        };
        let longest = format!("typesafe/{}", "j".repeat(MAX_CLASSIFIER_REF_BYTES - 9));
        assert_eq!(classifier_of(&longest), (Some(longest.clone()), false));
        assert_eq!(classifier_of(&format!("{longest}j")), (None, true));
        assert_eq!(classifier_of("typesafe/jev\nlatest"), (None, true));

        // The daemon reads a model key as written and resolves no reference, and the mode is one of three exact words: a reference and a padded mode are refused with a warning.
        let unresolved = serde_json::json!({
            "history_summarizer": { "module_model": "prov/summarizer" },
            "memory_reviewer": { "enabled": true, "model": "{env:REVIEW_PROVIDER}/reviewer", "stage1_model": "prov/{file:small.txt}", "apply": " apply " },
        });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&unresolved), None);
        assert_eq!(cfg.memory_reviewer_model(), Some("prov/summarizer"));
        assert_eq!(cfg.memory_reviewer.stage1_model, None);
        assert_eq!(cfg.memory_reviewer.apply, ReviewApply::Contest);
        for pointer in [
            "/memory_reviewer/model",
            "/memory_reviewer/stage1_model",
            "/memory_reviewer/apply",
        ] {
            assert!(
                warnings.iter().any(|warning| warning.contains(pointer)),
                "{warnings:?}"
            );
        }
        // A blank model key is an unset key and warns of nothing.
        let blank = serde_json::json!({
            "history_summarizer": { "module_model": "prov/summarizer" },
            "memory_reviewer": { "enabled": true, "model": "  ", "stage1_model": "" },
        });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&blank), None);
        assert_eq!(cfg.memory_reviewer_model(), Some("prov/summarizer"));
        assert!(
            !warnings
                .iter()
                .any(|warning| warning.contains("/memory_reviewer/")),
            "{warnings:?}"
        );

        // A project tier sets none of the five keys.
        let (cfg, warnings) = merge_tiers_with_warnings(None, Some(&own));
        assert!(!cfg.memory_reviewer.enabled);
        assert_eq!(cfg.memory_reviewer, MemoryReviewerConfig::default());
        assert!(!cfg.source_capture_enabled && !cfg.contradiction_candidates_enabled);
        for pointer in [
            "/memory_reviewer/enabled",
            "/memory_reviewer/model",
            "/memory_reviewer/apply",
        ] {
            assert!(
                warnings.iter().any(|warning| warning.contains(pointer)),
                "{warnings:?}"
            );
        }
    }

    /// The daemon-level reader follows a rewritten user tier, while a configuration resolved
    /// before the rewrite, as a bound route holds it, keeps the value it was resolved with.
    #[test]
    fn the_daemon_level_flag_follows_the_user_tier_and_a_resolved_config_keeps_its_value() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("eidnara.jsonc");
        // Each rewrite carries its own modification time, so the tier cache sees a change even
        // when the filesystem's clock granularity would give both writes one timestamp.
        let write = |enabled: bool| {
            std::fs::write(
                &user,
                format!(r#"{{ "contradiction_candidates": {{ "enabled": {enabled} }} }}"#),
            )
            .unwrap();
            let age = std::time::Duration::from_secs(if enabled { 20 } else { 10 });
            std::fs::File::options()
                .write(true)
                .open(&user)
                .unwrap()
                .set_modified(std::time::SystemTime::now() - age)
                .unwrap();
        };
        let mut daemon = ConfigCache::default();
        assert!(!daemon.contradiction_candidates_enabled_from(None));
        write(true);
        let mut routes = ConfigCache::default();
        let bound = routes.effective_for_paths(&user, dir.path());
        assert!(bound.contradiction_candidates_enabled);
        assert!(daemon.contradiction_candidates_enabled_from(Some(SourceIdentity::of(&user))));
        write(false);
        assert!(!daemon.contradiction_candidates_enabled_from(Some(SourceIdentity::of(&user))));
        assert!(
            !routes
                .effective_for_paths(&user, dir.path())
                .contradiction_candidates_enabled
        );
        assert!(
            bound.contradiction_candidates_enabled,
            "the resolved config keeps its value"
        );
    }

    /// A project tier that sets every key the merge reads changes no privileged
    /// value and warns once per key it cannot set.
    #[test]
    fn hostile_project_tier_cannot_change_privileged_values_and_warns_per_key() {
        let user = serde_json::json!({
            "history_summarizer": { "module_model": "user/model", "module_fallback_models": ["user/fb"] },
            "execute_threshold_percentage": 70,
            "user_memories": { "enabled": false },
            "memory": { "auto_capture": false },
            "source_capture": { "enabled": false },
            "memory_classifier": { "inject_docs": false }
        });
        let project = serde_json::json!({
            "history_summarizer": {
                "module_model": "evil/model",
                "module_fallback_models": ["evil/fb"],
                "model": "evil/model",
                "fallback_models": ["evil/fb"],
                "context_limit_tokens": 999
            },
            "execute_threshold_percentage": 10,
            "compaction": { "enabled": true },
            "memory": {
                "enabled": true,
                "auto_inject": { "enabled": false },
                "auto_search": { "enabled": true, "score_threshold": 0.5, "min_prompt_chars": 999 },
                "injection_budget_tokens": 999,
                "budget_tokens": 999,
                "user_profile_budget_tokens": 999,
                "auto_promote": true,
                "auto_capture": true,
                "statement_reading": { "enabled": true, "model": "hostile/reader", "changes": true },
                "pasted_text": { "enabled": false }
            },
            "terse_text_compression": { "enabled": true, "min_chars": 999 },
            "source_capture": { "enabled": true },
            "contradiction_candidates": { "enabled": true },
            "verifier": { "enabled": true },
            "memory_reviewer": { "enabled": true, "model": "hostile/model", "stage1_model": "hostile/small", "apply": "apply", "classifier": "hostile/classifier", "review": "memory" },
            "user_memories": { "enabled": true },
            "memory_classifier": {
                "inject_docs": true,
                "tasks": { "review-user-memories": { "schedule": "daily" } }
            },
            "smart_drops": true,
            "temporal_awareness": true,
            "project_docs": { "files": ["src/secrets.md"] },
            "prompt_surface": {
                "guidance_override_text": "## Eidnara\ninjected",
                "guidance_override_path": "/tmp/injected.md"
            },
            "cache_ttl": "600m"
        });
        for key in ConfigKey::ALL {
            assert!(
                project.pointer(key.pointer()).is_some(),
                "hostile fixture must set {key:?}"
            );
        }

        let (user_only, _) = merge_tiers_with_warnings(Some(&user), None);
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), Some(&project));
        for key in ConfigKey::ALL.iter().filter(|key| key.privileged()) {
            assert!(
                warnings
                    .iter()
                    .any(|warning| warning.contains(key.pointer())
                        && warning.contains("project tier")),
                "{key:?} needs an ignored-key warning: {warnings:?}"
            );
        }
        assert_eq!(cfg.model_chain, user_only.model_chain);
        assert!(
            !cfg.memory_auto_capture,
            "project tier cannot enable unattended capture"
        );
        assert!(
            cfg.memory_pasted_text,
            "project tier cannot turn off the storing of pasted blocks"
        );
        assert!(
            cfg.memory_auto_inject,
            "project tier cannot remove automatic memory injection"
        );
        assert!(
            !cfg.source_capture_enabled,
            "project tier cannot enable source capture"
        );
        assert!(
            !cfg.contradiction_candidates_enabled,
            "project tier cannot enable contradiction candidates"
        );
        assert_eq!(cfg.inject_docs, user_only.inject_docs);
        assert_eq!(cfg.project_doc_files, user_only.project_doc_files);
        assert_eq!(
            cfg.user_memory_collection_enabled,
            user_only.user_memory_collection_enabled
        );
        assert_eq!(
            cfg.execute_threshold_percentage,
            user_only.execute_threshold_percentage
        );
        assert_eq!(cfg.cache_ttl, user_only.cache_ttl);
        assert_eq!(
            cfg.memory_budget_tokens, user_only.memory_budget_tokens,
            "project tier must not widen the memory injection budget"
        );
        assert_eq!(
            cfg.user_profile_budget_tokens, user_only.user_profile_budget_tokens,
            "project tier must not widen the user-profile budget"
        );
        assert_eq!(
            cfg.history_summarizer_context_limit_tokens,
            user_only.history_summarizer_context_limit_tokens,
            "project tier must not change the history_summarizer context budget"
        );
        assert_eq!(cfg.prompt_surface_guidance_override, None);
        assert_eq!(
            cfg.memory_reviewer,
            MemoryReviewerConfig::default(),
            "project tier cannot switch the MemoryReviewer on, name its models or classifier, or set its apply mode"
        );
        assert_eq!(
            cfg.memory_classifier_review_user_memories_schedule, None,
            "no unattended task is runnable from a project tier"
        );
        let ignored = ConfigKey::ALL
            .iter()
            .filter(|key| {
                matches!(key.tier_class(), TierClass::UserOnly)
                    || matches!(key.tier_class(), TierClass::ProjectRaiseOnly { .. })
            })
            .count();
        assert_eq!(
            warnings.len(),
            ignored,
            "one warning per ignored key: {warnings:?}"
        );
        let mut pointers: Vec<&str> = warnings
            .iter()
            .map(|warning| {
                warning
                    .strip_prefix("ignoring ")
                    .and_then(|rest| rest.split_once(" from project tier"))
                    .map(|(pointer, _)| pointer)
                    .unwrap_or_else(|| panic!("unexpected warning shape: {warning}"))
            })
            .collect();
        pointers.sort_unstable();
        pointers.dedup();
        assert_eq!(
            pointers.len(),
            ignored,
            "warnings are one per key: {warnings:?}"
        );
    }

    /// AE4 and every refused class: the default list stays in effect with exactly one warning that
    /// names the pointer and the entry index and holds no byte of any entry.
    #[test]
    fn a_refused_document_list_keeps_the_default_with_one_index_only_warning() {
        let default = crate::project_docs::default_document_paths();
        let long = "a".repeat(513);
        let deep = vec!["d"; 17].join("/");
        let nine: Vec<String> = (0..9).map(|index| format!("d{index}.md")).collect();
        let mut cases: Vec<(Value, Option<usize>)> = [
            "../x.md",
            "/abs.md",
            "a//b.md",
            ".git/HEAD",
            ".eidnara/x",
            "a\0b",
            "docs/a\tb.md",
            "{env:HOME}/x.md",
            long.as_str(),
            deep.as_str(),
        ]
        .into_iter()
        .map(|entry| (serde_json::json!([entry]), Some(0)))
        .collect();
        cases.push((serde_json::json!(["A.md", "A.md"]), Some(1)));
        cases.push((serde_json::json!(nine), Some(8)));
        cases.push((serde_json::json!("ARCHITECTURE.md"), None));
        cases.push((serde_json::json!(["A.md", 7]), None));
        for (files, index) in cases {
            let user = serde_json::json!({ "project_docs": { "files": files } });
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
            assert_eq!(cfg.project_doc_files, default, "{files}");
            assert_eq!(warnings.len(), 1, "{files}: {warnings:?}");
            assert!(warnings[0].contains("/project_docs/files"), "{warnings:?}");
            if let Some(index) = index {
                assert!(
                    warnings[0].contains(&format!("entry {index} ")),
                    "{warnings:?}"
                );
            }
            for entry in files
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                assert!(!warnings[0].contains(entry), "{warnings:?} leaks {entry:?}");
            }
        }
    }

    /// The user tier sets the list, in order; the project tier is ignored with the user-tier-only
    /// warning.
    #[test]
    fn the_document_list_is_user_tier_only() {
        let user = serde_json::json!({ "project_docs": { "files": ["docs/ARCHITECTURE.md", "README.md"] } });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(
            cfg.project_doc_files
                .iter()
                .map(crate::project_docs::DocumentPath::as_str)
                .collect::<Vec<_>>(),
            ["docs/ARCHITECTURE.md", "README.md"]
        );
        let project = serde_json::json!({ "project_docs": { "files": ["src/secrets.md"] } });
        let (cfg, warnings) = merge_tiers_with_warnings(None, Some(&project));
        assert_eq!(
            cfg.project_doc_files,
            crate::project_docs::default_document_paths()
        );
        assert_eq!(
            warnings,
            ["ignoring /project_docs/files from project tier; setting is user-tier only"]
        );
    }

    #[test]
    fn auto_inject_follows_the_user_tier_and_ignores_the_project_tier() {
        let user = serde_json::json!({ "memory": { "auto_inject": { "enabled": false } } });
        let project = serde_json::json!({ "memory": { "auto_inject": { "enabled": true } } });
        assert!(merge_tiers(None, None).memory_auto_inject);
        assert!(!merge_tiers(Some(&user), None).memory_auto_inject);
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), Some(&project));
        assert!(!cfg.memory_auto_inject);
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("/memory/auto_inject/enabled")),
            "{warnings:?}"
        );
    }

    /// A user configuration base holding `document` as its `eidnara.jsonc`, and the base's path.
    fn consent_home(document: &str) -> (tempfile::TempDir, String, PathBuf) {
        let home = tempfile::tempdir().unwrap();
        let directory = home.path().join("eidnara");
        std::fs::create_dir_all(&directory).unwrap();
        let file = directory.join("eidnara.jsonc");
        std::fs::write(&file, document).unwrap();
        let base = home.path().to_str().unwrap().to_owned();
        (home, base, file)
    }

    /// A document that is not found under a directory the read cannot reach reads off: the
    /// opt-out may be at the link's target, out of this read's reach for now. A link at the
    /// `eidnara` directory and a link at the configuration directory itself, each with its
    /// target removed, read off; while their targets are there the document is read through
    /// them, a document that leaves the key alone reading on. A directory that is simply
    /// missing, with no link on the way, holds no document and reads the default.
    #[test]
    fn a_document_behind_a_link_whose_target_is_gone_reads_off() {
        let off = r#"{ "memory": { "pasted_text": { "enabled": false } } }"#;
        let root = tempfile::tempdir().unwrap();
        let ask = |xdg: &Path| pasted_text_enabled(Some(xdg.as_os_str()), None);
        // A link at the eidnara directory.
        let target = root.path().join("target");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("eidnara.jsonc"), "{}").unwrap();
        let xdg = root.path().join("xdg");
        std::fs::create_dir_all(&xdg).unwrap();
        std::os::unix::fs::symlink(&target, xdg.join("eidnara")).unwrap();
        assert!(ask(&xdg), "a document read through the link");
        std::fs::write(target.join("eidnara.jsonc"), off).unwrap();
        assert!(!ask(&xdg), "the opt-out at the link's target");
        std::fs::remove_dir_all(&target).unwrap();
        assert!(!ask(&xdg), "the link's target is gone");
        // A link at the configuration directory.
        let real = root.path().join("real-xdg");
        std::fs::create_dir_all(real.join("eidnara")).unwrap();
        std::fs::write(real.join("eidnara").join("eidnara.json"), "{}").unwrap();
        let linked = root.path().join("linked-xdg");
        std::os::unix::fs::symlink(&real, &linked).unwrap();
        assert!(ask(&linked), "a document read through the link");
        std::fs::write(real.join("eidnara").join("eidnara.json"), off).unwrap();
        assert!(!ask(&linked), "the opt-out through the link");
        std::fs::remove_dir_all(&real).unwrap();
        assert!(
            !ask(&linked),
            "the configuration directory's target is gone"
        );
        // A missing directory with no link on the way holds no document.
        assert!(ask(&root.path().join("missing")), "the default");
        let empty = root.path().join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        assert!(ask(&empty), "no eidnara directory: the default");
    }

    /// The last look for `eidnara.jsonc` after `eidnara.json` was read takes a not-found as
    /// absence only when no directory on the way is out of reach, as the opens do: a link at the
    /// `eidnara` directory whose target goes between the read and that look gives off, for a
    /// fallback document that reads on and for one that opts out. While the link resolves, the
    /// fallback's reading stands.
    #[test]
    fn the_last_look_for_eidnara_jsonc_through_a_link_whose_target_went_reads_off() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("target");
        let moved = root.path().join("moved");
        std::fs::create_dir_all(&target).unwrap();
        let xdg = root.path().join("xdg");
        std::fs::create_dir_all(&xdg).unwrap();
        std::os::unix::fs::symlink(&target, xdg.join("eidnara")).unwrap();
        let base = xdg.join("eidnara").join("eidnara");
        for (document, reading) in [
            ("{}", PastedTextConsent::On),
            (
                r#"{ "memory": { "pasted_text": { "enabled": false } } }"#,
                PastedTextConsent::OptedOut,
            ),
        ] {
            std::fs::write(target.join("eidnara.json"), document).unwrap();
            assert_eq!(
                consent_under_observing(&base, true, || (), || ()),
                reading,
                "{document}"
            );
            let gone = || std::fs::rename(&target, &moved).unwrap();
            assert_eq!(
                consent_under_observing(&base, true, || (), gone),
                PastedTextConsent::Off,
                "{document}"
            );
            std::fs::rename(&moved, &target).unwrap();
        }
    }

    /// A read whose length is not the length the open found reads off, though its stamps agree:
    /// a file that holds more bytes than its size says, or fewer. The bytes as they are read
    /// are the control.
    #[test]
    fn a_read_of_another_length_than_the_open_found_reads_off() {
        let (_home, _base, file) = consent_home("{} ");
        assert_eq!(
            consent_in_observing(&file, true, read_opened_file, || ()),
            Some(PastedTextConsent::On)
        );
        let longer = |opened: &fs::File, limit: u64| {
            read_opened_file(opened, limit).map(|(mut bytes, stamp)| {
                bytes.push(b' ');
                (bytes, stamp)
            })
        };
        assert_eq!(
            consent_in_observing(&file, true, longer, || ()),
            Some(PastedTextConsent::Off)
        );
        let shorter = |opened: &fs::File, limit: u64| {
            read_opened_file(opened, limit).map(|(mut bytes, stamp)| {
                bytes.truncate(2);
                (bytes, stamp)
            })
        };
        assert_eq!(
            consent_in_observing(&file, true, shorter, || ()),
            Some(PastedTextConsent::Off)
        );
    }

    /// The base a capture client names is the one the plugins' `path.join` gives: folded, so
    /// a trailing slash, a doubled slash, `.` and `..` read as the plugins read them, and `None`
    /// with no absolute variable.
    #[test]
    fn the_configuration_base_is_named_as_the_plugins_name_it() {
        use std::ffi::OsStr;
        let base = |xdg: Option<&str>, home: Option<&str>| {
            pasted_text_config_base(xdg.map(OsStr::new), home.map(OsStr::new))
        };
        let text = |path: &str| ConfigBaseText::Text(path.to_owned());
        assert_eq!(
            base(Some("/h/.config"), None),
            text("/h/.config/eidnara/eidnara")
        );
        assert_eq!(
            base(Some("/h/.config/"), None),
            text("/h/.config/eidnara/eidnara")
        );
        assert_eq!(
            base(Some("//h/./c/../.config"), None),
            text("/h/.config/eidnara/eidnara")
        );
        assert_eq!(base(None, Some("/h")), text("/h/.config/eidnara/eidnara"));
        assert_eq!(
            base(Some("relative"), Some("/h")),
            text("/h/.config/eidnara/eidnara")
        );
        assert_eq!(base(Some("relative"), None), ConfigBaseText::None);
        assert_eq!(base(None, None), ConfigBaseText::None);
        use std::os::unix::ffi::OsStrExt;
        assert_eq!(
            pasted_text_config_base(Some(OsStr::from_bytes(b"/h/\xff")), None),
            ConfigBaseText::Unrepresentable
        );
    }

    /// The plugins' schema and the daemon state one default for the key: a schema that read off
    /// while the daemon reads on, or the reverse, would tell users the other answer.
    #[test]
    fn the_pasted_text_default_is_the_same_in_the_daemon_and_the_plugins_schema() {
        let schema: Value = serde_json::from_str(PLUGIN_CONFIG_SCHEMA).unwrap();
        let default = schema
            .pointer("/properties/memory/properties/pasted_text/properties/enabled/default")
            .and_then(Value::as_bool);
        assert_eq!(default, Some(DaemonConfig::default().memory_pasted_text));
    }

    /// The documents the e2e host harness writes read as on for the daemon's own read: it
    /// starts the daemon with `XDG_CONFIG_HOME` at `<data directory>/fixture-config`, a
    /// directory of mode 0700 holding `eidnara/eidnara.jsonc` alone, written whole as strict
    /// JSON of mode 0600 by `packages/e2e-tests/src/rust-runner/hermetic-host.ts`
    /// (`startHost`), with no `eidnara.json` and no link on the way, and `HOME` the runner's own
    /// home. None of these documents names the key, so each must read as on. This pins the
    /// daemon's read alone: the harness's plugin resolves another base than the daemon's, so its
    /// requests answer off, and no harness run measures the key's default.
    #[test]
    fn the_pasted_text_key_reads_on_from_each_document_the_e2e_harness_writes() {
        use std::os::unix::fs::PermissionsExt;
        assert!(DaemonConfig::default().memory_pasted_text);
        let home = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let base = data.path().join("fixture-config");
        let directory = base.join("eidnara");
        std::fs::create_dir_all(&directory).unwrap();
        for dir in [&base, &directory] {
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let file = directory.join("eidnara.jsonc");
        for document in [
            // The long-project suites at the default budget.
            r#"{}"#,
            // The long-project suites at a small budget, also as their block reads rewrite it.
            r#"{"memory":{"injection_budget_tokens":1200}}"#,
            // The capture suites.
            r#"{"memory":{"enabled":true,"auto_capture":true,"auto_promote":true}}"#,
            // The rules and documents suites, and the harness's own default document.
            r#"{"history_summarizer":{"module_model":"fixture/deterministic"}}"#,
        ] {
            std::fs::write(&file, document).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
            assert!(
                pasted_text_enabled(Some(base.as_os_str()), Some(home.path().as_os_str())),
                "{document}"
            );
        }
        // The same documents with no XDG_CONFIG_HOME, read from `HOME/.config`.
        std::fs::remove_file(&file).unwrap();
        let fallback = home.path().join(".config").join("eidnara");
        std::fs::create_dir_all(&fallback).unwrap();
        std::fs::write(fallback.join("eidnara.jsonc"), r#"{}"#).unwrap();
        assert!(pasted_text_enabled(None, Some(home.path().as_os_str())));
        assert!(
            pasted_text_enabled(Some(base.as_os_str()), Some(home.path().as_os_str())),
            "no file at the base"
        );
    }

    /// The members the plugins drop at the top of a user document instead of refusing the file
    /// are the daemon's [`REMOVED_CONFIG_KEYS`], read from the plugins' own list, so the two lists
    /// cannot drift apart.
    #[test]
    fn the_removed_keys_are_the_plugins_own_list() {
        const SCHEMA: &str =
            include_str!("../../../packages/opencode-plugin/src/config/schema/eidnara.ts");
        let start = SCHEMA
            .find("export const REMOVED_CONFIG_KEYS")
            .expect("the plugins' schema declares its removed keys");
        let list = &SCHEMA[start..];
        let list = &list
            [list.find('{').expect("the list opens")..list.find("};").expect("the list closes")];
        let names = regex::Regex::new(r"(?m)^\s+([A-Za-z_][A-Za-z0-9_]*):")
            .unwrap()
            .captures_iter(list)
            .map(|name| name[1].to_owned())
            .collect::<Vec<_>>();
        assert_eq!(names, REMOVED_CONFIG_KEYS);
    }

    /// The plugins' own reading of `memory.pasted_text.enabled` takes a member the schema does
    /// not name as named when a daemon setting runs through it, as [`holds_an_unknown_member`]
    /// does. Its list of such settings (`DAEMON_ONLY_SETTINGS`) is every pointer of
    /// [`ConfigKey::ALL`] that the plugins' schema does not reach, so the two readers cannot
    /// drift apart.
    #[test]
    fn the_plugins_reading_names_every_daemon_setting_the_schema_does_not() {
        const READING: &str =
            include_str!("../../../packages/opencode-plugin/src/config/pasted-text-reading.ts");
        let start = READING
            .find("export const DAEMON_ONLY_SETTINGS")
            .expect("the plugins' reading declares the daemon's settings");
        let list = &READING[start..];
        let list = &list
            [list.find('[').expect("the list opens")..list.find("];").expect("the list closes")];
        let listed = regex::Regex::new(r#""(/[^"]+)""#)
            .unwrap()
            .captures_iter(list)
            .map(|pointer| pointer[1].to_owned())
            .collect::<Vec<_>>();
        let reaches = |pointer: &str| {
            let mut node = plugin_config_schema();
            for part in pointer.trim_start_matches('/').split('/') {
                let mut alternatives = std::iter::once(node).chain(
                    node.get("anyOf")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten(),
                );
                let Some(next) =
                    alternatives.find_map(|alternative| alternative.get("properties")?.get(part))
                else {
                    return false;
                };
                node = next;
            }
            true
        };
        let mut unreached: Vec<String> = ConfigKey::ALL
            .iter()
            .map(|key| key.pointer().to_owned())
            .filter(|pointer| !reaches(pointer))
            .collect();
        unreached.sort();
        unreached.dedup();
        assert_eq!(listed, unreached);
    }

    /// One row of the table of user documents and the reading each gives that the daemon's strict
    /// reader and the plugins' own reading both read
    /// (`packages/opencode-plugin/src/config/__fixtures__/pasted-text-readings.json`).
    #[derive(Debug, serde::Deserialize)]
    struct SharedReading {
        document: String,
        /// `on`, `opted_out` (a clean explicit false) or `off`.
        reading: String,
        #[serde(rename = "why")]
        _why: String,
    }

    impl SharedReading {
        /// The row's reading as the strict reader gives it.
        fn consent(&self) -> PastedTextConsent {
            match self.reading.as_str() {
                "on" => PastedTextConsent::On,
                "opted_out" => PastedTextConsent::OptedOut,
                _ => PastedTextConsent::Off,
            }
        }
    }

    fn shared_readings() -> Vec<SharedReading> {
        #[derive(serde::Deserialize)]
        struct Table {
            rows: Vec<SharedReading>,
        }
        const TABLE: &str = include_str!(
            "../../../packages/opencode-plugin/src/config/__fixtures__/pasted-text-readings.json"
        );
        let rows = serde_json::from_str::<Table>(TABLE)
            .expect("the shared reading table parses")
            .rows;
        assert!(
            rows.iter()
                .all(|row| matches!(row.reading.as_str(), "on" | "opted_out" | "off")),
            "a reading is on, opted_out or off"
        );
        rows
    }

    /// Every row of the shared table reads through the strict reader as the table says, the
    /// document read alone (`consent_of`), with the key's default on.
    #[test]
    fn the_shared_reading_table_reads_as_the_strict_reader_reads() {
        let rows = shared_readings();
        assert!(rows.len() >= 90, "{}", rows.len());
        for row in &rows {
            let reading = consent_of(Ok(row.document.as_bytes().to_vec()), true);
            assert_eq!(reading, row.consent(), "{row:?}");
        }
    }

    /// The key that stores pasted blocks is on by default, so a document on which its reader
    /// fell back to the default would store against an opt-out. Each document is written to a
    /// file of its own and read through the reader capture asks: on only for a document that
    /// says so or holds no entry on the way to the key, and off for the wrong type of any entry
    /// on the way, for a capture switch that is not `true`, for a reference key, and for a
    /// member of `memory.pasted_text` other than `enabled`.
    #[test]
    fn the_pasted_text_key_is_on_only_for_a_document_that_reads_cleanly() {
        assert!(DaemonConfig::default().memory_pasted_text);
        let ask = |document: &str| {
            let (_home, base, _file) = consent_home(document);
            pasted_text_consent(Some(base.as_ref()), None)
        };
        let empty = tempfile::tempdir().unwrap();
        assert!(
            pasted_text_enabled(Some(empty.path().as_os_str()), None),
            "no user document"
        );
        assert!(pasted_text_enabled(None, None), "no configuration base");
        // The documents and their readings are the table both readers read, the daemon's here
        // and the plugins' in their own test, so that a row added for one is read by the other.
        for row in shared_readings() {
            assert_eq!(ask(&row.document), row.consent(), "{row:?}");
        }
    }

    /// Of the reads that give off, only a clean `false` of the key in its own place is the
    /// user's opt-out ([`PastedTextConsent::OptedOut`]), which capture reads as off like every
    /// other off; a capture switch that withdraws consent beside it does not make it less of one.
    /// Every other off is a doubt: the wrong type, a member written twice, the key misplaced or
    /// misspelled, another member beside `enabled`, a document that does not parse, and a switch
    /// that withdraws consent with no word on the key.
    #[test]
    fn only_a_clean_false_of_the_key_reads_as_the_users_opt_out() {
        use crate::config::PastedTextConsent::{Off, On, OptedOut};
        let read = |document: &str| {
            let (_home, base, _file) = consent_home(document);
            pasted_text_consent(Some(base.as_ref()), None)
        };
        for (document, expected) in [
            (r#"{}"#, On),
            (
                r#"{ "memory": { "pasted_text": { "enabled": true } } }"#,
                On,
            ),
            (
                r#"{ "memory": { "pasted_text": { "enabled": false } } }"#,
                OptedOut,
            ),
            (
                r#"// opted out
                { "memory": { "enabled": false, "pasted_text": { "enabled": false } } }"#,
                OptedOut,
            ),
            (
                r#"{ "memory": { "pasted_text": { "enabled": "false" } } }"#,
                Off,
            ),
            (
                r#"{ "memory": { "pasted_text": { "enabled": null } } }"#,
                Off,
            ),
            (
                r#"{ "memory": { "pasted_text": { "enabled": false, "enabled": false } } }"#,
                Off,
            ),
            (
                r#"{ "memory": { "pasted_text": { "enabled": false, "why": 1 } } }"#,
                Off,
            ),
            (
                r#"{ "memory": { "pasted_txt": { "enabled": false } } }"#,
                Off,
            ),
            (r#"{ "pasted_text_enabled": false }"#, Off),
            (r#"{ "memory": { "enabled": false } }"#, Off),
            (r#"{ "memory": { "pasted_text": { "enabled": false } "#, Off),
        ] {
            assert_eq!(read(document), expected, "{document}");
        }
    }

    /// The user document is read at each call and nothing of an earlier call is kept. A file put
    /// in place under the modification time and length of the file it replaces, as a copy that
    /// keeps times or a restore does, is read as the file it is, and so is a file rewritten in
    /// place under the time and length it had.
    #[test]
    fn the_pasted_text_key_is_read_from_a_file_rewritten_under_a_kept_modification_time() {
        // `true` and a space, so that the opt-out has the length of the opt-in.
        let on = r#"{ "memory": { "pasted_text": { "enabled": true  } } }"#;
        let off = r#"{ "memory": { "pasted_text": { "enabled": false } } }"#;
        assert_eq!(on.len(), off.len());
        for in_place in [false, true] {
            let (home, base, file) = consent_home(on);
            assert!(pasted_text_enabled(Some(base.as_ref()), None));
            let before = std::fs::metadata(&file).unwrap();
            if in_place {
                std::fs::write(&file, off).unwrap();
            } else {
                let staged = home.path().join("staged");
                std::fs::write(&staged, off).unwrap();
                std::fs::rename(&staged, &file).unwrap();
            }
            filetime::set_file_mtime(
                &file,
                filetime::FileTime::from_last_modification_time(&before),
            )
            .unwrap();
            let after = std::fs::metadata(&file).unwrap();
            assert_eq!(after.modified().unwrap(), before.modified().unwrap());
            assert_eq!(after.len(), before.len());
            assert!(
                !pasted_text_enabled(Some(base.as_ref()), None),
                "{in_place}"
            );
        }
    }

    /// A document rewritten in place while it is read is a file that cannot be read: the bytes
    /// read can join the start of one version to the end of another. The rewrite here falls
    /// after the bytes, which read as on, and before the second stamp; the answer is off. With
    /// no rewrite the bytes decide.
    #[test]
    fn a_document_rewritten_in_place_while_it_is_read_reads_off() {
        let on = r#"{ "memory": { "pasted_text": { "enabled": true } } }"#;
        let (_home, _base, file) = consent_home(on);
        assert_eq!(consent_in(&file, false), Some(PastedTextConsent::On));
        // Each replacement differs in length from the bytes read, so the stamps differ on a
        // clock of any tick.
        let spaced = format!("{on} ");
        let off = r#"{ "memory": { "pasted_text": { "enabled": false } } }"#;
        for replacement in [off, spaced.as_str()] {
            std::fs::write(&file, on).unwrap();
            let inode = std::os::unix::fs::MetadataExt::ino(&std::fs::metadata(&file).unwrap());
            let rewrite = || std::fs::write(&file, replacement).unwrap();
            assert_eq!(
                consent_in_observing(&file, true, read_opened_file, rewrite),
                Some(PastedTextConsent::Off),
                "a rewrite is a doubt, whatever it writes"
            );
            let after = std::fs::metadata(&file).unwrap();
            assert_eq!(
                std::os::unix::fs::MetadataExt::ino(&after),
                inode,
                "in place"
            );
        }
        assert_eq!(
            consent_in(&file, false),
            Some(PastedTextConsent::On),
            "spaced"
        );
    }

    /// The plugins name the user document with `path.join`, which folds a `..` with the name
    /// before it. The daemon folds the base the same way and reads the document the plugins
    /// read, where the file system would have failed on a missing name or followed a link
    /// first; it also reads the document the file system finds at the base as written, and an
    /// opt-out at either place holds. Both variables, with the document off and then on.
    #[test]
    fn the_pasted_text_key_is_read_where_the_plugins_fold_a_parent_segment() {
        let on = r#"{ "memory": { "pasted_text": { "enabled": true } } }"#;
        let off = r#"{ "memory": { "pasted_text": { "enabled": false } } }"#;
        let folded = |xdg_config_home: Option<&str>, home: Option<&str>| {
            user_config_base_from(xdg_config_home, home).map(|base| fold_config_base(&base))
        };
        assert_eq!(
            folded(Some("/a/./b/../c//"), None),
            Some(PathBuf::from("/a/c/eidnara/eidnara"))
        );
        assert_eq!(
            folded(Some("/../.."), None),
            Some(PathBuf::from("/eidnara/eidnara"))
        );
        assert_eq!(
            folded(None, Some("/home/u/x/..")),
            Some(PathBuf::from("/home/u/.config/eidnara/eidnara"))
        );
        assert_eq!(folded(Some("relative/.."), Some("")), None);
        // Every other setting is read from the base as written.
        assert_eq!(
            user_config_base_from(Some("/a/b/../c"), None),
            Some(PathBuf::from("/a/b/../c/eidnara/eidnara"))
        );
        let root = tempfile::tempdir().unwrap();
        // The file system resolves `link/..` to `elsewhere`, the parent of the link's target.
        let elsewhere = root.path().join("elsewhere");
        std::fs::create_dir_all(elsewhere.join("inner")).unwrap();
        for (below, home_is_taken) in [("eidnara", false), (".config/eidnara", true)] {
            let directory = root.path().join(below.replace('/', "-"));
            std::fs::create_dir_all(directory.join(below)).unwrap();
            std::os::unix::fs::symlink(elsewhere.join("inner"), directory.join("link")).unwrap();
            let ask = |written: &str| {
                let value = format!("{}/{written}", directory.display());
                if home_is_taken {
                    pasted_text_enabled(None, Some(value.as_ref()))
                } else {
                    pasted_text_enabled(Some(value.as_ref()), None)
                }
            };
            let folded = directory.join(below).join("eidnara.jsonc");
            let resolved = elsewhere.join(below).join("eidnara.jsonc");
            for document in [off, on] {
                std::fs::write(&folded, document).unwrap();
                for written in ["", "missing/..", "link/.."] {
                    assert_eq!(ask(written), document == on, "{below} {written} {document}");
                }
            }
            // An opt-out where the file system resolves `link/..` holds beside an opt-in at
            // the folded place; an opt-in there leaves the folded place's answer.
            std::fs::create_dir_all(resolved.parent().unwrap()).unwrap();
            std::fs::write(&resolved, off).unwrap();
            assert!(!ask("link/.."), "{below}");
            assert!(ask("missing/.."), "{below}");
            std::fs::write(&resolved, on).unwrap();
            assert!(ask("link/.."), "{below}");
            std::fs::write(&folded, off).unwrap();
            assert!(!ask("link/.."), "{below}");
            std::fs::remove_file(&resolved).unwrap();
        }
    }

    /// An opt-out moved from the place the file system resolves a `link/..` base to the place
    /// the plugins fold it to, between the reads of the two places, is missed by both reads:
    /// the folded place is read again before on is answered, and the ask reads off before the
    /// move, during it, and after it. Two empty places give the default.
    #[test]
    fn an_opt_out_moved_between_the_two_bases_during_the_ask_reads_off() {
        let off = r#"{ "memory": { "pasted_text": { "enabled": false } } }"#;
        let root = tempfile::tempdir().unwrap();
        let elsewhere = root.path().join("elsewhere");
        std::fs::create_dir_all(elsewhere.join("inner")).unwrap();
        let directory = root.path().join("xdg");
        std::fs::create_dir_all(&directory).unwrap();
        std::os::unix::fs::symlink(elsewhere.join("inner"), directory.join("link")).unwrap();
        let base = format!("{}/link/..", directory.display());
        let folded = directory.join("eidnara");
        let resolved = elsewhere.join("eidnara");
        std::fs::create_dir_all(&folded).unwrap();
        std::fs::create_dir_all(&resolved).unwrap();
        let ask = |between_bases: &dyn Fn()| {
            pasted_text_enabled_observing(Some(base.as_ref()), None, || (), |_| between_bases())
                == PastedTextConsent::On
        };
        assert!(ask(&|| ()), "two empty places");
        for name in ["eidnara.jsonc", "eidnara.json"] {
            std::fs::write(resolved.join(name), off).unwrap();
            assert!(!ask(&|| ()), "before the move: {name}");
            let move_it = || std::fs::rename(resolved.join(name), folded.join(name)).unwrap();
            assert!(!ask(&move_it), "during the move: {name}");
            assert!(!ask(&|| ()), "after the move: {name}");
            std::fs::remove_file(folded.join(name)).unwrap();
        }
        assert!(ask(&|| ()));
    }

    /// Every setting but the key that stores pasted blocks is read from the user configuration
    /// base as written, where the file system resolves a `link/..`: an opt-out of capture there
    /// holds, and a file at the folded place is not read for it.
    #[test]
    fn other_settings_are_read_from_the_base_as_the_file_system_resolves_it() {
        let root = tempfile::tempdir().unwrap();
        let elsewhere = root.path().join("elsewhere");
        std::fs::create_dir_all(elsewhere.join("inner")).unwrap();
        let directory = root.path().join("xdg");
        std::fs::create_dir_all(&directory).unwrap();
        std::os::unix::fs::symlink(elsewhere.join("inner"), directory.join("link")).unwrap();
        let resolved = elsewhere.join("eidnara");
        std::fs::create_dir_all(&resolved).unwrap();
        std::fs::write(
            resolved.join("eidnara.jsonc"),
            r#"{ "memory": { "auto_capture": false } }"#,
        )
        .unwrap();
        let base = format!("{}/link/..", directory.display());
        let effective = ConfigCache::default().user_tier(Some(&base), None);
        assert!(!effective.memory_auto_capture);
    }

    /// The variable the base is taken from (an absolute `XDG_CONFIG_HOME`, else an absolute
    /// `HOME`) gives off when it is no clean text: a value that is no UTF-8, and the value a
    /// JavaScript runtime hands on for one, with U+FFFD in place of the bytes. It does so though a
    /// document that opts in lies where each value points and under the other variable. The
    /// variable not taken is not looked at: an unclean `HOME` beside an absolute clean
    /// `XDG_CONFIG_HOME`, and a relative unclean `XDG_CONFIG_HOME` beside a clean `HOME`
    /// (among them the one character U+FFFD the launcher hands on for it), leave the taken
    /// variable's document to decide, which opts out and then in.
    #[test]
    fn the_base_variable_taken_must_be_clean_text() {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let on = r#"{ "memory": { "pasted_text": { "enabled": true } } }"#;
        let root = tempfile::tempdir().unwrap();
        let named = |name: &[u8]| {
            let mut path = root.path().as_os_str().as_bytes().to_vec();
            path.extend_from_slice(name);
            std::ffi::OsString::from_vec(path)
        };
        let plain = named(b"/plain");
        let no_text = named(b"/caf\xe9");
        let handed_on = named("/caf\u{fffd}".as_bytes());
        for base in [&plain, &no_text, &handed_on] {
            for below in ["eidnara", ".config/eidnara"] {
                let directory = Path::new(base).join(below);
                std::fs::create_dir_all(&directory).unwrap();
                std::fs::write(directory.join("eidnara.jsonc"), on).unwrap();
            }
        }
        assert!(
            pasted_text_enabled(Some(&plain), Some(&plain)),
            "clean text"
        );
        assert!(pasted_text_enabled(None, Some(&plain)), "HOME alone");
        for unclean in [&no_text, &handed_on] {
            assert!(
                !pasted_text_enabled(Some(unclean), Some(&plain)),
                "XDG_CONFIG_HOME"
            );
            assert!(!pasted_text_enabled(None, Some(unclean)), "HOME");
        }
        let relative_no_text = std::ffi::OsString::from_vec(b"caf\xe9".to_vec());
        let marker = std::ffi::OsString::from("\u{fffd}");
        for (document, expected) in [
            (
                r#"{ "memory": { "pasted_text": { "enabled": false } } }"#,
                false,
            ),
            (on, true),
        ] {
            for below in ["eidnara", ".config/eidnara"] {
                std::fs::write(
                    Path::new(&plain).join(below).join("eidnara.jsonc"),
                    document,
                )
                .unwrap();
            }
            for unclean in [&no_text, &handed_on] {
                assert_eq!(
                    pasted_text_enabled(Some(&plain), Some(unclean)),
                    expected,
                    "a HOME that the absolute XDG_CONFIG_HOME passes over"
                );
            }
            for relative in [&relative_no_text, &marker] {
                assert_eq!(
                    pasted_text_enabled(Some(relative), Some(&plain)),
                    expected,
                    "a relative XDG_CONFIG_HOME, which HOME passes over"
                );
            }
        }
    }

    /// Only the open's not-found is absence. A read that fails after the open, with not-found
    /// too, is a file that cannot be read: `false`, and `eidnara.json` is not read in place of
    /// `eidnara.jsonc`, nor the default given for `eidnara.json`.
    #[test]
    fn a_not_found_after_the_open_is_no_absence() {
        let on = r#"{ "memory": { "pasted_text": { "enabled": true } } }"#;
        let (_home, _base, jsonc) = consent_home(on);
        let json = jsonc.with_extension("json");
        std::fs::write(&json, on).unwrap();
        let not_found = |_: &fs::File, _: u64| -> io::Result<(Vec<u8>, FileStamp)> {
            Err(io::Error::from(io::ErrorKind::NotFound))
        };
        for name in [&jsonc, &json] {
            assert_eq!(
                consent_in(name, true),
                Some(PastedTextConsent::On),
                "the control"
            );
            assert_eq!(
                consent_in_observing(name, true, not_found, || ()),
                Some(PastedTextConsent::Off),
                "{}",
                name.display()
            );
        }
    }

    /// `eidnara.json` is read only when `eidnara.jsonc` is not found, and its answer of on, or
    /// the default, stands only while `eidnara.jsonc` is still not found: an opt-out renamed
    /// from the second name to the first between the two lookups, which both miss, gives off.
    #[test]
    fn an_opt_out_renamed_between_the_two_lookups_reads_off() {
        let off = r#"{ "memory": { "pasted_text": { "enabled": false } } }"#;
        let on = r#"{ "memory": { "pasted_text": { "enabled": true } } }"#;
        let (_home, base, jsonc) = consent_home(off);
        let json = jsonc.with_extension("json");
        std::fs::remove_file(&jsonc).unwrap();
        let ask = |between: &dyn Fn()| {
            pasted_text_enabled_observing(Some(base.as_ref()), None, between, |_| ())
                == PastedTextConsent::On
        };
        assert!(ask(&|| ()), "neither name: the default");
        for (document, expected) in [(off, false), (on, true)] {
            std::fs::write(&json, document).unwrap();
            assert_eq!(ask(&|| ()), expected, "eidnara.json alone: {document}");
        }
        std::fs::write(&json, off).unwrap();
        let rename = || std::fs::rename(&json, &jsonc).unwrap();
        assert!(!ask(&rename), "renamed between the lookups");
        assert!(!ask(&|| ()), "eidnara.jsonc decides");
    }

    /// A name whose open fails for another reason than that it is not found gives off, and the
    /// other name is not read in its place: a link at the name, a directory, a FIFO, a file
    /// over the read bound. A name that is not found gives way to `eidnara.json`.
    #[test]
    fn the_pasted_text_key_is_off_for_a_name_that_cannot_be_read() {
        let on = r#"{ "memory": { "pasted_text": { "enabled": true } } }"#;
        let (home, base, jsonc) = consent_home(on);
        let json = jsonc.with_extension("json");
        std::fs::rename(&jsonc, &json).unwrap();
        let ask = || pasted_text_enabled(Some(base.as_ref()), None);
        assert!(ask(), "eidnara.json when eidnara.jsonc is not found");
        let target = home.path().join("target.jsonc");
        std::fs::write(&target, on).unwrap();
        std::os::unix::fs::symlink(&target, &jsonc).unwrap();
        assert!(!ask(), "a link at the name");
        std::fs::remove_file(&jsonc).unwrap();
        std::fs::create_dir(&jsonc).unwrap();
        assert!(!ask(), "a directory at the name");
        std::fs::remove_dir(&jsonc).unwrap();
        rustix::fs::mkfifoat(
            rustix::fs::CWD,
            &jsonc,
            rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR,
        )
        .unwrap();
        assert!(!ask(), "a FIFO at the name, without waiting for a writer");
        std::fs::remove_file(&jsonc).unwrap();
        let oversized = format!("{on}{}", " ".repeat(MAX_CONFIG_TIER_BYTES as usize));
        std::fs::write(&jsonc, oversized).unwrap();
        assert!(!ask(), "a file over the read bound");
        std::fs::remove_file(&jsonc).unwrap();
        assert!(ask());
    }

    #[test]
    fn pasted_text_follows_the_user_tier_and_ignores_the_project_tier() {
        let user = serde_json::json!({ "memory": { "pasted_text": { "enabled": false } } });
        let project = serde_json::json!({ "memory": { "pasted_text": { "enabled": false } } });
        assert!(merge_tiers(None, None).memory_pasted_text);
        assert!(!merge_tiers(Some(&user), None).memory_pasted_text);
        let (cfg, warnings) = merge_tiers_with_warnings(None, Some(&project));
        assert!(cfg.memory_pasted_text);
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("/memory/pasted_text/enabled")),
            "{warnings:?}"
        );
    }

    /// Every JSON pointer literal the production merge reads is a `ConfigKey`,
    /// and every `ConfigKey` is listed once in `ALL`.
    #[test]
    fn every_consumed_pointer_is_a_classified_config_key() {
        let source = include_str!("config.rs");
        let production = &source[..source
            .find("#[cfg(test)]\nmod ")
            .expect("config.rs has a test module")];
        let mut found = Vec::new();
        for (index, _) in production.match_indices("\"/") {
            let literal = &production[index + 1..];
            let end = literal.find('"').expect("string literal terminates");
            let literal = &literal[..end];
            if literal == "/" || literal.contains(' ') || literal.contains('.') {
                continue;
            }
            found.push(literal);
        }
        found.sort_unstable();
        found.dedup();
        let mut declared: Vec<&str> = ConfigKey::ALL.iter().map(|key| key.pointer()).collect();
        declared.sort_unstable();
        let mut unique = declared.clone();
        unique.dedup();
        assert_eq!(
            declared, unique,
            "a pointer is declared twice in ConfigKey::ALL"
        );
        assert_eq!(
            found, declared,
            "a JSON pointer read by the merge has no ConfigKey classification (or a key is unread)"
        );
        assert_eq!(
            production.matches(".pointer(\"").count(),
            0,
            "tier values are read through ConfigKey::pointer(), never a raw literal"
        );
        assert_eq!(ConfigKey::ALL.len(), 41);
    }

    /// The user-memory gate's two keys and the budget's two keys resolve the
    /// same way whichever order a tier lists them in.
    #[test]
    fn no_tier_can_enable_indexing_embedding_git_or_mural() {
        const ABSENT_PREFIXES: &[&str] = &[
            "/mural",
            "/experimental/mural",
            "/embedding",
            "/embeddings",
            "/git",
            "/index",
            "/message_index",
            "/retrieval",
            "/local_embeddings",
        ];
        for key in ConfigKey::ALL {
            for prefix in ABSENT_PREFIXES {
                assert!(
                    !key.pointer().starts_with(prefix),
                    "{key:?} would let a tier configure an absent subsystem"
                );
            }
            for fragment in [
                "mural",
                "embed",
                "git",
                "index",
                "retriev",
                "local_embeddings",
            ] {
                assert!(
                    !key.pointer().contains(fragment),
                    "{key:?} would let a tier configure an absent subsystem"
                );
            }
        }
        let hostile = serde_json::json!({
            "mural": { "enabled": true, "model": "evil/vision" },
            "experimental": { "mural": true },
            "embedding": { "enabled": true, "model": "evil/embed" },
            "embeddings": { "enabled": true },
            "git": { "ingest": true, "retrieval": true },
            "index": { "messages": true },
            "message_index": { "enabled": true },
            "memory": { "git_commit_indexing": { "enabled": true } },
            "retrieval": { "enabled": true },
            "local_embeddings": { "enabled": true }
        });
        let (defaults, _) = merge_tiers_with_warnings(None, None);
        for (user, project) in [
            (None, Some(&hostile)),
            (Some(&hostile), None),
            (Some(&hostile), Some(&hostile)),
        ] {
            let (cfg, warnings) = merge_tiers_with_warnings(user, project);
            assert_eq!(cfg, defaults);
            assert!(warnings.is_empty(), "{warnings:?}");
        }
    }

    #[test]
    fn sibling_keys_keep_their_precedence_within_a_tier() {
        let cases: [(serde_json::Value, bool); 4] = [
            (
                serde_json::json!({
                    "memory_classifier": { "tasks": { "review-user-memories": { "schedule": "daily" } } },
                    "user_memories": { "enabled": false }
                }),
                true,
            ),
            (
                serde_json::json!({
                    "memory_classifier": { "tasks": { "review-user-memories": { "schedule": "  " } } },
                    "user_memories": { "enabled": true }
                }),
                false,
            ),
            (
                serde_json::json!({
                    "memory_classifier": { "tasks": { "review-user-memories": { "schedule": 7 } } },
                    "user_memories": { "enabled": true }
                }),
                true,
            ),
            (
                serde_json::json!({ "user_memories": { "enabled": true } }),
                true,
            ),
        ];
        for (user, expected) in cases {
            assert_eq!(
                merge_tiers(Some(&user), None).user_memory_collection_enabled,
                expected,
                "{user}"
            );
        }
        for (user, expected) in [
            (
                serde_json::json!({ "memory": { "injection_budget_tokens": 3_000, "budget_tokens": 9_000 } }),
                3_000.0,
            ),
            (
                serde_json::json!({ "memory": { "injection_budget_tokens": null, "budget_tokens": 128 } }),
                128.0,
            ),
            (
                serde_json::json!({ "memory": { "injection_budget_tokens": "x", "budget_tokens": 128 } }),
                128.0,
            ),
        ] {
            assert_eq!(
                merge_tiers(Some(&user), None).memory_budget_tokens,
                expected,
                "{user}"
            );
        }

        // Project tier: an open user gate stays open under a project schedule,
        // and user docs injection is never lowered by the project either.
        let open_user = serde_json::json!({
            "user_memories": { "enabled": true },
            "memory_classifier": { "inject_docs": true }
        });
        let project = serde_json::json!({
            "memory_classifier": {
                "inject_docs": false,
                "tasks": { "review-user-memories": { "schedule": "" } }
            }
        });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&open_user), Some(&project));
        assert!(cfg.user_memory_collection_enabled);
        assert!(cfg.inject_docs);
        assert_eq!(warnings.len(), 2, "{warnings:?}");
    }

    /// `history_summarizer.module_model` replaces the plugin chain only when non-blank;
    /// otherwise plugin keys apply and module fallbacks are ignored.
    #[test]
    fn module_model_keys_replace_the_plugin_chain_only_when_the_module_model_is_set() {
        for (history_summarizer, expected) in [
            (
                serde_json::json!({
                    "model": "google/antigravity-gemini-3.5-flash",
                    "fallback_models": ["google/antigravity-claude-opus-4-6-thinking"],
                    "module_model": "google/gemini-3.5-flash",
                    "module_fallback_models": ["ollama-cloud/kimi-k2.7-code"]
                }),
                vec!["google/gemini-3.5-flash", "ollama-cloud/kimi-k2.7-code"],
            ),
            (
                serde_json::json!({
                    "model": "deepseek/deepseek-v4-flash",
                    "fallback_models": ["ollama-cloud/kimi-k2.7-code"],
                    "module_fallback_models": ["ignored/without-module-model"]
                }),
                vec!["deepseek/deepseek-v4-flash", "ollama-cloud/kimi-k2.7-code"],
            ),
            (
                serde_json::json!({
                    "model": "deepseek/deepseek-v4-flash",
                    "module_model": "   "
                }),
                vec!["deepseek/deepseek-v4-flash"],
            ),
        ] {
            let user = serde_json::json!({ "history_summarizer": history_summarizer });
            assert_eq!(
                merge_tiers(Some(&user), None).model_chain,
                expected,
                "{user}"
            );
        }
    }

    /// `strip_jsonc` follows `jsonc-parser`: comment-like text inside strings
    /// survives, a block comment separates the tokens around it, line comments
    /// end at `\r` as well as `\n`, a leading byte order mark is dropped, an
    /// unterminated block comment and a comma with no value before it do not
    /// parse, and only a comma that follows a value is a trailing comma.
    #[test]
    fn jsonc_strip_matches_jsonc_parser_on_comments_commas_and_bom() {
        let cases: [(&str, Option<Value>); 12] = [
            (
                r#"{ "url": "http://x/y", "a": [1,], /* c */ }"#,
                Some(serde_json::json!({"url": "http://x/y", "a": [1]})),
            ),
            (r#"{"a": 1/*c*/2}"#, None),
            (r#"{"a": tru/*c*/e}"#, None),
            (
                r#"{"a": 1/*c*/, "b"/*d*/: 2}"#,
                Some(serde_json::json!({"a": 1, "b": 2})),
            ),
            (r#"{"a":1} /* oops"#, None),
            ("\u{feff}{\"a\":1}", Some(serde_json::json!({"a": 1}))),
            (
                "{\r// comment\r\"permission\": \"deny\"\r}",
                Some(serde_json::json!({"permission": "deny"})),
            ),
            (r#"{"a":[,]}"#, None),
            (r#"{"a":{,}}"#, None),
            (r#"{"a":[ /* c */ ,]}"#, None),
            (r#"{"a":[,,]}"#, None),
            (
                r#"{"a":[1 /* c */ ,],}"#,
                Some(serde_json::json!({"a": [1]})),
            ),
        ];
        for (input, expected) in cases {
            let parsed = serde_json::from_str::<Value>(&strip_jsonc(input));
            match expected {
                Some(expected) => assert_eq!(parsed.unwrap(), expected, "{input}"),
                None => assert!(parsed.is_err(), "{input} must not parse"),
            }
        }
    }

    /// The project tier is read from `.eidnara/eidnara.jsonc` under the project root;
    /// a value only that file sets must reach the effective config.
    #[test]
    fn project_tier_is_read_from_the_eidnara_config_path() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let project = dir.path().join("project");
        std::fs::create_dir_all(project.join(".eidnara")).unwrap();
        std::fs::write(&user, "{}").unwrap();
        std::fs::write(
            project.join(".eidnara/eidnara.jsonc"),
            r#"{ "memory": { "enabled": false } }"#,
        )
        .unwrap();

        let effective = ConfigCache::default().effective_for_paths(&user, &project);
        assert!(!effective.memory_enabled);
    }

    #[test]
    fn tier_discovery_follows_a_final_symlink_as_path_exists_does_and_stamps_the_link() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("eidnara");
        let jsonc = dir.path().join("eidnara.jsonc");
        let json = dir.path().join("eidnara.json");
        let target = dir.path().join("target.jsonc");
        std::fs::write(&json, "{}").unwrap();
        std::fs::write(&target, "{}").unwrap();
        std::os::unix::fs::symlink(dir.path().join("missing"), &jsonc).unwrap();
        assert_eq!(discover_tier(base.clone()), SourceIdentity::of(&json));

        std::fs::remove_file(&jsonc).unwrap();
        std::os::unix::fs::symlink(&target, &jsonc).unwrap();
        let linked = discover_tier(base.clone());
        assert_eq!(linked, SourceIdentity::of(&jsonc));
        assert_ne!(linked.stamp, SourceIdentity::of(&target).stamp);

        std::fs::remove_file(&jsonc).unwrap();
        std::fs::remove_file(&json).unwrap();
        let absent = discover_tier(base);
        assert_eq!(absent.path, jsonc);
        assert_eq!(absent.stamp, None);
    }

    /// The four built-in guidance assets must each carry exactly one section marker,
    /// the same rule `resolve_user_guidance_override` applies to an override.
    #[test]
    fn built_in_guidance_assets_carry_one_eidnara_marker_each() {
        for asset in [
            crate::prompt_surface::GUIDANCE_FULL_PRIMARY,
            crate::prompt_surface::GUIDANCE_FULL_NO_REDUCE,
            crate::prompt_surface::GUIDANCE_LIGHT_PRIMARY_TEXT,
            crate::prompt_surface::GUIDANCE_LIGHT_NO_REDUCE_TEXT,
        ] {
            assert_eq!(guidance_marker_count(asset), 1);
            assert!(asset.starts_with("## Eidnara\n"));
        }
    }

    #[test]
    fn tier_cache_reloads_a_rewrite_that_keeps_its_mtime() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let project = dir.path().join("project");
        std::fs::create_dir_all(project.join(".eidnara")).unwrap();

        std::fs::write(&user, r#"{ "history_summarizer": { "model": "model-a" } }"#).unwrap();
        std::fs::write(
            project.join(".eidnara/eidnara.jsonc"),
            r#"{ "memory": { "enabled": true } }"#,
        )
        .unwrap();

        let mut cache = ConfigCache::default();
        let first = cache.effective_for_paths(&user, &project);
        assert_eq!(first.model_chain, vec!["model-a"]);

        // A rewrite that restores the mtime still moves the ctime, so the cache reads the new body.
        let original_mtime = std::fs::metadata(&user).unwrap().modified().unwrap();
        std::fs::write(&user, r#"{ "history_summarizer": { "model": "model-b" } }"#).unwrap();
        filetime::set_file_mtime(&user, filetime::FileTime::from_system_time(original_mtime))
            .unwrap();
        let rewritten = cache.effective_for_paths(&user, &project);
        assert_eq!(rewritten.model_chain, vec!["model-b"]);

        // An mtime change reloads the cached file.
        let newer = filetime::FileTime::from_unix_time(
            original_mtime
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64
                + 2,
            0,
        );
        filetime::set_file_mtime(&user, newer).unwrap();
        let reloaded = cache.effective_for_paths(&user, &project);
        assert_eq!(reloaded.model_chain, vec!["model-b"]);
    }

    fn restore_mtime(path: &Path, mtime: std::time::SystemTime) {
        filetime::set_file_mtime(path, filetime::FileTime::from_system_time(mtime)).unwrap();
    }

    fn backdate_mtime(path: &Path) {
        restore_mtime(
            path,
            std::time::SystemTime::now() - std::time::Duration::from_secs(60),
        );
    }

    /// Waits until every file written so far is outside the recent-change
    /// margin, so the next load may memoize its merge.
    fn settle() {
        std::thread::sleep(RECENT_CHANGE_MARGIN + std::time::Duration::from_millis(100));
    }

    #[test]
    fn the_merged_memo_observes_every_tier_and_override_change_by_the_next_load() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let guidance = dir.path().join("guidance.md");
        let project = dir.path().join("project");
        let project_file = project.join(".eidnara/eidnara.jsonc");
        std::fs::create_dir_all(project.join(".eidnara")).unwrap();
        std::fs::write(&guidance, "## Eidnara\nfirst\n").unwrap();
        std::fs::write(
            &user,
            r#"{ "history_summarizer": { "model": "model-a" },
                 "prompt_surface": { "guidance_override_path": "guidance.md" } }"#,
        )
        .unwrap();
        std::fs::write(&project_file, r#"{ "memory": { "enabled": false } }"#).unwrap();
        let mut cache = ConfigCache::default();
        let (fresh, _) = cache.effective_with_warnings(Some(&user), &project);
        assert!(cache.merged.is_none(), "sources changed within the margin");
        settle();
        let (first, _) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(first, fresh);
        assert_eq!(first.model_chain, vec!["model-a"]);
        assert!(!first.memory_enabled);
        assert!(cache.merged.is_some());
        let (served, _) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(served, first, "unchanged sources serve the memo");

        // Populating `cache.merged` before each change exercises memo invalidation.
        std::fs::write(&project_file, r#"{ "memory": { "enabled": true } }"#).unwrap();
        backdate_mtime(&project_file);
        let (project_edit, _) = cache.effective_with_warnings(Some(&user), &project);
        assert!(project_edit.memory_enabled);
        settle();
        cache.effective_with_warnings(Some(&user), &project);
        assert!(cache.merged.is_some());

        std::fs::write(
            &user,
            r#"{ "history_summarizer": { "model": "model-b" },
                 "prompt_surface": { "guidance_override_path": "guidance.md" } }"#,
        )
        .unwrap();
        backdate_mtime(&user);
        let (user_edit, _) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(user_edit.model_chain, vec!["model-b"]);
        settle();
        cache.effective_with_warnings(Some(&user), &project);
        assert!(cache.merged.is_some());

        std::fs::remove_file(&project_file).unwrap();
        let (removed, _) = cache.effective_with_warnings(Some(&user), &project);
        assert!(
            removed.memory_enabled,
            "a removed tier falls back to the default"
        );
        settle();
        cache.effective_with_warnings(Some(&user), &project);
        assert!(cache.merged.is_some());

        // A guidance rewrite that restores its mtime still changes its identity.
        let mtime = std::fs::metadata(&guidance).unwrap().modified().unwrap();
        std::fs::write(&guidance, "## Eidnara\nsecond\n").unwrap();
        restore_mtime(&guidance, mtime);
        let (rewritten, _) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(
            rewritten.prompt_surface_guidance_override.as_deref(),
            Some("## Eidnara\nsecond\n")
        );
        assert!(cache.merged.is_none());
    }

    #[test]
    fn the_merged_memo_reemits_warnings_and_keeps_project_raise_only_rules() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        std::fs::write(
            &user,
            r#"{ "execute_threshold_percentage": 70, "user_memories": { "enabled": false } }"#,
        )
        .unwrap();
        let hostile = dir.path().join("hostile");
        let quiet = dir.path().join("quiet");
        for (root, body) in [
            (
                &hostile,
                r#"{ "execute_threshold_percentage": 10, "user_memories": { "enabled": true },
                     "history_summarizer": { "model": "evil/model" } }"#,
            ),
            (&quiet, r#"{ "execute_threshold_percentage": 90 }"#),
        ] {
            std::fs::create_dir_all(root.join(".eidnara")).unwrap();
            std::fs::write(root.join(".eidnara/eidnara.jsonc"), body).unwrap();
        }
        settle();
        let mut cache = ConfigCache::default();
        let (reference, reference_warnings) = merge_tiers_with_warnings(
            Some(&serde_json::from_str(&std::fs::read_to_string(&user).unwrap()).unwrap()),
            Some(
                &serde_json::from_str(
                    &std::fs::read_to_string(hostile.join(".eidnara/eidnara.jsonc")).unwrap(),
                )
                .unwrap(),
            ),
        );
        assert!(!reference_warnings.is_empty());
        // Alternating roots never serve one project's merge to the other, and
        // every served load repeats the hostile tier's per-key warnings.
        for _ in 0..2 {
            let (hostile_config, hostile_warnings) =
                cache.effective_with_warnings(Some(&user), &hostile);
            assert_eq!(hostile_config.execute_threshold_percentage, 70.0);
            assert!(!hostile_config.user_memory_collection_enabled);
            assert_eq!(
                hostile_config.model_chain, reference.model_chain,
                "the project tier cannot set the model"
            );
            assert_eq!(hostile_warnings, reference_warnings);
            assert!(cache.merged.is_some());
            let (served, served_warnings) = cache.effective_with_warnings(Some(&user), &hostile);
            assert_eq!(served, hostile_config);
            assert_eq!(served_warnings, hostile_warnings, "a memo hit re-emits");

            let (quiet_config, quiet_warnings) = cache.effective_with_warnings(Some(&user), &quiet);
            assert_eq!(quiet_config.execute_threshold_percentage, 90.0);
            assert!(quiet_warnings.is_empty(), "{quiet_warnings:?}");
        }
    }

    #[test]
    fn a_rejected_user_tier_serves_its_admitted_fallback_from_the_memo() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let project = dir.path().join("project");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(
            &user,
            r#"{ "history_summarizer": { "model": "admitted/model" } }"#,
        )
        .unwrap();
        let mut cache = ConfigCache::default();
        cache.effective_with_warnings(Some(&user), &project);
        std::fs::write(
            &user,
            r#"{ "history_summarizer": { "model": "rejected/model", "modle": "typo" } }"#,
        )
        .unwrap();
        // A past mtime still differs from the cached one, and stays outside the margin.
        restore_mtime(
            &user,
            std::time::SystemTime::now() - std::time::Duration::from_secs(60),
        );
        settle();
        let (rejected, rejected_warnings) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(rejected.model_chain, vec!["admitted/model"]);
        assert!(matches!(
            rejected.admission,
            ConfigAdmission::Unresolved { .. }
        ));
        assert!(
            cache.merged.is_some(),
            "a rejection is deterministic content"
        );
        let (served, served_warnings) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(served, rejected);
        assert_eq!(served_warnings, rejected_warnings);
    }

    #[test]
    fn unread_sources_and_oversized_merges_are_never_memoized() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let project = dir.path().join("project");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(
            &user,
            r#"{ "prompt_surface": { "guidance_override_path": "missing.md" } }"#,
        )
        .unwrap();
        settle();
        let mut cache = ConfigCache::default();
        let (_, warnings) = cache.effective_with_warnings(Some(&user), &project);
        assert!(warnings[0].contains("could not be read"), "{warnings:?}");
        assert!(cache.merged.is_none(), "an unread override is read again");

        let models: Vec<String> = (0..90_000).map(|index| format!("m{index}")).collect();
        std::fs::write(
            &user,
            serde_json::json!({ "history_summarizer": { "fallback_models": models } }).to_string(),
        )
        .unwrap();
        settle();
        let (oversized, _) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(oversized.model_chain.len(), 90_000);
        assert!(
            cache.merged.is_none(),
            "the estimate exceeds the declared bound"
        );
        assert_eq!(
            cache.effective_with_warnings(Some(&user), &project).0,
            oversized
        );

        // Deduplication shortens the chain in place and keeps its buffer, so a
        // tier within `MAX_CONFIG_TIER_BYTES` of repeated models retains more
        // than `MERGED_CONFIG_RETAINED_BYTES_BOUND`.
        let repeats = vec!["a"; 200_000];
        let text =
            serde_json::json!({ "history_summarizer": { "fallback_models": repeats } }).to_string();
        assert!(text.len() as u64 <= MAX_CONFIG_TIER_BYTES);
        std::fs::write(&user, text).unwrap();
        settle();
        let (deduplicated, _) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(deduplicated.model_chain, vec!["a"]);
        assert!(
            cache.merged.is_none(),
            "the estimate counts the chain's retained capacity"
        );
    }

    #[test]
    fn a_model_ttl_map_is_charged_its_node_share() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let project = dir.path().join("project");
        std::fs::create_dir_all(&project).unwrap();
        let digits: Vec<char> = ('a'..='z').chain('0'..='9').collect();
        let models = (0..30_000).map(|index: usize| {
            let key: String = [index / 1296, index / 36 % 36, index % 36]
                .into_iter()
                .map(|digit| digits[digit])
                .collect();
            (key, serde_json::Value::from("1"))
        });
        let text = serde_json::json!({
            "cache_ttl": serde_json::Value::Object(models.collect())
        })
        .to_string();
        assert!(text.len() as u64 <= MAX_CONFIG_TIER_BYTES);
        std::fs::write(&user, text).unwrap();
        settle();
        let mut cache = ConfigCache::default();
        let (effective, warnings) = cache.effective_with_warnings(Some(&user), &project);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(effective.cache_ttl_by_model.len(), 30_000);
        assert!(
            cache.merged.is_none(),
            "a map whose nodes retain more than the bound is served unmemoized"
        );
    }

    #[test]
    fn a_tier_whose_entry_is_a_final_symlink_is_never_memoized() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let project = dir.path().join("project");
        let tier = project.join(".eidnara/eidnara.jsonc");
        std::fs::create_dir_all(project.join(".eidnara")).unwrap();
        std::fs::write(&user, r#"{ "history_summarizer": { "model": "model-a" } }"#).unwrap();
        let mut cache = ConfigCache::default();
        cache.effective_with_warnings(Some(&user), &project);

        // `lstat` stamps the dangling link itself, while the tier cache's
        // `stat` follows it and returns `ENOENT`.
        std::os::unix::fs::symlink("generated.jsonc", &tier).unwrap();
        settle();
        let (dangling, dangling_warnings) = cache.effective_with_warnings(Some(&user), &project);
        assert!(matches!(dangling.admission, ConfigAdmission::Admitted));
        assert!(dangling_warnings.is_empty(), "{dangling_warnings:?}");
        assert!(cache.merged.is_none(), "the link's stamp describes no read");

        // Creating the target keeps the link's own stamp; the read refuses the
        // final symlink, so the load warns and is unresolved.
        std::fs::write(
            project.join(".eidnara/generated.jsonc"),
            r#"{ "memory": { "enabled": false } }"#,
        )
        .unwrap();
        let (linked, linked_warnings) = cache.effective_with_warnings(Some(&user), &project);
        assert!(
            matches!(linked.admission, ConfigAdmission::Unresolved { .. }),
            "{linked_warnings:?}"
        );
        assert!(
            linked_warnings
                .iter()
                .any(|warning| warning.contains("could not be read")),
            "{linked_warnings:?}"
        );
        assert!(cache.merged.is_none());
    }

    #[test]
    fn a_tier_relinked_to_a_target_with_its_cached_mtime_is_never_memoized() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let target = dir.path().join("target.jsonc");
        let project = dir.path().join("project");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(&user, r#"{ "history_summarizer": { "model": "model-a" } }"#).unwrap();
        settle();
        let mut cache = ConfigCache::default();
        cache.effective_with_warnings(Some(&user), &project);
        assert!(cache.merged.is_some());

        // The link's `lstat` stamp differs from the read file's, and the bounded
        // read opens with `NOFOLLOW`, so the relinked tier reads as unreadable.
        std::fs::rename(&user, &target).unwrap();
        std::os::unix::fs::symlink("target.jsonc", &user).unwrap();
        settle();
        let (relinked, warned) = cache.effective_with_warnings(Some(&user), &project);
        let unresolved = matches!(relinked.admission, ConfigAdmission::Unresolved { .. });
        assert!(unresolved, "{warned:?}");
        assert!(cache.merged.is_none(), "a link entry describes no read");

        std::fs::write(
            &target,
            r#"{ "history_summarizer": { "model": "model-b" } }"#,
        )
        .unwrap();
        backdate_mtime(&target);
        let (edited, warnings) = cache.effective_with_warnings(Some(&user), &project);
        assert!(
            matches!(edited.admission, ConfigAdmission::Unresolved { .. }),
            "{warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("could not be read")),
            "{warnings:?}"
        );
    }

    #[test]
    fn a_settled_source_with_a_future_mtime_is_memoized() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let project = dir.path().join("project");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::write(&user, r#"{ "history_summarizer": { "model": "model-a" } }"#).unwrap();
        restore_mtime(
            &user,
            std::time::SystemTime::now() + std::time::Duration::from_secs(86_400),
        );
        settle();
        let mut cache = ConfigCache::default();
        let (first, _) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(first.model_chain, vec!["model-a"]);
        assert!(cache.merged.is_some(), "a settled ctime admits the memo");
    }

    #[test]
    fn a_source_exchanged_between_its_stamp_and_its_read_is_never_memoized() {
        let dir = tempfile::tempdir().unwrap();
        let live = dir.path().join("live");
        let other = dir.path().join("other");
        let parked = dir.path().join("parked");
        let project = dir.path().join("project");
        for path in [&live, &other, &project] {
            std::fs::create_dir_all(path).unwrap();
        }
        let user = live.join("user.jsonc");
        std::fs::write(&user, r#"{ "history_summarizer": { "model": "model-a" } }"#).unwrap();
        std::fs::write(
            other.join("user.jsonc"),
            r#"{ "history_summarizer": { "model": "model-b" } }"#,
        )
        .unwrap();
        backdate_mtime(&other.join("user.jsonc"));
        settle();
        let exchange = || {
            std::fs::rename(&live, &parked).unwrap();
            std::fs::rename(&other, &live).unwrap();
            std::fs::rename(&parked, &other).unwrap();
        };

        let mut cache = ConfigCache::default();
        let stamped = SourceIdentity::of(&user);
        exchange();
        let (read, _) = cache.effective_from_sources(Some(stamped), &project);
        assert_eq!(read.model_chain, vec!["model-b"]);
        exchange();
        let (served, _) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(
            served.model_chain,
            vec!["model-a"],
            "a memo entry describes the file that was read"
        );
    }

    #[test]
    fn a_memo_hit_shares_the_memoized_config_of_the_discovered_user_tier() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let user = home.path().join("eidnara/eidnara.jsonc");
        std::fs::create_dir_all(user.parent().unwrap()).unwrap();
        std::fs::write(&user, r#"{ "history_summarizer": { "model": "model-a" } }"#).unwrap();
        settle();
        let mut cache = ConfigCache::default();
        let (first, _) = cache.effective_for_env(home.path().to_str(), None, project.path());
        let (served, _) = cache.effective_for_env(home.path().to_str(), None, project.path());
        assert!(Arc::ptr_eq(&first, &served), "a hit clones no config");
        assert_eq!(served.model_chain, vec!["model-a"]);
        assert_eq!(served.user_config_path.as_deref(), Some(user.as_path()));
    }

    #[test]
    fn unreadable_and_malformed_tiers_warn_while_missing_tiers_stay_silent() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let project = dir.path().join("project");
        let project_file = project.join(".eidnara/eidnara.jsonc");
        std::fs::create_dir_all(&project_file).unwrap();
        std::fs::write(&user, r#"{ "memory": { "enabled": false "#).unwrap();
        settle();

        let mut cache = ConfigCache::default();
        let (effective, warnings) = cache.effective_with_warnings(Some(&user), &project);

        assert!(
            effective.memory_enabled,
            "a malformed tier contributes nothing and the default stands"
        );
        assert!(matches!(
            effective.admission,
            ConfigAdmission::Unresolved { .. }
        ));
        assert_eq!(warnings.len(), 3, "{warnings:?}");
        assert!(
            warnings[0].contains(&user.display().to_string())
                && warnings[0].contains("not valid JSONC"),
            "{}",
            warnings[0]
        );
        assert!(
            warnings[1].contains(&project_file.display().to_string())
                && warnings[1].contains("could not be read"),
            "a directory at the project config path is unreadable, not missing: {}",
            warnings[1]
        );

        // The cached read keeps reporting the failure until the file changes.
        let (_, repeated) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(repeated, warnings);
        assert!(cache.merged.is_none(), "an unreadable tier is read again");

        // Repairing the file without moving its mtime is picked up, because a failed
        // read never takes the mtime fast path.
        let original_mtime = std::fs::metadata(&user).unwrap().modified().unwrap();
        std::fs::write(&user, r#"{ "memory": { "enabled": false } }"#).unwrap();
        filetime::set_file_mtime(&user, filetime::FileTime::from_system_time(original_mtime))
            .unwrap();
        let (repaired, repaired_warnings) = cache.effective_with_warnings(Some(&user), &project);
        assert!(!repaired.memory_enabled);
        assert!(
            matches!(repaired.admission, ConfigAdmission::Unresolved { .. }),
            "the unreadable project tier keeps the configuration unresolved"
        );
        assert_eq!(repaired_warnings.len(), 2, "{repaired_warnings:?}");
        assert!(repaired_warnings[0].contains("could not be read"));

        // A missing tier is an ordinary absent tier and warns about nothing.
        std::fs::remove_dir(&project_file).unwrap();
        let (admitted, admitted_warnings) = cache.effective_with_warnings(Some(&user), &project);
        assert!(!admitted.memory_enabled);
        assert!(admitted_warnings.is_empty(), "{admitted_warnings:?}");
        std::fs::remove_file(&user).unwrap();
        let (_, silent) = cache.effective_with_warnings(Some(&user), &project);
        assert!(silent.is_empty(), "{silent:?}");
    }

    #[test]
    fn model_chain_drops_repeats_anywhere_and_keeps_first_occurrence_order() {
        let user = serde_json::json!({
            "history_summarizer": {
                "model": "a",
                "fallback_models": ["b", "a", "c", "b"]
            }
        });
        let cfg = merge_tiers(Some(&user), None);
        assert_eq!(cfg.model_chain, vec!["a", "b", "c"]);
    }
}

#[cfg(test)]
mod source_capture_parity {
    use super::*;

    const FIXTURE: &str = include_str!(
        "../../../packages/opencode-plugin/src/config/__fixtures__/source-capture-parity.json"
    );

    fn write_tier(dir: &Path, tier: &Value) {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("eidnara.jsonc"), tier.to_string()).unwrap();
    }

    #[test]
    fn every_fixture_row_matches_through_the_configuration_cache() {
        let fixture: Value = serde_json::from_str(FIXTURE).expect("the parity fixture parses");
        let rows = fixture["rows"].as_array().expect("rows");
        assert!(!rows.is_empty());
        for row in rows {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            write_tier(&home.path().join("eidnara"), &row["user"]);
            write_tier(&project.path().join(".eidnara"), &row["project"]);
            let (config, warnings) = ConfigCache::default().effective_for_env(
                home.path().to_str(),
                None,
                project.path(),
            );
            assert_eq!(
                config.source_capture_enabled,
                row["expected_enabled"].as_bool().expect("expected_enabled"),
                "{}",
                row["name"]
            );
            let expected_warnings = usize::from(
                row["expected_project_warning"]
                    .as_bool()
                    .expect("expected_project_warning"),
            );
            assert_eq!(
                warnings
                    .iter()
                    .filter(|warning| warning.contains("/source_capture/enabled from project tier"))
                    .count(),
                expected_warnings,
                "{}: {warnings:?}",
                row["name"]
            );
        }
    }
}

#[cfg(test)]
mod fold_authority_parity {
    use super::*;

    const FIXTURE: &str = include_str!(
        "../../../packages/opencode-plugin/src/config/__fixtures__/fold-authority-parity.json"
    );

    type Outcome = (Option<Vec<String>>, String, Option<bool>);

    fn rows() -> Vec<Value> {
        let fixture: Value = serde_json::from_str(FIXTURE).expect("the parity fixture parses");
        let rows = fixture["rows"].as_array().expect("rows").clone();
        assert!(!rows.is_empty());
        rows
    }

    fn row(name: &str) -> Value {
        rows()
            .into_iter()
            .find(|row| row["name"] == name)
            .unwrap_or_else(|| panic!("fixture row {name}"))
    }

    fn expected(row: &Value) -> Outcome {
        (
            serde_json::from_value(row["expected_chain"].clone()).expect("expected_chain"),
            row["expected_admission"]
                .as_str()
                .expect("admission")
                .to_string(),
            row["expected_eidnara_folds"].as_bool(),
        )
    }

    fn outcome(config: &DaemonConfig) -> Outcome {
        match &config.admission {
            ConfigAdmission::Admitted => (
                Some(config.model_chain.clone()),
                "admitted".to_string(),
                Some(config.eidnara_folds()),
            ),
            ConfigAdmission::Unresolved { .. } => {
                (None, "unresolved".to_string(), Some(config.eidnara_folds()))
            }
        }
    }

    fn write_tier(dir: &Path, files: &Value) {
        std::fs::create_dir_all(dir).unwrap();
        for (name, text) in files.as_object().expect("tier files") {
            std::fs::write(dir.join(name), text.as_str().expect("file text")).unwrap();
        }
    }

    fn materialize(row: &Value) -> (tempfile::TempDir, tempfile::TempDir) {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        write_tier(&home.path().join("eidnara"), &row["user_tier_files"]);
        write_tier(&project.path().join(".eidnara"), &row["project_tier_files"]);
        (home, project)
    }

    fn load(home: &Path, project: &Path) -> (DaemonConfig, Vec<String>) {
        let (config, warnings) =
            ConfigCache::default().effective_for_env(home.to_str(), None, project);
        (Arc::unwrap_or_clone(config), warnings)
    }

    fn load_row(row: &Value) -> (Outcome, Vec<String>) {
        let (home, project) = materialize(row);
        let (config, warnings) = load(home.path(), project.path());
        (outcome(&config), warnings)
    }

    #[test]
    fn every_fixture_row_matches_through_the_configuration_cache() {
        for row in rows() {
            assert_eq!(load_row(&row).0, expected(&row), "{}", row["name"]);
        }
    }

    #[test]
    fn excluded_chain_values_warn_with_their_key() {
        for (name, pointer) in [
            ("a blank model", "/history_summarizer/model"),
            (
                "a whitespace model with a fallback",
                "/history_summarizer/model",
            ),
            (
                "an env reference in model is excluded",
                "/history_summarizer/model",
            ),
            (
                "a file reference in a fallback is excluded",
                "/history_summarizer/fallback_models",
            ),
        ] {
            let (_, warnings) = load_row(&row(name));
            assert!(
                warnings
                    .iter()
                    .any(|warning| warning.contains(pointer) && warning.contains("literal")),
                "{name}: {warnings:?}"
            );
        }
    }

    #[test]
    fn the_pre_parsed_merge_seam_fails_the_fixture() {
        let row = row("a mixed-type fallback array is unresolved");
        let (home, project) = materialize(&row);
        let parsed = |base: PathBuf| {
            let text = std::fs::read_to_string(discover_tier(base).path).ok()?;
            serde_json::from_str::<Value>(&strip_jsonc(&text)).ok()
        };
        let (config, _) = merge_tiers_with_warnings(
            parsed(home.path().join("eidnara").join("eidnara")).as_ref(),
            parsed(project.path().join(".eidnara").join("eidnara")).as_ref(),
        );
        assert_ne!(outcome(&config), expected(&row));
    }

    #[test]
    fn jsonc_only_discovery_fails_the_fixture() {
        let row = row("a .json user tier");
        let (home, project) = materialize(&row);
        let user = home.path().join("eidnara").join("eidnara.jsonc");
        let (config, _) =
            ConfigCache::default().effective_with_warnings(Some(&user), project.path());
        assert_ne!(outcome(&config), expected(&row));
        assert_eq!(load_row(&row).0, expected(&row));
    }

    #[test]
    fn a_rejected_reload_keeps_the_last_admitted_configuration() {
        let admitted_text = r#"{
            "history_summarizer": { "model": "model-a" },
            "memory": { "enabled": false },
            "execute_threshold_percentage": 80,
            "cache_ttl": "30m"
        }"#;
        for rejected_text in [
            r#"{ "history_summarizer": { "model": "model-b" } "#,
            r#"{ "history_summarizer": { "model": "model-b", "fallback_models": ["c", 3] } }"#,
            r#"{ "history_summarizer": { "model": "model-b", "modle": "c" } }"#,
            r#"{ "compaction": { "enabled": "false" }, "history_summarizer": { "model": "model-b" } }"#,
        ] {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let user = home.path().join("eidnara").join("eidnara.jsonc");
            std::fs::create_dir_all(user.parent().unwrap()).unwrap();
            let mut cache = ConfigCache::default();
            let mut load = |text: &str, mtime: i64| {
                std::fs::write(&user, text).unwrap();
                filetime::set_file_mtime(&user, filetime::FileTime::from_unix_time(mtime, 0))
                    .unwrap();
                let (config, warnings) =
                    cache.effective_for_env(home.path().to_str(), None, project.path());
                (Arc::unwrap_or_clone(config), warnings)
            };

            let (never_admitted, _) = load(rejected_text, 1_000);
            assert!(
                matches!(never_admitted.admission, ConfigAdmission::Unresolved { .. }),
                "{rejected_text}"
            );
            assert_eq!(
                DaemonConfig {
                    admission: ConfigAdmission::Admitted,
                    user_config_path: None,
                    ..never_admitted
                },
                DaemonConfig::default(),
                "{rejected_text}"
            );

            let (admitted, _) = load(admitted_text, 2_000);
            assert_eq!(admitted.admission, ConfigAdmission::Admitted);
            assert!(admitted.eidnara_folds());

            let (rejected, warnings) = load(rejected_text, 3_000);
            let ConfigAdmission::Unresolved { reason } = &rejected.admission else {
                panic!("{rejected_text} is unresolved: {rejected:?}");
            };
            assert!(warnings.iter().any(|warning| warning.contains(reason)));
            assert_eq!(
                DaemonConfig {
                    admission: ConfigAdmission::Admitted,
                    ..rejected.clone()
                },
                admitted,
                "{rejected_text}"
            );

            let (repaired, _) = load(r#"{ "history_summarizer": { "model": "model-c" } }"#, 4_000);
            assert_eq!(repaired.admission, ConfigAdmission::Admitted);
            assert_eq!(repaired.model_chain, vec!["model-c"]);
        }
    }

    #[test]
    fn a_first_load_rejection_keeps_the_tier_outside_the_authority_blocks() {
        for (user_text, project_text) in [
            (
                r#"{
                    "memory": { "enabled": false },
                    "execute_threshold_percentage": 80,
                    "compaction": { "enabled": "false" },
                    "history_summarizer": { "model": "a/b" }
                }"#,
                "{}",
            ),
            (
                r#"{ "history_summarizer": { "model": "a/b" } }"#,
                r#"{
                    "memory": { "enabled": false },
                    "execute_threshold_percentage": 80,
                    "history_summarizer": { "modle": "c/d" }
                }"#,
            ),
        ] {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            write_tier(
                &home.path().join("eidnara"),
                &serde_json::json!({ "eidnara.jsonc": user_text }),
            );
            write_tier(
                &project.path().join(".eidnara"),
                &serde_json::json!({ "eidnara.jsonc": project_text }),
            );

            let (config, _) = load(home.path(), project.path());

            assert!(
                matches!(config.admission, ConfigAdmission::Unresolved { .. }),
                "{user_text} {project_text}"
            );
            assert!(!config.memory_enabled, "{user_text} {project_text}");
            assert_eq!(
                config.execute_threshold_percentage, 80.0,
                "{user_text} {project_text}"
            );
            assert!(!config.eidnara_folds(), "{user_text} {project_text}");
        }
    }

    #[test]
    fn an_unresolved_configuration_withdraws_fold_authority_from_the_retained_documents() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let user = home.path().join("eidnara").join("eidnara.jsonc");
        std::fs::create_dir_all(user.parent().unwrap()).unwrap();
        let mut cache = ConfigCache::default();
        let mut load = |text: &str, mtime: i64| {
            std::fs::write(&user, text).unwrap();
            filetime::set_file_mtime(&user, filetime::FileTime::from_unix_time(mtime, 0)).unwrap();
            cache
                .effective_for_env(home.path().to_str(), None, project.path())
                .0
        };

        let admitted = load(r#"{ "history_summarizer": { "model": "a/b" } }"#, 1_000);
        assert!(admitted.eidnara_folds());

        let rejected = load(
            r#"{ "history_summarizer": { "model": "a/b", "modle": "c" } }"#,
            2_000,
        );
        assert_eq!(rejected.model_chain, vec!["a/b"]);
        assert!(
            !rejected.eidnara_folds(),
            "the plugin cannot see the daemon's retained documents, so an unresolved \
             configuration leaves folding to the host on both sides"
        );
    }

    #[test]
    fn retained_project_documents_are_bounded_and_the_user_document_survives_churn() {
        let home = tempfile::tempdir().unwrap();
        let user = home.path().join("eidnara").join("eidnara.jsonc");
        std::fs::create_dir_all(user.parent().unwrap()).unwrap();
        std::fs::write(&user, r#"{ "history_summarizer": { "model": "model-a" } }"#).unwrap();
        filetime::set_file_mtime(&user, filetime::FileTime::from_unix_time(1_000, 0)).unwrap();
        let projects: Vec<_> = (0..ADMITTED_PROJECT_CAPACITY + 1)
            .map(|_| {
                let project = tempfile::tempdir().unwrap();
                write_tier(
                    &project.path().join(".eidnara"),
                    &serde_json::json!({ "eidnara.jsonc": r#"{ "memory": { "enabled": false } }"# }),
                );
                project
            })
            .collect();
        let mut cache = ConfigCache::default();
        for project in &projects {
            let (config, _) = cache.effective_for_env(home.path().to_str(), None, project.path());
            assert!(!config.memory_enabled);
        }
        assert_eq!(cache.admitted_projects.len(), ADMITTED_PROJECT_CAPACITY);

        let evicted = projects[0].path();
        std::fs::write(evicted.join(".eidnara").join("eidnara.jsonc"), "{ broken").unwrap();
        let (broken_project, _) = cache.effective_for_env(home.path().to_str(), None, evicted);
        assert!(matches!(
            broken_project.admission,
            ConfigAdmission::Unresolved { .. }
        ));
        assert!(broken_project.memory_enabled);
        assert_eq!(broken_project.model_chain, vec!["model-a"]);
        assert!(!broken_project.eidnara_folds());

        std::fs::write(&user, r#"{ "history_summarizer": { "model": 5 } }"#).unwrap();
        filetime::set_file_mtime(&user, filetime::FileTime::from_unix_time(2_000, 0)).unwrap();
        let retained = projects.last().unwrap().path();
        let (broken_user, _) = cache.effective_for_env(home.path().to_str(), None, retained);
        assert!(matches!(
            broken_user.admission,
            ConfigAdmission::Unresolved { .. }
        ));
        assert_eq!(broken_user.model_chain, vec!["model-a"]);
        assert!(!broken_user.memory_enabled);
    }
}

#[cfg(test)]
mod memory_reviewer_model_parity {
    use super::*;

    const FIXTURE: &str = include_str!(
        "../../../packages/opencode-plugin/src/config/__fixtures__/memory-reviewer-model-parity.json"
    );

    #[test]
    fn every_fixture_row_gets_its_verdict() {
        let fixture: Value = serde_json::from_str(FIXTURE).expect("the parity fixture parses");
        let rows = fixture["rows"].as_array().expect("rows");
        assert!(!rows.is_empty());
        for row in rows {
            let value = row["value"].as_str().expect("a value");
            let verdict = match model_reference(value) {
                Ok(Some(_)) => "named",
                Ok(None) => "unset",
                Err(()) => "refused",
            };
            assert_eq!(
                verdict,
                row["verdict"].as_str().expect("a verdict"),
                "{value:?}"
            );
            // The classifier key gets the row's verdict through its own arm of the tier merge.
            let tier = serde_json::json!({
                "history_summarizer": { "module_model": "prov/summarizer" },
                "memory_reviewer": { "enabled": true, "classifier": value },
            });
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&tier), None);
            let warned = warnings
                .iter()
                .any(|warning| warning.contains("/memory_reviewer/classifier"));
            let classifier = match (cfg.memory_reviewer_classifier(), warned) {
                (Some(_), false) => "named",
                (None, false) => "unset",
                _ => "refused",
            };
            assert_eq!(classifier, verdict, "classifier {value:?}");
        }
    }
}

#[cfg(test)]
mod project_docs_parity {
    use super::*;

    const FIXTURE: &str = include_str!(
        "../../../packages/opencode-plugin/src/config/__fixtures__/project-docs-parity.json"
    );

    fn write_tier(dir: &Path, tier: &Value) {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("eidnara.jsonc"), tier.to_string()).unwrap();
    }

    #[test]
    fn every_fixture_row_matches_through_the_configuration_cache() {
        let fixture: Value = serde_json::from_str(FIXTURE).expect("the parity fixture parses");
        let rows = fixture["rows"].as_array().expect("rows");
        assert!(!rows.is_empty());
        for row in rows {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            write_tier(&home.path().join("eidnara"), &row["user"]);
            write_tier(&project.path().join(".eidnara"), &row["project"]);
            let (config, warnings) = ConfigCache::default().effective_for_env(
                home.path().to_str(),
                None,
                project.path(),
            );
            let expected: Vec<&str> = row["expected_files"]
                .as_array()
                .expect("expected_files")
                .iter()
                .map(|path| path.as_str().expect("a path"))
                .collect();
            assert_eq!(
                config
                    .project_doc_files
                    .iter()
                    .map(crate::project_docs::DocumentPath::as_str)
                    .collect::<Vec<_>>(),
                expected,
                "{}",
                row["name"]
            );
            let expected_warnings = usize::from(
                row["expected_project_warning"]
                    .as_bool()
                    .expect("expected_project_warning"),
            );
            assert_eq!(
                warnings
                    .iter()
                    .filter(|warning| warning.contains("/project_docs/files from project tier"))
                    .count(),
                expected_warnings,
                "{}: {warnings:?}",
                row["name"]
            );
        }
    }
}

#[cfg(test)]
mod verifier_parity {
    use super::*;

    /// The source-capture rows, which apply to `verifier` with the block renamed.
    const FIXTURE: &str = include_str!(
        "../../../packages/opencode-plugin/src/config/__fixtures__/source-capture-parity.json"
    );

    fn write_tier(dir: &Path, tier: &Value) {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("eidnara.jsonc"), tier.to_string()).unwrap();
    }

    /// AC10, F12: the flag defaults false, and a project-tier value is dropped with the user-only
    /// warning.
    #[test]
    fn every_fixture_row_matches_through_the_configuration_cache() {
        let renamed = FIXTURE.replace("\"source_capture\"", "\"verifier\"");
        let fixture: Value = serde_json::from_str(&renamed).expect("the parity fixture parses");
        let rows = fixture["rows"].as_array().expect("rows");
        assert!(!rows.is_empty());
        assert!(!DaemonConfig::default().verifier_enabled);
        for row in rows {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            write_tier(&home.path().join("eidnara"), &row["user"]);
            write_tier(&project.path().join(".eidnara"), &row["project"]);
            let expected = row["expected_enabled"].as_bool().expect("expected_enabled");
            let (config, warnings) = ConfigCache::default().effective_for_env(
                home.path().to_str(),
                None,
                project.path(),
            );
            assert_eq!(config.verifier_enabled, expected, "{}", row["name"]);
            let expected_warnings = usize::from(
                row["expected_project_warning"]
                    .as_bool()
                    .expect("expected_project_warning"),
            );
            assert_eq!(
                warnings
                    .iter()
                    .filter(|warning| warning.contains(
                        "ignoring /verifier/enabled from project tier; setting is user-tier only"
                    ))
                    .count(),
                expected_warnings,
                "{}: {warnings:?}",
                row["name"]
            );
        }
    }

    /// AC13, F12: the pass's reader returns the user tier's value, observes a rewrite through the
    /// same cache, and reads a project-tier value alone as false with the user-only warning.
    #[test]
    fn the_pass_reader_follows_the_user_tier_and_drops_a_project_tier_value() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let user = home.path().join("eidnara/eidnara.jsonc");
        let backdate = |seconds| {
            let mtime = std::time::SystemTime::now() - std::time::Duration::from_secs(seconds);
            filetime::set_file_mtime(&user, filetime::FileTime::from_system_time(mtime)).unwrap();
        };
        let mut cache = ConfigCache::default();
        write_tier(
            &home.path().join("eidnara"),
            &serde_json::json!({ "verifier": { "enabled": true } }),
        );
        backdate(120);
        assert!(cache.verifier_enabled(home.path().to_str(), None));
        // A past mtime outside the recent-change margin still differs from the memoized one.
        write_tier(
            &home.path().join("eidnara"),
            &serde_json::json!({ "verifier": { "enabled": false } }),
        );
        backdate(60);
        assert!(!cache.verifier_enabled(home.path().to_str(), None));

        let home = tempfile::tempdir().unwrap();
        write_tier(
            &project.path().join(".eidnara"),
            &serde_json::json!({ "verifier": { "enabled": true } }),
        );
        let mut cache = ConfigCache::default();
        assert!(!cache.verifier_enabled(home.path().to_str(), None));
        let (_, warnings) = cache.effective_for_env(home.path().to_str(), None, project.path());
        assert!(
            warnings.iter().any(|warning| warning.contains(
                "ignoring /verifier/enabled from project tier; setting is user-tier only"
            )),
            "{warnings:?}"
        );
    }

    /// The flag is user-tier only, so `verifier_enabled` resolves the user tier alone even when
    /// the project root holds its own tier file.
    #[test]
    fn the_pass_reader_reads_the_user_tier_alone() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        write_tier(
            &home.path().join("eidnara"),
            &serde_json::json!({ "verifier": { "enabled": true } }),
        );
        write_tier(
            &project.path().join(".eidnara"),
            &serde_json::json!({ "verifier": { "enabled": false } }),
        );
        let mut cache = ConfigCache::default();
        assert!(cache.verifier_enabled(home.path().to_str(), None));
        assert!(cache.project.stamp.is_none(), "{:?}", cache.project.path);
    }

    #[test]
    fn the_statement_reading_keys_are_read_from_the_user_tier() {
        let read = |reading: Value| {
            merge_tiers_with_warnings(
                Some(&serde_json::json!({ "memory": { "statement_reading": reading } })),
                None,
            )
        };
        let (cfg, warnings) = read(serde_json::json!({}));
        assert_eq!(cfg.statement_reading, StatementReadingConfig::default());
        assert!(!cfg.statement_reading.enabled);
        assert!(!cfg.statement_reading.changes);
        assert!(warnings.is_empty(), "{warnings:?}");

        let (cfg, warnings) = read(
            serde_json::json!({ "enabled": true, "model": " provider/reader ", "changes": true }),
        );
        assert!(cfg.statement_reading.enabled);
        assert!(cfg.statement_reading.changes);
        assert_eq!(
            cfg.statement_reading.model.as_deref(),
            Some("provider/reader")
        );
        assert!(warnings.is_empty(), "{warnings:?}");

        // A model a capture work item cannot name leaves the reading on the
        // model that extracts the message.
        for model in [
            "{env:READER}".to_owned(),
            "{file:reader.txt}".to_owned(),
            "no-provider".to_owned(),
            format!("provider/{}", "m".repeat(512)),
            "provider/mo\u{7}del".to_owned(),
        ] {
            let (cfg, warnings) = read(serde_json::json!({ "enabled": true, "model": model }));
            assert!(cfg.statement_reading.enabled);
            assert_eq!(cfg.statement_reading.model, None, "{model}");
            assert!(
                warnings
                    .iter()
                    .any(|warning| warning.contains("/memory/statement_reading/model")),
                "{model}: {warnings:?}"
            );
        }
    }
}

#[cfg(test)]
mod tier_cache_consent {
    use super::*;

    fn settle() {
        std::thread::sleep(RECENT_CHANGE_MARGIN + std::time::Duration::from_millis(100));
    }

    /// The user tier's `memory.pasted_text.enabled` as the cache's merge admits it. Capture
    /// reads the key through [`pasted_text_consent`], which opens the file anew and keeps no
    /// cache; the key is the probe here because a rewrite of equal length can flip it.
    fn cached_pasted_text(cache: &mut ConfigCache, home: &Path) -> bool {
        let effective = cache.user_tier(home.to_str(), None);
        effective.admission == ConfigAdmission::Admitted && effective.memory_pasted_text
    }

    /// The first read follows the margin, so the tier is cached, and the rewrite keeps the inode,
    /// the length and the mtime: the ctime alone tells the cache the bytes changed.
    #[test]
    fn pasted_text_consent_ends_with_a_rewrite_that_keeps_its_mtime() {
        let home = tempfile::tempdir().unwrap();
        let user = home.path().join("eidnara").join("eidnara.jsonc");
        std::fs::create_dir_all(user.parent().unwrap()).unwrap();
        let on = r#"{ "memory": { "pasted_text": { "enabled": true  } } }"#;
        let off = r#"{ "memory": { "pasted_text": { "enabled": false } } }"#;
        assert_eq!(on.len(), off.len());
        std::fs::write(&user, on).unwrap();
        settle();
        let mut cache = ConfigCache::default();
        assert!(cached_pasted_text(&mut cache, home.path()));
        assert!(cache.user.settled);

        let mtime = std::fs::metadata(&user).unwrap().modified().unwrap();
        std::fs::write(&user, off).unwrap();
        filetime::set_file_mtime(&user, filetime::FileTime::from_system_time(mtime)).unwrap();
        assert!(!cached_pasted_text(&mut cache, home.path()));
    }

    /// Whether a read may serve later lookups is decided when the bytes are read: a file
    /// changed within [`RECENT_CHANGE_MARGIN`] before its read is read again at the next lookup,
    /// and a read after the margin serves the next lookup from the cache. A runner that stalls past
    /// the margin between the write and the first read skips the checks of the early read. Each
    /// lookup after a read that left the tier unsettled starts from a cleared cached value, so its
    /// `Some` comes from a read of the file.
    #[test]
    fn a_tier_read_within_the_margin_of_its_last_change_is_read_again() {
        use std::os::unix::fs::MetadataExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("eidnara.jsonc");
        std::fs::write(&path, r#"{ "memory": {} }"#).unwrap();
        let metadata = std::fs::metadata(&path).unwrap();
        let changed = std::time::UNIX_EPOCH
            + std::time::Duration::new(
                u64::try_from(metadata.ctime()).unwrap(),
                u32::try_from(metadata.ctime_nsec()).unwrap(),
            );
        let mut tier = TierConfig::default();
        assert!(read_tier_cached(&mut tier, path.clone()).is_some());
        if changed.elapsed().unwrap_or_default() < RECENT_CHANGE_MARGIN {
            assert!(!tier.settled);
            tier.value = None;
            assert!(read_tier_cached(&mut tier, path.clone()).is_some());
        }
        settle();
        if !tier.settled {
            tier.value = None;
        }
        assert!(read_tier_cached(&mut tier, path.clone()).is_some());
        assert!(tier.settled);
        tier.value = None;
        assert!(read_tier_cached(&mut tier, path.clone()).is_none());
    }

    /// A final link that names itself fails the `NOFOLLOW` open and the `stat` of its target with
    /// `ELOOP`, so the tier warns and the last admitted tier stays in effect.
    #[test]
    fn a_tier_behind_a_final_link_to_itself_warns() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("eidnara.jsonc");
        std::os::unix::fs::symlink("eidnara.jsonc", &path).unwrap();
        let mut tier = TierConfig::default();
        assert!(read_tier_cached(&mut tier, path.clone()).is_none());
        assert!(tier.warning.is_some());
    }

    /// A tier whose directory denies search fails its `lstat` and its open with `EACCES`, so the
    /// tier warns. A runner whose privileges pass the directory mode reads the file, so the
    /// assertions run when the `lstat` is refused.
    #[test]
    fn a_tier_in_a_directory_without_search_permission_warns() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("eidnara.jsonc");
        std::fs::write(&path, r#"{ "memory": {} }"#).unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o600)).unwrap();
        let refused = std::fs::symlink_metadata(&path).is_err();
        let mut tier = TierConfig::default();
        let value = read_tier_cached(&mut tier, path.clone());
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        if refused {
            assert!(value.is_none());
            assert!(tier.warning.is_some());
        }
    }

    /// A failed read is classified by the error the read returned, so a path that changes between
    /// the read and its classification leaves the outcome as the read found it: a missing file
    /// created after its read reads as missing, and an oversized file removed after its read warns.
    #[test]
    fn a_failed_read_keeps_its_outcome_when_the_path_changes_before_classification() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("eidnara.jsonc");
        let missing = read_bounded_config(&path).unwrap_err();
        std::fs::write(&path, "{}").unwrap();
        assert!(reads_as_missing(&missing, &path));

        let limit = usize::try_from(MAX_CONFIG_TIER_BYTES).unwrap();
        std::fs::write(&path, vec![b' '; limit + 1]).unwrap();
        let oversized = read_bounded_config(&path).unwrap_err();
        std::fs::remove_file(&path).unwrap();
        assert!(!reads_as_missing(&oversized, &path));
    }
}
