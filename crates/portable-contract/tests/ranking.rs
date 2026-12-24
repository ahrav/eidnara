//! The reference ranking, by cases worked by hand: each expected order is read off the entries, not computed.

use portable_contract::{Counted, RankEntry, ScannedRow, query_terms, rank, rank_counted};

fn entry<'a>(text: &'a str, recency: u64, id: &'a str) -> RankEntry<'a> {
    RankEntry {
        text,
        recency,
        id: id.as_bytes(),
    }
}

#[test]
fn more_matched_terms_outrank_a_newer_entry() {
    let entries = [
        entry("alpha only", 9, "a"),
        entry("Beta and ALPHA", 1, "b"),
        entry("alpha alpha alpha", 8, "c"),
    ];
    // A repeated term counts once, so "c" holds one term against two of "b".
    assert_eq!(rank("alpha beta", 5, &entries), [1, 0, 2]);
}

#[test]
fn equal_counts_order_by_recency_then_by_id_bytes() {
    let entries = [
        entry("alpha", 5, "x"),
        entry("alpha", 7, "y"),
        entry("alpha", 3, "a"),
        entry("alpha", 3, "Z"),
        entry("alpha", 3, "b"),
        entry("alpha", 3, "ab"),
    ];
    // "Z" is 0x5A and "a" is 0x61, so byte order puts "Z" first, where a locale order would not. "ab" comes
    // behind "a", which it begins with, and ahead of "b", though it is the longer.
    assert_eq!(rank("alpha", 6, &entries), [1, 0, 3, 2, 5, 4]);
}

#[test]
fn the_recency_ordinal_orders_in_all_its_64_bits() {
    let entries = [
        entry("alpha", 1 << 32, "a"),
        entry("alpha", 1, "b"),
        entry("alpha", u64::MAX - 1, "c"),
        entry("alpha", u64::MAX, "d"),
        entry("alpha", 1 << 53, "e"),
        entry("alpha", (1 << 53) + 1, "f"),
    ];
    // In 32 bits 2^32 reads as 0, behind 1. As a double, 2^64-1 and 2^64-2 are one number, and so are 2^53+1 and
    // 2^53; the ids would then put "c" ahead of "d" and "e" ahead of "f".
    assert_eq!(rank("alpha", 6, &entries), [3, 2, 5, 4, 0, 1]);
}

#[test]
fn entries_equal_in_all_three_keys_keep_their_input_order() {
    // Sixty entries of one text and one id, whose recency runs 0, 1, 2, 0, 1, 2 and so on. The result is every
    // third position from 2, then from 1, then from 0, each run ascending: written out from the rule, not ranked.
    // The count and the cycle carry the case: the standard library's unstable sort keeps the input order of 20
    // entries or fewer and of an input already in order, and disturbs this one.
    let entries: Vec<RankEntry<'_>> = (0..60).map(|n| entry("alpha", n % 3, "k")).collect();
    let expected: Vec<usize> = [2, 1, 0]
        .into_iter()
        .flat_map(|first| (first..60).step_by(3))
        .collect();
    assert_eq!(rank("alpha", 60, &entries), expected);
}

#[test]
fn the_limit_cuts_after_the_order() {
    let entries = [
        entry("alpha", 1, "a"),
        entry("alpha", 3, "b"),
        entry("alpha", 2, "c"),
    ];
    assert_eq!(rank("alpha", 2, &entries), [1, 2]);
    assert_eq!(rank("alpha", 1, &entries), [1]);
}

#[test]
fn an_entry_with_no_term_is_no_result() {
    let entries = [entry("gamma", 9, "a"), entry("alphabet", 1, "b")];
    // "alphabet" contains the term "alpha"; "gamma" contains no term.
    assert_eq!(rank("alpha delta", 5, &entries), [1]);
}

#[test]
fn a_query_with_no_term_gives_no_result() {
    let entries = [entry("a b c !! x", 1, "a")];
    for query in ["", "a b c", "!! -- ??", "x"] {
        assert!(query_terms(query).is_empty(), "{query:?} has no term");
        assert!(
            rank(query, 5, &entries).is_empty(),
            "{query:?} ranks nothing"
        );
    }
}

#[test]
fn equal_input_gives_equal_order() {
    let entries = [
        entry("alpha beta", 2, "m"),
        entry("beta", 2, "k"),
        entry("alpha", 2, "k"),
        entry("alpha beta", 2, "c"),
    ];
    // Two entries match both terms and two match one; the two of one term tie in all three keys and keep their
    // input order.
    let first = rank("alpha beta", 3, &entries);
    assert_eq!(first, [3, 0, 1]);
    assert_eq!(rank("alpha beta", 3, &entries), first);
}

#[test]
fn terms_are_lowered_split_and_kept_once_in_first_seen_order() {
    assert_eq!(
        query_terms("Foo foo BAR-baz_1, x FOO"),
        ["foo", "bar", "baz_1"]
    );
}

#[test]
fn a_term_is_at_least_two_utf16_units() {
    // U+2000B is one character of two UTF-16 units; "x" is one unit.
    assert_eq!(query_terms("\u{2000B} x"), ["\u{2000B}"]);
    // "é" is two UTF-8 bytes and "中" three, each one UTF-16 unit.
    assert!(query_terms("é 中").is_empty());
}

#[test]
fn lowering_follows_the_full_unicode_rules_as_javascript_does() {
    // A capital sigma at the end of a word lowers to the final sigma U+03C2, as ECMAScript's `toLowerCase` does.
    assert_eq!(query_terms("ΟΔΟΣ"), ["οδο\u{3c2}"]);
    assert_eq!(rank("ΟΔΟΣ", 5, &[entry("μια οδο\u{3c2}", 1, "a")]), [0]);
    // A row is lowered whole too: its capital sigma at a word's end lowers to the final sigma, and before a letter
    // to the medial one, which the term does not hold.
    let entries = [entry("ΟΔΟΣΑ", 2, "a"), entry("ΟΔΟΣ", 1, "b")];
    assert_eq!(rank("οδο\u{3c2}", 5, &entries), [1]);
    // U+0130 lowers to `i` and U+0307, a mark that is not alphanumeric, so the dot splits the term off.
    assert_eq!(query_terms("\u{130}STANBUL"), ["stanbul"]);
}

#[test]
fn a_letter_with_a_diacritic_matches_in_both_cases() {
    let entries = [entry("une école", 1, "a"), entry("UNE ÉCOLE", 2, "b")];
    assert_eq!(query_terms("ÉCOLE"), ["école"]);
    assert_eq!(rank("ÉCOLE", 5, &entries), [1, 0]);
    assert_eq!(rank("école", 5, &entries), [1, 0]);
}

#[test]
fn a_term_of_a_script_with_no_case_matches() {
    let entries = [entry("אמר שלום לכולם", 1, "a"), entry("אמר", 2, "b")];
    assert_eq!(query_terms("שלום"), ["שלום"]);
    assert_eq!(rank("שלום", 5, &entries), [0]);
}

#[test]
fn a_term_with_an_underscore_and_a_digit_stays_whole() {
    let entries = [
        entry("set max_retry2 to 5", 1, "a"),
        entry("max retry2", 2, "b"),
    ];
    assert_eq!(query_terms("max_retry2"), ["max_retry2"]);
    assert_eq!(rank("max_retry2", 5, &entries), [0]);
}

#[test]
fn vowel_signs_keep_a_word_whole_and_a_virama_splits_it() {
    // किताब is KA, VOWEL SIGN I, TA, VOWEL SIGN AA, BA: the vowel signs are Alphabetic, so the word stays whole,
    // where a split on letters and numbers would leave three pieces of one unit each and no term.
    assert_eq!(query_terms("किताब"), ["किताब"]);
    // नमस्ते is NA, MA, SA, VIRAMA, TA, VOWEL SIGN E: the virama is not Alphabetic and splits the word.
    assert_eq!(query_terms("नमस्ते"), ["नमस", "ते"]);
    // A combining acute accent splits a word too.
    assert_eq!(query_terms("cafe\u{301}s"), ["cafe"]);
}

#[test]
fn an_entry_s_place_depends_on_that_entry_alone() {
    // A weight by how rare a term is among the entries would put "d" first: only "d" holds "gamma".
    let entries = [
        entry("alpha beta", 1, "a"),
        entry("alpha beta", 1, "b"),
        entry("alpha beta", 1, "c"),
        entry("gamma", 9, "d"),
    ];
    assert_eq!(rank("alpha beta gamma", 5, &entries), [0, 1, 2, 3]);
    let reversed = [entries[3], entries[2], entries[1], entries[0]];
    assert_eq!(rank("alpha beta gamma", 5, &reversed), [3, 2, 1, 0]);
}

#[test]
fn counted_entries_rank_alike_and_a_count_of_zero_is_no_result() {
    let counted = |matched, recency, id: &'static str| Counted {
        matched,
        recency,
        id: id.as_bytes(),
    };
    // Two terms first, then the newer of the two entries with one term; "none" holds no term and is no result.
    let entries = [
        counted(1, 5, "old"),
        counted(0, 9, "none"),
        counted(2, 1, "both"),
        counted(1, 7, "new"),
    ];
    assert_eq!(rank_counted(5, &entries), [2, 3, 0]);
    assert_eq!(rank_counted(1, &entries), [2]);
}

/// A scan counts a row at each bound of the contract, and none one step outside a clause, with every other clause held.
#[test]
fn a_scan_counts_a_row_within_every_clause_and_none_outside_one() {
    let (kind, longer_kind) = ("é".repeat(2_048), format!("{}k", "é".repeat(2_048)));
    let (lineage, longer_lineage) = ("é".repeat(2_048), format!("{}l", "é".repeat(2_048)));
    let row = ScannedRow {
        visibility: "visible",
        labeled: false,
        sensitivity: "normal",
        source_revision: 9_007_199_254_740_991,
        source_kind: &kind,
        source_id: &lineage,
        longest_text: 524_288,
    };
    let labeled = ScannedRow {
        visibility: "labeled",
        labeled: true,
        ..row
    };
    let sensitive = ScannedRow {
        sensitivity: "sensitive",
        source_revision: 0,
        ..row
    };
    for counted in [row, labeled, sensitive] {
        assert!(
            counted.counts(),
            "{} {}",
            counted.visibility,
            counted.sensitivity
        );
    }
    for (outside, uncounted) in [
        (
            "visible with the flag",
            ScannedRow {
                labeled: true,
                ..row
            },
        ),
        (
            "labeled without the flag",
            ScannedRow {
                labeled: false,
                ..labeled
            },
        ),
        (
            "hidden",
            ScannedRow {
                visibility: "hidden",
                ..row
            },
        ),
        (
            "a mark no surface gives",
            ScannedRow {
                visibility: "",
                ..row
            },
        ),
        (
            "secret",
            ScannedRow {
                sensitivity: "secret",
                ..row
            },
        ),
        (
            "a revision below 0",
            ScannedRow {
                source_revision: -1,
                ..row
            },
        ),
        (
            "a revision of 2^53",
            ScannedRow {
                source_revision: 9_007_199_254_740_992,
                ..row
            },
        ),
        (
            "a longer source kind",
            ScannedRow {
                source_kind: &longer_kind,
                ..row
            },
        ),
        (
            "a longer lineage",
            ScannedRow {
                source_id: &longer_lineage,
                ..row
            },
        ),
        (
            "a longer text",
            ScannedRow {
                longest_text: 524_289,
                ..row
            },
        ),
    ] {
        assert!(!uncounted.counts(), "{outside}");
    }
}
