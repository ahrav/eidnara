//! Seat h367's run: version 2's case files on the scripted provider, at the interface and behind `ThroughProgram` with the
//! program its arguments name. usage: h367_v2_through_program <scratch directory> <program> [its arguments]
use std::ffi::OsString;
use std::path::PathBuf;

use portable_conformance::{
    Provider, Report, ScriptedProvider, ThroughProgram, fixtures_version_2_dir, run_dir,
};

fn tally(name: &str, report: &Report) {
    let value = serde_json::to_value(report).expect("a report encodes");
    let cases = value["cases"].as_array().cloned().unwrap_or_default();
    let (mut passed, mut failed, mut not_served) = (0, 0, 0);
    for case in &cases {
        let text = case.to_string();
        let word = if case["result"] == "pass" {
            passed += 1;
            "passed"
        } else if case["result"] != "fail" {
            not_served += 1;
            "not_served"
        } else {
            failed += 1;
            "failed"
        };
        if text.contains("capture") || text.contains("summarize") {
            let short: String = text.chars().take(420).collect();
            println!("{name}: {word}: {short}");
        }
    }
    println!("{name}: {} cases: {passed} passed, {failed} failed, {not_served} not served", cases.len());
    println!("{name}: report: {value}");
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let scratch = PathBuf::from(args.next().expect("a scratch directory"));
    let program: Vec<OsString> = args.collect();
    let dir = fixtures_version_2_dir();
    let mut direct = ScriptedProvider::optional_operations().with_write();
    let report = run_dir(&mut direct, &dir, "h367").expect("the case files load");
    tally("at the interface", &report);
    let provider = ScriptedProvider::optional_operations().with_write();
    let mut through = ThroughProgram::new(provider, program, Vec::new(), scratch);
    let report = run_dir(&mut through, &dir, "h367").expect("the case files load");
    tally("through the program", &report);
    let _ = through.build_identity();
}
