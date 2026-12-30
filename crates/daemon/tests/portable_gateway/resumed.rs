//! A host's task that is stopped and started again, over the fixture daemon, which can mark a record stale and store one
//! with no label: what the reference client prints of a stale record, and what the example `resumed_task` does behind one
//! and behind a record that is gone.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

use super::label::put;
use super::resumed_task::{FINDING_AGAIN, Task, ended, said};
use super::{ALPHA_ROOT, Daemon, insert_decision};
use crate::support::cargo_build::example_of;

const QUERY: &str = "release caution";

fn example(name: &str) -> PathBuf {
    example_of(&["-p", "portable-conformance"], name)
}

/// The reference client takes the first result whatever its label, so it prints a record that is marked stale as it
/// prints a current one: the content, no word of its own on it, and the status 0.
#[tokio::test]
async fn the_reference_client_prints_a_stale_record_as_current() {
    let daemon = Daemon::start().await;
    let stale = put(&daemon, "ws-alpha", "stale", "release caution, now stale").await;
    daemon
        .dispose(
            Path::new(ALPHA_ROOT),
            &stale.object_id,
            "mark_stale",
            "stale",
        )
        .await;
    let mut command = Command::new(example("reference_client"));
    command
        .args(["ws-alpha", QUERY, env!("CARGO_BIN_EXE_eidnara-host")])
        .arg("gateway")
        .env_clear()
        .env("XDG_DATA_HOME", daemon.fixture.root());
    daemon.await_live_connections(1).await;
    let (code, printed, said) = ended(command);
    assert_eq!((code, said), (0, vec![]));
    let read = printed.last().expect("the Read's line");
    assert_eq!(read["outcome"], "content", "{read}");
    assert_eq!(read["content"]["summary"], "release caution, now stale");
    assert_eq!(read["provenance"]["label"], "outdated", "{read}");
}

/// Behind a record that was marked stale and behind one that was rejected, which reads as `missing`, a task that was
/// stopped finds again. While no unmarked record is left it takes none and exits with 1. Once one is stored it prints that
/// one, though a newer marked record stands ahead of it in the Find. A task that takes an `outdated` record as current
/// fails at the first start of the first row, and one that takes the Find's first result at the second row's second at
/// the latest.
#[tokio::test]
async fn behind_outdated_and_missing_the_task_finds_again_and_takes_an_unmarked_record() {
    let daemon = Daemon::start().await;
    let program = example("resumed_task");
    let rows = [
        (
            "mark_stale",
            "stale",
            "content",
            "only a record marked `outdated` is left; no result",
        ),
        (
            "explicit_reject",
            "rejected",
            "missing",
            "the Find named no result",
        ),
    ];
    for (at, (event, disposition, told, left)) in rows.into_iter().enumerate() {
        let directory = daemon.scratch.path().join(event);
        std::fs::create_dir_all(directory.join(".git")).expect("a checkout");
        let root = directory.canonicalize().expect("the checkout's real path");
        let id = |of: &str| format!("mem_{}", format!("{at}{of}").repeat(16));
        let [used, unmarked, newer] = ["a", "b", "c"].map(id);
        let state_file = daemon.scratch.path().join(format!("{event}.json"));
        let task = Task {
            program: &program,
            principal: None,
            state_file: &state_file,
            directory: &directory,
            query: QUERY,
            data_root: daemon.fixture.root(),
        };
        let first = insert_decision(&used, "release caution, as first decided", json!({}));
        daemon.commit(&root, &used, vec![first]).await;
        daemon.await_live_connections(1).await;
        task.stopped_half_way();
        daemon.dispose(&root, &used, event, disposition).await;
        daemon.await_live_connections(1).await;
        let none = (1, vec![], said(&[FINDING_AGAIN, left]));
        assert_eq!(task.ended(), none, "{event}");

        daemon.verified(&used, &unmarked, "release caution, verified");
        let marked = insert_decision(&newer, "release caution, newer", json!({}));
        daemon.commit(&root, &newer, vec![marked]).await;
        daemon.await_live_connections(1).await;
        let (code, printed, lines) = task.ended();
        assert_eq!((code, lines), (0, said(&[FINDING_AGAIN])), "{event}");
        let [printed] = printed.as_slice() else {
            panic!("one line: {printed:?}");
        };
        assert_eq!(printed["told"], told, "{printed}");
        assert_eq!(printed["key"], unmarked, "{printed}");
        assert_eq!(printed["label"], Value::Null, "{printed}");
        let summary = &printed["content"]["summary"];
        assert_eq!(summary, "release caution, verified", "{printed}");
    }
}
