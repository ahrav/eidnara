//! The case files of the release against the scripted provider: every case passes, the `stale` cases alone go
//! unserved on a provider that does not list the derived source, and the files reach every outcome word, gap and
//! refusal that a case can build.

use std::collections::HashSet;

use portable_conformance::{
    BindExpect, Case, CaseResult, DERIVED_SOURCE, FindExpect, Memory, Needed, Provider, ReadWord,
    Report, ScriptedProvider, Sent, Statement, Step, Stored, fixtures_dir, load_cases, run_dir,
};
use portable_contract::{
    BindBody, BindRequest, Coverage, FindAnswer, FindBody, FindRequest, Freshness, Gap,
    MemoryContent, Operation, ReadAnswer, ReadRequest, Refusal, query_terms,
};
use serde_json::Map;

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

fn sent<T>(request: T) -> Sent<T> {
    Sent {
        request,
        extra: Map::new(),
    }
}

fn opened() -> ScriptedProvider {
    let mut provider = ScriptedProvider::new();
    provider.open(None).expect("a store opens");
    for workspace in ["a", "b"] {
        let statement = Statement::Workspace {
            workspace: workspace.into(),
            directory: None,
            existing_project: false,
            resolves: true,
        };
        provider.seed(&statement).expect("the workspace applies");
    }
    provider
}

fn put(provider: &mut ScriptedProvider, workspace: &str, summary: &str) -> Stored {
    let content = MemoryContent {
        category: "DECISION".into(),
        summary: summary.into(),
        rationale: "a memory the test puts".into(),
    };
    let memory = Memory {
        content,
        writer: "assistant".into(),
        lineage: "test".into(),
    };
    seed(
        provider,
        Statement::Put {
            workspace: workspace.into(),
            memory,
        },
    )
}

fn seed(provider: &mut ScriptedProvider, statement: Statement) -> Stored {
    (provider.seed(&statement).expect("the statement applies")).expect("the memory is stored")
}

fn bind(provider: &mut ScriptedProvider, gateway: &str, operations: &[&str]) -> BindBody {
    let request = BindRequest {
        request_id: format!("bind-{gateway}"),
        versions: vec![1],
        workspace: "a".into(),
        principal: "p".into(),
        host_session: "s".into(),
        sources: vec!["memory".into()],
        operations: operations
            .iter()
            .map(|&operation| operation.into())
            .collect(),
        directory: None,
        existing_project: false,
    };
    (provider
        .bind(gateway, &sent(request))
        .expect("the call completes"))
    .body
}

fn handle(provider: &mut ScriptedProvider) -> String {
    match bind(provider, "g", &["find", "read"]) {
        BindBody::Bound { handle, .. } => handle,
        refused => panic!("{refused:?}"),
    }
}

fn find(provider: &mut ScriptedProvider, handle: &str, query: &str, limit: u32) -> FindAnswer {
    let request = FindRequest {
        request_id: format!("find-{limit}"),
        handle: handle.into(),
        query: query.into(),
        sources: vec!["memory".into()],
        limit,
        deadline_ms: 1000,
        candidates: None,
    };
    (provider.find("g", &sent(request))).expect("the call completes")
}

fn read(provider: &mut ScriptedProvider, handle: &str, key: &str, revision: u64) -> ReadAnswer {
    let request = ReadRequest {
        request_id: "read".into(),
        handle: handle.into(),
        source: "memory".into(),
        key: key.into(),
        revision,
        deadline_ms: 1000,
    };
    (provider.read("g", &sent(request))).expect("the call completes")
}

#[test]
fn another_workspaces_writes_change_no_pair_and_no_answer_of_a_workspace() {
    let answers = |others_write: bool| {
        let mut provider = opened();
        if others_write {
            let theirs = put(&mut provider, "b", "kilo");
            let hidden = put(&mut provider, "a", "kilo");
            let retire = Statement::Retire {
                key: hidden.key,
                revision: hidden.revision,
            };
            provider.seed(&retire).expect("the retirement applies");
            seed(&mut provider, correct(&theirs));
        }
        let first = put(&mut provider, "a", "kilo");
        if others_write {
            let theirs = put(&mut provider, "b", "kilo");
            seed(&mut provider, correct(&theirs));
        }
        let corrected = seed(&mut provider, correct(&first));
        if others_write {
            put(&mut provider, "b", "kilo");
        }
        let handle = handle(&mut provider);
        let mut found = find(&mut provider, &handle, "kilo", 5);
        match &mut found.body {
            FindBody::Found { results, .. } => {
                for result in results {
                    assert_eq!(result.key, corrected.key);
                    result.key.clear();
                }
            }
            refused => panic!("{refused:?}"),
        }
        let read = read(&mut provider, &handle, &corrected.key, corrected.revision);
        let answers = (first.revision, corrected.revision, found, read);
        (corrected.key, answers)
    };
    let (key, quiet) = answers(false);
    assert_eq!(answers(true).1, quiet);
    assert_ne!(
        answers(false).0,
        key,
        "two stores of one history draw different keys"
    );
}

fn correct(stored: &Stored) -> Statement {
    Statement::Correct {
        key: stored.key.clone(),
        revision: stored.revision,
        summary: "kilo".into(),
        rationale: "the corrected memory".into(),
    }
}
