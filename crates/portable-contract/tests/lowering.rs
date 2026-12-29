//! The count of `matched_terms`, and the answers of `TermMatcher` with few terms, against their definition: a term
//! counts where the text, lowered whole by `str::to_lowercase`, contains it. Both lower `A` to `Z` alone where no
//! term can tell the difference, and these tests hold that shorter lowering to the definition.
//!
//! Wrong lowerings these tests reject, each run by hand against them: one that lowers `A` to `Z` alone in every
//! text (`CAFÉ` then holds no `café`); one that does so wherever the terms are ASCII, whatever the text holds
//! (the Kelvin sign then lowers to no `k`, and `İ` to no `i`); and one that lowers nothing.

use portable_contract::{TermMatcher, matched_terms, query_terms};

/// The definition: how many of `terms` the text holds once `str::to_lowercase` has lowered all of it.
fn defined(terms: &[String], text: &str) -> usize {
    let lowered = text.to_lowercase();
    terms
        .iter()
        .filter(|term| lowered.contains(term.as_str()))
        .count()
}

/// The count of `query` in `text`, which the function and the matcher give as the definition gives it; the matcher
/// says a term is in the text exactly where that count is above zero.
#[track_caller]
fn counted(query: &str, text: &str) -> usize {
    let terms = query_terms(query);
    let count = matched_terms(&terms, text);
    assert_eq!(
        count,
        defined(&terms, text),
        "query {query:?} in text {text:?}"
    );
    let matcher = TermMatcher::new(query);
    assert_eq!(
        matcher.matched(text),
        count,
        "query {query:?} in text {text:?}"
    );
    assert_eq!(
        matcher.matches(text),
        count > 0,
        "query {query:?} in text {text:?}"
    );
    count
}

#[test]
fn a_term_is_counted_in_either_letter_case_of_a_text_inside_and_outside_ascii() {
    assert_eq!(counted("needle thread", "A NEEDLE and a Thread"), 2);
    // A text outside ASCII holds a term of ASCII in its runs of ASCII.
    assert_eq!(
        counted("needle caf eye", "CAFÉ \u{2014} a Needle\u{2019}s EYE"),
        3
    );
    // A term outside ASCII is found through the whole lowering.
    assert_eq!(counted("café", "CAFÉ"), 1);
    assert_eq!(counted("ας needle", "ΑΣ NEEDLE"), 2);
    // The Kelvin sign lowers to `k`, and `İ` to `i` before a combining dot: the lowered text holds a term of
    // ASCII where the text's own runs of ASCII do not.
    assert_eq!(counted("kelvin", "300 \u{212A}elvin"), 1);
    assert_eq!(counted("taxi", "TAX\u{130}"), 1);
    assert_eq!(counted("kelvin taxi", "300 Kelvin by TAXI \u{2014}"), 2);
}

/// The ground of the shorter lowering: outside `İ` and the Kelvin sign, no character outside ASCII lowers into
/// ASCII, alone or inside a word, where `str::to_lowercase` reads a sigma by its place. The table is the
/// toolchain's, so a release of Unicode that adds such a character fails this test.
#[test]
fn two_characters_outside_ascii_lower_into_ascii_and_no_other() {
    for code in 0x80..=u32::from(char::MAX) {
        let Some(character) = char::from_u32(code) else {
            continue;
        };
        let lowers_into_ascii = character.to_lowercase().any(|lowered| lowered.is_ascii());
        assert_eq!(
            lowers_into_ascii,
            matches!(character, '\u{130}' | '\u{212A}'),
            "U+{code:04X}"
        );
        if !lowers_into_ascii {
            let lowered = format!("A{character}B{character}").to_lowercase();
            let ascii: String = lowered.chars().filter(char::is_ascii).collect();
            assert_eq!(ascii, "ab", "U+{code:04X}");
        }
    }
}

/// Texts and queries joined from pieces that meet the rule's edges, by a fixed sequence: letter cases, characters
/// whose lowering changes their bytes, their count or their place's reading, and the two that lower into ASCII.
#[test]
fn generated_texts_count_as_the_whole_lowering_counts_them() {
    const PIECES: [&str; 32] = [
        "needle", "Needle", "NEEDLE", "nee", "dle", "taxi", "TAX", "k", "K", "i", "I", "elvin",
        " ", " ", "-", "_", "42", "é", "É", "Σ", "σ", "ς", "\u{130}", "\u{212A}", "ı", "\u{307}",
        "ß", "ẞ", "ǅ", "\u{2014}", "\u{2019}", "😀",
    ];
    const QUERIES: [&str; 8] = [
        "needle",
        "taxi kelvin",
        "nee dle elvin",
        "éneedle needle",
        "éé taxi",
        "σς σσ ss",
        "42 k_i",
        "ǆǆ needle taxi kelvin 42",
    ];
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = |bound: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % bound as u64) as usize
    };
    let (mut outside_ascii, mut wide_terms_found) = (0, 0);
    for _ in 0..20_000 {
        let text: String = (0..next(12)).map(|_| PIECES[next(PIECES.len())]).collect();
        outside_ascii += usize::from(!text.is_ascii());
        let query = QUERIES[next(QUERIES.len())];
        counted(query, &text);
        let mut wide = query_terms(query);
        wide.retain(|term| !term.is_ascii());
        wide_terms_found += defined(&wide, &text);
    }
    assert!(
        outside_ascii > 10_000,
        "the sequence holds texts outside ASCII"
    );
    assert!(
        wide_terms_found > 100,
        "{wide_terms_found} terms outside ASCII are found"
    );
}
