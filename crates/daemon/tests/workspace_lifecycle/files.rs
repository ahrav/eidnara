//! LC1 on the fixture daemon: the Kernel store's file and its log. The last test erases nothing: on the daemon in the
//! test's process it holds in which directory of the data home the memory and a session's history stand.

use std::path::Path;

use daemon::kernel_route_fixtures::commit_request;
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::route::write;
use super::scene::*;
use super::support::data_files::holding;
use super::support::direct_host::{FixtureProcess, Launch, request_json, wait_for_store};
use super::support::kernel_daemon::{self, KernelDaemon, StartOptions, state_kind};

const SESSION: &str = "operator";

/// The fixture daemon on `root`; its log stands under the root, where a scan reads it.
pub fn start(root: &Path) -> FixtureProcess {
    let log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("daemon.log"))
        .expect("the daemon's log");
    Launch::at(root.to_owned()).stderr(log.into()).start()
}

/// [`send_as`] over a route that names no principal.
pub async fn send(daemon: &FixtureProcess, project: &Path, request: Value) -> Value {
    send_as(daemon, project, None, request).await
}

/// Sends `request` over a route of its own at `project`, which names `principal` where there is one and which the client
/// opens and closes.
pub async fn send_as(
    daemon: &FixtureProcess,
    project: &Path,
    principal: Option<&str>,
    request: Value,
) -> Value {
    let client = daemon.client().await;
    let target = host_runtime::RouteTarget {
        module_id: "context".to_owned(),
        kind: host_runtime::TargetKind::ToolProvider,
    };
    let mut identity = daemon::kernel_route_fixtures::route_identity(project, "cli", SESSION);
    identity.principal = principal.map(str::to_owned);
    let route = client.open_route(target, identity).await;
    let route = route.expect("a route opens");
    wait_for_store(&client, route, SESSION).await;
    let answer = request_json(&client, route, request).await;
    client.close_route(route).await.expect("the route closes");
    answer
}

pub fn commit(project: &Path, key: &str, operations: Vec<Value>) -> Value {
    commit_request(project, SESSION, key, operations, vec![])
}

/// Three revisions, one of them on overflow pages. The rows behind them split the table's root while it holds the
/// text. The text stands in the store's file and in its log. While a reader holds an earlier snapshot the erase answers `pending`, the
/// text still in a file; the daemon is then killed ahead of any checkpoint, and the repeat on the next one empties
/// the log and answers `done`.
#[tokio::test]
async fn an_erase_leaves_no_file_with_the_text_of_any_revision() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let project = unmapped_root("workspace-a");
    let mut daemon = start(&root);
    let after = (0..40).map(|row| insert(&format!("after-{row}"), &format!("after{row}x")));
    for (key, operations) in [
        ("first", vec![insert("note-1", "first")]),
        (
            "second",
            vec![supersede("note-1", "note-2", 2, &prose("second", 1_800))],
        ),
        (
            "third",
            vec![supersede("note-2", "note-3", 3, &prose("third", 30))],
        ),
        ("after", after.collect()),
    ] {
        let answer = send(&daemon, &project, commit(&project, key, operations)).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    let texts = needles(&root, &["note-1", "note-2", "note-3"]);
    let neighbour = needles(&root, &["after-7"]);
    assert_holds(&root, &texts, KERNEL_LOG);
    // The test's own connection moves the log into the file, and then holds a snapshot of the log's end.
    let reader = rusqlite::Connection::open(root.join(KERNEL_STORE)).expect("a second reader");
    let moved = |row: &rusqlite::Row<'_>| Ok((row.get::<_, i64>(1)?, row.get::<_, i64>(2)?));
    let moved = reader.query_row("PRAGMA wal_checkpoint(PASSIVE)", [], moved);
    assert!(moved.is_ok_and(|(log, moved)| log > 0 && log == moved));
    assert_holds(&root, &texts, KERNEL_STORE);
    reader.execute_batch("BEGIN").expect("a snapshot");
    let commits = "SELECT COUNT(*) FROM commit_log";
    let commits = |row: &rusqlite::Connection| row.query_row(commits, [], |row| row.get(0));
    let before: i64 = commits(&reader).expect("the snapshot's commits");

    let request = commit(&project, "erase", vec![erase("note-2")]);
    let held_back = send(&daemon, &project, request.clone()).await;
    assert_eq!(erased(&held_back), &pending("write_ahead_log"));
    assert_eq!(held_back["receipt"]["replayed"], false);
    assert_eq!(held_back["tokens"][0]["object_id"], "note-3");
    for note in ["note-1", "note-2", "note-3"] {
        assert_eq!(payload(&root, note), marker());
    }
    assert_holds(&root, &texts, KERNEL_STORE);

    // The reader goes first: the last connection to close would empty the log.
    drop(reader);
    daemon.kill();
    assert_holds(&root, &texts, KERNEL_STORE);
    let daemon = start(&root);
    let answer = send(&daemon, &project, request).await;
    assert_eq!(erased(&answer), &done());
    assert_eq!(
        answer["receipt"],
        json!({"commit_seq": held_back["receipt"]["commit_seq"], "replayed": true})
    );
    assert_eq!(answer["tokens"], held_back["tokens"]);
    assert_eq!(commits(&kernel(&root)), Ok(before + 1));
    assert!(std::fs::metadata(root.join(KERNEL_LOG)).is_ok_and(|log| log.len() == 0));
    assert_gone(&root, &texts);
    assert_holds(&root, &neighbour, KERNEL_STORE);
    daemon.shutdown();
}

/// In a standard installation the memory of each of two projects and what a user typed in a session stand in files of
/// `eidnara/context`, and in no other file of the data home. It rejects a store that lies elsewhere, and a file beside
/// that directory that takes one of the texts.
#[tokio::test]
async fn the_memory_and_the_history_stand_in_the_context_directory_alone() {
    let settings = tempfile::tempdir().unwrap();
    std::fs::create_dir(settings.path().join("eidnara")).unwrap();
    let summarizer = json!({"history_summarizer": {"model": "fixture/m"}});
    let file = settings.path().join("eidnara/eidnara.jsonc");
    std::fs::write(file, summarizer.to_string()).unwrap();
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "opencode".to_owned(),
        config_home: Some(settings.path().to_owned()),
        ..StartOptions::default()
    })
    .await;
    write(&daemon, "ours", vec![insert("ours-1", "ours")]).await;
    let session = kernel_daemon::SESSION;
    let another = tempfile::tempdir().unwrap();
    let route = daemon.bind_root(8, another.path()).await;
    let theirs = vec![insert("theirs-1", "theirs")];
    let theirs = commit_request(another.path(), session, "theirs", theirs, vec![]);
    let answer = daemon.call_on(route, theirs).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    let typed = prose("typed", 12);
    let pass = json!({
        "method": "transform", "kind": "transform", "boundary": null, "base_revision": "base-1",
        "session_id": session, "serializer_profile": "opencode-aisdk", "render_config": "cfg0",
        "tool_present": true,
        "native_messages": [{
            "info": {"id": "msg-1", "sessionID": session, "role": "user", "time": {"created": 1}},
            "parts": [{"id": "part-1", "type": "text", "text": typed}],
        }],
    });
    let served = daemon.call(pass).await;
    assert_eq!(served["committed"], true, "{served}");

    let texts = [&*prose("ours", 12), &*prose("theirs", 12), &*typed];
    for (text, files) in texts.iter().zip(holding(daemon.data_home(), &texts)) {
        assert!(!files.is_empty(), "{text}");
        let in_context = |file: &String| file.starts_with("eidnara/context/");
        assert!(files.iter().all(in_context), "{text}: {files:?}");
    }
}
