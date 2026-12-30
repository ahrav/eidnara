//! A closed, journal-complete copy of the search projection: the seed a replacement is built from. Quiescing takes the projection's last handle, checkpoints and truncates its WAL, closes the connection while keeping the database lease, and verifies the closed file on its own: no sidecar left, integrity, foreign keys, identity, generation, checkpoint, rows, tombstones, work, and vectors. Staging copies the verified bytes into the host lifecycle store under a manifest whose identity slots carry the seed's compatibility identity, its verification report, and its digest, so the staged object is bound to exactly the bytes that were verified. Staging selects nothing, and the store reclaims a staged seed like any other unprotected generation unless its digest is pinned.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::num::NonZeroU32;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use host_runtime::LifecycleTransactionLock;
use host_runtime::generation::{
    GenerationError, GenerationManifest, GenerationStore, ManifestFile, SourceSpec, StageMeta,
    report_left_temps,
};
use kernel::applicability::EvalBudget;
use retrieval::ProjectionIdentity;
use rusqlite::{Connection, OpenFlags};
use rustix::fs::OFlags;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use storage::{StoreError, immutable_uri, verify_baseline};

use crate::projection_gates::{EntryPoint, HookGate, ProjectionHook};
use crate::search_projection::{
    JOURNAL_SUFFIXES, SearchProjection, SearchProjectionError, sidecar_path,
};
use crate::search_writer::Quarantine;

/// The manifest target every staged search seed carries; host generations carry their own.
pub const SEED_TARGET: &str = "search-projection-seed";
pub const SEED_FILE: &str = "search.sqlite";
pub const SEED_REPORT_FILE: &str = "seed-report.json";
const REPORT_SCHEMA: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedBounds {
    /// Checkpoints attempted before a held-back log is reported blocked.
    pub checkpoint_attempts: NonZeroU32,
    /// How long one attempt waits in SQLite's busy handler for the readers or writers holding the checkpoint back; the budget's deadline cuts the wait short.
    pub attempt_wait: Duration,
    /// Bytes the closed database may occupy.
    pub max_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SeedRefusal {
    #[error("the projection gate denied the seed: {0}")]
    Denied(crate::projection_gates::Denial),
    #[error("the projection is quarantined: {}", .0.detail)]
    Quarantined(Quarantine),
    #[error("{0} other handles still reach the projection")]
    ActiveConnections(usize),
    #[error("{0} physical workers are still running")]
    ActiveWorkers(usize),
    /// Every attempt left frames in the log or found the checkpoint held back; the projection stays open and unchanged.
    #[error(
        "the checkpoint was held back after {attempts} attempts: {wal_frames} frames logged, {checkpointed} checkpointed"
    )]
    CheckpointBlocked {
        attempts: u32,
        wal_frames: i64,
        checkpointed: i64,
    },
    /// The budget was cancelled, its deadline passed, or the gate revoked the seed's grant before verification completed.
    #[error("the budget ended or the grant was revoked before the seed completed")]
    Cancelled,
    /// A `-wal`, `-shm`, or `-journal` sidecar exists: a connection is open or a close did not finish, so the main file alone is not the database.
    #[error("sidecar {0} exists; the database is not closed")]
    SidecarPresent(String),
    /// Rows still admitted to a native worker: the work is in flight and the file alone does not carry its outcome.
    #[error("{0} embedding jobs are admitted to a running worker")]
    AdmittedWork(u64),
    #[error("integrity check reported: {0}")]
    Integrity(String),
    /// The file does not present the projection's storage baseline, so [`SearchProjection::open`] would refuse it.
    #[error("the file does not present the projection baseline: {0}")]
    Baseline(String),
    #[error("{0} foreign-key violations")]
    ForeignKeys(u64),
    #[error("lexical rows do not match live occurrences and their payloads")]
    LexicalRows,
    #[error("the projection identity row is missing or corrupt")]
    Identity,
    #[error("the projection identity does not match the identity the seed was requested for")]
    IdentityMismatch,
    /// The closed file no longer verifies to the report that certified it; the certificate named other bytes.
    #[error("the seed's bytes changed after they were verified")]
    BytesChanged,
    /// Zero or several live (non-retired) vector generations carry the identity; the certificate names exactly one.
    #[error("no single live vector generation matches the identity")]
    Generation,
    #[error("the projection checkpoint row is missing or corrupt")]
    Checkpoint,
    #[error("{0} vectors are not of their generation's dimension")]
    VectorContract(u64),
    /// A job in a completed state has no vector row; the projection's writers refuse that shape as a corrupt row, and so does the certifier.
    #[error("{0} completed embedding jobs have no vector")]
    VectorlessJobs(u64),
    #[error("the database occupies {bytes} bytes, above {max}")]
    TooLarge { bytes: u64, max: u64 },
    #[error("store access failed: {0}")]
    Store(String),
    #[error("I/O failed: {0}")]
    Io(String),
    #[error("staging failed: {0}")]
    Staging(String),
    /// The store refused for capacity; the seed is intact and staging can run again.
    #[error("insufficient storage for staging")]
    InsufficientStorage,
}

/// What verification found in the closed file, bound to the bytes by `sha256`.
///
/// `schema` selects the field set: schema 1 omits `analysis_identity`; `REPORT_SCHEMA` requires it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedVerification {
    pub schema: u32,
    pub schema_version: u32,
    pub kernel_incarnation_id: String,
    pub projection_policy_version: String,
    pub identity_contract_version: String,
    pub limit_manifest_protocol_version: String,
    pub embedding_model: String,
    pub tokenizer_fingerprint: String,
    /// `None` is valid only in a schema 1 report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analysis_identity: Option<String>,
    pub vector_dimension: u32,
    pub generation_epoch: u64,
    pub generation_id: String,
    pub generation_state: String,
    pub snapshot_commit_seq: i64,
    pub checkpoint_commit_seq: i64,
    /// The hold whose prefix the checkpoint extends; `apply_batch` requires the next batch to name it.
    pub hold_id: String,
    pub occurrences: u64,
    pub tombstones: u64,
    pub pending_jobs: u64,
    pub admitted_jobs: u64,
    pub vectors: u64,
    pub bytes: u64,
    pub sha256: String,
}

impl SeedVerification {
    #[must_use]
    pub fn shape_matches_schema(&self) -> bool {
        match self.schema {
            1 => self.analysis_identity.is_none(),
            REPORT_SCHEMA => self.analysis_identity.is_some(),
            _ => false,
        }
    }

    pub fn identity(&self) -> ProjectionIdentity {
        ProjectionIdentity {
            schema_version: self.schema_version,
            kernel_incarnation_id: self.kernel_incarnation_id.clone(),
            projection_policy_version: self.projection_policy_version.clone(),
            identity_contract_version: self.identity_contract_version.clone(),
            limit_manifest_protocol_version: self.limit_manifest_protocol_version.clone(),
            embedding_model: self.embedding_model.clone(),
            tokenizer_fingerprint: self.tokenizer_fingerprint.clone(),
            analysis_identity: self.analysis_identity.clone().unwrap_or_default(),
            vector_dimension: self.vector_dimension,
            generation_epoch: self.generation_epoch,
        }
    }

    /// The report's bytes as staged beside the seed; the same bytes for the same verification.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("report serialization cannot fail")
    }

    /// The sha256 of [`Self::canonical_bytes`].
    pub fn report_sha256(&self) -> String {
        hex(&Sha256::digest(self.canonical_bytes()))
    }

    pub fn stage_manifest(&self) -> GenerationManifest {
        GenerationManifest::from_files(
            &seed_stage_meta(self),
            vec![
                ManifestFile {
                    path: SEED_FILE.to_owned(),
                    mode: 0o600,
                    size: self.bytes,
                    sha256: self.sha256.clone(),
                },
                ManifestFile {
                    path: SEED_REPORT_FILE.to_owned(),
                    mode: 0o600,
                    size: self.canonical_bytes().len() as u64,
                    sha256: self.report_sha256(),
                },
            ],
        )
    }
}

/// A closed database that passed verification. The seed holds the database lease, so no store opens the file while it lives; dropping the seed releases the file for [`SearchProjection::open`]. The fields are read-only: the report is the certificate of the bytes at `path`, and [`stage`] publishes it as such.
pub struct ClosedSeed {
    path: PathBuf,
    verification: SeedVerification,
    lease: Option<lease::HeldFileLease>,
}

impl ClosedSeed {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn verification(&self) -> &SeedVerification {
        &self.verification
    }

    /// A seed over `path` certified by `verification`, holding no lease; tests use it to stage a file whose bytes they have changed since.
    #[cfg(feature = "test-support")]
    pub fn for_test(path: PathBuf, verification: SeedVerification) -> Self {
        Self {
            path,
            verification,
            lease: None,
        }
    }

    /// Gives the file back: drops the lease so [`SearchProjection::open`] can take it, and returns the path.
    pub fn release(self) -> PathBuf {
        let ClosedSeed { path, lease, .. } = self;
        drop(lease);
        path
    }
}

impl std::fmt::Debug for ClosedSeed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClosedSeed")
            .field("path", &self.path)
            .field("verification", &self.verification)
            .finish_non_exhaustive()
    }
}

/// Points at which a test child parks so the parent can cut the process there.
#[cfg(feature = "test-support")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedBarrier {
    BeforeCheckpoint,
    AfterCheckpoint,
    AfterClose,
}

/// A refused quiesce. `projection` is the handle given back when the refusal came before the close, so its owner can keep serving; `None` after the close, when the closed file stands as it is and the caller reopens it through [`SearchProjection::open`].
pub struct QuiesceRefused {
    pub projection: Option<Arc<SearchProjection>>,
    pub refusal: SeedRefusal,
}

impl std::fmt::Debug for QuiesceRefused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QuiesceRefused")
            .field("projection_returned", &self.projection.is_some())
            .field("refusal", &self.refusal)
            .finish()
    }
}

fn refused(projection: Option<Arc<SearchProjection>>, refusal: SeedRefusal) -> QuiesceRefused {
    QuiesceRefused {
        projection,
        refusal,
    }
}

/// Quiesces the projection: with no worker running and no other handle, checkpoints and truncates the log under `bounds`, closes the connection while keeping its lease, and verifies the closed file for `expected`.
///
/// # Errors
///
/// Returns the refusal with the projection handed back when nothing was closed.
#[allow(clippy::result_large_err)]
pub fn quiesce(
    projection: Arc<SearchProjection>,
    gate: &HookGate,
    workers: usize,
    expected: &ProjectionIdentity,
    bounds: SeedBounds,
    budget: &EvalBudget,
) -> Result<ClosedSeed, QuiesceRefused> {
    quiesce_at(
        projection,
        gate,
        workers,
        expected,
        bounds,
        budget,
        &mut |_| {},
    )
}

/// [`quiesce`] that calls `barrier` at each [`SeedBarrier`], so a test child can park there.
///
/// # Errors
///
/// As [`quiesce`].
#[cfg(feature = "test-support")]
#[allow(clippy::result_large_err)]
pub fn quiesce_with_barrier_for_test(
    projection: Arc<SearchProjection>,
    gate: &HookGate,
    workers: usize,
    expected: &ProjectionIdentity,
    bounds: SeedBounds,
    budget: &EvalBudget,
    barrier: &mut dyn FnMut(SeedBarrier),
) -> Result<ClosedSeed, QuiesceRefused> {
    quiesce_at(projection, gate, workers, expected, bounds, budget, barrier)
}

#[cfg(not(feature = "test-support"))]
#[derive(Clone, Copy)]
enum SeedBarrier {
    BeforeCheckpoint,
    AfterCheckpoint,
    AfterClose,
}

#[allow(clippy::result_large_err)]
fn quiesce_at(
    projection: Arc<SearchProjection>,
    gate: &HookGate,
    workers: usize,
    expected: &ProjectionIdentity,
    bounds: SeedBounds,
    budget: &EvalBudget,
    barrier: &mut dyn FnMut(SeedBarrier),
) -> Result<ClosedSeed, QuiesceRefused> {
    let admission = match gate.admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload) {
        Ok(admission) => admission,
        Err(denial) => return Err(refused(Some(projection), SeedRefusal::Denied(denial))),
    };
    // The grant's token fires when the gate's manifest or identity changes after the admission; admitted work polls it beside the budget.
    let ended: Ended = Arc::new({
        let budget = budget.clone();
        let invalidated = admission.invalidated.clone();
        move || budget.is_exhausted() || invalidated.is_cancelled()
    });
    if workers > 0 {
        return Err(refused(
            Some(projection),
            SeedRefusal::ActiveWorkers(workers),
        ));
    }
    let projection = match Arc::try_unwrap(projection) {
        Ok(projection) => projection,
        Err(shared) => {
            let others = Arc::strong_count(&shared) - 1;
            return Err(refused(
                Some(shared),
                SeedRefusal::ActiveConnections(others),
            ));
        }
    };
    if let Some(quarantine) = projection.quarantine() {
        return Err(refused(
            Some(Arc::new(projection)),
            SeedRefusal::Quarantined(quarantine),
        ));
    }
    barrier(SeedBarrier::BeforeCheckpoint);
    let mut last = (0, 0, 0);
    let mut completed = false;
    for _ in 0..bounds.checkpoint_attempts.get() {
        if ended() {
            return Err(refused(Some(Arc::new(projection)), SeedRefusal::Cancelled));
        }
        // The checkpoint deadline caps SQLite's busy-handler wait; the budget caps the deadline.
        let attempt_deadline = Instant::now() + bounds.attempt_wait;
        let deadline = budget
            .deadline()
            .map_or(attempt_deadline, |budget| budget.min(attempt_deadline));
        last = match projection.checkpoint_truncate(deadline) {
            Ok(result) => result,
            Err(SearchProjectionError::Store(StoreError::Deadline)) => {
                return Err(refused(Some(Arc::new(projection)), SeedRefusal::Cancelled));
            }
            Err(error) => {
                return Err(refused(
                    Some(Arc::new(projection)),
                    SeedRefusal::Store(error.to_string()),
                ));
            }
        };
        // `busy` is set when a reader or writer held the checkpoint back; the frame counts are diagnostic. A TRUNCATE checkpoint that was not held back has reset the log.
        if last.0 == 0 {
            completed = true;
            break;
        }
    }
    if !completed {
        return Err(refused(
            Some(Arc::new(projection)),
            SeedRefusal::CheckpointBlocked {
                attempts: bounds.checkpoint_attempts.get(),
                wal_frames: last.1,
                checkpointed: last.2,
            },
        ));
    }
    barrier(SeedBarrier::AfterCheckpoint);
    // The checkpoint may have outlived the budget or the grant; the projection is handed back open rather than closed for a verification that would only report that.
    if ended() {
        return Err(refused(Some(Arc::new(projection)), SeedRefusal::Cancelled));
    }
    let (path, lease) = projection.close();
    barrier(SeedBarrier::AfterClose);
    let verification = verify_closed_until(&path, expected, bounds.max_bytes, &ended)
        .map_err(|refusal| refused(None, refusal))?;
    Ok(ClosedSeed {
        path,
        verification,
        lease,
    })
}

/// # Errors
///
/// Returns [`SeedRefusal::SidecarPresent`], [`SeedRefusal::TooLarge`], [`SeedRefusal::Cancelled`], or [`SeedRefusal::Io`].
fn closed_bytes(path: &Path, max_bytes: u64, ended: &Ended) -> Result<(u64, String), SeedRefusal> {
    let io = |error: io::Error| SeedRefusal::Io(error.kind().to_string());
    // SQLite unlinks the log and the shared-memory index when the last connection closes; a rollback journal belongs to no closed database.
    for suffix in JOURNAL_SUFFIXES {
        match fs::symlink_metadata(sidecar_path(path, suffix)) {
            Ok(_) => return Err(SeedRefusal::SidecarPresent(suffix.to_owned())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(io(error)),
        }
    }
    let bytes = fs::metadata(path).map_err(io)?.len();
    if bytes > max_bytes {
        return Err(SeedRefusal::TooLarge {
            bytes,
            max: max_bytes,
        });
    }
    Ok((bytes, file_sha256(path, ended)?))
}

/// Verifies a closed database file on its own connection: no sidecar, `integrity_check` ok, the projection's storage baseline, no foreign-key violations, one lexical row per live occurrence, the identity `expected`, exactly one live generation of that identity, a checkpoint row, no work admitted to a worker, every completed job with its vector, and every vector of its generation's dimension. Returns the report with the file's digest. The hash and every statement poll `budget`, so cancellation or the deadline ends verification instead of holding the closed file.
///
/// # Errors
///
/// Returns the first failing check as its [`SeedRefusal`], or [`SeedRefusal::Cancelled`] when the budget ends first.
pub fn verify_closed(
    path: &Path,
    expected: &ProjectionIdentity,
    max_bytes: u64,
    budget: &EvalBudget,
) -> Result<SeedVerification, SeedRefusal> {
    let budget = budget.clone();
    let ended: Ended = Arc::new(move || budget.is_exhausted());
    verify_closed_until(path, expected, max_bytes, &ended)
}

/// Whether the work should stop: the budget ended, or for `quiesce` the grant was revoked too.
type Ended = Arc<dyn Fn() -> bool + Send + Sync>;

/// [`verify_closed`] over any cancellation predicate; `quiesce` combines the budget with the grant's token.
fn verify_closed_until(
    path: &Path,
    expected: &ProjectionIdentity,
    max_bytes: u64,
    ended: &Ended,
) -> Result<SeedVerification, SeedRefusal> {
    let (bytes, sha256) = closed_bytes(path, max_bytes, ended)?;
    // `immutable` reads the file as it is: no log is created, replayed, or expected.
    let conn = Connection::open_with_flags(
        immutable_uri(path),
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| SeedRefusal::Store(error.to_string()))?;
    // The handler interrupts the running statement once the budget ends or the grant is revoked; the interrupted statement's error is reported as the cancellation it is.
    let polled = Arc::clone(ended);
    conn.progress_handler(1_000, Some(move || polled()))
        .map_err(|error| SeedRefusal::Store(error.to_string()))?;
    let store = |error: rusqlite::Error| {
        if ended() {
            SeedRefusal::Cancelled
        } else {
            SeedRefusal::Store(error.to_string())
        }
    };
    let integrity: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(store)?;
    if integrity != "ok" {
        return Err(SeedRefusal::Integrity(integrity));
    }
    // The same classification `SearchProjection::open` runs through `open_sqlite`, so a certified file is one the projection reopens.
    verify_baseline(&conn, retrieval::BASELINE).map_err(|error| {
        if ended() {
            SeedRefusal::Cancelled
        } else {
            SeedRefusal::Baseline(error.to_string())
        }
    })?;
    // Each row is checked: an interrupted scan yields an error row, which is the cancellation, not a violation.
    let violations: u64 = conn
        .prepare("PRAGMA foreign_key_check")
        .and_then(|mut statement| {
            let mut violations = 0u64;
            for row in statement.query_map([], |_| Ok(()))? {
                row?;
                violations += 1;
            }
            Ok(violations)
        })
        .map_err(store)?;
    if violations > 0 {
        return Err(SeedRefusal::ForeignKeys(violations));
    }
    // The projection's own readers define the identity and checkpoint rows, so the certifier and the writer read them by one rule.
    // A statement the handler interrupted is the cancellation, not a corrupt control row.
    let interrupted = |refusal: SeedRefusal| {
        move |_| {
            if ended() {
                SeedRefusal::Cancelled
            } else {
                refusal.clone()
            }
        }
    };
    let identity = retrieval::read_identity(&conn)
        .map_err(interrupted(SeedRefusal::Identity))?
        .ok_or(SeedRefusal::Identity)?;
    identity
        .require_compatible(expected)
        .map_err(|_| SeedRefusal::IdentityMismatch)?;
    retrieval::lexical::probe_engine(&conn)
        .and_then(|_| retrieval::lexical::verify_rows(&conn))
        .map_err(|error| {
            if ended() {
                SeedRefusal::Cancelled
            } else if error == retrieval::ProjectionError::CorruptRow {
                SeedRefusal::LexicalRows
            } else {
                SeedRefusal::Store(error.to_string())
            }
        })?;
    // A retired generation is one the projection refuses to queue work for, and several live generations of one identity would leave the certificate naming an arbitrary one; the seed's generation is the single live row.
    let mut live: Vec<(String, String)> = conn
        .prepare(
            "SELECT generation_id,state FROM vector_generations
             WHERE embedding_model=?1 AND tokenizer_fingerprint=?2 AND vector_dimension=?3 AND generation_epoch=?4
               AND state<>'retired'
             ORDER BY generation_id LIMIT 2",
        )
        .and_then(|mut statement| {
            statement
                .query_map(
                    rusqlite::params![
                        identity.embedding_model,
                        identity.tokenizer_fingerprint,
                        identity.vector_dimension,
                        i64::try_from(identity.generation_epoch)
                            .map_err(|_| rusqlite::Error::InvalidQuery)?
                    ],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?
                .collect()
        })
        .map_err(store)?;
    if live.len() != 1 {
        return Err(SeedRefusal::Generation);
    }
    let (generation_id, generation_state) = live.remove(0);
    let checkpoint = retrieval::batch::read_checkpoint(&conn, &identity.kernel_incarnation_id)
        .map_err(interrupted(SeedRefusal::Checkpoint))?
        .ok_or(SeedRefusal::Checkpoint)?;
    // The schema admits a NULL hold, read back as empty; `apply_batch` refuses an empty hold, so no batch could extend that checkpoint.
    if checkpoint.hold_id.is_empty() {
        return Err(SeedRefusal::Checkpoint);
    }
    let count = |sql: &str| -> Result<u64, SeedRefusal> {
        conn.query_row(sql, [], |row| row.get::<_, i64>(0))
            .map_err(store)
            .and_then(|n| {
                u64::try_from(n).map_err(|_| SeedRefusal::Store("negative count".to_owned()))
            })
    };
    // A retired generation's vectors stay until the sweep reclaims them, so each vector is judged against its own generation's dimension, not the live one's.
    let off_dimension = conn
        .query_row(
            "SELECT count(*) FROM occurrence_vectors v JOIN vector_generations g ON g.generation_id=v.generation_id
             WHERE v.vector_dimension<>g.vector_dimension",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map_err(store)?;
    if off_dimension > 0 {
        return Err(SeedRefusal::VectorContract(off_dimension.unsigned_abs()));
    }
    let occurrences = count("SELECT count(*) FROM occurrences")?;
    let tombstones = count("SELECT count(*) FROM occurrence_tombstones")?;
    let pending_jobs = count("SELECT count(*) FROM embedding_jobs WHERE state='pending'")?;
    let admitted_jobs = count("SELECT count(*) FROM embedding_jobs WHERE state='admitted'")?;
    if admitted_jobs > 0 {
        return Err(SeedRefusal::AdmittedWork(admitted_jobs));
    }
    let vectorless = count(
        "SELECT count(*) FROM embedding_jobs j WHERE j.state IN ('embedded','published')
           AND NOT EXISTS(SELECT 1 FROM occurrence_vectors v
                          WHERE v.occurrence_id=j.occurrence_id AND v.generation_id=j.generation_id)",
    )?;
    if vectorless > 0 {
        return Err(SeedRefusal::VectorlessJobs(vectorless));
    }
    let vectors = count("SELECT count(*) FROM occurrence_vectors")?;
    drop(conn);
    // The handler runs every thousand VM steps, so a short final statement may finish without a poll; the certificate is issued only if nothing ended meanwhile.
    if ended() {
        return Err(SeedRefusal::Cancelled);
    }
    Ok(SeedVerification {
        schema: REPORT_SCHEMA,
        schema_version: identity.schema_version,
        kernel_incarnation_id: identity.kernel_incarnation_id,
        projection_policy_version: identity.projection_policy_version,
        identity_contract_version: identity.identity_contract_version,
        limit_manifest_protocol_version: identity.limit_manifest_protocol_version,
        embedding_model: identity.embedding_model,
        tokenizer_fingerprint: identity.tokenizer_fingerprint,
        analysis_identity: Some(identity.analysis_identity),
        vector_dimension: identity.vector_dimension,
        generation_epoch: identity.generation_epoch,
        generation_id,
        generation_state,
        snapshot_commit_seq: checkpoint.snapshot_commit_seq,
        checkpoint_commit_seq: checkpoint.checkpoint_commit_seq,
        hold_id: checkpoint.hold_id,
        occurrences,
        tombstones,
        pending_jobs,
        admitted_jobs,
        vectors,
        bytes,
        sha256,
    })
}

/// The staged seed: the generation digest that names the directory object holding the seed and its report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedSeed {
    pub digest: String,
    pub verification: SeedVerification,
}

/// The manifest identity a seed stages under: the target names the seed kind, the contract slot carries the compatibility identity's digest, the inputs slot the verification report's digest, and the payload slot the seed bytes' digest. No release contract or inputs lock exists for a seed; the slots bind what a seed has.
pub fn seed_stage_meta(verification: &SeedVerification) -> StageMeta {
    // A JSON array delimits each field, so identities whose strings contain the delimiter still hash apart.
    let mut fields = vec![
        serde_json::Value::from(verification.schema_version),
        serde_json::Value::from(verification.projection_policy_version.as_str()),
        serde_json::Value::from(verification.identity_contract_version.as_str()),
        serde_json::Value::from(verification.limit_manifest_protocol_version.as_str()),
        serde_json::Value::from(verification.embedding_model.as_str()),
        serde_json::Value::from(verification.tokenizer_fingerprint.as_str()),
    ];
    if let Some(analysis_identity) = &verification.analysis_identity {
        fields.push(serde_json::Value::from(analysis_identity.as_str()));
    }
    fields.push(serde_json::Value::from(verification.vector_dimension));
    fields.push(serde_json::Value::from(verification.generation_epoch));
    let compatibility = serde_json::to_vec(&fields).expect("identity serialization cannot fail");
    StageMeta {
        target: SEED_TARGET.to_owned(),
        release_contract_sha256: hex(&Sha256::digest(&compatibility)),
        inputs_lock_sha256: verification.report_sha256(),
        source_payload_manifest_sha256: verification.sha256.clone(),
    }
}

/// Checks that the closed seed still holds the certified bytes, writes its report into `report_dir`, and stages both into `store` under [`seed_stage_meta`]. A seed whose bytes changed since it was closed is refused: its certificate named other bytes. `transaction` is the caller's exclusive hold on the store's `transaction.lock`, which the store requires of every mutator and which keeps a concurrent host launcher's `prune` from reclaiming the staging temp or the published seed; hold it until the digest is pinned. That lock also serializes every stager, so a `seed-report.json.*` file found in `report_dir` on entry was left by a process cut mid-staging and is removed, as is every staging temp of `store`; a temp that cannot be removed is reported and stops no stage. `report_dir` is for this store's stagers only.
///
/// # Errors
///
/// Returns [`SeedRefusal::BytesChanged`] when the file's size or digest differs from the certificate, [`SeedRefusal::SidecarPresent`] when a connection has the file open, and [`SeedRefusal::Staging`] for the store's refusal; nothing is selected in any case.
pub fn stage(
    seed: &ClosedSeed,
    store: &GenerationStore,
    transaction: &LifecycleTransactionLock,
    report_dir: &Path,
    protected: &BTreeSet<String>,
) -> Result<StagedSeed, SeedRefusal> {
    let io = |error: io::Error| SeedRefusal::Io(error.kind().to_string());
    verify_certificate(seed)?;
    // Under the exclusive transaction lock no other stager is live, so every staging temp of the store and every report already here is stale. The store refuses another lock before anything goes. A temp with a database holds every erase at `pending`.
    let left = store.remove_staging_temps(transaction);
    report_left_temps(&left.map_err(|error| SeedRefusal::Staging(error.to_string()))?);
    for entry in fs::read_dir(report_dir).map_err(io)?.flatten() {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with(SEED_REPORT_FILE)
        {
            fs::remove_file(entry.path()).map_err(io)?;
        }
    }
    let report_path = report_dir.join(format!("{SEED_REPORT_FILE}.tmp"));
    let report = seed.verification.canonical_bytes();
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags((OFlags::NOFOLLOW | OFlags::CLOEXEC).bits() as i32)
        .open(&report_path)
        .map_err(io)?;
    if let Err(error) = file.write_all(&report) {
        drop(file);
        let _ = fs::remove_file(&report_path);
        return Err(io(error));
    }
    drop(file);
    let manifest = seed.verification.stage_manifest();
    let sources = manifest_sources(&manifest, |path| match path {
        SEED_FILE => Some(seed.path.clone()),
        SEED_REPORT_FILE => Some(report_path.clone()),
        _ => None,
    })
    .ok_or_else(|| SeedRefusal::Staging("unexpected seed manifest path".to_owned()))?;
    let staged = store.stage(&sources, &seed_stage_meta(&seed.verification), protected);
    let _ = fs::remove_file(&report_path);
    let digest = staged.map_err(|error| match error {
        GenerationError::InsufficientStorage => SeedRefusal::InsufficientStorage,
        other => SeedRefusal::Staging(other.to_string()),
    })?;
    if digest != manifest.digest() {
        return Err(SeedRefusal::BytesChanged);
    }
    Ok(StagedSeed {
        digest,
        verification: seed.verification.clone(),
    })
}

/// One [`SourceSpec`] per manifest file, each carrying the manifest's size and hash so the store refuses a source that changed after the manifest was computed; `None` when `resolve` does not know a path.
pub(crate) fn manifest_sources(
    manifest: &GenerationManifest,
    resolve: impl Fn(&str) -> Option<PathBuf>,
) -> Option<Vec<SourceSpec>> {
    manifest
        .files
        .iter()
        .map(|file| {
            Some(SourceSpec {
                rel_path: file.path.clone(),
                source: resolve(&file.path)?,
                executable: false,
                expected_size: Some(file.size),
                expected_sha256: Some(file.sha256.clone()),
            })
        })
        .collect()
}

pub(crate) fn verify_certificate(seed: &ClosedSeed) -> Result<(), SeedRefusal> {
    let never: Ended = Arc::new(|| false);
    match closed_bytes(&seed.path, u64::MAX, &never) {
        Ok((bytes, sha256))
            if bytes == seed.verification.bytes && sha256 == seed.verification.sha256 =>
        {
            Ok(())
        }
        Ok(_) => Err(SeedRefusal::BytesChanged),
        Err(refusal) => Err(refusal),
    }
}

fn file_sha256(path: &Path, ended: &Ended) -> Result<String, SeedRefusal> {
    let io = |error: io::Error| SeedRefusal::Io(error.kind().to_string());
    let mut file = File::open(path).map_err(io)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        if ended() {
            return Err(SeedRefusal::Cancelled);
        }
        let read = file.read(&mut buffer).map_err(io)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex(&hasher.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
