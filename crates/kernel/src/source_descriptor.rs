//! A source descriptor is the canonical record that says "this occurrence
//! exists at this revision and its exact bytes are this artifact". It is an
//! observation whose lineage is the occurrence's class, native identity,
//! representation, and span, whose revision is the source revision, and whose
//! evidence is the exact-retained artifact. Publishing a newer revision
//! invalidates the predecessor in the same commit, so readers never see two
//! live revisions of one lineage or a gap between them.

use std::collections::HashSet;

use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};

use super::KernelStore;
use super::envelope::{Envelope, Sensitivity};
use super::evidence_holder::holds;
use super::redaction::{identity, redact};
use super::slice::{EVIDENCE_CITED_SQL, EvidenceStanding, ObservationPayload, ObservationSpec};
use super::source_hold::{Descriptors, descriptor_rows_sql};
use super::source_identity::{
    self, EncodedOccurrence, Occurrence, OccurrenceClass, OccurrenceRefusal, encode,
    encode_preserving_span, payload_id, select, well_formed_value,
};
use super::{
    CachedSql, KernelError, ProjectScope,
    cas::{ExactEvidence, MAX_TEXT_FIELD_BYTES, exact_evidence, is_artifact_digest},
    map_sqlite,
};

/// The observation kind every descriptor row carries.
pub const SOURCE_DESCRIPTOR_KIND: &str = "source_descriptor";
/// Version of the JSON detail a descriptor row stores.
pub const SOURCE_DESCRIPTOR_DETAIL_VERSION: u32 = 1;
/// Descriptors one commit may publish, so a batch's verification and row
/// writes stay bounded under the single writer.
pub const MAX_DESCRIPTORS_PER_COMMIT: usize = 1024;

pub(crate) const OCCURRENCE_ID_PREFIX: &str = "srcocc:";
const DESCRIPTOR_OBJECT_ID_PREFIX: &str = "srcdesc:";

/// Git policy versions identify the permitted refs and traversal boundary without changing occurrence identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SourceDescriptorPolicy {
    Native,
    Git { version: String },
}

impl SourceDescriptorPolicy {
    pub(crate) fn validate_for(&self, class: OccurrenceClass) -> Result<(), SourceDescriptorError> {
        match (self, class) {
            (Self::Git { version }, OccurrenceClass::GitCommits)
                if well_formed_value(version) && identity(version).is_ok() =>
            {
                Ok(())
            }
            (Self::Native, class) if class != OccurrenceClass::GitCommits => Ok(()),
            _ => Err(SourceDescriptorError::SourcePolicyRefused),
        }
    }
}

/// What a producer asks the kernel to publish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceDescriptorRequest<'a> {
    pub occurrence: Occurrence<'a>,
    pub source_policy: SourceDescriptorPolicy,
    /// Domain the descriptor row belongs to. A lineage lives in one domain;
    /// a later revision from another domain is refused.
    pub domain_id: &'a str,
    /// Project scope the row serves under; `None` publishes an unscoped row
    /// that no project route serves.
    pub scope_id: Option<&'a str>,
    /// The exact-retained artifact carrying the whole buffer the span selects from.
    pub evidence_id: &'a str,
    /// The digest of the whole buffer; must match the artifact the evidence cites.
    pub artifact_digest: &'a str,
    /// The whole buffer, so the span can be checked against the bytes it
    /// selects from. Every request's buffer must hash to `artifact_digest`.
    pub buffer: &'a str,
    pub sensitivity: Sensitivity,
    pub observed_at: i64,
    /// The highest revision the caller observed in this lineage, retired rows included; `None` when it observed no revision. A `repository_documents` publication commits only while the lineage's historical head still equals it, and its revision starts at 1 and exceeds that head. The producer keeps revisions contiguous by proposing the head plus one. Every other class passes `None`; a value is invalid input.
    pub expected_head: Option<i64>,
    /// How the tool call behind a `raw_tool_spans` occurrence settled ([`check_outcome`]). Only that class carries one; it is stored on the descriptor beside the identity, so equal bytes from calls that settled differently are two descriptors citing one artifact. The producer decides whether a tool descriptor carries a record: rows published before the record existed carry none.
    pub outcome: Option<&'a ToolOutcome>,
}

/// Version of the [`ToolOutcome`] record a tool descriptor stores. The record decodes strictly inside the descriptor detail, so a new record version is a new [`SOURCE_DESCRIPTOR_DETAIL_VERSION`].
pub const TOOL_OUTCOME_VERSION: u32 = 1;

/// How a tool call settled, as its harness reported it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolStatus {
    Completed,
    Error,
}

impl ToolStatus {
    /// The status as the record and the summarizer's digest spell it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Error => "error",
        }
    }
}

/// The execution-outcome record of one tool occurrence: what the harness reported about the call, never inferred. `truncated`, `exit_code`, and `exception_ref` are present only when the harness reported them; an absent value is unknown, never a default. The stored JSON is at most [`MAX_TEXT_FIELD_BYTES`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolOutcome {
    pub version: u32,
    pub status: ToolStatus,
    pub tool_name: String,
    /// The UTF-8 byte length of the occurrence's selected bytes.
    pub byte_length: u64,
    /// Whether the harness truncated the output it returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i64>,
    /// The name the harness gave the exception that ended the assistant turn holding the call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exception_ref: Option<String>,
}

impl ToolOutcome {
    /// The record's stored JSON bytes, the bytes a request digest binds.
    pub fn encode(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("a tool outcome serializes")
    }

    /// Checks the record against the occurrence it describes: the current version, a status that agrees with `representation` (`error` exactly for `tool_error`), a tool name and exception name that are well-formed identity values the redactor leaves unchanged, a byte length equal to `selected_len`, and stored JSON of at most [`MAX_TEXT_FIELD_BYTES`].
    fn validate(&self, representation: &str, selected_len: usize) -> bool {
        let name_ok = |name: &str| well_formed_value(name) && identity(name).is_ok();
        self.version == TOOL_OUTCOME_VERSION
            && (self.status == ToolStatus::Error) == (representation == "tool_error")
            && name_ok(&self.tool_name)
            && self.exception_ref.as_deref().is_none_or(name_ok)
            && u64::try_from(selected_len).is_ok_and(|len| len == self.byte_length)
            && self.encode().len() <= MAX_TEXT_FIELD_BYTES
    }
}

/// Judges the outcome record a descriptor of `class` and `representation` would carry over `selected_len` selected bytes: only a `raw_tool_spans` occurrence carries one, and it must describe that occurrence ([`ToolOutcome`]). The descriptor commit applies this check, and a producer applies it before retaining any byte.
///
/// # Errors
///
/// Returns [`SourceDescriptorError::OutcomeRefused`] for a record on another class or one that fails its checks.
pub fn check_outcome(
    outcome: Option<&ToolOutcome>,
    class: OccurrenceClass,
    representation: &str,
    selected_len: usize,
) -> Result<(), SourceDescriptorError> {
    match outcome {
        Some(outcome)
            if class != OccurrenceClass::RawToolSpans
                || !outcome.validate(representation, selected_len) =>
        {
            Err(SourceDescriptorError::OutcomeRefused)
        }
        _ => Ok(()),
    }
}

pub(crate) fn stored_outcome_ok(
    detail: &SourceDescriptorDetail,
    class: OccurrenceClass,
    byte_length: u64,
) -> bool {
    let selected = match detail.span {
        None => byte_length,
        Some((start, end)) => end.saturating_sub(start),
    };
    usize::try_from(selected).is_ok_and(|selected| {
        check_outcome(
            detail.outcome.as_ref(),
            class,
            &detail.representation,
            selected,
        )
        .is_ok()
    })
}

/// Descriptor rows store versioned metadata and encoded identity tuples, not payload text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceDescriptorDetail {
    pub descriptor_version: u32,
    pub source_policy: SourceDescriptorPolicy,
    pub class: String,
    /// Identity fields in tuple order.
    pub identity: Vec<(String, String)>,
    pub revision: String,
    pub representation: String,
    pub span: Option<(u64, u64)>,
    pub occurrence_id: String,
    /// Encoded identity bytes support collision checks without trusting the digest.
    pub occurrence_tuple: Vec<u8>,
    pub lineage_id: String,
    pub payload_id: String,
    pub artifact_digest: String,
    pub evidence_id: String,
    /// The execution-outcome record of a `raw_tool_spans` descriptor that carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<ToolOutcome>,
}

/// What one publication did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceDescriptorOutcome {
    pub object_id: String,
    pub occurrence_id: String,
    pub lineage_id: String,
    pub payload_id: String,
    /// The predecessor invalidated in the same commit, when the lineage had a
    /// live revision.
    pub replaced_object_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SourceDescriptorError {
    #[error("source occurrence refused: {}", .0.name())]
    Occurrence(OccurrenceRefusal),
    #[error("descriptor evidence is not a live artifact")]
    EvidenceMissing,
    #[error("descriptor artifact digest does not match the evidence")]
    ArtifactMismatch,
    #[error("descriptor evidence was not retained exactly")]
    EvidenceNotExact,
    #[error("descriptor buffer does not hash to the artifact digest")]
    BufferMismatch,
    #[error("descriptor detail holds text the redactor would rewrite")]
    ContentRefused,
    #[error("descriptor revision does not advance its lineage")]
    RevisionNotAdvanced,
    /// The lineage's historical head differs from the head the caller expected. The caller reads the head again ([`KernelStore::source_lineage_head`]) before proposing another revision.
    #[error("descriptor lineage head differs from the expected head")]
    HeadMismatch,
    #[error("descriptor lineage is owned by another domain")]
    DomainMismatch,
    #[error("descriptor lineage id names a different stored tuple")]
    LineageCollision,
    #[error("descriptor occurrence id names a different stored tuple")]
    OccurrenceCollision,
    #[error("descriptor lineage is published twice in one commit")]
    DuplicateLineage,
    #[error("descriptor source policy is missing or invalid")]
    SourcePolicyRefused,
    #[error("descriptor batch exceeds the per-commit bound")]
    BatchTooLarge,
    /// The execution-outcome record is malformed, describes other bytes, exceeds [`MAX_TEXT_FIELD_BYTES`], or rides a class other than `raw_tool_spans`.
    #[error("descriptor outcome record is refused")]
    OutcomeRefused,
    #[error(transparent)]
    Kernel(#[from] KernelError),
}

impl From<OccurrenceRefusal> for SourceDescriptorError {
    fn from(refusal: OccurrenceRefusal) -> Self {
        Self::Occurrence(refusal)
    }
}

impl SourceDescriptorError {
    /// The error the envelope records for this refusal: a kernel failure keeps
    /// its own kind, and every descriptor refusal is invalid input to the commit.
    fn poison(&self) -> KernelError {
        match self {
            Self::Kernel(error) => *error,
            _ => KernelError::InvalidInput,
        }
    }
}

/// The registry `object_id` of a descriptor row: lineage plus revision, so
/// each revision is its own object and succession has a predecessor to name.
pub fn descriptor_object_id(lineage_id: &str, revision: &str) -> String {
    format!("{DESCRIPTOR_OBJECT_ID_PREFIX}{lineage_id}:{revision}")
}

pub(crate) fn uses_descriptor_namespace(spec: &ObservationSpec) -> bool {
    spec.observation_kind == SOURCE_DESCRIPTOR_KIND
        || spec.observation_id.starts_with(OCCURRENCE_ID_PREFIX)
        || spec.object_id.starts_with(DESCRIPTOR_OBJECT_ID_PREFIX)
}

fn detail_for(
    request: &SourceDescriptorRequest<'_>,
    encoded: &EncodedOccurrence,
    payload_id: &str,
) -> SourceDescriptorDetail {
    SourceDescriptorDetail {
        descriptor_version: SOURCE_DESCRIPTOR_DETAIL_VERSION,
        source_policy: request.source_policy.clone(),
        class: encoded.class.code().to_string(),
        identity: encoded
            .class
            .identity_fields()
            .iter()
            .map(|field| {
                let value = request
                    .occurrence
                    .identity
                    .iter()
                    .find(|(name, _)| name == field)
                    .map(|(_, value)| *value)
                    .expect("encode verified every identity field");
                (field.to_string(), value.to_string())
            })
            .collect(),
        revision: request.occurrence.revision.to_string(),
        representation: request.occurrence.representation.to_string(),
        span: encoded.span.map(|span| (span.start, span.end)),
        occurrence_id: encoded.occurrence_id.clone(),
        occurrence_tuple: encoded.tuple.clone(),
        lineage_id: encoded.lineage_id.clone(),
        payload_id: payload_id.to_string(),
        artifact_digest: request.artifact_digest.to_string(),
        evidence_id: request.evidence_id.to_string(),
        outcome: request.outcome.cloned(),
    }
}

/// Two details describe one lineage when every field the lineage id hashes
/// over agrees; the digest alone never decides.
fn same_lineage(stored: &SourceDescriptorDetail, fresh: &SourceDescriptorDetail) -> bool {
    stored.class == fresh.class
        && stored.identity == fresh.identity
        && stored.representation == fresh.representation
        && stored.span == fresh.span
}

pub(crate) fn stored_detail(payload: &[u8]) -> Result<SourceDescriptorDetail, KernelError> {
    let stored: ObservationPayload =
        serde_json::from_slice(payload).map_err(|_| KernelError::CorruptCanonicalRow)?;
    let detail: SourceDescriptorDetail = stored
        .detail
        .as_deref()
        .and_then(|detail| serde_json::from_str(detail).ok())
        .ok_or(KernelError::CorruptCanonicalRow)?;
    if detail.descriptor_version != SOURCE_DESCRIPTOR_DETAIL_VERSION {
        return Err(KernelError::CorruptCanonicalRow);
    }
    Ok(detail)
}

/// The stored `payload` with `address` in the place of the artifact's digest, in both members that hold it.
///
/// # Errors
///
/// `Conflict` for a descriptor of a part of the bytes or with a tool's outcome, whose own digest and length would stay;
/// `CorruptCanonicalRow` for one that names another artifact than `digest`.
pub(crate) fn readdressed(
    payload: &[u8],
    digest: &str,
    address: &str,
) -> Result<Vec<u8>, KernelError> {
    let mut detail = stored_detail(payload)?;
    if detail.span.is_some() || detail.outcome.is_some() {
        return Err(KernelError::Conflict);
    }
    if detail.artifact_digest != digest || detail.payload_id != digest {
        return Err(KernelError::CorruptCanonicalRow);
    }
    address.clone_into(&mut detail.artifact_digest);
    address.clone_into(&mut detail.payload_id);
    let mut stored: ObservationPayload =
        serde_json::from_slice(payload).map_err(|_| KernelError::CorruptCanonicalRow)?;
    stored.detail = Some(serde_json::to_string(&detail).map_err(|_| KernelError::InvalidInput)?);
    serde_json::to_vec(&stored).map_err(|_| KernelError::InvalidInput)
}

impl SourceDescriptorDetail {
    /// Whether the stored identity re-encodes to itself and names `object_id`. Publication derived every field from one encoding, so `false` is corruption of the stored row, and every Kernel read refuses such a row; a reader outside the Kernel applies the same test before trusting a span or tuple.
    pub fn is_consistent_with(&self, object_id: &str) -> bool {
        reencoded_identity(self).is_some()
            && descriptor_object_id(&self.lineage_id, &self.revision) == object_id
    }
}

/// Publication derived the stored tuple, ids, span, payload id, and policy from
/// one encoding of one request, so `None` here is corruption of the stored row.
pub(crate) fn reencoded_identity(detail: &SourceDescriptorDetail) -> Option<EncodedOccurrence> {
    let span = detail
        .span
        .map(|(start, end)| source_identity::Span { start, end });
    let identity: Vec<(&str, &str)> = detail
        .identity
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    let encoded = encode_preserving_span(&Occurrence {
        class: &detail.class,
        identity: &identity,
        revision: &detail.revision,
        representation: &detail.representation,
        span,
    })
    .ok()?;
    (encoded.occurrence_id == detail.occurrence_id
        && encoded.lineage_id == detail.lineage_id
        && encoded.tuple == detail.occurrence_tuple
        && encoded.span == span
        && is_artifact_digest(&detail.payload_id)
        && detail.source_policy.validate_for(encoded.class).is_ok())
    .then_some(encoded)
}

impl Envelope<'_> {
    /// Registry inserts use several writers; commit validation admits reserved IDs only when this envelope's descriptor publisher owns them.
    pub(super) fn check_descriptor_ownership(&self) -> Result<(), KernelError> {
        self.check_reserved_ownership(DESCRIPTOR_OBJECT_ID_PREFIX, &self.descriptor_objects)
    }

    /// Publishes one descriptor; see [`Envelope::publish_source_descriptors`].
    pub fn publish_source_descriptor(
        &mut self,
        request: &SourceDescriptorRequest<'_>,
    ) -> Result<SourceDescriptorOutcome, SourceDescriptorError> {
        let mut outcomes = self.publish_source_descriptors(std::slice::from_ref(request))?;
        Ok(outcomes.pop().expect("one outcome per request"))
    }

    /// Publishes descriptors in request order inside this commit.
    /// Encoding validates identity and span before evidence checks; a whole-buffer span encodes as a whole-block selection.
    /// Each buffer must hash to its artifact digest, and cited evidence must be live and exactly retained.
    /// Evidence metadata is checked once per distinct `(evidence, digest)` pair in the batch.
    /// Identity values and stored detail must survive redaction unchanged so their identifiers remain valid.
    /// Each lineage may appear once per envelope, and all calls share [`MAX_DESCRIPTORS_PER_COMMIT`].
    /// Publication replaces a live predecessor atomically and refuses stale revisions, domain changes, and unequal tuples sharing a digest.
    /// A refusal poisons the envelope, so the commit fails even if the caller discards the error.
    /// At the commit's end each evidence row that a descriptor names is folded with its project's other references to the bytes, which can tighten the project's rows, each live one with a `classify` change.
    pub fn publish_source_descriptors(
        &mut self,
        requests: &[SourceDescriptorRequest<'_>],
    ) -> Result<Vec<SourceDescriptorOutcome>, SourceDescriptorError> {
        self.guarded_typed(SourceDescriptorError::poison, |envelope| {
            envelope.publish_batch(requests)
        })
    }

    fn publish_batch(
        &mut self,
        requests: &[SourceDescriptorRequest<'_>],
    ) -> Result<Vec<SourceDescriptorOutcome>, SourceDescriptorError> {
        if requests.len() > MAX_DESCRIPTORS_PER_COMMIT - self.descriptor_objects.len() {
            return Err(SourceDescriptorError::BatchTooLarge);
        }
        let mut checked_evidence: HashSet<(&str, &str)> = HashSet::new();
        let mut verified = Vec::with_capacity(requests.len());
        for request in requests {
            let encoded = encode(&request.occurrence, request.buffer)?;
            if checked_evidence.insert((request.evidence_id, request.artifact_digest)) {
                self.check_evidence(request)?;
            }
            if payload_id(request.buffer.as_bytes()) != request.artifact_digest {
                return Err(SourceDescriptorError::BufferMismatch);
            }
            if self
                .descriptor_objects
                .insert(
                    encoded.lineage_id.clone(),
                    descriptor_object_id(&encoded.lineage_id, request.occurrence.revision),
                )
                .is_some()
            {
                return Err(SourceDescriptorError::DuplicateLineage);
            }
            verified.push(encoded);
        }
        requests
            .iter()
            .zip(verified)
            .map(|(request, encoded)| self.publish_verified(request, encoded))
            .collect()
    }

    fn publish_verified(
        &mut self,
        request: &SourceDescriptorRequest<'_>,
        encoded: EncodedOccurrence,
    ) -> Result<SourceDescriptorOutcome, SourceDescriptorError> {
        request.source_policy.validate_for(encoded.class)?;
        // Each identity value is checked on its own with the non-aliasing
        // identity rule, then the whole detail once more: a value the
        // redactor would rewrite is content, and a rewritten detail would no
        // longer match the tuple it was hashed from.
        for (_, value) in request.occurrence.identity {
            if identity(value).is_err() {
                return Err(SourceDescriptorError::ContentRefused);
            }
        }
        // The buffer already hashed to the artifact digest, so the whole
        // buffer's payload id is that digest; only a proper sub-span is hashed.
        let payload_id = match encoded.span {
            None => request.artifact_digest.to_string(),
            Some(span) => payload_id(select(Some(span), request.buffer)),
        };
        check_outcome(
            request.outcome,
            encoded.class,
            request.occurrence.representation,
            select(encoded.span, request.buffer).len(),
        )?;
        let detail = detail_for(request, &encoded, &payload_id);
        let detail_json = serde_json::to_string(&detail).map_err(|_| KernelError::InvalidInput)?;
        if !redact(&detail_json)?.detections.is_empty() {
            return Err(SourceDescriptorError::ContentRefused);
        }
        let observation_id = format!("{OCCURRENCE_ID_PREFIX}{}", encoded.occurrence_id);
        let existing: Option<Vec<u8>> = self
            .tx
            .query_row_cached(
                "SELECT observation_payload FROM observations WHERE observation_id=?1",
                [&observation_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(map_sqlite)?;
        if let Some(payload) = existing
            && stored_detail(&payload)?.occurrence_tuple != encoded.tuple
        {
            return Err(SourceDescriptorError::OccurrenceCollision);
        }
        let object_id = descriptor_object_id(&encoded.lineage_id, request.occurrence.revision);
        let guarded = encoded.class == OccurrenceClass::RepositoryDocuments;
        if !guarded && request.expected_head.is_some() {
            return Err(KernelError::InvalidInput.into());
        }
        let lineage = self.live_lineage(request.domain_id, &detail)?;
        if let LineageState::Live { revision, .. } = &lineage
            && encoded.revision <= *revision
        {
            return Err(SourceDescriptorError::RevisionNotAdvanced);
        }
        // A repository document's revision counts the observations of its path from 1, so it must exceed every revision the lineage ever held, retired rows included, and the caller's view of that head must still hold.
        if guarded {
            let head = match &lineage {
                LineageState::Live { .. } => historical_head(self.tx, &encoded.lineage_id)?,
                LineageState::Dormant { head } => *head,
            };
            if encoded.revision < 1 || head.is_some_and(|head| encoded.revision <= head) {
                return Err(SourceDescriptorError::RevisionNotAdvanced);
            }
            if head != request.expected_head {
                return Err(SourceDescriptorError::HeadMismatch);
            }
        }
        let spec = ObservationSpec {
            observation_id,
            object_id: object_id.clone(),
            domain_id: request.domain_id.to_string(),
            proposition_id: None,
            scope_id: request.scope_id.map(str::to_string),
            anchor_id: None,
            evidence_id: Some(request.evidence_id.to_string()),
            observation_kind: SOURCE_DESCRIPTOR_KIND.to_string(),
            payload: ObservationPayload {
                summary: SOURCE_DESCRIPTOR_KIND.to_string(),
                classification: encoded.class.code().to_string(),
                detail: Some(detail_json),
            },
            observed_at: request.observed_at,
            dependencies: Vec::new(),
            source_kind: encoded.class.code().to_string(),
            source_id: encoded.lineage_id.clone(),
            source_revision: encoded.revision,
            sensitivity: request.sensitivity,
        };
        let replaced_object_id = match lineage {
            LineageState::Dormant { .. } => {
                self.insert_observation_inner(spec)?;
                None
            }
            LineageState::Live {
                object_id: replaced,
                ..
            } => {
                self.correct_observation_inner(&replaced, spec)?;
                Some(replaced)
            }
        };
        (self.described_evidence).insert(request.evidence_id.to_owned());
        Ok(SourceDescriptorOutcome {
            object_id,
            occurrence_id: encoded.occurrence_id,
            lineage_id: encoded.lineage_id,
            payload_id,
            replaced_object_id,
        })
    }

    fn check_evidence(
        &self,
        request: &SourceDescriptorRequest<'_>,
    ) -> Result<(), SourceDescriptorError> {
        match exact_evidence(self.tx, request.evidence_id, request.artifact_digest, None)? {
            ExactEvidence::Missing => Err(SourceDescriptorError::EvidenceMissing),
            ExactEvidence::DigestMismatch => Err(SourceDescriptorError::ArtifactMismatch),
            ExactEvidence::NotExact => Err(SourceDescriptorError::EvidenceNotExact),
            ExactEvidence::Bound => Ok(()),
        }
    }

    /// The live descriptor of this lineage and its revision, or the newest
    /// retired revision when none is live. More than one live row for one
    /// lineage is corruption; a row in another domain refuses the
    /// publication; and stored fields that differ from the fresh fields
    /// indicate a digest collision and refuse the publication.
    fn live_lineage(
        &self,
        domain_id: &str,
        fresh: &SourceDescriptorDetail,
    ) -> Result<LineageState, SourceDescriptorError> {
        let lineage_low = descriptor_object_id(&fresh.lineage_id, "");
        let lineage_high = super::envelope::prefix_upper_bound(&lineage_low);
        let mut statement = self
            .tx
            .prepare_cached(
                "SELECT o.object_id,o.domain_id,o.source_revision,b.observation_payload
                 FROM object_registry o
                 JOIN observations b ON b.object_id=o.object_id
                 WHERE o.object_kind='observation' AND o.source_id=?1 AND o.object_id>=?2 AND o.object_id<?4
                   AND b.observation_kind=?3 AND o.invalidated_commit_seq IS NULL
                   AND b.invalidated_commit_seq IS NULL
                 LIMIT 2",
            )
            .map_err(map_sqlite)?;
        let live: Vec<DescriptorRow> = statement
            .query_map(
                [
                    fresh.lineage_id.as_str(),
                    lineage_low.as_str(),
                    SOURCE_DESCRIPTOR_KIND,
                    lineage_high.as_str(),
                ],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .map_err(map_sqlite)?
            .collect::<rusqlite::Result<_>>()
            .map_err(map_sqlite)?;
        if live.len() > 1 {
            return Err(KernelError::CorruptCanonicalRow.into());
        }
        let (row, is_live) = match live.into_iter().next() {
            Some(row) => (row, true),
            None => match newest_descriptor(self.tx, &fresh.lineage_id)? {
                Some(row) => (row, false),
                None => return Ok(LineageState::Dormant { head: None }),
            },
        };
        let (object_id, domain, revision, payload) = row;
        let stored = stored_detail(&payload)?;
        if !same_lineage(&stored, fresh) {
            return Err(SourceDescriptorError::LineageCollision);
        }
        if domain != domain_id {
            return Err(SourceDescriptorError::DomainMismatch);
        }
        Ok(if is_live {
            LineageState::Live {
                object_id,
                revision,
            }
        } else {
            LineageState::Dormant {
                head: Some(revision),
            }
        })
    }
}

/// [`Envelope::live_lineage`] validates lineage identity and domain before returning this state when a stored descriptor exists.
enum LineageState {
    Live {
        object_id: String,
        revision: i64,
    },
    /// `head` contains the newest stored descriptor revision; an empty descriptor history yields `None`.
    Dormant {
        head: Option<i64>,
    },
}

/// `DescriptorRow` contains the object id, domain id, revision, and observation payload, in that order.
type DescriptorRow = (String, String, i64, Vec<u8>);

/// Publication stores each descriptor's class code as `source_kind` and lineage id as `source_id`, so each per-class read seeks `idx_objects_source` on that pair.
fn newest_descriptor(
    tx: &rusqlite::Transaction<'_>,
    lineage_id: &str,
) -> Result<Option<DescriptorRow>, KernelError> {
    let lineage_low = descriptor_object_id(lineage_id, "");
    let lineage_high = super::envelope::prefix_upper_bound(&lineage_low);
    let mut newest: Option<DescriptorRow> = None;
    for class in OccurrenceClass::ALL {
        let found: Option<DescriptorRow> = tx
            .query_row_cached(
                "SELECT o.object_id,o.domain_id,o.source_revision,b.observation_payload
                 FROM object_registry o INDEXED BY idx_objects_source
                 CROSS JOIN observations b ON b.object_id=o.object_id
                 WHERE o.source_kind=?5 AND o.source_id=?1 AND o.object_kind='observation'
                   AND o.object_id>=?2 AND o.object_id<?4 AND b.observation_kind=?3
                 ORDER BY o.source_revision DESC LIMIT 1",
                [
                    lineage_id,
                    lineage_low.as_str(),
                    SOURCE_DESCRIPTOR_KIND,
                    lineage_high.as_str(),
                    class.code(),
                ],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()
            .map_err(map_sqlite)?;
        if let Some(found) = found
            && newest.as_ref().is_none_or(|newest| found.2 > newest.2)
        {
            newest = Some(found);
        }
    }
    Ok(newest)
}

/// The highest revision any descriptor of `lineage_id` was published at, live or retired.
fn historical_head(
    tx: &rusqlite::Transaction<'_>,
    lineage_id: &str,
) -> Result<Option<i64>, KernelError> {
    Ok(newest_descriptor(tx, lineage_id)?.map(|(_, _, revision, _)| revision))
}

impl KernelStore {
    /// The historical head of `lineage_id`: the highest revision any of its descriptors was published at, retired rows included, or `None` for a lineage with no descriptor. A `repository_documents` publisher proposes the head plus one and names this head as the expected one.
    ///
    /// # Errors
    ///
    /// Returns a store failure from the read.
    pub fn source_lineage_head(&self, lineage_id: &str) -> Result<Option<i64>, KernelError> {
        self.read_snapshot(0, |tx, _| historical_head(tx, lineage_id))
            .map(|(_, head)| head)
    }
}

/// One page of live descriptors of one class at a fixed sequence, in object id order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveDescriptorPage {
    pub rows: Vec<LiveDescriptor>,
    /// The object id to continue after, or `None` when this page ends the inventory. A narrowed page ([`Envelope::live_source_descriptors_with`]) can hold fewer rows than its bound, none included, while this names a later page.
    pub next: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveDescriptor {
    pub object_id: String,
    pub domain_id: String,
    pub sensitivity: Sensitivity,
    pub created_commit_seq: i64,
    /// The byte length of the cited evidence artifact, the whole buffer that `detail.artifact_digest` names.
    pub byte_length: u64,
    pub detail: SourceDescriptorDetail,
}

struct LiveDescriptorRaw {
    object_id: String,
    domain_id: String,
    sensitivity: String,
    registry_sensitivity: String,
    created_commit_seq: i64,
    payload: Vec<u8>,
    revision: i64,
    source_id: String,
    invalidated_commit_seq: Option<i64>,
    observation_created: i64,
    observation_invalidated: Option<i64>,
    evidence_id: String,
    artifact_digest: String,
    byte_length: i64,
}

impl KernelStore {
    /// The descriptors of `class` live at `requested`, keyset-paged by object id from `after`. The page uses the export's liveness predicate, so a descriptor whose cited evidence was deleted is absent here as it is from every export snapshot. A row whose stored identity does not re-encode to itself, or whose lineage and revision do not name its own object id, is refused rather than handed to a caller that may retire it. The wait for a pooled reader stops at `budget`'s deadline or interrupt.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::Deadline`] when no reader frees before the budget runs out, [`KernelError::InvalidInput`] for a negative sequence, [`KernelError::FutureSnapshot`] when `requested` exceeds the tip, and [`KernelError::CorruptCanonicalRow`] when a stored descriptor does not decode or re-encode to its stored identity.
    pub fn live_source_descriptors(
        &self,
        class: OccurrenceClass,
        requested: i64,
        after: Option<&str>,
        max_rows: std::num::NonZeroUsize,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<LiveDescriptorPage, KernelError> {
        let mut reader = self.lock_reader_within(&budget.acquire_limit())?;
        let tx = reader
            .transaction_with_behavior(rusqlite::TransactionBehavior::Deferred)
            .map_err(map_sqlite)?;
        crate::slice::snapshot_tip(&tx, requested)?;
        let bound = max_rows.get();
        let mut raw = descriptor_rows(
            &tx,
            class,
            requested,
            "o.object_id>?3",
            &[after.unwrap_or("")],
            bound.saturating_add(1),
        )?;
        let next = (raw.len() > bound).then(|| raw[bound - 1].object_id.clone());
        raw.truncate(bound);
        let rows = raw
            .into_iter()
            .map(|raw| checked(raw, class))
            .collect::<Result<_, _>>()?;
        Ok(LiveDescriptorPage { rows, next })
    }
}

/// `raw` as a live descriptor of `class`. A row whose registry row and stored detail disagree, as `source_export::preflight` requires them to agree, or whose stored identity does not re-encode to itself is [`KernelError::CorruptCanonicalRow`].
fn checked(raw: LiveDescriptorRaw, class: OccurrenceClass) -> Result<LiveDescriptor, KernelError> {
    let detail = stored_detail(&raw.payload)?;
    let byte_length =
        u64::try_from(raw.byte_length).map_err(|_| KernelError::CorruptCanonicalRow)?;
    if raw.created_commit_seq != raw.observation_created
        || raw.invalidated_commit_seq != raw.observation_invalidated
        || raw.sensitivity != raw.registry_sensitivity
        || detail.lineage_id != raw.source_id
        || detail.evidence_id != raw.evidence_id
        || detail.artifact_digest != raw.artifact_digest
        || detail.class != class.code()
        || detail.revision != raw.revision.to_string()
        || descriptor_object_id(&detail.lineage_id, &detail.revision) != raw.object_id
        || reencoded_identity(&detail).is_none()
        || !stored_outcome_ok(&detail, class, byte_length)
    {
        return Err(KernelError::CorruptCanonicalRow);
    }
    Ok(LiveDescriptor {
        object_id: raw.object_id,
        domain_id: raw.domain_id,
        sensitivity: Sensitivity::from_stored(&raw.sensitivity),
        created_commit_seq: raw.created_commit_seq,
        byte_length,
        detail,
    })
}

/// Up to `limit` stored descriptor rows of `class` live at `requested` whose object id satisfies `key` over `?3` onward bound to `values` in order, in object id order. `key` is `o.object_id>?3` for an inventory page, `o.object_id IN (SELECT value FROM json_each(?3))` for a narrowed page's candidates, or `o.object_id>=?3 AND o.object_id<?4` for one lineage's range.
fn descriptor_rows(
    tx: &rusqlite::Transaction<'_>,
    class: OccurrenceClass,
    requested: i64,
    key: &str,
    values: &[&str],
    limit: usize,
) -> Result<Vec<LiveDescriptorRaw>, KernelError> {
    let sql = descriptor_rows_statement(DESCRIPTOR_COLUMNS, key, limit);
    let mut statement = tx.prepare_cached(&sql).map_err(map_sqlite)?;
    let code = class.code();
    let mut params: Vec<&dyn rusqlite::ToSql> = vec![&code, &requested];
    params.extend(values.iter().map(|value| value as &dyn rusqlite::ToSql));
    statement
        .query_map(params.as_slice(), raw_descriptor)
        .map_err(map_sqlite)?
        .collect::<rusqlite::Result<_>>()
        .map_err(map_sqlite)
}

/// The statement [`descriptor_rows`] runs, selecting `columns`. The bound is written into the
/// statement text, so each bound has its own cached statement.
fn descriptor_rows_statement(columns: &str, key: &str, limit: usize) -> String {
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);
    format!(
        "SELECT {columns}
         {rows}
           AND o.source_kind=?1 AND o.object_kind='observation'
           AND {live}
           AND {key}
         ORDER BY o.object_id
         LIMIT {limit}",
        rows = descriptor_rows_sql("idx_objects_source_descriptor_page"),
        live = Descriptors::LiveAtEnd.predicate("?2", "0"),
    )
}

/// The `key` of [`descriptor_rows`] for one lineage's object id range, bound to [`lineage_range`].
const LINEAGE_KEY: &str = "o.object_id>=?3 AND o.object_id<?4";

/// The object id range of lineage `lineage_id`'s descriptors.
fn lineage_range(lineage_id: &str) -> (String, String) {
    let low = descriptor_object_id(lineage_id, "");
    let high = super::envelope::prefix_upper_bound(&low);
    (low, high)
}

/// The stored descriptor row columns [`raw_descriptor`] reads, in its order.
const DESCRIPTOR_COLUMNS: &str = "o.object_id,o.domain_id,b.sensitivity_class,o.sensitivity_class,o.created_commit_seq,b.observation_payload,o.source_revision,o.source_id,
                o.invalidated_commit_seq,b.created_commit_seq,b.invalidated_commit_seq,e.evidence_id,e.artifact_digest,e.byte_length";

fn raw_descriptor(row: &rusqlite::Row<'_>) -> rusqlite::Result<LiveDescriptorRaw> {
    Ok(LiveDescriptorRaw {
        object_id: row.get(0)?,
        domain_id: row.get(1)?,
        sensitivity: row.get(2)?,
        registry_sensitivity: row.get(3)?,
        created_commit_seq: row.get(4)?,
        payload: row.get(5)?,
        revision: row.get(6)?,
        source_id: row.get(7)?,
        invalidated_commit_seq: row.get(8)?,
        observation_created: row.get(9)?,
        observation_invalidated: row.get(10)?,
        evidence_id: row.get(11)?,
        artifact_digest: row.get(12)?,
        byte_length: row.get(13)?,
    })
}

/// The live descriptor rows of `class` at `?2` in the object id ranges of the
/// lineages the JSON array `?3` names, each followed by its lineage's array
/// index. The array drives the join, so each
/// lineage's `srcdesc:{lineage}:` range is searched in the page index once,
/// as [`Envelope::live_source_descriptor_of_lineage`] searches one.
static LINEAGE_ROWS_SQL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    format!(
        "SELECT {DESCRIPTOR_COLUMNS},j.key
         FROM json_each(?3) j
         CROSS JOIN object_registry o INDEXED BY idx_objects_source_descriptor_page
         CROSS JOIN observations b ON b.object_id=o.object_id
         CROSS JOIN evidence_meta e ON e.evidence_id=b.evidence_id
         WHERE o.object_id GLOB '{DESCRIPTOR_OBJECT_ID_PREFIX}*'
           AND b.observation_kind='{SOURCE_DESCRIPTOR_KIND}'
           AND o.source_kind=?1 AND o.object_kind='observation'
           AND {live}
           AND o.object_id>='{DESCRIPTOR_OBJECT_ID_PREFIX}'||j.value||':'
           AND o.object_id<'{DESCRIPTOR_OBJECT_ID_PREFIX}'||j.value||';'",
        live = Descriptors::LiveAtEnd.predicate("?2", "0"),
    )
});

impl Envelope<'_> {
    /// [`KernelStore::source_lineage_head`] in this envelope's view, so a preview reads the head and the live rows under one reader wait.
    ///
    /// # Errors
    ///
    /// Returns a store failure from the read.
    pub fn source_lineage_head(&self, lineage_id: &str) -> Result<Option<i64>, KernelError> {
        historical_head(self.tx, lineage_id)
    }

    /// Returns the `(evidence_id, evidence object id)` of the evidence row cited by descriptor `object_id` in this envelope's view, including retired observations. Returns `None` when the observation is absent or cites no evidence row.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::CorruptCanonicalRow`] when the descriptor's stored detail names an evidence id or artifact digest other than the cited row's, or fails [`SourceDescriptorDetail::is_consistent_with`] for `object_id`, the disagreements [`KernelStore::live_source_descriptors`] refuses.
    pub fn source_descriptor_evidence(
        &self,
        object_id: &str,
    ) -> Result<Option<(String, String)>, KernelError> {
        let cited: Option<(String, String, String, Vec<u8>)> = self
            .tx
            .query_row_cached(
                "SELECT e.evidence_id,e.object_id,e.artifact_digest,o.observation_payload
                 FROM observations o
                 JOIN evidence_meta e ON e.evidence_id=o.evidence_id
                 WHERE o.object_id=?1 AND o.observation_kind=?2",
                [object_id, SOURCE_DESCRIPTOR_KIND],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()
            .map_err(map_sqlite)?;
        let Some((evidence_id, evidence_object_id, artifact_digest, payload)) = cited else {
            return Ok(None);
        };
        let detail = stored_detail(&payload)?;
        if detail.evidence_id != evidence_id
            || detail.artifact_digest != artifact_digest
            || !detail.is_consistent_with(object_id)
        {
            return Err(KernelError::CorruptCanonicalRow);
        }
        Ok(Some((evidence_id, evidence_object_id)))
    }

    /// The live descriptor of `class` in lineage `lineage_id` in this envelope's view, or `None` when the lineage has no live revision. The read restricts descriptor scanning to the lineage's `srcdesc:{lineage_id}:` object id range and applies [`KernelStore::live_source_descriptors`]' liveness predicate and row checks.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::CorruptCanonicalRow`] when the range holds more than one live descriptor of `class` or a row's lineage differs from `lineage_id`, and the page read's errors.
    pub fn live_source_descriptor_of_lineage(
        &self,
        class: OccurrenceClass,
        lineage_id: &str,
    ) -> Result<Option<LiveDescriptor>, KernelError> {
        Self::lineage_descriptor(self.tx, class, self.commit_seq, lineage_id)
    }

    /// [`Self::live_source_descriptor_of_lineage`] read in `tx` at `requested`.
    fn lineage_descriptor(
        tx: &rusqlite::Transaction<'_>,
        class: OccurrenceClass,
        requested: i64,
        lineage_id: &str,
    ) -> Result<Option<LiveDescriptor>, KernelError> {
        let (low, high) = lineage_range(lineage_id);
        let mut raw = descriptor_rows(tx, class, requested, LINEAGE_KEY, &[&low, &high], 2)?;
        if raw.len() > 1 {
            return Err(KernelError::CorruptCanonicalRow);
        }
        let Some(raw) = raw.pop() else {
            return Ok(None);
        };
        let row = checked(raw, class)?;
        if row.detail.lineage_id != lineage_id {
            return Err(KernelError::CorruptCanonicalRow);
        }
        Ok(Some(row))
    }

    /// [`Self::live_source_descriptor_of_lineage`] for each of `lineage_ids`, in input order, read with one statement that searches each lineage's object id range once.
    ///
    /// # Errors
    ///
    /// Returns the errors of [`Self::live_source_descriptor_of_lineage`] for any lineage.
    pub fn live_source_descriptors_of_lineages(
        &self,
        class: OccurrenceClass,
        lineage_ids: &[String],
    ) -> Result<Vec<Option<LiveDescriptor>>, KernelError> {
        let mut found: Vec<Option<LiveDescriptor>> = vec![None; lineage_ids.len()];
        if lineage_ids.is_empty() {
            return Ok(found);
        }
        let lineages = serde_json::to_string(lineage_ids).map_err(|_| KernelError::InvalidInput)?;
        let mut statement = self
            .tx
            .prepare_cached(&LINEAGE_ROWS_SQL)
            .map_err(map_sqlite)?;
        let rows = statement
            .query_map(
                rusqlite::params![class.code(), self.commit_seq, lineages],
                |row| Ok((raw_descriptor(row)?, row.get::<_, i64>(14)?)),
            )
            .map_err(map_sqlite)?;
        for row in rows {
            let (raw, position) = row.map_err(map_sqlite)?;
            let position =
                usize::try_from(position).map_err(|_| KernelError::CorruptCanonicalRow)?;
            let (Some(slot), Some(lineage_id)) =
                (found.get_mut(position), lineage_ids.get(position))
            else {
                return Err(KernelError::CorruptCanonicalRow);
            };
            if slot.is_some() {
                return Err(KernelError::CorruptCanonicalRow);
            }
            let row = checked(raw, class)?;
            if row.detail.lineage_id != *lineage_id {
                return Err(KernelError::CorruptCanonicalRow);
            }
            *slot = Some(row);
        }
        Ok(found)
    }

    /// The descriptors of `class` live in this envelope's view whose identity field `field` holds one of `values`, keyset-paged by object id from `after`. The view is the committed rows and the rows this commit wrote, less the rows it retired, so a writer can read the matching descriptors and act on them in one transaction. Every returned row passes [`KernelStore::live_source_descriptors`]' liveness predicate and integrity checks, and its decoded identity holds one of `values` at the field's position in the class's field order. A page examines at most `max_rows` live descriptors of the class, matching or not, so one call's work is bounded and a caller can stop between pages. A page can hold fewer rows than `max_rows`, none included, while `next` names a later page, so a caller reads until `next` is `None`. An empty `values` examines no descriptor: its page is empty and ends the inventory.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::InvalidInput`] when `field` is not an identity field of `class`, [`KernelError::CorruptCanonicalRow`] when a stored descriptor does not decode or re-encode to its stored identity, and storage errors.
    pub fn live_source_descriptors_with(
        &self,
        class: OccurrenceClass,
        field: &str,
        values: &[&str],
        after: Option<&str>,
        max_rows: std::num::NonZeroUsize,
    ) -> Result<LiveDescriptorPage, KernelError> {
        let position = class
            .identity_fields()
            .iter()
            .position(|name| *name == field)
            .ok_or(KernelError::InvalidInput)?;
        if values.is_empty() {
            return Ok(LiveDescriptorPage {
                rows: Vec::new(),
                next: None,
            });
        }
        Narrowing::new(position, field, values).page(
            self.tx,
            class,
            self.commit_seq,
            after,
            max_rows,
        )
    }
}

/// An identity value set a page matches: an identity field's position and name, the values, and each value's `[field, value]` pair as a stored payload spells it.
///
/// The descriptor writer serializes the detail with `serde_json` and stores that text as a JSON string inside the payload, so a pair appears in the payload escaped twice. `serde_json` escapes each character on its own, so the twice-escaped pair is a substring of every payload whose identity holds the pair. [`Narrowing::may_hold`] therefore keeps every row that holds a value, and [`Narrowing::holds`] decides each kept row exactly from its decoded detail.
struct Narrowing<'v> {
    position: usize,
    field: &'v str,
    values: &'v [&'v str],
    /// Finds the bytes every pair starts with: the twice-escaped `["field",`.
    lead: memchr::memmem::Finder<'static>,
    /// Each value's twice-escaped `["field","value"]`.
    pairs: Vec<Vec<u8>>,
}

impl<'v> Narrowing<'v> {
    fn new(position: usize, field: &'v str, values: &'v [&'v str]) -> Self {
        // The bytes `text` takes inside a stored JSON string: its JSON string form without the quotes.
        let stored = |text: &str| {
            let quoted = serde_json::to_string(text).expect("a string serializes");
            quoted.as_bytes()[1..quoted.len() - 1].to_vec()
        };
        let encoded_field = serde_json::to_string(field).expect("a string serializes");
        let pairs = values
            .iter()
            .map(|value| {
                stored(
                    &serde_json::to_string(&(field, value)).expect("a pair of strings serializes"),
                )
            })
            .collect();
        Self {
            position,
            field,
            values,
            lead: memchr::memmem::Finder::new(&stored(&format!("[{encoded_field},"))).into_owned(),
            pairs,
        }
    }

    /// One page of the descriptors of `class` live at `requested` on `tx` whose identity holds one of the values. The candidate scan reads each registry row and its payload; the page then reads the candidates' full rows, with their evidence.
    fn page(
        &self,
        tx: &rusqlite::Transaction<'_>,
        class: OccurrenceClass,
        requested: i64,
        after: Option<&str>,
        max_rows: std::num::NonZeroUsize,
    ) -> Result<LiveDescriptorPage, KernelError> {
        let bound = max_rows.get();
        let (candidates, next) = self.candidates(tx, class, requested, after, bound)?;
        if candidates.is_empty() {
            return Ok(LiveDescriptorPage {
                rows: Vec::new(),
                next,
            });
        }
        let ids = serde_json::to_string(&candidates).expect("strings serialize");
        let mut rows = Vec::with_capacity(candidates.len());
        for raw in descriptor_rows(
            tx,
            class,
            requested,
            "o.object_id IN (SELECT value FROM json_each(?3))",
            &[&ids],
            bound,
        )? {
            let row = checked(raw, class)?;
            if self.holds(&row.detail) {
                rows.push(row);
            }
        }
        Ok(LiveDescriptorPage { rows, next })
    }

    /// `candidates` returns object ids whose payloads may hold a value from the next `examine` live descriptors after `after`, plus the last examined object id if another live descriptor follows.
    fn candidates(
        &self,
        tx: &rusqlite::Transaction<'_>,
        class: OccurrenceClass,
        requested: i64,
        after: Option<&str>,
        examine: usize,
    ) -> Result<(Vec<String>, Option<String>), KernelError> {
        let sql = format!(
            "SELECT o.object_id,b.observation_payload
             FROM object_registry o INDEXED BY idx_objects_source_descriptor_page
             CROSS JOIN observations b ON b.object_id=o.object_id
             WHERE o.object_id GLOB 'srcdesc:*'
               AND b.observation_kind='{SOURCE_DESCRIPTOR_KIND}'
               AND o.source_kind=?1 AND o.object_kind='observation'
               AND {live}
               AND o.object_id>?3
             ORDER BY o.object_id",
            live = Descriptors::LiveAtEnd.registry_predicate("?2", "0"),
        );
        let mut statement = tx.prepare_cached(&sql).map_err(map_sqlite)?;
        let mut stored = statement
            .query(rusqlite::params![
                class.code(),
                requested,
                after.unwrap_or("")
            ])
            .map_err(map_sqlite)?;
        let mut candidates = Vec::new();
        let mut examined = 0;
        let mut boundary = None;
        while let Some(row) = stored.next().map_err(map_sqlite)? {
            if boundary.is_some() {
                return Ok((candidates, boundary));
            }
            examined += 1;
            let payload = row
                .get_ref(1)
                .map_err(map_sqlite)?
                .as_blob()
                .map_err(|_| KernelError::CorruptCanonicalRow)?;
            let held = self.may_hold(payload);
            if held || examined == examine {
                let object_id = row.get::<_, String>(0).map_err(map_sqlite)?;
                if examined == examine {
                    boundary = Some(object_id.clone());
                }
                if held {
                    candidates.push(object_id);
                }
            }
        }
        Ok((candidates, None))
    }

    /// Whether `payload` may hold one of the values: it contains one of the pairs. True for every payload whose identity holds one.
    fn may_hold(&self, payload: &[u8]) -> bool {
        self.lead.find_iter(payload).any(|at| {
            self.pairs
                .iter()
                .any(|pair| payload[at..].starts_with(pair))
        })
    }

    /// Whether the decoded identity holds one of the values in the field's position.
    fn holds(&self, detail: &SourceDescriptorDetail) -> bool {
        detail
            .identity
            .get(self.position)
            .is_some_and(|(name, value)| {
                name == self.field && self.values.contains(&value.as_str())
            })
    }
}

impl KernelStore {
    /// Equal texts can share one evidence row, so several live descriptors of `class` can cite `evidence_id`. The read returns the first in object id order at `requested`, using [`Self::live_source_descriptors`]' liveness predicate and row checks. A [`CitingDescriptor::Retired`] result runs no row checks, since it carries no row. The query walks the observation rows citing `evidence_id` through `idx_observations_evidence_fk`, so its work is proportional to that count, which ordinary observations a plugin writes citing the same evidence also raise; `budget`'s deadline and interrupt bound reader acquisition and query execution.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::Deadline`] when the budget runs out, [`KernelError::InvalidInput`] for a negative sequence, [`KernelError::FutureSnapshot`] when `requested` exceeds the tip, and [`KernelError::CorruptCanonicalRow`] when the live row fails the row checks, including a stored class other than `class`.
    pub fn source_descriptor_citing_evidence(
        &self,
        class: OccurrenceClass,
        evidence_id: &str,
        requested: i64,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<CitingDescriptor, KernelError> {
        self.read_as_of(requested, budget, |snapshot| {
            snapshot
                .source_descriptors_citing_evidence(class, &[evidence_id])?
                .pop()
                .unwrap_or(Err(KernelError::CorruptCanonicalRow))
        })
    }
}

impl crate::SnapshotRead<'_> {
    /// [`Envelope::live_source_descriptor_of_lineage`] in this transaction, at its commit sequence.
    ///
    /// # Errors
    ///
    /// The errors of [`Envelope::live_source_descriptor_of_lineage`].
    pub fn live_source_descriptor_of_lineage(
        &self,
        class: OccurrenceClass,
        lineage_id: &str,
    ) -> Result<Option<LiveDescriptor>, KernelError> {
        Envelope::lineage_descriptor(self.tx, class, self.requested, lineage_id)
    }

    /// The evidence artifact digest of the row [`Self::live_source_descriptor_of_lineage`] reads,
    /// from the same statement over `descriptor_rows`'s lineage range and liveness predicate,
    /// selecting the digest in place of the row and its stored detail, so no row check applies.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::CorruptCanonicalRow`] when the range holds more than one live
    /// descriptor of `class`, and the store's read errors.
    pub fn live_source_descriptor_digest_of_lineage(
        &self,
        class: OccurrenceClass,
        lineage_id: &str,
    ) -> Result<Option<String>, KernelError> {
        static SQL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
            descriptor_rows_statement("e.artifact_digest", LINEAGE_KEY, 2)
        });
        let (low, high) = lineage_range(lineage_id);
        let mut statement = self.tx.prepare_cached(&SQL).map_err(map_sqlite)?;
        let mut digests = statement
            .query_map(
                rusqlite::params![class.code(), self.requested, low, high],
                |row| row.get(0),
            )
            .map_err(map_sqlite)?
            .collect::<rusqlite::Result<Vec<String>>>()
            .map_err(map_sqlite)?;
        if digests.len() > 1 {
            return Err(KernelError::CorruptCanonicalRow);
        }
        Ok(digests.pop())
    }

    /// [`KernelStore::source_descriptor_citing_evidence`] for each of `evidence_ids`, in request
    /// order, from one statement. An entry is `Err(CorruptCanonicalRow)` when its live row fails
    /// the descriptor row checks, including a stored class other than `class`; the other entries
    /// still answer.
    ///
    /// # Errors
    ///
    /// The store's read errors.
    pub fn source_descriptors_citing_evidence(
        &self,
        class: OccurrenceClass,
        evidence_ids: &[&str],
    ) -> Result<Vec<Result<CitingDescriptor, KernelError>>, KernelError> {
        static SQL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
            format!(
                "SELECT {DESCRIPTOR_COLUMNS},({live}) AS live,j.key AS cited
                 FROM json_each(?3) j
                 CROSS JOIN observations b INDEXED BY idx_observations_evidence_fk
                   ON b.evidence_id=j.value
                 CROSS JOIN object_registry o ON o.object_id=b.object_id
                 CROSS JOIN evidence_meta e ON e.evidence_id=b.evidence_id
                 WHERE b.observation_kind='{SOURCE_DESCRIPTOR_KIND}'
                   AND o.object_id GLOB '{DESCRIPTOR_OBJECT_ID_PREFIX}*'
                   AND o.source_kind=?1 AND o.object_kind='observation'
                   AND o.created_commit_seq<=?2
                 ORDER BY j.key,live DESC,o.object_id",
                live = Descriptors::LiveAtEnd.predicate("?2", "0"),
            )
        });
        let mut found: Vec<Option<Result<CitingDescriptor, KernelError>>> =
            evidence_ids.iter().map(|_| None).collect();
        let ids = serde_json::to_string(evidence_ids).map_err(|_| KernelError::InvalidInput)?;
        let mut statement = self.tx.prepare_cached(&SQL).map_err(map_sqlite)?;
        let mut rows = statement
            .query(rusqlite::params![class.code(), self.requested, ids])
            .map_err(map_sqlite)?;
        while let Some(row) = rows.next().map_err(map_sqlite)? {
            let cited: i64 = row.get("cited").map_err(map_sqlite)?;
            let slot = usize::try_from(cited)
                .ok()
                .and_then(|index| found.get_mut(index))
                .ok_or(KernelError::CorruptCanonicalRow)?;
            // Rows arrive live first and then in object id order, so an entry's first row decides it.
            if slot.is_some() {
                continue;
            }
            let live: bool = row.get("live").map_err(map_sqlite)?;
            *slot = Some(if live {
                let raw = raw_descriptor(row).map_err(map_sqlite)?;
                checked(raw, class).map(|descriptor| CitingDescriptor::Live(Box::new(descriptor)))
            } else {
                Ok(CitingDescriptor::Retired)
            });
        }
        Ok(found
            .into_iter()
            .map(|entry| entry.unwrap_or(Ok(CitingDescriptor::Uncited)))
            .collect())
    }
}

/// The result of [`KernelStore::source_descriptor_citing_evidence`]: a live descriptor takes
/// precedence over retired ones, and live ties resolve to the first in object id order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CitingDescriptor {
    /// A descriptor of the class citing the evidence is live at the sequence, with live evidence.
    Live(Box<LiveDescriptor>),
    /// Descriptors of the class cited the evidence by the sequence, and each was retired, superseded, or left with invalidated evidence at it.
    Retired,
    /// Zero descriptors of the class cited the evidence by the sequence.
    Uncited,
}

impl Envelope<'_> {
    /// The harness captures left without a live descriptor, as a tool call that ran again and a superseded revision leave one: each live evidence object of [`crate::HARNESS_CAPTURE_RETENTION_CLASS`] that no live row cites and that a retired descriptor of the session names, `session` its project, harness and session id, beside its artifact's digest, once for each such descriptor. At most `max_rows`, the oldest retention deadline first; a caller that retires each answer reads until one is shorter than that. One call reads the live captures of every session.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::CorruptCanonicalRow`] when a descriptor that may hold the session's id does not decode or fails [`Self::source_descriptor_evidence`], and storage errors.
    pub fn captures_without_live_descriptor(
        &self,
        session: &[&str; 3],
        max_rows: std::num::NonZeroUsize,
    ) -> Result<Vec<(String, String)>, KernelError> {
        // Both classes of a harness capture begin with the same three fields.
        let fields = OccurrenceClass::Messages.identity_fields();
        let narrowing = Narrowing::new(2, fields[2], &session[2..]);
        let sql = format!(
            "SELECT e.artifact_digest,b.object_id,b.observation_payload
             FROM evidence_meta e INDEXED BY idx_evidence_live_retention
             CROSS JOIN observations b ON b.evidence_id=e.evidence_id
             WHERE e.retention_class=?1 AND e.invalidated_commit_seq IS NULL
               AND NOT {EVIDENCE_CITED_SQL}
               AND b.observation_kind='{SOURCE_DESCRIPTOR_KIND}'
             ORDER BY e.retain_until,e.evidence_id"
        );
        let mut statement = self.tx.prepare_cached(&sql).map_err(map_sqlite)?;
        let mut rows = statement
            .query([crate::HARNESS_CAPTURE_RETENTION_CLASS])
            .map_err(map_sqlite)?;
        let mut found = Vec::new();
        while found.len() < max_rows.get()
            && let Some(row) = rows.next().map_err(map_sqlite)?
        {
            let payload = row.get_ref(2).map_err(map_sqlite)?;
            let payload = payload
                .as_blob()
                .map_err(|_| KernelError::CorruptCanonicalRow)?;
            if !narrowing.may_hold(payload) {
                continue;
            }
            let descriptor: String = row.get(1).map_err(map_sqlite)?;
            let (_, evidence) = self
                .source_descriptor_evidence(&descriptor)?
                .ok_or(KernelError::CorruptCanonicalRow)?;
            let identity = stored_detail(payload)?.identity;
            let named = identity.iter().map(|(name, value)| (&**name, &**value));
            let wanted = fields
                .iter()
                .zip(session)
                .map(|(name, value)| (*name, *value));
            if named.take(session.len()).eq(wanted) {
                found.push((evidence, row.get(0).map_err(map_sqlite)?));
            }
        }
        Ok(found)
    }

    /// The harness captures of the decision's own project that the decision `object_id`, live or retired, cites by its own row or by one of its events and that no live row cites: each evidence object of [`crate::HARNESS_CAPTURE_RETENTION_CLASS`] by its object id, which is not its evidence id, the ended ones too. One that another project holds is left out. One is `retirable` here where it is live, but for one whose project or whose decision's is not readable ([`KernelStore::evidence_holder`]): that one is listed while it is live alone. A row of the class whose object is of another kind than `evidence`, as a caller's ingest can store one, is left out, since [`Self::retire_evidence`] refuses it.
    ///
    /// # Errors
    ///
    /// Returns storage errors.
    pub fn uncited_captures_of_decision(
        &self,
        object_id: &str,
    ) -> Result<Vec<(String, EvidenceStanding)>, KernelError> {
        let sql = format!(
            "SELECT e.object_id,e.artifact_digest,e.invalidated_commit_seq IS NULL,e.evidence_id,
                    (SELECT t.exact_value FROM decisions n JOIN scope_term t USING(scope_id)
                     WHERE n.object_id=?1 AND t.dimension='project' AND t.operator='exact')
             FROM evidence_meta e
             JOIN object_registry g ON g.object_id=e.object_id AND g.object_kind='evidence'
             WHERE e.evidence_id IN (SELECT n.evidence_id FROM decisions n WHERE n.object_id=?1
                                     UNION ALL
                                     SELECT c.evidence_id FROM decision_events c
                                     JOIN decisions r ON r.decision_id=c.decision_id
                                     WHERE r.object_id=?1)
               AND e.retention_class=?2 AND NOT {EVIDENCE_CITED_SQL}"
        );
        let standing = |row: &rusqlite::Row<'_>| {
            let standing = EvidenceStanding {
                artifact_digest: row.get(1)?,
                live: row.get(2)?,
                retirable: row.get(2)?,
            };
            let cited = (row.get::<_, String>(3)?, row.get::<_, Option<String>>(4)?);
            Ok((row.get(0)?, standing, cited))
        };
        let of = [object_id, crate::HARNESS_CAPTURE_RETENTION_CLASS];
        let cited: Vec<_> = (self.tx.prepare_cached(&sql))
            .and_then(|mut statement| statement.query_map(of, standing)?.collect())
            .map_err(map_sqlite)?;
        let mut captures = Vec::new();
        for (id, mut standing, (evidence, project)) in cited {
            let project = project.and_then(|digest| ProjectScope::new(&digest).ok());
            let is_own = project.map_or(Ok(None), |project| holds(self.tx, &evidence, &project))?;
            standing.retirable &= is_own == Some(true);
            if is_own.unwrap_or(standing.live) {
                captures.push((id, standing));
            }
        }
        Ok(captures)
    }

    /// The live harness captures whose last citation ended: each live evidence object of [`crate::HARNESS_CAPTURE_RETENTION_CLASS`], by its object id, that a decision once cited, by its own row or by one of its events, that no live row cites, and that no hold of a memory review, of its run or of its proposal, covers at `now`. A review reads a message through its live row. A backup and a search projection read the file, which the collector keeps under their holds, so those do not count here: a row that waited for them would stay readable while one such hold follows the other. The change that adds a kind of hold decides whether it counts here. A hold with no deadline stands until its release. A live source descriptor is a live row that cites its capture. A capture that no decision ever cited is left out. So is one that no decision of the project that holds it cited, by its commit's key or its source descriptors' scope, but for one that its session's delete let go of: another project's citation shortens no message's time. And so is one that [`Self::retire_evidence`] refuses, since its object is of another kind than `evidence` or since today's scanner would rewrite its id: one refusal would roll a caller's page back. At most `max_rows` of the rest, the oldest retention deadline first. One call reads the live captures of every session.
    ///
    /// # Errors
    ///
    /// Returns storage errors.
    pub fn captures_past_their_last_citation(
        &self,
        now: i64,
        max_rows: std::num::NonZeroUsize,
    ) -> Result<Vec<String>, KernelError> {
        // Two covering indexes answer whether a decision ever cited the row, so that test stands ahead of the others.
        let sql = format!(
            "SELECT e.object_id FROM evidence_meta e INDEXED BY idx_evidence_live_retention
             WHERE e.retention_class=?1 AND e.invalidated_commit_seq IS NULL
               AND (EXISTS(SELECT 1 FROM decisions n WHERE n.evidence_id=e.evidence_id)
                    OR EXISTS(SELECT 1 FROM decision_events c WHERE c.evidence_id=e.evidence_id))
               AND NOT {EVIDENCE_CITED_SQL}
               AND (EXISTS(SELECT 1 FROM observations b JOIN commit_log r ON r.commit_seq=b.invalidated_commit_seq
                           WHERE b.evidence_id=e.evidence_id AND b.observation_kind='{SOURCE_DESCRIPTOR_KIND}'
                             AND r.operation_key GLOB 'source-session-retire:*')
                    OR EXISTS(SELECT 1 FROM decisions n CROSS JOIN scope_term t USING(scope_id)
                              WHERE n.decision_id IN (SELECT d.decision_id FROM decisions d WHERE d.evidence_id=e.evidence_id
                                                      UNION SELECT c.decision_id FROM decision_events c WHERE c.evidence_id=e.evidence_id)
                                AND t.dimension='project' AND t.operator='exact'
                                AND (EXISTS(SELECT 1 FROM commit_log k WHERE k.commit_seq=e.created_commit_seq
                                              AND substr(k.operation_key,1,65)=t.exact_value||':')
                                     OR EXISTS(SELECT 1 FROM observations b CROSS JOIN scope_term s USING(scope_id)
                                               WHERE b.evidence_id=e.evidence_id AND b.observation_kind='{SOURCE_DESCRIPTOR_KIND}'
                                                 AND s.dimension='project' AND s.operator='exact' AND s.exact_value=t.exact_value))))
               AND EXISTS(SELECT 1 FROM object_registry g WHERE g.object_id=e.object_id
                            AND g.object_kind='evidence' AND g.invalidated_commit_seq IS NULL)
               AND NOT EXISTS(SELECT 1 FROM capture_pin_refs r JOIN capture_pins p USING(capture_pin_id)
                              WHERE r.evidence_id=e.evidence_id AND p.pin_kind IN (?2,?3)
                                AND COALESCE(r.released_at,p.released_at,p.purge_degraded_at) IS NULL
                                AND (p.expires_at IS NULL OR p.expires_at>?4))
             ORDER BY e.retain_until,e.evidence_id"
        );
        let of = rusqlite::params![
            crate::HARNESS_CAPTURE_RETENTION_CLASS,
            crate::MEMORY_REVIEWER_EXECUTION_HOLD_KIND,
            crate::MEMORY_REVIEWER_REVIEW_HOLD_KIND,
            now,
        ];
        let is_refused = |id: &String| !crate::is_clean_identity(id);
        self.tx
            .prepare_cached(&sql)
            .and_then(|mut statement| {
                let ids = statement.query_map(of, |row| row.get(0))?;
                let ids = ids.filter(|id| !id.as_ref().is_ok_and(is_refused));
                ids.take(max_rows.get()).collect()
            })
            .map_err(map_sqlite)
    }
}

#[cfg(test)]
mod narrowing_tests {
    use std::num::NonZeroUsize;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    use rusqlite::{Connection, params};

    use super::*;
    use crate::schema::apply_kernel_schema;

    fn detail(identity: &[(&str, &str)]) -> SourceDescriptorDetail {
        SourceDescriptorDetail {
            descriptor_version: SOURCE_DESCRIPTOR_DETAIL_VERSION,
            source_policy: SourceDescriptorPolicy::Native,
            class: OccurrenceClass::RawToolSpans.code().to_owned(),
            identity: identity
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect(),
            revision: "1".to_owned(),
            representation: "tool_output".to_owned(),
            span: None,
            occurrence_id: String::new(),
            occurrence_tuple: Vec::new(),
            lineage_id: String::new(),
            payload_id: String::new(),
            artifact_digest: String::new(),
            evidence_id: String::new(),
            outcome: None,
        }
    }

    /// `may_hold` admits a payload that spells a wanted pair outside its identity, and `holds` decides each admitted row from the decoded identity, by the field's name and position.
    #[test]
    fn holds_decides_each_row_may_hold_admits() {
        let values = ["call-b"];
        let narrowing = Narrowing::new(4, "tool_call_id", &values);
        let pair = serde_json::to_string(&("tool_call_id", "call-b")).unwrap();
        let payload = serde_json::to_vec(&serde_json::json!({ "summary": pair })).unwrap();
        assert!(narrowing.may_hold(&payload));
        assert!(!narrowing.may_hold(br#"{"summary":"call-b"}"#));
        let head = [("project_id", "p"), ("harness", "pi"), ("session_id", "s")];
        let identity = |rest: [(&'static str, &'static str); 2]| {
            let mut fields = head.to_vec();
            fields.extend(rest);
            detail(&fields)
        };
        assert!(narrowing.holds(&identity([
            ("parent_message_id", "m"),
            ("tool_call_id", "call-b")
        ])));
        assert!(!narrowing.holds(&identity([
            ("parent_message_id", "m"),
            ("tool_call_id", "call-other")
        ])));
        assert!(
            !narrowing.holds(&identity([
                ("tool_call_id", "call-b"),
                ("parent_message_id", "m")
            ])),
            "the value in another position"
        );
        assert!(
            !narrowing.holds(&identity([
                ("tool_call_id", "m"),
                ("parent_message_id", "call-b")
            ])),
            "the value under another field"
        );
    }

    /// A single-value page reads only the requested class's index range: the work of a lookup that matches nothing stays flat while the store gains rows of another descriptor class and observations of another kind, both of which carry the looked-up text.
    #[test]
    fn a_single_value_page_does_not_scan_unrelated_history() {
        const SESSION: &str = "ses_wanted";
        let position = OccurrenceClass::Messages
            .identity_fields()
            .iter()
            .position(|name| *name == "session_id")
            .unwrap();
        let mut baseline = None;
        for unrelated in [32, 2_048] {
            let mut conn = Connection::open_in_memory().unwrap();
            conn.pragma_update(None, "foreign_keys", true).unwrap();
            apply_kernel_schema(&mut conn, "00000000000000000000000000000000", 0).unwrap();
            let tx = conn.transaction().unwrap();
            tx.execute_batch(
                "INSERT INTO commit_log VALUES (1,'needle-scan',1,'test','seed','digest',0,'test','test');
                 INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,
                     source_revision,created_commit_seq,sensitivity_class)
                 VALUES ('domain','domain','domain','domain','domain',1,1,'normal'),
                        ('evidence','evidence','domain','artifact','evidence',1,1,'normal');
                 INSERT INTO domains(domain_id,object_id,name,created_commit_seq,sensitivity_class)
                 VALUES ('domain','domain','domain',1,'normal');
                 INSERT INTO evidence_meta(evidence_id,object_id,artifact_reference,artifact_digest,
                     byte_length,media_type,retention_class,provider_egress_class,redaction_metadata,
                     created_commit_seq,sensitivity_class)
                 VALUES ('evidence','evidence','object','digest',1,'text/plain','canonical',
                         'local_only',x'5b5d',1,'normal');",
            )
            .unwrap();
            let insert = |id: &str, class: &str, kind: &str, payload: &str| {
                tx.execute(
                    "INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,
                         source_id,source_revision,created_commit_seq,sensitivity_class)
                     VALUES (?1,'observation','domain',?2,?1,1,1,'normal')",
                    params![id, class],
                )
                .unwrap();
                tx.execute(
                    "INSERT INTO observations(observation_id,object_id,evidence_id,
                         observation_kind,observation_payload,observed_at,created_commit_seq,
                         sensitivity_class)
                     VALUES (?1,?1,'evidence',?2,?3,0,1,'normal')",
                    params![id, kind, payload.as_bytes()],
                )
                .unwrap();
            };
            // A fixed handful of rows in the looked-up class, none holding the value.
            for index in 0..8 {
                insert(
                    &format!("srcdesc:msg{index:06}:1"),
                    "messages",
                    "source_descriptor",
                    "{}",
                );
            }
            // Unrelated history that does hold the value's text.
            let carrying = format!("{{\"detail\":\"{SESSION}\"}}");
            for index in 0..unrelated {
                insert(
                    &format!("srcdesc:doc{index:06}:1"),
                    "repository_documents",
                    "source_descriptor",
                    &carrying,
                );
                insert(
                    &format!("other:{index:06}:1"),
                    "messages",
                    "other",
                    &carrying,
                );
            }
            let steps = Arc::new(AtomicU64::new(0));
            let counter = Arc::clone(&steps);
            tx.progress_handler(
                1,
                Some(move || {
                    counter.fetch_add(1, Ordering::Relaxed);
                    false
                }),
            )
            .unwrap();
            let values = [SESSION];
            let page = Narrowing::new(position, "session_id", &values)
                .page(
                    &tx,
                    OccurrenceClass::Messages,
                    1,
                    None,
                    NonZeroUsize::new(16).unwrap(),
                )
                .unwrap();
            tx.progress_handler(0, None::<fn() -> bool>).unwrap();
            assert!(page.rows.is_empty() && page.next.is_none());
            let steps = steps.load(Ordering::Relaxed);
            eprintln!("single-value page: unrelated={unrelated}, steps={steps}");
            let baseline = *baseline.get_or_insert(steps);
            assert!(
                steps <= baseline * 2,
                "page work grew from {baseline} to {steps} steps with unrelated history"
            );
        }
    }
}
