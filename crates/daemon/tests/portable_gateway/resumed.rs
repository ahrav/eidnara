//! A host's task that is stopped and started again, over the fixture daemon, which can mark a record stale and store one
//! with no label: what the reference client prints of a stale record, and what the example `resumed_task` does behind one
//! and behind a record that is gone.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

use super::captured::ended_plan;
use super::label::put;
use super::own::plant;
use super::resumed_task::{FINDING_AGAIN, Task, ended, is_of_the_log, said};
use super::{ALPHA_ROOT, Daemon, insert_decision};
use crate::support::cargo_build::example_of;

const QUERY: &str = "release caution";

fn example(name: &str) -> PathBuf {
    example_of(&["-p", "portable-conformance"], name)
}

/// The reference client takes the first result whatever its label, so it prints a record that is marked stale as it
/// prints a current one: the content, no word of its own on it, and the status 0. So it prints a plan of the user's that
/// was ended, with what the Read says of it: `lapsed` beside the label.
#[tokio::test]
async fn the_reference_client_prints_a_stale_and_a_lapsed_record_as_it_reads_them() {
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
    let (plan, _) = ended_plan(&daemon).await;
    for (query, label, lapsed) in [
        (QUERY, "outdated", Value::Null),
        ("move retry budget", "inferred", json!(true)),
    ] {
        let mut command = Command::new(example("reference_client"));
        command
            .args(["ws-alpha", query, env!("CARGO_BIN_EXE_eidnara-host")])
            .arg("gateway")
            .env_clear()
            .env("XDG_DATA_HOME", daemon.fixture.root());
        daemon.await_live_connections(1).await;
        let (code, printed, said) = ended(command);
        assert_eq!(code, 0, "{said:?}");
        assert!(said.iter().all(|line| is_of_the_log(line)), "{said:?}");
        let found = printed
            .iter()
            .find_map(|line| line["results"][0]["key"].as_str());
        let first = if label == "outdated" {
            &stale.object_id
        } else {
            &plan
        };
        assert_eq!(found, Some(&**first), "{printed:?}");
        let read = printed.last().expect("the Read's line");
        assert_eq!(read["outcome"], "content", "{read}");
        assert_eq!(read["provenance"]["label"], label, "{read}");
        assert_eq!(read["provenance"]["lapsed"], lapsed, "{read}");
    }
}

/// Behind a record that was marked stale, behind one that has lapsed and behind one that was rejected, which reads as
/// `missing`, a task that was stopped finds again. While no unmarked record is left it takes none and exits with 1. Once one is stored it prints that
/// one, though a newer marked record stands ahead of it in the Find. A task that takes an `outdated` or a lapsed record as
/// current fails at the first start of its row, and one that takes the Find's first result at the last row's second at
/// the latest.
#[tokio::test]
async fn behind_outdated_and_missing_the_task_finds_again_and_takes_an_unmarked_record() {
    let daemon = Daemon::start().await;
    let program = example("resumed_task");
    #[rustfmt::skip]
    let rows = [
        ("mark_stale", "stale", "content", "only a record marked `outdated` is left; no result"),
        ("lapsed", "", "content", "only a record marked `inferred` is left; no result"),
        ("explicit_reject", "rejected", "missing", "the Find named no result"),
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
        let is_lapsed = event == "lapsed";
        let extra = if is_lapsed {
            json!({"source_id": "memory_capture"})
        } else {
            json!({})
        };
        let first = insert_decision(&used, "release caution, as first decided", extra);
        daemon.commit(&root, &used, vec![first]).await;
        daemon.await_live_connections(1).await;
        task.stopped_half_way();
        if is_lapsed {
            let change = json!({"effect": "moot", "session": "s", "message": "m"});
            let record = json!({"source": "memory_capture", "changed_by": change}).to_string();
            let payload = json!({"summary": "release caution, now moot", "rationale": record});
            plant(&daemon, &used, &payload.to_string());
        } else {
            daemon.dispose(&root, &used, event, disposition).await;
        }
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
