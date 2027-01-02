//! Find over the memory of each source its binding reaches: a scan of the daemon's ungated read of each source, one
//! behind another at one pinned snapshot, which asks each page
//! for the best of the memory rows whose served or answered text holds a term it takes from the query ([`scan_query`])
//! and stops once the rows it holds are settled,
//! the expiry rule, the reference ranking over those terms, one cut of the sources' rows at the limit, and for each
//! source with a row in it a chain lookup that maps
//! each result to its key and its head's caution, with further lookups for the ids one left `unresolved` behind its
//! first id,
//! at most one lookup for each result in all, the order of equal rows by their keys on a version 2 binding, whose first
//! lookup also names the rows equal to the last one of the cut,
//! and a read of the results' heads at the tip that leaves out a record
//! hidden since the scan read it and gives each result its label ([`Payload::label`]). Beside it stands the ranking of the
//! candidates a request carries ([`candidates`]), and
//! [`ranking`] makes one list of the two. The references of a host stand in it as candidates do, each read from the daemon's
//! rows of the binding's principal ([`read_references`]). Read shares the decoded answers, the rule of the rows the contract serves, the
//! texts a payload answers ([`Payload::answered`]) and the budgeted calls.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use context_core::redaction::first_redaction_token;
use portable_contract::{
    Attribution, Candidate, Counted, Coverage, FindRequest, FindResult, Freshness, Gap,
    HOST_REFERENCES_SOURCE, KEY_BYTES, Label, MAX_CANDIDATE_FIELDS, MAX_QUERY_BYTES,
    MAX_REFERENCE_FIELDS_TOTAL_BYTES, MAX_REVISION, NAME_BYTES, ScannedRow, Scope, TermMatcher,
    expired, query_terms, rank_counted,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::route::{Best, CallFailed, Daemon, Matching, NextPage, Rows};
use crate::{AVAILABLE, MEMORY_DOMAIN};

/// The scan bound a gateway has unless it is given another: a scan counts at most this many rows of the binding's
/// memory whose served or answered text holds a term it takes from its query, and stops at the next one, with
/// `scan_bound` unless the rows it holds are settled against that row. The references that a Find reads are counted by
/// themselves against it, and the next one behind it always sets the gap.
pub const DEFAULT_SCAN_BOUND: usize = 131_072;

/// The most rows one page of the daemon's read holds.
const PAGE_ROWS: usize = 8_192;

/// The most rows the first page of a scan asks for where the daemon does not rank it. Each page behind it asks for
/// twice as many as the page before it, up to [`PAGE_ROWS`], so a scan that settles early has read short pages and a
/// long one reads few.
const FIRST_PAGE_ROWS: usize = 512;

/// The most ids the daemon takes in one chain lookup, its `MAX_CHAIN_IDS`: so the most rows of one source, those of the
/// cut and those equal to the last of them, whose keys decide which of the equal ones a cut takes.
const LOOKUP_IDS: usize = 64;

/// The largest `room` a page can be asked with, 2^53 - 1.
const MAX_ROOM: u64 = (1 << 53) - 1;

const DECISION: &str = "decision";

/// The daemon's domain of the references that hosts handed in, and the source kind of its rows, by which one is told from a
/// row that a caller of an earlier build stored in the domain. Section 7.22 of `docs/host-wire-protocol.md` states both.
const REFERENCES_DOMAIN: &str = "host-references";
const REFERENCE_KIND: &str = "host_reference";

/// A term that finds each reference whose fields a page does not show: one that was retired or handed in again since the
/// page's state has the summary `[redacted:operator]`, and one that the running scan masks the rationale
/// `<REDACTED:secret>`. Sections 7.16 and 7.22 of that document state both.
const WITHHELD_TERM: &str = "redacted";

/// Whether a page can have masked `key`: nothing tells a mark of the page's from one that the key held as it was handed in.
pub(crate) fn is_masked(key: &str) -> bool {
    first_redaction_token(key).is_some()
}

/// The words a Find leaves out of a query's terms by the rule of [`scan_query`]: those of Apache Lucene's
/// `EnglishAnalyzer.ENGLISH_STOP_WORDS_SET` without `a`, which is too short to be a term. A term is found inside
/// longer words too (`in` in `main`, `or` in `store`), so most memories hold one of these, and a scan for a question
/// would be served most of the store for them.
const STOP_WORDS: [&str; 32] = [
    "an", "and", "are", "as", "at", "be", "but", "by", "for", "if", "in", "into", "is", "it", "no",
    "not", "of", "on", "or", "such", "that", "the", "their", "then", "there", "these", "they",
    "this", "to", "was", "will", "with",
];

/// The one string whose terms a Find's scan counts and asks its pages for: the terms of `query` that are no word of
/// [`STOP_WORDS`], joined by spaces. It is `query` itself where no such term stands, so the list leaves no query
/// without a term, and where the joined terms pass [`MAX_QUERY_BYTES`], which lowering can make of a shorter query and
/// the daemon's read refuses.
fn scan_query(query: &str) -> String {
    let mut terms = query_terms(query);
    terms.retain(|term| !STOP_WORDS.contains(&term.as_str()));
    let kept = terms.join(" ");
    if kept.is_empty() || kept.len() > MAX_QUERY_BYTES {
        query.to_owned()
    } else {
        kept
    }
}

/// The instant a request was received: on the gateway's clock, where its deadline starts, and as wall time, which
/// decides what has expired and dates the parts of an `offer`: the daemon queues none that is dated not later than the last
/// change of the user's file, whatever it changed, than the time that capture came on again, or than the bound project's
/// last restore from an archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Received {
    pub at: Instant,
    /// Milliseconds since 1970-01-01T00:00:00Z.
    pub unix_ms: u64,
}

impl Received {
    /// The instant a request is received, read now. The deadline's clock is read first, so the budget starts before
    /// wall time is sampled for expiry. Wall time is the milliseconds since `UNIX_EPOCH`: 0 for a clock set before
    /// it, and `u64::MAX` for a count that does not fit.
    pub fn now() -> Self {
        let at = Instant::now();
        let unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| {
                u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
            });
        Self { at, unix_ms }
    }
}

/// One Find under work: its request, the instant it was received, and the terms of its query, made once, so a
/// candidate and a memory are counted against the same ones.
pub(crate) struct Query<'a> {
    request: &'a FindRequest,
    received: Received,
    /// The candidates to search, `None` where the Find searches none of the request's.
    candidates: Option<&'a [Candidate]>,
    /// Whether two equal memories of one source stand in the order of their keys, as version 2 of the contract orders
    /// them; on a version 1 binding they stand in the order of their object ids.
    orders_by_key: bool,
    terms: OnceLock<(String, TermMatcher)>,
}

impl<'a> Query<'a> {
    pub(crate) fn new(
        request: &'a FindRequest,
        received: Received,
        candidates: Option<&'a [Candidate]>,
        orders_by_key: bool,
    ) -> Self {
        Self {
            request,
            received,
            candidates,
            orders_by_key,
            terms: OnceLock::new(),
        }
    }

    /// The string of [`scan_query`] and the matcher of its terms. A query of many terms takes a table to count them, so
    /// a Find whose budget is spent does not ask for them.
    fn terms(&self) -> &(String, TermMatcher) {
        self.terms.get_or_init(|| {
            let query = scan_query(&self.request.query);
            let matcher = TermMatcher::new(&query);
            (query, matcher)
        })
    }

    fn limit(&self) -> usize {
        usize::try_from(self.request.limit).unwrap_or(usize::MAX)
    }

    /// The rows of `memories` that a scan holds, in rank order: the best `limit` and, where equal memories stand in the
    /// order of their keys, each one behind them that is equal to the last, up to one row more than [`LOOKUP_IDS`] in
    /// all. That one row stands for every further equal one: no lookup takes so many, so [`search`] answers none of them.
    fn kept(&self, memories: Vec<Memory>) -> Vec<Memory> {
        let most = if self.orders_by_key {
            LOOKUP_IDS + 1
        } else {
            self.limit()
        };
        let mut kept = best(most, memories, |memory| (memory, &memory.object_id));
        let last = kept.iter().take(self.limit()).next_back();
        if let Some(last) = last.map(Memory::standing) {
            kept.retain(|memory| memory.standing() >= last);
        }
        kept
    }
}

/// The clock the gateway measures its deadlines on.
pub(crate) type Clock = std::sync::Arc<dyn Fn() -> Instant + Send + Sync>;

/// A page of `kernel.read`, with the members the scan uses; the others are ignored. An answer that holds no page,
/// as one whose state is not available, does not decode.
#[derive(Deserialize)]
pub(crate) struct Page {
    state: State,
    known_as_of: u64,
    /// The store's newest commit, 0 where it has none or the route's memory is off.
    #[serde(default)]
    tip: u64,
    pub(crate) rows: Vec<Row>,
    pub(crate) truncated: bool,
    /// The position a truncated page of a scan answers to read on from.
    #[serde(default)]
    next: Option<Position>,
    /// How many rows a scan counts on a ranked page, which holds the best of them.
    #[serde(default)]
    ranked: Option<u64>,
    /// In place of `ranked`, a number no smaller than it, with records the binding may not see among it: it is for the
    /// scan's own arithmetic, and no answer is made from it.
    #[serde(default)]
    ranked_at_most: Option<u64>,
}

/// A place in serving order, as `kernel.read` answers one in `next`.
#[derive(Deserialize)]
struct Position {
    created_commit_seq: u64,
    object_id: String,
}

/// Whether the place of the commit `seq` and the object `id` stands behind the position `after` in serving order,
/// `created_commit_seq` descending and then `object_id` ascending; every place does where `after` is `None`.
fn behind(seq: u64, id: &str, after: Option<(u64, &str)>) -> bool {
    after.is_none_or(|(after_seq, after_id)| seq < after_seq || (seq == after_seq && id > after_id))
}

#[derive(Deserialize)]
struct State {
    kind: String,
    #[serde(default)]
    reason: Option<String>,
}

#[derive(Deserialize)]
struct Refusal {
    state: State,
}

fn refuses_root(body: &[u8]) -> bool {
    serde_json::from_slice::<Refusal>(body).is_ok_and(|answer| {
        answer.state.kind == "invalid" && answer.state.reason.as_deref() == Some("project_mismatch")
    })
}

#[derive(Deserialize)]
pub(crate) struct Row {
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) decision: Option<Decision>,
    pub(crate) labeled: bool,
    pub(crate) object: Object,
    /// The scope the row stands under.
    pub(crate) scope_id: String,
    /// The row's mark on the surface read: `visible`, `labeled` or `hidden`.
    pub(crate) visibility: String,
}

#[derive(Deserialize)]
pub(crate) struct Decision {
    pub(crate) decision_kind: String,
    pub(crate) payload: Payload,
}

/// The texts of a decision as the daemon serves them, which no code outside this module reads: [`Payload::answered`]
/// gives the texts a caller gets, and [`Source::take_attribution`] the two stored names.
#[derive(Deserialize)]
pub(crate) struct Payload {
    summary: String,
    rationale: String,
    #[serde(default, deserialize_with = "crate::seed::present")]
    author: Option<String>,
    #[serde(default, deserialize_with = "crate::seed::present")]
    applies_to: Option<String>,
}

impl Payload {
    /// The summary, and the rationale that Read answers and Find matches: what was said ([`said`]) for a rationale
    /// that is a capture's record, and every other one as served, a record that is no whole JSON object any more
    /// among them.
    pub(crate) fn answered(self) -> (String, String) {
        let rationale = said(&self.rationale).unwrap_or(self.rationale);
        (self.summary, rationale)
    }

    /// The label of a memory whose head holds the payload, in a row that is `labeled` as given, by the `caution` that
    /// the lookup of its key read. It is the caution, but for `inferred` on a labeled row whose record says that it
    /// holds no longer ([`Payload::is_past`]): that is `outdated`. `inferred` is the word of a labeled head of which
    /// the store says no more than that it is not approved, so the record says more; `disputed` and `outdated` are
    /// marks of the store's own and stay, and a head with no caution gets none.
    pub(crate) fn label(&self, labeled: bool, caution: Option<Label>) -> Option<Label> {
        match caution {
            Some(Label::Inferred) if labeled && self.is_past() => Some(Label::Outdated),
            _ => caution,
        }
    }

    /// Whether the rationale is a capture's record ([`captured`]) of what holds no longer. One form is work in
    /// progress that ended: its `lifetime` is the string `current_work`, and its `ended_by` an object with a string
    /// `memory` and a string `session`. The other is a statement that a later one changed: its `changed_by` is an
    /// object with the `effect` `replaced` or `moot`, a string `session` and a string `message`, whether or not it
    /// names a memory.
    ///
    /// The daemon's capture writes both (`Rewrite::Ended` and `Rewrite::Changed` in its `memory_capture.rs`), and the
    /// plugins' search reads the same members (`workInProgressOf` and `changeOf` in `kernel-memory-search.ts`), but
    /// that `changeOf` asks for no `source`. It also asks for capture's lineage and source kind, and for a kind that
    /// is neither a finding nor a rejected approach. The gateway goes by the form alone, as the contract's item
    /// states, so the form is no proof that capture wrote the row.
    fn is_past(&self) -> bool {
        let Some(record) = captured(&self.rationale) else {
            return false;
        };
        let text = |of: &Members<'_>, name: &str| member::<String>(of, name);
        let has =
            |of: &Members<'_>, names: [&str; 2]| names.iter().all(|it| text(of, it).is_some());
        let is_ended = |end: Members<'_>| {
            has(&end, ["memory", "session"])
                && text(&record, "lifetime").is_some_and(|it| it == "current_work")
        };
        let is_changed = |change: Members<'_>| {
            has(&change, ["session", "message"])
                && text(&change, "effect").is_some_and(|it| it == "replaced" || it == "moot")
        };
        member(&record, "ended_by").is_some_and(is_ended)
            || member(&record, "changed_by").is_some_and(is_changed)
    }
}

/// The members of a JSON object, each as its own JSON text.
type Members<'a> = BTreeMap<String, &'a RawValue>;

/// The member `name` of `members`, where it stands and decodes as a `T`.
fn member<'a, T: Deserialize<'a>>(members: &Members<'a>, name: &str) -> Option<T> {
    serde_json::from_str(members.get(name)?.get()).ok()
}

/// The members of a `rationale` that is a capture's record, as [`said`] tells one, and `None` for every other.
fn captured(rationale: &str) -> Option<Members<'_>> {
    let record: Members<'_> = serde_json::from_str(rationale).ok()?;
    (member::<String>(&record, "source")? == "memory_capture").then_some(record)
}

/// What was said, for a `rationale` that is the record the product's capture keeps of a memory: a JSON object
/// whose member `source` is the string `memory_capture`. It is the record's `lead` and `quote`, each where it decodes
/// as a string, joined by ` […] `, the mark the daemon delivers the two with (its `SPAN_BREAK`), and the empty string
/// where neither does. `None` for every other rationale.
///
/// The record alone decides, not the row's lineage or source kind: the daemon's matching page is handed a decision's
/// payload alone and tests this text beside the served one (`Matching::count` in the daemon's
/// `kernel_routes/read.rs`), so one rule that reads nothing else serves the page and Read. Section 7.13 of
/// `docs/host-wire-protocol.md` states the rule for that page and changes with it. Each of the
/// three members is decoded from its own JSON text and the others are not, so no other member's value decides
/// whether the record is one.
pub fn said(rationale: &str) -> Option<String> {
    let record = captured(rationale)?;
    let text = |name: &str| member::<String>(&record, name);
    let said: Vec<String> = ["lead", "quote"].into_iter().filter_map(text).collect();
    Some(said.join(" [\u{2026}] "))
}

#[derive(Deserialize)]
pub(crate) struct Object {
    pub(crate) created_commit_seq: u64,
    pub(crate) domain_id: String,
    pub(crate) object_id: String,
    pub(crate) object_kind: String,
    pub(crate) sensitivity: String,
    pub(crate) source_id: String,
    pub(crate) source_kind: String,
    pub(crate) source_revision: i64,
}

impl Page {
    /// The shape every page has, a scan's and a read by id alike: the state is `available`, the page holds no more
    /// rows than the read route serves in one, `known_as_of` fits the daemon's signed
    /// sequence, a page at 0, where no record stands, is whole and holds no row, a row carries a decision exactly when its
    /// object is one, and no row was created after the state the page was read at. [`Page::counts_fit`] holds a count to it.
    fn well_formed(&self) -> bool {
        self.state.kind == AVAILABLE
            && self.rows.len() <= PAGE_ROWS
            && i64::try_from(self.known_as_of).is_ok()
            && (self.known_as_of > 0 || self.is_empty_at(0))
            && self.rows.iter().all(|row| {
                (row.object.object_kind == DECISION) == row.decision.is_some()
                    && row.object.created_commit_seq <= self.known_as_of
            })
    }

    /// Whether the page is the whole answer: it is not truncated and names no position to read on from.
    pub(crate) fn is_whole(&self) -> bool {
        !self.truncated && self.next.is_none()
    }

    /// Whether the page is whole, holds no row and stands at `seq`. At 0 it is the page of a route whose memory
    /// is off, or of a store ahead of its first commit.
    fn is_empty_at(&self, seq: u64) -> bool {
        let is_at = self.known_as_of == seq && (seq > 0 || self.tip == 0);
        is_at && self.rows.is_empty() && self.is_whole()
    }

    /// Whether the page continues a scan after the position `after` names: its `known_as_of` equals `after.as_of`,
    /// and its rows follow that position and each other in serving order ([`behind`]). A first page, with `after` as
    /// `None`, needs its rows in serving order alone.
    fn follows(&self, after: Option<&NextPage>) -> bool {
        if after.is_some_and(|next| next.as_of != self.known_as_of) {
            return false;
        }
        let mut previous = after.map(NextPage::position);
        self.rows.iter().all(|row| {
            let (seq, id) = (row.object.created_commit_seq, row.object.object_id.as_str());
            let ordered = behind(seq, id, previous);
            previous = Some((seq, id));
            ordered
        })
    }

    /// Whether the count of a page asked for its best `top` rows, told `room`, agrees with the rows it holds and with
    /// where it ends. With an exact count the page holds the lesser of the count and `top`. An upper bound is at most
    /// `room`, which is not 0, and is 0 on a page at 0, and the page holds at most the lesser of it and `top`. A page does not carry both, and one
    /// that carries either holds only rows a scan counts ([`Row::ranks`]) and names no row in its `next`. A page with no
    /// count, which the daemon served as one asked without `top`, has nothing to agree with.
    fn counts_fit(&self, top: usize, room: u64) -> bool {
        let (rows, top) = (self.rows.len() as u64, top as u64);
        let count_fits = match (self.ranked, self.ranked_at_most) {
            (None, None) => return true,
            (Some(count), None) => rows == count.min(top),
            (None, Some(0)) => rows == 0 && room > 0,
            (None, Some(count)) => rows <= count.min(top) && count <= room && self.known_as_of > 0,
            (Some(_), Some(_)) => false,
        };
        count_fits
            && self.rows.iter().all(Row::ranks)
            && (self.next.as_ref()).is_none_or(|next| next.object_id.is_empty())
    }

    /// The count of a page asked for its best `top` rows, where it holds them and counted more: it left out rows that a
    /// scan may count. A page that holds fewer left none out.
    fn cut(&self, top: usize) -> Option<u64> {
        let count = self.ranked.or(self.ranked_at_most);
        count.filter(|&count| self.rows.len() == top && count > top as u64)
    }

    /// Whether the page's end says two things: it is truncated and gives no position that `next`, what
    /// [`Page::read_on_from`] made of it, could take, or it is not truncated and names one.
    fn is_misplaced(&self, next: Option<&NextPage>) -> bool {
        next.is_none() && self.truncated || self.next.is_some() && !self.truncated
    }

    /// Where a scan that asked for the page behind `after` reads on: the position the page answers, where it is its
    /// last row's, or a commit of the snapshot older than that row's with no object, and stands behind `after`.
    fn read_on_from(&self, after: Option<&NextPage>) -> Option<NextPage> {
        let next = self.next.as_ref()?;
        let (seq, id) = (next.created_commit_seq, next.object_id.as_str());
        let last = self.rows.last().map(|row| &row.object);
        let fits = if id.is_empty() {
            seq <= self.known_as_of && last.is_none_or(|last| seq < last.created_commit_seq)
        } else {
            last.is_some_and(|last| (last.created_commit_seq, last.object_id.as_str()) == (seq, id))
        };
        (fits && behind(seq, id, after.map(NextPage::position))).then(|| NextPage {
            as_of: self.known_as_of,
            created_commit_seq: seq,
            object_id: id.to_owned(),
        })
    }
}

impl Row {
    /// Whether the scan counts the row, and ranks it where it has not expired and its answered text holds a term
    /// ([`Memory::of`]): a memory-domain decision that [`ScannedRow::counts`], the rule by which the daemon counts and
    /// ranks the rows of a ranked page too.
    pub(crate) fn ranks(&self) -> bool {
        let object = &self.object;
        object.domain_id == MEMORY_DOMAIN
            && self.decision.as_ref().is_some_and(|decision| {
                let Payload {
                    summary, rationale, ..
                } = &decision.payload;
                let longest_text = (decision.decision_kind.len())
                    .max(summary.len())
                    .max(rationale.len());
                let row = ScannedRow {
                    visibility: &self.visibility,
                    labeled: self.labeled,
                    sensitivity: &object.sensitivity,
                    source_revision: object.source_revision,
                    source_kind: &object.source_kind,
                    source_id: &object.source_id,
                    longest_text,
                };
                row.counts()
            })
    }

    /// The object id and the reference of a row that keeps one, as a candidate of its source. `None` for a row of another
    /// writer, for one that the page serves masked or overwritten, which shows no field to match or no key to name, and for a
    /// key or a revision that no answer can carry.
    fn reference(self) -> Option<(String, Candidate)> {
        let payload = self.decision?.payload;
        let key = payload.summary;
        if self.object.source_kind != REFERENCE_KIND || is_masked(&key) || !named(&key) {
            return None;
        }
        let (revision, fields): (_, Vec<String>) = serde_json::from_str(&payload.rationale).ok()?;
        let length: usize = fields.iter().map(String::len).sum();
        let fits = revision <= MAX_REVISION
            && fields.len() <= MAX_CANDIDATE_FIELDS
            && length <= MAX_REFERENCE_FIELDS_TOTAL_BYTES;
        let reference = Candidate {
            source: HOST_REFERENCES_SOURCE.to_owned(),
            key,
            revision,
            fields,
        };
        fits.then_some((self.object.object_id, reference))
    }

    /// Whether the row keeps a reference whose fields the page does not show; it shows each as a JSON array.
    fn is_withheld(&self) -> bool {
        let payload = self.decision.as_ref().map(|decision| &decision.payload);
        self.object.source_kind == REFERENCE_KIND
            && payload.is_some_and(|it| !it.rationale.starts_with('['))
    }

    /// Whether the contract serves the row and the gateway names it to the daemon: a row the scan ranks
    /// ([`Row::ranks`]) whose object id [`named`] admits.
    pub(crate) fn in_contract(&self) -> bool {
        self.ranks() && named(&self.object.object_id)
    }
}

/// Whether the gateway names the object id `id` in a chain lookup and in a read of the heads: an id of a key's
/// length. A record never corrected has its object id as its key, so the bound leaves out no such record that the
/// contract serves, and it bounds the bytes of the two requests, which name at most [`LOOKUP_IDS`] and 32 ids.
fn named(id: &str) -> bool {
    (KEY_BYTES.0..=KEY_BYTES.1).contains(&id.len())
}

/// Whether an answer of version 2 can carry the stored names, each 1 to 256 bytes. The daemon's route stores no other,
/// and a client takes no line that holds one.
pub(crate) fn names_fit(stated: &Attribution) -> bool {
    let mut names = [&stated.author, &stated.applies_to].into_iter().flatten();
    names.all(|name| (NAME_BYTES.0..=NAME_BYTES.1).contains(&name.len()))
}

/// An answer of `kernel.chain`, with the members Find uses.
#[derive(Deserialize)]
struct Chains {
    state: State,
    chains: Vec<Chain>,
}

#[derive(Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum Chain {
    Resolved {
        first_id: String,
        head_id: String,
        /// The first id of the head's own chain: the record's current key, which Read names.
        head_first_id: String,
        /// The head's stored `source_revision`, which Read holds to the contract's range before it reads the head and
        /// which the head's row must then hold.
        head_revision: i64,
        /// The corrections on the way from the record's first version, at `head_first_id`, to its head, as the lookup's
        /// walk back from the head counted them. An entry that names none is no answer of the lookup: Bind takes a
        /// daemon whose wire document is the gateway's own, and that document names the count in every resolved entry.
        /// Bind does not compare the builds: a gateway of that document with no guard in its `write` binds as well.
        head_hops: u64,
        head_live: bool,
        /// Whether the lookup, asked for it as Read asks, read that the surface serves no row of the live head: Read then
        /// answers `missing` from the lookup alone. The daemon leaves the member out for every other head and for a
        /// lookup that does not ask, as a Find's, so its absence says nothing of the surface.
        #[serde(default)]
        head_hidden: bool,
        /// The head's caution as the lookup read it at the tip, decoded into a word of the contract's label, from which
        /// [`Payload::label`] takes the answer's label; absent for a head with no caution. Reading an absent member as no
        /// caution assumes a daemon of the gateway's own build, whose
        /// lookup always names a caution where one stands. A word this gateway does not know decodes as `disputed`,
        /// as the contract crate decodes one.
        #[serde(default, deserialize_with = "caution_word")]
        caution: Option<Label>,
    },
    /// The walk passed a bound of the lookup; the request's row total depends on the ids asked beside the id.
    Unresolved,
    /// `absent`: the id leads to no key.
    Absent,
    /// A state word this gateway does not know: Find leaves the id out with `read_interrupted`, and Read answers
    /// `unavailable`, since no answer reads it as proof that a record is gone.
    #[serde(other)]
    Unknown,
}

/// The hops that one walk of the daemon's lookup takes at most (Section 7.12 of `docs/host-wire-protocol.md`).
const WALK_HOPS: u64 = 65_536;

impl Chain {
    /// Whether a resolved entry's count can stand beside its own ids and the walk's bound: 0 exactly where the head is
    /// its own first id, and no more than a walk takes. An entry that fails it is no answer of the lookup. It holds no
    /// more of the count: a wrong one that fits the ids and the bound passes.
    fn counts_its_way(&self) -> bool {
        match self {
            Self::Resolved {
                head_id,
                head_first_id,
                head_hops,
                ..
            } => (*head_hops == 0) == (head_id == head_first_id) && *head_hops <= WALK_HOPS,
            _ => true,
        }
    }
}

/// A caution decodes from a JSON string, and a `null` reads as an absent member does, as no caution. The wire document
/// names the member as a string: the derived decoder of the word would take an object such as `{"inferred":null}` for
/// `inferred`, and here that fails. Every string decodes, one that is no word of the label as `disputed`: the form is
/// held, and not the truth of the word.
fn caution_word<'de, D: serde::Deserializer<'de>>(word: D) -> Result<Option<Label>, D::Error> {
    let word = Option::<String>::deserialize(word)?.map(serde::de::value::StringDeserializer::new);
    word.map(Label::deserialize).transpose()
}

const COMPLETE: Coverage = Coverage::Complete {
    freshness: Freshness::Current,
};

/// A source's coverage, and whether its report says beside it that the binding reached no memory of the source.
pub(crate) type Told = (Coverage, bool);

/// What a source reports of which the binding reached no memory: the configuration at its route's open turned it off or
/// could not be read whole, or its workspace is archived. Nothing of it was searched. Versions 1 and 2 keep the word of
/// their releases and say so beside it, with no cause.
const fn no_memory(freshness: Freshness) -> Told {
    (Coverage::Complete { freshness }, true)
}

fn partial(gap: Gap) -> Coverage {
    Coverage::Partial {
        gap,
        freshness: Freshness::Current,
    }
}

/// A memory the scan keeps: what ranks it, and what its result carries.
struct Memory {
    /// How many of the scan's terms its summary, a line feed and the rationale that Read answers
    /// ([`Payload::answered`]) contain.
    matched: usize,
    recency: u64,
    /// Whole, also where the gateway does not name it: it orders the memory and tells it from every other.
    object_id: String,
    revision: u64,
    /// As the scan's row holds it, which the result answers.
    attribution: Option<Attribution>,
    /// The scan ended with `read_interrupted` and the memory stood on a page that it did not use, or such a page can have
    /// left out an equal of it or of one ranked ahead of it: the memory holds a place in the ranking and is no result.
    is_undecided: bool,
}

impl Memory {
    /// What the ranking compares ahead of an id. Two memories of one source with the same standing are equal.
    fn standing(&self) -> (usize, u64) {
        (self.matched, self.recency)
    }

    /// Whether an answer can carry what the row says of its author and its applicability.
    fn is_carried(&self) -> bool {
        self.attribution.as_ref().is_none_or(names_fit)
    }

    /// The memory of a row of `source` that [`Row::ranks`], where it has not expired at `unix_ms` and its answered text
    /// holds a term of `terms`.
    fn of<R>(row: Row, source: &Source<'_, R>, terms: &TermMatcher, unix_ms: u64) -> Option<Self> {
        let revision = u64::try_from(row.object.source_revision).ok()?;
        let mut decision = row.decision?;
        if expired(&decision.decision_kind, &decision.payload.summary, unix_ms) {
            return None;
        }
        let attribution = source.take_attribution(&row.scope_id, &mut decision.payload);
        let (mut text, rationale) = decision.payload.answered();
        text.reserve_exact(1 + rationale.len());
        text.push('\n');
        text.push_str(&rationale);
        let matched = terms.matched(&text);
        (matched > 0).then_some(Self {
            matched,
            recency: row.object.created_commit_seq,
            object_id: row.object.object_id,
            revision,
            attribution,
            is_undecided: false,
        })
    }
}

/// The best `limit` of `rows`, in rank order, each ranked by the memory and the id that `ranked` gives of it.
fn best<T>(limit: usize, rows: Vec<T>, ranked: impl Fn(&T) -> (&Memory, &str)) -> Vec<T> {
    let counted: Vec<Counted<'_>> = rows
        .iter()
        .map(|row| {
            let (memory, id) = ranked(row);
            Counted {
                matched: memory.matched,
                recency: memory.recency,
                id: id.as_bytes(),
            }
        })
        .collect();
    let order = rank_counted(limit, &counted);
    let mut slots: Vec<Option<T>> = rows.into_iter().map(Some).collect();
    order
        .into_iter()
        .filter_map(|position| slots[position].take())
        .collect()
}

/// One record of a Find's ranked list ahead of its cut.
enum Ranked {
    /// A memory beside the position of its source; its key is looked up behind the cut.
    Memory(usize, Memory),
    /// The result of a candidate or a reference beside the count of terms it holds.
    Candidate(usize, FindResult),
}

/// The best of `sent` for `query`, candidates of one source or references, within its limit, in rank order, each under the
/// key and at the revision it was sent with, beside the count of terms it holds, or `None` where the budget ended before
/// they were decided. One that holds none of the terms is no result, and of two that hold equally many the one with the
/// lower key in byte order stands first. The budget is read ahead of the query's terms, before each of `sent` and once
/// behind the ranking. Nothing is sent to the daemon and nothing is kept.
fn candidates(
    query: &Query<'_>,
    budget: &Budget<'_>,
    sent: &[Candidate],
) -> Option<Vec<(usize, FindResult)>> {
    let lasts = || (!budget.left().is_zero()).then_some(());
    lasts()?;
    // A Find with no candidate needs no terms, and a query with no term reads no candidate.
    if sent.is_empty() || query.terms().1.is_empty() {
        return lasts().map(|()| Vec::new());
    }
    let (_, matcher) = query.terms();
    let mut counted = Vec::with_capacity(sent.len());
    for candidate in sent {
        lasts()?;
        counted.push(Counted {
            matched: matcher.matched(&candidate.matched_text()),
            recency: 0,
            id: candidate.key.as_bytes(),
        });
    }
    let ranked = rank_counted(query.limit(), &counted)
        .into_iter()
        .map(|position| {
            let result = FindResult {
                source: sent[position].source.clone(),
                key: sent[position].key.clone(),
                revision: sent[position].revision,
                label: None,
                provenance: None,
            };
            (counted[position].matched, result)
        })
        .collect();
    lasts()?;
    Some(ranked)
}

/// The references that a Find ranks, and where their report stands, whose freshness is `stale` where a term was searched.
struct Referred {
    /// Ranked as [`candidates`] ranks.
    ranked: Vec<(usize, FindResult)>,
    /// The object id of each reference that was read, by its key.
    rows: HashMap<String, String>,
    report: Report,
    /// The state that they were read at, where it is above 0.
    snapshot: Option<u64>,
    /// How many the pages served without their fields.
    withheld: usize,
}

impl Referred {
    /// No reference, and the `report`.
    fn none(report: Report) -> Self {
        Self {
            ranked: Vec::new(),
            rows: HashMap::new(),
            report,
            snapshot: None,
            withheld: 0,
        }
    }

    /// Leaves empty each of `places` whose reference no longer stands, by one read of their rows by id at the tip: it was
    /// retired, or handed in again, since it was read. The gap is then `read_interrupted`. All are left out where that read
    /// fails, with the same gap, and where the budget has ended behind it, with `deadline`. A gap that was set earlier stays.
    ///
    /// The answer is the state that the read stood at, `None` where there was none.
    async fn hold_to_the_tip<D: Daemon>(
        &mut self,
        daemon: &D,
        source: &Source<'_, D::Route>,
        budget: &Budget<'_>,
        places: &mut [Option<FindResult>],
    ) -> Result<Option<u64>, Lost> {
        let id_of = |place: &Option<FindResult>| {
            let result = place.as_ref().filter(|it| it.source == source.name)?;
            self.rows.get(&result.key).map(String::as_str)
        };
        let ids: Vec<&str> = places.iter().filter_map(id_of).collect();
        if ids.is_empty() {
            return Ok(None);
        }
        let (ids, as_of) = (&ids[..], None);
        let page = page(daemon, source, budget, Rows::Objects { ids, as_of }).await?;
        let read_at = page.as_ref().map(|page| page.known_as_of);
        let page = page.filter(|page| {
            let is_asked = |row: &Row| ids.contains(&row.object.object_id.as_str());
            Some(page.known_as_of) >= self.snapshot
                && page.follows(None)
                && page.rows.iter().all(is_asked)
        });
        let rows = page.map_or(Vec::new(), |page| page.rows).into_iter();
        // An id is one row's for good, so one that still shows a reference shows the one that was ranked.
        let standing: HashSet<String> = rows.filter_map(Row::reference).map(|(id, _)| id).collect();
        let cause = budget.gap();
        let mut is_short = false;
        for place in places {
            if id_of(place).is_some_and(|id| cause == Gap::Deadline || !standing.contains(id)) {
                *place = None;
                is_short = true;
            }
        }
        if let Report::Open(gap) = &mut self.report {
            *gap = gap.or(is_short.then_some(cause));
        }
        Ok(read_at)
    }

    fn told(&self) -> Told {
        let freshness = Freshness::Stale;
        match self.report {
            Report::Open(None) => (Coverage::Complete { freshness }, false),
            Report::Open(Some(gap)) => (Coverage::Partial { gap, freshness }, false),
            report => report.told(),
        }
    }
}

/// The report of `source` for a query with no term, which reads no record: `complete` while the budget lasts, and
/// `unavailable` once it is spent. Beside `complete` it says that the binding reached no memory where the daemon says that
/// the memory is off. A store that gives no state, and a question that failed, do not say so. A daemon that the question
/// finds lost is the Find's loss on a version 2 binding. On a version 1 binding the answer is `complete` then and the
/// gateway serves on, as release 1's case file of an outage has it.
async fn without_term<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    query: &Query<'_>,
    begun: &mut Begun,
) -> Result<Report, Lost> {
    let (is_version_1, unmarked) = (!query.orders_by_key, Met::default());
    let met = if is_version_1 { &unmarked } else { budget.met };
    let is_off = match begun.is_off(source) {
        Some(is_off) => is_off,
        None => match asked_again(daemon, source, &Budget { met, ..*budget }).await {
            Err(Lost::Daemon) if is_version_1 => false,
            told => {
                let told = told?;
                if told == Some(Standing::On) {
                    budget.met.has_commit.store(true, Ordering::Relaxed);
                }
                told == Some(Standing::Off)
            }
        },
    };
    begun.told(source, is_off);
    Ok(if budget.left().is_zero() {
        Report::UNAVAILABLE
    } else if is_off {
        Report::NoMemory(Freshness::Current)
    } else {
        Report::Decided(COMPLETE)
    })
}

/// What a Find met of its sources ahead of their pages.
#[derive(Default)]
struct Begun {
    /// A page of the Find told that the store has no commit. Then the Find is of that state, where no record exists, and reads
    /// no further page, whatever lands meanwhile.
    is_bare: bool,
    /// Whether the memory behind the Bind's own route is off, once the daemon was asked or a page told it. The references and
    /// `memory` both stand behind it, so what the first of the two met holds for the other, also where an archive or a
    /// restore lands between them.
    own_is_off: Option<bool>,
}

impl Begun {
    fn is_off<R>(&self, source: &Source<'_, R>) -> Option<bool> {
        self.own_is_off.filter(|_| source.is_own)
    }

    fn told<R>(&mut self, source: &Source<'_, R>, is_off: bool) {
        if source.is_own {
            self.own_is_off = Some(is_off);
        }
    }

    /// How `source` stands ahead of its first page. A gateway that read no page above 0 yet asks the daemon ([`standing`]),
    /// since a page at 0 does not tell a memory that is off from a store with no commit. Once it knows of a commit, such a
    /// page is of a memory that is off, and it asks no more.
    async fn meets<D: Daemon>(
        &mut self,
        daemon: &D,
        source: &Source<'_, D::Route>,
        budget: &Budget<'_>,
    ) -> Result<Standing, Lost> {
        match self.is_off(source) {
            Some(true) => return Ok(Standing::Off),
            Some(false) if self.is_bare => return Ok(Standing::NoCommit),
            _ if !self.is_bare && budget.met.has_commit.load(Ordering::Relaxed) => {
                return Ok(Standing::On);
            }
            _ => {}
        }
        let told = asked_again(daemon, source, budget).await?;
        let told = told.unwrap_or(Standing::NoStore);
        match told {
            Standing::On => budget.met.has_commit.store(true, Ordering::Relaxed),
            Standing::Off => self.told(source, true),
            Standing::NotTaken => budget.met.another_build.store(true, Ordering::Relaxed),
            Standing::NoCommit | Standing::NoStore => {}
        }
        Ok(told)
    }

    /// Whether the first page of `source`, which stands at 0, is of a store with no commit, as `met` told it ahead of the page,
    /// and no memory that is off. Only the page sets the Find's state, as it does on a store that holds another workspace's
    /// commit: what lands between the question and the page is told alike on both.
    fn is_bare_at<R>(&mut self, source: &Source<'_, R>, met: Standing) -> bool {
        self.is_bare = met == Standing::NoCommit;
        self.told(source, !self.is_bare);
        self.is_bare
    }
}

/// What the daemon says of the memory behind a route, to a read of no object at state 1.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Standing {
    /// It is on, and the store has a commit.
    On,
    /// It is on, and the store has no commit, so no state 1.
    NoCommit,
    /// It is off: by the configuration that the route was opened with, or by an archive of the workspace, which an operator
    /// sets and ends at any time.
    Off,
    /// The store gives no state, as one that is not open, and the switch is not told.
    NoStore,
    /// The daemon refuses the question with `invalid_params`, as one of another build can.
    NotTaken,
}

impl Standing {
    /// The report of a source that stands so and of which no page is to be read, where its coverage has `freshness`; `None`
    /// where its memory is on and no page told yet that the store has no commit. A budget that is spent by then ended ahead of any page.
    fn ahead_of_a_page(
        self,
        begun: &Begun,
        budget: &Budget<'_>,
        freshness: Freshness,
    ) -> Option<Report> {
        let report = match self {
            Self::On | Self::NoCommit if !begun.is_bare => return None,
            Self::On | Self::NoCommit => Report::Decided(Coverage::Complete { freshness }),
            Self::Off => Report::NoMemory(freshness),
            Self::NoStore | Self::NotTaken => Report::UNAVAILABLE,
        };
        let is_late = budget.left().is_zero();
        Some(if is_late { Report::UNAVAILABLE } else { report })
    }
}

/// [`standing`], asked once more where the first ask gives no verdict and time is left, as [`page`] asks again for a ranked
/// page that failed.
async fn asked_again<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
) -> Result<Option<Standing>, Lost> {
    match standing(daemon, source, budget).await? {
        None => standing(daemon, source, budget).await,
        told => Ok(told),
    }
}

/// Asks the daemon whether memory is on for the route of `source`, with a read that names no object and so reads no
/// record: a route whose memory is off answers it at state 0. `None` where no time is left or the call failed. Only
/// the two shapes that the daemon gives are a verdict: a whole page of no row, which names no position to read on from,
/// and a state alone with its reason.
pub(crate) async fn standing<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
) -> Result<Option<Standing>, Lost> {
    let told = |page: &Value| {
        let is_whole =
            page["rows"] == json!([]) && page["truncated"] == false && page["next"].is_null();
        let known_as_of = page["known_as_of"].as_u64().filter(|_| is_whole);
        let tip = page["tip"].as_u64().unwrap_or_default();
        let reason = page["state"]["reason"].as_str().unwrap_or_default();
        let is_bare = page.as_object().is_some_and(|it| it.len() == 1) && !reason.is_empty();
        match (page["state"]["kind"].as_str(), known_as_of) {
            (Some(AVAILABLE), Some(0)) if tip == 0 => Some(Standing::Off),
            (Some(AVAILABLE), Some(1)) if tip > 0 => Some(Standing::On),
            (Some("unavailable"), _) if is_bare && reason == "snapshot_diverged" => {
                Some(Standing::NoCommit)
            }
            (Some("unavailable"), _) if is_bare => Some(Standing::NoStore),
            _ => None,
        }
    };
    let left = budget.left();
    if left.is_zero() {
        return Ok(None);
    }
    let rows = Rows::Objects {
        ids: &[],
        as_of: Some(1),
    };
    let answer = daemon.read(source.route, rows, left).await;
    if answer == Err(CallFailed::InvalidParams) {
        return Ok(Some(Standing::NotTaken));
    }
    let page = decoded(budget, source.is_own, answer, |page| told(page).is_some())?;
    Ok(page.as_ref().and_then(told))
}

/// Reads the references behind `source` whose stored text holds a term of `query`, newest first, and ranks them. The first
/// page is read at the tip, and the ones behind it at its state.
///
/// A page is asked whole, without `top`: the daemon would rank its rows by their age, and references of equal count stand
/// in the order of their keys. It finds a word of a key or a revision too, so [`candidates`] counts the terms in the fields
/// alone. Each reference read counts toward `scan_bound`, and the read stops ahead of the next one.
///
/// One that was retired or handed in again since the snapshot, also while the daemon made the page, has its text
/// overwritten, and a page can mask the fields of one that stands. Nothing tells whether either held a term. So each page
/// is asked for these rows too, and where it serves one, a reference can be missing and the report is `read_interrupted`. So
/// it is for a query whose terms leave that word no room, more than 4,087 bytes of them, which is asked alone.
///
/// A first page that fails is `unavailable`, and no page is read where the memory is off ([`Begun::meets`]). One that stands at 0
/// is of a store with no commit where the daemon said so ahead of it, and else of a memory that is off. A later page that fails ends the read with
/// `read_interrupted` and the references of the pages ahead of it, and a budget that ends leaves none. The first page's
/// state stands in `snapshot` also where the source is lost behind it.
async fn read_references<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    query: &Query<'_>,
    scan_bound: usize,
    begun: &mut Begun,
    snapshot: &mut Option<u64>,
) -> Result<Referred, Lost> {
    if budget.left().is_zero() {
        return Ok(Referred::none(Report::UNAVAILABLE));
    }
    if query.terms().1.is_empty() {
        let report = without_term(daemon, source, budget, query, begun).await?;
        return Ok(Referred::none(report));
    }
    let met = begun.meets(daemon, source, budget).await?;
    if let Some(report) = met.ahead_of_a_page(begun, budget, Freshness::Stale) {
        return Ok(Referred::none(report));
    }
    let (terms, matcher) = query.terms();
    let marked = format!("{terms} {WITHHELD_TERM}");
    let fits = marked.len() <= MAX_QUERY_BYTES;
    let (mut ids, mut read) = (Vec::new(), Vec::new());
    let mut withheld = 0;
    let asked = Matching {
        decisions_of: REFERENCES_DOMAIN,
        matching: if fits { &marked } else { terms },
        max_rows: PAGE_ROWS,
        best: None,
    };
    let mut cursor: Option<NextPage> = None;
    let gap = loop {
        let rows =
            (cursor.as_ref()).map_or(Rows::Tip(Some(asked)), |next| Rows::Next(next, Some(asked)));
        let page = page(daemon, source, budget, rows).await?;
        let Some(page) = page.filter(|page| page.follows(cursor.as_ref())) else {
            if cursor.is_none() {
                return Ok(Referred::none(Report::UNAVAILABLE));
            }
            break Some(budget.gap());
        };
        if page.is_empty_at(0) {
            let is_bare = begun.is_bare_at(source, met);
            return Ok(Referred::none(if budget.left().is_zero() {
                Report::Open(Some(Gap::Deadline))
            } else if !is_bare {
                Report::NoMemory(Freshness::Stale)
            } else {
                // No reference is missing here, but a store that holds another workspace's commit does not tell that.
                Report::Open((!fits).then_some(Gap::ReadInterrupted))
            }));
        }
        snapshot.get_or_insert(page.known_as_of);
        let next = page.read_on_from(cursor.as_ref());
        let is_misplaced = page.is_misplaced(next.as_ref());
        let is_asked = |row: &Row| {
            withheld += usize::from(row.is_withheld());
            let payload = row.decision.as_ref().map(|decision| &decision.payload);
            payload.is_some_and(|it| matcher.matches(&it.summary) || matcher.matches(&it.rationale))
        };
        let mut rows = (page.rows.into_iter().filter(is_asked)).filter_map(Row::reference);
        for (id, reference) in rows.by_ref().take(scan_bound - read.len()) {
            ids.push(id);
            read.push(reference);
        }
        let is_past_bound = rows.next().is_some();
        if is_past_bound && !budget.left().is_zero() {
            break Some(Gap::ScanBound);
        }
        if is_past_bound || is_misplaced {
            break Some(budget.gap());
        }
        if next.is_none() {
            break None;
        }
        cursor = next;
    };
    let is_short = withheld > 0 || !fits && snapshot.is_some();
    let gap = is_short.then_some(Gap::ReadInterrupted).or(gap);
    let ranked = candidates(query, budget, &read).filter(|_| gap != Some(Gap::Deadline));
    let gap = gap.or(ranked.is_none().then_some(Gap::Deadline));
    let keys = read.into_iter().map(|reference| reference.key);
    Ok(Referred {
        ranked: ranked.unwrap_or_default(),
        rows: keys.zip(ids).collect(),
        report: Report::Open(gap),
        snapshot: *snapshot,
        withheld,
    })
}

/// What one pass of a scan holds of the pages it used.
#[derive(Default)]
struct Pass {
    /// The best rows so far, as [`Query::kept`] holds them.
    kept: Vec<Memory>,
    /// The rows counted toward the scan bound, or where `inexact` a number no smaller.
    counted: u64,
    inexact: bool,
    /// The object ids of the rows of those pages that the gateway names.
    read_ids: HashSet<String>,
}

impl Pass {
    /// The ids `rows` add to `read_ids`; `None` where one repeats, since an id is one row of a scan. Every id of a page
    /// is held for the page, and the ids the gateway names, of the binding's memory alone, across pages, within the
    /// scan bound and a key's length.
    fn new_ids(&self, rows: &[Row]) -> Option<Vec<String>> {
        let mut on_page = HashSet::new();
        let mut named = Vec::new();
        for row in rows {
            let id = &row.object.object_id;
            let is_named = row.in_contract();
            if !on_page.insert(id) || is_named && self.read_ids.contains(id) {
                return None;
            }
            if is_named {
                named.push(id.clone());
            }
        }
        Some(named)
    }
}

/// Whether no row of the commit `unranked_from` or of an older one can change `kept`, the best `limit` in rank order
/// of the rows ranked so far for a query of `terms` terms with the rows equal to the last of them ([`Query::kept`]):
/// `kept` holds `limit` memories at least, each holds every term, and each is of a newer commit than `unranked_from`.
///
/// The read serves a surface newest commit first, so every row still to be counted is of the commit
/// of the first such row on its page, of the position it would read on from, or of an older one. A counted row that a
/// ranked page left out stands behind `limit` rows of its own that the scan ranked. A row still to be counted holds at
/// most every term and is older than each kept memory, so the
/// ranking puts it behind each of them on its first key or on its second, and the order inside one commit never
/// decides. `kept` is in rank order, so where its last memory holds every term each does, and the last is then of
/// the oldest commit among them.
fn settled(kept: &[Memory], limit: usize, terms: usize, unranked_from: u64) -> bool {
    kept.len() >= limit
        && kept
            .last()
            .is_some_and(|last| last.matched == terms && last.recency > unranked_from)
}

/// What the calls of a gateway met of its daemon. Each mark stays once it is set.
#[derive(Default)]
pub(crate) struct Met {
    /// A Find, a Read, a `write` or a `capture` found the connection or the Bind's own route ended, as [`Budget::lose`] marks
    /// it, or a
    /// `reach` or the close behind an `end` the connection.
    pub(crate) lost: AtomicBool,
    /// The daemon is of another build: a Bind read another wire word than this build's, or none, or the daemon did not
    /// take a request for a page, which a daemon of this build always takes.
    pub(crate) another_build: AtomicBool,
    /// The daemon gave a state above 0, so the store has a commit: a first page at 0 is then of a route whose memory is off.
    has_commit: AtomicBool,
}

/// The time a Find, a Read, a `write` or a `capture` has left at the clock's present instant, and the gateway's marks of its
/// daemon.
pub(crate) struct Budget<'a> {
    deadline: Instant,
    clock: &'a Clock,
    /// The gateway's marks of its daemon, which its calls set.
    met: &'a Met,
}

impl<'a> Budget<'a> {
    /// The one budget of a request received at `received` on `clock`, which ends `deadline_ms` later and marks
    /// `met` where a call finds its connection or the Bind's own route ended; `None` where the clock holds no such
    /// instant.
    pub(crate) fn starting(
        received: Instant,
        deadline_ms: u32,
        clock: &'a Clock,
        met: &'a Met,
    ) -> Option<Self> {
        let deadline = received.checked_add(Duration::from_millis(deadline_ms.into()))?;
        Some(Self {
            deadline,
            clock,
            met,
        })
    }

    pub(crate) fn left(&self) -> Duration {
        self.deadline.saturating_duration_since((self.clock)())
    }

    /// A call invokes `lose` when it finds its connection ended, or the Bind's own route.
    pub(crate) fn lose(&self) -> Lost {
        self.met.lost.store(true, Ordering::Relaxed);
        Lost::Daemon
    }

    /// The gap of a call that failed or was not sent: `deadline` when the budget has ended, else `read_interrupted`.
    fn gap(&self) -> Gap {
        if self.left().is_zero() {
            Gap::Deadline
        } else {
            Gap::ReadInterrupted
        }
    }
}

/// A source of a Find, a Read, a `write` or a `capture`, and the route that reaches its memory.
pub(crate) struct Source<'a, R> {
    pub(crate) name: &'a str,
    pub(crate) route: &'a R,
    /// Whether the route is the Bind's own, whose end the gateway takes for the daemon's loss. The end of a route that a
    /// `reach` opened is the loss of its source alone.
    pub(crate) is_own: bool,
    /// The scope id of the rows that every principal of the source's workspace reads, on a version 2 binding, whose
    /// routes name its principal; `None` on a version 1 binding, which is sent no attribution.
    pub(crate) shared_scope: Option<&'a str>,
}

impl<R> Source<'_, R> {
    /// Whether each row of `page` stands under a scope that an answer can name on a version 2 binding: the shared one, or
    /// one of the form that the daemon gives a principal's own. A row under any other, as of a root that the daemon
    /// resolved elsewhere than the gateway, makes the page one that the gateway cannot use.
    fn names_scopes_of(&self, page: &Page) -> bool {
        self.shared_scope.is_none_or(|shared| {
            let mut ids = page
                .rows
                .iter()
                .map(|row| row.scope_id.strip_prefix(shared));
            ids.all(|own| own.is_some_and(|own| own.is_empty() || own.starts_with(":principal:")))
        })
    }

    /// What an answer says of the scope, the author and the applicability of a served row under `scope_id`, with the names
    /// taken out of its `payload`; `None` on a version 1 binding. The daemon serves the route no row of another principal,
    /// and [`page`] takes no row under a third scope, so a row that stands under another scope than the shared one is the binding's principal's own.
    pub(crate) fn take_attribution(
        &self,
        scope_id: &str,
        payload: &mut Payload,
    ) -> Option<Attribution> {
        let shared = self.shared_scope?;
        Some(Attribution {
            scope: if scope_id == shared {
                Scope::Workspace
            } else {
                Scope::Principal
            },
            author: payload.author.take(),
            applies_to: payload.applies_to.take(),
        })
    }
}

/// What the scan of one source gives.
enum Scan {
    /// The scan read no page it could use, or the budget ended behind one: the source has no row.
    Decided(Coverage),
    /// The source's first page stood at 0 ([`Page::is_empty_at`]): its memory is off, or the store has no commit.
    AtZero,
    /// The best rows, as [`Query::kept`] holds them, and the first cause met.
    Read { kept: Vec<Memory>, gap: Option<Gap> },
}

/// Where the report of one source stands while its Find works.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Report {
    Decided(Coverage),
    /// The binding reached no memory of the source, whose coverage has this freshness beside `complete` ([`no_memory`]).
    NoMemory(Freshness),
    /// The source has rows in the ranking or the cut; the first cause met so far.
    Open(Option<Gap>),
}

impl Report {
    const UNAVAILABLE: Self = Self::Decided(Coverage::Unavailable);

    fn told(self) -> Told {
        match self {
            Self::Decided(coverage) => (coverage, false),
            Self::NoMemory(freshness) => no_memory(freshness),
            Self::Open(gap) => (coverage(gap, false), false),
        }
    }
}

/// The coverage of a source that was read, whose first cause is `gap`, or the deadline where it is `spent` ahead of any.
fn coverage(gap: Option<Gap>, spent: bool) -> Coverage {
    let gap = gap.or(spent.then_some(Gap::Deadline));
    gap.map_or(COMPLETE, partial)
}

/// What a Find answers: its results, the report of each source of memory it searched, in their order, the coverage of the
/// candidates and the report of the references, `unavailable` where the Find did not search them.
pub(crate) struct Searched {
    pub(crate) results: Vec<FindResult>,
    pub(crate) reports: Vec<Told>,
    pub(crate) of_candidates: Coverage,
    pub(crate) of_references: Told,
}

/// Searches `sources`, each a source of memory the binding reaches, for `query`, the candidates that the request carries
/// where it has them searched, and those behind `references` where the Find names them. The query's terms are those
/// of [`scan_query`].
///
/// The candidates are ranked first ([`candidates`]), then the references are read and ranked as candidates are
/// ([`read_references`]), and then the sources are read ([`memories`]) at the state of the references, all on one budget. All
/// make one list, cut once at the limit ([`ranking`]). The keys and the heads' cautions of a source's rows in the cut are
/// looked up on its own route, and a read of the heads gives each row its label ([`keys`]). A row that is left out
/// behind the cut leaves its place empty, so nothing from below the
/// limit takes it. A memory that the cut leaves out is not looked up, and nothing that befalls it moves the coverage, but
/// for the equal memories that the cut parts on a version 2 binding.
///
/// There two equal memories of one source stand in the order of their keys, which only the lookup gives. So where the
/// last memory of the cut has equals behind the cut in its own source, they are looked up beside the rows of the cut, and
/// [`keys`] says which of them all the cut takes. Where it cannot, since they and the source's rows ahead of them are
/// more than [`LOOKUP_IDS`], one of them gets no key or two have the same one at the cut, none of the equal memories is
/// a result, and the source answers `partial` with `read_interrupted` unless an earlier cause set its gap. Nor is one of
/// them where a scan that ended with `read_interrupted` left the tie open ([`scan`]).
///
/// A daemon lost at a call answers no results, the candidates' among them, and `unavailable` for every source, whatever
/// time is left, but for a version 1 Find with no term ([`without_term`]). A source whose
/// own route alone ended, or whose root the daemon refuses, answers `unavailable` with no result, and the others stand.
/// `search` checks the budget before it reads the query's terms and once more behind them, before matching each row,
/// behind each scan, once behind the last, after each source's `keys` returns and behind each second read of a source's
/// heads.
/// A source that has no row in the cut is decided by its scan, also where the deadline then ends another's. Where the budget
/// ends behind the cut, a source whose rows were confirmed ahead of that keeps them, and each other one with a row in the
/// cut answers `partial` with `deadline` unless an earlier cause set its gap, with no result; the candidates in the cut
/// are results. A kept
/// row whose object id the gateway does not name ([`named`]), or outside such a tie one whose stored author or applicability
/// is out of an answer's bounds on a version 2 binding ([`names_fit`]), is left out ahead of the lookup, with `deadline` where the
/// budget is spent at that point and `read_interrupted` otherwise.
///
/// The results of all sources were served at one state: where a write moved the tip between the reads of two sources'
/// heads, the ones read at an older state are read once more at the newest ([`served`]), and a source whose heads that
/// read does not confirm has none of them as a result. A source whose second read the budget ends, or behind whose
/// second read it is spent, has none either and answers `partial` with `deadline` unless an earlier cause set its gap.
/// When `search` omits a row, it preserves any gap cause already set.
///
/// The references within the cut are held to the tip ahead of that ([`Referred::hold_to_the_tip`]), and the state of that
/// read is one of those that the newest is taken from. A read at 0 behind references that were read above it says that the
/// workspace was archived since, so the memories of every source are read once more.
pub(crate) async fn search<D: Daemon>(
    daemon: &D,
    sources: &[Source<'_, D::Route>],
    references: Option<&Source<'_, D::Route>>,
    clock: &Clock,
    met: &Met,
    query: &Query<'_>,
    scan_bound: usize,
) -> Searched {
    let unavailable = || Searched {
        results: Vec::new(),
        reports: vec![Report::UNAVAILABLE.told(); sources.len()],
        of_candidates: Coverage::Unavailable,
        of_references: Report::UNAVAILABLE.told(),
    };
    let deadline_ms = query.request.deadline_ms;
    let Some(budget) = Budget::starting(query.received.at, deadline_ms, clock, met) else {
        return unavailable();
    };
    let ranked = (query.candidates).and_then(|sent| candidates(query, &budget, sent));
    let of_candidates = (ranked.as_ref()).map_or(Coverage::Unavailable, |_| COMPLETE);
    let mut hosted = ranked.unwrap_or_default();
    let mut referred = Referred::none(Report::UNAVAILABLE);
    let mut begun = Begun::default();
    if let Some(source) = references {
        let (begun, pin) = (&mut begun, &mut referred.snapshot);
        match read_references(daemon, source, &budget, query, scan_bound, begun, pin).await {
            Ok(read) => referred = read,
            Err(Lost::Source) => {}
            Err(Lost::Daemon) => return unavailable(),
        }
        hosted.append(&mut referred.ranked);
        // Of equal records the one whose source stands earlier in the request goes first, and each list has its keys in
        // their order.
        let rank_of =
            |of: &FindResult| query.request.sources.iter().position(|it| *it == of.source);
        hosted.sort_by_key(|(matched, result)| (Reverse(*matched), rank_of(result)));
        hosted.truncate(query.limit());
    }
    let scan_bound = u64::try_from(scan_bound).unwrap_or(u64::MAX);
    let read = memories(
        daemon,
        sources,
        &budget,
        query,
        scan_bound,
        &mut begun,
        referred.snapshot,
    )
    .await;
    let Ok((memories, mut reports, snapshot)) = read else {
        return unavailable();
    };
    let mut waiting: Vec<Vec<(usize, Memory)>> = sources.iter().map(|_| Vec::new()).collect();
    // A deadline that ended a scan leaves no memory a candidate's place, and the candidates are within the limit.
    let (is_late, limit) = (budget.left().is_zero(), query.limit());
    let list = ranking(memories, hosted);
    // The source and the standing of the equal memories that the cut parts, where their keys decide which it takes.
    let parted = match list.get(limit.saturating_sub(1)..=limit) {
        Some([Ranked::Memory(of, last), Ranked::Memory(of_next, next)])
            if query.orders_by_key && of == of_next && last.standing() == next.standing() =>
        {
            Some((*of, last.standing()))
        }
        _ => None,
    };
    // The result in each place of the list; a memory's place is empty until its row is confirmed. A reference that no page
    // showed can have stood ahead of any, so another one is a result only where it is within the limit behind them all.
    let place = |(rank, record)| match record {
        Ranked::Candidate(_, result) => {
            let is_reference = references.is_some_and(|source| source.name == result.source);
            let ahead = referred.withheld * usize::from(is_reference);
            (is_late || rank + ahead < limit).then_some(result)
        }
        Ranked::Memory(position, memory) => {
            if rank < limit || parted == Some((position, memory.standing())) {
                waiting[position].push((rank, memory));
            }
            None
        }
    };
    let mut places: Vec<Option<FindResult>> = list.into_iter().enumerate().map(place).collect();
    let mut behind = waiting.iter().filter(|kept| !kept.is_empty()).count();
    let mut longest = Duration::ZERO;
    // The sources whose rows were confirmed while time was left, each beside the state that its heads were read at.
    let mut confirmed = Vec::new();
    // A source with no row in the cut was read while time was left, so its report stands as the scan left it.
    let waiting = waiting.into_iter().enumerate();
    for (position, mut kept) in waiting.filter(|(_, kept)| !kept.is_empty()) {
        let Report::Open(gap) = reports[position] else {
            continue;
        };
        behind -= 1;
        let is_parted = |memory: &Memory| parted == Some((position, memory.standing()));
        // A parted memory whose stored names no answer can carry still has a key, and `keys` leaves it out within the cut.
        let is_asked = |memory: &Memory| {
            let is_open = memory.is_undecided || !is_parted(memory) && !memory.is_carried();
            named(&memory.object_id) && !is_open
        };
        let fits = kept.len() <= LOOKUP_IDS;
        // The cut alone makes such a tie a cause, so a deadline that passed ahead of it is the earlier one.
        let gap = gap.or(is_late.then_some(Gap::Deadline));
        let gap = gap.or((!fits).then_some(Gap::ReadInterrupted));
        let is_short = kept.iter().any(|(_, memory)| !is_asked(memory));
        let gap = gap.or_else(|| is_short.then(|| budget.gap()));
        // The keys of the parted memories decide nothing where one lookup does not take them all or one is not in it.
        let mut parted_rows = kept.iter().filter(|(_, memory)| is_parted(memory));
        let is_decided = fits && parted_rows.all(|(_, memory)| is_asked(memory));
        kept.retain(|(_, memory)| is_asked(memory) && (is_decided || !is_parted(memory)));
        let (source, reserve) = (&sources[position], (&mut longest, behind));
        let keyed = keys(daemon, source, &budget, query, kept, snapshot, reserve).await;
        reports[position] = match keyed {
            Ok((_, unkeyed, _)) if budget.left().is_zero() => {
                Report::Decided(coverage(gap.or(unkeyed), true))
            }
            Ok((keyed, unkeyed, read_at)) => {
                confirmed.push((position, source, keyed, read_at));
                Report::Open(gap.or(unkeyed))
            }
            Err(Lost::Source) => Report::Decided(Coverage::Unavailable),
            Err(Lost::Daemon) => return unavailable(),
        };
    }
    let mut held_at = None;
    if let Some(source) = references {
        let held = referred.hold_to_the_tip(daemon, source, &budget, &mut places);
        match held.await {
            Ok(read_at) => held_at = read_at,
            Err(Lost::Source) => {
                for place in &mut places {
                    place.take_if(|result| result.source == source.name);
                }
                referred.report = Report::Decided(Coverage::Unavailable);
            }
            Err(Lost::Daemon) => return unavailable(),
        }
    }
    let is_archived = held_at == Some(0) && referred.snapshot.is_some();
    let read_ats = confirmed.iter().map(|(.., read_at)| *read_at);
    let newest = read_ats.chain(held_at).max();
    for (position, source, mut keyed, read_at) in confirmed {
        if !keyed.is_empty() && (is_archived || Some(read_at) < newest) {
            let again = served(daemon, source, &budget, keyed, read_at, newest).await;
            let (again, missed, _) = match again {
                // As behind the first read of the heads: a budget that is spent behind this one confirms no row.
                Ok((_, missed, _)) if budget.left().is_zero() => {
                    (Vec::new(), missed.or(Some(Gap::Deadline)), 0)
                }
                Ok(again) => again,
                Err(Lost::Source) => {
                    reports[position] = Report::Decided(Coverage::Unavailable);
                    continue;
                }
                Err(Lost::Daemon) => return unavailable(),
            };
            keyed = again;
            if let Report::Open(gap) = &mut reports[position] {
                *gap = gap.or(missed);
            }
        }
        for keyed in keyed {
            places[keyed.rank] = Some(FindResult {
                source: source.name.to_owned(),
                key: keyed.first_id,
                revision: keyed.memory.revision,
                label: keyed.label,
                provenance: keyed.memory.attribution,
            });
        }
    }
    Searched {
        reports: reports.into_iter().map(Report::told).collect(),
        results: places.into_iter().flatten().collect(),
        of_candidates,
        of_references: referred.told(),
    }
}

/// The one ranked list of a Find, which [`search`] cuts: more distinct terms first, and of records that hold equally many
/// a memory ahead of a candidate, then the newer memory, then the one whose source stands earlier in the request, then
/// the lower object id, which on a version 2 binding [`keys`] replaces by the key.
/// The candidates keep the order they are given in. `memories` are laid in the order of their
/// sources, each source's in rank order, and the sort is stable.
fn ranking(memories: Vec<(usize, Memory)>, candidates: Vec<(usize, FindResult)>) -> Vec<Ranked> {
    let ranked = |(position, memory)| Ranked::Memory(position, memory);
    let candidates = (candidates.into_iter()).map(|(matched, it)| Ranked::Candidate(matched, it));
    let mut list: Vec<Ranked> = memories.into_iter().map(ranked).chain(candidates).collect();
    list.sort_by_key(|record| match record {
        Ranked::Memory(_, memory) => (Reverse(memory.matched), Reverse(Some(memory.recency))),
        Ranked::Candidate(matched, _) => (Reverse(*matched), Reverse(None)),
    });
    list
}

/// The best rows of each of `sources`, each beside its source's position, laid in the order of `sources` and in one
/// source in rank order, with where each source's report stands and the snapshot they were read at, which is 0 where no
/// source answered one. [`Lost`] is the daemon's loss alone.
///
/// The sources are scanned one behind another on the one budget, each to its own end ([`scan`]), the first at `snapshot`,
/// or where there is none at the tip, and every one behind the first that answers a snapshot at that one, whatever then
/// becomes of that source, so the results are of one state of the store. Ahead of its first page [`Begun::meets`] tells a
/// source whose memory is off, of which nothing is searched ([`no_memory`]), and a store with no commit, which holds no
/// record: the Find is then of that state, and no source is scanned. A source whose first page stands at 0 all the same has
/// its memory off since.
///
/// A query with no term reads no row, and each source answers as [`without_term`] gives.
async fn memories<D: Daemon>(
    daemon: &D,
    sources: &[Source<'_, D::Route>],
    budget: &Budget<'_>,
    query: &Query<'_>,
    scan_bound: u64,
    begun: &mut Begun,
    mut snapshot: Option<u64>,
) -> Result<(Vec<(usize, Memory)>, Vec<Report>, u64), Lost> {
    if sources.is_empty() || budget.left().is_zero() {
        return Ok((vec![], vec![Report::UNAVAILABLE; sources.len()], 0));
    }
    let has_term = !query.terms().1.is_empty();
    let (mut memories, mut reports) = (Vec::new(), Vec::with_capacity(sources.len()));
    for (position, source) in sources.iter().enumerate() {
        let ahead = if has_term {
            let met = begun.meets(daemon, source, budget).await;
            met.map(|met| (met, met.ahead_of_a_page(begun, budget, Freshness::Current)))
        } else {
            let report = without_term(daemon, source, budget, query, begun).await;
            report.map(|report| (Standing::On, Some(report)))
        };
        let scanned = match ahead {
            Ok((_, Some(report))) => {
                reports.push(report);
                continue;
            }
            Ok((met, None)) => {
                match scan(daemon, source, budget, query, scan_bound, &mut snapshot).await {
                    Ok(Scan::AtZero) if begun.is_bare_at(source, met) => {
                        Ok(Scan::Decided(coverage(None, budget.left().is_zero())))
                    }
                    scanned => scanned,
                }
            }
            Err(lost) => Err(lost),
        };
        reports.push(match scanned {
            Ok(Scan::Decided(coverage)) => Report::Decided(coverage),
            Ok(Scan::AtZero) if budget.left().is_zero() => Report::Decided(partial(Gap::Deadline)),
            Ok(Scan::AtZero) => Report::NoMemory(Freshness::Current),
            Ok(Scan::Read { kept, gap }) => {
                let is_late = budget.left().is_zero();
                if kept.is_empty() || is_late {
                    Report::Decided(coverage(gap, is_late))
                } else {
                    memories.extend(kept.into_iter().map(|memory| (position, memory)));
                    Report::Open(gap)
                }
            }
            Err(Lost::Source) => Report::UNAVAILABLE,
            Err(Lost::Daemon) => return Err(Lost::Daemon),
        });
    }
    Ok((memories, reports, snapshot.unwrap_or(0)))
}

/// Scans the memory of `source` for `query`, at the tip or at `snapshot`, and answers its best rows. The first page it
/// uses sets `snapshot` where none is set, whatever becomes of the scan.
/// The scan asks each page for the best `limit` of the memory rows whose served or answered text holds a term of the
/// query and for their count, since no other row of the page can be among the best `limit` of the scan while it keeps
/// each of those, on a version 2 binding for one row more, which tells whether a row the page leaves out can be equal to
/// the page's row `limit` and have the lesser key, and reads on
/// from the position
/// a truncated page answers, also behind a page with no row. It stops at the first page that is not truncated, at the
/// first row of the source's memory past `scan_bound` such rows it counted, or behind the first page that answers a
/// position which leaves the rows it holds [`settled`]: it then reads no further page. A truncated page that answers no
/// position to read on from ([`Page::read_on_from`]), or an untruncated one that answers a position, ends it with
/// `read_interrupted`. Where the bound stops the scan inside a page, the
/// row that is compared is the first one the bound leaves uncounted, and rows that are settled against it set no
/// `scan_bound` gap.
///
/// A Find answers as a scan of whole pages does, pages asked without `top`. So a page is asked again whole, once,
/// where its rows do not settle what the scan would do with the whole page, at the snapshot it was read at, and where
/// its call failed, as [`page`] asks it.
/// A page can answer an upper bound in place of its count, with records the binding may not see among it. It puts the
/// first row past the scan bound no later than the count does, so rows that are settled against it are settled. A scan
/// whose rows are not starts again at its snapshot and counts, so no `scan_bound` is answered from an upper bound.
///
/// The calls of that second pass, and the one for a page asked again whole behind its answer, are calls that a scan of
/// whole pages does not make, and an upper bound that counts a record the binding may not see can be the reason for
/// them: where one fails with time left, the source answers `partial` with the best rows of its passes, or `unavailable`
/// for the first page of the first pass, though a scan of whole pages may be done and `complete`. On a version 2 binding
/// a row of a page that the scan did not use, equal to a held one and not come to again, then holds its place in the ranking
/// alone, and is no result. Where the scan can have left out more of their equals, the results are the rows ranked ahead of
/// them.
///
/// A source is `complete` only when the last page read was not truncated or the held rows are settled, and `partial`
/// with the first cause met otherwise; a first page the scan does not use, unless the budget ends behind one that was
/// read, answers `unavailable`. A budget that ends behind a page leaves no row, with `deadline`. A row that is left out
/// behind the cut is not replaced from below the limit.
async fn scan<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    query: &Query<'_>,
    scan_bound: u64,
    snapshot: &mut Option<u64>,
) -> Result<Scan, Lost> {
    let (matching, terms) = query.terms();
    let limit = query.limit();
    // Where keys order equal rows, a page tells by one row more whether its row `limit` has an equal behind it.
    let top = limit + usize::from(query.orders_by_key);
    let mut pass = Pass::default();
    // The rows the scan held when it started again. They stand inside the bound at the scan's snapshot, so where the
    // second pass ends with `read_interrupted` they are ranked beside its own.
    let mut first_pass: Vec<Memory> = Vec::new();
    // On a version 2 binding the rows of the pages that the scan read and did not use, since it asked for them again or
    // started again, and what the last result of each page ranks by: the page is taken to have left out rows equal to that
    // one, also where a row that is no result ranks below it.
    let mut unused: Vec<Memory> = Vec::new();
    let mut open = HashSet::new();
    // The oldest commit that a page of the scan was asked behind or inside of: every row of a newer one has been read.
    let mut read_to = u64::MAX;
    // Set once the scan starts again, which it does once: each ranked page is then told no room, so its count is exact.
    let mut counting = false;
    // Set for the page behind a ranked one the scan does not use: the same page, asked without `top`.
    let mut whole = false;
    // Set once a page is used. A scan at a given snapshot has a position to read behind ahead of its first page.
    let mut has_read = false;
    let mut cursor = snapshot.map(NextPage::first_of);
    let mut has_counted = false;
    let mut max_rows = FIRST_PAGE_ROWS;
    let gap = loop {
        // How many rows the scan can still count: a page adds no more than this to `counted`.
        let left = scan_bound - pass.counted;
        let room = if counting { 0 } else { MAX_ROOM.min(left) };
        let asked = Some(Matching {
            decisions_of: MEMORY_DOMAIN,
            matching,
            max_rows,
            best: (!whole).then_some(Best { top, room }),
        });
        let rows = (cursor.as_ref()).map_or(Rows::Tip(asked), |next| Rows::Next(next, asked));
        let behind = (cursor.as_ref()).map_or(read_to, |next| next.created_commit_seq);
        read_to = read_to.min(behind);
        let page = page(daemon, source, budget, rows).await?;
        let page = page.filter(|page| page.counts_fit(top, room));
        // The daemon answers a route whose memory is off with a page at 0, whatever snapshot the scan asks for, and so it
        // answers for a store with no commit. No record stands at 0, so no other source is read there.
        if !has_read && page.as_ref().is_some_and(|page| page.is_empty_at(0)) {
            return Ok(Scan::AtZero);
        }
        let follows = |page: &Page| page.follows(cursor.as_ref());
        let used = page.filter(follows).and_then(|page| {
            let ids = pass.new_ids(&page.rows)?;
            Some((page, ids))
        });
        let Some((page, ids)) = used else {
            // A page may have been read that the scan asked for again whole.
            if has_read && budget.left().is_zero() {
                return Ok(Scan::Decided(partial(Gap::Deadline)));
            }
            break Some(budget.gap());
        };
        has_read = true;
        snapshot.get_or_insert(page.known_as_of);
        let next = page.read_on_from(cursor.as_ref());
        let misplaced = page.is_misplaced(next.as_ref());
        let cut = page.cut(top);
        // The commit of the first row of the source's memory past the scan bound, where the page holds one.
        let mut past_bound = None;
        let mut counted = 0;
        let mut memories = Vec::new();
        for row in page.rows {
            if budget.left().is_zero() {
                return Ok(Scan::Decided(partial(Gap::Deadline)));
            }
            if row.ranks() {
                if counted >= left {
                    past_bound = Some(row.object.created_commit_seq);
                    break;
                }
                counted += 1;
                memories.extend(Memory::of(row, source, terms, query.received.unix_ms));
            }
        }
        let over = cut.is_some_and(|count| count > left);
        // A row that a cut page of `top` results left out is at most equal to the last of them, so it can be equal to the
        // scan's row `limit` only where fewer than `limit` rows of this page and of those before it stand ahead of that one.
        let last = memories.iter().map(Memory::standing).min();
        let is_tied = || {
            let ranked = pass.kept.iter().chain(&memories);
            query.orders_by_key && ranked.filter(|row| Some(row.standing()) > last).count() < limit
        };
        let is_open = cut.is_some() && (memories.len() < top || is_tied());
        if query.orders_by_key && (over || is_open) {
            open.extend(last);
            unused.append(&mut memories);
        }
        // The rows a cut page left out are not at hand. Where the bound falls among those it counted, by a count that is
        // exact so far, or the scan leaves out one of its best, whose place one of them can take, or one of them can be
        // equal to the scan's row `limit` and have the lesser key, the page is asked again whole, and the answer stands
        // in this one's place.
        if over && !pass.inexact || !over && is_open {
            whole = true;
            cursor.get_or_insert_with(|| NextPage::first_of(page.known_as_of));
            continue;
        }
        whole = false;
        max_rows = PAGE_ROWS.min(2 * max_rows);
        if !over {
            has_counted = true;
            pass.counted += cut.unwrap_or(counted);
            // A page that sets this counted no more than `left`, so it holds no row past the bound.
            pass.inexact |= cut.is_some() && page.ranked.is_none();
            pass.read_ids.extend(ids);
            pass.kept.extend(memories);
            pass.kept = query.kept(pass.kept);
            // Every row still to be counted, on this page or behind it, is of this commit or an older one. An upper bound
            // for the count puts the first of them no later than the count does.
            let unranked_from = past_bound.or(next.as_ref().map(|next| next.created_commit_seq));
            if misplaced {
                // At the bound of a count that is not exact, the scan reads this page again.
                if past_bound.is_none() || !pass.inexact {
                    break Some(Gap::ReadInterrupted);
                }
            } else if unranked_from
                .is_some_and(|commit| settled(&pass.kept, limit, terms.len(), commit))
            {
                break None;
            }
        }
        // Rows that are not settled stop at the bound by an exact count alone. A scan that has none starts again at its
        // snapshot, as it does behind every page that is `over` here: by an exact count, such a page is asked again above.
        if over || past_bound.is_some() {
            if !pass.inexact {
                break Some(Gap::ScanBound);
            }
            first_pass = std::mem::take(&mut pass).kept;
            // The pass stopped inside a commit, so each row it holds of that commit can have an equal that it did not count:
            // the rows past the bound are not read for their terms.
            let stood = first_pass
                .iter()
                .filter(|row| Some(row.recency) == past_bound);
            open.extend(stood.map(Memory::standing).filter(|_| query.orders_by_key));
            counting = true;
            cursor = Some(NextPage::first_of(page.known_as_of));
            continue;
        }
        if !page.truncated {
            break None;
        }
        cursor = next;
    };
    if !has_counted {
        return Ok(Scan::Decided(Coverage::Unavailable));
    }
    if gap == Some(Gap::ReadInterrupted) {
        first_pass.retain(|first| (pass.kept.iter()).all(|kept| kept.object_id != first.object_id));
        pass.kept.extend(first_pass);
        // Where keys order equal rows and a page that was not used showed an equal of a held one, that row stands in the
        // ranking for its place alone. Where the scan can have left out more of them, so do the held ones and each row that
        // ranks below them.
        let held: HashSet<_> = pass.kept.iter().map(Memory::standing).collect();
        open.retain(|open| open.1 <= read_to && held.contains(open));
        let open = open.into_iter().max();
        for memory in &mut pass.kept {
            memory.is_undecided = Some(memory.standing()) <= open;
        }
        let ids = pass.kept.iter().map(|kept| kept.object_id.clone());
        let mut ids: HashSet<_> = ids.collect();
        unused.retain(|row| held.contains(&row.standing()) && ids.insert(row.object_id.clone()));
        unused.iter_mut().for_each(|row| row.is_undecided = true);
        pass.kept.extend(unused);
        pass.kept = query.kept(pass.kept);
    }
    Ok(Scan::Read {
        kept: pass.kept,
        gap,
    })
}

/// A Find, a Read, a `write` or a `capture` call detected a closed connection, or an answer read while the budget
/// lasted says the daemon refused the route's root. A closed
/// connection, and the end of the Bind's own route, also mark the gateway lost through [`Budget::lose`]; every other
/// loss leaves the gateway serving.
pub(crate) enum Lost {
    /// The source's own route ended, or its root is refused: the source answers `unavailable`.
    Source,
    /// The connection ended, or the Bind's own route: the whole operation answers `unavailable`.
    Daemon,
}

/// The answer of a `kernel.read` for `rows`, while the budget lasts: `None` when no time is left, the call outlasts
/// it, the daemon answers it with an error, or the answer holds no page, or one with a row under a scope that no answer
/// names ([`Source::names_scopes_of`]). A ranked page whose call fails is asked for
/// again whole, once, at the same place, since the daemon can fail it, as with `encode_failed`, and serve the whole one.
/// One answered with a state that is not available is not: behind a fault of the store, a second read takes the kernel's
/// replacement of the connection that met the fault, and the next replacement waits. A whole page at 0 behind the failed
/// ask is none: the daemon can have searched the memory for that ask, and an archive come between the two. A daemon that
/// refuses an ask with `invalid_params` and gives no page behind it is marked as another build's.
///
/// A count on the answer to an ask without `top`, the second ask for a ranked page among them, is dropped, since
/// nothing asked for it: a page this answers has a count only where it was asked for its best rows.
pub(crate) async fn page<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    rows: Rows<'_>,
) -> Result<Option<Page>, Lost> {
    let left = budget.left();
    if left.is_zero() {
        return Ok(None);
    }
    let mut answer = daemon.read(source.route, rows, left).await;
    let (mut is_refused, mut is_second) = (answer == Err(CallFailed::InvalidParams), false);
    // The rows of a ranked ask, asked for whole; `None` once the answer is one to an ask without `top`.
    let mut ranked = rows.whole();
    if matches!(
        answer,
        Err(CallFailed::Answered | CallFailed::InvalidParams)
    ) && let Some(whole) = ranked.take()
    {
        let left = budget.left();
        if !left.is_zero() {
            answer = daemon.read(source.route, whole, left).await;
            is_refused |= answer == Err(CallFailed::InvalidParams);
            is_second = true;
        }
    }
    let keep = |page: &Page| page.well_formed() && source.names_scopes_of(page);
    let answered = decoded(budget, source.is_own, answer, keep);
    if is_refused && !matches!(answered, Ok(Some(_))) {
        budget.met.another_build.store(true, Ordering::Relaxed);
    }
    let mut page = answered?.filter(|page| !is_second || !page.is_empty_at(0));
    if ranked.is_none()
        && let Some(page) = &mut page
    {
        (page.ranked, page.ranked_at_most) = (None, None);
    }
    Ok(page)
}

/// A call's answer decoded and kept where `keep` holds, as [`page`] reads one; [`Lost`] for a call whose root the
/// daemon refuses while the budget lasts, and for a call whose route or connection ended, whatever time is left. An ended
/// connection also
/// marks the gateway lost, and so does the end of the route where the call `is_own`, on the Bind's own route:
/// such a call comes only from the codes of an ended route or connection, so it shows a loss before
/// the answer. A call that failed while the connection stands, and a body that arrives after the budget ended,
/// whatever it holds, are no answer and leave the deadline's rule to decide.
pub(crate) fn decoded<T: DeserializeOwned>(
    budget: &Budget<'_>,
    is_own: bool,
    answer: Result<Vec<u8>, CallFailed>,
    keep: impl Fn(&T) -> bool,
) -> Result<Option<T>, Lost> {
    match answer {
        Ok(_) if budget.left().is_zero() => Ok(None),
        Ok(body) => match serde_json::from_slice::<T>(&body) {
            Ok(value) if keep(&value) => Ok(Some(value)),
            _ if refuses_root(&body) => Err(Lost::Source),
            _ => Ok(None),
        },
        Err(CallFailed::RouteEnded) if !is_own => Err(Lost::Source),
        Err(CallFailed::RouteEnded | CallFailed::Unanswered) => Err(budget.lose()),
        Err(CallFailed::Answered | CallFailed::InvalidParams) => Ok(None),
    }
}

/// The rows of `kept`, rows of `source` each beside its rank in the Find's list, that make results: each with its
/// own chain's first id as its key, the revision it was read at and the label
/// that its head's row gives by the lookup's caution ([`Payload::label`]), as long as its record is still served; and the
/// state its heads were read at, 0 where none was.
///
/// One chain lookup gives each memory's first id and its chain's head. The lookup's row total counts the ids asked
/// beside an id, so the ids it answers `unresolved` behind its first id are asked again in a request of their own, and
/// so on while one of them stands behind another; the first id of a request had the whole total, and its `unresolved`
/// is final, so a Find sends at most one lookup for each kept row of the cut. A row of `kept` behind the cut, which is
/// equal to the last one of the cut, is asked for in the first lookup alone.
/// A further lookup is sent only while the time left is
/// at least twice the longest lookup's time so far in the Find, once for this source and once for each of the `behind`
/// sources whose rows wait behind it, so by that estimate it does not take the time that a first lookup and the read of
/// the heads need. None is sent once the budget is spent. A read at the tip of the heads by id, on the surface the scan read, tells which
/// heads are served. That read is one call unless the heads pass the byte budget of one answer: a truncated answer is
/// followed by a read of the heads it left out, while it served one, at the first answer's `known_as_of`.
///
/// `kept` holds every one of the equal rows that the cut parts, or none of them. On a version 2 binding equal rows take
/// their places in the order of their keys once the lookups are done, and the rows then behind the cut leave, whatever
/// their heads and their stored names are; one within it whose names no answer can carry leaves its place empty. Where one of the equal rows on both sides of the cut has no key by then, or the last of the cut and
/// the first behind it have the same one, the keys do not tell which of them the cut takes, and all of them are left out.
///
/// A memory the lookups leave no key for, whose first id is no key of the contract's length or another memory's of the
/// source within the cut too, whose head is another
/// object or is not live, whose head no read serves as the row the scan ranked, or whose head a read serves with the
/// labeled mark where the lookup gave no caution, is left out with the gap `read_interrupted`. A first lookup or a
/// read of the heads that the daemon fails or that outlasts the budget leaves out all of them, and a further lookup
/// that does, or that a spent budget keeps unsent, leaves out the ids it would ask for, with `read_interrupted` or,
/// where the budget ended, `deadline`; the first cause met stays. A call whose route or connection ends, or whose answer,
/// read while the budget lasts, refuses the route's root, is [`Lost`].
async fn keys<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    query: &Query<'_>,
    kept: Vec<(usize, Memory)>,
    snapshot: u64,
    (longest, behind): (&mut Duration, usize),
) -> Result<Confirmed, Lost> {
    if kept.is_empty() {
        return Ok((Vec::new(), None, 0));
    }
    let limit = query.limit();
    let in_cut = kept.partition_point(|(rank, _)| *rank < limit);
    let parted = (kept[in_cut..].first()).map(|(_, memory)| memory.standing());
    let is_parted = |memory: &Memory| Some(memory.standing()) == parted;
    let tied = kept.iter().filter(|(_, memory)| is_parted(memory)).count();
    let ids: Vec<&str> = kept
        .iter()
        .map(|(_, memory)| memory.object_id.as_str())
        .collect();
    let mut left = budget.left();
    let chains = lookup(daemon, source, budget, &ids, false).await?;
    *longest = left.saturating_sub(budget.left()).max(*longest);
    let Some(mut chains) = chains else {
        return Ok((Vec::new(), Some(budget.gap()), 0));
    };
    let calls = u32::try_from(2 * (1 + behind)).unwrap_or(u32::MAX);
    let unresolved =
        |chains: &[Chain], position: &usize| matches!(chains[*position], Chain::Unresolved);
    let mut again: Vec<usize> = (1..in_cut)
        .filter(|position| unresolved(&chains, position))
        .collect();
    let mut retry_gap = None;
    while !again.is_empty() {
        left = budget.left();
        if left.is_zero() || left < longest.saturating_mul(calls) {
            retry_gap = left.is_zero().then_some(Gap::Deadline);
            break;
        }
        let asked: Vec<&str> = again.iter().map(|&position| ids[position]).collect();
        let Some(answers) = lookup(daemon, source, budget, &asked, false).await? else {
            retry_gap = Some(budget.gap());
            break;
        };
        *longest = left.saturating_sub(budget.left()).max(*longest);
        for (&position, chain) in again.iter().zip(answers) {
            chains[position] = chain;
        }
        again.remove(0);
        again.retain(|position| unresolved(&chains, position));
    }
    let mut gap = None;
    let mut keyed = Vec::with_capacity(kept.len());
    for (position, ((rank, memory), chain)) in kept.into_iter().zip(chains).enumerate() {
        match chain {
            Chain::Resolved {
                first_id,
                head_id,
                head_live,
                caution,
                ..
            } if (KEY_BYTES.0..=KEY_BYTES.1).contains(&first_id.len()) => {
                keyed.push(Keyed {
                    is_result: head_live && head_id == memory.object_id && memory.is_carried(),
                    rank,
                    memory,
                    first_id,
                    caution,
                    label: None,
                    served: None,
                });
            }
            // The lookup that would have settled the id got no answer: its gap is that lookup's.
            Chain::Unresolved if retry_gap.is_some() && again.contains(&position) => {}
            _ => gap = Some(Gap::ReadInterrupted),
        }
    }
    if query.orders_by_key {
        // Equal memories stand on neighboring places, so the places in their order fit the rows in the keys' order.
        let ranks: Vec<usize> = keyed.iter().map(|keyed| keyed.rank).collect();
        keyed = best(usize::MAX, keyed, |keyed| (&keyed.memory, &keyed.first_id));
        for (keyed, rank) in keyed.iter_mut().zip(ranks) {
            keyed.rank = rank;
        }
        let (cut, rest) = keyed.split_at(keyed.partition_point(|keyed| keyed.rank < limit));
        let ends = cut.last().zip(rest.first());
        let shares_key = ends.is_some_and(|(last, next)| last.first_id == next.first_id);
        if shares_key {
            gap = gap.or(retry_gap).or(Some(Gap::ReadInterrupted));
        }
        let equal = keyed.iter().filter(|keyed| is_parted(&keyed.memory));
        let is_decided = !shares_key && equal.count() == tied;
        keyed.retain(|keyed| keyed.rank < limit && (is_decided || !is_parted(&keyed.memory)));
    }
    let resolved = keyed.len();
    keyed.retain(|keyed| keyed.is_result);
    if keyed.len() < resolved {
        gap = Some(Gap::ReadInterrupted);
    }
    gap = gap.or(retry_gap);
    // An undamaged store gives one first id to one head, and the lookups do not tell which of two it is.
    let firsts: Vec<String> = keyed.iter().map(|keyed| keyed.first_id.clone()).collect();
    keyed.retain(|keyed| firsts.iter().filter(|id| **id == keyed.first_id).count() == 1);
    if keyed.len() < firsts.len() {
        gap = Some(Gap::ReadInterrupted);
    }
    let (keyed, left_out, read_at) = served(daemon, source, budget, keyed, snapshot, None).await?;
    Ok((keyed, gap.or(left_out), read_at))
}

/// The rows of one source that a read of their heads confirms, the first gap of those it leaves out, and the state it
/// read them at, 0 where it read none.
type Confirmed = (Vec<Keyed>, Option<Gap>, u64);

/// The entries of one `kernel.chain` for `ids`, while the budget lasts: `None` when no time is left, the call
/// outlasts it, the daemon answers it with an error, or the answer does not hold one entry for each id, each with a
/// count that can stand beside its own ids ([`Chain::counts_its_way`]).
/// With `asked` the lookup asks each entry for `head_hidden`, as Read does and a Find does not.
pub(crate) async fn lookup<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    ids: &[&str],
    asked: bool,
) -> Result<Option<Vec<Chain>>, Lost> {
    let left = budget.left();
    if left.is_zero() {
        return Ok(None);
    }
    let answer = match asked {
        true => daemon.chain_saying_hidden(source.route, ids, left).await,
        false => daemon.chain(source.route, ids, left).await,
    };
    let chains = decoded(budget, source.is_own, answer, |answer: &Chains| {
        let is_whole = answer.chains.len() == ids.len();
        answer.state.kind == AVAILABLE
            && is_whole
            && answer.chains.iter().all(Chain::counts_its_way)
    })?;
    Ok(chains.map(|answer| answer.chains))
}

/// The chain lookup supplies the memory's key, whether the memory is its chain's live head, and the head's caution.
/// `is_result` holds where it is and an answer can carry the memory's names ([`Memory::is_carried`]).
struct Keyed {
    /// The memory's place in the Find's list, within its limit once [`keys`] has laid the rows.
    rank: usize,
    memory: Memory,
    first_id: String,
    is_result: bool,
    caution: Option<Label>,
    /// The answer's label, which the read by id that confirms the head takes from its row and the caution.
    label: Option<Label>,
    /// A read by id determines whether the daemon serves the head as it was scanned, with no labeled mark where the
    /// lookup gave no caution.
    served: Option<bool>,
}

/// Reads the heads of `keyed` by id, at the tip or at `as_of`, and keeps the rows it confirms, none where a read fails or
/// outlasts the budget, each with the label that this read of its head gives ([`Payload::label`]). An answer of the
/// heads counts only where it stands at a state no older than the scan's `snapshot`,
/// or at the first answer's state for a later read, and serves each id at most once and no id it was not asked
/// for. A head confirms its result only as the row the scan ranked: within the contract, at the ranked revision
/// and created by the same commit, since an object's creating commit and revision never change. A head the read
/// serves with the labeled mark, where the lookup gave no caution, confirms none: the lookup read it hidden or
/// served with no label, another state than the read's, and no word for its label was read.
async fn served<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    mut keyed: Vec<Keyed>,
    snapshot: u64,
    mut as_of: Option<u64>,
) -> Result<Confirmed, Lost> {
    let asked = keyed.len();
    keyed.iter_mut().for_each(|keyed| keyed.served = None);
    loop {
        let unread: Vec<&str> = keyed
            .iter()
            .filter(|keyed| keyed.served.is_none())
            .map(|keyed| keyed.memory.object_id.as_str())
            .collect();
        if unread.is_empty() {
            break;
        }
        let rows = Rows::Objects {
            ids: &unread,
            as_of,
        };
        let asked: HashSet<&str> = unread.iter().copied().collect();
        let Some(heads) = page(daemon, source, budget, rows).await?.filter(|heads| {
            let mut ids = HashSet::new();
            as_of.map_or(heads.known_as_of >= snapshot, |as_of| {
                as_of == heads.known_as_of
            }) && heads.rows.iter().all(|row| {
                let id = row.object.object_id.as_str();
                asked.contains(id) && ids.insert(id)
            })
        }) else {
            let left_out = keyed.iter().any(|keyed| keyed.served == Some(false));
            let first = left_out.then_some(Gap::ReadInterrupted);
            return Ok((Vec::new(), first.or(Some(budget.gap())), 0));
        };
        as_of = Some(heads.known_as_of);
        let mut progressed = false;
        for keyed in keyed.iter_mut().filter(|keyed| keyed.served.is_none()) {
            let id = keyed.memory.object_id.as_str();
            let Some(head) = heads.rows.iter().find(|row| row.object.object_id == id) else {
                continue;
            };
            let revision = u64::try_from(head.object.source_revision);
            keyed.served = Some(
                head.in_contract()
                    && revision == Ok(keyed.memory.revision)
                    && head.object.created_commit_seq == keyed.memory.recency
                    && (keyed.caution.is_some() || !head.labeled),
            );
            let confirmed = (head.decision.as_ref()).filter(|_| keyed.served == Some(true));
            keyed.label = confirmed.map_or(keyed.caution, |it| {
                it.payload.label(head.labeled, keyed.caution)
            });
            progressed = true;
        }
        if !heads.truncated || !progressed {
            break;
        }
    }
    keyed.retain(|keyed| keyed.served == Some(true));
    let gap = (keyed.len() < asked).then_some(Gap::ReadInterrupted);
    Ok((keyed, gap, as_of.unwrap_or(0)))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// The words the document's sentence lists in backticks are the constant's, and the bytes it names are the bound
    /// [`scan_query`] holds the kept terms to, so neither changes alone.
    #[test]
    fn the_contract_document_lists_the_stop_words() {
        let document = include_str!("../../../docs/portable-contract.md");
        let joined = document.split_whitespace().collect::<Vec<_>>().join(" ");
        let (_, behind) = joined
            .split_once("omits every whole term equal to ")
            .expect("the sentence stands");
        let bound = format!("{},{:03}", MAX_QUERY_BYTES / 1_000, MAX_QUERY_BYTES % 1_000);
        let (list, _) = behind
            .split_once(&format!(
                " when at least one unlisted term is present and the distinct unlisted terms joined by single \
                 spaces take at most {bound} bytes."
            ))
            .expect("the sentence ends its list and names the bound");
        let listed: BTreeSet<&str> = list.split('`').skip(1).step_by(2).collect();
        assert_eq!(listed, BTreeSet::from(STOP_WORDS));
    }
}
