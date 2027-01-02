//! A search index, its record and its consumer that are of a time which the store does not know, since the store was put back
//! from an earlier copy. Nothing of them can be gone on with. So the index is built as in a new data home, and what stands is
//! thrown away ahead of that.

use super::*;
use crate::projection_lifecycle::{begins_anew, replacement_home};
use crate::search_lifecycle_owner::{REGISTERED_CONSUMER, consumer_ordinal};
use crate::search_seed::SEED_REPORT_FILE;
use kernel::CommitIntent;

/// Whether `kernel` does not know the time of the record `intent`, of what the record names or of what is selected: an index
/// or a capture names its source hold by a random id, and a store that was put back from an earlier copy did not make one of
/// the time behind the copy. Nor has it reached the target of such a record, which no store fixes past its own tip.
pub(crate) fn is_lost(
    data_home: &Path,
    kernel: &KernelStore,
    budget: &EvalBudget,
    intent: &LifecycleIntent,
) -> Result<bool, BuildError> {
    // What stands ahead of a first build is thrown away by that build.
    let begins = begins_anew(intent.cause, &intent.selected_generation)
        && intent.replacement_capture.is_none()
        && intent.staged_seed_digest.is_none();
    if begins
        || kernel.database_incarnation_id_within_budget(budget)? != intent.kernel_incarnation_id
    {
        return Ok(false);
    }
    let tip = kernel.capture_commit_read_target_within_budget(budget)?;
    if (intent.recovery_target).is_some_and(|target| target.commit_seq > tip.through_commit) {
        return Ok(true);
    }
    let selected = match GenerationStore::open(Some(data_home))?.read_search_current()? {
        CurrentProfile::Current(digest) => Some(digest),
        _ => None,
    };
    let named = [
        selected.as_ref(),
        intent.staged_seed_digest.as_ref(),
        Some(&intent.selected_generation),
    ];
    let certified = named.into_iter().flatten().filter_map(|digest| {
        // A certificate that is damaged, or that speaks for another directory, tells nothing here.
        if !host_runtime::lifecycle::is_canonical_payload_digest(digest) {
            return None;
        }
        let bytes = certificate_bytes(&data_home.join(FAMILIES).join(digest)).ok()?;
        let seed = serde_json::from_slice::<Bootstrap>(&bytes).ok()?.seed;
        (seed.stage_manifest().digest() == *digest).then_some(seed.hold_id)
    });
    let captured = intent
        .replacement_capture
        .iter()
        .map(|it| it.hold_id.clone());
    for hold in certified.chain(captured) {
        if !kernel.made_source_hold_within_budget(budget, &hold)? {
            return Ok(true);
        }
    }
    Ok(false)
}

impl SearchSelection {
    /// Throws away every index that stands, and ends every consumer of one but that of `intent`, whose first build begins
    /// behind it. Each step can be taken again, so a build that is cut here begins with it anew.
    pub(super) fn throw_away(
        &self,
        kernel: &KernelStore,
        budget: &EvalBudget,
        intent: &LifecycleIntent,
        transaction: &LifecycleTransactionLock,
    ) -> Result<(), BuildError> {
        self.require_unpinned()?;
        let history = kernel.capture_commit_read_target_within_budget(budget)?;
        for consumer in kernel.outbox_consumers_within_budget(budget, REGISTERED_CONSUMER)? {
            if consumer_ordinal(&consumer).is_none() || consumer == intent.consumer.consumer_id {
                continue;
            }
            let retired = CommitIntent {
                producer: "search-retirement".to_owned(),
                operation_key: format!("{}-{consumer}", intent.attempt_id),
                request_digest: format!("{:x}", Sha256::digest(consumer.as_bytes())),
                actor: "daemon".to_owned(),
                cause: "consumer of an index of a lost history".to_owned(),
            };
            kernel.commit_within_budget(budget, retired, |envelope| {
                kernel.require_incarnation(history.incarnation)?;
                let now = wall_ms().map_err(|_| kernel::KernelError::InvalidInput)?;
                envelope.retire_outbox_consumer(&consumer, 0, now)?;
                Ok(String::new())
            })?;
        }
        self.selected.store(None);
        let store = GenerationStore::open(Some(&self.data_home))?;
        store.deselect_search(transaction)?;
        for place in [
            self.data_home.join(FAMILIES),
            replacement_home(&self.data_home),
        ] {
            match fs::remove_dir_all(place) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(error.into());
                }
                _ => {}
            }
        }
        File::open(&self.data_home)?.sync_all()?;
        let generations = store
            .root()
            .join(host_runtime::generation::GENERATIONS_DIR_NAME);
        for digest in store.digests()? {
            let report = owner_only_bytes(&generations.join(&digest).join(SEED_REPORT_FILE)).ok();
            let seed = report.and_then(|it| serde_json::from_slice::<SeedVerification>(&it).ok());
            let manifest = seed.map(|seed| seed.stage_manifest());
            if let Some(manifest) = manifest.filter(|it| it.digest() == digest) {
                store.discard_unselected(&manifest, transaction, &Default::default())?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection_lifecycle::{
        Cause, ConsumerBinding, EpisodeAccounting, RecoveryTarget, ReplacementCapture, Transition,
        UNREGISTERED,
    };

    /// A record of a time that the store does not know is told by its target, which lies past the store's tip, or by the hold
    /// of its capture, which no row of the store names. A record of another store is not judged, and a first build that has
    /// yet to throw away what stands is of the store's own time. Rejects a build that waits for the store to reach a lost
    /// target, and one that releases a lost hold.
    #[test]
    fn a_record_of_a_lost_time_is_told_by_its_target_and_by_its_capture() {
        let home = tempfile::tempdir().unwrap();
        let kernel = KernelStore::open(home.path().join("kernel")).unwrap();
        let budget = EvalBudget::unbounded();
        let tip = kernel.tip().unwrap();
        let incarnation = kernel
            .database_incarnation_id_within_budget(&budget)
            .unwrap();
        let record =
            |cause, target: Option<i64>, is_captured: bool, kernel: &str| LifecycleIntent {
                schema: 2,
                transition: Transition::Rebuilding,
                selected_generation: UNREGISTERED.to_owned(),
                kernel_incarnation_id: kernel.to_owned(),
                consumer: ConsumerBinding {
                    consumer_id: REGISTERED_CONSUMER.to_owned(),
                    generation_id: "gen-1".to_owned(),
                },
                cause,
                attempt_id: "an attempt".to_owned(),
                recovery_target: target.map(|commit_seq| RecoveryTarget { commit_seq }),
                episodes: EpisodeAccounting {
                    allowance: 1,
                    consumed: 0,
                    deadline: 1,
                },
                authorization_ref: None,
                staged_seed_digest: None,
                replacement_capture: is_captured.then(|| {
                    Box::new(ReplacementCapture {
                        hold_id: "0".repeat(32),
                        snapshot: tip,
                        lease_epoch: 1,
                        source_policy_version: "policy".to_owned(),
                        expires_at: 1,
                        stage: None,
                    })
                }),
                recorded_at: 0,
                prior_disabled: None,
            };
        let (first, anew) = (Cause::Registration, Cause::KernelRestored);
        for (record, expected) in [
            (record(first, None, false, &incarnation), false),
            (record(first, Some(tip), false, &incarnation), false),
            (record(first, Some(tip + 1), false, &incarnation), true),
            (record(first, None, true, &incarnation), true),
            (record(first, Some(tip + 1), true, "another store"), false),
            (record(anew, None, false, &incarnation), false),
            (record(anew, None, true, &incarnation), true),
        ] {
            let found = is_lost(home.path(), &kernel, &budget, &record).unwrap();
            assert_eq!(found, expected, "{record:?}");
        }
    }
}
