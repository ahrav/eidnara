//! The planted faults of a client on the scripted provider: the release set runs through each, and the comparison
//! with the run at the interface names the faults the set catches.

mod faulty;

use faulty::{FAULTS, Fault, HOST_REVISION, lists, through};
use portable_conformance::{Case, CaseResult, ScriptedProvider, fixtures_dir, load_cases, run};

#[test]
fn the_release_set_catches_all_but_the_listed_faults_of_a_client_on_the_scripted_provider() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let at_interface = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    assert!(at_interface.passed);
    let reports: Vec<_> = (FAULTS.iter())
        .map(|&fault| (fault, through(ScriptedProvider::new(), fault, &cases).0))
        .collect();
    let (uncaught, passing) = lists(&at_interface, &reports);
    let expected = [
        // Each case observes identical contract answers for its bound host session and a fixed host session.
        Fault::BindNamesAFixedHostSession,
        // No memory of the set holds a label until issue 1387's cases land, so a dropped label changes no result.
        Fault::FindDropsTheLabels,
        // Every refused Read of the set is a raw line, which no client writes; the case with values out of range
        // catches it.
        Fault::ReadReadsARefusalAsUnavailable,
        // As for Find: no memory of the set holds a label.
        Fault::ReadDropsTheLabel,
    ];
    assert_eq!(uncaught, expected, "the faults no case catches");
    // The suite's own word passes the run under one more, which the comparison alone catches: a client that drops
    // Bind's capabilities leaves every case that needs one not served, and a case not served passes the run.
    let expected = [
        Fault::BindNamesAFixedHostSession,
        Fault::BindDropsTheCapabilities,
        Fault::FindDropsTheLabels,
        Fault::ReadReadsARefusalAsUnavailable,
        Fault::ReadDropsTheLabel,
    ];
    assert_eq!(passing, expected, "the faults under which the run passes");
}

/// The listed fault in reading a Read's refusal is live: a Read out of range, which the client refuses itself and
/// no case of the release set holds, fails the case through the faulty client at that Read. A plant that changes
/// nothing fails the test.
#[test]
fn a_read_out_of_range_catches_the_listed_misread_of_a_read_s_refusal() {
    let case: Case = serde_json::from_value(serde_json::json!({"name": "inline", "steps": [
        {"workspace": {"name": "a"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
            "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}},
        {"read": {"gateway": "g", "source": "memory", "key": "unwritten", "deadline_ms": 5001,
            "expect": {"refused": "malformed_request"}}}
    ]}))
    .expect("a case");
    let cases = [case];
    assert!(run(&mut ScriptedProvider::new(), &cases, HOST_REVISION).passed);
    let (report, _) = through(
        ScriptedProvider::new(),
        Fault::ReadReadsARefusalAsUnavailable,
        &cases,
    );
    assert!(
        matches!(
            report.cases[0].result,
            CaseResult::Fail { step: Some(2), .. }
        ),
        "{:?}",
        report.cases[0].result
    );
}
