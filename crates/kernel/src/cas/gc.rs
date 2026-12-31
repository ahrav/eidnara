//! Crash-resumable garbage collection for content-addressed artifact objects.
//!
//! Reclamation first records durable `Reclaiming` state under the writer lock,
//! unlinks the object while retaining that lock, then removes reclaim metadata.
//! [`KernelStore::reclaim_ended`] asks again, from a place in the commit log that it keeps in memory, for what named
//! kinds of commit ended. Times passed to this module are Unix epoch milliseconds. Referenced artifacts
//! receive a 14-day grace period; unreferenced filesystem orphans receive one hour.

use std::collections::{BTreeMap, VecDeque};
use std::fs::File;
use std::sync::{PoisonError, atomic::Ordering};
use std::time::{Duration, Instant};

use rusqlite::{Connection, TransactionBehavior, params};
use rustix::fs::{self as rfs, AtFlags};

use super::ingest::{artifact_is_reclaiming, is_dot_entry};
use super::is_artifact_digest;
use crate::durable_fs::{StorageError, sync_directory};
use crate::envelope::check_fence;
use crate::open::AcquireLimit;
use crate::{KernelError, KernelStore, map_sqlite};

const HOUR_MS: i64 = 60 * 60 * 1_000;
/// The result of probing one object file on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ObjectPresence {
    Present,
    /// The shard or the file does not exist.
    Absent,
    /// An entry stands at the path and is no regular file, so no object is read there.
    Irregular,
    /// The probe failed for a reason other than absence.
    Unreadable,
}

pub(crate) const REFERENCED_GRACE_MS: i64 = 14 * 24 * HOUR_MS;
const ORPHAN_GRACE_MS: i64 = HOUR_MS;
/// The least time that the look of a named reclaim waits for a reader: a passed deadline hides no absence.
const LOOK_WAIT: Duration = Duration::from_secs(1);
/// The rows of the commit log, and the files that its commits ended, that one call's walk reads and looks up, a working
/// value. A commit is read whole.
const ROWS_PER_CALL: usize = 4_096;
/// The artifacts that one call takes from its list to ask for, a working value.
const ENDED_ARTIFACTS_PER_CALL: usize = 128;
/// The artifacts that the store remembers between calls. Where one more is left, the walk starts anew behind its end.
const KEPT_ARTIFACTS: usize = 8 * ENDED_ARTIFACTS_PER_CALL;
/// The bytes that the remembered artifacts take between calls at most, unless a page found more than these and no call
/// has looked at them yet.
pub const ENDED_ARTIFACTS_BYTES_BOUND: usize = KEPT_ARTIFACTS * (64 + size_of::<String>());
/// How long one artifact's look waits for a reader, and its reclaim for the store's own writer. A call ends behind an
/// artifact that took this long.
const ASK_WAIT: Duration = Duration::from_secs(2);

/// Where [`KernelStore::reclaim_ended`] stands. It lives as long as the open store.
#[derive(Debug, Default)]
pub(crate) struct EndedArtifacts {
    /// The restore that the rest belongs to: another database has other commits under the same numbers.
    restore_generation: u64,
    /// The commits yet to be read: those above the first number, and those up to the second, which is 0 behind the
    /// walk's end. `None` ahead of the walk.
    unread: Option<(i64, i64)>,
    /// The artifacts to ask for. A call takes them from the front and puts what is left at the back.
    owed: VecDeque<String>,
    /// How many in front of `owed` no call has looked at. No page is read and no walk starts anew
    /// ahead of them, and none of them is dropped.
    unseen: usize,
    /// Whether an artifact found no room in `owed`.
    forgot: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArtifactGcResult {
    pub reclaimed_objects: usize,
    pub reclaimed_bytes: u64,
    pub failed_candidates: usize,
    /// Candidates kept only by the consumer horizon. Retention ends when every
    /// consumer checkpoint passes the citing descriptor.
    pub withheld_for_replay: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Withheld {
    /// A live reference, active pin, live reservation, or unexpired grace.
    Retained,
    /// A citing source descriptor is newer than the least advanced consumer checkpoint.
    UnacknowledgedReplay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reclaim {
    Removed(u64),
    Withheld(Withheld),
    /// Eligible, but the object file was already unlinked by another pass.
    AlreadyGone,
}

#[cfg(feature = "test-support")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactGcFault {
    AfterReclaiming,
    /// Another opener raises the durable fence between the eligibility
    /// decision and the unlink.
    FenceRaisedBeforeUnlink,
    Unlink,
    AfterUnlink,
}

/// Injection flags carried through a reclaim pass so the private path keeps one
/// signature in every feature configuration.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct GcFaults {
    pub after_reclaiming: bool,
    pub fence_raised_before_unlink: bool,
    pub unlink: bool,
    pub after_unlink: bool,
}

#[cfg(feature = "test-support")]
impl From<ArtifactGcFault> for GcFaults {
    fn from(fault: ArtifactGcFault) -> Self {
        Self {
            after_reclaiming: fault == ArtifactGcFault::AfterReclaiming,
            fence_raised_before_unlink: fault == ArtifactGcFault::FenceRaisedBeforeUnlink,
            unlink: fault == ArtifactGcFault::Unlink,
            after_unlink: fault == ArtifactGcFault::AfterUnlink,
        }
    }
}

#[derive(Clone)]
struct Candidate {
    digest: String,
    modified_at: Option<i64>,
    /// Set where [`KernelStore::reclaim_artifact`] asked for this one digest: the two grace clocks and the retention
    /// deadlines of ended rows are waived, and the wait for the writer ends at this instant.
    asked_until: Option<Instant>,
}

impl KernelStore {
    /// Normalizes reservations left behind by a writer that died mid-ingest, and
    /// re-arms the unlink of any purged digest whose bytes are still present.
    pub(crate) fn prepare_startup_cas_recovery(&self, now: i64) -> Result<(), KernelError> {
        let mut writer = self.lock_writer()?;
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| KernelError::Io)?;
        check_fence(&tx, self.lease_epoch())?;
        tx.execute(
            "DELETE FROM artifact_ingestion_reservations
             WHERE state='Live' AND EXISTS(
                 SELECT 1 FROM evidence_meta e
                 WHERE e.artifact_digest=artifact_ingestion_reservations.artifact_digest
                   AND e.invalidated_commit_seq IS NULL
             )",
            [],
        )
        .map_err(|_| KernelError::Io)?;
        tx.execute(
            "UPDATE artifact_ingestion_reservations
             SET state='Reclaiming',reclaim_started_at=heartbeat_at
             WHERE state='Live'
               AND NOT EXISTS(
                   SELECT 1 FROM evidence_meta e
                   WHERE e.artifact_digest=artifact_ingestion_reservations.artifact_digest
               )",
            [],
        )
        .map_err(|_| KernelError::Io)?;
        // Anything still live here has invalidated references only. The candidate
        // snapshot selects reclaim state or bytes on disk, so a reservation with
        // neither is unreachable; retiring it protects no fewer bytes because it
        // has none, and leaves reference history for `prepare_reclaim` to weigh.
        let unreachable = {
            let mut statement = tx
                .prepare(
                    "SELECT reservation_id,artifact_digest FROM artifact_ingestion_reservations
                     WHERE state='Live'",
                )
                .map_err(|_| KernelError::Io)?;
            let rows = statement
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .map_err(|_| KernelError::Io)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(|_| KernelError::Io)?;
            rows.into_iter()
                .filter(|(_, digest)| {
                    is_artifact_digest(digest) && !self.artifact_object_is_present(digest)
                })
                .map(|(reservation_id, _)| reservation_id)
                .collect::<Vec<_>>()
        };
        for reservation_id in unreachable {
            tx.execute(
                "DELETE FROM artifact_ingestion_reservations WHERE reservation_id=?1",
                [&reservation_id],
            )
            .map_err(|_| KernelError::Io)?;
        }
        // A tombstone records a purge whose bytes must be gone, yet the tree this
        // process serves can still hold them: a restored database carries the purge
        // history of another store, and a failed ingest leaves its staging temp
        // behind. A digest with bytes in either place is re-armed as a pending
        // unlink so the purge-completion path removes the object and sweeps its
        // temps.
        let staged_digests = self
            .digests_with_staging_temps()
            .map_err(|_| KernelError::Io)?;
        let orphaned_tombstones = {
            let mut statement = tx
                .prepare(
                    "SELECT t.artifact_digest,t.artifact_reference FROM artifact_purge_tombstones t
                     WHERE NOT EXISTS(
                         SELECT 1 FROM artifact_pending_unlinks p
                         WHERE p.artifact_digest=t.artifact_digest
                     )",
                )
                .map_err(|_| KernelError::Io)?;
            let rows = statement
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .map_err(|_| KernelError::Io)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(|_| KernelError::Io)?;
            rows.into_iter()
                .filter(|(digest, _)| {
                    is_artifact_digest(digest)
                        && (staged_digests.contains(digest)
                            || self.artifact_object_is_present(digest))
                })
                .collect::<Vec<_>>()
        };
        for (digest, reference) in orphaned_tombstones {
            tx.execute(
                "INSERT INTO artifact_pending_unlinks(artifact_digest,artifact_reference,created_at)
                 VALUES (?1,?2,?3)",
                params![digest, reference, now],
            )
            .map_err(|_| KernelError::Io)?;
        }
        tx.commit().map_err(|_| KernelError::Io)
    }

    /// Scans artifact objects and attempts every candidate eligible at `now`.
    ///
    /// `now` is Unix epoch milliseconds. Fence loss and injected faults stop the
    /// pass. Other candidate failures increment `failed_candidates` and collection
    /// continues; the refused removal of a reservation that an earlier ingest left is one.
    /// `reclaimed_bytes` saturates at [`u64::MAX`].
    pub(crate) fn run_artifact_gc(
        &self,
        now: i64,
        hook: Option<&mut dyn FnMut()>,
        faults: GcFaults,
    ) -> Result<ArtifactGcResult, KernelError> {
        // For a pass that finds no candidate. Each candidate asks again, and a refusal counts there.
        let _ = self.remove_owed_reservations(&mut *self.lock_writer()?);
        let candidates = self.snapshot_gc_candidates()?;
        if let Some(hook) = hook {
            hook();
        }
        let mut result = ArtifactGcResult::default();
        for candidate in candidates {
            match self.reclaim_candidate(&candidate, now, faults) {
                Ok(Reclaim::Removed(bytes)) => {
                    result.reclaimed_objects += 1;
                    result.reclaimed_bytes = result.reclaimed_bytes.saturating_add(bytes);
                }
                Ok(Reclaim::Withheld(Withheld::UnacknowledgedReplay)) => {
                    result.withheld_for_replay += 1;
                }
                Ok(Reclaim::Withheld(Withheld::Retained) | Reclaim::AlreadyGone) => {}
                Err(error @ (KernelError::FenceLost | KernelError::Fault)) => return Err(error),
                Err(_) => result.failed_candidates += 1,
            }
        }
        Ok(result)
    }

    /// Reclaims the artifact `digest` by the collector's own step and returns whether the store holds neither an entry at
    /// the object's path nor a temporary entry of it. It writes no tombstone, so the same bytes can be published again. Of what the
    /// collector asks it waives the clocks alone: the graces behind the last reference, behind the end of a pin and of an
    /// orphan, and the `retain_until` of a reference that has ended. The artifact stays, as in a collection, under a live
    /// reference, an active pin, a live reservation, a citing source descriptor that a registered consumer has yet to
    /// pass or that no consumer is registered to pass, and a lost fence, which answers [`KernelError::FenceLost`]. It
    /// stays too where the writer was not free by `deadline`, or no reader by then or within a second of the call. A
    /// temporary entry ends with its ingest or with the next open of the store.
    ///
    /// `now` is Unix epoch milliseconds.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::InvalidInput`] for a malformed digest and [`KernelError::Io`] when the store or a
    /// directory cannot be read or the removal failed; a removal that failed for another reason than the disk's space
    /// refuses every later ingest until the store is opened again, as in a collection.
    pub fn reclaim_artifact(
        &self,
        digest: &str,
        now: i64,
        deadline: Instant,
    ) -> Result<bool, KernelError> {
        if !is_artifact_digest(digest) {
            return Err(KernelError::InvalidInput);
        }
        // A call that failed behind its unlink left the digest `Reclaiming`: the bytes are refused until that ends.
        // Over the whole pool, so that one long read decides nothing.
        let look = AcquireLimit::until(deadline.max(Instant::now() + LOOK_WAIT));
        let owed = match self.lock_reader_within(&look) {
            Ok(reader) => artifact_is_reclaiming(&reader, digest)?,
            Err(KernelError::Deadline) => return Ok(false),
            Err(error) => return Err(error),
        };
        if owed || self.artifact_object_is_present(digest) {
            let candidate = Candidate {
                digest: digest.to_owned(),
                modified_at: None,
                asked_until: Some(deadline),
            };
            match self.reclaim_candidate(&candidate, now, GcFaults::default()) {
                Err(KernelError::Deadline) if owed => return Ok(false),
                Ok(_) | Err(KernelError::Deadline) => {}
                Err(error) => return Err(error),
            }
        }
        let staged = self
            .digests_with_staging_temps()
            .map_err(|_| KernelError::Io)?;
        Ok(!staged.contains(digest)
            && self.artifact_object_presence(digest) == ObjectPresence::Absent)
    }

    /// Reclaims each of `digests` as [`Self::reclaim_artifact`] does one, and answers for each in their order. All of
    /// them go under one hold of the writer and two commits: the first marks each one that nothing holds as reclaiming,
    /// the second removes those files and their rows. Where `stopped` says so, no further file is removed: the digests
    /// that are left lose their mark again, as a held one does, and answer `false`. A prototype of an outside seat
    /// (h420): the call for one digest syncs the store's log twice for each artifact, and a project's delete asks for
    /// two artifacts a memory.
    ///
    /// # Errors
    ///
    /// As [`Self::reclaim_artifact`]; an error leaves every digest of the call to a later one.
    pub fn reclaim_artifacts(
        &self,
        digests: &[String],
        now: i64,
        deadline: Instant,
        stopped: &dyn Fn() -> bool,
    ) -> Result<Vec<bool>, KernelError> {
        if digests.iter().any(|digest| !is_artifact_digest(digest)) {
            return Err(KernelError::InvalidInput);
        }
        let look = AcquireLimit::until(deadline.max(Instant::now() + LOOK_WAIT));
        let owed: Vec<bool> = match self.lock_reader_within(&look) {
            Ok(reader) => (digests.iter())
                .map(|digest| artifact_is_reclaiming(&reader, digest))
                .collect::<Result<_, _>>()?,
            Err(KernelError::Deadline) => return Ok(vec![false; digests.len()]),
            Err(error) => return Err(error),
        };
        let asked: Vec<Candidate> = (digests.iter().zip(&owed))
            .filter(|(digest, owed)| **owed || self.artifact_object_is_present(digest))
            .map(|(digest, _)| Candidate {
                digest: digest.clone(),
                modified_at: None,
                asked_until: Some(deadline),
            })
            .collect();
        let late = match self.reclaim_candidates(&asked, now, deadline, stopped) {
            Ok(()) => false,
            Err(KernelError::Deadline) => true,
            Err(error) => return Err(error),
        };
        let staged = self
            .digests_with_staging_temps()
            .map_err(|_| KernelError::Io)?;
        let gone = digests.iter().zip(owed).map(|(digest, owed)| {
            !(late && owed)
                && !staged.contains(digest)
                && self.artifact_object_presence(digest) == ObjectPresence::Absent
        });
        Ok(gone.collect())
    }

    /// The two commits of [`Self::reclaim_artifacts`], as [`Self::reclaim_candidate`] makes them for one candidate.
    fn reclaim_candidates(
        &self,
        candidates: &[Candidate],
        now: i64,
        deadline: Instant,
        stopped: &dyn Fn() -> bool,
    ) -> Result<(), KernelError> {
        if candidates.is_empty() {
            return Ok(());
        }
        let mut writer = self.lock_writer_within(&AcquireLimit::until(deadline))?;
        let mut unremoved =
            (self.remove_owed_reservations(&mut writer).err()).map(|(error, _)| error);
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| KernelError::Io)?;
        check_fence(&tx, self.lease_epoch())?;
        let mut going = Vec::with_capacity(candidates.len());
        for candidate in candidates {
            let resuming_purge: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM artifact_pending_unlinks WHERE artifact_digest=?1)",
                    [&candidate.digest],
                    |row| row.get(0),
                )
                .map_err(|_| KernelError::Io)?;
            if !resuming_purge && let Some(error) = unremoved.take() {
                return Err(error);
            }
            if prepare_reclaim(&tx, candidate, now, self.lease_epoch())?.is_some()
                && self.artifact_object_is_present(&candidate.digest)
            {
                delete_reclaiming_reservations(&tx, &candidate.digest)?;
            } else {
                going.push((candidate, resuming_purge));
            }
        }
        tx.commit().map_err(|_| KernelError::Io)?;
        if going.is_empty() {
            return Ok(());
        }
        // As for one candidate: the unlinks run inside a fenced write transaction, behind the record of the tip.
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| KernelError::Io)?;
        check_fence(&tx, self.lease_epoch())?;
        self.record_acknowledged_tip(&tx)?;
        let mut ended = false;
        let mut shards: Vec<std::sync::Arc<File>> = Vec::new();
        let (mut removed, mut left) = (Vec::new(), Vec::new());
        for (candidate, resuming_purge) in going {
            // A stop ends the removals between two files. What is left is no longer marked, as a held digest is not.
            ended = ended || stopped();
            if ended {
                left.push(candidate);
                continue;
            }
            if let Some(shard) = self.unlink_artifact_unsynced(&candidate.digest)?
                && !shards
                    .iter()
                    .any(|held| std::sync::Arc::ptr_eq(held, &shard))
            {
                shards.push(shard);
            }
            removed.push((candidate, resuming_purge));
        }
        // Each shard is synced once, behind the group's removals and ahead of the rows that say the files are gone.
        for shard in &shards {
            sync_directory(shard).map_err(|error| self.map_gc_storage_error(error))?;
        }
        for candidate in left {
            delete_reclaiming_reservations(&tx, &candidate.digest)?;
        }
        for (candidate, resuming_purge) in removed {
            if resuming_purge {
                self.sweep_digest_temps(&candidate.digest)
                    .map_err(|error| self.map_gc_storage_error(error))?;
            }
            delete_reclaiming_reservations(&tx, &candidate.digest)?;
            tx.execute(
                "DELETE FROM artifact_pending_unlinks WHERE artifact_digest=?1",
                [&candidate.digest],
            )
            .map_err(|_| KernelError::Io)?;
            tx.execute(
                "DELETE FROM capture_pin_refs
                 WHERE released_at IS NOT NULL AND evidence_id IN (
                     SELECT evidence_id FROM evidence_meta WHERE artifact_digest=?1
                 )",
                [&candidate.digest],
            )
            .map_err(|_| KernelError::Io)?;
        }
        tx.commit().map_err(|_| KernelError::Io)
    }

    fn reclaim_candidate(
        &self,
        candidate: &Candidate,
        now: i64,
        faults: GcFaults,
    ) -> Result<Reclaim, KernelError> {
        let mut writer = match candidate.asked_until {
            Some(deadline) => self.lock_writer_within(&AcquireLimit::until(deadline))?,
            None => self.lock_writer()?,
        };
        let removed = self.remove_owed_reservations(&mut writer);
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| KernelError::Io)?;
        check_fence(&tx, self.lease_epoch())?;
        let resuming_purge: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM artifact_pending_unlinks WHERE artifact_digest=?1)",
                [&candidate.digest],
                |row| row.get(0),
            )
            .map_err(|_| KernelError::Io)?;
        // The bytes of a committed purge wait for no other artifact's reservation.
        if !resuming_purge {
            removed.map_err(|(error, _)| error)?;
        }
        // Retained bytes cancel reclamation; absent bytes still require metadata cleanup.
        if let Some(withheld) = prepare_reclaim(&tx, candidate, now, self.lease_epoch())?
            && self.artifact_object_is_present(&candidate.digest)
        {
            delete_reclaiming_reservations(&tx, &candidate.digest)?;
            tx.commit().map_err(|_| KernelError::Io)?;
            return Ok(Reclaim::Withheld(withheld));
        }
        tx.commit().map_err(|_| KernelError::Io)?;

        if faults.after_reclaiming {
            return Err(KernelError::Fault);
        }
        if faults.fence_raised_before_unlink {
            writer
                .execute(
                    "UPDATE writer_fence SET writer_epoch=writer_epoch+1 WHERE id=0",
                    [],
                )
                .map_err(|_| KernelError::Io)?;
        }
        if faults.unlink {
            return Err(self.latch_gc_failure());
        }
        // The unlink runs inside a fenced write transaction. The writer guard alone
        // is process-local: another opener whose lease has raised the durable fence
        // could restore a backup with a live reference for this digest between the
        // eligibility decision and the unlink. Holding the database write lock
        // from a fence check that passed until the reclaim rows are removed leaves
        // no such window, and a fence raised since is seen before the bytes go.
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| KernelError::Io)?;
        check_fence(&tx, self.lease_epoch())?;
        // The commit that let these bytes go is recorded ahead of the unlink: a store that lost it with its log would
        // hold a live reference to bytes that are gone.
        self.record_acknowledged_tip(&tx)?;
        let (removed, bytes) = self.unlink_artifact(&candidate.digest)?;
        if faults.after_unlink {
            return Err(KernelError::Fault);
        }
        if resuming_purge {
            self.sweep_digest_temps(&candidate.digest)
                .map_err(|error| self.map_gc_storage_error(error))?;
        }
        delete_reclaiming_reservations(&tx, &candidate.digest)?;
        tx.execute(
            "DELETE FROM artifact_pending_unlinks WHERE artifact_digest=?1",
            [&candidate.digest],
        )
        .map_err(|_| KernelError::Io)?;
        tx.execute(
            "DELETE FROM capture_pin_refs
             WHERE released_at IS NOT NULL AND evidence_id IN (
                 SELECT evidence_id FROM evidence_meta WHERE artifact_digest=?1
             )",
            [&candidate.digest],
        )
        .map_err(|_| KernelError::Io)?;
        tx.commit().map_err(|_| KernelError::Io)?;
        Ok(if removed {
            Reclaim::Removed(bytes)
        } else {
            Reclaim::AlreadyGone
        })
    }

    /// Resumes durable reclaim rows without scanning the object tree and returns
    /// how many pending purge unlinks it could not complete.
    ///
    /// `now` is Unix epoch milliseconds. The writer connection avoids taking a
    /// read-pool snapshot while opening a store. Invalid digests and ordinary
    /// failures on abandoned reservations are skipped: those bytes are garbage
    /// the next GC pass collects. A pending purge whose unlink fails keeps its
    /// row for the next attempt and is counted, so the caller can decide whether
    /// still-readable purged content is a failure. Fence loss stops recovery.
    pub(crate) fn run_artifact_recovery(&self, now: i64) -> Result<usize, KernelError> {
        // Promotion runs first: it moves reservations abandoned by a dead writer
        // into `Reclaiming`, which is the state the snapshot below collects.
        self.prepare_startup_cas_recovery(now)?;
        let candidates = {
            let writer = self.lock_writer()?;
            let mut statement = writer
                .prepare(
                    "SELECT artifact_digest,0 FROM artifact_ingestion_reservations
                       WHERE state='Reclaiming'
                       AND artifact_digest NOT IN (SELECT artifact_digest FROM artifact_pending_unlinks)
                     UNION SELECT artifact_digest,1 FROM artifact_pending_unlinks",
                )
                .map_err(|_| KernelError::Io)?;
            let candidates = statement
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
                })
                .map_err(|_| KernelError::Io)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(|_| KernelError::Io)?;
            drop(statement);
            candidates
        };
        let mut unfinished_purges = 0usize;
        for (digest, pending_purge) in candidates {
            if !is_artifact_digest(&digest) {
                continue;
            }
            let candidate = Candidate {
                digest,
                modified_at: None,
                asked_until: None,
            };
            match self.reclaim_candidate(&candidate, now, GcFaults::default()) {
                Ok(_) => {}
                Err(error @ (KernelError::FenceLost | KernelError::Fault)) => return Err(error),
                Err(_) if pending_purge => unfinished_purges += 1,
                Err(_) => {}
            }
        }
        Ok(unfinished_purges)
    }

    fn snapshot_reclaim_state(&self) -> Result<Vec<Candidate>, KernelError> {
        let reader = self.lock_reader()?;
        let mut statement = reader
            .prepare(
                "SELECT artifact_digest FROM artifact_ingestion_reservations
                   WHERE state='Reclaiming'
                 UNION SELECT artifact_digest FROM artifact_pending_unlinks",
            )
            .map_err(crate::map_sqlite_to_io)?;
        let digests = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(crate::map_sqlite_to_io)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(crate::map_sqlite_to_io)?;
        Ok(digests
            .into_iter()
            .filter(|digest| is_artifact_digest(digest))
            .map(|digest| Candidate {
                digest,
                modified_at: None,
                asked_until: None,
            })
            .collect())
    }

    fn snapshot_gc_candidates(&self) -> Result<Vec<Candidate>, KernelError> {
        let reclaim_state = self.snapshot_reclaim_state()?;
        // Reclaiming needs bytes to unlink or durable reclaim state to retire.
        // `evidence_meta` outlives both, and `prepare_reclaim` rechecks liveness per
        // candidate, so a pass costs the object scan plus outstanding reclaim rows
        // rather than the whole reference history.
        let mut candidates: BTreeMap<String, Candidate> = BTreeMap::new();
        for candidate in reclaim_state {
            candidates.insert(candidate.digest.clone(), candidate);
        }
        for object in self.scan_objects()? {
            candidates
                .entry(object.digest.clone())
                .and_modify(|candidate| candidate.modified_at = object.modified_at)
                .or_insert(object);
        }
        Ok(candidates.into_values().collect())
    }

    /// Returns `false` only when no entry, or one that is no regular file, stands
    /// at the object's path. A read failure returns `true` so recovery does not delete a reservation whose shard is
    /// merely unreadable.
    fn artifact_object_is_present(&self, digest: &str) -> bool {
        matches!(
            self.artifact_object_presence(digest),
            ObjectPresence::Present | ObjectPresence::Unreadable
        )
    }

    /// Whether the object file for `digest` is on disk. `digest` must satisfy
    /// `is_artifact_digest`; callers that need "positively present" and
    /// callers that need "not positively absent" read different arms.
    pub(crate) fn artifact_object_presence(&self, digest: &str) -> ObjectPresence {
        match self.shard_directory(digest, false) {
            Ok(Some(shard)) => {
                match rfs::statat(&*shard, &digest[2..], AtFlags::SYMLINK_NOFOLLOW) {
                    Ok(stat) if rfs::FileType::from_raw_mode(stat.st_mode).is_file() => {
                        ObjectPresence::Present
                    }
                    Ok(_) => ObjectPresence::Irregular,
                    Err(rustix::io::Errno::NOENT) => ObjectPresence::Absent,
                    Err(_) => ObjectPresence::Unreadable,
                }
            }
            Ok(None) => ObjectPresence::Absent,
            Err(_) => ObjectPresence::Unreadable,
        }
    }

    /// As [`Self::unlink_artifact`] without the sync of the shard, which it returns where one stands: the caller syncs
    /// it before it relies on the removal. A file that is gone already owes that sync too, since an earlier call can
    /// have failed between the unlink and its sync.
    fn unlink_artifact_unsynced(
        &self,
        digest: &str,
    ) -> Result<Option<std::sync::Arc<File>>, KernelError> {
        let shard = match self.shard_directory(digest, false) {
            Ok(Some(shard)) => shard,
            Ok(None) => return Ok(None),
            Err(error) => return Err(self.map_gc_storage_error(error)),
        };
        match rfs::statat(&shard, &digest[2..], AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) if rfs::FileType::from_raw_mode(stat.st_mode).is_file() => {}
            Err(rustix::io::Errno::NOENT) => return Ok(Some(shard)),
            Ok(_) | Err(_) => return Err(self.latch_gc_failure()),
        }
        self.unlink_counted_object_unsynced(&shard, &digest[2..])
            .map_err(|error| self.map_gc_storage_error(error))?;
        Ok(Some(shard))
    }

    fn unlink_artifact(&self, digest: &str) -> Result<(bool, u64), KernelError> {
        let shard = match self.shard_directory(digest, false) {
            Ok(Some(shard)) => shard,
            Ok(None) => return Ok((false, 0)),
            Err(error) => return Err(self.map_gc_storage_error(error)),
        };
        let stat = match rfs::statat(&shard, &digest[2..], AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) => stat,
            Err(rustix::io::Errno::NOENT) => {
                // An earlier call can have failed between the unlink and its sync.
                sync_directory(&shard).map_err(|error| self.map_gc_storage_error(error))?;
                return Ok((false, 0));
            }
            Err(_) => return Err(self.latch_gc_failure()),
        };
        if !rfs::FileType::from_raw_mode(stat.st_mode).is_file() {
            return Err(self.latch_gc_failure());
        }
        let byte_length = self
            .unlink_counted_object(&shard, &digest[2..])
            .map_err(|error| self.map_gc_storage_error(error))?;
        Ok((true, byte_length))
    }

    fn map_gc_storage_error(&self, error: StorageError) -> KernelError {
        if matches!(error, StorageError::Other(_)) {
            self.latch_cas_failure();
        }
        KernelError::Io
    }

    fn latch_gc_failure(&self) -> KernelError {
        self.latch_cas_failure();
        KernelError::Io
    }

    /// Asks the collector ([`Self::reclaim_artifact`]) for artifacts of evidence that a commit of `ended_by` ended, each
    /// a producer and the kind of an operation key, where no live evidence names the artifact and its file stands. An
    /// operation key begins with its kind and a colon.
    ///
    /// A call reads one page of the commit log: the commits since the last call, then older ones down from the tip at the
    /// first call to the first commit. It looks at up to 128 artifacts, those of that page ahead of those that an earlier
    /// call left, and it reads no page while one that it found is yet to be looked at. What the collector or live evidence
    /// keeps is looked at again by a later call. With nothing to ask for, a call only reads. It ends early where
    /// `cancelled` answers `true` between two artifacts, or behind one that took two seconds or longer, as behind a busy
    /// writer. It returns how many artifacts it asked for, and how many of them went.
    ///
    /// `now` is Unix epoch milliseconds. Each call on one store names the same `ended_by`, since the walk is
    /// one for the store. `cancelled` runs under the walk's lock: it neither makes such a call nor waits for one.
    ///
    /// # Errors
    ///
    /// Returns the error of a failed read of the commit log or of what its commits ended. An artifact whose look or reclaim
    /// failed counts as kept.
    pub fn reclaim_ended(
        &self,
        ended_by: &[(&str, &str)],
        now: i64,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(usize, usize), KernelError> {
        let mut ended = (self.ended_artifacts.lock()).unwrap_or_else(PoisonError::into_inner);
        self.read_ended(&mut ended, ended_by)?;
        let (mut asked, mut reclaimed) = (0, 0);
        for _ in 0..ended.owed.len().min(ENDED_ARTIFACTS_PER_CALL) {
            let Some(digest) = (!cancelled()).then(|| ended.owed.pop_front()).flatten() else {
                break;
            };
            ended.unseen = ended.unseen.saturating_sub(1);
            let presence = self.artifact_object_presence(&digest);
            if presence == ObjectPresence::Absent {
                continue;
            }
            let start = Instant::now();
            let live = self.preview(start + ASK_WAIT, |store| store.live_evidence_of(&digest));
            // An unlink that cannot read its shard would refuse every later ingest.
            let free =
                presence == ObjectPresence::Present && live.is_ok_and(|(_, live)| live.is_empty());
            asked += usize::from(free);
            if free && self.reclaim_artifact(&digest, now, Instant::now() + ASK_WAIT) == Ok(true) {
                reclaimed += 1;
            } else {
                ended.owed.push_back(digest);
            }
            if start.elapsed() >= ASK_WAIT {
                break;
            }
        }
        let room = KEPT_ARTIFACTS.max(ended.unseen);
        ended.forgot |= ended.owed.len() > room;
        ended.owed.truncate(room);
        ended.owed.shrink_to(KEPT_ARTIFACTS);
        Ok((asked, reclaimed))
    }

    /// Moves `ended` over one page of the commit log and puts the standing artifacts it names in front.
    fn read_ended(
        &self,
        ended: &mut EndedArtifacts,
        ended_by: &[(&str, &str)],
    ) -> Result<(), KernelError> {
        let restore_generation = self.restore_generation.load(Ordering::SeqCst);
        let walked = ended.unseen == 0 && ended.unread.is_some_and(|(_, below)| below == 0);
        if ended.restore_generation != restore_generation || ended.forgot && walked {
            *ended = EndedArtifacts::default();
            ended.restore_generation = restore_generation;
        }
        let tip = self.tip()?;
        let (mut above, mut below) = ended.unread.unwrap_or((tip, tip));
        let reader = self.lock_reader()?;
        let mut left = if ended.unseen == 0 { ROWS_PER_CALL } else { 0 };
        let mut found = VecDeque::new();
        for (upward, from, range) in [
            (true, above, "commit_seq>?1 ORDER BY commit_seq"),
            (false, below, "commit_seq<=?1 ORDER BY commit_seq DESC"),
        ] {
            let sql =
                format!("SELECT commit_seq,producer,operation_key FROM commit_log WHERE {range}");
            let mut statement = reader.prepare_cached(&sql).map_err(map_sqlite)?;
            let mut commits = statement.query([from]).map_err(map_sqlite)?;
            while left > 0
                && found.len() < ENDED_ARTIFACTS_PER_CALL
                && let Some(commit) = commits.next().map_err(map_sqlite)?
            {
                let (commit_seq, producer, key): (i64, String, String) =
                    commit.try_into().map_err(map_sqlite)?;
                left -= 1;
                if ended_by.contains(&(&*producer, key.split(':').next().unwrap_or_default())) {
                    let mut digests = digests_ended_at(&reader, commit_seq).map_err(map_sqlite)?;
                    left = left.saturating_sub(digests.len());
                    digests.retain(|it| {
                        is_artifact_digest(it)
                            && self.artifact_object_presence(it) != ObjectPresence::Absent
                            && !found.contains(it)
                            && !ended.owed.contains(it)
                    });
                    found.extend(digests);
                }
                match upward {
                    true => above = commit_seq,
                    false => below = commit_seq - 1,
                }
            }
        }
        ended.unread = Some((above, below));
        ended.unseen += found.len();
        found.append(&mut ended.owed);
        ended.owed = found;
        Ok(())
    }
}

/// The digests of the evidence that the commit `commit_seq` ended. The commit's change events name it, since no index
/// of the evidence leads with the commit of its end.
fn digests_ended_at(reader: &Connection, commit_seq: i64) -> rusqlite::Result<Vec<String>> {
    reader
        .prepare_cached(
            "SELECT DISTINCT e.artifact_digest FROM change_event c
             JOIN evidence_meta e ON e.object_id=c.object_id
             WHERE c.commit_seq=?1 AND e.invalidated_commit_seq=?1",
        )?
        .query_map([commit_seq], |row| row.get(0))?
        .collect()
}

fn delete_reclaiming_reservations(
    tx: &rusqlite::Transaction<'_>,
    digest: &str,
) -> Result<(), KernelError> {
    tx.execute(
        "DELETE FROM artifact_ingestion_reservations
         WHERE artifact_digest=?1 AND state='Reclaiming'",
        [digest],
    )
    .map_err(|_| KernelError::Io)?;
    Ok(())
}

/// Only reservations from the current `lease_epoch` block reclamation; earlier
/// epochs do not extend the reference grace period.
fn prepare_reclaim(
    tx: &rusqlite::Transaction<'_>,
    candidate: &Candidate,
    now: i64,
    lease_epoch: u64,
) -> Result<Option<Withheld>, KernelError> {
    let pending_purge: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM artifact_pending_unlinks WHERE artifact_digest=?1)",
            [&candidate.digest],
            |row| row.get(0),
        )
        .map_err(|_| KernelError::Io)?;
    let reclaiming: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM artifact_ingestion_reservations
                           WHERE artifact_digest=?1 AND state='Reclaiming')",
            [&candidate.digest],
            |row| row.get(0),
        )
        .map_err(|_| KernelError::Io)?;
    if pending_purge {
        return Ok(None);
    }

    let live_reference: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM evidence_meta
                           WHERE artifact_digest=?1 AND invalidated_commit_seq IS NULL)",
            [&candidate.digest],
            |row| row.get(0),
        )
        .map_err(|_| KernelError::Io)?;
    if live_reference {
        return Ok(Some(Withheld::Retained));
    }
    if is_pinned(tx, "e.artifact_digest", &candidate.digest)? {
        return Ok(Some(Withheld::Retained));
    }
    // Reclaiming carries the grace decision across a crash; recovery has no mtime.
    if reclaiming {
        return Ok(
            has_unacknowledged_replay(tx, "e.artifact_digest", &candidate.digest)?
                .then_some(Withheld::UnacknowledgedReplay),
        );
    }

    let writer_epoch = i64::try_from(lease_epoch).map_err(|_| KernelError::InvalidInput)?;
    let live_reservation_expires_at: Option<i64> = tx
        .query_row(
            "SELECT MAX(lease_expires_at) FROM artifact_ingestion_reservations
             WHERE artifact_digest=?1 AND state='Live' AND writer_epoch=?2",
            params![candidate.digest, writer_epoch],
            |row| row.get(0),
        )
        .map_err(|_| KernelError::Io)?;
    if live_reservation_expires_at.is_some_and(|expires_at| now < expires_at) {
        return Ok(Some(Withheld::Retained));
    }

    let (invalidated_at, retain_until, pin_released_at): (Option<i64>, Option<i64>, Option<i64>) =
        tx.query_row(
            "SELECT MAX(c.recorded_at),MAX(e.retain_until),
                    MAX(COALESCE(r.released_at,p.released_at))
             FROM evidence_meta e
             LEFT JOIN commit_log c ON c.commit_seq=e.invalidated_commit_seq
             LEFT JOIN capture_pin_refs r ON r.evidence_id=e.evidence_id
             LEFT JOIN capture_pins p ON p.capture_pin_id=r.capture_pin_id
             WHERE e.artifact_digest=?1",
            [&candidate.digest],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(|_| KernelError::Io)?;
    if candidate.asked_until.is_some() {
        // No live row, pin or reservation names the digest here, and an artifact that is asked for waits for no clock.
    } else if invalidated_at.is_some() || pin_released_at.is_some() {
        let mut deadline = retain_until;
        for timestamp in [invalidated_at, pin_released_at].into_iter().flatten() {
            let Some(grace_deadline) = timestamp.checked_add(REFERENCED_GRACE_MS) else {
                return Ok(Some(Withheld::Retained));
            };
            deadline = Some(deadline.map_or(grace_deadline, |value| value.max(grace_deadline)));
        }
        if deadline.is_some_and(|deadline| now < deadline) {
            return Ok(Some(Withheld::Retained));
        }
    } else if live_reservation_expires_at.is_none() {
        let Some(modified_at) = candidate.modified_at else {
            return Ok(Some(Withheld::Retained));
        };
        if !elapsed(now, modified_at, ORPHAN_GRACE_MS) {
            return Ok(Some(Withheld::Retained));
        }
    }
    if has_unacknowledged_replay(tx, "e.artifact_digest", &candidate.digest)? {
        return Ok(Some(Withheld::UnacknowledgedReplay));
    }

    let changed = tx
        .execute(
            "UPDATE artifact_ingestion_reservations
             SET state='Reclaiming',reclaim_started_at=?1
             WHERE artifact_digest=?2 AND state='Live'",
            params![now, candidate.digest],
        )
        .map_err(|_| KernelError::Io)?;
    if changed == 0 {
        tx.execute(
            "INSERT INTO artifact_ingestion_reservations(
                 reservation_id,artifact_digest,artifact_reference,state,writer_epoch,
                 created_at,heartbeat_at,lease_expires_at,reclaim_started_at
             ) VALUES (?1,?2,?3,'Reclaiming',?4,?5,?5,?5,?5)",
            params![
                format!("gc-{}", candidate.digest),
                candidate.digest,
                format!(
                    "objects/{}/{}",
                    &candidate.digest[..2],
                    &candidate.digest[2..]
                ),
                i64::try_from(lease_epoch).map_err(|_| KernelError::InvalidInput)?,
                now,
            ],
        )
        .map_err(|_| KernelError::Io)?;
    }
    Ok(None)
}

/// Whether an active pin holds evidence whose `column` of `evidence_meta e` is `value`.
pub(super) fn is_pinned(
    tx: &rusqlite::Transaction<'_>,
    column: &str,
    value: &str,
) -> Result<bool, KernelError> {
    tx.query_row(
        &format!(
            "SELECT EXISTS(
                 SELECT 1 FROM capture_pin_refs r
                 JOIN capture_pins p USING(capture_pin_id)
                 JOIN evidence_meta e USING(evidence_id)
                 WHERE {column}=?1
                   AND COALESCE(r.released_at,p.released_at) IS NULL
             )"
        ),
        [value],
        |row| row.get(0),
    )
    .map_err(|_| KernelError::Io)
}

/// Whether a registered consumer has yet to pass a source descriptor that cites evidence whose `column` of
/// `evidence_meta e` is `value`.
pub(super) fn has_unacknowledged_replay(
    tx: &rusqlite::Transaction<'_>,
    column: &str,
    value: &str,
) -> Result<bool, KernelError> {
    // An absent consumer set gives no replay horizon, so descriptor evidence is kept. Neither does one with a checkpoint above
    // the committed tip, which only a damaged row holds.
    tx.query_row(
        &format!(
            "SELECT EXISTS(
                 SELECT 1 FROM evidence_meta e
                 JOIN observations b ON b.evidence_id=e.evidence_id
                 WHERE {column}=?1
                   AND b.observation_kind='{}'
                   AND b.created_commit_seq>COALESCE(
                       (SELECT MIN(checkpoint_commit_seq) FROM outbox_consumers
                        HAVING MAX(checkpoint_commit_seq)<=(SELECT MAX(commit_seq) FROM commit_log)),-1)
             )",
            crate::source_descriptor::SOURCE_DESCRIPTOR_KIND
        ),
        [value],
        |row| row.get(0),
    )
    .map_err(|_| KernelError::Io)
}

fn elapsed(now: i64, since: i64, duration: i64) -> bool {
    now.checked_sub(since).is_some_and(|age| age >= duration)
}

impl KernelStore {
    /// Enumerates stored objects through the `objects` descriptor and each
    /// shard's held descriptor, so a same-UID swap or rename of a path component
    /// cannot inject candidates: a shard the store already holds is scanned under
    /// the name it was created with, and a name that reaches a held shard's inode
    /// is skipped. Entries that vanish or fail to stat mid-scan are skipped:
    /// reclamation can unlink concurrently, and `prepare_reclaim` rechecks every
    /// candidate it acts on.
    fn scan_objects(&self) -> Result<Vec<Candidate>, KernelError> {
        let mut found = Vec::new();
        for shard in rfs::Dir::read_from(&self.objects_directory).map_err(|_| KernelError::Io)? {
            let Ok(shard) = shard else { continue };
            let shard_name = shard.file_name();
            if is_dot_entry(shard_name) {
                continue;
            }
            let Some(prefix) = shard_name.to_str().ok().map(str::to_owned) else {
                continue;
            };
            if prefix.len() != 2 || !prefix.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                continue;
            }
            let Ok(Some(shard)) = self.shard_directory(&prefix, false) else {
                continue;
            };
            scan_shard(&shard, &prefix, &mut found);
        }
        Ok(found)
    }
}

/// Appends every regular file below `shard` whose name completes a digest under `prefix`.
fn scan_shard(shard: &File, prefix: &str, found: &mut Vec<Candidate>) {
    let Ok(entries) = rfs::Dir::read_from(shard) else {
        return;
    };
    for entry in entries {
        let Ok(entry) = entry else { continue };
        let name = entry.file_name();
        if is_dot_entry(name) {
            continue;
        }
        let Ok(stat) = rfs::statat(shard, name, AtFlags::SYMLINK_NOFOLLOW) else {
            continue;
        };
        let Some(suffix) = name.to_str().ok() else {
            continue;
        };
        let digest = format!("{prefix}{suffix}");
        if rfs::FileType::from_raw_mode(stat.st_mode).is_file() && is_artifact_digest(&digest) {
            found.push(Candidate {
                digest,
                modified_at: stat_modified_ms(&stat),
                asked_until: None,
            });
        }
    }
}

/// Milliseconds since the Unix epoch of the file's last modification, or `None` when the timestamp does not fit.
fn stat_modified_ms(stat: &rfs::Stat) -> Option<i64> {
    // The field widths differ across Linux targets, so both widen into `i128`.
    let seconds = i128::from(stat.st_mtime);
    let nanos = i128::from(stat.st_mtime_nsec);
    i64::try_from(seconds * 1_000 + nanos / 1_000_000).ok()
}
