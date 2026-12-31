//! The store's position, the prototype of the outside seat h458 (`crates/kernel/src/position.rs`): the chain is the
//! one that the module's document states, computed here from the store's file by this test's own reading, and a kept
//! position tells a store that continued from one that was copied and written another way.

use std::path::Path;
use std::time::{Duration, Instant};

use kernel::{CommitIntent, KeptPosition, KernelStore, StorePosition};
use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};

fn commit(store: &KernelStore, key: &str, digest: char) -> i64 {
    let intent = CommitIntent {
        producer: "kernel-store-position-test".to_owned(),
        operation_key: key.to_owned(),
        request_digest: digest.to_string().repeat(64),
        actor: "test".to_owned(),
        cause: "proof".to_owned(),
    };
    let receipt = store.commit(intent, |_| Ok(String::new())).unwrap();
    receipt.commit_seq
}

fn soon() -> Instant {
    Instant::now() + Duration::from_secs(30)
}

fn position(store: &KernelStore) -> StorePosition {
    let read = store.preview(soon(), |preview| preview.store_position());
    read.unwrap().1
}

fn held(store: &KernelStore, kept: &StorePosition) -> KeptPosition {
    let read = store.preview(soon(), |preview| preview.kept_position(kept));
    read.unwrap().1
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The store's id, its last commit, that commit's transaction id and the chain, read from the store's file by a
/// connection of this test and computed as the module's document writes the three formulas.
fn by_hand(root: &Path) -> (String, i64, String, String) {
    let file = root.join("kernel.sqlite");
    let connection = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let incarnation: String = connection
        .query_row(
            "SELECT database_incarnation_id FROM kernel_format_marker",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let tagged = |tag: &str| Sha256::digest([tag.as_bytes(), incarnation.as_bytes()].concat());
    let store = hex(&tagged("eidnara.store.position.id.v0\0")[..16]);
    let mut chain = tagged("eidnara.store.position.chain.v0\0").to_vec();
    let mut statement = connection
        .prepare("SELECT commit_seq,transaction_id FROM commit_log ORDER BY commit_seq")
        .unwrap();
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
    let (mut last, mut last_transaction) = (0, String::new());
    for row in rows.unwrap() {
        let (seq, transaction): (i64, String) = row.unwrap();
        chain.extend(seq.to_be_bytes());
        chain.extend((transaction.len() as u64).to_be_bytes());
        chain.extend(transaction.as_bytes());
        chain = Sha256::digest(&chain).to_vec();
        (last, last_transaction) = (seq, transaction);
    }
    (store, last, last_transaction, hex(&chain))
}

/// A copy of a closed store's directory, as `cp -a` of the README's steps makes one.
fn copy_of(from: &Path) -> tempfile::TempDir {
    fn copy(from: &Path, to: &Path) {
        for entry in std::fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                std::fs::create_dir(&target).unwrap();
                let mode = entry.metadata().unwrap().permissions();
                std::fs::set_permissions(&target, mode).unwrap();
                copy(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), &target).unwrap();
            }
        }
    }
    let to = tempfile::tempdir().unwrap();
    copy(from, to.path());
    to
}

/// A store with two commits, closed, and a copy of it: two directories that hold one store id and one history.
fn two_of_one_history() -> (tempfile::TempDir, tempfile::TempDir) {
    let first = tempfile::tempdir().unwrap();
    let store = KernelStore::open(first.path()).unwrap();
    commit(&store, "one", 'a');
    commit(&store, "two", 'a');
    drop(store);
    let second = copy_of(first.path());
    (first, second)
}

#[test]
fn the_position_is_the_documented_chain_over_the_commit_log() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    for key in ["one", "two", "three"] {
        commit(&store, key, 'a');
    }
    let (id, last, _, chain) = by_hand(root.path());
    let expected = StorePosition {
        store: id,
        seq: last,
        chain,
    };
    assert_eq!(position(&store), expected);
}

#[test]
fn a_kept_position_continues_on_the_store_written_further_and_on_its_copy() {
    let (first, _unused) = two_of_one_history();
    let store = KernelStore::open(first.path()).unwrap();
    let kept = position(&store);
    assert_eq!(held(&store, &kept), KeptPosition::Continues);
    commit(&store, "three", 'a');
    commit(&store, "four", 'a');
    assert_eq!(held(&store, &kept), KeptPosition::Continues);
    drop(store);
    let copy = copy_of(first.path());
    let copied = KernelStore::open(copy.path()).unwrap();
    assert_eq!(held(&copied, &kept), KeptPosition::Continues);
}

/// A check of the store's id, the sequence and the transaction id at the kept sequence passes this: the two stores
/// reach one sequence, and their last commits are one operation with one request digest.
#[test]
fn a_copy_written_another_way_has_diverged_also_behind_an_equal_last_commit() {
    let (first, second) = two_of_one_history();
    let one = KernelStore::open(first.path()).unwrap();
    let other = KernelStore::open(second.path()).unwrap();
    commit(&one, "change", 'a');
    commit(&other, "change", 'b');
    let last = commit(&one, "later", 'c');
    assert_eq!(commit(&other, "later", 'c'), last);
    let kept = position(&one);
    let (id, seq, transaction, _) = by_hand(first.path());
    let (other_id, other_seq, other_transaction, _) = by_hand(second.path());
    assert_eq!(
        (&id, seq, &transaction),
        (&other_id, other_seq, &other_transaction)
    );
    assert_eq!((kept.store.as_str(), kept.seq), (id.as_str(), seq));
    assert_eq!(held(&other, &kept), KeptPosition::Diverged);
    assert_eq!(held(&one, &kept), KeptPosition::Continues);
}

#[test]
fn a_copy_that_holds_less_is_behind_and_a_store_of_another_id_is_another() {
    let (first, second) = two_of_one_history();
    let one = KernelStore::open(first.path()).unwrap();
    commit(&one, "three", 'a');
    let kept = position(&one);
    let copy = KernelStore::open(second.path()).unwrap();
    assert_eq!(held(&copy, &kept), KeptPosition::Behind);
    let apart = tempfile::tempdir().unwrap();
    let another = KernelStore::open(apart.path()).unwrap();
    for key in ["one", "two", "three"] {
        commit(&another, key, 'a');
    }
    assert_eq!(held(&another, &kept), KeptPosition::OtherStore);
}

/// Past two of the values that the module keeps every 1,024 commits: the tip's position is still the chain by hand,
/// and a position kept early, one kept between two kept values and one kept at the tip each continue, read from the
/// kept values and, behind a reopening, from the start.
#[test]
fn positions_past_the_kept_values_are_the_chain_by_hand() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let mut kept = Vec::new();
    for number in 1..=2_200 {
        commit(&store, &format!("commit-{number}"), 'a');
        if [3, 1_500, 2_200].contains(&number) {
            kept.push(position(&store));
        }
    }
    let (id, last, _, chain) = by_hand(root.path());
    let tip = StorePosition {
        store: id,
        seq: last,
        chain,
    };
    assert_eq!(position(&store), tip);
    assert_eq!(kept[2], tip);
    for position in &kept {
        assert_eq!(held(&store, position), KeptPosition::Continues);
    }
    let mut altered = kept[1].clone();
    altered.chain = kept[0].chain.clone();
    assert_eq!(held(&store, &altered), KeptPosition::Diverged);
    drop(store);
    let reopened = KernelStore::open(root.path()).unwrap();
    for position in &kept {
        assert_eq!(held(&reopened, position), KeptPosition::Continues);
    }
}

/// The Kernel's own restore puts a backup's log under an open store. The position is then the restored log's, read
/// anew and not from what was kept in memory of the log that was taken away; a position kept ahead of the backup
/// continues; one kept past it is behind, and has diverged once the restored store is written another way past it.
#[test]
fn behind_the_kernels_own_restore_a_position_kept_past_the_backup_is_behind_and_then_diverged() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    commit(&store, "one", 'a');
    commit(&store, "two", 'a');
    let ahead = position(&store);
    let destination = tempfile::tempdir().unwrap();
    let private = std::os::unix::fs::PermissionsExt::from_mode(0o700);
    std::fs::set_permissions(destination.path(), private).unwrap();
    let request = kernel::BackupRequest {
        destination_directory: destination.path().to_path_buf(),
        deadline: soon(),
        capture_pin_expires_at: None,
    };
    let backup = store.backup(request).unwrap();
    commit(&store, "three", 'a');
    commit(&store, "four", 'a');
    let past = position(&store);
    store.restore(&backup.destination_path).unwrap();
    let (id, last, _, chain) = by_hand(root.path());
    let restored = StorePosition {
        store: id,
        seq: last,
        chain,
    };
    assert_eq!(position(&store), restored);
    assert!(restored.seq < past.seq, "{restored:?} {past:?}");
    assert_eq!(held(&store, &ahead), KeptPosition::Continues);
    assert_eq!(held(&store, &past), KeptPosition::Behind);
    let mut number = 0;
    while position(&store).seq < past.seq {
        number += 1;
        commit(&store, &format!("another-{number}"), 'b');
    }
    assert_eq!(held(&store, &past), KeptPosition::Diverged);
    assert_eq!(held(&store, &ahead), KeptPosition::Continues);
}

fn project_scope(scope_id: &str, digest: &str) -> kernel::ScopeSpec {
    kernel::ScopeSpec {
        scope_id: scope_id.to_owned(),
        object_id: format!("{scope_id}-object"),
        domain_id: "domain".to_owned(),
        source_kind: "fixture".to_owned(),
        source_id: scope_id.to_owned(),
        source_revision: 1,
        sensitivity: kernel::Sensitivity::Normal,
        terms: vec![kernel::ScopeTermSpec {
            dimension: "project".to_owned(),
            operator: "exact".to_owned(),
            exact_value: Some(digest.to_owned()),
            ..kernel::ScopeTermSpec::default()
        }],
    }
}

/// One commit that holds one decision under `scope_id`; its sequence.
fn decide(store: &KernelStore, key: &str, digest: char, scope_id: &str) -> i64 {
    let intent = CommitIntent {
        producer: "kernel-store-position-test".to_owned(),
        operation_key: key.to_owned(),
        request_digest: digest.to_string().repeat(64),
        actor: "test".to_owned(),
        cause: "proof".to_owned(),
    };
    let written = store.commit(intent, |envelope| {
        envelope.insert_decision(kernel::DecisionSpec {
            decision_id: format!("decision-{key}"),
            object_id: format!("decision-object-{key}"),
            domain_id: "domain".to_owned(),
            proposition_id: None,
            scope_id: Some(scope_id.to_owned()),
            anchor_id: None,
            evidence_id: None,
            decision_kind: "architecture".to_owned(),
            payload: kernel::DecisionPayload {
                summary: format!("decision {key} {digest}"),
                rationale: "because".to_owned(),
            },
            source_kind: "fixture".to_owned(),
            source_id: "decision".to_owned(),
            source_revision: 1,
            sensitivity: kernel::Sensitivity::Normal,
        })?;
        Ok(String::new())
    });
    written.unwrap().commit_seq
}

fn own(store: &KernelStore, project: &kernel::ProjectScope) -> kernel::ProjectPosition {
    let read = store.preview(soon(), |preview| preview.project_position(project));
    read.unwrap().1
}

fn own_held(
    store: &KernelStore,
    project: &kernel::ProjectScope,
    kept: &kernel::ProjectPosition,
) -> KeptPosition {
    let read = store.preview(soon(), |preview| {
        preview.kept_project_position(project, kept)
    });
    read.unwrap().1
}

/// A project's own position as the module's document states it, over `commits`, the commits that this test made
/// for the project, read from the store's file by a connection of the test.
fn own_by_hand(root: &Path, digest: &str, commits: &[i64]) -> kernel::ProjectPosition {
    let file = root.join("kernel.sqlite");
    let connection = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let incarnation: String = connection
        .query_row(
            "SELECT database_incarnation_id FROM kernel_format_marker",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let mut chain = Sha256::digest(
        [
            b"eidnara.store.position.project.v0\0".as_slice(),
            incarnation.as_bytes(),
            digest.as_bytes(),
        ]
        .concat(),
    )
    .to_vec();
    for (place, seq) in commits.iter().enumerate() {
        let transaction: String = connection
            .query_row(
                "SELECT transaction_id FROM commit_log WHERE commit_seq=?1",
                [seq],
                |row| row.get(0),
            )
            .unwrap();
        chain.extend((place as i64 + 1).to_be_bytes());
        chain.extend((transaction.len() as u64).to_be_bytes());
        chain.extend(transaction.as_bytes());
        chain = Sha256::digest(&chain).to_vec();
    }
    kernel::ProjectPosition {
        store: by_hand(root).0,
        count: commits.len() as i64,
        chain: hex(&chain),
    }
}

/// A chain over every commit of the store, or one that takes the store's commit sequence into its steps, moves with
/// the neighbour's commit and with the commit of no project, and fails the two equalities here.
#[test]
fn a_projects_own_position_moves_with_its_own_decisions_alone_and_tells_a_copy_written_another_way()
{
    let (p, q) = ("7".repeat(64), "8".repeat(64));
    let first = tempfile::tempdir().unwrap();
    let store = KernelStore::open(first.path()).unwrap();
    let scopes = CommitIntent {
        producer: "kernel-store-position-test".to_owned(),
        operation_key: "scopes".to_owned(),
        request_digest: "a".repeat(64),
        actor: "test".to_owned(),
        cause: "proof".to_owned(),
    };
    let made = store.commit(scopes, |envelope| {
        envelope.insert_domain(kernel::DomainSpec {
            domain_id: "domain".to_owned(),
            object_id: "domain-object".to_owned(),
            name: "fixture".to_owned(),
            source_kind: "fixture".to_owned(),
            source_id: "domain".to_owned(),
            source_revision: 1,
            sensitivity: kernel::Sensitivity::Normal,
        })?;
        envelope.insert_scope(project_scope("scope-p", &p))?;
        envelope.insert_scope(project_scope("scope-q", &q))?;
        let mut kept_for_bob = project_scope("scope-p-bob", &p);
        kept_for_bob.terms.push(kernel::ScopeTermSpec {
            dimension: "entity".to_owned(),
            operator: "exact".to_owned(),
            exact_value: Some("principal:bob".to_owned()),
            ..kernel::ScopeTermSpec::default()
        });
        envelope.insert_scope(kept_for_bob)?;
        Ok(String::new())
    });
    made.unwrap();
    let project_p = kernel::ProjectScope::new(&p).unwrap();
    let project_q = kernel::ProjectScope::new(&q).unwrap();
    let one = decide(&store, "p-1", 'a', "scope-p");
    let kept_p = own(&store, &project_p);
    assert_eq!(kept_p, own_by_hand(first.path(), &p, &[one]));
    assert_eq!(own(&store, &project_q), own_by_hand(first.path(), &q, &[]));
    let neighbour = decide(&store, "q-1", 'a', "scope-q");
    commit(&store, "of-no-project", 'a');
    assert_eq!(own(&store, &project_p), kept_p);
    assert_eq!(
        own_held(&store, &project_p, &kept_p),
        KeptPosition::Continues
    );
    let kept_q = own(&store, &project_q);
    assert_eq!(kept_q, own_by_hand(first.path(), &q, &[neighbour]));
    // A record that is kept for one principal moves that principal's position and no other reader's.
    let bobs = decide(&store, "p-bob-1", 'a', "scope-p-bob");
    let reader = |name: &str| {
        (kernel::ProjectScope::new(&p).unwrap()).with_entity(&format!("principal:{name}"))
    };
    assert_eq!(own(&store, &project_p), kept_p);
    assert_eq!(own(&store, &reader("alice")), kept_p);
    assert_eq!(
        own(&store, &reader("bob")),
        own_by_hand(first.path(), &p, &[one, bobs])
    );
    drop(store);
    let second = copy_of(first.path());
    let store = KernelStore::open(first.path()).unwrap();
    let copy = KernelStore::open(second.path()).unwrap();
    let two = decide(&store, "p-2", 'a', "scope-p");
    decide(&copy, "p-2", 'b', "scope-p");
    let later = own(&store, &project_p);
    assert_eq!(later, own_by_hand(first.path(), &p, &[one, two]));
    assert_eq!(
        own_held(&store, &project_p, &kept_p),
        KeptPosition::Continues
    );
    assert_eq!(own(&copy, &project_p).count, later.count);
    assert_eq!(own_held(&copy, &project_p, &later), KeptPosition::Diverged);
    assert_eq!(
        own_held(&copy, &project_p, &kept_p),
        KeptPosition::Continues
    );
    assert_eq!(own(&copy, &project_q), kept_q);
    assert_eq!(
        own_held(&copy, &project_q, &kept_q),
        KeptPosition::Continues
    );
}
