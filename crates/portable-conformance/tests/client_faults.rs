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
        .map(|&fault| (fault, through(ScriptedProvider::new(), fault, &cases, 0).0))
        .collect();
    let (uncaught, passing) = lists(&at_interface, &reports);
    let expected = [
        // Each case observes identical contract answers for its bound host session and a fixed host session.
        Fault::BindNamesAFixedHostSession,
    ];
    assert_eq!(uncaught, expected, "the faults no case catches");
    // The case with values out of range is one that catches a client that reads a Read's refusal as unavailable.
    let catching = faulty::caught_by(
        &at_interface,
        &reports,
        Fault::ReadReadsARefusalAsUnavailable,
    );
    assert!(
        catching.contains(&faulty::case_name("out-of-range.json")),
        "{catching:?}"
    );
    // The suite's own word passes the run under one more, which the comparison alone catches: a client that drops
    // Bind's capabilities leaves every case that needs one not served, and a case not served passes the run.
    let expected = [
        Fault::BindNamesAFixedHostSession,
        Fault::BindDropsTheCapabilities,
    ];
    assert_eq!(passing, expected, "the faults under which the run passes");
}
