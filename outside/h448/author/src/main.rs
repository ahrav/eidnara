//! `author-run <dir> <mode> [<report.json>]`: what the suite says of a directory of case files, as its author reads it.
//! It prints `REFUSED` with the loader's words, or `LOADED` with the count, one `CASE` line for each case and one `RUN`
//! line, and writes the report as JSON where a third argument names a file. The modes are the scripted provider's own:
//! `release`, `memory`, `both` and `write`.

use portable_conformance::{CaseResult, ScriptedProvider, load_cases, run};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (Some(dir), Some(mode)) = (args.get(1), args.get(2)) else {
        eprintln!("usage: author-run <dir> <release|memory|both|write> [<report.json>]");
        std::process::exit(2);
    };
    let cases = match load_cases(std::path::Path::new(dir)) {
        Ok(cases) => cases,
        Err(error) => {
            println!("REFUSED\t{error}");
            std::process::exit(3);
        }
    };
    println!("LOADED\t{}", cases.len());
    let mut provider = match mode.as_str() {
        "release" => ScriptedProvider::new(),
        "memory" => ScriptedProvider::memory_only(),
        "both" => ScriptedProvider::both_versions(),
        "write" => ScriptedProvider::optional_operations().with_write(),
        other => {
            eprintln!("no mode {other}");
            std::process::exit(2);
        }
    };
    let report = run(&mut provider, &cases, "h448-author");
    for case in &report.cases {
        let name: String = case.name.chars().take(70).collect();
        let result = match &case.result {
            CaseResult::Pass => "pass".to_owned(),
            other => format!("{other:?}"),
        };
        println!("CASE\t{name}\t{result}");
    }
    println!(
        "RUN\tpassed={}\tcases={}\tnot_served={}\tcontract_version={}\tbound_versions={:?}\tbuild={}\thost_revision={}",
        report.passed,
        report.cases.len(),
        report.not_served.len(),
        report.contract_version,
        report.bound_versions,
        report.build,
        report.host_revision
    );
    if let Some(out) = args.get(3) {
        let text = serde_json::to_string_pretty(&report).expect("the report encodes");
        std::fs::write(out, text).expect("the report is written");
    }
    std::process::exit(if report.passed { 0 } else { 1 });
}
