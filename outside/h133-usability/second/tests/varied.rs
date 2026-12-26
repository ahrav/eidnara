// The release's case files through the TypeScript client over the pinned build, with the far end writing each
// answer line under the variations VARY names (a comma list of Order, Space, Escapes, Members, Words, Entries,
// Discarded, or ALL). Written from the rustdoc of `ThroughProgram::varied` and `Variation`.
#[test]
fn the_release_suite_passes_through_the_typescript_client_under_variations() {
    use portable_conformance::{BuildProvider, ThroughProgram, Variation, fixtures_dir, run_dir};
    use std::os::unix::fs::DirBuilderExt;

    let vary: Vec<Variation> = std::env::var("VARY")
        .expect("VARY names the variations")
        .split(',')
        .flat_map(|name| match name {
            "ALL" => Variation::ALL.to_vec(),
            "Order" => vec![Variation::Order],
            "Space" => vec![Variation::Space],
            "Escapes" => vec![Variation::Escapes],
            "Members" => vec![Variation::Members],
            "Words" => vec![Variation::Words],
            "Entries" => vec![Variation::Entries],
            "Discarded" => vec![Variation::Discarded],
            other => panic!("no variation {other}"),
        })
        .collect();
    let base = std::env::temp_dir().join(format!("varied-{}", std::process::id())); // new for each run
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
    let mut through = ThroughProgram::new(provider, program, Vec::new(), scratch).varied(&vary);
    let report = run_dir(&mut through, &fixtures, "h133 filter.ts, varied").unwrap();
    std::fs::write(std::env::var("REPORT_OUT").unwrap(), format!("{:#?}", report)).unwrap();
    let mut provider = through.into_inner().unwrap();
    provider.stop().unwrap();
    std::fs::remove_dir_all(&base).unwrap();
    assert!(report.passed, "{:#?}", report.cases);
}
