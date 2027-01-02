//! The search projection's files: the selected family, the seed it was staged from, and the database of a build.

use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::{Duration, Instant};

use daemon::claim_sources::ClaimMaterializer;
use daemon::kernel_route_fixtures::sha256_hex;
use daemon::projection_gates::ProjectionHook;
use daemon::projection_lifecycle::ControlState;
use daemon::search_lifecycle_owner::SearchLifecycleOwner;
use daemon::search_seed::SeedVerification;
use kernel::KernelStore;
use serde_json::json;

use super::claims::{NOW, erased_record, late_publisher, materialize, object, traces};
use super::route::write;
use super::scene::*;
use super::support::data_files::holding;
use super::support::embedding_fixtures::{identity, kernel_incarnation_id};
use super::support::kernel_daemon::{KernelDaemon, StartOptions, envelope};
use super::support::projection_gate::{
    campaign_json, lapse_staged_record, manifest_json_with, write_records,
};

/// The places a projection's database stands in, below the data root.
pub const FAMILIES: &str = "search-families/";
pub const SEEDS: &str = "eidnara/lifecycle/generations/";
pub const REPLACEMENT: &str = "search-lifecycle/replacement/";

/// The daemon whose lifecycle owner may build a projection, with the claim consumer registered.
pub async fn start() -> KernelDaemon {
    start_as("test").await
}

/// [`start`] with the bound route of `harness`.
pub async fn start_as(harness: &str) -> KernelDaemon {
    start_under(harness, &[]).await
}

/// [`start_as`] under a manifest whose `limits` replace the fixture's of their names.
pub async fn start_under(harness: &str, limits: &[(&str, u64)]) -> KernelDaemon {
    let data = tempfile::tempdir().unwrap();
    let context = data.path().join("eidnara").join("context");
    drop(KernelStore::open(context.join("kernel")).unwrap());
    let identity = identity(&kernel_incarnation_id(&context));
    let hooks = manifest_json_with(&identity, &ProjectionHook::ALL, limits);
    write_records(data.path(), &hooks, &campaign_json(&identity));
    let options = StartOptions {
        data: Some(data),
        harness: harness.to_owned(),
        ..StartOptions::default()
    };
    let daemon = KernelDaemon::start_with(options).await;
    ClaimMaterializer::register(&daemon.store(), NOW).unwrap();
    daemon
}

/// The lifecycle's record as the daemon's owner reads it, which takes no lock that a slice needs.
fn record(daemon: &KernelDaemon) -> Option<ControlState> {
    let owner = daemon.handler().search_lifecycle();
    owner.map(|owner| owner.lifecycle_record())
}

/// The attempt that the lifecycle's record brought to the current family.
fn current(owner: &SearchLifecycleOwner) -> Option<String> {
    match owner.lifecycle_record() {
        ControlState::Current(intent) => Some(intent.attempt_id),
        _ => None,
    }
}

/// Has the operator's request rebuild the projection, behind the first build, which the daemon registers itself. The
/// lifecycle's loop stands still while the request is recorded, and again behind the rebuild, until the next call or the
/// daemon's end: its next slice starts the embeddings' supervisor on the new family, and the two write the family's
/// files while a test reads them.
pub async fn rebuild(daemon: &KernelDaemon) {
    daemon.hold_slice(current).await;
    let request = envelope("search.lifecycle.rebuild", daemon.project(), json!({}));
    let recorded = daemon.call(request).await;
    assert_eq!(recorded["kind"], "recorded", "{recorded}");
    let attempt = recorded["attempt_id"].as_str().unwrap().to_owned();
    let rebuilt = move |owner: &SearchLifecycleOwner| current(owner).filter(|it| *it == attempt);
    daemon.hold_slice(rebuilt).await;
    let owner = daemon.handler().search_lifecycle().unwrap();
    assert!(owner.maintenance().is_none(), "a supervisor runs already");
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
    let operations = vec![insert("note", "note"), insert("kept", "kept")];
    write(&daemon, "notes", operations).await;
    materialize(&store);
    rebuild(&daemon).await;
    let root = daemon.data_home();
    let (texts, kept) = (needles(root, &["note"]), needles(root, &["kept"]));
    let all = BTreeSet::from([FAMILIES, SEEDS]);
    assert_eq!(places(root, &texts), all);

    let attempt = || format!("{:?}", record(&daemon).expect("the owner"));
    let stood = attempt();
    let first = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(first["erase"], pending("search_projection"));
    materialize(&store);
    let second = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(second["erase"], pending("search_projection"));
    assert_eq!(places(root, &texts), all);
    // The slice that was held catches the family up with the erase and records what it asks for.
    daemon.hold_slice(|_| Some(())).await;
    assert_eq!(attempt(), stood, "no rebuild was asked for");

    rebuild(&daemon).await;
    materialize(&store);
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert_gone(root, &texts);
    assert_eq!(places(root, &kept), all);

    // A second family beside the first, in the directory that its certificate's digest names or in another. One of
    // another store, one of a commit the store has not reached, and the first's own certificate in another directory
    // are not known to be clean. Nor is one built a commit short of the first commit that a clean projection can be
    // built from, the later of the erase's and of the one that ended the record's last descriptor; one built at that
    // commit is. The last two differ from the first family's in one member more, so that the digest names another
    // directory.
    let families = root.join(FAMILIES);
    let entries = std::fs::read_dir(&families).unwrap();
    let mut certificates = entries.map(|entry| entry.unwrap().path().join("bootstrap.json"));
    let certificate = certificates.find(|path| path.is_file()).unwrap();
    let written: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&certificate).unwrap()).unwrap();
    let ended =
        "SELECT MAX(invalidated_commit_seq) FROM object_registry WHERE object_kind='observation'";
    let ended: i64 = kernel(root).query_row(ended, [], |row| row.get(0)).unwrap();
    let clean_from = ended.max(first["receipt"]["commit_seq"].as_i64().unwrap());
    let with = |member: &str, value: serde_json::Value| {
        let mut seed = written["seed"].clone();
        seed[member] = value;
        seed
    };
    let built_at = |commit: i64| {
        let mut seed = with("snapshot_commit_seq", json!(commit));
        seed["generation_id"] = json!("another");
        seed
    };
    let (unknown, clean) = (pending("search_projection"), done());
    for (seed, named, answers) in [
        (
            with("kernel_incarnation_id", json!("0".repeat(32))),
            true,
            &unknown,
        ),
        (
            with("snapshot_commit_seq", json!(daemon.tip() + 100)),
            true,
            &unknown,
        ),
        (written["seed"].clone(), false, &unknown),
        (built_at(clean_from - 1), true, &unknown),
        (built_at(clean_from), true, &clean),
    ] {
        let mut changed = written.clone();
        changed["seed"] = seed;
        let seed: SeedVerification = serde_json::from_value(changed["seed"].clone()).unwrap();
        let digest = if named {
            seed.stage_manifest().digest()
        } else {
            "0".repeat(64)
        };
        let another = families.join(digest);
        std::fs::create_dir_all(another.join("search")).unwrap();
        std::fs::copy(&certificate, another.join("bootstrap.json")).unwrap();
        std::fs::write(another.join("bootstrap.json"), changed.to_string()).unwrap();
        std::fs::write(another.join("search/search.sqlite"), b"").unwrap();
        let answer = write(&daemon, "erase", vec![erase("note")]).await;
        assert_eq!(&answer["erase"], answers, "{}", changed["seed"]);
        std::fs::remove_dir_all(&another).unwrap();
    }
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    // A record that no claim was published of: the family that stands was built ahead of its erase's commit.
    write(&daemon, "late", vec![insert("late", "late")]).await;
    let answer = write(&daemon, "erase-late", vec![erase("late")]).await;
    assert_eq!(answer["erase"], unknown);
    daemon.shutdown().await;
}

/// The daemon stops between the slice that selects the rebuild that an erase waits for and the one that completes it, and
/// starts again once the rebuild's deadline has passed. It builds the search files again by itself, so the erase, which
/// answered `pending` until then, answers `done` with no other command in between. It rejects a start that leaves the
/// selected rebuild, and with it the file of the family it replaced, to an operator.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_erase_is_done_behind_a_start_that_finds_its_rebuild_selected_and_lapsed() {
    let daemon = start().await;
    let store = daemon.store();
    let operations = vec![insert("note", "note"), insert("kept", "kept")];
    write(&daemon, "notes", operations).await;
    materialize(&store);
    rebuild(&daemon).await;
    let root = daemon.data_home();
    let (texts, kept) = (needles(root, &["note"]), needles(root, &["kept"]));
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let request = envelope("search.lifecycle.rebuild", daemon.project(), json!({}));
    assert_eq!(daemon.call(request).await["kind"], "recorded");
    let selected = |owner: &SearchLifecycleOwner| match owner.lifecycle_record() {
        ControlState::Intent(intent) if intent.staged_seed_digest.is_some() => Some(()),
        _ => None,
    };
    daemon.hold_slice(selected).await;
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], pending("search_projection"));
    drop(store);
    let home = daemon.shutdown_keeping_data().await;
    lapse_staged_record(home.path());

    let daemon = KernelDaemon::start_in(home, None).await;
    daemon.hold_slice(current).await;
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    let root = daemon.data_home();
    assert_gone(root, &texts);
    assert_eq!(places(root, &kept), BTreeSet::from([FAMILIES, SEEDS]));
    daemon.shutdown().await;
}

/// A rebuilt family keeps the receipt of the one ahead of it, with the address of each source of that time, and a disable
/// compares the receipt with the Kernel's sources again. Behind an erase that overwrote one of these addresses the disable
/// still ends the family. It rejects a comparison that takes the overwritten address for damage.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn search_is_disabled_behind_the_overwrite_of_an_address_that_its_receipt_names() {
    let daemon = start().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    write(&daemon, "kept", vec![insert("kept", "kept")]).await;
    materialize(&store);
    rebuild(&daemon).await;
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    rebuild(&daemon).await;
    erased_record(&daemon, "note").await;
    let texts = [prose("note", 12), prose("notewhy", 12)];
    assert_eq!(traces(daemon.data_home(), &texts), (0, 0));
    let address = sha256_hex(texts[0].as_bytes());
    let named = holding(&daemon.data_home().join(FAMILIES), &[&address]);
    assert!(!named[0].is_empty(), "the family's receipt names the text");

    let ask = |method| envelope(method, daemon.project(), json!({}));
    // A disable leaves its consumer registered where that has yet to pass a commit. The rebuild left the lifecycle's loop
    // held, and each hold lets one slice through.
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        daemon.hold_slice(|_| Some(())).await;
        let status = daemon.call(ask("search.lifecycle.status")).await;
        if status["progress"]["lag_commits"] == 0 {
            break;
        }
        assert!(Instant::now() < deadline, "{status}");
    }
    let answer = daemon.call(ask("search.lifecycle.disable")).await;
    assert_eq!(answer["kind"], "disabled", "{answer}");
    assert_eq!(answer["record"]["state"], "disabled", "{answer}");
    assert_eq!(answer["record"]["deregistered"], true, "{answer}");
    daemon.shutdown().await;
}

/// A family built behind the erase can hold the text too: one built while a late publication of it was live. Its
/// snapshot stands behind the erase's commit and ahead of the descriptor's end, and the erase asks for another. Behind
/// `done` that one's receipt still names the text's address, and the family of one more rebuild does not.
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

    let address = sha256_hex(prose("note", 12).as_bytes());
    let named = || holding(&daemon.data_home().join(FAMILIES), &[&address]).remove(0);
    assert!(!named().is_empty(), "the family's receipt names the text");
    rebuild(&daemon).await;
    assert_eq!(named(), Vec::<String>::new());
    daemon.shutdown().await;
}

/// The claim consumer has passed the erase, no artifact is left and the log is clear: a projection's file of unknown origin
/// is the one cause of `pending`. No address is overwritten beside it, so the tip stands and both rows hold theirs, and
/// the repeat without the file overwrites them. It rejects an overwrite that waits for the claims and the log alone.
#[tokio::test]
async fn no_address_is_overwritten_while_a_projection_is_the_cause() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let texts = [prose("note", 12), prose("notewhy", 12)];
    let database = root.join(FAMILIES).join("lost/search/search.sqlite");
    std::fs::create_dir_all(database.parent().unwrap()).unwrap();
    std::fs::write(&database, b"").unwrap();
    let tip = daemon.tip();
    let beside = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(beside["erase"], pending("search_projection"));
    assert_eq!((daemon.tip(), traces(root, &texts).0), (tip, 2));
    assert!(texts.iter().all(|text| !object(&daemon, text).exists()));
    std::fs::remove_file(&database).unwrap();
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(traces(root, &texts), (0, 0));
}

/// A projection's file whose origin the daemon cannot tell is `pending` in each of the three places: a database of a
/// build in work, one of a staging that was cut before its report, and a family whose certificate is lost. Without
/// the file the same directories hold no projection. A directory of these places that the daemon cannot read is one
/// it cannot tell of, and is `pending` as well.
#[tokio::test]
async fn a_projection_file_of_unknown_origin_is_pending() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let root = daemon.data_home();
    // A report that no read of it would end.
    let generation = root.join(SEEDS).join("tmp-0123456789abcdef");
    std::fs::create_dir_all(&generation).unwrap();
    let fifo = std::process::Command::new("mkfifo")
        .arg(generation.join("seed-report.json"))
        .status();
    assert!(fifo.unwrap().success());
    for (place, database) in [
        (FAMILIES, "lost/search/search.sqlite"),
        (FAMILIES, "lost/search/search.sqlite-wal"),
        (FAMILIES, "lost/search/.inspect-0123-1-1"),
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
    assert!(
        !rustix::process::geteuid().is_root(),
        "the mode below stops no read of root's"
    );
    for directory in [
        root.join(FAMILIES),
        root.join(FAMILIES).join("lost/search"),
        root.join(SEEDS),
        generation,
        root.join(REPLACEMENT).join("search"),
    ] {
        let mode = |mode| {
            std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        mode(0o000);
        let unread = write(&daemon, "erase", vec![erase("note")]).await;
        mode(0o700);
        assert_eq!(
            unread["erase"],
            pending("search_projection"),
            "{directory:?}"
        );
        let answer = write(&daemon, "erase", vec![erase("note")]).await;
        assert_eq!(answer["erase"], done(), "{directory:?}");
    }
}
