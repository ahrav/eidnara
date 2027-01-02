//! A host's task that is stopped and started again, over the fixture daemon, which can mark a record stale and store one
//! with no label: what the reference client prints of a stale record, and what the example `resumed_task` does behind one
//! and behind a record that is gone.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

use super::captured::{PLAN, ended_plan};
use super::label::put;
use super::read::supersede;
use super::resumed_task::{
    CHANGED, FINDING_AGAIN, LAPSED_AGAIN, OUTDATED_AGAIN, OVER, Task, ended, is_of_the_log, said,
};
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
    let of_plan = format!("User stated: {PLAN}");
    for (query, label, lapsed, summary) in [
        (QUERY, "outdated", Value::Null, "release caution, now stale"),
        ("move retry budget", "inferred", json!(true), &of_plan),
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
        assert_eq!(read["content"]["summary"], summary, "{read}");
        assert_eq!(read["provenance"]["label"], label, "{read}");
        assert_eq!(read["provenance"]["lapsed"], lapsed, "{read}");
    }
}

/// Behind a record that was marked stale, behind one that has lapsed and behind one that was rejected, which reads as
/// `missing`, a task that was stopped finds again. What lapses gets a new revision, as capture gives it one, so the task
/// learns of it behind a `changed`. While no unmarked record is left it takes none and exits with 1, and it
/// sends nobody to a start anew for one that is stale or has lapsed. Once one is stored it prints that one, though a newer
/// marked record stands ahead of it in the Find. A task that takes an `outdated` or a lapsed record as current fails at the
/// first start of its row, and one that takes the Find's first result at the last row's second at the latest.
#[tokio::test]
async fn behind_outdated_and_missing_the_task_finds_again_and_takes_an_unmarked_record() {
    let daemon = Daemon::start().await;
    let program = example("resumed_task");
    #[rustfmt::skip]
    let rows = [
        ("mark_stale", "stale", "content", &[OUTDATED_AGAIN][..], "only a record marked `outdated` is left; no result"),
        ("lapsed", "", "changed", &[CHANGED, LAPSED_AGAIN], OVER),
        ("explicit_reject", "rejected", "missing", &[FINDING_AGAIN], "the Find named no result"),
    ];
    for (at, (event, disposition, told, again, left)) in rows.into_iter().enumerate() {
        let directory = daemon.scratch.path().join(event);
        std::fs::create_dir_all(directory.join(".git")).expect("a checkout");
        let root = directory.canonicalize().expect("the checkout's real path");
        let id = |of: &str| format!("mem_{}", format!("{at}{of}").repeat(16));
        let [used, unmarked, newer, over] = ["a", "b", "c", "d"].map(id);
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
            let mut moot = supersede(&used, &over, "release caution, now moot", 2);
            moot["spec"]["source_id"] = json!("memory_capture");
            moot["spec"]["payload"]["rationale"] = json!(record);
            daemon.commit(&root, &over, vec![moot]).await;
        } else {
            daemon.dispose(&root, &used, event, disposition).await;
        }
        daemon.await_live_connections(1).await;
        let none = (1, vec![], said(&[again, &[left]].concat()));
        assert_eq!(task.ended(), none, "{event}");

        let head = if is_lapsed { &over } else { &used };
        daemon.verified(head, &unmarked, "release caution, verified");
        let marked = insert_decision(&newer, "release caution, newer", json!({}));
        daemon.commit(&root, &newer, vec![marked]).await;
        daemon.await_live_connections(1).await;
        let (code, printed, lines) = task.ended();
        assert_eq!((code, lines), (0, said(again)), "{event}");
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

/// A second start in another checkout, where the saved pair reads `missing` though its record stands, and one under
/// another data root, whose daemon holds another text under the saved key for the same checkout, end with 1, name what
/// differs and print no record. With a state that keeps nothing of the first start the same two starts print those texts,
/// so each memory is reached here. A task that finds again behind every `missing` prints the other checkout's record, and
/// one that compares behind a `missing` alone the second root's. One that follows a link ahead of the `..` behind it takes
/// the two checkouts for one. The folder that the first start named is another project once a `.git` came to stand in it.
/// Started again in the first checkout through a link, and in another folder of it, the task prints its record.
#[tokio::test]
async fn in_another_checkout_or_under_another_data_root_the_task_prints_no_record() {
    let (daemon, second) = (Daemon::start().await, Daemon::start().await);
    let program = example("resumed_task");
    let scratch = daemon.scratch.path();
    let [first, other] = ["first", "other"].map(|name| {
        std::fs::create_dir_all(scratch.join(name).join(".git")).expect("a checkout");
        let directory = scratch.join(name).canonicalize();
        directory.expect("the checkout's real path")
    });
    let [own, others, roots] =
        ["own", "other", "root's"].map(|of| format!("release caution, {of}"));
    let [used, anchor, unmarked] = ["d", "e", "f"].map(|of| format!("mem_{}", of.repeat(32)));
    for (daemon, root, id, text) in [
        (&daemon, &first, &used, &own),
        (&daemon, &other, &anchor, &others),
        (&second, &first, &used, &roots),
    ] {
        let decision = insert_decision(id, text, json!({}));
        daemon.commit(root, id, vec![decision]).await;
        daemon.await_live_connections(1).await;
    }
    // The second half takes no marked record of a Find.
    daemon.verified(&anchor, &unmarked, &others);
    let [state_file, bare] = ["moved.json", "bare.json"].map(|name| scratch.join(name));
    // Followed ahead of its `..`, this spelling of the first checkout names the other one.
    std::fs::create_dir(other.join("in")).expect("a folder of the other checkout");
    let [link, src, folded, tests] =
        ["link", "first/src", "first/src/out/..", "first/tests"].map(|name| scratch.join(name));
    for folder in [&src, &tests] {
        std::fs::create_dir(folder).expect("a folder of the first checkout");
    }
    std::os::unix::fs::symlink(other.join("in"), src.join("out")).expect("a link out of it");
    std::os::unix::fs::symlink(&first, &link).expect("a link to the first checkout");
    let task = |state_file, directory, data_root| Task {
        program: &program,
        principal: None,
        state_file,
        directory,
        query: QUERY,
        data_root,
    };
    let (root, second_root) = (daemon.fixture.root(), second.fixture.root());
    let state = task(&state_file, &folded, root).stopped_half_way();
    let mut state: Value = serde_json::from_str(&state).expect("the state is JSON");
    state.as_object_mut().expect("an object").remove("first");
    std::fs::write(&bare, state.to_string()).expect("a state of the pair and the query");
    std::fs::create_dir(src.join(".git")).expect("a checkout inside the first one");
    for (directory, data_root, what) in [
        (&other, root, "directory"),
        (&src, root, "directory"),
        (&first, second_root, "data root"),
    ] {
        let line = format!("this start names another {what} than the first start's; no result");
        let end = task(&state_file, directory, data_root).ended();
        assert_eq!(end, (1, vec![], said(&[&line])));
    }
    for (state_file, directory, data_root, told, text) in [
        (&state_file, &link, root, "content", &own),
        (&state_file, &tests, root, "content", &own),
        (&bare, &other, root, "missing", &others),
        (&bare, &first, second_root, "content", &roots),
    ] {
        daemon.await_live_connections(1).await;
        let (code, printed, lines) = task(state_file, directory, data_root).ended();
        assert_eq!((code, printed.len()), (0, 1), "{lines:?}");
        assert_eq!(printed[0]["told"], told, "{printed:?}");
        assert_eq!(printed[0]["content"]["summary"], **text, "{printed:?}");
    }
}
