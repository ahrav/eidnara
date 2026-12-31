//! Outside seat h392 (explore, fields; the source's statement O4.4), the prototype of a lane: each shared-case file of
//! the two directories and every variant of it that `outside_h392/mod.rs` makes run in one run on the scripted provider
//! that this crate's own tests run the directory on, and each variant has the result of its original. The variants are
//! made from the files at each run, so a new shared-case file is covered with no further line. This test runs with the
//! crate's tests; the same lane on a real build stands in `crates/daemon/tests/portable_build/outside_h392.rs`.
//!
//! What the lane holds is no expectation of its own: a change that the contract does not weigh (a file's own names, the
//! order of two independent neighbouring steps, a neighbour workspace and its records, a call sent once more, a gateway
//! bound again, a restart, the order of a list, a query's spaces) leaves a case's result as it is. It rejects a provider
//! that passes each file as written and answers by something the file happens to hold still: ten such providers stand in
//! `outside_h392_faults/fault.rs`, of which the files as written pass four in the release's directory.

#[allow(dead_code)]
#[path = "outside_h392/mod.rs"]
mod shared;

use portable_conformance::{
    CaseResult, ScriptedProvider, fixtures_dir, fixtures_version_2_dir, load_cases, run,
};

#[test]
fn each_shared_case_keeps_its_result_under_every_change_that_the_contract_does_not_weigh() {
    let release = shared::shared_cases(&fixtures_dir());
    let version_2 = shared::shared_cases(&fixtures_version_2_dir());
    assert!(!release.is_empty() && !version_2.is_empty());
    let runs = [
        ("release", release, ScriptedProvider::new()),
        (
            "version 2",
            version_2,
            ScriptedProvider::optional_operations().with_write(),
        ),
    ];
    for (name, cases, mut provider) in runs {
        let (turned, variants, seconds) = shared::turned(&mut provider, &cases, false);
        println!(
            "{name}: {variants} variants of {} files in {seconds:.2} s",
            cases.len()
        );
        assert!(variants >= 20 * cases.len(), "{name}: {variants} variants");
        assert_eq!(turned, Vec::<String>::new(), "{name}");
    }
}

/// The variant that sent the seat to the rule: `capture-by-tool-and-assistant.json` with its one Find sent once more and
/// the second answer held to the first by `equal_to` alone. The loader takes it, since it reads the two expectations as
/// one, and the scripted provider answers both Finds alike, with what it stored of the `result` that was taken under a
/// key that no put returned. Rejects a run that allows such a key to the Find that states `user_stated` alone, which
/// fails the second Find for the answer that the first one passed with.
#[test]
fn a_find_held_equal_to_one_that_counts_the_user_s_statements_takes_what_that_one_took() {
    let cases = load_cases(&fixtures_version_2_dir()).expect("the cases load");
    let opening = "the same words from a tool and from the assistant";
    let case = (cases.iter()).find(|case| case.name.starts_with(opening));
    let case = case.expect("the case");
    let again = shared::variant(case, shared::Change::StutterEqual).expect("a Find to send again");
    assert_eq!(again.steps.len(), case.steps.len() + 1);
    again.check().expect("the loader takes the variant");
    let mut provider = ScriptedProvider::optional_operations().with_write();
    let report = run(&mut provider, &[case.clone(), again], shared::HOST_REVISION);
    let results: Vec<&CaseResult> = report.cases.iter().map(|case| &case.result).collect();
    assert_eq!(results, [&CaseResult::Pass, &CaseResult::Pass]);
}
