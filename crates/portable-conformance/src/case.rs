//! The case format: one JSON file holds one case, and every file of a directory is read and checked before
//! any case runs.
//!
//! A case names its workspaces, memories, gateways and directories by case-local names and never holds a key,
//! a handle or a revision of a provider. Every object is closed: a file with an unknown statement, an unknown
//! field or word, a name used before it is declared or an expectation that no answer can meet is refused. What a `write` of
//! `host_references` answers turns on the hand-ins ahead of it, so there the loader weighs no `order`, and of a key's history
//! only whether an earlier `refer` of the case handed in what a `changed_reference` names.
//!
//! A case holds at most four gateways bound at once: the pinned build, which the suite runs on, serves five
//! connections, and four gateways and one seeding run use all five. The default branch's build serves sixteen. Each
//! bound gateway holds a connection and each seeded statement opens one for its commit. A case that needs
//! more gateways closes one, or ends its binding, before it binds the next, and the loader refuses one that does not. A real build takes
//! each seeded statement as arguments of one command, cut at 131,071 bytes each, so a statement must also fit the
//! host's whole argument budget with the provider's environment.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt;
use std::fs::DirEntry;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use portable_contract::{
    Addition, BindRequest, CONTRACT_VERSION, CONTRACT_VERSION_2, Candidate, CaptureRequest,
    CorrectForm, Coverage, EndRequest, Fault, FindRequest, Freshness, Gap, HOST_RECORDS_SOURCE,
    HOST_REFERENCES_SOURCE, Label, MAX_LINEAGE_BYTES, MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES,
    MemoryContent, NAME_BYTES, Operation, PutForm, REJECTED_APPROACH, ReachRequest, ReachSource,
    ReadRequest, ReferForm, Refusal, Request, ResultForm, Retention, RetireForm, SERVED_VERSIONS,
    SourceReport, Unsupported, UnsupportedReason, WorkOutcome, WriteForm, WriteRequest,
    decode_request, expired, has_rules_of_2, query_terms,
};
use serde::de::{DeserializeOwned, Error as _, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};

use crate::provider::{
    BIND_FIELDS, Caution, DELETES_NO_PROJECT, ERASES_NO_OWN, FIND_FIELDS, OWN_WITHOUT_AUTHOR,
    READ_FIELDS, Sent, SentCapture, StoreState,
};
use crate::suite::{REQUEST_IDS, unleased};

const MAX_WORKSPACE_NAME_BYTES: usize = 200;

/// The most entries of a case directory, which holds case files alone.
const MAX_ENTRIES: usize = 1024;

const MAX_FILE_BYTES: usize = 1_048_576;

pub(crate) const MAX_DIRECTORY_NAME_BYTES: usize = 255;

/// The most gateways a case holds bound at once.
const MAX_BOUND_GATEWAYS: usize = 4;

/// The source of every memory a case puts.
pub(crate) const MEMORY_SOURCE: &str = "memory";

/// Whether both versions of the contract name the source.
pub(crate) fn of_contract(source: &str) -> bool {
    source == MEMORY_SOURCE || source == HOST_RECORDS_SOURCE
}

/// Whether a version behind the first names the source, and so may list it: every other name there is an alias of the
/// host's. Version 3 alone names `host_references`.
pub(crate) fn named_by(version: u32, source: &str) -> bool {
    of_contract(source) || Addition::References.is_in(version) && source == HOST_REFERENCES_SOURCE
}

/// The versions that have the rules of version 2, of those this crate knows. A build may serve any of them and leave the
/// others out.
pub(crate) fn versions_with_rules_of_2() -> impl Iterator<Item = u32> {
    (SERVED_VERSIONS.iter().copied()).filter(|version| has_rules_of_2(*version))
}

/// Whether the source takes a `write` of the form, where it takes one at all.
pub(crate) fn takes_form(source: &str, form: &WriteForm) -> bool {
    match form {
        WriteForm::Put(_) | WriteForm::Correct(_) => source != HOST_REFERENCES_SOURCE,
        WriteForm::Refer(_) => source == HOST_REFERENCES_SOURCE,
        WriteForm::Retire(_) => true,
    }
}

/// Whether a capability of the source may name the class, or none, on a binding of the version: version 1 defines no class,
/// and the later ones `transient` for `host_records`, `reference` for `host_references`, which version 3 alone lists, and
/// `durable` for `memory`.
pub(crate) fn may_name(source: &str, class: Option<Retention>, version: u32) -> bool {
    let own = match source {
        HOST_RECORDS_SOURCE => Retention::Transient,
        HOST_REFERENCES_SOURCE => Retention::Reference,
        _ => Retention::Durable,
    };
    (Addition::References.is_in(version) || source != HOST_REFERENCES_SOURCE)
        && class.is_none_or(|class| has_rules_of_2(version) && class == own)
}

/// The word of Bind's `operations` that allows a binding of version 2 its `reach`.
pub(crate) const REACH_WORD: &str = "reach";

/// The word of Bind's `operations` that allows a binding of version 2 its `end`s.
pub(crate) const END_WORD: &str = "end";

/// The word of Bind's `operations` that allows the provider to hand the binding model work.
const INFER_WORD: &str = "infer";

/// The operations that work on an answer of the host's own model.
const NEEDING_INFERENCE: [Operation; 2] = [Operation::Capture, Operation::Summarize];

/// Whether Bind's `operations` list this one of [`NEEDING_INFERENCE`] without `infer`.
pub(crate) fn lacks_inference(operations: &[String], operation: Operation) -> bool {
    let lists = |word: &str| operations.iter().any(|listed| listed == word);
    NEEDING_INFERENCE.contains(&operation) && lists(operation.word()) && !lists(INFER_WORD)
}

/// What a binding of version 2 lacks where the build lists `capture` and `summarize`: each of the two that Bind's
/// `operations` list without `infer`.
pub(crate) fn lacking_inference(operations: &[String]) -> Vec<Unsupported> {
    (NEEDING_INFERENCE.into_iter())
        .filter(|operation| lacks_inference(operations, *operation))
        .map(|operation| Unsupported {
            operation,
            reason: UnsupportedReason::NeedsInference,
        })
        .collect()
}

/// Whether both hold the same entries in any order, where `other` names no entry twice.
pub(crate) fn holds_alike(one: &[Unsupported], other: &[Unsupported]) -> bool {
    one.len() == other.len() && other.iter().all(|entry| one.contains(entry))
}

/// The source whose Find a case needs where it states a caution or hides a memory: a provider that lists it serves
/// both statements. A run by [`run_with_marks`](crate::run_with_marks) leaves this need out.
pub const CAUTIONED_SOURCE: &str = "cautioned";

/// The refusal of a prefix whose answer cannot hold the first results and the reports of its longer Find's, where a
/// prefix may vouch for its cut beside a longer Find's `scan_bound` (`one_report`).
const CLASH: &str = "a prefix expects another answer than the Find it is a prefix of";

/// The refusal of Finds joined across a write of a memory they find, which changes its entry.
const ACROSS: &str = "a Find equals or is a prefix of an answer that found its memory at another revision, label or \
                      visibility";

/// The refusal of Finds joined across a write of a memory an answer may hold and does not name.
const UNNAMED: &str = "a Find equals or is a prefix of an answer across a caution, a hide, a retirement or a correction of a \
                       memory it may find and does not name, unless its count names every memory it finds";

/// The refusal, left open, of a prefix whose longer answer names a memory the prefix cannot hold at its entry and
/// leaves its rank to the provider.
const RANKED: &str = "a prefix's longer answer names a memory the prefix cannot hold as that answer holds it, and no \
                      order the answer states ranks the memory past the prefix's cut";

/// A hide, a retirement or a correction can change which rows a bounded scan reaches.
const BOUNDED: &str = "a Find equals or is a prefix of an answer across a hide, a retirement or a correction under a \
                       scan bound";

/// The refusal of a memory a Find states that its answer cannot hold at the memory's latest revision.
const POOL: &str = "is stated where the Find's answer cannot hold it at its latest revision: the copy its source \
                    answers from lacks it, holds it at another revision, or the binding no longer sees it";

/// The refusal of a count above the memories a Find's pool, or joined Finds' pools, hold.
const POOLED: &str = "a Find's count passes the memories its pool holds";

/// The refusal of joined Reads by the key of a memory written between them.
const LATER: &str =
    "a Read equals an answer of the memory its key names, made before a write of it";

/// The refusal of a report whose freshness the copy and the records the binding sees decide otherwise.
const STALE: &str = "a report says stale exactly where the copy its source answers from differs from the binding's \
                     visible records in a key or a revision, and joined Finds report one word, and of \
                     `host_references` wherever its query holds a term";

const LOSS: &str = "a Find behind the loss of the store reports a source it reads unavailable, or complete and current \
                    where its query may hold no term";

const EMPTY: &str = "a Find of the empty query reads no record, so each source it searches is complete and current, \
                     and so is each prefix of it";

/// What a write statement does to the memory it names: a correction or a retirement changes its entry, and a
/// caution or a hide marks it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Write {
    Correct,
    Retire,
    Caution,
    Hide,
}

impl Write {
    /// Whether the write is a caution or a hide.
    fn marks(self) -> bool {
        match self {
            Self::Correct | Self::Retire => false,
            Self::Caution | Self::Hide => true,
        }
    }
}

/// The loader evaluates expiry at a fixed instant: 9 September 2001 UTC, 10^12 ms after the epoch.
const LAPSED_BY_MS: u64 = 1_000_000_000_000;

/// One case. Its derived `Deserialize` applies neither the once-only rule for members nor the one-form rule;
/// [`load_cases`] applies both, and [`Case::check`] the rest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    /// A capability the case needs beside those of its calls. A Find or a Read needs its operation on each source
    /// it asks that the Bind request of its own gateway's binding allows with that operation, unless its line is
    /// malformed or the case expects it refused, of this call or of a call it equals, or unless the source is
    /// forced `denied`: Finds joined by `equal_to` or by `prefix_of`, through any number of them, answer one report
    /// for a source, but that a prefix may vouch for its cut where a longer Find reports the scan bound, and that
    /// report is `denied` where one of them expects it so or its binding does not allow it, and Reads
    /// joined by `equal_to` answer `denied` where one of them expects it or its binding does not allow it. A `write` that
    /// its binding allows needs `write` on its source, a `capture` that its binding allows `capture` on `memory`, and any
    /// other of the two adds no need. An `offer` that expects `unsupported_use` needs Find on each source but `memory` that
    /// its parts name too, without which that source is one that the build does not serve. A Bind that expects `unsupported`
    /// needs each operation it names there on `memory`.
    /// A case
    /// is not served when the first accepted Bind answer of the case does not list each capability it needs; a
    /// case that needs none always runs. A case that states a caution or hides a memory also needs Find on
    /// [`CAUTIONED_SOURCE`] but in [`run_with_marks`](crate::run_with_marks), and one with a Find that states `user_stated` Read on `memory`. No capability lists an alias
    /// that a `reach` mapped: a
    /// call on one needs its operation on `memory`. A Bind of version 2 lists the sources that the contract names alone, so
    /// a case that needs another source binds version 1 first, and one that needs what a build serves from version 3 on alone,
    /// as `capture` of a build of this source, binds that version first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability: Option<Needed>,
    /// The most rows of a binding's memory one Find counts, or under version 2 of the memory of each source it asks, and of
    /// `host_references` the most references that stand for the binding, set through the provider when the case opens. A provider
    /// that can vouch for its results at the bound may answer `complete` there, by a rule of its own: the gateway does
    /// once it holds `limit` rows that each hold every term it takes from the query and the first row past the bound is
    /// of an older commit than each, and the scripted provider never does. A case that expects `scan_bound` of every
    /// provider asks for a limit above its bound, or holds fewer rows of every such term inside the bound than its
    /// limit. The gateway counts toward the bound only the rows that hold such a term, and the scripted provider every
    /// row, so the two stop at the same row only where each row inside the bound and the first past it holds one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scan_bound: Option<u32>,
    pub steps: Vec<Step>,
}

/// A source and an operation that a provider's Bind answer lists in its capabilities.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Needed {
    pub source: String,
    pub operation: Operation,
}

/// One step of a case, run in the file's order: a setup statement, a store state or a call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Workspace(WorkspaceStatement),
    Put(PutStatement),
    Correct(CorrectStatement),
    Retire(RetireStatement),
    Erase(EraseStatement),
    Delete(DeleteStatement),
    Caution(CautionStatement),
    Hide(HideStatement),
    Store(StoreState),
    Lapse(LapseStatement),
    Bind(BindCall),
    Reach(ReachCall),
    End(EndCall),
    Write(WriteStep),
    Capture(CaptureCall),
    Find(FindCall),
    Read(ReadCall),
    Close(CloseCall),
}

/// A workspace the case's Binds name. `directory` is one path component under the provider's root, and
/// `existing_project` states that the workspace is the existing project there. With `unresolved`, the provider
/// leaves the directory absent, so that a mapped Bind of it is refused, and with `without_repository` it makes the
/// directory with no `.git` entry in it. Every statement of one directory says the same of both. No directory is named
/// `.git`, which would be such an entry for each other one of the case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceStatement {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub directory: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub existing_project: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unresolved: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub without_repository: bool,
}

/// A memory of a declared workspace, under a new name (`check_refuses_each_case_no_answer_can_meet`). With `author` it
/// is written in that principal's name, and with `own` beside it that principal alone finds and reads it, on a binding of
/// version 2.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PutStatement {
    pub memory: String,
    pub workspace: String,
    pub category: String,
    pub summary: String,
    pub rationale: String,
    pub writer: String,
    pub lineage: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own: bool,
}

/// A correction keeps the memory's key, workspace, category, writer, lineage and author, and whose own it is, gives it
/// new text and a revision it never held.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CorrectStatement {
    pub memory: String,
    pub summary: String,
    pub rationale: String,
}

/// The retirement of a memory that was put and not retired (`check_refuses_each_case_no_answer_can_meet`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetireStatement {
    pub memory: String,
}

/// An operator's erase of one memory, held as its retirement is. It names no principal, so a memory that is a principal's
/// `own` is refused. The loader takes it beside a bound gateway; a case for a real build closes each one ahead of it, since
/// beside a reader of its store that build's erase can stay `pending`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EraseStatement {
    pub memory: String,
}

/// An operator's delete of the memory of one workspace, held as the retirement of each live memory put in it, a
/// principal's `own` and one that a `write` put among them. A workspace stated with an existing project is refused, since
/// every workspace that maps the project would lose its memory. Of a bound gateway the same holds as of an erase. Behind it
/// no `again` sends a `write` of one of its memories: the contract refuses a `put` or a `correct` with `write_id_reused`
/// there, which the scripted provider does not. Nor does that provider take a part that waits for a `work`, or end a lease.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeleteStatement {
    pub workspace: String,
}

/// The end of the lease of a named piece with no `result`, as its time running out ends it, so that no case waits. A real
/// build ends a lease by a restart, behind which the store stays lost to a gateway that was bound ahead of it, and another
/// provider may end the lease alone: so no gateway is bound at the step, also behind an `end` of its binding, and the store
/// is not lost. The leases of other pieces may end with it, so none stands beside it, named or not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LapseStatement {
    pub piece: String,
}

/// A caution the store serves a memory with from here on, until a correction. Like a hide, it names a memory that
/// was put, is neither retired nor hidden, and stands behind the Bind that classes the case and at a store that is not
/// lost. A memory that joined Finds both hold carries one label in both, so a caution of it between them is
/// refused; and a caution, a hide, a retirement or a correction between two joined Finds that read a row, of a memory a
/// joined binding reaches that neither names, is refused unless the shorter answer's count names every memory it finds,
/// holds only memories that a sibling or the longer answer leave it, the memory not among them, or, for a caution,
/// excludes the memory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CautionStatement {
    pub memory: String,
    /// The case file's `label` member accepts `outdated` or `disputed`.
    #[serde(rename = "label")]
    pub caution: Caution,
}

/// A memory no binding sees again: a Find leaves it out, and a Read of its pair answers as an unwritten key does.
/// Liveness rules treat hidden memories as retired. A memory that joined Finds both hold is in both pools, so a hide of
/// it between them is refused; a hide of a memory neither names is refused as a caution is, also where the shorter
/// answer excludes it, and under a scan bound a hide, a retirement or a correction between joined Finds that read a
/// row, of a memory a joined binding reaches, is refused whatever they name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HideStatement {
    pub memory: String,
}

/// A Bind on a gateway. The workspace's id, directory and statement come from its workspace statement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindCall {
    pub gateway: String,
    pub workspace: String,
    pub principal: String,
    pub host_session: String,
    pub versions: Vec<u32>,
    pub sources: Vec<String>,
    pub operations: Vec<String>,
    /// Members the line's request object holds besides the request's own fields; none shares a field's name.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub extra: Map<String, Value>,
    pub expect: BindExpect,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum BindExpect {
    /// A handle for one of the request's versions, with the scope the request named. Once an expected
    /// `unsupported_version` refusal of the case has listed the served versions, the version is `choose_version` of
    /// that list and the request's versions. A Bind that offers version 2 beside another, and lists another source than
    /// `memory` or `host_records`, states its version, unless another Bind of the case, or a `reach`, an `end`, a
    /// `write` or a `capture` that expects another word than `malformed_request`, leaves one of those offered or shows the highest of them served.
    Bound {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        version: Option<u32>,
        /// The class that each capability of these sources names, by the source, or `null` where it names none. The
        /// answer lists each source. A capability names a class under version 2 alone, which the case then decides.
        #[serde(
            default,
            skip_serializing_if = "BTreeMap::is_empty",
            deserialize_with = "closed"
        )]
        retention: BTreeMap<String, Option<Retention>>,
        /// The entries of the answer's `unsupported`, in any order and no other; absent, the answer holds none. A binding
        /// of version 2 states each of `capture` and `summarize` that its Bind lists without `infer`, and the case then
        /// needs that operation on `memory`; one of another version states none. A Bind that lists either so and leaves
        /// open whether it is bound at version 2 is refused.
        #[serde(
            default,
            skip_serializing_if = "Vec::is_empty",
            deserialize_with = "closed"
        )]
        unsupported: Vec<Unsupported>,
    },
    /// A refusal with this word; with `unsupported_version`, the answer also lists served versions that share
    /// none with the request's.
    Refused(#[serde(deserialize_with = "closed")] Refusal),
}

/// A `reach` on a gateway. Each entry's workspace takes its id, directory and statement from its workspace statement,
/// as a Bind's does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReachCall {
    pub gateway: String,
    pub sources: Vec<ReachEntry>,
    /// Another gateway whose binding's handle the call sends in place of its own gateway's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle_of: Option<String>,
    pub expect: ReachExpect,
}

/// An alias and the case's name of the workspace it is to reach.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReachEntry {
    pub source: String,
    pub workspace: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ReachExpect {
    /// Every entry is mapped. A Find or a Read behind it names a memory of an entry's workspace under that entry's
    /// alias, as one names a memory of Bind's own workspace under `memory`.
    Reached,
    /// The binding does not allow the `reach`, and the build serves version 2.
    Denied,
    /// A refusal with this word. A well-formed `reach` that the binding does not allow is refused with
    /// `malformed_request` by a build of version 1 alone. Where several words apply, a provider may answer another of
    /// them, so a case gives one cause.
    Refused(#[serde(deserialize_with = "closed")] Refusal),
}

/// An `end` on a gateway: of the binding, or of the one source it names. At an unavailable store it is the gateway's first
/// call, since a gateway that an earlier one there ended gives it no answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EndCall {
    pub gateway: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Another gateway whose binding's handle the call sends in place of its own gateway's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle_of: Option<String>,
    pub expect: EndExpect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum EndExpect {
    /// The binding does not reach the source, or is ended, and every call behind this one is held to it.
    Ended,
    /// The binding does not allow the `end`, and the build serves version 2.
    Denied,
    /// Refused with this word, `malformed_request`: a line out of its form, or a build of version 1 alone.
    Refused(#[serde(deserialize_with = "closed")] Refusal),
}

/// A `write` on a gateway: one of its own members, or an earlier one of the case sent again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum WriteStep {
    Call(WriteCall),
    Again(AgainCall),
}

impl<'de> Deserialize<'de> for WriteStep {
    /// The member `again` decides the form, so that a refusal names the member at fault.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let step = if value.get("again").is_some() {
            serde_json::from_value(value).map(Self::Again)
        } else {
            serde_json::from_value(value).map(Self::Call)
        };
        step.map_err(D::Error::custom)
    }
}

/// An earlier `write` of `memory` that was `written`, sent again on this gateway: the request as it was sent, the pair of its
/// key reference among it, but for the request id and the handle. It writes nothing, and `written` stands for the whole of
/// the first answer but the request id. A named `write` that met a paused store is sent again so too, first of all steps
/// behind the release: that send settles whether the `write` took effect, is `written`, and moves its memory from there on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgainCall {
    pub gateway: String,
    /// The name of the earlier `write`.
    pub again: String,
    /// `written` with the memory of the earlier `write`, on a binding of the same workspace identity and principal; `denied`
    /// where the binding does not allow it; `unavailable` behind the loss of the store.
    pub expect: WriteExpect,
}

/// A `write` on a gateway. One that is to be `written` names its record as a setup statement does, and every later step
/// speaks of the record by that name: a `put` declares it, and a `correct` or a `retire` moves the one its key names. No
/// setup statement names it from there on, since a provider seeds by the pairs that its own seeding gave. A provider may
/// protect a record that stands as the user's own statement, so no case file of this crate asks that a `write` correct or
/// retire one whose put names the writer `user`.
///
/// One of `host_references` names no record of the case: its key and its revision are the host's own, as the case writes
/// them. The loader judges none of its answers by the `order` of the hand-ins, which the run on a provider does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WriteCall {
    pub gateway: String,
    pub source: String,
    /// Under a `write_id` that has written on this workspace and for this principal a case expects `write_id_reused` alone,
    /// for a `write` of `memory` of another form, pair or content. The same one is sent again by an [`AgainCall`]. It tells
    /// nothing of a `write` of `host_references`, whose key and `order` do.
    pub write_id: String,
    pub deadline_ms: u32,
    pub form: WriteCallForm,
    /// Another gateway whose binding's handle the call sends in place of its own gateway's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle_of: Option<String>,
    /// The call's name, by which a later `write` compares its answer with this one's or sends this one again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub expect: WriteExpect,
}

/// The form a `write` sends, with a key reference in the place of the pair it names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum WriteCallForm {
    Put(PutForm),
    Correct {
        key: KeyRef,
        #[serde(deserialize_with = "closed")]
        content: MemoryContent,
    },
    Retire {
        key: KeyRef,
        /// For `host_references` alone.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        order: Option<u64>,
    },
    Refer {
        key: String,
        revision: u64,
        order: u64,
        fields: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum WriteExpect {
    /// The `write` took effect on this memory, or, for an [`AgainCall`], did when it was first sent. The answer names, for a
    /// `put`, a key that no other memory of the case has; for a `correct`, the key sent and a revision the memory never held;
    /// for a `retire`, the pair sent.
    Written {
        memory: String,
    },
    /// The answer names the latest pair of this memory, whose key was sent.
    Changed {
        memory: String,
    },
    /// A `refer` or a `retire` of `host_references` is `written`, and the answer names the pair sent.
    WrittenReference,
    /// A `refer` or a `retire` of `host_references` is `changed`, and the answer names this pair, which an earlier `refer` of
    /// the case handed in.
    ChangedReference(HostPair),
    /// The binding reaches no live record under the key of a `correct` or a `retire`: the key was never written, its record
    /// is retired, or it is another workspace's or another principal's own; or no reference stands under the host's key.
    Missing {
        /// An earlier `write` that expects `missing`, whose answer this one equals in every member but the request id: the
        /// word is all that either holds, so the run compares no more than it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        equal_to: Option<String>,
    },
    /// The binding does not allow the `write`, and the build defines it.
    Denied,
    /// At an unavailable store, where each allowed `write` has this answer. At one that stands a case cannot expect it:
    /// whether the `write` took effect would stay open, and with it what each later step answers. At a paused store one
    /// named `write` of `memory` expects it, and the case sends that one again behind the release, which settles it.
    Unavailable,
    Refused(#[serde(deserialize_with = "closed")] Refusal),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureCall {
    pub gateway: String,
    pub deadline_ms: u32,
    pub form: CaptureCallForm,
    /// Another gateway whose binding's handle the call sends in place of its own gateway's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle_of: Option<String>,
    pub expect: CaptureExpect,
}

/// The form a `capture` sends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CaptureCallForm {
    /// Each part goes on the line as the case writes it, its `source` too, so one out of the contract's form is sent to see
    /// it refused.
    Offer { parts: Vec<Map<String, Value>> },
    Work {
        /// The name by which a later `result` speaks of the piece that this step is answered.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        piece: Option<String>,
    },
    /// What came of a piece: an `outcome`, or the output which the provider's stand-in for the host's model writes
    /// ([`Provider::infer`]).
    ///
    /// [`Provider::infer`]: crate::Provider::infer
    Result {
        /// The piece whose lease the `result` names. With none the suite sends a `work_id` that no provider gave out.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        piece: Option<String>,
        /// What the host's model answers of the piece.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        answer: Vec<Quotation>,
        /// The word that the host hands back in the place of what its model answers.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        outcome: Option<WorkOutcome>,
    },
}

/// One entry of what the host's model answers: words of a part, and who the model says spoke them, true or not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quotation {
    /// The part's `id`.
    pub id: String,
    pub quote: String,
    pub speaker: Speaker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Speaker {
    User,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum CaptureExpect {
    Accepted,
    Idle,
    Work,
    /// The lease of the `result`'s piece stands for the binding's workspace, principal and host session.
    Taken,
    /// It does not: another binding's names, an earlier `taken`, a `lapse`, a restart of the store, or no piece named.
    Expired,
    /// The binding does not allow the `capture`, or the source that a part of its `offer` names, and the build defines it.
    Denied,
    Unavailable,
    Refused(#[serde(deserialize_with = "closed")] Refusal),
}

/// A Find on a gateway, with the handle of the gateway's binding, or one that names no binding.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindCall {
    pub gateway: String,
    pub query: String,
    pub sources: Vec<String>,
    pub limit: u32,
    pub deadline_ms: u32,
    /// Records the host owns. After the case's first accepted Bind, the Find is answered where its line is well
    /// formed and the build's capabilities list `candidates` for a source it asks and for each entry's source,
    /// and refused elsewhere. The flag is no capability a case needs: where the build takes none, a case that
    /// expects results fails. A candidate decodes as the contract crate's `Candidate`, so a case file whose
    /// candidate holds more fields than the contract's bound does not load.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidates: Option<Vec<Candidate>>,
    /// Another gateway whose binding's handle the call sends in place of its own gateway's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle_of: Option<String>,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub extra: Map<String, Value>,
    /// The call's name, by which a later Find compares its answer with this one's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub expect: FindExpect,
}

/// What a Find's answer holds. Results name memories, but for those under `references`; an order is expected only between
/// two memories.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindExpect {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "closed"
    )]
    pub refused: Option<Refusal>,
    /// How many results the answer holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// How many of the results a Read answers with a summary that opens with `User stated:`, for which the run reads each
    /// result. The results may then hold what a provider stored of a `result` that was `taken` in the memory of the binding,
    /// which no other expectation admits, under any key: the run ties none of them to the words that were quoted. The Find asks
    /// `memory` alone, on a binding of version 2 that allows Read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_stated: Option<usize>,
    /// Memories each found under its current key and revision among the results of the source by which the binding
    /// reaches its workspace, `memory` or an alias a `reach` mapped, where the request supplied no candidate of that
    /// pair. The members below that speak of the memory source mean that source too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub includes: Vec<String>,
    /// Memories none of whose stored keys is among the memory source's result keys, but those of candidates the
    /// request supplied.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub excludes: Vec<String>,
    /// Two or more memories, all found as `includes` asks or all absent as `excludes` asks. So that a provider finds
    /// all of them or none, whichever runs of the query it takes as terms, the Find states `complete` and `current` for
    /// each source it asks, carries no candidates and no name, joins no other Find and has a limit above the memories
    /// put, counted once for each source, under no scan bound below them; its query is one word or more in ASCII
    /// letters and spaces (U+0020) alone; and each memory can stand in `includes`, stands in no `excludes`, states no
    /// expiry and holds every run of the query, in any letter case, as a whole word of its summary or its rationale,
    /// between spaces or an end of the field. The loader holds `count` to the memories of the other members alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub all_or_none: Vec<String>,
    /// Memories each found as `includes` asks, with this label: the caution stated of it, or `inferred` or `none`
    /// for a memory with no stated caution, which of the two the provider's.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub labels: BTreeMap<String, LabelWord>,
    /// Pairs of memories among the memory source's results, the first ranked ahead of the second.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub before: Vec<(String, String)>,
    /// The pairs of the results of `host_references`, in any order and no other. Each is one that an earlier `refer` of the
    /// case handed in, and the Find has no name and joins no other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub references: Option<Vec<HostPair>>,
    /// One report for each requested source, in the request's order, in the contract's own form.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "closed"
    )]
    pub sources: Option<Vec<SourceReport>>,
    /// An earlier Find whose answer this one equals in every field but the request id. A Find of an alias that a `reach`
    /// mapped joins no other, here or by `prefix_of`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equal_to: Option<String>,
    /// An earlier Find with a larger limit, whose first `limit` results and whose reports this answer holds, but
    /// that this answer may report `complete` where the longer one reports `partial` with `scan_bound`, at one
    /// freshness: a scan stopped by its bound may vouch for a short cut and not for a longer one. Where a memory of the
    /// longer answer differs between the two ends and no order the longer Find states puts the prefix's limit of
    /// memories ahead of it, the link is refused as left open (`RANKED`), though the contract leaves that order to the
    /// provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix_of: Option<String>,
}

/// A Read on a gateway of the pair a key reference names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadCall {
    pub gateway: String,
    pub source: String,
    pub key: KeyRef,
    pub deadline_ms: u32,
    /// Another gateway whose binding's handle the call sends in place of its own gateway's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle_of: Option<String>,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub extra: Map<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub expect: ReadExpect,
}

/// The key and revision a Read or a `write` sends: a pair a provider stored for a memory, a key no provider wrote, or the
/// host's own pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyRef {
    /// The pair the memory's put returned, a statement's or a `write`'s.
    First(String),
    /// The pair its latest put or correction returned, a statement's or a `write`'s.
    Latest(String),
    /// The memory's key with a revision it never held: the first upward from its latest, or, where the latest
    /// and every revision above it up to `MAX_REVISION` are held, the first downward from `MAX_REVISION`.
    Ahead(String),
    Unwritten,
    /// The host's own pair, sent as the case writes it, whether or not a `refer` handed it in.
    Host(HostPair),
}

/// The host's own key and revision of a record of its own.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostPair {
    pub key: String,
    pub revision: u64,
}

/// What a Read's answer holds: a refusal, an outcome word, or the answer of an earlier Read.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadExpect {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "closed"
    )]
    pub refused: Option<Refusal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<ReadWord>,
    /// With `content`, the memory whose latest text and revision the answer holds; with `changed`, the memory
    /// whose latest key and revision it names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory: Option<String>,
    /// With `content`, the label of the memory's provenance, held as a Find's `labels` holds one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<LabelWord>,
    /// An earlier Read whose answer this one equals in every field but the request id. The Reads so joined meet
    /// their expectations together, and where they name a memory each ran when it had had as many corrections.
    /// Their keys may differ: a Read of the unwritten key can equal one of a retired memory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equal_to: Option<String>,
}

/// A Read's outcome word; `content` and `changed` alone name a memory
/// (`check_refuses_each_find_and_read_expectation_no_answer_can_meet`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadWord {
    Content,
    Changed,
    Missing,
    Denied,
    Unavailable,
}

/// A label a case expects; `none` is an answer with no label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabelWord {
    Inferred,
    Outdated,
    Disputed,
    /// An answer with no label, written `none`.
    #[serde(rename = "none")]
    Unlabelled,
}

impl LabelWord {
    /// The label an answer carries for this word.
    #[must_use]
    pub fn label(self) -> Option<Label> {
        match self {
            Self::Inferred => Some(Label::Inferred),
            Self::Outdated => Some(Label::Outdated),
            Self::Disputed => Some(Label::Disputed),
            Self::Unlabelled => None,
        }
    }
}

/// The end of a gateway that a call started and no close ended (`check_refuses_each_case_no_answer_can_meet`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseCall {
    pub gateway: String,
}

/// Decodes a value of the contract's open types only where it encodes back to the same JSON, so that an unknown
/// word, a missing word or an unknown field is refused rather than read as its fallback.
fn closed<'de, D: Deserializer<'de>, T: Serialize + DeserializeOwned>(
    deserializer: D,
) -> Result<T, D::Error> {
    let value = Value::deserialize(deserializer)?;
    let decoded: T = serde_json::from_value(value.clone()).map_err(D::Error::custom)?;
    match serde_json::to_value(&decoded) {
        Ok(encoded) if encoded == value => Ok(decoded),
        _ => Err(D::Error::custom(format!(
            "{value} is no value the contract defines"
        ))),
    }
}

/// A case file or a case directory the suite refuses, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseError {
    pub file: PathBuf,
    pub reason: String,
}

impl fmt::Display for CaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.file.display(), self.reason)
    }
}

impl std::error::Error for CaseError {}

/// The case files of a directory whose cases ran.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CaseSet {
    /// How many files there are.
    pub count: usize,
    /// One SHA-256 over them, in 64 lower-case hexadecimal digits: of one line for each file, in the order of the names'
    /// bytes, which holds the SHA-256 of the bytes that were loaded, two spaces, the name and a line feed. A line feed inside
    /// a name stands as a NUL byte there, which no name holds, so no two sets have the same lines. For ordinary names it is
    /// the first word that `(export LC_ALL=C; sha256sum *.json) | sha256sum` prints in the directory. For a file whose name
    /// begins with a dot or a hyphen or holds a backslash or a line feed, that line of shell prints another digest, and in
    /// some versions of `sha256sum` for one that holds a carriage return.
    pub digest: String,
}

/// Reads and checks every case file of `dir`, in the order of their names, and refuses the whole set at the
/// first file that fails or that holds a second case of one name. A directory that cannot be read, holds no case
/// file or more than 1,024 entries, or holds a symbolic link or anything else but a regular `.json` file of at most
/// 1,048,576 bytes is refused; a hard link is a regular file. Two texts at the contract's bound of 524,288 bytes do
/// not fit a file, so a case that holds them is built in memory and given to [`run`](crate::run). `CaseError.file`
/// names `dir` when listing fails, yields no entries or passes the bound, and names the entry otherwise. The bounds
/// hold what is read and not what a case costs to check, and `dir` itself is followed where it is a symbolic link. On
/// Unix alone, the loader checks behind the open that the opened file is the entry.
pub fn load_cases(dir: &Path) -> Result<Vec<Case>, CaseError> {
    load_set(dir).map(|(cases, _)| cases)
}

/// The cases that [`load_cases`] reads, and what the files were that held them.
pub(crate) fn load_set(dir: &Path) -> Result<(Vec<Case>, CaseSet), CaseError> {
    let refuse = |file: &Path, reason: String| CaseError {
        file: file.to_path_buf(),
        reason,
    };
    let listed: Result<Vec<DirEntry>, _> =
        std::fs::read_dir(dir).and_then(|entries| entries.take(MAX_ENTRIES + 1).collect());
    let mut entries = listed.map_err(|error| refuse(dir, error.to_string()))?;
    if entries.len() > MAX_ENTRIES {
        let reason = format!("the directory holds more than {MAX_ENTRIES} entries");
        return Err(refuse(dir, reason));
    }
    entries.sort_by_cached_key(DirEntry::path);
    if entries.is_empty() {
        return Err(refuse(dir, "the directory holds no case file".into()));
    }
    let mut names = HashSet::new();
    let mut cases = Vec::new();
    let mut sums = Sha256::new();
    for entry in entries {
        let file = entry.path();
        let text = read_case(&entry).map_err(|reason| refuse(&file, reason))?;
        // The file's line, as the page of `CaseSet::digest` has it.
        sums.update(format!("{:x}  ", Sha256::digest(&text)));
        let name = entry.file_name().into_encoded_bytes();
        let name: Vec<_> = name.split(|byte| *byte == b'\n').collect();
        sums.update([&name.join(&0)[..], b"\n"].concat());
        let case = load_case(text).map_err(|reason| refuse(&file, reason))?;
        if !names.insert(case.name.clone()) {
            let reason = format!("a second case is named {:?}", case.name);
            return Err(refuse(&file, reason));
        }
        cases.push(case);
    }
    let (count, digest) = (cases.len(), format!("{:x}", sums.finalize()));
    Ok((cases, CaseSet { count, digest }))
}

fn load_case(text: Vec<u8>) -> Result<Case, String> {
    let Unique(value) = serde_json::from_slice(&text).map_err(|error| error.to_string())?;
    let case: Case = serde_json::from_slice(&text).map_err(|error| error.to_string())?;
    if serde_json::to_value(&case).ok() != Some(value) {
        return Err("the file writes a value by position, as an explicit default or null, or a word as an object".into());
    }
    case.check()?;
    Ok(case)
}

/// On Unix, `read_case` reads the opened file only where its device and inode numbers are the entry's, as examined
/// ahead of the open and as it stands behind it, a regular file at both. On Linux with glibc, both metadata checks
/// resolve the entry in the directory that was listed, even if the directory's path has been rebound; where the
/// standard library resolves an entry by its path, they follow the path. If the path names a named pipe when
/// `File::open` runs, the open waits for a writer.
fn read_case(entry: &DirEntry) -> Result<Vec<u8>, String> {
    let failed = |error: std::io::Error| error.to_string();
    let file = entry.path();
    let examined = entry.metadata().map_err(failed)?;
    if !examined.is_file() || file.extension().is_none_or(|extension| extension != "json") {
        return Err("a case directory holds regular `.json` files alone, and no link".into());
    }
    let opened = std::fs::File::open(&file).map_err(failed)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        let held = opened.metadata().map_err(failed)?;
        // The open handle keeps its inode number from another file, so the entry's equal number behind the open is the
        // same file; the number taken ahead of the open may have passed to another since.
        let named = entry.metadata().map_err(failed)?;
        let same = |seen: &std::fs::Metadata| {
            seen.is_file() && (held.dev(), held.ino()) == (seen.dev(), seen.ino())
        };
        if !same(&examined) || !same(&named) {
            return Err("another file took the entry's place while it was read".into());
        }
    }
    let mut text = Vec::new();
    let mut bounded = opened.take(MAX_FILE_BYTES as u64 + 1);
    bounded.read_to_end(&mut text).map_err(failed)?;
    if text.len() > MAX_FILE_BYTES {
        return Err(format!("a case file holds at most {MAX_FILE_BYTES} bytes"));
    }
    Ok(text)
}

/// A JSON value in which every object names each member once, at every depth.
struct Unique(Value);

impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(UniqueVisitor).map(Unique)
    }
}

struct UniqueVisitor;

impl<'de> Visitor<'de> for UniqueVisitor {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_unit<E: serde::de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut values = Vec::new();
        while let Some(Unique(value)) = seq.next_element()? {
            values.push(value);
        }
        Ok(Value::Array(values))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut members = Map::new();
        while let Some(name) = map.next_key::<String>()? {
            let Unique(value) = map.next_value()?;
            if members.insert(name.clone(), value).is_some() {
                return Err(A::Error::custom(format!("an object names {name:?} twice")));
            }
        }
        Ok(Value::Object(members))
    }
}

/// What a case has declared up to a step.
#[derive(Clone, Default)]
struct Declared {
    workspaces: HashMap<String, WorkspaceStatement>,
    memories: HashSet<String>,
    /// The summary and the rationale each memory holds now.
    texts: HashMap<String, Rc<[String; 2]>>,
    /// How many corrections each corrected memory has had.
    corrected: HashMap<String, usize>,
    retired: HashSet<String>,
    hidden: HashSet<String>,
    /// The caution stated of each memory since its latest correction.
    cautions: HashMap<String, Caution>,
    oversized: HashSet<String>,
    unserved: HashSet<String>,
    /// The gateways that a call started and no close ended, each with whether its last call may have ended it: a Find or a
    /// Read to which the store was lost, or any call at an unavailable store but a `write` and a `capture` that expect
    /// another word than `unavailable`.
    gateways: HashMap<String, bool>,
    /// What the binding each gateway holds allows.
    bound: HashMap<String, Grant>,
    /// The class that the Binds of version 2 so far expect of a source, or that it names none.
    classes: HashMap<String, Option<Retention>>,
    /// By its name, whether each directory a workspace states is stated `unresolved`, and whether `without_repository`.
    directories: HashMap<String, (bool, bool)>,
    finds: HashMap<String, bool>,
    reads: HashMap<String, bool>,
    /// The calls whose answers equal one another, each class with its calls' expectations together and, for
    /// Finds, the least limit among them. A call that no other equals is a class of its own.
    equal_finds: Equal<Class<FindExpect, FindCall>>,
    equal_reads: Equal<Class<ReadExpect, ReadCall>>,
    /// Whether an earlier Bind is expected to be accepted, which classes the case as served or not.
    classed: bool,
    /// The version of that Bind, or version 2 where the case leaves open whether it is.
    first_version: Option<u32>,
    step: usize,
    /// The step of each correction, retirement, erase, delete, caution and hide, with each memory it takes and what it
    /// does to it.
    writes: Vec<(usize, String, Write)>,
    /// The case's scan bound, where it states one.
    scan_bound: Option<usize>,
    /// The steps that put a source behind, with the source, each taking a copy of the records as they stand.
    behind: Vec<(usize, String)>,
    /// What each memory is after each of its statements, in the case's order.
    history: HashMap<String, Vec<Mark>>,
    /// The workspace each memory was put in.
    homes: HashMap<String, String>,
    /// The one principal that finds and reads each memory that is a principal's own.
    readers: HashMap<String, String>,
    /// The memories of category `REJECTED_APPROACH`, and those of them whose summary has expired by the
    /// contract's rule at `LAPSED_BY_MS`.
    rejected: HashSet<String>,
    lapsed: HashSet<String>,
    /// The versions the case shows the build not to serve: those that Binds expected refused with
    /// `unsupported_version` offer, those above the version a Bind is expected bound at that it offers, and version 2
    /// where a well-formed `reach` or `end` that no binding allows is refused.
    unserved_versions: HashSet<u32>,
    /// Sets of versions of which the build serves at least one each: what a Bind offers that is bound or refused behind
    /// the choice of the version, or the one version it states, and version 2 where a `reach`, an `end`, a
    /// `write` or a `capture` is answered otherwise.
    needed_versions: Vec<Vec<u32>>,
    /// Whether the store is unavailable, from the store state that says so to a restart.
    unavailable: bool,
    /// Whether the store is paused, from the store state that says so to its release. A call that meets it ends no
    /// gateway.
    paused: bool,
    /// Each named `write` that met a paused store, until it is sent again: whether it took effect is open.
    held: HashMap<String, WriteCall>,
    /// What each `write` of `memory` that took effect sent, by its `write_id` with the workspace and the principal.
    spent: HashMap<WriteIdentity, SentWrite>,
    /// The memories that a `write` put or moved.
    written: HashSet<String>,
    named_writes: HashMap<String, NamedWrite>,
    /// The pairs that a `refer` of the case handed in, each with the names of its gateway's binding.
    referred: Vec<([String; 3], HostPair)>,
    /// The workspace, the principal and the host session to which each named piece is leased, `None` once its lease ended.
    pieces: HashMap<String, Option<[String; 3]>>,
    /// Whether a `work` that named no piece was answered one since the last restart: its lease may stand.
    leases_unnamed: bool,
    /// The capabilities the case needs, which serve it once a Bind classes the case: the one it names, then, in the
    /// order of its steps, those that a Bind expects under `unsupported`, Find on `CAUTIONED_SOURCE` for a caution or a
    /// hide unless `states_marks`, `write` on its source or `capture` on `memory` for one that its binding allows and Read on `memory` for
    /// `user_stated`, then those of its Finds and Reads.
    needed: Vec<Needed>,
    /// Whether the provider is said to state a caution and a hide itself, so that neither adds a need.
    states_marks: bool,
}

/// What a later `write` that names this one is held to.
#[derive(Clone)]
struct NamedWrite {
    expect: WriteExpect,
    /// The request with placeholders for its ids and its key, which tells the versions that define its form.
    request: WriteRequest,
    /// `None` where the binding does not allow it, or it is malformed, or a delete took its memory's workspace since.
    identity: Option<WriteIdentity>,
}

/// By which a provider tells a `write` sent again: the workspace identity, which is that of a project where the workspace
/// is mapped to one, the principal and the `write_id`.
#[derive(Clone, PartialEq, Eq, Hash)]
struct WriteIdentity {
    is_project: bool,
    /// The project's directory, or the workspace's own name.
    home: String,
    principal: String,
    write_id: String,
}
/// The memory and the count of its corrections that the sent pair names, and the content: with these the contract tells a
/// `write` sent again from another under its `write_id`.
type SentWrite = (Option<(String, usize)>, Option<MemoryContent>);

impl Declared {
    /// A memory that was put and neither retired nor hidden.
    fn live(&self, memory: &str) -> Result<(), String> {
        known(&self.memories, memory)?;
        if self.retired.contains(memory) {
            return Err(format!("{memory:?} is retired"));
        }
        if self.hidden.contains(memory) {
            return Err(format!("{memory:?} is hidden"));
        }
        Ok(())
    }

    /// Refuses a label no provider answers for the memory: another word than its stated caution, or a caution word
    /// where none is stated.
    fn labelled(&self, memory: &str, word: LabelWord) -> Result<(), String> {
        match self.cautions.get(memory) {
            Some(caution) if word.label() != Some(caution.label()) => Err(format!(
                "{memory:?} is served with its stated caution, so its label is that word"
            )),
            None if !matches!(word, LabelWord::Inferred | LabelWord::Unlabelled) => Err(format!(
                "{memory:?} is under no stated caution, so its label is inferred or none"
            )),
            _ => Ok(()),
        }
    }

    /// A caution or hide must follow the `Bind` that classes the case and target a live memory.
    fn mark(&mut self, memory: &str, write: Write) -> Result<(), String> {
        if !self.classed {
            return Err("a caution or a hide follows the Bind that classes the case".into());
        }
        self.seeded(memory)?;
        self.writes.push((self.step, memory.to_owned(), write));
        if self.states_marks {
            return Ok(());
        }
        let cautioned = Needed {
            source: CAUTIONED_SOURCE.into(),
            operation: Operation::Find,
        };
        union(&mut self.needed, &[cautioned]);
        Ok(())
    }

    /// Each write that follows the step, with its step, its memory and what it does. A caution is one only where the
    /// memory is served with another word now than at the step: an answer carries the word, however often a case
    /// states it.
    fn writes_after(&self, step: usize) -> impl Iterator<Item = &(usize, String, Write)> + Clone {
        let relabelled = move |memory: &String| {
            let then = self.state(memory, step).and_then(|mark| mark.caution);
            then != self.cautions.get(memory).copied()
        };
        (self.writes.iter()).filter(move |(at, memory, write)| {
            *at > step && (*write != Write::Caution || relabelled(memory))
        })
    }

    fn served(&self, memory: &str) -> Result<(), String> {
        self.live(memory)?;
        if self.unserved.contains(memory) {
            return Err(format!(
                "{memory:?} passes a bound of the contract, so no provider serves it"
            ));
        }
        Ok(())
    }

    /// A live memory that no `write` put or moved, which a setup statement can name.
    fn seeded(&self, memory: &str) -> Result<(), String> {
        self.live(memory)?;
        if self.written.contains(memory) {
            return Err(format!(
                "{memory:?} was put or moved by a `write`, so a provider's seeding holds no pair of it"
            ));
        }
        Ok(())
    }

    /// A new memory of the workspace, by a statement or by a `write`.
    fn put(
        &mut self,
        memory: &str,
        workspace: &str,
        category: &str,
        [summary, rationale]: [&str; 2],
    ) {
        (self.homes).insert(memory.to_owned(), workspace.to_owned());
        self.categorize(memory, category);
        self.text(memory, summary, rationale);
        self.record(memory);
    }

    fn categorize(&mut self, memory: &str, category: &str) {
        if category == REJECTED_APPROACH {
            self.rejected.insert(memory.to_owned());
        } else {
            self.rejected.remove(memory);
        }
    }

    fn correct(&mut self, memory: &str, summary: &str, rationale: &str) {
        (self.writes).push((self.step, memory.to_owned(), Write::Correct));
        *self.corrected.entry(memory.to_owned()).or_default() += 1;
        self.cautions.remove(memory);
        self.text(memory, summary, rationale);
        self.record(memory);
    }

    fn retire(&mut self, memory: &str) {
        (self.writes).push((self.step, memory.to_owned(), Write::Retire));
        self.retired.insert(memory.to_owned());
        self.record(memory);
    }

    fn text(&mut self, memory: &str, summary: &str, rationale: &str) {
        let texts = Rc::new([summary.to_owned(), rationale.to_owned()]);
        self.texts.insert(memory.to_owned(), texts);
        let within = !self.oversized.contains(memory)
            && summary.len() <= MAX_TEXT_FIELD_BYTES
            && rationale.len() <= MAX_TEXT_FIELD_BYTES;
        if within {
            self.unserved.remove(memory);
        } else {
            self.unserved.insert(memory.to_owned());
        }
        if self.rejected.contains(memory) && expired(REJECTED_APPROACH, summary, LAPSED_BY_MS) {
            self.lapsed.insert(memory.to_owned());
        } else {
            self.lapsed.remove(memory);
        }
    }

    /// The binding the call's handle names where it is its own gateway's.
    fn grant(&self, gateway: &String, handle_of: Option<&String>) -> Option<&Grant> {
        (self.bound.get(gateway)).filter(|_| handle_of.is_none_or(|other| other == gateway))
    }

    /// Whether the store is lost to a call on the gateway: unavailable or paused, or restarted under the gateway's binding.
    fn lost_to(&self, gateway: &String) -> bool {
        let gone = self.unavailable || self.paused;
        gone || self.bound.get(gateway).is_some_and(|grant| grant.lost)
    }

    /// The binding of the call's handle where it allows the operation on the source. Refuses a call whose answer turns on a
    /// version that the case leaves open.
    fn allowing(
        &self,
        gateway: &String,
        handle_of: Option<&String>,
        source: &str,
        operation: Operation,
    ) -> Result<Option<&Grant>, String> {
        let grant = self.grant(gateway, handle_of);
        let is_open = |grant: &Grant| {
            grant.may_be_version_2 && grant.admits_under_version_2(source, operation)
        };
        if grant.is_some_and(is_open) {
            let word = operation.word();
            return Err(format!(
                "the answer to this `{word}` turns on the version of its binding, so the Bind states it, or the case shows it"
            ));
        }
        Ok(grant.filter(|grant| grant.allows(source, operation)))
    }

    /// The identity of a `write` of the source that the binding allows, and the capability it needs; `None` for one that the
    /// binding does not allow.
    fn admitted(
        &self,
        gateway: &String,
        handle_of: Option<&String>,
        source: &str,
        write_id: &str,
    ) -> Result<Option<(WriteIdentity, Needed)>, String> {
        let grant = self.allowing(gateway, handle_of, source, Operation::Write)?;
        Ok(grant.map(|grant| {
            let (is_project, home) = self.workspaces[&grant.workspace].memory();
            let identity = WriteIdentity {
                is_project,
                home: home.to_owned(),
                principal: grant.principal.clone(),
                write_id: write_id.to_owned(),
            };
            (identity, grant.needs(source, Operation::Write))
        }))
    }

    /// Whether a `refer` of the binding's workspace identity and principal handed the pair in, retired since or not.
    fn handed_in(&self, grant: Option<&Grant>, pair: &HostPair) -> bool {
        let home = |workspace: &str| self.workspaces[workspace].memory();
        let mut handed = self.referred.iter();
        grant.is_some_and(|grant| {
            handed.any(|([workspace, principal, _], it)| {
                (it, principal) == (pair, &grant.principal)
                    && home(workspace) == home(&grant.workspace)
            })
        })
    }

    fn known_bound(&self, gateway: Option<&String>) -> Result<(), String> {
        match gateway {
            Some(gateway) if !self.bound.contains_key(gateway) => Err(undeclared(gateway)),
            _ => Ok(()),
        }
    }

    /// The source under which the binding reaches the memory; refuses a memory it reaches under none.
    fn source<'a>(&'a self, grant: Option<&'a Grant>, memory: &str) -> Result<&'a str, String> {
        let (Some(grant), Some(home)) = (grant, self.homes.get(memory)) else {
            return Ok(MEMORY_SOURCE);
        };
        if !grant.reads(self.readers.get(memory)) {
            return Err(format!(
                "{memory:?} is one principal's own, and the binding is of another or not stated to be of version 2"
            ));
        }
        (grant.source(home, |name| &self.workspaces[name])).ok_or_else(|| {
            format!(
                "{memory:?} lies in another workspace than the binding's, and no alias reaches it"
            )
        })
    }

    /// Whether the binding reaches the memory through the records that the source answers from.
    fn reaches(&self, grant: Option<&Grant>, source: &str, memory: &str) -> bool {
        let records = grant.map_or(MEMORY_SOURCE, |grant| grant.records_source(source));
        self.source(grant, memory) == Ok(records)
    }

    /// The memory whose key the Read sends on the source by which the binding reaches it.
    fn keyed<'a>(&self, grant: Option<&Grant>, read: &'a ReadCall) -> Option<&'a String> {
        (read.key.memory()).filter(|memory| self.source(grant, memory) == Ok(&read.source))
    }

    /// Whether a capability the case needs, once a Bind has classed the case, is this one.
    fn serves(&self, needed: &Needed) -> bool {
        self.classed && self.needed.contains(needed)
    }

    /// Refuses a call that a gateway which has ended answers with no word: an `end`, a `write`, a `capture`, and
    /// a Bind where the last listed `end` or was bound ahead of a restart.
    fn stands(&self, gateway: &str) -> Result<(), String> {
        match self.gateways.get(gateway) {
            Some(true) => Err(format!(
                "{gateway:?} may have ended at a call to which the store was lost, so it gives this call no answer"
            )),
            _ => Ok(()),
        }
    }

    /// Refuses versions that no one build serves.
    fn one_build(&self) -> Result<(), String> {
        let served = |version: &u32| !self.unserved_versions.contains(version);
        let one = (self.needed_versions.iter()).all(|among| among.iter().any(served));
        one.then_some(()).ok_or_else(|| {
            "a build serves one set of versions, and the case shows a version it needs unserved"
                .into()
        })
    }

    /// Keeps that the build serves no version with the rules of version 2, as a well-formed `reach` or `end` shows that it
    /// refuses.
    fn shows_no_rules_of_2(&mut self) -> Result<(), String> {
        self.unserved_versions.extend(versions_with_rules_of_2());
        self.one_build()
    }

    /// Whether each build that passes the case serves a version with the rules of version 2.
    fn shows_rules_of_2(&self) -> bool {
        let served = |version: &&u32| !self.unserved_versions.contains(version);
        (self.needed_versions.iter())
            .any(|among| (among.iter().filter(served)).all(|version| has_rules_of_2(*version)))
    }

    /// Holds what joined calls answer together, and adds to what the case needs what `Case::capability` names: the
    /// operation of each call on each source its own binding allows and no joined call forces `denied`, where the
    /// calls are not refused. A call ahead of the loss of the store is read as answered within its deadline.
    fn gather(&mut self) -> Result<(), String> {
        let (mut needed, finds) = (Vec::new(), &self.equal_finds);
        for component in finds.components() {
            let classes = || component.iter().map(|&class| &finds.held[class]);
            let members = || classes().flat_map(|class| class.calls.iter().map(|member| &**member));
            // The rules of joined Finds below know one source of records, `memory`.
            if members().count() > 1
                && members().any(|m| m.call.sources.iter().any(|source| m.mapped(source)))
            {
                return Err("a Find of an alias that a `reach` mapped joins no other Find".into());
            }
            let stated: Vec<_> = classes().flat_map(|class| &class.expect.sources).collect();
            // Any two Finds of the component report alike up to a vouched cut, siblings and Finds whose link states no
            // report among them; along each chain of prefixes a prefix vouches wherever a Find it is a prefix of does.
            if stated
                .windows(2)
                .any(|pair| !one_report(pair[0], pair[1], true))
            {
                return Err(CLASH.into());
            }
            let reports = |class: usize| finds.held[class].expect.sources.as_deref();
            for &class in &component {
                let longer = finds.longer(class).into_iter();
                if longer
                    .filter_map(|of| reports(class).zip(reports(of)))
                    .any(|(short, long)| !one_report(short, long, false))
                {
                    return Err(CLASH.into());
                }
            }
            // The first stated report speaks for the component where it reads a source shut or a freshness: joined
            // classes state the same `denied`, `unavailable` and freshness, and differ at most by a vouched cut.
            let reports = stated.first().map_or(&[][..], |reports| reports);
            let refused = members().any(|member| member.call.reply() == Some(true))
                || classes().any(|class| class.expect.refused.is_some());
            let answered = classes().any(|class| class.expect.expects_results())
                || members()
                    .any(|m| m.call.reply() == Some(false) || m.call.expect.prefix_of.is_some());
            if !refused && answered {
                self.bounds(&component, reports)?;
            }
            let operation = Operation::Find;
            for member in members() {
                let sources = member.call.sources.iter();
                for source in sources.filter(|source| member.allows(source, operation)) {
                    let report = reports.iter().find(|report| report.source == *source);
                    let denied = report.map(|report| report.coverage == Coverage::Denied);
                    let shut = |m: &Member<FindCall>| {
                        m.call.sources.contains(source) && !m.allows(source, operation)
                    };
                    if denied == Some(true) || members().any(shut) {
                        if denied == Some(false) {
                            return Err("a source the binding does not allow answers denied".into());
                        } else if !refused
                            && answered
                            && self.serves(&member.needs(source, operation))
                        {
                            return Err("a capability the case needs serves this source, so its report is not denied".into());
                        }
                    } else if !refused {
                        needed.push(member.needs(source, operation));
                    }
                }
            }
        }
        let operation = Operation::Read;
        // One provider has one bound on the corrections it follows: the most corrections of a memory that a call needs
        // followed, a Find that states it or a Read that expects its content or its change.
        let at = |memory: &str, step| self.state(memory, step).map_or(0, |mark| mark.corrections);
        let finds = self.equal_finds.held.iter().flat_map(|class| &class.calls);
        let stated = finds.flat_map(|m| m.call.expect.found().into_iter().map(|of| at(of, m.step)));
        let reads = self.equal_reads.held.iter().filter_map(|class| {
            let word = class.expect.outcome;
            let of = class.expect.memory.as_ref()?;
            matches!(word, Some(ReadWord::Content | ReadWord::Changed)).then_some((class, of))
        });
        let read = reads.flat_map(|(class, of)| class.calls.iter().map(|m| at(of, m.step)));
        let followed = stated.chain(read).max().unwrap_or(0);
        for class in &self.equal_reads.held {
            let members = || class.calls.iter().map(|member| &**member);
            let allowed = |m: &Member<ReadCall>| m.allows(&m.call.source, operation);
            let served = |m: &Member<ReadCall>| {
                allowed(m) && self.serves(&m.needs(&m.call.source, operation))
            };
            // Ahead of the loss a Read of `memory` answers `unavailable` past the bound on corrections alone: for the
            // key of a memory its binding reaches that had more corrections when the Read ran than any call of the case
            // needs followed.
            let past = |m: &Member<ReadCall>| {
                let moved = |then: &Declared| {
                    let of = then.keyed(m.grant.as_ref(), &m.call);
                    of.is_some_and(|of| then.corrections(of) > followed)
                };
                m.then.as_ref().is_some_and(moved)
            };
            let memory = |lost: bool| {
                let held = |m: &Member<ReadCall>| m.lost == lost && m.of_records(&m.call.source);
                members().any(|m| held(m) && (lost || !past(m)))
            };
            if !members().all(|member| member.call.reply() == Some(false)) {
                continue;
            } else if class.expect.outcome == Some(ReadWord::Denied) || !members().all(allowed) {
                if members().any(served) {
                    return Err(
                        "a capability the case needs serves this Read, so it is not denied".into(),
                    );
                }
            } else if memory(false) && memory(true) {
                return Err("a Read of memory to which the store is lost answers unavailable, and one to which it stands does not".into());
            } else {
                needed.extend(members().map(|m| m.needs(&m.call.source, operation)));
            }
        }
        union(&mut self.needed, &needed);
        Ok(())
    }

    /// Judges one component of Finds joined by `equal_to` and `prefix_of` behind the walk: it carries each class's
    /// count, memories, exclusions and order along every link, then holds each call to its own reach and sources, to
    /// its pool (rules 1 and 2 of the loader's rule of which records a Find reads), the reports to their freshness
    /// (rule 3), the memories joined answers hold to one entry and the prefix's cut (rule 4), and the writes between
    /// joined calls to what their answers name (rule 5, left open).
    fn bounds(&self, component: &[usize], reports: &[SourceReport]) -> Result<(), String> {
        let finds = &self.equal_finds;
        let members = || {
            let calls = |&class: &usize| finds.held[class].calls.iter().map(move |m| (class, &**m));
            component.iter().flat_map(calls)
        };
        let steps: Vec<_> = members().map(|(_, m)| m.step.to_string()).collect();
        // A Find that joins no other is held to the sources of the memories it names by `FindExpect::check`, and joined
        // Finds ask no alias, so their memories are those of `memory`.
        let joined = steps.len() > 1;
        let refuse =
            |reason: &str| Err(format!("{reason}: the Finds at steps {}", steps.join(", ")));
        let shut =
            |r: &SourceReport| matches!(r.coverage, Coverage::Denied | Coverage::Unavailable);
        let mut closed: BTreeSet<&str> = (reports.iter().filter(|r| shut(r)))
            .map(|report| report.source.as_str())
            .collect();
        for (_, m) in members() {
            let asked = &m.call.sources;
            for source in asked.iter().filter(|s| !m.allows(s, Operation::Find)) {
                closed.insert(source);
            }
        }
        // The sources a Find searches where each answers from the records, a copy of them or the Find's candidates of
        // `host_records`, and the Find carries no others; none for one that searches no source, whose own rules judge it.
        let searched = |member: &Member<FindCall>| {
            let open = |source: &String| {
                let allowed =
                    member.allows(source, Operation::Find) && !closed.contains(source.as_str());
                member.call.sources.contains(source) && allowed
            };
            let counts = |source: &&String| {
                **source == HOST_RECORDS_SOURCE
                    || member.of_records(source)
                    || self.view(member, source) < member.step
            };
            let sources: Vec<&String> = member.call.sources.iter().filter(|s| open(s)).collect();
            let entries = (member.call.candidates.iter().flatten())
                .any(|e| e.source != HOST_RECORDS_SOURCE && open(&e.source));
            // How many statements a provider stored of a `result` is its own choice.
            let captured = member.call.expect.user_stated.is_some();
            let unlimited = entries || captured;
            let counted = !unlimited && !sources.is_empty() && sources.iter().all(counts);
            counted.then(|| sources.into_iter().cloned().collect::<Vec<String>>())
        };
        // A Find's count is at most its pool, where each source it searches answers from the records or a copy of
        // them: the memories of each such pool, up to the scan bound, but those its class excludes from `memory`. To
        // these come its candidates of `host_records`, which no scan reads and no loss of the store takes.
        let capacity = |member: &Member<FindCall>, out: &BTreeSet<&String>| {
            let room = |source: &String| {
                if source == HOST_RECORDS_SOURCE {
                    return member.call.hosted();
                }
                let pool = self.pool(member, source).into_iter();
                let pool = pool
                    .filter(|memory| !member.of_records(source) || !out.contains(memory))
                    .count();
                self.scan_bound.map_or(pool, |bound| pool.min(bound))
            };
            searched(member).map(|sources| sources.iter().map(room).sum::<usize>())
        };
        let mut facts: HashMap<usize, Facts> = HashMap::new();
        for &class in component {
            let (limit, expect) = (finds.held[class].limit as usize, &finds.held[class].expect);
            let out: BTreeSet<&String> = expect.excludes.iter().collect();
            let most = finds.held[class]
                .calls
                .iter()
                .filter(|m| !m.lost)
                .filter_map(|m| capacity(m, &out))
                .min();
            let held = facts.entry(class).or_default();
            held.must = expect.found().into_iter().collect();
            held.lo = expect.count.unwrap_or(0).max(held.must.len());
            held.hi = expect
                .count
                .unwrap_or(limit)
                .min(limit)
                .min(most.unwrap_or(limit));
            held.out = out;
            held.labels = expect
                .labels
                .iter()
                .map(|(memory, word)| (memory, *word))
                .collect();
            held.before = expect.before.iter().collect();
        }
        let edges: Vec<_> = members()
            .filter_map(|(class, m)| {
                let longer = finds.class[m.call.expect.prefix_of.as_ref()?];
                Some((class, longer, m.call.limit as usize))
            })
            .collect();
        // For prefixes A and B of the same answer, A is a prefix of B when A's limit is at most B's.
        let next =
            |pair: &[(usize, usize, usize)]| pair[0].1 == pair[1].1 && pair[0].0 != pair[1].0;
        // Sibling links, found until no pair of prefixes of one answer adds another.
        let mut siblings: Vec<(usize, usize, usize)> = Vec::new();
        loop {
            let known: Vec<_> = edges.iter().chain(&siblings).copied().collect();
            let mut sorted = known.clone();
            sorted.sort_by_key(|&(_, of, limit)| (of, limit));
            let found = sorted.windows(2).filter(|pair| next(pair));
            let found = found.map(|pair| (pair[0].0, pair[1].0, pair[0].2));
            let fresh: Vec<_> = found.filter(|edge| !known.contains(edge)).collect();
            if fresh.is_empty() {
                break;
            }
            siblings.extend(fresh);
        }
        let mut moved = true;
        while std::mem::take(&mut moved) {
            for &(prefix, of, limit) in edges.iter().chain(&siblings) {
                let (mut short, mut long) = (facts[&prefix].clone(), facts[&of].clone());
                short.lo = short.lo.max(long.lo.min(limit));
                short.hi = short.hi.min(long.hi).min(limit);
                long.lo = long.lo.max(short.lo);
                if short.hi < limit {
                    long.hi = long.hi.min(short.hi);
                }
                long.must.extend(&short.must);
                long.before.extend(&short.before);
                // A prefix that holds a memory holds each memory its longer answer ranks ahead of it.
                for &pair in &long.before {
                    if short.must.contains(&pair.1) {
                        short.must.insert(&pair.0);
                        short.before.insert(pair);
                    }
                }
                short.out.extend(&long.out);
                short.only = among(&short.only, &long.only);
                if long.hi <= limit {
                    short.must.extend(&long.must);
                    long.out.extend(&short.out);
                    long.only = among(&long.only, &short.only);
                }
                for held in [&mut short, &mut long] {
                    held.lo = held.lo.max(held.must.len());
                    if held.hi <= held.must.len() && held.only.is_none() {
                        held.only = Some(held.must.clone());
                    }
                    if let Some(only) = &held.only {
                        let left: BTreeSet<_> = only.difference(&held.out).copied().collect();
                        if left.len() <= held.lo {
                            held.must.extend(left);
                        }
                    }
                }
                // A memory both ends hold is one entry of both answers, so it carries one label.
                for &memory in &short.must {
                    let words = (short.labels.get(memory), long.labels.get(memory));
                    match words {
                        (Some(one), Some(other)) if one != other => return refuse(CLASH),
                        (Some(&word), _) | (_, Some(&word)) => {
                            short.labels.insert(memory, word);
                            long.labels.insert(memory, word);
                        }
                        (None, None) => {}
                    }
                }
                moved |= short != facts[&prefix] || long != facts[&of];
                facts.insert(prefix, short);
                facts.insert(of, long);
            }
        }
        for (class, member) in members() {
            let held = &facts[&class];
            let only = |only: &BTreeSet<_>| {
                held.lo > only.difference(&held.out).count() || !held.must.is_subset(only)
            };
            let crossed = held.only.as_ref().is_some_and(only);
            let ranks: Vec<_> = held.before.iter().map(|&pair| pair.clone()).collect();
            if held.must.iter().any(|m| held.out.contains(m)) || crossed || cyclic(&ranks) {
                return refuse(CLASH);
            }
            for memory in &held.must {
                let put = self.history.get(*memory).and_then(|marks| marks.first());
                if put.is_some_and(|put| put.step > member.step) {
                    return refuse(&format!("{memory:?} is put after a Find that holds it"));
                }
                if let Err(reason) = self.source(member.grant.as_ref(), memory) {
                    return refuse(&reason);
                }
            }
            if held.lo == 0 {
                continue;
            } else if member.call.wordless() {
                return refuse("a Find of the empty query reads no record, so it finds nothing");
            }
            let open = |source: &str| {
                let asked = member.call.sources.iter().any(|s| s == source);
                asked && member.allows(source, Operation::Find) && !closed.contains(source)
            };
            // The sources of records, `host_references` and those whose view predates `member.step` depend on the store for Find
            // results.
            let store = |source: &str| {
                let reads_store =
                    member.of_store(source) || self.view(member, source) < member.step;
                !(member.lost && reads_store) && open(source)
            };
            let mut entries = member.call.candidates.iter().flatten();
            let mut own = (member.call.sources.iter()).filter(|it| *it != HOST_RECORDS_SOURCE);
            let gives = own.any(|s| store(s)) || entries.any(|e| open(&e.source));
            let memory = joined && (held.only.is_some() || !held.must.is_empty());
            if !(if memory { store(MEMORY_SOURCE) } else { gives }) {
                return refuse(match member.lost {
                    true => "a Find of an unavailable store finds no memory",
                    false => "a Find whose answer holds a result asks no source that can give one",
                });
            }
        }
        for (class, member) in members() {
            let held = &facts[&class];
            let read_from = |source: &String| {
                let reached = |of: &&&String| self.reaches(member.grant.as_ref(), source, of);
                held.must.iter().filter(reached).count()
            };
            let most = member.call.sources.iter().map(read_from).max();
            if self.scan_bound.is_some_and(|bound| most > Some(bound)) {
                return refuse("a Find holds more memories than its scan bound reads");
            }
            if capacity(member, &held.out).is_some_and(|most| held.lo > most) {
                return refuse(POOLED);
            }
            if held.lo > held.hi {
                return refuse(CLASH);
            }
            // A memory a Find states is in its pool, at the revision it holds at the Find's step.
            let expect = &member.call.expect;
            for memory in expect.memories().chain(&expect.all_or_none) {
                let latest = self.state(memory, member.step).map(|mark| mark.corrections);
                let source = self.source(member.grant.as_ref(), memory)?;
                match self.entry(member, source, memory) {
                    Some((corrections, _)) if Some(corrections) == latest => {}
                    _ => return refuse(&format!("{memory:?} {POOL}")),
                }
            }
        }
        // A report on `memory`, or on a source the case puts behind, says `stale` exactly where the copy it answers
        // from differs from the binding's visible records in a key or a revision, and joined Finds report one word.
        let asked: BTreeSet<&String> = members().flat_map(|(_, m)| &m.call.sources).collect();
        // The classes each class of the component is a prefix of, walked once and only for a class whose stated report
        // a vouched cut may meet.
        let longer: HashMap<usize, std::cell::OnceCell<BTreeSet<usize>>> = (component.iter())
            .map(|&class| (class, std::cell::OnceCell::new()))
            .collect();
        let current = Coverage::Complete {
            freshness: Freshness::Current,
        };
        for source in asked {
            // A Find that reads no record reports `complete` and `current` on the source, and so does each prefix of
            // it; a longer Find of the component, or a sibling, may report the scan bound beside it (a vouched cut).
            let reads_none = |class: usize| {
                (component.iter()).all(|&other| {
                    let stated = finds.held[other].expect.sources.iter().flatten();
                    let beside = || {
                        let above = longer[&other].get_or_init(|| finds.longer(other));
                        other != class && !above.contains(&class)
                    };
                    stated.filter(|r| r.source == *source).all(|r| {
                        r.coverage == current
                            || vouched_cut(&current, &r.coverage) && beside()
                            || !matches!(
                                r.coverage,
                                Coverage::Complete { .. } | Coverage::Partial { .. }
                            )
                    })
                })
            };
            let searching = || {
                members().filter(|(_, m)| {
                    m.call.sources.contains(source) && m.allows(source, Operation::Find)
                })
            };
            let worded: Vec<(usize, Word)> = searching()
                .filter_map(|(class, m)| Some((class, self.word(m, source)?)))
                .collect();
            let words: Vec<Word> = worded.iter().map(|&(_, word)| word).collect();
            let held = match reports
                .iter()
                .find(|r| r.source == *source)
                .map(|r| &r.coverage)
            {
                Some(Coverage::Complete { freshness } | Coverage::Partial { freshness, .. }) => {
                    let unread =
                        |&(class, word): &(usize, Word)| word == Word::Unread && !reads_none(class);
                    if words.contains(&Word::Lost) || worded.iter().any(unread) {
                        return refuse(LOSS);
                    }
                    let blank = |(class, m): (usize, &Member<FindCall>)| {
                        m.call.wordless() && !reads_none(class)
                    };
                    if searching().any(blank) {
                        return refuse(EMPTY);
                    }
                    let read = words.iter().filter(|word| **word != Word::Unread);
                    read.clone().all(|word| *word == Word::Fresh(*freshness))
                }
                Some(_) => true,
                // Ahead of the loss a source may also answer `unavailable`, so a lost store's Find joins any word.
                None => {
                    let fresh =
                        (words.iter()).filter(|word| !matches!(word, Word::Lost | Word::Unread));
                    fresh
                        .clone()
                        .zip(fresh.skip(1))
                        .all(|(one, other)| one == other)
                }
            };
            if !held {
                return refuse(STALE);
            }
        }
        // A memory joined answers both hold has one entry in every pool of their Finds: one revision in each view and
        // one label.
        let one = |classes: &[usize], source: &str, memory: &String| {
            let calls = classes
                .iter()
                .flat_map(|&class| finds.held[class].calls.iter());
            let mut entries = calls.map(|m| self.entry(m, source, memory));
            let first = entries.next().flatten();
            first.is_some() && entries.all(|entry| entry == first)
        };
        for &class in component.iter().filter(|_| joined) {
            if facts[&class]
                .must
                .iter()
                .any(|memory| !one(&[class], MEMORY_SOURCE, memory))
            {
                return refuse(ACROSS);
            }
        }
        // Joined answers hold, on each source all their Finds search, only memories with one entry in all their pools
        // there, but those they exclude from `memory`.
        let drawn = |classes: &[usize], out: &BTreeSet<&String>| {
            let calls = classes
                .iter()
                .flat_map(|&class| finds.held[class].calls.iter());
            let hosted = calls.clone().map(|m| m.call.hosted()).min();
            let mut lists = calls.map(|m| searched(m).filter(|_| !m.lost));
            let first = lists.next().flatten()?;
            if !lists.all(|list| list.as_ref() == Some(&first)) {
                return None;
            }
            let held = |source: &String, memory: &&String| {
                (*source != MEMORY_SOURCE || !out.contains(memory)) && one(classes, source, memory)
            };
            let count = |source: &String| {
                if source == HOST_RECORDS_SOURCE {
                    return hosted.unwrap_or(0);
                }
                let common = self.memories.iter().filter(|m| held(source, m)).count();
                self.scan_bound.map_or(common, |bound| common.min(bound))
            };
            Some(first.iter().map(count).sum::<usize>())
        };
        for &class in component {
            let held = &facts[&class];
            if drawn(&[class], &held.out).is_some_and(|most| held.lo > most) {
                return refuse(POOLED);
            }
        }
        for &(prefix, of, limit) in edges.iter().chain(&siblings) {
            let (short, long) = (&facts[&prefix], &facts[&of]);
            if short
                .must
                .iter()
                .any(|memory| !one(&[prefix, of], MEMORY_SOURCE, memory))
            {
                return refuse(ACROSS);
            }
            let out = &short.out | &long.out;
            if drawn(&[prefix, of], &out).is_some_and(|most| short.lo > most) {
                return refuse(CLASH);
            }
            // A memory of the longer answer that the prefix's pool lacks, holds otherwise or excludes ranks past the
            // prefix's cut, with each memory the longer answer ranks behind it.
            let barred = |memory: &&&String| {
                short.out.contains(*memory) || !one(&[prefix, of], MEMORY_SOURCE, memory)
            };
            let mut past: BTreeSet<&String> = long.must.iter().filter(barred).copied().collect();
            loop {
                let behind = (long.before.iter()).filter(|(first, _)| past.contains(first));
                let behind: Vec<&String> = behind.map(|(_, second)| second).collect();
                if behind.iter().all(|memory| past.contains(memory)) {
                    break;
                }
                past.extend(behind);
            }
            if past.len() > long.hi.saturating_sub(limit) {
                return refuse(CLASH);
            }
            // Where a memory ranks past the cut, the longer answer holds more results than the prefix's limit, and the
            // prefix holds that many, each of the memories joined answers may both hold and none that ranks past.
            let window = |most: usize| most < limit;
            let unplaced = &out | &past;
            if !past.is_empty() && drawn(&[prefix, of], &unplaced).is_some_and(window) {
                return refuse(CLASH);
            }
            // Left open: a memory whose entry differs between the ends ranks past the cut only where the longer answer's
            // order puts at least the prefix's limit of memories ahead of it; the contract leaves other order to the
            // provider.
            let placed = |memory: &String| {
                let (mut ahead, mut open) = (BTreeSet::new(), vec![memory]);
                while let Some(at) = open.pop() {
                    let firsts = (long.before.iter()).filter(|(_, second)| second == at);
                    open.extend(
                        firsts
                            .map(|(first, _)| first)
                            .filter(|first| ahead.insert(*first)),
                    );
                }
                ahead.len() >= limit
            };
            let differs = |memory: &&&String| {
                let held = short
                    .only
                    .as_ref()
                    .is_none_or(|only| only.contains(*memory));
                held && !one(&[prefix, of], MEMORY_SOURCE, memory)
            };
            // The rules of the loss judge a link one of whose Finds stands behind it.
            let calls = || {
                [prefix, of]
                    .into_iter()
                    .flat_map(|c| finds.held[c].calls.iter())
            };
            if !calls().any(|m| m.lost)
                && long
                    .must
                    .iter()
                    .filter(differs)
                    .any(|memory| !placed(memory))
            {
                return refuse(RANKED);
            }
        }
        // Left open: a write between two joined Finds that read a row, of a memory a joined binding reaches, may change
        // an entry of an answer that does not name every memory it finds: one the shorter end does not name, but one it
        // excludes across a caution, and, where a sibling or a longer answer leaves it only some memories, one of
        // those. Under a scan bound a hide, a retirement or a correction can also change which rows the scan reaches.
        let full = |facts: &Facts| facts.hi <= facts.must.len();
        if self.writes.is_empty() {
            return Ok(());
        }
        let mut links: Vec<(usize, usize)> = Vec::new();
        for link in edges.iter().map(|&(prefix, of, _)| (prefix, of)) {
            if !links.contains(&link) {
                links.push(link);
            }
        }
        let equal = component.iter().flat_map(|&class| {
            let calls = &finds.held[class].calls;
            (calls.iter().enumerate()).flat_map(move |(at, one)| {
                calls[at + 1..]
                    .iter()
                    .map(move |other| (one, other, class, class))
            })
        });
        let linked = links.iter().flat_map(|&(prefix, of)| {
            (finds.held[prefix].calls.iter()).flat_map(move |one| {
                finds.held[of]
                    .calls
                    .iter()
                    .map(move |other| (one, other, prefix, of))
            })
        });
        let reads = |member: &Member<FindCall>| {
            let open = |source: &String| {
                member.allows(source, Operation::Find) && !closed.contains(source.as_str())
            };
            !member.call.wordless()
                && (member.call.sources.iter().any(open) || member.call.candidates.is_some())
        };
        let pairs = equal
            .chain(linked)
            .filter(|(one, other, ..)| reads(one) || reads(other));
        for (one, other, short, long) in pairs {
            let (short, named) = (&facts[&short], &facts[&long].must);
            let open = |memory: &String, write: &Write| {
                let left = short
                    .only
                    .as_ref()
                    .is_none_or(|only| only.contains(&memory));
                let unnamed = !short.must.contains(memory) && !named.contains(memory);
                // A caution moves no memory into or out of an answer; another write may move one out of the window
                // that held it, or a correction up into it.
                let excluded = *write == Write::Caution && short.out.contains(memory);
                !full(short) && unnamed && !excluded && left
            };
            let (from, to) = (one.step.min(other.step), one.step.max(other.step));
            let reached = |memory: &String| {
                [one, other]
                    .iter()
                    .any(|m| reads(m) && self.reaches(m.grant.as_ref(), MEMORY_SOURCE, memory))
            };
            let between = (self.writes.iter())
                .filter(|(at, memory, _)| (from..to).contains(at) && reached(memory));
            for (_, memory, write) in between {
                if open(memory, write) {
                    return refuse(UNNAMED);
                }
                if self.scan_bound.is_some() && *write != Write::Caution {
                    return refuse(BOUNDED);
                }
            }
        }
        Ok(())
    }
}

/// What a binding allows, as the loader reads it from the case, and the suite and the real-build provider from the answers
/// of the run.
#[derive(Clone)]
pub(crate) struct Grant {
    pub(crate) workspace: String,
    pub(crate) principal: String,
    host_session: String,
    sources: Vec<String>,
    operations: Vec<String>,
    /// The binding's version; `None` where the loader cannot tell it, since the Bind offers several and states none.
    pub(crate) version: Option<u32>,
    /// Whether `version` is `None` and version 2 is among the versions left.
    may_be_version_2: bool,
    /// The workspace each alias reaches that no `end` named, by its name in the case or by the id a request held: `None` until a `reach` maps the binding.
    aliases: Option<BTreeMap<String, String>>,
    /// Whether the store has restarted behind the Bind, which leaves the binding lost until its gateway's close.
    pub(crate) lost: bool,
}

impl Grant {
    pub(crate) fn new(bind: &BindCall, version: Option<u32>) -> Self {
        Self {
            workspace: bind.workspace.clone(),
            principal: bind.principal.clone(),
            host_session: bind.host_session.clone(),
            sources: bind.sources.clone(),
            operations: bind.operations.clone(),
            version,
            may_be_version_2: false,
            lost: false,
            aliases: None,
        }
    }

    /// What the binding of the version allows that answered the request.
    pub(crate) fn of(bind: &BindRequest, version: u32) -> Self {
        Self {
            workspace: bind.workspace.clone(),
            principal: bind.principal.clone(),
            host_session: bind.host_session.clone(),
            sources: bind.sources.clone(),
            operations: bind.operations.clone(),
            version: Some(version),
            may_be_version_2: false,
            lost: false,
            aliases: None,
        }
    }

    /// The workspace, the principal and the host session, to which parts and a lease belong.
    pub(crate) fn names(&self) -> [String; 3] {
        [&self.workspace, &self.principal, &self.host_session].map(String::clone)
    }

    pub(crate) fn set_aliases(&mut self, entries: &[ReachEntry]) {
        let entries = entries.iter().cloned();
        self.aliases = Some(entries.map(|e| (e.source, e.workspace)).collect());
    }

    /// Whether a `reach` of the binding mapped the alias and no `end` named it.
    pub(crate) fn maps(&self, source: &str) -> bool {
        (self.aliases.as_ref()).is_some_and(|aliases| aliases.contains_key(source))
    }

    /// Whether the binding is of version 2 and allows a `reach` of these entries.
    pub(crate) fn takes(&self, entries: &[ReachEntry]) -> bool {
        self.takes_word(REACH_WORD)
            && self.aliases.is_none()
            && (entries.iter()).all(|entry| {
                self.sources.contains(&entry.source) && !self.names_source(&entry.source)
            })
    }

    /// Whether the binding allows an `end`.
    pub(crate) fn takes_end(&self) -> bool {
        self.takes_word(END_WORD)
    }

    /// Whether the binding is of version 2 and its Bind's `operations` list the word.
    fn takes_word(&self, word: &str) -> bool {
        self.has_rules_of_2() && self.lists(word)
    }

    fn lists(&self, word: &str) -> bool {
        self.operations.iter().any(|listed| listed == word)
    }

    /// Whether the binding is of version 2 or 3.
    pub(crate) fn has_rules_of_2(&self) -> bool {
        self.version.is_some_and(has_rules_of_2)
    }

    /// Whether `unfit`, that of a `write` or a `capture`, tells what the binding's version does not define, so that the
    /// request is refused as malformed. Behind an `end` of the binding its handle names none, and so no version.
    pub(crate) fn is_unfit(&self, unfit: impl Fn(u32) -> Option<Fault>) -> bool {
        !self.is_over() && (self.version).is_some_and(|version| unfit(version).is_some())
    }

    /// Whether the version of the binding names the source.
    fn names_source(&self, source: &str) -> bool {
        named_by(self.version.unwrap_or(CONTRACT_VERSION), source)
    }

    /// Whether an `end` has ended the binding: a Bind lists one operation at least.
    fn is_over(&self) -> bool {
        self.operations.is_empty()
    }

    /// Behind an `end` of the source it is as one that Bind did not list, and behind one of the binding nothing is allowed.
    pub(crate) fn end(&mut self, source: Option<&String>) {
        let Some(source) = source else {
            self.sources.clear();
            self.operations.clear();
            self.aliases = None;
            return;
        };
        self.sources.retain(|listed| listed != source);
        if let Some(aliases) = &mut self.aliases {
            aliases.remove(source);
        }
    }

    /// Whether the binding allows the operation on the source. Under version 2 every source that the contract does not name is
    /// an alias, which a `reach` has to map first. A `write` and a `capture` are allowed under version 2
    /// alone: a `write` of `memory` or of `host_references`, and a `capture` of `memory`. No Read of `host_records` is
    /// allowed, and none of `host_references` where the version names it, which version 3 alone does.
    pub(crate) fn allows(&self, source: &str, operation: Operation) -> bool {
        if matches!(operation, Operation::Write | Operation::Capture) {
            return self.has_rules_of_2() && self.admits_under_version_2(source, operation);
        }
        let of_references = source == HOST_REFERENCES_SOURCE;
        if source == HOST_RECORDS_SOURCE && operation == Operation::Read
            || of_references && self.names_source(source) && operation == Operation::Read
            || of_references && !self.has_rules_of_2()
        {
            return false;
        }
        self.operations.iter().any(|word| word == operation.word())
            && self.sources.iter().any(|allowed| allowed == source)
            && (!self.has_rules_of_2() || self.names_source(source) || self.of_records(source))
    }

    /// Whether the binding's `operations` and `sources` admit a `write` or a `capture` of the source under version 2. A
    /// `capture` that the binding lacks for want of inference is not admitted.
    fn admits_under_version_2(&self, source: &str, operation: Operation) -> bool {
        let of_references = (source, operation) == (HOST_REFERENCES_SOURCE, Operation::Write)
            && self.names_source(source);
        (source == MEMORY_SOURCE || of_references)
            && self.lists(operation.word())
            && self.sources.iter().any(|listed| listed == source)
            && !lacks_inference(&self.operations, operation)
    }

    /// What a `capture` of the form that the binding allows is answered for the sources that the parts of an `offer` name,
    /// ahead of any of them being taken in: `None` where nothing keeps the `offer` out. A part names an alias, a source that
    /// this crate does not know or one that Bind did not list, or else `host_records` or `host_references`, whose classes
    /// are not `durable`, or a part of `assistant` names none on a binding of version 3 that a `reach` has mapped, also
    /// behind an `end` of its aliases.
    pub(crate) fn unkept(&self, form: &CaptureCallForm) -> Option<CaptureExpect> {
        let mut named = form.named_sources();
        let is_denied = |source: &str| {
            !self.names_source(source) || !self.sources.iter().any(|listed| listed == source)
        };
        if named.clone().any(is_denied) {
            return Some(CaptureExpect::Denied);
        }
        let asks_source = self.aliases.is_some()
            && (self.version).is_some_and(|it| Addition::PartSource.is_in(it));
        let is_refused = named.any(|source| source != MEMORY_SOURCE)
            || asks_source && form.leaves_a_source_out();
        is_refused.then_some(CaptureExpect::Refused(Refusal::UnsupportedUse))
    }

    /// Whether the source answers from the records of a workspace: `memory`, or an alias that a `reach` mapped.
    pub(crate) fn of_records(&self, source: &str) -> bool {
        source == MEMORY_SOURCE || self.maps(source)
    }

    /// The source of the records that the source answers from: itself, or `memory` for one that a build derives.
    pub(crate) fn records_source<'a>(&self, source: &'a str) -> &'a str {
        if self.of_records(source) {
            source
        } else {
            MEMORY_SOURCE
        }
    }

    /// The capability that serves the operation on the source.
    pub(crate) fn needs(&self, source: &str, operation: Operation) -> Needed {
        let alias = self.maps(source);
        Needed {
            source: if alias { MEMORY_SOURCE } else { source }.to_owned(),
            operation,
        }
    }

    /// Whether the binding finds and reads a memory that is `reader`'s own, or with none one that every principal of its
    /// workspace reads.
    pub(crate) fn reads(&self, reader: Option<&String>) -> bool {
        reader.is_none_or(|reader| self.has_rules_of_2() && *reader == self.principal)
    }

    /// The source under which the binding reaches the memory of the workspace `home`: `memory` for Bind's own
    /// workspace, or an alias for the one it maps. `stated` gives each workspace's statement by its name.
    pub(crate) fn source<'a>(
        &'a self,
        home: &str,
        stated: impl Fn(&str) -> &'a WorkspaceStatement,
    ) -> Option<&'a str> {
        let aliases = self.aliases.iter().flatten();
        let aliases = aliases.map(|(alias, of)| (alias.as_str(), of));
        (std::iter::once((MEMORY_SOURCE, &self.workspace)).chain(aliases))
            .find(|(_, workspace)| stated(workspace).memory() == stated(home).memory())
            .map(|(source, _)| source)
    }
}

impl WorkspaceStatement {
    /// Which memory the workspace names: its own, or that of the existing project it is stated to be.
    fn memory(&self) -> (bool, &str) {
        let project = self.directory.as_deref().filter(|_| self.existing_project);
        (project.is_some(), project.unwrap_or(&self.name))
    }
}

impl Case {
    /// Refuses a case whose names, statements or expectations no provider's answers can meet.
    pub fn check(&self) -> Result<(), String> {
        self.needs().map(drop)
    }

    /// Checks the case and returns every capability it needs, the one it names first.
    pub(crate) fn needs(&self) -> Result<Vec<Needed>, String> {
        self.walk(false).map(|declared| declared.needed)
    }

    /// Checks the case and returns sets of versions of the contract, of each of which the build serves one at least. No set
    /// is empty.
    pub(crate) fn needed_versions(&self) -> Result<Vec<Vec<u32>>, String> {
        self.walk(false).map(|declared| declared.needed_versions)
    }

    /// Checks the case as [`Case::needs`] does and returns what [`run_with_marks`](crate::run_with_marks) asks.
    pub(crate) fn needs_without_marks(&self) -> Result<Vec<Needed>, String> {
        self.check()?;
        self.walk(true).map(|declared| declared.needed)
    }

    fn walk(&self, states_marks: bool) -> Result<Declared, String> {
        if self.name.is_empty() {
            return Err("the case has no name".into());
        }
        if self.scan_bound == Some(0) {
            return Err("a scan bound of 0 reads no row".into());
        }
        if serde_json::to_value(self).is_err() {
            return Err("the case expects a word that the contract never sends".into());
        }
        if let Some(needed) = &self.capability
            && !source_name(&needed.source)
        {
            return Err(format!("{:?} is no source name", needed.source));
        }
        let mut declared = Declared {
            states_marks,
            needed: self.capability.iter().cloned().collect(),
            scan_bound: self.scan_bound.map(|bound| bound as usize),
            ..Declared::default()
        };
        // What the expectations show of the build's versions holds for each step, whatever step shows it.
        let mut offered: HashMap<&String, &Vec<u32>> = HashMap::new();
        for step in &self.steps {
            let malformed = Refusal::MalformedRequest;
            // The gateway of a request of version 2 that the build decodes, and whether its binding allows the request.
            let decoded = match step {
                Step::Reach(reach) => (reach.expect != ReachExpect::Refused(malformed))
                    .then_some((&reach.gateway, reach.expect != ReachExpect::Denied)),
                Step::End(end) => (end.expect != EndExpect::Refused(malformed))
                    .then_some((&end.gateway, end.expect != EndExpect::Denied)),
                Step::Write(WriteStep::Call(write)) => (write.expect
                    != WriteExpect::Refused(malformed))
                .then_some((&write.gateway, write.expect != WriteExpect::Denied)),
                Step::Capture(capture) => (capture.expect != CaptureExpect::Refused(malformed))
                    .then_some((&capture.gateway, capture.expect != CaptureExpect::Denied)),
                // The `write` it names was `written`, or the case is refused, and shows the version already.
                Step::Write(WriteStep::Again(_)) => None,
                Step::Bind(bind) => {
                    bind.shows(&mut declared);
                    if matches!(bind.expect, BindExpect::Bound { .. }) {
                        offered.insert(&bind.gateway, &bind.versions);
                    }
                    None
                }
                _ => None,
            };
            let Some((gateway, is_allowed)) = decoded else {
                continue;
            };
            // A version of the binding itself where it allows the request, else any that has the rules.
            let own = offered.get(gateway).filter(|_| is_allowed);
            let is_own = |version: &u32| own.is_none_or(|own| own.contains(version));
            let among: Vec<u32> = versions_with_rules_of_2().filter(is_own).collect();
            if !among.is_empty() && !declared.needed_versions.contains(&among) {
                declared.needed_versions.push(among);
            }
        }
        declared.one_build()?;
        for (index, step) in self.steps.iter().enumerate() {
            declared.step = index;
            self.check_step(step, &mut declared)
                .map_err(|reason| format!("step {index}: {reason}"))?;
        }
        if self.capability.is_some() && !declared.classed {
            return Err("the case names a capability and expects no Bind to be accepted".into());
        }
        if declared.paused || !declared.held.is_empty() {
            return Err("the case ends at a paused store, or leaves open whether a `write` that met one took effect".into());
        }
        let call = |step: &Step| {
            matches!(
                step,
                Step::Bind(_)
                    | Step::Reach(_)
                    | Step::End(_)
                    | Step::Write(_)
                    | Step::Capture(_)
                    | Step::Find(_)
                    | Step::Read(_)
            )
        };
        if !self.steps.iter().any(call) {
            return Err("the case makes no call".into());
        }
        let unchecked = self.steps.iter().find_map(|step| match step {
            Step::Find(FindCall {
                name: Some(name), ..
            }) if !declared.finds[name] => Some(name),
            Step::Read(ReadCall {
                name: Some(name), ..
            }) if !declared.reads[name] => Some(name),
            _ => None,
        });
        if let Some(name) = unchecked {
            return Err(format!(
                "{name:?} expects nothing of its answer, and no later call compares with it"
            ));
        }
        // The first gather finds the needs; the second holds each source forced `denied` against them all.
        declared.gather()?;
        declared.gather()?;
        let mut needed = declared.needed.iter();
        if (declared.first_version).is_some_and(|first| !named_by(first, HOST_REFERENCES_SOURCE))
            && needed.any(|needed| needed.source == HOST_REFERENCES_SOURCE)
        {
            return Err("the case needs `host_references`, which version 3 alone lists, and its first accepted Bind is of another version".into());
        }
        // Version 2 lists the contract's own names alone, so its Bind would leave the case unserved, whatever a later Bind lists.
        if let Some(first) = declared
            .first_version
            .filter(|first| has_rules_of_2(*first))
            && !declared.unserved_versions.contains(&first)
            && let Some(other) = (declared.needed.iter()).find(|n| !named_by(first, &n.source))
        {
            return Err(format!(
                "the case needs {:?} of a build, and its first accepted Bind may be of version {first}, which lists the sources that the contract names alone",
                other.source
            ));
        }
        Ok(declared)
    }

    fn check_step(&self, step: &Step, declared: &mut Declared) -> Result<(), String> {
        let write = matches!(
            step,
            Step::Put(_)
                | Step::Correct(_)
                | Step::Retire(_)
                | Step::Erase(_)
                | Step::Delete(_)
                | Step::Caution(_)
                | Step::Hide(_)
        );
        if write && declared.unavailable {
            return Err(
                "no put, correction, retirement, erase, delete, caution or hide follows the loss of the store"
                    .into(),
            );
        }
        // A paused store is sent what ends at a deadline of its own and reads the store, on a gateway whose binding stands.
        let bound = |gateway: &String| declared.bound.get(gateway).is_some_and(|it| !it.lost);
        let meets = match step {
            Step::Store(StoreState::Resumed) => true,
            Step::Find(find) => {
                let of_records = !find.sources.iter().any(|it| it == HOST_RECORDS_SOURCE);
                bound(&find.gateway) && of_records && find.candidates.is_none() && !find.wordless()
            }
            Step::Read(read) => bound(&read.gateway),
            Step::Write(WriteStep::Call(write)) => {
                // One alone: a second would be judged by the first's outcome, which is open until its resend.
                let named = write.source == MEMORY_SOURCE && write.name.is_some();
                let open = write.expect == WriteExpect::Unavailable && declared.held.is_empty();
                bound(&write.gateway) && named && open
            }
            _ => false,
        };
        if declared.paused && !meets {
            return Err("a paused store is sent a Find with a term of sources of records, a Read and one named `write` of `memory` that expects `unavailable`, each on a gateway whose binding stands, and is then resumed".into());
        }
        let settles = matches!(step, Step::Write(WriteStep::Again(again)) if declared.held.contains_key(&again.again));
        if !declared.paused && !settles && !declared.held.is_empty() {
            return Err("behind the release a `write` that met the pause is sent again ahead of every other step, which settles whether it took effect".into());
        }
        match step {
            Step::Workspace(statement) => {
                if !(1..=MAX_WORKSPACE_NAME_BYTES).contains(&statement.name.len()) {
                    return Err("a workspace name holds 1 to 200 bytes".into());
                }
                let workspaces = &mut declared.workspaces;
                if workspaces
                    .insert(statement.name.clone(), statement.clone())
                    .is_some()
                {
                    return Err(format!("{:?} is declared twice", statement.name));
                }
                match statement.directory.as_deref() {
                    None if statement.existing_project || statement.unresolved => {
                        return Err(
                            "an existing project or an unresolved one needs a directory".into()
                        );
                    }
                    None if statement.without_repository => {
                        return Err("a workspace without a repository needs a directory".into());
                    }
                    Some(_) if statement.unresolved && statement.without_repository => {
                        return Err(
                            "an unresolved directory is absent, so nothing is said of its repository entry"
                                .into(),
                        );
                    }
                    Some("" | "." | "..") => return Err("a directory is a name".into()),
                    Some(".git") => {
                        return Err(
                            "a directory named .git is the repository entry of the case's root"
                                .into(),
                        );
                    }
                    Some(directory) if directory.len() > MAX_DIRECTORY_NAME_BYTES => {
                        return Err("a directory name holds at most 255 bytes".into());
                    }
                    Some(directory) if directory.contains(['/', '\0']) => {
                        return Err(format!("{directory:?} is not one path component"));
                    }
                    _ => {}
                }
                if let Some(directory) = &statement.directory {
                    let stated = (statement.unresolved, statement.without_repository);
                    let first = declared.directories.entry(directory.clone());
                    let (unresolved, without_repository) = *first.or_insert(stated);
                    if unresolved != statement.unresolved {
                        return Err(format!("{directory:?} both resolves and does not"));
                    }
                    if without_repository != statement.without_repository {
                        return Err(format!(
                            "{directory:?} both holds a repository entry and does not"
                        ));
                    }
                }
            }
            Step::Put(put) => {
                if !declared.workspaces.contains_key(&put.workspace) {
                    return Err(undeclared(&put.workspace));
                }
                new_name(&mut declared.memories, &put.memory)?;
                let (fewest, most) = NAME_BYTES;
                match &put.author {
                    Some(author) if !(fewest..=most).contains(&author.len()) => {
                        return Err(format!("an author holds {fewest} to {most} bytes"));
                    }
                    Some(author) if author.contains('\0') => {
                        return Err("an author holds a NUL, which no route names".into());
                    }
                    Some(author) if put.own => {
                        (declared.readers).insert(put.memory.clone(), author.clone());
                    }
                    None if put.own => {
                        return Err(OWN_WITHOUT_AUTHOR.into());
                    }
                    _ => {}
                }
                if put.category.len() > MAX_TEXT_FIELD_BYTES
                    || put.writer.len() > MAX_SOURCE_KIND_BYTES
                    || put.lineage.len() > MAX_LINEAGE_BYTES
                {
                    declared.oversized.insert(put.memory.clone());
                }
                let text = [put.summary.as_str(), &put.rationale];
                declared.put(&put.memory, &put.workspace, &put.category, text);
            }
            Step::Correct(correct) => {
                declared.seeded(&correct.memory)?;
                declared.correct(&correct.memory, &correct.summary, &correct.rationale);
            }
            Step::Retire(retire) => {
                declared.seeded(&retire.memory)?;
                declared.retire(&retire.memory);
            }
            Step::Erase(erase) => {
                declared.seeded(&erase.memory)?;
                if declared.readers.contains_key(&erase.memory) {
                    return Err(format!("{:?}: {ERASES_NO_OWN}", erase.memory));
                }
                argued(&declared.homes[&erase.memory])?;
                declared.retire(&erase.memory);
            }
            Step::Delete(delete) => {
                let stated = (declared.workspaces.get(&delete.workspace))
                    .ok_or_else(|| undeclared(&delete.workspace))?;
                if stated.existing_project {
                    return Err(format!("{:?}: {DELETES_NO_PROJECT}", delete.workspace));
                }
                argued(&delete.workspace)?;
                let mut taken: Vec<String> = (declared.homes.iter())
                    .filter(|(memory, home)| {
                        **home == delete.workspace && declared.live(memory).is_ok()
                    })
                    .map(|(memory, _)| memory.clone())
                    .collect();
                // In the order of their names, since the first write that a check of joined Finds refuses gives its words.
                taken.sort_unstable();
                for memory in &taken {
                    declared.retire(memory);
                }
                for named in declared.named_writes.values_mut() {
                    if let WriteExpect::Written { memory } = &named.expect
                        && declared.homes[memory] == delete.workspace
                    {
                        named.identity = None;
                    }
                }
            }
            Step::Caution(caution) => {
                declared.mark(&caution.memory, Write::Caution)?;
                (declared.cautions).insert(caution.memory.clone(), caution.caution);
                declared.record(&caution.memory);
            }
            Step::Hide(hide) => {
                declared.mark(&hide.memory, Write::Hide)?;
                declared.hidden.insert(hide.memory.clone());
                declared.record(&hide.memory);
            }
            Step::Store(StoreState::Unavailable) => declared.unavailable = true,
            Step::Store(StoreState::Paused | StoreState::Resumed) => {
                let pauses = *step == Step::Store(StoreState::Paused);
                if pauses == declared.paused || declared.unavailable {
                    return Err("a store that answers is paused, and a paused one resumed".into());
                }
                let leased =
                    declared.leases_unnamed || declared.pieces.values().any(Option::is_some);
                if pauses && leased {
                    return Err("a lease's time runs on at a paused store, so a case settles each piece ahead of a pause".into());
                }
                declared.paused = pauses;
            }
            Step::Store(StoreState::Restarted) => {
                declared.unavailable = false;
                (declared.bound.values_mut()).for_each(|grant| grant.lost = true);
                declared.pieces.values_mut().for_each(|of| *of = None);
                declared.leases_unnamed = false;
            }
            Step::Lapse(LapseStatement { piece }) => {
                if declared.unavailable {
                    return Err("no `lapse` follows the loss of the store".into());
                }
                if !declared.bound.is_empty() {
                    return Err(
                        "a `lapse` may restart the store, so a case closes each bound gateway ahead of it"
                            .into(),
                    );
                }
                let standing = declared.pieces.iter().filter(|(_, of)| of.is_some());
                if declared.leases_unnamed || !standing.map(|(name, _)| name).eq([piece]) {
                    return Err(format!(
                        "a `lapse` names the one piece of the case whose lease stands, and {piece:?} is not it"
                    ));
                }
                declared.pieces.insert(piece.clone(), None);
            }
            Step::Store(StoreState::Behind { source }) => {
                declared.behind.push((declared.step, source.clone()));
                let needed = Needed {
                    source: source.clone(),
                    operation: Operation::Find,
                };
                if self.capability.as_ref() != Some(&needed) || !declared.classed {
                    return Err(format!(
                        "a store behind on {source:?} needs the case to name Find on it and to follow \
                         the Bind that classes the case"
                    ));
                }
            }
            // The checks of these calls judge by `declared.unavailable`, which a restart clears for an old gateway too.
            Step::Reach(ReachCall { gateway, .. })
            | Step::End(EndCall { gateway, .. })
            | Step::Write(
                WriteStep::Call(WriteCall { gateway, .. })
                | WriteStep::Again(AgainCall { gateway, .. }),
            )
            | Step::Capture(CaptureCall { gateway, .. })
                if declared.bound.get(gateway).is_some_and(|grant| grant.lost) =>
            {
                return Err(format!(
                    "{gateway:?} was bound ahead of a restart, so a case sends it no `reach`, `end`, `write` or `capture`"
                ));
            }
            Step::Bind(bind) => bind.check(declared)?,
            Step::Reach(reach) => reach.check(declared)?,
            Step::End(end) => end.check(declared)?,
            Step::Write(WriteStep::Call(write)) => write.check(declared)?,
            Step::Write(WriteStep::Again(again)) => again.check(declared)?,
            Step::Capture(capture) => capture.check(declared)?,
            Step::Close(close) => {
                if declared.gateways.remove(&close.gateway).is_none() {
                    return Err(format!(
                        "{:?} is no gateway that a call started and no close ended",
                        close.gateway
                    ));
                }
                declared.bound.remove(&close.gateway);
            }
            Step::Find(find) => {
                extra_ok(&find.extra, &FIND_FIELDS)?;
                find.expect.check(find, find.limit, declared)?;
                let equal_to = find.expect.equal_to.as_ref();
                let class = match equal_to {
                    Some(earlier) => {
                        let class = declared.equal_finds.held(earlier)?;
                        let expect = find.expect.joined(&class.expect)?;
                        let limit = find.limit.min(class.limit);
                        Class {
                            expect,
                            limit,
                            ..class.clone()
                        }
                    }
                    None => Class {
                        expect: find.expect.clone(),
                        limit: find.limit,
                        ..Class::default()
                    },
                };
                let held = &class.expect;
                let reply = find.reply();
                // Where the class needs a found answer, every call of it is answered, to one list of sources.
                let needs_found = held.expects_results()
                    || (class.calls.iter()).any(|member| member.call.expect.prefix_of.is_some());
                for member in &class.calls {
                    let (call, then) = (&member.call, member.then());
                    let found_both =
                        !matches!((call.reply(), reply), (Some(true), _) | (_, Some(true)));
                    let forced = call.reply() == Some(false) || reply == Some(false);
                    let one_list = (found_both && forced) || needs_found;
                    if clash(&call.reply(), &reply)
                        || (one_list && call.sources != find.sources)
                        || (needs_found && (!found_both || held.refused.is_some()))
                    {
                        return Err(
                            "a Find equals an answer its request's form or sources rule out".into(),
                        );
                    }
                    held.as_of(then)
                        .check(call, class.limit, then)
                        .map_err(earlier)?;
                }
                if equal_to.is_some() {
                    held.check(find, class.limit, declared)?;
                }
                compared(&mut declared.finds, equal_to)?;
                if let Some(longer) = &find.expect.prefix_of {
                    declared.equal_finds.held(longer)?;
                    compared(&mut declared.finds, Some(longer))?;
                }
                let empty = find.expect == FindExpect::default();
                named(&mut declared.finds, find.name.as_ref(), empty)?;
                let keep = find.name.is_some() || equal_to.is_some();
                let grant = declared
                    .grant(&find.gateway, find.handle_of.as_ref())
                    .cloned();
                let lost = declared.lost_to(&find.gateway);
                let class = class.with(declared.member(find, grant, lost, keep));
                (declared.equal_finds).record(find.name.as_ref(), equal_to, class);
                // This call may have joined the class of a prefix or of the Find it names, so each is checked again.
                let finds = &declared.equal_finds;
                for (index, class) in finds.held.iter().enumerate() {
                    for member in &class.calls {
                        if let Some(longer) = &member.call.expect.prefix_of {
                            finds.prefix(index, member, longer)?;
                        }
                    }
                }
                (declared.gateways).insert(find.gateway.clone(), lost && !declared.paused);
                if find.expect.user_stated.is_some() {
                    let (source, operation) = (MEMORY_SOURCE.into(), Operation::Read);
                    union(&mut declared.needed, &[Needed { source, operation }]);
                }
            }
            Step::Read(read) => {
                extra_ok(&read.extra, &READ_FIELDS)?;
                read.expect.check(read, declared)?;
                let equal_to = read.expect.equal_to.as_ref();
                let class = match equal_to {
                    Some(earlier) => {
                        let class = declared.equal_reads.held(earlier)?;
                        let expect = read.expect.joined(&class.expect)?;
                        Class {
                            expect,
                            ..class.clone()
                        }
                    }
                    None => Class {
                        expect: read.expect.clone(),
                        ..Class::default()
                    },
                };
                let corrections =
                    |at: &Declared| Some(at.corrections(class.expect.memory.as_ref()?));
                let content = class.expect.outcome == Some(ReadWord::Content);
                let marked = |step| {
                    (declared.writes_after(step)).any(|(_, memory, write)| {
                        write.marks() && class.expect.memory.as_ref() == Some(memory)
                    })
                };
                // A write of the memory a Read's key names, which the binding reaches, changes its answer, but not one
                // that the Reads up to here state as `unavailable`: a provider past its bound on corrections gives it
                // whatever the memory's state. A caution changes only an answer of content, at the latest pair. Behind
                // the loss the Read answers `unavailable`, and the rule of the loss judges the class.
                let grant = declared.grant(&read.gateway, read.handle_of.as_ref());
                let allowed = grant
                    .is_some_and(|grant| grant.allows(&read.source, Operation::Read))
                    && !declared.lost_to(&read.gateway);
                let keyed = declared.keyed(grant, read).filter(|_| allowed);
                let labelled = match &read.key {
                    KeyRef::First(memory) => declared.corrections(memory) == 0,
                    key => matches!(key, KeyRef::Latest(_)),
                };
                let moved = |step| {
                    (declared.writes_after(step)).any(|(_, memory, write)| {
                        keyed == Some(memory) && (*write != Write::Caution || labelled)
                    })
                };
                for member in &class.calls {
                    let (call, then) = (&member.call, member.then());
                    if clash(&call.reply(), &read.reply()) {
                        return Err("a Read equals an answer its request's form rules out".into());
                    }
                    if corrections(then) != corrections(declared) {
                        return Err(
                            "a Read equals an answer of its memory at another revision".into()
                        );
                    }
                    if content && marked(member.step) {
                        return Err(
                            "a Read equals content of its memory read before a caution or hide of it".into(),
                        );
                    }
                    class.expect.check(call, then).map_err(earlier)?;
                }
                if equal_to.is_some() {
                    class.expect.check(read, declared)?;
                }
                let reading = read.reply() == Some(false)
                    && class.expect.refused.is_none()
                    && class.expect.outcome != Some(ReadWord::Denied)
                    && class.expect.outcome != Some(ReadWord::Unavailable)
                    && (class.calls.iter()).all(|m| m.allows(&m.call.source, Operation::Read));
                let seen = |then: &Declared, grant: Option<&Grant>, read: &ReadCall| {
                    (then.keyed(grant, read)).is_some_and(|memory| then.served(memory).is_ok())
                };
                let across = |member: &&Rc<Member<ReadCall>>| {
                    keyed.is_some_and(|memory| {
                        let earlier = seen(member.then(), member.grant.as_ref(), &member.call);
                        reading
                            && member.of_records(&member.call.source)
                            && member.call.key.memory() == Some(memory)
                            && moved(member.step)
                            && (earlier || seen(declared, grant, read))
                    })
                };
                if class.calls.iter().any(|member| across(&member)) {
                    return Err(LATER.into());
                }
                compared(&mut declared.reads, equal_to)?;
                let empty = read.expect == ReadExpect::default();
                named(&mut declared.reads, read.name.as_ref(), empty)?;
                let keep = read.name.is_some() || equal_to.is_some();
                let grant = declared
                    .grant(&read.gateway, read.handle_of.as_ref())
                    .cloned();
                let lost = declared.lost_to(&read.gateway);
                let class = class.with(declared.member(read, grant, lost, keep));
                (declared.equal_reads).record(read.name.as_ref(), equal_to, class);
                (declared.gateways).insert(read.gateway.clone(), lost && !declared.paused);
            }
        }
        Ok(())
    }
}

impl FindCall {
    /// How many candidates of `host_records` the Find carries. Each is one result at most, and the source gives no other.
    fn hosted(&self) -> usize {
        let entries = self.candidates.iter().flatten();
        entries
            .filter(|entry| entry.source == HOST_RECORDS_SOURCE)
            .count()
    }

    /// Whether the query is empty or spaces (U+0020) alone, in which no provider finds a term: the empty query of the
    /// loader's rules and reasons. Of another query with no letter, which marks are terms is the provider's.
    fn wordless(&self) -> bool {
        self.query.bytes().all(|byte| byte == b' ')
    }

    /// The call's request line with placeholder ids.
    fn placeholder(&self) -> Vec<u8> {
        let request = FindRequest {
            request_id: format!("{REQUEST_IDS}1"),
            handle: "h".into(),
            query: self.query.clone(),
            sources: self.sources.clone(),
            limit: self.limit,
            deadline_ms: self.deadline_ms,
            candidates: self.candidates.clone(),
        };
        let extra = self.extra.clone();
        Sent { request, extra }.line()
    }

    /// Whether the call's form forces a refusal (`true`) or an answer (`false`); a well-formed Find with candidates
    /// may meet either.
    fn reply(&self) -> Option<bool> {
        match decode_request(&self.placeholder()) {
            Err(_) => Some(true),
            Ok(_) if self.candidates.is_some() => None,
            Ok(_) => Some(false),
        }
    }
}

impl ReadCall {
    /// The call's request line with placeholder ids.
    fn placeholder(&self) -> Vec<u8> {
        let (key, revision) = self.key.placeholder();
        let request = ReadRequest {
            request_id: format!("{REQUEST_IDS}1"),
            handle: "h".into(),
            source: self.source.clone(),
            key,
            revision,
            deadline_ms: self.deadline_ms,
        };
        let extra = self.extra.clone();
        Sent { request, extra }.line()
    }

    /// Whether the call's form forces a refusal (`true`) or an answer (`false`).
    fn reply(&self) -> Option<bool> {
        Some(decode_request(&self.placeholder()).is_err())
    }
}

impl BindCall {
    fn check(&self, declared: &mut Declared) -> Result<(), String> {
        let workspace = (declared.workspaces.get(&self.workspace))
            .ok_or_else(|| undeclared(&self.workspace))?;
        let mapped = workspace.existing_project;
        let unresolved = mapped && workspace.unresolved;
        extra_ok(&self.extra, &BIND_FIELDS)?;
        // The workspace id the suite sends, and its directory (a root of at most 3,840 bytes and a name of at most
        // 255) with the statement, are always in range, so the placeholder leaves the directory out.
        let request = BindRequest {
            request_id: format!("{REQUEST_IDS}1"),
            versions: self.versions.clone(),
            workspace: format!("case-0-{}", self.workspace),
            principal: self.principal.clone(),
            host_session: self.host_session.clone(),
            sources: self.sources.clone(),
            operations: self.operations.clone(),
            directory: None,
            existing_project: false,
        };
        let line = Sent {
            request,
            extra: self.extra.clone(),
        }
        .line();
        let malformed = BindExpect::Refused(Refusal::MalformedRequest);
        if decode_request(&line).is_ok() == (self.expect == malformed) {
            return Err(
                "a Bind expects malformed_request exactly when its request is malformed".into(),
            );
        }
        let holds = declared.bound.contains_key(&self.gateway);
        let gateway = &self.gateway;
        let ends = |grant: &Grant| grant.is_over() || grant.takes_end() || grant.lost;
        if declared.bound.get(gateway).is_some_and(ends) {
            declared.stands(gateway)?;
        }
        match &self.expect {
            _ if self.expect == malformed => {}
            BindExpect::Refused(Refusal::AlreadyBound) if !holds => {
                return Err(format!(
                    "{gateway:?} holds no binding, so no Bind on it is refused with already_bound"
                ));
            }
            BindExpect::Refused(Refusal::AlreadyBound) => {}
            _ if holds => {
                return Err(format!(
                    "{gateway:?} holds a binding already, so a Bind on it is refused with already_bound"
                ));
            }
            BindExpect::Bound { .. } if unresolved => {
                return Err(
                    "a mapped workspace whose directory does not resolve is never bound".into(),
                );
            }
            BindExpect::Refused(Refusal::DaemonUnreachable | Refusal::DaemonBusy) if unresolved => {
                return Err(
                    "directory_unresolved comes before daemon_unreachable and daemon_busy".into(),
                );
            }
            BindExpect::Refused(Refusal::DaemonUnreachable) if !declared.unavailable => {
                return Err(
                    "no Bind at a store that stands is refused with daemon_unreachable".into(),
                );
            }
            BindExpect::Refused(Refusal::DirectoryUnresolved) if !unresolved => {
                return Err("directory_unresolved refuses an unresolved mapped workspace".into());
            }
            BindExpect::Refused(
                Refusal::WriteIdReused | Refusal::RecordProtected | Refusal::UnsupportedUse,
            ) => {
                return Err("a Bind is refused with no word of a `write` or a `capture`".into());
            }
            BindExpect::Refused(Refusal::ReservedPathPresent) if mapped => {
                return Err("reserved_path_present refuses an unmapped workspace alone".into());
            }
            BindExpect::Bound { .. } | BindExpect::Refused(Refusal::DaemonBusy)
                if declared.unavailable =>
            {
                return Err(
                    "a Bind that passes the checks ahead of an unavailable store is refused with daemon_unreachable"
                        .into(),
                );
            }
            _ => {}
        }
        if let BindExpect::Bound {
            version,
            retention,
            unsupported,
        } = &self.expect
        {
            if version.is_some_and(|version| !self.versions.contains(&version)) {
                return Err("a binding's version is one of the request's".into());
            }
            // The version is decided where the case leaves one that the Bind offers, or shows the highest one served. What
            // a binding allows of a source that version 2 does not name differs between it and the others.
            let served = |offered: &&u32| !declared.unserved_versions.contains(offered);
            let left: Vec<u32> = self.versions.iter().filter(served).copied().collect();
            let shown = |v: &u32| left.len() == 1 || declared.needed_versions.contains(&vec![*v]);
            let decided = version.or(left.iter().max().copied().filter(shown));
            let open = decided.is_none() && left.iter().any(|left| has_rules_of_2(*left));
            let lacking = lacking_inference(&self.operations);
            if open && !lacking.is_empty() {
                return Err("what a Bind that lists `capture` or `summarize` without `infer` lacks turns on the version of its binding, so the Bind states it, or the case shows it".into());
            }
            let bound = decided.unwrap_or(CONTRACT_VERSION);
            let of_version_2 = has_rules_of_2(bound);
            let lacking = if of_version_2 { &lacking[..] } else { &[] };
            if !holds_alike(unsupported, lacking) {
                return Err(format!(
                    "a Bind states under `unsupported` each of `capture` and `summarize` that it lists without `infer`, where it is bound at version 2, and else nothing: here {lacking:?}"
                ));
            }
            for entry in lacking {
                let served = Needed {
                    source: MEMORY_SOURCE.into(),
                    operation: entry.operation,
                };
                union(&mut declared.needed, &[served]);
            }
            if open && !self.sources.iter().all(|source| of_contract(source)) {
                return Err("a Bind that offers version 2 beside another and lists more than `memory` and `host_records` states its version, or the case shows it".into());
            }
            let lists = |source| source_name(source) && (!of_version_2 || named_by(bound, source));
            if let Some(source) = retention.keys().find(|source| !lists(source)) {
                return Err(format!(
                    "{source:?} is no source that a capability of the binding lists"
                ));
            }
            for (source, class) in retention {
                if !may_name(source, *class, bound) {
                    return Err(format!(
                        "{source:?} never names the retention class {class:?} there: `memory` is durable, `host_records` transient and, under version 3 alone, `host_references` reference, and version 1 names none, which the Bind states or the case shows"
                    ));
                }
                if of_version_2
                    && *(declared.classes.entry(source.clone())).or_insert(*class) != *class
                {
                    return Err(format!(
                        "a build names one retention class of {source:?} at every Bind of version 2"
                    ));
                }
            }
            let grant = Grant {
                may_be_version_2: open,
                ..Grant::new(self, decided)
            };
            (declared.bound).insert(self.gateway.clone(), grant);
            // An `end` of a binding gives its connection back.
            let standing = declared.bound.values().filter(|grant| !grant.is_over());
            if standing.count() > MAX_BOUND_GATEWAYS {
                return Err(format!(
                    "a case holds at most {MAX_BOUND_GATEWAYS} gateways bound at once"
                ));
            }
            if !std::mem::replace(&mut declared.classed, true) {
                declared.first_version = decided.or(open.then_some(CONTRACT_VERSION_2));
            }
        }
        (declared.gateways).insert(self.gateway.clone(), declared.unavailable);
        Ok(())
    }

    /// Adds what the expected answer shows of the versions the build serves. It binds the highest of those offered, and
    /// the words behind the choice of the version show that it serves one of them.
    fn shows(&self, declared: &mut Declared) {
        let needed = match self.expect {
            BindExpect::Bound {
                version: Some(version),
                ..
            } => {
                let above = self.versions.iter().filter(|offered| **offered > version);
                declared.unserved_versions.extend(above);
                vec![version]
            }
            BindExpect::Refused(Refusal::UnsupportedVersion) => {
                declared.unserved_versions.extend(&self.versions);
                return;
            }
            BindExpect::Refused(Refusal::MalformedRequest | Refusal::AlreadyBound) => return,
            BindExpect::Bound { version: None, .. } | BindExpect::Refused(_) => {
                self.versions.clone()
            }
        };
        // A Bind that offers none is malformed, and `check` refuses it.
        if !needed.is_empty() {
            declared.needed_versions.push(needed);
        }
    }
}

impl ReachCall {
    /// Refuses a `reach` whose expectation no answer meets, and maps the binding where it is expected `reached`.
    fn check(&self, declared: &mut Declared) -> Result<(), String> {
        let mut workspaces = Vec::new();
        for ReachEntry { workspace, .. } in &self.sources {
            let stated = declared.workspaces.get(workspace);
            workspaces.push(stated.ok_or_else(|| undeclared(workspace))?.clone());
        }
        declared.known_bound(self.handle_of.as_ref())?;
        (declared.gateways).insert(self.gateway.clone(), declared.unavailable);
        let malformed = self.expect == ReachExpect::Refused(Refusal::MalformedRequest);
        if decode_request(&self.placeholder()).is_err() {
            return match malformed {
                true => Ok(()),
                false => Err("the call's request is malformed, so it is refused".into()),
            };
        }
        let grant = declared.grant(&self.gateway, self.handle_of.as_ref());
        let own = grant.filter(|grant| grant.takes(&self.sources));
        let own = own.map(|grant| &declared.workspaces[&grant.workspace]);
        let allowed = own.is_some();
        // Bind's word for a workspace whose directory does not resolve stands ahead of its words on the daemon.
        let (gone, resolved): (Vec<_>, Vec<_>) =
            (workspaces.iter()).partition(|of| of.existing_project && of.unresolved);
        let mut seen = HashSet::new();
        let mut named = own.iter().chain(&resolved);
        let one_memory = !named.all(|of| seen.insert(of.memory()));
        let met = match self.expect {
            // A build of version 1 alone refuses the `reach` that a build of version 2 denies.
            ReachExpect::Denied => !allowed,
            ReachExpect::Refused(Refusal::MalformedRequest) => !allowed || one_memory,
            _ if !allowed => false,
            ReachExpect::Reached => gone.is_empty() && !one_memory && !declared.unavailable,
            ReachExpect::Refused(Refusal::DirectoryUnresolved) => !gone.is_empty(),
            ReachExpect::Refused(Refusal::DaemonUnreachable) => {
                declared.unavailable && !resolved.is_empty()
            }
            ReachExpect::Refused(Refusal::DaemonBusy) => {
                !declared.unavailable && !resolved.is_empty()
            }
            ReachExpect::Refused(Refusal::ReservedPathPresent) => {
                resolved.iter().any(|of| !of.existing_project)
            }
            ReachExpect::Refused(_) => false,
        };
        if !met {
            let allows = if allowed { "allows" } else { "does not allow" };
            return Err(format!(
                "no answer to this `reach`, which the binding {allows}, is {:?}",
                self.expect
            ));
        }
        if malformed && !allowed {
            declared.shows_no_rules_of_2()?;
        }
        if self.expect == ReachExpect::Reached {
            let grant = declared.bound.get_mut(&self.gateway);
            (grant.expect("the binding allows it")).set_aliases(&self.sources);
        }
        Ok(())
    }

    /// The call's request line with placeholder ids. As in Bind's, the directories are left out, being in range always.
    fn placeholder(&self) -> Vec<u8> {
        let entry = |entry: &ReachEntry| ReachSource {
            source: entry.source.clone(),
            workspace: format!("case-0-{}", entry.workspace),
            directory: None,
            existing_project: false,
        };
        let request = ReachRequest {
            request_id: format!("{REQUEST_IDS}1"),
            handle: "h".into(),
            sources: self.sources.iter().map(entry).collect(),
        };
        let extra = Map::new();
        Sent { request, extra }.line()
    }
}

impl EndCall {
    /// Refuses an `end` whose expectation no answer meets, and ends what it names where it is expected `ended`.
    fn check(&self, declared: &mut Declared) -> Result<(), String> {
        declared.known_bound(self.handle_of.as_ref())?;
        declared.stands(&self.gateway)?;
        (declared.gateways).insert(self.gateway.clone(), declared.unavailable);
        let malformed = self.expect == EndExpect::Refused(Refusal::MalformedRequest);
        let request = EndRequest {
            request_id: format!("{REQUEST_IDS}1"),
            handle: "h".into(),
            source: self.source.clone(),
        };
        let extra = Map::new();
        if decode_request(&Sent { request, extra }.line()).is_err() {
            return match malformed {
                true => Ok(()),
                false => Err("the call's request is malformed, so it is refused".into()),
            };
        }
        let grant = declared.grant(&self.gateway, self.handle_of.as_ref());
        let allowed = grant.is_some_and(Grant::takes_end);
        let is_open = |grant: &Grant| grant.may_be_version_2 && grant.lists(END_WORD);
        if !malformed && grant.is_some_and(is_open) {
            return Err("the answer to this `end` turns on the version of its binding, so the Bind states it, or the case shows it".into());
        }
        // A build of version 1 alone refuses the `end` that a build of version 2 denies.
        let met = match self.expect {
            EndExpect::Ended => allowed,
            EndExpect::Denied => !allowed,
            EndExpect::Refused(_) => malformed && !allowed,
        };
        if !met {
            let allows = if allowed { "allows" } else { "does not allow" };
            return Err(format!(
                "no answer to this `end`, which the binding {allows}, is {:?}",
                self.expect
            ));
        }
        if malformed {
            declared.shows_no_rules_of_2()?;
        }
        if self.expect == EndExpect::Ended {
            let grant = declared.bound.get_mut(&self.gateway);
            (grant.expect("the binding allows it")).end(self.source.as_ref());
        }
        Ok(())
    }
}

impl WriteCall {
    fn check(&self, declared: &mut Declared) -> Result<(), String> {
        if let Some(memory) = self.form.key().and_then(KeyRef::memory) {
            known(&declared.memories, memory)?;
        }
        declared.known_bound(self.handle_of.as_ref())?;
        declared.stands(&self.gateway)?;
        let may_find_the_loss = declared.unavailable && self.expect == WriteExpect::Unavailable;
        (declared.gateways).insert(self.gateway.clone(), may_find_the_loss);
        let request = self.request(format!("{REQUEST_IDS}1"), "h".into(), KeyRef::placeholder);
        let is_taken = takes_form(&self.source, &request.form);
        let grant = declared.grant(&self.gateway, self.handle_of.as_ref());
        let is_unfit = grant.is_some_and(|grant| grant.is_unfit(|version| request.unfit(version)));
        let extra = Map::new();
        if is_unfit || decode_request(&Sent { request, extra }.line()).is_err() {
            return match self.expect {
                WriteExpect::Refused(Refusal::MalformedRequest) => self.joins(declared, None),
                _ => Err("the call's request is malformed, so it is refused".into()),
            };
        }
        let handle_of = self.handle_of.as_ref();
        let admitted = match is_taken {
            true => declared.admitted(&self.gateway, handle_of, &self.source, &self.write_id)?,
            false => None,
        };
        let (identity, needed) = admitted.unzip();
        let allowed = needed.is_some();
        let grant = declared.grant(&self.gateway, handle_of);
        // A `write_id` tells no `write` of `host_references`.
        let spent = identity
            .as_ref()
            .filter(|_| self.source != HOST_REFERENCES_SOURCE)
            .and_then(|spent| declared.spent.get(spent));
        let key = self.form.key();
        let memory = key.and_then(KeyRef::memory);
        let is_served = memory.is_some_and(|memory| {
            declared.served(memory).is_ok() && declared.reaches(grant, &self.source, memory)
        });
        let sent = self.sent(declared);
        let is_current = is_served
            && (sent.0.iter()).any(|(memory, held)| *held == declared.corrections(memory));
        let met = match &self.expect {
            WriteExpect::Denied => !allowed,
            _ if !allowed => false,
            WriteExpect::Unavailable => declared.unavailable || declared.paused,
            _ if declared.unavailable => false,
            expect if self.source == HOST_REFERENCES_SOURCE => match expect {
                WriteExpect::WrittenReference => self.form.host_key().is_some(),
                WriteExpect::Missing { .. } => true,
                WriteExpect::ChangedReference(pair) => {
                    self.form.host_key() == Some(&pair.key) && declared.handed_in(grant, pair)
                }
                _ => false,
            },
            // The first `write`'s effect answers for its `write_id` ahead of the record.
            WriteExpect::Refused(Refusal::WriteIdReused) => {
                spent.is_some_and(|first| *first != sent)
            }
            _ if spent.is_some() => false,
            WriteExpect::Written { .. } => key.is_none() || is_current,
            WriteExpect::Refused(Refusal::RecordProtected) => is_current,
            WriteExpect::Changed { .. } => is_served && !is_current,
            WriteExpect::Missing { .. } => key.is_some() && !is_served,
            WriteExpect::WrittenReference
            | WriteExpect::ChangedReference(_)
            | WriteExpect::Refused(_) => false,
        };
        if !met && !declared.unavailable && spent.is_some() {
            return Err(format!(
                "a `write` of the case has written under this `write_id`, so another is refused with write_id_reused, and `again` alone sends the same one: {:?}",
                self.expect
            ));
        }
        if !met {
            let allows = if allowed { "allows" } else { "does not allow" };
            return Err(format!(
                "no answer to this `write`, which the binding {allows}, is {:?}",
                self.expect
            ));
        }
        if matches!(self.expect, WriteExpect::Written { .. })
            && let Some(identity) = &identity
        {
            declared.spent.insert(identity.clone(), sent);
        }
        union(&mut declared.needed, needed.as_slice());
        self.joins(declared, identity)?;
        self.take_effect(declared)
    }

    /// What the `write` sends as the case stands. A pair that the memory never held is counted past every correction.
    fn sent(&self, declared: &Declared) -> SentWrite {
        let pair = self.form.key().map(|key| match key {
            KeyRef::First(memory) => (memory.clone(), 0),
            KeyRef::Latest(memory) => (memory.clone(), declared.corrections(memory)),
            KeyRef::Ahead(memory) => (memory.clone(), usize::MAX),
            KeyRef::Unwritten | KeyRef::Host(_) => (String::new(), usize::MAX),
        });
        let content = match &self.form {
            WriteCallForm::Put(PutForm { content }) | WriteCallForm::Correct { content, .. } => {
                Some(content.clone())
            }
            WriteCallForm::Retire { .. } | WriteCallForm::Refer { .. } => None,
        };
        (pair, content)
    }

    /// Holds the `write`s that `equal_to` joins to one word, `missing`, and keeps this one's name.
    fn joins(
        &self,
        declared: &mut Declared,
        identity: Option<WriteIdentity>,
    ) -> Result<(), String> {
        let names = &mut declared.named_writes;
        if let WriteExpect::Missing {
            equal_to: Some(earlier),
        } = &self.expect
        {
            let earlier = names.get(earlier).ok_or_else(|| undeclared(earlier))?;
            if !matches!(earlier.expect, WriteExpect::Missing { .. }) {
                return Err(
                    "a `write` expects another answer than the earlier one it equals".into(),
                );
            }
        }
        let Some(name) = &self.name else {
            return Ok(());
        };
        let expect = self.expect.clone();
        if declared.paused {
            declared.held.insert(name.clone(), self.clone());
        }
        let request = self.request(format!("{REQUEST_IDS}1"), "h".into(), KeyRef::placeholder);
        let named = NamedWrite {
            expect,
            request,
            identity,
        };
        match names.insert(name.clone(), named) {
            Some(_) => Err(format!("{name:?} is declared twice")),
            None => Ok(()),
        }
    }

    /// Holds the memory that the expectation names to the one of the form's key, and moves it by what is `written`, as a
    /// setup statement moves one. The pair of a `refer` that is `written` is known from here on.
    fn take_effect(&self, declared: &mut Declared) -> Result<(), String> {
        if self.expect == WriteExpect::WrittenReference
            && let WriteCallForm::Refer { key, revision, .. } = &self.form
        {
            let (key, revision) = (key.clone(), *revision);
            let names = declared.bound[&self.gateway].names();
            (declared.referred).push((names, HostPair { key, revision }));
        }
        let (WriteExpect::Written { memory } | WriteExpect::Changed { memory }) = &self.expect
        else {
            return Ok(());
        };
        if let Some(key) = self.form.key()
            && key.memory() != Some(memory)
        {
            return Err(format!(
                "the `write` sends the key of another memory than {memory:?}"
            ));
        }
        if matches!(self.expect, WriteExpect::Changed { .. }) {
            return Ok(());
        }
        declared.written.insert(memory.clone());
        match &self.form {
            WriteCallForm::Put(PutForm { content }) => {
                new_name(&mut declared.memories, memory)?;
                let grant = &declared.bound[&self.gateway];
                let home = grant.workspace.clone();
                let text = [content.summary.as_str(), &content.rationale];
                declared.put(memory, &home, &content.category, text);
            }
            WriteCallForm::Correct { content, .. } => {
                declared.categorize(memory, &content.category);
                declared.correct(memory, &content.summary, &content.rationale);
            }
            WriteCallForm::Retire { .. } => declared.retire(memory),
            WriteCallForm::Refer { .. } => {}
        }
        Ok(())
    }

    /// The call's request, with the pair that `pair` gives for the form's key reference.
    pub(crate) fn request(
        &self,
        request_id: String,
        handle: String,
        pair: impl Fn(&KeyRef) -> (String, u64),
    ) -> WriteRequest {
        let form = match &self.form {
            WriteCallForm::Put(put) => WriteForm::Put(put.clone()),
            WriteCallForm::Refer {
                key,
                revision,
                order,
                fields,
            } => WriteForm::Refer(ReferForm {
                key: key.clone(),
                revision: *revision,
                order: *order,
                fields: fields.clone(),
            }),
            WriteCallForm::Correct { key, content } => {
                let ((key, revision), content) = (pair(key), content.clone());
                WriteForm::Correct(CorrectForm {
                    key,
                    revision,
                    content,
                })
            }
            WriteCallForm::Retire { key, order } => {
                let ((key, revision), order) = (pair(key), *order);
                WriteForm::Retire(RetireForm {
                    key,
                    revision,
                    order,
                })
            }
        };
        WriteRequest {
            request_id,
            handle,
            source: self.source.clone(),
            write_id: self.write_id.clone(),
            deadline_ms: self.deadline_ms,
            form,
        }
    }
}

impl AgainCall {
    /// Refuses one that names no earlier `write` that was `written`, and one whose expectation no answer meets. It moves no
    /// memory, and needs of the build what that `write` does.
    fn check(&self, declared: &mut Declared) -> Result<(), String> {
        // The first send behind the release settles a `write` that met a pause, so it is checked as that `write` itself.
        if let Some(held) = declared.held.remove(&self.again) {
            let first = declared.named_writes.remove(&self.again);
            let (gateway, expect) = (self.gateway.clone(), self.expect.clone());
            WriteCall {
                gateway,
                expect,
                handle_of: None,
                ..held
            }
            .check(declared)?;
            let own =
                declared.named_writes[&self.again].identity == first.and_then(|it| it.identity);
            return match self.expect {
                WriteExpect::Written { .. } if own => Ok(()),
                _ => Err("a `write` that met a pause is sent again on a binding of its workspace identity and principal, and is then `written`".into()),
            };
        }
        let Some(NamedWrite {
            expect: first @ WriteExpect::Written { .. },
            request,
            identity: Some(identity),
        }) = declared.named_writes.get(&self.again)
        else {
            return Err(format!(
                "{:?} names no earlier `write` of `memory` that was written, and whose workspace no delete took since, which alone is sent again",
                self.again
            ));
        };
        declared.stands(&self.gateway)?;
        let may_find_the_loss = declared.unavailable && self.expect == WriteExpect::Unavailable;
        (declared.gateways).insert(self.gateway.clone(), may_find_the_loss);
        let grant = declared.grant(&self.gateway, None);
        if grant.is_some_and(|grant| grant.is_unfit(|version| request.unfit(version))) {
            return match self.expect {
                WriteExpect::Refused(Refusal::MalformedRequest) => Ok(()),
                _ => Err("the version of the binding does not define the `write` sent again, so it is refused".into()),
            };
        }
        let write_id = &identity.write_id;
        let admitted = declared.admitted(&self.gateway, None, MEMORY_SOURCE, write_id)?;
        let met = match admitted {
            None => self.expect == WriteExpect::Denied,
            Some(_) if declared.unavailable => self.expect == WriteExpect::Unavailable,
            Some((own, _)) => own == *identity && self.expect == *first,
        };
        if !met {
            return Err(format!(
                "no answer to the `write` {:?} sent again on {:?} is {:?}: a binding of its first send's workspace identity and principal is answered as that one was, one that does not allow it `denied`, and one behind the loss of the store `unavailable`",
                self.again, self.gateway, self.expect
            ));
        }
        Ok(())
    }
}

impl CaptureCallForm {
    /// The sources that the parts of an `offer` name, in the order of its parts.
    fn named_sources(&self) -> impl Iterator<Item = &str> + Clone {
        let parts = match self {
            Self::Offer { parts } => parts.as_slice(),
            Self::Work { .. } | Self::Result { .. } => &[],
        };
        (parts.iter()).filter_map(|part| part.get("source")?.as_str())
    }

    /// Whether a part of `assistant` of an `offer` states no `source`.
    fn leaves_a_source_out(&self) -> bool {
        let is_silent = |part: &Map<String, Value>| {
            part.get("by").is_some_and(|by| by == "assistant") && !part.contains_key("source")
        };
        matches!(self, Self::Offer { parts } if parts.iter().any(is_silent))
    }
}

impl CaptureCall {
    fn check(&self, declared: &mut Declared) -> Result<(), String> {
        declared.known_bound(self.handle_of.as_ref())?;
        declared.stands(&self.gateway)?;
        let may_find_the_loss = declared.unavailable && self.expect == CaptureExpect::Unavailable;
        (declared.gateways).insert(self.gateway.clone(), may_find_the_loss);
        let lease = match &self.form {
            CaptureCallForm::Work { piece: Some(piece) } if declared.pieces.contains_key(piece) => {
                return Err(format!("{piece:?} is declared twice"));
            }
            CaptureCallForm::Result {
                outcome: Some(_),
                answer,
                ..
            } if !answer.is_empty() => {
                return Err(
                    "a `result` hands back an outcome or what the model answers, not both".into(),
                );
            }
            CaptureCallForm::Result {
                piece: Some(piece), ..
            } => (declared.pieces.get(piece).cloned()).ok_or_else(|| undeclared(piece))?,
            CaptureCallForm::Result { answer, .. } if !answer.is_empty() => {
                return Err("a `result` that names no piece answers nothing of one".into());
            }
            _ => None,
        };
        let sent = self.sent(format!("{REQUEST_IDS}1"), "h".into(), &unleased());
        let grant = declared.grant(&self.gateway, self.handle_of.as_ref());
        let fits = |request: &CaptureRequest| {
            !grant.is_some_and(|grant| grant.is_unfit(|version| request.unfit(version)))
        };
        if !matches!(decode_request(&sent.line()), Ok(Request::Capture(request)) if fits(&request))
        {
            return match self.expect {
                CaptureExpect::Refused(Refusal::MalformedRequest) => Ok(()),
                _ => Err("the call's request is malformed, so it is refused".into()),
            };
        }
        let operation = Operation::Capture;
        let handle_of = self.handle_of.as_ref();
        let grant = declared.allowing(&self.gateway, handle_of, MEMORY_SOURCE, operation)?;
        let names = grant.map(Grant::names);
        let allowed = names.is_some();
        let unkept = grant.and_then(|grant| grant.unkept(&self.form));
        let met = match (self.expect, &self.form) {
            // Decided ahead of the store, and so also behind its loss.
            (expect, _) if unkept.is_some() => unkept == Some(expect),
            (CaptureExpect::Denied, _) => !allowed,
            (CaptureExpect::Unavailable, _) => allowed,
            _ if !allowed || declared.unavailable => false,
            (CaptureExpect::Accepted, CaptureCallForm::Offer { .. })
            | (CaptureExpect::Idle, CaptureCallForm::Work { piece: None })
            | (CaptureExpect::Work, CaptureCallForm::Work { .. }) => true,
            // No case states a wait, and none pauses the store under a lease, so a lease that no step ended stands.
            (CaptureExpect::Taken, CaptureCallForm::Result { .. }) => names == lease,
            (CaptureExpect::Expired, CaptureCallForm::Result { .. }) => names != lease,
            _ => false,
        };
        if !met {
            let allows = if allowed { "allows" } else { "does not allow" };
            return Err(format!(
                "no answer to this `capture`, which the binding {allows}, is {:?}",
                self.expect
            ));
        }
        if let Some(names) = names {
            let source = MEMORY_SOURCE.into();
            union(&mut declared.needed, &[Needed { source, operation }]);
            if self.expect == CaptureExpect::Refused(Refusal::UnsupportedUse) {
                let refused = (self.form.named_sources()).filter(|source| *source != MEMORY_SOURCE);
                let served = refused.map(|source| Needed {
                    source: source.to_owned(),
                    operation: Operation::Find,
                });
                union(&mut declared.needed, &served.collect::<Vec<_>>());
            }
            match (&self.form, self.expect) {
                (CaptureCallForm::Work { piece: Some(piece) }, CaptureExpect::Work) => {
                    declared.pieces.insert(piece.clone(), Some(names));
                }
                (CaptureCallForm::Work { piece: None }, CaptureExpect::Work) => {
                    declared.leases_unnamed = true;
                }
                (CaptureCallForm::Result { piece, .. }, CaptureExpect::Taken) => {
                    (declared.pieces).extend(piece.clone().map(|piece| (piece, None)));
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The call as the suite sends it, with `result` for a step of that form.
    pub(crate) fn sent(&self, id: String, handle: String, result: &ResultForm) -> SentCapture {
        let (word, form) = match &self.form {
            CaptureCallForm::Offer { parts } => ("offer", json!({ "parts": parts })),
            CaptureCallForm::Work { .. } => ("work", json!({})),
            CaptureCallForm::Result { .. } => ("result", json!(result)),
        };
        SentCapture {
            request_id: id,
            handle,
            deadline_ms: self.deadline_ms,
            form: Map::from_iter([(word.to_owned(), form)]),
        }
    }
}

impl WriteCallForm {
    /// The key reference of the form, `None` for a `put`, which names no pair, and for a `refer`, which holds the host's own.
    pub(crate) fn key(&self) -> Option<&KeyRef> {
        match self {
            Self::Put(_) | Self::Refer { .. } => None,
            Self::Correct { key, .. } | Self::Retire { key, .. } => Some(key),
        }
    }

    /// The host's own key that the form sends.
    fn host_key(&self) -> Option<&String> {
        match self {
            Self::Refer { key, .. }
            | Self::Retire {
                key: KeyRef::Host(HostPair { key, .. }),
                ..
            } => Some(key),
            _ => None,
        }
    }
}

impl KeyRef {
    /// The memory whose key the call sends.
    pub(crate) fn memory(&self) -> Option<&String> {
        match self {
            Self::First(memory) | Self::Latest(memory) | Self::Ahead(memory) => Some(memory),
            Self::Unwritten | Self::Host(_) => None,
        }
    }

    /// The pair that the call's line holds, with a placeholder for one that a provider gives.
    fn placeholder(&self) -> (String, u64) {
        match self {
            Self::Host(HostPair { key, revision }) => (key.clone(), *revision),
            _ => ("k".into(), 0),
        }
    }
}

impl FindExpect {
    /// Whether the expectation holds anything that only a found answer can meet.
    pub(crate) fn expects_results(&self) -> bool {
        self.count.is_some()
            || self.user_stated.is_some()
            || !self.includes.is_empty()
            || !self.excludes.is_empty()
            || !self.labels.is_empty()
            || !self.before.is_empty()
            || self.sources.is_some()
            || self.references.is_some()
            || self.prefix_of.is_some()
    }

    fn check(&self, find: &FindCall, limit: u32, declared: &Declared) -> Result<(), String> {
        if self.refused.is_some() && self.expects_results() {
            return Err("a refused Find holds no results and no sources".into());
        }
        // The memories the answer holds, and those of a list, each of which an answer must be able to hold.
        let asked: Vec<&String> = self.memories().chain(&self.all_or_none).collect();
        for memory in &asked {
            declared.served(memory)?;
            if declared.lapsed.contains(*memory) {
                return Err(format!("{memory:?} has expired, so Find leaves it out"));
            }
        }
        for (memory, word) in &self.labels {
            declared.labelled(memory, *word)?;
        }
        for memory in &self.excludes {
            known(&declared.memories, memory)?;
        }
        if let Some(excluded) = self.excludes.iter().find(|memory| asked.contains(memory)) {
            return Err(format!("{excluded:?} is both expected and excluded"));
        }
        self.all_or_none(find, declared)?;
        self.references(find, declared)?;
        if self.before.iter().any(|(first, second)| first == second) {
            return Err("a memory cannot rank ahead of itself".into());
        }
        if cyclic(&self.before) {
            return Err("the expected order holds a cycle".into());
        }
        let distinct = self.found().len() + self.references.iter().flatten().count();
        let least = distinct.max(self.user_stated.unwrap_or(0));
        let fewest = self.count.unwrap_or(least);
        if fewest < least || fewest > limit as usize {
            return Err("the expected results cannot fit the count and the limit".into());
        }
        if find.wordless() && fewest > 0 {
            return Err("a Find of the empty query reads no record, so it finds nothing".into());
        }
        let read = |report: &SourceReport| match &report.coverage {
            Coverage::Partial { .. } => true,
            Coverage::Complete { freshness } => *freshness != Freshness::Current,
            _ => false,
        };
        if find.wordless() && self.sources.iter().flatten().any(read) {
            return Err(EMPTY.into());
        }
        let named = self.sources.iter().flatten().map(|report| &report.source);
        if self.sources.is_some() && !named.eq(&find.sources) {
            return Err("the expected reports name the requested sources in order".into());
        }
        declared.known_bound(find.handle_of.as_ref())?;
        let line = find.placeholder();
        // A provider refuses `candidates` it does not serve, so such a Find may be refused whatever its line.
        let may_be_refused = find.candidates.is_some();
        meetable(&line, self.refused, self.expects_results(), may_be_refused)?;
        let grant = declared.grant(&find.gateway, find.handle_of.as_ref());
        let bound = declared.bound.get(&find.gateway);
        let version_2 = bound.is_some_and(Grant::has_rules_of_2);
        let reads = |grant: &Grant| version_2 && grant.allows(MEMORY_SOURCE, Operation::Read);
        // The call's own statement, since the run reads the results of no other Find that this one equals.
        if find.expect.user_stated.is_some()
            && (find.sources != [MEMORY_SOURCE] || !grant.is_some_and(reads))
        {
            return Err("user_stated counts results of a Find of `memory` alone, on a binding of version 2 that allows Read".into());
        }
        let taken = |entries: &Vec<Candidate>| {
            entries.len() == find.hosted()
                && find
                    .sources
                    .iter()
                    .any(|source| source == HOST_RECORDS_SOURCE)
        };
        // Which sources take candidates is one set for the whole build, whatever gateway the Find is on.
        if declared.shows_rules_of_2()
            && self.expects_results()
            && !find.candidates.as_ref().is_none_or(taken)
        {
            return Err("a build of version 2 or 3 lists candidates of `host_records` alone, for every binding, so a Find with candidates of another source, or that does not ask it, is refused".into());
        }
        let allowed =
            |source: &str| grant.is_some_and(|grant| grant.allows(source, Operation::Find));
        let sources = (asked.iter()).map(|memory| declared.source(grant, memory));
        let sources: BTreeSet<&str> = sources.collect::<Result<_, _>>()?;
        // A lost store gives the memory source no result; another source or a candidate may give one.
        let gives = gives_result(find, self, grant);
        if declared.lost_to(&find.gateway) && (!asked.is_empty() || (fewest > 0 && !gives)) {
            return Err("a Find of an unavailable store finds no memory".into());
        }
        let reports = self.sources.iter().flatten();
        if reports
            .clone()
            .any(|report| !allowed(&report.source) && report.coverage != Coverage::Denied)
        {
            return Err("a source the binding does not allow answers denied".into());
        }
        let searches = |report: &SourceReport| {
            !matches!(report.coverage, Coverage::Denied | Coverage::Unavailable)
        };
        let searched = match &self.sources {
            None => find.sources.iter().any(|source| allowed(source)),
            Some(_) => reports.clone().any(searches),
        };
        if !searched && fewest > 0 {
            return Err("a Find that searches no source answers no results".into());
        }
        let read_of = |source: &&str| {
            allowed(source)
                && find.sources.iter().any(|asked| asked == source)
                && (reports.clone()).all(|report| report.source != *source || searches(report))
        };
        if !sources.iter().all(read_of) {
            return Err("a Find that does not search the memory source, or the alias that reaches it, finds no memory".into());
        }
        if self.references.iter().flatten().count() > 0 && !read_of(&HOST_REFERENCES_SOURCE) {
            return Err("a Find that does not search `host_references` finds no reference".into());
        }
        let hosted = if read_of(&HOST_RECORDS_SOURCE) {
            find.hosted()
        } else {
            0
        };
        let named = [HOST_REFERENCES_SOURCE, HOST_RECORDS_SOURCE];
        let mut others = (find.sources.iter()).filter(|it| !named.contains(&it.as_str()));
        if self.references.is_some()
            && fewest > distinct + hosted
            && !others.any(|it| read_of(&&**it))
        {
            return Err("a Find that reads `host_references`, and no other source but `host_records`, counts its references and its candidates at most".into());
        }
        Ok(())
    }

    /// Refuses an `all_or_none` list of which a provider that keeps the contract may find some and not all, or which a
    /// wrong answer meets; `check` holds each of its memories to what it asks of one in `includes`, but for the count.
    /// The loader reads no clock, so a memory that states an expiry, which `includes` takes, is refused here.
    fn all_or_none(&self, find: &FindCall, declared: &Declared) -> Result<(), String> {
        let listed: BTreeSet<&String> = self.all_or_none.iter().collect();
        if listed.is_empty() {
            return Ok(());
        }
        let current = |report: &SourceReport| {
            let freshness = Freshness::Current;
            report.coverage == Coverage::Complete { freshness }
        };
        let reported = (self.sources.as_ref()).is_some_and(|reports| reports.iter().all(current));
        let puts = declared.memories.len();
        let plain = |c: char| c.is_ascii_alphabetic() || c == ' ';
        let mut runs = find.query.split(' ').filter(|run| !run.is_empty());
        let expires = |memory: &&String| {
            declared.rejected.contains(*memory)
                && expired(REJECTED_APPROACH, &declared.texts[*memory][0], u64::MAX)
        };
        let holds = |memory: &&String, run: &str| {
            let texts = &declared.texts[*memory];
            let mut words = texts.iter().flat_map(|text| text.split(' '));
            words.any(|word| word.eq_ignore_ascii_case(run))
        };
        let rules = [
            (listed.len() > 1, "names two distinct memories or more"),
            (
                reported,
                "states complete and current for each source its Find asks",
            ),
            (
                find.candidates.is_none(),
                "stands in a Find with no candidates",
            ),
            (
                find.limit as usize > puts * find.sources.len(),
                "needs a limit above the memories put, counted once for each source its Find asks",
            ),
            (
                declared.scan_bound.is_none_or(|bound| bound >= puts),
                "needs a scan bound of the memories put or more",
            ),
            (
                !find.wordless() && find.query.chars().all(plain),
                "needs a query of one word or more in ASCII letters and spaces alone",
            ),
            (
                find.name.is_none() && self.equal_to.is_none() && self.prefix_of.is_none(),
                "stands in a Find with no name that joins no other",
            ),
            (
                runs.all(|run| listed.iter().all(|memory| holds(memory, run))),
                "names memories that each hold every run of the query as a word",
            ),
            (
                !listed.iter().any(expires),
                "names memories that state no expiry",
            ),
        ];
        match rules.iter().find(|(kept, _)| !kept) {
            Some((_, rule)) => Err(format!("all_or_none {rule}")),
            None => Ok(()),
        }
    }

    /// Refuses `references` that no answer to the Find holds, or that a joined Find would leave unjudged.
    fn references(&self, find: &FindCall, declared: &Declared) -> Result<(), String> {
        let Some(references) = &self.references else {
            return Ok(());
        };
        let grant = declared.grant(&find.gateway, find.handle_of.as_ref());
        let allowed = grant.is_some_and(|it| it.allows(HOST_REFERENCES_SOURCE, Operation::Find));
        let asked = find.sources.iter().any(|it| it == HOST_REFERENCES_SOURCE);
        let lost = declared.lost_to(&find.gateway);
        let known = |pair: &HostPair| !lost && declared.handed_in(grant, pair);
        let distinct: HashSet<&String> = references.iter().map(|pair| &pair.key).collect();
        if !(asked && allowed) {
            Err(
                "references are results of `host_references`, which this Find does not search"
                    .into(),
            )
        } else if !references.iter().all(known) || distinct.len() < references.len() {
            Err("references are pairs of distinct keys that a `refer` of the binding's workspace and principal handed in".into())
        } else if find.name.is_some() || self.equal_to.is_some() || self.prefix_of.is_some() {
            Err("a Find that states references has no name and joins no other".into())
        } else {
            Ok(())
        }
    }

    /// The expectation as a call of an earlier step meets it: a memory put since then is excluded already.
    fn as_of(&self, then: &Declared) -> FindExpect {
        let mut expect = self.clone();
        expect
            .excludes
            .retain(|memory| then.memories.contains(memory));
        expect
    }

    /// What an answer equal to an earlier Find's meets: this expectation and the earlier one's together.
    fn joined(&self, prior: &FindExpect) -> Result<FindExpect, String> {
        let clash = clash(&self.refused, &prior.refused)
            || clash(&self.count, &prior.count)
            || clash(&self.user_stated, &prior.user_stated)
            || clash(&self.sources, &prior.sources)
            || (prior.labels.iter())
                .any(|(memory, word)| clash(&self.labels.get(memory), &Some(word)));
        if clash {
            return Err("a Find expects another answer than the earlier one it equals".into());
        }
        let mut joined = self.clone();
        joined.refused = self.refused.or(prior.refused);
        joined.count = self.count.or(prior.count);
        joined.user_stated = self.user_stated.or(prior.user_stated);
        joined.sources = self.sources.clone().or_else(|| prior.sources.clone());
        joined.labels.extend(prior.labels.clone());
        union(&mut joined.includes, &prior.includes);
        union(&mut joined.excludes, &prior.excludes);
        union(&mut joined.before, &prior.before);
        Ok(joined)
    }

    /// The memories the answer holds: those it includes, labels and ranks.
    fn found(&self) -> HashSet<&String> {
        self.memories().collect()
    }

    /// Each memory the answer holds, in the order the expectation names them, once for each time it does.
    fn memories(&self) -> impl Iterator<Item = &String> {
        let ranked = (self.before.iter()).flat_map(|(first, second)| [first, second]);
        (self.includes.iter().chain(self.labels.keys())).chain(ranked)
    }
}

/// Whether a source of the Find can give a result behind the loss of the store: one of no records but `host_references` and
/// `host_records`, that the binding allows and the case states neither `denied` nor `unavailable`, or such a source,
/// `host_records` and one of records among them, that an entry of its candidates names.
fn gives_result(find: &FindCall, expect: &FindExpect, grant: Option<&Grant>) -> bool {
    let shut = |r: &SourceReport| matches!(r.coverage, Coverage::Denied | Coverage::Unavailable);
    let open = |source: &String| {
        let mut stated =
            (expect.sources.iter().flatten()).filter(|report| report.source == *source);
        let allowed = grant.is_some_and(|grant| grant.allows(source, Operation::Find));
        allowed && find.sources.contains(source) && !stated.any(shut)
    };
    let gives_none = |source: &str| {
        [HOST_REFERENCES_SOURCE, HOST_RECORDS_SOURCE].contains(&source)
            || grant.is_some_and(|grant| grant.of_records(source))
    };
    let mut entries = find.candidates.iter().flatten().map(|entry| &entry.source);
    (find.sources.iter()).any(|source| !gives_none(source) && open(source)) || entries.any(open)
}

impl Equal<Class<FindExpect, FindCall>> {
    /// The classes of Finds joined by `prefix_of`, through any number of them, each as its classes' indices.
    fn components(&self) -> Vec<Vec<usize>> {
        let mut of: Vec<usize> = (0..self.held.len()).collect();
        for (index, class) in self.held.iter().enumerate() {
            for longer in (class.calls.iter()).filter_map(|m| m.call.expect.prefix_of.as_ref()) {
                let (one, other) = (of[index], of[self.class[longer]]);
                of.iter_mut()
                    .filter(|at| **at == one)
                    .for_each(|at| *at = other);
            }
        }
        let component = |label| (0..of.len()).filter(|&at| of[at] == label).collect();
        (0..of.len())
            .map(component)
            .filter(|it: &Vec<_>| !it.is_empty())
            .collect()
    }

    /// The classes of the Finds a call of the class is a prefix of, through any number of them. Each class enters the
    /// set once, so a cycle of prefix edges ends.
    fn longer(&self, class: usize) -> BTreeSet<usize> {
        let (mut open, mut longer) = (vec![class], BTreeSet::new());
        while let Some(at) = open.pop() {
            let named = self.held[at].calls.iter();
            let named = named.filter_map(|m| m.call.expect.prefix_of.as_ref());
            open.extend(
                named
                    .map(|name| self.class[name])
                    .filter(|&of| longer.insert(of)),
            );
        }
        longer
    }

    /// The count of results of a class's answer: the one the case states, or one carried from a Find that a call of
    /// the class is a prefix of, cut at that call's limit. Each class is entered once, so a cycle of prefix edges
    /// ends. The explicit worklist keeps call-stack usage independent of prefix-chain length.
    fn count(&self, class: usize) -> Option<usize> {
        let (mut seen, mut open) = (vec![false; self.held.len()], vec![(class, usize::MAX)]);
        while let Some((at, cut)) = open.pop() {
            let held = &self.held[at];
            if let Some(count) = held.expect.count {
                return Some(count.min(cut));
            } else if !std::mem::replace(&mut seen[at], true) {
                open.extend(held.calls.iter().rev().filter_map(|member| {
                    let longer = self.class[member.call.expect.prefix_of.as_ref()?];
                    Some((longer, cut.min(member.call.limit as usize)))
                }));
            }
        }
        None
    }

    /// Refuses a prefix, a call of the class at `index`, that no answer can meet against the class of the longer
    /// Find it names: it holds the first results of the longer answer, up to its own limit. Its reports are held to
    /// the longer Find's in `gather` (`one_report`).
    fn prefix(&self, index: usize, member: &Member<FindCall>, name: &String) -> Result<(), String> {
        let (class, of) = (&self.held[index], self.class[name]);
        let (find, longer) = (&member.call, &self.held[of]);
        let named = (longer.calls.iter()).find(|member| member.call.name.as_ref() == Some(name));
        let call = &named.expect("a class holds its named calls").call;
        let forced = (longer.calls.iter()).any(|member| member.call.reply() == Some(true));
        let sources = (longer.calls.iter()).any(|member| member.call.sources != find.sources);
        if call.limit <= find.limit {
            return Err("prefix_of names a Find with a larger limit".into());
        }
        if sources || longer.expect.refused.is_some() || forced {
            return Err("a prefix holds the reports of a found answer to the same sources".into());
        }
        let (prefix, most) = (&class.expect, longer.limit as usize);
        let (found, longer) = (longer.expect.found(), &longer.expect);
        let cut = |count: usize| count.min(find.limit as usize);
        // The longer answer holds its count of results, stated or carried, and no more than the least limit of its
        // class; the prefix holds them, or at least the memories found among them, up to its own limit.
        let carried = self.count(of);
        let (count, fewest) = (carried.map(cut), cut(found.len()));
        let room = count.unwrap_or(cut(most));
        let whole = carried.unwrap_or(most).min(most) <= find.limit as usize;
        let own = self.count(index);
        let off = |count: usize| count < fewest || count > room;
        let over = count.unwrap_or(fewest) > class.limit as usize || own.is_some_and(off);
        let crossed = (prefix.found().iter()).any(|memory| longer.excludes.contains(memory))
            || (whole && prefix.excludes.iter().any(|memory| found.contains(memory)));
        if over || crossed || prefix.found().len() > room || clash(&own, &count) {
            return Err(CLASH.into());
        }
        if member.lost
            && count.unwrap_or(fewest) > 0
            && !gives_result(find, prefix, member.grant.as_ref())
        {
            return Err("a Find of an unavailable store finds no memory".into());
        }
        Ok(())
    }
}

impl ReadExpect {
    fn check(&self, read: &ReadCall, declared: &Declared) -> Result<(), String> {
        if self.refused.is_some() && self.outcome.is_some() {
            return Err("a refused Read holds no outcome".into());
        }
        if let Some(memory) = read.key.memory() {
            known(&declared.memories, memory)?;
        }
        match (self.outcome, &self.memory) {
            (Some(ReadWord::Content), Some(memory)) => {
                declared.served(memory)?;
                let current = read.key == KeyRef::Latest(memory.clone())
                    || (read.key == KeyRef::First(memory.clone())
                        && !declared.corrected.contains_key(memory));
                if !current {
                    return Err("content names the memory read at its latest pair".into());
                }
            }
            // A pair answers `changed` for its own memory only once a correction has moved it on, and a revision
            // the memory never held always does.
            (Some(ReadWord::Changed), Some(memory)) => {
                declared.served(memory)?;
                let moved = read.key == KeyRef::First(memory.clone())
                    && declared.corrected.contains_key(memory);
                if !moved && read.key != KeyRef::Ahead(memory.clone()) {
                    return Err(
                        "changed names a memory read ahead or a corrected one at its first pair"
                            .into(),
                    );
                }
            }
            (Some(ReadWord::Content | ReadWord::Changed), None) | (_, Some(_)) => {
                return Err("content and changed name a memory, and no other outcome does".into());
            }
            _ => {}
        }
        match (self.label, self.outcome, &self.memory) {
            (Some(word), Some(ReadWord::Content), Some(memory)) => {
                declared.labelled(memory, word)?
            }
            (Some(_), _, _) => {
                return Err(
                    "a Read that states a label also states the outcome content and its memory"
                        .into(),
                );
            }
            (None, _, _) => {}
        }
        declared.known_bound(read.handle_of.as_ref())?;
        let line = read.placeholder();
        meetable(&line, self.refused, self.outcome.is_some(), false)?;
        let grant = declared.grant(&read.gateway, read.handle_of.as_ref());
        let allowed = grant.is_some_and(|grant| grant.allows(&read.source, Operation::Read));
        if !allowed && self.outcome.is_some_and(|word| word != ReadWord::Denied) {
            return Err("a Read the binding does not allow answers denied".into());
        }
        if let (Some(ReadWord::Content | ReadWord::Changed), Some(memory)) =
            (self.outcome, &self.memory)
        {
            if declared.source(grant, memory)? != read.source {
                return Err("a Read that names a memory of the case asks the memory source, or the alias that reaches it".into());
            }
            if declared.lost_to(&read.gateway) {
                return Err(
                    "a Read of an unavailable store answers neither content nor changed".into(),
                );
            }
        }
        // The binding allows a Read that expects `missing`, so a Read of a source of records reads the store.
        let of_records = grant.is_some_and(|grant| grant.of_records(&read.source));
        let missing = self.outcome == Some(ReadWord::Missing) && of_records;
        if declared.lost_to(&read.gateway) && missing {
            return Err("a key of memory in an unavailable store is not missing".into());
        }
        if let Some(memory) = declared.keyed(grant, read).filter(|_| missing)
            && declared.served(memory).is_ok()
        {
            return Err(format!(
                "{memory:?} is live and the binding reaches and sees it, so a Read of its key is not missing"
            ));
        }
        Ok(())
    }

    /// What an answer equal to an earlier Read's meets: this expectation and the earlier one's together.
    fn joined(&self, prior: &ReadExpect) -> Result<ReadExpect, String> {
        let clash = clash(&self.refused, &prior.refused)
            || clash(&self.outcome, &prior.outcome)
            || clash(&self.memory, &prior.memory)
            || clash(&self.label, &prior.label);
        if clash {
            return Err("a Read expects another answer than the earlier one it equals".into());
        }
        Ok(ReadExpect {
            refused: self.refused.or(prior.refused),
            outcome: self.outcome.or(prior.outcome),
            memory: self.memory.clone().or_else(|| prior.memory.clone()),
            label: self.label.or(prior.label),
            equal_to: self.equal_to.clone(),
        })
    }
}

/// Whether both values are stated and differ.
fn clash<T: PartialEq>(one: &Option<T>, other: &Option<T>) -> bool {
    one.is_some() && other.is_some() && one != other
}

/// Whether a prefix's reports are those of the Find it is a prefix of: the same sources in order, each with one
/// coverage, but that the prefix may report `complete` where the longer Find reports `partial` with `scan_bound` at one
/// freshness. With `either`, the two lists are any two Finds of one component of joined Finds, siblings among them,
/// and the exception holds in both orders. How a provider vouches for a cut is its own under the contract's coverage
/// rule, so a scan stopped by its bound may vouch for a short cut and not for a longer one.
pub(crate) fn one_report(prefix: &[SourceReport], longer: &[SourceReport], either: bool) -> bool {
    let holds = |short: &Coverage, long: &Coverage| short == long || vouched_cut(short, long);
    prefix.len() == longer.len()
        && (prefix.iter().zip(longer)).all(|(short, long)| {
            let (one, other) = (&short.coverage, &long.coverage);
            short.source == long.source && (holds(one, other) || either && holds(other, one))
        })
}

/// Whether a short answer's `complete` stands beside a longer answer's `partial` with `scan_bound` at one freshness:
/// a vouched cut.
fn vouched_cut(short: &Coverage, long: &Coverage) -> bool {
    matches!((short, long), (Coverage::Complete { freshness: one },
        Coverage::Partial { gap: Gap::ScanBound, freshness: other }) if one == other)
}

/// Appends each entry of `from` that `into` does not hold yet.
fn union<T: PartialEq + Clone>(into: &mut Vec<T>, from: &[T]) {
    for entry in from {
        if !into.contains(entry) {
            into.push(entry.clone());
        }
    }
}

/// One class of calls whose answers are equal: what each answer meets, and each call as a member, so that a later
/// call's expectation is checked against every earlier request of the class too.
#[derive(Clone)]
struct Class<E, C> {
    expect: E,
    /// The least limit of the class's Finds.
    limit: u32,
    calls: Vec<Rc<Member<C>>>,
}

/// A call with its own binding's grant and whether the store was lost at its step, and, where it is named or
/// equals an earlier call so that a later call can join it, the case as it stood at its step.
struct Member<C> {
    call: C,
    step: usize,
    grant: Option<Grant>,
    lost: bool,
    then: Option<Declared>,
}

/// What a memory is from one of its statements on.
#[derive(Clone, Copy)]
struct Mark {
    step: usize,
    corrections: usize,
    /// Neither retired nor hidden, with every field inside the contract's bounds: a record its binding sees.
    visible: bool,
    /// Visible, and not expired by the contract's rule at `LAPSED_BY_MS`: a record Find may return.
    findable: bool,
    caution: Option<Caution>,
}

/// How a Find's report reads a source it searches: a freshness, or the loss of the store.
#[derive(Clone, Copy, PartialEq)]
enum Word {
    Fresh(Freshness),
    Lost,
    /// `Unread` permits either `unavailable` or `complete` and `current` when the store is lost and `query_terms`
    /// returns no terms.
    Unread,
}

/// Each Find class requires `lo` to `hi` results, including every memory in `must` and excluding every memory in
/// `out`.
#[derive(Clone, Default, PartialEq)]
struct Facts<'a> {
    lo: usize,
    hi: usize,
    must: BTreeSet<&'a String>,
    out: BTreeSet<&'a String>,
    /// The label each memory of `must` is expected with, where one is.
    labels: BTreeMap<&'a String, LabelWord>,
    before: BTreeSet<&'a (String, String)>,
    /// `Some(only)` means every result must be a case memory in `only`.
    only: Option<BTreeSet<&'a String>>,
}

fn among<'a>(
    one: &Option<BTreeSet<&'a String>>,
    other: &Option<BTreeSet<&'a String>>,
) -> Option<BTreeSet<&'a String>> {
    match (one, other) {
        (Some(one), Some(other)) => Some(one & other),
        _ => one.clone().or_else(|| other.clone()),
    }
}

impl<C> Member<C> {
    fn then(&self) -> &Declared {
        (self.then.as_ref()).expect("a call that a later one joins is named or joins one itself")
    }

    fn allows(&self, source: &str, operation: Operation) -> bool {
        (self.grant.as_ref()).is_some_and(|grant| grant.allows(source, operation))
    }

    /// Whether the source is an alias that a `reach` of the call's binding had mapped.
    fn mapped(&self, source: &str) -> bool {
        source != MEMORY_SOURCE && self.of_records(source)
    }

    fn of_records(&self, source: &str) -> bool {
        (self.grant.as_ref()).map_or(source == MEMORY_SOURCE, |grant| grant.of_records(source))
    }

    /// Whether a Find on the source reads the store: one of records, or `host_references`.
    fn of_store(&self, source: &str) -> bool {
        source == HOST_REFERENCES_SOURCE || self.of_records(source)
    }

    /// The capability that serves the operation on a source the call's binding allows.
    fn needs(&self, source: &str, operation: Operation) -> Needed {
        let grant = self.grant.as_ref().expect("a binding allows the source");
        grant.needs(source, operation)
    }
}

impl<E: Default, C> Default for Class<E, C> {
    fn default() -> Self {
        Self {
            expect: E::default(),
            limit: 0,
            calls: Vec::new(),
        }
    }
}

impl<E, C> Class<E, C> {
    fn with(mut self, member: Member<C>) -> Self {
        self.calls.push(Rc::new(member));
        self
    }
}

fn earlier(reason: String) -> String {
    format!("an earlier call it equals: {reason}")
}

impl Declared {
    /// How many corrections the memory has had.
    fn corrections(&self, memory: &str) -> usize {
        self.corrected.get(memory).map_or(0, |n| *n)
    }

    /// The snapshot starts with empty `equal_finds`, `equal_reads`, `writes`, `history`, `spent`, `written`,
    /// `named_writes`, `referred` and `held`; the live case retains their contents. A Find that states references joins no other, so
    /// no snapshot is asked for them.
    fn snapshot(&mut self) -> Declared {
        let finds = std::mem::take(&mut self.equal_finds);
        let reads = std::mem::take(&mut self.equal_reads);
        let writes = std::mem::take(&mut self.writes);
        let history = std::mem::take(&mut self.history);
        let spent = std::mem::take(&mut self.spent);
        let written = std::mem::take(&mut self.written);
        let named_writes = std::mem::take(&mut self.named_writes);
        let referred = std::mem::take(&mut self.referred);
        let held = std::mem::take(&mut self.held);
        let then = self.clone();
        (self.equal_finds, self.equal_reads) = (finds, reads);
        (self.writes, self.history) = (writes, history);
        (self.spent, self.written, self.named_writes) = (spent, written, named_writes);
        (self.referred, self.held) = (referred, held);
        then
    }

    /// Keeps what the memory is behind the statement of this step.
    fn record(&mut self, memory: &str) {
        let visible = !(self.retired.contains(memory)
            || self.hidden.contains(memory)
            || self.unserved.contains(memory));
        let mark = Mark {
            step: self.step,
            corrections: self.corrections(memory),
            visible,
            findable: visible && !self.lapsed.contains(memory),
            caution: self.cautions.get(memory).copied(),
        };
        self.history
            .entry(memory.to_owned())
            .or_default()
            .push(mark);
    }

    /// What the memory is at a step, behind its last statement ahead of the step; `None` ahead of its put.
    fn state(&self, memory: &str, step: usize) -> Option<&Mark> {
        self.history
            .get(memory)?
            .iter()
            .rev()
            .find(|mark| mark.step < step)
    }

    /// The step whose records a source answers a Find from: the last step ahead of it that put the source behind,
    /// which took a copy, else the Find's own. A store state names a source of the build, so it puts no alias behind.
    fn view<C>(&self, member: &Member<C>, source: &str) -> usize {
        let (step, own) = (member.step, !member.mapped(source));
        let copies =
            (self.behind.iter()).filter(|(at, behind)| own && *at < step && behind == source);
        copies.map(|(at, _)| *at).max().unwrap_or(step)
    }

    /// A memory's entry in the pool of a Find on a source: its corrections in the Find's view and the caution it is
    /// served with at the Find's step. The pool holds a memory put ahead of the view that the binding reaches, that
    /// Find may return in the view and that the binding still sees at the Find's step; a lost store's holds none.
    fn entry(
        &self,
        member: &Member<FindCall>,
        source: &str,
        memory: &str,
    ) -> Option<(usize, Option<Caution>)> {
        let then = self.state(memory, self.view(member, source))?;
        let now = self.state(memory, member.step)?;
        let reached = self.reaches(member.grant.as_ref(), source, memory);
        let held = !member.lost && reached && then.findable && now.visible;
        held.then_some((then.corrections, now.caution))
    }

    fn pool(&self, member: &Member<FindCall>, source: &str) -> Vec<&String> {
        let held = |memory: &&String| self.entry(member, source, memory).is_some();
        self.memories.iter().filter(held).collect()
    }

    /// The records a binding sees through a source at a step, each with its count of corrections.
    fn records<'a>(
        &'a self,
        grant: Option<&Grant>,
        source: &str,
        step: usize,
    ) -> BTreeSet<(&'a String, usize)> {
        let seen = |memory: &'a String| {
            let mark = self.state(memory, step).filter(|mark| mark.visible)?;
            (self.reaches(grant, source, memory)).then_some((memory, mark.corrections))
        };
        self.memories.iter().filter_map(seen).collect()
    }

    /// The word a Find's report gives a source it searches where the case decides it: `current` for the empty query,
    /// which reads no record, the loss of the store, and else `stale` exactly where the source answers from a copy that
    /// differs from the records the binding sees, so `current` for a source no step put behind, but for `host_references`,
    /// which is `stale` wherever a term was searched. For another query with
    /// no term by the contract crate's `query_terms` the word is `current` where that word is, and none else: which parts
    /// of a query count as terms is a provider's, and one that finds none reads no record and answers `current`. A
    /// caution changes no key or revision, and a write to a memory that neither state shows changes no record of them.
    fn word(&self, member: &Member<FindCall>, source: &str) -> Option<Word> {
        if member.call.wordless() {
            return Some(Word::Fresh(Freshness::Current));
        }
        let view = self.view(member, source);
        let grant = member.grant.as_ref();
        // A binding of version 2 can have mapped the name as an alias.
        let of_references = source == HOST_REFERENCES_SOURCE && !member.of_records(source);
        let word = if member.lost {
            // A source of no records that no step put behind may answer apart from the store, but for `host_references`.
            (view < member.step || member.of_store(source)).then_some(Word::Lost)
        } else if of_references
            || self.records(grant, source, view) != self.records(grant, source, member.step)
        {
            Some(Word::Fresh(Freshness::Stale))
        } else {
            Some(Word::Fresh(Freshness::Current))
        };
        // A provider that finds no term in the query reads no record and answers `current`, so both readings agree
        // only where the copy's word is `current` too.
        let current = Some(Word::Fresh(Freshness::Current));
        let termless = query_terms(&member.call.query).is_empty();
        if termless && word == Some(Word::Lost) {
            Some(Word::Unread)
        } else if termless && word != current {
            None
        } else {
            word
        }
    }

    /// A call of this step as a member of its class, which keeps the case as it stands where `keep` asks it.
    fn member<C: Clone>(
        &mut self,
        call: &C,
        grant: Option<Grant>,
        lost: bool,
        keep: bool,
    ) -> Member<C> {
        Member {
            call: call.clone(),
            step: self.step,
            grant,
            lost,
            then: keep.then(|| self.snapshot()),
        }
    }
}

/// Named calls whose answers equal one another, in classes; each class holds its calls' expectations together.
#[derive(Clone, Default)]
struct Equal<E> {
    class: HashMap<String, usize>,
    held: Vec<E>,
}

impl<E> Equal<E> {
    /// What the answer of the named call's class meets.
    fn held(&self, name: &String) -> Result<&E, String> {
        let class = self.class.get(name).ok_or_else(|| undeclared(name))?;
        Ok(&self.held[*class])
    }

    /// Keeps what a call's answer meets: in the class of the call it equals, or as a class of its own.
    fn record(&mut self, name: Option<&String>, equal_to: Option<&String>, held: E) {
        let class = equal_to.map_or(self.held.len(), |earlier| self.class[earlier]);
        match self.held.get_mut(class) {
            Some(kept) => *kept = held,
            None => self.held.push(held),
        }
        if let Some(name) = name {
            self.class.insert(name.clone(), class);
        }
    }
}

/// A call's line, with placeholder ids, that the contract's decoding refuses can meet a refusal alone; one it
/// accepts can meet no refusal, unless the provider may refuse it for its capabilities.
fn meetable(
    line: &[u8],
    refused: Option<Refusal>,
    answered: bool,
    may_be_refused: bool,
) -> Result<(), String> {
    if refused.is_some_and(|refusal| refusal != Refusal::MalformedRequest) {
        return Err("Find and Read refuse with malformed_request alone".into());
    }
    match (decode_request(line).is_ok(), refused) {
        (false, None) if answered => {
            Err("the call's request is malformed, so it is refused".into())
        }
        (true, Some(_)) if !may_be_refused => Err("the call's request is well formed".into()),
        _ => Ok(()),
    }
}

pub(crate) fn source_name(source: &str) -> bool {
    let request = ReadRequest {
        request_id: "r".into(),
        handle: "h".into(),
        source: source.to_owned(),
        key: "k".into(),
        revision: 0,
        deadline_ms: 1,
    };
    let line = Sent {
        request,
        extra: Map::new(),
    }
    .line();
    decode_request(&line).is_ok()
}

/// Each pair ranks its first memory ahead of its second.
fn cyclic(pairs: &[(String, String)]) -> bool {
    let mut left: Vec<&(String, String)> = pairs.iter().collect();
    while !left.is_empty() {
        let behind: HashSet<&String> = left.iter().map(|(_, second)| second).collect();
        let before = left.len();
        left.retain(|(first, _)| behind.contains(first));
        if left.len() == before {
            return true;
        }
    }
    false
}

fn new_name(names: &mut HashSet<String>, name: &str) -> Result<(), String> {
    if names.insert(name.to_owned()) {
        Ok(())
    } else {
        Err(format!("{name:?} is declared twice"))
    }
}

/// Declares a call's name; an unnamed call must expect something of its answer.
fn named(
    names: &mut HashMap<String, bool>,
    name: Option<&String>,
    empty: bool,
) -> Result<(), String> {
    match name {
        Some(name) if names.contains_key(name) => Err(format!("{name:?} is declared twice")),
        Some(name) => {
            names.insert(name.clone(), !empty);
            Ok(())
        }
        None if empty => Err("an unnamed call expects nothing of its answer".into()),
        None => Ok(()),
    }
}

fn compared(names: &mut HashMap<String, bool>, name: Option<&String>) -> Result<(), String> {
    if let Some(name) = name {
        *names.get_mut(name).ok_or_else(|| undeclared(name))? = true;
    }
    Ok(())
}

fn known(names: &HashSet<String>, name: &str) -> Result<(), String> {
    if names.contains(name) {
        Ok(())
    } else {
        Err(undeclared(name))
    }
}

/// Refuses an operator's act on a workspace whose name no argument of a command can hold. A Bind takes such a name.
fn argued(workspace: &str) -> Result<(), String> {
    if workspace.contains('\0') {
        return Err(format!("{workspace:?} holds a NUL, which no command takes"));
    }
    Ok(())
}

fn undeclared(name: &str) -> String {
    format!("{name:?} is not declared before this step")
}

fn extra_ok(extra: &Map<String, Value>, fields: &[&str]) -> Result<(), String> {
    match extra
        .keys()
        .find(|member| fields.contains(&member.as_str()))
    {
        Some(member) => Err(format!(
            "{member:?} is a field of the request, not an extra member"
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests;
