//! Prototype of an outside seat: which faults of a client the release case files catch when the suite runs
//! through that client, on the scripted provider. The test prints one row for each fault, with the files of the
//! cases that catch it, and holds the faults that no release case catches.

mod faulty;

use faulty::{FAULTS, Fault, Verdict, files, through};
use portable_conformance::{ScriptedProvider, fixtures_dir, load_cases, run};

#[test]
fn the_release_cases_catch_all_but_the_listed_faults_of_a_client_on_the_scripted_provider() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let files = files();
    let at_interface = run(
        &mut ScriptedProvider::new(),
        &cases,
        "client-faults-prototype",
    );
    assert!(at_interface.passed);
    let (mut uncaught, mut passing) = (Vec::new(), Vec::new());
    for fault in FAULTS {
        let (report, _) = through(ScriptedProvider::new(), fault, &cases);
        let verdict = Verdict::of(&at_interface, &report, &files);
        println!("{}", verdict.row(fault));
        if !verdict.caught() {
            uncaught.push(fault);
        }
        if verdict.run_passes {
            passing.push(fault);
        }
    }
    println!(
        "{} faults: no case catches {}, and the suite's own word passes the run of {}",
        FAULTS.len(),
        uncaught.len(),
        passing.len()
    );
    // No case's result differs from the run at the interface under these four.
    let expected = [
        Fault::BindNamesAFixedHostSession,
        Fault::FindDropsTheLabels,
        Fault::ReadReadsARefusalAsUnavailable,
        Fault::ReadDropsTheLabel,
    ];
    assert_eq!(uncaught, expected);
    // The run passes under one more: a client that drops Bind's capabilities leaves 28 cases not served.
    let mut expected = expected.to_vec();
    expected.insert(1, Fault::BindDropsTheCapabilities);
    assert_eq!(passing, expected);
}
