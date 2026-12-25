//! Memory-tool adapter for search over history_segments and notes.
//!
//! Search combines history_segment and note hits with deterministic rank, recency,
//! and identifier ordering, and preserves store errors as [`MemoryToolError`].

use std::{cmp::Reverse, ops::Range};

use context_core::redaction::redact_windowed_durable_text;
use memory_store::{
    MemoryStore, MemoryStoreError, StoredHistorySegmentSearchRow, StoredNoteSearchRow,
};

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

#[derive(Debug)]
enum SearchCandidate {
    History {
        row: StoredHistorySegmentSearchRow,
        title_match: Option<Range<usize>>,
    },
    Note(StoredNoteSearchRow),
}

/// Searches one session's history_segment titles, bodies, and notes.
///
/// Blank queries and zero limits return no rows without reading the store.
/// Matching is lowercase-based and non-regex. Title and note hits rank before
/// history_segment-body hits.
/// Equal ranks sort by descending sequence or update time, then ascending source identifier.
/// Stable sorting preserves history-before-note ties.
/// Candidates sort before body and note verification to avoid scanning lower-ranked text.
/// Verification skips non-matches until the limit is filled or candidates run out.
/// Snippets contain the match and at most 200 Unicode scalar values around it, plus truncation ellipses.
/// A text is masked by the scanner of this build before it is matched and cut, since a build before it
/// stored what its own scanner did not know. A match inside such a secret is no hit, and it gives no rank
/// either: the titles are masked ahead of the sort.
/// The store hands over at most 100 history_segments and 100 notes, chosen by the stored text. Where that
/// many rows match inside a secret alone, a match in a row behind them is not found.
/// The search gives way ahead of each candidate, whose scan can be long, so a request that was cancelled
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

    let mut candidates: Vec<_> = store
        .search_history_segments_like(session_id, query)?
        .into_iter()
        .filter_map(|mut row| {
            row.title = masked(&row.title)?;
            Some(SearchCandidate::History {
                title_match: first_match(&row.title, query),
                row,
            })
        })
        .collect();
    candidates.extend(
        store
            .search_notes_like(project_path, session_id, query)?
            .into_iter()
            .map(SearchCandidate::Note),
    );

    candidates.sort_by_key(SearchCandidate::sort_key);
    let mut results = Vec::new();
    for candidate in candidates {
        if results.len() == limit {
            break;
        }
        tokio::task::yield_now().await;
        results.extend(candidate.into_result(query));
    }
    Ok(results)
}

impl SearchCandidate {
    fn sort_key(&self) -> (u8, Reverse<i64>, i64) {
        match self {
            Self::History { row, title_match } => (
                if title_match.is_some() { 1 } else { 2 },
                Reverse(row.sequence),
                row.sequence,
            ),
            Self::Note(note) => (1, Reverse(note.updated_at_ms), note.id),
        }
    }

    fn into_result(self, query: &str) -> Option<MemorySearchResult> {
        match self {
            Self::History { row, title_match } => {
                let (source_kind, snippet) = if let Some(hit) = title_match {
                    (
                        MemorySearchSourceKind::HistorySegmentTitle,
                        snippet_around_match(&row.title, hit, SEARCH_SNIPPET_CONTEXT),
                    )
                } else {
                    let body = masked(&history_segment_body_text(&row))?;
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
                    title: Some(row.title),
                    note_status: None,
                    surface_condition: None,
                })
            }
            Self::Note(note) => {
                let content = masked(&note.content)?;
                let surface_condition = match note.surface_condition.as_deref() {
                    Some(condition) => Some(masked(condition)?),
                    None => None,
                };
                let (matched_text, hit) = if let Some(hit) = first_match(&content, query) {
                    (content.as_str(), hit)
                } else {
                    let condition = surface_condition.as_deref()?;
                    (condition, first_match(condition, query)?)
                };
                Some(MemorySearchResult {
                    source_kind: MemorySearchSourceKind::Note,
                    id: note.id,
                    snippet: snippet_around_match(matched_text, hit, SEARCH_SNIPPET_CONTEXT),
                    category: None,
                    sequence: None,
                    title: None,
                    note_status: Some(note.status),
                    surface_condition,
                })
            }
        }
    }
}

/// `None` where the scan cannot say that it found all; such a text is no hit.
fn masked(text: &str) -> Option<String> {
    Some(redact_windowed_durable_text(text, usize::MAX).ok()?.text)
}

fn history_segment_body_text(history_segment: &StoredHistorySegmentSearchRow) -> String {
    let mut parts = Vec::new();
    push_unique_text(&mut parts, &history_segment.content);
    for tier in [
        &history_segment.p1,
        &history_segment.p2,
        &history_segment.p3,
        &history_segment.p4,
    ] {
        if let Some(text) = tier.as_deref() {
            push_unique_text(&mut parts, text);
        }
    }
    parts.join("\n")
}

fn push_unique_text(parts: &mut Vec<String>, text: &str) {
    if !text.is_empty() && !parts.iter().any(|part| part == text) {
        parts.push(text.to_string());
    }
}

/// Case-insensitive search returning the match's byte range in `text`, not in its folded form.
///
/// Lowercasing can change byte length (`İ` folds to two code points), so the folded string
/// carries a byte-offset map back to the source.
fn first_match(text: &str, query: &str) -> Option<Range<usize>> {
    let needle = query.to_lowercase();
    let mut folded = String::with_capacity(text.len());
    let mut source_offsets = Vec::with_capacity(text.len() + 1);
    for (index, ch) in text.char_indices() {
        for lowered in ch.to_lowercase() {
            let start = folded.len();
            folded.push(lowered);
            source_offsets.extend(std::iter::repeat_n(index, folded.len() - start));
        }
    }
    source_offsets.push(text.len());
    let hit = folded.find(&needle)?;
    let start = source_offsets[hit];
    let end = source_offsets[hit + needle.len()];
    Some(start..end)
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
        // SQL folds `ΟΣ` to `ος`, but scalar-by-scalar verification produces `οσ`.
        for (index, (content, now_ms)) in [("ος", 1), ("ΟΣ", 1000)].into_iter().enumerate() {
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

        assert_eq!(
            store
                .search_notes_like("project", "session", "ΟΣ")
                .unwrap()
                .len(),
            2
        );
        let expected = [
            (MemorySearchSourceKind::HistorySegmentTitle, 1),
            (MemorySearchSourceKind::Note, 1),
            (MemorySearchSourceKind::HistorySegmentBody, 100),
        ];
        for limit in 1..=expected.len() {
            let (results, waits) = answer(search_history_segments_and_notes_for_session(
                &store, "project", "session", "ΟΣ", limit,
            ));
            let results = results.unwrap();
            // The first candidate is no hit, and none behind the last hit is read.
            assert_eq!(waits, limit + 1);
            assert_eq!(
                results
                    .iter()
                    .map(|hit| (hit.source_kind, hit.id))
                    .collect::<Vec<_>>(),
                expected[..limit]
            );
            assert!(results.iter().all(|hit| hit.snippet == "ος"));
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
