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
