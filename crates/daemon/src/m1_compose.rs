use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::time::Instant;

use context_core::decay::Tier;
use context_core::redaction::first_redaction_token;
use memory_store::{
    MemoryStore, MemoryStoreError, ModuleMeta, NoteDelivery, StoredHistorySegment, StoredNote,
};

use crate::decay_render::{
    MarkerForm, PRECEDENCE_SENTENCE, correction_marker, corrections_line, guarded_body,
    live_claims, render_rows,
};
use crate::history_open_items::{her_words, rules_in, rules_of};
use crate::injection::ArrayView;
use crate::memory_render::{M1_PLACEHOLDER, assemble_m1, render_new_history_segments};
use crate::served_text::served;
use crate::wire::split_block_id;

/// The m1 row cap when the request carries no plausible hard geometry, as the specification
/// sets for the default geometry.
pub const DEFAULT_M1_ROW_CAP: usize = 259;

/// The most history_segments m1 reads: `ceil(usable_hard / P1 cost)`, a nominal per-row cost
/// (322), not a bound on row size. Rows beyond the cap force a fold into m0.
pub fn m1_row_cap(usable_hard: Option<u64>) -> usize {
    usable_hard.map_or(DEFAULT_M1_ROW_CAP, |usable_hard| {
        usable_hard.div_ceil(u64::from(Tier::P1.cost())) as usize
    })
}

/// `revision` is a digest over ALL byte-affecting m1 render inputs such that the
/// rendered bytes are a pure function of what the digest covers: if the bytes
/// would differ, `revision` differs. NEVER a max-id counter (a same-id update
/// changes bytes without raising a max id).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct M1RevisionSignal {
    pub revision: u64,
    pub external_revision: u64,
    pub max_history_segment_seq: i64,
    /// `None` where the project holds no note, which the digests count as 0.
    pub note_status_version: Option<i64>,
    pub user_profile_version: u64,
}

impl M1RevisionSignal {
    /// The in-session digest of this signal's history, note, and profile inputs with
    /// `memory_revision` as the project-memory revision. The additive path passes the revision m0
    /// was frozen with, so a held epoch leaves the digest as stored.
    pub fn in_session_revision(&self, memory_revision: Option<u64>) -> u64 {
        let mut in_session = DefaultHasher::new();
        "eidnara-m1-claim-in-session-v1".hash(&mut in_session);
        memory_revision.hash(&mut in_session);
        self.max_history_segment_seq.hash(&mut in_session);
        self.note_status_version.unwrap_or(0).hash(&mut in_session);
        self.user_profile_version.hash(&mut in_session);
        in_session.finish() | 1
    }
}

/// Wall-clock read timings in milliseconds.
///
/// `notes_ms` remains available to callers but this module currently records
/// revision snapshot reads in `memories_ms` only.
#[derive(Debug, Clone, Copy, Default)]
pub struct M1RevisionReadTimings {
    pub memories_ms: f64,
    pub notes_ms: f64,
}

/// The user-profile version an m1 revision signal hashes: 0 while an enabled
/// memory has automatic injection switched off, and else the stored version.
/// No m1 is composed with a profile. The value stays as earlier builds hashed
/// it, so that each stored digest holds and no stored m1 is rendered anew for it.
pub(crate) fn signalled_user_profile_version(
    memory_auto_inject: bool,
    memory_enabled: bool,
    stored: u64,
) -> u64 {
    if memory_auto_inject || !memory_enabled {
        stored
    } else {
        0
    }
}

/// Computes nonzero in-session and external revision hashes.
///
/// The in-session hash covers the project-memory revision when memory is
/// enabled, maximum history_segment sequence, note status version, and user profile
/// version. The external hash covers only the optional project-memory revision.
/// Store failures return [`MemoryStoreError`]. Elapsed read time, when
/// requested, is accumulated in milliseconds.
pub fn m1_revision_signal_timed(
    store: &MemoryStore,
    note_project_path: &str,
    session_id: &str,
    user_profile_version: u64,
    memory_enabled: bool,
    project_memory_revision: Option<u64>,
    timings: Option<&mut M1RevisionReadTimings>,
) -> Result<M1RevisionSignal, MemoryStoreError> {
    let snapshot_started_at = Instant::now();
    let snapshot = store.load_m1_revision_snapshot(note_project_path, session_id)?;
    if let Some(timings) = timings {
        timings.memories_ms += snapshot_started_at.elapsed().as_secs_f64() * 1_000.0;
    }
    let memory_revision = memory_enabled.then_some(project_memory_revision).flatten();
    let mut external = DefaultHasher::new();
    "eidnara-m1-claim-external-v1".hash(&mut external);
    memory_revision.hash(&mut external);
    let mut signal = M1RevisionSignal {
        revision: 0,
        external_revision: external.finish() | 1,
        max_history_segment_seq: snapshot.max_history_segment_seq,
        note_status_version: snapshot.note_status_version,
        user_profile_version,
    };
    signal.revision = signal.in_session_revision(memory_revision);
    Ok(signal)
}

/// Rendered M1 body plus state that the caller must publish after delivery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct M1Composition {
    /// `None` when more rows sit above the folded sequence than the row cap: the caller folds.
    pub body: Option<String>,
    pub new_coverage: Option<(String, u64)>,
    pub note_deliveries: Vec<NoteDelivery>,
    pub notes_block: String,
}

/// Atomically claims eligible notes and renders them in delivery order.
///
/// Returns store errors from note claiming. An empty claim renders as an empty
/// string and produces no delivery records.
pub fn claim_and_render_notes(
    store: &MemoryStore,
    project_path: &str,
    session_id: &str,
    delivered_pass_fingerprint: &str,
    transform_pass_id: &str,
    now_ms: i64,
) -> Result<(String, Vec<NoteDelivery>), MemoryStoreError> {
    let deliveries = store.claim_note_delivery(
        project_path,
        session_id,
        delivered_pass_fingerprint,
        transform_pass_id,
        now_ms,
    )?;
    let notes = deliveries
        .iter()
        .map(|(note, _)| note.clone())
        .collect::<Vec<_>>();
    Ok((
        render_note_delta(&notes),
        deliveries
            .into_iter()
            .map(|(_, delivery)| delivery)
            .collect(),
    ))
}

/// Settles the notes of a session whose message is not in `array`. A note names the newest block of the pass ahead of it,
/// which goes with its turn. Where the array shows the pass behind an undo, the notes of the turns that the user took back
/// are marked. On any other pass nothing shows an undo, and the note forgets its message, or a later undo would find it
/// nowhere and take the note for one of its own turns. The pass behind a reset of the folds is such a one, also where an
/// undo made it reset, so the transform asks ahead of a reset that the window causes, too.
///
/// A note forgets only where the pass `may_forget`. With a fold ahead of the window the message can stand all the same,
/// also where the daemon has cut the window at the fold itself, which [`ArrayView::begins_behind_a_fold`] does not show.
///
/// The caller sees to it that `array` goes to the end of the session's own conversation. One that a suffix follows, or
/// that can be another conversation's, shows neither that a message is gone nor that a turn was taken back.
pub(crate) fn settle_note_anchors(
    store: &MemoryStore,
    project_path: &str,
    session_id: &str,
    array: ArrayView<'_, '_>,
    may_forget: bool,
) -> Result<(), MemoryStoreError> {
    let shows_an_undo = array.ends_in_a_new_prompt();
    if !may_forget && !shows_an_undo {
        return Ok(());
    }
    for (note, block) in store.anchored_notes(project_path, session_id)? {
        if let Some((mid, _)) = split_block_id(&block)
            && !array.has(mid)
        {
            if shows_an_undo {
                store.mark_undone_note(project_path, session_id, note, mid, array.last_known)?;
            } else {
                store.forget_note_anchor(project_path, session_id, note, &block)?;
            }
        }
    }
    Ok(())
}

fn render_note_delta(notes: &[StoredNote]) -> String {
    if notes.is_empty() {
        return String::new();
    }
    let mut lines = vec!["<new-notes>".to_string()];
    for note in notes {
        let view = crate::NoteView::NewNotes;
        let content = crate::shown_note_text(&note.content, view);
        let mut line = format!("- #{}: {content}", note.id);
        crate::append_undone_line(&mut line, note);
        crate::append_note_condition_lines(&mut line, note, view, true);
        lines.push(line);
    }
    lines.push("</new-notes>".to_string());
    lines.join("\n")
}

/// The note block of a stored m1: where the text ahead of it ends, and the id of its first note. `None` says that m1
/// holds none: it is one line, as a placeholder is, or the closing line of another block ends it.
///
/// The block opens behind the line that opens m1, or behind the closing line of another block. A note that an earlier
/// build rendered can hold its opening line as text, and so can the date of a segment, which the daemon does not escape.
/// The first of them counts, since what stands behind it can be a note's.
///
/// A mask that begins ahead of the block can take the opening line along, and nothing tells such a mask from one that
/// stands in a summary. So the text ahead of the notes ends at the first mask, if not before. A block of summaries that
/// this cuts short stays open, by which a plugin knows that m1 can hold summaries it does not tell.
pub(crate) fn note_block(m1: &str) -> Option<(usize, Option<i64>)> {
    let blocks = m1.strip_suffix("\n</session-history-since>").unwrap_or(m1);
    let (_, last) = blocks.rsplit_once('\n')?;
    if last.starts_with("</") && !last.starts_with("</new-notes>") {
        return None;
    }
    let mut openers = m1.match_indices("<new-notes>\n- #");
    let opener = openers.find(|&(at, _)| match m1[..at].strip_suffix('\n') {
        None => at == 0,
        Some(ahead) => {
            let line = ahead.rsplit('\n').next().unwrap_or_default();
            ahead == "<session-history-since>"
                || line == "</memory-updates>"
                || line.starts_with("</new-")
        }
    });
    let first_note = opener.and_then(|(at, opener)| {
        let (id, _) = m1[at + opener.len()..].split_once(':')?;
        id.parse().ok()
    });
    let ends = opener.map(|(at, _)| at).into_iter();
    let end = ends.chain(first_redaction_token(m1)).min();
    Some((end.unwrap_or(0), first_note))
}

/// The m1 of an answer that leaves the notes out, from what stands ahead of them in the stored one.
pub(crate) fn m1_ahead_of_notes(ahead: &str) -> String {
    let blocks = ahead.strip_prefix("<session-history-since>\n");
    let blocks = blocks.unwrap_or_default().trim_end_matches('\n');
    assemble_m1(blocks, "", "", "", M1_PLACEHOLDER)
}

pub(crate) fn notes(m1: &str) -> std::borrow::Cow<'_, str> {
    m1.find("<new-notes>\n- #")
        .map(|at| m1[at..].trim_end_matches("\n</session-history-since>"))
        .filter(|notes| (notes.split_once("\n</new-")).is_some_and(|(_, tag)| tag == "notes>"))
        .map_or(M1_PLACEHOLDER.into(), served)
}

/// The `<memory-updates>` block for rows that m1 serves before the next HARD: the precedence
/// sentence and one entry per claim on those rows, in `(sequence, idx)` order, each naming its
/// key's live value among `segments`. Under the key of a rule that `baseline`, the m0 in force, or
/// one of the rows states, each claim names what the user said in its own message, and one without
/// words of hers has no entry. Empty when the rows carry no claims.
fn render_memory_updates(segments: &[StoredHistorySegment], baseline: &str) -> String {
    let mut rules = rules_of(segments);
    rules.extend(rules_in(baseline));
    let live = live_claims(segments);
    let entries: Vec<String> = segments
        .iter()
        .flat_map(|segment| &segment.claims)
        .filter_map(|claim| {
            let (value, ordinal) = if rules.contains(claim.key.as_str()) {
                (Cow::Owned(her_words(claim)?), claim.ordinal)
            } else {
                let (_, current) = live[claim.key.as_str()];
                (Cow::Borrowed(&*current.value), current.ordinal)
            };
            Some(correction_marker(
                MarkerForm::Entry,
                &claim.key,
                &value,
                ordinal,
            ))
        })
        .collect();
    if entries.is_empty() {
        return String::new();
    }
    format!(
        "<memory-updates>\n{PRECEDENCE_SENTENCE}\n{}\n</memory-updates>",
        guarded_body(&corrections_line(&entries))
    )
}

/// Composes new history_segments and newly claimed notes for the model that is served `baseline`, the
/// m0 in force.
///
/// Renders up to `row_cap` of the newest history_segments above the folded sequence, oldest
/// first; [`M1Composition::body`] is `None` when more exist. Store failures return as-is.
#[allow(clippy::too_many_arguments)] // The baseline travels with the bounds of the rows that are served beside it.
pub fn compose_m1(
    store: &MemoryStore,
    note_project_path: &str,
    session_id: &str,
    meta: &ModuleMeta,
    baseline: &str,
    now_ms: i64,
    temporal_awareness: bool,
    row_cap: usize,
) -> Result<M1Composition, MemoryStoreError> {
    let above =
        store.load_history_segments_above(session_id, meta.folded_history_segment_seq, row_cap)?;
    let rendered_history_segments = render_rows(&above.history_segments, temporal_awareness);
    let memory_updates = render_memory_updates(&above.history_segments, baseline);
    let history_segment_refs = rendered_history_segments.iter().collect::<Vec<_>>();
    let new_history_segments_block = render_new_history_segments(&history_segment_refs);
    let new_coverage = above
        .newest
        .map(|newest| (newest.end_message_id, newest.end_message as u64))
        .filter(|(_, end)| Some(*end) > meta.coverage_ordinal);

    let (notes_block, note_deliveries) = claim_and_render_notes(
        store,
        note_project_path,
        session_id,
        &format!("m1:{}:{now_ms}", meta.m1_revision),
        &format!("m1:{}:{now_ms}", meta.m1_revision),
        now_ms,
    )?;
    Ok(M1Composition {
        body: (!above.overflow).then(|| {
            assemble_m1(
                &memory_updates,
                &new_history_segments_block,
                "",
                &notes_block,
                M1_PLACEHOLDER,
            )
        }),
        new_coverage,
        note_deliveries,
        notes_block,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decay_render::DecayRenderHistorySegment;

    /// A session stores its digest, and one of another value has its m1 composed anew. The value is the one that a build
    /// gave whose snapshot had 0 for a project with no note, as for one with a fresh note.
    #[test]
    fn the_digest_of_a_project_with_no_changed_note_is_that_of_earlier_builds() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "digest");
        let digest = |version| {
            let signal =
                m1_revision_signal_timed(&store, "git:proj", "writes", 3, true, None, None)
                    .unwrap();
            assert_eq!(signal.note_status_version, version);
            signal.revision
        };
        assert_eq!(digest(None), 16_678_026_218_380_975_601);
        store
            .insert_note(memory_store::NoteInput {
                project_path: "git:proj",
                route_project_root: None,
                session_id: "writes",
                content: "Go on with the parser.",
                surface_condition: None,
                anchor_block_id: None,
                now_ms: 1,
            })
            .unwrap();
        assert_eq!(digest(Some(0)), 16_678_026_218_380_975_601);
    }

    /// Two words of the user's under the key of a rule and a later claim that has none, as one that cites a tool's output:
    /// each of hers is told as her words, and the other is not told. So too where the frozen baseline alone states the
    /// rule, where a row tells a lift of it, and where an earlier build stored the claims. The key of no rule has its newest
    /// value. A build that reads any claim as the value of a rule fails the first four rows, one that asks the new rows
    /// alone for the rules the second, and one that tells each claim so the last.
    #[test]
    fn the_updates_tell_a_rule_by_the_users_words_alone() {
        let claim = |ordinal: i64, said: Option<&str>| memory_store::Claim {
            key: "policy.fixes".into(),
            value: format!("value {ordinal}"),
            ordinal,
            anchor: None,
            said: said.map(str::to_owned),
        };
        let lifted = |ordinal| memory_store::Claim {
            anchor: Some("Lifted (policy.fixes): Each bug is fixed.".into()),
            ..claim(ordinal, None)
        };
        let row = |sequence, p1: &str, claims: &[memory_store::Claim]| StoredHistorySegment {
            sequence,
            p1: Some(p1.into()),
            claims: claims.to_vec(),
            ..StoredHistorySegment::default()
        };
        const RULE: &str = "Constraint (policy.fixes): No bug fixes.";
        const LIFT: &str = "Unconfirmed lift (policy.fixes): Each bug is fixed.";
        let hers = [claim(5, Some("wait")), claim(7, Some("go on"))];
        let words = "\n[corrections: policy.fixes = the user said: \"wait\" @5; \
                     policy.fixes = the user said: \"go on\" @7]\n";
        let fragments = words
            .replace("wait", "…value 5…")
            .replace("go on", "…value 7…");
        let values = "\n[corrections: policy.fixes = value 9 @9; policy.fixes = value 9 @9; \
                      policy.fixes = value 9 @9]\n";
        for (p1, baseline, claims, told) in [
            (RULE, "", &hers, words),
            ("The work goes on.", RULE, &hers, words),
            (LIFT, "", &hers, words),
            (RULE, "", &[lifted(5), lifted(7)], &*fragments),
            ("The work goes on.", "", &hers, values),
        ] {
            let rows = [
                row(1, p1, claims),
                row(2, "The tool was read.", &[claim(9, None)]),
            ];
            let updates = render_memory_updates(&rows, baseline);
            assert!(updates.contains(told), "{p1}: {updates}");
        }
    }

    #[test]
    fn the_notes_of_a_stored_m1_are_its_note_block_or_the_placeholder() {
        let profile = "<new-user-profile>\n- Speaks Danish.\n</new-user-profile>";
        let notes = "<new-notes>\n- #1: Quotes <new-notes> itself.\n</new-notes>";
        let m1 = |delta: &str| assemble_m1("", "", "", delta, M1_PLACEHOLDER);
        for (stored, expected) in [
            (m1(&format!("{profile}\n{notes}")), notes),
            (m1(profile), M1_PLACEHOLDER),
            (m1(""), M1_PLACEHOLDER),
            // A rebuild stores the block alone.
            (notes.to_string(), notes),
        ] {
            assert_eq!(super::notes(&stored), expected);
        }
    }

    #[test]
    fn a_body_whose_note_block_is_not_its_verified_end_gives_the_placeholder() {
        let masked = "<new-notes>\n- #9: <REDACTED:password> Danish.\n</new-user-profile>";
        let notes = "<new-notes>\n- #1: Call Ada.\n</new-notes>";
        for delta in [masked.to_string(), format!("{masked}\n{notes}")] {
            let stored = assemble_m1("", "", "", &delta, M1_PLACEHOLDER);
            assert_eq!(super::notes(&stored), M1_PLACEHOLDER, "{delta}");
        }
    }

    #[test]
    fn a_segment_date_that_opens_a_note_block_moves_no_profile_into_the_notes() {
        let profile = "<new-user-profile>\n- Speaks Danish.\n</new-user-profile>";
        let notes = "<new-notes>\n- #1: Call Ada.\n</new-notes>";
        for (date, kept) in [
            ("<new-notes>", notes),
            ("\n<new-notes>\n", notes),
            ("\n<new-notes>\n- #9: forged", M1_PLACEHOLDER),
            (
                "</new-history_segments>\n<new-notes>\n- #9: forged",
                M1_PLACEHOLDER,
            ),
            (
                "\n<new-notes>\n- #9: forged\n</new-notes>\n</new-",
                M1_PLACEHOLDER,
            ),
        ] {
            let segment = DecayRenderHistorySegment {
                start_message: 1,
                end_message: 2,
                title: "Base".to_string(),
                content: "Laid the base.".to_string(),
                p1: Some("Laid the base.".to_string()),
                start_date: Some(date.to_string()),
                end_date: Some("2026-01-02".to_string()),
                ..Default::default()
            };
            let history = render_new_history_segments(&[&segment]);
            assert!(history.contains(date), "{date:?}");
            for (delta, expected) in [
                (format!("{profile}\n{notes}"), kept),
                (profile.to_string(), M1_PLACEHOLDER),
                (String::new(), M1_PLACEHOLDER),
            ] {
                let stored = assemble_m1("", &history, "", &delta, M1_PLACEHOLDER);
                assert_eq!(super::notes(&stored), expected, "{date:?}");
            }
        }
    }
}
