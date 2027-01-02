use kernel::ConsumerObligation;
use retrieval::ProjectionError;
use retrieval::retirement::{RetirementReceipt, record_receipt, verify_receipt};
use storage::{Isolation, SqliteStore, StorageBackend, StorageDescriptor, open_sqlite};

fn open_store(dir: &std::path::Path) -> SqliteStore {
    open_sqlite(
        &StorageDescriptor {
            module_id: "eidnara-test".to_string(),
            storage_namespace: "search-projection".to_string(),
            isolation: Isolation::Module,
            backend: StorageBackend::Sqlite {
                path: dir.join("search.sqlite").to_string_lossy().into_owned(),
            },
        },
        retrieval::BASELINE,
    )
    .unwrap()
}

fn receipt(through: i64) -> RetirementReceipt<'static> {
    RetirementReceipt {
        old_consumer: "old-consumer",
        old_generation: "old-generation",
        old_family: "old-family",
        selected_family: "selected-family",
        kernel_incarnation: "kernel",
        through,
    }
}

fn obligation(identity: &str, commit_seq: i64) -> ConsumerObligation {
    ConsumerObligation {
        kind: "source".to_string(),
        identity: identity.to_string(),
        artifact_digest: "a".repeat(64),
        commit_seq,
        invalidated_commit_seq: None,
    }
}

fn through_and_dispositions(store: &SqliteStore) -> (i64, Vec<String>) {
    store
        .with_conn(|conn| {
            let through = conn.query_row(
                "SELECT through_commit_seq FROM retirement_receipts",
                [],
                |row| row.get(0),
            )?;
            let identities = conn
                .prepare("SELECT identity FROM retirement_dispositions ORDER BY identity")?
                .query_map([], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()?;
            Ok((through, identities))
        })
        .unwrap()
}

/// A receipt keeps no digest of a source that has ended, since an erase can have ended it. It stands for that source by all
/// else of its row, whether the Kernel still tells the address or has overwritten it. Another digest of a live source or of
/// a barrier, and another field, are corrupt. Rejects a receipt that keeps the digest.
#[test]
fn a_receipt_keeps_no_digest_of_an_ended_source() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path());
    let ended = |digest: String| ConsumerObligation {
        artifact_digest: digest,
        invalidated_commit_seq: Some(4),
        ..obligation("ended", 3)
    };
    let forgotten = || ended(format!("{}{}", "b".repeat(32), "0".repeat(32)));
    let barrier = |digest: String| ConsumerObligation {
        kind: "barrier".to_string(),
        ..ended(digest)
    };
    let kept = barrier("a".repeat(64));
    let recorded = [kept.clone(), ended("a".repeat(64)), obligation("live", 5)];
    store
        .with_conn_fenced(|conn| {
            record_receipt(conn, &receipt(5), &recorded, 1).unwrap();
            let verify = |ended: ConsumerObligation| {
                let authority = [kept.clone(), ended, obligation("live", 5)];
                verify_receipt(conn, &receipt(5), &authority)
            };
            assert!(verify(forgotten()).unwrap());
            assert!(verify(ended("a".repeat(64))).unwrap());
            let keeps = "SELECT group_concat(kind || identity) FROM retirement_dispositions WHERE artifact_digest=?1";
            let keeps = conn.query_row(keeps, ["a".repeat(64)], |row| row.get::<_, String>(0));
            assert_eq!(keeps.as_deref(), Ok("barrierended,sourcelive"));
            let live = ConsumerObligation { artifact_digest: "b".repeat(64), ..obligation("live", 5) };
            let another = verify_receipt(conn, &receipt(5), &[kept.clone(), forgotten(), live]);
            assert!(matches!(another, Err(ProjectionError::CorruptRow)));
            for differs in [
                ConsumerObligation {
                    invalidated_commit_seq: None,
                    ..forgotten()
                },
                ConsumerObligation {
                    commit_seq: 2,
                    ..forgotten()
                },
                ConsumerObligation {
                    identity: "endee".to_string(),
                    ..forgotten()
                },
                // One digit more, so that the sum of the bytes differs.
                ended(format!("{}{}", "b".repeat(33), "0".repeat(32))),
            ] {
                let answer = verify(differs.clone());
                assert!(
                    matches!(answer, Err(ProjectionError::CorruptRow)),
                    "{differs:?}: {answer:?}"
                );
            }
            // Of a barrier no address is overwritten.
            let of_a_barrier = [
                barrier(forgotten().artifact_digest),
                ended("a".repeat(64)),
                obligation("live", 5),
            ];
            let of_a_barrier = verify_receipt(conn, &receipt(5), &of_a_barrier);
            assert!(matches!(of_a_barrier, Err(ProjectionError::CorruptRow)));
            // A recorded digest that is none is damage, also of the right length.
            conn.execute(
                "UPDATE retirement_dispositions SET artifact_digest=?1 WHERE kind='source' AND identity='ended'",
                ["x".repeat(64)],
            )?;
            let damaged = verify(forgotten());
            assert!(matches!(damaged, Err(ProjectionError::CorruptRow)));
            let missing = verify_receipt(conn, &receipt(5), &[forgotten()]);
            assert!(matches!(missing, Err(ProjectionError::MutationConflict)));
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_later_certification_supersedes_an_earlier_receipt_and_nothing_else_does() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(dir.path());
    let first = [obligation("early", 3)];
    let later = [obligation("early", 3), obligation("late", 6)];
    store
        .with_conn_fenced(|conn| {
            record_receipt(conn, &receipt(5), &first, 1).unwrap();
            assert!(verify_receipt(conn, &receipt(5), &first).unwrap());
            assert!(!verify_receipt(conn, &receipt(7), &later).unwrap());
            record_receipt(conn, &receipt(7), &later, 2).unwrap();
            assert!(verify_receipt(conn, &receipt(7), &later).unwrap());
            assert!(matches!(
                verify_receipt(conn, &receipt(5), &first),
                Err(ProjectionError::MutationConflict)
            ));
            let other = RetirementReceipt {
                selected_family: "another-family",
                ..receipt(9)
            };
            assert!(matches!(
                verify_receipt(conn, &other, &later),
                Err(ProjectionError::MutationConflict)
            ));
            Ok(())
        })
        .unwrap();
    assert_eq!(
        through_and_dispositions(&store),
        (7, vec!["early".to_string(), "late".to_string()])
    );
}
