//! The expected values are worked by hand from the rule `1 + floor(log2(rows / holders))`.

use super::{Counts, hold, weight};

fn terms(words: &[&str]) -> Vec<String> {
    words.iter().map(|&word| word.to_owned()).collect()
}

/// The terms `hold` marks for `text`, in words that every bit was set in before: `hold` leaves no stale mark.
fn held(terms: &[String], text: &str) -> Vec<u64> {
    let mut held = vec![u64::MAX; terms.len().div_ceil(64)];
    hold(terms, text, &mut held);
    held
}

#[test]
fn a_row_holds_the_terms_its_lowered_text_contains() {
    let query = terms(&["ab", "cd", "ef"]);
    // "xAB-EF" lowers to "xab-ef": it contains the first and the third term, bits 0 and 2.
    assert_eq!(held(&query, "xAB-EF"), [0b101]);
    assert_eq!(held(&query, "none"), [0]);
    assert_eq!(held(&[], "any"), [0u64; 0]);
}

#[test]
fn the_sixty_fifth_term_stands_in_the_second_word() {
    let mut query: Vec<String> = (0..64).map(|number| format!("q{number:02}")).collect();
    query.push("zz".to_owned());
    assert_eq!(held(&query, "ZZ"), [0, 1]);
    assert_eq!(held(&query, "q63 zz"), [1 << 63, 1]);
}

/// Ten rows; row `r` holds term `t` where `r` is below the term's count of holders: 10, 6, 5, 3, 2, 1 and 0.
fn ten_rows() -> Counts {
    let holders = [10u64, 6, 5, 3, 2, 1, 0];
    let mut counts = Counts::of(holders.len());
    for row in 0..10 {
        let bits = (0..holders.len())
            .filter(|&term| row < holders[term])
            .fold(0u64, |bits, term| bits | 1 << term);
        counts.count(&[bits]);
    }
    counts
}

#[test]
fn a_term_weighs_one_more_than_the_doublings_of_its_holders_within_the_rows() {
    // 10/10 = 1 and 10/6 = 1: no doubling, weight 1. 10/5 = 2 and 10/3 = 3: one doubling, weight 2.
    // 10/2 = 5: two doublings, weight 3. 10/1 = 10: three doublings, weight 4. No holder: no weight.
    assert_eq!(ten_rows().weights(), [1, 1, 2, 2, 3, 4, 0]);
}

#[test]
fn a_term_one_row_of_131072_holds_weighs_18() {
    let mut counts = Counts::of(2);
    counts.count(&[0b11]);
    for _ in 1..131_072 {
        counts.count(&[0b10]);
    }
    // 131,072 = 2^17 rows over one holder: seventeen doublings. Every row holds the second term.
    assert_eq!(counts.weights(), [18, 1]);
}

#[test]
fn a_row_weighs_the_sum_of_the_terms_it_holds() {
    let weights = ten_rows().weights();
    // Terms 0, 2 and 5 weigh 1, 2 and 4.
    assert_eq!(weight(&weights, &[0b10_0101]), 7);
    assert_eq!(weight(&weights, &[0]), 0);
    // A rare term alone outweighs the two terms that most rows hold: 4 against 1 + 1.
    assert!(weight(&weights, &[0b10_0000]) > weight(&weights, &[0b11]));
}

/// Over every store of three rows and three terms: a row that holds a term weighs at least 1, which keeps a row
/// that holds no term behind it, and a row that holds every term another holds weighs no less than it.
#[test]
fn a_held_term_weighs_and_a_superset_weighs_no_less() {
    for store in 0u64..512 {
        let rows = [store & 7, store >> 3 & 7, store >> 6 & 7];
        let mut counts = Counts::of(3);
        for row in rows {
            counts.count(&[row]);
        }
        let weights = counts.weights();
        for row in rows {
            assert_eq!(weight(&weights, &[row]) >= 1, row != 0, "store {store:o}");
            for other in rows.into_iter().filter(|other| other & row == row) {
                assert!(
                    weight(&weights, &[other]) >= weight(&weights, &[row]),
                    "store {store:o}"
                );
            }
        }
    }
}
