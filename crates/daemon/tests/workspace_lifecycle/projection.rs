//! The search projection's files: the selected family, the seed it was staged from, and the database of a build.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use daemon::claim_sources::ClaimMaterializer;
use daemon::projection_gates::ProjectionHook;
use daemon::projection_lifecycle::{ControlState, ProjectionLifecycle};
use kernel::KernelStore;
use serde_json::json;

use super::claims::{NOW, late_publisher, materialize};
use super::route::write;
use super::scene::*;
use super::support::embedding_fixtures::{identity, kernel_incarnation_id};
use super::support::kernel_daemon::{KernelDaemon, envelope};
use super::support::projection_gate::{campaign_json, manifest_json, write_records};

/// The places a projection's database stands in, below the data root.
const FAMILIES: &str = "search-families/";
const SEEDS: &str = "eidnara/lifecycle/generations/";
const REPLACEMENT: &str = "search-lifecycle/replacement/";

/// The daemon whose lifecycle owner may build a projection, with the claim consumer registered.
async fn start() -> KernelDaemon {
    let data = tempfile::tempdir().unwrap();
    let context = data.path().join("eidnara").join("context");
    drop(KernelStore::open(context.join("kernel")).unwrap());
    let identity = identity(&kernel_incarnation_id(&context));
    let hooks = manifest_json(&identity, &ProjectionHook::ALL);
    write_records(data.path(), &hooks, &campaign_json(&identity));
    let daemon = KernelDaemon::start_in(data, None).await;
    ClaimMaterializer::register(&daemon.store(), NOW).unwrap();
    daemon
}

/// Waits until the daemon's own slices have brought the attempt, or any where none is named, to the current family.
async fn current(daemon: &KernelDaemon, attempt: Option<&str>) {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        // A slice holds the record's lock while it runs.
        let state = ProjectionLifecycle::open(daemon.data_home()).map(|record| record.read());
        if matches!(&state, Ok(ControlState::Current(intent))
            if attempt.is_none_or(|attempt| attempt == intent.attempt_id))
        {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "{attempt:?} is not current: {state:?}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Has the operator's request rebuild the projection, behind the first build, which the daemon registers itself.
async fn rebuild(daemon: &KernelDaemon) {
    current(daemon, None).await;
    let request = envelope("search.lifecycle.rebuild", daemon.project(), json!({}));
    let recorded = daemon.call(request).await;
    assert_eq!(recorded["kind"], "recorded", "{recorded}");
    current(daemon, recorded["attempt_id"].as_str()).await;
}

/// The projection's places that hold a text.
fn places(root: &Path, texts: &[Needles]) -> BTreeSet<&'static str> {
    let files = standing(root, texts);
    let place = |place: &&str| files.iter().any(|(file, _)| file.starts_with(*place));
    [FAMILIES, SEEDS, REPLACEMENT]
        .into_iter()
        .filter(place)
        .collect()
}

/// LC1 with a projection: the text stands in the selected family and in the seed it was staged from, and the erase
/// answers `pending` with the projection as its cause, whatever else is open, until the caller has it rebuilt. The
/// erase starts no rebuild. Then the claim consumer and the log are clear, and a repeat answers `done`.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_erase_waits_for_the_projection_to_be_rebuilt() {
    let daemon = start().await;
    let store = daemon.store();
    write(
        &daemon,
        "notes",
        vec![insert("note", "note"), insert("kept", "kept")],
    )
    .await;
    materialize(&store);
    rebuild(&daemon).await;
    let root = daemon.data_home();
    let (texts, kept) = (needles(root, &["note"]), needles(root, &["kept"]));
    let all = BTreeSet::from([FAMILIES, SEEDS]);
    assert_eq!(places(root, &texts), all);

    let first = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(first["erase"], pending("search_projection"));
    materialize(&store);
    let second = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(second["erase"], pending("search_projection"));
    assert_eq!(places(root, &texts), all);

    rebuild(&daemon).await;
    materialize(&store);
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert_gone(root, &texts);
    assert_eq!(places(root, &kept), all);
    daemon.shutdown().await;
}

/// A family built behind the erase can hold the text too: one built while a late publication of it was live. Its
/// snapshot stands behind the erase's commit and ahead of the descriptor's end, and the erase asks for another.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_projection_that_took_up_a_late_publication_is_pending() {
    let daemon = start().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let texts = needles(daemon.data_home(), &["note"]);
    let publish = late_publisher(&daemon, "note");
    let first = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(first["erase"]["state"], "pending");
    publish();
    rebuild(&daemon).await;
    assert!(!places(daemon.data_home(), &texts).is_empty());
    materialize(&store);
    let second = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(second["erase"], pending("search_projection"));

    rebuild(&daemon).await;
    materialize(&store);
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert_gone(daemon.data_home(), &texts);
    daemon.shutdown().await;
}

/// A projection's file whose origin the daemon cannot tell is `pending` in each of the three places: a database of a
/// build in work, one of a staging that was cut before its report, and a family whose certificate is lost. Without
/// the file the same directories hold no projection.
#[tokio::test]
async fn a_projection_file_of_unknown_origin_is_pending() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let root = daemon.data_home();
    for (place, database) in [
        (FAMILIES, "lost/search/search.sqlite"),
        (FAMILIES, "lost/search/search.sqlite-wal"),
        (SEEDS, "tmp-0123456789abcdef/search.sqlite"),
        (REPLACEMENT, "search/search.sqlite"),
    ] {
        let database = root.join(place).join(database);
        std::fs::create_dir_all(database.parent().unwrap()).unwrap();
        std::fs::write(&database, b"").unwrap();
        let answer = write(&daemon, "erase", vec![erase("note")]).await;
        assert_eq!(
            answer["erase"],
            pending("search_projection"),
            "{database:?}"
        );
        std::fs::remove_file(&database).unwrap();
        let answer = write(&daemon, "erase", vec![erase("note")]).await;
        assert_eq!(answer["erase"], done(), "{database:?}");
    }
}
