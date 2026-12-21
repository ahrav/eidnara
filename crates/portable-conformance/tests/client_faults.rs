//! The planted faults of a client on the scripted provider: the release set runs through each, and the comparison
//! with the run at the interface names the faults the set catches.

mod faulty;

use faulty::{FAULTS, Fault, HOST_REVISION, lists, through};
use portable_conformance::{ScriptedProvider, fixtures_dir, load_cases, run};

#[test]
fn the_release_set_catches_all_but_the_listed_faults_of_a_client_on_the_scripted_provider() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let at_interface = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    assert!(at_interface.passed);
    let reports: Vec<_> = (FAULTS.iter())
        .map(|&fault| (fault, through(ScriptedProvider::new(), fault, &cases).0))
        .collect();
    let (uncaught, passing) = lists(&at_interface, &reports);
    let expected = [
        // Every case binds under one host session, and no answer of the contract carries it back.
        Fault::BindNamesAFixedHostSession,
        // No memory of the set holds a label until issue 1387's cases land, so a dropped label changes no result.
        Fault::FindDropsTheLabels,
        // Every refused Read of the set is a raw line, which no client writes; the case with values out of range
        // catches it.
        Fault::ReadReadsARefusalAsUnavailable,
        // As for Find: no memory of the set holds a label.
        Fault::ReadDropsTheLabel,
    ];
    assert_eq!(uncaught, expected, "the faults no case catches");
    // The suite's own word passes the run under one more, which the comparison alone catches: a client that drops
    // Bind's capabilities leaves every case that needs one not served, and a case not served passes the run.
    let mut expected = expected.to_vec();
    expected.insert(1, Fault::BindDropsTheCapabilities);
    assert_eq!(passing, expected, "the faults under which the run passes");
}
