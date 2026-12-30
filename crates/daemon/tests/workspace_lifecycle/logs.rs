//! The write-ahead logs of both stores behind an erase of one record: the Kernel's, which holds the memories, and the
//! Memory Store's, which holds the sessions' state and the capture queue.

use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use aho_corasick::AhoCorasick;
use daemon::claim_sources::CLAIM_CONSUMER;
use daemon::kernel_routes::ERASE_READ_WAIT;
use rusqlite::Connection;
use serde_json::{Value, json};

use super::claims::{self, live, materialize, traces};
use super::delete::{MEMORY_STORE, bind_as, capture};
use super::route::{write, write_within};
use super::scene::*;
use super::support::applied::applied_messages;
use super::support::data_files::scan;
use super::support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, whole_answer};
use super::support::user_tier_child::run_with_user_tier;

const CHILD: &str = "EIDNARA_TEST_LOGS_CHILD";
const MODEL: &str = "test/model";
const RULE: &str = "Always run the zebrine linter ahead of a quagga commit.";

/// A rule that the user typed is captured, served to a second session and erased. At `done` neither log holds it, as both
/// did ahead of the erase, and nothing ran between the answer and the look. The one cell that is left is the stored
/// state of the session that was served the rule, the column `core_state` of `cache_state`. It rejects an erase that
/// answers for the Memory Store's log with no look at it.
#[tokio::test]
async fn behind_done_neither_log_holds_a_rule_that_a_second_session_was_served() {
    // The user's tier alone names the models that captured text is sent to, and the environment names that file.
    if std::env::var_os(CHILD).is_none() {
        let test = "logs::behind_done_neither_log_holds_a_rule_that_a_second_session_was_served";
        let config = json!({"history_summarizer": {"model": MODEL}});
        run_with_user_tier(test, CHILD, &config.to_string());
        return;
    }
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        user_tier: true,
        ..StartOptions::default()
    })
    .await;
    let root = daemon.data_home();
    capture(&daemon, "m-1", RULE).await;
    let call = async |method: &str, state: &str, mut body: Value| {
        body["method"] = json!(method);
        body["session_id"] = json!(SESSION);
        let answer = daemon.call(body).await;
        assert_eq!(answer["state"], state, "{answer}");
        answer
    };
    let work = call("memory.capture.next", "work", json!({"model": MODEL})).await;
    let output = json!({"lease": work["lease"], "model": MODEL, "output": whole_answer(&work)});
    call("memory.capture.submit", "processed", output).await;
    let second = bind_as(&daemon, 8, daemon.project(), "pi", "second", None).await;
    let request = json!({
        "method": "transform", "kind": "transform", "boundary": null, "base_revision": "logs",
        "serializer_profile": "owned-llmrunner", "session_id": "second", "render_config": "logs",
        "messages": [{"mid": "m1", "ordinal": 1, "ck": {
            "role": "user",
            "content": [{"kind": {"type": "text", "text": "What is next?"}}],
            "meta": {"harness_id": "m1"},
        }}],
    });
    let served = daemon.call_on(second, request.clone()).await;
    let served = applied_messages(&request, &served);
    assert!(json!(served).to_string().contains(RULE), "{served:?}");

    let rule = AhoCorasick::new([RULE]).unwrap();
    let in_logs = || {
        let logs = [KERNEL_LOG.to_owned(), format!("{MEMORY_STORE}-wal")];
        logs.map(|log| {
            rule.find_iter(&std::fs::read(root.join(log)).unwrap())
                .count()
        })
    };
    let ahead = in_logs();
    assert!(ahead.iter().all(|&times| times > 0), "{ahead:?}");
    let id = "SELECT object_id FROM object_registry WHERE source_id='memory_capture'";
    let id: String = kernel(root).query_row(id, [], |row| row.get(0)).unwrap();
    let answer = write(&daemon, "erase", vec![erase(&id)]).await;
    let behind = in_logs();
    assert_eq!(answer["erase"], done());
    assert_eq!(behind, [0, 0], "ahead of the erase: {ahead:?}");
    // The database file holds the one cell.
    let left = ["bytes", "cell cache_state.core_state"];
    let left = left.map(|at| format!("{MEMORY_STORE}: {at}: value"));
    assert_eq!(scan(root, RULE, &[]), left);
}

/// A read of another connection holds the Memory Store's log until the first call has answered: the call names the log,
/// with the claims retired and no address overwritten. The same request behind the read's end is `done` with no further
/// commit of the request. It rejects a failed truncation that is passed over, and one ahead of the claims' step, which
/// would spend the deadline and leave the claims live.
#[tokio::test]
async fn a_memory_store_log_that_a_reader_holds_is_pending_and_the_repeat_is_done() {
    let daemon = claims::start().await;
    let root = daemon.data_home();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&daemon.store());
    // The claim consumer stands at the commit that the erase will make, so this call has no other cause to name.
    let passed = "UPDATE outbox_consumers SET checkpoint_commit_seq=?1 WHERE consumer_id=?2";
    let to = rusqlite::params![daemon.tip() + 1, CLAIM_CONSUMER];
    let store = Connection::open(root.join(KERNEL_STORE)).unwrap();
    assert_eq!(store.execute(passed, to), Ok(1));
    drop(store);
    let reader = Connection::open(root.join(MEMORY_STORE)).unwrap();
    let snapshot = "BEGIN; SELECT COUNT(*) FROM memory_capture_jobs";
    reader.execute_batch(snapshot).unwrap();

    let texts = [prose("note", 12), prose("notewhy", 12)];
    let claims = || (live(root, "observation"), live(root, "evidence"));
    assert_eq!(claims(), (2, 2));
    let asked = Instant::now();
    let held = write_within(&daemon, "erase", erase("note"), 3_000).await;
    println!("the call beside a held log took {:?}", asked.elapsed());
    assert_eq!(held["erase"], pending("write_ahead_log"));
    assert_eq!((claims(), traces(root, &texts).0), ((0, 0), 2));

    drop(reader);
    let of_requests = "SELECT COUNT(*) FROM commit_log WHERE producer='plugin'";
    let commits = count(root, of_requests);
    let again = write_within(&daemon, "erase", erase("note"), 30_000).await;
    assert_eq!(again["erase"], done());
    assert_eq!(
        again["receipt"],
        json!({"commit_seq": held["receipt"]["commit_seq"], "replayed": true})
    );
    assert_eq!(count(root, of_requests), commits);
    assert_eq!(traces(root, &texts), (0, 0));
}

/// Has a thread hold the Memory Store's own connection, as a pass of a session does, from where the next erase comes to
/// the logs: until the test sends that the call has answered, or for `at_most`. The thread answers which of the two it was.
fn hold_at_the_logs(
    daemon: &KernelDaemon,
    at_most: Duration,
) -> (Sender<()>, JoinHandle<Result<(), RecvTimeoutError>>) {
    let memory = daemon.memory_store().unwrap();
    let (at_the_logs, reached) = channel();
    let (taken, is_taken) = channel();
    let (answers, answered) = channel();
    let session = std::thread::spawn(move || {
        reached.recv_timeout(Duration::from_secs(60)).unwrap();
        let held = memory.with_conn_for_test(|_| {
            taken.send(()).unwrap();
            Ok(answered.recv_timeout(at_most))
        });
        held.unwrap()
    });
    // The Kernel's checkpoint stands ahead of the Memory Store's.
    claims::at_the_next_checkpoint(&daemon.store(), move |_| {
        at_the_logs.send(()).unwrap();
        is_taken.recv().unwrap();
    });
    (answers, session)
}

/// The session lets go of the connection once it has seen that the call does not answer meanwhile: the first call is
/// `done`. It rejects an erase that gives up at the first busy answer.
#[tokio::test]
async fn an_erase_beside_a_session_at_work_is_done_at_its_first_call() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let log = daemon.data_home().join(format!("{MEMORY_STORE}-wal"));
    let log_len = || std::fs::metadata(&log).unwrap().len();
    assert!(log_len() > 0);
    let (answers, session) = hold_at_the_logs(&daemon, Duration::from_millis(250));
    let answer = write_within(&daemon, "erase", erase("note"), 30_000).await;
    let _ = answers.send(());
    let waited = session.join().unwrap();
    assert_eq!(waited, Err(RecvTimeoutError::Timeout), "{answer}");
    assert_eq!(answer["erase"], done());
    assert_eq!(answer["receipt"]["replayed"], false);
    assert_eq!(log_len(), 0);
}

/// The session keeps the connection until the call has answered, which it does while it is held: `pending` with the log.
/// Under a long deadline it rejects a wait with no end, and one that the deadline alone ends, which would keep the store's
/// other callers waiting for as long as an operator's command does. Under a short one the session lets go ahead of the
/// five seconds, and it rejects a wait that these alone end.
#[tokio::test]
async fn an_erase_beside_a_connection_that_stays_taken_answers_while_it_is_held() {
    for (deadline_ms, at_most_ms) in [(30_000, 20_000), (1_000, 4_500)] {
        let daemon = KernelDaemon::start().await;
        write(&daemon, "note", vec![insert("note", "note")]).await;
        let (answers, session) = hold_at_the_logs(&daemon, Duration::from_millis(at_most_ms));
        let answer = write_within(&daemon, "erase", erase("note"), deadline_ms).await;
        let _ = answers.send(());
        assert_eq!(session.join().unwrap(), Ok(()), "{deadline_ms}: {answer}");
        assert_eq!(answer["erase"], pending("write_ahead_log"), "{deadline_ms}");
    }
}

/// The bound of the wait for the log begins at the log. The claim consumer passes the erase's commit later than that bound
/// is long, and the log is free then: the first call is `done`. It rejects a bound that is taken where the settlement
/// begins, which the wait for the consumer spends.
#[tokio::test]
async fn a_long_wait_for_the_consumer_leaves_the_log_its_own() {
    let daemon = claims::start().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    let tip = daemon.tip();
    let consumer = claims::behind(
        {
            let store = daemon.store();
            move || store.tip().unwrap() > tip
        },
        move || {
            std::thread::sleep(ERASE_READ_WAIT + Duration::from_millis(100));
            materialize(&store);
        },
    );
    let answer = write_within(&daemon, "erase", erase("note"), 30_000).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(answer["receipt"]["replayed"], false);
    consumer.join().unwrap();
}
