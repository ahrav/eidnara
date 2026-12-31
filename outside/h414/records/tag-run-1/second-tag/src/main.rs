//! Outside seat h414: one joint run at the release's tag. It runs the release's case directory on the scripted provider
//! or on the pinned build, at the interface or through a client's program, plain or with every variation of the tag.
//!
//! `second-tag <scripted|pinned> <interface|program|program-varied> <out.json> [program word...]`, with
//! `H414_HOST_REVISION`, `H414_DATA` (a data root for the pinned build) and `H414_PIPES` in the environment.

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;

use portable_conformance::{
    BuildProvider, Provider, Report, ScriptedProvider, ThroughProgram, Variation, fixtures_dir, run_dir,
};

fn named(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{name} is not set"))
}

fn joint<P: Provider + Send + 'static>(provider: P, road: &str, program: Vec<OsString>, ended: fn(&mut P)) -> Report {
    let (fixtures, host) = (fixtures_dir(), named("H414_HOST_REVISION"));
    if road == "interface" {
        let mut provider = provider;
        let report = run_dir(&mut provider, &fixtures, &host);
        ended(&mut provider);
        return report.expect("the case files load");
    }
    let through = ThroughProgram::new(provider, program, Vec::new(), PathBuf::from(named("H414_PIPES")));
    let mut through = match road {
        "program" => through,
        "program-varied" => through.varied(&Variation::ALL),
        other => panic!("no road {other}"),
    };
    let report = run_dir(&mut through, &fixtures, &host);
    match through.into_inner() {
        Ok(mut provider) => ended(&mut provider),
        Err(failure) => eprintln!("second-tag: the program's end: {}", failure.0),
    }
    report.expect("the case files load")
}

fn main() {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let word = |at: usize| args[at].to_str().expect("a word").to_owned();
    let (provider, road, out) = (word(0), word(1), PathBuf::from(&args[2]));
    let program = args[3..].to_vec();
    let report = match provider.as_str() {
        "scripted" => joint(ScriptedProvider::new(), &road, program, |_| ()),
        "pinned" => {
            let fixtures = fixtures_dir();
            let repository = fixtures.ancestors().nth(3).expect("the checkout that cargo made");
            let data = PathBuf::from(named("H414_DATA"));
            let provider = BuildProvider::from_release(repository, &data).expect("the pinned build");
            joint(provider, &road, program, |provider| provider.stop().expect("the daemon stops"))
        }
        other => panic!("no provider {other}"),
    };
    let text = serde_json::to_string_pretty(&report).expect("the report as JSON");
    std::fs::write(&out, text + "\n").expect("the report's file");
    let value = serde_json::to_value(&report).expect("the report as a value");
    let count = |word: &str| {
        let cases = value["cases"].as_array().expect("the cases");
        cases.iter().filter(|case| case["result"] == word).count()
    };
    println!(
        "passed={} cases={} pass={} fail={} not_served={} contract_version={} build={} host_revision={}",
        report.passed, report.cases.len(), count("pass"), count("fail"), report.not_served.len(),
        report.contract_version, report.build, report.host_revision,
    );
}
