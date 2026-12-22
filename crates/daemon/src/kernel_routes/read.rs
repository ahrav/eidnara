//! `kernel.read`: the visible rows of one surface at one snapshot, filtered
//! to the bound project, each carrying the mutation token `kernel.commit`
//! checks. Decision objects also carry their decision row, so a client can
//! render the decision text without a second route.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use kernel::applicability::EvalBudget;
use kernel::{
    ChunkRow, DecisionContent, DecisionRow, KernelError, KernelStore, ServingPosition, Surface,
    VisibleRow,
};
use serde::Deserialize;
use serde_json::Value;

use super::project::{ProjectBinding, ScopeFilter, stored_terms};
use super::serving;
use super::{InvalidReason, KernelOutcome, read_unit, state_only};
use crate::HandlerCore;
use crate::dispatch::{PreparedOutcome, PreparedOutput, PreparedOutputError};
use crate::json_string::{canonical_string_end, json_string_len, push_json_string};
use crate::transform_unit::PassEntry;

const OPERATION: &str = "kernel.read";

/// Rows served per read. A row's fixed JSON structure (registry fields, token, visibility, scope) encodes to ~500 bytes before payload text, so this cap keeps a payload-light response in the low tens of mebibytes and bounds client-side parse and ranking work; memory surfaces render at most ~100 rows per query, so the newest rows this cap keeps dominate every surface's candidate set.
pub const MAX_READ_ROWS: usize = 8192;

/// Byte budget for the serialized `rows` array: one eighth of the 64 MiB wire cap. A page keeps its first row whatever it weighs and cuts at the first later row that brings the rows past the budget, so every row the kernel admits is served and a rows array holds at most this budget and one row. The store admits each text's input within 512 KiB, the redaction scan's ceiling (redaction can lengthen a decision's kind, summary or rationale, putting a placeholder for each secret it finds; the figures below are for texts without placeholders), and a row encodes at most ten such texts beside fixed words (a decision's kind, summary and rationale, the object id twice, the object kind, domain, source kind, lineage and scope), each escaped at most six bytes to one, so a row encodes to under 31 MiB and a rows array with the fixed envelope of under 200 bytes stays under 40 MiB, within the cap that would fail the whole response. The assertion below holds the looser sum of this budget, ten such texts and 4 KiB of envelope under the cap. A decision the kernel commits now has an object id within 512 bytes and a lineage within 8 KiB, so its row encodes to under 19 MiB; the ten texts are for rows earlier builds stored. Typical memory rows run ~1 KiB, so thousands fit before [`MAX_READ_ROWS`] binds first.
pub const MAX_READ_ROW_BYTES: usize = crate::dispatch::MAX_WIRE_BODY_BYTES / 8;

const _: () = assert!(
    MAX_READ_ROW_BYTES + 10 * 6 * context_core::redaction::MAX_REDACTABLE_BYTES + 4096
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
    /// A query of 1 to [`MAX_MATCHING_BYTES`] bytes, which holds a term: the page serves, of the rows the plain
    /// page serves, the decision objects of the domain `decisions_of` whose summary, a line feed and rationale
    /// hold a term of the query. It stands with `decisions_of` and beside no `object_ids` and no `gated: true`.
    #[serde(default)]
    matching: Option<String>,
    /// The domain whose decisions a page read with `matching` serves.
    #[serde(default)]
    decisions_of: Option<String>,
    /// The most rows a page read with `matching` serves, from 1 to [`MAX_READ_ROWS`], which it is without the
    /// member.
    #[serde(default)]
    max_rows: Option<u64>,
    /// Prototype (outside seat h75): the most rows a page read with `matching` holds, from 1 to
    /// [`MAX_READ_ROWS`]. Where its walk holds more candidates than `top`, the page ranks them in the portable
    /// contract's reference order (more terms, then the newer commit, then the lower object id) by the counts
    /// the walk took, asks the serving view which of them its surface serves as rows a scan of the portable
    /// gateway counts, reads the best `top` of those by id, and holds them, in serving order; it ends where its
    /// walk ends, whatever `max_rows` holds, and its member `ranked` holds the count of the rows a scan counts
    /// among the candidates. Where it cannot rank the candidates, it gathers its rows as it does without the
    /// member and ends where it would; where it gathered more than `top`, it holds the best `top` of the rows a
    /// scan counts among them, and `ranked` holds their count. A page that cannot rank its rows either way
    /// holds them all and no `ranked`.
    #[serde(default)]
    top: Option<u64>,
    /// Prototype, step 4 (outside seat h75): the most rows the asking scan can still count before its scan bound;
    /// it stands with `top`. A ranked page whose walk holds no more candidates than `room` asks the serving view
    /// about none of them: the bound cannot fall among its rows, whichever of them the surface serves. It reads
    /// its candidates by id best first until `top` rows are served, and holds, in `ranked_at_most` and not in
    /// `ranked`, the count of its candidates, of which the rows a scan counts are some. Without the member, and
    /// where the candidates are more than `room`, the page counts as the member `top` states.
    #[serde(default)]
    room: Option<u64>,
    /// Clock the lag age is measured against, so a test can place a read on
    /// either side of the age threshold; production reads take the wall clock.
    #[cfg(feature = "test-support")]
    #[serde(default)]
    now_ms: Option<i64>,
}

impl ReadRequest {
    /// The matching page the read asks for, or why its members are refused: `matching`, `decisions_of` and
    /// `max_rows` stand together, beside no `object_ids` and no `gated: true`, each within its bound, and the query
    /// holds a term. The refusals name the bounds the wire document states.
    fn matching(&self) -> Result<Option<Matching>, &'static str> {
        const _: () = assert!(MAX_MATCHING_BYTES == 4_096 && MAX_READ_ROWS == 8_192);
        let Some(query) = &self.matching else {
            if self.decisions_of.is_some()
                || self.max_rows.is_some()
                || self.top.is_some()
                || self.room.is_some()
            {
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
        let max_rows = match self.max_rows {
            None => MAX_READ_ROWS,
            Some(rows) => usize::try_from(rows)
                .ok()
                .filter(|rows| (1..=MAX_READ_ROWS).contains(rows))
                .ok_or("max_rows is from 1 to 8192")?,
        };
        let top = match self.top {
            None => None,
            Some(rows) => Some(
                usize::try_from(rows)
                    .ok()
                    .filter(|rows| (1..=MAX_READ_ROWS).contains(rows))
                    .ok_or("top is from 1 to 8192")?,
            ),
        };
        if self.room.is_some() && top.is_none() {
            return Err("room stands with top");
        }
        let terms = portable_contract::TermMatcher::new(query);
        if terms.is_empty() {
            return Err("matching holds no term");
        }
        Ok(Some(Matching {
            terms,
            domain_id: domain_id.clone(),
            max_rows,
            top,
            room: self.room,
        }))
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

pub(crate) struct ReadResponse {
    pub(crate) known_as_of: i64,
    pub(crate) tip: i64,
    pub(crate) rows: Vec<VisibleRow>,
    /// Whether the read left out rows the selection admits: rows beyond the caller's row cap, or rows from the first whose cumulative payload passes the caller's payload-byte cap (from the second row on, where the read keeps its first row). The route serializer applies a further byte budget to the encoded rows, so the response's flag can be `true` while `truncated` here is `false`.
    pub(crate) truncated: bool,
    /// Decision rows keyed by `object_id`, looked up at `known_as_of`. Total
    /// over the visible decision-kind rows in `rows`: a missing entry fails
    /// the read, so a `None` lookup during rendering means a non-decision row.
    pub(crate) decisions: HashMap<String, DecisionRow>,
}

/// The rows a read admits before [`MAX_READ_ROWS`] and [`MAX_READ_ROW_BYTES`] apply, so a bounded read spends its budget only on rows the caller can use rather than on the rest of the project's surface.
#[derive(Debug, Clone, Copy)]
pub(crate) enum RowSelection<'a> {
    /// Applied in the kernel query, so a targeted lookup addresses a row the bounded unfiltered read drops.
    Objects(&'a [String]),
    /// Applied in the kernel query as well; `keeps` re-checks each returned row.
    DomainDecisions(&'a str),
    /// The named objects, applied in the kernel query, of which the decision objects of the domain are kept.
    DomainObjects(&'a [String], &'a str),
}

impl RowSelection<'_> {
    fn keeps(self, row: &VisibleRow) -> bool {
        match self {
            Self::Objects(_) => true,
            Self::DomainDecisions(domain_id) | Self::DomainObjects(_, domain_id) => {
                row.object.object_kind == "decision" && row.object.domain_id == domain_id
            }
        }
    }
}

/// Orders rows for a max-heap whose maximum is the serving-order-last row: an older `created_commit_seq` ranks greater, and among rows of one commit the greater `object_id` ranks greater, so the heap's peek is exactly the row a full newest-first sort then truncate drops first.
struct ServingOrderLast(VisibleRow);

impl Ord for ServingOrderLast {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .0
            .object
            .created_commit_seq
            .cmp(&self.0.object.created_commit_seq)
            .then_with(|| self.0.object.object_id.cmp(&other.0.object.object_id))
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

/// A decision as a page serves it: its kind, and its payload as the JSON string tokens of the payload's two
/// fields, each the bytes `serde_json` writes for the field's text.
#[derive(Debug, PartialEq, Eq)]
struct PageDecision {
    decision_kind: String,
    /// The bytes that hold both tokens.
    text: Vec<u8>,
    summary: std::ops::Range<usize>,
    rationale: std::ops::Range<usize>,
}

impl PageDecision {
    /// The decision of a stored payload that is the text the kernel writes for a decision payload: the two
    /// fields in stored order, each string in `serde_json`'s encoding. The stored tokens are then the bytes that
    /// decoding the payload and encoding its fields would write, so the page serves them without that round
    /// trip. Any other text is `None`, and the page reads that decision by id.
    fn from_stored(content: DecisionContent) -> Option<Self> {
        const SUMMARY: &[u8] = b"{\"summary\":";
        const RATIONALE: &[u8] = b",\"rationale\":";
        let text = content.stored_payload;
        if !text.starts_with(SUMMARY) || std::str::from_utf8(&text).is_err() {
            return None;
        }
        let summary = SUMMARY.len()..canonical_string_end(&text, SUMMARY.len())?;
        if !text[summary.end..].starts_with(RATIONALE) {
            return None;
        }
        let rationale_start = summary.end + RATIONALE.len();
        let rationale = rationale_start..canonical_string_end(&text, rationale_start)?;
        if text[rationale.end..] != *b"}" {
            return None;
        }
        Some(Self {
            decision_kind: content.decision_kind,
            text,
            summary,
            rationale,
        })
    }

    fn from_row(decision: DecisionRow) -> Self {
        let payload = decision.payload;
        let mut text = Vec::with_capacity(
            json_string_len(&payload.summary) + json_string_len(&payload.rationale),
        );
        push_json_string(&mut text, &payload.summary);
        let summary = 0..text.len();
        push_json_string(&mut text, &payload.rationale);
        Self {
            decision_kind: decision.decision_kind,
            rationale: summary.end..text.len(),
            summary,
            text,
        }
    }

    fn summary_json(&self) -> &[u8] {
        &self.text[self.summary.clone()]
    }

    fn rationale_json(&self) -> &[u8] {
        &self.text[self.rationale.clone()]
    }
}

/// One page of a read: rows in serving order, each decision object beside the content the read serves for it.
struct Page {
    known_as_of: i64,
    tip: i64,
    rows: Vec<(VisibleRow, Option<PageDecision>)>,
    /// Whether the read left rows out before the byte budget of the encoding applied.
    truncated: bool,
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
                content = decision.content.and_then(PageDecision::from_stored);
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
    })
}

/// The most bytes of a `matching` query: the portable contract's bound on a Find's query.
const MAX_MATCHING_BYTES: usize = portable_contract::MAX_QUERY_BYTES;

/// The stored payload bytes behind which the walk of a matching page goes on to no further commit: at two texts of
/// 512 KiB each a walk of [`MAX_READ_ROWS`] decisions would test gigabytes.
const MAX_WALK_BYTES: u64 = 64 * 1024 * 1024;

/// The candidates a matching page reads by id at once where it has fewer rows left to fill, so it reads past
/// candidates its surface does not serve in few reads; their text can make a read smaller.
const MIN_CANDIDATE_BATCH: usize = 256;

/// A read's `matching` query, with its domain, its most rows and, on a ranked page, the most it holds.
pub(crate) struct Matching {
    terms: portable_contract::TermMatcher,
    domain_id: String,
    max_rows: usize,
    top: Option<usize>,
    /// The most rows the asking scan can still count before its bound, where it says so.
    room: Option<u64>,
}

impl Matching {
    /// How many of the query's terms a stored decision payload's summary, a line feed and its rationale hold: the
    /// text a page serves for the decision, decoded as the kernel decodes it, and the count the portable
    /// contract's reference order ranks it by. `None` for a payload that does not decode.
    fn count(&self, payload: &[u8]) -> Option<usize> {
        let kernel::DecisionPayload {
            mut summary,
            rationale,
        } = serde_json::from_slice(payload).ok()?;
        summary.reserve(rationale.len() + 1);
        summary.push('\n');
        summary.push_str(&rationale);
        Some(self.terms.matched(&summary))
    }
}

/// The most candidates a ranked page asks the serving view about in one statement.
const COUNT_BATCH: usize = 1024;

/// The fewest candidates a ranked page that takes no count reads by id at once, so it reads past candidates its
/// surface does not serve in few reads.
const MIN_BEST_BATCH: usize = 16;

/// The rows of a page, each decision object beside the content the read serves for it.
type PageRows = Vec<(VisibleRow, Option<PageDecision>)>;

/// A ranked page's count, and whether it is the count of the rows a scan counts or of the walk's candidates.
type RankedCount = Option<(usize, bool)>;

/// Prototype, step 3 (outside seat h75). Whether a scan of the portable gateway counts the served row of `candidate`
/// toward its scan bound and ranks it: the test of the gateway's `Row::ranks` on what the serving view and the walk
/// know of the row. The row is of the page's domain and no hidden row, since the surface serves it; its `labeled`
/// flag stands with its visibility, its class is `normal` or `sensitive`, its revision is one of the contract, and
/// its source kind and lineage are within the contract's bounds. `None` where its stored payload or its other texts
/// are longer than a text field of the contract, so that their sizes do not tell whether each field is within it.
///
/// The gateway and the daemon hold this test twice here; a ticket would give it one place in the contract crate.
fn scan_counts(row: &VisibleRow, candidate: &kernel::MatchingCandidate) -> Option<bool> {
    let text = portable_contract::MAX_TEXT_FIELD_BYTES as u64;
    if candidate.payload_bytes > text || candidate.text_bytes > text {
        return None;
    }
    let object = &row.object;
    let labeled = row.visibility == kernel::SurfaceVisibility::Labeled;
    Some(
        row.visibility != kernel::SurfaceVisibility::Hidden
            && row.labeled == labeled
            && matches!(
                object.sensitivity,
                kernel::Sensitivity::Normal | kernel::Sensitivity::Sensitive
            )
            && u64::try_from(object.source_revision)
                .is_ok_and(|revision| revision <= portable_contract::MAX_REVISION)
            && object.source_kind.len() <= portable_contract::MAX_SOURCE_KIND_BYTES
            && object.source_id.len() <= portable_contract::MAX_LINEAGE_BYTES,
    )
}

/// Prototype, step 3 (outside seat h75). The rows the surface serves of the objects `ids`, of the domain's
/// decisions behind `before`, as [`read_visible_page`] selects them, read through the serving view alone: no
/// payload size, no decision and no page is read for them.
#[allow(clippy::too_many_arguments)] // The page's position travels with the read's bounds.
fn served_candidates(
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    requested: i64,
    ids: &[String],
    domain_id: &str,
    before: Option<&ReadCursor>,
    budget: &EvalBudget,
) -> Result<Vec<VisibleRow>, KernelError> {
    let scope = project.scope_term();
    let mut filter = ScopeFilter::new(project);
    let mut terms = |scope_id: &str| store.scope_terms_within_budget(scope_id, budget);
    let visible = store.visible_as_of_in_scope_within_budget(
        surface,
        requested,
        Some(ids),
        Some(scope),
        budget,
    )?;
    let selection = RowSelection::DomainObjects(ids, domain_id);
    let mut rows = Vec::new();
    for row in visible.rows {
        if selection.keeps(&row)
            && before.is_none_or(|cursor| cursor.position().precedes(&row.object))
            && filter.matches(row.scope_id.as_deref(), &mut terms)?
        {
            rows.push(row);
        }
    }
    Ok(rows)
}

/// Prototype, steps 2 to 4 (outside seat h75). The best `top` rows, in serving order, of the rows a scan counts
/// among a walk's candidates, in the portable contract's reference order by the counts the walk took, with the
/// page's count and whether that count is of the rows a scan counts (`true`) or of the candidates (`false`). The
/// candidates are ranked first.
///
/// Where the asking scan's `room` holds the candidates, its bound cannot fall among them, and the page takes no
/// count: it reads the candidates by id best first until `top` rows a scan counts are served, and answers the
/// count of its candidates. So that page costs its walk and the reads of about `top` rows, where a gathered page
/// reads every candidate.
///
/// Otherwise the serving view says which candidates the surface serves as rows a scan counts ([`scan_counts`]),
/// with no read of a payload or a decision, and the best `top` of those are read by id. That page costs its walk,
/// the serving view's statement over its candidates and the read of `top` rows, and its count is of rows the
/// binding may see alone.
///
/// `None`, for a page gathered as before, where the walk holds no more than `top` candidates, where a candidate
/// cannot be ranked, as [`rank_cut`] states it of a row, where [`scan_counts`] cannot tell of a served row, and
/// where a read by id left a row out for its caps or did not serve the rows the serving view named.
#[allow(clippy::too_many_arguments)] // The page's position and its walk travel with the read's bounds.
fn best_rows(
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    requested: i64,
    before: Option<&ReadCursor>,
    matching: &Matching,
    top: usize,
    (candidates, counts): (&[kernel::MatchingCandidate], &HashMap<&str, usize>),
    budget: &EvalBudget,
) -> Result<Option<(PageRows, usize, bool)>, KernelError> {
    if candidates.len() <= top {
        return Ok(None);
    }
    let mut counted = Vec::with_capacity(candidates.len());
    for candidate in candidates {
        let id = candidate.object_id.as_str();
        let (Some(&matched), Ok(recency)) =
            (counts.get(id), u64::try_from(candidate.created_commit_seq))
        else {
            return Ok(None);
        };
        if id.len() > portable_contract::KEY_BYTES.1 {
            return Ok(None);
        }
        counted.push(portable_contract::Counted {
            matched,
            recency,
            id: id.as_bytes(),
        });
    }
    let order = portable_contract::rank_counted(counted.len(), &counted);
    let position: HashMap<&str, usize> = (candidates.iter().enumerate())
        .map(|(position, candidate)| (candidate.object_id.as_str(), position))
        .collect();
    // A row served at another commit than its decision's would put the page's position out of the walk's.
    let candidate_of = |row: &VisibleRow| {
        (position.get(row.object.object_id.as_str()))
            .copied()
            .filter(|&at| candidates[at].created_commit_seq == row.object.created_commit_seq)
            .ok_or(KernelError::CorruptCanonicalRow)
    };
    let weighs = |at: usize| {
        (candidates[at].payload_bytes)
            .saturating_add(candidates[at].text_bytes.saturating_mul(6))
            .saturating_add(1024)
    };
    // Step 4: where the asking scan's bound cannot fall among this page's candidates, the page takes no count of
    // the rows the surface serves of them, and reads them by id best first until `top` rows a scan counts are
    // served.
    if (matching.room).is_some_and(|room| candidates.len() as u64 <= room) {
        let mut place = vec![usize::MAX; candidates.len()];
        for (ranked, &at) in order.iter().enumerate() {
            place[at] = ranked;
        }
        let mut rows: Vec<(usize, (VisibleRow, Option<PageDecision>))> = Vec::new();
        let mut rest = &order[..];
        while rows.len() < top && !rest.is_empty() {
            let wanted = (top - rows.len()).max(MIN_BEST_BATCH).min(rest.len());
            let (batch, later) = rest.split_at(wanted);
            rest = later;
            let ids: Vec<String> = (batch.iter())
                .map(|&at| candidates[at].object_id.clone())
                .collect();
            let response = read_visible_page(
                store,
                project,
                surface,
                Some(requested),
                RowSelection::DomainObjects(&ids, &matching.domain_id),
                before,
                (ids.len(), MAX_READ_ROW_BYTES),
                true,
                Some(budget),
            )?;
            if response.truncated {
                return Ok(None);
            }
            for (row, decision) in Page::from(response).rows {
                let at = candidate_of(&row)?;
                match scan_counts(&row, &candidates[at]) {
                    None => return Ok(None),
                    Some(true) => rows.push((at, (row, decision))),
                    Some(false) => {}
                }
            }
        }
        rows.sort_by_key(|(at, _)| place[*at]);
        rows.truncate(top);
        let weight = (rows.iter()).fold(0u64, |sum, (at, _)| sum.saturating_add(weighs(*at)));
        if weight > MAX_READ_ROW_BYTES as u64 {
            return Ok(None);
        }
        let mut rows: PageRows = rows.into_iter().map(|(_, row)| row).collect();
        rows.sort_by(|(left, _), (right, _)| {
            (right.object.created_commit_seq)
                .cmp(&left.object.created_commit_seq)
                .then_with(|| left.object.object_id.cmp(&right.object.object_id))
        });
        return Ok(Some((rows, candidates.len(), false)));
    }
    let mut serves = vec![false; candidates.len()];
    let mut served = 0;
    for batch in candidates.chunks(COUNT_BATCH) {
        let ids: Vec<String> = (batch.iter())
            .map(|candidate| candidate.object_id.clone())
            .collect();
        let domain_id = &matching.domain_id;
        let rows = served_candidates(
            store, project, surface, requested, &ids, domain_id, before, budget,
        )?;
        for row in rows {
            let at = candidate_of(&row)?;
            let Some(counts) = scan_counts(&row, &candidates[at]) else {
                return Ok(None);
            };
            if counts && !serves[at] {
                serves[at] = true;
                served += 1;
            }
        }
    }
    let best: Vec<String> = (order.iter())
        .filter(|&&position| serves[position])
        .take(top)
        .map(|&position| candidates[position].object_id.clone())
        .collect();
    if best.is_empty() {
        return Ok(Some((Vec::new(), 0, true)));
    }
    let weight: u64 = (best.iter())
        .filter_map(|id| position.get(id.as_str()))
        .map(|&at| weighs(at))
        .fold(0, u64::saturating_add);
    if weight > MAX_READ_ROW_BYTES as u64 {
        return Ok(None);
    }
    // The rows come back in serving order, as a page holds them.
    let response = read_visible_page(
        store,
        project,
        surface,
        Some(requested),
        RowSelection::DomainObjects(&best, &matching.domain_id),
        before,
        (best.len(), MAX_READ_ROW_BYTES),
        true,
        Some(budget),
    )?;
    if response.truncated || response.rows.len() != best.len() {
        return Ok(None);
    }
    Ok(Some((Page::from(response).rows, served, true)))
}

/// Prototype (outside seat h75). Leaves in `rows`, the rows a matching page gathered in serving order, the best
/// `top` of the rows a scan counts among them ([`scan_counts`]), in the portable contract's reference order, still
/// in serving order, and answers the count of the rows a scan counts, where they are more than `top`; a page of no
/// more than `top` gathered rows keeps them all and answers their count. `None`, with the rows as they were, where
/// a row to rank has no known count of terms (its payload was too long to test, or did not decode), an object id
/// longer than a key of the contract, whose later bytes the gateway does not compare, or a commit that is no
/// recency, where [`scan_counts`] cannot tell of a row, and where the kept rows could pass the body's budget, each
/// counted at its stored payload, six times its other texts, which the encoder may escape, and 1 KiB of names.
fn rank_cut(
    rows: &mut PageRows,
    top: usize,
    listed: &HashMap<&str, &kernel::MatchingCandidate>,
    counts: &HashMap<&str, usize>,
) -> Option<usize> {
    if rows.len() <= top {
        return Some(rows.len());
    }
    let (kept, served) = {
        let mut counted = Vec::with_capacity(rows.len());
        for (row, _) in rows.iter() {
            let id = row.object.object_id.as_str();
            let candidate = listed.get(id)?;
            let matched = *counts.get(id)?;
            let recency = u64::try_from(row.object.created_commit_seq).ok()?;
            if id.len() > portable_contract::KEY_BYTES.1 {
                return None;
            }
            // A row no scan counts is no row of a ranked page: it ranks as a row of no term.
            let matched = if scan_counts(row, candidate)? {
                matched
            } else {
                0
            };
            counted.push(portable_contract::Counted {
                matched,
                recency,
                id: id.as_bytes(),
            });
        }
        let served = counted.iter().filter(|row| row.matched > 0).count();
        let mut kept = vec![false; rows.len()];
        let mut bytes: u64 = 0;
        for position in portable_contract::rank_counted(top, &counted) {
            kept[position] = true;
            let weight = listed
                .get(rows[position].0.object.object_id.as_str())
                .map_or(u64::MAX, |candidate| {
                    candidate
                        .payload_bytes
                        .saturating_add(candidate.text_bytes.saturating_mul(6))
                        .saturating_add(1024)
                });
            bytes = bytes.saturating_add(weight);
        }
        if bytes > MAX_READ_ROW_BYTES as u64 {
            return None;
        }
        (kept, served)
    };
    let mut kept = kept.into_iter();
    rows.retain(|_| kept.next().unwrap_or(false));
    Some(served)
}

/// The first rows after `before` in serving order, at most `max_rows`, of the decision objects of the domain that
/// the project's surface serves and whose text holds a term of the query, with the position a pager sends as
/// `before` for the next page where the page leaves rows unread.
///
/// The kernel walks the decisions after `before` under the project's scopes, newest commit first, and tests each
/// stored payload with the query's terms; a walk tests at most [`MAX_READ_ROWS`] decisions, the rows a plain page
/// holds, past which it tests only a first commit that alone holds more, goes on to no further commit once their
/// payloads pass [`MAX_WALK_BYTES`], and ends between two commits. The candidates it keeps are read by id through [`read_visible_page`], so
/// each row served passes every check a plain page's row passes, at the page's snapshot; a candidate of another
/// domain is left out there. The reads by id count the candidates' stored payload sizes as one read of them all
/// would, so the page ends where one such read would: at `max_rows` served rows, where the payload sizes pass the
/// budget with the page's first row kept, behind the walk's last commit where its bound ended it, or at the end of
/// the rows. The rows' ends are decided by served rows alone, so a candidate the surface does not serve shapes no
/// such end; the walk's cut counts each decision it tested, served or not.
/// The next position is the page's last row where a served row stands behind it, and the newest commit that holds
/// a decision the walk would test and did not, with an empty object id, where the walk's bound ended the page.
///
/// A read by id holds the kinds and the registry texts of its rows beside their payloads, so each takes candidates of
/// as much text as the budget leaves, or of [`MIN_CHUNK_TEXT_BYTES`], one at least, and none is read once the text of
/// a page of two rows or more passes the budget: the encoder cuts such a page. So a page holds the budget, one such
/// batch and one row at most.
fn matching_page(
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    as_of: Option<i64>,
    before: Option<ReadCursor>,
    matching: &Matching,
    budget: &EvalBudget,
) -> Result<(Page, Option<ReadCursor>, RankedCount), KernelError> {
    let requested = match as_of {
        Some(as_of) => as_of,
        None => store.snapshot_tip_within_budget(budget)?,
    };
    let largest_payload = crate::dispatch::MAX_WIRE_BODY_BYTES as u64;
    // The count of each payload the walk's test held, in the order it tested them: a payload that holds a term, and
    // one that does not decode, which is held so the read by id fails the page that serves it among its rows, as a
    // plain page's read fails.
    let mut tested: Vec<Option<usize>> = Vec::new();
    let walk = store.matching_decisions_within_budget(
        requested,
        before.as_ref().map(ReadCursor::position),
        project.scope_term(),
        project.scope(),
        Some(&project.scope_id()),
        kernel::WalkBounds {
            decisions: MAX_READ_ROWS,
            payload_bytes: MAX_WALK_BYTES,
            largest_payload,
        },
        &mut |payload| {
            let count = matching.count(payload);
            let held = count != Some(0);
            if held {
                tested.push(count);
            }
            held
        },
        budget,
    )?;
    // The walk lists its candidates in the order it tested them, and tests none whose payload is too long.
    let mut tested = tested.into_iter();
    let counts: HashMap<&str, usize> = walk
        .candidates
        .iter()
        .filter(|candidate| candidate.payload_bytes <= largest_payload)
        .filter_map(|candidate| Some((candidate.object_id.as_str(), tested.next()??)))
        .collect();
    let listed: HashMap<&str, &kernel::MatchingCandidate> = walk
        .candidates
        .iter()
        .map(|candidate| (candidate.object_id.as_str(), candidate))
        .collect();
    // Prototype, steps 2 and 3 (outside seat h75): a page asked for its best `top` rows ranks the walk's candidates
    // ahead of the reads by id, asks the serving view which of them a scan counts, and reads the best of those
    // alone. Its `ranked` is the count of the rows a scan counts.
    if let Some(top) = matching.top
        && let Some((rows, count, exact)) = best_rows(
            store,
            project,
            surface,
            requested,
            before.as_ref(),
            matching,
            top,
            (&walk.candidates, &counts),
            budget,
        )?
    {
        let next = walk.cut.map(|commit| ReadCursor {
            created_commit_seq: commit,
            object_id: String::new(),
        });
        let page = Page {
            known_as_of: requested,
            tip: walk.tip,
            rows,
            truncated: next.is_some(),
        };
        return Ok((page, next, Some((count, exact))));
    }
    let page_budget = MAX_READ_ROW_BYTES as u64;
    let mut rest = &walk.candidates[..];
    let mut rows: Vec<(VisibleRow, Option<PageDecision>)> = Vec::new();
    let mut payload_bytes: u64 = 0;
    let mut text_bytes: u64 = 0;
    let next = loop {
        if text_bytes > page_budget
            && let [_, .., (last, _)] = &rows[..]
        {
            break Some(ReadCursor::of(last));
        }
        if rest.is_empty() {
            break walk.cut.map(|commit| ReadCursor {
                created_commit_seq: commit,
                object_id: String::new(),
            });
        }
        // A page at its cap, or whose lone first row's payload passed the budget, reads on with no room, so it says
        // rows follow where a served row does.
        let room = if payload_bytes > page_budget {
            0
        } else {
            matching.max_rows - rows.len()
        };
        let batch_budget = (page_budget.saturating_sub(text_bytes)).max(MIN_CHUNK_TEXT_BYTES);
        let mut batch_bytes: u64 = 0;
        let fits = rest
            .iter()
            .take(room.max(MIN_CANDIDATE_BATCH))
            .take_while(|candidate| {
                batch_bytes += candidate.payload_bytes + candidate.text_bytes;
                batch_bytes <= batch_budget
            })
            .count();
        let (batch, later) = rest.split_at(fits.max(1));
        rest = later;
        let batch: Vec<String> = (batch.iter())
            .map(|candidate| candidate.object_id.clone())
            .collect();
        let budget_left = page_budget.saturating_sub(payload_bytes);
        let response = read_visible_page(
            store,
            project,
            surface,
            Some(requested),
            RowSelection::DomainObjects(&batch, &matching.domain_id),
            before.as_ref(),
            (room, usize::try_from(budget_left).unwrap_or(usize::MAX)),
            rows.is_empty(),
            Some(budget),
        )?;
        let cut = response.truncated;
        for (row, decision) in Page::from(response).rows {
            // A row served at another commit than its decision's would put the page's position out of the walk's.
            let candidate = listed
                .get(row.object.object_id.as_str())
                .filter(|candidate| candidate.created_commit_seq == row.object.created_commit_seq)
                .ok_or(KernelError::CorruptCanonicalRow)?;
            payload_bytes = payload_bytes.saturating_add(candidate.payload_bytes);
            text_bytes = text_bytes.saturating_add(candidate.payload_bytes + candidate.text_bytes);
            rows.push((row, decision));
        }
        if cut && let Some((row, _)) = rows.last() {
            break Some(ReadCursor::of(row));
        }
    };
    // Prototype (outside seat h75): a page asked for its best `top` rows holds those alone, and names the count of
    // the rows a scan counts among those it gathered.
    let ranked = matching
        .top
        .and_then(|top| rank_cut(&mut rows, top, &listed, &counts))
        .map(|count| (count, true));
    let page = Page {
        known_as_of: requested,
        tip: walk.tip,
        rows,
        truncated: next.is_some(),
    };
    Ok((page, next, ranked))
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

/// The project's visible decisions of one domain at `as_of` in serving order,
/// with the snapshot's `known_as_of` and `tip`. The rows carry no payload, so
/// a caller that judges each row before a cap applies walks them and loads
/// the payloads of one bounded page at a time.
pub(crate) fn domain_decisions_in_serving_order(
    store: &KernelStore,
    project: &ProjectBinding,
    surface: Surface,
    as_of: i64,
    domain_id: &str,
) -> Result<(i64, i64, Vec<VisibleRow>), KernelError> {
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
    Ok((
        visible.known_as_of,
        visible.tip,
        rows.into_iter().map(|entry| entry.0).collect(),
    ))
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
        store, project, surface, as_of, selection, None, caps, false, None,
    )
}

/// The selected rows of the project's surface under the given row and payload-byte caps, applied to rows after `before` in serving
/// order when `before` is set. With `keeps_first_row`, the cut by payload bytes keeps the first row whatever it weighs, as a page of
/// `kernel.read` does; at that route's caps no payload the commit writes today passes the budget alone (two texts of 512 KiB,
/// each escaped at most six bytes to one, store about 6 MiB), so the rule guards a store whose bounds grow. With a `budget`, each wait for a pooled reader ends at its deadline or interrupt, and a read by ids ends
/// there inside its statement, as do the decision payload-size and decision reads, which run on the limited reader.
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
) -> Result<ReadResponse, KernelError> {
    let requested = match (as_of, budget) {
        (Some(as_of), _) => as_of,
        (None, Some(budget)) => store.snapshot_tip_within_budget(budget)?,
        (None, None) => store.tip()?,
    };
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
    let visible = match (selection, budget) {
        (RowSelection::Objects(ids) | RowSelection::DomainObjects(ids, _), Some(budget)) => store
            .visible_as_of_in_scope_within_budget(
            surface,
            requested,
            Some(ids),
            Some(scope),
            budget,
        )?,
        (RowSelection::Objects(ids) | RowSelection::DomainObjects(ids, _), None) => {
            store.visible_as_of_in_scope(surface, requested, Some(ids), Some(scope))?
        }
        (RowSelection::DomainDecisions(domain_id), Some(budget)) => store
            .visible_domain_decisions_as_of_in_scope_within_budget(
                surface,
                requested,
                domain_id,
                Some(scope),
                budget,
            )?,
        (RowSelection::DomainDecisions(domain_id), None) => store
            .visible_domain_decisions_as_of_in_scope(surface, requested, domain_id, Some(scope))?,
    };
    // `ScopeFilter` judges scope-term operators the kernel query keeps for the caller, so the row bound cannot be a SQL `LIMIT`; it applies here, after the filter.
    let mut newest = NewestRows::new(max_rows);
    for row in visible.rows {
        if selection.keeps(&row)
            && before.is_none_or(|cursor| cursor.position().precedes(&row.object))
            && filter.matches(row.scope_id.as_deref(), &mut terms)?
        {
            newest.push(row);
        }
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
        // before the payload is read; every row behind a kept heavy first row is cut, whatever its kind.
        let size = match row.object.object_kind.as_str() {
            "decision" => *payload_sizes.get(&row.object.object_id).unwrap_or(&0),
            _ => 0,
        };
        cumulative_payload_bytes = cumulative_payload_bytes.saturating_add(size);
        if cumulative_payload_bytes > max_row_bytes as u64 && (index > 0 || !keeps_first_row) {
            cutoff = index;
            break;
        }
        if size > crate::dispatch::MAX_WIRE_BODY_BYTES as u64 {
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
    })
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
    match decision {
        Some(decision) => {
            body.extend_from_slice(b"{\"decision_kind\":");
            push_json_string(body, &decision.decision_kind);
            body.extend_from_slice(b",\"payload\":{\"rationale\":");
            body.extend_from_slice(decision.rationale_json());
            body.extend_from_slice(b",\"summary\":");
            body.extend_from_slice(decision.summary_json());
            body.extend_from_slice(b"}}");
        }
        None => body.extend_from_slice(b"null"),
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
fn encode_page(page: &Page, gated: bool) -> Result<Vec<u8>, serde_json::Error> {
    encode(page, Pager::Plain { gated })
}

/// What a page's body carries beside its rows.
enum Pager<'a> {
    /// A plain page, judged by the serving policy or not.
    Plain { gated: bool },
    /// A matching page, with the position its pager sends as `before` where the page leaves rows unread; where the
    /// byte budget cuts the page's rows, `next` is the last row the body holds. `ranked` is a ranked page's count
    /// and whether it is the count of the rows a scan counts (`ranked` on the wire) or of the walk's candidates
    /// (`ranked_at_most`): prototype, outside seat h75.
    Matching {
        next: Option<ServingPosition<'a>>,
        ranked: RankedCount,
    },
}

/// The body of [`encode_page`], with the member `next` behind `known_as_of` where a matching page leaves rows out.
fn encode(page: &Page, pager: Pager<'_>) -> Result<Vec<u8>, serde_json::Error> {
    // A typical memory row encodes to about 1 KiB; the envelope is under 200 bytes.
    let capacity = MAX_READ_ROW_BYTES.min(page.rows.len().saturating_mul(1024));
    let matching = matches!(pager, Pager::Matching { .. });
    let mut body = Vec::with_capacity(if matching { 256 } else { capacity + 256 });
    body.extend_from_slice(b"{\"gated\":");
    serde_json::to_writer(&mut body, &matches!(pager, Pager::Plain { gated: true }))?;
    body.extend_from_slice(b",\"known_as_of\":");
    serde_json::to_writer(&mut body, &page.known_as_of)?;
    let truncated = match pager {
        Pager::Plain { .. } => {
            body.extend_from_slice(b",\"rows\":[");
            let (_, cut) = write_rows(&mut body, page);
            page.truncated || cut
        }
        Pager::Matching { next, ranked } => {
            // The rows are written apart, since `next` stands before them and the byte budget can decide it.
            let mut rows = Vec::with_capacity(capacity);
            let (served, cut) = write_rows(&mut rows, page);
            // A ranked page's rows are no prefix of the rows it gathered, so the budget's cut of them would name
            // a wrong position to read on from: `rank_cut` keeps such a page under the budget, and one that
            // passes it all the same fails. A page that left no row out is a plain page there, with no `ranked`.
            let ranked = match ranked {
                Some((gathered, _)) if cut && gathered > page.rows.len() => {
                    return Err(<serde_json::Error as serde::ser::Error>::custom(
                        "a ranked page passed the body's budget",
                    ));
                }
                ranked => ranked.filter(|_| !cut),
            };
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
            if let Some((gathered, exact)) = ranked {
                let member: &[u8] = if exact {
                    b",\"ranked\":"
                } else {
                    b",\"ranked_at_most\":"
                };
                body.extend_from_slice(member);
                write_int(&mut body, i64::try_from(gathered).unwrap_or(i64::MAX));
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

/// Writes into `body` the longest prefix of the page's rows whose encoding, from where `body` ends now, fits
/// [`MAX_READ_ROW_BYTES`], or the page's first row whatever its encoding weighs, and answers how many rows it
/// wrote and whether it left rows out.
fn write_rows(body: &mut Vec<u8>, page: &Page) -> (usize, bool) {
    let rows_start = body.len();
    for (served, (row, decision)) in page.rows.iter().enumerate() {
        let row_start = body.len();
        if row_start > rows_start {
            // A kept first row past the budget leaves no room for a second.
            if row_start - rows_start + 1 > MAX_READ_ROW_BYTES {
                return (served, true);
            }
            body.push(b',');
        }
        write_row(body, row, decision.as_ref(), page.known_as_of);
        // The `+ 1` charges each row's array separator or bracket byte against the budget. The first row stays, so
        // every row the kernel admits is served by a page of its own.
        if body.len() - rows_start + 1 > MAX_READ_ROW_BYTES && row_start > rows_start {
            body.truncate(row_start);
            return (served, true);
        }
    }
    (page.rows.len(), false)
}

impl HandlerCore {
    pub(crate) async fn handle_kernel_read(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let (scope, parsed) =
            match self.kernel_request::<ReadRequest>(entry.route, request, OPERATION) {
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
        let Ok(surface) = Surface::try_from(parsed.surface.as_str()) else {
            return state_only(KernelOutcome::invalid(InvalidReason::InvalidInput));
        };
        let mut as_of = parsed.as_of;
        // The read is judged by the consumers whose output a search serves.
        let gate = parsed
            .gated
            .then(|| (parsed.clock_ms(), self.kernel.unserved_consumers()));
        let store = scope.store;
        let project = scope.project;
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
                    )
                    .map(|response| encode_page(&Page::from(response), gated))
                }
                (None, Some(matching)) => matching_page(
                    &store, &project, surface, as_of, before, matching, budget,
                )
                .map(|(page, next, ranked)| {
                    let next = next.as_ref().map(ReadCursor::position);
                    encode(&page, Pager::Matching { next, ranked })
                }),
                (None, None) => newest_page(&store, &project, surface, as_of, before, budget)
                    .map(|page| encode_page(&page, gated)),
            };
            match body {
                // The body's bytes are fixed here, so the transport writes them into the frame at publication.
                Ok(Ok(body)) => PreparedOutcome::Response(PreparedOutput::cached_bytes(body)),
                Ok(Err(error)) => PreparedOutcome::Error {
                    code: "encode_failed".to_owned(),
                    message: PreparedOutputError::Serialize(error).to_string(),
                },
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}

#[cfg(test)]
mod tests {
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
            created_commit_seq: 3,
            sensitivity: Sensitivity::Normal,
        }
    }

    fn content(decision: &DecisionRow) -> PageDecision {
        PageDecision::from_row(decision.clone())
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
        PageDecision::from_stored(DecisionContent {
            decision_kind: decision.decision_kind.clone(),
            stored_payload: serde_json::to_vec(&decision.payload).unwrap(),
        })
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
            PageDecision::from_stored(DecisionContent {
                decision_kind: "fact".to_string(),
                stored_payload: stored_payload.to_vec(),
            })
            .is_none()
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

    /// The rows a matching page holds ahead of its encoding stay within the byte budget, one batch and one row,
    /// where their payloads are short and another text of theirs is long: 40 memories of a 500,000-byte kind of
    /// two-byte characters, 40 of a 500,000-byte domain, and 1,500 of an 8,000-byte lineage. The pages, each read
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
        for (count, per_commit, kind, domain, lineage) in [
            (40, 1, kind.as_str(), MEMORY_DOMAIN, "lineage"),
            (40, 1, "PROJECT_RULES", domain.as_str(), "lineage"),
            (1_500, 250, "PROJECT_RULES", MEMORY_DOMAIN, lineage.as_str()),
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
            let matching = Matching {
                terms: portable_contract::TermMatcher::new("needle"),
                domain_id: domain.to_owned(),
                max_rows: MAX_READ_ROWS,
                top: None,
                room: None,
            };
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
                let ranked = None;
                let body = encode(&page, Pager::Matching { next, ranked }).unwrap();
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
}
