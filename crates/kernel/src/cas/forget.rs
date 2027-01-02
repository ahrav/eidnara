//! The address of an artifact that retired evidence still tells, and its overwrite behind an erase of the text.

use rusqlite::{OptionalExtension, params};

use super::gc::{ObjectPresence, has_unacknowledged_replay, is_pinned};
use super::{artifact_reference, is_artifact_digest};
use crate::source_descriptor::{SOURCE_DESCRIPTOR_KIND, readdressed};
use crate::{CachedSql, Envelope, KernelError, KernelStore, map_sqlite};

/// The digits that end every forgotten address: the half of a digest that no artifact's has in practice.
const FORGOTTEN: &str = "00000000000000000000000000000000";

/// The address that [`KernelStore::forget_artifact_address`] writes in the place of a digest: the first half of the
/// SHA-256 of the evidence's object id, and zeros. It has the form of a digest and tells nothing of the artifact.
pub(crate) fn forgotten_address(object_id: &str) -> String {
    let id = crate::source_identity::identity_digest(object_id.as_bytes());
    format!("{}{FORGOTTEN}", &id[..64 - FORGOTTEN.len()])
}

/// Whether a stored `artifact_digest` is the address of no artifact, since [`KernelStore::forget_artifact_address`]
/// overwrote the digest.
pub fn is_forgotten_address(artifact_digest: &str) -> bool {
    is_artifact_digest(artifact_digest) && artifact_digest.ends_with(FORGOTTEN)
}

impl KernelStore {
    /// Overwrites, in the commit of `envelope`, what the retired evidence object `object_id` tells of its artifact's
    /// bytes: the digest, the reference and the length in its row, and the digest in the payload of each source
    /// descriptor that cites it. In the digest's place stands a value made of `object_id` alone, which
    /// [`is_forgotten_address`] tells. Returns whether it changed the row; one overwritten before is left. No change
    /// event records it; the commit moves the classification generation, since the class of a served row can rest on the
    /// address.
    ///
    /// Nothing finds the artifact by this row afterwards, so the row keeps its address while anything needs that. The
    /// commit holds the store's writer, which each publication of an object takes, so what is asked here holds in it.
    ///
    /// # Errors
    ///
    /// `NotFound` when no evidence has the id. `Conflict`, with nothing changed, when the evidence is live; when an
    /// active pin holds it; when an entry stands, or cannot be told to be gone, at the object's path, unless other live
    /// evidence names it and, where a descriptor cites this row, a consumer is registered and each has passed it; and when
    /// a descriptor that cites it is of a part of the bytes or has a tool's outcome, whose own digest and length would stay.
    /// `CorruptCanonicalRow` when row, reference and descriptor disagree on the address.
    pub fn forget_artifact_address(
        &self,
        envelope: &mut Envelope<'_>,
        object_id: &str,
    ) -> Result<bool, KernelError> {
        envelope.guarded(|envelope| {
            let tx = envelope.tx;
            let (evidence_id, digest, reference, live): (String, String, String, bool) = tx
                .query_row_cached(
                    "SELECT evidence_id,artifact_digest,artifact_reference,invalidated_commit_seq IS NULL
                     FROM evidence_meta WHERE object_id=?1",
                    [object_id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .optional()
                .map_err(map_sqlite)?
                .ok_or(KernelError::NotFound)?;
            if live {
                return Err(KernelError::Conflict);
            }
            if is_forgotten_address(&digest) {
                return Ok(false);
            }
            if !is_artifact_digest(&digest) || reference != artifact_reference(&digest) {
                return Err(KernelError::CorruptCanonicalRow);
            }
            if is_pinned(tx, "e.evidence_id", &evidence_id)? {
                return Err(KernelError::Conflict);
            }
            if self.artifact_object_presence(&digest) != ObjectPresence::Absent {
                let named = envelope.live_evidence_of(&digest)?;
                if named.is_empty() || has_unacknowledged_replay(tx, "e.evidence_id", &evidence_id)? {
                    return Err(KernelError::Conflict);
                }
            }
            let address = forgotten_address(object_id);
            let cited: Vec<(String, Vec<u8>)> = tx
                .prepare_cached(
                    "SELECT object_id,observation_payload FROM observations
                     WHERE evidence_id=?1 AND observation_kind=?2",
                )
                .and_then(|mut statement| {
                    let cited = params![evidence_id, SOURCE_DESCRIPTOR_KIND];
                    let rows = statement.query_map(cited, |row| Ok((row.get(0)?, row.get(1)?)))?;
                    rows.collect()
                })
                .map_err(map_sqlite)?;
            for (descriptor, payload) in cited {
                let payload = readdressed(&payload, &digest, &address)?;
                tx.execute_cached(
                    "UPDATE observations SET observation_payload=?1 WHERE object_id=?2",
                    params![payload, descriptor],
                )
                .map_err(map_sqlite)?;
            }
            tx.execute_cached(
                "UPDATE evidence_meta SET artifact_digest=?1,artifact_reference=?2,byte_length=0
                 WHERE object_id=?3",
                params![address, artifact_reference(&address), object_id],
            )
            .map_err(map_sqlite)?;
            envelope.forgot_address = true;
            Ok(true)
        })
    }
}
