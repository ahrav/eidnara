//! Open items in rendered history: the status lines a fold writes for questions that wait on the
//! user and for constraints the user set, and the state that decides which of them still render.
//!
//! A status line is one tier line in one of four forms. Each form holds a key between
//! parentheses. The line may start with one `- ` or `* ` bullet and has text after its `):`:
//!
//! - `Waiting on user (key): …`: a question I put to the user that is open at the end of the
//!   segment.
//! - `Constraint (key): …`: a standing limit the user set for the work.
//! - `Decided (key): …`: the user's answer to an item.
//! - `Lifted (key): …`: a user constraint the user later lifted, stated as lifted.
//!
//! A line's form makes it a status line, whatever its key holds. The prompt asks for a key in
//! the claim-key grammar, and the fold stores the key as the summarizer wrote it, so a stored
//! key may hold capitals, spaces, another alphabet, more bytes than a claim key, or nothing. The
//! agent reads every line of the form as a status of the work, so every such line follows the
//! rules below. The key is the bytes up to the line's first `):`. Two lines name one item when
//! their keys hold a character other than whitespace and no redaction mark, and are equal byte for
//! byte: a mark does not tell what it stands for. The state is
//! derived at render, so a row stored with any key renders under these rules. A constraint whose
//! key lies outside the claim-key grammar lists no lift: that needs a stored claim with the
//! constraint's key, and a stored claim's key is in that grammar.
//!
//! Waiting and constraint lines are open; decided and lifted lines settle. The state of every key
//! is derived from the stored segments each time the renderer builds its rows,
//! so it follows a session across folds with the rows themselves. The stored rows keep the lines
//! as the fold stored them, and the summarizer's reference window and search read them there.
//! The keys are read as they are stored, and what is left of a row is masked behind that. A
//! rendered row retires a waiting line, and lists lifts beside a constraint, under these rules:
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
//!   claim cites without their "do not", would take it out as well. The row lists on its
//!   `[corrections: …]` line what the user said in the message of each lift behind the constraint,
//!   oldest first. The evidence of a lift is a stored claim with the constraint's key whose anchor
//!   reads as the `Lifted` line of that key. Claim validation stores a claim only when its one
//!   citation resolves to a message inside the segment that stores it. It keeps one whose anchor
//!   reads as a `Lifted` line only when the anchor is a whole `Lifted` line of that segment's `p1`,
//!   the claim cites the user's words in a user message, and a word of those and one of the key
//!   begin alike, and it stores the claim with the user's words around the cited ones. The user's
//!   words are the prose of the text blocks
//!   [`crate::history_summarizer_citations::FrozenAlias::user_text`] counts, none of which an
//!   adapter marks as typed by nobody but for the typed line a marked Pi row names: the text
//!   outside the fences, tag pairs, wrapped files and one-tag lines of memory capture's prose
//!   layout, up to its readable bound. The fold takes none of capture's rules for a statement: a
//!   lift needs no paragraph of its own and no whole sentence, and the lead-in rule withholds none.
//!   A lift stands behind the constraint in each later segment, and in the constraint's own one
//!   where its `Lifted` line follows the key's last constraint line in `p1`. A newer claim with the
//!   key that is no lift takes the older lifts off the list. A correction whose anchor touches an
//!   open line of the row lists on the row's `[corrections: …]` line, so only retirement takes an
//!   open line out of a tier.
//!
//! The rules read the rows rendered together. The frozen baseline keeps its bytes between
//! rebuilds and the rows above it render on their own, so a waiting line in the baseline stays,
//! and a constraint there lists no newer lift, until the next rebuild, with the segment that
//! settles or lifts it rendered after it.
//!
//! The evidence lives in the claims of the summarized segments, which every read of such a row
//! carries, so the state is the same whether a row the decay curve archives was loaded with its
//! text or with its claims alone. The summarizer sees the newest
//! [`crate::history_summarizer_prompt::SESSION_REF_WINDOW`] segments when it folds. A lift it
//! writes under another key than the constraint's is not listed beside the constraint.
//!
//! For each claim that lifts its key, one `Lifted` line of the key keeps its form in each tier
//! of the segment the fold stores: the first that its anchor names ([`lifted_line_of`]), or,
//! in a tier that words the lift otherwise, its one `Lifted` line of the key where `p1` holds
//! one alone. Behind it the fold puts what the user said, as the claim has it. Validation stores
//! every other `Lifted` line, the line of a refused lift, as
//! `Unconfirmed lift (key): …` ([`unconfirm_lifts`]), with such words behind it where it was refused
//! because no word of hers and none of the key begin alike. The summarizer can write such words into a
//! line itself, so the constraint's row is where they are surely hers. Equal lines cannot be told
//! apart, so of a lift's line and a repeat of it the first keeps the form, whichever of them the
//! user's words stand behind. Validation stores a claim under the key of a `Lifted` line of the segment's
//! `p1` only as that lift's evidence, and no claim that offered a `Lifted` line and did not keep
//! it, so the words a refused lift cites are no value of the key. Lifts of one key that cite
//! different messages stand beside each other, and no later claim is spliced over the line of a
//! lift, so a line that a tool's output made takes nothing from the user's own. Of two that cite one
//! message the one on the earlier line is kept. A single claim that cites the words of one lift and
//! anchors on another `Lifted` line of the key is still that line's evidence: a claim shows who wrote
//! the words it cites, and not which line they mean. A claim that is no lift loses its anchor where
//! the rewording moves the anchor's first occurrence in a tier. The rule reads one segment as
//! validation hands it to the store. A line that repeats a lift an earlier segment proved is
//! worded as unconfirmed too, and a claim or an anchor that the store's scan then drops leaves
//! its line in the `Lifted` form. A row that an earlier build stored keeps its lines and its
//! claims as written, so such a claim lists the cited words alone. A correction whose anchor touches
//! the line of a refused lift lists on the
//! row's `[corrections: …]` line, as beside an open line, so no mark is spliced into it.
//!
//! Retirement only removes lines from a row's tiers. A tier it empties renders the row's heading
//! alone, at that tier and at a sparser tier the row stores no text for. Corrections apply to
//! the text that remains, so a superseded claim whose anchor stood only in a retired line lists
//! on the row's `[corrections: …]` line with the key's live value.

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
}

impl Status {
    /// Whether the line leaves its item open.
    pub(crate) fn is_open(self) -> bool {
        matches!(self, Status::Waiting | Status::Constraint)
    }
}

const PREFIXES: [(&str, Status); 4] = [
    ("Waiting on user (", Status::Waiting),
    ("Constraint (", Status::Constraint),
    ("Decided (", Status::Decided),
    ("Lifted (", Status::Lifted),
];

/// `line` after its leading whitespace and at most one `- ` or `* ` bullet.
fn unbulleted(line: &str) -> &str {
    let line = line.trim_start();
    line.strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))
        .unwrap_or(line)
        .trim_start()
}

/// The status and key of `line` when it is a status line: one of the four prefixes after leading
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

/// The place among the lines of `text` of the `Lifted` line that `anchor` names: the first line
/// that is the anchor, or that holds it behind a bullet of the line's own. An anchor that has a
/// bullet so names the first line with that bullet, and one without the first line of either.
pub(crate) fn lifted_line_of(text: &str, anchor: &str) -> Option<usize> {
    text.lines().position(|line| {
        is_lifted_line(line) && (line.trim() == anchor || unbulleted(line).trim_end() == anchor)
    })
}

/// Whether `claim` is the evidence of a lift: its anchor is one line that reads as the `Lifted`
/// line of its own key.
pub(crate) fn lifts(claim: &Claim) -> bool {
    let one_line = claim
        .anchor
        .as_deref()
        .filter(|anchor| !anchor.contains('\n'));
    one_line.and_then(status_line) == Some((Status::Lifted, claim.key.as_str()))
}

/// Whether `line` of a stored `p1` is the `Lifted` line that the anchor of `lift` names: the anchor,
/// with or without a bullet of the line's own, and behind it nothing or the words that a fold put there.
fn is_line_of(line: &str, lift: &Claim) -> bool {
    let anchor = lift.anchor.as_deref().unwrap_or_default();
    let behind =
        (line.trim_start().strip_prefix(anchor)).or_else(|| unbulleted(line).strip_prefix(anchor));
    behind.is_some_and(|behind| behind.trim().is_empty() || behind.starts_with(" ("))
}

/// How the line of a refused lift begins in a stored tier, behind its bullet.
const UNCONFIRMED_LIFT: &str = "Unconfirmed lift (";

/// The `Lifted` lines of `key` in `text`, each with its place among the lines of `text`.
fn lifted_lines<'a>(text: &'a str, key: &'a str) -> impl Iterator<Item = (usize, &'a str)> {
    let of_key = move |(_, line): &(usize, &str)| status_line(line) == Some((Status::Lifted, key));
    text.split_inclusive('\n').enumerate().filter(of_key)
}

/// For each claim of `claims` that lifts its key, the place of its line in `text`, a tier of a
/// segment whose first tier is `p1`, and the claim's words: the line that the claim's anchor names
/// ([`lifted_line_of`]), and else the first that is the anchor with the bullets of both apart. Equal
/// lines cannot be told apart, so the first of them is taken. Where the tier holds no such line,
/// as a sparser tier that words the lift otherwise, it is the tier's one `Lifted` line of the key
/// if `p1` holds one alone as well.
fn lines_of_lifts<'a>(text: &str, p1: &str, claims: &'a [Claim]) -> Vec<(usize, &'a str)> {
    (claims.iter().filter(|claim| lifts(claim)))
        .filter_map(|claim| {
            let (key, anchor) = (&*claim.key, claim.anchor.as_deref()?);
            let bare = unbulleted(anchor).trim_end();
            let is_anchor = |(_, line): &(usize, &str)| unbulleted(line).trim_end() == bare;
            let alone = |text| lifted_lines(text, key).count() == 1;
            let only = lifted_lines(text, key)
                .next()
                .filter(|_| alone(p1) && alone(text));
            let apart = || lifted_lines(text, key).find(is_anchor).or(only);
            let at = lifted_line_of(text, anchor).or_else(|| apart().map(|(at, _)| at));
            Some((at?, &*claim.value))
        })
        .collect()
}

/// `text`, a tier of a segment whose first tier is `p1`, with the words of hers that each `Lifted`
/// line rests on behind it. The line of a claim of `claims` keeps its form. Every other one lifts
/// nothing and is worded `Unconfirmed lift (key): …`, which is none of the four forms, also the line
/// of a claim of `unproved`. The rest of a line stays.
fn reword_lifts(text: &str, p1: &str, claims: &[Claim], unproved: &[Claim]) -> String {
    let [proved, unproved] = [claims, unproved].map(|claims| lines_of_lifts(text, p1, claims));
    let mut out = String::with_capacity(text.len());
    for (at, line) in text.split_inclusive('\n').enumerate() {
        if !is_lifted_line(line) {
            out.push_str(line);
            continue;
        }
        let words_in = |lines: &[(usize, &str)]| -> String {
            let of_line = lines.iter().filter(|(place, _)| *place == at);
            of_line.map(|(_, words)| format!(" ({words})")).collect()
        };
        let (told, end) = line.split_at(line.trim_end().len());
        let words = words_in(&proved);
        if words.is_empty() {
            let told = told.replacen("Lifted (", UNCONFIRMED_LIFT, 1);
            out.extend([&*told, &words_in(&unproved), end]);
        } else {
            out.extend([told, &words, end]);
        }
    }
    out
}

/// Words the `Lifted` lines of a segment's `tiers` anew ([`reword_lifts`]), each judged
/// against the first tier `p1` as the summarizer wrote it. A claim of `claims` that is no lift
/// loses its anchor where the rewording changes the line of the anchor's first occurrence in a
/// tier, takes that occurrence away or first gives the tier one: its correction then lists on
/// the row's corrections line, and no other line is spliced in its place.
pub(crate) fn unconfirm_lifts<'a>(
    tiers: impl Iterator<Item = &'a mut String>,
    p1: &str,
    claims: &mut [Claim],
    unproved: &[Claim],
) {
    for tier in tiers {
        let stored = reword_lifts(tier, p1, claims, unproved);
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
            // Each key's last status line in `p1`.
            let last: BTreeMap<&str, Status> = memchr_lines(p1)
                .filter_map(status_line)
                .map(|(status, key)| (key, status))
                .collect();
            let lower = [&segment.p2, &segment.p3, &segment.p4];
            let mut lower = lower
                .into_iter()
                .flatten()
                .flat_map(|tier| memchr_lines(tier));
            if !last.is_empty() || lower.any(|line| status_line(line).is_some()) {
                let settled = last.iter().filter(|(_, status)| !status.is_open());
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

/// What each row lists beside its constraints, aligned with `segments`, which are oldest first: what the
/// user said in the message of each lift that stands behind the constraint, up to where the constraint is
/// set again behind one. A claim with the key that is no lift takes the ones ahead of it off the list.
fn lifts_behind(segments: &[StoredHistorySegment]) -> Vec<Vec<Correction>> {
    let mut out: Vec<Vec<Correction>> = segments.iter().map(|_| Vec::new()).collect();
    if !segments.iter().flat_map(|row| &row.claims).any(lifts) {
        return out;
    }
    // For each key the rows whose constraint a lift would stand behind, and whether one does.
    let mut set: BTreeMap<&str, (Vec<usize>, bool)> = BTreeMap::new();
    let rows = segments.iter().enumerate();
    for (at, segment) in rows.filter(|(_, segment)| is_summarized(segment)) {
        let (mut lifts, others): (Vec<&Claim>, Vec<&Claim>) =
            segment.claims.iter().partition(|claim| lifts(claim));
        for claim in others {
            for &row in set.get(&*claim.key).map_or(&[][..], |(rows, _)| rows) {
                out[row].retain(|lift| lift.key != claim.key);
            }
        }
        let p1 = segment.p1.as_deref().unwrap_or_default();
        let stated = |text| memchr_lines(text).filter_map(|line| Some((line, status_line(line)?)));
        let lower = [&segment.p2, &segment.p3, &segment.p4]
            .into_iter()
            .flatten();
        // A constraint that only a lower tier states stands ahead of what `p1` states.
        let is_in_p1 = |key| stated(p1).any(|(_, item)| item == (Status::Constraint, key));
        let lower = (lower.flat_map(|tier| stated(tier)))
            .filter(|(_, (status, key))| *status == Status::Constraint && !is_in_p1(key));
        for (line, (status, key)) in lower.chain(stated(p1)) {
            match status {
                Status::Constraint => {
                    let (rows, is_lifted) = set.entry(key).or_default();
                    if std::mem::take(is_lifted) {
                        rows.clear();
                    }
                    if rows.last() != Some(&at) {
                        rows.push(at);
                    }
                }
                Status::Lifted => lifts.retain(|lift| {
                    let is_here = lift.key == key && is_line_of(line, lift);
                    if is_here {
                        list_lift(lift, &mut set, &mut out);
                    }
                    !is_here
                }),
                Status::Waiting | Status::Decided => {}
            }
        }
        // The lifts of a row that was loaded without its text.
        for lift in lifts {
            list_lift(lift, &mut set, &mut out);
        }
    }
    out
}

/// Lists `lift` beside the constraint of its key in each row that `set` names.
fn list_lift(
    lift: &Claim,
    set: &mut BTreeMap<&str, (Vec<usize>, bool)>,
    out: &mut [Vec<Correction>],
) {
    if let Some((rows, is_lifted)) = set.get_mut(&*lift.key) {
        *is_lifted = true;
        for &row in rows.iter() {
            out[row].push(Correction {
                anchor: None,
                key: lift.key.clone(),
                live_value: lift.value.clone(),
                live_ordinal: lift.ordinal,
            });
        }
    }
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
            && !status.is_open()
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
/// taken [`beside_open_lines`], and the words of each lift of a constraint that a row states take
/// the place of the corrections under its key.
pub(crate) fn owned_rows(
    mut segments: Vec<StoredHistorySegment>,
    corrections: &mut [Vec<Correction>],
) -> impl Iterator<Item = DecayRenderHistorySegment> + use<> {
    let lifts = lifts_behind(&segments);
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
    let rows = segments.iter().zip(&left).zip(lifts);
    for (((segment, left), lifts), corrections) in rows.zip(corrections) {
        beside_open_lines(segment, left, corrections);
        corrections.retain(|correction| lifts.iter().all(|lift| lift.key != correction.key));
        corrections.extend(lifts);
    }
    segments
        .into_iter()
        .map(DecayRenderHistorySegment::from)
        .zip(left)
        .map(|(row, left)| retire(row, left))
}

/// Clears the anchor of each of a row's `corrections` that touches an open line of the row or the
/// line of a refused lift: of the masked `segment`, or of what retirement has `left` of it, where
/// a removal can move the first occurrence of an anchor.
fn beside_open_lines(
    segment: &StoredHistorySegment,
    left: &LeftTiers,
    corrections: &mut [Correction],
) {
    // Whether one of the lines that the first occurrence of `anchor` in the trimmed tier touches,
    // the occurrence a splice replaces, is an open status line or the line of a refused lift.
    let in_open_line = |text: &str, anchor: &str| {
        let text = text.trim();
        text.find(anchor).is_some_and(|start| {
            let end = start + anchor.len();
            let from = text[..start].rfind('\n').map_or(0, |at| at + 1);
            let to = text[end..].find('\n').map_or(text.len(), |at| end + at);
            text[from..to].lines().any(|line| {
                status_line(line).is_some_and(|(status, _)| status.is_open())
                    || unbulleted(line).starts_with(UNCONFIRMED_LIFT)
            })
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
    const LIFTED: &str = "Lifted (policy.measurement-fixes): The user wants each bug fixed now.";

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
        }
    }

    /// The claim that is the evidence of [`LIFTED`].
    fn lift() -> Claim {
        claim("policy.measurement-fixes", Some(LIFTED))
    }

    /// The line that lists the words of [`lift`] beside a constraint.
    const TOLD: &str = "[corrections: policy.measurement-fixes = v @1]";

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
            Some((Status::Lifted, "policy.measurement-fixes"))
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
        let lifted = "Lifted (Policy.MeasurementFixes): The user wants each bug fixed now.";
        let claims = vec![claim("policy.measurementfixes", Some(lifted))];
        for tier in [1, 2, 3] {
            let rows = [same(1, set, vec![]), same(2, lifted, claims.clone())];
            assert_eq!(shown(&rows, tier)[0], set);
        }
        let lifted_in_grammar = "Lifted (policy.measurementfixes): The user wants each bug fixed.";
        let claims = vec![claim("policy.measurementfixes", Some(lifted_in_grammar))];
        assert_eq!(
            shown(
                &[same(1, set, vec![]), same(2, lifted_in_grammar, claims)],
                1
            )[0],
            set
        );
        let lifted_in_capitals =
            "Lifted (Policy.Measurement-Fixes): The user wants each bug fixed.";
        let claims = vec![claim("policy.measurement-fixes", Some(lifted_in_capitals))];
        assert_eq!(
            shown(
                &[
                    same(1, CONSTRAINT, vec![]),
                    same(2, lifted_in_capitals, claims)
                ],
                1
            )[0],
            CONSTRAINT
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
        let lifted_spaced = "Lifted ( policy.measurement-fixes): The user wants each bug fixed.";
        let claims = vec![claim("policy.measurement-fixes", Some(lifted_spaced))];
        assert_eq!(
            shown(
                &[same(1, CONSTRAINT, vec![]), same(2, lifted_spaced, claims)],
                1
            )[0],
            CONSTRAINT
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
    fn only_a_claim_anchored_on_the_lifted_line_of_the_key_lifts_a_constraint() {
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
            let told = format!("{text}\n{TOLD}");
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
        // Lifted, set again and lifted once more, by two claims: the second alone stands behind it. The
        // words that a fold put behind each line are no part of its anchor.
        let again = "Lifted (policy.measurement-fixes): The user wants each bug fixed now, again.";
        let second = Claim {
            ordinal: 9,
            ..claim("policy.measurement-fixes", Some(again))
        };
        let twice = format!("- {LIFTED} (v)\n{CONSTRAINT}\n* {again} (v)");
        assert_eq!(
            shown(&[same(1, &twice, vec![lift(), second])], 1),
            [format!(
                "{twice}\n[corrections: policy.measurement-fixes = v @9]"
            )]
        );
    }

    #[test]
    fn a_lift_holds_while_its_claim_is_the_newest_claim_for_the_key() {
        let set = same(1, &format!("Measured.\n{CONSTRAINT}"), vec![]);
        let lifted = same(2, LIFTED, vec![lift()]);
        let later = |claims| same(3, "The user took the lift back.", claims);
        assert_eq!(
            shown(&[set.clone(), lifted.clone(), later(vec![])], 1)[0],
            format!("Measured.\n{CONSTRAINT}\n{TOLD}")
        );
        // A newer claim under the key supersedes the lift, so the constraint stands alone again.
        let superseding = claim(
            "policy.measurement-fixes",
            Some("The user took the lift back."),
        );
        assert_eq!(
            shown(
                &[
                    set.clone(),
                    lifted.clone(),
                    later(vec![superseding.clone()])
                ],
                1
            )[0],
            format!("Measured.\n{CONSTRAINT}")
        );
        // A newer claim with `anchor: None` supersedes the lift too. Validation stores a claim
        // whose anchor its `p1` does not hold in this form, and an earlier build stored the
        // claim of a refused lift so.
        let restated = later(vec![claim("policy.measurement-fixes", None)]);
        assert_eq!(
            shown(&[set, lifted, restated], 1)[0],
            format!("Measured.\n{CONSTRAINT}")
        );
        // The same holds for a segment that lifts its own constraint.
        let own = same(
            1,
            &format!("{CONSTRAINT}\nMeasured.\n{LIFTED}"),
            vec![lift()],
        );
        assert_eq!(
            shown(&[own.clone(), later(vec![])], 1)[0],
            format!("{CONSTRAINT}\nMeasured.\n{LIFTED}\n{TOLD}")
        );
        assert_eq!(
            shown(&[own, later(vec![superseding])], 1)[0],
            format!("{CONSTRAINT}\nMeasured.\n{LIFTED}")
        );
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
        // A newer row loaded the same way supersedes the lift with another claim under the key.
        let superseding = StoredHistorySegment {
            sequence: 3,
            claims: vec![claim("policy.measurement-fixes", Some("Later work."))],
            ..StoredHistorySegment::default()
        };
        assert_eq!(
            shown(
                &[set, textless, superseding, same(4, "Later work.", vec![])],
                1
            )[0],
            format!("Measured.\n{CONSTRAINT}")
        );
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
                         [corrections: policy.measurement-fixes = keep that rule @21]"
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
        let lifting = claim("policy.measurement-fixes", Some(&words));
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
            4 => (0usize..4, 0usize..2).prop_map(|(status, key)| {
                Line::Status(PREFIXES[status].1, key)
            }),
            2 => (0usize..3).prop_map(Line::Narrative),
            1 => Just(Line::Blank),
        ]
    }

    /// The claim one generated row stores for a key.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Stored {
        None,
        Lift,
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
            [0usize..3, 0usize..3],
        )
            .prop_map(|(mut tiers, claims)| {
                tiers[0].insert(0, Line::Narrative(9));
                (
                    tiers,
                    claims.map(|claim| [Stored::None, Stored::Lift, Stored::Other][claim]),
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
                    Stored::Lift => Some(Line::Status(Status::Lifted, key).text()),
                    Stored::Other => Some(Line::Narrative(9).text()),
                }
                .map(|anchor| Claim {
                    ordinal: sequence as i64,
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
                        && !lines[index + 1..].iter().any(
                            |later| matches!(later, Line::Status(s, k) if k == key && !s.is_open()),
                        )
                }
                Line::Blank => false,
                _ => true,
            })
            .map(|(_, line)| line.text())
            .collect()
    }

    /// What bears on one key, in the order of the history: the constraint is set, a row's claim lifts it, or a row
    /// has another claim of the key.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Event {
        Set,
        Lift,
        Other,
    }

    /// The events of `key`, each with its row. A constraint of a lower tier alone is set ahead of the row's `p1`, a lift
    /// stands at its first line in `p1` or else at the end, and another claim speaks for the whole row.
    fn events(generated: &[Generated], key: usize) -> Vec<(usize, Event)> {
        let mut out = Vec::new();
        for (row, (tiers, stored)) in generated.iter().enumerate() {
            let set = Line::Status(Status::Constraint, key);
            let mut lift = stored[key] == Stored::Lift;
            if stored[key] == Stored::Other {
                out.push((row, Event::Other));
            }
            if !tiers[0].contains(&set) && tiers[1..].iter().flatten().any(|line| *line == set) {
                out.push((row, Event::Set));
            }
            for line in &tiers[0] {
                if *line == set {
                    out.push((row, Event::Set));
                } else if *line == Line::Status(Status::Lifted, key) && std::mem::take(&mut lift) {
                    out.push((row, Event::Lift));
                }
            }
            if lift {
                out.push((row, Event::Lift));
            }
        }
        out
    }

    /// The rows whose claims a reading of the module rules lists at row `at`, by key: the lifts behind its
    /// constraint, and for a key that has none the key's newest claim, where the row's own is another claim.
    fn listed(generated: &[Generated], at: usize) -> Vec<(&'static str, i64)> {
        let mut out = Vec::new();
        for (key, name) in KEYS.into_iter().enumerate() {
            let events = events(generated, key);
            let mut lifts = Vec::new();
            if let Some(set) = events.iter().rposition(|event| *event == (at, Event::Set)) {
                let mut is_lifted = false;
                for (row, event) in &events[set + 1..] {
                    match event {
                        Event::Set if is_lifted => break,
                        Event::Set => {}
                        Event::Lift => {
                            is_lifted = true;
                            lifts.push((name, *row as i64));
                        }
                        Event::Other => lifts.clear(),
                    }
                }
            }
            let newest = (at..generated.len()).rfind(|row| generated[*row].1[key] != Stored::None);
            if lifts.is_empty()
                && generated[at].1[key] == Stored::Other
                && let Some(row) = newest.filter(|row| *row > at)
            {
                lifts.push((name, row as i64));
            }
            out.extend(lifts);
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
        /// lists the lifts that stand behind its constraints, and the owned rows equal the borrowed rows.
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
