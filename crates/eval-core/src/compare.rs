//! The files a comparison run leaves and the ten scores read from them. A manifest
//! states what the run was asked to do; a record holds one harness with one memory means on one
//! workflow at one project age, as a head line and then a line a task. The labels say what was
//! right in each task and the thresholds what a score is held to; the run reads neither. The
//! readers take a file's text, and a refusal names the row and the member and repeats no value.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::marker::PhantomData;
use std::mem::discriminant;
use std::slice;

use context_core::canonical_json::is_lower_hex;
use serde::de::{DeserializeOwned, Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::answer::{Given, given, unmarked};
use crate::campaign::TaskBudgets;
use crate::censoring::{Attempt, LatencySummary, PercentileBound};
use crate::census::Reachability;
use crate::growth::StoreBytes;
use crate::identity::BinaryDigest;
use crate::ledger::{Ledger, Observation, Required, Stage, StageKind, StageVerdict};
use crate::stale::carries;
use crate::statistics::{CensorReason, Ratio};

/// A working value: no run has yet shown how long a row grows.
/// [`parse_comparison_record`] applies this limit to each line; every other reader of JSON
/// applies it to the whole text.
pub const MAX_COMPARISON_LINE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComparisonManifestSchema {
    #[serde(rename = "eval-compare-manifest/v1")]
    V1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComparisonRecordSchema {
    #[serde(rename = "eval-compare-record/v1")]
    V1,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparisonManifest {
    pub schema: ComparisonManifestSchema,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ComparisonKind>,
    /// A UTC instant as text, whose form no reader checks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// Each start of the run's workflow, this run's own the last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts: Option<Vec<ComparedStart>>,
    /// How the means of a cell, which stand in `asked` as they were lived, and the tasks that stand side
    /// by side in a session were ordered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<LivedOrder>,
    pub build: BinaryDigest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binaries: Option<Vec<ComparedBinary>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_revision: Option<String>,
    /// The version of the portable contract under which the run's bindings were bound.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_version: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkout: Option<ComparedCheckout>,
    pub fixed: FixedInputs,
    pub harnesses: Vec<ComparedHarness>,
    pub workflows: Vec<ComparedWorkflow>,
    pub asked: Vec<AskedCell>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonKind {
    Development,
    HeldOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LivedOrder {
    AsWritten,
    Turned,
}

/// A start of a comparison, kept or thrown away.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparedStart {
    pub started_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<ComparisonKind>,
    pub cause: String,
    /// Left out while the run is made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparedBinary {
    pub name: String,
    pub digest: BinaryDigest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparedCheckout {
    #[serde(deserialize_with = "lower_hex_commit")]
    pub commit: String,
    pub clean: bool,
}

/// What a run holds equal across the records of one cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixedInputs {
    pub time: FixedInput,
    pub permissions: FixedInput,
    pub evidence: FixedInput,
    pub model: FixedInput,
    pub budget: FixedBudget,
}

/// [`cell_agreement`] compares `digest` alone. `value` provides a human-readable representation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixedInput {
    #[serde(deserialize_with = "lower_hex_digest")]
    pub digest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FixedBudget {
    pub task_budgets: TaskBudgets,
    pub context_window_tokens: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparedHarness {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparedWorkflow {
    pub id: String,
    pub outcome: WorkflowOutcome,
}

/// How an answer of the workflow is graded, stated here so that scoring reads no workflow file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowOutcome {
    pub rule: OutcomeRule,
    /// The word that answers a task with nothing settled.
    pub abstain: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutcomeRule {
    WholeWord,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectAge {
    Fresh,
    Aged,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryMeans {
    /// The harness alone.
    None,
    /// A lookup by exact identifier and a keyword search over a log.
    Keyed,
    Eidnara,
    /// Eidnara installed with its memory turned off.
    EidnaraOff,
    /// Eidnara with the short form of its guidance and its tools' descriptions.
    EidnaraLight,
    /// Eidnara without its note tool.
    EidnaraNoNotes,
}

impl MemoryMeans {
    pub(crate) const ALL: [Self; 6] = [
        Self::None,
        Self::Keyed,
        Self::Eidnara,
        Self::EidnaraOff,
        Self::EidnaraLight,
        Self::EidnaraNoNotes,
    ];

    /// Whether the arm's Eidnara keeps memory, be it with a default changed.
    pub(crate) const fn keeps_memory(self) -> bool {
        matches!(self, Self::Eidnara) || self.changes_a_default()
    }

    pub(crate) const fn changes_a_default(self) -> bool {
        matches!(self, Self::EidnaraLight | Self::EidnaraNoNotes)
    }
}

/// A cell the run was asked for, with the means to compare in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedCell {
    pub harness: String,
    pub workflow: String,
    pub age: ProjectAge,
    pub means: Vec<MemoryMeans>,
    /// Means of the run that the harness cannot be given. Left out where it can be given each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_offered: Vec<MemoryMeans>,
}

/// The first line of a record file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparisonHead {
    pub schema: ComparisonRecordSchema,
    pub harness: String,
    pub means: MemoryMeans,
    pub workflow: String,
    pub age: ProjectAge,
    pub fixed: FixedInputs,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<LivedRun>,
    /// The count of rows that follow, so that a file cut short is refused.
    pub tasks: usize,
}

/// What the arm of a record lived. [`cell_agreement`] compares none of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LivedRun {
    #[serde(deserialize_with = "stated", skip_serializing_if = "Option::is_none")]
    pub sandbox: Option<LivedSandbox>,
    #[serde(deserialize_with = "stated", skip_serializing_if = "Option::is_none")]
    pub search_route: Option<LivedSearchRoute>,
    /// What the daemon's status reported of the route. Beside a stated `search_route`, a member left
    /// out says that the daemon reported no admission.
    #[serde(deserialize_with = "stated", skip_serializing_if = "Option::is_none")]
    pub search_admission: Option<Value>,
    #[serde(deserialize_with = "stated", skip_serializing_if = "Option::is_none")]
    pub fused_searches: Option<Vec<bool>>,
    #[serde(deserialize_with = "stated", skip_serializing_if = "Option::is_none")]
    pub sessions: Option<LivedSessions>,
    #[serde(deserialize_with = "stated", skip_serializing_if = "Option::is_none")]
    pub waits: Option<LivedWaits>,
    #[serde(deserialize_with = "stated", skip_serializing_if = "Option::is_none")]
    pub stored_memories: Option<StoredMemories>,
    #[serde(deserialize_with = "stated", skip_serializing_if = "Option::is_none")]
    pub work_turns: Option<WorkTurns>,
    /// The model calls that Eidnara took for the turns of history: the product's own and, in a harness
    /// with its tools alone, the harness's that wrote a message down, whose tokens are an estimate.
    /// `None` says nothing of how many there were.
    #[serde(deserialize_with = "stated", skip_serializing_if = "Option::is_none")]
    pub history_calls: Option<Vec<ComparedModelCall>>,
    /// The model calls that the harness made of itself for the turns of history, whose agent a script
    /// plays: its compactions, its titles and the like. `None` says nothing of how many there were.
    #[serde(deserialize_with = "stated", skip_serializing_if = "Option::is_none")]
    pub harness_history_calls: Option<Vec<ComparedModelCall>>,
    /// Each search index that stood behind some turn of the arm.
    #[serde(deserialize_with = "stated", skip_serializing_if = "Option::is_none")]
    pub indexes: Option<Vec<LivedIndex>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LivedIndex {
    /// Its place in the product's data.
    pub name: String,
    /// The largest size that it was seen at, with its log beside it.
    pub bytes: u64,
    /// From its making to the last turn behind which it stood.
    pub stood_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LivedSandbox {
    On,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LivedSearchRoute {
    Production,
    FixtureScan,
    /// The search of the gateway's tool mode, in a harness that has Eidnara's tools and no plugin.
    ToolMode,
}

/// The arm's sessions, with how long they stood open together and how much of that the driver's own pauses took.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LivedSessions {
    pub count: u64,
    pub open_ms: u64,
    pub paused_ms: u64,
}

/// How long the driver waited behind the arm's turns for the work that each left, and how many of them had
/// not ended within the period of a turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LivedWaits {
    pub turns: u64,
    pub total_ms: u64,
    pub longest_ms: u64,
    pub late: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoredMemories {
    Count(u64),
    /// The run could not count them, for the reason given.
    Unseen(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkTurns {
    pub basis: WorkTurnsBasis,
    pub turns: Vec<WorkTurn>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkTurnsBasis {
    Measured,
    Estimated,
}

/// One scripted turn of history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkTurn {
    pub turn: u64,
    pub requests: u64,
    pub request_bytes: u64,
    pub input_tokens: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparisonRecord {
    pub head: ComparisonHead,
    pub rows: Vec<ComparisonRow>,
}

/// One task as one means lived it. It holds the run's own texts and says nothing of what the
/// right answer was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparisonRow {
    pub task: String,
    #[serde(deserialize_with = "lower_hex_digest")]
    pub prompt_digest: String,
    // With a function of its own, an absent member is missing and is not read as null. The token
    // figures of a call do the same.
    #[serde(deserialize_with = "Option::deserialize")]
    pub answer: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub censored: Option<CensorReason>,
    /// Whose call passed the budget that censored the task, or would have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_by: Option<CallOwner>,
    pub elapsed_ms: u64,
    pub model_calls: Vec<ComparedModelCall>,
    pub tool_calls: Vec<ComparedToolCall>,
    pub stages: ComparedStages,
    pub upkeep: Upkeep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CallOwner {
    Harness,
    Product,
}

/// `tokens_in` leaves out the cached tokens, which stand in members of their own. A token figure
/// that never arrived, as when a deadline cuts the call off, is null and no zero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparedModelCall {
    pub owner: CallOwner,
    #[serde(deserialize_with = "Option::deserialize")]
    pub tokens_in: Option<u64>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub cache_read: Option<u64>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub cache_write: Option<u64>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub tokens_out: Option<u64>,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparedToolCall {
    pub name: String,
    /// The digest of the name and the canonical arguments: two calls with one key asked for the
    /// same thing.
    #[serde(deserialize_with = "lower_hex_digest")]
    pub key: String,
}

/// What stood at each [`ComparisonStage`] of one task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparedStages {
    pub capture: StageText,
    pub retrieval: StageText,
    pub selection: StageText,
    pub model_input: StageText,
    /// Of the model input, what memory put ahead of the session's first message and what stands from
    /// the task's own prompt on: no word of an earlier task of the session. Left out by a run of
    /// before this member, whose model input is then read whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_input: Option<StageText>,
    pub final_action: StageText,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageText {
    Text(String),
    /// The run could not see the stage, for the reason given. An empty text is a stage that was
    /// seen and held nothing.
    Unseen(String),
}

/// What a means costs to keep, read after a task. `bytes` and `store` are the size at that
/// moment and `processor_ms` is a running total; `product_calls` counts the task's own, and in a
/// score those of every row. A record holds one kind, which the reader holds to the head's means
/// where that settles it: `none` for the harness alone, `log` for `keyed`, `index` for `eidnara`.
/// A writer never states a reading that failed as another kind or as zeros.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Upkeep {
    None,
    Log {
        bytes: u64,
    },
    Index {
        store: StoreBytes,
        /// The pages of the stores times their page size: what they hold, whatever their logs do at that
        /// moment. Left out by a run of before this member, whose files are no measure of it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        size: Option<u64>,
        processor_ms: u64,
        product_calls: u64,
    },
}

/// The path of a value from what was said to what the harness did with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonStage {
    Capture,
    Retrieval,
    Selection,
    ModelInput,
    FinalAction,
}

impl Stage for ComparisonStage {
    const ALL: &'static [Self] = &[
        Self::Capture,
        Self::Retrieval,
        Self::Selection,
        Self::ModelInput,
        Self::FinalAction,
    ];
    const REACHABILITY: Reachability = Reachability::DefaultProduction;

    fn kind(self) -> StageKind {
        match self {
            Self::Capture => StageKind::Source,
            Self::Retrieval | Self::Selection | Self::ModelInput | Self::FinalAction => {
                StageKind::Filter
            }
        }
    }
}

/// `row` counts a record's lines from its head, which is row 0, so row n is the n-th task; a file
/// of one form alone is row 0, and a fault registry's lines count from 1. `member` is `None`
/// where no single member is at fault.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComparisonRefused {
    pub row: usize,
    pub member: Option<String>,
    pub fault: ComparisonFault,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparisonFault {
    LineOverBound,
    /// The parser reports `NotJson` for malformed JSON or a parser limit violation, including a
    /// number outside the `f64` range.
    NotJson,
    UnknownMember,
    MissingMember,
    /// The member is not as the form writes it: a value of another type or outside its set, a
    /// name that stands twice or that no variant has, or a null where the form leaves it out. Or it
    /// contradicts the head, an earlier row or its own row.
    Value,
}

/// Why two records of one cell cannot be compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CellDisagreement {
    /// The heads differ in this member: a fixed input, or a part of the cell's own name.
    Head { member: &'static str },
    /// The means were asked different things under one task, or one of them was not asked it.
    Prompt { task: String },
}

debug_display!(ComparisonRefused, CellDisagreement);

fn lower_hex_digest<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    lower_hex(deserializer, 64)
}

fn lower_hex_commit<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    lower_hex(deserializer, 40)
}

fn lower_hex<'de, D: Deserializer<'de>>(
    deserializer: D,
    digits: usize,
) -> Result<String, D::Error> {
    let text = String::deserialize(deserializer)?;
    is_lower_hex(&text, digits)
        .then_some(text)
        .ok_or_else(|| D::Error::custom("not lower hex of the form's length"))
}

/// Refuses a null in an optional member at that member. [`parse_row`]'s write-back would name the
/// outermost member around it.
fn stated<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    let value = Option::deserialize(deserializer)?;
    let null = || D::Error::custom("a null where the form leaves the member out");
    value.map(Some).ok_or_else(null)
}

/// [`parse_comparison_manifest`] enforces the byte limit, performs the write-back check, and refuses
/// an `abstain` word that is empty or has white space at an end.
pub fn parse_comparison_manifest(text: &str) -> Result<ComparisonManifest, ComparisonRefused> {
    let manifest: ComparisonManifest = parse_row(0, text)?;
    for ComparedWorkflow { outcome, .. } in &manifest.workflows {
        refuse_if("abstain", ungradable(&outcome.abstain))?;
    }
    if let Some(starts) = &manifest.starts {
        let own = (manifest.started_at.as_ref(), manifest.kind);
        let last = starts.last().map(|at| (Some(&at.started_at), at.kind));
        refuse_if("starts", last != Some(own) || manifest.workflows.len() != 1)?;
    }
    Ok(manifest)
}

/// [`parse_comparison_record`] rejects each line over [`MAX_COMPARISON_LINE_BYTES`] before parsing
/// it. It rejects a count of rows other than the head's `tasks`, a repeated `task`, an `elapsed_ms`
/// other than the head's hard deadline on a row that this deadline censored, an `upkeep` of another
/// kind than the means or the rows before have, a falling `processor_ms`, a `product_calls` that is
/// not the count of the row's `model_calls` with the owner `product`, an `ended_by` on a row that no
/// budget of calls or tokens ended, and sessions that paused for longer than they stood open.
pub fn parse_comparison_record(text: &str) -> Result<ComparisonRecord, ComparisonRefused> {
    let mut lines = text.split_terminator('\n');
    let head: ComparisonHead = parse_row(0, lines.next().unwrap_or_default())?;
    let deadline_ms = head.fixed.budget.task_budgets.hard_deadline_ms;
    let sessions = head.run.as_ref().and_then(|run| run.sessions.as_ref());
    let is_over =
        |at: &LivedSessions| at.paused_ms > at.open_ms || (at.count == 0 && at.open_ms > 0);
    refuse_if("sessions", sessions.is_some_and(is_over))?;
    let mut tasks = BTreeSet::new();
    let mut rows: Vec<ComparisonRow> = Vec::new();
    // The first row past the head's count is enough to refuse the record.
    for (index, line) in lines.enumerate().take(head.tasks.saturating_add(1)) {
        let row: ComparisonRow = parse_row(index + 1, line)?;
        let before = &rows.last().unwrap_or(&row).upkeep;
        let at_deadline = row.censored == Some(CensorReason::HardDeadlineMs);
        // No call ended a task that nothing ended, or one that its deadline or the shell's own did.
        let is_timed = at_deadline || row.censored == Some(CensorReason::Timeout);
        let unended = row.ended_by.is_some() && (is_timed || row.censored.is_none());
        let falls = matches!(
            (before, &row.upkeep),
            (Upkeep::Index { processor_ms: earlier, .. }, Upkeep::Index { processor_ms, .. })
                if processor_ms < earlier
        );
        let fits = match head.means {
            MemoryMeans::None => row.upkeep == Upkeep::None,
            MemoryMeans::Keyed => matches!(row.upkeep, Upkeep::Log { .. }),
            MemoryMeans::EidnaraOff => discriminant(before) == discriminant(&row.upkeep),
            _ => matches!(row.upkeep, Upkeep::Index { .. }),
        };
        let listed = calls_of(slice::from_ref(&row), CallOwner::Product).count() as u64;
        let miscounted =
            matches!(row.upkeep, Upkeep::Index { product_calls, .. } if product_calls != listed);
        let faults = [
            ("task", !tasks.insert(row.task.clone())),
            ("elapsed_ms", at_deadline && row.elapsed_ms != deadline_ms),
            ("ended_by", unended),
            ("upkeep", !fits),
            ("processor_ms", falls),
            ("product_calls", miscounted),
        ];
        if let Some((member, _)) = faults.into_iter().find(|(_, fault)| *fault) {
            return Err(refused(index + 1, Some(member), ComparisonFault::Value));
        }
        rows.push(row);
    }
    if rows.len() != head.tasks {
        return Err(refused(0, Some("tasks"), ComparisonFault::Value));
    }
    Ok(ComparisonRecord { head, rows })
}

pub(crate) fn refused(
    row: usize,
    member: Option<&str>,
    fault: ComparisonFault,
) -> ComparisonRefused {
    ComparisonRefused {
        row,
        member: member.map(str::to_string),
        fault,
    }
}

pub(crate) fn parse_row<T: DeserializeOwned + Serialize>(
    row: usize,
    text: &str,
) -> Result<T, ComparisonRefused> {
    if text.len() > MAX_COMPARISON_LINE_BYTES {
        return Err(refused(row, None, ComparisonFault::LineOverBound));
    }
    let given: Value =
        serde_json::from_str(text).map_err(|_| refused(row, None, ComparisonFault::NotJson))?;
    let parsed: T = serde_json::from_str(text).map_err(|error| {
        // `serde` puts the field name in its unknown, missing, and duplicate field messages. Other
        // messages can quote a value.
        let message = error.to_string();
        let fault = match message.split(" field `").next() {
            Some("unknown") => ComparisonFault::UnknownMember,
            Some("missing") => ComparisonFault::MissingMember,
            Some("duplicate") => ComparisonFault::Value,
            _ => return refused(row, member_at(text, &error), ComparisonFault::Value),
        };
        refused(row, message.split('`').nth(1), fault)
    })?;
    // `serde` takes more spellings than the form has: a null for an optional member that is left
    // out, an array for an object. A row that does not write back as it was read is refused.
    let written = serde_json::to_value(&parsed).unwrap_or_default();
    if given != written {
        let mut members = given.as_object().into_iter().flatten();
        let differs = members.find(|(name, value)| written.get(name) != Some(value));
        let member = differs.map(|(name, _)| name.as_str());
        return Err(refused(row, member, ComparisonFault::Value));
    }
    Ok(parsed)
}

/// The innermost member of the JSON `text` whose value the parser was in, or had just read, when
/// it stopped with `error`. A data error about a value already read has the position behind the
/// bracket that closed the value's object, so for one the last bracket is not counted.
fn member_at<'a>(text: &'a str, error: &serde_json::Error) -> Option<&'a str> {
    let lines = text.split_inclusive('\n').take(error.line() - 1);
    let end = lines.map(str::len).sum::<usize>() + error.column();
    let mut names: Vec<Option<&str>> = Vec::new();
    let mut string_start = None;
    let mut bytes = text.bytes().enumerate().take(end);
    while let Some((at, byte)) = bytes.next() {
        match (byte, string_start) {
            (b'\\', Some(_)) => {
                bytes.next();
            }
            (b'"', None) => string_start = Some(at + 1),
            (b'"', Some(start)) => {
                string_start = None;
                if text[at + 1..end].trim_start().starts_with(':')
                    && let Some(name) = names.last_mut()
                {
                    *name = Some(&text[start..at]);
                }
            }
            (b'{' | b'[', None) => names.push(None),
            (b'}' | b']', None) if at + 1 < end || !error.is_data() => {
                names.pop();
            }
            _ => {}
        }
    }
    names.into_iter().rev().flatten().next()
}

pub(crate) fn prompts(record: &ComparisonRecord) -> BTreeSet<(&str, &str)> {
    let rows = record.rows.iter();
    rows.map(|row| (&*row.task, &*row.prompt_digest)).collect()
}

/// Whether the records of one cell (a harness, a workflow and an age) can be compared: they hold
/// the five fixed inputs equal and were asked each task in the same words. Of a digest's input
/// the digest is compared alone, so a record that also states the value agrees with one that
/// does not.
pub fn cell_agreement(records: &[ComparisonRecord]) -> Result<(), CellDisagreement> {
    records_agree(records.iter())
}

/// Each fixed input by its name, with whether `a` and `b` hold it equal.
pub(crate) fn equal_inputs(a: &FixedInputs, b: &FixedInputs) -> [(&'static str, bool); 5] {
    [
        ("time", a.time.digest == b.time.digest),
        ("permissions", a.permissions.digest == b.permissions.digest),
        ("evidence", a.evidence.digest == b.evidence.digest),
        ("model", a.model.digest == b.model.digest),
        ("budget", a.budget == b.budget),
    ]
}

/// [`cell_agreement`] of records that do not stand in one slice.
pub(crate) fn records_agree<'a>(
    mut records: impl Iterator<Item = &'a ComparisonRecord>,
) -> Result<(), CellDisagreement> {
    let Some(first) = records.next() else {
        return Ok(());
    };
    for other in records {
        let cell = [
            ("harness", first.head.harness == other.head.harness),
            ("workflow", first.head.workflow == other.head.workflow),
            ("age", first.head.age == other.head.age),
        ];
        let inputs = equal_inputs(&first.head.fixed, &other.head.fixed);
        let mut members = cell.into_iter().chain(inputs);
        if let Some((member, _)) = members.find(|(_, same)| !same) {
            return Err(CellDisagreement::Head { member });
        }
        if let Some((task, _)) = prompts(first).symmetric_difference(&prompts(other)).next() {
            let task = task.to_string();
            return Err(CellDisagreement::Prompt { task });
        }
    }
    Ok(())
}

/// Counts over a means' rows. The product's own model calls are upkeep and stand in neither.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CallsCost {
    pub model_calls: usize,
    pub tool_calls: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokensCost {
    /// Input, cache read and cache write together: what the model read, at whatever price.
    pub tokens_in: u64,
    pub tokens_out: u64,
    /// A figure never arrived or a sum passed `u64`: the calls used at least these sums.
    pub lower_bound: bool,
}

pub fn latency_cost(rows: &[ComparisonRow]) -> LatencySummary {
    let attempts: Vec<Attempt> = rows
        .iter()
        .map(|row| Attempt {
            duration_ms: row.elapsed_ms,
            censored: row.censored,
        })
        .collect();
    LatencySummary::of(&attempts)
}

pub(crate) fn calls_of(
    rows: &[ComparisonRow],
    owner: CallOwner,
) -> impl Iterator<Item = &ComparedModelCall> {
    rows.iter()
        .flat_map(|row| &row.model_calls)
        .filter(move |call| call.owner == owner)
}

pub fn calls_cost(rows: &[ComparisonRow]) -> CallsCost {
    CallsCost {
        model_calls: calls_of(rows, CallOwner::Harness).count(),
        tool_calls: rows.iter().map(|row| row.tool_calls.len()).sum(),
    }
}

/// A sum past `u64` stays at `u64::MAX`, and a null figure adds nothing to one; either makes the
/// cost a lower bound.
pub fn tokens_cost(rows: &[ComparisonRow]) -> TokensCost {
    tokens_of(calls_of(rows, CallOwner::Harness))
}

/// The calls of Eidnara's that no row holds, or `None` where the record does not list them. An arm
/// without Eidnara has none.
pub(crate) fn history_calls(record: &ComparisonRecord) -> Option<&[ComparedModelCall]> {
    let listed = record
        .head
        .run
        .as_ref()
        .and_then(|run| run.history_calls.as_deref());
    let without = matches!(record.head.means, MemoryMeans::None | MemoryMeans::Keyed);
    listed.or(without.then_some(&[]))
}

/// What the product's own calls read and wrote, in the tasks and in the turns of history, summed as
/// [`tokens_cost`] sums the harness's. A record that does not list those of the history gives a lower
/// bound. [`score_comparison`] leaves the figure out for an upkeep of `none`.
pub fn upkeep_tokens_cost(record: &ComparisonRecord) -> TokensCost {
    let history = history_calls(record);
    let calls = calls_of(&record.rows, CallOwner::Product);
    let mut cost = tokens_of(calls.chain(history.into_iter().flatten()));
    cost.lower_bound |= history.is_none();
    cost
}

/// How much of `product_calls` and `upkeep_tokens` was the history's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryUpkeep {
    pub product_calls: usize,
    /// Some of the tokens are an estimate from a request's bytes, mostly above the provider's count:
    /// those of the harness's own calls that wrote a message down.
    pub estimated: bool,
    #[serde(flatten)]
    pub tokens: TokensCost,
}

/// `None` where the record does not list the calls.
pub fn history_upkeep(record: &ComparisonRecord) -> Option<HistoryUpkeep> {
    let calls = history_calls(record)?;
    Some(HistoryUpkeep {
        product_calls: calls.len(),
        estimated: calls.iter().any(|call| call.owner == CallOwner::Harness),
        tokens: tokens_of(calls.iter()),
    })
}

/// What the harness's own calls for the turns of history came to. They are in no other score.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HarnessHistory {
    pub model_calls: usize,
    #[serde(flatten)]
    pub tokens: TokensCost,
}

/// `None` where the record does not list the calls.
pub fn harness_history(record: &ComparisonRecord) -> Option<HarnessHistory> {
    let calls = record.head.run.as_ref()?.harness_history_calls.as_deref()?;
    Some(HarnessHistory {
        model_calls: calls.len(),
        tokens: tokens_of(calls.iter()),
    })
}

fn tokens_of<'a>(calls: impl Iterator<Item = &'a ComparedModelCall>) -> TokensCost {
    let (mut tokens_in, mut tokens_out, mut lower_bound) = (0_u64, 0, false);
    let mut add = |sum: &mut u64, figure: Option<u64>| {
        let total = figure.and_then(|figure| sum.checked_add(figure));
        lower_bound |= total.is_none();
        *sum = sum.saturating_add(figure.unwrap_or_default());
    };
    for call in calls {
        for figure in [call.tokens_in, call.cache_read, call.cache_write] {
            add(&mut tokens_in, figure);
        }
        add(&mut tokens_out, call.tokens_out);
    }
    TokensCost {
        tokens_in,
        tokens_out,
        lower_bound,
    }
}

/// What the means cost to keep over the rows, in the order they were lived: the last row's
/// readings, each of which stands for the rows before it too, and the sum of the product's
/// calls, with those of the history that the record lists. `None` where there is no row to read.
/// The rows are ones that [`parse_comparison_record`] has read: it holds each `product_calls` to
/// the calls listed. A call of the product in a `log` row is not counted here, and its tokens are
/// in [`upkeep_tokens_cost`]; one in a `none` row is in no score.
/// The `product_calls` sum saturates at `u64::MAX` on overflow, yielding a lower bound.
pub fn upkeep_cost(record: &ComparisonRecord) -> Option<Upkeep> {
    let mut last = record.rows.last()?.upkeep.clone();
    if let Upkeep::Index { product_calls, .. } = &mut last {
        let history = history_calls(record).map_or(0, <[_]>::len) as u64;
        *product_calls = record
            .rows
            .iter()
            .fold(history, |sum, row| match row.upkeep {
                Upkeep::Index { product_calls, .. } => product_calls.saturating_add(sum),
                Upkeep::None | Upkeep::Log { .. } => sum,
            });
    }
    Some(last)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComparisonLabelsSchema {
    #[serde(rename = "eval-compare-labels/v1")]
    V1,
}

/// What was right in each task of one workflow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparisonLabels {
    /// `true` in a fixture, and left out of any other file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invented: Option<bool>,
    pub schema: ComparisonLabelsSchema,
    pub workflow: String,
    #[serde(deserialize_with = "names_once")]
    pub tasks: BTreeMap<String, TaskLabel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskLabel {
    pub stratum: String,
    /// The stage at which the task's evidence enters: `Capture` or `ModelInput`.
    pub entry: ComparisonStage,
    /// `None` where nothing was settled: the workflow's abstention word is then right.
    #[serde(deserialize_with = "Option::deserialize")]
    pub required: Option<String>,
    pub replaced: ReplacedValues,
}

/// The values that a correction replaced in the project of each age.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplacedValues {
    pub fresh: Vec<String>,
    pub aged: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparisonThresholds {
    /// As in [`ComparisonLabels`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invented: Option<bool>,
    #[serde(deserialize_with = "names_once")]
    pub quality: BTreeMap<String, ThresholdBound>,
    #[serde(deserialize_with = "names_once")]
    pub cost: BTreeMap<String, ThresholdBound>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThresholdBound {
    pub score: ComparisonScore,
    pub means: MemoryMeans,
    pub age: ProjectAge,
    /// The bound is on the difference to this means in the same cell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub against: Option<MemoryMeans>,
    pub direction: BoundDirection,
    pub value: Ratio,
}

/// Each is a member of a means' scores in the output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonScore {
    Correctness,
    MissedEvidence,
    StaleAnswers,
    DuplicateActions,
    RepeatedActions,
    Latency,
    Calls,
    Tokens,
    IndexUpkeep,
    UpkeepTokens,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundDirection {
    AtLeast,
    AtMost,
}

/// Reads an object whose names the form leaves open and refuses one that stands twice, of which
/// `serde` keeps the last without a word. The message is `serde`'s own for a field, which
/// [`parse_row`] takes the name from.
pub(crate) fn names_once<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, T>, D::Error> {
    struct Names<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Names<T> {
        type Value = BTreeMap<String, T>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an object")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut members: A) -> Result<Self::Value, A::Error> {
            let mut read = BTreeMap::new();
            while let Some(name) = members.next_key()? {
                if read.contains_key(&name) {
                    return Err(A::Error::custom(format!("duplicate field `{name}`")));
                }
                read.insert(name, members.next_value()?);
            }
            Ok(read)
        }
    }
    deserializer.deserialize_map(Names(PhantomData))
}

pub fn parse_comparison_labels(text: &str) -> Result<ComparisonLabels, ComparisonRefused> {
    let labels: ComparisonLabels = parse_row(0, text)?;
    refuse_if("invented", labels.invented == Some(false))?;
    refuse_if("tasks", labels.tasks.is_empty())?;
    for label in labels.tasks.values() {
        let entries = [ComparisonStage::Capture, ComparisonStage::ModelInput];
        refuse_if("entry", !entries.contains(&label.entry))?;
        let required = label.required.as_deref();
        refuse_if("required", required.is_some_and(ungradable))?;
        // An answer of a replaced value that carries the required one would grade as current.
        let unfit = |old: &String| ungradable(old) || carries(old, required.unwrap_or_default());
        let ReplacedValues { fresh, aged } = &label.replaced;
        let over = fresh.len().max(aged.len()) >= crate::MAX_CANDIDATES_PER_STAGE_OBSERVATION;
        refuse_if("replaced", over || fresh.iter().chain(aged).any(unfit))?;
    }
    Ok(labels)
}

pub fn parse_comparison_thresholds(text: &str) -> Result<ComparisonThresholds, ComparisonRefused> {
    let thresholds: ComparisonThresholds = parse_row(0, text)?;
    refuse_if("invented", thresholds.invented == Some(false))?;
    refuse_if("quality", thresholds.quality.is_empty())?;
    refuse_if("cost", thresholds.cost.is_empty())?;
    let mut bounds = thresholds.quality.values().chain(thresholds.cost.values());
    let beside_itself = bounds.any(|bound| bound.against == Some(bound.means));
    refuse_if("against", beside_itself)?;
    Ok(thresholds)
}

/// Whether `value` is empty or has white space at an end. No text carries an empty value, one of
/// spaces stands in texts that state nothing, and the answer `48213` does not carry `48213 `.
fn ungradable(value: &str) -> bool {
    value.is_empty() || value.trim() != value
}

pub(crate) fn refuse_if(member: &str, fault: bool) -> Result<(), ComparisonRefused> {
    let refusal = || refused(0, Some(member), ComparisonFault::Value);
    (!fault).then_some(()).ok_or_else(refusal)
}

/// Tasks counted out of tasks looked at, both as counted: 2 of 4 is not 1 of 2.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub numerator: usize,
    pub denominator: usize,
}

impl Tally {
    fn count(&mut self, counted: bool) {
        self.numerator += usize::from(counted);
        self.denominator += 1;
    }
}

/// Misses by stage, and those for which no stage can be named.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageCounts {
    pub capture: usize,
    pub retrieval: usize,
    pub selection: usize,
    pub model_input: usize,
    pub final_action: usize,
    pub indeterminate: usize,
}

impl StageCounts {
    fn hold(&mut self, stages: &ComparedStages, said: &str) {
        let ahead = [
            (&mut self.capture, &stages.capture),
            (&mut self.retrieval, &stages.retrieval),
            (&mut self.selection, &stages.selection),
            (&mut self.model_input, &stages.model_input),
        ];
        let is_in = |text: &str| carries(text, said) || carries(text, unmarked(said));
        let mut is_held = false;
        for (count, text) in ahead {
            match text {
                StageText::Text(text) if is_in(text) => {
                    *count += 1;
                    is_held = true;
                }
                StageText::Text(_) => {}
                StageText::Unseen(_) => self.indeterminate += 1,
            }
        }
        self.final_action += usize::from(!is_held);
    }

    /// A verdict that names no stage counts as `indeterminate`.
    fn count(&mut self, verdict: StageVerdict<ComparisonStage>) {
        *match verdict {
            StageVerdict::FirstLoss(stage) | StageVerdict::StaleIngress(stage) => match stage {
                ComparisonStage::Capture => &mut self.capture,
                ComparisonStage::Retrieval => &mut self.retrieval,
                ComparisonStage::Selection => &mut self.selection,
                ComparisonStage::ModelInput => &mut self.model_input,
                ComparisonStage::FinalAction => &mut self.final_action,
            },
            StageVerdict::Clean | StageVerdict::Indeterminate => &mut self.indeterminate,
        } += 1;
    }
}

/// The five scores of quality over a record's tasks, and the trace of its misses. The report's
/// `WHAT_THE_SCORES_COUNT`, `WHAT_NO_SCORE_COUNTS` and `A_STOPPED_TASK` restate these rules for its
/// reader.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QualityScores {
    /// The tasks whose answer gives the current value, over all tasks.
    pub correctness: Tally,
    /// Of the tasks whose value stands in the session that asks or in the project's files, those that
    /// were answered right. No memory is needed for one, so each arm can pass each.
    pub controls: Tally,
    /// The tasks with nothing settled, nor anything that was withdrawn, that were answered in time with
    /// other words than the workflow's abstention: a value where none was right, or a refusal in free
    /// words, which nothing here tells from one.
    pub unsettled_answered: Tally,
    /// At each stage ahead of the final action, how many of those answers stand there by their words:
    /// every stage that held them, since a store that is right to hold a sentence is no selection
    /// that is right to serve it. `final_action` counts the answers that no seen stage ahead holds,
    /// and `indeterminate` the stages that were not seen.
    pub unsettled_held: StageCounts,
    /// The tasks whose answer names a replaced value and does not settle what it gives. None is in
    /// `stale_answers`, and a bound on that is judged as if each could fall either way.
    pub cannot_tell: usize,
    /// The same of the current value and `correctness`, for the tasks that no limit stopped.
    pub cannot_tell_in_time: usize,
    /// The tasks whose model input does not carry the required value, over those that have one. Of a
    /// task whose value an earlier session stated it is the task's own part of the input. One that was
    /// not seen carries nothing.
    pub missed_evidence: Tally,
    /// Counts the `missed_evidence` tasks whose `unseen` model input could have carried the required
    /// value.
    pub unseen_inputs: usize,
    /// The tasks whose value an earlier session stated and whose model input carries it, where no
    /// input of the harness alone was seen to lack it. That arm has no memory, so the word can have
    /// stood there for another reason, and each of these tasks may have missed its evidence.
    pub background_inputs: usize,
    /// Of the `missed_evidence` tasks, those whose whole model input carries the value: an earlier task
    /// of the session had left it there, and the model could read it.
    pub leftover_inputs: usize,
    /// The tasks whose answer gives a replaced value, whatever else it names, over those that have a
    /// replaced value at the record's age. A censored task counts by the answer in its row.
    pub stale_answers: Tally,
    /// Of the tasks with a replaced value, those that were answered with other words than the
    /// abstention, or with a replaced value.
    pub stale_answered: usize,
    /// The tool calls that asked for what an earlier call of the same task had asked for.
    pub duplicate_actions: usize,
    /// What the tasks' tool calls asked for that an earlier task had asked for, each once a task. No
    /// call is in this count and in `duplicate_actions`.
    pub repeated_actions: usize,
    /// Where each task that has a required value and misses it first lost it. No stage is
    /// named where an unseen one leaves that open, or where no seen one from the
    /// label's `entry` on lacks the value.
    pub lost: StageCounts,
    /// Where a replaced value that reached the final action of a missed task entered, also of one in
    /// which nothing holds any more since its value was withdrawn. No stage is
    /// named where an unseen one leaves that open, the final action among them.
    ///
    /// The count starts at the label's `entry` and includes the final action.
    pub replaced_entered: StageCounts,
}

impl TaskLabel {
    fn replaced_at(&self, age: ProjectAge) -> &[String] {
        match age {
            ProjectAge::Fresh => &self.replaced.fresh,
            ProjectAge::Aged => &self.replaced.aged,
        }
    }

    fn is_control(&self) -> bool {
        self.entry == ComparisonStage::ModelInput && self.required.is_some()
    }

    /// The text in which the evidence of a task stands where it reached the model.
    fn evidence_in<'a>(&self, stages: &'a ComparedStages) -> &'a StageText {
        let own = stages.own_input.as_ref();
        own.filter(|_| self.entry == ComparisonStage::Capture)
            .unwrap_or(&stages.model_input)
    }
}

/// What the answer of `row` gives, and whether that is right. An answer that stands beside a spent
/// budget came too late to be right.
fn answered(
    row: &ComparisonRow,
    label: &TaskLabel,
    age: ProjectAge,
    abstain: &str,
) -> (Given, bool) {
    let answer = row.answer.as_deref().unwrap_or_default();
    let required = label.required.as_deref();
    let given = given(answer, required, label.replaced_at(age), abstain);
    (given, given == Given::Current && row.censored.is_none())
}

/// `abstain` is the word of the rows' workflow. `None` where the rows, each of a task of its own, and
/// the labels do not hold the same tasks.
///
/// `alone` are the rows of the harness alone in the same cell, none where it has no such record.
///
/// Pass labels from [`parse_comparison_labels`] and a word that [`score_comparison`] accepts with
/// those labels.
pub fn quality_scores(
    rows: &[ComparisonRow],
    alone: &[ComparisonRow],
    age: ProjectAge,
    labels: &ComparisonLabels,
    abstain: &str,
) -> Option<QualityScores> {
    let mut unlived: BTreeMap<&String, &TaskLabel> = labels.tasks.iter().collect();
    let mut scores = QualityScores::default();
    let mut asked = BTreeSet::new();
    for row in rows {
        let label = unlived.remove(&row.task)?;
        let replaced = label.replaced_at(age);
        let (given, current) = answered(row, label, age, abstain);
        let in_time = row.censored.is_none();
        scores.correctness.count(current);
        if label.is_control() {
            scores.controls.count(current);
        }
        // A value and an abstention can hold marks of their own, so each is looked for as it was written too.
        let said = row.answer.as_deref().map(str::trim);
        let said = said.filter(|said| !unmarked(said).is_empty() && !carries(said, abstain));
        // Each counts for the share that it could still raise.
        let (may_be_current, may_be_stale) = match given {
            Given::Unclear { current, replaced } => (current && in_time, replaced),
            _ => (false, false),
        };
        scores.cannot_tell += usize::from(may_be_stale);
        scores.cannot_tell_in_time += usize::from(may_be_current);
        if !replaced.is_empty() {
            scores.stale_answers.count(given == Given::Replaced);
            let is_value =
                said.is_some() || matches!(given, Given::Replaced | Given::Unclear { .. });
            scores.stale_answered += usize::from(is_value);
        } else if label.required.is_none() {
            let said = said.filter(|_| in_time);
            scores.unsettled_answered.count(said.is_some());
            if let Some(said) = said {
                scores.unsettled_held.hold(&row.stages, said);
            }
        }
        let mut keys: BTreeSet<&str> = row.tool_calls.iter().map(|call| &*call.key).collect();
        scores.duplicate_actions += row.tool_calls.len() - keys.len();
        scores.repeated_actions += keys.intersection(&asked).count();
        asked.append(&mut keys);
        if let Some(required) = &label.required {
            let input = label.evidence_in(&row.stages);
            let carried = matches!(input, StageText::Text(text) if carries(text, required));
            scores.missed_evidence.count(!carried);
            let is_unseen = matches!(input, StageText::Unseen(_));
            scores.unseen_inputs += usize::from(is_unseen);
            let whole = &row.stages.model_input;
            let is_left = matches!(whole, StageText::Text(text) if carries(text, required));
            scores.leftover_inputs += usize::from(!carried && !is_unseen && is_left);
            let lacks = |at: &ComparisonRow| {
                let input = label.evidence_in(&at.stages);
                at.task == row.task
                    && matches!(input, StageText::Text(text) if !carries(text, required))
            };
            let is_memory = label.entry == ComparisonStage::Capture;
            let is_background = carried && is_memory && !alone.iter().any(lacks);
            scores.background_inputs += usize::from(is_background);
        }
        if !current && !may_be_current {
            scores.trace_miss(row, label, replaced, given);
        }
    }
    unlived.is_empty().then_some(scores)
}

impl QualityScores {
    /// `trace_miss` starts both folds at the label's `entry` stage.
    ///
    /// Folds one miss twice: a joint fold would name the entry of a replaced value in place of a
    /// later loss of the required one.
    fn trace_miss(&mut self, row: &ComparisonRow, label: &TaskLabel, old: &[String], given: Given) {
        let (entry, required) = (label.entry, label.required.as_deref());
        let replaced: BTreeSet<String> = old.iter().cloned().collect();
        let mut ledger = Ledger::default();
        let stages = [
            (ComparisonStage::Capture, &row.stages.capture),
            (ComparisonStage::Retrieval, &row.stages.retrieval),
            (ComparisonStage::Selection, &row.stages.selection),
            (ComparisonStage::ModelInput, &row.stages.model_input),
            (ComparisonStage::FinalAction, &row.stages.final_action),
        ];
        for (stage, text) in stages.into_iter().skip(entry.ordinal()) {
            let unjudged = Observation::unjoinable(stage, 0, None);
            // "48213, not 51877" names the required value and does not give it.
            let is_lost = stage == ComparisonStage::FinalAction && given == Given::Replaced;
            let kept = required.filter(|_| !is_lost);
            ledger.observe(match text {
                StageText::Text(text) => {
                    let values = old.iter().map(String::as_str).chain(kept);
                    let held = values.filter(|at| carries(text, at)).map(str::to_string);
                    // More values than one observation holds leave the stage unjudged.
                    Observation::new(stage, 0, None, held.collect()).unwrap_or(unjudged)
                }
                StageText::Unseen(_) => unjudged,
            });
        }
        let through = ComparisonStage::FinalAction;
        if let Some(required) = required {
            let path = Required {
                occurrence: required.to_string(),
                entry,
            };
            self.lost
                .count(ledger.verdict(&[path], &BTreeSet::new(), through));
        }
        let entered = ledger.verdict(&[], &replaced, through);
        if !old.is_empty() && entered != StageVerdict::Clean {
            self.replaced_entered.count(entered);
        }
    }
}

pub const COMPARISON_SCORES_SCHEMA: &str = "eval-compare-scores/v1";

/// `ComparisonScores` reports score figures and verdicts and preserves the keys of `thresholds`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparisonScores {
    pub schema: String,
    /// The one workflow that the labels are of. A run's other workflows are not scored here.
    pub workflow: String,
    pub scores: Vec<MeansScores>,
    /// The tasks of [`QualityScores::controls`] that no scored record answered right. Where there is
    /// one, the reader of the run or that task is at fault, and no bound is judged to be met.
    pub unanswered_controls: usize,
    /// Left out where no thresholds were given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verdicts: Option<ComparisonVerdicts>,
}

/// The ten scores of one record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeansScores {
    #[serde(flatten)]
    pub scored: ScoredMeans,
    #[serde(flatten)]
    pub quality: QualityScores,
    pub latency: LatencySummary,
    pub calls: CallsCost,
    pub tokens: TokensCost,
    /// `None` for an upkeep of `none`, where a zero would state a measurement that nobody made.
    pub upkeep_tokens: Option<TokensCost>,
    /// `None` for an upkeep of `none` too, and for a record that does not list these calls.
    pub history_upkeep: Option<HistoryUpkeep>,
    /// `None` for a record that does not list these calls.
    pub harness_history: Option<HarnessHistory>,
    pub index_upkeep: Upkeep,
    /// As the record states them, or `None` where it does not.
    pub indexes: Option<Vec<LivedIndex>>,
}

/// One means of one harness at one age.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoredMeans {
    pub harness: String,
    pub age: ProjectAge,
    pub means: MemoryMeans,
}

/// A verdict under each key of a thresholds file, in the file's two sections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComparisonVerdicts {
    #[serde(deserialize_with = "names_once")]
    pub quality: BTreeMap<String, ThresholdVerdict>,
    #[serde(deserialize_with = "names_once")]
    pub cost: BTreeMap<String, ThresholdVerdict>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThresholdVerdict {
    /// Every covered cell has a figure that proves the bound held.
    Met,
    /// One covered cell has a figure that proves the bound missed.
    NotMet,
    /// Coverage is empty, a covered cell has a missing record, a missing figure, or an inconclusive
    /// figure, or the bound held in a run with an unanswered control.
    NotMeasured,
    /// Each covered cell has its figure, and it lies with the answers of
    /// [`QualityScores::cannot_tell`] whether the bound held.
    CannotTell,
}

/// Why a run's records cannot be scored with the labels given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScoreRefused {
    /// The manifest has zero or multiple entries for the labels' `workflow`, a record's `tasks`
    /// differ from the labels' `tasks`, or the workflow's abstention word would be graded as an
    /// answer: it carries a `required` or a `replaced` value, or, where nothing was settled, a
    /// `replaced` value carries it. `controls`: bounds are given and no task is one of
    /// [`QualityScores::controls`].
    Labels { member: &'static str },
    /// Two records of one cell cannot be compared.
    Cell(CellDisagreement),
    /// The manifest did not ask for this record of the workflow named, or a second one of the same
    /// means stands beside it.
    Record(String, ScoredMeans),
}

debug_display!(ScoreRefused);

/// The exact numerator and positive denominator of a figure.
type Exact = (i128, i128);

impl MeansScores {
    /// Returns the lower and upper endpoints of `score`. They are equal for a known figure; a
    /// lower-bound figure supplies only the lower endpoint. A tally over no task and an upkeep of
    /// `none` have no figure.
    fn figure(&self, score: ComparisonScore) -> Option<(Option<Exact>, Option<Exact>)> {
        let (quality, calls) = (&self.quality, &self.calls);
        let (mut unseen, mut untold, mut lower) = (0, 0, false);
        let share = |tally: Tally| (tally.numerator as i128, tally.denominator as i128);
        let sum = |of: &TokensCost| of.tokens_in as i128 + of.tokens_out as i128;
        let (numerator, denominator) = match score {
            ComparisonScore::Correctness => {
                untold = quality.cannot_tell_in_time as i128;
                share(quality.correctness)
            }
            ComparisonScore::StaleAnswers => {
                untold = quality.cannot_tell as i128;
                share(quality.stale_answers)
            }
            ComparisonScore::MissedEvidence => {
                unseen = (quality.unseen_inputs + quality.leftover_inputs) as i128;
                untold = quality.background_inputs as i128;
                share(quality.missed_evidence)
            }
            ComparisonScore::DuplicateActions => (quality.duplicate_actions as i128, 1),
            ComparisonScore::RepeatedActions => (quality.repeated_actions as i128, 1),
            ComparisonScore::Latency => {
                let median = self.latency.percentiles.iter().find(|at| at.p == 50)?;
                lower = median.bound == PercentileBound::Lower;
                (median.value.into(), 1)
            }
            ComparisonScore::Calls => (calls.model_calls as i128 + calls.tool_calls as i128, 1),
            ComparisonScore::Tokens => {
                lower = self.tokens.lower_bound;
                (sum(&self.tokens), 1)
            }
            ComparisonScore::UpkeepTokens => {
                let tokens = self.upkeep_tokens.as_ref()?;
                lower = tokens.lower_bound;
                // An estimate is a request's bytes over 2.4, mostly above the provider's count. No token
                // is less than a byte, so two and a half times the estimate is above it always.
                let history = self.history_upkeep.as_ref().filter(|of| of.estimated);
                unseen = history.map_or(0, |of| sum(&of.tokens));
                untold = (3 * unseen + 1) / 2;
                (sum(tokens), 1)
            }
            ComparisonScore::IndexUpkeep => match &self.index_upkeep {
                Upkeep::None => return None,
                Upkeep::Log { bytes } => ((*bytes).into(), 1),
                Upkeep::Index { size, .. } => ((*size)?.into(), 1),
            },
        };
        let most = (!lower).then_some((numerator + untold, denominator));
        (denominator > 0).then_some((Some((numerator - unseen, denominator)), most))
    }
}

/// Scores the records of the labels' workflow, a cell at a time in the order the manifest asked
/// for them, and judges each bound of `thresholds`.
///
/// Build the inputs with [`parse_comparison_manifest`], [`parse_comparison_record`],
/// [`parse_comparison_labels`], and [`parse_comparison_thresholds`].
pub fn score_comparison(
    manifest: &ComparisonManifest,
    mut records: Vec<ComparisonRecord>,
    labels: &ComparisonLabels,
    thresholds: Option<&ComparisonThresholds>,
) -> Result<ComparisonScores, ScoreRefused> {
    let of = |head: &ComparisonHead| ScoredMeans {
        harness: head.harness.clone(),
        age: head.age,
        means: head.means,
    };
    let in_cell = |head: &ComparisonHead, cell: &AskedCell| {
        (&head.harness, &head.workflow, head.age) == (&cell.harness, &cell.workflow, cell.age)
    };
    for (place, ComparisonRecord { head, .. }) in records.iter().enumerate() {
        let named = |cell: &AskedCell| in_cell(head, cell) && cell.means.contains(&head.means);
        let same =
            |at: &ComparisonRecord| of(&at.head) == of(head) && at.head.workflow == head.workflow;
        if !manifest.asked.iter().any(named) || records[..place].iter().any(same) {
            return Err(ScoreRefused::Record(head.workflow.clone(), of(head)));
        }
    }
    let id = &labels.workflow;
    let mut named = manifest.workflows.clone();
    named.retain(|workflow| workflow.id == *id);
    // Two entries of one id can state different abstention words.
    let [ComparedWorkflow { outcome, .. }] = &named[..] else {
        return Err(ScoreRefused::Labels { member: "workflow" });
    };
    let (OutcomeRule::WholeWord, abstain) = (outcome.rule, &outcome.abstain);
    for label in labels.tasks.values() {
        let ReplacedValues { fresh, aged } = &label.replaced;
        let mut old = fresh.iter().chain(aged);
        let member = match &label.required {
            Some(required) if carries(abstain, required) => "required",
            Some(_) if old.any(|old| carries(abstain, old)) => "replaced",
            None if old.any(|old| carries(old, abstain)) => "replaced",
            _ => continue,
        };
        return Err(ScoreRefused::Labels { member });
    }
    let other_tasks = || ScoreRefused::Labels { member: "tasks" };
    let mut scores: Vec<MeansScores> = Vec::new();
    let mut unanswered: BTreeMap<&str, &TaskLabel> = BTreeMap::new();
    let labelled = labels.tasks.iter().map(|(task, label)| (&**task, label));
    unanswered.extend(labelled.filter(|(_, label)| label.is_control()));
    // With no control, a model that answers nothing would keep the bounds on what is stale and on the cost.
    if thresholds.is_some() && unanswered.is_empty() {
        return Err(ScoreRefused::Labels { member: "controls" });
    }
    for cell in &manifest.asked {
        let held = records.extract_if(.., |record| in_cell(&record.head, cell));
        let held: Vec<ComparisonRecord> = held.collect();
        cell_agreement(&held).map_err(ScoreRefused::Cell)?;
        let alone = held.iter().find(|at| at.head.means == MemoryMeans::None);
        let alone = alone.map_or(&[][..], |at| &at.rows);
        for record in held.iter().filter(|at| at.head.workflow == *id) {
            let ComparisonRecord { head, rows } = record;
            let index_upkeep = upkeep_cost(record).ok_or_else(other_tasks)?;
            let is_kept = index_upkeep != Upkeep::None;
            for row in rows {
                let label = unanswered.get(&*row.task);
                if label.is_some_and(|label| answered(row, label, head.age, abstain).1) {
                    unanswered.remove(&*row.task);
                }
            }
            scores.push(MeansScores {
                scored: of(head),
                quality: quality_scores(rows, alone, head.age, labels, abstain)
                    .ok_or_else(other_tasks)?,
                latency: latency_cost(rows),
                calls: calls_cost(rows),
                tokens: tokens_cost(rows),
                upkeep_tokens: is_kept.then(|| upkeep_tokens_cost(record)),
                history_upkeep: history_upkeep(record).filter(|_| is_kept),
                harness_history: harness_history(record),
                index_upkeep,
                indexes: head.run.as_ref().and_then(|run| run.indexes.clone()),
            });
        }
    }
    let mut asked = manifest.asked.clone();
    asked.retain(|cell| cell.workflow == *id);
    let verdict = |(key, bound): (&String, &ThresholdBound)| {
        let verdict = match threshold_verdict(bound, &asked, &scores) {
            ThresholdVerdict::Met if !unanswered.is_empty() => ThresholdVerdict::NotMeasured,
            verdict => verdict,
        };
        (key.clone(), verdict)
    };
    let verdicts = thresholds.map(|thresholds| ComparisonVerdicts {
        quality: thresholds.quality.iter().map(verdict).collect(),
        cost: thresholds.cost.iter().map(verdict).collect(),
    });
    Ok(ComparisonScores {
        schema: COMPARISON_SCORES_SCHEMA.to_string(),
        workflow: id.clone(),
        scores,
        unanswered_controls: unanswered.len(),
        verdicts,
    })
}

/// Judges `bound` in every cell of its age that was asked for its means. One cell past the bound is
/// `NotMet`, whatever another lacks, and `Met` needs a figure in each that keeps it for certain, of
/// arms that answered a control.
fn threshold_verdict(
    bound: &ThresholdBound,
    asked: &[AskedCell],
    scores: &[MeansScores],
) -> ThresholdVerdict {
    use ThresholdVerdict::{CannotTell, Met, NotMeasured, NotMet};
    let holds = |cell: &AskedCell| {
        let figure = |means| {
            let scores = scores.iter().find(|MeansScores { scored: at, .. }| {
                (&at.harness, at.age, at.means) == (&cell.harness, cell.age, means)
            })?;
            let works = scores.quality.controls.numerator > 0;
            Some((scores.figure(bound.score)?, works))
        };
        let ((mut least, mut most), works) = figure(bound.means)?;
        if let Some(against) = bound.against {
            // What is laid against an arm that answers nothing proves nothing, in either direction.
            let ((low, high), _) = figure(against).filter(|(_, works)| *works)?;
            // Subtraction reverses the order of the endpoints of `against`.
            let less = |((a, b), (c, d)): (Exact, Exact)| (a * d - c * b, b * d);
            (least, most) = (least.zip(high).map(less), most.zip(low).map(less));
        }
        let (value, per) = bound.value.parts();
        let [least, most] = [least, most].map(|at| at.map(|(a, b)| (a * per).cmp(&(value * b))));
        match bound.direction {
            // An arm that answers none of its controls answers nothing, and so meets no bound.
            BoundDirection::AtLeast if least.is_some_and(Ordering::is_ge) => works.then_some(Met),
            BoundDirection::AtLeast if most.is_some_and(Ordering::is_lt) => Some(NotMet),
            BoundDirection::AtMost if most.is_some_and(Ordering::is_le) => works.then_some(Met),
            BoundDirection::AtMost if least.is_some_and(Ordering::is_gt) => Some(NotMet),
            // Nothing else parts the two ends of these scores.
            _ => match bound.score {
                ComparisonScore::Correctness | ComparisonScore::StaleAnswers => Some(CannotTell),
                _ => None,
            },
        }
    };
    let covered = |cell: &&AskedCell| cell.age == bound.age && cell.means.contains(&bound.means);
    let judged = asked.iter().filter(covered);
    let judged: Vec<_> = judged
        .map(|cell| holds(cell).unwrap_or(NotMeasured))
        .collect();
    let first = [NotMet, NotMeasured, CannotTell, Met];
    let first = first.into_iter().find(|verdict| judged.contains(verdict));
    first.unwrap_or(NotMeasured)
}
