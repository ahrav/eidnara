//! A data root that release 1's pinned build filled, under this build's daemon and then under the pinned one again.
//!
//! Each build's gateway is asked the same list at its own build's daemon, since this build's gateway is refused at the
//! pinned one. This build's first start over the root is ended with no stop.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use portable_conformance::{BuildProvider, Provider as _, Statement, Stored};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use support::gateway_process::{GatewayProcess, WAIT, bind, find, handle_of, private_dir, read};
use support::held_calls::Scene;
use support::two_builds::{opened, put, repository};

const OWN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-release-root";

const LIT: &str = "the harbor lantern is lit at dusk";
const OIL: &str = "the harbor master keeps the lantern oil";
const AT_NINE: &str = "the ferry leaves at nine";

/// The list's Finds, each with the texts of the memories it matches: two, the corrected one, and none for the words of
/// the retired one and for a word of no memory.
const FINDS: [(&str, &[&str]); 4] = [
    ("harbor lantern", &[LIT, OIL]),
    ("ferry", &[AT_NINE]),
    ("lighthouse", &[]),
    ("windmill", &[]),
];

fn json(path: &Path) -> Value {
    let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).expect("JSON")
}

fn release() -> Value {
    json(&repository().join("release/contract-release.json"))
}

/// The path that the release's manifest names as `part` of its build, where a provider over `data` unpacked it.
fn unpacked(data: &Path, part: &str) -> PathBuf {
    let part = PathBuf::from(release()["build"][part].as_str().expect("a path"));
    data.join("portable-conformance/build").join(part)
}

/// The digest that the pinned build's start is given for its payload.
fn pinned_payload(data: &Path) -> String {
    let manifest = unpacked(data, "payload_dir").join("payload-manifest.json");
    let bytes = std::fs::read(manifest).expect("the pinned payload's manifest");
    format!("{:x}", Sha256::digest(bytes.trim_ascii_end()))
}

/// The source of the payload that the root's current profile names.
fn payload_of(scene: &Scene) -> Value {
    let lifecycle = scene.data_root().join("eidnara/lifecycle");
    let profile = json(&lifecycle.join("current-profile.json"));
    let generation = profile["current"].as_str().expect("a generation");
    let manifest = lifecycle.join("generations").join(generation);
    json(&manifest.join("manifest.json"))["source_payload_manifest_sha256"].clone()
}

/// Whether the provider's build is the one that the release pins, and whether the root names `payload`, the pinned
/// build's: both hold of a root that the pinned build alone has run over.
fn is_of_the_release(provider: &BuildProvider, scene: &Scene, payload: &str) -> [bool; 2] {
    let is_pinned = provider.build_identity() == release()["build"]["sha256"];
    [is_pinned, payload_of(scene) == payload]
}

fn own_start(scene: &Scene) {
    let started = scene.start();
    let said = (&started["state"], &started["reason"]);
    assert_eq!(said, (&"running".into(), &"started".into()), "{started}");
    // What a generation holds for a payload that came with no manifest, as this build's does here.
    assert_eq!(payload_of(scene), "unqualified-dev-manifest");
}

fn own_store_opens(scene: &Scene) {
    let began = Instant::now();
    while scene.lifecycle(&["search", "status"])["state"]["reason"] == "store_starting" {
        assert!(began.elapsed() < WAIT, "the store did not open");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The lines that the gateway of the build at `bin` answers to the list, a Bind and each Find with a Read of each of its
/// results behind it, held to [`FINDS`] so that no equal failure of both builds passes. The Bind's line stands without
/// its handle and the capability `host_records`, which release 1 does not serve.
fn answers(scene: &Scene, bin: &Path) -> Vec<String> {
    let mut command = Command::new(bin);
    command.arg("gateway").env_clear();
    command.env("XDG_DATA_HOME", scene.data_root());
    let mut gateway = GatewayProcess::spawn(command);
    let mut bound = gateway.exchange(&bind("b-1", WORKSPACE));
    let handle = handle_of(&bound, "b-1");
    bound.as_object_mut().expect("an object").remove("handle");
    (bound["capabilities"].as_array_mut().expect("capabilities"))
        .retain(|capability| capability["source"] != "host_records");
    let mut lines = vec![bound.to_string()];
    let mut ask = |request: &Value| {
        gateway.send(request.to_string().as_bytes());
        let line = gateway.answer_line();
        lines.push(line.clone());
        serde_json::from_str::<Value>(&line).expect("an answer line is JSON")
    };
    for (query, texts) in FINDS {
        let found = ask(&find(query, &handle, query));
        assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
        let mut told = Vec::new();
        for result in found["results"].as_array().expect("results") {
            let key = result["key"].as_str().expect("a key");
            let revision = result["revision"].as_u64().expect("a revision");
            let content = ask(&read(key, &handle, key, revision));
            let text = content["content"]["summary"].as_str().expect("content");
            told.push(text.to_owned());
        }
        told.sort_unstable();
        assert_eq!(told, texts, "{query}");
    }
    let (code, left, log) = gateway.finish();
    assert_eq!((code, left), (0, vec![]), "{log}");
    lines
}

#[test]
fn a_root_of_the_pinned_build_is_served_by_this_build_and_opened_again_by_the_pinned_one() {
    let scene = Scene::new();
    let mut provider = opened(None, &scene, WORKSPACE);
    let pinned = pinned_payload(&scene.data_root());
    assert_eq!(is_of_the_release(&provider, &scene, &pinned), [true, true]);

    for summary in [LIT, OIL, "the tide turns at noon", "the baker is away"] {
        put(&mut provider, WORKSPACE, summary);
    }
    let Stored { key, revision } = put(&mut provider, WORKSPACE, "the ferry leaves at seven");
    let (summary, rationale) = (AT_NINE.to_owned(), String::new());
    let correct = Statement::Correct {
        key,
        revision,
        summary,
        rationale,
    };
    provider.seed(&correct).expect("the correction is stored");
    let Stored { key, revision } = put(&mut provider, WORKSPACE, "the lighthouse is red");
    let retire = Statement::Retire { key, revision };
    provider.seed(&retire).expect("the retirement is stored");
    let launcher = unpacked(&scene.data_root(), "launcher");
    let first = answers(&scene, &launcher);
    provider.stop().expect("the pinned daemon stops");

    own_start(&scene);
    let daemon = scene.daemon().expect("this build's daemon runs");
    daemon.kill();
    assert!(daemon.ends_within(WAIT), "the daemon outlived its kill");

    own_start(&scene);
    own_store_opens(&scene);
    assert_eq!(answers(&scene, Path::new(OWN)), first);
    let stopped = scene.lifecycle(&["stop"]);
    assert_eq!(stopped["reason"], "stopped", "{stopped}");

    provider.open(None).expect("the pinned daemon starts again");
    assert_eq!(payload_of(&scene), pinned.as_str());
    assert_eq!(answers(&scene, &launcher), first);
}

#[test]
fn a_root_that_this_build_filled_fails_the_first_assertions() {
    let data = private_dir();
    let release = BuildProvider::from_release(&repository(), data.path());
    let _release = release.expect("the pinned build is unpacked");
    let pinned = pinned_payload(data.path());
    let scene = Scene::new();
    let mut provider = opened(Some(Path::new(OWN)), &scene, WORKSPACE);
    put(&mut provider, WORKSPACE, LIT);
    assert_eq!(
        is_of_the_release(&provider, &scene, &pinned),
        [false, false]
    );
}
