//! Which grants the agent's part of a session carries, and what of it a reader is given once one stands no more
//! ([`memory_store::carried_grants`]).
//!
//! A memory server puts the mark of its binding into each answer ([`portable_gateway::grant_mark`]). From the message that
//! holds the first such answer on, all that the agent and its tools say carries the grant, whatever the harness calls the
//! server's tool. A mark that another tool prints makes the daemon withhold more and never less. A grant stands while a
//! gateway's route with its mark is open.

use memory_store::carried_grants::{CarriedGrant, TYPED_KEY};
use memory_store::{Claim, MemoryStore, MemoryStoreError};
use portable_gateway::{GRANT_MARK, grant_mark};

use crate::SessionBinding;
use crate::codec::opencode;
use crate::history_summarizer_validate::{HistorySummarizerChunk, ValidatedChunk};
use crate::transform::TransformRequest;
use crate::wire::{BlockKind, FlatBlock};

/// The grants kept of a session. One more stands for all others, and it never stands.
pub(crate) const MAX_GRANTS: usize = 16;
pub(crate) const MARK_BYTES: usize = GRANT_MARK.len() + 32;
/// The answer to a session that carries a grant where it writes or changes a conditional note.
pub(crate) const NO_CONDITIONAL_NOTE: &str = "Error: Nothing was written. This session was shown the memory of another workspace, and a note with a condition would reach other sessions behind the end of that access. Write a note without a condition.";
/// What a summary keeps of the user's words in its range.
const MAX_TYPED_BYTES: usize = 1_000;

/// The mark of `binding` where a gateway opened it.
pub(crate) fn mark_of(binding: &SessionBinding) -> Option<String> {
    let is_a_gateways = binding.is_observational() && binding.session.starts_with("gw-");
    let principal = binding.principal.as_deref();
    is_a_gateways.then(|| grant_mark(&binding.project_root, &binding.session, principal))
}

/// The marks of `grants` as the scope of a memory names them, by their digits alone.
pub(crate) fn terms(grants: Vec<CarriedGrant>) -> Vec<String> {
    let digits = |grant: CarriedGrant| grant.mark.trim_start_matches(GRANT_MARK).to_owned();
    grants.into_iter().map(digits).collect()
}

/// The grants that the session of `request` carries: those `known`, those whose mark a tool's result in `blocks` holds, those
/// of a subagent whose answer one brings, and those of the session that started this one.
pub(crate) fn of_pass(
    store: &MemoryStore,
    request: &TransformRequest,
    known: &[CarriedGrant],
    blocks: &[FlatBlock],
) -> Result<Vec<CarriedGrant>, MemoryStoreError> {
    let mut grants = known.to_vec();
    let mut carry = |mark: &str, since: u64| match grants.iter_mut().find(|it| it.mark == mark) {
        Some(known) => known.since = known.since.min(since),
        None => grants.push(CarriedGrant {
            mark: mark.to_owned(),
            since,
        }),
    };
    for block in blocks.iter().filter(|it| is_a_result(it)) {
        marks_in(&block.bytes).for_each(|mark| carry(mark, block.ordinal));
    }
    for row in request.native_messages.iter().flatten() {
        for session in opencode::started_sessions(row) {
            let mid = opencode::message_key(row, &request.transient_tools);
            let at = blocks.iter().find(|block| block.mid == mid);
            for grant in store.carried_grants(session)? {
                at.iter().for_each(|at| carry(&grant.mark, at.ordinal));
            }
        }
    }
    if let Some(parent) = &request.parent_session_id {
        let handed_on = store.carried_grants(parent)?;
        handed_on.iter().for_each(|grant| carry(&grant.mark, 0));
    }
    if grants.len() > MAX_GRANTS {
        let others = grants.split_off(MAX_GRANTS - 1);
        let since = others.iter().map(|it| it.since).min();
        grants.push(CarriedGrant {
            mark: String::new(),
            since: since.unwrap_or_default(),
        });
    }
    Ok(grants)
}

fn is_a_result(block: &FlatBlock) -> bool {
    matches!(block.wire.kind(), BlockKind::ToolResult { .. })
}

/// The marks in `text`.
fn marks_in(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices(GRANT_MARK).filter_map(|(at, _)| {
        let mark = text.get(at..at + MARK_BYTES)?;
        let is_digit = |byte: &u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte);
        (mark.as_bytes()[GRANT_MARK.len()..].iter().all(is_digit)).then_some(mark)
    })
}

/// `live` as the summarizer is given it where the agent's part is withheld from the message `ended_since` on.
pub(crate) fn withheld(live: &[FlatBlock], ended_since: Option<u64>) -> Vec<FlatBlock> {
    let mut live = live.to_vec();
    let Some(since) = ended_since else {
        return live;
    };
    for block in live.iter_mut().filter(|block| block.ordinal >= since) {
        let is_typed = since > 0
            && block.role == "user"
            && !block.wire.is_added
            && matches!(
                block.wire.kind(),
                BlockKind::Text { .. } | BlockKind::Media(_)
            );
        block.transient |= !is_typed;
    }
    live
}

/// Where a summary that begins at `start` has to end, so that it carries a grant as a whole or not at all: the message that
/// calls for the first answer of the next grant.
pub(crate) fn next_cut(grants: &[CarriedGrant], live: &[FlatBlock], start: u64) -> Option<u64> {
    let arcs = crate::history_summarizer_chunk::tool_arcs(live).completed;
    let called_at = |since: u64| {
        let arc = arcs
            .iter()
            .find(|arc| (arc.start..=arc.end).contains(&since));
        arc.map_or(since, |arc| arc.start)
    };
    let cuts = grants.iter().map(|grant| called_at(grant.since));
    cuts.filter(|at| *at > start).min()
}

/// Keeps beside each summary of `validated` that carries one of `grants` what the user typed in its range.
pub(crate) fn keep_typed(
    grants: &[CarriedGrant],
    chunk: &HistorySummarizerChunk,
    validated: &mut ValidatedChunk,
) {
    let Some(first) = grants.iter().map(|it| it.since).min() else {
        return;
    };
    for segment in &mut validated.history_segments {
        if segment.end_message < first {
            continue;
        }
        let range = segment.start_message..=segment.end_message;
        let aliases = chunk.aliases.aliases.iter();
        // What stands in the user's place in a session that another agent started is that agent's.
        let hers = aliases.filter(|alias| first > 0 && range.contains(&alias.ordinal));
        let texts = hers.flat_map(|alias| {
            let typed = alias.user_text.iter();
            typed.filter_map(|typed| alias.presented.get(typed.clone()))
        });
        let mut words = texts.collect::<Vec<_>>().join("\n");
        words.truncate(words.floor_char_boundary(MAX_TYPED_BYTES));
        segment.claims.push(Claim {
            key: TYPED_KEY.to_owned(),
            value: words,
            ordinal: segment.start_message as i64,
            anchor: None,
        });
    }
}
