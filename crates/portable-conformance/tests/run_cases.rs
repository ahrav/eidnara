//! The example `run_cases`: its exits for a usage error and for a build that is not there, and, on x86-64 Linux with
//! glibc, its runs against the pinned build: the release set at the interface, whose report is held to the release
//! manifest, and one case through `env`, a program that hands every line on, which passes as it stands and fails once
//! the far end varies its lines.
#![cfg(unix)]

#[path = "../../daemon/tests/support/cargo_build.rs"]
mod cargo_build;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A directory of the test's own in the temporary directory, which the example's data roots stand in.
fn scratch(name: &str) -> PathBuf {
    let mut private = std::fs::DirBuilder::new();
    std::os::unix::fs::DirBuilderExt::mode(&mut private, 0o700);
    let free = |place: u32| {
        let path = std::env::temp_dir().join(format!("{name}-{}-{place}", std::process::id()));
        private.create(&path).is_ok().then_some(path)
    };
    (0..1000).find_map(free).expect("a free name")
}

/// The example run with `args`, its temporary directory `scratch`.
fn run_cases(scratch: &Path, args: &[&str]) -> Output {
    let example = cargo_build::example_of(&["-p", "portable-conformance"], "run_cases");
    let run = Command::new(example)
        .args(args)
        .env("TMPDIR", scratch)
        .output();
    run.expect("the example runs")
}

fn entries(dir: &Path) -> Vec<String> {
    let names = std::fs::read_dir(dir).expect("the directory reads");
    names
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

/// Rejects an example that runs the varied far end with no program between, where no line is a program's to hand on,
/// and one that takes a missing argument for an empty one.
#[test]
fn a_usage_error_exits_with_2_and_makes_no_data_root() {
    let scratch = scratch("run-cases-usage");
    for args in [
        &[][..],
        &["--varied", "build", "cases"],
        &["--revision"],
        &["build"],
    ] {
        let output = run_cases(&scratch, args);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
        assert!(String::from_utf8_lossy(&output.stderr).starts_with("usage: run_cases "));
        assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
    }
    assert_eq!(entries(&scratch), Vec::<String>::new());
    std::fs::remove_dir(&scratch).expect("the scratch directory goes");
}

/// Rejects an example that leaves the data root it made behind a build that did not start.
#[test]
fn a_build_that_is_not_there_exits_with_3_and_leaves_no_data_root() {
    let scratch = scratch("run-cases-no-build");
    let nowhere = scratch.join("nowhere");
    let cases = portable_conformance::fixtures_dir();
    let output = run_cases(
        &scratch,
        &[nowhere.to_str().unwrap(), cases.to_str().unwrap()],
    );
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    std::fs::create_dir_all(nowhere.join("payload/bin")).expect("a build directory");
    std::fs::write(nowhere.join("payload-manifest.json"), "{}\n").expect("a manifest");
    let output = run_cases(
        &scratch,
        &[nowhere.to_str().unwrap(), cases.to_str().unwrap()],
    );
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert_eq!(entries(&scratch), ["nowhere"]);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
}

/// The pinned build, unpacked as the README's first block unpacks it. At the interface the example's report is the one
/// that `tests/release.rs` holds the provider to: it passes, leaves the cases that the manifest lists not served, and
/// names the manifest's program and the caller's revision. Through `env` one case passes and the example exits with 0;
/// with `--varied` the same case fails as the program's and the example exits with 1. Rejects an example that drops
/// `--varied` or the program, one whose exit is not the report's `passed`, and one that leaves a data root, which
/// stays only where its daemon did not stop.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn the_pinned_build_runs_at_the_interface_and_through_a_program() {
    use serde_json::Value;
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = std::fs::read(repository.join("release/contract-release.json"));
    let manifest: Value = serde_json::from_slice(&manifest.expect("the manifest")).expect("JSON");
    let named = |member: &str| manifest["build"][member].as_str().expect("a string");
    // A short name, since a data root holds at most 84 bytes.
    let scratch = scratch("run-cases");
    let unpack = r#"base32 -d "$1" | tar -xJf - -C "$2""#;
    let unpacked = Command::new("sh")
        .args(["-e", "-c", unpack, "sh"])
        .args([&repository.join(named("path")), &scratch])
        .status();
    assert!(unpacked.expect("`sh` runs").success());
    let build = scratch.join(named("payload_dir"));
    let build = build.to_str().expect("a UTF-8 path");
    let report = |output: &Output| -> Value {
        serde_json::from_slice(&output.stdout).unwrap_or_else(|_| panic!("no report: {output:?}"))
    };

    let release_set = portable_conformance::fixtures_dir();
    let output = run_cases(
        &scratch,
        &["--revision", "a test", build, release_set.to_str().unwrap()],
    );
    let interface = report(&output);
    assert_eq!(output.status.code(), Some(0), "{interface:#}");
    assert_eq!(interface["passed"], true);
    assert_eq!(interface["not_served"], manifest["not_served"]);
    assert_eq!(interface["program"], manifest["build"]["program_sha256"]);
    assert_eq!(interface["host_revision"], "a test");

    let one = scratch.join("one");
    std::fs::create_dir(&one).expect("a case directory");
    std::fs::copy(
        release_set.join("round-trip.json"),
        one.join("round-trip.json"),
    )
    .expect("a case file");
    let one = one.to_str().expect("a UTF-8 path");
    let output = run_cases(&scratch, &[build, one, "env"]);
    let through = report(&output);
    assert_eq!(output.status.code(), Some(0), "{through:#}");
    assert_eq!(
        (&through["passed"], &through["cases"][0]["result"]),
        (&true.into(), &"pass".into())
    );

    let output = run_cases(&scratch, &["--varied", build, one, "env"]);
    let varied = report(&output);
    assert_eq!(output.status.code(), Some(1), "{varied:#}");
    assert_eq!(varied["passed"], false);
    let reason = varied["cases"][0]["reason"]
        .as_str()
        .expect("a failed case");
    assert!(reason.starts_with("the program failed: "), "{reason}");

    let mut left = entries(&scratch);
    left.sort();
    assert_eq!(left, [named("payload_dir"), "one"]);
    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
}
