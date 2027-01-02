//! The Memory Store's write-ahead log behind an erase of one record. That store holds the capture queue and each session's
//! state, so its log holds a rule that a session typed or was served.

use std::path::Path;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use daemon::claim_sources::{CLAIM_CONSUMER, ClaimMaterializer};
use daemon::kernel_route_fixtures::{intent, route_identity};
use memory_store::MemoryStore;
use portable_gateway::unmapped_root;
use rusqlite::Connection;
use serde_json::json;

use super::claims::{NOW, at_the_next_checkpoint, live, materialize, traces};
use super::command::erase_in;
use super::delete::{MEMORY_STORE, capture};
use super::export::{CAPTURED, WAITING, capture_one_and_leave_one};
use super::files::send_on;
use super::route::{write, write_within};
use super::scene::*;
use super::support::applied::applied_messages;
use super::support::data_files::scan;
use super::support::direct_host::FixtureProcess;
use super::support::kernel_daemon::{KernelDaemon, StartOptions};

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

/// Serves [`CAPTURED`] to a session that did not type it.
async fn serve(daemon: &FixtureProcess, project: &Path) {
    let mut identity = route_identity(project, "pi", "served");
    identity.principal = Some(PERSON.to_owned());
    let request = json!({
        "method": "transform", "kind": "transform", "boundary": null, "base_revision": "served",
        "serializer_profile": "owned-llmrunner", "session_id": "served", "render_config": "served",
        "messages": [{"mid": "m1", "ordinal": 1, "ck": {
            "role": "user",
            "content": [{"kind": {"type": "text", "text": "Which port?"}}],
            "meta": {"harness_id": "m1"},
        }}],
    });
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
    capture_one_and_leave_one(&daemon, &project, PERSON, CAPTURED, None).await;
    serve(&daemon, &project).await;
    let logs = [KERNEL_LOG, MEMORY_LOG];
    let ahead = times(&root, logs);
    assert!(ahead.iter().all(|held| *held > 0), "{ahead:?}");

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

/// A connection of another's holds the Memory Store's log past the deadline: the answer is `done` and tells the log, with the
/// claims retired and each address overwritten behind that same call. The Kernel's log is emptied by that call all the same.
/// The repeat behind the read's end tells it emptied and makes no further commit of the request. It rejects a `done` that
/// waits for that log, a truncation whose failure is passed over, and a wait for the held log ahead of the claims, of the
/// Kernel's checkpoint or of the overwrite, which would spend their time. The waits it rejects only while the first call's
/// deadline is no longer than such a wait, which is five seconds.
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
    assert_eq!(held["erase"], log_pending(done()));
    let log = |log: &str| std::fs::metadata(root.join(log)).unwrap().len();
    assert_eq!(log(KERNEL_LOG), 0, "the log that nothing held");
    assert_eq!((live(root, "evidence"), traces(root, &texts).0), (0, 0));
    drop(reader);
    assert!(log(MEMORY_LOG) > 0, "the log that the repeat has to empty");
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
/// both bounds of the wait leaves the log emptied. One that outlasts the wait's own bound by four seconds, or the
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
        (30_000, false, true, 9, log_pending(done())),
        (10_000, true, false, 13, held("write_ahead_log")),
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
