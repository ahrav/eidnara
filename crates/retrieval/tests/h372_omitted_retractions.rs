//! Outside seat h372 (explore, fields), for the source's statement O3.1: what the projection's writer does with a
//! window that leaves out a retraction or a source row, for each of the six source classes. The first half records
//! today's writer (`apply_batch`); the second half runs the same windows through the live-set statement
//! (`apply_batch_verified`), the idea taken from replication verification in databases. Run with `--nocapture`: each
//! test prints its table.

use std::collections::BTreeSet;
use std::num::NonZeroUsize;
use std::path::Path;

use kernel::Sensitivity;
use kernel::applicability::EvalBudget;
use kernel::source_identity::{Occurrence, OccurrenceClass};
use retrieval::batch::{
    BatchBounds, BatchStatus, Invalidation, MutationIdentity, ProjectionBatch, VectorGeneration,
    VerifiedBatchError, apply_batch, apply_batch_verified, batch_status, read_checkpoint,
    register_generation,
};
use retrieval::coverage::{CoverageBounds, observe, verify_pages};
use retrieval::lexical::{LexicalBounds, RetrievalBounds, analyze, compile, scan};
use retrieval::live_set::{self, LiveSet};
use retrieval::{
    OccurrenceRecord, Payload, PersistBounds, ProjectionError, ProjectionIdentity, Tombstone,
    TombstoneReason, install_identity,
};
use storage::{
    GuardedConn, Isolation, SqliteStore, StorageBackend, StorageDescriptor, open_sqlite,
};

const HOLD: &str = "hold-1";
const GENERATION: &str = "gen-1";
const KERNEL: &str = "kernel-1";
const DIGEST: &str = "0000000000000000000000000000000000000000000000000000000000000000";
/// The fixed sequence the family was built at, and the end of the catch-up window that follows it.
const BUILT_AT: i64 = 10;
const WINDOW_END: i64 = 20;

fn open(dir: &Path) -> SqliteStore {
    open_sqlite(
        &StorageDescriptor {
            module_id: "eidnara-test".to_string(),
            storage_namespace: "search-projection".to_string(),
            isolation: Isolation::Module,
            backend: StorageBackend::Sqlite {
                path: dir
                    .join("search")
                    .join("search.sqlite")
                    .to_string_lossy()
                    .into_owned(),
            },
        },
        retrieval::BASELINE,
    )
    .unwrap()
}

fn identity() -> ProjectionIdentity {
    ProjectionIdentity {
        schema_version: retrieval::SCHEMA_VERSION,
        kernel_incarnation_id: KERNEL.to_string(),
        projection_policy_version: "source-policy.v1".to_string(),
        identity_contract_version: "search-projection-identity-v5".to_string(),
        limit_manifest_protocol_version: "limits.v1".to_string(),
        embedding_model: "model-a".to_string(),
        tokenizer_fingerprint: "fp-a".to_string(),
        analysis_identity: retrieval::lexical::AnalysisIdentity::current()
            .as_str()
            .to_string(),
        vector_dimension: 8,
        generation_epoch: 1,
    }
}

fn generation() -> VectorGeneration {
    VectorGeneration {
        generation_id: GENERATION.to_string(),
        embedding_model: "model-a".to_string(),
        tokenizer_fingerprint: "fp-a".to_string(),
        vector_dimension: 8,
        generation_epoch: 1,
    }
}

fn bounds() -> BatchBounds {
    BatchBounds {
        persist: PersistBounds {
            max_records: NonZeroUsize::new(4096).unwrap(),
            max_payload_bytes: NonZeroUsize::new(4096).unwrap(),
            max_tuple_bytes: NonZeroUsize::new(2048).unwrap(),
        },
        max_source_bytes: NonZeroUsize::new(1 << 20).unwrap(),
        max_local_mutations: NonZeroUsize::new(8192).unwrap(),
        max_pending: NonZeroUsize::new(8192).unwrap(),
    }
}

fn mutation(through: i64) -> MutationIdentity {
    MutationIdentity {
        kernel_incarnation_id: KERNEL.to_string(),
        hold_id: HOLD.to_string(),
        snapshot_commit_seq: BUILT_AT,
        through_commit_seq: through,
    }
}

/// One source a window carries: a class, the key its identity is minted from, a revision and its text.
#[derive(Debug, Clone)]
struct Source {
    class: OccurrenceClass,
    key: String,
    revision: i64,
    text: String,
    created: i64,
}

impl Source {
    fn new(class: OccurrenceClass, role: &str, revision: i64, created: i64) -> Self {
        let index = OccurrenceClass::ALL
            .iter()
            .position(|c| *c == class)
            .unwrap();
        // `old` and `new` are two revisions of one identity; every text holds one word no other text holds.
        let key = if role == "new" { "old" } else { role };
        Self {
            class,
            key: format!("{key}{index}"),
            revision,
            text: format!("a rule that says zq{role}{index} holds"),
            created,
        }
    }

    fn word(&self) -> &str {
        self.text.split(' ').nth(4).unwrap()
    }

    fn identity(&self) -> Vec<(String, String)> {
        let pairs: Vec<(&str, String)> = match self.class {
            OccurrenceClass::Messages => vec![
                ("project_id", "proj-a".into()),
                ("harness", "pi".into()),
                ("session_id", "sess-01".into()),
                ("message_id", format!("msg-{}", self.key)),
                ("block_index", "0".into()),
            ],
            OccurrenceClass::CanonicalClaims => vec![("object_id", format!("obj-{}", self.key))],
            OccurrenceClass::PromotedMemory => {
                vec![("decision_object_id", format!("dec-{}", self.key))]
            }
            OccurrenceClass::GitCommits => vec![
                ("repository_id", "repo-a".into()),
                ("object_format", "sha1".into()),
                ("oid", format!("{:0>40}", hex(self.key.as_bytes()))),
            ],
            OccurrenceClass::RawToolSpans => vec![
                ("project_id", "proj-a".into()),
                ("harness", "pi".into()),
                ("session_id", "sess-01".into()),
                ("parent_message_id", "msg-2".into()),
                ("tool_call_id", format!("call-{}", self.key)),
                ("result_revision", "1".into()),
                ("block_index", "0".into()),
            ],
            OccurrenceClass::RepositoryDocuments => vec![
                ("project_id", "proj-a".into()),
                ("repository_id", "repo-a".into()),
                ("relative_path", format!("docs/{}.md", self.key)),
            ],
        };
        pairs
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect()
    }

    fn representation(&self) -> &'static str {
        self.class.representations()[0]
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Borrowed views a batch can point into.
struct Arena {
    identities: Vec<Vec<(String, String)>>,
    revisions: Vec<String>,
}

impl Arena {
    fn new(sources: &[Source]) -> Self {
        Self {
            identities: sources.iter().map(Source::identity).collect(),
            revisions: sources.iter().map(|s| s.revision.to_string()).collect(),
        }
    }

    fn borrow(&self) -> Vec<Vec<(&str, &str)>> {
        self.identities
            .iter()
            .map(|fields| {
                fields
                    .iter()
                    .map(|(n, v)| (n.as_str(), v.as_str()))
                    .collect()
            })
            .collect()
    }
}

fn records<'a>(
    sources: &'a [Source],
    arena: &'a Arena,
    borrowed: &'a [Vec<(&'a str, &'a str)>],
) -> Vec<OccurrenceRecord<'a>> {
    sources
        .iter()
        .enumerate()
        .map(|(index, source)| OccurrenceRecord {
            occurrence: Occurrence {
                class: source.class.code(),
                identity: &borrowed[index],
                revision: &arena.revisions[index],
                representation: source.representation(),
                span: None,
            },
            payload: Payload::Whole(&source.text),
            domain_id: "domain",
            sensitivity: Sensitivity::Normal,
            source_object_id: &source.key,
            source_evidence_id: &source.key,
            source_artifact_digest: DIGEST,
            created_commit_seq: source.created,
        })
        .collect()
}

/// The identifier the kernel's encoder gives a source, computed without the store.
fn id_of(source: &Source) -> String {
    let identity = source.identity();
    let fields: Vec<(&str, &str)> = identity
        .iter()
        .map(|(n, v)| (n.as_str(), v.as_str()))
        .collect();
    let revision = source.revision.to_string();
    kernel::source_identity::encode_preserving_span(&Occurrence {
        class: source.class.code(),
        identity: &fields,
        revision: &revision,
        representation: source.representation(),
        span: None,
    })
    .unwrap()
    .occurrence_id
}

/// What the kernel's history holds for one class: three sources live at the build (`keep`, `old`, `gone`), then a
/// window in which `old` is corrected (its second revision arrives and the first is superseded) and `gone` is retired.
struct History {
    built: Vec<Source>,
    arrived: Vec<Source>,
    /// `(source, commit, reason)` of each invalidation of the window.
    retracted: Vec<(Source, i64, TombstoneReason)>,
}

fn history(classes: &[OccurrenceClass]) -> History {
    let mut history = History {
        built: Vec::new(),
        arrived: Vec::new(),
        retracted: Vec::new(),
    };
    for class in classes {
        let keep = Source::new(*class, "keep", 1, 2);
        let old = Source::new(*class, "old", 1, 3);
        let gone = Source::new(*class, "gone", 1, 4);
        history.arrived.push(Source::new(*class, "new", 2, 15));
        history
            .retracted
            .push((old.clone(), 15, TombstoneReason::Superseded));
        history
            .retracted
            .push((gone.clone(), 16, TombstoneReason::Retired));
        history.built.extend([keep, old, gone]);
    }
    history
}

/// What a window leaves out for one class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Omission {
    /// The whole window as the kernel holds it.
    Nothing,
    /// The retirement of `gone` (a deletion or an expiry that never arrives).
    Retirement,
    /// The supersession of `old`, while its second revision arrives (a correction whose tombstone is lost).
    Supersession,
    /// The second revision of `old`, while the supersession arrives (a correction whose text is lost).
    SourceRow,
    /// The supersession of `old` and its second revision, while the retirement arrives: the class ends with as many live
    /// occurrences as the kernel holds and with another one among them.
    Swap,
    /// Every row and invalidation of the class (a page of the window lost).
    Page,
}

impl Omission {
    const PLANTED: [Omission; 5] = [
        Self::Retirement,
        Self::Supersession,
        Self::SourceRow,
        Self::Swap,
        Self::Page,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Nothing => "nothing",
            Self::Retirement => "retirement",
            Self::Supersession => "supersession",
            Self::SourceRow => "source row",
            Self::Swap => "supersession and its row",
            Self::Page => "page",
        }
    }

    fn keeps_row(self, class: OccurrenceClass, source: &Source) -> bool {
        source.class != class || !matches!(self, Self::SourceRow | Self::Swap | Self::Page)
    }

    fn keeps_invalidation(self, class: OccurrenceClass, source: &Source) -> bool {
        if source.class != class {
            return true;
        }
        match self {
            Self::Nothing | Self::SourceRow => true,
            Self::Retirement => !source.key.starts_with("gone"),
            Self::Supersession | Self::Swap => !source.key.starts_with("old"),
            Self::Page => false,
        }
    }
}

fn apply(
    store: &SqliteStore,
    batch: &ProjectionBatch<'_>,
    now: i64,
) -> Result<retrieval::batch::BatchOutcome, ProjectionError> {
    let mut outcome = None;
    let _ = store.with_conn_fenced(|conn| {
        let result = apply_batch(conn, batch, bounds(), now);
        let failed = result.is_err();
        outcome = Some(result);
        if failed {
            Err(rusqlite::Error::QueryReturnedNoRows)
        } else {
            Ok(())
        }
    });
    outcome.unwrap()
}

/// A family built at `BUILT_AT` from every source of `history.built`.
fn built(dir: &Path, history: &History) -> SqliteStore {
    let store = open(dir);
    store
        .with_conn_fenced(|conn| {
            install_identity(conn, &identity(), 1).unwrap();
            assert!(register_generation(conn, &generation(), 1).unwrap());
            Ok(())
        })
        .unwrap();
    let arena = Arena::new(&history.built);
    let fields = arena.borrow();
    let batch = ProjectionBatch {
        identity: mutation(BUILT_AT),
        records: records(&history.built, &arena, &fields),
        invalidations: Vec::new(),
        generation_id: Some(GENERATION),
    };
    apply(&store, &batch, 1).unwrap();
    store
}

/// The rows and invalidations of the window that follows the build, less what `omission` leaves out for `class`.
fn window(
    history: &History,
    omission: Omission,
    class: OccurrenceClass,
) -> (Vec<Source>, Vec<Invalidation>) {
    let rows = history
        .arrived
        .iter()
        .filter(|source| omission.keeps_row(class, source))
        .cloned()
        .collect();
    let invalidations = history
        .retracted
        .iter()
        .filter(|(source, _, _)| omission.keeps_invalidation(class, source))
        .map(|(source, at, reason)| Invalidation {
            occurrence_id: id_of(source),
            tombstone: Tombstone {
                invalidated_commit_seq: *at,
                reason: *reason,
            },
        })
        .collect();
    (rows, invalidations)
}

/// The occurrences the kernel holds live at the window's end: what an index built from it there would hold.
fn authorized(history: &History) -> BTreeSet<String> {
    let retracted: BTreeSet<String> = history.retracted.iter().map(|(s, _, _)| id_of(s)).collect();
    history
        .built
        .iter()
        .chain(&history.arrived)
        .map(id_of)
        .filter(|id| !retracted.contains(id))
        .collect()
}

fn live(conn: &GuardedConn<'_>) -> BTreeSet<String> {
    let mut statement = conn
        .prepare(
            "SELECT o.occurrence_id FROM occurrences o
             WHERE NOT EXISTS(SELECT 1 FROM occurrence_tombstones t WHERE t.occurrence_id=o.occurrence_id)",
        )
        .unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// The occurrences the lexical engine answers for `word`, ahead of any verdict of the kernel.
fn engine_hits(conn: &GuardedConn<'_>, word: &str) -> Vec<String> {
    let probes = compile(
        &analyze(
            word,
            LexicalBounds {
                max_input_bytes: NonZeroUsize::new(256).unwrap(),
                max_atoms: NonZeroUsize::new(8).unwrap(),
            },
        )
        .unwrap(),
    );
    let bounds = RetrievalBounds {
        max_probes: NonZeroUsize::new(8).unwrap(),
        scan_rows: NonZeroUsize::new(64).unwrap(),
        max_accepted: NonZeroUsize::new(64).unwrap(),
        batch_rows: NonZeroUsize::new(2).unwrap(),
        qualifying_matches: NonZeroUsize::new(10_000).unwrap(),
        rank_budget: NonZeroUsize::new(15_000).unwrap(),
    };
    let budget = EvalBudget::unbounded();
    let mut scan = scan(conn, &probes, bounds, &budget).unwrap();
    scan.hit_ids(&budget).unwrap()
}

fn payload_rows(conn: &GuardedConn<'_>, text: &str) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM payloads WHERE bytes=?1",
        [text.as_bytes()],
        |row| row.get(0),
    )
    .unwrap()
}

/// What stands behind one window, read from the family alone.
#[derive(Debug)]
struct Seen {
    checkpoint: i64,
    status: BatchStatus,
    /// The class's live count in the coverage observation, or `None` where the observation is unavailable.
    coverage_live: Option<usize>,
    coverage_missing_without_pending: Option<usize>,
    pages_verified: bool,
    /// Live in the family, not authorized by the kernel.
    surplus: usize,
    /// Authorized by the kernel, not live in the family.
    missing: usize,
    /// Retracted sources of the class that the lexical engine still answers for their own word.
    engine_answers_retracted: usize,
    /// Whether the engine answers the corrected text for its own word.
    engine_answers_correction: bool,
    /// Payload rows that still hold a retracted text of the class.
    retracted_payload_rows: i64,
}

fn see(
    store: &SqliteStore,
    history: &History,
    class: OccurrenceClass,
    batch: &ProjectionBatch<'_>,
) -> Seen {
    let authorized = authorized(history);
    let mut seen = None;
    store
        .with_conn(|conn| {
            let live = live(conn);
            let report = observe(
                conn,
                KERNEL,
                &generation(),
                CoverageBounds {
                    max_live_per_class: NonZeroUsize::new(1024).unwrap(),
                    max_tombstoned_per_class: NonZeroUsize::new(1024).unwrap(),
                },
            )
            .unwrap()
            .ok();
            let of_class = |source: &&(Source, i64, TombstoneReason)| source.0.class == class;
            let correction = history.arrived.iter().find(|s| s.class == class).unwrap();
            seen = Some(Seen {
                checkpoint: read_checkpoint(conn, KERNEL)
                    .unwrap()
                    .unwrap()
                    .checkpoint_commit_seq,
                status: batch_status(conn, batch).unwrap(),
                coverage_live: report.as_ref().map(|r| r.class(class).lexical),
                coverage_missing_without_pending: report
                    .as_ref()
                    .map(|r| r.class(class).missing_without_pending),
                pages_verified: verify_pages(conn).is_ok(),
                surplus: live.difference(&authorized).count(),
                missing: authorized.difference(&live).count(),
                engine_answers_retracted: history
                    .retracted
                    .iter()
                    .filter(of_class)
                    .filter(|(source, _, _)| {
                        engine_hits(conn, source.word()).contains(&id_of(source))
                    })
                    .count(),
                engine_answers_correction: engine_hits(conn, correction.word())
                    .contains(&id_of(correction)),
                retracted_payload_rows: history
                    .retracted
                    .iter()
                    .filter(of_class)
                    .map(|(source, _, _)| payload_rows(conn, &source.text))
                    .sum(),
            });
            Ok(())
        })
        .unwrap();
    seen.unwrap()
}

fn line(omission: Omission, class: OccurrenceClass, applied: &str, seen: &Seen) -> String {
    format!(
        "| {} | {} | {} | {} | {:?} | {} | {} | {} | {} | {} | {} | {} | {} |",
        omission.name(),
        class.code(),
        applied,
        seen.checkpoint,
        seen.status,
        seen.coverage_live
            .map_or("unavailable".to_string(), |live| format!(
                "available, live {live}"
            )),
        seen.coverage_missing_without_pending
            .map_or("-".to_string(), |n| n.to_string()),
        if seen.pages_verified { "ok" } else { "refused" },
        seen.surplus,
        seen.missing,
        seen.engine_answers_retracted,
        if seen.engine_answers_correction {
            "yes"
        } else {
            "no"
        },
        seen.retracted_payload_rows,
    )
}

const HEADER: &str = "| left out | class | apply | checkpoint | batch_status | coverage observation | missing without pending | verify_pages | live, not authorized | authorized, not live | retracted texts the engine answers | engine answers the correction | payload rows of retracted texts |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|";

/// The window of `omission` for `class`, applied to a fresh family through `apply_window`, and what stands behind it.
fn run<E>(
    omission: Omission,
    class: OccurrenceClass,
    mut apply_window: impl FnMut(&SqliteStore, &History, &ProjectionBatch<'_>) -> Result<(), E>,
) -> (Result<(), E>, Seen) {
    let dir = tempfile::tempdir().unwrap();
    let history = history(&OccurrenceClass::ALL);
    let store = built(dir.path(), &history);
    let (rows, invalidations) = window(&history, omission, class);
    let arena = Arena::new(&rows);
    let fields = arena.borrow();
    let batch = ProjectionBatch {
        identity: mutation(WINDOW_END),
        records: records(&rows, &arena, &fields),
        invalidations,
        generation_id: Some(GENERATION),
    };
    let applied = apply_window(&store, &history, &batch);
    let seen = see(&store, &history, class, &batch);
    (applied, seen)
}

/// Today's writer takes each of the 30 windows, moves the checkpoint to the window's end and leaves every check the
/// family has of itself green, while the family's live set is no longer what the kernel holds live.
#[test]
fn todays_writer_applies_a_window_that_leaves_out_a_retraction_or_a_row() {
    println!("{HEADER}");
    let (mut planted, mut unnoticed) = (0, 0);
    for class in OccurrenceClass::ALL {
        for omission in [Omission::Nothing].into_iter().chain(Omission::PLANTED) {
            let (applied, seen) = run(omission, class, |store, _, batch| {
                apply(store, batch, 2).map(|_| ())
            });
            let word = if applied.is_ok() { "Ok" } else { "refused" };
            println!("{}", line(omission, class, word, &seen));
            if omission == Omission::Nothing {
                assert_eq!((seen.surplus, seen.missing), (0, 0));
                assert!(seen.engine_answers_correction);
                continue;
            }
            planted += 1;
            assert!(seen.surplus + seen.missing > 0, "{omission:?} {class:?}");
            let noticed = applied.is_err()
                || seen.checkpoint != WINDOW_END
                || seen.status != BatchStatus::Applied
                || seen.coverage_live.is_none()
                || seen.coverage_missing_without_pending != Some(0)
                || !seen.pages_verified;
            if !noticed {
                unnoticed += 1;
            }
        }
    }
    println!("planted {planted}; applied with every check of the family green: {unnoticed}");
    assert_eq!((planted, unnoticed), (30, 30));
}

fn apply_verified(
    store: &SqliteStore,
    batch: &ProjectionBatch<'_>,
    now: i64,
    stated: &LiveSet,
) -> Result<retrieval::batch::BatchOutcome, VerifiedBatchError> {
    let mut outcome = None;
    let _ = store.with_conn_fenced(|conn| {
        let result = apply_batch_verified(conn, batch, bounds(), now, stated);
        let failed = result.is_err();
        outcome = Some(result);
        if failed {
            Err(rusqlite::Error::QueryReturnedNoRows)
        } else {
            Ok(())
        }
    });
    outcome.unwrap()
}

/// What the kernel holds live at the window's end, as it would state it: a count and a sum for each class.
fn stated(history: &History) -> LiveSet {
    let retracted: BTreeSet<String> = history.retracted.iter().map(|(s, _, _)| id_of(s)).collect();
    let live: Vec<(OccurrenceClass, String)> = history
        .built
        .iter()
        .chain(&history.arrived)
        .map(|source| (source.class, id_of(source)))
        .filter(|(_, id)| !retracted.contains(id))
        .collect();
    LiveSet::of(live.iter().map(|(class, id)| (*class, id.as_str()))).unwrap()
}

fn kept_and_scanned(store: &SqliteStore) -> (LiveSet, LiveSet) {
    let mut sets = None;
    store
        .with_conn(|conn| {
            sets = Some((
                live_set::kept(conn).unwrap(),
                live_set::scanned(conn).unwrap(),
            ));
            Ok(())
        })
        .unwrap();
    sets.unwrap()
}

/// The same 30 windows through the statement: each is refused with the class it left something out of, the checkpoint
/// stays at the build and the family holds what it held; the whole window is applied.
#[test]
fn the_live_set_statement_refuses_each_window_that_leaves_out_a_retraction_or_a_row() {
    println!(
        "| left out | class | apply_batch_verified | checkpoint | family as built |\n|---|---|---|---|---|"
    );
    let (mut planted, mut refused) = (0, 0);
    for class in OccurrenceClass::ALL {
        for omission in [Omission::Nothing].into_iter().chain(Omission::PLANTED) {
            let mut as_built = false;
            let (applied, seen) = run(omission, class, |store, history, batch| {
                let before = kept_and_scanned(store);
                let applied = apply_verified(store, batch, 2, &stated(history)).map(|_| ());
                let after = kept_and_scanned(store);
                assert_eq!(after.0, after.1, "the kept set is the scanned one");
                as_built = before == after;
                applied
            });
            let word = match &applied {
                Ok(()) => "Ok".to_string(),
                Err(VerifiedBatchError::LiveSet(mismatch)) => format!(
                    "refused: {} states {} live, the family would hold {}",
                    mismatch.class, mismatch.stated, mismatch.kept
                ),
                Err(other) => format!("refused: {other}"),
            };
            println!(
                "| {} | {} | {word} | {} | {} |",
                omission.name(),
                class.code(),
                seen.checkpoint,
                if as_built { "yes" } else { "no" }
            );
            if omission == Omission::Nothing {
                assert_eq!(applied, Ok(()));
                assert_eq!(
                    (seen.checkpoint, seen.surplus, seen.missing),
                    (WINDOW_END, 0, 0)
                );
                continue;
            }
            planted += 1;
            if let Err(VerifiedBatchError::LiveSet(mismatch)) = &applied {
                assert_eq!(mismatch.class, class.code());
                assert_eq!(seen.checkpoint, BUILT_AT);
                assert!(as_built);
                refused += 1;
            }
        }
    }
    println!("planted {planted}; refused at the window they belong to: {refused}");
    assert_eq!((planted, refused), (30, 30));
}

/// The kept set equals a scan of the rows behind the build, the window, a replay of the window, a replay of the
/// build as an older prefix, and the reclaiming of the tombstoned messages; and the statement admits each replay.
#[test]
fn the_kept_set_equals_a_scan_through_a_window_its_replays_and_message_cleanup() {
    let dir = tempfile::tempdir().unwrap();
    let history = history(&OccurrenceClass::ALL);
    let store = built(dir.path(), &history);
    let built_ids: Vec<(OccurrenceClass, String)> = history
        .built
        .iter()
        .map(|source| (source.class, id_of(source)))
        .collect();
    let at_build = LiveSet::of(built_ids.iter().map(|(c, id)| (*c, id.as_str()))).unwrap();
    assert_eq!(kept_and_scanned(&store), (at_build, at_build));
    assert_eq!(at_build.class(OccurrenceClass::Messages).live, 3);

    let (rows, invalidations) = window(&history, Omission::Nothing, OccurrenceClass::Messages);
    let arena = Arena::new(&rows);
    let fields = arena.borrow();
    let batch = ProjectionBatch {
        identity: mutation(WINDOW_END),
        records: records(&rows, &arena, &fields),
        invalidations,
        generation_id: Some(GENERATION),
    };
    let at_end = stated(&history);
    assert_ne!(at_end, at_build);
    for replay in 0..3 {
        let outcome = apply_verified(&store, &batch, 2 + replay, &at_end).unwrap();
        assert_eq!(outcome.rows_inserted, if replay == 0 { 6 } else { 0 });
        assert_eq!(kept_and_scanned(&store), (at_end, at_end));
    }

    // The build again: it ends below the checkpoint, runs no statement and is not compared with its own end.
    let arena = Arena::new(&history.built);
    let fields = arena.borrow();
    let build = ProjectionBatch {
        identity: mutation(BUILT_AT),
        records: records(&history.built, &arena, &fields),
        invalidations: Vec::new(),
        generation_id: Some(GENERATION),
    };
    assert!(
        apply_verified(&store, &build, 9, &at_build)
            .unwrap()
            .older_prefix
    );
    assert_eq!(kept_and_scanned(&store), (at_end, at_end));

    // The job rows of the tombstoned messages go as the identity sweep takes them, then the cleanup reclaims the two
    // tombstoned messages. Neither was live, so the set stands.
    let mut reclaimed = 0;
    store
        .with_conn_fenced(|conn| {
            conn.execute(
                "DELETE FROM embedding_jobs WHERE occurrence_id IN (SELECT occurrence_id FROM occurrence_tombstones)",
                [],
            )?;
            let page = retrieval::message_cleanup::candidates(
                conn,
                KERNEL,
                WINDOW_END,
                None,
                NonZeroUsize::new(64).unwrap(),
            )
            .unwrap();
            reclaimed = retrieval::message_cleanup::reclaim(conn, KERNEL, &page.candidates, WINDOW_END)
                .unwrap()
                .occurrences;
            Ok(())
        })
        .unwrap();
    assert_eq!(reclaimed, 2);
    assert_eq!(kept_and_scanned(&store), (at_end, at_end));
}
