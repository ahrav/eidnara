//! Prototype of an outside seat: the release case files on the scripted provider through a client that is a
//! program, the example `client_filter`, which `ThroughProgram` starts once for each gateway a case names.
#![cfg(unix)]

use std::path::PathBuf;
use std::process::Command;

use portable_conformance::{
    Routes, ScriptedProvider, ThroughProgram, comparison, fixtures_dir, load_cases, run,
};

/// This crate's example `client_filter`, built here, since a test run builds no example by itself.
fn client_filter() -> PathBuf {
    let output = Command::new(env!("CARGO"))
        .args(["build", "--locked", "-p", "portable-conformance"])
        .args(["--example", "client_filter", "--message-format=json"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo runs");
    assert!(output.status.success(), "{output:?}");
    let printed = String::from_utf8(output.stdout).expect("UTF-8 messages");
    (printed.lines())
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|message| {
            message["reason"] == "compiler-artifact" && message["target"]["name"] == "client_filter"
        })
        .and_then(|message| message["executable"].as_str().map(PathBuf::from))
        .expect("cargo names the filter's executable")
}

#[test]
fn the_release_cases_give_the_same_results_through_a_client_that_is_a_program_on_the_scripted_provider()
 {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let at_interface = run(
        &mut ScriptedProvider::new(),
        &cases,
        "through-program-prototype",
    );
    assert!(at_interface.passed, "the direct run passes");
    let scratch = std::env::temp_dir().join(format!("through-program-{}", std::process::id()));
    std::fs::create_dir(&scratch).expect("a scratch directory");
    let log = scratch.join("filter.log");
    let mut provider = ThroughProgram::new(
        ScriptedProvider::new(),
        vec![client_filter().into_os_string()],
        vec![("CLIENT_FILTER_LOG".into(), log.clone().into_os_string())],
        scratch.clone(),
    );
    let began = std::time::Instant::now();
    let through = run(&mut provider, &cases, "through-program-prototype");
    let took = began.elapsed();
    drop(provider);
    let (text, differ) = comparison(&at_interface, &through, &Routes::default());
    let words = std::fs::read_to_string(&log).expect("the filter's log");
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    let count = |word: &str| words.lines().filter(|line| *line == word).count();
    let (client, itself, unavailable) = (count("client"), count("itself"), count("unavailable"));
    println!(
        "{text}\nthe program's lines: {client} through its client, {itself} refused by the program itself, {unavailable} answered by the client's own unavailable; the 29 cases ran in {:.2} s",
        took.as_secs_f64()
    );
    assert_eq!(differ, Vec::<String>::new(), "cases whose results differ");
    // The release set's 282 steps: the 14 lines with a member the contract does not define never reach the provider.
    assert_eq!((client, itself, unavailable), (268, 14, 0));
}
