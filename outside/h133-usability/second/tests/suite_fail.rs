// The README's block under "A second repository takes both crates at the release's tag", wrapped in a test.
#[test]
fn the_readmes_block_with_one_case_that_fails() {
    use portable_conformance::{BuildProvider, fixtures_dir, run_dir};
    use std::os::unix::fs::DirBuilderExt;

    let data = std::env::temp_dir().join(format!("contract-{}", std::process::id())); // new for each run
    std::fs::DirBuilder::new().mode(0o700).create(&data).unwrap();
    let fixtures = fixtures_dir();
    let cases = std::path::PathBuf::from(std::env::var("CASES").unwrap()); // one case that fails
    let repository = fixtures.ancestors().nth(3).unwrap(); // the checkout cargo made
    let mut provider = BuildProvider::from_release(repository, &data).unwrap();
    let report = run_dir(&mut provider, &cases, "the revision of your host").unwrap();
    std::fs::write(std::env::var("REPORT_OUT").unwrap(), format!("{:#?}", report)).unwrap();
    assert!(report.passed, "{:#?}", report.cases);
    provider.stop().unwrap();
    std::fs::remove_dir_all(&data).unwrap();
}
