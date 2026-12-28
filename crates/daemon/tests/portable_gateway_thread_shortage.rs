//! An outside seat's probe (h78, attack, faults): the shipped daemon, a bound gateway and an integration's route
//! under an operating system that gives the daemon no new thread for a moment. Every party but the integration's
//! client and the test seeder, which writes a memory ahead of the shortage, is a child process of this crate's own
//! `eidnara-host` under a data root of the test's own.
//!
//! The fault is the daemon's soft `RLIMIT_NPROC`, lowered from outside to 1 and raised back: every start of a
//! thread fails with `EAGAIN` meanwhile, as it does for each process of a user, a container or a service slice
//! that has reached its bound on processes and threads, and every thread the daemon already runs keeps running.
//! It leaves out a hard limit, which no process can raise back.
//!
//! What holds, and the test asserts it as its control: a gateway bound before the shortage answers Find inside
//! the shortage and Find and Read behind it; a Bind inside the shortage is refused with `daemon_busy`, a word that
//! says to bind again later, and binds behind it; `status` reads `running`; the daemon does not exit.
//!
//! What the test holds next: behind the shortage, the route whose `session.delete` fell inside it deletes its
//! session, and another session's route, under another project, takes a capture. At the commit that
//! added this file they did not: the delete's work started a listing thread with `Scope::spawn`, which panics
//! where the start fails, while it held the capture commit gate, and every later holder of that gate panicked at
//! the poisoned lock. See the finding of the outside seat `outside-attack-faults` (h78) of the portable memory
//! interface campaign.
//!
//! What the test holds last: a refused delete kept its session whole. The delete of the session that holds a
//! capture fell inside the shortage too; behind it both of the session's captures wait, and the retry takes them.
//!
//! A second test holds the daemon's log: a configuration warning owed behind the shortage reaches it. At the
//! commit the finding was made on it did not. `host_runtime::stderr_line` started its writer thread at the first
//! line it was given and kept the outcome of that one start for the life of the process, so a first line inside the
//! shortage left every later line dropped: the configuration warnings, the memory store's open failure and the
//! host runtime's lines on a route's deferred close. The daemon's first report has since become a line of its
//! start, which on an idle host comes ahead of this shortage, so `crates/host-runtime/tests/stderr_line.rs` holds the
//! writer's first start.
//! Its control, the same steps with no shortage, passes.
//!
//! Like the lifecycle tests that start the binary, this file compiles for Linux on x86-64 with glibc alone.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use rustix::process::{Pid, Resource, Rlimit, prlimit};
use serde_json::{Value, json};
use support::gateway_process::{GatewayProcess, bind, find, handle_of, read, seeding_command};
use support::log_time::text_of;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-h78";

/// A data root, a development payload and the commands of this crate's binary over them.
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

    fn data_root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(BIN);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", self.data_root())
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
        command
    }

    /// Runs a lifecycle command and returns its record.
    fn lifecycle(&self, args: &[&str]) -> Value {
        let output = (self.command(args).stdin(Stdio::null()).output()).expect("the command runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    fn start(&self) -> Value {
        let payload = self.scratch.path().join("payload");
        self.lifecycle(&["start", "--payload-dir", payload.to_str().expect("UTF-8")])
    }

    fn daemon_pid(&self) -> u32 {
        let path = self.data_root().join("eidnara/run/host-lifecycle.json");
        let record: Value =
            serde_json::from_slice(&std::fs::read(path).expect("the lifecycle record"))
                .expect("JSON");
        u32::try_from(record["pid"].as_u64().expect("the daemon's process id"))
            .expect("a process id")
    }

    /// Puts one memory through the test seeder and returns the head it printed.
    fn seed(&self, name: &str) -> Value {
        let statement = json!({"workspace": WORKSPACE, "existing_project": false, "write": {"put": {
            "name": name,
            "memory": {"category": "DECISION", "summary": summary(name),
                "rationale": format!("the seat's reason for {name}zq"), "source_kind": "user",
                "lineage": name}}}});
        let output = seeding_command(&self.data_root(), &statement.to_string())
            .output()
            .expect("the test seeder runs");
        assert!(
            output.status.success(),
            "the seeding statement was not written: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).expect("the head the test seeder printed")
    }

    fn publication(&self) -> PathBuf {
        host_runtime::runtime_dir_path(Some(&self.data_root()))
            .expect("the runtime directory")
            .join(host_runtime::CONNECTION_FILE_NAME)
    }

    fn log(&self) -> String {
        let path = self.data_root().join(".eidnara-coordination/eidnara.log");
        String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()).into_owned()
    }
}

impl Drop for Build {
    /// Stops the daemon where a failed assertion left it running, ahead of the removal of its data root.
    fn drop(&mut self) {
        let _ = self.command(&["stop"]).stdin(Stdio::null()).output();
    }
}

/// A memory's summary: one word that no other memory's text holds, so a Find of the word names the memory alone.
fn summary(name: &str) -> String {
    format!("{name}zq stands as the seat wrote it")
}

/// A process that the operating system gives no new thread: its soft `RLIMIT_NPROC` stands at 1, below the count
/// of the user's processes and threads, so every `clone` of its fails with `EAGAIN`. Dropping the value raises the
/// limit back, also while a failed assertion unwinds, so that the daemon can be stopped.
struct Shortage {
    pid: Pid,
    /// When the process started, which tells it from a later process of the same id.
    started: String,
    whole: Rlimit,
}

impl Shortage {
    /// The limit of `pid` alone, which has to run this crate's binary: the id comes from a file, and the system can
    /// give an ended daemon's id to another process. A window between the look and the call stays.
    fn of(pid: u32) -> Self {
        assert!(
            runs_the_binary(pid),
            "the daemon ended ahead of the shortage"
        );
        let pid = Pid::from_raw(i32::try_from(pid).expect("a process id")).expect("a process id");
        // The hard limit stays as it stands, so that the soft one can rise back.
        let short = Rlimit {
            current: Some(1),
            maximum: hard_limit(pid.as_raw_nonzero().get()),
        };
        let started = started_at(pid).expect("the daemon's start time");
        let whole = prlimit(Some(pid), Resource::Nproc, short).expect("the soft limit lowers");
        Self {
            pid,
            started,
            whole,
        }
    }
}

impl Drop for Shortage {
    fn drop(&mut self) {
        // A process that has ended meanwhile has no limit to raise.
        if started_at(self.pid).as_ref() == Some(&self.started) {
            let _ = prlimit(Some(self.pid), Resource::Nproc, self.whole);
        }
    }
}

/// The start time of the process `pid`, in the system's own ticks.
fn started_at(pid: Pid) -> Option<String> {
    let stat = std::fs::read_to_string(format!("/proc/{}/stat", pid.as_raw_nonzero())).ok()?;
    // The program's name stands in parentheses and can hold spaces; the start time is the 20th field behind it.
    let (_, fields) = stat.rsplit_once(") ")?;
    fields.split(' ').nth(19).map(str::to_owned)
}

/// Whether the process `pid` runs this crate's binary.
fn runs_the_binary(pid: u32) -> bool {
    let ours = std::fs::canonicalize(BIN).ok();
    ours.is_some() && std::fs::read_link(format!("/proc/{pid}/exe")).ok() == ours
}

const UNBOUND: &str = "the limit binds no thread of this daemon, so this run shows nothing";

/// Whether the limit can leave the daemon `pid` its threads, as it does a process of root or one that holds
/// CAP_SYS_RESOURCE or CAP_SYS_ADMIN. The limit can still bind root of a user namespace.
fn privileged(pid: u32) -> bool {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).expect("its status");
    let field = |name: &str| {
        let rest = status.lines().find_map(|line| line.strip_prefix(name));
        let first = rest.and_then(|rest| rest.split_whitespace().next());
        first.expect("a field of the status").to_owned()
    };
    let capabilities = u64::from_str_radix(&field("CapEff:"), 16).expect("the capabilities");
    field("Uid:") == "0" || capabilities & (1 << 21 | 1 << 24) != 0
}

/// The route of one integration's session on the daemon's module `context`.
async fn route(
    client: &host_runtime::Client,
    build: &Build,
    session: &str,
) -> host_runtime::ClientRoute {
    let root = build.scratch.path().join(session);
    std::fs::create_dir_all(root.join("project")).expect("the session's project");
    let target = host_runtime::RouteTarget {
        module_id: "context".to_owned(),
        kind: host_runtime::TargetKind::ToolProvider,
    };
    let identity = support::direct_host::identity(&root, "opencode", session);
    (client.open_route(target, identity).await).expect("the context route opens")
}

/// One request on an integration's route: the answer's JSON, or the code of the error the daemon answered.
async fn call(
    client: &host_runtime::Client,
    route: host_runtime::ClientRoute,
    body: Value,
) -> Value {
    let options = host_runtime::RequestOptions {
        timeout: Duration::from_secs(30),
        ..host_runtime::RequestOptions::default()
    };
    match client
        .request(route, body.to_string().into_bytes(), options)
        .await
    {
        Ok(response) => serde_json::from_slice(&response.body).expect("the answer is JSON"),
        Err(error) => json!({"error": error.code(), "message": error.to_string()}),
    }
}

/// The hard `RLIMIT_NPROC` of `pid`, which the shortage leaves as it stands; `None` where it is unlimited.
fn hard_limit(pid: i32) -> Option<u64> {
    let limits =
        std::fs::read_to_string(format!("/proc/{pid}/limits")).expect("the process's limits");
    let line = (limits.lines())
        .find(|line| line.starts_with("Max processes"))
        .expect("the line of processes");
    line.split_whitespace()
        .nth(3)
        .and_then(|hard| hard.parse().ok())
}

/// Whether `condition` holds within `bound`, asked every 100 ms.
fn within(bound: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let began = Instant::now();
    loop {
        if condition() {
            return true;
        }
        if began.elapsed() >= bound {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn delete(session: &str) -> Value {
    json!({"method": "session.delete", "session_id": session})
}

fn capture(session: &str, id: &str) -> Value {
    json!({"method": "memory.capture", "session_id": session, "model": "test/model",
        "messages": [{"id": id, "role": "user", "text": "Use port 4321 for staging. Now fix the test."}]})
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gateways_and_integrations_are_served_behind_a_moment_with_no_new_thread() {
    let build = Build::new();
    let started = build.start();
    assert_eq!(started["state"], "running", "{started}");
    let marker = build.data_root().join("eidnara/portable-seeding.marker");
    std::fs::write(marker, b"").expect("the seeding marker");
    let ready = within(Duration::from_secs(60), || {
        let asked = (build.command(&["search", "status"]).stdin(Stdio::null())).output();
        let status: Value =
            serde_json::from_slice(&asked.expect("the command runs").stdout).unwrap_or(Value::Null);
        status["kind"] == "status" && status["state"]["reason"] != "store_starting"
    });
    assert!(ready, "the store did not leave store_starting within 60 s");
    let head = build.seed("m1");
    let key = head["object_id"]
        .as_str()
        .expect("the head's key")
        .to_owned();
    let revision = head["revision"].as_u64().expect("the head's revision");
    let pid = build.daemon_pid();

    // Ahead of the shortage: a bound gateway, and two sessions of an integration on routes of their own, each
    // under a project of its own. One takes a capture and the other deletes its session.
    let mut gateway = GatewayProcess::start(&build.data_root(), &[]);
    let handle = handle_of(&gateway.exchange(&bind("b-1", WORKSPACE)), "b-1");
    let found = |answer: Value| {
        let keys = (answer["results"].as_array().into_iter().flatten())
            .filter_map(|result| result["key"].as_str().map(str::to_owned));
        (
            answer["sources"][0]["outcome"].clone(),
            keys.collect::<Vec<_>>(),
        )
    };
    let whole = (json!("complete"), vec![key.clone()]);
    assert_eq!(
        found(gateway.exchange(&find("f-1", &handle, "m1zq"))),
        whole
    );
    let client = host_runtime::Client::connect(build.publication()).await;
    let client = client.expect("the daemon authenticates");
    let deleting = route(&client, &build, "s-h78-1").await;
    let capturing = route(&client, &build, "s-h78-2").await;
    let captured = call(&client, capturing, capture("s-h78-2", "m-1")).await;
    assert_eq!(captured["state"], "accepted", "{captured}");
    let deleted = call(&client, deleting, delete("s-h78-1")).await;
    assert_eq!(deleted["ok"], true, "{deleted}");

    // Inside the shortage: the bound gateway finds, a Bind is told to come again, and the deletes of both sessions
    // are sent. The log's writer runs by then, so it takes the lines of the refused deletes.
    assert!(within(Duration::from_secs(10), || !build.log().is_empty()));
    let shortage = Shortage::of(pid);
    assert_eq!(
        found(gateway.exchange(&find("f-2", &handle, "m1zq"))),
        whole
    );
    let mut late = GatewayProcess::start(&build.data_root(), &[]);
    let refused = late.exchange(&bind("b-1", WORKSPACE));
    let inside = call(&client, deleting, delete("s-h78-1")).await;
    let kept = call(&client, capturing, delete("s-h78-2")).await;
    drop(shortage);
    let served = refused.get("refusal").is_none() && inside["ok"] == true && kept["ok"] == true;
    if served && privileged(pid) {
        assert!(std::env::var_os("CI").is_none(), "{UNBOUND}");
        eprintln!("{UNBOUND}");
        return;
    }
    assert_eq!(refused["refusal"], "daemon_busy", "{refused}");

    // Behind the shortage, the control: the daemon runs, a Bind binds, and the bound gateway finds and reads.
    assert!(runs_the_binary(pid), "the daemon ended: {}", build.log());
    let status = build.lifecycle(&["status"]);
    assert_eq!(status["state"], "running", "{status}");
    handle_of(&late.exchange(&bind("b-2", WORKSPACE)), "b-2");
    assert_eq!(
        found(gateway.exchange(&find("f-3", &handle, "m1zq"))),
        whole
    );
    let content = gateway.exchange(&read("r-1", &handle, &key, revision));
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(content["content"]["summary"], summary("m1"), "{content}");

    // Behind the shortage, the integration's routes: the session is deleted, and the other session's route, of
    // another project, takes a capture.
    let deleted = call(&client, deleting, delete("s-h78-1")).await;
    let captured = call(&client, capturing, capture("s-h78-2", "m-2")).await;
    assert!(
        deleted["ok"] == true && captured["state"] == "accepted",
        "behind the shortage session.delete answered {deleted} and another session's memory.capture answered \
         {captured}, while `status` read {} and {}; inside the shortage session.delete had answered {inside}; the \
         daemon's log:\n{}",
        status["state"],
        status["reason"],
        build.log()
    );
    // Inside it the delete answered the word of a Kernel that is short for the moment, and the log says so.
    assert_eq!(inside["error"], "host.kernel_unavailable", "{inside}");
    let logged = within(Duration::from_secs(10), || {
        (build.log().lines())
            .filter_map(text_of)
            .any(|text| text == "daemon: use-outcome lifecycle write: delete_kernel_unavailable")
    });
    assert!(logged, "{}", build.log());

    // The refused delete of the session that holds a capture left it whole: both of its captures wait. The retry
    // takes them.
    assert_eq!(kept["error"], "host.kernel_unavailable", "{kept}");
    let asked = json!({"method": "memory.capture.status", "session_id": "s-h78-2"});
    let waiting = call(&client, capturing, asked.clone()).await;
    assert_eq!(waiting["pending"], 2, "{waiting}");
    let deleted = call(&client, capturing, delete("s-h78-2")).await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    let waiting = call(&client, capturing, asked).await;
    assert_eq!(waiting["pending"], 0, "{waiting}");
}

/// Opens a session's route under a project whose configuration file does not parse at `line`, which the daemon
/// reports at the route's open as a warning line of its log that names the line and no directory.
async fn route_with_a_warning(
    client: &host_runtime::Client,
    build: &Build,
    session: &str,
    line: usize,
) {
    let tier = build.scratch.path().join(session).join("project/.eidnara");
    std::fs::create_dir_all(&tier).expect("the project's tier");
    let text = format!("{}{{ not JSONC", "\n".repeat(line - 1));
    std::fs::write(tier.join("eidnara.jsonc"), text).expect("the project's file");
    route(client, build, session).await;
}

/// Whether the daemon's log holds, within 10 s, a configuration warning of a file whose fault stands at `line`.
fn warned(build: &Build, line: usize) -> bool {
    let fault = format!("at line {line} column");
    within(Duration::from_secs(10), || {
        (build.log().lines())
            .filter_map(text_of)
            .any(|text| text.starts_with("daemon: config warning: ") && text.contains(&fault))
    })
}

/// Starts a daemon and opens two routes that each owe a configuration warning, the first inside a moment with no
/// new thread where `short` says so; returns whether the second route's warning, owed behind that moment, reached
/// the log.
async fn second_warning_is_logged(short: bool) -> bool {
    let build = Build::new();
    let started = build.start();
    assert_eq!(started["state"], "running", "{started}");
    let client = host_runtime::Client::connect(build.publication()).await;
    let client = client.expect("the daemon authenticates");
    let pid = build.daemon_pid();
    let shortage = short.then(|| Shortage::of(pid));
    if short && privileged(pid) {
        eprintln!("the daemon is privileged, so the limit can leave it its threads");
    }
    route_with_a_warning(&client, &build, "s-h78-a", 2).await;
    if !short {
        assert!(warned(&build, 2), "the first warning: {}", build.log());
    }
    drop(shortage);
    route_with_a_warning(&client, &build, "s-h78-b", 3).await;
    warned(&build, 3)
}

/// The control of the test below: with no shortage each route's warning reaches the log.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_configuration_warning_behind_another_is_logged() {
    assert!(second_warning_is_logged(false).await);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_configuration_warning_behind_one_owed_in_a_moment_with_no_new_thread_is_logged() {
    assert!(
        second_warning_is_logged(true).await,
        "the warning of a route opened behind the shortage did not reach the daemon's log within 10 s"
    );
}
