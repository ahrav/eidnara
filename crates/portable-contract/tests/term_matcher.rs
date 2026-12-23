//! The term matcher against the reference function: `TermMatcher::matched` counts what `matched_terms` counts
//! for the terms of the same query, and `TermMatcher::matches` says whether that count is above zero, on cases
//! worked by hand and on generated queries and texts.
//!
//! Wrong matchers these tests reject, each run by hand against them: one that reports a state's own term and not
//! the shorter terms that end at the same byte (`he` inside `she`); one that returns to the start after a byte
//! that does not continue a term, losing the suffix already read (`aab` inside `aaab`); one that counts each
//! place a term ends and not each term once; one that marks a state only where a term of its own ends (`bc`
//! inside `abcx` beside the term `abcd`), and one that looks for a shorter term one suffix away and no further
//! (`bc` inside `xabc`); one that counts one shorter term behind the state's own and no further (`xabc`, `abc`
//! and `bc` inside `xabc`), or any fixed count of them (up to eight suffixes of one text); one that folds a text's
//! bytes where the reference lowers its characters (`É`, `İ`, a
//! final `Σ`), and one that folds none; and one whose set of terms met holds 64 terms. And of `matches`, which
//! ends at the first term found: one that looks for a query's first term alone (`cached ache` in `a headache`),
//! one that does not lower the text (`release` in `The RELEASE`), with few terms and with many, and one that
//! answers for a query with no term.

use portable_contract::{TermMatcher, matched_terms, query_terms};

/// What the reference function counts for `query` in `text`.
fn reference(query: &str, text: &str) -> usize {
    matched_terms(&query_terms(query), text)
}

/// `query` with 40 more terms, `zq00` to `zq39`, which no text of these tests holds: the count a query needs
/// for the matcher to read a text in one pass.
fn many(query: &str) -> String {
    let filler: Vec<String> = (0..40).map(|number| format!("zq{number:02}")).collect();
    format!("{query} {}", filler.join(" "))
}

/// The count of `query` in `text`, which the matcher and the reference function agree on with the terms of
/// `query` alone and among 40 more that the text does not hold; with each set of terms the matcher says a term
/// is in the text exactly where the count is above zero.
#[track_caller]
fn agree(query: &str, text: &str) -> usize {
    let matched = TermMatcher::new(query).matched(text);
    assert_eq!(
        matched,
        reference(query, text),
        "query {query:?} in text {text:?}"
    );
    assert_eq!(
        TermMatcher::new(query).matches(text),
        matched > 0,
        "query {query:?} in text {text:?}"
    );
    let among_many = many(query);
    assert_eq!(
        TermMatcher::new(&among_many).matched(text),
        reference(&among_many, text),
        "query {among_many:?} in text {text:?}"
    );
    assert_eq!(
        TermMatcher::new(&among_many).matches(text),
        matched > 0,
        "query {among_many:?} in text {text:?}"
    );
    assert_eq!(
        reference(&among_many, text),
        matched,
        "the filler is in {text:?}"
    );
    matched
}

#[test]
fn terms_that_end_at_one_byte_each_count() {
    // "ushers" ends "she", "he" and "hers" inside it; "his" is absent.
    assert_eq!(agree("he she his hers", "ushers"), 3);
    // A term that a longer one holds inside its start (`ache` inside `cache`, the start of `cached`), in a text
    // that never enters the longer term.
    assert_eq!(agree("cached ache", "a headache"), 1);
    // A term that ends inside the start of a longer one, at a byte where no term of that length ends.
    assert_eq!(agree("abcd bc", "abcx"), 1);
    // The same two suffixes away: `xabc` ends no term, nor does its suffix `abc`, and `bc` does.
    assert_eq!(agree("xabcz abcy bc", "xabc"), 1);
    // Three terms end at one byte, each a suffix of the one before: a count that follows one shorter term and no
    // further counts two.
    assert_eq!(agree("xabc abc bc", "xabc"), 3);
    // The same for one to eight terms that end at the text's last byte, its suffixes of two bytes and more: each
    // is in the text, so each counts, and a count that follows a fixed number of shorter terms stops short of one.
    let text = "ihgfedcba";
    for count in 1..=8 {
        let suffixes: Vec<&str> = (0..count).map(|start| &text[start..]).collect();
        assert_eq!(agree(&suffixes.join(" "), text), count, "{suffixes:?}");
    }
}

#[test]
fn a_byte_that_ends_one_prefix_keeps_the_suffix_already_read() {
    assert_eq!(agree("aab", "aaab"), 1);
    assert_eq!(agree("abab abc", "ababc"), 2);
    assert_eq!(agree("abcd bce", "abce"), 1);
}

#[test]
fn a_term_counts_once_however_often_it_occurs() {
    assert_eq!(agree("alpha beta", "alpha alpha alpha"), 1);
    assert_eq!(agree("aa", "aaaaaaaa"), 1);
}

#[test]
fn a_text_is_lowered_as_the_reference_lowers_it() {
    // ASCII letters fold in a text of ASCII alone.
    assert_eq!(agree("release checklist", "The RELEASE CheckList"), 2);
    // A text with other characters is lowered whole: É to é, and İ to i and a combining dot, which stands
    // between the i and the s.
    assert_eq!(agree("été", "L'ÉTÉ dernier"), 1);
    assert_eq!(agree("stanbul", "İSTANBUL"), 1);
    assert_eq!(agree("istanbul", "İSTANBUL"), 0);
    // A final capital sigma lowers to ς and an inner one to σ, so each term finds its own word alone.
    assert_eq!(agree("ος", "ΟΣ"), 1);
    assert_eq!(agree("οσ", "ΟΣ"), 0);
    assert_eq!(agree("οσα", "ΟΣΑ"), 1);
    // An upper-case letter outside ASCII is not folded by its bytes in a text of ASCII alone: no such text
    // holds it, and the term is lowered before it is tabled.
    assert_eq!(agree("ÉTÉ", "ete"), 0);
    // A term never reaches across the line feed that joins a summary and a rationale.
    assert_eq!(agree("ab", "a\nb"), 0);
}

#[test]
fn a_query_with_no_term_matches_no_text() {
    for query in ["", "a b c", "!! -- ??", "é"] {
        let matcher = TermMatcher::new(query);
        assert!(matcher.is_empty(), "{query:?} has no term");
        assert_eq!(matcher.matched("a b c !! é anything"), 0);
        assert!(!matcher.matches("a b c !! é anything"));
    }
    assert!(!TermMatcher::new("ab").is_empty());
    assert!(!TermMatcher::new(&many("")).is_empty());
}

/// A generator of the same sequence on every run and every platform.
struct Sequence(u64);

impl Sequence {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next() % bound as u64).unwrap()
    }

    /// A string of up to `longest` pieces of `pieces`.
    fn string(&mut self, pieces: &[&str], longest: usize) -> String {
        let count = self.below(longest + 1);
        (0..count)
            .map(|_| pieces[self.below(pieces.len())])
            .collect()
    }
}

/// Two letters and a separator, so that terms overlap, repeat inside one another and end at one byte.
const NARROW: &[&str] = &["a", "b", "a", "b", "_", " ", "A", "B"];

/// Words that share prefixes and suffixes, in both cases, with separators.
const WORDS: &[&str] = &[
    "he", "she", "his", "hers", "ushers", "cache", "cached", "ache", "re", "release", "lease",
    "HE", "She", "CACHE", "Re", " ", " ", "-", "_", "\n", "1", "2", "x",
];

/// Characters whose lowering is not their bytes' folding, beside ASCII of both cases.
const WIDE: &[&str] = &[
    "é", "É", "Σ", "σ", "ς", "İ", "ı", "ß", "ẞ", "ǅ", "к", "К", "𝒜", "\u{301}", "ा", "क", "a", "A",
    "o", "O", "Ο", "ο", " ", " ", "-", "i", "I", "\u{307}",
];

#[test]
fn generated_queries_and_texts_count_as_the_reference_counts() {
    let mut sequence = Sequence(0x9E37_79B9_7F4A_7C15);
    let mut matched_some = 0usize;
    let mut matched_several = 0usize;
    for (pieces, query_pieces, text_pieces) in
        [(NARROW, 24, 200), (WORDS, 16, 120), (WIDE, 24, 200)]
    {
        for case in 0..6_000 {
            // Every second query holds 40 terms more, so both of the matcher's ways to count are held to the
            // reference.
            let query = sequence.string(pieces, query_pieces);
            let query = if case % 2 == 0 { query } else { many(&query) };
            let matcher = TermMatcher::new(&query);
            let terms = query_terms(&query);
            for _ in 0..4 {
                let text = sequence.string(pieces, text_pieces);
                let matched = matcher.matched(&text);
                assert_eq!(
                    matched,
                    matched_terms(&terms, &text),
                    "query {query:?} in text {text:?}"
                );
                assert_eq!(
                    matcher.matches(&text),
                    matched > 0,
                    "query {query:?} in text {text:?}"
                );
                matched_some += usize::from(matched > 0);
                matched_several += usize::from(matched > 1);
            }
        }
    }
    // The cases are not vacuous: many texts hold a term, and many hold more than one.
    assert!(matched_some > 20_000, "{matched_some} texts hold a term");
    assert!(
        matched_several > 5_000,
        "{matched_several} texts hold several terms"
    );
}

/// Every term of two characters over `a` to `z`, the digits and `_`: 1,369 terms.
fn every_pair() -> Vec<String> {
    let letters: Vec<char> = ('a'..='z').chain('0'..='9').chain(['_']).collect();
    letters
        .iter()
        .flat_map(|first| letters.iter().map(move |second| format!("{first}{second}")))
        .collect()
}

#[test]
fn the_longest_query_of_the_contract_counts_as_the_reference_counts() {
    // 1,365 terms of two characters are the most a query of 4,096 bytes holds.
    let query = every_pair()[..1365].join(" ");
    assert_eq!(query.len(), 4094);
    let matcher = TermMatcher::new(&query);
    let terms = query_terms(&query);
    assert_eq!(terms.len(), 1365);
    assert_eq!(matcher.len(), 1365);
    let mut sequence = Sequence(0x2545_F491_4F6C_DD1D);
    let pieces: Vec<String> = ('a'..='z')
        .chain('A'..='Z')
        .chain('0'..='9')
        .chain([' ', '_', '.'])
        .map(String::from)
        .collect();
    let pieces: Vec<&str> = pieces.iter().map(String::as_str).collect();
    let mut most = 0usize;
    for _ in 0..2_000 {
        let text = sequence.string(&pieces, 600);
        let matched = matcher.matched(&text);
        assert_eq!(matched, matched_terms(&terms, &text), "text {text:?}");
        assert_eq!(matcher.matches(&text), matched > 0, "text {text:?}");
        most = most.max(matched);
    }
    assert!(most > 300, "a text holds {most} of the terms");
    // A text that holds every term, so the count stops at the whole set.
    let all = every_pair().join(" ").to_uppercase();
    assert_eq!(matcher.matched(&all), 1365);
}

#[test]
fn a_query_of_more_terms_than_the_contract_admits_counts_as_the_reference_counts() {
    // 2,738 terms: every pair, and every pair doubled, which holds its pair.
    let pairs = every_pair();
    let query = pairs
        .iter()
        .map(|pair| format!("{pair} {pair}{pair}"))
        .collect::<Vec<_>>()
        .join(" ");
    let matcher = TermMatcher::new(&query);
    let terms = query_terms(&query);
    assert_eq!(terms.len(), 2738);
    assert_eq!(matcher.len(), 2738);
    let text = "zz__ 9_9_ abab q";
    assert_eq!(matcher.matched(text), matched_terms(&terms, text));
    let all = pairs.concat();
    assert_eq!(matcher.matched(&all), matched_terms(&terms, &all));
}
