//! The suite against a stub provider: the three results of a case, the run that fails when a listed
//! capability's case goes unserved, the files refused before any call, and the report's names.

mod stub;

use std::path::{Path, PathBuf};

use portable_conformance::{
    Case, CaseResult, Needed, NotServed, Report, Step, load_cases, run, run_dir,
};
use portable_contract::{Capability, MAX_LINE_BYTES, MAX_REVISION, Operation};
use serde_json::Value;
use stub::{BUILD, Fault, Stub, capability, memory_only};

const HOST_REVISION: &str = "0123456789abcdef0123456789abcdef01234567";

const PASSES: &str = "find returns a seeded memory and read returns its text";
const FAILS: &str = "an expectation the answer does not meet fails the case";
const NOT_SERVED: &str = "a source served from derived state answers stale while it is behind";
const SCAN_BOUND: &str = "the scan bound leaves a handful of memories partly read";
const RESTART: &str = "a pair stored before a restart of the gateway still reads";
const ISOLATION: &str = "another workspace's memory changes no answer of a binding";
const REFUSALS: &str = "requests outside the binding or the contract are denied or refused, and a lost store is unavailable";
const CHANGED: &str =
    "a corrected memory reads changed at its first pair and content at its latest";

fn cases(dir: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cases")
        .join(dir)
}

fn sample_run(stub: &mut Stub) -> Report {
    run_dir(stub, &cases("sample"), HOST_REVISION).expect("the sample cases load")
}

fn result<'r>(report: &'r Report, name: &str) -> &'r CaseResult {
    &report
        .cases
        .iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("the report holds {name:?}"))
        .result
}

fn derived_find() -> Needed {
    Needed {
        source: "derived".into(),
        operation: Operation::Find,
    }
}

#[test]
fn one_sample_case_passes_one_fails_and_one_is_not_served() {
    let report = sample_run(&mut Stub::new(memory_only));
    assert_eq!(result(&report, PASSES), &CaseResult::Pass);
    assert!(
        matches!(
            result(&report, FAILS),
            CaseResult::Fail { step: Some(3), .. }
        ),
        "{report:?}"
    );
    let capability = derived_find();
    assert_eq!(
        result(&report, NOT_SERVED),
        &CaseResult::NotServed {
            capability: capability.clone()
        }
    );
    let listed = NotServed {
        case: NOT_SERVED.into(),
        capability,
    };
    assert_eq!(report.not_served, vec![listed]);
    assert!(report.listed_but_not_served.is_empty());
    assert!(!report.passed, "a failed case fails the run");
}

#[test]
fn the_scan_bound_restart_correction_isolation_and_refusal_cases_pass() {
    let report = sample_run(&mut Stub::new(memory_only));
    for name in [SCAN_BOUND, RESTART, CHANGED, ISOLATION, REFUSALS] {
        assert_eq!(result(&report, name), &CaseResult::Pass, "{name}");
    }
}

/// These sample cases set a passing baseline, so a provider fault can change the run's verdict.
fn passing_cases() -> Vec<Case> {
    let mut cases = load_cases(&cases("sample")).expect("the sample cases load");
    cases.retain(|case| case.name != FAILS);
    cases
}

fn faulty(fault: Fault) -> Stub {
    let mut stub = Stub::new(memory_only);
    stub.fault = Some(fault);
    stub
}

#[test]
fn each_sample_case_fails_on_a_provider_that_breaks_what_it_checks() {
    let cases = passing_cases();
    assert!(run(&mut Stub::new(memory_only), &cases, HOST_REVISION).passed);
    let broken = [
        (Fault::Unbounded, SCAN_BOUND, 6),
        // The first comparison that fails is the one by `equal_to` alone.
        (Fault::Leaky, ISOLATION, 7),
        (Fault::LeakyReads, ISOLATION, 8),
        (Fault::Reversed, PASSES, 5),
        (Fault::WrongId, PASSES, 4),
        (Fault::WrongFindId, PASSES, 5),
        (Fault::WrongReadId, PASSES, 6),
        (Fault::DropsRefusalIds, REFUSALS, 5),
        (Fault::ResultsAhead, ISOLATION, 4),
        (Fault::ResultOutOfBounds, PASSES, 5),
        (Fault::ForeignResult, ISOLATION, 4),
        (Fault::DropsReports, ISOLATION, 4),
        (Fault::FindsRetired, CHANGED, 8),
        (Fault::ResultsWhenLost, REFUSALS, 12),
        (Fault::CompleteWhenLost, REFUSALS, 12),
        (Fault::ServesMalformedFind, REFUSALS, 5),
        (Fault::RefusesFind, PASSES, 5),
        (Fault::FailsFinds, PASSES, 5),
        (Fault::AnyRevision, CHANGED, 4),
        (Fault::ContentAtOtherRevision, PASSES, 6),
        (Fault::WrongSummary, PASSES, 6),
        (Fault::WrongLineage, PASSES, 6),
        (Fault::WrongSourceKind, PASSES, 6),
        (Fault::ForeignScope, RESTART, 3),
        (Fault::ChangedAhead, CHANGED, 4),
        (Fault::ChangedOtherKey, CHANGED, 4),
        (Fault::MissingWhenLost, REFUSALS, 13),
        (Fault::ServesMalformedRead, REFUSALS, 6),
        (Fault::RefusesRead, PASSES, 6),
        (Fault::ForgetsOnClose, RESTART, 6),
        (Fault::UnofferedVersion, RESTART, 2),
        (Fault::WrongPrincipal, PASSES, 4),
        (Fault::EmptyHandle, PASSES, 4),
        (Fault::LongHandle, PASSES, 4),
        (Fault::UnlistedVersions, REFUSALS, 10),
        (Fault::OverlappingVersions, REFUSALS, 10),
        (Fault::ZeroVersion, REFUSALS, 10),
        (Fault::EmptyVersions, REFUSALS, 10),
        (Fault::VersionsOnRefusal, REFUSALS, 9),
        (Fault::BindsTwice, REFUSALS, 9),
        (Fault::OtherRefusal, REFUSALS, 9),
        (Fault::RefusesBinds, PASSES, 4),
        (Fault::Rekeys, CHANGED, 2),
        (Fault::KeepsRevision, CHANGED, 2),
        (Fault::SharedKey, PASSES, 2),
        (Fault::StoresNoPair, PASSES, 1),
        (Fault::RevisionOutOfBounds, PASSES, 1),
        (Fault::LongKey, PASSES, 1),
        (Fault::LongScope, PASSES, 4),
        (Fault::MiscasedSource, PASSES, 4),
        (Fault::RepeatsResult, PASSES, 5),
        (Fault::UnknownGap, SCAN_BOUND, 6),
    ];
    for (fault, name, step) in broken {
        let report = run(&mut faulty(fault), &cases, HOST_REVISION);
        assert!(
            matches!(result(&report, name), CaseResult::Fail { step: Some(at), .. } if *at == step),
            "{fault:?}: {:?}",
            result(&report, name)
        );
        assert!(!report.passed, "{fault:?}");
    }
    let report = run(&mut faulty(Fault::FailsFinds), &cases, HOST_REVISION);
    assert!(
        matches!(result(&report, PASSES), CaseResult::Fail { reason, .. } if reason.contains("the stub's Find broke"))
    );
    assert_eq!(result(&report, RESTART), &CaseResult::Pass);
    let report = run(&mut faulty(Fault::WrongId), &cases, HOST_REVISION);
    let failed =
        |case: &portable_conformance::CaseReport| matches!(case.result, CaseResult::Fail { .. });
    assert!(report.cases.iter().all(failed), "{report:?}");
}

#[test]
fn a_failed_case_names_the_rule_or_the_bound_its_provider_broke() {
    let cases = passing_cases();
    let past = format!(
        "a result names the revision {}, over MAX_REVISION",
        MAX_REVISION + 1
    );
    let named = [
        (Fault::Rekeys, CHANGED, "a correction keeps its key"),
        (
            Fault::ChangedOtherKey,
            CHANGED,
            "a correction keeps its key",
        ),
        (
            Fault::KeepsRevision,
            CHANGED,
            "gives the memory another revision",
        ),
        (
            Fault::LongKey,
            PASSES,
            "a key of 513 bytes, outside KEY_BYTES, 1 to 512 bytes",
        ),
        (Fault::RevisionOutOfBounds, PASSES, "over MAX_REVISION"),
        (Fault::ResultOutOfBounds, PASSES, past.as_str()),
        (
            Fault::EmptyHandle,
            PASSES,
            "holds 0 bytes, outside HANDLE_BYTES, 1 to 128",
        ),
        (
            Fault::LongHandle,
            PASSES,
            "holds 129 bytes, outside HANDLE_BYTES",
        ),
        (
            Fault::LongScope,
            PASSES,
            "outside NAME_BYTES, 1 to 256 bytes",
        ),
        (
            Fault::MiscasedSource,
            PASSES,
            "a capability of no source name",
        ),
        (Fault::RepeatsResult, PASSES, "lists one record twice"),
        (
            Fault::UnknownGap,
            SCAN_BOUND,
            "a word the contract never sends",
        ),
    ];
    for (fault, name, words) in named {
        let report = run(&mut faulty(fault), &cases, HOST_REVISION);
        assert!(
            matches!(result(&report, name), CaseResult::Fail { reason, .. } if reason.contains(words)),
            "{fault:?}: {:?}",
            result(&report, name)
        );
    }
}

#[test]
fn a_case_with_no_call_supplies_no_pass_to_a_run_whose_other_cases_are_not_served() {
    let setup_only = r#"{"name": "setup", "steps": [{"workspace": {"name": "a"}}]}"#;
    let empty = r#"{"name": "empty", "steps": []}"#;
    let cases: Vec<Case> = [TWO_BINDS, setup_only, empty]
        .iter()
        .map(|text| serde_json::from_str(text).unwrap())
        .collect();
    let mut stub = Stub::new(|_| vec![]);
    let report = run(&mut stub, &cases, HOST_REVISION);
    assert_eq!(report.cases.len(), 3, "{report:?}");
    assert!(matches!(
        report.cases[0].result,
        CaseResult::NotServed { .. }
    ));
    for case in &report.cases[1..] {
        assert!(
            matches!(&case.result, CaseResult::Fail { step: None, reason } if reason.contains("makes no call")),
            "{report:?}"
        );
    }
    assert!(!report.passed, "{report:?}");
    assert_eq!(stub.calls, 4, "the not-served case's own calls alone");
}

#[test]
fn a_case_catches_a_provider_that_stops_at_the_limit_answers_off_its_pair_or_reuses_a_revision() {
    let bind = r#"{"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
        "versions": [1], "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}}"#;
    let put = |memory: &str| {
        format!(
            r#"{{"put": {{"memory": "{memory}", "workspace": "a", "category": "c", "summary": "q",
              "rationale": "r", "writer": "w", "lineage": "l"}}}}"#
        )
    };
    let find = r#""gateway": "g", "query": "q", "sources": ["memory"], "deadline_ms": 1000"#;
    let prefix = format!(
        r#"{{"name": "prefix", "steps": [{{"workspace": {{"name": "a"}}}}, {}, {}, {}, {bind},
          {{"find": {{{find}, "limit": 5, "name": "all", "expect": {{"count": 3}}}}}},
          {{"find": {{{find}, "limit": 2, "expect": {{"prefix_of": "all"}}}}}}]}}"#,
        put("m1"),
        put("m2"),
        put("m3")
    );
    let ahead = format!(
        r#"{{"name": "ahead", "steps": [{{"workspace": {{"name": "a"}}}}, {}, {bind},
          {{"read": {{"gateway": "g", "source": "memory", "key": {{"ahead": "m1"}}, "deadline_ms": 1000,
            "expect": {{"outcome": "changed", "memory": "m1"}}}}}}]}}"#,
        put("m1")
    );
    let correct = r#"{"correct": {"memory": "m1", "summary": "q2", "rationale": "r2"}}"#;
    let twice_corrected = format!(
        r#"{{"name": "twice", "steps": [{{"workspace": {{"name": "a"}}}}, {}, {correct}, {correct}, {bind}]}}"#,
        put("m1")
    );
    let read =
        r#""gateway": "g", "source": "memory", "key": {"latest": "m1"}, "deadline_ms": 1000"#;
    let equal_reads = format!(
        r#"{{"name": "equal", "steps": [{{"workspace": {{"name": "a"}}}}, {}, {bind},
          {{"read": {{{read}, "name": "x", "expect": {{}}}}}},
          {{"read": {{{read}, "expect": {{"equal_to": "x"}}}}}}]}}"#,
        put("m1")
    );
    let only =
        |operation: &str| bind.replace(r#"["find", "read"]"#, &format!(r#"["{operation}"]"#));
    let unmatched = find.replace(r#""q""#, r#""zz""#);
    let ungranted_find = format!(
        r#"{{"name": "find", "steps": [{{"workspace": {{"name": "a"}}}}, {}, {},
          {{"find": {{{unmatched}, "limit": 5, "expect": {{"count": 0}}}}}}]}}"#,
        put("m1"),
        only("read")
    );
    let ungranted_read = format!(
        r#"{{"name": "read", "steps": [{{"workspace": {{"name": "a"}}}}, {}, {},
          {{"read": {{{read}, "name": "x", "expect": {{}}}}}},
          {{"read": {{{read}, "expect": {{"equal_to": "x"}}}}}}]}}"#,
        put("m1"),
        only("find")
    );
    let mut at_most = faulty(Fault::RevisionAtMax);
    assert_eq!(
        alone(&mut at_most, &ahead),
        CaseResult::Pass,
        "a revision below the most"
    );
    for (case, fault, step) in [
        (&prefix, Fault::StopsAtLimit, 6),
        (&ahead, Fault::ContentAhead, 3),
        (&twice_corrected, Fault::ReusesRevision, 3),
        (&equal_reads, Fault::ContentAtOtherRevision, 3),
        (&ungranted_find, Fault::IgnoresGrant, 3),
        (&ungranted_read, Fault::IgnoresGrant, 3),
    ] {
        assert_eq!(alone(&mut Stub::new(memory_only), case), CaseResult::Pass);
        assert!(
            matches!(alone(&mut faulty(fault), case), CaseResult::Fail { step: Some(at), .. } if at == step),
            "{fault:?}"
        );
    }
}

fn alone(stub: &mut Stub, case: &str) -> CaseResult {
    let case: Case = serde_json::from_str(case).unwrap();
    let report = run(stub, &[case], HOST_REVISION);
    report.cases[0].result.clone()
}

const TWO_BINDS: &str = r#"{"name": "t", "capability": {"source": "derived", "operation": "find"}, "steps": [
    {"workspace": {"name": "a"}},
    {"bind": {"gateway": "v", "workspace": "a", "principal": "p", "host_session": "s", "versions": [7],
      "sources": ["derived"], "operations": ["find"], "expect": {"refused": "unsupported_version"}}},
    {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
      "sources": ["derived"], "operations": ["find"], "expect": {"bound": {}}}},
    {"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
      "sources": ["derived"], "operations": ["find"], "expect": {"bound": {}}}}]}"#;

#[test]
fn the_first_accepted_bind_alone_classes_a_case_and_a_case_with_no_capability_runs() {
    fn derived_first(bind: usize) -> Vec<portable_contract::Capability> {
        if bind == 0 {
            vec![capability("derived")]
        } else {
            vec![]
        }
    }
    fn derived_second(bind: usize) -> Vec<portable_contract::Capability> {
        if bind == 1 {
            vec![capability("derived")]
        } else {
            vec![]
        }
    }
    // The refused Bind lists nothing, so a suite that classed by it would leave the case unserved.
    assert_eq!(
        alone(&mut Stub::new(derived_first), TWO_BINDS),
        CaseResult::Pass
    );
    assert_eq!(
        alone(&mut Stub::new(derived_second), TWO_BINDS),
        CaseResult::NotServed {
            capability: derived_find()
        }
    );
    fn derived_read_only(_bind: usize) -> Vec<Capability> {
        let mut read_only = capability("derived");
        read_only.operations = vec![Operation::Read];
        vec![read_only]
    }
    assert_eq!(
        alone(&mut Stub::new(derived_read_only), TWO_BINDS),
        CaseResult::NotServed {
            capability: derived_find()
        }
    );
    let no_capability = TWO_BINDS.replace(
        r#""capability": {"source": "derived", "operation": "find"}, "#,
        "",
    );
    assert_eq!(
        alone(&mut Stub::new(|_| vec![]), &no_capability),
        CaseResult::Pass
    );
}

#[test]
fn a_line_over_the_bound_is_refused_without_a_request_id_and_the_case_passes() {
    let text = r#"{"name": "t", "steps": [
        {"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
          "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}},
        {"find": {"gateway": "g", "query": "kilo", "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
          "expect": {"refused": "malformed_request"}}}]}"#;
    let mut case: Case = serde_json::from_str(text).unwrap();
    let Step::Find(find) = &mut case.steps[2] else {
        panic!("step 2 is a Find")
    };
    let pad = Value::String("x".repeat(MAX_LINE_BYTES));
    find.extra.insert("pad".into(), pad);
    let report = run(&mut Stub::new(memory_only), &[case], HOST_REVISION);
    assert_eq!(report.cases[0].result, CaseResult::Pass, "{report:?}");
}

#[test]
fn the_suite_sends_an_unwritten_key_outside_the_keys_the_provider_issued() {
    let mut stub = Stub::new(memory_only);
    stub.unwritten_keys = true;
    let report = run(&mut stub, &passing_cases(), HOST_REVISION);
    assert_eq!(result(&report, ISOLATION), &CaseResult::Pass, "{report:?}");
}

#[test]
fn a_provider_root_out_of_bounds_fails_every_case_before_any_step() {
    let cases = passing_cases();
    for root in [
        "relative".to_owned(),
        format!("/{}", "r".repeat(3840)),
        "/stub\0root".to_owned(),
    ] {
        let mut stub = Stub::new(memory_only);
        stub.root = root;
        let report = run(&mut stub, &cases, HOST_REVISION);
        let before_any_step = |case: &portable_conformance::CaseReport| {
            matches!(case.result, CaseResult::Fail { step: None, .. })
        };
        assert!(report.cases.iter().all(before_any_step), "{report:?}");
        assert_eq!(stub.calls, cases.len(), "open alone is called");
        assert_eq!(
            serde_json::to_value(&report).unwrap()["cases"][0]["step"],
            Value::Null
        );
    }
    let mut stub = Stub::new(memory_only);
    stub.root = format!("/{}", "r".repeat(3839));
    assert!(run(&mut stub, &cases, HOST_REVISION).passed);
}

#[test]
fn a_provider_that_lists_a_capability_and_leaves_its_case_unserved_fails_the_run() {
    let mut honest = Stub::new(memory_only);
    let report = run(&mut honest, &passing_cases(), HOST_REVISION);
    assert!(
        report.passed,
        "a capability no Bind lists leaves the run green: {report:?}"
    );
    assert_eq!(report.not_served.len(), 1);

    // The derived case's own Bind is the run's second, and lists only `memory`. One run lists the derived source
    // on the first Bind alone, before the case; the other on the third and later Binds alone, after it.
    fn before_the_case(bind: usize) -> Vec<portable_contract::Capability> {
        if bind == 0 {
            vec![capability("memory"), capability("derived")]
        } else {
            memory_only(bind)
        }
    }
    fn after_the_case(bind: usize) -> Vec<portable_contract::Capability> {
        if bind >= 2 {
            vec![capability("memory"), capability("derived")]
        } else {
            memory_only(bind)
        }
    }
    for listing in [before_the_case as stub::Listing, after_the_case] {
        let report = run(&mut Stub::new(listing), &passing_cases(), HOST_REVISION);
        assert_eq!(
            report.listed_but_not_served,
            vec![NotServed {
                case: NOT_SERVED.into(),
                capability: derived_find(),
            }]
        );
        assert!(!report.passed);
    }

    let mut serving = Stub::new(|_| vec![capability("memory"), capability("derived")]);
    let report = run(&mut serving, &passing_cases(), HOST_REVISION);
    assert_eq!(result(&report, NOT_SERVED), &CaseResult::Pass);
    assert!(report.passed && report.not_served.is_empty(), "{report:?}");
    let mut ids = serving.received_ids.clone();
    ids.sort();
    ids.dedup();
    assert_eq!(
        ids.len(),
        serving.received_ids.len(),
        "every call carries a fresh request id"
    );
}

#[test]
fn a_run_in_which_no_case_passed_fails_and_an_unchecked_case_fails_before_any_call() {
    let mut stub = Stub::new(|_| vec![]);
    let case: portable_conformance::Case = serde_json::from_str(TWO_BINDS).unwrap();
    let report = run(&mut stub, &[case], HOST_REVISION);
    assert!(matches!(
        report.cases[0].result,
        CaseResult::NotServed { .. }
    ));
    assert!(report.listed_but_not_served.is_empty());
    assert!(!report.passed, "a run with nothing passed is not green");

    let unchecked = r#"{"name": "t", "steps": [{"put": {"memory": "m", "workspace": "nowhere",
        "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}]}"#;
    let case: portable_conformance::Case = serde_json::from_str(unchecked).unwrap();
    let mut stub = Stub::new(memory_only);
    let report = run(&mut stub, &[case], HOST_REVISION);
    assert!(
        matches!(report.cases[0].result, CaseResult::Fail { step: None, .. }),
        "{report:?}"
    );
    assert_eq!(stub.calls, 0);
    let no_source_name = TWO_BINDS.replace(
        r#""source": "derived", "operation""#,
        r#""source": "Derived", "operation""#,
    );
    let case: portable_conformance::Case = serde_json::from_str(&no_source_name).unwrap();
    let report = run(&mut stub, &[case], HOST_REVISION);
    assert!(
        matches!(&report.cases[0].result, CaseResult::Fail { step: None, reason } if reason.contains("no source name")),
        "{report:?}"
    );
    assert_eq!(stub.calls, 0);
}

#[test]
fn the_report_names_the_contract_version_the_build_and_the_host_revision() {
    let report = sample_run(&mut Stub::new(memory_only));
    assert_eq!(report.contract_version, 1);
    assert_eq!(report.build, BUILD);
    assert_eq!(report.host_revision, HOST_REVISION);
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(json["contract_version"], 1);
    assert_eq!(json["build"], BUILD);
    assert_eq!(json["host_revision"], HOST_REVISION);
    assert_eq!(
        json["not_served"],
        serde_json::json!([{"case": NOT_SERVED, "capability": {"source": "derived", "operation": "find"}}])
    );
}

#[test]
fn a_refused_case_file_fails_the_suite_before_any_call() {
    let mut dirs: Vec<(PathBuf, &str, bool)> = [
        "unknown-statement",
        "unknown-field",
        "unknown-word",
        "unmeetable",
        "no-accepted-bind",
    ]
    .map(|dir| (cases(dir), "", false))
    .into();
    let valid = std::fs::read_to_string(cases("unknown-field").join("a-valid.json")).unwrap();
    let capability = r#""capability": {"source": "Memory", "operation": "find"}, "steps""#;
    let twice = r#"{"name": "t", "steps": [{"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
          "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}},
        {"find": {"gateway": "g", "query": "q", "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
          "expect": {"sources": [{"source": "memory", "outcome": "bogus", "outcome": "complete",
            "freshness": "current"}]}}}]}"#;
    let refused = [
        (
            "no-steps",
            r#"{"name": "t", "steps": []}"#.to_owned(),
            "makes no call",
        ),
        ("word-twice", twice.to_owned(), "twice"),
        (
            "no-call",
            r#"{"name": "t", "steps": [{"workspace": {"name": "a"}}]}"#.to_owned(),
            "makes no call",
        ),
        (
            "no-source-name",
            valid.replacen(r#""steps""#, capability, 1),
            "is no source name",
        ),
        (
            "member-twice",
            valid.replacen(
                r#""find"]"#,
                r#""find"], "extra": {"user": "u", "user": "v"}"#,
                1,
            ),
            "twice",
        ),
    ];
    for (name, text, reason) in refused {
        let process = std::process::id();
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("suite-{name}-{process}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a-valid.json"), &valid).unwrap();
        std::fs::write(dir.join("b-refused.json"), text).unwrap();
        dirs.push((dir, reason, true));
    }
    for (dir, reason, made) in dirs {
        let mut stub = Stub::new(memory_only);
        let error = run_dir(&mut stub, &dir, HOST_REVISION)
            .expect_err(&format!("the cases of {} are refused", dir.display()));
        let named = error.file.ends_with("b-refused.json") && error.reason.contains(reason);
        assert!(named, "{error}");
        assert_eq!(
            stub.calls, 0,
            "{error}: no provider call precedes the refusal"
        );
        if made {
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }
}

/// Every JSON number of a value.
fn numbers(value: &Value, found: &mut Vec<u64>) {
    match value {
        Value::Number(number) => found.extend(number.as_u64()),
        Value::Array(items) => items.iter().for_each(|item| numbers(item, found)),
        Value::Object(members) => members.values().for_each(|item| numbers(item, found)),
        _ => {}
    }
}

#[test]
fn no_sample_case_or_test_holds_a_key_handle_or_revision_the_provider_issued() {
    let mut stub = Stub::new(memory_only);
    let _ = sample_run(&mut stub);
    assert!(!stub.issued_keys.is_empty() && !stub.issued_handles.is_empty());
    let mut texts = vec![
        include_str!("suite.rs").to_owned(),
        include_str!("cases.rs").to_owned(),
    ];
    for entry in std::fs::read_dir(cases("sample")).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let mut found = Vec::new();
        numbers(&serde_json::from_str(&text).unwrap(), &mut found);
        assert!(
            found
                .iter()
                .all(|number| !stub.issued_revisions.contains(number)),
            "{text}"
        );
        texts.push(text);
    }
    for text in &texts {
        for issued in stub.issued_keys.iter().chain(&stub.issued_handles) {
            assert!(
                !text.contains(issued.as_str()),
                "{issued} stands in a case or a test"
            );
        }
        for revision in &stub.issued_revisions {
            assert!(
                !text.contains(&revision.to_string()),
                "{revision} stands in a case or a test"
            );
        }
    }
}
