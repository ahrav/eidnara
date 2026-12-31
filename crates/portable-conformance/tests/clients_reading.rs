//! The suite over a build later than itself, whose answers the real build's provider reads as a client does: a launcher
//! that stands in for such a build, and what the suite's report says of an added member and of an unknown word.
#![cfg(target_os = "linux")]

use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use portable_conformance::{BuildProvider, Case, CaseResult, Launch, Report, run};
use serde_json::json;

/// Answers each lifecycle command as the product does on success. Its gateway binds each Bind and answers each Find with
/// no result and one report of `memory`, whose members behind the source are those of `REPORT`, under the ids it was sent.
const LAUNCHER: &str = r#"#!/bin/sh
sent() { printf '%s\n' "$line" | sed "s/.*\"$1\":\"\([^\"]*\)\".*/\1/"; }
case "$1" in
  start) echo '{"ok":true,"state":"running","reason":"started"}' ;;
  stop) echo '{"ok":true,"state":"stopped","reason":"stopped"}' ;;
  search) echo '{"kind":"status"}' ;;
  gateway)
    while read -r line; do
      case "$line" in
        *'"query":'*) echo "{\"request_id\":\"$(sent request_id)\",\"results\":[],\"sources\":[{\"source\":\"memory\",$REPORT}]}" ;;
        *) echo "{\"request_id\":\"$(sent request_id)\",\"version\":1,\"handle\":\"h\",\"capabilities\":[{\"source\":\"memory\",\"operations\":[\"find\",\"read\"]}],\"scope\":{\"workspace\":\"$(sent workspace)\",\"principal\":\"p\"}}" ;;
      esac
    done ;;
esac
"#;

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The report of one case, a Bind and a Find that expects no result, over the launcher whose Find reports `report`.
fn read_as_a_client(report: &str) -> Report {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH);
    let nanos = nanos.expect("a time past the epoch").as_nanos();
    let name = format!("clients-reading-{}-{nanos:x}", std::process::id());
    let scratch = Scratch(std::env::temp_dir().join(name));
    let mut private = std::fs::DirBuilder::new();
    private.mode(0o700);
    let data = scratch.0.join("data");
    for directory in [&scratch.0, &data] {
        private.create(directory).expect("a new directory");
    }
    let launcher = scratch.0.join("launcher");
    let mut file = std::fs::OpenOptions::new();
    let file = file.write(true).create_new(true).mode(0o700);
    let mut file = file.open(&launcher).expect("a new program");
    std::io::Write::write_all(&mut file, LAUNCHER.as_bytes()).expect("the launcher");
    drop(file);
    let launch = Launch {
        launcher,
        start_args: Vec::new(),
        env: vec![("REPORT".into(), report.into())],
    };
    let case = json!({"name": "a bind and a find", "steps": [
        {"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
            "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}},
        {"find": {"gateway": "g", "query": "kilo", "sources": ["memory"], "limit": 1, "deadline_ms": 5000,
            "expect": {"count": 0}}}
    ]});
    let case: Case = serde_json::from_value(case).expect("a case");
    let mut provider = BuildProvider::new(launch, &data).expect("the provider");
    provider.read_as_a_client();
    let report = run(&mut provider, &[case], "clients-reading");
    provider.stop().expect("the gateway closes");
    report
}

/// A case passes over an added member, which the report lists, and fails at the answer that holds an unknown gap, which
/// the report lists by the member that holds it. Over an unknown outcome, which a client reads as `unavailable`, the case
/// passes and the report lists the outcome's member. Where a `freshness` stands ahead of the unknown outcome, the case
/// passes and the report lists the `freshness`, which the fallback does not carry, and not the outcome. The case, whose
/// expectation names no gap, passes with a word that the suite knows. Rejects a reading that passes a case over an
/// unknown word in silence, one that fails it over an added member, one that fails a call over a word whose fallback
/// the contract sends, and one that lists an unknown word's own member wherever the word stands.
#[test]
fn a_case_passes_over_an_added_member_and_fails_at_an_unknown_word() {
    let partial = |gap: &str, more: &str| {
        format!(r#""outcome":"partial","gap":"{gap}","freshness":"current"{more}"#)
    };
    let known = read_as_a_client(&partial("deadline", ""));
    assert_eq!(known.cases[0].result, CaseResult::Pass);
    assert_eq!(known.passed_over, Vec::<String>::new());

    let added = read_as_a_client(&partial("deadline", r#","more":1"#));
    assert_eq!(added.cases[0].result, CaseResult::Pass);
    assert_eq!(added.passed_over, ["sources[0].more"]);
    assert!(added.passed);

    let word = read_as_a_client(&partial("a_gap_of_a_later_build", ""));
    let result = &word.cases[0].result;
    assert!(
        matches!(result, CaseResult::Fail { step: Some(2), .. }),
        "{result:?}"
    );
    assert_eq!(word.passed_over, ["sources[0].gap"]);
    assert!(!word.passed);

    let outcome = read_as_a_client(r#""outcome":"an_outcome_of_a_later_build""#);
    assert_eq!(outcome.cases[0].result, CaseResult::Pass);
    assert_eq!(outcome.passed_over, ["sources[0].outcome"]);
    assert!(outcome.passed);

    let beside = read_as_a_client(r#""freshness":"current","outcome":"sampled""#);
    assert_eq!(beside.cases[0].result, CaseResult::Pass);
    assert_eq!(beside.passed_over, ["sources[0].freshness"]);
}
