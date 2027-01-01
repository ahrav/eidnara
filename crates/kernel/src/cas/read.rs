use rusqlite::{OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};

use super::ingest::class_given_by;
use super::{
    ArtifactDestination, ArtifactEgressFacts, ArtifactEligibility, ArtifactError,
    ArtifactErrorKind, ArtifactHandle, EligibilityDeniedReason, ProviderEgress, is_artifact_digest,
    read_capped,
};
use crate::durable_fs::open_regular_nofollow;
use crate::evidence_holder::holds;
use crate::{CachedSql, KernelError, KernelStore, ProjectScope, Sensitivity, map_sqlite};

/// What an artifact read answers for an engine error on its metadata, whose corrupt class it notes.
pub(crate) fn metadata_unavailable(error: rusqlite::Error) -> ArtifactError {
    crate::note_corrupt(&error);
    ArtifactError::new(ArtifactErrorKind::ReferenceUnavailable)
}

impl KernelStore {
    #[cfg(feature = "test-support")]
    pub fn verified_object_reads_for_test(&self) -> usize {
        self.verified_object_reads
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    /// The stored byte length of the artifact `handle` names, or `None` when [`Self::read_artifact`] would refuse the reference: no live evidence row pairs that evidence id with that digest, or the digest carries a purge tombstone. Reads metadata only, so a caller can hold the length against a bound before it issues a read. The length is as stored and is not checked against the object: a damaged row can understate it, and it does not bound what [`Self::read_artifact`] reads.
    ///
    /// Returns `InvalidInput` for malformed digests and `ReferenceUnavailable` when metadata cannot be read or the stored length is below zero.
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
        length
            .map(u64::try_from)
            .transpose()
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceUnavailable))
    }

    /// Reads and verifies an artifact referenced by live evidence.
    ///
    /// The metadata snapshot must contain the exact evidence and digest pair, and no purge tombstone may exist. Object reads reject links and non-regular files, enforce the object size cap, and verify the SHA-256 digest before returning bytes.
    ///
    /// Returns `InvalidInput` for malformed digests, `ReferenceUnavailable` for stale or tombstoned references and when metadata cannot be read, `MissingObject` for inaccessible storage, and `CorruptObject` for oversized or digest-mismatched content.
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
    /// stored class judges the same rows the verdict did. It names no project
    /// and folds every holder's rows; a reader that answers one project asks
    /// [`Self::artifact_egress_facts_for`]. The digest alone is read of
    /// `handle`: an answer says nothing of its evidence id.
    ///
    /// Returns `InvalidInput` for malformed digests and `ReferenceUnavailable` when metadata cannot be read.
    pub fn artifact_egress_facts(
        &self,
        handle: &ArtifactHandle,
        destination: ArtifactDestination,
    ) -> Result<ArtifactEgressFacts, ArtifactError> {
        self.egress_facts(ArtifactFacts::OfEveryHolder, handle, destination)
    }

    /// [`Self::artifact_egress_facts`] as `asker` holds the bytes: by the live
    /// rows of its own project and those whose holder
    /// [`Self::evidence_holder`] cannot read or refuses as
    /// `CorruptCanonicalRow`. Where a live row of the second kind enters the
    /// class, the ended rows of both kinds count too. Bytes of which it holds none read as bytes
    /// that nobody holds, which for a local destination is `Allowed` with no
    /// class: a caller that gives bytes out refuses it. A purge is told only
    /// where a row, live or ended, is one of those and still names the digest,
    /// which an erase takes from an ended row ([`crate::is_forgotten_address`]).
    ///
    /// Returns `InvalidInput` for malformed digests and `ReferenceUnavailable` when metadata cannot be read, the holder of a row that would tighten the class included.
    pub fn artifact_egress_facts_for(
        &self,
        asker: &ProjectScope,
        handle: &ArtifactHandle,
        destination: ArtifactDestination,
    ) -> Result<ArtifactEgressFacts, ArtifactError> {
        self.egress_facts(ArtifactFacts::Of(asker), handle, destination)
    }

    fn egress_facts(
        &self,
        whose: ArtifactFacts<'_>,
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
        let facts = whose
            .read(&snapshot, &handle.digest, destination)
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceUnavailable))?;
        drop(snapshot);
        drop(reader);
        Ok(facts)
    }
}

/// Whose evidence the facts of an artifact are read from.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ArtifactFacts<'a> {
    /// Every holder's, for a reader that answers no project.
    OfEveryHolder,
    /// What the project reads of its own: the verdict and the class behind it.
    Of(&'a ProjectScope),
    /// [`Self::Of`] for a judge, which reads the verdict alone: the class can be missing where one is stored.
    Judged(&'a ProjectScope),
}

impl ArtifactFacts<'_> {
    /// The egress facts for `digest` as `tx` sees them. The caller has already checked the digest's shape.
    pub(crate) fn read(
        self,
        tx: &rusqlite::Transaction<'_>,
        digest: &str,
        destination: ArtifactDestination,
    ) -> Result<ArtifactEgressFacts, KernelError> {
        match self {
            Self::OfEveryHolder => egress_facts_tx(tx, digest, destination, None),
            Self::Of(asker) => egress_facts_tx(tx, digest, destination, Some(asker)),
            Self::Judged(asker) => {
                // Rows, live and ended, that allow the bytes to a local reader allow them by any part of the rows and by
                // none, so whose they are is not read. This is the read behind each memory served, and a holder costs more than the
                // rest of it.
                if destination == ArtifactDestination::Local {
                    let facts = egress_facts_tx(tx, digest, destination, None)?;
                    if facts.eligibility == ArtifactEligibility::Allowed {
                        return Ok(ArtifactEgressFacts {
                            stored_class: None,
                            ..facts
                        });
                    }
                }
                egress_facts_tx(tx, digest, destination, Some(asker))
            }
        }
    }
}

/// The facts over the live rows that `asker` counts among its own, and with none over every holder's rows, the ended ones
/// too where one is live.
fn egress_facts_tx(
    tx: &rusqlite::Transaction<'_>,
    digest: &str,
    destination: ArtifactDestination,
    asker: Option<&ProjectScope>,
) -> Result<ArtifactEgressFacts, KernelError> {
    let tombstoned = tx
        .query_row_cached(
            "SELECT 1 FROM artifact_purge_tombstones WHERE artifact_digest=?1",
            [digest],
            |_| Ok(()),
        )
        .optional()
        .map_err(map_sqlite)?
        .is_some();
    let told_of_the_purge = ArtifactEgressFacts {
        eligibility: ArtifactEligibility::Denied(EligibilityDeniedReason::Tombstoned),
        stored_class: None,
    };
    if tombstoned && asker.is_none() {
        return Ok(told_of_the_purge);
    }
    // The ended rows of purged bytes count too. The first row that the asker counts ends that read, so none of them
    // enters the fold.
    let mut statement = tx
        .prepare_cached(
            "SELECT evidence_id,sensitivity_class,provider_egress_class FROM evidence_meta
             WHERE artifact_digest=?1 AND (invalidated_commit_seq IS NULL OR ?2 OR ?3 AND EXISTS(
                SELECT 1 FROM evidence_meta WHERE artifact_digest=?1 AND invalidated_commit_seq IS NULL))",
        )
        .map_err(map_sqlite)?;
    let mut rows = statement
        .query(params![digest, tombstoned, asker.is_none()])
        .map_err(map_sqlite)?;
    let mut stored_class: Option<(Sensitivity, ProviderEgress)> = None;
    let mut rests_on_nobodys = false;
    while let Some(row) = rows.next().map_err(map_sqlite)? {
        // A label that is no text, as damage leaves it, reads as the strictest, as an unknown one does.
        let label = |column| -> Result<&str, KernelError> {
            let stored = row.get_ref(column).map_err(map_sqlite)?;
            Ok(stored.as_str().unwrap_or_default())
        };
        let class = (
            Sensitivity::from_stored(label(1)?),
            ProviderEgress::from_stored(label(2)?),
        );
        let folded = stored_class.map_or(class, |(sensitivity, egress)| {
            (
                sensitivity.restrictive(class.0),
                egress.restrictive(class.1),
            )
        });
        // A row that tightens nothing changes no answer, so its holder is not read.
        if stored_class == Some(folded) {
            continue;
        }
        if let Some(asker) = asker {
            let evidence_id: String = row.get(0).map_err(map_sqlite)?;
            match holds(tx, &evidence_id, asker)? {
                Some(false) => continue,
                own => rests_on_nobodys |= own.is_none(),
            }
        }
        if tombstoned {
            return Ok(told_of_the_purge);
        }
        stored_class = Some(folded);
    }
    // A live row of the project's own has the class of its ended references too. One of no readable holder has not.
    if rests_on_nobodys && let (Some(asker), Some(class)) = (asker, stored_class) {
        stored_class = Some(class_given_by(tx, asker.digest(), digest, class)?);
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
