use std::collections::BTreeSet;
use std::ops::Add;

use memory_store::{
    HistoryArchiveRequest, HistorySummarizerDurableState, HistorySummarizerPhase,
    HistorySummarizerPublishError, LoadedState, MemoryStore, MemoryStoreError,
};

use crate::boundary::completed_tool_arc_crosses_boundary;
use crate::history_summarizer::{
    HistorySummarizerStateError, active_backoff_until, completion_wait_budget, settle_reservation,
};
use crate::history_summarizer_chunk::tool_arcs;
use crate::window_coverage::Resolution;
use crate::wire::{FlatBlock, FlatProjection};

pub const WINDOW_CAP_BLOCKS: usize = 800;
pub const WINDOW_CAP_BYTES: usize = 32 * 1024 * 1024;
pub const HALF_CAP_BLOCKS: usize = WINDOW_CAP_BLOCKS / 2;
pub const HALF_CAP_BYTES: usize = WINDOW_CAP_BYTES / 2;
const HALF_CAP: WindowSize = WindowSize {
    blocks: HALF_CAP_BLOCKS,
    bytes: HALF_CAP_BYTES,
};
/// A cold first pass keeps the newest quarter of the cap and folds the span before it.
const COLD_IMPORT_KEEP: WindowSize = WindowSize {
    blocks: HALF_CAP_BLOCKS / 2,
    bytes: HALF_CAP_BYTES / 2,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WindowSize {
    pub blocks: usize,
    pub bytes: usize,
}

impl Add for WindowSize {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            blocks: self.blocks + other.blocks,
            bytes: self.bytes + other.bytes,
        }
    }
}

impl WindowSize {
    /// A segment summarizes messages through `covered_end`, so the window starts after that
    /// boundary.
    pub fn after(projection: &FlatProjection, covered_end: Option<u64>) -> Self {
        projection
            .blocks
            .iter()
            .filter(|block| {
                !block.synthetic() && covered_end.is_none_or(|end| block.ordinal() > end)
            })
            .fold(Self::default(), |size, block| size + Self::block(block))
    }

    fn block(block: &FlatBlock) -> Self {
        Self {
            blocks: 1,
            bytes: block.bytes().len(),
        }
    }

    pub fn at_cap(self) -> bool {
        self.blocks >= WINDOW_CAP_BLOCKS || self.bytes >= WINDOW_CAP_BYTES
    }

    pub fn at_half_cap(self) -> bool {
        self.blocks >= HALF_CAP_BLOCKS || self.bytes >= HALF_CAP_BYTES
    }

    fn within(self, limit: WindowSize) -> bool {
        self.blocks <= limit.blocks && self.bytes <= limit.bytes
    }
}

struct WindowMessage<'a> {
    ordinal: u64,
    size: WindowSize,
    mid: &'a str,
    last_block_id: &'a str,
    is_host_summary: bool,
}

fn window_messages(projection: &FlatProjection) -> Vec<WindowMessage<'_>> {
    let mut messages: Vec<WindowMessage<'_>> = Vec::new();
    for block in projection.blocks.iter().filter(|block| !block.synthetic()) {
        match messages.last_mut() {
            Some(message) if message.ordinal == block.ordinal() => {
                message.size = message.size + WindowSize::block(block);
                message.last_block_id = block.id();
            }
            _ => messages.push(WindowMessage {
                ordinal: block.ordinal(),
                size: WindowSize::block(block),
                mid: &block.mid,
                last_block_id: block.id(),
                is_host_summary: block.is_host_summary(),
            }),
        }
    }
    messages
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveCut {
    pub start: u64,
    pub end: u64,
    pub start_message_id: String,
    pub end_message_id: String,
}

/// The window's messages whose block identities the store holds: a cut ends on one of them.
pub fn persisted_mids(
    store: &MemoryStore,
    session_id: &str,
    projection: &FlatProjection,
) -> Result<BTreeSet<String>, MemoryStoreError> {
    let mids: Vec<&str> = projection
        .identity_by_mid
        .keys()
        .map(String::as_str)
        .collect();
    Ok(store
        .load_block_identities(session_id, &mids)?
        .into_keys()
        .collect())
}

/// The archive over the messages after `covered_end`. It ends on the message before the newest
/// suffix that fits within half the cap, since the HARD that folds it serves only the messages
/// after its end. An unpersisted message, a host summary message, or a tool arc it would split
/// moves the end later, or earlier when no later edge exists, so a live tool call keeps its arc
/// served whole. A tool call at or after the half-cap edge with no result yet is live; an older
/// one is abandoned.
pub fn archive_cut(
    projection: &FlatProjection,
    covered_end: Option<u64>,
    persisted: impl Fn(&str) -> bool,
) -> Option<ArchiveCut> {
    cut_keeping(projection, covered_end, false, persisted, HALF_CAP)
}

/// [`archive_cut`] of a window whose last message may end the run: more messages of the session stand behind it, and
/// the next window begins on it once the run is published. It ends one only where no earlier message can.
pub fn archive_cut_through_last(
    projection: &FlatProjection,
    covered_end: Option<u64>,
    persisted: impl Fn(&str) -> bool,
) -> Option<ArchiveCut> {
    cut_keeping(projection, covered_end, true, persisted, HALF_CAP)
}

/// Whether a window begins behind the newest summary of its session, which ends on message `newest_end`: there is none
/// yet, or the request named that one, with `named_end`, as its boundary. A run can have been published while the
/// request was on its way, and the next window begins behind that one, wherever this one ends.
pub fn begins_behind_newest(
    resolution: Resolution,
    named_end: Option<i64>,
    newest_end: Option<u64>,
) -> bool {
    newest_end.is_none_or(|newest| {
        resolution == Resolution::Normal
            && named_end.is_some_and(|named| u64::try_from(named) == Ok(newest))
    })
}

/// The cut a cold first pass folds through: the edge before its newest quarter of the cap,
/// moved by the same rules as [`archive_cut`].
pub fn cold_import_cut(
    projection: &FlatProjection,
    suffix_follows: bool,
    persisted: impl Fn(&str) -> bool,
) -> Option<ArchiveCut> {
    cut_keeping(
        projection,
        None,
        suffix_follows,
        persisted,
        COLD_IMPORT_KEEP,
    )
}

/// The cut that keeps the newest messages within `keep`, and the newest one always. Where a suffix
/// follows, the last message of the window is not the newest one of the session: the cut ends on it
/// where no earlier message can end one, or that window would never move on. Such a window can fit
/// within `keep` too, as the consumer counts by itself, and the cut leaves its last message alone then.
fn cut_keeping(
    projection: &FlatProjection,
    covered_end: Option<u64>,
    suffix_follows: bool,
    persisted: impl Fn(&str) -> bool,
    keep: WindowSize,
) -> Option<ArchiveCut> {
    let messages = window_messages(projection);
    let newest = messages.len().checked_sub(1)?;
    let first = messages
        .iter()
        .position(|message| covered_end.is_none_or(|end| message.ordinal > end))?;
    let mut kept = messages[newest].size;
    let mut kept_from = newest;
    while kept_from > 0 && (kept + messages[kept_from - 1].size).within(keep) {
        kept_from -= 1;
        kept = kept + messages[kept_from].size;
    }
    // The edge ahead of what is kept, where a message stands ahead of it.
    let edge = kept_from.checked_sub(1).filter(|edge| *edge >= first);
    if edge.is_none() && !suffix_follows {
        return None;
    }
    let blocks: Vec<FlatBlock> = projection
        .blocks
        .iter()
        .filter(|block| !block.synthetic())
        .cloned()
        .collect();
    let arcs = tool_arcs(&blocks);
    let live_open_from = messages[edge.unwrap_or(first)].ordinal;
    let valid = |index: usize| {
        let ordinal = messages[index].ordinal;
        !messages[index].is_host_summary
            && persisted(messages[index].mid)
            && !arcs
                .completed
                .iter()
                .any(|arc| completed_tool_arc_crosses_boundary(arc.start, arc.end, ordinal + 1))
            && !arcs
                .open_invocations
                .iter()
                .any(|invocation| *invocation >= live_open_from && *invocation <= ordinal)
    };
    let from = edge.unwrap_or(newest);
    let cut = (from..newest)
        .find(|index| valid(*index))
        .or_else(|| (first..from).rev().find(|index| valid(*index)))
        .or_else(|| (suffix_follows && valid(newest)).then_some(newest))?;
    Some(ArchiveCut {
        start: messages[first].ordinal,
        end: messages[cut].ordinal,
        start_message_id: messages[first].last_block_id.to_string(),
        end_message_id: messages[cut].last_block_id.to_string(),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveCause {
    InFlightFiring { firing_seq: u64 },
    IdleBackoff,
}

/// Why a window at the cap is archived: the run in flight is past its budget, or a cooldown still runs. Read `now_ms` after loading `summarizer`, as the cooldown's read asks.
pub fn archive_cause(
    summarizer: &HistorySummarizerDurableState,
    now_ms: i64,
) -> Option<ArchiveCause> {
    let in_backoff = active_backoff_until(summarizer, now_ms).is_some();
    if summarizer.state == HistorySummarizerPhase::Idle {
        return in_backoff.then_some(ArchiveCause::IdleBackoff);
    }
    let budget_ms = i64::try_from(completion_wait_budget().as_millis()).unwrap_or(i64::MAX);
    let past_deadline = summarizer
        .fired_at_ms
        .is_some_and(|fired_at_ms| now_ms >= fired_at_ms.saturating_add(budget_ms));
    (past_deadline || in_backoff).then_some(ArchiveCause::InFlightFiring {
        firing_seq: summarizer.firing_seq,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archived {
    pub sequence: i64,
    pub cut: ArchiveCut,
    pub cause: ArchiveCause,
}

/// Archives the older span of a window at the cap where [`archive_cause`] names a cause. Read `now_ms` after loading `loaded`: the one value judges the cooldown and the run's budget, dates the archive's rows, and settles the reservation of a run it ends.
pub fn archive_window(
    store: &MemoryStore,
    loaded: &LoadedState,
    session_id: &str,
    project_path: &str,
    projection: &FlatProjection,
    now_ms: i64,
) -> Result<Option<Archived>, HistorySummarizerStateError> {
    let Some(cause) = archive_cause(&loaded.meta.history_summarizer, now_ms) else {
        return Ok(None);
    };
    let snapshot = store.load_history_summarizer_assembly_snapshot(session_id, 1)?;
    let covered_end = snapshot
        .max_end_message
        .and_then(|end| u64::try_from(end).ok())
        .filter(|end| *end > 0);
    if !WindowSize::after(projection, covered_end).at_cap() {
        return Ok(None);
    }
    let durable = persisted_mids(store, session_id, projection)?;
    let Some(cut) = archive_cut(projection, covered_end, |mid| durable.contains(mid)) else {
        return Ok(None);
    };
    let published = store.publish_history_archive(HistoryArchiveRequest {
        session_id,
        expected_row_version: loaded.row_version,
        expected_revert_epoch: snapshot.revert_epoch,
        history_segment_set_generation: snapshot.history_segment_set_generation,
        abandons_firing_seq: match cause {
            ArchiveCause::InFlightFiring { firing_seq } => Some(firing_seq),
            ArchiveCause::IdleBackoff => None,
        },
        start_message: cut.start,
        end_message: cut.end,
        start_message_id: &cut.start_message_id,
        end_message_id: &cut.end_message_id,
        now_ms,
    });
    let published = match published {
        Ok(published) => published,
        Err(
            HistorySummarizerPublishError::CasConflict { .. }
            | HistorySummarizerPublishError::FenceRejected { .. }
            | HistorySummarizerPublishError::InvalidState { .. }
            | HistorySummarizerPublishError::HistorySegmentOverlap { .. },
        ) => return Ok(None),
        Err(error) => return Err(HistorySummarizerStateError::Publish(error)),
    };
    if let Some(reservation) = &published.abandoned_reservation
        && let Err(error) = settle_reservation(store, session_id, project_path, reservation, now_ms)
    {
        reportln!(
            "daemon: history_summarizer archive left reservation {} unsettled session={session_id}: {error}",
            reservation.causal_identity
        );
    }
    Ok(Some(Archived {
        sequence: published.sequence,
        cut,
        cause,
    }))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use memory_store::memory_reviewer_jobs::{
        CausalInputs, MemoryReviewerJobOutcome, MemoryReviewerJobState, ProducerBinding,
        ReserveOutcome, ReviewTarget,
    };
    use memory_store::summarizer_timeline::AbandonClass;
    use memory_store::{
        CacheStateSelect, HistorySummarizerAbandonReason, HistorySummarizerChunkRange,
        HistorySummarizerDurableState, HistorySummarizerPhase, MemoryReviewerReservation,
        ModuleMeta, PendingPublication,
    };

    use super::*;
    use crate::history_summarizer::{abandon, persist_history_summarizer_state};
    use crate::transform::tests::{assistant_tool_call, item, tool_result, wire_item};
    use crate::wire::{IngressMessage, project_messages};

    const WINDOW_CAP_FIXTURE: &str = include_str!(
        "../../../packages/opencode-plugin/src/hooks/context/__fixtures__/window-cap.json"
    );

    /// The plugins' cold import reads half the cap from `window-cap.json`; it is the daemon's.
    #[test]
    fn the_plugins_read_the_daemons_half_cap() {
        let cap: serde_json::Value = serde_json::from_str(WINDOW_CAP_FIXTURE).unwrap();
        assert_eq!(cap["half_cap_blocks"], HALF_CAP_BLOCKS);
        assert_eq!(cap["half_cap_bytes"], HALF_CAP_BYTES);
    }

    #[test]
    fn half_the_cap_is_reached_in_blocks_or_in_bytes() {
        let size = |blocks, bytes| WindowSize { blocks, bytes };
        assert!(size(HALF_CAP_BLOCKS, 0).at_half_cap());
        assert!(size(1, HALF_CAP_BYTES).at_half_cap());
        assert!(!size(HALF_CAP_BLOCKS - 1, HALF_CAP_BYTES - 1).at_half_cap());
    }

    /// A cold cut keeps the newest quarter of the cap and folds every message before it.
    #[test]
    fn a_cold_cut_keeps_the_newest_quarter_of_the_cap() {
        let window = window_with(HALF_CAP_BLOCKS as u64, |_| None);
        let cut = cold_import_cut(&window, false, |_| true).unwrap();
        assert_eq!((cut.start, cut.end), (1, (HALF_CAP_BLOCKS / 2) as u64));
        assert!(window_after(&window, cut.end).within(COLD_IMPORT_KEEP));
        assert!(!window_after(&window, cut.end - 1).within(COLD_IMPORT_KEEP));
    }

    #[test]
    fn the_window_cap_parity_cases_carry_the_daemons_sizes() {
        let cap: serde_json::Value = serde_json::from_str(WINDOW_CAP_FIXTURE).unwrap();
        for harness in ["opencode", "pi"] {
            let cases = cap["parity"][harness].as_array().unwrap();
            let ingress: Vec<Arc<IngressMessage>> = match harness {
                "opencode" => cases
                    .iter()
                    .enumerate()
                    .map(|(index, case)| {
                        let mut message: IngressMessage =
                            serde_json::from_value(case["ingress"].clone()).unwrap();
                        message.ordinal = index as u64 + 1;
                        Arc::new(message)
                    })
                    .collect(),
                _ => {
                    let rows: Vec<Arc<serde_json::Value>> = cases
                        .iter()
                        .map(|case| Arc::new(case["message"].clone()))
                        .collect();
                    crate::codec::pi::decode_pi_rows(&rows)
                        .unwrap()
                        .messages
                        .into_iter()
                        .map(Arc::new)
                        .collect()
                }
            };
            let projection = project_messages(&ingress).unwrap();
            let mut sizes: BTreeMap<u64, WindowSize> = BTreeMap::new();
            for message in window_messages(&projection) {
                sizes.insert(message.ordinal, message.size);
            }
            for (index, case) in cases.iter().enumerate() {
                let size = sizes.get(&(index as u64 + 1)).copied().unwrap_or_default();
                assert_eq!(
                    (case["blocks"].as_u64(), case["bytes"].as_u64()),
                    (Some(size.blocks as u64), Some(size.bytes as u64)),
                    "{harness} parity message {index}"
                );
            }
        }
    }

    const NOW: i64 = 10_000_000;

    fn text(ordinal: u64) -> IngressMessage {
        item(
            &format!("m{ordinal}"),
            ordinal,
            &format!("message {ordinal}"),
        )
    }

    fn projection(messages: Vec<IngressMessage>) -> FlatProjection {
        let messages: Vec<Arc<IngressMessage>> = messages.into_iter().map(Arc::new).collect();
        project_messages(&messages).unwrap()
    }

    fn window_with(last: u64, special: impl Fn(u64) -> Option<IngressMessage>) -> FlatProjection {
        projection(
            (1..=last)
                .map(|ordinal| special(ordinal).unwrap_or_else(|| text(ordinal)))
                .collect(),
        )
    }

    fn cut_of(window: &FlatProjection, covered_end: Option<u64>) -> Option<(u64, u64)> {
        archive_cut(window, covered_end, |mid| {
            window.identity_by_mid.contains_key(mid)
        })
        .map(|cut| (cut.start, cut.end))
    }

    /// The messages the next HARD serves: those after the archive's end message, which the
    /// boundary render replaces.
    fn served_after(window: &FlatProjection, end: u64) -> Vec<&str> {
        let mut mids: Vec<&str> = window
            .blocks
            .iter()
            .filter(|block| !block.synthetic() && block.ordinal() > end)
            .map(|block| block.mid.as_str())
            .collect();
        mids.dedup();
        mids
    }

    /// The window the next HARD serves: every message after the archive's end.
    fn window_after(window: &FlatProjection, end: u64) -> WindowSize {
        WindowSize::after(window, Some(end))
    }

    const LAST: u64 = WINDOW_CAP_BLOCKS as u64 + 100;
    const LAST_ARCHIVED: u64 = LAST - HALF_CAP_BLOCKS as u64;

    #[test]
    fn the_cut_leaves_half_the_cap_after_its_end() {
        let window = window_with(LAST, |_| None);
        let cut = archive_cut(&window, None, |_| true).unwrap();
        assert_eq!((cut.start, cut.end), (1, LAST_ARCHIVED));
        assert_eq!(cut.start_message_id, "m1#0");
        assert_eq!(cut.end_message_id, format!("m{LAST_ARCHIVED}#0"));
        assert_eq!(window_after(&window, cut.end).blocks, HALF_CAP_BLOCKS);
        assert_eq!(cut_of(&window, Some(100)), Some((101, LAST_ARCHIVED)));
        assert_eq!(
            cut_of(&window, Some(LAST_ARCHIVED - 1)),
            Some((LAST_ARCHIVED, LAST_ARCHIVED))
        );
        assert_eq!(cut_of(&window, Some(LAST_ARCHIVED)), None);
    }

    /// One message can reach the cap alone, and so can one call with its answers. What stands behind the window is newer.
    #[test]
    fn a_cut_ends_on_the_last_message_of_a_window_that_a_suffix_follows_where_no_earlier_one_can() {
        let texts = vec!["text"; WINDOW_CAP_BLOCKS];
        let alone = projection(vec![wire_item("user", "m1", 1, &texts)]);
        let arc = window_with(2, |ordinal| {
            Some(match ordinal {
                1 => assistant_tool_call("m1", 1, "call"),
                _ => tool_result("m2", 2, "call", "ok"),
            })
        });
        let open = window_with(2, |ordinal| {
            (ordinal == 1).then(|| assistant_tool_call("m1", 1, "open"))
        });
        // One turn with as many calls, each answered by a message of its own: up to the last one a call has its answer behind.
        let call_of = |ordinal: u64| assistant_tool_call("m1", 1, &format!("call-{ordinal}"));
        let mut calls = call_of(2);
        for ordinal in 3..=LAST {
            let further = call_of(ordinal);
            calls
                .ck
                .content_mut()
                .extend(further.ck.content().iter().cloned());
        }
        let many = window_with(LAST, |ordinal| {
            Some(match ordinal {
                1 => calls.clone(),
                _ => tool_result(
                    &format!("m{ordinal}"),
                    ordinal,
                    &format!("call-{ordinal}"),
                    "ok",
                ),
            })
        });
        for (case, window, last) in [
            ("one message", &alone, Some((1, 1))),
            ("a call and its answer", &arc, Some((1, 2))),
            ("a turn of some hundred calls", &many, Some((1, LAST))),
            ("a call without an answer", &open, None),
        ] {
            let cut_at = |suffix_follows, is_persisted: bool| {
                let cap = if suffix_follows {
                    archive_cut_through_last(window, None, |_| is_persisted)
                } else {
                    archive_cut(window, None, |_| is_persisted)
                };
                let cold = cold_import_cut(window, suffix_follows, |_| is_persisted);
                [cap, cold].map(|cut| cut.map(|cut| (cut.start, cut.end)))
            };
            assert_eq!(cut_at(true, true), [last; 2], "{case}");
            assert_eq!(cut_at(true, false), [None; 2], "{case}");
            assert_eq!(cut_at(false, true), [None; 2], "{case}");
        }
    }

    /// The consumer counts by itself, so what it takes for the cap can be less than half of it here.
    #[test]
    fn a_small_window_that_a_suffix_follows_keeps_its_last_message_where_it_can() {
        let plain = window_with(3, |_| None);
        let summary = window_with(3, |ordinal| {
            (ordinal == 3).then(|| {
                let mut message = text(3);
                message.ck.meta.summary = true;
                message
            })
        });
        for (case, window, persisted, end) in [
            ("each can end it", &plain, &["m1", "m2", "m3"][..], Some(2)),
            (
                "the last is a summary",
                &summary,
                &["m1", "m2", "m3"],
                Some(2),
            ),
            ("the last is not stored", &plain, &["m1", "m2"], Some(2)),
            ("only the first is stored", &plain, &["m1"], Some(1)),
            ("only the last is stored", &plain, &["m3"], Some(3)),
        ] {
            let is_persisted = |mid: &str| persisted.contains(&mid);
            let ends = [
                archive_cut_through_last(window, None, is_persisted),
                cold_import_cut(window, true, is_persisted),
            ]
            .map(|cut| cut.map(|cut| cut.end));
            assert_eq!(ends, [end; 2], "{case}");
            assert_eq!(archive_cut(window, None, is_persisted), None, "{case}");
            assert_eq!(cold_import_cut(window, false, is_persisted), None, "{case}");
        }
    }

    #[test]
    fn a_window_begins_behind_the_newest_summary_where_its_request_named_that_one() {
        let keep_through_seq = Some(1);
        for (resolution, named, newest, begins) in [
            (Resolution::FirstPass, None, None, true),
            (Resolution::Normal, Some(4), Some(4), true),
            // A run was published since.
            (Resolution::FirstPass, None, Some(4), false),
            (Resolution::Normal, Some(4), Some(9), false),
            (Resolution::StaleSlice { cut: 5 }, Some(9), Some(9), false),
            (
                Resolution::Revert { keep_through_seq },
                Some(4),
                Some(4),
                false,
            ),
        ] {
            assert_eq!(
                begins_behind_newest(resolution, named, newest),
                begins,
                "{resolution:?} {named:?} {newest:?}"
            );
        }
    }

    #[test]
    fn the_cut_ends_on_no_host_summary_message() {
        let summary = |ordinal: u64| {
            let mut message = text(ordinal);
            message.ck.meta.summary = true;
            message
        };
        let one = window_with(LAST, |ordinal| {
            (ordinal == LAST_ARCHIVED).then(|| summary(ordinal))
        });
        assert_eq!(cut_of(&one, None), Some((1, LAST_ARCHIVED + 1)));
        let all_later = window_with(LAST, |ordinal| {
            (ordinal >= LAST_ARCHIVED).then(|| summary(ordinal))
        });
        assert_eq!(cut_of(&all_later, None), Some((1, LAST_ARCHIVED - 1)));
        let every = window_with(LAST, |ordinal| Some(summary(ordinal)));
        assert_eq!(cut_of(&every, None), None);
    }

    #[test]
    fn the_cut_ends_outside_every_tool_arc_and_on_a_persisted_message() {
        let call = LAST_ARCHIVED;
        let arc = window_with(LAST, |ordinal| match ordinal {
            o if o == call => Some(assistant_tool_call(&format!("m{o}"), o, "call")),
            o if o == call + 1 => Some(tool_result(&format!("m{o}"), o, "call", "ok")),
            _ => None,
        });
        assert_eq!(cut_of(&arc, None), Some((1, call + 1)));
        assert!(window_after(&arc, call + 1).within(HALF_CAP));

        let live_open = window_with(LAST, |ordinal| {
            (ordinal == LAST_ARCHIVED)
                .then(|| assistant_tool_call(&format!("m{ordinal}"), ordinal, "open"))
        });
        assert_eq!(cut_of(&live_open, None), Some((1, LAST_ARCHIVED - 1)));
        assert_eq!(
            window_after(&live_open, LAST_ARCHIVED - 1).blocks,
            HALF_CAP_BLOCKS + 1
        );

        let stale_open = window_with(LAST, |ordinal| {
            (ordinal == 300).then(|| assistant_tool_call("m300", 300, "abandoned"))
        });
        assert_eq!(cut_of(&stale_open, None), Some((1, LAST_ARCHIVED)));

        let mut unpersisted = window_with(LAST, |_| None);
        unpersisted
            .identity_by_mid
            .remove(&format!("m{LAST_ARCHIVED}"));
        assert_eq!(cut_of(&unpersisted, None), Some((1, LAST_ARCHIVED + 1)));
    }

    #[test]
    fn a_newest_message_larger_than_half_the_cap_is_served_alone() {
        let texts: Vec<String> = (0..=HALF_CAP_BLOCKS)
            .map(|block| format!("part {block}"))
            .collect();
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        let mut messages: Vec<IngressMessage> = (1..=9).map(text).collect();
        messages.push(wire_item("user", "m10", 10, &texts));
        let window = projection(messages);
        assert_eq!(cut_of(&window, None), Some((1, 9)));
        assert_eq!(served_after(&window, 9), ["m10"]);

        let pair_then_oversize = projection(vec![
            assistant_tool_call("m1", 1, "call"),
            tool_result("m2", 2, "call", "ok"),
            wire_item("user", "m3", 3, &texts),
        ]);
        assert_eq!(cut_of(&pair_then_oversize, None), Some((1, 2)));
        assert_eq!(served_after(&pair_then_oversize, 2), ["m3"]);
    }

    #[test]
    fn the_cap_and_the_cut_count_block_bytes() {
        let at = |blocks, bytes| WindowSize { blocks, bytes }.at_cap();
        assert!(!at(WINDOW_CAP_BLOCKS - 1, WINDOW_CAP_BYTES - 1));
        assert!(at(WINDOW_CAP_BLOCKS, 0));
        assert!(at(0, WINDOW_CAP_BYTES));

        let large = 6 * 1024 * 1024;
        let window = projection(
            (1..=6)
                .map(|ordinal| item(&format!("m{ordinal}"), ordinal, &"x".repeat(large)))
                .collect(),
        );
        let size = WindowSize::after(&window, None);
        assert_eq!(size.blocks, 6);
        assert!(size.bytes >= 6 * large && size.at_cap(), "{size:?}");
        let uncovered = WindowSize::after(&window, Some(1));
        assert_eq!(uncovered.blocks, 5);
        assert!(!uncovered.at_cap(), "{uncovered:?}");
        let (start, end) = cut_of(&window, None).unwrap();
        assert_eq!((start, end), (1, 4));
        assert!(window_after(&window, end).within(HALF_CAP));
        assert!(!window_after(&window, end - 1).within(HALF_CAP));
    }

    #[test]
    fn archive_cause_starts_at_the_deadline_and_holds_during_backoff() {
        let budget = i64::try_from(completion_wait_budget().as_millis()).unwrap();
        let in_flight = HistorySummarizerDurableState {
            state: HistorySummarizerPhase::AwaitingProducer,
            firing_seq: 7,
            fired_at_ms: Some(1_000),
            ..HistorySummarizerDurableState::default()
        };
        let firing = Some(ArchiveCause::InFlightFiring { firing_seq: 7 });
        assert_eq!(archive_cause(&in_flight, 1_000 + budget - 1), None);
        assert_eq!(archive_cause(&in_flight, 1_000 + budget), firing);
        let retained_in_backoff = HistorySummarizerDurableState {
            state: HistorySummarizerPhase::Publishing,
            failure_backoff_at_ms: Some(5_000),
            ..in_flight.clone()
        };
        assert_eq!(archive_cause(&retained_in_backoff, 4_999), firing);
        let idle = HistorySummarizerDurableState {
            failure_backoff_at_ms: Some(5_000),
            ..HistorySummarizerDurableState::default()
        };
        assert_eq!(archive_cause(&idle, 4_999), Some(ArchiveCause::IdleBackoff));
        assert_eq!(archive_cause(&idle, 5_000), None);
        assert_eq!(
            archive_cause(&HistorySummarizerDurableState::default(), 0),
            None
        );
    }

    #[test]
    fn a_stored_backoff_end_holds_up_to_an_hour_ahead_and_no_further() {
        for (ahead_ms, cause) in [
            (3_600_000, Some(ArchiveCause::IdleBackoff)),
            (3_600_001, None),
        ] {
            let idle = HistorySummarizerDurableState {
                failure_backoff_at_ms: Some(NOW + ahead_ms),
                ..HistorySummarizerDurableState::default()
            };
            assert_eq!(archive_cause(&idle, NOW), cause, "{ahead_ms}");
        }
    }

    /// The next firing fails at `NOW` with a 60-second cooldown, while the state holds a source deadline `ahead_ms` ahead.
    fn abandoned_behind_a_source_deadline(ahead_ms: i64) -> HistorySummarizerDurableState {
        let firing = HistorySummarizerDurableState {
            state: HistorySummarizerPhase::Firing,
            source_retry_at_ms: Some(NOW + ahead_ms),
            ..HistorySummarizerDurableState::default()
        };
        abandon(&firing, NOW + 60_000, AbandonClass::Invalidated)
    }

    #[test]
    fn a_source_deadline_stored_a_day_ahead_holds_no_backoff_behind_the_next_failure() {
        const DAY_AND_A_MINUTE_MS: i64 = 86_460_000;
        let abandoned = abandoned_behind_a_source_deadline(DAY_AND_A_MINUTE_MS);
        assert_eq!(
            abandoned.failure_backoff_at_ms,
            Some(NOW + DAY_AND_A_MINUTE_MS)
        );
        assert_eq!(archive_cause(&abandoned, NOW + 61_000), None);
    }

    #[test]
    fn a_source_deadline_within_the_hour_holds_the_backoff_for_its_whole_length() {
        let abandoned = abandoned_behind_a_source_deadline(300_000);
        let backoff = Some(ArchiveCause::IdleBackoff);
        assert_eq!(archive_cause(&abandoned, NOW + 61_000), backoff);
        assert_eq!(archive_cause(&abandoned, NOW + 299_999), backoff);
        assert_eq!(archive_cause(&abandoned, NOW + 300_000), None);
        // The abandon kept no deadline beside the end it stored, so no later failure stores this one again.
        assert_eq!(abandoned.source_retry_at_ms, None);
    }

    /// A run at work holds a source deadline beside no stored end. Until an abandon stores it the deadline is no cooldown: the window is archived for the run's budget alone.
    #[test]
    fn a_source_deadline_that_a_run_at_work_holds_is_no_cause_to_archive() {
        let awaiting = HistorySummarizerDurableState {
            state: HistorySummarizerPhase::AwaitingProducer,
            fired_at_ms: Some(NOW),
            source_retry_at_ms: Some(NOW + 300_000),
            ..HistorySummarizerDurableState::default()
        };
        assert_eq!(archive_cause(&awaiting, NOW + 1), None);
    }

    fn store_with(
        window: &FlatProjection,
        summarizer: HistorySummarizerDurableState,
    ) -> (tempfile::TempDir, MemoryStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&MemoryStore::test_descriptor(
            dir.path(),
            "eidnara-archive-test",
        ))
        .unwrap();
        let meta = ModuleMeta {
            history_summarizer: summarizer,
            ..ModuleMeta::default()
        };
        store
            .commit("ses", None, &cache_stability::CoreState::empty(), &meta)
            .unwrap();
        store.upsert_block_identities_for_test("ses", window.identity_by_mid.clone());
        (dir, store)
    }

    fn archive(
        store: &MemoryStore,
        window: &FlatProjection,
        now_ms: i64,
    ) -> Result<Option<Archived>, HistorySummarizerStateError> {
        let loaded = store.load("ses").unwrap();
        archive_window(store, &loaded, "ses", "git:proj", window, now_ms)
    }

    #[test]
    fn a_healthy_firing_keeps_the_window_with_no_state_read() {
        let window = window_with(LAST, |_| None);
        let (_dir, store) = store_with(
            &window,
            HistorySummarizerDurableState {
                state: HistorySummarizerPhase::AwaitingProducer,
                firing_seq: 3,
                fired_at_ms: Some(NOW),
                ..HistorySummarizerDurableState::default()
            },
        );
        let loaded = store.load("ses").unwrap();
        store.start_statement_reuse_probe();
        assert_eq!(
            archive_window(&store, &loaded, "ses", "git:proj", &window, NOW).unwrap(),
            None
        );
        assert_eq!(store.cache_state_load_runs(CacheStateSelect::Full), 0);
        assert_eq!(store.cache_state_load_runs(CacheStateSelect::Meta), 0);
        assert!(store.load_history_segments("ses").unwrap().is_empty());
    }

    #[test]
    fn an_idle_summarizer_in_backoff_archives_the_window() {
        let window = window_with(LAST, |_| None);
        let summarizer = HistorySummarizerDurableState {
            failure_backoff_at_ms: Some(NOW + 1),
            ..HistorySummarizerDurableState::default()
        };
        let (_dir, store) = store_with(&window, summarizer.clone());
        let archived = archive(&store, &window, NOW)
            .unwrap()
            .expect("an idle summarizer in backoff cannot publish");
        assert_eq!(archived.cause, ArchiveCause::IdleBackoff);
        assert_eq!((archived.cut.start, archived.cut.end), (1, LAST_ARCHIVED));
        let loaded = store.load("ses").unwrap();
        assert_eq!(
            loaded.meta.history_summarizer.state,
            HistorySummarizerPhase::Idle
        );
        assert_eq!(
            loaded.meta.history_summarizer.failure_backoff_at_ms,
            Some(NOW + 1)
        );
        assert_eq!(loaded.meta.history_summarizer.last_abandon, None);
        assert_eq!(loaded.meta.archive_fold_seq, Some(archived.sequence));
        assert_eq!(
            loaded.meta.publication_floor_ordinal,
            Some(LAST_ARCHIVED + 1)
        );
        let segments = store.load_history_segments("ses").unwrap();
        assert_eq!(
            segments
                .iter()
                .map(|segment| (
                    segment.sequence,
                    segment.start_message,
                    segment.end_message,
                    segment.is_archive(),
                    segment.end_message_id.as_str(),
                ))
                .collect::<Vec<_>>(),
            [(
                archived.sequence,
                1,
                LAST_ARCHIVED as i64,
                true,
                format!("m{LAST_ARCHIVED}#0").as_str()
            )]
        );

        let (_dir, expired) = store_with(&window, summarizer);
        assert_eq!(archive(&expired, &window, NOW + 1).unwrap(), None);
        assert!(expired.load_history_segments("ses").unwrap().is_empty());
    }

    /// A firing past its deadline that holds a reserved review job is ended by the archive,
    /// its job is closed through the settle path, and its later transitions are refused.
    #[test]
    fn an_archive_settles_the_reservation_of_the_firing_it_ends() {
        let window = window_with(LAST, |_| None);
        let (_dir, store) = store_with(&window, HistorySummarizerDurableState::default());
        let producer = ProducerBinding {
            producer: "history_summarizer".to_string(),
            firing_id: "archived#5".to_string(),
            ordinal: 1,
        };
        let inputs = CausalInputs {
            target: ReviewTarget::Memory {
                object_id: "memory-1".to_string(),
                source_revision: 1,
            },
            question_template: "extracted_facts".to_string(),
            signals: Vec::new(),
            required_evidence: Vec::new(),
            policy_versions: BTreeMap::new(),
        };
        let ReserveOutcome::Reserved(job) = store
            .reserve_memory_reviewer_job("git:proj", &producer, &inputs, NOW)
            .unwrap()
        else {
            panic!("a fresh job is reserved");
        };
        let budget = i64::try_from(completion_wait_budget().as_millis()).unwrap();
        let stalled = HistorySummarizerDurableState {
            state: HistorySummarizerPhase::Publishing,
            firing_seq: 5,
            chunk_range: Some(HistorySummarizerChunkRange {
                from_ordinal: 1,
                to_ordinal: 40,
            }),
            producer_run_id: Some("run-5".to_string()),
            fired_at_ms: Some(NOW - budget),
            ..HistorySummarizerDurableState::default()
        };
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta.clone();
        meta.history_summarizer = stalled.clone();
        let row_version = store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
        store
            .record_memory_reviewer_reservation(
                "ses",
                row_version,
                &MemoryReviewerReservation {
                    firing_seq: 5,
                    causal_identity: job.causal_identity.clone(),
                    candidate_id: "candidate".to_string(),
                    payload_digest: "digest".to_string(),
                    kernel_incarnation: "kernel".to_string(),
                    queue_deadline_ms: job.queue_deadline_ms,
                },
                &PendingPublication {
                    validated_json: "{}".to_string(),
                    aliases_json: "{}".to_string(),
                    chunk_transcript: "U: retained".to_string(),
                    boundary_dates: BTreeMap::new(),
                    publication_floor_ordinal: 41,
                    collect_user_memory_candidates: false,
                    created_at_ms: NOW,
                },
            )
            .unwrap();
        assert!(store.load_pending_publication("ses").unwrap().is_some());
        let stalled = store.load("ses").unwrap().meta.history_summarizer;

        let archived = archive(&store, &window, NOW)
            .unwrap()
            .expect("a firing past its deadline cannot publish");
        assert_eq!(
            archived.cause,
            ArchiveCause::InFlightFiring { firing_seq: 5 }
        );
        let after = store.load("ses").unwrap();
        let summarizer = &after.meta.history_summarizer;
        assert_eq!(summarizer.state, HistorySummarizerPhase::Idle);
        assert_eq!(summarizer.memory_reviewer_reservation, None);
        assert_eq!(
            summarizer
                .last_abandon
                .as_ref()
                .map(|abandon| (abandon.firing_seq, abandon.reason)),
            Some((5, HistorySummarizerAbandonReason::WindowArchived))
        );
        let settled = store
            .lookup_memory_reviewer_job("git:proj", &job.causal_identity)
            .unwrap()
            .unwrap();
        assert_eq!(
            settled.state,
            MemoryReviewerJobState::Terminal(MemoryReviewerJobOutcome::Nonadmitted)
        );
        assert_eq!(store.load_pending_publication("ses").unwrap(), None);

        let resumed = HistorySummarizerDurableState {
            state: HistorySummarizerPhase::Validating,
            ..stalled
        };
        assert!(matches!(
            persist_history_summarizer_state(&store, "ses", resumed),
            Err(HistorySummarizerStateError::InvalidTransition { .. })
        ));
        assert_eq!(store.load("ses").unwrap().row_version, after.row_version);
    }
}
