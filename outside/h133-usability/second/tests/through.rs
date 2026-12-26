// The release's case files, run through a client that is a program (the TypeScript filter), over the pinned build.
// Written from the README's block for a second repository and the rustdoc of `ThroughProgram`.
#[test]
fn the_release_suite_passes_through_the_typescript_client() {
    use portable_conformance::{BuildProvider, ThroughProgram, fixtures_dir, run_dir};
    use std::os::unix::fs::DirBuilderExt;

    let base = std::env::temp_dir().join(format!("through-{}", std::process::id())); // new for each run
    let data = base.join("data");
    let scratch = base.join("pipes");
    for dir in [&base, &data, &scratch] {
        std::fs::DirBuilder::new().mode(0o700).create(dir).unwrap();
    }
    let fixtures = fixtures_dir();
    let repository = fixtures.ancestors().nth(3).unwrap(); // the checkout cargo made
    let provider = BuildProvider::from_release(repository, &data).unwrap();
    let filter = std::env::var("FILTER").expect("FILTER names filter.ts");
    let program = vec!["bun".into(), "run".into(), filter.into()];
    let mut through = ThroughProgram::new(provider, program, Vec::new(), scratch);
    let report = run_dir(&mut through, &fixtures, "h133 filter.ts").unwrap();
    std::fs::write(std::env::var("REPORT_OUT").unwrap(), format!("{:#?}", report)).unwrap();
    let mut provider = through.into_inner().unwrap();
    provider.stop().unwrap();
    std::fs::remove_dir_all(&base).unwrap();
    assert!(report.passed, "{:#?}", report.cases);
}
