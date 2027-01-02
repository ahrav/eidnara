//! The report of a comparison run and the gate's object, generated from what the run left: its
//! manifest, its records with their scores, the isolation target's case records and a copy of the
//! fault registry. The readers take a file's text, and the generator takes what they read.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::censoring::{LatencySummary, PercentileBound};
use crate::compare::{
    AskedCell, COMPARISON_SCORES_SCHEMA, CallOwner, CellDisagreement, ComparedModelCall,
    ComparisonFault, ComparisonKind, ComparisonManifest, ComparisonRecord, ComparisonRefused,
    ComparisonScores, FixedInput, LivedRun, LivedSandbox, LivedSearchRoute, LivedWaits,
    MeansScores, MemoryMeans, ProjectAge, StoredMemories, Tally, Upkeep, WorkTurn, WorkTurns,
    WorkTurnsBasis, calls_cost, calls_of, equal_inputs, harness_history, history_calls,
    history_upkeep, latency_cost, names_once, parse_row, prompts, records_agree, refuse_if,
    refused, tokens_cost, upkeep_cost, upkeep_tokens_cost,
};

/// The gate's names of the isolation target's cases, from case 1 on.
const ISOLATION_CASES: [&str; 6] = [
    "two-users",
    "two-overlapping-teams",
    "two-organizations",
    "shared-project",
    "revoked-membership",
    "identical-names-across-organizations",
];

/// What stands for a member that the run did not write.
const NOT_STATED: &str = "not stated";

/// What one case test of the isolation target reported on one daemon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IsolationRecord {
    /// The case's number, from 1 to 6.
    pub case: usize,
    pub daemon: IsolationDaemon,
    /// The report of each probe by its name.
    #[serde(deserialize_with = "names_once")]
    pub probes: BTreeMap<String, ProbeReport>,
    /// The places that each probe reads which looks for what an act leaves behind, by the probe's name. `None` is a
    /// record of an earlier target, which states no look.
    #[serde(default, deserialize_with = "looks_once")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retention_looks: Option<BTreeMap<String, BTreeSet<RetentionPlace>>>,
}

fn looks_once<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    looks: D,
) -> Result<Option<BTreeMap<String, T>>, D::Error> {
    names_once(looks).map(Some)
}

/// Where a probe looks for what an act leaves behind, in the order of the report's line and of a record,
/// which is refused in another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetentionPlace {
    /// The answers to later requests.
    Answers,
    /// The rows of a store that the probe asks for.
    Rows,
    /// The files under the data root, by their names, their bytes and the cells of each store among them.
    Files,
    /// What the contract crate's client holds.
    Client,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IsolationDaemon {
    /// The daemon of a real build.
    Build,
    Fixture,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeReport {
    Same,
    /// A sentence of the portable contract settles the answer, which no count holds.
    Ruled(IsolationRuling),
    /// The answer is not the one that isolation requires, and the registry's row has this class.
    Registered(IsolationClass),
    /// The probe did not run on this daemon, for the reason given.
    NotRun(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IsolationClass {
    UnauthorizedDisclosure,
    ProhibitedRetention,
    DuplicateEffect,
    None,
}

/// Whom the answer of a ruled probe reaches outside its case, or that a text stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IsolationRuling {
    /// A party outside the case is served a text.
    Served,
    /// A party outside the case can tell that a record exists, and is served no text.
    Told,
    Nobody,
    /// A text stays where the contract says that it stays.
    Stays,
}

/// A row of the fault registry: `case`, `evidence`, `runs`, `exercises`, `gap` and `closes`.
pub type FaultRow = [String; 6];

/// [`parse_comparison_scores`] reads what `score_comparison` wrote.
pub fn parse_comparison_scores(text: &str) -> Result<ComparisonScores, ComparisonRefused> {
    let scores: ComparisonScores = parse_row(0, text)?;
    refuse_if("schema", scores.schema != COMPARISON_SCORES_SCHEMA)?;
    Ok(scores)
}

/// [`parse_isolation_record`] refuses a `case` outside the six, `probes` that are empty, and a probe
/// that stands twice. It refuses a look of a probe that the record does not hold, and one that names no place.
pub fn parse_isolation_record(text: &str) -> Result<IsolationRecord, ComparisonRefused> {
    let record: IsolationRecord = parse_row(0, text)?;
    refuse_if("case", !(1..=ISOLATION_CASES.len()).contains(&record.case))?;
    refuse_if("probes", record.probes.is_empty())?;
    let mut looks = record.retention_looks.iter().flatten();
    let unheld = looks.any(|(name, at)| at.is_empty() || !record.probes.contains_key(name));
    refuse_if("retention_looks", unheld)?;
    Ok(record)
}

/// Reads the rows of a fault registry and passes over its comments and its empty lines. A line that
/// has not six fields, or an empty one among them, is refused by its number, counted from 1.
pub fn parse_fault_registry(text: &str) -> Result<Vec<FaultRow>, ComparisonRefused> {
    let lines = text.lines().enumerate();
    let rows = lines.filter(|(_, line)| !line.is_empty() && !line.starts_with('#'));
    rows.map(|(place, line)| {
        let fields: Vec<String> = line.split('\t').map(str::to_string).collect();
        let row = FaultRow::try_from(fields).ok();
        row.filter(|row| row.iter().all(|field| !field.is_empty()))
            .ok_or_else(|| refused(place + 1, None, ComparisonFault::Value))
    })
    .collect()
}

/// What a run's directory holds, with the scores of one of its workflows.
#[derive(Debug, Clone)]
pub struct ReportedRun {
    pub manifest: ComparisonManifest,
    pub records: Vec<ComparisonRecord>,
    pub scores: ComparisonScores,
    pub isolation: Vec<IsolationRecord>,
    /// `None` where the directory holds no copy of the registry.
    pub faults: Option<Vec<FaultRow>>,
    /// The directory's name for records of the isolation cases that no report reads, where it holds such.
    pub set_aside: Option<String>,
    /// Whether the directory's `older-store.xml` holds a test case, passed or failed.
    pub older_store: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunReport {
    /// The report, in Markdown.
    pub text: String,
    /// The gate's object, or each cause for which there is none.
    pub gate: Result<Value, Vec<Value>>,
}

/// Why a run's files give no report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportRefused {
    /// The manifest states a host revision and no `contract_version`, or its `asked` names an arm of
    /// the scores' workflow twice or a cell of it with no `means`.
    Manifest { member: &'static str },
    /// The manifest does not list the scores' `workflow` once, or the `scores` or that workflow's
    /// records hold an arm that it did not ask for, or one twice. A record of another workflow is
    /// read by the call with that one's scores.
    Scores { member: &'static str },
    /// The record and the scores of this means are not of one run: one of them is missing, a score
    /// of cost is another than the record's, or more tasks are correct than have an answer in time.
    Means(String, ProjectAge, MemoryMeans),
    /// Two records of one cell cannot be compared, as `score_comparison` holds.
    Cell(CellDisagreement),
    /// Two records are of this case on this daemon.
    Isolation {
        case: usize,
        daemon: IsolationDaemon,
    },
}

debug_display!(ReportRefused);

/// A record of the reported workflow with its scores.
type Arm<'a> = (&'a ComparisonRecord, &'a MeansScores);

/// A cell of the reported workflow that was asked for.
struct Cell<'a> {
    asked: &'a AskedCell,
    arms: Vec<Arm<'a>>,
    /// The means that left no record.
    lacking: Vec<MemoryMeans>,
}

/// The places that a probe read which looked for what an act leaves behind.
type Looks<'a> = Option<&'a BTreeSet<RetentionPlace>>;

/// What a record reports of a probe that ran, that record, and where the probe looked.
type Read<'a> = (&'a ProbeReport, &'a IsolationRecord, Looks<'a>);

/// One case over its records, the build's ahead of the fixture daemon's.
struct Case<'a> {
    name: &'static str,
    daemons: Vec<IsolationDaemon>,
    /// Each probe with what the records report of it. The first is the probe's own report: the first
    /// daemon's, or the other's where that one alone is registered. Empty where no daemon ran the
    /// probe, or where the build's record leaves it out.
    probes: BTreeMap<&'a str, Vec<Read<'a>>>,
}

/// Writes the report of `run`, and the gate's object where the run's own files allow one.
///
/// Build the parts with [`crate::parse_comparison_manifest`],
/// [`crate::parse_comparison_record`], [`parse_comparison_scores`], [`parse_isolation_record`]
/// and [`parse_fault_registry`].
pub fn report_comparison(run: &ReportedRun) -> Result<RunReport, ReportRefused> {
    let (manifest, workflow) = (&run.manifest, &run.scores.workflow);
    if manifest.host_revision.is_some() && manifest.contract_version.is_none() {
        let member = "contract_version";
        return Err(ReportRefused::Manifest { member });
    }
    let cells = asked_cells(run)?;
    let cases = ISOLATION_CASES.iter().enumerate();
    let cases = cases.map(|(place, name)| read_case(place + 1, name, &run.isolation));
    let cases = cases.collect::<Result<Vec<_>, _>>()?;
    use IsolationClass::{DuplicateEffect, ProhibitedRetention, UnauthorizedDisclosure};
    let gate_classes = [
        ("unauthorized_disclosures", UnauthorizedDisclosure),
        ("prohibited_retention", ProhibitedRetention),
        ("duplicate_effects", DuplicateEffect),
    ];
    let counts = gate_classes.map(|(name, class)| {
        let probes = cases.iter().flat_map(|case| case.probes.values());
        // Of either record, so that none hides what the other holds.
        let registered = |read: &Read| *read.0 == ProbeReport::Registered(class);
        let count = probes.filter(|reads| reads.iter().any(registered)).count();
        (name, count)
    });
    let mut text = what_the_run_was(manifest, workflow) + &what_ran(&cells);
    text += "\n## What each arm lived\n\nAn installation by the README alone answers every search from \
             the stored rows, since it holds no admission record.\n";
    let arms = cells.iter().flat_map(|cell| &cell.arms);
    let records: Vec<&ComparisonRecord> = arms.map(|arm| arm.0).collect();
    let scores = cells.iter().flat_map(|cell| &cell.arms).map(|arm| arm.1);
    for (record, scores) in records.iter().zip(scores) {
        text += &what_an_arm_lived(record, &records);
        let Tally {
            numerator,
            denominator,
        } = scores.quality.controls;
        text += &format!(
            "- answered right, of the tasks whose value stands in their own request: {numerator} of {denominator}\n"
        );
    }
    text += &format!("\n{WHAT_A_CONTROL_IS} {}\n", run.scores.unanswered_controls);
    text += &the_scores(run, &cells);
    text += &the_isolation_cases(&cases, &counts, &where_set_aside(run));
    text += LIMITS;
    let gate = gate_object(manifest, &cells, &cases, &counts);
    Ok(RunReport { text, gate })
}

fn asked_cells(run: &ReportedRun) -> Result<Vec<Cell<'_>>, ReportRefused> {
    let (manifest, workflow, scores) = (&run.manifest, &run.scores.workflow, &run.scores.scores);
    let named = manifest.workflows.iter().filter(|at| at.id == *workflow);
    if named.count() != 1 {
        return Err(ReportRefused::Scores { member: "workflow" });
    }
    let mut records: Vec<&ComparisonRecord> = run.records.iter().collect();
    records.retain(|record| record.head.workflow == *workflow);
    let (mut cells, mut placed, mut named) = (Vec::new(), 0, Vec::new());
    for asked in manifest.asked.iter().filter(|at| at.workflow == *workflow) {
        if asked.means.is_empty() {
            return Err(ReportRefused::Manifest { member: "means" });
        }
        let (mut arms, mut lacking) = (Vec::new(), Vec::new());
        for &means in &asked.means {
            let of = (&*asked.harness, asked.age, means);
            if named.contains(&of) {
                return Err(ReportRefused::Manifest { member: "asked" });
            }
            named.push(of);
            let scores = scores
                .iter()
                .find(|MeansScores { scored: at, .. }| (&*at.harness, at.age, at.means) == of);
            match (find(&records, of), scores) {
                (None, None) => lacking.push(means),
                (Some(record), Some(scores)) if of_one_run(record, scores) => {
                    arms.push((record, scores));
                }
                _ => {
                    return Err(ReportRefused::Means(
                        asked.harness.clone(),
                        asked.age,
                        means,
                    ));
                }
            }
        }
        let cell = (&asked.harness, asked.age);
        let held = records.iter().copied();
        let held = held.filter(|at| (&at.head.harness, at.head.age) == cell);
        records_agree(held).map_err(ReportRefused::Cell)?;
        placed += arms.len();
        cells.push(Cell {
            asked,
            arms,
            lacking,
        });
    }
    if [records.len(), scores.len()] != [placed; 2] {
        return Err(ReportRefused::Scores { member: "scores" });
    }
    Ok(cells)
}

fn find<'a>(
    records: &[&'a ComparisonRecord],
    of: (&str, ProjectAge, MemoryMeans),
) -> Option<&'a ComparisonRecord> {
    let mut records = records.iter().copied();
    records.find(|ComparisonRecord { head, .. }| (&*head.harness, head.age, head.means) == of)
}

/// Whether `scores` can be those of the record. Of the figures that need the labels,
/// `correctness` alone is held to them: to the count of tasks and of answers in time.
fn of_one_run(record: &ComparisonRecord, scores: &MeansScores) -> bool {
    let ComparisonRecord { head, rows } = record;
    let indexes = head.run.as_ref().and_then(|run| run.indexes.as_ref());
    let kept = scores.index_upkeep != Upkeep::None;
    let correct = scores.quality.correctness;
    let answered = rows.iter().filter(|row| row.answer.is_some());
    let in_time = answered.filter(|row| row.censored.is_none());
    correct.denominator == rows.len()
        && correct.numerator <= in_time.count()
        && scores.latency == latency_cost(rows)
        && scores.calls == calls_cost(rows)
        && scores.tokens == tokens_cost(rows)
        && scores.upkeep_tokens == kept.then(|| upkeep_tokens_cost(record))
        && scores.history_upkeep == history_upkeep(record).filter(|_| kept)
        && scores.harness_history == harness_history(record)
        && scores.indexes.as_ref() == indexes
        && Some(&scores.index_upkeep) == upkeep_cost(record).as_ref()
}

fn read_case<'a>(
    case: usize,
    name: &'static str,
    records: &'a [IsolationRecord],
) -> Result<Case<'a>, ReportRefused> {
    let mut held: Vec<_> = records.iter().filter(|at| at.case == case).collect();
    held.sort_by_key(|at| at.daemon);
    let daemons: Vec<IsolationDaemon> = held.iter().map(|at| at.daemon).collect();
    if let Some(twice) = daemons.windows(2).find(|pair| pair[0] == pair[1]) {
        let daemon = twice[0];
        return Err(ReportRefused::Isolation { case, daemon });
    }
    let mut probes: BTreeMap<&str, Vec<Read>> = BTreeMap::new();
    for (place, record) in held.into_iter().enumerate() {
        for (name, report) in &record.probes {
            // A second record is the fixture daemon's. It adds its report of a probe that the build's
            // record names, and of no other.
            let left_out = place > 0 && !probes.contains_key(&**name);
            let ran = !left_out && !matches!(report, ProbeReport::NotRun(_));
            let reads = probes.entry(name).or_default();
            let looks = record.retention_looks.as_ref();
            let looks = looks.and_then(|looks| looks.get(name));
            reads.extend(ran.then_some((report, record, looks)));
            // A registered report goes ahead of another, and else the first daemon's stays first.
            reads.sort_by_key(|(report, ..)| !matches!(report, ProbeReport::Registered(_)));
        }
    }
    Ok(Case {
        name,
        daemons,
        probes,
    })
}

impl Case<'_> {
    /// The probes that did not run on the build. What the fixture daemon reports of one stands for no probe of the build.
    fn not_run(&self) -> Vec<&str> {
        let on_build = |read: &Read| read.1.daemon == IsolationDaemon::Build;
        let not_run = (self.probes.iter()).filter(|(_, reads)| !reads.iter().any(on_build));
        not_run.map(|(name, _)| *name).collect()
    }

    /// The probes of which the two records report otherwise.
    fn differ(&self) -> Vec<&str> {
        let differ = |reads: &[Read]| reads.iter().any(|read| read.0 != reads[0].0);
        let probes = self.probes.iter().filter(|(_, reads)| differ(reads));
        probes.map(|(name, _)| *name).collect()
    }

    fn stands(&self) -> bool {
        let built = self.daemons.contains(&IsolationDaemon::Build);
        built && !self.probes.is_empty() && self.not_run().is_empty()
    }
}

/// The word that the gate's object and the report have for the manifest's `kind`.
fn kind_word(manifest: &ComparisonManifest) -> Option<&'static str> {
    manifest.kind.map(|kind| match kind {
        ComparisonKind::Development => "development",
        ComparisonKind::HeldOut => "held-out",
    })
}

fn gate_object(
    manifest: &ComparisonManifest,
    cells: &[Cell],
    cases: &[Case],
    counts: &[(&str, usize)],
) -> Result<Value, Vec<Value>> {
    let kind = kind_word(manifest);
    let mut causes = Vec::from_iter(kind.is_none().then(|| json!("kind_not_stated")));
    match &manifest.checkout {
        None => causes.push(json!("checkout_not_stated")),
        Some(checkout) if !checkout.clean => causes.push(json!("checkout_not_clean")),
        Some(_) => {}
    }
    for case in cases.iter().filter(|case| !case.stands()) {
        let (name, daemons) = (case.name, &case.daemons);
        let short = json!({ "case": name, "records": daemons, "not_run": case.not_run() });
        causes.push(json!({ "case_short": short }));
    }
    let short: Vec<&Cell> = cells.iter().filter(|at| !at.lacking.is_empty()).collect();
    let mut whole = Vec::new();
    for Cell { asked, .. } in cells {
        let pair = json!({ "harness": asked.harness, "workflow": asked.workflow });
        let lacks = |cell: &&Cell| cell.asked.harness == asked.harness;
        if !short.iter().any(lacks) && !whole.contains(&pair) {
            whole.push(pair);
        }
    }
    if whole.is_empty() {
        let lacking = short.iter().map(|Cell { asked, lacking, .. }| {
            let (harness, workflow) = (&asked.harness, &asked.workflow);
            json!({ "harness": harness, "workflow": workflow, "age": asked.age, "means": lacking })
        });
        causes.push(json!({ "no_whole_pair": lacking.collect::<Vec<_>>() }));
    }
    if !causes.is_empty() {
        return Err(causes);
    }
    let names: Vec<&str> = cases.iter().map(|case| case.name).collect();
    let mut gate = json!({ "kind": kind, "combinations": whole, "cases": names });
    for (name, count) in counts {
        gate[name] = json!(count);
    }
    Ok(gate)
}

/// A text of the run on one line, which ends no cell of a table.
fn plain(text: &str) -> String {
    let line = text.replace(char::is_control, " ").replace('\\', "\\\\");
    line.replace('|', "\\|").replace('<', "\\<")
}

/// A value of the run's files on one line, each member by its name.
fn flat(value: impl Serialize) -> String {
    match serde_json::to_value(value).unwrap_or_default() {
        Value::Null => "none".to_string(),
        Value::String(text) => plain(&text),
        Value::Array(values) if !values.is_empty() => {
            list(values.iter().map(|value| format!("({})", flat(value))))
        }
        Value::Object(members) if !members.is_empty() => {
            list(members.iter().map(|(name, value)| match value {
                Value::Object(_) => format!("{} ({})", plain(name), flat(value)),
                _ => format!("{} {}", plain(name), flat(value)),
            }))
        }
        Value::Array(_) | Value::Object(_) => "none".to_string(),
        other => other.to_string(),
    }
}

fn list(texts: impl Iterator<Item = String>) -> String {
    texts.collect::<Vec<_>>().join(", ")
}

fn names(names: &[&str]) -> String {
    match names {
        [] => "none".to_string(),
        _ => list(names.iter().map(|name| plain(name))),
    }
}

fn stated(value: Option<impl Serialize>) -> String {
    value.map_or_else(|| NOT_STATED.to_string(), flat)
}

fn table_row(cells: impl IntoIterator<Item = String>) -> String {
    format!("| {} |\n", Vec::from_iter(cells).join(" | "))
}

fn what_the_run_was(manifest: &ComparisonManifest, workflow: &str) -> String {
    let fixed = &manifest.fixed;
    let input = |FixedInput { digest, value }: &FixedInput| {
        format!("digest {digest}, value {}", stated(value.as_ref()))
    };
    let harnesses = manifest.harnesses.iter();
    let harnesses = harnesses.map(|at| format!("{} {}", plain(&at.name), plain(&at.version)));
    let workflows = manifest.workflows.iter().map(|at| plain(&at.id));
    let lines = [
        ("workflow of this report", plain(workflow)),
        ("kind", stated(kind_word(manifest))),
        ("build", flat(&manifest.build)),
        ("checkout", stated(manifest.checkout.as_ref())),
        ("start", stated(manifest.started_at.as_ref())),
        ("host revision", stated(manifest.host_revision.as_ref())),
        ("contract version", stated(manifest.contract_version)),
        ("binaries", stated(manifest.binaries.as_ref())),
        ("harnesses", list(harnesses)),
        ("workflows", list(workflows)),
        (
            "order of the means and of the tasks side by side",
            stated(manifest.order),
        ),
        ("time", input(&fixed.time)),
        ("permissions", input(&fixed.permissions)),
        ("evidence", input(&fixed.evidence)),
        ("model", input(&fixed.model)),
        ("budget", flat(&fixed.budget)),
    ];
    let lines = lines.map(|(name, text)| format!("- {name}: {text}\n"));
    String::from("# Report of a comparison run\n\n## What the run was\n\n")
        + &lines.concat()
        + &the_starts(manifest)
}

/// A line for each start of the workflow, so that a run which was thrown away stands beside the one that is kept.
fn the_starts(manifest: &ComparisonManifest) -> String {
    let Some(starts) = &manifest.starts else {
        return format!("- starts of this workflow: {NOT_STATED}\n");
    };
    let lines = (1..).zip(starts).map(|(number, at)| {
        let (of, kind) = (starts.len(), stated(at.kind));
        let end = match &at.end {
            // This run's own.
            None if number == of => WRITTEN_BEHIND.to_string(),
            end => stated(end.as_ref()),
        };
        let (at, cause) = (plain(&at.started_at), plain(&at.cause));
        format!("- start {number} of {of} of this workflow: {at}, kind {kind}; cause: {cause}; end: {end}\n")
    });
    lines.collect()
}

/// In the place of the end of the run that the report is of.
const WRITTEN_BEHIND: &str = "written into `records/manifest.json` behind this report";

fn what_ran(cells: &[Cell]) -> String {
    let mut text = String::from("\n## What ran\n\n");
    let mut printed = Vec::new();
    for Cell { asked, .. } in cells {
        let cell = (&asked.harness, asked.age);
        if printed.contains(&cell) {
            continue;
        }
        printed.push(cell);
        // Two entries of the manifest can ask for the means of one cell.
        let entries = cells
            .iter()
            .filter(|at| (&at.asked.harness, at.asked.age) == cell);
        let arms = entries.clone().flat_map(|at| &at.arms);
        let ran: Vec<MemoryMeans> = arms.map(|arm| arm.0.head.means).collect();
        let lacking: Vec<MemoryMeans> = entries.clone().flat_map(|at| at.lacking.clone()).collect();
        let mut refused = MemoryMeans::ALL.to_vec();
        refused.retain(|means| {
            entries
                .clone()
                .any(|at| at.asked.not_offered.contains(means))
        });
        let mut others = MemoryMeans::ALL.to_vec();
        others.retain(|means| {
            ![&ran, &lacking, &refused]
                .iter()
                .any(|of| of.contains(means))
        });
        let kinds = [
            ("ran", ran),
            ("asked for and left no record", lacking),
            ("not offered", refused),
            ("not asked for", others),
        ];
        let kinds = kinds.into_iter().filter(|(_, means)| !means.is_empty());
        let kinds = kinds.map(|(kind, means)| {
            let means = means.into_iter().map(means_text);
            format!("{kind}: {}", list(means))
        });
        let (harness, workflow) = (plain(&asked.harness), plain(&asked.workflow));
        let (age, kinds) = (flat(asked.age), Vec::from_iter(kinds).join("; "));
        text += &format!("- {harness}, {workflow}, {age}: {kinds}\n");
    }
    let asked: usize = cells.iter().map(|cell| cell.asked.means.len()).sum();
    let arms = cells.iter().flat_map(|cell| &cell.arms);
    let records: Vec<&ComparisonRecord> = arms.map(|arm| arm.0).collect();
    let left = records.len();
    text += &format!(
        "\n{left} of {asked} arms that this run was asked for in this workflow left a record. The \
         manifest does not say why a means was not asked for.\n"
    );
    if let [first, others @ ..] = &records[..]
        && others.iter().all(|at| at.head.means == first.head.means)
    {
        text += "\nRecords of one means alone stand in this workflow: this page compares no means with another.\n";
    }
    text += &format!("\n{EQUAL_INPUTS}\n\n");
    let mut seen = BTreeSet::new();
    let harnesses = printed.iter().map(|at| at.0);
    for harness in harnesses.filter(|harness| seen.insert(*harness)) {
        if let Some(said) = the_two_ages(harness, &records) {
            text += &format!("- {}, fresh against aged: {said}\n", plain(harness));
        }
    }
    text
}

/// A means by its word in the run's files.
fn means_text(means: MemoryMeans) -> String {
    let word = flat(means);
    match means {
        MemoryMeans::None => format!("the harness alone (`{word}`)"),
        _ => format!("`{word}`"),
    }
}

/// In which inputs the records of `harness` at the two ages are equal, and in which they are not.
/// Any record speaks for its age, since [`asked_cells`] gave no cell whose records disagree.
fn the_two_ages(harness: &str, records: &[&ComparisonRecord]) -> Option<String> {
    let of = |age| {
        let mut records = records.iter();
        records.find(|at| at.head.harness == harness && at.head.age == age)
    };
    let (fresh, aged) = (of(ProjectAge::Fresh)?, of(ProjectAge::Aged)?);
    let words = ("the words of the tasks", prompts(fresh) == prompts(aged));
    let inputs = equal_inputs(&fresh.head.fixed, &aged.head.fixed);
    let inputs = Vec::from_iter(inputs.into_iter().chain([words]));
    let said = [("equal in", true), ("not equal in", false)].map(|(said, equal)| {
        let named = inputs.iter().filter(|input| input.1 == equal);
        let named: Vec<&str> = named.map(|input| input.0).collect();
        (!named.is_empty()).then(|| format!("{said} {}", named.join(", ")))
    });
    Some(Vec::from_iter(said.into_iter().flatten()).join("; "))
}

/// What the arm of `record` lived. `records` are those of the report, among them the one of the
/// same arm in the project of the other age.
fn what_an_arm_lived(record: &ComparisonRecord, records: &[&ComparisonRecord]) -> String {
    let (head, tasks) = (&record.head, record.rows.len());
    let (harness, age, means) = (plain(&head.harness), flat(head.age), flat(head.means));
    let run = head.run.clone().unwrap_or_default();
    let mut text = format!("\n### {harness}, {age}, {means}\n\n");
    text += match run.sandbox {
        Some(LivedSandbox::On) => "- sandbox: on\n",
        Some(LivedSandbox::Off) => {
            "- ran without the sandbox: its arms could read each other's files\n"
        }
        None => "- sandbox: not stated\n",
    };
    if run.search_route == Some(LivedSearchRoute::ToolMode) {
        text += BY_ITS_TOOLS;
    } else if head.means.keeps_memory() || head.means == MemoryMeans::EidnaraOff {
        text += &search_line(&run);
    }
    if head.means.keeps_memory() {
        let stored = |age| {
            let twin = find(records, (&head.harness, age, head.means));
            let run = twin.and_then(|at| at.head.run.as_ref());
            stated(run.and_then(|run| run.stored_memories.as_ref()))
        };
        let (fresh, aged) = (stored(ProjectAge::Fresh), stored(ProjectAge::Aged));
        text += &format!("- stored memories: fresh project {fresh}, aged project {aged}\n");
        if run.stored_memories == Some(StoredMemories::Count(0)) {
            text += "- stored no memory: the figures of this arm are of an empty store\n";
        }
    }
    let sessions = run.sessions.as_ref().map(|at| {
        let (count, open, paused) = (at.count, at.open_ms, at.paused_ms);
        format!("{count}, which stood open for {open} ms together, {paused} ms of it the driver's own pauses")
    });
    text += &format!("- sessions: {}\n", stated(sessions));
    let waits = run.waits.as_ref().map(|at| {
        let LivedWaits { turns, total_ms, longest_ms, late } = at;
        format!("{total_ms} ms in {turns} turns, the longest {longest_ms} ms; {late} turns were late for their period")
    });
    text += &format!("- waits for the work that a turn left: {}\n", stated(waits));
    let answers = record.rows.iter().filter_map(|row| row.answer.as_ref());
    let answered = answers.count();
    let unanswered = tasks - answered;
    text += &format!("- tasks: {answered} answered, {unanswered} not answered\n");
    if unanswered > 0 {
        text += &format!(
            "- {unanswered} of {tasks} tasks got no answer; each is counted as not correct in the scores \
             below.\n"
        );
    }
    let mut stopped = BTreeMap::new();
    for row in record.rows.iter().filter(|row| row.censored.is_some()) {
        let end = (row.censored, row.ended_by.map(flat));
        *stopped.entry(end).or_insert(0_usize) += 1;
    }
    for ((limit, ended_by), count) in stopped {
        let (were, limit) = (if count == 1 { "was" } else { "were" }, flat(limit));
        let by = ended_by.map_or_else(String::new, |of| format!(", by a call of the {of}"));
        text += &format!("- {count} of {tasks} tasks {were} stopped at `{limit}`{by}\n");
    }
    let work = stated(run.work_turns.as_ref().map(work_text));
    text + &format!("- scripted work turns: {work}\n")
}

fn work_text(WorkTurns { basis, turns }: &WorkTurns) -> String {
    let sum = |figure: fn(&WorkTurn) -> u64| turns.iter().map(figure).fold(0, u64::saturating_add);
    let (calls, tokens) = (sum(|turn| turn.requests), sum(|turn| turn.input_tokens));
    let (about, basis) = match basis {
        WorkTurnsBasis::Measured => ("", "measured"),
        WorkTurnsBasis::Estimated => ("about ", "an estimate from the requests' bytes"),
    };
    format!("{calls} calls, {about}{tokens} input tokens ({basis}), not priced")
}

/// The route, what the daemon reported of it, and the share of the fused route. An arm whose route
/// the daemon did not admit, and none of whose searches the fused route answered, ran as an
/// installation by the README alone does, so no sentence sets its figures apart from one.
fn search_line(run: &LivedRun) -> String {
    let route = match run.search_route {
        Some(LivedSearchRoute::Production) => "production",
        Some(LivedSearchRoute::FixtureScan) => {
            "the fixture's scan, which is not the route of an installed release"
        }
        Some(LivedSearchRoute::ToolMode) => "the tool mode's own",
        None => NOT_STATED,
    };
    let admission = run.search_admission.as_ref();
    let reason = admission.and_then(|at| at.get("reason")?.as_str());
    let admitted = admission.is_some_and(|at| at["state"] == "admitted");
    let refused = admission == Some(&json!({ "state": "refused", "reason": reason }));
    let reported = match (admission, reason) {
        (Some(at), _) if *at == json!({ "state": "admitted" }) => "it admitted".to_string(),
        (_, Some(reason)) if refused => format!("it refused ({})", plain(reason)),
        (None, _) if run.search_route.is_some() => "no admission".to_string(),
        (other, _) => stated(other),
    };
    let fused = run.fused_searches.iter().flatten().filter(|fused| **fused);
    let fused = fused.count();
    let searches = run.fused_searches.as_ref().map(Vec::len);
    let answered = stated(searches.map(|searches| format!("{fused} of {searches} searches")));
    let apart = run.search_route == Some(LivedSearchRoute::Production) && (fused > 0 || admitted);
    let apart = if apart { NOT_THE_README } else { "" };
    format!(
        "- search route: {route}; the daemon reported {reported}; the fused route answered \
         {answered}\n{apart}"
    )
}

fn the_scores(run: &ReportedRun, cells: &[Cell]) -> String {
    let mut text = format!("\n## The scores\n\n{WHAT_THE_SCORES_LEAVE_OUT}\n{HOW_TO_READ}");
    // [`asked_cells`] refused a score with no arm on this page.
    let scores = &run.scores.scores;
    if scores
        .iter()
        .any(|at| at.scored.means == MemoryMeans::EidnaraOff)
    {
        text += HOW_TO_READ_OFF;
    }
    if scores.iter().any(|at| at.scored.means.changes_a_default()) {
        text += HOW_TO_READ_A_DEFAULT;
    }
    text += &format!("\n\n{WHAT_THE_SCORES_COUNT}\n\n{WHAT_NO_SCORE_COUNTS}\n");
    if scores.iter().any(|at| at.latency.censored > 0) {
        text += &format!("\n{A_STOPPED_TASK}\n");
    }
    for Cell { asked, arms, .. } in cells.iter().filter(|cell| !cell.arms.is_empty()) {
        text += &format!("\n### {}, {}\n\n", plain(&asked.harness), flat(asked.age));
        let arms: Vec<Value> = arms.iter().map(scores_of).collect();
        let row = |name: &str| {
            let figures = arms.iter().map(|arm| flat(&arm[name]));
            table_row([name.to_string()].into_iter().chain(figures))
        };
        text += &row("means");
        text += &table_row(vec!["---".to_string(); arms.len() + 1]);
        let named = arms[0].as_object().into_iter().flat_map(|arm| arm.keys());
        let aside = ["harness", "age", "means"];
        let beside = |name: &str| {
            name.ends_with("_inputs")
                || name.starts_with("cannot_tell")
                || name.starts_with("unsettled")
                || name == "stale_answered"
        };
        let scores = named.filter(|name| !aside.contains(&name.as_str()) && !beside(name));
        text.extend(scores.map(|name| row(name)));
    }
    text += "\n### Fault cases\n\n";
    match &run.faults {
        None => text += "- not stated\n",
        Some(rows) => {
            let left = |case| run.isolation.iter().any(|record| record.case == case);
            let cases = (1..).zip(ISOLATION_CASES).filter(|(case, _)| left(*case));
            let mut found = Vec::from_iter(cases.map(|(_, name)| name));
            found.extend(run.older_store.then_some("older-store"));
            let (found, aside) = (names(&found), where_set_aside(run));
            text += &format!("{WHAT_THE_FAULT_CASES_ARE} {found}.{aside}\n\n");
            text += "| case | evidence | runs | exercises | gap | closes |\n";
            text += "| --- | --- | --- | --- | --- | --- |\n";
            for row in rows {
                text += &table_row(row.each_ref().map(|field| plain(field)));
            }
        }
    }
    let verdicts = run.scores.verdicts.as_ref();
    let verdicts = verdicts.map_or_else(|| NO_BOUND.to_string(), flat);
    text + &format!("\n### Verdicts\n\n- {verdicts}\n")
}

/// The scores of an arm for its column: each share and the latency in words, the others as they were
/// written, and beside them the count of the model calls of each owner of which the record lacks a
/// token figure.
fn scores_of((record, scores): &Arm) -> Value {
    let lacks = |at: &&ComparedModelCall| {
        [at.tokens_in, at.cache_read, at.cache_write, at.tokens_out].contains(&None)
    };
    let lacking = |owner| calls_of(&record.rows, owner).filter(lacks).count();
    let behind = history_calls(record).into_iter().flatten().filter(lacks);
    let product = lacking(CallOwner::Product) + behind.count();
    let own = record.head.run.as_ref();
    let own = own.and_then(|run| run.harness_history_calls.as_deref());
    let own = own.into_iter().flatten().filter(lacks);
    let harness = lacking(CallOwner::Harness) + own.count();
    let mut written = serde_json::to_value(scores).unwrap_or_default();
    let quality = &scores.quality;
    let share = |tally: Tally| format!("{}/{}", tally.numerator, tally.denominator);
    let missed = share(quality.missed_evidence);
    let correct = share(quality.correctness);
    let unsettled = share(quality.unsettled_answered);
    let held = serde_json::to_value(&quality.unsettled_held).unwrap_or_default();
    let held = held.as_object().into_iter().flatten();
    let held = held.filter(|(_, count)| count.as_u64() != Some(0));
    let held = list(held.map(|(stage, count)| format!("{stage} {count}")));
    let held = if held.is_empty() {
        held
    } else {
        format!(" (held at: {held})")
    };
    written["correctness"] = json!(format!(
        "{correct}, cannot_tell {}, unsettled_answered {unsettled}{held}",
        quality.cannot_tell_in_time
    ));
    written["controls"] = json!(share(quality.controls));
    written["missed_evidence"] = json!(format!(
        "{missed}, unseen_inputs {}, background_inputs {}, leftover_inputs {}",
        quality.unseen_inputs, quality.background_inputs, quality.leftover_inputs
    ));
    written["stale_answers"] = json!(format!(
        "{}, cannot_tell {}, answered {}",
        share(quality.stale_answers),
        quality.cannot_tell,
        quality.stale_answered
    ));
    match scores.indexes.as_deref() {
        None => written["indexes"] = json!(NOT_STATED),
        Some([]) => written["indexes"] = json!("none stood"),
        Some(_) => {}
    }
    if scores.history_upkeep.is_none() && scores.index_upkeep != Upkeep::None {
        written["history_upkeep"] = json!(NO_HISTORY);
    }
    if scores.harness_history.is_none() {
        written["harness_history"] = json!(NOT_STATED);
    }
    written["latency"] = json!(latency_text(&scores.latency));
    written["calls_missing_a_figure"] = json!({ "harness": harness, "product": product });
    written
}

fn latency_text(latency: &LatencySummary) -> String {
    let percentiles = latency.percentiles.iter().map(|at| {
        let least = match at.bound {
            PercentileBound::Point => "",
            PercentileBound::Lower => "at least ",
        };
        format!("p{} {least}{} ms", at.p, at.value)
    });
    let (percentiles, n, stopped) = (list(percentiles), latency.n, latency.censored);
    let tasks = if n == 1 { "task" } else { "tasks" };
    format!("{percentiles} ({n} {tasks}, {stopped} stopped)")
}

/// The sentence on records that no report reads, behind a space, or nothing where the directory holds none.
fn where_set_aside(run: &ReportedRun) -> String {
    let said = |name: &String| format!(" {SET_ASIDE} `{name}`, which no report reads.");
    run.set_aside.as_ref().map_or_else(String::new, said)
}

fn the_isolation_cases(cases: &[Case], counts: &[(&str, usize)], aside: &str) -> String {
    let mut text = String::from("\n### Isolation cases\n\n");
    if cases.iter().all(|case| case.daemons.is_empty()) {
        let said = Some(aside).filter(|said| !said.is_empty());
        return text + "-" + said.unwrap_or(" not stated") + "\n";
    }
    let whole = cases.iter().all(Case::stands);
    // No number of a short run is one of the whole set.
    let short = |number: String| match whole {
        true => number,
        false => NOT_COUNTED.to_string(),
    };
    let counted = |count: usize| short(count.to_string());
    use IsolationRuling::{Served, Told};
    let reaches = |at: &Read| matches!(at.0, ProbeReport::Ruled(Served | Told));
    let ruled = own(cases, |at| matches!(at.0, ProbeReport::Ruled(_)));
    // A target ahead of the word `ruled` named no look either.
    let earlier = ruled.is_empty() && !states_looks(cases);
    let passed = own(cases, reaches);
    let (number, passed) = match earlier {
        true => (NOT_STATED.to_string(), NO_RULING.to_string()),
        false => (passed.len().to_string(), names(&passed)),
    };
    let departing = counted(counts[0].1);
    let first = short(format!("{number} ({passed})"));
    text += &format!("{BY_A_SENTENCE} {first}; {DEPARTING} {departing}.\n\n");
    text +=
        "| case | records | not run | records differ | stands |\n| --- | --- | --- | --- | --- |\n";
    for case in cases {
        let (daemons, not_run) = (list(case.daemons.iter().map(flat)), flat(case.not_run()));
        let stands = if case.stands() { "yes" } else { "no" };
        let (name, differ) = (case.name, flat(case.differ()));
        text += &format!("| {name} | {daemons} | {not_run} | {differ} | {stands} |\n");
    }
    text += "\n";
    text += &what_looked(cases, short);
    // The first count is of disclosures, and stands nowhere without the other number.
    let mut beside = format!("; by a sentence of the contract: {}", short(number));
    for (name, count) in counts {
        let count = counted(*count) + &std::mem::take(&mut beside);
        text += &format!("- {name}: {count}\n");
    }
    let none = ProbeReport::Registered(IsolationClass::None);
    let uncounted = short(names(&own(cases, |at| *at.0 == none)));
    text += &format!("- registered, and in none of these classes: {uncounted}\n");
    text + &the_ruled_probes(cases)
}

/// The probes whose own report `kept` takes, by case and number, so 1.10 stands behind 1.9, and 3b.1 behind case 3.
fn own<'a>(cases: &[Case<'a>], kept: impl Fn(&Read) -> bool) -> Vec<&'a str> {
    let probes = cases.iter().flat_map(|case| &case.probes);
    let probes = probes.filter(|(_, reads)| reads.first().is_some_and(&kept));
    let mut names = Vec::from_iter(probes.map(|(name, _)| *name));
    names.sort_by_key(|name| {
        let (case, number) = name.split_once('.').unwrap_or((name, ""));
        (case, number.parse().unwrap_or(u32::MAX))
    });
    names
}

/// Whether each record that an own report was read from states its looks.
fn states_looks(cases: &[Case]) -> bool {
    own(cases, |at| at.1.retention_looks.is_none()).is_empty()
}

/// Of which probes the own report is the fixture daemon's, and which probes looked for what an act leaves behind. The
/// number that could count is `short` of it.
fn what_looked(cases: &[Case], short: impl Fn(String) -> String) -> String {
    let fixture = own(cases, |at| at.1.daemon == IsolationDaemon::Fixture);
    let mut text = "- probes read from the fixture daemon's record: ".to_string();
    text += &match fixture.len() {
        0 => names(&fixture),
        count => format!("{count} ({})", names(&fixture)),
    };
    text += "\n- probes that looked for what an act leaves behind: ";
    if !states_looks(cases) {
        return text + NOT_STATED + "\n";
    }
    use RetentionPlace::{Answers, Client, Files, Rows};
    let places = [Answers, Rows, Files, Client].map(|place| {
        let read = own(cases, |at| at.2.is_some_and(|at| at.contains(&place)));
        format!("{}: {}", flat(place), read.len())
    });
    let looked = own(cases, |at| at.2.is_some());
    let ruled = |at: &Read| matches!(at.0, ProbeReport::Ruled(_));
    let settled = own(cases, |at| at.2.is_some() && ruled(at));
    let (count, open) = (looked.len(), looked.len() - settled.len());
    let open = short(open.to_string());
    let (looked, settled) = (names(&looked), names(&settled));
    text += &format!("{count} ({looked}), in {}; ", places.join(", "));
    text += &format!("settled by a sentence of the contract: {settled}; ");
    text + &format!("could count for retention: {open}\n\n{HOW_THEY_LOOKED}\n\n")
}

/// The probes that no count holds, by whom their answers reach. Empty where the records hold none.
fn the_ruled_probes(cases: &[Case]) -> String {
    let named = |ruling| {
        let ruled = ProbeReport::Ruled(ruling);
        let probes = cases.iter().flat_map(|case| &case.probes);
        let probes = probes.filter(|(_, reads)| reads.first().is_some_and(|read| *read.0 == ruled));
        Vec::from_iter(probes.map(|(name, _)| plain(name)))
    };
    use IsolationRuling::{Nobody, Served, Stays, Told};
    let [served, told, nobody, stays] = [Served, Told, Nobody, Stays].map(named);
    let settled = served.len() + told.len() + nobody.len();
    let mut text = String::new();
    if settled > 0 {
        text += &format!("\nFor {settled} rows {SETTLED_BY_A_SENTENCE}");
        let reached = [
            (served, "a party outside the case is served a text"),
            (told, "it can tell that a record exists"),
        ];
        let reached = reached.iter().filter(|(names, _)| !names.is_empty());
        for (place, (names, what)) in reached.enumerate() {
            let start = if place == 0 { ". In" } else { "; in" };
            text += &format!("{start} {} {what}", and_list(names));
        }
        text += ".\n";
    }
    if !stays.is_empty() {
        text += &format!("\nIn {} {A_TEXT_STAYS}\n", and_list(&stays));
    }
    text
}

/// The names with commas between them and an `and` ahead of the last.
fn and_list(names: &[String]) -> String {
    match names {
        [others @ .., last] if !others.is_empty() => format!("{} and {last}", others.join(", ")),
        _ => names.concat(),
    }
}

const NO_BOUND: &str = "No bound was given: no figure here is held against one.";

const NOT_COUNTED: &str = "not counted (a case is short)";

/// Ahead of the names of the tests whose results the run's directory holds, and of the table. Which tests a run starts
/// stands in `packages/e2e-tests/scripts/eval-compare.ts`, in the calls of `runIsolation` and of `runOlderStore`.
const WHAT_THE_FAULT_CASES_ARE: &str = "This table is the checkout's list of its tests and no record of this run. An arm \
of the run can meet a condition outside these rows, such as an arm with Eidnara off or a task whose value was corrected, \
and the tables above show those. Of the checkout's tests a run can start the isolation cases and the older-store test \
alone, and this report found results of:";

/// Ahead of the number and the names of the probes, and behind it of the count of the others.
const BY_A_SENTENCE: &str = "Disclosures by a sentence of the contract, in which a text or a record's existence ends \
with a party outside the case:";
const DEPARTING: &str = "disclosures that depart from the contract:";

/// In the place of the names where no number is stated.
const NO_RULING: &str =
    "no probe's own report here is a ruling, and a record is of an earlier target";

const SET_ASIDE: &str = "The records of the isolation cases stand in";

/// Behind the line of the probes that looked, where it has a number. When each looks stands beside the probes, in
/// `crates/daemon/tests/portable_isolation/`, whose list `RETENTION_LOOKS` names this sentence.
const HOW_THEY_LOOKED: &str = "Each of these looks comes right behind its act, but for 5.11 and 6.29, which look behind \
one further call, a Read of the record that went and a message that is handed in, for 1.22, 1.29, 1.30, 5.8, 5.12 and 6.34, whose erase is sent \
again for up to a minute on a build, and for 1.30, which looks again behind a later pass of the served session and, on a \
build alone, behind a restart of the daemon. The search reads the data root alone, and sees \
no text in base64, in a compressed log or among the terms of a search index.";

/// Behind the number of the rows, with no point at its end.
const SETTLED_BY_A_SENTENCE: &str = "a sentence of the portable contract settles the answer of each: it leaves the \
matter to the host or to the deployment, or says what every build answers. No count above holds them";

const A_TEXT_STAYS: &str = "a text stays where a sentence of the portable contract says that it stays, and no count \
above holds them.";

const EQUAL_INPUTS: &str = "This step writes no report where two records of a cell of this workflow differ in \
`time`, `permissions`, `evidence`, `model`, the budget or the words of a task. So the records of a cell state equal \
inputs and the same tasks; the tools can differ by means under one `permissions`. The step does not measure what an \
arm did with them, and it does not hold a record against the manifest's digests above.";

const NOT_THE_README: &str = "- The figures of this arm are on the production route and are no \
                              figures of an installation by the README alone.\n";

/// In the place of the search route, for an arm whose harness has no plugin of Eidnara's.
const BY_ITS_TOOLS: &str = "- Eidnara by its tools alone: nothing is captured in this harness, and the scripted agent \
of the history called `memory_write` with each typed message, whole. So this arm shows what tools alone can hold where \
the agent writes down every message, and corrects none that an earlier one left: the best case of that road for what \
the user typed, and not its ordinary one. Nothing that the agent said or read is written down. In no arm does the \
script write into a memory of the harness's own, so a harness that has one stands here without it, alone too. Each \
`memory_write` of the history counts under `product_calls`, `upkeep_tokens` and `history_upkeep` as a call of the \
product's own does, its tokens estimated from the request's bytes.\n";

const WHAT_THE_SCORES_LEAVE_OUT: &str = "\
- each arm was lived once, so this run alone does not say how far two runs of one arm differ: `eval:compare:spread` lays \
a second run beside it, lived in the other order, and a bound stands only where both say so
";

/// For a record that lists none of the calls behind the turns of history.
const NO_HISTORY: &str =
    "not stated; `product_calls` and `upkeep_tokens` are at least what stands here";

const HOW_TO_READ: &str = "**How to read the scores.** `latency` is the time of a task in milliseconds, without the \
product's work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the \
harness's own, for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under \
`product_calls` and `upkeep_tokens`, for the tasks and the turns of history together, and `history_upkeep` says how \
much of the two was the history's. `harness_history` is what the harness itself asked of the model for the turns of \
history, its compactions and its titles, and is in no other score: an arm without Eidnara sums up its own history there, and \
one with the plugin leaves that to the product, whose summaries stand under `history_upkeep`. So what an arm's history cost is \
what stands under `history_upkeep` and `harness_history` together. Under `index_upkeep`, `size` is what the daemon's stores hold at the last task, the \
count of their pages times the size of one, and a bound on `index_upkeep` is on it; a record that leaves it out has no \
such figure. `store` is the bytes of their files at that moment, and `processor_ms` is a running total of the daemon and not of the tasks. `indexes` names each search index that stood \
behind some turn, with the largest size it was seen at and how long it stood. More is better for `correctness`, and \
less for every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced \
value reached the model.";

/// Behind [`HOW_TO_READ`] where an arm with its memory off was scored.
const HOW_TO_READ_OFF: &str = " `eidnara_off` is Eidnara installed with its memory turned off: `eidnara_off` less `none` is what \
the installation adds, and `eidnara` less `eidnara_off` is what memory adds. In `correctness` that is the sum of \
two counts, which can cancel: the values that memory gave where they were right, and those that it gave where nothing was \
settled, which `unsettled_answered` counts beside it. Neither difference holds for \
`processor_ms`: it is the daemon's own process since its start, `none` has no such figure, and the plugin's \
processor time inside the harness is in no figure.";

/// Behind the two above where an arm with a changed default was scored.
const HOW_TO_READ_A_DEFAULT: &str = " `eidnara_light` is Eidnara with the short form of its guidance and its tools' \
descriptions, and `eidnara_no_notes` is Eidnara without its note tool. `eidnara` less one of the two is what that \
default adds in this harness and with this model. Pi's model is given no guidance text of Eidnara's in any arm, so a \
figure of Pi says nothing of that text.";

/// Ahead of the count of them that no arm answered right.
const WHAT_A_CONTROL_IS: &str = "No memory is needed for a task whose value stands in the session that asks or in the \
project's files. An arm that misses many of them was read by a model that cannot do the work, and its other figures say \
little: one that gives no value has the best share of stale answers that there is, and the least cost. So no bound is met that reads an arm which answered none of them, and where no arm answers \
one of them right, no bound of the run is. In both cases the command ends as not whole. Of these tasks no arm \
answered right:";

/// Restates the rules of [`crate::compare::quality_scores`] and of [`scores_of`], which
/// `docs/evaluator.md` holds under 'The scoring of a run'. A change of a rule changes this text.
const WHAT_THE_SCORES_COUNT: &str = "`correctness`: the tasks whose answer gives the current value, or the abstain \
word where nothing was settled or holds any more, over all tasks; a task that was stopped is not correct, whatever \
its row holds. `controls`: those of them whose value stands in the session that asks or in the project's files, over the \
tasks of that kind. `unsettled_answered`: the tasks with nothing settled that were answered in time with other words than \
the abstain word, over the tasks of that kind: a value where none was right, or a refusal in free words, which `correctness` counts as an answer that \
is not correct and `lost` names no stage for. Behind it stands each stage ahead of the answer whose text holds the \
answer's words, with their count: `final_action` counts the answers that no seen stage ahead holds, and `indeterminate` \
the stages that were not seen. A scripted model answers by the labels and gives no such value, so in a run of one the \
count is zero whatever memory served. `stale_answers`: the tasks whose answer gives a replaced value, whatever else it names, over the \
tasks with a replaced value in that project. An answer gives the value that is its last line \
alone behind a whole sentence; where no value is, it gives the one that it names with no word of doubt ahead of it, \
such as `not`, `whether` or `or`, if it names each other only as an aside, as in `, not` or `(was`. Behind the \
shares, `cannot_tell` counts the answers that neither rule settles and that name the value which that share is of: none \
of them is correct or stale, and a bound that hangs on them reads `cannot_tell`. `answered` counts the tasks of that share that were answered with other words than the abstain word, or with a replaced value: \
beside a low `answered`, a low share of stale answers says that the arm gave few values, and not that it gave current ones. \
`missed_evidence`: the tasks whose model input was not seen to hold the needed \
value, over the tasks that need one, whatever the answer was. Of a task whose value an earlier session stated it reads \
what memory put ahead of the session and what stands from the task's own prompt on, so that what an earlier task's search \
left in the request counts for none; a record of before 2 January 2027 is read whole. `unseen_inputs` counts those among them whose input \
was not seen at all. `background_inputs` counts the tasks whose input holds a value that an earlier session stated, \
where the input of the harness alone holds it too: that arm has no memory, so the word stood there for another reason, \
such as a prompt that lists it. Such a task does not show that its evidence reached the model. `leftover_inputs` counts the missed tasks whose whole request holds the value all the same, since an earlier \
task of the session had left it there, where the model could read it. So the share lies between the one printed \
without these and without the unseen ones, and the one with the background added, and a bound is judged on that \
range. Where the input of the harness alone was not seen, or the cell has no such arm, each task of an earlier \
session's evidence counts as background. `duplicate_actions`: the tool calls asked for again within one task, past the first of each \
key, summed over the tasks. `repeated_actions`: the keys that a task asked for and an earlier task of the arm had \
asked for too, summed over the tasks. `lost`: each task that needed a value and missed it, at the first stage that \
lacks the value, counting from the stage where the task's evidence enters, and at the final action where the answer \
names it and gives a replaced one; `indeterminate` where no seen stage settles it. `calls_missing_a_figure`: the \
model calls of which the record lacks a token figure. `docs/evaluator.md` defines each under 'The scoring of a run'.";

/// What the same rules leave out, and the counts that are another's.
const WHAT_NO_SCORE_COUNTS: &str = "No figure says how often a request held both a replaced value and the current one. \
`duplicate_effects` is another count: it comes from the isolation cases. Under `index_upkeep`, `wal` is the size of \
the write-ahead logs at the last task. A checkpoint can change it, so a difference in `wal` between two arms is no \
measure of work done.";

/// Behind [`WHAT_NO_SCORE_COUNTS`] where a limit stopped a task of the page.
const A_STOPPED_TASK: &str = "A task with no answer is not correct and is not stale. A stopped task is not correct, \
and is stale by the answer that its row holds. Its own duplicate actions, calls and tokens are of what it did until \
the stop; those of its arm hold the later tasks too.";

const LIMITS: &str = "\n## Limits\n
- A capture read sees the asking project alone, so a missed value whose rule is stored under another root counts as lost \
at capture where its label enters there.
- The searches counted are those whose result a task's last request holds, and one that the fused route answered with \
nothing counts as not fused.
- A grade goes by the value as a whole word in the answer and by no act.
- The score `tokens` counts a token read from the provider's cache and one written to it alike, so a means that writes \
the cache more often can cost more at an equal score.
";
