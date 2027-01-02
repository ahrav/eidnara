//! The search index beside a store that was put back from an earlier copy, by the README's own way back: the daemon is
//! stopped, its `context` is moved away, a copy takes its place, and the daemon starts.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use daemon::projection_lifecycle::ControlState;
use daemon::search_lifecycle_owner::SearchLifecycleOwner;
use host_runtime::generation::{CurrentProfile, GenerationStore};
use host_runtime::local_embeddings::LocalEmbeddingsComponent;
use serde_json::{Value, json};

use super::claims::materialize;
use super::projection::{self, FAMILIES, SEEDS, places};
use super::route::write;
use super::scene::*;
use super::support::kernel_daemon::{KernelDaemon, StartOptions, commit_request, envelope};

/// Where the lost time ends: the index that holds its text is the current one, or a further rebuild of it is recorded, or
/// that rebuild has its index selected and the one ahead of it stands yet.
#[derive(Debug, Clone, Copy)]
enum Cut {
    Current,
    Recorded,
    Selected,
}

/// A daemon over `data`, with a model for the index or with none, where no index is built.
async fn started(data: tempfile::TempDir, has_model: bool) -> KernelDaemon {
    let lane = (!has_model).then(|| LocalEmbeddingsComponent::unsupported("no lane"));
    KernelDaemon::start_with(StartOptions {
        data: Some(data),
        lane,
        ..StartOptions::default()
    })
    .await
}

fn run(program: &str, args: &[&Path]) {
    let flag = (program == "cp").then_some("-a");
    let ended = Command::new(program).args(flag).args(args).status();
    assert!(ended.unwrap().success(), "{program} {args:?}");
}

/// Has a further rebuild recorded and ends the daemon at `cut`.
async fn cut_at(daemon: KernelDaemon, cut: Cut) -> tempfile::TempDir {
    if !matches!(cut, Cut::Current) {
        let is_current = |owner: &SearchLifecycleOwner| {
            matches!(owner.lifecycle_record(), ControlState::Current(_)).then_some(())
        };
        daemon.hold_slice(is_current).await;
        let request = envelope("search.lifecycle.rebuild", daemon.project(), json!({}));
        let recorded = daemon.call(request).await;
        assert_eq!(recorded["kind"], "recorded", "{recorded}");
        let owner = daemon.handler().search_lifecycle().unwrap();
        assert!(is_current(&owner).is_none());
    }
    if matches!(cut, Cut::Selected) {
        let root = daemon.data_home().to_owned();
        let is_selected = move |owner: &SearchLifecycleOwner| {
            let ControlState::Intent(intent) = owner.lifecycle_record() else {
                return None;
            };
            let generations = GenerationStore::open(Some(&root)).ok()?;
            let selected = generations.read_search_current().ok()?;
            (selected == CurrentProfile::Current(intent.staged_seed_digest?)).then_some(())
        };
        daemon.hold_slice(is_selected).await;
    }
    daemon.shutdown_keeping_data().await
}

/// Behind the way back the index of the lost time stands beside a store that knows nothing of it, also once the store has
/// written as many commits as that time had. Until the daemon has built the index anew, a delete of a workspace that the
/// store holds nothing of is `pending`, as is the erase of one memory, and each time that one is `done` no file holds the
/// text of the lost time. The daemon builds it anew by itself, wherever the lost time ended, twice in a row, and the store
/// then keeps one consumer of the index. Where the model is missing no index is built, and no delete says `done`.
///
/// Rejects a check that goes by the number of the commit, a rebuild that waits for the consumer of a lost index, and a
/// record of the lost time that no slice ends.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_delete_beside_the_index_of_a_lost_time_waits_until_it_is_built_anew() {
    let elsewhere = tempfile::tempdir().unwrap();
    let elsewhere = std::fs::canonicalize(elsewhere.path()).unwrap();
    for cut in [Cut::Current, Cut::Recorded, Cut::Selected] {
        let daemon = projection::start().await;
        write(&daemon, "kept", vec![insert("kept", "kept")]).await;
        materialize(&daemon.store());
        projection::rebuild(&daemon).await;
        let mut data = daemon.shutdown_keeping_data().await;
        let beside = tempfile::tempdir().unwrap();
        let context = data.path().join("eidnara/context");
        run("cp", &[&context, &beside.path().join("copy")]);

        for round in 0..2 {
            let case = format!("{cut:?} {round}");
            let daemon = started(data, true).await;
            let route = daemon.bind_root(9, &elsewhere).await;
            let lost = commit_request(&elsewhere, "lost", "lost", vec![insert("lost", "lost")]);
            let answer = daemon.call_on(route, lost).await;
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
            materialize(&daemon.store());
            projection::rebuild(&daemon).await;
            let root = daemon.data_home().to_owned();
            let texts = needles(&root, &["lost"]);
            assert_eq!(places(&root, &texts), BTreeSet::from([FAMILIES, SEEDS]));
            data = cut_at(daemon, cut).await;
            let lost_tip: i64 = (kernel(&root))
                .query_row("SELECT MAX(commit_seq) FROM commit_log", [], |row| {
                    row.get(0)
                })
                .unwrap();

            run(
                "mv",
                &[&context, &beside.path().join(format!("away-{round}"))],
            );
            run("cp", &[&beside.path().join("copy"), &context]);

            let delete = commit_request(
                &elsewhere,
                "delete",
                "delete",
                vec![json!({"op": "erase_project", "operator_id": OPERATOR})],
            );
            let ask = async |daemon: &KernelDaemon| -> [Value; 2] {
                let route = daemon.bind_root(9, &elsewhere).await;
                let of_all = daemon.call_on(route, delete.clone()).await;
                let of_one = write(daemon, "erase", vec![erase("late")]).await;
                [of_all, of_one].map(|answer| erased(&answer).clone())
            };
            let daemon = started(data, false).await;
            write(&daemon, "late", vec![insert("late", "late")]).await;
            for filler in 0.. {
                if daemon.tip() > lost_tip + 1 {
                    break;
                }
                let id = format!("filler-{filler}");
                write(&daemon, &id, vec![insert(&id, &id)]).await;
            }
            let waits = pending("search_projection");
            assert_eq!(ask(&daemon).await, [waits.clone(), waits], "{case}");
            assert!(!places(&root, &texts).is_empty(), "{case}");
            materialize(&daemon.store());
            data = daemon.shutdown_keeping_data().await;

            let daemon = started(data, true).await;
            let until = Instant::now() + Duration::from_secs(60);
            while ask(&daemon).await != [done(), done()] {
                assert!(Instant::now() < until, "{case}: {:?}", ask(&daemon).await);
                materialize(&daemon.store());
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            assert_gone(&root, &texts);
            let consumers =
                "SELECT COUNT(*) FROM outbox_consumers WHERE consumer_id LIKE 'search-projection%'";
            let consumers: i64 = (kernel(&root))
                .query_row(consumers, [], |row| row.get(0))
                .unwrap();
            assert_eq!(consumers, 1, "{case}");
            data = daemon.shutdown_keeping_data().await;
            run(
                "mv",
                &[&context, &beside.path().join(format!("behind-{round}"))],
            );
            run("cp", &[&beside.path().join("copy"), &context]);
        }
    }
}
