//! The conformance suite on a real build: the conformance crate's build provider starts this crate's own
//! `eidnara-host`, with a development payload, as child processes under a data root of the test's own, and runs
//! every case file of the release; and the reference client, an example program of the conformance crate, completes
//! Bind, Find and Read against the started build. Like the lifecycle tests that start the binary, this file compiles
//! for Linux on x86-64 with glibc alone, where the development payload's self-exec gate is read.
//!
//! The build identity is checked against the binary's SHA-256 computed here with `sha2`, beside the provider's own
//! `sha256sum`.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::collections::HashSet;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use portable_conformance::{
    BuildProvider, CaseResult, Launch, Memory, Needed, Provider, ProviderError, Sent, Statement,
    StoreState, fixtures_dir, load_cases, run, run_dir,
};
use portable_contract::{
    BindAnswer, BindRequest, CONTRACT_VERSION, FindAnswer, FindRequest, MemoryContent, Operation,
    ReadAnswer, ReadRequest,
};
use serde_json::Value;
use sha2::Digest as _;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The host revision the test passes in, which the report names.
const HOST_REVISION: &str = "daemon-crate-conformance-test";

/// A data root behind a symbolic link, a development payload and the launch of this crate's binary over it.
struct Build {
    scratch: tempfile::TempDir,
}

impl Build {
    fn new() -> Self {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        std::fs::set_permissions(
            payload.join("bin/tool"),
            std::fs::Permissions::from_mode(0o700),
        )
        .expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        std::os::unix::fs::symlink(scratch.path().join("data"), scratch.path().join("link"))
            .expect("a link to the data root");
        Self { scratch }
    }

    /// The data root's real path.
    fn data_root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }

    /// A provider over this crate's binary, given the data root through its link.
    fn provider(&self) -> BuildProvider {
        let payload = self.scratch.path().join("payload");
        let launch = Launch {
            launcher: BIN.into(),
            start_args: vec!["--payload-dir".into(), payload.into_os_string()],
            env: vec![
                ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
            ],
        };
        BuildProvider::new(launch, &self.scratch.path().join("link")).expect("the provider")
    }

    /// The lifecycle state `status` reads under the data root.
    fn state(&self) -> String {
        state(&self.data_root())
    }
}

/// The lifecycle state `status` reads under `data_root`.
fn state(data_root: &Path) -> String {
    let output = Command::new(BIN)
        .arg("status")
        .env_clear()
        .env("XDG_DATA_HOME", data_root)
        .output()
        .expect("status runs");
    let value: Value = serde_json::from_slice(&output.stdout).expect("status prints JSON");
    value["state"].as_str().expect("a state").to_owned()
}

fn derived_find() -> Needed {
    Needed {
        source: "derived".to_owned(),
        operation: Operation::Find,
    }
}

/// CF1, C3, RT1, the isolation cases and the store's outage on a real build, with its data root given through a
/// symbolic link: every case passes but the `stale` cases, which need the derived source the build does not list and
/// are the report's whole not-served list. The report names the contract version, the binary's SHA-256 and the host
/// revision passed in, and is written beside the test's target files. No daemon is left behind the run.
#[test]
fn every_case_file_passes_on_a_real_build_but_the_stale_cases_which_are_not_served() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let stale: HashSet<String> = (cases.iter())
        .filter(|case| case.capability == Some(derived_find()))
        .map(|case| case.name.clone())
        .collect();
    assert!(!stale.is_empty(), "a case needs the derived source");
    let build = Build::new();
    let mut provider = build.provider();
    let began = Instant::now();
    let report = run_dir(&mut provider, &fixtures_dir(), HOST_REVISION).expect("the cases load");
    let took = began.elapsed();
    drop(provider);
    let written = Path::new(env!("CARGO_TARGET_TMPDIR")).join("portable-build-report.json");
    let text = serde_json::to_string_pretty(&report).expect("the report encodes");
    std::fs::write(&written, text).expect("the report is written");
    println!(
        "the suite ran in {:.1} s; its report: {}",
        took.as_secs_f64(),
        written.display()
    );
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    assert_eq!(report.contract_version, CONTRACT_VERSION);
    let binary = std::fs::read(BIN).expect("the binary reads");
    assert_eq!(report.build, format!("{:x}", sha2::Sha256::digest(binary)));
    assert_eq!(report.host_revision, HOST_REVISION);
    assert_eq!(report.cases.len(), cases.len());
    let mismatched: Vec<String> = (report.cases.iter())
        .filter(|case| {
            let expected = if stale.contains(&case.name) {
                CaseResult::NotServed {
                    capability: derived_find(),
                }
            } else {
                CaseResult::Pass
            };
            case.result != expected
        })
        .map(|case| format!("{}: {:?}", case.name, case.result))
        .collect();
    assert!(mismatched.is_empty(), "{mismatched:#?}");
    let not_served: HashSet<String> = (report.not_served.iter())
        .map(|case| case.case.clone())
        .collect();
    assert_eq!(not_served, stale);
    assert!(report.listed_but_not_served.is_empty() && report.passed);
}

/// The conformance crate's reference client, built here, since a test run of this crate alone builds no example of
/// another package.
fn reference_client() -> PathBuf {
    let output = Command::new(env!("CARGO"))
        .args(["build", "--locked", "-p", "portable-conformance"])
        .args(["--example", "reference_client", "--message-format=json"])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .expect("cargo runs");
    assert!(output.status.success(), "{output:?}");
    let printed = String::from_utf8(output.stdout).expect("UTF-8 messages");
    (printed.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|message| {
            message["reason"] == "compiler-artifact"
                && message["target"]["name"] == "reference_client"
        })
        .and_then(|message| message["executable"].as_str().map(PathBuf::from))
        .expect("cargo names the reference client's executable")
}

/// Runs the reference client against the gateway of `eidnara-host` under `data_root` and returns its exit code
/// and the JSON lines it printed.
fn run_client(client: &Path, data_root: &Path, workspace: &str, query: &str) -> (i32, Vec<Value>) {
    let output = Command::new(client)
        .args([workspace, query, BIN, "gateway"])
        .env_clear()
        .env("XDG_DATA_HOME", data_root)
        .output()
        .expect("the reference client runs");
    let printed = String::from_utf8(output.stdout).expect("UTF-8 output");
    let lines = (printed.lines())
        .map(|line| serde_json::from_str(line).expect("each line is JSON"))
        .collect();
    (output.status.code().expect("an exit code"), lines)
}

/// RT1 and O1.4: the reference client, with no harness and no model, binds a workspace the provider seeded, finds
/// its memory with complete coverage and reads the seeded text under the key and revision Find returned, and exits
/// with 0; once the daemon is stopped, its Bind is refused `daemon_unreachable` and it exits with 1.
#[test]
fn the_reference_client_completes_bind_find_and_read_and_fails_with_no_daemon() {
    let client = reference_client();
    let build = Build::new();
    let mut provider = build.provider();
    provider.open(None).expect("the build starts");
    let workspace = "ws-reference";
    let statement = Statement::Workspace {
        workspace: workspace.to_owned(),
        directory: None,
        existing_project: false,
        resolves: true,
    };
    provider.seed(&statement).expect("the workspace is stated");
    let content = MemoryContent {
        category: "FACT".to_owned(),
        summary: "the lantern rests under the third stair".to_owned(),
        rationale: "seeded for the reference client".to_owned(),
    };
    let memory = Memory {
        content: content.clone(),
        writer: "assistant".to_owned(),
        lineage: "reference".to_owned(),
    };
    let put = Statement::Put {
        workspace: workspace.to_owned(),
        memory,
    };
    let stored = (provider.seed(&put).expect("the memory is seeded")).expect("a put stores a pair");
    let (code, lines) = run_client(&client, &build.data_root(), workspace, "lantern stair");
    assert_eq!(code, 0, "{lines:?}");
    let [bound, found, read] = lines.as_slice() else {
        panic!("three answers: {lines:?}");
    };
    assert_eq!(bound["scope"]["workspace"], workspace, "{bound}");
    assert!(bound["handle"].is_string(), "{bound}");
    assert_eq!(found["results"][0]["key"], stored.key.as_str(), "{found}");
    assert_eq!(found["results"][0]["revision"], stored.revision, "{found}");
    let complete =
        serde_json::json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    assert_eq!(found["sources"], complete, "{found}");
    assert_eq!(read["outcome"], "content", "{read}");
    assert_eq!(read["revision"], stored.revision, "{read}");
    assert_eq!(
        read["content"],
        serde_json::to_value(&content).unwrap(),
        "{read}"
    );
    provider.stop().expect("the daemon stops");
    assert_eq!(build.state(), "stopped");
    let (code, lines) = run_client(&client, &build.data_root(), workspace, "lantern stair");
    assert_eq!(code, 1, "{lines:?}");
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["refusal"], "daemon_unreachable", "{lines:?}");
}

/// A statement longer than one process argument is seeded in parts, each behind its own `--seed` flag, and cut at
/// character boundaries: a memory whose rationale holds 70,000 three-byte characters, 210,000 bytes, is found and
/// read back whole.
#[test]
fn a_statement_longer_than_one_argument_is_seeded_in_parts() {
    let rationale = "\u{20ac}".repeat(70_000);
    let case = serde_json::json!({"name": "long", "steps": [
        {"workspace": {"name": "a"}},
        {"put": {"memory": "long", "workspace": "a", "category": "DECISION", "summary": "golf",
            "rationale": rationale, "writer": "assistant", "lineage": "long"}},
        {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
            "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}},
        {"find": {"gateway": "g", "query": "golf", "sources": ["memory"], "limit": 5, "deadline_ms": 5000,
            "expect": {"count": 1, "includes": ["long"]}}},
        {"read": {"gateway": "g", "source": "memory", "key": {"latest": "long"}, "deadline_ms": 5000,
            "expect": {"outcome": "content", "memory": "long"}}}
    ]});
    let case = serde_json::from_value(case).expect("a case");
    let build = Build::new();
    let report = run(&mut build.provider(), &[case], HOST_REVISION);
    assert_eq!(report.cases[0].result, CaseResult::Pass, "{report:?}");
}

/// A case the build answers but whose expectation it does not meet: the store holds one match, the case expects two.
const UNMET: &str = r#"{"name": "unmet", "capability": {"source": "memory", "operation": "find"}, "steps": [
    {"workspace": {"name": "a"}},
    {"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "echo", "rationale": "", "writer": "assistant", "lineage": "unmet"}},
    {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1], "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}},
    {"find": {"gateway": "g", "query": "echo", "sources": ["memory"], "limit": 5, "deadline_ms": 1000, "expect": {"count": 2}}}
]}"#;

/// A provider that panics at its first Find, once its daemon runs.
struct PanicsAtFind {
    inner: BuildProvider,
    data_root: PathBuf,
}

impl Provider for PanicsAtFind {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }
    fn open(
        &mut self,
        scan_bound: Option<u32>,
    ) -> Result<portable_conformance::Opened, ProviderError> {
        self.inner.open(scan_bound)
    }
    fn seed(
        &mut self,
        statement: &Statement,
    ) -> Result<Option<portable_conformance::Stored>, ProviderError> {
        self.inner.seed(statement)
    }
    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }
    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.inner.bind(gateway, request)
    }
    fn find(&mut self, _: &str, _: &Sent<FindRequest>) -> Result<FindAnswer, ProviderError> {
        assert_eq!(state(&self.data_root), "running");
        panic!("a case panics");
    }
    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.inner.read(gateway, request)
    }
    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
}

/// No daemon of the provider stays running behind a run whose case fails, nor behind a case that panics, whose
/// unwinding drops the provider.
#[test]
fn no_daemon_is_left_behind_a_failing_run_or_a_case_that_panics() {
    let build = Build::new();
    let cases = build.scratch.path().join("cases");
    std::fs::create_dir(&cases).expect("a case directory");
    std::fs::write(cases.join("unmet.json"), UNMET).expect("the case file");
    let mut provider = build.provider();
    let report = run_dir(&mut provider, &cases, HOST_REVISION).expect("the case loads");
    assert!(
        matches!(&report.cases[0].result, CaseResult::Fail { reason, .. } if reason.contains("not 2")),
        "{report:?}"
    );
    drop(provider);
    assert_eq!(
        build.state(),
        "stopped",
        "a failing run left its daemon running"
    );

    let build = Build::new();
    let case = load_cases(&cases).expect("the case loads");
    let mut panicking = PanicsAtFind {
        inner: build.provider(),
        data_root: build.data_root(),
    };
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _ = run(&mut panicking, &case, HOST_REVISION);
    }));
    assert!(unwound.is_err(), "the case panics");
    assert_eq!(
        build.state(),
        "stopped",
        "a panicking case left its daemon running"
    );
}

/// The product refuses a data root below a directory others may write without the sticky bit, so the provider
/// names such a root as unusable before any daemon starts, and takes it once the directory is sticky.
#[test]
fn a_data_root_below_a_directory_others_may_write_is_refused_before_any_start() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let open = scratch.path().join("open");
    std::fs::create_dir_all(open.join("data")).expect("the data root");
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).expect("the mode");
    let launch = || Launch {
        launcher: BIN.into(),
        ..Launch::default()
    };
    let refused = BuildProvider::new(launch(), &open.join("data")).err();
    assert!(
        refused
            .as_ref()
            .is_some_and(|error| error.0.contains("unusable")),
        "{refused:?}"
    );
    assert!(!open.join("data/eidnara").exists());
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o1777)).expect("the mode");
    BuildProvider::new(launch(), &open.join("data")).expect("a sticky directory is usable");
}

/// A launcher that records each command line under the data root and answers as the lifecycle commands do.
const RECORDING_LAUNCHER: &str = r#"#!/bin/sh
echo "$*" >> "$XDG_DATA_HOME/calls"
case "$1" in
  start) echo '{"ok":true,"state":"running"}' ;;
  stop) echo '{"ok":true,"state":"stopped"}' ;;
  search) echo '{"state":{"reason":"ready"}}' ;;
esac
"#;

/// A release's build file, the base32 text of a `tar.xz`, is decoded and unpacked: the provider starts the
/// launcher inside it with the payload directory inside it and the SHA-256 of the payload manifest without its
/// trailing newline, names the file's SHA-256 as the build, and stops the launcher at its end.
#[test]
fn a_build_file_is_unpacked_and_started_with_its_payload_manifests_digest() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let tree = scratch.path().join("tree");
    std::fs::create_dir_all(tree.join("bin")).expect("the archive's bin directory");
    std::fs::create_dir_all(tree.join("payload")).expect("the archive's payload directory");
    std::fs::write(tree.join("bin/launcher"), RECORDING_LAUNCHER).expect("the launcher");
    std::fs::set_permissions(
        tree.join("bin/launcher"),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("the launcher's mode");
    let manifest = b"{\"schema\":\"a manifest\"}";
    let mut written = manifest.to_vec();
    written.push(b'\n');
    std::fs::write(tree.join("payload/payload-manifest.json"), written).expect("the manifest");
    let archive = scratch.path().join("build.tar.xz");
    let packed = Command::new("tar")
        .arg("-cJf")
        .arg(&archive)
        .arg("-C")
        .arg(&tree)
        .args(["bin", "payload"])
        .status()
        .expect("tar runs");
    assert!(packed.success());
    let encoded = Command::new("base32")
        .arg(&archive)
        .output()
        .expect("base32 runs");
    assert!(encoded.status.success());
    let build_file = scratch.path().join("build.txt");
    std::fs::write(&build_file, &encoded.stdout).expect("the build file");
    let data = scratch.path().join("data");
    std::fs::create_dir(&data).expect("the data root");
    let mut provider = BuildProvider::from_build_file(
        &build_file,
        Path::new("bin/launcher"),
        Path::new("payload"),
        Vec::new(),
        &data,
    )
    .expect("the build file unpacks");
    assert_eq!(
        provider.build_identity(),
        format!("{:x}", sha2::Sha256::digest(&encoded.stdout))
    );
    provider.open(None).expect("the launcher starts");
    drop(provider);
    let calls = std::fs::read_to_string(data.join("calls")).expect("the launcher ran");
    let calls: Vec<&str> = calls.lines().collect();
    let [start, search, stop] = calls.as_slice() else {
        panic!("{calls:?}");
    };
    let digest = format!("{:x}", sha2::Sha256::digest(manifest));
    let (head, payload) = (start.split_once(" --payload-dir ")).expect("a payload argument");
    assert_eq!(head, "start");
    let (payload, named) =
        (payload.split_once(" --payload-manifest-digest ")).expect("a digest argument");
    assert!(payload.ends_with("/build/payload"), "{payload}");
    assert_eq!(named, digest);
    assert_eq!((*search, *stop), ("search status", "stop"));
    assert!(
        !Path::new(payload).exists(),
        "the unpacked build is removed with the provider"
    );
}
