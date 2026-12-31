//! Outside seat h427: the arrangements of a directory's cases and the tables that lay each run's verdicts beside the
//! whole directory's run. The scripted provider's measurement and the real build's share this file.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use portable_conformance::{Case, Report, load_cases};

/// A case with the name of its file.
#[derive(Clone)]
pub struct Filed {
    pub file: String,
    pub case: Case,
}

/// The cases of `dir` in the loader's order, each with its file's name.
pub fn filed(dir: &Path) -> Vec<Filed> {
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for entry in std::fs::read_dir(dir).expect("the directory reads") {
        let path = entry.expect("an entry").path();
        let text = std::fs::read_to_string(&path).expect("a case file reads");
        let value: serde_json::Value = serde_json::from_str(&text).expect("a case file is JSON");
        let name = value["name"]
            .as_str()
            .expect("a case has a name")
            .to_owned();
        let file = path.file_name().expect("a file name").to_string_lossy();
        files.insert(name, file.into_owned());
    }
    let cases = load_cases(dir).expect("the cases load");
    (cases.into_iter())
        .map(|case| Filed {
            file: files[&case.name].clone(),
            case,
        })
        .collect()
}

pub fn cases_of(filed: &[Filed]) -> Vec<Case> {
    filed.iter().map(|filed| filed.case.clone()).collect()
}

/// xorshift64*, seeded: the measurement's orders are the same on every host.
struct Draws(u64);

impl Draws {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }
}

pub fn shuffled(cases: &[Filed], seed: u64) -> Vec<Filed> {
    let mut order = cases.to_vec();
    let mut draws = Draws::new(seed);
    for last in (1..order.len()).rev() {
        order.swap(last, draws.below(last + 1));
    }
    order
}

/// Half of the cases, drawn by the seed, in the directory's order.
pub fn half(cases: &[Filed], seed: u64) -> Vec<Filed> {
    let place = |one: &Filed| cases.iter().position(|case| case.file == one.file);
    let mut picked: Vec<usize> = (shuffled(cases, seed).iter())
        .take(cases.len() / 2)
        .map(|one| place(one).expect("its place"))
        .collect();
    picked.sort_unstable();
    (picked.into_iter())
        .map(|place| cases[place].clone())
        .collect()
}

/// The shared acceptance cases' files of a directory.
pub fn shared(cases: &[Filed]) -> Vec<Filed> {
    (cases.iter())
        .filter(|case| case.file.starts_with("shared-case-"))
        .cloned()
        .collect()
}

/// Each case's verdict by its file, as the report's JSON writes it.
pub fn by_file(cases: &[Filed], report: &Report) -> BTreeMap<String, String> {
    assert_eq!(cases.len(), report.cases.len());
    (cases.iter().zip(&report.cases))
        .map(|(filed, case)| {
            assert_eq!(filed.case.name, case.name);
            let verdict = serde_json::to_string(&case.result).expect("a verdict encodes");
            (filed.file.clone(), verdict)
        })
        .collect()
}

/// How many of the report's cases have the verdict `word`: `pass`, `fail` or `not_served`.
pub fn count(report: &Report, word: &str) -> usize {
    (report.cases.iter())
        .filter(|case| {
            let verdict = serde_json::to_value(&case.result).expect("a verdict encodes");
            verdict["result"] == word
        })
        .count()
}

/// One run of an arrangement: each case's verdict by its file, and the report.
pub type Ran = (BTreeMap<String, String>, Report);

/// What the runs of one arrangement gave, beside the whole directory's run.
#[derive(Default)]
pub struct Tally {
    pub runs: usize,
    /// The runs in which at least one case's verdict is not the whole run's.
    pub runs_that_differ: usize,
    pub compared: usize,
    pub differ: usize,
    /// The runs whose `passed` is not the whole run's.
    pub passed_differs: usize,
}

pub struct Tables {
    pub table: String,
    pub diffs: String,
    /// The lines of `diffs` written for the arrangement in hand, which stop at `MOST_LINES`.
    lines: usize,
}

const MOST_LINES: usize = 300;

impl Tables {
    pub fn new() -> Self {
        Self {
            table: "dir\tprovider\tarrangement\truns\truns_that_differ\tverdicts\tverdicts_that_differ\truns_whose_passed_differs\n".into(),
            diffs: "dir\tprovider\tarrangement\tdetail\tfile\twhole_run\tthis_run\n".into(),
            lines: 0,
        }
    }

    /// Lays the verdicts of one run beside the whole run's and counts them.
    pub fn lay(
        &mut self,
        tally: &mut Tally,
        place: [&str; 3],
        detail: &str,
        whole: &Ran,
        here: &Ran,
    ) {
        tally.runs += 1;
        let mut differs = false;
        for (file, verdict) in &here.0 {
            tally.compared += 1;
            let stood = &whole.0[file];
            if stood != verdict {
                tally.differ += 1;
                differs = true;
                if self.lines < MOST_LINES {
                    self.lines += 1;
                    let [dir, provider, arrangement] = place;
                    writeln!(
                        self.diffs,
                        "{dir}\t{provider}\t{arrangement}\t{detail}\t{file}\t{stood}\t{verdict}"
                    )
                    .expect("a line");
                }
            }
        }
        tally.runs_that_differ += usize::from(differs);
        tally.passed_differs += usize::from(here.1.passed != whole.1.passed);
    }

    pub fn row(&mut self, place: [&str; 3], tally: &Tally) {
        let [dir, provider, arrangement] = place;
        let Tally {
            runs,
            runs_that_differ,
            compared,
            differ,
            passed_differs,
        } = tally;
        writeln!(
            self.table,
            "{dir}\t{provider}\t{arrangement}\t{runs}\t{runs_that_differ}\t{compared}\t{differ}\t{passed_differs}"
        )
        .expect("a row");
        self.lines = 0;
    }
}

/// The header and one row of the table of whole runs.
pub const WHOLES: &str =
    "dir\tprovider\tcases\tpass\tfail\tnot_served\tlisted_but_not_served\tpassed\tbound_versions\n";

pub fn whole_row(dir: &str, provider: &str, report: &Report) -> String {
    format!(
        "{dir}\t{provider}\t{}\t{}\t{}\t{}\t{}\t{}\t{:?}\n",
        report.cases.len(),
        count(report, "pass"),
        count(report, "fail"),
        count(report, "not_served"),
        report.listed_but_not_served.len(),
        report.passed,
        report.bound_versions,
    )
}

/// One run on a provider over processes: the report, the time from the provider's making to the end of the run and to
/// the daemon's stop, and the word of a stop that failed or of a daemon that still ran.
pub struct Once {
    pub report: Report,
    pub run: std::time::Duration,
    pub total: std::time::Duration,
    pub left: Option<String>,
}

/// Runs each job through `once`, `workers` at a time, and returns the runs in the jobs' order with the wall time of them
/// all.
pub fn pooled(
    jobs: &[Vec<Filed>],
    workers: usize,
    once: impl Fn(&[Filed]) -> Once + Sync,
) -> (Vec<Once>, std::time::Duration) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let began = std::time::Instant::now();
    let next = AtomicUsize::new(0);
    let done: std::sync::Mutex<Vec<(usize, Once)>> = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..workers.min(jobs.len()) {
            scope.spawn(|| {
                loop {
                    let job = next.fetch_add(1, Ordering::SeqCst);
                    let Some(cases) = jobs.get(job) else { break };
                    let ran = once(cases);
                    done.lock().expect("the results").push((job, ran));
                }
            });
        }
    });
    let wall = began.elapsed();
    let mut done = done.into_inner().expect("the results");
    done.sort_by_key(|(job, _)| *job);
    (done.into_iter().map(|(_, ran)| ran).collect(), wall)
}

pub fn number(name: &str, default: usize) -> usize {
    (std::env::var(name).ok()).map_or(default, |text| text.parse().expect("a number"))
}

pub fn seconds(time: std::time::Duration) -> String {
    format!("{:.2}", time.as_secs_f64())
}

/// The jobs of the arrangements of one directory: the whole run first, then the same again, the reverse order, `seeds`
/// random orders, `seeds` random halves, the shared cases' files, and every case alone.
pub fn arrangements(cases: &[Filed], seeds: u64) -> Vec<(&'static str, String, Vec<Filed>)> {
    let mut jobs: Vec<(&str, String, Vec<Filed>)> = vec![
        ("whole", "-".into(), cases.to_vec()),
        ("again", "-".into(), cases.to_vec()),
        ("reverse", "-".into(), cases.iter().rev().cloned().collect()),
    ];
    for seed in 1..=seeds {
        jobs.push(("shuffle", format!("seed {seed}"), shuffled(cases, seed)));
    }
    for seed in 1..=seeds {
        jobs.push(("half", format!("seed {seed}"), half(cases, seed)));
    }
    jobs.push(("shared", "-".into(), shared(cases)));
    for case in cases {
        jobs.push(("alone", case.file.clone(), vec![case.clone()]));
    }
    jobs
}

/// Lays the runs of [`arrangements`] beside the first of them, the whole run, writes the rows of `dir` and keeps the
/// report of each run that is no case alone, and of each case alone whose verdict is not the whole run's.
pub fn laid(
    out: &Path,
    tables: &mut Tables,
    notes: &mut String,
    [dir, provider]: [&str; 2],
    jobs: &[(&'static str, String, Vec<Filed>)],
    ran: &[Once],
) -> Ran {
    let keep = |name: String, report: &Report| {
        let text = serde_json::to_string_pretty(report).expect("a report encodes");
        std::fs::write(out.join(name), text).expect("a report is written");
    };
    let line = |report: &Report| serde_json::to_string(report).expect("a report encodes");
    let tag = provider.replace(' ', "-");
    let whole: Ran = (by_file(&jobs[0].2, &ran[0].report), ran[0].report.clone());
    keep(format!("{tag}.{dir}.whole.json"), &whole.1);
    let mut tally = Tally::default();
    let mut at: Option<&str> = None;
    for ((arrangement, detail, cases), one) in jobs.iter().zip(ran).skip(1) {
        if at.is_some_and(|at| at != *arrangement) {
            tables.row([dir, provider, at.expect("an arrangement")], &tally);
            tally = Tally::default();
        }
        at = Some(arrangement);
        let here: Ran = (by_file(cases, &one.report), one.report.clone());
        let before = tally.differ;
        tables.lay(
            &mut tally,
            [dir, provider, *arrangement],
            detail,
            &whole,
            &here,
        );
        if tally.differ > before || *arrangement != "alone" {
            let detail = detail.replace(' ', "-");
            keep(
                format!("{tag}.{dir}.{arrangement}.{detail}.json"),
                &one.report,
            );
        }
        writeln!(
            notes,
            "{dir}\t{provider}\t{arrangement}\t{detail}\t{}\t{}\t{}\t{}",
            seconds(one.run),
            seconds(one.total),
            line(&one.report) == line(&whole.1),
            one.left.as_deref().unwrap_or(""),
        )
        .expect("a line");
    }
    tables.row([dir, provider, at.expect("an arrangement")], &tally);
    whole
}

pub const NOTES: &str =
    "dir\tprovider\tarrangement\tdetail\trun_s\ttotal_s\treport_bytes_as_whole\tleft\n";

/// The host revision that the measurement's runs pass in.
pub const HOST_REVISION: &str = "outside-h427";

/// The suite's run of the cases, or the prototype's, `run_asking`, where `H427_RUN` reads `asking`.
pub fn run_set(provider: &mut dyn portable_conformance::Provider, cases: &[Filed]) -> Report {
    let cases = cases_of(cases);
    if std::env::var("H427_RUN").as_deref() == Ok("asking") {
        portable_conformance::run_asking(provider, &cases, HOST_REVISION)
    } else {
        portable_conformance::run(provider, &cases, HOST_REVISION)
    }
}

/// One report of the runs that together ran a directory's cases, each case once and in the directory's order: what a
/// run in one piece reports, as far as the shards' reports hold it. What they do not hold: a capability that a Bind of
/// another shard listed (`listed_but_not_served`), and a rule between two cases of two shards.
pub fn merged_report(ran: &[Once]) -> Report {
    use portable_conformance::CaseResult;
    let first = &ran[0].report;
    let mut merged = Report {
        contract_version: first.contract_version,
        bound_versions: std::collections::BTreeSet::new(),
        build: first.build.clone(),
        host_revision: first.host_revision.clone(),
        cases: Vec::new(),
        not_served: Vec::new(),
        listed_but_not_served: Vec::new(),
        passed: false,
        passed_over: Vec::new(),
        across_cases: Vec::new(),
    };
    for Once { report, .. } in ran {
        let named = |report: &Report| (report.contract_version, report.build.clone());
        assert_eq!(named(report), named(first), "the shards ran one build");
        assert_eq!(report.host_revision, first.host_revision);
        merged.bound_versions.extend(&report.bound_versions);
        merged.cases.extend(report.cases.iter().cloned());
        merged.not_served.extend(report.not_served.iter().cloned());
        let listed = report.listed_but_not_served.iter().cloned();
        merged.listed_but_not_served.extend(listed);
        for place in &report.passed_over {
            if !merged.passed_over.contains(place) {
                merged.passed_over.push(place.clone());
            }
        }
        merged
            .across_cases
            .extend(report.across_cases.iter().cloned());
    }
    let failed =
        |case: &portable_conformance::CaseReport| matches!(case.result, CaseResult::Fail { .. });
    merged.passed = merged.listed_but_not_served.is_empty()
        && merged.across_cases.is_empty()
        && (merged.cases.iter()).any(|case| case.result == CaseResult::Pass)
        && !merged.cases.iter().any(failed);
    merged
}

/// `file` behind `ahead` copies of `padding`, so that it is the run's case number `ahead`.
pub fn placed(padding: &Filed, file: &Filed, ahead: usize) -> Vec<Filed> {
    (std::iter::repeat_n(padding.clone(), ahead))
        .chain([file.clone()])
        .collect()
}

/// The verdict of a run's last case, as the report's JSON writes it, and whether every case ahead of it passed.
pub fn last_verdict(report: &Report) -> (String, bool) {
    let (last, ahead) = report.cases.split_last().expect("a case");
    let verdict = serde_json::to_string(&last.result).expect("a verdict encodes");
    let passed = |case: &portable_conformance::CaseReport| {
        case.result == portable_conformance::CaseResult::Pass
    };
    (verdict, ahead.iter().all(passed))
}

pub const PLACES: &str =
    "dir\tprovider\tplace\tfiles\tverdicts_not_as_at_place_0\truns_whose_padding_did_not_pass\n";

/// Version 2's directory, or the directory that `H427_V2_DIR` names in its place: a copy whose files were changed, to
/// see what a change of the files does to the arrangements.
pub fn second_dir() -> std::path::PathBuf {
    let named = std::env::var_os("H427_V2_DIR").map(std::path::PathBuf::from);
    named.unwrap_or_else(portable_conformance::fixtures_version_2_dir)
}
