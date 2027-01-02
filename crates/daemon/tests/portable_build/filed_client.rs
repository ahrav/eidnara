//! The release's own client on today's build: the conformance crate's example `client_filter`, built from the commit of
//! contract release 1 that `release/contract-release.json` pins, in front of this build's gateway.

use std::path::Path;
use std::process::Command;

use portable_conformance::{
    ScriptedProvider, ThroughProgram, Variation, comparison, load_cases, run, run_dir,
};
use serde_json::{Value, json};

use super::cargo_build::example_in;
use super::{Build, HOST_REVISION, private_dir, sha256, through_a_program};

const TAG: &str = "contract-release-1";

/// What the command prints, which ends with status 0.
fn printed(command: &mut Command) -> Vec<u8> {
    let output = command.output().expect("the command starts");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{command:?}: {said}");
    output.stdout
}

/// How many lines the filter answered from its gateway, by itself, and with its own `unavailable`, and no other word.
fn counted(log: &str) -> [usize; 3] {
    let count = |word: &str| log.lines().filter(|line| *line == word).count();
    let counted = ["client", "itself", "unavailable"].map(count);
    assert_eq!(counted.iter().sum::<usize>(), log.lines().count(), "{log}");
    counted
}

/// A client that passed the suite of release 1 is served by today's build as by the release's. The release's cases, read
/// from its own tree, have their results through its client: on the scripted provider, as sent and under the release's
/// variations, and with the client in a gateway's place on this build, over its real store. The counts of the filter's
/// log are those of the release's own tests, so no step passes by the client's own `unavailable`. The manifest's commit,
/// the SHA-256 of its contract and its case set are those of the tag. Rejects a gateway that renames a member of an
/// answer, which the scripted provider does not show, `RELEASE_1` with the `Entries` of today or with `OutOfBounds`, and a
/// manifest that pins another commit or another page.
#[test]
#[ignore = "builds the client of the tag `contract-release-1`; CI's job `native-addon` fetches the tag and runs this by name"]
fn the_client_of_release_1_gives_the_release_s_cases_their_results_on_this_build() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = std::fs::read(root.join("release/contract-release.json")).expect("the manifest");
    let manifest: Value = serde_json::from_slice(&manifest).expect("JSON");
    let git = |args: &[&str]| {
        // Without the setting, a checkout that converts line ends gets an archive with other bytes than the commit's.
        let plain = ["-c", "core.autocrlf=false"];
        printed(
            Command::new("git")
                .args(plain)
                .arg("-C")
                .arg(&root)
                .args(args),
        )
    };
    let commit = git(&["rev-parse", &format!("refs/tags/{TAG}^{{commit}}")]);
    let commit = String::from_utf8(commit)
        .expect("a commit")
        .trim()
        .to_owned();
    assert_eq!([&manifest["tag"], &manifest["commit"]], [TAG, &commit]);
    let page = git(&["show", &format!("{commit}:docs/portable-contract.md")]);
    assert_eq!(manifest["contract_sha256"], sha256(page));

    // The commit names the directory, so a second run finds the client built; the lock keeps two runs apart.
    let filed = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{TAG}-{commit}"));
    std::fs::create_dir_all(&filed).expect("a directory for the release");
    let lock = std::fs::File::create(filed.join("lock")).expect("the lock");
    lock.lock().expect("the lock is free");
    let to = format!("--output={}", filed.join("tree.tar").display());
    // The workspace alone: under `target`, `bun test scripts/…` would find the release's own scripts too.
    let members = ["Cargo.toml", "Cargo.lock", "crates", "packages/shm-native"];
    git(&[&["archive", &to, &commit][..], &members].concat());
    printed(
        Command::new("tar")
            .args(["-xf", "tree.tar"])
            .current_dir(&filed),
    );
    let target = filed.join("target");
    let target = target.to_str().expect("a UTF-8 path");
    let selected = ["-p", "portable-conformance", "--target-dir", target];
    let client = example_in(&filed, &selected, "client_filter");

    let dir = filed.join("crates/portable-conformance/fixtures");
    let scripted =
        run_dir(&mut ScriptedProvider::new(), &dir, HOST_REVISION).expect("the cases load");
    assert!(scripted.passed);
    assert_eq!(json!(scripted.case_set), manifest["case_set"]);
    let cases = load_cases(&dir).expect("the cases load");
    let none = Vec::<String>::new();
    for vary in [&[][..], Variation::RELEASE_1] {
        let scratch = private_dir();
        let log = scratch.path().join("filter.log");
        let env = vec![("CLIENT_FILTER_LOG".into(), log.clone().into())];
        let (inner, program) = (ScriptedProvider::new(), vec![client.clone().into()]);
        let through = ThroughProgram::new(inner, program, env, scratch.path().to_owned());
        let mut through = through.varied(vary);
        let report = run(&mut through, &cases, HOST_REVISION);
        through
            .into_inner()
            .expect("the client ends as a gateway ends");
        assert_eq!(comparison(&scripted, &report), none, "{vary:?}");
        let log = std::fs::read_to_string(&log).expect("the filter's log");
        assert_eq!(counted(&log), [329, 20, 0], "{vary:?}");
    }

    // Where the build fails every case, each waits out its limit, all together for longer than CI's job has: the first
    // one alone says so.
    let (first, _) = through_a_program(&client, "CLIENT_FILTER_LOG", &cases[..1]);
    assert!(first.passed, "{:#?}", first.cases);

    let build = Build::new();
    let mut provider = build.provider();
    let direct = run(&mut provider, &cases, HOST_REVISION);
    provider.stop().expect("the daemon stops");
    let (through, log) = through_a_program(&client, "CLIENT_FILTER_LOG", &cases);
    assert!(direct.passed && through.passed, "{:#?}", through.cases);
    assert_eq!(comparison(&direct, &through), none);
    assert_eq!(counted(&log), [270, 20, 3]);
}
