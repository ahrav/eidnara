//! The Memory Store's write-ahead log behind an erase of one record, a delete of a project or one of a session. That store
//! holds the capture queue and each session's state, so its log holds a rule that a session typed or was served.

use std::path::Path;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use daemon::claim_sources::{CLAIM_CONSUMER, ClaimMaterializer};
use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{intent, route_identity};
use host_runtime::RouteHandle;
use memory_store::MemoryStore;
use portable_gateway::unmapped_root;
use rusqlite::Connection;
use serde_json::{Value, json};

use super::claims::{NOW, at_the_next_checkpoint, live, materialize, traces};
use super::command::erase_in;
use super::delete::{MEMORY_STORE, bind_as, capture, delete};
use super::evidence::maintain;
use super::export::{CAPTURED, WAITING, capture_one_and_leave_one};
use super::files::send_on;
use super::route::{write, write_within};
use super::scene::*;
use super::support::applied::applied_messages;
use super::support::data_files::scan;
use super::support::direct_host::FixtureProcess;
use super::support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};

const MEMORY_LOG: &str = "eidnara/context/store.db-wal";
const PERSON: &str = "alice";
/// The words of [`CAPTURED`] that no other text of the daemon holds.
const NEEDLE: &str = "4321zq";

/// How often [`NEEDLE`] stands in the bytes of each of `files`.
fn times<const N: usize>(root: &Path, files: [&str; N]) -> [usize; N] {
    files.map(|file| {
        let bytes = std::fs::read(root.join(file)).expect("a file of a store");
        let held = bytes.windows(NEEDLE.len());
        held.filter(|held| *held == NEEDLE.as_bytes()).count()
    })
}

/// A turn of the session `served`, which did not type [`CAPTURED`]. Another `config` has the turn build its context anew.
fn turn(config: &str) -> Value {
    json!({
        "method": "transform", "kind": "transform", "boundary": null, "base_revision": "served",
        "serializer_profile": "owned-llmrunner", "session_id": "served", "render_config": config,
        "messages": [{"mid": "m1", "ordinal": 1, "ck": {
            "role": "user",
            "content": [{"kind": {"type": "text", "text": "Which port?"}}],
            "meta": {"harness_id": "m1"},
        }}],
    })
}

/// Serves [`CAPTURED`] to a session that did not type it.
async fn serve(daemon: &FixtureProcess, project: &Path) {
    let mut identity = route_identity(project, "pi", "served");
    identity.principal = Some(PERSON.to_owned());
    let request = turn("served");
    let answer = send_on(daemon, identity, request.clone()).await;
    let served = json!(applied_messages(&request, &answer)).to_string();
    assert!(served.contains(CAPTURED), "{served}");
}

/// A rule is typed, captured and served to a second session. The command's erase of it is `done` at its first run, so no
/// connection of the daemon's own holds the Memory Store's log through it, and neither log holds the words then. The one
/// place under the data root that does is the stored state of the session that was served the rule. It rejects a `done`
/// that asks nothing of that log.
#[tokio::test]
async fn behind_done_neither_stores_log_holds_a_typed_and_served_rule() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = FixtureProcess::start_folding_at(root.clone());
    let project = unmapped_root("workspace-a");
    let asked = json!({"kind": "status", "session_id": "served"});
    send_on(&daemon, route_identity(&project, "pi", "served"), asked).await;
    // Both stores are open behind that answer. The readers keep the daemon's own passes from both logs until the look.
    let readers = [KERNEL_STORE, MEMORY_STORE].map(|store| reader(&root, store));
    capture_one_and_leave_one(&daemon, &project, PERSON, CAPTURED, None).await;
    serve(&daemon, &project).await;
    let logs = [KERNEL_LOG, MEMORY_LOG];
    let ahead = times(&root, logs);
    assert!(ahead.iter().all(|held| *held > 0), "{ahead:?}");
    drop(readers);

    let sql = "SELECT object_id FROM object_registry WHERE source_id='memory_capture'";
    let rule: String = (kernel(&root).query_row(sql, [], |row| row.get(0))).unwrap();
    let args = ["--workspace", "workspace-a", "--principal", PERSON];
    let (status, erase, stderr) = erase_in(&root, &args, &rule);
    assert_eq!((status, erase), (0, done()), "{stderr}");
    assert_eq!(times(&root, logs), [0, 0]);
    let left = ["bytes", "cell cache_state.core_state"];
    let left = left.map(|at| format!("{MEMORY_STORE}: {at}: value"));
    assert_eq!(scan(&root, NEEDLE, &[]), left);
    let stored = "SELECT session_id FROM cache_state WHERE INSTR(core_state,?1)>0";
    let memory = Connection::open(root.join(MEMORY_STORE)).unwrap();
    let session: String = (memory.query_row(stored, [NEEDLE], |row| row.get(0))).unwrap();
    assert_eq!((&*session, times(&root, [MEMORY_STORE])), ("served", [1]));
    // The message that waits is none of the erase's.
    let waits = "SELECT text FROM memory_capture_jobs WHERE message_id='m-2' AND commit_seq IS NULL AND abandoned_at_ms IS NULL";
    let waits = memory.query_row(waits, [], |row| row.get::<_, String>(0));
    assert_eq!(waits.as_deref(), Ok(WAITING));
    daemon.shutdown();
}

/// The daemon on a route of a harness that captures.
async fn start() -> KernelDaemon {
    let options = StartOptions {
        harness: "pi".to_owned(),
        ..StartOptions::default()
    };
    KernelDaemon::start_with(options).await
}

/// A connection of another's holds the Memory Store's log past the deadline: the answer names the log, with the claims
/// retired behind that same call and no address overwritten. The Kernel's log is emptied by that call all the same. The
/// repeat behind the read's end is `done` and makes no further commit of the request. It rejects a truncation whose failure
/// is passed over, one ahead of the claims, which would spend their time, and a wait for the held log ahead of the Kernel's
/// checkpoint, which would spend the time of that one. The last two it rejects only while the first call's deadline is no
/// longer than such a wait, which is five seconds.
#[tokio::test]
async fn a_memory_store_log_that_is_held_is_pending_and_the_repeat_settles_it() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    // Another consumer stands past the publication in the place of the claims' own, whose run would have to pass the
    // erase's commit during the call.
    let instead = store.commit(intent("instead"), |envelope| {
        envelope.register_outbox_consumer("second", NOW)?;
        envelope.deregister_outbox_consumer(CLAIM_CONSUMER, NOW)?;
        Ok(String::new())
    });
    instead.unwrap();
    let passed = store.acknowledge_outbox("second", daemon.tip(), NOW);
    passed.unwrap();
    capture(&daemon, "m-1", "A message that waits.").await;
    let reader = Connection::open(root.join(MEMORY_STORE)).unwrap();
    let snapshot = "BEGIN; SELECT COUNT(*) FROM memory_capture_jobs";
    reader.execute_batch(snapshot).unwrap();
    let texts = [prose("note", 12), prose("notewhy", 12)];
    assert_eq!(live(root, "evidence"), 2);

    let asked = Instant::now();
    let held = write_within(&daemon, "erase", erase("note"), 5_000).await;
    println!("the call beside the reader took {:?}", asked.elapsed());
    assert_eq!(held["erase"], pending("write_ahead_log"));
    let log = |log: &str| std::fs::metadata(root.join(log)).unwrap().len();
    assert_eq!(log(KERNEL_LOG), 0, "the log that nothing held");
    assert_eq!((live(root, "evidence"), traces(root, &texts).0), (0, 2));
    assert!(log(MEMORY_LOG) > 0, "the log that the reader held");
    drop(reader);
    let requests = "SELECT COUNT(*) FROM commit_log WHERE producer<>'eidnara-daemon/kernel-erase'";
    let made = count(root, requests);
    let again = write_within(&daemon, "erase", erase("note"), 30_000).await;
    assert_eq!(again["erase"], done());
    assert_eq!(log(MEMORY_LOG), 0);
    assert_eq!(again["receipt"]["replayed"], true);
    assert_eq!((count(root, requests), traces(root, &texts).0), (made, 0));
}

/// Holds the store's own connection in another thread, as a session's pass does, for `held_for` at most, which is counted
/// from the message of `from` where one comes within that time, and from that time's end where none does. A message to
/// the sender ends the hold; the receiver then tells whether one did.
fn pass_over(
    memory: Arc<MemoryStore>,
    held_for: Duration,
    from: Option<mpsc::Receiver<()>>,
) -> (mpsc::Sender<()>, mpsc::Receiver<bool>) {
    let (answered, let_go) = mpsc::channel();
    let (ended, by_the_answer) = mpsc::channel();
    let (holds, held) = mpsc::channel();
    std::thread::spawn(move || {
        let pass = memory.with_conn_for_test(|_| {
            holds.send(()).unwrap();
            let _ = from.map(|from| from.recv_timeout(held_for));
            Ok(let_go.recv_timeout(held_for).is_ok())
        });
        ended.send(pass.unwrap()).unwrap();
    });
    held.recv().unwrap();
    (answered, by_the_answer)
}

/// A reader holds the Kernel's log through the call: the answer names a log, and the Memory Store's is emptied by the same
/// call all the same. With the default deadline the wait for the Kernel's log takes all of the time. With a longer one a
/// pass over the Memory Store holds its log too and ends ahead of that wait. It rejects an erase that asks for the second
/// log only behind the wait for the first, one that only tries it ahead of that, and one that waits for it only where the
/// first was free.
#[tokio::test]
async fn a_held_kernel_log_leaves_no_text_in_the_memory_stores_log() {
    for (deadline_ms, pass) in [(None, None), (Some(30_000), Some(Duration::from_secs(2)))] {
        let daemon = start().await;
        let root = daemon.data_home();
        write(&daemon, "note", vec![insert("note", "note")]).await;
        capture(&daemon, "m-1", WAITING).await;
        let log = || std::fs::metadata(root.join(MEMORY_LOG)).unwrap().len();
        assert!(log() > 0);
        let reader = kernel(root);
        let snapshot = "BEGIN; SELECT COUNT(*) FROM commit_log";
        reader.execute_batch(snapshot).unwrap();
        let _pass = pass.map(|held_for| pass_over(daemon.memory_store().unwrap(), held_for, None));
        let held = match deadline_ms {
            None => write(&daemon, "erase", vec![erase("note")]).await,
            Some(within) => write_within(&daemon, "erase", erase("note"), within).await,
        };
        let pending = pending("write_ahead_log");
        assert_eq!((&held["erase"], log()), (&pending, 0), "{deadline_ms:?}");
    }
}

/// A pass holds the store's own connection when the call comes to the Memory Store's log. One that ends by itself within
/// both bounds of the wait leaves the first call `done`. One that outlasts the wait's own bound by four seconds, or the
/// deadline of a request whose time is spent in the Kernel's checkpoint, leaves it `pending` while the connection is still
/// taken: the pass ends at the answer. That checkpoint stands between the try at the Memory Store's log and the wait for
/// it, and the four seconds count from a message of its hook, which has emptied the Kernel's log itself by then: the
/// call's own checkpoint copies nothing, so the answer has those seconds alone. It rejects a try that gives up at a taken
/// connection, a wait with no bound, with one of the two alone or of twice its length, and a connection that stayed taken
/// read as an emptied log.
#[tokio::test]
async fn an_erase_waits_for_a_pass_over_the_memory_store_within_a_bound() {
    for (deadline_ms, spent_ahead, from_the_wait, held_for, answer) in [
        (30_000, false, false, 3, done()),
        (30_000, false, true, 9, pending("write_ahead_log")),
        (10_000, true, false, 13, pending("write_ahead_log")),
    ] {
        let daemon = start().await;
        write(&daemon, "note", vec![insert("note", "note")]).await;
        let held_for = Duration::from_secs(held_for);
        let (at_the_wait, from) = mpsc::channel();
        let from = from_the_wait.then_some(from);
        let (answered, by_the_answer) = pass_over(daemon.memory_store().unwrap(), held_for, from);
        let spent = Instant::now() + Duration::from_millis(deadline_ms + 500);
        at_the_next_checkpoint(&daemon.store(), move |store| {
            if from_the_wait {
                let emptied = store.checkpoint_truncate(Instant::now() + held_for);
                assert_eq!(emptied, Ok(true), "the hook's own checkpoint");
            }
            let _ = at_the_wait.send(());
            if spent_ahead {
                std::thread::sleep(spent.saturating_duration_since(Instant::now()));
            }
        });
        let first = write_within(&daemon, "erase", erase("note"), deadline_ms).await;
        let _ = answered.send(());
        let by_the_answer = by_the_answer.recv_timeout(Duration::from_secs(20));
        assert_eq!(
            (&first["erase"], by_the_answer),
            (&answer, Ok(answer != done())),
            "{deadline_ms} ms beside {held_for:?}"
        );
    }
}

/// A connection of its own to `store`, in a read that keeps each truncation of what is written from here on away.
fn reader(root: &Path, store: &str) -> Connection {
    let reader = Connection::open(root.join(store)).unwrap();
    let snapshot = "BEGIN; SELECT COUNT(*) FROM sqlite_master";
    reader.execute_batch(snapshot).unwrap();
    reader
}

/// Passes of the daemon's maintenance until neither store owes a truncation, for a minute at most: one pass makes one try
/// at each log, whose wait a loaded machine can miss.
fn maintain_until_paid(daemon: &KernelDaemon) {
    let memory = daemon.memory_store().unwrap();
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        maintain(daemon);
        // No time to truncate it here: this asks alone whether the next pass has to.
        let is_empty = matches!(memory.truncate_written_log(Duration::ZERO), Ok(false));
        if is_empty && !daemon.store().owes_log_truncation() {
            return;
        }
        assert!(Instant::now() < until, "a truncation stayed owed");
    }
}

/// Captures [`CAPTURED`] and serves it to the session of the route that it answers beside the rule's id, whose stored state
/// then holds it.
async fn served_rule(daemon: &KernelDaemon) -> (RouteHandle, String) {
    let memory = daemon.memory_store().unwrap();
    let job = capture(daemon, "m-1", CAPTURED).await;
    let rule = json!({"category": "CONFIG_VALUES", "content": format!("User stated: {CAPTURED}"), "quote": CAPTURED, "speaker": "user"});
    let plan = json!({"version": 3, "model": "test/model", "existing": [], "memories": [rule]});
    let project = daemon.project_digest();
    let row = memory.capture_row_for_test(&project, &job);
    let frozen = memory.prepare_memory_capture(row, &plan.to_string());
    assert!(frozen.unwrap().is_some());
    let next = json!({"method": "memory.capture.next", "session_id": SESSION});
    assert_eq!(daemon.call(next).await["completed"], 1);
    // It pays what the capture owes.
    memory.truncate_write_ahead_log().unwrap();
    let route = bind_as(daemon, 8, daemon.project(), "pi", "served", None).await;
    assert!(served(daemon, route, "first").await.contains(CAPTURED));
    let sql = "SELECT object_id FROM object_registry WHERE source_id='memory_capture'";
    let rule = kernel(daemon.data_home()).query_row(sql, [], |row| row.get(0));
    (route, rule.unwrap())
}

/// What a [`turn`] on `route` is served.
async fn served(daemon: &KernelDaemon, route: RouteHandle, config: &str) -> String {
    let answer = daemon.call_on(route, turn(config)).await;
    json!(applied_messages(&turn(config), &answer)).to_string()
}

/// Beside a reader of the Memory Store's log a rule is erased or its project deleted, and the next turn of a session that
/// was served it takes it out of the session's stored state; or the session is deleted behind an erase. Each command ends
/// with that log held back. Behind the reader's end the daemon's maintenance leaves the words in no file, with no repeat
/// of the command. Rejects a command that leaves the log to its repeat.
#[tokio::test]
async fn a_pass_behind_the_reader_leaves_no_word_that_a_session_was_served() {
    let commands: [fn(&str) -> Option<Value>; 3] =
        [|rule| Some(erase(rule)), |_| Some(delete()), |_| None];
    for command in commands {
        let daemon = start().await;
        let root = daemon.data_home();
        let (route, rule) = served_rule(&daemon).await;
        let operation = command(&rule);
        if operation.is_none() {
            let erased = write(&daemon, "ahead", vec![erase(&rule)]).await;
            assert_eq!(erased["erase"], done());
        }
        let reader = reader(root, MEMORY_STORE);

        if let Some(operation) = operation {
            let held = write_within(&daemon, "over", operation, 30_000).await;
            assert_eq!(held["erase"], pending("write_ahead_log"));
            assert!(!served(&daemon, route, "second").await.contains(NEEDLE));
        } else {
            let request = json!({"method": "session.delete", "session_id": "served"});
            let held = daemon.outcome_on(route, request).await;
            assert!(
                matches!(held, PreparedOutcome::Error { code, .. } if code == "store_write_failed")
            );
        }
        assert_ne!(scan(root, NEEDLE, &[]), [""; 0]);
        drop(reader);
        maintain_until_paid(&daemon);
        assert_eq!(scan(root, NEEDLE, &[]), [""; 0]);
    }
}

/// An erase that nothing holds back is `done` while the stored state of an open session still holds the words. The
/// session's next turn lets go of them, and the maintenance behind it leaves them in no file. Rejects a turn that leaves
/// the replaced state to the log.
#[tokio::test]
async fn a_pass_leaves_no_word_that_an_open_session_let_go_behind_a_done_erase() {
    let daemon = start().await;
    let root = daemon.data_home();
    let (route, rule) = served_rule(&daemon).await;
    let erased = write(&daemon, "erase", vec![erase(&rule)]).await;
    assert_eq!(erased["erase"], done());
    assert_ne!(scan(root, NEEDLE, &[]), [""; 0]);
    assert!(!served(&daemon, route, "second").await.contains(NEEDLE));
    maintain_until_paid(&daemon);
    assert_eq!(scan(root, NEEDLE, &[]), [""; 0]);
}

/// A task list that another takes the place of leaves no word behind the maintenance, though its write deletes no row and
/// leaves the session's stored state as it is. Rejects a truncation that a writer has to ask for.
#[tokio::test]
async fn a_pass_leaves_no_word_of_a_task_list_that_was_replaced() {
    let daemon = start().await;
    let root = daemon.data_home();
    let route = bind_as(&daemon, 8, daemon.project(), "pi", "served", None).await;
    served(&daemon, route, "first").await;
    let list = async |words: &str| {
        let tasks =
            json!([{"id": "1", "content": words, "status": "in_progress", "priority": "high"}]);
        let set = json!({"method": "todo_state.set", "session_id": "served", "owner_message_id": "m1", "state_json": tasks.to_string()});
        let answer = daemon.call_on(route, set).await;
        assert_eq!(answer["ok"], true, "{answer}");
    };
    list(CAPTURED).await;
    let memory = daemon.memory_store().unwrap();
    memory.truncate_write_ahead_log().unwrap();
    // It keeps the daemon's own passes from the log until the look.
    let reader = reader(root, MEMORY_STORE);
    list("The skiff leaves at nine.").await;
    assert_ne!(scan(root, NEEDLE, &[]), [""; 0]);
    drop(reader);
    maintain_until_paid(&daemon);
    assert_eq!(scan(root, NEEDLE, &[]), [""; 0]);
}
