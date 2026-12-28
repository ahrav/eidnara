//! The files a comparison run leaves and the four scores of cost read from them. A manifest
//! states what the run was asked to do; a record holds one harness with one memory means on one
//! workflow at one project age, as a head line and then a line a task. The readers take a file's
//! text, and a refusal names the row and the member and repeats no value.

use std::collections::BTreeSet;
use std::mem::discriminant;
use std::slice;

use context_core::canonical_json::is_lower_hex;
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::campaign::TaskBudgets;
use crate::censoring::{Attempt, LatencySummary};
use crate::census::Reachability;
use crate::growth::StoreBytes;
use crate::identity::BinaryDigest;
use crate::ledger::{Stage, StageKind};
use crate::statistics::CensorReason;

/// A working value: no run has yet shown how long a row grows.
/// [`parse_comparison_record`] applies this limit to each line; [`parse_comparison_manifest`]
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
    pub build: BinaryDigest,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_revision: Option<String>,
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
}

/// A cell the run was asked for, with the means to compare in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskedCell {
    pub harness: String,
    pub workflow: String,
    pub age: ProjectAge,
    pub means: Vec<MemoryMeans>,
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
    /// The count of rows that follow, so that a file cut short is refused.
    pub tasks: usize,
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

/// `row` counts a record's lines from its head, which is row 0, so row n is the n-th task; a
/// manifest is row 0. `member` is `None` where no single member is at fault.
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
    let text = String::deserialize(deserializer)?;
    is_lower_hex(&text, 64)
        .then_some(text)
        .ok_or_else(|| D::Error::custom("not a lower-hex SHA-256 digest"))
}

/// [`parse_comparison_manifest`] enforces the byte limit and performs the write-back check.
pub fn parse_comparison_manifest(text: &str) -> Result<ComparisonManifest, ComparisonRefused> {
    parse_row(0, text)
}

/// [`parse_comparison_record`] rejects each line over [`MAX_COMPARISON_LINE_BYTES`] before parsing
/// it. It rejects a count of rows other than the head's `tasks`, a repeated `task`, an `elapsed_ms`
/// other than the head's hard deadline on a row that this deadline censored, an `upkeep` of another
/// kind than the means or the rows before have, a falling `processor_ms`, and a `product_calls`
/// that is not the count of the row's `model_calls` with the owner `product`.
pub fn parse_comparison_record(text: &str) -> Result<ComparisonRecord, ComparisonRefused> {
    let mut lines = text.split_terminator('\n');
    let head: ComparisonHead = parse_row(0, lines.next().unwrap_or_default())?;
    let deadline_ms = head.fixed.budget.task_budgets.hard_deadline_ms;
    let mut tasks = BTreeSet::new();
    let mut rows: Vec<ComparisonRow> = Vec::new();
    // The first row past the head's count is enough to refuse the record.
    for (index, line) in lines.enumerate().take(head.tasks.saturating_add(1)) {
        let row: ComparisonRow = parse_row(index + 1, line)?;
        let before = &rows.last().unwrap_or(&row).upkeep;
        let at_deadline = row.censored == Some(CensorReason::HardDeadlineMs);
        let falls = matches!(
            (before, &row.upkeep),
            (Upkeep::Index { processor_ms: earlier, .. }, Upkeep::Index { processor_ms, .. })
                if processor_ms < earlier
        );
        let fits = match head.means {
            MemoryMeans::None => row.upkeep == Upkeep::None,
            MemoryMeans::Keyed => matches!(row.upkeep, Upkeep::Log { .. }),
            MemoryMeans::Eidnara => matches!(row.upkeep, Upkeep::Index { .. }),
            MemoryMeans::EidnaraOff => discriminant(before) == discriminant(&row.upkeep),
        };
        let listed = calls_of(slice::from_ref(&row), CallOwner::Product).count() as u64;
        let miscounted =
            matches!(row.upkeep, Upkeep::Index { product_calls, .. } if product_calls != listed);
        let faults = [
            ("task", !tasks.insert(row.task.clone())),
            ("elapsed_ms", at_deadline && row.elapsed_ms != deadline_ms),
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

fn refused(row: usize, member: Option<&str>, fault: ComparisonFault) -> ComparisonRefused {
    ComparisonRefused {
        row,
        member: member.map(str::to_string),
        fault,
    }
}

fn parse_row<T: DeserializeOwned + Serialize>(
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

fn prompts(record: &ComparisonRecord) -> BTreeSet<(&str, &str)> {
    let rows = record.rows.iter();
    rows.map(|row| (&*row.task, &*row.prompt_digest)).collect()
}

/// Whether the records of one cell (a harness, a workflow and an age) can be compared: they hold
/// the five fixed inputs equal and were asked each task in the same words. Of a digest's input
/// the digest is compared alone, so a record that also states the value agrees with one that
/// does not.
pub fn cell_agreement(records: &[ComparisonRecord]) -> Result<(), CellDisagreement> {
    let Some((first, others)) = records.split_first() else {
        return Ok(());
    };
    for other in others {
        let (a, b) = (&first.head.fixed, &other.head.fixed);
        let members = [
            ("harness", first.head.harness == other.head.harness),
            ("workflow", first.head.workflow == other.head.workflow),
            ("age", first.head.age == other.head.age),
            ("time", a.time.digest == b.time.digest),
            ("permissions", a.permissions.digest == b.permissions.digest),
            ("evidence", a.evidence.digest == b.evidence.digest),
            ("model", a.model.digest == b.model.digest),
            ("budget", a.budget == b.budget),
        ];
        if let Some((member, _)) = members.into_iter().find(|(_, same)| !same) {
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

fn calls_of(rows: &[ComparisonRow], owner: CallOwner) -> impl Iterator<Item = &ComparedModelCall> {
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
    tokens_of(rows, CallOwner::Harness)
}

/// What the product's own calls read and wrote, summed as [`tokens_cost`] sums the harness's.
/// [`upkeep_cost`] counts those calls; a count prices a call that read two hundred thousand
/// tokens as one that read two hundred.
pub fn upkeep_tokens_cost(rows: &[ComparisonRow]) -> TokensCost {
    tokens_of(rows, CallOwner::Product)
}

fn tokens_of(rows: &[ComparisonRow], owner: CallOwner) -> TokensCost {
    let (mut tokens_in, mut tokens_out, mut lower_bound) = (0_u64, 0, false);
    let mut add = |sum: &mut u64, figure: Option<u64>| {
        let total = figure.and_then(|figure| sum.checked_add(figure));
        lower_bound |= total.is_none();
        *sum = sum.saturating_add(figure.unwrap_or_default());
    };
    for call in calls_of(rows, owner) {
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

/// What the means cost to keep over `rows`, in the order they were lived: the last row's
/// readings, each of which stands for the rows before it too, and the sum of the product's
/// calls. `None` where there is no row to read.
/// The rows are ones that [`parse_comparison_record`] has read: it holds each `product_calls` to
/// the calls listed, and a call of the product in a row of another kind is in no score.
/// The `product_calls` sum saturates at `u64::MAX` on overflow, yielding a lower bound.
pub fn upkeep_cost(rows: &[ComparisonRow]) -> Option<Upkeep> {
    let mut last = rows.last()?.upkeep.clone();
    if let Upkeep::Index { product_calls, .. } = &mut last {
        *product_calls = rows.iter().fold(0, |sum, row| match row.upkeep {
            Upkeep::Index { product_calls, .. } => product_calls.saturating_add(sum),
            Upkeep::None | Upkeep::Log { .. } => sum,
        });
    }
    Some(last)
}
