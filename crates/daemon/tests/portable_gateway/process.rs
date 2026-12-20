//! The `gateway` subcommand of `eidnara-host` as a process over the fixture daemon, which the process reaches
//! through the data root variable alone: the answer lines and their request ids, the refusals that reach no daemon,
//! the roles, the two exits, two processes' handles, what standard error holds, the seeding mode, the usage text
//! and the crates that depend on the internal client.

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Output, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use base64::Engine as _;
use portable_contract::MAX_LINE_BYTES;
use serde_json::{Value, json};

use super::Daemon;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The longest a test waits for one answer or for an exit.
const WAIT: Duration = Duration::from_secs(60);

/// One `eidnara-host gateway` process under the fixture daemon's data root.
struct Process {
    child: Child,
    input: Option<ChildStdin>,
    answers: mpsc::Receiver<String>,
    stderr: tempfile::NamedTempFile,
}

impl Process {
    fn start(daemon: &Daemon, args: &[&str]) -> Self {
        let stderr = tempfile::NamedTempFile::new().expect("a file for standard error");
        let mut child = gateway_command(daemon.fixture.root(), args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(stderr.reopen().expect("standard error's file"))
            .spawn()
            .expect("eidnara-host gateway starts");
        let output = child.stdout.take().expect("standard output");
        let (sender, answers) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let input = child.stdin.take();
        Self {
            child,
            input,
            answers,
            stderr,
        }
    }

    fn send(&mut self, line: &[u8]) {
        let input = self.input.as_mut().expect("the input is open");
        input.write_all(line).expect("a request line is written");
        input.write_all(b"\n").expect("a line feed is written");
        input.flush().expect("the input is flushed");
    }

    fn answer(&self) -> Value {
        let line = self
            .answers
            .recv_timeout(WAIT)
            .expect("an answer line arrives");
        serde_json::from_str(&line).expect("an answer line is JSON")
    }

    fn exchange(&mut self, request: &Value) -> Value {
        self.send(request.to_string().as_bytes());
        self.answer()
    }

    /// Closes the input and waits for the exit: the status, the answer lines no call took, and standard error.
    fn finish(mut self) -> (i32, Vec<String>, String) {
        drop(self.input.take());
        let deadline = Instant::now() + WAIT;
        let status = loop {
            if let Some(status) = self.child.try_wait().expect("the process's status") {
                break status;
            }
            assert!(Instant::now() < deadline, "the process never exited");
            std::thread::sleep(Duration::from_millis(10));
        };
        let left: Vec<String> = self.answers.iter().collect();
        let stderr = std::fs::read_to_string(self.stderr.path()).expect("standard error reads");
        (status.code().expect("an exit code"), left, stderr)
    }
}

/// `eidnara-host gateway` with `args` under `data_root`, in an environment that holds nothing else.
fn gateway_command(data_root: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(BIN);
    command
        .arg("gateway")
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", data_root);
    command
}

/// Runs `eidnara-host gateway` with `args` to its end with `input` on standard input.
fn run(data_root: &Path, args: &[&str], input: &[u8]) -> Output {
    let mut child = gateway_command(data_root, args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("eidnara-host gateway starts");
    let mut stdin = child.stdin.take().expect("standard input");
    // The seeding mode reads no input, so the write can meet a closed pipe.
    let _ = stdin.write_all(input);
    drop(stdin);
    child
        .wait_with_output()
        .expect("eidnara-host gateway exits")
}

/// The marker file that lets the seeding mode act, in the fixture's managed directory.
fn place_marker(daemon: &Daemon) {
    let managed = daemon.fixture.root().join("eidnara");
    std::fs::write(managed.join("portable-seeding.marker"), b"").expect("the marker is written");
}

/// A put of `summary` under `name` in `workspace`, as the memory tool writes one.
fn put(workspace: &str, name: &str, summary: &str) -> String {
    json!({"workspace": workspace, "write": {"put": {"name": name, "memory": text(summary)}}})
        .to_string()
}

fn text(summary: &str) -> Value {
    json!({"category": "FACT", "summary": summary, "rationale": "", "source_kind": "assistant",
        "lineage": "eidnara_memory"})
}

/// Writes `statement` through the seeding mode and returns what it printed. The daemon counts a closed connection
/// for some milliseconds behind its close, so the run waits until only the test's own connection is held.
async fn seeded(daemon: &Daemon, statement: &str) -> Value {
    daemon.await_live_connections(1).await;
    let output = run(daemon.fixture.root(), &["--seed", statement], b"");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let printed = String::from_utf8(output.stdout).expect("UTF-8 output");
    let mut lines = printed.lines();
    let written = serde_json::from_str(lines.next().expect("one line")).expect("a JSON line");
    assert_eq!(lines.next(), None, "the mode prints one line");
    written
}

/// A gateway process on `daemon`, started once only the test's own connection is held.
async fn started(daemon: &Daemon, args: &[&str]) -> Process {
    daemon.await_live_connections(1).await;
    Process::start(daemon, args)
}

fn bind(request_id: &str, workspace: &str) -> Value {
    json!({"bind": {"request_id": request_id, "versions": [1], "workspace": workspace, "principal": "p-1",
        "host_session": "s-1", "sources": ["memory"], "operations": ["find", "read"]}})
}

fn find(request_id: &str, handle: &str, query: &str) -> Value {
    json!({"find": {"request_id": request_id, "handle": handle, "query": query, "sources": ["memory"],
        "limit": 8, "deadline_ms": 5000}})
}

fn read(request_id: &str, handle: &str, key: &str, revision: u64) -> Value {
    json!({"read": {"request_id": request_id, "handle": handle, "source": "memory", "key": key,
        "revision": revision, "deadline_ms": 5000}})
}

/// The handle of a bound answer to the request `request_id`.
fn handle_of(answer: &Value, request_id: &str) -> String {
    assert_eq!(answer["request_id"], request_id, "{answer}");
    answer["handle"]
        .as_str()
        .unwrap_or_else(|| panic!("Bind was refused: {answer}"))
        .to_owned()
}

/// A Find's answer with nothing found and `report` for the memory source.
fn nothing_found(request_id: &str, report: Value) -> Value {
    json!({"request_id": request_id, "results": [], "sources": [report]})
}

/// The criterion's session and I5: a Bind, a Find and a Read line each get one answer line with their request id,
/// standard output holds nothing else, and the process exits 0 at the end of its input. Neither the seeding run's
/// standard error nor the session's holds the handle, the query, the memory text, the key, the workspace id or the
/// daemon key, though the session's names each request id.
#[tokio::test]
async fn a_session_answers_each_line_once_with_its_id_and_logs_no_key_handle_or_text() {
    let daemon = Daemon::start().await;
    place_marker(&daemon);
    let (workspace, summary, query) = (
        "ws-quiet-harbor",
        "the lantern rests under the third stair",
        "lantern stair",
    );
    daemon.await_live_connections(1).await;
    let seeding = run(
        daemon.fixture.root(),
        &["--seed", &put(workspace, "lantern", summary)],
        b"",
    );
    assert_eq!(seeding.status.code(), Some(0), "{seeding:?}");
    let written: Value = serde_json::from_slice(&seeding.stdout).expect("the written memory");
    let key = written["object_id"]
        .as_str()
        .expect("an object id")
        .to_owned();
    assert_eq!(written, json!({"object_id": key, "revision": 1}));

    let mut process = started(&daemon, &[]).await;
    let handle = handle_of(&process.exchange(&bind("b-1", workspace)), "b-1");
    assert_eq!(
        process.exchange(&find("f-1", &handle, query)),
        json!({"request_id": "f-1", "results": [{"source": "memory", "key": key, "revision": 1,
            "label": "inferred"}],
            "sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}]})
    );
    let content = process.exchange(&read("r-1", &handle, &key, 1));
    assert_eq!(content["request_id"], "r-1");
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(content["content"]["summary"], summary);
    let (status, left, stderr) = process.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));

    for id in ["b-1", "f-1", "r-1"] {
        assert!(
            stderr.contains(&format!("\"request_id\":\"{id}\"")),
            "{stderr}"
        );
    }
    let connection = host_runtime::read_connection_file(daemon.fixture.connection_file())
        .expect("the connection file");
    let daemon_key = [
        connection
            .key
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>(),
        connection
            .key
            .iter()
            .map(|byte| format!("{byte:02X}"))
            .collect(),
        base64::engine::general_purpose::STANDARD.encode(&connection.key),
        serde_json::to_string(&connection.key).expect("the key as JSON"),
    ];
    let logs = [
        String::from_utf8_lossy(&seeding.stderr).into_owned(),
        stderr,
    ];
    for log in &logs {
        for secret in daemon_key.iter().map(String::as_str).chain([
            handle.as_str(),
            query,
            summary,
            "lantern",
            &key,
            workspace,
        ]) {
            assert!(
                !log.contains(secret),
                "standard error holds {secret}: {log}"
            );
        }
    }
}

/// PC3, C6 and K9: once the daemon is stopped under the process, a line that does not parse, a line over the bound
/// and a Find or a Read body that names a project, a user or a harness are still refused with
/// `malformed_request`, each with the request id its line yielded, and the process serves on, so none of them
/// reached the daemon. The next Read answers `unavailable`, and the process exits 1 without answering the line
/// behind it.
#[tokio::test]
async fn refusals_reach_no_daemon_and_a_lost_daemon_is_answered_unavailable_once() {
    let mut daemon = Daemon::start().await;
    let mut process = started(&daemon, &[]).await;
    let handle = handle_of(&process.exchange(&bind("b-1", "ws-lost")), "b-1");
    daemon.fixture.kill();

    let refused = json!({"refusal": "malformed_request"});
    process.send(b"{\"find\": not json");
    assert_eq!(process.answer(), refused);
    let mut over = br#"{"find":{"request_id":"f-over","query":""#.to_vec();
    over.resize(MAX_LINE_BYTES, b'q');
    process.send(&over);
    assert_eq!(process.answer(), refused);
    let mut named = [
        (
            "f-project",
            find("f-project", &handle, "term"),
            "find",
            "project",
        ),
        ("f-user", find("f-user", &handle, "term"), "find", "user"),
        (
            "r-harness",
            read("r-harness", &handle, "k", 1),
            "read",
            "harness",
        ),
    ];
    for (request_id, request, operation, member) in &mut named {
        request[*operation][*member] = json!("opencode");
        assert_eq!(
            process.exchange(request),
            json!({"request_id": request_id, "refusal": "malformed_request"})
        );
    }

    process.send(read("r-lost", &handle, "k", 1).to_string().as_bytes());
    process.send(find("f-after", &handle, "term").to_string().as_bytes());
    assert_eq!(
        process.answer(),
        json!({"request_id": "r-lost", "outcome": "unavailable"})
    );
    let (status, left, stderr) = process.finish();
    assert_eq!((status, left), (1, Vec::<String>::new()), "{stderr}");
    assert!(stderr.contains("daemon_lost"), "{stderr}");
}

/// PC4: a Find and a Read before Bind answer `denied`; a second Bind answers `already_bound`, and the first
/// binding serves on.
#[tokio::test]
async fn lines_before_bind_are_denied_and_a_second_bind_leaves_the_first_serving() {
    let daemon = Daemon::start().await;
    let mut process = started(&daemon, &[]).await;
    assert_eq!(
        process.exchange(&find("f-0", "no-binding-yet", "term")),
        nothing_found("f-0", json!({"source": "memory", "outcome": "denied"}))
    );
    assert_eq!(
        process.exchange(&read("r-0", "no-binding-yet", "k", 1)),
        json!({"request_id": "r-0", "outcome": "denied"})
    );
    let handle = handle_of(&process.exchange(&bind("b-1", "ws-first")), "b-1");
    assert_eq!(
        process.exchange(&bind("b-2", "ws-second")),
        json!({"request_id": "b-2", "refusal": "already_bound"})
    );
    assert_eq!(
        process.exchange(&find("f-1", &handle, "term")),
        nothing_found(
            "f-1",
            json!({"source": "memory", "outcome": "complete", "freshness": "current"})
        )
    );
    assert_eq!(
        process.exchange(&read("r-1", &handle, "k", 1)),
        json!({"request_id": "r-1", "outcome": "missing"})
    );
    assert_eq!(process.finish().0, 0);
}

/// ID1: two processes answer equal Bind requests with different handles, and each denies the other's handle.
#[tokio::test]
async fn a_handle_of_one_process_is_denied_by_another() {
    let daemon = Daemon::start().await;
    let mut first = started(&daemon, &[]).await;
    let first_handle = handle_of(&first.exchange(&bind("b-1", "ws-shared")), "b-1");
    let mut second = Process::start(&daemon, &[]);
    let second_handle = handle_of(&second.exchange(&bind("b-1", "ws-shared")), "b-1");
    assert_ne!(first_handle, second_handle);
    assert_eq!(
        second.exchange(&find("f-1", &first_handle, "term")),
        nothing_found("f-1", json!({"source": "memory", "outcome": "denied"}))
    );
    assert_eq!(
        first.exchange(&read("r-1", &second_handle, "k", 1)),
        json!({"request_id": "r-1", "outcome": "denied"})
    );
    assert_eq!(
        first.exchange(&find("f-2", &first_handle, "term")),
        nothing_found(
            "f-2",
            json!({"source": "memory", "outcome": "complete", "freshness": "current"})
        )
    );
    assert_eq!((first.finish().0, second.finish().0), (0, 0));
}

/// CF3 and K12: a statement without the seed flag is a usage error, status 2, and the flag without the marker file
/// refuses with status 1; neither writes, as the store's tip shows. With both, a put, a correct and a retire are
/// written under the scope a Bind of the workspace returns, by any principal, and the mode answers no line of its
/// standard input. The serving mode takes its scan bound from its arguments.
#[tokio::test]
async fn seeding_acts_only_with_its_flag_and_marker_and_writes_under_the_bound_scope() {
    let daemon = Daemon::start().await;
    let workspace = "ws-seeded";
    let statement = put(workspace, "first", "amber kettle notes");
    let tip = daemon.tip().await;
    let root = daemon.fixture.root();
    let unflagged = run(root, &[&statement], b"");
    assert_eq!(unflagged.status.code(), Some(2), "{unflagged:?}");
    assert!(unflagged.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&unflagged.stderr).contains("amber"));
    daemon.await_live_connections(1).await;
    let unmarked = run(root, &["--seed", &statement], b"");
    assert_eq!(unmarked.status.code(), Some(1), "{unmarked:?}");
    assert!(unmarked.stdout.is_empty());
    assert_eq!(daemon.tip().await, tip, "a refused statement wrote");

    place_marker(&daemon);
    let bind_line = format!("{}\n", bind("b-stdin", workspace));
    daemon.await_live_connections(1).await;
    let first = run(root, &["--seed", &statement], bind_line.as_bytes());
    assert_eq!(first.status.code(), Some(0), "{first:?}");
    let first: Value = serde_json::from_slice(&first.stdout).expect("one JSON line, no answer");
    assert_eq!(first["revision"], 1);
    assert!(daemon.tip().await > tip, "the statement wrote");
    let second = seeded(&daemon, &put(workspace, "second", "amber lamp notes")).await;
    seeded(&daemon, &put(workspace, "third", "amber door notes")).await;
    let correct = json!({"workspace": workspace,
        "write": {"correct": {"predecessor": first, "memory": text("amber kettle notes, mended")}}});
    let corrected = seeded(&daemon, &correct.to_string()).await;
    assert_eq!(corrected["revision"], 2);
    let retire = json!({"workspace": workspace, "write": {"retire": {"memory": second}}});
    assert_eq!(seeded(&daemon, &retire.to_string()).await, second);

    let mut process = started(&daemon, &["--scan-bound", "1"]).await;
    let mut reader = bind("b-1", workspace);
    reader["bind"]["principal"] = json!("p-reader");
    let bound = process.exchange(&reader);
    let handle = handle_of(&bound, "b-1");
    assert_eq!(
        bound["scope"],
        json!({"workspace": workspace, "principal": "p-reader"})
    );
    let key = first["object_id"].as_str().unwrap();
    assert_eq!(
        process.exchange(&read("r-1", &handle, key, 1)),
        json!({"request_id": "r-1", "outcome": "changed", "key": key, "revision": 2})
    );
    let content = process.exchange(&read("r-2", &handle, key, 2));
    assert_eq!(
        content["content"]["summary"], "amber kettle notes, mended",
        "{content}"
    );
    let retired = second["object_id"].as_str().unwrap();
    assert_eq!(
        process.exchange(&read("r-3", &handle, retired, 1)),
        json!({"request_id": "r-3", "outcome": "missing"})
    );
    let found = process.exchange(&find("f-1", &handle, "amber"));
    assert_eq!(
        found["results"].as_array().map(Vec::len),
        Some(1),
        "{found}"
    );
    assert_eq!(
        found["sources"],
        json!([{"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"}])
    );
    assert_eq!(process.finish().0, 0);
}

/// The usage text names the subcommand, and an argument `gateway` does not know exits with the usage status 2,
/// naming no part of the argument.
#[test]
fn an_unknown_gateway_argument_is_a_usage_error() {
    let root = tempfile::tempdir().expect("a data root");
    for args in [
        &["--verbose"][..],
        &["extra"],
        &["--scan-bound", "0"],
        &["--scan-bound"],
        &["--seed"],
        &["--seed", "{\"workspace\":\"ws-unparsed\"}"],
        &["--seed", &put("ws-twice", "n", "s"), "--scan-bound", "1"],
    ] {
        let output = run(root.path(), args, b"");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(output.stdout.is_empty());
        assert!(
            stderr.contains("| gateway [--scan-bound <rows>] | gateway --seed <statement-json> |")
        );
        assert!(!stderr.contains("ws-"), "{stderr}");
    }
}

/// ID4: of the workspace's packages, the gateway crate and the daemon alone reach the internal client through
/// normal dependencies; the contract and the conformance crates do not.
#[test]
fn only_the_gateway_crate_and_the_daemon_depend_on_the_internal_client() {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--locked"])
        .current_dir(super::workspace_root())
        .output()
        .expect("cargo metadata runs");
    assert!(output.status.success(), "cargo metadata failed");
    let metadata: Value = serde_json::from_slice(&output.stdout).expect("metadata JSON");
    let nodes = metadata["resolve"]["nodes"]
        .as_array()
        .expect("the resolve graph");
    let normal = |id: &str| -> Vec<String> {
        let node = nodes.iter().find(|node| node["id"] == id).expect("a node");
        node["deps"]
            .as_array()
            .expect("deps")
            .iter()
            .filter(|dep| {
                dep["dep_kinds"]
                    .as_array()
                    .expect("dep kinds")
                    .iter()
                    .any(|kind| kind["kind"].is_null())
            })
            .map(|dep| dep["pkg"].as_str().expect("a package id").to_owned())
            .collect()
    };
    let name = |id: &str| {
        let packages = metadata["packages"].as_array().expect("packages");
        let package = packages.iter().find(|package| package["id"] == id);
        package.expect("a package")["name"]
            .as_str()
            .expect("a name")
            .to_owned()
    };
    let mut reaching = Vec::new();
    for member in metadata["workspace_members"].as_array().expect("members") {
        let member = member.as_str().expect("a member id");
        let (mut seen, mut queue) = (std::collections::HashSet::new(), normal(member));
        while let Some(id) = queue.pop() {
            if seen.insert(id.clone()) {
                queue.extend(normal(&id));
            }
        }
        if seen.iter().any(|id| name(id) == "host-runtime") {
            reaching.push(name(member));
        }
    }
    reaching.sort();
    assert_eq!(reaching, ["daemon", "portable-gateway"]);
}
