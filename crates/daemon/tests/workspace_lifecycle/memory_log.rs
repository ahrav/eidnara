//! The Memory Store's write-ahead log behind an erase of one record, a delete of a project or one of a session. That store
//! holds the capture queue and each session's state, so its log holds a rule that a session typed or was served.

use std::path::Path;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use daemon::claim_sources::{CLAIM_CONSUMER, ClaimMaterializer};
use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{intent, route_identity};
use host_runtime::RouteHandle;
use kernel::ArtifactStorageStep;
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
use super::references::memory_store_owes;
use super::route::{write, write_within};
use super::scene::*;
use super::support::applied::applied_messages;
use super::support::data_files::scan;
use super::support::direct_host::FixtureProcess;
use super::support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, commit_request};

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
/// connection of the daemon's own holds the Memory Store's log through it, and no file holds the words then: not either log,
/// and not the stored state of the session that was served the rule, which held them ahead. It rejects a `done` that asks
/// nothing of that log, and one that leaves that state. Where an earlier release made the erase, the repeat is `done` too and
/// the command says that no session was searched.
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
    let state = format!("{MEMORY_STORE}: cell cache_state.core_state: value");
    assert!(scan(&root, NEEDLE, &[]).contains(&state));
    drop(readers);

    let sql = "SELECT object_id FROM object_registry WHERE source_id='memory_capture'";
    let rule: String = (kernel(&root).query_row(sql, [], |row| row.get(0))).unwrap();
    let args = ["--workspace", "workspace-a", "--principal", PERSON];
    let (status, erase, stderr) = erase_in(&root, &args, &rule);
    assert_eq!((status, erase), (0, shown(done(), &["served"])), "{stderr}");
    assert_eq!(times(&root, logs), [0, 0]);
    let gap = format!("{MEMORY_STORE}: bytes");
    let held = scan(&root, NEEDLE, &[]).into_iter();
    assert_eq!(held.filter(|place| !place.starts_with(&gap)).count(), 0);
    let memory = Connection::open(root.join(MEMORY_STORE)).unwrap();
    // The message that waits is none of the erase's.
    let waits = "SELECT text FROM memory_capture_jobs WHERE message_id='m-2' AND commit_seq IS NULL AND abandoned_at_ms IS NULL";
    let waits = memory.query_row(waits, [], |row| row.get::<_, String>(0));
    assert_eq!(waits.as_deref(), Ok(WAITING));

    // A release without the cut left no row of it.
    let owed_nothing = "DELETE FROM facade_mutation_ledger WHERE tool='erase_cut'";
    assert!(memory.execute(owed_nothing, []).unwrap() > 0);
    let (status, erase, stderr) = erase_in(&root, &args, &rule);
    let mut unsearched = shown(done(), &["served"]);
    unsearched["session_history"] = json!("not_searched");
    assert_eq!((status, erase), (0, unsearched), "{stderr}");
    let told = " This memory was erased by an earlier release. The sessions of this project were not searched, and a copy of its text can remain there until you delete them.\n";
    assert!(stderr.ends_with(told), "{stderr}");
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

/// Holds the store's own connection in another thread, as a session's pass does, for `held_for` at most. A message to the
/// sender ends the hold; the receiver then tells whether one did.
fn pass_over(
    memory: Arc<MemoryStore>,
    held_for: Duration,
) -> (mpsc::Sender<()>, mpsc::Receiver<bool>) {
    let (answered, let_go) = mpsc::channel();
    let (ended, by_the_answer) = mpsc::channel();
    let (holds, held) = mpsc::channel();
    std::thread::spawn(move || {
        let pass = memory.with_conn_for_test(|_| {
            holds.send(()).unwrap();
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
        let _pass = pass.map(|held_for| pass_over(daemon.memory_store().unwrap(), held_for));
        let held = match deadline_ms {
            None => write(&daemon, "erase", vec![erase("note")]).await,
            Some(within) => write_within(&daemon, "erase", erase("note"), within).await,
        };
        let pending = pending("write_ahead_log");
        assert_eq!((&held["erase"], log()), (&pending, 0), "{deadline_ms:?}");
    }
}

/// A pass holds the store's own connection as the call begins: one that ends within the call's deadline leaves it `done`, and
/// beside one that outlasts that the call is `unavailable` and the memory stands, since what it will owe the sessions could
/// not be stored ahead of its commit. Or the pass takes the connection behind the cut, as a repeat removes the memory's
/// artifact, which stands ahead of the log's truncation. One that then outlasts the wait's own bound by four seconds, or the
/// deadline of a request whose time is spent in the Kernel's checkpoint, leaves the call `pending` while the connection is still
/// taken: the pass ends at the answer. It rejects a try that gives up at a taken connection, a wait with no bound, with one
/// of the two alone or of twice its length, and a connection that stayed taken read as an emptied log.
#[tokio::test]
async fn an_erase_waits_for_a_pass_over_the_memory_store_within_a_bound() {
    for (deadline_ms, held_for, erased) in [(30_000, 3, true), (2_000, 13, false)] {
        let daemon = start().await;
        write(&daemon, "note", vec![insert("note", "note")]).await;
        let stood = payload(daemon.data_home(), "note");
        let held_for = Duration::from_secs(held_for);
        let (answered, by_the_answer) = pass_over(daemon.memory_store().unwrap(), held_for);
        let mut request = commit_request(daemon.project(), "erase", "erase", vec![erase("note")]);
        request["deadline_ms"] = json!(deadline_ms);
        let answer = daemon.call(request).await;
        let _ = answered.send(());
        let is_answered = by_the_answer.recv_timeout(Duration::from_secs(20)).unwrap();
        let stands = payload(daemon.data_home(), "note") == stood;
        assert_eq!((is_answered, stands), (!erased, !erased), "{answer}");
        match erased {
            true => assert_eq!(answer["erase"], done()),
            false => assert_eq!(answer["state"]["kind"], "unavailable", "{answer}"),
        }
    }
    for (deadline_ms, spent_ahead, held_for) in [(30_000, false, 9), (10_000, true, 13)] {
        let daemon = start().await;
        let (store, memory) = (daemon.store(), daemon.memory_store().unwrap());
        ClaimMaterializer::register(&store, NOW).unwrap();
        write(&daemon, "note", vec![insert("note", "note")]).await;
        materialize(&store);
        let refused = || Some(rustix::io::Errno::NOSPC.raw_os_error());
        store.on_storage_step_for_test(ArtifactStorageStep::Unlink, refused);
        let ahead = write(&daemon, "erase", vec![erase("note")]).await;
        assert_eq!(ahead["erase"], pending("claim_artifacts"));
        materialize(&store);
        let held_for = Duration::from_secs(held_for);
        let spent = Instant::now() + Duration::from_millis(deadline_ms + 500);
        let (taken, pass) = mpsc::channel();
        let mut memory = Some(memory);
        store.on_storage_step_for_test(ArtifactStorageStep::Unlink, move || {
            if let Some(memory) = memory.take() {
                taken.send(pass_over(memory, held_for)).unwrap();
            }
            None
        });
        if spent_ahead {
            at_the_next_checkpoint(&store, move |_| {
                std::thread::sleep(spent.saturating_duration_since(Instant::now()));
            });
        }
        let first = write_within(&daemon, "erase", erase("note"), deadline_ms).await;
        let (answered, by_the_answer) = pass.recv_timeout(Duration::from_secs(20)).unwrap();
        let _ = answered.send(());
        let by_the_answer = by_the_answer.recv_timeout(Duration::from_secs(20));
        assert_eq!(
            (&first["erase"], by_the_answer),
            (&pending("write_ahead_log"), Ok(true)),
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
    let until = Instant::now() + Duration::from_secs(60);
    loop {
        maintain(daemon);
        if !memory_store_owes(daemon) && !daemon.store().owes_log_truncation() {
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
/// was served it is sent none of it; or the session is deleted behind such an erase. Each command ends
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
        let reader = reader(root, MEMORY_STORE);

        let over = operation.clone().unwrap_or_else(|| erase(&rule));
        // The delete of a whole memory names no session.
        let expected = match over["op"] == "erase_decision" {
            true => shown(pending("write_ahead_log"), &["served"]),
            false => pending("write_ahead_log"),
        };
        let held = write_within(&daemon, "over", over, 30_000).await;
        assert_eq!(held["erase"], expected);
        if operation.is_some() {
            assert!(memory_store_owes(&daemon), "by the command alone");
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

/// The person rejects a rule, and the stored state of an open session still holds it. The session's next turn lets go of the
/// words, and the maintenance behind it leaves them in no file of the Memory Store. A turn that stores the same state
/// again owes nothing. Rejects a turn that leaves the replaced state to the log, and a mark at each turn.
#[tokio::test]
async fn a_pass_leaves_no_word_that_an_open_session_let_go() {
    let daemon = start().await;
    let root = daemon.data_home();
    let (route, rule) = served_rule(&daemon).await;
    let reject = json!({"op": "disposition", "object_id": rule, "event": "explicit_reject"});
    let mut reject = commit_request(daemon.project(), SESSION, "reject", vec![reject]);
    reject["source_kind"] = json!("user");
    let rejected = daemon.call(reject).await;
    assert_eq!(rejected["dispositions"][0]["disposition"], "rejected");
    let in_memory_store = || {
        let places = scan(root, NEEDLE, &[]).into_iter();
        places
            .filter(|place| place.starts_with(MEMORY_STORE))
            .count()
    };
    assert_ne!(in_memory_store(), 0);
    assert!(!served(&daemon, route, "second").await.contains(NEEDLE));
    maintain_until_paid(&daemon);
    assert_eq!(in_memory_store(), 0);
    // One more message is written beside the same state. The reader keeps each pass from what that owes.
    let _reader = reader(root, MEMORY_STORE);
    let mut further = turn("second");
    let mut message = further["messages"][0].clone();
    (message["mid"], message["ordinal"]) = (json!("m2"), json!(2));
    message["ck"]["meta"]["harness_id"] = json!("m2");
    further["messages"].as_array_mut().unwrap().push(message);
    daemon.call_on(route, further).await;
    assert!(!memory_store_owes(&daemon));
}
