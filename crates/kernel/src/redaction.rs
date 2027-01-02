use context_core::redaction::{
    Detection, MAX_REDACTABLE_BYTES, RedactionError, detect_windowed_durable_bytes,
    detect_windowed_durable_text, redact_durable_text, redact_windowed_durable_text,
};
use rusqlite::{Transaction, params};

use crate::CachedSql;

use super::{KernelError, map_sqlite};

pub(crate) fn contains_redaction_placeholder(value: &str) -> bool {
    context_core::redaction::contains_redaction_token(value)
        || value.contains(crate::envelope::OPERATOR_REDACTION_PLACEHOLDER)
}

/// Builds SQL equivalent to [`contains_redaction_placeholder`] for `column`, from the same marker constants so the two cannot drift.
/// `column` must be a trusted SQL expression.
pub(crate) fn sql_contains_redaction_placeholder(column: &str) -> String {
    context_core::redaction::REDACTION_TOKEN_MARKERS
        .iter()
        .copied()
        .chain(std::iter::once(
            crate::envelope::OPERATOR_REDACTION_PLACEHOLDER,
        ))
        .map(|marker| format!("instr({column},'{marker}')>0"))
        .collect::<Vec<_>>()
        .join(" OR ")
}

/// Redacted durable text and its detection metadata.
#[derive(Clone)]
pub(super) struct RedactedField {
    /// Text returned by the durable redactor.
    pub text: String,
    /// Detections returned by the durable redactor.
    pub detections: Vec<Detection>,
}

/// Use [`redact`] when input may exceed `MAX_REDACTABLE_BYTES`; `redact_lossy`
/// does not preserve oversized input.
pub(super) fn redact_lossy(value: &str) -> RedactedField {
    let redaction = redact_durable_text(value);
    RedactedField {
        text: redaction.text,
        detections: redaction.detections,
    }
}

/// Artifact payloads may exceed `MAX_REDACTABLE_BYTES`, so they scan in
/// overlapping windows. Unlike [`redact_lossy`], a scan failure is reported
/// rather than replaced by a placeholder: the payload bytes are the artifact,
/// so a placeholder would silently become the stored content.
pub(super) fn redact_payload(
    value: &str,
    max_detections: usize,
) -> Result<RedactedField, RedactionError> {
    redact_windowed_durable_text(value, max_detections).map(|redaction| RedactedField {
        text: redaction.text,
        detections: redaction.detections,
    })
}

/// Whether a payload that will be stored verbatim holds a recognized secret;
/// `Err` means scanning could not prove the payload secret-free.
pub(super) fn payload_has_secret(payload: &[u8]) -> Result<bool, RedactionError> {
    detect_windowed_durable_bytes(payload)
}

/// Redacts input that fits the durable-text size limit.
///
/// Returns [`KernelError::InvalidInput`] when UTF-8 byte length exceeds
/// `MAX_REDACTABLE_BYTES`.
pub(super) fn redact(value: &str) -> Result<RedactedField, KernelError> {
    if value.len() > context_core::redaction::MAX_REDACTABLE_BYTES {
        return Err(KernelError::InvalidInput);
    }
    Ok(redact_lossy(value))
}

/// The text that a write of `value` as a decision's summary or rationale stores: a secret that the durable scan finds stands masked.
///
/// # Errors
///
/// [`KernelError::InvalidInput`] where the write would refuse `value` for its length.
pub fn stored_text(value: &str) -> Result<String, KernelError> {
    Ok(redact(value)?.text)
}

/// Lookup keys, primary keys, and dedup identities must not contain detected secrets because redaction can alias distinct values.
pub(super) fn identity(value: &str) -> Result<String, KernelError> {
    let redaction = redact_durable_text(value);
    if redaction.detections.is_empty() {
        Ok(redaction.text)
    } else {
        Err(KernelError::InvalidInput)
    }
}

/// Whether a writer takes `value` as an id: the secret scan finds nothing in it and could read all of it.
pub fn is_clean_identity(value: &str) -> bool {
    value.len() <= MAX_REDACTABLE_BYTES && detect_windowed_durable_text(value) == Ok(false)
}

/// Returns an [`identity`] in a `RedactedField` so callers can store it beside redacted text without recording redaction rows.
pub(super) fn identity_field(value: &str) -> Result<RedactedField, KernelError> {
    Ok(RedactedField {
        text: identity(value)?,
        detections: Vec::new(),
    })
}

/// Inserts one metadata row per detection in ordinal order.
///
/// Detection offsets and lengths use UTF-8 byte units. Returns
/// [`KernelError::InvalidInput`] if an ordinal or coordinate cannot fit in
/// SQLite's signed integer representation, and maps database failures through
/// `map_sqlite`.
pub(super) fn record(
    tx: &Transaction<'_>,
    owner_kind: &str,
    owner_id: &str,
    field_name: &str,
    field: &RedactedField,
    commit_seq: Option<i64>,
) -> Result<(), KernelError> {
    for (ordinal, detection) in field.detections.iter().enumerate() {
        tx.execute_cached(
            "INSERT INTO durable_text_redactions(
                 owner_kind,owner_id,field_name,detection_ordinal,detector_id,secret_type,
                 source_utf8_offset,source_utf8_length,commit_seq
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                owner_kind,
                owner_id,
                field_name,
                i64::try_from(ordinal).map_err(|_| KernelError::InvalidInput)?,
                detection.detector_id,
                detection.secret_type,
                i64::try_from(detection.offset).map_err(|_| KernelError::InvalidInput)?,
                i64::try_from(detection.length).map_err(|_| KernelError::InvalidInput)?,
                commit_seq,
            ],
        )
        .map_err(map_sqlite)?;
    }
    Ok(())
}

/// A rewrite under a reused owner id collides with `(owner_kind,owner_id,field_name,detection_ordinal)` unless prior rows are cleared first.
pub(super) fn clear_owner_kind(tx: &Transaction<'_>, owner_kind: &str) -> Result<(), KernelError> {
    tx.execute_cached(
        "DELETE FROM durable_text_redactions WHERE owner_kind=?1",
        [owner_kind],
    )
    .map_err(map_sqlite)?;
    Ok(())
}

/// Clears one owner's rows so a reused owner id cannot collide with metadata left by a deleted predecessor.
pub(super) fn clear_owner(
    tx: &Transaction<'_>,
    owner_kind: &str,
    owner_id: &str,
) -> Result<(), KernelError> {
    tx.execute_cached(
        "DELETE FROM durable_text_redactions WHERE owner_kind=?1 AND owner_id=?2",
        [owner_kind, owner_id],
    )
    .map_err(map_sqlite)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_identity_verdict_matches_identity() {
        let at_limit = "a".repeat(MAX_REDACTABLE_BYTES);
        let over_limit = "a".repeat(MAX_REDACTABLE_BYTES + 1);
        let keyed = format!("api_key={}", "Zx81".repeat(8));
        let password = format!("password={}", "hunter2".repeat(3));
        let inputs = [
            "",
            " ",
            "domain-main",
            "anchor:capture:0123456789abcdef:0123456789abcdef0123456789abcdef01234567",
            "0123456789abcdef0123456789abcdef01234567",
            "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678",
            "prefix sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678 suffix",
            "AKIAIOSFODNN7EXAMPLE",
            "ghp_abcdefghijklmnopqrstuvwxyzABCDEF0123",
            &keyed,
            &password,
            "token",
            "ünïcödé-ïdéntïty",
            &at_limit,
            &over_limit,
        ];
        for input in inputs {
            assert_eq!(
                is_clean_identity(input),
                identity(input).is_ok(),
                "verdicts differ for an input of {} bytes",
                input.len()
            );
        }
        assert!(is_clean_identity("domain-main"));
        assert!(is_clean_identity(&at_limit));
        assert!(!is_clean_identity(inputs[5]));
        assert!(!is_clean_identity(&keyed));
        assert!(!is_clean_identity(&password));
        assert!(!is_clean_identity(&over_limit));
    }
}
