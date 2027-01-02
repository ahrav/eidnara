//! A `memory.capture` request that the host has admitted before its session's deletion, and that the daemon reads
//! only after it, stores nothing of the deleted session, and neither does a later one for as long as that daemon remembers
//! the deletion. Behind a restart a session that comes back is captured by the times of its messages, without those that
//! the deletion took. The user's word that it is back ends all of that at once.

#![cfg(unix)]

mod support;

use std::sync::Arc;
use std::time::Duration;

use daemon::dispatch::PreparedOutcome;
use host_runtime::inbound_copy_gate::{INLINE_COPY_MAX_BYTES, hold_inbound_copies_of_len};
use serde_json::{Value, json};
use support::direct_host::request_json;
use support::in_process_host::{Host, watchdog};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, read_request, whole_answer};

/// Starts the daemon for a Pi session over `data`, or over a new directory. With `user_tier` it reads the user's
/// configuration of the process's environment.
async fn start_pi(data: Option<tempfile::TempDir>, user_tier: bool) -> KernelDaemon {
    KernelDaemon::start_with(StartOptions {
        data,
        harness: "pi".to_owned(),
        user_tier,
        ..StartOptions::default()
    })
    .await
}

fn capture(id: &str, text: &str) -> Value {
    json!({"method": "memory.capture", "session_id": SESSION, "messages": [
        {"id": id, "role": "user", "text": text},
    ]})
}

/// The job of each message of `ids` in the store's queue, as the answer of a hand-in names them: read from the rows, by
/// the message's id.
fn jobs_of(daemon: &KernelDaemon, ids: &[&str]) -> Vec<Value> {
    let store = daemon.memory_store().unwrap();
    let job = "SELECT job_id FROM memory_capture_jobs WHERE session_id = ?1 AND message_id = ?2";
    let of = |id: &&str| {
        let read = store.with_conn_for_test(|conn| {
            conn.query_row(job, [SESSION, *id], |row| row.get::<_, String>(0))
        });
        json!(read.unwrap())
    };
    ids.iter().map(of).collect()
}

/// The host copies a body over [`INLINE_COPY_MAX_BYTES`] on a blocking thread before the daemon sees it. The copy is
/// held there until the deletion has answered.
#[tokio::test]
async fn a_request_that_is_still_being_read_when_its_session_is_deleted_stores_nothing() {
    // The queue takes the text of the harnesses that Eidnara supports alone.
    let host = Host::start_as(Arc::new(KernelDaemon::start().await), None, "pi").await;
    let ask = |body: Value| watchdog(request_json(&host.client, host.route, body));
    let status = json!({"method": "memory.capture.status", "session_id": SESSION});

    let stored = ask(capture("before", "Use port 4321 for staging.")).await;
    assert_eq!(stored["jobs"].as_array().map(Vec::len), Some(1), "{stored}");
    assert_eq!(ask(status.clone()).await["pending"], 1);

    let long = capture("overtaken", &"note ".repeat(INLINE_COPY_MAX_BYTES / 5));
    let len = serde_json::to_vec(&long).unwrap().len();
    assert!(len > INLINE_COPY_MAX_BYTES, "{len}");
    let hold = hold_inbound_copies_of_len(u32::try_from(len).unwrap());
    let (overtaken, ()) = tokio::join!(ask(long), async {
        watchdog(async {
            while hold.started() == 0 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await;
        let deleted = ask(json!({"method": "session.delete", "session_id": SESSION})).await;
        assert_eq!(deleted["ok"], true, "{deleted}");
        hold.release();
    });
    assert_eq!(overtaken, json!({"state": "accepted", "jobs": []}));
    assert_eq!(ask(status).await["pending"], 0);
    host.stop().await;
}

/// A message with no time is kept out by the deleted ids, which the daemon holds in memory alone, so it is captured once
/// its session comes back under the old id behind a restart over the same store. One that the deletion took stays out then
/// too, and costs no message that comes behind it in the same request. Fails for a daemon that goes by the ids and the
/// times alone, and for a hand-in that ends at the taken message.
#[tokio::test]
async fn a_session_that_comes_back_after_a_restart_is_captured_again() {
    let start = |data| start_pi(data, false);
    let taken = capture("taken", "Use port 4321 for staging.");
    let offer = capture("again", "Name each branch after its ticket.");
    let nothing = json!({"state": "accepted", "jobs": []});
    let status = json!({"method": "memory.capture.status", "session_id": SESSION});
    let delete = json!({"method": "session.delete", "session_id": SESSION});

    let first = start(None).await;
    let stored = first.call(taken.clone()).await;
    assert_eq!(stored["jobs"].as_array().map(Vec::len), Some(1), "{stored}");
    assert_eq!(first.call(delete).await["ok"], true);
    for message in [&taken, &offer] {
        assert_eq!(first.call(message.clone()).await, nothing);
    }
    assert_eq!(first.call(status.clone()).await["pending"], 0);

    let second = start(Some(first.shutdown_keeping_data().await)).await;
    assert_eq!(second.call(taken.clone()).await, nothing);
    let mut both = taken;
    let messages = both["messages"].as_array_mut().unwrap();
    messages.push(offer["messages"][0].clone());
    let stored = second.call(both).await;
    assert_eq!(stored["jobs"], json!(jobs_of(&second, &["again"])));
    assert_eq!(second.call(status).await["pending"], 1);
    second.shutdown().await;
}

/// A session has a message that was read and one that waits, and is deleted. Neither is taken again, in the same life of
/// the daemon or behind a restart, and neither is one said at the very millisecond of the delete. What is said behind the
/// delete is not taken either while that daemon runs, and is behind a restart, also out of one request with a message of
/// each kind. Fails where the daemon that deleted the session goes by the times of its messages, where it keeps those
/// times in memory alone, and where it passes over a whole request behind a restart.
#[tokio::test]
async fn a_session_that_comes_back_is_captured_by_the_times_of_its_messages() {
    const CHILD: &str = "EIDNARA_TEST_DELETED_SESSION_CAPTURE_CHILD";
    const MODEL: &str = "test/model";
    const MINUTE_MS: i64 = 60_000;
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(a_session_that_comes_back_is_captured_by_the_times_of_its_messages),
            CHILD,
            &json!({"history_summarizer": {"model": MODEL}}).to_string(),
        );
        return;
    }
    let start = |data| start_pi(data, true);
    let said = |id: &str, text: &str, at_ms: i64| json!({"id": id, "role": "user", "text": text, "created_at_ms": at_ms});
    let jobs = async |daemon: &KernelDaemon, messages: Value| {
        let offer =
            json!({"method": "memory.capture", "session_id": SESSION, "messages": messages});
        let answer = daemon.call(offer).await;
        // The whole answer: nothing in it says that a message was passed over.
        assert_eq!(answer, json!({"state": "accepted", "jobs": answer["jobs"]}));
        answer["jobs"].as_array().unwrap().clone()
    };
    let next = json!({"method": "memory.capture.next", "session_id": SESSION, "model": MODEL});
    let status = json!({"method": "memory.capture.status", "session_id": SESSION});
    let counts = |status: Value| {
        ["pending", "prepared", "completed", "failed"].map(|count| status[count].as_i64().unwrap())
    };

    let first = start(None).await;
    // Capture takes what was said behind the last change of the user's file, which the test has just written.
    let written = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let written = i64::try_from(written.unwrap().as_millis()).unwrap();
    kernel::test_clock::step(60 * MINUTE_MS);
    let read = said(
        "read",
        "Always run the linter before a commit.",
        written + 20 * MINUTE_MS,
    );
    let waits = said(
        "waits",
        "Use port 4321 for staging.",
        written + 40 * MINUTE_MS,
    );
    assert_eq!(jobs(&first, json!([read])).await.len(), 1);
    let work = first.call(next.clone()).await;
    let submit = json!({"method": "memory.capture.submit", "session_id": SESSION,
        "lease": work["lease"], "model": work["model"], "output": whole_answer(&work)});
    assert_eq!(first.call(submit).await["state"], "processed");
    assert_eq!(jobs(&first, json!([waits])).await.len(), 1);
    assert_eq!(counts(first.call(status.clone()).await), [1, 0, 1, 0]);

    let deleted = first.call(json!({"method": "session.delete", "session_id": SESSION}));
    assert_eq!(deleted.await, json!({"ok": true, "deleted_rows": 2}));
    assert_eq!(counts(first.call(status.clone()).await), [0; 4]);
    let store = first.memory_store().unwrap();
    let marked = store.session_deleted_at(SESSION, &[first.project_digest()]);
    let marked = marked.unwrap().expect("the delete leaves its mark");
    drop(store);
    // The mark has the time of the store's delete by the daemon's clock, which the test stepped an hour on: the two
    // messages said 20 and 40 minutes into that hour are passed over below, and the mark is less than 30 minutes later
    // than that clock's reading behind the delete's answer. A wall clock that is set back inside the test by more than
    // 20 minutes ahead of the delete, or by more than 30 behind it, fails the test. Each later time is counted from the
    // mark.
    let answered = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let answered = i64::try_from(answered.unwrap().as_millis()).unwrap() + 60 * MINUTE_MS;
    assert!(
        marked < answered + 30 * MINUTE_MS,
        "by the daemon's clock: {marked}"
    );
    let at_the_delete = said("at", "Tag each release by hand.", marked);
    let undated =
        json!({"id": "undated", "role": "user", "text": "Name no branch after a person."});
    let later = said("later", "Name each branch after its ticket.", marked + 1);
    assert_eq!(
        jobs(&first, json!([read, waits])).await,
        Vec::<Value>::new()
    );
    let of_each_kind = json!([waits, at_the_delete, undated, later]);
    for offered in [of_each_kind.clone(), json!([later])] {
        assert_eq!(jobs(&first, offered).await, Vec::<Value>::new());
    }
    assert_eq!(counts(first.call(status.clone()).await), [0; 4]);

    let second = start(Some(first.shutdown_keeping_data().await)).await;
    let passed_over = jobs(&second, json!([read, waits, at_the_delete])).await;
    assert_eq!(passed_over, Vec::<Value>::new());
    // The jobs are those messages' own, and none is one of a message that was passed over.
    let taken = jobs(&second, of_each_kind).await;
    assert_eq!(taken, jobs_of(&second, &["undated", "later"]));
    let last = said("last", "Cut each release on a Monday.", marked + 2);
    let taken = jobs(&second, json!([read, last])).await;
    assert_eq!(taken, jobs_of(&second, &["last"]));
    assert_eq!(counts(second.call(status).await), [3, 0, 0, 0]);
    let work = second.call(next).await;
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let texts = prompt["messages"].as_array().unwrap().iter();
    let texts: Vec<&Value> = texts.map(|message| &message["text"]).collect();
    assert_eq!(
        texts,
        [
            "Name no branch after a person.",
            "Name each branch after its ticket.",
            "Cut each release on a Monday."
        ]
    );
    second.shutdown().await;
}

/// A deletion whose truncation of the store's log is held off by a foreign reader answers `store_write_failed` behind the
/// store's delete, which has laid the mark and added the id. No message is taken then, as behind a deletion that answered
/// `ok`. Once the store is opened again a message said at the mark's time gets no job and one a millisecond later gets its
/// own. Fails for a mark and for an id that wait for the truncation.
#[tokio::test]
async fn a_deletion_whose_truncation_fails_keeps_the_session_out_all_the_same() {
    let start = |data| start_pi(data, false);
    let first = start(None).await;
    let stored = first
        .call(capture("before", "Use port 4321 for staging."))
        .await;
    assert_eq!(stored["jobs"].as_array().map(Vec::len), Some(1), "{stored}");
    let store = first.memory_store().unwrap();
    let file = store.with_conn_for_test(|conn| {
        let file = "SELECT file FROM pragma_database_list WHERE name='main'";
        conn.query_row(file, [], |row| row.get::<_, String>(0))
    });
    let reader = rusqlite::Connection::open(file.unwrap()).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let count = "SELECT COUNT(*) FROM memory_capture_jobs";
    let read: i64 = reader.query_row(count, [], |row| row.get(0)).unwrap();
    assert_eq!(read, 1, "the reader's snapshot holds the message");

    let delete = json!({"method": "session.delete", "session_id": SESSION});
    let failed = first.outcome(delete).await;
    assert!(
        matches!(&failed, PreparedOutcome::Error { code, .. } if code == "store_write_failed"),
        "{failed:?}"
    );
    let marked = store.session_deleted_at(SESSION, &[first.project_digest()]);
    let marked = marked.unwrap().expect("the store's delete has committed");
    drop((reader, store));
    let offer = |id: &str| {
        let at = |id: String, at_ms: i64| json!({"id": id, "role": "user", "text": format!("Tag {id} by hand."), "created_at_ms": at_ms});
        json!({"method": "memory.capture", "session_id": SESSION, "messages": [
            at(format!("{id}-at"), marked), at(format!("{id}-later"), marked + 1)]})
    };
    let taken = first.call(offer("first")).await;
    assert_eq!(taken, json!({"state": "accepted", "jobs": []}));
    let second = start(Some(first.shutdown_keeping_data().await)).await;
    let taken = second.call(offer("second")).await;
    assert_eq!(
        taken["jobs"],
        json!(jobs_of(&second, &["second-later"])),
        "{taken}"
    );
    let store = second.memory_store().unwrap();
    let waiting = store.pending_memory_captures(&second.project_digest(), "pi", i64::MAX / 2);
    let waiting = waiting.unwrap().into_iter().map(|job| job.message_id);
    assert_eq!(waiting.collect::<Vec<_>>(), ["second-later"]);
    drop(store);
    second.shutdown().await;
}

/// A session that was deleted comes back, and its user says so in it. What was said ahead of the delete, what was said
/// behind it and what bears no time are then taken at once, in the life of the daemon that deleted it and behind a restart.
/// No restart, no offer and no second life of the daemon brings that by itself. The word holds until the next delete, and
/// where nothing is kept out the answer says that. Fails for a daemon that waits for a restart behind the word, that goes on
/// passing over what its mark dates, and that keeps the word behind a later delete.
#[tokio::test]
async fn a_session_that_its_user_takes_back_is_captured_again_with_what_was_said_ahead_of_its_delete()
 {
    let start = |data| start_pi(data, false);
    let word = json!({"method": "memory.capture.return", "session_id": SESSION});
    let delete = json!({"method": "session.delete", "session_id": SESSION});
    let returned = json!({"state": "returned", "session_id": SESSION});
    let not_deleted = json!({"state": "not_deleted", "session_id": SESSION});
    let said = |id: &str, at_ms: Option<i64>| {
        let mut said = json!({"id": id, "role": "user", "text": format!("Tag {id} by hand.")});
        if let Some(at_ms) = at_ms {
            said["created_at_ms"] = json!(at_ms);
        }
        said
    };
    let later = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let later = i64::try_from(later.unwrap().as_millis()).unwrap() + 3_600_000;
    let all = [
        said("ahead", Some(1)),
        said("undated", None),
        said("later", Some(later)),
    ];
    let ids = ["ahead", "undated", "later"];
    let offer = json!({"method": "memory.capture", "session_id": SESSION, "messages": all});
    let nothing = json!({"state": "accepted", "jobs": []});

    let first = start(None).await;
    assert_eq!(first.call(word.clone()).await, not_deleted);
    for _ in 0..2 {
        assert_eq!(first.call(delete.clone()).await["ok"], true);
        assert_eq!(first.call(offer.clone()).await, nothing);
        assert_eq!(first.call(word.clone()).await, returned);
        assert_eq!(first.call(word.clone()).await, not_deleted);
        let taken = first.call(offer.clone()).await;
        assert_eq!(taken["jobs"], json!(jobs_of(&first, &ids)), "{taken}");
    }
    assert_eq!(first.call(delete).await["ok"], true);

    // The queue held all three at that delete, so none of them comes back by itself.
    let second = start(Some(first.shutdown_keeping_data().await)).await;
    assert_eq!(second.call(offer.clone()).await, nothing);
    assert_eq!(second.call(word.clone()).await, returned);
    let taken = second.call(offer).await;
    assert_eq!(taken["jobs"], json!(jobs_of(&second, &ids)), "{taken}");
    assert_eq!(second.call(word).await, not_deleted);
    second.shutdown().await;
}

/// One user deletes a session in one folder and goes on in another one under the same id. What the deletion took is taken
/// in neither, with its time or without one, in the life of that daemon and behind a restart. What is said in the second
/// folder is taken, and a message of the same words under another id is another message. The user's word in the first folder
/// ends that in both. Fails for a daemon that keeps the message out of the first folder alone, and for one that keeps the
/// session's id out of both.
#[tokio::test]
async fn a_message_deleted_in_one_folder_is_captured_in_no_other_and_the_session_goes_on_there() {
    const SECOND: u16 = 31;
    let start = |data| start_pi(data, false);
    let ask = async |daemon: &KernelDaemon, route, offer: Value| {
        let answer = daemon.call_on(route, offer).await;
        assert_eq!(answer["state"], "accepted", "{answer}");
        answer["jobs"].as_array().unwrap().len()
    };
    let with_its_time = {
        let mut offer = capture("ahead", "Use port 4321 for staging.");
        offer["messages"][0]["created_at_ms"] = json!(1);
        offer
    };
    let without = capture("ahead", "Use port 4321 for staging.");
    let mut daemon = start(None).await;
    assert_eq!(
        daemon.call(without.clone()).await["jobs"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let delete = json!({"method": "session.delete", "session_id": SESSION});
    assert_eq!(daemon.call(delete).await["ok"], true);
    let second = daemon.data_home().join("second");
    std::fs::create_dir_all(&second).unwrap();
    for life in ["first", "second"] {
        let route = daemon.bind_root_as(SECOND, &second, "pi").await;
        for offer in [&with_its_time, &without] {
            assert_eq!(
                ask(&daemon, route, offer.clone()).await,
                0,
                "{life}: {offer}"
            );
        }
        let next = capture(&format!("next-{life}"), "Use port 4321 for staging.");
        assert_eq!(ask(&daemon, route, next).await, 1, "{life}");
        daemon = start(Some(daemon.shutdown_keeping_data().await)).await;
    }
    let word = json!({"method": "memory.capture.return", "session_id": SESSION});
    let route = daemon.bind_root_as(SECOND, &second, "pi").await;
    assert_eq!(
        daemon.call_on(route, word.clone()).await["state"],
        "not_deleted"
    );
    assert_eq!(ask(&daemon, route, without.clone()).await, 0);
    assert_eq!(daemon.call(word).await["state"], "returned");
    assert_eq!(ask(&daemon, route, without).await, 1);
    daemon.shutdown().await;
}

/// Two sessions of one id stand in two folders of one data root, and the first is deleted. The messages of the second are
/// another conversation's, and each that was typed there and is typed on is read for memory. Fails for a deletion that
/// reaches the second session by its id, in the queue or behind it.
#[tokio::test]
async fn a_deletion_costs_another_folders_session_of_the_same_id_no_message() {
    let daemon = start_pi(None, false).await;
    let second = daemon.data_home().join("second");
    std::fs::create_dir_all(&second).unwrap();
    let other = daemon.bind_root_as(31, &second, "pi").await;
    let typed = daemon
        .call_on(other, capture("other-1", "Sort the headings by name."))
        .await;
    assert_eq!(typed["jobs"].as_array().map(Vec::len), Some(1), "{typed}");
    let delete = json!({"method": "session.delete", "session_id": SESSION});
    assert_eq!(
        daemon.call(delete).await,
        json!({"ok": true, "deleted_rows": 0})
    );
    let typed = daemon
        .call_on(other, capture("other-2", "Keep the list short."))
        .await;
    assert_eq!(typed["jobs"].as_array().map(Vec::len), Some(1), "{typed}");
    let status = json!({"method": "memory.capture.status", "session_id": SESSION});
    assert_eq!(daemon.call_on(other, status).await["pending"], 2);
    daemon.shutdown().await;
}

/// One message of a session waits in the queues of two folders, and another one in the second alone, and the second's
/// harness has both at a model. The session is deleted in the first folder with no proof that it is one conversation. The
/// answer that comes late stores nothing for the message that the deletion took, and its own for the other. Fails for a
/// late answer that is asked by the queue alone, and for one that the session's id ends whole.
#[tokio::test]
async fn a_late_answer_stores_nothing_for_a_message_that_a_deletion_elsewhere_took() {
    const CHILD: &str = "EIDNARA_TEST_LATE_ANSWER_CHILD";
    const MODEL: &str = "test/model";
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(a_late_answer_stores_nothing_for_a_message_that_a_deletion_elsewhere_took),
            CHILD,
            &json!({"history_summarizer": {"model": MODEL}}).to_string(),
        );
        return;
    }
    let daemon = start_pi(None, true).await;
    let second = daemon.data_home().join("second");
    std::fs::create_dir_all(&second).unwrap();
    let route = daemon.bind_root_as(31, &second, "pi").await;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let now = i64::try_from(now.unwrap().as_millis()).unwrap() + 60_000;
    let dated = |id: &str, text: &str| {
        let mut offer = capture(id, text);
        offer["messages"][0]["created_at_ms"] = json!(now);
        offer
    };
    let shared = dated("shared", "Use port 4321 for staging.");
    for offer in [
        shared.clone(),
        dated("its-own", "Sort the headings by name."),
    ] {
        let taken = daemon.call_on(route, offer).await;
        assert_eq!(taken["jobs"].as_array().map(Vec::len), Some(1), "{taken}");
    }
    let next = json!({"method": "memory.capture.next", "session_id": SESSION, "model": MODEL});
    let work = daemon.call_on(route, next).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt = work["prompt"].as_str().unwrap();
    assert!(prompt.contains("port 4321") && prompt.contains("headings"));
    // A pass of the first folder gives the session lineage there, by which its queue takes the message too. A deletion
    // that asked ahead of that pass has no proof of it, as here where the row is gone again.
    let store = daemon.memory_store().unwrap();
    let root = std::fs::canonicalize(daemon.project()).unwrap();
    let lineage = format!(
        "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('{SESSION}','{}',1);",
        root.display().to_string().replace('\'', "''")
    );
    store.execute_tag_sql_for_test(&lineage).unwrap();
    let taken = daemon.call(shared).await;
    assert_eq!(taken["jobs"].as_array().map(Vec::len), Some(1), "{taken}");
    store
        .execute_tag_sql_for_test("DELETE FROM transform_session_roots;")
        .unwrap();
    drop(store);
    let delete = json!({"method": "session.delete", "session_id": SESSION});
    assert_eq!(
        daemon.call(delete).await,
        json!({"ok": true, "deleted_rows": 1})
    );

    let submit = json!({"method": "memory.capture.submit", "session_id": SESSION,
        "lease": work["lease"], "model": work["model"], "output": whole_answer(&work)});
    daemon.call_on(route, submit).await;
    let store = daemon.memory_store().unwrap();
    let completed = store.with_conn_for_test(|conn| {
        let ids =
            "SELECT group_concat(message_id) FROM memory_capture_jobs WHERE commit_seq IS NOT NULL";
        conn.query_row(ids, [], |row| row.get::<_, String>(0))
    });
    assert_eq!(completed.unwrap(), "its-own");
    drop(store);
    let read = daemon
        .call_on(route, read_request(&second, "explicit_search", None))
        .await;
    let rows = read["rows"].as_array().unwrap().iter();
    let memories = rows.filter(|row| row["object"]["domain_id"] == "memory");
    let memories = memories.map(|row| &row["decision"]["payload"]["summary"]);
    assert_eq!(
        memories.collect::<Vec<_>>(),
        ["User stated: Sort the headings by name."],
        "{read}"
    );
    // The deleted words stand nowhere in the answer, as no quotation and in no other domain.
    assert!(!read.to_string().contains("4321"), "{read}");
    let status = json!({"method": "memory.capture.status", "session_id": SESSION});
    let status = daemon.call_on(route, status).await;
    assert_eq!(
        [&status["completed"], &status["pending"]],
        [1, 0],
        "{status}"
    );
    daemon.shutdown().await;
}
