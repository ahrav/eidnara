//! Requests are closed: a line decodes only when it holds exactly the fields the contract defines, each within
//! its bounds. Bind's `sources` and `operations`, a Find's `sources` and a Read's `source` take any word of the
//! name form, and a candidate's source is one of its Find's sources.

use std::collections::HashSet;

use serde::de::{Error as _, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::{
    CONTENT_BYTES, DEADLINE_MS, HANDLE_BYTES, KEY_BYTES, LIMIT, MAX_CANDIDATE_FIELDS,
    MAX_CANDIDATE_FIELDS_TOTAL_BYTES, MAX_CANDIDATES, MAX_DIRECTORY_BYTES, MAX_LINE_BYTES,
    MAX_LIST_ENTRIES, MAX_QUERY_BYTES, MAX_REVISION, NAME_BYTES, REQUEST_ID_BYTES, WORD_BYTES,
};

/// One request line: a JSON object with one member, named for the operation, whose value is its request.
///
/// [`decode_request`] is the one entry point that checks a line's shape and ranges. The derived `Deserialize` of
/// these types checks field names, JSON types and that no list the contract bounds holds more entries than its
/// bound, but no other range, and it also reads a struct from a JSON array, so a provider decodes request lines
/// through `decode_request`. The derived `Debug` of a request and of a candidate prints the handle, the query, the
/// workspace id and the fields it holds, so a provider keeps it out of its log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Request {
    Bind(BindRequest),
    Find(FindRequest),
    Read(ReadRequest),
}

/// The trusted host's request for a binding. Its fields stay the same in every version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindRequest {
    pub request_id: String,
    /// The contract versions the host supports.
    #[serde(deserialize_with = "bounded::<MAX_LIST_ENTRIES, _, _>")]
    pub versions: Vec<u32>,
    /// The host's stable id for the workspace.
    pub workspace: String,
    pub principal: String,
    pub host_session: String,
    /// The sources the host allows this binding.
    #[serde(deserialize_with = "bounded::<MAX_LIST_ENTRIES, _, _>")]
    pub sources: Vec<String>,
    /// The operations the host allows this binding: words of the source-name form. A word the build does not
    /// know is allowed here and served nowhere, so a host that knows a later build's words can bind to any build.
    #[serde(deserialize_with = "bounded::<MAX_LIST_ENTRIES, _, _>")]
    pub operations: Vec<String>,
    /// Where the host's session runs. Without `existing_project` it identifies nothing and nothing of it reaches
    /// the daemon; with it, it names the existing project the binding reaches, so a host sets both from its own
    /// trusted configuration.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub directory: Option<String>,
    /// The statement that the workspace is the existing project at `directory`. Only `true` maps; a `false` on
    /// the line reads as absent, so it encodes as absent.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub existing_project: bool,
}

/// An operation a build serves for a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Operation {
    Find,
    Read,
}

impl Operation {
    /// The operation's word on the line.
    pub fn word(self) -> &'static str {
        match self {
            Self::Find => "find",
            Self::Read => "read",
        }
    }
}

impl BindRequest {
    /// Whether the host allows this binding the operation.
    pub fn allows(&self, operation: Operation) -> bool {
        self.operations.iter().any(|word| word == operation.word())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindRequest {
    pub request_id: String,
    pub handle: String,
    pub query: String,
    #[serde(deserialize_with = "bounded::<MAX_LIST_ENTRIES, _, _>")]
    pub sources: Vec<String>,
    pub limit: u32,
    pub deadline_ms: u32,
    /// Records of a source the host owns, ranked against the query and kept nowhere. `None`, the absent member, is
    /// no candidates. A provider refuses a present member, an empty list among them, with `malformed_request` where
    /// an entry names a source its capabilities do not list with `candidates: true` or where none of `sources` is
    /// listed so; the decoder holds no capabilities and leaves that check to the provider.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present_bounded::<MAX_CANDIDATES, _, _>"
    )]
    pub candidates: Option<Vec<Candidate>>,
    /// The bytes of content the caller asks the results to carry, in rank order: a result's record is attached
    /// while the UTF-8 bytes of its three text fields, its source kind and its lineage fit what is left of this
    /// budget. `None`, the absent member, asks for none. A client sends the member only where Bind's capabilities
    /// list `content: true` for a requested source; a provider whose build does not define it refuses the line.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub content_bytes: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Candidate {
    /// One of the Find's sources.
    pub source: String,
    pub key: String,
    pub revision: u64,
    /// The text the query is matched against.
    #[serde(deserialize_with = "bounded::<MAX_CANDIDATE_FIELDS, _, _>")]
    pub fields: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadRequest {
    pub request_id: String,
    pub handle: String,
    pub source: String,
    pub key: String,
    /// The revision the caller holds for the key.
    pub revision: u64,
    pub deadline_ms: u32,
}

/// A refused request line. The refusal word is `malformed_request`, and the request id is the line's own
/// when the line yielded a valid one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Malformed {
    pub request_id: Option<String>,
}

/// Decodes one request line, given with or without its line feed.
///
/// A line of [`MAX_LINE_BYTES`] bytes or more before its line feed, one that holds a line feed within it, or one
/// that is not UTF-8, is refused unread, so its refusal carries no request id. Every other line is refused when it
/// does not parse as exactly one request object, when a field is unknown, repeated, missing or of another JSON
/// type, when a number is not an integer, or when a value is out of range. A list that the contract bounds is
/// refused at its first entry past the bound, so the decode keeps no more of it than the bound. The provider then
/// refuses a present `candidates`, an empty list among them, where an entry's source or every requested source lacks
/// `candidates: true`, before it weighs the handle, and a present `content_bytes`, a prototype's member, where no
/// requested source lists `content: true`.
pub fn decode_request(line: &[u8]) -> Result<Request, Malformed> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    if line.len() >= MAX_LINE_BYTES || line.contains(&b'\n') || std::str::from_utf8(line).is_err() {
        return Err(Malformed { request_id: None });
    }
    let refused = || Malformed {
        request_id: loose_request_id(line),
    };
    let request = serde_json::from_slice::<Request>(line).map_err(|_| refused())?;
    // The bounds come first, since they bound the comparison below.
    if !request.in_range() {
        return Err(refused());
    }
    // The derive also reads a struct from a JSON array, so the request must encode back to the line's value,
    // less a `false` statement, which reads as absent and so encodes as absent.
    let same_form = serde_json::from_slice::<Value>(line).is_ok_and(|mut value| {
        if let Some(body) = value.get_mut("bind").and_then(Value::as_object_mut)
            && body.get("existing_project") == Some(&Value::Bool(false))
        {
            body.remove("existing_project");
        }
        serde_json::to_value(&request).is_ok_and(|ours| ours == value)
    });
    if !same_form {
        return Err(refused());
    }
    Ok(request)
}

impl Request {
    pub fn request_id(&self) -> &str {
        match self {
            Self::Bind(bind) => &bind.request_id,
            Self::Find(find) => &find.request_id,
            Self::Read(read) => &read.request_id,
        }
    }

    pub(crate) fn in_range(&self) -> bool {
        bytes_within(self.request_id(), REQUEST_ID_BYTES)
            && match self {
                Self::Bind(bind) => bind.in_range(),
                Self::Find(find) => find.in_range(),
                Self::Read(read) => read.in_range(),
            }
    }
}

impl BindRequest {
    fn in_range(&self) -> bool {
        let directory_ok = self.directory.as_deref().is_none_or(|directory| {
            directory.starts_with('/')
                && directory.len() <= MAX_DIRECTORY_BYTES
                && !directory.contains('\0')
        });
        let statement_ok = !self.existing_project || self.directory.is_some();
        distinct_within(&self.versions, MAX_LIST_ENTRIES)
            && !self.versions.contains(&0)
            && bytes_within(&self.workspace, NAME_BYTES)
            && bytes_within(&self.principal, NAME_BYTES)
            && bytes_within(&self.host_session, NAME_BYTES)
            && words_ok(&self.sources)
            && words_ok(&self.operations)
            && directory_ok
            && statement_ok
    }
}

impl FindRequest {
    fn in_range(&self) -> bool {
        bytes_within(&self.handle, HANDLE_BYTES)
            && self.query.len() <= MAX_QUERY_BYTES
            && words_ok(&self.sources)
            && (LIMIT.0..=LIMIT.1).contains(&self.limit)
            && (DEADLINE_MS.0..=DEADLINE_MS.1).contains(&self.deadline_ms)
            && self
                .content_bytes
                .is_none_or(|bytes| (CONTENT_BYTES.0..=CONTENT_BYTES.1).contains(&bytes))
            && self.candidates.as_deref().is_none_or(|candidates| {
                let mut seen = HashSet::new();
                candidates.len() <= MAX_CANDIDATES
                    && candidates.iter().all(|candidate| {
                        candidate.in_range()
                            && self.sources.contains(&candidate.source)
                            && seen.insert((&candidate.source, &candidate.key))
                    })
            })
    }
}

impl Candidate {
    fn in_range(&self) -> bool {
        bytes_within(&self.key, KEY_BYTES)
            && self.revision <= MAX_REVISION
            && self.fields.len() <= MAX_CANDIDATE_FIELDS
            && self.fields.iter().map(String::len).sum::<usize>()
                <= MAX_CANDIDATE_FIELDS_TOTAL_BYTES
    }
}

impl ReadRequest {
    fn in_range(&self) -> bool {
        bytes_within(&self.handle, HANDLE_BYTES)
            && word_ok(&self.source)
            && bytes_within(&self.key, KEY_BYTES)
            && self.revision <= MAX_REVISION
            && (DEADLINE_MS.0..=DEADLINE_MS.1).contains(&self.deadline_ms)
    }
}

/// Decodes an optional member only from a value of its own type, so an explicit `null` is refused.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// The decoder consumes the first excess entry as [`IgnoredAny`] and rejects the list, limiting `T` deserialization
/// to `MOST` entries.
fn bounded<'de, const MOST: usize, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    struct Entries<const MOST: usize, T>(std::marker::PhantomData<T>);

    impl<'de, const MOST: usize, T: Deserialize<'de>> Visitor<'de> for Entries<MOST, T> {
        type Value = Vec<T>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(formatter, "a list of at most {MOST} entries")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<T>, A::Error> {
            let mut entries = Vec::with_capacity(seq.size_hint().unwrap_or(0).min(MOST));
            while entries.len() < MOST {
                match seq.next_element()? {
                    Some(entry) => entries.push(entry),
                    None => return Ok(entries),
                }
            }
            match seq.next_element::<IgnoredAny>()? {
                Some(_) => Err(A::Error::custom("a list past its bound")),
                None => Ok(entries),
            }
        }
    }

    deserializer.deserialize_seq(Entries::<MOST, T>(std::marker::PhantomData))
}

/// [`bounded`] for an optional member that [`present`] decodes.
fn present_bounded<'de, const MOST: usize, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<Vec<T>>, D::Error> {
    bounded::<MOST, D, T>(deserializer).map(Some)
}

fn bytes_within(text: &str, (fewest, most): (usize, usize)) -> bool {
    (fewest..=most).contains(&text.len())
}

fn distinct_within<T: Eq + std::hash::Hash>(items: &[T], most: usize) -> bool {
    let mut seen = HashSet::new();
    !items.is_empty() && items.len() <= most && items.iter().all(|item| seen.insert(item))
}

/// A source name or an operation word: lower-case ASCII letters, digits and `_`.
fn word_ok(word: &str) -> bool {
    bytes_within(word, WORD_BYTES)
        && word
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

fn words_ok(words: &[String]) -> bool {
    distinct_within(words, MAX_LIST_ENTRIES) && words.iter().all(|word| word_ok(word))
}

/// `loose_request_id` extracts `request_id` from a refused line whose outer object has exactly one member of any
/// name. The member's object must supply a `request_id` string whose byte length satisfies `REQUEST_ID_BYTES`.
fn loose_request_id(line: &[u8]) -> Option<String> {
    struct Loose(Option<String>);
    impl<'de> Deserialize<'de> for Loose {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            deserializer.deserialize_map(LooseLine)
        }
    }
    struct LooseLine;
    impl<'de> Visitor<'de> for LooseLine {
        type Value = Loose;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a request line")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Loose, A::Error> {
            let Some((_, LooseBody(request_id))) = map.next_entry::<IgnoredAny, LooseBody>()?
            else {
                return Err(A::Error::invalid_length(0, &self));
            };
            // The parser's own end of the map refuses a second outer member.
            Ok(Loose(request_id))
        }
    }
    struct LooseBody(Option<String>);
    impl<'de> Deserialize<'de> for LooseBody {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            deserializer.deserialize_map(LooseVisitor)
        }
    }
    struct LooseVisitor;
    impl<'de> Visitor<'de> for LooseVisitor {
        type Value = LooseBody;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a request object")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<LooseBody, A::Error> {
            let mut request_id = None;
            while let Some(key) = map.next_key::<String>()? {
                if key != "request_id" {
                    map.next_value::<IgnoredAny>()?;
                } else if request_id.replace(map.next_value::<String>()?).is_some() {
                    return Err(A::Error::duplicate_field("request_id"));
                }
            }
            Ok(LooseBody(request_id))
        }
    }
    let Loose(request_id) = serde_json::from_slice(line).ok()?;
    request_id.filter(|request_id| bytes_within(request_id, REQUEST_ID_BYTES))
}
