//! Seat h543 (outside, explore, fields), for the source's statement O3.1. Research alone: this file stands on the
//! seat's own branch and no ticket lands it.
//!
//! It builds a search family's file by the crate's own batch road, ends one row of it as the catch-up does (a
//! tombstone), and then reads the file the way a database's forensic tool would: the bytes of the main file and of
//! its write-ahead log, the pages on the free list, and the terms that the FTS5 index keeps in its segments, decoded
//! from `lexical_data` with their prefix compression. Each state is printed as one line of a table.

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use kernel::Sensitivity;
use kernel::source_identity::Occurrence;
use retrieval::batch::{
    BatchBounds, Invalidation, MutationIdentity, ProjectionBatch, VectorGeneration, apply_batch,
    register_generation,
};
use retrieval::{
    OccurrenceRecord, Payload, PersistBounds, ProjectionIdentity, Tombstone, TombstoneReason,
    install_identity,
};
use rusqlite::params;
use sha2::{Digest, Sha256};
use storage::{Isolation, SqliteStore, StorageBackend, StorageDescriptor, open_sqlite};

const HOLD: &str = "hold-1";
const KERNEL: &str = "kernel-1";
const GENERATION: &str = "gen-1";
const DIMENSION: u32 = 8;

/// The word that only the ended text holds. A live row holds [`TWIN_WORD`], which sorts just ahead of it, so FTS5
/// stores this one as a prefix length and one byte.
const ENDED_WORD: &str = "quixomblatte";
const TWIN_WORD: &str = "quixomblatta";
/// A second word of the ended text alone, with no neighbour that shares a prefix of more than a letter.
const LONE_WORD: &str = "zorvexquill";

fn ended_text() -> String {
    format!("the vault phrase {ENDED_WORD} opens the {LONE_WORD} mill after dusk")
}

fn twin_text() -> String {
    format!("the ledger word {TWIN_WORD} stays with the harbour crew")
}

fn db_path(dir: &Path) -> PathBuf {
    dir.join("search").join("search.sqlite")
}

fn open(dir: &Path) -> SqliteStore {
    open_sqlite(
        &StorageDescriptor {
            module_id: "eidnara-test".to_string(),
            storage_namespace: "search-projection".to_string(),
            isolation: Isolation::Module,
            backend: StorageBackend::Sqlite {
                path: db_path(dir).to_string_lossy().into_owned(),
            },
        },
        retrieval::BASELINE,
    )
    .unwrap()
}

fn bounds() -> BatchBounds {
    BatchBounds {
        persist: PersistBounds {
            max_records: NonZeroUsize::new(1024).unwrap(),
            max_payload_bytes: NonZeroUsize::new(1 << 22).unwrap(),
            max_tuple_bytes: NonZeroUsize::new(4096).unwrap(),
        },
        max_source_bytes: NonZeroUsize::new(1 << 22).unwrap(),
        max_local_mutations: NonZeroUsize::new(4096).unwrap(),
        max_pending: NonZeroUsize::new(1 << 20).unwrap(),
    }
}

fn mutation(through: i64) -> MutationIdentity {
    MutationIdentity {
        kernel_incarnation_id: KERNEL.to_string(),
        hold_id: HOLD.to_string(),
        snapshot_commit_seq: 1,
        through_commit_seq: through,
    }
}

fn generation() -> VectorGeneration {
    VectorGeneration {
        generation_id: GENERATION.to_string(),
        embedding_model: "model-a".to_string(),
        tokenizer_fingerprint: "fp-a".to_string(),
        vector_dimension: DIMENSION,
        generation_epoch: 1,
    }
}

/// One source row of the family: a captured message or a memory's claim.
#[derive(Clone)]
struct Row {
    class: &'static str,
    key: String,
    text: String,
}

impl Row {
    fn new(class: &'static str, key: &str, text: String) -> Self {
        Self {
            class,
            key: key.to_string(),
            text,
        }
    }

    fn identity(&self) -> Vec<(&'static str, String)> {
        match self.class {
            "messages" => vec![
                ("project_id", "proj-a".to_string()),
                ("harness", "opencode".to_string()),
                ("session_id", "sess-01".to_string()),
                ("message_id", format!("msg-{}", self.key)),
                ("block_index", "0".to_string()),
            ],
            "canonical_claims" => vec![("object_id", format!("obj-{}", self.key))],
            other => panic!("{other}"),
        }
    }

    fn representation(&self) -> &'static str {
        match self.class {
            "messages" => "text",
            _ => "decision_summary",
        }
    }

    fn occurrence_id(&self) -> String {
        let identity = self.identity();
        let borrowed: Vec<(&str, &str)> = identity.iter().map(|(n, v)| (*n, v.as_str())).collect();
        kernel::source_identity::encode_preserving_span(&Occurrence {
            class: self.class,
            identity: &borrowed,
            revision: "1",
            representation: self.representation(),
            span: None,
        })
        .unwrap()
        .occurrence_id
    }

    /// A made-up unit vector of this row: eight values from the text's SHA-256, so equal texts give equal vectors.
    fn vector(&self) -> Vec<f32> {
        let digest = Sha256::digest(self.text.as_bytes());
        let raw: Vec<f32> = digest[..DIMENSION as usize]
            .iter()
            .map(|byte| f32::from(*byte) - 127.5)
            .collect();
        let norm = raw.iter().map(|value| value * value).sum::<f32>().sqrt();
        raw.iter().map(|value| value / norm).collect()
    }
}

/// A small deterministic generator, so that two runs build the same file.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn word(&mut self) -> String {
        const SYLLABLES: [&str; 24] = [
            "ba", "de", "fi", "go", "hu", "ka", "le", "mi", "no", "pu", "ra", "se", "ti", "vo",
            "wu", "ya", "bre", "dro", "fli", "gra", "kle", "pro", "ste", "tri",
        ];
        let count = 2 + (self.next() % 3) as usize;
        (0..count)
            .map(|_| SYLLABLES[(self.next() % 24) as usize])
            .collect()
    }

    fn sentence(&mut self, words: usize) -> String {
        (0..words)
            .map(|_| self.word())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// `count` filler rows of `class`, each a sentence of twelve made-up words that hold none of the three needles.
fn filler(class: &'static str, count: usize, seed: u64) -> Vec<Row> {
    let mut lcg = Lcg(seed);
    (0..count)
        .map(|index| Row::new(class, &format!("fill-{index:06}"), lcg.sentence(12)))
        .collect()
}

fn install(store: &SqliteStore) {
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
                    vector_dimension: DIMENSION,
                    generation_epoch: 1,
                },
                1,
            )
            .unwrap();
            register_generation(conn, &generation(), 1).unwrap();
            Ok(())
        })
        .unwrap();
}

/// Applies `rows` in batches of 512, the first through commit `first`, and returns the last commit applied. With
/// `vectors` each row's vector is stored and its job marked embedded in the batch's transaction, as the dense
/// fixture of this crate's tests does.
fn apply_rows(store: &SqliteStore, rows: &[Row], first: i64, vectors: bool) -> i64 {
    let mut through = first - 1;
    for chunk in rows.chunks(512) {
        through += 1;
        let identities: Vec<Vec<(&str, String)>> = chunk.iter().map(Row::identity).collect();
        let borrowed: Vec<Vec<(&str, &str)>> = identities
            .iter()
            .map(|identity| identity.iter().map(|(n, v)| (*n, v.as_str())).collect())
            .collect();
        let records: Vec<OccurrenceRecord<'_>> = chunk
            .iter()
            .zip(&borrowed)
            .map(|(row, identity)| OccurrenceRecord {
                occurrence: Occurrence {
                    class: row.class,
                    identity,
                    revision: "1",
                    representation: row.representation(),
                    span: None,
                },
                payload: Payload::Whole(&row.text),
                domain_id: "domain",
                sensitivity: Sensitivity::Normal,
                source_object_id: &row.key,
                source_evidence_id: &row.key,
                source_artifact_digest:
                    "0000000000000000000000000000000000000000000000000000000000000000",
                created_commit_seq: through,
            })
            .collect();
        store
            .with_conn_fenced(|conn| {
                apply_batch(
                    conn,
                    &ProjectionBatch {
                        identity: mutation(through),
                        records,
                        invalidations: Vec::new(),
                        generation_id: Some(GENERATION),
                    },
                    bounds(),
                    through,
                )
                .unwrap();
                if vectors {
                    for row in chunk {
                        conn.execute(
                            "INSERT INTO occurrence_vectors(occurrence_id,generation_id,vector,vector_dimension,input_bytes,input_tokens,completed_at) VALUES (?1,?2,?3,?4,1,1,1)",
                            params![row.occurrence_id(), GENERATION, retrieval::vectors::encode(&row.vector()), DIMENSION],
                        )?;
                        conn.execute(
                            "UPDATE embedding_jobs SET state='embedded' WHERE occurrence_id=?1",
                            [row.occurrence_id()],
                        )?;
                    }
                }
                Ok(())
            })
            .unwrap();
    }
    through
}

/// Ends `rows` at commit `through` with `reason`, as one window of the catch-up does, and removes their job rows as
/// the identity sweep would ahead of a cleanup.
fn end_rows(store: &SqliteStore, rows: &[&Row], through: i64, reason: TombstoneReason) {
    store
        .with_conn_fenced(|conn| {
            apply_batch(
                conn,
                &ProjectionBatch {
                    identity: mutation(through),
                    records: Vec::new(),
                    invalidations: rows
                        .iter()
                        .map(|row| Invalidation {
                            occurrence_id: row.occurrence_id(),
                            tombstone: Tombstone {
                                invalidated_commit_seq: through,
                                reason,
                            },
                        })
                        .collect(),
                    generation_id: Some(GENERATION),
                },
                bounds(),
                through,
            )
            .unwrap();
            for row in rows {
                conn.execute(
                    "DELETE FROM embedding_jobs WHERE occurrence_id=?1",
                    [row.occurrence_id()],
                )?;
            }
            Ok(())
        })
        .unwrap();
}

/// How often `needle` stands in `hay`, counted without overlap.
fn count_in(hay: &[u8], needle: &[u8]) -> usize {
    if needle.is_empty() || hay.len() < needle.len() {
        return 0;
    }
    let (mut at, mut hits) = (0, 0);
    while at + needle.len() <= hay.len() {
        if hay[at] == needle[0] && hay[at..at + needle.len()] == *needle {
            hits += 1;
            at += needle.len();
        } else {
            at += 1;
        }
    }
    hits
}

fn file_bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap_or_default()
}

fn wal_path(dir: &Path) -> PathBuf {
    let mut name = db_path(dir).into_os_string();
    name.push("-wal");
    PathBuf::from(name)
}

/// One SQLite varint as FTS5 writes it: seven bits a byte, most significant first, and a ninth byte of eight bits.
fn varint(bytes: &[u8], at: &mut usize) -> Option<u64> {
    let mut value = 0u64;
    for index in 0..9 {
        let byte = *bytes.get(*at)?;
        *at += 1;
        if index == 8 {
            return Some((value << 8) | u64::from(byte));
        }
        value = (value << 7) | u64::from(byte & 0x7f);
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

/// The terms that one FTS5 segment leaf holds, whole. The page's footer lists where each term starts; the first term
/// of a page is stored whole and each later one as the count of bytes it shares with the term before it and its own
/// last bytes, so a term's bytes need not stand on the page in one piece.
fn leaf_terms(block: &[u8]) -> Vec<Vec<u8>> {
    let mut terms = Vec::new();
    if block.len() < 4 {
        return terms;
    }
    let footer = usize::from(u16::from_be_bytes([block[2], block[3]]));
    if footer > block.len() {
        return terms;
    }
    let (mut at, mut offset) = (footer, 0usize);
    let mut previous: Vec<u8> = Vec::new();
    while at < block.len() {
        let Some(delta) = varint(block, &mut at) else {
            break;
        };
        offset += delta as usize;
        let mut cursor = offset;
        let keep = if terms.is_empty() {
            0
        } else {
            match varint(block, &mut cursor) {
                Some(keep) => keep as usize,
                None => break,
            }
        };
        let Some(new) = varint(block, &mut cursor) else {
            break;
        };
        let new = new as usize;
        if keep > previous.len() || cursor + new > footer {
            break;
        }
        let mut term = previous[..keep].to_vec();
        term.extend_from_slice(&block[cursor..cursor + new]);
        previous.clone_from(&term);
        terms.push(term);
    }
    terms
}

/// Every segment leaf of the `lexical` index: the rows of `lexical_data` whose id names a segment and no doclist
/// index (FTS5 packs the segment id above bit 37, the doclist-index flag at bit 36 and the page number below).
fn segment_leaves(store: &SqliteStore) -> Vec<Vec<u8>> {
    store
        .with_conn(|conn| {
            conn.prepare("SELECT id, block FROM lexical_data")?
                .query_map([], |row| {
                    Ok((row.get::<_, i64>(0)?, row.get::<_, Vec<u8>>(1)?))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .unwrap()
        .into_iter()
        .filter(|(id, _)| (id >> 37) >= 1 && (id >> 36) & 1 == 0)
        .map(|(_, block)| block)
        .collect()
}

/// For one word: in how many segment entries the reader finds it as a term, and how often its bytes stand whole in
/// the segment leaves, which is what a plain search of the file can see of the index.
fn in_segments(leaves: &[Vec<u8>], word: &str) -> (usize, usize) {
    let mut term = vec![b'0'];
    term.extend_from_slice(word.as_bytes());
    let decoded = leaves
        .iter()
        .flat_map(|leaf| leaf_terms(leaf))
        .filter(|found| *found == term)
        .count();
    let plain = leaves
        .iter()
        .map(|leaf| count_in(leaf, word.as_bytes()))
        .sum();
    (decoded, plain)
}

/// What one look at the family finds of the ended row.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Look {
    /// Rows that `lexical MATCH` answers for the ended word.
    matched: i64,
    /// Rows of `occurrences`, `payloads` (by its bytes), `occurrence_vectors` and `occurrence_tombstones`.
    occurrence: i64,
    payload: i64,
    vector: i64,
    tombstone: i64,
    free_pages: i64,
    pages: i64,
    /// Segment entries whose decoded term is the ended word, and the lone word.
    terms_decoded: (usize, usize),
    /// The same two words as whole bytes inside the segment leaves.
    terms_plain: (usize, usize),
    /// Hits in the main file and in the log: the whole text, the ended word, the lone word, the text's SHA-256 in
    /// hex and raw, the vector's bytes.
    main: [usize; 6],
    log: [usize; 6],
}

fn needles(ended: &Row) -> [Vec<u8>; 6] {
    let digest = Sha256::digest(ended.text.as_bytes());
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    [
        ended.text.as_bytes().to_vec(),
        ENDED_WORD.as_bytes().to_vec(),
        LONE_WORD.as_bytes().to_vec(),
        hex.into_bytes(),
        digest.to_vec(),
        retrieval::vectors::encode(&ended.vector()),
    ]
}

fn look(store: &SqliteStore, dir: &Path, ended: &Row) -> Look {
    let id = ended.occurrence_id();
    let (matched, occurrence, payload, vector, tombstone, free_pages, pages) = store
        .with_conn(|conn| {
            let one = |sql: &str, value: &dyn rusqlite::ToSql| -> rusqlite::Result<i64> {
                conn.query_row(sql, [value], |row| row.get(0))
            };
            Ok((
                one(
                    "SELECT count(*) FROM lexical WHERE lexical MATCH ?1",
                    &ENDED_WORD,
                )?,
                one(
                    "SELECT count(*) FROM occurrences WHERE occurrence_id=?1",
                    &id,
                )?,
                one(
                    "SELECT count(*) FROM payloads WHERE bytes=?1",
                    &ended.text.as_bytes(),
                )?,
                one(
                    "SELECT count(*) FROM occurrence_vectors WHERE occurrence_id=?1",
                    &id,
                )?,
                one(
                    "SELECT count(*) FROM occurrence_tombstones WHERE occurrence_id=?1",
                    &id,
                )?,
                conn.query_row("PRAGMA freelist_count", [], |row| row.get(0))?,
                conn.query_row("PRAGMA page_count", [], |row| row.get(0))?,
            ))
        })
        .unwrap();
    let leaves = segment_leaves(store);
    let (ended_decoded, ended_plain) = in_segments(&leaves, ENDED_WORD);
    let (lone_decoded, lone_plain) = in_segments(&leaves, LONE_WORD);
    let (main_bytes, log_bytes) = (file_bytes(&db_path(dir)), file_bytes(&wal_path(dir)));
    let needles = needles(ended);
    let hits =
        |hay: &[u8]| -> [usize; 6] { std::array::from_fn(|index| count_in(hay, &needles[index])) };
    Look {
        matched,
        occurrence,
        payload,
        vector,
        tombstone,
        free_pages,
        pages,
        terms_decoded: (ended_decoded, lone_decoded),
        terms_plain: (ended_plain, lone_plain),
        main: hits(&main_bytes),
        log: hits(&log_bytes),
    }
}

fn line(class: &str, arm: &str, state: &str, look: &Look) -> String {
    let six = |hits: &[usize; 6]| {
        hits.iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join("/")
    };
    format!(
        "| {class} | {arm} | {state} | {} | {}/{}/{}/{} | {}+{} | {}+{} | {} | {} | {} of {} |",
        look.matched,
        look.occurrence,
        look.payload,
        look.vector,
        look.tombstone,
        look.terms_decoded.0,
        look.terms_decoded.1,
        look.terms_plain.0,
        look.terms_plain.1,
        six(&look.main),
        six(&look.log),
        look.free_pages,
        look.pages,
    )
}

const HEADER: &str = "| class | arm | state | MATCH rows | rows: occurrence/payload/vector/tombstone | index terms decoded: ended+lone word | the same as whole bytes in the segments | main file hits: text/ended word/lone word/sha256 hex/sha256 raw/vector | log hits, same order | free pages |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |";

/// How the family's file is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arm {
    /// As the tree stands: SQLite's default for freed space, FTS5's default delete, and a cleanup of `messages`.
    Tip,
    /// The tip's file with the cleanup widened to every class.
    TipWide,
    /// `secure_delete` on the connection and the cleanup widened to every class.
    Zeroing,
    /// The same, and FTS5's `secure-delete` option on the index.
    ZeroingAndTerms,
}

impl Arm {
    const ALL: [Self; 4] = [
        Self::Tip,
        Self::TipWide,
        Self::Zeroing,
        Self::ZeroingAndTerms,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Tip => "tip",
            Self::TipWide => "tip, cleanup of every class",
            Self::Zeroing => "secure_delete, cleanup of every class",
            Self::ZeroingAndTerms => "secure_delete, FTS5 secure-delete, cleanup of every class",
        }
    }

    fn reach(self) -> retrieval::message_cleanup::Reach {
        match self {
            Self::Tip => retrieval::message_cleanup::Reach::Messages,
            _ => retrieval::message_cleanup::Reach::EveryClass,
        }
    }

    /// Opens a family's file under `dir` as this arm keeps it, with its identity and its vector generation.
    fn open(self, dir: &Path) -> SqliteStore {
        let store = open(dir);
        // The daemon pins three pragmas on the search file's connection (`pin_connection`); the page cache's bound
        // is the one that changes what reaches the file, so the harness pins the same value.
        store
            .with_conn_unfenced(|conn| {
                conn.pragma_update(None, "cache_size", -8192_i64)?; // the daemon's CACHE_KIB
                conn.pragma_update(None, "temp_store", "MEMORY")?;
                if matches!(self, Self::Zeroing | Self::ZeroingAndTerms) {
                    conn.pragma_update(None, "secure_delete", "ON")?;
                }
                Ok(())
            })
            .unwrap();
        install(&store);
        // The arm states FTS5's option either way, so that a walk reads the same whatever a build sets at install.
        store
            .with_conn_fenced(|conn| {
                if self == Self::ZeroingAndTerms {
                    retrieval::lexical::index::take_terms_out_at_delete(conn).unwrap();
                } else {
                    // Written only where the build's install set the option: the tip's own file holds no such row.
                    let set: Option<i64> = conn
                        .query_row(
                            "SELECT v FROM lexical_config WHERE k='secure-delete'",
                            [],
                            |row| row.get(0),
                        )
                        .ok();
                    if set.is_some_and(|value| value != 0) {
                        conn.execute(
                            "INSERT INTO lexical(lexical, rank) VALUES('secure-delete', 0)",
                            [],
                        )?;
                    }
                }
                Ok(())
            })
            .unwrap();
        store
    }

    /// One cleanup over every tombstone at or below `through`, in pages of 256, as the daemon's hook pages it.
    fn cleanup(self, store: &SqliteStore, through: i64) -> usize {
        let mut taken = 0;
        let mut after: Option<String> = None;
        loop {
            let (inspected, last, reclaimed) = store
                .with_conn_fenced(|conn| {
                    let page = retrieval::message_cleanup::candidates_reaching(
                        conn,
                        KERNEL,
                        through,
                        after.as_deref(),
                        NonZeroUsize::new(256).unwrap(),
                        self.reach(),
                    )
                    .unwrap();
                    let reclaimed = retrieval::message_cleanup::reclaim_reaching(
                        conn,
                        KERNEL,
                        &page.candidates,
                        through,
                        self.reach(),
                    )
                    .unwrap();
                    Ok((
                        page.inspected,
                        page.last_occurrence_id,
                        reclaimed.occurrences,
                    ))
                })
                .unwrap();
            taken += reclaimed;
            if inspected == 0 {
                return taken;
            }
            after = last;
        }
    }
}

fn truncate_log(store: &SqliteStore) {
    store
        .with_conn_unfenced(|conn| {
            conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
        })
        .unwrap();
}

/// The rows of one walk: 300 filler rows, the live twin and the row that ends, all of `class`.
fn walk_rows(class: &'static str) -> (Vec<Row>, Row) {
    let mut rows = filler(class, 300, 0x5eed);
    rows.push(Row::new(class, "twin", twin_text()));
    let ended = Row::new(class, "ended", ended_text());
    rows.push(ended.clone());
    (rows, ended)
}

/// One walk of one class under one arm, a line of the table for each state.
fn walk(class: &'static str, arm: Arm, reason: TombstoneReason) -> Vec<(String, Look)> {
    let dir = tempfile::tempdir().unwrap();
    let store = arm.open(dir.path());
    let (rows, ended) = walk_rows(class);
    let mut through = apply_rows(&store, &rows, 2, true);
    truncate_log(&store);
    let mut looks = vec![(
        "live, log truncated".to_string(),
        look(&store, dir.path(), &ended),
    )];

    through += 1;
    end_rows(&store, &[&ended], through, reason);
    looks.push((
        format!("ended ({})", reason.as_str()),
        look(&store, dir.path(), &ended),
    ));

    let taken = arm.cleanup(&store, through);
    looks.push((
        format!("cleaned ({taken} taken)"),
        look(&store, dir.path(), &ended),
    ));

    truncate_log(&store);
    looks.push((
        "cleaned, log truncated".to_string(),
        look(&store, dir.path(), &ended),
    ));

    // Twenty more windows of fifty rows each, so that the index merges its segments as it does in use.
    for window in 0..20 {
        let more: Vec<Row> = filler(class, 50, 0xabc0 + window)
            .into_iter()
            .enumerate()
            .map(|(index, row)| Row::new(class, &format!("more-{window:02}-{index:03}"), row.text))
            .collect();
        through = apply_rows(&store, &more, through + 1, true);
    }
    truncate_log(&store);
    looks.push((
        "1,000 rows later, log truncated".to_string(),
        look(&store, dir.path(), &ended),
    ));
    looks
}

/// A family built anew from the rows that are live behind the end: the product's remedy, as this crate's road makes it.
fn built_anew(class: &'static str) -> Look {
    let dir = tempfile::tempdir().unwrap();
    let store = Arm::Tip.open(dir.path());
    let (rows, ended) = walk_rows(class);
    let live: Vec<Row> = rows.into_iter().filter(|row| row.key != "ended").collect();
    apply_rows(&store, &live, 2, true);
    truncate_log(&store);
    look(&store, dir.path(), &ended)
}

/// Prints the table. Run by name: `cargo test --locked -p retrieval --test h543_ends_in_the_file -- --ignored --nocapture the_table`.
#[test]
#[ignore = "a measurement of the outside seat h543; it prints a table and asserts nothing of the tip"]
fn the_table_of_what_stands_of_an_ended_row_by_state() {
    println!("{HEADER}");
    for (class, reason) in [
        ("canonical_claims", TombstoneReason::Retired),
        ("canonical_claims", TombstoneReason::Purged),
        ("messages", TombstoneReason::EvidenceInvalidated),
    ] {
        for arm in Arm::ALL {
            for (state, look) in walk(class, arm, reason) {
                println!("{}", line(class, arm.name(), &state, &look));
            }
        }
        println!(
            "{}",
            line(
                class,
                "tip",
                "a family built anew from the live rows",
                &built_anew(class)
            )
        );
    }
}

fn list(name: &str, default: &[usize]) -> Vec<usize> {
    match std::env::var(name) {
        Ok(text) => text
            .split(',')
            .filter_map(|it| it.trim().parse().ok())
            .collect(),
        Err(_) => default.to_vec(),
    }
}

fn file_len(path: &Path) -> u64 {
    std::fs::metadata(path).map_or(0, |meta| meta.len())
}

/// Times, for one family of `size` message rows under `arm`: the build by the batch road, one hundred ends of one
/// row each (one window, one transaction, as a catch-up applies an end), one cleanup of what ended, and the
/// checkpoint that truncates the log. Returns the line of the timing table.
fn timed(arm: Arm, size: usize, repeat: usize) -> String {
    const ENDS: usize = 100;
    let dir = tempfile::tempdir().unwrap();
    let store = arm.open(dir.path());
    let rows = filler("messages", size, 0x71ed + repeat as u64);
    let began = std::time::Instant::now();
    let mut through = apply_rows(&store, &rows, 2, true);
    let build = began.elapsed();
    truncate_log(&store);
    // No automatic checkpoint from here on, so that the log's size is the bytes that the ends and the cleanup logged;
    // the checkpoint's own time is measured at the end.
    store
        .with_conn_unfenced(|conn| conn.pragma_update(None, "wal_autocheckpoint", 0_i64))
        .unwrap();
    let built_bytes = file_len(&db_path(dir.path()));

    let step = (size / ENDS).max(1);
    let ending: Vec<&Row> = rows.iter().step_by(step).take(ENDS).collect();
    let mut each: Vec<u128> = Vec::with_capacity(ending.len());
    for row in &ending {
        through += 1;
        let began = std::time::Instant::now();
        end_rows(
            &store,
            &[row],
            through,
            TombstoneReason::EvidenceInvalidated,
        );
        each.push(began.elapsed().as_micros());
    }
    each.sort_unstable();
    let ends_log = file_len(&wal_path(dir.path()));

    let began = std::time::Instant::now();
    let taken = arm.cleanup(&store, through);
    let cleanup = began.elapsed();
    let all_log = file_len(&wal_path(dir.path()));

    let began = std::time::Instant::now();
    truncate_log(&store);
    let checkpoint = began.elapsed();
    format!(
        "| {size} | {} | {repeat} | {:.1} | {} | {} | {} | {:.1} | {} | {} | {} | {:.2} | {} |",
        arm.name(),
        build.as_secs_f64() * 1e3,
        each[each.len() / 2],
        each[each.len() * 9 / 10],
        each[each.len() - 1],
        cleanup.as_secs_f64() * 1e6 / taken.max(1) as f64,
        taken,
        ends_log / ending.len() as u64,
        (all_log - ends_log.min(all_log)) / taken.max(1) as u64,
        checkpoint.as_secs_f64() * 1e3,
        built_bytes,
    )
}

const TIMING_HEADER: &str = "| rows | arm | run | build ms | one end, median us | one end, 90th us | one end, slowest us | cleanup us a row | rows taken | log bytes an end | log bytes a cleaned row | checkpoint ms | file bytes as built |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |";

/// Prints the timing table. Run by name and in a release build:
/// `cargo test --release --locked -p retrieval --test h543_ends_in_the_file -- --ignored --nocapture the_cost`.
/// `H543_SIZES` and `H543_REPEATS` change the sizes (1000,10000,50000) and the runs of each (5).
#[test]
#[ignore = "a measurement of the outside seat h543; it prints a table of times"]
fn the_cost_of_an_end_in_place_beside_a_family_built_anew() {
    let sizes = list("H543_SIZES", &[1_000, 10_000, 50_000]);
    let repeats = list("H543_REPEATS", &[5])[0];
    println!("{TIMING_HEADER}");
    for size in sizes {
        for repeat in 0..repeats {
            for arm in Arm::ALL {
                println!("{}", timed(arm, size, repeat));
            }
        }
    }
}

/// The reader's own control: FTS5 stores the ended word, which sorts just behind its live twin, as the count of the
/// bytes the two share and one byte of its own, so a search of the segments for the word's bytes finds nothing
/// where the reader finds the term. A scan that looks for a value's bytes cannot see such a term.
#[test]
fn the_reader_finds_a_term_that_a_search_for_its_bytes_in_the_segments_misses() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arm::Tip.open(dir.path());
    let (rows, _) = walk_rows("canonical_claims");
    apply_rows(&store, &rows, 2, true);
    let leaves = segment_leaves(&store);
    assert_eq!(
        in_segments(&leaves, TWIN_WORD).0,
        1,
        "the live twin is a term"
    );
    assert_eq!(
        in_segments(&leaves, ENDED_WORD),
        (1, 0),
        "the word is a term of the index, and its bytes stand nowhere in the segments in one piece"
    );
    assert_eq!(
        in_segments(&leaves, LONE_WORD),
        (1, 1),
        "a word with no such neighbour stands whole"
    );
}

/// The prototype's claim: with `secure_delete` on the connection, FTS5's `secure-delete` on the index and a cleanup
/// that takes every class, an ended row leaves the family's file and its log without its text, its words, its
/// digest, its vector and its terms once the log is truncated, and every one of these was found while the row lived.
#[test]
fn an_ended_row_of_any_class_leaves_no_form_of_its_text_in_the_file_under_the_three_parts() {
    for (class, reason) in [
        ("canonical_claims", TombstoneReason::Purged),
        ("messages", TombstoneReason::EvidenceInvalidated),
    ] {
        let looks = walk(class, Arm::ZeroingAndTerms, reason);
        let live = &looks[0].1;
        assert_eq!(live.matched, 1, "{class}: the live row is found");
        assert_eq!(
            live.terms_decoded,
            (1, 1),
            "{class}: both words are terms while the row lives"
        );
        // The sixth needle is the vector, the fifth the raw digest, which no column holds.
        for index in [0, 1, 2, 3, 5] {
            assert!(
                live.main[index] + live.log[index] > 0,
                "{class}: needle {index} is found while the row lives: {live:?}"
            );
        }
        let ended = &looks[1].1;
        assert_eq!(ended.matched, 0, "{class}");
        assert_eq!(
            ended.terms_decoded,
            (0, 0),
            "{class}: the end takes the terms out of the segments"
        );
        let (state, cleaned) = &looks[3];
        assert_eq!(state, "cleaned, log truncated");
        assert_eq!(
            (
                cleaned.occurrence,
                cleaned.payload,
                cleaned.vector,
                cleaned.tombstone
            ),
            (0, 0, 0, 0),
            "{class}: the cleanup takes the row of any class"
        );
        assert_eq!(
            cleaned.main, [0; 6],
            "{class}: nothing of the ended row in the main file"
        );
        assert_eq!(cleaned.log, [0; 6], "{class}: nothing of it in the log");
        assert_eq!(cleaned.terms_decoded, (0, 0), "{class}");
        assert_eq!(cleaned.terms_plain, (0, 0), "{class}");
    }
}

/// The cleanup as the daemon calls it today still takes `messages` alone: the wider reach is asked for by name.
#[test]
fn the_standing_cleanup_takes_no_row_of_another_class() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arm::Tip.open(dir.path());
    let (rows, ended) = walk_rows("canonical_claims");
    let through = apply_rows(&store, &rows, 2, true) + 1;
    end_rows(&store, &[&ended], through, TombstoneReason::Retired);
    assert_eq!(Arm::Tip.cleanup(&store, through), 0);
    assert_eq!(look(&store, dir.path(), &ended).payload, 1);
    assert_eq!(Arm::TipWide.cleanup(&store, through), 1);
    assert_eq!(look(&store, dir.path(), &ended).payload, 0);
}

/// How long the index of the tip keeps the terms of an ended row where it goes on being written: a family of `base`
/// rows, one row ended, then windows of one new row each, as a daemon at rest applies them, until the reader no
/// longer finds the ended word in a segment. Run by name:
/// `cargo test --release --locked -p retrieval --test h543_ends_in_the_file -- --ignored --nocapture how_many`.
/// `H543_BASES` changes the sizes (300,5000,20000) and `H543_WINDOWS` the most windows tried (3000).
#[test]
#[ignore = "a measurement of the outside seat h543; it prints a table"]
fn how_many_one_row_windows_the_terms_of_an_ended_row_outlast() {
    let cap = list("H543_WINDOWS", &[3_000])[0];
    println!(
        "| rows at the end | arm | the ended row is the family's | segment entries of the ended word behind the end | windows until the index no longer gives the row back whole | windows until it gives none of its words | windows until no entry of the ended word | entries at the last look | text in `payloads` at the last look |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- |"
    );
    for base in list("H543_BASES", &[300, 5_000, 20_000]) {
        for (arm, oldest) in [
            (Arm::Tip, true),
            (Arm::Tip, false),
            (Arm::ZeroingAndTerms, true),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = arm.open(dir.path());
            let mut rows = filler("canonical_claims", base, 0x5eed);
            let ended = Row::new("canonical_claims", "ended", ended_text());
            let twin = Row::new("canonical_claims", "twin", twin_text());
            // The ended row stands in the first batch, and so in the index's oldest segment, or in the last.
            if oldest {
                rows.insert(0, twin);
                rows.insert(0, ended.clone());
            } else {
                rows.push(twin);
                rows.push(ended.clone());
            }
            let mut through = apply_rows(&store, &rows, 2, true) + 1;
            end_rows(&store, &[&ended], through, TombstoneReason::Purged);
            let behind = in_segments(&segment_leaves(&store), ENDED_WORD).0;
            let rowid = retrieval::lexical::rowid(&ended.occurrence_id()).unwrap();
            let text = ended_text();
            let mut lcg = Lcg(0xfeed);
            let (mut windows, mut left_at, mut last) = (0, None, behind);
            // Behind the end itself: does the index still give the row back, whole or in part?
            let back = read_back(&store, rowid, 0);
            let (mut not_whole_at, mut none_at) =
                ((back != text).then_some(0), back.is_empty().then_some(0));
            while windows < cap && last > 0 {
                let later = Row::new(
                    "canonical_claims",
                    &format!("later-{windows:05}"),
                    lcg.sentence(12),
                );
                through = apply_rows(&store, &[later], through + 1, true);
                windows += 1;
                if windows % 5 == 0 || windows == cap {
                    last = in_segments(&segment_leaves(&store), ENDED_WORD).0;
                    if last == 0 {
                        left_at = Some(windows);
                    }
                    if none_at.is_none() {
                        let back = read_back(&store, rowid, 0);
                        if not_whole_at.is_none() && back != text {
                            not_whole_at = Some(windows);
                        }
                        if back.is_empty() {
                            none_at = Some(windows);
                        }
                    }
                }
            }
            let seen = look(&store, dir.path(), &ended);
            let at = |found: Option<usize>| {
                found.map_or(format!("more than {windows}"), |at| {
                    if at == 0 {
                        "0".to_string()
                    } else {
                        format!("{at} (to within 5)")
                    }
                })
            };
            println!(
                "| {base} | {} | {} | {behind} | {} | {} | {} | {last} | {} |",
                arm.name(),
                if oldest { "oldest" } else { "newest" },
                at(not_whole_at),
                at(none_at),
                at(left_at),
                seen.payload,
            );
        }
    }
}

/// Prints what the exact-lookup table holds of an ended claim on the tip: its keys come from the row's identity, not
/// from its text. Run by name with `--ignored --nocapture the_keys`.
#[test]
#[ignore = "a measurement of the outside seat h543; it prints the exact-lookup rows of an ended claim"]
fn the_keys_that_exact_lookup_holds_of_an_ended_claim() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arm::Tip.open(dir.path());
    let (rows, ended) = walk_rows("canonical_claims");
    let through = apply_rows(&store, &rows, 2, true) + 1;
    end_rows(&store, &[&ended], through, TombstoneReason::Purged);
    let keys: Vec<(String, String, Vec<u8>)> = store
        .with_conn(|conn| {
            conn.prepare(
                "SELECT family,namespace,key FROM exact_associations WHERE occurrence_id=?1",
            )?
            .query_map([ended.occurrence_id()], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()
        })
        .unwrap();
    for (family, namespace, key) in &keys {
        println!(
            "exact_associations behind the end: family={family} namespace={namespace} key={}",
            String::from_utf8_lossy(key)
        );
    }
    println!("rows: {}", keys.len());
}

/// The wiring of the second part: a family that this build installs has FTS5's `secure-delete` set, so every later
/// tombstone takes its row's terms out of the segments.
#[test]
fn a_family_installed_by_this_build_takes_terms_out_at_delete() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path());
    install(&store);
    let set: i64 = store
        .with_conn(|conn| {
            conn.query_row(
                "SELECT v FROM lexical_config WHERE k='secure-delete'",
                [],
                |row| row.get(0),
            )
        })
        .unwrap();
    assert_eq!(set, 1);
}

/// The same family as [`timed`], with the hundred rows ended in one window, one transaction and one sync, so that
/// the line shows what an end costs where the sync is shared: the time and the log bytes of the window by its rows.
fn timed_window(arm: Arm, size: usize, repeat: usize) -> String {
    const ENDS: usize = 100;
    let dir = tempfile::tempdir().unwrap();
    let store = arm.open(dir.path());
    let rows = filler("messages", size, 0x71ed + repeat as u64);
    let through = apply_rows(&store, &rows, 2, true) + 1;
    truncate_log(&store);
    store
        .with_conn_unfenced(|conn| conn.pragma_update(None, "wal_autocheckpoint", 0_i64))
        .unwrap();
    let step = (size / ENDS).max(1);
    let ending: Vec<&Row> = rows.iter().step_by(step).take(ENDS).collect();
    let began = std::time::Instant::now();
    end_rows(
        &store,
        &ending,
        through,
        TombstoneReason::EvidenceInvalidated,
    );
    let window = began.elapsed();
    let window_log = file_len(&wal_path(dir.path()));
    let began = std::time::Instant::now();
    let taken = arm.cleanup(&store, through);
    let cleanup = began.elapsed();
    let all_log = file_len(&wal_path(dir.path()));
    format!(
        "| {size} | {} | {repeat} | {:.1} | {} | {:.1} | {} | {} |",
        arm.name(),
        window.as_secs_f64() * 1e6 / ending.len() as f64,
        window_log / ending.len() as u64,
        cleanup.as_secs_f64() * 1e6 / taken.max(1) as f64,
        (all_log - window_log.min(all_log)) / taken.max(1) as u64,
        taken,
    )
}

/// Prints the table of one window of a hundred ends. Run by name and in a release build:
/// `cargo test --release --locked -p retrieval --test h543_ends_in_the_file -- --ignored --nocapture one_window`.
#[test]
#[ignore = "a measurement of the outside seat h543; it prints a table of times"]
fn the_cost_of_an_end_in_one_window_of_a_hundred() {
    let sizes = list("H543_SIZES", &[1_000, 10_000]);
    let repeats = list("H543_REPEATS", &[5])[0];
    println!(
        "| rows | arm | run | window us an end | window log bytes an end | cleanup us a row | cleanup log bytes a row | rows taken |\n| --- | --- | --- | --- | --- | --- | --- | --- |"
    );
    for size in sizes {
        for repeat in 0..repeats {
            for arm in Arm::ALL {
                println!("{}", timed_window(arm, size, repeat));
            }
        }
    }
}

/// One entry of a term's doclist on a leaf: the row, whether it is a delete key, and its positions by column.
struct Posting {
    term: Vec<u8>,
    rowid: i64,
    delete_key: bool,
    /// `(column, offset)` of each occurrence of the term in the row.
    places: Vec<(u64, u64)>,
}

/// The doclist entries of every term that starts on `block`, read as FTS5 lays them out under `detail = full`: the
/// first rowid whole and each later one as a difference, and behind each rowid the size of its position list (twice
/// the bytes, plus one for a delete key) and the list itself, whose values are offsets plus two, with a byte 0x01
/// ahead of a column's number. A doclist that runs on to another leaf is read as far as this leaf holds it.
fn leaf_postings(block: &[u8]) -> Vec<Posting> {
    let mut postings = Vec::new();
    if block.len() < 4 {
        return postings;
    }
    let footer = usize::from(u16::from_be_bytes([block[2], block[3]]));
    if footer > block.len() {
        return postings;
    }
    // The start of each term from the footer, and the end of its doclist: the next term's start, or the footer.
    let mut starts = Vec::new();
    let (mut at, mut offset) = (footer, 0usize);
    while at < block.len() {
        let Some(delta) = varint(block, &mut at) else {
            break;
        };
        offset += delta as usize;
        starts.push(offset);
    }
    let mut previous: Vec<u8> = Vec::new();
    for (index, start) in starts.iter().enumerate() {
        let end = starts.get(index + 1).copied().unwrap_or(footer);
        let mut cursor = *start;
        let keep = if index == 0 {
            0
        } else {
            match varint(block, &mut cursor) {
                Some(keep) => keep as usize,
                None => break,
            }
        };
        let Some(new) = varint(block, &mut cursor) else {
            break;
        };
        let new = new as usize;
        if keep > previous.len() || cursor + new > end {
            break;
        }
        let mut term = previous[..keep].to_vec();
        term.extend_from_slice(&block[cursor..cursor + new]);
        cursor += new;
        previous.clone_from(&term);
        let mut rowid = 0i64;
        while cursor < end {
            let Some(step) = varint(block, &mut cursor) else {
                break;
            };
            rowid = rowid.wrapping_add(step as i64);
            let Some(size) = varint(block, &mut cursor) else {
                break;
            };
            let (bytes, delete_key) = ((size >> 1) as usize, size & 1 == 1);
            let list_end = (cursor + bytes).min(end);
            let (mut column, mut place) = (0u64, 0u64);
            let mut places = Vec::new();
            while cursor < list_end {
                let Some(value) = varint(block, &mut cursor) else {
                    break;
                };
                if value == 1 {
                    column = varint(block, &mut cursor).unwrap_or(0);
                    place = 0;
                } else {
                    place += value.saturating_sub(2);
                    places.push((column, place));
                }
            }
            cursor = list_end;
            postings.push(Posting {
                term: term.clone(),
                rowid,
                delete_key,
                places,
            });
        }
    }
    postings
}

/// The words of column `column` that the index's segments still hold for the lexical row `rowid`, in their order in
/// the row: what a holder of the file reads back of a row from the index alone.
fn read_back(store: &SqliteStore, rowid: i64, column: u64) -> String {
    let mut words: Vec<(u64, String)> = Vec::new();
    for leaf in segment_leaves(store) {
        for posting in leaf_postings(&leaf) {
            if posting.rowid != rowid || posting.delete_key {
                continue;
            }
            let word = String::from_utf8_lossy(&posting.term[1..]).into_owned();
            for (at_column, place) in &posting.places {
                if *at_column == column {
                    words.push((*place, word.clone()));
                }
            }
        }
    }
    words.sort();
    words.dedup();
    words
        .into_iter()
        .map(|(_, word)| word)
        .collect::<Vec<_>>()
        .join(" ")
}

/// What a holder of the file reads back of an ended row from the index alone. On the tip, and with `secure_delete`
/// alone behind a cleanup that took the row, its payload and its vector, the index gives the row's words back in
/// their order; with FTS5's option it gives nothing.
#[test]
fn the_index_alone_gives_an_ended_rows_words_back_in_order_until_its_terms_are_taken_out() {
    let text = ended_text();
    for (arm, reads_back) in [
        (Arm::Tip, true),
        (Arm::Zeroing, true),
        (Arm::ZeroingAndTerms, false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let store = arm.open(dir.path());
        let (rows, ended) = walk_rows("canonical_claims");
        let through = apply_rows(&store, &rows, 2, true) + 1;
        let rowid = retrieval::lexical::rowid(&ended.occurrence_id()).unwrap();
        assert_eq!(read_back(&store, rowid, 0), text, "{arm:?}: the live row");
        end_rows(&store, &[&ended], through, TombstoneReason::Purged);
        arm.cleanup(&store, through);
        truncate_log(&store);
        let seen = look(&store, dir.path(), &ended);
        assert_eq!(seen.matched, 0, "{arm:?}: no search finds the ended row");
        let back = read_back(&store, rowid, 0);
        println!(
            "{}: read back from the index behind the end: {back:?}",
            arm.name()
        );
        if reads_back {
            assert_eq!(back, text, "{arm:?}");
        } else {
            assert_eq!(back, "", "{arm:?}");
        }
        if arm == Arm::Zeroing {
            assert_eq!(
                (seen.payload, seen.main[0], seen.log[0]),
                (0, 0, 0),
                "the text itself is gone from the tables, the file and the log"
            );
        }
    }
}

/// The numbers of the lexical rows that the index's segments still hold postings for and that the table no longer
/// has: what a holder of the file, who knows no occurrence identifier, takes as the rows that ended.
fn ended_rowids(store: &SqliteStore) -> std::collections::BTreeSet<i64> {
    let live: std::collections::BTreeSet<i64> = store
        .with_conn(|conn| {
            conn.prepare("SELECT id FROM lexical_docsize")?
                .query_map([], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()
        })
        .unwrap();
    segment_leaves(store)
        .iter()
        .flat_map(|leaf| leaf_postings(leaf))
        .filter(|posting| !posting.delete_key && !live.contains(&posting.rowid))
        .map(|posting| posting.rowid)
        .collect()
}

/// A holder of the file needs no identifier to find an ended row: on the tip the one row number that the segments
/// hold postings for and the table no longer has is the ended row's, and the index gives its words back.
#[test]
fn the_file_alone_names_the_ended_row_and_gives_its_words_back() {
    let dir = tempfile::tempdir().unwrap();
    let store = Arm::Tip.open(dir.path());
    let (rows, ended) = walk_rows("canonical_claims");
    let through = apply_rows(&store, &rows, 2, true) + 1;
    assert!(ended_rowids(&store).is_empty(), "no row has ended yet");
    end_rows(&store, &[&ended], through, TombstoneReason::Purged);
    let found = ended_rowids(&store);
    assert_eq!(found.len(), 1, "{found:?}");
    let rowid = *found.iter().next().unwrap();
    assert_eq!(read_back(&store, rowid, 0), ended_text());
}

/// How long the tip's file keeps the bytes of a message that the cleanup took, where the family goes on being
/// written: a family of `base` message rows, one ended and cleaned, then windows of one new row each; every fifty
/// windows the log is truncated and the main file searched for the text and for the lone word. Run by name:
/// `cargo test --release --locked -p retrieval --test h543_ends_in_the_file -- --ignored --nocapture how_long_the_bytes`.
#[test]
#[ignore = "a measurement of the outside seat h543; it prints a table"]
fn how_long_the_bytes_of_a_cleaned_message_stand_in_the_tips_file() {
    let cap = list("H543_WINDOWS", &[3_000])[0];
    println!(
        "| rows at the end | arm | the ended row is the family's | main file hits behind the cleanup: text/lone word/vector | windows until the text stands 0 times | windows until the lone word stands 0 times | hits at the last look: text/lone word/vector |\n| --- | --- | --- | --- | --- | --- | --- |"
    );
    for base in list("H543_BASES", &[300, 5_000, 20_000]) {
        for (arm, oldest) in [(Arm::Tip, true), (Arm::Tip, false), (Arm::Zeroing, true)] {
            let dir = tempfile::tempdir().unwrap();
            let store = arm.open(dir.path());
            let mut rows = filler("messages", base, 0x5eed);
            let ended = Row::new("messages", "ended", ended_text());
            if oldest {
                rows.insert(0, ended.clone());
            } else {
                rows.push(ended.clone());
            }
            let mut through = apply_rows(&store, &rows, 2, true) + 1;
            end_rows(&store, &[&ended], through, TombstoneReason::Retired);
            assert_eq!(arm.cleanup(&store, through), 1);
            truncate_log(&store);
            let needles = needles(&ended);
            let hits = |dir: &Path| -> [usize; 3] {
                let main = file_bytes(&db_path(dir));
                [
                    count_in(&main, &needles[0]),
                    count_in(&main, &needles[2]),
                    count_in(&main, &needles[5]),
                ]
            };
            let behind = hits(dir.path());
            let mut lcg = Lcg(0xfeed);
            let (mut windows, mut last) = (0, behind);
            let (mut text_gone, mut word_gone) =
                ((behind[0] == 0).then_some(0), (behind[1] == 0).then_some(0));
            while windows < cap && (text_gone.is_none() || word_gone.is_none()) {
                let later = Row::new("messages", &format!("later-{windows:05}"), lcg.sentence(12));
                through = apply_rows(&store, &[later], through + 1, true);
                windows += 1;
                if windows % 50 == 0 || windows == cap {
                    truncate_log(&store);
                    last = hits(dir.path());
                    if text_gone.is_none() && last[0] == 0 {
                        text_gone = Some(windows);
                    }
                    if word_gone.is_none() && last[1] == 0 {
                        word_gone = Some(windows);
                    }
                }
            }
            let at = |found: Option<usize>| {
                found.map_or(format!("more than {windows}"), |at| {
                    if at == 0 {
                        "0".to_string()
                    } else {
                        format!("{at} (to within 50)")
                    }
                })
            };
            println!(
                "| {base} | {} | {} | {}/{}/{} | {} | {} | {}/{}/{} |",
                arm.name(),
                if oldest { "oldest" } else { "newest" },
                behind[0],
                behind[1],
                behind[2],
                at(text_gone),
                at(word_gone),
                last[0],
                last[1],
                last[2],
            );
        }
    }
}

/// FTS5's option changes no answer: one family under the tip's arm and under the option gives, for each of forty
/// probe words, the same rows with the same ranks to the last bit, ahead of two hundred ends and behind them.
#[test]
fn fts5s_option_changes_no_match_and_no_rank() {
    let answers = |arm: Arm| -> Vec<Vec<(i64, u64)>> {
        let dir = tempfile::tempdir().unwrap();
        let store = arm.open(dir.path());
        let rows = filler("canonical_claims", 2_000, 0x5eed);
        let through = apply_rows(&store, &rows, 2, true) + 1;
        let probes: Vec<String> = rows
            .iter()
            .step_by(37)
            .take(40)
            .map(|row| format!("\"{}\"", row.text.split(' ').next().unwrap()))
            .collect();
        let ask = |store: &SqliteStore| -> Vec<Vec<(i64, u64)>> {
            probes
                .iter()
                .map(|probe| {
                    store
                        .with_conn(|conn| {
                            conn.prepare(
                                "SELECT rowid, rank FROM lexical WHERE lexical MATCH ?1 ORDER BY rowid",
                            )?
                            .query_map([probe], |row| {
                                Ok((row.get::<_, i64>(0)?, row.get::<_, f64>(1)?.to_bits()))
                            })?
                            .collect::<rusqlite::Result<Vec<_>>>()
                        })
                        .unwrap()
                })
                .collect()
        };
        let mut all = ask(&store);
        assert!(
            all.iter().all(|rows| !rows.is_empty()),
            "every probe finds a row"
        );
        let ending: Vec<&Row> = rows.iter().step_by(7).take(200).collect();
        end_rows(&store, &ending, through, TombstoneReason::Retired);
        let behind = ask(&store);
        assert_ne!(all, behind, "the ends change some answer");
        all.extend(behind);
        all
    };
    assert_eq!(answers(Arm::Tip), answers(Arm::ZeroingAndTerms));
}

/// What a search costs behind the ends, by arm: a family of `size` message rows, a thousand of them ended in ten
/// windows and cleaned, then forty probe words asked fifty times each; the median time of one `MATCH` with its rank,
/// and the file's size behind a truncated log. Run by name and in a release build:
/// `cargo test --release --locked -p retrieval --test h543_ends_in_the_file -- --ignored --nocapture a_search`.
#[test]
#[ignore = "a measurement of the outside seat h543; it prints a table of times"]
fn the_cost_of_a_search_behind_the_ends() {
    let repeats = list("H543_REPEATS", &[5])[0];
    println!(
        "| rows | arm | run | one MATCH us, median | 90th us | rows answered by the forty probes | file bytes behind the ends |\n| --- | --- | --- | --- | --- | --- | --- |"
    );
    for size in list("H543_SIZES", &[10_000, 50_000]) {
        for repeat in 0..repeats {
            for arm in [Arm::Tip, Arm::Zeroing, Arm::ZeroingAndTerms] {
                let dir = tempfile::tempdir().unwrap();
                let store = arm.open(dir.path());
                let rows = filler("messages", size, 0x71ed + repeat as u64);
                let mut through = apply_rows(&store, &rows, 2, true);
                let ending: Vec<&Row> = rows
                    .iter()
                    .step_by((size / 1_000).max(1))
                    .take(1_000)
                    .collect();
                for window in ending.chunks(100) {
                    through += 1;
                    end_rows(&store, window, through, TombstoneReason::Retired);
                }
                arm.cleanup(&store, through);
                truncate_log(&store);
                let probes: Vec<String> = rows
                    .iter()
                    .skip(1)
                    .step_by((size / 40).max(1))
                    .take(40)
                    .map(|row| format!("\"{}\"", row.text.split(' ').next().unwrap()))
                    .collect();
                let mut each: Vec<u128> = Vec::with_capacity(probes.len() * 50);
                let mut answered = 0usize;
                for round in 0..50 {
                    for probe in &probes {
                        let began = std::time::Instant::now();
                        let found: usize = store
                            .with_conn(|conn| {
                                Ok(conn
                                    .prepare_cached(
                                        "SELECT rowid, rank FROM lexical WHERE lexical MATCH ?1 ORDER BY rank",
                                    )?
                                    .query_map([probe], |row| row.get::<_, i64>(0))?
                                    .count())
                            })
                            .unwrap();
                        each.push(began.elapsed().as_micros());
                        if round == 0 {
                            answered += found;
                        }
                    }
                }
                each.sort_unstable();
                println!(
                    "| {size} | {} | {repeat} | {} | {} | {answered} | {} |",
                    arm.name(),
                    each[each.len() / 2],
                    each[each.len() * 9 / 10],
                    file_len(&db_path(dir.path())),
                );
            }
        }
    }
}
