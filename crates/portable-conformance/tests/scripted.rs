//! The case files of the release against the scripted provider: every case passes, the `stale` cases, the cautions
//! file, the hide file, shared case 3's file behind a hide and the files of the host's own records alone go unserved on
//! a provider that lists `memory` alone, a provider that breaks a rule fails the file that holds it, and the files reach
//! every outcome word, gap and
//! refusal that a case can build. Direct tests through the provider interface show what a case file cannot send
//! or state. A case file cannot send a request with an empty request id, a query that is a record's key or the handle
//! of a binding that was closed, and it runs on one store. It cannot state the capability list, the served versions, a
//! handle's width, the values of a key or a revision, or an answer held against the answer of a second store. The text
//! fields at and past their bound of 512 KiB are built here rather than written out in a file.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::time::{Duration, Instant};

use portable_conformance::{
    BindExpect, CAUTIONED_SOURCE, Case, CaseResult, Caution, DERIVED_SOURCE, FindExpect, Lacked,
    Memory, Needed, NotServed, Opened, Provider, ProviderError, ReadWord, Report, ScriptedProvider,
    Sent, Statement, Step, StoreState, Stored, fixtures_dir, load_cases, run, run_dir,
    run_with_marks,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Candidate, Capability, Coverage, DEADLINE_MS, EndBody,
    EndOutcome, EndRequest, FindAnswer, FindBody, FindRequest, FindResult, Freshness, Gap,
    HOST_RECORDS_SOURCE, LIMIT, Label, MAX_LINEAGE_BYTES, MAX_SOURCE_KIND_BYTES,
    MAX_TEXT_FIELD_BYTES, MemoryContent, Operation, Provenance, ReachBody, ReachOutcome,
    ReachRequest, ReachSource, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Request,
    Scope, SourceReport, Waiting, WriteBody, WriteOutcome, decode_request, query_terms,
};
use serde_json::{Map, Value, json};

const HOST_REVISION: &str = "0123456789abcdef0123456789abcdef01234567";

fn fixtures() -> Vec<Case> {
    load_cases(&fixtures_dir()).expect("the case files load")
}

fn release_run(provider: &mut dyn Provider) -> Report {
    let report = run_dir(provider, &fixtures_dir(), HOST_REVISION).expect("the case files load");
    let reported: Vec<String> = report.cases.iter().map(|case| case.name.clone()).collect();
    let loaded: Vec<String> = fixtures().into_iter().map(|case| case.name).collect();
    assert_eq!(reported, loaded);
    report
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
    // It runs in process: no program stands behind it, and no gateway of its ends with a daemon.
    assert_eq!((report.program, report.answered_in_place), (None, 0));
}

#[test]
fn on_a_provider_that_lists_memory_alone_the_cases_that_need_another_source_alone_go_unserved() {
    let expects_stale = |case: &Case| {
        (case.steps.iter()).any(|step| match step {
            Step::Find(find) => (find.expect.sources.iter().flatten()).any(|report| {
                matches!(
                    report.coverage,
                    Coverage::Complete {
                        freshness: Freshness::Stale
                    } | Coverage::Partial {
                        freshness: Freshness::Stale,
                        ..
                    }
                )
            }),
            _ => false,
        })
    };
    let stale: HashSet<String> = (fixtures().into_iter())
        .filter(expects_stale)
        .map(|case| case.name)
        .collect();
    let tagged: HashSet<String> = (fixtures().into_iter())
        .filter(|case| case.capability == Some(derived_find()))
        .map(|case| case.name)
        .collect();
    assert!(!stale.is_empty(), "a case expects stale");
    assert_eq!(tagged, stale, "the cases that name the derived source");
    // The cases that name the host's records are the four files of them.
    let hosted: HashSet<String> = (fixtures().into_iter())
        .filter(|case| case.capability == Some(host_records_find()))
        .map(|case| case.name)
        .collect();
    assert_eq!(hosted, HashSet::from(HOST_RECORDS_FILES.map(named_in)));
    // The cases that state a caution or hide a memory are the cautions file, the hide file, shared case 3's file behind a
    // hide and one of those four, which lacks the capability it names first.
    let marked: HashSet<String> = (fixtures().into_iter())
        .filter(marks)
        .map(|case| case.name)
        .collect();
    let named = HashSet::from(
        [
            "label-cautioned.json",
            "hide.json",
            "host-records-beside-hidden.json",
            "shared-case-3-fresh-run-behind-a-hide.json",
        ]
        .map(named_in),
    );
    assert_eq!(marked, named);
    let lacking = |name: &String| {
        (stale.contains(name).then(derived_find))
            .or(hosted.contains(name).then(host_records_find))
            .or(marked.contains(name).then(cautioned_find))
    };
    let report = release_run(&mut ScriptedProvider::memory_only());
    for case in &report.cases {
        let expected = match lacking(&case.name) {
            Some(capability) => CaseResult::NotServed {
                capability: Lacked::Capability(capability),
            },
            None => CaseResult::Pass,
        };
        assert_eq!(case.result, expected, "{}", case.name);
    }
    let inferred = named_in("label-inferred.json");
    assert!(
        report
            .cases
            .iter()
            .any(|case| case.name == inferred && case.result == CaseResult::Pass)
    );
    let unserved: Vec<NotServed> = (report.cases.iter())
        .filter_map(|case| {
            let capability = lacking(&case.name)?;
            let case = case.name.clone();
            Some(NotServed {
                case,
                capability: Lacked::Capability(capability),
            })
        })
        .collect();
    assert_eq!(report.not_served, unserved);
    assert!(report.listed_but_not_served.is_empty() && report.passed);
}

/// The case files of the host's own records.
const HOST_RECORDS_FILES: [&str; 4] = [
    "host-records-behind-a-restart.json",
    "host-records-withheld.json",
    "host-records-beside-memory.json",
    "host-records-beside-hidden.json",
];

fn host_records_find() -> Needed {
    Needed {
        source: HOST_RECORDS_SOURCE.into(),
        operation: Operation::Find,
    }
}

/// The name of the case in this file of the release.
fn named_in(file: &str) -> String {
    let text = std::fs::read(fixtures_dir().join(file)).expect("the case file reads");
    (serde_json::from_slice::<Case>(&text).expect("the case file decodes")).name
}

fn marks(case: &Case) -> bool {
    (case.steps.iter()).any(|step| matches!(step, Step::Caution(_) | Step::Hide(_)))
}

fn cautioned_find() -> Needed {
    Needed {
        source: CAUTIONED_SOURCE.into(),
        operation: Operation::Find,
    }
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
    /// Each member beyond the request's own that a refused Find or Read names, as `find project`.
    refused_members: HashSet<String>,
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
                if *refused == Some(Refusal::MalformedRequest) {
                    let members = find.extra.keys().map(|member| format!("find {member}"));
                    expected.refused_members.extend(members);
                }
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
                if read.expect.refused == Some(Refusal::MalformedRequest) {
                    let members = read.extra.keys().map(|member| format!("read {member}"));
                    expected.refused_members.extend(members);
                }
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
    // The words no statement of the case format builds, which the gateway tickets test instead.
    const LEFT_OUT: [&str; 4] = [
        "ReservedPathPresent",
        "DaemonBusy",
        "Deadline",
        "ReadInterrupted",
    ];
    let named = |words: Vec<String>| -> HashSet<String> {
        (words.into_iter())
            .filter(|word| !LEFT_OUT.contains(&word.as_str()))
            .collect()
    };
    // Every word but `stale` is reached by a case that a build without the derived source serves.
    let (derived, rest): (Vec<Case>, Vec<Case>) =
        (fixtures().into_iter()).partition(|case| case.capability == Some(derived_find()));
    let served: Vec<Case> = rest.into_iter().filter(|case| !marks(case)).collect();
    let stale = Coverage::Complete {
        freshness: Freshness::Stale,
    };
    assert!(expected(&derived).coverages.contains(&stale), "stale");
    let expected = expected(&served);
    let reached = |coverage: Coverage| expected.coverages.contains(&coverage);
    let current = Coverage::Complete {
        freshness: Freshness::Current,
    };
    assert!(reached(current), "current");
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
    for member in ["project", "user", "harness"] {
        for call in ["find", "read"] {
            let named = expected
                .refused_members
                .contains(&format!("{call} {member}"));
            assert!(named, "a case refuses a {call} that names a {member}");
        }
    }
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
        Refusal::DaemonBusy,
    ];
    let refusals = named(refusals.iter().map(|word| format!("{word:?}")).collect());
    assert_eq!(expected.bind_refusals, refusals);
}

/// The contract's rule for a source kind past its bound, which no release case holds since no build of this
/// product stores one: in `tests/cases/writer-bound`, the scripted provider leaves a memory whose writer passes
/// 4,096 bytes out of Find and reads its key `missing`, while a memory beside it whose writer is at the bound is
/// found and read with that writer as its source kind.
#[test]
fn a_writer_past_the_bound_is_not_served() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/writer-bound");
    let report =
        run_dir(&mut ScriptedProvider::new(), &dir, HOST_REVISION).expect("the case loads");
    assert_eq!(report.cases.len(), 1);
    assert_eq!(report.cases[0].result, CaseResult::Pass, "{report:?}");
}

/// Behind an `end` of the binding the provider holds nothing of it: neither the handle nor what its Bind carried.
#[test]
fn an_end_of_the_binding_drops_what_the_provider_held_of_it() {
    let mut provider = reopened(ScriptedProvider::both_versions());
    let answer = bind_on(&mut provider, "g", "b", &["memory"], &["end"], vec![2]);
    let BindBody::Bound { handle, .. } = answer.body else {
        panic!("the Bind is refused");
    };
    assert!(format!("{provider:?}").contains(&handle));
    let request = EndRequest {
        request_id: "e".into(),
        handle: handle.clone(),
        source: None,
    };
    let answer = provider.end("g", &sent(request)).expect("an answer");
    let outcome = EndOutcome::Ended;
    assert_eq!(answer.body, EndBody::Answered { outcome });
    let held = format!("{provider:?}");
    assert!(
        !held.contains(&handle) && !held.contains("principal"),
        "{held}"
    );
}

/// Built without its mode the provider lists no `write`, for a binding of either version, and denies one that the binding
/// allows; in the mode it lists `write` for both and serves it on one of version 2, whichever versions it served ahead of
/// it, and stores an assistant's statement. A binding made ahead of the mode does not outlive it. Behind the loss of the
/// store, and behind the restart that ends it, a served `write` on the old binding answers `unavailable`.
#[test]
fn a_write_is_listed_and_served_in_its_mode_alone() {
    let both = ScriptedProvider::both_versions;
    let denied = || WriteBody::Answered(WriteOutcome::Denied);
    for (provider, serves) in [
        (both(), false),
        (both().with_write(), true),
        (ScriptedProvider::new().with_write(), true),
    ] {
        let mut provider = reopened(provider);
        let bound = |provider: &mut ScriptedProvider, gateway, version| {
            let answer = bind_on(
                provider,
                gateway,
                "b",
                &["memory"],
                &["read", "write"],
                vec![version],
            );
            let BindBody::Bound {
                handle,
                capabilities,
                ..
            } = answer.body
            else {
                panic!("the Bind is refused");
            };
            let listed = capabilities[0].operations.contains(&Operation::Write);
            assert_eq!(listed, serves, "version {version}");
            handle
        };
        bound(&mut provider, "h", 1);
        let handle = bound(&mut provider, "g", 2);
        let line = format!(
            r#"{{"write":{{"request_id":"w","handle":"{handle}","source":"memory","write_id":"a-lamp","deadline_ms":1000,"put":{{"content":{{"category":"DECISION","summary":"delta","rationale":""}}}}}}}}"#
        );
        let Ok(Request::Write(request)) = decode_request(line.as_bytes()) else {
            panic!("a `write` decodes");
        };
        let answered = |provider: &mut ScriptedProvider| {
            let answer = provider.write("g", &sent(request.clone()));
            answer.expect("an answer").body
        };
        match answered(&mut provider) {
            WriteBody::Answered(WriteOutcome::Written { key, revision }) if serves => {
                // The deadline is no part of what tells the `write` sent again.
                let mut later = sent(request.clone());
                later.request.request_id = "w-2".into();
                later.request.deadline_ms = 9;
                let again = provider.write("g", &later).expect("an answer");
                assert_eq!(again.request_id.as_deref(), Some("w-2"));
                let first = WriteOutcome::Written {
                    key: key.clone(),
                    revision,
                };
                assert_eq!(again.body, WriteBody::Answered(first));
                let answer = read(&mut provider, &handle, &key, revision).body;
                let ReadBody::Answered(ReadOutcome::Content { provenance, .. }) = answer else {
                    panic!("the record is read: {answer:?}");
                };
                assert_eq!(provenance.source_kind, "assistant");
            }
            body => assert_eq!((body, serves), (denied(), false)),
        }
        let lost = [WriteOutcome::Denied, WriteOutcome::Unavailable][usize::from(serves)].clone();
        for state in [StoreState::Unavailable, StoreState::Restarted] {
            provider.set_store(&state).expect("the store state applies");
            assert_eq!(answered(&mut provider), WriteBody::Answered(lost.clone()));
        }
        let mut anew = provider.with_write();
        assert_eq!(answered(&mut anew), denied());
    }
}

fn sent<T>(request: T) -> Sent<T> {
    Sent {
        request,
        extra: Map::new(),
    }
}

fn opened() -> ScriptedProvider {
    reopened(ScriptedProvider::new())
}

/// Opens a store on the provider and states the workspaces `a` and `b`, with no directory.
fn reopened<P: Provider>(mut provider: P) -> P {
    provider.open(None).expect("a store opens");
    for workspace in ["a", "b"] {
        let statement = Statement::workspace(workspace);
        provider.seed(&statement).expect("the workspace applies");
    }
    provider
}

fn put(provider: &mut dyn Provider, workspace: &str, summary: &str) -> Stored {
    put_content(
        provider,
        workspace,
        "DECISION",
        summary,
        "a memory the test puts",
    )
}

fn put_content(
    provider: &mut dyn Provider,
    workspace: &str,
    category: &str,
    summary: &str,
    rationale: &str,
) -> Stored {
    let content = MemoryContent {
        category: category.into(),
        summary: summary.into(),
        rationale: rationale.into(),
    };
    let memory = Memory {
        content,
        writer: "assistant".into(),
        lineage: "test".into(),
        author: None,
        own: false,
    };
    put_memory(provider, workspace, memory)
}

fn put_memory(provider: &mut dyn Provider, workspace: &str, memory: Memory) -> Stored {
    seed(
        provider,
        Statement::Put {
            workspace: workspace.into(),
            memory,
        },
    )
}

fn seed(provider: &mut dyn Provider, statement: Statement) -> Stored {
    (provider.seed(&statement).expect("the statement applies")).expect("the memory is stored")
}

fn bind(provider: &mut ScriptedProvider, operations: &[&str], versions: Vec<u32>) -> BindBody {
    bind_on(provider, "g", "bind", &["memory"], operations, versions).body
}

fn bind_on(
    provider: &mut dyn Provider,
    gateway: &str,
    request_id: &str,
    sources: &[&str],
    operations: &[&str],
    versions: Vec<u32>,
) -> BindAnswer {
    let request = BindRequest {
        request_id: request_id.into(),
        versions,
        workspace: "a".into(),
        principal: "p".into(),
        host_session: "s".into(),
        sources: sources.iter().map(|&source| source.into()).collect(),
        operations: operations
            .iter()
            .map(|&operation| operation.into())
            .collect(),
        directory: None,
        existing_project: false,
    };
    (provider.bind(gateway, &sent(request))).expect("the call completes")
}

fn handle(provider: &mut ScriptedProvider) -> String {
    match bind(provider, &["find", "read"], vec![1]) {
        BindBody::Bound { handle, .. } => handle,
        refused => panic!("{refused:?}"),
    }
}

fn find(provider: &mut ScriptedProvider, handle: &str, query: &str, limit: u32) -> FindAnswer {
    find_on(provider, handle, "memory", query, limit)
}

fn find_on(
    provider: &mut dyn Provider,
    handle: &str,
    source: &str,
    query: &str,
    limit: u32,
) -> FindAnswer {
    let request = FindRequest {
        request_id: format!("find-{limit}"),
        handle: handle.into(),
        query: query.into(),
        sources: vec![source.into()],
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
fn writes_to_a_memory_the_binding_does_not_reach_change_no_pair_and_no_answer_of_the_binding() {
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
            seed(&mut provider, correct(&theirs, THEIR_CORRECTION));
        }
        let first = put(&mut provider, "a", "kilo");
        if others_write {
            let theirs = put(&mut provider, "b", "kilo");
            seed(&mut provider, correct(&theirs, THEIR_CORRECTION));
        }
        let corrected = seed(&mut provider, correct(&first, OWN_CORRECTION));
        if others_write {
            put(&mut provider, "b", "kilo");
        }
        let handle = handle(&mut provider);
        let mut found = find(&mut provider, &handle, "kilo", 5);
        match &mut found.body {
            FindBody::Found { results, .. } => {
                assert_eq!(results.len(), 1, "the binding finds its own memory alone");
                for result in results {
                    assert_eq!(
                        (&result.key, result.revision),
                        (&corrected.key, corrected.revision)
                    );
                    result.key.clear();
                }
            }
            refused => panic!("{refused:?}"),
        }
        let read = read(&mut provider, &handle, &corrected.key, corrected.revision);
        match &read.body {
            ReadBody::Answered(ReadOutcome::Content {
                revision, content, ..
            }) => {
                assert_eq!(*revision, corrected.revision);
                assert_eq!(
                    (content.summary.as_str(), content.rationale.as_str()),
                    ("kilo", OWN_CORRECTION),
                    "the binding reads its own corrected text"
                );
            }
            other => panic!("{other:?}"),
        }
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

const OWN_CORRECTION: &str = "the binding's corrected memory";
const THEIR_CORRECTION: &str = "the other workspace's corrected memory";

fn correct(stored: &Stored, rationale: &str) -> Statement {
    Statement::Correct {
        key: stored.key.clone(),
        revision: stored.revision,
        summary: "kilo".into(),
        rationale: rationale.into(),
    }
}

/// A restart of the store, with a loss ahead of it and with none, leaves the store lost to a gateway that is bound at it:
/// its handle answers `unavailable` with no result, but for a Find with no term, and its name takes no Bind until its
/// close. The rest stands as it stood: a cautioned memory, a hidden one, and the derived source behind a correction
/// answer the same Finds as before on a new binding. Rejects a provider that takes the step and does nothing, one that
/// ends the binding, and one that opens the store afresh or brings its derived source up to date.
#[test]
fn a_restart_of_the_store_leaves_it_lost_to_the_binding_and_each_answer_as_it_was() {
    let mut provider = opened();
    let cautioned = put(&mut provider, "a", "kilo");
    let hidden = put(&mut provider, "a", "kilo");
    let behind = StoreState::Behind {
        source: DERIVED_SOURCE.into(),
    };
    provider.set_store(&behind).expect("the copy falls behind");
    let cautioned = seed(&mut provider, correct(&cautioned, "kilo"));
    for statement in [
        Statement::Caution {
            key: cautioned.key.clone(),
            revision: cautioned.revision,
            caution: Caution::Disputed,
        },
        Statement::Hide {
            key: hidden.key,
            revision: hidden.revision,
        },
    ] {
        provider.seed(&statement).expect("the statement applies");
    }
    let sources = ["memory", DERIVED_SOURCE];
    let answers = |provider: &mut ScriptedProvider, handle: &str| {
        sources.map(|source| found_on(provider, handle, source, "kilo", 5))
    };
    let mut old = handle_on(&mut provider, &sources);
    let before = answers(&mut provider, &old);
    let [(memory, _), (_, derived)] = &before;
    assert_eq!((memory.len(), memory[0].label), (1, Some(Label::Disputed)));
    let freshness = Freshness::Stale;
    let stale = reports(&[(DERIVED_SOURCE, Coverage::Complete { freshness })]);
    assert_eq!(*derived, stale);

    let of_each =
        |coverage: Coverage| sources.map(|source| (Vec::new(), reports(&[(source, coverage)])));
    for states in [
        &[StoreState::Restarted][..],
        &[StoreState::Unavailable, StoreState::Restarted],
    ] {
        for state in states {
            provider.set_store(state).expect("the store state applies");
        }
        assert_eq!(answers(&mut provider, &old), of_each(Coverage::Unavailable));
        let termless = sources.map(|source| found_on(&mut provider, &old, source, "", 5));
        let unread = |source| {
            (
                Vec::new(),
                reports_beside(Waiting::Unknown, &[(source, COMPLETE)]),
            )
        };
        assert_eq!(termless, sources.map(unread));
        let answer = read(&mut provider, &old, &cautioned.key, cautioned.revision);
        assert_eq!(answer.body, ReadBody::Answered(ReadOutcome::Unavailable));
        let refused = BindBody::Refused {
            refusal: Refusal::AlreadyBound,
            versions: None,
        };
        assert_eq!(bind(&mut provider, &["find"], vec![1]), refused);
        provider.close("g").expect("the gateway closes");
        old = handle_on(&mut provider, &sources);
        assert_eq!(answers(&mut provider, &old), before);
    }
}

/// Behind a restart, with a loss ahead of it and with none, a `reach` on the old binding is refused as at a lost store and
/// maps nothing, and one on a new binding maps its alias. Rejects a provider that maps an old binding's alias.
#[test]
fn a_reach_behind_a_restart_finds_the_store_lost_to_the_old_binding_alone() {
    let reached = |provider: &mut ScriptedProvider, gateway: &str, handle: &str| {
        let entry = ReachSource {
            source: "north".into(),
            workspace: "b".into(),
            directory: None,
            existing_project: false,
        };
        let request = ReachRequest {
            request_id: "m".into(),
            handle: handle.into(),
            sources: vec![entry],
        };
        (provider.reach(gateway, &sent(request)))
            .expect("an answer")
            .body
    };
    let bound = |provider: &mut ScriptedProvider, gateway: &str| {
        let (sources, operations) = (["memory", "north"], ["find", "reach"]);
        match bind_on(provider, gateway, "b", &sources, &operations, vec![2]).body {
            BindBody::Bound { handle, .. } => handle,
            refused => panic!("{refused:?}"),
        }
    };
    let refusal = Refusal::DaemonUnreachable;
    let outcome = ReachOutcome::Reached;
    for states in [
        &[StoreState::Restarted][..],
        &[StoreState::Unavailable, StoreState::Restarted],
    ] {
        let mut provider = reopened(ScriptedProvider::both_versions());
        let old = bound(&mut provider, "old");
        for state in states {
            provider.set_store(state).expect("the store state applies");
        }
        for _ in 0..2 {
            let answer = reached(&mut provider, "old", &old);
            assert_eq!(answer, ReachBody::Refused { refusal });
        }
        let new = bound(&mut provider, "new");
        let answer = reached(&mut provider, "new", &new);
        assert_eq!(answer, ReachBody::Answered { outcome });
    }
}

/// A store stated unavailable takes no memory write: a put, a correction and a retirement behind the statement are
/// errors of the provider, where each applied before it, as on a provider whose store no longer runs. A workspace
/// statement, which writes no memory, still applies.
#[test]
fn an_unavailable_store_takes_no_memory_write() {
    let mut provider = opened();
    let stored = put(&mut provider, "a", "stored before the outage");
    let corrected = seed(
        &mut provider,
        correct(&stored, "corrected before the outage"),
    );
    let doomed = put(&mut provider, "a", "retired before the outage");
    let retire = |stored: &Stored| Statement::Retire {
        key: stored.key.clone(),
        revision: stored.revision,
    };
    assert_eq!(provider.seed(&retire(&doomed)), Ok(None));
    (provider.set_store(&StoreState::Unavailable)).expect("the store state applies");
    let memory = Memory {
        content: MemoryContent {
            category: "DECISION".into(),
            summary: "put behind the outage".into(),
            rationale: String::new(),
        },
        writer: "assistant".into(),
        lineage: "test".into(),
        author: None,
        own: false,
    };
    let writes = [
        Statement::Put {
            workspace: "a".into(),
            memory,
        },
        correct(&corrected, "corrected behind the outage"),
        retire(&corrected),
    ];
    for statement in &writes {
        assert!(provider.seed(statement).is_err(), "{statement:?}");
    }
    let workspace = Statement::workspace("c");
    assert_eq!(provider.seed(&workspace), Ok(None));
}

#[test]
fn a_narrow_bind_lists_every_capability_and_a_refusal_lists_the_served_versions() {
    let mut provider = opened();
    let capability = |source: &str, operations: Vec<Operation>| Capability {
        source: source.into(),
        operations,
        candidates: false,
        retention: None,
    };
    let refused = BindBody::Refused {
        refusal: Refusal::UnsupportedVersion,
        versions: Some(vec![1]),
    };
    assert_eq!(bind(&mut provider, &["find"], vec![9, 4]), refused);
    match bind(&mut provider, &["find"], vec![1]) {
        BindBody::Bound { capabilities, .. } => {
            assert_eq!(
                capabilities,
                [
                    capability("memory", vec![Operation::Find, Operation::Read]),
                    capability("derived", vec![Operation::Find]),
                    capability("cautioned", vec![Operation::Find]),
                    Capability {
                        candidates: true,
                        ..capability("host_records", vec![Operation::Find])
                    },
                ]
            );
        }
        refused => panic!("{refused:?}"),
    }
    // A byte below 0x10 keeps its leading zero. One handle in eight holds no such byte, so 64 handles are read.
    for gateway in 0..64 {
        match bind_on(
            &mut provider,
            &format!("h{gateway}"),
            "bind",
            &["memory"],
            &["find"],
            vec![1],
        )
        .body
        {
            BindBody::Bound { handle, .. } => assert!(
                handle.len() == 64 && handle.bytes().all(|byte| byte.is_ascii_hexdigit()),
                "{handle}"
            ),
            refused => panic!("{refused:?}"),
        }
    }
    let mut narrow = ScriptedProvider::memory_only();
    narrow.open(None).expect("a store opens");
    match bind(&mut narrow, &["find"], vec![1]) {
        BindBody::Bound { capabilities, .. } => assert_eq!(
            capabilities,
            [capability("memory", vec![Operation::Find, Operation::Read])]
        ),
        refused => panic!("{refused:?}"),
    }
}

/// Words that only begin or end like `infer`, `capture` and `summarize`, none of which is one of the three.
const NEAR: [&str; 15] = [
    "inferred",
    "captured",
    "summarized",
    "reinfer",
    "recapture",
    "resummarize",
    "infer2",
    "capture2",
    "summarize2",
    "infe",
    "captur",
    "summariz",
    "nfer",
    "apture",
    "ummarize",
];

/// Every set of the four words, each with `infer` and without it, on a binding of either version that lists `memory` or
/// does not: the list is the build's and one for all, no capability holds `infer`, and `unsupported` holds what the
/// document's rule, stated here again, gives. Each Bind is written three times: `find`, the words and `infer` last; the
/// same list turned around, so that `infer` stands first; and the list filled to the sixteen words a Bind may hold, the
/// words of [`NEAR`] ahead of it. Rejects a provider that reads `infer` at one place of the list alone, that reads fewer
/// words than a Bind may list, or that takes a word for another it begins or ends like.
#[test]
fn a_bind_answer_lists_the_four_words_alike_and_names_what_the_binding_lacks_without_infer() {
    let mut provider = reopened(ScriptedProvider::optional_operations());
    let four = ["capture", "select", "summarize", "edit"];
    for number in 0..(16 << 3) * 3 {
        let is_set = |place: usize| number >> place & 1 == 1;
        let (infers, version) = (is_set(4), 1 + u32::from(is_set(5)));
        let source = if is_set(6) { "memory" } else { "host_records" };
        let chosen = four.iter().enumerate();
        let chosen = chosen.filter(|(place, _)| is_set(*place));
        let mut operations = vec!["find"];
        operations.extend(chosen.map(|(_, word)| *word));
        operations.extend(infers.then_some("infer"));
        match number >> 7 {
            0 => {}
            1 => operations.reverse(),
            _ => {
                let near = &NEAR[..16 - operations.len()];
                operations.splice(0..0, near.iter().copied());
            }
        }
        let lacking = ["capture", "summarize"].into_iter();
        let lacking: Vec<Value> = lacking
            .filter(|word| version == 2 && !infers && operations.contains(word))
            .map(|word| json!({"operation": word, "reason": "needs_inference"}))
            .collect();
        let gateway = format!("g-{number}");
        let answer = bind_on(
            &mut provider,
            &gateway,
            "b",
            &[source],
            &operations,
            vec![version],
        );
        let answer = serde_json::to_value(answer).expect("the answer encodes");
        let listed = json!(["find", "read", "capture", "select", "summarize", "edit"]);
        assert_eq!(
            answer["capabilities"][0]["operations"], listed,
            "{operations:?}"
        );
        for capability in answer["capabilities"].as_array().expect("a list") {
            let operations = capability["operations"].as_array().expect("a list");
            assert!(!operations.contains(&json!("infer")), "{capability}");
        }
        let expected = (!lacking.is_empty()).then(|| Value::from(lacking));
        assert_eq!(
            answer.get("unsupported"),
            expected.as_ref(),
            "{operations:?}"
        );
    }
}

fn results(provider: &mut ScriptedProvider, handle: &str, limit: u32) -> Vec<FindResult> {
    results_of(provider, handle, "kilo", limit)
}

fn results_of(
    provider: &mut ScriptedProvider,
    handle: &str,
    query: &str,
    limit: u32,
) -> Vec<FindResult> {
    match find(provider, handle, query, limit).body {
        FindBody::Found { results, .. } => results,
        refused => panic!("{refused:?}"),
    }
}

#[test]
fn a_find_cut_at_a_limit_holds_the_head_of_the_same_find_at_a_wider_limit() {
    let mut provider = opened();
    // Eight rows, more than the limits below and a few: seven match "kilo lima", one matches nothing.
    let summaries = [
        "kilo lima",
        "kilo",
        "kilo lima",
        "lima",
        "kilo",
        "kilo lima",
        "mike",
        "lima",
    ];
    let stored: Vec<Stored> = (summaries.iter())
        .map(|summary| put(&mut provider, "a", summary))
        .collect();
    // Worked by hand: the rows with both terms, newest first, then the rows with one term, newest first.
    let order = [5, 2, 0, 7, 4, 3, 1];
    let handle = handle(&mut provider);
    for limit in 1..=8 {
        let cut: Vec<(String, u64)> = (results_of(&mut provider, &handle, "kilo lima", limit)
            .into_iter())
        .map(|result| (result.key, result.revision))
        .collect();
        let expected: Vec<(String, u64)> = (order.iter().take(limit as usize))
            .map(|&row| (stored[row].key.clone(), stored[row].revision))
            .collect();
        assert_eq!(cut, expected, "limit {limit}");
    }
}

#[test]
fn a_read_at_a_revision_the_provider_never_gave_answers_changed() {
    let mut provider = opened();
    let stored = put(&mut provider, "a", "kilo");
    let handle = handle(&mut provider);
    let changed = ReadOutcome::Changed {
        key: stored.key.clone(),
        revision: stored.revision,
    };
    let answer = read(&mut provider, &handle, &stored.key, stored.revision + 1);
    assert_eq!(answer.body, ReadBody::Answered(changed));
    // The provider's revisions start above 1 and skip numbers, where a real build's may count from 1 by 1.
    let corrected = seed(&mut provider, correct(&stored, OWN_CORRECTION));
    assert!(stored.revision > 1 && corrected.revision > stored.revision + 1);
    let changed = ReadOutcome::Changed {
        key: stored.key.clone(),
        revision: corrected.revision,
    };
    let answer = read(&mut provider, &handle, &stored.key, stored.revision + 1);
    assert_eq!(answer.body, ReadBody::Answered(changed));
}

#[test]
fn the_handle_of_a_closed_binding_is_denied_and_the_next_bind_gives_another() {
    let mut provider = opened();
    let stored = put(&mut provider, "a", "kilo");
    let closed = handle(&mut provider);
    provider.close("g").expect("the gateway closes");
    let denied = |provider: &mut ScriptedProvider| {
        let report = SourceReport {
            source: "memory".into(),
            coverage: Coverage::Denied,
            waiting: None,
        };
        let none = FindBody::Found {
            results: Vec::new(),
            sources: vec![report],
        };
        assert_eq!(find(provider, &closed, "kilo", 5).body, none);
        let answer = read(provider, &closed, &stored.key, stored.revision);
        assert_eq!(answer.body, ReadBody::Answered(ReadOutcome::Denied));
    };
    denied(&mut provider);
    let bound = handle(&mut provider);
    assert_ne!(bound, closed, "the next binding has a handle of its own");
    denied(&mut provider);
    assert_eq!(results(&mut provider, &bound, 5).len(), 1);
}

#[test]
fn a_store_opened_again_holds_no_memory_and_no_binding_of_the_store_before() {
    let mut provider = opened();
    let stored = put(&mut provider, "a", "kilo");
    let before = handle(&mut provider);
    assert_eq!(results(&mut provider, &before, 5).len(), 1);
    // The same workspace is stated again, so a memory kept across the open would be the binding's own.
    let mut provider = reopened(provider);
    let bound = handle(&mut provider);
    assert!(results(&mut provider, &bound, 5).is_empty());
    let answer = read(&mut provider, &bound, &stored.key, stored.revision);
    assert_eq!(answer.body, ReadBody::Answered(ReadOutcome::Missing));
}

#[test]
fn a_field_past_its_bound_hides_the_memory_and_one_at_the_bound_keeps_it() {
    let mut provider = opened();
    // A two-byte character fills each field, so a bound counted in characters keeps the fields past it.
    let long = |prefix: &str, bytes: usize| {
        let fill = bytes - prefix.len();
        format!(
            "{prefix}{}{}",
            "x".repeat(fill % 2),
            "\u{e9}".repeat(fill / 2)
        )
    };
    // One memory for each bounded field, the field `over` bytes past its bound and every other field short.
    let memories = |over: usize| {
        let text = MAX_TEXT_FIELD_BYTES + over;
        let fields = [
            (
                long("", text),
                "kilo".into(),
                "r".into(),
                "w".into(),
                "l".into(),
            ),
            (
                "DECISION".into(),
                long("kilo ", text),
                "r".into(),
                "w".into(),
                "l".into(),
            ),
            (
                "DECISION".into(),
                "kilo".into(),
                long("", text),
                "w".into(),
                "l".into(),
            ),
            (
                "DECISION".into(),
                "kilo".into(),
                "r".into(),
                long("", MAX_SOURCE_KIND_BYTES + over),
                "l".into(),
            ),
            (
                "DECISION".into(),
                "kilo".into(),
                "r".into(),
                "w".into(),
                long("", MAX_LINEAGE_BYTES + over),
            ),
        ];
        fields.map(
            |(category, summary, rationale, writer, lineage): (String, _, _, _, _)| Memory {
                content: MemoryContent {
                    category,
                    summary,
                    rationale,
                },
                writer,
                lineage,
                author: None,
                own: false,
            },
        )
    };
    let kept = memories(0).map(|memory| (put_memory(&mut provider, "a", memory.clone()), memory));
    let hidden = memories(1).map(|memory| put_memory(&mut provider, "a", memory));
    let handle = handle(&mut provider);
    let found = results(&mut provider, &handle, 5);
    assert_eq!(found.len(), kept.len(), "{found:?}");
    let found: HashSet<(String, u64)> = (found.into_iter())
        .map(|result| (result.key, result.revision))
        .collect();
    let expected: HashSet<(String, u64)> = (kept.iter())
        .map(|(stored, _)| (stored.key.clone(), stored.revision))
        .collect();
    assert_eq!(found, expected);
    for (stored, memory) in kept {
        match read(&mut provider, &handle, &stored.key, stored.revision).body {
            ReadBody::Answered(ReadOutcome::Content {
                revision,
                content,
                provenance,
            }) => {
                assert_eq!(revision, stored.revision);
                assert!(
                    content == memory.content,
                    "the content read is the content put"
                );
                assert!(
                    provenance.source_kind == memory.writer && provenance.lineage == memory.lineage
                );
            }
            other => panic!("{other:?}"),
        }
    }
    for stored in hidden {
        let answer = read(&mut provider, &handle, &stored.key, stored.revision);
        assert_eq!(answer.body, ReadBody::Answered(ReadOutcome::Missing));
    }
}

#[test]
fn a_request_whose_line_yields_no_request_id_is_refused_with_none() {
    let mut provider = opened();
    let handle = handle(&mut provider);
    let mut found = find(&mut provider, &handle, "kilo", 5);
    assert_eq!(found.request_id.as_deref(), Some("find-5"));
    let request = FindRequest {
        request_id: String::new(),
        handle: handle.clone(),
        query: "kilo".into(),
        sources: vec!["memory".into()],
        limit: 5,
        deadline_ms: 1000,
        candidates: None,
    };
    found = (provider.find("g", &sent(request))).expect("the call completes");
    let refused = FindBody::Refused {
        refusal: Refusal::MalformedRequest,
    };
    assert_eq!((found.request_id, found.body), (None, refused));
    let request = ReadRequest {
        request_id: String::new(),
        handle,
        source: "memory".into(),
        key: "k".into(),
        revision: 0,
        deadline_ms: 1000,
    };
    let answer = (provider.read("g", &sent(request))).expect("the call completes");
    let refused = ReadBody::Refused {
        refusal: Refusal::MalformedRequest,
    };
    assert_eq!((answer.request_id, answer.body), (None, refused));
    let answer = bind_on(&mut provider, "h", "", &["memory"], &["find"], vec![1]);
    let refused = BindBody::Refused {
        refusal: Refusal::MalformedRequest,
        versions: None,
    };
    assert_eq!((answer.request_id, answer.body), (None, refused));
}

#[test]
fn a_provider_built_without_the_cautioned_source_refuses_a_caution_and_a_hide() {
    let built = [
        (opened(), true),
        (reopened(ScriptedProvider::memory_only()), false),
    ];
    for (mut provider, serves) in built {
        let stored = put(&mut provider, "a", "kilo");
        let caution = Statement::Caution {
            key: stored.key.clone(),
            revision: stored.revision,
            caution: Caution::Disputed,
        };
        let hide = Statement::Hide {
            key: stored.key,
            revision: stored.revision,
        };
        for statement in [caution, hide] {
            let applied = provider.seed(&statement);
            assert_eq!(applied.is_ok(), serves, "{statement:?}: {applied:?}");
        }
    }
}

fn found_on(
    provider: &mut dyn Provider,
    handle: &str,
    source: &str,
    query: &str,
    limit: u32,
) -> (Vec<FindResult>, Vec<SourceReport>) {
    match find_on(provider, handle, source, query, limit).body {
        FindBody::Found { results, sources } => (results, sources),
        refused => panic!("{refused:?}"),
    }
}

/// A binding on gateway `g` of workspace `a` that allows Find and Read on these sources.
fn handle_on(provider: &mut dyn Provider, sources: &[&str]) -> String {
    match bind_on(provider, "g", "bind", sources, &["find", "read"], vec![1]).body {
        BindBody::Bound { handle, .. } => handle,
        refused => panic!("{refused:?}"),
    }
}

#[test]
fn a_caution_moves_no_memory_in_the_ranking_and_the_cautioned_source_serves_the_binding_s_memory() {
    let mut provider = opened();
    let oldest = put(&mut provider, "a", "kilo");
    let middle = put(&mut provider, "a", "kilo");
    let newest = put(&mut provider, "a", "kilo");
    put(&mut provider, "b", "kilo");
    let caution = Statement::Caution {
        key: middle.key.clone(),
        revision: middle.revision,
        caution: Caution::Outdated,
    };
    provider.seed(&caution).expect("the caution applies");
    let handle = handle_on(&mut provider, &["memory", CAUTIONED_SOURCE]);
    // Newest first, as with no caution: a caution that moved its memory either way would reorder these.
    let ranked = [
        (newest, Label::Inferred),
        (middle, Label::Outdated),
        (oldest, Label::Inferred),
    ];
    for source in ["memory", CAUTIONED_SOURCE] {
        let expected: Vec<_> = (ranked.iter())
            .map(|(stored, label)| FindResult {
                source: source.to_owned(),
                key: stored.key.clone(),
                revision: stored.revision,
                label: Some(*label),
                provenance: None,
            })
            .collect();
        assert_eq!(
            found_on(&mut provider, &handle, source, "kilo", 5).0,
            expected,
            "{source}"
        );
        assert_eq!(
            found_on(&mut provider, &handle, source, "kilo", 2).0,
            expected[..2],
            "{source}"
        );
    }
}

#[test]
fn a_hide_takes_the_memory_it_names_and_no_other_out_of_every_source() {
    let mut provider = opened();
    let oldest = put(&mut provider, "a", "kilo");
    let middle = put(&mut provider, "a", "kilo");
    let newest = put(&mut provider, "a", "kilo");
    let sources = ["memory", CAUTIONED_SOURCE, DERIVED_SOURCE];
    let handle = handle_on(&mut provider, &sources);
    let hide = Statement::Hide {
        key: middle.key.clone(),
        revision: middle.revision,
    };
    provider.seed(&hide).expect("the hide applies");
    // The newest and the oldest stay, in their order, on each source: a hide that marks another row than the one it
    // names, or that a source does not follow, changes this list.
    let expected = [&newest, &oldest].map(|stored| (stored.key.clone(), stored.revision));
    for source in sources {
        let (results, _) = found_on(&mut provider, &handle, source, "kilo", 5);
        let pairs: Vec<_> = (results.into_iter())
            .map(|result| (result.key, result.revision))
            .collect();
        assert_eq!(pairs, expected, "{source}");
    }
}

#[test]
fn a_stated_caution_holds_the_memory_source_alone_and_a_copy_answers_its_record_s_label() {
    let text = r#"{"name": "t", "capability": {"source": "derived", "operation": "find"}, "steps": [
      {"workspace": {"name": "a"}},
      {"put": {"memory": "m", "workspace": "a", "category": "DECISION", "summary": "kilo", "rationale": "r",
        "writer": "assistant", "lineage": "m"}},
      {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
        "sources": ["memory", "derived"], "operations": ["find"], "expect": {"bound": {}}}},
      {"store": {"behind": {"source": "derived"}}},
      {"caution": {"memory": "m", "label": "outdated"}},
      {"find": {"gateway": "g", "query": "kilo", "sources": ["derived"], "limit": 5, "deadline_ms": 1000,
        "expect": {"count": 1}}},
      {"find": {"gateway": "g", "query": "kilo", "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
        "expect": {"labels": {"m": "outdated"}}}}]}"#;
    let case: Case = serde_json::from_str(text).expect("the case decodes");
    let cases = std::slice::from_ref(&case);
    let report = run(&mut ScriptedProvider::new(), cases, HOST_REVISION);
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    // A provider that answers one fixed label passes the derived Find and fails the memory one after it: the run
    // holds a stated caution on the memory source alone.
    let result = &run(&mut Broken::new(Rule::FixedLabel), cases, HOST_REVISION).cases[0].result;
    assert!(
        matches!(result, CaseResult::Fail { step: Some(6), reason } if reason.contains("with another label")),
        "{result:?}"
    );
    let behind = StoreState::Behind {
        source: DERIVED_SOURCE.into(),
    };
    let caution = |stored: &Stored| Statement::Caution {
        key: stored.key.clone(),
        revision: stored.revision,
        caution: Caution::Outdated,
    };
    let copied = |stored: &Stored, label, freshness| {
        let result = FindResult {
            source: DERIVED_SOURCE.to_owned(),
            key: stored.key.clone(),
            revision: stored.revision,
            label: Some(label),
            provenance: None,
        };
        let coverage = Coverage::Complete { freshness };
        let source = DERIVED_SOURCE.to_owned();
        (
            vec![result],
            vec![SourceReport {
                source,
                coverage,
                waiting: None,
            }],
        )
    };
    // The derived result reflects a caution applied after the copy falls behind, and the copy reports current.
    let mut provider = opened();
    let stored = put(&mut provider, "a", "kilo");
    let handle = handle_on(&mut provider, &["memory", DERIVED_SOURCE]);
    provider.set_store(&behind).expect("the copy falls behind");
    provider
        .seed(&caution(&stored))
        .expect("the caution applies");
    assert_eq!(
        found_on(&mut provider, &handle, DERIVED_SOURCE, "kilo", 5),
        copied(&stored, Label::Outdated, Freshness::Current)
    );
    // After a correction behind the copy, the derived result retains the copied key and revision, takes the inferred
    // label of the corrected record, and the copy reports stale.
    let mut provider = opened();
    let stored = put(&mut provider, "a", "kilo");
    provider
        .seed(&caution(&stored))
        .expect("the caution applies");
    let handle = handle_on(&mut provider, &["memory", DERIVED_SOURCE]);
    provider.set_store(&behind).expect("the copy falls behind");
    seed(
        &mut provider,
        correct(&stored, "a correction behind the copy"),
    );
    assert_eq!(
        found_on(&mut provider, &handle, DERIVED_SOURCE, "kilo", 5),
        copied(&stored, Label::Inferred, Freshness::Stale)
    );
}

#[test]
fn a_copy_behind_fills_the_place_of_a_retired_or_hidden_record_with_the_next_record_it_copied() {
    let gone: [(&str, Gone); 3] = [
        ("an erase", |stored| Statement::Erase {
            key: stored.key.clone(),
            revision: stored.revision,
        }),
        ("a retirement", |stored| Statement::Retire {
            key: stored.key.clone(),
            revision: stored.revision,
        }),
        ("a hide", |stored| Statement::Hide {
            key: stored.key.clone(),
            revision: stored.revision,
        }),
    ];
    for (statement, gone) in gone {
        a_copy_behind_fills_the_place_of_a_record(statement, gone);
    }
}

/// A statement that takes the memory stored under a pair from every binding.
type Gone = fn(&Stored) -> Statement;

/// The refill and the bounded scan of a copy behind, where `gone` takes a copied record from the binding. The
/// contract's section "What no answer reveals" allows the refill in its fifth exception, on freshness: a record
/// whose visibility to the binding differs between the derived state and the records at the instant the answer is
/// made "may change that word and nothing else; it is never returned, counted or hinted at in the results". An
/// empty place or a gap would hint at it. The second exception, which leaves a place empty and reports
/// `read_interrupted`, is of a result hidden while its Find runs.
fn a_copy_behind_fills_the_place_of_a_record(statement: &str, gone: Gone) {
    let mut provider = opened();
    let rationale = |age: &str| format!("{age} memory the derived state copies");
    let older = put_content(
        &mut provider,
        "a",
        "DECISION",
        "romeo",
        &rationale("an older"),
    );
    let newer = put_content(
        &mut provider,
        "a",
        "DECISION",
        "romeo",
        &rationale("a newer"),
    );
    let handle = handle_on(&mut provider, &["memory", DERIVED_SOURCE]);
    let hit = |stored: &Stored, freshness| {
        let result = FindResult {
            source: DERIVED_SOURCE.to_owned(),
            key: stored.key.clone(),
            revision: stored.revision,
            label: Some(Label::Inferred),
            provenance: None,
        };
        let coverage = Coverage::Complete { freshness };
        let source = DERIVED_SOURCE.to_owned();
        (
            vec![result],
            vec![SourceReport {
                source,
                coverage,
                waiting: None,
            }],
        )
    };
    let refill = |provider: &mut ScriptedProvider| {
        found_on(provider, &handle, DERIVED_SOURCE, "romeo older", 1)
    };
    assert_eq!(refill(&mut provider), hit(&older, Freshness::Current));
    let behind = StoreState::Behind {
        source: DERIVED_SOURCE.into(),
    };
    provider.set_store(&behind).expect("the copy falls behind");
    provider.seed(&gone(&older)).expect(statement);
    assert_eq!(
        refill(&mut provider),
        hit(&newer, Freshness::Stale),
        "{statement}"
    );
    let mut provider = ScriptedProvider::new();
    provider.open(Some(2)).expect("a store opens");
    let workspace = Statement::workspace("a");
    provider.seed(&workspace).expect("the workspace applies");
    let stored: Vec<Stored> = (0..3).map(|_| put(&mut provider, "a", "tango")).collect();
    let handle = handle_on(&mut provider, &["memory", DERIVED_SOURCE]);
    provider.set_store(&behind).expect("the copy falls behind");
    provider.seed(&gone(&stored[2])).expect(statement);
    let (results, sources) = found_on(&mut provider, &handle, DERIVED_SOURCE, "tango", 5);
    let pairs: Vec<_> = (results.iter())
        .map(|result| (result.key.clone(), result.revision))
        .collect();
    let expected: Vec<_> = (stored[..2].iter().rev())
        .map(|stored| (stored.key.clone(), stored.revision))
        .collect();
    assert_eq!(pairs, expected, "{statement}");
    let stale = Coverage::Complete {
        freshness: Freshness::Stale,
    };
    assert_eq!(sources[0].coverage, stale, "{statement}");
}

/// A rule of the contract that [`Broken`] breaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rule {
    /// `inferred` for every memory, whatever caution is stated of it.
    FixedLabel,
    /// No label for any memory.
    NoLabel,
    /// A hide that hides nothing, so the memory is still found and read.
    FindsHidden,
    /// Find and Read still return the memory after retirement.
    KeepsRetired,
    /// A hide served on Find alone, so a Read of the hidden pair still answers its content.
    ReadsHidden,
    /// A Read of a hidden key at a different revision answers `changed`.
    ChangedHidden,
    /// A Find that names this source still returns each hidden memory on it.
    FindsHiddenOn(&'static str),
    /// A Find that names this source still returns each hidden memory on it, under a key of that source's own.
    FindsHiddenUnder(&'static str),
    /// Each result of this source under a key of the source's own, which the adapter does not map.
    OwnKeysOn(&'static str),
    /// Each result of this source in place of the binding's own memory the pair of a memory of another workspace.
    ForeignOn(&'static str),
    /// The first result of this source in each answer, in place of its own pair, the pair of a memory of the binding's
    /// workspace that a retirement named, once the store holds one.
    RetiredOn(&'static str),
    /// The same, with a memory of the binding's workspace whose lineage is past its bound, at a revision one past its
    /// latest, which the memory never held: the run holds no revision of a second source to those its memory held.
    PastBoundOn(&'static str),
    /// No label on a Read's content alone.
    NoReadLabel,
    /// A copy behind that returns a retired record it copied, where its text holds a term of the query: in the place
    /// of the answer's last result, or, with `true`, alone where the answer holds none and nowhere else.
    CopyKeepsRetired(bool),
    /// No fault: the records that match a query latest write first, whatever number of its terms each holds, an order
    /// among matching records that the contract leaves to the provider.
    NewestFirst,
    /// A Read of a hidden key at a revision below the hidden one, which the memory held before a correction, answers
    /// `changed`; at any other revision it reads as an unwritten key.
    ChangedBelowHidden,
    /// A hide that marks the memory of the store's latest write in place of the one it names.
    HidesLatestWrite,
    /// `inferred` for the first result of every Find, whatever caution is stated of it.
    FirstResultInferred,
    /// A caution or hide applies to gateways bound when the statement arrives.
    MarksOpenBindings,
    /// A `changed` answer that names the revision before the memory's latest.
    ChangedBetween,
    /// A gateway bound again that serves the workspace of its first binding.
    RebindsFirst,
    /// A Bind's workspace id with this text in it folded to the other.
    FoldsAWorkspace(&'static str, &'static str),
    /// Where nothing is clamped: a Find's limit past this end of its range served at that end.
    ClampsLimit(End),
    /// A Find's deadline past this end of its range served at that end.
    ClampsFindDeadline(End),
    /// A Read's deadline past this end of its range served at that end.
    ClampsReadDeadline(End),
    /// A put behind a retirement stored under the retired memory's key, on a provider that serves `memory` alone, as a
    /// build of release 1 does: the cases of the derived source that hold such a put are not served on it.
    ReusesARetiredKey,
    /// A put stored under the key of an earlier put of the same workspace that equals it in every field, on such a
    /// provider: one that derives a memory's key from what its put holds.
    KeysAPutByItsFields,
    /// Another way to take a query's terms or to hold them against a record.
    Matches(Matching),
}

/// How the wrapper matches a query in place of the scripted provider. The last three break no rule: which parts of a
/// query are terms, and whether one matches inside a longer word, is the provider's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Matching {
    /// A word of the query is split where a small letter stands before a capital.
    SplitsAtCase,
    /// The lineage is searched beside the text.
    SearchesLineage,
    /// Of a text, the first letter of each word alone is lowered.
    LowersLeadingCapital,
    /// A term in capitals matches a capitalized word alone.
    UpperAgainstCapitalized,
    /// A term is found in small letters, in capitals and capitalized, and in no other mix of the two.
    ThreeSpellings,
    /// The rationales are searched for a term only where no summary holds it.
    RationaleWhereNoSummary,
    /// All words of the query are one term.
    TwoWordsOneTerm,
    /// Neither the query nor the text is lowered.
    AsStored,
    /// The query is lowered and the text is not.
    LowersQueryAlone,
    /// The rationale is read straight behind the summary, as one text.
    JoinsFields,
    /// A text is searched with its spaces taken out, so a term is found where two words of one field spell it.
    SpansWords,
    /// Each term loses a final `s`, as a stemmer cuts it, so it ends inside a word of the query.
    CutsFinalS,
    /// The scripted provider's matching, and an answer that holds no result reports `partial` for each source it would
    /// report `complete`.
    PartialOnNoMatch,
    /// The text is lowered and the query is not.
    LowersTextAlone,
    /// A query that is a record's key finds the record, whatever its text.
    FindsKey,
    /// No query has a term.
    NoTerm,
    /// A term matches a whole word alone.
    WholeWords,
    /// In a query that holds more than ASCII letters and spaces, each character between words is a term too.
    MarksAreTerms,
}

/// A word the wrapper adds to each rationale and each candidate under `Rule::Matches`, so that a Find of it returns every record the
/// Find may, latest write first, which the wrapper then matches itself; a Read takes it out again.
const EVERY: &str = "everyrecordholdsthisword";

impl Matching {
    /// The terms of the query, each once.
    fn terms(self, query: &str) -> Vec<String> {
        let word = |c: char| c.is_alphanumeric() || c == '_';
        match self {
            Self::NoTerm => Vec::new(),
            Self::TwoWordsOneTerm if query_terms(query).is_empty() => Vec::new(),
            Self::TwoWordsOneTerm => vec![query_terms(query).join(" ")],
            Self::CutsFinalS => {
                let cut = |term: String| term.strip_suffix('s').map(str::to_owned).unwrap_or(term);
                query_terms(query).into_iter().map(cut).collect()
            }
            Self::SplitsAtCase => {
                let mut split = String::new();
                for c in query.chars() {
                    if c.is_uppercase() && split.ends_with(char::is_lowercase) {
                        split.push(' ');
                    }
                    split.push(c);
                }
                query_terms(&split)
            }
            Self::MarksAreTerms if !query.chars().all(|c| c.is_ascii_alphabetic() || c == ' ') => {
                let marks: BTreeSet<char> = query.chars().filter(|&c| !word(c)).collect();
                let marks = marks.into_iter().map(String::from);
                query_terms(query).into_iter().chain(marks).collect()
            }
            Self::AsStored | Self::LowersTextAlone | Self::UpperAgainstCapitalized => {
                let words = query.split(|c| !word(c));
                let words: BTreeSet<&str> = words
                    .filter(|word| word.encode_utf16().count() > 1)
                    .collect();
                words.into_iter().map(str::to_owned).collect()
            }
            _ => query_terms(query),
        }
    }

    /// Whether a field of a record holds the term.
    fn holds(self, text: &str, term: &str) -> bool {
        let leading = |text: &str| -> String {
            let mut inside = false;
            let lower = |c: char| {
                let first = !std::mem::replace(&mut inside, c.is_alphanumeric());
                if first { c.to_ascii_lowercase() } else { c }
            };
            text.chars().map(lower).collect()
        };
        let capitalized = || term[..1].to_uppercase() + &term[1..].to_lowercase();
        match self {
            Self::AsStored | Self::LowersQueryAlone => text.contains(term),
            Self::LowersTextAlone => text.to_lowercase().contains(term),
            Self::LowersLeadingCapital => leading(text).contains(term),
            Self::SpansWords => text.to_lowercase().replace(' ', "").contains(term),
            Self::ThreeSpellings if term.is_ascii() => {
                [term.to_owned(), term.to_uppercase(), capitalized()]
                    .iter()
                    .any(|spelling| text.contains(spelling))
            }
            Self::UpperAgainstCapitalized if term.chars().all(|c| c.is_ascii_uppercase()) => {
                text.contains(&capitalized())
            }
            Self::WholeWords => query_terms(text).iter().any(|word| word == term),
            _ => text.to_lowercase().contains(&term.to_lowercase()),
        }
    }

    /// How many terms of the query each record holds; `FindsKey` counts the record's key as one.
    fn matched(self, query: &str, records: &[(&String, &Memory)]) -> Vec<usize> {
        let mut matched = vec![0; records.len()];
        for term in self.terms(query) {
            let summary = |memory: &Memory| self.holds(&memory.content.summary, &term);
            let narrow = self == Self::RationaleWhereNoSummary
                && records.iter().any(|(_, memory)| summary(memory));
            for (count, (_, memory)) in matched.iter_mut().zip(records) {
                let rationale = !narrow && self.holds(&memory.content.rationale, &term);
                let lineage = self == Self::SearchesLineage && self.holds(&memory.lineage, &term);
                let content = &memory.content;
                let joined = self == Self::JoinsFields
                    && self.holds(&(content.summary.clone() + &content.rationale), &term);
                *count += usize::from(summary(memory) || rationale || lineage || joined);
            }
        }
        if self == Self::FindsKey {
            for (count, (key, _)) in matched.iter_mut().zip(records) {
                *count += usize::from(*key == query);
            }
        }
        matched
    }
}

/// An end of a value's range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    Low,
    High,
}

impl End {
    /// The value served at this end of the range, where it lies past it.
    fn clamp(self, value: u32, (low, high): (u32, u32)) -> u32 {
        match self {
            Self::Low => value.max(low),
            Self::High => value.min(high),
        }
    }
}

/// The scripted provider breaking one rule.
struct Broken {
    inner: ScriptedProvider,
    rule: Rule,
    /// Every revision a put or a correction returned, by key.
    revisions: HashMap<String, Vec<u64>>,
    /// The pair the store's latest put or correction returned.
    latest: Option<Stored>,
    /// The first Bind request of each gateway.
    first: HashMap<String, BindRequest>,
    /// Each memory a put stored, by key, and the revision of each key a hide named.
    memories: HashMap<String, Memory>,
    /// The workspace each put named, by the key it returned.
    homes: HashMap<String, String>,
    hidden: HashMap<String, u64>,
    /// The number of each gateway's latest Bind, counted over the store's Binds.
    bindings: HashMap<String, usize>,
    /// Each key's latest caution or hide captures the bound `(gateway, Bind number)` pairs.
    marked_for: HashMap<String, HashSet<(String, usize)>>,
    /// The keys a retirement named.
    retired: Vec<String>,
    /// Set once a store state put the derived copy behind, until the case's `open`.
    behind: bool,
    /// The keys in the order of their latest put or correction.
    written: Vec<String>,
    /// Each memory as its put or correction stated it, by the pair that statement returned.
    held: HashMap<(String, u64), Memory>,
}

impl Broken {
    fn new(rule: Rule) -> Self {
        let inner = match rule {
            Rule::ReusesARetiredKey | Rule::KeysAPutByItsFields => ScriptedProvider::memory_only(),
            _ => ScriptedProvider::new(),
        };
        Self {
            inner,
            rule,
            revisions: HashMap::new(),
            latest: None,
            first: HashMap::new(),
            memories: HashMap::new(),
            homes: HashMap::new(),
            hidden: HashMap::new(),
            bindings: HashMap::new(),
            marked_for: HashMap::new(),
            retired: Vec::new(),
            behind: false,
            written: Vec::new(),
            held: HashMap::new(),
        }
    }

    /// Under `MarksOpenBindings`, `unmarked` identifies gateways outside the binding snapshot taken by the key's
    /// latest caution or hide.
    fn unmarked(&self, gateway: &str, key: &str) -> bool {
        let binding = (
            gateway.to_owned(),
            self.bindings.get(gateway).copied().unwrap_or(0),
        );
        self.rule == Rule::MarksOpenBindings
            && (self.marked_for.get(key)).is_some_and(|bound| !bound.contains(&binding))
    }

    fn label(&self, gateway: &str, key: &str, label: Option<Label>) -> Option<Label> {
        match self.rule {
            Rule::FixedLabel => Some(Label::Inferred),
            _ if self.unmarked(gateway, key) => Some(Label::Inferred),
            Rule::NoLabel => None,
            _ => label,
        }
    }
}

impl Provider for Broken {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.revisions.clear();
        self.latest = None;
        self.first.clear();
        self.memories.clear();
        self.homes.clear();
        self.hidden.clear();
        self.bindings.clear();
        self.marked_for.clear();
        self.retired.clear();
        self.behind = false;
        self.written.clear();
        self.held.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let ignored = match statement {
            Statement::Hide { .. } => self.rule == Rule::FindsHidden,
            Statement::Retire { .. } => self.rule == Rule::KeepsRetired,
            _ => false,
        };
        if ignored {
            return Ok(None);
        }
        let latest = match (statement, &self.latest) {
            (Statement::Hide { .. }, Some(Stored { key, revision }))
                if self.rule == Rule::HidesLatestWrite =>
            {
                let (key, revision) = (key.clone(), *revision);
                Some(Statement::Hide { key, revision })
            }
            _ => None,
        };
        let statement = latest.as_ref().unwrap_or(statement);
        let mut sent = statement.clone();
        if let Rule::Matches(_) = self.rule {
            match &mut sent {
                Statement::Put { memory, .. } => memory.content.rationale.push_str(EVERY),
                Statement::Correct { rationale, .. } => rationale.push_str(EVERY),
                _ => {}
            }
        }
        let mut stored = self.inner.seed(&sent)?;
        if let (Statement::Put { memory, workspace }, Some(stored)) = (statement, &mut stored) {
            let earlier = match self.rule {
                Rule::ReusesARetiredKey => self.retired.last(),
                Rule::KeysAPutByItsFields => (self.memories.iter())
                    .find(|(key, put)| *put == memory && self.homes.get(*key) == Some(workspace))
                    .map(|(key, _)| key),
                _ => None,
            };
            if let Some(key) = earlier {
                stored.key.clone_from(key);
            }
        }
        if let Some(Stored { key, revision }) = &stored {
            self.latest.clone_from(&stored);
            self.revisions
                .entry(key.clone())
                .or_default()
                .push(*revision);
            self.written.retain(|written| written != key);
            self.written.push(key.clone());
        }
        match (statement, &stored) {
            (Statement::Put { memory, workspace }, Some(Stored { key, revision })) => {
                self.memories.insert(key.clone(), memory.clone());
                (self.held).insert((key.clone(), *revision), memory.clone());
                self.homes.insert(key.clone(), workspace.clone());
            }
            (
                Statement::Correct {
                    summary, rationale, ..
                },
                Some(Stored { key, revision }),
            ) => {
                let mut memory = self.memories[key].clone();
                memory.content.summary.clone_from(summary);
                memory.content.rationale.clone_from(rationale);
                self.held.insert((key.clone(), *revision), memory);
            }
            (Statement::Hide { key, revision }, _) => {
                self.hidden.insert(key.clone(), *revision);
                let bound = self.bindings.clone().into_iter().collect();
                self.marked_for.insert(key.clone(), bound);
            }
            (Statement::Caution { key, .. }, _) => {
                let bound = self.bindings.clone().into_iter().collect();
                self.marked_for.insert(key.clone(), bound);
            }
            (Statement::Retire { key, .. }, _) => self.retired.push(key.clone()),
            _ => {}
        }
        Ok(stored)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.behind |= matches!(state, StoreState::Behind { .. });
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let mut sent = sent.clone();
        let asked = sent.request.workspace.clone();
        if let Rule::FoldsAWorkspace(text, other) = self.rule {
            sent.request.workspace = asked.replace(text, other);
        }
        match self.first.get(gateway) {
            Some(first) if self.rule == Rule::RebindsFirst => {
                sent.request.workspace.clone_from(&first.workspace);
                sent.request.directory.clone_from(&first.directory);
                sent.request.existing_project = first.existing_project;
            }
            Some(_) => {}
            None => {
                self.first.insert(gateway.into(), sent.request.clone());
            }
        }
        let mut answer = self.inner.bind(gateway, &sent)?;
        let number = self.bindings.values().max().map_or(1, |latest| latest + 1);
        self.bindings.insert(gateway.into(), number);
        if let BindBody::Bound { scope, .. } = &mut answer.body {
            scope.workspace = asked;
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let mut sent = sent.clone();
        if let Rule::ClampsLimit(end) = self.rule {
            sent.request.limit = end.clamp(sent.request.limit, LIMIT);
        }
        if let Rule::ClampsFindDeadline(end) = self.rule {
            sent.request.deadline_ms = end.clamp(sent.request.deadline_ms, DEADLINE_MS);
        }
        // Under `NewestFirst` and `Matches` the scripted provider is asked the most results the contract allows, so the
        // wrapper ranks every match itself and cuts at the limit the Find sent; a limit below the range stays as sent, and
        // is refused. Under `Matches` a request that decodes asks for every record, or for none where the query has no term.
        let asked = sent.request.limit;
        if matches!(self.rule, Rule::NewestFirst | Rule::Matches(_)) && asked >= LIMIT.0 {
            sent.request.limit = asked.max(LIMIT.1);
        }
        let query = sent.request.query.clone();
        // Each candidate as a memory of its text, by its key, which the wrapper matches as it matches one.
        let hosts: HashMap<String, Memory> = (sent.request.candidates.iter().flatten())
            .map(|entry| {
                let content = MemoryContent {
                    category: String::new(),
                    summary: entry.matched_text(),
                    rationale: String::new(),
                };
                let (writer, lineage) = (String::new(), String::new());
                let memory = Memory {
                    content,
                    writer,
                    lineage,
                    author: None,
                    own: false,
                };
                (entry.key.clone(), memory)
            })
            .collect();
        if let Rule::Matches(matching) = self.rule
            && decode_request(&sent.line()).is_ok()
        {
            let every = if matching.terms(&query).is_empty() {
                ""
            } else {
                EVERY
            };
            sent.request.query = every.into();
            for entry in sent.request.candidates.iter_mut().flatten() {
                entry.fields = vec![EVERY.into()];
            }
        }
        let mut answer = self.inner.find(gateway, &sent)?;
        if let FindBody::Found { results, sources } = &mut answer.body {
            if let Rule::Matches(matching) = self.rule {
                assert!(
                    results.len() < LIMIT.1 as usize,
                    "the Find may have cut a record"
                );
                let record = |r: &FindResult| match r.source.as_str() {
                    HOST_RECORDS_SOURCE => &hosts[&r.key],
                    _ => &self.held[&(r.key.clone(), r.revision)],
                };
                let records: Vec<_> = results.iter().map(|r| (&r.key, record(r))).collect();
                let matched = matching.matched(&query, &records);
                let mut ranked: Vec<_> = matched.into_iter().zip(results.drain(..)).collect();
                ranked.retain(|(matched, _)| *matched > 0);
                ranked.sort_by_key(|(matched, _)| std::cmp::Reverse(*matched));
                results.extend(ranked.into_iter().map(|(_, result)| result));
                results.truncate(asked as usize);
                if matching == Matching::PartialOnNoMatch && results.is_empty() {
                    for report in sources.iter_mut() {
                        if let Coverage::Complete { freshness } = report.coverage {
                            let gap = Gap::ScanBound;
                            report.coverage = Coverage::Partial { gap, freshness };
                        }
                    }
                }
            }
            if self.rule == Rule::NewestFirst {
                let written = |key: &String| self.written.iter().position(|held| held == key);
                results.sort_by_key(|result| std::cmp::Reverse(written(&result.key)));
                results.truncate(asked as usize);
            }
            for result in results.iter_mut() {
                result.label = self.label(gateway, &result.key, result.label);
            }
            if let (Rule::FirstResultInferred, Some(first)) = (self.rule, results.first_mut()) {
                first.label = Some(Label::Inferred);
            }
            let injected = match self.rule {
                Rule::FindsHiddenOn(source) => Some((source, false)),
                Rule::FindsHiddenUnder(source) => Some((source, true)),
                _ => None,
            };
            if let Some((source, own)) = injected
                && (sent.request.sources.iter()).any(|asked| asked == source)
            {
                results.extend(self.hidden.iter().map(|(key, revision)| FindResult {
                    source: source.to_owned(),
                    key: if own {
                        format!("{source}-{key}")
                    } else {
                        key.clone()
                    },
                    revision: *revision,
                    label: Some(Label::Inferred),
                    provenance: None,
                }));
            }
            if let (Rule::ForeignOn(source), Some(first)) = (self.rule, self.first.get(gateway)) {
                let foreign = (self.homes.iter()).find(|(_, home)| **home != first.workspace);
                let own = results.iter_mut().filter(|result| result.source == source);
                if let Some((key, _)) = foreign {
                    for result in own {
                        result.key.clone_from(key);
                        result.revision = *self.revisions[key].last().expect("a put returned it");
                    }
                }
            }
            let own = |key: &&String| {
                (self.first.get(gateway)).is_some_and(|first| self.homes[*key] == first.workspace)
            };
            let past = |key: &&String| self.memories[*key].lineage.len() > MAX_LINEAGE_BYTES;
            let unserved = match self.rule {
                Rule::RetiredOn(source) => self.retired.iter().find(own).zip(Some(source)),
                Rule::PastBoundOn(source) => {
                    (self.homes.keys().filter(past).find(own)).zip(Some(source))
                }
                _ => None,
            };
            if let Some((key, source)) = unserved
                && let Some(result) = results.iter_mut().find(|result| result.source == source)
            {
                result.key.clone_from(key);
                let latest = *self.revisions[key].last().expect("a put returned it");
                result.revision = latest + u64::from(matches!(self.rule, Rule::PastBoundOn(_)));
            }
            if let Rule::OwnKeysOn(source) = self.rule {
                let own = results.iter_mut().filter(|result| result.source == source);
                own.for_each(|result| result.key = format!("{source}-{}", result.key));
            }
            if let (Rule::CopyKeepsRetired(inserts), true) = (self.rule, self.behind) {
                let terms = query_terms(&sent.request.query);
                for key in &self.retired {
                    let content = &self.memories[key].content;
                    let text = format!("{} {}", content.summary, content.rationale).to_lowercase();
                    if !terms.iter().any(|term| text.contains(term.as_str()))
                        || results.iter().any(|result| result.key == *key)
                    {
                        continue;
                    }
                    let revision = *self.revisions[key].last().expect("a put returned it");
                    let (source, key) = (DERIVED_SOURCE.to_owned(), key.clone());
                    let label = Some(Label::Inferred);
                    let kept = FindResult {
                        source,
                        key,
                        revision,
                        label,
                        provenance: None,
                    };
                    match results.last_mut() {
                        Some(last) if !inserts => *last = kept,
                        None if inserts => results.push(kept),
                        _ => {}
                    }
                }
            }
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut sent = sent.clone();
        if let Rule::ClampsReadDeadline(end) = self.rule {
            sent.request.deadline_ms = end.clamp(sent.request.deadline_ms, DEADLINE_MS);
        }
        let request = &sent.request;
        let unmarked = self.unmarked(gateway, &request.key);
        if (self.rule == Rule::ReadsHidden || unmarked)
            && self.hidden.contains_key(&request.key)
            && let Some(memory) = self.memories.get(&request.key)
        {
            let outcome = ReadOutcome::Content {
                revision: request.revision,
                content: memory.content.clone(),
                provenance: Provenance {
                    source_kind: memory.writer.clone(),
                    lineage: memory.lineage.clone(),
                    label: Some(Label::Inferred),
                    scope: Scope::Workspace,
                    author: None,
                    applies_to: None,
                },
            };
            let (request_id, body) = (
                Some(request.request_id.clone()),
                ReadBody::Answered(outcome),
            );
            return Ok(ReadAnswer {
                request_id,
                body,
                waiting: None,
            });
        }
        if let Some(&revision) = self.hidden.get(&request.key)
            && match self.rule {
                Rule::ChangedHidden => revision != request.revision,
                Rule::ChangedBelowHidden => request.revision < revision,
                _ => false,
            }
        {
            let key = request.key.clone();
            let body = ReadBody::Answered(ReadOutcome::Changed { key, revision });
            let request_id = Some(request.request_id.clone());
            return Ok(ReadAnswer {
                request_id,
                body,
                waiting: None,
            });
        }
        let mut answer = self.inner.read(gateway, &sent)?;
        match &mut answer.body {
            ReadBody::Answered(ReadOutcome::Content {
                content,
                provenance,
                ..
            }) => {
                if let Rule::Matches(_) = self.rule
                    && let Some(stated) = content.rationale.strip_suffix(EVERY)
                {
                    content.rationale = stated.to_owned();
                }
                provenance.label = self.label(gateway, &request.key, provenance.label);
                if self.rule == Rule::NoReadLabel {
                    provenance.label = None;
                }
            }
            ReadBody::Answered(ReadOutcome::Changed { key, revision })
                if self.rule == Rule::ChangedBetween =>
            {
                if let Some([.., between, _]) = self.revisions.get(key.as_str()).map(Vec::as_slice)
                {
                    *revision = *between;
                }
            }
            _ => {}
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
}

#[test]
fn a_provider_that_breaks_a_rule_fails_the_case_file_that_holds_it_at_the_step_that_holds_it() {
    let held = [
        (
            Rule::FixedLabel,
            "label-cautioned.json",
            7,
            "with another label",
        ),
        (
            Rule::NoLabel,
            "label-inferred.json",
            3,
            "with another label",
        ),
        // A run that holds no Read to a stated `inferred` passes every other row.
        (
            Rule::NoReadLabel,
            "label-inferred.json",
            4,
            "the provenance's label is not",
        ),
        // A run that compares a result's bare key with each memory's passes this provider.
        (
            Rule::FindsHiddenUnder(CAUTIONED_SOURCE),
            "hide.json",
            11,
            "a key no put of the case returned",
        ),
        // No source returns a retired record: a copy that puts one in a survivor's place fails the first Find behind
        // the retirement, and one that returns it where nothing survives fails the last Find.
        (
            Rule::CopyKeepsRetired(false),
            "find-stale-scan-bound.json",
            12,
            "a result is hidden or retired",
        ),
        (
            Rule::CopyKeepsRetired(true),
            "find-stale-scan-bound.json",
            15,
            "a result is hidden or retired",
        ),
        (Rule::FindsHidden, "hide.json", 9, "a result is hidden"),
        // A second source that returns the binding's own record with a lineage past its bound, or its retired record,
        // in the place of the one record the Find expects: a run that holds either rule on `memory` alone passes it,
        // and the first also passes a run that reads the bound of the returned revision and not of the head.
        (
            Rule::PastBoundOn(DERIVED_SOURCE),
            "find-stale.json",
            15,
            "past a field's bound",
        ),
        (
            Rule::RetiredOn(DERIVED_SOURCE),
            "find-stale.json",
            18,
            "a result is hidden or retired",
        ),
        (
            Rule::FindsHiddenOn(CAUTIONED_SOURCE),
            "hide.json",
            11,
            "a result is hidden",
        ),
        (
            Rule::ReadsHidden,
            "hide.json",
            13,
            "hidden, retired or of a workspace",
        ),
        (
            Rule::ChangedHidden,
            "hide.json",
            15,
            "hidden, retired or of a workspace",
        ),
        (
            Rule::ChangedBelowHidden,
            "hide.json",
            16,
            "hidden, retired or of a workspace",
        ),
        (Rule::HidesLatestWrite, "hide.json", 9, "a result is hidden"),
        (
            Rule::FirstResultInferred,
            "label-cautioned.json",
            7,
            "with another label",
        ),
        (
            Rule::MarksOpenBindings,
            "hide.json",
            21,
            "hidden, retired or of a workspace",
        ),
        (
            Rule::MarksOpenBindings,
            "label-cautioned.json",
            16,
            "with another label",
        ),
        (
            Rule::ChangedBetween,
            "changed-after-two-corrections.json",
            5,
            "another revision than the memory's latest",
        ),
        (
            Rule::RebindsFirst,
            "rebind-to-another-workspace.json",
            8,
            "the binding does not reach",
        ),
        (
            Rule::FoldsAWorkspace("e\u{301}", "\u{e9}"),
            "workspaces-that-read-alike.json",
            6,
            "the binding does not reach",
        ),
        (
            Rule::FoldsAWorkspace("\u{20}", ""),
            "workspaces-that-read-alike.json",
            18,
            "the binding does not reach",
        ),
        (
            Rule::FoldsAWorkspace("C", "c"),
            "workspaces-that-read-alike.json",
            30,
            "the binding does not reach",
        ),
        (
            Rule::FoldsAWorkspace("\u{43e}", "o"),
            "workspaces-that-read-alike.json",
            42,
            "the binding does not reach",
        ),
        (
            Rule::ClampsLimit(End::High),
            "out-of-range.json",
            3,
            "a malformed Find is answered",
        ),
        (
            Rule::ClampsLimit(End::Low),
            "out-of-range.json",
            4,
            "a malformed Find is answered",
        ),
        (
            Rule::ClampsFindDeadline(End::High),
            "out-of-range.json",
            5,
            "a malformed Find is answered",
        ),
        (
            Rule::ClampsFindDeadline(End::Low),
            "out-of-range.json",
            6,
            "a malformed Find is answered",
        ),
        (
            Rule::ClampsReadDeadline(End::High),
            "out-of-range.json",
            7,
            "a malformed Read is answered",
        ),
        (
            Rule::ClampsReadDeadline(End::Low),
            "out-of-range.json",
            8,
            "a malformed Read is answered",
        ),
        (
            Rule::ReusesARetiredKey,
            "read-missing.json",
            14,
            "the provider stored the memory under another memory's key",
        ),
        (
            Rule::KeysAPutByItsFields,
            "read-missing.json",
            14,
            "the provider stored the memory under another memory's key",
        ),
    ];
    for (rule, file, step, words) in held {
        let report = release_run(&mut Broken::new(rule));
        let name = named_in(file);
        let case = (report.cases.iter()).find(|case| case.name == name);
        let result = &case.expect("the run holds the case").result;
        assert!(
            matches!(result, CaseResult::Fail { step: Some(at), reason } if *at == step && reason.contains(words)),
            "{rule:?}: {result:?}"
        );
        // No other case file holds a value out of its range, so a provider that clamps passes them all; and none that
        // a provider of `memory` alone serves holds a put behind a retirement, or a put that equals an earlier one.
        let of_memory_alone = matches!(rule, Rule::ReusesARetiredKey | Rule::KeysAPutByItsFields);
        if file == "out-of-range.json" || of_memory_alone {
            let others = report.cases.iter().filter(|case| case.name != name);
            assert!(
                others
                    .into_iter()
                    .all(|case| case.result == CaseResult::Pass
                        || of_memory_alone && matches!(case.result, CaseResult::NotServed { .. })),
                "{rule:?}"
            );
        }
    }
}

#[test]
fn the_run_holds_a_hidden_or_retired_memory_out_of_each_answer_where_the_case_states_nothing_of_it()
{
    let text = r#"{"name": "t", "capability": {"source": "memory", "operation": "read"}, "steps": [
      {"workspace": {"name": "a"}},
      {"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "yankee", "rationale": "r",
        "writer": "assistant", "lineage": "kept"}},
      {"put": {"memory": "hidden", "workspace": "a", "category": "DECISION", "summary": "yankee", "rationale": "r",
        "writer": "assistant", "lineage": "hidden"}},
      {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
        "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}},
      {"hide": {"memory": "hidden"}},
      {"find": {"gateway": "g", "query": "yankee", "sources": ["memory"], "limit": 1, "deadline_ms": 1000,
        "expect": {"count": 1}}},
      {"read": {"gateway": "g", "source": "memory", "key": {"latest": "hidden"}, "deadline_ms": 1000,
        "name": "x", "expect": {}}},
      {"read": {"gateway": "g", "source": "memory", "key": {"ahead": "hidden"}, "deadline_ms": 1000,
        "expect": {"equal_to": "x"}}}]}"#;
    let retired = text.replace(r#"{"hide": "#, r#"{"retire": "#);
    // A Find that finds nothing leaves the retired memory to the Reads, so the run's guard on a Read of a retired
    // memory, and not one of a hidden memory alone, fails the case.
    let unfound = (retired.replace(r#""query": "yankee""#, r#""query": "zulu""#))
        .replace(r#""count": 1"#, r#""count": 0"#);
    let held = [
        (text, Rule::FindsHidden, 5, "a result is hidden"),
        (
            text,
            Rule::ReadsHidden,
            6,
            "hidden, retired or of a workspace",
        ),
        (
            text,
            Rule::ChangedHidden,
            7,
            "hidden, retired or of a workspace",
        ),
        (
            &retired,
            Rule::KeepsRetired,
            5,
            "a result is hidden or retired",
        ),
        (
            &unfound,
            Rule::KeepsRetired,
            6,
            "hidden, retired or of a workspace",
        ),
        // The rule of one key holds on `memory` as on a second source.
        (
            text,
            Rule::OwnKeysOn("memory"),
            5,
            "a key no put of the case returned",
        ),
    ];
    for (text, rule, step, words) in held {
        let case: Case = serde_json::from_str(text).expect("the case decodes");
        let cases = std::slice::from_ref(&case);
        let report = run(&mut ScriptedProvider::new(), cases, HOST_REVISION);
        assert_eq!(report.cases[0].result, CaseResult::Pass);
        let result = &run(&mut Broken::new(rule), cases, HOST_REVISION).cases[0].result;
        assert!(
            matches!(result, CaseResult::Fail { step: Some(at), reason } if *at == step && reason.contains(words)),
            "{rule:?}: {result:?}"
        );
    }
}

#[test]
fn the_run_holds_a_hidden_memory_out_of_the_results_of_every_source() {
    let behind = r#"
      {"store": {"behind": {"source": "derived"}}},"#;
    let text = r#"{"name": "t", "capability": {"source": "derived", "operation": "find"}, "steps": [
      {"workspace": {"name": "a"}},
      {"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "yankee", "rationale": "r",
        "writer": "assistant", "lineage": "kept"}},
      {"put": {"memory": "hidden", "workspace": "a", "category": "DECISION", "summary": "yankee", "rationale": "r",
        "writer": "assistant", "lineage": "hidden"}},
      {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
        "sources": ["memory", "cautioned", "derived"], "operations": ["find"], "expect": {"bound": {}}}},
      {"store": {"behind": {"source": "derived"}}},
      {"hide": {"memory": "hidden"}},
      {"find": {"gateway": "g", "query": "yankee", "sources": ["cautioned"], "limit": 5, "deadline_ms": 1000,
        "expect": {"excludes": ["hidden"]}}},
      {"find": {"gateway": "g", "query": "yankee", "sources": ["derived"], "limit": 5, "deadline_ms": 1000,
        "expect": {"excludes": ["hidden"]}}}]}"#;
    let fresh = text.replace(behind, "");
    assert_ne!(fresh, text);
    const HIDDEN: &str = "a result is hidden";
    const UNPUT: &str = "a key no put of the case returned";
    let held = [
        (
            fresh.as_str(),
            Rule::FindsHiddenOn(CAUTIONED_SOURCE),
            5,
            HIDDEN,
        ),
        (&fresh, Rule::FindsHiddenOn(DERIVED_SOURCE), 6, HIDDEN),
        (text, Rule::FindsHiddenOn(DERIVED_SOURCE), 7, HIDDEN),
        // A hidden memory under a key of a second source's own, and a second source whose adapter does not map its
        // keys to the put's, which a run of bare keys passes.
        (&fresh, Rule::FindsHiddenUnder(CAUTIONED_SOURCE), 5, UNPUT),
        (&fresh, Rule::FindsHiddenUnder(DERIVED_SOURCE), 6, UNPUT),
        (text, Rule::FindsHiddenUnder(DERIVED_SOURCE), 7, UNPUT),
        (&fresh, Rule::OwnKeysOn(DERIVED_SOURCE), 6, UNPUT),
    ];
    for (text, rule, step, words) in held {
        let case: Case = serde_json::from_str(text).expect("the case decodes");
        let cases = std::slice::from_ref(&case);
        let report = run(&mut ScriptedProvider::new(), cases, HOST_REVISION);
        assert_eq!(report.cases[0].result, CaseResult::Pass, "{rule:?}");
        let result = &run(&mut Broken::new(rule), cases, HOST_REVISION).cases[0].result;
        assert!(
            matches!(result, CaseResult::Fail { step: Some(at), reason } if *at == step && reason.contains(words)),
            "{rule:?}: {result:?}"
        );
    }
}

/// The contract leaves the order among the records that match a query to the provider. A provider that ranks them
/// latest write first, whatever number of the query's terms each holds, passes `find-stale-scan-bound.json`: behind
/// the retirement, its Find that pins the survivor matches the survivor alone. The same file with that Find asking
/// `tango oldest`, which a second record of the copy matches, passes the reference provider and fails this one.
#[test]
fn a_provider_that_ranks_matching_records_latest_write_first_passes_the_stale_scan_bound_file() {
    let name = named_in("find-stale-scan-bound.json");
    let case = (fixtures().into_iter())
        .find(|case| case.name == name)
        .expect("the case file loads");
    let on = |provider: &mut dyn Provider, case: &Case| {
        let report = run(provider, std::slice::from_ref(case), HOST_REVISION);
        report.cases[0].result.clone()
    };
    assert_eq!(
        on(&mut Broken::new(Rule::NewestFirst), &case),
        CaseResult::Pass
    );
    let mut ordered = case.clone();
    for step in &mut ordered.steps {
        if let Step::Find(find) = step
            && find.query == "oldest latest"
        {
            find.query = "tango oldest".into();
        }
    }
    assert_ne!(ordered, case);
    assert_eq!(on(&mut ScriptedProvider::new(), &ordered), CaseResult::Pass);
    let result = on(&mut Broken::new(Rule::NewestFirst), &ordered);
    assert!(
        matches!(&result, CaseResult::Fail { step: Some(14), reason } if reason.contains("differs from the answer of")),
        "{result:?}"
    );
}

/// The need for Find on the cautioned source that a hide adds, on a provider that lists `memory` alone and refuses a
/// hide where the statement reaches it: `hide.json`'s Find of the cautioned source adds the same need, so the hide
/// runs here without that Find, beside the cautions file.
#[test]
fn a_hide_alone_and_a_caution_alone_each_leave_their_case_unserved_on_a_provider_that_lists_memory_alone()
 {
    let mut hide = (fixtures().into_iter())
        .find(|case| case.name == named_in("hide.json"))
        .expect("the hide file loads");
    hide.steps.retain(|step| {
        !matches!(step, Step::Find(find) if find.sources.iter().any(|source| source == CAUTIONED_SOURCE))
    });
    let caution = (fixtures().into_iter())
        .find(|case| case.name == named_in("label-cautioned.json"))
        .expect("the cautions file loads");
    let report = run(
        &mut ScriptedProvider::memory_only(),
        &[hide, caution],
        HOST_REVISION,
    );
    for case in &report.cases {
        let capability = cautioned_find();
        assert_eq!(
            case.result,
            CaseResult::NotServed {
                capability: Lacked::Capability(capability)
            },
            "{}",
            case.name
        );
    }
}

/// A provider that is said to state a hide and files none fails the shared case behind a hide at its first Find behind
/// the statement, where `run` sends it no hide and reports the case as not served. Rejects a suite that takes the
/// caller's word.
#[test]
fn a_provider_said_to_state_a_hide_that_files_none_fails_at_the_first_find_behind_it() {
    let mut cases = fixtures();
    let name = named_in("shared-case-3-fresh-run-behind-a-hide.json");
    cases.retain(|case| case.name == name);
    let provider = || Broken {
        inner: ScriptedProvider::memory_only(),
        ..Broken::new(Rule::FindsHidden)
    };
    let capability = Lacked::Capability(cautioned_find());
    let asked = run(&mut provider(), &cases, HOST_REVISION);
    assert_eq!(asked.cases[0].result, CaseResult::NotServed { capability });
    let said = run_with_marks(&mut provider(), &cases, HOST_REVISION);
    let result = &said.cases[0].result;
    assert!(
        matches!(result, CaseResult::Fail { step: Some(8), reason } if reason.contains("a result is hidden")),
        "{result:?}"
    );
}

/// A caution adds no need either, so `run_with_marks` sends one to a provider that lists `memory` alone, which refuses it.
/// The need of Find on the cautioned source stands there where the hide file's own Find has it, and where a case names it.
/// Rejects a suite that drops any need of that source.
#[test]
fn a_caution_is_sent_and_a_find_of_the_cautioned_source_keeps_its_need_where_the_marks_add_none() {
    let [hide, caution] = ["hide.json", "label-cautioned.json"].map(|file| {
        let mut cases = fixtures().into_iter();
        cases.find(|case| case.name == named_in(file)).expect(file)
    });
    let mut naming = caution.clone();
    naming.capability = Some(cautioned_find());
    let cases = [hide, naming, caution];
    let report = run_with_marks(&mut ScriptedProvider::memory_only(), &cases, HOST_REVISION);
    let names = |case: &Case| case.name.clone();
    let reported: Vec<String> = report.cases.iter().map(|case| case.name.clone()).collect();
    assert_eq!(reported, cases.each_ref().map(names));
    let not_served = CaseResult::NotServed {
        capability: Lacked::Capability(cautioned_find()),
    };
    assert_eq!(report.cases[0].result, not_served);
    assert_eq!(report.cases[1].result, not_served);
    let sent = &report.cases[2].result;
    assert!(
        matches!(sent, CaseResult::Fail { step: Some(5), reason } if reason.contains("no source this provider serves")),
        "{sent:?}"
    );
}

/// A record of a workspace the binding does not reach fails on a second source as on `memory`: a copy that answers
/// the other workspace's pair in place of the binding's own keeps the count and the report, so a run that holds reach
/// on `memory` alone passes it.
#[test]
fn a_second_source_that_answers_another_workspace_s_pair_in_place_of_the_binding_s_own_fails() {
    let text = r#"{"name": "t", "capability": {"source": "derived", "operation": "find"}, "steps": [
      {"workspace": {"name": "a"}}, {"workspace": {"name": "b"}},
      {"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "yankee", "rationale": "r",
        "writer": "assistant", "lineage": "kept"}},
      {"put": {"memory": "far", "workspace": "b", "category": "DECISION", "summary": "yankee", "rationale": "r",
        "writer": "assistant", "lineage": "far"}},
      {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
        "sources": ["memory", "derived"], "operations": ["find"], "expect": {"bound": {}}}},
      {"find": {"gateway": "g", "query": "yankee", "sources": ["derived"], "limit": 5, "deadline_ms": 1000,
        "expect": {"count": 1, "sources": [{"source": "derived", "outcome": "complete", "freshness": "current"}]}}}]}"#;
    let case: Case = serde_json::from_str(text).expect("the case decodes");
    let cases = std::slice::from_ref(&case);
    let report = run(&mut ScriptedProvider::new(), cases, HOST_REVISION);
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    let result = &run(
        &mut Broken::new(Rule::ForeignOn(DERIVED_SOURCE)),
        cases,
        HOST_REVISION,
    )
    .cases[0]
        .result;
    assert!(
        matches!(result, CaseResult::Fail { step: Some(5), reason } if reason.contains("does not reach")),
        "{result:?}"
    );
    // One wrapper across two cases: each case's foreign pair is its own, so the wrapper's homes start empty at open.
    let twice = [case.clone(), case];
    let report = run(
        &mut Broken::new(Rule::ForeignOn(DERIVED_SOURCE)),
        &twice,
        HOST_REVISION,
    );
    let failed = |c: &portable_conformance::CaseReport| {
        matches!(&c.result, CaseResult::Fail { step: Some(5), .. })
    };
    assert!(report.cases.iter().all(failed), "{report:?}");
}

/// The cases of the release that fail on this matching: the name of each, and the step and the reason of its failure.
fn failures(matching: Matching) -> Vec<(String, usize, String)> {
    let report = release_run(&mut Broken::new(Rule::Matches(matching)));
    let failed = |case: portable_conformance::CaseReport| match case.result {
        CaseResult::Pass => None,
        CaseResult::Fail {
            step: Some(step),
            reason,
        } => Some((case.name, step, reason)),
        other => panic!("{matching:?}: {other:?}"),
    };
    report.cases.into_iter().filter_map(failed).collect()
}

/// Each wrong matching fails `find-matched-text.json` at the Find of the query beside it.
#[test]
fn each_wrong_matching_fails_its_row_of_the_matched_text_file() {
    let name = named_in("find-matched-text.json");
    let case = (fixtures().into_iter()).find(|case| case.name == name);
    let steps = case.expect("the case file loads").steps;
    let one = "holds 1 results, not 0";
    let some = "are neither all found nor all absent";
    for (matching, query, words) in [
        (Matching::SplitsAtCase, "noVember", "holds 2 results, not 0"),
        (Matching::JoinsFields, "noVember", one),
        (Matching::SpansWords, "noVember", one),
        (Matching::PartialOnNoMatch, "noVember", "the reports are"),
        (Matching::SearchesLineage, "mike", "\"seam\" is found"),
        (Matching::LowersLeadingCapital, "MIKE", some),
        (Matching::UpperAgainstCapitalized, "MIKE", some),
        (Matching::AsStored, "MIKE", some),
        (Matching::LowersQueryAlone, "MIKE", some),
        (Matching::ThreeSpellings, "lima", some),
        (Matching::RationaleWhereNoSummary, "plain", some),
        (Matching::TwoWordsOneTerm, "plain words", some),
        (Matching::CutsFinalS, "plain words", "\"upper\" is found"),
    ] {
        let asks = |step: &Step| matches!(step, Step::Find(find) if find.query == query);
        let at = steps.iter().position(asks);
        let own: Vec<_> = (failures(matching).into_iter())
            .filter(|(failed, ..)| *failed == name)
            .collect();
        assert!(
            matches!(&own[..], [(_, step, reason)] if Some(*step) == at && reason.contains(words)),
            "{matching:?}: {own:?}"
        );
    }
}

/// A provider that matches whole words alone, and one that takes each mark and blank for a term where the contract
/// lets it, pass every file. One that finds no term in any query passes the matched-text file and fails files that
/// require a result for a word. One that lowers the text and not the query breaks the rule of letter case and passes
/// every file: it finds all memories of a list or none, as a provider that leaves some words out of its terms may.
/// The first four assertions, and the last one on the files that fail, show that each of the four differs from the
/// scripted provider.
#[test]
fn a_provider_s_own_choice_of_terms_passes_the_files_that_ask_no_result_of_it() {
    assert!(!Matching::WholeWords.holds("vember", "ember"));
    assert_eq!(Matching::LowersTextAlone.terms("MIKE"), ["MIKE"]);
    assert!(!Matching::LowersTextAlone.holds("Mike", "MIKE"));
    assert_eq!(Matching::MarksAreTerms.terms("?!--"), ["!", "-", "?"]);
    for matching in [
        Matching::WholeWords,
        Matching::MarksAreTerms,
        Matching::LowersTextAlone,
    ] {
        assert_eq!(failures(matching), [], "{matching:?}");
    }
    let name = named_in("find-matched-text.json");
    let failed = failures(Matching::NoTerm);
    assert!(failed.iter().all(|(case, ..)| *case != name), "{failed:?}");
    assert!(!failed.is_empty(), "no file requires a result for a word");
}

/// A case file names no key, so no file asks for one: a query that is a record's key finds the record only where the
/// text holds a term of it, and a provider that looks the query up by key finds the record all the same.
#[test]
fn a_query_that_is_a_record_s_key_finds_no_record_whose_text_lacks_it() {
    let found = |provider: &mut dyn Provider| {
        let stored = put(provider, "a", "plain words");
        let handle = handle_on(provider, &["memory"]);
        [(stored.key.as_str(), 5), ("plain", 4)]
            .map(|(query, limit)| found_on(provider, &handle, "memory", query, limit).0.len())
    };
    assert_eq!(found(&mut opened()), [0, 1]);
    let by_key = Broken::new(Rule::Matches(Matching::FindsKey));
    assert_eq!(found(&mut reopened(by_key)), [1, 1]);
}

/// A Find of `sources` on gateway `g` that carries these candidates, each given by its source, its key and its one
/// field, at revision 7.
fn find_carrying(
    provider: &mut ScriptedProvider,
    handle: &str,
    sources: &[&str],
    query: &str,
    limit: u32,
    candidates: &[(&str, &str, &str)],
) -> FindBody {
    let candidate = |&(source, key, field): &(&str, &str, &str)| Candidate {
        source: source.into(),
        key: key.into(),
        revision: 7,
        fields: vec![field.into()],
    };
    let request = FindRequest {
        request_id: "find".into(),
        handle: handle.into(),
        query: query.into(),
        sources: sources.iter().map(|&source| source.into()).collect(),
        limit,
        deadline_ms: 1000,
        candidates: Some(candidates.iter().map(candidate).collect()),
    };
    let answer = provider.find("g", &sent(request));
    answer.expect("the call completes").body
}

/// A report of each source, where no message waits beside `memory`.
fn reports(of: &[(&str, Coverage)]) -> Vec<SourceReport> {
    reports_beside(Waiting::None, of)
}

fn reports_beside(waiting: Waiting, of: &[(&str, Coverage)]) -> Vec<SourceReport> {
    let is_told = |source, coverage: Coverage| source == "memory" && coverage.is_searched();
    (of.iter())
        .map(|&(source, coverage)| SourceReport {
            source: source.into(),
            coverage,
            waiting: is_told(source, coverage).then_some(waiting),
        })
        .collect()
}

const COMPLETE: Coverage = Coverage::Complete {
    freshness: Freshness::Current,
};

/// More distinct terms first, then the memory, then the lower key, whatever order the request gives them, and one cut
/// over both. Rejects a provider that ranks the two apart, that sets a candidate ahead of a memory of as many terms or
/// that keeps the request's order.
#[test]
fn candidates_and_memories_make_one_list_with_one_cut() {
    let mut provider = opened();
    let memory = put(&mut provider, "a", "kilo");
    let handle = handle_on(&mut provider, &["memory", HOST_RECORDS_SOURCE]);
    let hosted = HOST_RECORDS_SOURCE;
    let carried = [
        (hosted, "b", "kilo"),
        (hosted, "none", "mike"),
        (hosted, "a", "kilo"),
        (hosted, "z", "lima kilo"),
    ];
    let memory = ("memory", memory.key.as_str(), memory.revision);
    let ranked = [(hosted, "z", 7), memory, (hosted, "a", 7), (hosted, "b", 7)];
    for sources in [["memory", hosted], [hosted, "memory"]] {
        for limit in [1, 2, 3, 5] {
            let body = find_carrying(
                &mut provider,
                &handle,
                &sources,
                "kilo lima",
                limit,
                &carried,
            );
            let FindBody::Found {
                results,
                sources: reported,
            } = body
            else {
                panic!("{body:?}");
            };
            let found: Vec<_> = (results.iter())
                .map(|r| (r.source.as_str(), r.key.as_str(), r.revision))
                .collect();
            assert_eq!(found, ranked[..ranked.len().min(limit as usize)], "{limit}");
            assert_eq!(reported, reports(&sources.map(|name| (name, COMPLETE))));
        }
    }
}

/// The ranges step weighs candidates against the capabilities alone, ahead of the handle: with a handle no Bind gave, a
/// Find it refuses is malformed and one it passes is denied. Rejects a provider that weighs one entry alone, that takes
/// an empty list on any source, or that asks the binding first.
#[test]
fn candidates_pass_the_ranges_step_only_where_each_source_named_takes_them() {
    let hosted = HOST_RECORDS_SOURCE;
    let (of_host, of_memory) = ((hosted, "k", "kilo"), ("memory", "k", "kilo"));
    let mut provider = opened();
    let refused = FindBody::Refused {
        refusal: Refusal::MalformedRequest,
    };
    for (sources, carried, passes) in [
        (&[hosted][..], &[][..], true),
        (&[hosted, "memory"], &[], true),
        (&[hosted, "memory"], &[of_host], true),
        (&["memory"], &[], false),
        (&["memory"], &[of_memory], false),
        (&["elsewhere"], &[], false),
        (&[hosted, "memory"], &[of_host, of_memory], false),
        (&[hosted, "memory"], &[of_memory, of_host], false),
    ] {
        let denied = sources.iter().map(|&source| (source, Coverage::Denied));
        let denied = FindBody::Found {
            results: Vec::new(),
            sources: reports(&denied.collect::<Vec<_>>()),
        };
        let body = find_carrying(&mut provider, "no-binding", sources, "kilo", 5, carried);
        let expected = if passes { &denied } else { &refused };
        assert_eq!(body, *expected, "{sources:?} {carried:?}");
    }
    let mut narrow = reopened(ScriptedProvider::memory_only());
    let body = find_carrying(&mut narrow, "no-binding", &[hosted], "kilo", 5, &[of_host]);
    assert_eq!(body, refused);
}

/// Behind the loss of the store a Find that also searches a source of the store answers nothing, the candidates among
/// it, and `unavailable` for each source it searched. One of the candidates alone, and one whose query holds no term,
/// reads no store and sees no loss. Rejects a provider that leaves the candidates' results beside a lost store, and one
/// that probes the store for them.
#[test]
fn a_lost_store_takes_the_candidates_with_it_only_where_the_find_reads_it() {
    let hosted = HOST_RECORDS_SOURCE;
    let mut provider = opened();
    put(&mut provider, "a", "kilo");
    let handle = handle_on(&mut provider, &["memory", hosted]);
    provider
        .set_store(&StoreState::Unavailable)
        .expect("the store goes down");
    let carried = [(hosted, "k", "kilo")];
    let mut found = |sources: &[&str], query: &str| {
        find_carrying(&mut provider, &handle, sources, query, 5, &carried)
    };
    let nothing = |of: &[(&str, Coverage)]| FindBody::Found {
        results: Vec::new(),
        sources: reports(of),
    };
    let lost = Coverage::Unavailable;
    assert_eq!(
        found(&[hosted, "memory", "elsewhere"], "kilo"),
        nothing(&[
            (hosted, lost),
            ("memory", lost),
            ("elsewhere", Coverage::Denied)
        ])
    );
    let unread = FindBody::Found {
        results: Vec::new(),
        sources: reports_beside(
            Waiting::Unknown,
            &[("memory", COMPLETE), (hosted, COMPLETE)],
        ),
    };
    assert_eq!(found(&["memory", hosted], ""), unread);
    let alone = FindBody::Found {
        results: vec![FindResult {
            source: hosted.into(),
            key: "k".into(),
            revision: 7,
            label: None,
            provenance: None,
        }],
        sources: reports(&[(hosted, COMPLETE)]),
    };
    assert_eq!(found(&[hosted], "kilo"), alone);
    // This provider leaves no stop word out of its terms, where the gateway does beside another term.
    let of_a_stop_word = |provider: &mut ScriptedProvider| {
        let handle = handle_on(provider, &[hosted]);
        let the = [(hosted, "k", "the")];
        find_carrying(provider, &handle, &[hosted], "the harbor", 5, &the)
    };
    assert_eq!(of_a_stop_word(&mut opened()), alone);
    // A binding that leaves the source out answers `denied` for it, whatever the Find carries.
    let mut provider = opened();
    let handle = handle_on(&mut provider, &["memory"]);
    let body = find_carrying(&mut provider, &handle, &[hosted], "kilo", 5, &carried);
    assert_eq!(body, nothing(&[(hosted, Coverage::Denied)]));
}

/// A paused store holds the request of a binding that stands to its deadline, and a candidate's result stands as it was
/// decided, since its source read no page. A binding that a restart lost is answered as at a lost store, with the
/// candidate gone, and at once: of two providers made alike, the lost binding's answer is there while the standing
/// binding's Find, of half its deadline, still waits, so no bound of the wall clock is held. Rejects a provider whose
/// pause stands in for the loss: it holds the lost binding's Find to its deadline and answers its candidate.
#[test]
fn a_pause_holds_a_binding_that_stands_to_its_deadline_and_leaves_a_lost_one_lost() {
    const SOURCES: [&str; 2] = ["memory", HOST_RECORDS_SOURCE];
    // A paused provider, with the handle of a binding made ahead of a restart and of one made behind it.
    let made = || {
        let mut provider = opened();
        put(&mut provider, "a", "kilo");
        let old = handle_on(&mut provider, &SOURCES);
        let restarted = provider.set_store(&StoreState::Restarted);
        restarted.expect("the store restarts");
        let BindBody::Bound { handle: new, .. } =
            bind_on(&mut provider, "h", "bind", &SOURCES, &["find"], vec![1]).body
        else {
            panic!("a Bind behind the restart is bound");
        };
        let paused = provider.set_store(&StoreState::Paused);
        paused.expect("the store pauses");
        (provider, old, new)
    };
    fn found(
        mut provider: ScriptedProvider,
        gateway: &str,
        handle: String,
        deadline_ms: u32,
    ) -> (usize, Vec<SourceReport>, Duration) {
        let candidate = Candidate {
            source: HOST_RECORDS_SOURCE.into(),
            key: "c".into(),
            revision: 1,
            fields: vec!["kilo".into()],
        };
        let request = FindRequest {
            request_id: "find".into(),
            handle,
            query: "kilo".into(),
            sources: SOURCES.map(String::from).to_vec(),
            limit: 5,
            deadline_ms,
            candidates: Some(vec![candidate]),
        };
        let began = Instant::now();
        let answer = provider.find(gateway, &sent(request));
        match answer.expect("the call completes").body {
            FindBody::Found { results, sources } => (results.len(), sources, began.elapsed()),
            refused => panic!("{refused:?}"),
        }
    }
    let ((standing, _, new), (of_lost, old, _)) = (made(), made());
    let waits = std::thread::spawn(move || found(standing, "h", new, 2_000));
    let (results, reported, _) = found(of_lost, "g", old, 4_000);
    let lost = Coverage::Unavailable;
    let none = reports(&[("memory", lost), (HOST_RECORDS_SOURCE, lost)]);
    assert_eq!((results, reported, waits.is_finished()), (0, none, false));
    let (results, reported, took) = waits.join().expect("the standing binding's Find");
    let held = reports(&[("memory", lost), (HOST_RECORDS_SOURCE, COMPLETE)]);
    assert_eq!(
        (results, reported, took >= Duration::from_secs(2)),
        (1, held, true)
    );
}
