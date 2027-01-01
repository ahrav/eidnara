//! The block of the README at the tag `contract-release-1`, and the same through a client's program, which the tag's
//! README names in one sentence ("a client of yours runs through `ThroughClient` or `ThroughProgram`").
use portable_conformance::{BuildProvider, ThroughProgram, Variation, fixtures_dir, run_dir};
use std::os::unix::fs::DirBuilderExt;

fn through(varied: bool, tail: &str) {
    let data = std::env::temp_dir().join(format!("contract-{}-{tail}", std::process::id())); // new for each run
    std::fs::DirBuilder::new().mode(0o700).create(&data).unwrap();
    let fixtures = fixtures_dir();
    let repository = fixtures.ancestors().nth(3).unwrap(); // the checkout cargo made
    let provider = BuildProvider::from_release(repository, &data).unwrap();
    let program = vec!["bun".into(), "run".into(), env!("H569_FILTER").into()];
    let mut through = ThroughProgram::new(provider, program, Vec::new(), data.clone());
    if varied {
        through = through.varied(&Variation::ALL);
    }
    let report = run_dir(&mut through, &fixtures, "h569").unwrap();
    let mut provider = through.into_inner().unwrap();
    provider.stop().unwrap();
    std::fs::remove_dir_all(&data).unwrap();
    let failed: Vec<_> = report.cases.iter().filter(|case| format!("{case:?}").contains("Fail")).collect();
    println!("varied={varied} passed={} cases={} not_served={} failed={}", report.passed, report.cases.len(), report.not_served.len(), failed.len());
    assert!(report.passed, "{failed:#?}");
    assert_eq!(report.not_served.len(), 6);
}

#[test]
fn the_block_through_a_program() {
    through(false, "a");
}

#[test]
fn the_block_through_a_program_varied() {
    through(true, "b");
}
