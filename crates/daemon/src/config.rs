//! This module reads JSONC config for autonomous history_summarizer firing.
//!
//! The reader loads user and project tiers directly without a daemon config plane.
//! Every key it consumes is a [`ConfigKey`] with one [`TierClass`]: the user
//! tier sets any key; project values apply only as their class permits.
//! Two of them have further keys, which turn them off and never on: `memory.enabled` those that [`switch_keys`] names,
//! and `memory.auto_promote` a top-level key of that name. In a project's file `memory.auto_capture` has one as well.
//! Model selection, the memory injection budget, history_summarizer context, cache
//! TTL, and source capture are user-only. No tier key sets document injection,
//! user-memory collection, or the review-user-memories schedule,
//! so each stays at its built-in default. A user leaves project documents out with an
//! empty `project_docs.files` list. Guidance text comes from
//! `prompt_surface.guidance_override_path`, not from a text key.
//! A project value for a raise-only key applies when it tightens the effective config
//! ([`TierClass::ProjectRaiseOnly`]).
//! No environment variable supplies a configuration value.
//!
//! The summarizer chain, the admission verdict, and [`DaemonConfig::eidnara_folds`] match the
//! TypeScript plugin loader for every input the shared parity fixture
//! (`packages/opencode-plugin/src/config/__fixtures__/fold-authority-parity.json`) covers. Each
//! tier is `eidnara.jsonc`, or `eidnara.json` when no `.jsonc` file exists. A load takes neither for
//! missing where it could not be looked up ([`read_tier`]). The four chain keys
//! take literal model ids: a blank value, or one holding a `{env:` or `{file:` reference, is
//! excluded with a warning. `history_summarizer.disable: true` in the user tier empties the chain,
//! whatever they name. An unresolved configuration keeps the last admitted tier documents,
//! or a rejected tier's settings outside `history_summarizer` and `compaction` when none was
//! admitted, and gives no session Eidnara's folding that does not have it already. A rejected tier
//! that reads `memory.enabled` as off keeps memory off in either case, and so for `memory.auto_promote` and
//! `memory.auto_capture`, and for `memory.auto_search.enabled` where no project turns that on again. Each of the four
//! ([`SWITCHES_OFF_IN_ANY_FORM`]) is off where it is no boolean. A tier that gives no object, with no admitted
//! one of the same file to stand in for it, turns them off in the same way. A route's load takes the file of a held document that
//! turned memory off, and a user's that listed transient tools ([`KeptList`]), for removed only where two lookups at least [`REMOVAL_WAIT`]
//! apart found none. Where the project's root lies below the root of a checkout ([`checkout_root_above`]), the project tier there turns memory, capture or the review off
//! as well, and sets nothing else. Whether a folded session gets a new summary goes by the user's file as it stands
//! ([`SummaryWord`]), whatever document stands in for it.
//!
//! A symbolic link in the place of the user's file is followed, as the plugins follow it. One in the place of a
//! project's file is refused ([`FinalLink`]). A link without a target, there or above, is no missing file but one that
//! gives no object.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use host_runtime::model_execution::provider_address::NOT_MOVED;
use host_runtime::model_execution::subprocess::canonical_provider;
use host_runtime::{
    AddressDifference, CredentialDifference, CredentialDifferences, RouteDifferences,
};
use serde_json::Value;

use crate::metered_decode::RAW_VALUE_TOKEN;
use crate::transient::{self, TransientTools};

/// `DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE` must equal the TypeScript config schema's default, because the daemon reads config without the plugin.
pub const DEFAULT_EXECUTE_THRESHOLD_PERCENTAGE: f64 = 65.0;
/// `DEFAULT_MEMORY_BUDGET_TOKENS` must equal the TypeScript schema default of 4,000 tokens.
pub const DEFAULT_MEMORY_BUDGET_TOKENS: f64 = 4_000.0;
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

/// Which review reads what a user said from the store of sources: by the user's own file, or for one root by the files that decide for it (`memory_reviewer::worker::MemoryByRoot`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReviewReads {
    /// No answer in time, or a key in the user's file that Eidnara does not know, which the reader of that file alone looks for.
    #[default]
    Unanswered,
    /// The switch is off, no model is named, or the configuration is refused. For a root also where a project says no or its directory is away, and where memory is off under the review of single memories.
    Nothing,
    /// Each session that ended.
    Sessions,
    /// Later messages that bear on a stored memory.
    Memories,
}

/// The MemoryReviewer switch, as the tiers together give it, and its settings, which are the user's.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MemoryReviewerConfig {
    /// The user's consent, which no project gives and a project's `false` takes back for its own root and a checkout's for each root below it, to review the project's memories with the configured model through the host's model execution, as `review` says: by default each session that ended is read beside the delivered statements and the changes a later user message makes are written; under `review: memory` or `apply: propose` the worker selects memories, sends each with its evidence, and records a proposal. The switch stands in for the deployment owner's activation record.
    pub enabled: bool,
    /// `enabled` as the user has it, also where a project's `false` took it back. The models of the review go on to say which sessions' text is held back for another key ([`DaemonConfig::asks_under_other_keys`]): the project can be reviewed again later, under another session of it.
    pub by_user: bool,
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
    /// The `provider/model` a reading request names; absent, the model that an extraction issued in place of the reading would name.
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
    /// Whether a session that Eidnara does not summarize keeps `eidnara_reduce` and is served with its drops.
    pub compaction_edits: bool,
    pub memory_enabled: bool,
    /// A route's load alone sets this, and the route's open then loads once more. Set where the load's last read of a tier found no file where a held document that turns memory or the review off was read, whether that document stood in for the file or the absence was admitted; where the user's list stands for its missing file ([`KeptList`]); and where the load, or another one less than [`REMOVAL_WAIT`] before, gave up a document that turns memory off to read its tier again, the last read of the tier found no file there, and the merged configuration otherwise leaves memory on, or gave up a project's no to the review and found no file. A look that knows too little of the root sets it as well ([`ConfigCache::look`]). An `eidnara.json` read for a missing `eidnara.jsonc` counts as no file there.
    pub opt_out_missing: bool,
    /// User-only switch for the automatic `<project-memory>` block.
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
    /// Whether a plugin's route gets, of the messages that waited when the daemon was started, those of its own session
    /// alone. No file sets this: a bind does ([`Self::shows_a_key_the_daemon_lacks`]). Capture asks
    /// `SessionBinding::capture_keeps_to`, which keeps an observational route to its session whatever this holds.
    pub capture_keeps_to_session: bool,
    /// What the files say of `memory_enabled` while the route's project is archived and that reads `false`; `None` where
    /// it is not archived. No file sets this: [`Self::set_archived`] does, on the configuration that a route holds.
    pub memory_before_archive: Option<bool>,
    /// The keys of the session against the daemon's, which a bind sets and no file.
    pub session_keys: SessionKeys,
    /// User-only consent to store fenced blocks of a user message, each with the paragraph before it, as project memories for explicit search, at most four a message (`memory_capture::native::pasted_text`). The daemon selects and copies the redacted text itself, with no additional model call and no model's judgement of the copy when it is stored: the message still goes through the ordinary extraction call, and the memories that call returns do not decide this one, so a request in the message not to keep it does not apply to the copy. Capture does not read this field of a route's saved settings. It asks for the key as the user tier stands (`ConfigCache::pasted_text_enabled`) once for each submission of an extraction answer, before the submission's plans are frozen, and again each time a plan is published: the capture queue is shared by the sessions of a project and harness, so one value decides for every route, whichever session sent the message and whenever a route was bound. After the user turns the key off no route freezes or writes a pasted block; a message queued while the key was off stores its block when the key is on as its extraction answer is submitted. Turning the key off erases no stored memory. The blocks are found in the redacted text the queue holds, where a redaction placeholder at the start of a line outside a block is a line that makes the message store none. A memory review selects no such memory and names none as contesting a statement; during the review of another memory the review model can be shown an excerpt of one and can then read it whole. Session deletion leaves the memory in place as it leaves any captured memory, and it has no retention deadline. The key acts only where `memory_enabled`, `auto_promote`, and `memory_auto_capture` permit capture.
    pub memory_pasted_text: bool,
    /// User-only consent to retain the exact bytes of message text and tool results as
    /// kernel source descriptors. Capture also requires `memory_enabled` and a session that is not a subagent's.
    /// With `auto_promote` and `memory_auto_capture` it is also the consent to record a failed command of a Pi session from its tool result, as a project memory fact that session deletion leaves in place and that has no retention deadline.
    pub source_capture_enabled: bool,
    /// User-only consent to score each settled source publication against the project's live
    /// memory decisions and keep the overlaps as derived candidate rows, and to sweep those rows. An earlier version of the file can give this merged value; the sweep goes by [`ConfigCache::contradiction_candidates_enabled`].
    pub contradiction_candidates_enabled: bool,
    /// The tools whose results the daemon does not keep, by the user's own file alone. A bind gives the route its own copy.
    pub transient_tools: TransientTools,
    /// User-only consent to run the attestation verifier's bounded background pass over the
    /// project's live decisions; read again at the start of every pass. A refused file or an earlier version can give this merged value; the pass goes by [`ConfigCache::verifier_enabled`].
    pub verifier_enabled: bool,
    /// The MemoryReviewer switch. An enabled switch also sets `source_capture_enabled` and `contradiction_candidates_enabled`, whose rows are the evidence a review starts from. A route's load takes none of the three from a refused user's file with no earlier version held.
    pub memory_reviewer: MemoryReviewerConfig,
    /// The statement reading of capture.
    pub statement_reading: StatementReadingConfig,
    /// Auto-search hint controls operate independently at transform time.
    pub auto_search: AutoSearchConfig,
    /// TerseTextCompression compression uses deterministic age-tier controls.
    pub terse_text_compression: TerseTextCompressionConfig,
    /// `auto_promote` mirrors the TS auto-promote switch; false drops facts and a Pi session's named-file records.
    pub auto_promote: bool,
    /// Whether history_summarizer user observations may be collected for later review.
    /// No configuration key sets it, so collection stays off.
    pub user_memory_collection_enabled: bool,
    /// Cron expression that would schedule the MemoryClassifier `review-user-memories` task.
    /// No configuration key sets it, so it stays `None` and the task stays disabled.
    pub memory_classifier_review_user_memories_schedule: Option<String>,
    pub history_summarizer_context_limit_tokens: usize,
    pub memory_budget_tokens: f64,
    /// Whether the session-start message includes the project-docs block.
    /// No configuration key sets it, so the block stays on. A user leaves the block out
    /// with `project_docs.files` set to an empty list.
    pub inject_docs: bool,
    /// The user-tier `project_docs.files` list: the documents the prompt block reads and source capture retains, in order.
    pub project_doc_files: Vec<crate::project_docs::DocumentPath>,
    /// Whether the user's file holds a `project_docs.files` that was refused, so that `project_doc_files` is the default in its place and names no wish of the user's.
    pub project_doc_files_refused: bool,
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
            compaction_edits: false,
            memory_enabled: true,
            opt_out_missing: false,
            memory_auto_inject: true,
            memory_numbered_block: NUMBERED_BLOCK,
            memory_auto_capture: true,
            capture_keeps_to_session: false,
            memory_before_archive: None,
            session_keys: SessionKeys::default(),
            memory_pasted_text: false,
            source_capture_enabled: false,
            contradiction_candidates_enabled: false,
            transient_tools: TransientTools::default(),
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
            inject_docs: true,
            project_doc_files: crate::project_docs::default_document_paths(),
            project_doc_files_refused: false,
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

/// Whether one of `models` is of a provider that `counts`.
fn any_counts<'a>(
    mut models: impl Iterator<Item = &'a str>,
    harness: &str,
    counts: impl Fn(&str) -> bool,
) -> bool {
    models.any(|model| {
        model
            .split_once('/')
            .and_then(|(provider, _)| canonical_provider(harness, provider).ok())
            .is_some_and(&counts)
    })
}

/// The credentials of a session against those of the daemon, and its addresses against those that the daemon keeps for the
/// harness, held for the models that the user's file names while the session is open: those of its bind say nothing of one
/// that is named later.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SessionKeys {
    pub harness: String,
    pub differences: RouteDifferences,
    /// Whether the bind took capture back for them ([`DaemonConfig::keep_text_from_models`]). The user had it on.
    pub held: bool,
    /// The models that the configuration of the bind named. The harness's plugin can state an address for a provider by
    /// these alone, where its list has them all, so of another model of the provider the address says nothing.
    pub named: Vec<String>,
}

impl DaemonConfig {
    pub(crate) fn is_archived(&self) -> bool {
        self.memory_before_archive.is_some()
    }

    /// Turns memory off for an archived project, whatever the files say, or puts back what they say.
    pub(crate) fn set_archived(&mut self, archived: bool) {
        let says = (self.memory_before_archive).unwrap_or(self.memory_enabled);
        self.memory_enabled = says && !archived;
        self.memory_before_archive = archived.then_some(says);
    }

    /// Whether this configuration asks a model of a provider for which a session of `harness` has other credentials than
    /// the daemon: the summarizer chain, and the models of the statement reading and of the reviewer where those are on. A
    /// project's no to the review takes none of the reviewer's out of this count ([`MemoryReviewerConfig::by_user`]).
    /// A session that claims no credential for a provider does not count as having another one. Neither does one with the
    /// first credential that a session of its harness showed where the daemon has none: the host tells every session with
    /// another one that it differs. While the chain names no model, captured text waits for the one that the user names
    /// later, whose provider nobody knows yet, so another credential for any provider counts.
    ///
    /// The address counts as the credential does: no call for the session is made at one that is not the kept one. A session
    /// that states none for a provider that is asked has its text wait for no call, since nobody knows where its harness
    /// would send it. Of a provider that no setting names yet that alone does not count, as no harness has each one.
    pub fn asks_under_other_keys(&self, harness: &str, differences: &RouteDifferences) -> bool {
        CaptureModels::of(self).are_asked_under_other_keys(harness, differences)
    }

    /// Whether the text of a captured message goes to a model of a provider for which a session of `harness` shows a
    /// credential and the daemon has none. The models of a review read no such text. No daemon can tell such a credential
    /// from the one before its start, so what waited then goes to its own session alone, whose whole conversation the
    /// harness sends under the credential that is there.
    pub fn shows_a_key_the_daemon_lacks(
        &self,
        harness: &str,
        differences: &CredentialDifferences,
    ) -> bool {
        any_counts(self.capture_models(), harness, |provider| {
            differences.get(provider) == Some(&CredentialDifference::AbsentOnHost)
        })
    }

    /// The models that read a captured message: the summarizer chain, and the one of the statement reading where that
    /// is on.
    fn capture_models(&self) -> impl Iterator<Item = &str> {
        let reading = &self.statement_reading;
        let chain = self.model_chain.iter().map(String::as_str);
        chain.chain(reading.model.as_deref().filter(|_| reading.enabled))
    }

    /// Takes back each consent under which text of a session is kept for a model that another session can ask: capture
    /// with its named files and failed commands, the sources that a review reads and that candidates are made of, and the
    /// review. The session is `held` where capture was on. The list of candidates stays, since no model is sent it.
    pub(crate) fn keep_text_from_models(&mut self) {
        self.session_keys.held |= std::mem::take(&mut self.memory_auto_capture);
        self.source_capture_enabled = false;
        self.memory_reviewer.enabled = false;
    }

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

    /// What the worker reads from the store of sources and sends to its models.
    pub fn review_reads(&self) -> ReviewReads {
        let reviewer = &self.memory_reviewer;
        let of_sessions =
            reviewer.review == ReviewScope::Session && reviewer.apply != ReviewApply::Propose;
        match self.memory_reviewer_model() {
            None => ReviewReads::Nothing,
            Some(_) if of_sessions => ReviewReads::Sessions,
            Some(_) => ReviewReads::Memories,
        }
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

    /// Whether no review by these settings goes under `binding`: they ask a model of a provider that the session is held for
    /// ([`Self::asks_under_other_keys`]), or the host refuses the review's own calls for it, as also for a session that shows
    /// no key, or nobody knows where its harness calls a model of the review: one that the configuration of its bind did not
    /// name, though it named another one of the provider.
    pub(crate) fn is_review_refused(&self, binding: &crate::SessionBinding) -> bool {
        let keys = &binding.config.session_keys;
        let named = || keys.named.iter().map(String::as_str);
        // A review of whole sessions runs no first stage.
        let stages = 1 + usize::from(self.review_reads() == ReviewReads::Memories);
        self.asks_under_other_keys(&keys.harness, &keys.differences)
            || self.review_models().take(stages).any(|model| {
                let is_new = !keys.named.contains(&model);
                any_counts([&*model].into_iter(), &keys.harness, |provider| {
                    let stated = binding.provider_addresses.0.get(provider);
                    stated.is_some_and(|entry| entry != NOT_MOVED)
                        || keys.differences.credentials.contains_key(provider)
                        || keys.differences.addresses.contains_key(provider)
                        || (is_new && any_counts(named(), &keys.harness, |other| other == provider))
                })
            })
    }

    /// The models of the review's two stages, where it is on.
    fn review_models(&self) -> impl Iterator<Item = String> {
        let review = self.memory_reviewer_model().map(str::to_owned);
        let first_stage = (self.memory_reviewer_stage1_model()).map(|model| model.reference);
        [review, first_stage].into_iter().flatten()
    }

    /// [`SessionKeys::named`] of a session that binds by this configuration. The review's models count by the user's own word: a project's no can be gone while the session is still open.
    pub(crate) fn models_at_bind(&self) -> Vec<String> {
        let captures = self.capture_models().map(str::to_owned);
        let mut by_user = self.clone();
        by_user.memory_reviewer.enabled = self.memory_reviewer.by_user;
        captures.chain(by_user.review_models()).collect()
    }

    /// The typed classifier that decides stage 1 while the switch is on, when the user tier names one.
    pub fn memory_reviewer_classifier(&self) -> Option<&str> {
        self.memory_reviewer_model()
            .and(self.memory_reviewer.classifier.as_deref())
    }

    /// The `provider/model` references that the configuration names for the daemon's own model calls. A stage-1 model derived from the review model's name is none of them.
    pub fn named_models(&self) -> impl Iterator<Item = &str> {
        self.model_chain
            .iter()
            .map(String::as_str)
            .chain(self.memory_reviewer_model())
            .chain(self.memory_reviewer.stage1_model.as_deref())
    }

    fn summarizes(&self) -> bool {
        self.compaction_enabled && !self.model_chain.is_empty()
    }

    pub fn eidnara_folds(&self) -> bool {
        self.admission == ConfigAdmission::Admitted && self.summarizes()
    }

    /// Whether the fold engine is to serve a session, be it for `compaction.edits` alone.
    pub fn serves_edits(&self) -> bool {
        self.admission == ConfigAdmission::Admitted && (self.summarizes() || self.compaction_edits)
    }

    /// Whether a session that the fold engine serves gets the agent's drops alone. The harness's own compaction
    /// summarizes it, so Eidnara takes nothing by itself and makes no summary, whatever the user's file says by now.
    /// The admission is left out: a session keeps its authority behind a refused file, whose key holds the cuts back.
    pub fn edits_alone(&self) -> bool {
        self.compaction_edits && !self.summarizes()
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
pub struct TierConfig {
    path: PathBuf,
    /// How the log names the file; empty where no path was read. See [`read_tier_cached`].
    shown: String,
    /// The stamp of the opened descriptor whose bytes `value` holds, or that gave no JSONC, with the change time that
    /// [`read_source`] orders it by. A cache hit needs `settled`
    /// and the stamp that [`SourceIdentity`] takes of `path` equal to it, so a rewrite that restores the mtime reloads.
    stamp: Option<FileStamp>,
    /// True when the read file kept that stamp of `path` and its ctime preceded the read by [`RECENT_CHANGE_MARGIN`], and `missed` is not set.
    settled: bool,
    value: Option<Value>,
    /// Records an unreadable file, malformed JSONC or a [`home_fault`]. A missing file records nothing.
    warning: Option<String>,
    /// A warning for each key that `value` held more than once, up to [`TOLD_REPEATS`], or in their place the line of [`Self::noes_alone`]. None of them refuses the document.
    repeated_keys: Vec<String>,
    /// On a held document, when the lookup by which a route's load first found its file gone began and ended; see [`Admitted::misses_file`]. On the tier a load answers with, any value only keeps that tier from replacing an admission: it is a held document that stands in for its file, or a file found ahead of a miss. Whatever sets this clears `settled`, so the next load reads the file again.
    missed: Option<(Instant, Instant)>,
    /// Whether another account could write the project's file that was read. What counted of it stands in for no file that is refused later, and where it gives no object it stops no fold.
    is_anothers: bool,
}

impl TierConfig {
    fn is_absent(&self) -> bool {
        self.value.is_none() && self.warning.is_none()
    }

    fn turns_memory_off(&self) -> bool {
        self.value.as_ref().and_then(memory_enabled_at) == Some(false)
    }

    /// Whether the file says `false` for the review itself. A value that is no boolean says nothing.
    fn turns_review_off(&self) -> bool {
        (self.value.iter()).any(|tier| tier["memory_reviewer"]["enabled"] == false)
    }

    /// What counts of a project's file that another account can write and that gives an object: each no to a switch of memory and to the review, as a literal `false`, its word against the shortening of older text, and one line in place of all others, which names the keys that the schema does not hold as well. It refuses nothing. The project's admission takes it as any whole document, so it is held while a save has the file aside as any other.
    fn noes_alone(&self) -> Self {
        let tier = self.value.as_ref().unwrap_or(&Value::Null);
        let (says, _) = merge_tiers_with_warnings(None, Some(tier));
        let mut noes = serde_json::json!({});
        for (key, is_on) in [
            (ConfigKey::MemoryEnabled, says.memory_enabled),
            (ConfigKey::MemoryAutoPromote, says.auto_promote),
            (ConfigKey::MemoryAutoCapture, says.memory_auto_capture),
            (ConfigKey::AutoSearchEnabled, says.auto_search.enabled),
        ] {
            if !is_on {
                key.put(&mut noes, Value::Bool(false));
            }
        }
        for (key, is_length) in [
            (ConfigKey::MemoryReviewerEnabled, false),
            (ConfigKey::TerseTextCompressionEnabled, false),
            (ConfigKey::TerseTextCompressionMinChars, true),
        ] {
            let fits =
                |it: &&Value| is_length && it.as_u64() > Some(0) || !is_length && **it == false;
            if let Some(word) = tier.pointer(key.pointer()).filter(fits) {
                key.put(&mut noes, word.clone());
            }
        }
        let mut told = vec![format!(
            "{} can only turn a memory switch, the review or the shortening of older text off: the project's root, its .eidnara directory or the file is not yours alone.",
            self.shown
        )];
        told.extend(key_warning(tier, false, &self.shown));
        authority_rejections(tier, false, &mut told);
        Self {
            value: Some(noes),
            repeated_keys: vec![told.join(" ")],
            ..self.clone()
        }
    }

    /// Whether this is what counts of a file that others could write, and holds a no.
    fn is_anothers_no(&self) -> bool {
        self.is_anothers && self.value != Some(serde_json::json!({}))
    }

    /// Puts each word of [`Self::noes_alone`] into `settings`, where no greater length stands in its place.
    fn keeps_noes_in(&self, settings: &mut Value) {
        for key in ConfigKey::ALL {
            let at = |tier: &Value| tier.pointer(key.pointer()).cloned();
            let length = at(settings).and_then(|it| it.as_u64());
            let word = self.value.as_ref().and_then(at);
            if let Some(word) = word.filter(|it| it == false || length <= it.as_u64()) {
                key.put(settings, word);
            }
        }
    }

    /// The transient tools of this read as the user's file, or why its list cannot be read. No file lists none.
    fn transient_tools(&self) -> Result<TransientTools, String> {
        if self.is_absent() {
            return Ok(TransientTools::default());
        }
        // A file that could not be looked up can have a value that a file beside it gave.
        TransientTools::read(self.value.as_ref().filter(|_| self.warning.is_none()))
    }

    /// Adds the tools that this read of the user's file lists to `effective`, or lists every tool, with the warning, where the list cannot be read.
    fn lists_tools_in(&self, effective: &mut DaemonConfig, warnings: &mut Vec<String>) {
        match self.transient_tools() {
            Ok(own) => effective.transient_tools.add(&own),
            Err(cause) => {
                effective.transient_tools = TransientTools::every();
                warnings.insert(0, transient::unread_line(&self.shown, &cause));
            }
        }
    }

    /// Whether this read of a tier found no file at `path`, where that is one of the tier's own. Discovery takes the `.json` only where it finds no `.jsonc`.
    fn misses(&self, path: &Path) -> bool {
        let fell_through = self.path != path && self.path == path.with_extension("json");
        let one_tier = self.path.with_extension("") == path.with_extension("");
        fell_through || (self.is_absent() && one_tier)
    }

    /// A file that is there and gives no JSON object: it replaces no admission, and may hold an opt-out that nobody can read.
    fn gives_no_object(&self) -> bool {
        self.warning.is_some() || self.value.as_ref().is_some_and(|value| !value.is_object())
    }

    /// A file that gives no object may hold an opt-out that nobody can read. An object admitted earlier from that file stands in for it; one of the tier's other filename gives the settings alone, and a load that found no file nothing.
    fn may_hold_an_opt_out(&self, held: Option<&Self>) -> bool {
        let stands_in = held.is_some_and(|held| held.value.is_some() && held.path == self.path);
        self.gives_no_object() && !stands_in
    }

    /// The log's line on this tier as the user's file: its state, and what follows for memory. `held` is the admitted document behind a refused file, and `None` for a file that is accepted.
    fn user_line(&self, held: Option<&Self>) -> String {
        let own_off = self.may_hold_an_opt_out(held) || self.turns_memory_off();
        let document = held.filter(|held| !own_off && held.value.is_some());
        let off = own_off || document.is_some_and(Self::turns_memory_off);
        let path = match &*self.shown {
            "" => "(no absolute XDG_CONFIG_HOME or HOME)",
            shown => shown,
        };
        let state = match (self.is_absent(), self.gives_no_object()) {
            (true, _) => "is absent",
            (_, true) => "was not read whole",
            _ => "was read whole",
        };
        let by = match document {
            Some(_) => "; the configuration accepted before it stands in and",
            None => " and",
        };
        let follows = match off {
            true => "turns memory off",
            false => "leaves memory on",
        };
        format!("daemon: the user's configuration file {path} {state}{by} {follows}")
    }
}

/// One tier as a load read it, with the file's identity from before the read.
pub type TierRead = (SourceIdentity, Arc<TierConfig>);

/// Reads the project tier below the given root, or the user tier for `None`, given the tier the cache held when the load began. A reader must return a tier for every project root, and returns `None` only for a user without a config home. For a missing file, return a tier with neither value nor warning. For a file that fails to read or parse, return a tier whose `warning` is set. One load can call a reader for a tier more than once, each time with the tier held by then.
pub type TierReader = dyn Fn(Option<&Path>, &Arc<TierConfig>) -> Option<TierRead> + Send + Sync;

#[derive(Debug, Clone, Default)]
pub struct ConfigCache {
    user: Arc<TierConfig>,
    project: Arc<TierConfig>,
    /// The project tier at the root of a checkout, as a load of a root below it last read it. No admission holds it.
    checkout: Arc<TierConfig>,
    loads: u64,
    /// The last admitted document of the user tier and of each project, each with what orders it against a later merge ([`Admitted`]). Every load offers its user document, also one the memo serves. A load whose valid project document is held out leaves no memo, so no memo keeps a document it serves from being admitted.
    admitted_user: Option<Admitted>,
    admitted_projects: std::collections::VecDeque<(PathBuf, Admitted)>,
    /// The highest [`Admitted::at`] among evicted documents. A load of no higher number, of a root that holds no document, may have read ahead of an evicted document of its root, so it admits nothing. The number is one for all roots, so it also keeps such a load of another root from admitting a first writing, which the root's next load admits.
    evicted: u64,
    /// The highest load number begun when a load last found no file for a root and left it no entry, or was behind this number a second time and answered a document that it did not admit; or [`Admitted::at`] of an evicted entry without a document where that is higher. A load of no higher number, of a root that holds no entry, may have read its file ahead of that, so it reads again. A document that [`Self::evicted`] alone keeps from being admitted moves no number and leaves no trace, so a load beside it can admit an older version of the file. The number is one for all roots, and loads of other roots move it as well. So it sends a load back once, and a load that is behind it again admits nothing.
    unheld_absence: u64,
    /// The file of each opt-out that a load read and gave up, where its last read of the tier found no file there, and when that lookup ended. A save may have moved the file aside, so until [`REMOVAL_WAIT`] is over, every load that misses the file has memory off ([`Self::misses_given_up`]). It holds the file's path and no document, so it admits nothing and no broken file recovers to it.
    given_up: Vec<(PathBuf, Instant)>,
    /// The same for each project's no to the review, for which a load that misses the file has no review.
    reviews_off: Vec<(PathBuf, Instant)>,
    kept_list: Option<KeptList>,
    merged: Option<MergedConfig>,
    /// The log's line on the user's file, without its time; empty ahead of the first. A read ahead of the one admitted since, and a document that stands in for its missing file, leave it. In the cache the routes' loads share, it is the line last written.
    user_line: String,
    /// The cache of the routes' loads, in the one of the looks that are taken again and again ([`Self::look`]). Those looks leave the line on the user's file to the routes.
    pub(crate) routes: Option<Arc<Mutex<Self>>>,
}

/// An admitted tier, and what orders it against the tier another load read. A load's number orders when loads began; they read later, with no lock held, so two loads in flight together can read in either order.
#[derive(Debug, Clone)]
struct Admitted {
    /// The number of the load that read the tier, or behind it the highest one of a load that read the very file again.
    load: u64,
    /// The highest load number begun at the admission, or behind it at the last merge of a load that read the very file again. A load of a higher number began behind that and so read behind it.
    at: u64,
    tier: Arc<TierConfig>,
    /// The admission, or behind it the end of a route's last lookup that found the file of a document that turns memory off. A lookup that began by then may have looked ahead of that sighting.
    seen: Instant,
}

impl Admitted {
    /// Takes in what `load` read, ahead of its merge. `false` where nothing orders the two, and the load has to read the tier again under a new number, by which it replaces this admission: the loads were in flight together, and they read files at two paths, or one of them found no file. A change time orders two writes of one file, and not its removal. A tier that gives no object, or with [`TierConfig::missed`] set, replaces no admission in any order and is not read again.
    ///
    /// A load that read the very document this admission holds, or its absence, shows it in force once more. So the admission takes on that load's number, and `begun`, the highest number begun by now: a load beside it may have read ahead of it, and no longer counts as one that began behind the admission.
    fn takes_in(&mut self, load: u64, begun: u64, tier: &TierConfig) -> bool {
        if tier.gives_no_object() || tier.missed.is_some() {
            return true;
        }
        let absent = tier.is_absent();
        let one_file = self.tier.is_absent() == absent && (absent || self.tier.path == tier.path);
        // Two edits in one clock tick can share a stamp, so the documents are compared.
        if one_file && self.tier.stamp == tier.stamp && self.tier.value == tier.value {
            (self.load, self.at) = (self.load.max(load), begun);
        }
        one_file || load > self.at
    }

    /// Whether `tier`, as `load` read it, replaces this one. A document that stands in for its own missing file does not, nor one found ahead of a miss of it. Another does where the load began behind this admission. Between loads in flight together, the file with the later change time wins, which is the later edit where the file system keeps a change time, its clock was not set back, no directory above the file was renamed, and no link was turned to a file changed earlier; and the load that began last wins a tie. A load that does not hold the cache asks [`Self::takes_in`] first, which has it read again where no change time orders the two.
    fn gives_way_to(&self, load: u64, tier: &TierConfig) -> bool {
        let changed = |tier: &TierConfig| tier.stamp.as_ref().map(|stamp| stamp.ctime);
        tier.missed.is_none()
            && (load > self.at || (changed(tier), load) >= (changed(&self.tier), self.load))
    }

    /// Whether a load whose lookup began and ended at `looked` found no file where this document was read, and the document turns memory or the review off. The document then stands in for what the load read, unless an earlier load missed the file at least [`REMOVAL_WAIT`] before, from the end of its lookup to the beginning of this one: then the absence stays as read, for the load to admit. A miss older than an open's bound and that wait together, from the beginning of its lookup to the end of this one, counts as none, since no open's two lookups lie further apart, and the document stands in again. A load that finds the file behind the earlier miss forgets it. One that found it ahead of that miss leaves the miss, and its read is marked so that it replaces no admission and leaves no memo. What a lookup that began by then misses is no miss behind that sighting, and the document stands in for its load alone.
    fn misses_file(&mut self, read: &mut Arc<TierConfig>, looked: (Instant, Instant)) -> bool {
        let (began, ended) = looked;
        if !self.tier.turns_memory_off() && !self.tier.turns_review_off() {
            return false;
        }
        if !read.misses(&self.tier.path) {
            if let Some((miss_began, _)) = self.tier.missed {
                if ended < miss_began {
                    // It found the file ahead of the miss, so it leaves the miss and the document in place.
                    let read = Arc::make_mut(read);
                    (read.missed, read.settled) = (self.tier.missed, false);
                    return false;
                }
                Arc::make_mut(&mut self.tier).missed = None;
            }
            self.seen = self.seen.max(ended);
            return false;
        }
        let mut stands_in = Arc::clone(&self.tier);
        let upper_age = crate::OPEN_LOAD_BOUND + REMOVAL_WAIT;
        let young = (self.tier.missed)
            .filter(|(miss_began, _)| ended.saturating_duration_since(*miss_began) <= upper_age);
        if let Some((_, miss_ended)) = young {
            // A miss is kept only where its lookup began behind `seen`, and `seen` moves only once the miss is forgotten. So a lookup that waited behind the miss began behind `seen` too.
            if began.saturating_duration_since(miss_ended) >= REMOVAL_WAIT {
                return true;
            }
        } else {
            let held = Arc::make_mut(&mut stands_in);
            held.missed = Some(looked);
            // The next load reads the file again, also one that is back under its old stamp.
            held.settled = false;
            if began > self.seen {
                self.tier = Arc::clone(&stands_in);
            }
        }
        *read = stands_in;
        true
    }
}

/// The user's list as a route's load last read it, with the file it is of: every tool where it could not be read. It is no part of an admission, since a file that is refused or cannot be parsed has one too. While the file is gone it holds for every load, until two lookups that lie apart as [`Admitted::misses_file`] has it have missed the file, and none of the file's other settings holds with it.
#[derive(Debug, Clone)]
struct KeptList {
    path: PathBuf,
    tools: TransientTools,
    /// The end of the last lookup that found the file.
    seen: Instant,
    /// When the lookup that first missed the file behind that began and ended.
    missed: Option<(Instant, Instant)>,
}

/// How long the file of a held document that turns memory or the review off, or a user's that lists transient tools, is gone, from one lookup to another, before a route's load takes it for removed. A save that moves the file aside or removes it ahead of writing leaves none for an instant.
pub const REMOVAL_WAIT: Duration = Duration::from_millis(250);

/// The admitted projects a cache holds, with and without a document. A no of a file that others could write is held beside them and takes none of their places ([`TierConfig::is_anothers_no`]). Past it, the oldest entry of a root without a config file gives way first, also the one just loaded and however few documents are held, and then the root whose load merged longest ago. An entry without a document leaves its place to [`ConfigCache::unheld_absence`] and moves no fence.
const ADMITTED_PROJECT_CAPACITY: usize = 8;

/// Upper bound on the bytes the merged-config memo retains: two tiers and one
/// guidance override at their read limits, with room for the derived strings. The tier of a checkout's root adds a path
/// and a warning.
/// A merge whose estimate exceeds it is served without being memoized.
pub const MERGED_CONFIG_RETAINED_BYTES_BOUND: u64 = 4 << 20;

/// A tier changed within this long before its read, or a guidance override
/// before the merge, is not memoized: a
/// filesystem stamps times from a coarse clock, so a second rewrite inside the
/// same tick could keep every `stat` field the memo compares.
pub(crate) const RECENT_CHANGE_MARGIN: std::time::Duration = std::time::Duration::from_secs(1);

/// The `stat` fields any rewrite, rename, or relink of a path changes, and whose the entry is and who can write it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FileStamp {
    dev: u64,
    ino: u64,
    len: u64,
    mtime: (i64, i64),
    ctime: (i64, i64),
    mode: u32,
    owner: (u32, u32),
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
            mode: metadata.mode(),
            owner: (metadata.uid(), metadata.gid()),
        }
    }
}

/// Whether the read of a configuration file follows a symbolic link that stands at the file's own path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FinalLink {
    /// The user's file. Tools that keep settings in a repository put a link there, and the plugins and `eidnara setup`
    /// follow it.
    Followed,
    /// A project's file: the repository controls it, and a link could name any file that the user can read.
    Refused,
}

/// A file the merge read, named by its path and the stamp of the entry at that
/// path. The stamp follows a final symlink for the user's file alone, as the bounded
/// reads do ([`FinalLink`]). The path stays the one that the file was looked for at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceIdentity {
    path: PathBuf,
    stamp: Option<FileStamp>,
    /// The status call failed and shows no absence: for another reason than a missing file, or at a link that
    /// [`leads_nowhere`]. A link that is not followed counts as such a failure.
    error: bool,
}

impl SourceIdentity {
    fn of(path: &Path) -> Self {
        Self::lstat(path.to_path_buf()).0
    }

    /// The identity of `path` and whether a file stands there to be read. A symlink is not, since the read refuses it: it
    /// counts as a file whose lookup failed, and nothing asks for its target, which can be on a disk that does not
    /// answer. The stamp is the symlink's own.
    fn lstat(path: PathBuf) -> (Self, bool) {
        match fs::symlink_metadata(&path) {
            Ok(link) if link.is_symlink() => {
                let stamp = Some(FileStamp::of(&link));
                let error = true;
                (Self { path, stamp, error }, false)
            }
            metadata => Self::shown(path, metadata),
        }
    }

    /// [`Self::lstat`] of the file behind a final symlink. A link without a target stands as well, and one whose target
    /// cannot be looked up does not.
    fn stat(path: PathBuf) -> (Self, bool) {
        let metadata = fs::metadata(&path);
        Self::shown(path, metadata)
    }

    fn shown(path: PathBuf, metadata: io::Result<fs::Metadata>) -> (Self, bool) {
        let failed = metadata.as_ref().err().map(io::Error::kind);
        let nowhere = failed == Some(io::ErrorKind::NotFound) && leads_nowhere(&path);
        let error = nowhere || failed.is_some_and(|kind| kind != io::ErrorKind::NotFound);
        let stands = failed.is_none() || (nowhere && fs::symlink_metadata(&path).is_ok());
        let stamp = metadata.ok().as_ref().map(FileStamp::of);
        (Self { path, stamp, error }, stands)
    }

    fn looked_up(path: PathBuf, link: FinalLink) -> (Self, bool) {
        match link {
            FinalLink::Followed => Self::stat(path),
            FinalLink::Refused => Self::lstat(path),
        }
    }

    fn is_current(&self) -> bool {
        self.stamp
            == fs::symlink_metadata(&self.path)
                .ok()
                .as_ref()
                .map(FileStamp::of)
    }

    /// This stamp comes from the status call before the read, while the tier records
    /// the stamp of the file it holds. They differ for a dangling link, for a
    /// link whose target carries the cached mtime, for a file created or
    /// removed between the two calls, and for a directory exchanged under the
    /// path between the two calls, so the memo is keyed only on the file whose
    /// contents it holds.
    fn describes(&self, tier: &TierConfig) -> bool {
        !self.error && tier.warning.is_none() && self.stamp == tier.stamp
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

/// The last merge with the identities of every file it read. A load that
/// answers from the tiers it was merged from, by the same identities, is
/// served from it while the guidance override keeps its identity, with its
/// warnings emitted again. The project tier's path
/// lies below its project root, so it also names the root, and that of `checkout` names the checkout's.
#[derive(Debug, Clone)]
struct MergedConfig {
    user: Option<SourceIdentity>,
    project: Option<SourceIdentity>,
    checkout: Option<SourceIdentity>,
    guidance: Option<SourceIdentity>,
    effective: Arc<DaemonConfig>,
    warnings: Vec<String>,
}

impl MergedConfig {
    /// The identities of the tiers come from the load; the guidance
    /// override is stamped here because its path derives from the memoized
    /// user tier.
    fn serves(
        &self,
        user: Option<&SourceIdentity>,
        project: Option<&SourceIdentity>,
        checkout: Option<&SourceIdentity>,
    ) -> bool {
        self.user.as_ref() == user
            && self.project.as_ref() == project
            && self.checkout.as_ref() == checkout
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
            compaction_edits: _,
            memory_enabled: _,
            opt_out_missing: _,
            memory_auto_inject: _,
            memory_numbered_block: _,
            memory_auto_capture: _,
            capture_keeps_to_session: _,
            memory_before_archive: _,
            session_keys: _,
            memory_pasted_text: _,
            source_capture_enabled: _,
            contradiction_candidates_enabled: _,
            transient_tools,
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
            inject_docs: _,
            project_doc_files,
            project_doc_files_refused: _,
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
            + self.project.as_ref().map_or(0, identity)
            + self.checkout.as_ref().map_or(0, identity)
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
            + transient_tools.heap_bytes()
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
    /// Loads user config from the platform path and project config below `project_root`, with what the checkout that holds it turns off.
    /// Warnings go to stderr, behind a line on the user's file where its read changes [`Self::user_line`]. `read` runs with `cache` unlocked, and the user document is admitted ahead of the project read, so a project file that does not answer hides it from no other root; the merge reads the user's guidance override under the lock. A tier that cannot be ordered against the one admitted beside the load is read again ([`Admitted::takes_in`]), and the load answers its last read, with memory off where the file of an opt-out that it or a load beside it had read is gone by then, and without a review where that opt-out was one of the review ([`Self::misses_given_up`]). That ends once the tier's files stand still, and has no bound of its own. For a root that holds no entry it is one reread ([`ConfigCache::unheld_absence`]). Only these loads let a held document stand in for its missing file ([`Admitted::misses_file`]).
    pub fn effective_for_project(
        cache: &Mutex<Self>,
        read: &TierReader,
        project_root: &Path,
    ) -> Arc<DaemonConfig> {
        let (effective, warnings) = Self::load_for_project(cache, read, project_root);
        emit_warnings(warnings);
        effective
    }

    /// [`Self::effective_for_project`] for a look that is taken again and again, also with no session open. It gives its warnings back and writes none: the load of each session does.
    pub(crate) fn load_for_project(
        cache: &Mutex<Self>,
        read: &TierReader,
        project_root: &Path,
    ) -> (Arc<DaemonConfig>, Vec<String>) {
        let (mut load, mut held_user, mut held_project) =
            cache.lock().expect("config mutex").begin_load();
        // Whether the load's last read of a tier missed the file of a held opt-out, whether it missed that of an opt-out that the load or one beside it had read and given up, and the files of both kinds that an earlier read of this load missed or gave up.
        let (mut missing, mut opt_out_gone) = (false, false);
        let (mut missed_before, mut given_up) = (Vec::new(), Vec::new());
        let (mut reviews_off, mut review_off) = (Vec::new(), false);
        let misses = Self::misses_given_up;
        // The user's list for a file that is missing, and the file that was found where an admitted document stands in.
        let (mut kept_list, mut found) = (None, None);
        let user = loop {
            let began = Instant::now();
            let mut user = read(None, &held_user);
            let looked = (began, Instant::now());
            let mut admitting = cache.lock().expect("config mutex");
            let begun = admitting.loads;
            if let Some((_, user)) = &user {
                kept_list = admitting.list_of_a_missing_file(user, looked);
            }
            if let (Some(held), Some((_, user))) = (&mut admitting.admitted_user, &mut user) {
                let read = Arc::clone(user);
                let missed = held.misses_file(user, looked);
                found = (missed && !Arc::ptr_eq(&read, user)).then_some(read);
                if !held.takes_in(load, begun, user) {
                    missed_before.extend(missed.then(|| held.tier.path.clone()));
                    given_up.extend(user.turns_memory_off().then(|| user.path.clone()));
                    (load, held_user, held_project) = admitting.begin_load();
                    continue;
                }
                missing |= missed || missed_before.iter().any(|path| user.misses(path));
                opt_out_gone |= misses(&mut admitting.given_up, &given_up, user, looked);
            }
            let line = admitting.user_line.clone();
            admitting.admit_user(load, user.as_ref());
            if admitting.user_line != line && admitting.routes.is_none() {
                host_runtime::stderr_line(admitting.user_line.clone());
            }
            break user;
        };
        // A root that is reached by a link names the project the link leads to now, so no document of the one it led to before stands for that project's file.
        let project_root = &*memory_store::canonical_root(project_root);
        let held_checkout = Arc::clone(&cache.lock().expect("config mutex").checkout);
        let checkout =
            checkout_root_above(project_root).and_then(|root| read(Some(root), &held_checkout));
        let mut sent_back = false;
        let (mut effective, mut warnings) = loop {
            let began = Instant::now();
            let mut project =
                read_project(read, project_root, &held_project, |path| fs::metadata(path));
            let looked = (began, Instant::now());
            let mut cache = cache.lock().expect("config mutex");
            let (begun, absence) = (cache.loads, cache.unheld_absence);
            let mut admitted = cache.admitted_projects.iter_mut();
            let ordered = match admitted.find(|(root, _)| root == project_root) {
                Some((_, held)) => {
                    let missed = held.misses_file(&mut project.1, looked);
                    let ordered = held.takes_in(load, begun, &project.1);
                    missing |= missed && ordered;
                    missed_before.extend((missed && !ordered).then(|| held.tier.path.clone()));
                    ordered
                }
                None if project.1.is_absent() || project.1.gives_no_object() || load > absence => {
                    true
                }
                None => {
                    if sent_back {
                        // The fence admits nothing under the number 0. The root's next load admits what stands then, and one in flight by now may have read ahead of this one.
                        load = 0;
                        cache.unheld_absence = begun;
                    }
                    std::mem::replace(&mut sent_back, true)
                }
            };
            if !ordered {
                let opt_out = project.1.turns_memory_off();
                given_up.extend(opt_out.then(|| project.1.path.clone()));
                reviews_off.extend(project.1.turns_review_off().then(|| project.1.path.clone()));
                (load, _, held_project) = cache.begin_load();
                continue;
            }
            missing |= missed_before.iter().any(|path| project.1.misses(path));
            opt_out_gone |= misses(&mut cache.given_up, &given_up, &project.1, looked);
            review_off |= misses(&mut cache.reviews_off, &reviews_off, &project.1, looked);
            let absent = project.1.is_absent();
            let mut merged = cache.merge_load(load, user, Some((project_root, project)), checkout);
            if review_off {
                let user = (cache.admitted_user.iter()).find_map(|held| held.tier.value.as_ref());
                let no = serde_json::json!({ "memory_reviewer": { "enabled": false } });
                narrow_review(Arc::make_mut(&mut merged.0), user, Some(&no));
            }
            // An absence that the cache holds orders the loads of its root by its own entry.
            let mut admitted = cache.admitted_projects.iter();
            if absent && !admitted.any(|(root, _)| root == project_root) {
                cache.unheld_absence = begun;
            }
            break merged;
        };
        // The file of an opt-out that a load gave up may be aside for an instant, so the opt-out holds for the loads of that save gap. A whole file in its place or over it is the tier's own, and the load answers that.
        if opt_out_gone && effective.memory_enabled {
            Arc::make_mut(&mut effective).memory_enabled = false;
            missing = true;
        }
        if let Some(found) = found {
            found.lists_tools_in(Arc::make_mut(&mut effective), &mut warnings);
        }
        if let Some(list) = &kept_list {
            Arc::make_mut(&mut effective).transient_tools.add(list);
        }
        if missing || review_off || kept_list.is_some() {
            Arc::make_mut(&mut effective).opt_out_missing = true;
        }
        (effective, warnings)
    }

    /// [`Self::load_for_project`] for a look that a yes follows, over a cache beside the routes' one. A save can have the project's file aside at this instant, so the look is asked to come again ([`DaemonConfig::opt_out_missing`]) where `cache` holds nothing of the root to know that by, at its first look or once other projects have pushed it out, and where the routes hold a no of it that `cache` may not have seen. The routes' cache is asked without a wait, and one that is busy counts as one with a no. No lock of it is held while a file is read.
    pub(crate) fn look(cache: &Mutex<Self>, read: &TierReader, root: &Path) -> Arc<DaemonConfig> {
        let at = memory_store::canonical_root(root);
        let holds = |of: &Self, what: fn(&TierConfig) -> bool| {
            let mut held = of.admitted_projects.iter();
            held.any(|(root, held)| *root == *at && what(&held.tier))
        };
        let no = |tier: &TierConfig| tier.turns_memory_off() || tier.turns_review_off();
        let looks = cache.lock().expect("config mutex");
        let (is_known, routes) = (holds(&looks, |_| true), looks.routes.clone());
        drop(looks);
        let says_no = |of: Arc<Mutex<Self>>| of.try_lock().map_or(true, |of| holds(&of, no));
        let (mut config, _) = Self::load_for_project(cache, read, root);
        if !is_known || routes.is_some_and(says_no) {
            Arc::make_mut(&mut config).opt_out_missing = true;
        }
        config
    }

    /// The list that stands for the user's file, where `read`, whose lookup began and ended at `looked`, misses the file it is of. Any other read leaves its own list for the loads to come, unless a later lookup has seen the file or missed it by then.
    fn list_of_a_missing_file(
        &mut self,
        read: &TierConfig,
        looked: (Instant, Instant),
    ) -> Option<TransientTools> {
        let (began, ended) = looked;
        if let Some(kept) = &mut self.kept_list {
            if read.misses(&kept.path) {
                let upper_age = crate::OPEN_LOAD_BOUND + REMOVAL_WAIT;
                let young = (kept.missed)
                    .filter(|(first, _)| ended.saturating_duration_since(*first) <= upper_age);
                let is_removed = young.is_some_and(|(_, missed)| {
                    began.saturating_duration_since(missed) >= REMOVAL_WAIT
                });
                if !is_removed {
                    if young.is_none() && began > kept.seen {
                        kept.missed = Some(looked);
                    }
                    return Some(kept.tools.clone());
                }
            } else if ended < kept.missed.map_or(kept.seen, |(first, _)| first) {
                return None;
            }
        }
        let tools = read
            .transient_tools()
            .unwrap_or_else(|_| TransientTools::every());
        self.kept_list = (tools != TransientTools::default()).then(|| KeptList {
            path: read.path.clone(),
            tools,
            seen: ended,
            missed: None,
        });
        None
    }

    /// Writes the line on the user's file that a daemon's start owes, unless a route's load wrote one first. It admits nothing: a document admitted at the start would stand in for a file that breaks ahead of the first route.
    pub fn report_user_file(cache: &Mutex<Self>) {
        let read = read_tier(None, &Arc::default());
        let tier = read.map(|(_, tier)| tier).unwrap_or_default();
        let mut cache = cache.lock().expect("config mutex");
        if cache.user_line.is_empty() {
            cache.user_line = tier.user_line(None);
            host_runtime::stderr_line(cache.user_line.clone());
        }
    }

    /// Whether `read`, whose lookup began and ended at `looked`, misses the file of an opt-out that this load gave up, which `given_up` names, or that another load did less than [`REMOVAL_WAIT`] before, which `held` has. Later misses do not extend that wait, and a lookup behind the miss that finds the file with an object in it ends it. A miss of a file that this load gave up is marked here, for the other loads. A lookup that began inside the wait can merge behind it, so a mark is kept for as long as an open can still wait for its load. A load that merged ahead of the one that gave the opt-out up learns nothing of it.
    fn misses_given_up(
        held: &mut Vec<(PathBuf, Instant)>,
        given_up: &[PathBuf],
        read: &TierConfig,
        (began, ended): (Instant, Instant),
    ) -> bool {
        held.retain(|(path, missed)| {
            let whole = read.value.is_some() && !read.gives_no_object();
            let found = began >= *missed && read.path == *path && whole;
            !found
                && ended.saturating_duration_since(*missed) < crate::OPEN_LOAD_BOUND + REMOVAL_WAIT
        });
        let gone = given_up.iter().filter(|path| read.misses(path));
        held.extend(gone.map(|path| (path.clone(), ended)));
        held.iter().any(|(path, missed)| {
            read.misses(path) && began.saturating_duration_since(*missed) < REMOVAL_WAIT
        })
    }

    /// The key is user-tier only, so the merge names no project and its result holds for every
    /// project root. A user tier that the merge cannot resolve gives `false`, whatever was accepted before it, as for
    /// [`Self::pasted_text_enabled`].
    pub fn verifier_enabled<S: AsRef<std::ffi::OsStr> + ?Sized>(
        &mut self,
        xdg_config_home: Option<&S>,
        home: Option<&S>,
    ) -> bool {
        const _: () = assert!(matches!(
            ConfigKey::VerifierEnabled.tier_class(),
            TierClass::UserOnly
        ));
        let effective = self.user_tier(xdg_config_home, home);
        effective.admission == ConfigAdmission::Admitted && effective.verifier_enabled
    }

    /// The configuration the user tier gives alone, which decides every user-tier-only key for every project: the merge names no project. Tier warnings are left to the routes' loads, which report them on every bind.
    pub fn user_tier<S: AsRef<std::ffi::OsStr> + ?Sized>(
        &mut self,
        xdg_config_home: Option<&S>,
        home: Option<&S>,
    ) -> Arc<DaemonConfig> {
        let user = user_config_base_from(xdg_config_home, home).map(discover_user_tier);
        self.effective_of_user(user)
    }

    /// The user's `memory.pasted_text.enabled` as the user tier stands at this call, for capture,
    /// which asks when it freezes plans and when it publishes one
    /// (`memory_capture::UserConsent`). No user file gives the key's default. A user tier the
    /// merge cannot resolve, such as a file that cannot be read or parsed or one it rejects,
    /// gives `false`: the merge keeps the last admitted document in effect for such a tier, and
    /// consent to store verbatim text is not carried over from a file the daemon can no longer
    /// read. The merge memoizes the tier by the identity of its file (path, inode, length, and
    /// change times), so a call costs file status calls while the file is unchanged and reads
    /// the file, bounded as every configuration read, only after it changed.
    pub fn pasted_text_enabled<S: AsRef<std::ffi::OsStr> + ?Sized>(
        &mut self,
        xdg_config_home: Option<&S>,
        home: Option<&S>,
    ) -> bool {
        const _: () = assert!(matches!(
            ConfigKey::MemoryPastedTextEnabled.tier_class(),
            TierClass::UserOnly
        ));
        let effective = self.user_tier(xdg_config_home, home);
        effective.admission == ConfigAdmission::Admitted && effective.memory_pasted_text
    }

    /// [`DaemonConfig::review_reads`] by the user tier as it stands at this call, as the worker goes by it. A tier that the
    /// merge cannot resolve reviews nothing. A key that Eidnara does not know, where it can be a misspelled no to memory, to
    /// the summarizer or to the review itself, leaves open what the user wants, as it does for capture and for a summary.
    pub fn review_reads<S: AsRef<std::ffi::OsStr> + ?Sized>(
        &mut self,
        xdg_config_home: Option<&S>,
        home: Option<&S>,
    ) -> ReviewReads {
        let reads = self.user_tier(xdg_config_home, home).review_reads();
        let is_understood = self.user.value.as_ref().is_none_or(|tier| {
            holds_known_keys(tier) && holds_known_keys_in(tier, "memory_reviewer")
        });
        if is_understood || reads == ReviewReads::Nothing {
            reads
        } else {
            ReviewReads::Unanswered
        }
    }

    /// The daemon-level `contradiction_candidates.enabled`: the user tier's value over the
    /// default, and a yes where the user has the review on; `false` for a tier that the merge cannot
    /// resolve. No project tier is merged: the result is the daemon's own, and a project's no to the
    /// review counts in its routes' loads. Tier warnings are left to these loads, which report them
    /// on every bind.
    pub fn contradiction_candidates_enabled(&mut self) -> bool {
        let user = user_config_base_from(
            std::env::var_os("XDG_CONFIG_HOME").as_deref(),
            std::env::var_os("HOME").as_deref(),
        )
        .map(discover_user_tier);
        self.contradiction_candidates_enabled_from(user)
    }

    fn contradiction_candidates_enabled_from(&mut self, user: Option<SourceIdentity>) -> bool {
        const _: () = assert!(matches!(
            ConfigKey::ContradictionCandidatesEnabled.tier_class(),
            TierClass::UserOnly
        ));
        let effective = self.effective_of_user(user);
        effective.admission == ConfigAdmission::Admitted
            && effective.contradiction_candidates_enabled
    }

    /// What the user's tier gives alone, read as a route's load reads it ([`read_discovered`]). No project's file and none at a checkout's root is looked for.
    fn effective_of_user(&mut self, user_identity: Option<SourceIdentity>) -> Arc<DaemonConfig> {
        let (load, user, _) = self.begin_load();
        let user = user_identity.map(|identity| read_discovered(None, identity, &user));
        self.admit_user(load, user.as_ref());
        self.merge_load(load, user, None, None).0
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

    #[cfg(test)]
    fn effective_for_env(
        &mut self,
        xdg_config_home: Option<&str>,
        home: Option<&str>,
        project_root: &Path,
    ) -> (Arc<DaemonConfig>, Vec<String>) {
        let user = user_config_base_from(xdg_config_home, home).map(discover_user_tier);
        self.effective_from_sources(user, project_root)
    }

    #[cfg(test)]
    fn effective_with_warnings(
        &mut self,
        user_path: Option<&Path>,
        project_root: &Path,
    ) -> (DaemonConfig, Vec<String>) {
        let (effective, warnings) = self.effective_from_sources(
            user_path.map(|path| SourceIdentity::stat(path.to_path_buf()).0),
            project_root,
        );
        (Arc::unwrap_or_clone(effective), warnings)
    }

    #[cfg(test)]
    fn effective_from_sources(
        &mut self,
        user_identity: Option<SourceIdentity>,
        project_root: &Path,
    ) -> (Arc<DaemonConfig>, Vec<String>) {
        let (load, user, project) = self.begin_load();
        let user = user_identity.map(|identity| read_source(None, identity, &user));
        self.admit_user(load, user.as_ref());
        let project = read_project(&read_tier, project_root, &project, |path| {
            fs::metadata(path)
        });
        let checkout = checkout_root_above(project_root)
            .and_then(|root| read_tier(Some(root), &self.checkout));
        self.merge_load(load, user, Some((project_root, project)), checkout)
    }

    /// The load's number, and the user and project tiers it starts from.
    fn begin_load(&mut self) -> (u64, Arc<TierConfig>, Arc<TierConfig>) {
        self.loads += 1;
        (self.loads, self.user.clone(), self.project.clone())
    }

    fn admit_user(&mut self, load: u64, read: Option<&TierRead>) {
        let tier = read.map(|(_, tier)| Arc::clone(tier)).unwrap_or_default();
        let mut rejections = Vec::new();
        if let Some(document) = &tier.value {
            authority_rejections(document, true, &mut rejections);
        }
        let admits =
            (self.admitted_user.as_ref()).is_none_or(|held| held.gives_way_to(load, &tier));
        let refused = tier.warning.is_some() || !rejections.is_empty();
        if admits {
            let held = self.admitted_user.as_ref().filter(|_| refused);
            self.user_line = tier.user_line(held.map(|held| &*held.tier));
        }
        if !refused && admits {
            // The memo of a user file that is rejected or no object answers with the document admitted before this one, and its memory switch and clause go by that document's path. Two edits in one clock tick can share a stamp, so the documents are compared.
            let same = |h: &Admitted| h.tier.path == tier.path && h.tier.value == tier.value;
            if !self.admitted_user.as_ref().is_some_and(same) {
                self.merged = None;
            }
            let at = self.loads;
            let seen = Instant::now();
            self.admitted_user = Some(Admitted {
                load,
                at,
                tier,
                seen,
            });
        }
    }

    /// Tier read failures are reported on every load so a long-running daemon keeps
    /// surfacing a config file it cannot use. A load that [`MergedConfig`] serves
    /// returns the last merge and its warnings;
    /// a merge with a source that could not be read, or that changed within
    /// [`RECENT_CHANGE_MARGIN`], is never memoized, so it is read again. `project` is the bound
    /// root with its tier, and `None` for a load of the user's tier alone, which admits none.
    fn merge_load(
        &mut self,
        load: u64,
        user: Option<TierRead>,
        project: Option<(&Path, TierRead)>,
        checkout: Option<TierRead>,
    ) -> (Arc<DaemonConfig>, Vec<String>) {
        let (user_identity, user_tier) = user.unzip();
        let (project_root, project) = project.unzip();
        let (project_identity, project_tier) = project.unzip();
        let (checkout_identity, checkout_tier) = checkout.unzip();
        let settled_before = std::time::SystemTime::now()
            .checked_sub(RECENT_CHANGE_MARGIN)
            .unwrap_or(std::time::UNIX_EPOCH);
        let user_path = user_identity
            .as_ref()
            .map(|identity| identity.path.as_path());
        // The memo was merged from the held tiers. Two documents can share a stamp, so only a load that answers from each held tier takes it.
        if let Some(merged) = &self.merged
            && (user_tier.iter()).all(|tier| Arc::ptr_eq(tier, &self.user))
            && (project_tier.iter()).all(|tier| Arc::ptr_eq(tier, &self.project))
            && (checkout_tier.iter()).all(|tier| Arc::ptr_eq(tier, &self.checkout))
            && merged.serves(
                user_identity.as_ref(),
                project_identity.as_ref(),
                checkout_identity.as_ref(),
            )
        {
            return (Arc::clone(&merged.effective), merged.warnings.clone());
        }
        self.merged = None;
        self.user = user_tier.unwrap_or(Arc::clone(&self.user));
        // What follows reads the project's tier without asking whether the load has one, so none of an earlier load stays.
        self.project = project_tier.unwrap_or_default();
        self.checkout = checkout_tier.unwrap_or(Arc::clone(&self.checkout));
        let user = user_path.and(self.user.value.clone());
        let project = self.project.value.clone();
        let mut user_rejections: Vec<String> = user_path
            .and(self.user.warning.clone())
            .into_iter()
            .collect();
        let mut key_warnings = Vec::new();
        if let Some(user) = &user {
            authority_rejections(user, true, &mut user_rejections);
            key_warnings.extend(key_warning(user, true, &self.user.shown));
            key_warnings.extend(self.user.repeated_keys.iter().cloned());
            let file = format!("config file {}", self.user.shown);
            key_warnings.extend(wrong_form_warnings(user, "user", &file));
        }
        let mut project_rejections: Vec<String> = self.project.warning.iter().cloned().collect();
        if let Some(project) = &project {
            authority_rejections(project, false, &mut project_rejections);
            key_warnings.extend(key_warning(project, false, &self.project.shown));
            key_warnings.extend(self.project.repeated_keys.iter().cloned());
            // Told once. What is held of such a file is read for its noes alone, and the line can be long.
            if self.project.is_anothers {
                Arc::make_mut(&mut self.project).repeated_keys.clear();
            }
            let file = format!("config file {}", self.project.shown);
            key_warnings.extend(wrong_form_warnings(project, "project", &file));
        }
        let user = if user_rejections.is_empty() {
            user
        } else {
            match &self.admitted_user {
                Some(admitted) => admitted.tier.value.clone(),
                None => user.as_ref().and_then(without_authority_blocks),
            }
        };
        let retained = self
            .admitted_projects
            .iter()
            .position(|(root, _)| Some(root.as_path()) == project_root)
            .and_then(|index| self.admitted_projects.remove(index))
            .map(|(_, project)| project);
        // What each tier's admission holds: a document, or an absence.
        let of = |held: &Admitted| Arc::clone(&held.tier);
        let user_held = self.admitted_user.as_ref().map(of);
        // What counted of a file that others could write stands in for no refused one. It stays held for the save gap.
        let stands_in = |held: &&Admitted| project_rejections.is_empty() || !held.tier.is_anothers;
        let project_held = retained.as_ref().filter(stands_in).map(of);
        let mut but = String::new();
        let mut admits = true;
        let (project, admitted_project) = if project_rejections.is_empty() {
            let (at, tier) = (self.loads, Arc::clone(&self.project));
            let seen = Instant::now();
            let document = (retained.as_ref()).is_some_and(|held| held.tier.value.is_some());
            admits = (document || self.evicted < load)
                && (retained.as_ref()).is_none_or(|held| held.gives_way_to(load, &tier));
            let own = admits.then_some(Admitted {
                load,
                at,
                tier,
                seen,
            });
            (project, own.or(retained))
        } else if let Some(held) = &project_held {
            (held.value.clone(), retained)
        } else {
            let mut settings = project.as_ref().and_then(without_authority_blocks);
            // What others could write stands in for nothing, and a refused file undoes no no of it.
            if let Some(held) = retained.as_ref().filter(|held| held.tier.is_anothers_no()) {
                held.tier.keeps_noes_in(settings.get_or_insert_default());
                let noes = serde_json::json!(held.tier.value);
                but = format!(", but for its earlier no {noes}");
            }
            (settings, retained)
        };
        self.admitted_projects
            .extend(project_root.map(Path::to_path_buf).zip(admitted_project));
        // A no of what others could write is kept past the bound, since nothing else holds it and it is a few words.
        let may_go = |it: &(PathBuf, Admitted)| !it.1.tier.is_anothers_no();
        let held = self.admitted_projects.iter().filter(|it| may_go(it));
        if held.count() > ADMITTED_PROJECT_CAPACITY {
            let mut admitted = self.admitted_projects.iter();
            if let Some(empty) = admitted.position(|(_, held)| held.tier.value.is_none()) {
                if let Some((_, absence)) = self.admitted_projects.remove(empty) {
                    self.unheld_absence = self.unheld_absence.max(absence.at);
                }
            } else if let Some(first) = self.admitted_projects.iter().position(may_go) {
                let (_, evicted) = self.admitted_projects.remove(first).expect("found");
                self.evicted = self.evicted.max(evicted.at);
            }
        }

        let (mut effective, mut warnings) =
            merge_tiers_with_warnings(user.as_ref(), project.as_ref());
        // Its one line stands in place of what the merge says of its keys.
        if self.project.is_anothers && project_rejections.is_empty() {
            (_, warnings) = merge_tiers_with_warnings(user.as_ref(), None);
        }
        warnings.extend(key_warnings);
        // A route goes by these fields alone, so with no earlier version held it takes no grant of candidate rows, of source text or of a review from a user's file that is refused, which the sweep's load refuses too ([`Self::contradiction_candidates_enabled`]). What such a file turns off stays off.
        if !user_rejections.is_empty() && self.admitted_user.is_none() {
            effective.contradiction_candidates_enabled = false;
            effective.source_capture_enabled = false;
            effective.memory_reviewer.enabled = false;
            effective.memory_reviewer.by_user = false;
        }
        let project_searches = (project.as_ref())
            .and_then(|tier| switch_at(tier, ConfigKey::AutoSearchEnabled.pointer()))
            .unwrap_or(false);
        let mut clauses = Vec::new();
        for (name, tier, rejections, held) in [
            ("user", &self.user, &user_rejections, user_held),
            ("project", &self.project, &project_rejections, project_held),
        ] {
            let unread = !rejections.is_empty() && tier.may_hold_an_opt_out(held.as_deref());
            // A project turns the user's search hint on again, whatever the user's file says or hides.
            let searches = name == "user" && project_searches;
            // Another document may stand in for a rejected tier, and it does not undo the tier's own opt-outs.
            if !rejections.is_empty() {
                if let Some(held) = &held
                    && let Some(value) = &held.value
                {
                    let file = format!("an earlier version of config file {}", held.shown);
                    warnings.extend(wrong_form_warnings(value, name, &file));
                }
                let (user, project) = match name {
                    "user" => (tier.value.as_ref(), None),
                    _ => (None, tier.value.as_ref()),
                };
                let (own, _) = merge_tiers_with_warnings(user, project);
                // Not the key alone: a refused file that names a summarizer keeps the cuts of a session that it folds.
                effective.compaction_edits |= own.edits_alone();
                for (key, is_on, switch, follows) in [
                    (
                        ConfigKey::MemoryEnabled,
                        own.memory_enabled,
                        &mut effective.memory_enabled,
                        "; memory is off",
                    ),
                    (
                        ConfigKey::MemoryAutoPromote,
                        own.auto_promote,
                        &mut effective.auto_promote,
                        "",
                    ),
                    (
                        ConfigKey::MemoryAutoCapture,
                        own.memory_auto_capture,
                        &mut effective.memory_auto_capture,
                        "",
                    ),
                    (
                        ConfigKey::AutoSearchEnabled,
                        own.auto_search.enabled || searches,
                        &mut effective.auto_search.enabled,
                        "",
                    ),
                ] {
                    let still_on = !unread || searches && key == ConfigKey::AutoSearchEnabled;
                    *switch &= is_on && still_on;
                    if !is_on {
                        warnings.push(format!(
                            "{} in the rejected {name} tier reads as false and still holds{follows}",
                            key.pointer()
                        ));
                    }
                }
            }
            let whole = tier.warning.is_none() && tier.value.as_ref().is_some_and(Value::is_object);
            let document = held.as_ref().filter(|held| held.value.is_some());
            let file = tier.path.file_name().unwrap_or_default().display();
            // The line on the failed parse says what follows, and it is the one line on such a file.
            if unread && !(tier.is_anothers && tier.warning.is_some()) {
                warnings.push(format!(
                    "the {name} tier ({}) gives no JSON object and may hold an opt-out; memory is off for every session bound before it reads",
                    tier.shown
                ));
            } else if tier.is_anothers && tier.gives_no_object() && tier.warning.is_none() {
                let shown = &tier.shown;
                warnings.push(format!("config file {shown} gives no JSON object; the last version that the user alone could write stays in effect"));
            }
            if rejections.is_empty() {
                continue;
            }
            let but = if name == "project" { &*but } else { "" };
            clauses.push(match (whole, &held) {
                (false, _) if document.is_none() => {
                    format!("no admitted document of the {name} tier is held, so its settings outside memory stand at their defaults{but}")
                }
                (true, None) => format!("no admitted document of the {name} tier is held, so the file applies without its history_summarizer and compaction blocks{but}"),
                _ if unread => {
                    format!("the last admitted document of the {name} tier stays in effect, and no whole version of {file} is held, so a portable binding made under this configuration reaches no memory until it ends")
                }
                _ if tier.warning.is_none() && !whole => {
                    format!("the last admitted document of the {name} tier stays in effect in place of {}", tier.shown)
                }
                _ => format!("the last admitted document of the {name} tier stays in effect"),
            });
        }
        // The user's file as it stands says whether the list can be read. A document that stands in for it adds its tools.
        if user_path.is_some() {
            self.user.lists_tools_in(&mut effective, &mut warnings);
        }
        // An earlier version stands in for a refused file and does not undo that file's own no.
        if !project_rejections.is_empty() {
            narrow_review(&mut effective, user.as_ref(), self.project.value.as_ref());
        }
        // The checkout's root turns memory, capture or the review off and sets nothing else. No earlier object stands in for its file.
        if checkout_identity.is_some() {
            let tier = &self.checkout;
            let (says, _) = merge_tiers_with_warnings(None, tier.value.as_ref());
            let turned_off = if tier.gives_no_object() {
                Some("gives no JSON object and may hold an opt-out; memory is off")
            } else if !says.memory_enabled {
                Some("turns memory.enabled off; memory is off")
            } else {
                (!says.memory_auto_capture).then_some("turns memory.auto_capture off")
            };
            effective.memory_enabled &= says.memory_enabled && !tier.gives_no_object();
            effective.memory_auto_capture &= says.memory_auto_capture;
            // The review is off too where the file gives no object.
            effective.memory_reviewer.enabled &= !tier.gives_no_object();
            narrow_review(&mut effective, user.as_ref(), tier.value.as_ref());
            if let Some(what) = turned_off {
                let file = tier.path.file_name().unwrap_or_default().display();
                warnings.push(format!(
                    ".eidnara/{file} at the root of the checkout that holds the bound project {what}"
                ));
            }
        }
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
        // No review begins beside a project's file that gives no object, and nothing stays on that the review alone turned on.
        if self.project.gives_no_object() {
            let off = serde_json::json!({ "memory_reviewer": { "enabled": false } });
            narrow_review(&mut effective, user.as_ref(), Some(&off));
        }
        // A file of another's that the daemon can read stops no fold.
        if self.project.is_anothers && self.project.gives_no_object() {
            project_rejections.clear();
        }
        let rejections = [user_rejections, project_rejections].concat();
        if !rejections.is_empty() {
            let reason = rejections.join("; ");
            warnings.push(format!(
                "configuration unresolved ({reason}); {}; no session newly takes Eidnara's folding",
                clauses.join("; ")
            ));
            effective.admission = ConfigAdmission::Unresolved { reason };
        }
        // A read failure of any source is retried by the next load, and a
        // source changed within the margin is read again until it settles.
        let sources_read = user_identity
            .as_ref()
            .is_none_or(|identity| identity.describes(&self.user))
            && (project_identity.iter()).all(|identity| identity.describes(&self.project))
            && checkout_identity
                .as_ref()
                .is_none_or(|identity| identity.describes(&self.checkout))
            && guidance
                .as_ref()
                .is_none_or(|identity| identity.stamp.is_some() && identity.stamp == guidance_read);
        let settled = admits
            && (user_identity.is_none() || self.user.settled)
            && (project_identity.is_none() || self.project.settled)
            && (checkout_identity.is_none() || self.checkout.settled)
            && (guidance.iter()).all(|identity| identity.changed_before(settled_before));
        let effective = Arc::new(effective);
        if sources_read && settled {
            let merged = MergedConfig {
                user: user_identity,
                project: project_identity,
                checkout: checkout_identity,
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

/// A CWD-relative fallback would let the untrusted project tree supply user-tier-only keys, so empty and relative values yield no user tier.
fn user_config_base_from<S: AsRef<std::ffi::OsStr> + ?Sized>(
    xdg_config_home: Option<&S>,
    home: Option<&S>,
) -> Option<PathBuf> {
    let absolute = |value: Option<&S>| value.map(PathBuf::from).filter(|path| path.is_absolute());
    if let Some(xdg) = absolute(xdg_config_home) {
        return Some(xdg.join("eidnara/eidnara"));
    }
    Some(absolute(home)?.join(".config/eidnara/eidnara"))
}

/// A project's tier below `base`.
fn discover_tier(base: PathBuf) -> SourceIdentity {
    discover(base, FinalLink::Refused)
}

/// The root of the checkout that holds `project_root`, where it is another directory: the nearest one above with any entry
/// `.git`. A project's root with an entry of its own is a checkout by itself. The plugins find the same directory
/// (`nearestGitAncestor` in `project-identity.ts`), and as for them a link of that name without a target is no entry.
fn checkout_root_above(project_root: &Path) -> Option<&Path> {
    let root = (project_root.ancestors()).find(|above| above.join(".git").exists())?;
    (root != project_root).then_some(root)
}

/// The user's tier below `base`.
fn discover_user_tier(base: PathBuf) -> SourceIdentity {
    discover(base, FinalLink::Followed)
}

/// How far the time that a file system puts on a change can lie behind the clock. The kernel stamps by its last tick.
const STAMPED_BEHIND_MS: i64 = 20;

/// The last change of what a look has read, in milliseconds of the clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Changed {
    /// The time that the file system put on it.
    pub stamped_ms: i64,
    /// By when it was over: a stamp lies up to [`STAMPED_BEHIND_MS`] behind the clock, and one of whole seconds alone up to
    /// a second more.
    pub over_by_ms: i64,
}

impl Changed {
    pub(crate) const NEVER: Self = Self {
        stamped_ms: i64::MIN,
        over_by_ms: i64::MIN,
    };

    /// By the seconds and the nanoseconds of a stamp.
    pub(crate) fn at((seconds, nanoseconds): (i64, i64)) -> Self {
        let stamped_ms = (seconds.saturating_mul(1_000)).saturating_add(nanoseconds / 1_000_000);
        let cut_off_ms = if nanoseconds == 0 { 1_000 } else { 0 };
        Self {
            stamped_ms,
            over_by_ms: stamped_ms.saturating_add(cut_off_ms + STAMPED_BEHIND_MS),
        }
    }

    fn max(self, other: Self) -> Self {
        Self {
            stamped_ms: self.stamped_ms.max(other.stamped_ms),
            over_by_ms: self.over_by_ms.max(other.over_by_ms),
        }
    }
}

/// What the user's own file says of capture when it is asked. `in_jsonc` tells `eidnara.jsonc` from `eidnara.json`, which
/// counts only where the other does not stand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureSetting {
    /// `changed` is the last change of what says so ([`last_change`]), and `models` are those that the same reading names.
    Yes {
        in_jsonc: bool,
        changed: Changed,
        models: CaptureModels,
    },
    /// `unread` says that the file gives no object, holds a key that nobody knows where a no would stand, or stands under a
    /// configuration home with a [`home_fault`], so that nobody can know what the user wants.
    No { in_jsonc: bool, unread: bool },
}

/// The last change of what was read at `path`: of the file, whose `stamp` it is, or of a link on the way to it, whichever
/// is the later. A file that is renamed gets a new time by that. What shows nothing: a file that is gone, a directory or
/// a disk that takes the place of another, and a link that another link leads through. Nor does the return of a directory
/// from which `path` goes up with `..`, and the file can be edited while that is away. So such a path shows no stamp, and
/// what comes on there behind a no came on at the look. By when the change was over is told there too. `None` where a part
/// of the path cannot be looked up, since a link can stand there.
fn last_change(path: &Path, stamp: Option<&FileStamp>) -> Option<Changed> {
    let mut changed = stamp.map_or(Changed::NEVER, |stamp| Changed::at(stamp.ctime));
    for entry in path.ancestors() {
        match fs::symlink_metadata(entry) {
            Ok(found) if found.is_symlink() => {
                changed = changed.max(Changed::at(FileStamp::of(&found).ctime));
            }
            Err(error) if error.kind() != io::ErrorKind::NotFound => return None,
            _ => {}
        }
    }
    if (path.components()).any(|part| part == std::path::Component::ParentDir) {
        changed.stamped_ms = Changed::NEVER.stamped_ms;
    }
    Some(changed)
}

/// How often a look reads the user's file where it is changed meanwhile, until it gives no answer.
const READINGS_UNTIL_STILL: usize = 3;

/// What stands at the two names of the user's file, `base` with either extension, and at each part of the way to them: of a
/// file and of a link the stamp, of a directory which one it is, and how a lookup failed where it did.
fn on_the_way(base: &Path) -> impl PartialEq {
    let names = ["jsonc", "json"].map(|extension| base.with_extension(extension));
    let entries = names.iter().map(PathBuf::as_path).chain(base.ancestors());
    let found = (names.iter().map(fs::metadata)).chain(entries.map(fs::symlink_metadata));
    let stamps = found.map(|found| {
        let found = found.map_err(|error| error.kind())?;
        let stamp = FileStamp::of(&found);
        Ok((stamp.dev, stamp.ino, (!found.is_dir()).then_some(stamp)))
    });
    stamps.collect::<Vec<Result<_, io::ErrorKind>>>()
}

/// The user's consent to capture as the user's own file says it at the moment, for a session that is open: a route
/// keeps the configuration of its bind, and the user can have turned capture off or taken a provider out since. It reads
/// that file alone. No document that was admitted earlier stands in for it, no project's file is looked for, and what the
/// route's project restricts holds by its bind.
#[derive(Default)]
pub struct CaptureConsent {
    held: Arc<TierConfig>,
}

impl CaptureConsent {
    /// No file is a yes, by the defaults, but where the configuration home has a [`home_fault`]: there no file is read
    /// and the answer is a no. A file that gives no object is a no, and so is one that holds `enabled`,
    /// `memory.enabled`, `memory.auto_promote` or `memory.auto_capture` as anything but a literal true, whatever else is
    /// wrong with it. A file whose top, `memory` or `history_summarizer` holds a key that Eidnara does not know can be a
    /// misspelled no, so it says no more than one that gives no object. A plugin reads `enabled` as it starts, so one that
    /// runs asks on behind it. A yes holds the models that the same reading of the file names, whatever else is wrong with it,
    /// and no file names none. An unchanged file costs status calls and no read. `None` where the file cannot be told from a
    /// changed one: a yes counts from the last change of the file, so the two have to be of one version.
    pub fn says<S: AsRef<std::ffi::OsStr> + ?Sized>(
        &mut self,
        xdg_config_home: Option<&S>,
        home: Option<&S>,
    ) -> Option<CaptureSetting> {
        let base = user_config_base_from(xdg_config_home, home);
        self.says_until_still(base.as_deref(), || {})
    }

    /// What the first reading says that found the file still, of [`READINGS_UNTIL_STILL`] at the most, and no answer where
    /// each of them met a change. `then` runs behind each reading.
    fn says_until_still(&mut self, base: Option<&Path>, then: impl Fn()) -> Option<CaptureSetting> {
        (0..READINGS_UNTIL_STILL).find_map(|_| self.says_once(base, &then))
    }

    /// What the file says by one reading, unless something on the way to it changed ahead of the end of it. A no that the
    /// file states holds whatever changed: it bears no time of the file. A file that gives no object can be one that is
    /// being written. `then` runs behind the reading.
    fn says_once(&mut self, base: Option<&Path>, then: impl FnOnce()) -> Option<CaptureSetting> {
        let way = || base.map(on_the_way);
        let before = way();
        let setting = self.says_by_one_reading(base)?;
        then();
        let is_no = matches!(setting, CaptureSetting::No { unread: false, .. });
        (is_no || before == way()).then_some(setting)
    }

    fn says_by_one_reading(&mut self, base: Option<&Path>) -> Option<CaptureSetting> {
        const KEYS: [ConfigKey; 3] = [
            ConfigKey::MemoryEnabled,
            ConfigKey::MemoryAutoPromote,
            ConfigKey::MemoryAutoCapture,
        ];
        let Some(base) = base else {
            // With no place for a file there was never another answer.
            return Some(CaptureSetting::Yes {
                in_jsonc: true,
                changed: Changed::NEVER,
                models: CaptureModels::of(&DaemonConfig::default()),
            });
        };
        let read;
        (read, self.held) = read_discovered(None, discover_user_tier(base.into()), &self.held);
        let in_jsonc = read.path.extension() == Some("jsonc".as_ref());
        let is_yes = |value: &Value| value.as_bool() == Some(true);
        let tier = self.held.value.as_ref();
        let holds_a_no = tier.is_some_and(|tier| {
            let mut keys = KEYS.iter().map(|key| tier.pointer(key.pointer()));
            !(tier.get("enabled").is_none_or(is_yes)
                && tier.get("memory").is_none_or(Value::is_object)
                && keys.all(|value| value.is_none_or(is_yes)))
        });
        let is_understood = match tier {
            Some(tier) => tier.is_object() && holds_known_keys(tier),
            None => self.held.warning.is_none(),
        };
        if holds_a_no || !is_understood {
            let unread = !holds_a_no;
            return Some(CaptureSetting::No { in_jsonc, unread });
        }
        // The stamp of the bytes that say yes, and not one that the path shows by now. A file that is gone has none.
        let changed = last_change(&read.path, self.held.stamp.as_ref())?;
        let models = if tier.is_some_and(turns_summarizer_off) {
            CaptureModels::SummarizerOff
        } else {
            CaptureModels::of(&merge_tiers_with_warnings(tier, None).0)
        };
        Some(CaptureSetting::Yes {
            in_jsonc,
            changed,
            models,
        })
    }

    /// The word on summaries of the file that the last look ([`Self::says`]) has read. No file is a yes, but under a home with a
    /// [`home_fault`]. A key that Eidnara does not know can be a no by another name here as it can for capture.
    pub fn summaries(&self) -> SummaryWord {
        match &self.held.value {
            // What stands as the value then is the opt-out of the file beside it alone.
            _ if self.held.warning.is_some() => SummaryWord::Unread,
            Some(tier) if !tier.is_object() => SummaryWord::Unread,
            // The product's own switch, ahead of the ones for a part of it. Anything but a literal true is a no.
            Some(tier) if tier.get("enabled").is_some_and(|enabled| enabled != true) => {
                SummaryWord::EidnaraOff
            }
            Some(tier) if turns_summarizer_off(tier) => SummaryWord::SummarizerOff,
            Some(tier) if turns_compaction_off(tier) => SummaryWord::CompactionOff,
            Some(tier) if !holds_known_keys(tier) || !holds_known_keys_in(tier, "compaction") => {
                SummaryWord::Unread
            }
            _ => SummaryWord::Yes,
        }
    }
}

/// Whether the user's own file lets Eidnara make a new summary at the moment. A session keeps the summaries that it has in
/// each case.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SummaryWord {
    /// The file gives no object or none in time, holds a key that Eidnara does not know, or stands under a configuration home
    /// with a [`home_fault`], so nobody can know what the user wants. A later request asks again.
    #[default]
    Unread,
    /// `enabled` at the top is no literal true.
    EidnaraOff,
    /// `history_summarizer.disable` is no literal false.
    SummarizerOff,
    /// `compaction.enabled` is no literal true.
    CompactionOff,
    Yes,
}

impl SummaryWord {
    /// Why no summary is made, as `no_fire` names it; `None` for a yes.
    pub(crate) fn no_fire(self) -> Option<&'static str> {
        match self {
            Self::Unread => Some("config_unread"),
            Self::EidnaraOff => Some("eidnara_off"),
            Self::SummarizerOff => Some("no_models"),
            Self::CompactionOff => Some("compaction_off"),
            Self::Yes => None,
        }
    }
}

/// The models that the user's own file names at the moment, by what capture may give them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureModels {
    /// The summarizer chain, the switches and the model of the statement reading, and the models of the reviewer where
    /// that is on. The last read no message of capture's.
    Named {
        chain: Arc<[String]>,
        reading: StatementReadingConfig,
        reviewers: Vec<String>,
    },
    /// None, and no model of a contract host's either: the user has turned the summarizer off, which ends each use of a
    /// model. A file that only names no chain leaves such a host its own.
    SummarizerOff,
    /// Each one, for a handler whose configuration a test fixes.
    #[cfg(test)]
    Any,
}

impl CaptureModels {
    fn of(config: &DaemonConfig) -> Self {
        let (reading, reviewer) = (&config.statement_reading, &config.memory_reviewer);
        let reviewers = [
            &reviewer.model,
            &reviewer.stage1_model,
            &reviewer.classifier,
        ];
        let reviewers = reviewers.into_iter().flatten().filter(|_| reviewer.by_user);
        Self::Named {
            chain: config.model_chain.clone().into(),
            reading: reading.clone(),
            reviewers: reviewers.cloned().collect(),
        }
    }

    /// [`DaemonConfig::asks_under_other_keys`] for these models.
    fn are_asked_under_other_keys(&self, harness: &str, differences: &RouteDifferences) -> bool {
        let differs = CredentialDifference::Differs;
        let (credentials, addresses) = (&differences.credentials, &differences.addresses);
        let differs_anywhere = || {
            credentials.values().any(|found| *found == differs)
                || (addresses.values()).any(|found| *found == AddressDifference::Differs)
        };
        match self {
            Self::Named {
                chain,
                reading,
                reviewers,
            } => {
                let reader = reading.model.iter().filter(|_| reading.enabled);
                let models = chain.iter().chain(reader).chain(reviewers);
                (chain.is_empty() && differs_anywhere())
                    || any_counts(models.map(String::as_str), harness, |provider| {
                        credentials.get(provider) == Some(&differs)
                            || addresses.contains_key(provider)
                    })
            }
            Self::SummarizerOff => differs_anywhere(),
            #[cfg(test)]
            Self::Any => false,
        }
    }

    /// Whether no text of a session with `keys` may wait for these models.
    pub(crate) fn hold_back(&self, keys: &SessionKeys) -> bool {
        #[cfg(test)]
        if *self == Self::Any {
            return keys.held;
        }
        self.are_asked_under_other_keys(&keys.harness, &keys.differences)
    }

    /// Whether a contract host may take the memories out of messages with a model of its own.
    pub(crate) fn permit_a_hosts_own(&self) -> bool {
        *self != Self::SummarizerOff
    }

    /// Whether `model` may take the memories out of messages and judge the stored ones.
    pub(crate) fn permits(&self, model: &str) -> bool {
        match self {
            Self::Named { chain, .. } => chain.iter().any(|named| named == model),
            Self::SummarizerOff => false,
            #[cfg(test)]
            Self::Any => true,
        }
    }

    /// Whether the statement reading is on, and whether the change reading behind it is.
    pub(crate) fn readings(&self) -> (bool, bool) {
        match self {
            Self::Named { reading, .. } => (reading.enabled, reading.enabled && reading.changes),
            Self::SummarizerOff => (false, false),
            #[cfg(test)]
            Self::Any => (true, true),
        }
    }

    /// Whether `model` may be asked what a message states and what that changes, which nobody is while the reading is
    /// off. The user can have named one for this alone.
    pub(crate) fn permits_reading(&self, model: &str) -> bool {
        let is_reader =
            matches!(self, Self::Named { reading, .. } if reading.model.as_deref() == Some(model));
        self.readings().0 && (is_reader || self.permits(model))
    }
}

/// The first of `.jsonc` and `.json` at which a file or a link without a target stands, whether or not it reads. A
/// `.jsonc` whose lookup fails otherwise, as a project's link, is passed by, and [`read_discovered`] looks at it again.
/// `base` ends in a name without an extension, so appending `.jsonc` names the same path as `with_extension("jsonc")`.
fn discover(base: PathBuf, link: FinalLink) -> SourceIdentity {
    let mut jsonc = base.into_os_string();
    jsonc.push(".jsonc");
    let (jsonc, stands) = SourceIdentity::looked_up(jsonc.into(), link);
    if stands {
        return jsonc;
    }
    let (json, stands) = SourceIdentity::looked_up(jsonc.path.with_extension("json"), link);
    let chosen = stands || (json.error && !jsonc.error);
    if chosen { json } else { jsonc }
}

/// Whether a look that found nothing at `path` ended at a link without a target: at `path` itself, or at a directory
/// above it. An opt-out can lie behind that link, on a disk that is not mounted for one, so the file does not count as
/// missing. Neither does it where a part of the path cannot be looked up, since such a link can stand there.
fn leads_nowhere(path: &Path) -> bool {
    path.ancestors()
        .map(|entry| (entry, fs::symlink_metadata(entry)))
        .find(|(_, found)| !matches!(found, Err(error) if error.kind() == io::ErrorKind::NotFound))
        .is_some_and(|(entry, found)| {
            found.map_or(true, |found| {
                found.is_symlink() && fs::metadata(entry).is_err()
            })
        })
}

/// Largest config tier file read. A project controls its own `.eidnara`
/// directory, so the read is bounded before the daemon allocates for it.
const MAX_CONFIG_TIER_BYTES: u64 = 1 << 20;

/// Largest guidance override file read; the same order as a config tier.
const MAX_GUIDANCE_OVERRIDE_BYTES: u64 = 1 << 20;

/// Reads at most `MAX_CONFIG_TIER_BYTES` from `path`; a longer file is an
/// `InvalidData` error and reports as a tier that could not be read, not as absent.
fn read_bounded_config(path: &Path, link: FinalLink) -> io::Result<(String, FileStamp)> {
    let (bytes, stamp) = read_bounded_file(path, MAX_CONFIG_TIER_BYTES, link)?;
    let text = String::from_utf8(bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok((text, stamp))
}

/// Reads at most `limit` bytes from `path` and returns them with the stamp of
/// the opened file; a longer file is `InvalidData`. The bound is enforced on
/// bytes read, not on a size sampled beforehand, so a file growing under the
/// read cannot exceed it.
fn read_bounded_file(path: &Path, limit: u64, link: FinalLink) -> io::Result<(Vec<u8>, FileStamp)> {
    use std::io::Read;

    // A FIFO or device at a project-controlled path would block the open or
    // the read, and with it the load; `NONBLOCK` keeps the open from
    // waiting on a writer and the descriptor's own type settles what was
    // reached before any byte is read.
    let nofollow = match link {
        FinalLink::Followed => rustix::fs::OFlags::empty(),
        FinalLink::Refused => rustix::fs::OFlags::NOFOLLOW,
    };
    let file: fs::File = rustix::fs::open(
        path,
        rustix::fs::OFlags::RDONLY
            | nofollow
            | rustix::fs::OFlags::NONBLOCK
            | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    )
    .map_err(io::Error::from)?
    .into();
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

/// Whether a failed tier read reads as a missing tier: the open reports `NotFound` at no link that [`leads_nowhere`], or the `NOFOLLOW` open reports `ELOOP` for a link that is gone by now. Every other failure sets `warning`, and a tier holding a warning is read again at each lookup.
fn reads_as_missing(error: &io::Error, path: &Path) -> bool {
    let is_link_gone = || {
        error.raw_os_error() == Some(libc::ELOOP)
            && fs::symlink_metadata(path).is_err_and(|gone| gone.kind() == io::ErrorKind::NotFound)
    };
    (error.kind() == io::ErrorKind::NotFound || is_link_gone()) && !leads_nowhere(path)
}

/// The daemon's [`TierReader`].
pub fn read_tier(project_root: Option<&Path>, held: &Arc<TierConfig>) -> Option<TierRead> {
    let identity = match project_root {
        Some(root) => discover_tier(root.join(".eidnara/eidnara")),
        None => discover_user_tier(user_config_base_from(
            std::env::var_os("XDG_CONFIG_HOME").as_deref(),
            std::env::var_os("HOME").as_deref(),
        )?),
    };
    Some(read_discovered(project_root, identity, held))
}

/// The route's own project tier, or what counts of its file where another account can write that ([`TierConfig::noes_alone`]).
/// One that gives no object is marked alone, so that it stops no fold. A file that could not be read has no stamp, and is
/// refused whoever could write it. Every load looks at the root and at `.eidnara` anew, since a held tier goes by the file's
/// own stamp, which no change of a mode above the file moves. `status` gives that of a directory, behind a link too.
fn read_project(
    read: &TierReader,
    root: &Path,
    held: &Arc<TierConfig>,
    status: impl Fn(&Path) -> io::Result<fs::Metadata>,
) -> TierRead {
    use rustix::process::{getegid, geteuid};
    let (identity, mut tier) = read(Some(root), held).expect("a project has a tier");
    let user = (geteuid().as_raw(), getegid().as_raw());
    let is_own = |found: &FileStamp| is_users_alone(found.mode, found.owner, user);
    let is_own_directory = |path: &Path| status(path).is_ok_and(|it| is_own(&FileStamp::of(&it)));
    let counts_whole = tier.stamp.as_ref().is_none_or(|file| {
        is_own_directory(root) && is_own_directory(&root.join(".eidnara")) && is_own(file)
    });
    if !counts_whole {
        if !tier.gives_no_object() {
            tier = Arc::new(tier.noes_alone());
        }
        // The next load reads the file again, since a held tier tells nothing of the directories above it.
        let tier = Arc::make_mut(&mut tier);
        (tier.is_anothers, tier.settled) = (true, false);
    }
    (identity, tier)
}

/// Whether an entry of the file system is the user's and no other account can write it, by its owner and its mode. `owner`
/// and `user` are a user id and a group id each. What root owns is not the user's. The sticky bit excuses nothing, since it
/// lets others put a file beside one's own. `isUsersAlone` in
/// `packages/opencode-plugin/src/config/project-security.ts` is the same rule, and `users-own-vectors.json` holds the cases
/// of both.
fn is_users_alone(mode: u32, owner: (u32, u32), user: (u32, u32)) -> bool {
    owner.0 == user.0 && lease::others_cannot_rename(mode & 0o777, owner, user, false)
}

/// A reader of the tiers that finds the user's own under `config_home` in place of the environment's, so a test that needs
/// one changes no environment that another thread reads.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn tiers_with_the_users_in(config_home: &Path) -> Arc<TierReader> {
    let base = config_home.join("eidnara/eidnara");
    Arc::new(move |project_root, held| match project_root {
        Some(_) => read_tier(project_root, held),
        None => Some(read_discovered(
            None,
            discover_user_tier(base.clone()),
            held,
        )),
    })
}

/// The tier for a load whose file discovery found at `identity`. [`discover_tier`] or [`discover_user_tier`] takes a file it cannot look up for absent, and looks at the `eidnara.json` only where it finds no `eidnara.jsonc`. So the file it did not name is the tier's where that file is the `eidnara.jsonc`, or where the named one is gone at its read, unless it is known to be absent, which a link without a target is not; its read then reports a failed lookup. Of the `eidnara.json` beside an `eidnara.jsonc` that could not be looked up, a `false` of `memory.enabled` still holds and nothing else, so that no route loses the opt-out.
fn read_discovered(
    project_root: Option<&Path>,
    identity: SourceIdentity,
    held: &Arc<TierConfig>,
) -> TierRead {
    let mut read = read_source(project_root, identity, held);
    let named = read.0.path.extension() == Some("jsonc".as_ref());
    let other = (read.0.path).with_extension(if named { "json" } else { "jsonc" });
    if !named || read.1.is_absent() {
        let link = project_root.map_or(FinalLink::Followed, |_| FinalLink::Refused);
        let (other, stands) = SourceIdentity::looked_up(other, link);
        let other = (stands || other.error).then(|| read_source(project_root, other, held));
        if let Some(other) = other.filter(|other| !other.1.is_absent()) {
            let off = read.1.turns_memory_off();
            read = other;
            if off && read.1.value.is_none() {
                let off = serde_json::json!({ "memory": { "enabled": false } });
                Arc::make_mut(&mut read.1).value = Some(off);
            }
        }
    }
    // The directory from which the home goes up can go away behind the look at it, and then neither name is found.
    if project_root.is_none() && read.1.is_absent() && home_fault(&read.0.path).is_some() {
        read = read_source(None, read.0, held);
    }
    read
}

/// Why the user's file at `path` is not read, and what ends that; `None` where it is. A harness hands its daemon a home
/// whose name is no UTF-8 with U+FFFD in the place of the bytes, which names another directory, and the plugins read no
/// file under a home that goes up with `..` from a directory that is not there (`homeFault` in `config-paths.ts`). The
/// open names the cause where that directory is there and cannot be followed.
fn home_fault(path: &Path) -> Option<&'static str> {
    if path
        .as_os_str()
        .as_encoded_bytes()
        .windows(3)
        .any(|bytes| bytes == "\u{fffd}".as_bytes())
    {
        return Some("the name of the configuration home is not UTF-8; memory is off until it is");
    }
    let upwards = path.ancestors().find(|above| above.ends_with(".."))?;
    let found = fs::metadata(upwards);
    found.is_err_and(|error| error.kind() == io::ErrorKind::NotFound).then_some(
        "the path of the configuration home goes up with `..` from a directory that is not there; memory is off until that directory exists or the `..` is gone, unless an earlier version of the file that this daemon accepted stands in for it",
    )
}

/// Serves `held` for status calls alone when it holds the settled file at `identity`. The file is a project's where `project_root` is given, and the user's for `None`. A user's file with a [`home_fault`] is a failed read, also where the one held is that of a missing file.
fn read_source(
    project_root: Option<&Path>,
    identity: SourceIdentity,
    held: &Arc<TierConfig>,
) -> TierRead {
    if project_root.is_none()
        && let Some(why) = home_fault(&identity.path)
    {
        let shown = identity.path.display().to_string();
        let tier = TierConfig {
            path: identity.path.clone(),
            warning: Some(format!("config file {shown} was not read: {why}")),
            shown,
            ..TierConfig::default()
        };
        return (identity, Arc::new(tier));
    }
    if held.path == identity.path && held.settled && identity.describes(held) {
        return (identity, Arc::clone(held));
    }
    let mut tier = TierConfig::default();
    let path = &identity.path;
    if project_root.is_some() {
        let file = path.file_name().unwrap_or_default();
        let shown = format_args!(".eidnara/{} of the bound project", file.display());
        read_tier_cached(&mut tier, path, FinalLink::Refused, shown);
    } else {
        read_tier_cached(&mut tier, path, FinalLink::Followed, path.display());
    }
    // An attribute change of a file, or a rename over it, moves its change time and not its document. So where the opened file differs from what the path showed ahead of the open in the change time alone, the time the path showed orders the document.
    if let (Some(shown), Some(read)) = (&identity.stamp, &mut tier.stamp)
        && (shown.dev, shown.ino, shown.len, shown.mtime)
            == (read.dev, read.ino, read.len, read.mtime)
    {
        read.ctime = shown.ctime;
    }
    (identity, Arc::new(tier))
}

/// `shown` names the file in a warning. The daemon's log keeps a warning past the binding, so a project's file is shown without the directory, which the client sent.
fn read_tier_cached(
    cache: &mut TierConfig,
    path: &Path,
    link: FinalLink,
    shown: impl std::fmt::Display,
) -> Option<Value> {
    let (identity, _) = SourceIdentity::looked_up(path.to_path_buf(), link);
    let settled = SystemTime::now() - RECENT_CHANGE_MARGIN;
    if cache.path == path && cache.settled && identity.describes(cache) {
        return cache.value.clone();
    }
    cache.path = path.to_path_buf();
    cache.shown = shown.to_string();
    cache.repeated_keys.clear();
    (cache.value, cache.stamp, cache.warning) = match read_bounded_config(path, link) {
        Ok((raw, stamp)) => match parse_tier(&strip_jsonc(&raw)) {
            Ok(TierDocument(value, repeated)) => {
                let told = |key: String| {
                    format!(
                        "config file {shown}: {key} stands more than once. Only the last one counts, and nothing of the others does."
                    )
                };
                cache.repeated_keys = repeated.into_iter().map(told).collect();
                (Some(value), Some(stamp), None)
            }
            Err(error) => (
                None,
                Some(stamp),
                Some(format!(
                    "config file {shown} is not valid JSONC ({error}); {REFUSED_FILE}"
                )),
            ),
        },
        Err(error) if reads_as_missing(&error, path) => (None, None, None),
        Err(error) => (
            None,
            None,
            Some(format!(
                "config file {shown} could not be read ({error}); {REFUSED_FILE}"
            )),
        ),
    };
    cache.settled = cache.stamp == identity.stamp && identity.changed_before(settled);
    cache.value.clone()
}

/// What follows for memory where a tier's file cannot be read whole.
const REFUSED_FILE: &str = "it turns memory off for every session that starts before it reads, unless an earlier version that this daemon accepted stands in for it";

#[cfg(test)]
fn merge_tiers(user: Option<&Value>, project: Option<&Value>) -> DaemonConfig {
    let (cfg, warnings) = merge_tiers_with_warnings(user, project);
    emit_warnings(warnings);
    cfg
}

fn emit_warnings(warnings: Vec<String>) {
    for warning in warnings {
        host_runtime::stderr_line(format!("daemon: config warning: {warning}"));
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
                "prompt_surface.guidance_override_path could not be read ({error}); using built-in guidance."
            ));
            return None;
        }
    };
    if !metadata.is_file() {
        warnings.push(
            "prompt_surface.guidance_override_path is not a file; using built-in guidance."
                .to_owned(),
        );
        return None;
    }

    if metadata.len() > MAX_GUIDANCE_OVERRIDE_BYTES {
        warnings.push(format!(
            "prompt_surface.guidance_override_path exceeds {MAX_GUIDANCE_OVERRIDE_BYTES} bytes; using built-in guidance."
        ));
        return None;
    }
    let (bytes, stamp) = match read_bounded_file(
        path,
        MAX_GUIDANCE_OVERRIDE_BYTES,
        FinalLink::Refused,
    ) {
        Ok(read) => read,
        Err(error) => {
            warnings.push(format!(
                "prompt_surface.guidance_override_path could not be read ({error}); using built-in guidance."
            ));
            return None;
        }
    };
    let content = String::from_utf8_lossy(&bytes).into_owned();
    if content.trim().is_empty() {
        warnings.push(
            "prompt_surface.guidance_override_path is empty; using built-in guidance.".to_owned(),
        );
        return None;
    }

    let markers = guidance_marker_count(&content);
    if markers != 1 {
        warnings.push(format!(
            "prompt_surface.guidance_override_path must contain exactly one {:?} section marker; found {markers}. Using built-in guidance.",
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
    /// a warning that ends with `refusal`.
    ProjectRaiseOnly {
        tighter: fn(&DaemonConfig, &DaemonConfig) -> bool,
        refusal: &'static str,
    },
}

/// Every JSON pointer the tier merge reads. A key is read by `apply_key` and
/// classified by `tier_class`; both matches are exhaustive, so a variant added
/// without a read or a classification does not compile. The further keys of the two memory
/// switches are no pointers and have no variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigKey {
    HistorySummarizerModuleModel,
    HistorySummarizerModuleFallbackModels,
    HistorySummarizerModel,
    HistorySummarizerFallbackModels,
    HistorySummarizerDisable,
    ExecuteThresholdPercentage,
    CompactionEnabled,
    CompactionEdits,
    MemoryEnabled,
    MemoryAutoInjectEnabled,
    MemoryAutoCapture,
    MemoryPastedTextEnabled,
    SourceCaptureEnabled,
    ContradictionCandidatesEnabled,
    RetentionTransientTools,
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
    MemoryAutoPromote,
    HistorySummarizerContextLimitTokens,
    SmartDrops,
    ProjectDocsFiles,
    TemporalAwareness,
    PromptSurfaceGuidanceOverridePath,
    CacheTtl,
}

impl ConfigKey {
    /// Application order. Within a tier, `HistorySummarizerModel` and
    /// `HistorySummarizerFallbackModels` defer to a literal
    /// `HistorySummarizerModuleModel` string. `HistorySummarizerDisable`
    /// empties the chain that the four keys ahead of it made.
    pub const ALL: &'static [Self] = &[
        Self::HistorySummarizerModuleModel,
        Self::HistorySummarizerModuleFallbackModels,
        Self::HistorySummarizerModel,
        Self::HistorySummarizerFallbackModels,
        Self::HistorySummarizerDisable,
        Self::ExecuteThresholdPercentage,
        Self::CompactionEnabled,
        Self::CompactionEdits,
        Self::MemoryEnabled,
        Self::MemoryAutoInjectEnabled,
        Self::MemoryAutoCapture,
        Self::MemoryPastedTextEnabled,
        Self::SourceCaptureEnabled,
        Self::ContradictionCandidatesEnabled,
        Self::RetentionTransientTools,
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
        Self::MemoryAutoPromote,
        Self::HistorySummarizerContextLimitTokens,
        Self::SmartDrops,
        Self::ProjectDocsFiles,
        Self::TemporalAwareness,
        Self::PromptSurfaceGuidanceOverridePath,
        Self::CacheTtl,
    ];

    /// Writes `word` at this key of `tier`, in the place of what is no block on the way to it.
    fn put(self, tier: &mut Value, word: Value) {
        let names = self.pointer().split('/').skip(1);
        *names.fold(tier, |at, name| {
            if !at.is_object() {
                *at = serde_json::json!({});
            }
            &mut at[name]
        }) = word;
    }

    pub const fn pointer(self) -> &'static str {
        match self {
            Self::HistorySummarizerModuleModel => "/history_summarizer/module_model",
            Self::HistorySummarizerModuleFallbackModels => {
                "/history_summarizer/module_fallback_models"
            }
            Self::HistorySummarizerModel => "/history_summarizer/model",
            Self::HistorySummarizerFallbackModels => "/history_summarizer/fallback_models",
            Self::HistorySummarizerDisable => "/history_summarizer/disable",
            Self::ExecuteThresholdPercentage => "/execute_threshold_percentage",
            Self::CompactionEnabled => "/compaction/enabled",
            Self::CompactionEdits => "/compaction/edits",
            Self::MemoryEnabled => "/memory/enabled",
            Self::MemoryAutoInjectEnabled => "/memory/auto_inject/enabled",
            Self::MemoryAutoCapture => "/memory/auto_capture",
            Self::MemoryPastedTextEnabled => "/memory/pasted_text/enabled",
            Self::SourceCaptureEnabled => "/source_capture/enabled",
            Self::ContradictionCandidatesEnabled => "/contradiction_candidates/enabled",
            Self::RetentionTransientTools => "/retention/transient_tools",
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
            Self::MemoryAutoPromote => "/memory/auto_promote",
            Self::HistorySummarizerContextLimitTokens => "/history_summarizer/context_limit_tokens",
            Self::SmartDrops => "/smart_drops",
            Self::ProjectDocsFiles => "/project_docs/files",
            Self::TemporalAwareness => "/temporal_awareness",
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
            | Self::HistorySummarizerDisable
            | Self::MemoryInjectionBudgetTokens
            | Self::HistorySummarizerContextLimitTokens
            | Self::MemoryEnabled
            | Self::MemoryAutoPromote
            | Self::ProjectDocsFiles
            | Self::MemoryAutoCapture
            | Self::MemoryPastedTextEnabled
            | Self::SourceCaptureEnabled
            | Self::ContradictionCandidatesEnabled
            | Self::RetentionTransientTools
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
            | Self::CompactionEdits
            | Self::MemoryAutoInjectEnabled
            | Self::AutoSearchEnabled
            | Self::AutoSearchScoreThreshold
            | Self::AutoSearchMinPromptChars
            | Self::TerseTextCompressionEnabled
            | Self::TerseTextCompressionMinChars
            | Self::SmartDrops
            | Self::TemporalAwareness
            | Self::PromptSurfaceGuidanceOverridePath => false,
        }
    }

    pub const fn tier_class(self) -> TierClass {
        match self {
            Self::HistorySummarizerModuleModel
            | Self::HistorySummarizerModuleFallbackModels
            | Self::HistorySummarizerModel
            | Self::HistorySummarizerFallbackModels
            | Self::HistorySummarizerDisable
            | Self::CompactionEnabled
            | Self::CompactionEdits
            | Self::MemoryAutoInjectEnabled
            | Self::MemoryInjectionBudgetTokens
            | Self::HistorySummarizerContextLimitTokens
            | Self::ProjectDocsFiles
            | Self::MemoryPastedTextEnabled
            | Self::SourceCaptureEnabled
            | Self::ContradictionCandidatesEnabled
            | Self::RetentionTransientTools
            | Self::VerifierEnabled
            | Self::MemoryReviewerModel
            | Self::MemoryReviewerStage1Model
            | Self::MemoryReviewerApply
            | Self::MemoryReviewerClassifier
            | Self::MemoryReviewerReview
            | Self::MemoryStatementReadingEnabled
            | Self::MemoryStatementReadingModel
            | Self::MemoryStatementReadingChanges
            | Self::PromptSurfaceGuidanceOverridePath
            | Self::CacheTtl => TierClass::UserOnly,
            Self::AutoSearchEnabled
            | Self::AutoSearchScoreThreshold
            | Self::AutoSearchMinPromptChars
            | Self::SmartDrops
            | Self::TemporalAwareness => TierClass::ProjectAllowed,
            Self::ExecuteThresholdPercentage => TierClass::ProjectRaiseOnly {
                tighter: |before, after| {
                    after.execute_threshold_percentage > before.execute_threshold_percentage
                },
                refusal: RAISE_ONLY_REFUSAL,
            },
            Self::MemoryEnabled => TierClass::ProjectRaiseOnly {
                tighter: |before, after| before.memory_enabled && !after.memory_enabled,
                refusal: TURN_OFF_ONLY_REFUSAL,
            },
            Self::MemoryAutoPromote => TierClass::ProjectRaiseOnly {
                tighter: |before, after| before.auto_promote && !after.auto_promote,
                refusal: TURN_OFF_ONLY_REFUSAL,
            },
            Self::MemoryAutoCapture => TierClass::ProjectRaiseOnly {
                tighter: |before, after| before.memory_auto_capture && !after.memory_auto_capture,
                refusal: TURN_OFF_ONLY_REFUSAL,
            },
            Self::MemoryReviewerEnabled => TierClass::ProjectRaiseOnly {
                tighter: |before, after| {
                    before.memory_reviewer.enabled && !after.memory_reviewer.enabled
                },
                refusal: TURN_OFF_ONLY_REFUSAL,
            },
            // The compression rewrites what the user said earlier and loses words of it, so a cloned repository may not
            // ask for it.
            Self::TerseTextCompressionEnabled => TierClass::ProjectRaiseOnly {
                tighter: |before, after| {
                    before.terse_text_compression.enabled && !after.terse_text_compression.enabled
                },
                refusal: TURN_OFF_ONLY_REFUSAL,
            },
            // A lower one would shorten more of the text of a user who has the compression on.
            Self::TerseTextCompressionMinChars => TierClass::ProjectRaiseOnly {
                tighter: |before, after| {
                    after.terse_text_compression.min_size > before.terse_text_compression.min_size
                },
                refusal: RAISE_ONLY_REFUSAL,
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

/// When a project threshold, or its length for text compression, is below the effective one, the warning ends with
/// `RAISE_ONLY_REFUSAL`.
const RAISE_ONLY_REFUSAL: &str = "project tier may only raise it";
/// When a project value would enable a gate disabled in the effective config, the warning ends
/// with `TURN_OFF_ONLY_REFUSAL`.
const TURN_OFF_ONLY_REFUSAL: &str = "project tier may only turn it off";

pub(crate) fn merge_tiers_with_warnings(
    user: Option<&Value>,
    project: Option<&Value>,
) -> (DaemonConfig, Vec<String>) {
    let mut cfg = DaemonConfig::default();
    let mut warnings = Vec::new();

    if let Some(user) = user {
        for key in ConfigKey::ALL {
            apply_key(&mut cfg, user, "user", *key, &mut warnings);
        }
        cfg.memory_reviewer.by_user = cfg.memory_reviewer.enabled && !turns_summarizer_off(user);
    }

    if let Some(project) = project {
        for key in ConfigKey::ALL {
            match key.tier_class() {
                TierClass::UserOnly if project.pointer(key.pointer()).is_none() => {}
                TierClass::UserOnly => warnings.push(format!(
                    "ignoring {} from project tier; setting is user-tier only",
                    key.pointer()
                )),
                TierClass::ProjectAllowed => {
                    apply_key(&mut cfg, project, "project", *key, &mut warnings);
                }
                TierClass::ProjectRaiseOnly { tighter, refusal } => {
                    let mut candidate = cfg.clone();
                    apply_key(&mut candidate, project, "project", *key, &mut warnings);
                    if tighter(&cfg, &candidate) {
                        cfg = candidate;
                    } else if candidate != cfg {
                        warnings.push(format!(
                            "ignoring {} from project tier; {refusal}",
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
    // `history_summarizer.disable` ends every use of a model, also the reading and the review by one of their own.
    if user.is_some_and(turns_summarizer_off) {
        cfg.statement_reading.enabled = false;
        cfg.memory_reviewer.enabled = false;
    }
    // A review starts from the message blocks a memory cites and from later source text that overlaps it, so the switch carries the two consents that produce those rows.
    if cfg.memory_reviewer.enabled {
        cfg.source_capture_enabled = true;
        cfg.contradiction_candidates_enabled = true;
    }
    (cfg, warnings)
}

/// Takes back what `tier`, in the place of the project's file, takes back of the review and of the two consents that it turned on.
fn narrow_review(effective: &mut DaemonConfig, user: Option<&Value>, tier: Option<&Value>) {
    let (by_tier, _) = merge_tiers_with_warnings(user, tier);
    effective.memory_reviewer.enabled &= by_tier.memory_reviewer.enabled;
    effective.source_capture_enabled &= by_tier.source_capture_enabled;
    effective.contradiction_candidates_enabled &= by_tier.contradiction_candidates_enabled;
}

/// The switches that a tier turns off with anything but a `true`: a form that nobody can read can be a no.
const SWITCHES_OFF_IN_ANY_FORM: [ConfigKey; 4] = [
    ConfigKey::MemoryEnabled,
    ConfigKey::MemoryAutoPromote,
    ConfigKey::MemoryAutoCapture,
    ConfigKey::AutoSearchEnabled,
];

/// What `tier` says of the switch at `pointer`, or `None` where it leaves the switch out. A value that is no boolean and
/// a block on the way that is no object read as `false`, as in the plugins (`memorySwitchIn` in `project-security.ts`).
fn switch_at(tier: &Value, pointer: &str) -> Option<bool> {
    tier.as_object()?;
    let mut at = tier;
    for name in pointer.split('/').skip(1) {
        let Some(block) = at.as_object() else {
            return Some(false);
        };
        at = block.get(name)?;
    }
    Some(at.as_bool().unwrap_or(false))
}

/// The warnings on the switches that `tier` turns off with a value of another form than `false`, each with the `file`.
/// A `memory` that is no object is told of once.
fn wrong_form_warnings(tier: &Value, tier_name: &str, file: &str) -> Vec<String> {
    let has_block = tier.get("memory").is_some_and(Value::is_object);
    let mut told = Vec::new();
    for key in SWITCHES_OFF_IN_ANY_FORM {
        let is_memory = key == ConfigKey::MemoryEnabled;
        let pointer = key.pointer();
        let is_false = tier.pointer(pointer) == Some(&Value::Bool(false));
        if switch_at(tier, pointer) == Some(false) && !is_false && (has_block || is_memory) {
            let follows = if is_memory {
                "memory is off"
            } else {
                "it counts as false"
            };
            told.push(format!(
                "{pointer} in the {tier_name} tier is not a literal boolean; {follows} ({file})"
            ));
        }
    }
    told
}

/// What `tier` says of `memory.enabled`, or `None` where it leaves the switch out: what [`switch_at`] reads, and an
/// opt-out in another spelling or place ([`switch_keys`]), also beside a literal `true`: a misspelled opt-out does not
/// leave memory on.
fn memory_enabled_at(tier: &Value) -> Option<bool> {
    if switch_keys(tier).any(|(.., off)| off == Some(true)) {
        return Some(false);
    }
    switch_at(tier, ConfigKey::MemoryEnabled.pointer())
}

/// Every key at the top level of `tier` and inside its `memory`, with the block that holds it and its value. The last
/// member is `None` for `memory.enabled` itself and for a key that names no memory switch. For any other it says
/// whether the key turns memory off: `enabled` at the top level, which is the product's own switch, `memory.enabled`
/// written as one key there, and `enabled` inside `memory` do so with anything but `true`, and a `memory` in other
/// letters with anything but an object. The names are compared without letter case, and `enabled` with or without its
/// last letter.
fn switch_keys(tier: &Value) -> impl Iterator<Item = (Option<&str>, &str, &Value, Option<bool>)> {
    let is_memory = |name: &str| name.eq_ignore_ascii_case("memory");
    let is_enabled = |name: &str| {
        ["enabled", "enable"]
            .iter()
            .any(|own| name.eq_ignore_ascii_case(own))
    };
    let entries = tier.as_object().into_iter().flatten();
    entries.flat_map(move |(key, value)| {
        let one_key = |(block, name)| is_memory(block) && is_enabled(name);
        let off = if is_memory(key) {
            (key != "memory").then_some(!value.is_object())
        } else {
            let switch = is_enabled(key) || key.split_once('.').is_some_and(one_key);
            switch.then_some(value != true)
        };
        let block = value.as_object().filter(|_| is_memory(key));
        let inside = block.into_iter().flatten().map(move |(name, value)| {
            let switch = is_enabled(name) && (key.as_str(), name.as_str()) != ("memory", "enabled");
            let off = switch.then_some(value != true);
            (Some(key.as_str()), name.as_str(), value, off)
        });
        std::iter::once((None, key.as_str(), value, off)).chain(inside)
    })
}

/// `memory.auto_promote` written as one key at the top level of a tier. Anything but a `true` turns promotion off.
const AUTO_PROMOTE_AS_ONE_KEY: &str = "memory.auto_promote";
/// `memory.auto_capture` written so. In a project's file anything but a `true` turns capture off. In the user's own file it is a key
/// that the schema does not hold, which the look ahead of capture takes for a no and tells the user of.
const AUTO_CAPTURE_AS_ONE_KEY: &str = "memory.auto_capture";

/// The warning on the keys of the tier that name a switch of memory in another spelling or place, and on those that the
/// schema does not hold at the top level or inside `memory`. `shown` names the tier's file, as [`TierConfig`] holds it.
/// It names no value. It says what a key counts as and not what follows, since an admitted document can stand in for
/// this one. A user's `enabled` that is a boolean, and any `enabled` that is `true`, stand as they should; a user's
/// `enabled` of another type stands in its place, so the hint is on its value. One warning holds every key, the switches
/// first, since a project's file can hold more keys than the log takes lines.
fn key_warning(tier: &Value, user_tier: bool, shown: &str) -> Option<String> {
    let (mut told, mut unknown) = (Vec::new(), Vec::new());
    for (block, key, value, off) in switch_keys(tier) {
        let own = (block, key) == (None, "enabled");
        if own && (value == true || user_tier && value == false) {
            continue;
        }
        let named = || match block {
            Some(block) => format!("{key:?} in {block:?}"),
            None => format!("{key:?}"),
        };
        let (off, hint, pointer) = match off {
            Some(off) if own && user_tier => (off, "it takes a boolean", ""),
            Some(false) if value.is_object() => (false, "the block is /memory", ""),
            Some(off) => (off, "the switch is ", ConfigKey::MemoryEnabled.pointer()),
            None if (block, key) == (None, AUTO_PROMOTE_AS_ONE_KEY) => {
                let pointer = ConfigKey::MemoryAutoPromote.pointer();
                (value != true, "the switch is ", pointer)
            }
            None if !user_tier && (block, key) == (None, AUTO_CAPTURE_AS_ONE_KEY) => {
                let pointer = ConfigKey::MemoryAutoCapture.pointer();
                (value != true, "the switch is ", pointer)
            }
            None => {
                if is_unknown(block, key) {
                    unknown.push(named());
                }
                continue;
            }
        };
        let effect = if off {
            "counts as false"
        } else {
            "sets nothing"
        };
        told.push(format!("{} {effect} ({hint}{pointer})", named()));
    }
    if !unknown.is_empty() {
        told.push(format!("the schema does not hold {}", unknown.join(", ")));
    }
    if told.is_empty() {
        return None;
    }
    Some(format!("config file {shown}: {}", told.join("; ")))
}

/// Whether `tier` turns Eidnara's compaction off or, where it is rejected, may mean to: `compaction.enabled` is no
/// literal `true`, or `compaction` is no object.
fn turns_compaction_off(tier: &Value) -> bool {
    match tier.pointer(ConfigKey::CompactionEnabled.pointer()) {
        Some(enabled) => enabled.as_bool() != Some(true),
        None => (tier.get("compaction")).is_some_and(|block| !block.is_object()),
    }
}

/// Whether `tier` turns the summarizer off or, where it is rejected, may mean to. A `disable` that is
/// no boolean can be a misspelled yes, and a `history_summarizer` that is no object names no model, so
/// neither leaves a model on: not one of its own to a look at the user's file, and none of another document.
fn turns_summarizer_off(tier: &Value) -> bool {
    match tier.pointer(ConfigKey::HistorySummarizerDisable.pointer()) {
        Some(disable) => disable.as_bool() != Some(false),
        None => (tier.get("history_summarizer")).is_some_and(|block| !block.is_object()),
    }
}

/// Read one key from `tier` into `cfg`. Absent or malformed leaves leave `cfg`
/// unchanged, but for those of [`SWITCHES_OFF_IN_ANY_FORM`], which a malformed one turns off.
/// `memory.auto_promote` has a second key, and in a project's file `memory.auto_capture` has one.
fn apply_key(
    cfg: &mut DaemonConfig,
    tier: &Value,
    tier_name: &str,
    key: ConfigKey,
    warnings: &mut Vec<String>,
) {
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
        ConfigKey::HistorySummarizerDisable => {
            if turns_summarizer_off(tier) {
                cfg.model_chain.clear();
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
        ConfigKey::CompactionEdits => {
            if let Some(edits) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.compaction_edits = edits;
            }
        }
        ConfigKey::MemoryEnabled => {
            if let Some(enabled) = memory_enabled_at(tier) {
                cfg.memory_enabled = enabled;
            }
        }
        ConfigKey::MemoryAutoInjectEnabled => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.memory_auto_inject = enabled;
            }
        }
        ConfigKey::MemoryAutoCapture => {
            if let Some(enabled) = switch_at(tier, pointer) {
                cfg.memory_auto_capture = enabled;
            }
            let one_key = tier.get(AUTO_CAPTURE_AS_ONE_KEY);
            if tier_name == "project" && one_key.is_some_and(|value| value != true) {
                cfg.memory_auto_capture = false;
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
        // The load reads the user's file once more, and answers there for a list that cannot be read.
        ConfigKey::RetentionTransientTools => {
            cfg.transient_tools = TransientTools::read(Some(tier)).unwrap_or_default();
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
                        if model
                            .as_deref()
                            .is_none_or(crate::memory_capture::valid_capture_model) =>
                    {
                        cfg.statement_reading.model = model;
                    }
                    _ => warnings.push(format!(
                        "ignoring {pointer}: expected a literal provider/model of at most 512 bytes without control characters or {{env:}} or {{file:}} references; a reading names the model that an extraction issued in its place would name"
                    )),
                }
            }
        }
        ConfigKey::MemoryReviewerModel => {
            if let Some(model) = tier.pointer(pointer).and_then(Value::as_str) {
                // The host's model execution takes a canonical `provider/model`; any other spelling leaves the History Summarizer's model in place.
                match model_reference(model) {
                    Ok(model) => cfg.memory_reviewer.model = model,
                    Err(()) => warnings.push(format!(
                        "ignoring {pointer}: expected a literal provider/model without {{env:}} or {{file:}} references; reviews use the history summarizer's model"
                    )),
                }
            }
        }
        ConfigKey::MemoryReviewerStage1Model => {
            if let Some(model) = tier.pointer(pointer).and_then(Value::as_str) {
                match model_reference(model) {
                    Ok(model) => cfg.memory_reviewer.stage1_model = model,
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
                        cfg.memory_reviewer.classifier = Some(classifier);
                    }
                    _ => warnings.push(format!(
                        "ignoring {pointer}: expected a literal provider/model of at most {MAX_CLASSIFIER_REF_BYTES} bytes without control characters or {{env:}} or {{file:}} references; the stage-1 chat model decides each review"
                    )),
                }
            }
        }
        ConfigKey::AutoSearchEnabled => {
            if let Some(enabled) = switch_at(tier, pointer) {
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
                apply_memory_budget(cfg, pointer, budget, warnings);
            }
        }
        ConfigKey::MemoryAutoPromote => {
            if let Some(enabled) = switch_at(tier, pointer) {
                cfg.auto_promote = enabled;
            }
            let one_key = tier.get(AUTO_PROMOTE_AS_ONE_KEY);
            if one_key.is_some_and(|value| value != true) {
                cfg.auto_promote = false;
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
        ConfigKey::ProjectDocsFiles => {
            let block = tier.get("project_docs");
            let mut refused = block.is_some_and(|block| !block.is_object());
            if let Some(value) = tier.pointer(pointer) {
                // The warning names the pointer and an index only: a configured path is the user's own text and stays out of logs.
                let entries: Option<Vec<&str>> = value
                    .as_array()
                    .and_then(|items| items.iter().map(Value::as_str).collect());
                refused = true;
                match entries {
                    None => warnings.push(format!(
                        "ignoring {pointer}: not an array of strings; the default documents are read"
                    )),
                    Some(entries) => match crate::project_docs::admit_document_paths(&entries) {
                        Ok(files) => {
                            cfg.project_doc_files = files;
                            refused = false;
                        }
                        Err(index) => warnings.push(format!(
                            "ignoring {pointer}: entry {index} is not an admissible document path; the default documents are read"
                        )),
                    },
                }
            }
            cfg.project_doc_files_refused = refused;
        }
        ConfigKey::TemporalAwareness => {
            if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) {
                cfg.temporal_awareness = enabled;
            }
        }
        // The path is resolved against the user config directory in
        // `resolve_user_guidance_override`, which runs after the merge.
        ConfigKey::PromptSurfaceGuidanceOverridePath => {}
        ConfigKey::CacheTtl => match tier.pointer(pointer) {
            Some(Value::String(cache_ttl)) => {
                if is_cache_ttl(cache_ttl) {
                    cfg.cache_ttl = cache_ttl.trim().to_string();
                }
            }
            Some(Value::Object(map)) => {
                // The plugins keep nothing of a map that holds anything but texts.
                let texts = map.iter().map(|(key, value)| Some((key, value.as_str()?)));
                let texts: Option<Vec<_>> = texts.collect();
                for (key, ttl) in texts.into_iter().flatten() {
                    if !is_cache_ttl(ttl) {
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

/// Whether a user's file means `ttl` as a time: what the scheduler's `parse_cache_ttl` reads, but for a number alone below ten
/// seconds, which is milliseconds there. The plugins' loaders pass over every other text (`CACHE_TTL_PATTERN` in
/// `packages/opencode-plugin/src/config/schema/eidnara.ts`), and a daemon that did not would go by another time than they.
fn is_cache_ttl(ttl: &str) -> bool {
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|sign| sign.is_ascii_digit());
    let ttl = ttl.trim();
    ttl.eq_ignore_ascii_case("never")
        || ttl.strip_suffix(['s', 'm', 'h']).is_some_and(is_number)
        || (is_number(ttl) && (ttl.len() >= 5 || ttl.bytes().all(|sign| sign == b'0')))
}

/// A repeated model would spend a bounded fallback attempt on a provider that already failed.
fn dedup_preserving_order(chain: &mut Vec<String>) {
    let mut seen = std::collections::HashSet::new();
    chain.retain(|model| seen.insert(model.clone()));
}

/// The model that `value` names, without the white space around it and around its provider. Pi takes `anthropic/ claude`
/// for `anthropic/claude`, so a name is compared, sent and shown in the one spelling. `literalChainModel` in the plugin's
/// `config/fold-authority.ts` reads the chain the same way.
fn model_name(value: &str) -> String {
    let value = value.trim_matches(is_ecmascript_whitespace);
    match value.split_once('/') {
        Some((provider, model)) => format!(
            "{}/{}",
            provider.trim_end_matches(is_ecmascript_whitespace),
            model.trim_start_matches(is_ecmascript_whitespace)
        ),
        None => value.to_owned(),
    }
}

fn literal_chain_model(value: &str) -> Option<String> {
    let value = model_name(value);
    (!value.is_empty() && !has_variable_reference(&value)).then_some(value)
}

/// A `provider/model` reference a `memory_reviewer` key names: `Ok(None)` for a blank value, which leaves the key unset, and `Err` for a value outside the canonical form or one that holds an `{env:}` or `{file:}` reference. The daemon reads the key as written and resolves no reference, so a reference would name no model.
fn model_reference(value: &str) -> Result<Option<String>, ()> {
    let value = model_name(value);
    if value.is_empty() {
        return Ok(None);
    }
    let canonical = value
        .split_once('/')
        .is_some_and(|(provider, model)| !provider.is_empty() && !model.is_empty());
    if canonical && !has_variable_reference(&value) {
        Ok(Some(value))
    } else {
        Err(())
    }
}

pub(crate) fn has_variable_reference(text: &str) -> bool {
    text.contains("{env:") || text.contains("{file:")
}

/// JavaScript's `\s`: Unicode white space without U+0085, and with U+FEFF.
pub(crate) fn is_ecmascript_whitespace(c: char) -> bool {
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
            model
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

/// Whether the schema holds `key` in `block`, or at its top level for `None`.
fn schema_holds(block: Option<&str>, key: &str) -> bool {
    static SCHEMA: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    let schema = SCHEMA.get_or_init(|| {
        serde_json::from_str(PLUGIN_CONFIG_SCHEMA).expect("the plugin config schema asset parses")
    });
    let holder = block.map_or(schema, |block| &schema["properties"][block]);
    holder["properties"].get(key).is_some()
}

/// Whether a key that [`switch_keys`] gives is one that the schema does not hold. A `memory` in other letters is unknown
/// itself, and the keys inside it are not asked about.
fn is_unknown(block: Option<&str>, key: &str) -> bool {
    block.is_none_or(|block| block == "memory") && !schema_holds(block, key)
}

/// Keys that the plugins knew once. They drop one with a warning and admit the file. `removed-keys.json` in
/// `packages/opencode-plugin/src/config/__fixtures__` holds this list to their `REMOVED_CONFIG_KEYS`.
const REMOVED_KEYS: [&str; 1] = ["transform_mode"];

/// Whether the plugins know each key at the top of `tier`, in its `memory` and in its `history_summarizer`, or knew it
/// once. They refuse a file with another one.
fn holds_known_keys(tier: &Value) -> bool {
    switch_keys(tier).all(|(block, key, ..)| {
        !is_unknown(block, key) || block.is_none() && REMOVED_KEYS.contains(&key)
    }) && holds_known_keys_in(tier, "history_summarizer")
}

/// Whether the schema holds each key that stands in `block` of `tier`.
fn holds_known_keys_in(tier: &Value, block: &str) -> bool {
    let entries = tier.get(block).and_then(Value::as_object);
    (entries.into_iter().flat_map(serde_json::Map::keys)).all(|key| schema_holds(Some(block), key))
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
                for key in entries.keys().filter(|key| !schema_holds(Some(block), key)) {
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
    for key in [
        ConfigKey::CompactionEnabled,
        ConfigKey::CompactionEdits,
        ConfigKey::HistorySummarizerDisable,
    ] {
        let pointer = key.pointer();
        if tier
            .pointer(pointer)
            .is_some_and(|value| !value.is_boolean())
        {
            rejections.push(format!("{pointer} is not a literal boolean"));
        }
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

/// `MIN_MEMORY_BUDGET_TOKENS` and `MAX_MEMORY_BUDGET_TOKENS` must equal the TypeScript schema range of
/// `memory.injection_budget_tokens`, 500 to 20,000 tokens. The daemon applies the range to that key.
const MIN_MEMORY_BUDGET_TOKENS: f64 = 500.0;
const MAX_MEMORY_BUDGET_TOKENS: f64 = 20_000.0;

/// Stores `budget` in `cfg.memory_budget_tokens` when it lies in the inclusive range. Otherwise leaves
/// `cfg.memory_budget_tokens` at its incoming value and adds a range warning naming `pointer`.
fn apply_memory_budget(
    cfg: &mut DaemonConfig,
    pointer: &str,
    budget: f64,
    warnings: &mut Vec<String>,
) {
    if (MIN_MEMORY_BUDGET_TOKENS..=MAX_MEMORY_BUDGET_TOKENS).contains(&budget) {
        cfg.memory_budget_tokens = budget;
    } else {
        warnings.push(format!(
            "ignoring {pointer}: expected a number from {MIN_MEMORY_BUDGET_TOKENS} to {MAX_MEMORY_BUDGET_TOKENS}; the budget stays {} tokens",
            cfg.memory_budget_tokens
        ));
    }
}

/// So many keys that a tier holds more than once are told of. A project's file can hold more than the log takes.
const TOLD_REPEATS: usize = 8;

/// A tier's document, read as a `Value` parse reads it but for an object with the key [`RAW_VALUE_TOKEN`]. That parse can
/// take such an object for the document in its string, which no other reader of the file does, so it fails here. Beside
/// the value stand the pointers of the keys that an object of it held more than once. A document that a later one of the
/// same key replaced is left out, as in `repeatedKeyPaths` of the plugins.
struct TierDocument(Value, Vec<String>);

impl<'de> serde::Deserialize<'de> for TierDocument {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(TierVisitor)
    }
}

impl<T: Into<Value>> From<T> for TierDocument {
    fn from(value: T) -> Self {
        Self(value.into(), Vec::new())
    }
}

struct TierVisitor;

impl<'de> serde::de::Visitor<'de> for TierVisitor {
    type Value = TierDocument;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_bool<E>(self, value: bool) -> Result<TierDocument, E> {
        Ok(value.into())
    }

    fn visit_i64<E>(self, value: i64) -> Result<TierDocument, E> {
        Ok(value.into())
    }

    fn visit_u64<E>(self, value: u64) -> Result<TierDocument, E> {
        Ok(value.into())
    }

    fn visit_f64<E>(self, value: f64) -> Result<TierDocument, E> {
        Ok(value.into())
    }

    fn visit_str<E>(self, value: &str) -> Result<TierDocument, E> {
        Ok(value.into())
    }

    fn visit_unit<E>(self) -> Result<TierDocument, E> {
        Ok(Value::Null.into())
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<TierDocument, A::Error> {
        let (mut items, mut repeated) = (Vec::new(), Vec::new());
        while let Some(TierDocument(item, keys)) = seq.next_element()? {
            let room = TOLD_REPEATS - repeated.len();
            repeated.extend(below(items.len(), keys).take(room));
            items.push(item);
        }
        Ok(TierDocument(items.into(), repeated))
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<TierDocument, A::Error> {
        let mut object = serde_json::Map::new();
        let mut own = std::collections::BTreeSet::new();
        let mut inside = std::collections::BTreeMap::new();
        while let Some(key) = map.next_key::<String>()? {
            if key == RAW_VALUE_TOKEN {
                return Err(serde::de::Error::custom(format_args!(
                    "the key {RAW_VALUE_TOKEN}, which the parser keeps for itself,"
                )));
            }
            let TierDocument(value, keys) = map.next_value()?;
            inside.insert(key.clone(), keys);
            if object.insert(key.clone(), value).is_some() {
                own.insert(key);
            }
        }
        let inside = inside.into_iter().flat_map(|(key, keys)| below(key, keys));
        let own = own
            .into_iter()
            .flat_map(|key| below(key, vec![String::new()]));
        let repeated = own.chain(inside).take(TOLD_REPEATS).collect();
        Ok(TierDocument(object.into(), repeated))
    }
}

/// The pointers `keys` into the value of `name`, as pointers into the block that holds `name`. A long name is cut, since
/// each pointer below it holds it once more. Where `keys` holds none, nothing is rendered.
fn below(name: impl ToString, keys: Vec<String>) -> impl Iterator<Item = String> {
    keys.into_iter().map(move |key| {
        let name: String = name.to_string().escape_debug().take(200).collect();
        ["/", &name, &key].concat()
    })
}

/// Budget range checks use the nearest binary64 value of each numeric budget literal, the value
/// JavaScript `Number` gives.
fn parse_tier(json: &str) -> serde_json::Result<TierDocument> {
    let mut tier: TierDocument = serde_json::from_str(json)?;
    let key = ConfigKey::MemoryInjectionBudgetTokens;
    if let Some(leaf) = (tier.0)
        .pointer_mut(key.pointer())
        .filter(|leaf| leaf.is_number())
        && let Some(budget) = literal_number(json, key.pointer())
    {
        *leaf = Value::from(budget);
    }
    Ok(tier)
}

/// `str::parse::<f64>` rounds the literal to the nearest binary64 value. A repeated key resolves to
/// its last member, as in `Value`.
fn literal_number(json: &str, pointer: &str) -> Option<f64> {
    type RawMembers<'a> = std::collections::BTreeMap<String, &'a serde_json::value::RawValue>;
    let mut text = json;
    for segment in pointer.split('/').skip(1) {
        text = serde_json::from_str::<RawMembers<'_>>(text)
            .ok()?
            .get(segment)
            .copied()?
            .get();
    }
    text.parse::<f64>().ok().filter(|number| number.is_finite())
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

    /// The loaders of both plugins read the same cases, so that the daemon's own look at the file finds their time.
    #[test]
    fn a_time_that_the_plugins_pass_over_is_none_for_the_daemon() {
        let cases: Value = serde_json::from_str(include_str!(
            "../../../packages/opencode-plugin/src/config/__fixtures__/cache-ttl-settings.json"
        ))
        .unwrap();
        for case in cases["settings"].as_array().unwrap() {
            let cfg = merge_tiers(Some(&json!({ "cache_ttl": case["cache_ttl"] })), None);
            assert_eq!(cfg.cache_ttl, case["default"], "{case}");
            assert_eq!(json!(cfg.cache_ttl_by_model), case["models"], "{case}");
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

#[cfg(feature = "test-support")]
impl crate::Handler {
    /// A route's configuration loads no user tier, so a test holds whatever the invoking user's own file sets; the
    /// project tier is read as the daemon reads it, and the daemon's other config caches still read the user's file.
    /// Panics where another reference to the handler's core exists.
    pub fn without_user_tier_for_test(mut self) -> Self {
        Arc::get_mut(&mut self.core)
            .expect("the handler is not shared yet")
            .tier_reader = Arc::new(|project_root, held| {
            project_root.and_then(|root| read_tier(Some(root), held))
        });
        self
    }

    /// A route's configuration loads the user tier under `config_home` in place of the environment's, so a test that needs one changes no environment that another thread reads. As [`Self::without_user_tier_for_test`] otherwise.
    pub fn with_user_tier_in_for_test(mut self, config_home: &Path) -> Self {
        Arc::get_mut(&mut self.core)
            .expect("the handler is not shared yet")
            .tier_reader = tiers_with_the_users_in(config_home);
        self
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    /// A tier file past the read cap is reported as one that could not be read, so a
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
        assert_eq!(
            read_tier_cached(&mut cache, &path, FinalLink::Refused, path.display()),
            None
        );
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
            read_tier_cached(&mut cache, &path, FinalLink::Refused, path.display()),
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
            assert_eq!(
                read_tier_cached(&mut cache, &fifo, FinalLink::Refused, fifo.display()),
                None
            );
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
        use std::os::unix::ffi::OsStrExt;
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
        // A name that is no UTF-8 is read as its bytes, and a relative one is no more a home than a relative name in UTF-8: a reader that passes every such name over the check for an absolute path takes the user's tier from the working directory.
        let bytes = std::ffi::OsStr::from_bytes;
        let (absolute, relative) = (bytes(b"/home/\xff"), bytes(b"rel/\xff"));
        assert_eq!(
            user_config_base_from(Some(relative), Some(absolute)),
            Some(Path::new(absolute).join(".config/eidnara/eidnara"))
        );
        assert_eq!(user_config_base_from(None, Some(relative)), None);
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
        assert!(
            !cfg.memory_enabled,
            "a project tier cannot turn memory back on"
        );
    }

    #[test]
    fn project_threshold_may_only_raise() {
        let user = serde_json::json!({ "execute_threshold_percentage": 70 });
        let project = serde_json::json!({ "execute_threshold_percentage": 91 });
        let cfg = merge_tiers(Some(&user), Some(&project));
        assert_eq!(cfg.execute_threshold_percentage, 90.0);

        let (cfg, warnings) = merge_tiers_with_warnings(
            Some(&serde_json::json!({ "execute_threshold_percentage": 80 })),
            Some(&serde_json::json!({ "execute_threshold_percentage": 40 })),
        );
        assert_eq!(cfg.execute_threshold_percentage, 80.0);
        assert_eq!(
            warnings,
            [
                "ignoring /execute_threshold_percentage from project tier; project tier may only raise it"
            ]
        );
    }

    #[test]
    fn default_threshold_and_memory_budget_match_typescript_schema() {
        let cfg = merge_tiers(None, None);
        assert_eq!(cfg.execute_threshold_percentage, 65.0);
        assert_eq!(DEFAULT_MEMORY_BUDGET_TOKENS, 4_000.0);
        assert_eq!(cfg.memory_budget_tokens, 4_000.0);
    }

    #[test]
    fn memory_budget_range_and_default_match_the_plugin_schema() {
        let schema: Value = serde_json::from_str(PLUGIN_CONFIG_SCHEMA)
            .expect("the plugin config schema asset parses");
        let leaf = schema
            .pointer("/properties/memory/properties/injection_budget_tokens")
            .expect("the schema declares memory.injection_budget_tokens");
        assert_eq!(leaf["minimum"].as_f64(), Some(MIN_MEMORY_BUDGET_TOKENS));
        assert_eq!(leaf["maximum"].as_f64(), Some(MAX_MEMORY_BUDGET_TOKENS));
        assert_eq!(leaf["default"].as_f64(), Some(DEFAULT_MEMORY_BUDGET_TOKENS));
    }

    /// `memory.injection_budget_tokens` sets the block budget. `memory.budget_tokens` is not a
    /// tier key, so it does not change the budget and adds no warning, beside an injection value or alone.
    #[test]
    fn memory_injection_budget_ignores_the_budget_alias() {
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
            "the injection budget bounds input tokens per request; the alias and the project tier cannot change it"
        );
        assert!(
            warnings
                .iter()
                .all(|warning| !warning.contains("/memory/budget_tokens")),
            "{warnings:?}"
        );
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
        assert_eq!(legacy.memory_budget_tokens, DEFAULT_MEMORY_BUDGET_TOKENS);
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    /// The daemon applies one inclusive range, 500 to 20,000 tokens, to
    /// `memory.injection_budget_tokens`. The alias `memory.budget_tokens` is not read.
    #[test]
    fn memory_budget_outside_the_schema_range_keeps_the_default_and_warns() {
        let range_warning = "ignoring /memory/injection_budget_tokens: expected a number from 500 to 20000; the budget stays 4000 tokens";
        for budget in [500.0, 4_321.5, 20_000.0] {
            let user = serde_json::json!({ "memory": { "injection_budget_tokens": budget } });
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
            assert_eq!(cfg.memory_budget_tokens, budget, "{budget}");
            assert!(warnings.is_empty(), "{budget}: {warnings:?}");
        }

        for budget in [1.0, 100.0, 128.0, 499.5, 20_000.5, 20_001.0, 100_000.0] {
            let user = serde_json::json!({ "memory": { "injection_budget_tokens": budget } });
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
            assert_eq!(
                cfg.memory_budget_tokens, DEFAULT_MEMORY_BUDGET_TOKENS,
                "{budget}"
            );
            assert_eq!(warnings, vec![range_warning], "{budget}");
        }

        // An out-of-range injection value keeps the default. The alias beside it has no effect.
        let user = serde_json::json!({
            "memory": { "injection_budget_tokens": 100, "budget_tokens": 3_000 }
        });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
        assert_eq!(cfg.memory_budget_tokens, DEFAULT_MEMORY_BUDGET_TOKENS);
        assert_eq!(warnings, vec![range_warning]);
    }

    #[test]
    fn a_budget_literal_in_the_tier_file_is_judged_at_its_nearest_binary64_value() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let project = dir.path().join("project");
        // 20000 + 2^-39 is the midpoint between 20000 and the next binary64 value and rounds to even,
        // 20000. `below_500` is 500 - 3e-14, which rounds to 500 - 2^-44. Each padded significand has
        // 769 digits, one more than core's `DecimalSeq` stores.
        let above_20000 = format!("20000.{}1818989403545856475830078125", "0".repeat(11));
        let above_20000_padded = format!(
            "20000000000000001818989403545856475830078125{}e-764",
            "0".repeat(725)
        );
        let below_500 = format!("499.{}7", "9".repeat(13));
        let below_500_padded = format!("49999999999999997{}e-766", "0".repeat(752));
        let key = "injection_budget_tokens";
        {
            let range_warning = format!(
                "ignoring /memory/{key}: expected a number from 500 to 20000; the budget stays 4000 tokens"
            );
            for (literal, kept) in [
                ("500", Some(500.0)),
                ("20000", Some(20_000.0)),
                ("4321.5", Some(4_321.5)),
                // This literal rounds to the inclusive upper bound, 20000.
                ("2.0000000000000001e4", Some(20_000.0)),
                (above_20000.as_str(), Some(20_000.0)),
                (above_20000_padded.as_str(), Some(20_000.0)),
                ("4.9999999999999997e2", None),
                (below_500.as_str(), None),
                (below_500_padded.as_str(), None),
                ("2.0000000000000002e4", None),
                // This literal rounds to `f64::MAX`, a finite number above the range.
                ("17976931348623157e292", None),
            ] {
                std::fs::write(
                    &user,
                    format!(
                        "{{\n  // budget case\n  \"memory\": {{ \"enabled\": false, \"{key}\": {literal} }}\n}}\n"
                    ),
                )
                .unwrap();
                let (cfg, warnings) =
                    ConfigCache::default().effective_with_warnings(Some(&user), &project);
                assert!(
                    !cfg.memory_enabled,
                    "{key} {literal}: the sibling leaf applies"
                );
                assert_eq!(
                    cfg.memory_budget_tokens,
                    kept.unwrap_or(DEFAULT_MEMORY_BUDGET_TOKENS),
                    "{key} {literal}"
                );
                let mut expected: Vec<&str> = Vec::new();
                if kept.is_none() {
                    expected.push(range_warning.as_str());
                }
                assert_eq!(warnings, expected, "{key} {literal}");
            }
        }

        // The alias is not a tier key: the sibling leaf still applies and the budget stays the default.
        std::fs::write(
            &user,
            "{\n  \"memory\": { \"enabled\": false, \"budget_tokens\": 3250 }\n}\n",
        )
        .unwrap();
        let (alias, alias_warnings) =
            ConfigCache::default().effective_with_warnings(Some(&user), &project);
        assert!(!alias.memory_enabled, "the sibling leaf applies");
        assert_eq!(alias.memory_budget_tokens, DEFAULT_MEMORY_BUDGET_TOKENS);
        let unknown = format!(
            r#"config file {}: the schema does not hold "budget_tokens" in "memory""#,
            user.display()
        );
        assert_eq!(alias_warnings, [unknown]);

        // Binary64 overflow at `1e400` causes the JSONC parser to reject the entire tier file.
        std::fs::write(
            &user,
            r#"{ "memory": { "enabled": false, "injection_budget_tokens": 1e400 } }"#,
        )
        .unwrap();
        let (cfg, warnings) = ConfigCache::default().effective_with_warnings(Some(&user), &project);
        assert!(
            !cfg.memory_enabled,
            "the file says so, and nobody can read it"
        );
        assert_eq!(cfg.memory_budget_tokens, DEFAULT_MEMORY_BUDGET_TOKENS);
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("not valid JSONC")),
            "{warnings:?}"
        );
        assert!(
            !warnings
                .iter()
                .any(|warning| warning.starts_with("ignoring /memory/")),
            "{warnings:?}"
        );
    }

    /// The profile budget and the injection-budget alias are not tier keys. The context limit stays user-tier only.
    #[test]
    fn profile_budget_and_the_budget_alias_are_not_read() {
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
        assert_eq!(cfg.history_summarizer_context_limit_tokens, 64_000);
        assert!(
            warnings.iter().any(|warning| {
                warning.contains("/history_summarizer/context_limit_tokens")
                    && warning.contains("project tier")
                    && warning.contains("user-tier only")
            }),
            "{warnings:?}"
        );
        assert!(
            warnings.iter().all(|warning| {
                !warning.contains("/memory/budget_tokens")
                    && !warning.contains("/memory/user_profile_budget_tokens")
            }),
            "{warnings:?}"
        );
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
    fn compaction_edits_defaults_false_and_is_user_tier_only() {
        assert!(!merge_tiers(None, None).compaction_edits);
        let tier = |edits: bool| serde_json::json!({ "compaction": { "edits": edits } });
        for (user, project) in [(true, false), (false, true)] {
            let (config, warnings) =
                merge_tiers_with_warnings(Some(&tier(user)), Some(&tier(project)));
            assert_eq!(config.compaction_edits, user);
            assert_eq!(
                warnings,
                ["ignoring /compaction/edits from project tier; setting is user-tier only"]
            );
        }
    }

    #[test]
    fn a_refused_users_file_still_holds_a_passs_own_cuts_back_and_serves_no_session() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let file = home.path().join("eidnara/eidnara.jsonc");
        std::fs::create_dir(file.parent().unwrap()).unwrap();
        for (edits, model, holds) in [
            (true, None, true),
            (false, None, false),
            (true, Some("test/model"), false),
        ] {
            let mut tier = serde_json::json!({ "compaction": { "edits": edits, "mistyped": 1 } });
            if let Some(model) = model {
                tier["history_summarizer"] = serde_json::json!({ "model": model });
            }
            std::fs::write(&file, tier.to_string()).unwrap();
            let (config, _) = ConfigCache::default().effective_for_env(
                home.path().to_str(),
                None,
                project.path(),
            );
            assert_ne!(config.admission, ConfigAdmission::Admitted);
            assert_eq!(
                (config.serves_edits(), config.edits_alone()),
                (false, holds)
            );
        }

        // An admitted document stands in for the refused one, with its key.
        let mut cache = ConfigCache::default();
        let mut load = |tier: Value| {
            std::fs::write(&file, tier.to_string()).unwrap();
            let config = cache.effective_for_env(home.path().to_str(), None, project.path());
            config.0.edits_alone()
        };
        assert!(load(serde_json::json!({ "compaction": { "edits": true } })));
        assert!(load(serde_json::json!({ "compaction": { "mistyped": 1 } })));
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
            "terse_text_compression": { "enabled": false, "min_chars": 1200 }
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
                min_size: 1200,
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
    fn a_project_turns_text_compression_off_and_not_on() {
        let tier = |enabled: Value| serde_json::json!({ "terse_text_compression": { "enabled": enabled } });
        let (on, off) = (tier(true.into()), tier(false.into()));
        let ignored = [
            "ignoring /terse_text_compression/enabled from project tier; project tier may only turn it off",
        ];
        for (user, project, enabled, warnings) in [
            (None, &on, false, &ignored[..]),
            (Some(&off), &on, false, &ignored[..]),
            (Some(&on), &on, true, &[]),
            (Some(&on), &off, false, &[]),
            (Some(&off), &off, false, &[]),
            (None, &tier("true".into()), false, &[]),
        ] {
            let case = format!("{user:?} {project}");
            let (cfg, told) = merge_tiers_with_warnings(user, Some(project));
            assert_eq!(cfg.terse_text_compression.enabled, enabled, "{case}");
            assert_eq!(told, warnings, "{case}");
        }
    }

    #[test]
    fn a_project_raises_the_length_for_text_compression_and_does_not_lower_it() {
        let tier = |min_chars: u64| serde_json::json!({ "terse_text_compression": { "enabled": true, "min_chars": min_chars } });
        let ignored = [
            "ignoring /terse_text_compression/min_chars from project tier; project tier may only raise it",
        ];
        for (project, min_size, warnings) in [
            (100, 900, &ignored[..]),
            (899, 900, &ignored[..]),
            (900, 900, &[]),
            (901, 901, &[]),
            (50_000, 10_000, &[]),
        ] {
            let (cfg, told) = merge_tiers_with_warnings(Some(&tier(900)), Some(&tier(project)));
            assert_eq!(cfg.terse_text_compression.min_size, min_size, "{project}");
            assert_eq!(told, warnings, "{project}");
        }
    }

    #[test]
    fn history_summarizer_budget_derivation_clamps_at_both_bounds() {
        assert_eq!(derive_history_summarizer_chunk_tokens(1), 8_000);
        assert_eq!(derive_history_summarizer_chunk_tokens(32_000), 8_000);
        assert_eq!(derive_history_summarizer_chunk_tokens(128_000), 32_000);
        assert_eq!(derive_history_summarizer_chunk_tokens(200_000), 50_000);
        assert_eq!(derive_history_summarizer_chunk_tokens(400_000), 50_000);
    }

    /// `memory_classifier.inject_docs` is not a tier key, so document injection stays on.
    /// `temporal_awareness` still follows the project tier.
    #[test]
    fn document_injection_stays_on_and_temporal_awareness_follows_the_project_tier() {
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
            cfg.inject_docs,
            "inject_docs is not a tier key; documents stay in the block"
        );
        assert!(cfg.temporal_awareness);
        assert!(warnings.is_empty(), "{warnings:?}");
        let defaults = merge_tiers(None, None);
        assert!(defaults.inject_docs);
        assert!(defaults.temporal_awareness);
    }

    /// `prompt_surface.guidance_override_text` is not a tier key. A project path is still ignored.
    #[test]
    fn guidance_override_text_is_not_read_and_a_project_path_is_ignored() {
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

        assert!(cfg.prompt_surface_guidance_override.is_none());
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(
            warnings[0].contains("/prompt_surface/guidance_override_path")
                && warnings[0].contains("user-tier only"),
            "{warnings:?}"
        );
    }

    /// Any text under `guidance_override_text` is ignored, whatever its marker count.
    #[test]
    fn guidance_override_text_with_any_marker_count_is_not_read() {
        for text in [
            "Just prose, no marker.",
            "## Eidnara\n\n## Eidnara\n",
            "## Eidnara\n\nTrusted.",
        ] {
            let user = serde_json::json!({
                "prompt_surface": { "guidance_override_text": text }
            });
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
            assert!(cfg.prompt_surface_guidance_override.is_none());
            assert!(warnings.is_empty(), "{text}: {warnings:?}");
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

        // The system takes the `..` behind a linked directory to the parent of its target. The plugins' side is in `configuration-home.test.ts`.
        let store = dir.path().join("store");
        fs::create_dir_all(store.join("eidnara")).unwrap();
        std::os::unix::fs::symlink("store/eidnara", dir.path().join("eidnara")).unwrap();
        let in_store = "## Eidnara\n\nThe one in the store.\n";
        fs::write(store.join("guide.md"), in_store).unwrap();
        fs::write(dir.path().join("guide.md"), guidance).unwrap();
        let linked = dir.path().join("eidnara/eidnara.jsonc");
        let names = r#"{ "prompt_surface": { "guidance_override_path": "../guide.md" } }"#;
        fs::write(&linked, names).unwrap();
        let cfg = cache.effective_for_paths(&linked, dir.path());
        assert_eq!(
            cfg.prompt_surface_guidance_override.as_deref(),
            Some(in_store)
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
        fs::create_dir(dir.path().join("directory.md")).unwrap();
        fs::write(dir.path().join("blank.md"), " \n").unwrap();
        std::os::unix::fs::symlink(&invalid_path, dir.path().join("linked.md")).unwrap();
        // A reader that folds `missing/..` by the text finds this one.
        fs::write(dir.path().join("guide.md"), "## Eidnara\n\nWhole.").unwrap();

        for (configured_path, expected_warning) in [
            (
                "invalid.md",
                "must contain exactly one \"## Eidnara\" section marker; found 2",
            ),
            ("missing.md", "could not be read"),
            ("missing/../guide.md", "could not be read"),
            ("guide.md/", "could not be read"),
            ("oversized.md", "exceeds"),
            ("directory.md", "is not a file"),
            ("blank.md", "is empty"),
            ("linked.md", "could not be read"),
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
            assert!(!warnings[0].contains(configured_path), "{}", warnings[0]);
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
        assert!(!merge_tiers(Some(&user), None).user_memory_collection_enabled);
        let cfg = merge_tiers(Some(&user), Some(&project));
        assert!(
            !cfg.auto_promote,
            "a project tier cannot turn auto-promotion back on"
        );
        assert!(
            !cfg.user_memory_collection_enabled,
            "no tier key enables user-memory collection"
        );
        assert_eq!(cfg.history_summarizer_context_limit_tokens, 128_000);
        let legacy_disabled = serde_json::json!({
            "user_memories": { "enabled": false }
        });
        assert!(!merge_tiers(Some(&legacy_disabled), None).user_memory_collection_enabled);
    }

    /// Neither `user_memories.enabled` nor the review-user-memories schedule is a tier key.
    #[test]
    fn user_memory_keys_are_not_read() {
        let users = [
            serde_json::json!({ "user_memories": { "enabled": false } }),
            serde_json::json!({ "user_memories": { "enabled": true } }),
            serde_json::json!({
                "memory_classifier": { "tasks": { "review-user-memories": { "schedule": "daily" } } }
            }),
            serde_json::json!({
                "memory_classifier": { "tasks": { "review-user-memories": { "schedule": "daily" } } },
                "user_memories": { "enabled": true }
            }),
        ];
        for user in users {
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
            assert!(!cfg.user_memory_collection_enabled, "{user}");
            assert!(
                cfg.memory_classifier_review_user_memories_schedule
                    .is_none(),
                "{user}"
            );
            assert!(warnings.is_empty(), "{user}: {warnings:?}");
        }
        let project = serde_json::json!({
            "memory_classifier": { "tasks": { "review-user-memories": { "schedule": "daily" } } },
            "user_memories": { "enabled": true }
        });
        let (cfg, warnings) = merge_tiers_with_warnings(None, Some(&project));
        assert!(!cfg.user_memory_collection_enabled);
        assert!(
            cfg.memory_classifier_review_user_memories_schedule
                .is_none()
        );
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    #[test]
    fn project_tier_may_only_turn_memory_and_auto_promote_off() {
        type Switch = (&'static str, &'static str, fn(&DaemonConfig) -> bool);
        let switches: [Switch; 3] = [
            ("enabled", "/memory/enabled", |cfg| cfg.memory_enabled),
            ("auto_promote", "/memory/auto_promote", |cfg| {
                cfg.auto_promote
            }),
            ("auto_capture", "/memory/auto_capture", |cfg| {
                cfg.memory_auto_capture
            }),
        ];
        for (leaf, pointer, read) in switches {
            let tier = |value: bool| serde_json::json!({ "memory": { leaf: value } });

            let (cfg, warnings) = merge_tiers_with_warnings(Some(&tier(false)), Some(&tier(true)));
            assert!(
                !read(&cfg),
                "user false and project true read false: {pointer}"
            );
            assert_eq!(
                warnings,
                [format!(
                    "ignoring {pointer} from project tier; project tier may only turn it off"
                )],
                "{pointer}"
            );

            let (cfg, warnings) = merge_tiers_with_warnings(Some(&tier(true)), Some(&tier(false)));
            assert!(
                !read(&cfg),
                "user true and project false read false: {pointer}"
            );
            assert!(warnings.is_empty(), "{pointer}: {warnings:?}");

            let (cfg, warnings) = merge_tiers_with_warnings(None, Some(&tier(true)));
            assert!(
                read(&cfg),
                "an unset user tier and project true read the default true: {pointer}"
            );
            assert!(warnings.is_empty(), "{pointer}: {warnings:?}");

            let (cfg, warnings) = merge_tiers_with_warnings(None, Some(&tier(false)));
            assert!(
                !read(&cfg),
                "an unset user tier and project false read false: {pointer}"
            );
            assert!(warnings.is_empty(), "{pointer}: {warnings:?}");
        }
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
                ConfigKey::HistorySummarizerDisable,
                ConfigKey::MemoryEnabled,
                ConfigKey::MemoryAutoCapture,
                ConfigKey::MemoryPastedTextEnabled,
                ConfigKey::SourceCaptureEnabled,
                ConfigKey::ContradictionCandidatesEnabled,
                ConfigKey::RetentionTransientTools,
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
                ConfigKey::MemoryAutoPromote,
                ConfigKey::HistorySummarizerContextLimitTokens,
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

    /// The user's file alone turns the review switch on, and a project's file can turn it off for
    /// its project. Off, a configuration names no review model and leaves source capture and
    /// candidates as their own keys set them. On, it names the model reviews run under and the model
    /// that decides stage 1, carries the two consents a review reads from, and contests a changed
    /// memory until the user picks another mode.
    #[test]
    fn the_users_file_alone_turns_the_review_on_with_its_model_and_evidence_consents() {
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

        // A project tier alone sets none of the keys.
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

        // Beside the user's yes a project's no counts, and the consents that the review alone turned on go with it.
        let no = serde_json::json!({ "memory_reviewer": { "enabled": false } });
        let yes = serde_json::json!({ "memory_reviewer": { "enabled": true } });
        let mut names_one = summarizer.clone();
        names_one["source_capture"] = serde_json::json!({ "enabled": true });
        let mut named = names_one.clone();
        named["contradiction_candidates"] = serde_json::json!({ "enabled": true });
        let malformed = serde_json::json!({ "memory_reviewer": { "enabled": "false" } });
        let number = serde_json::json!({ "memory_reviewer": { "enabled": 0 } });
        let null = serde_json::json!({ "memory_reviewer": { "enabled": null } });
        let nothing = serde_json::json!({});
        for (user, project, is_on, consents) in [
            (&summarizer, &no, false, [false, false]),
            (&names_one, &no, false, [true, false]),
            (&named, &no, false, [true, true]),
            (&summarizer, &yes, true, [true, true]),
            (&summarizer, &malformed, true, [true, true]),
            (&summarizer, &number, true, [true, true]),
            (&summarizer, &null, true, [true, true]),
            (&no, &malformed, false, [false, false]),
            (&nothing, &no, false, [false, false]),
            (&no, &no, false, [false, false]),
        ] {
            let (cfg, warnings) = merge_tiers_with_warnings(Some(user), Some(project));
            let case = format!("{user} beside {project}");
            assert_eq!(cfg.memory_reviewer.enabled, is_on, "{case}");
            let kept = [
                cfg.source_capture_enabled,
                cfg.contradiction_candidates_enabled,
            ];
            assert_eq!(kept, consents, "{case}");
            assert!(warnings.is_empty(), "{case}: {warnings:?}");
        }
        // A session with another key for the reviewer's provider is held back behind a project's no too: the no can go, and the review would then send its text under the daemon's key.
        let elsewhere = RouteDifferences {
            credentials: [("amazon-bedrock", CredentialDifference::Differs)].into(),
            ..RouteDifferences::default()
        };
        for (enabled, counts) in [(true, true), (false, false)] {
            let user = serde_json::json!({
                "history_summarizer": { "model": "openai/summarizer" },
                "memory_reviewer": { "enabled": enabled, "model": "amazon-bedrock/reviewer" },
            });
            for project in [None, Some(&no)] {
                let (cfg, _) = merge_tiers_with_warnings(Some(&user), project);
                assert_eq!(cfg.asks_under_other_keys("pi", &elsewhere), counts);
            }
        }
        let mut disabled = named.clone();
        disabled["history_summarizer"] = serde_json::json!({ "disable": true });
        assert!(!merge_tiers(Some(&disabled), None).memory_reviewer.by_user);
        for user in [None, Some(&no)] {
            let (cfg, warnings) = merge_tiers_with_warnings(user, Some(&yes));
            assert_eq!(cfg.memory_reviewer, MemoryReviewerConfig::default());
            assert!(!cfg.source_capture_enabled && !cfg.contradiction_candidates_enabled);
            assert_eq!(
                warnings,
                [
                    "ignoring /memory_reviewer/enabled from project tier; project tier may only turn it off"
                ]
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
            "memory": { "enabled": false, "auto_promote": false, "auto_capture": false },
            "source_capture": { "enabled": false },
            "memory_classifier": { "inject_docs": false }
        });
        let project = serde_json::json!({
            "history_summarizer": {
                "module_model": "evil/model",
                "module_fallback_models": ["evil/fb"],
                "model": "evil/model",
                "fallback_models": ["evil/fb"],
                "disable": true,
                "context_limit_tokens": 999
            },
            "execute_threshold_percentage": 10,
            "compaction": { "enabled": true, "edits": true },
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
                "pasted_text": { "enabled": true }
            },
            "terse_text_compression": { "enabled": true, "min_chars": 100 },
            "source_capture": { "enabled": true },
            "contradiction_candidates": { "enabled": true },
            "retention": { "transient_tools": ["bash"] },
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
            !cfg.memory_enabled,
            "project tier cannot turn memory back on"
        );
        assert!(
            !cfg.auto_promote,
            "project tier cannot turn auto-promotion back on"
        );
        assert!(
            !cfg.memory_auto_capture,
            "project tier cannot enable unattended capture"
        );
        assert!(
            !cfg.memory_pasted_text,
            "project tier cannot enable the storing of pasted blocks"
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
            assert!(cfg.project_doc_files_refused, "{files}");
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
        for block in [serde_json::json!(["A.md"]), serde_json::json!("A.md")] {
            let user = serde_json::json!({ "project_docs": block });
            let (cfg, _) = merge_tiers_with_warnings(Some(&user), None);
            assert_eq!(cfg.project_doc_files, default, "{block}");
            assert!(cfg.project_doc_files_refused, "{block}");
        }
    }

    /// The user tier sets the list, in order; the project tier is ignored with the user-tier-only
    /// warning.
    #[test]
    fn the_document_list_is_user_tier_only() {
        let user = serde_json::json!({ "project_docs": { "files": ["docs/ARCHITECTURE.md", "README.md"] } });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(!cfg.project_doc_files_refused);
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

    #[test]
    fn pasted_text_follows_the_user_tier_and_ignores_the_project_tier() {
        let user = serde_json::json!({ "memory": { "pasted_text": { "enabled": true } } });
        let project = serde_json::json!({ "memory": { "pasted_text": { "enabled": true } } });
        assert!(!merge_tiers(None, None).memory_pasted_text);
        assert!(merge_tiers(Some(&user), None).memory_pasted_text);
        let (cfg, warnings) = merge_tiers_with_warnings(None, Some(&project));
        assert!(!cfg.memory_pasted_text);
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
        assert_eq!(ConfigKey::ALL.len(), 38);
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

    /// The budget alias does not change `memory.injection_budget_tokens`, and the user-memory
    /// and document-injection keys are not read.
    #[test]
    fn an_unread_sibling_key_does_not_change_the_budget_or_the_defaults() {
        for (user, expected) in [
            (
                serde_json::json!({ "memory": { "injection_budget_tokens": 3_000, "budget_tokens": 9_000 } }),
                3_000.0,
            ),
            (
                serde_json::json!({ "memory": { "injection_budget_tokens": null, "budget_tokens": 1_280 } }),
                DEFAULT_MEMORY_BUDGET_TOKENS,
            ),
            (
                serde_json::json!({ "memory": { "injection_budget_tokens": "x", "budget_tokens": 1_280 } }),
                DEFAULT_MEMORY_BUDGET_TOKENS,
            ),
        ] {
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
            assert_eq!(cfg.memory_budget_tokens, expected, "{user}");
            assert!(
                warnings
                    .iter()
                    .all(|warning| !warning.contains("/memory/budget_tokens")),
                "{user}: {warnings:?}"
            );
        }

        let user = serde_json::json!({
            "user_memories": { "enabled": true },
            "memory_classifier": {
                "inject_docs": false,
                "tasks": { "review-user-memories": { "schedule": "daily" } }
            }
        });
        let project = serde_json::json!({
            "memory_classifier": {
                "inject_docs": false,
                "tasks": { "review-user-memories": { "schedule": "" } }
            }
        });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), Some(&project));
        assert!(!cfg.user_memory_collection_enabled);
        assert!(cfg.inject_docs);
        assert!(
            cfg.memory_classifier_review_user_memories_schedule
                .is_none()
        );
        assert!(warnings.is_empty(), "{warnings:?}");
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

    /// The nesting that the plugins' loaders are held to (`checkNesting` in their `fold-authority.ts`). Rejects a daemon whose JSON reader comes to take the 128th open container, or to refuse the 127th.
    #[test]
    fn a_tier_of_127_open_containers_is_read_and_one_of_128_is_refused() {
        let table: Value = serde_json::from_str(include_str!(
            "../../../packages/opencode-plugin/src/config/__fixtures__/tier-nesting.json"
        ))
        .unwrap();
        let (home, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let of_user = home.path().join("eidnara");
        let of_project = project.path().join(".eidnara");
        let read = memory_switch::reader_of(of_user.join("eidnara"));
        for row in table["rows"].as_array().unwrap() {
            let part = |of: &Value, key: &str| of[key].as_str().unwrap().to_owned();
            let inner = usize::try_from(row["levels"].as_u64().unwrap()).unwrap() - 1;
            let text = [
                part(&table, "head"),
                part(row, "open").repeat(inner),
                "1".to_owned(),
                part(row, "close").repeat(inner),
                part(&table, "tail"),
            ]
            .concat();
            for (dir, other) in [(&of_user, &of_project), (&of_project, &of_user)] {
                let _ = std::fs::remove_dir_all(other);
                std::fs::create_dir_all(dir).unwrap();
                std::fs::write(dir.join("eidnara.jsonc"), &text).unwrap();
                let cache = Mutex::default();
                let config = ConfigCache::effective_for_project(&cache, &read, project.path());
                assert_eq!(
                    (
                        !config.temporal_awareness,
                        config.admission == ConfigAdmission::Admitted
                    ),
                    (row["read"] == true, row["read"] == true),
                    "{} in {dir:?}",
                    row["name"]
                );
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
    fn tier_discovery_takes_the_first_file_that_stands_and_asks_for_no_target_of_a_projects_link() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("eidnara");
        let jsonc = dir.path().join("eidnara.jsonc");
        let json = dir.path().join("eidnara.json");
        let target = dir.path().join("target.jsonc");
        std::fs::write(&json, "{}").unwrap();
        std::fs::write(&target, "{}").unwrap();
        assert_eq!(discover_tier(base.clone()), SourceIdentity::of(&json));
        for leads_to in [&dir.path().join("missing"), &target] {
            std::os::unix::fs::symlink(leads_to, &jsonc).unwrap();
            assert_eq!(discover_user_tier(base.clone()).path, jsonc);
            let named = discover_tier(base.clone());
            assert_eq!(named, SourceIdentity::of(&json));
            let (read, tier) = read_discovered(Some(dir.path()), named, &Arc::default());
            assert_eq!(
                read,
                SourceIdentity::of(&jsonc),
                "the link is the tier's file"
            );
            assert!(read.error, "one that leads to a file counts as any other");
            assert_ne!(read.stamp, SourceIdentity::of(&target).stamp);
            assert!(tier.value.is_none() && tier.warning.is_some());
            std::fs::remove_file(&jsonc).unwrap();
        }
        std::fs::remove_file(&json).unwrap();
        let absent = discover_tier(base);
        assert_eq!(absent.path, jsonc);
        assert_eq!(absent.stamp, None);
    }

    /// `findTierFile` of the plugins chooses the same file. A link that names itself fails the look at its target for root
    /// as well.
    #[test]
    fn a_project_link_whose_target_cannot_be_looked_up_is_chosen_and_refused() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path().join("user.jsonc");
        let project = dir.path().join("project");
        let base = project.join(".eidnara/eidnara");
        let jsonc = base.with_extension("jsonc");
        let json = base.with_extension("json");
        std::fs::create_dir_all(project.join(".eidnara")).unwrap();
        std::fs::write(&user, r#"{ "history_summarizer": { "model": "a/b" } }"#).unwrap();
        let mut cache = ConfigCache::default();
        let mut load = || cache.effective_with_warnings(Some(&user), &project);
        assert!(load().0.eidnara_folds(), "without a project's file");

        symlink("eidnara.json", &json).unwrap();
        for (beside, chosen) in [
            (None, &json),
            (Some("gone"), &jsonc),
            (Some("eidnara.jsonc"), &jsonc),
        ] {
            if let Some(target) = beside {
                let _ = std::fs::remove_file(&jsonc);
                symlink(target, &jsonc).unwrap();
            }
            assert_eq!(discover_tier(base.clone()).path, *chosen, "{beside:?}");
            let (effective, warnings) = load();
            assert!(!effective.eidnara_folds(), "{beside:?}");
            let refusal = format!(
                "config file .eidnara/{} of the bound project could not be read (",
                chosen.file_name().unwrap().display()
            );
            assert!(
                (warnings.iter()).any(|warning| warning.starts_with(&refusal)),
                "{warnings:?}"
            );
        }
    }

    /// The built-in guidance assets must each carry exactly one section marker,
    /// the same rule `resolve_user_guidance_override` applies to an override.
    #[test]
    fn built_in_guidance_assets_carry_one_eidnara_marker_each() {
        for asset in crate::prompt_surface::every_guidance() {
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
        let (reference, mut reference_warnings) = merge_tiers_with_warnings(
            Some(&serde_json::from_str(&std::fs::read_to_string(&user).unwrap()).unwrap()),
            Some(
                &serde_json::from_str(
                    &std::fs::read_to_string(hostile.join(".eidnara/eidnara.jsonc")).unwrap(),
                )
                .unwrap(),
            ),
        );
        assert!(!reference_warnings.is_empty());
        let unknown = |file: String| {
            format!(r#"config file {file}: the schema does not hold "user_memories""#)
        };
        let of_the_user = unknown(user.display().to_string());
        let of_the_project = unknown(".eidnara/eidnara.jsonc of the bound project".to_owned());
        reference_warnings.extend([of_the_user.clone(), of_the_project]);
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
            assert_eq!(quiet_warnings, [of_the_user.as_str()]);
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
            r#"{ "history_summarizer": { "model": "rejected/model", "modle": "typo" }, "memory": { "enabled": false } }"#,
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
        assert!(!rejected.memory_enabled);
        // The opt-out that holds stays out of the reason and of the `configuration unresolved` warning.
        let reason = "unknown key history_summarizer.modle in the user tier";
        assert_eq!(
            rejected.admission,
            ConfigAdmission::Unresolved {
                reason: reason.to_string()
            }
        );
        assert_eq!(
            rejected_warnings,
            [
                "/memory/enabled in the rejected user tier reads as false and still holds; memory is off".to_string(),
                format!(
                    "configuration unresolved ({reason}); the last admitted document of the user tier stays in effect; no session newly takes Eidnara's folding"
                ),
            ]
        );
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
            (key, serde_json::Value::from("0"))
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

        // The read refuses a final symlink, with a target and without, so each load warns and is
        // unresolved. Creating the target keeps the link's own stamp.
        std::os::unix::fs::symlink("generated.jsonc", &tier).unwrap();
        settle();
        for target in [None, Some(r#"{ "memory": { "enabled": true } }"#)] {
            if let Some(text) = target {
                std::fs::write(project.join(".eidnara/generated.jsonc"), text).unwrap();
            }
            let (linked, warnings) = cache.effective_with_warnings(Some(&user), &project);
            assert!(
                matches!(linked.admission, ConfigAdmission::Unresolved { .. }),
                "{target:?}: {warnings:?}"
            );
            assert!(!linked.memory_enabled, "{target:?}");
            assert!(
                warnings
                    .iter()
                    .any(|warning| warning.contains("could not be read")),
                "{target:?}: {warnings:?}"
            );
            assert!(cache.merged.is_none(), "the link's stamp describes no read");
        }
    }

    #[test]
    fn a_project_tier_relinked_to_a_target_with_its_cached_mtime_is_never_memoized() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("project");
        let tier = project.join(".eidnara/eidnara.jsonc");
        let target = project.join(".eidnara/target.jsonc");
        std::fs::create_dir_all(project.join(".eidnara")).unwrap();
        std::fs::write(&tier, r#"{ "memory": { "enabled": false } }"#).unwrap();
        settle();
        let mut cache = ConfigCache::default();
        cache.effective_with_warnings(None, &project);
        assert!(cache.merged.is_some());

        // The link's `lstat` stamp differs from the read file's, and the bounded
        // read opens with `NOFOLLOW`, so the relinked tier reads as unreadable.
        std::fs::rename(&tier, &target).unwrap();
        std::os::unix::fs::symlink("target.jsonc", &tier).unwrap();
        settle();
        let (relinked, warned) = cache.effective_with_warnings(None, &project);
        let unresolved = matches!(relinked.admission, ConfigAdmission::Unresolved { .. });
        assert!(unresolved, "{warned:?}");
        assert!(cache.merged.is_none(), "a link entry describes no read");

        std::fs::write(&target, "{}").unwrap();
        backdate_mtime(&target);
        let (edited, warnings) = cache.effective_with_warnings(None, &project);
        assert!(
            matches!(edited.admission, ConfigAdmission::Unresolved { .. }),
            "{warnings:?}"
        );
        let refusal = "config file .eidnara/eidnara.jsonc of the bound project could not be read (";
        assert!(
            warnings.iter().any(|warning| warning.starts_with(refusal)),
            "{warnings:?}"
        );
    }

    /// A tool that keeps settings in a repository puts a link in the place of the user's file. The daemon reads the file
    /// behind it, as the plugins do, and serves it from the memo. An edit of that file, a link turned to another file,
    /// also to one that was changed earlier, and a link that leads nowhere each count at the next load. The path stays
    /// the link's own: the status shows it, and a relative guidance file lies beside it.
    #[test]
    fn a_user_file_behind_a_link_is_read_and_memoized_by_the_file_it_names() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config");
        let link = config.join("eidnara/eidnara.jsonc");
        let project = dir.path().join("project");
        std::fs::create_dir_all(config.join("eidnara")).unwrap();
        std::fs::create_dir_all(&project).unwrap();
        let settings = |model: &str| {
            serde_json::json!({
                "history_summarizer": { "model": model },
                "memory": { "pasted_text": { "enabled": true } }
            })
            .to_string()
        };
        let turn = |target: &Path| {
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(target, &link).unwrap();
        };
        let (first, second) = (dir.path().join("first"), dir.path().join("second"));
        std::fs::write(&second, settings("model-b")).unwrap();
        std::fs::write(&first, settings("model-a")).unwrap();
        turn(&first);
        settle();

        let xdg = config.to_str().unwrap();
        let mut cache = ConfigCache::default();
        let models = |cache: &mut ConfigCache| {
            let (effective, warnings) = cache.effective_for_env(Some(xdg), None, &project);
            assert_eq!(effective.admission, ConfigAdmission::Admitted);
            assert!(warnings.is_empty(), "{warnings:?}");
            assert_eq!(effective.user_config_path.as_deref(), Some(link.as_path()));
            effective.model_chain.clone()
        };
        assert_eq!(models(&mut cache), ["model-a"]);
        assert!(cache.merged.is_some(), "the memo knows the file behind it");
        assert!(cache.pasted_text_enabled(Some(xdg), None));

        std::fs::write(&first, settings("model-c")).unwrap();
        assert_eq!(models(&mut cache), ["model-c"], "an edit behind the link");
        turn(&second);
        assert_eq!(models(&mut cache), ["model-b"], "another target");

        // A link to nothing is a file that does not read, so the settings that were admitted last stay.
        std::fs::remove_file(&second).unwrap();
        let (effective, warnings) = cache.effective_for_env(Some(xdg), None, &project);
        assert_eq!(effective.model_chain, ["model-b"]);
        let refusal = format!("config file {} could not be read (", link.display());
        assert!(
            warnings.iter().any(|warning| warning.starts_with(&refusal)),
            "{warnings:?}"
        );
        assert!(!cache.pasted_text_enabled(Some(xdg), None));
        std::fs::write(&second, settings("model-d")).unwrap();
        assert_eq!(models(&mut cache), ["model-d"], "the target is back");
    }

    /// What a file is and how large it is counts behind the user's link too. The load runs on a thread of its own, so one
    /// that waits for a writer of the pipe fails the test and does not hold it.
    #[test]
    fn a_user_link_to_a_pipe_a_directory_or_an_oversized_file_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config");
        let link = config.join("eidnara/eidnara.jsonc");
        std::fs::create_dir_all(config.join("eidnara")).unwrap();
        let mode = rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR;
        rustix::fs::mkfifoat(rustix::fs::CWD, dir.path().join("pipe"), mode).unwrap();
        std::fs::create_dir(dir.path().join("directory")).unwrap();
        let limit = usize::try_from(MAX_CONFIG_TIER_BYTES).unwrap();
        std::fs::write(dir.path().join("oversized"), vec![b' '; limit + 1]).unwrap();
        for (target, fault) in [
            ("pipe", "not a regular file"),
            ("directory", "not a regular file"),
            ("oversized", "config file exceeds 1048576 bytes"),
        ] {
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(dir.path().join(target), &link).unwrap();
            let (done, loaded) = std::sync::mpsc::channel();
            let (xdg, project) = (config.clone(), dir.path().join("project"));
            std::thread::spawn(move || {
                let load = ConfigCache::default().effective_for_env(xdg.to_str(), None, &project);
                let _ = done.send((load.0.admission.clone(), load.1));
            });
            let (admission, warnings) = loaded
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap_or_else(|_| panic!("the load of a link to the {target} does not end"));
            let refusal = format!(
                "config file {} could not be read ({fault}); it turns memory off for every session that starts before it reads, unless an earlier version that this daemon accepted stands in for it",
                link.display()
            );
            assert!(warnings.contains(&refusal), "{target}: {warnings:?}");
            assert!(matches!(admission, ConfigAdmission::Unresolved { .. }));
        }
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
            !effective.memory_enabled,
            "a malformed tier may hold an opt-out"
        );
        assert!(matches!(
            effective.admission,
            ConfigAdmission::Unresolved { .. }
        ));
        let off = |tier: &str, file: &str| {
            format!(
                "the {tier} tier ({file}) gives no JSON object and may hold an opt-out; memory is off for every session bound before it reads"
            )
        };
        assert!(
            warnings[0].contains("every tool's result is transient"),
            "{}",
            warnings[0]
        );
        let repeats = warnings.clone();
        let warnings = &warnings[1..];
        assert_eq!(warnings.len(), 5, "{warnings:?}");
        assert_eq!(
            warnings[..2],
            [
                off("user", user.to_str().unwrap()),
                off("project", ".eidnara/eidnara.jsonc of the bound project")
            ]
        );
        assert!(
            warnings[2].starts_with(&format!(
                "config file {} is not valid JSONC (",
                user.display()
            )),
            "the user tier's file is named by its path: {}",
            warnings[2]
        );
        assert!(
            warnings[3].starts_with(
                "config file .eidnara/eidnara.jsonc of the bound project could not be read ("
            ),
            "a directory at the project config path is unreadable, not missing: {}",
            warnings[3]
        );
        assert!(
            warnings[4].starts_with(&format!(
                "configuration unresolved ({}; {});",
                warnings[2], warnings[3]
            )),
            "{}",
            warnings[4]
        );

        // The cached read keeps reporting the failure until the file changes.
        let (_, repeated) = cache.effective_with_warnings(Some(&user), &project);
        assert_eq!(repeated, repeats);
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
        assert_eq!(repaired_warnings.len(), 3, "{repaired_warnings:?}");
        assert_eq!(
            repaired_warnings[0],
            off("project", ".eidnara/eidnara.jsonc of the bound project")
        );
        assert!(repaired_warnings[1].contains("could not be read"));

        // A missing tier is an ordinary absent tier and warns about nothing.
        std::fs::remove_dir(&project_file).unwrap();
        let (admitted, admitted_warnings) = cache.effective_with_warnings(Some(&user), &project);
        assert!(!admitted.memory_enabled);
        assert!(admitted_warnings.is_empty(), "{admitted_warnings:?}");
        std::fs::remove_file(&user).unwrap();
        let (_, silent) = cache.effective_with_warnings(Some(&user), &project);
        assert!(silent.is_empty(), "{silent:?}");
    }

    /// The warnings identify the refused config file by its project-relative path, and the one on memory by its name, because the daemon log outlives the project binding.
    #[test]
    fn a_refused_project_file_is_named_without_the_projects_directory() {
        for name in ["eidnara.jsonc", "eidnara.json"] {
            let project = tempfile::tempdir().unwrap();
            let file = project.path().join(".eidnara").join(name);
            std::fs::create_dir(file.parent().unwrap()).unwrap();
            let mut cache = ConfigCache::default();
            let off = format!(
                "the project tier (.eidnara/{name} of the bound project) gives no JSON object and may hold an opt-out; memory is off for every session bound before it reads"
            );
            let mut refused_with = |fault: &str| {
                let refusal = format!(
                    "config file .eidnara/{name} of the bound project {fault}; it turns memory off for every session that starts before it reads, unless an earlier version that this daemon accepted stands in for it"
                );
                let unresolved = format!(
                    "configuration unresolved ({refusal}); no admitted document of the project tier is held, so its settings outside memory stand at their defaults; no session newly takes Eidnara's folding"
                );
                let (_, warnings) = cache.effective_with_warnings(None, project.path());
                assert_eq!(warnings, [off.clone(), refusal, unresolved]);
            };
            std::fs::write(&file, "{\n  memory: 1 }").unwrap();
            refused_with("is not valid JSONC (key must be a string at line 2 column 3)");
            std::fs::write(&file, b"\xff").unwrap();
            refused_with("could not be read (invalid utf-8 sequence of 1 bytes from index 0)");
            std::fs::write(&file, vec![b' '; (1 << 20) + 1]).unwrap();
            refused_with("could not be read (config file exceeds 1048576 bytes)");
            std::fs::remove_file(&file).unwrap();
            std::os::unix::fs::symlink(".", &file).unwrap();
            let link_refused = io::Error::from_raw_os_error(libc::ELOOP);
            refused_with(&format!("could not be read ({link_refused})"));
            std::fs::remove_file(&file).unwrap();
            std::fs::create_dir(&file).unwrap();
            refused_with("could not be read (not a regular file)");
        }
    }

    /// Each key that names a model reads `anthropic/ claude` as Pi does, in the one spelling that every later comparison
    /// takes. The spaces inside a name are part of it. The chain's own reading is in the parity fixture as well.
    #[test]
    fn the_white_space_around_a_models_provider_is_no_part_of_its_name() {
        let user = serde_json::json!({
            "history_summarizer": {
                "model": " anthropic / claude-opus ",
                "fallback_models": ["anthropic/claude-opus", "org/ team/ model", "bare "]
            },
            "memory_reviewer": {
                "model": "anthropic/\tclaude-review",
                "stage1_model": "anthropic /claude-stage",
                "classifier": "anthropic/ claude-class"
            },
            "memory": { "statement_reading": { "enabled": true, "model": "anthropic/ claude-read" } }
        });
        let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
        assert_eq!(
            cfg.model_chain,
            ["anthropic/claude-opus", "org/team/ model", "bare"]
        );
        let reviewer = &cfg.memory_reviewer;
        assert_eq!(
            [
                &reviewer.model,
                &reviewer.stage1_model,
                &reviewer.classifier,
                &cfg.statement_reading.model
            ]
            .map(Option::as_deref),
            [
                Some("anthropic/claude-review"),
                Some("anthropic/claude-stage"),
                Some("anthropic/claude-class"),
                Some("anthropic/claude-read")
            ]
        );
        assert!(warnings.is_empty(), "{warnings:?}");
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

    /// Walks a JSON pointer through nested `properties` objects of the plugin schema.
    fn schema_declares(schema: &Value, pointer: &str) -> bool {
        let mut node = schema;
        for segment in pointer.split('/').filter(|segment| !segment.is_empty()) {
            match node
                .get("properties")
                .and_then(|properties| properties.get(segment))
            {
                Some(next) => node = next,
                None => return false,
            }
        }
        true
    }

    /// Every pointer `ConfigKey::ALL` reads resolves to a property in the embedded plugin schema.
    /// The failure names each pointer the schema does not declare.
    #[test]
    fn every_config_key_pointer_resolves_in_the_plugin_schema() {
        let schema: Value = serde_json::from_str(PLUGIN_CONFIG_SCHEMA)
            .expect("the plugin config schema asset parses");
        let missing: Vec<&str> = ConfigKey::ALL
            .iter()
            .copied()
            .filter(|key| !schema_declares(&schema, key.pointer()))
            .map(|key| key.pointer())
            .collect();
        assert!(
            missing.is_empty(),
            "ConfigKey pointers absent from the plugin schema: {missing:?}"
        );
    }

    /// `eidnara doctor --force` writes a user tier that names no setting. It resolves like one that
    /// holds the default of each top-level key of the plugin schema that has one. A leaf whose
    /// default stands in no such default object is not compared.
    #[test]
    fn a_user_tier_that_names_no_setting_resolves_like_one_that_names_every_default() {
        let schema: Value = serde_json::from_str(PLUGIN_CONFIG_SCHEMA)
            .expect("the plugin config schema asset parses");
        let every_default: serde_json::Map<String, Value> = schema["properties"]
            .as_object()
            .expect("the schema declares its top-level keys")
            .iter()
            .filter_map(|(key, leaf)| Some((key.clone(), leaf.get("default")?.clone())))
            .collect();
        assert!(every_default.contains_key("memory"), "{every_default:?}");
        for user in [
            serde_json::json!({ "$schema": schema["$id"] }),
            Value::Object(every_default),
        ] {
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
            assert_eq!(cfg, DaemonConfig::default(), "{user}");
            assert!(warnings.is_empty(), "{user}: {warnings:?}");
        }
    }

    /// A user tier that sets one of the six keys absent from the plugin schema leaves every
    /// daemon field at its built-in default and adds no warning. Those keys are
    /// `/memory/budget_tokens`, `/memory/user_profile_budget_tokens`,
    /// `/memory_classifier/inject_docs`, `/memory_classifier/tasks/review-user-memories/schedule`,
    /// `/user_memories/enabled`, and `/prompt_surface/guidance_override_text`.
    #[test]
    fn a_user_tier_key_absent_from_the_plugin_schema_leaves_the_default() {
        let defaults = DaemonConfig::default();
        let cases = [
            serde_json::json!({ "memory": { "budget_tokens": 9_000 } }),
            serde_json::json!({ "memory": { "user_profile_budget_tokens": 2_500 } }),
            serde_json::json!({ "memory_classifier": { "inject_docs": false } }),
            serde_json::json!({
                "memory_classifier": {
                    "tasks": { "review-user-memories": { "schedule": "0 * * * *" } }
                }
            }),
            serde_json::json!({ "user_memories": { "enabled": true } }),
            serde_json::json!({
                "prompt_surface": {
                    "guidance_override_text": "## Eidnara\n\nNot from a tier."
                }
            }),
        ];
        for user in cases {
            let (cfg, warnings) = merge_tiers_with_warnings(Some(&user), None);
            assert_eq!(cfg, defaults, "{user}");
            assert!(warnings.is_empty(), "{user}: {warnings:?}");
        }
    }
}

#[cfg(test)]
mod source_capture_parity {
    use super::memory_switch::load_of_route;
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
            let (config, warnings) = load_of_route(home.path(), project.path());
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
    use super::memory_switch::load_of_route;
    use super::*;

    const FIXTURE: &str = include_str!(
        "../../../packages/opencode-plugin/src/config/__fixtures__/fold-authority-parity.json"
    );

    type Outcome = (Option<Vec<String>>, String, Option<bool>, bool);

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
            (row.get("expected_edits_alone"))
                .is_some_and(|alone| alone.as_bool().expect("a boolean")),
        )
    }

    fn outcome(config: &DaemonConfig) -> Outcome {
        let admitted = config.admission == ConfigAdmission::Admitted;
        let (folds, alone) = (
            Some(config.eidnara_folds()),
            admitted && config.edits_alone(),
        );
        assert_eq!(config.serves_edits(), folds == Some(true) || alone);
        match &config.admission {
            ConfigAdmission::Admitted => {
                let chain = Some(config.model_chain.clone());
                (chain, "admitted".to_string(), folds, alone)
            }
            ConfigAdmission::Unresolved { .. } => (None, "unresolved".to_string(), folds, alone),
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
        let (config, warnings) = load_of_route(home, project);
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
        // Whether the text gives an object. One that gives none turns each switch of memory off where nothing was admitted.
        for (rejected_text, gives_object) in [
            (r#"{ "history_summarizer": { "model": "model-b" } "#, false),
            (
                r#"{ "history_summarizer": { "model": "model-b", "fallback_models": ["c", 3] } }"#,
                true,
            ),
            (
                r#"{ "history_summarizer": { "model": "model-b", "modle": "c" } }"#,
                true,
            ),
            (
                r#"{ "compaction": { "enabled": "false" }, "history_summarizer": { "model": "model-b" } }"#,
                true,
            ),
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
                DaemonConfig {
                    memory_enabled: gives_object,
                    auto_promote: gives_object,
                    memory_auto_capture: gives_object,
                    auto_search: AutoSearchConfig {
                        enabled: gives_object,
                        ..DaemonConfig::default().auto_search
                    },
                    transient_tools: if gives_object {
                        TransientTools::default()
                    } else {
                        TransientTools::every()
                    },
                    ..DaemonConfig::default()
                },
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
            // No earlier document says whose results are transient by now.
            let listed = match gives_object {
                true => TransientTools::default(),
                false => TransientTools::every(),
            };
            assert_eq!(rejected.transient_tools, listed, "{rejected_text}");
            assert_eq!(
                DaemonConfig {
                    admission: ConfigAdmission::Admitted,
                    transient_tools: TransientTools::default(),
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
        let holds = |tier| {
            format!(
                "/memory/enabled in the rejected {tier} tier reads as false and still holds; memory is off"
            )
        };
        let not_boolean = |tier| {
            format!("/memory/enabled in the {tier} tier is not a literal boolean; memory is off")
        };
        for (user_text, project_text, warned) in [
            (
                r#"{
                    "memory": { "enabled": false },
                    "execute_threshold_percentage": 80,
                    "compaction": { "enabled": "false" },
                    "history_summarizer": { "model": "a/b" }
                }"#,
                "{}",
                vec![holds("user")],
            ),
            (
                r#"{ "history_summarizer": { "model": "a/b" } }"#,
                r#"{
                    "memory": { "enabled": false },
                    "execute_threshold_percentage": 80,
                    "history_summarizer": { "modle": "c/d" }
                }"#,
                vec![holds("project")],
            ),
            (
                r#"{
                    "memory": { "enabled": "false" },
                    "execute_threshold_percentage": 80,
                    "compaction": { "enabled": "false" },
                    "history_summarizer": { "model": "a/b" }
                }"#,
                "{}",
                vec![not_boolean("user"), holds("user")],
            ),
            (
                r#"{ "history_summarizer": { "model": "a/b" } }"#,
                r#"{
                    "memory": { "enabled": "false" },
                    "execute_threshold_percentage": 80,
                    "history_summarizer": { "modle": "c/d" }
                }"#,
                vec![not_boolean("project"), holds("project")],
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

            let (config, warnings) = load(home.path(), project.path());

            assert!(
                matches!(config.admission, ConfigAdmission::Unresolved { .. }),
                "{user_text} {project_text}"
            );
            assert!(!config.memory_enabled, "{user_text} {project_text}");
            assert!(
                warnings
                    .iter()
                    .filter(|warning| warning.contains("/memory/enabled"))
                    .map(|warning| super::memory_switch::ahead_of_the_file(warning))
                    .eq(warned.iter().map(String::as_str)),
                "{warnings:?}"
            );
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
        assert!(!broken_project.memory_enabled);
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
mod memory_switch {
    use super::*;

    /// One load: the user's and the project's file, each rewritten where a text is given and left as it is for `None`, and what the load reads.
    struct Load {
        user: Option<&'static str>,
        project: Option<&'static str>,
        memory_enabled: bool,
        admitted: bool,
        /// Each warning that names `/memory/enabled`, but for the file at its end.
        warned: &'static [&'static str],
    }

    fn write_tier(dir: PathBuf, text: Option<&str>, mtime: i64) {
        let Some(text) = text else { return };
        let file = dir.join("eidnara.jsonc");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&file, text).unwrap();
        filetime::set_file_mtime(&file, filetime::FileTime::from_unix_time(mtime, 0)).unwrap();
    }

    /// Runs `loads` through one [`ConfigCache`] and returns a line for each that reads otherwise than it says.
    fn misread(name: &str, loads: &[Load]) -> Vec<String> {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let mut cache = ConfigCache::default();
        let mut misread = Vec::new();
        for (number, load) in (1_i64..).zip(loads) {
            let mtime = number * 1_000;
            write_tier(home.path().join("eidnara"), load.user, mtime);
            write_tier(project.path().join(".eidnara"), load.project, mtime);
            let (config, warnings) =
                cache.effective_for_env(home.path().to_str(), None, project.path());
            let warned = warnings
                .iter()
                .filter(|warning| warning.contains("/memory/enabled"))
                .map(|warning| ahead_of_the_file(warning));
            if config.memory_enabled != load.memory_enabled
                || (config.admission == ConfigAdmission::Admitted) != load.admitted
                || !warned.eq(load.warned.iter().copied())
            {
                misread.push(format!(
                    "{name}, load {number}: memory_enabled={}, {:?}, {warnings:?}",
                    config.memory_enabled, config.admission
                ));
            }
        }
        misread
    }

    /// A warning on a wrong form without the file at its end.
    pub(super) fn ahead_of_the_file(warning: &str) -> &str {
        warning.split(" (").next().unwrap()
    }

    const USER_NOT_BOOLEAN: &str =
        "/memory/enabled in the user tier is not a literal boolean; memory is off";
    const PROJECT_NOT_BOOLEAN: &str =
        "/memory/enabled in the project tier is not a literal boolean; memory is off";
    const USER_HOLDS: &str =
        "/memory/enabled in the rejected user tier reads as false and still holds; memory is off";
    const PROJECT_HOLDS: &str = "/memory/enabled in the rejected project tier reads as false and still holds; memory is off";

    const OFF: &str = r#"{ "memory": { "enabled": false } }"#;
    const OFF_ELSEWHERE: &str = r#"{ "memory.enabled": false }"#;
    const ON: &str = r#"{ "memory": { "enabled": true } }"#;
    const STRING: &str = r#"{ "memory": { "enabled": "false" } }"#;
    const NUMBER: &str = r#"{ "memory": { "enabled": 0 } }"#;
    const NULL: &str = r#"{ "memory": { "enabled": null } }"#;
    const NO_OBJECT: &str = r#"{ "memory": false }"#;
    const OFF_REJECTED: &str =
        r#"{ "memory": { "enabled": false }, "compaction": { "modle": 1 } }"#;
    const ON_REJECTED: &str = r#"{ "memory": { "enabled": true }, "compaction": { "modle": 1 } }"#;
    const REJECTED: &str = r#"{ "compaction": { "modle": 1 } }"#;

    #[test]
    fn memory_reads_off_wherever_a_parsed_tier_does_not_leave_it_on() {
        let load = |user, project, memory_enabled, admitted, warned| Load {
            user,
            project,
            memory_enabled,
            admitted,
            warned,
        };
        let user = |text, on, admitted, warned| load(Some(text), None, on, admitted, warned);
        let project = |text, on, admitted, warned| load(None, Some(text), on, admitted, warned);
        let rows: [(&str, &[Load]); 19] = [
            (
                "a first load, as behind a restart, of a rejected file that names no switch, in the user's tier and then in the project's",
                &[
                    user(REJECTED, true, false, &[]),
                    project(REJECTED, true, false, &[]),
                ],
            ),
            (
                "a string in the user's tier, then a refused file that names no switch and one that holds the string too, then a true in the project's",
                &[
                    user(STRING, false, true, &[USER_NOT_BOOLEAN]),
                    user(REJECTED, false, false, &[USER_NOT_BOOLEAN]),
                    user(
                        r#"{ "memory": { "enabled": "false" }, "compaction": { "modle": 1 } }"#,
                        false,
                        false,
                        &[USER_NOT_BOOLEAN, USER_NOT_BOOLEAN, USER_HOLDS],
                    ),
                    user(STRING, false, true, &[USER_NOT_BOOLEAN]),
                    project(
                        ON,
                        false,
                        true,
                        &[
                            "ignoring /memory/enabled from project tier; project tier may only turn it off",
                            USER_NOT_BOOLEAN,
                        ],
                    ),
                ],
            ),
            (
                "a number in the project's tier",
                &[project(NUMBER, false, true, &[PROJECT_NOT_BOOLEAN])],
            ),
            (
                "the user's false and the project's string",
                &[load(
                    Some(OFF),
                    Some(STRING),
                    false,
                    true,
                    &[PROJECT_NOT_BOOLEAN],
                )],
            ),
            (
                "the project's false and the user's string",
                &[load(
                    Some(STRING),
                    Some(OFF),
                    false,
                    true,
                    &[USER_NOT_BOOLEAN],
                )],
            ),
            (
                "the user's false, then a string, then false again, then null",
                &[
                    user(OFF, false, true, &[]),
                    user(STRING, false, true, &[USER_NOT_BOOLEAN]),
                    user(OFF, false, true, &[]),
                    user(NULL, false, true, &[USER_NOT_BOOLEAN]),
                ],
            ),
            (
                "the project's false, then a number, then false again, then a memory that is no object",
                &[
                    project(OFF, false, true, &[]),
                    project(NUMBER, false, true, &[PROJECT_NOT_BOOLEAN]),
                    project(OFF, false, true, &[]),
                    project(NO_OBJECT, false, true, &[PROJECT_NOT_BOOLEAN]),
                ],
            ),
            (
                "a plain user file beside a project's true, then rejected ones that say false and hold a string, then both tiers rejected, cut short and plain",
                &[
                    load(Some("{}"), Some(ON), true, true, &[]),
                    user(OFF_REJECTED, false, false, &[USER_HOLDS]),
                    user(
                        r#"{ "memory": { "enabled": "false" }, "compaction": { "modle": 1 } }"#,
                        false,
                        false,
                        &[USER_NOT_BOOLEAN, USER_HOLDS],
                    ),
                    project(
                        OFF_REJECTED,
                        false,
                        false,
                        &[USER_NOT_BOOLEAN, USER_HOLDS, PROJECT_HOLDS],
                    ),
                    load(Some("{"), Some("{"), true, false, &[]),
                    load(Some("{}"), Some("{}"), true, true, &[]),
                ],
            ),
            (
                "a plain project file, then a rejected one that says false, then one whose memory is no object",
                &[
                    project("{}", true, true, &[]),
                    project(OFF_REJECTED, false, false, &[PROJECT_HOLDS]),
                    project(
                        r#"{ "memory": true, "compaction": { "modle": 1 } }"#,
                        false,
                        false,
                        &[PROJECT_NOT_BOOLEAN, PROJECT_HOLDS],
                    ),
                ],
            ),
            (
                "a plain user file, then one that says false and is cut short",
                &[
                    user("{}", true, true, &[]),
                    user(r#"{ "memory": { "enabled": false }"#, true, false, &[]),
                ],
            ),
            (
                "null in the user's tier",
                &[user(NULL, false, true, &[USER_NOT_BOOLEAN])],
            ),
            (
                "null in the project's tier",
                &[project(NULL, false, true, &[PROJECT_NOT_BOOLEAN])],
            ),
            (
                "a memory that is no object in the user's tier",
                &[user(NO_OBJECT, false, true, &[USER_NOT_BOOLEAN])],
            ),
            (
                "a memory that is no object in the project's tier",
                &[project(
                    r#"{ "memory": null }"#,
                    false,
                    true,
                    &[PROJECT_NOT_BOOLEAN],
                )],
            ),
            (
                "a plain user file, then false beside a compaction switch that is a string",
                &[
                    user("{}", true, true, &[]),
                    user(
                        r#"{ "memory": { "enabled": false }, "compaction": { "enabled": "true" } }"#,
                        false,
                        false,
                        &[USER_HOLDS],
                    ),
                ],
            ),
            (
                "no user file, then a rejected one that says false",
                &[
                    load(None, None, true, true, &[]),
                    user(OFF_REJECTED, false, false, &[USER_HOLDS]),
                ],
            ),
            (
                "no project file, then a rejected one that says false",
                &[
                    load(None, None, true, true, &[]),
                    project(OFF_REJECTED, false, false, &[PROJECT_HOLDS]),
                ],
            ),
            (
                "a literal true in the user's tier",
                &[user(ON, true, true, &[])],
            ),
            (
                "the user's false, then a rejected file that says true, in the user's tier and then in the project's",
                &[
                    user(OFF, false, true, &[]),
                    user(ON_REJECTED, false, false, &[]),
                    project(ON_REJECTED, false, false, &[]),
                ],
            ),
        ];

        let misread: Vec<_> = rows
            .iter()
            .flat_map(|(name, loads)| misread(name, loads))
            .collect();

        assert!(misread.is_empty(), "{}", misread.join("\n"));
    }

    /// The daemon names a key that names the switch and is not the switch. The README writes the switch as `memory.enabled`, so `{ "memory.enabled": false }` is what a reader of it types into the file, and `enable` is the same slip inside `memory`. A loader that takes either key without a warning that names it fails here. What such a key makes of memory, [`a_switch_in_another_spelling_turns_memory_off_and_never_on`] holds.
    #[test]
    fn a_key_that_names_the_memory_switch_and_is_not_it_is_warned_of() {
        let cases = [
            (r#"{ "memory.enabled": false }"#, r#""memory.enabled""#),
            (
                r#"{ "memory": { "enable": false } }"#,
                r#""enable" in "memory""#,
            ),
        ];
        for (text, key) in cases {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            write_tier(home.path().join("eidnara"), Some(text), 1_000);
            let (_, warnings) = ConfigCache::default().effective_for_env(
                home.path().to_str(),
                None,
                project.path(),
            );
            assert!(
                warnings.iter().any(|warning| warning.contains(key)),
                "{text}: no warning names the key {key}: {warnings:?}"
            );
        }
    }

    /// What `text` gives as the only file, the user's or a project's: the configuration, and the warnings behind the words that name the file. Each has to name it. No text here touches folding or the admission, so both stand as without a file.
    fn read_alone(user_tier: bool, text: &str) -> (DaemonConfig, Vec<String>) {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let dir = tier_dir(user_tier, home.path(), project.path());
        write_tier(dir.clone(), Some(text), 1_000);
        let (config, warnings) =
            ConfigCache::default().effective_for_env(home.path().to_str(), None, project.path());
        assert_eq!(config.admission, ConfigAdmission::Admitted, "{text}");
        assert!(config.compaction_enabled, "{text}");
        let file = if user_tier {
            dir.join("eidnara.jsonc").display().to_string()
        } else {
            ".eidnara/eidnara.jsonc of the bound project".to_owned()
        };
        let front = format!("config file {file}: ");
        let told = warnings.iter().map(|warning| {
            let told = warning.strip_prefix(&front);
            told.unwrap_or_else(|| panic!("{text}: {warning}"))
                .to_owned()
        });
        (Arc::unwrap_or_clone(config), told.collect())
    }

    /// The rule of README.md's section "Configuration" for the switch in another spelling or place, its readings worked by hand. `@` stands for the value: `false`, a string and `null` turn memory off in either file, also beside a nested `true` and in a second block, and `true` sets nothing. A reader of the nested key alone, one that lets a nested `true` stand over a misplaced opt-out, one that takes the string `"true"` for the boolean, and one whose warning leaves the file or the key out fail here. The first string stands for a value that no warning may hold.
    #[test]
    fn a_switch_in_another_spelling_turns_memory_off_and_never_on() {
        let spellings = [
            (r#"{ "memory.enabled": @ }"#, r#""memory.enabled""#),
            (r#"{ "MEMORY.Enable": @ }"#, r#""MEMORY.Enable""#),
            (r#"{ "Enabled": @ }"#, r#""Enabled""#),
            (r#"{ "enable": @ }"#, r#""enable""#),
            (
                r#"{ "memory": { "enable": @ } }"#,
                r#""enable" in "memory""#,
            ),
            (
                r#"{ "memory": { "Enabled": @, "enabled": true } }"#,
                r#""Enabled" in "memory""#,
            ),
            (
                r#"{ "memory": { "enabled": true }, "Memory.enabled": @ }"#,
                r#""Memory.enabled""#,
            ),
        ];
        let blocks = [
            (
                r#"{ "Memory": { "enabled": @ } }"#,
                r#""enabled" in "Memory""#,
            ),
            (
                r#"{ "MEMORY": { "ENABLE": @ }, "memory": { "enabled": true } }"#,
                r#""ENABLE" in "MEMORY""#,
            ),
        ];
        for user_tier in [true, false] {
            for (value, on, effect) in [
                ("false", false, "counts as false"),
                (r#""value-of-the-file""#, false, "counts as false"),
                (r#""true""#, false, "counts as false"),
                ("null", false, "counts as false"),
                ("1", false, "counts as false"),
                ("[true]", false, "counts as false"),
                (r#"{ "enabled": true }"#, false, "counts as false"),
                ("true", true, "sets nothing"),
            ] {
                let line = |key| format!("{key} {effect} (the switch is /memory/enabled)");
                for (text, key) in spellings {
                    let (config, told) = read_alone(user_tier, &text.replace('@', value));
                    assert_eq!(told, [line(key)], "{text} {value}");
                    assert_eq!(config.memory_enabled, on, "{text} {value}");
                    assert!(config.auto_promote, "{text} {value}");
                }
                for (text, key) in blocks {
                    let (config, told) = read_alone(user_tier, &text.replace('@', value));
                    let block = key.rsplit(' ').next().unwrap();
                    let block = format!("{block} sets nothing (the block is /memory)");
                    assert_eq!(told, [format!("{block}; {}", line(key))], "{text} {value}");
                    assert_eq!(config.memory_enabled, on, "{text} {value}");
                }
            }
        }
    }

    /// The rule's other rows, in either file: the text, whether memory and promotion are on behind it, and what the warning says. A reader that lets a misplaced `true` undo a nested `false`, one that stops at the first block of a file, whose keys stand in byte order, one that takes every unknown key inside `memory` for an opt-out, one that matches a key by one changed letter, by another separator, by its first and last name or behind a trim of its spaces, one that reads the dotted key inside `memory` too, one that takes the place that the warning names for a key, one that reads a misplaced `memory.auto_promote` more strictly than the nested key, and one that reads more than the switch in a `Memory` fail here.
    #[test]
    fn the_other_keys_that_the_schema_does_not_hold_are_named_and_change_no_more_than_the_rule_says()
     {
        const BLOCK: &str = r#""Memory" sets nothing (the block is /memory)"#;
        const BLOCK_OFF: &str = r#""Memory" counts as false (the switch is /memory/enabled)"#;
        const PROMOTE_OFF: &str =
            r#""memory.auto_promote" counts as false (the switch is /memory/auto_promote)"#;
        const PROMOTE: &str =
            r#""memory.auto_promote" sets nothing (the switch is /memory/auto_promote)"#;
        let unknown = |keys: &str| format!("the schema does not hold {keys}");
        let rows = [
            (r#"{ "Memory": false }"#, false, true, BLOCK_OFF.to_owned()),
            (r#"{ "Memory": true }"#, false, true, BLOCK_OFF.to_owned()),
            (r#"{ "Memory": null }"#, false, true, BLOCK_OFF.to_owned()),
            (r#"{ "Memory": {} }"#, true, true, BLOCK.to_owned()),
            (
                r#"{ "Memory": false, "memory": { "enabled": true } }"#,
                false,
                true,
                BLOCK_OFF.to_owned(),
            ),
            (
                r#"{ "Memory": "off", "memory.enabled": true }"#,
                false,
                true,
                format!(
                    r#"{BLOCK_OFF}; "memory.enabled" sets nothing (the switch is /memory/enabled)"#
                ),
            ),
            (
                r#"{ "Memory.auto_promote": false, "compaction.enabled": false, "enabl": false, "enabled2": false, "memory.enabl": false, "memory.enabled2": false }"#,
                true,
                true,
                unknown(
                    r#""Memory.auto_promote", "compaction.enabled", "enabl", "enabled2", "memory.enabl", "memory.enabled2""#,
                ),
            ),
            (
                r#"{ "memory": { "enabl": false, "enables": false } }"#,
                true,
                true,
                unknown(r#""enabl" in "memory", "enables" in "memory""#),
            ),
            (
                r#"{ "memory": { "enabled": false }, "memory.enabled": true }"#,
                false,
                true,
                r#""memory.enabled" sets nothing (the switch is /memory/enabled)"#.to_owned(),
            ),
            (
                r#"{ "memory": { "Enabled": true, "enabled": false } }"#,
                false,
                true,
                r#""Enabled" in "memory" sets nothing (the switch is /memory/enabled)"#.to_owned(),
            ),
            (
                r#"{ "memory": { "enabled": false }, "Memory": {} }"#,
                false,
                true,
                BLOCK.to_owned(),
            ),
            (
                r#"{ "memory": { "enabled": false }, "Memory": { "enabled": true } }"#,
                false,
                true,
                format!(
                    r#"{BLOCK}; "enabled" in "Memory" sets nothing (the switch is /memory/enabled)"#
                ),
            ),
            (
                r#"{ "MEMORY": { "auto_promote": false }, "Memory": { "auto_capture": false } }"#,
                true,
                true,
                format!("{}; {BLOCK}", BLOCK.replace("Memory", "MEMORY")),
            ),
            (
                r#"{ "memory.auto_promote": false }"#,
                true,
                false,
                PROMOTE_OFF.to_owned(),
            ),
            (
                r#"{ "memory": { "auto_promote": true }, "memory.auto_promote": false }"#,
                true,
                false,
                PROMOTE_OFF.to_owned(),
            ),
            (
                r#"{ "memory": { "auto_promote": false }, "memory.auto_promote": true }"#,
                true,
                false,
                PROMOTE.to_owned(),
            ),
            (
                r#"{ "memory.auto_promote": "false" }"#,
                true,
                false,
                PROMOTE_OFF.to_owned(),
            ),
            (
                r#"{ "memory.auto_promote": null }"#,
                true,
                false,
                PROMOTE_OFF.to_owned(),
            ),
            (
                r#"{ "enabeld": false, "memory_enabled": false, "memory.budget_tokens": 1, "memory.auto_search.enabled": false }"#,
                true,
                true,
                unknown(
                    r#""enabeld", "memory.auto_search.enabled", "memory.budget_tokens", "memory_enabled""#,
                ),
            ),
            (
                r#"{ "memory": { "budget_tokens": 0, "enabeld": false, "disabled": true } }"#,
                true,
                true,
                unknown(
                    r#""budget_tokens" in "memory", "disabled" in "memory", "enabeld" in "memory""#,
                ),
            ),
            (
                r#"{ "memory": { "memory.enable": false, "memory.enabled": false } }"#,
                true,
                true,
                unknown(r#""memory.enable" in "memory", "memory.enabled" in "memory""#),
            ),
            (
                r#"{ " enabled": false, "/memory/enabled": false, "enabled ": false, "memory/enabled": false }"#,
                true,
                true,
                unknown(r#"" enabled", "/memory/enabled", "enabled ", "memory/enabled""#),
            ),
            (
                r#"{ "a\nb": 1, "Enabled": false }"#,
                false,
                true,
                format!(
                    r#""Enabled" counts as false (the switch is /memory/enabled); {}"#,
                    unknown(r#""a\nb""#)
                ),
            ),
        ];
        for user_tier in [true, false] {
            let (without, _) = read_alone(user_tier, "{}");
            for (text, on, promotes, warning) in &rows {
                let (config, told) = read_alone(user_tier, text);
                assert_eq!(told, [warning.as_str()], "{text}");
                let expected = DaemonConfig {
                    memory_enabled: *on,
                    auto_promote: *promotes,
                    user_config_path: config.user_config_path.clone(),
                    ..without.clone()
                };
                assert_eq!(config, expected, "{text}");
            }
            // A key of another block reads as before, and so does what the schema holds.
            let (config, told) = read_alone(
                user_tier,
                r#"{ "$schema": "s", "verifier": { "enable": false }, "smart_drops": true }"#,
            );
            assert_eq!((config.memory_enabled, told), (true, Vec::new()));
        }
    }

    /// The product's own switch at the top level, whose `false` is written as it should be in the user's file and not in a project's. It turns memory off and nothing else, for every project or for the one, and no `true` of either file brings memory back over the other's opt-out. A file with a literal `true`, or without either switch, reads as no file does, and is not warned of. A rule that also turns folding off, one that takes the user's `true` for an opt-in, and one that lets a project's value reach another project fail here.
    #[test]
    fn the_products_switch_turns_memory_off_for_the_projects_its_file_covers_and_nothing_on() {
        for user_tier in [true, false] {
            let tells = if user_tier {
                r#""enabled" counts as false (it takes a boolean)"#
            } else {
                r#""enabled" counts as false (the switch is /memory/enabled)"#
            };
            let (without, told) = read_alone(user_tier, "{}");
            assert!(without.memory_enabled && told.is_empty(), "{told:?}");
            let same = |config: DaemonConfig| DaemonConfig {
                user_config_path: without.user_config_path.clone(),
                ..config
            };
            for text in [
                r#"{ "enabled": true }"#,
                r#"{ "memory": { "enabled": true } }"#,
                r#"{ "enabled": true, "memory": {} }"#,
            ] {
                let (config, told) = read_alone(user_tier, text);
                assert_eq!(
                    (same(config), told),
                    (without.clone(), Vec::new()),
                    "{text}"
                );
            }
            let (config, told) = read_alone(
                user_tier,
                r#"{ "enabled": true, "memory": { "enabled": false } }"#,
            );
            assert_eq!((config.memory_enabled, told), (false, Vec::new()));
            for (value, warned) in [
                ("false", !user_tier),
                (r#""no""#, true),
                (r#""true""#, true),
                ("null", true),
                ("1", true),
                ("[true]", true),
                (r#"{ "enabled": true }"#, true),
            ] {
                for text in [
                    format!(r#"{{ "enabled": {value} }}"#),
                    format!(r#"{{ "enabled": {value}, "memory": {{ "enabled": true }} }}"#),
                ] {
                    let (config, told) = read_alone(user_tier, &text);
                    let off = DaemonConfig {
                        memory_enabled: false,
                        ..without.clone()
                    };
                    assert_eq!(same(config), off, "{text}");
                    assert_eq!(told, vec![tells; usize::from(warned)], "{text}");
                }
            }
        }

        const PRODUCT_ON: &str = r#"{ "enabled": true }"#;
        const PRODUCT_OFF: &str = r#"{ "enabled": false }"#;
        for (user, project, on, elsewhere) in [
            (PRODUCT_ON, OFF, false, true),
            (PRODUCT_ON, PRODUCT_OFF, false, true),
            (ON, PRODUCT_OFF, false, true),
            (OFF, PRODUCT_ON, false, false),
            (PRODUCT_OFF, PRODUCT_ON, false, false),
            (PRODUCT_OFF, ON, false, false),
            (PRODUCT_ON, PRODUCT_ON, true, true),
        ] {
            let home = tempfile::tempdir().unwrap();
            let [project_root, other] = [(); 2].map(|()| tempfile::tempdir().unwrap());
            write_tier(home.path().join("eidnara"), Some(user), 1_000);
            write_tier(project_root.path().join(".eidnara"), Some(project), 1_000);
            let mut cache = ConfigCache::default();
            let mut read = |root: &Path| {
                let (config, _) = cache.effective_for_env(home.path().to_str(), None, root);
                config.memory_enabled
            };
            let read = (read(project_root.path()), read(other.path()));
            assert_eq!(read, (on, elsewhere), "{user} {project}");
        }

        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let folds = r#"{ "history_summarizer": { "model": "a/b" }, "cache_ttl": "30m" }"#;
        write_tier(home.path().join("eidnara"), Some(folds), 1_000);
        let load = || {
            let mut cache = ConfigCache::default();
            cache.effective_for_env(home.path().to_str(), None, project.path())
        };
        let without = load().0;
        assert!(without.eidnara_folds() && without.memory_enabled);
        write_tier(project.path().join(".eidnara"), Some(PRODUCT_OFF), 1_000);
        let off = DaemonConfig {
            memory_enabled: false,
            ..(*without).clone()
        };
        assert_eq!(*load().0, off);
    }

    /// A file that the daemon refuses for another of its settings keeps its own opt-out in another spelling, over the document that stands in for it, and the warnings name the key and the file. Its promotion stays off as well. A reader that takes the stand-in's switch alone, or the nested key alone, fails here.
    #[test]
    fn a_refused_file_keeps_an_opt_out_in_another_spelling() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let dir = home.path().join("eidnara");
        let mut cache = ConfigCache::default();
        let mut load = |text, mtime| {
            write_tier(dir.clone(), Some(text), mtime);
            cache.effective_for_env(home.path().to_str(), None, project.path())
        };
        assert!(load(ON, 1_000).0.memory_enabled);
        let refused = r#"{ "memory.auto_promote": false, "memory.enabled": false, "memory": { "enabled": true }, "compaction": { "modle": 1 } }"#;
        let (config, warnings) = load(refused, 2_000);
        assert!(!config.memory_enabled && !config.auto_promote);
        let file = dir.join("eidnara.jsonc");
        let named = format!(
            r#"config file {}: "memory.auto_promote" counts as false (the switch is /memory/auto_promote); "memory.enabled" counts as false (the switch is /memory/enabled)"#,
            file.display()
        );
        assert_eq!(warnings[..2], [named.as_str(), USER_HOLDS]);
    }

    /// A file that the daemon refuses for another of its settings keeps its own no to promotion, to capture and to the search hint, over the document that stands in for it. With the file right again the switch is on.
    #[test]
    fn a_refused_file_keeps_its_no_to_promotion_and_to_capture() {
        type Reads = fn(&DaemonConfig) -> bool;
        let switches: [(&str, &str, Reads); 3] = [
            ("auto_promote", r#""auto_promote": false"#, |config| {
                config.auto_promote
            }),
            ("auto_capture", r#""auto_capture": false"#, |config| {
                config.memory_auto_capture
            }),
            (
                "auto_search/enabled",
                r#""auto_search": { "enabled": false }"#,
                |config| config.auto_search.enabled,
            ),
        ];
        for (tier, user_tier) in [("user", true), ("project", false)] {
            for (leaf, member, reads) in switches {
                let home = tempfile::tempdir().unwrap();
                let project = tempfile::tempdir().unwrap();
                let dir = tier_dir(user_tier, home.path(), project.path());
                let mut cache = ConfigCache::default();
                let mut load = |text: &str, mtime| {
                    write_tier(dir.clone(), Some(text), mtime);
                    cache.effective_for_env(home.path().to_str(), None, project.path())
                };
                let yes = member.replace("false", "true");
                assert!(reads(
                    &load(&format!(r#"{{ "memory": {{ {yes} }} }}"#), 1_000).0
                ));

                let refused =
                    format!(r#"{{ "memory": {{ {member} }}, "compaction": {{ "modle": 1 }} }}"#);
                let (config, warnings) = load(&refused, 2_000);

                assert_ne!(config.admission, ConfigAdmission::Admitted);
                assert!(config.memory_enabled && !reads(&config), "{tier}: {leaf}");
                let told = format!(
                    "/memory/{leaf} in the rejected {tier} tier reads as false and still holds"
                );
                assert!(warnings.contains(&told), "{warnings:?}");
                assert!(reads(&load("{}", 3_000).0), "{tier}: {leaf}");
            }
        }
    }

    /// A project may turn the user's search hint on again, also where the user's file is refused for another of its settings; one that says nothing of it leaves the user's no. A daemon that holds the refused file's no over the project's word fails here, and so does one that takes a project's silence for a yes.
    #[test]
    fn a_projects_search_hint_stays_on_over_a_refused_users_no() {
        for (own, on) in [
            (
                r#"{ "memory": { "auto_search": { "enabled": true } } }"#,
                true,
            ),
            (r#"{ "memory": { "auto_search": {} } }"#, false),
            ("{}", false),
        ] {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let mut cache = ConfigCache::default();
            let mut load = |text: &str, mtime| {
                write_tier(home.path().join("eidnara"), Some(text), mtime);
                write_tier(project.path().join(".eidnara"), Some(own), mtime);
                let load = cache.effective_for_env(home.path().to_str(), None, project.path());
                let admitted = load.0.admission == ConfigAdmission::Admitted;
                (admitted, load.0.auto_search.enabled)
            };
            assert_eq!(load("{}", 1_000), (true, true), "{own}");
            let refused = r#"{ "memory": { "auto_search": { "enabled": false } }, "compaction": { "modle": 1 } }"#;
            assert_eq!(load(refused, 2_000), (false, on), "{own}");
        }
    }

    /// `memory.auto_capture` as one key at the top of a project's file, as our texts write the name, turns capture off with anything but a `true` and nothing on, in exactly these letters. A reader that takes a `false` alone fails here. In the user's file it stays a key that the schema does not hold, for the look at that file to tell the user of.
    #[test]
    fn a_projects_auto_capture_as_one_key_turns_capture_off() {
        const COUNTS: &str =
            r#""memory.auto_capture" counts as false (the switch is /memory/auto_capture)"#;
        const NOTHING: &str =
            r#""memory.auto_capture" sets nothing (the switch is /memory/auto_capture)"#;
        for (text, on, told) in [
            (r#"{ "memory.auto_capture": false }"#, false, COUNTS),
            (
                r#"{ "memory.auto_capture": false, "memory": { "auto_capture": true } }"#,
                false,
                COUNTS,
            ),
            (r#"{ "memory.auto_capture": true }"#, true, NOTHING),
            (
                r#"{ "memory.auto_capture": true, "memory": { "auto_capture": false } }"#,
                false,
                NOTHING,
            ),
            (r#"{ "memory.auto_capture": "false" }"#, false, COUNTS),
            (r#"{ "memory.auto_capture": null }"#, false, COUNTS),
            (r#"{ "memory.auto_capture": 0 }"#, false, COUNTS),
            (
                r#"{ "memory.auto_capture": [true], "memory": { "auto_capture": true } }"#,
                false,
                COUNTS,
            ),
            (
                r#"{ "Memory.auto_capture": false }"#,
                true,
                r#"the schema does not hold "Memory.auto_capture""#,
            ),
        ] {
            let (config, warnings) = read_alone(false, text);
            assert_eq!(config.memory_auto_capture, on, "{text}");
            assert_eq!(warnings, [told], "{text}");
        }
        let (config, warnings) = read_alone(true, r#"{ "memory.auto_capture": false }"#);
        assert!(config.memory_auto_capture);
        assert_eq!(
            warnings,
            [r#"the schema does not hold "memory.auto_capture""#]
        );
    }

    /// A key that a later schema adds under such a name would turn memory off in every older build that has the rule, and a top-level `memory.auto_promote` or `memory.auto_capture` would turn promotion or capture off there. The schema's own three are `enabled`, `memory` and the block's `enabled`.
    #[test]
    fn the_schema_holds_no_other_key_that_the_rule_reads_as_a_memory_switch() {
        let schema: Value = serde_json::from_str(PLUGIN_CONFIG_SCHEMA).unwrap();
        let turning_off = |holder: &Value, tier: fn(&str) -> Value| {
            let keys = holder["properties"].as_object().unwrap().keys();
            let off = keys.filter(|key| memory_enabled_at(&tier(key)) == Some(false));
            off.cloned().collect::<std::collections::BTreeSet<_>>()
        };
        let top = turning_off(&schema, |key| serde_json::json!({ key: false }));
        assert_eq!(top.iter().collect::<Vec<_>>(), ["enabled", "memory"]);
        let block = turning_off(
            &schema["properties"]["memory"],
            |key| serde_json::json!({ "memory": { key: false } }),
        );
        assert_eq!(block.iter().collect::<Vec<_>>(), ["enabled"]);
        for one_key in [AUTO_PROMOTE_AS_ONE_KEY, AUTO_CAPTURE_AS_ONE_KEY] {
            assert!(schema["properties"].get(one_key).is_none(), "{one_key}");
        }
    }

    /// The user's file is read under a configuration home whose name is no UTF-8, named by `XDG_CONFIG_HOME` or by `HOME`. The readers take the home from the environment, so the test starts itself as a child under such a home, and the child prints what they read. A reader that takes the name through `std::env::var` finds no home, and memory stays on.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_configuration_home_whose_name_is_no_utf8_is_read() {
        use std::os::unix::ffi::OsStrExt;
        const CHILD: &str = "EIDNARA_CONFIG_HOME_TEST_CHILD";
        if std::env::var_os(CHILD).is_some() {
            let project = tempfile::tempdir().unwrap();
            let cache = Mutex::default();
            let config = ConfigCache::effective_for_project(&cache, &read_tier, project.path());
            println!(
                "memory_enabled={} user_config_path={:?} contradiction_candidates={}",
                config.memory_enabled,
                config.user_config_path,
                ConfigCache::default().contradiction_candidates_enabled()
            );
            return;
        }
        let module = module_path!().split_once("::").unwrap().1;
        for (variable, directory) in [("XDG_CONFIG_HOME", ""), ("HOME", ".config")] {
            let scratch = tempfile::tempdir().unwrap();
            let home = scratch
                .path()
                .join(std::ffi::OsStr::from_bytes(b"home-\xff"));
            let text = r#"{ "memory": { "enabled": false }, "contradiction_candidates": { "enabled": true } }"#;
            write_tier(home.join(directory).join("eidnara"), Some(text), 1_000);
            let child = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "--nocapture"])
                .arg(format!(
                    "{module}::{}",
                    stringify!(a_configuration_home_whose_name_is_no_utf8_is_read)
                ))
                .env_remove("XDG_CONFIG_HOME")
                .env_remove("HOME")
                .env(CHILD, "1")
                .env(variable, &home)
                .output()
                .unwrap();
            let printed = String::from_utf8_lossy(&child.stdout);
            assert!(
                printed.contains("memory_enabled=false user_config_path=Some(")
                    && printed.contains("contradiction_candidates=true"),
                "{variable}: {printed}"
            );
        }
    }

    /// A number other than 0, and the JSON types the table leaves out, as the value and as `memory`. Each follows a literal `true` of its tier, which a value that is no boolean does not keep.
    #[test]
    fn a_switch_of_any_other_json_type_reads_memory_off_behind_a_literal_true() {
        const OTHER_TYPES: [&str; 6] = [
            r#"{ "memory": { "enabled": 1 } }"#,
            r#"{ "memory": { "enabled": [true] } }"#,
            r#"{ "memory": { "enabled": { "enabled": true } } }"#,
            r#"{ "memory": 1 }"#,
            r#"{ "memory": "true" }"#,
            r#"{ "memory": [{ "enabled": true }] }"#,
        ];
        let load = |user, project, memory_enabled, warned| Load {
            user,
            project,
            memory_enabled,
            admitted: true,
            warned,
        };
        let mut misread = Vec::new();
        for text in OTHER_TYPES {
            let loads = [
                load(Some(ON), None, true, &[]),
                load(Some(text), None, false, &[USER_NOT_BOOLEAN]),
            ];
            misread.extend(self::misread(&format!("the user's {text}"), &loads));
            let loads = [
                load(None, Some(ON), true, &[]),
                load(None, Some(text), false, &[PROJECT_NOT_BOOLEAN]),
            ];
            misread.extend(self::misread(&format!("the project's {text}"), &loads));
        }

        assert!(misread.is_empty(), "{}", misread.join("\n"));
    }

    #[test]
    fn a_memory_switch_that_is_no_boolean_leaves_the_fold_with_eidnara() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let text =
            r#"{ "history_summarizer": { "model": "a/b" }, "memory": { "enabled": "true" } }"#;
        write_tier(home.path().join("eidnara"), Some(text), 1_000);

        let (config, _) =
            ConfigCache::default().effective_for_env(home.path().to_str(), None, project.path());

        assert!(!config.memory_enabled);
        assert_eq!(config.admission, ConfigAdmission::Admitted);
        assert!(config.eidnara_folds());
    }

    const USER_HELD: &str = "the last admitted document of the user tier stays in effect";
    const PROJECT_HELD: &str = "the last admitted document of the project tier stays in effect";
    const USER_UNREAD: &str = "no admitted document of the user tier is held, so its settings outside memory stand at their defaults";
    const PROJECT_UNREAD: &str = "no admitted document of the project tier is held, so its settings outside memory stand at their defaults";
    const USER_IN_PART: &str = "no admitted document of the user tier is held, so the file applies without its history_summarizer and compaction blocks";
    const PROJECT_IN_PART: &str = "no admitted document of the project tier is held, so the file applies without its history_summarizer and compaction blocks";

    /// Each row loads two files ahead, where it gives them, and then the user's and the project's file of its fault, and holds the clause of each failed tier and whether a route's load leaves memory on. A tier may hold a document, an absence or nothing ahead of its fault.
    #[test]
    fn the_unresolved_line_says_what_stands_for_each_failed_tier() {
        const PLAIN: &str = "{}";
        const EMPTY: &str = "";
        const NO_OBJECT: &str = "[]";
        const REJECTED: &str = r#"{ "compaction": { "modle": 1 } }"#;
        type Files = (Option<&'static str>, Option<&'static str>);
        let rows: [(Option<Files>, Files, &str, bool); 15] = [
            (None, (Some(EMPTY), None), USER_UNREAD, true),
            (None, (None, Some(EMPTY)), PROJECT_UNREAD, true),
            (None, (Some(NO_OBJECT), None), USER_UNREAD, true),
            (None, (None, Some(NO_OBJECT)), PROJECT_UNREAD, true),
            (None, (Some(REJECTED), None), USER_IN_PART, false),
            (None, (None, Some(REJECTED)), PROJECT_IN_PART, false),
            (Some((None, None)), (Some(EMPTY), None), USER_UNREAD, true),
            (
                Some((None, None)),
                (None, Some(EMPTY)),
                PROJECT_UNREAD,
                true,
            ),
            (Some((None, None)), (Some(REJECTED), None), USER_HELD, false),
            (
                Some((None, None)),
                (None, Some(REJECTED)),
                PROJECT_HELD,
                false,
            ),
            (
                Some((Some(PLAIN), Some(PLAIN))),
                (Some(EMPTY), Some(NO_OBJECT)),
                &format!(
                    "{USER_HELD}; {PROJECT_HELD} in place of .eidnara/eidnara.jsonc of the bound project"
                ),
                false,
            ),
            (
                Some((Some(PLAIN), Some(PLAIN))),
                (Some(REJECTED), Some(REJECTED)),
                &format!("{USER_HELD}; {PROJECT_HELD}"),
                false,
            ),
            (
                Some((Some(PLAIN), None)),
                (Some(EMPTY), Some(EMPTY)),
                &format!("{USER_HELD}; {PROJECT_UNREAD}"),
                true,
            ),
            // The project's tier fails with a document of its file held, or whole: neither undoes what the user's unread file turned off.
            (
                Some((None, Some(PLAIN))),
                (Some(EMPTY), Some(EMPTY)),
                &format!("{USER_UNREAD}; {PROJECT_HELD}"),
                true,
            ),
            (
                None,
                (Some(EMPTY), Some(REJECTED)),
                &format!("{USER_UNREAD}; {PROJECT_IN_PART}"),
                true,
            ),
        ];
        for (number, (ahead, fault, clauses, unread)) in rows.into_iter().enumerate() {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let mut cache = ConfigCache::default();
            let routes = Mutex::new(ConfigCache::default());
            let reader = reader_of(home.path().join("eidnara/eidnara"));
            let mut load = |(user, own): Files, mtime| {
                write_tier(home.path().join("eidnara"), user, mtime);
                write_tier(project.path().join(".eidnara"), own, mtime);
                let of_route = ConfigCache::effective_for_project(&routes, &reader, project.path());
                let (config, warnings) =
                    cache.effective_for_env(home.path().to_str(), None, project.path());
                (of_route.memory_enabled, config, warnings)
            };
            if let Some(ahead) = ahead {
                assert!(load(ahead, 1_000).0, "row {number}");
            }
            let (served, config, warnings) = load(fault, 2_000);
            let ConfigAdmission::Unresolved { reason } = &config.admission else {
                panic!("row {number} is admitted");
            };
            assert_eq!(
                warnings.last().unwrap(),
                &format!(
                    "configuration unresolved ({reason}); {clauses}; no session newly takes Eidnara's folding"
                ),
                "row {number}"
            );
            assert_eq!(served, !unread, "row {number}");
            assert_eq!(config.memory_enabled, !unread, "row {number}");
        }
    }

    /// One of the tier's two files is held, and the other cannot be read when it comes to stand beside it or in its place. The clause names what gives the settings, and the file whose missing version closes a portable binding's memory.
    #[test]
    fn the_unresolved_line_names_an_unread_file_beside_a_held_document_of_the_other_name() {
        for (user_tier, held, unread) in [
            (true, "eidnara.json", "eidnara.jsonc"),
            (true, "eidnara.jsonc", "eidnara.json"),
            (false, "eidnara.json", "eidnara.jsonc"),
            (false, "eidnara.jsonc", "eidnara.json"),
        ] {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let (name, dir) = if user_tier {
                ("user", home.path().join("eidnara"))
            } else {
                ("project", project.path().join(".eidnara"))
            };
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(dir.join(held), "{}").unwrap();
            let mut cache = ConfigCache::default();
            let mut load = || cache.effective_for_env(home.path().to_str(), None, project.path());
            assert_eq!(load().1, [""; 0]);
            // Discovery takes the `eidnara.json` only where no `eidnara.jsonc` stands.
            if unread == "eidnara.json" {
                std::fs::remove_file(dir.join(held)).unwrap();
            }
            std::fs::write(dir.join(unread), "{").unwrap();
            let (_, warnings) = load();
            let clauses = format!(
                "; the last admitted document of the {name} tier stays in effect, and no whole version of {unread} is held, so a portable binding made under this configuration reaches no memory until it ends; no session newly takes Eidnara's folding"
            );
            let line = warnings.last().unwrap();
            assert!(line.ends_with(&clauses), "{line}");
        }
    }

    /// The daemon's reader, with the user's tier at `user`.
    pub(super) fn reader_of(
        user: PathBuf,
    ) -> impl Fn(Option<&Path>, &Arc<TierConfig>) -> Option<TierRead> + Send + Sync {
        move |project_root, held| match project_root {
            Some(_) => read_tier(project_root, held),
            None => Some(read_discovered(
                None,
                discover_user_tier(user.clone()),
                held,
            )),
        }
    }

    /// What a route's open loads where the user's configuration directory is `home`. That load prints its warnings, so those here are of a load by `effective_for_env`, which reads the same but where a user's `eidnara.jsonc` that cannot be looked up stands beside an `eidnara.json`.
    pub(super) fn load_of_route(home: &Path, project: &Path) -> (Arc<DaemonConfig>, Vec<String>) {
        let read = reader_of(home.join("eidnara/eidnara"));
        let config = ConfigCache::effective_for_project(&Mutex::default(), &read, project);
        let (read, warnings) =
            ConfigCache::default().effective_for_env(home.to_str(), None, project);
        assert_eq!(read, config, "the warnings are of another reading");
        (config, warnings)
    }

    /// A miss `age` ago, by a lookup that took no time.
    fn missed_ago(age: Duration) -> Option<(Instant, Instant)> {
        let missed = Instant::now().checked_sub(age).unwrap();
        Some((missed, missed))
    }

    /// The directory of a tier's files: the user's below `home`, or the project's own.
    fn tier_dir(user_tier: bool, home: &Path, project: &Path) -> PathBuf {
        if user_tier {
            home.join("eidnara")
        } else {
            project.join(".eidnara")
        }
    }

    /// What `cache` holds of the user's tier, or of the project it admitted longest ago.
    fn held(cache: &mut ConfigCache, user_tier: bool) -> &mut Admitted {
        if user_tier {
            cache.admitted_user.as_mut().unwrap()
        } else {
            &mut cache.admitted_projects[0].1
        }
    }

    /// A second miss inside the wait leaves the document standing, one from the wait to the upper age gives it up, and one behind that age is a first miss again. The wait runs from the end of the first lookup to the beginning of the second, and the upper age from the beginning of the first to the end of the second. The lookups' times are given, so nothing here waits. A loader that takes any second miss for a removal fails the second row.
    #[test]
    fn a_second_miss_inside_the_wait_leaves_the_document_standing() {
        let tier = |value| {
            Arc::new(TierConfig {
                value,
                ..TierConfig::default()
            })
        };
        let start = Instant::now();
        let instant = Duration::from_millis(1);
        let mut held = Admitted {
            load: 1,
            at: 1,
            tier: tier(Some(parse_tier(OFF).unwrap().0)),
            seen: start - instant,
        };
        let mut stands = |looked| {
            let mut read = tier(None);
            assert!(held.misses_file(&mut read, looked));
            (read.value.is_some(), held.tier.missed.unwrap())
        };
        let lookup = |began, took| (start + began, start + began + took);
        let slow = Duration::from_secs(1);
        let first = lookup(Duration::ZERO, slow);
        assert_eq!(stands(first), (true, first));
        assert!(stands(lookup(slow + REMOVAL_WAIT - instant, slow)).0);
        assert!(!stands(lookup(slow + REMOVAL_WAIT, instant)).0);
        let upper_age = crate::OPEN_LOAD_BOUND + REMOVAL_WAIT;
        assert!(!stands(lookup(upper_age - slow, slow)).0);
        let late = lookup(upper_age - slow, slow + instant);
        assert_eq!(stands(late), (true, late), "a first miss again");
        let slower = (late.1 + instant, late.0 + upper_age + instant);
        assert_eq!(stands(slower), (true, slower), "it began inside the wait");
    }

    /// A load that answers from the held document has read no file, so its answer replaces no admission, however late the load began.
    #[test]
    fn a_document_that_stands_in_for_its_missing_file_replaces_no_admission() {
        let tier = |missed| TierConfig {
            missed,
            ..TierConfig::default()
        };
        let held = Admitted {
            load: 1,
            at: 1,
            tier: Arc::new(tier(None)),
            seen: Instant::now(),
        };
        assert!(held.gives_way_to(2, &tier(None)));
        assert!(!held.gives_way_to(2, &tier(missed_ago(Duration::ZERO))));
    }

    /// A load misses the user's file in one save's gap, and no load sees it back ahead of a second save's gap. The test sets the miss back by hand in place of waiting. The second gap's first load answers from the held document and admits nothing: the file breaks behind it, and the document still stands.
    #[test]
    fn an_old_miss_and_a_second_gap_leave_the_opt_out_held() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let file = home.path().join("eidnara/eidnara.jsonc");
        write_tier(home.path().join("eidnara"), Some(OFF), 1_000);
        let cache = Mutex::new(ConfigCache::default());
        let reader = reader_of(home.path().join("eidnara/eidnara"));
        let load = || ConfigCache::effective_for_project(&cache, &reader, project.path());
        assert!(!load().memory_enabled);
        std::fs::remove_file(&file).unwrap();
        assert!(!load().memory_enabled, "the first gap");
        {
            let mut cache = cache.lock().unwrap();
            let held = &mut cache.admitted_user.as_mut().unwrap().tier;
            let upper_age = crate::OPEN_LOAD_BOUND + REMOVAL_WAIT;
            Arc::make_mut(held).missed = missed_ago(upper_age + Duration::from_millis(1));
        }
        assert!(!load().memory_enabled, "the second gap");
        std::fs::write(&file, "{").unwrap();
        assert!(!load().memory_enabled, "the document is held");
    }

    /// The miss is young enough when the second lookup begins, and too old when it ends. A loader that measures up to the lookup's beginning takes the two gaps, which lie further apart than the upper age, for one removal.
    #[test]
    fn a_second_lookup_that_ends_behind_the_upper_age_leaves_the_opt_out_held() {
        for (user_tier, off) in [
            (true, OFF),
            (false, OFF),
            (true, OFF_ELSEWHERE),
            (false, OFF_ELSEWHERE),
        ] {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(user_tier, home.path(), project.path());
            write_tier(dir.clone(), Some(off), 1_000);
            let cache = Arc::new(Mutex::new(ConfigCache::default()));
            let reader = reader_of(home.path().join("eidnara/eidnara"));
            let first = ConfigCache::effective_for_project(&cache, &reader, project.path());
            assert!(!first.memory_enabled, "user tier: {user_tier}");
            std::fs::remove_dir_all(&dir).unwrap();
            let missing = Arc::clone(&cache);
            let slow = move |root: Option<&Path>, tier: &Arc<TierConfig>| {
                if root.is_none() == user_tier {
                    // Set behind the lookup's beginning, so the miss is young enough there however late this runs.
                    let mut cache = missing.lock().unwrap();
                    let age = crate::OPEN_LOAD_BOUND + REMOVAL_WAIT - Duration::from_millis(150);
                    Arc::make_mut(&mut held(&mut cache, user_tier).tier).missed = missed_ago(age);
                    drop(cache);
                    std::thread::sleep(Duration::from_millis(300));
                }
                reader(root, tier)
            };
            let config = ConfigCache::effective_for_project(&cache, &slow, project.path());
            assert!(!config.memory_enabled, "user tier: {user_tier}");
        }
    }

    /// Loads take in what they looked up in an order of their own. A file found ahead of a newer miss leaves that miss standing, and its document replaces no admission, so the next look admits the removal. A miss counts where its look began behind the last sighting, and not where it may have looked ahead of it. The times are given.
    #[test]
    fn a_miss_and_a_sighting_count_in_the_order_of_their_looks() {
        let tier = |value| {
            Arc::new(TierConfig {
                value,
                ..TierConfig::default()
            })
        };
        let found = || tier(Some(parse_tier(OFF).unwrap().0));
        let start = Instant::now();
        let look = |millis| [start + Duration::from_millis(millis); 2].into();
        let admitted = || Admitted {
            load: 1,
            at: 1,
            tier: found(),
            seen: start,
        };

        let mut held = admitted();
        assert!(held.misses_file(&mut tier(None), look(2)));
        let mut late = found();
        assert!(!held.misses_file(&mut late, look(1)));
        assert!(!held.gives_way_to(2, &late));
        let mut absent = tier(None);
        let next = look(2 + u64::try_from(REMOVAL_WAIT.as_millis()).unwrap());
        assert!(held.misses_file(&mut absent, next));
        assert!(absent.value.is_none(), "the removal is admitted");

        let mut held = admitted();
        assert!(!held.misses_file(&mut found(), look(2)));
        assert!(held.misses_file(&mut tier(None), look(1)));
        assert!(held.tier.missed.is_none(), "the file was seen since");
        assert!(held.misses_file(&mut tier(None), look(3)));
        assert!(held.tier.missed.is_some(), "a first miss");

        // A look that found the file takes from 1 to 3 ms. It may have found it behind a miss at 2 ms, so it forgets that one.
        let slow = (look(1).0, look(3).1);
        let mut held = admitted();
        assert!(held.misses_file(&mut tier(None), look(2)));
        let mut overlaps = found();
        assert!(!held.misses_file(&mut overlaps, slow));
        assert!(
            held.tier.missed.is_none(),
            "the file may have been seen since"
        );
        assert!(held.gives_way_to(2, &overlaps));

        // It counts up to its end, also where an older look is taken in behind it.
        let mut held = admitted();
        assert!(!held.misses_file(&mut found(), slow));
        assert!(!held.misses_file(&mut found(), look(0)));
        for began in [2, 3] {
            assert!(held.misses_file(&mut tier(None), look(began)));
            assert!(held.tier.missed.is_none(), "it began at {began} ms");
        }
    }

    /// A load has found the file and waits for the cache behind one that missed it since. Each tier takes the end of its lookup ahead of that wait, so the miss stands and the next look admits the removal. A load that takes the time behind the wait has found the file last, and forgets the miss.
    #[test]
    fn a_load_that_found_the_file_and_waits_behind_a_newer_miss_leaves_the_miss() {
        for user_tier in [true, false] {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(user_tier, home.path(), project.path());
            write_tier(dir.clone(), Some(OFF), 1_000);
            let cache = Mutex::new(ConfigCache::default());
            let read = reader_of(home.path().join("eidnara/eidnara"));
            let load = || ConfigCache::effective_for_project(&cache, &read, project.path());
            assert!(!load().memory_enabled, "user tier: {user_tier}");
            let (found, was_found) = std::sync::mpsc::channel();
            let (go, may_go) = std::sync::mpsc::channel();
            let may_go = Mutex::new(may_go);
            let read = reader_of(home.path().join("eidnara/eidnara"));
            let paused = move |root: Option<&Path>, tier: &Arc<TierConfig>| {
                let read = read(root, tier);
                if root.is_none() == user_tier {
                    found.send(()).unwrap();
                    may_go.lock().unwrap().recv().unwrap();
                }
                read
            };
            let missed = std::thread::scope(|scope| {
                let late = scope
                    .spawn(|| ConfigCache::effective_for_project(&cache, &paused, project.path()));
                was_found.recv().unwrap();
                let mut locked = cache.lock().unwrap();
                go.send(()).unwrap();
                // Nothing shows that the load has come to the lock. Where it has not by then, the row passes for a loader that takes the time behind it as well.
                std::thread::sleep(Duration::from_millis(100));
                let missed = missed_ago(Duration::ZERO);
                Arc::make_mut(&mut held(&mut locked, user_tier).tier).missed = missed;
                drop(locked);
                assert!(!late.join().unwrap().memory_enabled);
                missed
            });
            let mut locked = cache.lock().unwrap();
            let tier = &mut held(&mut locked, user_tier).tier;
            assert_eq!(tier.missed, missed, "user tier: {user_tier}");
            Arc::make_mut(tier).missed = missed_ago(REMOVAL_WAIT);
            drop(locked);
            std::fs::remove_dir_all(&dir).unwrap();
            assert!(
                load().memory_enabled,
                "user tier: {user_tier}: the removal is admitted"
            );
        }
    }

    /// A load finds the file gone, and waits for its turn behind a load that began later and saw the file back, whole, broken, or replaced by one of an earlier change time that is rejected for a key. Its answer is the held document's, and what it found starts no wait: the next save's gap, behind the wait and inside the upper age, meets a first miss. A loader that takes misses in the order of their merges gives the opt-out up in each of these rows. In the last two rows a third load has met that next gap already, and the first load, whose look began ahead of that miss, leaves it for a later look to confirm; they are controls, which such a loader passes too. The directory is moved and each tier reads as settled, so the file is back under its old stamp, and the later load of a project's is answered from the memo. The test ages a miss by hand in place of waiting.
    #[test]
    fn a_lookup_older_than_a_sighting_of_the_file_is_no_miss() {
        const REJECTED: &str = r#"{ "compaction": { "modle": 1 } }"#;
        for (user_tier, back, gone_again) in [
            (true, OFF, false),
            (true, "{", false),
            (true, REJECTED, false),
            (false, OFF, false),
            (false, "{", false),
            (false, REJECTED, false),
            (true, OFF, true),
            (false, OFF, true),
        ] {
            let row = format!("user tier: {user_tier}, back: {back}, gone again: {gone_again}");
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(user_tier, home.path(), project.path());
            let (aside, earlier) = (dir.with_file_name("aside"), dir.with_file_name("earlier"));
            write_tier(earlier.clone(), Some(REJECTED), 1_000);
            // A file system stamps change times from a coarse clock.
            std::thread::sleep(Duration::from_millis(20));
            write_tier(dir.clone(), Some(OFF), 1_000);
            let cache = Arc::new(Mutex::new(ConfigCache::default()));
            let read = reader_of(home.path().join("eidnara/eidnara"));
            let reader = Arc::new(move |root: Option<&Path>, held: &Arc<TierConfig>| {
                let (identity, mut tier) = read(root, held).unwrap();
                if !tier.settled {
                    Arc::make_mut(&mut tier).settled = true;
                }
                Some((identity, tier))
            });
            let load = {
                let (cache, reader) = (Arc::clone(&cache), Arc::clone(&reader));
                let project = project.path().to_path_buf();
                move || ConfigCache::effective_for_project(&cache, &*reader, &project)
            };
            let age_the_miss = {
                let cache = Arc::clone(&cache);
                move || {
                    let mut cache = cache.lock().unwrap();
                    let held = held(&mut cache, user_tier);
                    if held.tier.missed.is_some() {
                        Arc::make_mut(&mut held.tier).missed = missed_ago(REMOVAL_WAIT);
                    }
                }
            };
            assert!(!load().memory_enabled, "{row}");
            assert!(!load().memory_enabled, "{row}");
            std::fs::rename(&dir, &aside).unwrap();
            let late = {
                let (load, age_the_miss) = (load.clone(), age_the_miss.clone());
                let (dir, aside, row) = (dir.clone(), aside.clone(), row.clone());
                let cache = Arc::clone(&cache);
                let kept = move || {
                    let cache = cache.lock().unwrap();
                    (cache.merged.as_ref()).map(|merged| Arc::clone(&merged.effective))
                };
                move |root: Option<&Path>, held: &Arc<TierConfig>| {
                    let read = reader(root, held);
                    if root.is_none() == user_tier {
                        let source = if back == REJECTED { &earlier } else { &aside };
                        std::fs::rename(source, &dir).unwrap();
                        if back == "{" {
                            std::fs::write(dir.join("eidnara.jsonc"), back).unwrap();
                        }
                        let ahead = kept();
                        assert!(!load().memory_enabled);
                        let served = kept().is_some_and(|kept| Arc::ptr_eq(&kept, &ahead.unwrap()));
                        assert_eq!(served, back == OFF, "{row}: by the memo");
                        if gone_again {
                            std::fs::rename(&dir, &aside).unwrap();
                            assert!(!load().memory_enabled);
                            age_the_miss();
                        }
                    }
                    read
                }
            };
            let config = ConfigCache::effective_for_project(&cache, &late, project.path());
            assert!(!config.memory_enabled, "{row}: the late load");
            assert!(config.opt_out_missing, "{row}: its open looks once more");
            if !gone_again {
                age_the_miss();
                std::fs::remove_dir_all(&dir).unwrap();
                assert!(!load().memory_enabled, "{row}: the next gap");
            }
            age_the_miss();
            assert!(load().memory_enabled, "{row}: a removal is admitted");
        }
    }

    /// A load begins while the document stands in for its missing file. Ahead of its read another load takes the file for removed, and then the file is back under its old stamp. The load has read it anew, so the document is admitted again, and the next save's gap meets a held opt-out. A stand-in that passes for the settled file is answered from the cache and never admitted, and that gap turns memory on. The test ages the miss by hand in place of waiting.
    #[test]
    fn a_file_that_is_back_behind_its_removal_is_read_anew() {
        for user_tier in [true, false] {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(user_tier, home.path(), project.path());
            let aside = dir.with_file_name("aside");
            write_tier(dir.clone(), Some(OFF), 1_000);
            let cache = Arc::new(Mutex::new(ConfigCache::default()));
            let read = reader_of(home.path().join("eidnara/eidnara"));
            let settling = Arc::new(move |root: Option<&Path>, held: &Arc<TierConfig>| {
                let (identity, mut tier) = read(root, held)?;
                if !tier.settled {
                    Arc::make_mut(&mut tier).settled = true;
                }
                Some((identity, tier))
            });
            let load = {
                let (cache, settling) = (Arc::clone(&cache), Arc::clone(&settling));
                let project = project.path().to_path_buf();
                move || ConfigCache::effective_for_project(&cache, &*settling, &project)
            };
            assert!(!load().memory_enabled, "user tier: {user_tier}");
            std::fs::rename(&dir, &aside).unwrap();
            assert!(
                !load().memory_enabled,
                "user tier: {user_tier}: it stands in"
            );
            let late = {
                let (cache, load) = (Arc::clone(&cache), load.clone());
                let (dir, aside) = (dir.clone(), aside.clone());
                let first = std::sync::atomic::AtomicBool::new(true);
                move |root: Option<&Path>, tier: &Arc<TierConfig>| {
                    if root.is_none() == user_tier
                        && first.swap(false, std::sync::atomic::Ordering::SeqCst)
                    {
                        let mut locked = cache.lock().unwrap();
                        let missed = &mut held(&mut locked, user_tier).tier;
                        Arc::make_mut(missed).missed = missed_ago(REMOVAL_WAIT);
                        drop(locked);
                        assert!(load().memory_enabled, "user tier: {user_tier}: removed");
                        std::fs::rename(&aside, &dir).unwrap();
                    }
                    settling(root, tier)
                }
            };
            let config = ConfigCache::effective_for_project(&cache, &late, project.path());
            assert!(!config.memory_enabled, "user tier: {user_tier}: it is back");
            std::fs::rename(&dir, &aside).unwrap();
            assert!(
                !load().memory_enabled,
                "user tier: {user_tier}: the next gap"
            );
        }
    }

    /// A load finds the file of a held opt-out gone, past the wait, and reads again, since a load beside it saw the file ahead of that. Ahead of the reread another load admits the absence, which then stands against no opt-out. The load's open looks once more all the same, for what the first look found. Where the reread finds the file back, whole, the load answers it and its open looks no second time. The test ages the miss by hand in place of waiting.
    #[test]
    fn a_miss_ahead_of_a_reread_still_has_the_open_look_again() {
        for (user_tier, back) in [true, false]
            .into_iter()
            .flat_map(|user_tier| [None, Some("{}"), Some(OFF)].map(|back| (user_tier, back)))
        {
            let row = format!("user tier: {user_tier}, back: {back:?}");
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(user_tier, home.path(), project.path());
            write_tier(dir.clone(), Some(OFF), 1_000);
            let cache = Arc::new(Mutex::new(ConfigCache::default()));
            let read = Arc::new(reader_of(home.path().join("eidnara/eidnara")));
            let load = {
                let (cache, read) = (Arc::clone(&cache), Arc::clone(&read));
                let project = project.path().to_path_buf();
                move || ConfigCache::effective_for_project(&cache, &*read, &project)
            };
            let looks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            // Every look of the load below begins behind this, so a miss the wait ahead of it is old enough however late the look runs.
            let missed = Instant::now().checked_sub(REMOVAL_WAIT).unwrap();
            let reader = {
                let (cache, looks) = (Arc::clone(&cache), Arc::clone(&looks));
                move |root: Option<&Path>, tier: &Arc<TierConfig>| {
                    if root.is_none() == user_tier {
                        let look = looks.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        if look == 1 {
                            write_tier(dir.clone(), back, 1_000);
                        }
                        let off = look == 0 || back == Some(OFF);
                        assert_eq!(load().memory_enabled, !off, "look {look}");
                        if look == 0 {
                            std::fs::remove_dir_all(&dir).unwrap();
                            let mut cache = cache.lock().unwrap();
                            let held = held(&mut cache, user_tier);
                            // The file was seen ahead of its miss.
                            held.seen = missed.checked_sub(Duration::from_millis(1)).unwrap();
                            Arc::make_mut(&mut held.tier).missed = Some((missed, missed));
                        }
                    }
                    read(root, tier)
                }
            };
            let config = ConfigCache::effective_for_project(&cache, &reader, project.path());
            assert_eq!(looks.load(std::sync::atomic::Ordering::SeqCst), 2, "{row}");
            assert_eq!(config.memory_enabled, back != Some(OFF), "{row}");
            assert_eq!(config.opt_out_missing, back.is_none(), "{row}");
        }
    }

    /// A document that turns memory off is held, and its file is gone. A load begins, and ahead of its look another load misses the file, so that the document stands in for it. The wait is then over, and the first load finds no file either. A stand-in is no reading of the document: it gives the admission no later number, so the first load still began behind the admission, and it looks once and admits the absence. A cache that takes the stand-in for a load that read the document sends the first load to look again. The test ages the miss by hand in place of waiting.
    #[test]
    fn a_stand_in_beside_a_load_gives_the_admission_no_later_number() {
        for user_tier in [true, false] {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(user_tier, home.path(), project.path());
            write_tier(dir.clone(), Some(OFF), 1_000);
            let cache = Arc::new(Mutex::new(ConfigCache::default()));
            let read = Arc::new(reader_of(home.path().join("eidnara/eidnara")));
            let load = {
                let (cache, read) = (Arc::clone(&cache), Arc::clone(&read));
                let project = project.path().to_path_buf();
                move || ConfigCache::effective_for_project(&cache, &*read, &project)
            };
            assert!(!load().memory_enabled, "user tier: {user_tier}");
            std::fs::remove_dir_all(&dir).unwrap();
            let looks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            // The look of the load below begins behind this, so a miss the wait ahead of it is old enough.
            let missed = Instant::now().checked_sub(REMOVAL_WAIT).unwrap();
            let reader = {
                let (cache, looks) = (Arc::clone(&cache), Arc::clone(&looks));
                move |root: Option<&Path>, tier: &Arc<TierConfig>| {
                    if root.is_none() == user_tier
                        && looks.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0
                    {
                        let beside = load();
                        assert!(!beside.memory_enabled && beside.opt_out_missing);
                        let mut cache = cache.lock().unwrap();
                        let held = held(&mut cache, user_tier);
                        // The file was seen ahead of its miss.
                        held.seen = missed.checked_sub(Duration::from_millis(1)).unwrap();
                        Arc::make_mut(&mut held.tier).missed = Some((missed, missed));
                    }
                    read(root, tier)
                }
            };
            let config = ConfigCache::effective_for_project(&cache, &reader, project.path());
            let looks = looks.load(std::sync::atomic::Ordering::SeqCst);
            assert_eq!(looks, 1, "user tier: {user_tier}");
            assert!(
                config.memory_enabled,
                "user tier: {user_tier}: the removal is admitted"
            );
        }
    }

    /// The document that stands in for an unread file is its own last version alone. An `eidnara.json` that leaves memory on is held when an `eidnara.jsonc` that cannot be read comes to stand beside it: the settings stay the held document's, and memory is off. The same holds where the `eidnara.jsonc` was held as an opt-out, an old miss let a load admit the `eidnara.json` in its place, and the next lookup finds the `eidnara.jsonc` back and broken.
    #[test]
    fn a_document_of_the_other_filename_does_not_stand_in_for_an_unread_file() {
        const KEPT: &str = r#"{ "execute_threshold_percentage": 70 }"#;
        for (user_tier, opt_out_ahead) in
            [(true, false), (true, true), (false, false), (false, true)]
        {
            let row = format!("user tier: {user_tier}, opt-out ahead: {opt_out_ahead}");
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(user_tier, home.path(), project.path());
            let jsonc = dir.join("eidnara.jsonc");
            write_tier(dir.clone(), opt_out_ahead.then_some(OFF), 1_000);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("eidnara.json"), KEPT).unwrap();
            let cache = Mutex::new(ConfigCache::default());
            let reader = reader_of(home.path().join("eidnara/eidnara"));
            let load = || ConfigCache::effective_for_project(&cache, &reader, project.path());
            if opt_out_ahead {
                assert!(!load().memory_enabled, "{row}");
                std::fs::remove_file(&jsonc).unwrap();
                assert!(!load().memory_enabled, "{row}: it stands in");
                let mut cache = cache.lock().unwrap();
                let held = held(&mut cache, user_tier);
                Arc::make_mut(&mut held.tier).missed = missed_ago(Duration::from_secs(1));
            }
            let kept = load();
            assert!(kept.memory_enabled, "{row}");
            std::fs::write(&jsonc, "{").unwrap();
            let broken = load();
            assert_eq!(broken.execute_threshold_percentage, 70.0, "{row}");
            assert!(!broken.memory_enabled && !broken.auto_promote, "{row}");
        }
    }

    /// The target lies below a regular file, so its lookup fails for every user, and not for absence. The link stays the tier's file: with nothing held memory is off, and a held opt-out stands at every load, with no second look. A link whose target is absent is the same, since the opt-out can be behind it on a disk that is not mounted. The control has no link: there is no file of the tier, and the opt-out waits for a second look.
    #[test]
    fn a_link_whose_target_cannot_be_looked_up_is_no_missing_file() {
        for (name, held) in [
            ("eidnara.jsonc", false),
            ("eidnara.jsonc", true),
            ("eidnara.json", false),
            ("eidnara.json", true),
        ] {
            for user_tier in [true, false] {
                let row = format!("{name}, held: {held}, user tier: {user_tier}");
                let home = tempfile::tempdir().unwrap();
                let project = tempfile::tempdir().unwrap();
                let dir = tier_dir(user_tier, home.path(), project.path());
                std::fs::create_dir(&dir).unwrap();
                let file = dir.join(name);
                let cache = Mutex::new(ConfigCache::default());
                let reader = reader_of(home.path().join("eidnara/eidnara"));
                let load = || ConfigCache::effective_for_project(&cache, &reader, project.path());
                if held {
                    std::fs::write(&file, OFF).unwrap();
                    assert!(!load().memory_enabled, "{row}");
                    std::fs::remove_file(&file).unwrap();
                }
                if name == "eidnara.jsonc" {
                    std::fs::write(dir.join("eidnara.json"), "{}").unwrap();
                }
                std::fs::write(dir.join("plain"), "").unwrap();
                for target in ["plain/target", "absent"] {
                    std::os::unix::fs::symlink(dir.join(target), &file).unwrap();
                    assert_ne!(std::fs::exists(&file).ok(), Some(true), "{row}");
                    let config = load();
                    assert!(!config.memory_enabled, "{row}, target: {target}");
                    assert!(!config.opt_out_missing, "{row}, target: {target}");
                    std::fs::remove_file(&file).unwrap();
                }

                let config = load();
                assert_eq!(config.memory_enabled, !held, "{row}: no link");
                // A user's file that could not be looked up may have listed transient tools.
                assert_eq!(config.opt_out_missing, held || user_tier, "{row}: no link");
            }
        }
    }

    fn tier_of(user_tier: bool, base: PathBuf) -> SourceIdentity {
        if user_tier {
            discover_user_tier(base)
        } else {
            discover_tier(base)
        }
    }

    /// Discovery names the `eidnara.jsonc`, which is gone when it is read, so the `eidnara.json` beside it was not looked at. Where that file turns memory off it answers at the first load, and two such looks are no two misses of it once it is held. A loader that takes the failed read for an absence of both turns memory on. In the linked rows the `eidnara.jsonc` is a link whose target cannot be looked up at discovery and is absent behind it: it is a link without a target then, so memory is off whatever the `eidnara.json` says, and a loader that takes the link for absent there turns memory on. An `eidnara.json` that is empty, or that cannot be looked up, is a file not read whole, and memory is off: a loader that takes either for absent there turns memory on. One that is a link to a whole file that leaves memory on is read for the user's tier and refused for a project's: a loader that reads it by the user's rule in a project turns memory on.
    #[test]
    fn a_jsonc_that_is_gone_at_its_read_hides_no_json() {
        const ON: &str = r#"{ "execute_threshold_percentage": 70 }"#;
        let tiers = [(true, false), (true, true), (false, false), (false, true)];
        let beside = ["off", "empty", "out of reach", "a link"];
        for ((user_tier, linked), beside) in tiers.into_iter().flat_map(|t| beside.map(|b| (t, b)))
        {
            let row = format!("user tier: {user_tier}, linked: {linked}, eidnara.json: {beside}");
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(user_tier, home.path(), project.path());
            std::fs::create_dir(&dir).unwrap();
            let (json, file) = (dir.join("eidnara.json"), dir.join("file"));
            match beside {
                "off" => std::fs::write(&json, OFF).unwrap(),
                "empty" => std::fs::write(&json, "").unwrap(),
                "out of reach" => {
                    std::fs::write(&file, "").unwrap();
                    std::os::unix::fs::symlink(file.join("below"), &json).unwrap();
                    assert!(std::fs::exists(&json).is_err(), "{row}");
                }
                _ => {
                    std::fs::write(&file, ON).unwrap();
                    std::os::unix::fs::symlink(&file, &json).unwrap();
                }
            }
            let on = user_tier && beside == "a link" && !linked;
            let (jsonc, plain) = (dir.join("eidnara.jsonc"), dir.join("plain"));
            if linked {
                std::os::unix::fs::symlink(plain.join("target"), &jsonc).unwrap();
            }
            let fleeting = if linked { plain } else { jsonc };
            let read = reader_of(home.path().join("eidnara/eidnara"));
            let faulty = move |root: Option<&Path>, held: &Arc<TierConfig>| {
                if root.is_none() != user_tier {
                    return read(root, held);
                }
                std::fs::write(&fleeting, "{}").unwrap();
                let named = tier_of(user_tier, dir.join("eidnara"));
                std::fs::remove_file(&fleeting).unwrap();
                Some(read_discovered(root, named, held))
            };
            let cache = Mutex::new(ConfigCache::default());
            for look in 1..=3 {
                let config = ConfigCache::effective_for_project(&cache, &faulty, project.path());
                assert_eq!(config.memory_enabled, on, "{row}, look {look}");
                assert!(!config.opt_out_missing, "{row}, look {look}");
                if on {
                    assert_eq!(config.execute_threshold_percentage, 70.0, "{row}");
                }
            }
        }
    }

    /// Discovery passes the `eidnara.jsonc` by, since its target cannot be looked up, and names an `eidnara.json` that leaves memory on. Ahead of the read a whole `eidnara.jsonc` that turns memory off takes the link's place. A route's reader that asks only whether the `eidnara.jsonc` still cannot be looked up answers from the `eidnara.json`. In the second row the `eidnara.jsonc` that comes into reach leaves memory on and the `eidnara.json` turns it off: the whole `eidnara.jsonc` is the tier's document as it stands, and a reader that carries the opt-out of the `eidnara.json` over to a file it read whole turns memory off.
    #[test]
    fn a_jsonc_that_comes_into_reach_behind_discovery_is_read() {
        const KEPT: &str = r#"{ "execute_threshold_percentage": 70 }"#;
        for (user_tier, into_reach, beside) in [
            (true, OFF, "{}"),
            (false, OFF, "{}"),
            (true, KEPT, OFF),
            (false, KEPT, OFF),
        ] {
            let row = format!("user tier: {user_tier}, into reach: {into_reach}");
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(user_tier, home.path(), project.path());
            write_tier(dir.clone(), Some(into_reach), 1_000);
            let (jsonc, aside) = (dir.join("eidnara.jsonc"), dir.join("aside"));
            std::fs::rename(&jsonc, &aside).unwrap();
            std::os::unix::fs::symlink(aside.join("below"), &jsonc).unwrap();
            std::fs::write(dir.join("eidnara.json"), beside).unwrap();
            let named = tier_of(user_tier, dir.join("eidnara"));
            assert_eq!(named.path, dir.join("eidnara.json"), "{row}");
            std::fs::rename(&aside, &jsonc).unwrap();
            let root = (!user_tier).then_some(project.path());
            let (identity, tier) = read_discovered(root, named, &Arc::default());
            assert_eq!((&identity.path, &tier.path), (&jsonc, &jsonc), "{row}");
            let written: Value = serde_json::from_str(into_reach).unwrap();
            assert_eq!(tier.value, Some(written), "{row}");
            assert_eq!(tier.warning, None, "{row}");
        }
    }

    /// The `eidnara.jsonc` is a link whose target cannot be looked up, or a project's link to a file, so it is the tier's file and is not read whole. Of the `eidnara.json` beside it a `false` counts and nothing else, whatever document is held: also over a held `eidnara.jsonc` that leaves memory on. A loader that never looks at the `eidnara.json` turns memory on over a held `eidnara.jsonc`, and one that takes it for the tier's file turns memory on with nothing held.
    #[test]
    fn of_a_json_beside_a_jsonc_that_cannot_be_looked_up_an_opt_out_alone_counts() {
        const JSON_OFF: &str =
            r#"{ "memory": { "enabled": false }, "execute_threshold_percentage": 70 }"#;
        const JSON_ON: &str = r#"{ "execute_threshold_percentage": 70 }"#;
        for (held, json, on, promotes) in [
            (None, JSON_OFF, false, false),
            (None, JSON_ON, false, false),
            (Some(("eidnara.json", "{}")), JSON_OFF, false, false),
            (Some(("eidnara.jsonc", "{}")), JSON_OFF, false, true),
            (Some(("eidnara.jsonc", "{}")), OFF_ELSEWHERE, false, true),
            (Some(("eidnara.jsonc", "{}")), JSON_ON, true, true),
            (Some(("eidnara.jsonc", OFF)), JSON_ON, false, true),
        ] {
            for (user_tier, target) in [
                (true, "plain/target"),
                (false, "plain/target"),
                (false, "plain"),
            ] {
                let row =
                    format!("held: {held:?}, beside: {json}, user tier: {user_tier}, {target}");
                let home = tempfile::tempdir().unwrap();
                let project = tempfile::tempdir().unwrap();
                let dir = tier_dir(user_tier, home.path(), project.path());
                std::fs::create_dir(&dir).unwrap();
                let cache = Mutex::new(ConfigCache::default());
                let reader = reader_of(home.path().join("eidnara/eidnara"));
                let load = || ConfigCache::effective_for_project(&cache, &reader, project.path());
                if let Some((name, text)) = held {
                    std::fs::write(dir.join(name), text).unwrap();
                    assert_eq!(load().memory_enabled, text != OFF, "{row}");
                    std::fs::remove_file(dir.join(name)).unwrap();
                }
                std::fs::write(dir.join("eidnara.json"), json).unwrap();
                std::fs::write(dir.join("plain"), "").unwrap();
                let jsonc = dir.join("eidnara.jsonc");
                std::os::unix::fs::symlink(dir.join(target), &jsonc).unwrap();
                assert_eq!(std::fs::exists(&jsonc).is_ok(), target == "plain", "{row}");
                let config = load();
                assert_eq!(config.memory_enabled, on, "{row}");
                assert_eq!(config.auto_promote, promotes, "{row}");
                assert_eq!(config.execute_threshold_percentage, 65.0, "{row}");
                assert!(!config.opt_out_missing, "{row}");
            }
        }
    }

    /// The user's `eidnara.json` is a link to a whole document that turns memory off, and the `eidnara.jsonc` beside it is absent, cannot be looked up, or is gone once discovery has named it. The opt-out counts in each. A reader that opens no link of the user's reads a rejected file and no opt-out. The lookup that comes with the tier shows the file its read opened: one that stamps the link shows another, and the cache keeps no merge of it.
    #[test]
    fn the_opt_out_of_a_users_linked_json_counts_beside_an_absent_or_unreachable_jsonc() {
        for (state, unread) in [
            ("absent", false),
            ("out of reach", true),
            ("gone at its read", false),
        ] {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(true, home.path(), project.path());
            std::fs::create_dir(&dir).unwrap();
            let (jsonc, whole) = (dir.join("eidnara.jsonc"), dir.join("whole"));
            std::fs::write(&whole, OFF).unwrap();
            std::os::unix::fs::symlink(&whole, dir.join("eidnara.json")).unwrap();
            if state == "out of reach" {
                std::os::unix::fs::symlink(whole.join("below"), &jsonc).unwrap();
            }
            let user = move |held: &Arc<TierConfig>| {
                let gone = state == "gone at its read";
                if gone {
                    std::fs::write(&jsonc, "{}").unwrap();
                }
                let named = discover_user_tier(dir.join("eidnara"));
                if gone {
                    std::fs::remove_file(&jsonc).unwrap();
                }
                read_discovered(None, named, held)
            };
            let (identity, tier) = user(&Arc::default());
            assert_eq!(identity.stamp, tier.stamp, "{state}");
            let reader = move |root: Option<&Path>, held: &Arc<TierConfig>| match root {
                Some(_) => read_tier(root, held),
                None => Some(user(held)),
            };
            let config =
                ConfigCache::effective_for_project(&Mutex::default(), &reader, project.path());
            assert!(!config.memory_enabled, "{state}");
            assert_eq!(config.auto_promote, !unread, "{state}");
        }
    }

    /// The verifier's cache and the sweep's hold a grant of the `eidnara.json`, which then revokes it beside an `eidnara.jsonc` that cannot be looked up. Such an `eidnara.jsonc` is the tier's file, and the load that finds it unread serves no grant, the held one included. Rejects a rule under which the grant outlasts its revocation.
    #[test]
    fn a_grant_revoked_in_the_json_ends_beside_a_jsonc_that_cannot_be_looked_up() {
        let home = tempfile::tempdir().unwrap();
        let dir = tier_dir(true, home.path(), Path::new(""));
        std::fs::create_dir(&dir).unwrap();
        let set = |granted: bool| {
            let keys = serde_json::json!({
                "verifier": { "enabled": granted },
                "contradiction_candidates": { "enabled": granted },
            });
            std::fs::write(dir.join("eidnara.json"), keys.to_string()).unwrap();
        };
        let (mut verifier, mut sweep) = (ConfigCache::default(), ConfigCache::default());
        let mut grants = || {
            let user = Some(discover_user_tier(dir.join("eidnara")));
            (
                verifier.verifier_enabled(home.path().to_str(), None),
                sweep.contradiction_candidates_enabled_from(user),
            )
        };
        set(true);
        assert_eq!(grants(), (true, true));
        set(false);
        std::fs::write(dir.join("plain"), "").unwrap();
        std::os::unix::fs::symlink(dir.join("plain/target"), dir.join("eidnara.jsonc")).unwrap();
        assert_eq!(grants(), (false, false));
    }

    /// What an `eidnara.json` grants beside an `eidnara.jsonc` that cannot be looked up counts in no load of the user's tier alone (for a route's, `of_a_json_beside_a_jsonc_that_cannot_be_looked_up_an_opt_out_alone_counts`). Rejects a load that passes such an `eidnara.jsonc` by, and one that serves the grant which an earlier load held.
    #[test]
    fn a_grant_of_the_json_counts_for_nothing_beside_a_jsonc_that_cannot_be_looked_up() {
        type Grants = fn(&mut ConfigCache, &Path) -> bool;
        let readers: [(&str, Grants); 4] = [
            ("verifier", |cache, home| {
                cache.verifier_enabled(Some(home.as_os_str()), None)
            }),
            ("contradiction candidates", |cache, home| {
                let user = discover_user_tier(home.join("eidnara/eidnara"));
                cache.contradiction_candidates_enabled_from(Some(user))
            }),
            ("pasted text", |cache, home| {
                cache.pasted_text_enabled(Some(home.as_os_str()), None)
            }),
            ("review", |cache, home| {
                cache.review_reads(Some(home.as_os_str()), None) != ReviewReads::Nothing
            }),
        ];
        let home = tempfile::tempdir().unwrap();
        let dir = tier_dir(true, home.path(), Path::new(""));
        std::fs::create_dir(&dir).unwrap();
        let granted = r#"{
            "verifier": { "enabled": true },
            "contradiction_candidates": { "enabled": true },
            "memory": { "pasted_text": { "enabled": true } },
            "memory_reviewer": { "enabled": true, "review": "memory", "model": "one/a" }
        }"#;
        std::fs::write(dir.join("eidnara.json"), granted).unwrap();
        std::fs::write(dir.join("plain"), "").unwrap();
        let jsonc = dir.join("eidnara.jsonc");
        for (reader, grants) in readers {
            for held in [false, true] {
                let mut cache = ConfigCache::default();
                if held {
                    assert!(grants(&mut cache, home.path()), "{reader}, alone");
                }
                std::os::unix::fs::symlink(dir.join("plain/target"), &jsonc).unwrap();
                assert!(!grants(&mut cache, home.path()), "{reader}, held: {held}");
                std::fs::remove_file(&jsonc).unwrap();
            }
        }
    }

    /// The two names differ by one byte, so at one length of their directory the kernel looks the `eidnara.json` up and refuses the path of the `eidnara.jsonc` as too long. A file the daemon could not look up counts as there: the whole `eidnara.json` beside it gives nothing but its opt-out, and `memory.auto_promote` is off too. With a directory one byte shorter, the control, the `eidnara.jsonc` is known to be absent and the `eidnara.json` stands.
    #[test]
    fn a_failed_status_call_on_the_jsonc_leaves_the_json_beside_it_unread() {
        for (user_tier, refused) in [(true, true), (true, false), (false, true), (false, false)] {
            let row = format!("user tier: {user_tier}, refused: {refused}");
            let scratch = tempfile::tempdir().unwrap();
            let (dir, longest) = if user_tier {
                ("eidnara", "/eidnara/eidnara.jsonc")
            } else {
                (".eidnara", "/.eidnara/eidnara.jsonc")
            };
            // The kernel's limit counts the byte that ends a path.
            let limit = usize::try_from(libc::PATH_MAX).unwrap() - usize::from(!refused);
            let mut root = scratch.path().join("root");
            while root.as_os_str().len() + longest.len() < limit {
                let left = limit - longest.len() - root.as_os_str().len() - 1;
                root.push("d".repeat(if left < 200 { left } else { 100 }));
            }
            std::fs::create_dir_all(root.join(dir)).unwrap();
            let json = root.join(dir).join("eidnara.json");
            let text = r#"{ "memory": { "enabled": false }, "execute_threshold_percentage": 70 }"#;
            std::fs::write(&json, text).unwrap();
            let status = std::fs::symlink_metadata(json.with_extension("jsonc")).unwrap_err();
            assert_eq!(status.kind() != io::ErrorKind::NotFound, refused, "{row}");

            let absent = scratch.path().join("absent");
            let (user, project) = if user_tier {
                (&root, &absent)
            } else {
                (&absent, &root)
            };
            let reader = reader_of(user.join("eidnara/eidnara"));
            let config = ConfigCache::effective_for_project(&Mutex::default(), &reader, project);
            assert!(!config.memory_enabled, "{row}");
            assert_eq!(config.auto_promote, !refused, "{row}");
            assert_eq!(
                config.execute_threshold_percentage == 70.0,
                !refused,
                "{row}"
            );
        }
    }

    /// The project is opened by a link, which moves to another project whose file is broken. The first project's document leaves memory on and is held, and it is no version of that file. A loader that keys what it holds by the spelling of the root lets it stand for the file, and leaves memory on. Opened by its own path, the second project then finds what the link's load held.
    #[test]
    fn a_document_read_through_a_link_stands_for_no_other_projects_file() {
        let scratch = tempfile::tempdir().unwrap();
        let [first, second, link] =
            ["first", "second", "link"].map(|name| scratch.path().join(name));
        let on = r#"{ "execute_threshold_percentage": 70 }"#;
        for (root, text) in [(&first, on), (&second, "{")] {
            write_tier(root.join(".eidnara"), Some(text), 1_000);
        }
        std::os::unix::fs::symlink(&first, &link).unwrap();
        let cache = Mutex::new(ConfigCache::default());
        let reader = reader_of(scratch.path().join("none"));
        let load = |root| ConfigCache::effective_for_project(&cache, &reader, root);
        assert_eq!(load(&link).execute_threshold_percentage, 70.0);
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&second, &link).unwrap();
        let moved = load(&link);
        assert!(!moved.memory_enabled);
        assert_eq!(moved.execute_threshold_percentage, 65.0);

        write_tier(second.join(".eidnara"), Some(OFF), 2_000);
        assert!(!load(&link).memory_enabled);
        write_tier(second.join(".eidnara"), Some("{"), 3_000);
        assert!(
            !load(&second).memory_enabled,
            "one project, one held document"
        );
    }

    /// A settled `eidnara.jsonc` that is no object is served by the memo, beside a held document of one filename. Then the load of another root admits an equal document of the other filename, and has not merged yet. Whether the next load leaves memory on goes by the document that is held now. A cache that compares the documents alone keeps the answer of the first one.
    #[test]
    fn a_memo_does_not_outlast_an_equal_document_of_the_other_filename() {
        let project = tempfile::tempdir().unwrap();
        let load = |home: &Path, cache: &Mutex<ConfigCache>| {
            let reader = reader_of(home.join("eidnara/eidnara"));
            !ConfigCache::effective_for_project(cache, &reader, project.path()).memory_enabled
        };
        let rows = [
            ("eidnara.jsonc", "eidnara.json", true),
            ("eidnara.json", "eidnara.jsonc", false),
        ]
        .map(|(first, second, unread)| {
            let home = tempfile::tempdir().unwrap();
            let dir = tier_dir(true, home.path(), Path::new(""));
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(dir.join(first), "{}").unwrap();
            let cache = Mutex::new(ConfigCache::default());
            assert!(!load(home.path(), &cache), "{first} is held");
            std::fs::write(dir.join("eidnara.jsonc"), "[]").unwrap();
            (home, cache, dir.join(second), unread)
        });
        std::thread::sleep(RECENT_CHANGE_MARGIN + Duration::from_millis(100));
        for (home, cache, path, unread) in rows {
            assert_eq!(load(home.path(), &cache), !unread, "ahead of {path:?}");
            let beside = TierConfig {
                path: path.clone(),
                value: Some(serde_json::json!({})),
                ..TierConfig::default()
            };
            let mut locked = cache.lock().unwrap();
            assert!(locked.merged.is_some(), "the merge is kept");
            let (number, ..) = locked.begin_load();
            locked.admit_user(number, Some(&(SourceIdentity::of(&path), Arc::new(beside))));
            drop(locked);
            assert_eq!(load(home.path(), &cache), unread, "{path:?} is held");
            let locked = cache.lock().unwrap();
            let line = locked.merged.as_ref().unwrap().warnings.last().unwrap();
            let named = line.contains("no whole version of eidnara.jsonc is held");
            assert_eq!(named, unread, "{line}");
        }
    }

    /// A settled file that parses is one whose merge the cache keeps, and the next load is answered from it.
    #[test]
    fn a_file_that_is_no_object_keeps_memory_off_once_it_has_settled() {
        let rows = [true, false].map(|user_tier| {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(user_tier, home.path(), project.path());
            write_tier(dir.clone(), Some("[]"), 1_000);
            (user_tier, home, project, dir)
        });
        std::thread::sleep(RECENT_CHANGE_MARGIN + Duration::from_millis(100));
        for (user_tier, home, project, dir) in rows {
            let cache = Mutex::new(ConfigCache::default());
            let reader = reader_of(home.path().join("eidnara/eidnara"));
            let load = || ConfigCache::effective_for_project(&cache, &reader, project.path());
            let kept = || Arc::clone(&cache.lock().unwrap().merged.as_ref().unwrap().effective);
            assert!(!load().memory_enabled, "user tier: {user_tier}");
            let first = kept();
            assert!(
                !load().memory_enabled,
                "user tier: {user_tier}: from the memo"
            );
            assert!(Arc::ptr_eq(&first, &kept()), "user tier: {user_tier}");
            write_tier(dir, Some("{}"), 2_000);
            let repaired = load();
            assert!(repaired.memory_enabled, "user tier: {user_tier}");
        }
    }

    /// The project's root two directories below the root of a checkout, with the user's configuration directory beside it.
    struct Nested {
        _dir: tempfile::TempDir,
        home: PathBuf,
        checkout: PathBuf,
        project: PathBuf,
    }

    impl Nested {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let at = memory_store::canonical_root(dir.path());
            let nested = Self {
                _dir: dir,
                home: at.join("home"),
                checkout: at.join("checkout"),
                project: at.join("checkout/packages/one"),
            };
            std::fs::create_dir_all(&nested.project).unwrap();
            std::fs::create_dir(nested.checkout.join(".git")).unwrap();
            nested
        }
    }

    const ROOT_TURNS_OFF: &str = ".eidnara/eidnara.jsonc at the root of the checkout that holds the bound project turns memory.enabled off; memory is off";
    const ROOT_TURNS_CAPTURE_OFF: &str = ".eidnara/eidnara.jsonc at the root of the checkout that holds the bound project turns memory.auto_capture off";
    const ROOT_UNREAD: &str = ".eidnara/eidnara.jsonc at the root of the checkout that holds the bound project gives no JSON object and may hold an opt-out; memory is off";

    /// A file that turns memory or capture off at the root of a checkout does so for a route bound below it, whatever the file there says, and one that gives no object turns memory off. Beside the review, it turns off nothing else, and it turns nothing on.
    #[test]
    fn a_no_at_the_root_of_a_checkout_holds_for_a_project_below_it() {
        const ON: &str = r#"{ "memory": { "enabled": true, "auto_capture": true } }"#;
        const NO_CAPTURE: &str = r#"{ "memory": { "auto_capture": false } }"#;
        const NO_CAPTURE_AS_ONE_KEY: &str = r#"{ "memory.auto_capture": false }"#;
        const NO_CAPTURE_AS_A_STRING: &str = r#"{ "memory": { "auto_capture": "false" } }"#;
        const NO_CAPTURE_AS_ONE_KEY_AND_A_STRING: &str = r#"{ "memory.auto_capture": "false" }"#;
        const NEITHER: &str = r#"{ "memory": { "enabled": false, "auto_capture": false } }"#;
        const EVERYTHING_ELSE: &str = r#"{ "memory": { "enabled": true, "auto_capture": true, "auto_promote": false, "auto_search": { "enabled": false } }, "temporal_awareness": false, "smart_drops": true, "execute_threshold_percentage": 80 }"#;
        for (at_the_root, below, told) in [
            (OFF, None, Some(ROOT_TURNS_OFF)),
            (OFF, Some("{}"), Some(ROOT_TURNS_OFF)),
            (OFF, Some(ON), Some(ROOT_TURNS_OFF)),
            (r#"{ "enabled": false }"#, None, Some(ROOT_TURNS_OFF)),
            ("{", None, Some(ROOT_UNREAD)),
            ("[]", Some(ON), Some(ROOT_UNREAD)),
            (NO_CAPTURE, None, Some(ROOT_TURNS_CAPTURE_OFF)),
            (NO_CAPTURE, Some(ON), Some(ROOT_TURNS_CAPTURE_OFF)),
            (
                NO_CAPTURE_AS_ONE_KEY,
                Some(ON),
                Some(ROOT_TURNS_CAPTURE_OFF),
            ),
            (
                NO_CAPTURE_AS_A_STRING,
                Some(ON),
                Some(ROOT_TURNS_CAPTURE_OFF),
            ),
            (
                NO_CAPTURE_AS_ONE_KEY_AND_A_STRING,
                Some(ON),
                Some(ROOT_TURNS_CAPTURE_OFF),
            ),
            (NEITHER, Some(ON), Some(ROOT_TURNS_OFF)),
            (EVERYTHING_ELSE, None, None),
            (EVERYTHING_ELSE, Some(NEITHER), None),
        ] {
            let nested = Nested::new();
            write_tier(nested.home.join("eidnara"), Some("{}"), 1_000);
            write_tier(nested.project.join(".eidnara"), below, 1_000);
            let (without, _) = load_of_route(&nested.home, &nested.project);
            let own = below != Some(NEITHER);
            assert_eq!(
                (without.memory_enabled, without.memory_auto_capture),
                (own, own)
            );

            write_tier(nested.checkout.join(".eidnara"), Some(at_the_root), 1_000);
            let (config, warnings) = load_of_route(&nested.home, &nested.project);

            let expected = DaemonConfig {
                memory_enabled: own && !matches!(told, Some(ROOT_TURNS_OFF | ROOT_UNREAD)),
                memory_auto_capture: own
                    && ![
                        NO_CAPTURE,
                        NO_CAPTURE_AS_ONE_KEY,
                        NO_CAPTURE_AS_A_STRING,
                        NO_CAPTURE_AS_ONE_KEY_AND_A_STRING,
                        NEITHER,
                    ]
                    .contains(&at_the_root),
                ..(*without).clone()
            };
            assert_eq!(*config, expected, "{at_the_root} above {below:?}");
            assert_eq!(
                warnings,
                Vec::from_iter(told),
                "{at_the_root} above {below:?}"
            );
        }
    }

    /// The nearest entry `.git` ends the reach of a file above: a directory, a file as a submodule has, and one of the project's own. A link of that name without a target is none, and where no directory above has an entry, nothing above is read.
    #[test]
    fn the_nearest_entry_of_git_ends_the_reach_of_a_no_above_it() {
        type Lay = fn(&Nested);
        let rows: [(&str, Lay, bool); 6] = [
            ("nothing between", |_| {}, false),
            (
                "a file between",
                |nested| {
                    std::fs::write(nested.checkout.join("packages/.git"), "gitdir: x").unwrap()
                },
                true,
            ),
            (
                "a directory between",
                |nested| std::fs::create_dir(nested.checkout.join("packages/.git")).unwrap(),
                true,
            ),
            (
                "one of its own",
                |nested| std::fs::create_dir(nested.project.join(".git")).unwrap(),
                true,
            ),
            (
                "a link to nothing between",
                |nested| {
                    let link = nested.checkout.join("packages/.git");
                    std::os::unix::fs::symlink("nowhere", link).unwrap();
                },
                false,
            ),
            (
                "none above",
                |nested| std::fs::remove_dir(nested.checkout.join(".git")).unwrap(),
                true,
            ),
        ];
        for (case, lay, on) in rows {
            for below in [None, Some(r#"{ "memory": { "enabled": true } }"#)] {
                let nested = Nested::new();
                lay(&nested);
                write_tier(nested.checkout.join(".eidnara"), Some(OFF), 1_000);
                write_tier(nested.project.join(".eidnara"), below, 1_000);
                let (config, warnings) = load_of_route(&nested.home, &nested.project);
                assert_eq!(config.memory_enabled, on, "{case}, {below:?} below");
                assert_eq!(warnings.is_empty(), on, "{case}: {warnings:?}");
            }
        }
    }

    /// A no to the review at the root of a checkout holds below it, whatever the file there says, and takes back the consents that the review alone turned on. A yes there turns nothing on. A file that gives no object takes the review with memory.
    #[test]
    fn a_no_to_the_review_at_the_root_of_a_checkout_holds_below_it() {
        const YES: &str = r#"{ "memory_reviewer": { "enabled": true } }"#;
        const NO: &str = r#"{ "memory_reviewer": { "enabled": false } }"#;
        const ON: &str =
            r#""history_summarizer": { "model": "one/a" }, "memory_reviewer": { "enabled": true }"#;
        let on = format!("{{ {ON} }}");
        let named = format!("{{ {ON}, \"source_capture\": {{ \"enabled\": true }} }}");
        let candidates =
            format!("{{ {ON}, \"contradiction_candidates\": {{ \"enabled\": true }} }}");
        const NO_AS_A_STRING: &str = r#"{ "memory_reviewer": { "enabled": "false" } }"#;
        for (user, at_the_root, below, is_on, consents) in [
            (&*on, None, None, true, [true, true]),
            (&*on, Some("{}"), None, true, [true, true]),
            (&*on, Some("{}"), Some(NO), false, [false, false]),
            (&*on, Some(YES), None, true, [true, true]),
            (&*on, Some(NO_AS_A_STRING), None, true, [true, true]),
            (&*on, Some(NO), None, false, [false, false]),
            (&*on, Some(NO), Some(YES), false, [false, false]),
            (&*named, Some(NO), None, false, [true, false]),
            (&*candidates, Some(NO), None, false, [false, true]),
            (&*on, Some("{"), None, false, [true, true]),
            ("{}", Some(YES), None, false, [false, false]),
        ] {
            let nested = Nested::new();
            write_tier(nested.home.join("eidnara"), Some(user), 1_000);
            write_tier(nested.project.join(".eidnara"), below, 1_000);
            write_tier(nested.checkout.join(".eidnara"), at_the_root, 1_000);
            let (config, warnings) = load_of_route(&nested.home, &nested.project);
            let case = format!("{user}, {at_the_root:?} above {below:?}");
            let told = (at_the_root == Some("{")).then_some(ROOT_UNREAD);
            assert_eq!(warnings, Vec::from_iter(told), "{case}");
            assert_eq!(config.memory_reviewer_model().is_some(), is_on, "{case}");
            assert_eq!(config.memory_reviewer.by_user, user != "{}", "{case}");
            let kept = [
                config.source_capture_enabled,
                config.contradiction_candidates_enabled,
            ];
            assert_eq!(kept, consents, "{case}");
        }
    }

    /// The merge that the cache keeps is of the file at the checkout's root as well, so the next load reads a change of it, and finds a root that is another one by then. No earlier object stands in for that file, so memory is back with the load behind its removal.
    #[test]
    fn a_change_of_the_file_at_the_checkouts_root_is_read_by_the_next_load() {
        let nested = Nested::new();
        write_tier(nested.home.join("eidnara"), Some("{}"), 1_000);
        write_tier(nested.checkout.join(".eidnara"), Some("{}"), 1_000);
        std::thread::sleep(RECENT_CHANGE_MARGIN + Duration::from_millis(100));
        let cache = Mutex::new(ConfigCache::default());
        let reader = reader_of(nested.home.join("eidnara/eidnara"));
        let load = || ConfigCache::effective_for_project(&cache, &reader, &nested.project);
        let first = load();
        assert!(first.memory_enabled);
        assert!(
            Arc::ptr_eq(&first, &load()),
            "the second load is the kept merge"
        );

        write_tier(nested.checkout.join(".eidnara"), Some(OFF), 2_000);
        assert!(!load().memory_enabled);
        std::fs::remove_file(nested.checkout.join(".eidnara/eidnara.jsonc")).unwrap();
        assert!(load().memory_enabled);

        // The project becomes a checkout by itself while its files stand as they were merged.
        write_tier(nested.checkout.join(".eidnara"), Some(OFF), 2_000);
        std::thread::sleep(RECENT_CHANGE_MARGIN + Duration::from_millis(100));
        let kept = load();
        assert!(!kept.memory_enabled && Arc::ptr_eq(&kept, &load()));
        std::fs::create_dir(nested.project.join(".git")).unwrap();
        assert!(load().memory_enabled);
    }

    /// A file at the checkout's root that breaks turns memory off below it, and the review with it, until it is right again, also where the same cache read it whole before. In a route of the root itself, whose own file it is, that earlier object stands in for it, and the review is off all the same.
    #[test]
    fn a_file_at_the_checkouts_root_that_breaks_turns_memory_off_below_it_until_it_is_right() {
        let nested = Nested::new();
        let own = r#"{ "history_summarizer": { "model": "one/a" }, "memory_reviewer": { "enabled": true } }"#;
        write_tier(nested.home.join("eidnara"), Some(own), 1_000);
        let (mut below, mut at_the_root) = (ConfigCache::default(), ConfigCache::default());
        for (text, mtime, told) in [
            ("{}", 1_000, None),
            ("{", 2_000, Some(ROOT_UNREAD)),
            ("{}", 3_000, None),
        ] {
            write_tier(nested.checkout.join(".eidnara"), Some(text), mtime);
            let load = |cache: &mut ConfigCache, project: &Path| {
                cache.effective_for_env(nested.home.to_str(), None, project)
            };
            let (config, warnings) = load(&mut below, &nested.project);
            assert_eq!(config.memory_enabled, told.is_none(), "{text}, {mtime}");
            let is_reviewed = config.memory_reviewer_model().is_some();
            assert_eq!(is_reviewed, told.is_none(), "{text}, {mtime}");
            assert_eq!(warnings, Vec::from_iter(told), "{text}, {mtime}");
            let (config, _) = load(&mut at_the_root, &nested.checkout);
            assert!(config.memory_enabled, "{text}, {mtime}: at the root");
            let is_reviewed = config.memory_reviewer_model().is_some();
            assert_eq!(is_reviewed, told.is_none(), "{text}, {mtime}: at the root");
        }
        std::fs::remove_dir_all(nested.checkout.join(".eidnara")).unwrap();
        std::fs::write(nested.checkout.join(".eidnara"), "").unwrap();
        let (config, warnings) =
            below.effective_for_env(nested.home.to_str(), None, &nested.project);
        assert!(!config.memory_enabled && config.memory_reviewer_model().is_none());
        assert_eq!(warnings, [ROOT_UNREAD]);
    }

    /// An earlier version of the user's file stands in for one that the daemon refuses, below a checkout's root as elsewhere. The refused one turns no review on, and a merge of the root's file with that one would take back what the earlier one turned on.
    #[test]
    fn a_users_file_that_is_refused_takes_no_consent_back_below_a_checkouts_root() {
        const REFUSED: &str = r#"{ "history_summarizer": { "disabled": true } }"#;
        let nested = Nested::new();
        let own = r#"{ "history_summarizer": { "model": "one/a" }, "memory_reviewer": { "enabled": true } }"#;
        write_tier(nested.checkout.join(".eidnara"), Some("{}"), 1_000);
        let mut cache = ConfigCache::default();
        for (user, mtime) in [(own, 1_000), (REFUSED, 2_000)] {
            write_tier(nested.home.join("eidnara"), Some(user), mtime);
            let (config, _) = cache.effective_for_env(nested.home.to_str(), None, &nested.project);
            let is_admitted = config.admission == ConfigAdmission::Admitted;
            assert_eq!(is_admitted, user == own);
            assert!(config.source_capture_enabled && config.contradiction_candidates_enabled);
        }
    }

    /// The route behind a refused file goes by the version before it, and the no in the refused one still ends what the review alone turned on. Rejects a load that keeps source capture and candidates by the earlier version, and one that takes them from every refused file.
    #[test]
    fn a_no_to_the_review_in_a_refused_project_file_takes_the_consents_back() {
        let nested = Nested::new();
        let own = r#"{ "history_summarizer": { "model": "one/a" }, "memory_reviewer": { "enabled": true } }"#;
        write_tier(nested.home.join("eidnara"), Some(own), 1_000);
        for (review, kept) in [("true", true), ("false", false)] {
            let refused = format!(
                r#"{{ "history_summarizer": {{ "disabled": true }}, "memory_reviewer": {{ "enabled": {review} }} }}"#
            );
            let mut cache = ConfigCache::default();
            for (project, mtime) in [("{}", 1_000), (&*refused, 2_000)] {
                write_tier(nested.project.join(".eidnara"), Some(project), mtime);
                let (config, _) =
                    cache.effective_for_env(nested.home.to_str(), None, &nested.project);
                let is_admitted = config.admission == ConfigAdmission::Admitted;
                assert_eq!(is_admitted, project == "{}");
                let consents = [
                    config.source_capture_enabled,
                    config.contradiction_candidates_enabled,
                ];
                assert_eq!(consents, [is_admitted || kept; 2], "{project}");
            }
        }
    }

    /// A held no to the review holds through the first look that misses its file, asks for a second one, and leaves memory on. A `true` and a value that is no boolean say nothing, so their file is missed like any other.
    #[test]
    fn a_no_to_the_review_alone_stands_in_for_its_missing_file() {
        let nested = Nested::new();
        let own = r#"{ "history_summarizer": { "model": "one/a" }, "memory_reviewer": { "enabled": true } }"#;
        write_tier(nested.home.join("eidnara"), Some(own), 1_000);
        let reader = reader_of(nested.home.join("eidnara/eidnara"));
        for value in ["false", "true", r#""false""#, "null"] {
            let project = format!(r#"{{ "memory_reviewer": {{ "enabled": {value} }} }}"#);
            let cache = Mutex::new(ConfigCache::default());
            let load = || ConfigCache::effective_for_project(&cache, &reader, &nested.project);
            write_tier(nested.project.join(".eidnara"), Some(&project), 1_000);
            load();
            std::fs::remove_file(nested.project.join(".eidnara/eidnara.jsonc")).unwrap();
            let config = load();
            let is_reviewed = config.memory_reviewer_model().is_some();
            let read = [is_reviewed, config.opt_out_missing, config.memory_enabled];
            let is_a_no = value == "false";
            assert_eq!(read, [!is_a_no, is_a_no, true], "{value}");
        }
    }

    /// A look asks the routes' cache what it holds and lets it go again, so a file that does not answer a look holds up no open.
    #[test]
    fn a_look_holds_the_cache_of_the_routes_while_it_reads_no_file() {
        let nested = Nested::new();
        write_tier(nested.home.join("eidnara"), Some("{}"), 1_000);
        write_tier(nested.project.join(".eidnara"), Some("{}"), 1_000);
        let routes = Arc::new(Mutex::new(ConfigCache::default()));
        let (asked, reads) = (Arc::clone(&routes), Arc::new(Mutex::new(0)));
        let (inner, counted) = (
            reader_of(nested.home.join("eidnara/eidnara")),
            Arc::clone(&reads),
        );
        let reader = move |root: Option<&Path>, held: &Arc<TierConfig>| {
            assert!(asked.try_lock().is_ok(), "{root:?}");
            *counted.lock().unwrap() += 1;
            inner(root, held)
        };
        let cache = Mutex::new(ConfigCache {
            routes: Some(routes),
            ..Default::default()
        });
        ConfigCache::look(&cache, &reader, &nested.project);
        assert!(
            *reads.lock().unwrap() >= 2,
            "the user's file and the project's"
        );
    }

    /// A summarizer that is disabled turns the review off, so its model holds no session back. A refused file is merged without its summarizer block, and with no earlier version to go by it turns no review on either. Rejects a load that keeps the user's word there.
    #[test]
    fn a_first_users_file_that_is_refused_holds_no_session_for_its_reviewer() {
        const REVIEWER: &str = r#""history_summarizer": { "disable": true }, "memory_reviewer": { "enabled": true, "model": "openai/reviewer" }"#;
        let nested = Nested::new();
        let differences = host_runtime::RouteDifferences {
            addresses: [("openai", host_runtime::AddressDifference::AbsentOnRoute)].into(),
            ..Default::default()
        };
        for refused in [false, true] {
            let compaction = if refused {
                r#", "compaction": { "nope": 1 }"#
            } else {
                ""
            };
            let own = format!("{{ {REVIEWER}{compaction} }}");
            write_tier(nested.home.join("eidnara"), Some(&own), 1_000);
            let mut cache = ConfigCache::default();
            let (config, _) = cache.effective_for_env(nested.home.to_str(), None, &nested.project);
            let is_admitted = config.admission == ConfigAdmission::Admitted;
            assert_eq!(is_admitted, !refused);
            assert!(!config.asks_under_other_keys("pi", &differences), "{own}");
        }
    }

    /// What `config` reads of the four switches: memory, promotion, capture and the search hint.
    fn switches(config: &DaemonConfig) -> [bool; 4] {
        [
            config.memory_enabled,
            config.auto_promote,
            config.memory_auto_capture,
            config.auto_search.enabled,
        ]
    }

    /// A value that no reader can read turns its own switch off in either tier, and the one warning names the key and the file and not the value. A loader that leaves such a switch on fails here, and so does a warning that names the tier alone. An arm that takes a `1` or the text `"true"` for a yes fails here too, and one that takes an object in a switch's place for a key left out.
    #[test]
    fn a_wrong_form_names_its_key_and_its_file() {
        const OFF: &str = "memory is off";
        const FALSE: &str = "it counts as false";
        let rows = [
            (
                r#"{ "enabled": @ }"#,
                "/memory/enabled",
                OFF,
                [false, true, true, true],
            ),
            (
                r#"{ "auto_promote": @ }"#,
                "/memory/auto_promote",
                FALSE,
                [true, false, true, true],
            ),
            (
                r#"{ "auto_capture": @ }"#,
                "/memory/auto_capture",
                FALSE,
                [true, true, false, true],
            ),
            (
                r#"{ "auto_search": { "enabled": @ } }"#,
                "/memory/auto_search/enabled",
                FALSE,
                [true, true, true, false],
            ),
            (
                r#"{ "auto_search": @ }"#,
                "/memory/auto_search/enabled",
                FALSE,
                [true, true, true, false],
            ),
            ("@", "/memory/enabled", OFF, [false; 4]),
        ];
        for (tier, user_tier) in [("user", true), ("project", false)] {
            for (block, key, follows, reads) in rows {
                // In a block's place an object is a block, which names no switch.
                let leaf = key.rsplit('/').next().unwrap();
                let object = block
                    .contains(&format!(r#""{leaf}": @"#))
                    .then_some(r#"{ "value-of-the-file": false }"#);
                let values = [
                    r#""value-of-the-file""#,
                    "null",
                    "0",
                    "1",
                    r#""true""#,
                    "[true]",
                ];
                for value in values.into_iter().chain(object) {
                    let text = format!(r#"{{ "memory": {} }}"#, block.replace('@', value));
                    let home = tempfile::tempdir().unwrap();
                    let project = tempfile::tempdir().unwrap();
                    let dir = tier_dir(user_tier, home.path(), project.path());
                    write_tier(dir.clone(), Some(&text), 1_000);
                    let (config, warnings) = ConfigCache::default().effective_for_env(
                        home.path().to_str(),
                        None,
                        project.path(),
                    );
                    let file = if user_tier {
                        dir.join("eidnara.jsonc").display().to_string()
                    } else {
                        ".eidnara/eidnara.jsonc of the bound project".to_owned()
                    };
                    let told = format!(
                        "{key} in the {tier} tier is not a literal boolean; {follows} (config file {file})"
                    );
                    assert_eq!((switches(&config), warnings), (reads, vec![told]), "{text}");
                }
            }
        }
        // Where both files hold a wrong form of one switch, each is told of with its own file. A load that tells of the first alone fails here.
        let text = r#"{ "memory": { "auto_promote": "value-of-the-file" } }"#;
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let users = tier_dir(true, home.path(), project.path());
        write_tier(users.clone(), Some(text), 1_000);
        write_tier(
            tier_dir(false, home.path(), project.path()),
            Some(text),
            1_000,
        );
        let (config, warnings) =
            ConfigCache::default().effective_for_env(home.path().to_str(), None, project.path());
        let told = |tier: &str, file: &str| {
            format!(
                "/memory/auto_promote in the {tier} tier is not a literal boolean; {FALSE} (config file {file})"
            )
        };
        let own = users.join("eidnara.jsonc").display().to_string();
        let both = vec![
            told("user", &own),
            told("project", ".eidnara/eidnara.jsonc of the bound project"),
        ];
        assert_eq!(
            (switches(&config), warnings),
            ([true, false, true, true], both)
        );
    }

    /// Of a key that an object holds twice the last value counts, as for the plugins, and the load says so of either tier's file. A daemon that keeps the first value or says nothing fails here, and so does one that tells of a key in a value that was itself replaced.
    #[test]
    fn a_key_written_twice_in_a_projects_file_is_warned_of() {
        let told = |keys: &[&str]| -> Vec<String> {
            let tell = |key| {
                format!(
                    "{key} stands more than once. Only the last one counts, and nothing of the others does."
                )
            };
            keys.iter().map(tell).collect()
        };
        for user_tier in [false, true] {
            for (text, captures, keys) in [
                (
                    r#"{ "memory": { "auto_capture": true, "auto_capture": false } }"#,
                    false,
                    &["/memory/auto_capture"][..],
                ),
                (
                    r#"{ "memory": { "auto_capture": false }, "memory": { "auto_promote": true } }"#,
                    true,
                    &["/memory"],
                ),
                (
                    r#"{ "memory": { "enabled": true, "enabled": true }, "memory": {} }"#,
                    true,
                    &["/memory"],
                ),
                (
                    r#"{ "own": 1, "own": { "a": 1, "a": 2 }, "disabled_hooks": [0, { "b\n": 1, "b\u000a": 2 }] }"#,
                    true,
                    &["/own", "/disabled_hooks/1/b\\n", "/own/a"],
                ),
                (
                    r#"{ "memory": { "auto_search": { "enabled": true }, "enabled": true } }"#,
                    true,
                    &[],
                ),
            ] {
                let (config, warnings) = read_alone(user_tier, text);
                let told_of = warnings
                    .into_iter()
                    .filter(|told| told.contains(" stands "));
                assert_eq!(config.memory_auto_capture, captures, "{text}");
                assert_eq!(told_of.collect::<Vec<_>>(), told(keys), "{text}");
            }
        }
        // The log takes so many lines and no more.
        let many: Vec<_> = (0..20)
            .map(|key| format!(r#""{key}": 1, "{key}": 2"#))
            .collect();
        let (_, warnings) = read_alone(false, &format!("{{ {} }}", many.join(", ")));
        let told_of = warnings.iter().filter(|told| told.contains(" stands "));
        assert_eq!(told_of.count(), 8);
        let long = "k".repeat(300);
        let (_, warnings) = read_alone(false, &format!(r#"{{ "{long}": 1, "{long}": 2 }}"#));
        let cut = format!("/{} stands more than once. ", &long[..200]);
        assert!(warnings.iter().any(|told| told.starts_with(&cut)));
    }

    /// An earlier version that stands in for a refused file is named as one, since the file by now can hold a literal `true`. A warning that gives the file itself for the stand-in's form fails here, and so does a load that tells of the stand-in of the user's file alone.
    #[test]
    fn a_wrong_form_of_a_stand_in_is_told_of_the_earlier_version() {
        for (user_tier, not_boolean) in [(true, USER_NOT_BOOLEAN), (false, PROJECT_NOT_BOOLEAN)] {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let dir = tier_dir(user_tier, home.path(), project.path());
            // The version that stands in can be one of the tier's other file name.
            for name in ["eidnara.jsonc", "eidnara.json"] {
                let mut cache = ConfigCache::default();
                let mut load =
                    || cache.effective_for_env(home.path().to_str(), None, project.path());
                let _ = std::fs::remove_dir_all(&dir);
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(dir.join(name), STRING).unwrap();
                load();
                write_tier(dir.clone(), Some(ON_REJECTED), 2_000);
                let (config, warnings) = load();
                assert!(!config.memory_enabled, "{name}");
                let file = if user_tier {
                    dir.join(name).display().to_string()
                } else {
                    format!(".eidnara/{name} of the bound project")
                };
                let told = format!("{not_boolean} (an earlier version of config file {file})");
                let of_the_switch =
                    (warnings.iter()).filter(|told| told.contains("/memory/enabled"));
                assert_eq!(of_the_switch.collect::<Vec<_>>(), [&told], "{name}");
            }
        }
    }

    /// A tier reads as the parser's own `Value` parse reads it, to the depth that it takes and no deeper. A reader that lacks a kind of number, keeps a first key or takes a deeper file fails here.
    #[test]
    fn a_tier_reads_as_the_parsers_value_does() {
        let nested = |depth| format!("{}{}", "[".repeat(depth), "]".repeat(depth));
        for text in [
            r#"{ "a": [-1, 0, 18446744073709551615, -0.5, 1e300, null, true, "\u00e9\n"], "b": {}, "b": { "c": [] } }"#,
            "-7",
            "1e999",
            r#"{ "a": 1 "#,
            r#"{ "a": 1 } 2"#,
            &nested(127),
            &nested(128),
        ] {
            let own = parse_tier(text).map(|tier| tier.0);
            let parsers = serde_json::from_str::<Value>(text);
            let words = |read: serde_json::Result<Value>| read.map_err(|fault| fault.to_string());
            assert_eq!(words(own), words(parsers), "{text}");
        }
    }

    /// The parser's own name for a raw value is a key that nobody else reads as one. Its `Value` parse takes an object that holds it first for the document in its string, and drops the name's meaning elsewhere. A file that holds it in any object, in any spelling and at any place reads as one that gives no object. A look at the text, at the first key or at the parsed document fails here.
    #[test]
    fn a_tier_that_holds_the_parsers_own_key_is_refused() {
        for text in [
            r#"{ "$serde_json::private::RawValue": "{}" }"#,
            r#"{ "\u0024serde_json::private::RawValue": "{}" }"#,
            r#"{ "memory": { "enabled": true, "$serde_json::private::RawValue": 1 } }"#,
            r#"{ "disabled_hooks": [{ "$serde_json::private::RawValue": "1" }] }"#,
            r#"{ "memory": { "$serde_json::private::RawValue": "{}" }, "memory": {} }"#,
        ] {
            for user_tier in [true, false] {
                let home = tempfile::tempdir().unwrap();
                let project = tempfile::tempdir().unwrap();
                let dir = tier_dir(user_tier, home.path(), project.path());
                write_tier(dir, Some(text), 1_000);
                let (config, warnings) = ConfigCache::default().effective_for_env(
                    home.path().to_str(),
                    None,
                    project.path(),
                );
                assert_eq!(switches(&config), [false; 4], "{text}");
                assert_ne!(config.admission, ConfigAdmission::Admitted, "{text}");
                let refused = "is not valid JSONC (the key $serde_json::private::RawValue, ";
                assert!(
                    warnings.iter().any(|warning| warning.contains(refused)),
                    "{text}: {warnings:?}"
                );
            }
        }
        // As a value it is a text like any other.
        let (config, _) = read_alone(true, r#"{ "language": "$serde_json::private::RawValue" }"#);
        assert_eq!(switches(&config), [true; 4]);
    }

    /// The table loads each file within the margin of its write, so the cache reads every file anew at every load. Here the rejected file has settled, and a new file in the other tier takes the next load past the memo, to a merge of the rejected tier as the cache holds it.
    #[test]
    fn a_rejected_tier_that_the_cache_holds_keeps_its_opt_out_in_the_next_merge() {
        for (user_holds, holds) in [(true, USER_HOLDS), (false, PROJECT_HOLDS)] {
            let home = tempfile::tempdir().unwrap();
            let project = tempfile::tempdir().unwrap();
            let user_dir = home.path().join("eidnara");
            let project_dir = project.path().join(".eidnara");
            let (rejected, other) = if user_holds {
                (user_dir, project_dir)
            } else {
                (project_dir, user_dir)
            };
            let mut cache = ConfigCache::default();
            let load = |cache: &mut ConfigCache| {
                cache.effective_for_env(home.path().to_str(), None, project.path())
            };
            write_tier(rejected.clone(), Some("{}"), 1_000);
            assert!(load(&mut cache).0.memory_enabled);
            write_tier(rejected, Some(OFF_REJECTED), 2_000);
            std::thread::sleep(RECENT_CHANGE_MARGIN + std::time::Duration::from_millis(100));
            assert!(!load(&mut cache).0.memory_enabled);
            let tiers = |cache: &ConfigCache| {
                if user_holds {
                    (Arc::clone(&cache.user), Arc::clone(&cache.project))
                } else {
                    (Arc::clone(&cache.project), Arc::clone(&cache.user))
                }
            };
            let (held, _) = tiers(&cache);
            write_tier(other, Some("{}"), 3_000);

            let (config, warnings) = load(&mut cache);

            let (served, reread) = tiers(&cache);
            assert!(Arc::ptr_eq(&held, &served), "the cache serves the tier");
            assert_eq!(reread.value, Some(serde_json::json!({})), "a merge");
            assert!(!config.memory_enabled, "{holds}");
            assert!(
                warnings.iter().any(|warning| warning == holds),
                "{warnings:?}"
            );
        }
    }

    /// The ways in which a file is there and gives no object. Each one that is written as text holds an opt-out, but for the array.
    const GIVES_NO_OBJECT: [&str; 6] = [
        "cut short",
        "an array",
        "Latin-1",
        "over the limit",
        "a directory",
        "a link to nothing",
    ];

    fn put_without_object(file: &Path, how: &str) {
        std::fs::remove_file(file).ok();
        let text = match how {
            "cut short" => br#"{ "memory": { "enabled": false }"#.to_vec(),
            "an array" => b"[]".to_vec(),
            "Latin-1" => [OFF.as_bytes(), b" // d\xe9sactiv\xe9"].concat(),
            "over the limit" => {
                [OFF.as_bytes(), &vec![b' '; MAX_CONFIG_TIER_BYTES as usize]].concat()
            }
            "a directory" => return std::fs::create_dir(file).unwrap(),
            "a link to nothing" => return std::os::unix::fs::symlink("gone", file).unwrap(),
            other => panic!("no such file: {other}"),
        };
        std::fs::write(file, text).unwrap();
    }

    /// Such a file may hold an opt-out that nobody can read, so memory is off until it reads, on a first load and behind one that found no file. An object that an earlier load admitted stands in for it, with the switches as that object had them.
    #[test]
    fn a_file_that_gives_no_object_turns_memory_off_unless_an_earlier_object_stands_in() {
        for tier in ["user", "project"] {
            for how in GIVES_NO_OBJECT {
                let dir = tempfile::tempdir().unwrap();
                let user = dir.path().join("user.jsonc");
                let project = dir.path().join("project");
                std::fs::create_dir_all(project.join(".eidnara")).unwrap();
                let file = if tier == "user" {
                    user.clone()
                } else {
                    project.join(".eidnara/eidnara.jsonc")
                };
                let named = if tier == "user" {
                    user.to_str().unwrap()
                } else {
                    ".eidnara/eidnara.jsonc of the bound project"
                };
                let off = format!(
                    "the {tier} tier ({named}) gives no JSON object and may hold an opt-out; memory is off for every session bound before it reads"
                );
                let load = |cache: &mut ConfigCache| {
                    let (config, warnings) = cache.effective_with_warnings(Some(&user), &project);
                    let told = warnings.iter().filter(|warning| **warning == off).count();
                    ((config.memory_enabled, config.auto_promote), told)
                };

                let mut found_none = ConfigCache::default();
                assert_eq!(load(&mut found_none), ((true, true), 0), "{tier}, no file");
                put_without_object(&file, how);
                for cache in [&mut found_none, &mut ConfigCache::default()] {
                    assert_eq!(load(cache), ((false, false), 1), "{tier}, {how}");
                }
                if how == "a directory" {
                    std::fs::remove_dir(&file).unwrap();
                } else {
                    std::fs::remove_file(&file).unwrap();
                }
                std::fs::write(&file, r#"{ "memory": { "auto_promote": false } }"#).unwrap();
                assert_eq!(load(&mut found_none), ((true, false), 0), "{tier}, read");

                std::fs::remove_file(&file).unwrap();
                put_without_object(&file, how);
                assert_eq!(
                    load(&mut found_none),
                    ((true, false), 0),
                    "{tier}, {how} behind an object"
                );
            }
        }
    }

    /// The log's line on the user's file, each worked by hand from README.md's sentences on a file that gives no object. Each load stands beside a project whose own file turns memory off, which the line does not take for the user's.
    #[test]
    fn the_logs_line_tells_the_state_of_the_users_file_and_what_follows_for_memory() {
        const CUT: &str = r#"{ "memory": { "enabled": "#;
        const ON_REJECTED: &str = r#"{ "memory": { "enabled": true }, "compaction": 5 }"#;
        type Row<'a> = (&'a [(&'a str, &'a str)], &'a str, &'a str);
        let rows: [Row; 10] = [
            (&[], "jsonc", "is absent and leaves memory on"),
            (
                &[("jsonc", ON)],
                "jsonc",
                "was read whole and leaves memory on",
            ),
            (
                &[("json", OFF)],
                "json",
                "was read whole and turns memory off",
            ),
            (
                &[("jsonc", CUT)],
                "jsonc",
                "was not read whole and turns memory off",
            ),
            (
                &[("jsonc", ON), ("jsonc", CUT)],
                "jsonc",
                "was not read whole; the configuration accepted before it stands in and leaves memory on",
            ),
            (
                &[("jsonc", OFF), ("jsonc", CUT)],
                "jsonc",
                "was not read whole; the configuration accepted before it stands in and turns memory off",
            ),
            // An object of the other filename gives its settings and does not stand in for memory.
            (
                &[("json", ON), ("jsonc", CUT)],
                "jsonc",
                "was not read whole and turns memory off",
            ),
            (
                &[("jsonc", ON_REJECTED)],
                "jsonc",
                "was read whole and leaves memory on",
            ),
            (
                &[("jsonc", OFF), ("jsonc", ON_REJECTED)],
                "jsonc",
                "was read whole; the configuration accepted before it stands in and turns memory off",
            ),
            // The refused file's own `false` still holds.
            (
                &[("jsonc", ON), ("jsonc", OFF_REJECTED)],
                "jsonc",
                "was read whole and turns memory off",
            ),
        ];
        let project = tempfile::tempdir().unwrap();
        write_tier(project.path().join(".eidnara"), Some(OFF), 1_000);
        for (files, named, said) in rows {
            let home = tempfile::tempdir().unwrap();
            let file = |extension: &str| {
                home.path()
                    .join("eidnara/eidnara")
                    .with_extension(extension)
            };
            std::fs::create_dir(home.path().join("eidnara")).unwrap();
            let mut cache = ConfigCache::default();
            let mut load = || cache.effective_for_env(home.path().to_str(), None, project.path());
            load();
            for (extension, text) in files {
                std::fs::write(file(extension), text).unwrap();
                load();
            }
            let named = file(named);
            assert_eq!(
                cache.user_line,
                format!(
                    "daemon: the user's configuration file {} {said}",
                    named.display()
                ),
                "{files:?}"
            );
            let (config, _) = cache.effective_for_env(home.path().to_str(), None, home.path());
            let on = said.ends_with("leaves memory on");
            assert_eq!(config.memory_enabled, on, "{files:?}");
        }
        let mut cache = ConfigCache::default();
        cache.effective_for_env(None, Some("relative"), project.path());
        assert_eq!(
            cache.user_line,
            "daemon: the user's configuration file (no absolute XDG_CONFIG_HOME or HOME) is absent and leaves memory on"
        );
    }

    /// The user's file is gone behind a version that was cut short, whose place an accepted opt-out took. While that opt-out stands in for the missing file the line stays, and once the removal counts the file is absent.
    #[test]
    fn a_users_file_that_is_missing_for_a_moment_is_not_called_read() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let file = home.path().join("eidnara/eidnara.jsonc");
        std::fs::create_dir(file.parent().unwrap()).unwrap();
        let cache = Mutex::new(ConfigCache::default());
        let reader = reader_of(home.path().join("eidnara/eidnara"));
        let line = || {
            ConfigCache::effective_for_project(&cache, &reader, project.path());
            cache.lock().unwrap().user_line.clone()
        };
        std::fs::write(&file, OFF).unwrap();
        line();
        std::fs::write(&file, "{").unwrap();
        let cut = line();
        assert!(
            cut.ends_with("was not read whole; the configuration accepted before it stands in and turns memory off"),
            "{cut}"
        );
        std::fs::remove_file(&file).unwrap();
        assert_eq!(line(), cut);
        std::thread::sleep(REMOVAL_WAIT);
        let gone = line();
        assert!(gone.ends_with("is absent and leaves memory on"), "{gone}");
    }

    /// The start's report leaves the routes' cache as it is but for the line, which it writes only where none is. A document that it admitted there would stand in for a file that breaks ahead of the first route.
    #[test]
    fn the_starts_report_admits_no_document_and_replaces_no_line() {
        let cache = Mutex::new(ConfigCache::default());
        ConfigCache::report_user_file(&cache);
        assert!(cache.lock().unwrap().admitted_user.is_none());
        assert_eq!(cache.lock().unwrap().loads, 0);
        assert!(!cache.lock().unwrap().user_line.is_empty());
        cache.lock().unwrap().user_line = "a route's".to_owned();
        ConfigCache::report_user_file(&cache);
        assert_eq!(cache.lock().unwrap().user_line, "a route's");
    }

    /// The parser's own fault for this object would quote its number, which neither warning on the file may hold.
    #[test]
    fn a_refused_key_of_the_parsers_own_is_told_by_its_name_and_position() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let text = r#"{"$serde_json::private::RawValue": 48151623}"#;
        write_tier(home.path().join("eidnara"), Some(text), 1_000);
        let (_, warnings) =
            ConfigCache::default().effective_for_env(home.path().to_str(), None, project.path());
        let fault = "is not valid JSONC (the key $serde_json::private::RawValue, which the parser keeps for itself, at line 1 column ";
        let told = |warning: &&String| warning.contains(fault);
        assert_eq!(warnings.iter().filter(told).count(), 2, "{warnings:?}");
        assert!(!warnings.concat().contains("48151623"), "{warnings:?}");
    }

    /// Each key the loader reads, and a misspelled one in each block it guards, holds a word of the file's own in a file of its own, the user's and a project's alike: as a string, as a reference, and in a list. The loader warns of what it ignores and refuses, and no warning holds the word. A warning that quotes the value it ignores fails here.
    #[test]
    fn no_warning_holds_a_value_of_a_key() {
        const WORD: &str = "quincezq";
        let reference = format!("{{env:{WORD}}}");
        let values = [
            Value::from(WORD),
            Value::from(&*reference),
            Value::from(vec![&*reference, WORD]),
        ];
        let read = ConfigKey::ALL.iter().map(|key| key.pointer().to_owned());
        let misspelled = AUTHORITY_BLOCKS.map(|block| format!("/{block}/modle"));
        let mut warned = Vec::new();
        for pointer in read.chain(misspelled) {
            for value in &values {
                let mut document = Value::Null;
                let mut at = &mut document;
                for name in pointer[1..].split('/') {
                    at = &mut at[name];
                }
                *at = value.clone();
                let home = tempfile::tempdir().unwrap();
                let project = tempfile::tempdir().unwrap();
                let text = document.to_string();
                write_tier(home.path().join("eidnara"), Some(&text), 1_000);
                write_tier(project.path().join(".eidnara"), Some(&text), 1_000);
                let (_, warnings) = ConfigCache::default().effective_for_env(
                    home.path().to_str(),
                    None,
                    project.path(),
                );
                let held = warnings.concat().contains(WORD);
                assert!(!held, "{pointer} {value}: {warnings:#?}");
                warned.extend(warnings);
            }
        }
        // The loader told of the switch, of a misspelled key, of the guidance file and of a model, so the values reached it.
        for told in [
            "/memory/enabled in the user tier is not a literal boolean",
            "unknown key compaction.modle in the project tier",
            "prompt_surface.guidance_override_path could not be read",
            "ignoring a /history_summarizer/fallback_models value",
        ] {
            let tells = |warning: &String| warning.contains(told);
            assert!(warned.iter().any(tells), "{told}: {warned:#?}");
        }
    }

    /// The directory of a file is the link here, as a tool that keeps settings in a repository can make one, and the repository is on a disk that is not mounted. A daemon that found no file ahead of that sees the link, and the settings count when they are back.
    #[test]
    fn a_file_below_a_directory_link_to_nothing_turns_memory_off_until_it_is_back() {
        for tier in ["user", "project"] {
            let dir = tempfile::tempdir().unwrap();
            let project = dir.path().join("project");
            let config = dir.path().join("config");
            for path in [&project, &config] {
                std::fs::create_dir(path).unwrap();
            }
            let (link, shown) = if tier == "user" {
                let link = config.join("eidnara");
                let shown = link.join("eidnara.jsonc").display().to_string();
                (link, shown)
            } else {
                let shown = ".eidnara/eidnara.jsonc of the bound project".to_string();
                (project.join(".eidnara"), shown)
            };
            let load =
                |cache: &mut ConfigCache| cache.effective_for_env(config.to_str(), None, &project);
            let mut found_none = ConfigCache::default();
            let (config, warnings) = load(&mut found_none);
            assert!(config.memory_enabled && warnings.is_empty(), "{warnings:?}");

            let unmounted = dir.path().join("unmounted");
            std::os::unix::fs::symlink(&unmounted, &link).unwrap();
            for cache in [&mut found_none, &mut ConfigCache::default()] {
                let (config, warnings) = load(cache);
                assert!(!config.memory_enabled && !config.auto_promote, "{tier}");
                assert_ne!(config.admission, ConfigAdmission::Admitted, "{tier}");
                let refusal = format!("config file {shown} could not be read (");
                assert!(
                    warnings.iter().any(|warning| warning.starts_with(&refusal)),
                    "{tier}: {warnings:?}"
                );
            }

            std::fs::create_dir(&unmounted).unwrap();
            let (config, warnings) = load(&mut found_none);
            assert!(config.memory_enabled && warnings.is_empty(), "{warnings:?}");
            std::fs::write(unmounted.join("eidnara.jsonc"), OFF).unwrap();
            assert!(!load(&mut found_none).0.memory_enabled, "{tier}");
        }
    }

    /// The directory from which the home goes up is removed and made again while the daemon runs. Rejects a daemon that serves the missing file that it holds, for which it asks the status of the path alone, one that drops the document it accepted, one that looks at the first `..` of the path in place of the last, and one that takes U+FFFD in a project's path for the sign.
    #[test]
    fn a_home_that_comes_to_lead_nowhere_turns_memory_off_until_it_leads_on() {
        let dir = tempfile::tempdir().unwrap();
        let [project, real, up] =
            ["project-\u{fffd}", "real", "up"].map(|name| dir.path().join(name));
        for path in [&project, &real, &up] {
            std::fs::create_dir(path).unwrap();
        }
        let home = dir.path().join("real/../up/../cfg");
        let load = |cache: &mut ConfigCache| cache.effective_for_env(home.to_str(), None, &project);
        let mut found_none = ConfigCache::default();
        let (config, warnings) = load(&mut found_none);
        assert!(config.memory_enabled && warnings.is_empty(), "{warnings:?}");

        std::fs::remove_dir(&up).unwrap();
        let (config, warnings) = load(&mut found_none);
        assert!(!config.memory_enabled && !config.auto_promote);
        let cause = "goes up with `..` from a directory that is not there";
        assert!(
            warnings.iter().any(|line| line.contains(cause)),
            "{warnings:?}"
        );

        std::fs::create_dir(&up).unwrap();
        let (config, warnings) = load(&mut found_none);
        assert!(config.memory_enabled && warnings.is_empty(), "{warnings:?}");

        write_tier(dir.path().join("cfg/eidnara"), Some(ON), 1_000);
        let mut found_one = ConfigCache::default();
        assert!(load(&mut found_one).0.memory_enabled);
        std::fs::remove_dir(&up).unwrap();
        let (config, warnings) = load(&mut found_one);
        assert!(config.memory_enabled, "{warnings:?}");
        assert!(
            warnings.iter().any(|line| line.contains(cause)),
            "{warnings:?}"
        );
    }

    /// The warnings of a route's load under each fault of a home, with a file that turns memory on where the name or the folded path leads. Rejects a sign without its cause and cure, a dangling link that is no sign, a sign that takes the place of the cause that the open gives where something else than a directory stands ahead of the `..`, and a daemon that reads an `eidnara.json` where the sign holds for an `eidnara.jsonc` alone.
    #[test]
    fn a_home_that_is_not_followed_is_told_with_its_cause() {
        const NOT_DECODED: &str = "was not read: the name of the configuration home is not UTF-8; memory is off until it is";
        const NOT_RESOLVED: &str = "was not read: the path of the configuration home goes up with `..` from a directory that is not there; memory is off until that directory exists or the `..` is gone, unless an earlier version of the file that this daemon accepted stands in for it";
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("plain"), "").unwrap();
        std::os::unix::fs::symlink("gone", dir.path().join("dead")).unwrap();
        for home in ["home-\u{fffd}", "cfg"] {
            write_tier(dir.path().join(home).join("eidnara"), Some(ON), 1_000);
        }
        // The one file of this home is an `eidnara.json`, which counts where no `eidnara.jsonc` stands.
        let json = dir.path().join("json-\u{fffd}/eidnara");
        std::fs::create_dir_all(&json).unwrap();
        std::fs::write(json.join("eidnara.json"), ON).unwrap();
        for (home, name, cause) in [
            ("home-\u{fffd}", "eidnara.jsonc", NOT_DECODED),
            ("json-\u{fffd}", "eidnara.json", NOT_DECODED),
            ("missing/../cfg", "eidnara.jsonc", NOT_RESOLVED),
            ("dead/../cfg", "eidnara.jsonc", NOT_RESOLVED),
            (
                "plain/../cfg",
                "eidnara.jsonc",
                "could not be read (Not a directory (os error 20))",
            ),
        ] {
            let home = dir.path().join(home);
            let (config, warnings) =
                ConfigCache::default().effective_for_env(home.to_str(), None, dir.path());
            assert!(!config.memory_enabled, "{home:?}");
            let file = home.join("eidnara").join(name);
            let told = format!("config file {} {cause}", file.display());
            let is_told = |warning: &String| warning.starts_with(&told);
            assert!(warnings.iter().any(is_told), "{told}: {warnings:#?}");
        }
    }

    /// The directory from which the home goes up goes away once, at some moment of a look, and stays away. Rejects a look that asks for it ahead of the open alone: the open then finds no file, which is a yes to memory and to capture.
    #[test]
    fn a_directory_that_goes_away_during_a_look_leaves_the_file_unread() {
        let dir = tempfile::tempdir().unwrap();
        let up = dir.path().join("up");
        write_tier(dir.path().join("cfg/eidnara"), Some(OFF), 1_000);
        let base = up.join("../cfg/eidnara/eidnara");
        for spins in (0..400).cycle().take(8_000) {
            std::fs::create_dir(&up).unwrap();
            let start = std::sync::Barrier::new(2);
            let (_, tier) = std::thread::scope(|scope| {
                scope.spawn(|| {
                    start.wait();
                    (0..spins * 8).for_each(|_| std::hint::spin_loop());
                    std::fs::remove_dir(&up).unwrap();
                });
                start.wait();
                read_discovered(None, discover_user_tier(base.clone()), &Arc::default())
            });
            assert!(tier.warning.is_some() || tier.turns_memory_off(), "{spins}");
        }
    }

    /// Each file follows one that said yes, and is the first that another one reads. What the user's file says of capture holds at the next question, also where the file is rejected for another key. One that gives no object says no.
    #[test]
    fn consent_to_capture_is_what_the_users_file_says_now() {
        // A no under another name. A session that starts now is refused for it, and one that is open is not told.
        const AT_THE_TOP: &str = r#"{ "memory.auto_capture": false }"#;
        const IN_MEMORY: &str = r#"{ "memory": { "autoCapture": false } }"#;
        const OF_THE_SUMMARIZER: &str = r#"{ "history_summarizer": { "enabled": false } }"#;
        for (document, holds) in [
            (None, true),
            (Some("{}"), true),
            (Some(r#"{ "memory": { "auto_capture": true } }"#), true),
            (Some(r#"{ "compaction": { "nope": 1 } }"#), true),
            (Some(r#"{ "memory": { "auto_capture": false } }"#), false),
            (Some(r#"{ "memory": { "auto_promote": false } }"#), false),
            (Some(OFF), false),
            (Some(r#"{ "memory": { "auto_capture": "false" } }"#), false),
            (Some(r#"{ "memory": "off" }"#), false),
            (Some(r#"{ "enabled": true }"#), true),
            (Some(r#"{ "enabled": false }"#), false),
            (Some(r#"{ "enabled": "no" }"#), false),
            (
                Some(r#"{ "memory": { "auto_capture": false }, "compaction": { "nope": 1 } }"#),
                false,
            ),
            (
                Some(
                    r#"{ "$schema": "x", "toast_duration_ms": 1, "memory": { "auto_inject": {} } }"#,
                ),
                true,
            ),
            (
                Some(r#"{ "autoCapture": 1, "memory": { "auto_capture": false } }"#),
                false,
            ),
            (Some(r#"{ "transform_mode": "rust" }"#), true),
            (Some(AT_THE_TOP), false),
            (Some(IN_MEMORY), false),
            (Some(OF_THE_SUMMARIZER), false),
            (Some("[]"), false),
            (Some("{"), false),
        ] {
            let home = tempfile::tempdir().unwrap();
            let user_dir = home.path().join("eidnara");
            let mut open = CaptureConsent::default();
            let on = r#"{ "memory": { "auto_capture": true } }"#;
            write_tier(user_dir.clone(), Some(on), 1_000);
            let says =
                |consent: &mut CaptureConsent| consent.says(home.path().to_str(), None).unwrap();
            assert!(matches!(says(&mut open), CaptureSetting::Yes { .. }));

            std::fs::remove_dir_all(&user_dir).unwrap();
            write_tier(user_dir, document, 2_000);
            for consent in [&mut open, &mut CaptureConsent::default()] {
                let word = says(consent);
                assert_eq!(
                    matches!(word, CaptureSetting::Yes { .. }),
                    holds,
                    "{document:?}"
                );
                let unread = matches!(
                    document,
                    Some("[]" | "{" | AT_THE_TOP | IN_MEMORY | OF_THE_SUMMARIZER)
                );
                assert_eq!(
                    word == CaptureSetting::No {
                        in_jsonc: true,
                        unread
                    },
                    !holds,
                    "{document:?}: {word:?}"
                );
            }
        }
    }

    /// A look of capture under a configuration home with a fault. No file stands under the first two. Rejects a look that takes the missing file for a yes, one that lets the version of an earlier look stand in, and one that falls back to the file under `HOME`.
    #[test]
    fn consent_to_capture_is_an_unread_no_under_a_home_that_is_not_followed() {
        let dir = tempfile::tempdir().unwrap();
        let up = dir.path().join("up");
        std::fs::create_dir(&up).unwrap();
        write_tier(dir.path().join(".config/eidnara"), Some(ON), 1_000);
        let usable = dir.path().to_str();
        let unread = CaptureSetting::No {
            in_jsonc: true,
            unread: true,
        };
        for home in ["home-\u{fffd}", "missing/../cfg"] {
            let faulty = dir.path().join(home);
            for beside in [None, usable] {
                let word = CaptureConsent::default().says(faulty.to_str(), beside);
                assert_eq!(word, Some(unread.clone()), "{home}, beside {beside:?}");
            }
        }
        let word = CaptureConsent::default().says(None, usable).unwrap();
        assert!(matches!(word, CaptureSetting::Yes { .. }), "{word:?}");

        write_tier(dir.path().join("cfg/eidnara"), Some(ON), 1_000);
        let home = up.join("../cfg");
        let mut consent = CaptureConsent::default();
        let mut says = || consent.says(home.to_str(), None).unwrap();
        // The path goes up, so the first yes shows no stamp either, with `up` never yet away.
        let CaptureSetting::Yes { changed, .. } = says() else {
            panic!("the file says yes");
        };
        assert_eq!(changed.stamped_ms, i64::MIN, "with `up` never yet away");
        std::fs::remove_dir(&up).unwrap();
        assert_eq!(says(), unread);
        std::fs::create_dir(&up).unwrap();
        // The file can have been edited meanwhile, and nothing shows when the directory came back.
        let CaptureSetting::Yes { changed, .. } = says() else {
            panic!("the file says yes");
        };
        assert_eq!(changed.stamped_ms, i64::MIN);
        // A link on the way has a stamp of its own, which the path does not show either.
        std::os::unix::fs::symlink(&up, dir.path().join("link")).unwrap();
        let linked = dir.path().join("link/../cfg");
        let word = CaptureConsent::default().says(linked.to_str(), None);
        let Some(CaptureSetting::Yes { changed, .. }) = word else {
            panic!("the file says yes");
        };
        assert_eq!(changed.stamped_ms, i64::MIN, "behind a link");
    }

    /// The `eidnara.json` beside an `eidnara.jsonc` that cannot be looked up gives its opt-out alone, and nobody can know what the first says of summaries. Rejects a word that takes the opt-out for a file that was read.
    #[test]
    fn an_opt_out_beside_an_unread_file_is_no_yes_to_summaries() {
        for json in [None, Some(OFF), Some(ON)] {
            let home = tempfile::tempdir().unwrap();
            let dir = home.path().join("eidnara");
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(dir.join("plain"), "").unwrap();
            std::os::unix::fs::symlink("plain/target", dir.join("eidnara.jsonc")).unwrap();
            if let Some(json) = json {
                std::fs::write(dir.join("eidnara.json"), json).unwrap();
            }
            let mut consent = CaptureConsent::default();
            let word = consent.says(home.path().to_str(), None).unwrap();
            assert!(matches!(word, CaptureSetting::No { .. }), "{json:?}");
            assert_eq!(consent.summaries(), SummaryWord::Unread, "{json:?}");
        }
    }

    /// The plugins admit a file with a key that they have removed, so capture goes on for it.
    #[test]
    fn the_removed_keys_are_those_that_the_plugins_drop() {
        let keys: Vec<String> = serde_json::from_str(include_str!(
            "../../../packages/opencode-plugin/src/config/__fixtures__/removed-keys.json"
        ))
        .unwrap();
        assert_eq!(keys, REMOVED_KEYS);
    }

    /// Each job that asks a model of the summarizer's chain has none where the user's file turns the summarizer off: the
    /// summaries, the extraction of memories and the judging of them, the statement reading, and the review, the last
    /// two also by a model of their own. The same file without the word gives each of them the model.
    #[test]
    fn a_summarizer_that_is_turned_off_leaves_no_job_a_model_of_its_chain() {
        let reviewers = [
            serde_json::json!({ "enabled": true }),
            serde_json::json!({ "enabled": true, "model": "own/r" }),
        ];
        for (off, reviewer) in [true, false]
            .into_iter()
            .flat_map(|off| reviewers.iter().map(move |reviewer| (off, reviewer)))
        {
            let user = serde_json::json!({
                "history_summarizer": { "model": "one/a", "disable": off },
                "memory": { "statement_reading": { "enabled": true, "model": "own/s" } },
                "memory_reviewer": reviewer
            });
            let config = merge_tiers(Some(&user), None);
            let capture = CaptureModels::of(&config);
            let asked = [
                config.eidnara_folds(),
                capture.permits("one/a"),
                capture.permits_reading("one/a"),
                capture.permits_reading("own/s"),
                config.memory_reviewer_model().is_some(),
                config.named_models().next().is_some(),
                // The review alone has turned the store of sources on here.
                config.source_capture_enabled,
            ];
            assert_eq!(asked, [!off; 7], "disable: {off}, {reviewer}");
        }
    }

    /// The look at the user's file says whether a new summary may be made, whatever was accepted before the file that stands.
    /// A misspelled no is no yes, and neither is a no under another name. A wrong value elsewhere says nothing of summaries.
    #[test]
    fn whether_a_new_summary_is_made_goes_by_the_users_file_as_it_stands() {
        use SummaryWord::{CompactionOff, EidnaraOff, SummarizerOff, Unread, Yes};
        for (document, word) in [
            ("{}", Yes),
            ("{", Unread),
            ("[]", Unread),
            (r#"{ "transform_mode": "rust", "memory": "off" }"#, Yes),
            (r#"{ "history_summarizer.disable": true }"#, Unread),
            (r#"{ "compaction.enabled": false }"#, Unread),
            (r#"{ "history_summarizer": { "enabled": false } }"#, Unread),
            (
                r#"{ "history_summarizer": { "disable": true, "nope": 1 } }"#,
                SummarizerOff,
            ),
            (
                r#"{ "history_summarizer": { "disable": false, "nope": 1 } }"#,
                Unread,
            ),
            (
                r#"{ "history_summarizer": { "disable": true } }"#,
                SummarizerOff,
            ),
            (
                r#"{ "history_summarizer": { "disable": "true" } }"#,
                SummarizerOff,
            ),
            (
                r#"{ "history_summarizer": { "disable": null } }"#,
                SummarizerOff,
            ),
            (r#"{ "history_summarizer": "off" }"#, SummarizerOff),
            (r#"{ "enabled": false }"#, EidnaraOff),
            (r#"{ "enabled": "false" }"#, EidnaraOff),
            (
                r#"{ "enabled": false, "compaction": { "enabled": false }, "nope": 1 }"#,
                EidnaraOff,
            ),
            (r#"{ "Enabled": false }"#, Unread),
            (r#"{ "memory": { "enabled": false } }"#, Yes),
            (r#"{ "compaction": { "enabled": true } }"#, Yes),
            (r#"{ "compaction": { "enable": false } }"#, Unread),
            (r#"{ "compaction": { "enabled": false } }"#, CompactionOff),
            (
                r#"{ "compaction": { "enabled": false, "nope": 1 } }"#,
                CompactionOff,
            ),
            (r#"{ "compaction": { "enabled": "false" } }"#, CompactionOff),
            (r#"{ "compaction": false }"#, CompactionOff),
        ] {
            let home = tempfile::tempdir().unwrap();
            let user_dir = home.path().join("eidnara");
            let mut consent = CaptureConsent::default();
            let mut look = || {
                consent.says(home.path().to_str(), None);
                consent.summaries()
            };
            assert_eq!(look(), Yes, "no file");
            write_tier(user_dir.clone(), Some(document), 1_000);
            assert_eq!(look(), word, "{document}");
            write_tier(user_dir.clone(), Some(r#"{ "enabled": true }"#), 2_000);
            assert_eq!(look(), Yes, "behind {document}");

            let file = user_dir.join("eidnara.jsonc");
            std::fs::remove_file(&file).unwrap();
            std::os::unix::fs::symlink(user_dir.join("absent"), &file).unwrap();
            assert_eq!(look(), Unread, "a link to nothing");
        }
    }

    /// A look finds the models that the user's file names now, whatever it named when the session was opened. A file that
    /// is wrong over another key still names them. The one that is named to read statements alone may do nothing else.
    #[test]
    fn the_models_of_capture_are_those_the_users_file_names_now() {
        let chain = r#""history_summarizer": { "model": "one/a", "fallback_models": ["two/b"] }"#;
        let reading = |on| {
            format!(
                r#"{{ {chain}, "memory": {{ "statement_reading": {{ "enabled": {on}, "model": "three/c" }} }} }}"#
            )
        };
        let turned = |off| {
            format!(
                r#"{{ "history_summarizer": {{ "model": "one/a", "fallback_models": ["two/b"], "disable": {off} }} }}"#
            )
        };
        for (document, chained, reads) in [
            (None, false, false),
            (Some("{}".to_owned()), false, false),
            (Some(format!("{{ {chain} }}")), true, false),
            (
                Some(format!(r#"{{ {chain}, "compaction": {{ "nope": 1 }} }}"#)),
                true,
                false,
            ),
            (Some(reading(true)), true, true),
            (Some(reading(false)), true, false),
            (Some(turned("false")), true, false),
            (Some(turned("true")), false, false),
            (Some(turned(r#""true""#)), false, false),
        ] {
            let home = tempfile::tempdir().unwrap();
            let user_dir = home.path().join("eidnara");
            let named = |consent: &mut CaptureConsent| match consent
                .says(home.path().to_str(), None)
                .unwrap()
            {
                CaptureSetting::Yes { models, .. } => models,
                setting => panic!("{document:?}: {setting:?}"),
            };
            let mut open = CaptureConsent::default();
            let ahead = r#"{ "history_summarizer": { "model": "gone/z" } }"#;
            write_tier(user_dir.clone(), Some(ahead), 1_000);
            assert!(named(&mut open).permits("gone/z"));

            std::fs::remove_dir_all(&user_dir).unwrap();
            write_tier(user_dir, document.as_deref(), 2_000);
            for consent in [&mut open, &mut CaptureConsent::default()] {
                let now = named(consent);
                let may = |model: &str| (now.permits(model), now.permits_reading(model));
                let models = ["one/a", "two/b", "three/c", "gone/z"].map(may);
                let of_chain = (chained, reads);
                let expected = [of_chain, of_chain, (false, reads), (false, false)];
                assert_eq!(models, expected, "{document:?}: {now:?}");
                assert_eq!(now.readings(), (reads, false), "{document:?}: {now:?}");
                // With no chain named, another credential for any provider holds a session back.
                let mut keys = SessionKeys {
                    harness: "pi".to_owned(),
                    ..SessionKeys::default()
                };
                assert!(!now.hold_back(&keys), "{document:?}: {now:?}");
                let differs = ("openai", CredentialDifference::Differs);
                keys.differences.credentials = [differs].into();
                assert_eq!(now.hold_back(&keys), !chained, "{document:?}: {now:?}");
            }
        }
    }

    /// An `eidnara.json` that says yes stands beside an `eidnara.jsonc` that no look reaches, or that is a link to nothing. The user's no can be in that one, so there is no yes until it is gone.
    #[test]
    fn consent_to_capture_is_a_no_beside_an_eidnara_jsonc_that_cannot_be_read() {
        for target in ["plain/target", "absent"] {
            let home = tempfile::tempdir().unwrap();
            let user_dir = home.path().join("eidnara");
            std::fs::create_dir(&user_dir).unwrap();
            std::fs::write(user_dir.join("eidnara.json"), "{}").unwrap();
            std::fs::write(user_dir.join("plain"), "").unwrap();
            let mut consent = CaptureConsent::default();
            let mut says = || consent.says(home.path().to_str(), None).unwrap();
            assert!(matches!(says(), CaptureSetting::Yes { .. }), "{target}");

            let jsonc = user_dir.join("eidnara.jsonc");
            std::os::unix::fs::symlink(user_dir.join(target), &jsonc).unwrap();
            let word = says();
            assert!(
                word == CaptureSetting::No {
                    in_jsonc: true,
                    unread: true
                },
                "{target}: {word:?}"
            );
            std::fs::remove_file(&jsonc).unwrap();
            assert!(matches!(says(), CaptureSetting::Yes { .. }), "{target}");
        }
    }

    /// The time of a yes is that of the last change of what says it, however much later it is asked: of the file, or of a
    /// link on the way to it, at whichever part of the way it stands, and the later of the two where the file was edited
    /// behind a link. The document that is read stays the same in each case but the two edits and the last. Another
    /// file that comes or goes beside it is no change of it, and neither is a directory that takes the place of another
    /// or a file that is gone: nobody knows when that was.
    #[test]
    fn consent_to_capture_dates_from_the_last_change_on_the_way_to_the_users_file() {
        use std::os::unix::fs::symlink;
        type Change = fn(&Path, &Path);
        let changes: [(&str, bool, Change); 10] = [
            ("edit", true, |at, _| {
                fs::write(at.join("eidnara.jsonc"), "{ }").unwrap()
            }),
            ("edit behind a link", true, |at, _| {
                fs::write(at.join("eidnara.jsonc"), "{ }").unwrap()
            }),
            ("touch", true, |at, _| {
                let file = fs::File::open(at.join("eidnara.jsonc")).unwrap();
                file.set_modified(SystemTime::UNIX_EPOCH).unwrap();
            }),
            ("rename", true, |at, other| {
                fs::rename(other.join("eidnara.jsonc"), at.join("eidnara.jsonc")).unwrap();
            }),
            ("link to the file", true, |at, other| {
                fs::remove_file(at.join("eidnara.jsonc")).unwrap();
                symlink(other.join("eidnara.jsonc"), at.join("eidnara.jsonc")).unwrap();
            }),
            ("link to the directory", true, |at, other| {
                fs::rename(at, at.with_extension("away")).unwrap();
                symlink(other, at).unwrap();
            }),
            ("link above the directory", true, |at, _| {
                let home = at.parent().unwrap();
                fs::rename(home, home.with_extension("away")).unwrap();
                symlink(home.with_extension("away"), home).unwrap();
            }),
            ("another file beside it", false, |at, _| {
                fs::write(at.join("notes.txt"), "").unwrap()
            }),
            ("another directory", false, |at, other| {
                fs::rename(at, at.with_extension("away")).unwrap();
                fs::rename(other, at).unwrap();
            }),
            ("no file", false, |at, _| {
                fs::remove_file(at.join("eidnara.jsonc")).unwrap()
            }),
        ];
        for (name, is_dated, change) in changes {
            let top = tempfile::tempdir().unwrap();
            let home = top.path().join("home");
            let (at, other) = (home.join("eidnara"), home.join("other"));
            for directory in [&at, &other] {
                fs::create_dir_all(directory).unwrap();
                fs::write(directory.join("eidnara.jsonc"), "{}").unwrap();
            }
            if name == "edit behind a link" {
                fs::rename(&at, at.with_extension("kept")).unwrap();
                symlink(at.with_extension("kept"), &at).unwrap();
            }
            let mut consent = CaptureConsent::default();
            let mut changed = || match consent.says(home.to_str(), None).unwrap() {
                CaptureSetting::Yes { changed, .. } => changed.stamped_ms,
                setting => panic!("{name}: {setting:?}"),
            };
            // The kernel stamps from a clock that can stand some milliseconds behind.
            let a_moment = || std::thread::sleep(Duration::from_millis(60));
            a_moment();
            let ahead = crate::now_ms();
            let first = changed();
            assert!(first < ahead, "{name}: {first} {ahead}");
            assert_eq!(changed(), first, "{name}");

            change(&at, &other);
            let behind = crate::now_ms();
            a_moment();
            let second = changed();
            let is_new = (ahead - STAMPED_BEHIND_MS..=behind).contains(&second);
            assert_eq!(is_new, is_dated, "{name}: {ahead} {second} {behind}");
            assert_eq!(changed(), second, "{name}");
        }
    }

    /// A yes or a no can come of a file that is changed while it is read, or of a name that is looked up ahead of a rename. No
    /// such yes is given with the change time of another version: neither where the file is saved in place, also behind a link
    /// that stands at its own name, nor where a link is put on the way to it, nor where `eidnara.json` gets the other name.
    #[test]
    fn no_yes_is_given_where_the_file_changed_during_its_reading() {
        use std::os::unix::fs::symlink;
        type Change = fn(&Path);
        let changes: [(&str, Change); 6] = [
            ("nothing", |_| {}),
            ("a save", |at| {
                fs::write(at.join("eidnara.json"), "{ }").unwrap()
            }),
            ("a save behind the file's own link", |at| {
                fs::write(at.with_extension("kept"), "{ }").unwrap()
            }),
            ("a link", |at| {
                fs::rename(at, at.with_extension("away")).unwrap();
                symlink(at.with_extension("away"), at).unwrap();
            }),
            ("a link above its directory", |at| {
                let home = at.parent().unwrap();
                fs::rename(home, home.with_extension("away")).unwrap();
                symlink(home.with_extension("away"), home).unwrap();
            }),
            ("a rename", |at| {
                fs::rename(at.join("eidnara.json"), at.join("eidnara.jsonc")).unwrap();
            }),
        ];
        for (name, change) in changes {
            let top = tempfile::tempdir().unwrap();
            let home = top.path().join("home");
            let at = home.join("eidnara");
            fs::create_dir_all(&at).unwrap();
            if name == "a save behind the file's own link" {
                fs::write(at.with_extension("kept"), "{}").unwrap();
                symlink(at.with_extension("kept"), at.join("eidnara.json")).unwrap();
            } else {
                fs::write(at.join("eidnara.json"), "{}").unwrap();
            }
            let mut consent = CaptureConsent::default();
            let word = consent.says_once(Some(&at.join("eidnara")), || change(&at));
            assert_eq!(word.is_some(), name == "nothing", "{name}: {word:?}");

            // The next reading finds the file still, and dates the yes by what stands there now.
            let entry = match name {
                "a link" => at.clone(),
                "a link above its directory" => home.clone(),
                "a rename" => at.join("eidnara.jsonc"),
                "a save behind the file's own link" => at.with_extension("kept"),
                _ => at.join("eidnara.json"),
            };
            let ctime = FileStamp::of(&fs::symlink_metadata(entry).unwrap()).ctime;
            let word = consent.says(Some(&home), None);
            let Some(CaptureSetting::Yes { changed, .. }) = word else {
                panic!("{name}: {word:?}");
            };
            assert_eq!(changed, Changed::at(ctime), "{name}");

            let no = r#"{ "enabled": false }"#;
            fs::write(at.join("eidnara.jsonc"), no).unwrap();
            let word = consent.says_once(Some(&at.join("eidnara")), || {
                fs::write(at.join("eidnara.jsonc"), "{}").unwrap();
            });
            assert!(
                matches!(word, Some(CaptureSetting::No { .. })),
                "{name}: {word:?}"
            );

            // A file that is read while it is written gives no object.
            fs::write(at.join("eidnara.jsonc"), "{").unwrap();
            let word = consent.says_once(Some(&at.join("eidnara")), || {
                fs::write(at.join("eidnara.jsonc"), "{}").unwrap();
            });
            assert_eq!(word, None, "{name}");
        }
    }

    /// A look reads a file again that was changed behind its reading, three times at the most. Where each of the three readings
    /// met a change it gives no answer, and not what the last one read. Where the file holds still from the second reading on,
    /// that one answers, by the stamp that stands there.
    #[test]
    fn a_file_that_is_changed_at_each_of_three_readings_gives_no_answer() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("eidnara/eidnara.json");
        fs::create_dir(file.parent().unwrap()).unwrap();
        fs::write(&file, "{}").unwrap();
        let base = file.with_extension("");
        let mut consent = CaptureConsent::default();
        // Each save has a length of its own, so it shows also within one tick of the clock.
        let readings = std::cell::Cell::new(0);
        let saved_behind = |the_first: usize| {
            readings.set(readings.get() + 1);
            if readings.get() <= the_first {
                fs::write(&file, " ".repeat(readings.get()) + "{}").unwrap();
            }
        };
        let word = consent.says_until_still(Some(&base), || saved_behind(usize::MAX));
        assert_eq!((word, readings.get()), (None, 3));

        readings.set(0);
        let word = consent.says_until_still(Some(&base), || saved_behind(1));
        let ctime = FileStamp::of(&fs::metadata(&file).unwrap()).ctime;
        let Some(CaptureSetting::Yes { changed, .. }) = word else {
            panic!("{word:?}");
        };
        assert_eq!((changed, readings.get()), (Changed::at(ctime), 2));
    }

    /// A part of the way that cannot be looked up can be a link of any change time, or one that leads to a no, so no change is
    /// known and the file does not count as missing.
    #[test]
    fn a_part_of_the_way_that_cannot_be_looked_up_gives_no_change() {
        let home = tempfile::tempdir().unwrap();
        let too_long = home.path().join("x".repeat(300)).join("eidnara");
        let stamp = FileStamp::of(&fs::metadata(home.path()).unwrap());
        assert_eq!(last_change(&too_long, Some(&stamp)), None);
        assert!(leads_nowhere(&too_long));
        let absent = home.path().join("absent/eidnara");
        assert!(last_change(&absent, Some(&stamp)).is_some() && !leads_nowhere(&absent));

        // The other name is not read, so a link there that leads in a circle takes no yes away.
        let at = home.path().join("eidnara");
        fs::create_dir(&at).unwrap();
        fs::write(at.join("eidnara.jsonc"), "{}").unwrap();
        std::os::unix::fs::symlink("eidnara.json", at.join("eidnara.json")).unwrap();
        let word = CaptureConsent::default().says(Some(home.path()), None);
        assert!(matches!(word, Some(CaptureSetting::Yes { .. })), "{word:?}");
    }

    /// A file system that keeps whole seconds alone cuts the rest off, so the change can have come up to a second later.
    /// A time past what the clock can tell counts as the latest one and not as an early one.
    #[test]
    fn a_change_is_over_a_moment_behind_its_stamp_and_a_second_behind_one_of_whole_seconds() {
        for (ctime, stamped_ms, over_by_ms) in [
            ((7, 250_900_000), 7_250, 7_270),
            ((7, 0), 7_000, 8_020),
            ((i64::MAX, 0), i64::MAX, i64::MAX),
            ((i64::MAX / 1_000, 999_000_000), i64::MAX, i64::MAX),
        ] {
            let changed = Changed::at(ctime);
            assert_eq!(
                (changed.stamped_ms, changed.over_by_ms),
                (stamped_ms, over_by_ms)
            );
        }
        let (fine, whole) = (Changed::at((7, 500_000_000)), Changed::at((7, 0)));
        let latest = Changed {
            stamped_ms: 7_500,
            over_by_ms: 8_020,
        };
        assert_eq!(fine.max(whole), latest);
    }

    /// With no place for a file there was never another answer than the yes of the defaults.
    #[test]
    fn consent_to_capture_without_a_home_never_changed() {
        let says = CaptureConsent::default().says(None::<&str>, None).unwrap();
        assert!(
            matches!(&says, CaptureSetting::Yes { changed, .. } if *changed == Changed::NEVER),
            "{says:?}"
        );
    }

    /// A project's file that is a link is not followed, so its opt-out is not read either.
    #[test]
    fn a_project_file_that_is_a_link_turns_memory_off() {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let target = home.path().join("shared.jsonc");
        std::fs::write(&target, OFF).unwrap();
        let tier = project.path().join(".eidnara");
        std::fs::create_dir(&tier).unwrap();
        std::os::unix::fs::symlink(&target, tier.join("eidnara.jsonc")).unwrap();

        let (config, _) =
            ConfigCache::default().effective_for_env(home.path().to_str(), None, project.path());

        assert!(!config.memory_enabled);
        assert!(matches!(
            config.admission,
            ConfigAdmission::Unresolved { .. }
        ));
    }
}

#[cfg(test)]
mod memory_reviewer_model_parity {
    use super::*;

    pub(super) const FIXTURE: &str = include_str!(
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
    use super::memory_switch::load_of_route;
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
            let (config, warnings) = load_of_route(home.path(), project.path());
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
    use super::memory_switch::load_of_route;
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
            let (config, warnings) = load_of_route(home.path(), project.path());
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

        // The white space around the slash is no part of the name, and the bound is the name's.
        let fixture: Value = serde_json::from_str(super::memory_reviewer_model_parity::FIXTURE)
            .expect("the fixture");
        let longest = format!("provider/{}", "m".repeat(503));
        let mut rows = fixture["reading"].as_array().expect("rows").clone();
        rows.push(serde_json::json!({ "value": longest.replace('/', " /\t"), "model": longest }));
        for row in rows {
            let (cfg, warnings) =
                read(serde_json::json!({ "enabled": true, "model": row["value"] }));
            assert_eq!(
                cfg.statement_reading.model.as_deref(),
                row["model"].as_str(),
                "{row}"
            );
            assert_eq!(warnings.is_empty(), row["model"].is_string(), "{row}");
        }

        // A model a capture work item cannot name leaves the reading on the
        // model that an extraction issued in its place would name.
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

    /// The user's file alone answers the loads of the user-only keys, also through a cache that read a project's refused
    /// file just before. Rejects a load that names a project, `/` included, and one that goes by the project's tier the
    /// cache still holds. The first load is the control: the root's file, with one at the root of the checkout above it,
    /// moves the answers of a load that reads them.
    #[test]
    fn a_user_only_load_reads_no_projects_file() {
        let (home, above) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let root = above.path().join("root");
        let write = |dir: PathBuf, text: &str| {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("eidnara.jsonc"), text).unwrap();
        };
        let users = r#"{
            "memory": { "pasted_text": { "enabled": true } },
            "verifier": { "enabled": true },
            "memory_reviewer": { "enabled": true, "review": "memory", "model": "one/a" }
        }"#;
        write(home.path().join("eidnara"), users);
        std::fs::create_dir(above.path().join(".git")).unwrap();
        write(above.path().join(".eidnara"), "{");
        write(root.join(".eidnara"), "{");
        let user = || Some(discover_user_tier(home.path().join("eidnara/eidnara")));

        let mut cache = ConfigCache::default();
        let (moved, warnings) = cache.effective_from_sources(user(), &root);
        let of_the_checkout = |line: &String| line.contains("at the root of the checkout");
        assert!(warnings.iter().any(of_the_checkout), "{warnings:?}");
        assert_ne!(moved.admission, ConfigAdmission::Admitted);
        assert_eq!(moved.review_reads(), ReviewReads::Nothing);
        assert!(!moved.memory_enabled && !moved.auto_promote);

        let base = home.path().to_str();
        let alone = cache.user_tier(base, None);
        assert_eq!(alone.admission, ConfigAdmission::Admitted);
        assert!(alone.memory_enabled && alone.auto_promote);
        assert!(cache.pasted_text_enabled(base, None));
        assert_eq!(cache.review_reads(base, None), ReviewReads::Memories);
        assert_eq!(cache.project.path, Path::new(""), "the user's tier");
        assert!(cache.verifier_enabled(base, None));
        assert_eq!(cache.project.path, Path::new(""), "the verifier's key");
        assert!(cache.contradiction_candidates_enabled_from(user()));
        assert_eq!(cache.project.path, Path::new(""), "the sweep's key");
    }

    /// A load of the user's tier alone admits the user's document as a route's load does, so behind an edit that leaves no
    /// object the merge answers by the last whole file. The grant in it counts no more, since nobody can know that it
    /// stands. Rejects a reader that serves the grant of the held document, and a load that skips the admission: it holds
    /// no document and answers such a file by the defaults. The cache that never read the whole file is the control: it
    /// holds no document either.
    #[test]
    fn a_user_only_load_keeps_the_last_whole_file_behind_one_that_is_no_object() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("eidnara/eidnara.jsonc");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let whole = r#"{ "memory": { "enabled": false }, "verifier": { "enabled": true } }"#;
        std::fs::write(&file, whole).unwrap();
        let base = home.path().to_str();

        let mut cache = ConfigCache::default();
        assert!(cache.verifier_enabled(base, None));
        std::fs::write(&file, "{").unwrap();
        assert!(!cache.verifier_enabled(base, None));
        let behind = cache.user_tier(base, None);
        assert_ne!(behind.admission, ConfigAdmission::Admitted);
        assert!(!behind.memory_enabled);
        assert!(behind.verifier_enabled, "the held document's");

        let unread = ConfigCache::default().user_tier(base, None);
        assert!(!unread.verifier_enabled);
    }

    /// A whole file that the load rejects for a key of another block leaves its own grants in the merge where no document
    /// is held, and they count no more there. A route goes by the merge alone for its candidate rows, so that grant is not
    /// in it either. Rejects a reader that asks only whether the file parsed, and a route that takes what the sweep refuses.
    #[test]
    fn a_grant_of_a_rejected_file_counts_for_nothing() {
        let home = tempfile::tempdir().unwrap();
        let base = home.path().join("eidnara/eidnara");
        std::fs::create_dir(base.parent().unwrap()).unwrap();
        let rejected = r#"{
            "compaction": { "nope": 1 },
            "verifier": { "enabled": true },
            "contradiction_candidates": { "enabled": true }
        }"#;
        std::fs::write(base.with_extension("jsonc"), rejected).unwrap();

        let mut cache = ConfigCache::default();
        let merged = cache.user_tier(home.path().to_str(), None);
        assert!(merged.verifier_enabled && !merged.contradiction_candidates_enabled);
        assert!(!cache.verifier_enabled(home.path().to_str(), None));
        let user = Some(discover_user_tier(base));
        assert!(!cache.contradiction_candidates_enabled_from(user));
    }

    /// The same kind of file under a route that binds on it. The review's switch carries the consent to keep source text,
    /// and `source_capture.enabled` is that consent by itself. Rejects a route's merge that takes either from a file
    /// which every load of the user's tier refuses, with nothing held, also where the project's file names the grant, which
    /// no project can give. The whole file is the control, and so is the cache that read it whole before: the earlier
    /// version stands in with its own switches, which rejects a merge that drops the grant wherever the file is rejected.
    #[test]
    fn a_rejected_file_grants_a_route_no_source_capture() {
        const REJECTED: &str = r#""compaction": { "nope": 1 }, "#;
        let mut wrong = Vec::new();
        for (grant, reviews) in [
            (r#""source_capture": { "enabled": true }"#, false),
            (
                r#""memory_reviewer": { "enabled": true, "review": "memory", "model": "one/a" }"#,
                true,
            ),
        ] {
            let home = tempfile::tempdir().unwrap();
            let project = home.path().join("project");
            let own = project.join(".eidnara");
            for made in [&own, &home.path().join("eidnara")] {
                std::fs::create_dir_all(made).unwrap();
            }
            let file = home.path().join("eidnara/eidnara.jsonc");
            let mut held = ConfigCache::default();
            // The key that rejects the user's file, whether the project's file names the grant, whether the cache holds
            // nothing, and whether the route keeps source text.
            for (key, named, fresh, keeps) in [
                ("", false, false, true),
                (REJECTED, false, true, false),
                (REJECTED, false, false, true),
                (REJECTED, true, true, false),
                ("", true, true, false),
            ] {
                let written = format!(
                    "{{ {key}{} }}",
                    if named { "\"enabled\": true" } else { grant }
                );
                std::fs::write(&file, written).unwrap();
                if named {
                    std::fs::write(own.join("eidnara.jsonc"), format!("{{ {grant} }}")).unwrap();
                }
                let mut nothing_held = ConfigCache::default();
                let cache = if fresh { &mut nothing_held } else { &mut held };
                let (route, warnings) =
                    cache.effective_for_env(home.path().to_str(), None, &project);
                let case =
                    format!("{grant}, {key:?}, named: {named}, fresh: {fresh}: {warnings:?}");
                let rejected = key == REJECTED;
                assert_eq!(
                    route.admission != ConfigAdmission::Admitted,
                    rejected,
                    "{case}"
                );
                let answers = (route.source_capture_enabled, route.memory_reviewer.enabled);
                if answers != (keeps, keeps && reviews) {
                    wrong.push(format!("{answers:?}: {case}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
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
        assert!(cache.pasted_text_enabled(home.path().to_str(), None));
        assert!(cache.user.settled);

        let mtime = std::fs::metadata(&user).unwrap().modified().unwrap();
        std::fs::write(&user, off).unwrap();
        filetime::set_file_mtime(&user, filetime::FileTime::from_system_time(mtime)).unwrap();
        assert!(!cache.pasted_text_enabled(home.path().to_str(), None));
    }

    /// A key that Eidnara does not know can be a misspelled no, and a file that does not parse can hold one, whatever was
    /// accepted before it. So no review reads anything until the file is right. A key that the plugins knew once is none,
    /// and a review that is off stays off.
    #[test]
    fn what_a_review_reads_is_open_while_the_file_holds_a_key_that_nobody_knows() {
        let home = tempfile::tempdir().unwrap();
        let user = home.path().join("eidnara").join("eidnara.jsonc");
        std::fs::create_dir_all(user.parent().unwrap()).unwrap();
        let mut cache = ConfigCache::default();
        for (document, reads) in [
            (r#"{ REVIEW } }"#, ReviewReads::Memories),
            // It does not parse. The version before it, which has the review on, stands in for its other settings.
            (r#"{ REVIEW }"#, ReviewReads::Nothing),
            (
                r#"{ "memory": { "auto_captured": false }, REVIEW } }"#,
                ReviewReads::Unanswered,
            ),
            (
                r#"{ "memory.auto_capture": false, REVIEW } }"#,
                ReviewReads::Unanswered,
            ),
            (r#"{ REVIEW, "enable": false } }"#, ReviewReads::Unanswered),
            (
                r#"{ "transform_mode": "rust", REVIEW } }"#,
                ReviewReads::Memories,
            ),
            (r#"{ "nope": 1 }"#, ReviewReads::Nothing),
            (r#"{ REVIEW } }"#, ReviewReads::Memories),
        ] {
            let review =
                r#""memory_reviewer": { "enabled": true, "review": "memory", "model": "one/a""#;
            std::fs::write(&user, document.replace("REVIEW", review)).unwrap();
            let found = cache.review_reads(home.path().to_str(), None);
            assert_eq!(found, reads, "{document}");
        }
    }

    /// The plugins refuse each of these files, and the daemon still reviews sessions by it. `eidnara review status` therefore calls such a switch not certain (`review.test.ts` in `packages/cli/src/commands` reads the same files).
    #[test]
    fn sessions_are_reviewed_by_these_files_that_the_plugins_refuse() {
        let cases: Vec<Value> = serde_json::from_str(include_str!(
            "../../../packages/opencode-plugin/src/config/__fixtures__/refused-files-the-daemon-reviews-by.json"
        ))
        .unwrap();
        assert_eq!(cases.len(), 3);
        for case in cases {
            let home = tempfile::tempdir().unwrap();
            let user = home.path().join("eidnara").join("eidnara.jsonc");
            std::fs::create_dir_all(user.parent().unwrap()).unwrap();
            std::fs::write(&user, case["file"].to_string()).unwrap();
            let reads = ConfigCache::default().review_reads(home.path().to_str(), None);
            assert_eq!(reads, ReviewReads::Sessions, "{}", case["name"]);
        }
    }

    #[test]
    fn what_a_review_reads_goes_by_its_settings_and_follows_the_file() {
        let home = tempfile::tempdir().unwrap();
        let user = home.path().join("eidnara").join("eidnara.jsonc");
        std::fs::create_dir_all(user.parent().unwrap()).unwrap();
        let mut cache = ConfigCache::default();
        let mut reviewed = |reviewer: &str| {
            let document = format!(
                r#"{{ "history_summarizer": {{ "model": "one/a" }}, "memory_reviewer": {reviewer} }}"#
            );
            std::fs::write(&user, document).unwrap();
            cache.review_reads(home.path().to_str(), None)
        };
        for (reviewer, reads) in [
            (r#"{ "enabled": true }"#, ReviewReads::Sessions),
            (
                r#"{ "enabled": true, "review": "memory" }"#,
                ReviewReads::Memories,
            ),
            (
                r#"{ "enabled": true, "apply": "propose" }"#,
                ReviewReads::Memories,
            ),
            (
                r#"{ "enabled": true, "apply": "apply" }"#,
                ReviewReads::Sessions,
            ),
            (r#"{ "enabled": false }"#, ReviewReads::Nothing),
            ("{", ReviewReads::Nothing),
        ] {
            assert_eq!(reviewed(reviewer), reads, "{reviewer}");
        }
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
        assert!(read_tier_cached(&mut tier, &path, FinalLink::Refused, path.display()).is_some());
        if changed.elapsed().unwrap_or_default() < RECENT_CHANGE_MARGIN {
            assert!(!tier.settled);
            tier.value = None;
            assert!(
                read_tier_cached(&mut tier, &path, FinalLink::Refused, path.display()).is_some()
            );
        }
        settle();
        if !tier.settled {
            tier.value = None;
        }
        assert!(read_tier_cached(&mut tier, &path, FinalLink::Refused, path.display()).is_some());
        assert!(tier.settled);
        tier.value = None;
        assert!(read_tier_cached(&mut tier, &path, FinalLink::Refused, path.display()).is_none());
    }

    /// A final link that names itself fails the open, with `NOFOLLOW` or without, and the `stat` of its target with
    /// `ELOOP`, so the tier warns and the last admitted tier stays in effect.
    #[test]
    fn a_tier_behind_a_final_link_to_itself_warns() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("eidnara.jsonc");
        std::os::unix::fs::symlink("eidnara.jsonc", &path).unwrap();
        for link in [FinalLink::Refused, FinalLink::Followed] {
            let mut tier = TierConfig::default();
            assert!(read_tier_cached(&mut tier, &path, link, path.display()).is_none());
            assert!(tier.warning.is_some(), "{link:?}");
        }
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
        let value = read_tier_cached(&mut tier, &path, FinalLink::Refused, path.display());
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
        let missing = read_bounded_config(&path, FinalLink::Refused).unwrap_err();
        std::fs::write(&path, "{}").unwrap();
        assert!(reads_as_missing(&missing, &path));

        let limit = usize::try_from(MAX_CONFIG_TIER_BYTES).unwrap();
        std::fs::write(&path, vec![b' '; limit + 1]).unwrap();
        let oversized = read_bounded_config(&path, FinalLink::Refused).unwrap_err();
        std::fs::remove_file(&path).unwrap();
        assert!(!reads_as_missing(&oversized, &path));
    }
}

/// Loads that interleave. Most tests run a second load whole at a chosen point of a first one, on one thread. The tests of the admission order run it on a thread of its own, in an order that channels fix, and fail where a load does not get there in time.
#[cfg(test)]
mod interleaved_loads {
    use super::*;

    const BROKEN: &str = "{";
    const MEMORY_OFF: &str = r#"{ "memory": { "enabled": false } }"#;
    /// A user document that parses and that the authority check rejects for its unknown key.
    const REJECTED: &str = r#"{ "history_summarizer": { "model": "model-c", "not_a_key": 1 } }"#;

    #[derive(Clone)]
    struct Fixture {
        _dir: Arc<tempfile::TempDir>,
        cache: Arc<Mutex<ConfigCache>>,
        user: PathBuf,
        root: PathBuf,
        other_root: PathBuf,
    }

    fn write_project(root: &Path, text: &str) {
        std::fs::create_dir_all(root.join(".eidnara")).unwrap();
        std::fs::write(root.join(".eidnara/eidnara.jsonc"), text).unwrap();
    }

    fn settle() {
        std::thread::sleep(RECENT_CHANGE_MARGIN + std::time::Duration::from_millis(100));
    }

    /// Writes `text` to the file at `path` as an edit by a person lands: at a later change time than the file it replaces. A file system stamps times from a coarse clock, so the write is made again until the time has moved.
    fn edit(path: &Path, text: &str) {
        use std::os::unix::fs::MetadataExt;
        let changed = || {
            let metadata = std::fs::metadata(path).unwrap();
            (metadata.ctime(), metadata.ctime_nsec())
        };
        let replaced = changed();
        let deadline = std::time::Instant::now() + BESIDE;
        loop {
            std::fs::write(path, text).unwrap();
            if changed() > replaced {
                return;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "the change time of {path:?} does not move past {replaced:?}"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    fn assert_unresolved(config: &DaemonConfig) {
        assert!(matches!(
            config.admission,
            ConfigAdmission::Unresolved { .. }
        ));
    }

    /// Memory is off by an admitted `MEMORY_OFF`. A file that gives no object, with no document to stand in for it, turns promotion off as well.
    #[track_caller]
    fn assert_opt_out_admitted(config: &DaemonConfig) {
        assert!(!config.memory_enabled && config.auto_promote);
    }

    impl Fixture {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            // A load keys a root by its resolved path, and one that is not there yet by its spelling.
            let base = dir.path().canonicalize().unwrap();
            let fixture = Self {
                cache: Arc::default(),
                user: base.join("user.jsonc"),
                root: base.join("a"),
                other_root: base.join("b"),
                _dir: Arc::new(dir),
            };
            fixture.write_user("model-a");
            write_project(&fixture.root, "{}");
            fixture
        }

        fn write_user(&self, model: &str) {
            let text = format!(r#"{{ "history_summarizer": {{ "model": "{model}" }} }}"#);
            std::fs::write(&self.user, text).unwrap();
        }

        fn load(&self, root: &Path) -> Arc<DaemonConfig> {
            self.load_around(root, |_| {}, |_| {})
        }

        /// Loads eight roots below `other_root` that hold `text` each, as many documents as the cache keeps.
        fn fill(&self, text: &str) {
            for index in 0..ADMITTED_PROJECT_CAPACITY {
                let other = self.other_root.join(index.to_string());
                write_project(&other, text);
                self.load(&other);
            }
        }

        /// Whether the cache holds an entry of `root`, with or without a document.
        fn holds(&self, root: &Path) -> bool {
            let cache = self.cache.lock().unwrap();
            cache.admitted_projects.iter().any(|(held, _)| held == root)
        }

        /// The answer that the cache memoized, which a load that hits the memo shares.
        fn memo(&self) -> Arc<DaemonConfig> {
            let cache = self.cache.lock().unwrap();
            Arc::clone(&cache.merged.as_ref().expect("a memo").effective)
        }

        /// The `eidnara.jsonc` of `root`, or of the user as [`Self::read`] finds it.
        fn tier_file(&self, user_tier: bool) -> PathBuf {
            if user_tier {
                self.user.clone()
            } else {
                self.root.join(".eidnara/eidnara.jsonc")
            }
        }

        /// Reads a tier as the daemon does, with discovery in the user's tier as well.
        fn read(&self, project_root: Option<&Path>, held: &Arc<TierConfig>) -> Option<TierRead> {
            if project_root.is_some() {
                return read_tier(project_root, held);
            }
            let user = discover_user_tier(self.user.with_extension(""));
            Some(read_discovered(None, user, held))
        }

        /// Loads `root` through [`Self::read`].
        fn load_discovered(&self) -> Arc<DaemonConfig> {
            let fixture = self.clone();
            let reader =
                move |root: Option<&Path>, held: &Arc<TierConfig>| fixture.read(root, held);
            ConfigCache::effective_for_project(&self.cache, &reader, &self.root)
        }

        fn clear_memo(&self) -> (Arc<TierConfig>, Arc<TierConfig>) {
            let mut cache = self.cache.lock().unwrap();
            cache.merged = None;
            (Arc::clone(&cache.user), Arc::clone(&cache.project))
        }

        fn assert_held(&self, user: &Arc<TierConfig>, project: &Arc<TierConfig>) {
            let cache = self.cache.lock().unwrap();
            for (now, held) in [(&cache.user, user), (&cache.project, project)] {
                assert!(Arc::ptr_eq(now, held), "a settled tier is not read again");
            }
        }

        /// Loads `root`, runs `before` between its user read and its first project read, and `after` between that read and its merge.
        fn load_around(
            &self,
            root: &Path,
            before: impl Fn(&Self) + Send + Sync + 'static,
            after: impl Fn(&Self) + Send + Sync + 'static,
        ) -> Arc<DaemonConfig> {
            let fixture = self.clone();
            let first = std::sync::atomic::AtomicBool::new(true);
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                drop(
                    fixture
                        .cache
                        .try_lock()
                        .expect("a tier is read with no lock"),
                );
                if project_root.is_none() {
                    return Some(read_source(None, SourceIdentity::of(&fixture.user), held));
                }
                if !first.swap(false, std::sync::atomic::Ordering::SeqCst) {
                    return read_tier(project_root, held);
                }
                before(&fixture);
                let read = read_tier(project_root, held);
                after(&fixture);
                read
            };
            ConfigCache::effective_for_project(&self.cache, &reader, root)
        }
    }

    #[test]
    fn two_loads_of_two_roots_leave_both_admitted_documents_in_place() {
        let fixture = Fixture::new();
        write_project(&fixture.root, r#"{ "execute_threshold_percentage": 70 }"#);
        write_project(
            &fixture.other_root,
            r#"{ "execute_threshold_percentage": 80 }"#,
        );

        let first = fixture.load_around(
            &fixture.root,
            |_| {},
            |fixture| {
                let second = fixture.load(&fixture.other_root);
                assert_eq!(second.execute_threshold_percentage, 80.0);
            },
        );
        assert_eq!(first.execute_threshold_percentage, 70.0);

        for (root, admitted) in [(&fixture.root, 70.0), (&fixture.other_root, 80.0)] {
            write_project(root, BROKEN);
            for load in ["first", "second"] {
                let config = fixture.load(root);
                assert_unresolved(&config);
                assert_eq!(
                    config.execute_threshold_percentage, admitted,
                    "{root:?}, the {load} load of the broken file"
                );
            }
        }
    }

    /// The first load read both tiers before the edit that turns memory off, and merges after the second load admitted that edit. When neither file parses any more, the edit still stands.
    #[test]
    fn a_load_that_merges_late_puts_back_no_replaced_document() {
        let fixture = Fixture::new();
        let first = fixture.load_around(
            &fixture.root,
            |_| {},
            |fixture| {
                fixture.write_user("model-b");
                write_project(&fixture.root, MEMORY_OFF);
                let second = fixture.load(&fixture.root);
                assert_eq!(second.model_chain, ["model-b"]);
                assert!(!second.memory_enabled);
            },
        );
        assert_eq!(
            first.model_chain,
            ["model-a"],
            "a load answers what it read"
        );
        assert!(first.memory_enabled);

        std::fs::write(&fixture.user, BROKEN).unwrap();
        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_eq!(config.model_chain, ["model-b"]);
        assert_opt_out_admitted(&config);
    }

    /// The first load reads the user's document, and a second load admits an edit of it before the first admits what it read. When the file parses no more, the edit still stands.
    #[test]
    fn a_user_document_read_ahead_of_a_newer_load_replaces_no_admitted_edit() {
        let fixture = Fixture::new();
        let nested = fixture.clone();
        let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
            drop(
                nested
                    .cache
                    .try_lock()
                    .expect("a tier is read with no lock"),
            );
            if project_root.is_some() {
                return read_tier(project_root, held);
            }
            let read = read_source(None, SourceIdentity::of(&nested.user), held);
            nested.write_user("model-b");
            assert_eq!(nested.load(&nested.root).model_chain, ["model-b"]);
            Some(read)
        };
        let first = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
        assert_eq!(
            first.model_chain,
            ["model-a"],
            "a load answers what it read"
        );

        std::fs::write(&fixture.user, BROKEN).unwrap();
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_eq!(config.model_chain, ["model-b"]);
    }

    /// When a nested load memoizes the merged config from before an edit, the outer load answers from its own read of the edited user or project tier: `MEMORY_OFF` disables memory, and `BROKEN` and `REJECTED` yield an unresolved config. The user's `MEMORY_OFF` is admitted and drops the memo; the other two leave it in place. The cache holds both tiers, so the tier with the edit alone keeps the load from the memo.
    #[test]
    fn a_load_answers_the_edit_it_read_beside_a_memo_from_before_the_edit() {
        let cases = [
            (true, MEMORY_OFF),
            (true, BROKEN),
            (true, REJECTED),
            (false, MEMORY_OFF),
            (false, BROKEN),
        ]
        .map(|case| (Fixture::new(), case));
        settle();
        for (fixture, (user_tier, text)) in cases {
            fixture.load(&fixture.root);
            let nested = fixture.clone();
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                drop(
                    nested
                        .cache
                        .try_lock()
                        .expect("a tier is read with no lock"),
                );
                let identity = match project_root {
                    Some(root) => discover_tier(root.join(".eidnara/eidnara")),
                    None => SourceIdentity::of(&nested.user),
                };
                if project_root.is_none() == user_tier {
                    assert!(nested.load(&nested.root).memory_enabled);
                    assert!(nested.cache.lock().unwrap().merged.is_some());
                    std::fs::write(&identity.path, text).unwrap();
                    return Some(read_source(project_root, identity, &Arc::default()));
                }
                Some(read_source(project_root, identity, held))
            };
            let outer = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
            if text == MEMORY_OFF {
                assert!(!outer.memory_enabled, "user tier: {user_tier}");
            } else {
                assert_unresolved(&outer);
            }
        }
    }

    /// Two documents of one file can share a stamp: two edits in one clock tick, or an edit in place behind the stamp of a load that is reading. The outer load reads the edit under the stamp of the document a nested load memoized, and answers from its own read. A cache that compares stamps, or that trusts a settled tier, answers with the memo.
    #[test]
    fn a_load_answers_the_edit_it_read_beside_a_memo_under_the_same_stamp() {
        let cases = [(true, true), (true, false), (false, true), (false, false)]
            .map(|case| (Fixture::new(), case));
        settle();
        for (fixture, (user_tier, settled)) in cases {
            fixture.load(&fixture.root);
            let nested = fixture.clone();
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                let (identity, mut tier) = match project_root {
                    Some(_) => read_tier(project_root, held).unwrap(),
                    None => read_source(None, SourceIdentity::of(&nested.user), held),
                };
                if project_root.is_none() == user_tier {
                    assert!(nested.load(&nested.root).memory_enabled);
                    assert!(nested.cache.lock().unwrap().merged.is_some());
                    let tier = Arc::make_mut(&mut tier);
                    tier.value = Some(parse_tier(MEMORY_OFF).unwrap().0);
                    tier.settled = settled;
                }
                Some((identity, tier))
            };
            let outer = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
            assert!(
                !outer.memory_enabled,
                "user tier: {user_tier}, settled: {settled}"
            );
        }
    }

    /// Puts a file where `dir` stood, so the status call and the open of a file below it both fail with `ENOTDIR`, also for a privileged user.
    fn fail_lookups_below(dir: &Path) {
        std::fs::rename(dir, dir.with_extension("away")).unwrap();
        std::fs::write(dir, "").unwrap();
    }

    /// The cache holds a missing file for a tier beside the document a load admitted for it. A load whose status call on that tier fails has seen no absence: it warns and keeps the document. A cache that takes the failure for a missing file is handed the held one, and answers without a warning. The project's missing tier is put there by hand, since a load that finds no file beside the load that admits the document reads again.
    #[test]
    fn a_failed_status_call_beside_a_held_missing_file_keeps_the_admitted_document() {
        let fixture = Fixture::new();
        let root = fixture.other_root.clone();
        let (_, missing) = read_tier(Some(&root), &Arc::default()).unwrap();
        assert!(missing.is_absent());
        write_project(&root, r#"{ "execute_threshold_percentage": 70 }"#);
        fixture.load(&root);
        fixture.cache.lock().unwrap().project = missing;
        fail_lookups_below(&root.join(".eidnara"));
        let config = fixture.load(&root);
        assert_unresolved(&config);
        assert_eq!(config.execute_threshold_percentage, 70.0, "project tier");
        assert!(
            config.memory_enabled,
            "the unread file is the held document's own"
        );

        // The user's opt-out is admitted, and its load waits for its project tier.
        let mut fixture = Fixture::new();
        let home = fixture.root.join("home");
        std::fs::create_dir(&home).unwrap();
        fixture.user = home.join("user.jsonc");
        fixture.load(&fixture.root);
        std::fs::write(&fixture.user, MEMORY_OFF).unwrap();
        fixture.load_around(
            &fixture.root,
            move |fixture| {
                fail_lookups_below(&home);
                let config = fixture.load(&fixture.root);
                assert_unresolved(&config);
                assert_opt_out_admitted(&config);
            },
            |_| {},
        );
    }

    /// The first load reads the user's file, and while it waits for its project the file turns memory off and the second load reads it. The first merges last, and the log's line still tells of the edit. A line that follows the order of the merges says that memory is on until the next load.
    #[test]
    fn an_overtaken_load_leaves_the_logs_line_on_the_users_file() {
        let fixture = Fixture::new();
        fixture.load_around(
            &fixture.root,
            |fixture| {
                edit(&fixture.user, MEMORY_OFF);
                fixture.load(&fixture.other_root);
            },
            |_| {},
        );
        let line = &fixture.cache.lock().unwrap().user_line;
        let off = " was read whole and turns memory off";
        assert!(line.ends_with(off), "{line}");
    }

    /// The first load waits for its project tier while the second admits the old document, and then reads the edit. The first load admits the edit, whose file changed later. A cache that held the edit out and left a memo of it would serve it to every later load without admitting it, and a broken file would bring the old document back.
    #[test]
    fn a_document_read_late_by_an_earlier_load_is_admitted_and_stands_behind_a_memo_hit() {
        let fixture = Fixture::new();
        settle();
        let first = fixture.load_around(
            &fixture.root,
            |fixture| {
                assert!(fixture.load(&fixture.root).memory_enabled);
                write_project(&fixture.root, MEMORY_OFF);
                settle();
            },
            |_| {},
        );
        assert!(!first.memory_enabled);
        assert!(fixture.cache.lock().unwrap().merged.is_some());
        assert!(!fixture.load(&fixture.root).memory_enabled);

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_opt_out_admitted(&config);
    }

    /// A tier read within `RECENT_CHANGE_MARGIN` stays ineligible for memoization even if the merge occurs later: two writes in one clock tick can share a stamp. The test captures ctime before the reads and checks its age after both, and again ahead of the merge. An age below the margin, and then one above it, confirms that the read occurred within it and the merge behind it; otherwise the test retries, up to ten attempts.
    #[test]
    fn a_tier_read_within_the_margin_is_not_memoized_by_a_late_merge() {
        use std::os::unix::fs::MetadataExt;
        use std::sync::atomic::{AtomicBool, Ordering};

        let fixture = Fixture::new();
        settle();
        let project_file = fixture.root.join(".eidnara/eidnara.jsonc");
        for fresh in [&fixture.user, &project_file] {
            let read_within_the_margin = (0..10).any(|_| {
                std::fs::write(fresh, MEMORY_OFF).unwrap();
                let changed = std::fs::metadata(fresh).unwrap();
                let changed = SystemTime::UNIX_EPOCH
                    + std::time::Duration::new(
                        changed.ctime().try_into().unwrap(),
                        changed.ctime_nsec().try_into().unwrap(),
                    );
                let within = Arc::new(AtomicBool::new(false));
                let seen = Arc::clone(&within);
                fixture.load_around(
                    &fixture.root,
                    |_| {},
                    move |_| {
                        let fresh = changed
                            .elapsed()
                            .is_ok_and(|age| age < RECENT_CHANGE_MARGIN);
                        settle();
                        let settled = changed
                            .elapsed()
                            .is_ok_and(|age| age > RECENT_CHANGE_MARGIN);
                        seen.store(fresh && settled, Ordering::SeqCst);
                    },
                );
                within.load(Ordering::SeqCst)
            });
            assert!(read_within_the_margin, "{fresh:?}");
            assert!(fixture.cache.lock().unwrap().merged.is_none(), "{fresh:?}");
        }
    }

    /// The memo is keyed by what the load read, so an edit that lands ahead of the merge takes effect at the next load. A status call in the merge would see the edited files and leave the load without a memo.
    #[test]
    fn an_edit_between_the_reads_and_the_merge_takes_effect_at_the_next_load() {
        let fixture = Fixture::new();
        settle();
        fixture.load(&fixture.root);
        let (user, project) = fixture.clear_memo();

        fixture.load_around(
            &fixture.root,
            |_| {},
            |fixture| {
                fixture.write_user("model-b");
                write_project(&fixture.root, MEMORY_OFF);
            },
        );
        fixture.assert_held(&user, &project);
        assert!(fixture.cache.lock().unwrap().merged.is_some());
        let next = fixture.load(&fixture.root);
        assert_eq!(next.model_chain, ["model-b"]);
        assert!(!next.memory_enabled);
    }

    /// Rejects a load of the user's tier alone that takes the memo of a project's load, one that reads a settled file again,
    /// and one that is never memoized.
    #[test]
    fn a_settled_user_only_load_is_read_and_merged_once_and_takes_no_projects_memo() {
        let fixture = Fixture::new();
        write_project(&fixture.root, MEMORY_OFF);
        settle();
        let mut cache = ConfigCache::default();
        let user = || Some(SourceIdentity::of(&fixture.user));
        let (of_root, _) = cache.effective_from_sources(user(), &fixture.root);
        assert!(!of_root.memory_enabled && cache.merged.is_some());
        let held = Arc::clone(&cache.user);

        let alone = cache.effective_of_user(user());
        assert!(alone.memory_enabled);
        assert!(Arc::ptr_eq(&cache.effective_of_user(user()), &alone));
        assert!(Arc::ptr_eq(&cache.user, &held));
        let (of_root, _) = cache.effective_from_sources(user(), &fixture.root);
        assert!(!of_root.memory_enabled);
    }

    #[test]
    fn a_load_without_a_config_home_is_memoized_and_takes_no_held_user_document() {
        let fixture = Fixture::new();
        settle();
        let mut cache = ConfigCache::default();
        cache.effective_from_sources(None, &fixture.root);
        assert!(cache.merged.is_some());

        let user = SourceIdentity::of(&fixture.user);
        let (with_user, _) = cache.effective_from_sources(Some(user), &fixture.root);
        assert_eq!(with_user.model_chain, ["model-a"]);
        let (without_user, _) = cache.effective_from_sources(None, &fixture.root);
        assert!(without_user.model_chain.is_empty());
    }

    /// The user's file stops parsing, or comes to hold a document the authority check rejects, while the first load waits for its project tier. Another root's load then answers the document the first load read.
    #[test]
    fn a_user_document_is_admitted_ahead_of_the_project_read() {
        for (warm, unusable) in [false, true]
            .into_iter()
            .flat_map(|warm| [(warm, BROKEN), (warm, REJECTED)])
        {
            let fixture = Fixture::new();
            if warm {
                fixture.load(&fixture.root);
            }
            fixture.write_user("model-b");
            fixture.load_around(
                &fixture.root,
                move |fixture| {
                    std::fs::write(&fixture.user, unusable).unwrap();
                    let other = fixture.load(&fixture.other_root);
                    assert_unresolved(&other);
                    assert_eq!(other.model_chain, ["model-b"], "{unusable}");
                },
                |_| {},
            );
        }
    }

    /// The older load read 80, the newer one admitted the edit to 70, and eight other roots then evicted that entry. The older load admits nothing, so a broken file leaves the root the default of 65 and every other root its own document. An entry admitted before all of these, and kept by a later load of its broken file, is evicted behind the root's: the number the cache keeps is the highest among the evicted and not the last.
    #[test]
    fn a_late_load_of_an_evicted_root_admits_nothing_and_evicts_no_other_root() {
        let threshold =
            |percent: usize| format!(r#"{{ "execute_threshold_percentage": {percent} }}"#);
        let fixture = Fixture::new();
        let others: Vec<PathBuf> = (0..ADMITTED_PROJECT_CAPACITY)
            .map(|index| fixture.other_root.join(index.to_string()))
            .collect();
        write_project(&fixture.other_root, &threshold(66));
        fixture.load(&fixture.other_root);
        write_project(&fixture.root, &threshold(80));
        let first = fixture.load_around(&fixture.root, |_| {}, {
            let others = others.clone();
            move |fixture| {
                write_project(&fixture.root, &threshold(70));
                fixture.load(&fixture.root);
                write_project(&fixture.other_root, BROKEN);
                assert_eq!(
                    fixture
                        .load(&fixture.other_root)
                        .execute_threshold_percentage,
                    66.0
                );
                for (index, other) in others.iter().enumerate() {
                    write_project(other, &threshold(71 + index));
                    fixture.load(other);
                }
            }
        });
        assert_eq!(first.execute_threshold_percentage, 80.0);

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_eq!(config.execute_threshold_percentage, 65.0);
        for (percent, other) in (71_u8..).zip(&others) {
            write_project(other, BROKEN);
            let config = fixture.load(other);
            assert_eq!(config.execute_threshold_percentage, f64::from(percent));
        }
    }

    #[test]
    fn a_rejected_load_that_merges_first_leaves_the_admission_to_the_older_load() {
        let fixture = Fixture::new();
        write_project(&fixture.root, MEMORY_OFF);
        fixture.load_around(
            &fixture.root,
            |_| {},
            |fixture| {
                std::fs::write(&fixture.user, BROKEN).unwrap();
                write_project(&fixture.root, BROKEN);
                let rejected = fixture.load(&fixture.root);
                assert_unresolved(&rejected);
                assert_eq!(rejected.model_chain, ["model-a"]);
                // The first load has read the opt-out and not admitted it yet, so nothing stands in for the broken file.
                assert!(!rejected.memory_enabled && !rejected.auto_promote);
            },
        );
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_eq!(config.model_chain, ["model-a"]);
        assert_opt_out_admitted(&config);
    }

    /// How long a test waits for a load on another thread. A load that takes longer waits for another load's read, or its thread is stalled; the test fails.
    const BESIDE: std::time::Duration = std::time::Duration::from_secs(30);

    /// Runs a load of `root` on a thread of its own, beside the caller's load, and answers its config.
    fn load_beside(fixture: &Fixture, root: &Path) -> Arc<DaemonConfig> {
        let (finished, wait) = std::sync::mpsc::channel();
        let (fixture, root) = (fixture.clone(), root.to_path_buf());
        std::thread::spawn(move || {
            let user = fixture.user.clone();
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                if project_root.is_none() {
                    return Some(read_source(None, SourceIdentity::of(&user), held));
                }
                read_tier(project_root, held)
            };
            let config = ConfigCache::effective_for_project(&fixture.cache, &reader, &root);
            let _ = finished.send(config);
        });
        wait.recv_timeout(BESIDE)
            .expect("a load finishes beside another load's read")
    }

    /// The first load is inside its read of the project tier when the second, which began later, runs: it reads and admits the old document. The first then reads the edit that turns memory off and answers its caller with it. The file breaks ahead of any further load of the root, and the edit still stands: it is the last document the file held and the last one a load answered with. A cache that orders admissions by the number a load took when it began keeps the second load's document, and memory is back on.
    #[test]
    fn a_document_a_load_answered_with_stands_when_its_file_breaks_ahead_of_the_next_load() {
        let fixture = Fixture::new();
        let first = fixture.load_around(
            &fixture.root,
            |fixture| {
                let second = load_beside(fixture, &fixture.root);
                assert!(second.memory_enabled, "a load answers what it read");
                edit(&fixture.root.join(".eidnara/eidnara.jsonc"), MEMORY_OFF);
            },
            |_| {},
        );
        assert!(!first.memory_enabled, "a load answers what it read");

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert!(
            !config.memory_enabled && config.auto_promote,
            "the broken file recovered to the document the edit replaced"
        );
    }

    /// The same for the user tier: the first load is inside its read of the user file when the second runs, then reads the edit that turns memory off and answers with it, and the user file breaks ahead of any further load.
    #[test]
    fn a_user_document_a_load_answered_with_stands_when_its_file_breaks_ahead_of_the_next_load() {
        let fixture = Fixture::new();
        let nested = fixture.clone();
        let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
            if project_root.is_some() {
                return read_tier(project_root, held);
            }
            let second = load_beside(&nested, &nested.root);
            assert!(second.memory_enabled, "a load answers what it read");
            edit(&nested.user, MEMORY_OFF);
            Some(read_source(None, SourceIdentity::of(&nested.user), held))
        };
        let first = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
        assert!(!first.memory_enabled, "a load answers what it read");

        std::fs::write(&fixture.user, BROKEN).unwrap();
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert!(
            !config.memory_enabled && config.auto_promote,
            "the broken file recovered to the document the edit replaced"
        );
    }

    /// The edit is the file's first writing: the root held no project file. The first load is inside its read of the project tier when the second, which began later, runs: it reads no file and admits no document. The first then reads the new file, which turns memory off, and answers its caller with it. The file breaks ahead of any further load of the root, and the document still stands. The first load cannot order its read against the absence, so it reads again under a later number. A cache that orders by the numbers and has no load read again keeps the absence, and promotion is off as well, since no document stands in.
    #[test]
    fn a_first_document_a_load_answered_with_stands_when_its_file_breaks_ahead_of_the_next_load() {
        let fixture = Fixture::new();
        let root = fixture.other_root.clone();
        let first = fixture.load_around(
            &root,
            |fixture| {
                let second = load_beside(fixture, &fixture.other_root);
                assert!(second.memory_enabled, "a load answers what it read");
                write_project(&fixture.other_root, MEMORY_OFF);
            },
            |_| {},
        );
        assert!(!first.memory_enabled, "a load answers what it read");

        write_project(&root, BROKEN);
        let config = fixture.load(&root);
        assert_unresolved(&config);
        assert!(
            !config.memory_enabled && config.auto_promote,
            "the broken file recovered to no document, the state the new file replaced"
        );
    }

    /// Two loads of one root on two threads, in an order that channels fix. The first begins; the second begins, reads the project file and waits; the edit lands; the first reads the edit and merges; `between` runs; the second merges last. The second began later and read earlier, so its document is the one the edit replaced. Each wait is bounded, so a cache that keeps one load behind the other fails the test. Answers the two loads' configs.
    fn second_reads_ahead_of_the_edit_and_merges_last(
        fixture: &Fixture,
        edited: String,
        between: impl FnOnce(),
    ) -> (Arc<DaemonConfig>, Arc<DaemonConfig>) {
        use std::sync::mpsc::channel;

        let (first_began, second_may_begin) = channel::<()>();
        let (second_read, first_may_read) = channel::<()>();
        let (first_merged, second_may_merge) = channel::<()>();
        let first_may_read = Mutex::new(first_may_read);
        let second_may_merge = Mutex::new(second_may_merge);

        let second = std::thread::spawn({
            let fixture = fixture.clone();
            move || {
                second_may_begin.recv().unwrap();
                let user = fixture.user.clone();
                let first = std::sync::atomic::AtomicBool::new(true);
                let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                    if project_root.is_none() {
                        return Some(read_source(None, SourceIdentity::of(&user), held));
                    }
                    let read = read_tier(project_root, held);
                    if first.swap(false, std::sync::atomic::Ordering::SeqCst) {
                        second_read.send(()).unwrap();
                        let release = second_may_merge.lock().unwrap().recv_timeout(BESIDE);
                        release.expect("the first load merges beside the second's held read");
                    }
                    read
                };
                ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root)
            }
        });
        let reader = {
            let fixture = fixture.clone();
            move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                if project_root.is_none() {
                    first_began.send(()).unwrap();
                    return Some(read_source(None, SourceIdentity::of(&fixture.user), held));
                }
                let ahead = first_may_read.lock().unwrap().recv_timeout(BESIDE);
                ahead.expect("the second load reads ahead of the edit");
                edit(&fixture.root.join(".eidnara/eidnara.jsonc"), &edited);
                read_tier(project_root, held)
            }
        };
        let first = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
        between();
        first_merged.send(()).unwrap();
        (first, second.join().unwrap())
    }

    /// The second load began later and read the project file ahead of the edit that turns memory off; the first read the edit, merged and admitted it; the second merges last. When the file then breaks, the edit still stands. A cache that orders admissions by the number a load took when it began puts the second load's document back.
    #[test]
    fn a_load_that_began_later_and_read_earlier_puts_back_no_replaced_document() {
        let fixture = Fixture::new();
        let (first, second) =
            second_reads_ahead_of_the_edit_and_merges_last(&fixture, MEMORY_OFF.to_owned(), || {});
        assert!(!first.memory_enabled, "the first load read the edit");
        assert!(second.memory_enabled, "a load answers what it read");

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert!(
            !config.memory_enabled && config.auto_promote,
            "the broken file recovered to the document the edit replaced"
        );
    }

    /// The same order with an eviction in it: the second load read 80 ahead of the edit to 70, the first admitted the edit, and eight other roots then evicted that entry ahead of the second load's merge. The root has no entry for the second load's number to be weighed against, and the highest evicted number is the first load's, so a cache that fences a root without an entry by that number admits the 80 the edit replaced and evicts another root's document for it. A broken file never recovers to 80: it leaves the root its default of 65 and every other root its own document.
    #[test]
    fn a_load_that_read_earlier_puts_back_no_replaced_document_behind_its_roots_eviction() {
        let threshold =
            |percent: usize| format!(r#"{{ "execute_threshold_percentage": {percent} }}"#);
        let fixture = Fixture::new();
        write_project(&fixture.root, &threshold(80));
        let others: Vec<PathBuf> = (0..ADMITTED_PROJECT_CAPACITY)
            .map(|index| fixture.other_root.join(index.to_string()))
            .collect();
        let evict = || {
            for (index, other) in others.iter().enumerate() {
                write_project(other, &threshold(71 + index));
                load_beside(&fixture, other);
            }
        };
        let (first, second) =
            second_reads_ahead_of_the_edit_and_merges_last(&fixture, threshold(70), evict);
        assert_eq!(first.execute_threshold_percentage, 70.0);
        assert_eq!(
            second.execute_threshold_percentage, 80.0,
            "a load answers what it read"
        );

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_eq!(
            config.execute_threshold_percentage, 65.0,
            "the broken file recovered to the document the edit replaced"
        );
        for (index, other) in others.iter().enumerate() {
            write_project(other, BROKEN);
            let config = fixture.load(other);
            assert_eq!(
                config.execute_threshold_percentage,
                (71 + index) as f64,
                "{other:?} lost its document to the one the edit replaced"
            );
        }
    }

    /// The same order, where the edited file is removed behind the eviction, and a load admits its absence ahead of the second load's merge. The root then has an entry, which holds no document, and the second load reads again. A cache that fences only a root without an entry, and has no load read again, puts the 80 back over the absence. A file that breaks then finds it standing for its last whole version, and memory is on. Another root's absence is the one that gives way for this one.
    #[test]
    fn a_load_that_read_earlier_puts_back_no_replaced_document_over_an_absence_behind_the_eviction()
    {
        let threshold =
            |percent: usize| format!(r#"{{ "execute_threshold_percentage": {percent} }}"#);
        let fixture = Fixture::new();
        write_project(&fixture.root, &threshold(80));
        let evict_and_remove = || {
            let others = (0..ADMITTED_PROJECT_CAPACITY)
                .map(|index| fixture.other_root.join(index.to_string()))
                .collect::<Vec<_>>();
            for (index, other) in others.iter().enumerate() {
                write_project(other, &threshold(71 + index));
                load_beside(&fixture, other);
            }
            for root in [&others[0], &fixture.root] {
                std::fs::remove_file(root.join(".eidnara/eidnara.jsonc")).unwrap();
                let config = load_beside(&fixture, root);
                assert_eq!(config.execute_threshold_percentage, 65.0, "{root:?}");
            }
        };
        let (_, second) = second_reads_ahead_of_the_edit_and_merges_last(
            &fixture,
            threshold(70),
            evict_and_remove,
        );
        assert_eq!(
            second.execute_threshold_percentage, 65.0,
            "a load answers its second read"
        );

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_eq!(config.execute_threshold_percentage, 65.0);
        assert!(
            !config.memory_enabled,
            "no whole version of the file is held"
        );
    }

    /// Eight roots that hold no project file, as each unmapped workspace a gateway binds is one, are loaded behind a root whose file turns memory off. None of the eight has a document to keep. When the first root's file then breaks, its document still stands. A cache that keeps an entry for a root with no document, and counts it against the eight, has evicted the one document it held, and memory is back on.
    #[test]
    fn roots_with_no_document_evict_no_admitted_document() {
        let fixture = Fixture::new();
        write_project(&fixture.root, MEMORY_OFF);
        assert!(!fixture.load(&fixture.root).memory_enabled);
        for index in 0..ADMITTED_PROJECT_CAPACITY {
            let unmapped = fixture.other_root.join(index.to_string());
            assert!(fixture.load(&unmapped).memory_enabled);
        }

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert!(
            !config.memory_enabled && config.auto_promote,
            "eight roots with no document evicted the root's admitted one"
        );
    }

    /// The edit renames a file that is older than the one it replaces, such as a restored backup. A rename moves the change time and leaves the modification time, so a cache that orders by the modification time keeps the document the rename replaced.
    #[test]
    fn a_renamed_older_file_a_load_answered_with_stands_when_its_file_breaks() {
        let fixture = Fixture::new();
        let project_file = fixture.root.join(".eidnara/eidnara.jsonc");
        let older = fixture.root.join("older.jsonc");
        std::fs::write(&older, MEMORY_OFF).unwrap();
        settle();
        std::fs::write(&project_file, "{}").unwrap();
        let first = fixture.load_around(
            &fixture.root,
            {
                let project_file = project_file.clone();
                move |fixture| {
                    assert!(fixture.load(&fixture.root).memory_enabled);
                    settle();
                    std::fs::rename(&older, &project_file).unwrap();
                }
            },
            |_| {},
        );
        assert!(!first.memory_enabled, "a load answers what it read");

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_opt_out_admitted(&config);
    }

    /// The first load opens the file, and a save then renames the edit that turns memory off over it. The rename and a later attribute change of a backup link move the replaced file's change time past the edit's, ahead of the first load's look at the file it opened. A second load admits the edit, and the first merges last. When the file breaks, the edit still stands. The backup link stands in for the descriptor: it names the replaced file, with the change time a descriptor would show.
    #[test]
    fn a_replaced_file_whose_change_time_moves_behind_its_open_puts_back_no_document() {
        use std::os::unix::fs::PermissionsExt;
        let changed = |path: &Path| FileStamp::of(&std::fs::metadata(path).unwrap()).ctime;
        for user_tier in [false, true] {
            let fixture = Fixture::new();
            let file = if user_tier {
                fixture.user.clone()
            } else {
                fixture.root.join(".eidnara/eidnara.jsonc")
            };
            std::fs::write(&file, "{}").unwrap();
            let backup = fixture.root.join("backup.jsonc");
            std::fs::hard_link(&file, &backup).unwrap();
            let (nested, replaced) = (fixture.clone(), file.clone());
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                if project_root.is_none() != user_tier {
                    return match project_root {
                        Some(_) => read_tier(project_root, held),
                        None => Some(read_source(None, SourceIdentity::of(&nested.user), held)),
                    };
                }
                let shown = SourceIdentity::of(&backup);
                let edit = replaced.with_extension("new");
                std::fs::write(&edit, MEMORY_OFF).unwrap();
                std::fs::rename(&edit, &replaced).unwrap();
                assert!(!nested.load(&nested.root).memory_enabled);
                while changed(&backup) <= changed(&replaced) {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                    let mode = std::fs::Permissions::from_mode(0o600);
                    std::fs::set_permissions(&backup, mode).unwrap();
                }
                let (identity, mut tier) = read_source(project_root, shown, held);
                Arc::make_mut(&mut tier).path.clone_from(&replaced);
                Some((identity, tier))
            };
            let first = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
            assert!(first.memory_enabled, "a load answers what it read");

            std::fs::write(&file, BROKEN).unwrap();
            let config = fixture.load(&fixture.root);
            assert_unresolved(&config);
            assert!(
                !config.memory_enabled && config.auto_promote,
                "user tier: {user_tier}"
            );
        }
    }

    /// Two loads of the user's file are in flight. The one that began last reads the file ahead of the edit that turns memory off and is admitted last, so the edit is the document it must not replace, nor the log's line on it, also where it read a version cut short. A cache that takes a higher load number for a later read puts the replaced document back.
    #[test]
    fn a_user_load_that_began_later_and_read_earlier_puts_back_no_replaced_document() {
        let fixture = Fixture::new();
        let read = || read_source(None, SourceIdentity::of(&fixture.user), &Arc::default());
        let mut cache = fixture.cache.lock().unwrap();
        let (first, ..) = cache.begin_load();
        let (second, ..) = cache.begin_load();
        let replaced = read();
        std::fs::write(&fixture.user, BROKEN).unwrap();
        let cut = read();
        edit(&fixture.user, MEMORY_OFF);
        cache.admit_user(first, Some(&read()));
        for ahead_of_the_edit in [replaced, cut] {
            cache.admit_user(second, Some(&ahead_of_the_edit));
            let off = " was read whole and turns memory off";
            assert!(cache.user_line.ends_with(off), "{}", cache.user_line);
        }
        drop(cache);

        std::fs::write(&fixture.user, BROKEN).unwrap();
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_opt_out_admitted(&config);
    }

    /// Nine other roots are admitted beside the root's first load, and one of them is evicted, so that load admits nothing. It merges last. A memo of it would serve its document to the root's next load, and no load would admit it.
    #[test]
    fn a_first_load_that_an_eviction_kept_from_admitting_leaves_the_admission_to_the_next_load() {
        let fixture = Fixture::new();
        write_project(&fixture.root, MEMORY_OFF);
        settle();
        fixture.load_around(
            &fixture.root,
            |_| {},
            |fixture| {
                for index in 0..=ADMITTED_PROJECT_CAPACITY {
                    let other = fixture.other_root.join(index.to_string());
                    write_project(&other, "{}");
                    fixture.load(&other);
                }
            },
        );
        {
            let cache = fixture.cache.lock().unwrap();
            let mut admitted = cache.admitted_projects.iter();
            assert!(admitted.all(|(root, _)| *root != fixture.root));
            assert!(cache.merged.is_none());
        }
        assert!(!fixture.load(&fixture.root).memory_enabled);

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_opt_out_admitted(&config);
    }

    /// Eight other roots hold a document each, so the root's absence is not held for long. A load reads the root's first file, which is removed, and a load beside it finds none. The absence gives way at once, and the memo serves it to the load beside; or it is held from before, is seen once more by the load beside, and gives way to an eighth document. The first load finds no entry of its root, and reads again. A cache that orders it by an entry alone admits the removed document, and evicts another root's document for it.
    #[test]
    fn a_document_removed_beside_loads_in_flight_does_not_come_back_once_the_absence_gave_way() {
        for held in [false, true] {
            let fixture = Fixture::new();
            let root = fixture.other_root.join("root");
            let threshold =
                |percent: usize| format!(r#"{{ "execute_threshold_percentage": {percent} }}"#);
            let others: Vec<PathBuf> = (0..ADMITTED_PROJECT_CAPACITY)
                .map(|index| fixture.other_root.join(index.to_string()))
                .collect();
            for (index, other) in others.iter().enumerate() {
                write_project(other, &threshold(71 + index));
            }
            settle();
            let (last, ahead) = others.split_last().unwrap();
            for other in ahead {
                fixture.load(other);
            }
            if !held {
                fixture.load(last);
            }
            fixture.load(&root);
            assert_eq!(fixture.holds(&root), held);
            let (written, last) = (root.clone(), last.clone());
            let gone = root.clone();
            let answer = fixture.load_around(
                &root,
                move |_| write_project(&written, &threshold(80)),
                move |fixture| {
                    std::fs::remove_file(gone.join(".eidnara/eidnara.jsonc")).unwrap();
                    let memo = fixture.memo();
                    let beside = load_beside(fixture, &gone);
                    assert!(Arc::ptr_eq(&memo, &beside), "the memo serves the load");
                    assert_eq!(beside.execute_threshold_percentage, 65.0);
                    if held {
                        fixture.load(&last);
                    }
                    assert!(!fixture.holds(&gone));
                },
            );
            assert_eq!(answer.execute_threshold_percentage, 65.0, "held: {held}");

            write_project(&root, BROKEN);
            let config = fixture.load(&root);
            assert_unresolved(&config);
            assert_eq!(config.execute_threshold_percentage, 65.0, "held: {held}");
            for (percent, other) in (71_u8..).zip(&others) {
                write_project(other, BROKEN);
                let config = fixture.load(other);
                assert_eq!(config.execute_threshold_percentage, f64::from(percent));
            }
        }
    }

    /// Three reads of one file under one stamp, as edits in one clock tick can leave them. The first is admitted. A second load reads an edit that turns memory off and waits; a third reads the file with `third_reads` in it, or as it stands, and merges first; the second merges last. The file then breaks ahead of the next load. Gives the first load's answer, the third's, the second's, and the next one's.
    fn three_reads_under_one_stamp(
        fixture: &Fixture,
        user_tier: bool,
        third_reads: Option<&'static str>,
    ) -> [Arc<DaemonConfig>; 4] {
        let first = fixture.load_discovered();
        let edited = move |fixture: &Fixture, text: Option<&'static str>| {
            let fixture = fixture.clone();
            move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                let (identity, mut tier) = fixture.read(project_root, held).unwrap();
                if let Some(text) = text.filter(|_| project_root.is_none() == user_tier) {
                    let tier = Arc::make_mut(&mut tier);
                    tier.value = Some(parse_tier(text).unwrap().0);
                    tier.settled = false;
                }
                Some((identity, tier))
            }
        };
        let second = edited(fixture, Some(MEMORY_OFF));
        let third = edited(fixture, third_reads);
        let answered = Arc::new(Mutex::new(None));
        let (nested, answer) = (fixture.clone(), Arc::clone(&answered));
        let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
            let read = second(project_root, held);
            if project_root.is_none() == user_tier {
                let third = ConfigCache::effective_for_project(&nested.cache, &third, &nested.root);
                *answer.lock().unwrap() = Some(third);
            }
            read
        };
        let last = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
        std::fs::write(fixture.tier_file(user_tier), BROKEN).unwrap();
        let third = answered.lock().unwrap().take().expect("the third load");
        [first, third, last, fixture.load_discovered()]
    }

    /// Three documents of one file carry one stamp, as edits in one clock tick can. The first is admitted. A second load reads an edit that turns memory off and waits; a third reads one that the authority check rejects, and merges first; the second merges last. The file then breaks and recovers to the second document. A cache that takes the rejected one for the admitted document by its stamp gives that document the third load's number, and the second load's edit loses the tie.
    #[test]
    fn a_rejected_edit_under_the_admitted_stamp_keeps_no_valid_edit_from_being_admitted() {
        let cases = [true, false].map(|user_tier| (Fixture::new(), user_tier));
        settle();
        for (fixture, user_tier) in cases {
            let [_, third, last, next] =
                three_reads_under_one_stamp(&fixture, user_tier, Some(REJECTED));
            assert_unresolved(&third);
            assert_opt_out_admitted(&last);
            assert_unresolved(&next);
            assert_opt_out_admitted(&next);
        }
    }

    /// The third load reads the admitted document once more, which shows it in force behind the second load's edit. That edit then loses the tie of the stamps, and the file recovers to the admitted document when it breaks. The memo serves the third load, so nothing but the renewal gives the admission that load's number. A cache whose renewal leaves the admission the number of the load that read it first admits the edit. The user's tier admits its document anew with every load that reads it, so only the project's tier tells the two caches apart.
    #[test]
    fn a_document_read_again_under_its_stamp_keeps_an_earlier_loads_edit_from_being_admitted() {
        let fixture = Fixture::new();
        settle();
        let [first, third, last, next] = three_reads_under_one_stamp(&fixture, false, None);
        assert!(
            Arc::ptr_eq(&first, &third),
            "the memo serves the third load"
        );
        assert!(!last.memory_enabled, "a load answers what it read");
        assert_unresolved(&next);
        assert!(next.memory_enabled && next.auto_promote);
    }

    /// The cache has room, so the absence of a root is held and orders the loads of that root by its own entry. Two roots without a file are loaded for the first time beside another root's first load, one behind each read it makes. That load reads once and its document is admitted, so the file recovers to it when it breaks ahead of any further load. A cache that counts a held absence for every root sends the load back, and then admits nothing.
    #[test]
    fn first_loads_of_roots_without_a_file_cost_another_root_no_admission_while_the_cache_has_room()
    {
        let fixture = Fixture::new();
        write_project(&fixture.root, MEMORY_OFF);
        let nested = fixture.clone();
        let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counted = Arc::clone(&reads);
        let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
            let read = nested.read(project_root, held);
            if project_root.is_some() {
                let index = counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                nested.load(&nested.other_root.join(index.to_string()));
            }
            read
        };
        let config = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
        assert_opt_out_admitted(&config);
        assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 1);

        write_project(&fixture.root, BROKEN);
        assert_opt_out_admitted(&fixture.load(&fixture.root));
    }

    /// Eight other roots hold a document each, and the memo holds the absence of a further root, which has no entry. The first load of that root begins and waits; the second begins and reads a file that stands for an instant; the memo then serves the absence to the first, and the second merges last. It reads again, and the removed document does not come back. A cache that counts the absence at the first load's own number, below the second's, admits it. Or seven hold a document, and the root's absence is held until the first load has found it once more: an eighth document then evicts it, and a cache that leaves the number of the load that read it, and not the highest begun when it was last seen, admits the removed document as well.
    #[test]
    fn an_absence_that_an_earlier_load_finds_last_orders_a_later_loads_read() {
        use std::sync::mpsc::channel;
        for held in [false, true] {
            let fixture = Fixture::new();
            let root = fixture.other_root.join("root");
            let last = fixture.other_root.join("last");
            // Eight documents, or seven, which leave the root's absence an entry.
            for index in 0..ADMITTED_PROJECT_CAPACITY - usize::from(held) {
                let other = fixture.other_root.join(index.to_string());
                write_project(&other, "{}");
                fixture.load(&other);
            }
            settle();
            fixture.load(&root);
            fixture.load(&root);
            assert_eq!(fixture.holds(&root), held);
            let memo = fixture.memo();

            let (began, first_began) = channel();
            let (release, first_may_read) = channel::<()>();
            let first_may_read = Mutex::new(first_may_read);
            let first = std::thread::spawn({
                let (fixture, root) = (fixture.clone(), root.clone());
                move || {
                    let wait = move |_: &Fixture| {
                        began.send(()).unwrap();
                        let released = first_may_read.lock().unwrap().recv_timeout(BESIDE);
                        released.expect("the second load reads beside the first");
                    };
                    fixture.load_around(&root, wait, |_| {})
                }
            });
            first_began.recv_timeout(BESIDE).unwrap();
            let (first, written, gone) = (Mutex::new(Some(first)), root.clone(), root.clone());
            let second = fixture.load_around(
                &root,
                move |_| write_project(&written, r#"{ "execute_threshold_percentage": 80 }"#),
                move |fixture| {
                    std::fs::remove_file(gone.join(".eidnara/eidnara.jsonc")).unwrap();
                    release.send(()).unwrap();
                    let first = first.lock().unwrap().take().unwrap().join().unwrap();
                    assert!(Arc::ptr_eq(&memo, &first), "the memo serves the first load");
                    if held {
                        write_project(&last, "{}");
                        fixture.load(&last);
                    }
                    assert!(!fixture.holds(&gone));
                },
            );
            assert_eq!(second.execute_threshold_percentage, 65.0, "held: {held}");

            write_project(&root, BROKEN);
            let config = fixture.load(&root);
            assert_unresolved(&config);
            assert_eq!(config.execute_threshold_percentage, 65.0, "held: {held}");
        }
    }

    /// Seven roots hold a document and an eighth an absence. A load of a further root reads its first file, which is then removed, and the number that orders it is the highest begun, as a load leaves it that was behind an absence twice; the test sets it by hand. An eighth document then evicts the held absence, which was admitted ahead of that number. The load is still behind the number, so it reads again and answers the absence. A cache that sets the number to the evicted absence's own, below the one that stands, admits the removed document.
    #[test]
    fn an_evicted_absence_lowers_no_number_that_stands() {
        let fixture = Fixture::new();
        for index in 0..ADMITTED_PROJECT_CAPACITY - 1 {
            let other = fixture.other_root.join(index.to_string());
            write_project(&other, "{}");
            fixture.load(&other);
        }
        let held = fixture.other_root.join("held");
        fixture.load(&held);
        assert!(fixture.holds(&held));
        write_project(&fixture.root, r#"{ "execute_threshold_percentage": 80 }"#);
        let answer = fixture.load_around(
            &fixture.root,
            |_| {},
            move |fixture| {
                std::fs::remove_file(fixture.root.join(".eidnara/eidnara.jsonc")).unwrap();
                let mut cache = fixture.cache.lock().unwrap();
                cache.unheld_absence = cache.loads;
                drop(cache);
                let last = fixture.other_root.join("last");
                write_project(&last, "{}");
                fixture.load(&last);
                assert!(!fixture.holds(&held));
            },
        );
        assert_eq!(answer.execute_threshold_percentage, 65.0);

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_eq!(config.execute_threshold_percentage, 65.0);
    }

    /// Eight roots hold a document each, so a root without a file holds no entry, and each load of it moves the number that orders the first load of a ninth root. One falls beside every read of that load, whose file stands still. The load reads twice and answers its document, and the next load admits it. A cache that sends the load back for each of them never answers; the test stops after five. A load that finds no file is sent back by none of them: a cache that orders an absence as it does a document has every such load look twice.
    #[test]
    fn loads_of_other_roots_without_a_file_send_a_load_back_once() {
        let fixture = Fixture::new();
        fixture.fill("{}");
        write_project(&fixture.root, r#"{ "execute_threshold_percentage": 80 }"#);
        let nested = fixture.clone();
        let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counted = Arc::clone(&reads);
        let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
            if project_root.is_none() {
                return Some(read_source(None, SourceIdentity::of(&nested.user), held));
            }
            let read = read_tier(project_root, held);
            if counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst) < 5 {
                nested.load(&nested.other_root.join("unmapped"));
            }
            read
        };
        let config = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
        assert_eq!(config.execute_threshold_percentage, 80.0);
        assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 2);
        let admitted = fixture.holds(&fixture.root);
        assert!(!admitted, "it may have read ahead of an absence");
        fixture.load(&fixture.root);
        assert!(fixture.holds(&fixture.root));

        // A load that finds no file has read nothing that an absence could replace, so it looks once.
        let (nested, reads) = (
            fixture.clone(),
            Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        );
        let counted = Arc::clone(&reads);
        let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
            let read = nested.read(project_root, held);
            if project_root.is_some() {
                counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                nested.load(&nested.other_root.join("unmapped"));
            }
            read
        };
        let without_a_file = fixture.other_root.join("without a file");
        ConfigCache::effective_for_project(&fixture.cache, &reader, &without_a_file);
        let reads = reads.load(std::sync::atomic::Ordering::SeqCst);
        assert_eq!(reads, 1, "a load that finds no file looks once");
    }

    /// The first load of a root is behind an absence of another root twice, so it answers its second read, an edit that turns memory off, and admits nothing. A third load of the root read its file ahead of that edit and merges last. It reads again and admits the edit, to which the file recovers when it breaks. A cache that keeps no trace of the first load admits the replaced document, and one that keeps the trace as an eviction's admits neither.
    #[test]
    fn a_load_that_admits_nothing_lets_no_replaced_document_be_admitted_behind_it() {
        let fixture = Fixture::new();
        fixture.fill("{}");
        let third = Arc::new(Mutex::new(None));
        let (release, may_merge) = std::sync::mpsc::channel::<()>();
        let may_merge = Mutex::new(Some(may_merge));
        let (nested, handle) = (fixture.clone(), Arc::clone(&third));
        let reads = std::sync::atomic::AtomicUsize::new(0);
        let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
            if project_root.is_none() {
                return Some(read_source(None, SourceIdentity::of(&nested.user), held));
            }
            nested.load(&nested.other_root.join("unmapped"));
            if reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 1 {
                let (read, was_read) = std::sync::mpsc::channel();
                let may_merge = Mutex::new(may_merge.lock().unwrap().take().unwrap());
                let fixture = nested.clone();
                *handle.lock().unwrap() = Some(std::thread::spawn(move || {
                    let root = fixture.root.clone();
                    let hold = move |_: &Fixture| {
                        read.send(()).unwrap();
                        let release = may_merge.lock().unwrap().recv_timeout(BESIDE);
                        release.expect("the first load merges beside the third's held read");
                    };
                    fixture.load_around(&root, |_| {}, hold)
                }));
                was_read.recv_timeout(BESIDE).unwrap();
                edit(&nested.root.join(".eidnara/eidnara.jsonc"), MEMORY_OFF);
            }
            read_tier(project_root, held)
        };
        let first = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
        assert!(!first.memory_enabled, "the first load read the edit");
        assert!(!fixture.holds(&fixture.root));
        release.send(()).unwrap();
        let third = third.lock().unwrap().take().unwrap().join().unwrap();
        assert_opt_out_admitted(&third);

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_opt_out_admitted(&config);
    }

    /// The root holds no entry, since eight others hold a document each. A load reads its file half written or with no object in it, a root without a file is loaded beside it, and the save then moves the file aside. Such a file replaces no admission, so the load is not sent back, and memory is off for it. A reread finds no file, and memory is on.
    #[test]
    fn a_broken_file_of_a_root_that_holds_no_entry_is_not_read_again() {
        for text in [BROKEN, "[]", "null"] {
            let fixture = Fixture::new();
            fixture.fill("{}");
            write_project(&fixture.root, text);
            let config = fixture.load_around(
                &fixture.root,
                |_| {},
                |fixture| {
                    fixture.load(&fixture.other_root);
                    std::fs::remove_file(fixture.root.join(".eidnara/eidnara.jsonc")).unwrap();
                },
            );
            assert_unresolved(&config);
            assert!(!config.memory_enabled && !config.auto_promote, "{text}");
        }
    }

    /// The same where the tier's absence is held, and a load beside the first sees it once more behind the save. The user's tier takes the rule as a project's does.
    #[test]
    fn a_broken_file_beside_a_held_absence_is_not_read_again() {
        for (user_tier, text) in [true, false]
            .into_iter()
            .flat_map(|user_tier| [BROKEN, "[]", "null"].map(|text| (user_tier, text)))
        {
            let row = format!("user tier: {user_tier}, {text}");
            let fixture = Fixture::new();
            let file = fixture.tier_file(user_tier);
            std::fs::remove_file(&file).unwrap();
            assert!(fixture.load_discovered().memory_enabled, "{row}");
            std::fs::write(&file, text).unwrap();
            let nested = fixture.clone();
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                let read = nested.read(project_root, held);
                if project_root.is_none() == user_tier && file.exists() {
                    std::fs::remove_file(&file).unwrap();
                    assert!(nested.load_discovered().memory_enabled);
                }
                read
            };
            let config = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
            assert_unresolved(&config);
            assert!(!config.memory_enabled && !config.auto_promote, "{row}");
            assert!(!config.opt_out_missing, "{row}");
        }
    }

    /// Eight roots hold a document each, and the first of them is evicted beside a ninth root's first load. It was admitted ahead of that load, so it keeps the load's document from no admission. A fence set to the loads begun by the eviction does.
    #[test]
    fn a_document_evicted_beside_a_load_that_began_behind_it_leaves_the_load_its_admission() {
        let fixture = Fixture::new();
        fixture.fill("{}");
        write_project(&fixture.root, MEMORY_OFF);
        fixture.load_around(
            &fixture.root,
            |_| {},
            |fixture| {
                let tenth = fixture.other_root.join("tenth");
                write_project(&tenth, "{}");
                fixture.load(&tenth);
            },
        );
        write_project(&fixture.root, BROKEN);
        assert_opt_out_admitted(&fixture.load(&fixture.root));
    }

    /// The root holds a document. A load reads it and waits; a second load begins and reads an edit that turns memory off. A further root's document is admitted beside them, the first load merges and shows the replaced document once more, and seven more documents evict the further root's. That document was admitted behind the second load's beginning, so the eviction fence stands above that load. The fence is for a root that holds no document. Over a held one the change times order the two, so the second load admits its edit, and the file recovers to it when it breaks. A cache that holds the fence against every load keeps the replaced document.
    #[test]
    fn the_eviction_fence_keeps_no_edit_from_a_root_that_holds_a_document() {
        use std::sync::mpsc::channel;
        let fixture = Fixture::new();
        write_project(&fixture.root, r#"{ "execute_threshold_percentage": 70 }"#);
        fixture.load(&fixture.root);
        let (read, was_read) = channel();
        let (release, may_merge) = channel::<()>();
        let may_merge = Mutex::new(may_merge);
        let first = std::thread::spawn({
            let fixture = fixture.clone();
            move || {
                let hold = move |_: &Fixture| {
                    read.send(()).unwrap();
                    let released = may_merge.lock().unwrap().recv_timeout(BESIDE);
                    released.expect("the second load reads beside the first's held read");
                };
                let root = fixture.root.clone();
                fixture.load_around(&root, |_| {}, hold)
            }
        });
        was_read.recv_timeout(BESIDE).unwrap();
        let first = Mutex::new(Some(first));
        let second = fixture.load_around(
            &fixture.root,
            |fixture| edit(&fixture.root.join(".eidnara/eidnara.jsonc"), MEMORY_OFF),
            move |fixture| {
                let further = fixture.other_root.join("further");
                write_project(&further, "{}");
                fixture.load(&further);
                release.send(()).unwrap();
                let first = first.lock().unwrap().take().unwrap().join().unwrap();
                assert_eq!(first.execute_threshold_percentage, 70.0);
                for index in 0..ADMITTED_PROJECT_CAPACITY - 1 {
                    let other = fixture.other_root.join(index.to_string());
                    write_project(&other, "{}");
                    fixture.load(&other);
                }
                assert!(fixture.holds(&fixture.root) && !fixture.holds(&further));
            },
        );
        assert_opt_out_admitted(&second);

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_opt_out_admitted(&config);
    }

    /// Eight roots hold a document each when a root with no project file is loaded, alone and beside a ninth root's first load. It takes the place of none of the eight, nor does it keep the ninth root's document from being admitted. The load of the root without a file sends the ninth root's load back once, so that load's last number is above every fence, also with a tenth root that evicts one of the eight beside it. `a_document_evicted_beside_a_load_that_began_behind_it_leaves_the_load_its_admission` holds the fence itself.
    #[test]
    fn a_root_with_no_document_beside_eight_documents_costs_no_root_its_own() {
        let fixture = Fixture::new();
        let unmapped = fixture.other_root.join("unmapped");
        let first = fixture.other_root.join("0");
        for index in 0..ADMITTED_PROJECT_CAPACITY {
            let other = fixture.other_root.join(index.to_string());
            write_project(&other, MEMORY_OFF);
            fixture.load(&other);
        }
        fixture.load(&unmapped);
        write_project(&first, BROKEN);
        assert_opt_out_admitted(&fixture.load(&first));

        write_project(&fixture.root, MEMORY_OFF);
        fixture.load_around(
            &fixture.root,
            |_| {},
            move |fixture| {
                fixture.load(&unmapped);
                let tenth = fixture.other_root.join("tenth");
                write_project(&tenth, "{}");
                fixture.load(&tenth);
            },
        );
        write_project(&fixture.root, BROKEN);
        assert_opt_out_admitted(&fixture.load(&fixture.root));
    }

    /// The first load reads the user's edit. A second load then finds the user's file rejected, answers with the document admitted before the edit, and leaves a memo of that answer. The first load admits its edit and waits for its project tier. A load of the unchanged rejected file now answers with the edit and not with the memo. The edit carries the stamp of the document before it, as two edits in one clock tick can, so the documents and not the stamps must tell them apart. On a cold cache no document was admitted before the edit, and the memo answers no model.
    #[test]
    fn a_user_document_admitted_behind_a_memo_of_its_rejected_file_takes_effect_at_the_next_load() {
        for warm in [true, false] {
            let fixture = Fixture::new();
            if warm {
                fixture.load(&fixture.root);
            }
            let memoized: &[&str] = if warm { &["model-a"] } else { &[] };
            let nested = fixture.clone();
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                if project_root.is_some() {
                    let next = nested.load(&nested.root);
                    assert_eq!(next.model_chain, ["model-b"], "warm: {warm}");
                    return read_tier(project_root, held);
                }
                nested.write_user("model-b");
                let (identity, mut tier) =
                    read_source(None, SourceIdentity::of(&nested.user), &Arc::default());
                if warm {
                    assert_ne!(tier.value, held.value);
                    Arc::make_mut(&mut tier).stamp.clone_from(&held.stamp);
                }
                std::fs::write(&nested.user, REJECTED).unwrap();
                settle();
                assert_eq!(nested.load(&nested.root).model_chain, memoized);
                assert!(nested.cache.lock().unwrap().merged.is_some());
                Some((identity, tier))
            };
            ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
        }
    }

    /// The user's file is removed behind the first load's admission of it, and a second load of another root admits the absence. The first load's merge offers its document no second time, so a file that breaks next recovers to none.
    #[test]
    fn a_late_merge_puts_back_no_removed_user_document() {
        let fixture = Fixture::new();
        let first = fixture.load_around(
            &fixture.root,
            |fixture| {
                std::fs::remove_file(&fixture.user).unwrap();
                assert!(fixture.load(&fixture.other_root).model_chain.is_empty());
            },
            |_| {},
        );
        assert_eq!(
            first.model_chain,
            ["model-a"],
            "a load answers what it read"
        );

        std::fs::write(&fixture.user, BROKEN).unwrap();
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert!(config.model_chain.is_empty());
    }

    /// The order of two documents with every stamp fixed, since a file system's clock decides whether two writes tie. The entry was read by load 2 and admitted while load 3 was the last begun. Each read is taken in ahead of its merge, as a load does it, once load 4 has begun. A file read again under an earlier change time is another version of it, and gives the entry no later number.
    #[test]
    fn an_admitted_document_gives_way_by_begin_then_change_time_then_load() {
        let tier = |ctime: Option<i64>| TierConfig {
            stamp: ctime.map(|seconds| FileStamp {
                dev: 1,
                ino: 1,
                len: 1,
                mtime: (0, 0),
                ctime: (seconds, 0),
                mode: 0o644,
                owner: (0, 0),
            }),
            value: ctime.map(|_| serde_json::json!({})),
            ..TierConfig::default()
        };
        for (held, load, read, taken_in, gives_way) in [
            (Some(5), 4, Some(1), true, true),
            (Some(5), 4, None, true, true),
            (Some(5), 1, Some(6), true, true),
            (Some(5), 3, Some(4), true, false),
            (Some(5), 3, Some(5), true, true),
            (Some(5), 1, Some(5), true, false),
            (Some(5), 3, None, false, false),
            (None, 1, Some(1), false, true),
        ] {
            let mut admitted = Admitted {
                load: 2,
                at: 3,
                tier: Arc::new(tier(held)),
                seen: Instant::now(),
            };
            let row = format!("held {held:?}, load {load} read {read:?}");
            assert_eq!(admitted.takes_in(load, 4, &tier(read)), taken_in, "{row}");
            assert_eq!(admitted.gives_way_to(load, &tier(read)), gives_way, "{row}");
        }
    }

    /// One root holds a document and seven hold none when a ninth root with a document is loaded. An entry without a document gives way to it, though the first root's is older, and both documents stand when their files break.
    #[test]
    fn a_root_with_a_document_takes_the_place_of_an_entry_without_one() {
        let fixture = Fixture::new();
        write_project(&fixture.root, MEMORY_OFF);
        fixture.load(&fixture.root);
        for index in 1..ADMITTED_PROJECT_CAPACITY {
            fixture.load(&fixture.other_root.join(index.to_string()));
        }
        let ninth = fixture.other_root.join("ninth");
        write_project(&ninth, r#"{ "execute_threshold_percentage": 80 }"#);
        fixture.load(&ninth);

        write_project(&fixture.root, BROKEN);
        write_project(&ninth, BROKEN);
        assert_opt_out_admitted(&fixture.load(&fixture.root));
        let config = fixture.load(&ninth);
        assert_unresolved(&config);
        assert_eq!(config.execute_threshold_percentage, 80.0);
    }

    /// One root with a document and eight without are loaded, one more than the cache holds, and the oldest entry without a document gives way. A first file that the authority check rejects then applies outside the authority blocks to that root, as to a root loaded for the first time, and does not apply to a root whose entry stands.
    #[test]
    fn a_rejected_first_file_applies_in_part_only_where_the_roots_entry_gave_way() {
        let fixture = Fixture::new();
        fixture.load(&fixture.root);
        let unmapped: Vec<PathBuf> = (0..ADMITTED_PROJECT_CAPACITY)
            .map(|index| fixture.other_root.join(index.to_string()))
            .collect();
        for root in &unmapped {
            fixture.load(root);
        }
        for (root, threshold) in [(&unmapped[0], 80.0), (&unmapped[1], 65.0)] {
            write_project(
                root,
                r#"{ "execute_threshold_percentage": 80, "history_summarizer": { "not_a_key": 1 } }"#,
            );
            let config = fixture.load(root);
            assert_unresolved(&config);
            assert_eq!(config.execute_threshold_percentage, threshold, "{root:?}");
        }
    }

    /// A root holds no project file, and a load of it leaves a memo of that state. A second load begins; the file is written for the first time and the second load reads it; the file is removed again; a third load finds no file and is served the memo of that state. The second load merges last. The reads were made in the order the loads began, and the last of them found no file. It cannot tell its document from a first writing behind that look, so it reads again and answers the absence. When a file that does not parse then stands at the path, the root recovers to no document.
    #[test]
    fn a_document_removed_beside_loads_in_flight_does_not_come_back() {
        const WRITTEN: &str = r#"{ "execute_threshold_percentage": 80 }"#;
        let fixture = Fixture::new();
        let root = fixture.other_root.clone();
        settle();
        fixture.load(&root);
        assert!(fixture.cache.lock().unwrap().merged.is_some());
        let second = fixture.load_around(
            &root,
            |fixture| write_project(&fixture.other_root, WRITTEN),
            |fixture| {
                let file = fixture.other_root.join(".eidnara/eidnara.jsonc");
                std::fs::remove_file(file).unwrap();
                let memo = fixture.memo();
                let third = load_beside(fixture, &fixture.other_root);
                assert!(Arc::ptr_eq(&memo, &third), "the memo serves the load");
                assert_eq!(
                    third.execute_threshold_percentage, 65.0,
                    "a load answers what it read"
                );
            },
        );
        assert_eq!(
            second.execute_threshold_percentage, 65.0,
            "a load answers its second read"
        );

        write_project(&root, BROKEN);
        let config = fixture.load(&root);
        assert_unresolved(&config);
        assert_eq!(
            config.execute_threshold_percentage, 65.0,
            "the broken file recovered to the document that was removed"
        );
    }

    /// The same removal, where the load that read the document merges first. The first load then finds no file and merges last, though it began first.
    #[test]
    fn a_document_removed_behind_a_load_that_merges_first_does_not_come_back() {
        let fixture = Fixture::new();
        write_project(&fixture.root, r#"{ "execute_threshold_percentage": 80 }"#);
        let last = fixture.load_around(
            &fixture.root,
            |fixture| {
                let first = fixture.load(&fixture.root);
                assert_eq!(first.execute_threshold_percentage, 80.0);
                std::fs::remove_file(fixture.root.join(".eidnara/eidnara.jsonc")).unwrap();
            },
            |_| {},
        );
        assert_eq!(last.execute_threshold_percentage, 65.0);

        write_project(&fixture.root, BROKEN);
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_eq!(
            config.execute_threshold_percentage, 65.0,
            "the broken file recovered to the document that was removed"
        );
    }

    /// The root's `eidnara.jsonc` is in force and leaves memory on. The `eidnara.json` below it holds `text` and has the earlier change time. Answers both paths.
    fn a_jsonc_over_an_older_json(fixture: &Fixture, text: &str) -> (PathBuf, PathBuf) {
        let jsonc = fixture.root.join(".eidnara/eidnara.jsonc");
        let json = jsonc.with_extension("json");
        std::fs::write(&json, text).unwrap();
        let changed = |path: &Path| FileStamp::of(&std::fs::metadata(path).unwrap()).ctime;
        while changed(&jsonc) <= changed(&json) {
            edit(&jsonc, "{}");
        }
        (jsonc, json)
    }

    /// Breaks the `eidnara.json`, which leaves memory `on`. Only an admitted document of that very file keeps promotion on over it, so one of the removed `eidnara.jsonc` shows also where the two texts are the same.
    #[track_caller]
    fn assert_the_json_stands(fixture: &Fixture, json: &Path, on: bool) {
        std::fs::write(json, BROKEN).unwrap();
        let config = fixture.load(&fixture.root);
        assert_unresolved(&config);
        assert_eq!(
            (config.memory_enabled, config.auto_promote),
            (on, true),
            "the broken file recovered to the removed `eidnara.jsonc`"
        );
    }

    /// The control: no two loads are in flight together.
    #[test]
    fn a_removed_jsonc_gives_way_to_the_older_json_between_two_loads() {
        let fixture = Fixture::new();
        let (jsonc, json) = a_jsonc_over_an_older_json(&fixture, MEMORY_OFF);
        assert!(fixture.load(&fixture.root).memory_enabled);
        std::fs::remove_file(&jsonc).unwrap();
        assert!(!fixture.load(&fixture.root).memory_enabled);
        assert_the_json_stands(&fixture, &json, false);
    }

    /// The first load reads the `eidnara.jsonc`, which is then removed. The second reads the `eidnara.json` and admits it, and the first merges last. An order by change times alone takes the removed file for the later edit.
    #[test]
    fn a_load_of_a_removed_jsonc_that_merges_last_replaces_no_json_document_in_force() {
        for (text, on) in [(MEMORY_OFF, false), ("{}", true)] {
            let fixture = Fixture::new();
            let (jsonc, json) = a_jsonc_over_an_older_json(&fixture, text);
            let last = fixture.load_around(
                &fixture.root,
                |_| {},
                move |fixture| {
                    std::fs::remove_file(&jsonc).unwrap();
                    let second = fixture.load(&fixture.root);
                    assert_eq!(second.memory_enabled, on, "a load answers what it read");
                },
            );
            assert_the_json_stands(&fixture, &json, on);
            assert_eq!(last.memory_enabled, on, "a load answers its second read");
        }
    }

    /// The second load reads the `eidnara.jsonc` and admits it, and the file is removed. The first load, which began ahead of that admission, reads the `eidnara.json` and merges last.
    #[test]
    fn a_load_of_a_removed_jsonc_that_merges_first_keeps_no_place_from_the_json_document() {
        for (text, on) in [(MEMORY_OFF, false), ("{}", true)] {
            let fixture = Fixture::new();
            let (jsonc, json) = a_jsonc_over_an_older_json(&fixture, text);
            let last = fixture.load_around(
                &fixture.root,
                move |fixture| {
                    let first = fixture.load(&fixture.root);
                    assert!(first.memory_enabled, "a load answers what it read");
                    std::fs::remove_file(&jsonc).unwrap();
                },
                |_| {},
            );
            assert_eq!(last.memory_enabled, on, "a load answers what it read");
            assert_the_json_stands(&fixture, &json, on);
        }
    }

    /// The `eidnara.json` is admitted and memoized. A load begins behind that admission and reads an `eidnara.jsonc` that stands for an instant. The memo serves a load beside it, which shows the `eidnara.json` in force again, and the first load merges last. A memo hit that leaves the admission its old numbers lets the removed document replace it.
    #[test]
    fn a_load_of_a_removed_jsonc_that_merges_behind_a_memo_hit_replaces_no_json_document() {
        let fixture = Fixture::new();
        let jsonc = fixture.root.join(".eidnara/eidnara.jsonc");
        let json = jsonc.with_extension("json");
        std::fs::rename(&jsonc, &json).unwrap();
        std::fs::write(&json, MEMORY_OFF).unwrap();
        settle();
        assert!(!fixture.load(&fixture.root).memory_enabled);
        assert!(fixture.cache.lock().unwrap().merged.is_some());
        let written = jsonc.clone();
        fixture.load_around(
            &fixture.root,
            move |_| std::fs::write(&written, "{}").unwrap(),
            move |fixture| {
                std::fs::remove_file(&jsonc).unwrap();
                let memo = fixture.memo();
                let beside = load_beside(fixture, &fixture.root);
                assert!(Arc::ptr_eq(&memo, &beside), "the memo serves the load");
                assert!(!beside.memory_enabled, "a load answers what it read");
            },
        );
        assert_the_json_stands(&fixture, &json, false);
    }

    /// The same where no memo serves the load beside: it began ahead of the admission, so it admits nothing, and what it read is the document that stands. The first load begins and waits; the second admits the `eidnara.json`; the third begins and reads an `eidnara.jsonc` that stands for an instant; the first then reads the `eidnara.json` and merges, and the third merges last.
    #[test]
    fn a_load_of_a_removed_jsonc_that_merges_behind_an_earlier_loads_read_replaces_no_json_document()
     {
        use std::sync::mpsc::channel;
        let fixture = Fixture::new();
        let jsonc = fixture.root.join(".eidnara/eidnara.jsonc");
        let json = jsonc.with_extension("json");
        std::fs::remove_file(&jsonc).unwrap();
        std::fs::write(&json, MEMORY_OFF).unwrap();

        let (began, first_began) = channel();
        let (release, first_may_read) = channel::<()>();
        let first_may_read = Mutex::new(first_may_read);
        let first = std::thread::spawn({
            let fixture = fixture.clone();
            move || {
                let root = fixture.root.clone();
                let wait = move |_: &Fixture| {
                    began.send(()).unwrap();
                    let released = first_may_read.lock().unwrap().recv_timeout(BESIDE);
                    released.expect("the third load reads beside the first");
                };
                fixture.load_around(&root, wait, |_| {})
            }
        });
        first_began.recv_timeout(BESIDE).unwrap();
        assert!(!fixture.load(&fixture.root).memory_enabled);
        std::fs::write(&jsonc, "{}").unwrap();
        let first = Mutex::new(Some(first));
        fixture.load_around(
            &fixture.root,
            |_| {},
            move |_| {
                std::fs::remove_file(&jsonc).unwrap();
                release.send(()).unwrap();
                let first = first.lock().unwrap().take().unwrap().join().unwrap();
                assert!(!first.memory_enabled, "a load answers what it read");
            },
        );
        assert_the_json_stands(&fixture, &json, false);
    }

    /// The file is back for the reread and is removed again behind it, and a load beside it shows the `eidnara.json` in force once more. So the second read is ordered no better than the first, and the load reads a third time. The user's tier has a loop of its own, and one that reads again once at most admits the removed `eidnara.jsonc`, to which the tier then recovers.
    #[test]
    fn a_load_reads_again_until_its_read_is_ordered() {
        for user_tier in [true, false] {
            let fixture = Fixture::new();
            let jsonc = fixture.tier_file(user_tier);
            let json = jsonc.with_extension("json");
            std::fs::write(&json, MEMORY_OFF).unwrap();
            let changed = |path: &Path| FileStamp::of(&std::fs::metadata(path).unwrap()).ctime;
            while changed(&jsonc) <= changed(&json) {
                edit(&jsonc, "{}");
            }
            let (nested, written) = (fixture.clone(), jsonc.clone());
            let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let counted = Arc::clone(&reads);
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                if project_root.is_none() != user_tier
                    || counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 2
                {
                    return nested.read(project_root, held);
                }
                std::fs::write(&written, "{}").unwrap();
                let read = nested.read(project_root, held);
                std::fs::remove_file(&written).unwrap();
                assert!(!nested.load_discovered().memory_enabled);
                read
            };
            let last = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
            assert!(
                !last.memory_enabled,
                "user tier: {user_tier}: a load answers its last read"
            );
            let reads = reads.load(std::sync::atomic::Ordering::SeqCst);
            assert_eq!(reads, 3, "user tier: {user_tier}");

            std::fs::write(&json, BROKEN).unwrap();
            let config = fixture.load_discovered();
            assert_unresolved(&config);
            assert_opt_out_admitted(&config);
        }
    }

    /// The load reads an opt-out. Its file is then gone, and a load beside it admits what stands below: no file, with no held document to stand in, or an `eidnara.json` that leaves memory on or turns it off as well. The load reads that again. The opt-out holds for the load and for the next one in the same save gap, and where memory was left on below it, the route's open is told to look once more, since a save may have moved the file aside. It holds for no load of another root by a project's file. Once the wait is over the file counts as removed. The test sets the time of the miss by hand in place of waiting.
    #[test]
    fn an_opt_out_that_a_load_read_ahead_of_its_reread_holds_for_the_save_gap() {
        for (user_tier, off, below) in [true, false].into_iter().flat_map(|user_tier| {
            [
                (MEMORY_OFF, None),
                (MEMORY_OFF, Some("{}")),
                (MEMORY_OFF, Some(MEMORY_OFF)),
                (r#"{ "enabled": false }"#, None),
            ]
            .map(|(off, below)| (user_tier, off, below))
        }) {
            let row = format!("user tier: {user_tier}, {off}, below: {below:?}");
            let off_below = below == Some(MEMORY_OFF);
            let fixture = Fixture::new();
            let file = fixture.tier_file(user_tier);
            std::fs::write(&file, off).unwrap();
            if let Some(text) = below {
                std::fs::write(file.with_extension("json"), text).unwrap();
            }
            let nested = fixture.clone();
            let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let counted = Arc::clone(&reads);
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                let read = nested.read(project_root, held);
                if project_root.is_none() == user_tier
                    && counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0
                {
                    std::fs::remove_file(&file).unwrap();
                    assert_eq!(nested.load_discovered().memory_enabled, !off_below);
                }
                read
            };
            let last = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
            assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 2, "{row}");
            assert!(!last.memory_enabled, "{row}");
            assert_eq!(last.opt_out_missing, !off_below, "{row}");
            let missed = |at: Instant| {
                let mut cache = fixture.cache.lock().unwrap();
                assert_eq!(cache.given_up.len(), 1, "{row}");
                cache.given_up[0].1 = at;
            };
            // Ahead of the next lookups' beginning by any delay of the test.
            missed(Instant::now() + Duration::from_secs(60));
            for look in 0..2 {
                let next = fixture.load_discovered();
                assert!(!next.memory_enabled, "{row}: load {look} in the gap");
                assert_eq!(next.opt_out_missing, !off_below, "{row}: load {look}");
            }
            let other = fixture.load(&fixture.other_root);
            assert_eq!(other.memory_enabled, !user_tier, "{row}: another root");

            missed(Instant::now().checked_sub(REMOVAL_WAIT).unwrap());
            let removed = fixture.load_discovered();
            assert_eq!(removed.memory_enabled, !off_below, "{row}: removed");
            assert!(!removed.opt_out_missing, "{row}: removed");
        }
    }

    /// The same for a project's no to the review: the load beside admits an absence, the reread finds no file, and the no holds for the save gap and no longer, for this root alone, with memory left on. Rejects a load that forgets the no, one that turns memory off with it, one that leaves on what the review alone had turned on, and one that keeps the no once the file is gone for good.
    #[test]
    fn a_no_to_the_review_that_a_load_read_ahead_of_its_reread_holds_for_the_save_gap() {
        const OFF: &str = r#"{ "memory_reviewer": { "enabled": false } }"#;
        let fixture = Fixture::new();
        let own = r#"{ "history_summarizer": { "model": "one/a" }, "memory_reviewer": { "enabled": true }, "source_capture": { "enabled": true } }"#;
        std::fs::write(&fixture.user, own).unwrap();
        let file = fixture.tier_file(false);
        std::fs::write(&file, OFF).unwrap();
        let read = |config: &DaemonConfig| {
            let is_reviewed = config.memory_reviewer_model().is_some();
            let consents = [
                config.source_capture_enabled,
                config.contradiction_candidates_enabled,
            ];
            assert_eq!(consents, [true, is_reviewed], "the user's own stays");
            [is_reviewed, config.opt_out_missing, config.memory_enabled]
        };
        let nested = fixture.clone();
        let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counted = Arc::clone(&reads);
        let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
            let found = nested.read(project_root, held);
            if project_root.is_some()
                && counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0
            {
                std::fs::remove_file(&file).unwrap();
                assert_eq!(read(&nested.load_discovered()), [true, false, true]);
            }
            found
        };
        let last = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
        assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 2);
        assert_eq!(read(&last), [false, true, true]);
        let missed = |at: Instant| fixture.cache.lock().unwrap().reviews_off[0].1 = at;
        missed(Instant::now() + Duration::from_secs(60));
        assert_eq!(read(&fixture.load_discovered()), [false, true, true]);
        let other = fixture.load(&fixture.other_root);
        assert_eq!(read(&other), [true, false, true], "another root");
        missed(Instant::now().checked_sub(REMOVAL_WAIT).unwrap());
        assert_eq!(read(&fixture.load_discovered()), [true, false, true]);
    }

    /// The load reads a list. Its file is then gone, and a load beside it admits the absence, so the load reads again and finds no file. The list holds for it and for the next loads, which come further apart than any open's two lookups, and nothing else that the file set does. The test sets the time of the miss by hand in place of waiting.
    #[test]
    fn a_list_that_a_load_read_ahead_of_its_reread_holds_alone_for_the_save_gap() {
        let fixture = Fixture::new();
        let text = r#"{ "history_summarizer": { "model": "model-a" }, "retention": { "transient_tools": ["vault"] } }"#;
        std::fs::write(&fixture.user, text).unwrap();
        let nested = fixture.clone();
        let is_first = std::sync::atomic::AtomicBool::new(true);
        let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
            let read = nested.read(project_root, held);
            if project_root.is_none() && is_first.swap(false, std::sync::atomic::Ordering::SeqCst) {
                std::fs::remove_file(&nested.user).unwrap();
                let beside = nested.load_discovered();
                assert_eq!(beside.transient_tools, TransientTools::default());
            }
            read
        };
        let listed = |config: &DaemonConfig| {
            assert!(config.transient_tools.matches("vault"));
            assert!(config.opt_out_missing && config.memory_enabled);
            assert!(config.model_chain.is_empty(), "{:?}", config.model_chain);
        };
        let load = || ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
        listed(&load());
        let missed = |age| {
            let missed = Instant::now().checked_sub(age).unwrap();
            let mut cache = fixture.cache.lock().unwrap();
            cache.kept_list.as_mut().unwrap().missed = Some((missed, missed));
        };
        for _ in 0..2 {
            missed(crate::OPEN_LOAD_BOUND + REMOVAL_WAIT + Duration::from_millis(1));
            listed(&fixture.load_discovered());
        }
        missed(REMOVAL_WAIT);
        let removed = fixture.load_discovered();
        assert_eq!(removed.transient_tools, TransientTools::default());
        assert!(!removed.opt_out_missing);
        // A read whose lookup ended ahead of the last one that saw the file leaves the list of that one.
        let early = Instant::now();
        let other = r#"{ "retention": { "transient_tools": ["ledger"] } }"#;
        std::fs::write(&fixture.user, other).unwrap();
        let (_, stale) = fixture.read(None, &Arc::default()).unwrap();
        std::fs::write(&fixture.user, text).unwrap();
        assert!(fixture.load_discovered().transient_tools.matches("vault"));
        let mut cache = fixture.cache.lock().unwrap();
        assert_eq!(cache.list_of_a_missing_file(&stale, (early, early)), None);
        assert!(cache.kept_list.as_ref().unwrap().tools.matches("vault"));
    }

    /// A load has given up an opt-out whose file is gone. Another load of the root begins its lookup inside the wait, and a load of another root begins and ends behind the wait ahead of the first one's merge. The first still has memory off. A cache that drops the mark at the first lookup behind the wait answers it with memory on. The mark is set by hand, so that the wait ends between the two lookups.
    #[test]
    fn an_opt_out_given_up_holds_for_a_lookup_that_merges_behind_the_wait() {
        for user_tier in [true, false] {
            let fixture = Fixture::new();
            let file = fixture.tier_file(user_tier);
            std::fs::remove_file(&file).unwrap();
            assert!(fixture.load_discovered().memory_enabled);
            let nested = fixture.clone();
            let marked = std::sync::atomic::AtomicBool::new(false);
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                let read = nested.read(project_root, held);
                if project_root.is_none() == user_tier
                    && !marked.swap(true, std::sync::atomic::Ordering::SeqCst)
                {
                    // The lookup began ahead of this instant, and so less than the wait behind the miss.
                    std::thread::sleep(Duration::from_millis(1));
                    let missed = Instant::now().checked_sub(REMOVAL_WAIT).unwrap();
                    nested.cache.lock().unwrap().given_up = vec![(file.clone(), missed)];
                    assert!(nested.load(&nested.other_root).memory_enabled);
                }
                read
            };
            let config = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
            assert!(!config.memory_enabled, "user tier: {user_tier}");
            assert!(config.opt_out_missing, "user tier: {user_tier}");
        }
    }

    /// An opt-out was given up, and its `eidnara.jsonc` is found again inside the wait as a link whose target cannot be looked up, with a `false` in the `eidnara.json` beside it. That `false` turns memory off for the load, and the first file is not back. So the next load, which finds neither, still has memory off. A cache that takes the failed read for the file's return ends the wait and answers it with memory on. The end of the wait is set by hand, ahead of the last load.
    #[test]
    fn a_failed_read_beside_an_opt_out_ends_no_wait_of_one_that_was_given_up() {
        for user_tier in [true, false] {
            let row = format!("user tier: {user_tier}");
            let fixture = Fixture::new();
            let file = fixture.tier_file(user_tier);
            std::fs::remove_file(&file).unwrap();
            assert!(fixture.load_discovered().memory_enabled, "{row}");
            fixture.cache.lock().unwrap().given_up = vec![(file.clone(), Instant::now())];

            let (plain, json) = (file.with_file_name("plain"), file.with_extension("json"));
            std::fs::write(&plain, "").unwrap();
            std::os::unix::fs::symlink(plain.join("target"), &file).unwrap();
            std::fs::write(&json, MEMORY_OFF).unwrap();
            assert!(!fixture.load_discovered().memory_enabled, "{row}: unread");

            std::fs::remove_file(&file).unwrap();
            std::fs::remove_file(&json).unwrap();
            for (_, missed) in &mut fixture.cache.lock().unwrap().given_up {
                *missed = Instant::now() + Duration::from_secs(60);
            }
            let config = fixture.load_discovered();
            assert!(!config.memory_enabled, "{row}: in the wait");
            assert!(config.opt_out_missing, "{row}: in the wait");
        }
    }

    /// The rules of the mark by given times, so nothing here waits. The file of the opt-out is missed by a lookup from 0 to 10 ms. A read of the file that began ahead of that miss's end leaves the mark, as does one that finds the file broken behind it. A miss that begins inside the wait has memory off, and does not move it: one that begins at its end has not. A mark as old as an open can wait is dropped, and a whole file ends one at once, also where its lookup began as the miss ended.
    #[test]
    fn the_mark_of_a_given_up_opt_out_goes_by_the_times_of_the_lookups() {
        let start = Instant::now();
        let file = PathBuf::from("/project/.eidnara/eidnara.jsonc");
        let (absent, whole) = (TierConfig::default(), Some(serde_json::json!({})));
        let absent = TierConfig {
            path: file.with_extension("json"),
            ..absent
        };
        let whole = TierConfig {
            path: file.clone(),
            value: whole,
            ..TierConfig::default()
        };
        let broken = TierConfig {
            path: file.clone(),
            warning: Some("broken".to_owned()),
            ..TierConfig::default()
        };
        let ms = Duration::from_millis;
        let end = ms(10) + REMOVAL_WAIT;
        let old = end + crate::OPEN_LOAD_BOUND;
        let mut cache = ConfigCache::default();
        for (row, given_up, read, began, ended, misses, marks) in [
            ("given up", true, &absent, ms(0), ms(10), true, 1),
            ("seen ahead", false, &whole, ms(9), ms(20), false, 1),
            ("broken", false, &broken, ms(11), ms(20), false, 1),
            ("in the wait", false, &absent, end - ms(1), end, true, 1),
            ("behind it", false, &absent, end, end + ms(1), false, 1),
            ("old", false, &absent, end, old, false, 0),
            ("given up again", true, &absent, ms(0), ms(10), true, 1),
            ("back", false, &whole, ms(10), ms(20), false, 0),
        ] {
            let own = if given_up {
                vec![file.clone()]
            } else {
                Vec::new()
            };
            let looked = (start + began, start + ended);
            let missed = ConfigCache::misses_given_up(&mut cache.given_up, &own, read, looked);
            assert_eq!(missed, misses, "{row}");
            assert_eq!(cache.given_up.len(), marks, "{row}");
        }
    }

    /// The opt-out's file is back in the same save gap, whole and with memory on. The load that finds it answers memory on, and one that finds the file gone again behind it does too: the last version of the file turned no memory off.
    #[test]
    fn an_opt_out_given_up_holds_no_longer_once_its_file_is_back() {
        for user_tier in [true, false] {
            let fixture = Fixture::new();
            let file = fixture.tier_file(user_tier);
            std::fs::write(&file, MEMORY_OFF).unwrap();
            let (nested, gone) = (fixture.clone(), file.clone());
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                let read = nested.read(project_root, held);
                if project_root.is_none() == user_tier && gone.exists() {
                    std::fs::remove_file(&gone).unwrap();
                    nested.load_discovered();
                }
                read
            };
            let last = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
            assert!(!last.memory_enabled, "user tier: {user_tier}");
            for text in [Some("{}"), None] {
                match text {
                    Some(text) => std::fs::write(&file, text).unwrap(),
                    None => std::fs::remove_file(&file).unwrap(),
                }
                let config = fixture.load_discovered();
                assert!(config.memory_enabled, "user tier: {user_tier}, {text:?}");
                assert!(!config.opt_out_missing, "user tier: {user_tier}, {text:?}");
                assert!(fixture.cache.lock().unwrap().given_up.is_empty());
            }
        }
    }

    /// The load reads an opt-out and reads again, and the reread finds a whole file that leaves memory on: an `eidnara.jsonc` that came to stand over the `eidnara.json` with the opt-out, or the opt-out's own file, back with other text behind an absence that a load beside admitted. No file of an opt-out is missing, so the load answers its last read, and the open looks no second time.
    #[test]
    fn an_opt_out_given_up_for_a_whole_file_does_not_hold() {
        for (user_tier, own_file) in [(true, true), (true, false), (false, true), (false, false)] {
            let row = format!("user tier: {user_tier}, its own file: {own_file}");
            let fixture = Fixture::new();
            let jsonc = fixture.tier_file(user_tier);
            let file = if own_file {
                jsonc.clone()
            } else {
                std::fs::remove_file(&jsonc).unwrap();
                jsonc.with_extension("json")
            };
            std::fs::write(&file, MEMORY_OFF).unwrap();
            let nested = fixture.clone();
            let reads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let counted = Arc::clone(&reads);
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                let read = nested.read(project_root, held);
                if project_root.is_none() == user_tier
                    && counted.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0
                {
                    if own_file {
                        std::fs::remove_file(&jsonc).unwrap();
                        assert!(nested.load_discovered().memory_enabled);
                        std::fs::write(&jsonc, "{}").unwrap();
                    } else {
                        std::fs::write(&jsonc, "{}").unwrap();
                        assert!(nested.load_discovered().memory_enabled);
                    }
                }
                read
            };
            let last = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
            assert_eq!(reads.load(std::sync::atomic::Ordering::SeqCst), 2, "{row}");
            assert!(last.memory_enabled, "{row}");
            assert!(!last.opt_out_missing, "{row}");
        }
    }

    /// The user's `eidnara.jsonc` is removed over an older `eidnara.json` beside two loads in flight. The load that read the removed file merges last, or first, or behind a load that the memo of the `eidnara.json` serves. The user's tier has a loop of its own for its rereads, and one that orders a file against no file alone recovers to the removed document.
    #[test]
    fn a_user_jsonc_removed_over_an_older_json_does_not_come_back() {
        for (removed_merges_last, memo) in [(true, false), (false, false), (true, true)] {
            let row = format!("the removed file merges last: {removed_merges_last}, memo: {memo}");
            let fixture = Fixture::new();
            let (jsonc, json) = (fixture.user.clone(), fixture.user.with_extension("json"));
            std::fs::rename(&jsonc, &json).unwrap();
            let changed = |path: &Path| FileStamp::of(&std::fs::metadata(path).unwrap()).ctime;
            let write_jsonc = {
                let (fixture, json) = (fixture.clone(), json.clone());
                move || {
                    fixture.write_user("model-b");
                    while changed(&fixture.user) <= changed(&json) {
                        fixture.write_user("model-b");
                    }
                }
            };
            if memo {
                settle();
                fixture.load_discovered();
            } else {
                write_jsonc();
            }
            let nested = fixture.clone();
            let reads = std::sync::atomic::AtomicUsize::new(0);
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                if project_root.is_some()
                    || reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst) > 0
                {
                    return nested.read(project_root, held);
                }
                if !removed_merges_last {
                    assert_eq!(nested.load_discovered().model_chain, ["model-b"]);
                    std::fs::remove_file(&jsonc).unwrap();
                    return nested.read(None, held);
                }
                let served = memo.then(|| {
                    write_jsonc();
                    nested.memo()
                });
                let read = nested.read(None, held);
                std::fs::remove_file(&jsonc).unwrap();
                let beside = nested.load_discovered();
                assert_eq!(beside.model_chain, ["model-a"]);
                assert!(served.is_none_or(|memo| Arc::ptr_eq(&memo, &beside)));
                read
            };
            let last = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
            assert_eq!(last.model_chain, ["model-a"], "{row}");

            std::fs::write(&json, BROKEN).unwrap();
            let config = fixture.load_discovered();
            assert_unresolved(&config);
            assert_eq!(config.model_chain, ["model-a"], "{row}");
        }
    }

    /// The user has no file. The first load begins and waits; the second admits the absence; the third begins and reads a file that stands for an instant; the first then finds no file and merges, and the third merges last. The first load began ahead of the admission and admits nothing, but it shows the absence once more. A user's tier that takes no number from it admits the removed document.
    #[test]
    fn a_user_document_removed_behind_an_earlier_loads_read_does_not_come_back() {
        use std::sync::mpsc::channel;
        let fixture = Fixture::new();
        std::fs::remove_file(&fixture.user).unwrap();
        let (began, first_began) = channel();
        let (release, first_may_read) = channel::<()>();
        let first_may_read = Mutex::new(first_may_read);
        let first = std::thread::spawn({
            let fixture = fixture.clone();
            move || {
                let nested = fixture.clone();
                let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                    if project_root.is_none() {
                        began.send(()).unwrap();
                        let released = first_may_read.lock().unwrap().recv_timeout(BESIDE);
                        released.expect("the third load reads beside the first");
                    }
                    nested.read(project_root, held)
                };
                ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root)
            }
        });
        first_began.recv_timeout(BESIDE).unwrap();
        assert!(fixture.load_discovered().model_chain.is_empty());
        fixture.write_user("model-a");
        let (first, nested) = (Mutex::new(Some(first)), fixture.clone());
        let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
            let read = nested.read(project_root, held);
            if let Some(first) = first.lock().unwrap().take() {
                std::fs::remove_file(&nested.user).unwrap();
                release.send(()).unwrap();
                assert!(first.join().unwrap().model_chain.is_empty());
            }
            read
        };
        let third = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);
        assert!(third.model_chain.is_empty(), "a load answers its last read");

        std::fs::write(&fixture.user, BROKEN).unwrap();
        let config = fixture.load_discovered();
        assert_unresolved(&config);
        assert!(config.model_chain.is_empty());
    }

    /// The user's file is removed beside two loads in flight, one of which read the document and the other the absence. The one that merges last is the first load, which in one row read the document and in the other the absence.
    #[test]
    fn a_user_document_removed_beside_loads_in_flight_does_not_come_back() {
        for document_merges_last in [true, false] {
            let row = format!("the document merges last: {document_merges_last}");
            let fixture = Fixture::new();
            let nested = fixture.clone();
            let reader = move |project_root: Option<&Path>, held: &Arc<TierConfig>| {
                if project_root.is_some() {
                    return read_tier(project_root, held);
                }
                let read = || read_source(None, SourceIdentity::of(&nested.user), held);
                let ahead = read();
                if !nested.user.exists() {
                    return Some(ahead);
                }
                if !document_merges_last {
                    assert_eq!(nested.load(&nested.root).model_chain, ["model-a"]);
                }
                std::fs::remove_file(&nested.user).unwrap();
                if document_merges_last {
                    assert!(nested.load(&nested.root).model_chain.is_empty());
                    return Some(ahead);
                }
                Some(read())
            };
            let last = ConfigCache::effective_for_project(&fixture.cache, &reader, &fixture.root);

            std::fs::write(&fixture.user, BROKEN).unwrap();
            let config = fixture.load(&fixture.root);
            assert_unresolved(&config);
            assert!(
                config.model_chain.is_empty(),
                "{row}: the broken file recovered to the user document that was removed"
            );
            assert!(
                last.model_chain.is_empty(),
                "{row}: a load answers its last read"
            );
        }
    }

    /// Each model that the configuration asks counts, by the provider that the harness means, and a model of a setting
    /// that is off does not. Without a model that sorts messages each provider counts, whatever else is asked.
    #[test]
    fn other_keys_count_for_each_provider_that_a_configuration_asks() {
        let with = |change: &dyn Fn(&mut DaemonConfig)| {
            let mut config = DaemonConfig {
                model_chain: vec!["anthropic/one".into(), "google-antigravity/two".into()],
                ..DaemonConfig::default()
            };
            change(&mut config);
            config
        };
        let reading = |config: &mut DaemonConfig| {
            config.statement_reading.model = Some("openai/reads".into());
        };
        let reviewer = |config: &mut DaemonConfig| {
            config.memory_reviewer.model = Some("anthropic/reviews".into());
            config.memory_reviewer.stage1_model = Some("amazon-bedrock/small".into());
            config.memory_reviewer.classifier = Some("typesafe/jev-latest".into());
        };
        // The last column says whether the text of a captured message goes to the provider as well.
        let cases: [(DaemonConfig, &str, &str, bool, bool); 13] = [
            (with(&|_| {}), "pi", "anthropic", true, true),
            (with(&|_| {}), "pi", "google", true, true),
            // OpenCode has no provider of this name, so the daemon compares no credential for the models of that provider.
            (with(&|_| {}), "opencode", "google", false, false),
            (with(&|_| {}), "pi", "openai", false, false),
            (with(&reading), "pi", "openai", false, false),
            (
                with(&|config| {
                    reading(config);
                    config.statement_reading.enabled = true;
                }),
                "pi",
                "openai",
                true,
                true,
            ),
            (with(&reviewer), "pi", "amazon-bedrock", false, false),
            (
                with(&|config| {
                    reviewer(config);
                    config.memory_reviewer.enabled = true;
                    config.memory_reviewer.by_user = true;
                }),
                "pi",
                "amazon-bedrock",
                true,
                false,
            ),
            (DaemonConfig::default(), "pi", "anthropic", true, false),
            (DaemonConfig::default(), "opencode", "openai", true, false),
            (
                with(&|config| {
                    config.model_chain.clear();
                    reviewer(config);
                    config.memory_reviewer.enabled = true;
                    config.memory_reviewer.by_user = true;
                }),
                "pi",
                "openai",
                true,
                false,
            ),
            // The reader's and the reviewer's models are named where the chain has none.
            (
                with(&|config| {
                    config.model_chain.clear();
                    reading(config);
                    config.statement_reading.enabled = true;
                }),
                "pi",
                "openai",
                true,
                true,
            ),
            (
                with(&|config| {
                    config.model_chain.clear();
                    reviewer(config);
                    config.memory_reviewer.enabled = true;
                    config.memory_reviewer.by_user = true;
                }),
                "pi",
                "amazon-bedrock",
                true,
                false,
            ),
        ];
        for (config, harness, provider, asked, reads_capture) in cases {
            for (difference, other) in [
                (CredentialDifference::Differs, true),
                (CredentialDifference::AbsentOnHost, false),
                (CredentialDifference::AbsentOnRoute, false),
            ] {
                let differences = RouteDifferences {
                    credentials: [(provider, difference)].into(),
                    ..RouteDifferences::default()
                };
                let case = format!("{harness}, {provider}, {difference:?}");
                assert_eq!(
                    config.asks_under_other_keys(harness, &differences),
                    asked && other,
                    "{case}"
                );
                assert_eq!(
                    config.shows_a_key_the_daemon_lacks(harness, &differences.credentials),
                    reads_capture && difference == CredentialDifference::AbsentOnHost,
                    "{case}"
                );
            }
            // No harness has each of the four providers, so one of which the session states nothing counts for a named
            // model alone.
            let is_named = !config.model_chain.is_empty()
                || provider == "amazon-bedrock"
                || config.statement_reading.enabled;
            for (difference, other) in [
                (AddressDifference::Differs, true),
                (AddressDifference::AbsentOnRoute, is_named),
            ] {
                let differences = RouteDifferences {
                    addresses: [(provider, difference)].into(),
                    ..RouteDifferences::default()
                };
                assert_eq!(
                    config.asks_under_other_keys(harness, &differences),
                    asked && other,
                    "{harness}, {provider}, the address: {difference:?}"
                );
                let beside = RouteDifferences {
                    credentials: [(provider, CredentialDifference::AbsentOnHost)].into(),
                    ..differences
                };
                assert_eq!(
                    config.asks_under_other_keys(harness, &beside),
                    asked && other,
                    "{harness}, {provider}, the address beside a key: {difference:?}"
                );
            }
        }
    }
}

/// The daemon's side of `memory-switch-cases.json`, the table of configuration file states that each reader's tests read. The table states no reading. This loader owns the rule, so what it reads of each state is recorded from here, in `memory-switch-daemon.json`, and held to it here.
#[cfg(test)]
mod memory_switch_cases {
    use super::memory_switch::reader_of;
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};
    use std::os::unix::fs::{PermissionsExt, symlink};

    const TABLE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packages/opencode-plugin/src/config/__fixtures__/memory-switch-cases.json"
    );
    const RECORD: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packages/opencode-plugin/src/config/__fixtures__/memory-switch-daemon.json"
    );

    /// The table. Its top level is closed as a row is, so nothing beside the rows states a reading either.
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Table {
        #[serde(rename = "description")]
        _description: String,
        #[serde(rename = "contract")]
        _contract: Vec<String>,
        rows: Vec<Row>,
    }

    /// A row of the table. A member that the table's contract does not name fails the parse, so no row states a reading and none misspells its `then`.
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Row {
        name: String,
        user: Files,
        project: Files,
        then: Option<State>,
    }

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct State {
        user: Files,
        project: Files,
    }

    type Files = BTreeMap<String, FileSpec>;

    #[derive(serde::Deserialize)]
    #[serde(untagged, deny_unknown_fields)]
    enum FileSpec {
        Text { text: String, mode: Option<String> },
        Hex { hex: String },
        Link { link: String },
        Dir { dir: bool },
    }

    /// Leaves `files` as all that stands in `dir`.
    fn place(dir: &Path, files: &Files) {
        if dir.exists() {
            fs::remove_dir_all(dir).unwrap();
        }
        for (name, spec) in files {
            fs::create_dir_all(dir).unwrap();
            let path = dir.join(name);
            match spec {
                FileSpec::Text { text, mode } => {
                    fs::write(&path, text).unwrap();
                    if let Some(mode) = mode {
                        let mode = u32::from_str_radix(mode, 8).unwrap();
                        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
                    }
                }
                FileSpec::Hex { hex } => fs::write(&path, bytes_of(hex)).unwrap(),
                FileSpec::Link { link } => symlink(link, &path).unwrap(),
                FileSpec::Dir { dir } => {
                    assert!(dir, "{name}: a directory is written as true");
                    fs::create_dir(&path).unwrap();
                }
            }
        }
    }

    /// The record's line for what the load of a route's open reads of `row` where the cache holds nothing, and behind it the line for the row's `then` state, read through the same cache.
    fn read_row(row: &Row) -> Vec<String> {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let read = reader_of(home.path().join("eidnara/eidnara"));
        let cache = Mutex::new(ConfigCache::default());
        let load = |user: &Files, files: &Files, suffix: &str| {
            // The contract's second sentence. Without its tier's key a whole object reads as one whose keys were dropped, whatever a loader does with them.
            let user_unset = objects_without(user, "smart_drops", true);
            let project_unset = objects_without(files, "temporal_awareness", false);
            assert!(
                user_unset.is_empty() && project_unset.is_empty(),
                "{}{suffix}: a whole object without its tier's key, the user's in {user_unset:?}, the project's in {project_unset:?}",
                row.name
            );
            place(&home.path().join("eidnara"), user);
            place(&project.path().join(".eidnara"), files);
            let config = ConfigCache::effective_for_project(&cache, &read, project.path());
            line(&format!("{}{suffix}", row.name), &config)
        };
        let mut lines = vec![load(&row.user, &row.project, "")];
        let then = row.then.as_ref();
        lines.extend(then.map(|then| load(&then.user, &then.project, ", second load")));
        lines
    }

    fn line(name: &str, config: &DaemonConfig) -> String {
        let switch = |on| if on { "on" } else { "off" };
        let admission = match config.admission {
            ConfigAdmission::Admitted => "admitted",
            ConfigAdmission::Unresolved { .. } => "unresolved",
        };
        format!(
            r#"{{"name":{},"memory":"{}","auto_promote":"{}","auto_search":"{}","auto_capture":"{}","admission":"{admission}","user_keys":{},"project_keys":{}}}"#,
            Value::from(name),
            switch(config.memory_enabled),
            switch(config.auto_promote),
            switch(config.auto_search.enabled),
            switch(config.memory_auto_capture),
            config.smart_drops,
            !config.temporal_awareness,
        )
    }

    fn bytes_of(hex: &str) -> Vec<u8> {
        let byte = |at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap();
        (0..hex.len()).step_by(2).map(byte).collect()
    }

    /// The files of `files` that hold a whole object which does not set `key` to `set`. A file is read as a loader may read it: as JSONC, and bytes that are no UTF-8 with a replacement character, as the plugins decode them.
    fn objects_without<'a>(files: &'a Files, key: &str, set: bool) -> Vec<&'a String> {
        let set = Value::Bool(set);
        let lacks = |spec: &FileSpec| {
            let text = match spec {
                FileSpec::Text { text, .. } => text.clone(),
                FileSpec::Hex { hex } => String::from_utf8_lossy(&bytes_of(hex)).into_owned(),
                FileSpec::Link { .. } | FileSpec::Dir { .. } => return false,
            };
            serde_json::from_str::<serde_json::Map<String, Value>>(&strip_jsonc(&text)).is_ok_and(
                |object| object.get(key) != Some(&set) && !object.contains_key(RAW_VALUE_TOKEN),
            )
        };
        let files = files.iter().filter(|(_, spec)| lacks(spec));
        files.map(|(name, _)| name).collect()
    }

    fn rows_of(text: &str) -> BTreeSet<&str> {
        text.lines()
            .map(|line| line.trim_end_matches(','))
            .collect()
    }

    /// `EIDNARA_RECORD_MEMORY_SWITCH=1` writes the record anew from the loader. Without it, a loader that reads a state otherwise fails here, and so does a record edited by hand. As root this test does neither, since root reads the files to which the table gives mode 000.
    #[test]
    fn the_record_is_what_the_loader_reads_of_every_state() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let table = fs::read(TABLE).unwrap();
        let table: Table = serde_json::from_slice(&table).unwrap();
        let lines: Vec<String> = table.rows.iter().flat_map(read_row).collect();
        let reading = format!("[\n    {}\n]\n", lines.join(",\n    "));

        if std::env::var_os("EIDNARA_RECORD_MEMORY_SWITCH").is_some_and(|value| value == "1") {
            fs::write(RECORD, &reading).unwrap();
        }
        let record = fs::read_to_string(RECORD).unwrap_or_else(|error| panic!("{RECORD}: {error}"));

        // A line begins with the row's name, so the set's order puts what is recorded of a row beside what is read of it.
        let recorded = rows_of(&record);
        let side = |line| {
            if recorded.contains(line) {
                "recorded"
            } else {
                "read"
            }
        };
        let differ: Vec<String> = recorded
            .symmetric_difference(&rows_of(&reading))
            .map(|line| format!("{line} {}", side(line)))
            .collect();
        assert!(
            record == reading,
            "{RECORD} is not what the loader reads; EIDNARA_RECORD_MEMORY_SWITCH=1 writes it anew. Rows that differ (none where the order, a repeated line or the line ends alone do):\n{}",
            differ.join("\n")
        );
    }
}

/// What a route's load takes from a project's file whose root, `.eidnara` directory or file another account can write. Both plugins' tests of the same names go by `packages/opencode-plugin/src/config/__tests__/users-own.ts`.
#[cfg(test)]
mod users_own {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// Each word that a file has against memory and against the review, and one word of another kind.
    const EACH_NO: &str = r#"{
        "memory": { "enabled": false, "auto_promote": false, "auto_capture": false, "auto_search": { "enabled": false } },
        "memory_reviewer": { "enabled": false },
        "temporal_awareness": false
    }"#;
    const REVIEWS: &str = r#"{ "memory_reviewer": { "enabled": true } }"#;
    const LOOK: &str = ".eidnara/eidnara.jsonc of the bound project can only turn a memory switch, the review or the shortening of older text off: the project's root, its .eidnara directory or the file is not yours alone.";
    /// What stands behind the look's words where the file holds a key that names a switch in another spelling or place, or that the schema does not hold.
    const KEYS: &str = " config file .eidnara/eidnara.jsonc of the bound project: ";
    const NONE: [&str; 0] = [];

    /// The modes of a project's root, its `.eidnara` directory and its file.
    type Modes = [u32; 3];
    const OWN: Modes = [0o755, 0o755, 0o644];
    const OPEN_ROOT: Modes = [0o777, 0o755, 0o644];
    const OPEN_FILE: Modes = [0o755, 0o755, 0o666];

    fn set_mode(path: &Path, mode: u32) {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }

    fn place(root: &Path, text: &str, [of_root, of_directory, of_file]: Modes) {
        let directory = root.join(".eidnara");
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("eidnara.jsonc"), text).unwrap();
        set_mode(&directory.join("eidnara.jsonc"), of_file);
        set_mode(&directory, of_directory);
        set_mode(root, of_root);
    }

    /// A directory that no other account can enter, whatever the umask, so that one which a test opens stays the test's own.
    fn private_dir() -> tempfile::TempDir {
        let owner_only = fs::Permissions::from_mode(0o700);
        let made = tempfile::Builder::new().permissions(owner_only).tempdir();
        made.unwrap()
    }

    /// A project's root with no file, inside a directory of its own.
    struct Project(tempfile::TempDir);

    impl Project {
        fn new() -> Self {
            let outer = private_dir();
            // An entry `.git`, so that no settings above the temporary directory reach it.
            fs::create_dir_all(outer.path().join("project/.git")).unwrap();
            set_mode(&outer.path().join("project"), 0o755);
            Self(outer)
        }

        fn path(&self) -> PathBuf {
            self.0.path().join("project")
        }
    }

    /// What a route's first load reads, and its warnings.
    fn load_of_route(home: &Path, project: &Path) -> (Arc<DaemonConfig>, Vec<String>) {
        let read = tiers_with_the_users_in(home);
        ConfigCache::load_for_project(&Mutex::default(), &*read, project)
    }

    fn home_with(user: &str) -> tempfile::TempDir {
        let home = private_dir();
        fs::create_dir(home.path().join("eidnara")).unwrap();
        fs::write(home.path().join("eidnara/eidnara.jsonc"), user).unwrap();
        home
    }

    /// What a route's first load reads of `text`, and its warnings that name the project's file.
    fn load(user: &str, text: &str, modes: Modes) -> (Arc<DaemonConfig>, Vec<String>) {
        let (home, project) = (home_with(user), Project::new());
        place(&project.path(), text, modes);
        let (config, warnings) = load_of_route(home.path(), &project.path());
        (config, naming_the_file(warnings))
    }

    fn naming_the_file(mut warnings: Vec<String>) -> Vec<String> {
        warnings.retain(|line| line.contains(".eidnara/eidnara.jsonc of the bound project"));
        warnings
    }

    /// The four switches of memory and the one of the review.
    fn switches(config: &DaemonConfig) -> [bool; 5] {
        [
            config.memory_enabled,
            config.auto_promote,
            config.memory_auto_capture,
            config.auto_search.enabled,
            config.memory_reviewer.enabled,
        ]
    }

    /// Rejects a rule that keeps the exception for a sticky directory, or takes what root owns for the user's.
    #[test]
    fn the_rule_reads_every_case_of_the_shared_fixture() {
        #[derive(serde::Deserialize)]
        struct Row {
            name: String,
            mode: String,
            owner: u32,
            group: u32,
            uid: u32,
            gid: u32,
            own: bool,
        }
        let table: Value = serde_json::from_str(include_str!(
            "../../../packages/opencode-plugin/src/config/__fixtures__/users-own-vectors.json"
        ))
        .unwrap();
        let rows: Vec<Row> = serde_json::from_value(table["rows"].clone()).unwrap();
        assert_eq!(rows.len(), 13);
        for row in rows {
            let mode = u32::from_str_radix(&row.mode, 8).unwrap();
            let own = is_users_alone(mode, (row.owner, row.group), (row.uid, row.gid));
            assert_eq!(own, row.own, "{}", row.name);
        }
    }

    /// Rejects a loader that skips such a file whole, a look at the root alone, a list that leaves a switch out, one that keeps the canonical keys alone, and a loader by which such a file turns a switch on.
    #[test]
    fn a_file_not_the_users_alone_keeps_only_its_no() {
        for modes in [
            OPEN_ROOT,
            [0o1777, 0o755, 0o644],
            [0o755, 0o777, 0o644],
            OPEN_FILE,
        ] {
            let (config, named) = load(REVIEWS, EACH_NO, modes);
            assert_eq!(switches(&config), [false; 5], "{modes:?}");
            assert!(config.temporal_awareness, "{modes:?}");
            assert_eq!(config.admission, ConfigAdmission::Admitted, "{modes:?}");
            assert_eq!(named, [LOOK], "{modes:?}");
        }
        let (config, named) = load(REVIEWS, EACH_NO, OWN);
        assert_eq!(switches(&config), [false; 5]);
        assert!(!config.temporal_awareness);
        assert_eq!(named, NONE);

        // Another spelling, a form that is no boolean, and a switch alone.
        for (text, read) in [
            (
                r#"{ "Memory": { "Enable": 0 } }"#,
                [false, true, true, true, true],
            ),
            (
                r#"{ "memory.auto_capture": false }"#,
                [true, true, false, true, true],
            ),
            (r#"{ "memory": "off" }"#, [false, false, false, false, true]),
            (
                r#"{ "memory": { "auto_promote": false } }"#,
                [true, false, true, true, true],
            ),
            (
                r#"{ "memory": { "auto_search": { "enabled": false } } }"#,
                [true, true, true, false, true],
            ),
            (
                r#"{ "memory_reviewer": { "enabled": false } }"#,
                [true, true, true, true, false],
            ),
        ] {
            let (config, named) = load(REVIEWS, text, OPEN_ROOT);
            assert_eq!(switches(&config), read, "{text}");
            assert_eq!(named.len(), 1, "{text}: {named:?}");
            assert!(named[0].starts_with(LOOK), "{text}: {named:?}");
        }

        // A "yes" against the user's own "no".
        let user = r#"{ "memory": { "auto_search": { "enabled": false } } }"#;
        let project = r#"{ "memory": { "auto_search": { "enabled": true } } }"#;
        let (config, _) = load(user, project, OPEN_ROOT);
        assert_eq!(switches(&config), [true, true, true, false, false]);
    }

    /// Rejects a loader that drops a project's word against the shortening of older text, and one by which such a file has more of it shortened or has a second line.
    #[test]
    fn such_a_files_word_against_the_shortening_of_text_counts() {
        let user = r#"{ "terse_text_compression": { "enabled": true, "min_chars": 900 } }"#;
        for (word, read) in [
            (r#""enabled": false"#, (false, 900)),
            (r#""min_chars": 1200"#, (true, 1200)),
            (r#""min_chars": 200"#, (true, 900)),
            (r#""enabled": true"#, (true, 900)),
        ] {
            let text = format!(r#"{{ "terse_text_compression": {{ {word} }} }}"#);
            let (home, project) = (home_with(user), Project::new());
            place(&project.path(), &text, OPEN_ROOT);
            let (config, warnings) = load_of_route(home.path(), &project.path());
            let TerseTextCompressionConfig { enabled, min_size } = config.terse_text_compression;
            assert_eq!((enabled, min_size), read, "{word}");
            assert_eq!(warnings, [LOOK], "{word}");
        }
    }

    /// Rejects a look that passes where the owner cannot be read, one that asks for the root's alone, and one that leaves the owner it read out. The status of a directory of the system stands for a root of another account's.
    #[test]
    fn an_owner_that_cannot_be_read_keeps_only_the_files_no() {
        use std::os::unix::fs::MetadataExt;
        let project = Project::new();
        place(&project.path(), EACH_NO, OWN);
        let unread = || io::Error::from(io::ErrorKind::PermissionDenied);
        let user = rustix::process::geteuid().as_raw();
        let foreign = ("/ /usr /proc/sys".split(' '))
            .find(|path| fs::metadata(path).is_ok_and(|found| found.uid() != user));
        let of_another = |_: &Path| foreign.map_or_else(|| Err(unread()), fs::metadata);
        let below_the_root = |path: &Path| match path.ends_with(".eidnara") {
            true => Err(unread()),
            false => fs::metadata(path),
        };
        type Status<'a> = &'a dyn Fn(&Path) -> io::Result<fs::Metadata>;
        let statuses: [Status; 3] = [&|_| Err(unread()), &below_the_root, &of_another];
        for status in statuses {
            let mut cache = ConfigCache::default();
            let (number, _, held) = cache.begin_load();
            let tier = read_project(&read_tier, &project.path(), &held, status);
            let (config, warnings) =
                cache.merge_load(number, None, Some((&project.path(), tier)), None);
            assert_eq!(switches(&config), [false; 5]);
            assert!(config.temporal_awareness);
            assert_eq!(naming_the_file(warnings), [LOOK]);
        }
    }

    /// Rejects a refusal that withdraws the folds, below an open root and of an open file, and a look that adds a second warning to the one on a file that does not parse.
    #[test]
    fn a_refused_file_of_such_a_root_takes_no_fold_authority() {
        let user = r#"{ "memory_reviewer": { "enabled": true }, "history_summarizer": { "model": "a/b" } }"#;
        assert!(load(user, "{}", OWN).0.eidnara_folds());
        assert!(!load(user, "{", OWN).0.eidnara_folds());
        for (text, on, warning) in [
            ("{", false, "is not valid JSONC"),
            ("[]", false, "gives no JSON object"),
            (r#"{ "no_such_key": 1 }"#, true, LOOK),
            (r#"{ "compaction": { "no_such_key": 1 } }"#, true, LOOK),
        ] {
            for modes in [OPEN_ROOT, OPEN_FILE] {
                let (config, named) = load(user, text, modes);
                assert!(config.eidnara_folds(), "{text}");
                assert_eq!(switches(&config), [on; 5], "{text}");
                assert_eq!(named.len(), 1, "{text}: {named:?}");
                assert!(named[0].contains(warning), "{text}: {named:?}");
            }
        }
    }

    /// The file has a key of the user's alone and holds another one twice. Rejects a loader that says so beside the one line. Then it holds keys that the schema does not: rejects a line that is silent on one of them, or on the place where a switch belongs.
    #[test]
    fn one_line_stands_in_place_of_the_warnings_by_key() {
        let text = r#"{ "memory.enabled": false, "zz": 1, "memory": { "yy": 1 }, "compaction": { "xx": 1 } }"#;
        let told = r#""memory.enabled" counts as false (the switch is /memory/enabled); the schema does not hold "yy" in "memory", "zz" unknown key compaction.xx in the project tier"#;
        assert_eq!(
            load("{}", text, OPEN_ROOT).1,
            [format!("{LOOK}{KEYS}{told}")]
        );

        let (home, project) = (home_with("{}"), Project::new());
        let text =
            r#"{ "verifier": { "enabled": true }, "smart_drops": true, "smart_drops": true }"#;
        place(&project.path(), text, OWN);
        assert_eq!(load_of_route(home.path(), &project.path()).1.len(), 2);
        set_mode(&project.path(), 0o777);
        assert_eq!(load_of_route(home.path(), &project.path()).1, [LOOK]);
    }

    /// The file is open to others at its read alone, and not at the look at its path ahead of that or behind it. Rejects a look that goes by the path.
    #[test]
    fn the_look_judges_the_file_that_was_read() {
        let project = Project::new();
        place(&project.path(), EACH_NO, OWN);
        let read = |root: Option<&Path>, held: &Arc<TierConfig>| {
            let base = root?.join(".eidnara/eidnara");
            let identity = discover_tier(base.clone());
            set_mode(&base.with_extension("jsonc"), 0o666);
            let read = read_discovered(root, identity, held);
            set_mode(&base.with_extension("jsonc"), 0o644);
            Some(read)
        };
        let status = |path: &Path| fs::metadata(path);
        let (_, tier) = read_project(&read, &project.path(), &Arc::default(), status);
        assert!(tier.is_anothers);
    }

    /// Rejects a look at the link in place of its target.
    #[test]
    fn a_linked_directory_counts_by_its_target() {
        for (mode, counts_whole) in [(0o777, false), (0o755, true)] {
            let (home, project) = (home_with("{}"), Project::new());
            place(&project.path(), EACH_NO, [0o755, mode, 0o644]);
            let target = home.path().join("target");
            fs::rename(project.path().join(".eidnara"), &target).unwrap();
            std::os::unix::fs::symlink(&target, project.path().join(".eidnara")).unwrap();
            let (config, _) = load_of_route(home.path(), &project.path());
            assert_eq!(config.temporal_awareness, !counts_whole, "{mode:o}");
            assert_eq!(switches(&config), [false; 5], "{mode:o}");
        }
    }

    /// The refusal of the user's file stands beside a project's that does not parse. Rejects an admission that the look at the project's file gives back whole.
    #[test]
    fn the_refusal_of_the_users_own_file_stands_beside_such_a_file() {
        let (config, _) = load("{", "{", OPEN_ROOT);
        let ConfigAdmission::Unresolved { reason } = &config.admission else {
            panic!("the user's file is refused")
        };
        assert!(!reason.contains("of the bound project"), "{reason}");
    }

    /// A plain file in the place of `.eidnara`, a byte that is no UTF-8, and a link in the place of the file. Nobody can tell what such a file says, or whether it is an opt-out on a disk that is not mounted. Rejects a look by which it stops no fold where others can write the root.
    #[test]
    fn a_file_that_cannot_be_read_is_refused_below_any_root() {
        for mode in [0o755, 0o777] {
            let spoil: [fn(&Path); 3] = [
                |root| {
                    fs::remove_dir_all(root.join(".eidnara")).unwrap();
                    fs::write(root.join(".eidnara"), "").unwrap();
                },
                |root| {
                    fs::write(root.join(".eidnara/eidnara.jsonc"), b"{ \"a\": \"\xff\" }").unwrap()
                },
                |root| {
                    let file = root.join(".eidnara/eidnara.jsonc");
                    fs::rename(&file, root.join("target")).unwrap();
                    std::os::unix::fs::symlink(root.join("target"), &file).unwrap();
                },
            ];
            for (state, spoil) in spoil.into_iter().enumerate() {
                let (home, project) = (home_with("{}"), Project::new());
                place(&project.path(), "{}", OWN);
                spoil(&project.path());
                set_mode(&project.path(), mode);
                let (config, _) = load_of_route(home.path(), &project.path());
                assert!(!config.memory_enabled, "{state}, {mode:o}");
                assert_ne!(
                    config.admission,
                    ConfigAdmission::Admitted,
                    "{state}, {mode:o}"
                );
            }
        }
    }

    /// The first load leaves a settled tier and a memo by the identities of the user's file, the project's and the one at the checkout's root, and the root's mode moves none of the three. Rejects a look made at the file's read alone, past which the memo then answers.
    #[test]
    fn a_root_opened_to_others_is_seen_by_the_next_load() {
        let (home, checkout) = (home_with("{}"), Project::new());
        let project = checkout.path().join("project");
        place(&checkout.path(), "{}", OWN);
        place(&project, EACH_NO, OWN);
        std::thread::sleep(RECENT_CHANGE_MARGIN + Duration::from_millis(100));

        let cache = Mutex::default();
        let read = tiers_with_the_users_in(home.path());
        let load = || {
            let (config, warnings) = ConfigCache::load_for_project(&cache, &*read, &project);
            (config, naming_the_file(warnings))
        };
        let (config, named) = load();
        assert!(!config.temporal_awareness);
        assert_eq!(named, NONE);
        let memo = (cache.lock().unwrap().merged.clone()).expect("the load leaves a memo");
        let identities = [memo.user, memo.project, memo.checkout].map(Option::unwrap);

        set_mode(&project, 0o777);
        assert!(identities.iter().all(SourceIdentity::is_current));
        let (config, named) = load();
        assert!(config.temporal_awareness);
        assert_eq!(switches(&config), [false; 5]);
        assert_eq!(named, [LOOK]);

        set_mode(&project, 0o755);
        let (config, named) = load();
        assert!(!config.temporal_awareness);
        assert_eq!(named, NONE);
    }

    /// The daemon accepted a version below a root of the user's alone, and then others can write the root and the file does not parse. Rejects a daemon that drops that version, one that withdraws the folds, one that begins a review beside such a file or keeps what the review alone turned on, and one that says nothing of the file.
    #[test]
    fn a_version_read_while_the_user_alone_could_write_it_stands_in() {
        let review =
            r#""memory_reviewer": { "enabled": true }, "history_summarizer": { "model": "a/b" }"#;
        // Her own word for the source text stays; what the review alone had turned on does not.
        for (user, captures) in [
            (format!("{{ {review} }}"), false),
            (
                format!(r#"{{ {review}, "source_capture": {{ "enabled": true }} }}"#),
                true,
            ),
        ] {
            let (home, project) = (home_with(&user), Project::new());
            let cache = Mutex::default();
            let read = tiers_with_the_users_in(home.path());
            let load = || {
                let (config, warnings) =
                    ConfigCache::load_for_project(&cache, &*read, &project.path());
                (config, naming_the_file(warnings))
            };
            let own = r#"{ "memory": { "auto_promote": false }, "temporal_awareness": false }"#;
            place(&project.path(), own, OWN);
            let (config, _) = load();
            assert_eq!(switches(&config), [true, false, true, true, true]);
            assert!(config.source_capture_enabled && config.contradiction_candidates_enabled);
            for (broken, modes, folds, warning) in [
                (&b"{"[..], OPEN_ROOT, true, "is not valid JSONC"),
                (
                    b"[]",
                    OPEN_ROOT,
                    true,
                    "gives no JSON object; the last version",
                ),
                (b"{", OWN, false, "is not valid JSONC"),
                (
                    b"{ \"a\": \"\xff\" }",
                    OPEN_ROOT,
                    false,
                    "could not be read",
                ),
            ] {
                place(&project.path(), "", modes);
                fs::write(project.path().join(".eidnara/eidnara.jsonc"), broken).unwrap();
                let (config, named) = load();
                assert_eq!(
                    switches(&config),
                    [true, false, true, true, false],
                    "{warning}"
                );
                assert_eq!(config.source_capture_enabled, captures, "{warning}");
                assert!(!config.contradiction_candidates_enabled, "{warning}");
                assert!(!config.temporal_awareness, "{warning}");
                assert_eq!(config.eidnara_folds(), folds, "{warning}");
                assert!(named.iter().any(|line| line.contains(warning)), "{named:?}");
                assert!(!folds || named.len() == 1, "{named:?}");
            }
        }
    }

    /// Others can write the checkout's root above the route's own. Rejects a look at that root, which says so in a line of its own, and one that takes its noes away.
    #[test]
    fn the_checkouts_root_above_gets_no_look() {
        let (home, checkout) = (home_with(REVIEWS), Project::new());
        let project = checkout.path().join("project");
        let noes = r#"{ "memory": { "enabled": false }, "memory_reviewer": { "enabled": false } }"#;
        place(&checkout.path(), noes, OPEN_ROOT);
        place(&project, r#"{ "temporal_awareness": false }"#, OWN);
        let (config, warnings) = load_of_route(home.path(), &project);
        assert_eq!(switches(&config), [false, true, true, true, false]);
        assert!(!config.temporal_awareness);
        assert!(
            !warnings
                .iter()
                .any(|line| line.contains("is not yours alone")),
            "{warnings:?}"
        );
        // With a look the file would count as an object of its noes, and the line would say that it turns memory off.
        place(&checkout.path(), "{", OPEN_ROOT);
        let (_, warnings) = load_of_route(home.path(), &project);
        let of_no_object = "gives no JSON object and may hold an opt-out; memory is off";
        let mut lines = warnings.iter();
        assert!(
            lines.any(|line| line.ends_with(of_no_object)),
            "{warnings:?}"
        );
    }

    /// What a load takes from a file below an open root is held for the time that a save has the file aside, and for no file that the user breaks later below a root of the user's alone. Rejects a remainder that is held for neither, which turns memory on in the gap, and one that is held for both, by which `{}` of another account's keeps the switches on that a broken file turns off.
    #[test]
    fn what_counts_of_such_a_file_stands_in_for_a_missing_one_and_for_no_refused_one() {
        let (home, project) = (home_with("{}"), Project::new());
        let cache = Mutex::default();
        let read = tiers_with_the_users_in(home.path());
        let load = || ConfigCache::load_for_project(&cache, &*read, &project.path()).0;
        place(&project.path(), EACH_NO, OPEN_ROOT);
        assert!(!load().memory_enabled);
        fs::remove_file(project.path().join(".eidnara/eidnara.jsonc")).unwrap();
        let config = load();
        assert!(!config.memory_enabled && config.opt_out_missing);
        assert!(config.temporal_awareness);

        place(&project.path(), "{}", OPEN_ROOT);
        assert!(load().memory_enabled);
        place(&project.path(), "{", OWN);
        let config = load();
        assert_ne!(config.admission, ConfigAdmission::Admitted);
        assert_eq!(switches(&config), [false; 5]);

        // A no among it outlasts the broken file, for a save that mends the file and has it aside.
        place(&project.path(), EACH_NO, OPEN_ROOT);
        assert!(!load().memory_enabled);
        place(&project.path(), "{", OWN);
        assert!(!load().memory_enabled);
        fs::remove_file(project.path().join(".eidnara/eidnara.jsonc")).unwrap();
        let config = load();
        assert!(!config.memory_enabled && config.opt_out_missing);

        // A refused object counts without the blocks that it is refused for, as behind a start of the daemon.
        let refused = r#"{ "compaction": { "no_such_key": 1 }, "temporal_awareness": false }"#;
        place(&project.path(), refused, OPEN_ROOT);
        assert!(load().temporal_awareness);
        place(&project.path(), refused, OWN);
        assert!(!load().temporal_awareness);
    }

    /// Others can write the root of a file that says no, and then the user alone, whose file is refused for a key and says nothing of memory. Rejects a daemon that loses the noes with the version that said them, by which the refused file turns memory on, and one by which an earlier length undoes a greater one of hers, and one that forgets them for the sake of other projects.
    #[test]
    fn a_refused_file_undoes_no_no_of_the_version_ahead_of_it() {
        let user = r#"{ "memory_reviewer": { "enabled": true }, "terse_text_compression": { "enabled": true, "min_chars": 900 } }"#;
        let refused = |words: &str| format!(r#"{{ "compaction": {{ "no_such_key": 1 }}{words} }}"#);
        let text = |words: &str| format!(r#"{{ "terse_text_compression": {{ {words} }} }}"#);
        let (on, off) = ([true; 5], [false; 5]);
        let no = |words: &str| format!(r#"{{ "memory": {{ {words} }} }}"#);
        let veto = |words: &str| format!(r#", "terse_text_compression": {{ {words} }}"#);
        for (shared, own, expected, shortening) in [
            (EACH_NO.to_owned(), refused(""), off, (true, 900)),
            (EACH_NO.to_owned(), "{".to_owned(), off, (true, 900)),
            (
                EACH_NO.to_owned(),
                refused(r#", "memory": { "enabled": true }"#),
                off,
                (true, 900),
            ),
            // Each switch alone.
            (
                no(r#""enabled": false"#),
                refused(""),
                [false, true, true, true, true],
                (true, 900),
            ),
            (
                no(r#""auto_promote": false"#),
                refused(""),
                [true, false, true, true, true],
                (true, 900),
            ),
            (
                no(r#""auto_capture": false"#),
                refused(""),
                [true, true, false, true, true],
                (true, 900),
            ),
            (
                no(r#""auto_search": { "enabled": false }"#),
                refused(""),
                [true, true, true, false, true],
                (true, 900),
            ),
            (
                r#"{ "memory_reviewer": { "enabled": false } }"#.to_owned(),
                refused(""),
                [true, true, true, true, false],
                (true, 900),
            ),
            // The refused file's own no to memory stands beside the one of a switch below it.
            (
                no(r#""auto_capture": false"#),
                refused(r#", "memory": false"#),
                [false, false, false, false, true],
                (true, 900),
            ),
            (text(r#""enabled": false"#), refused(""), on, (false, 900)),
            (
                text(r#""enabled": false"#),
                refused(r#", "terse_text_compression": 5"#),
                on,
                (false, 900),
            ),
            (
                text(r#""enabled": true"#),
                refused(&veto(r#""enabled": false"#)),
                on,
                (false, 900),
            ),
            (text(r#""min_chars": 1200"#), refused(""), on, (true, 1200)),
            (
                text(r#""min_chars": 1200"#),
                refused(&veto(r#""min_chars": 1000"#)),
                on,
                (true, 1200),
            ),
            (
                text(r#""min_chars": 1200"#),
                refused(&veto(r#""min_chars": 2000"#)),
                on,
                (true, 2000),
            ),
            // A word that is none in the earlier file takes no word of hers away.
            (
                text(r#""enabled": 1"#),
                refused(&veto(r#""enabled": false"#)),
                on,
                (false, 900),
            ),
            (
                text(r#""min_chars": false"#),
                refused(&veto(r#""min_chars": 2000"#)),
                on,
                (true, 2000),
            ),
            (
                r#"{ "memory": { "auto_capture": false }, "memory_reviewer": { "enabled": false } }"#.to_owned(),
                refused(r#", "memory": false"#),
                off,
                (true, 900),
            ),
            (text(r#""min_chars": 0"#), refused(""), on, (true, 900)),
            ("{}".to_owned(), refused(""), on, (true, 900)),
        ] {
            let (home, project) = (home_with(user), Project::new());
            let cache = Mutex::default();
            let read = tiers_with_the_users_in(home.path());
            let load_of =
                |root: &Project| ConfigCache::load_for_project(&cache, &*read, &root.path());
            let row = format!("{shared}, {own}");
            let check = |(config, warnings): (Arc<DaemonConfig>, Vec<String>)| {
                assert_ne!(config.admission, ConfigAdmission::Admitted, "{row}");
                assert_eq!(switches(&config), expected, "{row}");
                assert!(config.temporal_awareness, "{row}");
                let it = &config.terse_text_compression;
                assert_eq!((it.enabled, it.min_size), shortening, "{row}");
                // The line says what holds: each word of the earlier file that is a no or a length, and no other.
                let told = (warnings.iter()).find_map(|line| line.split_once("but for its earlier no "));
                let mut words: Value = serde_json::from_str(&shared).unwrap();
                words.as_object_mut().unwrap().remove("temporal_awareness");
                let is_none = ["{}", r#": 1 }"#, r#": true }"#, r#""min_chars": false"#, r#": 0 }"#]
                    .iter()
                    .any(|none| shared.contains(none));
                let told = told.map(|(line, noes)| {
                    assert!(line.contains("of the project tier is held"), "{row}");
                    let mut noes = serde_json::Deserializer::from_str(noes).into_iter::<Value>();
                    noes.next().unwrap().unwrap()
                });
                let expected = (!is_none).then_some(words);
                assert_eq!(told, expected, "{row}");
            };
            place(&project.path(), &shared, OPEN_ROOT);
            load_of(&project);
            place(&project.path(), &own, OWN);
            check(load_of(&project));
            // More projects than the daemon holds documents of, and each goes ahead of the noes and has none of them.
            for _ in 0..=ADMITTED_PROJECT_CAPACITY {
                let other = Project::new();
                place(&other.path(), r#"{ "smart_drops": true }"#, OWN);
                let (config, _) = load_of(&other);
                assert_eq!(switches(&config), on, "{row}");
                let it = &config.terse_text_compression;
                assert_eq!((it.enabled, it.min_size), (true, 900), "{row}");
            }
            check(load_of(&project));
            // A sound file of hers ends them, also for a later one that is refused.
            place(&project.path(), "{}", OWN);
            assert_eq!(
                load_of(&project).0.admission,
                ConfigAdmission::Admitted,
                "{row}"
            );
            place(&project.path(), &refused(""), OWN);
            let (config, warnings) = load_of(&project);
            assert_eq!(switches(&config), on, "{row}");
            let it = &config.terse_text_compression;
            assert_eq!((it.enabled, it.min_size), (true, 900), "{row}");
            assert!(!warnings.iter().any(|line| line.contains("earlier no")), "{row}");
        }
    }

    /// Many roots that others can write, each with a file that says no no, and one whose file says one beside a long key that no schema holds. Rejects a cache that holds an entry for each of them for the daemon's life, and one that holds the line on the file with its no.
    #[test]
    fn the_cache_holds_no_more_of_such_files_than_their_noes() {
        let home = home_with("{}");
        let cache = Mutex::default();
        let read = tiers_with_the_users_in(home.path());
        let key = "k".repeat(1000);
        let text = format!(r#"{{ "memory": {{ "enabled": false }}, "{key}": 1 }}"#);
        let projects: Vec<_> = (0..2 * ADMITTED_PROJECT_CAPACITY)
            .map(|_| Project::new())
            .collect();
        for (at, project) in projects.iter().enumerate() {
            let text = if at == 0 {
                &*text
            } else {
                r#"{ "smart_drops": true }"#
            };
            place(&project.path(), text, OPEN_ROOT);
            let (_, warnings) = ConfigCache::load_for_project(&cache, &*read, &project.path());
            assert_eq!(warnings.iter().any(|line| line.contains(&key)), at == 0);
        }
        let locked = cache.lock().unwrap();
        assert_eq!(
            locked.admitted_projects.len(),
            ADMITTED_PROJECT_CAPACITY + 1
        );
        let (root, held) = &locked.admitted_projects[0];
        assert_eq!(*root, fs::canonicalize(projects[0].path()).unwrap());
        assert!(!format!("{:?}", held.tier).contains(&key));
        drop(locked);
        // The no still holds while a save has its file aside.
        fs::remove_file(projects[0].path().join(".eidnara/eidnara.jsonc")).unwrap();
        let (config, _) = ConfigCache::load_for_project(&cache, &*read, &projects[0].path());
        assert!(!config.memory_enabled && config.opt_out_missing);
    }
}
