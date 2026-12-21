//! Prototype of an outside seat: the release case files on a real build, once at the provider interface and once
//! with the contract crate's client between the suite and the build provider. The test prints each case's two
//! results, the steps by route and both runs' times, and holds what the run on this tree showed.
//!
//! Like `portable_build.rs`, this file compiles for Linux on x86-64 with glibc alone.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::os::unix::fs::PermissionsExt as _;
use std::time::{Duration, Instant};

use portable_conformance::{
    BuildProvider, Case, Launch, Report, Routes, ThroughClient, comparison, fixtures_dir,
    load_cases, run,
};
use portable_contract::Client;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const HOST_REVISION: &str = "through-client-prototype";

/// A data root, a development payload and the launch of this crate's binary over it, as `portable_build.rs` builds
/// them.
struct Build {
    scratch: tempfile::TempDir,
}

impl Build {
    fn new() -> Self {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        Self { scratch }
    }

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
        BuildProvider::new(launch, &self.scratch.path().join("data")).expect("the provider")
    }
}

/// One run of `cases` at the provider interface of a build of its own: the report and the suite's time.
fn direct(cases: &[Case]) -> (Report, Duration) {
    let build = Build::new();
    let mut provider = build.provider();
    let began = Instant::now();
    let report = run(&mut provider, cases, HOST_REVISION);
    let took = began.elapsed();
    provider.stop().expect("the daemon stops");
    (report, took)
}

/// One run of `cases` through the contract's client on a build of its own.
fn through(cases: &[Case]) -> (Report, Routes, Duration) {
    let build = Build::new();
    let mut provider: ThroughClient<BuildProvider, Client> =
        ThroughClient::new(build.provider(), Client::new);
    let began = Instant::now();
    let report = run(&mut provider, cases, HOST_REVISION);
    let took = began.elapsed();
    let routes = provider.routes().clone();
    let mut inner = provider.into_inner();
    inner.stop().expect("the daemon stops");
    (report, routes, took)
}

/// One run of `cases` on a build of its own with the contract's client on each gateway's own pipes.
fn on_the_pipes(cases: &[Case]) -> (Report, Routes, Duration) {
    let build = Build::new();
    let mut provider = build.provider().with_clients();
    let began = Instant::now();
    let report = run(&mut provider, cases, HOST_REVISION);
    let took = began.elapsed();
    let routes = provider.routes().clone();
    provider.stop().expect("the daemon stops");
    (report, routes, took)
}

/// Prints `form`'s comparison with the run at the interface and holds that no case differs and no step left its
/// route.
fn held(form: &str, at_interface: &Report, with_client: &Report, routes: &Routes) {
    let (text, differ) = comparison(at_interface, with_client, routes);
    println!("== {form}\n{text}");
    assert_eq!(
        differ,
        Vec::<String>::new(),
        "{form}: cases whose results differ"
    );
    assert_eq!(
        routes.left,
        Vec::<String>::new(),
        "{form}: steps where the client left its route"
    );
    let steps = routes.steps.len() as u64;
    assert_eq!(routes.sent + routes.refused + routes.raw, steps, "{form}");
}

#[test]
fn the_release_cases_give_the_same_results_through_the_contract_s_client_on_a_real_build() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let runs: usize = (std::env::var("THROUGH_CLIENT_RUNS").ok())
        .and_then(|runs| runs.parse().ok())
        .unwrap_or(1);
    let mut times = Vec::new();
    for _ in 0..runs {
        let (at_interface, direct_took) = direct(&cases);
        assert!(at_interface.passed, "the direct run passes");
        let (with_client, routes, through_took) = through(&cases);
        held(
            "a client in front of the provider",
            &at_interface,
            &with_client,
            &routes,
        );
        let (on_pipes, pipe_routes, pipes_took) = on_the_pipes(&cases);
        held(
            "the client on each gateway's own pipes",
            &at_interface,
            &on_pipes,
            &pipe_routes,
        );
        // The figures of the release set on a real build at this tree: 257 steps, 14 of them raw.
        let figures = |routes: &Routes| (routes.sent, routes.refused, routes.raw);
        assert_eq!(figures(&routes), (243, 0, 14));
        assert_eq!(figures(&pipe_routes), (243, 0, 14));
        times.push([direct_took, through_took, pipes_took].map(|took| took.as_secs_f64()));
    }
    for [direct_took, through_took, pipes_took] in times {
        println!(
            "the suite ran in {direct_took:.2} s at the interface, {through_took:.2} s with a client in front of the provider, {pipes_took:.2} s with the client on the gateways' pipes"
        );
    }
}

mod ends {
    use std::io::BufReader;
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant};

    use portable_conformance::Provider as _;
    use portable_contract::{
        BindBody, BindReply, BindRequest, CONTRACT_VERSION, Client, FindRequest, Reply,
    };

    use super::{BIN, Build};

    fn gateway(build: &Build) -> Command {
        let root = std::fs::canonicalize(build.scratch.path().join("data")).expect("the data root");
        let mut command = Command::new(BIN);
        command.arg("gateway").env_clear().stderr(Stdio::null());
        command.env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000");
        command.env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
        command.env("XDG_DATA_HOME", root);
        command
    }

    fn bind(workspace: String) -> BindRequest {
        BindRequest {
            request_id: String::new(),
            versions: vec![CONTRACT_VERSION],
            workspace,
            principal: "p".to_owned(),
            host_session: "s".to_owned(),
            sources: vec!["memory".to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: None,
            existing_project: false,
        }
    }

    /// The word of a Bind's reply, and the handle where it bound.
    fn word(reply: BindReply) -> (String, Option<String>) {
        match reply {
            BindReply::Answer(answer) => match answer.body {
                BindBody::Bound { handle, .. } => ("bound".to_owned(), Some(handle)),
                BindBody::Refused { refusal, .. } => (format!("{refusal:?}"), None),
            },
            other => (format!("{other:?}"), None),
        }
    }

    /// Binds, sends one Find and reports both, in milliseconds.
    fn round(client: &mut Client, workspace: String) -> String {
        let began = Instant::now();
        let (bound, handle) = word(client.bind(bind(workspace), Duration::from_secs(30)));
        let bind_ms = began.elapsed().as_millis();
        let Some(handle) = handle else {
            return format!("bind {bound} in {bind_ms} ms");
        };
        let find = FindRequest {
            request_id: String::new(),
            handle,
            query: "lantern".to_owned(),
            sources: vec!["memory".to_owned()],
            limit: 1,
            deadline_ms: 5000,
            candidates: None,
        };
        let began = Instant::now();
        let found = match client.find(find) {
            Reply::Answer(_) => "answered",
            Reply::Unavailable => "the client's own unavailable",
        };
        let find_ms = began.elapsed().as_millis();
        format!("bind {bound} in {bind_ms} ms, find {found} in {find_ms} ms")
    }

    /// A gateway ended as `Client::spawn` ends it: the client's drop kills the child.
    fn killed(build: &Build, workspace: String) -> String {
        let mut client = Client::spawn(&mut gateway(build)).expect("a gateway starts");
        round(&mut client, workspace)
    }

    /// A gateway ended as the contract's framing says: its input closes, and it exits.
    fn closed(build: &Build, workspace: String) -> String {
        let mut command = gateway(build);
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child: Child = command.spawn().expect("a gateway starts");
        let (input, output) = (
            child.stdin.take().expect("piped"),
            child.stdout.take().expect("piped"),
        );
        let mut client = Client::new(BufReader::new(output), input).expect("a client");
        let said = round(&mut client, workspace);
        drop(client);
        let began = Instant::now();
        let status = child.wait().expect("the gateway exits");
        format!(
            "{said}, exit {status} after {} ms",
            began.elapsed().as_millis()
        )
    }

    /// A gateway ended by the prototype's `Client::close`: the client closes its input and learns its exit.
    fn closed_by_the_client(build: &Build, workspace: String) -> String {
        let mut client = Client::spawn(&mut gateway(build)).expect("a gateway starts");
        let said = round(&mut client, workspace);
        let began = Instant::now();
        let status = client.close(Duration::from_secs(10));
        let exit = status.map_or("no exit".to_owned(), |status| status.to_string());
        format!(
            "{said}, exit {exit} after {} ms",
            began.elapsed().as_millis()
        )
    }

    /// Prints what each of `rounds` gateways in a row answers under each way of ending the one before it, and
    /// holds that every Bind is bound and every Find answered, and that a gateway whose input closes, by the
    /// suite's own hand or by the client's close, exits with status 0.
    #[test]
    fn gateways_in_a_row_ended_by_the_client_s_drop_and_by_the_end_of_their_input() {
        let rounds: usize = (std::env::var("THROUGH_CLIENT_ROUNDS").ok())
            .and_then(|rounds| rounds.parse().ok())
            .unwrap_or(24);
        for (name, end, exit) in [
            (
                "input closed",
                closed as fn(&Build, String) -> String,
                ", exit exit status: 0 ",
            ),
            ("killed by the client's drop", killed, ""),
            (
                "closed by the client's close",
                closed_by_the_client,
                ", exit exit status: 0 ",
            ),
        ] {
            let build = Build::new();
            let mut provider = build.provider();
            provider.open(None).expect("the daemon starts");
            for number in 0..rounds {
                let said = end(&build, format!("ws-{number}"));
                println!("{name} {number}: {said}");
                assert!(
                    said.starts_with("bind bound in ") && said.contains(", find answered in "),
                    "{name} {number}: {said}"
                );
                assert!(said.contains(exit), "{name} {number}: {said}");
            }
            provider.stop().expect("the daemon stops");
        }
    }
}

/// A case of the prototype's own, outside the release set: a Find, a Read and a Find sent on a gateway behind the
/// answer that found the store down. On a real build that gateway has exited, so at the interface the provider
/// makes the three answers up, and with the client on the gateway's pipes the client answers them itself, from the
/// end of the gateway's output.
#[test]
fn requests_behind_a_gateway_s_end_are_answered_by_the_client_itself_on_the_gateway_s_pipes() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../portable-conformance/tests/cases/behind-the-end");
    let cases = load_cases(&dir).expect("the case loads");
    let (at_interface, _) = direct(&cases);
    assert!(at_interface.passed, "{at_interface:?}");
    let (with_client, routes, _) = through(&cases);
    held(
        "a client in front of the provider",
        &at_interface,
        &with_client,
        &routes,
    );
    assert_eq!(
        routes.unavailable, 0,
        "the provider behind the client makes the answers up"
    );
    let (on_pipes, pipe_routes, _) = on_the_pipes(&cases);
    held(
        "the client on each gateway's own pipes",
        &at_interface,
        &on_pipes,
        &pipe_routes,
    );
    assert_eq!(
        pipe_routes.unavailable, 3,
        "the client's own unavailable, three times"
    );
}

#[path = "../../portable-conformance/tests/faulty/mod.rs"]
mod faulty;

/// The planted faults of a client on a real build: one row for each fault with the files of the cases that catch
/// it, and the faults no case of the release set catches there, where the four `stale` cases are not served.
#[test]
fn the_release_cases_catch_all_but_the_listed_faults_of_a_client_on_a_real_build() {
    use faulty::{FAULTS, Fault, Verdict};
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let files = faulty::files();
    let (at_interface, _) = direct(&cases);
    assert!(at_interface.passed);
    let mut uncaught = Vec::new();
    // Each run has a build, a data root and a daemon of its own, twelve at a time.
    for faults in FAULTS.chunks(12) {
        let reports: Vec<Report> = std::thread::scope(|scope| {
            let runs: Vec<_> = (faults.iter())
                .map(|fault| {
                    scope.spawn(|| {
                        let build = Build::new();
                        let (report, mut provider) =
                            faulty::through(build.provider(), *fault, &cases);
                        provider.stop().expect("the daemon stops");
                        report
                    })
                })
                .collect();
            (runs.into_iter())
                .map(|run| run.join().expect("a run"))
                .collect()
        });
        for (fault, report) in faults.iter().zip(&reports) {
            let verdict = Verdict::of(&at_interface, report, &files);
            println!("{}", verdict.row(*fault));
            if !verdict.caught() {
                uncaught.push(*fault);
            }
        }
    }
    let expected = [
        Fault::BindAllowsItsFirstSourceAlone,
        Fault::BindNamesAFixedHostSession,
        Fault::FindDropsTheLabels,
        Fault::FindReadsStaleAsCurrent,
        Fault::ReadReadsARefusalAsUnavailable,
        Fault::ReadDropsTheLabel,
    ];
    assert_eq!(uncaught, expected);
}

/// The prototype's case with typed values out of their ranges on a real build: the gateway refuses its six
/// out-of-range steps at the interface, and with the client on the gateway's pipes the client refuses the six
/// itself and writes nothing.
#[test]
fn values_out_of_range_are_refused_by_the_gateway_at_the_interface_and_by_the_client_on_its_pipes()
{
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../portable-conformance/tests/cases/out-of-range");
    let cases = load_cases(&dir).expect("the case loads");
    let (at_interface, _) = direct(&cases);
    assert!(at_interface.passed, "{at_interface:?}");
    let (on_pipes, routes, _) = on_the_pipes(&cases);
    held(
        "the client on each gateway's own pipes",
        &at_interface,
        &on_pipes,
        &routes,
    );
    assert_eq!((routes.sent, routes.refused, routes.raw), (3, 6, 0));
}

/// The conformance crate's example `client_filter`, built here as `portable_build.rs` builds the reference client.
fn client_filter() -> std::path::PathBuf {
    let output = std::process::Command::new(env!("CARGO"))
        .args(["build", "--locked", "-p", "portable-conformance"])
        .args(["--example", "client_filter", "--message-format=json"])
        .current_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .output()
        .expect("cargo runs");
    assert!(output.status.success(), "{output:?}");
    let printed = String::from_utf8(output.stdout).expect("UTF-8 messages");
    (printed.lines())
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|message| {
            message["reason"] == "compiler-artifact" && message["target"]["name"] == "client_filter"
        })
        .and_then(|message| message["executable"].as_str().map(std::path::PathBuf::from))
        .expect("cargo names the filter's executable")
}

/// A client as a process, with no change to the provider: the build provider is given a launcher of the test's
/// own, a shell script that runs every command of the binary as it stands but `gateway` in its serving mode, which
/// it runs behind `client_filter`. The provider then writes its raw lines to the filter, and the contract crate's
/// client inside the filter writes every request it can say to the real gateway. The release set gives the same
/// results as at the interface; the filter's own log counts the lines its client took and the lines it refused
/// itself, which never reached the gateway.
#[test]
fn the_release_cases_give_the_same_results_through_a_client_that_is_a_process_in_the_launcher_s_place()
 {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let (at_interface, direct_took) = direct(&cases);
    assert!(at_interface.passed, "the direct run passes");
    let build = Build::new();
    let filter = client_filter();
    let (wrapper, log) = (
        build.scratch.path().join("launcher"),
        build.scratch.path().join("filter.log"),
    );
    let script = format!(
        "#!/bin/sh\nif [ \"$1\" = gateway ]; then\n  for argument in \"$@\"; do\n    [ \"$argument\" = --seed ] && exec '{BIN}' \"$@\"\n  done\n  exec '{}' '{BIN}' \"$@\"\nfi\nexec '{BIN}' \"$@\"\n",
        filter.display()
    );
    std::fs::write(&wrapper, script).expect("the launcher");
    let mode = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(&wrapper, mode).expect("the launcher's mode");
    let payload = build.scratch.path().join("payload");
    let launch = Launch {
        launcher: wrapper,
        start_args: vec!["--payload-dir".into(), payload.into_os_string()],
        env: vec![
            ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
            ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
            ("CLIENT_FILTER_LOG".into(), log.clone().into_os_string()),
        ],
    };
    let mut provider =
        BuildProvider::new(launch, &build.scratch.path().join("data")).expect("the provider");
    let began = Instant::now();
    let through_filter = run(&mut provider, &cases, HOST_REVISION);
    let took = began.elapsed();
    provider.stop().expect("the daemon stops");
    let (text, differ) = comparison(&at_interface, &through_filter, &Routes::default());
    println!("{text}");
    let words = std::fs::read_to_string(&log).expect("the filter's log");
    let count = |word: &str| words.lines().filter(|line| *line == word).count();
    let (client, itself, unavailable) = (count("client"), count("itself"), count("unavailable"));
    println!(
        "the filter's lines: {client} through its client, {itself} refused by the filter itself, {unavailable} answered by the client's own unavailable; the suite ran in {:.2} s at the interface and {:.2} s through the filter",
        direct_took.as_secs_f64(),
        took.as_secs_f64()
    );
    assert_eq!(differ, Vec::<String>::new(), "cases whose results differ");
    assert_eq!((client, itself, unavailable), (243, 14, 0));
}
