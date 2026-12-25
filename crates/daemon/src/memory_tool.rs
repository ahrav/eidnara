//! Memory-tool adapter for search over history_segments and notes.
//!
//! Search combines history_segment and note hits with deterministic rank, recency,
//! and identifier ordering, and preserves store errors as [`MemoryToolError`].

use std::{borrow::Cow, cmp::Reverse, ops::Range};

use memory_store::{
    MemoryStore, MemoryStoreError, SEARCH_PAGE_ROWS, StoredHistorySegmentSearchRow,
    StoredNoteSearchRow,
};

use crate::served_text::{served, served_or_none, served_parts};

/// Failure returned by memory-tool adapters.
#[derive(thiserror::Error, Debug)]
pub enum MemoryToolError {
    #[error("store: {0}")]
    Store(MemoryStoreError),
}
impl From<MemoryStoreError> for MemoryToolError {
    fn from(e: MemoryStoreError) -> Self {
        MemoryToolError::Store(e)
    }
}

/// Field that supplied a memory-search hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemorySearchSourceKind {
    HistorySegmentTitle,
    HistorySegmentBody,
    Note,
}

/// Search hit with source-specific metadata and a bounded display snippet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemorySearchResult {
    pub source_kind: MemorySearchSourceKind,
    pub id: i64,
    pub snippet: String,
    pub category: Option<String>,
    pub sequence: Option<i64>,
    pub title: Option<String>,
    pub note_status: Option<String>,
    pub surface_condition: Option<String>,
}

/// Searches one session's history_segment titles, bodies, and notes.
///
/// Blank queries and zero limits return no rows without reading the store.
/// Matching is lowercase-based and non-regex. Title and note hits rank before
/// history_segment-body hits.
/// Equal ranks sort by descending sequence or update time, then ascending source identifier.
/// Stable sorting preserves history-before-note ties.
/// Snippets contain the match and at most 200 Unicode scalar values around it, plus truncation ellipses.
/// A text is masked by the scanner of this build before it is matched and cut, since a build before it
/// stored what its own scanner did not know. A match inside such a secret is no hit, and it gives no rank.
/// The order of the notes is read once, ahead of the first text, so one that is updated while the search goes on is met
/// once and at the place that it had.
/// The store hands its rows over in pages and looks for nothing in them, so the masked text alone says which rows are
/// hits, how they rank and where the answer ends, and a word that a placeholder brings is found like any other. The
/// notes are read on until `limit` of them are hits, the segments until `limit` titles are, or until no row is left. A
/// text that a scan left as it is, is scanned once in a process.
/// The search gives way ahead of each row, whose scan can be long, so a request that was cancelled
/// ends at the next one.
///
/// # Errors
///
/// Returns a store error if either history_segment or note search fails.
pub async fn search_history_segments_and_notes_for_session(
    store: &MemoryStore,
    project_path: &str,
    session_id: &str,
    query: &str,
    limit: usize,
) -> Result<Vec<MemorySearchResult>, MemoryToolError> {
    let query = query.trim();
    if query.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }

    // Both kinds come newest first, so of one rank the first `limit` hits stand ahead of every later one.
    let mut notes = Vec::new();
    // Read once: the walk gives way between its rows, and a note that is updated in the meantime keeps its place here.
    let places = store.note_places(project_path, session_id)?;
    for page in places.chunks(SEARCH_PAGE_ROWS) {
        if notes.len() == limit {
            break;
        }
        let mut rows = store.notes_by_id(project_path, session_id, page)?;
        for place in page {
            if notes.len() == limit {
                break;
            }
            // A note that is gone by now has no text to look through.
            let Some(note) = rows.remove(&place.id) else {
                continue;
            };
            tokio::task::yield_now().await;
            if let Some(hit) = note_hit(note, query) {
                notes.push((Reverse(place.updated_at_ms), hit));
            }
        }
    }
    let (mut titles, mut bodies) = (Vec::new(), Vec::new());
    let (mut before, mut has_more) = (None, true);
    while has_more && titles.len() < limit {
        let rows = store.history_segments_newest_first(session_id, before)?;
        before = rows.last().map(|row| row.sequence);
        has_more = rows.len() == SEARCH_PAGE_ROWS;
        for row in rows {
            if titles.len() == limit {
                break;
            }
            tokio::task::yield_now().await;
            // A body is scanned only while the hits that rank ahead of it leave a place.
            let wants_body = notes.len() + titles.len() + bodies.len() < limit;
            let Some(hit) = history_segment_hit(row, query, wants_body) else {
                continue;
            };
            if hit.source_kind == MemorySearchSourceKind::HistorySegmentTitle {
                titles.push((Reverse(hit.id), hit));
            } else {
                bodies.push(hit);
            }
        }
    }

    titles.append(&mut notes);
    titles.sort_by_key(|(newest, hit)| (*newest, hit.id));
    let ranked = titles.into_iter().map(|(_, hit)| hit).chain(bodies);
    Ok(ranked.take(limit).collect())
}

/// The hit of a segment in its title, or in its body where `wants_body`. A field whose scan fails is not looked through
/// and is shown as one placeholder; the other fields of its row are searched and shown.
fn history_segment_hit(
    row: StoredHistorySegmentSearchRow,
    query: &str,
    wants_body: bool,
) -> Option<MemorySearchResult> {
    let title = masked(&row.title);
    let title_hit = title
        .as_deref()
        .and_then(|title| Some((title, first_match(title, query)?)));
    let (source_kind, snippet) = if let Some((title, hit)) = title_hit {
        (
            MemorySearchSourceKind::HistorySegmentTitle,
            snippet_around_match(title, hit, SEARCH_SNIPPET_CONTEXT),
        )
    } else {
        if !wants_body {
            return None;
        }
        let body = history_segment_body(&row)?;
        let hit = first_match(&body, query)?;
        (
            MemorySearchSourceKind::HistorySegmentBody,
            snippet_around_match(&body, hit, SEARCH_SNIPPET_CONTEXT),
        )
    };
    Some(MemorySearchResult {
        source_kind,
        id: row.sequence,
        snippet,
        category: None,
        sequence: Some(row.sequence),
        title: Some(title.unwrap_or_else(|| served(&row.title).into_owned())),
        note_status: None,
        surface_condition: None,
    })
}

/// The hit of a note in its content or else in its condition. A field whose scan fails is taken as
/// [`history_segment_hit`] takes it.
fn note_hit(note: StoredNoteSearchRow, query: &str) -> Option<MemorySearchResult> {
    let content = masked(&note.content);
    let condition = note.surface_condition.as_deref();
    let surface_condition = condition.and_then(masked);
    let hit_in = |text: &str| {
        let hit = first_match(text, query)?;
        Some(snippet_around_match(text, hit, SEARCH_SNIPPET_CONTEXT))
    };
    let snippet = content
        .as_deref()
        .and_then(hit_in)
        .or_else(|| surface_condition.as_deref().and_then(hit_in))?;
    let surface_condition =
        surface_condition.or_else(|| condition.map(|text| served(text).into_owned()));
    Some(MemorySearchResult {
        source_kind: MemorySearchSourceKind::Note,
        id: note.id,
        snippet,
        category: None,
        sequence: None,
        title: None,
        note_status: Some(note.status),
        surface_condition,
    })
}

/// `None` where the scan cannot say that it found all; such a text is not looked through.
fn masked(text: &str) -> Option<String> {
    served_or_none(text).map(Cow::into_owned)
}

/// The content of a segment and its tiers, masked, each text once; `None` where none of them can be judged. Each is judged
/// by itself and in the whole, for a secret that only the text ahead of it tells. A copy is taken out ahead of the whole,
/// where the end of the one would tell a secret at the start of the other, and once more behind it. Which of them are equal
/// is asked of the masked texts alone: two that differ in a secret would else stand here twice, or be judged in another
/// setting, and tell that they differ. What is left without the copies is a text of its own and scanned once more.
fn history_segment_body(row: &StoredHistorySegmentSearchRow) -> Option<String> {
    let tiers = [&row.p1, &row.p2, &row.p3, &row.p4];
    let texts = std::iter::once(row.content.as_str())
        .chain(tiers.into_iter().flatten().map(|tier| tier.as_str()))
        .filter(|text| !text.is_empty());
    let mut alone: Vec<Cow<'_, str>> = Vec::new();
    let mut stored: Vec<&str> = Vec::new();
    for text in texts {
        if let Some(served) = served_or_none(text).filter(|served| !alone.contains(served)) {
            alone.push(served);
            stored.push(text);
        }
    }
    let mut parts: Vec<Cow<'_, str>> = Vec::new();
    for part in served_parts(&stored, "\n").into_iter().flatten() {
        if !parts.contains(&part) {
            parts.push(part);
        }
    }
    if parts.is_empty() {
        return None;
    }
    masked(&parts.join("\n"))
}

/// Case-insensitive search returning the match's byte range in `text`, not in its folded form.
///
/// Lowering turns a capital sigma at the end of a word into a final one. That one is taken for any other, in the text as
/// in the query, so what stands around a word decides nothing. Lowering can change byte length (`İ` gives two code
/// points), so the range runs from the character that the match begins in to the end of the one that it ends in.
fn first_match(text: &str, query: &str) -> Option<Range<usize>> {
    let folded = |text: &str| text.to_lowercase().replace('ς', "σ");
    let needle = folded(query);
    let hit = folded(text).find(&needle)?;
    let (mut start, mut at) = (0, 0);
    for (index, ch) in text.char_indices() {
        if at <= hit {
            start = index;
        }
        at += ch.to_lowercase().map(char::len_utf8).sum::<usize>();
        if at >= hit + needle.len() {
            return Some(start..index + ch.len_utf8());
        }
    }
    None
}

const SEARCH_SNIPPET_CONTEXT: usize = 100;

/// Returns `hit` with up to `context` bytes on each side, so at most `2 * context` chars around the match.
///
/// An ellipsis marks each side where the window cuts `text`.
pub(crate) fn snippet_around_match(text: &str, hit: Range<usize>, context: usize) -> String {
    snippet_window_around_match(text, hit, context).0
}

/// `snippet_around_match` with `true` when the window cut `text` at either side.
pub(crate) fn snippet_window_around_match(
    text: &str,
    hit: Range<usize>,
    context: usize,
) -> (String, bool) {
    debug_assert!(hit.start <= hit.end && hit.end <= text.len());
    debug_assert!(text.is_char_boundary(hit.start) && text.is_char_boundary(hit.end));

    let mut start = hit.start.saturating_sub(context);
    while start > 0 && !text.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = (hit.end + context).min(text.len());
    while end < text.len() && !text.is_char_boundary(end) {
        end += 1;
    }

    let prefix = if start > 0 { "…" } else { "" };
    let suffix = if end < text.len() { "…" } else { "" };
    (
        format!("{prefix}{}{suffix}", text[start..end].trim()),
        start > 0 || end < text.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `search` answers, and how often it gave way on the way there.
    fn answer<F: Future>(search: F) -> (F::Output, usize) {
        use std::task::{Context, Poll, Waker};

        let mut search = std::pin::pin!(search);
        let mut waits = 0;
        loop {
            match search
                .as_mut()
                .poll(&mut Context::from_waker(Waker::noop()))
            {
                Poll::Ready(answer) => return (answer, waits),
                Poll::Pending => waits += 1,
            }
        }
    }

    #[test]
    fn search_refills_rejected_candidates_and_preserves_rank_and_ties() {
        use memory_store::{CoreState, ModuleMeta, NoteInput, StoredHistorySegment};

        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "memory-tool-test");
        store
            .commit("session", None, &CoreState::empty(), &ModuleMeta::default())
            .unwrap();
        let notes = [("ος", 1), ("ΟΣ", 1000), ("no hit", 500)];
        for (index, (content, now_ms)) in notes.into_iter().enumerate() {
            let note = store
                .insert_note(NoteInput {
                    project_path: "project",
                    route_project_root: None,
                    session_id: "session",
                    content,
                    surface_condition: None,
                    anchor_block_id: None,
                    now_ms,
                })
                .unwrap();
            assert_eq!(note.id, index as i64 + 1);
        }
        let rows: Vec<_> = [(1, "ος", "title body"), (100, "newer body", "ος")]
            .into_iter()
            .enumerate()
            .map(|(index, (sequence, title, content))| StoredHistorySegment {
                sequence,
                start_message: index as i64 * 2,
                end_message: index as i64 * 2 + 1,
                start_message_id: format!("start-{index}"),
                end_message_id: format!("end-{index}"),
                title: title.into(),
                content: content.into(),
                ..Default::default()
            })
            .collect();
        store.replace_history_segments("session", &rows).unwrap();

        let expected = [
            (MemorySearchSourceKind::Note, 2, "ΟΣ"),
            (MemorySearchSourceKind::HistorySegmentTitle, 1, "ος"),
            (MemorySearchSourceKind::Note, 1, "ος"),
            (MemorySearchSourceKind::HistorySegmentBody, 100, "ος"),
        ];
        for limit in 1..=expected.len() {
            let (results, waits) = answer(search_history_segments_and_notes_for_session(
                &store, "project", "session", "ΟΣ", limit,
            ));
            let results = results.unwrap();
            // The two segments, and of the three notes those up to the last that was asked for.
            assert_eq!(waits, if limit == 1 { 3 } else { 5 });
            assert_eq!(
                results
                    .iter()
                    .map(|hit| (hit.source_kind, hit.id, hit.snippet.as_str()))
                    .collect::<Vec<_>>(),
                expected[..limit]
            );
        }
    }

    #[test]
    fn a_secret_that_an_older_scanner_stored_is_masked_and_is_no_hit() {
        use memory_store::{CoreState, ModuleMeta, NoteInput, StoredHistorySegment};

        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "memory-tool-masks");
        store
            .commit("session", None, &CoreState::empty(), &ModuleMeta::default())
            .unwrap();
        store
            .insert_note(NoteInput {
                project_path: "project",
                route_project_root: None,
                session_id: "session",
                content: "a note",
                surface_condition: None,
                anchor_block_id: None,
                now_ms: 1,
            })
            .unwrap();
        let segment = StoredHistorySegment {
            sequence: 1,
            end_message: 1,
            start_message_id: "start".into(),
            end_message_id: "end".into(),
            title: "Release".into(),
            content: "a body".into(),
            ..Default::default()
        };
        store
            .replace_history_segments("session", &[segment])
            .unwrap();
        // The store masks what it takes in, so the older texts are written past it.
        let secret = ["Zx9", "!kq7"].concat();
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE history_segments SET content='the host, passphrase: {secret}';
                 UPDATE notes SET content='sign with GPG_PASSPHRASE={secret} set';"
            ))
            .unwrap();
        let find = |query: &str| {
            let search = search_history_segments_and_notes_for_session(
                &store, "project", "session", query, 5,
            );
            answer(search)
                .0
                .unwrap()
                .into_iter()
                .map(|hit| hit.snippet)
                .collect::<Vec<_>>()
        };
        assert_eq!(find("host"), ["the host, passphrase: <REDACTED:password>"]);
        assert_eq!(
            find("sign"),
            ["sign with GPG_PASSPHRASE=<REDACTED:password> set"]
        );
        assert_eq!(find(&secret), Vec::<String>::new());

        // What the content says ahead of a tier makes a secret of all that the tier quotes, beyond the one it holds.
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE history_segments SET content='the session token =',
                     p1='\"correct GPG_PASSPHRASE={secret} horse\"';"
            ))
            .unwrap();
        assert_eq!(
            find("session"),
            ["the session token =\n\"<REDACTED:token>\""]
        );
        assert_eq!(find("horse"), Vec::<String>::new());

        // A text that begins with a quotation and ends on the name of a secret is stored twice. It hides nothing.
        let open = "\"Harbor first\" is the rule, and behind it comes the token =";
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE history_segments SET content='{open}', p1='{open}';"
            ))
            .unwrap();
        assert_eq!(find("harbor"), [open]);
        let note = "sign with GPG_PASSPHRASE=<REDACTED:password> set";
        assert_eq!(find("redacted"), [note]);
    }

    #[test]
    fn a_title_that_matches_inside_a_secret_alone_goes_behind_one_that_shows_the_match() {
        use memory_store::{CoreState, ModuleMeta, StoredHistorySegment};

        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "memory-tool-rank");
        store
            .commit("session", None, &CoreState::empty(), &ModuleMeta::default())
            .unwrap();
        let segments = [1, 2].map(|sequence| StoredHistorySegment {
            sequence,
            start_message: sequence,
            end_message: sequence,
            start_message_id: format!("start-{sequence}"),
            end_message_id: format!("end-{sequence}"),
            title: "Release".into(),
            content: "a body".into(),
            ..Default::default()
        });
        store
            .replace_history_segments("session", &segments)
            .unwrap();
        // The older title shows the word. The newer one has it inside a secret, and its body shows it.
        let secret = ["harbor9", "!kq7"].concat();
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE history_segments SET title='the harbor plan' WHERE sequence=1;
                 UPDATE history_segments SET title='GPG_PASSPHRASE={secret}',
                     content='we met at the harbor' WHERE sequence=2;"
            ))
            .unwrap();
        let find = |limit: usize| {
            let search = search_history_segments_and_notes_for_session(
                &store, "project", "session", "harbor", limit,
            );
            answer(search)
                .0
                .unwrap()
                .into_iter()
                .map(|hit| (hit.source_kind, hit.id))
                .collect::<Vec<_>>()
        };
        let title = (MemorySearchSourceKind::HistorySegmentTitle, 1);
        let body = (MemorySearchSourceKind::HistorySegmentBody, 2);
        assert_eq!(find(1), [title]);
        assert_eq!(find(2), [title, body]);
    }

    /// Of each kind more rows than the store hands over at once hold the word inside a secret alone, and the oldest one
    /// shows it.
    #[test]
    fn a_full_page_of_rows_that_match_inside_a_secret_alone_keeps_no_hit_out() {
        use memory_store::{CoreState, ModuleMeta, NoteInput, StoredHistorySegment};

        const MANY: i64 = SEARCH_PAGE_ROWS as i64 + 1;
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "memory-tool-pages");
        store
            .commit("session", None, &CoreState::empty(), &ModuleMeta::default())
            .unwrap();
        // The oldest shows the word in its title, the one behind it in its body.
        let segments: Vec<_> = (1..=2 + 2 * MANY)
            .map(|sequence| {
                let shows_at = |at: i64| if sequence == at { "a harbor" } else { "a body" };
                StoredHistorySegment {
                    sequence,
                    start_message: sequence,
                    end_message: sequence,
                    start_message_id: format!("start-{sequence}"),
                    end_message_id: format!("end-{sequence}"),
                    title: shows_at(1).into(),
                    content: shows_at(2).into(),
                    ..Default::default()
                }
            })
            .collect();
        store
            .replace_history_segments("session", &segments)
            .unwrap();
        for now_ms in 1..=1 + MANY {
            store
                .insert_note(NoteInput {
                    project_path: "project",
                    route_project_root: None,
                    session_id: "session",
                    content: "a harbor",
                    surface_condition: None,
                    anchor_block_id: None,
                    now_ms,
                })
                .unwrap();
        }
        let secret = ["GPG_PASSPHRASE=", "harbor9", "!kq7"].concat();
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE history_segments SET title='{secret}' WHERE sequence BETWEEN 3 AND {};
                 UPDATE history_segments SET content='{secret}' WHERE sequence > {};
                 UPDATE notes SET content='{secret}' WHERE id > 1;",
                2 + MANY,
                2 + MANY,
            ))
            .unwrap();
        let find = |limit: usize| {
            let search = search_history_segments_and_notes_for_session(
                &store, "project", "session", "harbor", limit,
            );
            let hits = answer(search).0.unwrap().into_iter();
            hits.map(|hit| (hit.source_kind, hit.id))
                .collect::<Vec<_>>()
        };
        let hits = [
            (MemorySearchSourceKind::HistorySegmentTitle, 1),
            (MemorySearchSourceKind::Note, 1),
            (MemorySearchSourceKind::HistorySegmentBody, 2),
        ];
        for limit in 1..=4 {
            assert_eq!(find(limit), hits[..limit.min(3)]);
        }
    }

    /// A word that the mask brings into an old title ranks its segment ahead of newer bodies that show it, and of two
    /// notes of one time the lower id stands first, whatever the limit.
    #[test]
    fn the_first_hits_are_the_best_of_all_by_what_is_served() {
        use memory_store::{CoreState, ModuleMeta, NoteInput, StoredHistorySegment};

        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "memory-tool-best");
        store
            .commit("session", None, &CoreState::empty(), &ModuleMeta::default())
            .unwrap();
        let segments = [1, 2, 3].map(|sequence| StoredHistorySegment {
            sequence,
            start_message: sequence,
            end_message: sequence,
            start_message_id: format!("start-{sequence}"),
            end_message_id: format!("end-{sequence}"),
            title: "Release".into(),
            content: "a password plan".into(),
            ..Default::default()
        });
        store
            .replace_history_segments("session", &segments)
            .unwrap();
        for content in ["a harbor", "the harbor"] {
            store
                .insert_note(NoteInput {
                    project_path: "project",
                    route_project_root: None,
                    session_id: "session",
                    content,
                    surface_condition: None,
                    anchor_block_id: None,
                    now_ms: 7,
                })
                .unwrap();
        }
        store
            .execute_tag_sql_for_test(
                &[
                    "UPDATE history_segments SET title='GPG_PASSPHRASE=",
                    "harbor9!kq7' WHERE sequence=1;",
                ]
                .concat(),
            )
            .unwrap();
        for (query, best) in [("password", [1, 3, 2].as_slice()), ("harbor", &[1, 2])] {
            for limit in 1..=best.len() {
                let search = search_history_segments_and_notes_for_session(
                    &store, "project", "session", query, limit,
                );
                let hits = answer(search).0.unwrap().into_iter();
                let hits: Vec<_> = hits.map(|hit| hit.id).collect();
                assert_eq!(hits, best[..limit], "{query}");
            }
        }
    }

    /// More notes than a page holds have one update time. While the search goes on, one that it has not met yet is
    /// updated, one that it has met is, and one is deleted: each of the others is a hit once, in the order of the start.
    #[test]
    fn a_note_that_is_updated_while_the_search_goes_on_is_a_hit_once() {
        use memory_store::NoteInput;
        use std::task::{Context, Poll, Waker};

        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "memory-tool-touched");
        for index in 1..=120 {
            store
                .insert_note(NoteInput {
                    project_path: "project",
                    route_project_root: None,
                    session_id: "session",
                    content: &format!("harbor {index}"),
                    surface_condition: None,
                    anchor_block_id: None,
                    now_ms: 7,
                })
                .unwrap();
        }
        let mut search = std::pin::pin!(search_history_segments_and_notes_for_session(
            &store, "project", "session", "harbor", 500,
        ));
        let mut context = Context::from_waker(Waker::noop());
        for _ in 0..10 {
            assert!(search.as_mut().poll(&mut context).is_pending());
        }
        // The store lets no plain SQL delete a note, so its trigger goes first.
        store
            .execute_tag_sql_for_test(
                "UPDATE notes SET updated_at_ms=9 WHERE id IN (3, 110);
                 UPDATE notes SET updated_at_ms=5 WHERE id=4;
                 DROP TRIGGER notes_ownership_delete;
                 DELETE FROM notes WHERE id=115;",
            )
            .unwrap();
        let hits = loop {
            if let Poll::Ready(hits) = search.as_mut().poll(&mut context) {
                break hits.unwrap();
            }
        };
        let hits: Vec<_> = hits.iter().map(|hit| hit.id).collect();
        let met: Vec<_> = (1..=120).filter(|id| *id != 115).collect();
        assert_eq!(hits, met);
    }

    /// A title, a body, a note and a note's condition, each with `text` in its place, and what `queries` find in them.
    fn found_in_each_place(name: &str, text: &str, queries: &[&str]) -> Vec<Vec<String>> {
        use memory_store::{CoreState, ModuleMeta, NoteInput, StoredHistorySegment};

        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), name);
        store
            .commit("session", None, &CoreState::empty(), &ModuleMeta::default())
            .unwrap();
        let segments = [1, 2].map(|sequence| StoredHistorySegment {
            sequence,
            start_message: sequence,
            end_message: sequence,
            start_message_id: format!("start-{sequence}"),
            end_message_id: format!("end-{sequence}"),
            title: "Release".into(),
            content: "a body".into(),
            ..Default::default()
        });
        store
            .replace_history_segments("session", &segments)
            .unwrap();
        for surface_condition in [None, Some("a condition")] {
            store
                .insert_note(NoteInput {
                    project_path: "project",
                    route_project_root: None,
                    session_id: "session",
                    content: "a memo",
                    surface_condition,
                    anchor_block_id: None,
                    now_ms: 7,
                })
                .unwrap();
        }
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE history_segments SET title='{text}' WHERE sequence=1;
                 UPDATE history_segments SET content='{text}' WHERE sequence=2;
                 UPDATE notes SET content='{text}' WHERE surface_condition IS NULL;
                 UPDATE notes SET surface_condition='{text}' WHERE surface_condition IS NOT NULL;"
            ))
            .unwrap();
        let found = |query: &&str| {
            let search = search_history_segments_and_notes_for_session(
                &store, "project", "session", query, 25,
            );
            let hits = answer(search).0.unwrap().into_iter();
            hits.map(|hit| hit.snippet).collect::<Vec<_>>()
        };
        queries.iter().map(found).collect()
    }

    /// What is asked for stands in the placeholder, across its edge, or in the secret, which decides nothing: `te` stands
    /// in the first secret and in the placeholder, `da` in the placeholder alone.
    #[test]
    fn a_masked_text_is_searched_as_it_is_shown_whatever_its_secret_holds() {
        let shown = vec!["GPG_PASSPHRASE=<REDACTED:password>".to_owned(); 4];
        for secret in ["lantern", "harbour"] {
            let text = ["GPG_PASSPHRASE=", secret, "!kq7-9"].concat();
            let found = found_in_each_place(
                secret,
                &text,
                &["te", "da", "phrase=<red", secret, "kq7", "gpg_"],
            );
            let none = Vec::new();
            assert_eq!(
                found,
                [&shown, &shown, &shown, &none, &none, &shown].map(Vec::clone)
            );
        }
    }

    /// A text that this build cannot scan is no hit and is not shown. What stands beside it is.
    #[test]
    fn a_field_whose_scan_fails_takes_only_itself_out() {
        let long = crate::served_text::tests::unscannable();
        let found = found_in_each_place(
            "memory-tool-unscannable",
            &long,
            &["body", "release", "memo", "filler"],
        );
        assert_eq!(
            found,
            [vec!["a body"], vec!["Release"], vec!["a memo"], vec![]]
        );

        let note = |content: &str, condition: &str| StoredNoteSearchRow {
            id: 1,
            content: content.into(),
            status: "active".into(),
            surface_condition: Some(condition.into()),
        };
        let hit = note_hit(note(&long, "at the pier"), "pier").unwrap();
        assert_eq!(hit.snippet, "at the pier");
        let hit = note_hit(note("a memo", &long), "memo").unwrap();
        assert_eq!(hit.surface_condition.as_deref(), Some("<REDACTED:secret>"));
    }

    /// Two tiers show one text, whether the secrets behind it are equal or not.
    #[test]
    fn a_body_tells_not_whether_two_masked_secrets_are_equal() {
        use memory_store::StoredHistorySegmentSearchRow;

        let text = |secret: &str| ["GPG_PASSPHRASE=", secret, "!kq7-9 at the pier"].concat();
        let body = |secret: &str| {
            history_segment_body(&StoredHistorySegmentSearchRow {
                content: text("lantern"),
                p1: Some(text(secret)),
                p2: Some("a tier".into()),
                p3: Some("a tier".into()),
                ..Default::default()
            })
        };
        let shown = "GPG_PASSPHRASE=<REDACTED:password> at the pier\na tier";
        assert_eq!(body("lantern").as_deref(), Some(shown));
        assert_eq!(body("harbour").as_deref(), Some(shown));
    }

    #[test]
    fn a_word_that_ends_on_a_capital_sigma_is_found_in_each_letter_case() {
        let shown = vec!["ΟΔΟΣ 5, CAFÉ".to_owned(); 4];
        let found = found_in_each_place(
            "memory-tool-sigma",
            &shown[0],
            &["ΟΔΟΣ", "οδος", "οδοσ", "ΟΔΟΣ 5", "café", "ΔΟΣΑ"],
        );
        assert_eq!(found[..5], vec![shown; 5]);
        assert!(found[5].is_empty());
        let hit = first_match("ΟΔΟΣΑ", "οδος").expect("match");
        assert_eq!(&"ΟΔΟΣΑ"[hit], "ΟΔΟΣ");
    }

    #[test]
    fn case_insensitive_match_offsets_map_back_to_the_source_text() {
        // `İ` (U+0130) lowercases to `i` plus U+0307, so the folded text is longer than the source.
        let text = format!("{}needle tail", "İ".repeat(40));
        let hit = first_match(&text, "NEEDLE").expect("match");
        assert_eq!(&text[hit.clone()], "needle");
        let snippet = snippet_around_match(&text, hit, SEARCH_SNIPPET_CONTEXT);
        assert!(
            snippet.contains("needle tail"),
            "snippet must cover the real match, got {snippet:?}"
        );
        assert!(first_match("plain", "PLAIN").is_some());
        assert!(first_match("plain", "absent").is_none());
    }
}
