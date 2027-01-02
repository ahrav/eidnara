//! The conformance suite on a real build: the conformance crate's build provider starts this crate's own
//! `eidnara-host`, with a development payload, as child processes under a data root of the test's own, and runs
//! every case file of the release; and the reference client, an example program of the conformance crate, completes
//! Bind, Find and Read against the started build. The release set runs a second time through the contract crate's
//! client in front of the build provider, and through that client with each of the planted faults of
//! `portable-conformance/tests/faulty`. Like the lifecycle tests that start the binary, this file compiles
//! for Linux on x86-64 with glibc alone, where the development payload's self-exec gate is read. It also runs the lane
//! of generated sequences on a real build, with the generator and runner of `portable_gateway/sequences.rs`, which the
//! `portable_gateway` tests share and whose in-memory half, the planted defects, stands there.
//!
//! The provider seeds through the launcher it is given, so these tests give it one that hands `gateway --seed` to the test
//! seeder and every other call to the binary, and whose text holds the SHA-256 of the binary's bytes. The build identity
//! is checked against that launcher's SHA-256, and the launcher's text against the binary's, each computed here with
//! `sha2`, beside the provider's and the launcher's own `sha256sum`.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

#[path = "support/cargo_build.rs"]
mod cargo_build;
#[allow(dead_code)]
#[path = "support/data_files.rs"]
mod data_files;
#[path = "support/data_root.rs"]
mod data_root;
#[allow(dead_code)]
#[path = "support/gateway_process.rs"]
mod gateway_process;
#[path = "portable_build/host_records.rs"]
mod host_records;
#[path = "portable_build/host_references.rs"]
mod host_references;
#[path = "portable_build/resumed.rs"]
mod resumed;
#[path = "portable_gateway/resumed_task.rs"]
mod resumed_task;
#[path = "portable_gateway/sequences.rs"]
mod sequences;
#[path = "portable_build/shared_cases.rs"]
mod shared_cases;
#[path = "portable_gateway/six_scopes.rs"]
mod six_scopes;
#[path = "portable_build/stating.rs"]
mod stating;
#[path = "portable_gateway/version_2.rs"]
mod version_2;
#[path = "portable_build/writer.rs"]
mod writer;

use std::collections::HashSet;
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{
    DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _,
};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use cargo_build::example_of;
use gateway_process::{
    GatewayProcess, TEST_SEEDER_BIN, private_dir, seeding_launcher, shell_word, test_seeder,
};
use portable_conformance::{
    BindExpect, BuildProvider, CAUTIONED_SOURCE, Case, CaseReport, CaseResult, Caution, Lacked,
    Launch, Memory, Needed, Provider, ProviderError, Routes, ScriptedProvider, Sent, SentCapture,
    Statement, Step, StoreState, Stored, ThroughClient, ThroughProgram, comparison, fixtures_dir,
    fixtures_version_2_dir, load_cases, run, run_dir, run_with_marks,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, CONTRACT_VERSION, Client, Coverage, DEADLINE_MS, EndBody,
    EndRequest, FindAnswer, FindBody, FindRequest, FindResult, Freshness, MemoryContent, Operation,
    ReachBody, ReachOutcome, ReachRequest, ReachSource, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest, ReferForm, Refusal, Request, RetireForm, SourceReport, WriteForm, WriteRequest,
    decode_request,
};
use sequences::sent;
use serde_json::{Map, Value, json};
use sha2::Digest as _;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The host revision the test passes in, which the report names.
const HOST_REVISION: &str = "daemon-crate-conformance-test";

/// A data root behind a symbolic link, a development payload and the launch of this crate's binary over it, with the
/// test seeder in the place of its seeding mode.
struct Build {
    scratch: tempfile::TempDir,
    /// The launcher that hands `gateway --seed` to the test seeder, made at its first use.
    launcher: OnceLock<PathBuf>,
}

/// Writes `text` as a new program at `path`, executable for its owner alone from its first moment.
fn write_program(path: &Path, text: &str) {
    let mut file = (std::fs::OpenOptions::new().write(true).create_new(true))
        .mode(0o700)
        .open(path)
        .expect("a new program");
    file.write_all(text.as_bytes()).expect("the program's text");
}

impl Build {
    /// The scratch directory and the data root in it are their owner's alone from their first moment, under any umask.
    fn new() -> Self {
        let scratch = private_dir();
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        write_program(&payload.join("bin/tool"), "#dev-binary-bytes");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        (std::fs::DirBuilder::new().mode(0o700))
            .create(scratch.path().join("data"))
            .expect("the data root");
        std::os::unix::fs::symlink(scratch.path().join("data"), scratch.path().join("link"))
            .expect("a link to the data root");
        let launcher = OnceLock::new();
        Self { scratch, launcher }
    }

    /// The data root's real path.
    fn data_root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }

    /// A provider over [`Build::launch`], given the data root through its link.
    fn provider(&self) -> BuildProvider {
        BuildProvider::new(self.launch(), &self.scratch.path().join("link")).expect("the provider")
    }

    fn launcher(&self) -> &Path {
        let make = || seeding_launcher(self.scratch.path());
        self.launcher.get_or_init(make)
    }

    fn launch(&self) -> Launch {
        let payload = self.scratch.path().join("payload");
        Launch {
            launcher: self.launcher().to_owned(),
            start_args: vec!["--payload-dir".into(), payload.into_os_string()],
            env: vec![
                ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
            ],
        }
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

/// The build's fixture is its owner's alone where the caller's umask is open, and the provider takes it. The umask is the
/// one of a process of its own, which runs this test again.
#[test]
fn the_builds_fixture_is_private_under_an_open_umask() {
    const OPEN: &str = "PORTABLE_BUILD_UNDER_AN_OPEN_UMASK";
    if std::env::var_os(OPEN).is_none() {
        // Built ahead of the open umask, under which a build would leave its files open to everyone, and handed on.
        let seeder = test_seeder();
        let again = Command::new("sh")
            .args(["-c", r#"umask 000 && exec "$0" --exact "$1""#])
            .arg(std::env::current_exe().expect("this test's program"))
            .arg("the_builds_fixture_is_private_under_an_open_umask")
            .env(OPEN, "1")
            .env(TEST_SEEDER_BIN, seeder)
            .output()
            .expect("the test runs again");
        let said = String::from_utf8_lossy(&again.stdout);
        assert!(said.contains("1 passed; 0 failed"), "{again:?}");
        return;
    }
    let build = Build::new();
    let scratch = build.scratch.path();
    // The control: what is made with no mode of its own is open here.
    std::fs::create_dir(scratch.join("open")).expect("a directory");
    for (made, mode) in [
        ("open", 0o777),
        ("", 0o700),
        ("data", 0o700),
        ("payload/bin/tool", 0o700),
    ] {
        let found = std::fs::metadata(scratch.join(made))
            .expect("an entry")
            .mode();
        assert_eq!(found & 0o777, mode, "{made:?}");
    }
    drop(build.provider());
}

fn derived_find() -> Needed {
    Needed {
        source: "derived".to_owned(),
        operation: Operation::Find,
    }
}

fn cautioned_find() -> Needed {
    Needed {
        source: CAUTIONED_SOURCE.to_owned(),
        operation: Operation::Find,
    }
}

/// The names of the case files at `files` of the release's directory.
fn case_names(files: &[&str]) -> Vec<String> {
    (files.iter())
        .map(|file| {
            let text = std::fs::read_to_string(fixtures_dir().join(format!("{file}.json")));
            let case: Value = serde_json::from_str(&text.expect("a case file")).expect("a case");
            case["name"].as_str().expect("a case name").to_owned()
        })
        .collect()
}

/// CF1, C3, RT1, the isolation cases and the store's outage on a real build, with its data root given through a
/// symbolic link: every case passes but the five `stale` cases, which need the derived source the build does not
/// list, and the cautions file and the three files that hide a memory, which need Find on the cautioned source it does not
/// list; named here by their files, they are the report's whole not-served list. A case behind the outage passes on a
/// store that is up again. The report names the contract version, the SHA-256 of the launcher the provider is given,
/// whose text names the binary by its path and by the SHA-256 of its bytes, so that the identity moves with the binary,
/// and the host revision passed in, and is written beside the test's target files. No daemon is left behind the run.
#[test]
fn every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let stale_files = [
        "find-stale",
        "find-stale-corrected",
        "find-stale-retired",
        "find-stale-scan-bound",
        "shared-case-2-delayed-search",
    ];
    let stale: HashSet<String> = case_names(&stale_files).into_iter().collect();
    for case in cases.iter().filter(|case| stale.contains(&case.name)) {
        assert_eq!(case.capability, Some(derived_find()), "{}", case.name);
    }
    let marked_files = [
        "label-cautioned",
        "hide",
        "host-records-beside-hidden",
        "shared-case-3-fresh-run-behind-a-hide",
    ];
    let marked: HashSet<String> = case_names(&marked_files).into_iter().collect();
    let lacking = |name: &String| {
        (stale.contains(name).then(derived_find))
            .or_else(|| marked.contains(name).then(cautioned_find))
    };
    let [outage] = case_names(&["unavailable"]).try_into().expect("one name");
    let outage = (cases.iter())
        .position(|case| case.name == outage)
        .expect("the outage case");
    let build = Build::new();
    let mut provider = build.provider();
    provider.name_program(Path::new(BIN)).expect("the binary");
    let began = Instant::now();
    let report = run_dir(&mut provider, &fixtures_dir(), HOST_REVISION).expect("the cases load");
    let took = began.elapsed();
    provider
        .stop()
        .expect("the last case's gateways close and the daemon stops");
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
    let launcher = std::fs::read_to_string(build.launcher()).expect("the launcher reads");
    assert!(launcher.contains(&shell_word(BIN)), "{launcher}");
    let binary = std::fs::read(BIN).expect("the binary reads");
    let binary = sha256(binary);
    assert!(
        launcher.contains(&format!("sha256 {binary}\n")),
        "{launcher}"
    );
    assert_eq!(report.program, Some(binary));
    assert_eq!(
        report.build,
        format!("{:x}", sha2::Sha256::digest(launcher))
    );
    assert_eq!(report.host_revision, HOST_REVISION);
    assert_eq!(report.cases.len(), cases.len());
    let mismatched: Vec<String> = (report.cases.iter())
        .filter(|case| {
            let expected = match lacking(&case.name) {
                Some(capability) => CaseResult::NotServed {
                    capability: Lacked::Capability(capability),
                },
                None => CaseResult::Pass,
            };
            case.result != expected
        })
        .map(|case| format!("{}: {:?}", case.name, case.result))
        .collect();
    assert!(mismatched.is_empty(), "{mismatched:#?}");
    let not_served: HashSet<String> = (report.not_served.iter())
        .map(|case| case.case.clone())
        .collect();
    assert_eq!(not_served, &stale | &marked);
    assert!(report.listed_but_not_served.is_empty() && report.passed);
    let after = (report.cases.iter()).skip(outage + 1);
    assert!(
        after.filter(|case| case.result == CaseResult::Pass).count() > 0,
        "a case behind the outage"
    );
}

/// One run of a real build over nine files through a provider that states a caution and a hide by the product's own
/// events, by the suite's function for such a provider. Seven pass, the cautions file, the host's own records beside a
/// hidden memory and shared case 3 behind a hide among them, which a `run` reports as not served. Two are not served:
/// `hide.json` for its own Find on the cautioned source, and shared case 2's delayed search for Find on the derived one.
///
/// So a scripted provider and a real build both run fourteen of the fifteen shared files: the five here and the nine of version
/// 2, which `every_case_of_version_2_that_a_real_build_serves_passes_on_it` runs. The delayed search is the one named
/// exception: this build searches the records themselves, so no derived state of it can lag, and by the contract no
/// build of release 1 reaches `stale`.
///
/// Rejects a build that returns a hidden memory to a Find or a Read, or a memory under a caution without its label; a
/// suite that drops the need of a Find's own source; and a count of the files here that leaves the exception out.
#[test]
fn a_real_build_that_is_stated_a_caution_and_a_hide_passes_seven_of_nine_files() {
    let passing = [
        "label-cautioned",
        "host-records-beside-hidden",
        "shared-case-2-in-a-repository-shared-record",
        "shared-case-2-outside-a-repository",
        "shared-case-3-fresh-run-behind-a-hide",
        "shared-case-3-fresh-run-behind-a-retirement",
        "shared-case-3-replay-and-fresh-work",
    ];
    let not_served = [
        ("hide", Lacked::Capability(cautioned_find())),
        (
            "shared-case-2-delayed-search",
            Lacked::Capability(derived_find()),
        ),
    ];
    let mut expected: Vec<(&str, CaseResult)> = passing.map(|file| (file, CaseResult::Pass)).into();
    expected
        .extend(not_served.map(|(file, capability)| (file, CaseResult::NotServed { capability })));
    let files: Vec<&str> = expected.iter().map(|(file, _)| *file).collect();
    let names = case_names(&files);
    let mut cases = load_cases(&fixtures_dir()).expect("the case files load");
    cases.retain(|case| names.contains(&case.name));
    let build = Build::new();
    let mut provider = stating::Stating::new(&build);
    let report = run_with_marks(&mut provider, &cases, HOST_REVISION);
    provider
        .stop()
        .expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    assert_eq!(report.cases.len(), expected.len());
    for ((file, expected), name) in expected.iter().zip(&names) {
        let mut cases = report.cases.iter();
        let case = cases.find(|case| case.name == *name).expect(file);
        assert_eq!(case.result, *expected, "{file}");
    }
    assert!(report.passed);
}

/// The test provider marks the pair that a statement names, on this run's daemon alone. It refuses, each ahead of a
/// connect, a caution and a hide of the pair ahead of a correction, a hide of an existing project's memory, of a
/// principal's own and behind its own stop, and it dials no socket that a publication names outside the root; the control
/// is a hide of the corrected pair, which is filed: behind it the store's log holds one commit of a plugin's more than
/// behind the seeds. The provider hands a restart on, and the daemon behind it denies a caution of the hidden memory, which
/// the provider takes for no filed mark. Rejects a provider that marks by the key alone, one that asks no
/// guard, whose error behind the stop is a failed connect's, one that sends such a memory to another root or principal,
/// whose error is the daemon's, one that dials where a copied publication leads, one that sends an event a second time
/// under a further request id, one that answers yes to a restart and starts no daemon, and one that takes any available
/// answer for a filed mark.
#[test]
fn a_mark_is_filed_on_the_pair_it_names_and_on_this_runs_daemon_alone() {
    let build = Build::new();
    let mut provider = stating::Stating::new(&build);
    let opened = provider.open(None).expect("the build starts");
    let mapped = Statement::Workspace {
        workspace: "mapped".to_owned(),
        directory: Some(format!("{}/p", opened.root)),
        existing_project: true,
        resolves: true,
        has_repository: true,
    };
    for workspace in [Statement::workspace("plain"), mapped] {
        provider.seed(&workspace).expect("a workspace");
    }
    let mut put = |workspace: &str| {
        let stored = provider.seed(&recorded_put(workspace));
        stored.expect("a put").expect("a pair")
    };
    let [first, of_a_project] = ["plain", "mapped"].map(&mut put);
    let mut own = recorded_put("plain");
    if let Statement::Put { memory, .. } = &mut own {
        (memory.author, memory.own) = (Some("alice".to_owned()), true);
    }
    let own = provider.seed(&own).expect("a principal's own put");
    let own = own.expect("a pair");
    let correct = Statement::Correct {
        key: first.key.clone(),
        revision: first.revision,
        summary: "kilo".to_owned(),
        rationale: "corrected".to_owned(),
    };
    let latest = provider.seed(&correct).expect("a correction");
    let latest = latest.expect("a pair");
    // The commits of a plugin's in the log of the kernel's store: a seed is one, and so is each event that reaches it.
    let commits = || {
        let store = "eidnara/context/kernel/kernel.sqlite";
        let store = build.data_root().join(store);
        let read_only = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
        let store = rusqlite::Connection::open_with_flags(store, read_only);
        let store = store.expect("the kernel's store opens");
        let count = "SELECT COUNT(*) FROM commit_log WHERE producer = 'plugin'";
        let count = store.query_row(count, [], |row| row.get::<_, i64>(0));
        count.expect("the store's log")
    };
    let seeded = commits();
    let hide = |Stored { key, revision }: &Stored| Statement::Hide {
        key: key.clone(),
        revision: *revision,
    };
    let caution = |caution| Statement::Caution {
        key: first.key.clone(),
        revision: first.revision,
        caution,
    };
    let of_no_pair = "no memory is stored under that pair";
    for (refused, words) in [
        (caution(Caution::Outdated), of_no_pair),
        (caution(Caution::Disputed), of_no_pair),
        (hide(&first), of_no_pair),
        (hide(&of_a_project), "an existing project's memory"),
        (hide(&own), "a principal's own"),
    ] {
        let said = provider.seed(&refused).expect_err(words).0;
        assert!(said.contains(words), "{refused:?}: {said}");
    }
    // Another root's publication in the place of this root's own, which names the socket of its own directory.
    let runtime_dir = host_runtime::runtime_dir_path(Some(&build.data_root()));
    let publication = (runtime_dir.expect("the runtime directory")).join("connection.json");
    let kept = build.scratch.path().join("kept.json");
    let mut copied: Value =
        serde_json::from_slice(&std::fs::read(&publication).expect("the publication"))
            .expect("its JSON");
    copied["setup_socket"] = "/made-up/run/setup.sock".into();
    std::fs::rename(&publication, &kept).expect("the publication is kept");
    let mut file = (std::fs::OpenOptions::new().write(true).create_new(true))
        .mode(0o600)
        .open(&publication)
        .expect("another publication");
    file.write_all(copied.to_string().as_bytes())
        .expect("its text");
    let dialed = provider.seed(&hide(&latest));
    // Back ahead of the assertion, so that a failure leaves a daemon that the provider can stop.
    std::fs::rename(&kept, &publication).expect("the publication is back");
    let said = dialed.expect_err("another root").0;
    assert!(said.contains("discovery_rejected"), "{said}");
    assert_eq!(provider.seed(&hide(&latest)), Ok(None));
    // No refusal above reached the store, and the hide is filed once.
    assert_eq!(commits(), seeded + 1, "the hide alone is a commit");
    // The provider hands a restart on, so another daemon serves the root behind it.
    let serving = || {
        let publication = std::fs::read(&publication).expect("the publication");
        serde_json::from_slice::<Value>(&publication).expect("its JSON")["daemon_id"].clone()
    };
    let served = serving();
    provider
        .set_store(&StoreState::Restarted)
        .expect("a restart");
    assert_ne!(serving(), served, "the restart left the daemon of before");
    // There the hidden memory takes no caution: the daemon answers that event as available and denies it, and the memory
    // stays contradicted, which is no filed mark.
    let denied = Statement::Caution {
        key: latest.key.clone(),
        revision: latest.revision,
        caution: Caution::Outdated,
    };
    let said = provider.seed(&denied).expect_err("a denied mark").0;
    let stays_hidden = said.starts_with("mark_stale") && said.contains("contradicted");
    assert!(stays_hidden, "{said}");
    provider.stop().expect("the daemon stops");
    let said = provider.seed(&hide(&latest)).expect_err("a stop").0;
    assert!(said.contains("no daemon of this run"), "{said}");
}

/// The lane of generated sequences on a real build: the sequence of each seed of `0..SEQUENCES` runs on the scripted
/// provider built to list `memory` alone, which is what a sequence asks of the build too, and on one real-build
/// provider for the run, under a data root of the test's own, and the two answer every step alike. The count and
/// the wall time are printed, the time to be held within the working budget of ten minutes that sets the count, and
/// no daemon is left behind the run.
#[test]
fn generated_sequences_answer_alike_on_the_scripted_provider_and_a_real_build() {
    let build = Build::new();
    let mut real = build.provider();
    let began = Instant::now();
    for seed in 0..sequences::SEQUENCES {
        let mut scripted = ScriptedProvider::memory_only().with_capture().with_write();
        if let Err(difference) = sequences::compare(seed, &mut scripted, &mut real) {
            panic!(
                "{difference}\na rerun of the lane repeats its seeds from 0, in order, on one real build"
            );
        }
    }
    real.stop()
        .expect("the last sequence's gateways close and the daemon stops");
    println!(
        "{} generated sequences ran alike on the scripted provider and a real build in {:.1} s",
        sequences::SEQUENCES,
        began.elapsed().as_secs_f64()
    );
    assert_eq!(build.state(), "stopped", "the lane left its daemon running");
}

/// The conformance crate's example `name`, such as the reference client, built here, since a test run of this crate
/// alone builds no example of another package.
fn example(name: &str) -> PathBuf {
    example_of(&["-p", "portable-conformance"], name)
}

/// Runs the reference client against the gateway of `eidnara-host` under `data_root` and returns its exit code,
/// the JSON lines it printed, the plain lines on standard error, and the event and the outcome, empty where there is
/// none, of each JSON line there, which the gateway's log writes. Standard error holds neither the workspace, the query
/// nor the handle (I5); `portable_gateway/process.rs` holds the gateway's log to the memory's text and key as well.
fn run_client(
    client: &Path,
    data_root: &Path,
    workspace: &str,
    query: &str,
) -> (i32, Vec<Value>, Vec<String>, Vec<[String; 2]>) {
    let output = Command::new(client)
        .args([workspace, query, BIN, "gateway"])
        .env_clear()
        .env("XDG_DATA_HOME", data_root)
        .output()
        .expect("the reference client runs");
    let printed = String::from_utf8(output.stdout).expect("UTF-8 output");
    let lines: Vec<Value> = (printed.lines())
        .map(|line| serde_json::from_str(line).expect("each line is JSON"))
        .collect();
    let logged = String::from_utf8(output.stderr).expect("UTF-8 log");
    let handle = lines.first().and_then(|bound| bound["handle"].as_str());
    for value in [workspace, query].into_iter().chain(handle) {
        assert!(!logged.contains(value), "{value} in {logged}");
    }
    let said = (logged.lines())
        .filter(|line| !line.starts_with('{'))
        .map(str::to_owned)
        .collect();
    let log = (logged.lines())
        .filter(|line| line.starts_with('{'))
        .map(|line| {
            let note: Value = serde_json::from_str(line).expect("each line of the log is JSON");
            ["event", "outcome"].map(|member| note[member].as_str().unwrap_or("").to_owned())
        })
        .collect();
    let code = output.status.code().expect("an exit code");
    (code, lines, said, log)
}

/// RT1 and O1.4: the reference client, with no harness and no model, binds a workspace the provider seeded, finds
/// its memory with complete coverage and reads the seeded text under the key and revision Find returned, and exits
/// with 0; a Find with no result exits with 1 behind the two answers and one line on standard error that says
/// so, and once the daemon is stopped, its Bind is
/// refused `daemon_unreachable` and it exits with 1. Against scripted gateways, a refused Find and a Read that
/// answers with no content exit with 1, as does a gateway that ends ahead of its answer to the Bind, the Find or the
/// Read, binds a version the client did not offer or answers every Read `changed`, and the client says the line of
/// the empty Find at none of these; a usage error exits with 2. An answer that holds a refusal, gap or scope word
/// the client does not know is one it cannot encode: it prints no line for it and says so on standard error in one
/// fixed sentence, which does not hold the word. A Bind refused with such a word exits with 1, and a Read's
/// content under such a scope ends the round trip at 0. A standard output that takes no write, the first or a later
/// one, exits with 1 and ends the round trip, and a
/// workspace or a query outside UTF-8 with 2 and no line. The constant the client waits by for a Bind's answer is
/// past the contract's bound.
#[test]
fn the_reference_client_completes_bind_find_and_read_and_fails_with_no_daemon() {
    let client = example("reference_client");
    let build = Build::new();
    let mut provider = build.provider();
    provider.open(None).expect("the build starts");
    let workspace = "ws-reference";
    let statement = Statement::workspace(workspace);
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
        author: None,
        own: false,
    };
    let put = Statement::Put {
        workspace: workspace.to_owned(),
        memory,
    };
    let stored = (provider.seed(&put).expect("the memory is seeded")).expect("a put stores a pair");
    let (code, lines, said, log) =
        run_client(&client, &build.data_root(), workspace, "lantern stair");
    assert_eq!(code, 0, "{lines:?}");
    assert!(said.is_empty(), "{said:?}");
    let logged = [
        ["answered", "bound"],
        ["answered", "complete"],
        ["answered", "content"],
        ["input_ended", ""],
    ];
    assert_eq!(log, logged, "the gateway's log");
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
    let (code, lines, said, log) = run_client(&client, &build.data_root(), workspace, "zulu");
    assert_eq!(code, 1, "a Find with no result: {lines:?}");
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[1]["results"], serde_json::json!([]), "{lines:?}");
    assert_eq!(said, ["reference_client: the Find named no result"]);
    let logged = [
        ["answered", "bound"],
        ["answered", "complete"],
        ["input_ended", ""],
    ];
    assert_eq!(log, logged, "the log behind an incomplete round trip");
    provider.stop().expect("the daemon stops");
    assert_eq!(build.state(), "stopped");
    let (code, lines, said, _) =
        run_client(&client, &build.data_root(), workspace, "lantern stair");
    assert_eq!(code, 1, "{lines:?}");
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["refusal"], "daemon_unreachable", "{lines:?}");
    assert!(said.is_empty(), "{said:?}");
    let unknown = r#"read -r line; echo '{"request_id":"c1","refusal":"a_word_of_a_later_build"}'; read -r line"#;
    let output = Command::new(&client)
        .args([workspace, "lantern", "sh", "-c", unknown])
        .output()
        .expect("the reference client runs");
    assert_eq!(
        output.status.code(),
        Some(1),
        "a refusal word it does not know: {output:?}"
    );
    // It prints no line for the answer it cannot encode, and names the cause on standard error.
    let unknown_word = "an answer holds a word this client does not know";
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(unknown_word),
        "{output:?}"
    );
    // On `changed`, the client reads the key at the revision Find returned, then the key at the revision the reply
    // returned; a first Read at another revision, or a follow of the moved key at an old one, reads `missing` here.
    let handle = "a".repeat(64);
    let (first, moved) = (
        "mem_".to_owned() + &"1".repeat(32),
        "mem_".to_owned() + &"2".repeat(32),
    );
    let bound = format!(
        r#"read -r l; echo '{{"request_id":"c1","version":1,"handle":"{handle}","capabilities":[{{"source":"memory","operations":["find","read"]}}],"scope":{{"workspace":"{workspace}","principal":"reference-client"}}}}'
read -r l; echo '{{"request_id":"c2","results":[{{"source":"memory","key":"{first}","revision":5}}],"sources":[{{"source":"memory","outcome":"complete","freshness":"current"}}]}}'"#
    );
    let changed = format!(
        r#"{bound}
read -r l; case "$l" in *'"key":"{first}","revision":5,'*) echo '{{"request_id":"c3","outcome":"changed","key":"{moved}","revision":7}}' ;; *) echo '{{"request_id":"c3","outcome":"missing"}}' ;; esac
read -r l; case "$l" in *'"key":"{moved}","revision":7,'*) echo '{{"request_id":"c4","outcome":"content","revision":7,"content":{{"category":"FACT","summary":"s","rationale":""}},"provenance":{{"source_kind":"assistant","lineage":"l","scope":"workspace"}}}}' ;; *) echo '{{"request_id":"c4","outcome":"missing"}}' ;; esac
read -r l"#
    );
    let output = Command::new(&client)
        .args([workspace, "lantern", "sh", "-c", &changed])
        .output()
        .expect("the reference client runs");
    assert_eq!(
        output.status.code(),
        Some(0),
        "a followed `changed`: {output:?}"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().count(),
        4,
        "{output:?}"
    );
    // That gateway exits at the end of its input, and the client with it: five more runs end inside 5 s, where a
    // client that stays its 2 s out behind a complete round trip takes 10 s.
    let (began, again) = (Instant::now(), [workspace, "lantern", "sh", "-c", &changed]);
    for _ in 0..5 {
        (Command::new(&client).args(again).output()).expect("the reference client runs");
    }
    assert!(began.elapsed().as_secs() < 5, "{:?}", began.elapsed());
    // A Read whose content holds a scope word of a later build is content all the same: the client says on standard
    // error, in its fixed sentence, that it cannot encode the answer, in place of the Read's line, and ends the
    // round trip at 0. This gateway stays past the end of its input and holds the test's standard error, so the client
    // kills it at its 2 s behind a complete round trip too: left alone it holds this run for its 60 s. The status stays 0.
    let later = format!(
        r#"{bound}
read -r l; echo '{{"request_id":"c3","outcome":"content","revision":5,"content":{{"category":"FACT","summary":"s","rationale":""}},"provenance":{{"source_kind":"assistant","lineage":"l","scope":"a_scope_of_a_later_build"}}}}'
exec sleep 60"#
    );
    let began = Instant::now();
    let output = Command::new(&client)
        .args([workspace, "lantern", "sh", "-c", &later])
        .output()
        .expect("the reference client runs");
    let took = began.elapsed();
    assert!((2..10).contains(&took.as_secs()), "{took:?}");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().count(),
        2,
        "{output:?}"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(unknown_word),
        "{output:?}"
    );
    // A standard output that takes no write ends the client at 1, where the same peer ends it at 0 above.
    let full = std::fs::File::options()
        .write(true)
        .open("/dev/full")
        .expect("the full device");
    let status = Command::new(&client)
        .args([workspace, "lantern", "sh", "-c", &changed])
        .stdout(full)
        .status()
        .expect("the reference client runs");
    assert_eq!(status.code(), Some(1), "a failed write: {status:?}");
    // A write that fails behind the first ends the client at 1 as well, and ends the round trip there. The same peer
    // holds its answer `held` until `head` has taken the lines ahead of it and ended, so the client writes that
    // answer's line to a pipe with no reader. A client that checks its first write alone ends at 0 behind the Read
    // it follows, and one that goes on behind the Find's failed write sends a Read: the peer then reads three lines.
    // The last row fails the write of the fourth answer, the content of the Read that follows `changed`: a client
    // that takes that content whatever its write gave ends at 0.
    for (held, lines_read) in [(2, 2), (3, 3), (4, 4)] {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let (go, lines) = (scratch.path().join("go"), scratch.path().join("lines"));
        let holding = format!(
            r#"answers=0
echo() {{ answers=$((answers+1)); [ "$answers" = "$HELD" ] && while [ ! -e "$GO" ]; do sleep 0.01; done; command echo "$@"; }}
read() {{ command read "$@" && command echo "$l" >> "$LINES"; }}
{changed}"#
        );
        let mut reader = Command::new("head")
            .args(["-n", &(held - 1).to_string()])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("head runs");
        let pipe = reader.stdin.take().expect("the reader's input");
        let mut running = Command::new(&client)
            .args([workspace, "lantern", "sh", "-c", &holding])
            .env("HELD", held.to_string())
            .env("GO", &go)
            .env("LINES", &lines)
            .stdout(pipe)
            .spawn()
            .expect("the reference client runs");
        reader.wait().expect("the reader ends");
        std::fs::write(&go, b"").expect("the peer is let go");
        let status = running.wait().expect("the reference client ends");
        assert_eq!(status.code(), Some(1), "a failed write of line {held}");
        let read = std::fs::read_to_string(&lines).expect("the lines the peer read");
        assert_eq!(read.lines().count(), lines_read, "line {held}: {read}");
    }
    // A peer that answers every Read `changed`, five times at most: the client follows three times, so it sends
    // four Reads, prints their four answers behind Bind's and Find's, and exits with 1.
    let always = format!(
        r#"{bound}
i=3; while [ $i -le 7 ] && read -r l; do echo "{{\"request_id\":\"c$i\",\"outcome\":\"changed\",\"key\":\"{moved}\",\"revision\":$i}}"; i=$((i+1)); done"#
    );
    let output = Command::new(&client)
        .args([workspace, "lantern", "sh", "-c", &always])
        .output()
        .expect("the reference client runs");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().count(),
        6,
        "four Reads: {output:?}"
    );
    assert!(output.stderr.is_empty(), "{output:?}");
    // A Read that answers with no content and a refused Find exit with 1 behind the answers that arrived, and a
    // usage error exits with 2. A gateway that ends ahead of its answer to the Bind, the Find or the Read, and one
    // that binds a version the Bind did not offer, end the client with 1 too. None of the six is a Find that names no
    // result, so standard error stays empty: a client that says that line at each end with 1 fails here.
    let bind_line = bound.lines().next().expect("the Bind's line");
    let missing = format!(
        r#"{bound}
read -r l; echo '{{"request_id":"c3","outcome":"missing"}}'; read -r l"#
    );
    let refused = format!(
        r#"{bind_line}
read -r l; echo '{{"request_id":"c2","refusal":"malformed_request"}}'; read -r l"#
    );
    let unoffered = bind_line.replace(r#""version":1"#, r#""version":2"#) + "\nread -r l";
    let ended_at_find = format!("{bind_line}\nread -r l");
    let ended_at_read = format!("{bound}\nread -r l");
    for (script, answers) in [
        (&missing, 3),
        (&refused, 2),
        (&"read -r l".to_owned(), 0),
        (&unoffered, 0),
        (&ended_at_find, 1),
        (&ended_at_read, 2),
    ] {
        let output = Command::new(&client)
            .args([workspace, "lantern", "sh", "-c", script])
            .output()
            .expect("the reference client runs");
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).lines().count(),
            answers,
            "{output:?}"
        );
        assert!(output.stderr.is_empty(), "{output:?}");
    }
    let usage = Command::new(&client)
        .arg(workspace)
        .output()
        .expect("the reference client runs");
    assert_eq!(usage.status.code(), Some(2), "a usage error: {usage:?}");
    // A workspace or a query outside UTF-8 is a usage error too, ahead of any line, where the peer above would bind
    // the one and answer the other; a client that converts either with a replacement character goes on to send it.
    let outside = std::ffi::OsStr::from_bytes(b"ws-\xff");
    for arguments in [[outside, "lantern".as_ref()], [workspace.as_ref(), outside]] {
        let usage = Command::new(&client)
            .args(arguments)
            .args(["sh", "-c", &changed])
            .output()
            .expect("the reference client runs");
        assert_eq!(usage.status.code(), Some(2), "{usage:?}");
        assert!(usage.stdout.is_empty(), "{usage:?}");
    }
    // `REFERENCE_BIND_WAIT` exceeds the sum of the gateway's busy window and the internal client's time limits for
    // connecting, opening the route, and closing.
    let stated_bounds = portable_gateway::BUSY_WINDOW
        + host_runtime::CLIENT_HANDSHAKE_TIMEOUT
        + host_runtime::CLIENT_ROUTE_OPEN_TIMEOUT
        + host_runtime::CLIENT_SHUTDOWN_TIMEOUT;
    assert!(
        portable_conformance::REFERENCE_BIND_WAIT > stated_bounds,
        "{:?} is no wait past {stated_bounds:?}",
        portable_conformance::REFERENCE_BIND_WAIT
    );
}

/// "Reject … mismatched responses": under the request's own id a gateway answers the Find with two results at a limit of
/// one, with a result of a source that was not asked and with a report of one, and the Read with `content` at another
/// revision and with a `changed` that names the pair asked for. Right behind each it sends the answer that fits. The client
/// prints none of the first, waits on, and prints each of the second. Rejects a client that matches an answer by its id
/// alone, as the one in release 1's pinned build does, and one that gives the request up at the first.
#[test]
fn the_reference_client_prints_no_answer_that_does_not_fit_its_request() {
    let client = example("reference_client");
    let result = |source: &str, key: &str| json!({"source": source, "key": key, "revision": 5});
    let found = |results: &[Value], source: &str| {
        let report = json!({"source": source, "outcome": "complete", "freshness": "current"});
        json!({"request_id": "c2", "results": results, "sources": [report]})
    };
    let content = |revision: u64| {
        json!({"request_id": "c3", "outcome": "content", "revision": revision,
            "content": {"category": "FACT", "summary": "s", "rationale": ""},
            "provenance": {"source_kind": "assistant", "lineage": "l", "scope": "workspace"}})
    };
    let bound = json!({"request_id": "c1", "version": 1, "handle": "h",
        "capabilities": [{"source": "memory", "operations": ["find", "read"]}],
        "scope": {"workspace": "ws", "principal": "reference-client"}});
    let fitting = [bound, found(&[result("memory", "k")], "memory"), content(5)];
    let changed = json!({"request_id": "c3", "outcome": "changed", "key": "k", "revision": 5});
    for (of, unfit) in [
        (
            1,
            found(&[result("memory", "k"), result("memory", "l")], "memory"),
        ),
        (1, found(&[result("team", "k")], "memory")),
        (1, found(&[], "team")),
        (2, content(9)),
        (2, changed),
    ] {
        let mut script = String::new();
        for (at, answer) in fitting.iter().enumerate() {
            script += "read -r l\n";
            if at == of {
                script += &format!("echo '{unfit}'\n");
            }
            script += &format!("echo '{answer}'\n");
        }
        let output = Command::new(&client)
            .args(["ws", "harbor", "sh", "-c", &(script + "read -r l")])
            .output()
            .expect("the reference client runs");
        let lines: Vec<Value> = (String::from_utf8_lossy(&output.stdout).lines())
            .map(|line| serde_json::from_str(line).expect("a JSON line"))
            .collect();
        assert_eq!(lines, fitting, "{unfit}");
        assert_eq!(output.status.code(), Some(0), "{unfit}");
    }
}

/// The reference client ends its gateway by closing the gateway's input, so the gateway's log holds the line of the
/// answer the client took last and then the line for the end of the input: here the refusal of a Bind under a data
/// root where no daemon runs, in each of 40 runs. A client that kills its gateway behind that answer loses the second
/// line in nearly every run, and the first in a share of them. The gateway's own exit waits up to 2 s for the writer of
/// its log. A data root the gateway cannot use would answer the same Bind alike, so `status` reads this
/// one as `stopped` first. The client exits once its gateway has: one that stays its 2 s out takes 80 s over the runs.
#[test]
fn the_reference_clients_gateway_logs_a_refused_bind_and_the_end_of_its_input() {
    let client = example("reference_client");
    let build = Build::new();
    assert_eq!(build.state(), "stopped", "the data root is accepted");
    let began = Instant::now();
    for run in 1..=40 {
        let (code, lines, said, log) =
            run_client(&client, &build.data_root(), "ws-no-daemon", "lantern");
        assert_eq!(code, 1, "run {run}: {lines:?}");
        assert!(said.is_empty(), "run {run}: {said:?}");
        let logged = [["answered", "daemon_unreachable"], ["input_ended", ""]];
        assert_eq!(log, logged, "run {run}");
    }
    assert!(began.elapsed().as_secs() < 40, "{:?}", began.elapsed());
}

/// Behind a gateway that refuses its Bind and stays past the end of its input, the reference client reports the
/// refusal, gives the gateway its 2 s, exits with 1 inside 10 s, and the gateway is gone. A client that waits for its
/// gateway with no bound stays for the 60 s this one sleeps, and one that kills it sooner exits ahead of the 2 s. The
/// gateway holds none of the test's pipes, so one left behind is met by the check of its process. Left alive for 4 s
/// behind its answer, it writes a second file: a client whose bound is 5 s fails by that file.
#[test]
fn the_reference_client_ends_a_gateway_that_stays_past_the_end_of_its_input() {
    let client = example("reference_client");
    let recorded = Recorded::new();
    let stays = r#"echo $$ > "$0"; exec 2>/dev/null; read -r l; echo '{"request_id":"c1","refusal":"daemon_unreachable"}'; sleep 4; echo late > "$0.late"; exec sleep 60"#;
    let began = Instant::now();
    let output = Command::new(client)
        .args(["ws", "lantern", "sh", "-c", stays])
        .arg(recorded.scratch.path().join("data/pid"))
        .output()
        .expect("the reference client runs");
    let took = began.elapsed();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let printed: Value = serde_json::from_slice(&output.stdout).expect("one line of JSON");
    let refused = serde_json::json!({"request_id": "c1", "refusal": "daemon_unreachable"});
    assert_eq!(printed, refused);
    assert!(output.stderr.is_empty(), "{output:?}");
    println!("the client exited after {:.2} s", took.as_secs_f64());
    assert!((2..10).contains(&took.as_secs()), "{took:?}");
    recorded.exited();
    let late = recorded.scratch.path().join("data/pid.late");
    assert!(!late.exists(), "the gateway stayed 4 s");
}

/// A case of one workspace `a` with `steps` behind its statement, which a gateway `g` binds for Find and Read.
fn one_workspace_case(steps: Value) -> portable_conformance::Case {
    let mut all = vec![serde_json::json!({"workspace": {"name": "a"}})];
    all.extend(steps.as_array().expect("steps").iter().cloned());
    let case = serde_json::json!({"name": "inline", "steps": all});
    serde_json::from_value(case).expect("a case")
}

fn put(memory: &str, summary: &str, rationale: &str) -> Value {
    serde_json::json!({"put": {"memory": memory, "workspace": "a", "category": "DECISION", "summary": summary,
        "rationale": rationale, "writer": "assistant", "lineage": memory}})
}

fn bind_g() -> Value {
    serde_json::json!({"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
        "versions": [1], "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}})
}

fn read_g(key: Value, expect: Value) -> Value {
    serde_json::json!({"read": {"gateway": "g", "source": "memory", "key": key, "deadline_ms": 5000,
        "expect": expect}})
}

/// A statement longer than one process argument is seeded in parts, each behind its own `--seed` flag and cut at a
/// character boundary: rationales of 70,000 three-byte characters behind no, one and two ASCII bytes put a cut of
/// each statement at each place within a character, and one of 140,000 such characters takes four parts; each
/// memory is found and read back whole.
#[test]
fn a_statement_longer_than_one_argument_is_seeded_in_parts() {
    let long = |lead: &str, count| format!("{lead}{}", "\u{20ac}".repeat(count));
    let memories = [
        ("lead-0", long("", 70_000)),
        ("lead-1", long("x", 70_000)),
        ("lead-2", long("xy", 70_000)),
        ("four-parts", long("", 140_000)),
    ];
    let mut steps: Vec<Value> = (memories.iter())
        .map(|(memory, rationale)| put(memory, "golf", rationale))
        .collect();
    steps.push(bind_g());
    let names: Vec<&str> = memories.iter().map(|(memory, _)| *memory).collect();
    steps.push(serde_json::json!({"find": {"gateway": "g", "query": "golf", "sources": ["memory"], "limit": 5,
        "deadline_ms": 5000, "expect": {"count": 4, "includes": names}}}));
    for memory in &names {
        let content = serde_json::json!({"outcome": "content", "memory": memory});
        steps.push(read_g(serde_json::json!({"latest": memory}), content));
    }
    let build = Build::new();
    let report = run(
        &mut build.provider(),
        &[one_workspace_case(Value::from(steps))],
        HOST_REVISION,
    );
    assert_eq!(report.cases[0].result, CaseResult::Pass, "{report:?}");
}

/// A memory corrected twice is corrected on its latest head, not on the object id of its key: the second correction
/// is read under the first write's key, and the first revision reads `changed`. The texts carry white space at
/// their ends, which a Read returns byte for byte.
#[test]
fn a_memory_corrected_twice_reads_its_latest_text_under_its_first_key() {
    let correct = |rationale: &str| serde_json::json!({"correct": {"memory": "kept", "summary": "\thotel  ", "rationale": rationale}});
    let steps = serde_json::json!([
        put("kept", " hotel\n", "the first text"),
        correct("the second text"),
        correct(" the third text \n"),
        bind_g(),
        {"find": {"gateway": "g", "query": "hotel", "sources": ["memory"], "limit": 5, "deadline_ms": 5000,
            "expect": {"count": 1, "includes": ["kept"]}}},
        read_g(serde_json::json!({"latest": "kept"}), serde_json::json!({"outcome": "content", "memory": "kept"})),
        read_g(serde_json::json!({"first": "kept"}), serde_json::json!({"outcome": "changed", "memory": "kept"}))
    ]);
    let build = Build::new();
    let report = run(
        &mut build.provider(),
        &[one_workspace_case(steps)],
        HOST_REVISION,
    );
    assert_eq!(report.cases[0].result, CaseResult::Pass, "{report:?}");
}

/// The build finds a term in a summary and in a rationale, in any letter case of either side, and inside a longer
/// word. The release's cases ask for no one of these results: which words of a query are terms, and whether one
/// matches inside a word, is a provider's. A build that lowers the text and not the query answers `MIKE` and `Lima`
/// with no result.
#[test]
fn a_term_is_found_in_either_text_field_in_any_letter_case_and_inside_a_word() {
    let mut steps = vec![
        put("by-summary", "Lima stands in the summary", "plain words"),
        put(
            "by-rationale",
            "plain words",
            "Mike stands in the rationale",
        ),
        put(
            "seam",
            "the summary ends with no",
            "vember starts the rationale",
        ),
        bind_g(),
    ];
    for (query, memory) in [
        ("lima", "by-summary"),
        ("mike", "by-rationale"),
        ("MIKE", "by-rationale"),
        ("Lima", "by-summary"),
        ("vember", "seam"),
        ("ember", "seam"),
    ] {
        steps.push(serde_json::json!({"find": {"gateway": "g", "query": query, "sources": ["memory"], "limit": 5,
            "deadline_ms": 5000, "expect": {"count": 1, "includes": [memory]}}}));
    }
    let build = Build::new();
    let report = run(
        &mut build.provider(),
        &[one_workspace_case(Value::from(steps))],
        HOST_REVISION,
    );
    assert_eq!(report.cases[0].result, CaseResult::Pass, "{report:?}");
}

/// A case file cannot send a put's key as a query. The build takes one as any other query and finds no record by it,
/// where a word of the record's text finds the record.
#[test]
fn a_query_that_is_a_record_s_key_finds_no_record_whose_text_lacks_it() {
    let build = Build::new();
    let mut provider = build.provider();
    provider.open(None).expect("the build starts");
    let workspace = Statement::workspace("ws");
    provider.seed(&workspace).expect("the workspace is stated");
    let put = |provider: &mut BuildProvider, summary: &str| {
        let put = Statement::Put {
            workspace: "ws".to_owned(),
            memory: Memory {
                content: MemoryContent {
                    category: "DECISION".to_owned(),
                    summary: summary.to_owned(),
                    rationale: String::new(),
                },
                writer: "assistant".to_owned(),
                lineage: "kept".to_owned(),
                author: None,
                own: false,
            },
        };
        (provider.seed(&put).expect("the put is stored")).expect("a put returns its pair")
    };
    let stored = put(&mut provider, "plain words");
    let BindBody::Bound { handle, .. } = provider.bind("g", &sent(bind_ws())).expect("a Bind").body
    else {
        panic!("the Bind is refused");
    };
    let find = |provider: &mut BuildProvider, request_id: &str, query: &str| {
        let find = sent(FindRequest {
            request_id: request_id.to_owned(),
            handle: handle.clone(),
            query: query.to_owned(),
            sources: vec!["memory".to_owned()],
            limit: 5,
            deadline_ms: 5000,
            candidates: None,
        });
        let answer = provider.find("g", &find).expect("a Find");
        assert_eq!(answer.request_id.as_deref(), Some(request_id));
        let FindBody::Found { results, sources } = answer.body else {
            panic!("the Find of {query:?} is refused");
        };
        let complete = SourceReport {
            source: "memory".to_owned(),
            reaches_no_memory: false,
            coverage: Coverage::Complete {
                freshness: Freshness::Current,
            },
        };
        assert_eq!(sources, [complete], "{query:?}");
        let pair = |found: FindResult| (found.source, found.key, found.revision);
        results.into_iter().map(pair).collect::<Vec<_>>()
    };
    let hit = |stored: &Stored| ("memory".to_owned(), stored.key.clone(), stored.revision);
    assert_eq!(find(&mut provider, "f-key", &stored.key), []);
    assert_eq!(find(&mut provider, "f-word", "plain"), [hit(&stored)]);
    let cites = put(&mut provider, &format!("cites {}", stored.key));
    assert_eq!(find(&mut provider, "f-cited", &stored.key), [hit(&cites)]);
}

/// Each case gets a root of its own, so a directory name that two cases of one run map to a project names a
/// project of each: the second case finds its own memory alone, where a root shared by the cases would have it
/// find the first case's memory too.
#[test]
fn a_directory_name_two_cases_map_reaches_a_project_of_each() {
    let case = |name: &str| -> portable_conformance::Case {
        let case = serde_json::json!({"name": name, "steps": [
            {"workspace": {"name": "a", "directory": "project", "existing_project": true}},
            {"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "november",
                "rationale": "", "writer": "assistant", "lineage": name}},
            {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
                "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}},
            {"find": {"gateway": "g", "query": "november", "sources": ["memory"], "limit": 5, "deadline_ms": 5000,
                "expect": {"count": 1, "includes": ["kept"]}}}
        ]});
        serde_json::from_value(case).expect("a case")
    };
    let build = Build::new();
    let report = run(
        &mut build.provider(),
        &[case("first"), case("second")],
        HOST_REVISION,
    );
    let results: Vec<&CaseResult> = report.cases.iter().map(|case| &case.result).collect();
    assert_eq!(
        results,
        [&CaseResult::Pass, &CaseResult::Pass],
        "{report:?}"
    );
}

/// Behind the outage, a gateway that found its daemon lost has exited with status 1: a later Find on it answers
/// `unavailable` for each source and a Read `unavailable`, as the contract's client does once a gateway's output
/// ends, and a Bind on it starts a new gateway, which cannot reach the stopped daemon.
#[test]
fn a_gateway_that_ended_for_a_lost_daemon_answers_unavailable_and_binds_anew() {
    let build = Build::new();
    let mut provider = build.provider();
    provider.open(None).expect("the build starts");
    let workspace = Statement::workspace("ws-lost");
    provider.seed(&workspace).expect("the workspace is stated");
    let bind = || {
        sent(BindRequest {
            request_id: "b".to_owned(),
            versions: vec![1],
            workspace: "ws-lost".to_owned(),
            principal: "p".to_owned(),
            host_session: "s".to_owned(),
            sources: vec!["memory".to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: None,
            existing_project: false,
        })
    };
    let BindBody::Bound { handle, .. } = provider.bind("g", &bind()).expect("a Bind").body else {
        panic!("the Bind is refused");
    };
    provider
        .set_store(&StoreState::Unavailable)
        .expect("the store goes down");
    let find = sent(FindRequest {
        request_id: "f".to_owned(),
        handle: handle.clone(),
        query: "india".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 5,
        deadline_ms: 1000,
        candidates: None,
    });
    let unavailable = FindBody::Found {
        results: Vec::new(),
        sources: vec![SourceReport {
            source: "memory".to_owned(),
            reaches_no_memory: false,
            coverage: Coverage::Unavailable,
        }],
    };
    for _ in 0..2 {
        let answer = provider.find("g", &find).expect("a Find");
        assert_eq!(
            (answer.request_id.as_deref(), &answer.body),
            (Some("f"), &unavailable)
        );
    }
    let read = sent(ReadRequest {
        request_id: "r".to_owned(),
        handle,
        source: "memory".to_owned(),
        key: "a-key".to_owned(),
        revision: 1,
        deadline_ms: 1000,
    });
    let answer = provider.read("g", &read).expect("a Read");
    assert_eq!(answer.body, ReadBody::Answered(ReadOutcome::Unavailable));
    // The gateway is reaped by now, and a Find still answers from it: a new gateway would hold no binding and
    // answer `denied`.
    let answer = provider.find("g", &find).expect("a Find");
    assert_eq!(answer.body, unavailable);
    let answer = provider
        .bind("g", &bind())
        .expect("a Bind on a new gateway");
    assert!(
        matches!(
            answer.body,
            BindBody::Refused {
                refusal: Refusal::DaemonUnreachable,
                ..
            }
        ),
        "{answer:?}"
    );
}

/// What a gateway answered behind its exit is judged by what its binding allowed: with the store down, one that ended
/// behind its answer has no word left, and the provider gives `unavailable` for what the binding reached alone. A source
/// or an operation that Bind did not list, another gateway's handle and a `reach` that the binding does not allow stay
/// `denied`, and a malformed line of each kind stays malformed ahead of all of them. The provider counts each such answer
/// once, that to a malformed Bind among them, which starts no gateway. It counts neither one that the gateway gave nor a Bind
/// that decodes, also where the Bind finds the old gateway still ending (`linger`, one second behind its answer, so that the
/// probe of 6 s sees its end also on a loaded host). Rejects a count of each call behind the
/// loss, one that leaves out a kind of line, one of a Bind that a new gateway answered, and a malformed Bind that a new
/// gateway answers uncounted.
#[test]
fn a_gateway_that_ended_answers_a_later_call_as_its_binding_and_the_form_of_the_line_allow() {
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "gone1")]);
    provider.open(None).expect("the launcher starts");
    provider.bind("g", &sent(bind_ws())).expect("the Bind");
    let down = provider.set_store(&StoreState::Unavailable);
    down.expect("the store goes down");
    let find = |handle: &str| {
        let sources = ["memory", "north", "host_records"];
        sent(FindRequest {
            request_id: "f".to_owned(),
            handle: handle.to_owned(),
            query: "kilo".to_owned(),
            sources: sources.map(str::to_owned).to_vec(),
            limit: 1,
            deadline_ms: 1000,
            candidates: None,
        })
    };
    let read = sent(ReadRequest {
        request_id: "r".to_owned(),
        handle: "h-1".to_owned(),
        source: "memory".to_owned(),
        key: "a-key".to_owned(),
        revision: 1,
        deadline_ms: 1000,
    });
    let entry = ReachSource {
        source: "north".to_owned(),
        workspace: "ws-b".to_owned(),
        directory: None,
        existing_project: false,
    };
    let reach = sent(ReachRequest {
        request_id: "m".to_owned(),
        handle: "h-1".to_owned(),
        sources: vec![entry],
    });
    provider
        .find("g", &find("h-1"))
        .expect("the gateway answers");
    assert_eq!(provider.answered_in_place(), 0);
    let mut coverages = |handle: &str| {
        let answer = provider.find("g", &find(handle)).expect("a Find");
        let FindBody::Found { sources, .. } = answer.body else {
            panic!("the Find is refused");
        };
        sources.into_iter().map(|report| report.coverage)
    };
    let denied = [Coverage::Denied, Coverage::Denied];
    assert!(coverages("h-1").eq([Coverage::Unavailable].into_iter().chain(denied)));
    assert!(coverages("h-2").eq([Coverage::Denied].into_iter().chain(denied)));
    assert_eq!(provider.answered_in_place(), 2);
    let answer = provider.read("g", &read).expect("a Read").body;
    assert_eq!(answer, ReadBody::Answered(ReadOutcome::Denied));
    assert_eq!(provider.answered_in_place(), 3);
    let answer = provider.reach("g", &reach).expect("a `reach`").body;
    let outcome = ReachOutcome::Denied;
    assert_eq!(answer, ReachBody::Answered { outcome });
    assert_eq!(provider.answered_in_place(), 4);

    let refusal = Refusal::MalformedRequest;
    let extra = || serde_json::Map::from_iter([("end".to_owned(), Value::from(true))]);
    let mut find = find("h-1");
    find.extra = extra();
    let answer = provider.find("g", &find).expect("a Find");
    assert_eq!(answer.request_id.as_deref(), Some("f"));
    assert_eq!(answer.body, FindBody::Refused { refusal });
    let extra = extra();
    let read = Sent { extra, ..read };
    let answer = provider.read("g", &read).expect("a Read");
    assert_eq!(answer.request_id.as_deref(), Some("r"));
    assert_eq!(answer.body, ReadBody::Refused { refusal });
    let mut reach = reach;
    reach.request.sources[0].source = "memory".to_owned();
    let answer = provider.reach("g", &reach).expect("a `reach`");
    assert_eq!(answer.request_id.as_deref(), Some("m"));
    assert_eq!(answer.body, ReachBody::Refused { refusal });
    assert_eq!(provider.answered_in_place(), 7, "one for each refused line");
    let started = || {
        recorded
            .calls()
            .iter()
            .filter(|it| *it == "gateway")
            .count()
    };
    let mut malformed = sent(bind_ws());
    malformed.extra.insert("end".to_owned(), Value::from(true));
    let answer = provider.bind("g", &malformed).expect("a malformed Bind");
    assert_eq!(answer.request_id.as_deref(), Some("b"));
    assert!(
        matches!(answer.body, BindBody::Refused { refusal: it, .. } if it == refusal),
        "{answer:?}"
    );
    assert_eq!((provider.answered_in_place(), started()), (8, 1));
    let answer = provider.bind("g", &sent(bind_ws())).expect("a new Bind");
    assert!(matches!(answer.body, BindBody::Bound { .. }), "{answer:?}");
    assert_eq!((provider.answered_in_place(), started()), (8, 2));
    provider.stop().expect("the new gateway closes");

    find.extra.clear();
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "linger"), ("LINGER", "1")]);
    provider.open(None).expect("the launcher starts");
    provider.bind("g", &sent(bind_ws())).expect("the Bind");
    let down = provider.set_store(&StoreState::Unavailable);
    down.expect("the store goes down");
    provider.find("g", &find).expect("the gateway answers");
    provider.bind("g", &sent(bind_ws())).expect("a new Bind");
    assert_eq!(provider.answered_in_place(), 0);
    provider.stop().expect("the new gateway closes");
}

/// The provider answers a `reach` in the place of an ended gateway in the order the contract gives a live one: a line
/// the decoder refuses is `malformed_request`, whatever the binding and the handle, under the id the decoder yields or
/// none, and so for a Find, a Read and an `end`; a `reach` the binding does not take is `denied`; any other finds no
/// daemon, and maps nothing, so a second one is answered alike. A Find behind them finds the aliases of the `reach` that
/// mapped the binding, where one did, and no other. Each row but the last breaks one condition of a `reach` alone, so a
/// stand-in that leaves that condition out fails there. A binding of version 1 whose Bind offered that version alone is
/// taken as one of a build that serves version 2 as well, since that Bind does not tell. A build that binds version 1
/// where 2 is offered serves version 1 alone, and refuses each `reach` as a line it does not know, whatever the handle.
#[test]
fn an_ended_gateways_stand_in_answers_a_reach_in_the_gateways_order() {
    let denied = ReachBody::Answered {
        outcome: ReachOutcome::Denied,
    };
    let refused = |refusal| ReachBody::Refused { refusal };
    let unreachable = refused(Refusal::DaemonUnreachable);
    let unknown = refused(Refusal::MalformedRequest);
    let words = |words: &[&str]| {
        words
            .iter()
            .map(|&word| word.to_owned())
            .collect::<Vec<_>>()
    };
    let (both, all) = (["north", "south"], ["find", "reach"]);
    let two = [1, 2];
    let rows = [
        ("mapped", "reach1", &two[..], &both[..], &all[..], &denied),
        ("version 1", "gone1", &two[..1], &both, &all, &denied),
        ("version 1 alone", "gone1", &two, &both, &all, &unknown),
        ("no `reach`", "reach1", &two, &both, &all[..1], &denied),
        ("one alias", "reach1", &two, &both[..1], &all, &denied),
        ("unmapped", "reach1", &two, &both, &all, &unreachable),
    ];
    for (row, gateway, offered, aliases, operations, expected) in rows {
        let maps = row == "mapped";
        let foreign = if expected == &unknown {
            &unknown
        } else {
            &denied
        };
        let recorded = Recorded::new();
        let mut provider = recorded.provider(&[("GATEWAY", gateway)]);
        provider.open(None).expect("the launcher starts");
        let bind = BindRequest {
            versions: offered.to_vec(),
            sources: words(&[&["memory"], aliases].concat()),
            operations: words(operations),
            ..bind_ws()
        };
        let bound = provider.bind("g", &sent(bind)).expect("the Bind").body;
        let selected = if gateway == "gone1" { 1 } else { 2 };
        assert!(
            matches!(bound, BindBody::Bound { version, .. } if version == selected),
            "{row}: {bound:?}"
        );
        let reach = |handle: &str| {
            sent(ReachRequest {
                request_id: "m".to_owned(),
                handle: handle.to_owned(),
                sources: (both.iter())
                    .map(|alias| ReachSource {
                        source: (*alias).to_owned(),
                        workspace: format!("ws-{alias}"),
                        directory: None,
                        existing_project: false,
                    })
                    .collect(),
            })
        };
        if maps {
            let outcome = ReachOutcome::Reached;
            let answer = provider.reach("g", &reach("h-1")).expect("the first one");
            assert_eq!(answer.body, ReachBody::Answered { outcome }, "{row}");
        }
        let down = provider.set_store(&StoreState::Unavailable);
        down.expect("the store goes down");
        let find = |request_id: &str| {
            sent(FindRequest {
                request_id: request_id.to_owned(),
                handle: "h-1".to_owned(),
                query: "kilo".to_owned(),
                sources: vec!["memory".to_owned()],
                limit: 1,
                deadline_ms: 1000,
                candidates: None,
            })
        };
        provider.find("g", &find("f")).expect("the gateway answers");

        let mut malformed = reach("h-2");
        malformed.extra.insert("end".to_owned(), Value::from(true));
        let mut nameless = reach("h-1");
        nameless.request.request_id.clear();
        let refusal = Refusal::MalformedRequest;
        for (line, request, id, body) in [
            ("malformed", malformed, Some("m"), &unknown),
            ("an empty id", nameless, None, &unknown),
            ("another handle", reach("h-2"), Some("m"), foreign),
            ("well-formed", reach("h-1"), Some("m"), expected),
            ("a second time", reach("h-1"), Some("m"), expected),
        ] {
            let answer = provider.reach("g", &request).expect("a `reach`");
            assert_eq!(answer.request_id.as_deref(), id, "{row}, {line}");
            assert_eq!(&answer.body, body, "{row}, {line}");
        }
        let mut aliased = find("f");
        aliased.request.sources = words(&both);
        let answer = provider.find("g", &aliased).expect("a Find of the aliases");
        let coverage = if maps {
            Coverage::Unavailable
        } else {
            Coverage::Denied
        };
        let report = |source| SourceReport {
            source,
            coverage,
            reaches_no_memory: false,
        };
        let found = FindBody::Found {
            results: Vec::new(),
            sources: words(&both).into_iter().map(report).collect(),
        };
        assert_eq!(answer.body, found, "{row}");

        let answer = provider.find("g", &find("")).expect("a Find");
        assert_eq!(answer.request_id, None, "{row}");
        assert_eq!(answer.body, FindBody::Refused { refusal }, "{row}");
        let read = sent(ReadRequest {
            request_id: String::new(),
            handle: "h-1".to_owned(),
            source: "memory".to_owned(),
            key: "a-key".to_owned(),
            revision: 1,
            deadline_ms: 1000,
        });
        let answer = provider.read("g", &read).expect("a Read");
        assert_eq!(answer.request_id, None, "{row}");
        assert_eq!(answer.body, ReadBody::Refused { refusal }, "{row}");
        let end = sent(EndRequest {
            request_id: String::new(),
            handle: "h-1".to_owned(),
            source: None,
        });
        let counted = provider.answered_in_place();
        let answer = provider.end("g", &end).expect("an `end`");
        assert_eq!(answer.request_id, None, "{row}");
        assert_eq!(answer.body, EndBody::Refused { refusal }, "{row}");
        assert_eq!(provider.answered_in_place(), counted + 1, "{row}");
    }
}

/// A case the build answers but whose expectation it does not meet: the store holds one match, the case expects none.
const UNMET: &str = r#"{"name": "unmet", "capability": {"source": "memory", "operation": "find"}, "steps": [
    {"workspace": {"name": "a"}},
    {"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "echo", "rationale": "", "writer": "assistant", "lineage": "unmet"}},
    {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1], "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}},
    {"find": {"gateway": "g", "query": "echo", "sources": ["memory"], "limit": 5, "deadline_ms": 1000, "expect": {"count": 0}}}
]}"#;

/// A provider that records the daemon's state and panics at its first Find.
struct PanicsAtFind {
    inner: BuildProvider,
    data_root: PathBuf,
    seen: std::sync::Arc<std::sync::Mutex<Option<String>>>,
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
        *self.seen.lock().unwrap() = Some(state(&self.data_root));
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

/// No daemon of the provider stays running behind a run whose case fails, nor behind a case that panics while its
/// daemon runs, whose unwinding drops the provider.
#[test]
fn no_daemon_is_left_behind_a_failing_run_or_a_case_that_panics() {
    let build = Build::new();
    let cases = build.scratch.path().join("cases");
    std::fs::create_dir(&cases).expect("a case directory");
    std::fs::write(cases.join("unmet.json"), UNMET).expect("the case file");
    let mut provider = build.provider();
    let report = run_dir(&mut provider, &cases, HOST_REVISION).expect("the case loads");
    assert!(
        matches!(&report.cases[0].result, CaseResult::Fail { reason, .. } if reason.contains("not 0")),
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
    let seen = std::sync::Arc::default();
    let mut panicking = PanicsAtFind {
        inner: build.provider(),
        data_root: build.data_root(),
        seen: std::sync::Arc::clone(&seen),
    };
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _ = run(&mut panicking, &case, HOST_REVISION);
    }));
    let payload = unwound.expect_err("the case panics");
    assert_eq!(payload.downcast_ref::<&str>(), Some(&"a case panics"));
    assert_eq!(seen.lock().unwrap().as_deref(), Some("running"));
    assert_eq!(
        build.state(),
        "stopped",
        "a panicking case left its daemon running"
    );
}

/// The product refuses a data root below a directory that group or others may write without the sticky bit, so the
/// provider names such a root as unusable before any daemon starts, and takes it once the directory is sticky. Whether
/// the group's bit alone passes hangs on the account that runs the test, and the product's own rule says it. A
/// root that holds a managed directory already is not the provider's own, and is refused too.
#[test]
fn a_data_root_the_product_refuses_or_one_in_use_is_refused_before_any_start() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let open = scratch.path().join("open");
    std::fs::create_dir_all(open.join("data")).expect("the data root");
    let launch = || Launch {
        launcher: BIN.into(),
        ..Launch::default()
    };
    let ids = |path: &Path| {
        let owner = std::fs::metadata(path).expect("its owner");
        (owner.uid(), owner.gid())
    };
    let user = ids(Path::new("/proc/self"));
    let strict = lease::is_held_strictly(&open);
    let by_the_group = lease::others_cannot_rename(0o770, ids(&open), user, strict);
    for (mode, usable) in [
        (0o777, false),
        (0o770, by_the_group),
        (0o1777, true),
        (0o1770, true),
        (0o755, true),
    ] {
        std::fs::set_permissions(&open, std::fs::Permissions::from_mode(mode)).expect("the mode");
        let made = BuildProvider::new(launch(), &open.join("data"));
        match made {
            Ok(_) => assert!(usable, "mode {mode:o} is taken"),
            Err(error) => assert!(
                !usable
                    && error.0.contains("unusable")
                    && error.0.contains("its group or others may write"),
                "mode {mode:o}: {error:?}"
            ),
        }
    }
    // A second provider on a root a provider holds is refused before it could start or stop anything there.
    let holder = BuildProvider::new(launch(), &open.join("data")).expect("the first provider");
    let refused = BuildProvider::new(launch(), &open.join("data")).err();
    assert!(
        refused
            .as_ref()
            .is_some_and(|error| error.0.contains("in use by another provider")),
        "{refused:?}"
    );
    drop(holder);
    std::fs::create_dir(open.join("data/eidnara")).expect("a managed directory");
    let refused = BuildProvider::new(launch(), &open.join("data")).err();
    assert!(
        refused
            .as_ref()
            .is_some_and(|error| error.0.contains("managed directory")),
        "{refused:?}"
    );
    // A launcher that is no regular file is refused before it is opened, so a FIFO cannot hold the constructor.
    let fifo = open.join("fifo");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("mkfifo runs")
            .success()
    );
    for launcher in [fifo, open.clone()] {
        let launch = Launch {
            launcher,
            ..Launch::default()
        };
        let refused = BuildProvider::new(launch, &open.join("data")).err();
        assert!(
            refused
                .as_ref()
                .is_some_and(|error| error.0.contains("not a regular file")),
            "{refused:?}"
        );
    }
    // A missing launcher names the cause.
    let launch = Launch {
        launcher: open.join("missing"),
        ..Launch::default()
    };
    let refused = BuildProvider::new(launch, &open.join("data")).err();
    assert!(
        refused
            .as_ref()
            .is_some_and(|error| error.0.contains("the launcher: No such file")),
        "{refused:?}"
    );
}

/// A launcher that records each command line, and for `start` its standard input, its data root and whether the
/// payload manifest stands in the directory it names, and answers as the lifecycle commands do. `START` and `STOP`
/// list the answers of successive starts and stops (`refused`, `adopted`, `fail`, `ended` for a daemon that had ended
/// by itself, or `unsaid` for a stop with no reason; any other word answers as the
/// product does on success); `SEED_ANSWERS` lists the seeding mode's answers in order, `ok` for the head `o-1` at
/// revision 1, `ok2` for `o-2` at revision 2, `o-<n>/<r>` for `o-<n>` at revision `<r>`, and any other word for the
/// standard error line `SAY_<word>` holds. `ACTS` lists the answers of an operator's `workspace` commands in order: `done`,
/// `refused` for a line on standard error alone, `daemon_<word>` for such a line of a refusal with that word, `unsure` for
/// one of an unknown outcome, `unread` for a line that is no JSON, `uncaused` for a `pending` with no
/// cause, and any other word for a `pending` with that cause; `-<n>` behind a word
/// ends its command with that status. A
/// served gateway, by `GATEWAY`, reads one line and answers with a member the contract does not define, its process
/// id in `pid` (`extra`), by turns with a refusal word of a later build and with two such members (`later`), with a line
/// that is no answer (`shapeless`), or binds and answers one Find, each with such a member, the Find's in its report
/// (`grown`), or
/// never (`silent`), answers and then ends with status 3 (`exit3`), binds and then refuses
/// its second Bind `daemon_unreachable` and answers a third line `missing` (`rebind`), binds and ends with status 0,
/// its process id in `pid` (`quit`), refuses each Bind `daemon_unreachable` (`refuse`), refuses the Bind of the
/// first gateway it starts `daemon_unreachable` and binds in every later one, each of which records `closed` where its
/// input ends (`again`), or reads nothing for 30 s,
/// then reads one line and ends with status 0 with no answer (`deaf`); or
/// it binds and then answers one Find as cut short at its deadline and ends with status 1 at the next line
/// (`partial`) or at once behind one cut short by an interrupted read (`cut`), answers one Find `unavailable` and
/// ends with status 1 or 3 at the next line (`lost1`, `lost3`) or at once (`gone1`, `gone0`, status 0; `gone3`,
/// status 3; `hosted`, status 1 behind that word for `host_records` alone, where `stays` answers so each line it reads; `mixed`, status 1
/// behind it for `memory` beside a `complete` of `host_records`; `both`, status 1 behind it for
/// the two; `spill`,
/// status 1 behind a second answer; `alien`, status 1 behind an answer to another request id; `linger`, status 1
/// past 5 s, or the seconds in `LINGER`, with its input open; `shut`, status 1 past 6.5 s with its input closed at once), or stays, with a second
/// answer behind it (`hold`) or answering the next line
/// 1.5 s after it reads it (`slow`), answers one Read, `capture` or `write` `unavailable` for another request id and ends
/// with status 1
/// (`stray`), answers one Read, `capture` or `write` `unavailable` and ends with status 1 at once (`away`), does the same
/// behind a Bind whose answer lists no `write` (`unlisted`), answers one
/// `capture` or `write`
/// `denied` and ends with status 1 at once (`denies`), answers one `end` `ended` and ends
/// with status 1 at once (`ends`), refuses one `reach` `daemon_unreachable` and ends with status 1 at once (`bars`), binds at version 2, answers a `reach` ahead of its Find `reached` and the Find
/// `unavailable` and ends with status 1 at once (`reach1`), writes a second line with its
/// Bind answer (`surplus`), or writes one at the end of its input (`late`); or it answers a Bind and each Find of a whole
/// case under their own request ids, records `find` for each Find and `closed` where its input ends, and behind another
/// `start` than the one it began under goes on answering whole (`serves`), answers one Find `unavailable` and ends with
/// status 1 (`loses`), or answers each Find `unavailable` and stays (`stays_lost`).
/// `SEARCH` has `search status` print 2,000,000 bytes ahead of its record (`flood`), leave a grandchild that holds
/// its standard output (`held`), print a terminal word with no terminal record (`bare`), or answer `store_starting`
/// as often as `STARTING` lists a word (`starting`).
const RECORDING_LAUNCHER: &str = r#"#!/bin/sh
echo "$*" >> "$XDG_DATA_HOME/calls"
# The next word of the list in the variable $1, counted in the file $2 under the data root.
next() {
  n=$(( $(cat "$XDG_DATA_HOME/$2" 2>/dev/null || echo 0) + 1 ))
  echo "$n" > "$XDG_DATA_HOME/$2"
  printenv "$1" | tr ' ' '\n' | sed -n "${n}p"
}
case "$1" in
  start)
    readlink /proc/self/fd/0 >> "$XDG_DATA_HOME/calls"
    echo "$XDG_DATA_HOME" >> "$XDG_DATA_HOME/calls"
    [ -f "$3/payload-manifest.json" ] && echo manifest >> "$XDG_DATA_HOME/calls"
    mkdir -p "$XDG_DATA_HOME/eidnara"
    case "$(next START starts)" in
      refused) echo '{"ok":false,"state":"stopped","reason":"native_payload_invalid"}'; exit 1 ;;
      adopted) echo '{"ok":true,"state":"running","reason":"already_running"}' ;;
      *) echo '{"ok":true,"state":"running","reason":"started"}' ;;
    esac ;;
  stop)
    case "$(next STOP stops)" in
      fail) echo '{"ok":false,"state":"running","reason":"shutdown_timeout"}'; exit 1 ;;
      ended) echo '{"ok":true,"state":"stopped","reason":"already_stopped"}' ;;
      unsaid) echo '{"ok":true,"state":"stopped"}' ;;
      *) echo '{"ok":true,"state":"stopped","reason":"stopped"}' ;;
    esac ;;
  search)
    [ "$SEARCH" = flood ] && head -c 2000000 /dev/zero | tr '\0' x
    [ "$SEARCH" = held ] && { sleep 30 & }
    [ "$SEARCH" = bare ] && echo '{"terminal":"unavailable"}' && exit 1
    [ "$SEARCH" = starting ] && [ -n "$(next STARTING searches)" ] && echo '{"kind":"status","state":{"reason":"store_starting"}}' && exit 0
    echo '{"kind":"status"}' ;;
  gateway)
    if [ "$2" != --seed ]; then
      [ "$GATEWAY" = deaf ] && sleep 30
      read -r line
      [ "$GATEWAY" = extra ] && echo $$ > "$XDG_DATA_HOME/pid" && echo '{"request_id":"b","refusal":"already_bound","more":1}'
      if [ "$GATEWAY" = later ]; then
        if rm "$XDG_DATA_HOME/worded" 2>/dev/null; then echo '{"request_id":"b","refusal":"already_bound","more":1,"another":2}'
        else : > "$XDG_DATA_HOME/worded"; echo '{"request_id":"b","refusal":"a_word_of_a_later_build"}'
        fi
        read -r line
      fi
      [ "$GATEWAY" = shapeless ] && echo '{"request_id":"b","more":1}'
      [ "$GATEWAY" = silent ] && sleep 30
      [ "$GATEWAY" = exit3 ] && echo '{"request_id":"b","refusal":"already_bound"}' && read -r line
      [ "$GATEWAY" = exit3 ] && exit 3
      bound='{"request_id":"b","version":1,"handle":"h-1","capabilities":[{"source":"memory","operations":["find","read"]}],"scope":{"workspace":"ws","principal":"p"}}'
      [ "$GATEWAY" = quit ] && echo "$bound" && echo $$ > "$XDG_DATA_HOME/pid" && exit 0
      case "$line" in *'"write"'*'"versions":[2]'*) bound=$(echo "$bound" | sed 's/"version":1/"version":2/; s/"find","read"/"find","read","write"/') ;; esac
      found() { echo "{\"request_id\":\"f\",\"results\":[],\"sources\":[{\"source\":\"memory\",$1}]}"; }
      case "$GATEWAY" in
        partial) echo "$bound"; read -r line; found '"outcome":"partial","gap":"deadline","freshness":"current"'; read -r line; exit 1 ;;
        cut) echo "$bound"; read -r line; found '"outcome":"partial","gap":"read_interrupted","freshness":"current"'; exit 1 ;;
        lost1|lost3) echo "$bound"; read -r line; found '"outcome":"unavailable"'; read -r line; exit "${GATEWAY#lost}" ;;
        gone1|gone0|gone3) echo "$bound"; read -r line || exit 0; found '"outcome":"unavailable"'; exit "${GATEWAY#gone}" ;;
        hosted) echo "$bound"; read -r line; echo '{"request_id":"f","results":[],"sources":[{"source":"host_records","outcome":"unavailable"}]}'; exit 1 ;;
        stays) echo "$bound"; while read -r line; do echo '{"request_id":"f","results":[],"sources":[{"source":"host_records","outcome":"unavailable"}]}'; done ;;
        mixed) echo "$bound"; read -r line; found '"outcome":"unavailable"},{"source":"host_records","outcome":"complete","freshness":"current"'; exit 1 ;;
        both) echo "$bound"; read -r line; found '"outcome":"unavailable"},{"source":"host_records","outcome":"unavailable"'; exit 1 ;;
        linger) echo "$bound"; read -r line || exit 0; found '"outcome":"unavailable"'; sleep "${LINGER:-5}"; exit 1 ;;
        shut) echo "$bound"; read -r line; found '"outcome":"unavailable"'; exec 0<&-; sleep 6.5; exit 1 ;;
        grown) echo "${bound%?},\"more\":1}"; read -r line; found '"outcome":"complete","freshness":"current","more":1'; read -r line ;;
        spill|hold) echo "$bound"; read -r line; found '"outcome":"unavailable"'; found '"outcome":"unavailable"'; [ "$GATEWAY" = spill ] && exit 1; read -r line ;;
        slow) echo "$bound"; read -r line; found '"outcome":"unavailable"'; read -r line; sleep 1.5; found '"outcome":"unavailable"'; read -r line ;;
        alien) echo "$bound"; read -r line; echo '{"request_id":"x","results":[],"sources":[{"source":"memory","outcome":"unavailable"}]}'; exit 1 ;;
        stray) echo "$bound"; read -r line; echo '{"request_id":"x","outcome":"unavailable"}'; exit 1 ;;
        ends) echo "$bound"; read -r line; echo '{"request_id":"e","outcome":"ended"}'; exit 1 ;;
        bars) echo "$bound"; read -r line; echo '{"request_id":"m","refusal":"daemon_unreachable"}'; exit 1 ;;
        reach1)
          echo "$bound" | sed 's/"version":1/"version":2/'
          read -r line
          case "$line" in '{"reach":'*) echo '{"request_id":"m","outcome":"reached"}'; read -r line ;; esac
          found '"outcome":"unavailable"'; exit 1 ;;
        away) echo "$bound"; read -r line; echo '{"request_id":"r","outcome":"unavailable"}'; exit 1 ;;
        unlisted) echo "$bound" | sed 's/,"write"//'; read -r line; echo '{"request_id":"r","outcome":"unavailable"}'; exit 1 ;;
        denies) echo "$bound"; read -r line; echo '{"request_id":"r","outcome":"denied"}'; exit 1 ;;
        again)
          printf '%s\n' "$line" >> "$XDG_DATA_HOME/binds"
          if [ -e "$XDG_DATA_HOME/refused" ]; then echo "$bound"
          else : > "$XDG_DATA_HOME/refused"; echo '{"request_id":"b","refusal":"daemon_unreachable"}'
          fi
          read -r line || echo closed >> "$XDG_DATA_HOME/calls" ;;
        surplus) printf '%s\n%s\n' "$bound" "$(found '"outcome":"unavailable"')"; read -r line ;;
        late) echo "$bound"; read -r line; found '"outcome":"unavailable"' ;;
        serves|loses|stays_lost)
          field() { echo "$line" | sed "s/.*\"$1\":\"\([^\"]*\)\".*/\1/"; }
          echo "$bound" | sed "s/\"b\"/\"$(field request_id)\"/; s/\"ws\"/\"$(field workspace)\"/"
          began=$(cat "$XDG_DATA_HOME/starts")
          while read -r line; do
            echo find >> "$XDG_DATA_HOME/calls"
            if [ "$GATEWAY" != serves ] && [ "$(cat "$XDG_DATA_HOME/starts")" != "$began" ]; then
              found '"outcome":"unavailable"' | sed "s/\"f\"/\"$(field request_id)\"/"
              [ "$GATEWAY" = loses ] && exit 1
              continue
            fi
            echo "{\"request_id\":\"$(field request_id)\",\"results\":[{\"source\":\"memory\",\"key\":\"o-1\",\"revision\":1}],\"sources\":[{\"source\":\"memory\",\"outcome\":\"complete\",\"freshness\":\"current\"}]}"
          done
          echo closed >> "$XDG_DATA_HOME/calls" ;;
      esac
      [ "$GATEWAY" = refuse ] && echo '{"request_id":"b","refusal":"daemon_unreachable"}' && read -r line
      if [ "$GATEWAY" = rebind ]; then
        echo "$bound"
        read -r line
        echo '{"request_id":"b","refusal":"daemon_unreachable"}'
        read -r line
        echo '{"request_id":"r","outcome":"missing"}'
        read -r line
      fi
      exit 0
    fi
    answer=$(next SEED_ANSWERS sends)
    if [ "$answer" = ok ]; then echo '{"object_id":"o-1","revision":1}'; exit 0; fi
    if [ "$answer" = ok2 ]; then echo '{"object_id":"o-2","revision":2}'; exit 0; fi
    case "$answer" in o-*/*) echo "{\"object_id\":\"${answer%/*}\",\"revision\":${answer#*/}}"; exit 0 ;; esac
    printf 'eidnara-host gateway: seeding %s\n' "$(printenv "SAY_$answer")" >&2
    exit 1 ;;
  workspace)
    answer=$(next ACTS acts)
    act=${2%-*}
    case "$answer" in
      done) echo '{"joined":[],"state":"done"}'; exit 0 ;;
      done-*) echo '{"joined":[],"state":"done"}'; exit "${answer#done-}" ;;
      refused) echo "eidnara-host workspace: $act refused with malformed_request; nothing was written; data root: $XDG_DATA_HOME" >&2; exit 1 ;;
      daemon_*) echo "eidnara-host workspace: $act refused with $answer; nothing was written; data root: $XDG_DATA_HOME" >&2; exit 1 ;;
      unsure) echo "eidnara-host workspace: $act outcome unknown (unavailable: reason_withheld); the $act may have begun, so run the same command again; data root: $XDG_DATA_HOME" >&2; exit 1 ;;
      uncaused) echo '{"joined":[],"state":"pending"}'; exit 1 ;;
      unread) echo 'no answer of the command'; exit 1 ;;
      *-[0-9]) echo "{\"cause\":\"${answer%-*}\",\"joined\":[],\"state\":\"pending\"}"; exit "${answer##*-}" ;;
      *) echo "{\"cause\":\"$answer\",\"joined\":[],\"state\":\"pending\"}"; exit 1 ;;
    esac ;;
esac
"#;

/// The put of one memory into the workspace, as the tests of the recording launcher seed it.
fn recorded_put(workspace: &str) -> Statement {
    Statement::Put {
        workspace: workspace.to_owned(),
        memory: Memory {
            content: MemoryContent {
                category: "FACT".to_owned(),
                summary: "kilo".to_owned(),
                rationale: String::new(),
            },
            writer: "assistant".to_owned(),
            lineage: "seed".to_owned(),
            author: None,
            own: false,
        },
    }
}

/// A workspace with a directory, which `mapped` alone maps as an existing project.
fn recorded_workspace(workspace: &str) -> Statement {
    Statement::Workspace {
        workspace: workspace.to_owned(),
        directory: Some("/made-up/p".to_owned()),
        existing_project: workspace == "mapped",
        resolves: false,
        has_repository: true,
    }
}

/// The erase of the memory that the launcher gave this object id at its put.
fn recorded_erase(key: &str) -> Statement {
    Statement::Erase {
        key: key.to_owned(),
        revision: 1,
    }
}

/// The recording launcher under a scratch directory, with a data root and a link to it.
struct Recorded {
    scratch: tempfile::TempDir,
}

impl Recorded {
    fn new() -> Self {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let launcher = scratch.path().join("launcher");
        std::fs::write(&launcher, RECORDING_LAUNCHER).expect("the launcher");
        std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o755))
            .expect("the mode");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        std::os::unix::fs::symlink(scratch.path().join("data"), scratch.path().join("link"))
            .expect("a link to the data root");
        Self { scratch }
    }

    fn provider(&self, env: &[(&str, &str)]) -> BuildProvider {
        let launch = Launch {
            launcher: self.scratch.path().join("launcher"),
            start_args: Vec::new(),
            env: env
                .iter()
                .map(|(name, value)| ((*name).into(), (*value).into()))
                .collect(),
        };
        BuildProvider::new(launch, &self.scratch.path().join("link")).expect("the provider")
    }

    fn calls(&self) -> Vec<String> {
        let calls =
            std::fs::read_to_string(self.scratch.path().join("data/calls")).unwrap_or_default();
        calls.lines().map(str::to_owned).collect()
    }

    /// Waits until the gateway whose process id the launcher wrote has exited, awaiting its reaping or reaped.
    fn exited(&self) {
        let pid = self.scratch.path().join("data/pid");
        for _ in 0..500 {
            let stat = std::fs::read_to_string(&pid)
                .map(|pid| std::fs::read_to_string(format!("/proc/{}/stat", pid.trim())));
            if stat.is_ok_and(|stat| {
                stat.map_or(true, |stat| {
                    stat.rsplit_once(')')
                        .is_some_and(|(_, rest)| rest.starts_with(" Z"))
                })
            }) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the gateway did not exit within 5 s");
    }
}

/// A start that fails is followed at once by a `stop`, since it can leave a daemon behind, and the next `open`
/// starts again; one daemon then serves every later case. A start that finds a daemon running already fails and
/// leaves that daemon alone, with no `stop`, unless a stop of the provider's own daemon failed before: that daemon
/// is the provider's, and it is stopped at the end. `start` runs with standard input closed and the data root's
/// real path, given through a link.
#[test]
fn a_failed_start_is_stopped_and_a_daemon_running_already_is_left_alone() {
    let starts = |calls: &[String]| calls.iter().filter(|call| *call == "start").count();
    let stops = |calls: &[String]| calls.iter().filter(|call| *call == "stop").count();

    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("START", "refused")]);
    assert!(provider.open(None).is_err());
    let calls = recorded.calls();
    let real = std::fs::canonicalize(recorded.scratch.path().join("data")).unwrap();
    assert_eq!(
        calls,
        ["start", "/dev/null", real.to_str().unwrap(), "stop"]
    );
    for _ in 0..3 {
        provider.open(None).expect("the next open starts again");
    }
    drop(provider);
    let calls = recorded.calls();
    assert_eq!((starts(&calls), stops(&calls)), (2, 2), "{calls:?}");

    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("START", "adopted")]);
    assert!(provider.open(None).is_err());
    drop(provider);
    assert_eq!(stops(&recorded.calls()), 0, "{:?}", recorded.calls());

    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("START", "refused adopted"), ("STOP", "fail ok")]);
    assert!(provider.open(None).is_err());
    provider
        .open(None)
        .expect("the provider's own daemon serves");
    drop(provider);
    let calls = recorded.calls();
    assert_eq!((starts(&calls), stops(&calls)), (2, 2), "{calls:?}");

    // A launcher changed after it was hashed is not started: the build the report names would not have served.
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[]);
    let launcher = recorded.scratch.path().join("launcher");
    let changed = format!("{RECORDING_LAUNCHER}\n# changed\n");
    std::fs::write(&launcher, changed).expect("the launcher changes");
    let refused = provider.open(None).err();
    assert!(
        refused
            .as_ref()
            .is_some_and(|error| error.0.contains("changed after")),
        "{refused:?}"
    );
    assert_eq!(recorded.calls(), Vec::<String>::new());
    // A launcher replaced by a FIFO is refused before the start hashes it, which would wait for a writer.
    std::fs::remove_file(&launcher).expect("the launcher goes");
    assert!(
        Command::new("mkfifo")
            .arg(&launcher)
            .status()
            .expect("mkfifo runs")
            .success()
    );
    let refused = provider.open(None).err();
    assert!(
        refused
            .as_ref()
            .is_some_and(|error| error.0.contains("not a regular file")),
        "{refused:?}"
    );
}

/// A provider whose last `stop` failed leaves its directory, which can hold the only launcher that stops the daemon.
/// The directory, which holds the build and each case's root, is the running user's alone. With the product's directory
/// gone, a later provider refuses the root for that one and leaves it as it is. Rejects a drop that takes the directory
/// always, a directory that its group or others may enter, and a constructor that works in or removes the directory of
/// another run.
#[test]
fn a_directory_that_a_run_left_in_its_data_root_stays_and_refuses_the_next_provider() {
    let recorded = Recorded::new();
    let data = recorded.scratch.path().join("data");
    let mut provider = recorded.provider(&[("STOP", "fail")]);
    provider.open(None).expect("the launcher starts");
    drop(provider);
    let left = data.join("portable-conformance");
    assert!(
        left.join("cases/1").is_dir(),
        "a failed stop took the provider's directory"
    );
    let mode = std::fs::metadata(&left).expect("the directory").mode() & 0o777;
    assert_eq!(mode, 0o700, "the provider's directory, mode {mode:o}");
    std::fs::remove_dir_all(data.join("eidnara")).expect("the product's directory goes");
    let launch = Launch {
        launcher: BIN.into(),
        ..Launch::default()
    };
    let refused = BuildProvider::new(launch, &data).err();
    assert!(
        refused
            .as_ref()
            .is_some_and(|error| error.0.contains("portable-conformance: File exists")),
        "{refused:?}"
    );
    assert!(
        left.join("cases/1").is_dir(),
        "a refused provider took another run's directory"
    );
}

/// A case's directory stands in the data root and is told as text, so a root that is none would fail each case behind
/// the daemon's start. Rejects a constructor that takes it.
#[test]
fn a_data_root_that_is_no_utf_8_is_refused_before_any_start() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let data = scratch
        .path()
        .join(std::ffi::OsStr::from_bytes(b"data-\xff"));
    std::fs::create_dir(&data).expect("the data root");
    let launch = Launch {
        launcher: BIN.into(),
        ..Launch::default()
    };
    let refused = BuildProvider::new(launch, &data).err();
    assert!(
        refused
            .as_ref()
            .is_some_and(|error| error.0.contains("is not UTF-8")),
        "{refused:?}"
    );
}

/// A caller stops its provider, removes the data root and makes it anew for the next run ahead of the first provider's
/// drop, as a block that ends behind its clean-up does, also where that stop failed. Rejects a drop that removes what
/// stands at its path, and one that stops the daemon there.
#[test]
fn a_stopped_provider_s_drop_leaves_the_next_run_s_directory() {
    for stop in ["ok", "fail"] {
        let recorded = Recorded::new();
        let data = recorded.scratch.path().join("data");
        let mut first = recorded.provider(&[("STOP", stop)]);
        first.open(None).expect("the launcher starts");
        assert_eq!(first.stop().is_ok(), stop == "ok");
        std::fs::remove_dir_all(&data).expect("the first run's data root goes");
        std::fs::create_dir(&data).expect("the next run's data root");
        let mut next = recorded.provider(&[]);
        let root = next.open(None).expect("the next run starts").root;
        let calls = recorded.calls();
        drop(first);
        assert!(Path::new(&root).is_dir(), "the first drop took {root}");
        assert_eq!(
            recorded.calls(),
            calls,
            "the first drop stopped the next run"
        );
        drop(next);
        assert!(!data.join("portable-conformance").exists());
    }
}

/// A child's standard output is kept to its bound and read to its end: a status read past 1 MiB, or one whose output
/// a grandchild holds open past the wait, fails the start, which is then stopped, where it came back empty before;
/// so does a status read that names `unavailable` with no terminal record.
#[test]
fn a_child_output_past_its_bound_or_held_open_fails_the_start() {
    let rows = [
        ("flood", "passes 1048576 bytes"),
        ("held", "stayed open"),
        ("bare", "`search status` answered"),
    ];
    for (search, text) in rows {
        let recorded = Recorded::new();
        let mut provider = recorded.provider(&[("SEARCH", search)]);
        let refused = provider.open(None).err();
        assert!(
            refused.as_ref().is_some_and(|error| error.0.contains(text)),
            "{search}: {refused:?}"
        );
        assert_eq!(recorded.calls().last().map(String::as_str), Some("stop"));
    }
}

/// The seeding mode's answers as its standard error carries them, from the portable gateway's own `SeedError`.
fn seed_said() -> Vec<(String, String)> {
    let unreachable = portable_gateway::SeedError::Refused(Refusal::DaemonUnreachable);
    let said = |error: portable_gateway::SeedError| error.to_string();
    let rejected = said(portable_gateway::SeedError::Rejected("no".to_owned()));
    vec![
        // A line behind the outcome's names a path, and a path can hold the words of another outcome.
        (
            "SAY_misnamed".to_owned(),
            format!("{rejected}\nnone at /seeding outcome unknown (x)/run"),
        ),
        ("SAY_unreachable".to_owned(), said(unreachable)),
        (
            "SAY_x".to_owned(),
            said(portable_gateway::SeedError::Unknown("x".to_owned())),
        ),
        (
            "SAY_y".to_owned(),
            said(portable_gateway::SeedError::Unknown("y".to_owned())),
        ),
        (
            "SAY_rejected".to_owned(),
            said(portable_gateway::SeedError::Rejected("no".to_owned())),
        ),
        (
            "SAY_withheld".to_owned(),
            said(portable_gateway::SeedError::Unknown(
                "reason_withheld".to_owned(),
            )),
        ),
        (
            "SAY_unavailable".to_owned(),
            said(portable_gateway::SeedError::Unknown(
                "unavailable: reason_withheld".to_owned(),
            )),
        ),
        (
            "SAY_kept".to_owned(),
            said(portable_gateway::SeedError::Unknown(
                "host.store.reason_withheld".to_owned(),
            )),
        ),
    ]
}

/// The resends of a seed: one refused as unreachable is sent again past eight refusals within the window; one whose
/// outcome is unknown is sent again with the same arguments, also under a changing word or behind a refusal between
/// two sends of one word; the same unknown word on two sends in a row fails with that word, so does a ninth unknown
/// send past the cap of eight, and a rejection fails at once. The test seeder's own standard error carries the prefix
/// and the `SeedError` display the provider reads, which a run of [`Build::launcher`] with no daemon, and so no
/// publication of the marked root's own, shows. It is one line there, where the binary's own mode says two, so the
/// launcher hands the seed to the seeder.
/// A withheld word resets repeat detection, also between two sends of one kept word.
#[test]
fn a_seed_is_sent_again_while_unreachable_or_unknown_and_fails_at_a_repeated_unknown_word() {
    let root = private_dir();
    std::fs::create_dir(root.path().join("eidnara")).expect("a managed directory");
    std::fs::write(root.path().join("eidnara/portable-seeding.marker"), b"").expect("the marker");
    let output = Command::new(Build::new().launcher())
        .args(["gateway", "--seed", &gateway_process::put("w", "n", "s")])
        .env_clear()
        .env("XDG_DATA_HOME", root.path())
        .output()
        .expect("the launcher runs");
    let said = String::from_utf8_lossy(&output.stderr);
    let foreign = portable_gateway::SeedError::Rejected("seeding_publication_foreign".to_owned());
    assert_eq!(
        said.lines().next(),
        Some(&*format!("eidnara-host gateway: seeding {foreign}"))
    );
    assert_eq!(said.lines().count(), 1, "{said}");
    let unreachable = ["unreachable"; 9].join(" ") + " ok";
    let withheld = ["withheld"; 9].join(" ") + " ok";
    let rows: [(&str, Option<&str>, usize); 12] = [
        (&unreachable, None, 10),
        ("x ok", None, 2),
        ("x y x ok", None, 4),
        ("x unreachable x ok", None, 4),
        ("x x ok", Some("(x)"), 2),
        ("x y x y x y x y x ok", Some("(x)"), 9),
        ("rejected ok", Some("rejected (no)"), 1),
        ("misnamed ok", Some("rejected (no)"), 1),
        ("withheld withheld unavailable unavailable ok", None, 5),
        (&withheld, Some("(reason_withheld)"), 9),
        ("kept kept ok", Some("(host.store.reason_withheld)"), 2),
        ("x withheld x ok", None, 4),
    ];
    // The workspace and the one memory each provider below seeds.
    let workspace = Statement::workspace("ws-seed");
    let put = recorded_put("ws-seed");
    for (answers, failure, sends) in rows {
        let recorded = Recorded::new();
        let said = seed_said();
        let mut env: Vec<(&str, &str)> = said
            .iter()
            .map(|(name, line)| (name.as_str(), line.as_str()))
            .collect();
        env.push(("SEED_ANSWERS", answers));
        let mut provider = recorded.provider(&env);
        provider.open(None).expect("the launcher starts");
        provider.seed(&workspace).expect("the workspace is stated");
        let seeded = provider.seed(&put);
        drop(provider);
        match failure {
            None => assert_eq!(
                seeded.expect(answers).map(|stored| stored.key),
                Some("o-1".to_owned())
            ),
            Some(word) => assert!(
                seeded.as_ref().is_err_and(|error| error.0.contains(word)),
                "{seeded:?}"
            ),
        }
        let seeds: Vec<String> = (recorded.calls().into_iter())
            .filter(|call| call.starts_with("gateway"))
            .collect();
        assert_eq!(seeds.len(), sends, "{answers}");
        assert!(
            seeds.iter().all(|seed| *seed == seeds[0]),
            "each send repeats the statement"
        );
    }

    // A correction under a stale revision sends nothing and leaves the memory, which the right revision corrects.
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("SEED_ANSWERS", "ok ok2")]);
    provider.open(None).expect("the launcher starts");
    provider.seed(&workspace).expect("the workspace is stated");
    provider.seed(&put).expect("the put");
    let correct = |revision| Statement::Correct {
        key: "o-1".to_owned(),
        revision,
        summary: "lima".to_owned(),
        rationale: String::new(),
    };
    assert!(provider.seed(&correct(2)).is_err(), "a stale revision");
    provider
        .seed(&correct(1))
        .expect("the memory stays under its pair");
    // The build serves neither a caution nor a hide: each is an error of the provider and sends nothing.
    let caution = Statement::Caution {
        key: "o-1".to_owned(),
        revision: 2,
        caution: Caution::Outdated,
    };
    let hide = Statement::Hide {
        key: "o-1".to_owned(),
        revision: 2,
    };
    assert!(provider.seed(&caution).is_err(), "a caution");
    assert!(provider.seed(&hide).is_err(), "a hide");
    drop(provider);
    let seeds = (recorded.calls().iter())
        .filter(|call| call.starts_with("gateway"))
        .count();
    assert_eq!(
        seeds, 2,
        "the stale correction, the caution and the hide sent nothing"
    );

    // A head that names another write than the one sent fails the statement: a put's must be a first revision, a
    // correction's a new object at the next revision, a retirement's the head it retired, in its object id and in its
    // revision. `None` holds the put.
    let retire = Statement::Retire {
        key: "o-1".to_owned(),
        revision: 1,
    };
    for (answers, statement, kept) in [
        ("o-1/2", None, false),
        ("ok ok", Some(correct(1)), false),
        ("ok o-1/2", Some(correct(1)), false),
        ("ok o-2/3", Some(correct(1)), false),
        ("ok o-1/2", Some(retire.clone()), false),
        ("ok o-2/1", Some(retire.clone()), false),
        ("ok ok", Some(retire), true),
    ] {
        let recorded = Recorded::new();
        let mut provider = recorded.provider(&[("SEED_ANSWERS", answers)]);
        provider.open(None).expect("the launcher starts");
        provider.seed(&workspace).expect("the workspace is stated");
        let seeded = provider.seed(&put);
        let seeded = match &statement {
            Some(statement) => {
                seeded.expect("the put");
                provider.seed(statement)
            }
            None => seeded,
        };
        assert_eq!(seeded.is_ok(), kept, "{answers}, {statement:?}: {seeded:?}");
        if !kept {
            assert!(
                seeded.is_err_and(|error| error.0.contains("names another write")),
                "{answers}"
            );
        }
    }
}

/// An erase and a delete run the build's command with the workspace, the key and one operator's word, and with the directory
/// for an existing project alone. A `pending` that a repeat can clear, a refusal of a busy or an unreachable daemon and an
/// unknown outcome send the same command again until it is `done`,
/// and the memory then stands under no pair, while one of another workspace stands. `search_projection`, which no repeat
/// clears, any other refusal, a ninth unknown outcome, a line that is no answer, a `pending` with no cause, and a `done` or a `pending` that ends with
/// another status than its own fail the statement with what the command printed at once; the same statement then sends the
/// command again. Rejects a provider that takes the first answer, one that repeats whatever it reads or at the causes of
/// today alone, and one that forgets the pair of an erase that failed.
#[test]
fn an_operators_act_is_repeated_while_a_repeat_can_clear_its_pending() {
    let erase = recorded_erase("o-1");
    let delete = Statement::Delete {
        workspace: "plain".to_owned(),
    };
    let sent = "--operator portable-conformance";
    let erased = format!("workspace erase-record --workspace plain --key o-1 {sent}");
    let of_project = format!(
        "workspace erase-record --workspace mapped --key o-1 --directory /made-up/p {sent}"
    );
    let deleted = format!("workspace delete-memory --workspace plain {sent}");
    for (home, act, answers, call, runs, failure) in [
        (
            "plain",
            &erase,
            "claim_artifacts write_ahead_log done done",
            &erased,
            3,
            None,
        ),
        ("mapped", &erase, "done done", &of_project, 1, None),
        (
            "plain",
            &erase,
            "daemon_busy unsure claim_artifacts daemon_unreachable done done",
            &erased,
            5,
            None,
        ),
        (
            "plain",
            &delete,
            "unsure daemon_unreachable records daemon_busy done done",
            &deleted,
            5,
            None,
        ),
        (
            "plain",
            &delete,
            "records claim_artifacts done done",
            &deleted,
            3,
            None,
        ),
        (
            "plain",
            &erase,
            "search_projection done",
            &erased,
            1,
            Some("search_projection"),
        ),
        (
            "plain",
            &delete,
            "records refused done",
            &deleted,
            2,
            Some("nothing was written"),
        ),
        ("plain", &erase, "a_later_cause done done", &erased, 2, None),
        (
            "plain",
            &delete,
            "unsure unsure unsure unsure unsure unsure unsure unsure unsure done",
            &deleted,
            9,
            Some("outcome unknown"),
        ),
        (
            "plain",
            &erase,
            "uncaused done",
            &erased,
            1,
            Some("pending"),
        ),
        (
            "plain",
            &erase,
            "unread done",
            &erased,
            1,
            Some("no answer of the command"),
        ),
        (
            "plain",
            &erase,
            "claim_artifacts-0 done",
            &erased,
            1,
            Some("exit status: 0"),
        ),
        (
            "plain",
            &erase,
            "done-1 done",
            &erased,
            1,
            Some("exit status: 1"),
        ),
        (
            "plain",
            &erase,
            "claim_artifacts-2 done",
            &erased,
            1,
            Some("exit status: 2"),
        ),
    ] {
        let recorded = Recorded::new();
        let mut provider = recorded.provider(&[("SEED_ANSWERS", "ok o-2/1"), ("ACTS", answers)]);
        provider.open(None).expect("the launcher starts");
        for statement in [
            recorded_workspace("plain"),
            recorded_workspace("mapped"),
            recorded_workspace("beside"),
            recorded_put(home),
            recorded_put("beside"),
        ] {
            provider.seed(&statement).expect("the memory is stored");
        }
        let acted = provider.seed(act);
        let calls = recorded.calls();
        let acts: Vec<&String> = (calls.iter())
            .filter(|sent| sent.starts_with("workspace"))
            .collect();
        assert_eq!(acts, vec![call; runs], "{answers}");
        match failure {
            None => {
                assert_eq!(acted.expect(answers), None);
                let again = provider.seed(&erase).expect_err("the memory is gone").0;
                assert!(again.contains("under that pair"), "{answers}: {again}");
                let beside = provider.seed(&recorded_erase("o-2"));
                beside.expect("the memory of another workspace stands");
            }
            Some(words) => {
                let error = acted.expect_err(answers);
                assert!(error.0.contains(words), "{answers}: {error:?}");
                assert_eq!(provider.seed(act).expect(answers), None);
                let sent = recorded.calls();
                assert_eq!(sent.last(), Some(call), "{answers}");
            }
        }
    }
}

/// A delete of a workspace that the open case does not state, or that maps an existing project, sends nothing. Neither does
/// an erase, a delete or a seeded put behind the provider's stop, or an act once another directory stands at the data
/// root's path: the daemon there would be another run's. Behind a restart of the store the acts are sent again. A provider
/// that has seeded nothing lays no seeding marker behind its stop either.
#[test]
fn an_operators_act_reaches_no_other_runs_daemon_and_no_workspace_of_another_case() {
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("SEED_ANSWERS", "ok o-2/1"), ("ACTS", "done")]);
    let delete = |workspace: &str| Statement::Delete {
        workspace: workspace.to_owned(),
    };
    provider.open(None).expect("the launcher starts");
    provider
        .seed(&recorded_workspace("earlier"))
        .expect("a workspace");
    provider.open(None).expect("the next case opens");
    for statement in [
        recorded_workspace("plain"),
        recorded_workspace("mapped"),
        recorded_put("mapped"),
        recorded_put("plain"),
    ] {
        provider.seed(&statement).expect("the memory is stored");
    }
    for workspace in ["earlier", "mapped", "unstated"] {
        let refused = provider.seed(&delete(workspace)).expect_err(workspace).0;
        assert!(refused.contains("a stated workspace"), "{refused}");
    }
    let acts = || {
        let calls = recorded.calls();
        calls
            .iter()
            .filter(|call| call.starts_with("workspace"))
            .count()
    };
    let root = recorded.scratch.path().join("data");
    let kept = recorded.scratch.path().join("kept");
    std::fs::rename(&root, &kept).expect("the root moves");
    std::fs::create_dir(&root).expect("another root in its place");
    for act in [&recorded_erase("o-2"), &delete("plain")] {
        assert!(provider.seed(act).is_err(), "on another root: {act:?}");
    }
    assert!(
        provider.head_object_id("o-2", 1).is_err(),
        "on another root"
    );
    assert!(!root.join("calls").exists());
    std::fs::remove_dir(&root).expect("the other root goes");
    std::fs::rename(&kept, &root).expect("the root is back");
    assert_eq!(acts(), 0);
    let head = provider.head_object_id("o-2", 1);
    assert_eq!(head.expect("the root is back"), "o-2");
    provider
        .set_store(&StoreState::Restarted)
        .expect("a restart");
    let mapped = provider.seed(&recorded_erase("o-1"));
    mapped.expect("the mapped workspace's memory stands, behind a restart too");
    assert_eq!(acts(), 1);
    provider.stop().expect("the daemon stops");
    let sent = recorded.calls();
    for write in [
        &recorded_erase("o-2"),
        &delete("plain"),
        &recorded_put("plain"),
    ] {
        assert!(provider.seed(write).is_err(), "behind the stop: {write:?}");
    }
    assert_eq!(recorded.calls(), sent);
    let unmarked = Recorded::new();
    let mut provider = unmarked.provider(&[]);
    provider.open(None).expect("the launcher starts");
    provider
        .seed(&recorded_workspace("plain"))
        .expect("a workspace");
    provider.stop().expect("the daemon stops");
    assert!(provider.seed(&recorded_put("plain")).is_err());
    let marker = "data/eidnara/portable-seeding.marker";
    assert!(
        !unmarked.scratch.path().join(marker).exists(),
        "a marker behind the stop"
    );
}

/// A Bind of the workspace `ws` for Find under the request id `b`, which the recording launcher's gateways echo.
fn bind_ws() -> BindRequest {
    BindRequest {
        request_id: "b".to_owned(),
        versions: vec![1],
        workspace: "ws".to_owned(),
        principal: "p".to_owned(),
        host_session: "s".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned()],
        directory: None,
        existing_project: false,
    }
}

/// A gateway's answer must encode back to its line, so a member the contract's decoding drops fails the call, and
/// that call alone: the gateway, which then ends with status 0, leaves the case's set, so the next open does not
/// meet it; and a gateway that never answers fails a Find at its deadline and the client's grace, not later. The failure
/// names the reading that passes over such a member, which the provider was not asked for.
#[test]
fn an_answer_with_a_dropped_member_or_no_answer_in_time_fails_the_call() {
    let request = bind_ws();
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "extra")]);
    provider.open(None).expect("the launcher starts");
    let refused = provider.bind("g", &sent(request)).err();
    assert!(
        refused.as_ref().is_some_and(|error| error.0.contains(
            "the gateway's answer holds what its decoding does not keep, first at `more`; a client's reading \
             (`BuildProvider::read_as_a_client`) passes over a member that a later build adds"
        )),
        "{refused:?}"
    );
    assert_eq!(provider.passed_over(), Vec::<String>::new());
    recorded.exited();
    provider
        .open(None)
        .expect("the failure is the Bind's alone");
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "silent")]);
    provider.open(None).expect("the launcher starts");
    let find = sent(FindRequest {
        request_id: "f".to_owned(),
        handle: "h".to_owned(),
        query: "kilo".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 1,
        deadline_ms: 100,
        candidates: None,
    });
    let began = Instant::now();
    let late = provider.find("g", &find).err();
    assert!(
        late.as_ref()
            .is_some_and(|error| error.0.contains("within 350 ms")),
        "{late:?}"
    );
    assert!(
        began.elapsed() < std::time::Duration::from_secs(5),
        "{:?}",
        began.elapsed()
    );
    // A `capture` is given up at its own deadline and the grace as well, on the gateway that this call starts.
    let form = Map::from_iter([("offer".to_owned(), serde_json::json!({"parts": []}))]);
    let capture = SentCapture {
        request_id: "c".to_owned(),
        handle: "h".to_owned(),
        deadline_ms: 100,
        form,
    };
    let late = provider.capture("g", &capture).err();
    assert!(
        late.as_ref()
            .is_some_and(|error| error.0.contains("within 350 ms")),
        "{late:?}"
    );
    // Each failure is its own call's, and no later call's.
    provider.open(None).expect("the next case opens");
    provider.stop().expect("the provider stops");

    // A gateway that reads nothing of its input for 30 s, sent a line past the pipe's buffer, fails the Find in time
    // too.
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "deaf")]);
    provider.open(None).expect("the launcher starts");
    let mut long = find.clone();
    long.extra
        .insert("padding".to_owned(), Value::from("p".repeat(1 << 20)));
    let began = Instant::now();
    let late = provider.find("g", &long).err();
    assert!(
        late.as_ref()
            .is_some_and(|error| error.0.contains("within 350 ms")),
        "{late:?}"
    );
    assert!(
        began.elapsed() < std::time::Duration::from_secs(5),
        "{:?}",
        began.elapsed()
    );
}

/// Asked for a client's reading, the provider takes the answer that the strict reading fails, with its request id and its
/// refusal, and keeps each place of an added member, or of a word that reads as its fallback, once and in the order of its
/// first sighting, over every case of the run, the first place alone of a line with two. Rejects a provider that fails the
/// call all the same, one that keeps no place, a place for each call or those of the last case alone, one that sorts them,
/// one that loses the refusal with the member, and one that hands out the word that the strict compare puts in the
/// fallback's place. A binding that was read so stands: its gateway answers the Find behind it, whose place is one within
/// a report. Rejects a provider that ends the gateway behind such an answer, and one that reads a Bind alone so.
#[test]
fn a_client_s_reading_takes_the_answer_and_keeps_the_place_it_passed_over_once() {
    let bound = |provider: &mut BuildProvider, name: &str, expected: Refusal| {
        let answer = provider.bind(name, &sent(bind_ws())).expect("the answer");
        assert_eq!(answer.request_id.as_deref(), Some("b"));
        assert!(
            matches!(answer.body, BindBody::Refused { refusal, .. } if refusal == expected),
            "{expected:?}: {answer:?}"
        );
    };
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "extra")]);
    provider.read_as_a_client();
    provider.open(None).expect("the launcher starts");
    bound(&mut provider, "g", Refusal::AlreadyBound);
    bound(&mut provider, "h", Refusal::AlreadyBound);
    assert_eq!(provider.passed_over(), ["more"]);

    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "later")]);
    provider.read_as_a_client();
    for expected in [
        Refusal::Unrecognized,
        Refusal::AlreadyBound,
        Refusal::Unrecognized,
    ] {
        provider.open(None).expect("the case opens");
        bound(&mut provider, "g", expected);
    }
    assert_eq!(provider.passed_over(), ["refusal", "more"]);
    provider.stop().expect("the last gateway closes");

    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "grown")]);
    provider.read_as_a_client();
    provider.open(None).expect("the launcher starts");
    let answer = provider.bind("g", &sent(bind_ws())).expect("the Bind");
    let BindBody::Bound { handle, .. } = answer.body else {
        panic!("{answer:?}");
    };
    let find = sent(FindRequest {
        request_id: "f".to_owned(),
        handle,
        query: "kilo".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 1,
        deadline_ms: 5000,
        candidates: None,
    });
    let answer = provider.find("g", &find).expect("the Find");
    let coverage = Coverage::Complete {
        freshness: Freshness::Current,
    };
    let source = "memory".to_owned();
    let expected = FindBody::Found {
        results: Vec::new(),
        sources: vec![SourceReport {
            source,
            coverage,
            reaches_no_memory: false,
        }],
    };
    assert_eq!(answer.body, expected);
    assert_eq!(provider.passed_over(), ["more", "sources[0].more"]);
    provider.stop().expect("the gateway closes");
    let calls = recorded.calls();
    let started = calls.iter().filter(|call| *call == "gateway").count();
    assert_eq!(started, 1, "{calls:?}");
}

/// A line that is no answer of the contract fails its call in both readings and is no place passed over, though it holds
/// a member that the contract does not define. Rejects a reading that takes every line.
#[test]
fn a_line_that_does_not_decode_fails_the_call_in_both_readings() {
    for asked in [false, true] {
        let recorded = Recorded::new();
        let mut provider = recorded.provider(&[("GATEWAY", "shapeless")]);
        if asked {
            provider.read_as_a_client();
        }
        provider.open(None).expect("the launcher starts");
        let refused = provider.bind("g", &sent(bind_ws())).err();
        let said = "the gateway's answer does not decode";
        assert_eq!(refused, Some(ProviderError(said.to_owned())), "{asked}");
        assert_eq!(provider.passed_over(), Vec::<String>::new(), "{asked}");
    }
}

/// The build of this commit answers nothing that its suite does not know, so the report lists no place under either
/// reading. Rejects a client's reading that keeps a place of a line which the strict one takes.
#[test]
fn the_report_over_a_real_build_of_this_commit_passes_over_nothing_in_either_reading() {
    let steps = serde_json::json!([
        put("kept", "hotel", "the text"),
        bind_g(),
        {"find": {"gateway": "g", "query": "hotel", "sources": ["memory"], "limit": 5, "deadline_ms": 5000,
            "expect": {"count": 1, "includes": ["kept"]}}},
        read_g(serde_json::json!({"latest": "kept"}), serde_json::json!({"outcome": "content", "memory": "kept"}))
    ]);
    for asked in [false, true] {
        let build = Build::new();
        let mut provider = build.provider();
        if asked {
            provider.read_as_a_client();
        }
        let cases = [one_workspace_case(steps.clone())];
        let report = run(&mut provider, &cases, HOST_REVISION);
        provider
            .stop()
            .expect("the case's gateway closes and the daemon stops");
        assert_eq!(build.state(), "stopped", "the run left its daemon running");
        assert_eq!(report.cases[0].result, CaseResult::Pass, "{report:?}");
        let report = serde_json::json!(report);
        assert_eq!(report["passed_over"], serde_json::json!([]), "{asked}");
        assert_eq!(report["answered_in_place"], 0, "a run with no loss");
        assert_eq!(report.get("program"), Some(&Value::Null), "a script alone");
    }
}

/// Of the calls of `behind-the-end.json` on this crate's build the provider answers 3: the Find, the Read and the Find that
/// the case sends behind the Find whose answer found the store lost, behind which the gateway ended. The Bind behind the
/// close starts a gateway, which refuses it. A case with no loss behind it leaves the run's count as it is, and a later run
/// with no loss on the same provider has a count of 0. Rejects a count of the first Find or of that Bind, one that starts
/// anew with each case, and one of the provider's whole life.
#[test]
fn the_provider_answers_three_calls_of_the_case_behind_the_end_on_a_real_build() {
    let case = std::fs::read(fixtures_dir().join("behind-the-end.json")).expect("the case file");
    let case: Case = serde_json::from_slice(&case).expect("a case");
    let no_loss = one_workspace_case(serde_json::json!([bind_g()]));
    let build = Build::new();
    let mut provider = build.provider();
    let report = run(&mut provider, &[case, no_loss], HOST_REVISION);
    let empty = run(&mut provider, &[], HOST_REVISION);
    provider.stop().expect("the daemon stops");
    assert!(report.passed, "{report:?}");
    assert_eq!((report.answered_in_place, empty.answered_in_place), (3, 0));
}

/// The SHA-256 of `bytes`, as a report writes one.
fn sha256(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", sha2::Sha256::digest(bytes))
}

/// This crate's build has one `program`, the digest of its binary, at the interface, behind a program between the suite and
/// it, and with that program in the gateway's place, where a script starts it each time and the provider was told the
/// binary. The `build` stays the digest of the launcher that the provider was given, so the third run has another. Rejects a
/// `program` that is the launcher's digest, a wrapping provider that keeps the trait's default, and a `build` that the named
/// program changes.
#[test]
fn one_build_has_one_program_at_the_interface_and_behind_a_program_on_either_side() {
    let steps = serde_json::json!([
        put("kept", "hotel", "the text"),
        bind_g(),
        read_g(
            serde_json::json!({"latest": "kept"}),
            serde_json::json!({"outcome": "content", "memory": "kept"})
        )
    ]);
    let cases = [one_workspace_case(steps)];
    let build = Build::new();
    let mut provider = build.provider();
    provider.name_program(Path::new(BIN)).expect("the binary");
    let at_interface = run(&mut provider, &cases, HOST_REVISION);
    provider.stop().expect("the daemon stops");
    let launcher = sha256(std::fs::read(build.launcher()).expect("the launcher"));

    let build = Build::new();
    let mut provider = build.provider();
    provider.name_program(Path::new(BIN)).expect("the binary");
    let client = example("client_filter");
    let filter = vec![client.clone().into_os_string()];
    let pipes = build.scratch.path().to_owned();
    let mut between = ThroughProgram::new(provider, filter, Vec::new(), pipes);
    let through = run(&mut between, &cases, HOST_REVISION);
    let mut provider = between.into_inner().expect("the program ends");
    provider.stop().expect("the daemon stops");

    let (placed, _) = through_a_program(&client, "CLIENT_FILTER_LOG", &cases);
    let program = Some(sha256(std::fs::read(BIN).expect("the binary")));
    let of_the_test = sha256(PROGRAM_LAUNCHER);
    for (report, build) in [
        (at_interface, &launcher),
        (through, &launcher),
        (placed, &of_the_test),
    ] {
        assert!(report.passed, "{report:?}");
        assert_eq!((&report.program, &report.build), (&program, build));
    }
}

/// Behind a script that was told no program the report's `program` is null, and a compiled launcher that was told none stands
/// there itself until one is named; one whose bytes begin otherwise than an ELF file's counts as a script. What is named is a
/// regular file, ahead of the daemon's start, and a call that fails leaves the name as it was. A named program that changed
/// since fails the first start, ahead of the launcher's first call, and the start of a restart, and one that stands as it was
/// named fails none. Rejects a script's digest in the build's place, a report that leaves the member out, a compiled launcher
/// that stays there behind the name of another program, a program that is hashed once or ahead of the first start alone, and
/// one that is named while the daemon runs.
#[test]
fn a_script_has_no_program_until_one_is_named_and_a_changed_one_fails_the_start() {
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[]);
    let report = run(&mut provider, &[], HOST_REVISION);
    assert_eq!(serde_json::json!(report).get("program"), Some(&Value::Null));
    let program = recorded.scratch.path().join("program");
    assert!(provider.name_program(&program).is_err(), "no file is there");
    let directory = provider.name_program(recorded.scratch.path()).err();
    let said = "the program is not a regular file";
    assert_eq!(directory, Some(ProviderError(said.to_owned())));
    assert_eq!(provider.program(), None);
    std::fs::write(&program, "one").expect("a program");
    provider.name_program(&program).expect("the program");
    assert_eq!(provider.program(), Some(sha256("one")));
    std::fs::write(&program, "two").expect("a changed program");
    let refused = provider.open(None).err();
    let said = "the program changed after it was hashed";
    let changed = Some(ProviderError(said.to_owned()));
    assert_eq!(refused, changed);
    assert_eq!(recorded.calls(), Vec::<String>::new());
    std::fs::write(&program, "one").expect("the program as it was");
    provider.open(None).expect("the launcher starts");
    assert!(provider.name_program(Path::new(BIN)).is_err(), "it runs");
    assert_eq!(provider.program(), Some(sha256("one")));
    std::fs::write(&program, "two").expect("a changed program");
    assert_eq!(provider.set_store(&StoreState::Restarted).err(), changed);

    let compiled = Launch {
        launcher: BIN.into(),
        ..Launch::default()
    };
    let recorded = Recorded::new();
    let provider = BuildProvider::new(compiled, &recorded.scratch.path().join("data"));
    let mut provider = provider.expect("the provider");
    let binary = sha256(std::fs::read(BIN).expect("the binary"));
    assert_eq!(provider.program(), Some(binary));
    provider.name_program(&program).expect("the program");
    assert_eq!(provider.program(), Some(sha256("two")));
    drop(provider);
    let launcher = recorded.scratch.path().join("other");
    for start in ["", "\x7fEL", "\x7fELf", "text"] {
        std::fs::write(&launcher, start).expect("a launcher");
        let launch = Launch {
            launcher: launcher.clone(),
            ..Launch::default()
        };
        let provider = BuildProvider::new(launch, &recorded.scratch.path().join("data"));
        assert_eq!(provider.expect(start).program(), None, "{start:?}");
    }
}

/// A launcher whose first bytes cannot be read gives no provider, and the error names it. The provider's `sha256sum` is a
/// stand-in of this test's own, which puts a directory in the launcher's place behind the sum: a directory opens, and its
/// read fails. The `PATH` that finds it is that of a process of its own, which runs this test again. Rejects a constructor
/// that takes such a launcher for a script.
#[test]
fn a_launcher_whose_first_bytes_cannot_be_read_gives_no_provider() {
    const LAUNCHER: &str = "PORTABLE_BUILD_LAUNCHER_THAT_IS_SWAPPED";
    let Some(launcher) = std::env::var_os(LAUNCHER) else {
        let scratch = private_dir();
        let bin = scratch.path().join("bin");
        std::fs::create_dir(&bin).expect("a directory for the stand-in");
        let swap = format!(
            "#!/bin/sh\nPATH=\"${{PATH#*:}}\" sha256sum && rm \"${LAUNCHER}\" && mkdir \"${LAUNCHER}\"\n"
        );
        write_program(&bin.join("sha256sum"), &swap);
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        let launcher = scratch.path().join("launcher");
        std::fs::write(&launcher, "\x7fELF").expect("a compiled launcher");
        let mut path = bin.into_os_string();
        path.push(":");
        path.push(std::env::var_os("PATH").expect("a `PATH`"));
        let again = Command::new(std::env::current_exe().expect("this test's program"))
            .arg("--exact")
            .arg("a_launcher_whose_first_bytes_cannot_be_read_gives_no_provider")
            .env(LAUNCHER, launcher)
            .env("PATH", path)
            .output()
            .expect("the test runs again");
        let said = String::from_utf8_lossy(&again.stdout);
        assert!(said.contains("1 passed; 0 failed"), "{again:?}");
        return;
    };
    let launcher = PathBuf::from(launcher);
    let launch = Launch {
        launcher: launcher.clone(),
        ..Launch::default()
    };
    let refused = BuildProvider::new(launch, &launcher.with_file_name("data")).err();
    assert!(launcher.is_dir(), "the stand-in swapped the launcher");
    let read = std::fs::read(&launcher).expect_err("a directory's read");
    let said = format!("the launcher: {read}");
    assert_eq!(refused, Some(ProviderError(said)));
}

/// A refusal on a gateway whose Bind was accepted is that gateway's answer: the provider returns it at once, resends
/// nothing and keeps the child that holds the binding, which answers the next line. A retryable refusal of a Bind line
/// the contract does not decode is not resent either, while one of a well-formed Bind on a gateway that holds no
/// binding is sent again to a new gateway; and a gateway that ends on its own with status 0 after its Bind is no
/// gateway a later Bind replaces.
#[test]
fn a_refusal_on_a_bound_gateway_is_its_answer_and_keeps_the_binding() {
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "rebind")]);
    provider.open(None).expect("the launcher starts");
    let request = || sent(bind_ws());
    let first = provider.bind("g", &request()).expect("the first Bind");
    assert!(matches!(first.body, BindBody::Bound { .. }), "{first:?}");
    let second = provider.bind("g", &request()).expect("the second Bind");
    assert!(
        matches!(
            second.body,
            BindBody::Refused {
                refusal: Refusal::DaemonUnreachable,
                ..
            }
        ),
        "{second:?}"
    );
    // Only the child that answered the two Binds answers this line `missing`; a new one would bind.
    let read = sent(ReadRequest {
        request_id: "r".to_owned(),
        handle: "h-1".to_owned(),
        source: "memory".to_owned(),
        key: "a-key".to_owned(),
        revision: 1,
        deadline_ms: 1000,
    });
    let answer = provider.read("g", &read).expect("the bound child answers");
    assert_eq!(answer.body, ReadBody::Answered(ReadOutcome::Missing));
    let gateways = |recorded: &Recorded| {
        (recorded.calls().iter())
            .filter(|call| *call == "gateway")
            .count()
    };
    assert_eq!(
        gateways(&recorded),
        1,
        "no resend: the child that holds the binding stays"
    );
    provider
        .close("g")
        .expect("the gateway ends at the end of its input");

    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "refuse")]);
    provider.open(None).expect("the launcher starts");
    let mut malformed = request();
    malformed
        .extra
        .insert("harness".to_owned(), Value::from("x"));
    let answer = provider.bind("g", &malformed).expect("the refusal");
    assert!(
        matches!(answer.body, BindBody::Refused { .. }),
        "{answer:?}"
    );
    assert_eq!(gateways(&recorded), 1, "a malformed Bind is not resent");

    // CF1: a well-formed Bind refused `daemon_unreachable` on an unbound gateway is sent again to a new one, which
    // binds; a provider that never resends returns the refusal.
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "again")]);
    provider.open(None).expect("the launcher starts");
    let answer = provider.bind("g", &request()).expect("the resent Bind");
    assert!(matches!(answer.body, BindBody::Bound { .. }), "{answer:?}");
    assert_eq!(
        gateways(&recorded),
        2,
        "the refused gateway and its successor"
    );
    let binds = std::fs::read_to_string(recorded.scratch.path().join("data/binds"))
        .expect("the Bind lines the gateways read");
    let line = String::from_utf8(request().line()).expect("a UTF-8 line");
    assert_eq!(
        binds.lines().collect::<Vec<_>>(),
        [line.trim_end(), line.trim_end()],
        "the resend repeats the line"
    );
    provider
        .close("g")
        .expect("the bound gateway ends at the end of its input");

    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "quit")]);
    provider.open(None).expect("the launcher starts");
    provider.bind("g", &request()).expect("the first Bind");
    // The second Bind meets the gateway's end only once the gateway has exited: sent sooner, it is a line the
    // gateway never answers, whose failure another branch names.
    recorded.exited();
    let ended = provider.bind("g", &request()).err();
    assert_eq!(
        ended.map(|error| error.0).as_deref(),
        Some("the gateway ended before its input closed")
    );
    assert_eq!(gateways(&recorded), 1, "no gateway replaces it");
}

/// A close fails for a gateway that ends with another status than 0 or 1, also a close of a gateway the case left
/// open, which the next `open` and the provider's `stop` return with the number of the case that left it open;
/// `stop` stops the daemon all the same, and names both failures where the daemon's stop fails too. A workspace id
/// stated twice over a provider's life fails, since one provider serves one run.
#[test]
fn a_close_with_a_crash_status_and_a_second_run_on_one_provider_fail() {
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "exit3")]);
    provider.open(None).expect("the launcher starts");
    let request = bind_ws();
    provider
        .bind("g", &sent(request.clone()))
        .expect("the gateway answers");
    let closed = provider.close("g").err();
    assert!(
        closed
            .as_ref()
            .is_some_and(|error| error.0.contains("status: 3")),
        "{closed:?}"
    );
    for (end, case) in [("open", "case 1 of the run"), ("stop", "case 2 of the run")] {
        provider
            .bind("h", &sent(request.clone()))
            .expect("the gateway answers");
        let ended = if end == "open" {
            provider.open(None).map(drop)
        } else {
            provider.stop()
        };
        let ended = ended.err();
        assert!(
            ended.as_ref().is_some_and(|error| error.0.contains(case)
                && error.0.contains("left open")
                && error.0.contains("status: 3")),
            "{end}: {ended:?}"
        );
    }
    assert_eq!(
        recorded.calls().last().map(String::as_str),
        Some("stop"),
        "a stop whose gateway fails to close still stops the daemon"
    );
    provider.open(None).expect("the launcher starts again");
    let workspace = Statement::workspace("ws");
    provider.seed(&workspace).expect("the first statement");
    provider.open(None).expect("the next case opens");
    let again = provider.seed(&workspace).err();
    assert!(
        again
            .as_ref()
            .is_some_and(|error| error.0.contains("stated twice")),
        "{again:?}"
    );

    // Where a gateway fails to close and the daemon fails to stop, `stop` names both failures.
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[("GATEWAY", "exit3"), ("STOP", "fail")]);
    provider.open(None).expect("the launcher starts");
    provider
        .bind("g", &sent(request))
        .expect("the gateway answers");
    let both = provider.stop().err();
    assert!(
        both.as_ref().is_some_and(
            |error| error.0.contains("status: 3") && error.0.contains("shutdown_timeout")
        ),
        "{both:?}"
    );
}

/// A gateway may end on its own only behind an answer to the line sent that may have found its daemon lost, which it
/// finds only while the provider holds the daemon down or behind a restart since its Bind, and for a Find only with a
/// term, and then with status 1, before the next line reaches it and with no line behind that answer; the next call then
/// reads as `unavailable`, also where the gateway ends inside the probe for its exit with its input open, after the 5 s a
/// real gateway's teardown may take, or behind the probe with its input closed, and a gateway that stays serving gets the
/// whole wait from the send. Every other end fails the call that meets it (a Find cut short, a gateway that reads the
/// next line and ends unanswered, a crash status at the probe or behind the line, status 0, a line behind the loss
/// answer, an answer to another request id, a Find with no term, or the daemon up, behind a Find or a Read), and that
/// call's failure is not met again at the next open or stop. A line a gateway writes with no request pending fails
/// the next call where it is queued already, ahead of the probe, and the close where it comes at the end of the
/// gateway's input.
#[test]
fn a_gateway_that_ends_unasked_or_writes_out_of_turn_fails_the_call() {
    let find_by = |query: &str, deadline_ms| {
        sent(FindRequest {
            request_id: "f".to_owned(),
            handle: "h-1".to_owned(),
            query: query.to_owned(),
            sources: vec!["memory".to_owned()],
            limit: 1,
            deadline_ms,
            candidates: None,
        })
    };
    let find = move || find_by("kilo", 1000);
    let bound_by = |gateway: &str, bind: BindRequest| {
        let recorded = Recorded::new();
        let mut provider = recorded.provider(&[("GATEWAY", gateway)]);
        provider.open(None).expect("the launcher starts");
        let answer = provider.bind("g", &sent(bind)).expect("the Bind");
        assert!(matches!(answer.body, BindBody::Bound { .. }), "{answer:?}");
        (recorded, provider)
    };
    let bound = move |gateway: &str| bound_by(gateway, bind_ws());
    // Each row runs on a thread of its own beside the checks below, since a gateway that stays past the probe for its
    // exit (`lost1`, `lost3`, `shut`, `slow`) costs its next call that probe's whole bound of 6 s.
    let rows = [
        ("partial", false, Some("ended before it answered")),
        ("partial", true, Some("ended before it answered")),
        ("cut", true, Some("ended before it answered")),
        ("lost1", true, Some("ended before it answered")),
        ("lost3", true, Some("ended before it answered")),
        ("gone1", true, None),
        ("gone1", false, Some("ended before it answered")),
        ("spill", true, Some("no request asked for")),
        ("alien", true, Some("ended before it answered")),
        ("gone0", true, Some("status: 0")),
        ("gone3", true, Some("status: 3")),
        // One that ends with status 1 and its input open 5 s behind its loss answer, which the close of a real
        // gateway's client may take (the host runtime client's `CLIENT_SHUTDOWN_TIMEOUT`), ended for its lost daemon:
        // the probe waits past that, where a shorter one sends the next line to a gateway that never reads it.
        ("linger", true, None),
        // So did one that ends 6.5 s behind it, past the probe, its input closed so that it takes no byte of the line.
        ("shut", true, None),
        // One that stays serving gets the whole deadline and grace from the send, and answers 1.5 s into them.
        ("slow", true, None),
    ];
    let row = move |(gateway, down, failure): (&str, bool, Option<&str>)| {
        let (_recorded, mut provider) = bound(gateway);
        if down {
            provider
                .set_store(&StoreState::Unavailable)
                .expect("the store goes down");
        }
        let first = provider.find("g", &find()).expect("the gateway answers");
        assert!(matches!(first.body, FindBody::Found { .. }), "{first:?}");
        let next = provider.find("g", &find_by("kilo", 2000));
        match failure {
            Some(text) => assert!(
                next.as_ref().is_err_and(|error| error.0.contains(text)),
                "{gateway}, down {down}: {next:?}"
            ),
            None => assert!(
                matches!(&next, Ok(FindAnswer { body: FindBody::Found { sources, .. }, .. })
                    if sources[0].coverage == Coverage::Unavailable),
                "{gateway}, down {down}: {next:?}"
            ),
        }
    };
    let rows = rows.map(|each| std::thread::spawn(move || row(each)));
    // Under version 1 a Find with no term reads `complete` of a daemon that is gone, so one that is `unavailable` in the
    // outage found no loss and gives no leave to end: the gateway that then ends with status 1 fails the next call. Under
    // version 2 it can have found the loss, and both the next call and the gateway's close take the end.
    for version in [1, 2] {
        let operations = ["find", "read", "write"].map(str::to_owned).to_vec();
        let bind = || BindRequest {
            versions: vec![version],
            operations: operations.clone(),
            ..bind_ws()
        };
        for closes in [false, true] {
            let (_recorded, mut provider) = bound_by("gone1", bind());
            provider
                .set_store(&StoreState::Unavailable)
                .expect("the store goes down");
            let wordless = find_by("", 5000);
            provider.find("g", &wordless).expect("the gateway answers");
            let next = match closes {
                true => provider.close("g").map(drop),
                false => provider.find("g", &wordless).map(|answer| {
                    let body = answer.body;
                    assert!(
                        matches!(&body, FindBody::Found { sources, .. } if sources[0].coverage == Coverage::Unavailable),
                        "{body:?}"
                    );
                }),
            };
            match version {
                2 => assert!(next.is_ok(), "{next:?}"),
                _ => assert!(
                    (next.as_ref()).is_err_and(|error| error.0.contains(if closes {
                        "status: 1"
                    } else {
                        "ended before it answered"
                    })),
                    "closes {closes}: {next:?}"
                ),
            }
        }
    }
    // Nor does a Find of `host_records` alone whose budget ended, which reads no daemon, or one of both whose
    // `host_records` is complete, which a loss leaves in no answer. One that answers `unavailable` for both does.
    for (gateway, sources, ends) in [
        ("hosted", &["host_records"][..], false),
        ("mixed", &["memory", "host_records"], false),
        ("both", &["memory", "host_records"], true),
    ] {
        let (_recorded, mut provider) = bound(gateway);
        provider
            .set_store(&StoreState::Unavailable)
            .expect("the store goes down");
        let mut find = find();
        find.request.sources = sources.iter().map(|&source| source.to_owned()).collect();
        provider.find("g", &find).expect("the gateway answers");
        let next = provider.find("g", &find);
        let refused =
            (next.as_ref()).is_err_and(|error| error.0.contains("ended before it answered"));
        assert_eq!(
            (next.is_ok(), refused),
            (ends, !ends),
            "{gateway}: {next:?}"
        );
    }
    // A gateway that stays serving behind a Find of `host_records` alone whose budget ended gets the next line with no
    // wait for its exit, which would last the probe's whole 6 s.
    let (_recorded, mut provider) = bound("stays");
    provider
        .set_store(&StoreState::Unavailable)
        .expect("the store goes down");
    let mut hosted = find();
    hosted.request.sources = vec!["host_records".to_owned()];
    provider.find("g", &hosted).expect("the gateway answers");
    let sent_at = Instant::now();
    provider
        .find("g", &hosted)
        .expect("the gateway answers again");
    let took = sent_at.elapsed();
    assert!(took < Duration::from_secs(5), "{took:?}");
    // A Read answered `unavailable` for another request id answers no line sent, so it gives no leave to end either.
    let (_recorded, mut provider) = bound("stray");
    provider
        .set_store(&StoreState::Unavailable)
        .expect("the store goes down");
    let read = sent(ReadRequest {
        request_id: "r".to_owned(),
        handle: "h-1".to_owned(),
        source: "memory".to_owned(),
        key: "a-key".to_owned(),
        revision: 1,
        deadline_ms: 1000,
    });
    provider.read("g", &read).expect("the gateway answers");
    let next = provider.read("g", &read);
    assert!(
        next.as_ref()
            .is_err_and(|error| error.0.contains("ended before it answered")),
        "{next:?}"
    );
    // CF1: a Read answered `unavailable` with the store up found no daemon lost, so it gives no leave to end: a
    // provider that takes any such answer for a loss reads the next call as `unavailable`.
    let (_recorded, mut provider) = bound("away");
    let answer = provider.read("g", &read).expect("the gateway answers");
    assert_eq!(answer.body, ReadBody::Answered(ReadOutcome::Unavailable));
    let next = provider.read("g", &read);
    assert!(
        next.as_ref()
            .is_err_and(|error| error.0.contains("ended before it answered")),
        "{next:?}"
    );
    // Nor does a Find answered so on a gateway bound behind a restart, while one bound ahead of it stands.
    let (_recorded, mut provider) = bound("gone1");
    provider
        .set_store(&StoreState::Restarted)
        .expect("the store comes back");
    provider.bind("h", &sent(bind_ws())).expect("a new Bind");
    provider.find("h", &find()).expect("the gateway answers");
    let next = provider.find("h", &find());
    assert!(
        next.as_ref()
            .is_err_and(|error| error.0.contains("ended before it answered")),
        "{next:?}"
    );
    // A Read and a `reach` that may have found the daemon lost give leave to end, with the daemon down and behind a restart
    // alike.
    let reach = sent(ReachRequest {
        request_id: "m".to_owned(),
        handle: "h-1".to_owned(),
        sources: vec![ReachSource {
            source: "north".to_owned(),
            workspace: "ws-north".to_owned(),
            directory: None,
            existing_project: false,
        }],
    });
    for state in [StoreState::Unavailable, StoreState::Restarted] {
        let (_recorded, mut provider) = bound("away");
        provider.set_store(&state).expect("the state applies");
        provider.read("g", &read).expect("the gateway answers");
        (provider.close("g")).unwrap_or_else(|error| panic!("a Read, {state:?}: {error:?}"));
        let (_recorded, mut provider) = bound("bars");
        provider.set_store(&state).expect("the state applies");
        provider.reach("g", &reach).expect("the gateway answers");
        (provider.close("g")).unwrap_or_else(|error| panic!("a `reach`, {state:?}: {error:?}"));
    }
    // An `end` of a source that no `reach` mapped closes no route, so it gives no leave to end; one of the binding does.
    for (source, leave, state) in [
        (Some("north".to_owned()), false, StoreState::Unavailable),
        (None, true, StoreState::Unavailable),
        (None, true, StoreState::Restarted),
    ] {
        let (_recorded, mut provider) = bound("ends");
        provider.set_store(&state).expect("the state applies");
        let end = sent(EndRequest {
            request_id: "e".to_owned(),
            handle: "h-1".to_owned(),
            source: source.clone(),
        });
        provider.end("g", &end).expect("the gateway answers");
        let next = provider.find("g", &find());
        let refused =
            (next.as_ref()).is_err_and(|error| error.0.contains("ended before it answered"));
        assert_eq!(
            (next.is_ok(), refused),
            (leave, !leave),
            "{source:?}, {state:?}: {next:?}"
        );
    }
    // A `capture` and a `write` give leave to end where they are answered `unavailable` under their own request id with the
    // store down or behind a restart. One with the store up gives none, nor does one answered under another id (`stray`) or
    // `denied` (`denies`), nor a `write` that the binding, here of version 1, does not allow, nor one of a source for which
    // the build's Bind listed no `write` (`unlisted`), nor a `refer` of `memory`, a form that the source does not take:
    // the gateway owes each of these its answer with no call to the daemon.
    let down = Some(StoreState::Unavailable);
    let leaves = [
        ("away", &down, "unavailable", true),
        ("away", &Some(StoreState::Restarted), "unavailable", true),
        ("away", &None, "unavailable", false),
        ("stray", &down, "unavailable", false),
        ("denies", &down, "denied", false),
    ];
    let writing = BindRequest {
        versions: vec![2],
        operations: vec!["find".to_owned(), "write".to_owned()],
        ..bind_ws()
    };
    let of_version_1 = BindRequest {
        versions: vec![1],
        ..writing.clone()
    };
    let of_version_1 = (true, of_version_1, ("away", &down, "unavailable", false));
    let unlisted = (
        true,
        writing.clone(),
        ("unlisted", &down, "unavailable", false),
    );
    let of_a_refer = (
        true,
        writing.clone(),
        ("refers", &down, "unavailable", false),
    );
    let allowing = [(false, bind_ws()), (true, writing)]
        .into_iter()
        .flat_map(|(is_write, bind)| leaves.map(|row| (is_write, bind.clone(), row)));
    let others = [of_version_1, unlisted, of_a_refer];
    for (is_write, bind, (gateway, state, outcome, leave)) in allowing.chain(others) {
        let is_refer = gateway == "refers";
        let gateway = if is_refer { "away" } else { gateway };
        let (_recorded, mut provider) = bound_by(gateway, bind);
        if let Some(state) = state {
            provider.set_store(state).expect("the state applies");
        }
        let answer = if is_write {
            let (key, revision) = ("a-key".to_owned(), 1);
            let refer = ReferForm {
                key: key.clone(),
                revision,
                order: 1,
                fields: vec![],
            };
            let pair = RetireForm {
                key,
                revision,
                order: None,
            };
            let form = match is_refer {
                true => WriteForm::Refer(refer),
                false => WriteForm::Retire(pair),
            };
            let write = sent(WriteRequest {
                request_id: "r".to_owned(),
                handle: "h-1".to_owned(),
                source: "memory".to_owned(),
                write_id: "a-lamp".to_owned(),
                deadline_ms: 1000,
                form,
            });
            serde_json::to_value(provider.write("g", &write).expect("the gateway answers"))
        } else {
            let form = Map::from_iter([("offer".to_owned(), serde_json::json!({"parts": []}))]);
            let capture = SentCapture {
                request_id: "r".to_owned(),
                handle: "h-1".to_owned(),
                deadline_ms: 1000,
                form,
            };
            serde_json::to_value(
                provider
                    .capture("g", &capture)
                    .expect("the gateway answers"),
            )
        };
        assert_eq!(answer.expect("an answer encodes")["outcome"], outcome);
        let next = provider.find("g", &find());
        let refused =
            (next.as_ref()).is_err_and(|error| error.0.contains("ended before it answered"));
        assert_eq!(
            (next.is_ok(), refused),
            (leave, !leave),
            "{gateway}, {state:?}, a write: {is_write}: {next:?}"
        );
    }
    // A line written behind a loss answer with no request pending fails the next call at once, ahead of the probe.
    let (_recorded, mut provider) = bound("hold");
    provider
        .set_store(&StoreState::Unavailable)
        .expect("the store goes down");
    provider.find("g", &find()).expect("the gateway answers");
    std::thread::sleep(std::time::Duration::from_millis(500));
    let began = Instant::now();
    let failed = provider.find("g", &find());
    assert!(
        failed
            .as_ref()
            .is_err_and(|error| error.0.contains("no request asked for"))
            && began.elapsed() < std::time::Duration::from_millis(400),
        "{failed:?} after {:?}",
        began.elapsed()
    );
    // A gateway that ended with status 0 behind its loss answer fails the Bind that would replace it.
    let (recorded, mut provider) = bound("gone0");
    provider
        .set_store(&StoreState::Unavailable)
        .expect("the store goes down");
    provider.find("g", &find()).expect("the gateway answers");
    let rebound = provider.bind("g", &sent(bind_ws()));
    assert!(
        rebound
            .as_ref()
            .is_err_and(|error| error.0.contains("status: 0")),
        "{rebound:?}"
    );
    let gateways = (recorded.calls().iter())
        .filter(|call| *call == "gateway")
        .count();
    assert_eq!(gateways, 1, "no gateway replaces it");
    provider.open(None).expect("the next case opens");
    provider.stop().expect("the provider stops");
    // One that ended with status 0 behind its Bind, with its input open, fails its close.
    let (recorded, mut provider) = bound("quit");
    recorded.exited();
    let closed = provider.close("g");
    assert!(
        closed
            .as_ref()
            .is_err_and(|error| error.0.contains("ended on its own")),
        "{closed:?}"
    );
    let (recorded, mut provider) = bound("quit");
    recorded.exited();
    let left = provider.open(None);
    assert!(
        left.as_ref()
            .is_err_and(|error| error.0.contains("ended on its own")),
        "{left:?}"
    );
    for (gateway, call) in [("surplus", "find"), ("late", "close")] {
        let (_recorded, mut provider) = bound(gateway);
        let failed = if call == "find" {
            // The second line stands in the pipe with the Bind's answer; the pause lets the reader queue it.
            std::thread::sleep(std::time::Duration::from_millis(500));
            provider.find("g", &find()).map(drop)
        } else {
            provider.close("g")
        };
        assert!(
            failed
                .as_ref()
                .is_err_and(|error| error.0.contains("no request asked for")),
            "{gateway}, {call}: {failed:?}"
        );
    }
    for row in rows {
        row.join().expect("a row of the table");
    }
}

/// A restart of the store runs the launcher's `stop` and then its `start`, and waits for the store as the first start
/// does; behind a loss, which has stopped the daemon already, it runs the `start` alone. The gateway that stands open
/// stays so until its close, the next Bind starts another gateway, and a memory put ahead of it is retired. A `stop` that
/// fails or does not say that it ended a running daemon, a daemon never started, also one that a store state would have
/// stopped, and a `start` that fails each fail the restart, all but the last ahead of any start. Rejects a provider that
/// takes the step and leaves its daemon in place, also behind a `stop` whose failure it drops; one that takes a daemon's
/// crash for its stop, also at the loss ahead of the restart; one that closes the gateway; one that stops a daemon it has
/// stopped; and one that drops what it knows of the case's memories.
#[test]
fn a_restart_of_the_store_stops_and_starts_the_daemon_and_closes_no_gateway() {
    let recorded = Recorded::new();
    let mut provider = recorded.provider(&[
        ("GATEWAY", "again"),
        ("SEARCH", "starting"),
        ("STARTING", " starting"),
        ("SEED_ANSWERS", "ok ok"),
    ]);
    provider.open(None).expect("the launcher starts");
    let workspace = Statement::workspace("ws");
    provider.seed(&workspace).expect("the workspace is stated");
    let memory = Memory {
        content: MemoryContent {
            category: "FACT".to_owned(),
            summary: "kilo".to_owned(),
            rationale: String::new(),
        },
        writer: "assistant".to_owned(),
        lineage: "restart".to_owned(),
        author: None,
        own: false,
    };
    let put = Statement::Put {
        workspace: "ws".to_owned(),
        memory,
    };
    let stored = provider.seed(&put).expect("the put").expect("a pair");
    let request = sent(bind_ws());
    provider.bind("g", &request).expect("a Bind");
    let ahead = recorded.calls().len();
    for state in [
        StoreState::Restarted,
        StoreState::Unavailable,
        StoreState::Unavailable,
        StoreState::Restarted,
        StoreState::Restarted,
    ] {
        provider.set_store(&state).expect("the store state applies");
    }
    let real = std::fs::canonicalize(recorded.scratch.path().join("data")).unwrap();
    let start = ["start", "/dev/null", real.to_str().unwrap()];
    let expected = [
        &["stop"][..],
        &start,
        &["search status"; 2],
        &["stop"],
        &start,
        &["search status", "stop"],
        &start,
        &["search status"],
    ]
    .concat();
    assert_eq!(recorded.calls()[ahead..], expected);
    provider.close("g").expect("the gateway closes");
    provider
        .bind("g", &request)
        .expect("a Bind behind the restart");
    assert_eq!(
        recorded.calls()[ahead + expected.len()..],
        ["closed", "gateway"],
        "a new gateway"
    );
    let retire = Statement::Retire {
        key: stored.key,
        revision: stored.revision,
    };
    provider.seed(&retire).expect("a write behind the restart");

    let restarted = &[StoreState::Restarted][..];
    let lost = &[StoreState::Unavailable, StoreState::Restarted];
    for (word, states, said, starts) in [
        (("STOP", "fail"), restarted, "shutdown_timeout", 1),
        (
            ("STOP", "ended"),
            restarted,
            "no `stop` ended a running daemon",
            1,
        ),
        (
            ("STOP", "ended"),
            lost,
            "no `stop` ended a running daemon",
            1,
        ),
        (
            ("STOP", "unsaid"),
            restarted,
            "no `stop` ended a running daemon",
            1,
        ),
        (
            ("START", "ok refused"),
            restarted,
            "native_payload_invalid",
            2,
        ),
    ] {
        let recorded = Recorded::new();
        let mut provider = recorded.provider(&[("GATEWAY", "again"), word]);
        let unstarted = provider.set_store(&StoreState::Restarted);
        assert!(unstarted.is_err(), "no daemon runs to restart");
        (provider.set_store(&StoreState::Unavailable)).expect("no daemon runs");
        let unstarted = provider.set_store(&StoreState::Restarted);
        assert!(unstarted.is_err(), "no store state stopped a daemon");
        provider.open(None).expect("the launcher starts");
        provider.bind("g", &request).expect("the gateway answers");
        let failed = (states.iter()).find_map(|state| provider.set_store(state).err());
        assert!(
            (failed.as_ref()).is_some_and(|error| error.0.contains(said)),
            "{failed:?}"
        );
        let calls = recorded.calls();
        let started = calls.iter().filter(|call| *call == "start").count();
        assert_eq!(started, starts, "{calls:?}");
    }
}

/// A data root that was removed behind a loss, or removed and made anew, gets no start: the restart fails ahead of the
/// launcher, which stands outside the root and would record its call there. Rejects a provider that checks the root only
/// ahead of a `stop`, which a restart behind a loss does not run.
#[test]
fn a_restart_behind_a_loss_starts_no_daemon_in_a_data_root_that_was_replaced() {
    for made_anew in [false, true] {
        let recorded = Recorded::new();
        let mut provider = recorded.provider(&[]);
        provider.open(None).expect("the launcher starts");
        (provider.set_store(&StoreState::Unavailable)).expect("the store goes down");
        let root = recorded.scratch.path().join("data");
        std::fs::rename(&root, recorded.scratch.path().join("gone")).expect("the root goes");
        if made_anew {
            std::fs::create_dir(&root).expect("another root");
        }
        let failed = provider.set_store(&StoreState::Restarted).err();
        assert!(
            (failed.as_ref())
                .is_some_and(|error| error.0.contains("no longer the one of this run")),
            "{failed:?}"
        );
        assert_eq!(
            recorded.calls(),
            Vec::<String>::new(),
            "no call in the root"
        );
    }
}

/// Behind a restart the old gateway is sent the case's next line and its own answer is judged: one that answers
/// `unavailable` passes the case, whether it then ends with status 1 or stays until its close, and one that answers whole
/// fails it at that line, step 5 from 0, for its result.
/// Rejects a provider that closes the gateway at the restart and answers in its place, which never sends the line and so
/// hides a binding that goes on serving, one that takes the gateway's end for a failure since the store is ready again, and
/// one that fails a gateway for staying.
#[test]
fn a_gateway_that_stood_through_a_restart_is_judged_by_its_own_answer() {
    let find = |expect: Value| {
        serde_json::json!({"find": {"gateway": "g", "query": "kilo", "sources": ["memory"], "limit": 5,
            "deadline_ms": 5000, "expect": expect}})
    };
    let lost = serde_json::json!({"count": 0, "sources": [{"source": "memory", "outcome": "unavailable"}]});
    let case = one_workspace_case(serde_json::json!([
        put("kept", "kilo", ""),
        bind_g(),
        find(serde_json::json!({"count": 1, "includes": ["kept"]})),
        {"store": "restarted"},
        find(lost),
        {"close": {"gateway": "g"}},
    ]));
    for (gateway, passes, closes) in [
        ("loses", true, false),
        ("stays_lost", true, true),
        ("serves", false, false),
    ] {
        let recorded = Recorded::new();
        let mut provider = recorded.provider(&[("GATEWAY", gateway), ("SEED_ANSWERS", "ok")]);
        let report = run(&mut provider, std::slice::from_ref(&case), HOST_REVISION);
        let result = &report.cases[0].result;
        match result {
            CaseResult::Pass => assert!(passes, "{gateway}"),
            CaseResult::Fail {
                step: Some(5),
                reason,
            } if reason.contains("holds 1 results, not 0") => {
                assert!(!passes, "{gateway}: {result:?}");
            }
            other => panic!("{gateway}: {other:?}"),
        }
        let calls = recorded.calls();
        let of_the_gateway: Vec<&str> = (calls.iter().map(String::as_str))
            .filter(|call| ["find", "closed", "stop", "start"].contains(call))
            .collect();
        let mut expected = vec!["start", "find", "stop", "start", "find"];
        expected.extend(closes.then_some("closed"));
        assert_eq!(of_the_gateway, expected, "{gateway}");
    }
}

/// `open` returns once the store leaves `store_starting`: a status read that still names it is read again.
#[test]
fn open_reads_the_status_again_while_the_store_is_starting() {
    let recorded = Recorded::new();
    let mut provider =
        recorded.provider(&[("SEARCH", "starting"), ("STARTING", "starting starting")]);
    provider.open(None).expect("the store becomes ready");
    let reads = (recorded.calls().iter())
        .filter(|call| *call == "search status")
        .count();
    assert_eq!(reads, 3, "two reads of store_starting, then the ready one");
}

/// A release's build file, the base32 text of a `tar.xz`, is decoded and unpacked: the provider starts the
/// launcher inside it with the payload directory inside it, where the manifest stands, and the SHA-256 of the
/// payload manifest without one trailing newline, names the file's SHA-256 as the build and the unpacked launcher's as its
/// program, takes no other program, and stops the daemon ahead of a restart; a path that leaves the archive is refused, and
/// an unpacked launcher that changed since fails the first start, ahead of its first call, and the start of a restart.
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
    let manifest = b"{\"schema\":\"a manifest\"}\n\n";
    std::fs::write(tree.join("payload/payload-manifest.json"), manifest).expect("the manifest");
    // Links that leave the tree, to a file and to a directory with a manifest, and one that stays in it.
    let outside = scratch.path().join("outside");
    std::fs::create_dir(&outside).expect("a directory outside the tree");
    std::fs::write(outside.join("payload-manifest.json"), manifest).expect("a manifest outside");
    std::os::unix::fs::symlink(tree.join("bin/launcher"), tree.join("bin/outside"))
        .expect("a link out of the tree");
    std::os::unix::fs::symlink(&outside, tree.join("out")).expect("a link out of the tree");
    std::os::unix::fs::symlink("launcher", tree.join("bin/inner")).expect("a link in the tree");
    let archive = scratch.path().join("build.tar.xz");
    let mut packed = Command::new("tar");
    packed
        .arg("-cJf")
        .arg(&archive)
        .arg("-C")
        .arg(&tree)
        .args(["bin", "payload", "out"]);
    assert!(packed.status().expect("tar runs").success());
    let encoded = Command::new("base32")
        .arg(&archive)
        .output()
        .expect("base32 runs");
    assert!(encoded.status.success());
    let build_file = scratch.path().join("build.txt");
    std::fs::write(&build_file, &encoded.stdout).expect("the build file");
    let data = scratch.path().join("data");
    std::fs::create_dir(&data).expect("the data root");
    std::fs::write(scratch.path().join("broken.txt"), b"!!").expect("a broken build file");
    let from_file = |file: &str, launcher: &str, payload: &str| {
        BuildProvider::from_build_file(
            &scratch.path().join(file),
            Path::new(launcher),
            Path::new(payload),
            Vec::new(),
            &data,
        )
    };
    let from = |launcher: &str, payload: &str| from_file("build.txt", launcher, payload);
    let said = |made: Result<BuildProvider, ProviderError>| {
        made.err().map(|error| error.0).unwrap_or_default()
    };
    // A path with a parent or root component is refused before extraction: the broken build file never unpacks.
    for (launcher, payload) in [
        ("../bin/launcher", "payload"),
        ("/bin/launcher", "payload"),
        ("bin/../bin/launcher", "payload"),
        ("bin/launcher", "/payload"),
        ("bin/launcher", "payload/../payload"),
    ] {
        let refused = said(from_file("broken.txt", launcher, payload));
        assert!(
            refused.contains("leaves the archive"),
            "{launcher} {payload}: {refused}"
        );
    }
    // A failed unpack names its exit status, also where nothing reached its standard error.
    let broken = said(from_file("broken.txt", "bin/launcher", "payload"));
    assert!(broken.contains("exit status"), "{broken}");
    // Links that leave the archive are refused once it is unpacked, a missing path names itself, and a path of the
    // wrong file type is refused; a link inside the archive is taken.
    for (launcher, payload, text) in [
        ("bin/outside", "payload", "leaves the archive"),
        ("bin/launcher", "out", "leaves the archive"),
        ("bin/missing", "payload", "bin/missing in the build file"),
        ("payload", "payload", "payload has the wrong file type"),
        (
            "bin/launcher",
            "bin",
            "payload-manifest.json in the build file",
        ),
    ] {
        let refused = said(from(launcher, payload));
        assert!(refused.contains(text), "{launcher} {payload}: {refused}");
    }
    from("bin/inner", "payload").expect("a link inside the archive is taken");
    let mut provider = from("bin/launcher", "payload").expect("the build file unpacks");
    assert_eq!(
        provider.build_identity(),
        format!("{:x}", sha2::Sha256::digest(&encoded.stdout))
    );
    assert!(provider.name_program(Path::new(BIN)).is_err());
    assert_eq!(provider.program(), Some(sha256(RECORDING_LAUNCHER)));
    let unpacked = data.join("portable-conformance/build/bin/launcher");
    let changed = format!("{RECORDING_LAUNCHER}# changed\n");
    let refusal = ProviderError("the program changed after it was hashed".to_owned());
    std::fs::write(&unpacked, &changed).expect("a changed launcher");
    assert_eq!(provider.open(None).err(), Some(refusal.clone()));
    assert!(!data.join("calls").exists(), "a changed launcher ran");
    std::fs::write(&unpacked, RECORDING_LAUNCHER).expect("the launcher as it was");
    provider.open(None).expect("the launcher starts");
    std::fs::write(&unpacked, &changed).expect("a changed launcher");
    let restarted = provider.set_store(&StoreState::Restarted).err();
    assert_eq!(restarted, Some(refusal));
    drop(provider);
    let calls = std::fs::read_to_string(data.join("calls")).expect("the launcher ran");
    let calls: Vec<&str> = calls.lines().collect();
    let [start, "/dev/null", _, "manifest", "search status", "stop"] = calls.as_slice() else {
        panic!("{calls:?}");
    };
    let digest = format!(
        "{:x}",
        sha2::Sha256::digest(&manifest[..manifest.len() - 1])
    );
    let (head, payload) = (start.split_once(" --payload-dir ")).expect("a payload argument");
    assert_eq!(head, "start");
    let (payload, named) =
        (payload.split_once(" --payload-manifest-digest ")).expect("a digest argument");
    assert!(payload.ends_with("/build/payload"), "{payload}");
    assert_eq!(named, digest);
    assert!(
        !Path::new(payload).exists(),
        "the unpacked build is removed with the provider"
    );
}

/// A provider for the pinned build whose process a signal ends has a temporary directory that does not exist, and
/// leaves under its data root the one directory it made beside the product's own two, and nothing beside the data root.
/// The daemon runs on, and the unpacked launcher stops it by the words on the page of `BuildProvider`. The process is
/// this test's own, started again with a data root to use. Rejects a provider that makes anything in the temporary
/// directory, also where it moves it from there.
#[test]
fn a_provider_whose_process_ended_with_no_stop_leaves_all_it_made_under_its_data_root() {
    const NAME: &str =
        "a_provider_whose_process_ended_with_no_stop_leaves_all_it_made_under_its_data_root";
    const DATA_ROOT: &str = "PORTABLE_BUILD_UNSTOPPED_DATA_ROOT";
    if let Some(data) = std::env::var_os(DATA_ROOT) {
        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let made = BuildProvider::from_release(&repository, Path::new(&data));
        let mut provider = made.expect("the pinned build");
        provider.open(None).expect("the daemon starts");
        let _ = Command::new("sh").args(["-c", "kill -9 $PPID"]).status();
        unreachable!("the signal ends this process");
    }
    // Kept until the daemon reads stopped: the directory holds the only launcher that stops it.
    let scratch = tempfile::tempdir().expect("a scratch directory").keep();
    let root = std::fs::canonicalize(&scratch).expect("its real path");
    let data = root.join("data");
    std::fs::create_dir(&data).expect("the data root");
    let ended = Command::new(std::env::current_exe().expect("this test binary"))
        .args([NAME, "--exact", "--nocapture"])
        .env(DATA_ROOT, &data)
        .env("TMPDIR", root.join("absent"))
        .output()
        .expect("the process runs");
    let entries = |directory: &Path| {
        let read = std::fs::read_dir(directory).expect("the directory reads");
        let name = |entry: std::io::Result<std::fs::DirEntry>| entry.expect("an entry").file_name();
        let mut names: Vec<_> = read.map(name).collect();
        names.sort();
        names
    };
    let left = [&data, &root].map(|directory| entries(directory));
    let launcher = data.join("portable-conformance/build/build/payload/bin/eidnara-host");
    let unpacked = launcher.is_file();
    // Without a launcher in its place this crate's own binary stops the daemon, so that a failing run leaves none.
    let host = |command: &str| {
        let program = if unpacked {
            launcher.as_path()
        } else {
            Path::new(BIN)
        };
        let ran = Command::new(program)
            .arg(command)
            .env_clear()
            .env("XDG_DATA_HOME", &data)
            .output();
        let printed = ran.map(|ran| ran.stdout).unwrap_or_default();
        let printed: Value = serde_json::from_slice(&printed).unwrap_or_default();
        printed["state"].as_str().unwrap_or("no state").to_owned()
    };
    let states = ["status", "stop", "status"].map(host);
    if states[2] == "stopped" {
        std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
    }
    let signal = std::os::unix::process::ExitStatusExt::signal(&ended.status);
    assert_eq!(signal, Some(9), "{ended:?}");
    let own = [".eidnara-coordination", "eidnara", "portable-conformance"];
    assert_eq!(
        left,
        [
            own.map(std::ffi::OsString::from).to_vec(),
            vec!["data".into()]
        ]
    );
    assert!(unpacked, "the launcher stands in the provider's directory");
    assert_eq!(states, ["running", "stopped", "stopped"]);
}

#[path = "../../portable-conformance/tests/faulty/mod.rs"]
mod faulty;

/// One run of `cases` through the contract crate's client on a build of its own, and the steps by route.
fn through_client(cases: &[portable_conformance::Case]) -> (portable_conformance::Report, Routes) {
    let build = Build::new();
    let mut provider = ThroughClient::new(build.provider(), Client::new);
    let report = run(&mut provider, cases, HOST_REVISION);
    let routes = provider.routes().clone();
    provider.into_inner().stop().expect("the daemon stops");
    (report, routes)
}

/// CF1 through a client on a real build: every case has the result of the run at the interface, the five `stale`
/// cases, the cautions file and the three files that hide a memory not served in both runs, no step leaves its route, and
/// the counts by route are 397 sent, 6 refused and 14 raw: the scripted provider's 496 steps less the 79 of the nine
/// cases not served, which stop at their first Bind (42 of the `stale` cases, 9 of the cautions file, 14 of `hide.json`,
/// 5 of `host-records-beside-hidden.json` and 9 of `shared-case-3-fresh-run-behind-a-hide.json`).
/// The client answers at most three steps with its own `unavailable`: the calls `behind-the-end.json` sends behind
/// its gateway's own `unavailable` answer, where the provider waits for the gateway's exit up to its probe of 6 s
/// and the client 1,250 ms, so a slow teardown lets the client answer first, with the answer the provider gives.
/// At a step that expects another answer, the client's own `unavailable` fails its case.
#[test]
fn the_release_set_gives_the_same_results_through_the_contract_s_client_on_a_real_build() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let build = Build::new();
    let mut provider = build.provider();
    let direct = run(&mut provider, &cases, HOST_REVISION);
    provider.stop().expect("the daemon stops");
    assert!(direct.passed, "the run at the interface passes");
    let (through, routes) = through_client(&cases);
    assert!(through.passed, "the run through the client passes");
    assert_eq!(
        comparison(&direct, &through),
        Vec::<String>::new(),
        "cases whose results differ"
    );
    let unserved: HashSet<String> = case_names(&[
        "find-stale",
        "find-stale-corrected",
        "find-stale-retired",
        "find-stale-scan-bound",
        "label-cautioned",
        "hide",
        "host-records-beside-hidden",
        "shared-case-2-delayed-search",
        "shared-case-3-fresh-run-behind-a-hide",
    ])
    .into_iter()
    .collect();
    for report in [&direct, &through] {
        let not_served: HashSet<String> = report
            .not_served
            .iter()
            .map(|case| case.case.clone())
            .collect();
        assert_eq!(not_served, unserved);
    }
    assert_eq!(
        routes.left,
        Vec::<String>::new(),
        "steps where the client left its route"
    );
    assert_eq!((routes.sent, routes.refused, routes.raw), (397, 6, 14));
    let own = routes.unavailable;
    assert!(own <= 3, "{own} steps the client answered itself");
}

/// The planted faults of a client on a real build: the release set runs through each, twelve builds at a time, each
/// with a data root and a daemon of its own, and the comparison with the run at the interface names the faults the
/// set catches there, where the five `stale` cases, the cautions file and the files that hide a memory are not served. Each run
/// allows the client's own `unavailable` at three steps, the calls behind a gateway's end, as the run with no fault
/// does.
#[test]
fn the_release_set_catches_all_but_the_listed_faults_of_a_client_on_a_real_build() {
    use faulty::{FAULTS, Fault};
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let build = Build::new();
    let mut provider = build.provider();
    let at_interface = run(&mut provider, &cases, HOST_REVISION);
    provider.stop().expect("the daemon stops");
    assert!(at_interface.passed);
    let mut reports = Vec::new();
    for faults in FAULTS.chunks(12) {
        std::thread::scope(|scope| {
            let runs: Vec<_> = (faults.iter())
                .map(|&fault| {
                    let cases = &cases;
                    scope.spawn(move || {
                        let build = Build::new();
                        let (report, mut provider) =
                            faulty::through(build.provider(), fault, cases, 3);
                        provider.stop().expect("the daemon stops");
                        (fault, report)
                    })
                })
                .collect();
            reports.extend(runs.into_iter().map(|run| run.join().expect("a run")));
        });
    }
    let (uncaught, passing) = faulty::lists(&at_interface, &reports);
    let expected = [
        // As on the scripted provider: no answer carries the host session back.
        Fault::BindNamesAFixedHostSession,
        // Only the `stale` cases answer `stale`, and they are not served here.
        Fault::FindReadsStaleAsCurrent,
    ];
    assert_eq!(uncaught, expected, "the faults no case catches");
    // The case with values out of range is one that catches a client that reads a Read's refusal as unavailable.
    let catching = faulty::caught_by(
        &at_interface,
        &reports,
        Fault::ReadReadsARefusalAsUnavailable,
    );
    assert!(
        catching.contains(&faulty::case_name("out-of-range.json")),
        "{catching:?}"
    );
    // The suite's own word passes the run under one more, which the comparison alone catches.
    let expected = [
        Fault::BindNamesAFixedHostSession,
        Fault::BindDropsTheCapabilities,
        Fault::FindReadsStaleAsCurrent,
    ];
    assert_eq!(passing, expected, "the faults under which the run passes");
}

/// The launcher that puts a program in a serving gateway's place, ahead of the path in `LAUNCHED_HOST` and the gateway's
/// arguments. Every other command runs on that path, the launcher of [`Build::launch`], which hands `gateway --seed` to
/// the test seeder and the rest to the binary.
const PROGRAM_LAUNCHER: &str = r#"#!/bin/sh
if [ "$1" = gateway ] && [ "$2" != --seed ]; then
  exec "$LAUNCHED_PROGRAM" "$LAUNCHED_HOST" "$@"
fi
exec "$LAUNCHED_HOST" "$@"
"#;

/// One run of `cases` on a build of its own with `program` in each serving gateway's place and the binary named to the
/// provider, and the text of the log whose path the program reads in `log_variable`.
fn through_a_program(
    program: &Path,
    log_variable: &str,
    cases: &[Case],
) -> (portable_conformance::Report, String) {
    let build = Build::new();
    let (launcher, log) = (
        build.scratch.path().join("launcher"),
        build.scratch.path().join("program.log"),
    );
    write_program(&launcher, PROGRAM_LAUNCHER);
    let mut launch = build.launch();
    let host = std::mem::replace(&mut launch.launcher, launcher);
    launch.env.extend([
        ("LAUNCHED_HOST".into(), host.into_os_string()),
        ("LAUNCHED_PROGRAM".into(), program.into()),
        (log_variable.into(), log.clone().into_os_string()),
    ]);
    let mut provider =
        BuildProvider::new(launch, &build.scratch.path().join("link")).expect("the provider");
    provider.name_program(Path::new(BIN)).expect("the binary");
    let report = run(&mut provider, cases, HOST_REVISION);
    provider.stop().expect("the daemon stops");
    let written = std::fs::read_to_string(&log).expect("the program's log");
    (report, written)
}

/// Why a case cannot run through the tool mode, from its steps alone; `None` for one that can.
fn beyond_a_tool_call(case: &Case) -> Option<&'static str> {
    let mut bound = HashSet::new();
    let mut reason = None;
    for step in &case.steps {
        let (gateway, handle_of, deadline_ms) = match step {
            Step::Bind(bind) => {
                if !matches!(bind.expect, BindExpect::Bound { .. }) {
                    return Some("a Bind expected refused");
                }
                bound.insert(&bind.gateway);
                continue;
            }
            Step::Close(close) => {
                bound.remove(&close.gateway);
                continue;
            }
            Step::Find(find) => (&find.gateway, &find.handle_of, find.deadline_ms),
            Step::Read(read) => (&read.gateway, &read.handle_of, read.deadline_ms),
            _ => continue,
        };
        let (least, most) = DEADLINE_MS;
        if !(least..=most).contains(&deadline_ms) {
            reason = reason.or(Some("a deadline no call carries"));
        }
        if !bound.contains(gateway) || handle_of.as_ref().is_some_and(|other| other != gateway) {
            reason = reason.or(Some("a call under no binding of its own"));
        }
        if matches!(step, Step::Find(find) if find.candidates.is_some()) {
            reason = reason.or(Some("candidates no call carries"));
        }
    }
    reason
}

/// Two rules of the reasons that no release file reaches: a call behind its gateway's close has no binding until the
/// next Bind, and a call that spells out its own gateway's handle is its own.
#[test]
fn a_calls_binding_ends_at_its_close_and_its_own_handle_is_its_own() {
    let missing = serde_json::json!({"outcome": "missing"});
    let read = || read_g("unwritten".into(), missing.clone());
    let close = || serde_json::json!({"close": {"gateway": "g"}});
    let mut own = read();
    own["read"]["handle_of"] = "g".into();
    let mut foreign = read();
    foreign["read"]["handle_of"] = "h".into();
    let without = Some("a call under no binding of its own");
    for (steps, reason) in [
        (vec![bind_g(), own], None),
        (vec![bind_g(), foreign], without),
        (vec![bind_g(), close(), read()], without),
        (vec![bind_g(), close(), bind_g(), read()], None),
    ] {
        let case = one_workspace_case(steps.clone().into());
        assert_eq!(beyond_a_tool_call(&case), reason, "{steps:?}");
    }
}

/// CF1 through the tool mode on a real build: 38 of the 51 case files run with the example `tool_caller` in
/// each gateway's place, which starts `gateway --tools` with the case's Bind and sends each Find and Read as a tool
/// call, and each gives the result it has at the interface and through the contract crate's client: 30 pass, the
/// isolation cases of two servers at once among them, and 8 are not served, as by every build of release 1. The other 13
/// stand here by name, each with its reason, which the files' own steps give. The program's log holds one word for each
/// Find and Read of the 30. The server works each call under its launch's one deadline, 5,000 ms, where most of the files
/// state 1,000 for theirs, so this run holds the results and no deadline of a case; `portable_gateway/scripted.rs` holds
/// that a call has its launch's.
#[test]
fn the_carried_release_cases_give_the_same_results_through_the_tool_mode_on_a_real_build() {
    let left_out = [
        ("authority", "a call under no binding of its own"),
        ("behind-the-end", "a Bind expected refused"),
        ("bind-second", "a Bind expected refused"),
        ("bind-unknown-version", "a Bind expected refused"),
        ("denied", "a call under no binding of its own"),
        (
            "host-records-behind-a-restart",
            "candidates no call carries",
        ),
        ("host-records-beside-hidden", "candidates no call carries"),
        ("host-records-beside-memory", "candidates no call carries"),
        ("host-records-withheld", "candidates no call carries"),
        ("identity-project", "a Bind expected refused"),
        ("out-of-range", "a deadline no call carries"),
        (
            "shared-case-3-replay-and-fresh-work",
            "a Bind expected refused",
        ),
        ("unavailable", "a Bind expected refused"),
    ];
    let unserved = [
        "find-stale",
        "find-stale-corrected",
        "find-stale-retired",
        "find-stale-scan-bound",
        "hide",
        "label-cautioned",
        "shared-case-2-delayed-search",
        "shared-case-3-fresh-run-behind-a-hide",
    ];
    let mut cases = load_cases(&fixtures_dir()).expect("the case files load");
    assert_eq!(cases.len(), 51);
    let beyond: Vec<(String, &str)> = (cases.iter())
        .filter_map(|case| Some((case.name.clone(), beyond_a_tool_call(case)?)))
        .collect();
    let (names, reasons): (Vec<&str>, Vec<&str>) = left_out.into_iter().unzip();
    let expected: Vec<(String, &str)> = case_names(&names).into_iter().zip(reasons).collect();
    assert_eq!(beyond, expected);
    cases.retain(|case| beyond.iter().all(|(name, _)| *name != case.name));
    let unserved: HashSet<String> = case_names(&unserved).into_iter().collect();
    let asked = (cases.iter())
        .filter(|case| !unserved.contains(&case.name))
        .flat_map(|case| &case.steps)
        .filter(|step| matches!(step, Step::Find(_) | Step::Read(_)))
        .count();

    let build = Build::new();
    let mut provider = build.provider();
    let direct = run(&mut provider, &cases, HOST_REVISION);
    provider.stop().expect("the daemon stops");
    let (through_the_client, _) = through_client(&cases);
    // The packages and features of the hosted run of the tests, so that it compiles no second daemon library.
    let program = example_of(&["--workspace", "--all-features"], "tool_caller");
    let (through, calls) = through_a_program(&program, "TOOL_CALLER_LOG", &cases);
    assert!(through.passed, "{:#?}", through.cases);
    for other in [&direct, &through_the_client] {
        assert_eq!(comparison(other, &through), Vec::<String>::new());
    }
    let not_served: HashSet<String> = (through.not_served.iter())
        .map(|case| case.case.clone())
        .collect();
    assert_eq!(not_served, unserved);
    assert_eq!(calls, "call\n".repeat(asked), "one call for each step");
}

/// The example `tool_caller` passes on what the contract's decoder takes for an answer, and ends at anything else in the
/// first text block: an answer without its request id, which the program would otherwise put in by itself, one that
/// repeats a member, and a text that is none. A shell stands in the server's place and gives the block under the right
/// id of the call. The controls are an answer with a result, an empty one and a refusal that names no request id,
/// each as it is and with the mode's own `next_steps`, which the program takes out.
#[test]
fn the_tool_caller_ends_at_a_first_block_that_is_no_answer() {
    let program = example_of(&["--workspace", "--all-features"], "tool_caller");
    let directory = private_dir();
    let server = directory.path().join("server.sh");
    let stands_in = r#"echo '{"event":"answered","outcome":"bound","version":1,"capabilities":{}}' >&2
read -r initialize
echo '{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25"}}'
read -r initialized && read -r called && cat "$0.reply"
while read -r line; do :; done
"#;
    std::fs::write(&server, stands_in).expect("the server's script");
    let answers = |block: &str| {
        let reply = serde_json::json!({"jsonrpc": "2.0", "id": 2, "result": {"content": [{"type": "text", "text": block}]}});
        let path = directory.path().join("server.sh.reply");
        std::fs::write(path, format!("{reply}\n")).expect("the reply");
        let mut caller = Command::new(&program);
        caller.arg("sh").arg(&server);
        let mut caller = GatewayProcess::spawn(caller);
        let bind = gateway_process::bind("b-1", "ws-alpha");
        let handle = gateway_process::handle_of(&caller.exchange(&bind), "b-1");
        let find = gateway_process::find("f-1", &handle, "lantern");
        caller.send(find.to_string().as_bytes());
        let (status, printed, _) = caller.finish();
        (status, printed)
    };
    let sources = r#""sources":[{"source":"memory","outcome":"complete","freshness":"current"}]"#;
    let result = r#"{"source":"memory","key":"k","revision":1,"content":{"category":"FACT","summary":"a","rationale":""}}"#;
    for answer in [
        format!(r#"{{"request_id":"call-1","results":[{result}],{sources}}}"#),
        format!(r#"{{"request_id":"call-1","results":[],{sources}}}"#),
        r#"{"refusal":"malformed_request"}"#.to_owned(),
    ] {
        let mut expected: Value = serde_json::from_str(&answer).expect("JSON");
        expected["request_id"] = "f-1".into();
        let open = answer.strip_suffix('}').expect("an object");
        let told = format!(r#"{open},"next_steps":["Read it."]}}"#);
        for block in [&answer, &told] {
            let (status, printed) = answers(block);
            let [printed] = printed.as_slice() else {
                panic!("{block}: {printed:?}")
            };
            let printed: Value = serde_json::from_str(printed).expect("an answer line");
            assert_eq!((status, &printed), (0, &expected), "{block}");
        }
    }
    for block in [
        format!(r#"{{"results":[],{sources}}}"#),
        format!(r#"{{"request_id":"call-1","results":[],{sources},"results":[]}}"#),
        "no answer".to_owned(),
    ] {
        assert_eq!(answers(&block), (1, Vec::new()), "{block}");
    }
}

/// What a running daemon writes under its data root at times of its own: its store, the store's scratch directory and
/// its log. Its claim runner publishes a seeded memory there some seconds behind the write.
const THE_DAEMONS_OWN: [&str; 3] = [
    "eidnara/context",
    "eidnara/sqlite-tmp",
    ".eidnara-coordination/eidnara.log",
];

/// Each entry under `root` with its length, 0 for a directory, in the order of the paths, and nothing of
/// [`THE_DAEMONS_OWN`].
fn entries_under(root: &Path) -> Vec<(PathBuf, u64)> {
    let mut found = Vec::new();
    let mut directories = vec![root.to_path_buf()];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(&directory).expect("a directory under the root") {
            let path = entry.expect("an entry").path();
            if THE_DAEMONS_OWN.iter().any(|own| path == root.join(own)) {
                continue;
            }
            let entry = std::fs::symlink_metadata(&path).expect("the entry");
            let length = if entry.is_dir() { 0 } else { entry.len() };
            if entry.is_dir() {
                directories.push(path.clone());
            }
            found.push((path, length));
        }
    }
    found.sort();
    found
}

/// I1: a launch of the tool mode, a Find and a Read leave the daemon's active selection file and its connection record
/// byte for byte as they stood. I3: the data root holds the entries it held, each of its length, while the server is up
/// and behind its end. The listing leaves out the daemon's store and log, where the daemon writes at times of its own,
/// so a file that the server's process made there would not show; `portable_gateway/scripted.rs` holds that a call
/// asks the daemon for no write. A server that kept a record of itself beside the connection record, for its life or
/// longer, would add an entry; the control is a file made there and then added to, which the listing shows both times.
#[test]
fn a_tool_server_leaves_the_active_selection_and_the_connection_record_as_they_stand() {
    let build = Build::new();
    let mut provider = build.provider();
    provider.open(None).expect("the build starts");
    let workspace = "ws-kept".to_owned();
    let statement = Statement::workspace(&workspace);
    provider.seed(&statement).expect("the workspace is stated");
    let memory = Memory {
        content: MemoryContent {
            category: "FACT".to_owned(),
            summary: "the lantern rests".to_owned(),
            rationale: String::new(),
        },
        writer: "assistant".to_owned(),
        lineage: "kept".to_owned(),
        author: None,
        own: false,
    };
    let stored = (provider.seed(&Statement::Put { workspace, memory }))
        .expect("the memory is written")
        .expect("its key and revision");
    let files = [
        "harness-closures/active-selection.json",
        "run/connection.json",
    ];
    let read = || {
        files.map(|file| {
            let path = build.data_root().join("eidnara").join(file);
            let entry = std::fs::symlink_metadata(&path).expect("the daemon's file");
            assert!(entry.is_file(), "{} is another's file", path.display());
            std::fs::read(&path).expect("the daemon's file reads")
        })
    };
    let before = read();
    let held = entries_under(&build.data_root());
    for own in THE_DAEMONS_OWN {
        let stands = build.data_root().join(own).exists();
        assert!(stands, "{own} is no entry of the daemon's");
    }
    let bind = serde_json::json!({"request_id": "launch", "versions": [1], "workspace": "ws-kept", "principal": "p",
        "host_session": "s", "sources": ["memory"], "operations": ["find", "read"]});
    let mut server = GatewayProcess::start(&build.data_root(), &["--tools", &bind.to_string()]);
    let find = serde_json::json!({"query": "lantern", "sources": ["memory"], "limit": 5});
    let get =
        serde_json::json!({"source": "memory", "key": stored.key, "revision": stored.revision});
    let mut answer = |id: u64, name: &str, arguments: Value| {
        let reply = server.exchange(
            &serde_json::json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
            "params": {"name": name, "arguments": arguments}}),
        );
        gateway_process::answer_in(&reply["result"])
    };
    let (found, content) = (
        answer(1, "memory_find", find),
        answer(2, "memory_read", get),
    );
    assert_eq!(found["results"][0]["key"], stored.key, "{found}");
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(entries_under(&build.data_root()), held, "the server is up");
    let (status, left, log) = server.finish();
    assert_eq!((status, left), (0, Vec::new()), "{log}");
    assert!(read() == before, "a file of the daemon changed");
    assert_eq!(entries_under(&build.data_root()), held);
    let control = build.data_root().join("eidnara/run/control");
    std::fs::write(&control, b"").expect("a file beside the connection record");
    let made = entries_under(&build.data_root());
    assert_ne!(made, held);
    std::fs::write(&control, b"x").expect("the file takes a byte");
    assert_ne!(entries_under(&build.data_root()), made);
    std::fs::remove_file(&control).expect("the file is taken out");
    provider.stop().expect("the daemon stops");
}

/// CF1 through a client that is a program in a gateway's place on a real build, with no change to the provider: the
/// build provider is given a launcher of the test's own, a shell script that runs `gateway` in its serving mode
/// behind the conformance crate's example `client_filter`, `gateway --seed` on the test seeder, and every other command
/// on the binary. The provider writes its raw lines to the filter, and the filter's client writes each request it can
/// say to the real gateway. Every case has the result of the run at the interface, and the filter's log holds the
/// count worked by hand from the case files: of the 496 Bind, Find and Read steps, the nine cases not served stop
/// behind their first Bind and leave 79 unsent (42 of the `stale` cases, 9 of the cautions file, 14 of `hide.json`, 5
/// of `host-records-beside-hidden.json` and 9 of `shared-case-3-fresh-run-behind-a-hide.json`); of the 417 lines left,
/// the 14 with a member the contract does not define and
/// the 6 of `out-of-range.json` out of range are refused by the filter itself; and of the 397 that go to its client, the three steps of
/// `behind-the-end.json` behind the Find whose answer found the store lost are the client's own `unavailable`,
/// since the gateway ended behind that answer. The filter keeps serving there, and at that gateway's close it exits
/// with 1, which the provider's check of the exit accepts behind a lost daemon; the case passes only where that
/// check holds. The report's build identity is the launcher's digest.
#[test]
fn the_release_cases_give_the_same_results_through_a_client_that_is_a_program_in_a_gateway_s_place()
{
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let build = Build::new();
    let mut provider = build.provider();
    let at_interface = run(&mut provider, &cases, HOST_REVISION);
    provider.stop().expect("the daemon stops");
    assert!(at_interface.passed, "the run at the interface passes");
    let (through, words) =
        through_a_program(&example("client_filter"), "CLIENT_FILTER_LOG", &cases);
    assert!(through.passed, "the run through the filter passes");
    assert_eq!(
        comparison(&at_interface, &through),
        Vec::<String>::new(),
        "cases whose results differ"
    );
    let launcher = sha2::Sha256::digest(PROGRAM_LAUNCHER.as_bytes());
    assert_eq!(through.build, format!("{launcher:x}"));
    let count = |word: &str| words.lines().filter(|line| *line == word).count();
    let counted = (count("client"), count("itself"), count("unavailable"));
    assert_eq!(counted, (394, 20, 3), "the filter's lines");
    assert_eq!(words.lines().count(), 417, "one word for each line sent");
}

/// Runs the case files of `dir` on a real build, which serves and passes each of the `count` and leaves no daemon
/// behind the run.
fn passes_on_a_real_build(dir: &Path, count: usize) {
    let build = Build::new();
    let mut provider = build.provider();
    let report = run_dir(&mut provider, dir, HOST_REVISION).expect("the case files load");
    provider
        .stop()
        .expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    assert_eq!(report.cases.len(), count);
    for case in &report.cases {
        assert_eq!(case.result, CaseResult::Pass, "{}", case.name);
    }
}

/// The reach cases of the conformance crate, `tests/cases/reach`, which state rules of the contract that no file of
/// the release set reaches.
#[test]
fn every_reach_case_passes_on_a_real_build() {
    passes_on_a_real_build(&fixtures_dir().join("../tests/cases/reach"), 3);
}

/// Version 2's cases, `fixtures-version-2` of the conformance crate. This build lists none of `select`,
/// `summarize` and `edit`, so the cases that need one are not served.
#[test]
fn every_case_of_version_2_that_a_real_build_serves_passes_on_it() {
    let build = Build::new();
    let mut provider = build.provider();
    version_2::passes_but_for_the_operations_it_does_not_list(&mut provider, HOST_REVISION);
    provider
        .stop()
        .expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
}

/// Version 2's cases through a program on this build: `env` in the client's place hands every line on unchanged, and
/// each case has the result of the run at the interface, those among them that this build does not serve. Rejects a road
/// that refuses a request which the build answers or denies.
///
/// Three files are left out. Each sends a Find or a Read directly behind an answer that may have found the daemon lost.
/// There the provider waits up to 6 s for its gateway's exit, and the road 3.25 s for the answer, with no client in `env`
/// that answers in between, so a slow exit would fail them with no defect present. `reach-refused-sets-nothing.json`
/// stays: ahead of its Find a second `reach` takes that wait of 6 s, within the 120 s that the road gives a `reach`, and
/// this build's gateway has exited behind it.
#[test]
fn version_2s_cases_give_the_same_results_through_a_program_on_a_real_build() {
    let dir = fixtures_version_2_dir();
    let left_out = [
        "coverage-of-each-source",
        "end-of-a-binding",
        "end-of-an-alias",
    ];
    let left_out = left_out.map(|file| {
        let text = std::fs::read_to_string(dir.join(format!("{file}.json"))).expect("a case file");
        let case: Case = serde_json::from_str(&text).expect("a case");
        case.name
    });
    let mut cases = load_cases(&dir).expect("the case files load");
    cases.retain(|case| !left_out.contains(&case.name));
    let build = Build::new();
    let mut provider = build.provider();
    let direct = run(&mut provider, &cases, HOST_REVISION);
    provider.stop().expect("the daemon stops");
    assert!(direct.passed, "the run at the interface passes");
    let build = Build::new();
    let pipes = build.scratch.path().to_owned();
    let mut road = ThroughProgram::new(build.provider(), vec!["env".into()], Vec::new(), pipes);
    let through = run(&mut road, &cases, HOST_REVISION);
    let mut provider = road.into_inner().expect("each program ends");
    provider.stop().expect("the daemon stops");
    let differ = comparison(&direct, &through);
    let of = |case: &&CaseReport| differ.contains(&case.name);
    let reports: Vec<_> = through.cases.iter().filter(of).collect();
    assert_eq!(differ, Vec::<String>::new(), "{reports:#?}");
    assert_eq!(through.not_served, direct.not_served);
    assert_eq!(through.bound_versions, direct.bound_versions);
    assert_eq!(through.passed_over, direct.passed_over);
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
}

/// The pinned build defines no `capture`: it refuses a well-formed line of each form with `malformed_request` and the
/// request id that the line yields, on a gateway that is bound.
#[test]
fn the_pinned_build_refuses_a_well_formed_capture_under_its_request_id() {
    let build = Build::new();
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let provider = BuildProvider::from_release(&repository, &build.data_root());
    let mut provider = provider.expect("the pinned build");
    provider.open(None).expect("the daemon starts");
    let operations = ["find", "read", "capture", "infer"];
    let request = BindRequest {
        operations: operations.map(str::to_owned).to_vec(),
        ..bind_ws()
    };
    let extra = Map::new();
    let bound = provider.bind("g", &Sent { request, extra });
    let BindBody::Bound { handle, .. } = bound.expect("an answer").body else {
        panic!("the Bind is refused");
    };
    let part = serde_json::json!({"id": "a-kite", "by": "user", "text": "a paper kite"});
    let result = serde_json::json!({"work_id": "0".repeat(32), "output": "an output"});
    for (form, body) in [
        ("offer", serde_json::json!({ "parts": [part] })),
        ("work", serde_json::json!({})),
        ("result", result),
    ] {
        let capture = SentCapture {
            request_id: format!("c-{form}"),
            handle: handle.clone(),
            deadline_ms: 5_000,
            form: Map::from_iter([(form.to_owned(), body)]),
        };
        let line = decode_request(&capture.line());
        assert!(matches!(line, Ok(Request::Capture(_))), "{line:?}");
        let answer = provider.capture("g", &capture).expect("an answer");
        let refused =
            serde_json::json!({"request_id": capture.request_id, "refusal": "malformed_request"});
        assert_eq!(serde_json::json!(answer), refused);
    }
    provider.stop().expect("the daemon stops");
}

#[test]
fn the_provider_of_a_real_build_makes_a_repository_entry_but_where_none_is_stated() {
    let build = Build::new();
    let mut provider = build.provider();
    version_2::makes_a_repository_entry_but_where_none_is_stated(&mut provider);
    provider.stop().expect("the daemon stops");
}

/// One Find answers each of three people what her host granted of the six scopes, on a real build, which leaves no daemon
/// behind the run.
#[test]
fn one_find_over_the_six_scopes_passes_on_a_real_build() {
    let build = Build::new();
    let mut provider = build.provider();
    six_scopes::passes_one_find_over_the_six_scopes(&mut provider, HOST_REVISION);
    provider
        .stop()
        .expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
}

/// The build's own matcher, which counts the terms of a query of forty and more in one pass over a text: it finds a
/// term inside a longer word, outside ASCII and with an underscore, as it does for a shorter query. The contract
/// leaves the terms of a query to the provider, so the case stands here and in no directory of the conformance crate.
#[test]
fn a_query_of_forty_six_terms_finds_what_the_query_of_thirty_nine_does_on_a_real_build() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/portable-build");
    passes_on_a_real_build(&dir, 1);
}

/// RT1 from the release's own install text, the README's section on the pinned build, which lays CF3's marker itself: its
/// blocks behind the first run as written, in order, each as one shell command with `PATH` alone in the environment, in
/// a directory laid out as the unpacked build, where the launcher hands the seed to the test seeder and every other call
/// to the binary. The seed prints its pair, the reference client is bound, finds that memory
/// first with complete coverage and reads the walk's memory with its source kind and lineage, and `host stop` stops the
/// daemon that the client was answered by, which the reason tells from one that had ended before. This crate's build has
/// no release file, so the daemon's start is the test's own: of the first block, the line that defines `host` is used
/// here and the steps from `cd` on are compared. A text fails that has no `stop` or has it ahead of the client, that
/// lays the marker elsewhere, that states another memory, whose query or client arguments do not reach it, or whose
/// compared steps differ. No check here holds the first block's steps ahead of `cd`.
#[test]
fn the_install_text_of_the_pinned_build_runs_from_its_seed_to_its_stop() {
    let readme = include_str!("../../../README.md");
    let (_, section) = (readme.split_once("\n### The contract release's pinned build\n"))
        .expect("the README holds the section");
    let section = (section.split("\n### ").next())
        .and_then(|section| section.split("\n## ").next())
        .expect("the section's text");
    let blocks: Vec<&str> = (section.split("```bash\n").skip(1))
        .map(|block| {
            let (block, rest) = block.split_once("\n```").expect("a closed block");
            assert!(rest.starts_with('\n'), "a block with no end: {block}");
            block
        })
        .collect();
    let [chain, seed, client, stop] = blocks.as_slice() else {
        panic!("the section holds four bash blocks: {blocks:#?}");
    };
    let last_steps = r#"
  cd -P ../contract && contract=$PWD && mkdir -m 700 data &&
  digest=$(set -o pipefail; head -c -1 build/payload-manifest.json | sha256sum | cut -d ' ' -f 1) &&
  host start --payload-dir "$contract/build" --payload-manifest-digest "$digest" < /dev/null"#;
    assert!(chain.ends_with(last_steps), "{chain}");
    let host = (chain.lines().find(|line| line.starts_with("host() {")))
        .expect("the first block defines host");
    let build = Build::new();
    let contract = build.scratch.path();
    std::fs::create_dir_all(contract.join("build/payload/bin")).expect("the unpacked build");
    for (program, place) in [
        (build.launcher(), "build/payload/bin/eidnara-host"),
        (&example("reference_client"), "build/reference_client"),
    ] {
        std::os::unix::fs::symlink(program, contract.join(place)).expect("a program of the build");
    }
    let mut provider = build.provider();
    provider.open(None).expect("the build starts");
    let shell = |block: &str, answers: usize| -> Vec<Value> {
        let output = Command::new("timeout")
            .args(["60", "bash", "-c"])
            .arg(format!("contract=$PWD\n{host}\n{block}"))
            .current_dir(contract)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").expect("a PATH"))
            .output()
            .expect("bash runs");
        assert!(output.status.success(), "{block}\n{output:?}");
        let printed = String::from_utf8(output.stdout).expect("UTF-8 output");
        let lines: Vec<Value> = (printed.lines())
            .map(|line| serde_json::from_str(line).expect("each line is JSON"))
            .collect();
        assert_eq!(lines.len(), answers, "{block}\n{printed}");
        lines
    };
    let written = &shell(seed, 1)[0];
    let answers = shell(client, 3);
    let [bound, found, read] = [&answers[0], &answers[1], &answers[2]];
    assert!(bound["handle"].is_string(), "{bound}");
    assert_eq!(bound["scope"]["workspace"], "ws-1", "{bound}");
    let complete =
        serde_json::json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    assert_eq!(found["sources"], complete, "{found}");
    assert_eq!(found["results"][0]["key"], written["object_id"], "{found}");
    assert_eq!(
        found["results"][0]["revision"], written["revision"],
        "{found}"
    );
    assert_eq!(read["outcome"], "content", "{read}");
    assert_eq!(read["revision"], written["revision"], "{read}");
    let content = serde_json::json!({"category": "FACT", "summary": "the harbor opens at six", "rationale": ""});
    assert_eq!(read["content"], content, "{read}");
    assert_eq!(read["provenance"]["source_kind"], "assistant", "{read}");
    assert_eq!(read["provenance"]["lineage"], "eidnara_memory", "{read}");
    let stopped = &shell(stop, 1)[0];
    assert_eq!(stopped["state"], "stopped", "{stopped}");
    assert_eq!(stopped["reason"], "stopped", "{stopped}");
    assert_eq!(build.state(), "stopped", "the walk left its daemon running");
}
