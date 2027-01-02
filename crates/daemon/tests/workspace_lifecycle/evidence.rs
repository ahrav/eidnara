//! What an end leaves of evidence (issue #2025): a deletion followed by a rebuild, and equal bytes under two grants. And
//! what an erase of one record or a delete of a project's memory does with the source message that an erased record
//! cited (issue #2286): it ends the message where no live row cites it any more. And what a maintenance pass does with
//! one whose last citing memory was corrected or retired (issue #2390): it ends it too.
//!
//! An end is an erase of one record, an expiry, or the delete of a session. The daemon runs in the test's process, so
//! that a sweep and the collector take their clock from the test. A capture is published as the daemon's own source
//! capture publishes one. Every planted text is of made-up words.

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use daemon::claim_sources::ClaimMaterializer;
use daemon::harness_sources::{
    HARNESS_CAPTURE_RETENTION_MS, Harness, SessionIdentity, SourcePublisher, UnitDisposition,
    opencode_units, publish_screened,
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
    ArtifactErrorKind, ArtifactHandle, ArtifactIngestRequest, ArtifactStorageStep, BackupRequest,
    ByteRange, CommitIntent, DecisionSpec, ExtractedFact, KernelError, KernelStore, LiveDescriptor,
    MemoryReviewerHoldBinding, ProviderEgress, ReviewBinding, ReviewOwner, ReviewPayload,
    ReviewReadRefusal, ReviewStagedReference, ReviewStagingSpec, ReviewSubject, Sensitivity,
    SourceDependency, SourceSpan, StagingTerminalState, SubjectOrigin,
};
use memory_store::MemoryStore;
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};

use super::claims::{
    NOW, OBJECTS, behind, cite, claims_intent, erased_record, erased_under, evidence_of, live,
    materialize, materialize_within, object, published, spend_claims_key,
};
use super::delete::{MEMORY_STORE, bind_as, delete};
use super::projection::{FAMILIES, REPLACEMENT, SEEDS, rebuild, start_as, start_under};
use super::route::{approve, state, write, write_within};
use super::scene::*;
use super::support::data_files::{holding, rows_holding};
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, envelope, retire_decision,
};
use super::support::memory_reviewer_forms::live_descriptors;
use super::support::memory_reviewer_publish::{kernel_incarnation, now_ms};
use super::support::query_route::limits;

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
    let domain = "harness-capture";
    let mut route = None;
    let seeded = format!("{message}:{}", project.display());
    let seeded = intent(&sha256_hex(seeded.as_bytes()));
    let seeded = store.commit(seeded, |envelope| {
        ensure_domain(envelope, domain)?;
        route = Some(ensure_route_scope(envelope, project)?);
        Ok(String::new())
    });
    seeded.expect("the domain and the scope");
    let (project_id, scope) = route.expect("the route's project");
    let session = SessionIdentity {
        project_id,
        harness: Harness::OpenCode,
        session_id: message["info"]["sessionID"].as_str().unwrap().to_owned(),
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
    let published = publish_screened(&publisher, &units, at, None).expect("the capture");
    let [UnitDisposition::Published(published)] = &published[..] else {
        panic!("{published:?}");
    };
    ArtifactHandle {
        digest: sha256_hex(text.as_bytes()),
        evidence_id: published.evidence_id.clone(),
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
/// memory cites. The captures are observed at `observed_at`: now, by the host's clock that the daemon goes by, unless a test
/// gives another time ([`Scene::over`]).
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
        Self::over(start_as("opencode").await, now_ms(), ended, plant).await
    }

    /// [`Self::with`] over `daemon`, whose captures are observed at `observed_at`.
    async fn over<T>(
        daemon: KernelDaemon,
        observed_at: i64,
        ended: &str,
        plant: impl AsyncFnOnce(&KernelDaemon, i64) -> T,
    ) -> (Self, T) {
        let store = daemon.store();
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

/// How many results the daemon's own search answers for `word`, from a whole reading of its lexical lane. A commit of
/// the daemon's own slices can land inside a query, and that answer alone is asked again.
async fn found(daemon: &KernelDaemon, word: &str) -> usize {
    let body = json!({"query": word, "remaining_ms": 20_000, "destination": "local"});
    loop {
        let answer = daemon.call(envelope("retrieval.query", daemon.project(), body.clone()));
        let answer = answer.await;
        assert_eq!(answer["kind"], "fused", "{answer}");
        let lexical = &answer["lanes"]["lexical"];
        if lexical["reason"] == "snapshot_changed" {
            continue;
        }
        assert_eq!(lexical["status"], "complete", "{answer}");
        assert_eq!(answer["truncated"], false, "{answer}");
        return answer["entries"].as_array().expect("the results").len();
    }
}

/// On a home whose search projection holds what it was built from for 30 days, one sweep on the 31st day behind its
/// capture ends a message under that hold: it is refused by its id and found by no search, while the hold alone keeps its
/// file from an asked reclaim. The message that a live memory cites is read. The daemon's own slices take the text out of
/// the family that stands, and behind the next start no search file holds it and the reclaim takes the file. It rejects a
/// sweep that passes over what the search projection holds, which kept such a message for as long as the daemon was
/// started again within each 30 days, and one that hands the file away under the hold.
///
/// The sweep's clock is ahead of the host's, so that the daemon's own maintenance finds no message due ahead of it.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_message_past_its_30_days_ends_under_the_hold_of_a_search_projection() {
    let ended = prose("overdue", 12);
    let hold_ms = u64::try_from(HARNESS_CAPTURE_RETENTION_MS).unwrap();
    let daemon = start_under("opencode", &[("capture_hold_expiry_ms", hold_ms)]).await;
    (daemon.handler().set_query_route_limits(Some(limits()))).unwrap();
    let observed_at = now_ms() - HARNESS_CAPTURE_RETENTION_MS + DAY_MS;
    let scene = Scene::over(daemon, observed_at, &ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at)
    });
    let (Scene { daemon, kept, .. }, overdue) = scene.await;
    let store = daemon.store();
    assert_read(&daemon, &overdue, &ended);
    assert_eq!(found(&daemon, "overdue0003").await, 1);

    let day_31 = observed_at + HARNESS_CAPTURE_RETENTION_MS + DAY_MS;
    let held = "SELECT COUNT(*) FROM capture_pins p JOIN capture_pin_refs r USING(capture_pin_id)
                WHERE r.evidence_id=?1 AND p.pin_kind='source_hold'
                  AND p.released_at IS NULL AND r.released_at IS NULL AND p.expires_at>?2";
    let held = kernel(daemon.data_home())
        .query_row(held, (&overdue.evidence_id, day_31), |row| row.get(0));
    assert_eq!(held, Ok(1), "the projection's hold lives at the sweep");
    let swept = store.expire_harness_captures(day_31).unwrap();
    assert_refused(&daemon, &overdue);
    assert_eq!((swept.retired, swept.retained), (1, 1));
    assert_eq!(found(&daemon, "overdue0003").await, 0);
    assert_eq!(found(&daemon, "citer0003").await, 1, "the search answers");
    assert_read(&daemon, &kept, &prose(KEPT, 12));
    let again = store.expire_harness_captures(day_31 + 1).unwrap();
    assert_eq!((again.retired, again.retained), (0, 0));
    let kept_file = reclaimed(&store, &overdue);
    assert_eq!(kept_file, Ok(false), "the hold keeps the file");
    assert!(published(&daemon, &ended));

    materialize(&store);
    step_past(&daemon, &ended).await;
    let replaced = families(daemon.data_home());
    drop(store);
    let home = daemon.shutdown_keeping_data().await;
    let daemon = restarted(home, replaced).await;
    assert_refused(&daemon, &overdue);
    assert_eq!(reclaimed(&daemon.store(), &overdue), Ok(true));
    let home = daemon.shutdown_keeping_data().await;
    let copy = copied(home.path());
    assert_family_without(copy.path(), &ended);
    opened_with_kept(copy.path(), &kept);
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
    delete_session(&scene.daemon).await;
    let read = store.read_artifact(&evidence).map_err(|error| error.kind());
    assert_eq!(read, Err(ArtifactErrorKind::ReferenceUnavailable));
    assert_eq!(reclaimed(&store, &evidence), Ok(false));
    assert!(published(&scene.daemon, &ended));

    materialize(&store);
    rebuild(&scene.daemon).await;
    assert_eq!(reclaimed(&store, &evidence), Ok(true));
    assert!(!published(&scene.daemon, &ended));
}

/// Asks for the file of `capture`, which waits for no grace, and says whether the file is gone.
fn reclaimed(store: &KernelStore, capture: &ArtifactHandle) -> Result<bool, KernelError> {
    let wait = Instant::now() + Duration::from_secs(120);
    store.reclaim_artifact(&capture.digest, now_ms(), wait)
}

/// Has the store refuse each commit that would end a message behind its last citation, whichever loop makes the pass, so
/// that a test of an erase reads its message until the erase ends it.
fn refuse_citation_ends(daemon: &KernelDaemon) -> Connection {
    let direct = Connection::open(daemon.data_home().join(KERNEL_STORE)).unwrap();
    let refuse = "CREATE TRIGGER refuse BEFORE INSERT ON commit_log
                  WHEN NEW.operation_key LIKE 'source-citation-end:%'
                  BEGIN SELECT RAISE(ABORT,'refused'); END;";
    direct.execute_batch(refuse).unwrap();
    direct
}

/// One pass of the maintenance loop. The daemon's own loop can make another at any time, so a test asserts that a file
/// stands only where something keeps it.
pub fn maintain(daemon: &KernelDaemon) {
    maintain_at(daemon, now_ms());
}

fn maintain_at(daemon: &KernelDaemon, now: i64) {
    pass_at(&daemon.memory_store().unwrap(), &daemon.store(), now);
}

fn pass_at(memory: &MemoryStore, kernel: &KernelStore, now: i64) -> bool {
    let pass = sweep_and_sample(memory, Some(kernel), now, None, &|| false).unwrap();
    assert!(pass.healthy);
    pass.advanced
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

/// A home whose generations hold a staging temp with a database of an ended text, as a killed stager leaves one: the erase
/// answers `pending`, and behind one rebuild `done`, with no temp and no file of the generations that holds the text. So it
/// is for the text of an erased memory, of a deleted session's message and of an expired one. It rejects a rebuild that
/// leaves the temp, and a cure that hides the temp from the erase's check. The family that stands was built ahead of the end
/// and is a cause of `pending` too; `a_projection_file_of_unknown_origin_is_pending` shows the temp as the one cause.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_temp_that_holds_an_ended_text_goes_with_one_rebuild() {
    for end in ["erase", "delete", "expiry"] {
        let ended = prose("ended", 12);
        let scene = Scene::with(&ended, async |daemon, at| {
            let memory = match end {
                "erase" => ended.clone(),
                _ => prose("note", 12),
            };
            let note = json!({"op": "insert_decision", "spec": spec("note", 1, &memory, "")});
            write(daemon, "note", vec![note]).await;
            if end != "erase" {
                capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at);
            }
        });
        let (scene, ()) = scene.await;
        let (daemon, past_deadlines) = (scene.daemon, scene.observed_at + PAST_DEADLINES_MS);
        let root = daemon.data_home();
        let seed = databases(root).into_iter().find(|it| it.starts_with(SEEDS));
        let temp = root.join(SEEDS).join("tmp-0123456789abcdef");
        std::fs::create_dir(&temp).unwrap();
        std::fs::copy(root.join(seed.unwrap()), temp.join("search.sqlite")).unwrap();
        let held = || holding(&root.join(SEEDS), &[&ended]).remove(0);
        assert_eq!(held().len(), 2, "{end}: {:?}", held());

        match end {
            "delete" => delete_session(&daemon).await,
            "expiry" => {
                let swept = daemon.store().expire_harness_captures(past_deadlines);
                assert_eq!(swept.unwrap().retired, 1);
            }
            // The erase itself is asked below, in each case.
            "erase" => {}
            other => unreachable!("{other}"),
        }
        let first = write(&daemon, "erase", vec![erase("note")]).await;
        assert_eq!(first["erase"], pending("search_projection"), "{end}");
        materialize(&daemon.store());
        rebuild(&daemon).await;
        materialize(&daemon.store());
        let answer = write(&daemon, "erase", vec![erase("note")]).await;
        assert_eq!(answer["erase"], done(), "{end}");
        assert!(!temp.exists(), "{end}");
        assert_eq!(held(), Vec::<String>::new(), "{end}");
        daemon.shutdown().await;
    }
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
    refuse_citation_ends(&daemon);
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
/// one that ends what a live row cites or the captures of its caller's session alone, a commit of more than 256
/// objects, and a part's first commit that ends captures in the room of its descriptors.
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
    // The request's commit and one batch. The consumer passes them while the call waits for it, as the daemon's runner
    // does, so that the retirement behind the wait has the rest of the deadline.
    let taken = daemon.tip() + 2;
    let consumer = behind(
        {
            let store = Arc::clone(&store);
            move || store.tip().unwrap() >= taken
        },
        {
            let store = Arc::clone(&store);
            move || materialize_within(&store, CLAIM_SLICE_BOUNDS.commits)
        },
    );
    erased(&daemon.call_on(operator, request.clone()).await);
    consumer.join().unwrap();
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
    // The consumer's step ended the descriptors ahead of the delete's first commit, and their room in it stays theirs:
    // it ends the first part's 126 evidence objects and four captures. One capture more is a part's commit past 256.
    let first = format!(
        "SELECT COUNT(*) FROM object_registry WHERE object_kind='evidence' AND invalidated_commit_seq=
         (SELECT MIN(invalidated_commit_seq) FROM object_registry
          WHERE object_kind='evidence' AND invalidated_commit_seq>{before})"
    );
    assert_eq!(count(daemon.data_home(), &first), 126 + 4);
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

/// Messages of three standing sessions say what a memory says, a tool's result too, and the memory cites one of them alone.
/// Another message says something else, another project's says the same, and one is cited by a second memory. The erase ends
/// the first four, and no file holds their words behind its `done` but for the two that stay. A repeat commits nothing.
/// Rejects an erase that ends what its memory cited alone, or messages alone, or those of its caller's session alone; one
/// that takes the other message, or the other project's; and a `done` ahead of the file's end.
#[tokio::test]
async fn an_erase_ends_each_stored_message_that_says_its_words() {
    let daemon = start_opencode().await;
    let (store, project, at) = (daemon.store(), daemon.project(), now_ms());
    let said = prose("said", 12);
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &said, "")});
    write(&daemon, "notes", vec![note, insert("second", "second")]).await;
    let mut ended = Vec::new();
    for (session, id) in [
        (SESSION, "cited"),
        (SESSION, "again"),
        ("ses-other", "there"),
    ] {
        let text = format!("In {id} we say: {said}");
        let message = (id, text.as_str());
        ended.push((capture_in(session, &store, project, message, at), text));
    }
    let output = format!("config: {said}");
    let result = printed("tool", &output, 120);
    ended.push((capture_one(&store, project, &result, &output, at), output));
    cite(&store, "dec-note", &ended[0].0.evidence_id);
    let others = prose("others", 12);
    let other = capture(&store, project, "other", &others, at);
    let held = format!("For both: {said}");
    let of_second = capture(&store, project, "both", &held, at);
    cite(&store, "dec-second", &of_second.evidence_id);
    let elsewhere = tempfile::tempdir().unwrap();
    let theirs = format!("Here too: {said}");
    let their_message = capture(&store, elsewhere.path(), "theirs", &theirs, at);

    let first = write(&daemon, "erase", vec![erase("note")]).await;
    for (message, _) in &ended {
        assert_refused(&daemon, message);
    }
    assert_ne!(
        first["erase"],
        done(),
        "the consumer has yet to pass the end"
    );
    erased_record(&daemon, "note").await;
    for (message, text) in &ended {
        assert_ended(&daemon, message, text);
    }
    assert_read(&daemon, &other, &others);
    assert_read(&daemon, &of_second, &held);
    assert_read(&daemon, &their_message, &theirs);
    let tip = daemon.tip();
    let again = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!((&again["erase"], daemon.tip()), (&done(), tip));
}

/// The disk refuses at first to remove the file of a message that says the erased words, and not that of the
/// daemon's own copy, and the erase is `pending` with `claim_artifacts` until a maintenance pass takes it. Rejects an erase that hands the file over once and answers `done`, and
/// a pass that leaves the file to the repeat.
#[tokio::test]
async fn an_erase_is_pending_while_the_file_of_a_message_that_says_its_words_stands() {
    let daemon = start_opencode().await;
    let (store, said) = (daemon.store(), prose("said", 12));
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &said, "")});
    write(&daemon, "note", vec![note]).await;
    let text = format!("We say: {said}");
    let message = capture(&store, daemon.project(), "msg", &text, now_ms());
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    // The erase asks for both files, in the order of their digests.
    let own = "SELECT artifact_digest FROM evidence_meta WHERE evidence_id<>?1";
    let own = kernel(daemon.data_home()).query_row(own, [&message.evidence_id], |row| row.get(0));
    let own: String = own.unwrap();
    let (of_message, mut asked) = (usize::from(own < message.digest), 0);
    let refused = move || {
        let is_message = asked == of_message;
        asked += 1;
        is_message.then(|| rustix::io::Errno::NOSPC.raw_os_error())
    };
    store.on_storage_step_for_test(ArtifactStorageStep::Unlink, refused);
    let kept = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(kept["erase"], pending("claim_artifacts"));
    assert_refused(&daemon, &message);
    assert!(published(&daemon, &text));
    store.on_storage_step_for_test(ArtifactStorageStep::Unlink, || None);
    maintain(&daemon);
    assert!(!published(&daemon, &text));
    let gone = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(gone["erase"], done());
    assert_ended(&daemon, &message, &text);
}

/// A consumer that is behind keeps the file of a message that the erase ended, and the first maintenance pass behind its step
/// takes the file, with no repeat of the erase. Rejects a pass that leaves it to the collector's grace.
#[tokio::test]
async fn a_pass_behind_the_consumers_step_takes_the_file_of_an_erased_message() {
    let daemon = start_opencode().await;
    let said = prose("said", 12);
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &said, "")});
    write(&daemon, "note", vec![note]).await;
    let text = format!("We say: {said}");
    capture(&daemon.store(), daemon.project(), "msg", &text, now_ms());
    write(&daemon, "erase", vec![erase("note")]).await;
    maintain(&daemon);
    assert!(published(&daemon, &text));
    materialize(&daemon.store());
    maintain(&daemon);
    assert!(!published(&daemon, &text));
}

/// The search files are built anew between an erase, which a pass at work holds at `pending`, and its cut: they hold a message
/// that says the words, which the cut then ends. The repeat asks for one more rebuild and is `done` behind it. Rejects a
/// `done` by the erase's own commit, which those files were built behind.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn search_files_built_ahead_of_the_cut_hold_the_erase_back() {
    let daemon = start_as("opencode").await;
    let (store, said) = (daemon.store(), prose("said", 12));
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &said, "")});
    write(&daemon, "note", vec![note]).await;
    capture(
        &store,
        daemon.project(),
        "msg",
        &format!("We say: {said}"),
        now_ms(),
    );
    materialize(&store);
    let memory = daemon.memory_store().unwrap();
    let at_work = memory.begin_pass(daemon.project());
    write_within(&daemon, "erase", erase("note"), 3_000).await;
    materialize(&store);
    rebuild(&daemon).await;
    let needle = said.split(' ').next().unwrap();
    assert_projected(daemon.data_home(), needle);
    drop((at_work, memory));
    let held = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(held["erase"], pending("search_projection"));
    materialize(&store);
    rebuild(&daemon).await;
    materialize(&store);
    let gone = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(gone["erase"], done());
    let root = daemon.data_home();
    assert_eq!(projection_files(root, needle), [""; 0]);
    let stores = [KERNEL_STORE, MEMORY_STORE].map(str::to_owned);
    assert_eq!(cells(root, stores.to_vec(), needle), []);
}

/// Stages `text` as the one fact of a review's subject `id` of the project `digest`, as the summarizer hands one on.
fn staged(
    store: &KernelStore,
    digest: &str,
    id: &str,
    text: &str,
) -> (ReviewStagedReference, ReviewBinding) {
    let binding = ReviewBinding {
        project_digest: digest.to_owned(),
        domain_id: "memory".to_owned(),
        owner: ReviewOwner::Job {
            job_id: id.to_owned(),
        },
        subject_source: SourceDependency {
            source_kind: "session".to_owned(),
            source_id: SESSION.to_owned(),
            source_revision: 1,
        },
        reference_sources: Vec::new(),
    };
    let whole = ByteRange { start: 0, end: 4 };
    let payload = ReviewPayload::Subject(ReviewSubject {
        facts: vec![ExtractedFact {
            text: text.to_owned(),
            spans: vec![SourceSpan {
                alias: "s1".to_owned(),
                start: 0,
                end: 4,
            }],
        }],
        origins: vec![SubjectOrigin {
            alias: "s1".to_owned(),
            message_id: "m2".to_owned(),
            ordinal: 2,
            block_ids: vec!["m2#0".to_owned()],
            block_hashes: vec!["0".repeat(64)],
            ranges: vec![whole],
        }],
    });
    let now = now_ms();
    let reference = store.stage_review_input(ReviewStagingSpec {
        extraction_run_id: format!("run-{id}"),
        candidate_id: id.to_owned(),
        producer: "history_summarizer".to_owned(),
        binding: binding.clone(),
        payload,
        recorded_at: now,
        queue_deadline_at: now + 60_000,
        dependencies: None,
    });
    let ended =
        store.finish_staging_run(&format!("run-{id}"), StagingTerminalState::Completed, now);
    ended.expect("the run ends");
    (reference.expect("the subject"), binding)
}

/// The facts of a session that wait for a review say a memory's words. The erase puts the marker in their place, and the
/// review is refused them; what another review of the project reads, and one of another project, stays. Where the store
/// refuses that write the erase is `pending`. Rejects an erase that leaves the staged facts, one that takes those of the whole
/// store, one that leaves their old bytes to the log, and a `done` beside a write that failed.
#[tokio::test]
async fn an_erase_blanks_the_facts_that_wait_for_a_review() {
    let daemon = start_opencode().await;
    let (store, said) = (daemon.store(), prose("said", 12));
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &said, "")});
    write(&daemon, "note", vec![note]).await;
    let (ours, theirs) = (daemon.project_digest(), "a".repeat(64));
    let fact = format!("The user says {said}");
    let [held, other, foreign] = [
        (&ours, "held", &fact),
        (&ours, "other", &prose("others", 12)),
        (&theirs, "foreign", &fact),
    ]
    .map(|(digest, id, text)| staged(&store, digest, id, text));
    let read = |(reference, binding): &(ReviewStagedReference, ReviewBinding)| {
        store
            .read_review_input(reference, binding, now_ms())
            .map(|_| ())
    };
    assert_eq!(read(&held), Ok(()));

    let direct = Connection::open(daemon.data_home().join(KERNEL_STORE)).unwrap();
    let refuse = "CREATE TRIGGER refuse BEFORE UPDATE ON candidates BEGIN SELECT RAISE(ABORT,'refused'); END";
    direct.execute_batch(refuse).unwrap();
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let refused = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(refused["erase"], pending("session_history"));
    direct.execute_batch("DROP TRIGGER refuse").unwrap();
    let blanked = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(blanked["erase"], done());
    assert_eq!(read(&held), Err(ReviewReadRefusal::Changed.into()));
    assert_eq!((read(&other), read(&foreign)), (Ok(()), Ok(())));
    let needle = said.split(' ').next().unwrap();
    let kernel = vec![KERNEL_STORE.to_owned()];
    let held = cells(daemon.data_home(), kernel, needle);
    let foreign = (KERNEL_STORE.to_owned(), "candidates".to_owned());
    assert_eq!(held, [foreign]);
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
    refuse_citation_ends(&daemon);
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
    refuse_citation_ends(&daemon);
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
    refuse_citation_ends(&daemon);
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

/// One pass of the maintenance loop, and what holds behind each: [`recount`].
fn maintain_and_recount(daemon: &KernelDaemon) {
    maintain(daemon);
    recount(daemon.data_home(), now_ms());
}

/// It rejects a pass that takes the file of what is live, cited or held, and one that leaves a message for which none of
/// the three stands. No file is gone whose evidence is live, cited or pinned. And no message that a decision once cited,
/// by its own row or by an event, is live without a live row that cites it, its descriptor among them, or a memory
/// review's hold at `now`.
fn recount(root: &Path, now: i64) {
    let store = kernel(root);
    let owned = "SELECT artifact_digest FROM evidence_meta e WHERE invalidated_commit_seq IS NULL
                 OR evidence_id IN (SELECT evidence_id FROM observations WHERE invalidated_commit_seq IS NULL)
                 OR evidence_id IN (SELECT evidence_id FROM asserted_edges WHERE invalidated_commit_seq IS NULL)
                 OR evidence_id IN (SELECT evidence_id FROM decisions WHERE invalidated_commit_seq IS NULL)
                 OR evidence_id IN (SELECT c.evidence_id FROM decision_events c JOIN decisions d USING(decision_id)
                                    WHERE d.invalidated_commit_seq IS NULL)
                 OR EXISTS(SELECT 1 FROM capture_pin_refs r JOIN capture_pins p USING(capture_pin_id)
                           WHERE r.evidence_id=e.evidence_id AND r.released_at IS NULL AND p.released_at IS NULL)";
    let mut owned = store.prepare(owned).unwrap();
    let owned = owned.query_map([], |row| row.get::<_, String>(0)).unwrap();
    for digest in owned.map(Result::unwrap) {
        let file = root.join(OBJECTS).join(&digest[..2]).join(&digest[2..]);
        assert!(file.is_file(), "the file of {digest}");
    }
    let left = "SELECT evidence_id FROM evidence_meta
                WHERE retention_class='harness_capture' AND invalidated_commit_seq IS NULL
                  AND object_id IN (SELECT object_id FROM object_registry WHERE object_kind='evidence')
                INTERSECT SELECT evidence_id FROM (SELECT evidence_id FROM decisions
                                                   UNION SELECT evidence_id FROM decision_events)
                EXCEPT SELECT evidence_id FROM observations WHERE invalidated_commit_seq IS NULL
                EXCEPT SELECT evidence_id FROM decisions WHERE invalidated_commit_seq IS NULL
                EXCEPT SELECT c.evidence_id FROM decision_events c JOIN decisions d USING(decision_id)
                       WHERE d.invalidated_commit_seq IS NULL
                EXCEPT SELECT evidence_id FROM asserted_edges WHERE invalidated_commit_seq IS NULL
                EXCEPT SELECT r.evidence_id FROM capture_pin_refs r JOIN capture_pins p USING(capture_pin_id)
                       WHERE p.pin_kind IN ('curator_execution','curator_review')
                         AND r.released_at IS NULL AND p.released_at IS NULL AND p.purge_degraded_at IS NULL
                         AND (p.expires_at IS NULL OR p.expires_at>?1)";
    let mut left = store.prepare(left).unwrap();
    let left = left
        .query_map([now], |row| row.get::<_, String>(0))
        .unwrap();
    assert_eq!(left.map(Result::unwrap).collect::<Vec<_>>(), [""; 0]);
}

/// A correction of the memory `of` by one that cites nothing.
fn correction(of: &str) -> Value {
    supersede(of, &format!("{of}-2"), 2, &prose(&format!("{of}newer"), 12))
}

/// How many passes a file has to go, behind the one that ended its message. A pass asks for no further file behind one that
/// took two seconds, and gives a file up where the store's writer is not free for as long, as beside the daemon's own
/// loop. A file that no pass asks for, or that the collector keeps under a pin, a hold or a consumer that has yet to
/// pass, outlasts them all.
const FILE_PASSES: usize = 8;

/// Makes `pass` until each file of `texts` is gone, [`FILE_PASSES`] times at most.
fn assert_files_go(daemon: &KernelDaemon, texts: &[&str], pass: impl Fn()) {
    let stands = || texts.iter().find(|text| object(daemon, text).exists());
    for _ in 0..FILE_PASSES {
        if stands().is_some() {
            pass();
        }
    }
    assert_eq!(stands(), None, "a file");
}

/// The rows of `ended` are refused behind the one pass that was made, and their files go ([`assert_files_go`]).
fn assert_all_ended(daemon: &KernelDaemon, ended: &[&(ArtifactHandle, String)]) {
    for (capture, _) in ended {
        assert_refused(daemon, capture);
    }
    let texts: Vec<&str> = ended.iter().map(|(_, text)| text.as_str()).collect();
    assert_files_go(daemon, &texts, || maintain(daemon));
}

/// The session is deleted while the memory `note` cites its message, which is read behind the delete and a pass. Then
/// `end` ends the memory, and the next pass ends the message, whose file goes at that pass or at one of the next.
async fn ends_with_its_last_citation(end: Value) {
    let daemon = start_opencode().await;
    let (store, text) = (daemon.store(), prose("said", 12));
    let said = capture(&store, daemon.project(), "msg", &text, now_ms());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    cite(&store, "dec-note", &said.evidence_id);
    delete_session(&daemon).await;
    materialize(&store);
    maintain_and_recount(&daemon);
    assert_read(&daemon, &said, &text);

    write(&daemon, "end", vec![end]).await;
    maintain_and_recount(&daemon);
    assert_all_ended(&daemon, &[&(said, text)]);
}

/// It rejects a store in which an erase alone ends the message, one that leaves the file to the collector's 14 days, and
/// one that takes a corrected memory's citation for its successor's.
#[tokio::test]
async fn a_correction_behind_a_session_delete_ends_the_capture_that_the_memory_cited() {
    ends_with_its_last_citation(correction("note")).await;
}

/// The same of a retirement, as the memory tool's archive makes one. It rejects a rule that asks for a successor.
#[tokio::test]
async fn a_retirement_behind_a_session_delete_ends_the_capture_that_the_memory_cited() {
    ends_with_its_last_citation(retire_decision("note")).await;
}

/// Has the search index's holds that stand end in 30 days, as a daemon's start takes one on a store with the search
/// admission records, and not with the fixture's 16.7 minutes. Answers how many of them cover `capture`.
fn held_for_30_days(daemon: &KernelDaemon, capture: &ArtifactHandle) -> i64 {
    let store = Connection::open(daemon.data_home().join(KERNEL_STORE)).unwrap();
    let until = now_ms() + 30 * DAY_MS;
    let renew = "UPDATE capture_pins SET expires_at=?1 WHERE pin_kind='source_hold' AND released_at IS NULL";
    assert!(
        store.execute(renew, [until]).unwrap() > 0,
        "a family's hold"
    );
    let covering = "SELECT COUNT(*) FROM capture_pins p JOIN capture_pin_refs r USING(capture_pin_id)
                    WHERE p.expires_at=?1 AND p.released_at IS NULL AND r.released_at IS NULL AND r.evidence_id=?2";
    let of = rusqlite::params![until, capture.evidence_id];
    store.query_row(covering, of, |row| row.get(0)).unwrap()
}

/// The search index is built anew between the session's delete and the end of the memory. The new family and its seed
/// hold none of the message, and the pass ends it and has its file go. It rejects a rebuild that takes up a cited message
/// whose session is gone, and with it a hold of the new family on the message's file, and a rule that goes by what a
/// search index took up.
async fn ends_behind_a_rebuild(end: Value) {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at);
    });
    let (Scene { daemon, kept, .. }, ()) = scene.await;
    let (root, text) = (daemon.data_home(), prose(KEPT, 12));
    delete_session(&daemon).await;
    materialize(&daemon.store());
    rebuild(&daemon).await;
    assert_eq!(cells(root, databases(root), &text), []);
    assert_eq!(held_for_30_days(&daemon, &kept), 0);
    maintain_and_recount(&daemon);
    assert_read(&daemon, &kept, &text);

    write(&daemon, "end", vec![end]).await;
    maintain_and_recount(&daemon);
    let ended = (kept, text);
    assert_all_ended(&daemon, &[&ended]);
    assert_projected(root, &prose("citer", 12));
    assert_eq!(projection_files(root, &ended.1), Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_correction_behind_a_delete_and_a_rebuild_ends_the_capture_that_the_memory_cited() {
    ends_behind_a_rebuild(correction("citer")).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_retirement_behind_a_delete_and_a_rebuild_ends_the_capture_that_the_memory_cited() {
    ends_behind_a_rebuild(retire_decision("citer")).await;
}

/// The hold of a search index that took the message up, with 30 days to stand, keeps the file and not the message: the
/// pass ends the message, and one behind the next rebuild takes the file. It rejects a rule that any hold puts off, which
/// would leave the message readable until a rebuild, and a pass that takes a held file.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_search_indexs_hold_keeps_the_file_of_an_ended_capture_and_not_the_capture() {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at);
    });
    let (Scene { daemon, kept, .. }, ()) = scene.await;
    let text = prose(KEPT, 12);
    delete_session(&daemon).await;
    write(&daemon, "end", vec![retire_decision("citer")]).await;
    materialize(&daemon.store());
    assert_eq!(held_for_30_days(&daemon, &kept), 1);
    maintain_and_recount(&daemon);
    assert_refused(&daemon, &kept);
    assert!(published(&daemon, &text), "a hold keeps it");

    rebuild(&daemon).await;
    maintain_and_recount(&daemon);
    assert_all_ended(&daemon, &[&(kept, text)]);
}

/// The pin of a backup covers the message, and its memory ends: the pass ends the message, whose file stands until the
/// pin is released. It rejects a rule that a backup's pin puts off, which on a home with a backup each day would end
/// nothing, and a pass that takes a file which a backup still needs.
#[tokio::test]
async fn a_backups_pin_keeps_the_file_of_an_ended_capture_and_not_the_capture() {
    let daemon = start_opencode().await;
    let (store, text) = (daemon.store(), prose("backed", 12));
    let said = capture(&store, daemon.project(), "msg", &text, now_ms());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    cite(&store, "dec-note", &said.evidence_id);
    delete_session(&daemon).await;
    let copies = tempfile::tempdir().unwrap();
    let private = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(copies.path(), private).unwrap();
    let request = BackupRequest {
        destination_directory: copies.path().canonicalize().unwrap(),
        deadline: Instant::now() + Duration::from_secs(60),
        capture_pin_expires_at: None,
    };
    let backup = store.backup(request).expect("the backup");
    assert!(backup.evidence_refs.contains(&said.evidence_id));

    write(&daemon, "retire", vec![retire_decision("note")]).await;
    materialize(&store);
    maintain_and_recount(&daemon);
    assert_refused(&daemon, &said);
    assert!(published(&daemon, &text), "the pin keeps it");
    let pin = backup.capture_pin_id.expect("the backup's pin");
    store.release_capture_pin(&pin, now_ms()).unwrap();
    maintain_and_recount(&daemon);
    assert_all_ended(&daemon, &[&(said, text)]);
}

/// A hold of the pin kind `kind` on `evidence` until `expires_at`, as a memory review takes one. The run that owns it
/// belongs to another Memory Store, so that no pass takes it for an orphan of this one.
fn review_hold(
    daemon: &KernelDaemon,
    kind: &str,
    evidence: &[String],
    expires_at: i64,
) -> (String, MemoryReviewerHoldBinding) {
    let store = daemon.store();
    let binding = MemoryReviewerHoldBinding {
        project_digest: daemon.project_digest(),
        kernel_incarnation: kernel_incarnation(&store),
        memstore_incarnation: "another-store".to_owned(),
        subject: format!("job-{}", evidence[0]),
        generation: 1,
    };
    let held = store.acquire_execution_hold(&binding, evidence, expires_at);
    let id = held.expect("the hold").hold_id;
    let store = Connection::open(daemon.data_home().join(KERNEL_STORE)).unwrap();
    // A hold of another kind has a writer of its own, which asks for a staged proposal or a search index.
    let kinds = "UPDATE capture_pins SET pin_kind=?1 WHERE capture_pin_id=?2";
    assert_eq!(store.execute(kinds, [kind, &id]), Ok(1));
    (id, binding)
}

/// Each of these stays behind a pass at which its memory is corrected, retired or stale, and ends once the one thing that
/// kept it has ended: a session that stands, a second live memory, the live memory that is stale, each kind of a memory
/// review's hold, by its release or its end, and a correction that cites the message anew. Evidence of
/// another class, and a row of the class whose object is no evidence object, stay for good. The stale memory cites by its
/// own row and each other one by an event. It rejects a rule that goes by the end of a memory alone or that takes a stale
/// memory for an ended one, one that reads the citations of events alone, one that ends what a memory once cited in every
/// class, one that a hold does not put off or a released or expired hold does, and a pass that fails at a row it cannot
/// retire.
#[tokio::test]
async fn a_capture_stays_while_a_session_a_memory_or_a_review_has_it() {
    let daemon = start_opencode().await;
    let (store, at) = (daemon.store(), now_ms());
    let tags = ["stands", "shared", "stale", "running", "proposed", "anew"];
    let captures = tags.map(|tag| {
        let text = prose(&format!("{tag}said"), 12);
        let session = if tag == "stands" {
            "ses-stands"
        } else {
            SESSION
        };
        let said = capture_in(session, &store, daemon.project(), (tag, &text), at);
        (said, text)
    });
    let of = |tag: &str| &captures[tags.iter().position(|it| *it == tag).unwrap()];
    let (measured_text, filed_text) = (prose("measured", 12), prose("filed", 12));
    let measured = ArtifactIngestRequest {
        domain_id: "harness-capture".to_owned(),
        ..ingest_request("measured", measured_text.as_bytes(), Sensitivity::Normal)
    };
    let filed = ArtifactIngestRequest {
        domain_id: "harness-capture".to_owned(),
        object_kind: "document".to_owned(),
        retention_class: kernel::HARNESS_CAPTURE_RETENTION_CLASS.to_owned(),
        retain_until: Some(at + PAST_DEADLINES_MS),
        ..ingest_request("filed", filed_text.as_bytes(), Sensitivity::Normal)
    };
    let [measured, filed] = [measured, filed].map(|it| store.ingest_artifact(it).unwrap());

    let notes = ["second", "other"].into_iter().chain(tags);
    let notes = notes.map(|tag| {
        let mut note = insert(tag, tag);
        if tag == "stale" {
            note["spec"]["evidence_id"] = json!(of(tag).0.evidence_id);
        }
        note
    });
    write(&daemon, "notes", notes.collect()).await;
    for tag in tags.into_iter().filter(|tag| *tag != "stale") {
        cite(&store, &format!("dec-{tag}"), &of(tag).0.evidence_id);
    }
    cite(&store, "dec-second", &of("shared").0.evidence_id);
    for evidence in [&measured, &filed] {
        cite(&store, "dec-other", &evidence.evidence_id);
    }
    let evidence_of = |tag: &str| [of(tag).0.evidence_id.clone()];
    let hour = 60 * 60 * 1000;
    let running = evidence_of("running");
    review_hold(&daemon, "curator_execution", &running, at + hour);
    let (proposal, owner) = review_hold(
        &daemon,
        "curator_review",
        &evidence_of("proposed"),
        at + 3 * hour,
    );
    delete_session(&daemon).await;
    let mut anew = correction("anew");
    anew["spec"]["evidence_id"] = json!(of("anew").0.evidence_id);
    let mut ends = vec![anew, correction("stands")];
    ends.extend(["shared", "running", "proposed", "other"].map(retire_decision));
    ends.push(json!({"op": "disposition", "object_id": "stale", "event": "mark_stale"}));
    write(&daemon, "ends", ends).await;
    materialize(&store);

    let stay = |left: &[&str]| {
        let is_left = |tag: &&str| left.contains(tag);
        for tag in tags.iter().filter(|tag| is_left(tag)) {
            assert_read(&daemon, &of(tag).0, &of(tag).1);
        }
        let ended = tags.iter().filter(|tag| !is_left(tag));
        assert_all_ended(&daemon, &ended.map(|tag| of(tag)).collect::<Vec<_>>());
        assert_read(&daemon, &measured, &measured_text);
        assert_read(&daemon, &filed, &filed_text);
    };
    for _ in 0..2 {
        maintain_and_recount(&daemon);
        stay(&tags);
    }

    let last = ["second", "stale", "anew-2"].map(retire_decision);
    write(&daemon, "last", last.into()).await;
    store.release_review_hold(&proposal, &owner).unwrap();
    maintain_and_recount(&daemon);
    stay(&["stands", "running"]);
    maintain_at(&daemon, at + 2 * hour);
    recount(daemon.data_home(), at + 2 * hour);
    stay(&["stands"]);
    delete_session_of(&daemon, "ses-stands").await;
    stay(&[]);
}

/// The message `id` of the session that stands, typed at `at` milliseconds.
fn typed(id: &str, text: &str, at: i64) -> Value {
    json!({
        "info": {"id": id, "sessionID": "ses-stands", "role": "user", "time": {"created": at}},
        "parts": [{"type": "text", "text": text}],
    })
}

/// The message `id` of the session that stands, whose one tool call printed `text` and ended at `at` milliseconds.
fn printed(id: &str, text: &str, at: i64) -> Value {
    json!({
        "info": {"id": id, "sessionID": "ses-stands", "role": "assistant",
            "time": {"created": 100, "completed": 900}},
        "parts": [{"type": "tool", "callID": format!("call-{id}"), "tool": "bash", "state":
            {"status": "completed", "input": {}, "output": text, "time": {"start": 110, "end": at}}}],
    })
}

/// In a session that stands the earlier revision of an edited message, and the first output of a tool call that ran
/// again, are read behind a pass with every consumer at the tip where no memory ever cited them, and so is each present
/// text. Those that a memory once cited end once it is retired, and a present text that it cited ends once an edit or a
/// further run has replaced it. It rejects a rule that goes by a retired source descriptor, one that goes by the delete
/// of a session or looks at a message only when its memory ends, and one that ends each text of a session whose memory
/// ended.
#[tokio::test]
async fn an_earlier_text_in_a_standing_session_ends_only_where_a_memory_once_cited_it() {
    let daemon = start_opencode().await;
    let (store, at) = (daemon.store(), now_ms());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let publish = |id: &str, run: &str, ended_at: i64| {
        let text = prose(&format!("{id}{run}"), 12);
        let form = if id.starts_with("msg") {
            typed
        } else {
            printed
        };
        let message = form(id, &text, ended_at);
        let captured = capture_one(&store, daemon.project(), &message, &text, at);
        (captured, text)
    };
    let ids = ["msg-cited", "msg-plain", "run-cited", "run-plain"];
    let earlier = ids.map(|id| publish(id, "first", 200));
    for cited in [&earlier[0], &earlier[2]] {
        cite(&store, "dec-note", &cited.0.evidence_id);
    }
    let present = ids.map(|id| publish(id, "again", 300));
    let described = |(said, _): &(ArtifactHandle, String)| {
        let live = "SELECT COUNT(*) FROM observations
                    WHERE evidence_id=?1 AND invalidated_commit_seq IS NULL";
        let live = kernel(daemon.data_home())
            .query_row(live, [&said.evidence_id], |it| it.get::<_, i64>(0));
        live.unwrap()
    };
    assert_eq!(earlier.each_ref().map(described), [0; 4]);
    assert_eq!(present.each_ref().map(described), [1; 4]);
    materialize(&store);
    maintain_and_recount(&daemon);
    for (said, text) in earlier.iter().chain(&present) {
        assert_read(&daemon, said, text);
    }
    for cited in [&present[1], &present[3]] {
        cite(&store, "dec-note", &cited.0.evidence_id);
    }

    write(&daemon, "retire", vec![retire_decision("note")]).await;
    materialize(&store);
    maintain_and_recount(&daemon);
    for (said, text) in present.iter().chain([&earlier[1], &earlier[3]]) {
        assert_read(&daemon, said, text);
    }
    assert_all_ended(&daemon, &[&earlier[0], &earlier[2]]);

    let newest = [ids[1], ids[3]].map(|id| publish(id, "third", 400));
    materialize(&store);
    maintain_and_recount(&daemon);
    assert_all_ended(&daemon, &[&present[1], &present[3]]);
    for (said, text) in newest.iter().chain([&earlier[1], &earlier[3]]) {
        assert_read(&daemon, said, text);
    }
}

async fn delete_session_of(daemon: &KernelDaemon, session: &str) {
    let route = bind_as(daemon, 8, daemon.project(), "opencode", session, None).await;
    let request = json!({"method": "session.delete", "session_id": session});
    let deleted = daemon.call_on(route, request).await;
    assert_eq!(deleted["ok"], true, "{deleted}");
}

/// Two sessions of one workspace hold the same message, and a memory cites by its own row the one of the session that is
/// deleted first, either of the two. Its correction ends that message; the other session's is read with their one file,
/// which goes behind the second delete. It rejects a rule that follows the digest to the other session's row, one that
/// reads a corrected memory's events alone, and one that takes the file of a live row.
#[tokio::test]
async fn a_message_of_two_sessions_ends_in_each_by_itself() {
    for (first, second) in [(SESSION, "ses-second"), ("ses-second", SESSION)] {
        let daemon = start_opencode().await;
        let (store, text) = (daemon.store(), prose("same", 12));
        let [cited, other] = [first, second]
            .map(|of| capture_in(of, &store, daemon.project(), ("msg", &text), now_ms()));
        assert_ne!(cited.evidence_id, other.evidence_id);
        let mut note = insert("note", "note");
        note["spec"]["evidence_id"] = json!(cited.evidence_id);
        write(&daemon, "note", vec![note]).await;
        delete_session_of(&daemon, first).await;
        write(&daemon, "correct", vec![correction("note")]).await;
        materialize(&store);
        maintain_and_recount(&daemon);
        assert_refused(&daemon, &cited);
        assert_read(&daemon, &other, &text);

        delete_session_of(&daemon, second).await;
        materialize(&store);
        maintain_and_recount(&daemon);
        assert_all_ended(&daemon, &[&(other, text)]);
    }
}

/// What a pass over the home `root`, whose daemon has ended, did: the commits that it made, the evidence that it ended,
/// and whether it calls itself progress.
fn a_pass_did(root: &Path, memory: &MemoryStore, store: &KernelStore) -> (i64, i64, bool) {
    let (tip, stood) = (store.tip().unwrap(), live(root, "evidence"));
    let advanced = pass_at(memory, store, now_ms());
    let ended = stood - live(root, "evidence");
    (store.tip().unwrap() - tip, ended, advanced)
}

/// Behind the read of a pass and ahead of its own look, one owed message comes under a review's hold and a live memory
/// comes to cite another: a trigger of the store does both inside the pass's commit. Both messages stay, and with the two
/// alone owed nothing is committed; with a third one owed the commit ends that one. It rejects a commit that ends what the
/// read listed, and one that stands though it ends nothing.
#[tokio::test]
async fn a_message_that_is_held_or_cited_behind_the_passs_read_stays() {
    let daemon = start_opencode().await;
    let store = daemon.store();
    let notes = ["note", "third", "live"].map(|tag| insert(tag, tag));
    write(&daemon, "notes", notes.into()).await;
    let said = [("held", "note"), ("cited", "note"), ("owed", "third")].map(|(id, note)| {
        let text = prose(id, 12);
        let said = capture(&store, daemon.project(), id, &text, now_ms());
        cite(&store, &format!("dec-{note}"), &said.evidence_id);
        (said, text)
    });
    let [held, cited, owed] = said;
    let evidence = [held.0.evidence_id.clone()];
    let (hold, _) = review_hold(&daemon, "source_hold", &evidence, now_ms() + DAY_MS);
    delete_session(&daemon).await;
    materialize(&store);
    drop(store);
    let home = daemon.shutdown_keeping_data().await;
    let (store, memory) = (opened(home.path()), tempfile::tempdir().unwrap());
    let memory = MemoryStore::open_for_test(memory.path(), "passes");
    let pass = || a_pass_did(home.path(), &memory, &store);
    let retire = |note: &str| {
        let retired = store.commit(intent(note), |envelope| {
            envelope.retire_decision(note)?;
            Ok(String::new())
        });
        retired.expect("the memory's end");
    };
    let read = |(said, text): &(ArtifactHandle, String)| {
        assert_eq!(store.read_artifact(said).unwrap(), text.as_bytes());
    };
    let direct = Connection::open(home.path().join(KERNEL_STORE)).unwrap();
    let between = format!(
        "CREATE TRIGGER between_the_two AFTER INSERT ON commit_log
         WHEN NEW.operation_key LIKE 'source-citation-end:%' BEGIN
             UPDATE capture_pins SET pin_kind='curator_execution' WHERE capture_pin_id='{hold}';
             INSERT INTO decision_events VALUES ('dec-live',1,NEW.commit_seq,'support',x'7b7d','{}',0);
         END;",
        cited.0.evidence_id
    );

    pass();
    retire("note");
    direct.execute_batch(&between).unwrap();
    assert_eq!(pass(), (0, 0, false));
    retire("third");
    assert_eq!(pass(), (1, 1, true));
    direct
        .execute_batch("DROP TRIGGER between_the_two;")
        .unwrap();
    read(&held);
    read(&cited);
    let ended = store.read_artifact(&owed.0).map_err(|error| error.kind());
    assert_eq!(ended, Err(ArtifactErrorKind::ReferenceUnavailable));
    recount(home.path(), now_ms());
}

/// The store refuses the commit that would end a message, and the pass is unhealthy and leaves the message read. It takes
/// the file of another message all the same, whose session was deleted, and the next pass ends the first one. It rejects
/// a pass that such a failure stops ahead of the collector, and one that hides it.
#[tokio::test]
async fn a_pass_that_fails_to_end_a_message_takes_the_other_files() {
    let daemon = start_opencode().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let [cited, plain] = ["cited", "plain"].map(|id| {
        let text = prose(id, 12);
        let said = capture(&store, daemon.project(), id, &text, now_ms());
        (said, text)
    });
    cite(&store, "dec-note", &cited.0.evidence_id);
    delete_session(&daemon).await;
    let direct = refuse_citation_ends(&daemon);
    write(&daemon, "retire", vec![retire_decision("note")]).await;
    materialize(&store);
    let memory = daemon.memory_store().unwrap();
    let pass = || {
        let pass = sweep_and_sample(&memory, Some(&store), now_ms(), None, &|| false);
        assert!(!pass.unwrap().healthy);
    };
    pass();
    assert_files_go(&daemon, &[&plain.1], pass);
    assert_refused(&daemon, &plain.0);
    assert_read(&daemon, &cited.0, &cited.1);

    direct.execute_batch("DROP TRIGGER refuse;").unwrap();
    maintain_and_recount(&daemon);
    assert_all_ended(&daemon, &[&cited]);
}

/// The home of a daemon that has ended, with messages of a deleted session whose one memory is retired and that no pass
/// has looked at since. `direct` changes its store by the side, foreign keys off.
struct Stopped<const N: usize> {
    home: tempfile::TempDir,
    store: KernelStore,
    memory: (MemoryStore, tempfile::TempDir),
    direct: Connection,
    said: [(ArtifactHandle, String); N],
}

impl<const N: usize> Stopped<N> {
    /// Each message by its id, the first one with the earliest deadline, under a hold of the kind beside it, whose id is
    /// answered.
    async fn with(held: [(&str, &str); N]) -> (Self, [String; N]) {
        let daemon = start_opencode().await;
        let (store, at) = (daemon.store(), now_ms());
        write(&daemon, "note", vec![insert("note", "note")]).await;
        let mut order = 0;
        let said = held.map(|(id, _)| {
            order += 1;
            let text = prose(id, 12);
            let said = capture(&store, daemon.project(), id, &text, at - DAY_MS + order);
            cite(&store, "dec-note", &said.evidence_id);
            (said, text)
        });
        let mut captures = said.iter();
        let holds = held.map(|(_, kind)| {
            let evidence = [captures.next().unwrap().0.evidence_id.clone()];
            review_hold(&daemon, kind, &evidence, at + DAY_MS).0
        });
        delete_session(&daemon).await;
        let _ = refuse_citation_ends(&daemon);
        write(&daemon, "retire", vec![retire_decision("note")]).await;
        materialize(&store);
        drop(store);
        let home = daemon.shutdown_keeping_data().await;
        let direct = Connection::open(home.path().join(KERNEL_STORE)).unwrap();
        direct.execute_batch("DROP TRIGGER refuse;").unwrap();
        let (store, memory) = (opened(home.path()), tempfile::tempdir().unwrap());
        direct.pragma_update(None, "foreign_keys", false).unwrap();
        let stopped = Self {
            memory: (MemoryStore::open_for_test(memory.path(), "passes"), memory),
            home,
            store,
            direct,
            said,
        };
        (stopped, holds)
    }

    fn pass(&self) -> (i64, i64, bool) {
        a_pass_did(self.home.path(), &self.memory.0, &self.store)
    }

    /// Which of the messages are read; each other one is refused as bytes that were never stored are.
    fn read(&self) -> [bool; N] {
        let read = |(said, text): &(ArtifactHandle, String)| match self.store.read_artifact(said) {
            Ok(read) => read == text.as_bytes(),
            Err(error) => {
                assert_eq!(error.kind(), ArtifactErrorKind::ReferenceUnavailable);
                false
            }
        };
        self.said.each_ref().map(read)
    }
}

/// A hold with no deadline keeps its message until it is released. One whose reference to the message is released, and one
/// that a purge degraded, keep none, though each has a day to run. It rejects a rule that takes a missing deadline for a
/// past one, and one that looks at the hold's own release alone.
#[tokio::test]
async fn only_a_hold_that_stands_keeps_a_message() {
    let held = [
        ("undated", "curator_execution"),
        ("released", "curator_review"),
        ("degraded", "curator_execution"),
    ];
    let (stopped, [undated, released, degraded]) = Stopped::with(held).await;
    let change = |sql: &str, hold: &str| {
        assert_eq!(stopped.direct.execute(sql, [hold]), Ok(1), "{sql}");
    };
    change(
        "UPDATE capture_pins SET expires_at=NULL WHERE capture_pin_id=?1",
        &undated,
    );
    change(
        "UPDATE capture_pin_refs SET released_at=1 WHERE capture_pin_id=?1",
        &released,
    );
    let degrade = "UPDATE capture_pins SET purge_degraded_at=1,purge_barrier_id='barrier' WHERE capture_pin_id=?1";
    change(degrade, &degraded);
    let (commits, ended, _) = stopped.pass();
    assert_eq!(
        (commits, ended, stopped.read()),
        (1, 2, [true, false, false])
    );
    recount(stopped.home.path(), now_ms());

    change(
        "UPDATE capture_pins SET released_at=1 WHERE capture_pin_id=?1",
        &undated,
    );
    let (commits, ended, _) = stopped.pass();
    assert_eq!((commits, ended, stopped.read()), (1, 1, [false; 3]));
}

/// The key of the tip alone is spent by a receipt that ended nothing, and the oldest message has an id that the
/// retirement refuses. The refused one takes no place in a page of one. The pass ends the other one all the same and
/// calls it progress, though a hold keeps its file, and the next pass is idle. It rejects a pass that takes any receipt
/// under its tip for its own, one whose page a refused row rolls back or fills, and one that waits out the idle interval
/// behind a page.
#[tokio::test]
async fn a_pass_ends_a_message_beside_a_spent_key_and_a_refused_id() {
    let held = [("refused", "source_hold"), ("owed", "source_hold")];
    let (stopped, _) = Stopped::with(held).await;
    let refused = ["AKIA", "Q7RSTUVW", "XYZ23456"].concat();
    assert!(!kernel::is_clean_identity(&refused));
    let objects = stopped.said.each_ref().map(|(said, _)| {
        let object = "SELECT object_id FROM evidence_meta WHERE evidence_id=?1";
        let object = stopped
            .direct
            .query_row(object, [&said.evidence_id], |row| row.get(0));
        object.unwrap()
    });
    let [object, owed]: [String; 2] = objects;
    let rename = [&refused, &object];
    for sql in [
        "INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,
                                     source_revision,created_commit_seq,sensitivity_class)
         SELECT ?1,object_kind,domain_id,source_kind,source_id||' again',
                source_revision,created_commit_seq,sensitivity_class
         FROM object_registry WHERE object_id=?2",
        "UPDATE evidence_meta SET object_id=?1 WHERE object_id=?2",
    ] {
        assert_eq!(stopped.direct.execute(sql, rename), Ok(1));
    }
    let first = stopped
        .store
        .preview(Instant::now() + Duration::from_secs(5), |preview| {
            preview.captures_past_their_last_citation(now_ms(), NonZeroUsize::MIN)
        });
    assert_eq!(first.unwrap().1, [owed]);
    let next = stopped.store.tip().unwrap() + 1;
    let spent = CommitIntent {
        producer: "eidnara-daemon/source-capture".to_owned(),
        ..intent(&format!("source-citation-end:{next}"))
    };
    let spent = stopped.store.commit(spent, |_| Ok(String::new()));
    assert_eq!(spent.unwrap().commit_seq, next);

    assert_eq!(stopped.pass(), (1, 1, true));
    assert_eq!(stopped.read(), [true, false]);
    let (shard, rest) = stopped.said[1].0.digest.split_at(2);
    let file = stopped.home.path().join(OBJECTS).join(shard).join(rest);
    assert!(file.is_file(), "a hold keeps it");
    assert_eq!(stopped.pass(), (0, 0, false));
}

/// 65 messages of a deleted session lost their one memory, one more than a page, and 64 older ones that lost it too stand
/// under a review's hold. A pass ends one page in one commit, the oldest first, the next one the message that is left, and
/// each further one commits nothing, as none did ahead of the memory's end. The daemon has ended, so no loop of its own
/// makes a pass. It rejects a pass that commits with nothing owed, one that takes all at once or the newest first, and a
/// page that held messages fill.
#[tokio::test]
async fn a_pass_ends_one_page_and_with_nothing_owed_commits_nothing() {
    const PAGE: usize = kernel::MAX_EXPIRED_CAPTURES_PER_CALL;
    let daemon = start_opencode().await;
    let (store, at) = (daemon.store(), now_ms());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let said = |of: &str, count: usize, at: i64| -> Vec<String> {
        let said = (0..count).map(|message| {
            let text = prose(&format!("{of}{message}x"), 4);
            let id = format!("{of}-{message}");
            let said = capture(&store, daemon.project(), &id, &text, at);
            cite(&store, "dec-note", &said.evidence_id);
            said.evidence_id
        });
        said.collect()
    };
    let held = said("held", PAGE, at - DAY_MS);
    review_hold(&daemon, "curator_execution", &held, at + DAY_MS);
    said("owed", PAGE, at);
    let [newest] = &said("newest", 1, at + 1)[..] else {
        panic!("one message");
    };
    delete_session(&daemon).await;
    materialize_within(&store, CLAIM_SLICE_BOUNDS.commits);
    drop(store);
    let home = daemon.shutdown_keeping_data().await;
    let (store, memory) = (opened(home.path()), tempfile::tempdir().unwrap());
    let memory = MemoryStore::open_for_test(memory.path(), "passes");
    let pass = || a_pass_did(home.path(), &memory, &store);
    pass();
    assert_eq!(pass(), (0, 0, false));
    let retired = store.commit(intent("retire"), |envelope| {
        envelope.retire_decision("note")?;
        Ok(String::new())
    });
    retired.expect("the memory's end");
    let is_newest_live = || {
        let live = "SELECT invalidated_commit_seq IS NULL FROM evidence_meta WHERE evidence_id=?1";
        kernel(home.path()).query_row(live, [newest], |row| row.get(0))
    };
    assert_eq!(pass(), (1, PAGE as i64, true));
    assert_eq!(is_newest_live(), Ok(true));
    assert_eq!(pass(), (1, 1, true));
    // The files that a slow disk left are progress of later passes, which commit nothing all the same.
    let idle = (0..=PAGE)
        .map(|_| pass())
        .inspect(|did| assert_eq!((did.0, did.1), (0, 0)))
        .find(|did| !did.2);
    assert_eq!(idle, Some((0, 0, false)));
    assert_eq!(pass(), (0, 0, false));
    recount(home.path(), now_ms());
}
