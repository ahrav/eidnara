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
                "SELECT retention_class FROM evidence_meta
                 WHERE evidence_id=?1 AND artifact_digest=?2 AND invalidated_commit_seq IS NULL",
                [&handle.evidence_id, &handle.digest],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(metadata_unavailable)?;
        let Some(retention_class) = live else {
            return Err(ArtifactError::new(ArtifactErrorKind::ReferenceUnavailable));
        };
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
        // A reference alone answers its bytes while a live row of another class keeps the object, and says that
        // they were released where none does; an absent object under any other class stays a missing object.
        self.read_verified_object(&handle.digest).map_err(|error| {
            if error.kind() == ArtifactErrorKind::MissingObject
                && retention_class == super::REFERENCE_RETENTION_CLASS
            {
                ArtifactError::for_digest(ArtifactErrorKind::BytesReleased, &handle.digest)
            } else {
                error
            }
        })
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

    /// Computes the most restrictive live classification for an artifact destination.
    ///
    /// Tombstones deny every destination. Missing live metadata permits local use but denies remote use as unknown-sensitive. Any secret classification denies use; remote use additionally requires normal sensitivity and provider egress permission.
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
        let facts = egress_facts_tx(&snapshot, &handle.digest, destination)
            .map_err(metadata_unavailable)?;
        drop(snapshot);
        drop(reader);
        Ok(facts)
    }
}

/// The egress facts for `digest` as `tx` sees them. The caller has already
/// checked the digest's shape.
pub(crate) fn egress_facts_tx(
    tx: &rusqlite::Transaction<'_>,
    digest: &str,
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
    let mut statement = tx.prepare_cached(
        "SELECT sensitivity_class,provider_egress_class FROM evidence_meta
         WHERE artifact_digest=?1 AND invalidated_commit_seq IS NULL",
    )?;
    let rows = statement.query_map([digest], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    let mut stored_class: Option<(Sensitivity, ProviderEgress)> = None;
    for row in rows {
        let (sensitivity, egress) = row?;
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
    Ok(ArtifactEgressFacts {
        eligibility: eligibility_for(stored_class, destination),
        stored_class,
    })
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
