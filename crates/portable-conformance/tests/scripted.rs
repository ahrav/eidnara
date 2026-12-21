//! The case files of the release against the scripted provider: every case passes, the `stale` cases, the cautions
//! file and the hide file alone go unserved on a provider that lists `memory` alone, a provider that breaks a rule
//! fails the file that holds it, and the files reach every outcome word, gap and
//! refusal that a case can build. Direct tests through the provider interface show what a case file cannot send
//! or state. A case file cannot send a request with an empty request id or the handle of a binding that was
//! closed, and it runs on one store. It cannot state the capability list, the served versions, a handle's width,
//! the values of a key or a revision, or an answer held against the answer of a second store. The text fields at
//! and past their bound of 512 KiB are built here rather than written out in a file.

use std::collections::{HashMap, HashSet};

use portable_conformance::{
    BindExpect, CAUTIONED_SOURCE, Case, CaseResult, Caution, DERIVED_SOURCE, FindExpect, Memory,
    Needed, NotServed, Opened, Provider, ProviderError, ReadWord, Report, ScriptedProvider, Sent,
    Statement, Step, StoreState, Stored, fixtures_dir, load_cases, run, run_dir,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Capability, Coverage, DEADLINE_MS, FindAnswer, FindBody,
    FindRequest, FindResult, Freshness, Gap, LIMIT, Label, MAX_LINEAGE_BYTES,
    MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES, MemoryContent, Operation, Provenance, ReadAnswer,
    ReadBody, ReadOutcome, ReadRequest, Refusal, Scope, SourceReport, query_terms,
};
use serde_json::Map;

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
}

#[test]
fn on_a_provider_that_lists_memory_alone_the_stale_cases_the_cautions_file_and_the_hide_file_alone_go_unserved()
 {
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
    // The cases that state a caution or hide a memory are the cautions file and the hide file.
    let marks = |case: &Case| {
        (case.steps.iter()).any(|step| matches!(step, Step::Caution(_) | Step::Hide(_)))
    };
    let marked: HashSet<String> = (fixtures().into_iter())
        .filter(marks)
        .map(|case| case.name)
        .collect();
    let named = HashSet::from([named_in("label-cautioned.json"), named_in("hide.json")]);
    assert_eq!(marked, named);
    let lacking = |name: &String| {
        (stale.contains(name).then(derived_find)).or(marked.contains(name).then(cautioned_find))
    };
    let report = release_run(&mut ScriptedProvider::memory_only());
    for case in &report.cases {
        let expected = match lacking(&case.name) {
            Some(capability) => CaseResult::NotServed { capability },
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
            Some(NotServed { case, capability })
        })
        .collect();
    assert_eq!(report.not_served, unserved);
    assert!(report.listed_but_not_served.is_empty() && report.passed);
}

/// The name of the case in this file of the release.
fn named_in(file: &str) -> String {
    let text = std::fs::read(fixtures_dir().join(file)).expect("the case file reads");
    (serde_json::from_slice::<Case>(&text).expect("the case file decodes")).name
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
    const LEFT_OUT: [&str; 3] = ["ReservedPathPresent", "Deadline", "ReadInterrupted"];
    let named = |words: Vec<String>| -> HashSet<String> {
        (words.into_iter())
            .filter(|word| !LEFT_OUT.contains(&word.as_str()))
            .collect()
    };
    // Every word but `stale` is reached by a case that a build without the derived source serves.
    let (derived, served): (Vec<Case>, Vec<Case>) =
        (fixtures().into_iter()).partition(|case| case.capability == Some(derived_find()));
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
    reopened(ScriptedProvider::new())
}

/// Opens a store on the provider and states the workspaces `a` and `b`, with no directory.
fn reopened(mut provider: ScriptedProvider) -> ScriptedProvider {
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
    put_content(
        provider,
        workspace,
        "DECISION",
        summary,
        "a memory the test puts",
    )
}

fn put_content(
    provider: &mut ScriptedProvider,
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
    };
    put_memory(provider, workspace, memory)
}

fn put_memory(provider: &mut ScriptedProvider, workspace: &str, memory: Memory) -> Stored {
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

fn bind(provider: &mut ScriptedProvider, operations: &[&str], versions: Vec<u32>) -> BindBody {
    bind_on(provider, "g", "bind", operations, versions).body
}

fn bind_on(
    provider: &mut ScriptedProvider,
    gateway: &str,
    request_id: &str,
    operations: &[&str],
    versions: Vec<u32>,
) -> BindAnswer {
    let request = BindRequest {
        request_id: request_id.into(),
        versions,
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
    (provider.bind(gateway, &sent(request))).expect("the call completes")
}

fn handle(provider: &mut ScriptedProvider) -> String {
    match bind(provider, &["find", "read"], vec![1]) {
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

#[test]
fn a_narrow_bind_lists_every_capability_and_a_refusal_lists_the_served_versions() {
    let mut provider = opened();
    let capability = |source: &str, operations: Vec<Operation>| Capability {
        source: source.into(),
        operations,
        candidates: false,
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
    for summary in ["kilo lima", "kilo", "kilo lima", "kilo", "lima"] {
        put(&mut provider, "a", summary);
    }
    let handle = handle(&mut provider);
    let all = results_of(&mut provider, &handle, "kilo lima", 5);
    assert_eq!(all.len(), 5);
    for limit in 1..5 {
        let cut = results_of(&mut provider, &handle, "kilo lima", limit);
        assert_eq!(cut, all[..limit as usize], "limit {limit}");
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
    let answer = bind_on(&mut provider, "h", "", &["find"], vec![1]);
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

/// The key, revision and label of each result of a Find of `kilo` on one source.
fn labelled_on(
    provider: &mut ScriptedProvider,
    handle: &str,
    source: &str,
    limit: u32,
) -> Vec<(String, String, u64, Option<Label>)> {
    let request = FindRequest {
        request_id: "find".into(),
        handle: handle.into(),
        query: "kilo".into(),
        sources: vec![source.into()],
        limit,
        deadline_ms: 1000,
        candidates: None,
    };
    match (provider.find("g", &sent(request)))
        .expect("the call completes")
        .body
    {
        FindBody::Found { results, .. } => (results.into_iter())
            .map(|result| (result.source, result.key, result.revision, result.label))
            .collect(),
        refused => panic!("{refused:?}"),
    }
}

/// A binding on gateway `g` of workspace `a` that allows Find on these sources.
fn handle_on(provider: &mut ScriptedProvider, sources: &[&str]) -> String {
    let request = BindRequest {
        request_id: "bind".into(),
        versions: vec![1],
        workspace: "a".into(),
        principal: "p".into(),
        host_session: "s".into(),
        sources: sources.iter().map(|&source| source.into()).collect(),
        operations: vec!["find".into()],
        directory: None,
        existing_project: false,
    };
    match (provider.bind("g", &sent(request)))
        .expect("the call completes")
        .body
    {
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
            .map(|(stored, label)| {
                (
                    source.to_owned(),
                    stored.key.clone(),
                    stored.revision,
                    Some(*label),
                )
            })
            .collect();
        assert_eq!(
            labelled_on(&mut provider, &handle, source, 5),
            expected,
            "{source}"
        );
        assert_eq!(
            labelled_on(&mut provider, &handle, source, 2),
            expected[..2],
            "{source}"
        );
    }
}

#[test]
fn a_stated_caution_holds_the_memory_source_alone_and_a_copy_behind_keeps_its_label() {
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
    let report = run(&mut ScriptedProvider::new(), &[case], HOST_REVISION);
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    // The copy holds the memory as it stood, so its result carries no caution: a check of every source fails.
    let mut provider = opened();
    let stored = put(&mut provider, "a", "kilo");
    let handle = handle_on(&mut provider, &["memory", DERIVED_SOURCE]);
    let behind = StoreState::Behind {
        source: DERIVED_SOURCE.into(),
    };
    provider.set_store(&behind).expect("the copy falls behind");
    let caution = Statement::Caution {
        key: stored.key.clone(),
        revision: stored.revision,
        caution: Caution::Outdated,
    };
    provider.seed(&caution).expect("the caution applies");
    let copied = labelled_on(&mut provider, &handle, DERIVED_SOURCE, 5);
    assert_eq!(
        copied,
        [(
            DERIVED_SOURCE.to_owned(),
            stored.key,
            stored.revision,
            Some(Label::Inferred)
        )]
    );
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
    /// A hide served on Find alone, so a Read of the hidden pair still answers its content.
    ReadsHidden,
    /// A `changed` answer that names the revision before the memory's latest.
    ChangedBetween,
    /// A gateway bound again that serves the workspace of its first binding.
    RebindsFirst,
    /// Where nothing is clamped: a Find's limit past this end of its range served at that end.
    ClampsLimit(End),
    /// A Find's deadline past this end of its range served at that end.
    ClampsFindDeadline(End),
    /// A Read's deadline past this end of its range served at that end.
    ClampsReadDeadline(End),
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
    /// The first Bind request of each gateway.
    first: HashMap<String, BindRequest>,
    /// Each memory a put stored, by key, and the keys a hide named.
    memories: HashMap<String, Memory>,
    hidden: HashSet<String>,
}

impl Broken {
    fn new(rule: Rule) -> Self {
        Self {
            inner: ScriptedProvider::new(),
            rule,
            revisions: HashMap::new(),
            first: HashMap::new(),
            memories: HashMap::new(),
            hidden: HashSet::new(),
        }
    }

    fn label(&self, label: Option<Label>) -> Option<Label> {
        match self.rule {
            Rule::FixedLabel => Some(Label::Inferred),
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
        self.first.clear();
        self.memories.clear();
        self.hidden.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        if self.rule == Rule::FindsHidden && matches!(statement, Statement::Hide { .. }) {
            return Ok(None);
        }
        let stored = self.inner.seed(statement)?;
        if let Some(Stored { key, revision }) = &stored {
            self.revisions
                .entry(key.clone())
                .or_default()
                .push(*revision);
        }
        match (statement, &stored) {
            (Statement::Put { memory, .. }, Some(Stored { key, .. })) => {
                self.memories.insert(key.clone(), memory.clone());
            }
            (Statement::Hide { key, .. }, _) => {
                self.hidden.insert(key.clone());
            }
            _ => {}
        }
        Ok(stored)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let mut sent = sent.clone();
        let asked = sent.request.workspace.clone();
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
        let mut answer = self.inner.find(gateway, &sent)?;
        if let FindBody::Found { results, .. } = &mut answer.body {
            for result in results {
                result.label = self.label(result.label);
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
        if self.rule == Rule::ReadsHidden
            && self.hidden.contains(&request.key)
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
                },
            };
            let (request_id, body) = (
                Some(request.request_id.clone()),
                ReadBody::Answered(outcome),
            );
            return Ok(ReadAnswer { request_id, body });
        }
        let mut answer = self.inner.read(gateway, &sent)?;
        match &mut answer.body {
            ReadBody::Answered(ReadOutcome::Content { provenance, .. }) => {
                provenance.label = self.label(provenance.label);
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
        (Rule::FindsHidden, "hide.json", 6, "\"kept\" is not found"),
        (
            Rule::ReadsHidden,
            "hide.json",
            9,
            "differs from the answer of",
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
        // No other case file holds a value out of its range, so a provider that clamps passes them all.
        if file == "out-of-range.json" {
            let others = report.cases.iter().filter(|case| case.name != name);
            assert!(
                others
                    .into_iter()
                    .all(|case| case.result == CaseResult::Pass),
                "{rule:?}"
            );
        }
    }
}
