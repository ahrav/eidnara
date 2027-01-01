// The README's block for a client that is a program, with a build of the default branch in the place of the
// pinned build: `BuildProvider::new` over the launcher of the build that the seat built, and the seat's own
// client, notes-client.pl, between the suite and each gateway.
use portable_conformance::{BuildProvider, Launch, ThroughProgram, fixtures_version_2_dir, run_dir};
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;

fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("set {name}"))
}

#[test]
fn version_2_cases_through_the_seats_client() {
    let data = (0..1000)
        .map(|n| std::env::temp_dir().join(format!("contract-{}-{n}", std::process::id())))
        .find(|name| std::fs::DirBuilder::new().mode(0o700).create(name).is_ok())
        .expect("a data root in the temporary directory");
    let tip = var("TIP_PACKAGE");
    let launch = Launch {
        launcher: PathBuf::from(format!("{tip}/payload/bin/eidnara-host")),
        start_args: vec!["--payload-dir".into(), tip.clone().into(), "--payload-manifest-digest".into(), var("TIP_DIGEST").into()],
        env: vec![("HOME".into(), var("SEAT_HOME").into()), ("XDG_CONFIG_HOME".into(), var("SEAT_CONFIG").into()), ("PATH".into(), var("PATH").into())],
    };
    let provider = BuildProvider::new(launch, &data).unwrap();
    let cases = std::env::var("CASES").map(PathBuf::from).unwrap_or_else(|_| fixtures_version_2_dir());
    let report = if std::env::var("NO_CLIENT").is_ok() {
        let mut provider = provider;
        let report = run_dir(&mut provider, &cases, "no client between: the interface");
        provider.stop().unwrap();
        report
    } else {
        let mode = std::env::var("SEAT_MODE").unwrap_or_else(|_| "filter".to_owned());
        let program = vec!["perl".into(), var("SEAT_CLIENT").into(), mode.into()];
        let mut through = ThroughProgram::new(provider, program, Vec::new(), data.clone());
        let report = run_dir(&mut through, &cases, "notes-client.pl of seat h501");
        let mut provider = through.into_inner().unwrap();
        provider.stop().unwrap();
        report
    };
    std::fs::remove_dir_all(&data).unwrap();
    let report = report.unwrap();
    std::fs::write(var("REPORT"), serde_json::to_string_pretty(&report).unwrap()).unwrap();
    println!("passed: {} cases: {} not served: {}", report.passed, report.cases.len(), report.not_served.len());
}
