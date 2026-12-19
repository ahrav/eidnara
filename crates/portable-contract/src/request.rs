//! Requests are closed: a line decodes only when it holds exactly the fields and words the contract defines,
//! each within its bounds.

use std::collections::HashSet;

use serde::{Deserialize, Deserializer, Serialize};

use crate::{
    DEADLINE_MS, HANDLE_BYTES, KEY_BYTES, LIMIT, MAX_CANDIDATE_FIELD_BYTES, MAX_CANDIDATE_FIELDS,
    MAX_CANDIDATES, MAX_DIRECTORY_BYTES, MAX_LINE_BYTES, MAX_LIST_ENTRIES, MAX_QUERY_BYTES,
    MAX_REVISION, NAME_BYTES, REQUEST_ID_BYTES, SOURCE_BYTES,
};

/// One request line: a JSON object with one member, named for the operation, whose value is its request.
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
    pub versions: Vec<u32>,
    /// The host's stable id for the workspace.
    pub workspace: String,
    pub principal: String,
    pub host_session: String,
    /// The sources the host allows this binding.
    pub sources: Vec<String>,
    /// The operations the host allows this binding.
    pub operations: Vec<Operation>,
    /// Where the host's session runs. It identifies nothing and is never sent to the daemon.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub directory: Option<String>,
    /// The statement that the workspace is the existing project at `directory`; its one value is `true`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub existing_project: Option<bool>,
}

/// An operation a host allows a binding and a build serves for a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Find,
    Read,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindRequest {
    pub request_id: String,
    pub handle: String,
    pub query: String,
    pub sources: Vec<String>,
    pub limit: u32,
    pub deadline_ms: u32,
    /// Records of a source the host owns, ranked against the query and kept nowhere.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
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

/// Decodes one request line, given without its newline.
///
/// A line over [`MAX_LINE_BYTES`] is refused unread, so its refusal carries no request id. Every other line is
/// refused when it does not parse as exactly one request, when a field is unknown, repeated, missing or of
/// another JSON type, when a number has a fraction or an exponent, or when a value is out of range.
pub fn decode_request(line: &[u8]) -> Result<Request, Malformed> {
    if line.len() >= MAX_LINE_BYTES {
        return Err(Malformed { request_id: None });
    }
    let Ok(request) = serde_json::from_slice::<Request>(line) else {
        return Err(Malformed {
            request_id: loose_request_id(line),
        });
    };
    let request_id = request.request_id();
    if !bytes_within(request_id, REQUEST_ID_BYTES) {
        return Err(Malformed { request_id: None });
    }
    if !request.in_range() {
        return Err(Malformed {
            request_id: Some(request_id.to_owned()),
        });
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

    fn in_range(&self) -> bool {
        match self {
            Self::Bind(bind) => bind.in_range(),
            Self::Find(find) => find.in_range(),
            Self::Read(read) => read.in_range(),
        }
    }
}

impl BindRequest {
    fn in_range(&self) -> bool {
        let directory_ok = match &self.directory {
            None => true,
            Some(directory) => {
                directory.starts_with('/')
                    && directory.len() <= MAX_DIRECTORY_BYTES
                    && !directory.contains('\0')
            }
        };
        let statement_ok = match self.existing_project {
            None => true,
            Some(statement) => statement && self.directory.is_some(),
        };
        distinct_within(&self.versions, MAX_LIST_ENTRIES)
            && !self.versions.contains(&0)
            && bytes_within(&self.workspace, NAME_BYTES)
            && bytes_within(&self.principal, NAME_BYTES)
            && bytes_within(&self.host_session, NAME_BYTES)
            && sources_ok(&self.sources)
            && distinct_within(&self.operations, 2)
            && directory_ok
            && statement_ok
    }
}

impl FindRequest {
    fn in_range(&self) -> bool {
        let candidates_ok = match &self.candidates {
            None => true,
            Some(candidates) => {
                let mut seen = HashSet::new();
                !candidates.is_empty()
                    && candidates.len() <= MAX_CANDIDATES
                    && candidates.iter().all(|candidate| {
                        self.sources.contains(&candidate.source)
                            && seen.insert((&candidate.source, &candidate.key))
                            && candidate.in_range()
                    })
            }
        };
        bytes_within(&self.handle, HANDLE_BYTES)
            && self.query.len() <= MAX_QUERY_BYTES
            && sources_ok(&self.sources)
            && (LIMIT.0..=LIMIT.1).contains(&self.limit)
            && (DEADLINE_MS.0..=DEADLINE_MS.1).contains(&self.deadline_ms)
            && candidates_ok
    }
}

impl Candidate {
    fn in_range(&self) -> bool {
        let field_bytes: usize = self.fields.iter().map(String::len).sum();
        bytes_within(&self.key, KEY_BYTES)
            && self.revision <= MAX_REVISION
            && !self.fields.is_empty()
            && self.fields.len() <= MAX_CANDIDATE_FIELDS
            && field_bytes <= MAX_CANDIDATE_FIELD_BYTES
    }
}

impl ReadRequest {
    fn in_range(&self) -> bool {
        bytes_within(&self.handle, HANDLE_BYTES)
            && source_ok(&self.source)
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

fn bytes_within(text: &str, (fewest, most): (usize, usize)) -> bool {
    (fewest..=most).contains(&text.len())
}

fn distinct_within<T: Eq + std::hash::Hash>(items: &[T], most: usize) -> bool {
    let mut seen = HashSet::new();
    !items.is_empty() && items.len() <= most && items.iter().all(|item| seen.insert(item))
}

fn source_ok(source: &str) -> bool {
    bytes_within(source, SOURCE_BYTES)
        && source
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

fn sources_ok(sources: &[String]) -> bool {
    distinct_within(sources, MAX_LIST_ENTRIES) && sources.iter().all(|source| source_ok(source))
}

/// The request id of a line that failed to decode, when the line is one object with one operation member whose
/// value holds `request_id` once, as a string within its bounds.
fn loose_request_id(line: &[u8]) -> Option<String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum Loose {
        Bind(LooseBody),
        Find(LooseBody),
        Read(LooseBody),
    }
    #[derive(Deserialize)]
    struct LooseBody {
        request_id: Option<String>,
    }
    let (Loose::Bind(body) | Loose::Find(body) | Loose::Read(body)) =
        serde_json::from_slice(line).ok()?;
    body.request_id
        .filter(|request_id| bytes_within(request_id, REQUEST_ID_BYTES))
}
