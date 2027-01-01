// The README's two blocks at the tag contract-release-1, as they stand: the pinned build by `from_release`, first
// with no program between and then with the seat's client, `perl notes-client.pl filter`, through `ThroughProgram`.
use portable_conformance::{BuildProvider, fixtures_dir, run_dir};
use std::os::unix::fs::DirBuilderExt;

fn data_root() -> std::path::PathBuf {
    (0..1000)
        .map(|n| std::env::temp_dir().join(format!("contract-{}-{n}", std::process::id())))
        .find(|name| std::fs::DirBuilder::new().mode(0o700).create(name).is_ok())
        .expect("a data root in the temporary directory")
}

#[test]
fn the_pinned_build_at_the_interface_and_through_the_seats_client() {
    let fixtures = fixtures_dir();
    let repository = fixtures.ancestors().nth(3).unwrap();
    let out = std::env::var("REPORT_DIR").expect("set REPORT_DIR");

    let data = data_root();
    let mut provider = BuildProvider::from_release(repository, &data).unwrap();
    let report = run_dir(&mut provider, &fixtures, "no client between: the interface");
    provider.stop().unwrap();
    std::fs::remove_dir_all(&data).unwrap();
    let report = report.unwrap();
    std::fs::write(format!("{out}/r1-interface.json"), serde_json::to_string_pretty(&report).unwrap()).unwrap();
    println!("interface: passed {} cases {} not served {}", report.passed, report.cases.len(), report.not_served.len());

    let data = data_root();
    let provider = BuildProvider::from_release(repository, &data).unwrap();
    let program = vec!["perl".into(), std::env::var("SEAT_CLIENT").expect("set SEAT_CLIENT").into(), "filter".into()];
    let mut through = portable_conformance::ThroughProgram::new(provider, program, Vec::new(), data.clone());
    let report = run_dir(&mut through, &fixtures, "notes-client.pl of seat h501");
    let mut provider = through.into_inner().unwrap();
    provider.stop().unwrap();
    std::fs::remove_dir_all(&data).unwrap();
    let report = report.unwrap();
    std::fs::write(format!("{out}/r1-through.json"), serde_json::to_string_pretty(&report).unwrap()).unwrap();
    println!("through: passed {} cases {} not served {}", report.passed, report.cases.len(), report.not_served.len());
}
