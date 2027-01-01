//! `kernel.commit` retries yield one receipt and no duplicate effect, and
//! `kernel.read` answers a batch of object ids in one call. A pass whose store write fails says so in the engine's words.

#[path = "../../kernel/tests/support/retained_log.rs"]
mod retained_log;
mod support;

use std::os::unix::fs::FileExt as _;

use daemon::dispatch::PreparedOutcome;
use serde_json::json;
use storage::log_sync_fault::{
    LogSyncFault, corrupt_log_writes, fail_log_syncs, fail_log_writes, install_log_sync_faults,
};
use support::kernel_daemon::{
    KernelDaemon, SESSION, foldable_transform, insert_decision, object_ids, retire_decision,
    state_kind, state_reason,
};

fn install_faults() {
    // SAFETY: this test binary registers, unregisters and frees no VFS, so SQLite's own VFSes
    // stand under the built-in names for the life of each test process.
    unsafe { install_log_sync_faults() }
}

#[tokio::test]
async fn a_commit_retried_with_the_same_intent_replays_one_receipt_from_the_store() {
    let daemon = KernelDaemon::start().await;
    let first = daemon.commit("create-1", vec![insert_decision(1)]).await;
    assert_eq!(state_kind(&first), "available");
    assert_eq!(first["receipt"]["replayed"], false);
    let commit_seq = first["receipt"]["commit_seq"].as_i64().unwrap();
    assert_eq!(
        first["tokens"],
        json!([{"object_id": "decision-object-1", "known_as_of": commit_seq}])
    );
    let tip = daemon.tip();
    assert_eq!(commit_seq, tip);
    let (_, states) = daemon
        .store()
        .object_states(&["decision-object-1".to_string()])
        .unwrap();
    assert_eq!(states[0].as_ref().unwrap().object.created_commit_seq, tip);

    let retried = daemon.commit("create-1", vec![insert_decision(1)]).await;
    assert_eq!(state_kind(&retried), "available");
    assert_eq!(retried["receipt"]["commit_seq"], commit_seq);
    assert_eq!(retried["receipt"]["replayed"], true);
    assert_eq!(retried["tokens"], first["tokens"]);
    assert_eq!(retried["known_as_of"], first["known_as_of"]);
    assert_eq!(retried["known_as_of"], tip);
    assert_eq!(daemon.tip(), tip);
    let read = daemon.read("explicit_search", None, None).await;
    assert_eq!(object_ids(&read), ["decision-object-1"]);

    let reused = daemon
        .commit_with_digest_seed("create-1", "other-bytes", vec![insert_decision(2)])
        .await;
    assert_eq!(state_kind(&reused), "invalid");
    assert_eq!(state_reason(&reused), Some("operation_key_reused"));
    assert_eq!(daemon.tip(), tip);

    // Deduplication is keyed by intent, not by content: the same operations under a new
    // key are a second commit.
    let again = daemon
        .commit("create-1-again", vec![insert_decision(1)])
        .await;
    assert_eq!(state_kind(&again), "invalid");
    assert_eq!(state_reason(&again), Some("already_exists"));
    assert_eq!(daemon.tip(), tip);
    let renamed = daemon.commit("create-3", vec![insert_decision(3)]).await;
    assert_eq!(state_kind(&renamed), "available");
    assert_eq!(renamed["receipt"]["replayed"], false);
    assert_eq!(renamed["receipt"]["commit_seq"], tip + 1);
    daemon.shutdown().await;
}

#[tokio::test]
async fn a_read_answers_a_batch_of_object_ids_in_one_call() {
    let daemon = KernelDaemon::start().await;
    daemon
        .commit(
            "create-many",
            vec![
                insert_decision(1),
                insert_decision(2),
                insert_decision(3),
                insert_decision(4),
            ],
        )
        .await;
    daemon
        .commit("retire-4", vec![retire_decision("decision-object-4")])
        .await;

    let batch = daemon
        .read(
            "explicit_search",
            None,
            Some(&[
                "decision-object-1",
                "decision-object-3",
                "decision-object-4",
                "decision-object-9",
            ]),
        )
        .await;
    assert_eq!(state_kind(&batch), "available");
    assert_eq!(
        object_ids(&batch),
        ["decision-object-1", "decision-object-3"],
        "the batch holds exactly the requested live objects; a retired or unknown id yields no row"
    );
    let rows = batch["rows"].as_array().unwrap();
    let summaries: Vec<(&str, &str)> = rows
        .iter()
        .map(|row| {
            (
                row["object"]["object_id"].as_str().unwrap(),
                row["decision"]["payload"]["summary"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        summaries,
        [
            ("decision-object-1", "decision 1"),
            ("decision-object-3", "decision 3"),
        ],
        "each row carries its own decision body"
    );
    assert_eq!(batch["truncated"], json!(false));

    let whole = daemon.read("explicit_search", None, None).await;
    assert_eq!(object_ids(&whole).len(), 3);
    daemon.shutdown().await;
}

/// The plugins tell a store that cannot be written or is damaged from every other failure by SQLite's sentence in the
/// message (`packages/opencode-plugin/src/hooks/context/transform-session-client.ts`). So a pass whose write fails
/// answers with that sentence, and so does the look for the boundary with the words of its failed read. The fault stands
/// below the Memory Store's log alone.
#[tokio::test]
async fn a_pass_whose_store_write_fails_answers_with_the_engines_sentence() {
    type Fail = fn(&std::path::Path, usize) -> LogSyncFault;
    install_faults();
    let daemon = KernelDaemon::start().await;
    let log = daemon.data_home().join("eidnara/context/store.db-wal");
    let mut sent = 0;
    let mut pass = async || {
        sent += 1;
        let mut request = foldable_transform(&format!("pass-{sent}"));
        request["messages"].as_array_mut().unwrap().truncate(sent);
        daemon.outcome(request).await
    };
    assert!(matches!(pass().await, PreparedOutcome::Response(_)));
    let full: (Fail, _) = (fail_log_writes, "database or disk is full");
    for (fail, sentence) in [
        full,
        (fail_log_syncs, "disk I/O error"),
        (corrupt_log_writes, "database disk image is malformed"),
    ] {
        let fault = fail(&log, usize::MAX);
        let PreparedOutcome::Error { code, message } = pass().await else {
            panic!("the pass was served behind {sentence}");
        };
        assert_eq!(
            (code.as_str(), message),
            (
                "transform_failed",
                format!("store: store: storage backend: {sentence}")
            )
        );
        assert!(fault.failed() > 0);
        drop(fault);
        assert!(matches!(pass().await, PreparedOutcome::Response(_)));
    }

    let look = || daemon.outcome(json!({"method": "transform.boundary", "session_id": SESSION}));
    assert!(matches!(look().await, PreparedOutcome::Response(_)));
    let store = daemon.memory_store().unwrap();
    // The read of the pass's project, ahead of its work, has a code of its own and the store's words.
    store.fail_next_authority_route_read_for_test();
    let PreparedOutcome::Error { code, message } = pass().await else {
        panic!("the pass was served without its project");
    };
    assert_eq!(code, "authority_project_resolution_failed");
    assert!(message.starts_with("store: storage backend: "), "{message}");
    // The first page of the file is overwritten and then dropped from the cache, so the next read of it meets the damage.
    // In that order: what a served pass leaves to a thread behind it can read the page into the cache again.
    store
        .execute_tag_sql_for_test("PRAGMA wal_checkpoint(TRUNCATE)")
        .unwrap();
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(log.with_file_name("store.db"))
        .unwrap();
    file.write_all_at(&[0x5a; 100], 0).unwrap();
    store
        .execute_tag_sql_for_test("PRAGMA shrink_memory")
        .unwrap();
    for (outcome, answer) in [
        (
            pass().await,
            (
                "transform_failed",
                "store: store: storage backend: file is not a database",
            ),
        ),
        (
            look().await,
            (
                "store_load_failed",
                "store: storage backend: file is not a database",
            ),
        ),
    ] {
        let PreparedOutcome::Error { code, message } = outcome else {
            panic!("the damaged file was served");
        };
        assert_eq!((code.as_str(), message.as_str()), answer);
    }
    daemon.shutdown().await;
}

/// B's failed sync leaves appended frames in the kernel log while `explicit_search` still returns
/// A alone.
async fn refuse_b(daemon: &KernelDaemon) -> (serde_json::Value, String) {
    let first = daemon.commit("create-a", vec![insert_decision(1)]).await;
    assert_eq!(state_kind(&first), "available");
    let before = daemon.read_text("explicit_search").await;
    let baseline: serde_json::Value = serde_json::from_str(&before).unwrap();
    assert_eq!(state_kind(&baseline), "available", "{baseline}");
    assert_eq!(object_ids(&baseline), ["decision-object-1"]);

    let log_path = daemon.kernel_log();
    let log_before = std::fs::read(&log_path).unwrap();
    assert!(!log_before.is_empty(), "A stands in the log before B");
    let fault = fail_log_syncs(log_path.parent().unwrap(), 1);
    let refused = daemon.commit("create-b", vec![insert_decision(2)]).await;
    assert_eq!(state_kind(&refused), "unavailable", "{refused}");
    assert_eq!(state_reason(&refused), Some("store_unavailable"));
    assert_eq!(fault.failed(), 1, "the refused commit's sync failed");
    let log = std::fs::read(&log_path).unwrap();
    assert!(
        log.len() > log_before.len() && log.starts_with(&log_before),
        "the refused frames follow the log's last commit"
    );
    assert_eq!(daemon.read_text("explicit_search").await, before);
    assert!(
        std::fs::read(&log_path).unwrap() == log,
        "the read leaves the refused frames as the refusal left them"
    );
    (first, before)
}

/// The restart recovers from the exact log bytes the orderly shutdown preserved, as it does while
/// another opener reads across it, B's refused frames among them. The restarted daemon reads A
/// alone, byte for byte as before B, and writes B, sent again, as a fresh commit.
#[tokio::test]
async fn a_commit_refused_at_a_failed_log_sync_is_absent_after_a_restart() {
    install_faults();
    let daemon = KernelDaemon::start().await;
    let (first, before) = refuse_b(&daemon).await;
    let log_path = daemon.kernel_log();
    let log = std::fs::read(&log_path).unwrap();
    let reader = retained_log::reader_across_a_close(daemon.store().db_path_for_test());
    let data = daemon.shutdown_keeping_data().await;
    drop(reader);
    assert!(
        std::fs::read(&log_path).unwrap() == log,
        "the log the restart recovers from is whole"
    );

    let restarted = KernelDaemon::start_in(data, None).await;
    assert_eq!(
        restarted.read_text("explicit_search").await,
        before,
        "the read after the restart is the read before the refused commit"
    );
    let resent = restarted.commit("create-b", vec![insert_decision(2)]).await;
    assert_eq!(state_kind(&resent), "available", "{resent}");
    assert_eq!(resent["receipt"]["replayed"], false);
    let a = first["receipt"]["commit_seq"].as_i64().unwrap();
    assert_eq!(resent["receipt"]["commit_seq"], a + 1);
    let read = restarted.read("explicit_search", None, None).await;
    assert_eq!(
        object_ids(&read),
        ["decision-object-1", "decision-object-2"]
    );
    restarted.shutdown().await;
}

/// A failed log sync leaves A's successor sequence available for B's retry on the same daemon.
#[tokio::test]
async fn a_commit_refused_at_a_failed_log_sync_is_a_new_commit_when_sent_again_to_the_same_daemon()
{
    install_faults();
    let daemon = KernelDaemon::start().await;
    let (first, _) = refuse_b(&daemon).await;
    let resent = daemon.commit("create-b", vec![insert_decision(2)]).await;
    assert_eq!(state_kind(&resent), "available", "{resent}");
    assert_eq!(resent["receipt"]["replayed"], false);
    let a = first["receipt"]["commit_seq"].as_i64().unwrap();
    assert_eq!(resent["receipt"]["commit_seq"], a + 1);
    let read = daemon.read("explicit_search", None, None).await;
    assert_eq!(
        object_ids(&read),
        ["decision-object-1", "decision-object-2"]
    );
    daemon.shutdown().await;
}
