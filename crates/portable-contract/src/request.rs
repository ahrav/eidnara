//! Requests are closed: a line decodes only when it holds exactly the fields the contract defines, each within
//! its bounds. Bind's `sources` and `operations`, a Find's `sources`, a Read's `source`, a `write`'s and that of a part
//! of an `offer` take any word of the name form, a candidate's source is one of its Find's sources, the source of an entry of `reach` is any such
//! word but `memory` and `host_records`, and so is the source of an `end`.
//!
//! For a provider's log, a line of 64 KiB or less that holds an object at its root and that the decode has refused,
//! other than unread or as no JSON, is read once more through the `Reader` of `json.rs`, to find the member at
//! fault. That read accepts and refuses nothing. It goes no further than the line's first operation, and in it no
//! further than the first value of a member of that request's table that reaches the place where the decode stopped,
//! and of a list of that table no further than its first entry that reaches that place;
//! an object that holds no operation it reads to its end. A longer line is not read for its member, and not every
//! fault names one. The place where the decode stopped is of the first read, so a fault holds it for a line of any
//! length.

use std::collections::HashSet;
use std::io::Write as _;

use serde::de::{Error as _, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use serde_json::error::Category;

use crate::answer::MemoryContent;
use crate::json::{Reader, text};
use crate::{
    DEADLINE_MS, HANDLE_BYTES, HOST_RECORDS_SOURCE, HOST_REFERENCES_SOURCE, KEY_BYTES, LIMIT,
    MAX_CANDIDATE_FIELDS, MAX_CANDIDATE_FIELDS_TOTAL_BYTES, MAX_CANDIDATES, MAX_DIRECTORY_BYTES,
    MAX_LINE_BYTES, MAX_LIST_ENTRIES, MAX_OFFER_PARTS, MAX_OFFER_TEXT_BYTES, MAX_QUERY_BYTES,
    MAX_REFERENCE_FIELDS_TOTAL_BYTES, MAX_REVISION, MAX_WORK_OUTPUT_BYTES, MAX_WRITE_CONTENT_BYTES,
    NAME_BYTES, PART_ID_BYTES, REQUEST_ID_BYTES, WORD_BYTES, WORK_ID_BYTES, WRITE_CATEGORY_BYTES,
    WRITE_ID_BYTES,
};

/// One request line: a JSON object with one member, named for the operation, whose value is its request.
///
/// [`decode_request`], and [`decode_request_or_fault`] over the same check, are the entry points that check a line's
/// shape and ranges. The derived `Deserialize` of
/// these types checks field names, JSON types, that no list the contract bounds holds more entries than its
/// bound, that a `write` and a `capture` hold one form, that a `result` holds one of its two answers and that a part's `by`
/// and a result's `outcome` are words of the contract, but no other range, and it also reads a struct from a JSON
/// array, so a provider decodes request lines through `decode_request`. Providers must omit derived `Debug` output for requests and
/// candidates from logs because it can expose handles, queries, workspace ids, keys, `write_id` and `work_id` values, part
/// ids, text and a model's output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Request {
    Bind(BindRequest),
    Find(FindRequest),
    Read(ReadRequest),
    /// Defined by version 2 and sent by the host alone, so a host forwards a tool caller's line only where it decodes as
    /// a Find or a Read or, under a binding whose Bind listed `write`, as a `write` of `memory`. A build that serves version 1
    /// alone refuses the line.
    Reach(ReachRequest),
    /// Defined by version 2 and the host's alone, as `reach` is.
    End(EndRequest),
    /// Defined by version 2. The host sends it, or forwards one of `memory` for a tool caller.
    Write(WriteRequest),
    /// Defined by version 2 and the host's alone, as `reach` is: a host forwards none that a tool caller wrote.
    Capture(CaptureRequest),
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
    /// the daemon; with it, it names the existing project that the binding's own workspace is, so a host sets both from
    /// its own trusted configuration.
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

/// An operation a build serves for a source. `infer`, by which a host allows the provider to hand a binding model work,
/// is a word of Bind's `operations` alone, as `reach` and `end` are, and so no `Operation`. Version 2 names the last four,
/// and this crate defines a request of the first of them, `capture`, and of no other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Operation {
    Find,
    Read,
    Write,
    /// Automatic capture.
    Capture,
    /// Context selection.
    Select,
    /// Summarization.
    Summarize,
    /// Edits of the host's history, and none of a memory.
    Edit,
}

impl Operation {
    /// The operation's word on the line.
    pub fn word(self) -> &'static str {
        match self {
            Self::Find => "find",
            Self::Read => "read",
            Self::Write => "write",
            Self::Capture => "capture",
            Self::Select => "select",
            Self::Summarize => "summarize",
            Self::Edit => "edit",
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
    /// no candidates, as an empty list is: the source has nothing to rank and reports `complete` where it is searched in
    /// time and the Find sees no store lost, so a host whose own look-up of its records failed names other sources alone or sends no Find. A provider refuses a present member, an empty list among
    /// them, with `malformed_request` where an entry names a source its capabilities do not list with `candidates: true` or
    /// where none of `sources` is listed so; the decoder holds no capabilities and leaves that check to the provider.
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

/// The trusted host's request that maps aliases of its Bind to workspaces.
///
/// The decoder does not weigh whether two entries, or an entry and Bind, reach one memory. A provider refuses such a
/// `reach` with `malformed_request`, but only where it does not answer `denied`, so it finds this behind the decode,
/// also where two entries hold one `workspace` with no statement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReachRequest {
    pub request_id: String,
    pub handle: String,
    #[serde(deserialize_with = "bounded::<MAX_LIST_ENTRIES, _, _>")]
    pub sources: Vec<ReachSource>,
}

/// One entry of a [`ReachRequest`]: an alias and the workspace whose memory it reaches, under Bind's rules for
/// `workspace`, `directory` and `existing_project`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReachSource {
    /// The alias: a source name other than `memory` and `host_records`, which no other entry holds. A provider answers
    /// `denied` for `host_references`, which is none.
    pub source: String,
    pub workspace: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub directory: Option<String>,
    /// As in Bind, only `true` maps, and a `false` on the line reads as absent and encodes as absent.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub existing_project: bool,
}

/// The trusted host's request that ends its binding, or one source of it. The host's rule on what it holds under an ended
/// source starts as it writes the line, ahead of any answer: the contract states it under "What the host holds under an
/// ended source".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EndRequest {
    pub request_id: String,
    pub handle: String,
    /// The source to end, a source name other than `memory` and `host_records`. `None`, the absent member, ends the
    /// binding.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub source: Option<String>,
}

/// A request that adds a record to `memory`, corrects one or retires one, or hands in or retires a reference of
/// `host_references`. No member of it names a workspace, a principal, a project, a harness, a writer, a source kind or a
/// class: what it may do is the binding's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "WriteMembers")]
pub struct WriteRequest {
    pub request_id: String,
    pub handle: String,
    /// A source name. Every one but `memory` and `host_references` is denied.
    pub source: String,
    /// `write_id` identifies the write across requests, and for `host_references` is correlation alone.
    pub write_id: String,
    pub deadline_ms: u32,
    #[serde(flatten)]
    pub form: WriteForm,
}

/// What a `write` does: its line holds one member of these names and no second.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WriteForm {
    Put(PutForm),
    Correct(CorrectForm),
    Retire(RetireForm),
    Refer(ReferForm),
}

/// A new record with this text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutForm {
    #[serde(deserialize_with = "ClosedContent::deserialize")]
    pub content: MemoryContent,
}

/// This text for the record of the pair the caller read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorrectForm {
    pub key: String,
    pub revision: u64,
    #[serde(deserialize_with = "ClosedContent::deserialize")]
    pub content: MemoryContent,
}

/// The retirement of the record of the pair the caller read, or of the reference that the host handed in under the
/// key, at any revision, up to `order`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetireForm {
    pub key: String,
    pub revision: u64,
    /// Of `host_references` alone, where it is required: the order of the host's newest hand-in of the key when it decides
    /// to retire it, in the range of a revision. One sent again keeps it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub order: Option<u64>,
}

/// A reference to a record that the host owns: the host's own pair of it and metadata of it, and nothing of its content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReferForm {
    pub key: String,
    pub revision: u64,
    /// The host's count of its hand-ins of the key for the binding's principal, in the range of a revision. It rises with
    /// each new one, also where the revision stays, and one sent again keeps it.
    pub order: u64,
    /// The text the query is matched against, which no answer returns.
    #[serde(deserialize_with = "bounded::<MAX_CANDIDATE_FIELDS, _, _>")]
    pub fields: Vec<String>,
}

/// The trusted host's request that hands in an exchange for capture, asks for the model work that the capture needs or
/// hands back what came of that work. No member of it names a workspace, a principal, a project, a harness, a
/// model or a credential: what it may do is the binding's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "CaptureMembers")]
pub struct CaptureRequest {
    pub request_id: String,
    pub handle: String,
    pub deadline_ms: u32,
    #[serde(flatten)]
    pub form: CaptureForm,
}

/// What a `capture` does: its line holds one member of these names and no second.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureForm {
    Offer(OfferForm),
    Work(WorkForm),
    Result(ResultForm),
}

/// The parts of an exchange, in the host's order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OfferForm {
    #[serde(deserialize_with = "bounded::<MAX_OFFER_PARTS, _, _>")]
    pub parts: Vec<Part>,
}

/// One part of an exchange. Its text is untrusted, and the derived `Debug` prints it, so a provider keeps it out of its log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// The host's name for the part, which no other part of the request holds.
    pub id: String,
    pub by: Author,
    pub text: String,
    /// The source of the binding that the text comes from; with none the part is kept as content of `memory` is, but that a
    /// provider refuses one of `assistant` on a binding that has answered `reached`. Where a part of `assistant` or of `tool`
    /// gives or restates text that the host session read through an alias, or the host cannot rule that out, the host names
    /// that alias or leaves the part out, under every binding of that session and behind an `end` of the alias too. A
    /// provider judges the source that a part names and not where its text came from: it takes in no part that names a
    /// source it may not keep.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub source: Option<String>,
}

/// The request for a piece of model work, which holds no member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkForm {}

/// What came of the host's work on a leased piece.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "ResultMembers")]
pub struct ResultForm {
    /// The lease, by the name that the answer to a `work` gave it.
    pub work_id: String,
    #[serde(flatten)]
    pub result: WorkResult,
}

/// What a `result` hands back: its line holds one member of these names and no second.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkResult {
    /// The model's text, in the form that the piece's `system` asks for. It is untrusted, as a part's text is.
    Output(String),
    Outcome(WorkOutcome),
}

/// Why the host hands back no output, by the host's statement. A provider stores no record from any of the three.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum WorkOutcome {
    /// The host's model or policy refused the work.
    Refused,
    /// A person or the host called the work off.
    Cancelled,
    /// The host's own deadline ended the call, or it failed for another cause.
    Failed,
}

impl TryFrom<String> for WorkOutcome {
    type Error = &'static str;

    fn try_from(word: String) -> Result<Self, Self::Error> {
        match word.as_str() {
            "refused" => Ok(Self::Refused),
            "cancelled" => Ok(Self::Cancelled),
            "failed" => Ok(Self::Failed),
            _ => Err(NO_SUCH_WORD),
        }
    }
}

/// The members of a `result` as its line may hold them, ahead of the count of its answers.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultMembers {
    work_id: String,
    #[serde(default, deserialize_with = "present")]
    output: Option<String>,
    #[serde(default, deserialize_with = "present")]
    outcome: Option<WorkOutcome>,
}

impl TryFrom<ResultMembers> for ResultForm {
    type Error = &'static str;

    fn try_from(members: ResultMembers) -> Result<Self, Self::Error> {
        let result = match (members.output, members.outcome) {
            (Some(output), None) => WorkResult::Output(output),
            (None, Some(outcome)) => WorkResult::Outcome(outcome),
            _ => return Err(NOT_ONE_FORM),
        };
        Ok(Self {
            work_id: members.work_id,
            result,
        })
    }
}

/// Who made a part, by the host's statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", try_from = "String")]
pub enum Author {
    /// The user typed the text. A host that cannot say so does not send this word.
    User,
    Assistant,
    Tool,
}

/// The error of a part's `by` and of a result's `outcome` that is no word of the contract.
const NO_SUCH_WORD: &str = "a word that the contract does not define";

impl TryFrom<String> for Author {
    type Error = &'static str;

    fn try_from(word: String) -> Result<Self, Self::Error> {
        match word.as_str() {
            "user" => Ok(Self::User),
            "assistant" => Ok(Self::Assistant),
            "tool" => Ok(Self::Tool),
            _ => Err(NO_SUCH_WORD),
        }
    }
}

/// The members of a `capture` as its line may hold them, ahead of the count of its forms.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CaptureMembers {
    request_id: String,
    handle: String,
    deadline_ms: u32,
    #[serde(default, deserialize_with = "present")]
    offer: Option<OfferForm>,
    #[serde(default, deserialize_with = "present")]
    work: Option<WorkForm>,
    #[serde(default, deserialize_with = "present")]
    result: Option<ResultForm>,
}

impl TryFrom<CaptureMembers> for CaptureRequest {
    type Error = &'static str;

    fn try_from(members: CaptureMembers) -> Result<Self, Self::Error> {
        let form = match (members.offer, members.work, members.result) {
            (Some(offer), None, None) => CaptureForm::Offer(offer),
            (None, Some(work), None) => CaptureForm::Work(work),
            (None, None, Some(result)) => CaptureForm::Result(result),
            _ => return Err(NOT_ONE_FORM),
        };
        Ok(Self {
            request_id: members.request_id,
            handle: members.handle,
            deadline_ms: members.deadline_ms,
            form,
        })
    }
}

/// [`MemoryContent`] as a request holds it, closed as every object of a request is.
#[derive(Deserialize)]
#[serde(remote = "MemoryContent", deny_unknown_fields)]
struct ClosedContent {
    category: String,
    summary: String,
    rationale: String,
}

/// The members of a `write` as its line may hold them, ahead of the count of its forms.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WriteMembers {
    request_id: String,
    handle: String,
    source: String,
    write_id: String,
    deadline_ms: u32,
    #[serde(default, deserialize_with = "present")]
    put: Option<PutForm>,
    #[serde(default, deserialize_with = "present")]
    correct: Option<CorrectForm>,
    #[serde(default, deserialize_with = "present")]
    retire: Option<RetireForm>,
    #[serde(default, deserialize_with = "present")]
    refer: Option<ReferForm>,
}

/// The error of a `write` or a `capture` that holds no form or more than one, and of a `result` that holds neither or both
/// of its answers.
const NOT_ONE_FORM: &str = "a request of no form or of more than one";

impl TryFrom<WriteMembers> for WriteRequest {
    type Error = &'static str;

    fn try_from(members: WriteMembers) -> Result<Self, Self::Error> {
        let form = match (members.put, members.correct, members.retire, members.refer) {
            (Some(put), None, None, None) => WriteForm::Put(put),
            (None, Some(correct), None, None) => WriteForm::Correct(correct),
            (None, None, Some(retire), None) => WriteForm::Retire(retire),
            (None, None, None, Some(refer)) => WriteForm::Refer(refer),
            _ => return Err(NOT_ONE_FORM),
        };
        Ok(Self {
            request_id: members.request_id,
            handle: members.handle,
            source: members.source,
            write_id: members.write_id,
            deadline_ms: members.deadline_ms,
            form,
        })
    }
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
/// refused at its first entry past the bound, so the decode keeps no more of it than the bound.
///
/// A line that decodes is a request of the contract and no more. It does not say who wrote it: Bind, `reach`, `end`
/// and `capture` are the host's alone, so a host forwards a tool caller's line only where it decodes as a Find or a Read
/// or, under a binding whose Bind listed `write`, as a `write` of `memory`. And a provider still refuses with
/// `malformed_request`:
///
/// - a present `candidates`, an empty list among them, where an entry's source or every requested source lacks
///   `candidates: true`, before it weighs the handle;
/// - each [`Request::Reach`], [`Request::End`], [`Request::Write`] and [`Request::Capture`], where it serves version 1
///   alone; where it serves version 2 too, one on a version 1 binding is `denied`;
/// - a `reach` two of whose source names reach one memory, behind the checks that answer `denied`, as
///   [`ReachRequest`] states.
pub fn decode_request(line: &[u8]) -> Result<Request, Malformed> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    checked(line).map_err(|refused| malformed(line, &refused))
}

/// [`decode_request`] for a provider that logs why it refused a line: the refusal and the fault that [`request_fault`]
/// names, from one decode of the line. What `decode_request` leaves to a host and to a provider holds here too.
pub fn decode_request_or_fault(line: &[u8]) -> Result<Request, (Malformed, Fault)> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    checked(line).map_err(|refused| (malformed(line, &refused), fault_of(line, &refused)))
}

/// The refusal of a line without its line feed.
fn malformed(line: &[u8], refused: &Refused) -> Malformed {
    Malformed {
        request_id: match refused {
            Refused::Unread => None,
            _ => loose_request_id(line),
        },
    }
}

/// Why [`checked`] refuses a line.
enum Refused {
    Unread,
    Undecoded(serde_json::Error),
    /// The member out of its range and, where it is a list that one entry puts out of it, that entry's place.
    OutOfRange(&'static str, Option<u32>),
    /// An entry of a list of objects, or the request itself, is written as a list of its values, which the derived
    /// decode also reads, or the form of a `write` or of a `capture`, its content or a part of it is. It holds the member of
    /// the request's list of objects or its form, `None` for a request that has neither.
    Listed(Option<&'static str>),
}

/// The one check behind [`decode_request`], [`decode_request_or_fault`] and [`request_fault`], of a line without its
/// line feed.
fn checked(line: &[u8]) -> Result<Request, Refused> {
    if line.len() >= MAX_LINE_BYTES || line.contains(&b'\n') || std::str::from_utf8(line).is_err() {
        return Err(Refused::Unread);
    }
    let request = serde_json::from_slice::<Request>(line).map_err(Refused::Undecoded)?;
    // The bounds come first, since they bound the comparison below.
    if let Some((member, entry)) = request.out_of_range() {
        return Err(Refused::OutOfRange(member, entry));
    }
    // The derive also reads a struct from a JSON array, so the request must encode back to the line's value,
    // less a `false` statement, which reads as absent and so encodes as absent.
    let same_form = serde_json::from_slice::<Value>(line).is_ok_and(|mut value| {
        if let Some(bind) = value.get_mut("bind") {
            drop_false_statement(bind);
        }
        if let Some(reach) = value.get_mut("reach")
            && let Some(Value::Array(entries)) = reach.get_mut("sources")
        {
            entries.iter_mut().for_each(drop_false_statement);
        }
        serde_json::to_value(&request).is_ok_and(|ours| ours == value)
    });
    if !same_form {
        return Err(Refused::Listed(match request {
            Request::Find(_) => Some("candidates"),
            Request::Reach(_) => Some("sources"),
            Request::Write(write) => Some(write.form.word()),
            Request::Capture(capture) => Some(capture.form.word()),
            Request::Bind(_) | Request::Read(_) | Request::End(_) => None,
        }));
    }
    Ok(request)
}

/// Takes an `existing_project` that is `false` from the object that may hold one.
fn drop_false_statement(holder: &mut Value) {
    if let Some(holder) = holder.as_object_mut()
        && holder.get("existing_project") == Some(&Value::Bool(false))
    {
        holder.remove("existing_project");
    }
}

/// Why a request line was refused, for a provider's log: the rule the line broke and the member that broke it.
/// Both are words of this crate, so a fault holds no value, no id and no unknown name of the line. Only this crate
/// makes one.
///
/// A provider writes a fault to its log by serializing it. As JSON a fault is one object: `what`, the word of its
/// [`Rule`], and `member`, a string, which is left out where the fault has none and is never `null`:
/// `{"what":"wrong_type","member":"limit"}`, `{"what":"not_json"}`. The gateway's log holds a fault in this form. It
/// is a provider's diagnostic: the contract defines no form of a log's line, and no answer line holds a fault.
///
/// Two numbers say where in the line the fault stands, each left out where the fault has none. `entry` is the place,
/// counted from 0, of the entry of the list `member` in which the check stopped, or of the first entry that puts that
/// list out of its range: `{"what":"wrong_type","member":"candidates","entry":3,"at":412}`. `at` is the count of the
/// line's bytes that the decode had read, or looked at, where it stopped, so the fault stands at the end of the line's
/// first `at` bytes; a fault that the ranges step finds behind the decode has none. Neither holds a byte of the line:
/// `entry` counts entries, and `at` bytes, so `at` tells the length of what stands ahead of the fault.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Fault {
    what: Rule,
    /// A member of the request's table; `None` where the fault has none, as [`request_fault`] states.
    #[serde(skip_serializing_if = "Option::is_none")]
    member: Option<&'static str>,
    /// The place of the entry of the list `member`, counted from 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    entry: Option<u32>,
    /// The count of the line's bytes that the decode had read, or looked at, where it stopped.
    #[serde(skip_serializing_if = "Option::is_none")]
    at: Option<u32>,
}

/// The rule a refused line broke. Serialized, a rule is its name in snake case: `NotJson` is `not_json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Rule {
    /// The line is over its bound, holds a line feed within it or is not UTF-8.
    Unread,
    /// The line is no JSON text, or a string of it holds an escape that stands for no character.
    NotJson,
    /// The line is JSON of another outer form than one object with the one member `bind`, `find`, `read`, `reach`, `end`,
    /// `write` or `capture`, whose value is an object.
    NoOperation,
    /// An object holds a member its table does not list.
    UnknownMember,
    /// An object lacks a member its table requires.
    MissingMember,
    /// An object holds a member twice.
    RepeatedMember,
    /// A value is of another JSON type than its table gives; `null` and a number with a fraction or an exponent are.
    WrongType,
    /// A value of the right type is outside its bounds. Also outside them are a word that `versions`, `sources` or
    /// `operations` holds twice, `existing_project` with no `directory`, a candidate that names a source the Find
    /// does not ask or repeats another's source and key, an entry of `reach` or an `end` that names `memory` or
    /// `host_records`, an entry of `reach` that repeats another's source, a `write` or a `capture` that holds no form or
    /// more than one, a `write` whose `category` is white space alone, a `retire` of `host_references` with no `order` or of
    /// another source with one,
    /// a `result` that holds neither `output` nor `outcome`
    /// or both, or an `outcome` that is no word of the contract,
    /// a part of an `offer` whose `by` is no word of the contract or whose `id` another holds, and, which
    /// a provider finds behind the decoder, an entry that reaches a memory another name of the binding reaches,
    /// and the principal of a Bind of version 2 that holds a NUL.
    OutOfRange,
    /// The line carries what the build does not serve: `candidates` its capabilities do not list. The decoder does not
    /// know the build, so a provider finds this fault behind it. A gateway's tool mode names a `refer` of a tool caller so.
    NotServed,
}

impl Fault {
    /// The fault of a line refused unread, for a provider that discarded one over the bound.
    pub const UNREAD: Self = Self::of(Rule::Unread, None);

    /// The fault of a Find whose `candidates` the build's capabilities do not take.
    pub const CANDIDATES_NOT_SERVED: Self = Self::of(Rule::NotServed, Some("candidates"));

    /// The fault of a `refer` in a tool caller's `write`, which the tool does not define. A `refer` of `memory` on a line of
    /// the contract is well formed and answers `denied`.
    pub const REFER_NOT_SERVED: Self = Self::of(Rule::NotServed, Some("refer"));

    /// The fault of a `reach` two of whose entries, or an entry and Bind, reach one memory.
    pub const MEMORY_REACHED_TWICE: Self = Self::of(Rule::OutOfRange, Some("sources"));

    /// The fault of a Bind of version 2 whose principal holds a NUL, which no route can name.
    pub const PRINCIPAL_HOLDS_NUL: Self = Self::of(Rule::OutOfRange, Some("principal"));

    const fn of(what: Rule, member: Option<&'static str>) -> Self {
        Self {
            what,
            member,
            entry: None,
            at: None,
        }
    }

    /// The fault with the place of the entry of its list.
    const fn in_entry(self, entry: Option<u32>) -> Self {
        Self { entry, ..self }
    }

    /// The fault without its count of bytes, for a provider that built the refused line itself, as a gateway's tool
    /// mode builds one from a call: the count is of that line, which no caller holds.
    #[must_use]
    pub fn without_at(self) -> Self {
        Self { at: None, ..self }
    }

    /// The fault with the count of bytes that the decode had read where it stopped; a count of 0 is none.
    fn read_to(self, at: usize) -> Self {
        let at = u32::try_from(at).ok().filter(|at| *at > 0);
        Self { at, ..self }
    }
}

/// The members of the seven request tables.
const MEMBERS: [&str; 25] = [
    "request_id",
    "versions",
    "workspace",
    "principal",
    "host_session",
    "sources",
    "operations",
    "directory",
    "existing_project",
    "handle",
    "query",
    "limit",
    "deadline_ms",
    "candidates",
    "source",
    "key",
    "revision",
    "write_id",
    "put",
    "correct",
    "retire",
    "refer",
    "offer",
    "work",
    "result",
];

/// The most bytes of a refused line that [`request_fault`] reads a second time for its member.
const REREAD_BYTES: usize = 64 * 1024;

/// The fault of a line that [`decode_request`] refuses, given with or without its line feed; `None` for a line it
/// decodes. The line is decoded for it; a provider that also wants the refusal takes both from
/// [`decode_request_or_fault`].
///
/// A line with several faults names one. A fault inside an entry of a list of the request's table (`versions`,
/// `sources`, `operations`, `candidates`) names the list and the entry's place, and no member of the entry; one inside
/// the form of a `write` or a `capture` names the form, or no member. An integer past
/// 64 bits is `wrong_type`. A line over 64 KiB is not read for its member: it names one, and an entry, only for a value
/// out of its range in a request that the decode read whole, and for every other fault it says where the decode stopped.
/// A list past its entry bound ends the decode, so there it is
/// `out_of_range` with no member, where a shorter line names the list. There an integer that its type cannot hold and
/// an operation whose value is no object are `wrong_type` too, where a shorter line reads `out_of_range` and
/// `no_operation`. A bare operation word is such an operation; one written as a list of its values, one of them out
/// of its range, names that value's member there, and a `write` or a `capture` written as one that holds no form or more
/// than one is `out_of_range`.
pub fn request_fault(line: &[u8]) -> Option<Fault> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    checked(line).err().map(|refused| fault_of(line, &refused))
}

/// The fault of `line`, given without its line feed, that [`checked`] refused.
fn fault_of(line: &[u8], refused: &Refused) -> Fault {
    let short = line.len() <= REREAD_BYTES;
    match refused {
        Refused::Unread => Fault::UNREAD,
        Refused::Undecoded(error) => undecoded_fault(line, short, error),
        // The derived decode also reads a request written as a list of its values.
        _ if short && matches!(stopped(line, 0), Stop::NoObject) => {
            Fault::of(Rule::NoOperation, None)
        }
        Refused::OutOfRange(member, entry) => {
            Fault::of(Rule::OutOfRange, Some(member)).in_entry(*entry)
        }
        // On a line read for its member the request is an object, so what is written as a list is an entry of `list`
        // or, of a `write` or a `capture`, its form or what stands in it.
        Refused::Listed(list) => Fault::of(Rule::WrongType, list.filter(|_| short)),
    }
}

/// The fault of a line the typed decode refused with `error`: the rule from the class and the first words of the
/// error, which no text of the line precedes, and the member from the place where the decode stopped.
fn undecoded_fault(line: &[u8], short: bool, error: &serde_json::Error) -> Fault {
    // The error's text can quote a value of the line, at several times its length. Its first 64 bytes hold its fixed
    // words and a quoted member of [`MEMBERS`], and the write ends with an error where the text is longer.
    let mut opening = [0; 64];
    let _ = write!(&mut opening[..], "{error}");
    let message = String::from_utf8_lossy(&opening);
    let syntax = matches!(error.classify(), Category::Syntax | Category::Eof);
    // The count of bytes that the decode had read where it stopped, which the fault carries for a line of any length.
    let at = error.column();
    // The second read keeps no value of the line; it holds one byte for each list or object open around its place,
    // which no depth bounds but the line's length. It passes over an escape that stands for no character, which the
    // first one's error names.
    if syntax && (message.contains("escape") || serde_json::from_slice::<IgnoredAny>(line).is_err())
    {
        return Fault::of(Rule::NotJson, None).read_to(at);
    }
    let past_its_type = if short {
        Rule::OutOfRange
    } else {
        Rule::WrongType
    };
    let rules = [
        ("unknown variant `", Rule::NoOperation),
        ("unknown field `", Rule::UnknownMember),
        ("missing field `", Rule::MissingMember),
        ("duplicate field `", Rule::RepeatedMember),
        (PAST_ITS_BOUND, Rule::OutOfRange),
        (NOT_ONE_FORM, Rule::OutOfRange),
        (NO_SUCH_WORD, Rule::OutOfRange),
        ("invalid value: integer `", past_its_type),
        // Two syntax errors of a line that is JSON: a number no type holds, and an object written as a list of more
        // values than it has members.
        ("number out of range", Rule::WrongType),
        ("trailing characters", Rule::WrongType),
    ];
    let rule = rules.iter().find(|(words, _)| message.starts_with(words));
    let what = match rule {
        Some((_, what)) => *what,
        // Every other syntax error of a line that is JSON is of its outer form.
        None if syntax => Rule::NoOperation,
        None => Rule::WrongType,
    };
    if !short {
        return Fault::of(what, None).read_to(at);
    }
    // The column is a place in `line`, counted in bytes from its start as [`stopped`] counts: [`checked`] refuses a
    // line feed within the line, behind which the decoder would count anew, and the decoder's reader of a slice counts
    // a column in bytes, not in characters. The second is how that reader behaves and no promise of its documentation;
    // `a_member_at_fault_is_named_behind_multi_byte_text_and_an_escaped_name` holds it. The column is the count of
    // bytes the decode took, or one more where the error is at a byte it looked at and did not take. It is 0 where
    // the decoder gives its error no place, as for a bare operation word, whose line holds no object. A `write` or a
    // `capture` of another number of forms than one and a `result` of another number of answers have no one member at
    // fault, and the place of the last is behind the object, at a member that may follow it.
    let (member, entry) = match (what, stopped(line, at)) {
        (_, Stop::NoObject) => return Fault::of(Rule::NoOperation, None).read_to(at),
        _ if message.starts_with(NOT_ONE_FORM) => (None, None),
        (Rule::WrongType | Rule::OutOfRange, Stop::In(member, entry)) if at > 0 => {
            (Some(member), entry)
        }
        // The error quotes the member.
        (Rule::MissingMember | Rule::RepeatedMember, Stop::Outside) => {
            let quoted = message.split('`').nth(1);
            let member = MEMBERS.into_iter().find(|member| quoted == Some(*member));
            (member, None)
        }
        // A member that an entry of a list lacks, repeats or does not define is none of the request's: the fault
        // names the list and the entry, and no member of the entry.
        (
            Rule::MissingMember | Rule::RepeatedMember | Rule::UnknownMember,
            Stop::In(member, Some(entry)),
        ) => (Some(member), Some(entry)),
        _ => (None, None),
    };
    Fault::of(what, member).in_entry(entry).read_to(at)
}

/// Where the typed decode of a line stopped.
enum Stop {
    /// The line holds no operation whose value is an object.
    NoObject,
    /// Between the request's members or behind them.
    Outside,
    /// In the value of this member and, where the tables give that member a list and the decode stopped in one of its
    /// entries or at that entry's end, the entry's place, counted from 0.
    In(&'static str, Option<u32>),
}

/// The members of the request tables whose value is a list.
const LISTS: [&str; 4] = ["versions", "sources", "operations", "candidates"];

/// Where in `line` the typed decode that stopped behind `at` bytes was. The decode reads one operation, so what stands
/// behind it is not looked at.
fn stopped(line: &[u8], at: usize) -> Stop {
    let mut stop = Stop::NoObject;
    if let Some(line) = text(line) {
        let operations = ["bind", "find", "read", "reach", "end", "write", "capture"];
        Reader::new(line).object(&operations, |line, _| {
            if line.peek()? != b'{' {
                return None;
            }
            stop = Stop::Outside;
            line.object(&MEMBERS, |line, member| {
                let member = MEMBERS[member];
                let mut entry = None;
                // A list that the decode stopped in is read entry by entry, up to the entry that holds the place.
                let passed = if LISTS.contains(&member) && line.peek()? == b'[' && line.at() < at {
                    let mut ahead = 0;
                    let whole = line.list(|line| {
                        line.raw()?;
                        (line.at() < at).then(|| ahead += 1)
                    });
                    entry = whole.is_none().then_some(ahead);
                    whole.is_some()
                } else {
                    line.raw().is_some()
                };
                if passed && line.at() < at {
                    return Some(());
                }
                stop = Stop::In(member, entry);
                None
            });
            None
        });
    }
    stop
}

impl Request {
    pub fn request_id(&self) -> &str {
        match self {
            Self::Bind(bind) => &bind.request_id,
            Self::Find(find) => &find.request_id,
            Self::Read(read) => &read.request_id,
            Self::Reach(reach) => &reach.request_id,
            Self::End(end) => &end.request_id,
            Self::Write(write) => &write.request_id,
            Self::Capture(capture) => &capture.request_id,
        }
    }

    pub(crate) fn in_range(&self) -> bool {
        self.out_of_range().is_none()
    }

    /// The first member, in its table's order, whose value lies outside its bounds and, where that member is a list
    /// that one entry puts out of its range, the place of the first such entry, counted from 0, for a fault's `entry`.
    fn out_of_range(&self) -> Option<(&'static str, Option<u32>)> {
        if !bytes_within(self.request_id(), REQUEST_ID_BYTES) {
            return Some(("request_id", None));
        }
        let member = match self {
            Self::Bind(bind) => bind.out_of_range(),
            // A Find's candidates are many and are weighed once: the Find gives the entry itself.
            Self::Find(find) => return find.out_of_range(),
            Self::Read(read) => read.out_of_range(),
            Self::Reach(reach) => reach.out_of_range(),
            Self::End(end) => end.out_of_range(),
            Self::Write(write) => write.out_of_range(),
            Self::Capture(capture) => capture.out_of_range(),
        }?;
        Some((member, self.entry_out_of_range(member)))
    }

    /// The place, counted from 0, of the first entry that puts the list `member` of a Bind or of a `reach` out of its
    /// range: a list of at most 16 entries, gone over a second time. `None` for a member that is no such list, and for
    /// a list that its count of entries puts out of its range.
    fn entry_out_of_range(&self, member: &str) -> Option<u32> {
        let word_out = |word: &String| !word_ok(word);
        place(match (self, member) {
            (Self::Bind(bind), "versions") => first_out(&bind.versions, |version| *version == 0),
            (Self::Bind(bind), "sources") => first_out(&bind.sources, word_out),
            (Self::Bind(bind), "operations") => first_out(&bind.operations, word_out),
            (Self::Reach(reach), "sources") => {
                let mut named = HashSet::new();
                (reach.sources.iter())
                    .position(|entry| !(entry.in_range() && named.insert(&entry.source)))
            }
            _ => None,
        })
    }
}

/// A place in a list as a fault holds it.
fn place(at: Option<usize>) -> Option<u32> {
    at.and_then(|at| u32::try_from(at).ok())
}

/// The place of the first of `items` that `out` holds out of its range or that repeats one ahead of it.
fn first_out<T: Eq + std::hash::Hash>(
    items: &[T],
    mut out: impl FnMut(&T) -> bool,
) -> Option<usize> {
    let mut seen = HashSet::new();
    items
        .iter()
        .position(|item| out(item) || !seen.insert(item))
}

impl BindRequest {
    fn out_of_range(&self) -> Option<&'static str> {
        if !distinct_within(&self.versions, MAX_LIST_ENTRIES) || self.versions.contains(&0) {
            Some("versions")
        } else if !bytes_within(&self.workspace, NAME_BYTES) {
            Some("workspace")
        } else if !bytes_within(&self.principal, NAME_BYTES) {
            Some("principal")
        } else if !bytes_within(&self.host_session, NAME_BYTES) {
            Some("host_session")
        } else if !words_ok(&self.sources) {
            Some("sources")
        } else if !words_ok(&self.operations) {
            Some("operations")
        } else {
            mapping_out_of_range(self.directory.as_deref(), self.existing_project)
        }
    }
}

/// The first of `directory` and `existing_project`, of a Bind or of an entry of `reach`, that is out of its bounds.
fn mapping_out_of_range(directory: Option<&str>, existing_project: bool) -> Option<&'static str> {
    let directory_ok = directory.is_none_or(|directory| {
        directory.starts_with('/')
            && directory.len() <= MAX_DIRECTORY_BYTES
            && !directory.contains('\0')
    });
    if !directory_ok {
        Some("directory")
    } else if existing_project && directory.is_none() {
        Some("existing_project")
    } else {
        None
    }
}

impl FindRequest {
    /// As [`Request::out_of_range`], with the place of the first entry that puts `sources` or `candidates` out of its
    /// range: the candidates are gone over once.
    fn out_of_range(&self) -> Option<(&'static str, Option<u32>)> {
        // The place of the first candidate that is out of its range, names a source the Find does not ask or repeats
        // the source and key of one ahead of it; the outer `None` for candidates that are within their range.
        let candidates_out = |candidates: &[Candidate]| {
            let mut seen = HashSet::new();
            let first = candidates.iter().position(|candidate| {
                !(candidate.in_range()
                    && self.sources.contains(&candidate.source)
                    && seen.insert((&candidate.source, &candidate.key)))
            });
            (candidates.len() > MAX_CANDIDATES || first.is_some()).then_some(first)
        };
        let member = |member| Some((member, None));
        if !bytes_within(&self.handle, HANDLE_BYTES) {
            member("handle")
        } else if self.query.len() > MAX_QUERY_BYTES {
            member("query")
        } else if !words_ok(&self.sources) {
            let first = first_out(&self.sources, |word| !word_ok(word));
            Some(("sources", place(first)))
        } else if !(LIMIT.0..=LIMIT.1).contains(&self.limit) {
            member("limit")
        } else if !(DEADLINE_MS.0..=DEADLINE_MS.1).contains(&self.deadline_ms) {
            member("deadline_ms")
        } else {
            let first = self.candidates.as_deref().and_then(candidates_out)?;
            Some(("candidates", place(first)))
        }
    }
}

impl Candidate {
    /// The text a provider matches the query's terms against: the fields joined by a line feed. No term of
    /// [`query_terms`](crate::query_terms) holds a line feed, so none matches across two fields.
    #[must_use]
    pub fn matched_text(&self) -> String {
        self.fields.join("\n")
    }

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
        if !bytes_within(&self.handle, HANDLE_BYTES) {
            Some("handle")
        } else if !word_ok(&self.source) {
            Some("source")
        } else if !bytes_within(&self.key, KEY_BYTES) {
            Some("key")
        } else if self.revision > MAX_REVISION {
            Some("revision")
        } else if !(DEADLINE_MS.0..=DEADLINE_MS.1).contains(&self.deadline_ms) {
            Some("deadline_ms")
        } else {
            None
        }
    }
}

impl ReachRequest {
    fn out_of_range(&self) -> Option<&'static str> {
        if !bytes_within(&self.handle, HANDLE_BYTES) {
            return Some("handle");
        }
        let mut named = HashSet::new();
        let sources_ok = (1..=MAX_LIST_ENTRIES).contains(&self.sources.len())
            && (self.sources.iter()).all(|entry| entry.in_range() && named.insert(&entry.source));
        (!sources_ok).then_some("sources")
    }
}

impl ReachSource {
    fn in_range(&self) -> bool {
        alias_ok(&self.source)
            && bytes_within(&self.workspace, NAME_BYTES)
            && mapping_out_of_range(self.directory.as_deref(), self.existing_project).is_none()
    }
}

impl EndRequest {
    fn out_of_range(&self) -> Option<&'static str> {
        if !bytes_within(&self.handle, HANDLE_BYTES) {
            Some("handle")
        } else if !self.source.as_deref().is_none_or(alias_ok) {
            Some("source")
        } else {
            None
        }
    }
}

impl WriteRequest {
    fn out_of_range(&self) -> Option<&'static str> {
        if !bytes_within(&self.handle, HANDLE_BYTES) {
            Some("handle")
        } else if !word_ok(&self.source) {
            Some("source")
        } else if !bytes_within(&self.write_id, WRITE_ID_BYTES) {
            Some("write_id")
        } else if !(DEADLINE_MS.0..=DEADLINE_MS.1).contains(&self.deadline_ms) {
            Some("deadline_ms")
        } else if !self.form.in_range(&self.source) {
            Some(self.form.word())
        } else {
            None
        }
    }
}

impl WriteForm {
    /// The form's member on the line.
    fn word(&self) -> &'static str {
        match self {
            Self::Put(_) => "put",
            Self::Correct(_) => "correct",
            Self::Retire(_) => "retire",
            Self::Refer(_) => "refer",
        }
    }

    /// The pair that the form names; a `put` names none.
    pub(crate) fn pair(&self) -> Option<(&str, u64)> {
        match self {
            Self::Put(_) => None,
            Self::Correct(it) => Some((&it.key, it.revision)),
            Self::Retire(it) => Some((&it.key, it.revision)),
            Self::Refer(it) => Some((&it.key, it.revision)),
        }
    }

    fn in_range(&self, source: &str) -> bool {
        let pair_ok =
            |key: &str, revision: u64| bytes_within(key, KEY_BYTES) && revision <= MAX_REVISION;
        match self {
            Self::Put(put) => content_ok(&put.content),
            Self::Correct(correct) => {
                pair_ok(&correct.key, correct.revision) && content_ok(&correct.content)
            }
            Self::Retire(retire) => {
                pair_ok(&retire.key, retire.revision)
                    && retire.order.is_some() == (source == HOST_REFERENCES_SOURCE)
                    && retire.order.is_none_or(|order| order <= MAX_REVISION)
            }
            Self::Refer(refer) => {
                pair_ok(&refer.key, refer.revision)
                    && refer.order <= MAX_REVISION
                    && refer.fields.len() <= MAX_CANDIDATE_FIELDS
                    && refer.fields.iter().map(String::len).sum::<usize>()
                        <= MAX_REFERENCE_FIELDS_TOTAL_BYTES
            }
        }
    }
}

impl CaptureRequest {
    fn out_of_range(&self) -> Option<&'static str> {
        if !bytes_within(&self.handle, HANDLE_BYTES) {
            Some("handle")
        } else if !(DEADLINE_MS.0..=DEADLINE_MS.1).contains(&self.deadline_ms) {
            Some("deadline_ms")
        } else if !self.form.in_range() {
            Some(self.form.word())
        } else {
            None
        }
    }
}

impl CaptureForm {
    /// The form's member on the line.
    fn word(&self) -> &'static str {
        match self {
            Self::Offer(_) => "offer",
            Self::Work(_) => "work",
            Self::Result(_) => "result",
        }
    }

    fn in_range(&self) -> bool {
        let parts = match self {
            Self::Offer(OfferForm { parts }) => parts,
            Self::Work(WorkForm {}) => return true,
            Self::Result(ResultForm { work_id, result }) => {
                let is_within = match result {
                    WorkResult::Output(output) => output.len() <= MAX_WORK_OUTPUT_BYTES,
                    WorkResult::Outcome(_) => true,
                };
                return bytes_within(work_id, WORK_ID_BYTES) && is_within;
            }
        };
        let mut ids = HashSet::new();
        (1..=MAX_OFFER_PARTS).contains(&parts.len())
            && (parts.iter()).all(|part| {
                bytes_within(&part.id, PART_ID_BYTES)
                    && ids.insert(&part.id)
                    && !part.text.is_empty()
                    && part.source.as_deref().is_none_or(word_ok)
            })
            && parts.iter().map(|part| part.text.len()).sum::<usize>() <= MAX_OFFER_TEXT_BYTES
    }
}

/// Whether the three texts lie within a `write`'s bounds. A rationale may be empty, and a category is more than white
/// space.
fn content_ok(content: &MemoryContent) -> bool {
    let texts = [&content.category, &content.summary, &content.rationale];
    bytes_within(&content.category, WRITE_CATEGORY_BYTES)
        && !content.category.trim().is_empty()
        && !content.summary.is_empty()
        && texts.into_iter().map(String::len).sum::<usize>() <= MAX_WRITE_CONTENT_BYTES
}

/// Decodes an optional member only from a value of its own type, so an explicit `null` is refused.
pub(crate) fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// The error of a list that [`bounded`] refuses at its first excess entry.
const PAST_ITS_BOUND: &str = "a list past its bound";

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
                Some(_) => Err(A::Error::custom(PAST_ITS_BOUND)),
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
pub(crate) fn word_ok(word: &str) -> bool {
    bytes_within(word, WORD_BYTES)
        && word
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

/// A source name that the ranges step takes in an entry of a `reach` or in an `end`: any but `memory` and `host_records`.
/// [`HOST_REFERENCES_SOURCE`] passes here, though it is no alias: a `reach` that names it is denied behind this step, and an
/// `end` of it is answered as one of any other source.
fn alias_ok(source: &str) -> bool {
    word_ok(source) && source != "memory" && source != HOST_RECORDS_SOURCE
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
