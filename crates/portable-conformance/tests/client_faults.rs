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

/// A case of the prototype's own with typed values out of their ranges, which the release set does not hold. At
/// the interface the provider refuses its six out-of-range steps; through a client the client refuses them itself
/// and writes nothing, so there the steps hold the client to its rule and say nothing of the provider. The case
/// catches the one fault in reading a Read's refusal, which no release case catches.
#[test]
fn a_case_with_values_out_of_range_is_refused_by_the_client_itself_and_catches_a_misread_read_refusal()
 {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/out-of-range");
    let cases = load_cases(&dir).expect("the case loads");
    let at_interface = run(
        &mut ScriptedProvider::new(),
        &cases,
        "client-faults-prototype",
    );
    assert!(at_interface.passed, "{at_interface:?}");
    let mut provider: portable_conformance::ThroughClient<ScriptedProvider> =
        portable_conformance::ThroughClient::new(
            ScriptedProvider::new(),
            portable_contract::Client::new,
        );
    let with_client = run(&mut provider, &cases, "client-faults-prototype");
    let routes = provider.routes();
    assert!(with_client.passed, "{with_client:?}");
    assert_eq!((routes.sent, routes.refused, routes.raw), (3, 6, 0));
    assert_eq!(routes.left, Vec::<String>::new());
    let (misread, _) = through(
        ScriptedProvider::new(),
        Fault::ReadReadsARefusalAsUnavailable,
        &cases,
    );
    assert!(!misread.passed, "the case catches the misread refusal");
}
