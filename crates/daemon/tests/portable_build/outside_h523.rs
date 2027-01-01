//! Outside seat h523, the record of a prototype: the two case directories on the scripted provider and on a real build
//! of this checkout, each report as JSON, and one joint record a directory that names what ran on both sides: the host
//! revision, the suite, the case set, the scripted provider and the real build's program. It writes where `H523_OUT`
//! names a directory and does nothing without it.

use std::path::Path;

use portable_conformance::{
    CaseResult, Report, ScriptedProvider, fixtures_dir, fixtures_version_2_dir, run_dir,
    suite_source,
};
use serde_json::{Value, json};

use super::{BIN, Build, HOST_REVISION};

/// The result of one case in the words of a joint record.
fn word(result: &CaseResult) -> Value {
    match result {
        CaseResult::Pass => json!("pass"),
        CaseResult::Fail { step, reason } => json!({"fail": {"step": step, "reason": reason}}),
        CaseResult::NotServed { capability } => json!({"not_served": capability}),
    }
}

/// What one side of a joint record says of its run.
fn side(report: &Report) -> Value {
    let count = |wanted: fn(&CaseResult) -> bool| {
        (report.cases.iter())
            .filter(|case| wanted(&case.result))
            .count()
    };
    json!({
        "build": report.build,
        "program": report.program,
        "bound_versions": report.bound_versions,
        "passed": report.passed,
        "pass": count(|result| matches!(result, CaseResult::Pass)),
        "fail": count(|result| matches!(result, CaseResult::Fail { .. })),
        "not_served": count(|result| matches!(result, CaseResult::NotServed { .. })),
    })
}

#[test]
fn h523_each_directory_leaves_a_joint_record_of_both_runners() {
    let Some(out) = std::env::var_os("H523_OUT") else {
        return;
    };
    let out = Path::new(&out);
    let host = std::env::var("H523_HOST").unwrap_or_else(|_| HOST_REVISION.to_owned());
    let keep = |name: String, value: &Value| {
        let text = serde_json::to_string_pretty(value).expect("JSON");
        std::fs::write(out.join(name), text + "\n").expect("the record is written");
    };
    let directories = [
        ("fixtures", fixtures_dir()),
        ("fixtures-version-2", fixtures_version_2_dir()),
    ];
    for (label, dir) in directories {
        let mut scripted = ScriptedProvider::optional_operations().with_write();
        let on_scripted = run_dir(&mut scripted, &dir, &host).expect("the cases load");
        let build = Build::new();
        let mut real = build.provider();
        real.name_program(Path::new(BIN)).expect("the binary");
        let on_real = run_dir(&mut real, &dir, &host).expect("the cases load");
        real.stop().expect("the daemon stops");
        assert_eq!(build.state(), "stopped", "the run left its daemon running");
        assert_eq!(on_scripted.suite, suite_source());
        assert_eq!(on_real.suite, on_scripted.suite);
        assert_eq!(on_real.case_set, on_scripted.case_set);
        let cases: Vec<Value> = (on_scripted.cases.iter().zip(&on_real.cases))
            .map(|(scripted, real)| {
                assert_eq!(scripted.name, real.name);
                json!({"name": scripted.name, "scripted": word(&scripted.result), "real": word(&real.result)})
            })
            .collect();
        let joint = json!({
            "directory": label,
            "host_revision": host,
            "contract_version": on_real.contract_version,
            "suite": on_real.suite,
            "case_set": on_real.case_set,
            "scripted": side(&on_scripted),
            "scripted_mode": "ScriptedProvider::optional_operations().with_write()",
            "real": side(&on_real),
            "cases": cases,
        });
        keep(
            format!("{label}.scripted.report.json"),
            &serde_json::to_value(&on_scripted).expect("a report"),
        );
        keep(
            format!("{label}.real.report.json"),
            &serde_json::to_value(&on_real).expect("a report"),
        );
        keep(format!("{label}.joint.json"), &joint);
    }
}

/// Every case file of the two directories that the answer-comparing runner of the generated lane carries, as one
/// sequence of it: the scripted provider and a real build answer each step, and the record says for each file whether
/// the two answered alike. The lane's own test compares the seven shared files that the runner carries.
#[test]
fn h523_the_record_says_for_which_files_both_runners_answer_alike() {
    let Some(out) = std::env::var_os("H523_OUT") else {
        return;
    };
    let build = Build::new();
    let mut real = build.provider();
    let mut lines = Vec::new();
    let directories = [
        ("fixtures", fixtures_dir()),
        ("fixtures-version-2", fixtures_version_2_dir()),
    ];
    let mut seed = 0;
    for (label, dir) in directories {
        let cases = portable_conformance::load_cases(&dir).expect("the cases load");
        let mut files: Vec<_> = std::fs::read_dir(&dir)
            .expect("the directory lists")
            .map(|entry| entry.expect("an entry").file_name())
            .collect();
        files.sort();
        assert_eq!(files.len(), cases.len());
        for (file, mut case) in files.into_iter().zip(cases) {
            let file = file.to_string_lossy().into_owned();
            for step in &mut case.steps {
                match step {
                    portable_conformance::Step::Find(find) => {
                        find.deadline_ms = portable_contract::DEADLINE_MS.1;
                    }
                    portable_conformance::Step::Read(read) => {
                        read.deadline_ms = portable_contract::DEADLINE_MS.1;
                    }
                    _ => {}
                }
            }
            let unmasked = super::sequences::Unmasked::default();
            let masked = (case.steps.iter()).any(|step| {
                super::sequences::MASK
                    .iter()
                    .any(|it| (it.holds)(step, unmasked))
            });
            if masked || !super::shared_cases::carried(&case) {
                lines.push(format!("{label}\t{file}\tnot carried"));
                continue;
            }
            let sequence = super::sequences::Sequence {
                scan_bound: case.scan_bound,
                steps: case.steps,
                unmasked,
            };
            let mut scripted = ScriptedProvider::both_versions()
                .with_capture()
                .with_write();
            seed += 1;
            let line = match super::sequences::run(seed, &sequence, &mut scripted, &mut real) {
                Ok(_) => format!("{label}\t{file}\talike"),
                Err(difference) => {
                    let text = difference.to_string().replace(['\n', '\t'], " ");
                    format!("{label}\t{file}\tdiffer\t{text}")
                }
            };
            lines.push(line);
        }
    }
    real.stop().expect("the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    std::fs::write(
        Path::new(&out).join("compared.tsv"),
        lines.join("\n") + "\n",
    )
    .expect("the record is written");
}
