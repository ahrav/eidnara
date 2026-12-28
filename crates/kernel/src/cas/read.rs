use rusqlite::{OptionalExtension, TransactionBehavior};
use sha2::{Digest, Sha256};

use super::{
    ArtifactDestination, ArtifactEgressFacts, ArtifactEligibility, ArtifactError,
    ArtifactErrorKind, ArtifactHandle, EligibilityDeniedReason, ProviderEgress, is_artifact_digest,
    read_capped,
};
use crate::durable_fs::open_regular_nofollow;
use crate::{KernelStore, Sensitivity, note_corrupt};

/// What an artifact read answers for an engine error on its metadata, whose corrupt class it notes.
pub(crate) fn metadata_unavailable(error: rusqlite::Error) -> ArtifactError {
    note_corrupt(&error);
    ArtifactError::new(ArtifactErrorKind::ReferenceUnavailable)
}

impl KernelStore {
    #[cfg(feature = "test-support")]
    pub fn verified_object_reads_for_test(&self) -> usize {
        self.verified_object_reads
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    /// The stored byte length of the artifact `handle` names, or `None` when [`Self::read_artifact`] would refuse the reference: no live evidence row pairs that evidence id with that digest, or the digest carries a purge tombstone. Reads metadata only, so a caller can bound a read before issuing it.
    ///
    /// Returns `InvalidInput` for malformed digests and `ReferenceUnavailable` when metadata cannot be read.
    pub fn artifact_byte_length(
        &self,
        handle: &ArtifactHandle,
    ) -> Result<Option<u64>, ArtifactError> {
        if !is_artifact_digest(&handle.digest) {
            return Err(ArtifactError::new(ArtifactErrorKind::InvalidInput));
        }
        let reader = self
            .lock_reader()
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceUnavailable))?;
        let length: Option<i64> = reader
            .query_row(
                "SELECT e.byte_length FROM evidence_meta e
                 WHERE e.evidence_id=?1 AND e.artifact_digest=?2 AND e.invalidated_commit_seq IS NULL
                   AND NOT EXISTS(SELECT 1 FROM artifact_purge_tombstones t
                                  WHERE t.artifact_digest=e.artifact_digest)",
                [&handle.evidence_id, &handle.digest],
                |row| row.get(0),
            )
            .optional()
            .map_err(metadata_unavailable)?;
        Ok(length.map(|length| u64::try_from(length).unwrap_or(0)))
    }

    /// Reads and verifies an artifact referenced by live evidence.
    ///
    /// The metadata snapshot must contain the exact evidence and digest pair, and no purge tombstone may exist. Object reads reject links and non-regular files, enforce the object size cap, and verify the SHA-256 digest before returning bytes.
    ///
    /// Returns `InvalidInput` for malformed digests, `ReferenceUnavailable` for stale or tombstoned references, `MissingObject` for inaccessible storage, and `CorruptObject` for oversized or digest-mismatched content.
    pub fn read_artifact(&self, handle: &ArtifactHandle) -> Result<Vec<u8>, ArtifactError> {
        if !is_artifact_digest(&handle.digest) {
            return Err(ArtifactError::new(ArtifactErrorKind::InvalidInput));
        }
        let mut reader = self
            .lock_reader()
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceUnavailable))?;
        let snapshot = reader
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(metadata_unavailable)?;
        let live = snapshot
            .query_row(
                "SELECT 1 FROM evidence_meta
                 WHERE evidence_id=?1 AND artifact_digest=?2 AND invalidated_commit_seq IS NULL",
                [&handle.evidence_id, &handle.digest],
                |_| Ok(()),
            )
            .optional()
            .map_err(metadata_unavailable)?
            .is_some();
        if !live {
            return Err(ArtifactError::new(ArtifactErrorKind::ReferenceUnavailable));
        }
        let tombstoned = snapshot
            .query_row(
                "SELECT 1 FROM artifact_purge_tombstones WHERE artifact_digest=?1",
                [&handle.digest],
                |_| Ok(()),
            )
            .optional()
            .map_err(metadata_unavailable)?
            .is_some();
        drop(snapshot);
        drop(reader);
        if tombstoned {
            return Err(ArtifactError::new(ArtifactErrorKind::ReferenceUnavailable));
        }
        self.read_verified_object(&handle.digest)
    }

    /// Reads the object stored for `digest` under the held `objects` directory and
    /// verifies it before returning its bytes. Links and non-regular entries are
    /// `MissingObject`; content over the size cap or hashing to another digest is
    /// `CorruptObject`. The caller has already validated `digest` and decided
    /// whether the reference is live.
    pub(crate) fn read_verified_object(&self, digest: &str) -> Result<Vec<u8>, ArtifactError> {
        #[cfg(feature = "test-support")]
        self.verified_object_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let missing = || ArtifactError::for_digest(ArtifactErrorKind::MissingObject, digest);
        let corrupt = || ArtifactError::for_digest(ArtifactErrorKind::CorruptObject, digest);
        let shard = self
            .shard_directory(digest, false)
            .map_err(|_| missing())?
            .ok_or_else(missing)?;
        let object = open_regular_nofollow(&shard, &digest[2..]).map_err(|_| missing())?;
        let Some(bytes) = read_capped(object).map_err(|_| missing())? else {
            return Err(corrupt());
        };
        if format!("{:x}", Sha256::digest(&bytes)) != digest {
            return Err(corrupt());
        }
        Ok(bytes)
    }

    /// The egress facts of the reference `handle` names: the class of that reference, not of every reference to
    /// the same bytes.
    ///
    /// A purge tombstone denies every destination. A handle whose evidence id names no reference to the digest is
    /// judged by every holder's live references; where there is none, local use is permitted and remote use denied
    /// as unknown-sensitive. A secret classification denies use; remote use additionally requires normal sensitivity
    /// and provider egress permission.
    ///
    /// Returns `InvalidInput` for malformed digests and `ReferenceUnavailable` when metadata cannot be read.
    pub fn artifact_eligibility(
        &self,
        handle: &ArtifactHandle,
        destination: ArtifactDestination,
    ) -> Result<ArtifactEligibility, ArtifactError> {
        self.artifact_egress_facts(handle, destination)
            .map(|facts| facts.eligibility)
    }

    /// The egress verdict together with the class it was derived from, read
    /// in one snapshot so a caller comparing its own assertion against the
    /// stored class judges the same rows the verdict did.
    pub fn artifact_egress_facts(
        &self,
        handle: &ArtifactHandle,
        destination: ArtifactDestination,
    ) -> Result<ArtifactEgressFacts, ArtifactError> {
        if !is_artifact_digest(&handle.digest) {
            return Err(ArtifactError::new(ArtifactErrorKind::InvalidInput));
        }
        let mut reader = self
            .lock_reader()
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceUnavailable))?;
        let snapshot = reader
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(metadata_unavailable)?;
        let cited = Cited::Evidence(&handle.evidence_id);
        let facts = egress_facts_tx(&snapshot, &handle.digest, cited, destination)
            .map_err(metadata_unavailable)?;
        drop(snapshot);
        drop(reader);
        Ok(facts)
    }
}

/// The references to a digest whose class an egress fact reads.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Cited<'a> {
    /// The reference `evidence_id`.
    Evidence(&'a str),
    /// The references that the decision or observation `object_id` cites.
    By(&'a str),
}

/// The egress facts of `digest` for the references `cited` names, as `tx` sees them: the most restrictive class
/// among the live ones of them. Where `cited` names no reference to the digest, live or ended, the facts are those
/// of every holder's live references, the closed side: such a caller holds no class of its own to be judged by. A
/// route that answers a caller from outside decides whether those facts are that caller's to learn. The caller has
/// already checked the digest's shape.
pub(crate) fn egress_facts_tx(
    tx: &rusqlite::Transaction<'_>,
    digest: &str,
    cited: Cited<'_>,
    destination: ArtifactDestination,
) -> rusqlite::Result<ArtifactEgressFacts> {
    let tombstoned = tx
        .prepare_cached("SELECT 1 FROM artifact_purge_tombstones WHERE artifact_digest=?1")?
        .query_row([digest], |_| Ok(()))
        .optional()?
        .is_some();
    if tombstoned {
        return Ok(ArtifactEgressFacts {
            eligibility: ArtifactEligibility::Denied(EligibilityDeniedReason::Tombstoned),
            stored_class: None,
        });
    }
    let (sql, key) = match cited {
        Cited::Evidence(evidence_id) => (
            "SELECT sensitivity_class,provider_egress_class,invalidated_commit_seq IS NULL
             FROM evidence_meta WHERE artifact_digest=?1 AND evidence_id=?2",
            evidence_id,
        ),
        Cited::By(object_id) => (
            "SELECT sensitivity_class,provider_egress_class,invalidated_commit_seq IS NULL
             FROM evidence_meta WHERE artifact_digest=?1 AND evidence_id IN (
                 SELECT evidence_id FROM decisions WHERE object_id=?2
                 UNION ALL SELECT evidence_id FROM observations WHERE object_id=?2)",
            object_id,
        ),
    };
    let stored_class = match folded_class(tx, sql, &[digest, key])? {
        (true, own) => own,
        (false, _) => {
            let every = "SELECT sensitivity_class,provider_egress_class,1 FROM evidence_meta
                         WHERE artifact_digest=?1 AND invalidated_commit_seq IS NULL";
            folded_class(tx, every, &[digest])?.1
        }
    };
    Ok(ArtifactEgressFacts {
        eligibility: eligibility_for(stored_class, destination),
        stored_class,
    })
}

/// Whether `sql` selects a reference at all, and the most restrictive class among the live ones it selects.
fn folded_class(
    tx: &rusqlite::Transaction<'_>,
    sql: &str,
    keys: &[&str],
) -> rusqlite::Result<(bool, Option<(Sensitivity, ProviderEgress)>)> {
    let mut statement = tx.prepare_cached(sql)?;
    let rows = statement.query_map(rusqlite::params_from_iter(keys), |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, bool>(2)?,
        ))
    })?;
    let mut held = false;
    let mut stored_class: Option<(Sensitivity, ProviderEgress)> = None;
    for row in rows {
        let (sensitivity, egress, live) = row?;
        held = true;
        if !live {
            continue;
        }
        let sensitivity = Sensitivity::from_stored(&sensitivity);
        let egress = ProviderEgress::from_stored(&egress);
        stored_class = Some(match stored_class {
            Some((current_sensitivity, current_egress)) => (
                current_sensitivity.restrictive(sensitivity),
                current_egress.restrictive(egress),
            ),
            None => (sensitivity, egress),
        });
    }
    Ok((held, stored_class))
}

fn eligibility_for(
    stored_class: Option<(Sensitivity, ProviderEgress)>,
    destination: ArtifactDestination,
) -> ArtifactEligibility {
    let Some((sensitivity, egress)) = stored_class else {
        return match destination {
            ArtifactDestination::Local => ArtifactEligibility::Allowed,
            // Bytes no live evidence row classes may hold a secret, so every model destination is denied them.
            ArtifactDestination::Remote | ArtifactDestination::ConfiguredModel => {
                ArtifactEligibility::Denied(EligibilityDeniedReason::UnknownSensitive)
            }
        };
    };
    if let Some(reason) = sensitivity.denies_destination(destination) {
        return ArtifactEligibility::Denied(reason);
    }
    if destination == ArtifactDestination::Remote && egress == ProviderEgress::LocalOnly {
        return ArtifactEligibility::Denied(EligibilityDeniedReason::ProviderRestricted);
    }
    ArtifactEligibility::Allowed
}
