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

use portable_conformance::{ScriptedProvider, fixtures_dir, fixtures_version_2_dir};

#[test]
fn each_shared_case_keeps_its_result_under_every_change_that_the_contract_does_not_weigh() {
    let release = shared::shared_cases(&fixtures_dir());
    let version_2 = shared::shared_cases(&fixtures_version_2_dir());
    assert_eq!((release.len(), version_2.len()), (6, 5));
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
