//! The reference ranking function, which both providers of release 1 call; [`rank`] states its place.

use std::cmp::Reverse;

/// One entry to rank: the text a query is matched against, the provider's recency ordinal (higher is newer) and
/// the entry's id. The plugins match a memory's summary and rationale joined by a line feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RankEntry<'a> {
    pub text: &'a str,
    pub recency: u64,
    pub id: &'a [u8],
}

/// The terms of a query, in first-seen order.
///
/// The query is lowered, then split on every run of characters that are neither alphanumeric
/// ([`char::is_alphanumeric`]) nor `_`; a piece shorter than two UTF-16 units is dropped, and so is a repeat. A
/// query with no term matches nothing, so a provider answers it without reading a row.
///
/// The plugins' fallback search splits on characters that are neither a Unicode letter, a Unicode number nor `_`.
/// The two classes differ on the code points that carry the Alphabetic property and are neither a letter nor a
/// number, vowel signs and other dependent marks for the most part: a word written with such marks stays whole
/// here, where the plugins split it and may find no term. Most viramas, nuktas, tone marks and combining accents
/// carry no such property and split a word in both.
#[must_use]
pub fn query_terms(query: &str) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    for piece in query
        .to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
    {
        if piece.encode_utf16().count() >= 2 && !terms.iter().any(|term| term == piece) {
            terms.push(piece.to_owned());
        }
    }
    terms
}

/// The positions in `entries` of at most `limit` results, best first.
///
/// This function is outside the contract: scoring is the provider's and may change between builds, and the
/// contract promises its two ranking guarantees alone (the section "What Find promises" of the contract
/// document). A caller relies on no other property of the order, and no answer exposes its reasons.
///
/// An entry is a result when its lowered text contains at least one term of [`query_terms`]. Results order by
/// the count of distinct terms they contain, more first, then by the higher recency, then by the lower id in byte
/// order; entries equal in all three keep their order in `entries`. Equal entries, query and limit give equal
/// results. An entry's place depends on that entry alone, so a provider may rank page by page, keeping the
/// results so far beside the next page.
///
/// A provider leaves an expired memory out of `entries` (see [`expired`](crate::expired)), so that the cut at
/// `limit` never gives its place away; the positions then index the entries it ranked. The work grows with the
/// count of terms times the lowered bytes of every entry, and a query of 4,096 bytes holds over a thousand terms,
/// so a provider sizes its scan bound for that case; one that ranks page by page counts each entry once with
/// [`matched_terms`].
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

/// An entry of [`rank_counted`]: the count [`matched_terms`] gave for its text, its recency and its id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counted<'a> {
    pub matched: usize,
    pub recency: u64,
    pub id: &'a [u8],
}

/// How many of `terms`, the [`query_terms`] of a query, the lowered `text` contains: the first key of [`rank`]'s
/// order, and zero for an entry that is no result.
///
/// A provider that ranks page by page counts each entry once, here, and orders the entries it keeps with
/// [`rank_counted`], so it reads an entry's text once and can check its deadline between entries.
#[must_use]
pub fn matched_terms(terms: &[String], text: &str) -> usize {
    let text = text.to_lowercase();
    terms
        .iter()
        .filter(|term| text.contains(term.as_str()))
        .count()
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
