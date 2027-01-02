//! The search projection's pure layer: the baseline schema of `search.sqlite`
//! and the identities and mutations over it. Everything here runs inside a
//! transaction the caller owns; the daemon opens the store, holds the
//! connection, and runs the effects. Among product crates this crate depends
//! only on the kernel, whose CC4 occurrence encoder and CC5 payload identity
//! it reuses rather than restating.
//!
//! Persistence is exact or refused. A repeated occurrence identifier must
//! carry the same canonical tuple, payload, and immutable metadata; a repeated
//! payload identifier must carry identical bytes. Exact replays write nothing,
//! and conflicts are refused without a suffix, a rename, or a replacement.
//! Payloads are never logged; refusals name identities and sizes, not content.

#![forbid(unsafe_code)]

pub mod batch;
pub mod claims;
pub mod coverage;
pub mod dense;
pub mod dispatch;
pub mod eligibility;
pub mod exact;
pub mod fusion;
pub mod identity_sweep;
pub mod lexical;
pub mod message_cleanup;
pub mod packing;
pub mod retirement;
mod scan;
pub mod vectors;

use std::collections::HashMap;
use std::num::NonZeroUsize;

use kernel::source_identity::{
    EncodedOccurrence, Occurrence, OccurrenceRefusal, Span, derived_lineage_id, encode,
    encode_preserving_span, identity_digest, select,
};
use kernel::{MAX_PAYLOAD_BYTES, Sensitivity, write_observer};
use rusqlite::{OptionalExtension, params};
use storage::{CachedStatement, GuardedConn};

/// The complete schema, applied once to a pristine file by
/// `storage::open_sqlite`. The bytes of this text are part of the store
/// identity checked on every open.
pub const BASELINE: &str = include_str!("../baseline.sql");

/// A schema mismatch requires a rebuild from canonical state.
pub const SCHEMA_VERSION: u32 = 9;

/// Connection opening does not compare projection identities.
/// A matching identity does not establish completeness or authorize search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectionIdentity {
    pub schema_version: u32,
    pub kernel_incarnation_id: String,
    pub projection_policy_version: String,
    pub identity_contract_version: String,
    pub limit_manifest_protocol_version: String,
    pub embedding_model: String,
    pub tokenizer_fingerprint: String,
    /// [`lexical::AnalysisIdentity`] the lexical rows were built under; a different current identity means the rows were analyzed by other rules and the projection is rebuilt.
    pub analysis_identity: String,
    pub vector_dimension: u32,
    pub generation_epoch: u64,
}

impl ProjectionIdentity {
    /// The schema version and analysis identity are pinned to this build, so a stored identity that equals the caller's expectation still fails when either was produced by another build.
    pub fn require_compatible(&self, expected: &Self) -> Result<(), ProjectionError> {
        if self.schema_version == SCHEMA_VERSION
            && self.analysis_identity == lexical::AnalysisIdentity::current().as_str()
            && self == expected
        {
            Ok(())
        } else {
            Err(ProjectionError::IdentityMismatch)
        }
    }
}

/// The text a record carries: either the whole buffer the span selects from,
/// or the selection itself when the producer already cut it out.
#[derive(Clone, Copy)]
pub enum Payload<'a> {
    /// The whole buffer; the span is validated against it and sliced here,
    /// and a span covering every byte is normalized to the whole block.
    Whole(&'a str),
    /// The bytes the span selects, as an exporter hands them back. The span
    /// must be as long as the text; a whole-block descriptor carries no span.
    Selected(&'a str),
}

impl Payload<'_> {
    fn len(self) -> usize {
        match self {
            Self::Whole(text) | Self::Selected(text) => text.len(),
        }
    }
}

/// One canonical descriptor to persist: the occurrence, its text, and the
/// canonical row it came from. `Debug` reports the text's byte length, never
/// its content.
#[derive(Clone)]
pub struct OccurrenceRecord<'a> {
    pub occurrence: Occurrence<'a>,
    pub payload: Payload<'a>,
    pub domain_id: &'a str,
    /// The digest of the project the canonical row's scope names, or `None` for no one project; the lexical row is placed by it.
    pub project_digest: Option<&'a str>,
    pub sensitivity: Sensitivity,
    pub source_object_id: &'a str,
    pub source_evidence_id: &'a str,
    pub source_artifact_digest: &'a str,
    pub created_commit_seq: i64,
}

impl std::fmt::Debug for OccurrenceRecord<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OccurrenceRecord")
            .field("occurrence", &self.occurrence)
            .field("payload_bytes", &self.payload.len())
            .field("domain_id", &self.domain_id)
            .field("project_digest", &self.project_digest)
            .field("sensitivity", &self.sensitivity)
            .field("source_object_id", &self.source_object_id)
            .field("source_evidence_id", &self.source_evidence_id)
            .field("source_artifact_digest", &self.source_artifact_digest)
            .field("created_commit_seq", &self.created_commit_seq)
            .finish()
    }
}

/// Bounds checked before any row is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PersistBounds {
    /// Records one call may persist.
    pub max_records: NonZeroUsize,
    /// Selected bytes one payload may carry.
    pub max_payload_bytes: NonZeroUsize,
    /// Encoded tuple bytes one occurrence may carry.
    pub max_tuple_bytes: NonZeroUsize,
}

/// What persisting one record did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistedOccurrence {
    pub occurrence_id: String,
    pub lineage_id: String,
    pub payload_id: String,
    /// `false` when an equal occurrence was already stored and this call
    /// changed nothing for it.
    pub inserted: bool,
    /// `false` when equal bytes were already stored under the payload identity.
    pub payload_inserted: bool,
}

/// One stored occurrence read back with its bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct StoredOccurrence {
    pub occurrence_id: String,
    pub tuple: Vec<u8>,
    pub lineage_id: String,
    pub class: String,
    pub revision: i64,
    pub representation: String,
    pub span: Option<(u64, u64)>,
    pub payload_id: String,
    pub bytes: Vec<u8>,
    pub domain_id: String,
    pub project_digest: Option<String>,
    pub sensitivity: Sensitivity,
    pub source_object_id: String,
    pub source_evidence_id: String,
    pub source_artifact_digest: String,
    pub created_commit_seq: i64,
    pub tombstone: Option<Tombstone>,
}

impl std::fmt::Debug for StoredOccurrence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoredOccurrence")
            .field("occurrence_id", &self.occurrence_id)
            .field("lineage_id", &self.lineage_id)
            .field("class", &self.class)
            .field("revision", &self.revision)
            .field("representation", &self.representation)
            .field("span", &self.span)
            .field("payload_id", &self.payload_id)
            .field("byte_length", &self.bytes.len())
            .field("domain_id", &self.domain_id)
            .field("project_digest", &self.project_digest)
            .field("sensitivity", &self.sensitivity)
            .field("source_object_id", &self.source_object_id)
            .field("created_commit_seq", &self.created_commit_seq)
            .field("tombstone", &self.tombstone)
            .finish()
    }
}

/// Why an occurrence stopped being live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TombstoneReason {
    Superseded,
    Retired,
    EvidenceInvalidated,
    Purged,
}

impl TombstoneReason {
    /// The whole vocabulary, in the order the schema's `CHECK` spells it.
    pub const ALL: [Self; 4] = [
        Self::Superseded,
        Self::Retired,
        Self::EvidenceInvalidated,
        Self::Purged,
    ];

    /// The spelling stored in `occurrence_tombstones.reason`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Superseded => "superseded",
            Self::Retired => "retired",
            Self::EvidenceInvalidated => "evidence_invalidated",
            Self::Purged => "purged",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|reason| reason.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tombstone {
    pub invalidated_commit_seq: i64,
    pub reason: TombstoneReason,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProjectionError {
    #[error("occurrence refused: {}", .0.name())]
    Occurrence(OccurrenceRefusal),
    #[error("record {index} exceeds the {bound} bound with {size} bytes")]
    OverBound {
        index: usize,
        bound: &'static str,
        size: usize,
    },
    #[error("{count} records exceed the per-call bound")]
    TooManyRecords { count: usize },
    #[error("record {index} names a commit sequence that is not positive")]
    NonPositiveSequence { index: usize },
    #[error(
        "the tombstone for occurrence {occurrence_id} names a commit sequence that is not positive"
    )]
    NonPositiveTombstoneSequence { occurrence_id: String },
    #[error(
        "the tombstone for occurrence {occurrence_id} must name a commit sequence after its creation"
    )]
    TombstoneNotAfterCreation { occurrence_id: String },
    #[error(
        "occurrence {occurrence_id} is stored with a different tuple, payload, or immutable metadata under the same identifier"
    )]
    OccurrenceCollision { occurrence_id: String },
    #[error("payload {payload_id} is stored with different bytes under the same identifier")]
    PayloadCollision { payload_id: String },
    #[error(
        "occurrence {occurrence_id} already has a tombstone with a different sequence or reason"
    )]
    TombstoneCollision { occurrence_id: String },
    #[error(
        "occurrence {occurrence_id} already has an exact association with different immutable metadata"
    )]
    AssociationCollision { occurrence_id: String },
    #[error("a stored exact association carries extraction version {stored}, not {expected}")]
    ExtractionVersionMismatch { stored: u32, expected: u32 },
    #[error("the projection identity is already installed and differs")]
    IdentityMismatch,
    #[error("occurrence {occurrence_id} is not stored")]
    UnknownOccurrence { occurrence_id: String },
    #[error("a stored row is not in the shape the schema promises")]
    CorruptRow,
    #[error("the batch names a hold, snapshot, or range the projection was not built with")]
    MutationConflict,
    #[error("the batch's rows and identities do not line up")]
    MalformedBatch,
    #[error("the batch exceeds the {bound} bound with {size}")]
    BatchOverBound { bound: &'static str, size: usize },
    #[error("vector generation {generation_id} is not registered for this projection")]
    UnknownGeneration { generation_id: String },
    #[error("vector generation {generation_id} is retired and accepts no new vector")]
    RetiredGeneration { generation_id: String },
    #[error("no open embedding job exists for occurrence {occurrence_id} under the generation")]
    NoPendingWork { occurrence_id: String },
    #[error("the vector is not the generation's shape: {reason}")]
    InvalidVector { reason: &'static str },
    #[error("occurrence {occurrence_id} already has a different vector under the generation")]
    VectorConflict { occurrence_id: String },
    #[error("lexical analysis refused: {0}")]
    Lexical(lexical::LexicalRefusal),
    #[error(
        "occurrence {occurrence_id} derives only lexical rowids held by other occurrences: {holders:?}"
    )]
    LexicalRowidCollision {
        occurrence_id: String,
        /// The holder of each of the occurrence's rowids, in rowid order.
        holders: Vec<String>,
    },
    #[error("the linked engine is unsupported: {reason}")]
    Unsupported { reason: &'static str },
    /// The connection's progress handler stopped the statement, so the caller's budget ended the read rather than the engine failing.
    #[error("sqlite: the statement was interrupted")]
    Interrupted,
    #[error("sqlite: {0}")]
    Sqlite(String),
}

impl From<lexical::LexicalRefusal> for ProjectionError {
    fn from(refusal: lexical::LexicalRefusal) -> Self {
        Self::Lexical(refusal)
    }
}

impl From<rusqlite::Error> for ProjectionError {
    fn from(error: rusqlite::Error) -> Self {
        if storage::is_interrupted(&error) {
            Self::Interrupted
        } else {
            Self::Sqlite(error.to_string())
        }
    }
}

impl From<OccurrenceRefusal> for ProjectionError {
    fn from(refusal: OccurrenceRefusal) -> Self {
        Self::Occurrence(refusal)
    }
}

pub(crate) fn parse_sensitivity(value: &str) -> Option<Sensitivity> {
    Sensitivity::ALL
        .iter()
        .copied()
        .find(|candidate| candidate.as_str() == value)
}

/// A successful identity check does not prove that the projection is complete.
/// Pass the expected build identity; replaying the stored row cannot detect drift.
/// Opening the connection does not call this check.
/// This operation does not rebuild, delete, or authorize serving the projection.
///
/// # Errors
///
/// Returns [`ProjectionError::IdentityMismatch`] for an unsupported schema version.
/// The schema-version check also applies before the first identity insert.
/// Any stored identity component mismatch returns the same error.
/// Insertion returns [`ProjectionError::CorruptRow`] for epochs above `i64::MAX`.
/// A negative stored epoch also returns [`ProjectionError::CorruptRow`].
/// Returns [`ProjectionError::Sqlite`] if reading or inserting the identity fails.
pub fn install_identity(
    conn: &GuardedConn<'_>,
    identity: &ProjectionIdentity,
    installed_at: i64,
) -> Result<(), ProjectionError> {
    if identity.schema_version != SCHEMA_VERSION
        || identity.analysis_identity != lexical::AnalysisIdentity::current().as_str()
    {
        return Err(ProjectionError::IdentityMismatch);
    }
    if let Some(stored) = read_identity(conn)? {
        return stored.require_compatible(identity);
    }
    conn.execute(
        "INSERT INTO projection_identity(
             singleton,schema_version,kernel_incarnation_id,projection_policy_version,
             identity_contract_version,limit_manifest_protocol_version,embedding_model,
             tokenizer_fingerprint,analysis_identity,vector_dimension,generation_epoch,installed_at
         ) VALUES (1,?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![
            identity.schema_version,
            identity.kernel_incarnation_id,
            identity.projection_policy_version,
            identity.identity_contract_version,
            identity.limit_manifest_protocol_version,
            identity.embedding_model,
            identity.tokenizer_fingerprint,
            identity.analysis_identity,
            identity.vector_dimension,
            i64::try_from(identity.generation_epoch).map_err(|_| ProjectionError::CorruptRow)?,
            installed_at,
        ],
    )?;
    Ok(())
}

/// `QueryRow` lets the projection's control-row readers accept [`GuardedConn`] and standalone [`rusqlite::Connection`] values.
pub trait QueryRow {
    /// # Errors
    ///
    /// Returns the SQLite error from preparing or running `sql`, or from `f`.
    fn query_row<T, P, F>(&self, sql: &str, params: P, f: F) -> rusqlite::Result<T>
    where
        P: rusqlite::Params,
        F: FnOnce(&rusqlite::Row<'_>) -> rusqlite::Result<T>;

    /// # Errors
    ///
    /// Returns the SQLite error from preparing `sql`.
    fn prepare(&self, sql: &str) -> rusqlite::Result<rusqlite::Statement<'_>>;
}

impl QueryRow for GuardedConn<'_> {
    fn query_row<T, P, F>(&self, sql: &str, params: P, f: F) -> rusqlite::Result<T>
    where
        P: rusqlite::Params,
        F: FnOnce(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    {
        GuardedConn::query_row(self, sql, params, f)
    }

    fn prepare(&self, sql: &str) -> rusqlite::Result<rusqlite::Statement<'_>> {
        GuardedConn::prepare(self, sql)
    }
}

impl QueryRow for rusqlite::Connection {
    fn query_row<T, P, F>(&self, sql: &str, params: P, f: F) -> rusqlite::Result<T>
    where
        P: rusqlite::Params,
        F: FnOnce(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    {
        rusqlite::Connection::query_row(self, sql, params, f)
    }

    fn prepare(&self, sql: &str) -> rusqlite::Result<rusqlite::Statement<'_>> {
        rusqlite::Connection::prepare(self, sql)
    }
}

pub fn read_identity(conn: &impl QueryRow) -> Result<Option<ProjectionIdentity>, ProjectionError> {
    conn.query_row(
        "SELECT schema_version,kernel_incarnation_id,projection_policy_version,
                identity_contract_version,limit_manifest_protocol_version,embedding_model,
                tokenizer_fingerprint,analysis_identity,vector_dimension,generation_epoch
         FROM projection_identity WHERE singleton=1",
        [],
        identity_row,
    )
    .optional()?
    .map(installed_identity)
    .transpose()
}

fn identity_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<(ProjectionIdentity, i64)> {
    Ok((
        ProjectionIdentity {
            schema_version: row.get(0)?,
            kernel_incarnation_id: row.get(1)?,
            projection_policy_version: row.get(2)?,
            identity_contract_version: row.get(3)?,
            limit_manifest_protocol_version: row.get(4)?,
            embedding_model: row.get(5)?,
            tokenizer_fingerprint: row.get(6)?,
            analysis_identity: row.get(7)?,
            vector_dimension: row.get(8)?,
            generation_epoch: 0,
        },
        row.get(9)?,
    ))
}

fn installed_identity(
    (identity, epoch): (ProjectionIdentity, i64),
) -> Result<ProjectionIdentity, ProjectionError> {
    Ok(ProjectionIdentity {
        generation_epoch: u64::try_from(epoch).map_err(|_| ProjectionError::CorruptRow)?,
        ..identity
    })
}

/// The digests one record persists under. Production computes both from the
/// bytes; a test may inject them to force a collision.
type Digests<'a> = dyn Fn(&EncodedOccurrence, &[u8]) -> (String, String) + 'a;

fn canonical_digests(encoded: &EncodedOccurrence, selected: &[u8]) -> (String, String) {
    (encoded.occurrence_id.clone(), identity_digest(selected))
}

/// Persists `records` in input order. Every collision check runs before the
/// first `INSERT`, so a refused batch writes no rows.
pub fn persist_occurrences(
    conn: &GuardedConn<'_>,
    records: &[OccurrenceRecord<'_>],
    bounds: PersistBounds,
    persisted_at: i64,
) -> Result<Vec<PersistedOccurrence>, ProjectionError> {
    persist_with_digests(conn, records, bounds, persisted_at, &canonical_digests)
}

/// [`persist_occurrences`] with `digests` naming the occurrence and payload
/// identifiers, so a test can make two unequal values meet under one digest.
#[cfg(feature = "test-support")]
pub fn persist_occurrences_with_digests_for_test(
    conn: &GuardedConn<'_>,
    records: &[OccurrenceRecord<'_>],
    bounds: PersistBounds,
    persisted_at: i64,
    digests: &Digests<'_>,
) -> Result<Vec<PersistedOccurrence>, ProjectionError> {
    persist_with_digests(conn, records, bounds, persisted_at, digests)
}

struct Prepared<'a> {
    record: &'a OccurrenceRecord<'a>,
    encoded: EncodedOccurrence,
    span: Option<(i64, i64)>,
    selected: &'a [u8],
    occurrence_id: String,
    payload_id: String,
    insert_occurrence: bool,
    insert_payload: bool,
}

/// `Whole` normalizes spans against its buffer; `Selected` preserves the producer's span and checks its length against the selected text.
/// Admission and the writer share this encoding so both use the same occurrence identity.
pub(crate) fn encode_record<'a>(
    record: &OccurrenceRecord<'a>,
) -> Result<(EncodedOccurrence, &'a [u8]), ProjectionError> {
    match record.payload {
        Payload::Whole(buffer) => {
            let encoded = encode(&record.occurrence, buffer)?;
            let selected = select(encoded.span, buffer);
            Ok((encoded, selected))
        }
        Payload::Selected(text) => {
            let encoded = encode_preserving_span(&record.occurrence)?;
            if let Some(span) = encoded.span {
                let span_len = span
                    .end
                    .checked_sub(span.start)
                    .ok_or(OccurrenceRefusal::SpanReversed)?;
                if span_len != text.len() as u64 {
                    return Err(OccurrenceRefusal::SpanOutOfRange.into());
                }
            }
            Ok((encoded, text.as_bytes()))
        }
    }
}

/// Everything replay equality compares for one occurrence identifier.
/// `persisted_at` is excluded because it records this store's write time, not
/// source data.
#[derive(PartialEq, Eq)]
struct OccurrenceContent<'a> {
    tuple: &'a [u8],
    payload_id: &'a str,
    domain_id: &'a str,
    project_digest: Option<&'a str>,
    sensitivity: &'a str,
    source_object_id: &'a str,
    source_evidence_id: &'a str,
    source_artifact_digest: &'a str,
    created_commit_seq: i64,
}

impl OccurrenceRecord<'_> {
    fn content<'a>(&'a self, tuple: &'a [u8], payload_id: &'a str) -> OccurrenceContent<'a> {
        OccurrenceContent {
            tuple,
            payload_id,
            domain_id: self.domain_id,
            project_digest: self.project_digest,
            sensitivity: self.sensitivity.as_str(),
            source_object_id: self.source_object_id,
            source_evidence_id: self.source_evidence_id,
            source_artifact_digest: self.source_artifact_digest,
            created_commit_seq: self.created_commit_seq,
        }
    }
}

impl StoredOccurrence {
    fn content(&self) -> OccurrenceContent<'_> {
        OccurrenceContent {
            tuple: &self.tuple,
            payload_id: &self.payload_id,
            domain_id: &self.domain_id,
            project_digest: self.project_digest.as_deref(),
            sensitivity: self.sensitivity.as_str(),
            source_object_id: &self.source_object_id,
            source_evidence_id: &self.source_evidence_id,
            source_artifact_digest: &self.source_artifact_digest,
            created_commit_seq: self.created_commit_seq,
        }
    }
}

/// A batch prepares these statements once rather than once per record.
struct Statements<'c> {
    occurrence_lookup: CachedStatement<'c>,
    payload_lookup: CachedStatement<'c>,
    payload_insert: CachedStatement<'c>,
    occurrence_insert: CachedStatement<'c>,
}

impl<'c> Statements<'c> {
    fn prepare(conn: &GuardedConn<'c>) -> Result<Self, ProjectionError> {
        Ok(Self {
            occurrence_lookup: conn.prepare_cached(
                "SELECT tuple,payload_id,domain_id,sensitivity,source_object_id,
                        source_evidence_id,source_artifact_digest,created_commit_seq,
                        project_digest
                 FROM occurrences WHERE occurrence_id=?1",
            )?,
            payload_lookup: conn.prepare_cached("SELECT bytes FROM payloads WHERE payload_id=?1")?,
            payload_insert: conn.prepare_cached(
                "INSERT INTO payloads(payload_id,bytes,byte_length,created_at) VALUES (?1,?2,?3,?4)",
            )?,
            occurrence_insert: conn.prepare_cached(
                "INSERT INTO occurrences(
                     occurrence_id,tuple,lineage_id,class,revision,representation,
                     span_start,span_end,payload_id,domain_id,sensitivity,source_object_id,
                     source_evidence_id,source_artifact_digest,created_commit_seq,persisted_at,
                     project_digest
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)",
            )?,
        })
    }

    fn occurrence_stored(
        &mut self,
        occurrence_id: &str,
        content: &OccurrenceContent<'_>,
    ) -> Result<bool, ProjectionError> {
        let matches = self
            .occurrence_lookup
            .query_row([occurrence_id], |row| {
                let stored = OccurrenceContent {
                    tuple: row.get_ref(0)?.as_blob()?,
                    payload_id: row.get_ref(1)?.as_str()?,
                    domain_id: row.get_ref(2)?.as_str()?,
                    sensitivity: row.get_ref(3)?.as_str()?,
                    source_object_id: row.get_ref(4)?.as_str()?,
                    source_evidence_id: row.get_ref(5)?.as_str()?,
                    source_artifact_digest: row.get_ref(6)?.as_str()?,
                    created_commit_seq: row.get(7)?,
                    project_digest: row.get_ref(8)?.as_str_or_null()?,
                };
                Ok(stored == *content)
            })
            .optional()?;
        match matches {
            None => Ok(false),
            Some(true) => Ok(true),
            Some(false) => Err(ProjectionError::OccurrenceCollision {
                occurrence_id: occurrence_id.to_string(),
            }),
        }
    }

    fn payload_stored(
        &mut self,
        payload_id: &str,
        selected: &[u8],
    ) -> Result<bool, ProjectionError> {
        let stored: Option<Vec<u8>> = self
            .payload_lookup
            .query_row([payload_id], |row| row.get(0))
            .optional()?;
        match stored {
            None => Ok(false),
            Some(bytes) if bytes == selected => Ok(true),
            Some(_) => Err(ProjectionError::PayloadCollision {
                payload_id: payload_id.to_string(),
            }),
        }
    }

    fn insert_payload(
        &mut self,
        item: &Prepared<'_>,
        persisted_at: i64,
    ) -> Result<(), ProjectionError> {
        self.payload_insert.execute(params![
            item.payload_id,
            item.selected,
            i64::try_from(item.selected.len()).map_err(|_| ProjectionError::CorruptRow)?,
            persisted_at,
        ])?;
        Ok(())
    }

    fn insert_occurrence(
        &mut self,
        item: &Prepared<'_>,
        persisted_at: i64,
    ) -> Result<(), ProjectionError> {
        let record = item.record;
        self.occurrence_insert.execute(params![
            item.occurrence_id,
            item.encoded.tuple,
            item.encoded.lineage_id,
            item.encoded.class.code(),
            item.encoded.revision,
            record.occurrence.representation,
            item.span.map(|(start, _)| start),
            item.span.map(|(_, end)| end),
            item.payload_id,
            record.domain_id,
            record.sensitivity.as_str(),
            record.source_object_id,
            record.source_evidence_id,
            record.source_artifact_digest,
            record.created_commit_seq,
            persisted_at,
            record.project_digest,
        ])?;
        Ok(())
    }
}

fn persist_with_digests<'c>(
    conn: &GuardedConn<'c>,
    records: &[OccurrenceRecord<'_>],
    bounds: PersistBounds,
    persisted_at: i64,
    digests: &Digests<'_>,
) -> Result<Vec<PersistedOccurrence>, ProjectionError> {
    if records.len() > bounds.max_records.get() {
        return Err(ProjectionError::TooManyRecords {
            count: records.len(),
        });
    }
    let mut statements = Statements::prepare(conn)?;
    let mut prepared: Vec<Prepared<'_>> = Vec::with_capacity(records.len());
    let mut batch_occurrences: HashMap<String, usize> = HashMap::new();
    let mut batch_payloads: HashMap<String, usize> = HashMap::new();
    for (index, record) in records.iter().enumerate() {
        if record.created_commit_seq <= 0 {
            return Err(ProjectionError::NonPositiveSequence { index });
        }
        let (encoded, selected) = encode_record(record)?;
        let span = encoded
            .span
            .map(|span| {
                Ok::<_, ProjectionError>((
                    i64::try_from(span.start).map_err(|_| ProjectionError::CorruptRow)?,
                    i64::try_from(span.end).map_err(|_| ProjectionError::CorruptRow)?,
                ))
            })
            .transpose()?;
        if encoded.tuple.len() > bounds.max_tuple_bytes.get() {
            return Err(ProjectionError::OverBound {
                index,
                bound: "tuple_bytes",
                size: encoded.tuple.len(),
            });
        }
        if selected.len() > bounds.max_payload_bytes.get() {
            return Err(ProjectionError::OverBound {
                index,
                bound: "payload_bytes",
                size: selected.len(),
            });
        }
        let (occurrence_id, payload_id) = digests(&encoded, selected);
        let content = record.content(&encoded.tuple, &payload_id);
        let insert_occurrence = match batch_occurrences.get(&occurrence_id) {
            Some(&earlier) => {
                let earlier = &prepared[earlier];
                if earlier
                    .record
                    .content(&earlier.encoded.tuple, &earlier.payload_id)
                    != content
                {
                    return Err(ProjectionError::OccurrenceCollision { occurrence_id });
                }
                false
            }
            None => {
                let stored = statements.occurrence_stored(&occurrence_id, &content)?;
                batch_occurrences.insert(occurrence_id.clone(), index);
                !stored
            }
        };
        let insert_payload = match batch_payloads.get(&payload_id) {
            Some(&earlier) => {
                if prepared[earlier].selected != selected {
                    return Err(ProjectionError::PayloadCollision { payload_id });
                }
                false
            }
            None => {
                let stored = statements.payload_stored(&payload_id, selected)?;
                batch_payloads.insert(payload_id.clone(), index);
                !stored
            }
        };
        prepared.push(Prepared {
            record,
            encoded,
            span,
            selected,
            occurrence_id,
            payload_id,
            insert_occurrence,
            insert_payload,
        });
    }
    // Insert payload rows before occurrence rows to satisfy the foreign key.
    let mut inserted = false;
    for item in &prepared {
        if item.insert_payload {
            statements.insert_payload(item, persisted_at)?;
            inserted = true;
        }
        if item.insert_occurrence {
            statements.insert_occurrence(item, persisted_at)?;
            inserted = true;
        }
    }
    if inserted {
        write_observer::record(
            write_observer::Boundary::Projection,
            write_observer::PROJECTION_CAUSE,
        );
    }
    Ok(prepared
        .into_iter()
        .map(|item| PersistedOccurrence {
            occurrence_id: item.occurrence_id,
            lineage_id: item.encoded.lineage_id,
            payload_id: item.payload_id,
            inserted: item.insert_occurrence,
            payload_inserted: item.insert_payload,
        })
        .collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tombstoned {
    /// Whether the tombstone row was written; `false` when the same tombstone was already recorded.
    pub recorded: bool,
    pub lexical_rows_deleted: usize,
}

/// Records an occurrence tombstone and removes its lexical row. Recording the
/// same tombstone again is a no-op; a different one for the same occurrence is
/// a collision, because an invalidation fact never changes.
/// The invalidation commit must be strictly after the stored creation commit.
pub fn tombstone_occurrence(
    conn: &GuardedConn<'_>,
    occurrence_id: &str,
    tombstone: Tombstone,
    recorded_at: i64,
) -> Result<Tombstoned, ProjectionError> {
    if tombstone.invalidated_commit_seq <= 0 {
        return Err(ProjectionError::NonPositiveTombstoneSequence {
            occurrence_id: occurrence_id.to_string(),
        });
    }
    let created_commit_seq: Option<i64> = conn
        .query_row(
            "SELECT created_commit_seq FROM occurrences WHERE occurrence_id=?1",
            [occurrence_id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(created_commit_seq) = created_commit_seq else {
        return Err(ProjectionError::UnknownOccurrence {
            occurrence_id: occurrence_id.to_string(),
        });
    };
    if tombstone.invalidated_commit_seq <= created_commit_seq {
        return Err(ProjectionError::TombstoneNotAfterCreation {
            occurrence_id: occurrence_id.to_string(),
        });
    }
    let stored: Option<(i64, String)> = conn
        .query_row(
            "SELECT invalidated_commit_seq,reason FROM occurrence_tombstones WHERE occurrence_id=?1",
            [occurrence_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let recorded = match stored {
        Some((at, reason))
            if at == tombstone.invalidated_commit_seq && reason == tombstone.reason.as_str() =>
        {
            false
        }
        Some(_) => {
            return Err(ProjectionError::TombstoneCollision {
                occurrence_id: occurrence_id.to_string(),
            });
        }
        None => {
            conn.execute(
                "INSERT INTO occurrence_tombstones(occurrence_id,invalidated_commit_seq,reason,recorded_at)
                 VALUES (?1,?2,?3,?4)",
                params![
                    occurrence_id,
                    tombstone.invalidated_commit_seq,
                    tombstone.reason.as_str(),
                    recorded_at,
                ],
            )?;
            write_observer::record(
                write_observer::Boundary::Projection,
                write_observer::PROJECTION_CAUSE,
            );
            true
        }
    };
    Ok(Tombstoned {
        recorded,
        lexical_rows_deleted: lexical::index::delete(conn, occurrence_id)?,
    })
}

/// The schema requires both span bounds or neither; half-present pairs and
/// negative bounds are corrupt.
pub(crate) fn decode_span(
    start: Option<i64>,
    end: Option<i64>,
) -> Result<Option<(u64, u64)>, ProjectionError> {
    match (start, end) {
        (None, None) => Ok(None),
        (Some(start), Some(end)) => Ok(Some((
            u64::try_from(start).map_err(|_| ProjectionError::CorruptRow)?,
            u64::try_from(end).map_err(|_| ProjectionError::CorruptRow)?,
        ))),
        _ => Err(ProjectionError::CorruptRow),
    }
}

/// A tombstone is recorded after the occurrence's creation commit; tombstones
/// at or before it, unknown reasons, and half-present pairs are corrupt.
pub(crate) fn decode_tombstone(
    invalidated_commit_seq: Option<i64>,
    reason: Option<&str>,
    created_commit_seq: i64,
) -> Result<Option<Tombstone>, ProjectionError> {
    match (invalidated_commit_seq, reason) {
        (None, None) => Ok(None),
        (Some(invalidated_commit_seq), Some(reason))
            if invalidated_commit_seq > created_commit_seq =>
        {
            Ok(Some(Tombstone {
                invalidated_commit_seq,
                reason: TombstoneReason::parse(reason).ok_or(ProjectionError::CorruptRow)?,
            }))
        }
        _ => Err(ProjectionError::CorruptRow),
    }
}

/// The columns [`decode_stored_occurrence`] reads, joined to the payload and tombstone; `?1` bounds the payload length.
macro_rules! stored_occurrence_select {
    () => {
        "SELECT o.occurrence_id,o.tuple,o.lineage_id,o.class,o.revision,o.representation,
                o.span_start,o.span_end,o.payload_id,
                CASE WHEN p.byte_length=length(p.bytes)
                               AND p.byte_length BETWEEN 0 AND ?1
                     THEN p.bytes END,
                o.domain_id,o.sensitivity,
                o.source_object_id,o.source_evidence_id,o.source_artifact_digest,
                o.created_commit_seq,t.invalidated_commit_seq,t.reason,
                p.byte_length,length(p.bytes),o.project_digest
         FROM occurrences o
         LEFT JOIN payloads p ON p.payload_id=o.payload_id
         LEFT JOIN occurrence_tombstones t ON t.occurrence_id=o.occurrence_id"
    };
}

fn max_payload_bytes() -> Result<i64, ProjectionError> {
    i64::try_from(MAX_PAYLOAD_BYTES).map_err(|_| ProjectionError::CorruptRow)
}

/// Decodes one row of `stored_occurrence_select!`. Corruption is signalled through `InvalidQuery`, which [`occurrence_error`] maps back, because a row closure can only fail with a rusqlite error.
fn decode_stored_occurrence(
    row: &rusqlite::Row<'_>,
    max_payload_bytes: i64,
) -> rusqlite::Result<StoredOccurrence> {
    let corrupt = || rusqlite::Error::InvalidQuery;
    let declared_length = row.get::<_, Option<i64>>(18)?.ok_or_else(corrupt)?;
    let actual_length = row.get::<_, Option<i64>>(19)?.ok_or_else(corrupt)?;
    if declared_length != actual_length || !(0..=max_payload_bytes).contains(&actual_length) {
        return Err(corrupt());
    }
    let span = decode_span(row.get(6)?, row.get(7)?).map_err(|_| corrupt())?;
    let created_commit_seq: i64 = row.get(15)?;
    let tombstone = decode_tombstone(
        row.get(16)?,
        row.get::<_, Option<String>>(17)?.as_deref(),
        created_commit_seq,
    )
    .map_err(|_| corrupt())?;
    Ok(StoredOccurrence {
        occurrence_id: row.get(0)?,
        tuple: row.get(1)?,
        lineage_id: row.get(2)?,
        class: row.get(3)?,
        revision: row.get(4)?,
        representation: row.get(5)?,
        span,
        payload_id: row.get(8)?,
        bytes: row.get::<_, Option<Vec<u8>>>(9)?.ok_or_else(corrupt)?,
        domain_id: row.get(10)?,
        project_digest: row.get(20)?,
        sensitivity: parse_sensitivity(&row.get::<_, String>(11)?).ok_or_else(corrupt)?,
        source_object_id: row.get(12)?,
        source_evidence_id: row.get(13)?,
        source_artifact_digest: row.get(14)?,
        created_commit_seq,
        tombstone,
    })
}

fn occurrence_error(error: rusqlite::Error) -> ProjectionError {
    match error {
        rusqlite::Error::InvalidQuery => ProjectionError::CorruptRow,
        other => other.into(),
    }
}

/// A tuple, payload, or lineage that no longer hashes to its stored identifier is `CorruptRow`.
fn verify_stored_identity(stored: &StoredOccurrence) -> Result<(), ProjectionError> {
    let lineage = derived_lineage_id(
        &stored.tuple,
        &stored.class,
        stored.revision,
        &stored.representation,
        stored.span.map(|(start, end)| Span { start, end }),
    );
    if identity_digest(&stored.tuple) != stored.occurrence_id
        || identity_digest(&stored.bytes) != stored.payload_id
        || lineage.as_deref() != Some(stored.lineage_id.as_str())
    {
        return Err(ProjectionError::CorruptRow);
    }
    Ok(())
}

/// One stored occurrence with its payload bytes and tombstone, or `None`. A
/// row whose columns do not decode to the shape the schema promises is
/// `CorruptRow`, as is a tuple or payload that no longer hashes to its stored
/// identifier.
pub fn read_occurrence(
    conn: &GuardedConn<'_>,
    occurrence_id: &str,
) -> Result<Option<StoredOccurrence>, ProjectionError> {
    let max_payload_bytes = max_payload_bytes()?;
    let stored = conn
        .prepare_cached(concat!(
            stored_occurrence_select!(),
            " WHERE o.occurrence_id=?2"
        ))?
        .query_row(params![max_payload_bytes, occurrence_id], |row| {
            decode_stored_occurrence(row, max_payload_bytes)
        })
        .optional()
        .map_err(occurrence_error)?;
    if let Some(stored) = &stored {
        verify_stored_identity(stored)?;
    }
    Ok(stored)
}

/// Hands `visit` every stored occurrence in one scan, each decoded and checked as [`read_occurrence`] checks it.
pub(crate) fn for_each_occurrence(
    conn: &GuardedConn<'_>,
    mut visit: impl FnMut(StoredOccurrence) -> Result<(), ProjectionError>,
) -> Result<(), ProjectionError> {
    let max_payload_bytes = max_payload_bytes()?;
    let mut statement = conn.prepare_cached(stored_occurrence_select!())?;
    let mut rows = statement.query([max_payload_bytes])?;
    while let Some(row) = rows.next()? {
        let stored = decode_stored_occurrence(row, max_payload_bytes).map_err(occurrence_error)?;
        verify_stored_identity(&stored)?;
        visit(stored)?;
    }
    Ok(())
}
