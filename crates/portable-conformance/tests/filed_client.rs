//! A client of the contract's release 1, built at the tag that the release's manifest names, against the suite of this
//! checkout.
#![cfg(unix)]

use std::path::Path;
use std::process::Command;

use portable_conformance::{
    Provider, Report, ScriptedProvider, ThroughProgram, Variation, comparison, fixtures_dir,
    run_dir, run_release_1,
};
use serde_json::{Value, json};

const HOST_REVISION: &str = "filed-client";

/// What the command prints, which ends with status 0.
fn printed(command: &mut Command) -> Vec<u8> {
    let output = command.output().expect("the command starts");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{command:?}: {said}");
    output.stdout
}

/// A client that passed the suite of release 1 stays a client of version 1. The example `client_filter` of the release,
/// built from the commit that the manifest pins, gives the release's cases their results as sent and under the release's
/// variations, and each later case of version 1 as well, since version 1 gains no duty for a client. The manifest's
/// commit, the SHA-256 of its contract and its case set are those of the tag. Rejects the suite in which `Entries` also
/// wrote a capability with an ill-formed source (50 of 51 cases), one whose `RELEASE_1` holds `OutOfBounds` or `Unfit`,
/// one that runs an edited case for the release's, and a manifest that pins another commit or another page.
#[test]
#[ignore = "builds the client of the tag `contract-release-1`, which a shallow clone lacks; the job `gates` of CI runs it"]
fn a_client_built_at_release_1_passes_what_the_suite_says_release_1_asked() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = std::fs::read(root.join("release/contract-release.json")).expect("the manifest");
    let manifest: Value = serde_json::from_slice(&manifest).expect("JSON");
    let member = |name: &str| manifest[name].as_str().expect(name);
    let git = |args: &[&str]| printed(Command::new("git").arg("-C").arg(&root).args(args));
    let commit = member("commit");
    let tagged = git(&["rev-parse", &format!("{}^{{commit}}", member("tag"))]);
    assert_eq!(String::from_utf8_lossy(&tagged).trim(), commit);
    let page = git(&["show", &format!("{commit}:{}", member("contract"))]);
    let sum = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(page));
    assert_eq!(sum, member("contract_sha256"));

    // The commit names the directory, so a second run finds the client built.
    let filed = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("release-{commit}"));
    std::fs::create_dir_all(&filed).expect("a directory for the release");
    let to = format!("--output={}", filed.join("tree.tar").display());
    // The workspace alone: under `target`, `bun test scripts/…` would find the release's own scripts too.
    let members = ["Cargo.toml", "Cargo.lock", "crates", "packages/shm-native"];
    git(&[&["archive", &to, commit][..], &members].concat());
    let mut unpack = Command::new("tar");
    printed(unpack.args(["-xf", "tree.tar"]).current_dir(&filed));
    let target = filed.join("target");
    let mut build = Command::new(env!("CARGO"));
    build.args("build --locked -p portable-conformance --example client_filter".split(' '));
    printed(build.env("CARGO_TARGET_DIR", &target).current_dir(&filed));
    let client = target.join("debug/examples/client_filter");

    let at_the_tag = filed.join("crates/portable-conformance/fixtures");
    let of_the_tag = run_dir(&mut ScriptedProvider::new(), &at_the_tag, HOST_REVISION);
    let of_the_tag = of_the_tag.expect("the release's cases load").case_set;
    assert_eq!(json!(of_the_tag), manifest["case_set"]);
    for suite in [run_release_1, run_dir] {
        let run = |provider: &mut dyn Provider| -> Report {
            suite(provider, &fixtures_dir(), HOST_REVISION).expect("the cases load")
        };
        let at_interface = run(&mut ScriptedProvider::new());
        assert!(at_interface.passed);
        let differ = |vary: &[Variation]| {
            let program = vec![client.clone().into()];
            let inner = ScriptedProvider::new();
            let through = ThroughProgram::new(inner, program, Vec::new(), filed.clone());
            comparison(&at_interface, &run(&mut through.varied(vary)))
        };
        let (as_sent, varied) = (differ(&[]), differ(Variation::RELEASE_1));
        let alone: Vec<_> = (Variation::RELEASE_1.iter().filter(|_| !varied.is_empty()))
            .map(|one| (one, differ(&[*one]).len()))
            .collect();
        let of = at_interface.cases.len();
        let said = format!("of {of} cases, under one variation alone: {alone:?}");
        assert!(
            as_sent.is_empty() && varied.is_empty(),
            "as sent {as_sent:#?}, varied {varied:#?}, {said}"
        );
    }
}
