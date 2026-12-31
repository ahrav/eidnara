// The README block of a second repository, with the launcher of the seat's own in the place of the pinned build's:
// `BuildProvider::new` over a `Launch`, as the README names it for a launcher of your own.
#[test]
fn the_readme_block_over_a_launcher_with_one_fault() {
    use portable_conformance::{BuildProvider, Launch, fixtures_dir, run_dir};
    use std::os::unix::fs::DirBuilderExt;

    // The data root is new for each call: the first of these names that the call itself can make, with mode 0700.
    let data = (0..1000)
        .map(|n| std::env::temp_dir().join(format!("contract-{}-{n}", std::process::id())))
        .find(|name| std::fs::DirBuilder::new().mode(0o700).create(name).is_ok())
        .expect("a data root in the temporary directory");
    let fixtures = fixtures_dir();
    let launch = Launch {
        launcher: "/data/tsw/tmp/h381.y6CmMp/faulty-launcher.sh".into(),
        start_args: vec![
            "--payload-dir".into(),
            "/data/tsw/tmp/h381.y6CmMp/contract/build".into(),
            "--payload-manifest-digest".into(),
            "d7be7d4a09072691d1f2f56f4eef432a7fcfb7c593632d0292a35ddf8397f26e".into(),
        ],
        env: Vec::new(),
    };
    let mut provider = BuildProvider::new(launch, &data).unwrap();
    let report = run_dir(&mut provider, &fixtures, "the revision of your host");
    provider.stop().unwrap(); // a daemon that did not stop keeps its data root
    std::fs::remove_dir_all(&data).unwrap();
    let report = report.unwrap();
    assert!(report.passed, "{:#?}", report.cases);
    assert_eq!(report.not_served.len(), 6, "{:#?}", report.not_served); // a passing report can leave more cases not served
}
