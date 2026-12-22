//! An outside seat's probe (h63, attack, faults): the file system under one bound project stops answering, and
//! what the daemon that every workspace shares then does for the other workspaces.
//!
//! Every party is a child process of this crate's own `eidnara-host` under a data root of the test's own: the
//! daemon that `start` starts, a gateway bound to a workspace mapped to a project directory, and gateways bound to
//! unmapped workspaces that have nothing to do with that directory. The fault is a delay: `strace` attaches to
//! the daemon and holds the calling thread stopped at the entry of each call that names one path under the
//! project, as a mount whose server went away holds it inside the call. Each test runs its steps twice on one
//! daemon, first with the same `strace` attached and no delay, the control, and then with the delay.
//!
//! The first test delays the `readlink` of the project's root. The daemon resolves a route's `project_root` again
//! for every `kernel.read` and `kernel.chain` on one of its four runtime threads, so four Finds on the mapped
//! workspace, each answered `unavailable` at its deadline as the contract has it, park all four. The test fails
//! on the Find of the unmapped workspace that then answers `unavailable`, and on the Bind of a third workspace
//! that is refused.
//!
//! The second test delays the `statx` of the project's config file, which the daemon reads at a route's open on
//! a runtime thread, under the config mutex, inside the host runtime's bind callback. The test fails on the Bind
//! of an unrelated workspace that waits behind that mutex, and on the daemon that ends itself for every workspace
//! when the callback passes its bound of 30 s.
//!
//! The third test delays the `readlink` of the project's root again, and sends nothing on the mapped workspace:
//! its gateway stays bound and idle. The gateway of a third workspace ends, as a host ends one it no longer needs.
//! The daemon's route-gone callback asks, under the mutex of its bindings, whether any bound route still names the
//! closed route's project, and resolves the root of every bound route for that. The test fails on the Find of the
//! other, unmapped workspace, whose request waits for that mutex, and on a Bind sent behind the close.
//!
//! The fourth test delays the same `readlink` and ends the mapped workspace's own gateway, as the contract's
//! client rules tell a host that cannot wait for it. The route-gone callback resolves the closed route's root
//! first, ahead of that mutex, so the other workspace is served until the callback passes its bound of 30 s. The
//! test fails on the daemon that then ends itself for every workspace.
//!
//! Each test is ignored, since the CI sets up neither `strace` nor the leave to attach. They run by
//! `cargo test --locked -p daemon --test portable_gateway_hung_project -- --ignored`. The first, the third and
//! the fourth test pass from the change on that has a route's requests and its close read the root that its open
//! resolved (issue #1509). The second passes from the change on that takes the read of a project's config off a
//! route's open. The paragraphs above describe the daemon ahead of the change that makes each test pass.
//!
//! The tests need `strace` on the `PATH` and leave to attach to a process of the same user that is no child of
//! the tracer (`kernel.yama.ptrace_scope` 0, or the capability); where either is missing they fail and say so.
//! The second and the fourth test take about 70 s each, since each of their two runs watches past the 30 s
//! bound. Found by the outside seat `outside-attack-faults` (h63) of the portable memory interface campaign; its
//! commands and figures stand in its findings `OUTSIDE-attack-hung-project-freezes-daemon`,
//! `OUTSIDE-attack-hung-route-open-ends-daemon`, `OUTSIDE-attack-route-close-holds-bindings` and
//! `OUTSIDE-attack-ending-the-held-gateway-ends-daemon`.
//!
//! Like the lifecycle tests that start the binary, this file compiles for Linux on x86-64 with glibc alone.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The workspace mapped to the project whose file system stops answering.
const MAPPED: &str = "ws-h63-mapped";

/// The unmapped workspace that shares nothing with that project but the daemon.
const OTHER: &str = "ws-h63-other";

/// A third, unmapped workspace, bound while the fault holds.
const THIRD: &str = "ws-h63-third";

/// The word every seeded memory holds.
const WORD: &str = "harborzq";

/// The longest a data root may be for the setup socket under it to have an address.
const DATA_ROOT_BYTES: usize = 84;

/// The longest the tests wait for an answer that no assertion times: a seed, a Bind of the setup, a lifecycle
/// command.
const WAIT: Duration = Duration::from_secs(60);

/// What a gateway may take past a request's deadline to write its answer.
const GRACE: Duration = Duration::from_millis(1500);

/// The time a Bind of an unmapped workspace is given. Beside the fault it took 8 ms on the host that found this.
const BIND_BOUND: Duration = Duration::from_secs(5);

/// A data root with its daemon, a development payload, and a project directory outside the data root.
struct Scene {
    scratch: tempfile::TempDir,
}

impl Scene {
    /// A started daemon whose store holds one memory of the mapped workspace and two of the other.
    fn started() -> Self {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        std::fs::create_dir_all(scratch.path().join("project/.git")).expect("the project");
        let scene = Self { scratch };
        let root = scene.data_root();
        assert!(
            root.as_os_str().len() <= DATA_ROOT_BYTES,
            "the data root {} is longer than {DATA_ROOT_BYTES} bytes; set TMPDIR to a shorter directory",
            root.display()
        );
        let payload = scene.scratch.path().join("payload");
        let started =
            scene.lifecycle(&["start", "--payload-dir", payload.to_str().expect("UTF-8")]);
        assert_eq!(started["state"], "running", "start answered {started}");
        std::fs::write(root.join("eidnara/portable-seeding.marker"), b"")
            .expect("the seeding marker");
        scene.seed(MAPPED, true, "mapped-1");
        scene.seed(OTHER, false, "other-1");
        scene.seed(OTHER, false, "other-2");
        scene
    }

    fn data_root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }

    /// The project's root as Bind resolves it: the real path of the directory that holds `.git`.
    fn project(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("project")).expect("the project resolves")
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

    /// Runs a lifecycle command and returns its record, or `null` where it printed none.
    fn lifecycle(&self, args: &[&str]) -> Value {
        let output = (self.command(args).stdin(Stdio::null()).output()).expect("the command runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    fn daemon_pid(&self) -> Option<u32> {
        let path = self.data_root().join("eidnara/run/host-lifecycle.json");
        let record: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        u32::try_from(record["pid"].as_u64()?).ok()
    }

    /// One memory that holds [`WORD`], put through the seeding mode; `mapped` maps the workspace to the project.
    fn seed(&self, workspace: &str, mapped: bool, name: &str) {
        let memory = json!({"category": "DECISION", "summary": format!("{WORD} {name} stands"),
            "rationale": "because", "source_kind": "user", "lineage": name});
        let mut statement =
            json!({"workspace": workspace, "write": {"put": {"name": name, "memory": memory}}});
        if mapped {
            statement["directory"] = json!(self.project());
            statement["existing_project"] = json!(true);
        }
        let output = (self.command(&["gateway", "--seed", &statement.to_string()]))
            .stdin(Stdio::null())
            .output()
            .expect("the seeding mode runs");
        assert!(
            output.status.success(),
            "the seed {name} was not written: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
}

impl Drop for Scene {
    /// Leaves no daemon behind, also behind a failed assertion: `stop` where the daemon answers, and a kill of the
    /// process the lifecycle record named where it still runs this crate's binary.
    fn drop(&mut self) {
        let pid = self.daemon_pid();
        let _ = self.lifecycle(&["stop"]);
        if let Some(pid) = pid.filter(|pid| runs_the_binary(*pid)) {
            let _ = Command::new("kill")
                .args(["-KILL", &pid.to_string()])
                .status();
        }
    }
}

/// Whether `pid` is a process of this crate's binary, so that a signal reaches no process that took the id of one
/// that ended.
fn runs_the_binary(pid: u32) -> bool {
    let ours = std::fs::canonicalize(BIN).ok();
    ours.is_some() && std::fs::read_link(format!("/proc/{pid}/exe")).ok() == ours
}

/// An `eidnara-host gateway` process, its answers read by a thread so that every wait has a bound.
struct Gateway {
    child: Child,
    input: Option<ChildStdin>,
    answers: Receiver<String>,
    handle: String,
    sent: u32,
}

impl Gateway {
    fn start(scene: &Scene) -> Self {
        let mut child = (scene.command(&["gateway"]))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("a gateway starts");
        let output = BufReader::new(child.stdout.take().expect("the gateway's output"));
        let (lines, answers) = mpsc::channel();
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if lines.send(line).is_err() {
                    break;
                }
            }
        });
        let input = child.stdin.take();
        Self {
            child,
            input,
            answers,
            handle: String::new(),
            sent: 0,
        }
    }

    /// Writes one request line; `false` where the gateway no longer takes one.
    fn send(&mut self, line: &Value) -> bool {
        let Some(input) = self.input.as_mut() else {
            return false;
        };
        writeln!(input, "{line}")
            .and_then(|()| input.flush())
            .is_ok()
    }

    /// The next answer line, where one comes within `wait`.
    fn answer(&self, wait: Duration) -> Option<Value> {
        let line = self.answers.recv_timeout(wait).ok()?;
        serde_json::from_str(&line).ok()
    }

    /// Writes a Bind of `workspace`, mapped to the project at `directory` where one is given, and waits for no
    /// answer.
    fn send_bind(&mut self, workspace: &str, directory: Option<&Path>) {
        let mut bind = json!({"bind": {"request_id": "bind", "versions": [1], "workspace": workspace,
            "principal": "p-1", "host_session": format!("s-{workspace}"), "sources": ["memory"],
            "operations": ["find", "read"]}});
        if let Some(directory) = directory {
            bind["bind"]["directory"] = json!(directory);
            bind["bind"]["existing_project"] = json!(true);
        }
        assert!(self.send(&bind), "a gateway that just started takes a line");
    }

    /// Takes the answer to the Bind sent last: the binding's handle where it bound within `wait`, and else what
    /// came in its place.
    fn bound_within(&mut self, wait: Duration) -> Result<(), String> {
        let Some(answer) = self.answer(wait) else {
            return Err(format!("no answer within {wait:?}"));
        };
        match answer["handle"].as_str() {
            Some(handle) => {
                self.handle = handle.to_owned();
                Ok(())
            }
            None => Err(format!(
                "refused with {}",
                answer["refusal"].as_str().unwrap_or("no word")
            )),
        }
    }

    /// Ends the gateway as a host does, by the end of its input, and returns its exit code where it exits within
    /// ten seconds.
    fn end(mut self) -> Option<i32> {
        self.input = None;
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Ok(Some(status)) = self.child.try_wait() {
                return status.code();
            }
            if Instant::now() >= deadline {
                return None;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// A gateway bound to `workspace` before any fault. A daemon that has not yet taken back the connections of
    /// gateways that just ended answers `daemon_busy`, and the Bind is sent again.
    fn bound(scene: &Scene, workspace: &str, directory: Option<&Path>) -> Self {
        let mut gateway = Self::start(scene);
        let deadline = Instant::now() + WAIT;
        loop {
            gateway.send_bind(workspace, directory);
            match gateway.bound_within(WAIT) {
                Ok(()) => return gateway,
                Err(said) if said.contains("daemon_busy") && Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(said) => panic!("the setup's Bind of {workspace} was {said}"),
            }
        }
    }

    /// One Find of [`WORD`] with a deadline of `deadline_ms`: the outcome word of the memory source, or `no answer`
    /// where none came within ten seconds past the deadline, the count of its results, and the time it took.
    fn find(&mut self, deadline_ms: u64) -> (String, usize, Duration) {
        self.sent += 1;
        let line = json!({"find": {"request_id": format!("f-{}", self.sent), "handle": self.handle,
            "query": WORD, "sources": ["memory"], "limit": 8, "deadline_ms": deadline_ms}});
        let began = Instant::now();
        let answer = (self.send(&line))
            .then(|| self.answer(Duration::from_millis(deadline_ms) + Duration::from_secs(10)))
            .flatten();
        let took = began.elapsed();
        match answer {
            Some(answer) => {
                let outcome = answer["sources"][0]["outcome"]
                    .as_str()
                    .unwrap_or("no outcome");
                let results = answer["results"].as_array().map_or(0, Vec::len);
                (outcome.to_owned(), results, took)
            }
            None => ("no answer".to_owned(), 0, took),
        }
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.input = None;
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// `strace` attached to every thread of the daemon. Where it has a delay, it holds each call of one system call
/// that names one path stopped at the call's entry for that long; with none, it traces the same calls and holds
/// none. Dropping it detaches it, which lets a held call go on.
struct Held {
    strace: Child,
}

impl Held {
    fn attach(pid: u32, call: &str, path: &Path, delay: Option<Duration>) -> Self {
        let mut command = Command::new("strace");
        command
            .args(["-f", "-o", "/dev/null", "-p", &pid.to_string(), "-e"])
            .arg(format!("trace={call}"))
            .arg("-P")
            .arg(path);
        if let Some(delay) = delay {
            let held = format!("inject={call}:delay_enter={}", delay.as_micros());
            command.arg("-e").arg(held);
        }
        let mut strace = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|error| panic!("this probe needs strace on the PATH: {error}"));
        let said = BufReader::new(strace.stderr.take().expect("strace's standard error"));
        let (lines, heard) = mpsc::channel();
        // The thread reads to the stream's end, so strace never waits on a reader of its notes.
        std::thread::spawn(move || {
            for line in said.lines().map_while(Result::ok) {
                let _ = lines.send(line);
            }
        });
        let held = Self { strace };
        let mut notes = Vec::new();
        loop {
            match heard.recv_timeout(Duration::from_secs(10)) {
                // strace says so once it holds every thread of the process.
                Ok(line) if line.contains("attached") => return held,
                Ok(line) => notes.push(line),
                Err(_) => panic!(
                    "strace did not attach to the daemon {pid}; this probe needs leave to trace a process of \
                     the same user that is no child of the tracer (kernel.yama.ptrace_scope 0): {notes:?}"
                ),
            }
        }
    }
}

impl Drop for Held {
    /// Ends strace by its process id with the signal it detaches on, and kills it where it has not ended in 5 s.
    fn drop(&mut self) {
        let _ = Command::new("kill")
            .arg(self.strace.id().to_string())
            .status();
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && matches!(self.strace.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = self.strace.kill();
        let _ = self.strace.wait();
    }
}

/// What a run is called in a failure.
fn named(delay: Option<Duration>, held: &str) -> String {
    match delay {
        Some(delay) => format!("with each {held} held for {delay:?}"),
        None => format!("the control, with no {held} held"),
    }
}

/// A Find of an unmapped workspace is `complete` inside its deadline, and a third workspace binds, behind four
/// Finds on a mapped workspace whose project root's lookups do not return. Each of the four is answered within
/// its deadline of 500 ms and the grace, whatever its outcome: the contract answers `unavailable` for a source
/// that could not be searched, and tells the caller to send the request again.
///
/// A daemon that resolves the route's root on a runtime thread for each request parks one thread for each of the
/// four, which is all it has: the other workspace's Find then answers `unavailable` at its deadline, and the third
/// workspace's Bind is refused with `daemon_unreachable`, until the lookups return.
#[test]
#[ignore = "needs strace and leave to attach to the daemon; the head comment gives the command"]
fn another_workspace_is_served_while_the_lookups_of_one_projects_root_do_not_return() {
    let scene = Scene::started();
    let pid = scene.daemon_pid().expect("the daemon's process id");
    let project = scene.project();
    for delay in [None, Some(Duration::from_secs(60))] {
        let run = named(delay, "readlink of the mapped project's root");
        let mut mapped = Gateway::bound(&scene, MAPPED, Some(&project));
        let mut other = Gateway::bound(&scene, OTHER, None);
        let held = Held::attach(pid, "readlink", &project, delay);
        let mut broken = Vec::new();
        for number in 1..=4 {
            let (outcome, results, took) = mapped.find(500);
            if took > Duration::from_millis(500) + GRACE {
                broken.push(format!(
                    "Find {number} of the mapped workspace answered {outcome} after {took:?}, past its \
                     deadline of 500 ms and the grace"
                ));
            }
            if delay.is_none() && (outcome.as_str(), results) != ("complete", 1) {
                broken.push(format!(
                    "Find {number} of the mapped workspace answered {outcome} with {results} results"
                ));
            }
        }
        let (outcome, results, took) = other.find(2000);
        if (outcome.as_str(), results) != ("complete", 2) || took > Duration::from_millis(2000) {
            broken.push(format!(
                "the Find of the other, unmapped workspace answered {outcome} with {results} results after \
                 {took:?}; its two memories and a deadline of 2 s give `complete` with 2 results"
            ));
        }
        let mut third = Gateway::start(&scene);
        third.send_bind(THIRD, None);
        if let Err(said) = third.bound_within(BIND_BOUND) {
            broken.push(format!("the Bind of a third, unmapped workspace: {said}"));
        }
        drop(held);
        assert!(broken.is_empty(), "{run}: {broken:#?}");
    }
}

/// How long the second and the fourth test watch behind their event: past the 30 s that the host runtime gives a
/// bind callback and a route-gone callback.
const WATCH: Duration = Duration::from_secs(34);

/// Asks `other` for a Find every two seconds until [`WATCH`] has passed since `since`, then reads `status`: what
/// broke `behind` the event, a Find that is not `complete` with the workspace's 2 results, which ends the watch,
/// and a daemon that no longer reads `running` or whose process `pid` has ended.
fn watched(
    scene: &Scene,
    pid: u32,
    other: &mut Gateway,
    since: Instant,
    behind: &str,
) -> Vec<String> {
    let mut broken = Vec::new();
    while since.elapsed() < WATCH {
        let at = since.elapsed();
        let (outcome, results, took) = other.find(1000);
        if (outcome.as_str(), results) != ("complete", 2) {
            broken.push(format!(
                "{at:?} behind {behind}, a Find of the other workspace, bound before it, answered {outcome} \
                 with {results} results after {took:?}"
            ));
            break;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    let status = scene.lifecycle(&["status"]);
    if status["state"] != "running" || !runs_the_binary(pid) {
        broken.push(format!(
            "{:?} behind {behind}, status reads {}/{}, and the daemon's process {}",
            since.elapsed(),
            status["state"].as_str().unwrap_or("no state"),
            status["reason"].as_str().unwrap_or("no reason"),
            if runs_the_binary(pid) {
                "runs"
            } else {
                "has ended"
            }
        ));
    }
    broken
}

/// While the open of one workspace's route waits on the read of its project's config file, the Bind of an
/// unrelated, unmapped workspace is answered inside [`BIND_BOUND`], a gateway bound before answers each Find
/// `complete`, and the daemon still runs and reads `running` 34 s behind that open.
///
/// A daemon that reads the project's config on a runtime thread, under the config mutex, inside a bind callback
/// whose bound of 30 s is fatal to the host, fails each of the three: the unrelated Bind waits behind the mutex,
/// and at 30 s the daemon ends itself, so the bound gateway answers `unavailable` and `status` reads `stopping`.
#[test]
#[ignore = "needs strace and leave to attach to the daemon; the head comment gives the command"]
fn an_unrelated_bind_is_answered_and_the_daemon_serves_on_while_one_routes_open_waits_on_its_projects_config()
 {
    let scene = Scene::started();
    let pid = scene.daemon_pid().expect("the daemon's process id");
    let project = scene.project();
    let config = project.join(".eidnara/eidnara.jsonc");
    for delay in [None, Some(Duration::from_secs(45))] {
        let run = named(delay, "statx of the mapped project's config file");
        let mut other = Gateway::bound(&scene, OTHER, None);
        let held = Held::attach(pid, "statx", &config, delay);
        let mut broken = Vec::new();
        let mut mapped = Gateway::start(&scene);
        mapped.send_bind(MAPPED, Some(&project));
        let opened = Instant::now();
        std::thread::sleep(Duration::from_secs(1));
        let mut third = Gateway::start(&scene);
        third.send_bind(THIRD, None);
        if let Err(said) = third.bound_within(BIND_BOUND) {
            broken.push(format!(
                "the Bind of an unrelated, unmapped workspace, sent 1 s behind the mapped one: {said}"
            ));
        }
        if delay.is_none()
            && let Err(said) = mapped.bound_within(BIND_BOUND)
        {
            broken.push(format!("the Bind of the mapped workspace: {said}"));
        }
        let route = "the open of the mapped workspace's route";
        broken.extend(watched(&scene, pid, &mut other, opened, route));
        drop(held);
        assert!(broken.is_empty(), "{run}: {broken:#?}");
    }
}

/// The daemon serves another workspace, and reads `running`, 34 s behind the end of the gateway whose own mapped
/// project's root lookups do not return. The host ended that gateway at the end of its input, as the contract's
/// client rules tell a client that cannot wait for a gateway.
///
/// A daemon whose route-gone callback resolves the closed route's root stays in that lookup, and at 30 s the
/// callback's bound, which is fatal to the host, ends the daemon for every workspace.
#[test]
#[ignore = "needs strace and leave to attach to the daemon; the head comment gives the command"]
fn the_daemon_serves_on_behind_the_end_of_the_gateway_whose_project_does_not_answer() {
    let scene = Scene::started();
    let pid = scene.daemon_pid().expect("the daemon's process id");
    let project = scene.project();
    for delay in [None, Some(Duration::from_secs(45))] {
        let run = named(delay, "readlink of the mapped project's root");
        let mapped = Gateway::bound(&scene, MAPPED, Some(&project));
        let mut other = Gateway::bound(&scene, OTHER, None);
        // The closes of the gateways that the run before left are behind the daemon before a call is held.
        std::thread::sleep(Duration::from_millis(500));
        let held = Held::attach(pid, "readlink", &project, delay);
        let mut broken = Vec::new();
        let code = mapped.end();
        let ended = Instant::now();
        if code != Some(0) {
            broken.push(format!(
                "the mapped workspace's gateway ended with {code:?} at the end of its input"
            ));
        }
        let end = "the end of the mapped workspace's gateway";
        broken.extend(watched(&scene, pid, &mut other, ended, end));
        drop(held);
        assert!(broken.is_empty(), "{run}: {broken:#?}");
    }
}

/// A Find of an unmapped workspace is `complete`, and a Bind is answered inside [`BIND_BOUND`], behind the end of
/// another workspace's gateway, while a gateway that sends nothing stays bound to a mapped workspace whose project
/// root's lookups do not return. No request names that project in this test.
///
/// A daemon whose route-gone callback resolves the root of every bound route while it holds the mutex of its
/// bindings stays in the idle route's lookup with that mutex held: each request of each route then waits for the
/// mutex on a runtime thread, so the Find answers `unavailable` at its deadline and the Bind gets no answer, until
/// the lookup returns.
#[test]
#[ignore = "needs strace and leave to attach to the daemon; the head comment gives the command"]
fn another_workspace_is_served_behind_a_routes_close_while_an_idle_routes_project_does_not_answer()
{
    let scene = Scene::started();
    let pid = scene.daemon_pid().expect("the daemon's process id");
    let project = scene.project();
    for delay in [None, Some(Duration::from_secs(60))] {
        let run = named(delay, "readlink of the idle, mapped project's root");
        let _idle = Gateway::bound(&scene, MAPPED, Some(&project));
        let mut other = Gateway::bound(&scene, OTHER, None);
        let leaving = Gateway::bound(&scene, THIRD, None);
        // The closes of the gateways that the run before left are behind the daemon before a call is held.
        std::thread::sleep(Duration::from_millis(500));
        let held = Held::attach(pid, "readlink", &project, delay);
        let mut broken = Vec::new();
        let (outcome, results, took) = other.find(1000);
        if (outcome.as_str(), results) != ("complete", 2) {
            broken.push(format!(
                "before any gateway ended, the Find of the other workspace answered {outcome} with {results} \
                 results after {took:?}"
            ));
        }
        let code = leaving.end();
        if code != Some(0) {
            broken.push(format!(
                "the third workspace's gateway ended with {code:?} at the end of its input"
            ));
        }
        std::thread::sleep(Duration::from_millis(500));
        let (outcome, results, took) = other.find(1000);
        if (outcome.as_str(), results) != ("complete", 2) || took > Duration::from_millis(1000) {
            broken.push(format!(
                "behind the end of the third workspace's gateway, the Find of the other workspace answered \
                 {outcome} with {results} results after {took:?}; its two memories and a deadline of 1 s give \
                 `complete` with 2 results"
            ));
        }
        let mut again = Gateway::start(&scene);
        again.send_bind(THIRD, None);
        if let Err(said) = again.bound_within(BIND_BOUND) {
            broken.push(format!(
                "the Bind of the third workspace on a new gateway, behind that end: {said}"
            ));
        }
        drop(held);
        assert!(broken.is_empty(), "{run}: {broken:#?}");
    }
}
