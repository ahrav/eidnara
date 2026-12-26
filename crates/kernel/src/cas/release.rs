//! Gives up the bytes of one evidence row and keeps the row: a source held as a reference alone.
//!
//! The row keeps the digest and the byte length of the source, and the descriptor that cites it keeps where
//! the source stands. The object goes only where no live row of another class names the digest, so a source
//! kept whole beside it keeps its bytes. A reader that brings the bytes from where the source stands checks
//! them against the row: [`KernelStore::artifact_byte_length`] answers the length for the evidence and digest
//! pair, and the digest is the SHA-256 of the bytes.

use rusqlite::{TransactionBehavior, params};

use super::{ArtifactError, ArtifactErrorKind};
use crate::envelope::{CommitIntent, check_fence, commit_with_writer};
use crate::{CachedSql, KernelError, KernelStore};

/// `retention_class` of an evidence row whose bytes the store gave up on purpose. Like every retention
/// class, the text is a storage-format value matched byte for byte.
pub const REFERENCE_RETENTION_CLASS: &str = "reference";

/// What [`KernelStore::release_artifact_bytes`] left of one evidence row's artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleasedBytes {
    pub digest: String,
    /// The byte length the row records for the source.
    pub byte_length: u64,
    /// The object bytes this call removed: 0 where a live row of another class keeps the object, or where an
    /// earlier call removed it.
    pub bytes_freed: u64,
}

/// The most evidence rows one release commit takes, so its updates and unlinks stay bounded under the single
/// writer.
pub const MAX_RELEASED_PER_COMMIT: usize = 1024;

impl KernelStore {
    /// Marks each live evidence row of `evidence_ids` as a reference alone in one commit, and removes each
    /// row's object unless a live row of another class names the same digest. The rows stay live, so every row
    /// that cites them stays valid, and [`Self::read_artifact`] answers [`ArtifactErrorKind::BytesReleased`]
    /// for a row while no object stands for it. A repeat under the same intent replays the commit and
    /// finishes the unlinks an earlier call left. The answer is in the order of `evidence_ids`.
    ///
    /// # Errors
    ///
    /// `InvalidInput` for no id or more than [`MAX_RELEASED_PER_COMMIT`]; `ReferenceUnavailable`, with nothing
    /// released, where an id names no live row, its digest is purged, or a live capture pin holds its bytes
    /// for a consumer; `ReferenceCommit` where the commit or an unlink failed.
    pub fn release_artifact_bytes(
        &self,
        intent: CommitIntent,
        evidence_ids: &[&str],
    ) -> Result<Vec<ReleasedBytes>, ArtifactError> {
        if evidence_ids.is_empty() || evidence_ids.len() > MAX_RELEASED_PER_COMMIT {
            return Err(ArtifactError::new(ArtifactErrorKind::InvalidInput));
        }
        let failed = |_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit);
        let mut writer = self
            .lock_writer()
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))?;
        let receipt = commit_with_writer(
            &mut writer,
            self,
            intent.derived("release", "release"),
            |envelope| {
                let mut released: Vec<(String, u64)> = Vec::with_capacity(evidence_ids.len());
                for evidence_id in evidence_ids {
                    let pinned: bool = envelope
                        .tx
                        .query_row_cached(
                            "SELECT EXISTS(SELECT 1 FROM capture_pin_refs r
                                           JOIN capture_pins p USING(capture_pin_id)
                                           WHERE r.evidence_id=?1
                                             AND COALESCE(r.released_at,p.released_at) IS NULL)",
                            [evidence_id],
                            |row| row.get(0),
                        )
                        .map_err(|_| KernelError::Io)?;
                    if pinned {
                        return Err(KernelError::Conflict);
                    }
                    let changed = envelope
                        .tx
                        .execute_cached(
                            "UPDATE evidence_meta SET retention_class=?1
                             WHERE evidence_id=?2 AND invalidated_commit_seq IS NULL
                               AND NOT EXISTS(SELECT 1 FROM artifact_purge_tombstones t
                                              WHERE t.artifact_digest=evidence_meta.artifact_digest)",
                            params![REFERENCE_RETENTION_CLASS, evidence_id],
                        )
                        .map_err(|_| KernelError::Io)?;
                    if changed != 1 {
                        return Err(KernelError::NotFound);
                    }
                    let (digest, length): (String, i64) = envelope
                        .tx
                        .query_row_cached(
                            "SELECT artifact_digest,byte_length FROM evidence_meta WHERE evidence_id=?1",
                            [evidence_id],
                            |row| Ok((row.get(0)?, row.get(1)?)),
                        )
                        .map_err(|_| KernelError::Io)?;
                    released.push((digest, u64::try_from(length).unwrap_or(0)));
                }
                serde_json::to_string(&released).map_err(|_| KernelError::Io)
            },
            || Ok(()),
        )
        .map_err(|error| match error {
            KernelError::NotFound | KernelError::Conflict => {
                ArtifactError::new(ArtifactErrorKind::ReferenceUnavailable)
            }
            _ => ArtifactError::new(ArtifactErrorKind::ReferenceCommit),
        })?;
        let released: Vec<(String, u64)> = serde_json::from_str(&receipt.result)
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))?;
        // As a reclaim does, the unlinks run inside a fenced write transaction, with the commit that let the
        // bytes go recorded ahead of them: a store that lost that commit with its log would hold a row of
        // another class over bytes that are gone.
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))?;
        check_fence(&tx, self.lease_epoch()).map_err(failed)?;
        self.record_acknowledged_tip(&tx).map_err(failed)?;
        let mut answer = Vec::with_capacity(released.len());
        for (digest, byte_length) in released {
            let kept: bool = tx
                .query_row_cached(
                    "SELECT EXISTS(SELECT 1 FROM evidence_meta
                                   WHERE artifact_digest=?1 AND invalidated_commit_seq IS NULL
                                     AND retention_class<>?2)",
                    params![digest, REFERENCE_RETENTION_CLASS],
                    |row| row.get(0),
                )
                .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))?;
            let bytes_freed = if kept {
                0
            } else {
                self.unlink_artifact(&digest).map_err(failed)?.1
            };
            answer.push(ReleasedBytes {
                digest,
                byte_length,
                bytes_freed,
            });
        }
        tx.commit()
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))?;
        Ok(answer)
    }
}
