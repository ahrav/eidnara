//! What ends the rows of the five Kernel families that the memory store's registry names, shown by
//! runs (outside seat h143). The memory store's `src/tests/row_ends.rs` holds the other twenty.
//!
//! Run it with `cargo test -p kernel --locked --test row_ends -- --nocapture --test-threads=1`.

#![cfg(feature = "test-support")]

use std::collections::BTreeMap;
use std::path::Path;

use kernel::{
    CommitIntent, DomainSpec, KernelStore, STAGING_RETENTION_MS, Sensitivity, StagingCandidateSpec,
};
use rusqlite::{Connection, OpenFlags};

/// Stands in every text the run hands the store, and in no identifier.
const WORD: &str = "quillfeather9041";

fn now_ms() -> i64 {
    let elapsed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    i64::try_from(elapsed.as_millis()).unwrap()
}

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "row-ends".to_string(),
        operation_key: key.to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "run".to_string(),
    }
}

/// Rows and rows that hold the word in any column, for each table that has a row.
fn census(root: &Path) -> BTreeMap<String, (i64, i64)> {
    let conn =
        Connection::open_with_flags(root.join("kernel.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    let tables: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let mut census = BTreeMap::new();
    for table in tables {
        let columns: Vec<String> = conn
            .prepare("SELECT name FROM pragma_table_info(?1)")
            .unwrap()
            .query_map([&table], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let holds: Vec<String> = columns
            .iter()
            .map(|column| {
                format!(
                    "COALESCE(instr(CAST(\"{column}\" AS BLOB), CAST('{WORD}' AS BLOB)), 0) > 0"
                )
            })
            .collect();
        let count = |filter: &str| -> i64 {
            conn.query_row(
                &format!("SELECT COUNT(*) FROM \"{table}\" WHERE {filter}"),
                [],
                |row| row.get(0),
            )
            .unwrap()
        };
        let rows = count("1");
        if rows > 0 {
            let with_word = count(&holds.join(" OR "));
            census.insert(table.clone(), (rows, with_word));
        }
    }
    census
}

fn show(when: &str, root: &Path, tables: &[&str]) {
    let census = census(root);
    let line: Vec<String> = tables
        .iter()
        .map(|table| {
            let (rows, word) = census.get(*table).copied().unwrap_or((0, 0));
            format!("{table} {rows}/{word}")
        })
        .collect();
    println!("KERNEL {when}: {}", line.join(", "));
}

/// A commit that creates a domain whose name holds the word, then each end the registry's Kernel
/// families can name: the retirement of the object (a mark), the acknowledgement and the prune
/// of the outbox, the consumer's deregistration, and a delete that goes past the store's own
/// calls.
#[test]
fn row_ends_of_a_commit() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let store = KernelStore::open(root).unwrap();
    let tables = [
        "commit_log",
        "change_event",
        "outbox",
        "operation_receipts",
        "object_registry",
        "domains",
        "outbox_consumers",
    ];
    let now = now_ms();
    store
        .commit(intent("register"), |envelope| {
            envelope.register_outbox_consumer("search", now)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let written = store
        .commit(intent("write"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain-h143".to_string(),
                object_id: "object-h143".to_string(),
                name: format!("{WORD} name"),
                source_kind: "fixture".to_string(),
                source_id: "source-h143".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(format!("{WORD} result"))
        })
        .unwrap()
        .commit_seq;
    show("written", root, &tables);

    let retired = store
        .commit(intent("retire"), |envelope| {
            envelope.retire_domain("object-h143")?;
            Ok("retired".to_string())
        })
        .unwrap()
        .commit_seq;
    show("behind the object's retirement", root, &tables);
    let bytes = |table: &str| -> i64 {
        Connection::open_with_flags(root.join("kernel.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap()
            .query_row(
                &format!("SELECT COALESCE(SUM(LENGTH(payload)), 0) FROM {table}"),
                [],
                |row| row.get(0),
            )
            .unwrap()
    };
    println!(
        "KERNEL payload bytes behind three commits: change_event {}, outbox {}",
        bytes("change_event"),
        bytes("outbox")
    );

    store.acknowledge_outbox("search", retired, now).unwrap();
    let pruned = store.prune_outbox().unwrap();
    println!(
        "KERNEL prune_outbox at horizon {} deleted {}",
        pruned.horizon, pruned.deleted
    );
    show("behind acknowledge_outbox and prune_outbox", root, &tables);

    store
        .commit(intent("deregister"), |envelope| {
            envelope.deregister_outbox_consumer("search", now)?;
            Ok("deregistered".to_string())
        })
        .unwrap();
    show("behind deregister_outbox_consumer", root, &tables);

    drop(store);
    let raw = Connection::open(root.join("kernel.sqlite")).unwrap();
    for table in ["commit_log", "change_event", "operation_receipts"] {
        let refused = raw
            .execute(
                &format!("DELETE FROM {table} WHERE commit_seq = ?1"),
                [written],
            )
            .unwrap_err();
        println!("KERNEL a delete from {table} past the store's calls: {refused}");
    }
    show("behind the three refused deletes", root, &tables);
}

/// A staged candidate whose payload holds the word: its run's lease runs out, the sweep abandons
/// the run, and the deleter takes it once it is 30 days terminal.
#[test]
fn row_ends_of_a_staged_candidate() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let store = KernelStore::open(root).unwrap();
    let tables = ["extraction_runs", "candidates"];
    let now = now_ms();
    store
        .stage_candidate(StagingCandidateSpec {
            extraction_run_id: "run-h143".to_string(),
            candidate_id: "candidate-h143".to_string(),
            extractor: "fixture".to_string(),
            source_kind: "tool".to_string(),
            source_id: "source-h143".to_string(),
            source_revision: 1,
            candidate_kind: "observation".to_string(),
            payload: format!("{WORD} staged payload"),
            provenance: None,
            recorded_at: now,
            lease_expires_at: now + 1_000,
        })
        .unwrap();
    show("staged", root, &tables);
    let deleted = store
        .delete_aged_staging_runs(now + STAGING_RETENTION_MS)
        .unwrap();
    println!("KERNEL delete_aged_staging_runs, 30 days on and the run not terminal: {deleted}");
    show("behind that", root, &tables);
    let abandoned = store.abandon_expired_staging_runs(now + 2_000).unwrap();
    println!("KERNEL abandon_expired_staging_runs behind the lease: {abandoned}");
    let early = store
        .delete_aged_staging_runs(now + STAGING_RETENTION_MS)
        .unwrap();
    println!("KERNEL delete_aged_staging_runs, less than 30 days behind the abandonment: {early}");
    let deleted = store
        .delete_aged_staging_runs(now + 2_000 + STAGING_RETENTION_MS)
        .unwrap();
    println!("KERNEL delete_aged_staging_runs, 30 days behind the abandonment: {deleted}");
    show("behind that", root, &tables);
}

/// The rows an alignment projection reads, written as `kernel_envelope.rs` writes them for its
/// own test of the replace: the store's calls for a decision and an observation need an admitted
/// scope, which is not this run's matter.
fn seed_projection_inputs(root: &Path) {
    let mut connection = Connection::open(root.join("kernel.sqlite")).unwrap();
    kernel::schema::apply_kernel_connection_profile(&mut connection, 5_000).unwrap();
    kernel::schema::apply_kernel_schema(&mut connection, "0123456789abcdef0123456789abcdef", 1)
        .unwrap();
    let transaction = connection.transaction().unwrap();
    transaction
        .execute(
            "INSERT INTO commit_log(
                 transaction_id,writer_epoch,producer,operation_key,request_digest,
                 recorded_at,actor,cause
             ) VALUES ('seed',1,'fixture','seed',?1,1,'test','projection fixture')",
            ["0".repeat(64)],
        )
        .unwrap();
    let commit_seq = transaction.last_insert_rowid();
    transaction
        .execute(
            "INSERT INTO domains(domain_id,object_id,name,created_commit_seq,sensitivity_class)
             VALUES ('domain','domain-object','fixture',?1,'normal')",
            [commit_seq],
        )
        .unwrap();
    for (object_id, object_kind, source_id) in [
        ("domain-object", "domain", "domain"),
        ("decision-object", "decision", "decision"),
        ("observation-object", "observation", "observation"),
    ] {
        transaction
            .execute(
                "INSERT INTO object_registry(
                     object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                     created_commit_seq,sensitivity_class
                 ) VALUES (?1,?2,'domain','fixture',?3,1,?4,'normal')",
                (object_id, object_kind, source_id, commit_seq),
            )
            .unwrap();
    }
    transaction
        .execute(
            "INSERT INTO decisions(
                 decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                 sensitivity_class
             ) VALUES ('decision','decision-object','fixture',X'01',?1,'normal')",
            [commit_seq],
        )
        .unwrap();
    transaction
        .execute(
            "INSERT INTO observations(
                 observation_id,object_id,observation_kind,observation_payload,observed_at,
                 created_commit_seq,sensitivity_class
             ) VALUES ('observation','observation-object','fixture',X'01',1,?1,'normal')",
            [commit_seq],
        )
        .unwrap();
    transaction.commit().unwrap();
}

/// A projection row whose payload holds the word, then the next full replace, then an empty
/// rebuild.
#[test]
fn row_ends_of_an_alignment_projection() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    seed_projection_inputs(root);
    let store = KernelStore::open(root).unwrap();
    let tables = ["alignment_projection", "alignment_projection_state"];
    let spec = |payload: String| kernel::AlignmentProjectionSpec {
        decision_id: "decision".to_string(),
        observation_id: "observation".to_string(),
        alignment_kind: "intended".to_string(),
        alignment_payload: Some(payload),
        built_through_commit_seq: 1,
    };
    store
        .replace_alignment_projection(&[spec(format!("{WORD} first projection"))])
        .unwrap();
    show("projected", root, &tables);
    store
        .replace_alignment_projection(&[spec("second projection".to_string())])
        .unwrap();
    show("behind the next full replace", root, &tables);
    store.clear_alignment_projection(1).unwrap();
    show("behind an empty rebuild", root, &tables);
}

/// A consumer that an operator abandons, with the word in the reason.
#[test]
fn row_ends_of_an_abandoned_consumer() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let store = KernelStore::open(root).unwrap();
    let tables = ["outbox_consumers", "consumer_abandonments"];
    let now = now_ms();
    store
        .commit(intent("register"), |envelope| {
            envelope.register_outbox_consumer("search", now)?;
            Ok("registered".to_string())
        })
        .unwrap();
    store
        .commit(intent("abandon"), |envelope| {
            envelope.abandon_outbox_consumer(
                "search",
                kernel::ConsumerAbandonment {
                    operator_id: "operator-h143".to_string(),
                    reason: format!("{WORD} reason"),
                    abandoned_at: now,
                    barrier_id: None,
                },
            )?;
            Ok("abandoned".to_string())
        })
        .unwrap();
    show("abandoned", root, &tables);
    store
        .commit(intent("register-again"), |envelope| {
            envelope.register_outbox_consumer("search", now)?;
            Ok("registered".to_string())
        })
        .map(|_| ())
        .unwrap_or_else(|error| {
            println!("KERNEL registering the abandoned consumer again: {error:?}")
        });
    show("behind a second registration of its name", root, &tables);
}
