// The README block of a second repository on the pinned build, typed as written (default branch at 33bded449b).
#[test]
fn the_readme_block_with_the_count_of_the_tip() {
    use portable_conformance::{BuildProvider, fixtures_dir, run_dir};
    use std::os::unix::fs::DirBuilderExt;
    
    // The data root is new for each call: the first of these names that the call itself can make, with mode 0700.
    let data = (0..1000)
        .map(|n| std::env::temp_dir().join(format!("contract-{}-{n}", std::process::id())))
        .find(|name| std::fs::DirBuilder::new().mode(0o700).create(name).is_ok())
        .expect("a data root in the temporary directory");
    let fixtures = fixtures_dir();
    let repository = fixtures.ancestors().nth(3).unwrap(); // the checkout that cargo made for the git dependency
    let mut provider = BuildProvider::from_release(repository, &data).unwrap();
    let report = run_dir(&mut provider, &fixtures, "the revision of your host");
    provider.stop().unwrap(); // a daemon that did not stop keeps its data root
    std::fs::remove_dir_all(&data).unwrap();
    let report = report.unwrap();
    std::fs::write("portable-report.json", serde_json::to_string_pretty(&report).unwrap()).unwrap();
    assert!(report.passed, "{:#?}", report.cases);
    assert_eq!(report.not_served.len(), 12, "{:#?}", report.not_served); // a passing report can leave more cases not served
}
