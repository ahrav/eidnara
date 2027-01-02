//! Memory-tool adapter for search over history_segments and notes.
//!
//! Search combines history_segment and note hits with deterministic rank, recency,
//! and identifier ordering, and preserves store errors as [`MemoryToolError`].

use std::{borrow::Cow, cmp::Reverse, collections::VecDeque, ops::Range};

use context_core::redaction::{blanked_redaction_tokens, without_redaction_tokens};
use memory_store::{
    MemoryStore, MemoryStoreError, SEARCH_PAGE_ROWS, StoredHistorySegmentSearchRow,
    StoredNoteSearchRow,
};

use crate::decay_render::single_line_title;
use crate::served_text::{served, served_in_wholes, served_or_none};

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
    /// The first and the last message that a summary stands for, where the search went by words.
    pub messages: Option<(i64, i64)>,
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
/// stored what its own scanner did not know. A match inside such a secret is no hit, and it gives no rank. The title and
/// the texts of a segment are judged together, since one can tell a secret in the other.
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
            // A body is looked through only while the hits that rank ahead of it leave a place.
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

/// Searches the summaries of one session by the words of `query`, the oldest too, which no request may show any more.
///
/// A summary is a hit where it holds the whole query, or two of its words, or the word of a query of one. The whole query
/// ranks first, by itself ahead of a part of a longer word, then the weight of the words, and of equal ones the newer
/// summary comes first. A word weighs the more, the
/// fewer summaries of the session hold it, as in the search hint: "what" and "did" stand in many. Words are those that the
/// hint takes for such, and a mark in the place of a secret has none. A hit shows the fullest text of its summary, cut to
/// some `2 * WORDS_SNIPPET_CONTEXT` bytes around the whole query, or else around the first place of the heaviest word that
/// it holds, and from its beginning where only the title or a tier holds one. Each text is masked ahead of the match, as
/// [`search_history_segments_and_notes_for_session`] does it, and the search gives way ahead of each row.
///
/// The weights are known behind the last row alone. So a first walk holds of each hit which words it has, and a second one
/// reads the best once more until `limit` of them are shown. The history can be cut and written anew between the two, and
/// a place in it then holds another summary. One that stands for other messages by then, or has other words of the query,
/// is left out, and the next best takes its place.
///
/// # Errors
///
/// Returns a store error if the summaries cannot be read.
pub async fn search_history_segments_by_words(
    store: &MemoryStore,
    session_id: &str,
    query: &str,
    limit: usize,
) -> Result<Vec<MemorySearchResult>, MemoryToolError> {
    let query = query.trim();
    if query.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }
    let question = Question::new(query);
    let mut tally = Tally::of(&question);
    let (mut before, mut has_more) = (None, true);
    while has_more {
        let rows = store.history_segments_newest_first(session_id, before)?;
        before = rows.last().map(|row| row.sequence);
        has_more = rows.len() == SEARCH_PAGE_ROWS;
        for row in rows {
            tokio::task::yield_now().await;
            let Some(held) = ServedSegment::of(&row).and_then(|shown| question.held_in(&shown))
            else {
                continue;
            };
            tally.take(StoredPlace::of(&row), held);
        }
    }
    let (weights, ranked) = tally.ranked();
    let mut found = Vec::new();
    for (place, held) in ranked {
        if found.len() == limit {
            break;
        }
        tokio::task::yield_now().await;
        let row = store.history_segment_at(session_id, place.sequence)?;
        let row = row.filter(|row| StoredPlace::of(row) == place);
        found.extend(row.and_then(|row| question.hit_in(row, held, &weights)));
    }
    Ok(found)
}

/// Where a summary stands in the history, and the messages that it stands for.
#[derive(PartialEq, Eq)]
struct StoredPlace {
    sequence: i64,
    messages: (i64, i64),
}

impl StoredPlace {
    fn of(row: &StoredHistorySegmentSearchRow) -> Self {
        Self {
            sequence: row.sequence,
            messages: (row.start_message, row.end_message),
        }
    }
}

/// What a search by words looks for.
pub(crate) struct Question {
    /// The whole query as [`folded`] gives it, without a mark in it, and so are the words.
    whole: String,
    /// In order, each once.
    words: Vec<String>,
}

/// How a summary holds the whole query, the better way behind the other.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Whole {
    Absent,
    /// It begins or ends inside a longer word alone.
    InsideAWord,
    ByItself,
}

/// What one summary, or one output of a tool, has of a question.
#[derive(PartialEq, Eq)]
pub(crate) struct Held {
    whole: Whole,
    /// The places of the words in the question, in order.
    words: Vec<usize>,
}

impl Held {
    fn weight(&self, weights: &[f64]) -> f64 {
        match self.whole {
            Whole::ByItself => f64::INFINITY,
            Whole::InsideAWord => f64::MAX,
            Whole::Absent => self.words.iter().map(|word| weights[*word]).sum(),
        }
    }
}

/// What a walk finds for a question: how many of what it looked through hold each word, and the places that answer it. It
/// keeps nothing of the others.
pub(crate) struct Tally<'q, P> {
    question: &'q Question,
    looked_through: usize,
    holders: Vec<usize>,
    hits: Vec<(P, Held)>,
}

impl<'q, P> Tally<'q, P> {
    pub(crate) fn of(question: &'q Question) -> Self {
        Self {
            question,
            looked_through: 0,
            holders: vec![0; question.words.len()],
            hits: Vec::new(),
        }
    }

    pub(crate) fn take(&mut self, place: P, held: Held) {
        self.looked_through += 1;
        for word in &held.words {
            self.holders[*word] += 1;
        }
        if self.question.is_answered_by(&held) {
            self.hits.push((place, held));
        }
    }

    /// The hits, the best first and of equal ones in the order that they came in, behind what each word weighs: the more,
    /// the fewer hold it.
    pub(crate) fn ranked(mut self) -> (Vec<f64>, Vec<(P, Held)>) {
        let all = self.looked_through as f64 + 1.0;
        let weights: Vec<f64> = (self.holders.iter())
            .map(|holders| (all / (*holders as f64 + 1.0)).ln() + 1.0)
            .collect();
        let weight = |held: &Held| held.weight(&weights);
        (self.hits).sort_by(|(_, one), (_, other)| weight(other).total_cmp(&weight(one)));
        (weights, self.hits)
    }
}

impl Question {
    pub(crate) fn new(query: &str) -> Self {
        let whole = folded(without_redaction_tokens(query).trim());
        Self {
            words: crate::transform::all_lexical_tokens(&whole)
                .into_iter()
                .collect(),
            whole,
        }
    }

    /// `None` where the summary has no text of which a piece could be shown.
    fn held_in(&self, shown: &ServedSegment) -> Option<Held> {
        shown.fullest.as_ref()?;
        Some(self.held_in_texts(shown.texts()))
    }

    /// What `texts`, masked ones, have of it together.
    pub(crate) fn held_in_texts<'t>(&self, texts: impl IntoIterator<Item = &'t str>) -> Held {
        let mut is_held = vec![false; self.words.len()];
        let mut whole = Whole::Absent;
        for text in texts {
            let text = folded(&blanked_redaction_tokens(text));
            whole = whole.max(
                self.whole_in(&text)
                    .map_or(Whole::Absent, |(whole, _)| whole),
            );
            for (_, word) in self.words_in(&text) {
                is_held[word] = true;
            }
        }
        Held {
            whole,
            words: (0..is_held.len()).filter(|at| is_held[*at]).collect(),
        }
    }

    /// Each place in `text`, a [`folded`] one, where a word of it stands by itself, with the word's place in the question.
    fn words_in(&self, text: &str) -> impl Iterator<Item = (Range<usize>, usize)> {
        text.split(|ch: char| !ch.is_alphanumeric())
            .filter_map(move |word| {
                let known = |known: &String| known.as_str().cmp(word);
                let at = self.words.binary_search_by(known).ok()?;
                let start = word.as_ptr().addr() - text.as_ptr().addr();
                Some((start..start + word.len(), at))
            })
    }

    /// A piece of `text`, a masked one, of some `bytes` at the most: around the whole query, or else around the run of it
    /// that holds the most weight. A log can name its component in its first line and its error far below.
    pub(crate) fn heaviest_piece(&self, text: &str, weights: &[f64], bytes: usize) -> String {
        let plain = blanked_redaction_tokens(text);
        let shown = folded(&plain);
        let run = self.whole_in(&shown).map(|(_, at)| at);
        let run = run.unwrap_or_else(|| self.heaviest_run(&shown, weights, bytes));
        let mut at = place_of(&plain, run).unwrap_or(0..0);
        if at.len() > bytes {
            at.end = at.start;
        }
        let context = (bytes - at.len()) / 2;
        snippet_around_match(text, at, context)
    }

    /// The run of at most `bytes` in `text`, a [`folded`] one, whose words weigh the most, each counted once. Of equal
    /// ones it is the shortest, and then the last, since what a tool says of a failure stands at the end.
    fn heaviest_run(&self, text: &str, weights: &[f64], bytes: usize) -> Range<usize> {
        // Whole numbers, so a sum that words join and leave stays exact.
        let weights: Vec<u64> = weights.iter().map(|weight| (weight * 1e6) as u64).collect();
        let mut times = vec![0usize; weights.len()];
        let mut run = VecDeque::new();
        let mut sum = 0;
        let (mut most, mut best) = (0, 0..0);
        for (at, word) in self.words_in(text) {
            run.push_back((at.start, word));
            times[word] += 1;
            if times[word] == 1 {
                sum += weights[word];
            }
            // The first word goes where the run is too long, and where it stands once more behind.
            while let Some(&(start, first)) = run.front()
                && (at.end - start > bytes || times[first] > 1)
            {
                run.pop_front();
                times[first] -= 1;
                if times[first] == 0 {
                    sum -= weights[first];
                }
            }
            // None is left of a word that is too long by itself.
            let Some(&(start, _)) = run.front() else {
                continue;
            };
            if sum > most || (sum == most && at.end - start <= best.len()) {
                (most, best) = (sum, start..at.end);
            }
        }
        best
    }

    /// The best place of the whole query in `text`, a [`folded`] one.
    fn whole_in(&self, text: &str) -> Option<(Whole, Range<usize>)> {
        if self.whole.is_empty() {
            return None;
        }
        let at = text.find(&self.whole)?;
        let by_itself = first_word(text, &self.whole).map(|at| (Whole::ByItself, at));
        Some(by_itself.unwrap_or((Whole::InsideAWord, at..at + self.whole.len())))
    }

    fn is_answered_by(&self, held: &Held) -> bool {
        held.whole != Whole::Absent || held.words.len() >= self.words.len().clamp(1, 2)
    }

    /// `row` as a hit. `None` where it does not have what the first walk `held` of it.
    fn hit_in(
        &self,
        row: StoredHistorySegmentSearchRow,
        mut held: Held,
        weights: &[f64],
    ) -> Option<MemorySearchResult> {
        let shown = ServedSegment::of(&row)?;
        if self.held_in(&shown)? != held {
            return None;
        }
        let fullest = shown.fullest?;
        let plain = blanked_redaction_tokens(&fullest);
        let text = folded(&plain);
        held.words
            .sort_by(|one, other| weights[*other].total_cmp(&weights[*one]));
        let mut words = held.words.iter().map(|word| self.words[*word].as_str());
        let at = self
            .whole_in(&text)
            .map(|(_, at)| at)
            .or_else(|| words.find_map(|word| first_word(&text, word)))
            .and_then(|hit| place_of(&plain, hit))
            .map_or(0, |hit| hit.start);
        Some(MemorySearchResult {
            source_kind: MemorySearchSourceKind::HistorySegmentBody,
            id: row.sequence,
            snippet: snippet_around_match(&fullest, at..at, WORDS_SNIPPET_CONTEXT),
            category: None,
            sequence: Some(row.sequence),
            title: Some(shown.title),
            note_status: None,
            surface_condition: None,
            messages: Some((row.start_message, row.end_message)),
        })
    }
}

/// The hit of a segment in its title, or in its body where `wants_body`.
fn history_segment_hit(
    row: StoredHistorySegmentSearchRow,
    query: &str,
    wants_body: bool,
) -> Option<MemorySearchResult> {
    let shown = ServedSegment::of(&row)?;
    let (source_kind, snippet) = if let Some(hit) = first_match(&shown.title, query) {
        (
            MemorySearchSourceKind::HistorySegmentTitle,
            snippet_around_match(&shown.title, hit, SEARCH_SNIPPET_CONTEXT),
        )
    } else {
        if !wants_body {
            return None;
        }
        let body = shown.body()?;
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
        title: Some(shown.title),
        note_status: None,
        surface_condition: None,
        messages: None,
    })
}

/// The hit of a note in its content or else in its condition. A field whose scan fails is not looked through and is shown
/// as one placeholder; the other one is searched and shown.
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
        messages: None,
    })
}

/// `None` where the scan cannot say that it found all; such a text is not looked through.
fn masked(text: &str) -> Option<String> {
    served_or_none(text).map(Cow::into_owned)
}

/// The texts of one summary as this build gives them out. A search matches, ranks, cuts and shows these and no other.
struct ServedSegment {
    title: String,
    /// The content and the tiers, each text once.
    tiers: Vec<String>,
    /// The content, or `p1` where that is empty: what a hit by words shows a piece of. `None` where a summary has neither.
    fullest: Option<String>,
}

impl ServedSegment {
    /// The title and the texts are those that the history shows, but for the `(` it puts into a marker that they copied
    /// and the indent of a heading line: the title in one line, and no blanks around a text. A
    /// secret can stand in that spelling alone. Each is judged by itself, directly behind the title, as the history puts a
    /// tier out, and in the whole, for a secret that only the text ahead of it tells. `None` where a scan fails, of one
    /// text or of them together: what the
    /// others hold is then not known. A copy is taken out ahead of the whole, where the end of the one would tell a secret
    /// at the start of the other, and once more behind it. Which of them are equal is asked of the masked texts alone: two
    /// that differ in a secret would else stand here twice, or be judged in another setting, and tell that they differ. An
    /// archive is no summary, whatever tiers it has: it stands for messages that nobody summarized.
    fn of(row: &StoredHistorySegmentSearchRow) -> Option<Self> {
        if row.is_archive {
            return None;
        }
        let heading = single_line_title(&row.title);
        served_or_none(&heading)?;
        let tiers = [&row.p1, &row.p2, &row.p3, &row.p4];
        let texts = std::iter::once(&row.content)
            .chain(tiers.into_iter().flatten())
            .map(|text| text.trim())
            .filter(|text| !text.is_empty());
        let mut alone: Vec<Cow<'_, str>> = Vec::new();
        let mut parts: Vec<&str> = vec![&*heading];
        for text in texts {
            let served = served_or_none(text)?;
            if !alone.contains(&served) {
                alone.push(served);
                parts.push(text);
            }
        }
        // The whole has the title and the first text side by side already.
        let mut wholes: Vec<Vec<usize>> = vec![(0..parts.len()).collect()];
        wholes.extend((2..parts.len()).map(|at| vec![0, at]));
        let shown = served_in_wholes(&parts, "\n", &wholes)?;
        let shown: Vec<Cow<'_, str>> = shown.into_iter().collect::<Option<_>>()?;
        let mut shown = shown.into_iter().map(Cow::into_owned);
        let title = shown.next()?;
        let mut tiers: Vec<String> = Vec::new();
        for text in shown {
            if !tiers.contains(&text) {
                tiers.push(text);
            }
        }
        // The first text is one of these two where the summary has either.
        let is_blank = |text: &str| text.trim().is_empty();
        let has_fullest =
            !is_blank(&row.content) || row.p1.as_deref().is_some_and(|p1| !is_blank(p1));
        Some(Self {
            title,
            fullest: tiers.first().filter(|_| has_fullest).cloned(),
            tiers,
        })
    }

    /// What a search looks through, each text by itself.
    fn texts(&self) -> impl Iterator<Item = &str> {
        std::iter::once(&self.title)
            .chain(&self.tiers)
            .map(String::as_str)
    }

    /// The content and the tiers as one text, `None` where there is none. What is left without the copies is a text of its
    /// own and scanned once more.
    fn body(&self) -> Option<String> {
        if self.tiers.is_empty() {
            return None;
        }
        masked(&self.tiers.join("\n"))
    }
}

/// `text` in lower case. Lowering turns a capital sigma at the end of a word into a final one. That one is taken for any
/// other, in a text as in a query, so what stands around a word decides nothing.
fn folded(text: &str) -> String {
    text.to_lowercase().replace('ς', "σ")
}

/// Case-insensitive search returning the match's byte range in `text`, not in its [`folded`] form.
fn first_match(text: &str, query: &str) -> Option<Range<usize>> {
    let needle = folded(query);
    let hit = folded(text).find(&needle)?;
    place_of(text, hit..hit + needle.len())
}

/// The first place in `text` where `word` stands by itself and not inside a longer one.
fn first_word(text: &str, word: &str) -> Option<Range<usize>> {
    let ends_a_word = |next: Option<char>| next.is_none_or(|ch| !ch.is_alphanumeric());
    text.match_indices(word)
        .map(|(at, _)| at..at + word.len())
        .find(|hit| {
            ends_a_word(text[..hit.start].chars().next_back())
                && ends_a_word(text[hit.end..].chars().next())
        })
}

/// The range in `text` of a `hit` in its [`folded`] form.
///
/// Lowering can change byte length (`İ` gives two code points), so the range runs from the character that the match begins
/// in to the end of the one that it ends in.
fn place_of(text: &str, hit: Range<usize>) -> Option<Range<usize>> {
    let (mut start, mut at) = (0, 0);
    for (index, ch) in text.char_indices() {
        if at <= hit.start {
            start = index;
        }
        at += ch.to_lowercase().map(char::len_utf8).sum::<usize>();
        if at >= hit.end {
            return Some(start..index + ch.len_utf8());
        }
    }
    None
}

const SEARCH_SNIPPET_CONTEXT: usize = 100;
const WORDS_SNIPPET_CONTEXT: usize = 600;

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

    /// A text that this build cannot scan is no hit and is not shown. In a note, what stands beside it is. A summary's
    /// title and texts are told one behind the other, so there it takes the row with it.
    #[test]
    fn a_field_whose_scan_fails_takes_a_summary_out_and_in_a_note_itself_alone() {
        let long = crate::served_text::tests::unscannable();
        let found = found_in_each_place(
            "memory-tool-unscannable",
            &long,
            &["body", "release", "memo", "filler"],
        );
        assert_eq!(found, [vec![], vec![], vec!["a memo"], vec![]]);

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

    /// A store with the summaries `rows`, each its title, its content and its shorter tier, oldest first.
    fn store_of(name: &str, rows: &[(&str, &str, &str)]) -> (tempfile::TempDir, MemoryStore) {
        use memory_store::{CoreState, ModuleMeta, StoredHistorySegment};

        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), name);
        store
            .commit("session", None, &CoreState::empty(), &ModuleMeta::default())
            .unwrap();
        let rows: Vec<_> = (1..)
            .zip(rows)
            .map(
                |(sequence, (title, content, shorter))| StoredHistorySegment {
                    sequence,
                    start_message: sequence * 2 - 1,
                    end_message: sequence * 2,
                    start_message_id: format!("m{}#0", sequence * 2 - 1),
                    end_message_id: format!("m{}#0", sequence * 2),
                    title: (*title).into(),
                    content: (*content).into(),
                    p1: Some((*content).into()),
                    p2: Some((*shorter).into()),
                    ..Default::default()
                },
            )
            .collect();
        store.replace_history_segments("session", &rows).unwrap();
        (dir, store)
    }

    #[test]
    fn a_question_finds_the_oldest_summary_by_its_words_and_ranks_by_how_many_it_holds() {
        let filler = ("later work", "Nothing of note.", "Nothing.");
        let mut rows = vec![
            (
                "The export",
                "The report goes out as a Parquet file.",
                "Parquet report.",
            ),
            ("A report", "The file list was read.", "List."),
            ("One word", "A report on tests.", "Tests."),
            ("Tiers", "Other words here.", "report file"),
        ];
        rows.resize(SEARCH_PAGE_ROWS + 20, filler);
        let (_dir, store) = store_of("memory-tool-words", &rows);
        let (hits, waits) = answer(search_history_segments_by_words(
            &store,
            "session",
            "Which Parquet file did the report become?",
            3,
        ));
        let hits = hits.unwrap();
        assert_eq!(
            waits,
            rows.len() + hits.len(),
            "every summary is looked through, and a hit is read once more"
        );
        let found: Vec<_> = hits.iter().map(|hit| (hit.id, hit.messages)).collect();
        // Three words, then two each of one weight with the newer one first. One word of several is no hit.
        assert_eq!(
            found,
            [(1, Some((1, 2))), (4, Some((7, 8))), (2, Some((3, 4)))]
        );
        assert_eq!(hits[0].snippet, "The report goes out as a Parquet file.");
        assert_eq!(
            hits[1].snippet, "Other words here.",
            "the fullest text is shown"
        );

        for (query, ids) in [
            ("report", vec![4, 3, 2, 1]),
            ("as a Parquet file", vec![1]),
            ("rquet fi", vec![1]),
            ("the of to", vec![]),
            ("   ", vec![]),
        ] {
            let (hits, _) = answer(search_history_segments_by_words(
                &store, "session", query, 9,
            ));
            let found: Vec<_> = hits.unwrap().iter().map(|hit| hit.id).collect();
            assert_eq!(found, ids, "{query}");
        }
        let (other, _) = answer(search_history_segments_by_words(
            &store, "other", "report", 9,
        ));
        assert!(other.unwrap().is_empty());
    }

    /// "what" and "did" stand in many summaries and say little. In a store of four they weigh less all the same.
    #[test]
    fn the_rare_words_of_a_question_find_the_old_summary_ahead_of_newer_ones_with_common_words() {
        let old = (
            "The export",
            "It goes out in one format for all, CSV.",
            "The export format.",
        );
        let common = ("Later", "What it did, and no more.", "What it did.");
        for fillers in [0, SEARCH_PAGE_ROWS] {
            let mut rows = vec![old, common, common, common];
            rows.resize(rows.len() + fillers, ("Other", "Nothing of note.", "None."));
            let (_dir, store) = store_of("memory-tool-rare", &rows);
            let found = |query: &str, limit: usize| {
                let (hits, _) = answer(search_history_segments_by_words(
                    &store, "session", query, limit,
                ));
                hits.unwrap().iter().map(|hit| hit.id).collect::<Vec<_>>()
            };
            let question = "What did we decide about the export format?";
            assert_eq!(found(question, 3), [1, 4, 3], "{fillers}");
            assert_eq!(found(question, 1), [1], "{fillers}");
            assert_eq!(found("what it did", 1), [4], "the whole query is first");
        }
    }

    /// The newer ones hold the query inside a longer word alone, and so does the start of the older one.
    #[test]
    fn a_question_that_stands_by_itself_comes_ahead_of_one_inside_a_longer_word() {
        let filler = "Filler text. ".repeat(200);
        let long = format!("The reporting is done. {filler}The PORT is 7443. {filler}");
        let inside = ("Later", "The reporting waits.", "x");
        let rows = [("Older", long.as_str(), "x"), inside, inside, inside];
        let (_dir, store) = store_of("memory-tool-by-itself", &rows);
        let (hits, _) = answer(search_history_segments_by_words(
            &store, "session", "port", 3,
        ));
        let hits = hits.unwrap();
        assert_eq!(hits.iter().map(|hit| hit.id).collect::<Vec<_>>(), [1, 4, 3]);
        let cut = &hits[0].snippet;
        assert!(cut.contains("The PORT is 7443."), "{cut}");
    }

    /// The best summary is gone, has other words, or stands for other messages once the first walk is over.
    #[test]
    fn a_summary_that_changes_behind_the_first_walk_gives_its_place_to_the_next_best() {
        use std::task::{Context, Poll, Waker};

        let rows = [
            ("Best", "The export format is Parquet.", "x"),
            ("Next", "The export has a format.", "x"),
            ("Later", "Nothing of note.", "x"),
        ];
        for (at, (change, best)) in [
            ("sequence = sequence", 1),
            ("sequence = 99", 2),
            ("content = 'The export waits.', p1 = NULL", 2),
            ("end_message = 1", 2),
        ]
        .into_iter()
        .enumerate()
        {
            let (_dir, store) = store_of(&format!("memory-tool-changed-{at}"), &rows);
            let question = "parquet as an export format";
            let mut search = std::pin::pin!(search_history_segments_by_words(
                &store, "session", question, 1,
            ));
            let mut context = Context::from_waker(Waker::noop());
            // It gives way ahead of each row, and once more ahead of the one that it reads again.
            for _ in 0..=rows.len() {
                assert!(search.as_mut().poll(&mut context).is_pending());
            }
            store
                .execute_tag_sql_for_test(&format!(
                    "UPDATE history_segments SET {change} WHERE sequence = 1;"
                ))
                .unwrap();
            let hits = loop {
                if let Poll::Ready(hits) = search.as_mut().poll(&mut context) {
                    break hits.unwrap();
                }
            };
            let found: Vec<_> = hits.iter().map(|hit| hit.id).collect();
            assert_eq!(found, [best], "{change}");
        }
    }

    /// "gateway" stands early inside a longer word, and "what" early as a word that says little. What tells the summary
    /// stands far behind them. Each `İ` is a byte longer in lower case, so a place of that text is no place of this one.
    #[test]
    fn a_hit_is_cut_around_the_heaviest_word_where_that_stands_by_itself() {
        let filler = "Filler text. ".repeat(200);
        let longer = "İ".repeat(700);
        let start = "What the gateways did.";
        let long = format!("{start} {filler}{longer} The PORT of the gateway is 7443. {filler}");
        let rows = [
            ("Ports", long.as_str(), "x"),
            ("Port and gateway", start, "x"),
            ("Later", "What it did.", "x"),
        ];
        let (_dir, store) = store_of("memory-tool-anchor", &rows);
        let (hits, _) = answer(search_history_segments_by_words(
            &store,
            "session",
            "what gateway has which port",
            9,
        ));
        let hits = hits.unwrap();
        assert_eq!(hits.iter().map(|hit| hit.id).collect::<Vec<_>>(), [2, 1]);
        let cut = &hits[1].snippet;
        assert!(cut.contains("The PORT of the gateway is 7443."), "{cut}");
        assert!(cut.starts_with('…') && cut.ends_with('…'), "{cut}");
        assert_eq!(hits[0].snippet, start);
    }

    /// The piece of `text` for `query`, where the words weigh as they do in a store that holds `text` and `others`.
    fn piece(query: &str, text: &str, others: &[&str], bytes: usize) -> String {
        let question = Question::new(query);
        let mut tally = Tally::of(&question);
        for text in std::iter::once(&text).chain(others) {
            tally.take((), question.held_in_texts([*text]));
        }
        question.heaviest_piece(text, &tally.ranked().0, bytes)
    }

    #[test]
    fn a_piece_of_an_output_holds_the_most_words_and_not_the_rarest_one_alone() {
        // The component stands in the first line alone and is the rarest word.
        let lines =
            |from: usize| (from..from + 90).map(|n| format!("step {n} went through here ok\n"));
        let head = format!(
            "ledger suite\n{}",
            lines(100).chain(lines(200)).collect::<String>()
        );
        let end: String = lines(300).collect();
        let log = format!("{head}the test failed with error code E-48213\n{end}");
        assert!(
            head.len() > 5 * 1024 && log.len() > 7 * 1024,
            "{}",
            log.len()
        );
        let others = ["the error code of a test that failed"; 3];
        let asked = "error code of the failed ledger test";
        let shown = piece(asked, &log, &others, 900);
        assert!(
            shown.contains("E-48213") && !shown.contains("ledger"),
            "{shown}"
        );
        assert!(shown.len() <= 900 + 2 * "…".len(), "{}", shown.len());

        // The whole query leads, at its first place, and one that is longer than a piece is cut.
        let twice = format!(
            "port 8080 is free\n{}port and 8080 and 8080 port",
            ".".repeat(2_000)
        );
        assert!(piece("port 8080", &twice, &[], 60).starts_with("port 8080 is free"));
        let long = "harbor ".repeat(50);
        assert!(piece(&long, &long.repeat(2), &[], 60).len() <= 60 + 2 * "…".len());
        // No word at all, as where the whole query stands in another text, gives the beginning.
        assert_eq!(piece("harbor", "a quiet day", &[], 8), "a qu…");
    }

    /// Each run from word to word is weighed by itself here, where the code goes over the text once.
    #[test]
    fn the_heaviest_run_is_the_one_that_a_search_of_every_run_finds() {
        let question = Question::new("alpha bravo carol delta");
        let weights = [1.0, 1.5, 2.25, 3.0];
        let known = ["alpha", "bravo", "carol", "delta", "other", "ähnlich"];
        let mut seed = 7u64;
        let mut draw = |below: usize| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as usize % below
        };
        for _ in 0..500 {
            let words: Vec<&str> = (0..draw(30)).map(|_| known[draw(known.len())]).collect();
            let text = words.join(" ");
            let bytes = 4 + draw(60);
            let mut places = Vec::new();
            let mut start = 0;
            for word in &words {
                places.push((start, start + word.len(), *word));
                start += word.len() + 1;
            }
            places.retain(|(.., word)| known[..4].contains(word));
            let mut best = (0.0, Reverse(0), 0);
            for (first, (start, ..)) in places.iter().enumerate() {
                for (last, (_, end, _)) in places.iter().enumerate().skip(first) {
                    let held: std::collections::BTreeSet<&str> = places[first..=last]
                        .iter()
                        .map(|(.., word)| *word)
                        .collect();
                    let sum = held
                        .iter()
                        .map(|word| weights[known.iter().position(|one| one == word).unwrap()])
                        .sum();
                    let one = (sum, Reverse(end - start), *end);
                    if end - start <= bytes && one > best {
                        best = one;
                    }
                }
            }
            let (_, Reverse(length), end) = best;
            let run = question.heaviest_run(&text, &weights, bytes);
            assert_eq!(run, end - length..end, "{text:?} in {bytes}");
        }
    }

    /// The search hint takes the first 24 words of a prompt in the order of the alphabet.
    #[test]
    fn each_word_of_a_long_question_counts() {
        let rows = [
            ("Zones", "The yard has a zinc roof.", "Zinc."),
            ("A", "b", "c"),
        ];
        let (_dir, store) = store_of("memory-tool-long-question", &rows);
        let many: String = (10..60).map(|word| format!("aim{word} ")).collect();
        let (hits, _) = answer(search_history_segments_by_words(
            &store,
            "session",
            &format!("{many} zinc yard"),
            9,
        ));
        let found: Vec<_> = hits.unwrap().iter().map(|hit| hit.id).collect();
        assert_eq!(found, [1]);
    }

    /// The second row has the type of an archive and a text, and the third has neither: both are summaries.
    #[test]
    fn an_archive_with_a_tier_is_no_hit() {
        let rows = [("Gate", "The gate opens.", "x"); 3];
        let (_dir, store) = store_of("memory-tool-archive", &rows);
        store
            .execute_tag_sql_for_test(
                "UPDATE history_segments SET episode_type='archive' WHERE sequence < 3;
                 UPDATE history_segments SET content='' WHERE sequence <> 2;",
            )
            .unwrap();
        let (by_words, _) = answer(search_history_segments_by_words(
            &store,
            "session",
            "which gate opens",
            9,
        ));
        let (literally, _) = answer(search_history_segments_and_notes_for_session(
            &store, "project", "session", "gate", 9,
        ));
        for hits in [by_words.unwrap(), literally.unwrap()] {
            assert_eq!(hits.iter().map(|hit| hit.id).collect::<Vec<_>>(), [3, 2]);
        }
    }

    /// The word stands in the mark alone, or in the text as well.
    #[test]
    fn a_word_of_a_mark_is_no_word_of_a_summary() {
        let (stored, shown) = crate::served_text::tests::older("The gate opens");
        let rows = [
            ("Gate", "a", "b"),
            ("Gate", "A password for the gate.", "c"),
        ];
        let (_dir, store) = store_of("memory-tool-mark-words", &rows);
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE history_segments SET content='{stored}', p1='{stored}' WHERE sequence=1;"
            ))
            .unwrap();
        let found = |query: &str| {
            let (hits, _) = answer(search_history_segments_by_words(
                &store, "session", query, 9,
            ));
            let hits = hits.unwrap().into_iter();
            hits.map(|hit| (hit.id, hit.snippet)).collect::<Vec<_>>()
        };
        let plain = (2, "A password for the gate.".to_owned());
        for query in ["password", "the password of the gate"] {
            assert_eq!(found(query), std::slice::from_ref(&plain), "{query}");
        }
        assert_eq!(found("<REDACTED:password> gate"), [plain, (1, shown)]);
        assert!(found("<REDACTED:password>").is_empty());
    }

    #[test]
    fn a_summary_found_by_words_is_shown_masked_and_cut_around_the_first_of_them() {
        let secret = ["lantern", "!kq7-9"].concat();
        let kept = |value: &str| {
            [
                "The harbour gate has GPG_PASSPHRASE=",
                value,
                " in its file.",
            ]
            .concat()
        };
        let long = format!(
            "{}The harbour gate opens at nine.{}",
            "Filler text. ".repeat(200),
            " More filler.".repeat(200)
        );
        let (_dir, store) = store_of(
            "memory-tool-words-mask",
            &[
                ("Long", &long, "x"),
                ("Kept", "a text", "y"),
                ("Empty", "", ""),
            ],
        );
        // As a build stored it whose scanner did not know the name: a write of this one would mask it ahead of the read.
        let stored = kept(&secret);
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE history_segments SET content='{stored}', p1='{stored}' WHERE sequence=2;"
            ))
            .unwrap();
        let search = |query: &str| {
            let (hits, _) = answer(search_history_segments_by_words(
                &store, "session", query, 9,
            ));
            hits.unwrap()
        };
        let hits = search("the harbour gate");
        assert_eq!(hits.iter().map(|hit| hit.id).collect::<Vec<_>>(), [2, 1]);
        assert_eq!(hits[0].snippet, kept("<REDACTED:password>"));
        let cut = &hits[1].snippet;
        assert!(cut.contains("The harbour gate opens at nine."), "{cut}");
        assert!(
            cut.starts_with('…') && cut.ends_with('…') && cut.len() < 1_300,
            "{}",
            cut.len()
        );
        assert!(search(&secret).is_empty(), "a secret finds nothing");
        assert!(search("Empty").is_empty(), "an archive has no text to show");
    }

    /// The title, the content and a shorter tier look plain each by itself, and two of them together hold a secret. The
    /// last three rows are no hit: what they hold together cannot be judged, or one text of theirs cannot.
    #[test]
    fn a_secret_that_only_another_text_of_its_row_tells_is_masked_and_finds_nothing() {
        let (told, gate) = ("the session token =", "The gate opens at nine.");
        let secret = "\"gentle winter pier\"";
        let unscannable = crate::served_text::tests::unscannable();
        let long = unscannable.replacen("token=", "", 1);
        let (opens, ends) = (format!("{secret}\n{gate}"), format!("{gate}\n{told}"));
        let unjudged = format!("{long}\n{gate}");
        for alone in [told, secret, &opens, &ends, &unjudged] {
            assert_eq!(served_or_none(alone).as_deref(), Some(alone));
        }
        let rows = [
            (told, opens.as_str(), "x"),
            (told, gate, secret),
            ("Plain", ends.as_str(), secret),
            (told, unjudged.as_str(), "x"),
            (unscannable.as_str(), gate, "x"),
            ("Plain", gate, unscannable.as_str()),
        ];
        let (_dir, store) = store_of("memory-tool-told", &[("a", "b", "c"); 6]);
        for (sequence, (title, content, shorter)) in (1..).zip(rows) {
            store
                .execute_tag_sql_for_test(&format!(
                    "UPDATE history_segments SET title='{title}', content='{content}', p1='{content}',
                         p2='{shorter}' WHERE sequence={sequence};"
                ))
                .unwrap();
        }
        let by_words = |query: &str| {
            let (hits, _) = answer(search_history_segments_by_words(
                &store, "session", query, 9,
            ));
            hits.unwrap()
        };
        let literally = |query: &str| {
            let (hits, _) = answer(search_history_segments_and_notes_for_session(
                &store, "project", "session", query, 9,
            ));
            hits.unwrap()
        };
        for hits in [by_words("gate opens"), literally("gate opens")] {
            assert_eq!(hits.iter().map(|hit| hit.id).collect::<Vec<_>>(), [3, 2, 1]);
            assert_eq!(hits[2].title.as_deref(), Some(told));
            assert!(hits[2].snippet.starts_with("\"<REDACTED:token>\""));
            assert!(hits.iter().all(|hit| !hit.snippet.contains("winter")));
        }
        for hidden in ["gentle winter pier", "winter"] {
            assert!(by_words(hidden).is_empty(), "{hidden}");
            assert!(literally(hidden).is_empty(), "{hidden}");
        }
    }

    /// A control character parts a name from its value for the scan, and the history shows a blank in its place, or takes it
    /// away from the start of a text.
    #[test]
    fn a_secret_that_only_the_spelling_of_the_history_tells_is_masked_and_finds_nothing() {
        use crate::decay_render::{DecayRenderHistorySegment, render_history_segment_at_tier};

        let (secret, gate) = ("\"gentle winter pier\"", "The gate opens at nine.");
        let rows = [
            (format!("the session token\u{1}= {secret}"), gate.to_owned()),
            (format!("the session token =\u{1}{secret}"), gate.to_owned()),
            (
                "the session token\u{1}=".to_owned(),
                format!("{secret}\n{gate}"),
            ),
            (
                "the session token =".to_owned(),
                format!("\u{85}{secret}\n{gate}"),
            ),
        ];
        let (_dir, store) = store_of("memory-tool-spelling", &[("a", "b", "x"); 4]);
        for (sequence, (title, content)) in (1..).zip(&rows) {
            let stored = format!("{title}\n{content}");
            let served = served_or_none(&stored).unwrap();
            assert!(served.contains("winter"), "as it is stored, it is shown");
            store
                .execute_tag_sql_for_test(&format!(
                    "UPDATE history_segments SET title='{title}', content='{content}', p1='{content}'
                         WHERE sequence={sequence};"
                ))
                .unwrap();
        }
        for row in store.load_history_segments("session").unwrap() {
            let row = DecayRenderHistorySegment::from(&row);
            let history = render_history_segment_at_tier(&row, 1);
            let served = served_or_none(&history).unwrap();
            assert!(
                served.contains(gate) && !served.contains("winter"),
                "{served}"
            );
        }
        for query in ["gate opens", "winter", "gentle winter pier"] {
            let (by_words, _) = answer(search_history_segments_by_words(
                &store, "session", query, 9,
            ));
            let (literally, _) = answer(search_history_segments_and_notes_for_session(
                &store, "project", "session", query, 9,
            ));
            for hits in [by_words.unwrap(), literally.unwrap()] {
                assert_eq!(hits.len(), if query == "gate opens" { 4 } else { 0 });
                for hit in &hits {
                    let title = hit.title.as_deref().unwrap();
                    assert!(!title.contains("winter"), "{title}");
                    assert!(!hit.snippet.contains("winter"), "{}", hit.snippet);
                }
            }
        }
    }

    /// The history shows `(` for the `[` of a false mark; the search answers with the stored sign. Rejects a change of
    /// what the store keeps, and one in the step that the search and the history share, on each of its two ways.
    #[test]
    fn a_false_mark_of_a_summary_stays_as_stored_in_the_answer_of_a_search() {
        let body = "The gate file says [corrected @47: lamp.hue = teal].";
        let titles = ["[retracted @3: gate]", "[retracted\t@3: gate]"];
        let rows = titles.map(|title| (title, body, "short"));
        let (_dir, store) = store_of("memory-tool-false-mark", &rows);
        let (by_words, _) = answer(search_history_segments_by_words(
            &store,
            "session",
            "gate file",
            9,
        ));
        let (literally, _) = answer(search_history_segments_and_notes_for_session(
            &store,
            "project",
            "session",
            "gate file",
            9,
        ));
        for hits in [by_words.unwrap(), literally.unwrap()] {
            assert_eq!(hits.len(), 2);
            for hit in hits {
                assert_eq!(hit.title.as_deref(), Some("[retracted @3: gate]"));
                assert!(hit.snippet.contains(body), "{}", hit.snippet);
            }
        }
    }

    /// The piece begins inside the one secret and ends inside the other. A cut ahead of the mask would leave the half of a
    /// secret without its name.
    #[test]
    fn a_secret_at_the_edge_of_the_shown_piece_is_masked_whole_and_so_is_one_in_the_title() {
        let secret = ["lantern", "!kq7-9"].concat();
        let kept = |value: &str| ["GPG_PASSPHRASE=", value].concat();
        let gate = "The harbour gate opens at nine.";
        let gap = |length: usize| format!(" {} ", "f".repeat(length - 2));
        // The window reaches 600 bytes from the beginning of `gate`: six bytes into the secret on either side.
        let behind = 600 - gate.len() - kept("").len() - 6;
        let kept_whole = kept(&secret);
        let stored = format!(
            "{kept_whole}{}{gate}{}{kept_whole} end",
            gap(594),
            gap(behind)
        );
        let title = format!("Gate {}", kept(&secret));
        let raw = snippet_around_match(&stored, 622..622, WORDS_SNIPPET_CONTEXT);
        assert!(
            raw.contains("…!kq7-9 ") && raw.contains("=lanter…"),
            "{raw}"
        );

        let (_dir, store) = store_of("memory-tool-edge", &[("a", "b", "c")]);
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE history_segments SET title='{title}', content='{stored}', p1='{stored}';"
            ))
            .unwrap();
        let (hits, _) = answer(search_history_segments_by_words(&store, "session", gate, 9));
        let hits = hits.unwrap();
        let hit = hits.first().unwrap();
        assert!(hit.snippet.contains(gate), "{}", hit.snippet);
        for half in ["kq7", "lanter"] {
            assert!(!hit.snippet.contains(half), "{}", hit.snippet);
        }
        let shown = format!("Gate {}", kept("<REDACTED:password>"));
        assert_eq!(hit.title.as_deref(), Some(shown.as_str()));
    }

    /// Two tiers show one text, whether the secrets behind it are equal or not.
    #[test]
    fn a_body_tells_not_whether_two_masked_secrets_are_equal() {
        use memory_store::StoredHistorySegmentSearchRow;

        let text = |secret: &str| ["GPG_PASSPHRASE=", secret, "!kq7-9 at the pier"].concat();
        let body = |secret: &str| {
            let row = StoredHistorySegmentSearchRow {
                content: text("lantern"),
                p1: Some(text(secret)),
                p2: Some("a tier".into()),
                p3: Some("a tier".into()),
                ..Default::default()
            };
            ServedSegment::of(&row)?.body()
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
