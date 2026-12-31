//! The driver: the rounds of one directory on one provider, with their records.
//!
//! The environment names the run: `H392_OUT`, the directory of the records; `H392_DIR`, `release` (the default) or
//! `version-2` for this crate's two directories, or a path; `H392_SHARD`, `k/n` to run each n-th round from the k-th;
//! `H392_ONLY`, the openings of labels with commas between, to run of the shard's rounds those alone. Each process runs
//! the directory as it stands first, the base of its comparisons, and runs no round that changes no case.

use std::path::{Path, PathBuf};
use std::time::Instant;

use portable_conformance::{Case, Report, fixtures_dir, fixtures_version_2_dir, load_cases};

use super::rounds::{changes, lines, round, through_the_loader};

/// What one run of these cases reports, on a provider that the caller makes anew for each run and ends behind it.
pub type RunOn<'a> = dyn FnMut(&str, &[Case]) -> Report + 'a;

pub fn var(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// The directory that `H392_DIR` names, with its label.
pub fn directory_of_the_environment() -> (String, PathBuf) {
    match var("H392_DIR").as_deref() {
        None | Some("release") => ("release".into(), fixtures_dir()),
        Some("version-2") => ("version-2".into(), fixtures_version_2_dir()),
        Some(path) => ("own".into(), PathBuf::from(path)),
    }
}

/// The names of the directory's case files in the order of their paths, which is the loader's, and its cases.
fn directory(dir: &Path) -> (Vec<String>, Vec<Case>) {
    let cases = load_cases(dir).expect("the cases load");
    let entries = std::fs::read_dir(dir).expect("the directory lists");
    let mut paths: Vec<PathBuf> = entries
        .map(|entry| entry.expect("an entry").path())
        .collect();
    paths.sort();
    assert_eq!(paths.len(), cases.len());
    let name = |path: &PathBuf| {
        path.file_name()
            .expect("a file's name")
            .to_string_lossy()
            .into_owned()
    };
    (paths.iter().map(name).collect(), cases)
}

pub(super) fn keep(out: &Path, tag: &str, label: &str, report: &Report) {
    let reports = out.join("reports");
    std::fs::create_dir_all(&reports).expect("the reports' directory");
    let text = serde_json::to_string_pretty(report).expect("a report encodes");
    std::fs::write(reports.join(format!("{tag}.{label}.json")), text).expect("a report");
}

/// Runs the base and each round of the shard, and writes one file of lines and each report under `out`.
pub fn measure(tag: &str, dir: &Path, out: &Path, run_on: &mut RunOn) {
    let (files, originals) = directory(dir);
    let shard = var("H392_SHARD").unwrap_or_else(|| "0/1".into());
    let (k, n) = shard.split_once('/').expect("H392_SHARD is k/n");
    let (k, n): (usize, usize) = (k.parse().expect("k"), n.parse().expect("n"));
    let only = var("H392_ONLY");
    let named = |label: &str| match &only {
        Some(only) => only.split(',').any(|it| label.starts_with(it)),
        None => true,
    };
    let chosen = |at: usize, label: &str| named(label) && at % n == k;
    let began = Instant::now();
    let base = run_on("base", &originals);
    let mut text = format!(
        "base\t{tag}\tshard={shard}\tcases={}\tpassed={}\tbuild={}\tseconds={:.1}\n",
        base.cases.len(),
        base.passed,
        base.build,
        began.elapsed().as_secs_f64()
    );
    keep(out, tag, &format!("base-{k}"), &base);
    let lines_file = out.join(format!("{tag}.{k}.tsv"));
    let record = |text: &str| std::fs::write(&lines_file, text).expect("the lines");
    record(&text);
    for (at, change) in changes(&originals).into_iter().enumerate() {
        if !chosen(at, &change.label()) {
            continue;
        }
        let made = round(&originals, change);
        if !made.applied.contains(&true) {
            let refused = made.refused.len();
            for (name, reason) in &made.refused {
                text += &format!("refused\t{tag}\t{}\t{name}\t{reason}\n", made.label);
            }
            text += &format!(
                "round\t{tag}\t{}\tapplied=0\trefused={refused}\tnot run\n",
                made.label
            );
            record(&text);
            continue;
        }
        let variants = out.join("variants").join(tag).join(&made.label);
        let cases = through_the_loader(&made, &files, &variants);
        let began = Instant::now();
        let varied = run_on(&made.label, &cases);
        text += &lines(tag, &made, &base, &varied, began.elapsed().as_secs_f64());
        keep(out, tag, &made.label, &varied);
        record(&text);
    }
    let places = super::places::Places {
        tag,
        files: &files,
        originals: &originals,
        base: &base,
        out,
    };
    places.measure(&chosen, run_on, &mut text);
    record(&text);
}
