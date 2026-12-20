//! The reference ranking function, which the shared fixture holds a provider to; scoring stays each provider's
//! own. In this tree the crate's own tests call it; the gateway does not, and the conformance crate's
//! test stub and the TypeScript plugins rank with their own code. [`rank`] states its place.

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
/// carry no such property and split a word in both. A letter or a number that is not Alphabetic or Numeric would
/// split a word here and not there; Unicode defines every letter as Alphabetic and every number as Numeric, so
/// none does. Where the plugins split a word into shorter terms, they can match a row this function misses, and
/// where this function keeps a word whole, the reverse. The comparison holds while both runtimes use the same
/// version of Unicode's tables for lowering and for the two classes. [`rank`] differs from the plugins' search in
/// two more places, which its documentation names: the tie of ids and a query of object ids.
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
/// Beside the characters [`query_terms`] names, the plugins' search differs from this function in two places. It
/// breaks a tie of ids by locale, where this function compares their bytes. And it looks a query whose every token
/// is an object id, bare or as an `id@commit` token, up by id before it ranks, and answers those rows whatever their
/// text; this function ranks alone, reads a bare id as one term and an `id@commit` token as two, the id and the
/// commit's digits split at the `@`, where a commit of one digit is too short to be a term, and answers an entry
/// only where its text holds one of them. The contract's way from a key to its record is Read.
///
/// A provider leaves an expired memory out of `entries` (see [`expired`](crate::expired)), so that the cut at
/// `limit` never gives its place away; the positions then index the entries it ranked. One call runs to its end
/// and reads no clock. Its work is the count of terms times the lowered bytes of the entries it is passed,
/// results kept from an earlier page and ranked again among them, and a query of 4,096 bytes holds over a thousand
/// terms. A provider with a deadline bounds the bytes of text it passes to one call and checks its deadline between
/// calls; a bound on rows, or a check between calls, does not bound a call already running. One that ranks page by
/// page counts each entry once with [`matched_terms`].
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
    matched_in_lowered(terms, &text.to_lowercase())
}

/// [`matched_terms`] for a text that is lowered already, as [`str::to_lowercase`] lowers it: a provider that keeps
/// an entry between two Finds lowers its text once and counts each query's terms here.
#[must_use]
pub fn matched_in_lowered(terms: &[String], lowered: &str) -> usize {
    terms
        .iter()
        .filter(|term| lowered.contains(term.as_str()))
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
