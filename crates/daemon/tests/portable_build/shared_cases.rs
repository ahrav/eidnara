//! The shared acceptance cases 2 (cross-harness correction) and 3 (replay versus fresh work) of the host system's text
//! on a real build: the case files of the conformance crate's `fixtures-shared-cases` and
//! `fixtures-shared-cases-version-2`, which state the provider's half
//! of each as far as a case file can, and what no case file states, a scan of the data root behind a transient input.

use std::path::PathBuf;

use portable_conformance::{
    BuildProvider, Case, CaseResult, Memory, Needed, Provider as _, ScriptedProvider, Statement,
    Step, StoreState, fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindBody, BindRequest, Coverage, DEADLINE_MS, FindBody, FindRequest, Freshness, MemoryContent,
    Operation, ReadBody, ReadOutcome, ReadRequest,
};

use super::data_files::scan;
use super::{
    Build, HOST_REVISION, beyond_a_tool_call, cautioned_find, comparison, derived_find, example_of,
    sent, sequences, through_a_program, through_client,
};

/// The shared cases of both directories in one run's order: those whose Binds offer version 1 alone, then those of
/// version 2.
fn shared_cases() -> Vec<Case> {
    let mut cases = load_cases(&shared_cases_dir()).expect("the case files load");
    let of_version_2 = fixtures_dir().join("../fixtures-shared-cases-version-2");
    cases.extend(load_cases(&of_version_2).expect("the case files of version 2 load"));
    cases
}

/// The directory of the shared cases whose Binds offer version 1 alone.
fn shared_cases_dir() -> PathBuf {
    fixtures_dir().join("../fixtures-shared-cases")
}

/// The head of a shared case's name, which names its case and its setting.
fn head(name: &str) -> &str {
    name.split(':').next().unwrap_or_default()
}

/// The build serves and passes each shared case but three. The delayed search needs a source served from derived
/// state, the second harness's own correction needs `write` on `memory`, and the hidden record needs Find on the
/// cautioned source. Named here by the heads of their names, they are the report's whole not-served list.
#[test]
fn every_shared_case_passes_on_a_real_build_but_the_three_it_does_not_serve() {
    let build = Build::new();
    let mut provider = build.provider();
    let report = run(&mut provider, &shared_cases(), HOST_REVISION);
    provider
        .stop()
        .expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    let not_served: Vec<(&str, &Needed)> = (report.not_served.iter())
        .map(|case| (head(&case.case), &case.capability))
        .collect();
    let write = Needed {
        source: "memory".to_owned(),
        operation: Operation::Write,
    };
    assert_eq!(
        not_served,
        [
            ("shared case 2, a delayed search", &derived_find()),
            (
                "shared case 3, a fresh run behind a restriction of the record's class",
                &cautioned_find()
            ),
            ("shared case 2, the second harness's own correction", &write),
        ]
    );
    let served =
        (report.cases.iter()).filter(|case| !matches!(case.result, CaseResult::NotServed { .. }));
    let failed: Vec<_> = served
        .clone()
        .filter(|case| case.result != CaseResult::Pass)
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(served.count(), 8);
    assert!(report.listed_but_not_served.is_empty() && report.passed);
}

/// The shared cases that hold no caution, hide, `reach`, `end` or `write` and no derived state, each as one sequence
/// of the generated lane's runner: the scripted provider and a real build answer every step alike in the case's own
/// names, a label and a provenance among them, where a case file holds each provider to its own expectations alone.
/// Each deadline is the contract's longest, since the scripted provider holds no request to one.
#[test]
fn the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build() {
    let cases = shared_cases();
    let compared = |case: &&Case| {
        (case.steps.iter()).all(|step| {
            !matches!(
                step,
                Step::Caution(_)
                    | Step::Hide(_)
                    | Step::Reach(_)
                    | Step::End(_)
                    | Step::Write(_)
                    | Step::Store(StoreState::Behind { .. })
            )
        })
    };
    let build = Build::new();
    let mut real = build.provider();
    let (mut names, mut steps_compared) = (Vec::new(), 0);
    for (at, case) in cases.iter().filter(compared).enumerate() {
        let mut steps = case.steps.clone();
        for step in &mut steps {
            match step {
                Step::Find(find) => find.deadline_ms = DEADLINE_MS.1,
                Step::Read(read) => read.deadline_ms = DEADLINE_MS.1,
                _ => {}
            }
        }
        let sequence = sequences::Sequence {
            scan_bound: case.scan_bound,
            steps,
            unmasked: sequences::Unmasked::default(),
        };
        let mut scripted = ScriptedProvider::both_versions();
        let seed = 1_000_000 + at as u64;
        match sequences::run(seed, &sequence, &mut scripted, &mut real) {
            Ok((agreed, _)) => steps_compared += agreed.len(),
            Err(difference) => panic!("{}\n{difference}", case.name),
        }
        names.push(head(&case.name));
    }
    real.stop()
        .expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    println!(
        "{steps_compared} steps of {} shared cases answered alike",
        names.len()
    );
    assert_eq!(
        names,
        [
            "shared case 2, in a repository, the principal's limit",
            "shared case 2, outside a repository",
            "shared case 3, a fresh run behind a restriction of the record",
            "shared case 3, replay and fresh work",
            "shared case 2, in a repository under a scan bound",
            "shared case 2, in a repository",
            "shared case 3, a transient input",
        ]
    );
}

/// Shared case 3's transient input on real processes, where a case file can state no scan: the case's file passes on
/// a real build, and once the daemon is stopped no file under the data root holds the made-up word of the candidates'
/// fields and of the Finds' queries, nor a digest of a candidate's field or key or of a query. The control is the
/// made-up word of the memory that the same case seeds, which the store keeps.
#[test]
fn the_transient_input_of_shared_case_3_stands_in_no_file_of_the_data_root() {
    const TRANSIENT: &str = "heliograph";
    const DURABLE: &str = "quillwort";
    let cases = shared_cases();
    let case = (cases.into_iter())
        .find(|case| head(&case.name) == "shared case 3, a transient input")
        .expect("the case of the transient input");
    let mut sent: Vec<&str> = Vec::new();
    for step in &case.steps {
        if let Step::Find(find) = step {
            sent.push(&find.query);
            for candidate in find.candidates.iter().flatten() {
                sent.push(&candidate.key);
                sent.extend(candidate.fields.iter().map(String::as_str));
            }
        }
    }
    assert!(
        sent.iter().filter(|text| text.contains(TRANSIENT)).count() >= 4,
        "the case's queries and candidates hold the made-up word"
    );
    let build = Build::new();
    let mut provider = build.provider();
    let report = run(&mut provider, std::slice::from_ref(&case), HOST_REVISION);
    provider.stop().expect("the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    assert!(report.passed, "{report:#?}");
    let root = build.data_root();
    assert_eq!(scan(&root, TRANSIENT, &sent), Vec::<String>::new());
    let kept = scan(&root, DURABLE, &[]);
    assert!(
        kept.iter().any(|place| place.contains("kernel.sqlite")),
        "{kept:?}"
    );
}

/// The shared cases whose Binds offer version 1 alone, the whole of their directory, through the contract crate's
/// client on a real build, the transport that a host links and that carries no later version yet: each case has the
/// result of the run at the interface, no step leaves its route, and the client answers no step with its own
/// `unavailable` but, at most, the two calls that the replay's file sends behind the loss of the store on a gateway
/// that was bound ahead of it.
#[test]
fn the_shared_cases_of_version_1_give_the_same_results_through_the_contract_s_client() {
    let cases = load_cases(&shared_cases_dir()).expect("the case files load");
    let build = Build::new();
    let mut provider = build.provider();
    let direct = run(&mut provider, &cases, HOST_REVISION);
    provider.stop().expect("the daemon stops");
    let (through, routes) = through_client(&cases);
    assert!(direct.passed && through.passed, "{through:#?}");
    assert_eq!(comparison(&direct, &through), Vec::<String>::new());
    let results = |report: &portable_conformance::Report| -> Vec<bool> {
        (report.cases.iter())
            .map(|case| case.result == CaseResult::Pass)
            .collect()
    };
    // The delayed search and the hidden record are not served, in both runs.
    assert_eq!(results(&direct), [false, true, true, false, true, true]);
    assert_eq!(results(&through), results(&direct));
    assert_eq!(routes.left, Vec::<String>::new());
    assert!(routes.unavailable <= 2, "{}", routes.unavailable);
    println!(
        "{} steps sent through the client, {} refused by it, {} raw, {} answered by its own unavailable",
        routes.sent, routes.refused, routes.raw, routes.unavailable
    );
}

/// The shared cases that a tool call can carry, through the tool mode on a real build, as a harness with tool access
/// alone reaches a record: the example `tool_caller` stands in each gateway's place, starts `gateway --tools` with the
/// case's Bind and sends each Find and Read as one tool call. Each case has the result of the run at the interface, and
/// the program's log holds one word for each Find and Read of the cases that are served, the case in a repository
/// under version 2 among them. The replay's file stays out for its Bind that is expected refused, the transient input
/// for its candidates, and each file with a `reach`, an `end` or a `write`, which no tool call sends.
#[test]
fn the_shared_cases_a_tool_call_carries_give_the_same_results_through_the_tool_mode() {
    let carried = |case: &Case| {
        beyond_a_tool_call(case).is_none()
            && (case.steps.iter())
                .all(|step| !matches!(step, Step::Reach(_) | Step::End(_) | Step::Write(_)))
    };
    let cases: Vec<Case> = shared_cases().into_iter().filter(carried).collect();
    let names: Vec<&str> = cases.iter().map(|case| head(&case.name)).collect();
    assert_eq!(
        names,
        [
            "shared case 2, a delayed search",
            "shared case 2, in a repository, the principal's limit",
            "shared case 2, outside a repository",
            "shared case 3, a fresh run behind a restriction of the record's class",
            "shared case 3, a fresh run behind a restriction of the record",
            "shared case 2, in a repository under a scan bound",
            "shared case 2, in a repository",
        ]
    );
    let build = Build::new();
    let mut provider = build.provider();
    let direct = run(&mut provider, &cases, HOST_REVISION);
    provider.stop().expect("the daemon stops");
    let program = example_of(&["--workspace", "--all-features"], "tool_caller");
    let (through, calls) = through_a_program(&program, "TOOL_CALLER_LOG", &cases);
    assert!(direct.passed && through.passed, "{through:#?}");
    assert_eq!(comparison(&direct, &through), Vec::<String>::new());
    let served = |report: &portable_conformance::Report| -> Vec<bool> {
        (report.cases.iter())
            .map(|case| case.result == CaseResult::Pass)
            .collect()
    };
    assert_eq!(
        served(&through),
        [false, true, true, false, true, true, true]
    );
    let asked = (cases.iter().zip(served(&through)))
        .filter(|(_, passed)| *passed)
        .flat_map(|(case, _)| &case.steps)
        .filter(|step| matches!(step, Step::Find(_) | Step::Read(_)))
        .count();
    assert_eq!(calls, "call\n".repeat(asked), "one call for each step");
    println!(
        "{asked} Finds and Reads of five shared cases went through the tool mode as tool calls"
    );
}

/// Shared case 2 outside a repository for a host that maps its directory, which no case file states at the tip, since
/// the real-build provider makes a `.git` entry in each directory that a workspace statement names: here the test
/// makes the directories itself, with no such entry, and states each workspace as one that does not resolve, so the
/// provider makes nothing. The directory is then its own project. The holder of the first pair reads `changed` behind
/// a correction; a different user that maps the same directory finds and reads the record, as in a repository; and a
/// binding one level below, which inside a repository reaches the repository's project, reaches a project of its own:
/// it finds nothing and reads the held pair as an unwritten key. The test's premise is this host's: where a directory
/// above the provider's root holds a `.git` entry, nothing under that root is outside a repository, and the test says
/// so and fails ahead of its first Bind.
#[test]
fn a_mapped_directory_with_no_repository_entry_is_a_project_of_its_own() {
    let build = Build::new();
    let mut provider = build.provider();
    let root = provider.open(None).expect("the build starts").root;
    let above =
        (std::path::Path::new(&root).ancestors()).find(|directory| directory.join(".git").exists());
    assert_eq!(
        above, None,
        "a directory above the provider's root holds a `.git` entry"
    );
    let plain = format!("{root}/plain");
    let below = format!("{plain}/below");
    std::fs::create_dir_all(&below).expect("two directories with no repository entry");
    for (workspace, directory) in [
        ("shared-authorized", &plain),
        ("shared-different", &plain),
        ("shared-below", &below),
    ] {
        let stated = Statement::Workspace {
            workspace: workspace.to_owned(),
            directory: Some(directory.clone()),
            existing_project: true,
            resolves: false,
        };
        provider.seed(&stated).expect("the workspace is stated");
    }
    let memory = Memory {
        content: MemoryContent {
            category: "DECISION".to_owned(),
            summary: "Use template A".to_owned(),
            rationale: "the authorized user recorded the first choice".to_owned(),
        },
        writer: "user".to_owned(),
        lineage: "template".to_owned(),
        author: None,
        own: false,
    };
    let put = Statement::Put {
        workspace: "shared-authorized".to_owned(),
        memory,
    };
    let first = (provider.seed(&put).expect("the put is seeded")).expect("a pair");
    assert!(!std::path::Path::new(&plain).join(".git").exists());

    let mut requests = 0;
    let mut id = || {
        requests += 1;
        format!("shared-{requests}")
    };
    let mut bind = |provider: &mut BuildProvider, gateway: &str, workspace: &str, at: &str| {
        let request = BindRequest {
            request_id: id(),
            versions: vec![1],
            workspace: workspace.to_owned(),
            principal: format!("{gateway}-user"),
            host_session: "session".to_owned(),
            sources: vec!["memory".to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: Some(at.to_owned()),
            existing_project: true,
        };
        match provider.bind(gateway, &sent(request)).expect("a Bind").body {
            BindBody::Bound { handle, .. } => handle,
            BindBody::Refused { refusal, .. } => panic!("{gateway} is refused: {refusal:?}"),
        }
    };
    let host = bind(&mut provider, "host", "shared-authorized", &plain);
    let other = bind(&mut provider, "other", "shared-different", &plain);
    let lower = bind(&mut provider, "lower", "shared-below", &below);
    let found = |provider: &mut BuildProvider, gateway: &str, handle: &str| {
        let request = FindRequest {
            request_id: format!("find-{gateway}"),
            handle: handle.to_owned(),
            query: "template".to_owned(),
            sources: vec!["memory".to_owned()],
            limit: 5,
            deadline_ms: DEADLINE_MS.1,
            candidates: None,
        };
        match provider.find(gateway, &sent(request)).expect("a Find").body {
            FindBody::Found { results, sources } => {
                let pairs: Vec<(String, u64)> = (results.into_iter())
                    .map(|result| (result.key, result.revision))
                    .collect();
                (pairs, sources[0].coverage)
            }
            FindBody::Refused { refusal } => panic!("{gateway}'s Find is refused: {refusal:?}"),
        }
    };
    let complete = Coverage::Complete {
        freshness: Freshness::Current,
    };
    let held = vec![(first.key.clone(), first.revision)];
    assert_eq!(
        found(&mut provider, "host", &host),
        (held.clone(), complete)
    );
    assert_eq!(found(&mut provider, "other", &other), (held, complete));
    assert_eq!(
        found(&mut provider, "lower", &lower),
        (Vec::new(), complete)
    );

    let correct = Statement::Correct {
        key: first.key.clone(),
        revision: first.revision,
        summary: "Use template B".to_owned(),
        rationale: "a second harness recorded the correction".to_owned(),
    };
    let second = (provider.seed(&correct).expect("the correction is seeded")).expect("a pair");
    let read = |provider: &mut BuildProvider, gateway: &str, handle: &str, revision: u64| {
        let request = ReadRequest {
            request_id: format!("read-{gateway}-{revision}"),
            handle: handle.to_owned(),
            source: "memory".to_owned(),
            key: first.key.clone(),
            revision,
            deadline_ms: DEADLINE_MS.1,
        };
        match provider.read(gateway, &sent(request)).expect("a Read").body {
            ReadBody::Answered(outcome) => outcome,
            ReadBody::Refused { refusal } => panic!("{gateway}'s Read is refused: {refusal:?}"),
        }
    };
    let changed = ReadOutcome::Changed {
        key: second.key.clone(),
        revision: second.revision,
    };
    assert_eq!(second.key, first.key);
    assert_eq!(read(&mut provider, "host", &host, first.revision), changed);
    assert_eq!(
        read(&mut provider, "other", &other, first.revision),
        changed
    );
    for (gateway, handle) in [("host", &host), ("other", &other)] {
        match read(&mut provider, gateway, handle, second.revision) {
            ReadOutcome::Content { content, .. } => assert_eq!(content.summary, "Use template B"),
            outcome => panic!("{gateway} reads {outcome:?} at the pair that changed names"),
        }
    }
    for revision in [first.revision, second.revision] {
        let outcome = read(&mut provider, "lower", &lower, revision);
        assert_eq!(outcome, ReadOutcome::Missing, "one level below");
    }
    provider
        .stop()
        .expect("the gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
}
