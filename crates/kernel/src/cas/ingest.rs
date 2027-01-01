//! Content-addressed artifact ingestion and capacity accounting.
//!
//! Ingestion validates and redacts input before staging bytes.
//! Publication uses no-replace filesystem operations followed by directory synchronization, then commits the SQLite reference under writer fencing.
//! Failed staging removes its temporary file best-effort: `StagedObject::drop` discards unlink and directory-sync errors, so an orphaned temporary entry can survive.
//! Storage-integrity failures latch CAS ingestion closed.

use std::cell::Cell;
use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::sync::{MutexGuard, PoisonError};

use context_core::redaction::{
    Detection, RedactionError, RedactionErrorKind, detector_revision,
    write_earlier_windowed_durable_text,
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, ffi, params};
use rustix::fs::{self as rfs, AtFlags, OFlags};
use serde::Serialize;
use sha2::{Digest, Sha256};

use super::{
    ArtifactError, ArtifactErrorKind, ArtifactHandle, ArtifactIngestHook, ArtifactIngestRequest,
    IngestFaults, MAX_PAYLOAD_BYTES, MAX_PAYLOAD_DETECTIONS, MAX_TEXT_FIELD_BYTES, PayloadFidelity,
    ProviderEgress, is_artifact_digest, read_capped,
};
#[cfg(feature = "test-support")]
use super::{ArtifactIngestFault, ArtifactStorageStep};
use crate::commit_refusal::{self, Noted};
use crate::current_time_ms;
use crate::durable_fs::{
    MAX_CONCURRENT_SYNCS, PublishOutcome, StorageError, classify_errno, classify_io, classify_open,
    create_new_file, durable_unlink, open_regular_nofollow, sync_all_concurrently, sync_directory,
    sync_publish_directories_with, temp_name, unlink_temp, write_and_sync,
};
use crate::envelope::{
    ObjectRow, PendingChange, PreparedIntent, check_fence, commit_with_writer,
    load_object_any_generation, recorded_receipt,
};
use crate::evidence_holder::{check_holder, held_elsewhere, holder_in, holds, key_names};
use crate::object_write::map_write_error;
use crate::redaction::{
    RedactedField, identity, payload_has_secret, record, redact_lossy, redact_payload,
};
use crate::{CachedSql, KernelError, KernelStore, ProjectScope, Sensitivity, map_sqlite};

const RESERVATION_MS: i64 = 60 * 60 * 1_000;

struct StagedObject<'a> {
    directory: &'a File,
    name: &'a str,
    consumed: bool,
}

impl StagedObject<'_> {
    fn consume(&mut self) {
        self.consumed = true;
    }
}

impl Drop for StagedObject<'_> {
    fn drop(&mut self) {
        if !self.consumed {
            let _ = durable_unlink(self.directory, self.name);
        }
    }
}

struct PreparedArtifact {
    /// Its payload is empty, unless this build redacted something in it: then the bytes that came
    /// are kept until [`KernelStore::replay_of_the_build_before`] takes them.
    request: ArtifactIngestRequest,
    /// The project that the ingest names as the holder of its row.
    holder: Option<ProjectScope>,
    digest: String,
    bytes: Vec<u8>,
    payload_redaction: RedactedField,
    sensitivity: Sensitivity,
    artifact_reference: String,
    redaction_metadata: Vec<u8>,
}

impl PreparedArtifact {
    fn new(
        mut request: ArtifactIngestRequest,
        holder: Option<ProjectScope>,
        fidelity: PayloadFidelity,
    ) -> Result<Self, ArtifactError> {
        if request.payload.len() > MAX_PAYLOAD_BYTES {
            return Err(ArtifactError::new(ArtifactErrorKind::PayloadTooLarge));
        }
        if !is_artifact_digest(&request.intent.request_digest)
            || request.intent.refuse_reserved_producer().is_err()
        {
            return Err(ArtifactError::new(ArtifactErrorKind::InvalidInput));
        }
        let (repository_id, revision) =
            request.provenance.as_ref().map_or(("", ""), |provenance| {
                (
                    provenance.repository_id.as_str(),
                    provenance.revision.as_str(),
                )
            });
        if [
            request.evidence_id.as_str(),
            request.object_id.as_str(),
            request.object_kind.as_str(),
            request.domain_id.as_str(),
            request.source_kind.as_str(),
            request.source_id.as_str(),
            request.media_type.as_str(),
            request.retention_class.as_str(),
            request.intent.producer.as_str(),
            request.intent.operation_key.as_str(),
            request.intent.actor.as_str(),
            request.intent.cause.as_str(),
            repository_id,
            revision,
        ]
        .into_iter()
        .any(|field| field.len() > MAX_TEXT_FIELD_BYTES)
        {
            return Err(ArtifactError::new(ArtifactErrorKind::TextFieldTooLong));
        }
        if [
            request.evidence_id.as_str(),
            request.object_id.as_str(),
            request.object_kind.as_str(),
            request.domain_id.as_str(),
            request.source_kind.as_str(),
            request.source_id.as_str(),
            repository_id,
            revision,
        ]
        .into_iter()
        .any(|field| identity(field).is_err())
        {
            return Err(ArtifactError::new(ArtifactErrorKind::InvalidInput));
        }
        if request.evidence_id.trim().is_empty()
            || request.object_id.trim().is_empty()
            || request.object_kind.trim().is_empty()
            || request.domain_id.trim().is_empty()
            || request.source_kind.trim().is_empty()
            || request.source_id.trim().is_empty()
            || request.media_type.trim().is_empty()
            || request.retention_class.trim().is_empty()
            || request.source_revision < 0
            || request.retain_until.is_some_and(|value| value < 0)
            // A MemoryReviewer or harness capture carries a finite deadline. A MemoryReviewer capture's liveness is judged in the reference commit, after the receipt lookup, so an identical committed request still replays.
            || ((request.retention_class == super::MEMORY_REVIEWER_CAPTURE_RETENTION_CLASS
                || request.retention_class == super::HARNESS_CAPTURE_RETENTION_CLASS)
                && request.retain_until.is_none())
        {
            return Err(ArtifactError::new(ArtifactErrorKind::InvalidInput));
        }

        let (payload_redaction, bytes, inspected) = match std::str::from_utf8(&request.payload) {
            Ok(text) => {
                let mut redaction = scan_payload(text).map_err(ArtifactError::new)?;
                match fidelity {
                    PayloadFidelity::Redacting => {
                        // The redacted text becomes the stored bytes without a copy;
                        // only its detections are needed afterwards.
                        let bytes = std::mem::take(&mut redaction.text).into_bytes();
                        (redaction, bytes, true)
                    }
                    PayloadFidelity::Exact => {
                        exact_verdict(&redaction).map_err(ArtifactError::new)?;
                        redaction.text = String::new();
                        (redaction, std::mem::take(&mut request.payload), true)
                    }
                }
            }
            Err(_) if fidelity == PayloadFidelity::Exact => {
                return Err(ArtifactError::new(ArtifactErrorKind::UnsupportedShape));
            }
            Err(_) => {
                // Lossy decoding expands invalid bytes to three-byte U+FFFD sequences;
                // payload_has_secret scans bounded windows to avoid materializing a lossy-decoded payload.
                match payload_has_secret(&request.payload) {
                    Ok(false) => {}
                    Ok(true) => {
                        return Err(ArtifactError::new(ArtifactErrorKind::UnredactableSecret));
                    }
                    Err(error) => return Err(ArtifactError::new(scan_failure(error))),
                }
                (
                    RedactedField {
                        text: String::new(),
                        detections: Vec::new(),
                    },
                    std::mem::take(&mut request.payload),
                    false,
                )
            }
        };
        let affirmative_provenance = request.provenance.as_ref().is_some_and(|provenance| {
            !provenance.repository_id.trim().is_empty() && !provenance.revision.trim().is_empty()
        });
        // A recognized secret anywhere that is stored verbatim-after-redaction must
        // raise the class, not only one in the payload; otherwise a clean payload
        // with a leaking media type stays remotely eligible.
        let metadata_detected = [&request.media_type, &request.retention_class]
            .into_iter()
            .any(|field| !redact_lossy(field).detections.is_empty());
        let sensitivity = if !payload_redaction.detections.is_empty() || metadata_detected {
            Sensitivity::Secret
        } else if !inspected {
            request
                .asserted_sensitivity
                .restrictive(Sensitivity::Sensitive)
        } else if request.asserted_sensitivity == Sensitivity::Normal && !affirmative_provenance {
            Sensitivity::Sensitive
        } else {
            request.asserted_sensitivity
        };
        let digest = format!("{:x}", Sha256::digest(&bytes));
        let artifact_reference = super::artifact_reference(&digest);
        let redaction_metadata = detection_metadata(&payload_redaction.detections)?;
        // `clear` would keep the allocation; the payload's bytes now live in
        // `bytes` and the original buffer is released.
        if payload_redaction.detections.is_empty() {
            request.payload = Vec::new();
        }

        Ok(Self {
            request,
            holder,
            digest,
            bytes,
            payload_redaction,
            sensitivity,
            artifact_reference,
            redaction_metadata,
        })
    }
}

/// A payload is refused when its scan cannot vouch for it. Only a match the
/// scanner saw but could not describe counts as a secret; every other failure
/// means the scan did not cover the payload, which is reported as such so an
/// operator is not told a secret was found when the scan merely stopped.
fn scan_failure(error: RedactionError) -> ArtifactErrorKind {
    match error.kind() {
        RedactionErrorKind::DetectionLimit => ArtifactErrorKind::DetectionLimit,
        RedactionErrorKind::MatchLimit => ArtifactErrorKind::UnredactableSecret,
        RedactionErrorKind::Construction
        | RedactionErrorKind::InputLimit
        | RedactionErrorKind::CandidateLimit
        | RedactionErrorKind::WorkLimit
        | RedactionErrorKind::InvalidSpan
        | RedactionErrorKind::UnknownRule
        | RedactionErrorKind::SecretDetected => ArtifactErrorKind::ScanIncomplete,
    }
}

fn scan_payload(text: &str) -> Result<RedactedField, ArtifactErrorKind> {
    redact_payload(text, MAX_PAYLOAD_DETECTIONS).map_err(scan_failure)
}

/// The digest of what the build before this one stored of `payload`, or `None` where it refused
/// it. It can confirm a guess at what was redacted since, so it is compared and never stored.
/// The payload is given up here, ahead of the read of the stored object.
fn earlier_payload_digest(payload: Vec<u8>) -> Option<String> {
    let mut hash = Sha256::new();
    let text = std::str::from_utf8(&payload).ok()?;
    write_earlier_windowed_durable_text(text, MAX_PAYLOAD_DETECTIONS, |piece| hash.update(piece))
        .ok()?;
    Some(format!("{:x}", hash.finalize()))
}

fn exact_verdict(redaction: &RedactedField) -> Result<(), ArtifactErrorKind> {
    if redaction.detections.is_empty() {
        Ok(())
    } else {
        Err(ArtifactErrorKind::ExactBytesRewritten)
    }
}

pub fn exact_text_refusal(text: &str) -> Option<ArtifactErrorKind> {
    if text.len() > MAX_PAYLOAD_BYTES {
        return Some(ArtifactErrorKind::PayloadTooLarge);
    }
    scan_payload(text)
        .and_then(|redaction| exact_verdict(&redaction))
        .err()
}

impl KernelStore {
    /// Validates, redacts, durably publishes, and references one artifact.
    ///
    /// The returned digest covers stored bytes after text redaction. Replaying the same
    /// commit intent succeeds only when its committed digest matches, or is that of what the
    /// build before this one stored of the payload; the handle then names that digest. Calls
    /// serialize through the store writer while reserving and committing the reference.
    ///
    /// # Errors
    ///
    /// Returns [`ArtifactError`] for invalid or oversized fields, rejected secret
    /// material, exhausted capacity, conflicting reclamation, commit failure, or
    /// filesystem failure. [`ArtifactError::is_retriable`] says whether the same
    /// request may be sent again, as behind a commit refused for exhausted
    /// storage. Integrity-related storage failures may latch later CAS
    /// ingestion closed.
    ///
    /// Behind a refused reference the store tries to release the reservation and to remove the bytes that this ingest
    /// added and nothing else names. It keeps those bytes where the reference's commit answered an I/O error other
    /// than exhausted storage: a reopen can recover a commit that was refused at its sync, with its reference,
    /// and the error does not tell that commit from the others of its class. Exhausted storage is a write of the log
    /// that was refused for room, which leaves no whole commit. Kept bytes count toward the cap, and the
    /// collector takes those that no reference comes to name. The error's kind says neither that bytes were kept nor
    /// that a reference stands.
    pub fn ingest_artifact(
        &self,
        request: ArtifactIngestRequest,
    ) -> Result<ArtifactHandle, ArtifactError> {
        self.ingest_artifact_inner(
            request,
            PayloadFidelity::Redacting,
            None,
            IngestFaults::default(),
            None,
            None,
        )
    }

    /// [`Self::ingest_artifact`] for the project `holder`, which [`Self::evidence_holder`] answers for the row from its
    /// commit on. A principal that `holder` also resolves is not read.
    ///
    /// The class that the request declares is folded with those of the project's rows of the same bytes, live and ended,
    /// and of rows whose holder cannot be read. The project's looser rows are rewritten to the result, with a `classify`
    /// change for each live one. [`Self::ingest_artifact`] names no project and folds and rewrites every project's rows,
    /// whatever its operation key names. A repeat folds in the same way behind the receipt.
    ///
    /// # Errors
    ///
    /// As [`Self::ingest_artifact`], and [`ArtifactErrorKind::ReferenceCommit`] with no evidence row and no receipt where
    /// the row of a new commit does not read back as `holder`'s: its operation key names another project, or none. So is a
    /// repeat refused where the row that stands is another project's. The store then tries to release the reservation and to remove the bytes that this ingest added and nothing else names.
    pub fn ingest_artifact_held_by(
        &self,
        request: ArtifactIngestRequest,
        holder: &ProjectScope,
    ) -> Result<ArtifactHandle, ArtifactError> {
        self.ingest_artifact_inner(
            request,
            PayloadFidelity::Redacting,
            Some(holder),
            IngestFaults::default(),
            None,
            None,
        )
    }

    /// Stores the offered UTF-8 text unchanged or refuses before anything is written: a recognized
    /// secret is `ExactBytesRewritten`, bytes that are not UTF-8 are `UnsupportedShape`, and a scan
    /// that cannot vouch for the payload is reported as such. The refusal is decided before a
    /// temporary file exists, so no partial artifact carries the bytes. Everything after admission
    /// is the shared publication path.
    ///
    /// # Errors
    ///
    /// Returns [`ArtifactError`] for the refusals above and for every failure `ingest_artifact` reports.
    pub fn ingest_exact_artifact(
        &self,
        request: ArtifactIngestRequest,
    ) -> Result<ArtifactHandle, ArtifactError> {
        self.ingest_artifact_inner(
            request,
            PayloadFidelity::Exact,
            None,
            IngestFaults::default(),
            None,
            None,
        )
    }

    /// [`Self::ingest_exact_artifact`] for the project `holder`, as [`Self::ingest_artifact_held_by`] is for
    /// [`Self::ingest_artifact`].
    ///
    /// # Errors
    ///
    /// As the two.
    pub fn ingest_exact_artifact_held_by(
        &self,
        request: ArtifactIngestRequest,
        holder: &ProjectScope,
    ) -> Result<ArtifactHandle, ArtifactError> {
        self.ingest_artifact_inner(
            request,
            PayloadFidelity::Exact,
            Some(holder),
            IngestFaults::default(),
            None,
            None,
        )
    }

    /// Artifacts that reached the staging step on this store since it opened.
    #[cfg(feature = "test-support")]
    pub fn staged_artifacts_for_test(&self) -> usize {
        self.staged_artifacts
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Payloads this store scanned as the build before this one did, since it opened.
    #[cfg(feature = "test-support")]
    pub fn earlier_payload_scans_for_test(&self) -> usize {
        self.earlier_payload_scans
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Runs artifact ingestion with one injected failure point.
    ///
    /// # Errors
    ///
    /// Returns the normal ingestion error or the error induced by `fault`.
    #[cfg(feature = "test-support")]
    pub fn ingest_artifact_with_fault_for_test(
        &self,
        request: ArtifactIngestRequest,
        fault: ArtifactIngestFault,
    ) -> Result<ArtifactHandle, ArtifactError> {
        self.ingest_artifact_inner(
            request,
            PayloadFidelity::Redacting,
            None,
            fault.into(),
            None,
            None,
        )
    }

    /// Runs `hook` after the staged file is synced and before writer acquisition.
    ///
    /// # Errors
    ///
    /// Returns any error from the normal ingestion path. Hook panics propagate.
    #[cfg(feature = "test-support")]
    pub fn ingest_artifact_with_temp_hook_for_test(
        &self,
        request: ArtifactIngestRequest,
        mut hook: impl FnMut(&str),
    ) -> Result<ArtifactHandle, ArtifactError> {
        self.ingest_artifact_inner(
            request,
            PayloadFidelity::Redacting,
            None,
            IngestFaults::default(),
            Some(&mut hook),
            None,
        )
    }

    /// Reports durable protocol boundaries while optionally injecting a failure.
    ///
    /// # Errors
    ///
    /// Returns the normal ingestion error or the error induced by `fault`. Hook
    /// panics propagate.
    #[cfg(feature = "test-support")]
    pub fn ingest_artifact_with_protocol_hook_for_test(
        &self,
        request: ArtifactIngestRequest,
        fault: Option<ArtifactIngestFault>,
        mut hook: impl FnMut(ArtifactIngestHook),
    ) -> Result<ArtifactHandle, ArtifactError> {
        let faults = fault.map(IngestFaults::from).unwrap_or_default();
        self.ingest_artifact_inner(
            request,
            PayloadFidelity::Redacting,
            None,
            faults,
            None,
            Some(&mut hook),
        )
    }

    fn ingest_artifact_inner(
        &self,
        request: ArtifactIngestRequest,
        fidelity: PayloadFidelity,
        holder: Option<&ProjectScope>,
        faults: IngestFaults,
        temp_written_hook: Option<&mut dyn FnMut(&str)>,
        mut protocol_hook: Option<&mut dyn FnMut(ArtifactIngestHook)>,
    ) -> Result<ArtifactHandle, ArtifactError> {
        if self.cas_is_failed() {
            return Err(ArtifactError::new(ArtifactErrorKind::IngestionFailClosed));
        }
        let mut prepared = PreparedArtifact::new(request, holder.cloned(), fidelity)?;
        let payload = std::mem::take(&mut prepared.request.payload);
        if !payload.is_empty()
            && let Some(handle) = self.replay_of_the_build_before(&prepared, payload)?
        {
            return Ok(handle);
        }
        // A placeholder can be wider than the secret it replaces, so redaction can push the payload
        // past the cap. The cap is one of new bytes: a replay writes none.
        if prepared.bytes.len() > MAX_PAYLOAD_BYTES {
            return Err(ArtifactError::new(ArtifactErrorKind::PayloadTooLarge));
        }
        let byte_length = u64::try_from(prepared.bytes.len())
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::InvalidInput))?;
        #[cfg(feature = "test-support")]
        self.staged_artifacts
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);

        let tmp = &self.tmp_directory;
        let objects = &self.objects_directory;
        let temp_name = temp_name(&format!("artifact-{}", prepared.digest));
        let mut temp = self.create_temp(&temp_name).map_err(|error| {
            self.map_cas_storage_error(error, ArtifactErrorKind::IngestionFailClosed)
        })?;
        let mut staged = StagedObject {
            directory: tmp,
            name: &temp_name,
            consumed: false,
        };
        let write_result = if faults.write {
            Err(injected_storage_error())
        } else if faults.file_sync {
            std::io::Write::write_all(&mut temp, &prepared.bytes)
                .map_err(classify_io)
                .and(Err(injected_storage_error()))
        } else {
            write_and_sync(&mut temp, &prepared.bytes)
        };
        if let Err(error) = write_result {
            return Err(self.map_cas_storage_error(error, ArtifactErrorKind::IngestionFailClosed));
        }
        drop(temp);
        if let Some(hook) = temp_written_hook {
            hook(&temp_name);
        }

        let mut writer = self
            .lock_writer()
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))?;
        self.remove_owed_reservations(&mut writer)
            .map_err(|(_, noted)| ArtifactError::new(self.refused_commit_kind(noted)))?;
        self.check_budget(objects, &prepared.digest, byte_length)?;
        let shard = self
            .shard_directory(&prepared.digest, true)
            .map_err(|error| {
                self.map_cas_storage_error(error, ArtifactErrorKind::IngestionFailClosed)
            })?
            .ok_or_else(|| ArtifactError::new(ArtifactErrorKind::IngestionFailClosed))?;
        let now = current_time_ms();
        let reservation_id = format!(
            "{}-{}",
            prepared.digest,
            crate::durable_fs::next_unique_id()
        );

        let reservation = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))?;
        check_fence(&reservation, self.lease_epoch())
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))?;
        refuse_withdrawn(&reservation, &prepared.digest)?;
        // Ahead of the publication: the cleanup behind it keeps an object that any other row names, a retired one too.
        if names_forgotten(&reservation, &prepared.request.intent)
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))?
        {
            return Err(ArtifactError::new(ArtifactErrorKind::InvalidInput));
        }
        let refused = |error| {
            crate::note_corrupt(&error);
            ArtifactError::new(self.refused_commit_kind(Noted::of(&error)))
        };
        reservation
            .execute_cached(
                "INSERT INTO artifact_ingestion_reservations(
                     reservation_id,artifact_digest,artifact_reference,state,writer_epoch,
                     created_at,heartbeat_at,lease_expires_at
                 ) VALUES (?1,?2,?3,'Live',?4,?5,?5,?6)",
                params![
                    reservation_id,
                    prepared.digest,
                    prepared.artifact_reference,
                    i64::try_from(self.lease_epoch())
                        .map_err(|_| ArtifactError::new(ArtifactErrorKind::InvalidInput))?,
                    now,
                    now.saturating_add(RESERVATION_MS),
                ],
            )
            .map_err(refused)?;
        if faults.reservation_commit {
            drop(reservation);
            return Err(ArtifactError::new(ArtifactErrorKind::ReferenceCommit));
        }
        reservation.commit().map_err(refused)?;
        if let Some(hook) = protocol_hook.as_mut() {
            hook(ArtifactIngestHook::AfterReservation);
        }

        let publish = if faults.rename {
            Err(injected_storage_error())
        } else {
            self.publish_counted_object(tmp, &temp_name, &shard, &prepared.digest[2..], byte_length)
        };
        let published_new = match publish {
            Ok(PublishOutcome::Published) => {
                staged.consume();
                true
            }
            // A retained temp link makes the object's link count two, which
            // `verify_object` rejects.
            Ok(PublishOutcome::PublishedTempRetained) => {
                if let Err(error) = durable_unlink(tmp, &temp_name) {
                    let mapped =
                        self.map_cas_storage_error(error, ArtifactErrorKind::IngestionFailClosed);
                    self.cleanup_failed_reference(
                        &mut writer,
                        &reservation_id,
                        &prepared.digest,
                        true,
                        faults,
                    );
                    return Err(mapped);
                }
                staged.consume();
                true
            }
            Ok(PublishOutcome::AlreadyExists) => {
                if let Err(error) = durable_unlink(tmp, &temp_name) {
                    let mapped =
                        self.map_cas_storage_error(error, ArtifactErrorKind::IngestionFailClosed);
                    self.release_reservation(&mut writer, &reservation_id);
                    return Err(mapped);
                }
                staged.consume();
                false
            }
            Err(error) => {
                let mapped =
                    self.map_cas_storage_error(error, ArtifactErrorKind::IngestionFailClosed);
                self.cleanup_failed_reference(
                    &mut writer,
                    &reservation_id,
                    &prepared.digest,
                    true,
                    faults,
                );
                return Err(mapped);
            }
        };

        let sync_published = |directory: &File| {
            #[cfg(feature = "test-support")]
            self.storage_step(ArtifactStorageStep::PublishSync)?;
            sync_directory(directory)
        };
        if let Err(error) = sync_publish_directories_with(tmp, &shard, sync_published) {
            let mapped = self.map_cas_storage_error(error, ArtifactErrorKind::IngestionFailClosed);
            self.cleanup_failed_reference(
                &mut writer,
                &reservation_id,
                &prepared.digest,
                published_new,
                faults,
            );
            return Err(mapped);
        }
        if let Some(hook) = protocol_hook.as_mut() {
            hook(ArtifactIngestHook::AfterPublish);
        }
        if let Err(error) = verify_object(&shard, &prepared.digest[2..], &prepared, published_new) {
            self.cleanup_failed_reference(
                &mut writer,
                &reservation_id,
                &prepared.digest,
                published_new,
                faults,
            );
            return Err(error);
        }
        if faults.after_directory_sync {
            self.cleanup_failed_reference(
                &mut writer,
                &reservation_id,
                &prepared.digest,
                published_new,
                faults,
            );
            self.latch_cas_failure();
            return Err(ArtifactError::new(ArtifactErrorKind::IngestionFailClosed));
        }
        if self.cas_is_failed() {
            self.cleanup_failed_reference(
                &mut writer,
                &reservation_id,
                &prepared.digest,
                published_new,
                faults,
            );
            return Err(ArtifactError::new(ArtifactErrorKind::IngestionFailClosed));
        }

        // The receipt lookup runs before the operation, so a `Conflict` raised
        // without entering it is a reused `operation_key`, not a constraint.
        let mut entered = false;
        // Names the reason behind a `Conflict` the operation raises itself,
        // since a storage constraint surfaces as the same error.
        let mut refusal = None;
        let commit_result = commit_with_writer(
            &mut writer,
            self,
            prepared.request.intent.clone(),
            |envelope| {
                entered = true;
                let ahead = Ahead::new();
                let evidence_id =
                    insert_reference(envelope, &prepared, &ahead, &reservation_id, &mut refusal)?;
                check_holder(envelope.tx, &evidence_id, holder)
                    .inspect_err(|_| refusal = Some(ArtifactErrorKind::ReferenceCommit))?;
                Ok(evidence_id)
            },
            || {
                if faults.after_events {
                    Err(KernelError::Fault)
                } else {
                    Ok(())
                }
            },
        );
        match commit_result {
            Ok(receipt) if receipt.replayed => {
                let committed = committed_digest(&writer, &receipt);
                match committed {
                    Ok(Some(digest)) if digest == prepared.digest => {
                        let id = &receipt.result;
                        if let Err(error) =
                            self.merge_replayed_classification(&mut writer, &prepared, &digest, id)
                        {
                            self.cleanup_failed_reference(
                                &mut writer,
                                &reservation_id,
                                &prepared.digest,
                                published_new,
                                faults,
                            );
                            return Err(error);
                        }
                        self.release_reservation(&mut writer, &reservation_id);
                        Ok(ArtifactHandle {
                            digest: prepared.digest,
                            evidence_id: receipt.result,
                        })
                    }
                    Ok(_) => {
                        self.cleanup_failed_reference(
                            &mut writer,
                            &reservation_id,
                            &prepared.digest,
                            published_new,
                            faults,
                        );
                        Err(ArtifactError::new(ArtifactErrorKind::InvalidInput))
                    }
                    Err(error) => {
                        self.cleanup_failed_reference(
                            &mut writer,
                            &reservation_id,
                            &prepared.digest,
                            published_new,
                            faults,
                        );
                        Err(error)
                    }
                }
            }
            Ok(_) => Ok(ArtifactHandle {
                digest: prepared.digest,
                evidence_id: redact_lossy(&prepared.request.evidence_id).text,
            }),
            Err(error) => {
                // Read ahead of the cleanup, whose own statements can note an error.
                let kind = match error {
                    KernelError::InvalidInput => ArtifactErrorKind::InvalidInput,
                    KernelError::Conflict if !entered => ArtifactErrorKind::OperationKeyReused,
                    KernelError::Conflict => {
                        refusal.unwrap_or(ArtifactErrorKind::StorageConstraint)
                    }
                    KernelError::Io => self.refused_commit_kind(commit_refusal::noted()),
                    _ => ArtifactErrorKind::ReferenceCommit,
                };
                // A reopen can recover a commit that was refused at its sync, with its reference, so the bytes stay behind
                // every `Io` of the commit's call but exhausted storage: a write of the log that was refused for room
                // leaves no whole commit.
                let can_stand =
                    error == KernelError::Io && kind != ArtifactErrorKind::StorageExhausted;
                self.cleanup_failed_reference(
                    &mut writer,
                    &reservation_id,
                    &prepared.digest,
                    published_new && !can_stand,
                    faults,
                );
                Err(ArtifactError::new(kind))
            }
        }
    }

    /// Retains every request's exact payload, then commits their references and `operation` in one commit under `intent`, with each request's own receipt recorded in it.
    ///
    /// Each payload is admitted as [`Self::ingest_exact_artifact`] admits it, and each distinct digest is staged durably before the writer is held. Requests with equal bytes share one object and each record their own evidence. The batch reserves every request in one transaction, publishes the objects, syncs each directory once, and commits the references, the request receipts, and `operation`'s writes together, so a later [`Self::ingest_exact_artifact`] of any request replays its receipt. `operation` receives the handles in request order and returns the receipt result recorded under `intent`. With no requests the batch is one commit of `operation`. When `intent` replays a stored receipt, the batch runs no operation, references nothing new, and returns that receipt.
    ///
    /// # Errors
    ///
    /// Refuses the whole batch for any request [`Self::ingest_exact_artifact`] would refuse, a request whose own key is already recorded, an `operation` error, and an exhausted `budget` while waiting for the writer. A refused batch tries to release its reservations and to remove the bytes it published that nothing references. It keeps those bytes where its commit's call answered [`KernelError::Io`] for another cause than exhausted storage: a reopen can recover a commit that was refused at its sync, with its references, and the error does not tell that commit from the others of its class, an `Io` of `operation` among them. Exhausted storage is a write of the log that was refused for room; it leaves no whole commit, and its bytes are removed, unless `operation` answered `Ok` behind a storage error, which then says nothing of the commit. With the engine's sector padding on, which the store's build leaves off, a write of padding can be refused behind a whole commit, and this code cannot tell. A reservation it could not release stays owed, in memory: the store removes it ahead of its next artifact write, and refuses that write, a later batch among them, where the removal is refused. Bytes left behind wait for the collector. A refused write of the store answers [`KernelError::Io`], exhausted storage included. The error does not name the refused request; ingesting each request alone reports it.
    ///
    /// # Panics
    ///
    /// Where `operation` panics. Nothing is committed, the batch's reservations stay owed, and its bytes wait for the collector.
    pub fn ingest_exact_artifacts_with(
        &self,
        intent: crate::CommitIntent,
        requests: Vec<ArtifactIngestRequest>,
        budget: Option<&crate::applicability::EvalBudget>,
        operation: impl FnOnce(
            &mut crate::Envelope<'_>,
            &[ArtifactHandle],
        ) -> Result<String, KernelError>,
    ) -> Result<crate::CommitReceipt, KernelError> {
        let unheld = requests
            .into_iter()
            .map(|request| (request, None))
            .collect();
        self.ingest_exact_artifacts_held_with(intent, unheld, budget, &mut None, operation)
    }

    /// [`Self::ingest_exact_artifacts_with`] with the project that holds each request's row, or `None` for a request
    /// whose writer knows of none, which folds and rewrites every project's rows of its bytes
    /// ([`Self::ingest_artifact_held_by`]). The rows are read back behind `operation`, whose descriptors can name the holders.
    /// `refused` is the kind that a single ingest would answer where the artifact store, the holder's check or a full
    /// device under a commit is what refused the batch, and `None` for every other outcome.
    ///
    /// # Errors
    ///
    /// As [`Self::ingest_exact_artifacts_with`], and [`KernelError::Conflict`] with nothing committed where a new row
    /// does not read back as its holder's.
    ///
    /// # Panics
    ///
    /// As [`Self::ingest_exact_artifacts_with`].
    pub fn ingest_exact_artifacts_held_with(
        &self,
        intent: crate::CommitIntent,
        requests: Vec<(ArtifactIngestRequest, Option<ProjectScope>)>,
        budget: Option<&crate::applicability::EvalBudget>,
        refused: &mut Option<ArtifactErrorKind>,
        operation: impl FnOnce(
            &mut crate::Envelope<'_>,
            &[ArtifactHandle],
        ) -> Result<String, KernelError>,
    ) -> Result<crate::CommitReceipt, KernelError> {
        *refused = None;
        let refused = Cell::from_mut(refused);
        // Whether the batch's commit call answered `Io` for another cause than exhausted storage: a reopen can recover a
        // commit that was refused at its sync, and its references with it. The cause is the commit's first storage
        // error, which says nothing of the COMMIT where `operation` answered `Ok` behind it.
        let (can_stand, swallowed) = (Cell::new(false), Cell::new(false));
        let name_full_device = |error: &KernelError| {
            let kind = self.refused_commit_kind(commit_refusal::noted());
            let no_frame = kind == ArtifactErrorKind::StorageExhausted && !swallowed.get();
            can_stand.set(*error == KernelError::Io && !no_frame);
            if *error == KernelError::Io && kind == ArtifactErrorKind::StorageExhausted {
                refused.set(Some(kind));
            }
        };
        intent.refuse_reserved_producer()?;
        if requests.is_empty() {
            let mut writer = match budget {
                Some(budget) => self.lock_writer_within(&budget.acquire_limit())?,
                None => self.lock_writer()?,
            };
            return commit_with_writer(
                &mut writer,
                self,
                intent,
                |envelope| operation(envelope, &[]),
                || Ok(()),
            )
            .inspect_err(name_full_device);
        }
        // A batch committed before replays its receipt whatever has happened to its bytes since.
        let receipt_wait = budget
            .and_then(crate::applicability::EvalBudget::deadline)
            .unwrap_or_else(|| std::time::Instant::now() + std::time::Duration::from_secs(30));
        if let (_, Some(receipt)) = self.preview(receipt_wait, |preview| {
            preview.stored_receipt(intent.clone())
        })? {
            return Ok(receipt);
        }
        let refuse = |kind, error| {
            refused.set(Some(kind));
            error
        };
        let io = |kind| refuse(kind, KernelError::Io);
        if self.cas_is_failed() {
            return Err(io(ArtifactErrorKind::IngestionFailClosed));
        }
        let prepared = requests
            .into_iter()
            .map(|(request, holder)| PreparedArtifact::new(request, holder, PayloadFidelity::Exact))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error: ArtifactError| refuse(error.kind(), KernelError::InvalidInput))?;
        // The first request with each digest stages and publishes its object; later ones reference it.
        let mut first_with = std::collections::HashMap::new();
        let distinct: Vec<usize> = (0..prepared.len())
            .filter(|&index| {
                *first_with
                    .entry(prepared[index].digest.as_str())
                    .or_insert(index)
                    == index
            })
            .collect();
        let distinct_prepared: Vec<&PreparedArtifact> =
            distinct.iter().map(|&index| &prepared[index]).collect();
        #[cfg(feature = "test-support")]
        self.staged_artifacts
            .fetch_add(distinct.len(), std::sync::atomic::Ordering::SeqCst);
        let storage = |error| {
            let error = self.map_cas_storage_error(error, ArtifactErrorKind::IngestionFailClosed);
            io(error.kind())
        };
        let tmp = &self.tmp_directory;
        let objects = &self.objects_directory;
        let names: Vec<String> = distinct_prepared
            .iter()
            .map(|prepared| temp_name(&format!("artifact-{}", prepared.digest)))
            .collect();
        let mut staged = Vec::with_capacity(distinct.len());
        // Staging holds at most one chunk of temporary files open at a time.
        for chunk in distinct_prepared
            .iter()
            .zip(&names)
            .collect::<Vec<_>>()
            .chunks(MAX_CONCURRENT_SYNCS)
        {
            let mut temps = Vec::with_capacity(chunk.len());
            for (prepared, name) in chunk {
                let mut temp = self.create_temp(name).map_err(storage)?;
                staged.push(StagedObject {
                    directory: tmp,
                    name,
                    consumed: false,
                });
                std::io::Write::write_all(&mut temp, &prepared.bytes)
                    .map_err(classify_io)
                    .map_err(storage)?;
                temps.push(temp);
            }
            sync_all_concurrently(&temps.iter().collect::<Vec<_>>()).map_err(storage)?;
        }

        let mut writer = match budget {
            Some(budget) => self.lock_writer_within(&budget.acquire_limit())?,
            None => self.lock_writer()?,
        };
        self.remove_owed_reservations(&mut writer)
            .map_err(|(error, noted)| refuse(self.refused_commit_kind(noted), error))?;
        let usage = self.counted_artifact_usage().map_err(storage)?;
        let added = distinct_prepared
            .iter()
            .filter(|prepared| !object_is_present(objects, &prepared.digest))
            .map(|prepared| prepared.bytes.len() as u64)
            .fold(0_u64, u64::saturating_add);
        if usage.saturating_add(added) > self.artifact_cap {
            return Err(io(ArtifactErrorKind::Capacity));
        }
        let shards = self
            .shard_directories(
                &distinct_prepared
                    .iter()
                    .map(|prepared| prepared.digest.as_str())
                    .collect::<Vec<_>>(),
            )
            .map_err(storage)?;
        let now = current_time_ms();
        let epoch = i64::try_from(self.lease_epoch()).map_err(|_| KernelError::InvalidInput)?;
        let reservations: Vec<String> = prepared
            .iter()
            .map(|prepared| {
                format!(
                    "{}-{}",
                    prepared.digest,
                    crate::durable_fs::next_unique_id()
                )
            })
            .collect();
        let unwritten = |error| {
            crate::note_corrupt(&error);
            io(self.refused_commit_kind(Noted::of(&error)))
        };
        let reservation = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(unwritten)?;
        check_fence(&reservation, self.lease_epoch())?;
        for (prepared, reservation_id) in prepared.iter().zip(&reservations) {
            // A digest under active reclamation, or one whose re-admission is blocked, must not be re-admitted.
            if artifact_is_reclaiming(&reservation, &prepared.digest)? {
                let kind = ArtifactErrorKind::ReclaimInProgress;
                return Err(refuse(kind, KernelError::Conflict));
            }
            if artifact_is_blocked(&reservation, &prepared.digest)? {
                let kind = ArtifactErrorKind::ReAdmissionBlocked;
                return Err(refuse(kind, KernelError::Conflict));
            }
            if names_forgotten(&reservation, &prepared.request.intent)? {
                let kind = ArtifactErrorKind::InvalidInput;
                return Err(refuse(kind, KernelError::Conflict));
            }
            reservation
                .execute_cached(
                    "INSERT INTO artifact_ingestion_reservations(
                         reservation_id,artifact_digest,artifact_reference,state,writer_epoch,
                         created_at,heartbeat_at,lease_expires_at
                     ) VALUES (?1,?2,?3,'Live',?4,?5,?5,?6)",
                    params![
                        reservation_id,
                        prepared.digest,
                        prepared.artifact_reference,
                        epoch,
                        now,
                        now.saturating_add(RESERVATION_MS),
                    ],
                )
                .map_err(unwritten)?;
        }
        reservation.commit().map_err(unwritten)?;
        // A panic of `operation` reaches no cleanup below.
        self.owe_reservations(&reservations);

        let mut published_new = vec![false; distinct.len()];
        let published = self.publish_staged(
            &distinct_prepared,
            &names,
            &shards,
            &mut staged,
            &mut published_new,
        );
        let published = published.map_err(|error| io(error.kind()));
        let outcome = published.and_then(|()| {
            // Each shard that received an object and the temporary directory the objects left are synced once.
            let mut synced = std::collections::HashSet::new();
            let mut directories: Vec<&File> = distinct_prepared
                .iter()
                .zip(&shards)
                .filter(|(prepared, _)| synced.insert(&prepared.digest[..2]))
                .map(|(_, shard)| shard.as_ref())
                .collect();
            directories.push(tmp);
            #[cfg(feature = "test-support")]
            self.storage_step(ArtifactStorageStep::PublishSync)
                .map_err(storage)?;
            sync_all_concurrently(&directories).map_err(storage)?;
            for ((prepared, shard), new) in
                distinct_prepared.iter().zip(&shards).zip(&published_new)
            {
                verify_object(shard, &prepared.digest[2..], prepared, *new)
                    .map_err(|error| io(error.kind()))?;
            }
            if self.cas_is_failed() {
                return Err(io(ArtifactErrorKind::IngestionFailClosed));
            }
            let handles: Vec<ArtifactHandle> = prepared
                .iter()
                .map(|prepared| ArtifactHandle {
                    digest: prepared.digest.clone(),
                    evidence_id: redact_lossy(&prepared.request.evidence_id).text,
                })
                .collect();
            commit_with_writer(
                &mut writer,
                self,
                intent,
                |envelope| {
                    let mut ahead = Ahead::new();
                    for (one, reservation_id) in prepared.iter().zip(&reservations) {
                        let mut refusal = None;
                        let evidence_id =
                            insert_reference(envelope, one, &ahead, reservation_id, &mut refusal)
                                .inspect_err(|_| refused.set(refusal))?;
                        if let Some(holder) = &one.holder {
                            ahead.insert(&one.request.evidence_id, holder);
                        }
                        envelope.record_receipt(one.request.intent.clone(), &evidence_id)?;
                    }
                    let result = operation(envelope, &handles)?;
                    swallowed.set(commit_refusal::noted().is_some());
                    for (handle, prepared) in handles.iter().zip(&prepared) {
                        let kind = Some(ArtifactErrorKind::ReferenceCommit);
                        check_holder(envelope.tx, &handle.evidence_id, prepared.holder.as_ref())
                            .inspect_err(|_| refused.set(kind))?;
                    }
                    Ok(result)
                },
                || Ok(()),
            )
            .inspect_err(name_full_device)
        });
        match outcome {
            Ok(receipt) if !receipt.replayed => {
                self.forget_reservations(&reservations);
                Ok(receipt)
            }
            outcome => {
                // Requests are cleaned last to first, so the first request with a digest, the one that published its object, releases its reservation after every duplicate has, and removes the object it added unless the commit can stand.
                for (index, (prepared, reservation_id)) in
                    prepared.iter().zip(&reservations).enumerate().rev()
                {
                    let new = distinct
                        .iter()
                        .position(|&first| first == index)
                        .is_some_and(|position| published_new[position]);
                    self.cleanup_failed_reference(
                        &mut writer,
                        reservation_id,
                        &prepared.digest,
                        new && !can_stand.get(),
                        IngestFaults::default(),
                    );
                }
                outcome
            }
        }
    }

    /// Publishes each staged temporary file under its digest and records which ones this batch added.
    fn publish_staged(
        &self,
        prepared: &[&PreparedArtifact],
        names: &[String],
        shards: &[std::sync::Arc<File>],
        staged: &mut [StagedObject<'_>],
        published_new: &mut [bool],
    ) -> Result<(), ArtifactError> {
        let tmp = &self.tmp_directory;
        let storage =
            |error| self.map_cas_storage_error(error, ArtifactErrorKind::IngestionFailClosed);
        for (index, prepared) in prepared.iter().enumerate() {
            let byte_length = prepared.bytes.len() as u64;
            match self
                .publish_counted_object(
                    tmp,
                    &names[index],
                    &shards[index],
                    &prepared.digest[2..],
                    byte_length,
                )
                .map_err(storage)?
            {
                PublishOutcome::Published => {
                    staged[index].consume();
                    published_new[index] = true;
                }
                // A retained temp link makes the object's link count two, which `verify_object` rejects. The batch syncs the temporary directory after every publication, which makes these unlinks durable.
                PublishOutcome::PublishedTempRetained => {
                    published_new[index] = true;
                    unlink_temp(tmp, &names[index]).map_err(storage)?;
                    staged[index].consume();
                }
                PublishOutcome::AlreadyExists => {
                    unlink_temp(tmp, &names[index]).map_err(storage)?;
                    staged[index].consume();
                }
            }
        }
        Ok(())
    }

    fn create_temp(&self, name: &str) -> Result<File, StorageError> {
        #[cfg(feature = "test-support")]
        self.storage_step(ArtifactStorageStep::TempCreate)?;
        create_new_file(&self.tmp_directory, name)
    }

    fn check_budget(
        &self,
        objects: &File,
        digest: &str,
        byte_length: u64,
    ) -> Result<(), ArtifactError> {
        let usage = self.counted_artifact_usage().map_err(|error| {
            self.map_cas_storage_error(error, ArtifactErrorKind::IngestionFailClosed)
        })?;
        let already_present = object_is_present(objects, digest);
        let projected = usage.saturating_add(if already_present { 0 } else { byte_length });
        if projected > self.artifact_cap {
            return Err(ArtifactError::capacity(usage, self.artifact_cap));
        }
        Ok(())
    }

    /// The handle of the commit that `prepared` repeats, where the build before this one made it
    /// and its scanner left other bytes of `payload`, which this build redacts something in.
    ///
    /// Its digest stays that of the bytes stored then, so nothing is staged. Those bytes can hold
    /// what this build redacts: before the handle is returned `Secret` is put onto every row of the
    /// digest, and what else the request declares onto the rows of its own holder. `None` leaves
    /// the request to the path of all others, which also names what is wrong with an intent.
    ///
    /// The writer is held throughout, so no restore puts another history between the receipt and
    /// the answer. The payload is scanned as that build did only where its row is there. Once the
    /// digests agree, each answer rests on the receipt, a refusal among them, so the tip is
    /// recorded as acknowledged ahead of it, also where no commit of the class follows.
    fn replay_of_the_build_before(
        &self,
        prepared: &PreparedArtifact,
        payload: Vec<u8>,
    ) -> Result<Option<ArtifactHandle>, ArtifactError> {
        let Ok(intent) = PreparedIntent::new(prepared.request.intent.clone()) else {
            return Ok(None);
        };
        let failed = |_: KernelError| ArtifactError::new(ArtifactErrorKind::ReferenceCommit);
        let mut writer = self.lock_writer().map_err(failed)?;
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))?;
        check_fence(&tx, self.lease_epoch()).map_err(failed)?;
        let receipt = match recorded_receipt(&tx, &intent) {
            Ok(Some(receipt)) => receipt,
            Ok(None) | Err(KernelError::Conflict) => return Ok(None),
            Err(error) => return Err(failed(error)),
        };
        let earlier = match unmarked_digest(&tx, &receipt)? {
            Some(digest) if digest != prepared.digest => digest,
            _ => return Ok(None),
        };
        #[cfg(feature = "test-support")]
        self.earlier_payload_scans
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if earlier_payload_digest(payload).as_ref() != Some(&earlier) {
            return Ok(None);
        }
        self.record_acknowledged_tip(&tx).map_err(failed)?;
        refuse_withdrawn(&tx, &earlier)?;
        drop(tx);
        // As on every other replay, an absent or damaged object is answered with no handle.
        self.read_verified_object(&earlier)?;
        self.merge_replayed_classification(&mut writer, prepared, &earlier, &receipt.result)?;
        Ok(Some(ArtifactHandle {
            digest: earlier,
            evidence_id: receipt.result,
        }))
    }

    fn merge_replayed_classification(
        &self,
        writer: &mut Connection,
        prepared: &PreparedArtifact,
        digest: &str,
        evidence_id: &str,
    ) -> Result<(), ArtifactError> {
        let _change = self.begin_classification_change();
        self.merge_replayed_classification_inner(writer, prepared, digest, evidence_id)
    }

    /// A replay that only repeats the stored classification commits nothing. One
    /// that tightens it is a durable fact about the rows it writes: its holder's,
    /// every row where it names no holder, and every row too where it found a
    /// secret in the bytes stored. Every consumer of the tightened evidence has to
    /// see it, so it commits under the store's own reserved producer, which no
    /// caller intent may name, with a key derived from the replayed intent, the
    /// first row that is looser and the class it is owed. Once written, that row is
    /// never owed that class again, so a later tightening has a key of its own, and
    /// a replayed receipt can only be one this path wrote for this one.
    fn merge_replayed_classification_inner(
        &self,
        writer: &mut Connection,
        prepared: &PreparedArtifact,
        digest: &str,
        evidence_id: &str,
    ) -> Result<(), ArtifactError> {
        // Kept for a refused classification commit whatever the engine said: exhausted storage is told of the
        // reservation and the reference alone.
        let commit_error = || ArtifactError::new(ArtifactErrorKind::ReferenceCommit);
        let merged = {
            let tx = writer
                .transaction_with_behavior(TransactionBehavior::Deferred)
                .map_err(|_| commit_error())?;
            // The receipt stands for the row of its own holder, so no other's rows are written on its word.
            if let Some(holder) = &prepared.holder
                && held_elsewhere(&tx, evidence_id, holder).map_err(|_| commit_error())?
            {
                return Err(commit_error());
            }
            let merged = prepared
                .fold(&tx, digest, &Ahead::new())
                .map_err(|_| commit_error())?;
            tx.commit().map_err(|_| commit_error())?;
            merged
        };
        let Some((first, _, (sensitivity, egress))) = merged.looser.first() else {
            return Ok(());
        };
        let outcome = merged.outcome(digest);
        let intent = prepared.request.intent.derived(
            "classification",
            &format!(
                "classify:{}:{}:{first}",
                sensitivity.as_str(),
                egress.as_str()
            ),
        );
        let receipt = commit_with_writer(
            writer,
            self,
            intent,
            |envelope| {
                let merged = prepared.fold(envelope.tx, digest, &Ahead::new())?;
                let outcome = merged.outcome(digest);
                merged.apply(envelope, digest)?;
                Ok(outcome)
            },
            || Ok(()),
        )
        .map_err(|_| commit_error())?;
        if receipt.replayed && receipt.result != outcome {
            return Err(commit_error());
        }
        Ok(())
    }

    /// The kind of an ingest whose reservation or reference, or the removal owed ahead of them, the engine refused as
    /// `refused` says: exhausted storage, which a caller sends again, or a failed commit. The log is the entry below the
    /// held root, whatever stands at the path the store was opened by. Its length is read here, behind a refused
    /// reference's settling write, so a write that failed for another cause within a frame of the limit can count too.
    fn refused_commit_kind(&self, refused: Option<Noted>) -> ArtifactErrorKind {
        let log = rfs::statat(
            &self.root_directory,
            "kernel.sqlite-wal",
            AtFlags::SYMLINK_NOFOLLOW,
        );
        let log_bytes = log
            .ok()
            .filter(|log| rfs::FileType::from_raw_mode(log.st_mode).is_file())
            .map(|log| stat_bytes(&log));
        if refused.is_some_and(|refused| exhausts_storage(refused, log_bytes)) {
            ArtifactErrorKind::StorageExhausted
        } else {
            ArtifactErrorKind::ReferenceCommit
        }
    }

    fn owed_reservations(&self) -> MutexGuard<'_, BTreeSet<String>> {
        self.owed_reservations
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Ahead of a removal, so that one that ends early stays owed.
    fn owe_reservations(&self, reservation_ids: &[String]) {
        self.owed_reservations()
            .extend(reservation_ids.iter().cloned());
    }

    /// Behind the commit that removed them.
    fn forget_reservations(&self, reservation_ids: &[String]) {
        let mut owed = self.owed_reservations();
        for reservation_id in reservation_ids {
            owed.remove(reservation_id);
        }
    }

    /// Removes the owed reservations ahead of an artifact write under `writer`: no ingest holds one, and a `Live` one
    /// refuses a purge of its artifact. A refused removal leaves them owed, and the caller does not write; the unlink of
    /// a committed purge alone goes on, whose artifact has no `Live` one. The answer is the fence check's own error, or
    /// `Io` with what the engine said.
    pub(super) fn remove_owed_reservations(
        &self,
        writer: &mut Connection,
    ) -> Result<(), (KernelError, Option<Noted>)> {
        let owed: Vec<String> = self.owed_reservations().iter().cloned().collect();
        if owed.is_empty() {
            return Ok(());
        }
        self.remove_reservations(writer, &owed)
    }

    /// A row in another state than `Live` belongs to the collector.
    fn remove_reservations(
        &self,
        writer: &mut Connection,
        reservation_ids: &[String],
    ) -> Result<(), (KernelError, Option<Noted>)> {
        let engine = |error| {
            crate::note_corrupt(&error);
            (KernelError::Io, Noted::of(&error))
        };
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(engine)?;
        check_fence(&tx, self.lease_epoch()).map_err(|error| (error, None))?;
        for reservation_id in reservation_ids {
            tx.execute_cached(
                "DELETE FROM artifact_ingestion_reservations WHERE reservation_id=?1 AND state='Live'",
                [reservation_id],
            )
            .map_err(engine)?;
        }
        tx.commit().map_err(engine)?;
        self.forget_reservations(reservation_ids);
        Ok(())
    }

    /// An ingest's outcome stands whether or not its reservation goes now.
    fn release_reservation(&self, writer: &mut Connection, reservation_id: &str) {
        let reservation = [reservation_id.to_string()];
        self.owe_reservations(&reservation);
        let _ = self.remove_reservations(writer, &reservation);
    }

    /// Removes the reservation of a failed ingest and, where the caller asks for it with `published_new`, the bytes
    /// that the ingest published and nothing else references. A caller asks for no removal where the ingest's publish found
    /// the bytes present or where its refused commit can still stand. The unlink runs inside the
    /// fenced write transaction: releasing it first would let another opener
    /// raise the fence, find the bytes present, and commit a reference to them
    /// before this one removed them. A reservation whose removal does not commit
    /// stays owed.
    fn cleanup_failed_reference(
        &self,
        writer: &mut Connection,
        reservation_id: &str,
        digest: &str,
        published_new: bool,
        faults: IngestFaults,
    ) {
        if !published_new {
            return self.release_reservation(writer, reservation_id);
        }
        let reservation = [reservation_id.to_string()];
        self.owe_reservations(&reservation);
        let Ok(tx) = writer.transaction_with_behavior(TransactionBehavior::Immediate) else {
            return;
        };
        if check_fence(&tx, self.lease_epoch()).is_err() {
            return;
        }
        if tx
            .execute(
                "DELETE FROM artifact_ingestion_reservations WHERE reservation_id=?1",
                [reservation_id],
            )
            .is_err()
        {
            return;
        }
        let protected: i64 = match tx.query_row(
            "SELECT
                 (SELECT COUNT(*) FROM evidence_meta WHERE artifact_digest=?1) +
                 (SELECT COUNT(*) FROM artifact_ingestion_reservations WHERE artifact_digest=?1)",
            [digest],
            |row| row.get(0),
        ) {
            Ok(value) => value,
            Err(_) => return,
        };
        if protected != 0 {
            if tx.commit().is_ok() {
                self.forget_reservations(&reservation);
            }
            return;
        }
        if faults.takeover_before_cleanup_unlink {
            // Another connection reaches the database by pathname and tries to
            // raise the fence. It must find the write lock held.
            if let Ok(other) = Connection::open(&self.db_path) {
                let _ = other.busy_timeout(std::time::Duration::ZERO);
                let _ = other.execute(
                    "UPDATE writer_fence SET writer_epoch=writer_epoch+1 WHERE id=0",
                    [],
                );
            }
        }
        // No shard means no object to remove.
        let removed = self.shard_directory(digest, false).and_then(|shard| {
            shard.map_or(Ok(0), |shard| {
                self.unlink_counted_object(&shard, &digest[2..])
            })
        });
        // Storage exhaustion during removal leaves the CAS failure latch unchanged.
        if matches!(removed, Err(StorageError::Other(_))) {
            self.latch_cas_failure();
        }
        #[cfg(feature = "test-support")]
        if self
            .storage_step(ArtifactStorageStep::CleanupCommit)
            .is_err()
        {
            return;
        }
        if tx.commit().is_ok() {
            self.forget_reservations(&reservation);
        }
    }
}

/// Whether `refused` says that the store has no room for a write of its log, `log_bytes` long where that is known: a
/// full device or a short write, or a failed write of a log that stands at or past the process's soft file-size limit.
/// The engine's code does not name the limit, so a write that failed there for another cause counts too; a retry of it
/// is safe, since a reference that turns out stored is replayed from its receipt, and a reservation is taken anew. An
/// exhausted quota, which `classify_io` counts, has the code of any failed write and counts only beside such a log.
fn exhausts_storage(refused: Noted, log_bytes: Option<u64>) -> bool {
    refused.error.code == ffi::ErrorCode::DiskFull
        || refused.error.extended_code == ffi::SQLITE_IOERR_WRITE
            && (refused.file_size_limit.zip(log_bytes)).is_some_and(|(limit, log)| log >= limit)
}

/// Writes the row of `prepared` and its fold. `ahead` are the rows that the same commit has written.
fn insert_reference(
    envelope: &mut crate::Envelope<'_>,
    prepared: &PreparedArtifact,
    ahead: &Ahead<'_>,
    reservation_id: &str,
    refusal: &mut Option<ArtifactErrorKind>,
) -> Result<String, KernelError> {
    if artifact_is_blocked(envelope.tx, &prepared.digest)? {
        *refusal = Some(ArtifactErrorKind::ReAdmissionBlocked);
        return Err(KernelError::Conflict);
    }
    // A new MemoryReviewer capture reference must still be live when it commits; a replayed receipt never reaches this point.
    if prepared.request.retention_class == super::MEMORY_REVIEWER_CAPTURE_RETENTION_CLASS
        && !prepared
            .request
            .retain_until
            .is_some_and(|value| value > crate::current_time_ms())
    {
        return Err(KernelError::InvalidInput);
    }
    let reservation_state: Option<String> = envelope
        .tx
        .query_row_cached(
            "SELECT state FROM artifact_ingestion_reservations WHERE reservation_id=?1 AND artifact_digest=?2",
            params![reservation_id, prepared.digest],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| KernelError::Io)?;
    if reservation_state.as_deref() != Some("Live") {
        *refusal = Some(ArtifactErrorKind::ReferenceCommit);
        return Err(KernelError::Conflict);
    }
    let reclaiming: i64 = envelope
        .tx
        .query_row_cached(
            "SELECT COUNT(*) FROM artifact_ingestion_reservations WHERE artifact_digest=?1 AND state='Reclaiming'",
            [&prepared.digest],
            |row| row.get(0),
        )
        .map_err(|_| KernelError::Io)?;
    if reclaiming != 0 {
        *refusal = Some(ArtifactErrorKind::ReclaimInProgress);
        return Err(KernelError::Conflict);
    }

    let merged = prepared.fold(envelope.tx, &prepared.digest, ahead)?;
    let (sensitivity, egress) = (merged.sensitivity, merged.egress);
    merged.apply(envelope, &prepared.digest)?;

    // Identity columns must survive round-trip, so a detected secret is refused
    // rather than replaced: two ids differing only inside a redacted span would
    // otherwise collapse onto one placeholder-backed identity.
    let evidence_id = identity(&prepared.request.evidence_id)?;
    let object_id = identity(&prepared.request.object_id)?;
    let object_kind = identity(&prepared.request.object_kind)?;
    let domain_id = identity(&prepared.request.domain_id)?;
    let source_kind = identity(&prepared.request.source_kind)?;
    let source_id = identity(&prepared.request.source_id)?;
    let media_type = redact_lossy(&prepared.request.media_type);
    let retention_class = redact_lossy(&prepared.request.retention_class);
    envelope
        .tx
        .execute_cached(
            "INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                object_id,
                object_kind,
                domain_id,
                source_kind,
                source_id,
                prepared.request.source_revision,
                envelope.commit_seq,
                sensitivity.as_str(),
            ],
        )
        .map_err(map_write_error)?;
    let first_detection = prepared.payload_redaction.detections.first();
    envelope
        .tx
        .execute_cached(
            "INSERT INTO evidence_meta(
                 evidence_id,object_id,artifact_reference,artifact_digest,byte_length,media_type,
                 retention_class,retain_until,detector_kind,detector_version,detector_metadata,
                 detector_id,secret_type,utf8_offset,utf8_length,provider_egress_class,
                 redaction_metadata,created_commit_seq,sensitivity_class
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19)",
            params![
                evidence_id,
                object_id,
                prepared.artifact_reference,
                prepared.digest,
                i64::try_from(prepared.bytes.len()).map_err(|_| KernelError::InvalidInput)?,
                media_type.text,
                retention_class.text,
                prepared.request.retain_until,
                first_detection.map(|_| "secret_redaction"),
                // On a row without a finding as well: it tells the rows of this build from those of
                // the build before, which `replay_of_the_build_before` acknowledges.
                detector_revision(),
                first_detection.map(|_| prepared.redaction_metadata.as_slice()),
                first_detection.map(|detection| detection.detector_id),
                first_detection.map(|detection| detection.secret_type.as_str()),
                first_detection
                    .map(|detection| i64::try_from(detection.offset))
                    .transpose()
                    .map_err(|_| KernelError::InvalidInput)?,
                first_detection
                    .map(|detection| i64::try_from(detection.length))
                    .transpose()
                    .map_err(|_| KernelError::InvalidInput)?,
                egress.as_str(),
                prepared.redaction_metadata,
                envelope.commit_seq,
                sensitivity.as_str(),
            ],
        )
        .map_err(map_write_error)?;
    record(
        envelope.tx,
        "evidence",
        &evidence_id,
        "payload",
        &prepared.payload_redaction,
        Some(envelope.commit_seq),
    )?;
    for (name, field) in [
        ("media_type", &media_type),
        ("retention_class", &retention_class),
    ] {
        record(
            envelope.tx,
            "evidence",
            &evidence_id,
            name,
            field,
            Some(envelope.commit_seq),
        )?;
    }
    if envelope
        .tx
        .execute_cached(
            "DELETE FROM artifact_ingestion_reservations WHERE reservation_id=?1 AND state='Live'",
            [reservation_id],
        )
        .map_err(crate::map_sqlite_to_io)?
        != 1
    {
        return Err(KernelError::Conflict);
    }
    envelope.changes.push(PendingChange {
        object: ObjectRow {
            object_id: object_id.clone(),
            object_kind: object_kind.clone(),
            domain_id: domain_id.clone(),
            source_kind: source_kind.clone(),
            source_id: source_id.clone(),
            source_revision: prepared.request.source_revision,
            created_commit_seq: envelope.commit_seq,
            invalidated_commit_seq: None,
            superseded_by: None,
            sensitivity,
        },
        kind: "insert",
        replaced_object_id: None,
        redactions: Vec::new(),
        audit: None,
    });
    Ok(evidence_id)
}

/// The classification that the evidence rows of one digest and one holder share
/// once a new assertion is folded in, and the rows that assertion tightens.
struct MergedClassification {
    sensitivity: Sensitivity,
    egress: ProviderEgress,
    /// Each row, live or invalidated, that is owed a stricter class than it has: its object, whether it is live, and that
    /// class.
    looser: Vec<(String, bool, Class)>,
}

impl MergedClassification {
    /// The receipt result a classification commit records: the digest and the
    /// classes it left behind, so a replayed receipt can be checked against the
    /// tightening it is taken to stand for.
    fn outcome(&self, digest: &str) -> String {
        format!(
            "classify:{digest}:{}:{}",
            self.sensitivity.as_str(),
            self.egress.as_str()
        )
    }

    /// Writes the class that each looser row is owed, invalidated rows included
    /// so the class survives when no live reference remains, and records a
    /// `classify` change for each live one, so the tightening reaches the change
    /// log and outbox the way the original insert did.
    fn apply(self, envelope: &mut crate::Envelope<'_>, digest: &str) -> Result<(), KernelError> {
        for (object_id, live, (sensitivity, egress)) in self.looser {
            envelope
                .tx
                .execute_cached(
                    "UPDATE evidence_meta SET sensitivity_class=?1,provider_egress_class=?2
                     WHERE object_id=?3",
                    params![sensitivity.as_str(), egress.as_str(), object_id],
                )
                .map_err(crate::map_sqlite_to_io)?;
            if !live {
                continue;
            }
            let mut object =
                load_object_any_generation(envelope.tx, &object_id)?.ok_or(KernelError::Io)?;
            object.sensitivity = sensitivity;
            envelope.changes.push(PendingChange {
                object,
                kind: "classify",
                replaced_object_id: None,
                redactions: Vec::new(),
                audit: Some(serde_json::json!({
                    "artifact_digest": digest,
                    "sensitivity": sensitivity.as_str(),
                    "provider_egress": egress.as_str(),
                })),
            });
        }
        Ok(())
    }
}

// policy-digest:serving-start
type Class = (Sensitivity, ProviderEgress);

/// The rows that a commit has written so far, each with the holder that its writer named.
type Ahead<'a> = HashMap<&'a str, &'a ProjectScope>;

fn strictest(a: Class, b: Class) -> Class {
    (a.0.restrictive(b.0), a.1.restrictive(b.1))
}

impl PreparedArtifact {
    /// The fold of this ingest over the rows of `digest`. A replay whose bytes stand under another digest than this build
    /// gives them found a secret in what is stored.
    fn fold(
        &self,
        tx: &rusqlite::Transaction<'_>,
        digest: &str,
        ahead: &Ahead<'_>,
    ) -> Result<MergedClassification, KernelError> {
        let class = (self.sensitivity, self.request.provider_egress);
        let found = Some(digest != self.digest);
        fold_classes(tx, digest, class, self.holder.as_ref(), ahead, found)
    }
}

/// The class columns of an evidence row `e` as the policy reads them: a label that is none of its own, or no text, as
/// damage leaves one, is the strictest. So a digest has six pairs of them at most.
macro_rules! labels {
    () => {
        "iif(e.sensitivity_class IN ('normal','sensitive'),e.sensitivity_class,'secret'),
         iif(e.provider_egress_class='remote_allowed','remote_allowed','local_only')"
    };
}

/// Folds `class` with the stored classes of `digest` on the rows of `holder` and on those whose holder cannot be told; a
/// class only ever tightens. With no holder every row counts as its own. The result is owed to the holder's rows alone:
/// on a row of no readable holder it would enter another project's next fold. Invalidated rows contribute their class
/// and are owed the merged one, so a label asserted while no reference is live still governs the holder's next reference
/// to the same bytes. A row whose address was forgotten ([`KernelStore::forget_artifact_address`]) names no bytes and
/// takes no part.
///
/// Where a secret was found in the bytes that stand stored, `Secret` is owed to every row of `digest`, beside the
/// provider permission that the row has. With `None` in its place the class alone is read and no row is planned.
fn fold_classes(
    tx: &rusqlite::Transaction<'_>,
    digest: &str,
    class: Class,
    holder: Option<&ProjectScope>,
    ahead: &Ahead<'_>,
    found_in_stored_bytes: Option<bool>,
) -> Result<MergedClassification, KernelError> {
    // Whether a row of the statement below is the holder's, or `None` where that cannot be told. The store reads no holder
    // for a row that the same batch wrote until its descriptor stands, so the one that its writer named is taken.
    let is_own = |row: &rusqlite::Row<'_>| {
        let Some(holder) = holder else {
            return Ok(Some(true));
        };
        let id: String = row.get(0).map_err(map_sqlite)?;
        if let Some(named) = ahead.get(id.as_str()) {
            return Ok(Some(named.digest() == holder.digest()));
        }
        let key: Option<String> = row.get(3).map_err(map_sqlite)?;
        match key.and_then(|key| key_names(&key, holder)) {
            Some(own) => Ok(Some(own)),
            None => holds(tx, &id, holder),
        }
    };
    // The classes are read ahead of the rows, so a row is read only where the fold turns on its class.
    let distinct = concat!(
        "SELECT DISTINCT ",
        labels!(),
        " FROM evidence_meta e WHERE e.artifact_digest=?1"
    );
    let labels: Vec<[String; 2]> = tx
        .prepare_cached(distinct)
        .and_then(|mut statement| {
            let labels = |row: &rusqlite::Row<'_>| Ok([row.get(0)?, row.get(1)?]);
            statement.query_map([digest], labels)?.collect()
        })
        .map_err(map_sqlite)?;
    let classes = labels.iter().map(|of| {
        let class = (
            Sensitivity::from_stored(&of[0]),
            ProviderEgress::from_stored(&of[1]),
        );
        ([digest, &of[0], &of[1]], class)
    });
    // The key is given where the registry holds the row's commit as well: a row whose two copies differ, or whose commit
    // is missing, names nobody.
    let mut statement = tx
        .prepare_cached(concat!(
            "SELECT e.evidence_id,e.object_id,e.invalidated_commit_seq IS NULL,
                    iif(o.object_id IS NULL,NULL,c.operation_key)
             FROM evidence_meta e LEFT JOIN commit_log c ON c.commit_seq=e.created_commit_seq
             LEFT JOIN object_registry o ON o.object_id=e.object_id
                AND o.created_commit_seq=e.created_commit_seq
             WHERE e.artifact_digest=?1 AND (",
            labels!(),
            ")=(?2,?3)"
        ))
        .map_err(map_sqlite)?;
    let mut merged = class;
    for (of_class, stored) in classes.clone() {
        let folded = strictest(merged, stored);
        let mut rows = statement.query(of_class).map_err(map_sqlite)?;
        while folded != merged
            && let Some(row) = rows.next().map_err(map_sqlite)?
        {
            if is_own(row)? != Some(false) {
                merged = folded;
            }
        }
    }
    let mut looser: Vec<(String, bool, Class)> = Vec::new();
    for (of_class, class) in classes.filter(|_| found_in_stored_bytes.is_some()) {
        let found = found_in_stored_bytes == Some(true) && class.0 != Sensitivity::Secret;
        // A class that the fold does not cover is on no row of the holder's.
        if !found && (class == merged || strictest(class, merged) != merged) {
            continue;
        }
        let mut rows = statement.query(of_class).map_err(map_sqlite)?;
        while let Some(row) = rows.next().map_err(map_sqlite)? {
            let owed = if is_own(row)? == Some(true) {
                merged
            } else if found {
                (Sensitivity::Secret, class.1)
            } else {
                continue;
            };
            let object_id = row.get(1).map_err(map_sqlite)?;
            looser.push((object_id, row.get(2).map_err(map_sqlite)?, owed));
        }
    }
    looser.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(MergedClassification {
        sensitivity: merged.0,
        egress: merged.1,
        looser,
    })
}

/// `class` folded with every class that the project of the digest `project` has given the bytes of `digest`, by references
/// live and ended, and with those of the rows whose holder cannot be told. An axis that starts at its strictest reads no
/// row.
pub(crate) fn class_given_by(
    tx: &rusqlite::Transaction<'_>,
    project: &str,
    digest: &str,
    class: Class,
) -> Result<Class, KernelError> {
    // A scope can name what is no project's digest, which gives nothing.
    let Ok(project) = ProjectScope::new(project) else {
        return Ok(class);
    };
    let given = fold_classes(tx, digest, class, Some(&project), &Ahead::new(), None)?;
    Ok((given.sensitivity, given.egress))
}

// policy-digest:serving-end

/// Folds each row that a descriptor of this envelope names with its holder's other references to the bytes, once every
/// descriptor stands: until then the store reads no holder for the row, or another than it reads at the commit. No
/// ingest of its project has met a row that was retained alone in an earlier commit.
pub(crate) fn fold_described_evidence(
    envelope: &mut crate::Envelope<'_>,
) -> Result<(), KernelError> {
    for id in std::mem::take(&mut envelope.described_evidence) {
        let holder = match holder_in(envelope.tx, &id) {
            Err(KernelError::CorruptCanonicalRow) | Ok(None) => continue,
            Ok(Some(holder)) => ProjectScope::new(&holder)?,
            Err(error) => return Err(error),
        };
        let digest = "SELECT artifact_digest FROM evidence_meta WHERE evidence_id=?1";
        let digest: String = (envelope.tx)
            .query_row_cached(digest, [&id], |row| row.get(0))
            .map_err(map_sqlite)?;
        // The class that declares nothing of the bytes.
        let open = (Sensitivity::Normal, ProviderEgress::RemoteAllowed);
        fold_classes(
            envelope.tx,
            &digest,
            open,
            Some(&holder),
            &Ahead::new(),
            Some(false),
        )?
        .apply(envelope, &digest)?;
    }
    Ok(())
}

/// The digest of the evidence that the commit of `receipt` wrote and names as its result. An
/// operation of another kind can name evidence of an earlier commit, which proves no ingest.
fn committed_digest(
    connection: &Connection,
    receipt: &crate::CommitReceipt,
) -> Result<Option<String>, ArtifactError> {
    connection
        .query_row(
            "SELECT artifact_digest FROM evidence_meta
             WHERE evidence_id=?1 AND created_commit_seq=?2",
            params![receipt.result, receipt.commit_seq],
            |row| row.get(0),
        )
        .optional()
        .map_err(crate::map_sqlite_to_io)
        .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))
}

/// [`committed_digest`] of a row that a build before this one wrote: each row of this build carries
/// its scanner's revision in `detector_version`, which those builds left empty.
fn unmarked_digest(
    tx: &rusqlite::Transaction<'_>,
    receipt: &crate::CommitReceipt,
) -> Result<Option<String>, ArtifactError> {
    tx.query_row_cached(
        "SELECT artifact_digest FROM evidence_meta
         WHERE evidence_id=?1 AND created_commit_seq=?2 AND detector_version IS NULL",
        params![receipt.result, receipt.commit_seq],
        |row| row.get(0),
    )
    .optional()
    .map_err(|_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit))
}

/// Whether `intent` stands with a receipt whose own evidence had its address forgotten: no bytes are those it committed.
fn names_forgotten(
    tx: &rusqlite::Transaction<'_>,
    intent: &crate::CommitIntent,
) -> Result<bool, KernelError> {
    let Ok(intent) = PreparedIntent::new(intent.clone()) else {
        return Ok(false);
    };
    let receipt = match recorded_receipt(tx, &intent) {
        Ok(Some(receipt)) => receipt,
        Ok(None) | Err(KernelError::Conflict) => return Ok(false),
        Err(error) => return Err(error),
    };
    let stored = committed_digest(tx, &receipt).map_err(|_| KernelError::Io)?;
    Ok(stored.is_some_and(|digest| super::is_forgotten_address(&digest)))
}

/// A digest that is being reclaimed, or whose bytes were purged, takes no reference.
fn refuse_withdrawn(tx: &rusqlite::Transaction<'_>, digest: &str) -> Result<(), ArtifactError> {
    let failed = |_| ArtifactError::new(ArtifactErrorKind::ReferenceCommit);
    if artifact_is_reclaiming(tx, digest).map_err(failed)? {
        return Err(ArtifactError::for_digest(
            ArtifactErrorKind::ReclaimInProgress,
            digest,
        ));
    }
    if artifact_is_blocked(tx, digest).map_err(failed)? {
        return Err(ArtifactError::for_digest(
            ArtifactErrorKind::ReAdmissionBlocked,
            digest,
        ));
    }
    Ok(())
}

fn artifact_is_blocked(
    connection: &rusqlite::Transaction<'_>,
    digest: &str,
) -> Result<bool, KernelError> {
    connection
        .query_row_cached(
            "SELECT EXISTS(SELECT 1 FROM artifact_purge_tombstones WHERE artifact_digest=?1)
                    OR EXISTS(SELECT 1 FROM artifact_pending_unlinks WHERE artifact_digest=?1)",
            [digest],
            |row| row.get(0),
        )
        .map_err(crate::map_sqlite_to_io)
}

impl crate::Preview<'_> {
    /// `artifact_readmission_blocked` returns true exactly when a purge tombstone or pending unlink names `digest`.
    pub fn artifact_readmission_blocked(&self, digest: &str) -> Result<bool, KernelError> {
        artifact_is_blocked(self.envelope.tx, digest)
    }
}

pub(super) fn artifact_is_reclaiming(
    connection: &rusqlite::Connection,
    digest: &str,
) -> Result<bool, KernelError> {
    connection
        .query_row_cached(
            "SELECT EXISTS(SELECT 1 FROM artifact_ingestion_reservations
                           WHERE artifact_digest=?1 AND state='Reclaiming')",
            [digest],
            |row| row.get(0),
        )
        .map_err(|_| KernelError::Io)
}

/// Oversized or digest-mismatched content is store corruption whichever attempt wrote it.
/// A pre-existing object with the expected digest but different bytes is a digest collision.
fn verify_object(
    shard: &File,
    name: &str,
    prepared: &PreparedArtifact,
    published_new: bool,
) -> Result<(), ArtifactError> {
    let digest = prepared.digest.as_str();
    let object = open_regular_nofollow(shard, name)
        .map_err(|_| ArtifactError::for_digest(ArtifactErrorKind::MissingObject, digest))?;
    let Some(bytes) = read_capped(object)
        .map_err(|_| ArtifactError::for_digest(ArtifactErrorKind::MissingObject, digest))?
    else {
        return Err(ArtifactError::for_digest(
            ArtifactErrorKind::CorruptObject,
            digest,
        ));
    };
    if bytes == prepared.bytes {
        return Ok(());
    }
    let kind = if !published_new && format!("{:x}", Sha256::digest(&bytes)) == digest {
        ArtifactErrorKind::DigestCollision
    } else {
        ArtifactErrorKind::CorruptObject
    };
    Err(ArtifactError::for_digest(kind, digest))
}

fn stat_bytes(stat: &rfs::Stat) -> u64 {
    u64::try_from(stat.st_size).unwrap_or(0)
}

pub(super) fn is_dot_entry(name: &std::ffi::CStr) -> bool {
    matches!(name.to_bytes(), b"." | b"..")
}

pub(super) fn open_shard_nofollow(
    objects: &File,
    name: impl rustix::path::Arg,
) -> Result<File, StorageError> {
    rfs::openat(
        objects,
        name,
        OFlags::DIRECTORY | OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        rfs::Mode::empty(),
    )
    .map(File::from)
    .map_err(classify_open)
}

/// Sums regular-file sizes directly below `objects` and its shard directories.
///
/// Symlinks and other file types do not contribute. Entries removed during the
/// walk are skipped. The sum saturates at [`u64::MAX`]. `cancelled` is polled
/// before every entry at both levels; a true result returns `None`.
pub(super) fn regular_file_bytes(
    objects: &File,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<u64>, StorageError> {
    let Some((mut bytes, shards)) = top_level_entries(objects, cancelled)? else {
        return Ok(None);
    };
    let mut shard_buffer = Vec::with_capacity(WALK_BUFFER_BYTES);
    for shard in &shards {
        let Some(shard_bytes) = shard_bytes(objects, shard, &mut shard_buffer, cancelled)? else {
            return Ok(None);
        };
        bytes = bytes.saturating_add(shard_bytes);
    }
    Ok(Some(bytes))
}

/// [`regular_file_bytes`] without cancellation, with the shard directories
/// divided among up to [`MAX_WALK_WORKERS`] threads.
///
/// Each object costs one `statat`, whose latency is a metadata lookup when the
/// inode is cached and a device read when it is not; the workers overlap those
/// latencies. The worker count is sized for reads in flight: a walk of an
/// uncached tree waits on the device, and workers beyond the processor count
/// keep more reads queued. A failure that latches the store outranks an
/// exhaustion and a refused descriptor, which do not.
pub(super) fn regular_file_bytes_concurrently(objects: &File) -> Result<u64, StorageError> {
    match regular_file_bytes_on_workers(objects) {
        Err(StorageError::NoDescriptor(_)) => regular_file_bytes(objects, &|| false)
            .map(|bytes| bytes.expect("an uncancellable walk completes")),
        walked => walked,
    }
}

fn regular_file_bytes_on_workers(objects: &File) -> Result<u64, StorageError> {
    let (mut bytes, shards) =
        top_level_entries(objects, &|| false)?.expect("an uncancellable walk completes");
    let next_shard = std::sync::atomic::AtomicUsize::new(0);
    let walk_shards = || -> Result<u64, StorageError> {
        let mut buffer = Vec::with_capacity(WALK_BUFFER_BYTES);
        let mut bytes = 0_u64;
        while let Some(shard) =
            shards.get(next_shard.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
        {
            let shard_bytes = shard_bytes(objects, shard, &mut buffer, &|| false)?
                .expect("an uncancellable walk completes");
            bytes = bytes.saturating_add(shard_bytes);
        }
        Ok(bytes)
    };
    let workers = MAX_WALK_WORKERS
        .min(shards.len())
        .min(descriptor_budget_workers());
    let results = std::thread::scope(|scope| {
        // A helper whose thread cannot be created leaves its shards to the others.
        let helpers: Vec<_> = (1..workers)
            .filter_map(|_| {
                std::thread::Builder::new()
                    .spawn_scoped(scope, walk_shards)
                    .ok()
            })
            .collect();
        let mut results = vec![walk_shards()];
        results.extend(helpers.into_iter().map(|helper| {
            helper
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        }));
        results
    });
    let mut exhausted = None;
    for result in results {
        match result {
            Ok(shard_bytes) => bytes = bytes.saturating_add(shard_bytes),
            Err(error @ StorageError::Other(_)) => return Err(error),
            Err(error) => exhausted = exhausted.or(Some(error)),
        }
    }
    exhausted.map_or(Ok(bytes), Err)
}

/// The regular-file bytes directly below `objects` and the names of its shard
/// directories, polling `cancelled` before every entry; `None` once it returns
/// true.
fn top_level_entries(
    objects: &File,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<(u64, Vec<std::ffi::CString>)>, StorageError> {
    let mut bytes = 0_u64;
    let mut shards = Vec::new();
    let mut top_buffer = Vec::with_capacity(WALK_BUFFER_BYTES);
    // Reading a directory advances its descriptor's offset, so the walk reads a
    // descriptor of its own and concurrent walks of `objects` stay independent.
    let top = open_shard_nofollow(objects, c".")?;
    let mut entries = rfs::RawDir::new(&top, top_buffer.spare_capacity_mut());
    while let Some(entry) = next_dir_entry(&mut entries)? {
        if cancelled() {
            return Ok(None);
        }
        let name = entry.file_name();
        if is_dot_entry(name) {
            continue;
        }
        match entry.file_type() {
            rfs::FileType::Directory => {}
            rfs::FileType::RegularFile | rfs::FileType::Unknown => {
                // Reclamation can unlink an entry between the directory read and this stat.
                let stat = match rfs::statat(objects, name, AtFlags::SYMLINK_NOFOLLOW) {
                    Ok(stat) => stat,
                    Err(rustix::io::Errno::NOENT) => continue,
                    Err(error) => return Err(classify_errno(error)),
                };
                let kind = rfs::FileType::from_raw_mode(stat.st_mode);
                if kind.is_file() {
                    bytes = bytes.saturating_add(stat_bytes(&stat));
                    continue;
                }
                if !kind.is_dir() {
                    continue;
                }
            }
            _ => continue,
        }
        shards.push(name.to_owned());
    }
    Ok(Some((bytes, shards)))
}

/// Sums regular-file sizes in the shard `name` below `objects`, polling
/// `cancelled` before every entry; `None` once it returns true. A shard removed
/// before it opens holds zero bytes.
fn shard_bytes(
    objects: &File,
    name: &std::ffi::CStr,
    buffer: &mut Vec<u8>,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<u64>, StorageError> {
    let shard = match open_shard_nofollow(objects, name) {
        Ok(shard) => shard,
        Err(StorageError::Other(source)) if source.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Some(0));
        }
        Err(error) => return Err(error),
    };
    let mut bytes = 0_u64;
    let mut entries = rfs::RawDir::new(&shard, buffer.spare_capacity_mut());
    while let Some(entry) = next_dir_entry(&mut entries)? {
        if cancelled() {
            return Ok(None);
        }
        let name = entry.file_name();
        if is_dot_entry(name)
            || !matches!(
                entry.file_type(),
                rfs::FileType::RegularFile | rfs::FileType::Unknown
            )
        {
            continue;
        }
        let stat = match rfs::statat(&shard, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) => stat,
            Err(rustix::io::Errno::NOENT) => continue,
            Err(error) => return Err(classify_errno(error)),
        };
        if rfs::FileType::from_raw_mode(stat.st_mode).is_file() {
            bytes = bytes.saturating_add(stat_bytes(&stat));
        }
    }
    Ok(Some(bytes))
}

/// Threads the uncancellable census walks on at most, the caller included.
const MAX_WALK_WORKERS: usize = 64;

const DESCRIPTORS_PER_WALK_WORKER: u64 = 16;

fn descriptor_budget_workers() -> usize {
    rustix::process::getrlimit(rustix::process::Resource::Nofile)
        .current
        .map_or(MAX_WALK_WORKERS, |soft| {
            usize::try_from(soft / DESCRIPTORS_PER_WALK_WORKER)
                .unwrap_or(MAX_WALK_WORKERS)
                .max(1)
        })
}

const WALK_BUFFER_BYTES: usize = 16 * 1024;

/// `next_dir_entry` treats `ENOENT` from a removed directory as end-of-directory.
fn next_dir_entry<'dir>(
    directory: &'dir mut rfs::RawDir<'_, &File>,
) -> Result<Option<rfs::RawDirEntry<'dir>>, StorageError> {
    match directory.next() {
        None | Some(Err(rustix::io::Errno::NOENT)) => Ok(None),
        Some(Ok(entry)) => Ok(Some(entry)),
        Some(Err(error)) => Err(classify_errno(error)),
    }
}

fn object_is_present(objects: &File, digest: &str) -> bool {
    let Ok(shard) = open_shard_nofollow(objects, &digest[..2]) else {
        return false;
    };
    rfs::statat(&shard, &digest[2..], AtFlags::SYMLINK_NOFOLLOW)
        .is_ok_and(|stat| rfs::FileType::from_raw_mode(stat.st_mode).is_file())
}

/// Whether `evidence_meta.redaction_metadata`, as written by
/// [`detection_metadata`], records no detection: the retained bytes are the
/// payload the producer handed over, not a rewrite of it.
pub(crate) fn is_exact_retention(redaction_metadata: &[u8]) -> bool {
    serde_json::from_slice::<Vec<serde::de::IgnoredAny>>(redaction_metadata)
        .is_ok_and(|detections| detections.is_empty())
}

fn detection_metadata(detections: &[Detection]) -> Result<Vec<u8>, ArtifactError> {
    #[derive(Serialize)]
    struct Metadata<'a> {
        detector_id: &'a str,
        secret_type: &'a str,
        utf8_offset: usize,
        utf8_length: usize,
    }
    serde_json::to_vec(
        &detections
            .iter()
            .map(|detection| Metadata {
                detector_id: detection.detector_id,
                secret_type: &detection.secret_type,
                utf8_offset: detection.offset,
                utf8_length: detection.length,
            })
            .collect::<Vec<_>>(),
    )
    .map_err(|_| ArtifactError::new(ArtifactErrorKind::InvalidInput))
}

#[cfg(feature = "test-support")]
fn injected_storage_error() -> StorageError {
    classify_io(std::io::Error::from_raw_os_error(
        rustix::io::Errno::IO.raw_os_error(),
    ))
}

#[cfg(not(feature = "test-support"))]
fn injected_storage_error() -> StorageError {
    unreachable!("fault injection requires the test-support feature")
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// The engine's word for a full device is exhausted storage under every limit; a failed write is while the log
    /// stands at or past the limit, and a failed sync of that log is not, nor is a write beside a log of unknown length.
    #[test]
    fn a_full_device_and_a_write_at_the_file_size_limit_exhaust_storage() {
        for (code, file_size_limit, log_bytes, exhausted) in [
            (ffi::SQLITE_FULL, None, None, true),
            (ffi::SQLITE_IOERR_WRITE, Some(4_096), Some(4_096), true),
            (ffi::SQLITE_IOERR_WRITE, Some(4_096), Some(4_097), true),
            (ffi::SQLITE_IOERR_WRITE, Some(4_096), Some(4_095), false),
            (ffi::SQLITE_IOERR_WRITE, Some(0), None, false),
            (ffi::SQLITE_IOERR_WRITE, None, Some(4_096), false),
            (ffi::SQLITE_IOERR_FSYNC, Some(4_096), Some(4_096), false),
        ] {
            let refused = Noted {
                error: ffi::Error::new(code),
                file_size_limit,
            };
            assert_eq!(
                exhausts_storage(refused, log_bytes),
                exhausted,
                "code {code}, limit {file_size_limit:?}, log {log_bytes:?}"
            );
        }
    }

    /// [`request`] that is stricter than the reference which stands, so that its fold writes.
    fn stricter(key: &str) -> ArtifactIngestRequest {
        ArtifactIngestRequest {
            provider_egress: ProviderEgress::LocalOnly,
            ..request(key)
        }
    }

    pub(in crate::cas) fn request(key: &str) -> ArtifactIngestRequest {
        ArtifactIngestRequest {
            intent: intent(key),
            payload: b"stored twice".to_vec(),
            evidence_id: format!("evidence-{key}"),
            object_id: format!("object-{key}"),
            object_kind: "evidence".to_string(),
            domain_id: "domain".to_string(),
            source_kind: "fixture".to_string(),
            source_id: key.to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: None,
        }
    }

    pub(in crate::cas) fn intent(key: &str) -> crate::CommitIntent {
        crate::CommitIntent {
            producer: "test".to_string(),
            operation_key: key.to_string(),
            request_digest: format!("{:x}", Sha256::digest(key)),
            actor: "test".to_string(),
            cause: "proof".to_string(),
        }
    }

    /// A store that holds one reference, to the bytes of every [`request`].
    pub(in crate::cas) fn store_of_one_reference() -> (tempfile::TempDir, KernelStore) {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        store
            .commit(intent("domain"), |envelope| {
                envelope.insert_domain(crate::DomainSpec {
                    domain_id: "domain".to_string(),
                    object_id: "domain-object".to_string(),
                    name: "domain".to_string(),
                    source_kind: "fixture".to_string(),
                    source_id: "domain".to_string(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?;
                Ok(String::new())
            })
            .unwrap();
        store.ingest_artifact(request("first")).unwrap();
        (directory, store)
    }

    const RESERVE: &str = "INSERT ON main.artifact_ingestion_reservations";
    const CLASSIFY: &str = "UPDATE ON main.evidence_meta";
    const REMOVE: &str = "DELETE ON main.artifact_ingestion_reservations";
    /// The delete in the transaction of the reference alone, where the evidence row of new bytes stands.
    const REMOVE_IN_REFERENCE: &str = "DELETE ON main.artifact_ingestion_reservations
        WHEN EXISTS(SELECT 1 FROM main.evidence_meta WHERE artifact_digest=OLD.artifact_digest)";

    /// Has every later `statement` of the store's present writer answer the engine's `code`, in place of an earlier
    /// statement's.
    fn refuse_statement(store: &KernelStore, statement: &str, code: std::ffi::c_int) {
        let writer = store.lock_writer().unwrap();
        let flags = rusqlite::functions::FunctionFlags::SQLITE_UTF8;
        writer
            .create_scalar_function("refused", 0, flags, move |_| {
                let error = ffi::Error::new(code);
                Err::<i64, _>(rusqlite::Error::SqliteFailure(error, None))
            })
            .unwrap();
        let trigger = format!(
            "DROP TRIGGER IF EXISTS temp.refused;
             CREATE TEMP TRIGGER refused BEFORE {statement} BEGIN SELECT refused(); END"
        );
        writer.execute_batch(&trigger).unwrap();
    }

    /// An engine error met by a statement ahead of the commit has the class it has at the commit, at each write of the
    /// reservation and of the reference that has no other test, and at the removal that the refused removal owes the
    /// next ingest: a full device is exhausted storage, and a failed write under no file-size limit is not. A trigger
    /// on the store's own writer stands for the device. The reference's two set the health member, and the
    /// reservation's, which is no intent commit, does not. A statement that drops its error answers `ReferenceCommit`
    /// for the full device, and a rule that counts every storage error `StorageExhausted` for the failed write. The
    /// count of refused intent commits shows that the second ingest behind a refused removal ends at that removal.
    #[test]
    fn a_statement_of_the_ingest_keeps_the_class_of_the_engines_error() {
        use crate::commit_refusal::StorageRefusal::{IoError, NoSpace};
        let full = (
            ffi::SQLITE_FULL,
            ArtifactErrorKind::StorageExhausted,
            NoSpace,
        );
        let failed = (
            ffi::SQLITE_IOERR_WRITE,
            ArtifactErrorKind::ReferenceCommit,
            IoError,
        );
        for (code, kind, cause) in [full, failed] {
            for (statement, met) in [
                (RESERVE, [None, None]),
                (CLASSIFY, [Some((cause, 1)), Some((cause, 2))]),
                (REMOVE, [Some((cause, 1)), Some((cause, 1))]),
            ] {
                let (_root, store) = store_of_one_reference();
                refuse_statement(&store, statement, code);
                // No row is looser than an equal class, so the fold writes nothing.
                if statement == CLASSIFY {
                    store.ingest_artifact(request("equal")).unwrap();
                }
                for (key, met) in ["second", "third"].into_iter().zip(met) {
                    let refused = store.ingest_artifact(stricter(key)).unwrap_err();
                    assert_eq!(refused.kind(), kind, "{statement}, {code}, {key}");
                    let run = store.refused_commits().map(|run| (run.cause, run.count));
                    assert_eq!(run, met, "{statement}, {code}, {key}");
                }
            }
        }
    }

    /// A corrupt page marks the store's writer where an ingest meets it at its reservation's insert, at the removal that
    /// an earlier ingest left owed, or at a write statement of its reference: the classification's update, and the
    /// delete of its own reservation, there with new bytes and in the reference's transaction alone, since the delete of
    /// the release behind it marks the writer too. A writer not replaced
    /// before is replaced at the next hand-out, and the same ingest is stored on the new one with no reservation left
    /// and none owed. A mapping that drops the mark at one of the four keeps the connection that holds the page in
    /// service, and a removal that keeps its debt behind its commit leaves one owed. The page is no storage refusal: it
    /// leaves the health member as it stood, which a mapping that notes it as a failed write changes.
    #[test]
    fn a_corrupt_page_at_a_reservation_or_its_removal_replaces_the_writer() {
        for (statement, owed, payload) in [
            (RESERVE, false, "stored twice"),
            (REMOVE, true, "stored twice"),
            (CLASSIFY, false, "stored twice"),
            (REMOVE_IN_REFERENCE, false, "new bytes"),
        ] {
            let case = format!("{statement}, owed {owed}, {payload}");
            let (_root, store) = store_of_one_reference();
            if owed {
                refuse_statement(&store, REMOVE, ffi::SQLITE_FULL);
                store.ingest_artifact(request("owed")).unwrap_err();
                assert_eq!(store.owed_reservations().len(), 1);
            }
            let second = || ArtifactIngestRequest {
                payload: payload.as_bytes().to_vec(),
                ..stricter("second")
            };
            let run = || store.refused_commits().map(|run| (run.cause, run.count));
            refuse_statement(&store, statement, ffi::SQLITE_CORRUPT);
            assert_eq!(store.writer_replacements_for_test(), (0, 0));
            let stood = run();
            let refused = store.ingest_artifact(second()).unwrap_err();
            assert_eq!(refused.kind(), ArtifactErrorKind::ReferenceCommit);
            assert_eq!(run(), stood, "{case}");
            store.ingest_artifact(second()).unwrap();
            assert_eq!(store.writer_replacements_for_test(), (1, 1), "{case}");
            assert!(store.owed_reservations().is_empty(), "{case}");
            let left = "SELECT COUNT(*) FROM artifact_ingestion_reservations";
            let writer = store.lock_writer().unwrap();
            let left = writer.query_row(left, [], |row| row.get(0));
            assert_eq!(left, Ok(0), "{case}");
        }
    }

    /// A cleanup of new bytes that cannot start its transaction, here behind another connection's write lock, owes its
    /// reservation as one whose commit is refused does, and the next ingest removes it. A cleanup that owes behind the
    /// start of its transaction leaves the row to its lease.
    #[test]
    fn a_cleanup_that_cannot_start_its_transaction_owes_its_reservation() {
        let (root, store) = store_of_one_reference();
        let no_wait = std::time::Duration::ZERO;
        store.lock_writer().unwrap().busy_timeout(no_wait).unwrap();
        let beside = Connection::open(root.path().join("kernel.sqlite")).unwrap();
        let new = ArtifactIngestRequest {
            payload: b"new bytes".to_vec(),
            ..request("second")
        };
        let refused = store.ingest_artifact_with_protocol_hook_for_test(new, None, |at| {
            if at == ArtifactIngestHook::AfterPublish {
                beside.execute_batch("BEGIN IMMEDIATE").unwrap();
            }
        });
        let kind = refused.unwrap_err().kind();
        assert_eq!(kind, ArtifactErrorKind::ReferenceCommit);
        assert_eq!(store.owed_reservations().len(), 1);
        beside.execute_batch("ROLLBACK").unwrap();
        store.ingest_artifact(request("third")).unwrap();
        let left = "SELECT COUNT(*) FROM artifact_ingestion_reservations";
        assert_eq!(beside.query_row(left, [], |row| row.get(0)), Ok(0));
    }

    /// A replayed ingest that tightens the classification, and whose commit of it meets a failed write under no
    /// file-size limit, is not sent again. A replay that answers exhausted storage for every refused classification
    /// commit fails here.
    #[test]
    fn a_replays_classification_commit_refused_for_a_failed_write_is_not_retriable() {
        let (_root, store) = store_of_one_reference();
        refuse_statement(&store, CLASSIFY, ffi::SQLITE_IOERR_WRITE);
        let tighter = ArtifactIngestRequest {
            asserted_sensitivity: Sensitivity::Secret,
            ..request("first")
        };
        let refused = store.ingest_artifact(tighter).unwrap_err();
        assert_eq!(refused.kind(), ArtifactErrorKind::ReferenceCommit);
        assert!(!refused.is_retriable());
    }

    /// A refused batch owes each of its reservations once, though it owes them from their commit on and each cleanup
    /// owes its own again: a list that takes an id twice has the next artifact write delete each row twice.
    #[test]
    fn a_refused_batch_owes_each_reservation_once() {
        let (_root, store) = store_of_one_reference();
        refuse_statement(&store, REMOVE, ffi::SQLITE_FULL);
        let requests = vec![request("one"), request("two")];
        let batch = store
            .ingest_exact_artifacts_with(intent("batch"), requests, None, |_, _| Ok(String::new()));
        assert_eq!(batch.map(drop), Err(KernelError::Io));
        assert_eq!(store.owed_reservations().len(), 2);
    }

    /// The log's length is known for a regular file at its name alone: with a file-size limit of nothing, a failed
    /// write beside no entry, a link to the log or a directory is a failed commit. A lookup that follows the link,
    /// takes any entry, or reads a missing one as empty counts it as exhausted storage.
    #[test]
    fn a_log_that_is_no_regular_file_has_no_known_length() {
        let (root, store) = store_of_one_reference();
        let kind = || {
            store.refused_commit_kind(Some(Noted {
                error: ffi::Error::new(ffi::SQLITE_IOERR_WRITE),
                file_size_limit: Some(0),
            }))
        };
        let log = root.path().join("kernel.sqlite-wal");
        let kept = root.path().join("kept");
        assert_eq!(kind(), ArtifactErrorKind::StorageExhausted);
        std::fs::rename(&log, &kept).unwrap();
        assert_eq!(kind(), ArtifactErrorKind::ReferenceCommit, "no entry");
        std::os::unix::fs::symlink(&kept, &log).unwrap();
        assert_eq!(kind(), ArtifactErrorKind::ReferenceCommit, "a link");
        std::fs::remove_file(&log).unwrap();
        std::fs::create_dir(&log).unwrap();
        assert_eq!(kind(), ArtifactErrorKind::ReferenceCommit, "a directory");
        std::fs::remove_dir(&log).unwrap();
        std::fs::rename(&kept, &log).unwrap();
    }

    #[test]
    fn exact_retention_is_the_metadata_written_for_no_detections() {
        assert!(is_exact_retention(&detection_metadata(&[]).unwrap()));
        let detection = Detection {
            detector_id: "test",
            secret_type: "token".to_string(),
            offset: 0,
            length: 4,
        };
        assert!(!is_exact_retention(
            &detection_metadata(&[detection]).unwrap()
        ));
        assert!(!is_exact_retention(b""));
        assert!(!is_exact_retention(b"{}"));
    }
}

#[cfg(test)]
mod verify_object_tests {
    use std::fs::{self, File};
    use std::os::unix::fs::PermissionsExt;

    use sha2::{Digest, Sha256};

    use super::{PreparedArtifact, verify_object};
    use crate::cas::{
        ArtifactErrorKind, ArtifactIngestRequest, MAX_PAYLOAD_BYTES, PayloadFidelity,
    };
    use crate::{CommitIntent, ProviderEgress, Sensitivity};

    fn prepared(payload: &[u8]) -> PreparedArtifact {
        let request = ArtifactIngestRequest {
            intent: CommitIntent {
                producer: "verify-object-test".to_string(),
                operation_key: "verify".to_string(),
                request_digest: format!("{:x}", Sha256::digest(payload)),
                actor: "test".to_string(),
                cause: "proof".to_string(),
            },
            payload: payload.to_vec(),
            evidence_id: "evidence".to_string(),
            object_id: "object".to_string(),
            object_kind: "evidence".to_string(),
            domain_id: "domain".to_string(),
            source_kind: "tool_output".to_string(),
            source_id: "native/verify".to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: None,
        };
        PreparedArtifact::new(request, None, PayloadFidelity::Exact).unwrap()
    }

    /// A shard holding one object that `open_regular_nofollow` accepts.
    fn shard_with(name: &str, stored: &[u8]) -> (tempfile::TempDir, File) {
        let shard = tempfile::tempdir().unwrap();
        fs::set_permissions(shard.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let path = shard.path().join(name);
        fs::write(&path, stored).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        let directory = File::open(shard.path()).unwrap();
        (shard, directory)
    }

    fn kind(
        prepared: &PreparedArtifact,
        stored: &[u8],
        published_new: bool,
    ) -> Option<ArtifactErrorKind> {
        let name = prepared.digest[2..].to_string();
        let (_shard, directory) = shard_with(&name, stored);
        verify_object(&directory, &name, prepared, published_new)
            .err()
            .map(|error| error.kind())
    }

    #[test]
    fn identical_bytes_verify_on_both_publication_outcomes() {
        let prepared = prepared(b"offered");
        assert_eq!(kind(&prepared, b"offered", true), None);
        assert_eq!(kind(&prepared, b"offered", false), None);
    }

    /// Bytes this attempt published are torn; a pre-existing object that
    /// does not hash to the digest is bit rot. Both are corruption.
    #[test]
    fn differing_bytes_are_corruption_on_both_publication_outcomes() {
        let prepared = prepared(b"offered");
        let cases = [(b"torn".as_slice(), true), (b"bit rot".as_slice(), false)];
        for (stored, published_new) in cases {
            assert_eq!(
                kind(&prepared, stored, published_new),
                Some(ArtifactErrorKind::CorruptObject),
                "stored={stored:?}, published_new={published_new}"
            );
        }
    }

    #[test]
    fn an_oversized_object_is_corruption_on_both_publication_outcomes() {
        let prepared = prepared(b"offered");
        let oversized = vec![b'z'; MAX_PAYLOAD_BYTES + 1];
        assert_eq!(
            kind(&prepared, &oversized, true),
            Some(ArtifactErrorKind::CorruptObject)
        );
        assert_eq!(
            kind(&prepared, &oversized, false),
            Some(ArtifactErrorKind::CorruptObject)
        );
    }

    /// No two byte strings with the same SHA-256 are known, so the collision is
    /// staged by naming the prepared payload with the digest of the stored bytes.
    #[test]
    fn a_pre_existing_object_that_hashes_to_the_digest_yet_differs_is_a_collision() {
        let stored = b"stored under the offered digest";
        let mut prepared = prepared(b"offered");
        prepared.digest = format!("{:x}", Sha256::digest(stored));
        assert_eq!(
            kind(&prepared, stored, false),
            Some(ArtifactErrorKind::DigestCollision)
        );
        // Bytes this attempt wrote never collide with themselves, so the same
        // mismatch after a fresh publication is corruption of what was written.
        assert_eq!(
            kind(&prepared, stored, true),
            Some(ArtifactErrorKind::CorruptObject)
        );
    }
}
