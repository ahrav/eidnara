//! Answers are open: decoding ignores unknown fields and capabilities, and each unknown word decodes to the
//! fallback the contract states for it.

use serde::de::{DeserializeOwned, Error as _, IgnoredAny};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use crate::{MAX_LINE_BYTES, Operation};

/// Decodes one answer line, given with or without its line feed; `None` when the line holds [`MAX_LINE_BYTES`]
/// bytes or more before its line feed, holds a line feed within it, or is not an answer of this type. A client
/// discards such a line. A client decodes answers with this function from the line's own bytes. The derived
/// `Deserialize` of the answer types is its last step and does not keep these rules as a set: alone it reads an
/// object from a JSON array, a `null` `request_id` as absent, and a refusal whose `versions` do not decode as the
/// body beside it.
///
/// The value of an unknown member is passed over unread at every depth; the name of every member of an object
/// the decoder reads is read as text. A value of another JSON kind than the defined one, among scalar, list
/// and object, and a number outside the representable JSON range read as `null`. At a member defined as a number or a
/// boolean, the decoder preserves a valid Unicode string, and typed decoding fails if the answer reads that member; a
/// quoted value with a lone surrogate escape reads as `null`. Where the answer reads that member, `null` there fails
/// the typed decode too. A capability entry that is no object, lacks `source` or `operations`, or holds a defined
/// member with no value of its type, a `candidates` member that is such a string or `null` among them, is dropped
/// from the capabilities alone, and the answer still decodes.
/// A defined string or a read member name that is no Unicode text, a defined member that appears twice, and a
/// present `request_id` or `refusal` that is not a string make the line undecodable, and so does a line that
/// holds neither. A line that holds `refusal` is read from `request_id`, `refusal` and `versions` alone: these are
/// its defined members, every other member is unknown there, and `versions` that do not decode read as absent.
pub fn decode_answer<T: Answer>(line: &[u8]) -> Option<T> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    if line.len() >= MAX_LINE_BYTES || line.contains(&b'\n') {
        return None;
    }
    let entries = members(std::str::from_utf8(line).ok()?)?;
    let refused = entries.iter().any(|(name, _)| name == "refusal");
    let mut known = known_members(entries, if refused { REFUSAL } else { T::SHAPE })?;
    if known.get("request_id").is_some_and(|id| !id.is_string()) {
        return None;
    }
    if refused {
        // Versions that do not decode are no value.
        known.retain(|name, value| name != "versions" || Vec::<u32>::deserialize(&*value).is_ok());
    } else if !known.contains_key("request_id") {
        return None;
    }
    serde_json::from_value(Value::Object(known)).ok()
}

/// One of the three answer types, `BindAnswer`, `FindAnswer` and `ReadAnswer`; no other crate implements it.
/// A line's own bytes decode to one through [`decode_answer`], the one entry point for answers.
pub trait Answer: DeserializeOwned + Sealed {}

impl Answer for BindAnswer {}
impl Answer for FindAnswer {}
impl Answer for ReadAnswer {}

pub trait Sealed {
    /// The members the type's `Deserialize` reads on a line with no `refusal`, at every depth; it changes with it.
    const SHAPE: Fields;
}

/// The members of an object that a decoder reads, each with its shape.
pub(crate) type Fields = &'static [(&'static str, Shape)];

/// `Scalar` covers JSON strings, numbers, booleans, and `null`; `Plain` is a scalar defined as a number or a
/// boolean, where a string is no value whatever it holds.
pub enum Shape {
    Scalar,
    Plain,
    List(&'static Shape),
    Object(Fields),
}

/// The members a line that holds `refusal` is read from.
const REFUSAL: Fields = &[
    ("request_id", Shape::Scalar),
    ("refusal", Shape::Scalar),
    ("versions", Shape::List(&Shape::Plain)),
];

const CAPABILITY: Shape = Shape::Object(&[
    ("source", Shape::Scalar),
    ("operations", Shape::List(&Shape::Scalar)),
    ("candidates", Shape::Plain),
]);

const BINDING_SCOPE: Shape =
    Shape::Object(&[("workspace", Shape::Scalar), ("principal", Shape::Scalar)]);

const FIND_RESULT: Shape = Shape::Object(&[
    ("source", Shape::Scalar),
    ("key", Shape::Scalar),
    ("revision", Shape::Plain),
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
    const SHAPE: Fields = &[
        ("request_id", Shape::Scalar),
        ("version", Shape::Plain),
        ("handle", Shape::Scalar),
        ("capabilities", Shape::List(&CAPABILITY)),
        ("scope", BINDING_SCOPE),
    ];
}

impl Sealed for FindAnswer {
    const SHAPE: Fields = &[
        ("request_id", Shape::Scalar),
        ("results", Shape::List(&FIND_RESULT)),
        ("sources", Shape::List(&SOURCE_REPORT)),
    ];
}

impl Sealed for ReadAnswer {
    const SHAPE: Fields = &[
        ("request_id", Shape::Scalar),
        ("outcome", Shape::Scalar),
        ("revision", Shape::Plain),
        ("key", Shape::Scalar),
        ("content", CONTENT),
        ("provenance", PROVENANCE),
    ];
}

/// Keeps the members that `members` names, each as its shape reads it; `None` where one appears twice.
pub(crate) fn known_members(
    entries: Vec<(String, &str)>,
    members: Fields,
) -> Option<Map<String, Value>> {
    let mut object = Map::new();
    for (name, value) in entries {
        let Some((_, member)) = members.iter().find(|(known, _)| *known == name) else {
            continue;
        };
        if object.insert(name, known_value(value, member)?).is_some() {
            return None;
        }
    }
    Some(object)
}

/// Reads a value as `shape` defines it.
fn known_value(text: &str, shape: &Shape) -> Option<Value> {
    let first = text.trim_start().bytes().next();
    match (shape, first) {
        (Shape::Object(fields), Some(b'{')) => {
            known_members(members(text)?, fields).map(Value::Object)
        }
        (Shape::List(entry), Some(b'[')) => {
            let mut entries = Vec::new();
            parts(text, ('[', ']'), |rest| {
                let (value, behind) = value(rest)?;
                entries.push(known_value(value, entry)?);
                Some(behind)
            })?;
            Some(Value::Array(entries))
        }
        (Shape::Scalar | Shape::Plain, Some(b'{' | b'['))
        | (Shape::Object(_) | Shape::List(_), _) => Some(Value::Null),
        (Shape::Scalar, Some(b'"')) => serde_json::from_str(text).ok(),
        (Shape::Scalar | Shape::Plain, _) => {
            Some(serde_json::from_str(text).unwrap_or(Value::Null))
        }
    }
}

/// JSON's white space.
const SPACE: [char; 4] = [' ', '\n', '\t', '\r'];

/// The members of the JSON object `text`, in the line's order: each name read as text, beside its value's own
/// text. `None` where `text` is not one object with white space alone around it. The decoder splits the text
/// itself and holds no raw value of the JSON library, whose capture refuses, from one release on, an object that
/// its private marker names.
pub(crate) fn members(text: &str) -> Option<Vec<(String, &str)>> {
    let mut entries = Vec::new();
    parts(text, ('{', '}'), |rest| {
        let (name, behind) = leading::<String>(rest)?;
        let behind = behind.trim_start_matches(SPACE).strip_prefix(':')?;
        let (value, behind) = value(behind.trim_start_matches(SPACE))?;
        entries.push((name, value));
        Some(behind)
    })?;
    Some(entries)
}

/// Walks one JSON object or list, whose opening and closing marks are `marks`: `part` reads one part from the
/// start of the text it is given and returns the text behind it. `None` where `text` is not the opening mark,
/// parts with a comma between each two, the closing mark, and white space alone around them.
fn parts<'a>(
    text: &'a str,
    marks: (char, char),
    mut part: impl FnMut(&'a str) -> Option<&'a str>,
) -> Option<()> {
    let inside = text.trim_start_matches(SPACE).strip_prefix(marks.0)?;
    let mut rest = inside.trim_start_matches(SPACE);
    if !rest.starts_with(marks.1) {
        loop {
            rest = part(rest)?.trim_start_matches(SPACE);
            match rest.strip_prefix(',') {
                Some(more) => rest = more.trim_start_matches(SPACE),
                None => break,
            }
        }
    }
    let behind = rest.strip_prefix(marks.1)?;
    behind.trim_start_matches(SPACE).is_empty().then_some(())
}

/// The text of the JSON value that `text` starts with, and the text behind it. The value is passed over as an
/// ignored value is, so nothing in it is read.
fn value(text: &str) -> Option<(&str, &str)> {
    let (IgnoredAny, behind) = leading(text)?;
    Some(text.split_at(text.len() - behind.len()))
}

/// The JSON value that `text` starts with, read as `T`, and the text behind it.
fn leading<'a, T: Deserialize<'a>>(text: &'a str) -> Option<(T, &'a str)> {
    let mut values = serde_json::Deserializer::from_str(text).into_iter::<T>();
    let value = values.next()?.ok()?;
    Some((value, &text[values.byte_offset()..]))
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
    /// A running daemon answered the gateway and gave it no connection; in release 1, as a rule, because every
    /// connection of the daemon is in use; in release 1 also where the gateway's own process fails to set up the
    /// connection the daemon granted.
    DaemonBusy,
    /// Decoded from a refusal word this crate does not know, and on Find and Read from every word but
    /// `malformed_request`; a client reads it as not retryable. It is never encoded.
    #[serde(other, skip_serializing)]
    Unrecognized,
}

impl Refusal {
    pub fn retryable(self) -> bool {
        matches!(self, Self::DaemonUnreachable | Self::DaemonBusy)
    }
}

/// Bind's answer. A line's own bytes decode to it through [`decode_answer`] alone.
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
    /// A bound Bind: an answer with no `refusal`. `request_id` and `version` keep their names, types and meanings
    /// in every version. A host takes no binding of a `version` it did not offer; the decoder holds no offer.
    Bound {
        version: u32,
        handle: String,
        #[serde(deserialize_with = "known")]
        capabilities: Vec<Capability>,
        scope: BindingScope,
    },
}

/// The debug form of a bound answer prints a fixed word in place of the handle; every other field is printed.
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

/// The debug form prints a fixed word in place of the workspace id, and the principal as it is.
impl std::fmt::Debug for BindingScope {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BindingScope")
            .field("workspace", &format_args!("redacted"))
            .field("principal", &self.principal)
            .finish()
    }
}

/// Find's answer. A line's own bytes decode to it through [`decode_answer`] alone.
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
    /// The source's entries, by source, key and revision in their order, are those a ranking of all its served
    /// records visible to the binding in the state searched, beside the other sources' records as the provider
    /// ranked those, gives within the request's limit, with the expiry rule applied before the cut. A label is
    /// taken when the answer is made and is no part of that comparison.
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
    /// The provider reached its scan bound and cannot vouch that its results equal a full read's.
    ScanBound,
    /// The deadline ended the work after at least one page was read.
    Deadline,
    /// A record that was visible to the binding in the state searched and that the scan reached could not be
    /// resolved, a result of that state was left out under the rule of one state, or a page after the first failed,
    /// while the store still answered, for another reason than the deadline.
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

/// Read's answer. A line's own bytes decode to it through [`decode_answer`] alone.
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

/// A memory's text, as its writer chose it. The derived `Debug` prints it, so a provider keeps it out of its log.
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
