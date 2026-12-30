//! What an end leaves of evidence (issue #2025): a deletion followed by a rebuild, and equal bytes under two grants. And
//! what an erase of one record or a delete of a project's memory does with the source message that an erased record
//! cited (issue #2286): it ends the message where no live row cites it any more.
//!
//! An end is an erase of one record, an expiry, or the delete of a session. The daemon runs in the test's process, so
//! that a sweep and the collector take their clock from the test. A capture is published as the daemon's own source
//! capture publishes one. Every planted text is of made-up words.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use daemon::claim_sources::ClaimMaterializer;
use daemon::harness_sources::{
    HARNESS_CAPTURE_RETENTION_MS, Harness, SessionIdentity, SourcePublisher, opencode_units,
};
use daemon::kernel_route_fixtures::{
    ensure_domain, ensure_route_scope, ingest_request, intent, memory_decision_spec, sha256_hex,
};
use daemon::memory_reviewer::lifecycle::sweep_and_sample;
use daemon::projection_lifecycle::{Cause, ControlState};
use daemon::search_lifecycle_owner::{CLAIM_SLICE_BOUNDS, SearchLifecycleOwner};
use kernel::applicability::EvalBudget;
use kernel::source_identity::OccurrenceClass;
use kernel::{
    ArtifactErrorKind, ArtifactHandle, ArtifactIngestRequest, ArtifactStorageStep, DecisionSpec,
    KernelStore, LiveDescriptor, ProviderEgress, Sensitivity,
};
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};

use super::claims::{
    NOW, OBJECTS, cite, claims_intent, erased_record, erased_under, evidence_of, live, materialize,
    materialize_within, object, published, spend_claims_key,
};
use super::delete::{bind_as, delete};
use super::projection::{FAMILIES, REPLACEMENT, SEEDS, rebuild, start_as};
use super::route::{approve, state, write};
use super::scene::*;
use super::support::data_files::{holding, rows_holding};
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, retire_decision,
};
use super::support::memory_reviewer_forms::live_descriptors;
use super::support::memory_reviewer_publish::now_ms;

const DAY_MS: i64 = 24 * 60 * 60 * 1000;
/// From the time a capture is observed: past its deadline and that of a capture observed a day later. The 14 days that the
/// collector gives an object count from the commit of the end, by the host's clock, and are over by then.
const PAST_DEADLINES_MS: i64 = HARNESS_CAPTURE_RETENTION_MS + 2 * DAY_MS;

/// Publishes `text` as the user message `id` of the session [`SESSION`] in the workspace `project`, observed at `at`.
fn capture(store: &KernelStore, project: &Path, id: &str, text: &str, at: i64) -> ArtifactHandle {
    capture_in(SESSION, store, project, (id, text), at)
}

/// [`capture`] of a message of the session `in_session`.
fn capture_in(
    in_session: &str,
    store: &KernelStore,
    project: &Path,
    (id, text): (&str, &str),
    at: i64,
) -> ArtifactHandle {
    let message = json!({
        "info": {"id": id, "sessionID": in_session, "role": "user", "time": {"created": 100}},
        "parts": [{"type": "text", "text": text}],
    });
    capture_one(store, project, &message, text, at)
}

/// Publishes the one unit of OpenCode's `message`, whose text is `text`, as [`capture`] does.
fn capture_one(
    store: &KernelStore,
    project: &Path,
    message: &Value,
    text: &str,
    at: i64,
) -> ArtifactHandle {
    let info = |member: &str| message["info"][member].as_str().expect("an id");
    let id = info("id");
    let domain = "harness-capture";
    let mut route = None;
    let seeded = store.commit(
        intent(&format!("{}:{id}:{}", info("sessionID"), project.display())),
        |envelope| {
            ensure_domain(envelope, domain)?;
            route = Some(ensure_route_scope(envelope, project)?);
            Ok(String::new())
        },
    );
    seeded.expect("the domain and the scope");
    let (project_id, scope) = route.expect("the route's project");
    let session = SessionIdentity {
        project_id,
        harness: Harness::OpenCode,
        session_id: info("sessionID").to_owned(),
    };
    let units = opencode_units(&session, message).expect("the message's units");
    assert_eq!(units.len(), 1);
    let publisher = SourcePublisher {
        kernel: store,
        domain_id: domain,
        scope_id: Some(&scope),
        egress: ProviderEgress::LocalOnly,
        sensitivity: Sensitivity::Sensitive,
    };
    let published = publisher.publish(&units[0], at).expect("the capture");
    ArtifactHandle {
        digest: sha256_hex(text.as_bytes()),
        evidence_id: published.evidence_id,
    }
}

/// The databases of the search families and of the seeds below `root`, by their paths below it. A family that a later
/// one replaced leaves its directory and no database.
fn databases(root: &Path) -> Vec<String> {
    let mut databases = Vec::new();
    for (directory, database) in [(FAMILIES, "search/search.sqlite"), (SEEDS, "search.sqlite")] {
        let entries = std::fs::read_dir(root.join(directory)).expect("a directory of databases");
        let names = entries.map(|entry| entry.expect("an entry").file_name());
        databases.extend(names.map(|name| format!("{directory}{}/{database}", name.display())));
    }
    databases.retain(|database| root.join(database).exists());
    databases
}

/// The tables of the databases `stores` below `root` that hold `needle` in a cell, each with its database.
fn cells(root: &Path, stores: Vec<String>, needle: &str) -> Vec<(String, String)> {
    let mut cells = Vec::new();
    for store in stores {
        let path = root.join(&store);
        let read_only = OpenFlags::SQLITE_OPEN_READ_ONLY;
        // A seed is sealed with the list of its files, and a plain open would write a log's index beside it.
        let open = if store.starts_with(SEEDS) {
            let flags = read_only | OpenFlags::SQLITE_OPEN_URI;
            Connection::open_with_flags(storage::immutable_uri(&path), flags)
        } else {
            Connection::open_with_flags(&path, read_only)
        };
        let tables = rows_holding(&open.expect("a store"), needle).into_iter();
        cells.extend(tables.map(|(table, _)| (store.clone(), table)));
    }
    cells
}

/// The files of the projection below `root` that hold `needle`: of its families, its seeds and a build in work.
fn projection_files(root: &Path, needle: &str) -> Vec<String> {
    let mut files = Vec::new();
    for directory in [FAMILIES, SEEDS, REPLACEMENT] {
        if root.join(directory).exists() {
            let holding = holding(&root.join(directory), &[needle]).remove(0);
            files.extend(holding.iter().map(|file| format!("{directory}{file}")));
        }
    }
    files
}

/// Asserts that `needle` stands in a cell of a family and in one of a seed below `root`, so that a search of both that
/// finds nothing shows an absence.
fn assert_projected(root: &Path, needle: &str) {
    let cells = cells(root, databases(root), needle);
    for place in [FAMILIES, SEEDS] {
        let found = cells.iter().any(|(store, _)| store.starts_with(place));
        assert!(found, "{needle} in {cells:?}");
    }
}

/// Asserts that no file and no cell of the data home `root` holds `needle`. The same search finds the kept capture's
/// text in its object of the artifact store, so that it could find the needle in one.
fn assert_nowhere(root: &Path, needle: &str) {
    let kept = sha256_hex(prose(KEPT, 12).as_bytes());
    let kept = format!("{OBJECTS}/{}/{}", &kept[..2], &kept[2..]);
    let mut files = holding(root, &[&prose(KEPT, 12), needle]);
    assert_eq!(files.pop(), Some(Vec::new()), "{needle}");
    assert!(files[0].contains(&kept), "{kept} in {files:?}");
    let mut stores = databases(root);
    stores.extend([KERNEL_STORE, "eidnara/context/store.db"].map(str::to_owned));
    assert_eq!(cells(root, stores, needle), []);
}

/// A copy of the data home `home`, whose daemon has ended.
fn copied(home: &Path) -> tempfile::TempDir {
    let copy = tempfile::tempdir().unwrap();
    let from = home.join(".");
    let status = std::process::Command::new("cp")
        .arg("-a")
        .args([from.as_path(), copy.path()])
        .status();
    assert!(status.unwrap().success());
    copy
}

/// The Kernel of the data home `home`, opened as a store of its own.
fn opened(home: &Path) -> KernelStore {
    KernelStore::open(home.join("eidnara/context/kernel")).unwrap()
}

/// Two texts stand in the family and in its seed with their digests: one that ends, and `kept`, whose capture a live
/// memory cites. The daemon's clock is the host's, so the captures are observed now, at the time `observed_at`.
struct Scene {
    daemon: KernelDaemon,
    kept: ArtifactHandle,
    observed_at: i64,
}

const KEPT: &str = "kept";

/// The one table of a rebuilt family that holds the digest of an ended text: the receipt of the removal of the family
/// ahead of it lists every source of the Kernel's census, the ended ones too, by digest. The `done` of an erase overwrites
/// the digest in the census (`consumer_obligations.rs` of the Kernel) and not in a receipt that stands (`record_receipt`,
/// `retirement.rs` of `retrieval`), so the current family keeps it until the next rebuild.
const DIGEST_IN_FAMILY: &str = "retirement_dispositions";

impl Scene {
    /// The scene with the text `ended` planted by `plant`, and what `plant` answers.
    async fn with<T>(ended: &str, plant: impl AsyncFnOnce(&KernelDaemon, i64) -> T) -> (Self, T) {
        let daemon = start_as("opencode").await;
        let store = daemon.store();
        let observed_at = now_ms();
        let project = daemon.project();
        let kept = capture(&store, project, "msg-kept", &prose(KEPT, 12), observed_at);
        write(&daemon, "citer", vec![insert("citer", "citer")]).await;
        cite(&store, "dec-citer", &kept.evidence_id);
        let planted = plant(&daemon, observed_at).await;
        materialize(&store);
        rebuild(&daemon).await;
        for text in [ended, &prose(KEPT, 12)] {
            for needle in [text, &sha256_hex(text.as_bytes())] {
                assert_projected(daemon.data_home(), needle);
            }
        }
        let scene = Self {
            daemon,
            kept,
            observed_at,
        };
        (scene, planted)
    }
}

/// The family below `root` and its seed hold the citing memory, and `ended` stands in no cell of any. What stands today:
/// the digest of `ended` stands in the table [`DIGEST_IN_FAMILY`] of one family, whose path this answers. A daemon may
/// run meanwhile.
fn assert_cells_without(root: &Path, ended: &str) -> String {
    assert_projected(root, &prose("citer", 12));
    assert_eq!(cells(root, databases(root), ended), []);
    let digest = cells(root, databases(root), &sha256_hex(ended.as_bytes()));
    let [(family, table)] = &digest[..] else {
        panic!("the digest in {digest:?}");
    };
    assert!(family.starts_with(FAMILIES) && table == DIGEST_IN_FAMILY);
    family.clone()
}

/// [`assert_cells_without`] of a home whose daemon has ended, and `ended` stands in no file of its projection. The files
/// with the digest are the pages of the one table, in the family's database or still in its log. The same search finds
/// those pages and the citing memory's text, so that it could find `ended`.
fn assert_family_without(root: &Path, ended: &str) {
    let family = assert_cells_without(root, ended);
    let citer = projection_files(root, &prose("citer", 12));
    for place in [FAMILIES, SEEDS] {
        let found = citer.iter().any(|file| file.starts_with(place));
        assert!(found, "the citing memory's text in {citer:?}");
    }
    assert_eq!(projection_files(root, ended), Vec::<String>::new());
    let pages = [format!("{family}-wal"), family];
    let files = projection_files(root, &sha256_hex(ended.as_bytes()));
    let of_the_table = files.iter().all(|file| pages.contains(file));
    assert!(of_the_table && !files.is_empty(), "{files:?}");
}

/// The Kernel of `copy`, which reads the capture `kept` that a live memory cites.
fn opened_with_kept(copy: &Path, kept: &ArtifactHandle) -> KernelStore {
    let store = opened(copy);
    let read = store.read_artifact(kept).expect("the cited capture");
    assert_eq!(read, prose(KEPT, 12).as_bytes());
    store
}

/// Behind an erase and a rebuild, no family holds the erased text, a later copy of the data home holds no byte of it,
/// and the capture that a live memory cites is read there. The erased memory's words stand in no capture. It rejects a
/// rebuild that reads an ended row, and an end that leaves its text for a copy to take along.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_rebuild_and_a_copy_behind_an_erase_hold_nothing_of_its_text() {
    let ended = prose("erased", 12);
    let scene = Scene::with(&ended, async |daemon, _| {
        let note = json!({"op": "insert_decision", "spec": spec("note", 1, &ended, "")});
        write(daemon, "note", vec![note]).await;
        needles(daemon.data_home(), &["note"])
    });
    let (scene, pieces) = scene.await;
    write(&scene.daemon, "erase", vec![erase("note")]).await;
    materialize(&scene.daemon.store());
    rebuild(&scene.daemon).await;
    erased_record(&scene.daemon, "note").await;

    assert_cells_without(scene.daemon.data_home(), &ended);
    let home = scene.daemon.shutdown_keeping_data().await;
    let copy = copied(home.path());
    assert_family_without(copy.path(), &ended);
    assert_gone(copy.path(), &pieces);
    assert_nowhere(copy.path(), &ended);
    opened_with_kept(copy.path(), &scene.kept);
}

/// Behind an expiry, a rebuild and the collector's run, no family holds the expired capture's text, a later copy holds no
/// byte of it, and the capture that expired beside it with a citation is read there. The cited capture ended too: the
/// citation keeps its evidence and not its descriptor, so no family holds its text either. It rejects a rebuild that
/// reads an ended row, an expiry that leaves its object for a copy to take along, and a sweep that leaves a cited
/// capture in every later family.
///
/// The collector runs on the store of the ended daemon: a run at a time to come would cost a daemon at work the hold of
/// its projection, which it then rebuilds once more.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_rebuild_and_a_copy_behind_an_expiry_hold_nothing_of_its_text() {
    let ended = prose("expired", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at);
    });
    let (scene, ()) = scene.await;
    let past_deadlines = scene.observed_at + PAST_DEADLINES_MS;
    let swept = scene.daemon.store().expire_harness_captures(past_deadlines);
    let swept = swept.unwrap();
    assert_eq!((swept.retired, swept.retained), (1, 1));
    materialize(&scene.daemon.store());
    rebuild(&scene.daemon).await;

    assert_cells_without(scene.daemon.data_home(), &ended);
    let home = scene.daemon.shutdown_keeping_data().await;
    let collected = opened(home.path()).run_staging_maintenance(past_deadlines);
    assert_eq!(collected.unwrap().artifact_gc.reclaimed_objects, 1);
    let copy = copied(home.path());
    assert_family_without(copy.path(), &ended);
    assert_family_without(copy.path(), &prose(KEPT, 12));
    assert_nowhere(copy.path(), &ended);
    opened_with_kept(copy.path(), &scene.kept);
}

/// Behind the delete of a session and a rebuild, no family holds the session's captured text, cited or not, and a later
/// copy refuses the uncited capture by its evidence id and reads the one that a live memory cites. Behind the
/// collector's run the copy holds no byte of the uncited text. It rejects a rebuild that reads an ended row, a delete
/// that leaves the descriptor of a cited capture, and one that leaves the evidence of an uncited capture.
///
/// The object outlives the delete here: the source hold of the family that was selected at the delete pins it, and the
/// rebuild that releases the hold asks for no object. Behind that a maintenance pass of the daemon takes it, or else the
/// collector's own run, past the capture's deadline.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_rebuild_behind_a_session_delete_holds_nothing_of_its_text() {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at)
    });
    let (scene, evidence) = scene.await;
    delete_session(&scene.daemon).await;
    materialize(&scene.daemon.store());
    rebuild(&scene.daemon).await;

    assert_cells_without(scene.daemon.data_home(), &ended);
    let home = scene.daemon.shutdown_keeping_data().await;
    let past_deadlines = scene.observed_at + PAST_DEADLINES_MS;
    let collected = opened(home.path()).run_staging_maintenance(past_deadlines);
    collected.unwrap();
    let digest = &evidence.digest;
    let object = home.path().join(OBJECTS).join(&digest[..2]);
    assert!(!object.join(&digest[2..]).exists());
    let copy = copied(home.path());
    assert_family_without(copy.path(), &ended);
    assert_family_without(copy.path(), &prose(KEPT, 12));
    assert_nowhere(copy.path(), &ended);
    let read = opened(copy.path()).read_artifact(&evidence);
    let refused = read.map_err(|error| error.kind());
    assert_eq!(refused, Err(ArtifactErrorKind::ReferenceUnavailable));
    opened_with_kept(copy.path(), &scene.kept);
}

/// Beside a current projection the delete of a session ends the captured evidence, and the object stands under the source
/// hold that the projection's family keeps: an asked reclaim leaves it, and takes it once a rebuild has let go of the
/// hold. It rejects a delete that leaves the evidence of what a hold pins, and a reclaim that passes over a hold.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_deleted_sessions_object_stands_under_the_hold_of_a_current_projection() {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at)
    });
    let (scene, evidence) = scene.await;
    let store = scene.daemon.store();
    let reclaimed = || {
        let wait = Instant::now() + Duration::from_secs(5);
        store.reclaim_artifact(&evidence.digest, now_ms(), wait)
    };
    delete_session(&scene.daemon).await;
    let read = store.read_artifact(&evidence).map_err(|error| error.kind());
    assert_eq!(read, Err(ArtifactErrorKind::ReferenceUnavailable));
    assert_eq!(reclaimed(), Ok(false));
    assert!(published(&scene.daemon, &ended));

    materialize(&store);
    rebuild(&scene.daemon).await;
    assert_eq!(reclaimed(), Ok(true));
    assert!(!published(&scene.daemon, &ended));
}

/// One pass of the maintenance loop. The daemon's own loop can make another at any time, so a test asserts that a file
/// stands only where something keeps it.
fn maintain(daemon: &KernelDaemon) {
    let (memory, kernel) = (daemon.memory_store().unwrap(), daemon.store());
    let pass = sweep_and_sample(&memory, Some(&kernel), now_ms(), None, &|| false);
    assert!(pass.unwrap().healthy);
}

/// A session deleted right behind its capture, ahead of the claim consumer's step: the file stands behind the delete
/// and a pass, and goes with the first pass behind the consumer's step. It rejects a pass that takes a file ahead of a
/// registered consumer, and a delete whose one hand-over is the last.
#[tokio::test]
async fn a_pass_behind_the_claim_consumers_step_takes_a_deleted_sessions_file() {
    let options = StartOptions {
        harness: "opencode".to_owned(),
        ..StartOptions::default()
    };
    let daemon = KernelDaemon::start_with(options).await;
    let store = daemon.store();
    ClaimMaterializer::register(&store, NOW).unwrap();
    let text = prose("deleted", 12);
    let evidence = capture(&store, daemon.project(), "msg-ended", &text, now_ms());
    delete_session(&daemon).await;
    let read = store.read_artifact(&evidence).map_err(|error| error.kind());
    assert_eq!(read, Err(ArtifactErrorKind::ReferenceUnavailable));
    maintain(&daemon);
    assert!(published(&daemon, &text));

    materialize(&store);
    maintain(&daemon);
    assert!(!object(&daemon, &text).exists());
}

/// Beside a current projection the file of a deleted session's capture stands behind the delete and a pass, and it is
/// gone behind a rebuild and one more, inside the capture's 30 days. It rejects a pass that passes over a hold, and one
/// that asks for a file once.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_pass_behind_a_rebuild_takes_a_deleted_sessions_file() {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at)
    });
    let (scene, _) = scene.await;
    delete_session(&scene.daemon).await;
    materialize(&scene.daemon.store());
    maintain(&scene.daemon);
    assert!(published(&scene.daemon, &ended));

    rebuild(&scene.daemon).await;
    maintain(&scene.daemon);
    assert!(!object(&scene.daemon, &ended).exists());
    let kept = scene.daemon.store().read_artifact(&scene.kept);
    assert_eq!(kept.unwrap(), prose(KEPT, 12).as_bytes());
}

async fn delete_session(daemon: &KernelDaemon) {
    let request = json!({"method": "session.delete", "session_id": SESSION});
    let deleted = daemon.call(request).await;
    assert_eq!(deleted["ok"], true, "{deleted}");
}

/// Behind the erase's `done`, the hex SHA-256 of the erased text stands in no file and in no cell of a store of the data
/// home, nor in a copy of it, whole or split by a `/` behind its first two digits as an artifact's reference splits it.
/// This home has no search projection, where it would stand in [`DIGEST_IN_FAMILY`]. Ahead of the erase the same search
/// finds both forms. It rejects an end that leaves the digest in a row or file, or in a copy alone.
#[tokio::test]
async fn an_erase_leaves_no_digest_of_the_erased_text() {
    let daemon = super::claims::start().await;
    let text = prose("erased", 12);
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &text, "")});
    write(&daemon, "note", vec![note]).await;
    materialize(&daemon.store());
    let digest = sha256_hex(text.as_bytes());
    let split = format!("{}/{}", &digest[..2], &digest[2..]);
    let places = |root: &Path| holding(root, &[&digest, &split]);
    let stood = places(daemon.data_home());
    let in_the_store = |files: &Vec<String>| files.iter().any(|file| file == KERNEL_STORE);
    assert!(stood.iter().all(in_the_store), "{stood:?}");
    erased_record(&daemon, "note").await;

    let home = places(daemon.data_home());
    let stopped = daemon.shutdown_keeping_data().await;
    let copy = copied(stopped.path());
    assert_eq!(payload(copy.path(), "note"), marker());
    let _store = opened(copy.path());
    let nowhere = vec![Vec::<String>::new(); 2];
    assert_eq!([home, places(copy.path())], [nowhere.clone(), nowhere]);
}

/// The daemon with a route of OpenCode's and the claim consumer registered, and without a search projection.
async fn start_opencode() -> KernelDaemon {
    let options = StartOptions {
        harness: "opencode".to_owned(),
        ..StartOptions::default()
    };
    let daemon = KernelDaemon::start_with(options).await;
    ClaimMaterializer::register(&daemon.store(), NOW).unwrap();
    daemon
}

/// The live descriptor of the captured message whose evidence `handle` names, as the Kernel's readers find it.
fn descriptor_of(store: &KernelStore, handle: &ArtifactHandle) -> Option<LiveDescriptor> {
    let live = live_descriptors(store, &[OccurrenceClass::Messages]);
    let mut live = live.into_iter().map(|(_, descriptor)| descriptor);
    live.find(|descriptor| descriptor.detail.evidence_id == handle.evidence_id)
}

/// Two workspaces hold evidence of the bytes `text`: `ours`, which ends, and `theirs`, a capture that a live memory of
/// the other workspace cites.
struct Twins {
    daemon: KernelDaemon,
    text: String,
    ours: ArtifactHandle,
    theirs: ArtifactHandle,
    /// The descriptor of `theirs` as it stood ahead of the end.
    descriptor: LiveDescriptor,
    observed_at: i64,
    _elsewhere: tempfile::TempDir,
}

impl Twins {
    /// The scene with `ours` planted by `plant`. `theirs` is observed a day after it.
    async fn with(plant: impl AsyncFnOnce(&KernelDaemon, &str, i64) -> ArtifactHandle) -> Self {
        let daemon = start_opencode().await;
        let store = daemon.store();
        let (text, elsewhere) = (prose("same", 12), tempfile::tempdir().unwrap());
        let observed_at = now_ms();
        let ours = plant(&daemon, &text, observed_at).await;
        let theirs = capture(&store, elsewhere.path(), "msg", &text, observed_at + DAY_MS);
        assert_ne!(ours.evidence_id, theirs.evidence_id);
        let route = daemon.bind_root_as(9, elsewhere.path(), "opencode").await;
        let citer = vec![insert("theirs", "theirs")];
        let citer = commit_request(elsewhere.path(), "theirs", "theirs", citer);
        let answer = daemon.call_on(route, citer).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        cite(&store, "dec-theirs", &theirs.evidence_id);
        materialize(&store);
        let twins = Self {
            descriptor: descriptor_of(&store, &theirs).expect("the capture's descriptor"),
            daemon,
            text,
            ours,
            theirs,
            observed_at,
            _elsewhere: elsewhere,
        };
        assert_eq!(twins.read(&twins.ours), Ok(twins.text.clone().into_bytes()));
        twins.assert_theirs_whole();
        twins
    }

    fn read(&self, handle: &ArtifactHandle) -> Result<Vec<u8>, ArtifactErrorKind> {
        let read = self.daemon.store().read_artifact(handle);
        read.map_err(|error| error.kind())
    }

    /// The other workspace's artifact stands, also behind an asked reclaim past every deadline, so that live
    /// evidence keeps it and no clock. Its capture is read, its descriptor is live as it was, and its live memory cites the live evidence.
    fn assert_theirs_whole(&self) {
        let store = self.daemon.store();
        let past_deadlines = self.observed_at + PAST_DEADLINES_MS;
        let wait = Instant::now() + Duration::from_secs(10);
        let reclaimed = store.reclaim_artifact(&self.theirs.digest, past_deadlines, wait);
        assert_eq!(reclaimed, Ok(false));
        assert!(published(&self.daemon, &self.text));
        assert_eq!(self.read(&self.theirs), Ok(self.text.clone().into_bytes()));
        let descriptor = descriptor_of(&store, &self.theirs);
        assert_eq!(descriptor.as_ref(), Some(&self.descriptor));
        let cited = "SELECT COUNT(*) FROM decision_events c
                     JOIN decisions d ON d.decision_id=c.decision_id AND d.object_id='theirs'
                     JOIN evidence_meta e ON e.evidence_id=c.evidence_id
                     WHERE e.evidence_id=?1 AND e.invalidated_commit_seq IS NULL
                       AND d.invalidated_commit_seq IS NULL";
        let theirs = [&self.theirs.evidence_id];
        let cited = kernel(self.daemon.data_home()).query_row(cited, theirs, |row| row.get(0));
        assert_eq!(cited, Ok(1));
    }

    /// The ended handle reads nothing more, although the bytes of its digest stand: a read of it and of its length answer
    /// as those of bytes that were never stored do.
    fn assert_ours_reads_nothing(&self) {
        let never = ArtifactHandle {
            digest: sha256_hex(b"never stored"),
            ..self.ours.clone()
        };
        let length = |handle| self.daemon.store().artifact_byte_length(handle).unwrap();
        let refused = Err(ArtifactErrorKind::ReferenceUnavailable);
        assert_eq!(
            (self.read(&self.ours), self.read(&never)),
            (refused.clone(), refused)
        );
        assert_eq!((length(&self.ours), length(&never)), (None, None));
    }
}

/// One workspace erases a record whose published claim has the bytes of the other's capture. The erase is `done`, the
/// record's other artifact is gone, and the other workspace's is whole. It rejects an erase that follows the digest to
/// the object or to every row of it, and a read that serves an ended grant by a shared digest.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_erase_in_one_workspace_leaves_the_others_capture_of_equal_bytes() {
    let twins = Twins::with(async |daemon, text, _| {
        write(daemon, "ours", vec![insert("ours", "same")]).await;
        materialize(&daemon.store());
        ArtifactHandle {
            digest: sha256_hex(text.as_bytes()),
            evidence_id: evidence_of(daemon.data_home(), text),
        }
    });
    let twins = twins.await;
    let alone = prose("samewhy", 12);
    assert!(published(&twins.daemon, &alone));
    erased_record(&twins.daemon, "ours").await;
    assert!(!object(&twins.daemon, &alone).exists());
    twins.assert_theirs_whole();
    twins.assert_ours_reads_nothing();
}

/// One workspace's capture expires a day ahead of the other's of equal bytes, and the collector runs.
/// It takes the object of a capture that expired alone and leaves the shared one. It rejects a sweep that retires every
/// row of a digest, a collector that asks whether any row of it ended, and a read that serves an ended grant by a
/// shared digest.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_expiry_in_one_workspace_leaves_the_others_capture_of_equal_bytes() {
    let alone = prose("alone", 12);
    let twins = Twins::with(async |daemon, text, at| {
        let (store, project) = (daemon.store(), daemon.project());
        capture(&store, project, "msg-alone", &alone, at);
        capture(&store, project, "msg", text, at)
    });
    let twins = twins.await;
    let deadline = twins.observed_at + HARNESS_CAPTURE_RETENTION_MS;
    let store = twins.daemon.store();
    let swept = store.expire_harness_captures(deadline).unwrap();
    assert_eq!((swept.retired, swept.retained), (2, 0));
    materialize(&store);
    let collected = store.run_staging_maintenance(deadline).unwrap();
    assert_eq!(collected.artifact_gc.reclaimed_objects, 1);
    assert!(!object(&twins.daemon, &alone).exists());
    twins.assert_theirs_whole();
    twins.assert_ours_reads_nothing();
}

/// One workspace deletes its session, and the other's session of the same id and with a capture of equal bytes keeps
/// its descriptor and its evidence, while the deleted one's own evidence reads nothing. It rejects a delete that ends
/// what shares the session's id or its digest, and a read that serves an ended grant by a shared digest.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_session_delete_in_one_workspace_leaves_the_others_capture_of_equal_bytes() {
    let twins = Twins::with(async |daemon, text, at| {
        capture(&daemon.store(), daemon.project(), "msg", text, at)
    });
    let twins = twins.await;
    let store = twins.daemon.store();
    assert!(descriptor_of(&store, &twins.ours).is_some());
    delete_session(&twins.daemon).await;
    assert_eq!(descriptor_of(&store, &twins.ours), None);
    materialize(&store);
    twins.assert_theirs_whole();
    twins.assert_ours_reads_nothing();
}

/// The capture is read by its evidence id, and its bytes are `text`.
fn assert_read(daemon: &KernelDaemon, capture: &ArtifactHandle, text: &str) {
    let read = daemon.store().read_artifact(capture);
    assert_eq!(read.expect("a live capture"), text.as_bytes());
}

/// A read of the capture by its evidence id is refused as one of bytes that were never stored.
fn assert_refused(daemon: &KernelDaemon, capture: &ArtifactHandle) {
    let read = daemon.store().read_artifact(capture);
    let read = read.map_err(|error| error.kind());
    assert_eq!(read, Err(ArtifactErrorKind::ReferenceUnavailable));
}

/// [`assert_refused`], and the file of the capture's bytes `text` is gone.
fn assert_ended(daemon: &KernelDaemon, capture: &ArtifactHandle, text: &str) {
    assert_refused(daemon, capture);
    assert!(!object(daemon, text).exists(), "the file of {text}");
}

/// The session is deleted first, which keeps the cited capture, and then the memory is erased: from the erase's own call
/// on the capture is refused by its evidence id. Its file stands under the hold of the search projection until a rebuild,
/// and the repeat that answers `done` takes it. It rejects an erase that leaves the source message of the erased memory
/// readable for the rest of its 30 days, one that hands its file to no collector, and one that asks for the file once.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_erase_behind_a_session_delete_ends_the_capture_that_the_memory_cited() {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at);
    });
    let (Scene { daemon, kept, .. }, ()) = scene.await;
    delete_session(&daemon).await;
    assert_read(&daemon, &kept, &prose(KEPT, 12));

    write(&daemon, "erase", vec![erase("citer")]).await;
    assert_refused(&daemon, &kept);
    assert!(published(&daemon, &prose(KEPT, 12)), "a hold keeps it");
    materialize(&daemon.store());
    rebuild(&daemon).await;
    erased_record(&daemon, "citer").await;
    assert_ended(&daemon, &kept, &prose(KEPT, 12));
}

/// The other order: the erase leaves the message of a session that stands readable and is `done` at its second call, as
/// it is for a memory that cites none, and the session's delete ends the message. A repeat of the erase is `done` while
/// the search projection's hold keeps the message's file. It rejects an erase that ends the capture of a standing
/// session, one that such a capture holds at `pending`, and one whose answer waits for the file of an ended message.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_session_delete_behind_an_erase_ends_the_capture_that_the_memory_cited() {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at);
    });
    let (Scene { daemon, kept, .. }, ()) = scene.await;
    let first = write(&daemon, "erase", vec![erase("citer")]).await;
    assert_eq!(first["erase"], pending("search_projection"));
    materialize(&daemon.store());
    rebuild(&daemon).await;
    materialize(&daemon.store());
    let second = write(&daemon, "erase", vec![erase("citer")]).await;
    assert_eq!(second["erase"], done());
    assert_read(&daemon, &kept, &prose(KEPT, 12));

    delete_session(&daemon).await;
    assert_refused(&daemon, &kept);
    let again = write(&daemon, "erase", vec![erase("citer")]).await;
    assert_eq!(again["erase"], done());
    assert!(published(&daemon, &prose(KEPT, 12)), "a hold keeps it");
}

/// Two memories cite one capture of a deleted session, one by an event and one by its own row. It rejects an erase that
/// ends what another live memory cites, and one that reads the citations of events alone.
#[tokio::test]
async fn a_capture_that_two_memories_cite_ends_with_the_second_erase() {
    let daemon = start_opencode().await;
    let (store, text) = (daemon.store(), prose("shared", 12));
    let shared = capture(&store, daemon.project(), "msg", &text, now_ms());
    let mut second = insert("second", "second");
    second["spec"]["evidence_id"] = json!(shared.evidence_id);
    write(&daemon, "notes", vec![insert("first", "first"), second]).await;
    cite(&store, "dec-first", &shared.evidence_id);
    delete_session(&daemon).await;

    erased_under(&daemon, "erase-first", "first").await;
    assert_read(&daemon, &shared, &text);
    erased_under(&daemon, "erase-second", "second").await;
    assert_ended(&daemon, &shared, &text);
}

/// The sweep of the 30 days retired the descriptor and kept the evidence, since the first revision of the memory cited
/// it; a correction cites nothing. A second capture stands in the same way behind another memory, which is not erased. It
/// rejects a cure that asks whether a session was deleted, one that reads the citations of the live revision alone, and
/// one that ends each uncited capture of the session.
#[tokio::test]
async fn an_erase_ends_a_capture_whose_descriptor_expired_while_a_revision_cited_it() {
    let daemon = start_opencode().await;
    let (store, text) = (daemon.store(), prose("expired", 12));
    let observed_at = now_ms();
    let expired = capture(&store, daemon.project(), "msg", &text, observed_at);
    let others = prose("others", 12);
    let of_other = capture(&store, daemon.project(), "msg-other", &others, observed_at);
    let notes = vec![insert("note-1", "note"), insert("other-1", "other")];
    write(&daemon, "notes", notes).await;
    cite(&store, "dec-note-1", &expired.evidence_id);
    cite(&store, "dec-other-1", &of_other.evidence_id);
    let swept = store.expire_harness_captures(observed_at + PAST_DEADLINES_MS);
    let swept = swept.unwrap();
    assert_eq!((swept.retired, swept.retained), (0, 2));
    assert_eq!(descriptor_of(&store, &expired), None);
    for (from, to) in [("note-1", "note-2"), ("other-1", "other-2")] {
        let newer = supersede(from, to, 2, &prose("newer", 12));
        write(&daemon, to, vec![newer]).await;
    }
    assert_read(&daemon, &expired, &text);

    erased_record(&daemon, "note-2").await;
    assert_ended(&daemon, &expired, &text);
    assert_read(&daemon, &of_other, &others);
}

/// The delete takes the claims of 42 records in a part, with six published objects each. Those of the first part cited 294
/// captures of a deleted session, where four more objects have room in the part's commit, so that two further commits
/// take 290. Each capture is refused from the first call on. The capture of a session that stands and the one that another
/// project's memory cites are read behind `done`. The delete comes over a route of another harness and session, as the
/// command's does. It rejects a delete that ends the captures of its first part alone or of the first commits of a part,
/// one that ends what a live row cites or the captures of its caller's session alone, and a commit of more than 256
/// objects.
#[tokio::test]
async fn a_projects_delete_ends_each_capture_that_only_its_records_cite() {
    const RECORDS: usize = 44;
    const CITED: usize = 7;
    let daemon = start_opencode().await;
    let (store, at) = (daemon.store(), now_ms());
    let consume = || materialize_within(&store, CLAIM_SLICE_BOUNDS.commits);
    let records = (0..RECORDS).map(|record| {
        let mut record = insert(&format!("note-{record}"), &format!("note{record}x"));
        record["spec"]["decision_kind"] = json!("PROJECT_RULES");
        record
    });
    write(&daemon, "notes", records.collect()).await;
    let elsewhere = tempfile::tempdir().unwrap();
    let route = daemon.bind_root_as(9, elsewhere.path(), "opencode").await;
    let theirs = vec![insert("theirs", "theirs")];
    let theirs = commit_request(elsewhere.path(), "theirs", "theirs", theirs);
    let answer = daemon.call_on(route, theirs).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");

    let mut ended = Vec::new();
    for record in 0..RECORDS {
        for message in 0..CITED {
            let id = format!("msg-{record}-{message}");
            let text = prose(&format!("said{record}x{message}x"), 4);
            let said = capture(&store, daemon.project(), &id, &text, at);
            cite(&store, &format!("dec-note-{record}"), &said.evidence_id);
            ended.push((said, text));
        }
    }
    let stands = prose("stands", 12);
    let of_standing = ("msg-stands", stands.as_str());
    let of_standing = capture_in("ses-stands", &store, daemon.project(), of_standing, at);
    let foreign = prose("foreign", 12);
    let of_theirs = capture(&store, daemon.project(), "msg-theirs", &foreign, at);
    for (citer, cited) in [
        ("dec-note-0", &of_standing),
        ("dec-note-0", &of_theirs),
        ("dec-theirs", &of_theirs),
    ] {
        cite(&store, citer, &cited.evidence_id);
    }
    delete_session(&daemon).await;
    consume();
    assert_read(&daemon, &ended[0].0, &ended[0].1);
    // Of each record three descriptors and three evidence objects, two of each of the other project's memory, the capture
    // of the standing session with its descriptor, and the 309 cited captures of the deleted session.
    let root = daemon.data_home();
    let published = (live(root, "observation"), live(root, "evidence"));
    assert_eq!(published, (132 + 2 + 1, 132 + 2 + 1 + 309));

    let before = daemon.tip();
    let operator = bind_as(&daemon, 8, daemon.project(), "cli", "ses-operator", None).await;
    let mut request = commit_request(daemon.project(), "delete", "delete", vec![delete()]);
    request["deadline_ms"] = json!(30_000);
    request["session_id"] = json!("ses-operator");
    erased(&daemon.call_on(operator, request.clone()).await);
    for (capture, _) in &ended {
        assert_refused(&daemon, capture);
    }
    consume();
    assert_eq!(erased(&daemon.call_on(operator, request).await), &done());
    for (capture, text) in &ended {
        assert_ended(&daemon, capture, text);
    }
    assert_read(&daemon, &of_standing, &stands);
    assert_read(&daemon, &of_theirs, &foreign);
    assert_bounded_since(&daemon, before);
}

/// Asserts that no commit behind `before` retired more than 256 descriptors and evidence objects.
fn assert_bounded_since(daemon: &KernelDaemon, before: i64) {
    let widest = format!(
        "SELECT MAX(ended) FROM (SELECT COUNT(*) AS ended FROM object_registry
         WHERE object_kind IN ('observation','evidence') AND invalidated_commit_seq>{before}
         GROUP BY invalidated_commit_seq)"
    );
    let widest = count(daemon.data_home(), &widest);
    assert!(widest <= 256, "{widest} objects in one commit");
}

/// Evidence that no session wrote, which the erased memory alone cites, is read behind the erase that ends a capture
/// beside it. So is a row of the capture's class whose object a caller's ingest made of another kind: `retire_evidence`
/// takes evidence objects alone. It rejects an erase that ends whatever its record cited, one that such a row fails at
/// each repeat, and a repeat behind `done` that commits once more for such a row.
#[tokio::test]
async fn an_erase_leaves_the_evidence_of_another_class_that_the_memory_cited() {
    let daemon = start_opencode().await;
    let (store, text) = (daemon.store(), prose("measured", 12));
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let request = ArtifactIngestRequest {
        domain_id: "memory".to_owned(),
        ..ingest_request("measured", text.as_bytes(), Sensitivity::Normal)
    };
    let measured = store.ingest_artifact(request).expect("the evidence");
    let filed_text = prose("filed", 12);
    let request = ArtifactIngestRequest {
        domain_id: "memory".to_owned(),
        object_kind: "document".to_owned(),
        retention_class: kernel::HARNESS_CAPTURE_RETENTION_CLASS.to_owned(),
        retain_until: Some(now_ms() + PAST_DEADLINES_MS),
        ..ingest_request("filed", filed_text.as_bytes(), Sensitivity::Normal)
    };
    let filed = store.ingest_artifact(request).expect("the document");
    let said = prose("said", 12);
    let captured = capture(&store, daemon.project(), "msg", &said, now_ms());
    for cited in [&measured, &filed, &captured] {
        cite(&store, "dec-note", &cited.evidence_id);
    }
    delete_session(&daemon).await;
    erased_record(&daemon, "note").await;
    assert_ended(&daemon, &captured, &said);
    assert_read(&daemon, &measured, &text);
    assert_read(&daemon, &filed, &filed_text);

    let tip = daemon.tip();
    let again = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!((&again["erase"], daemon.tip()), (&done(), tip));
}

/// The memory cites the message of a standing session, and the statement that approved it one of a deleted session. It
/// rejects a repeat that commits once more for a capture that has ended or for one that stays, and an erase that
/// reads the citations of the record's revisions and not of its copies.
#[tokio::test]
async fn an_erase_sent_again_behind_done_commits_nothing() {
    let daemon = start_opencode().await;
    let store = daemon.store();
    let [of_statement, of_standing] =
        [("deleted", SESSION), ("stands", "ses-stands")].map(|(tag, session)| {
            let text = prose(tag, 12);
            let message = (tag, text.as_str());
            let said = capture_in(session, &store, daemon.project(), message, now_ms());
            (said, text)
        });
    let approved = store.commit(intent("approved"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        state(envelope, &scope, "stm", 1, &prose("stated", 12))?;
        envelope.insert_decision(DecisionSpec {
            source_kind: "model".to_owned(),
            ..memory_decision_spec("note", &scope, "DECISION", &prose("note", 12))
        })?;
        approve(envelope, "note", "stm")?;
        Ok(String::new())
    });
    approved.expect("the memory and its statement");
    cite(&store, "stm-decision", &of_statement.0.evidence_id);
    cite(&store, "note-decision", &of_standing.0.evidence_id);
    delete_session(&daemon).await;
    erased_record(&daemon, "note").await;
    assert_ended(&daemon, &of_statement.0, &of_statement.1);

    let tip = daemon.tip();
    let again = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!((&again["erase"], daemon.tip()), (&done(), tip));
    assert_read(&daemon, &of_standing.0, &of_standing.1);
}

/// The memory's text is its message byte for byte, so both name one file, whose removal the disk refuses at first. It
/// rejects an erase that answers `done` while no live evidence and a file hold the erased text.
#[tokio::test]
async fn an_erased_text_equal_to_its_cited_message_is_pending_until_the_file_goes() {
    let daemon = start_opencode().await;
    let (store, text) = (daemon.store(), prose("same", 12));
    let said = capture(&store, daemon.project(), "msg", &text, now_ms());
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &text, "")});
    write(&daemon, "note", vec![note]).await;
    cite(&store, "dec-note", &said.evidence_id);
    delete_session(&daemon).await;
    materialize(&store);
    let refused = || Some(rustix::io::Errno::NOSPC.raw_os_error());
    store.on_storage_step_for_test(ArtifactStorageStep::Unlink, refused);
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let kept = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(kept["erase"], pending("claim_artifacts"));
    assert_refused(&daemon, &said);
    assert!(published(&daemon, &text));

    store.on_storage_step_for_test(ArtifactStorageStep::Unlink, || None);
    let gone = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(gone["erase"], done());
    assert_ended(&daemon, &said, &text);
}

/// The memory cites the stored result of a tool call of a deleted session, and the retirement's commit is refused, its
/// operation key spent by a direct writer. The erase stands and the result is read until a repeat at a later tip retires
/// it. The memory's own published files stand too and hold the answer at `pending` by themselves; the test below has a
/// failed retirement alone. It rejects an erase that ends messages alone, one that is `done` here, and a repeat that
/// takes the erased record for settled.
#[tokio::test]
async fn a_tool_result_stays_read_where_its_retirement_fails_and_ends_with_the_repeat() {
    let daemon = start_opencode().await;
    let (store, text) = (daemon.store(), prose("printed", 12));
    let message = json!({
        "info": {"id": "msg", "sessionID": SESSION, "role": "assistant",
            "time": {"created": 100, "completed": 200}},
        "parts": [{"type": "tool", "callID": "call-1", "tool": "bash", "state":
            {"status": "completed", "input": {}, "output": text, "time": {"start": 110, "end": 120}}}],
    });
    let printed = capture_one(&store, daemon.project(), &message, &text, now_ms());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    cite(&store, "dec-note", &printed.evidence_id);
    delete_session(&daemon).await;
    materialize(&store);
    let next = spend_claims_key(&daemon);

    let failed = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(failed["erase"], pending("claim_artifacts"));
    assert_eq!(failed["receipt"]["commit_seq"], next);
    assert_eq!(payload(daemon.data_home(), "note"), marker());
    assert_read(&daemon, &printed, &text);
    ClaimMaterializer::register(&store, NOW).unwrap();
    materialize(&store);
    write(&daemon, "erase", vec![erase("note")]).await;
    assert_refused(&daemon, &printed);
}

/// The first erase is `done`, so each thing that `done` says holds. A retirement of the other citing memory leaves the
/// capture uncited, and the repeat owes the capture's retirement alone, whose operation key a direct writer spent. It
/// rejects a repeat that is `done` where that commit failed, and one that never looks at the capture again.
#[tokio::test]
async fn a_repeat_whose_one_retirement_fails_is_pending_with_all_else_done() {
    let daemon = start_opencode().await;
    let (store, text) = (daemon.store(), prose("shared", 12));
    let shared = capture(&store, daemon.project(), "msg", &text, now_ms());
    let notes = vec![insert("first", "first"), insert("second", "second")];
    write(&daemon, "notes", notes).await;
    for citer in ["dec-first", "dec-second"] {
        cite(&store, citer, &shared.evidence_id);
    }
    delete_session(&daemon).await;
    let erased_at = write(&daemon, "erase", vec![erase("first")]).await;
    let erased_at = erased_at["receipt"]["commit_seq"].clone();
    erased_record(&daemon, "first").await;
    write(&daemon, "retire", vec![retire_decision("second")]).await;
    assert_read(&daemon, &shared, &text);
    let tip = daemon.tip() + 1;
    let spent = store.commit(claims_intent(erased_at.as_i64().unwrap(), tip), |_| {
        Ok(String::new())
    });
    spent.expect("the key is spent");

    let failed = write(&daemon, "erase", vec![erase("first")]).await;
    assert_eq!(failed["erase"], pending("claim_artifacts"));
    let receipt = json!({"commit_seq": erased_at, "replayed": true});
    assert_eq!((&failed["receipt"], daemon.tip()), (&receipt, tip));
    assert_read(&daemon, &shared, &text);
    let later = store.commit(intent("later"), |_| Ok(String::new()));
    later.expect("a commit that moves the tip");
    let repeated = write(&daemon, "erase", vec![erase("first")]).await;
    assert_eq!(repeated["erase"], done());
    assert_ended(&daemon, &shared, &text);
}

/// One record cites 260 messages of a deleted session, as another memory does until its retirement. The first erase is
/// `done`, so the repeat owes the messages alone. The room that the record's six published ids take leaves 250 of them to
/// the first commit, and the key of the second one is spent: the repeat is `pending` with ten messages read, and the next
/// one ends them. It rejects an erase that is `done` where a further commit failed, a read that stops at the 256 citations
/// that a correction carries on, and a commit of one record past 256 objects.
#[tokio::test]
async fn an_erase_of_one_record_goes_on_behind_a_further_commit_that_failed() {
    const CITED: usize = 260;
    let daemon = start_opencode().await;
    let (store, at) = (daemon.store(), now_ms());
    let notes = vec![insert("first", "first"), insert("second", "second")];
    write(&daemon, "notes", notes).await;
    let mut cited = Vec::new();
    for message in 0..CITED {
        let (id, text) = (
            format!("msg-{message}"),
            prose(&format!("said{message}x"), 4),
        );
        let said = capture(&store, daemon.project(), &id, &text, at);
        for citer in ["dec-first", "dec-second"] {
            cite(&store, citer, &said.evidence_id);
        }
        cited.push((said, text));
    }
    delete_session(&daemon).await;
    materialize_within(&store, CLAIM_SLICE_BOUNDS.commits);
    let erased_at = write(&daemon, "erase", vec![erase("first")]).await;
    let erased_at = erased_at["receipt"]["commit_seq"].as_i64().unwrap();
    erased_record(&daemon, "first").await;
    write(&daemon, "retire", vec![retire_decision("second")]).await;
    let before = daemon.tip() + 1;
    let spent = store.commit(claims_intent(erased_at, before + 1), |_| Ok(String::new()));
    spent.expect("the key of the second commit is spent");

    let failed = write(&daemon, "erase", vec![erase("first")]).await;
    assert_eq!(failed["erase"], pending("claim_artifacts"));
    assert_eq!(daemon.tip(), before + 1, "the first commit stands");
    let is_read = |said: &ArtifactHandle| store.read_artifact(said).is_ok();
    let left = cited.iter().filter(|(said, _)| is_read(said)).count();
    assert_eq!(left, 10);
    let later = store.commit(intent("later"), |_| Ok(String::new()));
    later.expect("a commit that moves the tip");
    // The removal of 260 files and the checkpoint behind it get the time that a loaded disk takes.
    let operations = vec![erase("first")];
    let mut request = commit_request(daemon.project(), "erase", "erase", operations);
    request["deadline_ms"] = json!(30_000);
    assert_eq!(erased(&daemon.call(request).await), &done());
    for (said, text) in &cited {
        assert_ended(&daemon, said, text);
    }
    assert_bounded_since(&daemon, before);
}

/// The databases of the search families below `root`.
fn families(root: &Path) -> Vec<String> {
    let mut families = databases(root);
    families.retain(|database| database.starts_with(FAMILIES));
    families
}

/// The one family below `root`, opened to be read.
fn family(root: &Path) -> Connection {
    let families = families(root);
    let [family] = &families[..] else {
        panic!("one family in {families:?}");
    };
    Connection::open_with_flags(root.join(family), OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
}

/// Lets the loop run until a slice finds the current family at the Kernel's tip and `found` holds, and holds the loop
/// there. The wait ends as a failure where no slice finds it.
async fn step_to(daemon: &KernelDaemon, found: impl Fn(&Path) -> bool + Send + Sync + 'static) {
    let root = daemon.data_home().to_owned();
    let look = move |owner: &SearchLifecycleOwner| {
        let (progress, tip) = owner.progress(&EvalBudget::unbounded());
        let current = matches!(owner.lifecycle_record(), ControlState::Current(_));
        let level = current && tip.is_some() && progress.checkpoint == tip;
        (level && found(&root)).then_some(())
    };
    daemon.hold_slice(look).await;
}

/// Lets the loop run until no cell of the family holds `ended`. A finished embedding job keeps the row of its message
/// until the supervisor's next sweep, so the row leaves in a slice behind that sweep. The family is the one that stood: a
/// rebuild, which clears the text as well, was not asked for.
async fn step_past(daemon: &KernelDaemon, ended: &str) {
    let (root, stood) = (daemon.data_home(), families(daemon.data_home()));
    let text = ended.to_owned();
    step_to(daemon, move |root| {
        cells(root, families(root), &text).is_empty()
    })
    .await;
    assert_eq!(families(root), stood);
}

/// The state and the stop reason of the embedding job of the message `text`.
fn job_of(root: &Path, text: &str) -> (String, Option<String>) {
    let job = "SELECT j.state, j.stop_reason FROM embedding_jobs j
               JOIN occurrences o USING(occurrence_id) JOIN payloads p USING(payload_id)
               WHERE CAST(p.bytes AS TEXT)=?1";
    let job = family(root).query_row(job, [text], |row| Ok((row.get(0)?, row.get(1)?)));
    job.expect("the message's one job")
}

/// Behind the delete of a session, once the daemon's own slices have caught the family up with it, no cell of the
/// family holds the session's uncited text, and no rebuild was asked for. The message has its vector, as one that stood
/// for a while has. It rejects a family that keeps the text of an ended capture until a rebuild, and a cleanup that
/// passes a row over for good because its job had not been swept.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_family_that_applied_a_session_delete_holds_nothing_of_its_text() {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at);
    });
    let (Scene { daemon, .. }, ()) = scene.await;
    let text = ended.clone();
    step_to(&daemon, move |root| job_of(root, &text).0 == "embedded").await;
    delete_session(&daemon).await;
    materialize(&daemon.store());
    step_past(&daemon, &ended).await;
}

/// The same for a message that is longer than the embedding model takes: its job was stopped ahead of the delete, and no
/// recovery can end it. It rejects a tombstone that leaves a stopped job as it is, which keeps the row until a rebuild.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_deleted_message_over_the_models_limit_leaves_the_family_too() {
    let ended = prose("deleted", 600);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at);
    });
    let (Scene { daemon, .. }, ()) = scene.await;
    let long = ended.clone();
    step_to(&daemon, move |root| job_of(root, &long).0 == "failed").await;
    let stopped = job_of(daemon.data_home(), &ended).1;
    assert_eq!(stopped.as_deref(), Some("input_over_limit"));
    delete_session(&daemon).await;
    materialize(&daemon.store());
    step_past(&daemon, &ended).await;
}

const STANDING: &str = "ses-standing";
const SECOND: &str = "ses-second";

/// The live messages of the session `of` in the family below `root`: each text with the count of its occurrences.
fn live_of(root: &Path, of: &str) -> BTreeMap<String, i64> {
    let live = "SELECT CAST(p.bytes AS TEXT), COUNT(*) FROM occurrences o JOIN payloads p USING(payload_id)
                WHERE o.class='messages' AND instr(o.tuple, CAST(?1 AS BLOB)) > 0
                  AND NOT EXISTS(SELECT 1 FROM occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id)
                GROUP BY 1";
    let family = family(root);
    let mut live = family.prepare(live).unwrap();
    let live = live.query_map([of], |row| Ok((row.get(0)?, row.get(1)?)));
    live.unwrap().map(Result::unwrap).collect()
}

/// How many rows of the family's text index a search for the word `word` finds.
fn searched(root: &Path, word: &str) -> i64 {
    let hits = "SELECT COUNT(*) FROM lexical WHERE lexical MATCH ?1";
    let hits = family(root).query_row(hits, [format!("\"{word}\"")], |row| row.get(0));
    hits.unwrap()
}

/// Three sessions of one workspace: [`SESSION`], which is deleted, with the message `ended`, [`STANDING`] with one of its
/// own, and [`SECOND`]. Each has a message of the text `same`, under one id. The delete has been cleaned out of the
/// family.
async fn beside_a_standing_session(ended: &str) -> KernelDaemon {
    let scene = Scene::with(ended, async |daemon, at| {
        let (store, project) = (daemon.store(), daemon.project());
        capture(&store, project, "msg-ended", ended, at);
        for of in [SESSION, STANDING, SECOND] {
            capture_in(of, &store, project, ("msg-same", &prose("same", 12)), at);
        }
        let own = prose("standing", 12);
        capture_in(STANDING, &store, project, ("msg-standing", &own), at);
    });
    let (Scene { daemon, .. }, ()) = scene.await;
    let root = daemon.data_home();
    let of_deleted = [ended.to_owned(), prose(KEPT, 12), prose("same", 12)].map(|text| (text, 1));
    assert_eq!(live_of(root, SESSION), BTreeMap::from(of_deleted));
    assert_standing(root);
    assert_eq!(
        (searched(root, "ended0003"), searched(root, "same0003")),
        (1, 3)
    );
    delete_session(&daemon).await;
    materialize(&daemon.store());
    step_past(&daemon, ended).await;
    daemon
}

/// The family below `root` holds each message of the two standing sessions once.
fn assert_standing(root: &Path) {
    let same = (prose("same", 12), 1);
    let own = (prose("standing", 12), 1);
    assert_eq!(live_of(root, STANDING), [same.clone(), own].into());
    assert_eq!(live_of(root, SECOND), [same].into());
}

/// What stands of the three sessions in the family below `root`: nothing of the deleted one, and of the others what
/// stood ahead of the delete, found by a search.
fn assert_standing_alone(root: &Path) {
    let rows_of = "SELECT COUNT(*) FROM occurrences WHERE instr(tuple, CAST(?1 AS BLOB)) > 0";
    let rows = [SESSION, STANDING, SECOND];
    let rows = rows.map(|of| family(root).query_row(rows_of, [of], |row| row.get(0)));
    assert_eq!(rows, [Ok(0), Ok(2), Ok(1)]);
    assert_standing(root);
    let hits = ["ended0003", "same0003", "standing0003"].map(|word| searched(root, word));
    assert_eq!(hits, [0, 2, 1]);
}

/// Starts the next daemon over `home`, and lets its loop run until another family than `replaced` is current.
async fn restarted(home: tempfile::TempDir, replaced: Vec<String>) -> KernelDaemon {
    let daemon = KernelDaemon::start_in(home, None).await;
    step_to(&daemon, move |root| families(root) != replaced).await;
    daemon
}

/// The messages of two standing sessions are as many behind the slice that reclaims a deleted session's, and behind the
/// rebuild of the next start, as they were ahead of the delete, those whose text the deleted session had as well too.
/// It rejects a cleanup that takes a payload another occurrence references, and one that takes a live occurrence.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_standing_session_keeps_its_messages_behind_the_slice_and_the_start() {
    let daemon = beside_a_standing_session(&prose("ended", 12)).await;
    assert_standing_alone(daemon.data_home());
    let replaced = families(daemon.data_home());
    let home = daemon.shutdown_keeping_data().await;
    let daemon = restarted(home, replaced).await;
    assert_standing_alone(daemon.data_home());
}

/// A daemon that is stopped behind a delete and its slice, and started with no commit since, builds the family anew, and
/// no search file of a copy of its data root holds the deleted text. The slice alone leaves it in files, so the search
/// could find it. It rejects a start that keeps a family whose hold ended with the earlier daemon.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_start_behind_a_session_delete_clears_the_text_from_the_search_files() {
    let ended = prose("ended", 12);
    let daemon = beside_a_standing_session(&ended).await;
    let replaced = families(daemon.data_home());
    let home = daemon.shutdown_keeping_data().await;
    assert_ne!(projection_files(home.path(), &ended), Vec::<String>::new());

    let daemon = restarted(home, replaced).await;
    let owner = daemon.handler().search_lifecycle().unwrap();
    let ControlState::Current(built) = owner.lifecycle_record() else {
        panic!("{:?}", owner.lifecycle_record());
    };
    assert_eq!(built.cause, Cause::CatchUpHoldLost);
    drop(owner);
    let home = daemon.shutdown_keeping_data().await;
    let copy = copied(home.path());
    assert_eq!(projection_files(copy.path(), &ended), Vec::<String>::new());
    let standing = projection_files(copy.path(), &prose("standing", 12));
    for place in [FAMILIES, SEEDS] {
        let found = standing.iter().any(|file| file.starts_with(place));
        assert!(found, "the standing text in {standing:?}");
    }
}

/// Beside a current family the file of a deleted session's capture stands behind the delete and a pass, under the
/// family's source hold, and the daemon stops there. The next start, with no commit since, builds the family anew, and
/// one pass behind that build takes the file. It rejects a start whose rebuild leaves the earlier lease's hold
/// standing.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_pass_behind_the_rebuild_of_a_start_takes_a_deleted_sessions_file() {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at)
    });
    let (scene, _) = scene.await;
    delete_session(&scene.daemon).await;
    materialize(&scene.daemon.store());
    maintain(&scene.daemon);
    assert!(published(&scene.daemon, &ended));
    let replaced = families(scene.daemon.data_home());
    let home = scene.daemon.shutdown_keeping_data().await;

    let daemon = restarted(home, replaced).await;
    maintain(&daemon);
    assert!(!object(&daemon, &ended).exists());
    let kept = daemon.store().read_artifact(&scene.kept);
    assert_eq!(kept.unwrap(), prose(KEPT, 12).as_bytes());
}

/// Outside seat h343 (explore, fields), not for landing: generated orders of one workspace's ends beside a twin.
///
/// The three tests above that end in `of_equal_bytes` let one workspace end once. Here the workspace `ours` holds the
/// words several ways (a memory whose summary they are, a captured message that the memory cites, further captures and
/// memories as the order brings them) and takes its ends in a generated order: an erase, the delete of its session, the
/// expiry of its captures, a retirement, the collector's run, a maintenance pass, an asked reclaim. Behind each act the
/// other workspace's capture of the same words is whole, by [`Twins::assert_theirs_whole`], and what a `kernel.read`
/// of the other workspace is answered on both surfaces is the same row for row: it holds the words as a memory of its
/// own and as a decision that `auto_inject` serves. At the end every memory of ours is erased, its session deleted and
/// its captures expired: each erase answers `done`, each of ours' captures is refused, the file of the words that ours
/// alone held is gone, and a Kernel opened on the files reads the twin. Two further tests: the same beside a search
/// projection, and a hold on one workspace's ended evidence that keeps the other workspace's erase pending.
///
/// `H343_HISTORIES`, `H343_FIRST` and `H343_STEPS` size a run; `H343_PLANT` plants a fault for the oracle's own test.
mod twins_h343 {
    use super::*;

    /// The same numbers for the same seed.
    struct Dice(u64);

    impl Dice {
        fn roll(&mut self, sides: usize) -> usize {
            self.0 = (self.0)
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((self.0 >> 33) as usize) % sides
        }
    }

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Standing {
        Live,
        Retired,
        Erased,
    }

    fn number(name: &str, default: u64) -> u64 {
        let set = std::env::var(name).ok();
        set.and_then(|value| value.parse().ok()).unwrap_or(default)
    }

    /// One send of the erase of `name` under its own key. Whether it answered `done`.
    async fn erase_once(daemon: &KernelDaemon, name: &str) -> bool {
        let answer = write(daemon, &format!("erase-{name}"), vec![erase(name)]).await;
        answer["erase"] == done()
    }

    /// A decision under `scope_id` with the words `said`, admitted as observed in code against an observation of its
    /// own lineage, as `stage1_eligibility.rs` writes one: the class that `auto_inject` serves.
    fn verified(store: &KernelStore, scope_id: &str, said: &str) {
        let lineage = "theirs-verified-lineage".to_string();
        let wrote = store.commit(intent("theirs-verified"), |envelope| {
            envelope.insert_observation(kernel::ObservationSpec {
                observation_id: "observation-theirs-verified".to_string(),
                object_id: "observation-object-theirs-verified".to_string(),
                domain_id: "memory".to_string(),
                proposition_id: None,
                scope_id: None,
                anchor_id: None,
                evidence_id: None,
                observation_kind: "code_present".to_string(),
                payload: kernel::ObservationPayload {
                    summary: "code present".to_string(),
                    classification: "code_present".to_string(),
                    detail: None,
                },
                observed_at: 1,
                dependencies: Vec::new(),
                source_kind: "repo".to_string(),
                source_id: lineage.clone(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            envelope.insert_decision(DecisionSpec {
                decision_id: "dec-theirs-verified".to_string(),
                object_id: "theirs-verified".to_string(),
                domain_id: "memory".to_string(),
                proposition_id: None,
                scope_id: Some(scope_id.to_string()),
                anchor_id: None,
                evidence_id: None,
                decision_kind: "architecture".to_string(),
                payload: kernel::DecisionPayload {
                    summary: said.to_string(),
                    rationale: "observed in code".to_string(),
                },
                source_kind: "repo".to_string(),
                source_id: lineage.clone(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            envelope.record_admission(kernel::AdmissionRequest {
                candidate_id: None,
                subject_object_id: Some("theirs-verified".to_string()),
                source_class: Some(kernel::SourceClass::TrustedLocalCode),
                taint_class: Some(kernel::TaintClass::CurrentCode),
                event: kernel::AdmissionEvent {
                    kind: kernel::EventKind::CodeObserved,
                    trigger_object_id: Some("observation-object-theirs-verified".to_string()),
                    approval_object_id: None,
                    evidence_id: None,
                    reason: "CodeObserved".to_string(),
                },
            })?;
            Ok(String::new())
        });
        wrote.expect("the verified decision");
    }

    /// The rows of one `kernel.read` of the workspace at `there`, each without the tip that its token names.
    async fn given_rows(
        daemon: &KernelDaemon,
        route: host_runtime::RouteHandle,
        there: &Path,
        surface: &str,
    ) -> Vec<Value> {
        let request = json!({
            "method": "kernel.read",
            "session_id": SESSION,
            "project_root": there.to_str().unwrap(),
            "surface": surface,
            "as_of": null,
            "gated": false,
        });
        let mut answer = daemon.call_on(route, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        let mut rows = answer["rows"].take();
        for row in rows.as_array_mut().into_iter().flatten() {
            if let Some(token) = row["token"].as_object_mut() {
                token.remove("known_as_of");
            }
        }
        rows.as_array().cloned().unwrap_or_default()
    }

    /// What the workspace at `there` is given on the two surfaces of `kernel.read`, the rows of each answer as text:
    /// the block of its next session, and a search.
    async fn given(
        daemon: &KernelDaemon,
        route: host_runtime::RouteHandle,
        there: &Path,
    ) -> Vec<String> {
        let mut answers = Vec::new();
        for surface in ["auto_inject", "explicit_search"] {
            let request = json!({
                "method": "kernel.read",
                "session_id": SESSION,
                "project_root": there.to_str().unwrap(),
                "surface": surface,
                "as_of": null,
                "gated": false,
            });
            let mut answer = daemon.call_on(route, request).await;
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
            // The tip moves with every commit of the other workspace, and each row's token names it; the rows may not.
            if let Some(answer) = answer.as_object_mut() {
                answer.remove("known_as_of");
                answer.remove("tip");
            }
            for row in answer["rows"].as_array_mut().into_iter().flatten() {
                if let Some(token) = row["token"].as_object_mut() {
                    token.remove("known_as_of");
                }
            }
            answers.push(answer.to_string());
        }
        answers
    }

    fn reads(daemon: &KernelDaemon, capture: &ArtifactHandle) -> bool {
        daemon.store().read_artifact(capture).is_ok()
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 3)]
    async fn generated_orders_of_one_workspaces_ends_leave_the_twin_whole() {
        let (first, histories) = (number("H343_FIRST", 0), number("H343_HISTORIES", 40));
        let steps = number("H343_STEPS", 10);
        let mut tally = BTreeMap::<&str, u64>::new();
        for seed in first..first + histories {
            let mut dice = Dice(seed.wrapping_mul(2).wrapping_add(1));
            let twins = Twins::with(async |daemon, text, at| {
                write(daemon, "ours", vec![insert("ours", "same")]).await;
                let store = daemon.store();
                let message = capture(&store, daemon.project(), "msg", text, at);
                cite(&store, "dec-ours", &message.evidence_id);
                materialize(&store);
                message
            });
            let twins = twins.await;
            let (daemon, store) = (&twins.daemon, twins.daemon.store());
            let alone = prose("samewhy", 12);
            let expiry = twins.observed_at + HARNESS_CAPTURE_RETENTION_MS;
            let mut memories = vec![("ours".to_string(), Standing::Live)];
            let mut captures = vec![twins.ours.clone()];
            // The other workspace states the words too, and is read as its next session and as a search read it.
            let there = twins._elsewhere.path();
            let route = daemon.bind_root_as(10, there, "opencode").await;
            let stated = json!({"op": "insert_decision", "spec": spec("theirs-same", 1, &twins.text, "their own reason")});
            let stated = commit_request(there, "theirs-same", "theirs-same", vec![stated]);
            let answer = daemon.call_on(route, stated).await;
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
            // And it holds the words as a decision that was observed in code, the class that a next session's block
            // is given.
            let scope = given_rows(daemon, route, there, "explicit_search").await;
            let scope = scope
                .iter()
                .find(|row| row["object"]["object_id"] == "theirs-same");
            let scope = scope.expect("the stated memory")["scope_id"]
                .as_str()
                .unwrap()
                .to_owned();
            verified(&store, &scope, &twins.text);
            materialize(&store);
            let before = given(daemon, route, there).await;
            for read in &before {
                assert!(read.contains(twins.text.as_str()), "{before:?}");
            }
            for step in 0..steps {
                let standing: Vec<usize> = (0..memories.len())
                    .filter(|&at| memories[at].1 != Standing::Erased)
                    .collect();
                let live: Vec<usize> = (0..memories.len())
                    .filter(|&at| memories[at].1 == Standing::Live)
                    .collect();
                let act = match dice.roll(12) {
                    0 | 1 if !standing.is_empty() => "erase",
                    2 => "delete the session",
                    3 => "expire",
                    4 => "collect",
                    5 => "maintain",
                    6 => "materialize",
                    7 | 8 => "capture again",
                    9 => "state again",
                    10 if !live.is_empty() => "retire",
                    _ => "ask the collector",
                };
                println!("seed {seed} step {step}: {act}");
                *tally.entry(act).or_default() += 1;
                match act {
                    "erase" => {
                        let at = standing[dice.roll(standing.len())];
                        erase_once(daemon, &memories[at].0).await;
                        memories[at].1 = Standing::Erased;
                    }
                    "delete the session" => delete_session(daemon).await,
                    "expire" => drop(store.expire_harness_captures(expiry).unwrap()),
                    "collect" => drop(store.run_staging_maintenance(expiry).unwrap()),
                    "maintain" => maintain(daemon),
                    "materialize" => materialize(&store),
                    "capture again" => {
                        let session = [SESSION, "ses-other"][dice.roll(2)];
                        let id = format!("msg-{step}");
                        let message = (id.as_str(), twins.text.as_str());
                        let at = twins.observed_at;
                        captures.push(capture_in(session, &store, daemon.project(), message, at));
                    }
                    "state again" => {
                        let name = format!("ours-{step}");
                        write(daemon, &name, vec![insert(&name, "same")]).await;
                        let cited = &captures[dice.roll(captures.len())];
                        if reads(daemon, cited) {
                            cite(&store, &format!("dec-{name}"), &cited.evidence_id);
                        }
                        memories.push((name, Standing::Live));
                    }
                    "retire" => {
                        let at = live[dice.roll(live.len())];
                        let name = memories[at].0.clone();
                        write(
                            daemon,
                            &format!("retire-{name}"),
                            vec![retire_decision(&name)],
                        )
                        .await;
                        memories[at].1 = Standing::Retired;
                    }
                    // A planted fault for the oracle's own test: the store's delete, named by a capture of ours.
                    _ if std::env::var("H343_PLANT")
                        .is_ok_and(|plant| plant == "delete-by-evidence") =>
                    {
                        let request = kernel::ArtifactDeletionRequest {
                            intent: intent(&format!("plant-{seed}-{step}")),
                            identity: kernel::ArtifactDeletionIdentity::EvidenceId(
                                twins.ours.evidence_id.clone(),
                            ),
                            kind: kernel::ArtifactDeletionKind::Delete,
                            operator_id: None,
                            target_locator: None,
                            reason: None,
                            deleted_at: now_ms(),
                        };
                        println!(
                            "PLANT: delete_artifact by the evidence id of ours: {:?}",
                            store
                                .delete_artifact(request)
                                .map(|result| result.affected_object_ids.len())
                        );
                    }
                    _ => {
                        let wait = Instant::now() + Duration::from_secs(10);
                        let gone = store.reclaim_artifact(&twins.ours.digest, now_ms(), wait);
                        assert_eq!(gone, Ok(false), "the twin's file under an asked reclaim");
                    }
                }
                twins.assert_theirs_whole();
                assert_eq!(
                    given(daemon, route, there).await,
                    before,
                    "seed {seed} step {step}: {act}"
                );
            }
            // Everything of ours ends.
            println!("seed {seed}: the end of everything of ours");
            for (name, standing) in &mut memories {
                if *standing != Standing::Erased {
                    erase_once(daemon, name).await;
                    *standing = Standing::Erased;
                }
            }
            delete_session(daemon).await;
            store.expire_harness_captures(expiry).unwrap();
            let mut done_all = false;
            for _ in 0..6 {
                materialize(&store);
                maintain(daemon);
                store.run_staging_maintenance(expiry).unwrap();
                let mut every = true;
                for (name, _) in &memories {
                    every &= erase_once(daemon, name).await;
                }
                if every {
                    done_all = true;
                    break;
                }
            }
            assert!(
                done_all,
                "seed {seed}: an erase of ours never answered done"
            );
            twins.assert_theirs_whole();
            assert_eq!(
                given(daemon, route, there).await,
                before,
                "seed {seed}: at the end"
            );
            for message in &captures {
                assert_refused(daemon, message);
            }
            assert!(
                !object(daemon, &alone).exists(),
                "seed {seed}: the file of ours alone"
            );
            drop(store);
            let Twins {
                daemon,
                text,
                theirs,
                _elsewhere,
                ..
            } = twins;
            let home = daemon.shutdown_keeping_data().await;
            let reopened = opened(home.path());
            assert_eq!(
                reopened.read_artifact(&theirs).expect("the twin"),
                text.as_bytes()
            );
            for message in &captures {
                let read = reopened
                    .read_artifact(message)
                    .map_err(|error| error.kind());
                assert_eq!(read, Err(ArtifactErrorKind::ReferenceUnavailable));
            }
            drop(_elsewhere);
        }
        println!("h343: {histories} histories from seed {first}, {steps} steps each: {tally:?}");
    }

    /// What the family holds of one session's messages: each text with the count of its live occurrences.
    type Shelf = BTreeMap<String, i64>;

    /// Runs the claim consumer, then lets the loop run until the family stands at the Kernel's tip and holds of each
    /// session what the model holds.
    async fn settled(daemon: &KernelDaemon, shelves: &BTreeMap<&'static str, Shelf>) {
        materialize(&daemon.store());
        let want = shelves.clone();
        let level = move |root: &Path| {
            let mut sessions = want.iter();
            sessions.all(|(session, shelf)| live_of(root, session) == *shelf)
        };
        step_to(daemon, level).await;
    }

    /// The same beside a search projection, where the words stand in a family's payloads: three sessions hold the
    /// message, ours and a second of our workspace and the twin of another workspace, under one message id. Our
    /// workspace takes its ends in a generated order (the delete of its session, the expiry of its captures, the same
    /// words captured again, a rebuild of the family), and behind each the family holds of every session what the model
    /// holds: the twin's one message at every step. At the end the family is rebuilt, by an order or by a start of the
    /// next daemon on the files, and the text that ours alone held stands in no cell and in no file of the projection.
    #[tokio::test(flavor = "multi_thread", worker_threads = 3)]
    async fn generated_orders_beside_a_projection_keep_the_twins_messages() {
        let (first, histories) = (number("H343_FIRST", 0), number("H343_HISTORIES", 3));
        let steps = number("H343_STEPS", 8);
        let mut tally = BTreeMap::<&str, u64>::new();
        for seed in first..first + histories {
            let mut dice = Dice(seed.wrapping_mul(2).wrapping_add(1));
            let (ended, same) = (prose("ended", 12), prose("same", 12));
            let elsewhere = tempfile::tempdir().unwrap();
            let scene = Scene::with(&ended, async |daemon, at| {
                let (store, project) = (daemon.store(), daemon.project());
                capture(&store, project, "msg-ended", &ended, at);
                capture(&store, project, "msg-same", &same, at);
                capture_in(STANDING, &store, project, ("msg-same", &same), at);
                write(daemon, "ours", vec![insert("ours", "same")]).await;
                let twin = ("msg-same", same.as_str());
                capture_in("ses-theirs", &store, elsewhere.path(), twin, at + DAY_MS)
            });
            let (scene, theirs) = scene.await;
            let Scene {
                mut daemon,
                observed_at,
                ..
            } = scene;
            let expiry = observed_at + HARNESS_CAPTURE_RETENTION_MS;
            let ours = [(prose(KEPT, 12), 1), (ended.clone(), 1), (same.clone(), 1)];
            let mut shelves: BTreeMap<&'static str, Shelf> = BTreeMap::new();
            shelves.insert(SESSION, ours.into());
            shelves.insert(STANDING, [(same.clone(), 1)].into());
            shelves.insert("ses-theirs", [(same.clone(), 1)].into());
            settled(&daemon, &shelves).await;
            // Our memories of the words, each with whether it was erased.
            let mut memories = vec![("ours".to_string(), false)];
            for step in 0..steps {
                let act = match dice.roll(12) {
                    0 | 1 => "delete the session",
                    2 | 3 => "expire",
                    4..=6 => "capture again",
                    7 => "rebuild",
                    8 => "maintain",
                    9 => "state again",
                    10 => "erase",
                    _ => "materialize",
                };
                println!("seed {seed} step {step}: {act}");
                *tally.entry(act).or_default() += 1;
                let store = daemon.store();
                match act {
                    "delete the session" => {
                        delete_session(&daemon).await;
                        shelves.insert(SESSION, Shelf::new());
                    }
                    "expire" => {
                        // A planted fault for the oracle's own test: the sweep's clock passes the twin's deadline too.
                        let planted =
                            std::env::var("H343_PLANT").is_ok_and(|plant| plant == "expire-all");
                        let clock = if planted { expiry + 2 * DAY_MS } else { expiry };
                        store.expire_harness_captures(clock).unwrap();
                        shelves.insert(SESSION, Shelf::new());
                        shelves.insert(STANDING, Shelf::new());
                    }
                    "capture again" => {
                        let session = [SESSION, STANDING][dice.roll(2)];
                        let id = format!("msg-{step}");
                        let message = (id.as_str(), same.as_str());
                        capture_in(session, &store, daemon.project(), message, observed_at);
                        *shelves
                            .get_mut(session)
                            .unwrap()
                            .entry(same.clone())
                            .or_default() += 1;
                    }
                    "rebuild" => {
                        materialize(&store);
                        rebuild(&daemon).await;
                    }
                    "maintain" => maintain(&daemon),
                    "state again" => {
                        let name = format!("ours-{step}");
                        write(&daemon, &name, vec![insert(&name, "same")]).await;
                        memories.push((name, false));
                    }
                    "erase" => {
                        let at = dice.roll(memories.len());
                        erase_once(&daemon, &memories[at].0).await;
                        memories[at].1 = true;
                    }
                    _ => materialize(&store),
                }
                drop(store);
                settled(&daemon, &shelves).await;
                assert_eq!(
                    daemon.store().read_artifact(&theirs).expect("the twin"),
                    same.as_bytes()
                );
                assert!(
                    searched(daemon.data_home(), "same0003") >= 1,
                    "the twin's words are found"
                );
            }
            // Everything of ours ends: its memories erased, its session deleted, its captures expired.
            println!("seed {seed}: the end");
            // A planted fault for the last check's own test: one memory of ours is left as it stands.
            let kept = std::env::var("H343_PLANT").is_ok_and(|plant| plant == "keep-memory");
            for (name, _) in memories.iter().skip(usize::from(kept)) {
                erase_once(&daemon, name).await;
            }
            delete_session(&daemon).await;
            daemon.store().expire_harness_captures(expiry).unwrap();
            shelves.insert(SESSION, Shelf::new());
            shelves.insert(STANDING, Shelf::new());
            let ended_went = !shelves[SESSION].contains_key(&ended);
            if seed % 2 == 0 {
                materialize(&daemon.store());
                rebuild(&daemon).await;
            } else {
                let replaced = families(daemon.data_home());
                let home = daemon.shutdown_keeping_data().await;
                daemon = restarted(home, replaced).await;
            }
            settled(&daemon, &shelves).await;
            let root = daemon.data_home();
            if ended_went {
                assert_eq!(
                    cells(root, families(root), &ended),
                    [],
                    "seed {seed}: the ended text in the family"
                );
            }
            assert_eq!(live_of(root, "ses-theirs"), [(same.clone(), 1)].into());
            // Behind the rebuild a search of the family for a word of the shared text finds one row, the twin's, and
            // the text that our memories alone held stands in no cell.
            assert_eq!(
                searched(root, "same0003"),
                1,
                "seed {seed}: the rows that hold the words"
            );
            assert_eq!(cells(root, families(root), &prose("samewhy", 12)), []);
            let home = daemon.shutdown_keeping_data().await;
            let copy = copied(home.path());
            if ended_went && seed % 2 == 1 {
                assert_eq!(projection_files(copy.path(), &ended), Vec::<String>::new());
            }
            assert_eq!(
                opened(copy.path())
                    .read_artifact(&theirs)
                    .expect("the twin"),
                same.as_bytes()
            );
        }
        println!(
            "h343 projection: {histories} histories from seed {first}, {steps} steps each: {tally:?}"
        );
    }

    /// A hold that pins one workspace's evidence of the words, taken while that workspace alone held them, keeps the
    /// other workspace's erase of the same words at `pending` once both have erased: the files stand under the pin, no
    /// live evidence names them, and nothing of the second workspace is in the hold. The hold is a source hold in one
    /// arm and a memory review's execution hold under our project's binding in the next, each taken on the daemon's
    /// own Kernel store; no review runs. The wait ends with the hold's release. The control has no hold, and both
    /// erases are `done` at their second call.
    #[tokio::test(flavor = "multi_thread", worker_threads = 3)]
    async fn a_hold_on_one_workspaces_ended_evidence_keeps_the_other_workspaces_erase_pending() {
        use std::num::{NonZeroU64, NonZeroUsize};
        for pin in ["a source hold", "a review's execution hold", "no hold"] {
            let daemon = start_opencode().await;
            let store = daemon.store();
            write(&daemon, "ours", vec![insert("ours", "same")]).await;
            materialize(&store);
            let source = kernel::SourceHoldBinding {
                consumer_id: daemon::claim_sources::CLAIM_CONSUMER.to_owned(),
                lease_epoch: store.lease_epoch(),
                source_policy_version: "source-policy.v1".to_owned(),
            };
            let bounds = kernel::SourceHoldBounds {
                admission: kernel::SourceHoldAdmission {
                    max_references: NonZeroUsize::new(1024).unwrap(),
                    max_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
                },
                max_descriptor_rows: NonZeroUsize::new(1024).unwrap(),
                expiry_ms: NonZeroU64::new(60 * 60 * 1000).unwrap(),
            };
            let incarnation = "SELECT database_incarnation_id FROM kernel_format_marker";
            let incarnation =
                kernel(daemon.data_home()).query_row(incarnation, [], |row| row.get(0));
            let review = kernel::MemoryReviewerHoldBinding {
                project_digest: daemon.project_digest(),
                kernel_incarnation: incarnation.unwrap(),
                memstore_incarnation: "m".repeat(32),
                subject: "job-of-ours".to_owned(),
                generation: 1,
            };
            // Our two published rows, the only evidence that stands so far.
            let ours: Vec<String> = {
                let store = kernel(daemon.data_home());
                let rows =
                    "SELECT evidence_id FROM evidence_meta WHERE invalidated_commit_seq IS NULL";
                let mut rows = store.prepare(rows).unwrap();
                let rows = rows.query_map([], |row| row.get(0)).unwrap();
                rows.map(Result::unwrap).collect()
            };
            assert_eq!(ours.len(), 2);
            let held = pin != "no hold";
            let release: Box<dyn Fn()> = match pin {
                "a source hold" => {
                    let hold = store.capture_source_hold(&source, bounds).unwrap();
                    let store = daemon.store();
                    Box::new(move || {
                        (store.release_source_hold(&source, &hold.hold_id, now_ms())).unwrap();
                    })
                }
                "a review's execution hold" => {
                    let an_hour = now_ms() + 60 * 60 * 1000;
                    let hold = store
                        .acquire_execution_hold(&review, &ours, an_hour)
                        .unwrap();
                    let store = daemon.store();
                    Box::new(move || {
                        store
                            .release_execution_hold(&hold.hold_id, &review)
                            .unwrap()
                    })
                }
                _ => Box::new(|| ()),
            };
            let elsewhere = tempfile::tempdir().unwrap();
            let there = elsewhere.path();
            let route = daemon.bind_root_as(9, there, "opencode").await;
            let send = async |key: &str, operations: Vec<Value>| {
                let request = commit_request(there, key, key, operations);
                let answer = daemon.call_on(route, request).await;
                assert_eq!(answer["state"]["kind"], "available", "{answer}");
                answer["erase"].clone()
            };
            send("theirs", vec![insert("theirs", "same")]).await;
            materialize(&store);
            let (text, why) = (prose("same", 12), prose("samewhy", 12));
            let stand = || (published(&daemon, &text), published(&daemon, &why));
            let waits = pending("claim_artifacts");
            // Four rows are published, two a workspace; the hold pins the two that stood when it was taken.
            let pinned = "SELECT COUNT(*) FROM capture_pin_refs WHERE released_at IS NULL";
            let live = "SELECT COUNT(*) FROM evidence_meta WHERE invalidated_commit_seq IS NULL";
            let rows = [pinned, live].map(|sql| count(daemon.data_home(), sql));
            assert_eq!(rows, [if held { 2 } else { 0 }, 4], "{pin}");

            // Ours erases first. Its own rows are in the hold, and the other workspace's live rows name the files.
            write(&daemon, "erase-ours", vec![erase("ours")]).await;
            materialize(&store);
            let ours = write(&daemon, "erase-ours", vec![erase("ours")]).await;
            assert_eq!(
                ours["erase"],
                if held { waits.clone() } else { done() },
                "{pin}"
            );
            assert_eq!(stand(), (true, true));
            // Theirs erases. None of its rows is in the hold.
            assert_eq!(send("erase-theirs", vec![erase("theirs")]).await, waits);
            materialize(&store);
            maintain(&daemon);
            let theirs = send("erase-theirs", vec![erase("theirs")]).await;
            assert_eq!(theirs, if held { waits.clone() } else { done() }, "{pin}");
            assert_eq!(
                stand(),
                (held, held),
                "{pin}: the erased words stand for the hold alone"
            );
            println!(
                "{pin}: the other workspace's erase at its second call: {theirs}; the files stand: {:?}",
                stand()
            );
            if !held {
                continue;
            }
            release();
            assert_eq!(
                send("erase-theirs", vec![erase("theirs")]).await,
                done(),
                "{pin}"
            );
            let ours = write(&daemon, "erase-ours", vec![erase("ours")]).await;
            assert_eq!(ours["erase"], done(), "{pin}");
            assert_eq!(stand(), (false, false), "{pin}");
            println!("{pin}: behind the release both erases answer done, and the files are gone");
        }
    }
}
