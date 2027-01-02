//! Seat h620 (outside, explore, fields): the release cases through a client that was built at an earlier tag, in the
//! place of this crate's own example `client_filter`. The program's path comes from `H620_CLIENT` and the directory
//! for its named pipes from `H620_SCRATCH`; without `H620_CLIENT` the test runs nothing and passes. It is the body
//! of `the_release_cases_give_the_same_results_through_a_program_behind_far_ends_that_vary_their_lines` in
//! `through_program.rs` without the count of the filter's log, and it prints each variation's cases by itself.
#![cfg(unix)]

use std::path::PathBuf;

use portable_conformance::{
    CaseResult, ScriptedProvider, ThroughProgram, Variation, comparison, fixtures_dir, load_cases,
    run,
};

const HOST_REVISION: &str = "h620-filed-client";

#[test]
fn the_release_cases_through_a_client_built_at_an_earlier_tag() {
    let Some(program) = std::env::var_os("H620_CLIENT") else {
        eprintln!("H620_CLIENT names no program: nothing is run");
        return;
    };
    let scratch = std::env::var_os("H620_SCRATCH").expect("H620_SCRATCH names a directory");
    let scratch = PathBuf::from(scratch);
    std::fs::create_dir_all(&scratch).expect("the scratch directory stands");
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let at_interface = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    assert!(at_interface.passed, "the run at the interface passes");
    let differ = |vary: &[Variation]| {
        let (inner, program) = (ScriptedProvider::new(), vec![program.clone()]);
        let provider = ThroughProgram::new(inner, program, Vec::new(), scratch.clone());
        let through = run(&mut provider.varied(vary), &cases, HOST_REVISION);
        // The first case that fails through the program, with the step and the suite's own reason.
        let first = through.cases.iter().find_map(|case| match &case.result {
            CaseResult::Fail { step, reason } => {
                Some(format!("{} | step {step:?} | {reason}", case.name))
            }
            _ => None,
        });
        if let Some(first) = first {
            println!("H620 first failure under {vary:?}: {first}");
        }
        comparison(&at_interface, &through)
    };
    println!("H620 cases: {}", cases.len());
    let as_sent = differ(&[]);
    println!("H620 as sent: {} differ", as_sent.len());
    for case in &as_sent {
        println!("H620 as sent: {case}");
    }
    for one in Variation::ALL {
        let failed = differ(&[*one]);
        println!("H620 {one:?}: {} differ", failed.len());
        for case in &failed {
            println!("H620 {one:?}: {case}");
        }
    }
    let all = differ(Variation::ALL);
    println!("H620 all variations: {} differ", all.len());
    assert!(
        as_sent.is_empty() && all.is_empty(),
        "as sent {} cases differ, under all variations {}",
        as_sent.len(),
        all.len()
    );
}
