// The release's case files through the TypeScript client over the crate's scripted provider, which serves all 37
// (the `stale` cases, a stated caution and a hidden memory among them), plain and under every variation.
// Written from the rustdoc of the crate's front page ("a client is asked for both runs") and of `ScriptedProvider`.
fn run(vary: &[portable_conformance::Variation], out: &str) {
    use portable_conformance::{ScriptedProvider, ThroughProgram, fixtures_dir, run_dir};
    use std::os::unix::fs::DirBuilderExt;

    let scratch = std::env::temp_dir().join(format!("scripted-{}-{}", std::process::id(), vary.len()));
    std::fs::DirBuilder::new().mode(0o700).create(&scratch).unwrap();
    let filter = std::env::var("FILTER").expect("FILTER names filter.ts");
    let program = vec!["bun".into(), "run".into(), filter.into()];
    let mut through = ThroughProgram::new(ScriptedProvider::new(), program, Vec::new(), scratch.clone()).varied(vary);
    let report = run_dir(&mut through, &fixtures_dir(), "h133 filter.ts over the scripted provider").unwrap();
    std::fs::write(format!("{}{out}", std::env::var("REPORT_OUT").unwrap()), format!("{:#?}", report)).unwrap();
    through.into_inner().unwrap();
    std::fs::remove_dir_all(&scratch).unwrap();
    assert!(report.passed, "{:#?}", report.cases);
}

#[test]
fn the_release_suite_passes_through_the_typescript_client_over_the_scripted_provider() {
    run(&[], "-plain.txt");
}

#[test]
fn the_release_suite_passes_through_the_typescript_client_over_the_scripted_provider_varied() {
    run(&portable_conformance::Variation::ALL, "-varied.txt");
}
