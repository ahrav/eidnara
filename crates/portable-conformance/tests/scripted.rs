//! The case files of the release against the scripted provider: every case passes, the `stale` cases alone go
//! unserved on a provider that does not list the derived source, and the files reach every outcome word, gap and
//! refusal that a case can build; and a case of a bound no release case holds. Direct tests through the provider
//! interface show what a case file cannot send or state. A case file cannot send a request with an empty request id
//! or the handle of a binding that was closed, and it runs on one store. It cannot state the capability list, the
//! served versions, a handle's width, the values of a key or a revision, or an answer held against the answer of a
//! second store. The text fields at and past their bound of 512 KiB are built here rather than written out in a
//! file.

use std::collections::HashSet;

use portable_conformance::{
    BindExpect, Case, CaseResult, DERIVED_SOURCE, FindExpect, Memory, Needed, NotServed, Provider,
    ReadWord, Report, ScriptedProvider, Sent, Statement, Step, StoreState, Stored, fixtures_dir,
    load_cases, run_dir,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Capability, Coverage, FindAnswer, FindBody, FindRequest,
    FindResult, Freshness, Gap, MAX_LINEAGE_BYTES, MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES,
    MemoryContent, Operation, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal,
    SourceReport, query_terms,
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
fn without_the_derived_source_the_stale_cases_alone_go_unserved_and_the_rest_pass() {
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
    let unserved: Vec<NotServed> = (report.cases.iter())
        .filter(|case| stale.contains(&case.name))
        .map(|case| NotServed {
            case: case.name.clone(),
            capability: derived_find(),
        })
        .collect();
    assert_eq!(report.not_served, unserved);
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
    let workspace = Statement::Workspace {
        workspace: "c".into(),
        directory: None,
        existing_project: false,
        resolves: true,
    };
    assert_eq!(provider.seed(&workspace), Ok(None));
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
    let mut narrow = ScriptedProvider::without_derived_source();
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
