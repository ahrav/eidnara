//! Answers are open: decoding ignores unknown fields and capabilities, and each unknown word decodes to the
//! fallback the contract states for it.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

use crate::{MAX_LINE_BYTES, Operation};

/// Decodes one answer line, given without its newline; `None` when the line is over [`MAX_LINE_BYTES`] or is
/// not an answer of this type. A client discards such a line.
pub fn decode_answer<T: DeserializeOwned>(line: &[u8]) -> Option<T> {
    if line.len() >= MAX_LINE_BYTES {
        return None;
    }
    serde_json::from_slice(line).ok()
}

/// A refusal word. A provider sends the defined words alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    UnsupportedVersion,
    MalformedRequest,
    DirectoryUnresolved,
    ReservedPathPresent,
    DaemonUnreachable,
    AlreadyBound,
    /// Decoded from a refusal word this crate does not know, which a client reads as not retryable.
    #[serde(other)]
    Unrecognized,
}

impl Refusal {
    /// Whether the same request may succeed when sent again later.
    pub fn retryable(self) -> bool {
        self == Self::DaemonUnreachable
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindAnswer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(flatten)]
    pub body: BindBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BindBody {
    Refused {
        refusal: Refusal,
        /// With `unsupported_version`, the versions the build serves.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        versions: Option<Vec<u32>>,
    },
    Bound {
        version: u32,
        handle: String,
        #[serde(deserialize_with = "known_capabilities")]
        capabilities: Vec<Capability>,
        scope: BindingScope,
    },
}

/// A source the build serves to this binding and the operations it serves there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub source: String,
    #[serde(deserialize_with = "known_operations")]
    pub operations: Vec<Operation>,
    /// Whether a Find of this source takes `candidates`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub candidates: bool,
}

/// The scope a binding grants: one workspace, as one principal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindingScope {
    pub workspace: String,
    pub principal: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindAnswer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(flatten)]
    pub body: FindBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FindBody {
    Refused {
        refusal: Refusal,
    },
    /// Results in rank order, and one report for each requested source.
    Found {
        results: Vec<FindResult>,
        sources: Vec<SourceReport>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FindResult {
    pub source: String,
    pub key: String,
    pub revision: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
}

/// What a Find did with one requested source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceReport {
    pub source: String,
    #[serde(flatten)]
    pub coverage: Coverage,
}

/// A source's outcome word, carried in `outcome`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum Coverage {
    /// Every record of the source visible to the binding was read.
    Complete {
        #[serde(default)]
        freshness: Freshness,
    },
    /// Some visible records were not read, for the reason `gap` names.
    Partial {
        #[serde(default)]
        gap: Gap,
        #[serde(default)]
        freshness: Freshness,
    },
    /// The binding does not allow the source, or the build does not serve it.
    Denied,
    /// Decoded also from an outcome word this crate does not know.
    #[serde(other)]
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gap {
    ScanBound,
    Deadline,
    ReadInterrupted,
    /// Decoded from a gap word this crate does not know, or from a partial report with no gap; the coverage
    /// stays partial.
    #[default]
    #[serde(other)]
    Unrecognized,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Freshness {
    Current,
    /// Decoded also from a freshness word this crate does not know, or from a report with none: not current.
    #[default]
    #[serde(other)]
    Stale,
}

/// The caution the store serves a record with; a record with no caution carries no label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Label {
    Inferred,
    Outdated,
    /// Decoded also from a label word this crate does not know.
    #[serde(other)]
    Disputed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadAnswer {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(flatten)]
    pub body: ReadBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReadBody {
    Refused { refusal: Refusal },
    Answered(ReadOutcome),
}

/// Read's outcome word, carried in `outcome`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum ReadOutcome {
    /// The key is current at the revision the caller holds.
    Content {
        revision: u64,
        content: MemoryContent,
        provenance: Provenance,
    },
    /// The memory is current under this key and revision; the key may differ from the one asked for.
    Changed {
        key: String,
        revision: u64,
    },
    Missing,
    Denied,
    /// Decoded also from an outcome word this crate does not know.
    #[serde(other)]
    Unavailable,
}

/// A memory's text, as its writer chose it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryContent {
    pub category: String,
    pub summary: String,
    pub rationale: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    /// The kind of writer that recorded the memory, as the writer named it.
    pub source_kind: String,
    /// The lineage name the writer chose.
    pub lineage: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
    pub scope: Scope,
}

/// The part of the binding's scope a record belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// The workspace, shared by every principal bound to it.
    Workspace,
    /// Decoded from a scope word this crate does not know; the caller shares the record no further than the
    /// binding.
    #[serde(other)]
    Unrecognized,
}

/// Keeps each capability that decodes and drops every other entry.
fn known_capabilities<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<Capability>, D::Error> {
    let entries = Vec::<serde_json::Value>::deserialize(deserializer)?;
    Ok(entries
        .into_iter()
        .filter_map(|entry| serde_json::from_value(entry).ok())
        .collect())
}

/// Keeps each operation word this crate knows and drops every other entry.
fn known_operations<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<Operation>, D::Error> {
    let entries = Vec::<serde_json::Value>::deserialize(deserializer)?;
    Ok(entries
        .into_iter()
        .filter_map(|entry| serde_json::from_value(entry).ok())
        .collect())
}
