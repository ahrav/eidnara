//! The provider interface: what the suite asks of a build, a scripted peer or a test stub.
//!
//! A provider stands for one store and the gateways a case starts over it. The suite opens a fresh store for
//! each case, seeds it with the case's statements, puts it into the states the case asks for, and sends Bind,
//! version 2's `reach`, `end`, `write` and `capture`, Find and Read through named gateways. A gateway starts at the first
//! call that names it, holds at most one binding, and ends at `close`. A provider may end one that was never bound at a
//! restart of the store, and a bound one may end behind an answer that may have found the store lost. Closing a gateway
//! and binding it again is how a case restarts one.
//!
//! `seed` is a test path of the provider and no `write` of the contract, and no call carries a
//! daemon key or any other authority beyond what the request itself holds.

use std::fmt;
use std::path::Path;
use std::time::Duration;

use portable_contract::{
    BindAnswer, BindRequest, CaptureAnswer, EndAnswer, EndRequest, FindAnswer, FindRequest, Label,
    LeasedWork, MAX_DIRECTORY_BYTES, MAX_TEXT_FIELD_BYTES, MemoryContent, OfferForm, Part,
    ReachAnswer, ReachRequest, ReadAnswer, ReadRequest, Request, WriteAnswer, WriteRequest,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::case::{MAX_DIRECTORY_NAME_BYTES, Quotation};

/// The [`Opened::root`] limit reserves space in a Bind's directory for `/` and a directory name.
pub const MAX_ROOT_BYTES: usize = MAX_DIRECTORY_BYTES - 1 - MAX_DIRECTORY_NAME_BYTES;

/// A provider of the contract, as the suite drives it.
///
/// Bind, `reach`, `end`, `write`, Find and Read take and return the contract's types, and `capture` takes a
/// [`SentCapture`]. A provider that speaks to a process writes the request's line, decodes the answer line with the
/// contract's open decoding, and fails the call where the decoded answer does not encode back to the line's JSON value, so that a member or word the suite cannot see in a
/// decoded answer still fails the case. Of this crate's providers `BuildProvider` alone can be asked for another reading,
/// that of its gateways' lines, by `read_as_a_client`, whose places [`passed_over`](Self::passed_over) lists;
/// `ThroughProgram` holds its program's lines to the rule all the same.
///
/// A provider over a process bounds every wait: a Find, a Read, a `write` or a `capture` by its `deadline_ms` plus
/// `CLIENT_GRACE_MS`, to which `ThroughProgram` adds 2 s for its program to write the client's answer, and each other call
/// that returns a `Result` by a bound of its own; at the bound it ends the
/// gateway and returns `ProviderError`. Behind an answer its gateway may end behind, the next call on that gateway first waits a bound of
/// the provider's own for the gateway's exit, so that call's whole bound is that wait and its own bound behind it.
/// A call that returns `ProviderError` fails its step, and `open` the case ahead of its first step (each call in turn, in
/// `each_sample_case_fails_on_a_provider_that_breaks_what_it_checks`). A case that fails at a step can read as not served,
/// with no reason, by the rule of [`Report::not_served`](crate::Report::not_served), wherever these pages say that it fails.
/// A provider in process refuses with
/// `malformed_request` each request whose [`Sent::line`] `decode_request` refuses, an extra member or a typed field
/// out of range alike, and each Find whose `candidates` its capabilities do not take: the same test fails a case
/// whose malformed Find or Read is answered.
///
/// Every source of a provider under test returns a seeded memory under the key its put returned, and a provider
/// whose sources keep keys of their own maps them to that key in its adapter. Behind the candidates the request
/// supplied, which a result equal to them in source, key and revision is, and which alone a source that takes
/// candidates returns, the run fails a result under a key no put returned, but for a statement that a `result` left where
/// the Find counts those ([`FindExpect::user_stated`](crate::FindExpect::user_stated)): the run reads each result of such a
/// Find and holds it to the Find's label and names. A result of `host_references` names a pair that stands, by the `write`s
/// that were `written`, for the workspace and the principal of the Find's binding, with no label and no provenance. The run
/// holds a memory the case hid, retired, erased or deleted,
/// one whose head lies past a field's bound, or one of a workspace the binding does not reach, out of every source by
/// that key. A memory that one principal wrote for itself is one the binding does not reach, but on a binding of version 2
/// for that principal. The run requires of each other result under version 2 a provenance of the memory's scope, author and
/// applicability, and none under version 1 or on a candidate; a Read's provenance holds the same three under version 2,
/// and the scope `workspace` with neither name under version 1. It takes any other result of `memory` only at a revision whose text lies within those bounds: the memory's
/// latest or, only where the answer reports `memory` as `stale`, the one it held when a store state last put a copy of
/// `memory` behind. The key and revision pairs of such results in one answer all fit the latest revisions, or all fit
/// those of that copy: the run compares the pairs, and does not see which state the provider searched. While the store
/// is lost to the gateway the run takes no such result of `memory`, none of `host_references` and none of a source that a
/// store state put behind, and no report of any of them as `partial` or `stale`. A result of an alias that a `reach` mapped
/// is held as one of `memory` with no copy is,
/// to the memories of the workspace the alias reaches, until an `end` names the alias: then it reaches none.
pub trait Provider {
    /// The identity of the build behind this provider, which the report names.
    fn build_identity(&self) -> String;

    /// The SHA-256 of the build's own program, `eidnara-host`, in 64 lower-case hexadecimal digits, which the report names
    /// beside the identity ([`Report::program`](crate::Report::program)). A provider that does not know the program keeps the
    /// default, and one that wraps another hands on the other's.
    fn program(&self) -> Option<String> {
        None
    }

    /// How many calls this provider has answered itself since it was made, in the place of a gateway that had ended with its
    /// daemon. The report holds what a run adds to it ([`Report::answered_in_place`](crate::Report::answered_in_place)). A
    /// provider that answers none keeps the default, and one that wraps another hands on the other's.
    fn answered_in_place(&self) -> usize {
        0
    }

    /// The places of the build's answers that this provider passed over, each once in the order of its first sighting,
    /// which the report lists behind the run ([`Report::passed_over`](crate::Report::passed_over)). A provider that passes
    /// over none keeps the default, and one that wraps another hands on the other's.
    fn passed_over(&self) -> Vec<String> {
        Vec::new()
    }

    /// Drops what the previous case left and opens a fresh, empty store for one case. `scan_bound` is the most
    /// rows of a binding's memory, or under version 2 of each source's and of the binding's own references, one Find counts ([`Case::scan_bound`](crate::Case::scan_bound)), or `None` for the
    /// provider's own setting.
    /// The contract leaves scan order to the provider. The release's bounded-scan cases require the latest write first,
    /// as version 2's bounded cases over `memory` do, and a correction to count as a write
    /// (`a_bounded_scan_reads_the_rows_latest_write_first`); `coverage-of-each-source` requires that each source of a Find
    /// is held to the bound alone. It leaves the order of
    /// matching records to the provider too, and the release's `host-records-*.json` cases require that of two such
    /// records the one that holds more distinct terms of the query stands first.
    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError>;

    /// Applies one setup statement. A put and a correction return the key and revision the provider gave the
    /// memory, a key within `KEY_BYTES` and a revision at most `MAX_REVISION`; a workspace, a retirement, an erase,
    /// a delete, a caution and a hide return `None`, and the suite fails a case whose put or correction returns `None`
    /// or a pair out of those bounds (`a_failed_case_names_the_rule_or_the_bound_its_provider_broke`). The suite sends a
    /// caution or a hide only once a Bind answer has listed Find on `CAUTIONED_SOURCE`; [`run_with_marks`](crate::run_with_marks) sends one once the first accepted Bind lists what else the case needs. An error of a statement that
    /// writes does not say that the store stands as it did: the write can have been applied, and a delete in part.
    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError>;

    /// Puts the store into a state a case asks for.
    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError>;

    /// Ends the lease that `work_id` names as its time running out does, with no wait: a later `result` under it is
    /// `expired`, and the parts of its piece wait to be leased again. A provider may end every other lease with it, as by a
    /// restart; no gateway is bound at the call. The default is the error of a provider that leases no work.
    fn lapse(&mut self, _work_id: &str) -> Result<(), ProviderError> {
        let provider = std::any::type_name::<Self>();
        Err(ProviderError(format!("{provider} ends no lease")))
    }

    /// Sends a Bind on the gateway, which starts at its first call and holds at most one binding. Each accepted Bind
    /// of a run issues a handle no earlier Bind of the run issued, and never `NO_BINDING`.
    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError>;

    /// Sends a `reach`, version 2's request, on the gateway. The default is the error of a provider that carries none,
    /// which fails the step of each `reach`; a provider of version 1 alone that does carry it refuses the line
    /// with `malformed_request`.
    fn reach(
        &mut self,
        _gateway: &str,
        _request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let provider = std::any::type_name::<Self>();
        Err(ProviderError(format!("{provider} carries no `reach`")))
    }

    /// Sends an `end`, version 2's request, on the gateway. The default and the refusal of version 1 alone are those of
    /// `reach`.
    fn end(
        &mut self,
        _gateway: &str,
        _request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        let provider = std::any::type_name::<Self>();
        Err(ProviderError(format!("{provider} carries no `end`")))
    }

    /// Sends a `write`, version 2's request, on the gateway. The default and the refusal of version 1 alone are those of
    /// `reach`. The run holds what is `written` as it holds a statement that `seed` stored, by the pair the answer names, and
    /// takes the binding's principal as the author of the revision. A `write` that took effect tells later ones under its
    /// workspace identity, principal and `write_id`, on a binding that allows them and over a store that stands: the same form,
    /// pair and content are answered as the first time and write nothing, and others are refused with `write_id_reused`. One
    /// that took no effect tells none: its `write_id` is free. The contract's section "A write sent again" has the whole rule,
    /// with the cases that no file of this crate holds. The source kind and the lineage of a record that a `put`
    /// starts are the provider's choice: the first Read that answers its content states them for every later one. Of
    /// `host_references` a `write_id` tells nothing. The run keeps each hand-in and each `retire` of it that is `written`, by the
    /// workspace identity, the principal and the key, and fails a later Find whose result is no pair that stands.
    fn write(
        &mut self,
        _gateway: &str,
        _request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let provider = std::any::type_name::<Self>();
        Err(ProviderError(format!("{provider} carries no `write`")))
    }

    /// Sends a `capture`, version 2's request, on the gateway. The default and the refusal of version 1 alone are those of
    /// `reach`. Each `work_id` that a `work` is answered is one that no earlier `work` of the run was answered, over every
    /// case, and never the suite's own, `conformance-no-lease`. The run seeks the text of each part that the case offered in a
    /// piece's `system` and `prompt`, as the case writes it, but the parts of an `offer` that is answered `malformed_request`,
    /// which it does not keep. A piece may hold that text where a part that was handed in under
    /// the same workspace, principal and host session as its binding's holds it, on whichever gateway, or a quotation of a
    /// `result` that was taken in its binding's memory. Else a piece that holds it fails: another workspace, principal or host
    /// session handed it in, or its `offer` was denied or refused. A piece whose `result` quotes parts holds one of the quotations, as
    /// [`infer`](Self::infer) says. The run does not weigh what else a piece holds.
    fn capture(
        &mut self,
        _gateway: &str,
        _request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        let provider = std::any::type_name::<Self>();
        Err(ProviderError(format!("{provider} carries no `capture`")))
    }

    /// Stands in for the host's model: writes the output that a model would answer to the leased piece where it says what
    /// `answer` states, in the form that this provider's `system` asks for: at most 131,072 bytes, and the same bytes for the
    /// same piece and answer, since a case may send a `result` twice. An empty `answer` is an output that the provider can read
    /// and that leaves no statement. Of any other, the run holds that one quotation at least stands in the piece's `system` or
    /// `prompt` as the case writes it, unescaped. The suite hands the output back in a `result`. The call reaches no gateway
    /// and no model. The default is the error of a provider that leases no work.
    fn infer(&mut self, _: &LeasedWork, _: &[Quotation]) -> Result<String, ProviderError> {
        let provider = std::any::type_name::<Self>();
        Err(ProviderError(format!("{provider} stands in for no model")))
    }

    /// Sends a Find on the gateway.
    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError>;

    /// Sends a Read on the gateway.
    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError>;

    /// Ends the gateway and the binding it holds. The suite closes only a gateway that a call of the case started
    /// and no close ended. Where the provider ended one that was never bound at a restart, or a bound one ended behind an
    /// answer that may have found the store lost, the close passes.
    fn close(&mut self, gateway: &str) -> Result<(), ProviderError>;

    /// The longest a client between the suite and this provider waits for the answer to a Bind, a `reach` or an `end`,
    /// since none of the three carries a deadline. The default, 120 s, stands above the real-build provider's bounds on a
    /// start and on a Bind's resends.
    fn bind_wait(&self) -> Duration {
        Duration::from_secs(120)
    }

    /// How long a step that expects `work` asks again where it is answered `idle`, since a provider may let a piece wait
    /// before it leases it again. The run pauses 100 ms ahead of each further ask and starts none past the wait, so one of no
    /// more than that asks once, as the default does.
    fn work_wait(&self) -> Duration {
        Duration::ZERO
    }
}

/// What `open` tells the suite about the store it opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    /// An absolute directory under which the case's directory names stand: the suite gives a directory `d` the
    /// path `<root>/d`, the same path for every workspace that names `d`. It holds at most [`MAX_ROOT_BYTES`] and no
    /// NUL byte, or the case fails before its first step
    /// (`a_provider_root_out_of_bounds_fails_every_case_before_any_step`).
    pub root: String,
}

/// A setup statement, with the case's names turned into the values the provider sees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Statement {
    /// A workspace the case's Binds will name. With `existing_project`, the workspace is the existing project at
    /// `directory`, and its memory is that project's. The provider makes `directory` exist, as a project the
    /// product's integrations would bind, unless `resolves` is false: then it leaves the path absent. Where
    /// `has_repository` is false, the directory it makes holds no `.git` entry, and none above it does, or the statement
    /// fails: [`make_directory`] is both. The run does not see which directory a provider made.
    Workspace {
        workspace: String,
        directory: Option<String>,
        existing_project: bool,
        resolves: bool,
        has_repository: bool,
    },
    /// A new memory of the workspace.
    Put { workspace: String, memory: Memory },
    /// A correction of the memory stored under this pair: it keeps the memory's key, workspace, category, writer,
    /// lineage and author, and whose own it is, takes new text and gives the memory a revision it never held, and `seed` returns that key with
    /// that revision. `changed.json` fails on a stub that gives it another key, and on one that keeps its revision
    /// (`a_failed_case_names_the_rule_or_the_bound_its_provider_broke`), and reads the corrected text with the put's
    /// category, writer and lineage.
    Correct {
        key: String,
        revision: u64,
        summary: String,
        rationale: String,
    },
    /// The retirement of the memory stored under this pair.
    Retire { key: String, revision: u64 },
    /// An operator's erase of the memory stored under this pair, which no principal keeps for itself. The provider
    /// answers once the act is complete by the measure of its store, and an act that does not get there is an error. Each
    /// binding then finds and reads the memory as behind a retirement, which it can also do ahead of that.
    Erase { key: String, revision: u64 },
    /// An operator's delete of the memory of a workspace that is no existing project: an erase of each of its memories,
    /// those that a principal keeps for itself among them, and of no other workspace's. It takes each reference that was
    /// handed in for the workspace too, whose order stands as behind a `retire`. It is complete as an erase is.
    Delete { workspace: String },
    /// The memory stored under this pair is served with this caution from here on, until a correction makes it a
    /// fresh record. A memory with no stated caution carries the label the provider gives it.
    Caution {
        key: String,
        revision: u64,
        caution: Caution,
    },
    /// The memory stored under this pair is hidden from every binding: no Find returns it or gives it a place, and
    /// a Read of its pair answers as one of an unwritten key does.
    Hide { key: String, revision: u64 },
}

impl Statement {
    /// A workspace with no directory, which is no existing project.
    #[must_use]
    pub fn workspace(id: &str) -> Self {
        Self::Workspace {
            workspace: id.to_owned(),
            directory: None,
            existing_project: false,
            resolves: true,
            has_repository: true,
        }
    }
}

/// Makes a directory that a workspace statement resolves, with a `.git` entry in it or with none. One stated with none has
/// none above its real path either, or this fails, since the nearest one would name the project in the directory's place. It
/// looks once, so an entry made later is not seen.
pub fn make_directory(directory: &str, has_repository: bool) -> Result<(), ProviderError> {
    let failed = |cause: std::io::Error| ProviderError(format!("{directory:?}: {cause}"));
    let directory = Path::new(directory);
    if has_repository {
        return std::fs::create_dir_all(directory.join(".git")).map_err(failed);
    }
    std::fs::create_dir_all(directory).map_err(failed)?;
    let real = directory.canonicalize().map_err(failed)?;
    match real.ancestors().find(|at| at.join(".git").exists()) {
        None => Ok(()),
        Some(at) => Err(ProviderError(format!(
            "{at:?} holds a .git entry, so {real:?} is no directory without a repository: choose a root outside every checkout"
        ))),
    }
}

/// A caution a store serves a memory with, as a case states it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Caution {
    Outdated,
    Disputed,
}

impl Caution {
    /// The label an answer carries for a memory under this caution.
    #[must_use]
    pub fn label(self) -> Label {
        match self {
            Self::Outdated => Label::Outdated,
            Self::Disputed => Label::Disputed,
        }
    }
}

/// A memory's text and its writer, as a put states them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    /// The text a Read of the memory answers.
    pub content: MemoryContent,
    /// The kind of writer that recorded the memory, as the writer named it, which a Read's provenance answers as the
    /// memory's source kind. The release case files name source kinds the product stores: `assistant` for a memory
    /// tool's write, `user` for a user's mark.
    pub writer: String,
    /// The lineage name the writer chose, which a Read's provenance answers as it stands.
    pub lineage: String,
    /// The principal in whose name the memory is written, which an answer of version 2 names as its author.
    pub author: Option<String>,
    /// Whether the author alone finds and reads the memory, under version 2 alone, and it applies to that principal.
    pub own: bool,
    /// Whether a Find and a Read say `lapsed` of the memory, until a correction.
    pub lapsed: bool,
}

impl Memory {
    /// Why no provider takes the memory as a put, where none does. A build of this product says `lapsed` of what its
    /// capture keeps alone, so a put of it that another writer makes would read one way on a provider that answers the
    /// statement and another way on a build.
    #[must_use]
    pub fn refused(&self) -> Option<&'static str> {
        let Self {
            content,
            writer,
            lineage,
            author,
            own,
            lapsed,
        } = self;
        let is_of_capture = (&**writer, &**lineage) == ("assistant", "memory_capture")
            && content.category != "FINDING"
            && !content.category.trim().is_empty();
        let fits = |text: &str| text.len() <= MAX_TEXT_FIELD_BYTES;
        if *own && author.is_none() {
            Some(OWN_WITHOUT_AUTHOR)
        } else if *lapsed && !is_of_capture {
            Some(LAPSED_OF_ANOTHER)
        } else if !*lapsed && states_a_record(&content.rationale) {
            Some(STATES_A_RECORD)
        } else if *lapsed && fits(&content.rationale) && !fits(&self.seeded_rationale()) {
            Some(LAPSED_PAST_A_BOUND)
        } else {
            None
        }
    }

    /// The rationale that a build of this product is seeded with: for a memory that has lapsed the record that its capture
    /// keeps of work that was ended, of which a Read answers the quotation alone.
    #[must_use]
    pub fn seeded_rationale(&self) -> String {
        let said = &self.content.rationale;
        if !self.lapsed {
            return said.clone();
        }
        let end = json!({"memory": "mem_later", "session": "s"});
        json!({"source": "memory_capture", "lifetime": "current_work", "quote": said, "ended_by": end})
            .to_string()
    }
}

/// What a put of a lapsed memory is refused with where another than capture would have written it.
const LAPSED_OF_ANOTHER: &str = "a lapsed memory has the writer `assistant`, the lineage `memory_capture` and a category that is neither blank nor `FINDING`";

/// What a put of a lapsed memory is refused with whose rationale is within a text field's bound and whose record is not.
const LAPSED_PAST_A_BOUND: &str =
    "the record that a build is seeded with for a lapsed memory passes a text field's bound";

/// Whether the text has the form of the record that the product's capture keeps of a memory: a JSON object whose member
/// `source` is the string `memory_capture`.
pub(crate) fn states_a_record(rationale: &str) -> bool {
    let text: Option<Map<String, Value>> = serde_json::from_str(rationale).ok();
    text.is_some_and(|text| text.get("source").is_some_and(|it| it == "memory_capture"))
}

/// What a put and a correction are refused with whose rationale a build would read as such a record: it answers what was
/// said in it and, of one that tells of ended work, says `lapsed`, which a case states by that member.
pub(crate) const STATES_A_RECORD: &str = "a rationale in the form of capture's record reads as another text on a build; `lapsed` states a memory of ended work";

/// What a put that keeps a memory for one principal is refused with where it names none.
pub(crate) const OWN_WITHOUT_AUTHOR: &str = "a principal's own memory names its author";

/// What an erase of a memory that a principal keeps for itself is refused with.
pub(crate) const ERASES_NO_OWN: &str =
    "the memory is one principal's own, and an erase names no principal";

/// What a delete of any other workspace is refused with: every workspace that maps a project shares its memory.
pub(crate) const DELETES_NO_PROJECT: &str =
    "a delete names a stated workspace that is no existing project";

/// The key and revision a provider gave a memory when it stored a statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    pub key: String,
    pub revision: u64,
}

/// A state a case puts the store into. The derived-state lag needs the capability it names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum StoreState {
    /// The store cannot be reached until a [`Restarted`](Self::Restarted) behind it: every Find, Read and allowed `write`
    /// or `capture` that would reach it answers `unavailable`, a Bind or a `reach` that passes the checks ahead of the
    /// store is refused with `daemon_unreachable`, and a statement that writes a memory is an error of the provider, which
    /// holds no store to write to.
    Unavailable,
    /// The store stops and comes back in this one step, or comes back alone where it is
    /// [`Unavailable`](Self::Unavailable), with every record, pair, caution, hide, retirement, erase, delete and part
    /// handed in as it stood, each reference and the last order of each key of one, also of a retired one, what tells a
    /// `write` of `memory` sent again, and each source that was behind still behind. Every lease
    /// ends with it, and the parts of its piece wait again. To a gateway that was bound and is not closed, also behind an
    /// `end` of its binding, the store stays lost until its `close`: its Finds and Reads answer as behind
    /// [`Unavailable`](Self::Unavailable), and a Bind on its name is refused with `already_bound`. The loader refuses a
    /// `reach`, an `end`, a `write` or a `capture` on it, and a Bind behind a Find or a Read that it sent to the lost store,
    /// at which it may have ended. A Bind on another gateway is answered as at a store that stands. A provider may keep a
    /// gateway that was never bound across the step or end it there, and a later call on its name and its `close` pass
    /// either way. The run sees that the store stopped only in what a gateway bound ahead of the step answers behind it, so
    /// a provider holds that by a test of its own.
    Restarted,
    /// The derived state that serves this source is behind its records: from here on the source answers from a
    /// copy of the records as they stood. A copied record that the binding may no longer see, retired, hidden, erased or
    /// deleted since the copy, is removed before the scan bound, the ranking and the cut, so it takes no place and sets no
    /// gap; Find matches corrected records by their copied text and returns each match with the label the store
    /// assigns at response time. Freshness is a comparison made at each Find whose query holds a term, of keys and
    /// revisions alone: the answer says `stale` where the keys and revisions of the binding's own visible records
    /// differ from the copy's at that Find, and `current` where they are equal, so a caution, which changes neither,
    /// leaves a copy current. A Find with no term reads no record and answers `current`.
    Behind { source: String },
    /// The store answers nothing until a [`Resumed`](Self::Resumed) behind it, and is not lost: each binding and record
    /// stands. A lease's time runs on, so the loader takes no pause while one may stand. A Find with a term, a Read or an
    /// allowed `write` that meets it is answered at its own `deadline_ms` as the
    /// contract's deadline rules give where no page was read: each source of records `unavailable` with no result of it, a
    /// Read and a `write` `unavailable`. The run holds each to that answer and not to the instant at which it came. Whether
    /// such a `write` took effect stays open until the same one is sent again
    /// behind the release. The loader takes a case to a paused store for these three alone, and refuses one that ends
    /// there. A provider that cannot pause fails the step, which the report then names.
    Paused,
    /// The paused store answers again: the next answers are those of the next requests, and nothing of a request that
    /// met the pause comes under its request id or any other.
    Resumed,
}

/// A request as the suite sends it: the contract's typed request, and members that the contract does not
/// define, which a case adds to the request object to see it refused.
#[derive(Debug, Clone, PartialEq)]
pub struct Sent<T> {
    pub request: T,
    /// Members the line's request object holds besides the request's own fields. [`Sent::line`] panics on one
    /// that shares a name with a field of the request, so the typed request and the line agree on every field.
    pub extra: Map<String, Value>,
}

/// A `capture` as the suite sends it. Its form is JSON and no request of the contract, so that a part can lack an author,
/// state two in a list or hold a word the contract does not define: a provider decodes [`SentCapture::line`].
/// A part goes through a map, so no case sends one that holds `by` twice; the contract crate's own tests refuse that line.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SentCapture {
    pub request_id: String,
    pub handle: String,
    pub deadline_ms: u32,
    /// The form's one member, as it stands on the line.
    #[serde(flatten)]
    pub form: Map<String, Value>,
}

impl SentCapture {
    /// The request line, with its newline, as a gateway reads it.
    pub fn line(&self) -> Vec<u8> {
        let mut line = json!({"capture": self}).to_string().into_bytes();
        line.push(b'\n');
        line
    }

    /// The parts of a well-formed `offer`, and none for any other form.
    pub fn parts(&self) -> Vec<Part> {
        let offer = self.form.get("offer").cloned();
        let offer = offer.and_then(|offer| serde_json::from_value::<OfferForm>(offer).ok());
        offer.map_or_else(Vec::new, |offer| offer.parts)
    }
}

pub(crate) const BIND_FIELDS: [&str; 9] = [
    "request_id",
    "versions",
    "workspace",
    "principal",
    "host_session",
    "sources",
    "operations",
    "directory",
    "existing_project",
];
const REACH_FIELDS: [&str; 3] = ["request_id", "handle", "sources"];
const END_FIELDS: [&str; 3] = ["request_id", "handle", "source"];
const WRITE_FIELDS: [&str; 9] = [
    "request_id",
    "handle",
    "source",
    "write_id",
    "deadline_ms",
    "put",
    "correct",
    "retire",
    "refer",
];
pub(crate) const FIND_FIELDS: [&str; 7] = [
    "request_id",
    "handle",
    "query",
    "sources",
    "limit",
    "deadline_ms",
    "candidates",
];
pub(crate) const READ_FIELDS: [&str; 6] = [
    "request_id",
    "handle",
    "source",
    "key",
    "revision",
    "deadline_ms",
];

impl Sent<BindRequest> {
    /// The request line, with its newline, as a gateway reads it.
    ///
    /// # Panics
    ///
    /// When an extra member shares a name with a field of the request.
    #[track_caller]
    pub fn line(&self) -> Vec<u8> {
        line(
            &Request::Bind(self.request.clone()),
            &self.extra,
            &BIND_FIELDS,
        )
    }
}

impl Sent<ReachRequest> {
    /// The request line, with its newline, as a gateway reads it.
    ///
    /// # Panics
    ///
    /// When an extra member shares a name with a field of the request.
    #[track_caller]
    pub fn line(&self) -> Vec<u8> {
        line(
            &Request::Reach(self.request.clone()),
            &self.extra,
            &REACH_FIELDS,
        )
    }
}

impl Sent<EndRequest> {
    /// The request line, with its newline, as a gateway reads it.
    ///
    /// # Panics
    ///
    /// When an extra member shares a name with a field of the request.
    #[track_caller]
    pub fn line(&self) -> Vec<u8> {
        line(
            &Request::End(self.request.clone()),
            &self.extra,
            &END_FIELDS,
        )
    }
}

impl Sent<WriteRequest> {
    /// The request line, with its newline, as a gateway reads it.
    ///
    /// # Panics
    ///
    /// When an extra member shares a name with a field of the request.
    #[track_caller]
    pub fn line(&self) -> Vec<u8> {
        line(
            &Request::Write(self.request.clone()),
            &self.extra,
            &WRITE_FIELDS,
        )
    }
}

impl Sent<FindRequest> {
    /// The request line, with its newline, as a gateway reads it.
    ///
    /// # Panics
    ///
    /// When an extra member shares a name with a field of the request.
    #[track_caller]
    pub fn line(&self) -> Vec<u8> {
        line(
            &Request::Find(self.request.clone()),
            &self.extra,
            &FIND_FIELDS,
        )
    }
}

impl Sent<ReadRequest> {
    /// The request line, with its newline, as a gateway reads it.
    ///
    /// # Panics
    ///
    /// When an extra member shares a name with a field of the request.
    #[track_caller]
    pub fn line(&self) -> Vec<u8> {
        line(
            &Request::Read(self.request.clone()),
            &self.extra,
            &READ_FIELDS,
        )
    }
}

#[track_caller]
fn line(request: &Request, extra: &Map<String, Value>, names: &[&str]) -> Vec<u8> {
    if let Some(member) = extra.keys().find(|member| names.contains(&member.as_str())) {
        panic!("the extra member {member:?} names a field of the request");
    }
    let mut value = serde_json::to_value(request).expect("a request encodes");
    let fields = (value.as_object_mut())
        .and_then(|operation| operation.values_mut().next())
        .and_then(Value::as_object_mut)
        .expect("a request encodes as one operation member whose value is an object");
    fields.extend(extra.clone());
    let mut line = serde_json::to_vec(&value).expect("a JSON value encodes");
    line.push(b'\n');
    line
}

/// A provider that could not do what the suite asked; the step it served fails with this message, or the case ahead of its
/// first step where `open` returned it. The suite opens the
/// failure with "the provider failed: ", unless the message opens "the program failed: ", as each failure does that
/// `ThroughProgram` finds in its client's program, or "the suite's far end failed: ", as that of a Bind does which was
/// bound at a version that the far end behind a client does not carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderError(pub String);

/// How the message of a failure opens that a client's program made and no provider.
pub(crate) const PROGRAM_FAILED: &str = "the program failed: ";

/// How the message of a failure opens that is the own one of the suite's far end behind a client, and no provider's.
pub(crate) const FAR_END_FAILED: &str = "the suite's far end failed: ";

impl fmt::Display for ProviderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ProviderError {}
