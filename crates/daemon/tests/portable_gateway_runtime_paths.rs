//! An outside seat's guard (h90, explore, system): one rule over a record of the daemon's system calls, in the
//! place of one hold test for each site.
//!
//! The daemon is one process on four runtime threads for every workspace of a user. A system call that names a
//! path does not return while the file system under that path does not answer, and a call made on a runtime
//! thread keeps that thread for as long. The hold tests of `portable_gateway_hung_project.rs` each stop one such
//! call with `strace` and watch another workspace starve; each knows its call and its path in advance. This file
//! asks the question ahead of them: which path-taking calls does the daemon make on a runtime thread at all?
//!
//! The test starts this crate's own `eidnara-host` under a data root of its own, attaches `strace -f -k` to the
//! daemon, and has one gateway bind a workspace mapped to a project directory, find, read and end, and a second
//! gateway do the same on an unmapped workspace. `strace` writes every call that names a path with the stack of
//! the thread that made it. The rule: no call whose stack stands in a worker of the multi-threaded runtime, and
//! in no `block_in_place`, names a path in a tree a user chooses: the project's directory, a directory above it,
//! the config home, or the identity root of an unmapped workspace under `/proc/eidnara-workspace`. A failure
//! names each site by the innermost frame of the daemon's own crates, the step of the session and the tree.
//!
//! At `96997af05` the test fails on a route's open alone, with three sites under `Handler::bind`: the load of
//! the effective config (`daemon::config::SourceIdentity::lstat`, `daemon::config::read_bounded_file`) and the
//! resolution of the root (`memory_store::canonical_root`), for both workspaces. Find, Read and a route's end
//! name no such path there. At `4b59fdb5c`, ahead of the change that reads a bound route's root from its binding
//! (#1509), the same test names two sites more: `memory_store::canonical_root` under `Handler::handle`, three
//! times for a Find and twice for a Read, and under `Handler::route_gone` at a gateway's end, which are the calls
//! that file's first, third and fourth hold test each stop. With the open's load and resolution run inside
//! `block_in_place`, planted once for one run and removed, the test passes; it passes for good once a route's
//! open runs them off the runtime's threads.
//!
//! What the rule does not hold: a call on a blocking-pool thread or on a thread of its own, which parks that
//! thread and no runtime thread; a lock held across a call; a call on an open descriptor (`read`, `fstat`,
//! `getdents64`), which `strace`'s class of path-taking calls leaves out; and every request the two gateways do
//! not send, a plugin's pass, note or capture among them.
//!
//! The test is ignored, as that file's tests are: it needs `strace` with stack traces (`strace -k`, built with
//! libdw or libunwind) on the `PATH` and leave to attach to a process of the same user that is no child of the
//! tracer (`kernel.yama.ptrace_scope` 0, or the capability). It runs by
//! `cargo test --locked -p daemon --test portable_gateway_runtime_paths -- --ignored` and takes about ten
//! seconds; `strace` reads the binary's symbols again for each stack, about 0.4 s a call. A data root longer than
//! 84 bytes fails it at its start.
//!
//! Like the lifecycle tests that start the binary, this file compiles for Linux on x86-64 with glibc alone.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The workspace mapped to the scene's project directory.
const MAPPED: &str = "ws-h90-mapped";

/// The unmapped workspace, whose root the daemon derives under [`IDENTITY_ROOT`].
const UNMAPPED: &str = "ws-h90-unmapped";

/// Where the identity of an unmapped workspace stands as a path.
const IDENTITY_ROOT: &str = "/proc/eidnara-workspace";

/// The word every seeded memory holds.
const WORD: &str = "harborzq";

/// The longest a data root may be for the setup socket under it to have an address.
const DATA_ROOT_BYTES: usize = 84;

/// The longest the test waits for an answer. Under the tracer a route's open takes seconds: `strace` reads the
/// binary's symbols again for each stack it writes.
const WAIT: Duration = Duration::from_secs(120);

/// A data root with its daemon, a development payload, a project directory and a config home, all in one
/// scratch directory and each outside the others.
struct Scene {
    scratch: tempfile::TempDir,
}

impl Scene {
    /// A started daemon whose store holds one memory of each workspace.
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
        std::fs::create_dir_all(scratch.path().join("home/.config")).expect("the config home");
        let scene = Self { scratch };
        let root = scene.real("data");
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
        scene.seed(UNMAPPED, false, "unmapped-1");
        scene
    }

    /// The real path of the scene's directory `name`.
    fn real(&self, name: &str) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join(name))
            .expect("a directory of the scene resolves")
    }

    /// A command of the binary under the scene's data root and config home.
    fn command(&self, args: &[&str]) -> Command {
        let home = self.real("home");
        let mut command = Command::new(BIN);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", self.real("data"))
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("HOME", home)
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
        let path = self.real("data").join("eidnara/run/host-lifecycle.json");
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
            statement["directory"] = json!(self.real("project"));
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
        }
    }

    /// Writes one request line and returns its answer.
    fn ask(&mut self, line: &Value) -> Value {
        let input = self.input.as_mut().expect("a gateway whose input is open");
        writeln!(input, "{line}")
            .and_then(|()| input.flush())
            .expect("the gateway takes the line");
        let answer = (self.answers.recv_timeout(WAIT))
            .unwrap_or_else(|_| panic!("no answer within {WAIT:?} to {line}"));
        serde_json::from_str(&answer).expect("an answer line is JSON")
    }

    /// Ends the gateway as a host does, by the end of its input, and waits for its exit.
    fn end(mut self) {
        self.input = None;
        let deadline = Instant::now() + WAIT;
        while Instant::now() < deadline && matches!(self.child.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(10));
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

/// The instants at which the steps of the two sessions began, as seconds since the epoch, the clock `strace -ttt`
/// stamps a call with.
struct Steps(Vec<(f64, String)>);

impl Steps {
    fn begin(&mut self, step: String) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("a clock behind 1970");
        self.0.push((now.as_secs_f64(), step));
    }

    /// The step that had begun last at `at`.
    fn at(&self, at: f64) -> &str {
        let begun = self.0.iter().rev().find(|(began, _)| *began <= at);
        begun.map_or("ahead of the first step", |(_, step)| step)
    }
}

/// One gateway's session on `workspace`: Bind, a Find of [`WORD`], a Read of its first result, and the end.
fn session(scene: &Scene, steps: &mut Steps, workspace: &str, directory: Option<&Path>) {
    let mut gateway = Gateway::start(scene);
    steps.begin(format!("Bind ({workspace})"));
    let deadline = Instant::now() + WAIT;
    let handle = loop {
        let mut bind = json!({"bind": {"request_id": "bind", "versions": [1], "workspace": workspace,
            "principal": "p-1", "host_session": format!("s-{workspace}"), "sources": ["memory"],
            "operations": ["find", "read"]}});
        if let Some(directory) = directory {
            bind["bind"]["directory"] = json!(directory);
            bind["bind"]["existing_project"] = json!(true);
        }
        let answer = gateway.ask(&bind);
        if let Some(handle) = answer["handle"].as_str() {
            break handle.to_owned();
        }
        // A daemon that has not yet taken back the connection of a gateway that just ended answers `daemon_busy`.
        assert!(
            answer["refusal"] == "daemon_busy" && Instant::now() < deadline,
            "the Bind of {workspace} answered {answer}"
        );
        std::thread::sleep(Duration::from_millis(100));
    };
    steps.begin(format!("Find ({workspace})"));
    let found = gateway.ask(
        &json!({"find": {"request_id": "find", "handle": handle, "query": WORD,
        "sources": ["memory"], "limit": 8, "deadline_ms": 5000}}),
    );
    // Under the tracer a Find may meet its deadline; the calls it made stand in the record all the same.
    if let Some(result) = found["results"].get(0) {
        steps.begin(format!("Read ({workspace})"));
        gateway.ask(
            &json!({"read": {"request_id": "read", "handle": handle, "source": "memory",
            "key": result["key"], "revision": result["revision"], "deadline_ms": 5000}}),
        );
    }
    steps.begin(format!("the gateway's end ({workspace})"));
    gateway.end();
    // The daemon learns of the ended route and runs its route-gone callback behind the gateway's exit.
    std::thread::sleep(Duration::from_secs(2));
}

/// `strace` attached to every thread of the daemon, writing each path-taking call and its stack to a file.
struct Record {
    strace: Child,
    file: PathBuf,
}

impl Record {
    fn attach(pid: u32, file: PathBuf) -> Self {
        let mut strace = Command::new("strace")
            .args([
                "-f",
                "-k",
                "-y",
                "-ttt",
                "-s",
                "4096",
                "-e",
                "trace=%file",
                "-o",
            ])
            .arg(&file)
            .args(["-p", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|error| panic!("this guard needs strace on the PATH: {error}"));
        let said = BufReader::new(strace.stderr.take().expect("strace's standard error"));
        let (lines, heard) = mpsc::channel();
        // The thread reads to the stream's end, so strace never waits on a reader of its notes.
        std::thread::spawn(move || {
            for line in said.lines().map_while(Result::ok) {
                let _ = lines.send(line);
            }
        });
        let record = Self { strace, file };
        let mut notes = Vec::new();
        loop {
            match heard.recv_timeout(Duration::from_secs(10)) {
                // strace says so once it holds every thread of the process.
                Ok(line) if line.contains("attached") => return record,
                Ok(line) => notes.push(line),
                Err(_) => panic!(
                    "strace did not attach to the daemon {pid}; this guard needs strace -k and leave to trace a \
                     process of the same user that is no child of the tracer (kernel.yama.ptrace_scope 0): \
                     {notes:?}"
                ),
            }
        }
    }

    /// Detaches `strace` and returns what it wrote.
    fn text(mut self) -> String {
        let _ = Command::new("kill")
            .arg(self.strace.id().to_string())
            .status();
        let deadline = Instant::now() + Duration::from_secs(30);
        while Instant::now() < deadline && matches!(self.strace.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = self.strace.kill();
        let _ = self.strace.wait();
        std::fs::read_to_string(&self.file).expect("the record strace wrote")
    }
}

/// One call of a record: when it began, its name, its arguments with its result, and the symbols of its stack,
/// innermost first.
#[derive(Debug, Default, PartialEq)]
struct Call {
    at: f64,
    name: String,
    text: String,
    frames: Vec<String>,
}

/// The calls of a record of `strace -f -k -y -ttt`, each with the stack `strace` wrote behind it. A call that
/// another thread's line splits in two is joined by its thread, and its stack is the one behind its second half.
/// A line that is no call, as a signal's or an exit's, is passed over.
fn calls(record: &str) -> Vec<Call> {
    let mut calls: Vec<Call> = Vec::new();
    let mut begun: BTreeMap<&str, Call> = BTreeMap::new();
    let mut stack_of = None;
    for line in record.lines() {
        if let Some(frame) = line.strip_prefix(" > ") {
            if let Some(call) = stack_of.and_then(|at: usize| calls.get_mut(at)) {
                call.frames.push(symbol(frame).to_owned());
            }
            continue;
        }
        stack_of = None;
        let Some((thread, rest)) = line.split_once(' ') else {
            continue;
        };
        let Some((at, rest)) = rest.trim_start().split_once(' ') else {
            continue;
        };
        let Ok(at) = at.parse::<f64>() else {
            continue;
        };
        if let Some(resumed) = rest.strip_prefix("<... ") {
            let (Some(mut call), Some((_, tail))) =
                (begun.remove(thread), resumed.split_once(" resumed>"))
            else {
                continue;
            };
            call.text.push_str(tail);
            stack_of = Some(calls.len());
            calls.push(call);
            continue;
        }
        let Some((name, text)) = rest.split_once('(') else {
            continue;
        };
        if name.is_empty()
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            continue;
        }
        let (name, frames) = (name.to_owned(), Vec::new());
        if let Some(text) = text.strip_suffix("<unfinished ...>") {
            let text = text.to_owned();
            begun.insert(
                thread,
                Call {
                    at,
                    name,
                    text,
                    frames,
                },
            );
        } else {
            let text = text.to_owned();
            stack_of = Some(calls.len());
            calls.push(Call {
                at,
                name,
                text,
                frames,
            });
        }
    }
    calls
}

/// The symbol of one frame as `strace -k` writes it, `module(symbol+0xoffset) [0xaddress]`: the text between the
/// module's parenthesis and the offset, or the whole frame where it has another form.
fn symbol(frame: &str) -> &str {
    let named = frame
        .split_once('(')
        .and_then(|(_, rest)| rest.rsplit_once("+0x"));
    named.map_or(frame, |(symbol, _)| symbol)
}

/// The paths a call names: each quoted argument, joined to the directory its descriptor's annotation gives where
/// the argument is relative, and the path of each annotated descriptor.
fn paths(text: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('"') {
        let (ahead, quoted) = rest.split_at(open);
        let Some(close) = quoted[1..].find('"') else {
            break;
        };
        let argument = &quoted[1..=close];
        let base = (ahead.strip_suffix(">, "))
            .and_then(|ahead| ahead.rsplit_once('<'))
            .map(|(_, base)| base);
        match base {
            Some(base) if !argument.starts_with('/') => paths.push(format!("{base}/{argument}")),
            _ => paths.push(argument.to_owned()),
        }
        rest = &quoted[close + 2..];
    }
    for annotated in text.split('<').skip(1) {
        if let Some((path, _)) = annotated
            .split_once('>')
            .filter(|(path, _)| path.starts_with('/'))
        {
            paths.push(path.to_owned());
        }
    }
    paths
}

/// Whether the stack is a runtime thread's: it runs a task of a worker of the multi-threaded runtime, outside
/// `block_in_place`, which hands the worker's other tasks to another thread.
fn on_runtime_thread(frames: &[String]) -> bool {
    let has = |text: &str| frames.iter().any(|frame| frame.contains(text));
    has("multi_thread::worker::Context>::run_task") && !has("block_in_place")
}

/// The crates of the daemon whose frames name a site.
const OURS: [&str; 8] = [
    "daemon::",
    "memory_store::",
    "host_runtime::",
    "kernel::",
    "storage::",
    "lease::",
    "context_core::",
    "retrieval::",
];

/// The innermost frame of the daemon's own crates, without its generic arguments' tail, and the outermost frame of
/// the daemon crate, which names the handler's entry the call was made under.
fn site(frames: &[String]) -> (String, String) {
    let ours = |frame: &&String| {
        let symbol = frame.trim_start_matches('<');
        OURS.iter().any(|name| symbol.starts_with(name))
    };
    let short = |frame: &String| frame.split("::<").next().unwrap_or(frame).to_owned();
    let innermost = frames.iter().find(ours).map_or_else(String::new, short);
    let daemon = |frame: &&String| frame.trim_start_matches('<').starts_with("daemon::");
    let entry = frames
        .iter()
        .rev()
        .find(daemon)
        .map_or_else(String::new, short);
    (innermost, entry)
}

/// The reader on a record written by hand in `strace`'s form: a worker's call that another thread's call splits,
/// a blocking-pool thread's call on a relative path, and a signal's line. The expected values are read off the
/// text below, not from a run.
#[test]
fn a_record_is_read_by_its_calls_their_paths_and_their_threads() {
    let record = "\
7  10.5 statx(AT_FDCWD</>, \"/p/.eidnara/eidnara.jsonc\", AT_SYMLINK_NOFOLLOW,  <unfinished ...>
9  10.6 openat(12</d/run>, \"host.json\", O_RDONLY) = 14</d/run/host.json>
 > /usr/lib64/libc.so.6(openat+0x3c) [0x1]
 > /b/eidnara-host(daemon::write_record+0x10) [0x2]
 > /b/eidnara-host(<tokio::runtime::blocking::pool::Inner>::run+0x20) [0x3]
7  10.7 <... statx resumed>0x7f00) = -1 ENOENT (No such file or directory)
 > /usr/lib64/libc.so.6(statx+0xe) [0x4]
 > /b/eidnara-host(<daemon::config::SourceIdentity>::lstat::<&std::path::PathBuf>+0x99) [0x5]
 > /b/eidnara-host(<daemon::Handler as host_runtime::composite::CompositeComponent>::bind::{closure#0}+0x26c) [0x6]
 > /b/eidnara-host(<tokio::runtime::scheduler::multi_thread::worker::Context>::run_task+0x5b2) [0x7]
7  10.8 --- SIGTERM {si_signo=SIGTERM} ---
8  10.9 readlink(\"/p\", 0x7f01, 1023) = -1 EINVAL (Invalid argument)
 > /b/eidnara-host(memory_store::canonical_root::<&std::path::Path>+0x7c) [0x8]
 > /b/eidnara-host(tokio::runtime::scheduler::multi_thread::worker::block_in_place::<u8>+0x1) [0x9]
 > /b/eidnara-host(<tokio::runtime::scheduler::multi_thread::worker::Context>::run_task+0x5b2) [0xa]
";
    let calls = calls(record);
    let names: Vec<&str> = calls.iter().map(|call| call.name.as_str()).collect();
    assert_eq!(names, ["openat", "statx", "readlink"]);
    assert_eq!(
        paths(&calls[0].text),
        ["/d/run/host.json", "/d/run", "/d/run/host.json"]
    );
    assert_eq!(paths(&calls[1].text), ["/p/.eidnara/eidnara.jsonc", "/"]);
    assert_eq!(calls[1].at, 10.5);
    let threads: Vec<bool> = (calls.iter())
        .map(|call| on_runtime_thread(&call.frames))
        .collect();
    assert_eq!(threads, [false, true, false]);
    let (innermost, entry) = site(&calls[1].frames);
    assert_eq!(innermost, "<daemon::config::SourceIdentity>::lstat");
    assert_eq!(
        entry,
        "<daemon::Handler as host_runtime::composite::CompositeComponent>::bind::{closure#0}"
    );
    assert_eq!(site(&calls[0].frames).0, "daemon::write_record");
    assert_eq!(site(&calls[2].frames).0, "memory_store::canonical_root");
}

/// The tree of the scene that `path` lies in, where a user chooses that tree: the project, the config home, or the
/// identity root of an unmapped workspace.
fn chosen_tree(path: &str, project: &Path, home: &Path) -> Option<&'static str> {
    let path = Path::new(path);
    if path.starts_with(project) {
        Some("the project")
    } else if path.starts_with(home) {
        Some("the config home")
    } else if path.starts_with(IDENTITY_ROOT) {
        Some("an unmapped workspace's identity root")
    } else {
        None
    }
}

/// While one gateway binds a mapped workspace, finds, reads and ends, and a second does the same on an unmapped
/// workspace, no runtime thread of the daemon makes a call that names a path in the project, in the config home or
/// under an unmapped workspace's identity root.
///
/// A daemon that loads a route's config or resolves its root on a runtime thread at the route's open fails here
/// under `Bind`; one that resolves a bound route's root again for each kernel request fails under `Find` and
/// `Read`, and one whose route-gone callback resolves a root under the gateway's end.
#[test]
#[ignore = "needs strace -k and leave to attach to the daemon; the head comment gives the command"]
fn no_runtime_thread_names_a_path_in_a_tree_a_user_chooses() {
    let scene = Scene::started();
    let pid = scene.daemon_pid().expect("the daemon's process id");
    let (project, home) = (scene.real("project"), scene.real("home"));
    let record = Record::attach(pid, scene.scratch.path().join("calls.strace"));
    let mut steps = Steps(Vec::new());
    session(&scene, &mut steps, MAPPED, Some(&project));
    session(&scene, &mut steps, UNMAPPED, None);
    let calls = calls(&record.text());

    // What the rule is read from: the record holds the open's calls on the project with their stacks.
    let stacked = |call: &&Call| {
        call.frames
            .iter()
            .any(|frame| frame.contains("tokio::runtime"))
    };
    let chosen = |call: &Call| {
        (paths(&call.text).iter()).find_map(|path| chosen_tree(path, &project, &home))
    };
    let on_project =
        (calls.iter().filter(stacked)).filter(|call| chosen(call) == Some("the project"));
    assert!(
        on_project.count() > 0,
        "the record of {} calls holds none on the project with a stack through the runtime: the guard read \
         nothing. It needs strace with stack traces (-k).",
        calls.len()
    );

    // A site is the innermost frame of the daemon's crates under one entry of the handler; each holds its calls by
    // the step of the session, the call's name and the tree it named.
    type Site = (String, String);
    type Made<'a> = (String, &'a str, &'static str);
    let mut sites: BTreeMap<Site, BTreeMap<Made<'_>, usize>> = BTreeMap::new();
    for call in calls.iter().filter(|call| on_runtime_thread(&call.frames)) {
        let Some(tree) = chosen(call) else {
            continue;
        };
        let made = (steps.at(call.at).to_owned(), call.name.as_str(), tree);
        *(sites.entry(site(&call.frames)).or_default())
            .entry(made)
            .or_default() += 1;
    }
    let found: Vec<String> = (sites.iter())
        .map(|((innermost, entry), made)| {
            let made: Vec<String> = (made.iter())
                .map(|((step, call, tree), count)| format!("{step}: {count} {call} of {tree}"))
                .collect();
            format!("{innermost}, under {entry}: {}", made.join("; "))
        })
        .collect();
    assert!(
        found.is_empty(),
        "{} sites of the daemon name a path in a tree a user chooses on a runtime thread: {found:#?}",
        found.len()
    );
}
