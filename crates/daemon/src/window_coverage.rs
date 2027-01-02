//! The per-session coverage authority of the transform window (spec C5, D2, D7, D10, D11): what
//! a declared anchor means against one store snapshot, the ordinals the window's messages
//! receive from the effective anchor, and the anchor pages `transform.boundary` answers.
//! Nothing here writes; the transform commit persists what the pass does with a resolution.
//!
//! A row covers by the numbers of its messages, and an edit of the host array moves the messages under
//! them. So a window that shows messages ahead of the rendered row's end, one with no declared anchor or
//! with an older one, is asked whether the row still stands there: its end message under its own number,
//! and ahead of it no message that the session has never held, since no run has read such a one. The
//! numbers begin at continuation base + 1 with no declared anchor, and at the declared row's end
//! otherwise. The store finds the newest row that stands by those numbers through the end-message index
//! (the spec's C3 inventory row; C12 forbids another index). A row that does not stand goes in the pass
//! that sees it, so no stored row is one that a window has disproved.
//!
//! What this cannot see: messages ahead of a window that starts at the rendered row, and a message that
//! the session has held and that took the place of a covered one, so that the numbers are right.

use memory_store::{
    CoverageSnapshot, HistorySegmentEdge, MemoryStore, MemoryStoreError, WindowMid,
};
use serde_json::{Value, json};

use crate::wire::split_block_id;

/// Anchors per `transform.boundary` page.
pub const BOUNDARY_PAGE_LIMIT: usize = 4_096;

/// The largest integer JavaScript represents exactly, `2^53 - 1`.
pub(crate) const MAX_SAFE_INTEGER: i64 = (1 << 53) - 1;

/// One submitted window message, in submitted order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowMessage<'a> {
    pub mid: &'a str,
    pub synthetic: bool,
    /// Whether the message has a block that the model sees; see [`WindowMid::has_block`].
    pub has_block: bool,
}

/// The request's non-null `boundary`: the history segment whose end message the window starts at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeclaredAnchor<'a> {
    pub mid: &'a str,
    pub sequence: i64,
}

/// What a declared anchor means (D10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resolution {
    /// The declared row is the rendered boundary.
    Normal,
    /// The rendered row stands in the window; the first `cut` submitted messages are sliced off before
    /// processing.
    StaleSlice { cut: usize },
    /// The rendered row does not stand in the window. The rows behind `keep_through_seq`, the newest one
    /// that does, are removed by the pass that sees this, which then resolves anew. With none, the
    /// session's coverage is reset.
    Revert { keep_through_seq: Option<i64> },
    /// The declared pair is none that `transform.boundary` would list.
    Unknown,
    /// No boundary declared and no coverage held.
    FirstPass,
}

impl Resolution {
    /// The number of submitted messages sliced off before processing.
    pub fn cut(&self) -> usize {
        match self {
            Resolution::StaleSlice { cut } => *cut,
            _ => 0,
        }
    }
}

/// A resolution with its effective anchor and the ordinals of the processed window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub resolution: Resolution,
    /// The row that the request declares, where it stands at or below the rendered row: the rendered row itself or
    /// an older one that the window is cut behind. `None` where the request declares none, and for a revert.
    pub declared: Option<HistorySegmentEdge>,
    /// The row whose end message heads the processed window, if any; for a revert, the row that stays.
    pub anchor: Option<HistorySegmentEdge>,
    /// One ordinal per message of the submitted window after the cut; empty for `Unknown`.
    pub ordinals: Vec<u64>,
    /// Whether a revert goes by nothing but what the window lacks: the rendered row's number lies behind
    /// the window's last one, its end message is not in the window under another number, and no message in
    /// it speaks against that row. A window that a suffix follows proves nothing then.
    pub leaves_open: bool,
}

impl Resolved {
    /// The number of submitted messages sliced off before processing.
    pub fn cut(&self) -> usize {
        self.resolution.cut()
    }
}

/// Reads the snapshot [`resolve`] needs for `window`, in one read transaction.
pub fn read_snapshot(
    store: &MemoryStore,
    session_id: &str,
    declared: Option<DeclaredAnchor<'_>>,
    window: &[WindowMessage<'_>],
) -> Result<CoverageSnapshot, MemoryStoreError> {
    let live: Vec<WindowMid<'_>> = window
        .iter()
        .filter(|message| !message.synthetic)
        .map(|message| WindowMid {
            mid: message.mid,
            has_block: message.has_block,
        })
        .collect();
    store.coverage_snapshot(session_id, declared.map(|anchor| anchor.sequence), &live)
}

/// Resolves `declared` against `snapshot` and the original submitted `window`. An error is an
/// `invalid_params` answer: a window that does not start at the declared mid. A stored anchor with a
/// negative end ordinal is an error too; it names corrupt storage, not the request. A pair that
/// `transform.boundary` would not list now is `Unknown`, so the plugin rediscovers: its sequence names
/// no row, or one that ends on another message since a removal, or one that is not rendered. A revert
/// truncate that committed before its fold leaves the newest surviving row rendered (see
/// [`CoverageSnapshot::rendered`]), so the retry or the next pass resolves against it and its HARD
/// folds from it (spec D10).
///
/// The rendered row stands where its end message is in the window under the row's own number and no
/// message that the session has never held is ahead of it. With a declared row it may also stand ahead
/// of its number: a covered message that left hides nothing. Where it does not stand, the newest older
/// row that does is kept, and the rows behind it go.
pub fn resolve(
    snapshot: &CoverageSnapshot,
    declared: Option<DeclaredAnchor<'_>>,
    window: &[WindowMessage<'_>],
) -> Result<Resolved, String> {
    let (rendered, declared_row) = match declared {
        Some(declared) => {
            if window.first().map(|message| message.mid) != Some(declared.mid) {
                return Err(format!(
                    "the window does not start at the declared boundary {:?}",
                    declared.mid
                ));
            }
            let row = snapshot.declared.as_ref().filter(|row| {
                split_block_id(&row.end_message_id).map(|(mid, _)| mid) == Some(declared.mid)
            });
            match (&snapshot.rendered, row) {
                (Some(rendered), Some(row)) if row.sequence <= rendered.sequence => {
                    (rendered, Some(row))
                }
                _ => {
                    return Ok(Resolved {
                        resolution: Resolution::Unknown,
                        declared: None,
                        anchor: None,
                        ordinals: Vec::new(),
                        leaves_open: false,
                    });
                }
            }
        }
        None => match &snapshot.rendered {
            Some(rendered) => (rendered, None),
            None => {
                return Ok(Resolved {
                    resolution: Resolution::FirstPass,
                    declared: None,
                    anchor: None,
                    ordinals: assign_ordinals(window, None, snapshot.continuation_base),
                    leaves_open: false,
                });
            }
        },
    };
    let anchored_at = |resolution: Resolution| {
        Ok(Resolved {
            resolution,
            declared: declared_row.cloned(),
            anchor: Some(rendered.clone()),
            ordinals: assign_ordinals(
                &window[resolution.cut()..],
                Some(end_ordinal(rendered)?),
                None,
            ),
            leaves_open: false,
        })
    };
    if declared_row.is_some_and(|row| row.sequence == rendered.sequence) {
        return anchored_at(Resolution::Normal);
    }

    let ordinals = match declared_row {
        Some(row) => assign_ordinals(window, Some(end_ordinal(row)?), None),
        None => assign_ordinals(window, None, snapshot.continuation_base),
    };
    let rendered_end = end_ordinal(rendered)?;
    let submitted_at = |numbered| {
        window
            .iter()
            .enumerate()
            .filter(|(_, message)| !message.synthetic)
            .nth(numbered)
            .map_or(window.len(), |(at, _)| at)
    };
    // The first missing identity, if any, and the first visible gap are numbered slots.
    let known_end = submitted_at(snapshot.known_messages);
    let rendered_mid = split_block_id(&rendered.end_message_id).map(|(mid, _)| mid);
    let is_rendered_end =
        |message: &WindowMessage<'_>| !message.synthetic && Some(message.mid) == rendered_mid;
    // The segment itself proves its own end, but cannot prove a missing member before it.
    let candidate_end = known_end.saturating_add(1).min(
        snapshot
            .first_visible_gap
            .map_or(window.len(), submitted_at),
    );
    let cut = window[..candidate_end]
        .iter()
        .position(is_rendered_end)
        .filter(|&at| match declared_row {
            Some(_) => ordinals[at] <= rendered_end,
            None => ordinals[at] == rendered_end,
        });
    if let Some(cut) = cut {
        return anchored_at(Resolution::StaleSlice { cut });
    }
    let last_number = window
        .iter()
        .zip(&ordinals)
        .filter(|(message, _)| !message.synthetic)
        .map(|(_, &ordinal)| ordinal)
        .next_back();
    let kept = snapshot.newest_standing.as_ref();
    Ok(Resolved {
        declared: None,
        resolution: Resolution::Revert {
            keep_through_seq: kept.map(|row| row.sequence),
        },
        anchor: kept.cloned(),
        ordinals: match kept {
            Some(_) => ordinals,
            // The reset clears the continuation base with the rest of the coverage.
            None => assign_ordinals(window, None, None),
        },
        leaves_open: known_end == window.len()
            && snapshot.first_visible_gap.is_none()
            && last_number.is_none_or(|last| last < rendered_end)
            && !window.iter().any(is_rendered_end),
    })
}

/// The number of the message that `row` ends on.
fn end_ordinal(row: &HistorySegmentEdge) -> Result<u64, String> {
    u64::try_from(row.end_message).map_err(|_| {
        format!(
            "history segment {} has a negative end ordinal {}",
            row.sequence, row.end_message
        )
    })
}

/// Ordinals for a processed window (D11). A non-synthetic message counts one up from the
/// head: the anchored head receives `anchor_ordinal`, and with no anchor the first
/// non-synthetic message is `continuation_base + 1` (or 1). Synthetic messages follow the
/// rule plugin-assigned ordinals applied to unresolved synthetic messages, case for case: one with a non-synthetic
/// message after it borrows the ordinal of the message before it, or, with none before it,
/// 0 (the anchor's ordinal in an anchored window); the trailing run after the last
/// non-synthetic message continues dense numbering from the message before it.
pub fn assign_ordinals(
    window: &[WindowMessage<'_>],
    anchor_ordinal: Option<u64>,
    continuation_base: Option<u64>,
) -> Vec<u64> {
    let first = anchor_ordinal.unwrap_or(continuation_base.unwrap_or(0) + 1);
    let last_live = window.iter().rposition(|message| !message.synthetic);
    let mut next_live = first;
    let mut prior: Option<u64> = None;
    let mut ordinals = Vec::with_capacity(window.len());
    for (index, message) in window.iter().enumerate() {
        let ordinal = if !message.synthetic {
            let ordinal = next_live;
            next_live += 1;
            ordinal
        } else if last_live.is_some_and(|last| index < last) {
            prior.unwrap_or(anchor_ordinal.unwrap_or(0))
        } else {
            prior.map_or(first, |prior| prior + 1)
        };
        prior = Some(ordinal);
        ordinals.push(ordinal);
    }
    ordinals
}

/// The session of a body of `method` and the one member of its own, beside the envelope's `method`, `kind` and
/// `project_root`. A body with another field, or without a non-blank `session_id`, is refused.
fn session_and_member<'a>(
    request: &'a Value,
    method: &str,
    member: &str,
) -> Result<(&'a str, Option<&'a Value>), String> {
    let Some(fields) = request.as_object() else {
        return Err(format!("{method} requires an object body"));
    };
    let is_of_the_envelope =
        |key: &str| matches!(key, "method" | "kind" | "session_id" | "project_root");
    if let Some(key) = (fields.keys()).find(|key| !is_of_the_envelope(key) && *key != member) {
        return Err(format!("{method} does not accept {key:?}"));
    }
    let session_id = fields.get("session_id").and_then(Value::as_str);
    let Some(session_id) = session_id.filter(|session| !session.trim().is_empty()) else {
        return Err(format!("{method} requires a non-blank session_id"));
    };
    Ok((session_id, fields.get(member)))
}

fn safe_integer(value: &Value) -> Option<i64> {
    let is_safe = |number: &i64| (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(number);
    value.as_i64().filter(is_safe)
}

/// Validates a `transform.boundary` body: a non-blank `session_id`, an optional
/// `before_sequence` that is a JavaScript safe integer, and nothing else beyond the envelope's
/// `method`, `kind`, and `project_root`. Returns the session and the cursor.
pub fn parse_boundary_request(request: &Value) -> Result<(&str, Option<i64>), String> {
    let (session_id, before) =
        session_and_member(request, "transform.boundary", "before_sequence")?;
    let before_sequence = match before {
        None => None,
        Some(value) => {
            Some(safe_integer(value).ok_or("before_sequence must be a JavaScript safe integer")?)
        }
    };
    Ok((session_id, before_sequence))
}

/// Validates a `transform.applied` body: a non-blank `session_id`, a `boundary` that has the form of an anchor and
/// no other member (a `mid` that is not empty and holds no `#`, a `sequence` that is a JavaScript safe integer), and
/// nothing else beyond the envelope's `method`, `kind`, and `project_root`. Returns the session and the pair.
pub fn parse_applied_request(request: &Value) -> Result<(&str, &str, i64), String> {
    let (session_id, boundary) = session_and_member(request, "transform.applied", "boundary")?;
    let pair = boundary.and_then(Value::as_object);
    let pair = pair.filter(|pair| pair.len() == 2);
    let mid = pair.and_then(|pair| pair.get("mid")?.as_str());
    let mid = mid.filter(|mid| !mid.is_empty() && !mid.contains('#'));
    let sequence = pair.and_then(|pair| safe_integer(pair.get("sequence")?));
    match (mid, sequence) {
        (Some(mid), Some(sequence)) => Ok((session_id, mid, sequence)),
        _ => Err("transform.applied requires a boundary of a mid and a sequence".to_string()),
    }
}

/// One `transform.boundary` page: anchors at or below the rendered boundary and below
/// `before_sequence`, newest first. A row whose end block names no message is not an anchor
/// and is left out, as is a row whose sequence has a magnitude above `2^53 - 1`, so every listed
/// sequence is a safe integer. An anchor of a segment that is not in use says so by its member
/// `in_use`, which is `false` there and absent otherwise.
pub fn boundary_page(
    store: &MemoryStore,
    session_id: &str,
    before_sequence: Option<i64>,
) -> Result<Value, MemoryStoreError> {
    let (rows, in_use) = store.coverage_anchor_page(
        session_id,
        -MAX_SAFE_INTEGER..=before_sequence.map_or(MAX_SAFE_INTEGER, |before| before - 1),
        BOUNDARY_PAGE_LIMIT,
    )?;
    let anchors: Vec<Value> = rows
        .iter()
        .filter_map(|(sequence, end_id)| {
            let (mid, _) = split_block_id(end_id)?;
            let mut anchor = json!({ "mid": mid, "sequence": sequence });
            if *sequence > in_use {
                anchor["in_use"] = json!(false);
            }
            Some(anchor)
        })
        .collect();
    Ok(json!({ "anchors": anchors }))
}

#[cfg(test)]
pub(crate) mod tests;
