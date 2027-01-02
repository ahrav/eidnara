//! No file under the data root holds a word of an erased memory once the erase answers `done`, whichever road brought it
//! there: what is stored of each session of the project, open or ended, and the message that waits to become a memory. A
//! note is not among them.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::commit_request;
use host_runtime::RouteHandle;
use memory_store::StoredHistorySegment;
use rusqlite::Connection;
use serde_json::{Value, json};

use super::delete::{MEMORY_STORE, bind_as, capture, delete};
use super::export::{CAPTURED, WAITING};
use super::route::{write, write_within};
use super::scene::*;
use super::support::applied::applied_messages;
use super::support::data_files::scan;
use super::support::direct_host::write_summarizer_user_tier;
use super::support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};

/// The one word of [`CAPTURED`] that no other text of the daemon holds.
const NEEDLE: &str = "4321zq";
const MARKER: &str = "[redacted:operator]";
/// It quotes [`CAPTURED`] without its first word, inside a longer sentence.
const SUMMARY: &str =
    "Asked for the port, the user said that staging deploy port is 4321zq, and it stays so.";

async fn start_on(data: tempfile::TempDir) -> KernelDaemon {
    let config_home = write_summarizer_user_tier(data.path());
    KernelDaemon::start_with(StartOptions {
        data: Some(data),
        config_home: Some(config_home),
        harness: "pi".to_owned(),
        ..StartOptions::default()
    })
    .await
}

async fn start() -> KernelDaemon {
    start_on(tempfile::tempdir().unwrap()).await
}

/// A turn of Pi's session `session` over three messages, of which the first two say [`CAPTURED`] where `says` is set.
/// Another `config` has the turn build its context anew.
fn turn(session: &str, config: &str, says: bool) -> Value {
    let said = if says { CAPTURED } else { "Which port?" };
    let answered = [json!({"type": "text", "text": format!("Noted: {said}")})];
    let usage = json!({"input": 1, "output": 1, "cacheRead": 0, "cacheWrite": 0, "totalTokens": 2,
        "cost": {"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0, "total": 0}});
    let at = 1_700_000_000_000_u64;
    let messages = [
        (
            "m1",
            Value::Null,
            json!({"role": "user", "content": said, "timestamp": at}),
        ),
        (
            "m2",
            json!("m1"),
            json!({"role": "assistant", "content": answered, "api": "a", "provider": "p",
            "model": "m", "usage": usage, "stopReason": "stop", "timestamp": at}),
        ),
        (
            "m3",
            json!("m2"),
            json!({"role": "user", "content": "And now?", "timestamp": at}),
        ),
    ];
    let rows = messages.map(|(id, parent, message)| {
        json!({"type": "message", "id": id, "parentId": parent, "message": message})
    });
    json!({
        "method": "transform", "kind": "transform", "boundary": null, "base_revision": config,
        "serializer_profile": "pi", "session_id": session, "render_config": config,
        "tool_present": true, "native_messages": rows,
    })
}

/// What the model is sent at a `turn`: the harness's own messages that the answer keeps, and what it puts beside them.
async fn sent(daemon: &KernelDaemon, route: RouteHandle, turn: Value) -> String {
    let answer = daemon.call_on(route, turn.clone()).await;
    assert_eq!(answer["committed"], true, "{answer}");
    let rows = turn["native_messages"].as_array().unwrap().iter();
    let messages: Vec<_> = rows.map(|row| json!({"ck": row})).collect();
    let request = json!({"base_revision": turn["base_revision"], "messages": messages});
    json!(applied_messages(&request, &answer)).to_string()
}

/// Captures [`CAPTURED`] as a memory of the project and answers its id.
async fn captured(daemon: &KernelDaemon) -> String {
    let memory = daemon.memory_store().unwrap();
    let job = capture(daemon, "said", CAPTURED).await;
    let rule = json!({"category": "CONFIG_VALUES", "content": format!("User stated: {CAPTURED}"), "quote": CAPTURED, "speaker": "user"});
    let plan = json!({"version": 3, "model": "test/model", "existing": [], "memories": [rule]});
    let project = daemon.project_digest();
    let row = memory.capture_row_for_test(&project, &job);
    let frozen = memory.prepare_memory_capture(row, &plan.to_string());
    assert!(frozen.unwrap().is_some());
    let next = json!({"method": "memory.capture.next", "session_id": SESSION});
    assert_eq!(daemon.call(next).await["completed"], 1);
    let sql = "SELECT object_id FROM object_registry WHERE source_id='memory_capture'";
    (kernel(daemon.data_home()).query_row(sql, [], |row| row.get(0))).unwrap()
}

/// Folds the first two messages of `session` under `summary`, as the summarizer publishes it.
fn fold(daemon: &KernelDaemon, session: &str, summary: &str) {
    let segment = StoredHistorySegment {
        sequence: 1,
        start_message: 1,
        end_message: 2,
        start_message_id: "m1#0".to_owned(),
        end_message_id: "m2#0".to_owned(),
        title: "The port".to_owned(),
        content: summary.to_owned(),
        p1: Some(summary.to_owned()),
        ..StoredHistorySegment::default()
    };
    let memory = daemon.memory_store().unwrap();
    memory.append_history_segments(session, &[segment]).unwrap();
}

/// The places of the data root that hold [`NEEDLE`].
fn places(root: &Path) -> Vec<String> {
    scan(root, NEEDLE, &[CAPTURED])
}

/// Leaves a page in each store that holds [`NEEDLE`] and that is in no use, as a build without `secure_delete` freed it.
fn free_a_page(root: &Path) {
    for file in [KERNEL_STORE, MEMORY_STORE] {
        let freed = format!(
            "PRAGMA secure_delete=OFF; CREATE TABLE earlier(said);
             INSERT INTO earlier SELECT '{NEEDLE} ' || hex(zeroblob(2000)) FROM json_each('[1,2,3,4,5,6,7,8,9]');
             DROP TABLE earlier; PRAGMA wal_checkpoint(TRUNCATE)"
        );
        let store = Connection::open(root.join(file)).unwrap();
        store.execute_batch(&freed).unwrap();
        let bytes = std::fs::read(root.join(file)).unwrap();
        assert!(
            bytes
                .windows(NEEDLE.len())
                .any(|held| held == NEEDLE.as_bytes())
        );
    }
}

/// The places of the Memory Store's cells that hold [`NEEDLE`].
fn cells(root: &Path) -> BTreeSet<String> {
    let places = scan(root, NEEDLE, &[CAPTURED]).into_iter();
    let of_memory = places.filter_map(|place| {
        let place = place.strip_prefix(MEMORY_STORE)?.strip_prefix(": cell ")?;
        Some(place.split(':').next()?.to_owned())
    });
    of_memory.collect()
}

fn memory_store(root: &Path) -> Connection {
    Connection::open(root.join(MEMORY_STORE)).unwrap()
}

/// What the Memory Store holds of each session of `sessions`, and of its messages that wait.
fn stored(root: &Path, sessions: &[&str]) -> Vec<String> {
    let store = memory_store(root);
    let mut rows = Vec::new();
    for sql in [
        "SELECT row_version || core_state || meta FROM cache_state WHERE session_id=?1",
        "SELECT title || content || p1 FROM history_segments WHERE session_id=?1",
        "SELECT block_id || CAST(source_bytes AS TEXT) FROM tags WHERE session_id=?1",
        "SELECT message_id || text || coalesce(last_error, '-') FROM memory_capture_jobs WHERE session_id=?1",
    ] {
        for session in sessions {
            let mut read = store.prepare(sql).unwrap();
            let read = read
                .query_map([session], |row| row.get::<_, String>(0))
                .unwrap();
            rows.extend(read.map(Result::unwrap));
        }
    }
    rows.sort();
    rows
}

/// A session typed the memory, was served it and has a summary that quotes it; another was served it and ended; and a
/// message that says it again waits; and an earlier build freed a page of each store that says it. Behind the erase's `done` no file holds the word, also with no pass of the daemon's
/// maintenance. The summary keeps its other words, the message beside the one that waited still waits, and the next turn
/// sends the model the marker. Rejects an erase that leaves one of the places, each of which the scan found ahead of
/// it, one that drops the summary, and one that takes every message that waits.
#[tokio::test]
async fn behind_done_no_file_holds_a_word_of_an_erased_memory() {
    let daemon = start().await;
    let open = bind_as(&daemon, 8, daemon.project(), "pi", "open", None).await;
    sent(&daemon, open, turn("open", "one", true)).await;
    let rule = captured(&daemon).await;
    fold(&daemon, "open", SUMMARY);
    let ahead = sent(&daemon, open, turn("open", "two", true)).await;
    assert!(
        ahead.contains(SUMMARY) && ahead.contains(&format!("{rule}: User stated")),
        "{ahead}"
    );
    let ended = bind_as(&daemon, 9, daemon.project(), "pi", "ended", None).await;
    assert!(
        sent(&daemon, ended, turn("ended", "one", false))
            .await
            .contains(NEEDLE)
    );
    capture(&daemon, "again", &format!("Once more: {CAPTURED}")).await;
    capture(&daemon, "other", WAITING).await;
    // The next daemon knows the ended session by its rows alone.
    let data = daemon.shutdown_keeping_data().await;
    free_a_page(data.path());
    let daemon = start_on(data).await;
    let root = daemon.data_home();
    let open = bind_as(&daemon, 8, daemon.project(), "pi", "open", None).await;
    let ahead = [
        "cache_state.core_state",
        "history_segments.content",
        "history_segments.p1",
        "memory_capture_jobs.text",
        "tags.source_bytes",
    ];
    assert_eq!(cells(root), BTreeSet::from(ahead.map(str::to_owned)));

    let erased = write(&daemon, "erase", vec![erase(&rule)]).await;
    assert_eq!(erased["erase"], done());
    assert_eq!(places(root), [""; 0]);
    let behind = sent(&daemon, open, turn("open", "two", true)).await;
    let summary = SUMMARY.replace("staging deploy port is 4321zq", MARKER);
    assert!(
        behind.contains(&summary) && !behind.contains(NEEDLE),
        "{behind}"
    );
    // The harness offers the same message again.
    capture(&daemon, "again", &format!("Once more: {CAPTURED}")).await;
    daemon
        .memory_store()
        .unwrap()
        .truncate_write_ahead_log()
        .unwrap();
    assert_eq!(places(root), [""; 0]);
    let waits = "SELECT group_concat(message_id) FROM memory_capture_jobs
                 WHERE message_id IN ('again','other') AND commit_seq IS NULL AND abandoned_at_ms IS NULL";
    let waits = memory_store(root).query_row(waits, [], |row| row.get::<_, String>(0));
    assert_eq!(waits.as_deref(), Ok("other"));
    let status = json!({"method": "memory.capture.status", "session_id": SESSION});
    assert_eq!(daemon.call(status).await["failed"], 0);
}

/// A message that says something else waits with a plan that quotes the memory: the erase takes the plan, and the message is
/// read anew. A memory that is one word, which each plan has for a name of its own members, takes none. While an erase owes a search to a queue, none of the queue's messages becomes a memory, and behind that it
/// does. Rejects an erase that leaves the plan, one that drops the message, and a publication that outruns the search.
#[tokio::test]
async fn a_plan_that_quotes_the_memory_goes_and_its_message_waits() {
    let daemon = start().await;
    let (root, memory) = (daemon.data_home(), daemon.memory_store().unwrap());
    let rule = captured(&daemon).await;
    let job = capture(&daemon, "moves", WAITING).await;
    let plan = |existing: Value| {
        let stated = json!({"category": "CONFIG_VALUES", "content": format!("User stated: {WAITING}"), "quote": WAITING, "speaker": "user"});
        let plan = json!({"version": 3, "model": "test/model", "existing": existing, "memories": [stated]});
        let project = daemon.project_digest();
        let row = memory.capture_row_for_test(&project, &job);
        memory
            .prepare_memory_capture(row, &plan.to_string())
            .unwrap();
    };
    plan(json!([{"id": rule, "content": CAPTURED}]));
    assert!(cells(root).contains("memory_capture_jobs.prepared_json"));
    let erased = write(&daemon, "erase", vec![erase(&rule)]).await;
    assert_eq!(erased["erase"], done());
    assert_eq!(places(root), [""; 0]);

    plan(json!([]));
    let act = memory_store::memory_capture::OperatorAct::Erase {
        texts: r#"["version"]"#,
    };
    let soon = || Instant::now() + Duration::from_secs(20);
    let queue = daemon.project_digest();
    (memory.abandon_captures_of_project(&queue, act, 1, soon(), &|| false)).unwrap();
    assert!(cells(root).is_empty());
    let plans = "SELECT count(prepared_json) FROM memory_capture_jobs";
    let plans = memory_store(root).query_row(plans, [], |row| row.get(0));
    assert_eq!(plans, Ok(1));
    let owed = memory_store::erase_cut::OwedCut {
        root: daemon.project().display().to_string(),
        queue: daemon.project_digest(),
        record: rule,
        texts: json!(["An unrelated text of four words."]).to_string(),
    };
    // The daemon's own maintenance pays it behind this pass alone.
    let at_work = memory.begin_pass(daemon.project());
    memory
        .owe_cuts(std::slice::from_ref(&owed), soon())
        .unwrap();
    let completed = async || {
        let next = json!({"method": "memory.capture.next", "session_id": SESSION});
        daemon.call(next).await["completed"].clone()
    };
    // The message that the rule came from is one.
    assert_eq!(completed().await, 1);
    memory.settle_cuts(&[owed], true, soon()).unwrap();
    drop(at_work);
    assert_eq!(completed().await, 2);
}

/// The words of an erased memory stand in a session and in a waiting message of another project, and for a memory that is
/// kept for one person in those of another person and in one that names nobody. They are those sessions' own: the erase
/// changes no byte of them, and takes its own session's. Rejects a cut over every session of the store, one over every
/// session of the project for one person's memory, and one that passes that person's own by.
#[tokio::test]
async fn an_erase_leaves_the_words_of_another_project_and_of_another_person() {
    let daemon = start().await;
    let (root, project) = (daemon.data_home(), daemon.project());
    let elsewhere = root.join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    let mut served = Vec::new();
    for (channel, session, at, person) in [
        (8, "hers", project, Some("alice")),
        (9, "his", project, Some("bob")),
        (10, "nobodys", project, None),
        (11, "theirs", &*elsewhere, None),
    ] {
        let route = bind_as(&daemon, channel, at, "pi", session, person).await;
        served.push((route, session));
    }
    let mut hers = insert("hers", "hers");
    hers["spec"]["payload"] = json!({"summary": CAPTURED, "rationale": ""});
    let mut shared = hers.clone();
    hers["spec"]["principal_only"] = json!(true);
    (shared["spec"]["object_id"], shared["spec"]["decision_id"]) =
        (json!("shared"), json!("shared"));
    for (operation, key) in [(hers, "hers"), (shared, "shared")] {
        let request = commit_request(project, "hers", key, vec![operation], vec![]);
        let answer = daemon.call_on(served[0].0, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    for (route, session) in &served {
        sent(&daemon, *route, turn(session, "one", true)).await;
        fold(&daemon, session, SUMMARY);
        sent(&daemon, *route, turn(session, "two", true)).await;
        let message = json!({"id": "waits", "role": "user", "text": CAPTURED});
        let offered =
            json!({"method": "memory.capture", "session_id": session, "messages": [message]});
        assert_eq!(daemon.call_on(*route, offered).await["state"], "accepted");
    }
    let waiting = "SELECT count(DISTINCT session_id) FROM memory_capture_jobs WHERE text=?1";
    let waiting = memory_store(root).query_row(waiting, [CAPTURED], |row| row.get(0));
    assert_eq!(waiting, Ok(4));
    for (key, mine, others) in [
        ("hers", &["hers"][..], &["his", "nobodys", "theirs"][..]),
        ("shared", &["his", "nobodys"], &["theirs"]),
    ] {
        let holds = |sessions: &[&str]| stored(root, sessions).concat().contains(NEEDLE);
        let before = stored(root, others);
        assert!(
            holds(mine) && others.iter().all(|one| holds(&[one])),
            "{key}"
        );
        let request = commit_request(
            project,
            "hers",
            &format!("erase-{key}"),
            vec![erase(key)],
            vec![],
        );
        let answer = daemon.call_on(served[0].0, request).await;
        assert_eq!(answer["erase"], done(), "{key}");
        assert!(!holds(mine), "{key}: {:#?}", stored(root, mine));
        assert_eq!(stored(root, others), before, "{key}");
    }
}

/// A project's delete does for all of its memories what an erase does for one: behind its `done` no file holds the word of
/// either memory, one of the project and one that is kept for one person, and each open session keeps its other words. The
/// person's memory is cut out of that person's sessions alone, and no session of another project changes. Beside a turn at
/// work the delete is `pending`. Where an earlier release took one of them, the repeat is `done` and says that no session was
/// searched for it. Rejects a delete that leaves the sessions as they are, one that waits for no turn, and one that cuts
/// every text out of every session.
#[tokio::test]
async fn behind_a_deletes_done_no_session_holds_a_word_of_its_memories() {
    let daemon = start().await;
    let (root, project) = (daemon.data_home(), daemon.project());
    let elsewhere = root.join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    const HERS: &str = "My staging password hint is 8765qx.";
    let mut routes = Vec::new();
    for (channel, session, at, person) in [
        (8, "hers", project, Some("alice")),
        (9, "nobodys", project, None),
        (10, "theirs", &*elsewhere, None),
    ] {
        routes.push(bind_as(&daemon, channel, at, "pi", session, person).await);
    }
    for (key, text, is_hers) in [("shared", CAPTURED, false), ("hers", HERS, true)] {
        let mut stated = insert(key, key);
        stated["spec"]["payload"] = json!({"summary": text, "rationale": ""});
        stated["spec"]["principal_only"] = json!(is_hers);
        let request = commit_request(project, "hers", key, vec![stated], vec![]);
        let answer = daemon.call_on(routes[0], request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    let both = format!("{SUMMARY} And: {HERS}");
    for (route, session) in routes.iter().zip(["hers", "nobodys", "theirs"]) {
        sent(&daemon, *route, turn(session, "one", true)).await;
        fold(&daemon, session, &both);
        sent(&daemon, *route, turn(session, "two", true)).await;
    }
    let theirs = stored(root, &["theirs"]);
    let at_work = daemon.memory_store().unwrap().begin_pass(daemon.project());
    let held = write_within(&daemon, "delete", delete(), 1_000).await;
    // The wait took the whole deadline, so the steps behind it did not run either.
    assert_eq!(held["erase"], pending("claim_artifacts"));
    assert!(stored(root, &["nobodys"]).concat().contains(NEEDLE));
    drop(at_work);
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    let said = |session: &str| {
        let sql = "SELECT content FROM history_segments WHERE session_id=?1";
        memory_store(root).query_row(sql, [session], |row| row.get::<_, String>(0))
    };
    let shared = SUMMARY.replace("staging deploy port is 4321zq", MARKER);
    assert_eq!(said("hers"), Ok(format!("{shared} And: {MARKER}.")));
    assert_eq!(said("nobodys"), Ok(format!("{shared} And: {HERS}")));
    assert_eq!(stored(root, &["theirs"]), theirs);
    let held = stored(root, &["hers", "nobodys"]).concat();
    assert!(!held.contains(NEEDLE), "{held}");

    let owed_nothing =
        "DELETE FROM facade_mutation_ledger WHERE tool='erase_cut' AND command_id='shared'";
    assert_eq!(memory_store(root).execute(owed_nothing, []), Ok(1));
    let again = write(&daemon, "delete", vec![delete()]).await;
    let unsearched = json!({"state": "done", "joined": [], "session_history": "not_searched"});
    assert_eq!(again["erase"], unsearched);
}

/// A turn that read the memories ahead of the erase can still write them. While one is at work the answer is `pending`
/// with `session_history`, the words stand, and the repeat behind its end is `done` and makes no further commit. Behind a
/// restart the repeat is the same, though the memory's row tells the words no more. Rejects a cut that waits for no turn,
/// a `done` beside one, and a search whose words are kept in the daemon's memory alone.
#[tokio::test]
async fn an_erase_beside_a_turn_at_work_is_pending_and_its_repeat_finds_the_words() {
    for restarts in [false, true] {
        let mut daemon = start().await;
        let open = bind_as(&daemon, 8, daemon.project(), "pi", "open", None).await;
        let rule = captured(&daemon).await;
        sent(&daemon, open, turn("open", "one", false)).await;
        let at_work = daemon.memory_store().unwrap().begin_pass(daemon.project());
        let held = write_within(&daemon, "erase", erase(&rule), 3_000).await;
        assert_eq!(held["erase"], pending("session_history"));
        assert_eq!(payload(daemon.data_home(), &rule), marker());
        assert!(cells(daemon.data_home()).contains("cache_state.core_state"));
        drop(at_work);
        if restarts {
            daemon = start_on(daemon.shutdown_keeping_data().await).await;
        }
        let root = daemon.data_home();
        let again = write(&daemon, "erase", vec![erase(&rule)]).await;
        assert_eq!(
            (&again["erase"], &again["receipt"]["replayed"]),
            (&done(), &json!(true))
        );
        assert_eq!(
            again["receipt"]["commit_seq"],
            held["receipt"]["commit_seq"]
        );
        assert_eq!(places(root), [""; 0], "{restarts}");
    }
}

/// An erase that ended `pending`, or whose daemon ended behind its commit, is finished by the daemon's own maintenance,
/// with no repeat of the command, and then no file holds the words, nor any page that an earlier build freed. Rejects a
/// daemon that leaves the cut or the stores' pages to a repeat.
#[tokio::test]
async fn the_daemon_finishes_the_cut_by_itself() {
    let daemon = start().await;
    let open = bind_as(&daemon, 8, daemon.project(), "pi", "open", None).await;
    let rule = captured(&daemon).await;
    sent(&daemon, open, turn("open", "one", false)).await;
    let memory = daemon.memory_store().unwrap();
    let at_work = memory.begin_pass(daemon.project());
    let held = write_within(&daemon, "erase", erase(&rule), 3_000).await;
    assert_eq!(held["erase"], pending("session_history"));
    drop((at_work, memory));
    let data = daemon.shutdown_keeping_data().await;
    free_a_page(data.path());
    let daemon = start_on(data).await;
    let (root, memory) = (daemon.data_home(), daemon.memory_store().unwrap());
    let since = Instant::now();
    let owed = || {
        memory
            .owed_cuts(Instant::now() + Duration::from_secs(20))
            .unwrap()
    };
    while !owed().is_empty() || !places(root).is_empty() {
        assert!(
            since.elapsed() < Duration::from_secs(180),
            "the cut is still owed"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    println!(
        "the daemon finished the cut {:?} behind its start",
        since.elapsed()
    );
    let _: Arc<_> = memory;
}
