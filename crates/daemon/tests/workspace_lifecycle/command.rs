//! The operator's command, `eidnara-host workspace erase-record`, as a process: its line on standard output, its line
//! on standard error and its status, on the fixture daemon and on a host of the test's own that answers as told.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use daemon::kernel_route_fixtures::route_identity;
use host_runtime::{
    BindOutcome, HealthReport, HostConfig, HostHandler, HostInit, InitError, ManifestSnapshot,
    RequestCtx, RequestOutcome, RouteHandle, RouteIdentity, RouteTarget, TargetKind,
};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use super::files::{commit, send, start};
use super::scene::*;
use super::support::data_files::rows_holding;
use super::support::direct_host::{Launch, request_json, wait_for_store};
use super::support::gateway_process::{ended, erase_command};

const DONE: &str = "eidnara-host workspace: the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites, or a page that an earlier build freed\n";
const PENDING: &str = "eidnara-host workspace: the memory's text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites, or a page that an earlier build freed\n";
const NO_MEMORY: &str = "eidnara-host workspace: no memory of that workspace or project has that key; nothing was written\n";

/// Runs the command for `key` in `workspace`: its status, the member `erase` it printed, `null` for none, and its
/// standard error.
fn erase_in(root: &Path, workspace: &[&str], key: &str) -> (i32, Value, String) {
    let args = [workspace, &["--key", key, "--operator", OPERATOR]].concat();
    let (status, stdout, stderr) = ended(erase_command(root, &args));
    (status, printed(&stdout), stderr)
}

/// The one line of `stdout` as JSON, `null` where there is none.
fn printed(stdout: &str) -> Value {
    let lines: Vec<&str> = stdout.lines().collect();
    match lines[..] {
        [] => Value::Null,
        [line] => serde_json::from_str(line).expect("a JSON line"),
        _ => panic!("more than one line: {stdout}"),
    }
}

fn applied(status: i32, erase: Value) -> (i32, Value, String) {
    let line = if status == 0 { DONE } else { PENDING };
    (status, erase, line.to_owned())
}

/// The commits of the Kernel store by the command's producer: the key, behind the daemon's own prefix of the project,
/// the actor and the cause of each.
fn commits(root: &Path) -> Vec<[String; 3]> {
    let store = kernel(root);
    let sql = "SELECT substr(operation_key, -70), actor, cause FROM commit_log WHERE producer = 'eidnara-host'";
    let mut statement = store.prepare(sql).unwrap();
    let rows = statement.query_map([], |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?]));
    rows.unwrap().map(Result::unwrap).collect()
}

/// LC1, LC3 and I2 by the command. The key of another workspace is refused in the words of a key never written, and
/// nothing is written. With a reader in flight the erase is applied and `pending`; the same command behind the reader
/// is `done`, and again on a third run, and the three runs made one commit. No file holds the text then. The operation
/// key is worked outside the crate by `sha256sum`: the label, then the key and the operator, each behind its length.
#[tokio::test]
async fn the_command_erases_one_record_once_and_is_pending_beside_a_reader() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start(&root);
    let project = unmapped_root("workspace-a");
    for (key, operation) in [
        ("first", insert("note-1", "first")),
        (
            "second",
            supersede("note-1", "note-2", 2, &prose("second", 12)),
        ),
    ] {
        let answer = send(&daemon, &project, commit(&project, key, vec![operation])).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    let texts = needles(&root, &["note-1", "note-2"]);
    let (ours, theirs) = (
        ["--workspace", "workspace-a"],
        ["--workspace", "workspace-b"],
    );
    let refused = (1, Value::Null, NO_MEMORY.to_owned());
    assert_eq!(erase_in(&root, &theirs, "note-2"), refused);
    assert_eq!(erase_in(&root, &ours, "never-written"), refused);
    assert_eq!(commits(&root), Vec::<[String; 3]>::new());
    assert_holds(&root, &texts, KERNEL_LOG);

    let reader = kernel(&root);
    reader.execute_batch("BEGIN").unwrap();
    let rows = "SELECT COUNT(*) FROM decisions";
    let held: i64 = reader.query_row(rows, [], |row| row.get(0)).unwrap();
    assert_eq!(held, 2);
    let pending = applied(1, pending("write_ahead_log"));
    assert_eq!(erase_in(&root, &ours, "note-2"), pending);
    assert_holds(&root, &texts, KERNEL_LOG);
    drop(reader);
    for _ in 0..2 {
        assert_eq!(erase_in(&root, &ours, "note-2"), applied(0, done()));
        assert_gone(&root, &texts);
    }
    let key = "erase-5fb0c80de8efbcd351c9009d1507afd179392d78e85adf93df9e3ccab27bbd52";
    let once = [key, "operator", "workspace_erase_record"].map(str::to_owned);
    assert_eq!(commits(&root), [once]);
    daemon.shutdown();
}

/// A record that two others were merged into is `done` with their ids in `joined`, and the status is 0.
#[tokio::test]
async fn a_done_erase_with_joined_records_exits_0() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start(&root);
    let project = unmapped_root("workspace-a");
    let merged = prose("merged", 12);
    let merge = |from: &str| supersede(from, "whole", 2, &merged);
    for (key, operations) in [
        ("write", vec![insert("one", "one"), insert("two", "two")]),
        ("merge", vec![merge("one"), merge("two")]),
    ] {
        let answer = send(&daemon, &project, commit(&project, key, operations)).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    let joined = json!({"state": "done", "joined": ["one", "two"]});
    let erased = erase_in(&root, &["--workspace", "workspace-a"], "whole");
    assert_eq!(erased, applied(0, joined));
    assert_eq!(payload(&root, "whole"), marker());
    assert_eq!(payload(&root, "one")["summary"], prose("one", 12));
    daemon.shutdown();
}

/// With `--directory` the directory alone names the project: a directory below a checkout's root names the project at
/// that root, with any workspace id, also where the project's memory is turned off. The home directory is refused as
/// Bind refuses it, and without `--directory` the same id names a workspace of its own.
#[tokio::test]
async fn a_directory_alone_names_the_project() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let checkout = std::fs::canonicalize(scratch.path())
        .unwrap()
        .join("checkout");
    let below = checkout.join("deep/below");
    for directory in [&below, &checkout.join(".git"), &checkout.join(".eidnara")] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let off = json!({"memory": {"enabled": false}}).to_string();
    std::fs::write(checkout.join(".eidnara/eidnara.jsonc"), off).unwrap();
    let daemon = start(&root);
    let request = commit(&checkout, "note", vec![insert("note", "note")]);
    let answer = send(&daemon, &checkout, request).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    let texts = needles(&root, &["note"]);

    let below = below.to_str().unwrap();
    let named = |home: &Path| {
        let mut command = erase_command(
            &root,
            &[
                "--workspace",
                "any id",
                "--directory",
                below,
                "--key",
                "note",
            ],
        );
        command.args(["--operator", OPERATOR]).env("HOME", home);
        let (status, stdout, stderr) = ended(command);
        (status, printed(&stdout), stderr)
    };
    let refused =
        "eidnara-host workspace: erase refused with directory_unresolved; nothing was written\n";
    let refused = (1, Value::Null, refused.to_owned());
    assert_eq!(
        named(&checkout),
        refused,
        "the checkout is the home directory"
    );
    let unmapped = erase_in(&root, &["--workspace", "any id"], "note");
    assert_eq!(unmapped, (1, Value::Null, NO_MEMORY.to_owned()));
    assert_eq!(named(scratch.path()), applied(0, done()));
    assert_gone(&root, &texts);
    daemon.shutdown();
}

/// What the daemon's capture writes: a statement and a correction whose sentence names the old value, each approved by
/// a statement record. Erased by the id of either revision, no row of the Kernel store holds the old value.
#[tokio::test]
async fn a_captured_statement_and_its_correction_are_erased_by_the_id_of_either() {
    const STATED: &str = "The staging deploy port is 4321zq.";
    const CORRECTED: &str = "The staging deploy port is 8765zq, not 4321zq.";
    for erased in [0, 1] {
        let state = tempfile::tempdir().expect("a state root");
        let root = std::fs::canonicalize(state.path()).expect("the root resolves");
        let home = tempfile::tempdir().expect("a config home");
        let tier = home.path().join("eidnara");
        std::fs::create_dir(&tier).unwrap();
        let model = json!({"history_summarizer": {"model": "test/model"}}).to_string();
        std::fs::write(tier.join("eidnara.jsonc"), model).unwrap();
        let daemon = Launch::at(root.clone()).config_home(home.path()).start();
        let project = unmapped_root("workspace-a");
        let client = daemon.client().await;
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let route = client.open_route(target, route_identity(&project, "pi", "typed"));
        let route = route.await.expect("a route opens");
        wait_for_store(&client, route, "typed").await;
        let call = async |method: &str, state: &str, mut body: Value| {
            body["method"] = json!(method);
            body["session_id"] = json!("typed");
            let answer = request_json(&client, route, body).await;
            assert_eq!(answer["state"], state, "{answer}");
            answer
        };
        for (id, text) in [("m-1", STATED), ("m-2", CORRECTED)] {
            let message = json!({"id": id, "role": "user", "text": text});
            call("memory.capture", "accepted", json!({"messages": [message]})).await;
            let work = call("memory.capture.next", "work", json!({})).await;
            let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
            let mut memory = json!({
                "category": "CONFIG_VALUES", "content": text, "quote": text,
                "speaker": "user", "lifetime": "lasting",
            });
            if text == CORRECTED {
                memory["replaces"] = prompt["existing_memories"][0]["id"].clone();
            }
            let message = &prompt["messages"][0]["id"];
            let decisions = json!([{"message_id": message, "memories": [memory]}]);
            let output = json!({"version": 1, "decisions": decisions}).to_string();
            let answer = json!({"lease": work["lease"], "model": work["model"], "output": output});
            call("memory.capture.submit", "processed", answer).await;
        }
        client.close().await.expect("the client closes");
        // The two revisions, oldest first: the second replaced the first.
        let ids: Vec<(String, Option<String>)> = {
            let store = kernel(&root);
            let sql = "SELECT object_id, superseded_by FROM object_registry
                       WHERE source_id = 'memory_capture' ORDER BY created_commit_seq";
            let mut statement = store.prepare(sql).unwrap();
            let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
            rows.unwrap().map(Result::unwrap).collect()
        };
        assert_eq!(ids.len(), 2, "{ids:?}");
        assert_eq!(ids[0].1.as_ref(), Some(&ids[1].0), "{ids:?}");
        assert!(
            payload(&root, &ids[1].0)["summary"]
                .to_string()
                .contains("4321zq")
        );
        let held = rows_holding(&kernel(&root), "4321zq");
        assert_eq!(
            held,
            [("decisions".to_owned(), 4)],
            "two memories, two statement records"
        );

        let workspace = ["--workspace", "workspace-a"];
        let answer = erase_in(&root, &workspace, &ids[erased].0);
        assert_eq!(answer, applied(0, done()));
        assert_eq!(rows_holding(&kernel(&root), "4321zq"), []);
        daemon.shutdown();
    }
}

/// The values of each run against a scripted host or none: every one holds the marked word, which no stream may hold.
const MARKED: [&str; 8] = [
    "--workspace",
    "zebrine-workspace",
    "--directory",
    "/zebrine-directory",
    "--key",
    "zebrine-key",
    "--operator",
    "zebrine-operator",
];

/// The arguments of [`MARKED`] with `value` in the place of the value of `name`, and without the directory.
fn marked<'a>(name: &str, value: &'a str) -> Vec<&'a str> {
    let pairs = MARKED
        .chunks(2)
        .filter(|pair| pair[0] != "--directory" || name == "--directory");
    let set = |pair: &'a [&'a str]| [pair[0], if pair[0] == name { value } else { pair[1] }];
    pairs.flat_map(set).collect()
}

/// A wrong argument is a usage error: status 2, no line on standard output, and the reason with the usage behind it on
/// standard error. The bounds themselves pass, and the run then ends for want of a daemon.
#[test]
fn a_wrong_argument_is_a_usage_error_with_no_value_repeated() {
    let root = tempfile::tempdir().expect("a data root");
    let run = |args: &[&str]| ended(erase_command(root.path(), args));
    // Each one byte past its bound, and within it in characters.
    let long = |count| format!("zebrine{}", "\u{e9}".repeat(count));
    let (long_operator, long_workspace) = (long(253), long(125));
    assert_eq!((long_operator.len(), long_workspace.len()), (513, 257));
    let blank = "--operator requires 1 to 512 bytes that are not all blank";
    let mut rows = vec![
        (marked("--operator", " \t"), blank),
        (marked("--operator", &long_operator), blank),
        (
            marked("--workspace", &long_workspace),
            "--workspace requires 1 to 256 bytes",
        ),
        (
            marked("--directory", "zebrine/below"),
            "--directory requires an absolute path",
        ),
        (marked("--key", ""), "--key requires a value"),
        (marked("--key", "--help"), "--key requires a value"),
        (
            vec!["--key", "zebrine", "--key", "zebrine"],
            "duplicate --key",
        ),
        (vec!["zebrine"], "unknown workspace argument"),
        (
            vec!["--reason", "zebrine"],
            "unknown workspace argument: --reason",
        ),
    ];
    for left_out in ["--workspace", "--key", "--operator"] {
        let mut args = marked("", "");
        let at = args.iter().position(|arg| *arg == left_out).unwrap();
        args.drain(at..at + 2);
        let reason = ["workspace erase-record requires", left_out].join(" ");
        rows.push((args, reason.leak()));
    }
    for (args, reason) in rows {
        let (status, stdout, stderr) = run(&args);
        assert_eq!((status, stdout.as_str()), (2, ""), "{args:?}: {stderr}");
        let said = format!("eidnara-host: {reason}\nusage: eidnara-host <command>\n");
        assert!(stderr.starts_with(&said), "{args:?}: {stderr}");
        assert!(!stderr.contains("zebrine"), "{args:?}: {stderr}");
    }
    for (name, value) in [
        ("--operator", "o".repeat(512)),
        ("--workspace", "w".repeat(256)),
    ] {
        let (status, _, stderr) = run(&marked(name, &value));
        let refused =
            "eidnara-host workspace: erase refused with daemon_unreachable; nothing was written\n";
        assert_eq!((status, stderr.as_str()), (1, refused), "{name}");
    }
}

/// A host in the daemon's place that answers each request with `answer` and keeps the requests.
#[derive(Clone)]
struct Scripted {
    answer: Arc<Mutex<Result<Value, &'static str>>>,
    requests: Arc<Mutex<Vec<Value>>>,
}

impl HostHandler for Scripted {
    fn manifests(&self) -> Vec<ManifestSnapshot> {
        vec![ManifestSnapshot {
            module_id: "context".to_owned(),
            module_version: "0.0.0".to_owned(),
            provides: vec![json!({
                "role": "tool_provider",
                "tools": [{"name": "scripted", "execution_mode": "pure", "schema": {"type": "object"}}],
                "identity_scope": ["session", "project"],
                "concurrency": "module_managed",
                "emits_push": false,
                "sub_supervises": false,
            })],
            control_ops: Vec::new(),
        }]
    }

    async fn initialize(&self, _init: HostInit) -> Result<(), InitError> {
        Ok(())
    }

    async fn activate(&self) -> Result<(), InitError> {
        Ok(())
    }

    async fn bind(&self, _: RouteHandle, _: RouteTarget, _: RouteIdentity) -> BindOutcome {
        BindOutcome::Accept
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        let request = serde_json::from_slice(&ctx.body).unwrap();
        self.requests.lock().unwrap().push(request);
        let answer = match &*self.answer.lock().unwrap() {
            Ok(answer) => answer.to_string(),
            Err(code) => return RequestOutcome::error(*code, "zebrine-key is not taken"),
        };
        let mut body = ctx.reserve_output(answer.len()).await.unwrap();
        body.extend_from_slice(answer.as_bytes()).unwrap();
        RequestOutcome::Response {
            body,
            binary: false,
        }
    }

    async fn route_gone(&self, _: RouteHandle) {}

    async fn health(&self) -> HealthReport {
        HealthReport::ok()
    }

    async fn shutdown(&self) {}
}

/// Each answer that a daemon can give, and each end ahead of the request, has its one line on standard error with the
/// status 1 and no line on standard output, and neither stream holds a value of the arguments, also where the text of an
/// error or a reason that is no word holds one. An applied erase is printed as the daemon sent it, with a cause and a
/// member that this build does not know. Each run sends one request, the one the ticket states; its digest is worked by
/// `sha256sum`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_end_without_a_line_says_whether_anything_was_written() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let nothing = |words: &str| format!("{words}; nothing was written");
    let unknown = |words: &str| {
        format!(
            "erase outcome unknown ({words}); the erase may be applied, so run the same command again"
        )
    };
    let check = |command, line: &str| {
        let (status, stdout, stderr) = ended(command);
        let line = format!("eidnara-host workspace: {line}\n");
        assert_eq!((status, stdout.as_str(), stderr), (1, "", line));
    };
    let args = marked("", "");
    check(
        erase_command(&root, &args),
        &nothing("erase refused with daemon_unreachable"),
    );
    check(
        erase_command(&root, &MARKED),
        &nothing("erase refused with directory_unresolved"),
    );
    let mut rootless = erase_command(&root, &args);
    rootless.env("XDG_DATA_HOME", "relative");
    check(rootless, &nothing("no data directory"));
    let open = root.join("open");
    std::fs::create_dir(&open).unwrap();
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).unwrap();
    let insecure = format!(
        "refusing insecure managed directory ancestor at {}: wrong type, owner, mode, or link count",
        open.display()
    );
    check(erase_command(&open, &args), &nothing(&insecure));

    let host = Scripted {
        answer: Arc::new(Mutex::new(Ok(Value::Null))),
        requests: Arc::default(),
    };
    let config = HostConfig {
        data_dir: Some(root.clone()),
        ..HostConfig::default()
    };
    let stop = CancellationToken::new();
    let running = tokio::spawn(host_runtime::run(host.clone(), config, stop.clone()));
    let publication = host_runtime::runtime_dir_path(Some(&root)).unwrap();
    let publication = publication.join(host_runtime::CONNECTION_FILE_NAME);
    let up = async {
        while host_runtime::Client::connect(&publication).await.is_err() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(20), up)
        .await
        .expect("the host answers");

    let state = |kind: &str, reason: &str| Ok(json!({"state": {"kind": kind, "reason": reason}}));
    let applied = json!({"state": {"kind": "available"}, "erase": done()});
    let none = json!({"state": {"kind": "available"}, "receipt": {"commit_seq": 7}});
    let receipt =
        json!({"state": {"kind": "invalid", "reason": "not_found"}, "receipt": {"commit_seq": 7}});
    let withheld = "unrecognized_answer: reason_withheld";
    for (answer, line) in [
        (
            state("invalid", "not_found"),
            nothing("no memory of that workspace or project has that key"),
        ),
        (
            Err("invalid_params"),
            "erase rejected (host.invalid_params); nothing was written; a daemon older than this command answers so".to_owned(),
        ),
        (state("invalid", "invalid_input"), nothing("erase rejected (invalid: invalid_input)")),
        (state("conflict", "zebrine key"), nothing("erase rejected (conflict: reason_withheld)")),
        (state("conflict", "not_found"), nothing("erase rejected (conflict: not_found)")),
        (Err("server_busy"), nothing("erase refused with host.server_busy")),
        (state("unavailable", "store_busy"), unknown("unavailable: store_busy")),
        (state("unavailable", "Zebrine: zebrine-key"), unknown("unavailable: reason_withheld")),
        (state("invalid", "internal"), unknown("invalid: internal")),
        (Ok(receipt), unknown("invalid: not_found")),
        (Err("handler_failed"), unknown("host.handler_failed: reason_withheld")),
        (state("stale", "lag"), unknown(withheld)),
        (Ok(none), unknown(withheld)),
    ] {
        println!("{answer:?}");
        *host.answer.lock().unwrap() = answer;
        host.requests.lock().unwrap().clear();
        check(erase_command(&root, &args), &line);
        assert_eq!(host.requests.lock().unwrap().len(), 1);
    }

    let later = json!({"state": "pending", "cause": "a_later_cause", "joined": ["one"], "more": 1});
    *host.answer.lock().unwrap() = Ok(json!({"state": {"kind": "available"}, "erase": later}));
    let (status, stdout, stderr) = ended(erase_command(&root, &args));
    let erase = (status, printed(&stdout), stderr);
    assert_eq!(erase, (1, later, PENDING.to_owned()));

    *host.answer.lock().unwrap() = Ok(applied);
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let output = erase_command(&root, &args).stdout(writer).output().unwrap();
    let line = "eidnara-host workspace: the erase was applied, and its line was not printed: broken pipe\n";
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!((output.status.code(), stderr.as_str()), (Some(1), line));

    // The last run of the table, and the two applied ones.
    let mut requests = std::mem::take(&mut *host.requests.lock().unwrap());
    assert_eq!(requests.len(), 3);
    let mut request = requests.remove(2);
    let bound = request.as_object_mut().unwrap();
    assert!(
        bound
            .remove("session_id")
            .is_some_and(|session| session.is_string())
    );
    let project = unmapped_root("zebrine-workspace");
    assert_eq!(bound.remove("project_root"), Some(json!(project)));
    assert_eq!(
        request,
        json!({
            "method": "kernel.commit",
            "intent": {
                "producer": "eidnara-host",
                "operation_key": "erase-7037babbcfc714f282ffd0b49af819b20405c63d229a02c128a0bddbfc7c9dc2",
                "request_digest": "6f8c50ef5e01dadeb7b44f06f43f6959e6699c7cf6333819ce1ec53e09c165dc",
                "actor": "operator",
                "cause": "workspace_erase_record",
            },
            "tokens": [],
            "operations": [{
                "op": "erase_decision",
                "object_id": "zebrine-key",
                "operator_id": "zebrine-operator",
            }],
            "source_kind": "assistant",
        })
    );
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}
