//! Open items in rendered history: the status lines a fold writes for questions that wait on the
//! user and for constraints the user set, and the state that decides which of them still render.
//!
//! A status line is one tier line in one of four forms, or in the form that the fold gives the fourth. Each form holds
//! a key between parentheses. The line may start with one `- ` or `* ` bullet and has text after its `):`:
//!
//! - `Waiting on user (key): …`: a question I put to the user that is open at the end of the
//!   segment.
//! - `Constraint (key): …`: a standing limit the user set for the work.
//! - `Decided (key): …`: the user's answer to an item.
//! - `Lifted (key): …`: a user constraint the user later lifted, as the summarizer reads her. That a rule is lifted is
//!   its judgement, so the fold stores each such line as `Unconfirmed lift (key): …` ([`unconfirm_lifts`]).
//!
//! A line's form makes it a status line, whatever its key holds. The prompt asks for a key in
//! the claim-key grammar, and the fold stores the key as the summarizer wrote it, so a stored
//! key may hold capitals, spaces, another alphabet, more bytes than a claim key, or nothing. The
//! agent reads every line of the form as a status of the work, so every such line follows the
//! rules below. The key is the bytes up to the line's first `):`. Two lines name one item when
//! their keys hold a character other than whitespace and no redaction mark, and are equal byte for
//! byte: a mark does not tell what it stands for. The state is
//! derived at render, so a row stored with any key renders under these rules. A constraint whose
//! key lies outside the claim-key grammar has no words of the user's beside it: they stand in a stored claim with the
//! constraint's key, and a stored claim's key is in that grammar.
//!
//! Waiting and constraint lines are open; decided lines settle, and so do the `Lifted` lines of an earlier build.
//! The state of every key is derived from the stored segments each time the renderer builds its rows,
//! so it follows a session across folds with the rows themselves. The stored rows keep the lines
//! as the fold stored them, and the summarizer's reference window and search read them there.
//! The keys are read as they are stored, and what is left of a row is masked behind that. A
//! rendered row retires a waiting line, and tells the user's words beside a constraint, under these rules:
//!
//! - **Waiting lines** speak for the end of their own segment. A waiting line renders while its
//!   segment is the newest summarized segment among the rows rendered together; a legacy row and
//!   an archive row, which covers a span no fold summarized, leave it in place. The fold of the
//!   next span reads that segment in its reference window and states the item again in a newer
//!   segment, settles it, or passes over it; in each case the older line leaves. In the newest
//!   segment a waiting line leaves when the segment itself answers it: the key's last status line
//!   in `p1`, the segment's full statement, settles it, or a settling line with its key follows
//!   it in its own tier. A waiting line in a newer segment opens its key again after an older
//!   segment settled it.
//! - **Constraints** stand in every tier while their segment renders. No lift takes one out:
//!   nothing here can tell what a sentence says of a rule, and words that set it anew, or that a
//!   claim cites without their "do not", would take it out as well. Beside it, on the
//!   `[corrections: …]` line of each tier that states it, stands what the user said under its key behind it, in
//!   the order of her messages and the newest eight, each as `later, the user said: "…"`, and nothing else. A
//!   later segment stands behind a constraint, also where one between them sets it again. In the constraint's own
//!   segment the words of a lift do whose line follows the key's last constraint line in `p1`, so a constraint set again
//!   there begins anew. They stand without the `later`, since the segment does not tell which message set the constraint.
//!
//!   The words are in the claims ([`Claim::said`]). Claim validation stores a claim only when its one
//!   citation resolves to a message inside the segment that stores it, and gives it the words of the user around its
//!   value only where the value stands in a text of the user's that it cites. That text is the prose of the text blocks
//!   [`crate::history_summarizer_citations::FrozenAlias::user_text`] counts, none of which an
//!   adapter marks as typed by nobody but for the typed line a marked Pi row names: the text
//!   outside the fences, tag pairs, wrapped files and one-tag lines of memory capture's prose
//!   layout, up to its readable bound. The fold takes none of capture's rules for a statement: the
//!   words need no paragraph of their own and no whole sentence, and the lead-in rule withholds none.
//! - **A rule's key has no other value.** Where a row with its text states a constraint or the line of a lift, a claim
//!   with its key and no words of the user's, as one that cites a tool's output, is no value of the key for any row
//!   ([`shown_value`]), and a segment that states the key itself does not store such a claim. The user's words under the
//!   key are told whole in each place, also in the update block of the rows above the baseline, which asks the
//!   baseline's text for its rules.
//! - A correction whose anchor touches an open line or the line of a lift lists on the row's `[corrections: …]` line, so
//!   only retirement takes an open line out of a tier.
//!
//! The rules read the rows rendered together. The frozen baseline keeps its bytes between
//! rebuilds and the rows above it render on their own, so a waiting line in the baseline stays,
//! and a constraint there has no newer words beside it, until the next rebuild, with the segment that
//! settles it or holds the words rendered after it.
//!
//! The words live in the claims of the summarized segments, which every read of such a row
//! carries, so a constraint has the same ones whether a row the decay curve archives was loaded with its
//! text or with its claims alone. The summarizer sees the newest
//! [`crate::history_summarizer_prompt::SESSION_REF_WINDOW`] segments when it folds. Words that it
//! files under another key than the constraint's are not told beside the constraint. A row that an earlier build stored
//! keeps its lines and its claims as written: its claim on a `Lifted` line has the cited words alone, which are told with
//! `…` on each side, since what stood around them is not known.
//!
//! Retirement only removes lines from a row's tiers. A tier it empties renders the row's heading
//! alone, at that tier and at a sparser tier the row stores no text for. Corrections apply to
//! the text that remains, so a superseded claim whose anchor stood only in a retired line lists
//! on the row's `[corrections: …]` line with the key's live value.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use context_core::redaction::contains_redaction_token;
use memory_store::{Claim, StoredHistorySegment};

use crate::decay_render::{Correction, DecayRenderHistorySegment};
use crate::serve_history_segment;
use crate::served_text::served_lines;

/// The form of a status line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    Waiting,
    Constraint,
    Decided,
    Lifted,
    /// The form that the fold gives a `Lifted` line.
    Unconfirmed,
}

impl Status {
    /// Whether the line leaves its item open.
    pub(crate) fn is_open(self) -> bool {
        matches!(self, Status::Waiting | Status::Constraint)
    }

    /// Whether the line tells a lift of its key, in the summarizer's form or in the fold's.
    fn is_lift(self) -> bool {
        matches!(self, Status::Lifted | Status::Unconfirmed)
    }

    /// Whether the line answers the waiting lines of its key.
    fn settles(self) -> bool {
        matches!(self, Status::Decided | Status::Lifted)
    }
}

const PREFIXES: [(&str, Status); 5] = [
    ("Waiting on user (", Status::Waiting),
    ("Constraint (", Status::Constraint),
    ("Decided (", Status::Decided),
    (LIFTED, Status::Lifted),
    (UNCONFIRMED_LIFT, Status::Unconfirmed),
];

const LIFTED: &str = "Lifted (";
const UNCONFIRMED_LIFT: &str = "Unconfirmed lift (";

/// `line` after its leading whitespace and at most one `- ` or `* ` bullet.
fn unbulleted(line: &str) -> &str {
    let line = line.trim_start();
    line.strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .unwrap_or(line)
        .trim_start()
}

/// The status and key of `line` when it is a status line: one of the prefixes after leading
/// whitespace and at most one `- ` or `* ` bullet, a key that ends at the line's first `):`, and
/// text after it. `status_line` preserves the key byte for byte.
pub(crate) fn status_line(line: &str) -> Option<(Status, &str)> {
    let line = unbulleted(line);
    let (status, rest) = PREFIXES
        .iter()
        .find_map(|(prefix, status)| line.strip_prefix(prefix).map(|rest| (*status, rest)))?;
    let (key, text) = rest.split_once("):")?;
    (!key.contains('\n') && !text.trim().is_empty()).then_some((status, key))
}

/// A settling line settles the waiting lines that carry its key, so two lines with blank keys
/// stay separate items, and so do two whose keys were stored with a mark.
fn names_item(key: &str) -> bool {
    !key.trim().is_empty() && !contains_redaction_token(key)
}

fn memchr_lines(text: &str) -> impl Iterator<Item = &str> {
    memchr_lines_at(text).map(|(_, line)| line)
}

/// The lines of `text` as [`str::lines`] gives them, each with the offset that it starts at.
fn memchr_lines_at(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut start = 0;
    memchr::memchr_iter(b'\n', text.as_bytes())
        .map(Some)
        .chain(std::iter::once(None))
        .filter_map(move |end| match end {
            Some(end) => {
                let (at, line) = (start, &text[start..end]);
                start = end + 1;
                Some((at, line.strip_suffix('\r').unwrap_or(line)))
            }
            None => (start < text.len()).then(|| (start, &text[start..])),
        })
}

/// Whether `text` reads as a `Lifted` status line.
pub(crate) fn is_lifted_line(text: &str) -> bool {
    matches!(status_line(text), Some((Status::Lifted, _)))
}

/// The place among the lines of `text` of the line of a lift, as the summarizer or the fold words it, that
/// `anchor` names: the first line that is the anchor, or that holds it behind a bullet of the line's own. An anchor
/// that has a bullet so names the first line with that bullet, and one without the first line of either.
pub(crate) fn lifted_line_of(text: &str, anchor: &str) -> Option<usize> {
    text.lines().position(|line| {
        status_line(line).is_some_and(|(status, _)| status.is_lift())
            && (line.trim() == anchor || unbulleted(line).trim_end() == anchor)
    })
}

/// Whether the anchor of `claim` is one line that reads as the `Lifted` line of its own key.
fn lifts(claim: &Claim) -> bool {
    let one_line = claim
        .anchor
        .as_deref()
        .filter(|anchor| !anchor.contains('\n'));
    one_line.and_then(status_line) == Some((Status::Lifted, claim.key.as_str()))
}

/// `text` with each `Lifted` line worded `Unconfirmed lift (key): …`. The rest of a line stays.
fn unconfirmed(text: &str) -> String {
    let reworded = |line: &str| match is_lifted_line(line) {
        true => line.replacen(LIFTED, UNCONFIRMED_LIFT, 1),
        false => line.to_owned(),
    };
    text.split_inclusive('\n').map(reworded).collect()
}

/// Words each `Lifted` line of a segment's `tiers` as an unconfirmed lift, and with it the anchor of a claim of `claims`
/// on the line of its own key. Another claim loses its anchor where the rewording changes the line of the anchor's first occurrence in a
/// tier, takes that occurrence away or first gives the tier one: its correction then lists on
/// the row's corrections line, and no other line is spliced in its place.
pub(crate) fn unconfirm_lifts<'a>(
    tiers: impl Iterator<Item = &'a mut String>,
    claims: &mut [Claim],
) {
    for tier in tiers {
        let stored = unconfirmed(tier);
        for claim in claims.iter_mut().filter(|claim| !lifts(claim)) {
            // The line of the anchor's first occurrence in the trimmed tier, which a splice takes.
            let line_of = |text: &str| {
                let text = text.trim();
                let at = text.find(claim.anchor.as_deref()?)?;
                Some(text[..at].matches('\n').count())
            };
            if line_of(tier) != line_of(&stored) {
                claim.anchor = None;
            }
        }
        *tier = stored;
    }
    for claim in claims.iter_mut().filter(|claim| lifts(claim)) {
        claim.anchor = claim.anchor.as_deref().map(unconfirmed);
    }
}

/// The user's words that stand under one rule in a row, at most.
const WORDS_PER_RULE: usize = 8;

/// What the user said in the message that `claim` cites, as the history tells it of a rule of hers; `None` where the
/// claim has no words of hers. An earlier build stored the claim on a `Lifted` line only where its value was the user's
/// words.
fn her_words(claim: &Claim) -> Option<String> {
    let words = match &claim.said {
        Some(said) => said.clone(),
        None if lifts(claim) => {
            let value = claim
                .value
                .chars()
                .map(crate::tool_outcome::rewrite_character);
            format!("…{}…", value.collect::<String>())
        }
        None => return None,
    };
    Some(format!("the user said: \"{words}\""))
}

/// What the history shows as the value of `claim`. Under the key of one of the `rules` that is the user's own words, and
/// nothing where the claim has none: what a tool, a file or a page says is no value of a rule of hers.
pub(crate) fn shown_value<'a>(claim: &'a Claim, rules: &BTreeSet<&str>) -> Option<Cow<'a, str>> {
    match rules.contains(claim.key.as_str()) {
        true => her_words(claim).map(Cow::Owned),
        false => Some(Cow::Borrowed(&claim.value)),
    }
}

/// The keys of the rules that `text` states or tells a lift of.
pub(crate) fn rules_in(text: &str) -> impl Iterator<Item = &str> {
    memchr_lines(text)
        .filter_map(status_line)
        .filter(|(status, _)| *status == Status::Constraint || status.is_lift())
        .map(|(_, key)| key)
}

fn tiers_of(segment: &StoredHistorySegment) -> impl Iterator<Item = &str> {
    let tiers = [&segment.p1, &segment.p2, &segment.p3, &segment.p4];
    tiers.into_iter().flatten().map(String::as_str)
}

/// The keys of the rules that the tiers of `segments` state or tell a lift of.
pub(crate) fn rules_of(segments: &[StoredHistorySegment]) -> BTreeSet<&str> {
    segments
        .iter()
        .flat_map(tiers_of)
        .flat_map(rules_in)
        .collect()
}

/// The waiting lines one row retires at render.
#[derive(Debug)]
struct Retired {
    /// A newer summarized segment exists, so every waiting line leaves.
    aged: bool,
    /// The keys whose last status line in the row's own `p1` settles them.
    answered: BTreeSet<String>,
}

/// Whether `segment` is a summarized one, with or without its text loaded: a legacy row renders flat, and
/// an archive row renders empty over a span no fold summarized.
fn is_summarized(segment: &StoredHistorySegment) -> bool {
    segment.legacy != 1 && !segment.is_archive()
}

/// What each row retires, aligned with `segments`; `None` for a row that renders flat or states
/// no key.
fn retirements(segments: &[StoredHistorySegment]) -> Vec<Option<Retired>> {
    let mut out: Vec<Option<Retired>> = segments.iter().map(|_| None).collect();
    let mut newer = false;
    for (at, segment) in segments.iter().enumerate().rev() {
        if !is_summarized(segment) {
            continue;
        }
        if let Some(p1) = segment.p1.as_deref().filter(|p1| !p1.is_empty()) {
            // Each key's last status line in `p1`. An unconfirmed lift settles nothing.
            let last: BTreeMap<&str, Status> = memchr_lines(p1)
                .filter_map(status_line)
                .filter(|(status, _)| *status != Status::Unconfirmed)
                .map(|(status, key)| (key, status))
                .collect();
            let mut lines = tiers_of(segment).flat_map(memchr_lines);
            if lines.any(|line| status_line(line).is_some()) {
                let settled = last.iter().filter(|(_, status)| status.settles());
                out[at] = Some(Retired {
                    aged: newer,
                    answered: settled.map(|(key, _)| (*key).to_owned()).collect(),
                });
            }
        }
        newer = true;
    }
    out
}

/// The constraints that each row states, by key, aligned with `segments`, which are oldest first: to each, what the user
/// said under the key behind it, the newest [`WORDS_PER_RULE`], oldest first. A later row stands behind a constraint,
/// and of the row's own words those of a lift whose line follows the constraint's last line in `p1`.
fn words_behind(segments: &[StoredHistorySegment]) -> Vec<BTreeMap<String, Vec<Correction>>> {
    let rows = || (segments.iter().enumerate()).filter(|(_, segment)| is_summarized(segment));
    let mut said: BTreeMap<&str, Vec<(usize, &Claim)>> = BTreeMap::new();
    for (at, segment) in rows() {
        for claim in segment
            .claims
            .iter()
            .filter(|claim| her_words(claim).is_some())
        {
            said.entry(&claim.key).or_default().push((at, claim));
        }
    }
    let mut out = vec![BTreeMap::new(); segments.len()];
    for (at, segment) in rows() {
        let p1 = segment.p1.as_deref().unwrap_or_default();
        // The place of each constraint's last line in `p1`. One that only a lower tier states has none there.
        let constraints = |text| {
            let lines = memchr_lines(text).enumerate();
            lines.filter_map(|(place, line)| match status_line(line)? {
                (Status::Constraint, key) => Some((key, place)),
                _ => None,
            })
        };
        let mut stated: BTreeMap<&str, Option<usize>> = tiers_of(segment)
            .flat_map(constraints)
            .map(|(key, _)| (key, None))
            .collect();
        stated.extend(constraints(p1).map(|(key, place)| (key, Some(place))));
        for (key, stated) in stated {
            let is_behind = |(row, claim): &&(usize, &Claim)| {
                let line = || lifted_line_of(p1, claim.anchor.as_deref()?);
                *row > at || (*row == at && line() > stated)
            };
            let words: Vec<_> = said
                .get(key)
                .into_iter()
                .flatten()
                .filter(is_behind)
                .collect();
            let newest = &words[words.len().saturating_sub(WORDS_PER_RULE)..];
            let listed = newest.iter().filter_map(|(row, claim)| {
                // Of the row's own messages nothing tells which one set the constraint.
                let order = if *row > at { "later, " } else { "" };
                Some(Correction {
                    anchor: None,
                    key: key.to_owned(),
                    live_value: format!("{order}{}", her_words(claim)?),
                    live_ordinal: claim.ordinal,
                    is_beside_rule: true,
                })
            });
            out[at].insert(key.to_owned(), listed.collect());
        }
    }
    out
}

/// Whether `text` states the constraint under `key`.
pub(crate) fn states_constraint(text: &str, key: &str) -> bool {
    memchr_lines(text).any(|line| status_line(line) == Some((Status::Constraint, key)))
}

/// The stored `text` after `retired` takes its waiting lines and each one that a settling
/// line with its key follows in `text`, masked; `None` when every line stays. A blank line that a
/// removal leaves at the start or the end of the text, or next to another blank line, goes with
/// the removed line.
fn retire_lines(text: &str, retired: &Retired) -> Option<String> {
    let lines: Vec<(usize, &str)> = memchr_lines_at(text).collect();
    let parsed: Vec<Option<(Status, &str)>> =
        lines.iter().map(|(_, line)| status_line(line)).collect();
    let mut last_settling: BTreeMap<&str, usize> = BTreeMap::new();
    for (at, status) in parsed.iter().enumerate() {
        if let Some((status, key)) = status
            && status.settles()
        {
            last_settling.insert(key, at);
        }
    }
    let leaves = |at: usize| {
        let Some((Status::Waiting, key)) = parsed[at] else {
            return false;
        };
        retired.aged
            || (names_item(key)
                && (retired.answered.contains(key)
                    || last_settling.get(key).is_some_and(|&last| last > at)))
    };
    let mut kept: Vec<(usize, &str)> = Vec::with_capacity(lines.len());
    // Whether the line before the current one left.
    let mut removed = false;
    let mut any = false;
    let is_blank = |(_, line): &(usize, &str)| line.trim().is_empty();
    for (at, line) in lines.iter().enumerate() {
        if leaves(at) {
            removed = true;
            any = true;
            continue;
        }
        if is_blank(line) && removed && kept.last().is_none_or(is_blank) {
            continue;
        }
        removed = false;
        kept.push(*line);
    }
    if !any {
        return None;
    }
    if removed {
        while kept.last().is_some_and(is_blank) {
            kept.pop();
        }
    }
    let kept: Vec<_> = (kept.iter())
        .map(|(start, line)| *start..start + line.len())
        .collect();
    Some(served_lines(text, &kept))
}

/// The tiers `p1` to `p4` that retirement took a line from, as [`retire_lines`] leaves them.
type LeftTiers = [Option<String>; 4];

/// `row` with the tiers that retirement leaves. A tier that retirement empties becomes one space,
/// which the renderer trims: the tier still counts as text, so the row renders from its tiers with
/// its heading and corrections, and a sparser tier the row stores no text for renders this one.
/// The flat `content` follows `p1`.
fn retire(mut row: DecayRenderHistorySegment, left: LeftTiers) -> DecayRenderHistorySegment {
    let p1_changed = left[0].is_some();
    let tiers = [&mut row.p1, &mut row.p2, &mut row.p3, &mut row.p4];
    for (tier, text) in tiers.into_iter().zip(left) {
        if let Some(text) = text {
            *tier = Some(if text.is_empty() {
                " ".to_owned()
            } else {
                text
            });
        }
    }
    if p1_changed && let Some(p1) = &row.p1 {
        row.content.clone_from(p1);
    }
    row
}

/// The render rows of the stored `segments` in their given order, oldest first, each masked and
/// with the tiers that retirement leaves. Each correction of `corrections`, aligned with them, is
/// taken [`beside_open_lines`]. Under the key of a constraint that the row states stand the
/// [`words_behind`] it in the place of its corrections.
pub(crate) fn owned_rows(
    mut segments: Vec<StoredHistorySegment>,
    corrections: &mut [Vec<Correction>],
) -> impl Iterator<Item = DecayRenderHistorySegment> + use<> {
    let words = words_behind(&segments);
    let left: Vec<LeftTiers> = (segments.iter())
        .zip(retirements(&segments))
        .map(|(segment, retired)| {
            let Some(retired) = retired else {
                return LeftTiers::default();
            };
            [&segment.p1, &segment.p2, &segment.p3, &segment.p4]
                .map(|tier| retire_lines(tier.as_deref()?, &retired))
        })
        .collect();
    segments.iter_mut().for_each(serve_history_segment);
    let rows = segments.iter().zip(&left).zip(words);
    for (((segment, left), words), corrections) in rows.zip(corrections) {
        beside_open_lines(segment, left, corrections);
        corrections.retain(|correction| !words.contains_key(&correction.key));
        corrections.extend(words.into_values().flatten());
    }
    segments
        .into_iter()
        .map(DecayRenderHistorySegment::from)
        .zip(left)
        .map(|(row, left)| retire(row, left))
}

/// Clears the anchor of each of a row's `corrections` that touches an open line of the row or the
/// line of a lift: of the masked `segment`, or of what retirement has `left` of it, where
/// a removal can move the first occurrence of an anchor.
fn beside_open_lines(
    segment: &StoredHistorySegment,
    left: &LeftTiers,
    corrections: &mut [Correction],
) {
    // Whether one of the lines that the first occurrence of `anchor` in the trimmed tier touches,
    // the occurrence a splice replaces, is an open status line or the line of a lift.
    let in_open_line = |text: &str, anchor: &str| {
        let text = text.trim();
        text.find(anchor).is_some_and(|start| {
            let end = start + anchor.len();
            let from = text[..start].rfind('\n').map_or(0, |at| at + 1);
            let to = text[end..].find('\n').map_or(text.len(), |at| end + at);
            (text[from..to].lines().filter_map(status_line))
                .any(|(status, _)| status.is_open() || status.is_lift())
        })
    };
    let tiers = [&segment.p1, &segment.p2, &segment.p3, &segment.p4];
    for correction in corrections {
        let Some(anchor) = correction.anchor.as_deref() else {
            continue;
        };
        let mut texts = tiers.into_iter().chain(left).flatten();
        if texts.any(|text| in_open_line(text, anchor)) {
            correction.anchor = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decay_render::{
        escape_xml_content, render_history_segment_at_tier, render_owned_rows,
        render_rows as render_borrowed_rows,
    };
    use proptest::prelude::*;

    const WAITING: &str = "Waiting on user (release.server-steps): Shared checklist or own file?";
    const DECIDED: &str = "Decided (release.server-steps): The user chose a separate file.";
    const CONSTRAINT: &str = "Constraint (policy.measurement-fixes): No bug fixes during the run.";
    const LIFTED: &str =
        "Unconfirmed lift (policy.measurement-fixes): The user wants each bug fixed now.";

    /// The rows of `segments` as the rows above the baseline render them, after checking that
    /// the baseline's owned rows render the same text at every tier.
    fn render_rows(
        segments: &[StoredHistorySegment],
        temporal_awareness: bool,
    ) -> Vec<DecayRenderHistorySegment> {
        let borrowed = render_borrowed_rows(segments, temporal_awareness);
        let owned = render_owned_rows(segments.to_vec(), temporal_awareness);
        for tier in 1..=4 {
            let at_tier = |rows: &[DecayRenderHistorySegment]| -> Vec<String> {
                rows.iter()
                    .map(|row| render_history_segment_at_tier(row, tier))
                    .collect()
            };
            assert_eq!(at_tier(&borrowed), at_tier(&owned), "tier {tier}");
        }
        borrowed
    }

    /// The rows of `segments` with no correction.
    fn rows(segments: &[StoredHistorySegment]) -> impl Iterator<Item = DecayRenderHistorySegment> {
        owned_rows(segments.to_vec(), &mut [])
    }

    /// A claim for `key` anchored on `anchor`.
    fn claim(key: &str, anchor: Option<&str>) -> Claim {
        Claim {
            key: key.into(),
            value: "v".into(),
            ordinal: 1,
            anchor: anchor.map(str::to_owned),
            said: None,
        }
    }

    /// A claim on [`LIFTED`] as the fold stores it, with the user's words.
    fn lift() -> Claim {
        Claim {
            said: Some("go on".into()),
            ..claim("policy.measurement-fixes", Some(LIFTED))
        }
    }

    /// The line that lists the words of [`lift`] beside a constraint.
    const TOLD: &str =
        "[corrections: policy.measurement-fixes = later, the user said: \"go on\" @1]";

    /// The same beside a constraint of the row that has the lift.
    fn told_in_its_row() -> String {
        TOLD.replace("later, ", "")
    }

    /// What each row shows at `tier` below its heading, the corrections line included.
    fn shown(segments: &[StoredHistorySegment], tier: u8) -> Vec<String> {
        (render_rows(segments, false).iter())
            .map(|row| {
                let text = render_history_segment_at_tier(row, tier);
                text.split_once('\n')
                    .map_or("", |(_, body)| body)
                    .to_owned()
            })
            .collect()
    }

    /// A stored row whose four tiers hold `tiers` and that stores `claims`.
    fn row(sequence: i64, tiers: [&str; 4], claims: Vec<Claim>) -> StoredHistorySegment {
        let [p1, p2, p3, p4] = tiers.map(str::to_owned);
        StoredHistorySegment {
            sequence,
            start_message: sequence * 10,
            end_message: sequence * 10 + 9,
            title: format!("row {sequence}"),
            content: p1.clone(),
            p1: Some(p1),
            p2: Some(p2),
            p3: Some(p3),
            p4: Some(p4),
            importance: 50,
            claims,
            ..StoredHistorySegment::default()
        }
    }

    /// A row whose `p1`, `p2` and `p3` all hold `text`.
    fn same(sequence: i64, text: &str, claims: Vec<Claim>) -> StoredHistorySegment {
        row(sequence, [text, text, text, ""], claims)
    }

    /// The `p1` each row renders.
    fn p1s(segments: &[StoredHistorySegment]) -> Vec<String> {
        rows(segments)
            .map(|row| row.p1.unwrap_or_default())
            .collect()
    }

    #[test]
    fn a_status_line_needs_a_prefix_a_key_in_parentheses_and_text() {
        assert_eq!(
            status_line(WAITING),
            Some((Status::Waiting, "release.server-steps"))
        );
        assert_eq!(
            status_line(&format!("  - {CONSTRAINT}")),
            Some((Status::Constraint, "policy.measurement-fixes"))
        );
        assert_eq!(
            status_line(&format!("* {DECIDED}")),
            Some((Status::Decided, "release.server-steps"))
        );
        assert_eq!(
            status_line(LIFTED),
            Some((Status::Unconfirmed, "policy.measurement-fixes"))
        );
        assert_eq!(
            status_line("Lifted (policy.fixes): Each bug is fixed."),
            Some((Status::Lifted, "policy.fixes"))
        );
        // One bullet, with any space after it.
        assert_eq!(
            status_line(&format!("-   {DECIDED}")),
            Some((Status::Decided, "release.server-steps"))
        );
        let long = "release.".repeat(9);
        for key in [
            "A.b",
            "nodot",
            "release server steps",
            "выпуск.шаги",
            "fn(x)",
            " ",
            "",
            long.as_str(),
        ] {
            for (prefix, status) in PREFIXES {
                assert_eq!(
                    status_line(&format!("{prefix}{key}): text")),
                    Some((status, key)),
                    "{prefix}{key}"
                );
            }
        }
        assert_eq!(
            status_line("Decided (a.b): the call f(x): returns"),
            Some((Status::Decided, "a.b"))
        );
        for line in [
            "- - Waiting on user (a.b): two bullets",
            "I am Waiting on user (a.b): not a line start",
            "Waiting on user (a.b):   ",
            "Waiting on user (a.b) no colon",
            "Waiting on user: no parentheses",
            "Lifted (see the note\nDecided (a.b): a key across two lines",
            "**Waiting on user (a.b): emphasised**",
            "1. Waiting on user (a.b): numbered",
        ] {
            assert_eq!(status_line(line), None, "{line}");
        }
    }

    /// `status_line` accepts these keys; `is_claim_key` rejects them.
    fn free_keys() -> [String; 6] {
        [
            "Release.ServerSteps".to_owned(),
            "release server steps".to_owned(),
            format!("release.{}", "server-steps-".repeat(6)),
            "выпуск.шаги".to_owned(),
            "steps".to_owned(),
            String::new(),
        ]
    }

    #[test]
    fn a_waiting_line_ages_by_position_whatever_its_key_holds() {
        for key in free_keys() {
            assert!(
                !crate::history_summarizer_citations::is_claim_key(&key),
                "{key}"
            );
            let waiting = format!("Waiting on user ({key}): Shared checklist or own file?");
            let asked = row(
                1,
                [
                    &format!("I drafted the steps.\n{waiting}"),
                    &format!("- {waiting}\nSteps drafted."),
                    &waiting,
                    "",
                ],
                vec![],
            );
            let newest = render_rows(std::slice::from_ref(&asked), false);
            for tier in [1, 2, 3] {
                assert!(
                    render_history_segment_at_tier(&newest[0], tier).contains(&waiting),
                    "{key} tier {tier}"
                );
            }
            let followed = render_rows(&[asked, same(2, "Later work.", vec![])], false);
            assert_eq!(
                [1, 2, 3].map(|tier| render_history_segment_at_tier(&followed[0], tier)),
                [
                    "## 10-19 \u{b7} row 1\nI drafted the steps.",
                    "## 10-19 \u{b7} row 1\nSteps drafted.",
                    "## 10-19 \u{b7} row 1",
                ],
                "{key}"
            );
        }
    }

    #[test]
    fn a_settling_line_settles_the_waiting_lines_that_carry_its_exact_key() {
        let waiting = |key: &str| format!("Waiting on user ({key}): Shared checklist or own file?");
        let decided = |key: &str| format!("Decided ({key}): The user chose a separate file.");
        let newest = |tiers: [&str; 4]| rows(&[row(1, tiers, vec![])]).next().unwrap();
        for key in free_keys().into_iter().filter(|key| !key.is_empty()) {
            let p1 = format!("{}\nThe user answered.\n{}", waiting(&key), decided(&key));
            let answered = newest([&p1, &waiting(&key), "", ""]);
            assert_eq!(
                answered.p1.as_deref(),
                Some(format!("The user answered.\n{}", decided(&key)).as_str()),
                "{key}"
            );
            assert_eq!(answered.p2.as_deref(), Some(" "), "{key}");
            let lower = format!("{}\n{}", waiting(&key), decided(&key));
            assert_eq!(
                newest(["Narrative.", &lower, "", ""]).p2.as_deref(),
                Some(decided(&key).as_str()),
                "{key}"
            );
        }
        for (asked, settled) in [
            ("Release.ServerSteps", "release.serversteps"),
            ("release.server-steps", "Release.Server-Steps"),
            ("release server steps", "release  server steps"),
            ("release.server-steps", "release.server-steps-2"),
            ("release.server-steps", " release.server-steps"),
            ("release.server-steps ", "release.server-steps"),
            ("", ""),
            (" ", " "),
        ] {
            let text = format!("{}\n{}", waiting(asked), decided(settled));
            let rendered = newest([&text, &text, "", ""]);
            assert_eq!(
                [rendered.p1.as_deref(), rendered.p2.as_deref()],
                [Some(text.as_str()); 2],
                "{asked:?} {settled:?}"
            );
        }
        let open = waiting("Release Notes");
        let mixed = format!("{WAITING}\n{open}\n{DECIDED}");
        assert_eq!(
            p1s(&[same(1, &mixed, vec![])]),
            [format!("{open}\n{DECIDED}")]
        );
        assert_eq!(
            p1s(&[same(1, &mixed, vec![]), same(2, "Later work.", vec![])])[0],
            DECIDED
        );
    }

    #[test]
    fn a_constraint_whose_key_lies_outside_the_claim_grammar_stands() {
        let set = "Constraint (Policy.MeasurementFixes): No bug fixes during the run.";
        let on = |key: &str, line: &str| Claim {
            said: Some("go on".into()),
            ..claim(key, Some(line))
        };
        let lifted = "Unconfirmed lift (Policy.MeasurementFixes): Each bug is fixed now.";
        let claims = vec![on("policy.measurementfixes", lifted)];
        for tier in [1, 2, 3] {
            let rows = [same(1, set, vec![]), same(2, lifted, claims.clone())];
            assert_eq!(shown(&rows, tier)[0], set);
        }
        let lifted_in_grammar = "Unconfirmed lift (policy.measurementfixes): Each bug is fixed.";
        let claims = vec![on("policy.measurementfixes", lifted_in_grammar)];
        assert_eq!(
            shown(
                &[same(1, set, vec![]), same(2, lifted_in_grammar, claims)],
                1
            )[0],
            set
        );
        let spaced = "Constraint ( policy.measurement-fixes): No bug fixes during the run.";
        let both = format!("{spaced}\n{CONSTRAINT}");
        assert_eq!(
            shown(&[same(1, spaced, vec![]), same(2, LIFTED, vec![lift()])], 1)[0],
            spaced
        );
        assert_eq!(
            shown(&[same(1, &both, vec![]), same(2, LIFTED, vec![lift()])], 1)[0],
            format!("{both}\n{TOLD}")
        );
        let port = |ordinal| Claim {
            ordinal,
            ..claim("db.port", Some("port 5432"))
        };
        let closed = "Constraint (DB Port): Keep port 5432 closed.";
        let rendered = render_rows(
            &[
                same(1, closed, vec![port(1)]),
                same(2, "Port moved.", vec![port(21)]),
            ],
            false,
        );
        assert_eq!(
            render_history_segment_at_tier(&rendered[0], 1),
            format!("## 10-19 \u{b7} row 1\n{closed}\n[corrections: db.port = v @21]")
        );
    }

    #[test]
    fn a_waiting_line_renders_only_in_the_newest_tiered_row() {
        let asked = same(1, &format!("I drafted the steps.\n{WAITING}"), vec![]);
        // Alone, the question is open at the end of the newest segment.
        assert_eq!(
            p1s(std::slice::from_ref(&asked)),
            [format!("I drafted the steps.\n{WAITING}")]
        );
        // A later segment holds the answer, passes over the question, or raises it again; the
        // older line leaves in each case and the newer segment speaks for the item.
        for later in [
            format!("{DECIDED}\nI split the file."),
            "The user asked for the changelog instead.".to_owned(),
            format!("I raised the file question again.\n{WAITING}"),
        ] {
            assert_eq!(
                p1s(&[asked.clone(), same(2, &later, vec![])]),
                ["I drafted the steps.".to_owned(), later]
            );
        }
    }

    #[test]
    fn the_newest_segment_answers_its_own_waiting_line() {
        // `p1` ends the key with the decision, so the waiting line leaves every tier, wherever a
        // tier puts it.
        let p1 = format!("{WAITING}\nThe user answered.\n{DECIDED}");
        let p2 = format!("{DECIDED}\n{WAITING}");
        let answered = row(1, [&p1, &p2, WAITING, WAITING], vec![]);
        let rendered: Vec<DecayRenderHistorySegment> = rows(&[answered]).collect();
        assert_eq!(
            rendered[0].p1.as_deref(),
            Some(format!("The user answered.\n{DECIDED}").as_str())
        );
        assert_eq!(rendered[0].content, rendered[0].p1.clone().unwrap());
        assert_eq!(rendered[0].p2.as_deref(), Some(DECIDED));
        // A tier that held the waiting line alone keeps one space and renders the heading alone.
        assert_eq!(rendered[0].p3.as_deref(), Some(" "));
        assert_eq!(rendered[0].p4.as_deref(), Some(" "));
        assert_eq!(
            render_history_segment_at_tier(&rendered[0], 3),
            "## 10-19 · row 1"
        );

        // Asked, answered, and asked again: the last line of `p1` leaves the key open, and the
        // line the decision follows leaves its tier.
        let p1 = format!("{WAITING}\n{DECIDED}\nThe file moved.\n{WAITING}");
        let asked_again = row(1, [&p1, "", "", ""], vec![]);
        assert_eq!(
            p1s(&[asked_again]),
            [format!("{DECIDED}\nThe file moved.\n{WAITING}")]
        );

        // A lower tier settles a key that `p1` leaves unstated; the last settling line of the
        // tier decides for every waiting line before it.
        let lower = row(
            1,
            [
                "Narrative.",
                &format!("{DECIDED}\n{WAITING}\n{DECIDED}"),
                "",
                "",
            ],
            vec![],
        );
        let rendered: Vec<DecayRenderHistorySegment> = rows(&[lower]).collect();
        assert_eq!(
            rendered[0].p2.as_deref(),
            Some(format!("{DECIDED}\n{DECIDED}").as_str())
        );
    }

    #[test]
    fn a_constraint_lists_the_words_of_a_lift_that_a_later_row_stores() {
        let text = format!("{CONSTRAINT}\nBaseline measured.");
        let set = same(1, &text, vec![]);
        let other = same(2, "Unrelated work.", vec![]);
        let lifted = format!("{LIFTED}\nI opened two PRs.");
        for tier in [1, 2, 3] {
            // The constraint stands in an old segment, in every tier, whatever follows it.
            assert_eq!(shown(&[set.clone(), other.clone()], tier)[0], text);
            let lifting = same(3, &lifted, vec![lift()]);
            let rows = shown(&[set.clone(), other.clone(), lifting], tier);
            assert_eq!(
                rows,
                [&format!("{text}\n{TOLD}"), "Unrelated work.", &lifted]
            );
        }
    }

    #[test]
    fn a_claim_without_her_words_stands_beside_no_constraint() {
        let set = same(1, CONSTRAINT, vec![]);
        let decided = "Decided (policy.measurement-fixes): The user confirmed the rule stays.";
        for (later, claims) in [
            // A lifted line whose claim validation dropped.
            (LIFTED, vec![]),
            // A claim under another key.
            (LIFTED, vec![claim("policy.other", Some(LIFTED))]),
            // A claim with the key whose anchor is other text of the segment, or absent.
            (
                LIFTED,
                vec![claim("policy.measurement-fixes", Some("each bug fixed"))],
            ),
            (LIFTED, vec![claim("policy.measurement-fixes", None)]),
            // A claim with the key anchored on another key's lifted line, or on running text
            // that names the lifted form.
            (
                LIFTED,
                vec![claim(
                    "policy.measurement-fixes",
                    Some("Lifted (policy.other): Another rule is lifted."),
                )],
            ),
            (
                LIFTED,
                vec![claim(
                    "policy.measurement-fixes",
                    Some("Note that Lifted (policy.measurement-fixes): is not the case."),
                )],
            ),
            // A claim with the key whose anchor holds the lifted line beside another line.
            (
                LIFTED,
                vec![claim(
                    "policy.measurement-fixes",
                    Some(&format!("Measured.\n{LIFTED}")),
                )],
            ),
            (
                LIFTED,
                vec![claim(
                    "policy.measurement-fixes",
                    Some(&format!("{LIFTED}\nI opened two PRs.")),
                )],
            ),
            // The constraint's own claim, restated in a later segment.
            (
                CONSTRAINT,
                vec![claim("policy.measurement-fixes", Some(CONSTRAINT))],
            ),
            // A decision under the constraint's key.
            (
                decided,
                vec![claim("policy.measurement-fixes", Some(decided))],
            ),
        ] {
            let rendered = shown(&[set.clone(), same(2, later, claims.clone())], 1);
            assert_eq!(rendered, [CONSTRAINT, later], "{claims:?}");
        }
        // The claim lifts from the row that stores it: a lifted line in one row and the claim's
        // key on unrelated text in another leave the constraint standing.
        let unclaimed = same(2, LIFTED, vec![]);
        let elsewhere = same(
            3,
            "Later work.",
            vec![claim("policy.measurement-fixes", Some("Later work."))],
        );
        assert_eq!(shown(&[set, unclaimed, elsewhere], 1)[0], CONSTRAINT);
    }

    #[test]
    fn a_segment_lists_its_own_lift_where_that_stands_behind_the_constraint() {
        let set_then_lifted = format!("{CONSTRAINT}\nMeasured.\n{LIFTED}");
        let own = |claims| row(1, [&set_then_lifted, CONSTRAINT, CONSTRAINT, ""], claims);
        for (tier, text) in [(1, &*set_then_lifted), (2, CONSTRAINT), (3, CONSTRAINT)] {
            let told = format!("{text}\n{}", told_in_its_row());
            assert_eq!(shown(&[own(vec![lift()])], tier), [told]);
            // The same lines with no stored lift claim.
            assert_eq!(shown(&[own(vec![])], tier), [text]);
        }
        // Lifted and then set again in one segment: the lift is told beside the constraint of an
        // older segment alone.
        let lifted_then_set = format!("{LIFTED}\n{CONSTRAINT}");
        let older = format!("Older.\n{CONSTRAINT}");
        assert_eq!(
            shown(
                &[
                    same(1, &older, vec![]),
                    same(2, &lifted_then_set, vec![lift()])
                ],
                1
            ),
            [format!("{older}\n{TOLD}"), lifted_then_set]
        );
        // Set, lifted, set again and lifted once more, by two claims: the second alone stands behind it.
        // A build that drops no words where the constraint is set again lists the first as well.
        let again = format!("{LIFTED} Once more.");
        let second = Claim {
            ordinal: 9,
            anchor: Some(again.clone()),
            ..lift()
        };
        let twice = format!("{CONSTRAINT}\n- {LIFTED}\n{CONSTRAINT}\n* {again}");
        assert_eq!(
            shown(&[same(1, &twice, vec![lift(), second])], 1),
            [format!(
                "{twice}\n{}",
                told_in_its_row().replace("@1", "@9")
            )]
        );
        // Words of the user's on no line of a lift, as those that set the constraint, are not behind it.
        let setting = Claim {
            anchor: Some(CONSTRAINT.into()),
            ..lift()
        };
        assert_eq!(
            shown(&[same(1, CONSTRAINT, vec![setting])], 1),
            [CONSTRAINT]
        );
    }

    /// A later claim under the key without words of the user's, as one that cites a tool's output, takes none of hers away
    /// and is no value of the rule: not at the constraint, not in another sentence that the key has, and not behind her
    /// lift. Her own words stand there without a `Lifted` line too. A build that takes the newest claim for the rule's
    /// value, as the daemon did, fails the first assertion, and one that guards the constraint's row alone the last.
    #[test]
    fn a_claim_without_her_words_takes_nothing_from_a_rule_and_gives_it_no_value() {
        let text = format!("{CONSTRAINT}\nMeasured.\n{LIFTED}");
        let of_a_tool = |value: &str| Claim {
            value: value.into(),
            ordinal: 30,
            ..claim("policy.measurement-fixes", Some("The tool was read."))
        };
        let read = same(3, "The tool was read.", vec![of_a_tool("fix each bug")]);
        for first in [vec![lift()], vec![]] {
            let told = match first.is_empty() {
                true => text.clone(),
                false => format!("{text}\n{}", told_in_its_row()),
            };
            let rows = [same(1, &text, first), read.clone()];
            assert_eq!(shown(&rows, 1), [&*told, "The tool was read."]);
        }
        let hers = Claim {
            said: Some("do not fix each bug".into()),
            ..of_a_tool("fix each bug")
        };
        let narrative = "The user keeps the fixes out.";
        let stated = Claim {
            said: Some("keep them out".into()),
            ..claim("policy.measurement-fixes", Some(narrative))
        };
        let rows = |last| {
            [
                same(1, CONSTRAINT, vec![]),
                same(2, narrative, vec![stated.clone()]),
                same(3, "The tool was read.", vec![last]),
            ]
        };
        let entry = |words: &str, ordinal| {
            format!("policy.measurement-fixes = later, the user said: \"{words}\" @{ordinal}")
        };
        let [kept, denied] = [entry("keep them out", 1), entry("do not fix each bug", 30)];
        assert_eq!(
            shown(&rows(hers), 1)[0],
            format!("{CONSTRAINT}\n[corrections: {kept}; {denied}]")
        );
        assert_eq!(
            shown(&rows(of_a_tool("fix each bug")), 1)[..2],
            [
                format!("{CONSTRAINT}\n[corrections: {kept}]"),
                narrative.to_owned()
            ]
        );
    }

    /// Nine words of the user's in nine rows: the newest eight stand at her rule, in the order of their messages, and only
    /// in a tier that states it. A build without a bound lists the first as well, one that keeps the oldest lists it in the
    /// place of the last, and one that lists them by the row alone shows them at the tier without the rule.
    #[test]
    fn a_rule_has_the_newest_eight_words_behind_it_where_it_is_stated() {
        let mut segments = vec![row(
            1,
            [CONSTRAINT, CONSTRAINT, CONSTRAINT, "Measured."],
            vec![],
        )];
        segments.extend((2..=10).map(|at| {
            let said = Claim {
                ordinal: at,
                ..lift()
            };
            same(at, LIFTED, vec![said])
        }));
        let listed: Vec<String> = shown(&segments, 1)[0]
            .split('@')
            .skip(1)
            .map(|entry| entry.split([';', ']']).next().unwrap().to_owned())
            .collect();
        assert_eq!(listed, ["3", "4", "5", "6", "7", "8", "9", "10"]);
        assert_eq!(shown(&segments, 4)[0], "Measured.");
    }

    /// A row of an earlier build: the line keeps its `Lifted` form, and its claim has the cited words alone, which are
    /// shown as a part of what the user said. One on the line of another key shows nothing.
    #[test]
    fn a_lift_of_an_earlier_build_is_told_by_the_words_it_cites() {
        let lifted = "Lifted (policy.measurement-fixes): The user wants each bug fixed now.";
        let stored = |key: &str| same(2, lifted, vec![claim(key, Some(lifted))]);
        let rows = |key| [same(1, CONSTRAINT, vec![]), stored(key)];
        assert_eq!(
            shown(&rows("policy.measurement-fixes"), 1),
            [
                &format!("{CONSTRAINT}\n{}", TOLD.replace("go on", "…v…")),
                lifted
            ]
        );
        assert_eq!(shown(&rows("policy.other"), 1), [CONSTRAINT, lifted]);
    }

    #[test]
    fn a_constraint_set_again_after_its_lift_stands_alone() {
        let first = format!("First.\n{CONSTRAINT}");
        let rows = [
            same(1, &first, vec![]),
            same(2, LIFTED, vec![lift()]),
            same(3, CONSTRAINT, vec![]),
        ];
        assert_eq!(
            shown(&rows, 1),
            [&format!("{first}\n{TOLD}"), LIFTED, CONSTRAINT]
        );
    }

    #[test]
    fn a_key_that_only_a_lower_tier_states_follows_a_later_lift() {
        for (tier, tiers) in [
            (2, ["Measured.", CONSTRAINT, "", ""]),
            (3, ["Measured.", "", CONSTRAINT, ""]),
            (4, ["Measured.", "", "", CONSTRAINT]),
        ] {
            let rows = [row(1, tiers, vec![]), same(2, LIFTED, vec![lift()])];
            assert_eq!(shown(&rows, tier)[0], format!("{CONSTRAINT}\n{TOLD}"));
        }
    }

    #[test]
    fn a_row_loaded_with_its_claims_alone_lifts_an_older_constraint() {
        let set = same(1, &format!("Measured.\n{CONSTRAINT}"), vec![]);
        // The bounded read loads an archived row past its window as sequence, importance and
        // claims; the full read loads its text too. Both tell the lift beside the constraint.
        let textless = StoredHistorySegment {
            sequence: 2,
            importance: 20,
            claims: vec![lift()],
            ..StoredHistorySegment::default()
        };
        let newest = same(3, "Later work.", vec![]);
        for lifting in [textless.clone(), same(2, LIFTED, vec![lift()])] {
            assert_eq!(
                shown(&[set.clone(), lifting, newest.clone()], 1)[0],
                format!("Measured.\n{CONSTRAINT}\n{TOLD}")
            );
        }
        // A row between them that set the constraint again is read without that line, and the words stand so
        // as in the full read. A build that ends them at a constraint set again shows none in the second.
        for p1 in [None, Some(CONSTRAINT.to_owned())] {
            let again = StoredHistorySegment {
                p1,
                ..textless.clone()
            };
            let lifting = StoredHistorySegment {
                sequence: 3,
                ..textless.clone()
            };
            let rows = [set.clone(), again, lifting, same(4, "Later work.", vec![])];
            let twice = TOLD.replace(
                "[corrections: ",
                "[corrections: policy.measurement-fixes = later, the user said: \"go on\" @1; ",
            );
            assert_eq!(
                shown(&rows, 1)[0],
                format!("Measured.\n{CONSTRAINT}\n{twice}")
            );
        }
    }

    #[test]
    fn legacy_and_archive_rows_keep_their_text_and_leave_a_waiting_line_in_place() {
        let asked = same(1, &format!("I drafted the steps.\n{WAITING}"), vec![]);
        let mut legacy = same(2, WAITING, vec![]);
        legacy.legacy = 1;
        let mut archive = same(3, WAITING, vec![]);
        archive.episode_type = Some(memory_store::ARCHIVE_EPISODE_TYPE.to_owned());
        archive.content = String::new();
        assert!(archive.is_archive());
        let rendered: Vec<DecayRenderHistorySegment> =
            rows(&[asked.clone(), legacy.clone(), archive.clone()]).collect();
        assert_eq!(
            rendered[0].p1.as_deref(),
            Some(format!("I drafted the steps.\n{WAITING}").as_str())
        );
        // A summarized segment after them ages the waiting line, and the legacy and archive rows
        // keep their own text beside it.
        let later = same(4, "Later work.", vec![]);
        let rendered: Vec<DecayRenderHistorySegment> =
            rows(&[asked, legacy, archive, later]).collect();
        assert_eq!(rendered[0].p1.as_deref(), Some("I drafted the steps."));
        assert_eq!(rendered[1].content, WAITING);
        assert_eq!(rendered[1].p1.as_deref(), Some(WAITING));
        assert_eq!(rendered[2].p1.as_deref(), Some(WAITING));
    }

    #[test]
    fn a_lift_claim_counts_on_a_summarized_segment_only() {
        let set = same(1, &format!("Measured.\n{CONSTRAINT}"), vec![]);
        let mut legacy = same(2, LIFTED, vec![lift()]);
        legacy.legacy = 1;
        let mut archive = same(2, LIFTED, vec![lift()]);
        archive.episode_type = Some(memory_store::ARCHIVE_EPISODE_TYPE.to_owned());
        archive.content = String::new();
        for other in [legacy, archive] {
            assert_eq!(
                shown(&[set.clone(), other], 1)[0],
                format!("Measured.\n{CONSTRAINT}")
            );
        }
    }

    #[test]
    fn a_newer_segment_loaded_without_its_tiers_ages_a_waiting_line_and_keeps_its_own_text() {
        let asked = same(1, &format!("I drafted the steps.\n{WAITING}"), vec![]);
        // A row the bounded read loads as its claims alone, and a row whose `p1` is blank.
        let textless = StoredHistorySegment {
            sequence: 2,
            ..StoredHistorySegment::default()
        };
        let mut blank = same(2, WAITING, vec![]);
        blank.p1 = Some(String::new());
        for newer in [textless, blank] {
            let flat_tier = newer.p2.clone();
            let rendered: Vec<DecayRenderHistorySegment> = rows(&[asked.clone(), newer]).collect();
            assert_eq!(rendered[0].p1.as_deref(), Some("I drafted the steps."));
            assert_eq!(rendered[1].p2, flat_tier);
        }
    }

    #[test]
    fn a_row_whose_p1_empties_still_renders_its_tiers_and_its_corrections() {
        let narrative = format!("{WAITING}\nBaseline measured.");
        let asked = row(
            1,
            [WAITING, &narrative, &narrative, ""],
            vec![claim("release.server-steps", Some(WAITING))],
        );
        let answering = Claim {
            value: "own file".into(),
            ordinal: 21,
            ..claim("release.server-steps", Some(DECIDED))
        };
        let rows = [asked, same(2, DECIDED, vec![answering])];
        let footer = "[corrections: release.server-steps = own file @21]";
        assert_eq!(shown(&rows, 1)[0], footer);
        for tier in [2, 3] {
            assert_eq!(
                shown(&rows, tier)[0],
                format!("Baseline measured.\n{footer}")
            );
        }
    }

    #[test]
    fn a_tier_the_row_stores_no_text_for_renders_the_denser_tier_retirement_leaves() {
        let heading = "## 10-19 \u{b7} row 1";
        let later = same(2, "Later work.", vec![]);
        let missing = |p2: &str, p3: Option<&str>| {
            let mut set = row(1, ["Baseline measured in detail.", p2, "", ""], vec![]);
            set.p3 = p3.map(str::to_owned);
            set.p4 = None;
            render_rows(&[set, later.clone()], false).remove(0)
        };
        // The tier the missing ones fall back to held the waiting line alone: all render the
        // heading, and the missing tiers stay missing.
        for p3 in [None, Some("")] {
            let rendered = missing(WAITING, p3);
            assert_eq!(rendered.p4, None);
            for tier in [2, 3, 4] {
                assert_eq!(render_history_segment_at_tier(&rendered, tier), heading);
            }
        }
        // It keeps its other lines, and the missing tiers render them.
        let rendered = missing(&format!("{WAITING}\nBaseline measured."), None);
        for tier in [2, 3, 4] {
            assert_eq!(
                render_history_segment_at_tier(&rendered, tier),
                format!("{heading}\nBaseline measured.")
            );
        }
    }

    #[test]
    fn a_claim_that_would_splice_into_a_standing_open_line_lists_beside_it() {
        let decided = "Decided (policy.measurement-fixes): The user confirmed the rule stays.";
        let later = Claim {
            value: "keep that rule".into(),
            said: Some("keep that rule".into()),
            ordinal: 21,
            ..claim("policy.measurement-fixes", Some(decided))
        };
        let narrative = "Baseline measured on port 5432.";
        // Anchors on the whole constraint line, on part of it, and across the line before it.
        for anchor in [
            CONSTRAINT.to_owned(),
            "No bug fixes".to_owned(),
            format!("port 5432.\n{CONSTRAINT}"),
        ] {
            let own = claim("policy.measurement-fixes", Some(&anchor));
            let set = same(1, &format!("{narrative}\n{CONSTRAINT}"), vec![own]);
            let rendered = render_rows(&[set, same(2, decided, vec![later.clone()])], false);
            for tier in [1, 2, 3] {
                assert_eq!(
                    render_history_segment_at_tier(&rendered[0], tier),
                    format!(
                        "## 10-19 \u{b7} row 1\n{narrative}\n{CONSTRAINT}\n\
                         [corrections: policy.measurement-fixes = later, the user said: \
                         \"keep that rule\" @21]"
                    ),
                    "{anchor}"
                );
            }
        }

        // A claim under another key whose words stand in the narrative still splices there, and
        // one whose words stand in the waiting line of the newest segment lists beside it.
        let port = |sequence, anchor: &str| Claim {
            ordinal: sequence,
            ..claim("db.port", Some(anchor))
        };
        let asked = "Waiting on user (db.port-move): Move the database off port 5432?";
        let rendered = render_rows(
            &[
                same(1, narrative, vec![port(1, "port 5432")]),
                same(2, asked, vec![port(2, "port 5432")]),
                same(3, asked, vec![port(3, "port 5432"), port(4, "port 5432")]),
            ],
            false,
        );
        assert_eq!(
            render_history_segment_at_tier(&rendered[0], 1),
            "## 10-19 \u{b7} row 1\nBaseline measured on [corrected @4: db.port = v]."
        );
        assert_eq!(
            render_history_segment_at_tier(&rendered[2], 1),
            format!("## 30-39 \u{b7} row 3\n{asked}\n[corrections: db.port = v @4]")
        );
    }

    /// The words a fold adds to the line of a refused lift are no place for a correction.
    #[test]
    fn a_correction_that_first_touches_a_refused_lifts_line_lists_on_the_footer() {
        let refused = "Unconfirmed lift (policy.measurement-fixes): A tool says the rule ended.";
        let stated = |key, ordinal, anchor| Claim {
            ordinal,
            ..claim(key, anchor)
        };
        let newer = vec![
            stated("deploy.state", 2, None),
            stated("deploy.place", 2, None),
        ];
        let later = same(2, "Rolled back.", newer);
        // The line bare and with each bullet, ahead of the sentence both claims anchor on. Words
        // that stand in that sentence alone still take their correction in place.
        for bullet in ["", "- ", "* "] {
            let text = format!("{bullet}{refused}\nThe deploy is confirmed.");
            let claims = vec![
                stated("deploy.state", 1, Some("confirmed")),
                stated("deploy.place", 1, Some("The deploy")),
            ];
            let rendered = render_rows(&[same(1, &text, claims), later.clone()], false);
            let corrected = "[corrected @2: deploy.place = v] is confirmed.";
            for tier in [1, 2, 3] {
                assert_eq!(
                    render_history_segment_at_tier(&rendered[0], tier),
                    format!(
                        "## 10-19 \u{b7} row 1\n{bullet}{refused}\n{corrected}\n\
                         [corrections: deploy.state = v @2]"
                    )
                );
            }
        }
    }

    #[test]
    fn a_correction_anchored_on_a_retired_line_lists_on_the_footer() {
        // The claim's words stand in the waiting line and again in the narrative after it.
        let asked = "Waiting on user (db.port-move): Move the database off port 5432?";
        let port = |ordinal| Claim {
            ordinal,
            ..claim("db.port", Some("port 5432"))
        };
        let first = same(
            1,
            &format!("{asked}\nThe tests use port 5432."),
            vec![port(1)],
        );
        let rendered = render_rows(&[first, same(2, "Port moved.", vec![port(21)])], false);
        assert_eq!(
            render_history_segment_at_tier(&rendered[0], 1),
            "## 10-19 \u{b7} row 1\nThe tests use port 5432.\n[corrections: db.port = v @21]"
        );
    }

    /// Two texts that differ in a secret alone, and what both are shown as.
    fn alike() -> ([String; 2], &'static str) {
        let secret = crate::served_text::tests::secret();
        let stored = ["", "8"].map(|end| format!("GPG_PASSPHRASE={secret}{end} set"));
        (stored, "GPG_PASSPHRASE=<REDACTED:password> set")
    }

    #[test]
    fn a_correction_whose_span_holds_a_mark_lists_on_the_footer() {
        let ([one, two], shown) = alike();
        let p1 = |[one, two]: [&str; 2]| {
            format!("Staging runs with {one}.\nProduction runs with {two}.\nThe port is 5432.")
        };
        let claims = |[production, port]: [Option<&str>; 2]| {
            vec![claim("db.production", production), claim("db.port", port)]
        };
        let port = "[corrected @1: db.port = v]";
        // Stored with the secrets, and with the marks of a build that knew them.
        for (texts, anchor) in [([&*one, &*two], &*two), ([shown, shown], shown)] {
            let first = same(1, &p1(texts), claims([Some(anchor), Some("5432")]));
            let rendered = render_rows(&[first, same(2, "Both moved.", claims([None; 2]))], false);
            assert_eq!(
                render_history_segment_at_tier(&rendered[0], 1),
                format!(
                    "## 10-19 \u{b7} row 1\n{}\n[corrections: db.production = v @1]",
                    escape_xml_content(&p1([shown, shown])).replace("5432", port)
                )
            );
        }
    }

    #[test]
    fn a_waiting_line_is_settled_by_the_key_that_it_was_stored_with() {
        let ([one, two], shown) = alike();
        let waiting = |key: &str| format!("Waiting on user ({key}): Which one?");
        let decided = |key: &str| format!("Decided ({key}): The old one.");
        let text = [waiting(&one), waiting(&two), decided(&two)].join("\n");
        let left = [waiting(shown), decided(shown)].join("\n");
        assert_eq!(p1s(&[same(1, &text, vec![])]), std::slice::from_ref(&left));
        // A mark in the stored key does not tell which item it names.
        assert_eq!(p1s(&[same(1, &left, vec![])]), [left]);
    }

    /// The secret in the anchor changes nothing of what the anchor says.
    #[test]
    fn a_lift_whose_words_hold_a_secret_is_told_beside_its_constraint() {
        let ([one, _], masked) = alike();
        let lifted = |what: &str| format!("{LIFTED} It runs with {what}.");
        let words = lifted(&one);
        let lifting = Claim {
            anchor: Some(words.clone()),
            ..lift()
        };
        let set = format!("{CONSTRAINT}\nThe run began.");
        let segments = [same(1, &set, vec![]), same(2, &words, vec![lifting])];
        assert_eq!(p1s(&segments), [set.clone(), lifted(masked)]);
        assert_eq!(shown(&segments, 1)[0], format!("{set}\n{TOLD}"));
    }

    #[test]
    fn a_correction_splices_where_its_first_occurrence_touches_no_open_line() {
        let heading = "## 10-19 \u{b7} row 1";
        let freeze = "Constraint (policy.freeze): Freeze the schema!";
        let p1 = format!(
            "Line one of the narrative.\nSecond narrative line.\nThird narrative line.\n\
             The server listens on port 5432\n{freeze}\nport 9 starts here.\n{DECIDED}\n\
             Freeze and port 5432 again."
        );
        // Row 1 stores a claim anchored on `anchor`, and row 2 supersedes it.
        let corrected = |tiers: [&str; 4], anchor: &str| {
            let port = |ordinal| Claim {
                ordinal,
                ..claim("db.port", Some(anchor))
            };
            let first = row(1, tiers, vec![port(1)]);
            render_rows(&[first, same(2, "Port moved.", vec![port(21)])], false).remove(0)
        };
        let marker = "[corrected @21: db.port = v]";
        let footer = "[corrections: db.port = v @21]";

        // Occurrences in the narrative before the open line, after it, and in a settling line.
        for anchor in ["port 5432", "port 9", "separate file"] {
            assert_eq!(
                render_history_segment_at_tier(&corrected([&p1, "", "", ""], anchor), 1),
                format!("{heading}\n{}", p1.replacen(anchor, marker, 1)),
                "{anchor}"
            );
        }
        // Occurrences at the start of the open line, at its end, inside it, and across the
        // line break before it.
        for anchor in ["Con", "!", "Freeze", "5432\nC"] {
            assert_eq!(
                render_history_segment_at_tier(&corrected([&p1, "", "", ""], anchor), 1),
                format!("{heading}\n{p1}\n{footer}"),
                "{anchor}"
            );
        }
        // The open line holds the words in one tier only: the correction lists on the footer
        // at that tier.
        let narrative = "The server listens on port 5432";
        let closed = "Constraint (policy.port): Keep port 5432 closed.";
        for (tiers, tier) in [
            ([narrative, closed, "", ""], 2),
            ([narrative, "", closed, ""], 3),
            ([narrative, "", "", closed], 4),
        ] {
            assert_eq!(
                render_history_segment_at_tier(&corrected(tiers, "port 5432"), tier),
                format!("{heading}\n{closed}\n{footer}"),
                "tier {tier}"
            );
        }
        // The start of an open line that ends its tier, and the line break after an open line.
        assert_eq!(
            render_history_segment_at_tier(&corrected([narrative, closed, "", ""], "Con"), 2),
            format!("{heading}\n{closed}\n{footer}")
        );
        let after = format!("{closed}\nport 9 starts here.");
        assert_eq!(
            render_history_segment_at_tier(&corrected([&after, "", "", ""], ".\nport 9"), 1),
            format!("{heading}\n{after}\n{footer}")
        );
        // A tier that opens with whitespace is searched as the renderer trims it.
        let indented = format!("  port 5432 is the port.\n{freeze} Keep  port 5432");
        assert_eq!(
            render_history_segment_at_tier(&corrected([&indented, "", "", ""], "  port 5432"), 1),
            format!("{heading}\n{}\n{footer}", indented.trim())
        );
    }

    #[test]
    fn a_correction_whose_first_occurrence_moves_into_an_open_line_after_retirement_lists_on_the_footer()
     {
        let heading = "## 10-19 \u{b7} row 1";
        let footer = "[corrections: db.port = v @21]";
        let asked = "Waiting on user (release.step): Proceed?";
        let schema = "Constraint (policy.schema): No edits.";
        // Row 1 stores a claim anchored on `anchor`, and row 2 supersedes it and ages the
        // waiting line of row 1.
        let corrected = |p1: &str, anchor: &str| {
            let port = |ordinal| Claim {
                ordinal,
                ..claim("db.port", Some(anchor))
            };
            let first = row(1, [p1, "", "", ""], vec![port(1)]);
            render_rows(&[first, same(2, "Port moved.", vec![port(21)])], false).remove(0)
        };

        // The stored tier first holds the anchor in its narrative. Once the waiting line
        // leaves, the lines around it meet and hold the anchor across the start of the
        // constraint line.
        let p1 = format!(
            "Setup on 5432.\n{asked}\n{schema}\nSetup on 5432.\nConstraint notes recorded."
        );
        assert_eq!(
            render_history_segment_at_tier(&corrected(&p1, "Setup on 5432.\nConstraint"), 1),
            format!(
                "{heading}\nSetup on 5432.\n{schema}\nSetup on 5432.\nConstraint notes recorded.\n\
                 {footer}"
            )
        );

        // The stored tier first holds the anchor in an indented narrative line. Once the
        // waiting line above it leaves, the renderer trims that indent, and the first
        // occurrence is the one inside the constraint line.
        let p1 = format!("{asked}\n  port 5432 ok.\nConstraint (policy.db): Keep  port 5432");
        assert_eq!(
            render_history_segment_at_tier(&corrected(&p1, "  port 5432"), 1),
            format!("{heading}\nport 5432 ok.\nConstraint (policy.db): Keep  port 5432\n{footer}")
        );
    }

    #[test]
    fn the_prompts_example_lines_are_status_lines() {
        let prompt = crate::history_summarizer_prompt::HISTORY_SUMMARIZER_SYSTEM_PROMPT;
        let section = &prompt[prompt
            .find("## Open items")
            .expect("the prompt has an open-items section")..];
        let examples: Vec<(Status, &str)> = section
            .lines()
            .skip_while(|line| *line != "```")
            .skip(1)
            .take_while(|line| *line != "```")
            .map(|line| status_line(line).unwrap_or_else(|| panic!("{line}")))
            .collect();
        assert_eq!(
            examples,
            [
                (Status::Waiting, "release.server-steps"),
                (Status::Constraint, "policy.measurement-fixes"),
                (Status::Decided, "release.server-steps"),
                (Status::Lifted, "policy.measurement-fixes"),
            ]
        );
    }

    #[test]
    fn removal_keeps_the_other_lines_and_closes_the_gap_it_leaves() {
        let aged = Retired {
            aged: true,
            answered: BTreeSet::new(),
        };
        let text = format!(
            "{WAITING}\n\nFirst paragraph.\n\n{WAITING}\n\n  Indented line.\n\n{WAITING}\n\n"
        );
        assert_eq!(
            retire_lines(&text, &aged).as_deref(),
            Some("First paragraph.\n\n  Indented line.")
        );
        // A blank run the summarizer wrote after the removed line stays as written.
        assert_eq!(
            retire_lines(&format!("First.\n{WAITING}\n\n\nSecond."), &aged).as_deref(),
            Some("First.\n\n\nSecond.")
        );
        // A line of spaces is blank: the one after the removed line goes with it.
        assert_eq!(
            retire_lines(&format!("First.\n  \n{WAITING}\n  \nSecond."), &aged).as_deref(),
            Some("First.\n  \nSecond.")
        );
        // A blank line at the end stays when the removed line stood elsewhere.
        assert_eq!(
            retire_lines(&format!("{WAITING}\nFirst.\n\n"), &aged).as_deref(),
            Some("First.\n")
        );
        assert_eq!(
            retire_lines("No status line.\n\n\nStill none.", &aged),
            None
        );
    }

    #[test]
    fn rows_that_retire_no_line_keep_their_tiers_byte_for_byte() {
        // Narrative that mentions the forms in running text, blank runs, and open lines that
        // stay: a constraint with no lift and a waiting line in the newest row.
        let narrative =
            "  I said I was Waiting on user (a.b): mid-sentence.\n\n\nU: Decided later.\n";
        let segments = vec![
            row(1, [narrative, narrative, "", ""], vec![claim("a.b", None)]),
            row(2, [CONSTRAINT, "", CONSTRAINT, CONSTRAINT], vec![]),
            row(3, [WAITING, WAITING, "\n", WAITING], vec![]),
        ];
        let tiers = |row: DecayRenderHistorySegment| (row.content, row.p1, row.p2, row.p3, row.p4);
        let projected: Vec<_> = segments
            .iter()
            .map(DecayRenderHistorySegment::from)
            .map(tiers)
            .collect();
        assert_eq!(rows(&segments).map(tiers).collect::<Vec<_>>(), projected);
        assert_eq!(
            owned_rows(segments, &mut Vec::new())
                .map(tiers)
                .collect::<Vec<_>>(),
            projected
        );
    }

    /// One generated tier line: a status line over one of two keys, narrative, or a blank line.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Line {
        Status(Status, usize),
        Narrative(usize),
        Blank,
    }

    const KEYS: [&str; 2] = ["release.server-steps", "policy.measurement-fixes"];

    impl Line {
        fn text(self) -> String {
            match self {
                Line::Status(status, key) => {
                    let prefix = PREFIXES.iter().find(|(_, s)| *s == status).unwrap().0;
                    format!("{prefix}{}): status text", KEYS[key])
                }
                Line::Narrative(n) => format!("Narrative sentence {n}."),
                Line::Blank => String::new(),
            }
        }
    }

    fn line() -> impl Strategy<Value = Line> {
        prop_oneof![
            4 => (0..PREFIXES.len(), 0usize..2).prop_map(|(status, key)| {
                Line::Status(PREFIXES[status].1, key)
            }),
            2 => (0usize..3).prop_map(Line::Narrative),
            1 => Just(Line::Blank),
        ]
    }

    /// The claim one generated row stores for a key: with the user's words on the line of a lift, with them on other
    /// text, or without them.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Stored {
        None,
        Lift,
        Said,
        Other,
    }

    /// The tiers of one generated row, and the claim it stores for each key.
    type Generated = ([Vec<Line>; 3], [Stored; 2]);

    /// A stored `p1` has text, so each generated `p1` opens with a narrative line.
    fn generated_row() -> impl Strategy<Value = Generated> {
        (
            [
                prop::collection::vec(line(), 0..5),
                prop::collection::vec(line(), 0..5),
                prop::collection::vec(line(), 0..4),
            ],
            [0usize..4, 0usize..4],
        )
            .prop_map(|(mut tiers, claims)| {
                tiers[0].insert(0, Line::Narrative(9));
                (
                    tiers,
                    claims.map(|claim| {
                        [Stored::None, Stored::Lift, Stored::Said, Stored::Other][claim]
                    }),
                )
            })
    }

    fn stored(sequence: usize, (tiers, stored): &Generated) -> StoredHistorySegment {
        let text = |lines: &Vec<Line>| {
            lines
                .iter()
                .map(|line| line.text())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let [p1, p2, p3] = tiers.each_ref().map(text);
        let claims = (0..2)
            .filter_map(|key| {
                match stored[key] {
                    Stored::None => None,
                    Stored::Lift => Some(Line::Status(Status::Unconfirmed, key).text()),
                    Stored::Said | Stored::Other => Some(Line::Narrative(9).text()),
                }
                .map(|anchor| Claim {
                    ordinal: sequence as i64,
                    said: (stored[key] != Stored::Other).then(|| "go on".to_owned()),
                    ..claim(KEYS[key], Some(&anchor))
                })
            })
            .collect();
        row(sequence as i64 + 1, [&p1, &p2, &p3, ""], claims)
    }

    /// The text lines of `tier` that a line-by-line reading of the module rules keeps.
    fn expected(generated: &[Generated], at: usize, tier: usize) -> Vec<String> {
        let (tiers, _) = &generated[at];
        let lines = &tiers[tier];
        let last_in_p1 = |key: usize| {
            tiers[0].iter().rev().find_map(|line| match line {
                Line::Status(Status::Unconfirmed, _) => None,
                Line::Status(status, k) if *k == key => Some(*status),
                _ => None,
            })
        };
        lines
            .iter()
            .enumerate()
            .filter(|(index, line)| match line {
                Line::Status(Status::Waiting, key) => {
                    at + 1 == generated.len()
                        && last_in_p1(*key).is_none_or(Status::is_open)
                        && !lines[index + 1..].iter().any(|later| {
                            let settles =
                                |s: &Status| matches!(s, Status::Decided | Status::Lifted);
                            matches!(later, Line::Status(s, k) if k == key && settles(s))
                        })
                }
                Line::Blank => false,
                _ => true,
            })
            .map(|(_, line)| line.text())
            .collect()
    }

    /// The rows whose claims a reading of the module rules lists at row `at`, by key: beside a constraint each later
    /// claim with the user's words, and the row's own where the line of its lift follows the constraint; and for a key
    /// without one the newest claim, where the row has an older. Under the key of a rule that any row states or tells a
    /// lift of, a claim without her words counts for none.
    fn listed(generated: &[Generated], at: usize) -> Vec<(&'static str, i64)> {
        let mut out = Vec::new();
        for (key, name) in KEYS.into_iter().enumerate() {
            let status = |line: &Line| match line {
                Line::Status(status, k) if *k == key => Some(*status),
                _ => None,
            };
            let is_rule = |line| !matches!(line, Status::Waiting | Status::Decided);
            let mut lines = generated
                .iter()
                .flat_map(|(tiers, _)| tiers.iter().flatten());
            let is_ruled = lines.any(|line| status(line).is_some_and(is_rule));
            let counts = |row: &usize| match generated[*row].1[key] {
                Stored::None => false,
                Stored::Other => !is_ruled,
                Stored::Lift | Stored::Said => true,
            };
            let mut later = (at + 1..generated.len()).filter(counts);
            let (tiers, stored) = &generated[at];
            let has = |line: &Line, form| status(line) == Some(form);
            if (tiers.iter().flatten()).any(|line| has(line, Status::Constraint)) {
                let set = tiers[0]
                    .iter()
                    .rposition(|line| has(line, Status::Constraint));
                let lift = tiers[0]
                    .iter()
                    .position(|line| has(line, Status::Unconfirmed));
                let is_own = stored[key] == Stored::Lift && lift > set;
                let rows = is_own.then_some(at).into_iter().chain(later);
                out.extend(rows.map(|row| (name, row as i64)));
            } else if counts(&at) {
                out.extend(later.next_back().map(|row| (name, row as i64)));
            }
        }
        out
    }

    #[test]
    fn memchr_lines_splits_each_line_ending_as_str_lines_does() {
        for text in [
            "",
            "\n",
            "\r",
            "a",
            "a\n",
            "a\r",
            "a\r\n",
            "a\r\r\n",
            "a\n\nb",
            "\r\n\r\n",
            "\u{e9}\r\nb\r",
        ] {
            assert_eq!(
                memchr_lines(text).collect::<Vec<_>>(),
                text.lines().collect::<Vec<_>>(),
                "{text:?}"
            );
        }
    }

    proptest! {
        #[test]
        fn memchr_lines_yields_what_str_lines_yields(text in "[a \u{e9}\r\n]{0,24}") {
            prop_assert_eq!(
                memchr_lines(&text).collect::<Vec<_>>(),
                text.lines().collect::<Vec<_>>()
            );
        }

        /// Every tier renders the lines a line-by-line reading of the rules keeps, in order, each row
        /// lists what the user said behind its constraints, and the owned rows equal the borrowed rows.
        #[test]
        fn rendered_tiers_keep_exactly_the_lines_the_rules_keep(
            generated in prop::collection::vec(generated_row(), 1..5),
        ) {
            let segments: Vec<StoredHistorySegment> = generated
                .iter()
                .enumerate()
                .map(|(sequence, row)| stored(sequence, row))
                .collect();
            for (at, row) in render_rows(&segments, false).iter().enumerate() {
                // The order of two keys' entries says nothing.
                let mut entries: Vec<_> = (row.corrections.iter())
                    .map(|correction| (&*correction.key, correction.live_ordinal))
                    .collect();
                entries.sort_by_key(|(key, _)| *key);
                let mut expected = listed(&generated, at);
                expected.sort_by_key(|(key, _)| *key);
                prop_assert_eq!(entries, expected, "row {}", at);
            }
            let rendered: Vec<DecayRenderHistorySegment> = rows(&segments).collect();
            for (at, row) in rendered.iter().enumerate() {
                for (tier, text) in [&row.p1, &row.p2, &row.p3].into_iter().enumerate() {
                    let kept: Vec<String> = text
                        .as_deref()
                        .unwrap_or_default()
                        .lines()
                        .filter(|line| !line.trim().is_empty())
                        .map(str::to_owned)
                        .collect();
                    prop_assert_eq!(kept, expected(&generated, at, tier), "row {} tier {}", at, tier);
                }
            }
            let tiers = |row: DecayRenderHistorySegment| (row.content, row.p1, row.p2, row.p3, row.p4);
            prop_assert_eq!(
                owned_rows(segments, &mut Vec::new()).map(tiers).collect::<Vec<_>>(),
                rendered.into_iter().map(tiers).collect::<Vec<_>>()
            );
        }
    }
}
