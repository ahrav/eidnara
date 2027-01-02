//! The suite against a stub provider: the three results of a case, the run that fails when a listed
//! capability's case goes unserved, the files refused before any call, and the report's names.

mod stub;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use portable_conformance::{
    BindExpect, CAUTIONED_SOURCE, Case, CaseResult, Lacked, Needed, NotServed, Provider, Report,
    ScriptedProvider, Sent, Step, UNWRITTEN_KEY, fixtures_dir, fixtures_version_2_dir, load_cases,
    run, run_dir, run_with_marks,
};
use portable_contract::{
    Candidate, Capability, Coverage, FindBody, FindRequest, Freshness, Gap, HOST_RECORDS_SOURCE,
    MAX_LINE_BYTES, MAX_LINEAGE_BYTES, MAX_REVISION, MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES,
    NAME_BYTES, Operation, Refusal, SourceReport,
};
use serde_json::{Map, Value, json};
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

fn cautioned_find() -> Needed {
    Needed {
        source: CAUTIONED_SOURCE.into(),
        operation: Operation::Find,
    }
}

fn cautioned(_bind: usize) -> Vec<Capability> {
    vec![capability("memory"), capability(CAUTIONED_SOURCE)]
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
            capability: Lacked::Capability(capability.clone())
        }
    );
    let listed = NotServed {
        case: NOT_SERVED.into(),
        capability: Lacked::Capability(capability),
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
        (Fault::WrongWorkspace, PASSES, 4),
        (Fault::DeniesMissing, ISOLATION, 5),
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
    // A call of the interface that returns an error fails its case at the step that made the call.
    let failing = [
        ("open", PASSES, None),
        ("workspace", PASSES, Some(0)),
        ("put", PASSES, Some(1)),
        ("correct", CHANGED, Some(2)),
        ("retire", CHANGED, Some(6)),
        ("bind", PASSES, Some(4)),
        ("find", PASSES, Some(5)),
        ("read", PASSES, Some(6)),
        ("set_store", REFUSALS, Some(11)),
        ("close", RESTART, Some(4)),
    ];
    for (call, name, step) in failing {
        let mut stub = Stub::new(memory_only);
        stub.fails = Some(call);
        let report = run(&mut stub, &cases, HOST_REVISION);
        let broke = format!("the stub's {call} broke");
        assert!(
            matches!(result(&report, name), CaseResult::Fail { step: at, reason } if *at == step && reason.contains(&broke)),
            "{call}: {:?}",
            result(&report, name)
        );
        assert!(!report.passed, "{call}");
        assert_eq!(
            result(&report, SCAN_BOUND) == &CaseResult::Pass,
            ["read", "set_store", "close", "correct", "retire"].contains(&call),
            "{call}: a case that does not make the call passes"
        );
    }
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
        (Fault::StoresNoPair, PASSES, "under no key and revision"),
        (
            Fault::CorrectsToNoPair,
            CHANGED,
            "under no key and revision",
        ),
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
        (
            Fault::ForeignScope,
            RESTART,
            "a word the contract never sends",
        ),
        (Fault::EmptyKey, PASSES, "a key of 0 bytes"),
        (Fault::LongLineage, PASSES, "a value out of bounds"),
        (Fault::LongSourceKind, PASSES, "a value out of bounds"),
        (Fault::LongChangedKey, CHANGED, "a value out of bounds"),
        (Fault::ForeignResult, ISOLATION, "does not show searched"),
        (Fault::ResultsWhenLost, REFUSALS, "does not show searched"),
        (
            Fault::ServesMalformedFind,
            REFUSALS,
            "a malformed Find is answered",
        ),
        (
            Fault::RefusesFind,
            PASSES,
            "a well-formed Find with no candidates is refused",
        ),
        (
            Fault::OtherFindRefusal,
            REFUSALS,
            "a word the contract never sends",
        ),
        (
            Fault::ServesMalformedRead,
            REFUSALS,
            "a malformed Read is answered",
        ),
        (Fault::RefusesRead, PASSES, "a well-formed Read is refused"),
        // A provider that issues one handle to two Binds, or the placeholder, passes a case of two Binds without
        // these checks.
        (
            Fault::ReusesHandle,
            RESTART,
            "the binding's handle is one an earlier Bind of the run issued",
        ),
        (
            Fault::IssuesNoBinding,
            RESTART,
            "the one the suite sends where no Bind bound",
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
    // An earlier case of the run bound the reused handle, so `restart.json` fails at its first Bind, its third step: a
    // check kept for each case alone fails it at its second Bind, behind the close.
    let report = run(&mut faulty(Fault::ReusesHandle), &cases, HOST_REVISION);
    assert!(
        matches!(
            result(&report, RESTART),
            CaseResult::Fail { step: Some(2), .. }
        ),
        "{:?}",
        result(&report, RESTART)
    );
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
    let bind = BIND;
    let put = |memory: &str| put_as(memory, "q");
    let find = r#""gateway": "g", "query": "q", "sources": ["memory"], "deadline_ms": 1000"#;
    // The oldest memory holds both terms and ranks first, so a scan that stops at the limit, reading latest
    // write first, leaves it out of the shorter answer.
    let both = find.replace(r#""q""#, r#""q x""#);
    let prefix = format!(
        r#"{{"name": "prefix", "steps": [{{"workspace": {{"name": "a"}}}}, {}, {}, {}, {bind},
          {{"find": {{{both}, "limit": 3, "name": "all", "expect": {{"count": 3}}}}}},
          {{"find": {{{both}, "limit": 2, "expect": {{"prefix_of": "all"}}}}}}]}}"#,
        put_as("m1", "q x"),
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
    let granted_find = ungranted_find.replace(&only("read"), bind);
    // Three memories match and two fit the limit; a memory of each of three, two and one of the query's terms
    // rank in that order; a retired memory is no result; a memory of another workspace is missing; and a Read of
    // a closed gateway is denied.
    let steps = |name: &str, steps: &str| {
        format!(r#"{{"name": "{name}", "steps": [{{"workspace": {{"name": "a"}}}}, {steps}]}}"#)
    };
    let (m1, m2, m3) = (put("m1"), put("m2"), put("m3"));
    let over_limit = steps(
        "limit",
        &format!(
            r#"{m1}, {m2}, {m3}, {bind}, {{"find": {{{find}, "limit": 2, "expect": {{"includes": ["m3"]}}}}}}"#
        ),
    );
    let order = steps(
        "order",
        &format!(
            r#"{}, {}, {}, {bind}, {{"find": {{{}, "limit": 5,
              "expect": {{"before": [["a", "b"], ["b", "c"]]}}}}}}"#,
            put_as("a", "q x y"),
            put_as("b", "q x"),
            put_as("c", "q"),
            find.replace(r#""q""#, r#""q x y""#)
        ),
    );
    let count = steps(
        "count",
        &format!(
            r#"{m1}, {m2}, {{"retire": {{"memory": "m2"}}}}, {bind},
              {{"find": {{{find}, "limit": 5, "expect": {{"count": 1}}}}}}"#
        ),
    );
    let leak = steps(
        "leak",
        &format!(
            r#"{{"workspace": {{"name": "b"}}}}, {}, {bind},
              {{"read": {{{read}, "expect": {{"outcome": "missing"}}}}}}"#,
            m1.replace(r#""workspace": "a""#, r#""workspace": "b""#)
        ),
    );
    let closed = steps(
        "closed",
        &format!(
            r#"{m1}, {bind}, {{"close": {{"gateway": "g"}}}}, {{"read": {{{read}, "name": "x", "expect": {{}}}}}},
              {{"read": {{{read}, "expect": {{"equal_to": "x"}}}}}}, {{"find": {{{find}, "limit": 5, "name": "y", "expect": {{}}}}}},
              {{"find": {{{find}, "limit": 5, "expect": {{"equal_to": "y"}}}}}}"#
        ),
    );
    // A named Read of a corrected memory's first pair that states no outcome, and a Read that equals it.
    let first = read.replace("latest", "first");
    let unstated = steps(
        "unstated",
        &format!(
            r#"{m1}, {correct}, {bind}, {{"read": {{{first}, "name": "x", "expect": {{}}}}}},
              {{"read": {{{first}, "expect": {{"equal_to": "x"}}}}}}"#
        ),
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
        (&granted_find, Fault::DeniesGranted, 3),
        (&equal_reads, Fault::DeniesGranted, 3),
        (&prefix, Fault::PartialWhenCut, 6),
        (&equal_reads, Fault::ChangedSentPair, 3),
        (&equal_reads, Fault::UnofferedVersion, 2),
        (&over_limit, Fault::OverLimit, 5),
        (&order, Fault::ResultsAhead, 5),
        (&order, Fault::Reversed, 5),
        (&count, Fault::FindsRetired, 5),
        (&leak, Fault::LeakyReads, 4),
        (&closed, Fault::ServesClosed, 4),
        (&unstated, Fault::AnyRevision, 4),
        (&unstated, Fault::ChangedAhead, 4),
    ] {
        assert_eq!(alone(&mut Stub::new(memory_only), case), CaseResult::Pass);
        assert!(
            matches!(alone(&mut faulty(fault), case), CaseResult::Fail { step: Some(at), .. } if at == step),
            "{fault:?}"
        );
    }
    // A call on a closed gateway sends the handle the close ended, and one on a gateway no Bind has bound sends
    // the handle that no provider issues.
    let mut stub = Stub::new(memory_only);
    assert_eq!(alone(&mut stub, &closed), CaseResult::Pass);
    assert_eq!(
        stub.received_handles,
        vec![stub.issued_handles[0].clone(); 4]
    );
    let unbound = closed
        .replace(r#", {"close": {"gateway": "g"}}"#, "")
        .replace(BIND, r#"{"workspace": {"name": "b"}}"#);
    let mut stub = Stub::new(memory_only);
    assert_eq!(alone(&mut stub, &unbound), CaseResult::Pass);
    assert_eq!(stub.received_handles, [portable_conformance::NO_BINDING; 4]);
    // No provider answers a Read of a key of memory `missing` once the store is lost, so the case is refused
    // before any call, and the stub that answers so no longer passes it.
    let lost = steps(
        "lost",
        &format!(
            r#"{m1}, {bind}, {{"store": "unavailable"}}, {{"read": {{{read}, "expect": {{"outcome": "missing"}}}}}}"#
        ),
    );
    let mut missing = faulty(Fault::MissingWhenLost);
    let result = alone(&mut missing, &lost);
    assert!(
        matches!(&result, CaseResult::Fail { step: None, reason } if reason.contains("is not missing")),
        "{result:?}"
    );
    assert_eq!(missing.calls, 0);
}

#[test]
fn an_honest_provider_passes_cases_at_the_bounds_over_two_gateways_and_of_one_project() {
    let steps = |steps: &str| format!(r#"{{"name": "t", "steps": [{steps}]}}"#);
    let workspace = r#"{"workspace": {"name": "a"}}"#;
    let find = r#""gateway": "g", "sources": ["memory"], "limit": 5, "deadline_ms": 1000"#;
    let read = r#""gateway": "g", "source": "memory", "deadline_ms": 1000"#;
    // Each named call keeps its own answer for a later call to equal.
    let names = steps(&format!(
        r#"{workspace}, {}, {}, {BIND},
          {{"find": {{{find}, "query": "qa", "name": "x", "expect": {{"includes": ["a"]}}}}}},
          {{"find": {{{find}, "query": "qb", "name": "y", "expect": {{"includes": ["b"]}}}}}},
          {{"find": {{{find}, "query": "qb", "expect": {{"equal_to": "y"}}}}}},
          {{"find": {{{find}, "query": "qa", "expect": {{"equal_to": "x"}}}}}},
          {{"read": {{{read}, "key": {{"latest": "a"}}, "name": "v", "expect": {{"outcome": "content", "memory": "a"}}}}}},
          {{"read": {{{read}, "key": {{"latest": "b"}}, "name": "w", "expect": {{"outcome": "content", "memory": "b"}}}}}},
          {{"read": {{{read}, "key": {{"latest": "b"}}, "expect": {{"equal_to": "w"}}}}}},
          {{"read": {{{read}, "key": {{"latest": "a"}}, "expect": {{"equal_to": "v"}}}}}}"#,
        put_as("a", "qa"),
        put_as("b", "qb")
    ));
    // A Find with another gateway's handle is denied, and a Bind with a member the contract does not define is
    // refused.
    let second = BIND.replace(r#""gateway": "g""#, r#""gateway": "h""#);
    let extra = BIND
        .replace(
            r#""gateway": "g""#,
            r#""gateway": "i", "extra": {"user": "u"}"#,
        )
        .replace(r#"{"bound": {}}"#, r#"{"refused": "malformed_request"}"#);
    let gateways = steps(&format!(
        r#"{workspace}, {BIND}, {second}, {extra}, {{"find": {{{find}, "query": "q", "handle_of": "h",
          "expect": {{"count": 0, "sources": [{{"source": "memory", "outcome": "denied"}}]}}}}}}"#
    ));
    // Two workspaces mapped to one directory are one project.
    let mapped = |name: &str| {
        format!(
            r#"{{"workspace": {{"name": "{name}", "directory": "p", "existing_project": true}}}}"#
        )
    };
    let alias = steps(&format!(
        r#"{}, {}, {}, {},
          {{"read": {{{read}, "key": {{"latest": "m"}}, "expect": {{"outcome": "content", "memory": "m"}}}}}}"#,
        mapped("a"),
        mapped("b"),
        put_as("m", "q"),
        BIND.replace(r#""workspace": "a""#, r#""workspace": "b""#)
    ));
    // Each text of a memory and the principal hold the most bytes the contract allows.
    let most = "x".repeat(MAX_TEXT_FIELD_BYTES - 1);
    let field = |name: &str, value: &str| format!(r#""{name}": "{value}""#);
    let big = put_as("m", &format!("q{most}"))
        .replace(
            &field("rationale", "r"),
            &field("rationale", &format!("r{most}")),
        )
        .replace(
            &field("category", "c"),
            &field("category", &format!("c{most}")),
        )
        .replace(
            &field("writer", "w"),
            &field("writer", &"w".repeat(MAX_SOURCE_KIND_BYTES)),
        )
        .replace(
            &field("lineage", "l"),
            &field("lineage", &"l".repeat(MAX_LINEAGE_BYTES)),
        );
    let bounds = steps(&format!(
        r#"{workspace}, {big}, {}, {{"find": {{{find}, "query": "q", "expect": {{"includes": ["m"]}}}}}},
          {{"read": {{{read}, "key": {{"latest": "m"}}, "expect": {{"outcome": "content", "memory": "m"}}}}}}"#,
        BIND.replace(
            &field("principal", "p"),
            &field("principal", &"p".repeat(NAME_BYTES.1))
        )
    ));
    for (name, case) in [
        ("names", &names),
        ("gateways", &gateways),
        ("alias", &alias),
        ("bounds", &bounds),
    ] {
        assert_eq!(
            alone(&mut Stub::new(memory_only), case),
            CaseResult::Pass,
            "{name}"
        );
    }
    // The Find with `handle_of` sends the handle of the other gateway's binding, the second the stub issued.
    let mut stub = Stub::new(memory_only);
    assert_eq!(alone(&mut stub, &gateways), CaseResult::Pass);
    assert_eq!(stub.received_handles, [stub.issued_handles[1].clone()]);
    // A handle, each key and the served versions of a refusal hold the most the contract allows.
    assert!(
        run(
            &mut faulty(Fault::AtBounds),
            &passing_cases(),
            HOST_REVISION
        )
        .passed
    );
}

/// The stub compares a text as it is stored, so the case of its letter decides which memories of the list it finds:
/// both or neither passes and one alone fails, also beside a count that the one result meets, which a run that held
/// a list only where the Find states no count would pass. Both found under their keys at a revision past their
/// latest fail too, as they do under `includes`.
#[test]
fn an_all_or_none_list_fails_a_stub_that_finds_some_of_it() {
    let case = |one: &str, other: &str, count: &str| {
        let expect = format!(
            r#""expect": {{{count}"all_or_none": ["one", "other"],
              "sources": [{{"source": "memory", "outcome": "complete", "freshness": "current"}}]}}"#
        );
        let find = find_of("g", r#"["memory"]"#, 3, &expect);
        format!(
            r#"{{"name": "t", "steps": [{{"workspace": {{"name": "a"}}}}, {}, {}, {BIND}{find}]}}"#,
            put_as("one", one),
            put_as("other", other)
        )
    };
    let stub = || Stub::new(memory_only);
    assert_eq!(alone(&mut stub(), &case("q", "q", "")), CaseResult::Pass);
    assert_eq!(alone(&mut stub(), &case("Q", "Q", "")), CaseResult::Pass);
    for (mut stub, one, other, count) in [
        (stub(), "q", "Q", ""),
        (stub(), "Q", "q", r#""count": 1, "#),
        (faulty(Fault::ResultsAhead), "q", "q", ""),
    ] {
        let result = alone(&mut stub, &case(one, other, count));
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(4), reason } if reason.contains("neither all found nor all absent")),
            "{one} {other} {count}: {result:?}"
        );
    }
}

#[test]
fn a_memory_is_found_in_the_memory_source_alone_and_the_reports_keep_the_requested_order() {
    let both = || Stub::new(|_| vec![capability("memory"), capability("derived")]);
    let bind = BIND.replace(r#"["memory"]"#, r#"["memory", "derived"]"#);
    let find = |sources: &str, limit: u32, expect: &str| {
        format!(
            r#"{{"name": "t", "steps": [{{"workspace": {{"name": "a"}}}}, {}, {bind}, {{"find": {{"gateway": "g",
              "query": "q", "sources": {sources}, "limit": {limit}, "deadline_ms": 1000, "expect": {expect}}}}}]}}"#,
            put_as("m", "q")
        )
    };
    // The stub serves the one record from both sources under one key: two records, neither listed twice.
    let two = find(
        r#"["memory", "derived"]"#,
        5,
        r#"{"count": 2, "includes": ["m"]}"#,
    );
    assert_eq!(alone(&mut both(), &two), CaseResult::Pass);
    // The Find needs each source it asks, the second too.
    assert_eq!(
        alone(&mut Stub::new(memory_only), &two),
        CaseResult::NotServed {
            capability: Lacked::Capability(derived_find())
        }
    );
    let mut swapped = both();
    swapped.fault = Some(Fault::SwapsReports);
    assert!(
        matches!(alone(&mut swapped, &two), CaseResult::Fail { step: Some(3), reason } if reason.contains("requested sources in order"))
    );
    // With the derived source asked first and a limit of one, the only result is the derived source's, which is
    // no finding of the memory: an exclusion of it holds and an inclusion fails.
    let derived_first = r#"["derived", "memory"]"#;
    let excluded = find(derived_first, 1, r#"{"excludes": ["m"]}"#);
    assert_eq!(alone(&mut both(), &excluded), CaseResult::Pass);
    let included = find(derived_first, 1, r#"{"includes": ["m"]}"#);
    assert!(matches!(
        alone(&mut both(), &included),
        CaseResult::Fail { step: Some(3), .. }
    ));
}

const BIND: &str = r#"{"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
    "versions": [1], "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}}"#;

#[test]
fn a_binding_is_at_the_expected_version_and_at_the_highest_that_a_refusal_showed_served() {
    let bind = |gateway: &str, versions: &str, expect: &str| {
        BIND.replace(r#""gateway": "g""#, &format!(r#""gateway": "{gateway}""#))
            .replace("[1]", versions)
            .replace(r#"{"bound": {}}"#, expect)
    };
    let case = |binds: &str| {
        format!(r#"{{"name": "t", "steps": [{{"workspace": {{"name": "a"}}}}, {binds}]}}"#)
    };
    let unsupported = bind("v", "[7]", r#"{"refused": "unsupported_version"}"#);
    let both = |expect: &str| bind("g", "[1, 2]", expect);
    // The stub serves versions 1 and 2, and binds a request of both at 2.
    let serving = |fault| {
        let mut stub = Stub::new(memory_only);
        (stub.served, stub.fault) = (vec![1, 2], fault);
        stub
    };
    let expected = |version: u32| case(&both(&format!(r#"{{"bound": {{"version": {version}}}}}"#)));
    assert_eq!(alone(&mut serving(None), &expected(2)), CaseResult::Pass);
    assert!(
        matches!(alone(&mut serving(None), &expected(1)), CaseResult::Fail { step: Some(1), reason } if reason.contains("not the expected one"))
    );
    // Once a refusal has shown the served versions, a binding at the lower of two shared versions fails. Without
    // the refusal the suite does not know what the build serves, and the same binding passes.
    let lowest = Some(Fault::BindsLowest);
    let any = both(r#"{"bound": {}}"#);
    // A refusal of another kind between the two forgets nothing.
    let other = bind("m", "[]", r#"{"refused": "malformed_request"}"#);
    let shown = case(&format!("{unsupported}, {other}, {any}"));
    assert_eq!(alone(&mut serving(None), &shown), CaseResult::Pass);
    assert!(
        matches!(alone(&mut serving(lowest), &shown), CaseResult::Fail { step: Some(3), reason } if reason.contains("not the highest"))
    );
    assert_eq!(alone(&mut serving(lowest), &case(&any)), CaseResult::Pass);
}

#[test]
fn a_find_with_candidates_is_answered_exactly_where_a_bind_lists_them_for_its_sources() {
    fn with_notes(_bind: usize) -> Vec<Capability> {
        let mut notes = capability("notes");
        (notes.operations, notes.candidates) = (vec![Operation::Find], true);
        vec![capability("memory"), notes]
    }
    let bind = BIND.replace(r#"["memory"]"#, r#"["memory", "notes"]"#);
    let find_over = |sources: &str, candidates: &[&str], expect: &str| {
        let entry = |source: &&str| {
            format!(r#"{{"source": "{source}", "key": "n-1", "revision": 0, "fields": ["q r"]}}"#)
        };
        let entries = candidates.iter().map(entry).collect::<Vec<_>>().join(", ");
        format!(
            r#"{{"name": "t", "steps": [{{"workspace": {{"name": "a"}}}}, {bind}, {{"find": {{"gateway": "g",
              "query": "q", "sources": {sources}, "limit": 5, "deadline_ms": 1000, "candidates":
              [{entries}], "expect": {expect}}}}}]}}"#
        )
    };
    let find =
        |source: &str, expect: &str| find_over(&format!(r#"["{source}"]"#), &[source], expect);
    let (refused, found) = (r#"{"refused": "malformed_request"}"#, r#"{"count": 1}"#);
    let misjudging = |listing| {
        let mut stub = Stub::new(listing);
        stub.fault = Some(Fault::MisjudgesCandidates);
        stub
    };
    let fails = |result: CaseResult, words: &str| {
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(2), reason } if reason.contains(words)),
            "{words}: {result:?}"
        );
    };
    // No source of this stub takes candidates: the Find is refused, whatever the case expects.
    let (mut honest, mut wrong) = (Stub::new(memory_only), misjudging(memory_only));
    assert_eq!(
        alone(&mut honest, &find("memory", refused)),
        CaseResult::Pass
    );
    fails(
        alone(&mut honest, &find("memory", found)),
        "the answer refuses",
    );
    fails(
        alone(&mut wrong, &find("memory", refused)),
        "does not take is answered",
    );
    // This stub's `notes` takes them: the Find is answered from the candidates alone.
    let (mut honest, mut wrong) = (Stub::new(with_notes), misjudging(with_notes));
    assert_eq!(alone(&mut honest, &find("notes", found)), CaseResult::Pass);
    fails(
        alone(&mut honest, &find("notes", refused)),
        "expected the refusal",
    );
    fails(alone(&mut wrong, &find("notes", found)), "takes is refused");
    // A candidate of a source that takes none refuses the Find, though the Find asks `notes` too and carries a candidate
    // of it ahead or behind.
    for candidates in [&["memory"][..], &["memory", "notes"], &["notes", "memory"]] {
        let mixed = find_over(r#"["notes", "memory"]"#, candidates, refused);
        assert_eq!(alone(&mut honest, &mixed), CaseResult::Pass);
        fails(alone(&mut wrong, &mixed), "does not take is answered");
    }
    // A Find of both sources with a candidate of `notes` is answered, and one sent before any Bind is not judged.
    for sources in [r#"["notes", "memory"]"#, r#"["memory", "notes"]"#] {
        let shared = find_over(sources, &["notes"], found);
        assert_eq!(alone(&mut honest, &shared), CaseResult::Pass);
    }
    let denied = r#"{"count": 0, "sources": [{"source": "notes", "outcome": "denied"}]}"#;
    let unbound = find("notes", denied).replace(&bind, r#"{"workspace": {"name": "b"}}"#);
    assert_eq!(alone(&mut honest, &unbound), CaseResult::Pass);
    // A source listed in several entries is judged by all: Find in one and `candidates` in another take the candidate. A
    // run that asks Find of the entry that lists `candidates`, or of the source's first or last entry, fails the Bind
    // answer.
    fn in_three_entries(_bind: usize) -> Vec<Capability> {
        let (mut finds, mut takes) = (capability("notes"), capability("notes"));
        finds.operations = vec![Operation::Find];
        (takes.operations, takes.candidates) = (vec![Operation::Read], true);
        vec![capability("memory"), takes.clone(), finds, takes]
    }
    assert_eq!(
        alone(&mut Stub::new(in_three_entries), &find("notes", found)),
        CaseResult::Pass
    );
    // A source that lists `candidates` with no Find in any of its entries fails the Bind answer, listed in two entries
    // or in one. The answer passes a run without the check, one that passes over either form, and one that lets the
    // first or the last source that takes candidates decide.
    fn without_find(_bind: usize) -> Vec<Capability> {
        let mut notes = capability("notes");
        notes.operations = vec![Operation::Read];
        let takes = |mut source: Capability| {
            source.candidates = true;
            source
        };
        let (first, last) = (takes(capability("first")), takes(capability("last")));
        vec![
            capability("memory"),
            first,
            notes.clone(),
            takes(notes),
            last,
        ]
    }
    fn once_without_find(bind: usize) -> Vec<Capability> {
        let mut listing = without_find(bind);
        listing.remove(2);
        listing
    }
    for listing in [without_find as stub::Listing, once_without_find] {
        let case: Case = serde_json::from_str(&find("memory", refused)).unwrap();
        let report = run(&mut Stub::new(listing), &[case], HOST_REVISION);
        let result = &report.cases[0].result;
        assert!(
            matches!(result, CaseResult::Fail { step: Some(1), reason } if reason.contains("candidates for a source it serves no Find on")),
            "{result:?}"
        );
        // The answer is refused, so its version is none that the run bound.
        assert_eq!(report.bound_versions, BTreeSet::new());
    }
}

fn put_as(memory: &str, summary: &str) -> String {
    format!(
        r#"{{"put": {{"memory": "{memory}", "workspace": "a", "category": "c", "summary": "{summary}",
          "rationale": "r", "writer": "w", "lineage": "l"}}}}"#
    )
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
fn the_first_accepted_bind_alone_classes_a_case_and_a_case_that_needs_no_capability_runs() {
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
    // The refused Bind lists nothing, so a suite that classed by it would leave the case unserved. The second
    // accepted Bind lists another set than the first, which a build's one set of capabilities rules out.
    let result = alone(&mut Stub::new(derived_first), TWO_BINDS);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains("lists others than the case's first")),
        "{result:?}"
    );
    assert_eq!(
        alone(&mut Stub::new(derived_second), TWO_BINDS),
        CaseResult::NotServed {
            capability: Lacked::Capability(derived_find())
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
            capability: Lacked::Capability(derived_find())
        }
    );
    // Read listed on the source is no listing of the Find the case needs, so the run is not failed for it.
    let case: Case = serde_json::from_str(TWO_BINDS).unwrap();
    let report = run(&mut Stub::new(derived_read_only), &[case], HOST_REVISION);
    assert!(report.listed_but_not_served.is_empty(), "{report:?}");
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
fn a_case_is_not_served_where_its_bind_lacks_an_operation_that_one_of_its_calls_uses() {
    fn read_only(_bind: usize) -> Vec<Capability> {
        let mut memory = capability("memory");
        memory.operations = vec![Operation::Read];
        vec![memory]
    }
    // CHANGED and REFUSALS name Read on `memory` and Find on it too; RESTART Reads alone. A suite that classed a
    // case by the capability it names alone would run the two and fail them on their denied Finds.
    let report = run(&mut Stub::new(read_only), &passing_cases(), HOST_REVISION);
    let memory_find = Needed {
        source: "memory".into(),
        operation: Operation::Find,
    };
    for name in [CHANGED, REFUSALS] {
        let lacks_find = CaseResult::NotServed {
            capability: Lacked::Capability(memory_find.clone()),
        };
        assert_eq!(result(&report, name), &lacks_find, "{name}");
    }
    assert_eq!(result(&report, RESTART), &CaseResult::Pass);
    assert!(report.passed, "{report:?}");

    // Calls that add no need: a Find of a source the case expects denied, a Find and a Read whose lines are
    // malformed, a Find the case expects refused for its candidates, a Read the case expects denied, and a Read
    // of a source its binding does not allow.
    let no_needs = r#"{"name": "none", "steps": [{"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
          "sources": ["memory", "derived"], "operations": ["find", "read"], "expect": {"bound": {}}}},
        {"find": {"gateway": "g", "query": "q", "sources": ["memory", "derived"], "limit": 5, "deadline_ms": 1000,
          "expect": {"sources": [{"source": "memory", "outcome": "complete", "freshness": "current"},
            {"source": "derived", "outcome": "denied"}]}}},
        {"find": {"gateway": "g", "query": "q", "sources": ["derived"], "limit": 5, "deadline_ms": 1000,
          "extra": {"u": 1}, "expect": {"refused": "malformed_request"}}},
        {"find": {"gateway": "g", "query": "q", "sources": ["derived"], "limit": 5, "deadline_ms": 1000,
          "candidates": [], "expect": {"refused": "malformed_request"}}},
        {"read": {"gateway": "g", "source": "derived", "key": "unwritten", "deadline_ms": 1000,
          "extra": {"u": 1}, "expect": {"refused": "malformed_request"}}},
        {"read": {"gateway": "g", "source": "derived", "key": "unwritten", "deadline_ms": 1000,
          "expect": {"outcome": "denied"}}},
        {"read": {"gateway": "g", "source": "elsewhere", "key": "unwritten", "deadline_ms": 1000, "name": "x",
          "expect": {}}},
        {"read": {"gateway": "g", "source": "elsewhere", "key": "unwritten", "deadline_ms": 1000,
          "expect": {"equal_to": "x"}}}]}"#;
    assert_eq!(
        alone(&mut Stub::new(memory_only), no_needs),
        CaseResult::Pass
    );

    // This case needs Find on `derived`, which it names, and Read on `memory`, which its call uses. Its Bind, the
    // run's first, lists neither, and the report names the first. The run fails where a later Bind lists either,
    // here the one the report does not name.
    let two_needs = r#"{"name": "two", "capability": {"source": "derived", "operation": "find"}, "steps": [
        {"workspace": {"name": "a"}},
        {"put": {"memory": "m", "workspace": "a", "category": "c", "summary": "q", "rationale": "r",
          "writer": "w", "lineage": "l"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
          "sources": ["memory", "derived"], "operations": ["find", "read"], "expect": {"bound": {}}}},
        {"read": {"gateway": "g", "source": "memory", "key": {"latest": "m"}, "deadline_ms": 1000,
          "expect": {"outcome": "content", "memory": "m"}}}]}"#;
    let binds_alone = TWO_BINDS.replace(
        r#""capability": {"source": "derived", "operation": "find"}, "#,
        "",
    );
    let cases: Vec<Case> = [two_needs, binds_alone.as_str()]
        .iter()
        .map(|text| serde_json::from_str(text).unwrap())
        .collect();
    fn read_listed_later(bind: usize) -> Vec<Capability> {
        if bind == 1 {
            vec![capability("memory")]
        } else {
            vec![]
        }
    }
    let report = run(&mut Stub::new(|_| vec![]), &cases, HOST_REVISION);
    let not_served = NotServed {
        case: "two".into(),
        capability: Lacked::Capability(derived_find()),
    };
    assert_eq!(report.not_served, vec![not_served.clone()]);
    assert!(
        report.listed_but_not_served.is_empty() && report.passed,
        "{report:?}"
    );
    let report = run(&mut Stub::new(read_listed_later), &cases, HOST_REVISION);
    assert_eq!(report.not_served, vec![not_served.clone()]);
    assert_eq!(report.listed_but_not_served, vec![not_served]);
    assert!(!report.passed);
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
    let report = run(&mut Stub::new(memory_only), &[case.clone()], HOST_REVISION);
    assert_eq!(report.cases[0].result, CaseResult::Pass, "{report:?}");
    // A provider that answers such a line with the id it was sent, which it could not read, fails the case.
    let result = run(&mut faulty(Fault::EchoesUnread), &[case], HOST_REVISION).cases[0]
        .result
        .clone();
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(2), reason } if reason.contains("not None")),
        "{result:?}"
    );
}

#[test]
fn the_suite_sends_an_unwritten_key_outside_the_keys_the_provider_issued() {
    let mut stub = Stub::new(memory_only);
    stub.unwritten_keys = true;
    // The case runs alone, so that its first memory is stored under `UNWRITTEN_KEY` itself.
    let mut cases = passing_cases();
    cases.retain(|case| case.name == ISOLATION);
    let report = run(&mut stub, &cases, HOST_REVISION);
    assert_eq!(stub.issued_keys[0], portable_conformance::UNWRITTEN_KEY);
    assert_eq!(stub.issued_keys.len(), 2);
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
    // The run's fifth accepted Bind is the second of the isolation case, and classes no case.
    fn on_a_bind_that_classes_no_case(bind: usize) -> Vec<portable_contract::Capability> {
        if bind == 4 {
            vec![capability("memory"), capability("derived")]
        } else {
            memory_only(bind)
        }
    }
    let listings = [
        before_the_case as stub::Listing,
        after_the_case,
        on_a_bind_that_classes_no_case,
    ];
    for listing in listings {
        let report = run(&mut Stub::new(listing), &passing_cases(), HOST_REVISION);
        assert_eq!(
            report.listed_but_not_served,
            vec![NotServed {
                case: NOT_SERVED.into(),
                capability: Lacked::Capability(derived_find()),
            }]
        );
        assert!(!report.passed);
    }

    let mut serving = Stub::new(|_| vec![capability("memory"), capability("derived")]);
    let report = run(&mut serving, &passing_cases(), HOST_REVISION);
    assert_eq!(result(&report, NOT_SERVED), &CaseResult::Pass);
    assert!(report.passed && report.not_served.is_empty(), "{report:?}");
    // The same provider fails the case where it reports a source behind its records as current.
    let mut current = Stub::new(|_| vec![capability("memory"), capability("derived")]);
    current.fault = Some(Fault::CurrentWhenBehind);
    let stale = run(&mut current, &passing_cases(), HOST_REVISION);
    assert!(matches!(
        result(&stale, NOT_SERVED),
        CaseResult::Fail { step: Some(5), .. }
    ));
    let mut ids = serving.received_ids.clone();
    ids.sort();
    ids.dedup();
    assert_eq!(
        ids.len(),
        serving.received_ids.len(),
        "every call carries a fresh request id"
    );
}

/// The capabilities of one version are the same for every binding of the build, in whatever case of the run it stands.
/// Rejects a suite that compares those of one case alone, which passes a provider that lists what each Bind asked for.
#[test]
fn two_cases_of_one_run_are_told_the_same_capabilities() {
    fn hosted() -> Capability {
        let mut hosted = capability(HOST_RECORDS_SOURCE);
        (hosted.operations, hosted.candidates) = (vec![Operation::Find], true);
        hosted
    }
    fn always(_bind: usize) -> Vec<Capability> {
        vec![capability("memory"), hosted()]
    }
    fn in_another_order(bind: usize) -> Vec<Capability> {
        let mut listed = always(bind);
        listed.rotate_left(bind % 2);
        listed
    }
    fn at_first(bind: usize) -> Vec<Capability> {
        always(bind).into_iter().take(2 - bind.min(1)).collect()
    }
    fn later(bind: usize) -> Vec<Capability> {
        always(bind).into_iter().take(1 + bind.min(1)).collect()
    }
    let case = |name: &str| -> Case {
        let text =
            format!(r#"{{"name": "{name}", "steps": [{{"workspace": {{"name": "a"}}}}, {BIND}]}}"#);
        serde_json::from_str(&text).expect("it decodes")
    };
    let cases = [case("one"), case("other")];
    for listing in [always as stub::Listing, in_another_order] {
        let report = run(&mut Stub::new(listing), &cases, HOST_REVISION);
        assert!(report.passed, "{report:?}");
    }
    for listing in [at_first as stub::Listing, later] {
        for case in &cases {
            let report = run(
                &mut Stub::new(listing),
                std::slice::from_ref(case),
                HOST_REVISION,
            );
            assert!(report.passed, "{report:?}");
        }
        let report = run(&mut Stub::new(listing), &cases, HOST_REVISION);
        assert!(!report.passed);
        let result = &report.cases[1].result;
        assert!(
            matches!(result, CaseResult::Fail { step: Some(1), reason } if reason.contains("than the run's first")),
            "{result:?}"
        );
    }
}

#[test]
fn a_run_in_which_no_case_passed_fails_and_an_unchecked_case_fails_before_any_call() {
    let mut stub = Stub::new(|_| vec![]);
    stub.served = vec![1, 2];
    let case: portable_conformance::Case = serde_json::from_str(TWO_BINDS).unwrap();
    let report = run(&mut stub, &[case], HOST_REVISION);
    assert!(matches!(
        report.cases[0].result,
        CaseResult::NotServed { .. }
    ));
    assert!(report.listed_but_not_served.is_empty());
    assert!(!report.passed, "a run with nothing passed is not green");
    // The version counts though its Bind lists nothing and no case is served; the refusal's 2 does not.
    assert_eq!(report.bound_versions, BTreeSet::from([1]));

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
    // The hide's need of Find on the cautioned source refuses this one, which a Bind of version 2 never lists.
    let hides = r#"{"name": "t", "steps": [{"workspace": {"name": "a"}},
        {"put": {"memory": "m", "workspace": "a", "category": "c", "summary": "s", "rationale": "r",
          "writer": "w", "lineage": "l"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [2],
          "sources": ["memory"], "operations": ["read"], "expect": {"bound": {}}}},
        {"hide": {"memory": "m"}}]}"#;
    let hides: portable_conformance::Case = serde_json::from_str(hides).unwrap();
    for run in [run, run_with_marks] {
        let report = run(&mut stub, &[case.clone(), hides.clone()], HOST_REVISION);
        assert_eq!(report.cases.len(), 2, "{report:?}");
        for (case, words) in report.cases.iter().zip(["no source name", "names alone"]) {
            assert!(
                matches!(&case.result, CaseResult::Fail { step: None, reason } if reason.contains(words)),
                "{report:?}"
            );
        }
        assert_eq!(stub.calls, 0);
    }
}

#[test]
fn the_report_names_the_contract_version_the_build_and_the_host_revision() {
    let report = sample_run(&mut Stub::new(memory_only));
    assert_eq!(report.contract_version, 1);
    assert_eq!(report.bound_versions, BTreeSet::from([1]));
    assert_eq!(report.build, BUILD);
    assert_eq!(report.host_revision, HOST_REVISION);
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(json["contract_version"], 1);
    assert_eq!(json["bound_versions"], serde_json::json!([1]));
    assert_eq!(json["build"], BUILD);
    assert_eq!(json["host_revision"], HOST_REVISION);
    assert_eq!(
        json["not_served"],
        serde_json::json!([{"case": NOT_SERVED, "capability": {"source": "derived", "operation": "find"}}])
    );
    // The files load in the order changed, derived-stale, find-and-read: not served, then passed.
    assert_eq!(
        json["cases"][1],
        serde_json::json!({"name": NOT_SERVED, "result": "not_served",
            "capability": {"source": "derived", "operation": "find"}})
    );
    assert_eq!(
        json["cases"][2],
        serde_json::json!({"name": PASSES, "result": "pass"})
    );
    let failed = &json["cases"][7];
    assert_eq!(failed["name"], FAILS);
    assert_eq!(failed["result"], "fail");
    assert_eq!(failed["step"], 3);
    assert!(failed["reason"].is_string(), "{failed}");
    // A run accepted no version where each Bind is refused, or answered at a version that it did not offer.
    for fault in [Fault::RefusesBinds, Fault::UnofferedVersion] {
        let json = serde_json::to_value(sample_run(&mut faulty(fault))).unwrap();
        assert_eq!(json["bound_versions"], serde_json::json!([]), "{fault:?}");
    }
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
    assert!(!stub.issued_revisions.is_empty());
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

/// A case of a workspace `a`, a memory `m` in it of summary `q` and these steps.
fn with_memory(steps: &str) -> String {
    format!(
        r#"{{"name": "t", "steps": [{{"workspace": {{"name": "a"}}}}, {}{steps}]}}"#,
        put_as("m", "q")
    )
}

/// A Bind on a gateway of the sources and operations given.
fn bind_of(gateway: &str, sources: &str, operations: &str) -> String {
    BIND.replace(r#""gateway": "g""#, &format!(r#""gateway": "{gateway}""#))
        .replace(r#"["memory"]"#, sources)
        .replace(r#"["find", "read"]"#, operations)
}

fn find_of(gateway: &str, sources: &str, limit: u32, rest: &str) -> String {
    format!(
        r#", {{"find": {{"gateway": "{gateway}", "query": "q", "sources": {sources}, "limit": {limit}, "deadline_ms": 1000, {rest}}}}}"#
    )
}

/// The store step that puts a copy of `memory` behind.
const BEHIND: &str = r#"{"store": {"behind": {"source": "memory"}}}"#;

/// A correction of a memory's summary, led by a comma as a Find of `find_of` is.
fn correct_as(memory: &str, summary: &str) -> String {
    format!(
        r#", {{"correct": {{"memory": "{memory}", "summary": "{summary}", "rationale": "r2"}}}}"#
    )
}

/// The case with a member ahead of its others.
fn with_member(case: &str, member: &str) -> String {
    case.replacen('{', &format!("{{{member}, "), 1)
}

/// The case with Find on the source for its capability, which a step that puts the source behind needs.
fn needs_find(case: &str, source: &str) -> String {
    let member = format!(r#""capability": {{"source": "{source}", "operation": "find"}}"#);
    with_member(case, &member)
}

/// A stub that lists Find and Read on `memory`, and Find alone on `derived`.
fn over_both(fault: Option<Fault>) -> Stub {
    let mut stub = Stub::new(|_| {
        let mut derived = capability("derived");
        derived.operations = vec![Operation::Find];
        vec![capability("memory"), derived]
    });
    stub.fault = fault;
    stub
}

/// What the stub's last Find answered: each result's source, key and revision, and the reports.
fn answered(stub: &Stub) -> (Vec<(&str, &str, u64)>, &[SourceReport]) {
    let Some(FindBody::Found { results, sources }) = &stub.found else {
        panic!("the stub's last Find holds results: {:?}", stub.found);
    };
    let pairs = (results.iter()).map(|r| (&r.source[..], &r.key[..], r.revision));
    (pairs.collect(), sources)
}

/// A result of the memory of the stub's put `put`, at the revision `revision` in the order the stub issued them.
fn pair<'s>(
    stub: &'s Stub,
    source: &'s str,
    put: usize,
    revision: usize,
) -> (&'s str, &'s str, u64) {
    let (keys, revisions) = (&stub.issued_keys, &stub.issued_revisions);
    (source, &keys[put], revisions[revision])
}

/// A report of a source searched whole, or cut by the scan bound.
fn searched(source: &str, cut: bool, freshness: Freshness) -> SourceReport {
    let coverage = if cut {
        let gap = Gap::ScanBound;
        Coverage::Partial { gap, freshness }
    } else {
        Coverage::Complete { freshness }
    };
    let source = source.into();
    SourceReport { source, coverage }
}

fn read_of(gateway: &str, source: &str, key: &str, rest: &str) -> String {
    format!(
        r#", {{"read": {{"gateway": "{gateway}", "source": "{source}", "key": {key}, "deadline_ms": 1000, {rest}}}}}"#
    )
}

#[test]
fn a_case_whose_joined_calls_force_a_source_denied_needs_it_not_and_passes_on_memory_alone() {
    let derived = r#"["derived"]"#;
    let binds = |operations: &str| {
        format!(
            ", {}, {}",
            bind_of("g", r#"["memory"]"#, operations),
            bind_of("h", r#"["memory", "derived"]"#, operations)
        )
    };
    let on = |gateway: &str, limit: u32, rest: &str| find_of(gateway, derived, limit, rest);
    let finds = |calls: &str| with_memory(&format!(r#"{}{calls}"#, binds(r#"["find"]"#)));
    let reads = |source: &str| {
        let first = read_of(
            "g",
            source,
            r#""unwritten""#,
            r#""name": "x", "expect": {}"#,
        );
        let second = read_of(
            "h",
            "derived",
            r#""unwritten""#,
            r#""expect": {"equal_to": "x"}"#,
        );
        with_memory(&format!(r#"{}{first}{second}"#, binds(r#"["read"]"#)))
    };
    let denied = r#""expect": {"prefix_of": "all", "sources": [{"source": "derived", "outcome": "denied"}]}"#;
    let cases = [
        (
            "unallowed",
            finds(&format!(
                "{}{}",
                on("g", 5, r#""name": "x", "expect": {}"#),
                on("h", 5, r#""expect": {"equal_to": "x"}"#)
            )),
        ),
        (
            "backward",
            finds(&format!(
                "{}{}",
                on("h", 5, r#""name": "all", "expect": {}"#),
                on("g", 2, r#""expect": {"prefix_of": "all"}"#)
            )),
        ),
        (
            "stated",
            finds(&format!(
                "{}{}",
                on("h", 5, r#""name": "all", "expect": {}"#),
                on("h", 2, denied)
            )),
        ),
        (
            "chain",
            finds(&format!(
                "{}{}{}{}",
                on("h", 5, r#""name": "a", "expect": {}"#),
                on("h", 4, r#""name": "b", "expect": {"prefix_of": "a"}"#),
                on("h", 3, r#""name": "c", "expect": {"prefix_of": "b"}"#),
                on("g", 1, r#""expect": {"prefix_of": "c"}"#)
            )),
        ),
        (
            "refused",
            finds(&format!(
                "{}{}",
                on("h", 5, r#""candidates": [], "name": "x", "expect": {}"#),
                on("h", 5, r#""extra": {"u": 1}, "expect": {"equal_to": "x"}"#)
            )),
        ),
        ("reads", reads("derived")),
        ("elsewhere", reads("elsewhere")),
    ];
    // Every case that does otherwise is listed, so that one run shows each.
    let wrong: Vec<String> = (cases.iter())
        .map(|(name, case)| (name, alone(&mut Stub::new(memory_only), case)))
        .filter(|(_, result)| *result != CaseResult::Pass)
        .map(|(name, result)| format!("{name}: {result:?}"))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn an_answer_that_another_workspace_moves_differs_from_the_answer_it_equals() {
    // The other workspace's memory matches no term, so a leak of it changes the answer only by taking a place
    // in the scan, which the comparison with the earlier answer sees.
    let put_far = put_as("far", "z").replace(r#""workspace": "a""#, r#""workspace": "b""#);
    let far = format!(r#"{{"workspace": {{"name": "b"}}}}, {put_far}"#);
    let find = |rest: &str| find_of("g", r#"["memory"]"#, 5, rest);
    let finds = with_memory(&format!(
        r#", {{"workspace": {{"name": "b"}}}}, {BIND}{}, {put_far}{}"#,
        find(r#""name": "x", "expect": {}"#),
        find(r#""expect": {"equal_to": "x"}"#)
    ))
    .replacen(r#"{"name": "t", "#, r#"{"name": "t", "scan_bound": 1, "#, 1);
    let read = |key: &str, rest: &str| read_of("g", "memory", key, rest);
    let reads = with_memory(&format!(
        ", {far}, {BIND}{}{}",
        read(r#"{"latest": "far"}"#, r#""name": "x", "expect": {}"#),
        read(r#""unwritten""#, r#""expect": {"equal_to": "x"}"#)
    ));
    for (case, fault) in [(&finds, Fault::Leaky), (&reads, Fault::UnavailableForeign)] {
        assert_eq!(alone(&mut Stub::new(memory_only), case), CaseResult::Pass);
        let result = alone(&mut faulty(fault), case);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(6), reason } if reason.contains("differs from the answer of")),
            "{fault:?}: {result:?}"
        );
    }
}

#[test]
fn a_line_is_judged_with_the_shortest_request_id_a_run_sends() {
    // Candidate fields of control characters, each escaped in six bytes, bring a well-formed Find near the bound.
    let entry = |key: String, bytes: usize| Candidate {
        source: "derived".into(),
        key,
        revision: 0,
        fields: vec!["\u{1}".repeat(bytes)],
    };
    let request = |candidates: Vec<Candidate>| FindRequest {
        request_id: "r".into(),
        handle: "h".into(),
        query: String::new(),
        sources: vec!["derived".into()],
        limit: 5,
        deadline_ms: 1000,
        candidates: Some(candidates),
    };
    // The bytes of a line with a one-byte request id, its line feed left out.
    let bytes = |request: FindRequest| {
        Sent {
            request,
            extra: Map::new(),
        }
        .line()
        .len()
            - 1
    };
    let each = serde_json::to_vec(&entry("\u{1}".repeat(512), 4096))
        .unwrap()
        .len()
        + 1;
    let room = MAX_LINE_BYTES - 2048 - bytes(request(vec![]));
    let mut candidates: Vec<Candidate> = (0..room / each)
        .map(|n| entry(format!("{n:\u{1}>512}"), 4096))
        .collect();
    let base = serde_json::to_vec(&entry("z0".into(), 0)).unwrap().len() + 1;
    let mut around = bytes(request(candidates.clone()));
    while MAX_LINE_BYTES - 2048 - around >= base + 6 {
        let rest = MAX_LINE_BYTES - 2048 - around;
        let key = format!("z{}", candidates.len());
        candidates.push(entry(key, ((rest - base) / 6).min(4096)));
        around = bytes(request(candidates.clone()));
    }
    let find = |under: usize, rest: &str| {
        let mut case: Case = serde_json::from_str(&with_memory(&format!(
            ", {}{}",
            bind_of("h", r#"["memory", "derived"]"#, r#"["find"]"#),
            find_of("h", r#"["derived"]"#, 5, rest)
        )))
        .unwrap();
        let Step::Find(find) = &mut case.steps[3] else {
            panic!("step 3 is a Find")
        };
        find.query = "q".repeat(MAX_LINE_BYTES - under - around);
        find.candidates = Some(candidates.clone());
        case
    };
    let malformed = "the call's request is malformed, so it is refused";
    for under in [1, 12] {
        let got = find(under, r#""expect": {"count": 0}"#)
            .check()
            .unwrap_err();
        assert!(
            got.contains(malformed),
            "{under} bytes under the bound: {got}"
        );
    }
    assert_eq!(
        find(13, r#""expect": {"count": 0}"#).check(),
        Ok(()),
        "13 bytes under the bound"
    );
    // One byte under the bound, the Find is malformed, and so is an equal Find: the class needs nothing, and both
    // are refused. This is the case the ticket's second criterion names; the 1, 12 and 13 rows above hold the
    // id's length.
    let mut joined = find(1, r#""name": "x", "expect": {}"#);
    let equal = find_of(
        "h",
        r#"["derived"]"#,
        5,
        r#""extra": {"u": 1}, "expect": {"equal_to": "x"}"#,
    );
    joined
        .steps
        .push(serde_json::from_str(&equal[2..]).unwrap());
    assert_eq!(joined.check(), Ok(()));
    let mut stub = Stub::new(memory_only);
    let report = run(&mut stub, &[joined], HOST_REVISION);
    assert_eq!(
        report.cases[0].result,
        CaseResult::Pass,
        "{:?}",
        report.cases[0].result
    );
    // The Finds carry ids as long as the run's first, the shortest it sends and the one the loader judges a line with.
    assert_eq!(stub.received_ids[1..], ["conformance-2", "conformance-3"]);
}

#[test]
fn a_later_bind_answer_lists_what_the_first_lists() {
    fn drops_read_later(bind: usize) -> Vec<Capability> {
        let mut memory = capability("memory");
        if bind > 0 {
            memory.operations = vec![Operation::Find];
        }
        vec![memory]
    }
    fn takes_candidates_later(bind: usize) -> Vec<Capability> {
        let mut memory = capability("memory");
        memory.candidates = bind > 0;
        vec![memory]
    }
    fn drops_candidates_later(bind: usize) -> Vec<Capability> {
        let mut memory = capability("memory");
        memory.candidates = bind == 0;
        vec![memory]
    }
    fn adds_a_source_later(bind: usize) -> Vec<Capability> {
        let mut listed = vec![capability("memory")];
        listed.extend((bind > 0).then(|| capability("derived")));
        listed
    }
    fn reordered(bind: usize) -> Vec<Capability> {
        let mut listed: Vec<Capability> = ["memory", "derived"].map(capability).into();
        for each in &mut listed {
            each.candidates = true;
        }
        if bind > 0 {
            listed.reverse();
            listed[1].operations.reverse();
        }
        listed
    }
    let missing = read_of(
        "g",
        "memory",
        r#""unwritten""#,
        r#""expect": {"outcome": "missing"}"#,
    );
    let case = with_memory(&format!(
        ", {BIND}, {}{missing}",
        BIND.replace(r#""gateway": "g""#, r#""gateway": "h""#)
    ));
    assert_eq!(alone(&mut Stub::new(memory_only), &case), CaseResult::Pass);
    assert_eq!(alone(&mut Stub::new(reordered), &case), CaseResult::Pass);
    for listing in [
        drops_read_later as stub::Listing,
        takes_candidates_later,
        drops_candidates_later,
        adds_a_source_later,
    ] {
        let result = alone(&mut Stub::new(listing), &case);
        let other = "this Bind answer lists others than the case's first";
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains(other)),
            "{result:?}"
        );
    }
}

#[test]
fn a_call_that_states_no_outcome_fails_a_provider_that_confuses_the_loss_or_shows_a_record_out_of_reach()
 {
    let unstated = |call: &dyn Fn(&str) -> String| {
        format!(
            "{}{}",
            call(r#""name": "x", "expect": {}"#),
            call(r#""expect": {"equal_to": "x"}"#)
        )
    };
    let read = |key: &'static str| move |rest: &str| read_of("g", "memory", key, rest);
    let find = |rest: &str| find_of("g", r#"["memory"]"#, 5, rest);
    let far = r#", {"workspace": {"name": "b"}}, "#.to_owned()
        + &put_as("far", "q").replace(r#""workspace": "a""#, r#""workspace": "b""#);
    let lost = with_memory(&format!(
        r#", {BIND}, {{"store": "unavailable"}}{}"#,
        unstated(&read(r#"{"latest": "m"}"#))
    ));
    let own = with_memory(&format!(
        ", {BIND}{}",
        unstated(&read(r#"{"latest": "m"}"#))
    ));
    let unwritten = with_memory(&format!(", {BIND}{}", unstated(&read(r#""unwritten""#))));
    let reads_far = with_memory(&format!(
        "{far}, {BIND}{}",
        unstated(&read(r#"{"latest": "far"}"#))
    ));
    let finds_far = with_memory(&format!("{far}, {BIND}{}", unstated(&find)));
    // A binding of a workspace mapped to one directory does not reach a memory of one mapped to another.
    let mapped = |name: &str, directory: &str| {
        format!(
            r#", {{"workspace": {{"name": "{name}", "directory": "{directory}", "existing_project": true}}}}"#
        )
    };
    let projects = format!(
        "{}{}, {}, {}",
        mapped("p", "p"),
        mapped("q", "q"),
        put_as("far", "q").replace(r#""workspace": "a""#, r#""workspace": "q""#),
        BIND.replace(r#""workspace": "a""#, r#""workspace": "p""#)
    );
    let reads_project = with_memory(&format!(
        "{projects}{}",
        unstated(&read(r#"{"latest": "far"}"#))
    ));
    let finds_project = with_memory(&format!(
        "{}{}",
        projects.replace(r#""summary": "q""#, r#""summary": "zz""#),
        unstated(&find).replace(r#""query": "q""#, r#""query": "zz""#)
    ));
    let ahead = |case: &str| case.replace(r#"{"latest": "far"}"#, r#"{"ahead": "far"}"#);
    let (changed_far, changed_project) = (ahead(&reads_far), ahead(&reads_project));
    let lost_ahead = lost.replace(r#"{"latest": "m"}"#, r#"{"ahead": "m"}"#);
    // An unmapped workspace that names the directory of the binding's project is no part of that project.
    let beside = format!(
        r#"{}, {{"workspace": {{"name": "u", "directory": "p"}}}}, {}, {}"#,
        mapped("p", "p"),
        put_as("far", "q").replace(r#""workspace": "a""#, r#""workspace": "u""#),
        BIND.replace(r#""workspace": "a""#, r#""workspace": "p""#)
    );
    let reads_beside = with_memory(&format!(
        "{beside}{}",
        unstated(&read(r#"{"latest": "far"}"#))
    ));
    const BEHIND: &str = "behind the loss of the store answers unavailable";
    let rows = [
        (&lost, Fault::MissingWhenLost, 4, BEHIND),
        // Content and changed behind the loss fail as missing does.
        (&lost, Fault::ReadsWhenLost, 4, BEHIND),
        (&lost_ahead, Fault::ReadsWhenLost, 4, BEHIND),
        (&own, Fault::WrongSummary, 3, "not the memory's text"),
        (&own, Fault::WrongRationale, 3, "not the memory's text"),
        (&own, Fault::WrongCategory, 3, "not the memory's text"),
        (&own, Fault::WrongLineage, 3, "lineage is not the memory's"),
        (&own, Fault::WrongSourceKind, 3, "not the memory's writer"),
        (
            &unwritten,
            Fault::InventsContent,
            3,
            "under the unwritten key",
        ),
        (
            &unwritten,
            Fault::InventsChange,
            3,
            "under the unwritten key",
        ),
        (
            &reads_far,
            Fault::LeakyReads,
            5,
            "does not reach reads as an unwritten key",
        ),
        (
            &finds_far,
            Fault::Leaky,
            5,
            "lies in a workspace the binding does not reach",
        ),
        (
            &reads_project,
            Fault::LeakyReads,
            6,
            "does not reach reads as an unwritten key",
        ),
        (
            &finds_project,
            Fault::Leaky,
            6,
            "lies in a workspace the binding does not reach",
        ),
        (
            &changed_far,
            Fault::LeakyReads,
            5,
            "does not reach reads as an unwritten key",
        ),
        (
            &changed_project,
            Fault::LeakyReads,
            6,
            "does not reach reads as an unwritten key",
        ),
        (
            &reads_beside,
            Fault::LeakyReads,
            6,
            "does not reach reads as an unwritten key",
        ),
        // A result under the key of a memory out of reach fails at any revision.
        (
            &finds_far,
            Fault::LeakyAhead,
            5,
            "lies in a workspace the binding does not reach",
        ),
    ];
    // Every row that does otherwise is listed, so that one run shows each.
    let mut wrong = Vec::new();
    for (case, fault, step, words) in rows {
        let honest = alone(&mut Stub::new(memory_only), case);
        let result = alone(&mut faulty(fault), case);
        let caught = matches!(&result, CaseResult::Fail { step: Some(at), reason } if *at == step && reason.contains(words));
        if honest != CaseResult::Pass || !caught {
            wrong.push(format!("{fault:?}: {honest:?}, {result:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // These faults fail the case on `memory` and pass on `derived`; a record of a workspace the binding does not reach
    // fails on every source.
    let both = |_: usize| vec![capability("memory"), capability("derived")];
    let derived = |case: &str| {
        case.replace(r#""source": "memory""#, r#""source": "derived""#)
            .replace(r#"["memory"]"#, r#"["derived"]"#)
    };
    for (case, fault) in [
        (&lost, Fault::MissingWhenLost),
        (&unwritten, Fault::InventsContent),
        (&unwritten, Fault::InventsChange),
    ] {
        let mut stub = Stub::new(both);
        stub.fault = Some(fault);
        let result = alone(&mut stub, &derived(case));
        if result != CaseResult::Pass {
            wrong.push(format!("{fault:?} on derived: {result:?}"));
        }
    }
    let mut leaky = Stub::new(both);
    leaky.fault = Some(Fault::Leaky);
    let result = alone(&mut leaky, &derived(&finds_far));
    if !matches!(&result, CaseResult::Fail { step: Some(5), reason } if reason.contains("does not reach"))
    {
        wrong.push(format!("Leaky on derived: {result:?}"));
    }
    // The binding's own workspace, and a workspace mapped to its project's directory, are reached on `derived` too.
    let shared = finds_project.replace(&mapped("q", "q"), &mapped("q", "p"));
    for case in [&finds_far, &shared] {
        let result = alone(&mut Stub::new(both), &derived(case));
        if result != CaseResult::Pass {
            wrong.push(format!("honest on derived: {result:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let corrected = |source: &str| {
        let read = |rest: &str| read_of("g", source, r#"{"first": "m"}"#, rest);
        let correct = r#", {"correct": {"memory": "m", "summary": "q2", "rationale": "r2"}}"#;
        let bind = BIND.replace(r#"["memory"]"#, r#"["memory", "derived"]"#);
        with_memory(&format!("{correct}, {bind}{}", unstated(&read)))
    };
    let mut any = Stub::new(both);
    any.fault = Some(Fault::AnyRevision);
    let result = alone(&mut any, &corrected("memory"));
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(4), reason } if reason.contains("not the memory's latest")),
        "{result:?}"
    );
    assert_eq!(alone(&mut any, &corrected("derived")), CaseResult::Pass);
    let latest = |source: &str| {
        let read = |rest: &str| read_of("g", source, r#"{"latest": "m"}"#, rest);
        let bind = BIND.replace(r#"["memory"]"#, r#"["memory", "derived"]"#);
        with_memory(&format!(", {bind}{}", unstated(&read)))
    };
    let mut wrong_text = Stub::new(both);
    wrong_text.fault = Some(Fault::WrongSummary);
    let result = alone(&mut wrong_text, &latest("memory"));
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains("not the memory's text")),
        "{result:?}"
    );
    assert_eq!(alone(&mut wrong_text, &latest("derived")), CaseResult::Pass);
}

#[test]
fn a_bounded_scan_reads_the_rows_latest_write_first() {
    let bounded = std::fs::read_to_string(fixtures_dir().join("find-scan-bound.json")).unwrap();
    assert_eq!(
        alone(&mut Stub::new(memory_only), &bounded),
        CaseResult::Pass
    );
    let result = alone(&mut faulty(Fault::OldOrder), &bounded);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(8), reason } if reason.contains("is not found")),
        "{result:?}"
    );
    let result = alone(&mut faulty(Fault::ReversedList), &bounded);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(10), reason } if reason.contains("is not found")),
        "{result:?}"
    );
    // The scan filters rows by binding scope, then applies the bound before ranking matches.
    for fault in [Fault::RanksBeforeBound, Fault::Leaky] {
        let result = alone(&mut faulty(fault), &bounded);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(8), .. }),
            "{fault:?}: {result:?}"
        );
    }
}

#[test]
fn a_label_none_and_a_stated_caution_hold_the_answer_where_the_case_states_no_label() {
    let failed_at = |result: &CaseResult, at: usize| matches!(result, CaseResult::Fail { step: Some(step), reason } if *step == at && reason.contains("label"));
    // `none` holds a memory with no stated caution to an answer with no label.
    let latest = r#"{"latest": "m"}"#;
    let none = [
        find_of(
            "g",
            r#"["memory"]"#,
            5,
            r#""expect": {"labels": {"m": "none"}}"#,
        ),
        read_of(
            "g",
            "memory",
            latest,
            r#""expect": {"outcome": "content", "memory": "m", "label": "none"}"#,
        ),
    ];
    for call in none {
        let case = with_memory(&format!(", {BIND}{call}"));
        assert_eq!(
            alone(&mut faulty(Fault::NoLabel), &case),
            CaseResult::Pass,
            "{call}"
        );
        let result = alone(&mut Stub::new(memory_only), &case);
        assert!(failed_at(&result, 3), "{call}: {result:?}");
        // The reason names the label as the case file writes it; a Read's reason names the field alone.
        if !call.contains("\"read\"") {
            let named = |reason: &String| reason.contains(r#"than "none""#);
            let held = matches!(&result, CaseResult::Fail { reason, .. } if named(reason));
            assert!(held, "{call}: {result:?}");
        }
    }
    // A memory under a stated caution is held to its word where the case states no label.
    let caution = r#", {"caution": {"memory": "m", "label": "disputed"}}"#;
    let unstated = [
        find_of("g", r#"["memory"]"#, 5, r#""expect": {"includes": ["m"]}"#),
        find_of("g", r#"["memory"]"#, 5, r#""expect": {"count": 1}"#),
        read_of(
            "g",
            "memory",
            latest,
            r#""expect": {"outcome": "content", "memory": "m"}"#,
        ),
        // A named Read of the memory's own key that states no outcome, which a later Read compares with.
        format!(
            "{}{}",
            read_of("g", "memory", latest, r#""name": "x", "expect": {}"#),
            read_of("g", "memory", latest, r#""expect": {"equal_to": "x"}"#)
        ),
    ];
    for call in unstated {
        let case = with_memory(&format!(", {BIND}{caution}{call}"));
        assert_eq!(
            alone(&mut Stub::new(cautioned), &case),
            CaseResult::Pass,
            "{call}"
        );
        let mut fixed = Stub::new(cautioned);
        fixed.fault = Some(Fault::FixedLabel);
        let result = alone(&mut fixed, &case);
        assert!(failed_at(&result, 4), "{call}: {result:?}");
        // A build that lists `memory` alone is sent no caution: the case is not served at its Bind.
        let mut narrow = Stub::new(memory_only);
        narrow.fails = Some("caution");
        assert_eq!(
            alone(&mut narrow, &case),
            CaseResult::NotServed {
                capability: Lacked::Capability(cautioned_find())
            }
        );
    }
}

#[test]
fn a_memory_a_find_labels_is_found_under_its_current_pair() {
    let find = find_of(
        "g",
        r#"["memory"]"#,
        5,
        r#""expect": {"labels": {"m": "inferred"}}"#,
    );
    let labelled = with_memory(&format!(", {BIND}{find}"));
    assert_eq!(
        alone(&mut Stub::new(memory_only), &labelled),
        CaseResult::Pass
    );
    let result = alone(&mut faulty(Fault::ResultsAhead), &labelled);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains("is not found under its current key and revision")),
        "{result:?}"
    );
}

#[test]
fn a_caution_or_a_hide_names_the_latest_pair_and_fails_its_case_where_the_provider_fails() {
    let correct = r#", {"correct": {"memory": "m", "summary": "q", "rationale": "r2"}}"#;
    let marks = [
        (
            "caution",
            r#", {"caution": {"memory": "m", "label": "disputed"}}"#,
            r#"{"labels": {"m": "disputed"}}"#,
        ),
        (
            "hide",
            r#", {"hide": {"memory": "m"}}"#,
            r#"{"count": 0, "excludes": ["m"]}"#,
        ),
    ];
    for (call, statement, expect) in marks {
        let find = find_of("g", r#"["memory"]"#, 5, &format!(r#""expect": {expect}"#));
        let case = with_memory(&format!("{correct}, {BIND}{statement}{find}"));
        assert_eq!(
            alone(&mut Stub::new(cautioned), &case),
            CaseResult::Pass,
            "{call}"
        );
        // A provider that applies the mark and lists `memory` alone passes where the mark adds no need.
        let marked = [serde_json::from_str(&case).unwrap()];
        let report = run_with_marks(&mut Stub::new(memory_only), &marked, HOST_REVISION);
        assert_eq!(report.cases[0].result, CaseResult::Pass, "{call}");
        let mut stub = Stub::new(cautioned);
        stub.fails = Some(call);
        let result = alone(&mut stub, &case);
        let broke = format!("the stub's {call} broke");
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(4), reason } if reason.contains(&broke)),
            "{call}: {result:?}"
        );
    }
}

#[test]
fn the_need_for_find_on_the_cautioned_source_stands_next_after_the_named_one_ahead_of_its_calls() {
    let bind = BIND.replace(r#"["memory"]"#, r#"["memory", "derived"]"#);
    let caution = r#", {"caution": {"memory": "m", "label": "disputed"}}"#;
    let find = find_of("g", r#"["derived"]"#, 5, r#""expect": {"count": 1}"#);
    let case = with_memory(&format!(", {bind}{caution}{find}"));
    let not_served = CaseResult::NotServed {
        capability: Lacked::Capability(cautioned_find()),
    };
    assert_eq!(alone(&mut Stub::new(memory_only), &case), not_served);
    // The capability the case names stays first.
    let named = case.replacen(
        r#"{"name": "t", "#,
        r#"{"name": "t", "capability": {"source": "derived", "operation": "find"}, "#,
        1,
    );
    let not_served = CaseResult::NotServed {
        capability: Lacked::Capability(derived_find()),
    };
    assert_eq!(alone(&mut Stub::new(memory_only), &named), not_served);
}

#[test]
fn reads_of_a_corrected_memory_across_the_loss_pass_on_a_provider_that_follows_no_correction() {
    let correct = r#", {"correct": {"memory": "m", "summary": "q2", "rationale": "r2"}}"#;
    let read = |rest: &str| read_of("g", "memory", r#"{"first": "m"}"#, rest);
    let case = with_memory(&format!(
        r#"{correct}, {BIND}{}, {{"store": "unavailable"}}{}"#,
        read(r#""name": "x", "expect": {"outcome": "unavailable"}"#),
        read(r#""expect": {"equal_to": "x"}"#)
    ));
    let mut bounded = faulty(Fault::FollowsNoCorrection);
    assert_eq!(alone(&mut bounded, &case), CaseResult::Pass);
    let result = alone(&mut Stub::new(memory_only), &case);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(4), reason } if reason.contains("not Unavailable")),
        "{result:?}"
    );
}

/// Either of two Reads linked by `equal_to` can state the outcome `unavailable` for both, whatever write of the
/// memory stands between them. Rejects a loader that asks the later Read alone for its outcome, and one that lets a
/// caution alone stand between them.
#[test]
fn unavailable_reads_joined_across_a_write_pass_on_a_provider_that_follows_no_correction() {
    let correct = r#", {"correct": {"memory": "m", "summary": "q2", "rationale": "r2"}}"#;
    let caution =
        |label: &str| format!(r#", {{"caution": {{"memory": "m", "label": "{label}"}}}}"#);
    let read = |rest: &str| read_of("g", "memory", r#"{"latest": "m"}"#, rest);
    let writes = [
        caution("disputed"),
        correct.to_owned(),
        r#", {"hide": {"memory": "m"}}"#.to_owned(),
        r#", {"retire": {"memory": "m"}}"#.to_owned(),
    ];
    for write in &writes {
        for (earlier, later) in [
            ("", r#", "outcome": "unavailable""#),
            (r#""outcome": "unavailable""#, ""),
        ] {
            let case = with_memory(&format!(
                "{correct}, {BIND}{}{}{write}{}",
                caution("outdated"),
                read(&format!(r#""name": "x", "expect": {{{earlier}}}"#)),
                read(&format!(r#""expect": {{"equal_to": "x"{later}}}"#))
            ));
            let mut bounded = Stub::new(cautioned);
            bounded.fault = Some(Fault::FollowsNoCorrection);
            assert_eq!(alone(&mut bounded, &case), CaseResult::Pass, "{case}");
        }
    }
}

#[test]
fn a_malformed_read_refused_with_another_word_fails_where_its_case_states_no_outcome() {
    let malformed = |rest: &str| {
        let rest = format!(r#""extra": {{"u": 1}}, {rest}"#);
        read_of("g", "memory", r#"{"latest": "m"}"#, &rest)
    };
    let case = with_memory(&format!(
        ", {BIND}{}{}",
        malformed(r#""name": "x", "expect": {}"#),
        malformed(r#""expect": {"equal_to": "x"}"#)
    ));
    assert_eq!(alone(&mut Stub::new(memory_only), &case), CaseResult::Pass);
    let result = alone(&mut faulty(Fault::OtherReadRefusal), &case);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains("a word the contract never sends")),
        "{result:?}"
    );
}

#[test]
fn a_result_the_request_supplied_passes_under_the_key_bytes_of_a_hidden_memory() {
    fn notes(_bind: usize) -> Vec<Capability> {
        let mut notes = capability("notes");
        (notes.operations, notes.candidates) = (vec![Operation::Find], true);
        vec![capability("memory"), capability(CAUTIONED_SOURCE), notes]
    }
    let bind = BIND.replace(r#"["memory"]"#, r#"["memory", "notes"]"#);
    let entry = format!(
        r#"{{"source": "notes", "key": "{UNWRITTEN_KEY}", "revision": 0, "fields": ["q"]}}"#
    );
    let find = find_of(
        "g",
        r#"["notes"]"#,
        5,
        &format!(r#""candidates": [{entry}], "expect": {{"count": 1}}"#),
    );
    let case = with_memory(&format!(r#", {bind}, {{"hide": {{"memory": "m"}}}}{find}"#));
    // The stub gives the hidden memory the key bytes of the host's candidate, which is no record of the memory: a
    // run that compares a result's key alone fails the Find.
    let mut stub = Stub::new(notes);
    stub.unwritten_keys = true;
    assert_eq!(alone(&mut stub, &case), CaseResult::Pass);
    assert_eq!(stub.issued_keys, [UNWRITTEN_KEY]);
    // A source that takes candidates answers from them alone: the same bytes at another revision, or another key at
    // the candidate's revision, are none the request supplied. A run that matches a candidate by key alone, by
    // source and revision alone, or that exempts a source a provider lists with candidates, passes these.
    for fault in [Fault::CandidateAhead, Fault::CandidateRekeyed] {
        let mut wrong = Stub::new(notes);
        (wrong.unwritten_keys, wrong.fault) = (true, Some(fault));
        let result = alone(&mut wrong, &case);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(4), reason } if reason.contains("none the request supplied")),
            "{fault:?}: {result:?}"
        );
    }
    // And on another source than the candidate's: a run that matches a candidate by key and revision alone passes.
    let both = case.replace(
        r#""sources": ["notes"]"#,
        r#""sources": ["notes", "memory"]"#,
    );
    let mut honest = Stub::new(notes);
    honest.unwritten_keys = true;
    assert_eq!(alone(&mut honest, &both), CaseResult::Pass);
    let mut moved = Stub::new(notes);
    (moved.unwritten_keys, moved.fault) = (true, Some(Fault::CandidateOnMemory));
    let result = alone(&mut moved, &both);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(4), reason } if reason.contains("a result is hidden")),
        "{result:?}"
    );
    // A candidate on `memory`, where `memory` takes candidates, under the key bytes of a memory under a caution or
    // excluded is the host's own record: a run that judges it as the seeded memory fails the conforming stub.
    fn memory_takes(_bind: usize) -> Vec<Capability> {
        let mut memory = capability("memory");
        memory.candidates = true;
        vec![memory, capability(CAUTIONED_SOURCE)]
    }
    let entry = entry.replace(r#""source": "notes""#, r#""source": "memory""#);
    let caution = r#", {"caution": {"memory": "m", "label": "disputed"}}"#;
    for expect in [r#"{"count": 1}"#, r#"{"count": 1, "excludes": ["m"]}"#] {
        let rest = format!(r#""candidates": [{entry}], "expect": {expect}"#);
        let find = find_of("g", r#"["memory"]"#, 5, &rest);
        let case = with_memory(&format!(", {BIND}{caution}{find}"));
        let mut stub = Stub::new(memory_takes);
        stub.unwritten_keys = true;
        assert_eq!(alone(&mut stub, &case), CaseResult::Pass, "{expect}");
    }
    // Nor does that candidate meet `includes` or `labels` of the seeded memory at its latest pair, nor do two such
    // candidates meet `before` of their two memories in the stated order: a run that counts a candidate as the seed
    // for one of the three passes an answer that holds the host's records alone. A count, and an exclusion of the
    // memory, hold at that pair as at any other.
    let latest = entry.replace(
        r#""revision": 0"#,
        &format!(r#""revision": {MAX_REVISION}"#),
    );
    let at_latest = |puts: &str, candidates: &str, expect: &str| {
        let rest = format!(r#""candidates": [{candidates}], "expect": {expect}"#);
        let find = find_of("g", r#"["memory"]"#, 5, &rest);
        let mut stub = Stub::new(memory_takes);
        (stub.unwritten_keys, stub.fault) = (true, Some(Fault::RevisionAtMax));
        alone(&mut stub, &with_memory(&format!("{puts}, {BIND}{find}")))
    };
    // The stub numbers downward from MAX_REVISION and ranks the later candidate first, so `n`, the second put,
    // holds the second key at MAX_REVISION - 1, and its candidate stands ahead of `m`'s in the request.
    let second = latest
        .replace(UNWRITTEN_KEY, &format!("{UNWRITTEN_KEY}-1"))
        .replace(&MAX_REVISION.to_string(), &(MAX_REVISION - 1).to_string());
    let two = (
        format!(", {}", put_as("n", "q")),
        format!("{second}, {latest}"),
    );
    for (puts, candidates, expect, step) in [
        ("", &latest, r#"{"includes": ["m"]}"#, 3),
        ("", &latest, r#"{"labels": {"m": "none"}}"#, 3),
        (&*two.0, &two.1, r#"{"before": [["m", "n"]]}"#, 4),
    ] {
        let result = at_latest(puts, candidates, expect);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(at), reason } if *at == step && reason.contains("is not found")),
            "{expect}: {result:?}"
        );
    }
    for expect in [r#"{"count": 1}"#, r#"{"count": 1, "excludes": ["m"]}"#] {
        assert_eq!(at_latest("", &latest, expect), CaseResult::Pass, "{expect}");
    }
    // A source that takes candidates finds nothing where a Find carries none, though the binding has records.
    let bare = with_memory(&format!(
        ", {bind}{}",
        find_of("g", r#"["notes"]"#, 5, r#""expect": {"count": 0}"#)
    ));
    assert_eq!(alone(&mut Stub::new(notes), &bare), CaseResult::Pass);
}

/// The case file of a retired memory passes on the stub, and fails, at the step beside it, on a stub that finds the
/// retired memory at once, that forgets what it stored or brings the retired memory back at a close, and that does either
/// at a restart of the store; and on one that comes back from a restart without the memory written last, or with its
/// memories in the opposite order. The file writes the memory it reads behind the retired one, and another ahead of it,
/// for these two: with the retired memory the last one written, a store that lost its latest writes would answer each
/// step as before, and a Find of one memory shows no order.
#[test]
fn the_file_of_a_retired_memory_passes_on_the_stub_and_fails_each_wrong_provider() {
    let file = fixtures_dir().join("retired-behind-a-restart.json");
    let file = std::fs::read_to_string(file).expect("the case file");
    let result = alone(&mut Stub::new(memory_only), &file);
    assert_eq!(result, CaseResult::Pass);
    for (fault, at) in [
        (Fault::FindsRetired, 10),
        (Fault::ForgetsOnClose, 14),
        (Fault::RevivesOnClose, 15),
        (Fault::ForgetsOnRestart, 20),
        (Fault::RevivesOnRestart, 21),
        (Fault::LosesTheLatestOnRestart, 20),
        (Fault::ReordersOnRestart, 21),
    ] {
        let result = alone(&mut faulty(fault), &file);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(step), .. } if *step == at),
            "{fault:?}: {result:?}"
        );
    }
}

/// Each case file of the host's own records passes on the stub that serves them, and fails, at the step beside it, on the
/// stub that breaks one rule of a source that takes candidates: a provider that keeps a candidate an earlier Find
/// carried, at once, for a gateway bound behind a close or across a restart of the store, or the text and revision it
/// first had; one that ranks the
/// weaker candidate first, an order the contract leaves open and these files do not; one that gives a result a revision
/// ahead, another key or another source than its candidate's, or judges the capability wrong; and one that places a
/// memory of another workspace or a hidden one.
#[test]
fn the_host_records_files_pass_on_the_stub_and_fail_each_wrong_provider() {
    fn host_records(_bind: usize) -> Vec<Capability> {
        let mut hosted = capability(HOST_RECORDS_SOURCE);
        (hosted.operations, hosted.candidates) = (vec![Operation::Find], true);
        vec![capability("memory"), capability(CAUTIONED_SOURCE), hosted]
    }
    let file = |name: &str| {
        std::fs::read_to_string(fixtures_dir().join(format!("host-records-{name}.json")))
            .expect("the case file")
    };
    let named = [
        "withheld",
        "beside-memory",
        "beside-hidden",
        "behind-a-restart",
    ];
    for name in named {
        let result = alone(&mut Stub::new(host_records), &file(name));
        assert_eq!(result, CaseResult::Pass, "{name}");
    }
    let of_any = [
        Fault::CandidateAhead,
        Fault::CandidateRekeyed,
        Fault::CandidateOnMemory,
        Fault::MisjudgesCandidates,
    ];
    let first_find = named.into_iter().zip([3, 4, 3, 2]);
    let of_any = first_find.flat_map(|(name, step)| of_any.map(|fault| (name, fault, step)));
    let of_one = [
        ("withheld", Fault::KeepsCandidates, 5),
        ("withheld", Fault::KeepsCandidatesPastAClose, 13),
        ("withheld", Fault::ReusesAKey, 9),
        ("withheld", Fault::Reversed, 7),
        ("beside-memory", Fault::Leaky, 8),
        ("beside-hidden", Fault::FindsRetired, 6),
        ("behind-a-restart", Fault::KeepsCandidatesPastARestart, 7),
    ];
    for (name, fault, at) in of_any.chain(of_one) {
        let mut wrong = Stub::new(host_records);
        wrong.fault = Some(fault);
        let result = alone(&mut wrong, &file(name));
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(step), .. } if *step == at),
            "{name}, {fault:?}: {result:?}"
        );
    }
}

#[test]
fn a_prefix_may_vouch_for_its_cut_where_its_longer_find_reports_the_scan_bound() {
    let report = |coverage: &str, freshness: &str| {
        format!(r#"[{{"source": "memory", "outcome": {coverage}, "freshness": "{freshness}"}}]"#)
    };
    let partial = report(r#""partial", "gap": "scan_bound""#, "current");
    let stated = format!(r#""count": 2, "sources": {partial}"#);
    let case_of = |longer: &str, prefix: &str| {
        let all = format!(r#""name": "all", "expect": {{{longer}}}"#);
        format!(
            r#"{{"name": "t", "scan_bound": 2, "steps": [{{"workspace": {{"name": "a"}}}}, {}, {}, {}, {BIND}{}{}]}}"#,
            put_as("m1", "q"),
            put_as("m2", "q"),
            put_as("m3", "q"),
            find_of("g", r#"["memory"]"#, 3, &all),
            find_of(
                "g",
                r#"["memory"]"#,
                2,
                &format!(r#""expect": {{"prefix_of": "all"{prefix}}}"#)
            )
        )
    };
    let case = |prefix: &str| case_of(&stated, prefix);
    let vouching = || faulty(Fault::VouchesAtLimit);
    // Three rows of the term under a bound of two: the stub vouches at limit 2, two rows of every term inside the
    // bound and put after the row past it, and not at limit 3, as the gateway's rule does.
    let unstated = case("");
    assert_eq!(
        alone(&mut Stub::new(memory_only), &unstated),
        CaseResult::Pass
    );
    assert_eq!(alone(&mut vouching(), &unstated), CaseResult::Pass);
    // The loader takes a prefix stated `complete` there at the longer Find's freshness, and no other freshness.
    let complete = |freshness| {
        case(&format!(
            r#", "sources": {}"#,
            report(r#""complete""#, freshness)
        ))
    };
    assert_eq!(
        alone(&mut vouching(), &complete("current")),
        CaseResult::Pass
    );
    let result = alone(&mut Stub::new(memory_only), &complete("current"));
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(6), reason } if reason.contains("the reports are")),
        "{result:?}"
    );
    let result = alone(&mut vouching(), &complete("stale"));
    assert!(
        matches!(&result, CaseResult::Fail { step: None, reason } if reason.contains("a prefix expects another answer")),
        "{result:?}"
    );
    // Another gap than the scan bound is no vouched cut, nor is the longer Find's `complete` beside a prefix's
    // `partial`: the loader refuses the first, and the run fails a provider that answers the second.
    let deadline = report(r#""partial", "gap": "deadline""#, "current");
    let other_gap = case_of(
        &format!(r#""count": 2, "sources": {deadline}"#),
        &format!(r#", "sources": {}"#, report(r#""complete""#, "current")),
    );
    let result = alone(&mut vouching(), &other_gap);
    assert!(
        matches!(&result, CaseResult::Fail { step: None, reason } if reason.contains("a prefix expects another answer")),
        "{result:?}"
    );
    let result = alone(
        &mut faulty(Fault::VouchesAboveBound),
        &case_of(r#""count": 2"#, ""),
    );
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(6), reason } if reason.contains("and the reports of")),
        "{result:?}"
    );
    // The same cut at `stale`: a fourth memory, a copy of `memory` behind and a retirement of the oldest. A run or a
    // loader that takes a vouched cut at `current` alone fails the first or refuses the second, and the loader refuses a
    // prefix stated at another freshness there too.
    let stale = |prefix: &str| {
        let partial = report(r#""partial", "gap": "scan_bound""#, "stale");
        let steps = format!(
            r#"{}, {BIND}, {{"store": {{"behind": {{"source": "memory"}}}}}}, {{"retire": {{"memory": "m1"}}}}"#,
            put_as("m4", "q")
        );
        case_of(&format!(r#""count": 2, "sources": {partial}"#), prefix)
            .replace(BIND, &steps)
            .replace(
                r#""scan_bound": 2"#,
                r#""scan_bound": 2, "capability": {"source": "memory", "operation": "find"}"#,
            )
    };
    assert_eq!(alone(&mut vouching(), &stale("")), CaseResult::Pass);
    let complete = format!(r#", "sources": {}"#, report(r#""complete""#, "stale"));
    assert_eq!(alone(&mut vouching(), &stale(&complete)), CaseResult::Pass);
    let complete = format!(r#", "sources": {}"#, report(r#""complete""#, "current"));
    let result = alone(&mut vouching(), &stale(&complete));
    assert!(
        matches!(&result, CaseResult::Fail { step: None, reason } if reason.contains("a prefix expects another answer")),
        "{result:?}"
    );
}

#[test]
fn a_result_of_a_memory_past_a_field_s_bound_fails_where_the_find_states_no_count() {
    let text = std::fs::read_to_string(cases("writer-bound").join("writer-bound.json")).unwrap();
    let mut case: Value = serde_json::from_str(&text).unwrap();
    let steps = case["steps"].as_array_mut().unwrap();
    steps.truncate(5);
    steps[4]["find"]["expect"] = serde_json::json!({"includes": ["at-bound"]});
    let case = case.to_string();
    let scripted = run(
        &mut ScriptedProvider::new(),
        &[serde_json::from_str(&case).unwrap()],
        HOST_REVISION,
    );
    assert_eq!(scripted.cases[0].result, CaseResult::Pass);
    // The stub serves the memory whose writer passes its bound, and the Find states neither a count nor the memory.
    let result = alone(&mut Stub::new(memory_only), &case);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(4), reason } if reason.contains("past a field's bound")),
        "{result:?}"
    );
    // Each field one byte past its bound, in two-byte characters behind the query's term, and a correction that takes
    // the summary past its bound: a run that leaves out a field, counts characters, allows a byte more, or reads the
    // put's text alone passes one of them.
    let over = |bound: usize| format!("q{}", "é".repeat(bound / 2));
    let text = over(MAX_TEXT_FIELD_BYTES);
    let rows = [
        put_as("big", "q").replace(r#""category": "c""#, &format!(r#""category": "{text}""#)),
        put_as("big", &text),
        put_as("big", "q").replace(r#""rationale": "r""#, &format!(r#""rationale": "{text}""#)),
        put_as("big", "q").replace(
            r#""lineage": "l""#,
            &format!(r#""lineage": "{}""#, over(MAX_LINEAGE_BYTES)),
        ),
        put_as("big", "q").replace(
            r#""writer": "w""#,
            &format!(r#""writer": "{}""#, over(MAX_SOURCE_KIND_BYTES)),
        ),
        format!(
            r#"{}, {{"correct": {{"memory": "big", "summary": "{text}", "rationale": "r"}}}}"#,
            put_as("big", "q")
        ),
    ];
    for big in rows {
        let find = find_of("g", r#"["memory"]"#, 5, r#""expect": {"includes": ["m"]}"#);
        let case = with_memory(&format!(", {big}, {BIND}{find}"));
        // The Find is the step behind the Bind: the fifth, or the sixth behind a correction.
        let at = 4 + usize::from(big.contains("correct"));
        let result = alone(&mut Stub::new(memory_only), &case);
        let caught = matches!(&result, CaseResult::Fail { step: Some(step), reason } if *step == at && reason.contains("past a field's bound"));
        assert!(caught, "{result:?}");
    }
}

#[test]
fn the_ahead_read_of_a_hidden_key_sends_a_revision_the_key_never_held() {
    let hide = std::fs::read_to_string(fixtures_dir().join("hide.json")).unwrap();
    assert_eq!(alone(&mut Stub::new(cautioned), &hide), CaseResult::Pass);
    // Revisions numbered downward put the latest plus one on the hidden memory's first pair, which reads as an
    // unwritten key, so only a revision the key never held reaches the stub's `changed`.
    let mut downward = Stub::new(cautioned);
    downward.fault = Some(Fault::Downward);
    let result = alone(&mut downward, &hide);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(15), reason } if reason.contains("hidden, retired or of a workspace")),
        "{result:?}"
    );
    // Worked by hand: `kept` is put at 9001, `hidden` at 9000 and corrected to 8999, so the first revision upward
    // from 8999 that `hidden` never held is 9001, the fifth Read of the case.
    assert_eq!(downward.received_revisions.get(4), Some(&9001));
    // At the top of the range: a put at MAX_REVISION and a correction to MAX_REVISION - 1 leave no revision above
    // the latest unheld, so the Read sends the first downward from MAX_REVISION that the memory never held.
    let correct = r#", {"correct": {"memory": "m", "summary": "q2", "rationale": "r2"}}"#;
    let ahead = read_of(
        "g",
        "memory",
        r#"{"ahead": "m"}"#,
        r#""expect": {"outcome": "changed", "memory": "m"}"#,
    );
    let mut top = faulty(Fault::RevisionAtMax);
    let case = with_memory(&format!("{correct}, {BIND}{ahead}"));
    assert_eq!(alone(&mut top, &case), CaseResult::Pass);
    assert_eq!(top.issued_revisions, [MAX_REVISION, MAX_REVISION - 1]);
    assert_eq!(top.received_revisions, [MAX_REVISION - 2]);
    // With a second correction at MAX_REVISION - 2, the first downward the memory never held is MAX_REVISION - 3: a
    // rule that skips only the put's and the latest revision sends MAX_REVISION - 1, a held one.
    let again = r#", {"correct": {"memory": "m", "summary": "q3", "rationale": "r3"}}"#;
    let mut top = faulty(Fault::RevisionAtMax);
    let case = with_memory(&format!("{correct}{again}, {BIND}{ahead}"));
    assert_eq!(alone(&mut top, &case), CaseResult::Pass);
    let held = [MAX_REVISION, MAX_REVISION - 1, MAX_REVISION - 2];
    assert_eq!(top.issued_revisions, held);
    assert_eq!(top.received_revisions, [MAX_REVISION - 3]);
    // Numbered upward, the Read sends the latest plus one, as it did before the rule: a rule that starts higher, or
    // at MAX_REVISION, sends another pair to every provider that numbers upward.
    let mut upward = Stub::new(memory_only);
    assert_eq!(alone(&mut upward, &case), CaseResult::Pass);
    let latest = upward.issued_revisions[2];
    assert!(
        upward
            .issued_revisions
            .windows(2)
            .all(|pair| pair[0] < pair[1])
    );
    assert_eq!(upward.received_revisions, [latest + 1]);
}

#[test]
fn a_result_of_memory_at_a_revision_its_memory_never_held_or_held_past_a_bound_fails() {
    // A count-only Find: the stub returns the memory's key a revision past its latest, which no put or correction
    // returned; a run that matches a result by its key alone passes.
    let find = find_of("g", r#"["memory"]"#, 5, r#""expect": {"count": 1}"#);
    let case = with_memory(&format!(", {BIND}{find}"));
    assert_eq!(alone(&mut Stub::new(memory_only), &case), CaseResult::Pass);
    let result = alone(&mut faulty(Fault::ResultsAhead), &case);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains("never held")),
        "{result:?}"
    );
    // A correction within the bounds: the put's revision, which the memory held, is no longer its record while no
    // copy of `memory` is behind; a run that asks only that the memory once held it passes the stub.
    let correct = r#", {"correct": {"memory": "m", "summary": "q2", "rationale": "r2"}}"#;
    let superseded = with_memory(&format!("{correct}, {BIND}{find}"));
    assert_eq!(
        alone(&mut Stub::new(memory_only), &superseded),
        CaseResult::Pass
    );
    let result = alone(&mut faulty(Fault::ResultsAtPut), &superseded);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(4), reason } if reason.contains("no longer holds")),
        "{result:?}"
    );
    // Where the answer also differs from the answer it is stated equal to, the revision is the reason. `n`, put last and
    // unchanged, is the one result at limit 1, and the longer Find holds `m` at its put's revision behind it: a run that
    // judges the revision behind that join names the join.
    let one = find_of(
        "g",
        r#"["memory"]"#,
        1,
        r#""name": "x", "expect": {"count": 1}"#,
    );
    let equal = find_of("g", r#"["memory"]"#, 5, r#""expect": {"equal_to": "x"}"#);
    let steps = format!(", {}{correct}, {BIND}{one}{equal}", put_as("n", "q"));
    let mut at_put = faulty(Fault::ResultsAtPut);
    let result = alone(&mut at_put, &with_memory(&steps));
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(6), reason } if reason.contains("no longer holds")),
        "{result:?}"
    );
    let both = [pair(&at_put, "memory", 1, 1), pair(&at_put, "memory", 0, 0)];
    assert_eq!(answered(&at_put).0, both);
    // A Read of a head past a field's bound answers as an unwritten key: the stub's `changed` for its key fails.
    let ahead = read_of(
        "g",
        "memory",
        r#"{"ahead": "big"}"#,
        r#""expect": {"outcome": "missing"}"#,
    );
    let over = format!("q{}", "é".repeat(MAX_TEXT_FIELD_BYTES / 2));
    let read_big = with_memory(&format!(", {}, {BIND}{ahead}", put_as("big", &over)));
    let result = alone(&mut Stub::new(memory_only), &read_big);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(4), reason } if reason.contains("reads as an unwritten key")),
        "{result:?}"
    );
    // Two linked Reads that state no outcome are held to it alike.
    let linked = read_of(
        "g",
        "memory",
        r#"{"ahead": "big"}"#,
        r#""name": "x", "expect": {}"#,
    ) + &read_of(
        "g",
        "memory",
        r#"{"ahead": "big"}"#,
        r#""expect": {"equal_to": "x"}"#,
    );
    let linked = with_memory(&format!(", {}, {BIND}{linked}", put_as("big", &over)));
    let result = alone(&mut Stub::new(memory_only), &linked);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(4), reason } if reason.contains("reads as an unwritten key")),
        "{result:?}"
    );
    // Behind a copy of `memory`, a revision neither the copy nor the records hold fails: the put's, under a copy
    // taken after one correction and the records moved by a second.
    let copied = format!(
        r#"{correct}, {BIND}, {{"store": {{"behind": {{"source": "memory"}}}}}}{}"#,
        correct.replace("q2", "q3")
    );
    let behind = needs_find(&with_memory(&format!("{copied}{find}")), "memory");
    assert_eq!(
        alone(&mut Stub::new(memory_only), &behind),
        CaseResult::Pass
    );
    let mut at_put = faulty(Fault::ResultsAtPut);
    let result = alone(&mut at_put, &behind);
    assert_eq!(
        answered(&at_put).1,
        [searched("memory", false, Freshness::Stale)]
    );
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(6), reason } if reason.contains("no longer holds")),
        "{result:?}"
    );
    // A second store step takes the copy again: the put's revision, which the first copy held, is in neither the last
    // copy nor the records. A run that takes the revision of any earlier copy passes the stub.
    let steps = format!(
        ", {BIND}, {BEHIND}{}, {BEHIND}{}{find}",
        correct_as("m", "q2"),
        correct_as("m", "q3")
    );
    let twice = needs_find(&with_memory(&steps), "memory");
    assert_eq!(alone(&mut Stub::new(memory_only), &twice), CaseResult::Pass);
    let mut at_put = faulty(Fault::ResultsAtPut);
    let result = alone(&mut at_put, &twice);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(7), reason } if reason.contains("no longer holds")),
        "{result:?}"
    );
    assert_eq!(
        answered(&at_put).1,
        [searched("memory", false, Freshness::Stale)]
    );
    // The copy may answer at the revision it holds: behind a copy of `memory` taken ahead of a correction, the put's
    // revision passes. Where that correction takes the head past a field's bound, the memory is no longer served and
    // the same answer fails: a run that reads the bound of the returned revision's text alone passes it.
    let big = format!("q{}", "é".repeat(MAX_TEXT_FIELD_BYTES / 2));
    let copy_then = |summary: &str| {
        let found = find.replace(r#"{"count": 1}"#, r#"{"includes": ["m"]}"#);
        let steps = format!(
            r#", {}, {BIND}, {{"store": {{"behind": {{"source": "memory"}}}}}}, {{"correct": {{"memory": "big", "summary": "{summary}", "rationale": "r"}}}}{found}"#,
            put_as("big", "q")
        );
        let mut at_put = faulty(Fault::ResultsAtPut);
        let result = alone(&mut at_put, &needs_find(&with_memory(&steps), "memory"));
        assert!((answered(&at_put).0).contains(&pair(&at_put, "memory", 1, 1)));
        result
    };
    assert_eq!(copy_then("q2"), CaseResult::Pass);
    let result = copy_then(&big);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(6), reason } if reason.contains("past a field's bound")),
        "{result:?}"
    );
    // The bound of the returned revision is a rule of `memory` alone: another source numbers its records itself, so the
    // number of `memory`'s put past a summary's bound says nothing of its record once a correction is within the bound.
    // A run that reads the returned revision's bound on every source fails the stub.
    let steps = format!(
        ", {}, {}{}{}",
        put_as("big", &big),
        bind_of("g", r#"["memory", "derived"]"#, r#"["find", "read"]"#),
        correct_as("big", "q"),
        find_of("g", r#"["derived"]"#, 5, r#""expect": {"count": 2}"#)
    );
    let mut at_put = over_both(Some(Fault::ResultsAtPut));
    assert_eq!(alone(&mut at_put, &with_memory(&steps)), CaseResult::Pass);
    assert!((answered(&at_put).0).contains(&pair(&at_put, "derived", 1, 1)));
    // A put past a summary's bound that a correction brings within it, behind a copy of `memory` taken at the put: the
    // stub that returns the put's revision, which the copy holds, serves the record past its bound; a run that reads
    // the bound of the latest text alone passes it.
    let shrunk = r#", {"store": {"behind": {"source": "memory"}}}, {"correct": {"memory": "big", "summary": "q", "rationale": "r"}}"#;
    let steps = format!(", {}, {BIND}{shrunk}{find}", put_as("big", &big))
        .replace(r#""count": 1"#, r#""includes": ["m"]"#);
    let case = needs_find(&with_memory(&steps), "memory");
    assert_eq!(alone(&mut Stub::new(memory_only), &case), CaseResult::Pass);
    let result = alone(&mut faulty(Fault::ResultsAtPut), &case);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(6), reason } if reason.contains("past a field's bound")),
        "{result:?}"
    );
}

#[test]
fn the_report_of_memory_by_its_name_tells_whether_a_result_may_be_of_the_copy_behind_it() {
    // `n`, corrected behind the copy, is the latest write of the copy and of the records. The stub keeps no copy: it
    // scans its live rows and answers `memory` at the put's revision, which the copy holds.
    let head = |bind: &str, behind: &str| format!(", {}, {bind}, {behind}", put_as("n", "q"));
    let correct_n = correct_as("n", "q2");
    let bounded = |case: &str| with_member(case, r#""scan_bound": 1"#);
    let refused = |result: &CaseResult| {
        assert!(
            matches!(result, CaseResult::Fail { step: Some(6), reason } if reason.contains("no longer holds")),
            "{result:?}"
        );
    };
    // A copy read up to a scan bound, whose report is `partial`, answers at its revision beside `stale` alone, under the
    // gap of the scan bound or of the deadline: a run that takes that revision beside `complete` alone, beside any
    // `partial`, or beside a `partial` of the scan bound alone fails one of the three.
    let find = find_of("g", r#"["memory"]"#, 5, r#""expect": {"count": 1}"#);
    let steps = format!("{}{correct_n}{find}", head(BIND, BEHIND));
    let cut = bounded(&needs_find(&with_memory(&steps), "memory"));
    for (fault, gap, freshness) in [
        (Fault::ResultsAtPut, Gap::ScanBound, Freshness::Stale),
        (Fault::AtPutByDeadline, Gap::Deadline, Freshness::Stale),
        (Fault::LagElsewhere, Gap::ScanBound, Freshness::Current),
    ] {
        let mut stub = faulty(fault);
        let result = alone(&mut stub, &cut);
        if freshness == Freshness::Stale {
            assert_eq!(result, CaseResult::Pass);
        } else {
            refused(&result);
        }
        let (pairs, reports) = answered(&stub);
        assert_eq!(pairs, [pair(&stub, "memory", 1, 1)]);
        let coverage = Coverage::Partial { gap, freshness };
        let source = "memory".into();
        assert_eq!(reports, [SourceReport { source, coverage }]);
    }
    // A copy of another source behind is no copy of `memory`: with `derived` behind, the put's revision is one that
    // `memory` no longer holds, also beside the stub's report of `memory` as `stale`. A run that lets a copy of any
    // source excuse a superseded revision passes the stub.
    let bind_both = bind_of("g", r#"["memory", "derived"]"#, r#"["find", "read"]"#);
    let derived = r#"{"store": {"behind": {"source": "derived"}}}"#;
    let find = find_of("g", r#"["memory"]"#, 5, r#""expect": {"count": 2}"#);
    let steps = format!("{}{correct_n}{find}", head(&bind_both, derived));
    let other = needs_find(&with_memory(&steps), "derived");
    assert_eq!(alone(&mut over_both(None), &other), CaseResult::Pass);
    let mut elsewhere = over_both(Some(Fault::LagElsewhere));
    refused(&alone(&mut elsewhere, &other));
    assert_eq!(
        answered(&elsewhere).1,
        [searched("memory", false, Freshness::Stale)]
    );
    // The report is that of `memory`, by its name: the revision the copy holds passes beside `memory` as `stale` and
    // `derived` as `current`, and fails beside the reverse, in either order of the two and where both are `partial`. A
    // run that reads the first report, the last, any or all fails one of the rows. In the passing answers `derived` holds
    // `n` at its correction: a run that holds every source to one state with `memory` fails them.
    for sources in [["memory", "derived"], ["derived", "memory"]] {
        for cut in [false, true] {
            let expect = format!(r#""expect": {{"count": {}}}"#, if cut { 2 } else { 4 });
            let asked = serde_json::json!(sources).to_string();
            let find = find_of("g", &asked, 5, &expect);
            let steps = format!("{}{correct_n}{find}", head(&bind_both, BEHIND));
            let case = needs_find(&with_memory(&steps), "memory");
            let case = if cut { bounded(&case) } else { case };
            let reports = |memory: Freshness, derived: Freshness| {
                sources.map(|source| {
                    let freshness = if source == "memory" { memory } else { derived };
                    searched(source, cut, freshness)
                })
            };
            let mut own = over_both(Some(Fault::MemoryAtPut));
            assert_eq!(alone(&mut own, &case), CaseResult::Pass);
            let (pairs, said) = answered(&own);
            assert!(pairs.contains(&pair(&own, "memory", 1, 1)));
            assert!(pairs.contains(&pair(&own, "derived", 1, 2)));
            assert_eq!(said, reports(Freshness::Stale, Freshness::Current));
            let mut elsewhere = over_both(Some(Fault::LagElsewhere));
            refused(&alone(&mut elsewhere, &case));
            let (pairs, said) = answered(&elsewhere);
            assert!(pairs.contains(&pair(&elsewhere, "memory", 1, 1)));
            assert_eq!(said, reports(Freshness::Current, Freshness::Stale));
        }
    }
    // The copy holds a memory that a retirement or a hide named behind it, and the interface takes it out ahead of the
    // scan: at the copy's revision beside `stale` it is still no result. A run that lets the copy answer for a memory
    // the binding may no longer see passes the stub. The two joined Finds state nothing of their answer, and the stub
    // lists the source that a hide needs.
    for gone in [
        r#"{"retire": {"memory": "m"}}"#,
        r#"{"hide": {"memory": "m"}}"#,
        r#"{"erase": {"memory": "m"}}"#,
        r#"{"delete": {"workspace": "a"}}"#,
    ] {
        let finds = find_of("g", r#"["memory"]"#, 5, r#""name": "x", "expect": {}"#)
            + &find_of("g", r#"["memory"]"#, 5, r#""expect": {"equal_to": "x"}"#);
        let steps = format!(r#", {BIND}, {BEHIND}, {gone}{finds}"#);
        let case = needs_find(&with_memory(&steps), "memory");
        assert_eq!(alone(&mut Stub::new(cautioned), &case), CaseResult::Pass);
        let mut stub = Stub::new(cautioned);
        stub.fault = Some(Fault::FindsRetired);
        let result = alone(&mut stub, &case);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(5), reason } if reason.contains("hidden or retired")),
            "{result:?}"
        );
        let (pairs, reports) = answered(&stub);
        assert_eq!(pairs, [pair(&stub, "memory", 0, 0)]);
        assert_eq!(reports, [searched("memory", false, Freshness::Stale)]);
    }
}

#[test]
fn an_erase_or_a_delete_that_the_provider_fails_or_answers_with_a_pair_fails_its_case_at_that_step()
{
    for (act, step) in [
        ("erase", r#"{"erase": {"memory": "m"}}"#),
        ("delete", r#"{"delete": {"workspace": "a"}}"#),
    ] {
        let read = r#"{"read": {"gateway": "g", "source": "memory", "key": {"latest": "m"}, "deadline_ms": 1000, "expect": {"outcome": "missing"}}}"#;
        let case = with_memory(&format!(", {step}, {BIND}, {read}"));
        assert_eq!(alone(&mut Stub::new(memory_only), &case), CaseResult::Pass);
        let (mut fails, mut stores) = (Stub::new(memory_only), Stub::new(memory_only));
        fails.fails = Some(act);
        stores.fault = Some(Fault::StoresAtAnAct);
        let broke = format!("the stub's {act} broke");
        for (mut stub, words) in [(fails, &*broke), (stores, "stored a memory at an erase")] {
            let result = alone(&mut stub, &case);
            assert!(
                matches!(&result, CaseResult::Fail { step: Some(2), reason } if reason.contains(words)),
                "{result:?}"
            );
        }
    }
}

#[test]
fn the_results_of_memory_in_one_answer_are_all_of_the_records_or_all_of_the_copy_behind_them() {
    // `m` and `n` are put ahead of the copy; each row states what stands behind it.
    let head = format!(", {}, {BIND}, {BEHIND}", put_as("n", "q"));
    let case = |steps: &str| needs_find(&with_memory(&format!("{head}{steps}")), "memory");
    let find = |limit: u32, rest: &str| find_of("g", r#"["memory"]"#, limit, rest);
    let (m, n) = (correct_as("m", "q2"), correct_as("n", "q2"));
    let two = find(5, r#""expect": {"count": 2}"#);
    // Runs the case on the stub under the fault, and checks the put and the revision of each result it answered.
    let run = |fault: Option<Fault>, case: &str, cut: bool, results: &[(usize, usize)]| {
        let mut stub = Stub::new(memory_only);
        stub.fault = fault;
        let result = alone(&mut stub, case);
        let (pairs, reports) = answered(&stub);
        let results = results.iter();
        let expected: Vec<_> = results
            .map(|&(put, revision)| pair(&stub, "memory", put, revision))
            .collect();
        assert_eq!(pairs, expected);
        assert_eq!(reports, [searched("memory", cut, Freshness::Stale)]);
        result
    };
    let mixed = |result: CaseResult| {
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(7), reason } if reason.contains("neither all from its records nor all from the copy")),
            "{result:?}"
        );
    };
    // Both corrected: all at the latest, and all at the copy's, pass.
    let both = case(&format!("{m}{n}{two}"));
    assert_eq!(run(None, &both, false, &[(1, 3), (0, 2)]), CaseResult::Pass);
    let at_put = Some(Fault::ResultsAtPut);
    assert_eq!(
        run(at_put, &both, false, &[(1, 1), (0, 0)]),
        CaseResult::Pass
    );
    // `m` at the copy's revision beside `n` at its correction: a run that judges each result alone passes the stub. With
    // `n` corrected first the records held that pair between the two corrections; the copy stands as it was taken, so a
    // run that takes a state between the copy and the records passes the stub too.
    let first = Some(Fault::FirstAtPut);
    mixed(run(first, &both, false, &[(1, 3), (0, 0)]));
    let between = case(&format!("{n}{m}{two}"));
    mixed(run(first, &between, false, &[(1, 2), (0, 0)]));
    // Where the mixed answer also breaks a join the case states, the join is the reason.
    let one = find(1, r#""name": "x", "expect": {"count": 1}"#);
    let equal = find(5, r#""expect": {"equal_to": "x"}"#);
    let joined = case(&format!("{m}{n}{one}{equal}"));
    let result = run(first, &joined, false, &[(1, 3), (0, 0)]);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(8), reason } if reason.contains("differs from the answer of")),
        "{result:?}"
    );
    // A memory put behind the copy is of the records alone. Under a bound of two the scan leaves `n` unread and reports
    // `partial`: a run that asks for one state beside `complete` alone passes the stub.
    let late = put_as("late", "q");
    let cut = with_member(&case(&format!("{m}, {late}{two}")), r#""scan_bound": 2"#);
    assert_eq!(run(None, &cut, true, &[(2, 3), (0, 2)]), CaseResult::Pass);
    mixed(run(at_put, &cut, true, &[(2, 3), (0, 0)]));
    // An unchanged memory, `n` here, is of either: a run that takes it for one of the copy alone fails the right answer,
    // and one that takes the late memory for one of the copy passes the stub. `m` matches both terms and ranks first, so
    // a run whose last result decides passes the stub too.
    let terms =
        find(5, r#""expect": {"includes": ["n"]}"#).replace(r#""query": "q""#, r#""query": "q 2""#);
    let late = case(&format!("{m}, {late}{terms}"));
    assert_eq!(
        run(None, &late, false, &[(0, 2), (2, 3), (1, 1)]),
        CaseResult::Pass
    );
    mixed(run(at_put, &late, false, &[(0, 0), (2, 3), (1, 1)]));
    // In a Find of `memory` and another source the results of `memory` are held to one state as well, whichever is
    // asked first: a run that judges the state where the Find asks `memory` alone passes the stub.
    let bind = bind_of("g", r#"["memory", "derived"]"#, r#"["find", "read"]"#);
    for sources in [r#"["memory", "derived"]"#, r#"["derived", "memory"]"#] {
        let four = find_of("g", sources, 5, r#""expect": {"count": 4}"#);
        let steps = format!(", {}, {bind}, {BEHIND}{m}{n}{four}", put_as("n", "q"));
        let case = needs_find(&with_memory(&steps), "memory");
        assert_eq!(alone(&mut over_both(None), &case), CaseResult::Pass);
        let mut stub = over_both(Some(Fault::FirstAtPut));
        mixed(alone(&mut stub, &case));
        let (pairs, _) = answered(&stub);
        assert!(pairs.contains(&pair(&stub, "memory", 1, 3)));
        assert!(pairs.contains(&pair(&stub, "memory", 0, 0)));
    }
}

#[test]
fn a_find_behind_the_loss_of_the_store_holds_no_result_of_a_source_that_depends_on_it() {
    let bind = bind_of("g", r#"["memory", "derived"]"#, r#"["find", "read"]"#);
    // Two joined Finds state nothing of their answer, and the case puts `behind` behind ahead of the loss.
    let case = |behind: &str, sources: &str| {
        let finds = find_of("g", sources, 5, r#""name": "x", "expect": {}"#)
            + &find_of("g", sources, 5, r#""expect": {"equal_to": "x"}"#);
        let steps = format!(
            r#", {bind}, {{"store": {{"behind": {{"source": "{behind}"}}}}}}, {{"store": "unavailable"}}{finds}"#
        );
        needs_find(&with_memory(&steps), behind)
    };
    // `memory`, and a source that a store step put behind, are of the lost store: a run that takes their results, or a
    // report that they were read, for want of a stated expectation passes the stub, and so does one whose last result,
    // of `derived`, decides, and one that reads the first report or the last alone.
    let (memory, derived) = (r#"["memory"]"#, r#"["derived"]"#);
    let searches = Fault::SearchesWhenLost;
    for (fault, behind, sources) in [
        (searches, "memory", memory),
        (searches, "memory", r#"["memory", "derived"]"#),
        (searches, "derived", memory),
        (searches, "derived", derived),
        (
            Fault::CompleteWhenLost,
            "memory",
            r#"["memory", "derived"]"#,
        ),
        (
            Fault::CompleteWhenLost,
            "memory",
            r#"["derived", "memory"]"#,
        ),
        (Fault::CompleteWhenLost, "derived", derived),
    ] {
        let case = case(behind, sources);
        assert_eq!(alone(&mut over_both(None), &case), CaseResult::Pass);
        let result = alone(&mut over_both(Some(fault)), &case);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(5), reason } if reason.contains("unavailable store finds no memory")),
            "{result:?}"
        );
    }
    // A source put behind after the loss is of the lost store as well: a run that forgets the loss at a later store
    // step, or that keeps the sources put behind ahead of the loss alone, passes the stub.
    let (lost, behind) = (
        r#"{"store": "unavailable"}"#,
        r#"{"store": {"behind": {"source": "derived"}}}"#,
    );
    let ahead = case("derived", derived);
    let late = ahead.replace(&format!("{behind}, {lost}"), &format!("{lost}, {behind}"));
    assert_ne!(late, ahead);
    assert_eq!(alone(&mut over_both(None), &late), CaseResult::Pass);
    let mut searching = over_both(Some(searches));
    let result = alone(&mut searching, &late);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(5), reason } if reason.contains("unavailable store finds no memory")),
        "{result:?}"
    );
    assert_eq!(answered(&searching).0, [pair(&searching, "derived", 0, 0)]);
    // A scan of the lost store that its bound cut short of a match reports `partial` with no result, of `memory` or of
    // a source put behind: a run that reads the results, or `stale`, alone passes the stub, and so does one that reads
    // such a report of `memory` alone.
    for (source, stores, step) in [
        ("memory", lost.to_owned(), 5),
        ("derived", format!("{behind}, {lost}"), 6),
    ] {
        let asked = format!(r#"["{source}"]"#);
        let finds = find_of("g", &asked, 5, r#""name": "x", "expect": {}"#)
            + &find_of("g", &asked, 5, r#""expect": {"equal_to": "x"}"#);
        let steps = format!(", {}, {bind}, {stores}{finds}", put_as("n", "z"));
        let cut = with_member(&with_memory(&steps), r#""scan_bound": 1"#);
        let cut = if source == "memory" {
            cut
        } else {
            needs_find(&cut, source)
        };
        assert_eq!(alone(&mut over_both(None), &cut), CaseResult::Pass);
        let mut partial = over_both(Some(searches));
        let result = alone(&mut partial, &cut);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(at), reason } if *at == step && reason.contains("unavailable store finds no memory")),
            "{result:?}"
        );
        let report = searched(source, true, Freshness::Current);
        assert_eq!(answered(&partial), (vec![], &[report][..]));
    }
    // Another source may hold a store of its own.
    let case = case("memory", derived);
    let mut apart = over_both(Some(searches));
    assert_eq!(alone(&mut apart, &case), CaseResult::Pass);
    assert_eq!(answered(&apart).0, [pair(&apart, "derived", 0, 0)]);
    // Where the answer also breaks a join the case states, the join is the reason: the first Find's one result is of
    // `derived`.
    let sources = r#"["derived", "memory"]"#;
    let steps = format!(
        r#", {bind}, {{"store": "unavailable"}}{}{}"#,
        find_of("g", sources, 1, r#""name": "x", "expect": {}"#),
        find_of("g", sources, 5, r#""expect": {"equal_to": "x"}"#)
    );
    let result = alone(&mut over_both(Some(searches)), &with_memory(&steps));
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(5), reason } if reason.contains("differs from the answer of")),
        "{result:?}"
    );
}

#[test]
fn a_find_of_no_term_behind_a_copy_is_current_on_the_stub() {
    let expect = r#""expect": {"count": 0, "sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}]}"#;
    let find =
        find_of("g", r#"["memory"]"#, 5, expect).replace(r#""query": "q""#, r#""query": """#);
    let steps = format!(", {BIND}, {BEHIND}{}{find}", correct_as("m", "q2"));
    let case = needs_find(&with_memory(&steps), "memory");
    assert_eq!(alone(&mut Stub::new(memory_only), &case), CaseResult::Pass);
}

#[test]
fn two_gateways_bound_at_once_hold_two_handles() {
    let case = with_memory(&format!(
        ", {BIND}, {}",
        bind_of("h", r#"["memory"]"#, r#"["find", "read"]"#)
    ));
    assert_eq!(alone(&mut Stub::new(memory_only), &case), CaseResult::Pass);
    let result = alone(&mut faulty(Fault::ReusesHandle), &case);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(3), reason } if reason.contains("an earlier Bind of the run")),
        "{result:?}"
    );
}

#[test]
fn a_denied_report_the_longest_of_three_chained_finds_states_needs_no_find_of_its_source() {
    fn derived_only(_bind: usize) -> Vec<Capability> {
        vec![capability("derived")]
    }
    let denied = r#""count": 0, "sources": [{"source": "memory", "outcome": "denied"}]"#;
    let case = with_memory(&format!(
        ", {BIND}{}{}{}",
        find_of(
            "g",
            r#"["memory"]"#,
            5,
            &format!(r#""name": "all", "expect": {{{denied}}}"#)
        ),
        find_of(
            "g",
            r#"["memory"]"#,
            3,
            r#""name": "mid", "expect": {"prefix_of": "all"}"#
        ),
        find_of("g", r#"["memory"]"#, 1, r#""expect": {"prefix_of": "mid"}"#)
    ));
    // A loader that carries `denied` one link alone adds Find on `memory` to what the shortest Find needs, so the
    // case goes unserved on a build without that capability, which answers all three.
    assert_eq!(alone(&mut Stub::new(derived_only), &case), CaseResult::Pass);
}

/// A case of version 2's directory, by its file.
fn version_2_case(file: &str) -> Case {
    let path = fixtures_version_2_dir().join(format!("{file}.json"));
    let text = std::fs::read_to_string(path).expect("the case file reads");
    serde_json::from_str(&text).expect("the case file decodes")
}

/// Rejects a suite that classes a case by its own answers alone: six of these files meet no refusal on a build of version 1,
/// and stop at a `reach`, an `end`, a `write` or a `capture`, which the stub does not carry and the scripted provider
/// answers `malformed_request`. That answer is no sign of version 2.
#[test]
fn a_case_that_needs_a_version_which_the_build_does_not_serve_reads_as_not_served() {
    let mut cases = load_cases(&fixtures_version_2_dir()).expect("the cases load");
    // Four files are left out, each for a reason. The first two bind version 1 first and lack a capability there, so they are
    // not served for that. The last two bind version 1 alone and need no other, for an operator's delete and erase. The
    // count makes one more such file a decision.
    let of_version_1 = [
        "words-on-version-1",
        "candidates-under-both-versions",
        "deleted-beside-a-workspace",
        "erased-behind-a-restart",
    ];
    let of_version_1 = of_version_1.map(|file| version_2_case(file).name);
    cases.retain(|case| !of_version_1.contains(&case.name));
    assert_eq!(cases.len(), 73);
    for order in ["the files' order", "its reverse"] {
        let unserved: Vec<Value> = (cases.iter())
            .map(|case| json!({"case": case.name, "capability": {"version": 2}}))
            .collect();
        let builds: [&mut dyn Provider; 2] = [
            &mut Stub::new(memory_only),
            &mut ScriptedProvider::memory_only(),
        ];
        for build in builds {
            let report = run(build, &cases, HOST_REVISION);
            assert_eq!(json!(report.not_served), json!(unserved), "{order}");
            assert!(report.listed_but_not_served.is_empty(), "{report:?}");
            assert!(!report.passed, "a run with nothing passed is not green");
        }
        cases.reverse();
    }
    // This case is refused at version 2 where the build lists the capability, and else keeps the entry of what it lacks.
    let lacks_find = version_2_case("candidates-under-both-versions");
    let run_of = std::slice::from_ref(&lacks_find);
    let report = run(&mut ScriptedProvider::new(), run_of, HOST_REVISION);
    let of_version_2 = json!({"case": lacks_find.name, "capability": {"version": 2}});
    assert_eq!(json!(report.not_served), json!([of_version_2]));
    let find = json!({"source": "host_records", "operation": "find"});
    let results = words(
        &mut Stub::new(memory_only),
        &[bind_alone("[2]"), lacks_find],
    );
    assert_eq!(results, [json!({"version": 2}), find]);
}

/// A case named after its versions, whose one Bind offers them and expects to be bound.
fn bind_alone(versions: &str) -> Case {
    let bind = BIND.replace(r#""versions": [1]"#, &format!(r#""versions": {versions}"#));
    let text =
        format!(r#"{{"name": "{versions}", "steps": [{{"workspace": {{"name": "a"}}}}, {bind}]}}"#);
    let case: Case = serde_json::from_str(&text).expect("the case decodes");
    case.check().expect("the case checks");
    case
}

/// Each case's result in the run: its word, or what a case that was not served lacks.
fn words(stub: &mut Stub, cases: &[Case]) -> Vec<Value> {
    let report = run(stub, cases, HOST_REVISION);
    let word = |case: &portable_conformance::CaseReport| match &case.result {
        CaseResult::NotServed { capability } => json!(capability),
        CaseResult::Pass => json!("pass"),
        CaseResult::Fail { .. } => json!("fail"),
    };
    report.cases.iter().map(word).collect()
}

/// Rejects a suite that goes by the word of one refusal, whether it comes ahead of the Bind that shows the version served
/// or behind it, and one that learns from an answer which no build may give.
#[test]
fn a_build_that_serves_both_versions_and_refuses_one_bind_for_its_version_fails() {
    let mut other = bind_alone("[2]");
    other.name = "other".into();
    let cases = [bind_alone("[2]"), other];
    for (refused, expected) in [(1, ["fail", "pass"]), (2, ["pass", "fail"])] {
        let mut stub = Stub::new(memory_only);
        stub.served = vec![1, 2];
        stub.refuses_request = Some(refused);
        assert_eq!(words(&mut stub, &cases), expected);
    }
    // The list of one refusal shows 2 served, and no Bind is bound at it.
    let mut stub = Stub::new(memory_only);
    stub.served = vec![1, 2];
    stub.refuses_request = Some(2);
    let lists_2 = [bind_alone("[7]"), bind_alone("[2]")];
    let expected = [json!({"version": 7}), json!("fail")];
    assert_eq!(words(&mut stub, &lists_2), expected);
    // Each of these answers to a Bind of 7 is one that no build may give: bound at a version that it did not offer, and a
    // refusal of another word that lists versions, or one that lists the offered version, none or the version 0, or holds no
    // list. The case ahead of it needs version 2 and is told of it by no other answer.
    let cases = [version_2_case("end-denied"), bind_alone("[7]")];
    for fault in [
        Fault::BindsAtVersion1,
        Fault::ListsVersionsBehindTheChoice,
        Fault::OverlappingVersions,
        Fault::UnlistedVersions,
        Fault::EmptyVersions,
        Fault::ZeroVersion,
    ] {
        assert_eq!(words(&mut faulty(fault), &cases), ["fail"; 2], "{fault:?}");
    }
}

/// Rejects a suite that learns from an answer under another request id than its Bind's, or from one to a Bind that the
/// contract refuses ahead of the choice of the version: a malformed one, or one on a gateway that holds a binding. In
/// each run no other answer tells the case that needs version 2 of it.
#[test]
fn an_answer_to_a_bind_that_never_came_to_the_choice_of_the_version_tells_of_none() {
    let end_denied = version_2_case("end-denied");
    let of_two = [end_denied.clone(), bind_alone("[2]")];
    assert_eq!(words(&mut faulty(Fault::WrongId), &of_two), ["fail"; 2]);
    // The one answer that tells of version 2 stands under another id, beside a case that passes.
    let mut stub = Stub::new(memory_only);
    stub.misaddresses_request = Some(2);
    let run_of = [bind_alone("[1]"), bind_alone("[2]")];
    let report = run(&mut stub, &run_of, HOST_REVISION);
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    assert!(
        matches!(&report.cases[1].result, CaseResult::Fail { step: Some(1), reason } if reason.contains("request id")),
        "{report:?}"
    );
    assert!(!report.passed);
    let mut malformed = bind_alone("[7]");
    if let Step::Bind(bind) = &mut malformed.steps[1] {
        bind.extra.insert("more".into(), json!(1));
        bind.expect = BindExpect::Refused(Refusal::MalformedRequest);
    }
    let mut twice = bind_alone("[1]");
    twice.steps.push(bind_alone("[7]").steps[1].clone());
    if let Step::Bind(bind) = &mut twice.steps[2] {
        bind.expect = BindExpect::Refused(Refusal::AlreadyBound);
    }
    for (tells, refused) in [(malformed, 1), (twice, 2)] {
        tells.check().expect("the case checks");
        let mut stub = Stub::new(memory_only);
        stub.refuses_request = Some(refused);
        assert_eq!(words(&mut stub, &[end_denied.clone(), tells]), ["fail"; 2]);
    }
}

/// Rejects a suite that classes a case for a failure ahead of its first step, which the loader or the store of the case gave,
/// and one that leaves a case failed which stopped at a statement ahead of its first call.
#[test]
fn a_case_stopped_ahead_of_its_first_step_stays_failed_and_one_stopped_at_a_statement_does_not() {
    let own_note = version_2_case("own-note");
    let tells = bind_alone("[2]");
    let mut stub = Stub::new(memory_only);
    stub.fails = Some("put");
    let alone = run(&mut stub, std::slice::from_ref(&own_note), HOST_REVISION);
    let stopped = &alone.cases[0].result;
    assert!(
        matches!(stopped, CaseResult::Fail { step: Some(_), reason } if reason.contains("the stub's put broke")),
        "{stopped:?}"
    );
    // The loader refuses the second Bind of one gateway, behind its first look at the versions.
    let mut refused = bind_alone("[2]");
    refused.steps.push(refused.steps[1].clone());
    assert!(refused.check().is_err());
    let report = run(
        &mut stub,
        &[own_note, refused, tells.clone()],
        HOST_REVISION,
    );
    let unserved = json!({"result": "not_served", "capability": {"version": 2}});
    for case in [0, 2] {
        let result = json!(report.cases[case].result);
        assert_eq!(result, unserved, "{report:?}");
    }
    let refused = &report.cases[1].result;
    assert!(
        matches!(refused, CaseResult::Fail { step: None, reason } if reason.contains("already_bound")),
        "{refused:?}"
    );
    // The fault that ended the case before it, which a provider returns at the next `open`, is not lost.
    let mut stub = Stub::new(memory_only);
    stub.fails_open = Some(2);
    let cases = [bind_alone("[1]"), tells.clone(), tells];
    let report = run(&mut stub, &cases, HOST_REVISION);
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    let late = &report.cases[1].result;
    assert!(
        matches!(late, CaseResult::Fail { step: None, reason } if reason.contains("the stub's open broke")),
        "{late:?}"
    );
    assert_eq!(json!(report.cases[2].result), unserved);
    assert!(!report.passed);
}

/// Rejects a suite that forgets the version of a Bind answer which a later check of its step refused: a wrong principal, a
/// word that the contract never sends, or a refusal of the case that lists version 1 alone, ahead of the answer or behind
/// it. A version that the Bind did not offer is none of these.
#[test]
fn a_version_that_a_bind_was_bound_at_is_served_whatever_its_step_finds() {
    let cases = [bind_alone("[2]"), bind_alone("[2]")];
    for fault in [Fault::WrongPrincipal, Fault::SendsAnUnknownReason] {
        let mut stub = faulty(fault);
        stub.served = vec![1, 2];
        stub.refuses_request = Some(1);
        assert_eq!(words(&mut stub, &cases), ["fail"; 2], "{fault:?}");
    }
    let unoffered = [bind_alone("[1]"), bind_alone("[2]")];
    let results = words(&mut faulty(Fault::UnofferedVersion), &unoffered);
    assert_eq!(results, [json!("fail"), json!({"version": 2})]);
    let mut contradicted = bind_alone("[7]");
    if let Step::Bind(bind) = &mut contradicted.steps[1] {
        bind.gateway = "h".into();
        bind.expect = BindExpect::Refused(Refusal::UnsupportedVersion);
    }
    contradicted.steps.push(cases[0].steps[1].clone());
    // The Bind at 2 is accepted where it comes ahead of the refusal, and the report names its version then alone.
    for (refused, accepted) in [(2, vec![1]), (3, vec![1, 2])] {
        contradicted.check().expect("the case checks");
        let mut stub = Stub::new(memory_only);
        stub.served = vec![1, 2];
        stub.refuses_request = Some(refused);
        let run_of = [bind_alone("[1]"), contradicted.clone()];
        let report = run(&mut stub, &run_of, HOST_REVISION);
        assert_eq!(report.cases[0].result, CaseResult::Pass);
        assert!(
            matches!(
                report.cases[1].result,
                CaseResult::Fail { step: Some(2), .. }
            ),
            "{report:?}"
        );
        assert!(!report.passed);
        assert_eq!(Vec::from_iter(report.bound_versions), accepted);
        contradicted.steps.swap(1, 2);
    }
}

/// Rejects a suite that takes the higher versions which a Bind offered as unserved from a bound answer whose words, handle or
/// scope break the contract: the case, which needs version 2 behind that Bind, then hides the breach.
#[test]
fn a_bind_answer_that_breaks_the_contract_tells_of_no_version_it_passed_by() {
    let mut needs_2 = bind_alone("[1, 2, 3]");
    let end = json!({"end": {"gateway": "z", "expect": "denied"}});
    (needs_2.steps).push(serde_json::from_value(end).expect("the step decodes"));
    needs_2.check().expect("the case checks");
    let run_of = [bind_alone("[1]"), needs_2];
    let sound = words(&mut Stub::new(memory_only), &run_of);
    assert_eq!(sound, [json!("pass"), json!({"version": 2})]);
    for (fault, words) in [
        (Fault::WrongPrincipal, "scope"),
        (Fault::WrongWorkspace, "scope"),
        (Fault::EmptyHandle, "HANDLE_BYTES"),
        (Fault::LongHandle, "HANDLE_BYTES"),
        (Fault::IssuesNoBinding, "where no Bind bound"),
        (Fault::ReusesHandle, "an earlier Bind of the run"),
        (Fault::SendsAnUnknownReason, "never sends"),
    ] {
        let report = run(&mut faulty(fault), &run_of, HOST_REVISION);
        let result = &report.cases[1].result;
        assert!(
            matches!(result, CaseResult::Fail { step: Some(1), reason } if reason.contains(words)),
            "{fault:?}: {result:?}"
        );
    }
}

/// Rejects a suite that takes a version which no answer told of as unserved, or one below the bound version, and one that
/// classes only the cases behind the first answer that tells. Rejects one too that classes a case for a version which it
/// can do without, or names another than the lowest of the first set it lacks.
#[test]
fn a_failed_case_stays_failed_where_the_build_serves_its_version_or_no_answer_told_of_it() {
    let version_1 = load_cases(&cases("sample")).expect("the sample cases load");
    let failing = version_1.into_iter().find(|case| case.name == FAILS);
    let of_version_1 = failing.expect("the failing case");
    let of_version_2 = bind_alone("[2]");
    let unserved = json!({"version": 2});
    let mut of_either = of_version_1.clone();
    for step in &mut of_either.steps {
        if let Step::Bind(bind) = step {
            bind.versions = vec![1, 2];
        }
    }
    of_either.check().expect("the case checks");
    let mut of_3_then_2 = bind_alone("[3]");
    let mut second = of_version_2.steps[1].clone();
    if let Step::Bind(bind) = &mut second {
        bind.gateway = "h".into();
    }
    of_3_then_2.steps.push(second);
    let run_of = [
        of_version_1.clone(),
        of_either,
        of_version_2,
        bind_alone("[3, 2]"),
        of_3_then_2,
    ];
    let expected = [
        json!("fail"),
        json!("fail"),
        unserved.clone(),
        unserved.clone(),
        json!({"version": 3}),
    ];
    assert_eq!(words(&mut Stub::new(memory_only), &run_of), expected);
    // Each fails at a call that the stub does not carry: the first two ahead of every answer, the third behind a Bind that
    // offers version 1 alone.
    let untold = ["end-denied", "reach-denied", "capture-on-version-1"].map(version_2_case);
    assert_eq!(words(&mut Stub::new(memory_only), &untold), ["fail"; 3]);
    // A case behind it tells of version 2: by the list of a refusal, whatever versions that Bind offered and also where the
    // case expects it, or by a Bind bound at version 1 that offered 2 as well. One bound at 2 tells nothing of version 1.
    let [end_denied, ..] = untold;
    let mut expected_refusal = bind_alone("[7]");
    if let Step::Bind(bind) = &mut expected_refusal.steps[1] {
        bind.expect = BindExpect::Refused(Refusal::UnsupportedVersion);
    }
    for tells in [bind_alone("[2]"), expected_refusal] {
        let told = [end_denied.clone(), tells];
        let results = words(&mut Stub::new(memory_only), &told);
        assert_eq!(results[0], unserved, "{told:?}");
    }
    let offers_both = bind_alone("[1, 2]");
    let told = [end_denied, offers_both.clone()];
    let report = run(&mut Stub::new(memory_only), &told, HOST_REVISION);
    let entry = json!({"case": told[0].name, "capability": unserved});
    assert_eq!(json!(report.not_served), json!([entry]));
    assert!(report.passed, "one case passes and none fails: {report:?}");
    // Of the versions 2 and 3 that the second of these needs one of, the first tells of 2 alone.
    let end_denied = version_2_case("end-denied");
    let told_of_2 = [offers_both.clone(), bind_alone("[2, 3]"), end_denied];
    assert_eq!(
        words(&mut faulty(Fault::BindsAtVersion1), &told_of_2),
        [json!("pass"), json!("fail"), json!({"version": 2})]
    );
    let mut both = Stub::new(memory_only);
    both.served = vec![1, 2];
    both.fails = Some("put");
    assert_eq!(
        words(&mut both, &[offers_both, of_version_1]),
        ["pass", "fail"]
    );
}

/// Rejects a suite that pairs the entry of the case that lacks a version with what the next case's Bind answer lacked: it
/// lists the first case for the capability that the second was denied. The third case's own Bind answer lists more than the
/// second's, for which it fails.
#[test]
fn a_case_that_lacks_a_version_leaves_the_next_one_paired_with_the_capability_it_was_denied() {
    fn on_the_second_bind(bind: usize) -> Vec<Capability> {
        if bind == 1 {
            vec![capability("memory"), capability("derived")]
        } else {
            memory_only(bind)
        }
    }
    let derived = (passing_cases().into_iter()).find(|case| case.name == NOT_SERVED);
    let run_of = [
        bind_alone("[2]"),
        derived.expect("the derived case"),
        bind_alone("[1]"),
    ];
    let report = run(&mut Stub::new(on_the_second_bind), &run_of, HOST_REVISION);
    let of_derived =
        json!({"case": NOT_SERVED, "capability": {"source": "derived", "operation": "find"}});
    let of_version_2 = json!({"case": "[2]", "capability": {"version": 2}});
    assert_eq!(json!(report.not_served), json!([of_version_2, of_derived]));
    // An entry of a capability keeps its bytes, and so the order of its members.
    assert_eq!(
        serde_json::to_string(&report.listed_but_not_served).expect("it encodes"),
        format!(
            r#"[{{"case":"{NOT_SERVED}","capability":{{"source":"derived","operation":"find"}}}}]"#
        )
    );
    assert_eq!(json!(report.listed_but_not_served), json!([of_derived]));
    let third = &report.cases[2].result;
    assert!(
        matches!(third, CaseResult::Fail { step: Some(1), reason } if reason.contains("than the run's first")),
        "{third:?}"
    );
    assert!(!report.passed);
}
