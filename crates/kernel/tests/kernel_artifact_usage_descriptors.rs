//! These tests lower the process's soft descriptor limit, so they run in a
//! dedicated binary to isolate the process-wide limit.

#![cfg(all(feature = "test-support", target_os = "linux"))]

#[path = "support/eligibility_fixture.rs"]
mod eligibility_fixture;

use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use kernel::{
    ArtifactDeletionFault, ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest,
    ArtifactErrorKind, ArtifactStorageStep, KernelError, KernelStore, Sensitivity,
};
use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
use sha2::{Digest, Sha256};

const SHARDS: u64 = 128;
const OBJECTS_PER_SHARD: u64 = 150;
const HEADROOM: u64 = 8;
const WALK_WORKERS: u64 = 16;
/// Descriptors the database open takes, measured at 10, plus two.
const OPEN_HEADROOM: u64 = 12;

/// The soft limit is process-wide, so the tests in this binary take turns.
static SERIAL: Mutex<()> = Mutex::new(());

fn open_descriptors() -> u64 {
    u64::try_from(fs::read_dir("/proc/self/fd").unwrap().count()).unwrap()
}

/// The soft descriptor limit as it stood before the test lowered it,
/// restored on drop so a panic leaves the process as it found it.
struct SoftLimit(Rlimit);

impl SoftLimit {
    fn lower_to(headroom: u64) -> Self {
        Self::set(open_descriptors() + headroom)
    }

    /// Leaves the process none or one new descriptor, as `free` says: the limit is the lowest number the process
    /// does not hold, plus `free`. With none left, each open and create is refused with `EMFILE`.
    fn leave(free: u64) -> Self {
        let held = |number: &u64| Path::new(&format!("/proc/self/fd/{number}")).exists();
        let floor = (0..).find(|number| !held(number)).unwrap();
        Self::set(floor + free)
    }

    fn set(current: u64) -> Self {
        let before = getrlimit(Resource::Nofile);
        let lowered = Rlimit {
            current: Some(current),
            maximum: before.maximum,
        };
        setrlimit(Resource::Nofile, lowered).unwrap();
        Self(before)
    }
}

/// Fills `SHARDS` shard directories with `OBJECTS_PER_SHARD` three-byte
/// objects each and returns the bytes written.
fn populate_shards(root: &std::path::Path) -> u64 {
    let objects = root.join("artifacts/objects");
    let mut bytes = 0_u64;
    for shard in 0..SHARDS {
        let shard_dir = objects.join(format!("{shard:02x}"));
        fs::create_dir(&shard_dir).unwrap();
        for object in 0..OBJECTS_PER_SHARD {
            fs::write(shard_dir.join(format!("{shard:02x}{object:060x}")), b"xyz").unwrap();
            bytes += 3;
        }
    }
    bytes
}

impl Drop for SoftLimit {
    fn drop(&mut self) {
        setrlimit(Resource::Nofile, self.0).unwrap();
    }
}

/// A limit that a hook inside the store lowers and the test restores, by taking it.
type LateLimit = Arc<Mutex<Option<SoftLimit>>>;

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Has each pooled reader open its files, which it does at its first read, so that a later shortage's last descriptor
/// goes to the call that the test means.
fn warm_readers(store: &KernelStore) {
    for _ in 0..4 {
        store.tip().unwrap();
    }
}

/// `count` payloads that lie in shards of their own, none of which holds an object of `root` yet, in shard order.
fn payloads_in_new_shards(root: &Path, count: usize) -> Vec<Vec<u8>> {
    let mut found = std::collections::BTreeMap::new();
    for number in 0_u32.. {
        let payload = format!("payload {number}").into_bytes();
        let shard = shard_of(&payload);
        if !root.join("artifacts/objects").join(&shard).exists() {
            found.entry(shard).or_insert(payload);
        }
        if found.len() == count {
            break;
        }
    }
    found.into_values().collect()
}

fn digest_of(payload: &[u8]) -> String {
    format!("{:x}", Sha256::digest(payload))
}

fn shard_of(payload: &[u8]) -> String {
    digest_of(payload)[..2].to_string()
}

fn normal(key: &str, payload: &[u8]) -> kernel::ArtifactIngestRequest {
    eligibility_fixture::artifact(key, payload, Sensitivity::Normal)
}

fn names_in(directory: &Path) -> Vec<String> {
    let entries = fs::read_dir(directory).unwrap();
    entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect()
}

/// Holds the store to what it was before a refusal that has passed: its latch open, no temporary file or directory
/// left, and `key` with `payload` stored and read back.
fn assert_takes_the_next(store: &KernelStore, root: &Path, key: &str, payload: &[u8]) {
    assert!(
        !store.artifact_ingestion_fail_closed(),
        "{key}: a passed shortage latched the store ({:?})",
        store.artifact_latch_cause()
    );
    assert_eq!(names_in(&root.join("artifacts/tmp")), [""; 0], "{key}");
    let shards = names_in(&root.join("artifacts/objects"));
    assert!(
        shards.iter().all(|name| name.len() == 2),
        "{key}: {shards:?}"
    );
    let handle = store
        .ingest_artifact(normal(key, payload))
        .unwrap_or_else(|error| panic!("{key}: the next ingest was refused: {error}"));
    assert_eq!(store.read_artifact(&handle).unwrap(), payload, "{key}");
}

#[test]
fn an_admission_walk_short_of_descriptors_counts_the_tree_one_shard_at_a_time() {
    let _serial = serial();
    let fixture = eligibility_fixture::fixture();
    let root = fixture._root.path().to_path_buf();
    let mut expected = fixture.store.artifact_budget_facts().unwrap().usage_bytes;
    drop(fixture.store);

    expected += populate_shards(&root);

    let store = KernelStore::open(&root).unwrap();
    assert_eq!(
        store.artifact_budget_facts().unwrap().usage_bytes,
        expected,
        "the open census counts the tree under the ordinary limit"
    );
    store.forget_artifact_usage_for_test();

    let handle = {
        let _limit = SoftLimit::lower_to(HEADROOM);
        store.ingest_artifact(eligibility_fixture::artifact(
            "probe",
            b"probe",
            Sensitivity::Normal,
        ))
    };
    handle.expect("admission walks the tree within the descriptor limit");
    assert_eq!(
        store.artifact_budget_facts().unwrap().usage_bytes,
        expected + 5,
        "the walk that admitted the probe became the count"
    );
}

#[test]
fn an_admission_walk_whose_workers_run_out_of_descriptors_repeats_on_one_thread() {
    let _serial = serial();
    let fixture = eligibility_fixture::fixture();
    let root = fixture._root.path().to_path_buf();
    drop(fixture.store);
    populate_shards(&root);
    let store = KernelStore::open(&root).unwrap();
    let expected = store.artifact_budget_facts().unwrap().usage_bytes;
    warm_readers(&store);
    store.forget_artifact_usage_for_test();
    let walks = store.artifact_census_walks_for_test();

    let held: Vec<File> = (0..WALK_WORKERS * 16)
        .map(|_| File::open("/dev/null").unwrap())
        .collect();
    let mut shortage = None;
    let stored = store.ingest_artifact_with_temp_hook_for_test(normal("probe", b"probe"), |_| {
        shortage = Some(SoftLimit::leave(2));
    });
    drop(shortage);
    drop(held);
    stored.expect("one thread walks the tree with the descriptors that are left");
    let counted = store.artifact_budget_facts().unwrap().usage_bytes;
    assert_eq!(counted, expected + 5);
    assert_eq!(store.artifact_census_walks_for_test(), walks + 1);
}

#[test]
fn a_store_opens_while_its_census_shares_a_small_descriptor_table() {
    let _serial = serial();
    let fixture = eligibility_fixture::fixture();
    let root = fixture._root.path().to_path_buf();
    let mut expected = fixture.store.artifact_budget_facts().unwrap().usage_bytes;
    drop(fixture.store);
    expected += populate_shards(&root);

    let opened = {
        let _limit = SoftLimit::lower_to(OPEN_HEADROOM);
        KernelStore::open(&root)
    };
    let store = opened.expect("the database open keeps its descriptors while the census walks");
    assert_eq!(
        store.artifact_budget_facts().unwrap().usage_bytes,
        expected,
        "the census under the lowered limit became the count"
    );
}

/// An ingest that the system refuses a descriptor for its temporary file has written nothing, and the next one is
/// stored once descriptors are back: alone, and as a batch whose second temporary file is the one refused. A store
/// that latches on the refusal, as it did when the outside seat h50 found this, refuses every later ingest.
#[test]
fn an_ingest_refused_for_lack_of_a_descriptor_leaves_the_store_open_to_the_next() {
    let _serial = serial();
    let fixture = eligibility_fixture::fixture();
    let root = fixture._root.path();
    let store = &fixture.store;

    let shortage = SoftLimit::leave(0);
    let refused = store.ingest_artifact(normal("alone", b"alone"));
    drop(shortage);
    assert_eq!(
        refused.unwrap_err().kind(),
        ArtifactErrorKind::IngestionFailClosed
    );
    assert_takes_the_next(store, root, "alone", b"alone");

    warm_readers(store);
    let creates = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&creates);
    store.on_storage_step_for_test(ArtifactStorageStep::TempCreate, move || {
        seen.fetch_add(1, Ordering::SeqCst);
        None
    });
    let shortage = SoftLimit::leave(1);
    let refused = store.ingest_exact_artifacts_with(
        eligibility_fixture::intent("batch"),
        vec![normal("first", b"first"), normal("second", b"second")],
        None,
        |_, _| Ok(String::new()),
    );
    drop(shortage);
    assert_eq!(refused.unwrap_err(), KernelError::Io);
    assert_eq!(
        creates.load(Ordering::SeqCst),
        2,
        "the refusal was not the second temporary file's"
    );
    assert_takes_the_next(store, root, "second", b"second");
}

/// The usage walk of an admission, its single-threaded repeat included, meets the shortage behind the temporary
/// file. A walk whose refusal the store takes for a failure of its tree latches it.
#[test]
fn an_admission_walk_refused_every_descriptor_leaves_the_store_open_to_the_next() {
    let _serial = serial();
    let fixture = eligibility_fixture::fixture();
    let root = fixture._root.path();
    let store = &fixture.store;
    let expected = store.artifact_budget_facts().unwrap().usage_bytes;
    store.forget_artifact_usage_for_test();
    let walks = store.artifact_census_walks_for_test();

    let mut shortage = None;
    let refused = store.ingest_artifact_with_temp_hook_for_test(normal("walk", b"walk"), |_| {
        shortage = Some(SoftLimit::leave(0));
    });
    drop(shortage);
    assert_eq!(
        refused.unwrap_err().kind(),
        ArtifactErrorKind::IngestionFailClosed
    );
    assert_eq!(
        store.artifact_census_walks_for_test(),
        walks + 1,
        "the refusal was the walk's"
    );
    assert_takes_the_next(store, root, "walk", b"walk");
    assert_eq!(
        store.artifact_census_walks_for_test(),
        walks + 2,
        "the refused walk left a count"
    );
    let counted = store.artifact_budget_facts().unwrap().usage_bytes;
    assert_eq!(counted, expected + 4);
}

/// The opens of a shard by an ingest: one that exists and that this handle does not hold, one that does not exist,
/// and the open of a new one under its temporary name, behind its `mkdir`, whose directory goes with the refusal.
#[test]
fn an_ingest_refused_the_open_of_its_shard_leaves_the_store_open_to_the_next() {
    let _serial = serial();
    let fixture = eligibility_fixture::fixture();
    let root = fixture._root.path().to_path_buf();
    drop(fixture.store);
    let store = KernelStore::open(&root).unwrap();
    let new = payloads_in_new_shards(&root, 2);
    let stored = fixture.sensitive_artifact;

    let known = b"sensitive bytes".to_vec();
    assert_eq!(
        digest_of(&known),
        stored,
        "the fixture's object stands in a shard"
    );
    for (key, payload) in [("known-shard", &known), ("new-shard", &new[0])] {
        let mut shortage = None;
        let walks = store.artifact_census_walks_for_test();
        let refused = store.ingest_artifact_with_temp_hook_for_test(normal(key, payload), |_| {
            shortage = Some(SoftLimit::leave(0));
        });
        drop(shortage);
        let kind = refused.unwrap_err().kind();
        assert_eq!(kind, ArtifactErrorKind::IngestionFailClosed, "{key}");
        assert_eq!(
            store.artifact_census_walks_for_test(),
            walks,
            "{key}: a walk came ahead of the shard's open"
        );
        assert_takes_the_next(&store, &root, key, payload);
    }

    let late = LateLimit::default();
    let hook = Arc::clone(&late);
    store.on_storage_step_for_test(ArtifactStorageStep::NewShardOpen, move || {
        *hook.lock().unwrap() = Some(SoftLimit::leave(0));
        None
    });
    let refused = store.ingest_artifact(normal("shard-create", &new[1]));
    let began = late.lock().unwrap().take().is_some();
    assert!(began, "no new shard was opened");
    store.on_storage_step_for_test(ArtifactStorageStep::NewShardOpen, || None);
    assert_eq!(
        refused.unwrap_err().kind(),
        ArtifactErrorKind::IngestionFailClosed
    );
    assert_takes_the_next(&store, &root, "shard-create", &new[1]);
}

fn deletion(key: &str, kind: ArtifactDeletionKind, digest: &str) -> ArtifactDeletionRequest {
    let purge = |text: &str| (kind == ArtifactDeletionKind::Purge).then(|| text.to_string());
    ArtifactDeletionRequest {
        intent: eligibility_fixture::intent(key),
        identity: ArtifactDeletionIdentity::Digest(digest.to_string()),
        kind,
        operator_id: purge("operator"),
        target_locator: purge("incident://shortage"),
        reason: purge("proof"),
        deleted_at: 42,
    }
}

fn object_path(root: &Path, digest: &str) -> PathBuf {
    let shard = root.join("artifacts/objects").join(&digest[..2]);
    shard.join(&digest[2..])
}

/// The collector's sweep of the temporary directory, behind the unlink of a purge that it resumes, stays owed inside
/// a shortage, latches nothing, and is done by the next pass.
#[test]
fn a_sweep_refused_its_open_stays_owed_and_leaves_the_store_open_to_the_next() {
    let _serial = serial();
    let fixture = eligibility_fixture::fixture();
    let root = fixture._root.path();
    let store = &fixture.store;
    let swept = store.ingest_artifact(normal("swept", b"swept")).unwrap();
    let pending = store.delete_artifact_with_fault_for_test(
        deletion("purge", ArtifactDeletionKind::Purge, &swept.digest),
        ArtifactDeletionFault::AfterCommit,
    );
    let kind = pending.unwrap_err().kind();
    assert_eq!(kind, ArtifactErrorKind::PurgeUnlinkPending);
    let staged = format!("artifacts/tmp/.artifact-{}-1.tmp", swept.digest);
    let staged = root.join(staged);
    fs::write(&staged, b"swept").unwrap();
    let owed = || -> i64 {
        let database = rusqlite::Connection::open(root.join("kernel.sqlite")).unwrap();
        let count = "SELECT COUNT(*) FROM artifact_pending_unlinks WHERE artifact_digest=?1";
        database
            .query_row(count, [&swept.digest], |row| row.get(0))
            .unwrap()
    };

    let mut shortage = None;
    let pass = store.run_staging_maintenance_with_hook_for_test(0, || {
        shortage = Some(SoftLimit::leave(0));
    });
    drop(shortage);
    assert_eq!(pass.unwrap().artifact_gc.failed_candidates, 1);
    assert!(
        !object_path(root, &swept.digest).exists(),
        "the refusal came behind the unlink"
    );
    assert!(staged.exists());
    assert_eq!(owed(), 1);
    assert!(!store.artifact_ingestion_fail_closed());
    let pass = store.run_staging_maintenance(0).unwrap();
    assert_eq!(pass.artifact_gc.failed_candidates, 0);
    assert!(!staged.exists());
    assert_eq!(owed(), 0);
    assert_takes_the_next(store, root, "behind-sweep", b"behind sweep");
}

/// The collector's reclaim that an earlier pass began, by a handle that does not hold the object's shard. The scan
/// is left one descriptor, which it holds itself, so that it skips each shard; none is left when the reclaim opens
/// the shard. The reclaim stays owed, latches nothing, and is done by the next pass.
#[test]
fn a_reclaim_refused_the_open_of_a_shard_stays_owed_and_leaves_the_store_open_to_the_next() {
    let _serial = serial();
    let fixture = eligibility_fixture::fixture();
    let root = fixture._root.path().to_path_buf();
    let store = fixture.store;
    let digest = store.ingest_artifact(normal("reclaimed", b"reclaimed"));
    let digest = digest.unwrap().digest;
    store
        .delete_artifact(deletion("delete", ArtifactDeletionKind::Delete, &digest))
        .unwrap();
    drop(store);
    let store = KernelStore::open(&root).unwrap();
    let database = rusqlite::Connection::open(root.join("kernel.sqlite")).unwrap();
    database
        .execute(
            "INSERT INTO artifact_ingestion_reservations(
                 reservation_id,artifact_digest,artifact_reference,state,writer_epoch,
                 created_at,heartbeat_at,lease_expires_at,reclaim_started_at
             ) VALUES ('begun',?1,?2,'Reclaiming',?3,1,1,1,1)",
            rusqlite::params![
                digest,
                format!("objects/{}/{}", &digest[..2], &digest[2..]),
                i64::try_from(store.lease_epoch()).unwrap(),
            ],
        )
        .unwrap();
    warm_readers(&store);

    let shortage = SoftLimit::leave(1);
    let mut last = None;
    let pass = store.run_staging_maintenance_with_hook_for_test(0, || {
        last = File::open("/dev/null").ok();
    });
    drop(shortage);
    assert!(last.is_some(), "the scan left its descriptor");
    assert_eq!(pass.unwrap().artifact_gc.failed_candidates, 1);
    assert!(object_path(&root, &digest).exists());
    assert_takes_the_next(&store, &root, "behind-reclaim", b"behind reclaim");
    let pass = store.run_staging_maintenance(0).unwrap();
    assert_eq!(pass.artifact_gc.reclaimed_objects, 1);
    assert!(!object_path(&root, &digest).exists());
}

/// A purge by a handle that does not hold the object's shard commits, and its unlink stays pending inside a
/// shortage, latches nothing, and is done by the same purge sent again.
#[test]
fn a_purge_refused_the_open_of_a_shard_stays_pending_and_leaves_the_store_open_to_the_next() {
    let _serial = serial();
    let fixture = eligibility_fixture::fixture();
    let root = fixture._root.path().to_path_buf();
    let store = fixture.store;
    let purged = store.ingest_artifact(normal("purged", b"purged")).unwrap();
    drop(store);
    let store = KernelStore::open(&root).unwrap();
    let request = || deletion("purge", ArtifactDeletionKind::Purge, &purged.digest);

    let shortage = SoftLimit::leave(0);
    let refused = store.delete_artifact(request());
    drop(shortage);
    let kind = refused.unwrap_err().kind();
    assert_eq!(kind, ArtifactErrorKind::PurgeUnlinkPending);
    assert!(object_path(&root, &purged.digest).exists());
    assert_takes_the_next(&store, &root, "behind-purge", b"behind purge");
    store.delete_artifact(request()).unwrap();
    assert!(!object_path(&root, &purged.digest).exists());
}

/// A batch creates two shards; another writer takes the second name first, and its reopen is refused for lack of a
/// descriptor. Alone that refusal latches nothing. Where the object tree's sync behind the first shard's rename
/// fails too, that failure is the one reported, and it latches: a report of the refusal in its place leaves a store
/// with a failed sync open.
#[test]
fn a_refused_reopen_of_a_batch_hides_no_failed_sync_of_the_object_tree() {
    let _serial = serial();
    for sync_failure in [None, Some(5)] {
        let fixture = eligibility_fixture::fixture();
        let root = fixture._root.path().to_path_buf();
        let store = &fixture.store;
        let payloads = payloads_in_new_shards(&root, 2);
        let (first, taken) = (shard_of(&payloads[0]), shard_of(&payloads[1]));
        let objects = root.join("artifacts/objects");

        // The hook runs ahead of each new shard's open: at the second, one descriptor is left for that open.
        let late = LateLimit::default();
        let (hook, taken_path, mut opens) = (Arc::clone(&late), objects.join(&taken), 0);
        store.on_storage_step_for_test(ArtifactStorageStep::NewShardOpen, move || {
            opens += 1;
            if opens == 2 {
                fs::create_dir(&taken_path).unwrap();
                fs::set_permissions(&taken_path, fs::Permissions::from_mode(0o700)).unwrap();
                *hook.lock().unwrap() = Some(SoftLimit::leave(1));
            }
            None
        });
        store.on_storage_step_for_test(ArtifactStorageStep::ObjectTreeSync, move || sync_failure);
        let requests = (payloads.iter().enumerate())
            .map(|(index, payload)| normal(&format!("batched-{index}"), payload))
            .collect();
        let refused = store.ingest_exact_artifacts_with(
            eligibility_fixture::intent("batch"),
            requests,
            None,
            |_, _| Ok(String::new()),
        );
        let began = late.lock().unwrap().take().is_some();
        assert!(began, "the second shard was not created");
        assert_eq!(refused.unwrap_err(), KernelError::Io);
        assert!(
            objects.join(first).exists(),
            "the first shard's rename landed"
        );
        let mut shards = names_in(&objects);
        shards.retain(|name| name.len() != 2);
        assert_eq!(shards, [""; 0], "no temporary directory is left");

        assert_eq!(
            store.artifact_ingestion_fail_closed(),
            sync_failure.is_some()
        );
        let cause = store.artifact_latch_cause().unwrap_or_default();
        assert_eq!(
            cause.ends_with("(os error 5)"),
            sync_failure.is_some(),
            "{cause}"
        );
        if sync_failure.is_none() {
            store.on_storage_step_for_test(ArtifactStorageStep::NewShardOpen, || None);
            assert_takes_the_next(store, &root, "behind-batch", &payloads[1]);
        }
    }
}
