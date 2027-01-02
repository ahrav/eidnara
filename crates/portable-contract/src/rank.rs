//! The reference ranking function, which the shared fixture compares with the plugins' search; scoring stays each
//! provider's own. In this tree the crate's own tests, the conformance crate's scripted provider and a test of the
//! gateway's scan call [`rank`]; the gateway counts the terms it takes from a query with a [`TermMatcher`] and orders
//! with [`rank_counted`], and the conformance crate's test stub and the TypeScript plugins rank with their own code.
//! The daemon's matching page of `kernel.read` counts them with a [`TermMatcher`], or for some payloads in their
//! stored bytes, to choose the candidates it reads, and a page asked for its best rows orders with [`rank_counted`]
//! the rows [`ScannedRow`] says a scan counts. [`rank`] states its place.

use std::cmp::Reverse;

use crate::{MAX_LINEAGE_BYTES, MAX_REVISION, MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES};

/// One entry to rank: the text a query is matched against, the provider's recency ordinal (higher is newer) and
/// the entry's id. The plugins match a memory's summary and rationale joined by a line feed; their snapshot scan takes
/// less of a memory that capture wrote, as [`rank`] states. The derived `Debug` prints the text, so a caller keeps it
/// out of its log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RankEntry<'a> {
    pub text: &'a str,
    pub recency: u64,
    pub id: &'a [u8],
}

/// The terms of a query, in first-seen order.
///
/// The query is lowered, then split on every run of characters that are neither alphanumeric
/// ([`char::is_alphanumeric`]) nor `_`. A piece that holds no letter of Japanese or Chinese text
/// ([`is_unspaced_letter`]) is one term. Such text puts no space between two words, so a question in it is one
/// piece, and no row holds a whole question. In a piece that holds such letters, each stretch of them therefore
/// ends the run beside it and gives each pair of its neighbouring letters as a term, as a full-text index reads
/// text without spaces and as the daemon's memory capture reads the words two statements share; a pair of two
/// hiragana, the script of Japanese particles and endings, is left out, since unrelated sentences share it. So
/// `mainにpushしてもよいですか` gives `main` and `push`, `テストを実行` gives `テス`, `スト`, `トを`, `を実` and
/// `実行`, and one such letter alone gives nothing. A piece that gives no term this way, such as `3月` or a word of
/// hiragana alone, stays whole. A term shorter than two UTF-16 units is dropped, and so is a repeat. A query with
/// no term matches nothing, so a provider answers it without reading a row.
///
/// Every term of a piece stands inside the piece, so a text that holds the whole piece holds each of them: a text
/// that was a result of a query while each piece was one term is a result of it now. A query has no term now
/// exactly where it had none then.
///
/// The plugins' fallback search splits on characters that are neither a Unicode letter, a Unicode number nor `_`.
/// The two classes differ on the code points that carry the Alphabetic property and are neither a letter nor a
/// number, vowel signs and other dependent marks for the most part: a word written with such marks stays whole
/// here, where the plugins split it and may find no term. Most viramas, nuktas, tone marks and combining accents
/// carry no such property and split a word in both. A letter or a number that is not Alphabetic or Numeric would
/// split a word here and not there; Unicode defines every letter as Alphabetic and every number as Numeric, so
/// none does. Where the plugins split a word into shorter terms, they can match a row this function misses, and
/// where this function keeps a word whole, the reverse. The comparison holds while both runtimes use the same
/// version of Unicode's tables for lowering and for the two classes. [`rank`] differs from the plugins' search in
/// seven more places, which its documentation names: the tie of ids, a query of object ids, the count of terms, rows
/// marked stale, the label of a row, the text of a captured memory and a query that is the id of a session or a
/// message.
#[must_use]
pub fn query_terms(query: &str) -> Vec<String> {
    fn take(terms: &mut Vec<String>, term: &str) -> bool {
        let is_term = term.encode_utf16().count() >= 2;
        if is_term && !terms.iter().any(|taken| taken == term) {
            terms.push(term.to_owned());
        }
        is_term
    }

    let hiragana = |letter: char| matches!(letter, '\u{3040}'..='\u{309f}');
    let mut terms: Vec<String> = Vec::new();
    for piece in query
        .to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
    {
        if !piece.contains(is_unspaced_letter) {
            take(&mut terms, piece);
            continue;
        }
        // The run of other characters that stands open, by its start, and the unspaced letter before this one.
        let (mut run, mut before) = (None, None);
        let mut gave = false;
        for (at, letter) in piece.char_indices() {
            if !is_unspaced_letter(letter) {
                run.get_or_insert(at);
                before = None;
                continue;
            }
            if let Some(start) = run.take() {
                gave |= take(&mut terms, &piece[start..at]);
            }
            if let Some((start, first)) = before
                && !(hiragana(first) && hiragana(letter))
            {
                gave |= take(&mut terms, &piece[start..at + letter.len_utf8()]);
            }
            before = Some((at, letter));
        }
        if let Some(start) = run {
            gave |= take(&mut terms, &piece[start..]);
        }
        if !gave {
            take(&mut terms, piece);
        }
    }
    terms
}

/// Whether `letter` is a letter of Japanese or Chinese text, which puts no space between two words: kana,
/// bopomofo, an ideograph, or a mark that repeats one. Korean writes spaces and is read as other text is, and so
/// is every other script, also one that writes none, such as Thai.
#[must_use]
pub fn is_unspaced_letter(letter: char) -> bool {
    matches!(
        letter,
        '\u{3005}'..='\u{3007}'
            | '\u{3040}'..='\u{30ff}'
            | '\u{3100}'..='\u{312f}'
            | '\u{31a0}'..='\u{31bf}'
            | '\u{31f0}'..='\u{31ff}'
            | '\u{3400}'..='\u{4dbf}'
            | '\u{4e00}'..='\u{9fff}'
            | '\u{f900}'..='\u{faff}'
            | '\u{ff66}'..='\u{ff9f}'
            | '\u{20000}'..='\u{3ffff}'
    )
}

/// The positions in `entries` of at most `limit` results, best first.
///
/// The order this function gives is outside the contract: scoring is the provider's and may change between builds,
/// and the contract promises its two ranking guarantees alone (the section "What Find promises" of the contract
/// document). A caller relies on no other property of the order, and no answer exposes its reasons. One rule on which
/// entries are results is inside it: under the same section a record of `memory` that matches no term of the query is
/// no result. Within that section's rules, which parts of a query are terms, and whether one matches inside a longer
/// word, is the provider's.
///
/// An entry is a result when its lowered text contains at least one term of [`query_terms`]. Results order by
/// the count of distinct terms they contain, more first, then by the higher recency, then by the lower id in byte
/// order; entries equal in all three keep their order in `entries`. Equal entries, query and limit give equal
/// results. An entry's place depends on that entry alone, so a provider may rank page by page, keeping the
/// results so far beside the next page.
///
/// Beside the characters [`query_terms`] names, the plugins' search differs from this function in seven places. It
/// breaks a tie of ids by locale, where this function compares their bytes. And it looks a query whose every token
/// is an object id, bare or as an `id@commit` token, up by id before it ranks, and answers those rows whatever their
/// text; this function ranks alone, reads a bare id as one term and an `id@commit` token as two, the id and the
/// commit's digits split at the `@`, where a commit of one digit is too short to be a term, and answers an entry
/// only where its text holds one of them. The contract's way from a key to its record is Read. The
/// plugins' search keeps the first 16 distinct words of a query, where this function has no such bound. And where it
/// ranks, it puts every matching row that the daemon tells it a person marked stale behind all others, however many
/// terms each holds; this function knows no mark and orders by terms, recency and id alone. Of the other rows of
/// one score, one the daemon serves unlabeled goes first there, then a labeled one, then work in progress
/// that ended, each ahead of recency; this function knows no label. Of a memory that capture wrote, their snapshot scan
/// matches the summary without the attribution it opens with and, of capture's record in the
/// rationale, the `lead` and the `quote` alone; a rationale that is no such record it matches whole. And where the
/// query, trimmed and in its own case, holds a term and equals the `session` or the `message` at the top of such a
/// record, the scan counts every term as matched. This function ranks the text it is given and knows no record.
///
/// A provider leaves an expired memory out of `entries` (see [`expired`](crate::expired)), so that the cut at
/// `limit` never gives its place away; the positions then index the entries it ranked. One call runs to its end
/// and reads no clock. Its work is the count of terms times the lowered bytes of the entries it is passed,
/// results kept from an earlier page and ranked again among them, and a query of 4,096 bytes holds over a thousand
/// terms. A provider with a deadline bounds the bytes of text it passes to one call and checks its deadline between
/// calls; a bound on rows, or a check between calls, does not bound a call already running. One that ranks page by
/// page builds one [`TermMatcher`] for the query and counts each entry once with it.
#[must_use]
pub fn rank(query: &str, limit: usize, entries: &[RankEntry<'_>]) -> Vec<usize> {
    let terms = query_terms(query);
    if terms.is_empty() {
        return Vec::new();
    }
    let (positions, counted): (Vec<usize>, Vec<Counted<'_>>) = entries
        .iter()
        .enumerate()
        .filter_map(|(position, entry)| {
            let matched = matched_terms(&terms, entry.text);
            (matched > 0).then_some((
                position,
                Counted {
                    matched,
                    recency: entry.recency,
                    id: entry.id,
                },
            ))
        })
        .unzip();
    rank_counted(limit, &counted)
        .into_iter()
        .map(|hit| positions[hit])
        .collect()
}

/// An entry of [`rank_counted`]: how many of the query's terms its text holds, as [`matched_terms`] counts them,
/// its recency and its id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counted<'a> {
    pub matched: usize,
    pub recency: u64,
    pub id: &'a [u8],
}

/// How many of `terms`, the [`query_terms`] of a query, the lowered `text` contains: the first key of [`rank`]'s
/// order, and zero for an entry that is no result.
///
/// This is the reference count, and it searches the text once for every term. A provider that ranks page by page
/// counts each entry once with a [`TermMatcher`], which answers the same count, and orders the entries it keeps
/// with [`rank_counted`], so it can check its deadline between entries.
#[must_use]
pub fn matched_terms(terms: &[String], text: &str) -> usize {
    let text = lowered_for(terms, text);
    terms
        .iter()
        .filter(|term| text.contains(term.as_str()))
        .count()
}

/// Where it answers `true`, lowering `A` to `Z` alone in `text` leaves every term of a query found or not found as
/// lowering the whole text by `str::to_lowercase` does; `false` says only that the two can differ. `ascii_terms` says
/// that every term of the query is ASCII.
///
/// In a text of ASCII the two lowerings give the same bytes. In any other text they agree for terms of ASCII
/// where the text holds neither `İ` (U+0130), which lowers to `i` and a combining dot, nor the Kelvin sign
/// (U+212A), which lowers to `k`: every other character outside ASCII lowers to characters outside ASCII, so
/// the runs of ASCII in the lowered text are the lowered runs of ASCII in the text, and a term of ASCII stands
/// inside one such run or nowhere.
#[must_use]
pub fn ascii_lowering_suffices(ascii_terms: bool, text: &str) -> bool {
    text.is_ascii() || (ascii_terms && !text.contains('\u{130}') && !text.contains('\u{212A}'))
}

/// `text` lowered for a search for `terms`: `A` to `Z` alone where [`ascii_lowering_suffices`], and whole elsewhere.
/// The whole lowering goes character by character behind the first one outside ASCII, so the shorter one saves work
/// where much of the text stands behind it, and none in a text of ASCII.
fn lowered_for(terms: &[String], text: &str) -> String {
    if ascii_lowering_suffices(terms.iter().all(|term| term.is_ascii()), text) {
        text.to_ascii_lowercase()
    } else {
        text.to_lowercase()
    }
}

/// [`rank`] over entries whose term counts are taken: the positions of at most `limit` entries with a count
/// above zero, in [`rank`]'s order.
#[must_use]
pub fn rank_counted(limit: usize, entries: &[Counted<'_>]) -> Vec<usize> {
    let mut matched: Vec<usize> = (0..entries.len())
        .filter(|&position| entries[position].matched > 0)
        .collect();
    matched.sort_by_key(|&position| {
        let entry = &entries[position];
        (Reverse(entry.matched), Reverse(entry.recency), entry.id)
    });
    matched.truncate(limit);
    matched
}

/// A decision row that `kernel.read` serves, by the members that decide whether a scan of the portable gateway
/// counts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScannedRow<'a> {
    pub visibility: &'a str,
    pub labeled: bool,
    pub sensitivity: &'a str,
    pub source_revision: i64,
    pub source_kind: &'a str,
    /// The lineage.
    pub source_id: &'a str,
    /// The bytes of the longest of the decision's kind, summary and rationale. A caller that knows only a bound none
    /// of them passes can give that bound: a row that counts with it counts, and one that does not tells nothing of its
    /// texts.
    pub longest_text: usize,
}

impl ScannedRow<'_> {
    /// Whether a scan of the portable gateway counts the row toward its scan bound: a row marked
    /// `visible` with its `labeled` flag unset or `labeled` with it set, whose class is `normal` or `sensitive`, and
    /// whose revision, source kind, lineage and texts are within the contract's bounds. The caller asks it of the
    /// decisions of the scanned domain alone. The object's id is not tested: the contract bounds the key, a chain's
    /// first id, and a corrected record's head has another id. Nor is its expiry: the scan counts an expired rejected
    /// approach ([`expired`](crate::expired)) and leaves it out of the rows it ranks.
    ///
    /// The daemon's matching page of `kernel.read` and the gateway's scan both call it, so the two count alike. The
    /// gateway also asks it of the head a Read serves and of the head that confirms a Find's result.
    #[must_use]
    pub fn counts(&self) -> bool {
        matches!(self.visibility, "visible" | "labeled")
            && self.labeled == (self.visibility == "labeled")
            && matches!(self.sensitivity, "normal" | "sensitive")
            && u64::try_from(self.source_revision).is_ok_and(|revision| revision <= MAX_REVISION)
            && self.source_kind.len() <= MAX_SOURCE_KIND_BYTES
            && self.source_id.len() <= MAX_LINEAGE_BYTES
            && self.longest_text <= MAX_TEXT_FIELD_BYTES
    }
}

/// The fewest terms a [`TermMatcher`] builds its automaton for. With fewer, searching the text for each term
/// tends to cost less than reading it once through the automaton's table, which takes a load for every byte. The
/// count is a measured value of one x86-64 host (AMD EPYC 9R14), where the two ways cross at about 24 terms for
/// rows of 150 bytes and at about 37 for rows of 4,000 bytes, with terms that are words of the rows' own text,
/// so that from 40 terms the automaton lost on neither; other processors, texts and shares of absent terms were
/// not measured. [`TermMatcher::matches`] takes the same switch, and so does the daemon's search of stored payload
/// bytes; where their ways cross was not measured, nor where the count's do since texts are lowered by
/// [`ascii_lowering_suffices`].
pub const AUTOMATON_TERMS: usize = 40;

/// The most entries of an automaton's table, which then takes 16 MiB, and its two lists of states at most as
/// much again: sixteen times what the terms of a query of [`MAX_QUERY_BYTES`](crate::MAX_QUERY_BYTES) of ASCII
/// take. The bound is held against a state for every byte of the terms, which terms that share a start do not
/// need; terms whose bytes would need more by that count are searched for one by one.
const MOST_TABLE_ENTRIES: usize = 1 << 22;

/// No term ends at a state.
const NO_TERM: u32 = u32::MAX;

/// The bit of a transition whose target state ends a term, itself or through a suffix.
const HIT: u32 = 1 << 31;

/// The words of the set of terms met that a count keeps on the stack: enough for the 1,365 terms a query of
/// [`MAX_QUERY_BYTES`](crate::MAX_QUERY_BYTES) can hold.
const INLINE_WORDS: usize = 22;

/// The [`query_terms`] of one query, ready to count the terms a text contains.
///
/// [`TermMatcher::matched`] answers what [`matched_terms`] answers for the query's terms, for every text. From
/// 40 terms up it counts them in one pass over the text, so the work of one text grows with its bytes and no
/// longer with the count of terms; with fewer terms, or with terms whose bytes together would pass the bound of
/// its table, it searches as [`matched_terms`] does. A provider that ranks page by page builds the matcher once
/// for a Find and counts each entry with it.
#[derive(Debug, Clone)]
pub struct TermMatcher {
    terms: Vec<String>,
    /// The terms as one automaton, where they are many enough and their table is within its bound.
    automaton: Option<Automaton>,
}

impl TermMatcher {
    /// The matcher of the terms of `query`.
    #[must_use]
    pub fn new(query: &str) -> Self {
        let terms = query_terms(query);
        let automaton = if terms.len() < AUTOMATON_TERMS {
            None
        } else {
            Automaton::new(&terms)
        };
        Self { terms, automaton }
    }

    /// Whether the query holds no term, so that no text is a result.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }

    /// The count of the query's terms: the most [`TermMatcher::matched`] answers.
    #[must_use]
    pub fn len(&self) -> usize {
        self.terms.len()
    }

    /// How many of the query's terms the lowered `text` contains: what [`matched_terms`] answers for the
    /// [`query_terms`] of the query.
    #[must_use]
    pub fn matched(&self, text: &str) -> usize {
        match &self.automaton {
            Some(automaton) => automaton.matched(text),
            None => matched_terms(&self.terms, text),
        }
    }

    /// Whether the lowered `text` contains at least one of the query's terms: what `self.matched(text) > 0`
    /// answers, for every text, ended at the first term found.
    #[must_use]
    pub fn matches(&self, text: &str) -> bool {
        match &self.automaton {
            Some(automaton) => automaton.matches(text),
            None => {
                let text = lowered_for(&self.terms, text);
                self.terms.iter().any(|term| text.contains(term.as_str()))
            }
        }
    }
}

/// The dictionary automaton of Aho and Corasick over the bytes of a query's terms, with every transition
/// tabled: it reads a text once and meets each term that ends at each byte.
///
/// The table holds a row for each state and, in a row, a column for each distinct byte of the terms and one
/// more, rounded up to a power of two. The terms of a query of 4,096 bytes of ASCII take about 1 MiB.
#[derive(Debug, Clone)]
struct Automaton {
    /// The column of each byte: zero for a byte no term holds. `A` to `Z` take the columns of `a` to `z`, since
    /// no term holds an upper-case ASCII letter and no lowered text does.
    columns: [u8; 256],
    /// A row holds two to this power columns.
    shift: u32,
    /// For each state and column, the place of the next state's row in this table, with [`HIT`] set where that
    /// state ends a term.
    next: Vec<u32>,
    /// The term that ends at each state, or [`NO_TERM`].
    term: Vec<u32>,
    /// For each state, its longest proper suffix that ends a term, or zero.
    shorter: Vec<u32>,
    /// The count of terms.
    terms: usize,
}

impl Automaton {
    /// The automaton of `terms`, which are distinct and not empty, or `None` where a table with a state for every
    /// byte of the terms would pass [`MOST_TABLE_ENTRIES`].
    fn new(terms: &[String]) -> Option<Self> {
        // A term is UTF-8, which never holds 13 of the byte values, so a column fits a byte.
        let mut columns = [0u8; 256];
        let mut distinct = 1usize;
        for byte in terms.iter().flat_map(|term| term.bytes()) {
            let column = &mut columns[usize::from(byte)];
            if *column == 0 {
                *column = u8::try_from(distinct).ok()?;
                distinct += 1;
            }
        }
        for upper in b'A'..=b'Z' {
            columns[usize::from(upper)] = columns[usize::from(upper.to_ascii_lowercase())];
        }
        let shift = distinct.next_power_of_two().trailing_zeros();
        let width = 1usize << shift;
        // A state for each byte of the terms at most, and the start.
        let most_states = 1 + terms.iter().map(String::len).sum::<usize>();
        if most_states > MOST_TABLE_ENTRIES >> shift {
            return None;
        }

        // The trie of the terms: a zero entry is no child, since no edge leads to the start.
        let mut next = vec![0u32; width];
        let mut term = vec![NO_TERM];
        for (index, text) in terms.iter().enumerate() {
            let mut state = 0usize;
            for byte in text.bytes() {
                let entry = (state << shift) | usize::from(columns[usize::from(byte)]);
                if next[entry] == 0 {
                    next[entry] = u32::try_from(term.len()).ok()?;
                    next.resize(next.len() + width, 0);
                    term.push(NO_TERM);
                }
                state = next[entry] as usize;
            }
            term[state] = u32::try_from(index).ok()?;
        }

        // Breadth first, so the row of a state's longest proper suffix is whole before the state's own row
        // takes from it what the trie leaves open.
        let mut suffix = vec![0u32; term.len()];
        let mut shorter = vec![0u32; term.len()];
        let mut queue: std::collections::VecDeque<usize> = next[..width]
            .iter()
            .filter(|&&child| child != 0)
            .map(|&child| child as usize)
            .collect();
        while let Some(state) = queue.pop_front() {
            let fallback = suffix[state] as usize;
            shorter[state] = if term[fallback] == NO_TERM {
                shorter[fallback]
            } else {
                suffix[state]
            };
            for column in 0..width {
                let through_suffix = next[(fallback << shift) | column];
                let entry = &mut next[(state << shift) | column];
                if *entry == 0 {
                    *entry = through_suffix;
                } else {
                    suffix[*entry as usize] = through_suffix;
                    queue.push_back(*entry as usize);
                }
            }
        }
        // Each entry becomes the place of its state's row, which the bound above keeps under the hit bit.
        for entry in &mut next {
            let state = *entry as usize;
            let hit = term[state] != NO_TERM || shorter[state] != 0;
            *entry = (*entry << shift) | if hit { HIT } else { 0 };
        }
        Some(Self {
            columns,
            shift,
            next,
            term,
            shorter,
            terms: terms.len(),
        })
    }

    /// How many of the terms the lowered `text` contains, as [`matched_terms`] counts them.
    fn matched(&self, text: &str) -> usize {
        Self::read(text, |bytes| self.count(bytes))
    }

    /// Whether a term ends somewhere in the lowered `text`.
    fn matches(&self, text: &str) -> bool {
        Self::read(text, |bytes| self.ends_a_term(bytes))
    }

    /// Hands `scan` the bytes the automaton reads for `text`. A text of ASCII alone is read as it stands, since
    /// the columns fold `A` to `Z` onto `a` to `z`, which is what lowering does to such a text; any other text
    /// is lowered whole first.
    fn read<T>(text: &str, scan: impl FnOnce(&[u8]) -> T) -> T {
        if text.is_ascii() {
            scan(text.as_bytes())
        } else {
            scan(text.to_lowercase().as_bytes())
        }
    }

    /// Whether a term ends somewhere in `bytes`: the first transition into a state that ends one.
    fn ends_a_term(&self, bytes: &[u8]) -> bool {
        let mut row = 0usize;
        for &byte in bytes {
            let entry = self.next[row | usize::from(self.columns[usize::from(byte)])];
            if entry & HIT != 0 {
                return true;
            }
            row = entry as usize;
        }
        false
    }

    /// The count of terms that end somewhere in `bytes`.
    fn count(&self, bytes: &[u8]) -> usize {
        let words = self.terms.div_ceil(64);
        let mut inline = [0u64; INLINE_WORDS];
        let mut spilled = Vec::new();
        let met: &mut [u64] = if words <= INLINE_WORDS {
            &mut inline[..words]
        } else {
            spilled.resize(words, 0);
            &mut spilled
        };
        let mut found = 0usize;
        let mut row = 0usize;
        for &byte in bytes {
            let entry = self.next[row | usize::from(self.columns[usize::from(byte)])];
            row = (entry & !HIT) as usize;
            if entry & HIT == 0 {
                continue;
            }
            // The terms that end at this byte: the state's own, and each shorter one that is its suffix.
            let mut ending = row >> self.shift;
            while ending != 0 {
                // A state that ends no term of its own leads on to the shorter terms alone.
                if self.term[ending] != NO_TERM {
                    let index = self.term[ending] as usize;
                    let word = &mut met[index / 64];
                    let bit = 1u64 << (index % 64);
                    if *word & bit != 0 {
                        // The walk that met this term went on to every shorter one, so the steps of all
                        // walks together stay within the bytes read and the terms.
                        break;
                    }
                    *word |= bit;
                    found += 1;
                    if found == self.terms {
                        return found;
                    }
                }
                ending = self.shorter[ending] as usize;
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::{AUTOMATON_TERMS, MOST_TABLE_ENTRIES, TermMatcher, matched_terms, query_terms};

    /// `count` distinct terms of `bytes` bytes together over the digits and `q`: twelve columns with the one of
    /// every other byte, so a row of sixteen.
    fn query_of(count: usize, bytes: usize) -> String {
        let terms: Vec<String> = (0..count)
            .map(|number| {
                let longer = usize::from(number < bytes % count);
                format!("{number:03}{}", "q".repeat(bytes / count + longer - 3))
            })
            .collect();
        terms.join(" ")
    }

    /// Which way a matcher counts shows in no count, so this test reads it from the matcher: a matcher that never
    /// built its automaton, or built one past the table's bound, would pass every test of its counts.
    #[test]
    fn a_matcher_builds_its_automaton_from_the_switch_up_and_within_the_table_bound() {
        let below = TermMatcher::new(&query_of(AUTOMATON_TERMS - 1, 4 * (AUTOMATON_TERMS - 1)));
        assert!(below.automaton.is_none());
        let at = TermMatcher::new(&query_of(AUTOMATON_TERMS, 4 * AUTOMATON_TERMS));
        assert!(at.automaton.is_some());

        // The bound is held against the start and a state for every byte of the terms, in rows of sixteen.
        let states = MOST_TABLE_ENTRIES / 16;
        let within = TermMatcher::new(&query_of(AUTOMATON_TERMS, states - 1));
        assert!(within.automaton.is_some());
        let query = query_of(AUTOMATON_TERMS, states);
        let past = TermMatcher::new(&query);
        assert!(past.automaton.is_none());
        let terms = query_terms(&query);
        let text = format!("{} and {}", terms[0], &terms[1][1..]);
        assert_eq!(matched_terms(&terms, &text), 1);
        assert_eq!(past.matched(&text), 1);
        // The presence test of the same matcher, which searches term by term too: a text that holds a term
        // other than the first, and one that holds none.
        assert!(past.matches(&format!("x {} y", terms[7])));
        assert!(!past.matches(&format!("x {} y", &terms[7][1..])));
        assert_eq!(past.len(), AUTOMATON_TERMS);
    }
}
