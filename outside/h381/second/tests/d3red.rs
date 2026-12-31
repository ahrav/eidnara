// The README block of a client that is a program, typed as written but for the program, which here is the gateway
// itself behind a shell (default branch at 33bded449b).
#[test]
fn the_readme_block_through_a_program_with_one_fault() {
    use portable_conformance::{BuildProvider, fixtures_dir, run_dir};
    use std::os::unix::fs::DirBuilderExt;
    
    // The data root is new for each call: the first of these names that the call itself can make, with mode 0700.
    let data = (0..1000)
        .map(|n| std::env::temp_dir().join(format!("contract-{}-{n}", std::process::id())))
        .find(|name| std::fs::DirBuilder::new().mode(0o700).create(name).is_ok())
        .expect("a data root in the temporary directory");
    let fixtures = fixtures_dir();
    let repository = fixtures.ancestors().nth(3).unwrap(); // the checkout that cargo made for the git dependency
    let provider = BuildProvider::from_release(repository, &data).unwrap();
    let program = vec!["bash".into(), "-c".into(), "set -o pipefail; \"$@\" | sed -u 's/echo foxtrot/echo foxtrap/'".into(), "sh".into()]; // your program and its own arguments
    let mut through = portable_conformance::ThroughProgram::new(provider, program, Vec::new(), data.clone()); // the last: a directory of yours for the named pipes
    let report = run_dir(&mut through, &fixtures, "the revision of your host");
    println!("{report:#?}");
    // Panics where a program that the last case left open ends wrongly. The provider's drop stops the
    // daemon or says on standard error that it may still run. Once it is stopped, remove the data root.
    let mut provider = through.into_inner().unwrap();
    provider.stop().unwrap(); // a daemon that did not stop keeps its data root
    std::fs::remove_dir_all(&data).unwrap();
    let report = report.unwrap();
    assert!(report.passed, "{:#?}", report.cases);
    assert_eq!(report.not_served.len(), 6, "{:#?}", report.not_served); // a passing report can leave more cases not served
}
