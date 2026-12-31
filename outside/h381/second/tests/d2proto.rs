// The README block as the prototype words it: the same run, with the three names in each failure's first line and in a
// file that the run leaves. It builds against the tag's crates as they stand.
#[test]
fn the_readme_block_as_the_prototype_words_it() {
    use portable_conformance::{BuildProvider, CaseResult, fixtures_dir, run_dir};
    use std::os::unix::fs::DirBuilderExt;

    // The data root is new for each call: the first of these names that the call itself can make, with mode 0700.
    let data = (0..1000)
        .map(|n| std::env::temp_dir().join(format!("contract-{}-{n}", std::process::id())))
        .find(|name| std::fs::DirBuilder::new().mode(0o700).create(name).is_ok())
        .expect("a data root in the temporary directory");
    let fixtures = fixtures_dir();
    let repository = fixtures.ancestors().nth(3).unwrap(); // the checkout that cargo made for the git dependency
    let mut provider = provider(repository, &data);
    let report = run_dir(&mut provider, &fixtures, "the revision of your host");
    provider.stop().unwrap(); // a daemon that did not stop keeps its data root
    std::fs::remove_dir_all(&data).unwrap();
    let report = report.unwrap();
    // The result to keep, written ahead of the checks so that a failed run leaves it too.
    std::fs::write("portable-report.json", serde_json::to_string_pretty(&report).unwrap()).unwrap();
    let ran = format!(
        "contract version {}, build {}, host revision {}",
        report.contract_version, report.build, report.host_revision
    );
    let failed: Vec<_> = (report.cases.iter())
        .filter(|case| matches!(case.result, CaseResult::Fail { .. }))
        .collect();
    assert!(report.passed, "{ran}: {failed:#?}");
    assert_eq!(report.not_served.len(), 6, "{ran}: {:#?}", report.not_served); // a passing report can leave more cases not served
}

// The pinned build, or, where H381_FAULTY names it, the seat's launcher over it whose answers carry one fault.
fn provider(repository: &std::path::Path, data: &std::path::Path) -> portable_conformance::BuildProvider {
    use portable_conformance::{BuildProvider, Launch};
    match std::env::var_os("H381_FAULTY") {
        None => BuildProvider::from_release(repository, data).unwrap(),
        Some(launcher) => {
            let build = std::env::var_os("H381_BUILD").expect("the unpacked build");
            let digest = "d7be7d4a09072691d1f2f56f4eef432a7fcfb7c593632d0292a35ddf8397f26e";
            let start_args = vec!["--payload-dir".into(), build, "--payload-manifest-digest".into(), digest.into()];
            BuildProvider::new(Launch { launcher: launcher.into(), start_args, env: Vec::new() }, data).unwrap()
        }
    }
}
