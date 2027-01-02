use super::*;
use kernel::{CommitIntent, CommitReadRequest, CommitReadTarget, ConsumerObligationError, PageEnd};
use retrieval::retirement::{RetirementReceipt, record_receipt, verify_receipt};

/// Each disposition row stores the receipt id and the `removed` literal beyond its censused fields.
pub(crate) const DISPOSITION_ROW_BYTES: u64 =
    (host_runtime::lifecycle::PAYLOAD_MANIFEST_DIGEST_LEN + "removed".len()) as u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetirementEvent {
    BeforeCleanup,
    Removed,
    BeforeReceiptCommit,
    LocalReleased,
    BeforeAcknowledgement,
    Acknowledged,
}

pub(super) struct RetirementRun<'a> {
    pub kernel: &'a KernelStore,
    /// The certified commit the old consumer retires through: the selected seed's checkpoint, or a later recertified commit the selected family has applied. Retirement refuses a commit past the family's checkpoint.
    pub through: i64,
    pub spec: &'a super::super::ReplacementSpec,
    pub budget: &'a EvalBudget,
    pub transaction: &'a LifecycleTransactionLock,
    pub check: &'a dyn Fn() -> Result<(), BuildError>,
}

/// The `(local_transaction_rows, local_transaction_bytes)` a retirement transaction charges. Row capacity covers deleting a superseded receipt and its disposition set, recorded through an earlier target, and writing their replacements: two sets of one receipt plus every obligation disposition. Byte capacity covers the censused bytes, each written disposition's fixed width, and one record. Every path that runs `retire_bound` charges these.
pub(super) fn retirement_transaction_charges(
    spec: &super::super::ReplacementSpec,
) -> Result<(u64, u64), BuildError> {
    let rows = u64::try_from(spec.retirement.max_obligations.get())
        .map_err(|_| BuildError::InventoryBound)?;
    let bytes = rows
        .checked_mul(DISPOSITION_ROW_BYTES)
        .and_then(|rows| rows.checked_add(spec.retirement.max_obligation_bytes.get()))
        .and_then(|bytes| bytes.checked_add(MAX_RECORD_BYTES))
        .ok_or(BuildError::InventoryBound)?;
    Ok((
        rows.checked_add(1)
            .and_then(|set| set.checked_mul(2))
            .ok_or(BuildError::InventoryBound)?,
        bytes,
    ))
}

impl SearchSelection {
    pub(super) fn predecessor(
        &self,
        intent: &LifecycleIntent,
    ) -> Result<Option<Bootstrap>, BuildError> {
        let digest = &intent.selected_generation;
        if !host_runtime::lifecycle::is_canonical_payload_digest(digest) {
            return Ok(None);
        }
        let old: Bootstrap =
            serde_json::from_slice(&certificate_bytes(&self.family_home(digest)?)?)
                .map_err(|_| BuildError::Invalid("old bootstrap corrupt"))?;
        if !matches!(old.schema, 1 | 2)
            || !old.seed.shape_matches_schema()
            || old.seed.stage_manifest().digest() != *digest
            || old.intent.consumer.generation_id != old.seed.generation_id
            || old.intent.consumer.consumer_id == intent.consumer.consumer_id
            || old.seed.kernel_incarnation_id != intent.kernel_incarnation_id
        {
            return Err(BuildError::Invalid("old consumer binding mismatch"));
        }
        Ok(Some(old))
    }

    /// Retires the predecessor through the selected seed's checkpoint, the target of a record that was never recertified; retries cannot acknowledge a later tip. A record whose target moved retires through recovery, which certifies the moved target.
    pub fn retire(
        &self,
        kernel: &KernelStore,
        gate: &HookGate,
        spec: &super::super::ReplacementSpec,
        budget: &EvalBudget,
        observer: &mut dyn FnMut(RetirementEvent),
    ) -> Result<(), BuildError> {
        let transaction = LifecycleTransactionLock::acquire_exclusive(Some(&self.data_home))?;
        self.reopen_locked(kernel, gate, budget, &transaction)?;
        let family = self
            .selected
            .load_full()
            .ok_or(BuildError::Invalid("search unavailable"))?;
        let certificate = &family.certificate;
        let grants = self.admit_retirement(gate, spec, budget, &certificate.intent)?;
        let check = || -> Result<(), BuildError> {
            deadline(budget)?;
            if super::super::wall_ms()? >= certificate.intent.episodes.deadline
                || grants.iter().any(|grant| grant.invalidated.is_cancelled())
            {
                return Err(BuildError::Expired);
            }
            family.check_kernel(kernel, budget)
        };
        check()?;
        self.retire_bound(
            &family,
            RetirementRun {
                kernel,
                through: certificate.seed.checkpoint_commit_seq,
                spec,
                budget,
                transaction: &transaction,
                check: &check,
            },
            observer,
        )
        .map(drop)
    }

    /// Rejects a budget that ends after `intent.episodes.deadline`.
    pub(super) fn admit_retirement(
        &self,
        gate: &HookGate,
        spec: &super::super::ReplacementSpec,
        budget: &EvalBudget,
        intent: &LifecycleIntent,
    ) -> Result<Vec<Admission>, BuildError> {
        spec.identity.require_compatible(&self.identity)?;
        let remaining = intent
            .episodes
            .deadline
            .checked_sub(super::super::wall_ms()?)
            .and_then(|n| u64::try_from(n).ok())
            .ok_or(BuildError::Expired)?;
        if deadline(budget)?
            > std::time::Instant::now() + std::time::Duration::from_millis(remaining)
        {
            return Err(BuildError::Invalid(
                "retirement budget exceeds original deadline",
            ));
        }
        let grants = spec.admit(gate, intent)?;
        let (transaction_rows, transaction_bytes) = retirement_transaction_charges(spec)?;
        for grant in &grants {
            gate.check_limits(
                grant,
                &InvalidationIdentity::from(&self.identity),
                &[
                    ("physical_drain_ms", remaining),
                    ("local_transaction_rows", transaction_rows),
                    ("local_transaction_bytes", transaction_bytes),
                ],
            )?;
        }
        Ok(grants)
    }

    /// Returns the receipt transaction's counters, or `None` when a recorded receipt left the family unwritten.
    pub(super) fn retire_bound(
        &self,
        family: &SelectedFamily,
        run: RetirementRun<'_>,
        observer: &mut dyn FnMut(RetirementEvent),
    ) -> Result<Option<ReceiptWrite>, BuildError> {
        let RetirementRun {
            kernel,
            through,
            spec,
            budget,
            transaction,
            check,
        } = run;
        let certificate = &family.certificate;
        let old = certificate
            .retiring
            .as_ref()
            .ok_or(BuildError::Invalid("no durable old consumer binding"))?;
        spec.identity.require_compatible(&self.identity)?;
        let target = CommitReadTarget {
            through_commit: through,
            incarnation: family.incarnation,
        };
        let old_digest = old.seed.stage_manifest().digest();
        if !certificate.retiring_is_bound(old) {
            return Err(BuildError::Invalid("retirement binding mismatch"));
        }
        let applied = family.projection.read_within(deadline(budget)?, |conn| {
            retrieval::batch::read_checkpoint(conn, &certificate.seed.kernel_incarnation_id)?
                .map(|checkpoint| checkpoint.checkpoint_commit_seq)
                .ok_or(ProjectionError::CorruptRow)
        })?;
        if applied < through {
            return Err(BuildError::Invalid(
                "retirement target exceeds the selected family's checkpoint",
            ));
        }
        // The receipt transaction deletes the set a superseded receipt recorded, so that set is held to the bound the transaction's row charge covers.
        let superseded = family.projection.read_within(deadline(budget)?, |conn| {
            retrieval::retirement::recorded_dispositions_within(
                conn,
                &old_digest,
                spec.retirement.max_obligations.get(),
            )
        })?;
        if superseded > spec.retirement.max_obligations.get() {
            return Err(BuildError::InventoryBound);
        }
        let obligations = kernel
            .consumer_obligations_within_budget(
                budget,
                &old.consumer.consumer_id,
                target,
                spec.retirement.max_obligations,
                spec.retirement.max_obligation_bytes,
            )
            .map_err(|error| match error {
                ConsumerObligationError::InventoryBound => BuildError::InventoryBound,
                ConsumerObligationError::Kernel(error) => BuildError::Kernel(error),
            })?;
        let receipt = RetirementReceipt {
            old_consumer: &old.consumer.consumer_id,
            old_generation: &old.consumer.generation_id,
            old_family: &old_digest,
            selected_family: &family._seed_pin.digest,
            kernel_incarnation: &certificate.seed.kernel_incarnation_id,
            through: target.through_commit,
        };
        let recovered = family.projection.read_within(deadline(budget)?, |conn| {
            verify_receipt(conn, &receipt, &obligations)
        })?;
        let checkpoint =
            kernel.outbox_consumer_checkpoint_within_budget(budget, receipt.old_consumer)?;
        // The restore itself supplies the retirement proof: one of this process, or one that put the kernel's files back from a
        // copy that is older than the old family's hold.
        let is_restored = certificate.intent.cause
            == crate::projection_lifecycle::Cause::KernelRestored
            || !kernel.made_source_hold_within_budget(budget, &old.seed.hold_id)?;
        let mut written = None;
        if recovered {
            self.remove_retiring_family(old, transaction)?;
        } else {
            // The proof is the immediate prior disable, or the one an aborted follow-up retained.
            let prior = certificate.intent.prior_disabled.as_deref();
            let retired = is_restored
                || prior
                    .into_iter()
                    .chain(
                        prior
                            .and_then(|disabled| disabled.handoff.as_deref())
                            .and_then(|handoff| handoff.prior_disabled.as_deref()),
                    )
                    .any(|disabled| {
                        disabled.deregistered
                            && disabled
                                .through
                                .is_some_and(|t| t >= old.seed.checkpoint_commit_seq)
                            && disabled.handoff.as_deref().is_some_and(|handoff| {
                                handoff.consumer == old.consumer
                                    && handoff.staged_seed_digest.as_deref() == Some(&old_digest)
                            })
                    });
            let mut after = match checkpoint {
                Some(after) => after,
                None if retired => target.through_commit,
                None => return Err(BuildError::Invalid("old consumer missing without receipt")),
            };
            if after > target.through_commit {
                return Err(BuildError::Invalid(
                    "old checkpoint exceeds retirement target",
                ));
            }
            // Every page advances at least one commit or reports the commit it cannot fit, so the span itself bounds the walk.
            while after < target.through_commit {
                check()?;
                let span = kernel
                    .verify_complete_commits_within_budget(
                        budget,
                        &CommitReadRequest {
                            consumer_id: receipt.old_consumer.to_owned(),
                            incarnation: target.incarnation,
                            after_commit: after,
                            through_commit: target.through_commit,
                        },
                        spec.episode.commits,
                    )
                    .map_err(|error| BuildError::Blocked(super::super::Blocked::Read(error)))?;
                if span.through <= after {
                    return Err(BuildError::InventoryBound);
                }
                after = span.through;
                match span.end {
                    PageEnd::Exhausted => {
                        after = target.through_commit;
                        break;
                    }
                    PageEnd::Oversized { .. } => return Err(BuildError::InventoryBound),
                    PageEnd::Deferred { .. } => {}
                }
            }
            if after != target.through_commit {
                return Err(BuildError::InventoryBound);
            }
            observer(RetirementEvent::BeforeCleanup);
            check()?;
            self.remove_retiring_family(old, transaction)?;
            observer(RetirementEvent::Removed);
            check()?;
            written = Some(family.projection.write_within(deadline(budget)?, |conn| {
                let before = FamilyVersion::read(conn)?;
                record_receipt(
                    conn,
                    &receipt,
                    &obligations,
                    super::super::wall_ms().map_err(|_| ProjectionError::MutationConflict)?,
                )?;
                observer(RetirementEvent::BeforeReceiptCommit);
                check().map_err(|_| ProjectionError::MutationConflict)?;
                Ok(ReceiptWrite {
                    before,
                    after: FamilyVersion::read(conn)?,
                })
            })?);
        }
        observer(RetirementEvent::LocalReleased);
        check()?;
        if is_restored {
            self.retire_strays(kernel, budget, family, receipt.old_consumer)?;
        }
        if checkpoint.is_none() {
            return Ok(written);
        }
        observer(RetirementEvent::BeforeAcknowledgement);
        check()?;
        kernel.acknowledge_outbox_within_budget(
            budget,
            receipt.old_consumer,
            receipt.through,
            super::super::wall_ms()?,
            target.incarnation,
        )?;
        observer(RetirementEvent::Acknowledged);
        check()?;
        kernel.commit_within_budget(
            budget,
            CommitIntent {
                producer: "search-retirement".to_owned(),
                operation_key: old_digest.clone(),
                request_digest: family._seed_pin.digest.clone(),
                actor: "daemon".to_owned(),
                cause: "certified consumer retirement".to_owned(),
            },
            |envelope| {
                kernel.require_incarnation(target.incarnation)?;
                envelope.retire_outbox_consumer(
                    receipt.old_consumer,
                    receipt.through,
                    super::super::wall_ms().map_err(|_| kernel::KernelError::InvalidInput)?,
                )?;
                Ok(String::new())
            },
        )?;
        Ok(written)
    }

    /// Ends each consumer of an index but those of `family` and of the one that it replaces. A kernel that was put back from
    /// an earlier copy still registers the consumer of its own time, whose index is gone: no record names it, and its
    /// checkpoint would keep the outbox from being pruned.
    fn retire_strays(
        &self,
        kernel: &KernelStore,
        budget: &EvalBudget,
        family: &SelectedFamily,
        replaced: &str,
    ) -> Result<(), BuildError> {
        let of_index = crate::search_lifecycle_owner::REGISTERED_CONSUMER;
        let kept = [replaced, &family.certificate.intent.consumer.consumer_id];
        for stray in kernel.outbox_consumers_within_budget(budget)? {
            if !stray.starts_with(of_index) || kept.contains(&&*stray) {
                continue;
            }
            let intent = CommitIntent {
                producer: "search-retirement".to_owned(),
                operation_key: format!("{}-{stray}", family._seed_pin.digest),
                request_digest: family._seed_pin.digest.clone(),
                actor: "daemon".to_owned(),
                cause: "consumer of an index that is gone".to_owned(),
            };
            kernel.commit_within_budget(budget, intent, |envelope| {
                let now = super::super::wall_ms().map_err(|_| kernel::KernelError::InvalidInput)?;
                envelope.retire_outbox_consumer(&stray, 0, now)?;
                Ok(String::new())
            })?;
        }
        Ok(())
    }

    pub(super) fn remove_retiring_family(
        &self,
        old: &RetiringFamily,
        transaction: &LifecycleTransactionLock,
    ) -> Result<(), BuildError> {
        let digest = old.seed.stage_manifest().digest();
        let home = self.family_home(&digest)?;
        let store = GenerationStore::open(Some(&self.data_home))?;
        match store.read_search_current()? {
            CurrentProfile::Quarantined => {
                return Err(BuildError::Invalid("unknown selector references"));
            }
            CurrentProfile::Current(current) if current == digest => {
                return Err(BuildError::Invalid("old family still selected"));
            }
            _ => {}
        }
        if home.try_exists()? {
            open_directory(&home)?;
            if home.join(CERTIFICATE).try_exists()? {
                let found: Bootstrap = serde_json::from_slice(&certificate_bytes(&home)?)
                    .map_err(|_| BuildError::Invalid("old bootstrap corrupt"))?;
                if !matches!(found.schema, 1 | 2)
                    || found.seed != old.seed
                    || found.intent.consumer != old.consumer
                {
                    return Err(BuildError::Invalid("old cleanup binding mismatch"));
                }
            }
            if home.join("search").try_exists()? {
                open_directory(&home.join("search"))?;
            }
        }
        let descriptor = search_descriptor(&home)
            .map_err(crate::search_projection::SearchProjectionError::from)?;
        storage::delete_sqlite_family(&descriptor)
            .map_err(crate::search_projection::SearchProjectionError::from)?;
        storage::verify_sqlite_family_removed(&descriptor)
            .map_err(crate::search_projection::SearchProjectionError::from)?;
        store.discard_unselected(
            &old.seed.stage_manifest(),
            transaction,
            &ProjectionLifecycle::protected_generations(&self.data_home, transaction)?,
        )?;
        if home.try_exists()? {
            if home.join(CERTIFICATE).try_exists()? {
                fs::remove_file(home.join(CERTIFICATE))?;
            }
            for entry in fs::read_dir(&home)? {
                if entry?.file_name() != "search" {
                    return Err(BuildError::Invalid("unreconciled family residue"));
                }
            }
            open_directory(&home)?.sync_all()?;
        }
        open_directory(&self.data_home.join(FAMILIES))?.sync_all()?;
        Ok(())
    }
}
