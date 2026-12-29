//! The shared acceptance cases 2 (cross-harness correction) and 3 (replay versus fresh work) of the host system's text
//! on a real build: the case files of the conformance crate's `fixtures-shared-cases`, which state the provider's half
//! of each as far as a case file can, and what no case file states, a scan of the data root behind a transient input.

use std::path::PathBuf;

use portable_conformance::{
    Case, CaseResult, Needed, ScriptedProvider, Step, StoreState, fixtures_dir, load_cases, run,
    run_dir,
};
use portable_contract::{DEADLINE_MS, Operation};

use super::data_files::scan;
use super::{
    Build, HOST_REVISION, beyond_a_tool_call, cautioned_find, comparison, derived_find, example_of,
    sequences, through_a_program, through_client,
};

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
    let report =
        run_dir(&mut provider, &shared_cases_dir(), HOST_REVISION).expect("the case files load");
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
            ("shared case 2, the second harness's own correction", &write),
            (
                "shared case 3, a fresh run behind a restriction of the record's class",
                &cautioned_find()
            ),
        ]
    );
    let served =
        (report.cases.iter()).filter(|case| !matches!(case.result, CaseResult::NotServed { .. }));
    let failed: Vec<_> = served
        .clone()
        .filter(|case| case.result != CaseResult::Pass)
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(served.count(), 7);
    assert!(report.listed_but_not_served.is_empty() && report.passed);
}

/// The shared cases that hold no caution, hide, `reach`, `end` or `write` and no derived state, each as one sequence
/// of the generated lane's runner: the scripted provider and a real build answer every step alike in the case's own
/// names, a label and a provenance among them, where a case file holds each provider to its own expectations alone.
/// Each deadline is the contract's longest, since the scripted provider holds no request to one.
#[test]
fn the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build() {
    let cases = load_cases(&shared_cases_dir()).expect("the case files load");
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
            "shared case 2, in a repository",
            "shared case 2, outside a repository",
            "shared case 3, a fresh run behind a restriction of the record",
            "shared case 3, replay and fresh work",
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
    let cases = load_cases(&shared_cases_dir()).expect("the case files load");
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

/// The shared cases whose Binds offer version 1 alone, through the contract crate's client on a real build, the
/// transport that a host links and that carries no later version yet: each case has the result of the run at the
/// interface, no step leaves its route, and the client answers no step with its own `unavailable` but, at most, the
/// two calls that the replay's file sends behind the loss of the store on a gateway that was bound ahead of it.
#[test]
fn the_shared_cases_of_version_1_give_the_same_results_through_the_contract_s_client() {
    let of_version_1 = |case: &Case| {
        (case.steps.iter()).all(|step| !matches!(step, Step::Bind(bind) if bind.versions != [1]))
    };
    let cases: Vec<Case> = (load_cases(&shared_cases_dir()).expect("the case files load"))
        .into_iter()
        .filter(of_version_1)
        .collect();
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
/// the program's log holds one word for each Find and Read of the cases that are served. The replay's file stays out
/// for its Bind that is expected refused, and the files of version 2 for their Binds.
#[test]
fn the_shared_cases_a_tool_call_carries_give_the_same_results_through_the_tool_mode() {
    let carried = |case: &Case| {
        beyond_a_tool_call(case).is_none()
            && (case.steps.iter())
                .all(|step| !matches!(step, Step::Bind(bind) if bind.versions != [1]))
    };
    let cases: Vec<Case> = (load_cases(&shared_cases_dir()).expect("the case files load"))
        .into_iter()
        .filter(carried)
        .collect();
    let names: Vec<&str> = cases.iter().map(|case| head(&case.name)).collect();
    assert_eq!(
        names,
        [
            "shared case 2, a delayed search",
            "shared case 2, in a repository, the principal's limit",
            "shared case 2, outside a repository",
            "shared case 3, a fresh run behind a restriction of the record's class",
            "shared case 3, a fresh run behind a restriction of the record",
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
    assert_eq!(served(&through), [false, true, true, false, true]);
    let asked = (cases.iter().zip(served(&through)))
        .filter(|(_, passed)| *passed)
        .flat_map(|(case, _)| &case.steps)
        .filter(|step| matches!(step, Step::Find(_) | Step::Read(_)))
        .count();
    assert_eq!(calls, "call\n".repeat(asked), "one call for each step");
    println!(
        "{asked} Finds and Reads of three shared cases went through the tool mode as tool calls"
    );
}
