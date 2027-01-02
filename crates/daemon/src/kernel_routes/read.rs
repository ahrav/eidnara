//! `kernel.read`: the visible rows of one surface at one snapshot, filtered
//! to the bound project, each carrying the mutation token `kernel.commit`
//! checks. Decision objects also carry their decision row, so a client can
//! render the decision text without a second route.

use std::borrow::Cow;
use std::cell::RefCell;
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use context_core::redaction::{Findings, find_windowed_durable_text};
use kernel::applicability::EvalBudget;
use kernel::{
    ChunkRow, DecisionAttribution, DecisionContent, DecisionRow, KernelError, KernelStore,
    MatchingCandidate, ScopeListSlot, ServingPosition, StoredDecision, Surface, VisibleAsOf,
    VisibleRow,
};
use serde::Deserialize;
use serde_json::Value;
use serde_json::value::RawValue;

use super::payload_terms::{
    APPLIES_TO, AUTHOR, PayloadTerms, RATIONALE, SUMMARY, Tokens, canonical_tokens,
};
use super::project::{ProjectBinding, ScopeFilter, stored_terms};
use super::serving;
use super::{InvalidReason, KernelOutcome, read_unit, state_only};
use crate::HandlerCore;
use crate::canonical_memory;
use crate::dispatch::{PreparedOutcome, PreparedOutput, PreparedOutputError};
use crate::edit_recipe::MAX_SAFE_INTEGER;
use crate::json_string::{escape, json_string_len, push_json_string};
use crate::served_text::{is_known_clean, masked_text, note_clean, served};
use crate::transform_unit::PassEntry;

const OPERATION: &str = "kernel.read";

/// How long the Kernel's reads for what finds no room in the block of the next session go on. What comes later is not told.
const FIT_TIME: Duration = Duration::from_secs(2);

/// Rows served per read. A row's fixed JSON structure (registry fields, token, visibility, scope) encodes to ~500 bytes before payload text, so this cap keeps a payload-light response in the low tens of mebibytes and bounds client-side parse and ranking work; memory surfaces render at most ~100 rows per query, so the newest rows this cap keeps dominate every surface's candidate set.
pub const MAX_READ_ROWS: usize = 8192;

/// Byte budget for the serialized `rows` array: one eighth of the 64 MiB wire cap. A page keeps its first row whatever it weighs and cuts at the first later row that brings the rows past the budget, so every row the kernel admits is served and a rows array holds at most this budget and one row. The store admits each text's input within 512 KiB, the redaction scan's ceiling (redaction can lengthen a decision's kind, summary or rationale, putting a placeholder for each secret it finds; the figures below are for texts without placeholders), and a row encodes at most ten such texts beside fixed words and two names of 256 bytes (a decision's kind, summary and rationale, the object id twice, the object kind, domain, source kind, lineage and scope), each escaped at most six bytes to one, so a row encodes to under 31 MiB and a rows array with the fixed envelope of under 200 bytes stays under 40 MiB, within the cap that would fail the whole response. The assertion below holds the looser sum of this budget, ten such texts and 4 KiB of envelope and names under the cap. A decision the kernel commits now has an object id within 512 bytes and a lineage within 8 KiB, so its row encodes to under 19 MiB; the ten texts are for rows earlier builds stored. Typical memory rows run ~1 KiB, so thousands fit before [`MAX_READ_ROWS`] binds first.
pub const MAX_READ_ROW_BYTES: usize = crate::dispatch::MAX_WIRE_BODY_BYTES / 8;

// The last term is `block_left_out` with as many ids as a page has rows, each of the length that a commit takes.
const _: () = assert!(
    MAX_READ_ROW_BYTES
        + 10 * 6 * context_core::redaction::MAX_REDACTABLE_BYTES
        + 4096
        + (6 * 512 + 3) * MAX_READ_ROWS
        < crate::dispatch::MAX_WIRE_BODY_BYTES
);

/// Ids per `object_ids` filter. A filtered read preflights one mutation batch, so the bound stays far under [`MAX_READ_ROWS`] and a filtered read never hits the row cap.
pub const MAX_READ_OBJECT_IDS: usize = 64;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReadRequest {
    surface: String,
    /// `None` reads the tip.
    #[serde(default)]
    as_of: Option<i64>,
    /// Filters the read to these objects before the row cap applies, so a targeted lookup addresses a row the bounded unfiltered read drops; `None` reads the whole surface.
    #[serde(default)]
    object_ids: Option<Vec<String>>,
    /// Serves only the rows after this position in serving order; a caller sets it to the last row of the previous page to read the next page, or to a matching page's `next`, and sets `as_of` to the first page's `known_as_of` so every page reads one snapshot.
    #[serde(default)]
    before: Option<ReadCursor>,
    /// Whether the serving policy judges freshness before rows are returned.
    #[serde(default)]
    gated: bool,
    /// A query of 1 to [`MAX_MATCHING_BYTES`] bytes, which holds a term: asked without `top`, the page serves, of the
    /// rows the plain page serves, the decision objects of the domain `decisions_of` whose summary, a line feed and rationale
    /// hold a term of the query, or whose rationale is a capture's record and what was said in it holds one
    /// ([`Matching::count`]). It stands with `decisions_of` and beside no `object_ids` and no `gated: true`.
    #[serde(default)]
    matching: Option<String>,
    /// The domain whose decisions a page read with `matching` serves.
    #[serde(default)]
    decisions_of: Option<String>,
    /// The most rows a page read with `matching` serves, from 1 to [`MAX_READ_ROWS`], which it is without the
    /// member; a page that answers a count serves at most `top`, whatever this member holds.
    #[serde(default)]
    max_rows: Option<u64>,
    /// The most rows a page read with `matching` holds of the rows it ranks, from 1 to [`MAX_READ_ROWS`]: the best
    /// of the rows a scan of the portable gateway counts among those its walk kept, whose count it answers. A page
    /// that cannot rank them ahead of its reads by id ([`ranked_rows`]) is served as if this member and `room` were
    /// absent. A row held can be an expired rejected approach, which a scan counts and then leaves out of its results.
    /// Where the page holds `top` rows and its count is higher, a row may stand behind them: an asker that leaves one of
    /// them out asks the page again without this member and `room`, at the answer's `known_as_of` and the same `before`,
    /// and takes that page in the place of this one.
    #[serde(default)]
    top: Option<u64>,
    /// A number of rows, from 0 to [`MAX_SAFE_INTEGER`], no greater than the asker can still count; it stands with `top`. A
    /// page whose walk kept no more decisions answers their number in the place of the count, which it does not take.
    #[serde(default)]
    room: Option<u64>,
    /// Whether the answer names in `block_left_out` the memories that the block of a new session of the project has no
    /// room for, fitted for this answer and kept nowhere, where the configuration gives one a block. It stands with the first plain page of `explicit_search` at the
    /// tip.
    #[serde(default)]
    block_room: bool,
    /// Whether the user asks for these rows, so that they are served also where memory is off. The handler reads it ahead
    /// of the body, whose parse refuses a value that is no boolean.
    #[serde(default, rename = "user_list")]
    _user_list: bool,
    /// Clock the lag age is measured against, so a test can place a read on
    /// either side of the age threshold; production reads take the wall clock.
    #[cfg(feature = "test-support")]
    #[serde(default)]
    now_ms: Option<i64>,
}

impl ReadRequest {
    /// The matching page the read asks for, or why its members are refused: `matching` and `decisions_of` stand
    /// together, `max_rows` and `top` with them and `room` with `top`, beside no `object_ids` and no `gated: true`,
    /// each within its bound, and the query holds a term. The refusals name the bounds the wire document states.
    fn matching(&self) -> Result<Option<Matching>, &'static str> {
        const _: () = assert!(MAX_MATCHING_BYTES == 4_096 && MAX_READ_ROWS == 8_192);
        let Some(query) = &self.matching else {
            let beside = [self.max_rows, self.top, self.room];
            if self.decisions_of.is_some() || beside.iter().any(Option::is_some) {
                return Err("decisions_of, max_rows, top and room stand with matching");
            }
            return Ok(None);
        };
        let Some(domain_id) = &self.decisions_of else {
            return Err("matching stands with decisions_of");
        };
        if self.object_ids.is_some() || self.gated {
            return Err("matching stands beside no object_ids and no gated read");
        }
        if query.is_empty() || query.len() > MAX_MATCHING_BYTES {
            return Err("matching holds 1 to 4096 bytes");
        }
        let page_rows = |rows: u64| {
            let rows = usize::try_from(rows).ok();
            rows.filter(|rows| (1..=MAX_READ_ROWS).contains(rows))
        };
        let max_rows = match self.max_rows {
            None => MAX_READ_ROWS,
            Some(rows) => page_rows(rows).ok_or("max_rows is from 1 to 8192")?,
        };
        let top = match self.top {
            None => None,
            Some(rows) => Some(page_rows(rows).ok_or("top is from 1 to 8192")?),
        };
        if self.room.is_some() && top.is_none() {
            return Err("room stands with top");
        }
        let room = self.room.unwrap_or(0);
        if room > MAX_SAFE_INTEGER {
            return Err("room is from 0 to 2^53 - 1");
        }
        let matching = Matching {
            top,
            room,
            ..Matching::new(query, domain_id, max_rows)
        };
        if matching.terms.is_empty() {
            return Err("matching holds no term");
        }
        Ok(Some(matching))
    }

    /// Whether `block_room` stands beside a member that it does not go with.
    fn misplaces_block_room(&self) -> bool {
        self.block_room
            && (self.surface != Surface::ExplicitSearch.as_str()
                || self.as_of.is_some()
                || self.object_ids.is_some()
                || self.before.is_some()
                || self.matching.is_some())
    }

    #[cfg(feature = "test-support")]
    fn clock_ms(&self) -> i64 {
        self.now_ms.unwrap_or_else(crate::now_ms)
    }

    #[cfg(not(feature = "test-support"))]
    fn clock_ms(&self) -> i64 {
        crate::now_ms()
    }
}

/// A position in serving order (`created_commit_seq` descending, `object_id` ascending): a row's, as the row reports it in `object`, or a commit's with an empty `object_id`, as a matching page's `next` names one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReadCursor {
    created_commit_seq: i64,
    object_id: String,
}

impl ReadCursor {
    fn position(&self) -> ServingPosition<'_> {
        ServingPosition {
            created_commit_seq: self.created_commit_seq,
            object_id: &self.object_id,
        }
    }

    /// The position of `row`.
    fn of(row: &VisibleRow) -> Self {
        Self {
            created_commit_seq: row.object.created_commit_seq,
            object_id: row.object.object_id.clone(),
        }
    }
}

#[derive(Default)]
pub(crate) struct ReadResponse {
    pub(crate) known_as_of: i64,
    pub(crate) tip: i64,
    pub(crate) rows: Vec<VisibleRow>,
    /// Whether the read left out rows the selection admits: rows beyond the caller's row cap, or rows from the first whose cumulative payload passes the caller's payload-byte cap (from the second row on, where the read keeps its first row), or, on a matching page, rows from one behind its first whose stored text passes the frame. The route serializer applies a further byte budget to the encoded rows, so the response's flag can be `true` while `truncated` here is `false`.
    pub(crate) truncated: bool,
    /// Decision rows keyed by `object_id`, looked up at `known_as_of`. Total
    /// over the visible decision-kind rows in `rows`: a missing entry fails
    /// the read, so a `None` lookup during rendering means a non-decision row.
    pub(crate) decisions: HashMap<String, DecisionRow>,
    /// What a memory pass says of the statements among `rows`, by `object_id`: the minute at which each was recorded, its
    /// contest, or the value it replaced. A read leaves it empty.
    pub(crate) line_marks: HashMap<String, String>,
}

/// The rows a read admits before [`MAX_READ_ROWS`] and [`MAX_READ_ROW_BYTES`] apply, so a bounded read spends its budget only on rows the caller can use rather than on the rest of the project's surface.
#[derive(Debug, Clone, Copy)]
pub(crate) enum RowSelection<'a> {
    /// Applied in the kernel query, so a targeted lookup addresses a row the bounded unfiltered read drops.
    Objects(&'a [String]),
    /// Applied in the kernel query as well; `keeps` re-checks each returned row.
    DomainDecisions(&'a str),
    /// The domain's decisions under the scope of this id alone, of those that the route reads. `keeps` holds a row to it
    /// ahead of the caps, so a row under another scope takes no place of the read and cuts nothing short.
    ScopedDomainDecisions(&'a str, &'a str),
    /// The named objects, applied in the kernel query, of which the decision objects of the domain are kept, with
    /// the walk's measure of each: a row whose payload and other stored texts pass the frame is not read. It
    /// fails the read where it would be the page's first row, as a plain page's first row does, and ends the
    /// page behind another row.
    DomainObjects(
        &'a [String],
        &'a str,
        &'a HashMap<&'a str, &'a MatchingCandidate>,
    ),
}

impl RowSelection<'_> {
    fn keeps(self, row: &VisibleRow) -> bool {
        match self {
            Self::Objects(_) => true,
            Self::DomainDecisions(domain_id) | Self::DomainObjects(_, domain_id, _) => {
                row.object.object_kind == "decision" && row.object.domain_id == domain_id
            }
            Self::ScopedDomainDecisions(domain_id, scope_id) => {
                Self::DomainDecisions(domain_id).keeps(row)
                    && row.scope_id.as_deref() == Some(scope_id)
            }
        }
    }
}

/// Serving order: a newer commit first, and among rows of one commit the lower `object_id`.
fn serving_order(left: &VisibleRow, right: &VisibleRow) -> Ordering {
    let (left, right) = (&left.object, &right.object);
    (right.created_commit_seq.cmp(&left.created_commit_seq))
        .then_with(|| left.object_id.cmp(&right.object_id))
}

/// Orders rows for a max-heap whose maximum is the serving-order-last row: an older `created_commit_seq` ranks greater, and among rows of one commit the greater `object_id` ranks greater, so the heap's peek is exactly the row a full newest-first sort then truncate drops first.
struct ServingOrderLast(VisibleRow);

impl Ord for ServingOrderLast {
    fn cmp(&self, other: &Self) -> Ordering {
        serving_order(&self.0, &other.0)
    }
}

impl PartialOrd for ServingOrderLast {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for ServingOrderLast {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for ServingOrderLast {}

/// Bounded newest-first selection: keeps at most `cap` rows of the serving order (`created_commit_seq` descending, `object_id` breaking ties) while candidates stream in, so selection costs `O(n log cap)` comparisons and `cap` retained rows instead of a full sort. Each overflow evicts the serving-order-last kept row, so the kept set and its order match a full sort followed by a truncate.
pub struct NewestRows {
    cap: usize,
    heap: BinaryHeap<ServingOrderLast>,
    dropped: bool,
}

impl NewestRows {
    pub fn new(cap: usize) -> Self {
        Self {
            cap,
            heap: BinaryHeap::with_capacity(cap.saturating_add(1)),
            dropped: false,
        }
    }

    pub fn push(&mut self, row: VisibleRow) {
        self.heap.push(ServingOrderLast(row));
        if self.heap.len() > self.cap {
            self.heap.pop();
            self.dropped = true;
        }
    }

    /// Returns the kept rows in serving order and whether any candidate was dropped.
    pub fn finish(self) -> (Vec<VisibleRow>, bool) {
        let rows = self
            .heap
            .into_sorted_vec()
            .into_iter()
            .map(|entry| entry.0)
            .collect();
        (rows, self.dropped)
    }
}

/// The most bytes that the masked texts in [`SCANNED`] take. The ones it holds are dropped where one more would pass it.
const MAX_MASKED_BYTES: usize = 1024 * 1024;

/// What a masked entry of [`SCANNED`] counts beside the bytes of its two texts: the allocation that holds the pair, what
/// an allocator adds to each of the three, and the entry's place in a table that grows.
const MASKED_ENTRY_BYTES: usize = 192;

/// The bytes that [`SCANNED`] takes at most.
pub(crate) const SCANNED_RETAINED_BYTES_BOUND: u64 = MAX_MASKED_BYTES as u64;

/// What the scan of this process found in a stored payload: nothing, or its summary and its rationale as it masks them.
enum Scan {
    Clean,
    Masked(Arc<[Box<str>; 2]>),
}

/// The payloads in which this process has found something, each by its hash alone. [`note_clean`] is told of the others.
#[derive(Default)]
struct ScannedTexts {
    masked: HashMap<u64, Arc<[Box<str>; 2]>>,
    masked_bytes: usize,
}

static SCANNED: LazyLock<(RandomState, Mutex<ScannedTexts>)> = LazyLock::new(Default::default);

fn scanned_texts() -> MutexGuard<'static, ScannedTexts> {
    SCANNED.1.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the scanner of this build finds in the payload `stored`, whose summary and rationale `texts` gives; `None`
/// where it gives none. A payload that this process remembers is not scanned again: it is scanned the first time, behind
/// the end of what is remembered, where its masked texts are longer than all that [`SCANNED`] may hold, and where two ask
/// at once. A stored payload that is not the text the kernel writes is another one than that of the page that serves it.
fn scan<'a>(stored: &[u8], texts: impl FnOnce() -> Option<[Cow<'a, str>; 2]>) -> Option<Scan> {
    if is_known_clean(stored) {
        return Some(Scan::Clean);
    }
    let hash = SCANNED.0.hash_one(stored);
    if let Some(shown) = scanned_texts().masked.get(&hash) {
        return Some(Scan::Masked(Arc::clone(shown)));
    }
    let [summary, rationale] = texts()?;
    let shown = [masked_text(&summary), masked_rationale(&rationale)];
    if shown[0] == summary && shown[1] == rationale {
        note_clean(stored);
        return Some(Scan::Clean);
    }
    let shown = Arc::new(shown.map(String::into_boxed_str));
    let bytes = shown[0].len() + shown[1].len() + MASKED_ENTRY_BYTES;
    if bytes <= MAX_MASKED_BYTES {
        let mut scanned = scanned_texts();
        if scanned.masked_bytes + bytes > MAX_MASKED_BYTES {
            // A new map gives the table of the old one back; an emptied one would keep it.
            scanned.masked = HashMap::new();
            scanned.masked_bytes = 0;
        }
        if scanned.masked.insert(hash, Arc::clone(&shown)).is_none() {
            scanned.masked_bytes += bytes;
        }
    }
    Some(Scan::Masked(shown))
}

/// The kind of a stored decision and its two texts as a page serves them, and the author that it stores; `None` for a
/// payload that does not decode.
pub(super) fn shown_texts(
    content: &DecisionContent,
) -> Option<(String, [String; 2], Option<String>)> {
    let stored = StoredDecision::decode(&content.stored_payload).ok()?;
    let texts = || Some([stored.summary.clone(), stored.rationale.clone()]);
    let texts = match scan(&content.stored_payload, texts)? {
        Scan::Masked(shown) => shown.each_ref().map(|text| text.to_string()),
        Scan::Clean => [stored.summary, stored.rationale].map(Cow::into_owned),
    };
    Some((
        served(&content.decision_kind).into_owned(),
        texts,
        stored.author,
    ))
}

/// The bytes that a stored name behind `prefix`, its member's name, takes in a payload.
fn name_len(prefix: &[u8], name: Option<&str>) -> usize {
    name.map_or(0, |name| prefix.len() + json_string_len(name))
}

/// A decision as a page serves it: its kind, and its payload as the JSON string tokens of the payload's two
/// texts and of the names it stores, each the bytes `serde_json` writes for the field's text.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PageDecision {
    decision_kind: String,
    /// The payload as the kernel writes one, which holds each token. [`SCANNED`] knows the decision by it, so a row that
    /// was read by id is the one that the walk of a matching page has scanned, unless its stored payload is another text.
    text: Vec<u8>,
    tokens: Tokens,
    /// As [`DecisionRow::erased`] says it.
    erased: bool,
}

impl PageDecision {
    /// The decision of a stored payload that is the text the kernel writes for a decision payload: its
    /// fields in stored order, each string in `serde_json`'s encoding. The stored tokens are then the bytes that
    /// decoding the payload and encoding its fields would write, so the page serves them without that round
    /// trip. Any other text is `None`, and the page reads that decision by id.
    fn from_stored(content: DecisionContent, erased: bool) -> Option<Self> {
        let text = content.stored_payload;
        let tokens = canonical_tokens(std::str::from_utf8(&text).ok()?)?;
        Some(Self {
            decision_kind: content.decision_kind,
            text,
            tokens,
            erased,
        })
    }

    fn from_row(decision: DecisionRow) -> Self {
        let (payload, attribution) = (decision.payload, decision.attribution);
        let (summary, rationale) = (&payload.summary, &payload.rationale);
        Self {
            erased: decision.erased,
            ..Self::new(decision.decision_kind, summary, rationale, &attribution)
        }
    }

    fn new(
        decision_kind: String,
        summary: &str,
        rationale: &str,
        DecisionAttribution { author, applies_to }: &DecisionAttribution,
    ) -> Self {
        let values = json_string_len(summary) + json_string_len(rationale);
        let names =
            name_len(AUTHOR, author.as_deref()) + name_len(APPLIES_TO, applies_to.as_deref());
        let mut text = Vec::with_capacity(SUMMARY.len() + RATIONALE.len() + values + names + 1);
        let mut push = |name: &[u8], value: &str| {
            text.extend_from_slice(name);
            let start = text.len();
            push_json_string(&mut text, value);
            start..text.len()
        };
        let tokens = Tokens {
            summary: push(SUMMARY, summary),
            rationale: push(RATIONALE, rationale),
            author: author.as_ref().map(|name| push(AUTHOR, name)),
            applies_to: applies_to.as_ref().map(|name| push(APPLIES_TO, name)),
        };
        text.push(b'}');
        Self {
            decision_kind,
            text,
            tokens,
            erased: false,
        }
    }

    /// The decision with what the scanner of this build finds in its kind and its two texts masked, and its stored names
    /// unchanged. A build before this one stored what its own scanner did not know, and the kernel changes no stored text. The kind has a scan of its
    /// own, since [`SCANNED`] knows the two texts alone.
    fn masked(&self) -> Cow<'_, Self> {
        let decode = |token: &[u8]| serde_json::from_slice::<String>(token).ok();
        let texts = || {
            let (summary, rationale) = (self.summary_json(), self.rationale_json());
            Some([decode(summary)?.into(), decode(rationale)?.into()])
        };
        let kind = served(&self.decision_kind);
        match (scan(&self.text, texts), kind) {
            (Some(Scan::Masked(shown)), kind) => {
                let attribution = DecisionAttribution {
                    author: self.author_json().and_then(decode),
                    applies_to: self.applies_to_json().and_then(decode),
                };
                let kind = kind.into_owned();
                Cow::Owned(Self {
                    erased: self.erased,
                    ..Self::new(kind, &shown[0], &shown[1], &attribution)
                })
            }
            (Some(Scan::Clean) | None, Cow::Owned(decision_kind)) => Cow::Owned(Self {
                decision_kind,
                ..self.clone()
            }),
            (Some(Scan::Clean) | None, Cow::Borrowed(_)) => Cow::Borrowed(self),
        }
    }

    fn summary_json(&self) -> &[u8] {
        &self.text[self.tokens.summary.clone()]
    }

    fn rationale_json(&self) -> &[u8] {
        &self.text[self.tokens.rationale.clone()]
    }

    fn author_json(&self) -> Option<&[u8]> {
        Some(&self.text[self.tokens.author.clone()?])
    }

    fn applies_to_json(&self) -> Option<&[u8]> {
        Some(&self.text[self.tokens.applies_to.clone()?])
    }
}

/// The rows of a page in the order it serves them, each decision object beside the content the read serves for it.
type PageRows = Vec<(VisibleRow, Option<PageDecision>)>;

/// One page of a read: rows in serving order, each decision object beside the content the read serves for it.
struct Page {
    known_as_of: i64,
    tip: i64,
    rows: PageRows,
    /// Whether the read left rows out before the byte budget of the encoding applied. The encoder reads it for a plain
    /// page alone: a matching page is truncated where it answers a next position.
    truncated: bool,
    /// On a matching page, where the decisions of its domain stand that the surface served at `known_as_of` and whose text
    /// was overwritten since, ahead of the walk's test of it or of the page's read of it, or that a stricter class of their
    /// evidence has hidden since; none on every other page.
    overtaken: BTreeSet<Place>,
}

/// A row's position, in serving order.
type Place = (Reverse<i64>, String);

fn place_of(row: &VisibleRow) -> Place {
    let object = &row.object;
    (Reverse(object.created_commit_seq), object.object_id.clone())
}

impl From<ReadResponse> for Page {
    fn from(mut response: ReadResponse) -> Self {
        let rows = response
            .rows
            .into_iter()
            .map(|row| {
                let decision = response.decisions.remove(&row.object.object_id);
                (row, decision.map(PageDecision::from_row))
            })
            .collect();
        Self {
            known_as_of: response.known_as_of,
            tip: response.tip,
            rows,
            truncated: response.truncated,
            overtaken: BTreeSet::new(),
        }
    }
}

/// The fewest rows a page asks of one chunk. A page close to its row cap that the scope filter keeps thinning
/// reads the rows the filter drops in transactions of at least this many rows.
const MIN_CHUNK_ROWS: usize = 1024;

/// The smallest row text budget a page passes to one chunk. A page close to its byte budget passes each chunk at
/// least this budget, so a chunk ends no sooner than where its row text passes it, at its row budget or at the end
/// of the scan, and holds at most this much and one commit past the page.
const MIN_CHUNK_TEXT_BYTES: u64 = (MAX_READ_ROW_BYTES / 8) as u64;

/// The first rows of the project's surface after `before` in serving order, within [`MAX_READ_ROWS`] and with row text, each row
/// counted as [`ChunkRow::text_bytes`], within [`MAX_READ_ROW_BYTES`], or the page's first row alone where it weighs more. The
/// kernel serves the surface in chunks of whole commits, newest first, each decision object with
/// its decision, so the read stops once the page and one further row are in hand; a chunk the scope filter thins is followed by the
/// next. Each wait for a pooled reader and each chunk's statements end at `budget`'s deadline or interrupt, so a stopped page reads no
/// further. The decision read behind the chunks runs on the limited reader too, and its statements end there as well.
fn newest_page(
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    as_of: Option<i64>,
    before: Option<ReadCursor>,
    budget: &EvalBudget,
) -> Result<Page, KernelError> {
    let requested = match as_of {
        Some(as_of) => as_of,
        None => store.snapshot_tip_within_budget(budget)?,
    };
    // The kernel keeps rows whose scope names another project for certain out of each chunk. A chunk read by the
    // project's commits holds the rows of the scopes that can match alone; a walk under the term also holds the
    // rows with no scope and the rows whose scope has no project term, which the scope filter below drops.
    let scope = project.scope_term();
    // `ScopeFilter` judges scope-term operators the kernel query keeps for the caller, so the row bound cannot be a SQL `LIMIT`; it applies here, after the filter.
    let mut filter = ScopeFilter::new(project);
    let mut terms = |scope_id: &str| store.scope_terms_within_budget(scope_id, budget);
    let mut rows: Vec<(VisibleRow, Option<PageDecision>)> = Vec::new();
    // Positions in `rows` of the decision objects whose chunk carried no payload the page can serve as stored.
    let mut unread: Vec<usize> = Vec::new();
    let mut text_bytes: u64 = 0;
    let mut position = before;
    let read_chunk = |position: Option<&ReadCursor>,
                      rows: usize,
                      text_bytes: u64,
                      scope_commits: Option<bool>,
                      own_scope: Option<&str>| {
        store.visible_chunk_as_of_in_scope_within_budget(
            surface,
            requested,
            position.map(ReadCursor::position),
            (MAX_READ_ROWS + 1 - rows).max(MIN_CHUNK_ROWS),
            (MAX_READ_ROW_BYTES as u64)
                .saturating_sub(text_bytes)
                .max(MIN_CHUNK_TEXT_BYTES),
            Some(scope),
            scope_commits,
            own_scope,
            budget,
        )
    };
    // A stored term of the project's own scope that does not decode fails the page whichever form the kernel
    // reads by and whichever rows the page serves: the read by the scope's commits finds the scope's rows through
    // those stored terms, so a damaged scope would otherwise read as a project that holds no rows. The first
    // chunk checks the scope as the page's snapshot holds it, in its own transaction. A scope created after the
    // snapshot is no part of the page, and neither is a scope at the project's id whose project term names
    // another project for certain.
    let own_scope = project.scope_id();
    let mut chunk = read_chunk(position.as_ref(), 0, 0, None, Some(&own_scope))?;
    let tip = chunk.tip;
    // The first chunk selects the form (walk or the scope's commits) for the entire page: a continuation that
    // walked where its first chunk read by the commits would visit every other project's rows after the position,
    // and would meet rows of other writers that the first chunk's form leaves out.
    let scope_commits = Some(chunk.scope_commits);
    rows.reserve(chunk.rows.len().min(MAX_READ_ROWS));
    let truncated = 'page: loop {
        let last = chunk.rows.last().map(|entry| ReadCursor {
            created_commit_seq: entry.row.object.created_commit_seq,
            object_id: entry.row.object.object_id.clone(),
        });
        for ChunkRow {
            row,
            decision,
            text_bytes: row_text_bytes,
        } in chunk.rows
        {
            if !filter.matches(row.scope_id.as_deref(), &mut terms)? {
                continue;
            }
            if rows.len() == MAX_READ_ROWS {
                break 'page true;
            }
            // A visible decision-kind row without its decision row at the snapshot fails the read closed, as `read_visible_page` explains.
            if row.object.object_kind == "decision" && decision.is_none() {
                return Err(KernelError::CorruptCanonicalRow);
            }
            // A serialized row is at least its stored text, so cutting where the rows' text passes the budget keeps every row the
            // serializer could keep. The page's first row stays whatever it weighs, so each row the kernel admits is served;
            // one whose stored text passes the frame, which no commit writes, fails the read before its payload is read.
            text_bytes = text_bytes.saturating_add(row_text_bytes);
            if text_bytes > MAX_READ_ROW_BYTES as u64 && !rows.is_empty() {
                break 'page true;
            }
            if row_text_bytes > crate::dispatch::MAX_WIRE_BODY_BYTES as u64 {
                return Err(KernelError::CorruptCanonicalRow);
            }
            let mut content = None;
            if let Some(decision) = decision {
                content = (decision.content)
                    .and_then(|stored| PageDecision::from_stored(stored, decision.erased));
                if content.is_none() {
                    unread.push(rows.len());
                }
            }
            rows.push((row, content));
        }
        match last {
            Some(last) if !chunk.exhausted => position = Some(last),
            _ => break false,
        }
        chunk = read_chunk(
            position.as_ref(),
            rows.len(),
            text_bytes,
            scope_commits,
            None,
        )?;
    };
    if !unread.is_empty() {
        // The page's row text is within the byte budget, or is its first row alone, so the kinds and payloads of the
        // decisions read here are too; their other ids are not counted.
        let ids: Vec<String> = unread
            .iter()
            .map(|&index| rows[index].0.object.object_id.clone())
            .collect();
        #[cfg(test)]
        canonical_memory::run_read_cut("texts");
        let mut decisions: HashMap<String, DecisionRow> = store
            .decisions_for_objects_as_of_limited(&ids, requested, budget)?
            .into_iter()
            .map(|decision| (decision.object_id.clone(), decision))
            .collect();
        for (index, id) in unread.into_iter().zip(&ids) {
            let decision = decisions
                .remove(id)
                .ok_or(KernelError::CorruptCanonicalRow)?;
            rows[index].1 = Some(PageDecision::from_row(decision));
        }
    }
    Ok(Page {
        known_as_of: requested,
        tip,
        rows,
        truncated,
        overtaken: BTreeSet::new(),
    })
}

/// The most bytes of a `matching` query: the portable contract's bound on a Find's query.
const MAX_MATCHING_BYTES: usize = portable_contract::MAX_QUERY_BYTES;

/// The stored payload bytes behind which the walk of a matching page goes on to no further commit: at two texts of
/// 512 KiB each a walk of [`MAX_READ_ROWS`] decisions would test gigabytes.
pub(crate) const MAX_WALK_BYTES: u64 = 64 * 1024 * 1024;

/// The candidates a matching page with no count reads by id at once where it has fewer rows left to fill, so it reads past
/// candidates its surface does not serve in few reads; their text can make a read smaller. The least number of
/// [`MIN_BEST_BATCH`] grows to it.
const MIN_CANDIDATE_BATCH: usize = 256;

/// The most decisions a page that takes its count asks the serving view about in one statement: a working value, not a
/// measured one, which bounds the rows a statement answers where their texts are short. So 8,192 candidates of short
/// texts are counted in eight statements; a walk that keeps fewer takes fewer, and a first commit walked whole can take
/// more. A statement also ends where the decisions' measured text ([`batch_len`]) passes the page's byte
/// budget, since the rows it is answered hold the registry's part of that text; it names one decision at least.
const COUNTED_PER_STATEMENT: usize = 1024;

/// The least number of decisions a page that takes no count asks for in its first read by id, where it has them: below a
/// `top` of 16 it so reads past some that a scan does not count. That number grows fourfold with each read, up to
/// [`MIN_CANDIDATE_BATCH`], so a page short of a row reads few and one behind thousands of hidden decisions takes
/// few reads; a page that still needs more rows than that asks for as many as it needs. A read takes fewer, though
/// never fewer than the page needs, where more would weigh past what the rows held leave of the byte budget, or past
/// [`MIN_CHUNK_TEXT_BYTES`] where that is more. So beside rows held close to the budget a read can weigh that much
/// past it, and the rows the page keeps stay within it.
const MIN_BEST_BATCH: usize = 16;

/// How many of `candidates` one read by id takes: at most `most`, and of as much text as `budget` holds, one at least.
fn batch_len(candidates: &[MatchingCandidate], most: usize, budget: u64) -> usize {
    let mut bytes: u64 = 0;
    let fits = candidates.iter().take(most).take_while(|candidate| {
        bytes += candidate.payload_bytes + candidate.text_bytes + candidate.unserved_bytes;
        bytes <= budget
    });
    fits.count().max(1)
}

/// A read's `matching` query, with its domain, its most rows, the most it ranks and its asker's room.
pub(crate) struct Matching {
    terms: portable_contract::TermMatcher,
    /// The same terms, for the payloads whose stored bytes decide the count; `None` from
    /// [`portable_contract::AUTOMATON_TERMS`] terms up, which the matcher finds in one reading of the decoded text.
    stored: Option<PayloadTerms>,
    domain_id: String,
    max_rows: usize,
    top: Option<usize>,
    /// Zero where the asker names none.
    room: u64,
}

impl Matching {
    fn new(query: &str, domain_id: &str, max_rows: usize) -> Self {
        let terms = portable_contract::TermMatcher::new(query);
        let few = terms.len() < portable_contract::AUTOMATON_TERMS;
        Self {
            terms,
            stored: few.then(|| PayloadTerms::new(query)),
            domain_id: domain_id.to_owned(),
            max_rows,
            top: None,
            room: 0,
        }
    }

    /// Whether the walk keeps the decision of a stored payload, and how many of the query's terms the text that a page
    /// serves for it holds; `None` for a payload that does not decode as the kernel decodes it, and for one that is kept and
    /// whose texts the masks make longer than the stored payload without its names. A term
    /// that stands inside a secret alone, which the page masks, is no
    /// match, or a caller could learn the secret by its questions. A word that a placeholder alone brings is one.
    ///
    /// Each payload is scanned ahead of the count, whatever the query, and so is each that [`SCANNED`] has forgotten. So
    /// a guess that is right costs the walk no more than one that is wrong.
    fn count(&self, payload: &[u8], scratch: &mut Vec<u8>) -> Option<(bool, usize)> {
        let texts = || {
            let stored = StoredDecision::decode(payload).ok()?;
            Some([stored.summary, stored.rationale])
        };
        match scan(payload, texts) {
            Some(Scan::Masked(shown)) => {
                let (held, count) = self.count_texts(&shown[0], &shown[1]);
                let served = json_string_len(&shown[0]) + json_string_len(&shown[1]);
                // The names are served as well, whatever the payload's spelling, and leave the masked texts no room.
                let room = || {
                    let stored = StoredDecision::decode(payload).ok()?;
                    let names = name_len(AUTHOR, stored.author.as_deref())
                        + name_len(APPLIES_TO, stored.applies_to.as_deref());
                    Some(payload.len().saturating_sub(names))
                };
                (!held || room().is_some_and(|room| served <= room)).then_some((held, count))
            }
            Some(Scan::Clean) | None => self.count_as_stored(payload, scratch),
        }
    }

    /// [`Self::count`] of a payload that the page serves as it stands: whether the walk keeps the decision, and how many
    /// of the query's terms a scan of the portable gateway counts in it; `None` for a payload that does not decode as
    /// the kernel decodes it. A page asked without `top` ranks nothing: its number ends at the first term found and says
    /// no more than the first part.
    ///
    /// The walk keeps a decision where its summary, a line feed and its rationale, the text a page serves, hold a term,
    /// or where the rationale is the record the product's capture keeps of a memory and what was said in it holds one
    /// ([`portable_gateway::said`]). The record stores that text with JSON escapes, and a capital sigma that stands
    /// behind the letter an escape ends in, with no cased letter after it, lowers as a final one there, so the stored
    /// text can lack a term the answered text holds.
    ///
    /// The number is taken of the text the gateway answers and matches: the summary, a line feed and, for such a
    /// record, what was said in it, else the rationale. A decision kept for a word of its record alone has zero.
    ///
    /// A payload whose stored bytes decide the count ([`PayloadTerms::count`]) is not decoded; `scratch` is that
    /// count's buffer, which a walk keeps from one payload to the next. Of any other, a page asked without `top`
    /// tests the two texts one after the other and never builds the joined text: a term holds no line feed, and
    /// lowering a text reads no character across one, so the joined text holds a term exactly where one of the two
    /// does.
    ///
    /// Where those bytes hold no term, what was said holds none either, unless the record spells a character by its
    /// code: every other JSON escape stands for a character no term holds. So a payload with such an escape inside a
    /// text is decoded. For a page that ranks, so is one whose bytes hold a term and the word `memory_capture`: a
    /// record's member `source` has that value, written out or with a character spelled by its code.
    fn count_as_stored(&self, payload: &[u8], scratch: &mut Vec<u8>) -> Option<(bool, usize)> {
        let ranks = self.top.is_some();
        let most = if ranks { usize::MAX } else { 1 };
        let stored = self.stored.as_ref();
        if let Some((count, end)) = stored.and_then(|terms| terms.count(payload, most, scratch)) {
            // The names behind the texts decide nothing.
            let marks = |mark: &[u8]| memchr::memmem::find(&payload[..end], mark).is_some();
            let is_open = match count {
                0 => marks(br"\\u"),
                _ => ranks && (marks(b"memory_capture") || marks(br"\\u")),
            };
            if !is_open {
                return Some((count > 0, count));
            }
        }
        let stored = StoredDecision::decode(payload).ok()?;
        Some(self.count_texts(&stored.summary, &stored.rationale))
    }

    /// Whether a decision with these two texts is kept, and the number of the query's terms in what the gateway answers.
    fn count_texts(&self, summary: &str, rationale: &str) -> (bool, usize) {
        if self.top.is_some() {
            let said = portable_gateway::said(rationale);
            let answered = said.as_deref().unwrap_or(rationale);
            let count = self.terms.matched(&format!("{summary}\n{answered}"));
            let held = count > 0 || said.is_some() && self.terms.matches(rationale);
            (held, count)
        } else {
            let held = self.terms.matches(summary)
                || self.terms.matches(rationale)
                || portable_gateway::said(rationale).is_some_and(|said| self.terms.matches(&said));
            (held, usize::from(held))
        }
    }
}

/// The object ids of `candidates`, for a read by id.
fn ids_of<'a>(candidates: impl IntoIterator<Item = &'a MatchingCandidate>) -> Vec<String> {
    let ids = candidates.into_iter().map(|row| row.object_id.clone());
    ids.collect()
}

/// The count a page that ranks its rows answers beside them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RankedCount {
    /// The member `ranked`: the rows a scan counts among the decisions the page's walk kept.
    Ranked(usize),
    /// The member `ranked_at_most`: the decisions the page's walk kept, one the surface hides among them where its own
    /// newest admission does not hide it on every surface.
    AtMost(usize),
}

/// The candidate of a served row of a walk's candidates. A row served at another commit than its decision's fails the
/// page: its position, and its place in the order of a ranked page, would not be the walk's.
fn candidate_of<'a>(
    listed: &HashMap<&str, &'a MatchingCandidate>,
    row: &VisibleRow,
) -> Result<&'a MatchingCandidate, KernelError> {
    let candidate = listed.get(row.object.object_id.as_str()).copied();
    candidate
        .filter(|candidate| candidate.created_commit_seq == row.object.created_commit_seq)
        .ok_or(KernelError::CorruptCanonicalRow)
}

/// Whether a scan of the portable gateway counts the served row of `candidate`, of the page's domain, by
/// [`portable_contract::ScannedRow`]; `None` for a row that every other clause admits where the stored sizes do not
/// tell whether each text is within the contract's bound.
fn scan_counts(row: &VisibleRow, candidate: &MatchingCandidate) -> Option<bool> {
    let object = &row.object;
    // Asked with no text first, for the other clauses alone.
    let mut scanned = portable_contract::ScannedRow {
        visibility: row.visibility.as_str(),
        labeled: row.labeled,
        sensitivity: object.sensitivity.as_str(),
        source_revision: object.source_revision,
        source_kind: &object.source_kind,
        source_id: &object.source_id,
        longest_text: 0,
    };
    if !scanned.counts() {
        return Some(false);
    }
    // The payload is no shorter than each of its two texts, and the other texts together than the kind among them.
    let longest_text = candidate.payload_bytes.max(candidate.text_bytes);
    scanned.longest_text = usize::try_from(longest_text).unwrap_or(usize::MAX);
    scanned.counts().then_some(true)
}

/// `candidates` in the order of [`portable_contract::rank_counted`], best first, by the number of terms each holds in
/// `matched`; `None` where one has none, and where the registry names another commit for one than its decision does,
/// since its place would then not be that of the row the surface serves. A scan counts a row of zero terms too, so one
/// is added to each number: `rank_counted` leaves out an entry of zero, and orders such a row behind the others.
fn best_first<'a>(
    candidates: &'a [MatchingCandidate],
    matched: &HashMap<String, usize>,
) -> Option<Vec<&'a MatchingCandidate>> {
    let entries = candidates.iter().map(|candidate| {
        let commit = candidate.created_commit_seq;
        if candidate
            .registry_commit_seq
            .is_some_and(|named| named != commit)
        {
            return None;
        }
        Some(portable_contract::Counted {
            matched: 1 + *matched.get(&candidate.object_id)?,
            recency: u64::try_from(commit).ok()?,
            id: candidate.object_id.as_bytes(),
        })
    });
    let entries: Vec<_> = entries.collect::<Option<_>>()?;
    let order = portable_contract::rank_counted(entries.len(), &entries);
    Some(order.into_iter().map(|at| &candidates[at]).collect())
}

/// What a row weighs against the byte budget ahead of its read, which is no less than its encoding where no mask makes
/// its two texts longer than the part of its stored payload that holds them: that payload, which the encoder does not lengthen; six times its other
/// stored texts and its object id once more, since the encoder writes the id twice and a byte as at most six; and 1 KiB,
/// twice what the names and numbers of its members take. The ids the read holds for it and serves in no row are added,
/// for what that read holds in memory.
fn weight(candidate: &MatchingCandidate) -> u64 {
    let texts = candidate.text_bytes + candidate.object_id.len() as u64;
    candidate.payload_bytes + 6 * texts + candidate.unserved_bytes + 1024
}

/// The object ids of the rows a scan counts among `candidates`, as the serving view answers for them, with no payload
/// and no decision read; `None` where [`ranked_rows`] gives way on a row or on the text of a candidate.
fn counted_ids<'a>(
    candidates: &[MatchingCandidate],
    listed: &HashMap<&str, &'a MatchingCandidate>,
    visible: impl Fn(&[String]) -> Result<VisibleAsOf, KernelError>,
) -> Result<Option<HashSet<&'a str>>, KernelError> {
    let page_budget = MAX_READ_ROW_BYTES as u64;
    let mut counted = HashSet::new();
    let mut rest = candidates;
    while let Some(first) = rest.first() {
        if first.text_bytes + first.unserved_bytes > page_budget {
            return Ok(None);
        }
        let taken = batch_len(rest, COUNTED_PER_STATEMENT, page_budget);
        let (asked, later) = rest.split_at(taken);
        rest = later;
        for row in visible(&ids_of(asked))?.rows {
            let candidate = candidate_of(listed, &row)?;
            match scan_counts(&row, candidate) {
                None => return Ok(None),
                Some(true) => {
                    counted.insert(candidate.object_id.as_str());
                }
                Some(false) => {}
            }
        }
    }
    Ok(Some(counted))
}

/// The rows of a matching page asked with `top`, in serving order, with its count: of the rows a scan of the
/// portable gateway counts among `candidates` ([`scan_counts`]), the best `top` in the contract's reference order,
/// ranked by the terms each holds in `matched` ahead of their reads by id. `visible` asks the serving view for the rows
/// it serves of some ids, and `by_id` reads them whole, both at the page's snapshot and behind its position. The cut at
/// `top` asks no row's expiry, which is the asker's to judge.
///
/// Where the candidates are no more than the asker's `room`, the page answers their number and reads them by id, best
/// first, until it holds `top` rows a scan counts. Else it asks the serving view which of them a scan counts, which
/// reads no payload and no decision, answers how many, and reads by id the rows it holds alone.
///
/// `None` where the page cannot rank ahead of its reads, and is served as one asked without `top`, with the rows and the
/// next position that [`matching_page`] states for a page with no count:
/// - the walk kept no more than `top` candidates, so there is nothing to choose;
/// - a candidate has no count of terms: its payload is too long to be tested or does not decode, or the masks make its
///   texts longer than that payload without its names, whose size stands for them in its [`weight`] and in what a scan
///   counts;
/// - the registry names another commit for a candidate than its decision does;
/// - the stored text of a candidate to count and its unserved ids pass the byte budget alone;
/// - the stored sizes of a served row that every other clause admits do not tell whether a scan counts it;
/// - the rows the page still needs weigh more, by their [`weight`], than one read may, or a row it would hold brings
///   those it holds past the byte budget;
/// - a read by id, each in a transaction of its own, cut its rows or did not serve each row the serving view named.
fn ranked_rows(
    matching: &Matching,
    candidates: &[MatchingCandidate],
    listed: &HashMap<&str, &MatchingCandidate>,
    matched: HashMap<String, usize>,
    visible: impl Fn(&[String]) -> Result<VisibleAsOf, KernelError>,
    by_id: impl Fn(&[String], (usize, usize), bool) -> Result<ReadResponse, KernelError>,
) -> Result<Option<(PageRows, RankedCount)>, KernelError> {
    let Some(top) = matching.top.filter(|top| candidates.len() > *top) else {
        return Ok(None);
    };
    let Some(mut order) = best_first(candidates, &matched) else {
        return Ok(None);
    };
    drop(matched);
    let count = if candidates.len() as u64 <= matching.room {
        RankedCount::AtMost(candidates.len())
    } else {
        let Some(counted) = counted_ids(candidates, listed, visible)? else {
            return Ok(None);
        };
        order.retain(|candidate| counted.contains(candidate.object_id.as_str()));
        order.truncate(top);
        RankedCount::Ranked(counted.len())
    };
    // A page that took its count holds every row left in `order`, so it reads them at once or gives way.
    let page_budget = MAX_READ_ROW_BYTES as u64;
    let mut rows: PageRows = Vec::new();
    let mut held: u64 = 0;
    let mut least = MIN_BEST_BATCH;
    let mut rest = &order[..];
    while rows.len() < top && !rest.is_empty() {
        let needed = (top - rows.len()).min(rest.len());
        // One read may weigh this much at least, as in the page without `top`, so that rows held close to the budget do
        // not have it read the candidates behind them one by one; what the page holds is asked at each row.
        let budget = (page_budget - held).max(MIN_CHUNK_TEXT_BYTES);
        let mut weighs = 0;
        let fits = rest.iter().take(needed.max(least)).take_while(|row| {
            weighs += weight(row);
            weighs <= budget
        });
        let taken = fits.count();
        if taken < needed {
            return Ok(None);
        }
        least = MIN_CANDIDATE_BATCH.min(4 * least);
        let (batch, later) = rest.split_at(taken);
        rest = later;
        let ids = ids_of(batch.iter().copied());
        let mut response = by_id(&ids, (ids.len(), MAX_READ_ROW_BYTES), true)?;
        if response.truncated || response.decisions.values().any(|decision| decision.erased) {
            return Ok(None);
        }
        let served = response.rows.into_iter();
        let mut served: HashMap<String, VisibleRow> = served
            .map(|row| (row.object.object_id.clone(), row))
            .collect();
        for candidate in batch {
            if rows.len() == top {
                break;
            }
            let Some(row) = served.remove(&candidate.object_id) else {
                continue;
            };
            match scan_counts(&row, candidate_of(listed, &row)?) {
                None => return Ok(None),
                Some(true) => {
                    held += weight(candidate);
                    if held > page_budget {
                        return Ok(None);
                    }
                    let decision = response.decisions.remove(&candidate.object_id);
                    let decision = decision.map(PageDecision::from_row);
                    rows.push((row, decision));
                }
                Some(false) => {}
            }
        }
    }
    if matches!(count, RankedCount::Ranked(_)) && rows.len() < order.len() {
        return Ok(None);
    }
    rows.sort_unstable_by(|(left, _), (right, _)| serving_order(left, right));
    Ok(Some((rows, count)))
}

/// The first rows after `before` in serving order, at most `max_rows`, of the decision objects of the domain that
/// the project's surface serves and whose text, or what was said in a capture's record, holds a term of the query
/// ([`Matching::count`]), with the position a pager sends as
/// `before` for the next page where the page leaves rows unread; or, asked with `top`, the best `top` of the rows a
/// scan counts, with their count and the position behind the walk where its bound ended it, where the page can rank
/// them ahead of its reads ([`ranked_rows`]). What follows is of a page with no count.
///
/// The kernel walks the decisions after `before` under the project's scopes, newest commit first, and tests each
/// stored payload with the query's terms, but that of a decision whose own newest admission hides it on every surface,
/// which it counts and leaves untested; a walk counts at most [`MAX_READ_ROWS`] decisions, the rows a plain page
/// holds, past which it counts only a first commit that alone holds more, goes on to no further commit once their
/// payloads pass [`MAX_WALK_BYTES`], and ends between two commits. The walk and the reads by id take the scopes they read by from
/// `lists`, the route's slot. The candidates it keeps are read by id through [`read_visible_page`], so
/// each row served passes every check a plain page's row passes, at the page's snapshot; a candidate of another
/// domain is left out there. The reads by id count the candidates' stored payload sizes as one read of them all
/// would, so the page ends where one such read would: at `max_rows` served rows, where the payload sizes pass the
/// budget with the page's first row kept, ahead of a row behind its first whose stored text passes the frame, behind the walk's last commit where its bound ended it, or at the end of
/// the rows. The rows' ends are decided by served rows alone, so a candidate the surface does not serve shapes no
/// such end; the walk's cut follows each decision it counted, served or not.
/// The next position is the page's last row where a served row stands behind it, and the newest commit that holds
/// a decision the walk would count and did not, with an empty object id, where the walk's bound ended the page.
///
/// A read by id holds the kinds, the registry texts and the ids of its rows beside their payloads, so each takes
/// candidates of as much text as the budget leaves, or of [`MIN_CHUNK_TEXT_BYTES`], one at least, and none is read
/// once the text of a page of two rows or more passes the budget: the encoder cuts such a page. So a page holds of
/// these texts the budget, one such batch and one row at most, and beside them the object ids of the walk's candidates and the ids
/// of its rows' approvals.
#[allow(clippy::too_many_arguments)] // The page's position travels with its query, its route's lists and its budget.
fn matching_page(
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    as_of: Option<i64>,
    before: Option<ReadCursor>,
    matching: &Matching,
    lists: &ScopeListSlot,
    budget: &EvalBudget,
) -> Result<(Page, Option<ReadCursor>, Option<RankedCount>), KernelError> {
    let requested = match as_of {
        Some(as_of) => as_of,
        None => store.snapshot_tip_within_budget(budget)?,
    };
    let mut scratch = Vec::new();
    // The number of the query's terms a scan counts in each decision the walk keeps, under its object id, for a page
    // that ranks. A payload that does not decode is kept with no number, so the read by id fails the page that serves it among its
    // rows, as a plain page's read fails.
    let mut matched: HashMap<String, usize> = HashMap::new();
    let walk = store.matching_decisions_within_budget(
        requested,
        before.as_ref().map(ReadCursor::position),
        project.scope_term(),
        project.scope(),
        Some(&project.scope_id()),
        lists,
        kernel::WalkBounds {
            decisions: MAX_READ_ROWS,
            payload_bytes: MAX_WALK_BYTES,
            largest_payload: crate::dispatch::MAX_WIRE_BODY_BYTES as u64,
        },
        &mut |object_id, payload| {
            let count = matching.count(payload, &mut scratch);
            if matching.top.is_some()
                && let Some((true, count)) = count
            {
                matched.insert(object_id.to_owned(), count);
            }
            count.is_none_or(|(held, _)| held)
        },
        budget,
    )?;
    let listed: HashMap<&str, &MatchingCandidate> = walk
        .candidates
        .iter()
        .map(|candidate| (candidate.object_id.as_str(), candidate))
        .collect();
    let walk_end = walk.cut.map(|commit| ReadCursor {
        created_commit_seq: commit,
        object_id: String::new(),
    });
    let after = before.as_ref();
    let visible = |ids: &[String]| {
        let selection = RowSelection::DomainObjects(ids, &matching.domain_id, &listed);
        selected_rows(
            store,
            project,
            surface,
            requested,
            selection,
            after,
            Some(budget),
            Some(lists),
        )
    };
    let page_budget = MAX_READ_ROW_BYTES as u64;
    // The serving view says which of the overwritten decisions this route was served, so one that is hidden from it is not
    // counted. A text that is lost behind the walk shows in the read that gives it.
    let served_among = |mut rest: &[MatchingCandidate]| {
        let mut places = BTreeSet::new();
        while !rest.is_empty() {
            let taken = batch_len(rest, COUNTED_PER_STATEMENT, page_budget);
            let (asked, later) = rest.split_at(taken);
            rest = later;
            places.extend(visible(&ids_of(asked))?.rows.iter().map(place_of));
        }
        Ok::<_, KernelError>(places)
    };
    let overtaken = RefCell::new(served_among(&walk.erased)?);
    // A matching decision that the class of its evidence has hidden since `requested` is no row of a page. One whose text
    // the page carries is not counted.
    let note_hidden = |rows: &PageRows| {
        if walk.candidates.is_empty() {
            return Ok(());
        }
        let classed = store.decisions_classed_since(&matching.domain_id, requested, budget)?;
        let is_classed = |it: &&MatchingCandidate| classed.contains(&it.object_id);
        let classed: Vec<_> = (walk.candidates.iter().filter(is_classed).cloned()).collect();
        let mut stand = served_among(&classed)?;
        stand.extend(rows.iter().map(|(row, _)| place_of(row)));
        let places = classed
            .into_iter()
            .map(|it| (Reverse(it.created_commit_seq), it.object_id));
        overtaken
            .borrow_mut()
            .extend(places.filter(|place| !stand.contains(place)));
        Ok::<_, KernelError>(())
    };
    let by_id = |ids: &[String], caps: (usize, usize), keeps_first_row: bool| {
        let response = read_visible_page(
            store,
            project,
            surface,
            Some(requested),
            RowSelection::DomainObjects(ids, &matching.domain_id, &listed),
            after,
            caps,
            keeps_first_row,
            Some(budget),
            Some(lists),
        )?;
        let is_erased = |row: &&VisibleRow| {
            let decision = response.decisions.get(&row.object.object_id);
            decision.is_some_and(|decision| decision.erased)
        };
        let lost = response.rows.iter().filter(is_erased).map(place_of);
        overtaken.borrow_mut().extend(lost);
        Ok(response)
    };
    // A page that gives a count holds only rows that a scan counts, and a scan counts no erased one. Where a candidate is
    // one, the page is served as one asked without `top`, with each row that it has.
    let holds_erased = (walk.erased.iter()).any(|it| listed.contains_key(it.object_id.as_str()));
    let ranked = match holds_erased {
        true => None,
        false => ranked_rows(matching, &walk.candidates, &listed, matched, visible, by_id)?,
    };
    if let Some((rows, count)) = ranked {
        note_hidden(&rows)?;
        let page = Page {
            known_as_of: requested,
            tip: walk.tip,
            rows,
            truncated: walk_end.is_some(),
            overtaken: overtaken.take(),
        };
        return Ok((page, walk_end, Some(count)));
    }
    let mut rest = &walk.candidates[..];
    let mut rows: PageRows = Vec::new();
    let mut payload_bytes: u64 = 0;
    let mut text_bytes: u64 = 0;
    let next = loop {
        if text_bytes > page_budget
            && let [_, .., (last, _)] = &rows[..]
        {
            break Some(ReadCursor::of(last));
        }
        if rest.is_empty() {
            break walk_end;
        }
        // A page at its cap, or whose lone first row's payload passed the budget, reads on with a cap of no row, so it
        // says rows follow where a served row does.
        let rows_left = if payload_bytes > page_budget {
            0
        } else {
            matching.max_rows - rows.len()
        };
        let batch_budget = (page_budget.saturating_sub(text_bytes)).max(MIN_CHUNK_TEXT_BYTES);
        let taken = batch_len(rest, rows_left.max(MIN_CANDIDATE_BATCH), batch_budget);
        let (batch, later) = rest.split_at(taken);
        rest = later;
        let budget_left = page_budget.saturating_sub(payload_bytes);
        let caps = (
            rows_left,
            usize::try_from(budget_left).unwrap_or(usize::MAX),
        );
        let response = by_id(&ids_of(batch), caps, rows.is_empty())?;
        let cut = response.truncated;
        for (row, decision) in Page::from(response).rows {
            let candidate = candidate_of(&listed, &row)?;
            payload_bytes = payload_bytes.saturating_add(candidate.payload_bytes);
            text_bytes = text_bytes.saturating_add(candidate.payload_bytes + candidate.text_bytes);
            rows.push((row, decision));
        }
        if cut && let Some((row, _)) = rows.last() {
            break Some(ReadCursor::of(row));
        }
    };
    note_hidden(&rows)?;
    let page = Page {
        known_as_of: requested,
        tip: walk.tip,
        rows,
        truncated: next.is_some(),
        overtaken: overtaken.take(),
    };
    Ok((page, next, None))
}

pub(crate) fn read_visible(
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    as_of: Option<i64>,
    selection: RowSelection<'_>,
) -> Result<ReadResponse, KernelError> {
    read_visible_within(
        store,
        project,
        surface,
        as_of,
        selection,
        (MAX_READ_ROWS, MAX_READ_ROW_BYTES),
    )
}

/// The project's visible decisions of one domain at `as_of` in serving order.
/// The rows carry no payload, so
/// a caller that judges each row before a cap applies walks them and loads
/// the payloads of one bounded page at a time.
///
/// [`super::kept_lists`] keeps the answer and replays it. It rests on two reads of the Kernel,
/// [`KernelStore::visible_domain_decisions_as_of_in_scope`] and [`KernelStore::scope_terms`], whose rule
/// [`KernelStore::changed_since`] states and a Kernel test holds. No test sees another read added here: one of the
/// store needs that rule to hold for it, and one of a clock, a file or a setting needs a place in the key.
pub(crate) fn domain_decisions_in_serving_order(
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    as_of: i64,
    domain_id: &str,
) -> Result<Vec<VisibleRow>, KernelError> {
    let visible = store.visible_domain_decisions_as_of_in_scope(
        surface,
        as_of,
        domain_id,
        Some(project.scope_term()),
    )?;
    let selection = RowSelection::DomainDecisions(domain_id);
    let mut filter = ScopeFilter::new(project);
    let mut terms = stored_terms(store);
    let mut rows = Vec::new();
    for row in visible.rows {
        if selection.keeps(&row) && filter.matches(row.scope_id.as_deref(), &mut terms)? {
            rows.push(ServingOrderLast(row));
        }
    }
    rows.sort();
    Ok(rows.into_iter().map(|entry| entry.0).collect())
}

/// [`read_visible`] under the given row and payload-byte caps.
pub(crate) fn read_visible_within(
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    as_of: Option<i64>,
    selection: RowSelection<'_>,
    caps: (usize, usize),
) -> Result<ReadResponse, KernelError> {
    read_visible_page(
        store, project, surface, as_of, selection, None, caps, false, None, None,
    )
}

/// The rows of the project's surface at `requested` that `selection` admits, those after `before` in serving order when
/// `before` is set, in no order of serving: what the serving view and the route's scope filter pass, before any payload
/// size or decision is read. A `budget` ends the read as [`read_visible_page`] states.
#[allow(clippy::too_many_arguments)] // The page's position travels with the read's budget and its route's lists.
fn selected_rows(
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    requested: i64,
    selection: RowSelection<'_>,
    before: Option<&ReadCursor>,
    budget: Option<&EvalBudget>,
    lists: Option<&ScopeListSlot>,
) -> Result<VisibleAsOf, KernelError> {
    // The kernel keeps rows whose scope names another project out of the
    // snapshot, so the read costs the project's rows and not the store's. A
    // selection of one domain's decisions is matched in the kernel query too, so
    // rows of other domains are never decoded or judged; a selection of named
    // objects of one domain leaves the other domains' rows out behind the fold.
    let scope = project.scope_term();
    let mut filter = ScopeFilter::new(project);
    let mut stored = stored_terms(store);
    let mut terms = |scope_id: &str| match budget {
        Some(budget) => store.scope_terms_within_budget(scope_id, budget),
        None => stored(scope_id),
    };
    let mut visible = match (selection, budget) {
        (RowSelection::Objects(ids) | RowSelection::DomainObjects(ids, ..), Some(budget)) => store
            .visible_as_of_in_scope_within_budget(
                surface,
                requested,
                Some(ids),
                Some(scope),
                lists,
                budget,
            )?,
        (RowSelection::Objects(ids) | RowSelection::DomainObjects(ids, ..), None) => {
            store.visible_as_of_in_scope(surface, requested, Some(ids), Some(scope))?
        }
        (
            RowSelection::DomainDecisions(domain_id)
            | RowSelection::ScopedDomainDecisions(domain_id, _),
            Some(budget),
        ) => store.visible_domain_decisions_as_of_in_scope_within_budget(
            surface,
            requested,
            domain_id,
            Some(scope),
            budget,
        )?,
        (
            RowSelection::DomainDecisions(domain_id)
            | RowSelection::ScopedDomainDecisions(domain_id, _),
            None,
        ) => store.visible_domain_decisions_as_of_in_scope(
            surface,
            requested,
            domain_id,
            Some(scope),
        )?,
    };
    // The rows are filtered where they stand: a read of a whole domain can hold any number of them.
    let mut failed = None;
    visible.rows.retain(|row| {
        failed.is_none()
            && selection.keeps(row)
            && before.is_none_or(|cursor| cursor.position().precedes(&row.object))
            && (filter.matches(row.scope_id.as_deref(), &mut terms)).unwrap_or_else(|error| {
                failed = Some(error);
                false
            })
    });
    match failed {
        Some(error) => Err(error),
        None => Ok(visible),
    }
}

/// The selected rows of the project's surface under the given row and payload-byte caps, applied to rows after `before` in serving
/// order when `before` is set. With `keeps_first_row`, the cut by payload bytes keeps the first row whatever it weighs, as a page of
/// `kernel.read` does; at that route's caps no payload the commit writes today passes the budget alone (two texts of 512 KiB,
/// each escaped at most six bytes to one, store about 6 MiB), so the rule guards a store whose bounds grow. With a `budget`, each wait for a pooled reader ends at its deadline or interrupt, and a read by ids ends
/// there inside its statement, as do the decision payload-size and decision reads, which run on the limited reader. A read by ids
/// under a `budget` takes the scopes it reads by from `lists`, its route's slot.
#[allow(clippy::too_many_arguments)] // The page's position and caps travel with the read's budget.
pub(crate) fn read_visible_page(
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    as_of: Option<i64>,
    selection: RowSelection<'_>,
    before: Option<&ReadCursor>,
    (max_rows, max_row_bytes): (usize, usize),
    keeps_first_row: bool,
    budget: Option<&EvalBudget>,
    lists: Option<&ScopeListSlot>,
) -> Result<ReadResponse, KernelError> {
    let requested = match (as_of, budget) {
        (Some(as_of), _) => as_of,
        (None, Some(budget)) => store.snapshot_tip_within_budget(budget)?,
        (None, None) => store.tip()?,
    };
    let visible = selected_rows(
        store, project, surface, requested, selection, before, budget, lists,
    )?;
    // `ScopeFilter` judges scope-term operators the kernel query keeps for the caller, so the row bound cannot be a SQL `LIMIT`; it applies here, after the filter.
    let mut newest = NewestRows::new(max_rows);
    for row in visible.rows {
        newest.push(row);
    }
    let (mut rows, mut truncated) = newest.finish();
    // Payload sizes are read before any payload: a project can retain [`MAX_READ_ROWS`] decisions of ~1 MiB each, and materializing them all would allocate gigabytes for rows the serialization budget can never carry. A serialized row is at least its payload bytes, so cutting where cumulative payload size passes the budget keeps every row the serializer could keep.
    let decision_ids: Vec<String> = rows
        .iter()
        .filter(|row| row.object.object_kind == "decision")
        .map(|row| row.object.object_id.clone())
        .collect();
    let payload_sizes: HashMap<String, u64> = match budget {
        Some(budget) => store.decision_payload_sizes_as_of_limited(
            &decision_ids,
            visible.known_as_of,
            budget,
        )?,
        None => store.decision_payload_sizes_as_of(&decision_ids, visible.known_as_of)?,
    }
    .into_iter()
    .collect();
    // A visible decision-kind row without its typed decision row at the same snapshot is a
    // canonical-integrity break. Serving it with `decision: null` would be indistinguishable
    // from a non-decision row and silently drop it from memory surfaces, so the read fails
    // closed instead.
    if decision_ids
        .iter()
        .any(|id| !payload_sizes.contains_key(id))
    {
        return Err(KernelError::CorruptCanonicalRow);
    }
    let mut cumulative_payload_bytes: u64 = 0;
    let mut cutoff = rows.len();
    for (index, row) in rows.iter().enumerate() {
        // A first row kept whatever it weighs is refused where its payload passes the frame, which no commit writes,
        // before the payload is read; every row behind a kept heavy first row is cut, whatever its kind. A matching
        // page's row is held to the frame by its payload and its other stored texts together, and is cut behind
        // another row as a row past the payload budget is.
        let size = match row.object.object_kind.as_str() {
            "decision" => *payload_sizes.get(&row.object.object_id).unwrap_or(&0),
            _ => 0,
        };
        let texts = match selection {
            RowSelection::DomainObjects(.., measured) => {
                let candidate = measured.get(row.object.object_id.as_str());
                candidate
                    .ok_or(KernelError::CorruptCanonicalRow)?
                    .text_bytes
            }
            _ => 0,
        };
        let past_frame = size.saturating_add(texts) > crate::dispatch::MAX_WIRE_BODY_BYTES as u64;
        cumulative_payload_bytes = cumulative_payload_bytes.saturating_add(size);
        if (cumulative_payload_bytes > max_row_bytes as u64 || past_frame)
            && (index > 0 || !keeps_first_row)
        {
            cutoff = index;
            break;
        }
        if past_frame {
            return Err(KernelError::CorruptCanonicalRow);
        }
    }
    if cutoff < rows.len() {
        rows.truncate(cutoff);
        truncated = true;
    }
    let retained_decision_ids: Vec<String> = rows
        .iter()
        .filter(|row| row.object.object_kind == "decision")
        .map(|row| row.object.object_id.clone())
        .collect();
    #[cfg(test)]
    if !retained_decision_ids.is_empty() {
        canonical_memory::run_read_cut("texts");
    }
    let decisions: HashMap<String, DecisionRow> = match budget {
        Some(budget) => store.decisions_for_objects_as_of_limited(
            &retained_decision_ids,
            visible.known_as_of,
            budget,
        )?,
        None => store.decisions_for_objects_as_of(&retained_decision_ids, visible.known_as_of)?,
    }
    .into_iter()
    .map(|decision| (decision.object_id.clone(), decision))
    .collect();
    if retained_decision_ids
        .iter()
        .any(|id| !decisions.contains_key(id))
    {
        return Err(KernelError::CorruptCanonicalRow);
    }
    Ok(ReadResponse {
        known_as_of: visible.known_as_of,
        tip: visible.tip,
        rows,
        truncated,
        decisions,
        line_marks: HashMap::new(),
    })
}

/// Where a rationale is a JSON object, as a capture writes it, each string in it is a text of its own: a mask over
/// the whole can take the quote that ends a string along. A string or a number that is the value of a member is scanned
/// once more behind its name, by which alone some secrets are known (`{"passcode": 4321}`). So each byte is scanned twice
/// at most. An element of an array has no name ahead of it, for the scan that a commit makes either. What the mask changes
/// is written anew as a string, the name of a member as well, and all else stays as it is spelled. An object is one where
/// the portable gateway reads a capture's record from it, however deep it goes and whatever its numbers are.
///
/// The rationale of a host's reference is judged as its hand-in is, by each field and by all of them as they are stored:
/// an escape can hide a secret from the scan of the whole, and two fields can make one together, which a mask would leave
/// in both. So the placeholder stands for all of a rationale that this build would refuse.
fn masked_rationale(rationale: &str) -> String {
    if let Ok((_, fields)) = serde_json::from_str::<(i64, Vec<String>)>(rationale) {
        let is_clean = |text: &str| masked_text(text) == text;
        let is_kept = is_clean(rationale) && fields.iter().all(|field| is_clean(field));
        return if is_kept { rationale } else { UNJUDGED }.to_owned();
    }
    if serde_json::from_str::<BTreeMap<String, &RawValue>>(rationale).is_err() {
        return masked_text(rationale);
    }
    let bytes = rationale.as_bytes();
    let mut shown = String::with_capacity(rationale.len());
    // Where the text begins that is not copied yet, and where the next token is looked for.
    let (mut kept, mut at) = (0, 0);
    // The name whose value comes next, as a JSON string.
    let mut name: Option<String> = None;
    while let Some(byte) = bytes.get(at) {
        let start = at;
        at += 1;
        // Between a name and its value stand a colon and blanks alone.
        if matches!(byte, b'{' | b'[' | b',' | b'}' | b']') {
            name = None;
        }
        if *byte == b'"' {
            at = string_end(bytes, start);
        } else if matches!(byte, b'-' | b'0'..=b'9') {
            let rest = bytes[at..].iter();
            at += rest
                .take_while(|byte| matches!(**byte, b'0'..=b'9' | b'+' | b'-' | b'.' | b'e' | b'E'))
                .count();
        } else {
            continue;
        }
        let token = &rationale[start..at];
        let is_name = *byte == b'"' && rationale[at..].trim_ascii_start().starts_with(':');
        let masked = masked_token(token, name.take().as_deref());
        if let Some(masked) = &masked {
            shown.push_str(&rationale[kept..start]);
            shown.push_str(masked);
            kept = at;
        }
        if is_name {
            // A name can spell a letter by its code. It is held as it is stored, since a mark in it can hide what it says.
            name = (serde_json::from_str::<String>(token).ok()).map(|name| json_string(&name));
        }
    }
    shown.push_str(&rationale[kept..]);
    shown
}

/// What stands for a token that no scan can judge, as for a text whose scan fails ([`masked_text`]).
const UNJUDGED: &str = "<REDACTED:secret>";

/// The JSON string to put in the place of `token`, a string or a number of a JSON text and the value of the member `name`
/// where it has one; `None` where it stays as it is. A token that cannot be judged gives way to a placeholder, and no other with it.
fn masked_token(token: &str, name: Option<&str>) -> Option<String> {
    let unjudged = || Some(json_string(UNJUDGED));
    let is_string = token.starts_with('"');
    // The token as this build spells it, and what it tells by itself.
    let (value, alone) = if is_string {
        // One with half of a pair of surrogates does not decode.
        let Ok(text) = serde_json::from_str::<String>(token) else {
            return unjudged();
        };
        let Ok(found) = find_windowed_durable_text(&text) else {
            return unjudged();
        };
        (json_string(&text), in_its_spelling(&text, found))
    } else {
        (token.to_owned(), Findings::default())
    };
    // Both scans see the value as it is stored: a mark of the first could hide a larger secret from the second.
    let named = if let Some(name) = name {
        let head = format!("{{{name}: ");
        let Ok(found) = find_windowed_durable_text(&format!("{head}{value}}}")) else {
            return unjudged();
        };
        // One that runs on over the closing quote ends ahead of it. One that begins with the opening quote is the whole value.
        let (start, end) = (head.len(), head.len() + value.len());
        let is_whole = !found.within(start..start + 1).is_empty();
        found.within(start..end - usize::from(is_string && !is_whole))
    } else {
        Findings::default()
    };
    let found = named.join(alone);
    if found.is_empty() {
        return None;
    }
    let Ok(marked) = found.mark(&value) else {
        return unjudged();
    };
    // The mask of a mask is the same.
    if marked.text == value {
        return None;
    }
    // A mark inside the quotes leaves a string. One that took a quote along, or a number, stands for the whole value.
    if is_string && serde_json::from_str::<String>(&marked.text).is_ok() {
        return Some(marked.text);
    }
    let kind = &marked.detections.first()?.secret_type;
    Some(json_string(&format!("<REDACTED:{kind}>")))
}

/// What was `found` in `text`, at the places that they have in its JSON string. One pass over the text finds what its
/// spelling adds ahead of each place, however many there are.
fn in_its_spelling(text: &str, found: Findings) -> Findings {
    if found.is_empty() {
        return found;
    }
    // From which byte of the text on how many bytes have been added: the quote, and what each escape takes beyond its byte.
    let mut added = vec![(0, 1)];
    let mut so_far = 1;
    for (at, byte) in text.bytes().enumerate() {
        let (_, spelled) = escape(byte);
        if spelled > 1 {
            so_far += spelled - 1;
            added.push((at + 1, so_far));
        }
    }
    found.moved(|at| at + added[added.partition_point(|(from, _)| *from <= at) - 1].1)
}

fn json_string(text: &str) -> String {
    Value::from(text).to_string()
}

/// Behind the string whose quote stands at `open` in a valid JSON text.
fn string_end(bytes: &[u8], open: usize) -> usize {
    let mut at = open + 1;
    while let Some(found) = memchr::memchr2(b'"', b'\\', &bytes[at..]) {
        at += found;
        if bytes[at] == b'"' {
            return at + 1;
        }
        at += 2;
    }
    bytes.len()
}

fn write_optional_str(body: &mut Vec<u8>, value: Option<&str>) {
    match value {
        Some(value) => push_json_string(body, value),
        None => body.extend_from_slice(b"null"),
    }
}

fn write_int(body: &mut Vec<u8>, value: i64) {
    let mut digits = [0u8; 20];
    let mut first = digits.len();
    let mut rest = value.unsigned_abs();
    loop {
        first -= 1;
        digits[first] = b'0' + (rest % 10) as u8;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    if value < 0 {
        body.push(b'-');
    }
    body.extend_from_slice(&digits[first..]);
}

/// Appends one row in its wire shape. Keys are written in the sorted order a `serde_json::Map` emits and values as
/// `serde_json` encodes them, so the bytes equal the encoding of the row's `json!` tree.
fn write_row(
    body: &mut Vec<u8>,
    row: &VisibleRow,
    decision: Option<&PageDecision>,
    known_as_of: i64,
) {
    let object = &row.object;
    body.extend_from_slice(b"{\"decision\":");
    match decision.map(PageDecision::masked) {
        Some(decision) => {
            body.extend_from_slice(b"{\"decision_kind\":");
            push_json_string(body, &decision.decision_kind);
            body.extend_from_slice(b",\"payload\":{");
            if let Some(applies_to) = decision.applies_to_json() {
                body.extend_from_slice(b"\"applies_to\":");
                body.extend_from_slice(applies_to);
                body.push(b',');
            }
            if let Some(author) = decision.author_json() {
                body.extend_from_slice(b"\"author\":");
                body.extend_from_slice(author);
                body.push(b',');
            }
            body.extend_from_slice(b"\"rationale\":");
            body.extend_from_slice(decision.rationale_json());
            body.extend_from_slice(b",\"summary\":");
            body.extend_from_slice(decision.summary_json());
            body.extend_from_slice(b"}}");
        }
        None => body.extend_from_slice(b"null"),
    }
    if decision.is_some_and(|decision| decision.erased) {
        body.extend_from_slice(b",\"erased\":true");
    }
    body.extend_from_slice(b",\"labeled\":");
    body.extend_from_slice(if row.labeled { b"true" } else { b"false" });
    body.extend_from_slice(b",\"object\":{\"created_commit_seq\":");
    write_int(body, object.created_commit_seq);
    body.extend_from_slice(b",\"domain_id\":");
    push_json_string(body, &object.domain_id);
    body.extend_from_slice(b",\"invalidated_commit_seq\":");
    match object.invalidated_commit_seq {
        Some(invalidated) => write_int(body, invalidated),
        None => body.extend_from_slice(b"null"),
    }
    body.extend_from_slice(b",\"object_id\":");
    push_json_string(body, &object.object_id);
    body.extend_from_slice(b",\"object_kind\":");
    push_json_string(body, &object.object_kind);
    body.extend_from_slice(b",\"sensitivity\":");
    push_json_string(body, object.sensitivity.as_str());
    body.extend_from_slice(b",\"source_id\":");
    push_json_string(body, &object.source_id);
    body.extend_from_slice(b",\"source_kind\":");
    push_json_string(body, &object.source_kind);
    body.extend_from_slice(b",\"source_revision\":");
    write_int(body, object.source_revision);
    body.extend_from_slice(b",\"superseded_by\":");
    write_optional_str(body, object.superseded_by.as_deref());
    body.extend_from_slice(b"},\"scope_id\":");
    write_optional_str(body, row.scope_id.as_deref());
    body.extend_from_slice(b",\"token\":{\"known_as_of\":");
    write_int(body, known_as_of);
    body.extend_from_slice(b",\"object_id\":");
    push_json_string(body, &object.object_id);
    body.extend_from_slice(b"},\"visibility\":");
    push_json_string(body, row.visibility.as_str());
    body.push(b'}');
}

/// Encodes the read's response body: the envelope and the longest prefix of the page's rows whose encoding fits
/// [`MAX_READ_ROW_BYTES`], or the page's first row whatever its encoding weighs. Each row is encoded once, straight
/// into the body, and a row after the first that passes the budget is taken back out. Rows are newest first, so the
/// budget retains a contiguous prefix of the most recent rows. `truncated` reports rows the read or the budget left
/// out.
fn encode_page(page: &Page, gated: bool) -> Result<Vec<u8>, EncodeError> {
    encode(page, Pager::plain(gated), &|| false)
}

/// Why a page has no body.
#[derive(Debug)]
enum EncodeError {
    /// The request ended ahead of the page's last row.
    Stopped,
    Serialize(serde_json::Error),
}

impl From<serde_json::Error> for EncodeError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialize(error)
    }
}

/// What a page's body carries beside its rows.
enum Pager<'a> {
    /// A plain page, judged by the serving policy or not, with the ids of its `block_left_out`.
    Plain {
        gated: bool,
        left_out: Option<Vec<String>>,
    },
    /// A matching page, with the position its pager sends as `before` where the page leaves rows unread; where the
    /// byte budget cuts the page's rows, `next` is the last row the body holds. A page that ranked its rows carries
    /// its count, where that budget does not cut it.
    Matching {
        next: Option<ServingPosition<'a>>,
        count: Option<RankedCount>,
    },
}

impl Pager<'_> {
    /// A plain page that says nothing of the room of a block.
    fn plain(gated: bool) -> Self {
        Self::Plain {
            gated,
            left_out: None,
        }
    }
}

/// The body of [`encode_page`], with the members `next`, where a matching page leaves rows out, and `ranked` or
/// `ranked_at_most`, where it ranked them, behind `known_as_of`. A page the byte budget cuts carries no count: with
/// fewer rows than its count it is an error, since its rows need not be consecutive and no position is known to name where
/// a reader goes on, and with as many it ends at the cut as any other. [`weight`] keeps [`ranked_rows`] from both.
/// `stopped` is asked ahead of each row, whose texts can take a scan for secrets, and a page that it stops has no body.
/// The scan of one row goes on to that row's end.
fn encode(
    page: &Page,
    pager: Pager<'_>,
    stopped: &dyn Fn() -> bool,
) -> Result<Vec<u8>, EncodeError> {
    // A typical memory row encodes to about 1 KiB; the envelope is under 200 bytes.
    let capacity = MAX_READ_ROW_BYTES.min(page.rows.len().saturating_mul(1024));
    let matching = matches!(pager, Pager::Matching { .. });
    let mut body = Vec::with_capacity(if matching { 256 } else { capacity + 256 });
    body.push(b'{');
    if let Pager::Plain {
        left_out: Some(ids),
        ..
    } = &pager
    {
        body.extend_from_slice(b"\"block_left_out\":");
        serde_json::to_writer(&mut body, ids)?;
        body.push(b',');
    }
    body.extend_from_slice(b"\"gated\":");
    serde_json::to_writer(
        &mut body,
        &matches!(pager, Pager::Plain { gated: true, .. }),
    )?;
    body.extend_from_slice(b",\"known_as_of\":");
    serde_json::to_writer(&mut body, &page.known_as_of)?;
    let truncated = match pager {
        Pager::Plain { .. } => {
            body.extend_from_slice(b",\"rows\":[");
            let (_, cut) = write_rows(&mut body, page, stopped)?;
            page.truncated || cut
        }
        Pager::Matching { next, count } => {
            // The rows are written apart, since `next` stands before them and the byte budget can decide it.
            let mut rows = Vec::with_capacity(capacity);
            let (served, cut) = write_rows(&mut rows, page, stopped)?;
            let next = match (cut, served.checked_sub(1)) {
                (true, Some(last)) => {
                    let object = &page.rows[last].0.object;
                    Some(ServingPosition {
                        created_commit_seq: object.created_commit_seq,
                        object_id: &object.object_id,
                    })
                }
                _ => next,
            };
            if let Some(next) = next {
                body.extend_from_slice(b",\"next\":{\"created_commit_seq\":");
                write_int(&mut body, next.created_commit_seq);
                body.extend_from_slice(b",\"object_id\":");
                push_json_string(&mut body, next.object_id);
                body.push(b'}');
            }
            if let Some(count) = count {
                let (member, count) = match count {
                    RankedCount::Ranked(count) => ("ranked", count),
                    RankedCount::AtMost(count) => ("ranked_at_most", count),
                };
                if cut && count > page.rows.len() {
                    return Err(EncodeError::Serialize(serde::ser::Error::custom(
                        "a ranked page passes the byte budget of its rows",
                    )));
                }
                if !cut {
                    body.extend_from_slice(format!(",\"{member}\":{count}").as_bytes());
                }
            }
            let end = next.map(|end| (Reverse(end.created_commit_seq), end.object_id.to_owned()));
            let is_reached = |place: &&Place| end.as_ref().is_none_or(|end| *place <= end);
            let overtaken = page.overtaken.iter().filter(is_reached).count();
            if overtaken > 0 {
                body.extend_from_slice(format!(",\"overtaken\":{overtaken}").as_bytes());
            }
            body.reserve(rows.len() + 128);
            body.extend_from_slice(b",\"rows\":[");
            body.extend_from_slice(&rows);
            next.is_some()
        }
    };
    body.extend_from_slice(b"],\"state\":");
    serde_json::to_writer(&mut body, &KernelOutcome::Available)?;
    body.extend_from_slice(b",\"tip\":");
    serde_json::to_writer(&mut body, &page.tip)?;
    body.extend_from_slice(b",\"truncated\":");
    serde_json::to_writer(&mut body, &truncated)?;
    body.push(b'}');
    Ok(body)
}

/// The ids of `fitted` for the page at `known_as_of`. Of another snapshot they can say what is not so of this page.
fn of_page((at, ids): (i64, Vec<String>), known_as_of: i64) -> Option<Vec<String>> {
    (at == known_as_of).then_some(ids)
}

/// Writes into `body` the longest prefix of the page's rows whose encoding, from where `body` ends now, fits
/// [`MAX_READ_ROW_BYTES`], or the page's first row whatever its encoding weighs, and answers how many rows it
/// wrote and whether it left rows out.
fn write_rows(
    body: &mut Vec<u8>,
    page: &Page,
    stopped: &dyn Fn() -> bool,
) -> Result<(usize, bool), EncodeError> {
    let rows_start = body.len();
    for (served, (row, decision)) in page.rows.iter().enumerate() {
        if stopped() {
            return Err(EncodeError::Stopped);
        }
        let row_start = body.len();
        if row_start > rows_start {
            // A kept first row past the budget leaves no room for a second.
            if row_start - rows_start + 1 > MAX_READ_ROW_BYTES {
                return Ok((served, true));
            }
            body.push(b',');
        }
        write_row(body, row, decision.as_ref(), page.known_as_of);
        // The `+ 1` charges each row's array separator or bracket byte against the budget. The first row stays, so
        // every row the kernel admits is served by a page of its own.
        if body.len() - rows_start + 1 > MAX_READ_ROW_BYTES && row_start > rows_start {
            body.truncate(row_start);
            return Ok((served, true));
        }
    }
    Ok((page.rows.len(), false))
}

/// The outcome of an encoded page. The body's bytes are fixed here, so the transport writes them into the frame at
/// publication. A page that its request stopped answers as a stopped read of the store does.
fn page_outcome(body: Result<Vec<u8>, EncodeError>) -> PreparedOutcome {
    match body {
        Ok(body) => PreparedOutcome::Response(PreparedOutput::cached_bytes(body)),
        Err(EncodeError::Stopped) => state_only(KernelOutcome::from(KernelError::Deadline)),
        Err(EncodeError::Serialize(error)) => PreparedOutcome::Error {
            code: "encode_failed".to_owned(),
            message: PreparedOutputError::Serialize(error).to_string(),
        },
    }
}

impl HandlerCore {
    pub(crate) async fn handle_kernel_read(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let bound = if request.get("user_list") == Some(&Value::Bool(true)) {
            // The list that a user asks for is read on every route as on one whose memory is on.
            self.kernel_request::<ReadRequest>(entry.route, request, OPERATION)
                .map(|(scope, parsed)| (Some(scope), parsed))
        } else {
            self.kernel_memory_request::<ReadRequest>(entry.route, request, OPERATION)
        };
        let (scope, parsed) = match bound {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        if parsed
            .object_ids
            .as_ref()
            .is_some_and(|ids| ids.len() > MAX_READ_OBJECT_IDS)
        {
            return crate::invalid_params_error(format!(
                "{OPERATION} object_ids must name at most {MAX_READ_OBJECT_IDS} objects"
            ));
        }
        let matching = match parsed.matching() {
            Ok(matching) => matching,
            Err(refusal) => {
                return crate::invalid_params_error(format!("{OPERATION} {refusal}"));
            }
        };
        if parsed.misplaces_block_room() {
            return crate::invalid_params_error(format!(
                "{OPERATION} block_room stands with the first plain page of explicit_search at the tip"
            ));
        }
        let Ok(surface) = Surface::try_from(parsed.surface.as_str()) else {
            return state_only(KernelOutcome::invalid(InvalidReason::InvalidInput));
        };
        // Any other read of a route whose memory is off is answered here, behind the checks that ask nothing of the store
        // and ahead of the store and its state. No store was read, so the page stands at snapshot 0; `as_of` is held to
        // its floor alone, since only the store knows the tip.
        let Some(scope) = scope else {
            if parsed.as_of.is_some_and(|as_of| as_of < 0) {
                return state_only(KernelOutcome::invalid(InvalidReason::InvalidInput));
            }
            let page = Page {
                known_as_of: 0,
                tip: 0,
                rows: Vec::new(),
                truncated: false,
                overtaken: BTreeSet::new(),
            };
            return page_outcome(encode_page(&page, parsed.gated));
        };
        let mut as_of = parsed.as_of;
        // The read is judged by the consumers whose output a search serves.
        let gate = parsed
            .gated
            .then(|| (parsed.clock_ms(), self.kernel.unserved_consumers()));
        let store = scope.store;
        let project = scope.project;
        let lists = scope.scope_lists;
        let fit = parsed.block_room.then(|| {
            let (kernel, load) = (Arc::clone(&self.kernel), self.config_loader());
            let harness = scope.harness;
            move |project: &ProjectBinding| {
                // As the next session finds it, and not as this route was opened with.
                let config = load(project.root());
                if !(config.memory_enabled && config.memory_auto_inject) {
                    return None;
                }
                let numbered = config.memory_numbered_block;
                let handle = canonical_memory::session_row_handle(numbered, &harness);
                let tokens = config.memory_budget_tokens;
                canonical_memory::without_room(&kernel, project, tokens, handle)
            }
        });
        let object_ids = parsed.object_ids;
        let before = parsed.before;
        let gated = parsed.gated;
        // The gate's reads and the page are one unit of the request, so the host joins the whole read at a cancel.
        read_unit(entry.runner, move |budget| {
            if let Some((now_ms, unserved)) = gate {
                let lag = store.snapshot_tip_within_budget(budget).and_then(|tip| {
                    store
                        .outbox_lag_excluding_within_budget(now_ms, unserved, budget)
                        .map(|lag| (tip, lag))
                });
                let outcome = match lag {
                    Ok((tip, lag)) => {
                        as_of.get_or_insert(tip);
                        serving::project(serving::decide(&lag), surface)
                    }
                    Err(error) => KernelOutcome::from(error),
                };
                if !outcome.is_available() {
                    return state_only(outcome);
                }
            }
            // An id filter is matched in the kernel query, which reads every named row; a matching read, which
            // `matching` refuses beside an id filter, pages the walk's candidates; a plain read pages the surface in
            // serving order.
            let stopped = || budget.is_exhausted();
            let body = match (object_ids.as_deref(), &matching) {
                (Some(ids), _) => {
                    let selection = RowSelection::Objects(ids);
                    let caps = (MAX_READ_ROWS, MAX_READ_ROW_BYTES);
                    let keeps_first_row = true;
                    read_visible_page(
                        &store,
                        &project,
                        surface,
                        as_of,
                        selection,
                        before.as_ref(),
                        caps,
                        keeps_first_row,
                        Some(budget),
                        Some(&lists),
                    )
                    .map(|response| encode(&Page::from(response), Pager::plain(gated), &stopped))
                }
                (None, Some(matching)) => matching_page(
                    &store, &project, surface, as_of, before, matching, &lists, budget,
                )
                .map(|(page, next, count)| {
                    let next = next.as_ref().map(ReadCursor::position);
                    encode(&page, Pager::Matching { next, count }, &stopped)
                }),
                (None, None) => {
                    let page = newest_page(&store, &project, surface, as_of, before, budget);
                    page.map(|page| {
                        // A pass's own read, of functions that take no budget. Its own end is not the page's.
                        let time = budget.linked().bounded_by(Instant::now() + FIT_TIME);
                        let fit = fit.filter(|_| !time.is_exhausted());
                        let fitted =
                            fit.and_then(|fit| kernel::reads_within(&time, || fit(&project)));
                        let left_out = fitted
                            .filter(|_| !time.is_exhausted())
                            .and_then(|fitted| of_page(fitted, page.known_as_of));
                        encode(&page, Pager::Plain { gated, left_out }, &stopped)
                    })
                }
            };
            match body {
                Ok(body) => page_outcome(body),
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use context_core::redaction::redact_windowed_durable_text;
    use kernel::{DecisionPayload, ObjectRow, Sensitivity, SurfaceVisibility};
    use serde_json::json;

    use super::*;

    fn row(object_kind: &str, domain_id: &str) -> VisibleRow {
        VisibleRow {
            object: ObjectRow {
                object_id: format!("{domain_id}-{object_kind}"),
                object_kind: object_kind.to_string(),
                domain_id: domain_id.to_string(),
                source_kind: "repo".to_string(),
                source_id: "lineage".to_string(),
                source_revision: 1,
                created_commit_seq: 1,
                invalidated_commit_seq: None,
                superseded_by: None,
                sensitivity: Sensitivity::Normal,
            },
            visibility: SurfaceVisibility::Visible,
            labeled: false,
            scope_id: None,
        }
    }

    fn populated_row() -> VisibleRow {
        let mut row = row("decision", "memory");
        row.object.invalidated_commit_seq = Some(9);
        row.object.superseded_by = Some("memory-decision-2".to_string());
        row.object.sensitivity = Sensitivity::Sensitive;
        row.object.source_id = "line \"quoted\" \\ tab\t ünïcödé".to_string();
        row.visibility = SurfaceVisibility::Hidden;
        row.labeled = true;
        row.scope_id = Some("scope-1".to_string());
        row
    }

    fn decision(object_id: &str) -> DecisionRow {
        DecisionRow {
            decision_id: format!("{object_id}-decision"),
            object_id: object_id.to_string(),
            proposition_id: None,
            scope_id: Some("scope-1".to_string()),
            anchor_id: None,
            evidence_id: None,
            decision_kind: "fact".to_string(),
            payload: DecisionPayload {
                summary: "summary with \"quotes\"".to_string(),
                rationale: "rationale\nwith newline".to_string(),
            },
            attribution: Default::default(),
            created_commit_seq: 3,
            sensitivity: Sensitivity::Normal,
            erased: false,
        }
    }

    fn content(decision: &DecisionRow) -> PageDecision {
        PageDecision::from_row(decision.clone())
    }

    #[test]
    fn a_fit_of_another_snapshot_says_nothing_of_a_page() {
        let fitted = || (4, vec!["mem-a".to_owned()]);
        assert_eq!(of_page(fitted(), 4), Some(vec!["mem-a".to_owned()]));
        assert_eq!([3, 5].map(|page| of_page(fitted(), page)), [None, None]);
    }

    #[test]
    fn block_room_stands_with_the_first_plain_page_of_explicit_search_at_the_tip() {
        let misplaced = |beside: Value| {
            let mut body = json!({ "surface": "explicit_search", "block_room": true });
            (body.as_object_mut().unwrap()).extend(beside.as_object().unwrap().clone());
            let request: ReadRequest = serde_json::from_value(body).unwrap();
            request.misplaces_block_room()
        };
        for beside in [
            json!({}),
            json!({ "gated": true }),
            json!({ "as_of": null, "object_ids": null, "before": null }),
            json!({ "surface": "auto_inject", "block_room": false }),
        ] {
            assert!(!misplaced(beside.clone()), "{beside}");
        }
        for beside in [
            json!({ "surface": "auto_inject" }),
            json!({ "as_of": 3 }),
            json!({ "object_ids": [] }),
            json!({ "before": { "created_commit_seq": 1, "object_id": "a" } }),
            json!({ "matching": "clippy", "decisions_of": "memory" }),
        ] {
            assert!(misplaced(beside.clone()), "{beside}");
        }
    }

    /// The payload a page decision's tokens decode to.
    fn payload(decision: &PageDecision) -> DecisionPayload {
        DecisionPayload {
            summary: serde_json::from_slice(decision.summary_json()).unwrap(),
            rationale: serde_json::from_slice(decision.rationale_json()).unwrap(),
        }
    }

    /// The page decision of the payload text the kernel stores for `decision`.
    fn stored(decision: &DecisionRow) -> PageDecision {
        let mut stored_payload = serde_json::to_vec(&decision.payload).unwrap();
        let DecisionAttribution { author, applies_to } = &decision.attribution;
        for (name, value) in [("author", author), ("applies_to", applies_to)] {
            if let Some(value) = value {
                stored_payload.pop();
                stored_payload.extend(format!(",\"{name}\":{}}}", json!(value)).into_bytes());
            }
        }
        let content = DecisionContent {
            decision_kind: decision.decision_kind.clone(),
            stored_payload,
        };
        PageDecision::from_stored(content, decision.erased)
            .expect("the kernel's text is served as stored")
    }

    /// `to_value` of a struct emits its keys in sorted order, so this tree fixes field order too.
    fn row_value(row: &VisibleRow, decision: Option<&PageDecision>, known_as_of: i64) -> Value {
        json!({
            "object": row.object,
            "visibility": row.visibility.as_str(),
            "labeled": row.labeled,
            "scope_id": row.scope_id,
            "token": {"object_id": row.object.object_id, "known_as_of": known_as_of},
            "decision": decision.map(|decision| json!({
                "decision_kind": decision.decision_kind,
                "payload": payload(decision),
            })),
        })
    }

    /// The body `serde_json` encodes for the first `served` rows of `page`.
    fn body_bytes(page: &Page, served: usize, gated: bool, truncated: bool) -> String {
        let rows: Vec<Value> = page.rows[..served]
            .iter()
            .map(|(row, decision)| row_value(row, decision.as_ref(), page.known_as_of))
            .collect();
        serde_json::to_string(&json!({
            "known_as_of": page.known_as_of,
            "tip": page.tip,
            "gated": gated,
            "truncated": truncated,
            "rows": rows,
            "state": {"kind": "available"},
        }))
        .unwrap()
    }

    fn encoded(page: &Page, gated: bool) -> String {
        String::from_utf8(encode_page(page, gated).unwrap()).unwrap()
    }

    /// The kernel masks what it stores, so an older text is given to the page as such a store holds it. The
    /// second page is read behind the scan that the first one made.
    #[test]
    fn a_secret_that_an_older_scanner_stored_is_masked_where_the_page_serves_it() {
        let secret = ["Zx9", "!kq7"].concat();
        let mut old = decision("memory-old");
        old.payload.summary = format!("deploy with GPG_PASSPHRASE={secret} set");
        let record =
            |quote: &str| json!({ "quote": quote, "source": "memory_capture" }).to_string();
        old.payload.rationale = record(&format!("passphrase: {secret}"));
        let clean = decision("memory-clean");
        let mut masked = old.clone();
        masked.payload.summary = "deploy with GPG_PASSPHRASE=<REDACTED:password> set".to_owned();
        masked.payload.rationale = record("passphrase: <REDACTED:password>");
        let (mut old_kind, mut masked_kind) = (clean.clone(), clean.clone());
        (old_kind.decision_kind, masked_kind.decision_kind) =
            crate::served_text::tests::older("a kind");
        let page = |first: PageDecision| Page {
            known_as_of: 4,
            tip: 4,
            rows: vec![
                (row("decision", "memory-old"), Some(first)),
                (row("decision", "memory-clean"), Some(stored(&clean))),
            ],
            truncated: false,
            overtaken: BTreeSet::new(),
        };
        let expected = encoded(&page(content(&masked)), false);
        for old in [stored(&old), content(&old), stored(&old)] {
            assert_eq!(encoded(&page(old), false), expected);
        }
        // The kind is masked where the two texts are clean, and where they are not.
        let expected = encoded(&page(content(&masked_kind)), false);
        assert_eq!(encoded(&page(stored(&old_kind)), false), expected);
        old.decision_kind.clone_from(&old_kind.decision_kind);
        masked.decision_kind.clone_from(&masked_kind.decision_kind);
        let expected = encoded(&page(content(&masked)), false);
        assert_eq!(encoded(&page(stored(&old)), false), expected);
        assert!(matches!(stored(&clean).masked(), Cow::Borrowed(_)));
        assert!(matches!(stored(&old).masked(), Cow::Owned(_)));
    }

    impl Matching {
        fn holds(&self, payload: &[u8], scratch: &mut Vec<u8>) -> bool {
            self.count(payload, scratch).is_none_or(|(held, _)| held)
        }

        fn holds_as_stored(&self, payload: &[u8], scratch: &mut Vec<u8>) -> bool {
            self.count_as_stored(payload, scratch)
                .is_none_or(|(held, _)| held)
        }
    }

    /// Whether a scan of this process found nothing in `payload`.
    fn is_clean(payload: &[u8]) -> bool {
        matches!(scan(payload, || None), Some(Scan::Clean))
    }

    /// The store's read has ended by then, so the scan of the rows is what a cancelled request still waits for.
    #[test]
    fn a_page_that_is_stopped_while_it_is_written_scans_no_further_row_and_has_no_body() {
        let rows = ["first", "second", "third"].map(|name| {
            let mut decision = decision(name);
            decision.payload.summary = format!("{name} text of a page that is stopped");
            (row("decision", name), Some(stored(&decision)))
        });
        let texts = rows.clone().map(|(_, decision)| decision.unwrap().text);
        let clean = || texts.each_ref().map(|text| is_clean(text));
        let page = Page {
            known_as_of: 4,
            tip: 4,
            rows: rows.to_vec(),
            truncated: false,
            overtaken: BTreeSet::new(),
        };
        for pager in [
            Pager::plain(true),
            Pager::Matching {
                next: None,
                count: Some(RankedCount::Ranked(3)),
            },
        ] {
            let budget = EvalBudget::unbounded();
            let asked = std::cell::Cell::new(0);
            let stopped = || {
                asked.set(asked.get() + 1);
                if asked.get() == 2 {
                    budget.cancel();
                }
                budget.is_exhausted()
            };
            let body = encode(&page, pager, &stopped);
            assert!(matches!(body, Err(EncodeError::Stopped)));
            // The first row is not scanned again by the next read.
            assert_eq!(clean(), [true, false, false]);
        }
        let PreparedOutcome::Response(stopped) = page_outcome(Err(EncodeError::Stopped)) else {
            panic!("a stopped page answers with a state");
        };
        let PreparedOutcome::Response(expected) =
            state_only(KernelOutcome::from(KernelError::Deadline))
        else {
            panic!("a stopped read answers with a state");
        };
        assert_eq!(&*stopped, &*expected);
        assert!(encode_page(&page, true).is_ok());
        assert_eq!(clean(), [true; 3]);
    }

    /// The query that asks first is no guess at the secret, and its payload is scanned all the same.
    #[test]
    fn each_tested_payload_is_scanned_once_and_the_masked_texts_stay_within_their_bytes() {
        let payload = |summary: &str| {
            let (summary, rationale) = (summary.to_owned(), String::new());
            serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap()
        };
        let old = payload(&["GPG_PASSPHRASE=", "lantern", "!kq7-8 of this test"].concat());
        let holds =
            |query: &str| Matching::new(query, "", MAX_READ_ROWS).holds(&old, &mut Vec::new());
        assert!(scan(&old, || None).is_none());
        assert!(!holds("harbor"));
        let Some(Scan::Masked(shown)) = scan(&old, || None) else {
            panic!("the masked texts are remembered");
        };
        assert_eq!(
            *shown[0],
            *"GPG_PASSPHRASE=<REDACTED:password> of this test"
        );
        assert!(!holds("lantern") && !holds("harbor") && holds("redacted"));

        for number in 0..5 {
            let long = format!(
                "GPG_PASSPHRASE=x{number}!kq7-8 {}",
                "a word ".repeat(40_000)
            );
            let texts = || Some([Cow::from(&*long), Cow::from("")]);
            assert!(matches!(
                scan(&payload(&long), texts),
                Some(Scan::Masked(_))
            ));
            let scanned = scanned_texts();
            let held = scanned.masked.values();
            let held: usize = held.map(|shown| shown[0].len() + shown[1].len()).sum();
            assert!(held <= scanned.masked_bytes && scanned.masked_bytes <= MAX_MASKED_BYTES);
        }
        let (_, declaration) = include_str!("../lib.rs")
            .split_once("pub const DECLARED_RETAINED_RESIDENT_BYTES: u64 =")
            .expect("the daemon declares its retained resident bytes");
        let (declaration, _) = declaration.split_once(';').unwrap();
        assert!(declaration.contains("kernel_routes::read::SCANNED_RETAINED_BYTES_BOUND"));
    }

    #[test]
    fn a_term_inside_a_masked_secret_alone_is_no_match() {
        let secret = ["lantern", "!kq7-9"].concat();
        let stored = |summary: String, rationale: String| {
            serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap()
        };
        let set = format!("deploy with GPG_PASSPHRASE={secret} set");
        let record = json!({
            "quote": format!("passphrase: {secret}"),
            "lead": "for the deploy",
            "source": "memory_capture",
        })
        .to_string();
        let by_summary = stored(set.clone(), "why".to_owned());
        let by_rationale = stored("a rule".to_owned(), set.clone());
        let by_quote = stored("a rule".to_owned(), record);
        let beside = stored(format!("the lantern, and {set}"), "why".to_owned());
        // The second round asks behind the scan that the first one made.
        for _ in 0..2 {
            for payload in [&by_summary, &by_rationale, &by_quote] {
                let query = |query: &str| Matching::new(query, "", MAX_READ_ROWS);
                let mut scratch = Vec::new();
                assert!(query("lantern").holds_as_stored(payload, &mut scratch));
                assert!(!query("lantern").holds(payload, &mut scratch));
                assert!(query("deploy").holds(payload, &mut scratch));
                assert!(query("lantern deploy").holds(payload, &mut scratch));
                // The words of the placeholder stand in the served text alone.
                for brought in ["redacted", "password"] {
                    assert!(!query(brought).holds_as_stored(payload, &mut scratch));
                    assert!(query(brought).holds(payload, &mut scratch), "{brought}");
                }
            }
            assert!(Matching::new("lantern", "", MAX_READ_ROWS).holds(&beside, &mut Vec::new()));
        }
        let clean = stored("a lantern of this test".to_owned(), "why".to_owned());
        assert!(!is_clean(&clean));
        assert!(Matching::new("lantern", "", MAX_READ_ROWS).holds(&clean, &mut Vec::new()));
        assert!(is_clean(&clean));
        let other = stored("another text of this test".to_owned(), "why".to_owned());
        for _ in 0..2 {
            assert!(!Matching::new("redacted", "", MAX_READ_ROWS).holds(&other, &mut Vec::new()));
            assert!(is_clean(&other));
        }
    }

    /// The rationale is a JSON object that no capture wrote, with characters by their codes, a number with an exponent,
    /// a name that stands twice and a secret in a name. Whatever a query asks for, the page is the measure.
    #[test]
    fn a_rationale_that_is_an_object_keeps_its_spelling_around_a_mask_and_is_tested_by_it() {
        let secret = ["lantern", "!kq7-9"].concat();
        let around = |note: &str| {
            format!(
                r#"{{ "size": 1e5, "why": "a caf\u00e9 \"open \\", "size":2, "caf\u00e9": ["{note}", null], "{note}": 0 }}"#
            )
        };
        let rationale = around(&format!(r"na\u00efve GPG_PASSPHRASE={secret} set"));
        let shown = around("naïve GPG_PASSPHRASE=<REDACTED:password> set");
        assert_eq!(masked_rationale(&rationale), shown);
        assert_eq!(masked_rationale(&shown), shown);

        let summary = "a rule".to_owned();
        let payload = serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap();
        for (query, held) in [
            ("naïve", true),
            ("café", false),
            ("open", true),
            ("u00e9", true),
            ("u00ef", false),
            ("100000", false),
            ("lantern", false),
        ] {
            let terms = portable_contract::TermMatcher::new(query);
            assert_eq!(terms.matches(&shown), held, "{query}, on the page");
            let matching = Matching::new(query, "", MAX_READ_ROWS);
            assert_eq!(matching.holds(&payload, &mut Vec::new()), held, "{query}");
        }
    }

    /// The fields of a host's reference that an older scanner let pass are withheld where one holds a secret, also behind an
    /// escape of the array, and where two make one together. No query finds them. Rejects either scan alone.
    #[test]
    fn the_fields_of_a_reference_that_this_build_would_refuse_are_withheld() {
        let secret = ["lantern", "!kq7-9"].concat();
        let clean = r#"[4,["a \"field\"","deploy"]]"#;
        assert_eq!(masked_rationale(clean), clean);
        let escaped = json!([4, [json!({"password": secret}).to_string(), "deploy"]]).to_string();
        let halves = json!([4, ["GPG_PASSPHRASE=", secret, "deploy"]]).to_string();
        let plain = json!([4, [format!("GPG_PASSPHRASE={secret}"), "deploy"]]).to_string();
        assert_eq!(masked_text(&escaped), escaped);
        assert_eq!(masked_rationale(UNJUDGED), UNJUDGED);
        for rationale in [escaped, halves, plain] {
            assert_eq!(masked_rationale(&rationale), UNJUDGED);
            let summary = "a key".to_owned();
            let payload = serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap();
            for (query, held) in [("lantern", false), ("deploy", false), ("key", true)] {
                let matching = Matching::new(query, "", MAX_READ_ROWS);
                assert_eq!(matching.holds(&payload, &mut Vec::new()), held, "{query}");
            }
        }
    }

    /// The words of a passphrase and the digits of a passcode are secrets by the name ahead of them alone. A number that
    /// is masked is a string then, and what stands under another name stays.
    #[test]
    fn a_value_in_an_object_is_masked_by_the_name_that_it_stands_under() {
        let words = ["correct horse", " battery"].concat();
        let marker = r#""<REDACTED:password>""#;
        for (template, value, asked) in [
            (
                r#"{"passphrase":{},"why":"the deploy"}"#,
                format!("\"{words}\""),
                "horse",
            ),
            (
                r#"{ "passcode" : {}, "deploy": 51120 }"#,
                "43217".to_owned(),
                "43217",
            ),
            (
                r#"{"deploy":[{"passcode":{}}, 51120, {"passphrase":null}, "a word"], "passcode":false, "b word":1}"#,
                "43217".to_owned(),
                "43217",
            ),
            (
                r#"{"pass\u0070hrase": {}, "deploy": -1.5e3}"#,
                format!("\"{words}\""),
                "horse",
            ),
        ] {
            let rationale = template.replace("{}", &value);
            let shown = template.replace("{}", marker);
            assert_eq!(masked_rationale(&rationale), shown);
            assert_eq!(masked_rationale(&shown), shown);

            let summary = "a rule".to_owned();
            let payload = serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap();
            for (query, held) in [(asked, false), ("deploy", true), ("redacted", true)] {
                let matching = Matching::new(query, "", MAX_READ_ROWS);
                assert_eq!(
                    matching.holds(&payload, &mut Vec::new()),
                    held,
                    "{query}, {shown}"
                );
            }
        }
    }

    /// A value can hold a secret of its own inside the larger one that its name tells, and the mark of the small one hides
    /// the large one from the scanner. What stands ahead of a secret at the end of a string stays.
    #[test]
    fn a_value_is_judged_behind_its_name_as_it_is_stored() {
        let secret = ["lantern", "!kq7-9"].concat();
        for (stored, shown) in [
            (
                format!(
                    r#"{{"passphrase":"correct GPG_PASSPHRASE={secret} horse","why":"the deploy"}}"#
                ),
                r#"{"passphrase":"<REDACTED:password>","why":"the deploy"}"#,
            ),
            (
                format!(
                    r#"{{"why":"say \"hi\" and\n GPG\u005fPASSPHRASE={secret} is set","n":1}}"#
                ),
                r#"{"why":"say \"hi\" and\n GPG_PASSPHRASE=<REDACTED:password> is set","n":1}"#,
            ),
            (
                format!(r#"{{"why":"sign with GPG_PASSPHRASE={secret}"}}"#),
                r#"{"why":"sign with GPG_PASSPHRASE=<REDACTED:password>"}"#,
            ),
        ] {
            assert_eq!(masked_rationale(&stored), shown);
            assert_eq!(masked_rationale(shown), shown);
        }
    }

    /// A capture's record whose other members nest deeper than a value tree goes, and hold a number that is none for it,
    /// half a pair of surrogates, a secret spelled with a code, and a text that the scan gives up. Each of these is judged by
    /// itself, and what was said stays.
    #[test]
    fn a_record_that_no_value_tree_holds_is_masked_member_by_member() {
        let deep = format!("{}1{}", "[".repeat(200), "]".repeat(200));
        let long = format!(
            r#"deploy --password \"Zx9kq7 {}\" --verbose"#,
            "two ".repeat(10 * 1024)
        );
        assert!(redact_windowed_durable_text(&long.replace('\\', ""), usize::MAX).is_err());
        let record = |half: &str, note: &str, long: &str| {
            format!(
                r#"{{"deep":{deep},"big":1e400,"half":"{half}","note":"{note}","long":"{long}","quote":"never push to main","source":"memory_capture"}}"#
            )
        };
        let secret = ["lantern", "!kq7-9"].concat();
        let note = format!(r"with GPG\u005fPASSPHRASE={secret} set");
        let rationale = record(r"\ud800", &note, &long);
        assert!(serde_json::from_str::<Value>(&rationale).is_err());
        let note = "with GPG_PASSPHRASE=<REDACTED:password> set";
        let shown = record(UNJUDGED, note, UNJUDGED);
        assert!(masked_rationale(&rationale) == shown);
        assert_eq!(
            portable_gateway::said(&shown).as_deref(),
            Some("never push to main")
        );

        let summary = "a rule".to_owned();
        let payload = serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap();
        for (query, held) in [("push", true), ("lantern", false), ("verbose", false)] {
            let matching = Matching::new(query, "", MAX_READ_ROWS);
            assert_eq!(matching.holds(&payload, &mut Vec::new()), held, "{query}");
        }
    }

    /// The walk of a matching page scans a decision by its stored payload, and the page that serves it reads it by id.
    #[test]
    fn the_page_scans_no_decision_again_that_the_walk_has_scanned() {
        for (name, summary) in [
            ("clean", "a rule of this test alone".to_owned()),
            (
                "masked",
                ["GPG_PASSPHRASE=", "lantern", "!kq7-8 of the page"].concat(),
            ),
        ] {
            let mut row = decision(name);
            row.payload.summary = summary;
            let payload = serde_json::to_vec(&row.payload).unwrap();
            Matching::new("rule", "", MAX_READ_ROWS).holds(&payload, &mut Vec::new());
            let page = content(&row);
            assert_eq!(page.text, payload);
            assert_eq!(page, stored(&row));
            let again = scan(&page.text, || panic!("{name} is scanned again"));
            assert_eq!(matches!(again, Some(Scan::Masked(_))), name == "masked");
        }
    }

    /// A capital sigma at the end of a word lowers as a final one, and ahead of `:` and a letter it does not. The mask
    /// puts a placeholder in the place of that letter.
    #[test]
    fn a_sigma_ahead_of_a_masked_secret_is_tested_as_it_is_served() {
        let secret = [
            "sk-ant-",
            "api03-",
            "Zx9kQ7LmPv2RtY8sWn4BcD6f",
            "Gh3JkTq5Vz1Xw0Ub",
        ]
        .concat();
        let summary = format!("ΚΩΔΙΚΟΣ:{secret}");
        let shown = masked_text(&summary);
        assert!(shown.starts_with("ΚΩΔΙΚΟΣ:<"), "{shown}");
        let rationale = String::new();
        let payload = serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap();
        for (query, held) in [("κωδικος", true), ("κωδικοσ", false)] {
            assert_eq!(shown.to_lowercase().contains(query), held);
            let matching = Matching::new(query, "", MAX_READ_ROWS);
            assert_eq!(matching.holds_as_stored(&payload, &mut Vec::new()), !held);
            assert_eq!(matching.holds(&payload, &mut Vec::new()), held, "{query}");
        }
    }

    /// A row that holds the term inside its secret alone takes no place on the page and leaves no sign of itself there.
    #[test]
    fn a_page_for_a_query_passes_over_a_term_that_it_would_mask() {
        use crate::kernel_route_fixtures::MEMORY_DOMAIN;

        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let project = ProjectBinding::new(directory.path());
        let kind = "PROJECT_RULES";
        commit_memories(
            &store,
            directory.path(),
            &[
                ("plain", kind, "the lantern is lit"),
                ("masked", kind, "none"),
            ],
        );
        // The kernel masks what it stores, so the text of an older build is put there behind it.
        let payload = serde_json::to_vec(&DecisionPayload {
            summary: ["deploy with GPG_PASSPHRASE=", "lantern", "!kq7-9 set"].concat(),
            rationale: String::new(),
        });
        let changed = rusqlite::Connection::open(directory.path().join("kernel.sqlite"))
            .unwrap()
            .execute(
                "UPDATE decisions SET decision_payload=?1 WHERE object_id='masked'",
                [payload.unwrap()],
            );
        assert_eq!(changed.unwrap(), 1);
        for (query, served) in [
            ("lantern", ["plain"]),
            ("deploy", ["masked"]),
            ("redacted", ["masked"]),
        ] {
            let (page, next, _) = matching_page(
                &store,
                &project,
                Surface::ExplicitSearch,
                None,
                None,
                &Matching::new(query, MEMORY_DOMAIN, 1),
                &ScopeListSlot::default(),
                &EvalBudget::unbounded(),
            )
            .unwrap();
            let ids: Vec<&str> = (page.rows.iter())
                .map(|(row, _)| row.object.object_id.as_str())
                .collect();
            assert_eq!(ids, served, "{query}");
            assert!(next.is_none() && !page.truncated, "{query}");
        }
    }

    /// A stored text can pass the 512 KiB that one scan takes. It is served with its secrets masked, and not put away whole.
    #[test]
    fn a_text_longer_than_one_scan_takes_keeps_all_but_its_secret() {
        let words = "a line of a long memory\n".repeat(30_000);
        assert!(words.len() > context_core::redaction::MAX_REDACTABLE_BYTES);
        let text = |value: &str| format!("GPG_PASSPHRASE={value} set\n{words}DB_PWD={value} set");
        let secret = ["Zx9", "!kq7"].concat();
        let mut old = decision("memory-long");
        old.payload.summary = text(&secret);
        old.payload.rationale = json!({ "quote": text(&secret) }).to_string();
        let masked = payload(&content(&old).masked());
        let expected = text("<REDACTED:password>");
        assert!(masked.summary == expected);
        let expected = json!({ "quote": expected }).to_string();
        assert!(masked.rationale == expected);
    }

    /// A page serves each name that a row stores, one alone too, ahead of the two texts in the order of a `Value` map, and a
    /// row with none is today's to the byte. A row read by id is the one read as stored. A mask changes a text and no name.
    #[test]
    fn a_row_carries_the_names_it_stores_and_no_mask_changes_one() {
        let secret = ["Zx9", "!kq7"].concat();
        let held = format!("GPG_PASSPHRASE={secret}");
        let named = |text: &str| Some(text.to_owned());
        for (author, applies_to, names) in [
            (None, None, String::new()),
            (named("al\"ice"), None, r#""author":"al\"ice","#.to_owned()),
            (None, named("bob"), r#""applies_to":"bob","#.to_owned()),
            (
                named(&held),
                named(&held),
                format!(r#""applies_to":"{held}","author":"{held}","#),
            ),
        ] {
            for (summary, shown) in [
                ("a beacon", "a beacon"),
                (&*held, "GPG_PASSPHRASE=<REDACTED:password>"),
            ] {
                let mut decision = decision("memory-named");
                decision.payload.summary = summary.to_owned();
                decision.payload.rationale = String::new();
                decision.attribution = DecisionAttribution {
                    author: author.clone(),
                    applies_to: applies_to.clone(),
                };
                let row = row("decision", "memory");
                let expected = format!(
                    r#"{{"decision":{{"decision_kind":"fact","payload":{{{names}"rationale":"","summary":"{shown}"}}}},"labeled":"#
                );
                assert_eq!(stored(&decision), content(&decision));
                let mut written = Vec::new();
                write_row(&mut written, &row, Some(&stored(&decision)), 7);
                let written = String::from_utf8(written).unwrap();
                assert!(written.starts_with(&expected), "{written}");
            }
        }
    }

    /// A column added to `ObjectRow` or `DecisionPayload` fails here instead of silently leaving the wire.
    #[test]
    fn a_written_row_carries_every_field_of_the_kernel_structs() {
        let row = populated_row();
        let decision = decision(&row.object.object_id);
        let mut written = Vec::new();
        write_row(&mut written, &row, Some(&content(&decision)), 7);
        let value: Value = serde_json::from_slice(&written).unwrap();

        assert_eq!(value["object"], serde_json::to_value(&row.object).unwrap());
        assert_eq!(
            value["decision"]["payload"],
            serde_json::to_value(&decision.payload).unwrap()
        );
        assert_eq!(
            String::from_utf8(written).unwrap(),
            serde_json::to_string(&row_value(&row, Some(&content(&decision)), 7)).unwrap(),
            "a row must write its keys in the sorted order a Value map emits"
        );
    }

    proptest::proptest! {
        #[test]
        fn any_integer_is_written_as_serde_json_writes_it(value in proptest::prelude::any::<i64>()) {
            let mut written = Vec::new();
            write_int(&mut written, value);
            proptest::prop_assert_eq!(String::from_utf8(written).unwrap(), serde_json::to_string(&value).unwrap());
        }
    }

    /// A stored payload in the kernel's text becomes the tokens that encoding its fields writes. A payload in any
    /// other text, valid JSON or not, is left to the read by id.
    #[test]
    fn a_stored_payload_is_served_as_stored_only_in_the_kernels_text() {
        let mut decision = decision("memory-decision");
        decision.payload.summary =
            "quote \" slash \\ tab \t bell \u{7} é \u{1F600} \u{7f}".to_string();
        assert_eq!(payload(&stored(&decision)), decision.payload);
        let (from_stored, from_row) = (stored(&decision), content(&decision));
        assert_eq!(from_stored.decision_kind, from_row.decision_kind);
        assert_eq!(from_stored.summary_json(), from_row.summary_json());
        assert_eq!(from_stored.rationale_json(), from_row.rationale_json());

        let refused = |stored_payload: &[u8]| {
            let content = DecisionContent {
                decision_kind: "fact".to_string(),
                stored_payload: stored_payload.to_vec(),
            };
            PageDecision::from_stored(content, false).is_none()
        };
        assert!(!refused(br#"{"summary":"s","rationale":"r"}"#));
        for other in [
            &br#"{"rationale":"r","summary":"s"}"#[..],
            br#"{"summary": "s","rationale":"r"}"#,
            br#"{"summary":"s","rationale":"r"} "#,
            br#"{"summary":"s","rationale":"r","extra":1}"#,
            br#"{"summary":"s","rationale":"r"}}"#,
            br#"{"summary":"\u0073","rationale":"r"}"#,
            br#"{"summary":"s\/","rationale":"r"}"#,
            br#"{"summary":"s","rationale":"r""#,
            br#"{"summary":"s","rationale":7}"#,
            br#"{"summary":"s"}"#,
            br#"{"summarx":"s","rationale":"r"}"#,
            br#"{"summary":"s","rationalx":"r"}"#,
            b"{\"summary\":\"\xff\",\"rationale\":\"r\"}",
            b"{\"summary\":\"s\",\"rationale\":\"\xc3\"}",
            b"{}",
            b"",
        ] {
            assert!(refused(other), "{:?}", String::from_utf8_lossy(other));
        }
    }

    /// What a matching page's count of terms answers for a stored payload, by its definition: the kernel's type
    /// decodes the payload, the summary, a line feed and the rationale are joined and lowered whole, and the terms of
    /// the query that text contains are counted; `None` for a payload that does not decode.
    fn counted_in_the_joined_text(query: &str, payload: &[u8]) -> Option<usize> {
        let DecisionPayload { summary, rationale } = serde_json::from_slice(payload).ok()?;
        let lowered = format!("{summary}\n{rationale}").to_lowercase();
        let terms = portable_contract::query_terms(query);
        Some(terms.iter().filter(|term| lowered.contains(*term)).count())
    }

    /// Whether the walk keeps a decision of `payload`, whose rationale is no capture's record: its text holds a term,
    /// or it does not decode.
    fn held_by_the_joined_text(query: &str, payload: &[u8]) -> bool {
        counted_in_the_joined_text(query, payload) != Some(0)
    }

    /// The walk's term test of `payload` for `query`, with a buffer of its own, on a page asked without `top`. A page
    /// asked with it counts each term the joined text holds, with what was said in a capture's record in its place.
    fn walk_holds(query: &str, payload: &[u8]) -> bool {
        let mut matching = Matching::new(query, "", MAX_READ_ROWS);
        let held = matching.count(payload, &mut Vec::new());
        let held = held.is_none_or(|(held, _)| held);
        matching.top = Some(1);
        let answered = serde_json::from_slice(payload).ok();
        let answered = answered.map(|mut payload: DecisionPayload| {
            if let Some(said) = portable_gateway::said(&payload.rationale) {
                payload.rationale = said;
            }
            serde_json::to_vec(&payload).unwrap()
        });
        assert_eq!(
            matching
                .count(payload, &mut Vec::new())
                .map(|(_, count)| count),
            answered.and_then(|payload| counted_in_the_joined_text(query, &payload)),
            "{query:?} in {}",
            String::from_utf8_lossy(payload)
        );
        held
    }

    /// The stored bytes are searched for up to 39 terms; from 40 the matcher's automaton reads the decoded text. A page
    /// asked with `top` counts each term a text holds either way, 39 and 40 here: a count that ended at a few terms
    /// would rank a row of two terms beside one of more.
    #[test]
    fn the_stored_bytes_are_searched_for_fewer_terms_than_the_automaton_takes() {
        let terms: Vec<String> = (0..40).map(|n| format!("t{n:02}")).collect();
        let stored = |query: &str| Matching::new(query, "", MAX_READ_ROWS).stored.is_some();
        assert!(stored(&terms[1..].join(" ")) && !stored(&terms.join(" ")));
        for held in [&terms[1..], &terms[..]] {
            let query = held.join(" ");
            let (summary, rationale) = (query.clone(), String::new());
            let payload = serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap();
            let counted = counted_in_the_joined_text(&query, &payload);
            assert_eq!(counted, Some(held.len()));
            assert!(walk_holds(&query, &payload));
        }
    }

    /// The term test reads the two texts apart and answers for the joined text: a term the line feed splits is
    /// not held, a capital sigma that ends the summary lowers as a final one and one that begins the rationale
    /// does not, whatever letter ends the summary, a term in either text is held behind an absent first term,
    /// and a payload the kernel's type does not decode is held whatever the query. Each case is asked of the
    /// payload as the kernel's type writes it and with its members in the other order. A test that joins the
    /// texts with no line feed holds the split term and lowers the rationale's first sigma as a final one; one
    /// that reads the summary alone, or stops at the query's first term, misses the others.
    #[test]
    fn the_term_test_reads_the_two_texts_apart_and_answers_for_the_joined_text() {
        let forms = |summary: &str, rationale: &str| {
            let (summary, rationale) = (summary.to_owned(), rationale.to_owned());
            let other_order = json!({"rationale": rationale, "summary": summary});
            let written = serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap();
            let other_order = serde_json::to_vec(&other_order).unwrap();
            assert!(
                written.starts_with(b"{\"summary\"") && other_order.starts_with(b"{\"rationale\"")
            );
            [written, other_order]
        };
        for (query, summary, rationale, held) in [
            ("abcd", "ab", "cd", false),
            ("bc", "ab", "cd", false),
            ("ab", "AB", "cd", true),
            ("zz cd", "ab", "xCDx", true),
            ("zz yy", "ab", "cd", false),
            ("ος", "ΟΣ", "α", true),
            ("οσ", "ΟΣ", "α", false),
            ("σα", "α", "Σα", true),
            ("ςα", "α", "Σα", false),
            ("σ1", "α", "Σ1", true),
            ("ς1", "α", "Σ1", false),
        ] {
            for payload in forms(summary, rationale) {
                assert_eq!(
                    held_by_the_joined_text(query, &payload),
                    held,
                    "{query:?} in {summary:?} and {rationale:?}, by the reference"
                );
                assert_eq!(
                    walk_holds(query, &payload),
                    held,
                    "{query:?} in {summary:?} and {rationale:?}"
                );
            }
        }
    }

    /// A payload the kernel's type refuses is held whatever the query, and one it decodes is held by its decoded
    /// texts alone. Refused: no payload, a payload with no member, with the summary or the rationale alone, with
    /// a member of another name in the summary's or the rationale's place, with a raw byte below 0x20 in a text
    /// (0x01, 0x1f, a line feed), with a member twice, with a lone surrogate escape, and text that is no JSON. So is one
    /// that the kernel's read refuses for a stored name that is no string or stands twice; `null` names nobody.
    /// Decoded: an escaped line feed, whose letter is no part of the text, and an escaped surrogate pair, which
    /// is one character and lowers as one. A test that drops a refused payload, or one that reads the bytes
    /// between a payload's quotes as its text, answers otherwise.
    #[test]
    fn a_payload_the_kernels_type_refuses_is_held_and_an_escape_is_decoded() {
        for refused in [
            &b""[..],
            b"{}",
            b"not json",
            b"{\"summary\":\"ab\"}",
            b"{\"rationale\":\"ab\"}",
            b"{\"summarX\":\"s\",\"rationale\":\"r\"}",
            b"{\"summary\":\"s\",\"rationalX\":\"r\"}",
            b"{\"summary\":\"a\x01b\",\"rationale\":\"c\"}",
            b"{\"summary\":\"a\x1fb\",\"rationale\":\"c\"}",
            b"{\"summary\":\"a\",\"rationale\":\"c\nd\"}",
            b"{\"summary\":\"s\",\"rationale\":\"r\",\"rationale\":\"x\"}",
            b"{\"summary\":\"s\",\"rationale\":\"\\ud801\"}",
        ] {
            assert!(
                serde_json::from_slice::<DecisionPayload>(refused).is_err(),
                "{}",
                String::from_utf8_lossy(refused)
            );
            assert!(
                walk_holds("zz", refused),
                "{}",
                String::from_utf8_lossy(refused)
            );
        }
        for (names, held) in [
            (r#""author":7"#, true),
            (r#""applies_to":["a"]"#, true),
            (r#""author":"a","author":"a""#, true),
            (r#""author":null,"applies_to":"a""#, true),
            (r#""author":"a","applies_to":null"#, true),
        ] {
            let payload = format!(r#"{{"summary":"s","rationale":"r",{names}}}"#);
            for top in [None, Some(1)] {
                let mut matching = Matching::new("zz", "", MAX_READ_ROWS);
                matching.top = top;
                let counted = matching.count(payload.as_bytes(), &mut Vec::new());
                assert_eq!(counted, (!held).then_some((false, 0)), "{payload}");
            }
        }
        let escaped = b"{\"summary\":\"a\\nb\",\"rationale\":\"a b\"}";
        assert!(
            !walk_holds("nb", escaped)
                && walk_holds("zz ab", b"{\"summary\":\"ab\",\"rationale\":\"\"}")
        );
        let pair = b"{\"summary\":\"s\",\"rationale\":\"x\\ud801\\udc00\"}";
        let decoded: DecisionPayload = serde_json::from_slice(pair).unwrap();
        assert_eq!(decoded.rationale, "x\u{10400}");
        assert!(walk_holds("x\u{10428}", pair) && !walk_holds("zz", pair));
    }

    /// A rationale that is a capture's record is held by what was said in it, also where the stored record lowers
    /// the term otherwise: the record writes the lead's line feed as an escape, and behind its letter the sigma
    /// ahead of a digit lowers as a final one. The record is held by no term that neither text holds, and an
    /// object of another source by its stored text alone. A test that holds every record, or one that reads what
    /// was said in any object, answers otherwise.
    ///
    /// A record written by hand can spell a letter by its code, where the stored bytes lack a term that what was
    /// said holds. A test that takes the stored bytes' answer for such a record misses the term.
    #[test]
    fn a_captures_record_is_held_by_what_was_said_in_it_beside_its_stored_text() {
        let payload = |source: &str, lead: &str| {
            let rationale = format!(r#"{{"source":"{source}","lead":"{lead}","quote":"b"}}"#);
            let summary = "s".to_owned();
            serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap()
        };
        let record = payload("memory_capture", r"a\nΣ1");
        assert!(!held_by_the_joined_text("σ1", &record) && held_by_the_joined_text("ς1", &record));
        assert!(walk_holds("σ1", &record) && walk_holds("ς1", &record));
        assert!(!walk_holds("zz", &record));
        let other = payload("handbook", r"a\nΣ1");
        assert!(!walk_holds("σ1", &other) && walk_holds("ς1", &other));
        for (source, lead, query, held) in [
            ("memory_capture", r"n\u0065edle", "needle", true),
            ("memory_capture", r"caf\u00e9", "café", true),
            ("memory_capture", r"n\u0065edle", "zz", false),
            ("handbook", r"n\u0065edle", "needle", false),
        ] {
            let answer = walk_holds(query, &payload(source, lead));
            assert_eq!(answer, held, "{query:?} in the lead {lead} of {source}");
        }
    }

    /// A page asked with `top` counts the terms a scan of the portable gateway counts: in the summary `s`, or the one
    /// given, and the rationale the gateway answers. Worked by hand:
    ///
    /// - What was said in the record of `a needle` is `a needle […] b`. It holds `needle` and none of `source`,
    ///   `memory_capture`, `lead` and `quote`, the words of the record itself: one term for each query of the two, and
    ///   none for the record's words alone. The stored text holds two, and four.
    /// - What was said in the record that spells `needle` by a letter's code is `needle […] b`: one term, where the
    ///   stored text holds none. A member's name and the source spelled by codes are the same names: one term.
    /// - An object of another source is answered as stored: `needle`, `lead` and `quote` are three terms, and the
    ///   spelled letter is six characters that hold no `needle`.
    /// - A rationale that is no object is answered as stored, also beside a summary that holds `memory_capture`: that
    ///   word, `source` and `needle` are three terms.
    ///
    /// A count of the stored text alone fails the first two kinds, and one that takes any object, or the word
    /// `memory_capture` anywhere, for a record fails the last two.
    #[test]
    fn a_ranked_page_counts_a_captures_record_by_what_was_said_in_it() {
        let object = |source: &str, lead: &str| {
            format!(r#"{{"source":"{source}","lead":"{lead}","quote":"b"}}"#)
        };
        let record = object("memory_capture", "a needle");
        let coded = object("memory_capture", r"n\u0065edle");
        let spelled = r#"{"sou\u0072ce":"m\u0065mory_capture","lead":"a needle"}"#.to_owned();
        let (other, other_coded) = (
            object("handbook", "a needle"),
            object("handbook", r"n\u0065edle"),
        );
        let mut wrong = Vec::new();
        for (query, summary, rationale, counted) in [
            ("needle source", "s", &record, 1),
            ("needle memory_capture", "s", &record, 1),
            ("needle lead", "s", &record, 1),
            ("needle quote", "s", &record, 1),
            ("source memory_capture lead quote", "s", &record, 0),
            ("needle", "s", &coded, 1),
            ("needle lead", "s", &spelled, 1),
            ("needle lead quote", "s", &other, 3),
            ("needle", "s", &other_coded, 0),
            (
                "memory_capture source needle",
                "memory_capture is a source",
                &"a needle".to_owned(),
                3,
            ),
        ] {
            let mut matching = Matching::new(query, "", MAX_READ_ROWS);
            matching.top = Some(1);
            let (summary, rationale) = (summary.to_owned(), rationale.clone());
            let case = format!("{query:?} in {summary:?} and {rationale}");
            let payload = serde_json::to_vec(&DecisionPayload { summary, rationale }).unwrap();
            let answered = matching.count(&payload, &mut Vec::new());
            let answered = answered.map(|(_, count)| count);
            if answered != Some(counted) {
                wrong.push(format!("{case}: {answered:?} for {counted}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The decode borrows a text that holds no escape and copies one that holds one, in either member. A decode
    /// into owned texts answers the same and fails here.
    #[test]
    fn the_term_tests_decode_borrows_a_text_with_no_escape() {
        use std::borrow::Cow;
        let texts =
            StoredDecision::decode(b"{\"summary\":\"ab\",\"rationale\":\"c\\nd\"}").unwrap();
        assert!(matches!(texts.summary, Cow::Borrowed("ab")));
        assert!(matches!(&texts.rationale, Cow::Owned(text) if text == "c\nd"));
        let texts =
            StoredDecision::decode(b"{\"summary\":\"a\\nb\",\"rationale\":\"cd\"}").unwrap();
        assert!(matches!(&texts.summary, Cow::Owned(text) if text == "a\nb"));
        assert!(matches!(texts.rationale, Cow::Borrowed("cd")));
    }

    /// Over generated queries, texts and payload forms the term test answers what the joined text answers
    /// by the definition. The texts hold both letter cases, characters whose lowering is not their bytes'
    /// folding, line feeds and characters a stored payload escapes; the queries hold up to six terms, and every
    /// third holds 40 more, so the matcher's automaton is held to the reference too. A payload is the stored
    /// form, or one of the forms the kernel's type decodes otherwise (every character escaped, the members in the
    /// other order, an array, a further member, spaces between its tokens), or a form it refuses (a member
    /// twice, a member missing, a number for a text, bytes behind the value, a cut payload, a byte that is no
    /// UTF-8, a raw byte 0x01). The payload's form, the query's kind and the 40 further terms are chosen apart,
    /// so each form meets each kind of query with few terms and with many.
    #[test]
    fn generated_payloads_are_held_as_the_joined_text_holds_them() {
        const PIECES: &[&str] = &[
            "a", "b", "A", "B", "c", "ab", "é", "É", "Σ", "σ", "ς", "İ", "ß", "\u{301}", "\u{307}",
            "ο", "Ο", " ", " ", "\n", "\"", "\\", "_", "1", "-",
        ];
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut below = move |bound: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            usize::try_from(state % bound as u64).unwrap()
        };
        let text = |below: &mut dyn FnMut(usize) -> usize, longest: usize| -> String {
            (0..below(longest + 1))
                .map(|_| PIECES[below(PIECES.len())])
                .collect()
        };
        let escaped = |text: &str| -> String {
            let units = text.encode_utf16();
            units.map(|unit| format!("\\u{unit:04x}")).collect()
        };
        let (mut held, mut not_held, mut refused) = (0usize, 0usize, 0usize);
        let mut held_with_an_escape = 0usize;
        for case in 0..20_000 {
            let (form, query_kind) = (case % 14, (case / 14) % 8);
            let mut query = text(&mut below, 8);
            if case % 3 == 0 {
                let filler: Vec<String> = (0..40).map(|number| format!("zq{number:02}")).collect();
                query = format!("{query} {}", filler.join(" "));
            }
            let (summary, rationale) = (text(&mut below, 10), text(&mut below, 14));
            // Of eight queries, two also take the summary in upper case and one the rationale in lower case, so
            // that many payloads hold a term; one takes the characters on both sides of the line feed as one
            // word, which the joined text holds only without its line feed; four take nothing more.
            match query_kind {
                1 | 5 => query = format!("{query} {}", summary.to_uppercase()),
                3 => query = format!("{query} {}", rationale.to_lowercase()),
                7 => {
                    let end: String = summary.chars().rev().take(2).collect();
                    let end: String = end.chars().rev().collect();
                    let start: String = rationale.chars().take(2).collect();
                    query = format!("{query} {end}{start}");
                }
                _ => {}
            }
            let stored = serde_json::to_string(&DecisionPayload {
                summary: summary.clone(),
                rationale: rationale.clone(),
            });
            let stored = stored.unwrap();
            let (summary_json, rationale_json) = (json!(summary), json!(rationale));
            let payload: Vec<u8> = match form {
                0 | 1 => stored.into_bytes(),
                2 => format!(
                    "{{\"summary\":\"{}\",\"rationale\":\"{}\"}}",
                    escaped(&summary),
                    escaped(&rationale)
                )
                .into_bytes(),
                3 => format!("{{\"rationale\":{rationale_json},\"summary\":{summary_json}}}")
                    .into_bytes(),
                4 => format!("[{summary_json},{rationale_json}]").into_bytes(),
                5 => format!(
                    "{{\"summary\":{summary_json},\"other\":[1,\"ab\"],\"rationale\":{rationale_json}}}"
                )
                .into_bytes(),
                6 => format!(" {{ \"summary\" : {summary_json} ,\n\"rationale\" : {rationale_json} }} ")
                    .into_bytes(),
                7 => format!(
                    "{{\"summary\":{summary_json},\"summary\":{summary_json},\"rationale\":{rationale_json}}}"
                )
                .into_bytes(),
                8 => format!("{{\"summary\":{summary_json}}}").into_bytes(),
                9 => format!("{{\"summary\":7,\"rationale\":{rationale_json}}}").into_bytes(),
                10 => format!("{stored}x").into_bytes(),
                11 => stored.as_bytes()[..stored.len() - 1 - below(stored.len() - 1)].to_vec(),
                form => {
                    let mut bytes = stored.into_bytes();
                    let at = 12 + below(bytes.len() - 12);
                    bytes.insert(at, if form == 12 { 0xFF } else { 0x01 });
                    bytes
                }
            };
            let expected = held_by_the_joined_text(&query, &payload);
            assert_eq!(
                walk_holds(&query, &payload),
                expected,
                "query {query:?}, payload {:?}",
                String::from_utf8_lossy(&payload)
            );
            match serde_json::from_slice::<DecisionPayload>(&payload) {
                Ok(_) if expected => {
                    held += 1;
                    held_with_an_escape += usize::from(payload.contains(&b'\\'));
                }
                Ok(_) => not_held += 1,
                Err(_) => refused += 1,
            }
        }
        // The run is not vacuous: payloads that decode are held and not held, with an escape among those held,
        // and payloads are refused.
        assert!(held > 2_000, "{held} payloads hold a term");
        assert!(
            held_with_an_escape > 1_000,
            "{held_with_an_escape} of them hold an escape"
        );
        assert!(not_held > 2_000, "{not_held} payloads hold no term");
        assert!(refused > 5_000, "{refused} payloads do not decode");
    }

    #[test]
    fn integer_extremes_are_written_as_serde_json_writes_them() {
        for value in [0, 1, -1, 9, 10, -10, i64::MAX, i64::MIN] {
            let mut written = Vec::new();
            write_int(&mut written, value);
            assert_eq!(
                String::from_utf8(written).unwrap(),
                serde_json::to_string(&value).unwrap()
            );
        }
    }

    #[test]
    fn read_body_bytes_match_the_value_tree_encoding() {
        let populated = populated_row();
        let decision = decision(&populated.object.object_id);
        let mut page = Page {
            known_as_of: 41,
            tip: 42,
            rows: vec![
                (populated.clone(), Some(content(&decision))),
                (populated, Some(stored(&decision))),
                (row("observation", "notes"), None),
            ],
            truncated: true,
            overtaken: BTreeSet::new(),
        };
        for (gated, truncated) in [(true, true), (false, false)] {
            page.truncated = truncated;
            let body = encode_page(&page, gated).unwrap();
            assert_eq!(
                String::from_utf8(body.clone()).unwrap(),
                body_bytes(&page, 3, gated, truncated)
            );
            let output = PreparedOutput::cached_bytes(body.clone());
            assert!(output.serializes_directly());
            assert_eq!(output.measure().unwrap().len(), body.len());
        }
        page.rows.clear();
        assert_eq!(encoded(&page, false), body_bytes(&page, 0, false, false));
    }

    /// An id-filtered read's response becomes the page that holds its rows in order, each decision object beside
    /// its decision.
    #[test]
    fn a_response_becomes_the_page_with_its_rows_and_decisions() {
        let populated = populated_row();
        let bare = row("observation", "notes");
        let decision = decision(&populated.object.object_id);
        let response = ReadResponse {
            known_as_of: 41,
            tip: 42,
            rows: vec![populated.clone(), bare.clone()],
            truncated: true,
            decisions: HashMap::from([(populated.object.object_id.clone(), decision.clone())]),
            line_marks: HashMap::new(),
        };
        let page = Page::from(response);
        assert_eq!((page.known_as_of, page.tip, page.truncated), (41, 42, true));
        assert_eq!(
            page.rows,
            vec![(populated, Some(content(&decision))), (bare, None)]
        );
    }

    /// A page of nine decisions whose rationales take `fill` bytes in all but the last, which takes `last`.
    fn page_of_nine(fill: usize, last: usize) -> Page {
        let rows = (0..9)
            .map(|index| {
                let mut row = row("decision", "memory");
                row.object.object_id = format!("memory-decision-{index}");
                let mut decision = decision(&row.object.object_id);
                decision.payload.rationale = "r".repeat(if index == 8 { last } else { fill });
                (row, Some(content(&decision)))
            })
            .collect();
        Page {
            known_as_of: 7,
            tip: 7,
            rows,
            truncated: false,
            overtaken: BTreeSet::new(),
        }
    }

    /// The bytes the budget charges a page's first `rows` rows: each row's encoding and one separator byte.
    fn charged(page: &Page, rows: usize) -> usize {
        page.rows[..rows]
            .iter()
            .map(|(row, decision)| {
                serde_json::to_vec(&row_value(row, decision.as_ref(), page.known_as_of))
                    .unwrap()
                    .len()
                    + 1
            })
            .sum()
    }

    /// The body keeps the longest prefix of rows whose encodings, each charged one separator byte, fit the
    /// budget, and reports the rows it leaves out as truncation. A last row charged exactly the budget stays; one
    /// byte more takes it out. A first row over the budget stays, alone.
    #[test]
    fn the_byte_budget_keeps_the_longest_row_prefix_that_fits() {
        let fill = MAX_READ_ROW_BYTES / 16;
        let room = MAX_READ_ROW_BYTES - charged(&page_of_nine(fill, 0), 9);
        assert!(
            room > 0,
            "nine rows of a sixteenth of the budget leave room"
        );

        let exact = page_of_nine(fill, room);
        assert_eq!(charged(&exact, 9), MAX_READ_ROW_BYTES);
        assert_eq!(encoded(&exact, false), body_bytes(&exact, 9, false, false));

        let over = page_of_nine(fill, room + 1);
        assert_eq!(charged(&over, 9), MAX_READ_ROW_BYTES + 1);
        assert_eq!(encoded(&over, false), body_bytes(&over, 8, false, true));

        let first_row_over = page_of_nine(MAX_READ_ROW_BYTES, 0);
        assert_eq!(
            encoded(&first_row_over, false),
            body_bytes(&first_row_over, 1, false, true)
        );
        // A second row of 32 MiB is never written behind it: the body grows to hold the first row, not both.
        let mut heavier = page_of_nine(MAX_READ_ROW_BYTES, 4 * MAX_READ_ROW_BYTES);
        heavier.rows.drain(1..8);
        let body = encode_page(&heavier, false).unwrap();
        assert!(body.capacity() < 3 * MAX_READ_ROW_BYTES);
    }

    #[test]
    fn domain_selection_keeps_only_that_domains_decisions() {
        let selection = RowSelection::DomainDecisions("memory");
        assert!(selection.keeps(&row("decision", "memory")));
        assert!(
            !selection.keeps(&row("decision", "notes")),
            "a decision from another domain must not spend the memory read's budget"
        );
        assert!(
            !selection.keeps(&row("observation", "memory")),
            "an observation carries no decision and must not spend the budget"
        );
        let ids = ["memory-decision".to_string()];
        let selection = RowSelection::Objects(&ids);
        assert!(selection.keeps(&row("decision", "notes")));
        assert!(selection.keeps(&row("observation", "memory")));
    }

    /// The in-process readers reach the row cap through `read_visible`: a domain selection over one decision
    /// more than `MAX_READ_ROWS` in the project's scope keeps the newest of them in serving order, each with its
    /// decision, and reports the row it leaves out as truncation. Rows the scope filter drops take no place.
    #[test]
    fn a_domain_selection_over_the_row_cap_keeps_the_newest_rows() {
        use crate::kernel_route_fixtures::{
            MEMORY_DOMAIN, admission, ensure_domain, ensure_route_scope, intent,
            memory_decision_spec,
        };
        use kernel::{EventKind, SourceClass, TaintClass};

        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let project = ProjectBinding::new(directory.path());
        let ids: Vec<String> = (0..=MAX_READ_ROWS)
            .map(|index| format!("memory-{index:05}"))
            .collect();
        for (batch, commit) in ids.chunks(256).enumerate() {
            store
                .commit(intent(&format!("bulk-{batch}")), |envelope| {
                    ensure_domain(envelope, MEMORY_DOMAIN)?;
                    let (_, scope_id) = ensure_route_scope(envelope, directory.path())?;
                    for object_id in commit {
                        envelope.insert_decision(memory_decision_spec(
                            object_id,
                            &scope_id,
                            "PROJECT_RULES",
                            object_id,
                        ))?;
                        envelope.record_admission(admission(
                            object_id,
                            EventKind::Other,
                            None,
                            (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                        ))?;
                    }
                    Ok(String::new())
                })
                .unwrap();
        }

        // The newest rows carry no scope: the kernel keeps them for every project and the scope filter drops
        // them, so a cap applied ahead of the filter would spend three places on them.
        store
            .commit(intent("unscoped"), |envelope| {
                for index in 0..3 {
                    let object_id = format!("unscoped-{index}");
                    let mut spec =
                        memory_decision_spec(&object_id, "", "PROJECT_RULES", "unscoped");
                    spec.scope_id = None;
                    envelope.insert_decision(spec)?;
                    envelope.record_admission(admission(
                        &object_id,
                        EventKind::Other,
                        None,
                        (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                    ))?;
                }
                Ok(String::new())
            })
            .unwrap();

        let read = read_visible(
            &store,
            &project,
            Surface::ExplicitSearch,
            None,
            RowSelection::DomainDecisions(MEMORY_DOMAIN),
        )
        .unwrap();
        assert!(read.truncated);
        // Commits are served newest first and a commit's rows by id, so the oldest commit's last row is left out.
        let mut expected: Vec<&String> = ids.chunks(256).rev().flatten().collect();
        assert_eq!(expected.pop(), Some(&ids[255]));
        let served: Vec<&String> = read.rows.iter().map(|row| &row.object.object_id).collect();
        assert_eq!(served.len(), MAX_READ_ROWS);
        assert_eq!(served, expected);
        for id in served {
            assert_eq!(&read.decisions[id].payload.summary, id);
        }
    }

    /// A memory whose kind, summary and rationale each hold the store's bound of 512 KiB is a record the kernel
    /// admits, in control bytes as in plain ones, and the portable contract bounds its three texts at the same
    /// figure. A page serves it: the project's first page holds its row and goes on behind it, and a read of its
    /// id holds it. An encoding that takes a page's first row back out where that row alone passes the byte budget
    /// serves the memory on no page: each read answers no row and `truncated`, so a reader that goes on from a
    /// page's last row never passes it and never reaches the older memory behind it.
    #[test]
    fn a_page_serves_a_memory_the_kernel_admits_whatever_its_json_weighs() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let project = ProjectBinding::new(directory.path());
        // One control byte takes six bytes of JSON, so the three texts take 9,437,190 bytes, past the page's 8 MiB.
        let heavy = "\u{1}".repeat(512 * 1024);
        commit_memories(
            &store,
            directory.path(),
            &[
                ("older", "PROJECT_RULES", "an ordinary memory"),
                ("heavy", heavy.as_str(), heavy.as_str()),
            ],
        );
        // The ids of the rows a page's body holds, each with its decision, and its `truncated`.
        let served = |page: &Page| -> (Vec<String>, bool) {
            let body: Value = serde_json::from_slice(&encode_page(page, false).unwrap()).unwrap();
            let rows = body["rows"].as_array().unwrap();
            assert!(
                rows.iter()
                    .all(|row| row["decision"]["decision_kind"].is_string())
            );
            let ids = rows
                .iter()
                .map(|row| row["object"]["object_id"].as_str().unwrap().to_owned())
                .collect();
            (ids, body["truncated"] == true)
        };
        let first = newest_page(
            &store,
            &project,
            Surface::ExplicitSearch,
            None,
            None,
            &EvalBudget::unbounded(),
        )
        .unwrap();
        let ids = ["heavy".to_string()];
        let by_id: Page = read_visible(
            &store,
            &project,
            Surface::ExplicitSearch,
            None,
            RowSelection::Objects(&ids),
        )
        .unwrap()
        .into();
        assert_eq!(
            (served(&first), served(&by_id)),
            (
                (vec!["heavy".to_owned()], true),
                (vec!["heavy".to_owned()], false)
            ),
            "the project's first page, then the read of the heavy memory by its id"
        );
    }

    /// One read by id takes the candidates whose payloads, served texts and unserved ids together fit the budget, at
    /// most as many as it is asked for and one at least, whatever the first weighs.
    #[test]
    fn a_read_by_id_takes_the_candidates_whose_texts_fit_its_budget() {
        let candidate = |payload_bytes, text_bytes, unserved_bytes| kernel::MatchingCandidate {
            created_commit_seq: 1,
            registry_commit_seq: Some(1),
            object_id: String::new(),
            payload_bytes,
            text_bytes,
            unserved_bytes,
        };
        let thirty = [
            candidate(10, 0, 0),
            candidate(0, 10, 0),
            candidate(0, 0, 10),
        ];
        for (most, budget, taken) in [(9, 30, 3), (9, 29, 2), (9, 19, 1), (9, 0, 1), (2, 30, 2)] {
            assert_eq!(batch_len(&thirty, most, budget), taken, "{most}, {budget}");
        }
    }

    /// `count` decisions of one commit, `{name}-0000` and on, that each hold `payload_bytes` of payload and
    /// `text_bytes` of other text.
    fn sized(
        name: &str,
        count: usize,
        payload_bytes: u64,
        text_bytes: u64,
    ) -> Vec<MatchingCandidate> {
        let candidate = |index| MatchingCandidate {
            created_commit_seq: 1,
            registry_commit_seq: Some(1),
            object_id: format!("{name}-{index:04}"),
            payload_bytes,
            text_bytes,
            unserved_bytes: 0,
        };
        (0..count).map(candidate).collect()
    }

    /// A read of a ranked page: which of its two reads it is, and the ids it names.
    type Read = (&'static str, Vec<String>);

    /// What a ranked page holds: the ids of its rows with its count, or nothing where it gave way.
    type Held = Option<(Vec<String>, RankedCount)>;

    /// The ids a page of `candidates` holds, with its count, at `top` and `room`, and the reads it makes, as
    /// [`ranked_reads`] gives them, where `by_id` changes what a read by id answers and no read fails.
    fn ranked_ids(
        candidates: &[MatchingCandidate],
        at: (usize, u64),
        by_id: impl Fn(&mut ReadResponse),
    ) -> (Held, Vec<Read>) {
        let (ranked, reads) = ranked_reads(candidates, at, |read, _, response| {
            if read == "by id" {
                by_id(response);
            }
            Ok(())
        });
        (ranked.unwrap(), reads)
    }

    /// The ids a page of `candidates` holds, with its count, at `top` and `room`, or its error, and the reads it makes:
    /// a decision whose id starts with `served` is served, one that starts with `served-best` holds two terms and any
    /// other one, and `answer` changes or fails what a read answers, given which of the two it is and how many reads
    /// stood before it.
    fn ranked_reads(
        candidates: &[MatchingCandidate],
        (top, room): (usize, u64),
        answer: impl Fn(&str, usize, &mut ReadResponse) -> Result<(), KernelError>,
    ) -> (Result<Held, KernelError>, Vec<Read>) {
        let matching = Matching {
            top: Some(top),
            room,
            ..Matching::new("needle", "", MAX_READ_ROWS)
        };
        let listed = (candidates.iter())
            .map(|candidate| (candidate.object_id.as_str(), candidate))
            .collect();
        let terms = |id: &str| 1 + usize::from(id.starts_with("served-best"));
        let matched = (candidates.iter())
            .map(|candidate| (candidate.object_id.clone(), terms(&candidate.object_id)))
            .collect();
        let reads = std::cell::RefCell::new(Vec::new());
        let serve = |read, ids: &[String]| -> Result<ReadResponse, KernelError> {
            let before = reads.borrow().len();
            reads.borrow_mut().push((read, ids.to_vec()));
            let served = ids.iter().filter(|id| id.starts_with("served"));
            let rows = served.map(|id| {
                let mut row = row("decision", "");
                row.object.object_id.clone_from(id);
                row
            });
            let mut response = ReadResponse {
                known_as_of: 1,
                tip: 1,
                rows: rows.collect(),
                truncated: false,
                decisions: ids.iter().map(|id| (id.clone(), decision(id))).collect(),
                line_marks: HashMap::new(),
            };
            answer(read, before, &mut response)?;
            Ok(response)
        };
        let visible = |ids: &[String]| {
            serve("visible", ids).map(|response| VisibleAsOf {
                known_as_of: 1,
                tip: 1,
                rows: response.rows,
            })
        };
        let read = |ids: &[String], _, _| serve("by id", ids);
        let ranked = ranked_rows(&matching, candidates, &listed, matched, visible, read);
        let ids = |(rows, count): (PageRows, RankedCount)| {
            assert!(rows.iter().all(|(_, decision)| decision.is_some()));
            let ids = rows.into_iter().map(|(row, _)| row.object.object_id);
            (ids.collect(), count)
        };
        (ranked.map(|ranked| ranked.map(ids)), reads.into_inner())
    }

    /// The reads of a ranked page end at their number of decisions or at the byte budget. Of 40 decisions of 500,000
    /// bytes that no surface serves, a page that counts names 16, 16 and 8 to the serving view, whose rows hold their
    /// registry texts, and one that reads best first, where a row weighs six times its text, two at a time; of 2,000
    /// light ones the first names 1,024 and the rest, and the second 16, 64 and then 256. Sixteen rows of 500,000
    /// bytes of payload that the page holds leave 0.4 MiB of the budget, and the decisions of 300,000 bytes behind
    /// them are read three at a time, within 1 MiB, and not one by one. The ids a read holds and does not serve weigh
    /// too: decisions of 3 MiB of them are read two at a time.
    #[test]
    fn the_reads_of_a_ranked_page_end_at_their_number_or_at_the_byte_budget() {
        let light = [vec![16, 64], vec![256; 7], vec![128]].concat();
        let tail = [
            sized("served-best", 16, 500_000, 0),
            sized("hidden", 40, 300_000, 0),
        ]
        .concat();
        let mut unserved = sized("hidden", 4, 0, 0);
        for candidate in &mut unserved {
            candidate.unserved_bytes = 3 << 20;
        }
        for (candidates, top, room, read, sizes, count) in [
            (unserved, 1, 4, "by id", vec![2, 2], RankedCount::AtMost(4)),
            (
                sized("hidden", 40, 0, 500_000),
                1,
                0,
                "visible",
                vec![16, 16, 8],
                RankedCount::Ranked(0),
            ),
            (
                sized("hidden", 40, 0, 500_000),
                1,
                40,
                "by id",
                vec![2; 20],
                RankedCount::AtMost(40),
            ),
            (
                sized("hidden", 2_000, 0, 100),
                1,
                0,
                "visible",
                vec![1_024, 976],
                RankedCount::Ranked(0),
            ),
            (
                sized("hidden", 2_000, 0, 100),
                1,
                2_000,
                "by id",
                light,
                RankedCount::AtMost(2_000),
            ),
            (
                tail,
                17,
                56,
                "by id",
                [vec![17], vec![3; 13]].concat(),
                RankedCount::AtMost(56),
            ),
        ] {
            let (ranked, reads) = ranked_ids(&candidates, (top, room), |_| {});
            assert_eq!(ranked.map(|(_, count)| count), Some(count));
            assert!(reads.iter().all(|(named, _)| *named == read), "{read}");
            let named: Vec<usize> = reads.iter().map(|(_, ids)| ids.len()).collect();
            assert_eq!(named, sizes, "{count:?}");
        }
    }

    /// A page that counts names no decision to the serving view whose text and unserved ids together pass the byte
    /// budget: it gives way. One whose payload alone passes it is named, since that view reads no payload.
    #[test]
    fn a_page_that_counts_gives_way_ahead_of_a_text_past_the_byte_budget() {
        let budget = MAX_READ_ROW_BYTES as u64;
        for (payload_bytes, text_bytes, unserved_bytes, statements) in [
            (0, budget, 0, 2),
            (budget + 1, 0, 0, 2),
            (0, budget, 1, 1),
            (0, 0, budget + 1, 1),
        ] {
            let mut later = sized("later", 1, payload_bytes, text_bytes);
            later[0].unserved_bytes = unserved_bytes;
            let candidates = [sized("hidden", 16, 0, 500_000), later].concat();
            let (ranked, reads) = ranked_ids(&candidates, (1, 0), |_| {});
            let case = format!("{payload_bytes}, {text_bytes}, {unserved_bytes}");
            assert_eq!(ranked.is_none(), statements == 1, "{case}");
            assert_eq!(reads.len(), statements, "{case}");
            assert_eq!(reads[0].1.len(), 16);
        }
    }

    /// A candidate whose registry row names another commit than its decision, an older or a newer, makes the page give
    /// way ahead of its reads and is no error, also where the surface hides it; one with no registry row ranks.
    #[test]
    fn a_ranked_page_gives_way_for_a_candidate_of_two_commits_and_not_for_one_of_no_registry_row() {
        let mut candidates = [sized("hidden", 1, 40, 100), sized("served", 4, 40, 100)].concat();
        for (named, ranks) in [(None, true), (Some(0), false), (Some(2), false)] {
            candidates[0].registry_commit_seq = named;
            for room in [0, 5] {
                let (ranked, reads) = ranked_ids(&candidates, (2, room), |_| {});
                let answered = (ranked.is_some(), !reads.is_empty());
                assert_eq!(answered, (ranks, ranks), "{named:?}, {room}");
            }
        }
    }

    /// A row served at another commit than its decision's fails the page where the walk read the same commit twice: at
    /// the count, for a row that ranks behind `top` and is not read, and at the read by id, for the row it holds.
    #[test]
    fn a_row_counted_or_read_at_another_commit_than_its_decisions_fails_the_ranked_page() {
        let candidates = [
            sized("served", 1, 40, 100),
            sized("served-best", 1, 40, 100),
        ]
        .concat();
        for (moved, at, made) in [
            ("served-0000", "visible", 1),
            ("served-best-0000", "by id", 2),
        ] {
            let (ranked, reads) = ranked_reads(&candidates, (1, 0), |read, _, response| {
                for row in &mut response.rows {
                    if read == at && row.object.object_id == moved {
                        row.object.created_commit_seq = 2;
                    }
                }
                Ok(())
            });
            assert_eq!(ranked, Err(KernelError::CorruptCanonicalRow), "{at}");
            assert_eq!(reads.len(), made, "{at}");
        }
    }

    /// A read that fails ends the page with its error and no further read: the second statement of a count that has
    /// counted a row, and the second read best first. A page that gave way there would start the page asked without
    /// `top` for a request whose budget is spent. The reads are stand-ins, so this says nothing of the budget they
    /// run under.
    #[test]
    fn a_ranked_page_ends_with_the_error_of_a_later_read() {
        let candidates = [sized("served", 1, 40, 100), sized("hidden", 2_048, 40, 100)].concat();
        for (room, named) in [(0, "visible"), (2_049, "by id")] {
            let (ranked, reads) =
                ranked_reads(&candidates, (1, room), |_, before, _| match before {
                    0 => Ok(()),
                    _ => Err(KernelError::Deadline),
                });
            assert_eq!(ranked, Err(KernelError::Deadline), "{named}");
            let made: Vec<_> = reads.iter().map(|(read, _)| *read).collect();
            assert_eq!(made, [named; 2]);
        }
    }

    /// A row's [`weight`] is no less than what the body writes for it with a separator: for texts of one byte, where
    /// the names and numbers of its members decide, and for texts of 4,096 control bytes, each written as six, the
    /// object id twice. The stored sizes are those the kernel's walk sums: the payload, and the kind, the scope and the
    /// registry's id, kind, domain, source kind and lineage. A served row holds no `superseded_by`.
    #[test]
    fn a_rows_weight_is_no_less_than_its_encoding() {
        for text in ["a".to_owned(), "\u{1}".repeat(4_096)] {
            let mut row = row(&text, &text);
            row.object.object_id.clone_from(&text);
            row.object.source_kind.clone_from(&text);
            row.object.source_id.clone_from(&text);
            row.object.source_revision = i64::MIN;
            row.object.created_commit_seq = i64::MIN;
            row.scope_id = Some(text.clone());
            let mut decision = decision(&text);
            decision.decision_kind.clone_from(&text);
            let payload = serde_json::to_vec(&decision.payload).unwrap();
            let mut candidate = sized("", 1, payload.len() as u64, 7 * text.len() as u64).remove(0);
            candidate.object_id.clone_from(&text);
            let mut written = Vec::new();
            write_row(&mut written, &row, Some(&content(&decision)), i64::MIN);
            let (weight, written) = (weight(&candidate), written.len() as u64 + 1);
            assert!(written <= weight, "{written} for {weight}");
        }
    }

    /// A page that ranks weighs a row, and tells whether a scan counts it, by the size of its stored payload. So a
    /// decision whose texts the masks make longer than that payload without its names has no count of terms, and a page
    /// with one among
    /// its candidates gives way, also where it would not hold it. For a query that it does not match it is no candidate.
    /// The names that a payload stores are served too, with the words ahead of them, so neither makes room for a longer
    /// mask. Each mask here puts 19 bytes for 7. The stored payload holds 27 bytes beside its summary's token and its
    /// names, where the served texts hold 2 beside theirs: two masks fit and three do not, whatever names stand behind
    /// the texts. A count that took a name's value alone from the room would take three masks beside an `applies_to`,
    /// whose word is the longer, and beside an `author` alone in the spelling with a blank ahead of it; one that took a
    /// name's own length for its token's would take four masks beside a name of quotes.
    #[test]
    fn a_decision_that_its_masks_make_longer_than_its_stored_payload_has_no_count() {
        let author = "\"".repeat(256);
        for (secrets, counted, author, applies_to) in [
            (1, true, None, None),
            (4, false, None, None),
            (4, false, Some(&*author), None),
            (2, true, Some("alice"), Some("alice")),
            (3, false, Some("alice"), None),
            (3, false, None, Some("alice")),
            (3, false, Some("alice"), Some("alice")),
        ] {
            let line = ["sign with GPG_PASSPHRASE=Zx9", "!kq7 set\n"].concat();
            let mut old = decision("memory-longer");
            old.payload.summary = line.repeat(secrets);
            old.payload.rationale = String::new();
            old.attribution = DecisionAttribution {
                author: author.map(str::to_owned),
                applies_to: applies_to.map(str::to_owned),
            };
            let mut turned = json!({"rationale": "", "summary": old.payload.summary});
            for (member, name) in [("author", author), ("applies_to", applies_to)] {
                if let Some(name) = name {
                    turned[member] = json!(name);
                }
            }
            let payload = stored(&old).text;
            let spaced = [&b" "[..], &payload].concat();
            let turned = turned.to_string().into_bytes();
            for (payload, top) in [&payload, &spaced, &turned]
                .into_iter()
                .flat_map(|payload| [(payload, None), (payload, Some(1))])
            {
                let count = |query: &str| {
                    let mut matching = Matching::new(query, "", MAX_READ_ROWS);
                    matching.top = top;
                    matching.count(payload, &mut Vec::new())
                };
                assert_eq!(
                    count("sign"),
                    counted.then_some((true, 1)),
                    "{secrets} {author:?} {applies_to:?}"
                );
                assert_eq!(count("kq7"), Some((false, 0)), "{secrets}");
            }
        }
    }

    /// A page that counts asks the serving view about each candidate and reads by id the rows it holds alone; where that
    /// read answers fewer of them than were counted, or says that it was cut, the page gives way.
    #[test]
    fn a_page_that_counts_reads_by_id_the_rows_it_holds_alone_and_holds_them_all() {
        let candidates = [
            sized("hidden", 1, 40, 100),
            sized("served", 3, 40, 100),
            sized("served-best", 1, 40, 100),
        ]
        .concat();
        let held = ["served-0000", "served-best-0000"].map(str::to_owned);
        let (ranked, reads) = ranked_ids(&candidates, (2, 0), |_| {});
        assert_eq!(ranked, Some((held.to_vec(), RankedCount::Ranked(4))));
        let best_first = ["served-best-0000", "served-0000"].map(str::to_owned);
        let all = candidates.iter().map(|row| row.object_id.clone()).collect();
        assert_eq!(reads, [("visible", all), ("by id", best_first.to_vec())]);
        let (ranked, _) = ranked_ids(&candidates, (2, 0), |response| _ = response.rows.pop());
        assert_eq!(ranked, None, "a row counted and not read");
        let (ranked, _) = ranked_ids(&candidates, (2, 0), |response| response.truncated = true);
        assert_eq!(ranked, None, "a read that was cut");
    }

    /// A page that ranked its rows and that the encoder cuts, which the rows' weights keep [`ranked_rows`] from: with
    /// fewer rows than its count it is an error, and with as many it ends at the cut, names its last row and carries
    /// neither count. The same rows within the budget carry their count. Of two records that lost their text the cut page
    /// counts the one ahead of its last row, and the whole one both.
    #[test]
    fn a_ranked_page_the_encoder_cuts_is_an_error_below_its_count_and_carries_no_count_at_it() {
        let page = |bytes: usize| {
            let rows = ["a", "b"].map(|id| {
                let mut row = row("decision", "memory");
                row.object.object_id = id.to_owned();
                let mut decision = decision(id);
                decision.payload.summary = "s".repeat(bytes);
                (row, Some(PageDecision::from_row(decision)))
            });
            Page {
                known_as_of: 1,
                tip: 1,
                rows: rows.into(),
                truncated: false,
                overtaken: ["0", "aa"].map(|id| (Reverse(1), id.to_owned())).into(),
            }
        };
        let body = |page: &Page, count| {
            let count = Some(count);
            let body = encode(page, Pager::Matching { next: None, count }, &|| false);
            body.map(|body| serde_json::from_slice::<Value>(&body).unwrap())
        };
        let cut = page(MAX_READ_ROW_BYTES / 2);
        for count in [RankedCount::Ranked(3), RankedCount::AtMost(3)] {
            assert!(body(&cut, count).is_err(), "{count:?}");
        }
        for count in [RankedCount::Ranked(2), RankedCount::AtMost(2)] {
            let cut = body(&cut, count).unwrap();
            assert_eq!(cut["rows"].as_array().unwrap().len(), 1);
            let next = json!({"created_commit_seq": 1, "object_id": "a"});
            assert_eq!((&cut["next"], &cut["truncated"]), (&next, &json!(true)));
            assert!(cut.get("ranked").is_none() && cut.get("ranked_at_most").is_none());
            assert_eq!(cut["overtaken"], 1);
        }
        let whole = body(&page(10), RankedCount::Ranked(3)).unwrap();
        assert_eq!(
            (&whole["ranked"], &whole["truncated"], &whole["overtaken"]),
            (&json!(3), &json!(false), &json!(2))
        );
    }

    /// The rows a matching page holds ahead of its encoding stay within the byte budget, one batch and one row,
    /// where their payloads are short and another text of theirs is long: 40 memories of a 500,000-byte kind of
    /// two-byte characters, 40 of a 500,000-byte domain, 1,500 of an 8,000-byte lineage, and 8,192, as many as one
    /// walk tests, of a 16,384-byte kind: 134 MB of kinds behind payloads of 35 bytes. The pages, each read
    /// behind the `next` the encoder answers, serve every memory once, newest first. A page that sizes its reads by
    /// the payloads alone holds all the rows at once and serves the same pages; and one that reads them all and
    /// keeps the first of them fails on the oldest memory, whose payload does not decode while the first page is
    /// read.
    #[test]
    fn a_matching_page_holds_its_byte_budget_of_row_text_at_once() {
        use crate::kernel_route_fixtures::{
            MEMORY_DOMAIN, admission, ensure_domain, ensure_route_scope, intent,
            memory_decision_spec,
        };
        use kernel::{EventKind, SourceClass, TaintClass};

        let (kind, domain) = ("é".repeat(250_000), "d".repeat(500_000));
        let lineage = "l".repeat(8_000);
        let many = "k".repeat(16_384);
        for (count, per_commit, kind, domain, lineage) in [
            (40, 1, kind.as_str(), MEMORY_DOMAIN, "lineage"),
            (40, 1, "PROJECT_RULES", domain.as_str(), "lineage"),
            (1_500, 250, "PROJECT_RULES", MEMORY_DOMAIN, lineage.as_str()),
            (MAX_READ_ROWS, 256, many.as_str(), MEMORY_DOMAIN, "lineage"),
        ] {
            let directory = tempfile::tempdir().unwrap();
            let store = KernelStore::open(directory.path()).unwrap();
            let project = ProjectBinding::new(directory.path());
            let ids: Vec<String> = (0..count)
                .map(|index| format!("memory-{index:05}"))
                .collect();
            for commit in ids.chunks(per_commit) {
                let written = store.commit(intent(&commit[0]), |envelope| {
                    ensure_domain(envelope, domain)?;
                    let (_, scope_id) = ensure_route_scope(envelope, directory.path())?;
                    for object_id in commit {
                        let mut spec = memory_decision_spec(object_id, &scope_id, kind, "needle");
                        spec.domain_id = domain.to_owned();
                        spec.source_id = lineage.to_owned();
                        envelope.insert_decision(spec)?;
                        envelope.record_admission(admission(
                            object_id,
                            EventKind::Other,
                            None,
                            (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                        ))?;
                    }
                    Ok(String::new())
                });
                written.unwrap();
            }
            let matching = Matching::new("needle", domain, MAX_READ_ROWS);
            let oldest =
                rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
            let payload = "UPDATE decisions SET decision_payload=?1 WHERE object_id='memory-00000'";
            assert_eq!(oldest.execute(payload, [b"".as_slice()]).unwrap(), 1);
            let longest_row = kind.len() + domain.len() + lineage.len() + 1_024;
            let most = MAX_READ_ROW_BYTES + MIN_CHUNK_TEXT_BYTES as usize + longest_row;
            let mut served: Vec<String> = Vec::new();
            let mut before = None;
            loop {
                let (page, next, _) = matching_page(
                    &store,
                    &project,
                    Surface::ExplicitSearch,
                    None,
                    before.take(),
                    &matching,
                    &ScopeListSlot::default(),
                    &EvalBudget::unbounded(),
                )
                .unwrap();
                let held: usize = (page.rows.iter())
                    .map(|(row, decision)| row_text(row, decision.as_ref()))
                    .sum();
                assert!(
                    held <= most,
                    "{held} bytes held of {} rows",
                    page.rows.len()
                );
                let written = serde_json::to_vec(&DecisionPayload {
                    summary: "needle".to_owned(),
                    rationale: String::new(),
                });
                assert_eq!(oldest.execute(payload, [written.unwrap()]).unwrap(), 1);
                let next = next.as_ref().map(ReadCursor::position);
                let body = encode(&page, Pager::Matching { next, count: None }, &|| false).unwrap();
                let body: Value = serde_json::from_slice(&body).unwrap();
                let rows = body["rows"].as_array().unwrap();
                let id = |row: &Value| row["object"]["object_id"].as_str().unwrap().to_owned();
                served.extend(rows.iter().map(id));
                if body["truncated"] == false {
                    break;
                }
                before = Some(serde_json::from_value(body["next"].clone()).unwrap());
            }
            let newest_first: Vec<String> =
                (ids.chunks(per_commit).rev().flatten()).cloned().collect();
            assert_eq!(served, newest_first);
        }
    }

    /// The stored text of a decision's row, summed from what a test wrote: its payload's JSON, its kind, its scope,
    /// and its registry row's id, kind (`decision`), domain, source kind and lineage.
    fn stored_text(spec: &kernel::DecisionSpec) -> usize {
        serde_json::to_vec(&spec.payload).unwrap().len()
            + spec.decision_kind.len()
            + spec.scope_id.as_ref().unwrap().len()
            + spec.object_id.len()
            + "decision".len()
            + spec.domain_id.len()
            + spec.source_kind.len()
            + spec.source_id.len()
    }

    /// A page reads no further candidate once the text of its rows has passed its byte budget, and reads on where
    /// that text meets the budget exactly. Eighteen memories in commits of their own: the sixteen newest have a kind
    /// of 500,000 bytes, so the first read by id takes them and no seventeenth; the seventeenth's kind is cut so that
    /// the seventeen rows' texts are the budget exactly, or one byte more; and the oldest, with 400,000 bytes of
    /// payload beside its kind, is too long for the read that takes the seventeenth. A row's text is summed by
    /// [`stored_text`] from what the test wrote. At the budget exactly the page reads the eighteenth; one byte
    /// past it the page ends at the seventeenth and answers its position.
    #[test]
    fn a_matching_page_reads_on_at_its_text_budget_and_ends_one_byte_past_it() {
        use crate::kernel_route_fixtures::{
            MEMORY_DOMAIN, admission, ensure_domain, ensure_route_scope, intent,
            memory_decision_spec,
        };
        use kernel::{EventKind, SourceClass, TaintClass};

        let long_kind = "k".repeat(500_000);
        for past in [0, 1] {
            let directory = tempfile::tempdir().unwrap();
            let store = KernelStore::open(directory.path()).unwrap();
            let project = ProjectBinding::new(directory.path());
            for number in (1..=18).rev() {
                let object_id = format!("memory-{number:02}");
                let written = store.commit(intent(&object_id), |envelope| {
                    ensure_domain(envelope, MEMORY_DOMAIN)?;
                    let (_, scope_id) = ensure_route_scope(envelope, directory.path())?;
                    let of = |kind: &str, summary: &str| {
                        memory_decision_spec(&object_id, &scope_id, kind, summary)
                    };
                    let spec = match number {
                        18 => of(&long_kind, &format!("needle {}", "z".repeat(400_000))),
                        17 => {
                            let sixteen = 16 * stored_text(&of(&long_kind, "needle"));
                            let rest = MAX_READ_ROW_BYTES + past
                                - sixteen
                                - stored_text(&of("", "needle"));
                            assert!(0 < rest && rest < 500_000, "{rest}");
                            of(&"k".repeat(rest), "needle")
                        }
                        _ => of(&long_kind, "needle"),
                    };
                    envelope.insert_decision(spec)?;
                    envelope.record_admission(admission(
                        &object_id,
                        EventKind::Other,
                        None,
                        (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                    ))?;
                    Ok(String::new())
                });
                written.unwrap();
            }
            let matching = Matching::new("needle", MEMORY_DOMAIN, MAX_READ_ROWS);
            let (page, next, _) = matching_page(
                &store,
                &project,
                Surface::ExplicitSearch,
                None,
                None,
                &matching,
                &ScopeListSlot::default(),
                &EvalBudget::unbounded(),
            )
            .unwrap();
            let served: Vec<&str> = (page.rows.iter())
                .map(|(row, _)| row.object.object_id.as_str())
                .collect();
            let expected: Vec<String> = (1..=18 - past)
                .map(|number| format!("memory-{number:02}"))
                .collect();
            assert_eq!(served, expected, "{past} past the budget");
            if past == 1 {
                let next = next.map(|next| next.object_id);
                assert_eq!(next.as_deref(), Some("memory-17"));
            }
        }
    }

    /// Commits each `(object_id, kind, text)` as a memory of the project rooted at `root`, oldest first, each in
    /// a commit of its own; a memory's summary is `text`, and so is its rationale where `text` is not its id.
    fn commit_memories(
        store: &KernelStore,
        root: &std::path::Path,
        memories: &[(&str, &str, &str)],
    ) {
        use crate::kernel_route_fixtures::{
            MEMORY_DOMAIN, admission, ensure_domain, ensure_route_scope, intent,
            memory_decision_spec,
        };
        use kernel::{EventKind, SourceClass, TaintClass};

        for &(object_id, kind, text) in memories {
            store
                .commit(intent(object_id), |envelope| {
                    ensure_domain(envelope, MEMORY_DOMAIN)?;
                    let (_, scope_id) = ensure_route_scope(envelope, root)?;
                    let mut spec = memory_decision_spec(object_id, &scope_id, kind, text);
                    if text != object_id {
                        spec.payload.rationale = text.to_owned();
                    }
                    envelope.insert_decision(spec)?;
                    envelope.record_admission(admission(
                        object_id,
                        EventKind::Other,
                        None,
                        (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                    ))?;
                    Ok(String::new())
                })
                .unwrap();
        }
    }

    /// The bytes of row text a page holds for one row, from the row's own fields: its registry texts and scope,
    /// and a decision's kind and the JSON of its summary and rationale.
    fn row_text(row: &VisibleRow, decision: Option<&PageDecision>) -> usize {
        let object = &row.object;
        [
            Some(&object.object_id),
            Some(&object.object_kind),
            Some(&object.domain_id),
            Some(&object.source_kind),
            Some(&object.source_id),
            row.scope_id.as_ref(),
        ]
        .into_iter()
        .flatten()
        .map(String::len)
        .sum::<usize>()
            + decision.map_or(0, |decision| {
                decision.decision_kind.len()
                    + decision.summary_json().len()
                    + decision.rationale_json().len()
            })
    }

    /// The read by ids of `kernel.read` keeps a page's first row whatever its payload weighs and cuts from the
    /// second, whatever its kind, while the other callers of `read_visible_page` keep today's cut: under a payload
    /// cap of 64 bytes, a read of a memory of 200, an observation and a light memory serves the heavy memory alone
    /// for `kernel.read` and none of them for the other callers.
    #[test]
    fn the_read_by_ids_keeps_its_first_row_for_kernel_read_alone() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let project = ProjectBinding::new(directory.path());
        let heavy = "h".repeat(200);
        commit_memories(
            &store,
            directory.path(),
            &[("light", "PROJECT_RULES", "light")],
        );
        commit_observation(&store, directory.path(), "observed", "observed");
        commit_memories(
            &store,
            directory.path(),
            &[("heavy", "PROJECT_RULES", heavy.as_str())],
        );
        let ids = [
            "heavy".to_owned(),
            "light".to_owned(),
            "observed".to_owned(),
        ];
        let caps = (MAX_READ_ROWS, 64);
        let served = |read: ReadResponse| {
            let served: Vec<String> = read
                .rows
                .iter()
                .map(|row| row.object.object_id.clone())
                .collect();
            (served, read.truncated)
        };
        let first_row_kept = read_visible_page(
            &store,
            &project,
            Surface::ExplicitSearch,
            None,
            RowSelection::Objects(&ids),
            None,
            caps,
            true,
            None,
            None,
        )
        .unwrap();
        let other = read_visible_within(
            &store,
            &project,
            Surface::ExplicitSearch,
            None,
            RowSelection::Objects(&ids),
            caps,
        )
        .unwrap();
        assert_eq!(
            (served(first_row_kept), served(other)),
            ((vec!["heavy".to_owned()], true), (Vec::new(), true))
        );
    }

    /// A page keeps its first row whatever it weighs up to the frame: a decision whose stored payload passes the
    /// 64 MiB frame, which no commit writes, fails `kernel.read`'s scan and its read by ids closed before its
    /// payload is read where it is the page's first row, where a page that kept it would load it and serve nothing.
    /// Behind another first row it is cut as any heavy row is, and the page serves that row and `truncated`.
    #[test]
    fn a_first_row_past_the_frame_fails_the_read_before_its_payload_is_read() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let project = ProjectBinding::new(directory.path());
        commit_memories(
            &store,
            directory.path(),
            &[
                ("light", "PROJECT_RULES", "light"),
                ("heavy", "PROJECT_RULES", "heavy"),
                ("newest", "PROJECT_RULES", "newest"),
            ],
        );
        let db = rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        // A payload of the frame's bytes of rationale and some 30 beside them, as a damaged store holds it.
        let frame = crate::dispatch::MAX_WIRE_BODY_BYTES / 2;
        db.execute(
            &format!(
                "UPDATE decisions SET decision_payload=CAST('{{\"summary\":\"s\",\"rationale\":\"'
                 || hex(zeroblob({frame})) || '\"}}' AS BLOB) WHERE object_id='heavy'"
            ),
            [],
        )
        .unwrap();
        let ids = ["heavy".to_owned(), "light".to_owned()];
        let behind = ["newest".to_owned(), "heavy".to_owned()];
        let caps = (MAX_READ_ROWS, MAX_READ_ROW_BYTES);
        let surface = Surface::ExplicitSearch;
        let by_ids = |ids| {
            read_visible_page(
                &store,
                &project,
                surface,
                None,
                RowSelection::Objects(ids),
                None,
                caps,
                true,
                None,
                None,
            )
            .map(|read| (read.rows.len(), read.truncated))
        };
        let scan = |before| {
            newest_page(
                &store,
                &project,
                surface,
                None,
                before,
                &EvalBudget::unbounded(),
            )
            .map(|page| (page.rows.len(), page.truncated))
        };
        let first = newest_page(
            &store,
            &project,
            surface,
            None,
            None,
            &EvalBudget::unbounded(),
        )
        .unwrap();
        let newest = &first.rows[0].0.object;
        let after_newest = ReadCursor {
            created_commit_seq: newest.created_commit_seq,
            object_id: newest.object_id.clone(),
        };
        assert_eq!(
            [
                by_ids(&ids),
                scan(Some(after_newest)),
                by_ids(&behind),
                scan(None)
            ],
            [
                Err(KernelError::CorruptCanonicalRow),
                Err(KernelError::CorruptCanonicalRow),
                Ok((1, true)),
                Ok((1, true))
            ]
        );
    }

    /// A matching page holds a row to the frame by its stored text, as a plain page holds its first row. One admitted
    /// memory whose stored kind brings its text one byte past the frame, which no commit writes, stands behind a
    /// newer memory the surface serves. From the tip, the matching page and the plain page each serve the newer
    /// memory and say that rows follow, and the matching page answers the newer memory's position; read on from
    /// that answer it fails, as the plain page behind the newer memory does. A matching page that holds the payload alone to the
    /// frame reads the kind and serves the row for the publisher to refuse, one that refuses the row wherever it
    /// stands fails the page from the tip, and one that answers the refused row's position reads on past it. With the text at the frame exactly, both pages behind the newer memory
    /// hold the row. Beside it stands a memory with no admission, which the surface hides, whose kind alone passes
    /// the frame and which holds the needle: it fails neither page, where a page that judged each candidate of its
    /// walk would fail on it. That the refused row's decision is not read is held by the order of the read's
    /// statements and by no assertion here.
    #[test]
    fn a_row_whose_kind_brings_its_text_past_the_frame_fails_the_matching_page_it_leads() {
        use crate::kernel_route_fixtures::{
            MEMORY_DOMAIN, admission, ensure_domain, ensure_route_scope, intent,
            memory_decision_spec,
        };
        use kernel::{EventKind, SourceClass, TaintClass};

        let frame = crate::dispatch::MAX_WIRE_BODY_BYTES;
        for past in [0, 1] {
            let directory = tempfile::tempdir().unwrap();
            let store = KernelStore::open(directory.path()).unwrap();
            let project = ProjectBinding::new(directory.path());
            let mut beside_kind = 0;
            let written = store.commit(intent("memory"), |envelope| {
                ensure_domain(envelope, MEMORY_DOMAIN)?;
                let (_, scope_id) = ensure_route_scope(envelope, directory.path())?;
                let of = |id: &str, kind: &str| memory_decision_spec(id, &scope_id, kind, "needle");
                beside_kind = stored_text(&of("memory", ""));
                envelope.insert_decision(of("hidden", "PROJECT_RULES"))?;
                envelope.insert_decision(of("memory", "PROJECT_RULES"))?;
                envelope.record_admission(admission(
                    "memory",
                    EventKind::Other,
                    None,
                    (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                ))?;
                Ok(String::new())
            });
            written.unwrap();
            commit_memories(
                &store,
                directory.path(),
                &[("newer", "PROJECT_RULES", "needle")],
            );
            let newer = || {
                Some(ReadCursor {
                    created_commit_seq: store.tip().unwrap(),
                    object_id: "newer".to_owned(),
                })
            };
            let db = rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
            let longer = "UPDATE decisions SET decision_kind=?1 WHERE object_id=?2";
            for (object_id, kind_bytes) in [
                ("hidden", frame + 1),
                ("memory", frame + past - beside_kind),
            ] {
                let kind = "k".repeat(kind_bytes);
                assert_eq!(db.execute(longer, [kind.as_str(), object_id]).unwrap(), 1);
            }
            let matching = Matching::new("needle", MEMORY_DOMAIN, MAX_READ_ROWS);
            let surface = Surface::ExplicitSearch;
            let budget = EvalBudget::unbounded();
            // The rows of each page, and whether it says that rows follow: for the matching page, the position it answers.
            let plain = |before| {
                newest_page(&store, &project, surface, None, before, &budget)
                    .map(|page| (page.rows.len(), page.truncated))
            };
            let found = |before| {
                matching_page(
                    &store,
                    &project,
                    surface,
                    None,
                    before,
                    &matching,
                    &ScopeListSlot::default(),
                    &budget,
                )
                .map(|(page, next, _)| (page.rows.len(), next))
            };
            if past == 0 {
                let behind = found(newer()).map(|(rows, next)| (rows, next.is_some()));
                assert_eq!([plain(newer()), behind], [Ok((1, false)); 2]);
                continue;
            }
            assert_eq!(plain(None), Ok((1, true)));
            let (rows, next) = found(None).unwrap();
            let next = next.unwrap();
            assert_eq!(
                (rows, next.created_commit_seq, next.object_id.as_str()),
                (1, store.tip().unwrap(), "newer")
            );
            let behind = found(Some(next)).map(|(rows, next)| (rows, next.is_some()));
            assert_eq!(
                [plain(newer()), behind],
                [Err(KernelError::CorruptCanonicalRow); 2]
            );
        }
    }

    /// A project whose decisions carry their weight in the kind, a text the store takes at 512 KiB as it takes a
    /// summary: the scan's page holds at most the route's budget and one row of row text, and leaves the rest to
    /// the next page. A page that counts the payload alone holds all 48 rows, three times the budget.
    #[test]
    fn a_scan_page_of_heavy_kinds_holds_its_budget_and_one_row() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let project = ProjectBinding::new(directory.path());
        let kind = "k".repeat(512 * 1024);
        let ids: Vec<String> = (0..48).map(|index| format!("memory-{index:02}")).collect();
        let memories: Vec<(&str, &str, &str)> = ids
            .iter()
            .map(|id| (id.as_str(), kind.as_str(), id.as_str()))
            .collect();
        commit_memories(&store, directory.path(), &memories);
        let page = newest_page(
            &store,
            &project,
            Surface::ExplicitSearch,
            None,
            None,
            &EvalBudget::unbounded(),
        )
        .unwrap();
        let texts: Vec<usize> = page
            .rows
            .iter()
            .map(|(row, decision)| row_text(row, decision.as_ref()))
            .collect();
        let held: usize = texts.iter().sum();
        assert!(page.truncated);
        // Each row holds 512 KiB of kind and some 150 bytes beside it, so a 16th row passes 8 MiB.
        assert_eq!(page.rows.len(), 15);
        assert!(
            held <= MAX_READ_ROW_BYTES + texts.iter().max().unwrap(),
            "the page holds {held} bytes of row text in {} rows under a budget of {MAX_READ_ROW_BYTES}",
            page.rows.len()
        );
    }

    /// A visible decision whose decision row the snapshot lacks fails the scan closed where it falls at the page's
    /// byte cut, as anywhere else on the page: a scan that cut first would end the page there as `truncated` and
    /// leave the damage to the next page.
    #[test]
    fn a_damaged_row_at_the_scans_cut_fails_the_page() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let project = ProjectBinding::new(directory.path());
        // The oldest memory's id, of a length an earlier build admitted, and its lineage (the id and `-lineage`)
        // hold 600,008 bytes of registry text it keeps without its decision, so it takes the page past 8 MiB
        // behind 15 memories of a 512 KiB kind.
        let damaged = "d".repeat(300_000);
        kernel::earlier_build_ids::admit(|| {
            commit_memories(
                &store,
                directory.path(),
                &[(&damaged, "PROJECT_RULES", &damaged)],
            )
        });
        let kind = "k".repeat(512 * 1024);
        let ids: Vec<String> = (0..15).map(|index| format!("memory-{index:02}")).collect();
        let memories: Vec<(&str, &str, &str)> = ids
            .iter()
            .map(|id| (id.as_str(), kind.as_str(), id.as_str()))
            .collect();
        commit_memories(&store, directory.path(), &memories);
        // Its decision row ends at the tip while its registry row stays live, as a damaged store could hold it.
        let db = rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        let tip = store.tip().unwrap();
        db.execute(
            "UPDATE decisions SET invalidated_commit_seq=?1 WHERE object_id=?2",
            rusqlite::params![tip, damaged],
        )
        .unwrap();
        let page = newest_page(
            &store,
            &project,
            Surface::ExplicitSearch,
            None,
            None,
            &EvalBudget::unbounded(),
        );
        assert_eq!(page.err(), Some(KernelError::CorruptCanonicalRow));
    }

    /// Observations count as decisions do: a project of observations whose lineages each hold 512 KiB, which the
    /// commit holds an observation's lineage to (the redaction scan's ceiling, not a decision's 8 KiB), ends the scan's
    /// page where its row text passes the budget. A cut that counts decision rows alone holds all 20 rows.
    #[test]
    fn a_scan_page_of_heavy_observations_holds_its_budget_and_one_row() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let project = ProjectBinding::new(directory.path());
        for index in 0..20 {
            let lineage = format!("{index:02}{}", "l".repeat(512 * 1024 - 2));
            commit_observation(
                &store,
                directory.path(),
                &format!("observed-{index:02}"),
                &lineage,
            );
        }
        let page = newest_page(
            &store,
            &project,
            Surface::ExplicitSearch,
            None,
            None,
            &EvalBudget::unbounded(),
        )
        .unwrap();
        assert!(page.truncated);
        // Each row holds a lineage of 512 KiB and some 120 bytes beside it, so a 16th row passes 8 MiB.
        assert_eq!(page.rows.len(), 15);
    }

    /// Commits an observation of the project rooted at `root` under `object_id`, with `source_id` as its lineage.
    fn commit_observation(
        store: &KernelStore,
        root: &std::path::Path,
        object_id: &str,
        source_id: &str,
    ) {
        use crate::kernel_route_fixtures::{
            MEMORY_DOMAIN, admission, ensure_domain, ensure_route_scope, intent,
        };
        use kernel::{
            EventKind, ObservationPayload, ObservationSpec, Sensitivity, SourceClass, TaintClass,
        };

        store
            .commit(intent(object_id), |envelope| {
                ensure_domain(envelope, MEMORY_DOMAIN)?;
                let (_, scope_id) = ensure_route_scope(envelope, root)?;
                envelope.insert_observation(ObservationSpec {
                    observation_id: object_id.to_owned(),
                    object_id: object_id.to_owned(),
                    domain_id: MEMORY_DOMAIN.to_owned(),
                    proposition_id: None,
                    scope_id: Some(scope_id),
                    anchor_id: None,
                    evidence_id: None,
                    observation_kind: "code_present".to_owned(),
                    payload: ObservationPayload {
                        summary: "code present".to_owned(),
                        classification: "code_present".to_owned(),
                        detail: None,
                    },
                    observed_at: 1,
                    dependencies: Vec::new(),
                    source_kind: "repo".to_owned(),
                    source_id: source_id.to_owned(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?;
                envelope.record_admission(admission(
                    object_id,
                    EventKind::Other,
                    None,
                    (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                ))?;
                Ok(String::new())
            })
            .unwrap();
    }

    /// A memory heavier than the page's budget between light ones ends one page and opens the next, and the scan
    /// goes on behind it: the first page ends before it, the second starts with it, and a third serves the older
    /// memory. Each page goes on from the last row the one before served, as a caller of `kernel.read` does. The
    /// heavy memory holds every text at the bound the kernel admits it at, so its stored text alone passes the
    /// page's budget and the scan, as the encoder, keeps it as its page's first row.
    #[test]
    fn a_scan_goes_on_behind_a_row_heavier_than_the_page() {
        use crate::kernel_route_fixtures::{admission, intent, memory_decision_spec};
        use kernel::{DomainSpec, EventKind, SourceClass, TaintClass};

        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let project = ProjectBinding::new(directory.path());
        let field = |text: &str| text.repeat(512 * 1024);
        // One control byte takes six bytes of JSON, so the summary and rationale take 6 MiB as stored, and the
        // kind, the domain, the source kind and the scope take 512 KiB each: 8 MiB and a few bytes of row text.
        let (heavy, domain, scope_id) = (field("\u{1}"), field("d"), field("s"));
        commit_memories(
            &store,
            directory.path(),
            &[("older", "PROJECT_RULES", "an ordinary memory")],
        );
        store
            .commit(intent("heavy"), |envelope| {
                envelope.insert_domain(DomainSpec {
                    domain_id: domain.clone(),
                    object_id: "heavy-domain".to_owned(),
                    name: "heavy".to_owned(),
                    source_kind: "repo".to_owned(),
                    source_id: "heavy-domain".to_owned(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                envelope.insert_scope(kernel::ScopeSpec {
                    scope_id: scope_id.clone(),
                    object_id: "heavy-scope".to_owned(),
                    source_id: "heavy-scope".to_owned(),
                    ..project.scope_spec(&domain)
                })?;
                let object_id = "h".repeat(512);
                let mut spec = memory_decision_spec(&object_id, &scope_id, &heavy, &heavy);
                spec.domain_id = domain.clone();
                spec.source_kind = field("k");
                spec.source_id = "l".repeat(8192);
                spec.payload.rationale = heavy.clone();
                envelope.insert_decision(spec)?;
                envelope.record_admission(admission(
                    &object_id,
                    EventKind::Other,
                    None,
                    (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                ))?;
                Ok(String::new())
            })
            .unwrap();
        commit_memories(
            &store,
            directory.path(),
            &[
                ("newer-1", "PROJECT_RULES", "a newer memory"),
                ("newer-2", "PROJECT_RULES", "the newest memory"),
            ],
        );
        let mut pages: Vec<(Vec<String>, bool)> = Vec::new();
        let mut before = None;
        while pages.len() < 8 {
            let page = newest_page(
                &store,
                &project,
                Surface::ExplicitSearch,
                None,
                before,
                &EvalBudget::unbounded(),
            )
            .unwrap();
            let body: Value = serde_json::from_slice(&encode_page(&page, false).unwrap()).unwrap();
            let rows = body["rows"].as_array().unwrap();
            assert!(
                rows.iter()
                    .all(|row| row["decision"]["decision_kind"].is_string())
            );
            before = rows.last().map(|row| ReadCursor {
                created_commit_seq: row["object"]["created_commit_seq"].as_i64().unwrap(),
                object_id: row["object"]["object_id"].as_str().unwrap().to_owned(),
            });
            let ids: Vec<String> = rows
                .iter()
                .map(|row| row["object"]["object_id"].as_str().unwrap().to_owned())
                .collect();
            let truncated = body["truncated"] == true;
            // The scan ends each page itself, ahead of the encoder: its rows are the rows the body serves.
            let scanned: Vec<String> = page
                .rows
                .iter()
                .map(|(row, _)| row.object.object_id.clone())
                .collect();
            assert_eq!((&scanned, page.truncated), (&ids, truncated));
            pages.push((ids, truncated));
            if !truncated {
                break;
            }
        }
        let page = |ids: &[&str], truncated: bool| {
            (ids.iter().map(|id| (*id).to_owned()).collect(), truncated)
        };
        let heavy_id = "h".repeat(512);
        assert_eq!(
            pages,
            [
                page(&["newer-2", "newer-1"], true),
                page(&[heavy_id.as_str()], true),
                page(&["older"], false),
            ]
        );
    }

    /// A ranked page ranks each decision with its own count also where its walk of one scope's rows gives way to the
    /// commit index, which hands the payloads in another order than the candidates stand in. Three commits of three
    /// memories are written in the order `a`, `c`, `b`; `1-b` alone holds both terms, and the row `1-c` is moved to the
    /// oldest commit. The first walk has tested `1-b` by the time it meets that row, and the second tests `1-a`
    /// behind it. A page that paired the counts with the candidates by their order would hold `1-a`.
    #[test]
    fn a_ranked_page_ranks_each_decision_with_its_own_count_where_its_walk_gives_way() {
        use crate::kernel_route_fixtures::{
            MEMORY_DOMAIN, admission, ensure_domain, ensure_route_scope, intent,
            memory_decision_spec,
        };
        use kernel::{EventKind, SourceClass, TaintClass};

        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let project = ProjectBinding::new(directory.path());
        let mut commits = Vec::new();
        for commit in 0..3 {
            let written = store.commit(intent(&format!("rows-{commit}")), |envelope| {
                ensure_domain(envelope, MEMORY_DOMAIN)?;
                let (_, scope_id) = ensure_route_scope(envelope, directory.path())?;
                for name in ["a", "c", "b"] {
                    let id = format!("{commit}-{name}");
                    let text = if id == "1-b" {
                        "needle second"
                    } else {
                        "needle"
                    };
                    let spec = memory_decision_spec(&id, &scope_id, "PROJECT_RULES", text);
                    envelope.insert_decision(spec)?;
                    envelope.record_admission(admission(
                        &id,
                        EventKind::Other,
                        None,
                        (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                    ))?;
                }
                Ok(String::new())
            });
            written.unwrap();
            commits.push(store.tip().unwrap());
        }
        let db = rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        // The registry's own trigger keeps a row as it was written.
        db.execute_batch("DROP TRIGGER object_registry_append_only_update")
            .unwrap();
        for table in ["decisions", "object_registry"] {
            let moved = format!("UPDATE {table} SET created_commit_seq=?1 WHERE object_id='1-c'");
            assert_eq!(db.execute(&moved, [commits[0]]).unwrap(), 1, "{table}");
        }
        for (room, count) in [(0, RankedCount::Ranked(9)), (9, RankedCount::AtMost(9))] {
            let matching = Matching {
                top: Some(1),
                room,
                ..Matching::new("needle second", MEMORY_DOMAIN, MAX_READ_ROWS)
            };
            let (page, next, counted) = matching_page(
                &store,
                &project,
                Surface::ExplicitSearch,
                None,
                None,
                &matching,
                &ScopeListSlot::default(),
                &EvalBudget::unbounded(),
            )
            .unwrap();
            let served: Vec<&str> = (page.rows.iter())
                .map(|(row, _)| row.object.object_id.as_str())
                .collect();
            assert_eq!(served, ["1-b"]);
            assert_eq!((next.is_none(), counted), (true, Some(count)));
        }
    }

    /// Commits the memory `id`, verified, so that each surface serves it, whose summary is `text` and whose rationale is
    /// the empty string.
    fn remember(store: &KernelStore, root: &std::path::Path, id: &str, text: &str) {
        use crate::kernel_route_fixtures::{commit_verified_memory, ensure_route_scope, intent};

        let mut scope = String::new();
        let written = store.commit(intent(&format!("scope-{id}")), |envelope| {
            scope = ensure_route_scope(envelope, root)?.1;
            Ok(String::new())
        });
        written.unwrap();
        commit_verified_memory(store, id, id, &scope, "PROJECT_RULES", text);
    }

    /// Erases each of the records `ids`, of one revision each, as an operator does: its text and then its retirement, in
    /// one commit.
    fn erase(store: &KernelStore, ids: &[&str]) {
        for id in ids {
            let intent = crate::kernel_route_fixtures::intent(&format!("erase-{id}"));
            let erased = store.commit(intent, |envelope| {
                let target = kernel::RemediationTarget::DecisionPayload {
                    object_id: (*id).to_owned(),
                };
                envelope.remediate_text(target, "operator", 1)?;
                envelope.retire_decision(id)?;
                Ok(String::new())
            });
            erased.unwrap();
        }
    }

    /// A matching page counts a decision of its query that evidence has hidden since its commit, whose class turned `secret`
    /// behind it, ranked or not. It counts none for a query that the decision does not match, none at the commit that hid it,
    /// and none whose text it carries: where the class lands as the page reads its texts, the page has the row. It rejects a
    /// page that looks only where it ranks, or only where it does not, and a count of each decision on such evidence.
    #[test]
    fn a_matching_page_counts_the_decisions_that_a_stricter_class_hid_beneath_it() {
        use crate::kernel_route_fixtures::{
            DOMAIN, MEMORY_DOMAIN, ensure_domain, ensure_route_scope, ingest_request, intent,
            memory_decision_spec, verify_decision,
        };
        use kernel::Sensitivity::{Normal, Secret};

        let directory = tempfile::tempdir().unwrap();
        let store = Arc::new(KernelStore::open(directory.path()).unwrap());
        let project = ProjectBinding::new(directory.path());
        let ingest = |store: &KernelStore, id: &str, class| {
            let request = ingest_request(id, id.as_bytes(), class);
            store.ingest_artifact(request).unwrap().evidence_id
        };
        let domain = store.commit(intent("domain"), |envelope| {
            ensure_domain(envelope, DOMAIN)?;
            ensure_domain(envelope, MEMORY_DOMAIN)?;
            Ok(String::new())
        });
        domain.unwrap();
        for id in ["one", "two", "three", "four", "five"] {
            let cited = ingest(&store, id, Normal);
            let written = store.commit(intent(&format!("write-{id}")), |envelope| {
                let (_, scope) = ensure_route_scope(envelope, directory.path())?;
                envelope.insert_decision(kernel::DecisionSpec {
                    evidence_id: Some(cited),
                    ..memory_decision_spec(id, &scope, "PROJECT_RULES", "harbor")
                })?;
                verify_decision(envelope, id)?;
                Ok(String::new())
            });
            written.unwrap();
        }
        let read = |as_of, query: &str, top| {
            let matching = Matching {
                top,
                ..Matching::new(query, MEMORY_DOMAIN, MAX_READ_ROWS)
            };
            let (lists, budget) = (ScopeListSlot::default(), EvalBudget::unbounded());
            let surface = Surface::ExplicitSearch;
            let (page, ..) = matching_page(
                &store,
                &project,
                surface,
                Some(as_of),
                None,
                &matching,
                &lists,
                &budget,
            )
            .unwrap();
            let ids = page
                .rows
                .iter()
                .map(|(row, _)| row.object.object_id.as_str());
            (ids.collect::<Vec<_>>().join(" "), page.overtaken.len())
        };
        for (top, hidden, carried, left) in [
            (None, "three", "five", "five four two one"),
            (Some(1), "two", "four", "four"),
        ] {
            let noted = store.tip().unwrap();
            ingest(&store, hidden, Secret);
            assert_eq!(read(noted, "harbor", top), (left.to_owned(), 1), "{hidden}");
            assert_eq!(read(noted, "pier", top), (String::new(), 0), "{hidden}");
            let tip = store.tip().unwrap();
            assert_eq!(read(tip, "harbor", top), (left.to_owned(), 0), "{hidden}");

            let (writer, id) = (Arc::clone(&store), carried);
            canonical_memory::cut_read_for_test("texts", move || {
                let request = ingest_request(id, id.as_bytes(), Secret);
                writer.ingest_artifact(request).unwrap();
            });
            assert_eq!(read(tip, "harbor", top), (left.to_owned(), 0), "{carried}");
            assert!(store.tip().unwrap() > tip, "{carried}");
        }
    }

    /// A matching page at an earlier commit counts the decisions whose text an erase took since: those that its walk came to
    /// and that its surface served its project then, whatever word it asks for, ranked or not. It counts none at the tip,
    /// none of another project, none that the surface hides, none for a live memory that stores the marker, and none for a
    /// commit that erased nothing. An erase that lands between the walk and the reads of the texts is counted too. It rejects
    /// a page that counts the rows that hold a word of the marker alone, one that counts for the store and not for the
    /// route, and one that asks its walk alone.
    #[test]
    fn a_matching_page_counts_the_decisions_whose_text_was_lost_beneath_it() {
        use crate::kernel_route_fixtures::{
            MEMORY_DOMAIN, admission, ensure_route_scope, intent, memory_decision_spec,
        };
        use kernel::{EventKind, SourceClass, TaintClass};

        let directory = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let store = Arc::new(KernelStore::open(directory.path()).unwrap());
        let project = ProjectBinding::new(directory.path());
        let marker = "[redacted:operator]";
        remember(&store, directory.path(), "gone", "pier");
        let labeled = store.commit(intent("labeled"), |envelope| {
            let (_, scope) = ensure_route_scope(envelope, directory.path())?;
            let id = "gone-labeled";
            envelope.insert_decision(memory_decision_spec(id, &scope, "PROJECT_RULES", "pier"))?;
            let model = (SourceClass::ModelInference, TaintClass::AssistantInference);
            envelope.record_admission(admission(id, EventKind::Other, None, model))?;
            Ok(String::new())
        });
        labeled.unwrap();
        remember(&store, elsewhere.path(), "gone-elsewhere", "harbor");
        remember(&store, directory.path(), "marked", marker);
        for id in ["one", "two", "three"] {
            remember(&store, directory.path(), id, "harbor");
        }
        let noted = store.tip().unwrap();
        let (search, inject) = (Surface::ExplicitSearch, Surface::AutoInject);
        let read = |surface, as_of, before, query: &str, max_rows, top| {
            let matching = Matching {
                top,
                ..Matching::new(query, MEMORY_DOMAIN, max_rows)
            };
            let (lists, budget) = (ScopeListSlot::default(), EvalBudget::unbounded());
            let at = Some(as_of);
            let (page, next, count) = matching_page(
                &store, &project, surface, at, before, &matching, &lists, &budget,
            )
            .unwrap();
            let end = next.as_ref().map(ReadCursor::position);
            let body = encode(&page, Pager::Matching { next: end, count }, &|| false).unwrap();
            let body: Value = serde_json::from_slice(&body).unwrap();
            let rows = body["rows"].as_array().unwrap().iter();
            let ids = rows.map(|row| row["object"]["object_id"].as_str().unwrap().to_owned());
            let lost = body
                .get("overtaken")
                .map_or(0, |lost| lost.as_u64().unwrap());
            (ids.collect::<Vec<_>>(), lost, next)
        };
        let count = |surface, as_of, query: &str, top| {
            read(surface, as_of, None, query, MAX_READ_ROWS, top).1
        };
        for query in ["harbor", "redacted", "pier"] {
            assert_eq!(
                count(search, noted, query, None),
                0,
                "{query} ahead of an erase"
            );
        }

        erase(&store, &["gone", "gone-labeled", "gone-elsewhere"]);
        for query in ["harbor", "redacted", "pier"] {
            assert_eq!(count(search, noted, query, None), 2, "{query}");
            assert_eq!(count(search, noted, query, Some(1)), 2, "{query}, ranked");
            assert_eq!(
                count(inject, noted, query, None),
                1,
                "{query}, its own surface's"
            );
            assert_eq!(
                count(search, store.tip().unwrap(), query, None),
                0,
                "{query}, at the tip"
            );
        }
        // A page that its rows end counts what it came to, and the one behind it the rest.
        let (ids, lost, next) = read(search, noted, None, "harbor", 2, None);
        assert_eq!((ids, lost), (vec!["three".to_owned(), "two".to_owned()], 0));
        let (ids, lost, next) = read(search, noted, next, "harbor", 2, None);
        assert_eq!(
            (ids, lost, next.is_none()),
            (vec!["one".to_owned()], 2, true)
        );

        // Between the walk and the reads by id.
        for (top, id) in [(None, "three"), (Some(1), "two")] {
            let writer = Arc::clone(&store);
            canonical_memory::cut_read_for_test("texts", move || erase(&writer, &[id]));
            let before = store.tip().unwrap();
            assert_eq!(count(search, before, "harbor", top), 1, "{id}");
            assert_eq!(store.tip().unwrap(), before + 1, "{id}");
        }
        let (writer, root) = (Arc::clone(&store), elsewhere.path().to_owned());
        canonical_memory::cut_read_for_test("texts", move || {
            remember(&writer, &root, "theirs", "harbor")
        });
        let before = store.tip().unwrap();
        assert_eq!(count(search, before, "harbor", None), 0);
        assert!(store.tip().unwrap() > before);
    }

    /// A page's rows, each as its id, the first characters of the summary that it is served with and whether it says that it
    /// was erased, and whether the page says that rows follow.
    type Told = (Vec<String>, bool);

    fn told(page: &Page) -> Told {
        let rows = page.rows.iter().map(|(row, decision)| {
            let decision = decision.as_ref().unwrap();
            let summary: String = serde_json::from_slice(decision.summary_json()).unwrap();
            let mark = if decision.erased { " (erased)" } else { "" };
            let head: String = summary.chars().take(19).collect();
            format!("{}: {head}{mark}", row.object.object_id)
        });
        (rows.collect(), page.truncated)
    }

    fn page_of(rows: &[&str], truncated: bool) -> Told {
        (
            rows.iter().map(|row| (*row).to_owned()).collect(),
            truncated,
        )
    }

    /// The project's memories at `as_of` as the three forms of `kernel.read` serve them: the plain page, the read of `ids`
    /// and the page that matches `query`, asked with `top` or without. No page gives a count beside an erased row.
    fn reads(
        (store, project): (&KernelStore, &ProjectBinding),
        as_of: i64,
        ids: &[&str],
        (query, top): (&str, Option<usize>),
    ) -> [Result<Told, KernelError>; 3] {
        let (surface, at) = (Surface::ExplicitSearch, Some(as_of));
        let (budget, lists) = (EvalBudget::unbounded(), ScopeListSlot::default());
        let ids: Vec<String> = ids.iter().map(|id| (*id).to_owned()).collect();
        let matching = Matching {
            top,
            ..Matching::new(
                query,
                crate::kernel_route_fixtures::MEMORY_DOMAIN,
                MAX_READ_ROWS,
            )
        };
        let by_ids = read_visible(store, project, surface, at, RowSelection::Objects(&ids));
        let matched = matching_page(
            store, project, surface, at, None, &matching, &lists, &budget,
        );
        [
            newest_page(store, project, surface, at, None, &budget).map(|page| told(&page)),
            by_ids.map(|read| told(&Page::from(read))),
            matched.map(|(page, _, count)| {
                let erased = page
                    .rows
                    .iter()
                    .any(|(_, decision)| decision.as_ref().unwrap().erased);
                assert!(count.is_none() || !erased, "a count beside an erased row");
                told(&page)
            }),
        ]
    }

    /// What the walk of a memory block delivers at `as_of` under `caps` to a session that wrote none of the memories.
    fn block(
        (store, project): (&KernelStore, &ProjectBinding),
        as_of: i64,
        caps: (usize, usize),
    ) -> Result<Told, KernelError> {
        let reader = [Some("a-session-that-wrote-none")];
        canonical_memory::read_other_sessions(store, project, &reader, as_of, caps)
            .map(|response| told(&Page::from(response)))
    }

    const MARKER: &str = "[redacted:operator]";

    /// At a commit ahead of its end, a record that an operator erased, or that a delete of the project's memory took, is
    /// answered by each form of `kernel.read` with the marker and says that it was erased, whether its text was short or
    /// longer than the page statement reads with its row; no block holds it. So is a memory whose writer stored just what an
    /// erase writes, once an ordinary act retired it. A live one says nothing of it and is in the block, and a retired one with
    /// a text of its own keeps both. At the tip no form has a retired row. It rejects a mark by the text alone, one by the
    /// retirement alone, one tied to one of the two operations, and a block that goes by the text.
    #[test]
    fn an_erased_record_is_marked_in_each_read_and_in_no_block() {
        let long = "harbor ".repeat(10_000);
        for whole_project in [false, true] {
            let directory = tempfile::tempdir().unwrap();
            let store = KernelStore::open(directory.path()).unwrap();
            let project = ProjectBinding::new(directory.path());
            let of = (&store, &project);
            let memories = [
                ("older", "harbor opens at six"),
                ("gone", "harbor shuts at ten"),
                ("gone-long", &long),
                ("marked", MARKER),
                ("marked-ended", MARKER),
                ("retired", "harbor has one pier"),
            ];
            for (id, text) in memories {
                remember(&store, directory.path(), id, text);
            }
            let (noted, ids) = (store.tip().unwrap(), memories.map(|(id, _)| id));
            let whole = (MAX_READ_ROWS, MAX_READ_ROW_BYTES);
            let asked = ("harbor redacted", None);
            let all = page_of(
                &[
                    "retired: harbor has one pier",
                    "marked-ended: [redacted:operator]",
                    "marked: [redacted:operator]",
                    "gone-long: harbor harbor harbo",
                    "gone: harbor shuts at ten",
                    "older: harbor opens at six",
                ],
                false,
            );
            assert_eq!(
                reads(of, noted, &ids, asked),
                [Ok(all.clone()), Ok(all.clone()), Ok(all.clone())]
            );
            assert_eq!(block(of, noted, whole), Ok(all));

            let intent = crate::kernel_route_fixtures::intent("ended");
            let ended = store.commit(intent, |envelope| {
                envelope.retire_decision("marked-ended")?;
                envelope.retire_decision("retired")?;
                Ok(String::new())
            });
            ended.unwrap();
            let mark = |id: &str| format!("{id}: {MARKER} (erased)");
            let erased = [
                "retired",
                "marked-ended",
                "marked",
                "gone-long",
                "gone",
                "older",
            ]
            .map(mark);
            let (then, in_block): (Vec<&str>, Vec<&str>) = if whole_project {
                let intent = crate::kernel_route_fixtures::intent("delete");
                let deleted = store.commit(intent, |envelope| {
                    envelope.remediate_project(project.scope(), "operator", 1)?;
                    Ok(String::new())
                });
                deleted.unwrap();
                (erased.iter().map(String::as_str).collect(), vec![])
            } else {
                erase(&store, &["gone", "gone-long"]);
                let [_, ended, _, long, gone, _] = &erased;
                let [retired, marked, older] = [
                    "retired: harbor has one pier",
                    "marked: [redacted:operator]",
                    "older: harbor opens at six",
                ];
                (
                    vec![retired, ended, marked, long, gone, older],
                    vec![retired, marked, older],
                )
            };
            let page = Ok(page_of(&then, false));
            for asked in [asked, (asked.0, Some(1))] {
                assert_eq!(
                    reads(of, noted, &ids, asked),
                    [page.clone(), page.clone(), page.clone()]
                );
            }
            assert_eq!(block(of, noted, whole), Ok(page_of(&in_block, false)));
            let live: &[&str] = if whole_project { &[] } else { &in_block[1..] };
            let live = Ok(page_of(live, false));
            let tip = store.tip().unwrap();
            assert_eq!(
                reads(of, tip, &ids, asked),
                [live.clone(), live.clone(), live.clone()]
            );
            assert_eq!(block(of, tip, whole), live);
        }
    }

    /// An erase that lands between the statements that choose a page's rows and the one that reads their texts leaves no row
    /// that holds the marker and does not say so, in the domain of memory and in that of the host's references, by each form
    /// of `kernel.read`. A matching page then holds a row for a word that stood in its former text alone: the mark tells it
    /// from a match, and the page counts it as lost. The page is encoded with the member once, for that row. It rejects a mark
    /// that is taken where the rows are chosen.
    #[test]
    fn a_row_whose_text_is_lost_as_a_page_reads_it_is_marked() {
        use kernel::{DecisionSpec, EventKind, SourceClass, TaintClass};

        let heavy = format!("harbor {}", "\u{1}".repeat(20_000));
        let memory = crate::kernel_route_fixtures::MEMORY_DOMAIN;
        let cases = [(0, None), (1, None), (2, None), (2, Some(1))];
        let domains = [memory, crate::kernel_routes::reference::DOMAIN_ID];
        for (domain, (at, asked)) in domains
            .into_iter()
            .flat_map(|of| cases.map(|case| (of, case)))
        {
            let directory = tempfile::tempdir().unwrap();
            let store = Arc::new(KernelStore::open(directory.path()).unwrap());
            let project = ProjectBinding::new(directory.path());
            let ids = ["one", "gone"];
            for id in ids {
                let intent = crate::kernel_route_fixtures::intent(id);
                let written = store.commit(intent, |envelope| {
                    use crate::kernel_route_fixtures as fixtures;
                    fixtures::ensure_domain(envelope, domain)?;
                    let (_, scope) = fixtures::ensure_route_scope(envelope, directory.path())?;
                    let spec = fixtures::memory_decision_spec(id, &scope, "PROJECT_RULES", &heavy);
                    envelope.insert_decision(DecisionSpec {
                        domain_id: domain.to_owned(),
                        ..spec
                    })?;
                    let user = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
                    envelope.record_admission(fixtures::admission(
                        id,
                        EventKind::Other,
                        None,
                        user,
                    ))?;
                    Ok(String::new())
                });
                written.unwrap();
            }
            let (tip, writer) = (store.tip().unwrap(), Arc::clone(&store));
            let (surface, at_tip, budget) =
                (Surface::ExplicitSearch, Some(tip), EvalBudget::unbounded());
            canonical_memory::cut_read_for_test("texts", move || erase(&writer, &["gone"]));
            let page = match at {
                0 => newest_page(&store, &project, surface, at_tip, None, &budget).unwrap(),
                1 => {
                    let ids = ids.map(str::to_owned);
                    read_visible(
                        &store,
                        &project,
                        surface,
                        at_tip,
                        RowSelection::Objects(&ids),
                    )
                    .unwrap()
                    .into()
                }
                _ => {
                    let matching = Matching {
                        top: asked,
                        ..Matching::new("harbor", domain, MAX_READ_ROWS)
                    };
                    let lists = ScopeListSlot::default();
                    let (page, _, count) = matching_page(
                        &store, &project, surface, at_tip, None, &matching, &lists, &budget,
                    )
                    .unwrap();
                    assert_eq!((count, page.overtaken.len()), (None, 1));
                    page
                }
            };
            let rows = [
                "gone: [redacted:operator] (erased)",
                "one: harbor \u{1}\u{1}\u{1}\u{1}\u{1}\u{1}\u{1}\u{1}\u{1}\u{1}\u{1}\u{1}",
            ];
            assert_eq!(
                told(&page),
                page_of(&rows, false),
                "{domain}, {at}, {asked:?}"
            );
            let body = encoded(&page, false);
            assert_eq!(
                body.matches(r#","erased":true,"labeled""#).count(),
                1,
                "{body}"
            );
        }
    }

    /// The walk of a memory block passes erased rows over ahead of its caps and of its bound on pages: with one row to a page
    /// it comes to the live memory behind eight erased ones, at a cap of bytes that the marker alone would pass too, and it
    /// says that it left nothing out where an erased row alone stands behind. Ahead of the erase the same walk ends at the
    /// newest row. It rejects a walk that meets an erased row where it reads the texts of a page.
    #[test]
    fn an_erased_row_spends_nothing_of_a_block() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let project = ProjectBinding::new(directory.path());
        let of = (&store, &project);
        let gone = [1, 2, 3, 4, 5, 6, 7, 8].map(|at| format!("gone-{at}"));
        remember(&store, directory.path(), "gone-0", "harbor");
        remember(&store, directory.path(), "live", "harbor");
        for id in &gone {
            remember(&store, directory.path(), id, "harbor");
        }
        let noted = store.tip().unwrap();
        assert_eq!(
            block(of, noted, (1, 1024)),
            Ok(page_of(&["gone-8: harbor"], true))
        );
        erase(&store, &gone.each_ref().map(String::as_str));
        assert_eq!(
            block(of, noted, (1, 1024)),
            Ok(page_of(&["live: harbor"], true))
        );
        erase(&store, &["gone-0"]);
        let sizes = store
            .decision_payload_sizes_as_of(&["live".to_owned()], noted)
            .unwrap();
        let weight = sizes[0].1 as usize;
        assert!(weight < r#"{"summary":"","rationale":""}"#.len() + MARKER.len());
        for bytes in [1024, weight] {
            assert_eq!(
                block(of, noted, (1, bytes)),
                Ok(page_of(&["live: harbor"], false))
            );
        }
    }

    /// A visible decision whose decision row the snapshot lacks fails the read beside an erased row, also where that decision
    /// row holds the marker; a matching page passes over such a decision, as the wire document says. At the commit that wrote
    /// it the damaged row stands in both tables, and each form serves it; one that holds the marker says that it was erased,
    /// since its decision row tells it from no erased one. It rejects a read that takes a damaged row for an erased one.
    #[test]
    fn a_visible_decision_with_no_payload_still_fails_the_read() {
        for text in ["harbor", MARKER] {
            let directory = tempfile::tempdir().unwrap();
            let store = KernelStore::open(directory.path()).unwrap();
            let project = ProjectBinding::new(directory.path());
            let (of, whole) = ((&store, &project), (MAX_READ_ROWS, MAX_READ_ROW_BYTES));
            remember(&store, directory.path(), "torn", text);
            let written = store.tip().unwrap();
            remember(&store, directory.path(), "gone", "harbor");
            let noted = store.tip().unwrap();
            erase(&store, &["gone"]);
            let db = rusqlite::Connection::open(store.db_path_for_test()).unwrap();
            let tear = "UPDATE decisions SET invalidated_commit_seq=created_commit_seq+1 WHERE object_id='torn'";
            assert_eq!(db.execute(tear, []).unwrap(), 1);
            let (ids, asked) = (["torn", "gone"], ("harbor redacted", None));
            let torn = || Err(KernelError::CorruptCanonicalRow);
            let gone = Ok(page_of(&["gone: [redacted:operator] (erased)"], false));
            assert_eq!(
                reads(of, noted, &ids, asked),
                [torn(), torn(), gone],
                "{text}"
            );
            assert_eq!(block(of, noted, whole), torn(), "{text}");
            let (row, in_block): (&str, &[&str]) = match text {
                MARKER => ("torn: [redacted:operator] (erased)", &[]),
                _ => ("torn: harbor", &["torn: harbor"]),
            };
            let row = Ok(page_of(&[row], false));
            assert_eq!(
                reads(of, written, &ids, asked),
                [row.clone(), row.clone(), row],
                "{text}"
            );
            assert_eq!(
                block(of, written, whole),
                Ok(page_of(in_block, false)),
                "{text}"
            );
        }
    }
}
