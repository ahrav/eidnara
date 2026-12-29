//! Outside seat h273, a prototype and no change of a ticket: evidence is released at its last reason.
//!
//! An evidence row is owned by its source descriptors and held by the rows that cite it and by pins. The ends of the
//! product each release what is their own: a session's delete its uncited captures, an erase the record's own claims,
//! the expiry sweeps what has a deadline. Evidence whose every descriptor is retired, that no live row cites and no
//! pin holds, is looked at by none of them again where it has no deadline, and only at its deadline where it has
//! one. [`KernelStore::release_unowned_evidence`] retires such evidence once every registered consumer of the commit
//! log has passed the retirement of its descriptors, the horizon that the collector keeps for an artifact
//! (`has_unacknowledged_replay` of `cas/gc.rs`), and answers the artifacts for the collector.
//!
//! The release runs only where the process was started with `EIDNARA_H273_RELEASE` set, so that one build shows the
//! default branch's behavior and the prototype's.

use std::sync::OnceLock;

use sha2::Digest as _;

use crate::source_descriptor::SOURCE_DESCRIPTOR_KIND;
use crate::{CommitIntent, KernelError, KernelStore, map_sqlite};

/// The most evidence rows one [`KernelStore::release_unowned_evidence`] call retires.
pub const MAX_RELEASED_EVIDENCE_PER_CALL: usize = 256;

// Outside the Kernel's reserved producers, which only its own sweeps may commit under: a prototype is none.
const PRODUCER: &str = "h273-prototype/unowned-evidence";

/// Whether the prototype is on for this process.
pub fn release_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("EIDNARA_H273_RELEASE").is_some())
}

/// The rule over an `evidence_meta` row aliased `e`: live, every source descriptor of it retired at or behind the
/// least consumer checkpoint, no live row that cites it, no active pin. With no consumer registered no row passes.
fn unowned_sql() -> String {
    format!(
        "e.invalidated_commit_seq IS NULL
         AND EXISTS(SELECT 1 FROM observations o WHERE o.evidence_id=e.evidence_id
                    AND o.observation_kind='{SOURCE_DESCRIPTOR_KIND}')
         AND NOT EXISTS(SELECT 1 FROM observations o WHERE o.evidence_id=e.evidence_id
                        AND (o.invalidated_commit_seq IS NULL
                             OR o.invalidated_commit_seq>COALESCE(
                                 (SELECT MIN(checkpoint_commit_seq) FROM outbox_consumers),-1)))
         AND NOT EXISTS(SELECT 1 FROM decisions d WHERE d.evidence_id=e.evidence_id
                        AND d.invalidated_commit_seq IS NULL)
         AND NOT EXISTS(SELECT 1 FROM decision_events v JOIN decisions d ON d.decision_id=v.decision_id
                        WHERE v.evidence_id=e.evidence_id AND d.invalidated_commit_seq IS NULL)
         AND NOT EXISTS(SELECT 1 FROM asserted_edges a WHERE a.evidence_id=e.evidence_id
                        AND a.invalidated_commit_seq IS NULL)
         AND NOT EXISTS(SELECT 1 FROM capture_pin_refs r JOIN capture_pins p USING(capture_pin_id)
                        WHERE r.evidence_id=e.evidence_id
                          AND COALESCE(r.released_at,p.released_at) IS NULL)"
    )
}

impl KernelStore {
    /// Retires, in one commit, at most [`MAX_RELEASED_EVIDENCE_PER_CALL`] evidence rows that have lost their last
    /// reason (the module's header gives the rule), and returns the digests of their artifacts, each once. The rule
    /// is read again inside the commit, so a citation or a pin that came since the selection keeps its row. An empty
    /// answer commits nothing. The artifacts stand until the collector takes them by its own rules.
    ///
    /// # Errors
    ///
    /// The store's read and commit errors; rows retired by an earlier call stay retired.
    pub fn release_unowned_evidence(&self) -> Result<Vec<String>, KernelError> {
        let rule = unowned_sql();
        let pending: Vec<(String, String)> = {
            let reader = self.lock_reader()?;
            let sql = format!(
                "SELECT e.object_id,e.artifact_digest FROM evidence_meta e WHERE {rule}
                 ORDER BY e.object_id LIMIT {MAX_RELEASED_EVIDENCE_PER_CALL}"
            );
            let mut statement = reader.prepare(&sql).map_err(map_sqlite)?;
            let rows = statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .map_err(map_sqlite)?;
            rows.collect::<rusqlite::Result<_>>().map_err(map_sqlite)?
        };
        let Some((first, _)) = pending.first() else {
            return Ok(Vec::new());
        };
        // A row is released once, so the first row's id with the tip names the commit.
        let key = format!("{}:{first}", self.tip()?);
        let intent = CommitIntent {
            producer: PRODUCER.to_string(),
            request_digest: format!("{:x}", sha2::Sha256::digest(key.as_bytes())),
            operation_key: key,
            actor: PRODUCER.to_string(),
            cause: "evidence lost its last reason".to_string(),
        };
        let still =
            format!("SELECT EXISTS(SELECT 1 FROM evidence_meta e WHERE e.object_id=?1 AND {rule})");
        let mut released = Vec::new();
        self.commit(intent, |envelope| {
            for (object_id, digest) in &pending {
                let unowned: bool = envelope
                    .tx
                    .query_row(&still, [object_id], |row| row.get(0))
                    .map_err(map_sqlite)?;
                if unowned {
                    envelope.retire_evidence(object_id)?;
                    released.push(digest.clone());
                }
            }
            Ok(String::new())
        })?;
        released.sort_unstable();
        released.dedup();
        Ok(released)
    }
}

impl KernelStore {
    /// The digests of at most [`MAX_RELEASED_EVIDENCE_PER_CALL`] artifacts that an end could not take because a hold
    /// pinned them: every evidence row of the digest is retired, none is pinned now, and a pin over one of them was
    /// released at or behind that row's retirement. A session's delete asks the collector for its artifacts and is
    /// refused under such a pin (a search family's source hold), and the rebuild that lets go of the hold asks for
    /// none; the collector then keeps the artifact to the ended row's deadline. The caller asks again by
    /// [`Self::reclaim_artifact`], whose success deletes the released pin references, so that a digest is answered
    /// until it is gone and no longer.
    ///
    /// # Errors
    ///
    /// The store's read errors.
    pub fn artifacts_ended_under_a_released_pin(&self) -> Result<Vec<String>, KernelError> {
        let reader = self.lock_reader()?;
        let sql = format!(
            "SELECT DISTINCT e.artifact_digest FROM evidence_meta e
             JOIN commit_log c ON c.commit_seq=e.invalidated_commit_seq
             JOIN capture_pin_refs r ON r.evidence_id=e.evidence_id
             JOIN capture_pins p ON p.capture_pin_id=r.capture_pin_id
             WHERE COALESCE(r.released_at,p.released_at)>=c.recorded_at
               AND NOT EXISTS(SELECT 1 FROM evidence_meta live
                              WHERE live.artifact_digest=e.artifact_digest
                                AND live.invalidated_commit_seq IS NULL)
               AND NOT EXISTS(SELECT 1 FROM evidence_meta held
                              JOIN capture_pin_refs hr ON hr.evidence_id=held.evidence_id
                              JOIN capture_pins hp ON hp.capture_pin_id=hr.capture_pin_id
                              WHERE held.artifact_digest=e.artifact_digest
                                AND COALESCE(hr.released_at,hp.released_at) IS NULL)
             ORDER BY e.artifact_digest LIMIT {MAX_RELEASED_EVIDENCE_PER_CALL}"
        );
        let mut statement = reader.prepare(&sql).map_err(map_sqlite)?;
        let rows = statement
            .query_map([], |row| row.get(0))
            .map_err(map_sqlite)?;
        rows.collect::<rusqlite::Result<_>>().map_err(map_sqlite)
    }
}
