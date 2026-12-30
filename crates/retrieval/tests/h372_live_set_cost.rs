//! Outside seat h372 (explore, fields): what the kept live set costs the writer and what the comparison costs, timed
//! on the host that runs it. A measurement of one operation, ignored by default:
//! `cargo test -p retrieval --release --locked --test h372_live_set_cost -- --ignored --nocapture --test-threads=1`.

use std::num::NonZeroUsize;
use std::path::Path;
use std::time::{Duration, Instant};

use kernel::Sensitivity;
use kernel::source_identity::{Occurrence, OccurrenceClass};
use retrieval::batch::{
    BatchBounds, Invalidation, MutationIdentity, ProjectionBatch, VectorGeneration, apply_batch,
    register_generation,
};
use retrieval::live_set::{self, LiveSet};
use retrieval::{
    OccurrenceRecord, Payload, PersistBounds, ProjectionIdentity, Tombstone, TombstoneReason,
    install_identity,
};
use storage::{Isolation, SqliteStore, StorageBackend, StorageDescriptor, open_sqlite};

const HOLD: &str = "hold-1";
const GENERATION: &str = "gen-1";
const KERNEL: &str = "kernel-1";
const DIGEST: &str = "0000000000000000000000000000000000000000000000000000000000000000";
const BUILT_AT: i64 = 10;
/// Rows one batch carries: the bound of the fixture below, not a figure of the product.
const BATCH_ROWS: usize = 4096;

fn open(dir: &Path) -> SqliteStore {
    let store = open_sqlite(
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
    .unwrap();
    store
        .with_conn_fenced(|conn| {
            install_identity(
                conn,
                &ProjectionIdentity {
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
                },
                1,
            )
            .unwrap();
            register_generation(
                conn,
                &VectorGeneration {
                    generation_id: GENERATION.to_string(),
                    embedding_model: "model-a".to_string(),
                    tokenizer_fingerprint: "fp-a".to_string(),
                    vector_dimension: 8,
                    generation_epoch: 1,
                },
                1,
            )
            .unwrap();
            Ok(())
        })
        .unwrap();
    store
}

fn bounds() -> BatchBounds {
    BatchBounds {
        persist: PersistBounds {
            max_records: NonZeroUsize::new(BATCH_ROWS).unwrap(),
            max_payload_bytes: NonZeroUsize::new(4096).unwrap(),
            max_tuple_bytes: NonZeroUsize::new(2048).unwrap(),
        },
        max_source_bytes: NonZeroUsize::new(1 << 24).unwrap(),
        max_local_mutations: NonZeroUsize::new(2 * BATCH_ROWS).unwrap(),
        max_pending: NonZeroUsize::new(1 << 24).unwrap(),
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

/// Source `index`: its class by turns, an identity of its own and a text of about fifty bytes.
struct Source {
    class: OccurrenceClass,
    identity: Vec<(String, String)>,
    text: String,
    created: i64,
}

fn source(index: usize, created: i64) -> Source {
    let class = OccurrenceClass::ALL[index % OccurrenceClass::ALL.len()];
    let key = format!("{index:08}");
    let pairs: Vec<(&str, String)> = match class {
        OccurrenceClass::Messages => vec![
            ("project_id", "proj-a".into()),
            ("harness", "pi".into()),
            ("session_id", "sess-01".into()),
            ("message_id", format!("msg-{key}")),
            ("block_index", "0".into()),
        ],
        OccurrenceClass::CanonicalClaims => vec![("object_id", format!("obj-{key}"))],
        OccurrenceClass::PromotedMemory => vec![("decision_object_id", format!("dec-{key}"))],
        OccurrenceClass::GitCommits => vec![
            ("repository_id", "repo-a".into()),
            ("object_format", "sha1".into()),
            ("oid", format!("{key:0>40}")),
        ],
        OccurrenceClass::RawToolSpans => vec![
            ("project_id", "proj-a".into()),
            ("harness", "pi".into()),
            ("session_id", "sess-01".into()),
            ("parent_message_id", "msg-2".into()),
            ("tool_call_id", format!("call-{key}")),
            ("result_revision", "1".into()),
            ("block_index", "0".into()),
        ],
        OccurrenceClass::RepositoryDocuments => vec![
            ("project_id", "proj-a".into()),
            ("repository_id", "repo-a".into()),
            ("relative_path", format!("docs/{key}.md")),
        ],
    };
    Source {
        class,
        identity: pairs
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect(),
        text: format!(
            "note {index} about module{} and step{} zq{index}",
            index % 97,
            index % 13
        ),
        created,
    }
}

fn borrow(sources: &[Source]) -> Vec<Vec<(&str, &str)>> {
    sources
        .iter()
        .map(|s| {
            s.identity
                .iter()
                .map(|(n, v)| (n.as_str(), v.as_str()))
                .collect()
        })
        .collect()
}

fn occurrence<'a>(source: &'a Source, fields: &'a [(&'a str, &'a str)]) -> Occurrence<'a> {
    Occurrence {
        class: source.class.code(),
        identity: fields,
        revision: "1",
        representation: source.class.representations()[0],
        span: None,
    }
}

fn id_of(source: &Source) -> String {
    let fields: Vec<(&str, &str)> = source
        .identity
        .iter()
        .map(|(n, v)| (n.as_str(), v.as_str()))
        .collect();
    kernel::source_identity::encode_preserving_span(&occurrence(source, &fields))
        .unwrap()
        .occurrence_id
}

fn batch<'a>(
    sources: &'a [Source],
    fields: &'a [Vec<(&'a str, &'a str)>],
    invalidations: Vec<Invalidation>,
    through: i64,
) -> ProjectionBatch<'a> {
    ProjectionBatch {
        identity: mutation(through),
        records: sources
            .iter()
            .zip(fields)
            .map(|(source, fields)| OccurrenceRecord {
                occurrence: occurrence(source, fields),
                payload: Payload::Whole(&source.text),
                domain_id: "domain",
                sensitivity: Sensitivity::Normal,
                source_object_id: "object",
                source_evidence_id: "evidence",
                source_artifact_digest: DIGEST,
                created_commit_seq: source.created,
            })
            .collect(),
        invalidations,
        generation_id: Some(GENERATION),
    }
}

/// A family of `rows` sources built at `BUILT_AT`, and the sources.
fn built(dir: &Path, rows: usize) -> (SqliteStore, Vec<Source>) {
    let store = open(dir);
    let sources: Vec<Source> = (0..rows).map(|index| source(index, 2)).collect();
    for chunk in sources.chunks(BATCH_ROWS) {
        let fields = borrow(chunk);
        let batch = batch(chunk, &fields, Vec::new(), BUILT_AT);
        store
            .with_conn_fenced(|conn| {
                apply_batch(conn, &batch, bounds(), 1).unwrap();
                Ok(())
            })
            .unwrap();
    }
    (store, sources)
}

fn median(samples: &mut [Duration]) -> Duration {
    samples.sort();
    samples[samples.len() / 2]
}

fn micros(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e6
}

/// One window of `rows` new rows and `invalidations` invalidations applied to a fresh family of 4,096 rows, with the
/// set kept and unkept by turns (unkept, kept, kept, unkept), 30 turns: the two halves of each arm say how far one
/// build parts from itself, and the arms' medians say what keeping the set costs the writer.
fn window_cost(rows: usize, invalidations: usize) {
    const TURNS: usize = 30;
    // Arm by position in a turn: unkept a, kept a, kept b, unkept b.
    let mut arms: [Vec<Duration>; 4] = Default::default();
    for _ in 0..TURNS {
        for (arm, unkept) in [true, false, false, true].into_iter().enumerate() {
            live_set::leave_unkept_for_test(unkept);
            let dir = tempfile::tempdir().unwrap();
            let (store, sources) = built(dir.path(), 4096);
            let arrived: Vec<Source> = (0..rows)
                .map(|index| source(1_000_000 + index, 15))
                .collect();
            let fields = borrow(&arrived);
            let invalidations = sources[..invalidations]
                .iter()
                .map(|source| Invalidation {
                    occurrence_id: id_of(source),
                    tombstone: Tombstone {
                        invalidated_commit_seq: 16,
                        reason: TombstoneReason::Retired,
                    },
                })
                .collect();
            let window = batch(&arrived, &fields, invalidations, 20);
            let started = Instant::now();
            store
                .with_conn_fenced(|conn| {
                    apply_batch(conn, &window, bounds(), 2).unwrap();
                    Ok(())
                })
                .unwrap();
            arms[arm].push(started.elapsed());
        }
    }
    live_set::leave_unkept_for_test(false);
    let [mut unkept_a, mut kept_a, mut kept_b, mut unkept_b] = arms;
    let halves = [
        median(&mut unkept_a),
        median(&mut kept_a),
        median(&mut kept_b),
        median(&mut unkept_b),
    ];
    let mut unkept: Vec<Duration> = unkept_a.into_iter().chain(unkept_b).collect();
    let mut kept: Vec<Duration> = kept_a.into_iter().chain(kept_b).collect();
    let (unkept_median, kept_median) = (median(&mut unkept), median(&mut kept));
    println!(
        "window of {rows} rows and {invalidations} invalidations over 4096 rows, {} samples an arm",
        unkept.len()
    );
    println!(
        "unkept: median {:.0} us (halves {:.0} and {:.0}), min {:.0}, max {:.0}",
        micros(unkept_median),
        micros(halves[0]),
        micros(halves[3]),
        micros(unkept[0]),
        micros(unkept[unkept.len() - 1])
    );
    println!(
        "kept:   median {:.0} us (halves {:.0} and {:.0}), min {:.0}, max {:.0}",
        micros(kept_median),
        micros(halves[1]),
        micros(halves[2]),
        micros(kept[0]),
        micros(kept[kept.len() - 1])
    );
    println!(
        "kept less unkept: {:+.0} us a window, {:+.2} percent; one build against itself: {:+.2} and {:+.2} percent",
        micros(kept_median) - micros(unkept_median),
        100.0 * (micros(kept_median) / micros(unkept_median) - 1.0),
        100.0 * (micros(halves[3]) / micros(halves[0]) - 1.0),
        100.0 * (micros(halves[2]) / micros(halves[1]) - 1.0),
    );
}

/// Three windows: the mixed one, one of rows alone and one of invalidations alone, so the cost of keeping the set can
/// be laid to its two parts.
#[test]
#[ignore = "a timing of one operation; see the head of this file"]
fn what_keeping_the_set_costs_one_window() {
    window_cost(256, 64);
    window_cost(256, 0);
    window_cost(0, 256);
}

/// The comparison at a window's end, at three sizes of a family: the kept set read and held against the stated one,
/// beside the same set read from the rows by a scan, 21 times each.
#[test]
#[ignore = "a timing of one operation; see the head of this file"]
fn what_the_comparison_costs_beside_a_scan() {
    println!(
        "| live rows | kept set, read and compared (us, median of 21) | scan of the rows, read and compared (us, median of 21) | scan over kept |"
    );
    println!("|---|---|---|---|");
    for rows in [1_000usize, 10_000, 100_000] {
        let dir = tempfile::tempdir().unwrap();
        let (store, sources) = built(dir.path(), rows);
        let ids: Vec<(OccurrenceClass, String)> =
            sources.iter().map(|s| (s.class, id_of(s))).collect();
        let stated = LiveSet::of(ids.iter().map(|(class, id)| (*class, id.as_str()))).unwrap();
        let (mut kept, mut scanned) = (Vec::new(), Vec::new());
        store
            .with_conn(|conn| {
                for _ in 0..21 {
                    let started = Instant::now();
                    let set = live_set::kept(conn).unwrap();
                    assert_eq!(set.first_difference(&stated), None);
                    kept.push(started.elapsed());
                    let started = Instant::now();
                    let set = live_set::scanned(conn).unwrap();
                    assert_eq!(set.first_difference(&stated), None);
                    scanned.push(started.elapsed());
                }
                Ok(())
            })
            .unwrap();
        let (kept, scanned) = (median(&mut kept), median(&mut scanned));
        println!(
            "| {rows} | {:.1} | {:.0} | {:.0} |",
            micros(kept),
            micros(scanned),
            micros(scanned) / micros(kept)
        );
    }
}
