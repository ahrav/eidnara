//! Answers are open: decoding ignores unknown fields and capabilities, and each unknown word decodes to the
//! fallback the contract states for it.

use serde::de::{DeserializeOwned, Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;
use serde_json::{Map, Value};

use crate::{MAX_LINE_BYTES, Operation};

/// Decodes one answer line, given with or without its line feed; `None` when the line holds [`MAX_LINE_BYTES`]
/// bytes or more before its line feed, holds a line feed within it, or is not an answer of this type. A client
/// discards such a line. A client decodes answers with this function from the line's own bytes: the derived
/// `Deserialize` of the answer types is its last step and keeps none of the rules below.
///
/// Unknown members are passed over unread at every depth. An object or a list where a scalar is defined, a
/// scalar where an object or a list is defined, and a number no JSON value holds read as `null`. A defined string
/// that is no Unicode text, a defined member that appears twice, and a present `request_id` or `refusal` that is
/// not a string make the line undecodable, and so does a line with no `request_id` that holds no `refusal`. A line
/// that holds a string `refusal` is read from `request_id`,
/// `refusal` and `versions` alone, and `versions` that do not decode read as absent.
pub fn decode_answer<T: Answer>(line: &[u8]) -> Option<T> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    if line.len() >= MAX_LINE_BYTES || line.contains(&b'\n') {
        return None;
    }
    let mut known = known_members(std::str::from_utf8(line).ok()?, T::SHAPE)?;
    let members = known.as_object_mut()?;
    if members.get("request_id").is_some_and(|id| !id.is_string()) {
        return None;
    }
    if let Some(refusal) = members.get("refusal") {
        if !refusal.is_string() {
            return None;
        }
        // No member beside these makes a refusal read as another answer, and versions that do not decode are
        // no value.
        members.retain(|name, _| matches!(name.as_str(), "request_id" | "refusal" | "versions"));
        if members
            .get("versions")
            .is_some_and(|versions| Vec::<u32>::deserialize(versions).is_err())
        {
            members.remove("versions");
        }
    } else if !members.contains_key("request_id") {
        return None;
    }
    serde_json::from_value(known).ok()
}

/// One of the three answer types, `BindAnswer`, `FindAnswer` and `ReadAnswer`; no other crate implements it.
pub trait Answer: DeserializeOwned + Sealed {}

impl Answer for BindAnswer {}
impl Answer for FindAnswer {}
impl Answer for ReadAnswer {}

pub trait Sealed {
    /// Every member the type's `Deserialize` reads, at every depth; it changes together with the type.
    const SHAPE: &'static Shape;
}

/// `Scalar` covers JSON strings, numbers, booleans, and `null`.
pub enum Shape {
    Scalar,
    List(&'static Shape),
    Object(&'static [(&'static str, Shape)]),
}

const SCALARS: Shape = Shape::List(&Shape::Scalar);

const CAPABILITY: Shape = Shape::Object(&[
    ("source", Shape::Scalar),
    ("operations", SCALARS),
    ("candidates", Shape::Scalar),
]);

const BINDING_SCOPE: Shape =
    Shape::Object(&[("workspace", Shape::Scalar), ("principal", Shape::Scalar)]);

const FIND_RESULT: Shape = Shape::Object(&[
    ("source", Shape::Scalar),
    ("key", Shape::Scalar),
    ("revision", Shape::Scalar),
    ("label", Shape::Scalar),
]);

const SOURCE_REPORT: Shape = Shape::Object(&[
    ("source", Shape::Scalar),
    ("outcome", Shape::Scalar),
    ("gap", Shape::Scalar),
    ("freshness", Shape::Scalar),
]);

const CONTENT: Shape = Shape::Object(&[
    ("category", Shape::Scalar),
    ("summary", Shape::Scalar),
    ("rationale", Shape::Scalar),
]);

const PROVENANCE: Shape = Shape::Object(&[
    ("source_kind", Shape::Scalar),
    ("lineage", Shape::Scalar),
    ("label", Shape::Scalar),
    ("scope", Shape::Scalar),
]);

impl Sealed for BindAnswer {
    const SHAPE: &'static Shape = &Shape::Object(&[
        ("request_id", Shape::Scalar),
        ("refusal", Shape::Scalar),
        ("versions", SCALARS),
        ("version", Shape::Scalar),
        ("handle", Shape::Scalar),
        ("capabilities", Shape::List(&CAPABILITY)),
        ("scope", BINDING_SCOPE),
    ]);
}

impl Sealed for FindAnswer {
    const SHAPE: &'static Shape = &Shape::Object(&[
        ("request_id", Shape::Scalar),
        ("refusal", Shape::Scalar),
        ("results", Shape::List(&FIND_RESULT)),
        ("sources", Shape::List(&SOURCE_REPORT)),
    ]);
}

impl Sealed for ReadAnswer {
    const SHAPE: &'static Shape = &Shape::Object(&[
        ("request_id", Shape::Scalar),
        ("refusal", Shape::Scalar),
        ("outcome", Shape::Scalar),
        ("revision", Shape::Scalar),
        ("key", Shape::Scalar),
        ("content", CONTENT),
        ("provenance", PROVENANCE),
    ]);
}

/// `known_members` retains only the members that `shape` names.
fn known_members(text: &str, shape: &Shape) -> Option<Value> {
    let first = text.trim_start().bytes().next();
    match (shape, first) {
        (Shape::Object(members), Some(b'{')) => {
            let Members(entries) = serde_json::from_str(text).ok()?;
            let mut object = Map::new();
            for (name, value) in entries {
                let Some((_, member)) = members.iter().find(|(known, _)| *known == name) else {
                    continue;
                };
                if object
                    .insert(name, known_members(value.get(), member)?)
                    .is_some()
                {
                    return None;
                }
            }
            Some(Value::Object(object))
        }
        (Shape::List(entry), Some(b'[')) => {
            let entries: Vec<&RawValue> = serde_json::from_str(text).ok()?;
            entries
                .iter()
                .map(|value| known_members(value.get(), entry))
                .collect::<Option<Vec<_>>>()
                .map(Value::Array)
        }
        (Shape::Scalar, Some(b'{' | b'[')) | (Shape::Object(_) | Shape::List(_), _) => {
            Some(Value::Null)
        }
        (Shape::Scalar, Some(b'"')) => serde_json::from_str(text).ok(),
        (Shape::Scalar, _) => Some(serde_json::from_str(text).unwrap_or(Value::Null)),
    }
}

struct Members<'a>(Vec<(String, &'a RawValue)>);

impl<'de> Deserialize<'de> for Members<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct MembersVisitor;
        impl<'de> Visitor<'de> for MembersVisitor {
            type Value = Members<'de>;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("an answer object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Members<'de>, A::Error> {
                let mut entries = Vec::new();
                while let Some(entry) = map.next_entry::<String, &'de RawValue>()? {
                    entries.push(entry);
                }
                Ok(Members(entries))
            }
        }
        deserializer.deserialize_map(MembersVisitor)
    }
}

/// A refusal word. A provider sends the defined words alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Refusal {
    UnsupportedVersion,
    MalformedRequest,
    DirectoryUnresolved,
    ReservedPathPresent,
    DaemonUnreachable,
    AlreadyBound,
    /// Decoded from a refusal word this crate does not know, and on Find and Read from every word but
    /// `malformed_request`; a client reads it as not retryable. It is never encoded.
    #[serde(other, skip_serializing)]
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

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BindBody {
    /// A refused Bind. `refusal`, its word `unsupported_version` and `versions` keep their names, types and
    /// meanings in every version, so a host of any version learns from them which versions a build serves.
    Refused {
        #[serde(deserialize_with = "word")]
        refusal: Refusal,
        /// With `unsupported_version`, the versions the build serves.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        versions: Option<Vec<u32>>,
    },
    Bound {
        version: u32,
        handle: String,
        #[serde(deserialize_with = "known")]
        capabilities: Vec<Capability>,
        scope: BindingScope,
    },
}

/// The debug form prints a fixed word for the handle, which a diagnostic never holds.
impl std::fmt::Debug for BindBody {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused { refusal, versions } => formatter
                .debug_struct("Refused")
                .field("refusal", refusal)
                .field("versions", versions)
                .finish(),
            Self::Bound {
                version,
                capabilities,
                scope,
                ..
            } => formatter
                .debug_struct("Bound")
                .field("version", version)
                .field("handle", &format_args!("redacted"))
                .field("capabilities", capabilities)
                .field("scope", scope)
                .finish(),
        }
    }
}

/// A source the build serves and the operations it serves there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability {
    pub source: String,
    #[serde(deserialize_with = "known_words")]
    pub operations: Vec<Operation>,
    /// Whether a Find of this source takes `candidates`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub candidates: bool,
}

/// The scope a binding grants: one workspace, as one principal.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BindingScope {
    pub workspace: String,
    pub principal: String,
}

/// The debug form prints a fixed word for the workspace id, which a diagnostic never holds.
impl std::fmt::Debug for BindingScope {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BindingScope")
            .field("workspace", &format_args!("redacted"))
            .field("principal", &self.principal)
            .finish()
    }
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
        #[serde(deserialize_with = "request_refusal")]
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
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "word"
    )]
    pub label: Option<Label>,
}

/// What a Find did with one requested source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceReport {
    pub source: String,
    #[serde(flatten, deserialize_with = "outcome_word")]
    pub coverage: Coverage,
}

/// A source's outcome word, carried in `outcome`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Coverage {
    /// The source's entries, in their order, are those a ranking of all its served records visible to the
    /// binding in the state searched, beside the other sources' records as the provider ranked those, gives
    /// within the request's limit, with the expiry rule applied before the cut.
    Complete {
        #[serde(deserialize_with = "word")]
        freshness: Freshness,
    },
    /// The provider does not vouch that its results equal a full read's, for the one reason `gap` names, so
    /// more records may match.
    Partial {
        #[serde(deserialize_with = "word")]
        gap: Gap,
        #[serde(deserialize_with = "word")]
        freshness: Freshness,
    },
    /// Bind's `sources` does not list the source, the build does not serve it or serves it for another operation
    /// than Find, or, for every source, the handle is unknown, no Bind came first or the binding allows no Find.
    Denied,
    /// Decoded also from an outcome word this crate does not know.
    #[serde(other)]
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Gap {
    ScanBound,
    Deadline,
    ReadInterrupted,
    /// Decoded from a gap word this crate does not know, so the coverage stays partial. It is never encoded.
    #[serde(other, skip_serializing)]
    Unrecognized,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Freshness {
    Current,
    /// Decoded also from a freshness word this crate does not know, which reads as not current.
    #[serde(other)]
    Stale,
}

/// The caution the store serves a record with; a record with no caution carries no label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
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
    #[serde(flatten, deserialize_with = "outcome_word")]
    pub body: ReadBody,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReadBody {
    Refused {
        #[serde(deserialize_with = "request_refusal")]
        refusal: Refusal,
    },
    Answered(ReadOutcome),
}

/// Read's outcome word, carried in `outcome`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
#[non_exhaustive]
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
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "word"
    )]
    pub label: Option<Label>,
    #[serde(deserialize_with = "word")]
    pub scope: Scope,
}

/// The part of the binding's scope a record belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Scope {
    /// The workspace, shared by every principal bound to it.
    Workspace,
    /// Decoded from a scope word this crate does not know; the caller shares the record no further than the
    /// binding. It is never encoded.
    #[serde(other, skip_serializing)]
    Unrecognized,
}

/// Keeps each entry of a list that decodes and drops every other entry.
fn known<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    let entries = Vec::<Value>::deserialize(deserializer)?;
    Ok(entries
        .into_iter()
        .filter_map(|entry| serde_json::from_value(entry).ok())
        .collect())
}

/// Decodes a word only from a JSON string, so that no other value reads as a word; serde would read `{"w":null}`
/// as the word `w`. An optional word decodes the same way, so a present `null` is no word either.
fn word<'de, D: Deserializer<'de>, T: DeserializeOwned>(deserializer: D) -> Result<T, D::Error> {
    let word = String::deserialize(deserializer)?;
    serde_json::from_value(Value::String(word)).map_err(D::Error::custom)
}

fn request_refusal<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Refusal, D::Error> {
    word(deserializer).map(|refusal| match refusal {
        Refusal::MalformedRequest => refusal,
        _ => Refusal::Unrecognized,
    })
}

/// Keeps each string of a list that is a known word and drops every other entry.
fn known_words<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    let entries = Vec::<Value>::deserialize(deserializer)?;
    Ok(entries
        .into_iter()
        .filter(Value::is_string)
        .filter_map(|entry| serde_json::from_value(entry).ok())
        .collect())
}

/// Decodes an object tagged by `outcome` after reading an `outcome` that is not a string as `unavailable`: serde
/// would read a number as the index of a variant.
fn outcome_word<'de, D: Deserializer<'de>, T: DeserializeOwned>(
    deserializer: D,
) -> Result<T, D::Error> {
    let mut object = Map::<String, Value>::deserialize(deserializer)?;
    if let Some(outcome) = object.get_mut("outcome")
        && !outcome.is_string()
    {
        *outcome = Value::from("unavailable");
    }
    serde_json::from_value(Value::Object(object)).map_err(D::Error::custom)
}
