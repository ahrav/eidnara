//! The floor that a store draws when its file was put back from a copy, and what it does to the revisions of its memories.
#![cfg(feature = "test-support")]

use std::path::Path;
use std::process::Command;

use kernel::{
    CommitIntent, DecisionPayload, DecisionSpec, DomainSpec, Envelope, KernelError, KernelStore,
    Sensitivity,
};

/// The largest revision that a memory's reader can be given.
const LAST: i64 = (1 << 53) - 1;

fn commit(
    store: &KernelStore,
    key: &str,
    write: impl FnOnce(&mut Envelope<'_>) -> Result<(), KernelError>,
) -> Result<(), KernelError> {
    let intent = CommitIntent {
        producer: "store-file-test".into(),
        operation_key: key.into(),
        request_digest: "0".repeat(64),
        actor: "test".into(),
        cause: "a memory".into(),
    };
    let written = store.commit(intent, |envelope| write(envelope).map(|()| String::new()));
    written.map(drop)
}

fn domain(name: &str) -> DomainSpec {
    DomainSpec {
        domain_id: name.into(),
        object_id: format!("{name}-domain"),
        name: name.into(),
        source_kind: "assistant".into(),
        source_id: name.into(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

fn decision(domain: &str, id: &str, revision: i64) -> DecisionSpec {
    DecisionSpec {
        decision_id: format!("dec-{id}"),
        object_id: id.into(),
        domain_id: domain.into(),
        proposition_id: None,
        scope_id: None,
        anchor_id: None,
        evidence_id: None,
        decision_kind: "FACT".into(),
        payload: DecisionPayload {
            summary: id.into(),
            rationale: String::new(),
        },
        source_kind: "assistant".into(),
        source_id: "lineage".into(),
        source_revision: revision,
        sensitivity: Sensitivity::Normal,
    }
}

/// Inserts `id` of `domain` at `revision`, and answers the revision at which it is stored.
fn insert(store: &KernelStore, domain: &str, id: &str, revision: i64) -> i64 {
    let spec = decision(domain, id, revision);
    commit(store, id, |envelope| {
        envelope.insert_decision(spec).map(drop)
    })
    .unwrap();
    stored(store, id)
}

/// Corrects `old` into `id`, sent at the next revision, and answers the one at which it is stored.
fn correct(store: &KernelStore, old: &str, id: &str) -> Result<i64, KernelError> {
    let spec = decision("memory", id, stored(store, old) + 1);
    commit(store, id, |envelope| {
        envelope.supersede_decision(old, spec).map(drop)
    })?;
    Ok(stored(store, id))
}

fn stored(store: &KernelStore, id: &str) -> i64 {
    let (_, states) = store.object_states(&[id.to_owned()]).unwrap();
    states[0]
        .as_ref()
        .expect("the object")
        .object
        .source_revision
}

fn run(program: &str, args: &[&Path]) {
    let flag = (program == "cp").then_some("-a");
    let ended = Command::new(program).args(flag).args(args).status();
    assert!(ended.unwrap().success(), "{program} {args:?}");
}

/// A store at `root` that holds the memory `first` at revision 1, closed.
fn made(root: &Path) {
    let store = KernelStore::open(root).unwrap();
    for name in ["memory", "another"] {
        commit(&store, name, |envelope| {
            envelope.insert_domain(domain(name))
        })
        .unwrap();
    }
    assert_eq!(insert(&store, "memory", "first", 1), 1);
}

/// A store that goes forward has the floor 0 behind each open, also where its directory was moved away and back, and stores
/// each revision as it is sent. One that is put back from a copy has a floor, which it keeps until the next way back: to the
/// same copy it draws another one, and to a copy of its own later time one above all that it gave. A memory that is sent
/// below the floor, a first one too, is stored above it, and the next ones follow each other; a number that no store takes is
/// refused there as well. A decision of another domain is stored as it is sent, and so is a memory of a commit that keeps its
/// revisions.
///
/// Rejects a floor that is drawn at each open, one that two ways back share, and one that holds what is no memory.
#[test]
fn a_store_that_was_put_back_stores_each_next_revision_above_a_floor_of_its_own() {
    let beside = tempfile::tempdir().unwrap();
    let at = |name: &str| beside.path().join(name);
    let root = at("kernel");
    made(&root);
    run("cp", &[&root, &at("copy")]);
    run("mv", &[&root, &at("aside")]);
    run("mv", &[&at("aside"), &root]);
    let store = KernelStore::open(&root).unwrap();
    assert_eq!(store.revision_floor(), 0);
    assert_eq!(correct(&store, "first", "second"), Ok(2));
    drop(store);

    let put_back = |copy: &str, away: &str| {
        run("mv", &[&root, &at(away)]);
        run("cp", &[&at(copy), &root]);
        let floor = KernelStore::open(&root).unwrap().revision_floor();
        let store = KernelStore::open(&root).unwrap();
        assert_eq!(store.revision_floor(), floor);
        (store, floor)
    };
    let (store, lost) = put_back("copy", "away-1");
    drop(store);
    let (store, floor) = put_back("copy", "away-2");
    assert!(floor > 1 && lost > 1 && floor.abs_diff(lost) > 4);
    assert_eq!(correct(&store, "first", "second"), Ok(floor + 1));
    assert_eq!(correct(&store, "second", "third"), Ok(floor + 2));
    assert_eq!(insert(&store, "memory", "another first", 1), floor + 1);
    assert_eq!(insert(&store, "another", "no memory", 1), 1);
    let negative = commit(&store, "negative", |envelope| {
        let spec = decision("memory", "negative", -1);
        envelope.insert_decision(spec).map(drop)
    });
    assert_eq!(negative, Err(KernelError::InvalidInput));
    let kept = decision("memory", "kept", 7);
    commit(&store, "kept", |envelope| {
        envelope.keep_revisions();
        envelope.insert_decision(kept).map(drop)
    })
    .unwrap();
    assert_eq!(stored(&store, "kept"), 7);
    drop(store);
    run("cp", &[&root, &at("later copy")]);
    let (_store, later) = put_back("later copy", "away-3");
    assert!(later > floor + 2);
}

/// A copy written over the bytes of the store's files leaves each file what it was, so the store goes on as it stands. An
/// operator who says that it was put back gets the floor at the next open, and once. A link at the record's name or at the
/// one it is written under leads no write to another file, and what is no small file is no record. A record that cannot be
/// written leaves the store open, which then says that it names no file.
#[test]
fn an_operator_says_that_a_copy_was_written_over_the_files() {
    let beside = tempfile::tempdir().unwrap();
    let (root, copy) = (beside.path().join("kernel"), beside.path().join("copy"));
    made(&root);
    run("cp", &[&root, &copy]);
    for entry in std::fs::read_dir(&copy).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_file() {
            std::fs::copy(entry.path(), root.join(entry.file_name())).unwrap();
        }
    }
    assert_eq!(KernelStore::open(&root).unwrap().revision_floor(), 0);
    let another = beside.path().join("another file");
    std::fs::write(&another, "its own").unwrap();
    let linked = |names: &[&str]| {
        for name in names {
            let _ = std::fs::remove_file(root.join(name));
            std::os::unix::fs::symlink(&another, root.join(name)).unwrap();
        }
    };
    linked(&["store-file", ".store-file.tmp"]);
    kernel::tell_put_back(&root).unwrap();
    linked(&[".store-file.tmp"]);
    let store = KernelStore::open(&root).unwrap();
    let floor = store.revision_floor();
    assert!(floor > 1 && store.names_its_file());
    drop(store);
    assert_eq!(std::fs::read(&another).unwrap(), b"its own");
    assert_eq!(KernelStore::open(&root).unwrap().revision_floor(), floor);
    let mut padded = std::fs::read(root.join("store-file")).unwrap();
    padded.resize(1_024, b' ');
    std::fs::write(root.join("store-file"), padded).unwrap();
    assert_ne!(KernelStore::open(&root).unwrap().revision_floor(), floor);
    assert!(kernel::tell_put_back(beside.path()).is_err(), "no store");

    std::fs::remove_file(root.join("store-file")).unwrap();
    std::fs::create_dir(root.join(".store-file.tmp")).unwrap();
    assert!(!KernelStore::open(&root).unwrap().names_its_file());
}

/// A memory at the last revision that a reader can be given takes no correction, and stands as it was; the one ahead of it
/// takes one. So it is where the correction folds it into a live memory past that revision, and not where the one that is
/// folded into lies below, whatever the correction was sent at. A commit that keeps its revisions passes the last one. A
/// memory that an import brought so high leaves room above the floor of a store that is put back.
#[test]
fn the_last_revision_that_a_reader_can_be_given_takes_no_correction() {
    let beside = tempfile::tempdir().unwrap();
    let (root, copy) = (beside.path().join("kernel"), beside.path().join("copy"));
    let store = KernelStore::open(&root).unwrap();
    commit(&store, "memory", |envelope| {
        envelope.insert_domain(domain("memory")).map(drop)
    })
    .unwrap();
    insert(&store, "memory", "ahead", LAST - 1);
    assert_eq!(correct(&store, "ahead", "last"), Ok(LAST));
    assert_eq!(
        correct(&store, "last", "past"),
        Err(KernelError::InvalidInput)
    );
    let (_, states) = store.object_states(&["last".to_owned()]).unwrap();
    let last = states[0].as_ref().unwrap();
    assert_eq!(last.object.invalidated_commit_seq, None);
    let fold = |old: &str, into: &str, sent: i64| {
        let spec = decision("memory", into, sent);
        commit(&store, &format!("{old} into {into}"), |envelope| {
            envelope.supersede_decision(old, spec).map(drop)
        })
    };
    for (id, revision) in [("low", 1), ("middle", 2), ("past it", LAST + 1)] {
        insert(&store, "memory", id, revision);
    }
    assert_eq!(fold("low", "past it", 2), Err(KernelError::InvalidInput));
    assert_eq!(fold("low", "middle", LAST + 1), Ok(()));
    commit(&store, "kept", |envelope| {
        envelope.keep_revisions();
        let spec = decision("memory", "kept", LAST + 1);
        envelope.supersede_decision("last", spec).map(drop)
    })
    .unwrap();
    assert_eq!(stored(&store, "kept"), LAST + 1);
    drop(store);
    run("cp", &[&root, &copy]);
    run("mv", &[&root, &beside.path().join("away")]);
    run("mv", &[&copy, &root]);
    let store = KernelStore::open(&root).unwrap();
    assert!((1..1 << 52).contains(&store.revision_floor()));
}
