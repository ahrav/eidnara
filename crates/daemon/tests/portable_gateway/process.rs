//! The `gateway` subcommand of `eidnara-host` as a process over the fixture daemon, which the process reaches
//! through the data root variable alone: the answer lines and their request ids, the refusals that reach no daemon,
//! the roles, the two exits, two processes' handles, what standard error holds, the seeding mode, on Linux the kernel's
//! flag that keeps a serving gateway on small pages and the launcher that runs without it, the usage text and the
//! crates that depend on the internal client. The flag's tests and the refusals of the whole binary's arguments need
//! no daemon.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::time::{Duration, Instant};

use base64::Engine as _;
use portable_contract::MAX_LINE_BYTES;
use serde_json::{Value, json};

use super::Daemon;
use crate::support::gateway_process::{
    GatewayProcess as Process, WAIT, bind, ended, find, gateway_command, handle_of, private_dir,
    put, read, seeding_command, signals_child, text,
};
#[cfg(target_os = "linux")]
use crate::support::gateway_process::{huge_page_flag, require_own_huge_page_flag};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// Runs `eidnara-host gateway` with `args` to its end with `input` on standard input.
pub(super) fn run(data_root: &Path, args: &[&str], input: &[u8]) -> Output {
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

/// Copies the daemon's publication to its place under the data root `root`, with the modes discovery asks for, and
/// returns the copy's path.
fn copy_publication(daemon: &Daemon, root: &Path) -> PathBuf {
    let published = daemon.fixture.connection_file();
    let place = published.strip_prefix(daemon.fixture.root());
    let copied = root.join(place.expect("the publication stands under the data root"));
    let runtime = copied.parent().expect("a runtime directory");
    std::os::unix::fs::DirBuilderExt::mode(std::fs::DirBuilder::new().recursive(true), 0o700)
        .create(runtime)
        .expect("the copy's runtime directory");
    std::fs::copy(&published, &copied).expect("a copied publication");
    let owner_only = std::os::unix::fs::PermissionsExt::from_mode(0o600);
    std::fs::set_permissions(&copied, owner_only).expect("the copy is owner-only");
    copied
}

/// `place_marker` enables seeding in the fixture's managed directory and returns its path.
pub(super) fn place_marker(daemon: &Daemon) -> PathBuf {
    let managed = daemon.fixture.root().join("eidnara");
    std::fs::write(managed.join("portable-seeding.marker"), b"").expect("the marker is written");
    managed
}

/// Writes `statement` through the test seeder and returns what it printed. The daemon counts a closed connection
/// for some milliseconds behind its close, so the run waits until only the test's own connection is held.
pub(super) async fn seeded(daemon: &Daemon, statement: &str) -> Value {
    daemon.await_live_connections(1).await;
    let output = seeding_command(daemon.fixture.root(), statement).output();
    let output = output.expect("the test seeder runs");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let printed = String::from_utf8(output.stdout).expect("UTF-8 output");
    let mut lines = printed.lines();
    let written = serde_json::from_str(lines.next().expect("one line")).expect("a JSON line");
    assert_eq!(lines.next(), None, "the seeder prints one line");
    written
}

/// A gateway process on `daemon`, started once only the test's own connection is held.
pub(super) async fn started(daemon: &Daemon, args: &[&str]) -> Process {
    daemon.await_live_connections(1).await;
    Process::start(daemon.fixture.root(), args)
}

/// The daemon's key in each form a log could hold it.
pub(super) fn key_forms(daemon: &Daemon) -> [String; 5] {
    let connection = host_runtime::read_connection_file(daemon.fixture.connection_file())
        .expect("the connection file");
    let hex: String = connection
        .key
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    [
        hex.to_uppercase(),
        hex,
        base64::engine::general_purpose::STANDARD.encode(&connection.key),
        serde_json::to_string(&connection.key).expect("the key as JSON"),
        format!("{:?}", connection.key),
    ]
}

/// A Find's answer with nothing found and `report` for the memory source.
fn nothing_found(request_id: &str, report: Value) -> Value {
    json!({"request_id": request_id, "results": [], "sources": [report]})
}

/// The criterion's session and I5: a Bind, a Find and a Read line each get one answer line with their request id,
/// standard output holds nothing else, and the process exits 0 at the end of its input, having written nothing:
/// the store's tip stands where the seeding left it (I3). Neither the seeding run's
/// standard error nor the session's holds the handle, the query, the memory text, the key, the workspace id or the
/// daemon key, though the session's names each request id with its outcome word. With the default scan bound a Find
/// reads past one matching row. ID5: the store's tip, as an ungated `kernel.read` reports it, is the same after the
/// session as before it, so the session committed nothing. An `offer` and a `result` on the session are denied in one line
/// each, and the id and the text of the part, the `work_id` and the `output` reach neither standard error.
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
    let other = seeded(
        &daemon,
        &put(workspace, "hook", "a lantern hangs by the stair"),
    )
    .await;
    let other = other["object_id"].as_str().expect("an object id");

    let tip = daemon.tip().await;
    let mut process = started(&daemon, &[]).await;
    let handle = handle_of(&process.exchange(&bind("b-1", workspace)), "b-1");
    let found = process.exchange(&find("f-1", &handle, query));
    assert_eq!(found["request_id"], "f-1");
    let mut keys: Vec<&str> = found["results"]
        .as_array()
        .expect("results")
        .iter()
        .map(|result| result["key"].as_str().expect("a key"))
        .collect();
    keys.sort_unstable();
    let mut expected = [key.as_str(), other];
    expected.sort_unstable();
    assert_eq!(keys, expected, "the default scan bound reads past one row");
    assert_eq!(
        found["sources"],
        json!([{"source": "memory", "outcome": "complete", "freshness": "current"}])
    );
    let content = process.exchange(&read("r-1", &handle, &key, 1));
    assert_eq!(content["request_id"], "r-1");
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(
        content["content"],
        json!({"category": "FACT", "summary": summary, "rationale": ""}),
        "{content}"
    );
    let provenance = &content["provenance"];
    assert_eq!(provenance["source_kind"], "assistant", "{content}");
    assert_eq!(provenance["lineage"], "eidnara_memory", "{content}");
    let (part, said) = ("a-wren-kite", "the wren sleeps in the east gable");
    let (lease, output) = ("a-wren-lease", "the wren was quoted");
    for (id, word, form) in [
        (
            "c-1",
            "offer",
            json!({"parts": [{"id": part, "by": "user", "text": said}]}),
        ),
        ("c-2", "result", json!({"work_id": lease, "output": output})),
    ] {
        let sent = json!({"capture": {"request_id": id, "handle": handle, "deadline_ms": 5000, word: form}});
        let denied = json!({"request_id": id, "outcome": "denied"});
        assert_eq!(process.exchange(&sent), denied);
    }
    let (status, left, stderr) = process.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
    daemon.await_live_connections(1).await;
    assert_eq!(daemon.tip().await, tip, "the gateway's session committed");

    let notes: Vec<Value> = stderr
        .lines()
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect();
    let words: Vec<[&str; 3]> = notes
        .iter()
        .map(|note| {
            let word = |member: &str| note[member].as_str().unwrap_or("");
            [word("event"), word("request_id"), word("outcome")]
        })
        .collect();
    assert_eq!(
        words,
        [
            ["answered", "b-1", "bound"],
            ["answered", "f-1", "complete"],
            ["answered", "r-1", "content"],
            ["answered", "c-1", "denied"],
            ["answered", "c-2", "denied"],
            ["input_ended", "", ""],
        ]
    );
    let daemon_key = key_forms(&daemon);
    let logs = [
        String::from_utf8_lossy(&seeding.stderr).into_owned(),
        stderr,
    ];
    for (which, log) in ["the seeding run's", "the session's"].iter().zip(&logs) {
        for (position, secret) in daemon_key
            .iter()
            .map(String::as_str)
            .chain([
                handle.as_str(),
                query,
                summary,
                "lantern",
                &key,
                other,
                workspace,
                part,
                said,
                lease,
                output,
            ])
            .enumerate()
        {
            // The message names the value by its position alone: the value may be the daemon key.
            assert!(
                !log.contains(secret),
                "{which} standard error holds secret {position} of the list"
            );
        }
    }
}

/// PC3, C6 and K9: once the daemon is stopped under the process, a line that does not parse, a line over the bound
/// and a Find or a Read body that names a project, a user or a harness are still refused with
/// `malformed_request`, each with the request id its line yielded, and the process serves on, so none of them
/// reached the daemon. The next Read answers `unavailable`, and the process exits 1 with its input still open.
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
        (find("f-project", &handle, "term"), "find", "project"),
        (find("f-user", &handle, "term"), "find", "user"),
        (read("r-harness", &handle, "k", 1), "read", "harness"),
    ];
    for (request, operation, member) in &mut named {
        request[*operation][*member] = json!("opencode");
        let request_id = request[*operation]["request_id"].clone();
        assert_eq!(
            process.exchange(request),
            json!({"request_id": request_id, "refusal": "malformed_request"})
        );
    }

    // The input stays open: a process that reads on behind the loss would wait here.
    process.send(read("r-lost", &handle, "k", 1).to_string().as_bytes());
    assert_eq!(
        process.answer(),
        json!({"request_id": "r-lost", "outcome": "unavailable"})
    );
    process.wait_for_exit("the process waited for input behind the loss");
    let (status, left, stderr) = process.finish();
    assert_eq!((status, left), (1, Vec::<String>::new()), "{stderr}");
    assert!(stderr.contains("daemon_lost"), "{stderr}");
}

/// A gateway does not connect again: two processes that bound ahead of the daemon's stop are asked only once another
/// daemon runs over the same store and data root and serves a new gateway. The Find on one and the Read on the other
/// answer `unavailable`, the line behind each, whose `denied` takes no daemon, gets no answer, and both processes exit
/// 1 with their input still open.
#[tokio::test]
async fn a_bound_gateway_ends_at_its_next_call_though_another_daemon_runs() {
    let mut daemon = Daemon::start().await;
    place_marker(&daemon);
    let kept = seeded(&daemon, &put("ws-kept", "term", "term notes")).await;
    let key = kept["object_id"].as_str().expect("an id");
    let serving = |root: &Path| {
        let mut process = Process::start(root, &[]);
        let handle = handle_of(&process.exchange(&bind("b-1", "ws-kept")), "b-1");
        let found = process.exchange(&find("f-1", &handle, "term"));
        assert_eq!(found["results"][0]["key"], key, "{found}");
        assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
        (process, handle)
    };
    let root = daemon.fixture.root().to_owned();
    let ((finds, of_finds), (reads, of_reads)) = (serving(&root), serving(&root));
    daemon.fixture.kill();
    let _daemon = Daemon::start_over(daemon._state).await;
    let (new, _) = serving(&root);

    let unavailable = json!({"source": "memory", "outcome": "unavailable"});
    let asked = [
        (
            finds,
            find("q-1", &of_finds, "term"),
            nothing_found("q-1", unavailable),
        ),
        (
            reads,
            read("q-1", &of_reads, key, 1),
            json!({"request_id": "q-1", "outcome": "unavailable"}),
        ),
    ];
    let behind = read("q-2", "no-gateway-issued-this", key, 1);
    for (mut process, request, answer) in asked {
        process.send(format!("{request}\n{behind}").as_bytes());
        assert_eq!(process.answer(), answer);
        process.wait_for_exit("the process waited for input behind the loss");
        let (status, left, stderr) = process.finish();
        assert_eq!((status, left), (1, Vec::<String>::new()), "{stderr}");
    }
    let (status, left, _) = new.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
}

/// A serving gateway under `data_root` whose input and output are pipes, the output still to be read.
fn serving(data_root: &Path) -> Child {
    gateway_command(data_root, &[])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("eidnara-host gateway starts")
}

/// Writes `input` to `child` and closes its input behind it.
fn close_behind(child: &mut Child, input: &[u8]) {
    let mut stdin = child.stdin.take().expect("standard input");
    stdin.write_all(input).expect("the input is written");
}

/// A serving gateway under `data_root` whose input is closed behind `input`, with its output still to be read.
fn closed_behind(data_root: &Path, input: &[u8]) -> Child {
    let mut child = serving(data_root);
    close_behind(&mut child, input);
    child
}

/// The exit code of `child`. One that still runs at [`WAIT`] is killed, which gives it none.
fn exit_code(mut child: Child) -> Option<i32> {
    let deadline = Instant::now() + WAIT;
    while child.try_wait().expect("the process's status").is_none() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ = child.kill();
    child.wait().expect("the process's status").code()
}

/// [`exit_code`] of `child` while its output is read to the end, and the output.
fn read_to_exit(mut child: Child) -> (Option<i32>, String) {
    let output = child.stdout.take().expect("standard output");
    let reader = std::thread::spawn(|| std::io::read_to_string(output));
    let code = exit_code(child);
    let output = reader.join().expect("the reader ends");
    (code, output.expect("UTF-8 output"))
}

/// Each line ahead of the close of the input is answered, in its order and past the 1,024 that the process reads ahead of
/// its work, and the close ends an unfinished line as a line feed does: the first part of a request with no line feed is
/// refused as malformed with no request id. The process exits 0. No line of these reaches a daemon, so none waits long.
#[test]
fn each_line_ahead_of_the_close_is_answered_and_an_unfinished_one_as_a_line() {
    let root = private_dir();
    let ids: Vec<String> = (1..=1100).map(|sent| format!("r-{sent}")).collect();
    let whole: Vec<String> = (ids.iter())
        .map(|id| read(id, "no-binding-yet", "k", 1).to_string())
        .collect();
    let part = &whole[0][..whole[0].len() / 2];
    let input = format!("{}\n{part}", whole.join("\n"));
    let (code, answers) = read_to_exit(closed_behind(root.path(), input.as_bytes()));
    let answers: Vec<Value> = (answers.lines())
        .map(|line| serde_json::from_str(line).expect("an answer line is JSON"))
        .collect();
    let denied = |id: &String| json!({"request_id": id, "outcome": "denied"});
    let mut expected: Vec<Value> = ids.iter().map(denied).collect();
    expected.push(json!({"refusal": "malformed_request"}));
    let (count, mut pairs) = (answers.len(), answers.iter().zip(&expected));
    let differs = pairs.find(|(answer, due)| answer != due);
    assert!(
        answers == expected,
        "{count} answers; the first that differs: {differs:?}"
    );
    assert_eq!(code, Some(0));
}

/// The bytes that the pipe of `child`'s output holds when it is full, which Linux tells.
#[cfg(target_os = "linux")]
fn output_size(child: &Child) -> usize {
    let output = child.stdout.as_ref().expect("standard output");
    rustix::pipe::fcntl_getpipe_size(output).expect("the pipe's size")
}

/// Waits until the pipe of `child`'s output is full, and requires at each look that the process still runs. The pipe
/// is full at its size, since an answer's 32 bytes divide a page.
#[cfg(target_os = "linux")]
fn await_full_output(child: &mut Child) {
    let size = output_size(child) as u64;
    let deadline = Instant::now() + WAIT;
    loop {
        let output = child.stdout.as_ref().expect("standard output");
        let unread = rustix::io::ioctl_fionread(output).expect("the unread bytes");
        let status = child.try_wait().expect("the process's status");
        assert_eq!(
            status, None,
            "the process exited with {unread} bytes of its output unread"
        );
        if unread == size {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the output never filled: it holds {unread} of {size} bytes"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A host that closes the input and waits for the exit without reading the output holds the gateway. Each of two
/// gateways is sent empty lines whose answers are twice what the pipe of its output holds and 64 lines more, while the
/// lines, a byte each, are fewer than a pipe of that size holds, as the pipe of its input is, so the write of them
/// returns. Each fills its output and still runs a second behind the look that finds it full, its output unread all
/// that time: a gateway that gives a full output up inside that second has exited by then. One exits 0 once its output
/// is read to the end, every line answered, which a process that had exited with its output unread could not have
/// written; the other exits 3 once its output is closed unread.
#[cfg(target_os = "linux")]
#[test]
fn an_unread_output_holds_the_exit_until_it_is_read_or_closed() {
    const REFUSED: &str = "{\"refusal\":\"malformed_request\"}\n";
    let root = private_dir();
    let mut unread = [(); 2].map(|()| {
        let mut child = serving(root.path());
        let lines = 2 * output_size(&child) / REFUSED.len() + 64;
        close_behind(&mut child, &vec![b'\n'; lines]);
        (child, lines)
    });
    for (child, _) in &mut unread {
        await_full_output(child);
    }
    std::thread::sleep(Duration::from_secs(1));
    for (child, _) in &mut unread {
        let status = child.try_wait().expect("the process's status");
        assert_eq!(
            status, None,
            "the process exited a second behind its full output, which nobody read"
        );
    }
    let [(read, lines), (mut closed, _)] = unread;
    let (code, answers) = read_to_exit(read);
    assert_eq!(code, Some(0));
    let every = REFUSED.repeat(lines);
    assert!(answers == every, "{} bytes of answers", answers.len());
    drop(closed.stdout.take());
    assert_eq!(exit_code(closed), Some(3));
}

/// The process reads its input on a thread of its own: of two Finds written in one write, the second waits while the
/// first is worked, and its `answered` line holds that wait in `wait_us`, while each line's answer is the one it gets
/// alone. A process that served its input through `serve`, which reads a line only as it takes it up, logs a wait
/// of 0 for every line and sheds none. The two lines and their line feeds go in one write of the pipe, which reaches
/// the reader whole; the helper's own line feed behind them is an empty line, refused as malformed.
#[tokio::test]
async fn a_line_written_behind_another_logs_its_wait_from_its_arrival() {
    let daemon = Daemon::start().await;
    let mut process = started(&daemon, &[]).await;
    let handle = handle_of(&process.exchange(&bind("b-1", "ws-waited")), "b-1");
    let pair = format!(
        "{}\n{}\n",
        find("f-1", &handle, "term"),
        find("f-2", &handle, "term")
    );
    process.send(pair.as_bytes());
    let complete = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    assert_eq!(process.answer(), nothing_found("f-1", complete.clone()));
    assert_eq!(process.answer(), nothing_found("f-2", complete));
    assert_eq!(process.answer(), json!({"refusal": "malformed_request"}));
    let (status, left, stderr) = process.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()), "{stderr}");
    let waits: Vec<(String, u64)> = stderr
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a JSON line"))
        .filter(|note| note["event"] == "answered")
        .map(|note| {
            let id = note["request_id"].as_str().unwrap_or("").to_owned();
            (id, note["wait_us"].as_u64().expect("a wait"))
        })
        .collect();
    let ids: Vec<&str> = waits.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["b-1", "f-1", "f-2", ""], "{stderr}");
    assert!(waits[2].1 > 0, "the second Find waited for none: {stderr}");
}

/// PC4: a Find and a Read before Bind answer `denied`; a second Bind answers `already_bound`, and the first
/// binding serves on, its own workspace's memory. A Find's budget starts when the gateway takes its line up, so a Find
/// that the process waited for longer than its deadline is still served whole.
#[tokio::test]
async fn lines_before_bind_are_denied_and_a_second_bind_leaves_the_first_serving() {
    let daemon = Daemon::start().await;
    place_marker(&daemon);
    let first = seeded(&daemon, &put("ws-first", "term", "term notes")).await;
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
    let mut waited = find("f-1", &handle, "term");
    waited["find"]["deadline_ms"] = json!(2000);
    std::thread::sleep(Duration::from_millis(2500));
    let found = process.exchange(&waited);
    assert_eq!(found["results"][0]["key"], first["object_id"], "{found}");
    assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
    assert_eq!(
        process.exchange(&read("r-1", &handle, "k", 1)),
        json!({"request_id": "r-1", "outcome": "missing"})
    );
    let (status, left, _) = process.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
}

/// ID1: two processes answer equal Bind requests with different handles, and each denies the other's handle.
#[tokio::test]
async fn a_handle_of_one_process_is_denied_by_another() {
    let daemon = Daemon::start().await;
    let mut first = started(&daemon, &[]).await;
    let first_handle = handle_of(&first.exchange(&bind("b-1", "ws-shared")), "b-1");
    let mut second = Process::start(daemon.fixture.root(), &[]);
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
    let (first, second) = (first.finish(), second.finish());
    assert_eq!(
        ((first.0, first.1), (second.0, second.1)),
        ((0, Vec::<String>::new()), (0, Vec::<String>::new()))
    );
}

/// ID3: names are compared as decoded values. A Bind whose line escapes a letter reaches the workspace whose note was
/// written under the letter itself, under version 1 and under version 2, and its scope holds the decoded names. Rejects a
/// gateway that compares the text of the line.
#[tokio::test]
async fn a_name_whose_line_escapes_a_letter_is_the_decoded_name() {
    let daemon = Daemon::start().await;
    place_marker(&daemon);
    let note = seeded(&daemon, &put("Jos\u{e9}", "lamp", "the lamp is lit")).await;
    let key = note["object_id"].as_str().expect("an object id");
    for version in [1, 2] {
        let line = r#"{"bind":{"request_id":"b-1","versions":[V],"workspace":"Jos\u00e9","principal":"Zo\u00eb","host_session":"s-1","sources":["memory"],"operations":["find","read"]}}"#;
        let mut process = started(&daemon, &[]).await;
        process.send(line.replace('V', &version.to_string()).as_bytes());
        let bound = process.answer();
        assert_eq!(bound["version"], version, "{bound}");
        let scope = [&bound["scope"]["workspace"], &bound["scope"]["principal"]];
        assert_eq!(scope, ["Jos\u{e9}", "Zo\u{eb}"], "{bound}");
        let found = process.exchange(&find("f-1", &handle_of(&bound, "b-1"), "lamp"));
        assert_eq!(found["results"][0]["key"], key, "{found}");
        let (status, left, _) = process.finish();
        assert_eq!((status, left), (0, Vec::<String>::new()));
    }
}

/// CF3 and K12: a statement without the seed flag is a usage error, status 2, and the flag without the marker file,
/// or with no data root to hold one, refuses with status 1; neither writes, as the store's tip shows. The refusal for
/// want of the marker names the marker's file, where nothing, a link or a directory stands at its name. With both, a
/// put is written under the scope a Bind of the workspace returns, by any principal, and the mode answers no line of its
/// standard input; the correct and the retire go through the test seeder. The serving mode takes its scan bound from its
/// arguments.
#[tokio::test]
async fn seeding_acts_only_with_its_flag_and_marker_and_writes_under_the_bound_scope() {
    let daemon = Daemon::start().await;
    let workspace = "ws-seeded";
    let statement = put(workspace, "first", "amber kettle notes");
    let tip = daemon.tip().await;
    let root = daemon.fixture.root();
    // A refusal's standard error holds none of the statement's words and not its workspace id.
    let quiet = |output: &Output| {
        let stderr = String::from_utf8_lossy(&output.stderr);
        for word in [workspace, "first", "amber", "kettle", "notes"] {
            assert!(!stderr.contains(word), "{word}: {stderr}");
        }
    };
    let unflagged = run(root, &[&statement], b"");
    assert_eq!(unflagged.status.code(), Some(2), "{unflagged:?}");
    assert!(unflagged.stdout.is_empty());
    quiet(&unflagged);
    let rootless = Command::new(BIN)
        .args(["gateway", "--seed", &statement])
        .env_clear()
        .stdin(Stdio::null())
        .output()
        .expect("eidnara-host gateway runs");
    assert_eq!(rootless.status.code(), Some(1), "{rootless:?}");
    assert!(rootless.stdout.is_empty(), "{rootless:?}");
    let stderr = String::from_utf8_lossy(&rootless.stderr);
    assert!(stderr.contains("no data directory"), "{stderr}");
    quiet(&rootless);
    daemon.await_live_connections(1).await;
    let unmarked = run(root, &["--seed", &statement], b"");
    assert_eq!(unmarked.status.code(), Some(1), "{unmarked:?}");
    assert!(unmarked.stdout.is_empty());
    let marker = root.join("eidnara").join("portable-seeding.marker");
    let absent = format!(
        "eidnara-host gateway: seeding rejected (seeding_marker_absent); nothing was written\n\
         eidnara-host gateway: the marker file {} is absent or is not a regular file\n",
        marker.display()
    );
    assert_eq!(String::from_utf8_lossy(&unmarked.stderr), absent);
    assert_eq!(daemon.tip().await, tip, "a refused statement wrote");
    let target = root.join("a-regular-file");
    std::fs::write(&target, b"").expect("a file to link to");
    std::os::unix::fs::symlink(&target, &marker).expect("a link at the marker's name");
    let linked = run(root, &["--seed", &statement], b"");
    assert_eq!(linked.status.code(), Some(1), "{linked:?}");
    assert_eq!(String::from_utf8_lossy(&linked.stderr), absent);
    assert_eq!(daemon.tip().await, tip, "a link counted as the marker");
    std::fs::remove_file(&marker).expect("the link is removed");
    std::fs::create_dir(&marker).expect("a directory at the marker's name");
    let directory = run(root, &["--seed", &statement], b"");
    assert_eq!(directory.status.code(), Some(1), "{directory:?}");
    assert_eq!(String::from_utf8_lossy(&directory.stderr), absent);
    assert_eq!(daemon.tip().await, tip, "a directory counted as the marker");
    std::fs::remove_dir(&marker).expect("the directory is removed");

    place_marker(&daemon);
    let mut words = vec!["--seed"];
    words.extend(statement.split(' '));
    let shell_split = run(root, &words, b"");
    assert_eq!(shell_split.status.code(), Some(2), "{shell_split:?}");
    assert!(shell_split.stdout.is_empty(), "{shell_split:?}");
    quiet(&shell_split);
    assert_eq!(
        daemon.tip().await,
        tip,
        "a statement split at its spaces wrote"
    );
    let elsewhere = tempfile::tempdir().expect("another data root");
    let runtime = elsewhere.path().join("eidnara").join("run");
    std::os::unix::fs::DirBuilderExt::mode(std::fs::DirBuilder::new().recursive(true), 0o700)
        .create(&runtime)
        .expect("the other root's runtime directory");
    let other_marker = elsewhere
        .path()
        .join("eidnara")
        .join("portable-seeding.marker");
    // With no marker the refusal is the marker's, and no line speaks of a daemon, also where none runs.
    let unmarked = run(elsewhere.path(), &["--seed", &statement], b"");
    assert_eq!(unmarked.status.code(), Some(1), "{unmarked:?}");
    let absent = absent.replace(
        marker.to_str().expect("UTF-8"),
        other_marker.to_str().expect("UTF-8"),
    );
    assert_eq!(String::from_utf8_lossy(&unmarked.stderr), absent);
    std::fs::write(other_marker, b"").expect("the other root's marker");
    let unpublished = run(elsewhere.path(), &["--seed", &statement], b"");
    assert_eq!(unpublished.status.code(), Some(1), "{unpublished:?}");
    assert!(unpublished.stdout.is_empty(), "{unpublished:?}");
    let word =
        "eidnara-host gateway: seeding rejected (seeding_publication_foreign); nothing was written";
    let told = String::from_utf8_lossy(&unpublished.stderr);
    let [refused, cause] = told.lines().collect::<Vec<_>>()[..] else {
        panic!("{told}");
    };
    let publication = runtime.join("connection.json");
    assert_eq!(refused, word);
    // The path is the test's own and can hold any word, so the statement's words are looked for ahead of it.
    let cause = cause.strip_suffix(publication.to_str().expect("UTF-8"));
    let cause = cause.expect("the path last");
    assert!(cause.starts_with("eidnara-host gateway: no daemon runs"));
    assert!(!cause.contains("amber") && !cause.contains("first") && !cause.contains(workspace));
    // A word that the client gives ahead of any connect keeps its one line, also where no daemon runs.
    let predecessor = json!({"object_id": "o", "revision": 9_007_199_254_740_991_u64});
    let correct = json!({"workspace": workspace,
        "write": {"correct": {"predecessor": predecessor, "memory": text("mended")}}});
    let ranged = run(elsewhere.path(), &["--seed", &correct.to_string()], b"");
    assert_eq!(
        String::from_utf8_lossy(&ranged.stderr),
        "eidnara-host gateway: seeding rejected (revision_out_of_range); nothing was written\n"
    );
    copy_publication(&daemon, elsewhere.path());
    daemon.await_live_connections(1).await;
    let misplaced = run(elsewhere.path(), &["--seed", &statement], b"");
    assert_eq!(misplaced.status.code(), Some(1), "{misplaced:?}");
    assert!(misplaced.stdout.is_empty(), "{misplaced:?}");
    let told = String::from_utf8_lossy(&misplaced.stderr);
    assert_eq!(told, format!("{word}\n"), "a daemon runs");
    quiet(&misplaced);
    assert_eq!(
        daemon.tip().await,
        tip,
        "a copied publication led the write"
    );
    let bind_line = format!("{}\n", bind("b-stdin", workspace));
    daemon.await_live_connections(1).await;
    let first = run(root, &["--seed", &statement], bind_line.as_bytes());
    assert_eq!(first.status.code(), Some(0), "{first:?}");
    let first: Value = serde_json::from_slice(&first.stdout).expect("one JSON line, no answer");
    assert_eq!(first["revision"], 1);
    let written = daemon.tip().await;
    assert!(written > tip, "the statement wrote");
    daemon.await_live_connections(1).await;
    let reused = run(
        root,
        &["--seed", &put(workspace, "first", "otter notes")],
        b"",
    );
    assert_eq!(
        reused.status.code(),
        Some(1),
        "a name reused with other text is rejected"
    );
    assert!(reused.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&reused.stderr);
    assert!(stderr.contains("nothing was written"), "{stderr}");
    assert!(
        !stderr.contains("otter") && !stderr.contains(workspace),
        "{stderr}"
    );
    assert_eq!(daemon.tip().await, written, "a rejected statement wrote");
    let big = "heron ".repeat(30_000);
    let statement = put(workspace, "big", &big);
    let (head, tail) = statement.split_at(statement.len() / 2);
    daemon.await_live_connections(1).await;
    let split = run(root, &["--seed", head, "--seed", tail], b"");
    assert_eq!(split.status.code(), Some(0), "{:?}", split.status);
    let big_written: Value = serde_json::from_slice(&split.stdout).expect("the written memory");

    let before = daemon.tip().await;
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("a device whose every write fails");
    daemon.await_live_connections(1).await;
    let unprinted = gateway_command(
        root,
        &["--seed", &put(workspace, "cup", "kestrel cup notes")],
    )
    .stdin(Stdio::null())
    .stdout(full)
    .stderr(Stdio::piped())
    .output()
    .expect("eidnara-host gateway runs");
    assert_eq!(unprinted.status.code(), Some(1), "{unprinted:?}");
    let stderr = String::from_utf8_lossy(&unprinted.stderr);
    assert!(stderr.contains("the statement was written"), "{stderr}");
    assert!(
        !stderr.contains("kestrel") && !stderr.contains(workspace),
        "{stderr}"
    );
    assert!(daemon.tip().await > before, "the statement wrote");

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
        content["content"],
        json!({"category": "FACT", "summary": "amber kettle notes, mended", "rationale": ""}),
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
    let big_key = big_written["object_id"].as_str().unwrap();
    let content = process.exchange(&read("r-4", &handle, big_key, 1));
    assert_eq!(content["content"]["summary"], big.as_str());
    let (status, left, _) = process.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
}

/// The driver returns no standard error past its bound as whole: a child that writes more than 1 MiB there and exits
/// 0 fails `finish`, whose message names the bound and quotes the log's 16 KiB tail alone, not the whole log. The
/// log's last 16 KiB are `b` behind a head of `a`, so a message that quoted the log's start fails.
#[test]
fn a_standard_error_past_the_drivers_bound_fails_finish() {
    let mut command = Command::new("sh");
    let log =
        "head -c 1083616 /dev/zero | tr '\\0' a >&2; head -c 16384 /dev/zero | tr '\\0' b >&2";
    command.args(["-c", log]);
    let process = Process::spawn(command);
    let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| process.finish()))
        .expect_err("finish returned a log past its bound");
    let message = failure
        .downcast_ref::<String>()
        .expect("a formatted panic message");
    let prefix = "standard error passed 1048576 bytes; its tail: ";
    assert!(
        message.starts_with(prefix),
        "{}",
        &message[..message.len().min(200)]
    );
    assert_eq!(
        message.len(),
        prefix.len() + 16 * 1024,
        "the message holds more than the bound and the 16 KiB tail"
    );
    assert!(message[prefix.len()..].bytes().all(|byte| byte == b'b'));
}

/// The driver's `Drop` asks for no signal behind a child that has exited or that the process no longer has, since
/// the process id may name another process by then; it asks for one for a child that still runs and where the
/// status was not read for another reason.
#[test]
fn the_drivers_drop_signals_only_a_child_that_may_still_run() {
    use std::os::unix::process::ExitStatusExt as _;
    let unread = |code| Err(std::io::Error::from_raw_os_error(code));
    assert!(!signals_child(&Ok(Some(ExitStatus::from_raw(0)))));
    assert!(!signals_child(&unread(libc::ECHILD)));
    assert!(signals_child(&Ok(None)));
    assert!(signals_child(&unread(libc::EINTR)));
}

/// A signal sent by the id of a process whose status was taken can reach another process of that id.
#[test]
#[should_panic(expected = "the process ended ahead of the signal")]
fn the_driver_sends_no_signal_to_a_process_that_has_ended() {
    let mut process = Process::spawn(Command::new("true"));
    process.wait_for_exit("`true` never exited");
    process.signal(rustix::process::Signal::CONT);
}

/// CF3 and K12: a statement that names an existing project is written under the scope of a Bind mapped to that
/// project, with each of its five values as the statement gave it: that Bind reads the memory, and a Bind of the
/// same workspace id with no mapping answers `missing`. A correct's values, another category among them, are stored
/// as given too. The same directory with the project flag false is written under the unmapped scope.
#[tokio::test]
async fn a_mapped_statement_is_written_under_the_mapped_scope_with_its_values() {
    let daemon = Daemon::start().await;
    place_marker(&daemon);
    let checkout = tempfile::tempdir().expect("a checkout");
    std::fs::create_dir(checkout.path().join(".git")).expect("the checkout's .git");
    let directory = checkout.path().to_str().expect("a UTF-8 path");
    let (summary, rationale) = ("violet anchor notes", "the tide turns at noon");
    let memory = json!({"category": "PATTERN", "summary": summary, "rationale": rationale,
        "source_kind": "user", "lineage": "harbor log"});
    let statement = json!({"workspace": "ws-mapped", "directory": directory, "existing_project": true,
        "write": {"put": {"name": "mapped", "memory": memory}}});
    let written = seeded(&daemon, &statement.to_string()).await;
    let key = written["object_id"].as_str().expect("an object id");
    let unmapped = bind("b-1", "ws-mapped");
    let mut mapped = unmapped.clone();
    mapped["bind"]["directory"] = json!(directory);
    mapped["bind"]["existing_project"] = json!(true);

    let answer = read_through(&daemon, &mapped, key, 1).await;
    assert_eq!(
        answer["content"],
        json!({"category": "PATTERN", "summary": summary, "rationale": rationale}),
        "{answer}"
    );
    assert_eq!(answer["provenance"]["source_kind"], "user", "{answer}");
    assert_eq!(answer["provenance"]["lineage"], "harbor log", "{answer}");
    assert_eq!(
        read_through(&daemon, &unmapped, key, 1).await,
        json!({"request_id": "r-1", "outcome": "missing"})
    );

    let mended = json!({"category": "DECISION", "summary": "violet anchor notes, mended",
        "rationale": "the tide turns at one", "source_kind": "user", "lineage": "harbor log"});
    let correction = json!({"workspace": "ws-mapped", "directory": directory, "existing_project": true,
        "write": {"correct": {"predecessor": written, "memory": mended}}});
    assert_eq!(
        seeded(&daemon, &correction.to_string()).await["revision"],
        2
    );
    let answer = read_through(&daemon, &mapped, key, 2).await;
    assert_eq!(
        answer["content"],
        json!({"category": "DECISION", "summary": "violet anchor notes, mended",
            "rationale": "the tide turns at one"}),
        "{answer}"
    );
    assert_eq!(answer["provenance"]["source_kind"], "user", "{answer}");
    assert_eq!(answer["provenance"]["lineage"], "harbor log", "{answer}");

    // C14: the same directory with the project flag false is the unmapped workspace: an unmapped Bind reads the
    // memory, and a mapped Bind answers `missing`.
    let unflagged = json!({"workspace": "ws-mapped", "directory": directory, "existing_project": false,
        "write": {"put": {"name": "unflagged", "memory": text("violet buoy notes")}}});
    let written = seeded(&daemon, &unflagged.to_string()).await;
    let key = written["object_id"].as_str().expect("an object id");
    let answer = read_through(&daemon, &unmapped, key, 1).await;
    assert_eq!(
        answer["content"],
        json!({"category": "FACT", "summary": "violet buoy notes", "rationale": ""}),
        "{answer}"
    );
    assert_eq!(
        read_through(&daemon, &mapped, key, 1).await,
        json!({"request_id": "r-1", "outcome": "missing"})
    );
}

/// The answer of a process that binds with `bind`, whose request id is `b-1`, and reads `key` at `revision` under
/// the request id `r-1`, and then exits 0 with no answer line left unread.
async fn read_through(daemon: &Daemon, bind: &Value, key: &str, revision: u64) -> Value {
    let mut process = started(daemon, &[]).await;
    let handle = handle_of(&process.exchange(bind), "b-1");
    let answer = process.exchange(&read("r-1", &handle, key, revision));
    let (status, left, _) = process.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
    answer
}

/// The kilobytes of transparent huge pages in the anonymous memory of the process `pid`, as the kernel reports them:
/// the row counts huge pages of the size of a PMD, 2 MiB on x86-64, and no smaller folio.
#[cfg(target_os = "linux")]
fn anon_huge_pages(pid: u32) -> u64 {
    let rollup =
        std::fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).expect("the process's memory");
    let row = rollup
        .lines()
        .find(|line| line.starts_with("AnonHugePages:"))
        .expect("the row of huge pages");
    let kilobytes = row.split_whitespace().nth(1).expect("a figure");
    kilobytes.parse().expect("kilobytes")
}

/// The allocator's option for transparent huge pages, by its name in the environment.
#[cfg(target_os = "linux")]
const ALLOW_HUGE_PAGES: &str = "MIMALLOC_ALLOW_THP";

/// The environment that the process `pid` was started with, each variable with every byte that is no printable ASCII
/// escaped, since a name, a value and the path of a data root need not be text, and in the order of that text.
#[cfg(target_os = "linux")]
fn environment(pid: u32) -> Vec<String> {
    let environment = std::fs::read(format!("/proc/{pid}/environ")).expect("the environment");
    let entries = environment.split(|byte| *byte == 0);
    let mut entries: Vec<String> = entries
        .filter(|entry| !entry.is_empty())
        .map(|entry| entry.escape_ascii().to_string())
        .collect();
    entries.sort_unstable();
    entries
}

/// A gateway under `root` with `value` for the allocator's option under `name`, behind its first answer, which no
/// daemon gives. A variable far longer than one read of the gateway's stands ahead of the option.
#[cfg(target_os = "linux")]
fn advised(root: &Path, name: &str, value: &str) -> Process {
    let mut command = gateway_command(root, &[]);
    command.env("A_HOSTS_OWN", "x".repeat(64 * 1024));
    command.env(name, value);
    let mut process = Process::spawn(command);
    assert_eq!(
        process.exchange(&bind("b-1", "ws-pages")),
        json!({"request_id": "b-1", "refusal": "daemon_unreachable"})
    );
    process
}

/// A started gateway runs under the kernel's flag that turns transparent huge pages off, and holds none behind its
/// first answered line. It is the process that its host started: it has the program's name, and its environment is
/// its host's with no variable more, where a first argument, a name and a value of the host's are no text. Two of its
/// variables are not the allocator's option: a name that only begins with the option's, and a value that holds it. A
/// gateway whose environment tells the allocator to take huge pages runs as the test does, without the flag, and is
/// the control. Where the control holds no huge page, the run did not exercise the property: the test says so, and it
/// fails where `CI` is set, so that no hosted run passes on an idle control. The flag's row is read where the kernel
/// gives one.
#[cfg(target_os = "linux")]
#[test]
fn a_started_gateway_holds_no_huge_page() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;
    use std::os::unix::process::CommandExt as _;

    let root = tempfile::tempdir().expect("a data root");
    let own = huge_page_flag("self");
    let control = advised(root.path(), ALLOW_HUGE_PAGES, "1");
    assert_eq!(
        huge_page_flag(&control.pid().to_string()),
        own,
        "the gateway overrode its host's setting"
    );
    let control_pages = anon_huge_pages(control.pid());
    let mut command = gateway_command(root.path(), &[]);
    command.arg0(OsStr::from_bytes(b"the host's \xffgateway"));
    // The value is longer than one read of the gateway's.
    let no_text = [&b"\xffno text"[..], &[b'x'; 600]].concat();
    command.env(
        OsStr::from_bytes(b"a_Hosts\xffOwn"),
        OsStr::from_bytes(&no_text),
    );
    command.env(format!("{ALLOW_HUGE_PAGES}S"), "1");
    command.env("A_HOSTS_NOTE", format!("{ALLOW_HUGE_PAGES}=1"));
    let mut process = Process::spawn(command);
    assert_eq!(
        process.exchange(&bind("b-1", "ws-pages")),
        json!({"request_id": "b-1", "refusal": "daemon_unreachable"})
    );
    let pid = process.pid();
    assert_eq!(
        anon_huge_pages(pid),
        0,
        "a started gateway holds huge pages"
    );
    if own.is_some() {
        assert_eq!(
            huge_page_flag(&pid.to_string()).as_deref(),
            Some("THP_enabled:\t0"),
            "a started gateway runs without the flag"
        );
    }
    let name = std::fs::read_to_string(format!("/proc/{pid}/comm")).expect("the process's name");
    let program = Path::new(BIN).file_name().and_then(|name| name.to_str());
    assert_eq!(
        Some(name.trim_end()),
        program,
        "the gateway runs under another name than its program's"
    );
    let data_root = root.path().as_os_str().as_bytes().escape_ascii();
    assert_eq!(
        environment(pid),
        [
            format!("A_HOSTS_NOTE={ALLOW_HUGE_PAGES}=1"),
            format!("{ALLOW_HUGE_PAGES}S=1"),
            format!("XDG_DATA_HOME={data_root}"),
            format!(r"a_Hosts\xffOwn={}", no_text.escape_ascii())
        ],
        "the gateway's environment is not the one its host gave it"
    );
    if control_pages == 0 {
        let mode = std::fs::read_to_string("/sys/kernel/mm/transparent_hugepage/enabled");
        let unexercised = format!(
            "the gateway that takes huge pages held none and the test's own flag is {own:?}, so this run shows nothing; this host's setting: {mode:?}"
        );
        assert!(std::env::var_os("CI").is_none(), "{unexercised}");
        eprintln!("{unexercised}");
    }
}

/// mimalloc reads the name of its option in any case, and so does the gateway: a host's setting under a name of mixed
/// case stands. Under `0` the allocator takes no huge page and sets the kernel's flag itself; under `1` the gateway has
/// the flag of the test itself. Either flag shows something where the test's own is on.
#[cfg(target_os = "linux")]
#[test]
fn a_hosts_huge_page_option_stands_in_any_case_of_its_name() {
    require_own_huge_page_flag();
    let root = tempfile::tempdir().expect("a data root");
    let name = "Mimalloc_Allow_Thp";
    let off = advised(root.path(), name, "0");
    assert_eq!(anon_huge_pages(off.pid()), 0, "the option was not read");
    if huge_page_flag("self").is_some() {
        assert_eq!(
            huge_page_flag(&off.pid().to_string()).as_deref(),
            Some("THP_enabled:\t0"),
            "the allocator did not read the option"
        );
    }
    let on = advised(root.path(), name, "1");
    assert_eq!(
        huge_page_flag(&on.pid().to_string()),
        huge_page_flag("self"),
        "the gateway overrode its host's setting"
    );
}

/// `start` has its caller's huge-page flag, which the daemon it launches inherits: no function ahead of `main` sets
/// the flag for it. `start` is held at a gate that is the first act of its arm of `real_main`, so each such function
/// has run when the flag is read, and it is killed and reaped at the gate, ahead of any work on a daemon. The daemon of
/// `start` and of `restart` is held by `full_dev_mode_lifecycle_roundtrip`, in debug builds for x86-64 glibc alone.
#[cfg(target_os = "linux")]
#[test]
fn a_launcher_runs_without_the_huge_page_flag() {
    use crate::support::command_gate::{gate_in, hold_at};

    require_own_huge_page_flag();
    let root = private_dir();
    let gate = gate_in(root.path());
    let mut command = Command::new(BIN);
    command.arg("start").env_clear();
    command.env("XDG_DATA_HOME", root.path());
    command.env("EIDNARA_START_GATE", &gate);
    command.stdin(Stdio::null()).stdout(Stdio::piped());
    let mut launcher = command.spawn().expect("`start` runs");
    let held = hold_at(&gate, &mut launcher);
    let flag = huge_page_flag(&launcher.id().to_string());
    launcher.kill().expect("`start` is killed at its gate");
    launcher.wait().expect("`start` is reaped");
    drop(held);
    assert_eq!(
        flag,
        huge_page_flag("self"),
        "`start` runs under another huge-page flag than its caller's"
    );
}

/// A serving gateway starts the program once. The allocator, asked for its options, prints them at each start of the
/// program in which it starts: a second run that follows the allocator's start, as one from `main`, reads 2 here,
/// though the gateway's name and environment do not show it; one started ahead of the allocator would read 1. The tool
/// mode is started with a launch that does not bind.
#[cfg(target_os = "linux")]
#[test]
fn a_serving_gateway_starts_the_program_once() {
    let root = private_dir();
    let started = |args: &[&str]| {
        let mut command = gateway_command(root.path(), args);
        command.env("MIMALLOC_VERBOSE", "1");
        Process::spawn(command)
    };
    let mut plain = started(&[]);
    assert_eq!(
        plain.exchange(&bind("b-1", "ws-once")),
        json!({"request_id": "b-1", "refusal": "daemon_unreachable"})
    );
    for (process, expected) in [(plain, 0), (started(&["--tools", "{}"]), 3)] {
        let (status, _, log) = process.finish();
        assert_eq!(status, expected, "{log}");
        let starts = log.matches("option 'allow_thp'").count();
        assert_eq!(starts, 1, "the serving gateway's starts: {log}");
    }
}

/// The usage text names the subcommand, and an argument `gateway` does not know, a seeding statement with a null
/// `directory` among them, exits with the usage status 2, naming no part of the argument.
#[test]
fn an_unknown_gateway_argument_is_a_usage_error() {
    let root = tempfile::tempdir().expect("a data root");
    // C16: a `directory` that is present and null is refused as Bind refuses it, with no project flag beside it.
    let mut null_directory: Value = serde_json::from_str(&put("ws-null", "n", "s")).unwrap();
    null_directory["directory"] = Value::Null;
    let null_directory = null_directory.to_string();
    for args in [
        &["--seed", &null_directory][..],
        &["--verbose"],
        &["extra"],
        &["--scan-bound", "0"],
        &["--scan-bound"],
        &["--seed"],
        &["--seed", "{\"workspace\":\"ws-unparsed\"}"],
        &["--seed", "{\"workspace\":\"ws-unparsed\",\"zebra\":1}"],
        &["--seed", &put("ws-twice", "n", "s"), "--scan-bound", "1"],
    ] {
        let output = run(root.path(), args, b"");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(output.stdout.is_empty());
        let seed_line = "gateway --seed <statement-json> [--seed <rest of it>]...";
        assert!(
            stderr.lines().any(|line| line.trim_start() == seed_line),
            "{stderr}"
        );
        assert!(
            ["ws-", "zebra", "verbose", "extra"]
                .iter()
                .all(|text| !stderr.contains(text)),
            "{stderr}"
        );
    }
}

/// Runs `eidnara-host` with `args`, an empty environment and no input: its exit code, standard output and standard error.
fn run_host(args: &[&str]) -> (i32, String, String) {
    let mut command = Command::new(BIN);
    command.args(args).env_clear();
    ended(command)
}

/// I3: a refusal of the arguments names an argument only where it is one of the binary's own options, whole, and
/// holds no other word a caller gave. Each refused line exits 2 with nothing on standard output, its reason first on
/// standard error and the usage behind it. Each text a caller made up holds one marked word, but for `d` and `1`,
/// which the comparison of the whole output covers.
#[test]
fn a_refusal_of_the_arguments_names_only_the_binarys_own_options() {
    let memory = json!({"category": "FACT", "summary": "zebrine-1", "rationale": "zebrine-2",
        "source_kind": "user", "lineage": "zebrine-3"});
    let statement = json!({"workspace": "zebrine-ws",
        "write": {"put": {"name": "zebrine-4", "memory": memory}}})
    .to_string();
    let glued = format!("--seed={statement}");
    let (_, usage, _) = run_host(&["--help"]);
    let mut rows = Vec::new();
    for (args, reason) in [
        (&["--seed", &statement][..], "unknown command: --seed"),
        (&[&statement], "unknown command"),
        (&["status", &statement], "unexpected argument"),
        (
            &["status", "--seed", &statement],
            "unexpected argument: --seed",
        ),
        (&[&glued], "unknown command"),
        (&["status", &glued], "unexpected argument"),
        (&["zebrine"], "unknown command"),
        (&["--zebrine"], "unknown command"),
        (&["zebrine", "--payload-dir"], "unknown command"),
        (&["status", "--zebrine"], "unexpected argument"),
        (
            &["start", "--payload-dir", "d", "zebrine"],
            "unexpected argument",
        ),
        (&["search", "recover", "zebrine"], "unknown search argument"),
        (&["search", "abandon", "zebrine"], "unknown search argument"),
        (
            &["stop", "--payload-dir", "zebrine"],
            "unexpected argument: --payload-dir",
        ),
        (
            &["search", "recover", "--operator", "zebrine"],
            "unknown search argument: --operator",
        ),
        (
            &["search", "abandon", "--authorization", "zebrine"],
            "unknown search argument: --authorization",
        ),
        (&["--scan-bound", "1"], "unknown command: --scan-bound"),
    ] {
        let (code, stdout, stderr) = run_host(args);
        let (first, rest) = stderr.split_once('\n').unwrap_or((&stderr, ""));
        let planted = stderr.matches("zebrine").count();
        let seen = (code, &*stdout, rest == usage, planted, first);
        let right = seen == (2, "", true, 0, &*format!("eidnara-host: {reason}"));
        rows.push((right, format!("{args:?}, {reason:?}: {seen:?}")));
    }
    // One failure behind the loop prints every row, with `false` ahead of each wrong one: the exit code, standard
    // output, whether the usage follows, the count of marked words and the first line.
    assert!(rows.iter().all(|(right, _)| *right), "{rows:#?}");
}

/// `--help` and `-h` of the binary and of `gateway` print the usage in lines on standard output and exit 0. Every
/// command the binary takes starts a line of it. A wrong command, and `--help` behind another command or ahead of an
/// argument, exit 2 with their reason and the same lines on standard error. A standard output that takes no write
/// ends `--help` with 1.
#[test]
fn help_exits_0_with_the_usage_in_lines() {
    let (_, usage, _) = run_host(&["--help"]);
    for args in [
        &["--help"][..],
        &["-h"],
        &["gateway", "--help"],
        &["gateway", "-h"],
    ] {
        assert_eq!(
            run_host(args),
            (0, usage.clone(), String::new()),
            "{args:?}"
        );
    }
    assert!(usage.lines().count() >= 8, "{usage}");
    let erase = "
  workspace erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>]
      (erases one memory's text; --directory names an existing project, which is then meant)
      (--principal also reaches the memories kept for that principal, by its name in Bind or the user file)
      (prints a line only where the erase is applied, and exits 0 only where that line says done)
";
    assert!(usage.contains(erase), "{usage}");
    let delete = "
  workspace delete-memory --workspace <id> [--directory <dir>] --operator <id>
      (erases every memory of one workspace; --directory names an existing project, which is then meant)
      (prints a line only where the delete has begun, and exits 0 only where that line says done)
";
    assert!(usage.contains(delete), "{usage}");
    let archive = "
  workspace archive --workspace <id> [--directory <dir>] --operator <id>
      (takes one workspace's memory out of use and keeps it; its people are served as with memory off,
       but a mark of theirs is refused as well)
  workspace restore --workspace <id> [--directory <dir>] --operator <id>
      (ends the archive; the workspace is served the memory that it holds)
";
    assert!(usage.contains(archive), "{usage}");
    assert!(usage.lines().all(|line| line.len() <= 110), "{usage}");
    let named = |command: &str| {
        let starts = |line: &&str| {
            let rest = line.trim_start().strip_prefix(command);
            rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
        };
        usage.lines().filter(starts).count()
    };
    for command in ["start", "stop", "status", "gateway [--scan-bound <rows>]"] {
        assert_eq!(named(command), 1, "{command}: {usage}");
    }
    // Every command of the parser but `gateway`, written here by hand: a usage that lost the line of one fails, and
    // so does a parser that takes `--help` behind one as its help.
    for command in [
        "serve",
        "start",
        "stop",
        "restart",
        "status",
        "probe",
        "release-info",
        "input-lock-digest",
        "build-profile",
        "install-search-admission",
        "search",
        "workspace",
        "--version",
        "--help",
    ] {
        assert!(named(command) >= 1, "{command}: {usage}");
        let (code, stdout, stderr) = run_host(&[command, "--help"]);
        assert_eq!((code, stdout.as_str()), (2, ""), "{command} --help");
        let lines = format!("\n{usage}");
        assert!(stderr.ends_with(&lines), "{command} --help: {stderr}");
    }
    for (args, reason) in [
        (&["zebra"][..], "unknown command"),
        (&["status", "--help"], "unexpected argument: --help"),
        (&["--help", "extra"], "unexpected argument"),
        (
            &["gateway", "--help", "extra"],
            "gateway takes --scan-bound <rows>, or --tools <bind> [--deadline-ms <ms>] [--scan-bound <rows>] in this order, or --seed <statement-json> [--seed <rest of it>]..., the parts joined as given, with nothing between them",
        ),
        (
            &["search", "--help"],
            "search takes status, rebuild, disable, recover --authorization <ref>, or abandon --operator <id> --reason <text>",
        ),
        (
            &["workspace", "--help"],
            "workspace takes erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>], delete-memory --workspace <id> [--directory <dir>] --operator <id>, show --workspace <id> [--directory <dir>], archive --workspace <id> [--directory <dir>] --operator <id>, restore --workspace <id> [--directory <dir>] --operator <id>, export --workspace <id> [--directory <dir>] --operator <id> --to <file>, or import --workspace <id> [--directory <dir>] --operator <id> --from <file> [--principal <old>=<new>]...",
        ),
    ] {
        let refused = format!("eidnara-host: {reason}\n{usage}");
        assert_eq!(run_host(args), (2, String::new(), refused), "{args:?}");
    }
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("a device whose every write fails");
    let unprinted = Command::new(BIN)
        .arg("--help")
        .env_clear()
        .stdout(full)
        .stderr(Stdio::piped())
        .output()
        .expect("eidnara-host runs");
    assert_eq!(unprinted.status.code(), Some(1), "{unprinted:?}");
    assert!(unprinted.stderr.is_empty(), "{unprinted:?}");
}

/// I3: a wrong seeding statement is a usage error whose first line names the member at fault by its path in the
/// statement's form and the rule it broke, and neither stream holds a word of the statement: every value and every
/// name the form does not list holds one marked word. The decoder's own message would print an unlisted name.
#[test]
fn a_wrong_seed_statement_names_the_member_at_fault_and_no_word_of_it() {
    let root = tempfile::tempdir().expect("a data root");
    let memory = json!({"category": "zebrine-1", "summary": "zebrine-2", "rationale": "zebrine-3",
        "source_kind": "zebrine-4", "lineage": "zebrine-5"});
    let put = |memory: &Value| {
        let put = json!({"name": "zebrine-6", "memory": memory});
        json!({"workspace": "zebrine-ws", "write": {"put": put}})
    };
    let mut short = memory.clone();
    short.as_object_mut().unwrap().remove("lineage");
    let mut mistyped = memory.clone();
    mistyped["summary"] = json!(["zebrine-2"]);
    let mut unlisted = memory.clone();
    unlisted["zebrine-name"] = json!("zebrine-7");
    let mut unlisted_at_top = put(&memory);
    unlisted_at_top["zebrine-name"] = json!("zebrine-7");
    let mut two_writes = put(&memory);
    two_writes["write"]["retire"] = json!({"memory": {"object_id": "zebrine-8", "revision": 1}});
    for (statement, fault) in [
        (
            put(&short),
            "write.put.memory.lineage is required and missing",
        ),
        (put(&mistyped), "write.put.memory.summary is not a string"),
        (
            unlisted_at_top,
            "the statement holds a member its form does not list",
        ),
        (
            put(&unlisted),
            "write.put.memory holds a member its form does not list",
        ),
        (
            two_writes,
            "write holds not exactly one of put, correct and retire",
        ),
    ] {
        let output = run(root.path(), &["--seed", &statement.to_string()], b"");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{fault}: {stderr}");
        assert!(output.stdout.is_empty(), "{fault}: {output:?}");
        let said = format!("eidnara-host: --seed: the statement does not decode: {fault}");
        assert_eq!(stderr.lines().next(), Some(said.as_str()));
        assert!(!stderr.contains("zebrine"), "{fault}: {stderr}");
    }
}

/// K9: with no data root, and with a data root that no daemon runs under, the process starts no daemon: Bind
/// answers `daemon_unreachable`, the process exits 0 at the end of its input, and the data root stays empty. With
/// no data root, the first line of its log is the notice that says so.
#[test]
fn a_process_with_no_daemon_answers_daemon_unreachable_and_starts_none() {
    let root = tempfile::tempdir().expect("a data root");
    let line = format!("{}\n", bind("b-1", "ws-alone"));
    let unreachable = json!({"request_id": "b-1", "refusal": "daemon_unreachable"});
    let mut no_root = Command::new(BIN);
    no_root.arg("gateway").env_clear();
    for (mut command, rootless) in [(gateway_command(root.path(), &[]), false), (no_root, true)] {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("eidnara-host gateway starts");
        let mut stdin = child.stdin.take().expect("standard input");
        stdin.write_all(line.as_bytes()).expect("the Bind line");
        drop(stdin);
        let output = child.wait_with_output().expect("the process exits");
        assert_eq!(output.status.code(), Some(0));
        let answer: Value = serde_json::from_slice(&output.stdout).expect("one answer line");
        assert_eq!(answer, unreachable);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let notice = "eidnara-host gateway: no data directory, so Bind answers daemon_unreachable";
        assert_eq!(stderr.contains("no data directory"), rootless, "{stderr}");
        assert_eq!(stderr.lines().next() == Some(notice), rootless, "{stderr}");
    }
    let entries = std::fs::read_dir(root.path())
        .expect("the data root")
        .count();
    assert_eq!(entries, 0, "the process wrote under its data root");
}

/// The `answered` lines of a gateway's log; each line of the log is JSON but a notice of the process's start.
fn answered(log: &str) -> Vec<Value> {
    log.lines()
        .filter(|line| !line.starts_with("eidnara-host gateway: "))
        .map(|line| serde_json::from_str::<Value>(line).expect("a JSON line"))
        .filter(|note| note["event"] == "answered")
        .collect()
}

/// The cause that the log of a Bind under `data_root`, refused with `daemon_unreachable`, names; the answer holds the
/// refusal alone. The driver bounds the wait for the process.
fn unreachable_cause(data_root: &Path) -> Value {
    let mut gateway = Process::start(data_root, &[]);
    gateway.send(bind("b-1", "ws-alone").to_string().as_bytes());
    let (status, answers, log) = gateway.finish();
    assert_eq!(status, 0, "{log}");
    let refusal = r#"{"request_id":"b-1","refusal":"daemon_unreachable"}"#;
    assert_eq!(answers, [refusal], "under {data_root:?}");
    let notes = answered(&log);
    assert_eq!(notes.len(), 1, "{log}");
    assert_eq!(notes[0]["outcome"], "daemon_unreachable");
    notes[0]["cause"].clone()
}

/// A process halted by a signal, which goes on once this is dropped, also where a test fails in between.
struct Halted(rustix::process::Pid);

impl Halted {
    fn new(process: u32) -> Self {
        let process = i32::try_from(process).ok();
        let process = process.and_then(rustix::process::Pid::from_raw);
        let process = process.expect("a process id");
        rustix::process::kill_process(process, rustix::process::Signal::STOP)
            .expect("the process is halted");
        Self(process)
    }
}

impl Drop for Halted {
    fn drop(&mut self) {
        let _ = rustix::process::kill_process(self.0, rustix::process::Signal::CONT);
    }
}

/// A Bind that found no daemon logs why, in six situations that answer alike: `discovery_failed` where no publication
/// of the root's own stands, which is where a host starts a daemon, and another word where one stands: beside a
/// daemon that is halted and behind one that was killed. The copy of a running daemon's publication reads as an
/// absent one, though a plain connect through it reaches that daemon. A gateway that logged the internal client's own
/// word for the copy fails there, and one that logged one word for every failure fails at the halted daemon.
#[tokio::test]
async fn a_bind_that_found_no_daemon_logs_the_cause_in_each_of_six_situations() {
    let empty = private_dir();
    assert_eq!(
        unreachable_cause(empty.path()),
        "discovery_failed",
        "never started"
    );
    assert_eq!(
        unreachable_cause(Path::new("relative/root")),
        "discovery_failed",
        "relative"
    );

    let ended = private_dir();
    let fixture = crate::support::direct_host::FixtureProcess::start_at(ended.path().to_owned());
    assert!(
        fixture.connection_file().exists(),
        "the running daemon is published"
    );
    // The fixture's shutdown holds the daemon to withdrawing its publication.
    fixture.shutdown();
    assert_eq!(
        unreachable_cause(ended.path()),
        "discovery_failed",
        "shut down"
    );

    let mut daemon = Daemon::start().await;
    let copy = private_dir();
    let copied = copy_publication(&daemon, copy.path());
    assert_eq!(unreachable_cause(copy.path()), "discovery_failed", "copied");
    let led = host_runtime::Client::connect(&copied).await;
    led.expect("a plain connect through the copy reaches the daemon");

    // The gateway waits the client's whole limit for a handshake here.
    let halt = Halted::new(daemon.fixture.pid());
    let halted = unreachable_cause(daemon.fixture.root());
    drop(halt);
    assert_eq!(halted, "handshake_timeout", "halted");

    daemon.fixture.kill();
    assert!(
        daemon.fixture.connection_file().exists(),
        "a killed daemon withdraws nothing"
    );
    assert_eq!(
        unreachable_cause(daemon.fixture.root()),
        "dial_failed",
        "killed"
    );
}

/// The cause is its own Bind's: a Bind refused for its versions behind one that found no daemon names none. A gateway
/// that kept the cause of its latest open across Binds names `discovery_failed` twice.
#[test]
fn a_bind_refused_for_another_reason_logs_no_cause_of_an_earlier_one() {
    let root = private_dir();
    let mut unoffered = bind("b-2", "ws-alone");
    unoffered["bind"]["versions"] = json!([99]);
    let input = format!("{}\n{unoffered}\n", bind("b-1", "ws-alone"));
    let output = run(root.path(), &[], input.as_bytes());
    let [answers, log] =
        [output.stdout, output.stderr].map(|bytes| String::from_utf8(bytes).unwrap());
    let refusals = [
        r#"{"request_id":"b-1","refusal":"daemon_unreachable"}"#,
        r#"{"request_id":"b-2","refusal":"unsupported_version","versions":[1,2]}"#,
        "",
    ];
    assert_eq!(answers, refusals.join("\n"));
    let causes: Vec<Option<Value>> = answered(&log)
        .iter()
        .map(|note| note.get("cause").cloned())
        .collect();
    assert_eq!(causes, [Some(json!("discovery_failed")), None], "{log}");
}

/// Two Binds of one gateway that find no daemon for two reasons each log their own: the first under an empty data
/// root, where no publication stands, and the second, sent behind the first one's answer, beside a runtime directory
/// made meanwhile with a mode that discovery refuses. A gateway that kept the cause of its first failed open for
/// every later `daemon_unreachable` names `discovery_failed` twice.
#[test]
fn two_binds_of_one_gateway_that_find_no_daemon_each_log_their_own_cause() {
    let root = private_dir();
    let mut gateway = Process::start(root.path(), &[]);
    let unreachable = |id: &str| json!({"request_id": id, "refusal": "daemon_unreachable"});
    assert_eq!(
        gateway.exchange(&bind("b-1", "ws-alone")),
        unreachable("b-1")
    );
    // Each mode is set behind the creation, so the caller's umask decides neither.
    let managed = root.path().join("eidnara");
    for (directory, mode) in [(&managed, 0o700), (&managed.join("run"), 0o755)] {
        std::fs::create_dir(directory).expect("a directory");
        let mode = std::os::unix::fs::PermissionsExt::from_mode(mode);
        std::fs::set_permissions(directory, mode).expect("its mode");
    }
    assert_eq!(
        gateway.exchange(&bind("b-2", "ws-alone")),
        unreachable("b-2")
    );
    let (status, left, log) = gateway.finish();
    assert_eq!((status, left.len()), (0, 0), "{log}");
    let causes: Vec<[Value; 2]> = answered(&log)
        .iter()
        .map(|note| [note["request_id"].clone(), note["cause"].clone()])
        .collect();
    let own = [
        [json!("b-1"), json!("discovery_failed")],
        [json!("b-2"), json!("discovery_insecure")],
    ];
    assert_eq!(causes, own, "{log}");
}

/// I3: no word a caller sent but a request id reaches the log or an answer with the cause of a refusal. Nineteen
/// refused lines hold one marked word in every other place a caller writes: a value, a member no table lists, the
/// operation's name, a candidate, a line that is not UTF-8 and one too long to be read twice. The Bind behind them
/// holds it in its workspace, principal, session and directory and finds no daemon under a data root whose path holds
/// it. The log names each line's fault, read off the line by hand, and the Bind's cause, so it was not silent. A
/// decoder that named the member a line holds, or quoted its own error, fails.
#[test]
fn no_word_of_a_request_or_of_the_data_root_reaches_the_log_beside_a_cause() {
    let word = "heliotrope";
    let parent = private_dir();
    let root = parent.path().join(word);
    std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700)
        .create(&root)
        .expect("a data root");
    let bind_with = |member: &str, value: Value| {
        let mut line = bind("m", word);
        line["bind"][member] = value;
        line.to_string().into_bytes()
    };
    let find_with = |query: &str, member: &str, value: Value| {
        let mut line = find("m", word, query);
        line["find"][member] = value;
        line.to_string().into_bytes()
    };
    let candidates = |candidate: Value| find_with(word, "candidates", json!([candidate]));
    let mut unprincipled = bind("m", word);
    unprincipled["bind"]
        .as_object_mut()
        .unwrap()
        .remove("principal");
    let mut unknown_operation = find("m", word, word);
    unknown_operation[word] = unknown_operation["find"].take();
    unknown_operation.as_object_mut().unwrap().remove("find");
    let mut with_nul = bind("m", word);
    with_nul["bind"]["versions"] = json!([2]);
    with_nul["bind"]["principal"] = json!(format!("{word}\0"));
    let twice = format!(r#"{{"read":{{"request_id":"m","handle":"{word}","handle":"{word}"}}}}"#);
    #[rustfmt::skip]
    let rows = [
        (bind_with("versions", json!(word)), "wrong_type", Some("versions")),
        (unprincipled.to_string().into_bytes(), "missing_member", Some("principal")),
        (bind_with("sources", json!([format!("{word}-1")])), "out_of_range", Some("sources")),
        (bind_with("operations", json!([word, word])), "out_of_range", Some("operations")),
        (bind_with("directory", json!(word)), "out_of_range", Some("directory")),
        (bind_with(word, json!(1)), "unknown_member", None),
        (find_with(word, "limit", json!(word)), "wrong_type", Some("limit")),
        (find_with(word, "sources", json!({word: word})), "wrong_type", Some("sources")),
        (twice.into_bytes(), "repeated_member", Some("handle")),
        (read("m", word, word, u64::MAX).to_string().into_bytes(), "out_of_range", Some("revision")),
        (unknown_operation.to_string().into_bytes(), "no_operation", None),
        (json!([word]).to_string().into_bytes(), "no_operation", None),
        (candidates(json!({"source": word, "key": word, "revision": 1, "fields": [word]})), "out_of_range", Some("candidates")),
        (candidates(json!({"source": word, word: word})), "unknown_member", None),
        (candidates(json!({"source": "memory", "key": word, "revision": 1, "fields": [word]})), "not_served", Some("candidates")),
        (word.as_bytes().to_vec(), "not_json", None),
        ([word.as_bytes(), b"\xff"].concat(), "unread", None),
        (find_with(&word.repeat(7000), "limit", json!(word)), "wrong_type", None),
        (with_nul.to_string().into_bytes(), "out_of_range", Some("principal")),
    ];
    assert_eq!(rows.len(), 19);
    // The list, the bare word and the line that is not UTF-8 yield no request id.
    let unnamed = [11, 15, 16];
    let mut input = Vec::new();
    for (line, ..) in &rows {
        let holds = line
            .windows(word.len())
            .any(|bytes| bytes == word.as_bytes());
        assert!(holds, "{}", String::from_utf8_lossy(line));
        input.extend_from_slice(line);
        input.push(b'\n');
    }
    let mut unreachable = bind("b-1", word);
    unreachable["bind"]["principal"] = json!(word);
    unreachable["bind"]["host_session"] = json!(word);
    unreachable["bind"]["directory"] = json!(format!("/{word}"));
    input.extend_from_slice(unreachable.to_string().as_bytes());

    let output = run(&root, &[], &input);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let [answers, log] =
        [output.stdout, output.stderr].map(|bytes| String::from_utf8(bytes).unwrap());
    let refusals: String = (0..rows.len())
        .map(|row| match unnamed.contains(&row) {
            true => "{\"refusal\":\"malformed_request\"}\n",
            false => "{\"request_id\":\"m\",\"refusal\":\"malformed_request\"}\n",
        })
        .chain(["{\"request_id\":\"b-1\",\"refusal\":\"daemon_unreachable\"}\n"])
        .collect();
    assert_eq!(answers, refusals, "an answer is the refusal alone");
    assert!(!log.contains(word), "{log}");
    let mut faults: Vec<Value> = (log.lines())
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect();
    assert_eq!(faults.pop(), Some(json!({"event": "input_ended"})));
    let cause = faults.pop().expect("the Bind's line");
    assert_eq!(cause["cause"], "discovery_failed", "{cause}");
    assert_eq!(faults.len(), rows.len(), "{log}");
    for (row, ((line, what, member), note)) in rows.iter().zip(&faults).enumerate() {
        let mut fault = json!({"what": what});
        if let Some(member) = member {
            fault["member"] = json!(member);
        }
        // A fault in an entry of `candidates` names the list and the entry's place, and its member where a value of
        // the entry is out of its range: a count and two words of the contract, and no word of the request.
        match row {
            12 => fault = json!({"what": what, "member": "candidates", "entry": 0, "of": "source"}),
            13 => fault = json!({"what": what, "member": "candidates", "entry": 0}),
            _ => {}
        }
        let line = String::from_utf8_lossy(&line[..line.len().min(200)]);
        assert_eq!(note["fault"], fault, "{line}");
    }
}

/// Under a data root that is refused, as too long or as insecure, Bind answers `daemon_unreachable`, and the first line
/// of the log names the root and the cause. An accepted root, empty or with a runtime directory beneath it that is not
/// accepted, gets no such line. Nothing is written under any of them.
#[cfg(target_os = "linux")]
#[test]
fn a_process_under_a_refused_data_root_says_so_in_the_first_line_of_its_log() {
    let parent = tempfile::tempdir().expect("a parent of data roots");
    let long = parent.path().join("x".repeat(85));
    let shared = parent.path().join("shared");
    let empty = parent.path().join("empty");
    let beneath = parent.path().join("beneath");
    let run = beneath.join("eidnara").join("run");
    for (directory, mode) in [
        (&shared, 0o777),
        (&empty, 0o700),
        (&beneath, 0o700),
        (&beneath.join("eidnara"), 0o700),
        (&run, 0o755),
    ] {
        std::fs::create_dir(directory).expect("a directory");
        let mode = std::os::unix::fs::PermissionsExt::from_mode(mode);
        std::fs::set_permissions(directory, mode).expect("its mode");
    }
    let too_long = format!(
        "data directory {long:?} is {} bytes long; the daemon's setup socket allows at most 84 bytes",
        long.as_os_str().len()
    );
    let insecure = format!(
        "refusing insecure managed directory ancestor at {}: wrong type, owner, mode, or link count",
        shared.display()
    );
    for (root, cause) in [
        (&long, Some(too_long)),
        (&shared, Some(insecure)),
        (&beneath, None),
        (&empty, None),
    ] {
        let mut gateway = Process::start(root, &[]);
        assert_eq!(
            gateway.exchange(&bind("b-1", "ws-refused")),
            json!({"request_id": "b-1", "refusal": "daemon_unreachable"})
        );
        let (status, _, log) = gateway.finish();
        assert_eq!(status, 0, "{log}");
        match cause {
            Some(cause) => assert_eq!(
                log.lines().next(),
                Some(&*format!(
                    "eidnara-host gateway: refused data directory ({cause}), so Bind answers daemon_unreachable"
                ))
            ),
            None => assert!(!log.contains("data directory"), "{log}"),
        }
    }
    let entries = |path: &Path| std::fs::read_dir(path).expect("a directory").count();
    assert_eq!(
        [&shared, &empty, &beneath, &run].map(|directory| entries(directory)),
        [0, 0, 1, 0]
    );
    assert!(!long.exists());

    // The superuser opens a directory of mode 0000 all the same.
    if !rustix::process::geteuid().is_root() {
        let closed = parent.path().join("closed");
        let root = closed.join("data");
        std::fs::create_dir_all(&root).expect("a data root");
        let set = |mode| {
            let mode = std::os::unix::fs::PermissionsExt::from_mode(mode);
            std::fs::set_permissions(&closed, mode).expect("its mode");
        };
        set(0o000);
        let mut gateway = Process::start(&root, &[]);
        let answer = gateway.exchange(&bind("b-1", "ws-refused"));
        let (status, _, log) = gateway.finish();
        let left = std::fs::metadata(&closed).expect("metadata").permissions();
        set(0o700);
        assert_eq!(
            answer,
            json!({"request_id": "b-1", "refusal": "daemon_unreachable"})
        );
        assert_eq!(status, 0, "{log}");
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&left) & 0o7777, 0);
        assert_eq!(entries(&root), 0);
        let mut lines = log.lines();
        assert_eq!(
            lines.next(),
            Some(&*format!(
                "eidnara-host gateway: refused data directory (instance open_component failed for {}: \
                 Permission denied (os error 13)), so Bind answers daemon_unreachable",
                closed.display()
            ))
        );
        let refusal: Value =
            serde_json::from_str(lines.next().expect("the Bind's line")).expect("a JSON line");
        assert_eq!(refusal["cause"], "discovery_failed", "{log}");
    }
}

/// `gateway_serve` returns 3 if an input read or an output write fails, or its runtime does not start (or its log's
/// writer thread, which no test here makes fail). It reserves
/// status 1 for daemon loss during a request.
#[test]
fn a_process_that_cannot_read_its_input_or_write_its_output_exits_3() {
    let root = tempfile::tempdir().expect("a data root");
    let directory = std::fs::File::open(root.path()).expect("a directory, which no read reads");
    let output = gateway_command(root.path(), &[])
        .stdin(directory)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("eidnara-host gateway runs");
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("is a directory"), "{stderr}");

    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("a device whose every write fails");
    let mut child = gateway_command(root.path(), &[])
        .stdin(Stdio::piped())
        .stdout(full)
        .stderr(Stdio::piped())
        .spawn()
        .expect("eidnara-host gateway starts");
    let mut stdin = child.stdin.take().expect("standard input");
    let line = format!("{}\n", bind("b-1", "ws-full"));
    stdin.write_all(line.as_bytes()).expect("the Bind line");
    drop(stdin);
    let output = child.wait_with_output().expect("the process exits");
    assert_eq!(output.status.code(), Some(3), "{output:?}");

    // With six descriptors the runtime library panics inside its builder; that reads as a runtime that did not
    // start, and the seeding mode's status for it is 1. Each mode prints that reason as its one line, also the
    // serving mode with no data root: the notice of a missing data directory is a line of the log, which did not
    // start. The runtime library's panic text stands beside it. The shell unsets `HOME`, so a shell that exports one
    // into the cleared environment gives the row with no data root none.
    for (args, data_root, status) in [
        (&[][..], Some(root.path()), 3),
        (&[], None, 3),
        (
            &["--seed", &put("ws-starved", "n", "s")],
            Some(root.path()),
            1,
        ),
    ] {
        let output = Command::new("/bin/sh")
            .args([
                "-c",
                "unset HOME; ulimit -n 6; exec \"$0\" gateway \"$@\"",
                BIN,
            ])
            .args(args)
            .env_clear()
            .envs(data_root.map(|root| ("XDG_DATA_HOME", root)))
            .stdin(Stdio::null())
            .output()
            .expect("a shell runs eidnara-host gateway");
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        let own: Vec<&str> = stderr
            .lines()
            .filter(|line| line.starts_with("eidnara-host"))
            .collect();
        let reason = "eidnara-host gateway: tokio runtime construction failed";
        assert_eq!(own, [reason], "{stderr}");
        assert!(!stderr.contains("ws-starved"), "{stderr}");
        assert!(!stderr.contains("no data directory"), "{stderr}");
    }
    // C12: a lifecycle command builds its runtime outside the gateway's catch, so under the same limit `stop` ends
    // with the panic's status and its text on standard error, and answers no state of its own.
    let output = Command::new("/bin/sh")
        .args(["-c", "ulimit -n 6; exec \"$0\" stop", BIN])
        .env_clear()
        .env("XDG_DATA_HOME", root.path())
        .stdin(Stdio::null())
        .output()
        .expect("a shell runs eidnara-host stop");
    assert_eq!(output.status.code(), Some(101), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let in_the_runtime = stderr.contains("tokio-") && stderr.contains("Too many open files");
    assert!(stderr.contains("panicked") && in_the_runtime, "{stderr}");
}

/// CF3 in the library: the seeding gate takes a marker only in the managed directory that holds the connection
/// file of the daemon it writes to, and refuses before anything is sent; a marker of another data root, or one
/// above the managed directory, does not count. Behind the marker the latch refuses a publication it cannot read,
/// an absent one and one that does not decode, and one that names another directory's setup socket or the own one
/// under another spelling; a relative managed directory with its relative connection file passes it.
#[tokio::test]
async fn the_seeding_gate_takes_only_the_marker_of_the_daemons_own_data_root() {
    let (root, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let managed = root.path().join("eidnara");
    let runtime = managed.join(host_runtime::RUNTIME_DIR_NAME);
    std::os::unix::fs::DirBuilderExt::mode(std::fs::DirBuilder::new().recursive(true), 0o700)
        .create(&runtime)
        .unwrap();
    for directory in [&managed, root.path(), other.path()] {
        std::fs::write(directory.join("portable-seeding.marker"), b"").unwrap();
    }
    let connection_file = runtime.join(host_runtime::CONNECTION_FILE_NAME);
    let config = portable_gateway::GatewayConfig::new(&connection_file);
    let statement = portable_gateway::SeedLine::parse(&put("ws-gate", "n", "s")).unwrap();
    for unpaired in [other.path(), root.path()] {
        assert_eq!(
            statement.seed(&config, unpaired).await,
            Err(portable_gateway::SeedError::Rejected(
                "seeding_marker_absent".to_owned()
            ))
        );
    }
    let foreign = Err(portable_gateway::SeedError::Rejected(
        "seeding_publication_foreign".to_owned(),
    ));
    let publish = |file: &Path, bytes: &[u8]| {
        std::fs::write(file, bytes).unwrap();
        let owner_only = std::os::unix::fs::PermissionsExt::from_mode(0o600);
        std::fs::set_permissions(file, owner_only).unwrap();
    };
    let naming_at = |file: &Path, setup_socket: &Path| {
        let info = host_runtime::ConnectionInfo {
            setup_socket: setup_socket.to_str().unwrap().to_owned(),
            key: vec![7; host_runtime::KEY_LEN],
            daemon_id: [7; host_runtime::DAEMON_ID_LEN],
            pid: std::process::id(),
            daemon_ver: "eidnara-host/0.0.0".to_owned(),
            wire_digest: Some(host_runtime::wire_digest().to_owned()),
        };
        publish(file, &serde_json::to_vec(&info).unwrap());
    };
    let naming = |setup_socket: &Path| naming_at(&connection_file, setup_socket);
    assert_eq!(statement.seed(&config, &managed).await, foreign, "absent");
    // A refusal met ahead of the dial other than a failed connect keeps its own word: a directory that does not
    // resolve, with the marker in place and no publication, is `directory_unresolved`.
    let unresolved = json!({"workspace": "ws-gate", "directory": root.path().join("absent"),
        "existing_project": true, "write": {"put": {"name": "n", "memory": text("s")}}});
    let unresolved = portable_gateway::SeedLine::parse(&unresolved.to_string()).unwrap();
    assert_eq!(
        unresolved.seed(&config, &managed).await,
        Err(portable_gateway::SeedError::Refused(
            portable_contract::Refusal::DirectoryUnresolved
        ))
    );
    publish(&connection_file, b"{");
    assert_eq!(statement.seed(&config, &managed).await, foreign, "no JSON");
    naming(&other.path().join("setup.sock"));
    assert_eq!(
        statement.seed(&config, &managed).await,
        foreign,
        "another socket"
    );
    // The paired directory with a publication of its own passes the gate and meets no daemon there.
    naming(&runtime.join("setup.sock"));
    assert_eq!(
        statement.seed(&config, &managed).await,
        Err(portable_gateway::SeedError::Refused(
            portable_contract::Refusal::DaemonUnreachable
        ))
    );
    // Another spelling of the paired directory names another socket, also where a file stands at the socket's path:
    // the rule compares the paths as written and resolves neither through the file system.
    std::fs::write(runtime.join("setup.sock"), b"").unwrap();
    let climbing = runtime.join("..").join(host_runtime::RUNTIME_DIR_NAME);
    naming(&climbing.join("setup.sock"));
    host_runtime::read_connection_file(&connection_file).expect("discovery reads this spelling");
    assert_eq!(
        statement.seed(&config, &managed).await,
        foreign,
        "another spelling"
    );
    // C5: a relative managed directory with the matching relative connection file is the root's own too, since the
    // publication's absolute socket is compared with the one of the directory made absolute.
    let here = tempfile::tempdir_in(".").unwrap();
    let cwd = std::env::current_dir().unwrap();
    let relative = here.path().strip_prefix(cwd).unwrap().join("eidnara");
    assert!(relative.is_relative(), "{relative:?}");
    let relative_runtime = relative.join(host_runtime::RUNTIME_DIR_NAME);
    std::os::unix::fs::DirBuilderExt::mode(std::fs::DirBuilder::new().recursive(true), 0o700)
        .create(&relative_runtime)
        .unwrap();
    std::fs::write(relative.join("portable-seeding.marker"), b"").unwrap();
    let relative_file = relative_runtime.join(host_runtime::CONNECTION_FILE_NAME);
    naming_at(
        &relative_file,
        &std::path::absolute(&relative_runtime)
            .unwrap()
            .join("setup.sock"),
    );
    let config = portable_gateway::GatewayConfig::new(&relative_file);
    assert_eq!(
        statement.seed(&config, &relative).await,
        Err(portable_gateway::SeedError::Refused(
            portable_contract::Refusal::DaemonUnreachable
        ))
    );
}

/// No line says that no daemon runs beside one that does: under a daemon whose connection file others may read, cannot
/// be looked at or is gone, the statement is refused with the word alone. A killed daemon leaves its connection file, and
/// the statement is `daemon_unreachable`.
#[tokio::test]
async fn a_statement_refused_beside_a_connection_file_does_not_say_that_no_daemon_runs() {
    let mut daemon = Daemon::start().await;
    place_marker(&daemon);
    let publication = daemon.fixture.connection_file();
    let root = daemon.fixture.root().to_owned();
    let statement = put("ws-beside", "n", "s");
    let seed = || {
        let output = run(&root, &["--seed", &statement], b"");
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        String::from_utf8(output.stderr).expect("UTF-8")
    };
    let told = |mode| {
        let mode = std::os::unix::fs::PermissionsExt::from_mode(mode);
        std::fs::set_permissions(&publication, mode).expect("the publication's mode");
        seed()
    };
    let word = "eidnara-host gateway: seeding rejected (seeding_publication_foreign); nothing was written\n";
    assert_eq!(told(0o644), word);
    let runtime = publication.parent().expect("the runtime directory");
    let close = |mode| {
        let mode = std::os::unix::fs::PermissionsExt::from_mode(mode);
        std::fs::set_permissions(runtime, mode).expect("the runtime directory's mode");
    };
    if !rustix::process::geteuid().is_root() {
        close(0o000);
        let refused = seed();
        close(0o700);
        assert_eq!(refused, word, "closed");
    }
    let aside = root.join("aside");
    std::fs::rename(&publication, &aside).expect("the publication goes");
    let refused = seed();
    // A runtime directory that its group may write gives the launcher's look no state of the root to read.
    close(0o770);
    let unread = seed();
    close(0o700);
    std::fs::rename(&aside, &publication).expect("the publication is back");
    assert_eq!(refused, word, "gone");
    assert_eq!(unread, word, "gone, and the root's state unread");
    daemon.fixture.kill();
    let killed = told(0o600);
    assert!(killed.contains("daemon_unreachable"), "{killed}");
    assert_eq!(killed.lines().count(), 1, "{killed}");
}

/// CF3, C2: the latch's check and the dial read one publication. A publication of the marked root replaced behind
/// the marker, here by another daemon's, is the one the client's discovery reads: it names another setup socket,
/// so the statement is refused with `seeding_publication_foreign`, and neither daemon's store moves. Once the
/// marked root's own publication stands again, the same statement writes to its daemon.
#[tokio::test]
async fn a_publication_replaced_behind_the_latch_is_refused_and_written_to_neither_daemon() {
    let (marked, other) = (Daemon::start().await, Daemon::start().await);
    let managed = place_marker(&marked);
    let (tip, other_tip) = (marked.tip().await, other.tip().await);
    let publication = marked.fixture.connection_file();
    let own = std::fs::read(&publication).expect("the marked root's publication");
    let (from, to) = (other.fixture.connection_file(), publication.clone());
    let config =
        portable_gateway::GatewayConfig::new(&publication).with_behind_the_latch(move || {
            std::fs::copy(&from, &to).expect("the other daemon's publication replaces it");
        });
    let statement = portable_gateway::SeedLine::parse(&put("ws-swap", "n", "swapped")).unwrap();
    assert_eq!(
        statement.seed(&config, &managed).await,
        Err(portable_gateway::SeedError::Rejected(
            "seeding_publication_foreign".to_owned()
        ))
    );
    assert_eq!(other.tip().await, other_tip, "the other daemon was written");
    assert_eq!(marked.tip().await, tip, "the marked daemon was written");

    std::fs::write(&publication, own).expect("the marked root's publication again");
    let config = portable_gateway::GatewayConfig::new(&publication);
    let written = statement.seed(&config, &managed).await;
    assert_eq!(written.map(|written| written.revision), Ok(1));
    assert!(
        marked.tip().await > tip,
        "the marked daemon was not written"
    );
    assert_eq!(other.tip().await, other_tip, "the other daemon was written");
}

/// CF3, C2: the dial takes the publication the latch judged. The marked root's own publication is judged, and the
/// other daemon's replaces it behind that judgment, before the dial: the statement is written to the marked
/// daemon, and the other daemon's store does not move. A mode that read the publication again to dial would write
/// to the other daemon.
#[tokio::test]
async fn a_publication_replaced_behind_the_judgment_does_not_lead_the_dial() {
    let (marked, other) = (Daemon::start().await, Daemon::start().await);
    let managed = place_marker(&marked);
    let (tip, other_tip) = (marked.tip().await, other.tip().await);
    let publication = marked.fixture.connection_file();
    let own = std::fs::read(&publication).expect("the marked root's publication");
    let (from, to) = (other.fixture.connection_file(), publication.clone());
    let steps = std::sync::atomic::AtomicUsize::new(0);
    let config =
        portable_gateway::GatewayConfig::new(&publication).with_behind_the_latch(move || {
            // The second step runs behind the judgment.
            if steps.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 1 {
                std::fs::copy(&from, &to).expect("the other daemon's publication replaces it");
            }
        });
    let statement = portable_gateway::SeedLine::parse(&put("ws-swap", "n", "judged")).unwrap();
    let written = statement.seed(&config, &managed).await;
    // The positive control: the swap behind the judgment ran, so the file names the other daemon.
    let swapped = std::fs::read(&publication).expect("the publication after the statement");
    let theirs = std::fs::read(other.fixture.connection_file()).expect("the other publication");
    std::fs::write(&publication, own).expect("the marked root's publication again");
    assert!(
        swapped == theirs,
        "the publication was not swapped behind the judgment"
    );
    assert_eq!(written.map(|written| written.revision), Ok(1));
    assert!(
        marked.tip().await > tip,
        "the marked daemon was not written"
    );
    assert_eq!(other.tip().await, other_tip, "the other daemon was written");
}

/// CF3 in the library: a marker lets the mode write to its own data root alone, whatever the working directory. A
/// working directory that moves behind the marker leads the discovery of a relative connection file to an unmarked
/// root's daemon, and the statement is refused. So is one under an empty managed directory, where the working
/// directory holds a marker and a running daemon's publication. A child process runs the test, since the working
/// directory is the whole process's.
#[tokio::test]
async fn no_working_directory_leads_a_statement_past_the_latch() {
    const CHILD: &str = "EIDNARA_WORKING_DIRECTORY_TEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let name = "process::no_working_directory_leads_a_statement_past_the_latch";
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name])
            .env(CHILD, "1")
            .output()
            .expect("the child runs");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{stdout}");
        assert!(stdout.contains("1 passed"), "no test ran: {stdout}");
        return;
    }
    let (marked, unmarked) = (tempfile::tempdir().unwrap(), Daemon::start().await);
    let managed = Path::new("eidnara");
    std::fs::create_dir(marked.path().join(managed)).unwrap();
    std::fs::write(marked.path().join("eidnara/portable-seeding.marker"), b"").unwrap();
    std::env::set_current_dir(marked.path()).unwrap();
    let tip = unmarked.tip().await;
    let root = unmarked.fixture.root().to_owned();
    let config = portable_gateway::GatewayConfig::new("eidnara/run/connection.json");
    let moving = config
        .clone()
        .with_behind_the_latch(move || std::env::set_current_dir(&root).unwrap());
    let statement = portable_gateway::SeedLine::parse(&put("ws-moved", "n", "moved")).unwrap();
    let foreign = Err(portable_gateway::SeedError::Rejected(
        "seeding_publication_foreign".to_owned(),
    ));
    assert_eq!(statement.seed(&moving, managed).await, foreign);
    assert_eq!(unmarked.tip().await, tip, "the unmarked root was written");
    place_marker(&unmarked);
    let written = statement.seed(&config, managed).await;
    let revision = written.map(|written| written.revision);
    assert_eq!(
        revision,
        Ok(1),
        "the same statement under a marker of that root"
    );

    std::env::set_current_dir(managed).unwrap();
    let config = portable_gateway::GatewayConfig::new("run/connection.json");
    let unnamed = statement.seed(&config, Path::new("")).await;
    assert_eq!(unnamed, foreign, "an empty managed directory");
}

/// FP1, FP2: a gateway binds through the publication of its own data root alone. Under the first root's own
/// publication a Bind binds. The second daemon's publication then stands in its place, as a copy of a data root
/// holds the copied root's: it names another directory's setup socket, and a Bind under the first root answers
/// `daemon_unreachable`, though the second daemon runs and the publication would authenticate it. The same Bind tried
/// again in that process answers the same, the process's log is that of any refused Bind, and the library's seeding
/// function, which opens its route as a Bind does, is refused too. One gateway of the library, refused under the
/// copy, binds once the root's own publication stands again.
#[tokio::test]
async fn a_publication_of_another_data_root_binds_no_gateway() {
    let (own, other) = (Daemon::start().await, Daemon::start().await);
    let ran = |ids: &[&str]| -> [Vec<Value>; 2] {
        let input: String = ids
            .iter()
            .map(|id| format!("{}\n", bind(id, "ws-foreign")))
            .collect();
        let output = run(own.fixture.root(), &[], input.as_bytes());
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        [output.stdout, output.stderr].map(|printed| {
            let printed = String::from_utf8(printed).expect("UTF-8 output");
            let lines = printed.lines();
            lines
                .map(|line| serde_json::from_str(line).expect("a JSON line"))
                .collect()
        })
    };
    let [answers, _log] = ran(&["b-1"]);
    assert_eq!(answers.len(), 1, "one answer line: {answers:?}");
    handle_of(&answers[0], "b-1");

    let published =
        std::fs::read(own.fixture.connection_file()).expect("the root's own publication");
    std::fs::copy(
        other.fixture.connection_file(),
        own.fixture.connection_file(),
    )
    .expect("the other daemon's publication replaces the root's own");
    let activated = other.activated_connections().await;
    let [answers, mut log] = ran(&["b-1", "b-2"]);
    let refused = |id: &str| json!({"request_id": id, "refusal": "daemon_unreachable"});
    assert_eq!(
        answers,
        [refused("b-1"), refused("b-2")],
        "a gateway under one data root answered through another root's daemon"
    );
    // I3: the log holds what `serve` documents for a refused Bind, and no other line or member.
    for note in &mut log {
        let note = note.as_object_mut().expect("a JSON object");
        note.remove("duration_us");
        note.remove("wait_us");
    }
    let noted = |id: &str| {
        json!({"event": "answered", "request_id": id, "outcome": "daemon_unreachable",
            "cause": "discovery_failed"})
    };
    assert_eq!(
        log,
        [noted("b-1"), noted("b-2"), json!({"event": "input_ended"})],
        "the log of a Bind refused for its publication is not that of any refused Bind"
    );
    let request = super::bind_request("s-1", &[1], "ws-foreign", "p-1");
    assert_eq!(
        portable_gateway::seed(&own.config(), &request, &super::put("n", "s")).await,
        Err(portable_gateway::SeedError::Refused(
            portable_contract::Refusal::DaemonUnreachable
        )),
        "the seeding function under one data root wrote through another root's daemon"
    );
    assert_eq!(
        other.activated_connections().await,
        activated,
        "a refused Bind or seeding statement connected to the other root's daemon"
    );

    // Positive control: a plain connect accepts the copied publication and reaches the other daemon.
    let led = own.fixture.client().await;
    led.host_status()
        .await
        .expect("a status, which the daemon serves behind its count of the activation");
    assert_eq!(
        other.activated_connections().await,
        activated + 1,
        "the copied publication did not lead a plain connect to the other root's daemon"
    );

    // A gateway judges the publication that stands at each Bind: refused under the copy, the same gateway binds once
    // the root's own publication stands again, as it does when a daemon of the root's own starts.
    let mut gateway = own.gateway();
    assert_eq!(
        super::refusal_of(&gateway.bind(&request).await),
        portable_contract::Refusal::DaemonUnreachable
    );
    std::fs::write(own.fixture.connection_file(), published)
        .expect("the root's own publication again");
    super::handle_of(&gateway.bind(&request).await);
    gateway.close().await;
}

/// ID4: of the workspace's packages, the gateway crate and the daemon alone reach the internal client through
/// normal dependencies; the contract and the conformance crates do not.
#[test]
fn only_the_gateway_crate_and_the_daemon_depend_on_the_internal_client() {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--all-features",
        ])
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

/// The log's line of a found Find that carried `candidates` holds three counts and no text: `candidates`, the entries
/// that the request carried; `terms`, the terms that the build took from the query; and `results`, the results of the
/// answer. A Find that carried no such member has none of the three. Six Finds of a host's records that answer nothing
/// or something are told apart by them: a set that is empty, a query with no term, a query of one character, which is
/// no term of this build, a query that no record holds, a Find with no set, and one that finds two of its three
/// records. A log that counted nothing, that counted a set where none was sent, or that took the results from the set
/// fails here. (Prototype of the outside seat h521.)
#[tokio::test]
async fn the_log_of_a_found_find_counts_its_set_its_terms_and_its_results() {
    let daemon = Daemon::start().await;
    let mut process = started(&daemon, &[]).await;
    let mut both = bind("b-1", "ws-counts");
    both["bind"]["sources"] = json!(["memory", "host_records"]);
    let handle = handle_of(&process.exchange(&both), "b-1");
    let record = |key: &str, text: &str| json!({"source": "host_records", "key": key, "revision": 1, "fields": [text]});
    let three = json!([
        record("a", "lantern oil"),
        record("b", "a lantern"),
        record("c", "c")
    ]);
    let rows = [
        ("n-1", "lantern oil", Some(json!([])), 2, 0),
        ("n-2", "?!", Some(three.clone()), 0, 0),
        ("n-3", "c", Some(three.clone()), 0, 0),
        ("n-4", "harbour", Some(three.clone()), 1, 0),
        ("n-5", "lantern oil", None, 2, 0),
        ("n-6", "lantern oil", Some(three.clone()), 2, 2),
    ];
    for (id, query, set, _, results) in &rows {
        let mut line = find(id, &handle, query);
        line["find"]["sources"] = json!(["host_records"]);
        if let Some(set) = set {
            line["find"]["candidates"] = set.clone();
        }
        let answer = process.exchange(&line);
        let found = answer["results"].as_array().expect("a found answer");
        assert_eq!(found.len(), *results, "{answer}");
    }
    let (status, _, log) = process.finish();
    assert_eq!(status, 0, "{log}");
    let notes = answered(&log);
    assert_eq!(notes.len(), rows.len() + 1, "{log}");
    for ((id, _, set, terms, results), note) in rows.iter().zip(&notes[1..]) {
        assert_eq!(note["request_id"], *id, "{note}");
        assert_eq!(note["outcome"], "complete", "{note}");
        let counted = ["candidates", "terms", "results"].map(|member| note.get(member).cloned());
        let expected = match set {
            Some(set) => {
                let sent = set.as_array().expect("a list").len();
                [json!(sent), json!(terms), json!(results)].map(Some)
            }
            None => [None, None, None],
        };
        assert_eq!(counted, expected, "{note}");
    }
    for text in ["lantern", "harbour", "?!"] {
        assert!(!log.contains(text), "the log holds {text}: {log}");
    }
}
