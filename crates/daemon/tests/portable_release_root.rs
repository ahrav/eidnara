//! A data root that release 1's pinned build filled, under this build's daemon and then under the pinned one again.
//!
//! Each build's gateway is asked the same list at its own build's daemon, since this build's gateway is refused at the
//! pinned one. This build's first daemon over the root is killed once its store is open. This build writes no memory, so
//! the way back shows release 1 its own memories alone.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use portable_conformance::{BuildProvider, Provider as _, Statement, Stored};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use support::direct_host::workspace_root;
use support::gateway_process::{GatewayProcess, WAIT, bind, find, handle_of, read};
use support::held_calls::Scene;
use support::two_builds::{build_command, opened, put};

const OWN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-release-root";

const LIT: &str = "the harbor lantern is lit at dusk";
const OIL: &str = "the harbor master keeps the lantern oil";
const AT_NINE: &str = "the ferry leaves at nine";
const TIDE: &str = "the tide turns at noon";
const BAKER: &str = "the baker is away at noon";

/// What release 1's build lists for `memory`, and what this build does. A binding of version 1, as each here is, is denied
/// the `write` and has no `capture`.
const RELEASED: &str = r#"["find","read"]"#;
const SERVED: &str = r#"["find","read","capture","write"]"#;

/// The list's Finds, each with its limit and the texts of the memories it answers: two, the corrected one, two more,
/// none for the words of the retired one and for a word of no memory, two of which the older alone holds both terms,
/// asked with upper-case letters, and the first of those two alone. Both builds rank the memory that holds more of
/// the terms first; the contract leaves that order to the provider.
const FINDS: [(&str, u64, &[&str]); 7] = [
    ("harbor lantern", 8, &[LIT, OIL]),
    ("ferry", 8, &[AT_NINE]),
    ("noon", 8, &[BAKER, TIDE]),
    ("lighthouse", 8, &[]),
    ("windmill", 8, &[]),
    ("LANTERN Dusk", 8, &[LIT, OIL]),
    ("lantern dusk", 1, &[LIT]),
];

/// What a generation holds for a payload that came with no manifest, as this build's does here.
const DEV_PAYLOAD: &str = "unqualified-dev-manifest";

fn json(path: &Path) -> Value {
    let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).expect("JSON")
}

fn release() -> Value {
    json(&workspace_root().join("release/contract-release.json"))
}

/// The path that the release's manifest names as `part` of its build, where a provider over `data` unpacked it.
fn unpacked(data: &Path, part: &str) -> PathBuf {
    let part = PathBuf::from(release()["build"][part].as_str().expect("a path"));
    data.join("portable-conformance/build").join(part)
}

/// The digest that the release pins, and the one that its build's start is given for its payload.
fn pinned(data: &Path) -> [Value; 2] {
    let manifest = unpacked(data, "payload_dir").join("payload-manifest.json");
    let bytes = std::fs::read(manifest).expect("the pinned payload's manifest");
    let bytes = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
    let payload = format!("{:x}", Sha256::digest(bytes));
    [release()["build"]["sha256"].clone(), payload.into()]
}

/// The source of the payload that the root's current profile names.
fn payload_of(scene: &Scene) -> Value {
    let lifecycle = scene.data_root().join("eidnara/lifecycle");
    let profile = json(&lifecycle.join("current-profile.json"));
    let generation = profile["current"].as_str().expect("a generation");
    let manifest = lifecycle.join("generations").join(generation);
    json(&manifest.join("manifest.json"))["source_payload_manifest_sha256"].clone()
}

/// The build that the provider runs and the payload that the root names, in the form of [`pinned`].
fn filled_by(provider: &BuildProvider, scene: &Scene) -> [Value; 2] {
    [provider.build_identity().into(), payload_of(scene)]
}

/// Starts this build's daemon and waits until its store is open.
fn own_start(scene: &Scene) {
    let started = scene.start();
    let said = (&started["state"], &started["reason"]);
    assert_eq!(said, (&"running".into(), &"started".into()), "{started}");
    assert_eq!(payload_of(scene), DEV_PAYLOAD);
    let (began, mut status) = (Instant::now(), Value::Null);
    while status["kind"] != "status" {
        assert!(began.elapsed() < WAIT, "the store did not open: {status}");
        std::thread::sleep(Duration::from_millis(50));
        status = scene.lifecycle(&["search", "status"]);
    }
}

/// The lines that the gateway of the build at `bin` answers to the list, a Bind and each Find with a Read of each of its
/// results behind it, held to [`FINDS`] so that no equal failure of both builds passes, and a Read of `old`, the
/// corrected memory at its first revision, which names the second. The Bind's line stands without its handle and
/// without the capability `host_records`, which release 1 does not serve. `memory` lists `operations`, and the line stands
/// with release 1's in their place.
fn answers(scene: &Scene, bin: &Path, operations: &str, old: &Stored) -> Vec<String> {
    let began = Instant::now();
    // The daemon may still hold the connections of the clients that ended a moment ago. No request id is used twice at
    // one gateway, so a Bind is sent again at a new one.
    let (mut gateway, bound) = loop {
        let command = build_command(bin, &scene.data_root(), &["gateway"]);
        let mut gateway = GatewayProcess::spawn(command);
        gateway.send(bind("b-1", WORKSPACE).to_string().as_bytes());
        let bound = gateway.answer_line();
        if !bound.contains(r#""refusal":"daemon_busy""#) || began.elapsed() > WAIT {
            break (gateway, bound);
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let handle = handle_of(&serde_json::from_str(&bound).expect("JSON"), "b-1");
    let host_records = r#",{"source":"host_records","operations":["find"],"candidates":true}"#;
    let mut lines = vec![bound.replacen(&handle, "", 1).replacen(host_records, "", 1)];
    let of_memory =
        |operations: &str| format!(r#"{{"source":"memory","operations":{operations}}}"#);
    let (listed, of_release) = (of_memory(operations), of_memory(RELEASED));
    assert!(lines[0].contains(&listed), "{bound}");
    lines[0] = lines[0].replacen(&listed, &of_release, 1);
    let mut ask = |request: &Value| {
        gateway.send(request.to_string().as_bytes());
        let line = gateway.answer_line();
        lines.push(line.clone());
        serde_json::from_str::<Value>(&line).expect("an answer line is JSON")
    };
    for (at, (query, limit, texts)) in FINDS.iter().enumerate() {
        let mut request = find(&format!("f-{at}"), &handle, query);
        request["find"]["limit"] = (*limit).into();
        let found = ask(&request);
        assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
        let mut told = Vec::new();
        for (nth, result) in (found["results"].as_array().expect("results").iter()).enumerate() {
            let key = result["key"].as_str().expect("a key");
            let revision = result["revision"].as_u64().expect("a revision");
            let content = ask(&read(&format!("r-{at}-{nth}"), &handle, key, revision));
            let text = content["content"]["summary"].as_str().expect("content");
            told.push(text.to_owned());
        }
        told.sort_unstable();
        assert_eq!(told, *texts, "{query}");
    }
    let changed = ask(&read("r-old", &handle, &old.key, old.revision));
    assert_eq!(changed["outcome"], "changed", "{changed}");
    let (code, left, log) = gateway.finish();
    assert_eq!((code, left), (0, vec![]), "{log}");
    lines
}

#[test]
fn a_root_of_the_pinned_build_is_served_by_this_build_and_opened_again_by_the_pinned_one() {
    let scene = Scene::new();
    let mut provider = opened(None, &scene, WORKSPACE);
    for summary in [LIT, OIL, TIDE, BAKER] {
        put(&mut provider, WORKSPACE, summary);
    }
    let seven = put(&mut provider, WORKSPACE, "the ferry leaves at seven");
    let Stored { key, revision } = seven.clone();
    let (summary, rationale) = (AT_NINE.to_owned(), "the winter timetable".to_owned());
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
    let first = answers(&scene, &launcher, RELEASED, &seven);
    let is_told = |line: &String| line.contains("the winter timetable");
    assert!(first.iter().any(is_told), "{first:?}");
    assert!(scene.daemon().is_some(), "the pinned daemon still runs");
    provider.stop().expect("the pinned daemon stops");
    let pinned = pinned(&scene.data_root());
    assert_eq!(filled_by(&provider, &scene), pinned);

    own_start(&scene);
    let daemon = scene.daemon().expect("this build's daemon runs");
    daemon.kill().expect("the kill reaches the daemon");
    assert!(daemon.ends_within(WAIT), "the daemon outlived its kill");

    own_start(&scene);
    let own = answers(&scene, Path::new(OWN), SERVED, &seven);
    let own: Vec<String> = own.iter().map(|line| without_waiting(line)).collect();
    assert_eq!(own, first);
    let stopped = scene.lifecycle(&["stop"]);
    assert_eq!(stopped["reason"], "stopped", "{stopped}");

    provider.open(None).expect("the pinned daemon starts again");
    assert_eq!(filled_by(&provider, &scene), pinned);
    let again = answers(&scene, &launcher, RELEASED, &seven);
    assert_eq!(again, first);
}

/// `line` as the pinned build writes it, which knows no `waiting`: without that member of each searched source and of a
/// Read's `content`, which each have to hold it. No message waits in this root, and a look that came late does not know.
fn without_waiting(line: &str) -> String {
    let answer: Value = serde_json::from_str(line).expect("JSON");
    let reports = answer["sources"].as_array().into_iter().flatten();
    let told = (reports.chain([&answer])).filter(|place| {
        matches!(
            place["outcome"].as_str(),
            Some("complete" | "partial" | "content")
        )
    });
    let members = line.matches(r#","waiting":{"outcome":""#).count();
    assert_eq!(members, told.count(), "{line}");
    ["none", "unknown"]
        .iter()
        .fold(line.to_owned(), |bare, word| {
            bare.replace(&format!(r#","waiting":{{"outcome":"{word}"}}"#), "")
        })
}

#[test]
fn a_root_that_this_build_filled_fails_the_first_assertions() {
    let scene = Scene::new();
    let mut provider = opened(Some(Path::new(OWN)), &scene, WORKSPACE);
    put(&mut provider, WORKSPACE, LIT);
    let [build, payload] = filled_by(&provider, &scene);
    assert_ne!(build, release()["build"]["sha256"]);
    // No payload's digest reads so, the pinned one's among them.
    assert_eq!(payload, DEV_PAYLOAD);
}
