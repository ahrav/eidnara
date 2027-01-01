//! Outside seat h491 (explore, fields; statement O3.5, "deletion followed by a rebuild"): what the search projection's
//! files, which name a state of the Kernel store by its incarnation id and a commit number, say of that state behind
//! `KernelStore::restore`. A restore keeps the incarnation id and takes the commit numbers back, and the commits behind
//! it use the same numbers again. Each test builds a family in a history that a restore then takes back, lets the store
//! reach the number of the family's snapshot again by commits that write no record, asks the erase or the delete what
//! it says beside the family's file, which still holds the text, and goes on through the rebuild that the restore
//! earns.
//!
//! Each test prints one line a step to standard error, opening `h491`, with the store's tip, the snapshot of each
//! family that stands, the answer's `erase` member and the places under the data root that hold a piece of the text.
//!
//! `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test workspace_lifecycle -E 'test(/^history::/)' --no-capture`

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::intent;
use daemon::projection_lifecycle::ControlState;
use daemon::search_lifecycle_owner::SearchLifecycleOwner;
use kernel::{BackupRequest, KernelStore};
use serde_json::{Value, json};

use super::claims::materialize;
use super::delete::delete;
use super::projection::{self, FAMILIES, SEEDS};
use super::route::write;
use super::scene::*;
use super::support::data_files::scan;
use super::support::kernel_daemon::{KernelDaemon, envelope};

/// A backup of the store in a directory of its own, taken while no evidence is live, so that no pin of it stands.
fn backup(store: &KernelStore) -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let private = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(directory.path(), private).unwrap();
    let request = BackupRequest {
        destination_directory: directory.path().to_owned(),
        deadline: Instant::now() + Duration::from_secs(30),
        capture_pin_expires_at: None,
    };
    let manifest = store.backup(request).unwrap();
    assert_eq!(manifest.capture_pin_id, None, "no evidence is live");
    let taken = std::fs::read_dir(directory.path()).unwrap().next();
    let taken = taken.unwrap().unwrap().path();
    (directory, taken)
}

/// The snapshot commit of each family that stands under `root`, as its certificate names it; none ahead of the first
/// family.
fn snapshots(root: &Path) -> Vec<i64> {
    let mut found = Vec::new();
    let Ok(families) = std::fs::read_dir(root.join(FAMILIES)) else {
        return found;
    };
    for entry in families {
        let certificate = entry.unwrap().path().join("bootstrap.json");
        let Ok(bytes) = std::fs::read(&certificate) else {
            continue;
        };
        let bootstrap: Value = serde_json::from_slice(&bytes).unwrap();
        found.push(bootstrap["seed"]["snapshot_commit_seq"].as_i64().unwrap());
    }
    found.sort_unstable();
    found
}

/// The places under `root` that hold the first 40 bytes of `text`, as [`scan`] names them, less the digests.
fn places(root: &Path, text: &str) -> Vec<String> {
    let found = scan(root, &text[..40], &[]);
    (found.into_iter())
        .filter(|place| place.ends_with(": value"))
        .collect()
}

/// One line of the record: the step, the store's tip, the families' snapshots, the answer and where the text stands.
fn line(daemon: &KernelDaemon, step: &str, answer: Option<&Value>, text: &str) -> Vec<String> {
    let root = daemon.data_home();
    let places = places(root, text);
    let families = places.iter().filter(|place| place.starts_with(FAMILIES));
    eprintln!(
        "h491 | {step} | tip {} | family snapshots {:?} | erase {} | places {} (in families {}) | {places:?}",
        daemon.tip(),
        snapshots(root),
        answer.map_or("-".to_owned(), |answer| answer["erase"].to_string()),
        places.len(),
        families.count(),
    );
    places
}

/// The daemon of `projection::start` once its first family stands: the loop is held at the first slice that finds the
/// lifecycle's record Current, so that a backup taken next holds that family's consumer, as a daemon that has run for a
/// minute holds one. Without the wait the backup falls ahead of or behind the registration by the host's load.
async fn started() -> KernelDaemon {
    let daemon = projection::start().await;
    let current = |owner: &SearchLifecycleOwner| {
        matches!(owner.lifecycle_record(), ControlState::Current(_)).then_some(())
    };
    daemon.hold_slice(current).await;
    let held = consumers(daemon.data_home());
    assert!(
        held.iter()
            .any(|(consumer, _)| consumer == "search-projection"),
        "{held:?}"
    );
    daemon
}

/// Commits that write no record, until the store's tip is `through`.
fn reach(daemon: &KernelDaemon, through: i64) {
    let store = daemon.store();
    while daemon.tip() < through {
        let key = format!("h491-fill-{}", daemon.tip());
        store.commit(intent(&key), |_| Ok(String::new())).unwrap();
    }
}

/// A project's delete beside a family of a history that a restore took back: the restored store holds nothing of the
/// project, the family's file holds the project's text. Behind the restore the delete is `pending` with the projection
/// as its cause, and it is still `pending` once the store's tip stands at or above the family's snapshot number, by
/// commits of its own history that never held the text: the family was built from no state of this history. Behind
/// the rebuild that the restore earns the same request answers `done`, and no file of a projection holds the text. It
/// rejects a look that takes a family for the store's own by the number of its snapshot alone, and a rebuild behind a
/// restore that does not end.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_delete_stays_pending_beside_a_family_of_a_history_that_a_restore_took_back() {
    let daemon = started().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let text = prose("note", 12);
    let (_directory, taken) = backup(&store);
    line(
        &daemon,
        "delete: backup taken, nothing of the project",
        None,
        &text,
    );
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    projection::rebuild(&daemon).await;
    let built = line(&daemon, "delete: note written, family built", None, &text);
    assert!(
        built.iter().any(|place| place.starts_with(FAMILIES)),
        "{built:?}"
    );
    let snapshot = *snapshots(root).last().unwrap();

    store.restore(&taken).unwrap();
    line(&daemon, "delete: store restored", None, &text);
    let below = write(&daemon, "delete", vec![delete()]).await;
    line(
        &daemon,
        "delete: asked behind the restore",
        Some(&below),
        &text,
    );
    assert_eq!(below["erase"], pending("search_projection"));

    reach(&daemon, snapshot);
    materialize(&store);
    let reached = write(&daemon, "delete", vec![delete()]).await;
    let stands = line(
        &daemon,
        "delete: asked with the tip at or above the snapshot's number",
        Some(&reached),
        &text,
    );
    assert!(
        stands.iter().any(|place| place.starts_with(FAMILIES)),
        "{stands:?}"
    );
    assert_eq!(reached["erase"], pending("search_projection"), "{stands:?}");

    // The rebuild that the restore earns, by the lifecycle's own loop with the claim consumer run ahead of each slice as
    // the daemon's loop runs it, and the same request repeated behind each slice: `done` comes, and not while a file of
    // a projection holds the text.
    let mut answers = Vec::new();
    for slice in 1..=8 {
        materialize(&store);
        daemon.hold_slice(|_| Some(())).await;
        let repeated = write(&daemon, "delete", vec![delete()]).await;
        let step = format!("delete: repeated behind slice {slice} of the lifecycle's loop");
        let stands = line(&daemon, &step, Some(&repeated), &text);
        let projected = (stands.iter())
            .filter(|place| place.starts_with(FAMILIES) || place.starts_with(SEEDS))
            .count();
        answers.push((repeated["erase"].clone(), projected));
        if repeated["erase"] == done() {
            break;
        }
    }
    let (last, projected) = answers.last().unwrap();
    assert_eq!((last, *projected), (&done(), 0), "{answers:?}");
    let held_back =
        (answers.iter()).all(|(answer, projected)| *answer != done() || *projected == 0);
    assert!(held_back, "{answers:?}");
    // What stands behind `done`, and what the store's maintenance takes two hours on. Where a restore does not end the
    // artifacts that only the history it took back named, the artifact that this history published from the text is
    // left for this pass: no row of the restored store names it, and the collector takes such a file an hour behind
    // its last change.
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let later = i64::try_from(now.unwrap().as_millis()).unwrap() + 2 * 60 * 60 * 1000;
    let maintained = store
        .run_staging_maintenance(later)
        .map(|result| result.artifact_gc);
    eprintln!("h491 | delete: the store's maintenance two hours on | {maintained:?}");
    line(&daemon, "delete: behind that maintenance", None, &text);
    daemon.shutdown().await;
}

/// One record's erase beside a family of a history that a restore took back: the backup holds the record, unpublished;
/// the history behind it published the record and built a family that holds its text; the restore takes that history
/// back, and the erase lands in the history that follows. Once the store's tip stands at or above the number of the
/// family's snapshot the erase is still `pending` with the projection as its cause, since that file holds the erased
/// text; behind the rebuild that the restore earns it is `done`, with the text in no file of a projection. It rejects
/// the same looks as the test above, for the operation whose `done` Section 7.16 words with no restore.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_erase_stays_pending_beside_a_family_of_a_history_that_a_restore_took_back() {
    let daemon = started().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let text = prose("note", 12);
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let (_directory, taken) = backup(&store);
    line(&daemon, "erase: note written, backup taken", None, &text);
    materialize(&store);
    write(&daemon, "kept", vec![insert("kept", "kept")]).await;
    materialize(&store);
    projection::rebuild(&daemon).await;
    let built = line(&daemon, "erase: note published, family built", None, &text);
    assert!(
        built.iter().any(|place| place.starts_with(FAMILIES)),
        "{built:?}"
    );
    let snapshot = *snapshots(root).last().unwrap();

    store.restore(&taken).unwrap();
    line(&daemon, "erase: store restored", None, &text);
    let below = write(&daemon, "erase", vec![erase("note")]).await;
    line(
        &daemon,
        "erase: asked behind the restore",
        Some(&below),
        &text,
    );
    materialize(&store);

    reach(&daemon, snapshot);
    // The caller repeats the request, as Section 7.16 has it do behind `pending`, with the claim consumer run between.
    let mut asked = Vec::new();
    for repeat in 1..=4 {
        materialize(&store);
        let reached = write(&daemon, "erase", vec![erase("note")]).await;
        let step =
            format!("erase: asked with the tip at or above the snapshot's number, repeat {repeat}");
        let stands = line(&daemon, &step, Some(&reached), &text);
        asked.push((reached["erase"].clone(), stands));
    }
    for (answer, stands) in asked {
        assert!(
            stands.iter().any(|place| place.starts_with(FAMILIES)),
            "{stands:?}"
        );
        assert_eq!(answer, pending("search_projection"), "{stands:?}");
    }

    // The rebuild that the restore earns, as in the test above, and the same erase repeated behind each slice: `done`
    // comes, and not while a file of a projection holds the text.
    let mut answers = Vec::new();
    for slice in 1..=8 {
        materialize(&store);
        daemon.hold_slice(|_| Some(())).await;
        materialize(&store);
        let repeated = write(&daemon, "erase", vec![erase("note")]).await;
        let step = format!("erase: repeated behind slice {slice} of the lifecycle's loop");
        let stands = line(&daemon, &step, Some(&repeated), &text);
        let projected = (stands.iter())
            .filter(|place| place.starts_with(FAMILIES) || place.starts_with(SEEDS))
            .count();
        answers.push((repeated["erase"].clone(), projected));
        if repeated["erase"] == done() {
            break;
        }
    }
    let (last, projected) = answers.last().unwrap();
    assert_eq!((last, *projected), (&done(), 0), "{answers:?}");
    let held_back =
        (answers.iter()).all(|(answer, projected)| *answer != done() || *projected == 0);
    assert!(held_back, "{answers:?}");
    daemon.shutdown().await;
}

/// The consumers that the Kernel store under `root` holds, each with its checkpoint.
fn consumers(root: &Path) -> Vec<(String, i64)> {
    let store = kernel(root);
    let sql = "SELECT consumer_id,checkpoint_commit_seq FROM outbox_consumers ORDER BY consumer_id";
    let mut statement = store.prepare(sql).unwrap();
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
    rows.unwrap().map(Result::unwrap).collect()
}

/// The search lifecycle's progress and record as the daemon's route tells them.
async fn status(daemon: &KernelDaemon) -> String {
    let request = envelope("search.lifecycle.status", daemon.project(), json!({}));
    let status = daemon.call(request).await;
    format!("{} {}", status["progress"], status["record"])
}

/// A record of what the daemon's lifecycle does by itself with a family of a history that a restore took back, where the
/// backup was taken ahead of the replacement that built the family: the consumers that the store holds and the
/// lifecycle's status ahead of the restore, behind it, once the store has reached the family's snapshot number again,
/// and behind each of ten slices of the lifecycle's loop, with the claim consumer run ahead of each as the daemon's own
/// loop runs it. It asserts that the family holds the text ahead of the restore, and that the rebuild which the restore
/// earns reaches Current within those slices.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn the_rebuild_behind_a_restore_reaches_current_beside_a_family_that_an_earlier_rebuild_built()
 {
    let daemon = started().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let text = prose("note", 12);
    let (_directory, taken) = backup(&store);
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    projection::rebuild(&daemon).await;
    let built = line(&daemon, "loop: note written, family built", None, &text);
    assert!(
        built.iter().any(|place| place.starts_with(FAMILIES)),
        "{built:?}"
    );
    let snapshot = *snapshots(root).last().unwrap();
    let say = async |step: &str| {
        let (tip, consumers) = (daemon.tip(), consumers(root));
        let status = status(&daemon).await;
        eprintln!("h491q | {step} | tip {tip} | consumers {consumers:?} | {status}");
        status
    };
    say("ahead of the restore").await;
    store.restore(&taken).unwrap();
    say("behind the restore").await;
    reach(&daemon, snapshot);
    say("at the snapshot's number").await;
    write(&daemon, "other", vec![insert("other", "other")]).await;
    let mut last = String::new();
    for slice in 1..=10 {
        // The daemon of these tests runs no claim maintenance, so the claim consumer is run here ahead of each slice.
        materialize(&store);
        daemon.hold_slice(|_| Some(())).await;
        last = say(&format!("behind slice {slice} of the lifecycle's loop")).await;
    }
    let stands = line(&daemon, "loop: behind slice 10", None, &text);
    assert!(
        last.contains(r#""cause":"KernelRestored""#) && last.contains(r#""state":"current""#),
        "the rebuild did not reach Current: {last}; the text stands in {stands:?}"
    );
    daemon.shutdown().await;
}
