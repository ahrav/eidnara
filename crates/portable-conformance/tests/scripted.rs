//! The case files of the release against the scripted provider: every case passes, the `stale` cases alone go
//! unserved on a provider that does not list the derived source, and the files reach every outcome word, gap and
//! refusal that a case can build.

use std::collections::HashSet;

use portable_conformance::{
    BindExpect, Case, CaseResult, DERIVED_SOURCE, FindExpect, Needed, Provider, ReadWord, Report,
    ScriptedProvider, Step, fixtures_dir, load_cases, run_dir,
};
use portable_contract::{Coverage, Freshness, Gap, Operation, Refusal, query_terms};

const HOST_REVISION: &str = "0123456789abcdef0123456789abcdef01234567";

fn fixtures() -> Vec<Case> {
    load_cases(&fixtures_dir()).expect("the case files load")
}

fn release_run(provider: &mut dyn Provider) -> Report {
    run_dir(provider, &fixtures_dir(), HOST_REVISION).expect("the case files load")
}

fn derived_find() -> Needed {
    Needed {
        source: DERIVED_SOURCE.into(),
        operation: Operation::Find,
    }
}

#[test]
fn every_case_file_passes_on_the_scripted_provider_and_none_goes_unserved() {
    let report = release_run(&mut ScriptedProvider::new());
    for case in &report.cases {
        assert_eq!(case.result, CaseResult::Pass, "{}", case.name);
    }
    assert!(report.not_served.is_empty() && report.passed, "{report:?}");
}

#[test]
fn without_the_derived_source_the_stale_cases_alone_go_unserved_and_the_rest_pass() {
    let stale: HashSet<String> = (fixtures().into_iter())
        .filter(|case| case.capability == Some(derived_find()))
        .map(|case| case.name)
        .collect();
    assert!(!stale.is_empty(), "a case names the derived source");
    let report = release_run(&mut ScriptedProvider::without_derived_source());
    for case in &report.cases {
        let expected = if stale.contains(&case.name) {
            CaseResult::NotServed {
                capability: derived_find(),
            }
        } else {
            CaseResult::Pass
        };
        assert_eq!(case.result, expected, "{}", case.name);
    }
    let unserved: HashSet<String> = report
        .not_served
        .iter()
        .map(|case| case.case.clone())
        .collect();
    assert_eq!(unserved, stale);
    assert!(report.listed_but_not_served.is_empty() && report.passed);
}

/// What the case files expect, gathered over every step of every file.
#[derive(Default)]
struct Expected {
    bind_refusals: HashSet<String>,
    coverages: Vec<Coverage>,
    no_match: bool,
    find_refused: bool,
    read_words: HashSet<String>,
    read_refused: bool,
}

fn expected(cases: &[Case]) -> Expected {
    let mut expected = Expected::default();
    for step in cases.iter().flat_map(|case| &case.steps) {
        match step {
            Step::Bind(bind) => {
                if let BindExpect::Refused(refusal) = bind.expect {
                    expected.bind_refusals.insert(format!("{refusal:?}"));
                }
            }
            Step::Find(find) => {
                let FindExpect {
                    refused,
                    count,
                    sources,
                    ..
                } = &find.expect;
                expected.find_refused |= *refused == Some(Refusal::MalformedRequest);
                let reports = sources.iter().flatten();
                expected.no_match |= *count == Some(0)
                    && !query_terms(&find.query).is_empty()
                    && sources.is_some()
                    && (reports.clone())
                        .all(|report| matches!(report.coverage, Coverage::Complete { .. }));
                expected
                    .coverages
                    .extend(reports.map(|report| report.coverage));
            }
            Step::Read(read) => {
                expected.read_refused |= read.expect.refused == Some(Refusal::MalformedRequest);
                if let Some(word) = read.expect.outcome {
                    expected.read_words.insert(format!("{word:?}"));
                }
            }
            _ => {}
        }
    }
    expected
}

#[test]
fn the_case_files_reach_every_outcome_word_gap_and_refusal_a_case_can_build() {
    // The words the contract defines that no statement of the case format builds: the reserved path (ID3) and
    // the deadline and interrupted-read gaps (FD3). Every other word has a case.
    const LEFT_OUT: [&str; 3] = ["ReservedPathPresent", "Deadline", "ReadInterrupted"];
    let named = |words: Vec<String>| -> HashSet<String> {
        (words.into_iter())
            .filter(|word| !LEFT_OUT.contains(&word.as_str()))
            .collect()
    };
    let expected = expected(&fixtures());
    let reached = |coverage: Coverage| expected.coverages.contains(&coverage);
    for freshness in [Freshness::Current, Freshness::Stale] {
        assert!(reached(Coverage::Complete { freshness }), "{freshness:?}");
    }
    assert!(reached(Coverage::Denied) && reached(Coverage::Unavailable));
    let gaps = (expected.coverages.iter()).filter_map(|coverage| match coverage {
        Coverage::Partial { gap, .. } => Some(format!("{gap:?}")),
        _ => None,
    });
    let all_gaps = [Gap::ScanBound, Gap::Deadline, Gap::ReadInterrupted];
    assert_eq!(
        gaps.collect::<HashSet<_>>(),
        named(all_gaps.iter().map(|gap| format!("{gap:?}")).collect())
    );
    assert!(expected.no_match, "a case expects no match");
    assert!(expected.find_refused && expected.read_refused);
    let words = [
        ReadWord::Content,
        ReadWord::Changed,
        ReadWord::Missing,
        ReadWord::Denied,
        ReadWord::Unavailable,
    ];
    let words: HashSet<String> = words.iter().map(|word| format!("{word:?}")).collect();
    assert_eq!(expected.read_words, words);
    let refusals = [
        Refusal::MalformedRequest,
        Refusal::AlreadyBound,
        Refusal::UnsupportedVersion,
        Refusal::DirectoryUnresolved,
        Refusal::ReservedPathPresent,
        Refusal::DaemonUnreachable,
    ];
    let refusals = named(refusals.iter().map(|word| format!("{word:?}")).collect());
    assert_eq!(expected.bind_refusals, refusals);
}
