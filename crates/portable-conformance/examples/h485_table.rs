//! Outside seat h485's driver: every published case file of both directories against the scripted provider, whose
//! copy of the host's records behaves as the environment variable `H485_INDEX` names (`src/scripted.rs`, `trial`).
//! One line for each set with its counts, and one for each case that did not pass, with the step and the runner's
//! reason word for word. A third argument-free set, `H485_CASES`, names a further directory of case files to run
//! under the version 2 provider.

use std::path::{Path, PathBuf};

use portable_conformance::{
    CaseResult, ScriptedProvider, fixtures_dir, fixtures_version_2_dir, run_dir,
};

fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("the directory lists")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .into_string()
                .expect("a name")
        })
        .filter(|name| name.ends_with(".json"))
        .collect();
    names.sort_by(|one, other| one.as_bytes().cmp(other.as_bytes()));
    names
}

fn main() {
    let trial = std::env::var("H485_INDEX").unwrap_or_default();
    let trial = if trial.is_empty() {
        "published".to_owned()
    } else {
        trial
    };
    let mut sets: Vec<(&str, PathBuf, ScriptedProvider)> = vec![
        ("fixtures", fixtures_dir(), ScriptedProvider::new()),
        (
            "fixtures-version-2",
            fixtures_version_2_dir(),
            ScriptedProvider::optional_operations().with_write(),
        ),
    ];
    if let Ok(dir) = std::env::var("H485_CASES") {
        sets.push((
            "h485-cases",
            PathBuf::from(dir),
            ScriptedProvider::optional_operations().with_write(),
        ));
    }
    for (set, dir, mut provider) in sets {
        let report = run_dir(&mut provider, &dir, "h485").expect("the cases load");
        let names = files(&dir);
        assert_eq!(names.len(), report.cases.len(), "one case a file");
        let (mut pass, mut fail, mut not_served) = (0, 0, 0);
        let mut lines = Vec::new();
        for (file, case) in names.iter().zip(&report.cases) {
            match &case.result {
                CaseResult::Pass => pass += 1,
                CaseResult::Fail { step, reason } => {
                    fail += 1;
                    let step = step.map_or("-".to_owned(), |step| step.to_string());
                    lines.push(format!("{trial}\t{set}\t{file}\tfail\t{step}\t{reason}"));
                }
                CaseResult::NotServed { capability } => {
                    not_served += 1;
                    lines.push(format!(
                        "{trial}\t{set}\t{file}\tnot_served\t-\t{capability:?}"
                    ));
                }
            }
        }
        println!(
            "{trial}\t{set}\tSUM\tpass={pass} fail={fail} not_served={not_served} run_passed={}\t-\t-",
            report.passed
        );
        for line in lines {
            println!("{line}");
        }
    }
}
