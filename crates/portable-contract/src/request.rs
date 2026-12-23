//! Requests are closed: a line decodes only when it holds exactly the fields the contract defines, each within
//! its bounds. Bind's `sources` and `operations`, a Find's `sources` and a Read's `source` take any word of the
//! name form, and a candidate's source is one of its Find's sources.

use std::collections::HashSet;

use serde::de::{Error as _, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::{
    DEADLINE_MS, HANDLE_BYTES, KEY_BYTES, LIMIT, MAX_CANDIDATE_FIELDS,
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

/// Where a refused line failed: the step of the check order, what failed there, and the member of the request's
/// table that failed where one did. Each part is a word of the contract or a member name of its tables, so a fault
/// holds no byte of the line's own text: a member the contract does not define is counted and never named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Fault {
    pub step: Step,
    pub what: What,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<&'static str>,
}

/// The step that refused a line: `line` for a line refused unread, then the first two steps of the check order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Step {
    Line,
    Shape,
    Ranges,
}

/// What failed at the step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum What {
    /// The line holds the line bound or more, a line feed within it, or bytes that are not UTF-8.
    Unread,
    /// The line is no JSON text.
    NotJson,
    /// The line is JSON and not one object with the one member `bind`, `find` or `read` whose value is an object.
    NoOperation,
    /// The request holds a member its table does not list.
    UnknownMember,
    /// A required member is absent.
    MissingMember,
    /// A member appears twice.
    RepeatedMember,
    /// A member's value is of another JSON type than its table gives, `null` and a number that is no integer
    /// among them.
    WrongType,
    /// A member's value lies outside its bounds.
    OutOfRange,
    /// A member that a capability gates, sent to a build that does not list the capability.
    NotServed,
}

impl Fault {
    /// The fault of a line refused unread.
    pub const UNREAD: Self = Self::of(Step::Line, What::Unread, None);

    const fn of(step: Step, what: What, member: Option<&'static str>) -> Self {
        Self { step, what, member }
    }

    const fn shape(what: What, member: Option<&'static str>) -> Self {
        Self::of(Step::Shape, what, member)
    }

    /// A value of `member` outside its bounds.
    const fn range(member: &'static str) -> Self {
        Self::of(Step::Ranges, What::OutOfRange, Some(member))
    }

    /// A member that a capability gates, on a line sent to a build that does not list the capability: the one
    /// range check a provider adds behind the decoder.
    pub const fn not_served(member: &'static str) -> Self {
        Self::of(Step::Ranges, What::NotServed, Some(member))
    }
}

/// The JSON type a request's table gives a member.
#[derive(Clone, Copy)]
enum Json {
    String,
    /// An integer of at most this value; a greater one is out of range, and any other number is of another type.
    Integer(u64),
    Boolean,
    /// A list of at most this many entries.
    List(usize),
}

/// A request's table: each member's name, its JSON type, and whether it is required.
type Table = &'static [(&'static str, Json, bool)];

const BIND: Table = &[
    ("request_id", Json::String, true),
    ("versions", Json::List(MAX_LIST_ENTRIES), true),
    ("workspace", Json::String, true),
    ("principal", Json::String, true),
    ("host_session", Json::String, true),
    ("sources", Json::List(MAX_LIST_ENTRIES), true),
    ("operations", Json::List(MAX_LIST_ENTRIES), true),
    ("directory", Json::String, false),
    ("existing_project", Json::Boolean, false),
];

const FIND: Table = &[
    ("request_id", Json::String, true),
    ("handle", Json::String, true),
    ("query", Json::String, true),
    ("sources", Json::List(MAX_LIST_ENTRIES), true),
    ("limit", Json::Integer(u32::MAX as u64), true),
    ("deadline_ms", Json::Integer(u32::MAX as u64), true),
    ("candidates", Json::List(MAX_CANDIDATES), false),
];

/// The table of a line whose operation is not read.
const NO_TABLE: Table = &[];

const READ: Table = &[
    ("request_id", Json::String, true),
    ("handle", Json::String, true),
    ("source", Json::String, true),
    ("key", Json::String, true),
    ("revision", Json::Integer(u64::MAX), true),
    ("deadline_ms", Json::Integer(u32::MAX as u64), true),
];

/// The most bytes of a refused line that [`request_fault`] reads as a JSON value to name a member: a hand-written
/// line is far below it, and a longer line is named by the typed decode's own error alone, which keeps none of it.
const NAMED_LINE_BYTES: usize = 64 * 1024;

/// The fault of a line that is UTF-8 and that the typed decode refused with `error`.
///
/// The error's class and message name what failed; they are the typed decode's own, so the fault is its cause. A
/// member the request's table lists is named from the table, never from the line. For a line of at most
/// [`NAMED_LINE_BYTES`] the line is read once more as a JSON value, which names the operation's table and so the
/// member of another type, the integer past its type and the list past its bound.
fn shape_fault(line: &[u8], error: &serde_json::Error) -> Fault {
    use serde_json::error::Category;
    let message = error.to_string();
    let named = |prefix: &str, table: Table| {
        let name = message.strip_prefix(prefix)?.split('`').next()?;
        (table.iter()).find_map(|(member, ..)| (*member == name).then_some(*member))
    };
    let short = line.len() <= NAMED_LINE_BYTES;
    let value = short
        .then(|| serde_json::from_slice::<Value>(line).ok())
        .flatten();
    // The typed decode gives a syntax error to a line that is no JSON text and also to a JSON text of another
    // outer form than a request's: a list, a number, an object of no member or of two. A short line is JSON
    // where it reads as a value. A long line is read with nothing kept, which passes over the text of a string,
    // so an error that speaks of an escape, a surrogate or a code point is of a string that is no text.
    if matches!(error.classify(), Category::Syntax | Category::Eof) {
        let no_text = ["escape", "surrogate", "code point"]
            .iter()
            .any(|word| message.contains(word));
        let json = match short {
            true => value.is_some(),
            false => !no_text && serde_json::from_slice::<IgnoredAny>(line).is_ok(),
        };
        if !json {
            return Fault::shape(What::NotJson, None);
        }
        if !short {
            return Fault::shape(What::NoOperation, None);
        }
    }
    let body = value.as_ref().and_then(Value::as_object);
    let body = body.filter(|line| line.len() == 1);
    let body = body.and_then(|line| line.iter().next());
    let (table, body) = match (body, value.is_some()) {
        (Some((operation, Value::Object(body))), _) => match operation.as_str() {
            "bind" => (BIND, Some(body)),
            "find" => (FIND, Some(body)),
            "read" => (READ, Some(body)),
            _ => return Fault::shape(What::NoOperation, None),
        },
        (_, true) => return Fault::shape(What::NoOperation, None),
        // A long line, read by its error alone: no table is known, so no member is named.
        (_, false) => (NO_TABLE, None),
    };
    if message.starts_with("unknown field `") {
        return Fault::shape(What::UnknownMember, None);
    }
    if message.starts_with("missing field `") {
        return Fault::shape(What::MissingMember, named("missing field `", table));
    }
    if message.starts_with("duplicate field `") {
        return Fault::shape(What::RepeatedMember, named("duplicate field `", table));
    }
    if message.starts_with("unknown variant `") {
        return Fault::shape(What::NoOperation, None);
    }
    for (name, json, _) in table {
        let fault = match (json, body.and_then(|body| body.get(*name))) {
            (_, None) | (Json::String, Some(Value::String(_))) => None,
            (Json::Boolean, Some(Value::Bool(_))) => None,
            (Json::Integer(most), Some(Value::Number(number))) => match number.as_u64() {
                Some(value) if value <= *most => None,
                Some(_) => Some(Fault::range(name)),
                None => Some(Fault::shape(What::WrongType, Some(*name))),
            },
            (Json::List(most), Some(Value::Array(entries))) => {
                (entries.len() > *most).then_some(Fault::range(name))
            }
            _ => Some(Fault::shape(What::WrongType, Some(*name))),
        };
        if let Some(fault) = fault {
            return fault;
        }
    }
    if message.starts_with("a list past its bound") {
        return Fault::of(Step::Ranges, What::OutOfRange, None);
    }
    // An entry of a list that is of another type, or a member of a long line.
    Fault::shape(What::WrongType, None)
}

/// Why the one check refuses a line; [`decode_request`] and [`request_fault`] each read what they need of it.
enum Refused<'a> {
    Unread,
    Shape(&'a serde_json::Error),
    Range(&'static str),
    /// A request or a candidate written as a list of its values, which the derived decode also reads.
    Form,
}

/// Decodes one request line, given with or without its line feed.
///
/// A line of [`MAX_LINE_BYTES`] bytes or more before its line feed, one that holds a line feed within it, or one
/// that is not UTF-8, is refused unread, so its refusal carries no request id. Every other line is refused when it
/// does not parse as exactly one request object, when a field is unknown, repeated, missing or of another JSON
/// type, when a number is not an integer, or when a value is out of range. A list that the contract bounds is
/// refused at its first entry past the bound, so the decode keeps no more of it than the bound. The provider then
/// refuses a present `candidates`, an empty list among them, where an entry's source or every requested source lacks
/// `candidates: true`, before it weighs the handle.
pub fn decode_request(line: &[u8]) -> Result<Request, Malformed> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    checked(line, |refused| Malformed {
        request_id: match refused {
            Refused::Unread => None,
            _ => loose_request_id(line),
        },
    })
}

/// Where [`decode_request`] refuses `line`, given with or without its line feed; `None` for a line it decodes.
/// Both functions read the line through one check, so the fault is the refusal's own cause. The line is checked
/// anew here, so a provider calls this for a line it has refused and pays nothing on a line that decodes.
pub fn request_fault(line: &[u8]) -> Option<Fault> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    let fault = |refused: Refused<'_>| match refused {
        Refused::Unread => Fault::UNREAD,
        Refused::Shape(error) => shape_fault(line, error),
        Refused::Range(member) => Fault::range(member),
        Refused::Form => form_fault(line),
    };
    checked(line, fault).err()
}

/// The fault of a line that the typed decode read from a list where the contract defines an object: a request
/// written as a list of its values is no operation's object, and a candidate written so is an entry of another
/// type. A line too long to read twice names no member.
fn form_fault(line: &[u8]) -> Fault {
    if line.len() > NAMED_LINE_BYTES {
        return Fault::shape(What::WrongType, None);
    }
    let value = serde_json::from_slice::<Value>(line).ok();
    let body = value.as_ref().and_then(Value::as_object);
    let body = body.and_then(|line| line.values().next());
    if body.is_some_and(Value::is_object) {
        Fault::shape(What::WrongType, Some("candidates"))
    } else {
        Fault::shape(What::NoOperation, None)
    }
}

/// The request `line` holds, a line with no line feed at its end, or what `refusal` makes of the first failure of
/// the check order.
fn checked<E>(line: &[u8], refusal: impl FnOnce(Refused<'_>) -> E) -> Result<Request, E> {
    if line.len() >= MAX_LINE_BYTES || line.contains(&b'\n') || std::str::from_utf8(line).is_err() {
        return Err(refusal(Refused::Unread));
    }
    let request = match serde_json::from_slice::<Request>(line) {
        Ok(request) => request,
        Err(error) => return Err(refusal(Refused::Shape(&error))),
    };
    // The bounds come first, since they bound the comparison below.
    if let Some(member) = request.out_of_range() {
        return Err(refusal(Refused::Range(member)));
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
        return Err(refusal(Refused::Form));
    }
    Ok(request)
}

/// The first of `checks` that does not hold, by its member's name.
fn first_out(checks: &[(&'static str, bool)]) -> Option<&'static str> {
    checks
        .iter()
        .find(|(_, holds)| !holds)
        .map(|(name, _)| *name)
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
        self.out_of_range().is_none()
    }

    /// The first member, in its table's order, whose value lies outside its bounds.
    fn out_of_range(&self) -> Option<&'static str> {
        if !bytes_within(self.request_id(), REQUEST_ID_BYTES) {
            return Some("request_id");
        }
        match self {
            Self::Bind(bind) => bind.out_of_range(),
            Self::Find(find) => find.out_of_range(),
            Self::Read(read) => read.out_of_range(),
        }
    }
}

impl BindRequest {
    fn out_of_range(&self) -> Option<&'static str> {
        let directory_ok = self.directory.as_deref().is_none_or(|directory| {
            directory.starts_with('/')
                && directory.len() <= MAX_DIRECTORY_BYTES
                && !directory.contains('\0')
        });
        let statement_ok = !self.existing_project || self.directory.is_some();
        let versions_ok =
            distinct_within(&self.versions, MAX_LIST_ENTRIES) && !self.versions.contains(&0);
        first_out(&[
            ("versions", versions_ok),
            ("workspace", bytes_within(&self.workspace, NAME_BYTES)),
            ("principal", bytes_within(&self.principal, NAME_BYTES)),
            ("host_session", bytes_within(&self.host_session, NAME_BYTES)),
            ("sources", words_ok(&self.sources)),
            ("operations", words_ok(&self.operations)),
            ("directory", directory_ok),
            ("existing_project", statement_ok),
        ])
    }
}

impl FindRequest {
    fn out_of_range(&self) -> Option<&'static str> {
        let candidates_ok = self.candidates.as_deref().is_none_or(|candidates| {
            let mut seen = HashSet::new();
            candidates.len() <= MAX_CANDIDATES
                && candidates.iter().all(|candidate| {
                    candidate.in_range()
                        && self.sources.contains(&candidate.source)
                        && seen.insert((&candidate.source, &candidate.key))
                })
        });
        first_out(&[
            ("handle", bytes_within(&self.handle, HANDLE_BYTES)),
            ("query", self.query.len() <= MAX_QUERY_BYTES),
            ("sources", words_ok(&self.sources)),
            ("limit", (LIMIT.0..=LIMIT.1).contains(&self.limit)),
            (
                "deadline_ms",
                (DEADLINE_MS.0..=DEADLINE_MS.1).contains(&self.deadline_ms),
            ),
            ("candidates", candidates_ok),
        ])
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
    fn out_of_range(&self) -> Option<&'static str> {
        first_out(&[
            ("handle", bytes_within(&self.handle, HANDLE_BYTES)),
            ("source", word_ok(&self.source)),
            ("key", bytes_within(&self.key, KEY_BYTES)),
            ("revision", self.revision <= MAX_REVISION),
            (
                "deadline_ms",
                (DEADLINE_MS.0..=DEADLINE_MS.1).contains(&self.deadline_ms),
            ),
        ])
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
