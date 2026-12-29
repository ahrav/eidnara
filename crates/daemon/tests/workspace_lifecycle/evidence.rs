//! What an end leaves of evidence (issue #2025): a deletion followed by a rebuild, and equal bytes under two grants.
//!
//! An end is an erase of one record, an expiry, or the delete of a session. The daemon runs in the test's process, so
//! that a sweep and the collector take their clock from the test. A capture is published as the daemon's own source
//! capture publishes one. Every planted text is of made-up words.

use std::path::Path;
use std::time::{Duration, Instant};

use daemon::claim_sources::ClaimMaterializer;
use daemon::harness_sources::{
    HARNESS_CAPTURE_RETENTION_MS, Harness, SessionIdentity, SourcePublisher, opencode_units,
};
use daemon::kernel_route_fixtures::{ensure_domain, ensure_route_scope, intent, sha256_hex};
use kernel::source_identity::OccurrenceClass;
use kernel::{
    ArtifactErrorKind, ArtifactHandle, KernelStore, LiveDescriptor, ProviderEgress, Sensitivity,
};
use rusqlite::{Connection, OpenFlags};
use serde_json::json;

use super::claims::{NOW, OBJECTS, cite, evidence_of, materialize, object, published};
use super::projection::{FAMILIES, REPLACEMENT, SEEDS, rebuild, start_as};
use super::route::write;
use super::scene::*;
use super::support::data_files::{holding, rows_holding};
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, envelope,
};
use super::support::memory_reviewer_forms::live_descriptors;
use super::support::memory_reviewer_publish::now_ms;

const DAY_MS: i64 = 24 * 60 * 60 * 1000;
/// From the time a capture is observed: past its deadline and that of a capture observed a day later. The 14 days that the
/// collector gives an object count from the commit of the end, by the host's clock, and are over by then.
const PAST_DEADLINES_MS: i64 = HARNESS_CAPTURE_RETENTION_MS + 2 * DAY_MS;

/// Publishes `text` as the user message `id` of the session [`SESSION`] in the workspace `project`, observed at `at`.
fn capture(store: &KernelStore, project: &Path, id: &str, text: &str, at: i64) -> ArtifactHandle {
    let domain = "harness-capture";
    let mut route = None;
    let seeded = store.commit(intent(&format!("{id}:{}", project.display())), |envelope| {
        ensure_domain(envelope, domain)?;
        route = Some(ensure_route_scope(envelope, project)?);
        Ok(String::new())
    });
    seeded.expect("the domain and the scope");
    let (project_id, scope) = route.expect("the route's project");
    let session = SessionIdentity {
        project_id,
        harness: Harness::OpenCode,
        session_id: SESSION.to_owned(),
    };
    let message = json!({
        "info": {"id": id, "sessionID": SESSION, "role": "user", "time": {"created": 100}},
        "parts": [{"type": "text", "text": text}],
    });
    let units = opencode_units(&session, &message).expect("the message's units");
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
/// ahead of it lists every source of the Kernel's census, the ended ones too, by digest. The erase milestone's work on
/// the digests that an erase leaves turns it to none: in the census (`consumer_obligations.rs` of the Kernel) and in
/// `record_receipt` (`retirement.rs` of `retrieval`), whose rows `verify_receipt` compares with the census.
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

/// Erases the record `object_id` and runs the claim consumer past the erase, until the erase answers `done`.
async fn erased_record(daemon: &KernelDaemon, object_id: &str) {
    write(daemon, "erase", vec![erase(object_id)]).await;
    materialize(&daemon.store());
    let answer = write(daemon, "erase", vec![erase(object_id)]).await;
    assert_eq!(answer["erase"], done());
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
/// rebuild that releases the hold asks for no object. So the collector's own run takes it, past the capture's deadline.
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
    assert_eq!(collected.unwrap().artifact_gc.reclaimed_objects, 1);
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

async fn delete_session(daemon: &KernelDaemon) {
    let request = json!({"method": "session.delete", "session_id": SESSION});
    let deleted = daemon.call(request).await;
    assert_eq!(deleted["ok"], true, "{deleted}");
}

/// The columns that hold `needle` in the retired row of `table` whose column `id` is `of`.
fn columns_holding(
    store: &Connection,
    table: &str,
    id: &str,
    of: &str,
    needle: &str,
) -> Vec<String> {
    let columns = "SELECT name FROM pragma_table_info(?1)";
    let mut columns = store.prepare(columns).unwrap();
    let columns = columns.query_map([table], |row| row.get(0)).unwrap();
    let mut columns: Vec<String> = columns.map(Result::unwrap).collect();
    columns.retain(|column| {
        let holds = format!(
            "SELECT COUNT(*) FROM {table} WHERE {id}=?2 AND invalidated_commit_seq IS NOT NULL
             AND instr(CAST({column} AS TEXT), ?1) > 0"
        );
        let rows: i64 = store
            .query_row(&holds, [needle, of], |row| row.get(0))
            .unwrap();
        rows == 1
    });
    columns
}

/// Where the digest of an erased text stands in the Kernel's store behind the erase, in two retired rows: the
/// evidence, and its descriptor, whose detail holds it as `payload_id` and as `artifact_digest`. The evidence's row holds
/// it once more in `artifact_reference`, split by a `/` behind its first two characters, which a search for the whole
/// digest does not see.
const DIGEST_LEFT: [&str; 2] = [
    "evidence_meta.artifact_digest",
    "observations.observation_payload",
];

/// Behind the erase's `done`, the hex SHA-256 of the erased text stands in the data home, and in a copy, at the places
/// of [`DIGEST_LEFT`] and at no other. This home has no search projection, where it would stand in
/// [`DIGEST_IN_FAMILY`] too. It rejects an end that leaves the digest in another row or file, or in a copy
/// alone. The erase milestone's work on the digests that an erase leaves turns the list to empty, and has to overwrite
/// both rows for it, the split form too.
#[tokio::test]
async fn an_erase_leaves_one_digest_of_the_erased_text() {
    let daemon = super::claims::start().await;
    let text = prose("erased", 12);
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &text, "")});
    write(&daemon, "note", vec![note]).await;
    materialize(&daemon.store());
    let evidence = evidence_of(daemon.data_home(), &text);
    let descriptor = "SELECT object_id FROM observations WHERE evidence_id=?1
                      GROUP BY evidence_id HAVING COUNT(*)=1";
    let descriptor =
        kernel(daemon.data_home()).query_row(descriptor, [&evidence], |row| row.get(0));
    let descriptor: String = descriptor.expect("the evidence's one descriptor");
    erased_record(&daemon, "note").await;

    let digest = sha256_hex(text.as_bytes());
    let left = |root: &Path| -> Vec<String> {
        let store = kernel(root);
        // A place is a column of one of the two retired rows, or else the table with the count of its rows.
        let named = |(table, rows): (String, i64)| -> Vec<String> {
            let columns = match table.as_str() {
                "evidence_meta" if rows == 1 => {
                    columns_holding(&store, &table, "evidence_id", &evidence, &digest)
                }
                "observations" if rows == 1 => {
                    columns_holding(&store, &table, "object_id", &descriptor, &digest)
                }
                _ => Vec::new(),
            };
            if columns.is_empty() {
                return vec![format!("{table}: {rows} rows")];
            }
            let named = columns.iter().map(|column| format!("{table}.{column}"));
            named.collect()
        };
        let mut files = holding(root, &[&digest]).remove(0);
        let cells: Vec<String> = (rows_holding(&store, &digest).into_iter())
            .flat_map(named)
            .collect();
        // The Kernel's file holds what its cells hold. A search of files that finds no digest there, where a cell
        // holds one, sees none, and the list names it.
        let found = files.len();
        files.retain(|file| file != KERNEL_STORE);
        if files.len() == found && !cells.is_empty() {
            files.push(format!("no digest found in {KERNEL_STORE}"));
        }
        cells.into_iter().chain(files).collect()
    };
    let home = left(daemon.data_home());
    let stopped = daemon.shutdown_keeping_data().await;
    let copy = copied(stopped.path());
    let _store = opened(copy.path());
    assert_eq!([home, left(copy.path())], [DIGEST_LEFT, DIGEST_LEFT]);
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
        let options = StartOptions {
            harness: "opencode".to_owned(),
            ..StartOptions::default()
        };
        let daemon = KernelDaemon::start_with(options).await;
        let store = daemon.store();
        ClaimMaterializer::register(&store, NOW).unwrap();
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

/// Waits until the daemon's own slices have the projection current and at the Kernel's tip, as `search.lifecycle.status`
/// tells it.
async fn caught_up(daemon: &KernelDaemon) {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let request = envelope("search.lifecycle.status", daemon.project(), json!({}));
        let status = daemon.call(request).await;
        let is_level =
            status["record"]["state"] == "current" && status["progress"]["lag_commits"] == 0;
        if is_level {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the projection is not level: {status}"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// The capture that a live memory cited is refused by its evidence id once its session was deleted and the memory was
/// erased, in either order: no row cites it then and no descriptor of a session names it. Outside seat h227's lab met
/// the first order on a release build (the wire's `session.delete`, then `eidnara-host workspace erase-record` to its
/// `done`): the capture read its 74 bytes behind both, and OpenCode had no session left whose delete would end it.
/// It rejects an erase that leaves, behind a deleted session, the source message of the erased memory readable until
/// its retention deadline.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_erase_behind_a_session_delete_ends_the_capture_that_the_memory_cited() {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at);
    });
    let (scene, ()) = scene.await;
    let store = scene.daemon.store();
    delete_session(&scene.daemon).await;
    let cited = store.read_artifact(&scene.kept).expect("the cited capture");
    assert_eq!(cited, prose(KEPT, 12).as_bytes());

    write(&scene.daemon, "erase", vec![erase("citer")]).await;
    materialize(&store);
    rebuild(&scene.daemon).await;
    erased_record(&scene.daemon, "citer").await;

    let read = store
        .read_artifact(&scene.kept)
        .map_err(|error| error.kind());
    assert_eq!(read, Err(ArtifactErrorKind::ReferenceUnavailable));
}

/// The control of the test above, in the order that the README gives: the memory is erased first and the session is
/// deleted behind it. The delete then finds the capture uncited and ends it.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_session_delete_behind_an_erase_ends_the_capture_that_the_memory_cited() {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at);
    });
    let (scene, ()) = scene.await;
    let store = scene.daemon.store();
    write(&scene.daemon, "erase", vec![erase("citer")]).await;
    materialize(&store);
    rebuild(&scene.daemon).await;
    erased_record(&scene.daemon, "citer").await;
    let cited = store
        .read_artifact(&scene.kept)
        .expect("the capture of a live session");
    assert_eq!(cited, prose(KEPT, 12).as_bytes());

    delete_session(&scene.daemon).await;
    let read = store
        .read_artifact(&scene.kept)
        .map_err(|error| error.kind());
    assert_eq!(read, Err(ArtifactErrorKind::ReferenceUnavailable));
}

/// Behind the delete of a session, once the daemon's own slices have applied the delete to the selected family, no
/// cell of that family holds the session's uncited text. No rebuild is asked for: a person who deletes a session runs
/// none, and the delete's answer names none. Outside seat h227's lab met it on a release build with the production
/// search route: two minutes behind the delete's `ok`, with the projection current and its lag 0, the family's table
/// `payloads` still held the capture's whole text in a live row, where its rows of `lexical` had gone. The slice that
/// takes such a row (`MessageCleanup::run_slice`, `crates/daemon/src/message_cleanup.rs`) has no caller outside the
/// tests. It rejects a projection that keeps the text of an ended capture in its selected family until a rebuild.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_family_that_applied_a_session_delete_holds_nothing_of_its_text() {
    let ended = prose("deleted", 12);
    let scene = Scene::with(&ended, async |daemon, at| {
        capture(&daemon.store(), daemon.project(), "msg-ended", &ended, at);
    });
    let (scene, ()) = scene.await;
    let root = scene.daemon.data_home();
    delete_session(&scene.daemon).await;
    materialize(&scene.daemon.store());
    caught_up(&scene.daemon).await;

    let held = || {
        let mut families = databases(root);
        families.retain(|database| database.starts_with(FAMILIES));
        cells(root, families, &ended)
    };
    // The slice that finds the family level comes within the owner's idle interval; 30 s cover several.
    let deadline = Instant::now() + Duration::from_secs(30);
    while !held().is_empty() && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert_eq!(held(), []);
}
