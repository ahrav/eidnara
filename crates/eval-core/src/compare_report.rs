//! The report of a comparison run and the gate's object, generated from what the run left: its
//! manifest, its records with their scores, the isolation target's case records and a copy of the
//! fault registry. The readers take a file's text, and the generator takes what they read.

use std::collections::{BTreeMap, BTreeSet};

use context_core::canonical_json::is_lower_hex;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::censoring::{LatencySummary, PercentileBound};
use crate::compare::{
    AskedCell, COMPARISON_SCORES_SCHEMA, CallOwner, CellDisagreement, ComparisonFault,
    ComparisonKind, ComparisonManifest, ComparisonRecord, ComparisonRefused, ComparisonScores,
    FixedInput, LivedRun, LivedSandbox, LivedSearchRoute, MeansScores, MemoryMeans, ProjectAge,
    StoredMemories, Tally, Upkeep, WorkTurn, WorkTurns, WorkTurnsBasis, calls_cost, calls_of,
    equal_inputs, latency_cost, names_once, parse_row, prompts, records_agree, refuse_if, refused,
    tokens_cost, upkeep_cost, upkeep_tokens_cost,
};
use crate::identity::BinaryDigest;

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

/// The name that `eval:compare` gives the isolation target's `eidnara-host` in the manifest's `binaries`.
const ISOLATION_HOST: &str = "eidnara_host";

/// What one case test of the isolation target reported on one daemon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IsolationRecord {
    /// The case's number, from 1 to 6.
    pub case: usize,
    pub daemon: IsolationDaemon,
    /// The SHA-256 of the program that the case's daemon ran, in lower-case hex. An earlier target's
    /// record has neither this nor `bound_versions`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// The versions of the portable contract that the case's accepted Bind answers named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bound_versions: Option<BTreeSet<u64>>,
    /// The report of each probe by its name.
    #[serde(deserialize_with = "names_once")]
    pub probes: BTreeMap<String, ProbeReport>,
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

/// A row of the fault registry: `case`, `evidence`, `runs`, `exercises`, `gap` and `closes`.
pub type FaultRow = [String; 6];

/// [`parse_comparison_scores`] reads what `score_comparison` wrote.
pub fn parse_comparison_scores(text: &str) -> Result<ComparisonScores, ComparisonRefused> {
    let scores: ComparisonScores = parse_row(0, text)?;
    refuse_if("schema", scores.schema != COMPARISON_SCORES_SCHEMA)?;
    Ok(scores)
}

/// [`parse_isolation_record`] refuses a `case` outside the six, a `program` that is no digest,
/// `probes` that are empty, and a probe that stands twice.
pub fn parse_isolation_record(text: &str) -> Result<IsolationRecord, ComparisonRefused> {
    let record: IsolationRecord = parse_row(0, text)?;
    refuse_if("case", !(1..=ISOLATION_CASES.len()).contains(&record.case))?;
    let program = record.program.as_deref();
    refuse_if(
        "program",
        program.is_some_and(|program| !is_lower_hex(program, 64)),
    )?;
    refuse_if("probes", record.probes.is_empty())?;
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
    /// the scores' workflow twice or a cell of it with no `means`. Or the isolation records contradict
    /// it: the fixture daemon ran another program than `build`, the real build's daemon another than
    /// the `eidnara_host` among `binaries`, or the records bound another version than
    /// `contract_version`, or more than that one.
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
    /// Two records are of this case on one daemon.
    Isolation { case: usize },
    /// Two isolation records of this daemon state two programs.
    IsolationPrograms { daemon: IsolationDaemon },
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

/// One case over its records, the build's ahead of the fixture daemon's.
struct Case<'a> {
    name: &'static str,
    daemons: Vec<IsolationDaemon>,
    /// Each probe with the report of the first daemon that ran it. `None` where none did, or where
    /// the build's record leaves it out.
    probes: BTreeMap<&'a str, Option<&'a ProbeReport>>,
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
    let ran = what_isolation_ran(manifest, &run.isolation)?;
    use IsolationClass::{DuplicateEffect, ProhibitedRetention, UnauthorizedDisclosure};
    let gate_classes = [
        ("unauthorized_disclosures", UnauthorizedDisclosure),
        ("prohibited_retention", ProhibitedRetention),
        ("duplicate_effects", DuplicateEffect),
    ];
    let counts = gate_classes.map(|(name, class)| {
        let reports = cases.iter().flat_map(|case| case.probes.values().flatten());
        let registered = ProbeReport::Registered(class);
        let count = reports.filter(|report| ***report == registered).count();
        (name, count)
    });
    let mut text = what_the_run_was(manifest, workflow) + &what_ran(&cells);
    text += "\n## What each arm lived\n\nAn installation by the README alone answers every search from \
             the stored rows, since it holds no admission record.\n";
    let arms = cells.iter().flat_map(|cell| &cell.arms);
    let records: Vec<&ComparisonRecord> = arms.map(|arm| arm.0).collect();
    for record in &records {
        text += &what_an_arm_lived(record, &records);
    }
    text += &the_scores(run, &cells);
    text += &the_isolation_cases(&cases, &counts);
    text += &ran.lines();
    text += LIMITS;
    let gate = gate_object(manifest, &cells, &cases, &counts, &ran);
    Ok(RunReport { text, gate })
}

/// What the isolation records say that they ran on: each daemon's program and the versions bound.
struct IsolationRan<'a> {
    programs: BTreeMap<IsolationDaemon, &'a str>,
    bound: BTreeSet<u64>,
}

/// Reads what `records` ran on, and holds `manifest` to it. A record that states nothing contradicts
/// nothing.
fn what_isolation_ran<'a>(
    manifest: &ComparisonManifest,
    records: &'a [IsolationRecord],
) -> Result<IsolationRan<'a>, ReportRefused> {
    let mut programs = BTreeMap::new();
    let mut bound = BTreeSet::new();
    for record in records {
        let daemon = record.daemon;
        if let Some(program) = &record.program
            && *programs.entry(daemon).or_insert(program.as_str()) != program
        {
            return Err(ReportRefused::IsolationPrograms { daemon });
        }
        bound.extend(record.bound_versions.iter().flatten());
    }
    let contradict = |daemon, digest: &BinaryDigest| {
        programs.get(&daemon).is_some_and(
            |program| !matches!(digest, BinaryDigest::Present { sha256 } if sha256 == program),
        )
    };
    let mut listed = manifest.binaries.iter().flatten();
    let refused = |member| Err(ReportRefused::Manifest { member });
    if contradict(IsolationDaemon::Fixture, &manifest.build) {
        return refused("build");
    }
    if listed.any(|at| at.name == ISOLATION_HOST && contradict(IsolationDaemon::Build, &at.digest))
    {
        return refused("binaries");
    }
    if let Some(version) = manifest.contract_version
        && bound.iter().any(|&bound| bound != version)
    {
        return refused("contract_version");
    }
    Ok(IsolationRan { programs, bound })
}

impl IsolationRan<'_> {
    /// The report's lines under the cases, none where no record states what it ran on.
    fn lines(&self) -> String {
        let programs = self.programs.iter();
        let programs = programs.map(|(at, program)| {
            format!("- program of the {} daemon: sha256 {program}\n", flat(at))
        });
        let mut text = String::from_iter(programs);
        if !self.bound.is_empty() {
            let bound = self.bound.iter().map(u64::to_string);
            text += &format!("- contract versions bound: {}\n", list(bound));
        }
        text
    }

    /// The gate object's `ran`, under the conformance report's names, with the host as `manifest`
    /// states it. None where no record states what it ran on.
    fn object(&self, manifest: &ComparisonManifest) -> Option<Value> {
        if self.programs.is_empty() && self.bound.is_empty() {
            return None;
        }
        Some(json!({
            "program": self.programs.get(&IsolationDaemon::Build),
            "bound_versions": self.bound,
            "host_revision": manifest.host_revision,
            "harnesses": manifest.harnesses,
        }))
    }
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
fn of_one_run(ComparisonRecord { rows, .. }: &ComparisonRecord, scores: &MeansScores) -> bool {
    let kept = scores.index_upkeep != Upkeep::None;
    let correct = scores.quality.correctness;
    let answered = rows.iter().filter(|row| row.answer.is_some());
    let in_time = answered.filter(|row| row.censored.is_none());
    correct.denominator == rows.len()
        && correct.numerator <= in_time.count()
        && scores.latency == latency_cost(rows)
        && scores.calls == calls_cost(rows)
        && scores.tokens == tokens_cost(rows)
        && scores.upkeep_tokens == kept.then(|| upkeep_tokens_cost(rows))
        && Some(&scores.index_upkeep) == upkeep_cost(rows).as_ref()
}

fn read_case<'a>(
    case: usize,
    name: &'static str,
    records: &'a [IsolationRecord],
) -> Result<Case<'a>, ReportRefused> {
    let mut held: Vec<_> = records.iter().filter(|at| at.case == case).collect();
    held.sort_by_key(|at| at.daemon);
    let daemons: Vec<IsolationDaemon> = held.iter().map(|at| at.daemon).collect();
    if daemons.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(ReportRefused::Isolation { case });
    }
    let mut probes: BTreeMap<&str, Option<&ProbeReport>> = BTreeMap::new();
    for (place, record) in held.iter().enumerate() {
        for (name, report) in &record.probes {
            // A second record is the fixture daemon's. It stands in for a probe that the build's
            // record says did not run, and for none that it leaves out.
            let left_out = place > 0 && !probes.contains_key(&**name);
            let ran = !left_out && !matches!(report, ProbeReport::NotRun(_));
            let read = probes.entry(name).or_default();
            *read = read.or(ran.then_some(report));
        }
    }
    Ok(Case {
        name,
        daemons,
        probes,
    })
}

impl Case<'_> {
    /// The probes with no report that counts.
    fn not_run(&self) -> Vec<&str> {
        let not_run = self.probes.iter().filter(|(_, report)| report.is_none());
        not_run.map(|(name, _)| *name).collect()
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
    ran: &IsolationRan,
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
    if let Some(ran) = ran.object(manifest) {
        gate["ran"] = ran;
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
        ("time", input(&fixed.time)),
        ("permissions", input(&fixed.permissions)),
        ("evidence", input(&fixed.evidence)),
        ("model", input(&fixed.model)),
        ("budget", flat(&fixed.budget)),
    ];
    let lines = lines.map(|(name, text)| format!("- {name}: {text}\n"));
    String::from("# Report of a comparison run\n\n## What the run was\n\n") + &lines.concat()
}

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
        let lacking: Vec<MemoryMeans> = entries.flat_map(|at| at.lacking.clone()).collect();
        let mut others = MemoryMeans::ALL.to_vec();
        others.retain(|means| !ran.contains(means) && !lacking.contains(means));
        let kinds = [
            ("ran", ran),
            ("asked for and left no record", lacking),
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
    if matches!(head.means, MemoryMeans::Eidnara | MemoryMeans::EidnaraOff) {
        text += &search_line(&run);
    }
    if head.means == MemoryMeans::Eidnara {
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
    for limit in record.rows.iter().filter_map(|row| row.censored) {
        *stopped.entry(limit).or_insert(0_usize) += 1;
    }
    for (limit, count) in stopped {
        let (were, limit) = (if count == 1 { "was" } else { "were" }, flat(limit));
        text += &format!("- {count} of {tasks} tasks {were} stopped at `{limit}`\n");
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
        let scores = named
            .filter(|name| !["harness", "age", "means", "unseen_inputs"].contains(&name.as_str()));
        text.extend(scores.map(|name| row(name)));
    }
    text += "\n### Fault cases\n\n";
    match &run.faults {
        None => text += "- not stated\n",
        Some(rows) => {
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
    let lacking = |owner| {
        let calls = calls_of(&record.rows, owner);
        let figures = calls.map(|at| [at.tokens_in, at.cache_read, at.cache_write, at.tokens_out]);
        figures.filter(|figures| figures.contains(&None)).count()
    };
    let (harness, product) = (lacking(CallOwner::Harness), lacking(CallOwner::Product));
    let mut written = serde_json::to_value(scores).unwrap_or_default();
    let quality = &scores.quality;
    let share = |tally: Tally| format!("{}/{}", tally.numerator, tally.denominator);
    let missed = share(quality.missed_evidence);
    written["correctness"] = json!(share(quality.correctness));
    written["missed_evidence"] =
        json!(format!("{missed}, unseen_inputs {}", quality.unseen_inputs));
    written["stale_answers"] = json!(share(quality.stale_answers));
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

fn the_isolation_cases(cases: &[Case], counts: &[(&str, usize)]) -> String {
    let mut text = String::from("\n### Isolation cases\n\n");
    if cases.iter().all(|case| case.daemons.is_empty()) {
        return text + "- not stated\n";
    }
    text += "| case | records | not run | stands |\n| --- | --- | --- | --- |\n";
    for case in cases {
        let (daemons, not_run) = (list(case.daemons.iter().map(flat)), flat(case.not_run()));
        let stands = if case.stands() { "yes" } else { "no" };
        text += &format!("| {} | {daemons} | {not_run} | {stands} |\n", case.name);
    }
    text += "\n";
    let whole = cases.iter().all(Case::stands);
    let partial = if whole {
        ""
    } else {
        " (partial: a case is short)"
    };
    for (name, count) in counts {
        text += &format!("- {name}: {count}{partial}\n");
    }
    text
}

const NO_BOUND: &str = "No bound was given: no figure here is held against one.";

const EQUAL_INPUTS: &str = "This step writes no report where two records of a cell of this workflow differ in \
`time`, `permissions`, `evidence`, `model`, the budget or the words of a task. So the records of a cell state equal \
inputs and the same tasks; the tools can differ by means under one `permissions`. The step does not measure what an \
arm did with them, and it does not hold a record against the manifest's digests above.";

const NOT_THE_README: &str = "- The figures of this arm are on the production route and are no \
                              figures of an installation by the README alone.\n";

const WHAT_THE_SCORES_LEAVE_OUT: &str = "\
- each arm was lived once; this run does not measure how far two runs of one arm differ
- `upkeep_tokens`: the product's calls behind the turns of history stand in no figure of this report
";

const HOW_TO_READ: &str = "**How to read the scores.** `latency` is the time of a task in milliseconds, without the product's \
work behind the turn; with fewer than 20 tasks its p95 is the slowest one. `calls` and `tokens` are the harness's own, \
for the tasks alone, and `tokens_in` counts cached tokens in full. The product's own stand under `product_calls` and \
`upkeep_tokens`, also for the tasks alone. Under `index_upkeep`, `store` is bytes on disk at the last task, and \
`processor_ms` is a running total of the daemon and not of the tasks. More is better for `correctness`, and less for \
every other score. `replaced_entered` counts missed tasks alone, so a zero does not say that no replaced value reached \
the model.";

/// Behind [`HOW_TO_READ`] where an arm with its memory off was scored.
const HOW_TO_READ_OFF: &str = " `eidnara_off` is Eidnara installed with its memory turned off: `eidnara_off` less `none` is what \
the installation adds, and `eidnara` less `eidnara_off` is what memory adds. Neither difference holds for \
`processor_ms`: it is the daemon's own process since its start, `none` has no such figure, and the plugin's \
processor time inside the harness is in no figure.";

/// Restates the rules of [`crate::compare::quality_scores`] and of [`scores_of`], which
/// `docs/evaluator.md` holds under 'The scoring of a run'. A change of a rule changes this text.
const WHAT_THE_SCORES_COUNT: &str = "`correctness`: the tasks whose answer holds the current value, or the abstain \
word where nothing was settled, over all tasks; a task that was stopped is not correct, whatever its row holds. \
`missed_evidence`: the tasks whose model input was not seen to hold the needed value, over the tasks that need one, \
whatever the answer was; `unseen_inputs` counts those among them whose input was not seen at all. `stale_answers`: \
the tasks whose answer names a replaced value and neither the current one nor, where nothing was settled, the \
abstain word, over the tasks with a replaced value in that project. `duplicate_actions`: the tool calls asked for \
again within one task, past the first of each key, summed over the tasks. `lost`: each task that needed a value and \
was not correct, at the first stage that lacks the value, counting from the stage where the task's evidence enters; \
`indeterminate` where no seen stage settles it. `calls_missing_a_figure`: the model calls of which the record lacks \
a token figure. `docs/evaluator.md` defines each under 'The scoring of a run'.";

/// What the same rules leave out, and the counts that are another's.
const WHAT_NO_SCORE_COUNTS: &str = "An answer that names both a replaced value and the current one counts as correct \
where no limit stopped its task, and no figure says how often a request held both. A tool call that an earlier task \
asked for too is in `calls`, and `duplicate_actions` does not count it for that: it counts within one task alone. \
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
