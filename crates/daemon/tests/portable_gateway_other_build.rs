//! A gateway of one build at a daemon of another, on real builds.
//!
//! The two share the internal host wire, which carries no version; the wire word shows the skew. Each test starts the
//! daemon of one build, or of one behind the other, under a data root of its own with three memories, of which two match
//! the tests' query. The other build seeds through its own seeding mode and this build through the test seeder. The other
//! build is the release's pinned one, which publishes no word, or the `eidnara-host` that `EIDNARA_OTHER_HOST` names:
//!
//! ```text
//! git worktree add --detach "$TMPDIR/other" 42fe8162c
//! (cd "$TMPDIR/other" && CARGO_TARGET_DIR="$TMPDIR/other-target" cargo build --locked -p daemon --bin eidnara-host)
//! EIDNARA_OTHER_HOST="$TMPDIR/other-target/debug/eidnara-host" \
//!     cargo test --locked -p daemon --test portable_gateway_other_build
//! ```
//!
//! `EIDNARA_OTHER_HOST` names a debug build.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use portable_conformance::{BuildProvider, Launch, Provider as _, Statement, Stored};
use serde_json::{Value, json};
use support::bound_payload::write_payload_bound_to;
use support::gateway_process::{
    GatewayProcess, TEST_SEEDER_BIN, bind, find, private_dir, read, test_seeder,
};
use support::held_calls::Scene;
use support::two_builds::{build_command, opened, put};

const OWN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-other-build";
const FIRST: &str = "the harbor lantern is lit at dusk";

/// A data root and the daemon of one build that runs under it.
struct Host {
    // The provider stops its daemon ahead of the directory's removal.
    provider: BuildProvider,
    data: PathBuf,
    matching: [Stored; 2],
    scene: Scene,
}

impl Host {
    /// Starts the daemon of the launcher `daemon`, or of the pinned build, and seeds two memories that hold both terms
    /// of `harbor lantern` and one that holds neither.
    fn started(daemon: Option<&Path>) -> Self {
        let scene = Scene::new();
        let data = scene.data_root();
        let mut provider = opened(daemon, &scene, WORKSPACE);
        let mut put = |summary: &str| put(&mut provider, WORKSPACE, summary);
        let matching = [put(FIRST), put("the harbor master keeps the lantern oil")];
        put("a ledger of tides hangs by the door");
        Self {
            provider,
            data,
            matching,
            scene,
        }
    }

    fn command(&self, bin: &Path, args: &[&str]) -> Command {
        build_command(bin, &self.data, args)
    }

    /// What a lifecycle command of this build answers under the data root.
    fn own(&self, args: &[&str]) -> Value {
        let output = (self
            .command(Path::new(OWN), args)
            .stdin(Stdio::null())
            .output())
        .expect("eidnara-host runs");
        serde_json::from_slice(&output.stdout).expect("a lifecycle command prints its answer")
    }

    fn publication(&self) -> Value {
        let file = self.data.join("eidnara/run/connection.json");
        serde_json::from_slice(&std::fs::read(file).expect("the publication")).expect("JSON")
    }

    /// Holds a gateway of the build at `bin` to what the store holds: a `complete` Find of the two memories that hold
    /// the query's terms and a Read of the first. A refused Bind answers its refusal and the gateway's log.
    fn asked(&self, bin: &Path) -> Result<(), (String, String)> {
        let mut gateway = GatewayProcess::spawn(self.command(bin, &["gateway"]));
        let bound = gateway.exchange(&bind("b-1", WORKSPACE));
        if let Some(refusal) = bound["refusal"].as_str() {
            let again = gateway.exchange(&bind("b-2", WORKSPACE));
            assert_eq!(again["refusal"], refusal);
            return Err((refusal.to_owned(), gateway.finish().2));
        }
        let handle = bound["handle"].as_str().expect("a handle");
        let found = gateway.exchange(&find("f-1", handle, "harbor lantern"));
        assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
        let mut results: Vec<_> = found["results"]
            .as_array()
            .expect("results")
            .iter()
            .map(|result| (result["key"].as_str(), result["revision"].as_u64()))
            .collect();
        results.sort_unstable();
        let mut seeded = (self.matching.each_ref())
            .map(|stored| (Some(stored.key.as_str()), Some(stored.revision)));
        seeded.sort_unstable();
        assert_eq!(results, seeded, "{found}");
        let first = &self.matching[0];
        let content = gateway.exchange(&read("r-1", handle, &first.key, first.revision));
        assert_eq!(content["outcome"], "content", "{content}");
        assert_eq!(content["content"]["summary"], FIRST, "{content}");
        let (_, _, log) = gateway.finish();
        assert!(!log.contains("another_build"), "{log}");
        Ok(())
    }
}

fn named_other() -> Option<PathBuf> {
    std::env::var_os("EIDNARA_OTHER_HOST").map(PathBuf::from)
}

/// The fixture's scratch directory and its data root are their owner's alone where the caller's umask is open, and the
/// provider takes the data root. The umask is the one of a process of its own, which runs this test again.
#[test]
fn the_fixture_is_private_under_an_open_umask() {
    const OPEN: &str = "OTHER_BUILD_UNDER_AN_OPEN_UMASK";
    if std::env::var_os(OPEN).is_none() {
        let again = Command::new("sh")
            .args(["-c", r#"umask 000 && exec "$0" --exact "$1""#])
            .arg(std::env::current_exe().expect("this test's program"))
            .arg("the_fixture_is_private_under_an_open_umask")
            .env(OPEN, "1")
            .env(TEST_SEEDER_BIN, test_seeder())
            .output()
            .expect("the test runs again");
        let said = String::from_utf8_lossy(&again.stdout);
        assert!(said.contains("1 passed; 0 failed"), "{again:?}");
        return;
    }
    let host = Host::started(Some(Path::new(OWN)));
    let scratch = host.scene.scratch.path();
    // The control: what is made with no mode of its own is open here.
    std::fs::create_dir(scratch.join("open")).expect("a directory");
    for (made, mode) in [("open", 0o777), ("", 0o700), ("data", 0o700)] {
        let found = std::fs::metadata(scratch.join(made)).expect("an entry");
        assert_eq!(found.mode() & 0o777, mode, "{made:?}");
    }
}

#[test]
fn a_gateway_and_the_commands_at_the_daemon_of_their_own_build_answer_as_ever() {
    let host = Host::started(Some(Path::new(OWN)));
    host.asked(Path::new(OWN)).expect("a bound gateway");
    let word = host_runtime::wire_digest();
    assert_eq!(host.publication()["wire_digest"], word);
    for (command, reason) in [("status", "healthy"), ("start", "already_running")] {
        let answer = host.own(&[command]);
        let said = (
            &answer["ok"],
            &answer["reason"],
            &answer["versions"]["wire"],
        );
        assert_eq!(
            said,
            (&true.into(), &reason.into(), &word.into()),
            "{answer}"
        );
    }
}

/// An existing project's memories stand behind this daemon, and this build cannot read them all. The skew is named by
/// each party, and no command but `stop` does anything to the daemon.
#[test]
fn this_build_names_the_daemon_of_another_build_and_opens_no_route_on_it() {
    let mut host = Host::started(named_other().as_deref());
    let running = host.publication();
    assert_ne!(running["wire_digest"], host_runtime::wire_digest());
    let (refusal, log) = (host.asked(Path::new(OWN))).expect_err("this build's gateway is refused");
    assert_eq!(refusal, "daemon_unreachable", "{log}");
    let lines: Vec<Value> = (log.lines())
        .map(|line| serde_json::from_str(line).expect("a log line is JSON"))
        .collect();
    let named: Vec<&Value> = (lines.iter())
        .filter(|line| line["event"] == "another_build")
        .collect();
    let message = "the daemon under this data root is of another build: close every harness of that build, stop it and start this build's";
    assert_eq!(named.len(), 1, "two refused Binds, one line: {log}");
    assert_eq!(named[0]["message"], message);
    let causes = lines.iter().filter(|line| line["cause"] == "another_build");
    assert_eq!(causes.count(), 2, "{log}");
    for command in ["status", "start"] {
        let answer = host.own(&[command]);
        let said = (&answer["ok"], &answer["state"], &answer["reason"]);
        let refused = (
            &false.into(),
            &"running".into(),
            &"incompatible_daemon".into(),
        );
        assert_eq!(said, refused, "{command}: {answer}");
        let versions = &answer["versions"];
        assert_eq!(
            versions.get("wire"),
            Some(&running["wire_digest"]),
            "{answer}"
        );
        assert_eq!(versions["daemon"], running["daemon_ver"], "{answer}");
        let is_left_alone = host.publication() == running;
        assert!(is_left_alone, "`{command}` replaced the daemon");
    }
    let stopped = host.own(&["stop"]);
    assert_eq!(
        (&stopped["ok"], &stopped["reason"]),
        (&true.into(), &"stopped".into())
    );
    // The provider's own stop finds the root stopped, which is no failure.
    host.provider.stop().expect("nothing is left to stop");
}

#[test]
fn a_gateway_of_another_build_at_this_builds_daemon_is_refused_by_its_word_or_reads_the_store() {
    let scratch = private_dir();
    let launcher = scratch.path().join("eidnara-host");
    let other = Host::started(named_other().as_deref());
    let running = other.publication();
    std::fs::copy(format!("/proc/{}/exe", running["pid"]), &launcher).expect("the launcher");
    let still_runs = other.own(&["status"])["state"] == "running" && other.publication() == running;
    assert!(still_runs, "the copy is of the daemon that was started");
    drop(other);
    let word = running["wire_digest"].as_str();
    let is_foreign = word.is_some_and(|word| word != host_runtime::wire_digest());
    let host = Host::started(Some(Path::new(OWN)));
    let asked = host.asked(&launcher);
    assert_eq!(asked.is_err(), is_foreign, "{asked:?}");
    if let Err((refusal, log)) = asked {
        assert_eq!(refusal, "daemon_unreachable", "{log}");
        assert!(log.contains(r#""cause":"another_build""#), "{log}");
    }
}

/// Two packages that hold one program and say another thing beside it: they share the wire word and differ in the digest of
/// their manifests. The daemon runs the first one's payload. What goes by the wire word alone serves the second one's
/// gateway from it, erases through it and calls it healthy, and each fails here.
#[test]
fn a_program_of_one_payload_asks_nothing_of_a_daemon_that_runs_another_of_the_same_word() {
    let scene = Scene::new();
    let data = scene.data_root();
    let package = |name: &str| {
        let dir = scene.scratch.path().join(name);
        let digest = write_payload_bound_to(&dir, Path::new(OWN), name);
        // A package's manifest ends with a newline, which its digest leaves out.
        let manifest = dir.join("payload-manifest.json");
        let text = std::fs::read_to_string(&manifest).expect("the manifest");
        std::fs::write(&manifest, text + "\n").expect("its last newline");
        (dir.join("payload/bin/eidnara-host"), dir, digest)
    };
    let (own, dir, digest) = package("the first");
    let (other, ..) = package("the second");
    let launch = Launch {
        launcher: own.clone(),
        start_args: vec![
            "--payload-dir".into(),
            dir.into_os_string(),
            "--payload-manifest-digest".into(),
            digest.into(),
        ],
        env: vec![("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into())],
    };
    let mut provider = BuildProvider::new(launch, &data).expect("the build's provider");
    provider.open(None).expect("the daemon starts");
    (provider.seed(&Statement::workspace(WORKSPACE))).expect("the workspace is stated");
    // The seeding mode of the same package writes: its daemon is its own.
    let stored = put(&mut provider, WORKSPACE, FIRST);

    let asked = |program: &Path| {
        let mut gateway = GatewayProcess::spawn(build_command(program, &data, &["gateway"]));
        let bound = gateway.exchange(&bind("b-1", WORKSPACE));
        let again = gateway.exchange(&bind("b-2", WORKSPACE));
        let lines: Vec<Value> = (gateway.finish().2.lines())
            .map(|line| serde_json::from_str(line).expect("a log line is JSON"))
            .collect();
        (bound, again, lines)
    };
    let ran = |program: &Path, args: &[&str]| {
        let output = (build_command(program, &data, args).stdin(Stdio::null()))
            .output()
            .expect("the program runs");
        let said = String::from_utf8_lossy(&output.stderr).into_owned();
        (output.status.code(), output.stdout, said)
    };
    let status = |program: &Path| {
        let (code, answer, said) = ran(program, &["status"]);
        let answer: Value = serde_json::from_slice(&answer).expect("the status is JSON");
        // A refusal's line on standard error begins with the reason of the answer.
        let reason = answer["reason"].as_str().expect("a reason").to_owned();
        assert_eq!(
            said.contains(&format!("eidnara-host: {reason}: ")),
            code != Some(0),
            "{said}"
        );
        (code, answer["state"].clone(), reason)
    };
    let key = stored.key.as_str();
    let erase = [
        "workspace",
        "erase-record",
        "--workspace",
        WORKSPACE,
        "--key",
        key,
        "--operator",
        "me",
    ];
    let memory = json!({"category": "FACT", "summary": "a second one", "rationale": "", "source_kind": "assistant", "lineage": "eidnara_memory"});
    let seed = json!({"workspace": WORKSPACE, "write": {"put": {"name": "m-2", "memory": memory}}});
    let seed = seed.to_string();

    let (bound, again, log) = asked(&other);
    for refused in [bound, again] {
        assert_eq!(
            refused["refusal"], "daemon_unreachable",
            "{refused} {log:?}"
        );
    }
    let named = log.iter().filter(|line| line["event"] == "another_build");
    assert_eq!(named.count(), 1, "two refused Binds, one line: {log:?}");
    let causes = log.iter().filter(|line| line["cause"] == "another_build");
    assert_eq!(causes.count(), 2, "{log:?}");
    let refused = (Some(1), json!("running"), "incompatible_daemon".to_owned());
    assert_eq!(status(&other), refused);
    for args in [
        &erase[..],
        &["search", "status"],
        &["gateway", "--seed", &seed],
    ] {
        let (code, _, said) = ran(&other, args);
        let is_named = said.contains("another_build") || said.contains("is of another build");
        assert_eq!((code, is_named), (Some(1), true), "{args:?}: {said}");
    }

    // The package whose payload runs is served, and so is a program that stands in no package, whose log says by what it goes.
    for (program, build_check) in [(own.as_path(), None), (Path::new(OWN), Some("wire_word"))] {
        let (bound, _, log) = asked(program);
        assert!(bound["handle"].is_string(), "{bound} {log:?}");
        assert_eq!(
            log[0].get("build_check"),
            build_check.map(Value::from).as_ref(),
            "{log:?}"
        );
        assert_eq!(status(program).0, Some(0));
    }
    let (_, line, said) = ran(&own, &erase);
    assert!(
        !line.is_empty(),
        "the memory still stood and is erased: {said}"
    );
    provider.stop().expect("the daemon stops");
}
