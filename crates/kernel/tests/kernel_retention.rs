#![cfg(feature = "test-support")]

use std::time::{Duration, Instant};

use kernel::{
    CommitIntent, DomainSpec, KernelError, KernelStore, OPERATOR_REDACTION_PLACEHOLDER,
    RemediationTarget, RepositoryProvenance, STAGING_RETENTION_MS, Sensitivity,
    StagingCandidateSpec, StagingTerminalState,
};
use rusqlite::{Connection, OpenFlags};

const HOUR_MS: i64 = 60 * 60 * 1_000;
const DAY_MS: i64 = 24 * HOUR_MS;
/// The last instant a run staged at 0 still holds its lease.
const TERMINAL_AT: i64 = HOUR_MS - 1;

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "kernel-retention-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "b".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn candidate(run: &str, candidate: &str, recorded_at: i64) -> StagingCandidateSpec {
    StagingCandidateSpec {
        extraction_run_id: run.to_string(),
        candidate_id: candidate.to_string(),
        extractor: "fixture".to_string(),
        source_kind: "repo".to_string(),
        source_id: "source".to_string(),
        source_revision: 1,
        candidate_kind: "domain".to_string(),
        payload: "payload".to_string(),
        provenance: Some(RepositoryProvenance {
            repository_id: "repo".to_string(),
            revision: "abc".to_string(),
        }),
        recorded_at,
        lease_expires_at: recorded_at + HOUR_MS,
    }
}

#[test]
fn candidate_payload_too_large_to_inspect_is_rejected_rather_than_replaced() {
    // Redaction cannot inspect text this long, so it replaces the whole value with one
    // placeholder. Accepting that would store the placeholder as the candidate and
    // classify a payload holding no secret as one that does, both without an error.
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let limit = context_core::redaction::MAX_REDACTABLE_BYTES;

    let mut oversized = candidate("run", "oversized", 0);
    oversized.payload = "x".repeat(limit + 1);
    assert_eq!(
        store.stage_candidate(oversized).unwrap_err(),
        KernelError::InvalidInput
    );

    let mut oversized_kind = candidate("run", "oversized-kind", 0);
    oversized_kind.candidate_kind = "x".repeat(limit + 1);
    assert_eq!(
        store.stage_candidate(oversized_kind).unwrap_err(),
        KernelError::InvalidInput
    );

    // At the limit the payload is stored whole, so the rejections above are a size
    // boundary rather than a placeholder standing in for the candidate.
    let mut at_limit = candidate("run", "at-limit", 0);
    at_limit.payload = "x".repeat(limit);
    let row = store.stage_candidate(at_limit).unwrap();
    assert_eq!(row.payload.len(), limit);
}

fn inspect(root: &std::path::Path) -> Connection {
    Connection::open_with_flags(root.join("kernel.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap()
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap()
}

#[test]
fn first_day_31_sweep_abandons_incomplete_run_without_deleting_it() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .stage_candidate(candidate("run", "candidate", 0))
        .unwrap();
    let now = 31 * DAY_MS;
    let result = store.run_staging_maintenance(now).unwrap();
    assert_eq!(result.abandoned_runs, 1);
    assert_eq!(result.deleted_runs, 0);
    let connection = inspect(directory.path());
    let run: (String, i64) = connection
        .query_row(
            "SELECT terminal_state,terminal_at FROM extraction_runs WHERE extraction_run_id='run'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    let staged_candidate: (String, i64) = connection
        .query_row(
            "SELECT terminal_state,terminal_at FROM candidates WHERE candidate_id='candidate'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(run, ("abandoned".to_string(), now));
    assert_eq!(staged_candidate, run);
}

/// The maintenance leaves the text of a run in the store's files for as long as the run stands. The call that deletes the
/// run owes the truncation, and that call or a later one pays it. So it is for a name that a caller's own commit
/// overwrote. Rejects a truncation that a writer has to ask for.
#[test]
fn a_text_that_is_deleted_or_overwritten_leaves_the_stores_files() {
    const WORD: &str = "lanternquay";
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let holds = |file: &str| {
        let bytes = std::fs::read(directory.path().join(file)).unwrap();
        (bytes.windows(WORD.len())).any(|held| held == WORD.as_bytes())
    };
    let maintain = |now| {
        let deleted = store.run_staging_maintenance(now).unwrap().deleted_runs;
        // One call makes one try, whose wait of 25 ms a loaded machine can miss.
        let until = Instant::now() + Duration::from_secs(60);
        while store.owes_log_truncation() {
            assert!(Instant::now() < until, "the truncation stayed owed");
            store.run_staging_maintenance(now).unwrap();
        }
        let holds = holds("kernel.sqlite") || holds("kernel.sqlite-wal");
        (deleted, holds)
    };
    let ended = now_ms() + 1;
    let mut staged = candidate("run", "candidate", ended - 1);
    staged.payload = WORD.to_owned();
    store.stage_candidate(staged).unwrap();
    store
        .finish_staging_run("run", StagingTerminalState::Completed, ended)
        .unwrap();
    assert_eq!(maintain(ended + STAGING_RETENTION_MS - 1), (0, true));
    assert_eq!(maintain(ended + STAGING_RETENTION_MS), (1, false));

    let named = store.commit(intent("name"), |envelope| {
        envelope.insert_domain(DomainSpec {
            domain_id: "domain".to_string(),
            object_id: "object".to_string(),
            name: WORD.to_string(),
            source_kind: "fixture".to_string(),
            source_id: "source".to_string(),
            source_revision: 1,
            sensitivity: Sensitivity::Sensitive,
        })?;
        Ok(String::new())
    });
    named.unwrap();
    assert_eq!(maintain(ended), (0, true));
    let overwritten = store.commit(intent("overwrite"), |envelope| {
        let object_id = "object".to_string();
        let target = RemediationTarget::CanonicalDomainName { object_id };
        envelope.remediate_text(target, "operator", ended)?;
        Ok(String::new())
    });
    overwritten.unwrap();
    assert_eq!(maintain(ended), (0, false));
}

#[test]
fn open_runs_staging_sweep_after_fencing() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .stage_candidate(candidate("run", "candidate", 0))
        .unwrap();
    drop(store);

    let before = now_ms();
    let reopened = KernelStore::open(directory.path()).unwrap();
    let after = now_ms();
    let connection = inspect(directory.path());
    let facts: (String, i64, i64, String, i64) = connection
        .query_row(
            "SELECT r.terminal_state,r.terminal_at,COUNT(c.candidate_id),
                    MIN(c.terminal_state),MIN(c.terminal_at)
             FROM extraction_runs r JOIN candidates c USING(extraction_run_id)
             WHERE r.extraction_run_id='run'",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(facts.0, "abandoned");
    assert!((before..=after).contains(&facts.1));
    assert_eq!(facts.2, 1);
    assert_eq!(facts.3, "abandoned");
    assert_eq!(facts.4, facts.1);
    drop(reopened);
}

#[test]
fn completed_staging_survives_day_29_and_is_deleted_day_31() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    // Completion is judged against the store clock, so the run lives at the present
    // and every later instant is offset from it.
    let origin = now_ms();
    let terminal_at = origin + TERMINAL_AT;
    store
        .stage_candidate(candidate("run", "candidate", origin))
        .unwrap();
    store
        .finish_staging_run("run", StagingTerminalState::Completed, terminal_at)
        .unwrap();
    assert_eq!(
        store
            .stage_candidate(candidate("run", "late-candidate", origin + 1))
            .unwrap_err(),
        KernelError::Conflict
    );
    // One millisecond short of the cutoff, so a retention window longer or shorter than
    // STAGING_RETENTION_MS fails one of the two assertions.
    assert_eq!(
        store
            .run_staging_maintenance(terminal_at + STAGING_RETENTION_MS - 1)
            .unwrap()
            .deleted_runs,
        0
    );
    assert_eq!(
        inspect(directory.path())
            .query_row("SELECT COUNT(*) FROM extraction_runs", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap(),
        1
    );
    assert_eq!(
        store
            .run_staging_maintenance(terminal_at + STAGING_RETENTION_MS)
            .unwrap()
            .deleted_runs,
        1
    );
    let connection = inspect(directory.path());
    for table in [
        "extraction_runs",
        "candidates",
        "candidate_scores",
        "durable_text_redactions",
    ] {
        assert_eq!(
            connection
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                    row.get::<_, i64>(0)
                })
                .unwrap(),
            0,
            "{table}"
        );
    }
}

#[test]
fn staging_cleanup_preserves_exact_denormalized_admission_facts() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let terminal_at = now_ms() + TERMINAL_AT;
    store
        .stage_candidate(candidate("run", "candidate", now_ms()))
        .unwrap();
    store
        .finish_staging_run("run", StagingTerminalState::Completed, terminal_at)
        .unwrap();
    drop(store);
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "INSERT INTO admission_decisions(
                 admission_decision_id,candidate_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                 outcome,sensitivity_class,policy_revision,reason,decided_at
             ) VALUES ('admission','candidate','fixture','source',7,'normal','tainted',
                       'other','candidate','candidate','accepted','explicit','admit','normal',9,
                       'proof',11)",
            [],
        )
        .unwrap();
    drop(connection);

    // Deletion is caller-driven, so drive it past the retention cutoff rather than relying on open.
    let store = KernelStore::open(directory.path()).unwrap();
    assert_eq!(
        store
            .delete_aged_staging_runs(terminal_at + STAGING_RETENTION_MS)
            .unwrap(),
        1
    );
    let connection = inspect(directory.path());
    let source_facts: (Option<String>, String, String, i64, String, String) = connection
        .query_row(
            "SELECT candidate_id,source_kind,source_id,source_revision,source_class,taint_class
             FROM admission_decisions WHERE admission_decision_id='admission'",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .unwrap();
    let decision_facts: (String, String, String, i64, String, i64) = connection
        .query_row(
            "SELECT maturity,disposition,visibility,policy_revision,reason,decided_at
             FROM admission_decisions WHERE admission_decision_id='admission'",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(
        source_facts,
        (
            None,
            "fixture".to_string(),
            "source".to_string(),
            7,
            "normal".to_string(),
            "tainted".to_string(),
        )
    );
    assert_eq!(
        decision_facts,
        (
            "candidate".to_string(),
            "accepted".to_string(),
            "explicit".to_string(),
            9,
            "proof".to_string(),
            11,
        )
    );
}

#[test]
fn halted_consumer_does_not_block_staging_cleanup_or_lose_unacked_outbox_rows() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("write"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain".to_string(),
                object_id: "object".to_string(),
                name: "name".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "source".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok("written".to_string())
        })
        .unwrap();
    store
        .commit(intent("register"), |envelope| {
            envelope.register_outbox_consumer("halted", 1)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let before = inspect(directory.path())
        .prepare("SELECT outbox_position,commit_seq,payload FROM outbox ORDER BY outbox_position")
        .unwrap()
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Vec<u8>>(2)?,
            ))
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    let origin = now_ms();
    store
        .stage_candidate(candidate("run", "candidate", origin))
        .unwrap();
    store
        .finish_staging_run("run", StagingTerminalState::Completed, origin + TERMINAL_AT)
        .unwrap();
    assert_eq!(
        store
            .run_staging_maintenance(origin + 32 * DAY_MS)
            .unwrap()
            .deleted_runs,
        1
    );

    let connection = inspect(directory.path());
    let after = connection
        .prepare("SELECT outbox_position,commit_seq,payload FROM outbox ORDER BY outbox_position")
        .unwrap()
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, Vec<u8>>(2)?,
            ))
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert_eq!(after, before);
    assert_eq!(
        connection
            .query_row(
                "SELECT checkpoint_commit_seq FROM outbox_consumers WHERE consumer_id='halted'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
}

#[test]
fn remediation_supports_two_live_domains_and_keeps_receipt_as_caller_result() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("insert"), |envelope| {
            for index in 1..=2 {
                envelope.insert_domain(DomainSpec {
                    domain_id: format!("domain-{index}"),
                    object_id: format!("object-{index}"),
                    name: format!("later-discovered-secret-{index}"),
                    source_kind: "fixture".to_string(),
                    source_id: format!("source-{index}"),
                    source_revision: index,
                    sensitivity: Sensitivity::Sensitive,
                })?;
            }
            Ok("inserted".to_string())
        })
        .unwrap();
    let receipt = store
        .commit(intent("remediate"), |envelope| {
            for index in 1..=2 {
                envelope.remediate_text(
                    RemediationTarget::CanonicalDomainName {
                        object_id: format!("object-{index}"),
                    },
                    "operator-1",
                    42,
                )?;
            }
            Ok("remediated".to_string())
        })
        .unwrap();
    assert_eq!(receipt.result, "remediated");

    let connection = inspect(directory.path());
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM domains WHERE name=?1",
                [OPERATOR_REDACTION_PLACEHOLDER],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        2
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM change_event
                 WHERE change_kind='operator_remediation'
                   AND CAST(payload AS TEXT) LIKE '%operator-1%'
                   AND CAST(payload AS TEXT) LIKE '%canonical_domain_name%'
                   AND CAST(payload AS TEXT) LIKE '%target_object_id%'
                   AND CAST(payload AS TEXT) LIKE '%\"remediated_at\":42%'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        2
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT result_payload FROM operation_receipts WHERE operation_key='remediate'",
                [],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .unwrap(),
        b"remediated"
    );
}

const AWS_KEY: &str = "AKIAQ7RSTUVWXYZ23456";

fn secret_candidate(recorded_at: i64) -> StagingCandidateSpec {
    let mut spec = candidate("run", "cand", recorded_at);
    // Ids go through identity() and must be secret-free; the payload is still redacted.
    spec.payload = format!("payload-{AWS_KEY}");
    spec
}

#[test]
fn renew_advances_the_lease_and_never_shortens_it() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let run = "run".to_string();
    // Renewal judges the stored lease by the store clock, so the run is staged
    // at the present rather than at a fixture epoch.
    let origin = now_ms();
    store.stage_candidate(secret_candidate(origin)).unwrap();

    store
        .renew_staging_run(&run, origin + 10, origin + 10 + HOUR_MS)
        .unwrap();
    let connection = inspect(directory.path());
    let leases: (i64, i64, i64, i64) = connection
        .query_row(
            "SELECT r.heartbeat_at,r.lease_expires_at,c.heartbeat_at,c.lease_expires_at
             FROM extraction_runs r JOIN candidates c USING(extraction_run_id)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        leases,
        (
            origin + 10,
            origin + 10 + HOUR_MS,
            origin + 10,
            origin + 10 + HOUR_MS
        )
    );

    // A shorter lease must not pull the expiry back into the sweep's reach.
    store
        .renew_staging_run(&run, origin + 20, origin + 21)
        .unwrap();
    let after: (i64, i64) = connection
        .query_row(
            "SELECT heartbeat_at,lease_expires_at FROM extraction_runs",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(after, (origin + 20, origin + 10 + HOUR_MS));
}

#[test]
fn renew_rejects_an_unknown_run_a_backwards_heartbeat_and_an_expired_lease() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .stage_candidate(candidate("run", "candidate", 100))
        .unwrap();

    assert_eq!(
        store.renew_staging_run("absent", 100, 101).unwrap_err(),
        KernelError::NotFound
    );
    assert_eq!(
        store
            .renew_staging_run("run", 50, 50 + HOUR_MS)
            .unwrap_err(),
        KernelError::Conflict
    );
    assert_eq!(
        store
            .renew_staging_run("run", 2, 2 + HOUR_MS + 1)
            .unwrap_err(),
        KernelError::InvalidInput
    );
    // The stored lease ends at 100 + HOUR_MS, so a heartbeat at that instant is too late.
    assert_eq!(
        store
            .renew_staging_run("run", 100 + HOUR_MS, 100 + HOUR_MS + 1)
            .unwrap_err(),
        KernelError::Conflict
    );
}

#[test]
fn finish_rejects_a_terminal_time_before_the_run_lifecycle() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let origin = now_ms();
    store
        .stage_candidate(candidate("run", "candidate", origin))
        .unwrap();

    // Backdating terminal_at would expire the retention window on a run that just finished.
    assert_eq!(
        store
            .finish_staging_run("run", StagingTerminalState::Completed, origin - 1)
            .unwrap_err(),
        KernelError::InvalidInput
    );
    assert_eq!(
        store
            .finish_staging_run("absent", StagingTerminalState::Completed, origin)
            .unwrap_err(),
        KernelError::NotFound
    );
    store
        .finish_staging_run("run", StagingTerminalState::Failed, origin)
        .unwrap();
    assert_eq!(
        store
            .finish_staging_run("run", StagingTerminalState::Canceled, origin)
            .unwrap_err(),
        KernelError::Conflict
    );
    // The first terminal state stands, and it reaches the run's candidates.
    let states: (String, String) = inspect(directory.path())
        .query_row(
            "SELECT r.terminal_state,c.terminal_state
             FROM extraction_runs r JOIN candidates c USING(extraction_run_id)
             WHERE r.extraction_run_id='run'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(states, ("failed".to_string(), "failed".to_string()));
}

#[test]
fn deleting_aged_runs_removes_their_secret_location_rows() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let origin = now_ms();
    store.stage_candidate(secret_candidate(origin)).unwrap();
    store
        .finish_staging_run("run", StagingTerminalState::Completed, origin)
        .unwrap();

    let connection = inspect(directory.path());
    let staged_redactions = |connection: &Connection| -> i64 {
        connection
            .query_row(
                "SELECT COUNT(*) FROM durable_text_redactions
                 WHERE owner_kind IN ('extraction_run','staging_candidate')",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap()
    };
    assert!(staged_redactions(&connection) > 0);

    assert_eq!(
        store
            .delete_aged_staging_runs(origin + STAGING_RETENTION_MS)
            .unwrap(),
        1
    );
    assert_eq!(staged_redactions(&connection), 0);
    // Nothing is left to delete, so a second pass reports an empty batch.
    assert_eq!(
        store
            .delete_aged_staging_runs(origin + STAGING_RETENTION_MS)
            .unwrap(),
        0
    );
}

#[test]
fn maintenance_rejects_a_negative_clock_reading() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    for error in [
        store.run_staging_maintenance(-1).unwrap_err(),
        store.abandon_expired_staging_runs(-1).unwrap_err(),
        store.delete_aged_staging_runs(-1).unwrap_err(),
    ] {
        assert_eq!(error, KernelError::InvalidInput);
    }
}

#[test]
fn the_operator_placeholder_is_not_an_insertable_domain_name() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let spec = |name: &str, index: i64| DomainSpec {
        domain_id: format!("domain-{index}"),
        object_id: format!("object-{index}"),
        name: name.to_string(),
        source_kind: "fixture".to_string(),
        source_id: format!("source-{index}"),
        source_revision: index,
        sensitivity: Sensitivity::Normal,
    };

    assert_eq!(
        store
            .commit(intent("reserved"), |envelope| {
                envelope.insert_domain(spec(OPERATOR_REDACTION_PLACEHOLDER, 1))?;
                Ok("inserted".to_string())
            })
            .unwrap_err(),
        KernelError::InvalidInput
    );
    // The uniqueness index still binds ordinary names.
    store
        .commit(intent("first"), |envelope| {
            envelope.insert_domain(spec("payments", 1))?;
            Ok("inserted".to_string())
        })
        .unwrap();
    assert!(
        store
            .commit(intent("duplicate"), |envelope| {
                envelope.insert_domain(spec("payments", 2))?;
                Ok("inserted".to_string())
            })
            .is_err()
    );
}

#[test]
fn remediation_reaches_retired_domains_and_repeats_without_failing() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("insert"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain-1".to_string(),
                object_id: "object-1".to_string(),
                name: "later-discovered-secret".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "source-1".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Sensitive,
            })?;
            Ok("inserted".to_string())
        })
        .unwrap();
    store
        .commit(intent("retire"), |envelope| {
            envelope.retire_domain("object-1")?;
            Ok("retired".to_string())
        })
        .unwrap();

    // A retired domain still stores its plaintext name, so remediation has to reach it.
    store
        .commit(intent("remediate"), |envelope| {
            envelope.remediate_text(
                RemediationTarget::CanonicalDomainName {
                    object_id: "object-1".to_string(),
                },
                "operator-1",
                42,
            )?;
            Ok("remediated".to_string())
        })
        .unwrap();
    assert_eq!(
        inspect(directory.path())
            .query_row(
                "SELECT name FROM domains WHERE object_id='object-1'",
                [],
                |row| row.get::<_, String>(0),
            )
            .unwrap(),
        OPERATOR_REDACTION_PLACEHOLDER
    );

    // Repeating the remediation records a second audit entry instead of aborting.
    store
        .commit(intent("remediate-again"), |envelope| {
            envelope.remediate_text(
                RemediationTarget::CanonicalDomainName {
                    object_id: "object-1".to_string(),
                },
                "operator-1",
                43,
            )?;
            Ok("remediated".to_string())
        })
        .unwrap();
    assert_eq!(
        inspect(directory.path())
            .query_row(
                "SELECT COUNT(*) FROM change_event WHERE change_kind='operator_remediation'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        2
    );
}

#[test]
fn remediation_rejects_an_unknown_object_and_a_non_domain_kind() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    assert_eq!(
        store
            .commit(intent("missing"), |envelope| {
                envelope.remediate_text(
                    RemediationTarget::CanonicalDomainName {
                        object_id: "absent".to_string(),
                    },
                    "operator-1",
                    1,
                )?;
                Ok("remediated".to_string())
            })
            .unwrap_err(),
        KernelError::NotFound
    );
    assert_eq!(
        store
            .commit(intent("empty-operator"), |envelope| {
                envelope.remediate_text(
                    RemediationTarget::CanonicalDomainName {
                        object_id: "absent".to_string(),
                    },
                    "   ",
                    1,
                )?;
                Ok("remediated".to_string())
            })
            .unwrap_err(),
        KernelError::InvalidInput
    );
}

#[test]
fn staging_a_candidate_cannot_revive_a_run_whose_lease_expired() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    // Liveness is judged against the store clock, so one run gets a lease that has already
    // lapsed by the time it is reused and the other keeps a lease the clock cannot outrun.
    let origin = now_ms();
    // A lease that lapsed long before the store clock, so reuse cannot race the expiry.
    let mut expired_run = candidate("expired", "expired-a", 0);
    expired_run.lease_expires_at = HOUR_MS;
    store.stage_candidate(expired_run).unwrap();

    let mut live_run = candidate("live", "live-a", origin);
    live_run.lease_expires_at = origin + 60_000;
    store.stage_candidate(live_run).unwrap();

    // The lapsed lease belongs to the sweep now, so its producer cannot add to it.
    assert_eq!(
        store
            .stage_candidate(candidate("expired", "expired-b", 0))
            .unwrap_err(),
        KernelError::Conflict
    );

    // The live lease keeps working.
    let mut live_second = candidate("live", "live-b", origin);
    live_second.lease_expires_at = origin + 60_000;
    store.stage_candidate(live_second).unwrap();

    let connection = inspect(directory.path());
    let candidates_for = |run: &str| -> i64 {
        connection
            .query_row(
                "SELECT COUNT(*) FROM candidates WHERE extraction_run_id=?1",
                [run],
                |row| row.get::<_, i64>(0),
            )
            .unwrap()
    };
    assert_eq!(candidates_for("expired"), 1);
    assert_eq!(candidates_for("live"), 2);
}
#[test]
fn finishing_requires_the_lease_to_still_cover_the_terminal_instant() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let origin = now_ms();
    store
        .stage_candidate(candidate("run", "candidate", origin))
        .unwrap();

    // A far-future terminal_at would sit past every later cutoff and exempt the run and its
    // candidate payloads from deletion for good, so the lease caps it.
    assert_eq!(
        store
            .finish_staging_run("run", StagingTerminalState::Completed, i64::MAX)
            .unwrap_err(),
        KernelError::Conflict
    );
    assert_eq!(
        store
            .finish_staging_run("run", StagingTerminalState::Completed, origin + HOUR_MS)
            .unwrap_err(),
        KernelError::Conflict
    );
    store
        .finish_staging_run("run", StagingTerminalState::Completed, origin + HOUR_MS - 1)
        .unwrap();
    assert_eq!(
        store
            .delete_aged_staging_runs(origin + HOUR_MS - 1 + STAGING_RETENTION_MS)
            .unwrap(),
        1
    );
}

#[test]
fn staging_a_candidate_cannot_reach_back_before_the_run_heartbeat() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let mut first = candidate("run", "first", 200);
    first.lease_expires_at = 250;
    store.stage_candidate(first).unwrap();

    // An out-of-order producer at 150 sits inside the stored lease of 250 but behind the
    // heartbeat of 200, and its own long lease would otherwise extend the run.
    let mut stale = candidate("run", "stale", 150);
    stale.lease_expires_at = 150 + HOUR_MS;
    assert_eq!(
        store.stage_candidate(stale).unwrap_err(),
        KernelError::Conflict
    );
    let connection = inspect(directory.path());
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*) FROM candidates", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT heartbeat_at,lease_expires_at FROM extraction_runs",
                [],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
            )
            .unwrap(),
        (200, 250)
    );
}

#[test]
fn a_lease_that_expires_at_its_own_instant_is_rejected() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let mut zero_length = candidate("run", "candidate", 100);
    zero_length.lease_expires_at = 100;

    // Accepting it would insert a run already expired at its own recorded_at, which every
    // other writer then refuses.
    assert_eq!(
        store.stage_candidate(zero_length).unwrap_err(),
        KernelError::InvalidInput
    );
    assert_eq!(
        inspect(directory.path())
            .query_row("SELECT COUNT(*) FROM extraction_runs", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        store.renew_staging_run("run", 100, 100).unwrap_err(),
        KernelError::InvalidInput
    );
}

#[test]
fn renewals_cannot_walk_a_lease_past_the_store_clock() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let origin = now_ms();
    store
        .stage_candidate(candidate("run", "candidate", origin))
        .unwrap();

    // Heartbeating just under the stored expiry, each renewal pushing the lease
    // another hour out, would carry the run arbitrarily far into the future.
    let future_heartbeat = origin + HOUR_MS - 1;
    assert_eq!(
        store
            .renew_staging_run("run", future_heartbeat, future_heartbeat + HOUR_MS)
            .unwrap_err(),
        KernelError::InvalidInput,
        "a heartbeat an hour ahead of the store clock was accepted"
    );
    let stored: i64 = inspect(directory.path())
        .query_row(
            "SELECT lease_expires_at FROM extraction_runs WHERE extraction_run_id='run'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(stored, origin + HOUR_MS);

    // A heartbeat within the skew bound still renews.
    store
        .renew_staging_run("run", origin + 1, origin + 1 + HOUR_MS)
        .unwrap();
}

#[test]
fn a_renewal_cannot_revive_a_lease_the_store_clock_has_already_expired() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    // The run's lease ended two hours ago by the store clock; the sweep has not
    // run yet, so the row is still live.
    let origin = now_ms() - 3 * HOUR_MS;
    store
        .stage_candidate(candidate("run", "candidate", origin))
        .unwrap();
    let stored_expiry = origin + HOUR_MS;

    // A caller whose clock reads just inside the stored expiry asks for another
    // hour. Judged by its own clock the lease is live; judged by the store's it
    // is not, and the store's clock is the one the sweep and staging use.
    assert_eq!(
        store
            .renew_staging_run("run", stored_expiry - 1, stored_expiry - 1 + HOUR_MS)
            .unwrap_err(),
        KernelError::Conflict
    );
    let after: i64 = inspect(directory.path())
        .query_row(
            "SELECT lease_expires_at FROM extraction_runs WHERE extraction_run_id='run'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(after, stored_expiry, "the refused renewal moved the lease");
    // Staging into the run agrees that it is dead.
    assert_eq!(
        store
            .stage_candidate(candidate("run", "late", stored_expiry - 1))
            .unwrap_err(),
        KernelError::Conflict
    );
}

#[test]
fn a_run_cannot_be_completed_once_the_store_clock_has_expired_its_lease() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    // The lease ended two hours ago by the store clock; the sweep has not run.
    let origin = now_ms() - 3 * HOUR_MS;
    store
        .stage_candidate(candidate("run", "candidate", origin))
        .unwrap();

    // A completion dated inside the lease is refused all the same: judged by the
    // store clock the run is already dead, and completing it would make its
    // candidates admissible without the lease that was supposed to bound them.
    assert_eq!(
        store
            .finish_staging_run("run", StagingTerminalState::Completed, origin + HOUR_MS - 1)
            .unwrap_err(),
        KernelError::Conflict
    );
    let terminal: Option<String> = inspect(directory.path())
        .query_row(
            "SELECT terminal_state FROM extraction_runs WHERE extraction_run_id='run'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        terminal, None,
        "the refused completion left a terminal state"
    );
    // The sweep is what ends it.
    assert_eq!(store.abandon_expired_staging_runs(now_ms()).unwrap(), 1);
}

#[test]
fn staging_into_a_live_run_extends_the_candidates_already_in_it() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    // The first candidate was staged half an hour ago; the second arrives now
    // with a fresh hour-long lease. The run's lease moves out with it, and so
    // must the first candidate's: otherwise the first lapses while the run
    // lives on, and a later completion would mark it completed and admissible
    // again.
    let now = now_ms();
    let origin = now - HOUR_MS / 2;
    store
        .stage_candidate(candidate("run", "first", origin))
        .unwrap();
    store
        .stage_candidate(candidate("run", "second", now))
        .unwrap();
    let leases: Vec<(String, i64, i64)> = inspect(directory.path())
        .prepare(
            "SELECT candidate_id,heartbeat_at,lease_expires_at FROM candidates
             ORDER BY candidate_id",
        )
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    let extended = now + HOUR_MS;
    assert_eq!(
        leases,
        vec![
            ("first".to_string(), now, extended),
            ("second".to_string(), now, extended),
        ]
    );
    let run: (i64, i64) = inspect(directory.path())
        .query_row(
            "SELECT heartbeat_at,lease_expires_at FROM extraction_runs WHERE extraction_run_id='run'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(run, (now, extended));
}
