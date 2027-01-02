#![cfg(unix)]
//! A pooled connection that met wrong bytes once is replaced once (W1 to W4 of MD2), whichever read of a pooled
//! reader met them (WR1 of MD4).
//!
//! The fault is the outside seat's: a store closed while another opener reads leaves its log as it is, so a store
//! opened again over it holds none of the log's pages in its pooled readers; zeros are then written over the log's frames
//! on disk, and the log is written back byte for byte. A connection that read a page of zeros keeps it after the
//! log is whole again, until the store changes or the page leaves its cache. Each test first asserts that the use
//! inside the fault failed, so a run in which no use met the zeros fails.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use kernel::applicability::{
    AppendOutcome, ApplicabilityCandidate, ApplicabilityEngine, CheckSpec, EvalBudget,
    ObjectApplicabilitySpec, RepairIntent, commit_read_repair, snapshot_checkout,
};
use kernel::{
    ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest, ArtifactDestination,
    ArtifactError, ArtifactErrorKind, ArtifactHandle, ArtifactIngestRequest, CommitIntent,
    DependentObservationQuery, DomainSpec, KernelError, KernelStore, ObservationDependencySpec,
    ObservationPayload, ObservationSpec, ProviderEgress, QueryContext, ScopeMatchContext,
    Sensitivity,
};
use rusqlite::Connection;

#[path = "support/retained_log.rs"]
mod retained_log;

/// The domains the store holds before its cold start.
const RECORDS: i64 = 24;

/// The bytes at the head of a SQLite log that hold no page: its header.
const LOG_HEADER_BYTES: usize = 32;

/// Past the kernel's interval between two replacements of one slot, a working value of one second.
const PAST_THE_INTERVAL: Duration = Duration::from_millis(1_100);

/// The pooled readers a store holds (`READ_POOL_SIZE` in `crates/kernel/src/open.rs`), so that a use inside the
/// fault meets each of them; [`Cold::start`] checks the store holds as many.
const POOLED_READERS: usize = 2;

/// The bytes of the database file each pooled reader memory-maps (`READER_MMAP_BYTES` in the same file).
const READER_MMAP_BYTES: i64 = 0x4_0000_0000;

/// The writer's profile at the store's open, as `writer_profile_for_test` reads it: foreign keys on, no trusted
/// schema, recursive triggers on, a busy wait of 5 s, full synchronous (2), secure delete on.
const WRITER_PROFILE: [i64; 6] = [1, 0, 1, 5_000, 2, 1];

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "wrong-bytes-once".to_string(),
        operation_key: key.to_string(),
        request_digest: "c".repeat(64),
        actor: "test".to_string(),
        cause: "wrong-bytes-once".to_string(),
    }
}

fn insert_domain(store: &KernelStore, index: i64) -> Result<(), KernelError> {
    commit_domain(store, None, &format!("domain-{index}"), index)
}

/// Commits the domain of `index` under `key`, through the bounded hand-out of the writer where `budget` is given.
fn commit_domain(
    store: &KernelStore,
    budget: Option<&EvalBudget>,
    key: &str,
    index: i64,
) -> Result<(), KernelError> {
    let insert = |envelope: &mut kernel::Envelope<'_>| {
        envelope.insert_domain(DomainSpec {
            domain_id: format!("domain-{index}"),
            object_id: format!("object-{index}"),
            name: format!("name-{index}"),
            source_kind: "fixture".to_string(),
            source_id: format!("source-{index}"),
            source_revision: index,
            sensitivity: Sensitivity::Normal,
        })?;
        Ok(String::new())
    };
    let receipt = match budget {
        Some(budget) => store.commit_within_budget(budget, intent(key), insert),
        None => store.commit(intent(key), insert),
    };
    receipt.map(|_| ())
}

fn objects() -> Vec<String> {
    (0..RECORDS)
        .map(|index| format!("object-{index}"))
        .collect()
}

/// A budget with a deadline, so that the bounded hand-outs take the reader or the writer.
fn budget() -> EvalBudget {
    EvalBudget::new(
        Some(Instant::now() + Duration::from_secs(5)),
        Arc::new(AtomicBool::new(false)),
    )
}

/// A store opened again over a log of [`RECORDS`] commits, none of whose pages stand in its pooled readers. The
/// store's root is `store` below `parent`, so that a test can put another directory in its place.
struct Cold {
    store: KernelStore,
    log: PathBuf,
    parent: tempfile::TempDir,
}

impl Cold {
    fn start() -> Self {
        let parent = tempfile::tempdir().unwrap();
        let root = parent.path().join("store");
        let written = KernelStore::open(&root).unwrap();
        for index in 0..RECORDS {
            insert_domain(&written, index).unwrap();
        }
        let reader = retained_log::reader_across_a_close(written.db_path_for_test());
        drop(written);
        drop(reader);
        let store = KernelStore::open(&root).unwrap();
        assert_eq!(store.reader_mmap_sizes_for_test().len(), POOLED_READERS);
        let mut log = store.db_path_for_test().as_os_str().to_owned();
        log.push("-wal");
        Self {
            store,
            log: log.into(),
            parent,
        }
    }

    /// Writes zeros over the log's frames and returns the log as it was, to be written back.
    fn zeros(&self) -> Vec<u8> {
        let whole = std::fs::read(&self.log).unwrap();
        assert!(
            whole.len() > LOG_HEADER_BYTES,
            "the log holds the records' pages"
        );
        overwrite(
            &self.log,
            LOG_HEADER_BYTES,
            &vec![0; whole.len() - LOG_HEADER_BYTES],
        );
        whole
    }

    /// The root pages of the schema's entries whose `column` is `table`: `name` gives the table's own page alone, and
    /// `tbl_name` the pages of its indexes too.
    fn root_pages(&self, column: &str, table: &str) -> Vec<u32> {
        let connection = Connection::open(self.store.db_path_for_test()).unwrap();
        let sql =
            format!("SELECT rootpage FROM sqlite_schema WHERE {column}='{table}' AND rootpage>0");
        let mut statement = connection.prepare(&sql).unwrap();
        let pages = statement.query_map([], |row| row.get(0)).unwrap();
        pages.collect::<rusqlite::Result<_>>().unwrap()
    }

    /// Writes zeros over the log's frames of `pages` alone and returns the log as it was, to be written back.
    fn zeros_over_pages(&self, pages: &[u32]) -> Vec<u8> {
        let whole = std::fs::read(&self.log).unwrap();
        let number = |at: usize| u32::from_be_bytes(whole[at..at + 4].try_into().unwrap());
        // The log's header holds the page size at byte 8; a frame is 24 bytes, the page's number first, and its page.
        let page = number(8) as usize;
        let mut frames: Vec<_> = (LOG_HEADER_BYTES..whole.len()).step_by(24 + page).collect();
        frames.retain(|&frame| pages.contains(&number(frame)));
        assert!(!frames.is_empty(), "the log holds no frame of {pages:?}");
        let mut zeroed = whole.clone();
        for frame in frames {
            zeroed[frame + 24..][..page].fill(0);
        }
        overwrite(&self.log, 0, &zeroed);
        whole
    }

    /// Writes `whole` back over the log; the store must not have written to it during the fault.
    fn whole_again(&self, whole: &[u8]) {
        assert_eq!(
            std::fs::read(&self.log).unwrap().len(),
            whole.len(),
            "the store wrote to its log during the fault, so the test shows nothing"
        );
        overwrite(&self.log, 0, whole);
        assert!(std::fs::read(&self.log).unwrap() == whole);
    }

    /// The bytes of the database and of its log.
    fn family(&self) -> Vec<Vec<u8>> {
        [self.store.db_path_for_test(), self.log.as_path()]
            .into_iter()
            .map(|path| std::fs::read(path).unwrap())
            .collect()
    }

    /// The bytes of every file of the store's lease directory, by name.
    fn leases(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let directory = self
            .store
            .db_path_for_test()
            .parent()
            .unwrap()
            .join("leases");
        let mut files: Vec<_> = std::fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_file())
            .map(|path| {
                let bytes = std::fs::read(&path).unwrap();
                (path, bytes)
            })
            .collect();
        assert!(!files.is_empty(), "the store holds a lease");
        files.sort();
        files
    }

    /// The durable writer epoch, read on a connection of the test's own.
    fn durable_epoch(&self) -> u64 {
        let connection = Connection::open(self.store.db_path_for_test()).unwrap();
        let epoch: i64 = connection
            .query_row(
                "SELECT writer_epoch FROM writer_fence WHERE id=0",
                [],
                |row| row.get(0),
            )
            .unwrap();
        u64::try_from(epoch).unwrap()
    }

    /// Moves the durable writer epoch by `step` on a connection of the test's own, as another writer would.
    fn move_durable_epoch(&self, step: i64) {
        let connection = Connection::open(self.store.db_path_for_test()).unwrap();
        connection.busy_timeout(Duration::from_secs(5)).unwrap();
        connection
            .execute(
                "UPDATE writer_fence SET writer_epoch=writer_epoch+?1 WHERE id=0",
                [step],
            )
            .unwrap();
    }
}

/// Writes `bytes` over `file` from `offset` on, in place: the file keeps its length and its identity.
fn overwrite(file: &Path, offset: usize, bytes: &[u8]) {
    use std::io::{Seek as _, SeekFrom, Write as _};
    let mut handle = std::fs::OpenOptions::new().write(true).open(file).unwrap();
    handle
        .seek(SeekFrom::Start(u64::try_from(offset).unwrap()))
        .unwrap();
    handle.write_all(bytes).unwrap();
    handle.sync_all().unwrap();
}

/// One use of one of the pool's hand-outs, and how many slots that hand-out serves.
struct Use {
    name: &'static str,
    slots: usize,
    run: fn(&KernelStore, i64) -> Result<(), KernelError>,
}

const PLAIN_READER: Use = Use {
    name: "the plain reader",
    slots: POOLED_READERS,
    run: |store, _| store.object_states(&objects()).map(|_| ()),
};

/// The facts the daemon's health sampler reads, whose first statement reads the commit log.
const FACTS: Use = Use {
    name: "the facts of the health sampler",
    slots: POOLED_READERS,
    run: |store, _| store.facts(0).map(|_| ()),
};

/// The bounded reader of `kernel.read`'s gate, which reads the tip and the outbox's lag; inside the fault the use
/// stops at the tip.
const GATE_READER: Use = Use {
    name: "the bounded reader of the read's gate",
    slots: POOLED_READERS,
    run: |store, _| {
        let budget = budget();
        store.snapshot_tip_within_budget(&budget)?;
        store
            .outbox_lag_excluding_within_budget(0, &[], &budget)
            .map(|_| ())
    },
};

/// The bounded preview `kernel.chain` reads its chains through.
const CHAIN_PREVIEW: Use = Use {
    name: "the bounded preview of the chain route",
    slots: POOLED_READERS,
    run: |store, _| {
        store
            .preview_within_budget(&budget(), |preview| {
                for object in objects() {
                    preview.object_state(&object)?;
                }
                Ok(())
            })
            .map(|_| ())
    },
};

/// A commit, whose `index` names a domain of its own.
const WRITER: Use = Use {
    name: "the writer",
    slots: 1,
    run: |store, index| insert_domain(store, RECORDS + index),
};

/// A commit under a budget, which takes the writer through its bounded hand-out.
const BOUNDED_WRITER: Use = Use {
    name: "the bounded writer",
    slots: 1,
    run: |store, index| {
        let index = RECORDS + index;
        commit_domain(store, Some(&budget()), &format!("domain-{index}"), index)
    },
};

/// W1: a use of `kind` inside the fault fails on each of its slots, as a use of an unavailable store fails, and with
/// the log whole again the next use on each slot, with no other call between, succeeds.
fn serves_again_behind_one_use_over_wrong_bytes(kind: &Use) {
    let cold = Cold::start();
    let whole = cold.zeros();
    for slot in 0..kind.slots {
        let inside = (kind.run)(&cold.store, i64::try_from(slot).unwrap());
        assert_eq!(
            inside,
            Err(KernelError::Io),
            "{} over a log of zeros answered other than an unavailable store, or met none of them",
            kind.name
        );
    }
    cold.whole_again(&whole);
    for slot in 0..kind.slots {
        let behind = (kind.run)(&cold.store, i64::try_from(kind.slots + slot).unwrap());
        assert_eq!(behind, Ok(()), "{} over the whole log", kind.name);
    }
    assert_eq!(
        cold.store.reader_mmap_sizes_for_test(),
        vec![READER_MMAP_BYTES; POOLED_READERS],
        "a replaced reader lost the pool's settings"
    );
    assert_eq!(
        cold.store.writer_profile_for_test(),
        WRITER_PROFILE,
        "a replaced writer lost the profile of the store's open"
    );
}

#[test]
fn the_plain_reader_serves_again_behind_one_use_over_wrong_bytes() {
    serves_again_behind_one_use_over_wrong_bytes(&PLAIN_READER);
}

#[test]
fn the_health_samplers_facts_serve_again_behind_one_use_over_wrong_bytes() {
    serves_again_behind_one_use_over_wrong_bytes(&FACTS);
}

#[test]
fn the_gates_bounded_reader_serves_again_behind_one_use_over_wrong_bytes() {
    serves_again_behind_one_use_over_wrong_bytes(&GATE_READER);
}

#[test]
fn the_chain_routes_preview_serves_again_behind_one_use_over_wrong_bytes() {
    serves_again_behind_one_use_over_wrong_bytes(&CHAIN_PREVIEW);
}

#[test]
fn the_writer_serves_again_behind_one_use_over_wrong_bytes() {
    serves_again_behind_one_use_over_wrong_bytes(&WRITER);
}

/// W1 across the hand-outs: a bounded read that met the zeros on one reader marks that reader's own slot, so the
/// plain reads behind it, one on each reader, serve and replace that reader alone.
#[test]
fn the_plain_reader_serves_again_behind_a_bounded_read_over_wrong_bytes() {
    let cold = Cold::start();
    let whole = cold.zeros();
    assert_eq!((GATE_READER.run)(&cold.store, 0), Err(KernelError::Io));
    cold.whole_again(&whole);
    for reader in 0..POOLED_READERS {
        let behind = (PLAIN_READER.run)(&cold.store, 0);
        assert_eq!(behind, Ok(()), "plain read {reader} over the whole log");
    }
    assert_eq!(cold.store.reader_replacements_for_test(), (1, 1));
}

/// A decision of the first domain, object `decided`.
fn decision() -> kernel::DecisionSpec {
    kernel::DecisionSpec {
        decision_id: "decision".to_string(),
        object_id: "decided".to_string(),
        domain_id: "domain-0".to_string(),
        proposition_id: None,
        scope_id: None,
        anchor_id: None,
        evidence_id: None,
        decision_kind: "architecture".to_string(),
        payload: kernel::DecisionPayload {
            summary: "a decision".to_string(),
            rationale: "its table's page stands in the log".to_string(),
        },
        source_kind: "fixture".to_string(),
        source_id: "decision".to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

/// W1 where the commit log reads: zeros over the frames of the decisions table's page alone fail a payload-size
/// read on each reader, and with the log whole again the next on each reader is served, on a replaced reader.
#[test]
fn the_payload_size_read_serves_again_behind_wrong_bytes_in_the_decisions_table_alone() {
    let cold = Cold::start();
    let decided =
        |e: &mut kernel::Envelope<'_>| e.insert_decision(decision()).map(|_| String::new());
    let tip = cold.store.commit(intent("decision"), decided).unwrap();
    let (store, ids) = (&cold.store, ["decided".to_string()]);
    let sizes = || store.decision_payload_sizes_as_of(&ids, tip.commit_seq);
    let whole = cold.zeros_over_pages(&cold.root_pages("name", "decisions"));
    for reader in 0..POOLED_READERS {
        assert_eq!(sizes(), Err(KernelError::Io), "reader {reader}, zeros");
    }
    cold.whole_again(&whole);
    for reader in 0..POOLED_READERS {
        assert_eq!(sizes().map(|sizes| sizes.len()), Ok(1), "reader {reader}");
    }
    let replaced = (POOLED_READERS, POOLED_READERS);
    assert_eq!(store.reader_replacements_for_test(), replaced);
}

/// Where a row of [`READS`] writes its zeros.
enum Plant {
    /// Every frame of the log: a reader's first statement meets them.
    WholeLog,
    /// The root pages of one table and of its indexes: the first step that reads the table meets them, behind what
    /// the read was served before it.
    Table(&'static str),
    /// The root page of one table alone: a statement that an index of the table answers is served first.
    TableAlone(&'static str),
    /// Page 1, which a reader's first prepare reads the schema from.
    FirstPage,
}

/// One public read of a pooled reader whose engine error the kernel answers without its class. `run` answers
/// whether the answer is one the seeded store gives: the record the read names where it names one.
struct Read {
    name: &'static str,
    plant: Plant,
    run: fn(&KernelStore, &Seeded) -> Result<bool, KernelError>,
}

/// What the reads of [`READS`] name: the store holds a decision that an observation implements, an artifact, an outbox
/// consumer, and a purged artifact whose barrier waits on that consumer.
struct Seeded {
    kept: ArtifactHandle,
    purged: String,
    barrier: String,
    tip: i64,
}

const KEPT_BYTES: &[u8] = b"kept";

fn seed(store: &KernelStore) -> Seeded {
    let artifact = |key: &str, payload: &[u8]| ArtifactIngestRequest {
        intent: intent(key),
        payload: payload.to_vec(),
        evidence_id: format!("evidence-{key}"),
        object_id: format!("evidence-object-{key}"),
        object_kind: "evidence".to_string(),
        domain_id: "domain-0".to_string(),
        source_kind: "fixture".to_string(),
        source_id: key.to_string(),
        source_revision: 1,
        media_type: "text/plain".to_string(),
        retention_class: "canonical".to_string(),
        retain_until: None,
        asserted_sensitivity: Sensitivity::Normal,
        provider_egress: ProviderEgress::RemoteAllowed,
        provenance: None,
    };
    let kept = store.ingest_artifact(artifact("kept", KEPT_BYTES)).unwrap();
    let purged = store.ingest_artifact(artifact("purged", b"purged"));
    let purge = ArtifactDeletionRequest {
        intent: intent("purge"),
        identity: ArtifactDeletionIdentity::Digest(purged.unwrap().digest),
        kind: ArtifactDeletionKind::Purge,
        operator_id: Some("operator".to_string()),
        target_locator: Some("fixture://purged".to_string()),
        reason: Some("a tombstone".to_string()),
        deleted_at: 1,
    };
    let consumer = |envelope: &mut kernel::Envelope<'_>| {
        envelope.register_outbox_consumer("consumer", 1)?;
        Ok(String::new())
    };
    store.commit(intent("consumer"), consumer).unwrap();
    let purge = store.delete_artifact(purge).unwrap();
    let observation = ObservationSpec {
        observation_id: "observation".to_string(),
        object_id: "observed".to_string(),
        domain_id: "domain-0".to_string(),
        proposition_id: None,
        scope_id: None,
        anchor_id: None,
        evidence_id: None,
        observation_kind: "implementation".to_string(),
        payload: ObservationPayload {
            summary: "an observation".to_string(),
            classification: "implemented".to_string(),
            detail: None,
        },
        observed_at: 1,
        dependencies: vec![ObservationDependencySpec {
            dependency_object_id: "decided".to_string(),
            dependency_kind: "implements".to_string(),
            dependency_payload: None,
        }],
        source_kind: "fixture".to_string(),
        source_id: "observation".to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    };
    let records = |envelope: &mut kernel::Envelope<'_>| {
        envelope.insert_decision(decision())?;
        envelope.insert_observation(observation)?;
        Ok(String::new())
    };
    Seeded {
        kept,
        purged: purge.digest,
        barrier: purge.barrier_id,
        tip: store.commit(intent("records"), records).unwrap().commit_seq,
    }
}

/// An artifact read's answer in the terms of the table: an unavailable reference, which each of them answers for an
/// engine error, stands as `Io`, and an error of another kind as `Fault`, which no row expects.
fn artifact(read: Result<bool, ArtifactError>) -> Result<bool, KernelError> {
    read.map_err(|error| match error.kind() {
        ArtifactErrorKind::ReferenceUnavailable => KernelError::Io,
        other => {
            eprintln!("an artifact read answered {other:?}");
            KernelError::Fault
        }
    })
}

fn artifact_read(store: &KernelStore, seeded: &Seeded) -> Result<bool, KernelError> {
    let bytes = store.read_artifact(&seeded.kept);
    artifact(bytes.map(|bytes| bytes == KEPT_BYTES))
}

fn barrier(store: &KernelStore, seeded: &Seeded) -> Result<bool, KernelError> {
    let barrier = store.deletion_barrier(&seeded.barrier)?;
    Ok(barrier.digest == seeded.purged && barrier.consumers.len() == 1)
}

fn preview(
    store: &KernelStore,
    read: impl FnOnce(&mut kernel::Preview<'_>) -> Result<bool, KernelError>,
) -> Result<bool, KernelError> {
    let deadline = Instant::now() + Duration::from_secs(5);
    store.preview(deadline, read).map(|(_, held)| held)
}

/// The facts of the health sampler, whose first statement, over the commit log, maps its error with its class.
fn facts(store: &KernelStore, _: &Seeded) -> Result<bool, KernelError> {
    store
        .facts(1)
        .map(|facts| facts.outbox_lag.consumer_count == 1)
}

fn alignment(store: &KernelStore, seeded: &Seeded) -> Result<bool, KernelError> {
    let alignment = store.alignment_as_of(seeded.tip)?;
    Ok(alignment.rows.len() == 1)
}

/// The maintenance pass, whose artifact collection reads the reclaim state on a pooled reader.
fn reclaim(store: &KernelStore, _: &Seeded) -> Result<bool, KernelError> {
    let pass = store.run_staging_maintenance(1)?;
    Ok(pass.artifact_gc.failed_candidates == 0)
}

/// The slice module's read of an observation's dependencies, which tests alone call: its prepare is the first
/// statement of its reader that reads a page, behind a deferred begin.
fn dependency_targets(store: &KernelStore, _: &Seeded) -> Result<bool, KernelError> {
    let targets = store.observation_dependency_targets_for_test("observation", "implements")?;
    Ok(targets == ["decided"])
}

const READS: [Read; 22] = [
    Read {
        name: "the applicability tip",
        plant: Plant::WholeLog,
        run: |store, seeded| Ok(store.applicability_tip(&budget())? == seeded.tip),
    },
    Read {
        name: "the deletion barrier",
        plant: Plant::WholeLog,
        run: barrier,
    },
    Read {
        name: "the deletion barrier's consumers",
        plant: Plant::Table("deletion_backfill_barrier_consumers"),
        run: barrier,
    },
    Read {
        name: "the artifact byte length",
        plant: Plant::WholeLog,
        run: |store, seeded| {
            let length = store.artifact_byte_length(&seeded.kept);
            artifact(length.map(|length| length == Some(KEPT_BYTES.len() as u64)))
        },
    },
    Read {
        name: "the artifact read",
        plant: Plant::WholeLog,
        run: artifact_read,
    },
    Read {
        name: "the artifact read's tombstone check",
        plant: Plant::Table("artifact_purge_tombstones"),
        run: artifact_read,
    },
    Read {
        name: "the artifact egress facts",
        plant: Plant::WholeLog,
        run: |store, seeded| {
            let facts = store.artifact_egress_facts(&seeded.kept, ArtifactDestination::Local);
            artifact(facts.map(|facts| facts.stored_class.is_some()))
        },
    },
    Read {
        name: "the plain outbox lag",
        plant: Plant::WholeLog,
        run: |store, _| Ok(store.outbox_lag(1)?.consumer_count == 1),
    },
    Read {
        name: "the block reduction",
        plant: Plant::Table("observation_dependencies"),
        run: |store, seeded| {
            let read = store.applicability_block_states_as_of_tip(&["decided"], "here", &budget());
            read.map(|(tip, blocks)| tip == seeded.tip && blocks.is_empty())
        },
    },
    Read {
        name: "the reclaim snapshot's rows",
        plant: Plant::Table("artifact_pending_unlinks"),
        run: reclaim,
    },
    Read {
        name: "the reclaim snapshot's prepare",
        plant: Plant::FirstPage,
        run: reclaim,
    },
    Read {
        name: "a preview's readmission check",
        plant: Plant::Table("artifact_purge_tombstones"),
        run: |store, seeded| {
            preview(store, |preview| {
                preview.artifact_readmission_blocked(&seeded.purged)
            })
        },
    },
    Read {
        name: "the facts over the consumers",
        plant: Plant::Table("outbox_consumers"),
        run: facts,
    },
    Read {
        name: "the facts over the outbox",
        plant: Plant::Table("outbox"),
        run: facts,
    },
    Read {
        name: "the facts over the oldest outbox row",
        plant: Plant::TableAlone("outbox"),
        run: facts,
    },
    Read {
        name: "the alignment over the dependencies",
        plant: Plant::Table("observation_dependencies"),
        run: alignment,
    },
    Read {
        name: "the alignment over the decisions",
        plant: Plant::Table("decisions"),
        run: alignment,
    },
    Read {
        name: "the alignment over the observations",
        plant: Plant::Table("observations"),
        run: alignment,
    },
    Read {
        name: "a preview's domain read",
        plant: Plant::Table("domains"),
        run: |store, _| preview(store, |preview| preview.domain_exists("domain-0")),
    },
    Read {
        name: "a preview's dependents read",
        plant: Plant::Table("observation_dependencies"),
        run: |store, _| {
            let query = DependentObservationQuery {
                dependency_object_id: "decided",
                dependency_kind: "implements",
                observation_kind: "implementation",
                source_kind: "fixture",
                domain_id: "domain-0",
                scope_id: None,
            };
            preview(store, |preview| {
                Ok(preview.live_dependent_observations(&query)? == ["observed"])
            })
        },
    },
    Read {
        name: "the dependency targets' rows",
        plant: Plant::Table("observation_dependencies"),
        run: dependency_targets,
    },
    Read {
        name: "the dependency targets' prepare",
        plant: Plant::FirstPage,
        run: dependency_targets,
    },
];

/// Runs one row: inside the fault the read fails on each reader; with the log whole again the next on each reader is
/// served, on a replaced reader; and two more served reads replace none. Answers the first of these that fails.
fn serves_again_on_readers_replaced_once(read: &Read) -> Result<(), String> {
    let cold = Cold::start();
    let seeded = seed(&cold.store);
    let whole = match read.plant {
        Plant::WholeLog => cold.zeros(),
        Plant::FirstPage => cold.zeros_over_pages(&[1]),
        Plant::Table(table) => cold.zeros_over_pages(&cold.root_pages("tbl_name", table)),
        Plant::TableAlone(table) => cold.zeros_over_pages(&cold.root_pages("name", table)),
    };
    let answers = |step: &str, expected: &Result<bool, KernelError>| {
        (0..POOLED_READERS).try_for_each(|reader| match (read.run)(&cold.store, &seeded) {
            answer if answer == *expected => Ok(()),
            answer => Err(format!("{step}, reader {reader}: {answer:?}")),
        })
    };
    let replaced_once = |step: &str| match cold.store.reader_replacements_for_test() {
        (POOLED_READERS, POOLED_READERS) => Ok(()),
        counts => Err(format!("{step}: replacements {counts:?}")),
    };
    answers("inside the fault", &Err(KernelError::Io))?;
    cold.whole_again(&whole);
    answers("the served read", &Ok(true))?;
    replaced_once("behind the served reads")?;
    answers("a later read", &Ok(true))?;
    replaced_once("behind the later reads")
}

/// WR1: each read of [`READS`] that met wrong bytes on each pooled reader is served on each reader once the log is
/// whole, with two replacements and no third at the next reads. Those reads run inside the kernel's interval between
/// two replacements, so a mark that outlived its replacement shows in
/// `failing_reads_under_a_standing_fault_replace_each_reader_once_an_interval` and not here. The failure lists every
/// row whose read or count fails; a failed check on the fixture or its log panics and ends the table.
#[test]
fn each_read_serves_again_on_readers_replaced_once() {
    let failed: Vec<_> = READS
        .iter()
        .filter_map(|read| {
            let failure = serves_again_on_readers_replaced_once(read).err()?;
            Some(format!("{}: {failure}", read.name))
        })
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// A maintenance pass whose walk failed runs no truncating checkpoint, which here would move the wrong bytes that the
/// walk met from the log into the store's file: the rows "the reclaim snapshot's rows" and "the reclaim snapshot's
/// prepare" of [`READS`] hold that, since the store owes a truncation from its open on and [`Cold::whole_again`] finds
/// the log's length as it was. Here the other half: the truncation stays owed, and the pass behind the repaired log,
/// whose walk answers, pays it. Rejects a store that runs no such checkpoint again behind a pass that failed.
#[test]
fn a_pass_behind_the_repaired_log_pays_the_truncation_that_the_fault_kept_owed() {
    let cold = Cold::start();
    let seeded = seed(&cold.store);
    let whole = cold.zeros_over_pages(&cold.root_pages("tbl_name", "artifact_pending_unlinks"));
    assert_eq!(reclaim(&cold.store, &seeded), Err(KernelError::Io));
    cold.whole_again(&whole);
    assert_eq!(reclaim(&cold.store, &seeded), Ok(true));
    assert_eq!(std::fs::metadata(&cold.log).unwrap().len(), 0);
}

#[path = "support/git_fixtures.rs"]
mod git_fixtures;

/// WR1 at the repair's target read, which a replayed repair alone runs on a pooled reader: the repair of a decision
/// whose check fails in a checkout is committed once; zeros over the frames of the domains table and of its index
/// then fail the repair's replay on each reader, at the target's row. With the log whole again each replay is
/// served from the receipt, on readers replaced once. The store writes nothing in a replay, which
/// [`Cold::whole_again`] holds.
#[test]
fn a_replayed_repair_serves_again_behind_wrong_bytes_in_its_target_read() {
    let cold = Cold::start();
    let decided =
        |e: &mut kernel::Envelope<'_>| e.insert_decision(decision()).map(|_| String::new());
    cold.store.commit(intent("decision"), decided).unwrap();
    let checkout = tempfile::tempdir().unwrap();
    let repo = git_fixtures::init_repo(checkout.path()).repo;
    let head = git_fixtures::commit_snapshot(&repo, "main", &[], &[("kept", "kept\n")], "seed", 1);
    git_fixtures::set_head_detached(&repo, head);
    git_fixtures::materialize(&repo, head);
    let unbounded = EvalBudget::unbounded();
    let snapshot = snapshot_checkout(checkout.path(), &unbounded).unwrap();
    let absent = CheckSpec::FileExists {
        path: "absent".to_string(),
    };
    let candidate = ApplicabilityCandidate {
        object_id: "decided".to_string(),
        object_revision: 1,
        payload: Some(ObjectApplicabilitySpec::new(vec![], vec![absent]).encode()),
        ..ApplicabilityCandidate::default()
    };
    let (query, scope) = (QueryContext::default(), ScopeMatchContext::new());
    let engine = ApplicabilityEngine::new();
    let batch = engine.evaluate_batch(&snapshot, &query, &scope, &[candidate], &unbounded);
    let repair =
        RepairIntent::for_classification(&snapshot, &batch.objects[0], None, "test", 1).unwrap();
    let commit = || commit_read_repair(&cold.store, &snapshot, &repair, &unbounded);
    let first = commit();
    assert!(
        matches!(
            first,
            Ok(AppendOutcome::Landed {
                replayed: false,
                ..
            })
        ),
        "the repair is committed once: {first:?}"
    );
    let replayed =
        || commit().map(|outcome| matches!(outcome, AppendOutcome::Landed { replayed: true, .. }));
    let whole = cold.zeros_over_pages(&cold.root_pages("tbl_name", "domains"));
    for reader in 0..POOLED_READERS {
        assert_eq!(replayed(), Err(KernelError::Io), "reader {reader}, zeros");
    }
    cold.whole_again(&whole);
    for reader in 0..POOLED_READERS {
        assert_eq!(replayed(), Ok(true), "replay {reader} over the whole log");
    }
    let replaced = (POOLED_READERS, POOLED_READERS);
    assert_eq!(cold.store.reader_replacements_for_test(), replaced);
}

#[path = "support/wal_recovery_lock.rs"]
mod wal_recovery_lock;

/// A bounded commit whose marked writer is replaced while another connection holds the locks of the log's index
/// tries the lock again under its budget, where the engine's own busy wait would hold the commit and the writer
/// for five seconds: a budget of 300 ms answers `Deadline`. A bounded commit after the interval meets the locks
/// again, which go 200 ms into its budget of 5 s, and is written: its replacement tried the lock again.
#[test]
fn a_bounded_replacement_waits_on_a_lock_under_its_budget() {
    let cold = Cold::start();
    let whole = cold.zeros();
    assert_eq!((BOUNDED_WRITER.run)(&cold.store, 0), Err(KernelError::Io));
    cold.whole_again(&whole);
    let root = cold.parent.path().join("store");
    let lock = wal_recovery_lock::WalRecoveryLock::hold(&root);
    let started = Instant::now();
    let short = EvalBudget::new(Some(started + Duration::from_millis(300)), Arc::default());
    let held = commit_domain(&cold.store, Some(&short), "under-the-lock", RECORDS + 1);
    assert_eq!(held, Err(KernelError::Deadline));
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "it waited on a lock"
    );
    assert_eq!(cold.store.writer_replacements_for_test(), (1, 0));
    std::thread::sleep(PAST_THE_INTERVAL);
    let freed = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        lock.release();
    });
    assert_eq!((BOUNDED_WRITER.run)(&cold.store, 2), Ok(()));
    freed.join().unwrap();
    assert_eq!(cold.store.writer_replacements_for_test(), (2, 1));
    assert_eq!(cold.store.writer_profile_for_test(), WRITER_PROFILE);
}

/// A replacement put into service writes no byte: a commit that the engine refuses as a conflict replaces the
/// marked writer first, and behind it the database and its log are the bytes they were.
#[test]
fn a_replacement_put_into_service_writes_no_byte() {
    let cold = Cold::start();
    let whole = cold.zeros();
    assert_eq!((WRITER.run)(&cold.store, 0), Err(KernelError::Io));
    cold.whole_again(&whole);
    let family = cold.family();
    assert_eq!(
        commit_domain(&cold.store, None, "a-second-domain-0", 0),
        Err(KernelError::Conflict),
        "a domain that exists is refused as a conflict"
    );
    assert_eq!(cold.store.writer_replacements_for_test(), (1, 1));
    assert!(
        cold.family() == family,
        "the replacement in service wrote to the store"
    );
}

/// W2: under a fault that stands, each use of `kind` fails, and the uses, a quarter of a second apart, replace each of
/// its slots at most once for each interval started since the first of them; `replacements` counts the replacements
/// started. With the log whole again, the next use on each slot after the interval replaces it once more and
/// succeeds.
fn replaces_each_slot_once_an_interval(
    kind: &Use,
    replacements: fn(&KernelStore) -> (usize, usize),
) {
    let cold = Cold::start();
    let whole = cold.zeros();
    let uses = 4 * kind.slots;
    let first = Instant::now();
    for index in 0..uses {
        if index > 0 {
            std::thread::sleep(Duration::from_millis(250));
        }
        let answer = (kind.run)(&cold.store, i64::try_from(index).unwrap());
        assert_eq!(answer, Err(KernelError::Io), "use {index} of {}", kind.name);
    }
    let intervals = usize::try_from(first.elapsed().as_secs()).unwrap() + 1;
    let (started, _) = replacements(&cold.store);
    assert!(
        (kind.slots..=kind.slots * intervals).contains(&started),
        "{uses} failing uses of {} over {intervals} started intervals started {started} replacements of its {} \
         slots",
        kind.name,
        kind.slots
    );
    cold.whole_again(&whole);
    std::thread::sleep(PAST_THE_INTERVAL);
    for slot in 0..kind.slots {
        let behind = (kind.run)(&cold.store, i64::try_from(uses + slot).unwrap());
        assert_eq!(behind, Ok(()), "{} after the interval", kind.name);
    }
    assert_eq!(
        replacements(&cold.store).0,
        started + kind.slots,
        "each slot of {} was replaced once more after the interval",
        kind.name
    );
    // A slot whose replacement serves is marked no longer: past another interval, a use of each replaces none.
    let served = replacements(&cold.store);
    std::thread::sleep(PAST_THE_INTERVAL);
    for slot in 0..kind.slots {
        let later = (kind.run)(
            &cold.store,
            i64::try_from(uses + kind.slots + slot).unwrap(),
        );
        assert_eq!(later, Ok(()), "{} past another interval", kind.name);
    }
    assert_eq!(
        replacements(&cold.store),
        served,
        "a slot that serves was replaced again"
    );
}

#[test]
fn failing_reads_under_a_standing_fault_replace_each_reader_once_an_interval() {
    replaces_each_slot_once_an_interval(&PLAIN_READER, KernelStore::reader_replacements_for_test);
}

#[test]
fn failing_commits_under_a_standing_fault_replace_the_writer_once_an_interval() {
    replaces_each_slot_once_an_interval(&WRITER, KernelStore::writer_replacements_for_test);
}

/// W2: behind a fault that spans two commits, the second of which started a replacement that the fault refused, a
/// commit after the interval is written on a writer replaced then.
#[test]
fn a_commit_after_the_interval_is_written_behind_a_fault_that_spans_two_commits() {
    let cold = Cold::start();
    let whole = cold.zeros();
    for index in 0..2 {
        assert_eq!(
            (WRITER.run)(&cold.store, index),
            Err(KernelError::Io),
            "commit {index} inside the fault"
        );
    }
    assert_eq!(cold.store.writer_replacements_for_test().0, 1);
    cold.whole_again(&whole);
    std::thread::sleep(PAST_THE_INTERVAL);
    assert_eq!(
        (WRITER.run)(&cold.store, 2),
        Ok(()),
        "the commit after the interval"
    );
    assert_eq!(cold.store.writer_replacements_for_test(), (2, 1));
}

/// W3: with the durable epoch moved away from the store's, above it and then below it, a marked writer is not put
/// into service, the commit answers the fence-lost error and no byte of the family is written, so the fence is not
/// raised. With the epoch the store's again, a commit after the interval is written on the replaced writer, under
/// the same lease and with the fence where it stood.
#[test]
fn a_writer_whose_fence_names_another_epoch_is_not_put_into_service() {
    let cold = Cold::start();
    let epoch = cold.store.lease_epoch();
    let leases = cold.leases();
    let whole = cold.zeros();
    assert_eq!(
        (WRITER.run)(&cold.store, 0),
        Err(KernelError::Io),
        "the commit inside the fault"
    );
    cold.whole_again(&whole);
    assert_eq!(cold.durable_epoch(), epoch);
    for (step, refused) in [(1, 1), (-2, 2)] {
        cold.move_durable_epoch(step);
        let durable = cold.durable_epoch();
        let family = cold.family();
        std::thread::sleep(PAST_THE_INTERVAL);
        assert_eq!(
            (WRITER.run)(&cold.store, refused),
            Err(KernelError::FenceLost),
            "the commit behind a durable epoch of {durable}, the store's being {epoch}"
        );
        assert!(
            cold.family() == family,
            "the refused replacement wrote to the store"
        );
        assert_eq!(cold.durable_epoch(), durable);
        assert_eq!(
            cold.store.writer_replacements_for_test(),
            (usize::try_from(refused).unwrap(), 0),
            "a writer whose fence names the epoch {durable} was put into service"
        );
    }
    cold.move_durable_epoch(1);
    std::thread::sleep(PAST_THE_INTERVAL);
    assert_eq!(
        (WRITER.run)(&cold.store, 3),
        Ok(()),
        "the commit after the interval"
    );
    assert_eq!(cold.store.writer_replacements_for_test(), (3, 1));
    assert_eq!(
        cold.durable_epoch(),
        epoch,
        "the replacement raised the fence"
    );
    assert!(
        cold.leases() == leases,
        "the replacement acquired the lease again"
    );
}

/// W4, and the corrupt class alone: on a store with no fault, uses of every hand-out and a commit refused as a
/// conflict replace no connection.
#[test]
fn a_store_with_no_fault_replaces_no_connection() {
    let cold = Cold::start();
    let kinds = [&PLAIN_READER, &GATE_READER, &CHAIN_PREVIEW, &WRITER];
    let uses = |round: i64| {
        for kind in kinds {
            for slot in 0..kind.slots {
                let index = 10 * round + i64::try_from(slot).unwrap();
                assert_eq!((kind.run)(&cold.store, index), Ok(()), "{}", kind.name);
            }
        }
    };
    uses(0);
    assert_eq!(
        commit_domain(&cold.store, None, "a-second-domain-0", 0),
        Err(KernelError::Conflict),
        "a domain that exists is refused as a conflict"
    );
    uses(1);
    assert_eq!(cold.store.writer_replacements_for_test(), (0, 0));
    assert_eq!(cold.store.reader_replacements_for_test(), (0, 0));
}

/// W1 under contention: a bounded read that takes the second reader while the first is held marks the slot of the
/// reader it took, so the next bounded read on that reader serves.
#[test]
fn a_bounded_read_marks_the_slot_of_the_reader_it_took() {
    let cold = Cold::start();
    let held = std::sync::Barrier::new(2);
    let hold = Duration::from_secs(3);
    std::thread::scope(|scope| {
        scope.spawn(|| cold.store.hold_first_reader_for_test(&held, hold));
        // The clock starts ahead of the holder's sleep, so that its bound below is the holder's release.
        let holding = Instant::now();
        held.wait();
        let whole = cold.zeros();
        assert_eq!(
            (CHAIN_PREVIEW.run)(&cold.store, 0),
            Err(KernelError::Io),
            "the preview over a log of zeros on the second reader"
        );
        cold.whole_again(&whole);
        assert_eq!(
            (CHAIN_PREVIEW.run)(&cold.store, 1),
            Ok(()),
            "the next preview on the second reader, the first still held"
        );
        assert_eq!(cold.store.reader_replacements_for_test(), (1, 1));
        assert!(
            holding.elapsed() < hold,
            "the first reader was free again before the second preview, so the test shows nothing"
        );
    });
}

/// The files of a store that the tests below copy and watch.
const STORE_FILES: [&str; 2] = ["kernel.sqlite", "kernel.sqlite-wal"];

/// A replaced connection is checked to be the held root's store file: with `displace` having put a copy of the store
/// where the store's pathname leads, the replacements of the marked reader and of the marked writer are refused, their
/// uses answer as an unavailable store and no byte of either store is written, while the reader opened with the store
/// serves. `displace` is given the root and a path beside it, and answers the files of both stores.
fn a_replaced_connection_is_the_held_roots_store_file(displace: fn(&Path, &Path) -> Vec<PathBuf>) {
    let cold = Cold::start();
    let whole = cold.zeros();
    assert_eq!(
        (PLAIN_READER.run)(&cold.store, 0),
        Err(KernelError::Io),
        "the read over a log of zeros on the first reader"
    );
    assert_eq!(
        (WRITER.run)(&cold.store, 0),
        Err(KernelError::Io),
        "the commit over a log of zeros"
    );
    cold.whole_again(&whole);
    let root = cold.parent.path().join("store");
    let files = displace(&root, &cold.parent.path().join("other"));
    let bytes = || {
        files
            .iter()
            .map(|file| std::fs::read(file).unwrap())
            .collect::<Vec<_>>()
    };
    let before = bytes();
    assert_eq!(
        (PLAIN_READER.run)(&cold.store, 1),
        Ok(()),
        "the second reader, opened with the store, serves"
    );
    assert_eq!(
        (PLAIN_READER.run)(&cold.store, 2),
        Err(KernelError::Io),
        "the first reader was replaced by a connection to another root's store"
    );
    assert_eq!(
        (WRITER.run)(&cold.store, 1),
        Err(KernelError::Io),
        "the writer was replaced by a connection to another root's store"
    );
    assert_eq!(cold.store.reader_replacements_for_test(), (1, 0));
    assert_eq!(cold.store.writer_replacements_for_test(), (1, 0));
    assert!(bytes() == before, "a refused replacement wrote to a store");
}

/// Another directory that holds a copy of the store, put in the root's place.
#[test]
fn a_replaced_connection_is_refused_behind_another_root_in_the_roots_place() {
    a_replaced_connection_is_the_held_roots_store_file(|root, moved| {
        std::fs::rename(root, moved).unwrap();
        std::fs::create_dir(root).unwrap();
        let copy = |name| {
            std::fs::copy(moved.join(name), root.join(name)).unwrap();
            [root.join(name), moved.join(name)]
        };
        STORE_FILES.into_iter().flat_map(copy).collect()
    });
}

/// Another directory in the root's place that holds a hard link to the store file and nothing else: the store's
/// pathname reaches the recorded file, and the engine would open a log of its own beside the link. The marked
/// reader's and the marked writer's replacements are refused ahead of the open, so nothing stands beside the link.
#[test]
fn a_replaced_connection_is_refused_behind_a_hard_link_to_the_store_file_in_another_root() {
    let cold = Cold::start();
    let whole = cold.zeros();
    assert_eq!((PLAIN_READER.run)(&cold.store, 0), Err(KernelError::Io));
    assert_eq!((WRITER.run)(&cold.store, 0), Err(KernelError::Io));
    cold.whole_again(&whole);
    // The second reader reads here, since its first read behind the move would look for its log by pathname.
    assert_eq!((PLAIN_READER.run)(&cold.store, 1), Ok(()));
    let [root, moved] = ["store", "moved"].map(|name| cold.parent.path().join(name));
    std::fs::rename(&root, &moved).unwrap();
    std::fs::create_dir(&root).unwrap();
    std::fs::hard_link(moved.join(STORE_FILES[0]), root.join(STORE_FILES[0])).unwrap();
    assert_eq!((PLAIN_READER.run)(&cold.store, 2), Err(KernelError::Io));
    assert_eq!((WRITER.run)(&cold.store, 1), Err(KernelError::Io));
    assert_eq!(cold.store.reader_replacements_for_test(), (1, 0));
    assert_eq!(cold.store.writer_replacements_for_test(), (1, 0));
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
}

/// A link to a copy of the store, put in the store file's place in the held root: the engine would follow it.
#[test]
fn a_replaced_connection_is_refused_behind_a_link_in_the_store_files_place() {
    a_replaced_connection_is_the_held_roots_store_file(|root, other| {
        std::fs::create_dir(other).unwrap();
        for name in STORE_FILES {
            std::fs::copy(root.join(name), other.join(name)).unwrap();
        }
        let [file, log] = STORE_FILES;
        std::fs::rename(root.join(file), other.join("held")).unwrap();
        std::os::unix::fs::symlink(other.join(file), root.join(file)).unwrap();
        vec![other.join("held"), root.join(log), other.join(log)]
    });
}

/// A regular copy of the store file, renamed over the store file's entry in the held root: another inode than the
/// one the pool's connections are open on.
#[test]
fn a_replaced_connection_is_refused_behind_a_copy_renamed_over_the_store_file() {
    a_replaced_connection_is_the_held_roots_store_file(|root, other| {
        let [file, log] = STORE_FILES;
        std::fs::copy(root.join(file), other).unwrap();
        std::fs::rename(other, root.join(file)).unwrap();
        vec![root.join(file), root.join(log)]
    });
}

/// A writer whose main file or whose log the engine could open for reading alone is not put into service, where
/// every later commit would be refused: the commit answers as an unavailable store, and with the file writable again
/// a commit after the interval is written.
#[test]
fn a_writer_opened_for_reading_alone_is_not_put_into_service() {
    use std::os::unix::fs::PermissionsExt as _;
    for name in STORE_FILES {
        let cold = Cold::start();
        let whole = cold.zeros();
        assert_eq!((WRITER.run)(&cold.store, 0), Err(KernelError::Io));
        cold.whole_again(&whole);
        let file = &cold.store.db_path_for_test().with_file_name(name);
        let set_mode =
            |mode| std::fs::set_permissions(file, std::fs::Permissions::from_mode(mode)).unwrap();
        set_mode(0o400);
        if std::fs::OpenOptions::new().write(true).open(file).is_ok() {
            // A user no mode holds back, as root, writes the file all the same: the engine opens it for writing.
            return set_mode(0o600);
        }
        assert_eq!((WRITER.run)(&cold.store, 1), Err(KernelError::Io), "{name}");
        assert_eq!(cold.store.writer_replacements_for_test(), (1, 0), "{name}");
        set_mode(0o600);
        std::thread::sleep(PAST_THE_INTERVAL);
        assert_eq!((WRITER.run)(&cold.store, 2), Ok(()), "{name}");
        assert_eq!(cold.store.writer_replacements_for_test(), (2, 1), "{name}");
    }
}
