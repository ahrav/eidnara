// The release's case files against the pinned build, with the TypeScript client standing in the gateway's place:
// the suite's lines go to filter.ts, and filter.ts's client speaks to the build's own `eidnara-host gateway`.
// Written from the rustdoc of `BuildProvider::new`, `Launch` and `ThroughProgram` ("In a gateway's place").
#[test]
fn the_release_suite_passes_with_the_typescript_client_in_the_gateways_place() {
    use portable_conformance::{BuildProvider, Launch, fixtures_dir, run_dir};
    use std::os::unix::fs::DirBuilderExt;

    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    let data = std::env::temp_dir().join(format!("launcher-{}", std::process::id())); // new for each run
    std::fs::DirBuilder::new().mode(0o700).create(&data).unwrap();
    let launch = Launch {
        launcher: var("LAUNCHER").into(),
        start_args: vec![
            "--payload-dir".into(),
            var("PAYLOAD_DIR").into(),
            "--payload-manifest-digest".into(),
            var("PAYLOAD_DIGEST").into(),
        ],
        env: vec![("REAL_HOST".into(), var("REAL_HOST").into()), ("FILTER".into(), var("FILTER").into())],
    };
    let mut provider = BuildProvider::new(launch, &data).unwrap();
    let report = run_dir(&mut provider, &fixtures_dir(), "h133 filter.ts in the gateway's place").unwrap();
    std::fs::write(var("REPORT_OUT"), format!("{:#?}", report)).unwrap();
    let stopped = provider.stop();
    std::fs::remove_dir_all(&data).unwrap();
    stopped.unwrap();
    assert!(report.passed, "{:#?}", report.cases);
}
