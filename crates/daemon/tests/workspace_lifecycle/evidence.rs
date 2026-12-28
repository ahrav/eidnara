//! What an end leaves of evidence (issue #2025): a deletion followed by a rebuild, and equal bytes under two grants.
//!
//! An end is an erase of one record, an expiry, or the delete of a session. The daemon runs in the test's process, so
//! that a sweep and the collector take their clock from the test. A capture is published as the daemon's own source
//! capture publishes one. Every planted text is of made-up words.

use std::path::Path;

use daemon::claim_sources::ClaimMaterializer;
use daemon::harness_sources::{
    HARNESS_CAPTURE_RETENTION_MS, Harness, SessionIdentity, SourcePublisher, opencode_units,
};
use daemon::kernel_route_fixtures::{ensure_domain, ensure_route_scope, intent, sha256_hex};
use kernel::{ArtifactErrorKind, ArtifactHandle, KernelStore, ProviderEgress, Sensitivity};
use rusqlite::{Connection, OpenFlags};
use serde_json::json;

use super::claims::{NOW, cite, evidence_of, materialize, published};
use super::projection::{FAMILIES, SEEDS, rebuild, start_as};
use super::route::write;
use super::scene::*;
use super::support::data_files::{holding, rows_holding};
use super::support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, commit_request};
use super::support::memory_reviewer_publish::now_ms;

const DAY_MS: i64 = 24 * 60 * 60 * 1000;
/// Added to a capture's deadline: past the 14 days that the collector keeps an object behind the end of its last evidence,
/// and past the deadline of a capture observed a day later.
const PAST_GRACE_MS: i64 = 15 * DAY_MS;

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

/// Below `root`: the files that hold `needle`, and the tables of the Kernel's store and of each search family and seed
/// that hold it in a cell.
fn places(root: &Path, needle: &str) -> Vec<String> {
    let mut places = holding(root, &[needle]).remove(0);
    let mut stores = Vec::new();
    for (directory, database) in [(FAMILIES, "search/search.sqlite"), (SEEDS, "search.sqlite")] {
        let entries = std::fs::read_dir(root.join(directory)).expect("a directory of databases");
        let names = entries.map(|entry| entry.expect("an entry").file_name());
        stores.extend(names.map(|name| format!("{directory}{}/{database}", name.display())));
    }
    // A family that a later one replaced leaves its directory and no database.
    stores.retain(|store| root.join(store).exists());
    stores.push(KERNEL_STORE.to_owned());
    for store in &stores {
        let path = root.join(store);
        let read_only = OpenFlags::SQLITE_OPEN_READ_ONLY;
        // A seed is sealed with the list of its files, and a plain open would write a log's index beside it.
        let open = if store.starts_with(SEEDS) {
            let flags = read_only | OpenFlags::SQLITE_OPEN_URI;
            Connection::open_with_flags(storage::immutable_uri(&path), flags)
        } else {
            Connection::open_with_flags(&path, read_only)
        };
        let tables = rows_holding(&open.expect("a store"), needle).into_iter();
        places.extend(tables.map(|(table, _)| format!("{store}#{table}")));
    }
    places
}

/// The places of the search family and of the seed it was built from, among those of `needle` below `root`.
fn family(root: &Path, needle: &str) -> Vec<String> {
    let mut places = places(root, needle);
    places.retain(|place| place.starts_with(FAMILIES) || place.starts_with(SEEDS));
    places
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
                let stands = family(daemon.data_home(), needle);
                for place in [FAMILIES, SEEDS] {
                    let cell = |at: &String| at.starts_with(place) && at.contains('#');
                    assert!(stands.iter().any(cell), "{needle} in {stands:?}");
                }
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

/// The family below `root` holds the citing memory, and `ended` stands in no file and no cell of it or of its seed. What
/// stands today: the digest of `ended` stands in the table [`DIGEST_IN_FAMILY`] alone.
fn assert_family_without(root: &Path, ended: &str) {
    assert!(!family(root, &prose("citer", 12)).is_empty());
    assert_eq!(family(root, ended), Vec::<String>::new());
    let digest = family(root, &sha256_hex(ended.as_bytes()));
    let tables = digest.iter().filter_map(|place| place.split_once('#'));
    let tables: Vec<_> = tables.map(|(_, table)| table).collect();
    assert_eq!(tables, [DIGEST_IN_FAMILY]);
    // The files are those of the table's pages: the family's database and its log.
    let of_family = |place: &String| place.contains("/search/search.sqlite");
    assert!(digest.iter().all(of_family), "{digest:?}");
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

    let home = scene.daemon.shutdown_keeping_data().await;
    let copy = copied(home.path());
    assert_family_without(copy.path(), &ended);
    assert_gone(copy.path(), &pieces);
    opened_with_kept(copy.path(), &scene.kept);
}

/// Behind an expiry, a rebuild and the collector's run, no family holds the expired capture's text, a later copy holds no
/// byte of it, and the capture that expired beside it with a citation is read there. It rejects a rebuild that reads an
/// ended row, and an expiry that leaves its object for a copy to take along.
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
    let deadline = scene.observed_at + HARNESS_CAPTURE_RETENTION_MS;
    let swept = scene.daemon.store().expire_harness_captures(deadline);
    let swept = swept.unwrap();
    assert_eq!((swept.retired, swept.retained), (1, 1));
    materialize(&scene.daemon.store());
    rebuild(&scene.daemon).await;

    let home = scene.daemon.shutdown_keeping_data().await;
    let collected = opened(home.path()).run_staging_maintenance(deadline + PAST_GRACE_MS);
    assert_eq!(collected.unwrap().artifact_gc.reclaimed_objects, 1);
    let copy = copied(home.path());
    assert_family_without(copy.path(), &ended);
    assert_eq!(places(copy.path(), &ended), Vec::<String>::new());
    opened_with_kept(copy.path(), &scene.kept);
}

/// Behind the delete of a session and a rebuild, no family holds the session's captured text, and the capture that a live
/// memory cites is read in a later copy. It rejects a rebuild that reads an ended row.
///
/// What stands today: the delete ends the captures' descriptors and not their evidence, so the copy still reads the
/// text. The ticket "A deleted session's captured evidence ends with the session" (#2026) turns the last assertion:
/// then the text is in no file of the copy.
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

    let home = scene.daemon.shutdown_keeping_data().await;
    let copy = copied(home.path());
    assert_family_without(copy.path(), &ended);
    let read = opened_with_kept(copy.path(), &scene.kept).read_artifact(&evidence);
    assert_eq!(read.expect("today's answer"), ended.as_bytes());
}

async fn delete_session(daemon: &KernelDaemon) {
    let request = json!({"method": "session.delete", "session_id": SESSION});
    let deleted = daemon.call(request).await;
    assert_eq!(deleted["ok"], true, "{deleted}");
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
/// of [`DIGEST_LEFT`] and at no other. It rejects an end that leaves the digest in another row or file, or in a copy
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
    let descriptor = "SELECT object_id FROM observations WHERE evidence_id=?1";
    let descriptor =
        kernel(daemon.data_home()).query_row(descriptor, [&evidence], |row| row.get(0));
    let descriptor: String = descriptor.expect("the evidence's one descriptor");
    erased_record(&daemon, "note").await;

    let digest = sha256_hex(text.as_bytes());
    let left = |root: &Path| -> Vec<String> {
        let store = kernel(root);
        // A table's one row that holds the digest is named by its column where it is the retired row of the id.
        let named = |(table, rows): (String, i64)| {
            let (column, id, of) = match table.as_str() {
                "evidence_meta" => ("artifact_digest", "evidence_id", &evidence),
                "observations" => ("observation_payload", "object_id", &descriptor),
                _ => return format!("{table}: {rows} rows"),
            };
            let holds = format!(
                "SELECT instr(CAST({column} AS TEXT), ?1) > 0 FROM {table}
                 WHERE {id}=?2 AND invalidated_commit_seq IS NOT NULL"
            );
            match store.query_row(&holds, [&digest, of], |row| row.get(0)) {
                Ok(true) if rows == 1 => format!("{table}.{column}"),
                other => format!("{table}: {rows} rows, {other:?} in {of}"),
            }
        };
        let mut files = holding(root, &[&digest]).remove(0);
        files.retain(|file| file != KERNEL_STORE);
        let cells = rows_holding(&store, &digest).into_iter().map(named);
        cells.chain(files).collect()
    };
    let home = left(daemon.data_home());
    let stopped = daemon.shutdown_keeping_data().await;
    let copy = copied(stopped.path());
    let _store = opened(copy.path());
    assert_eq!([home, left(copy.path())], [DIGEST_LEFT, DIGEST_LEFT]);
}

/// Two workspaces hold evidence of the bytes `text`: `ours`, which ends, and `theirs`, a capture that a live memory of
/// the other workspace cites.
struct Twins {
    daemon: KernelDaemon,
    text: String,
    ours: ArtifactHandle,
    theirs: ArtifactHandle,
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
        assert_eq!(ours.digest, theirs.digest);
        assert_ne!(ours.evidence_id, theirs.evidence_id);
        let route = daemon.bind_root_as(9, elsewhere.path(), "opencode").await;
        let citer = vec![insert("theirs", "theirs")];
        let citer = commit_request(elsewhere.path(), "theirs", "theirs", citer);
        let answer = daemon.call_on(route, citer).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        cite(&store, "dec-theirs", &theirs.evidence_id);
        materialize(&store);
        let twins = Self {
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

    fn live_descriptors(&self, handle: &ArtifactHandle) -> i64 {
        let live = "SELECT COUNT(*) FROM observations
                    WHERE evidence_id=?1 AND invalidated_commit_seq IS NULL";
        let store = kernel(self.daemon.data_home());
        (store.query_row(live, [&handle.evidence_id], |row| row.get(0))).unwrap()
    }

    /// The other workspace's artifact stands, its capture is read, its descriptor is live, and its live memory cites the
    /// live evidence.
    fn assert_theirs_whole(&self) {
        assert!(published(&self.daemon, &self.text));
        assert_eq!(self.read(&self.theirs), Ok(self.text.clone().into_bytes()));
        assert_eq!(self.live_descriptors(&self.theirs), 1);
        let cited = "SELECT COUNT(*) FROM decision_events c
                     JOIN decisions d ON d.decision_id=c.decision_id AND d.object_id='theirs'
                     JOIN evidence_meta e ON e.evidence_id=c.evidence_id
                     WHERE e.evidence_id=?1 AND e.invalidated_commit_seq IS NULL
                       AND d.invalidated_commit_seq IS NULL";
        let theirs = [&self.theirs.evidence_id];
        let cited = kernel(self.daemon.data_home()).query_row(cited, theirs, |row| row.get(0));
        assert_eq!(cited, Ok(1));
    }

    /// The ended grant reads nothing more, although the bytes of its digest stand: it answers as one whose bytes were
    /// never stored does.
    fn assert_ours_tells_nothing(&self) {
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
    assert!(!published(&twins.daemon, &alone));
    twins.assert_theirs_whole();
    twins.assert_ours_tells_nothing();
}

/// One workspace's capture expires a day ahead of the other's of equal bytes, and the collector runs past its grace.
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
    let collected = store
        .run_staging_maintenance(deadline + PAST_GRACE_MS)
        .unwrap();
    assert_eq!(collected.artifact_gc.reclaimed_objects, 1);
    assert!(!published(&twins.daemon, &alone));
    twins.assert_theirs_whole();
    twins.assert_ours_tells_nothing();
}

/// One workspace deletes its session, and the other's session of the same id and with a capture of equal bytes keeps
/// its descriptor and its evidence, also behind a run of the collector past every deadline. It rejects a delete that ends
/// what shares the session's id or its digest. What the deleted session's own evidence answers is the case of the delete
/// above.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_session_delete_in_one_workspace_leaves_the_others_capture_of_equal_bytes() {
    let twins = Twins::with(async |daemon, text, at| {
        capture(&daemon.store(), daemon.project(), "msg", text, at)
    });
    let twins = twins.await;
    delete_session(&twins.daemon).await;
    assert_eq!(twins.live_descriptors(&twins.ours), 0);
    let store = twins.daemon.store();
    materialize(&store);
    let past_deadlines = twins.observed_at + HARNESS_CAPTURE_RETENTION_MS + PAST_GRACE_MS;
    store.run_staging_maintenance(past_deadlines).unwrap();
    twins.assert_theirs_whole();
}
