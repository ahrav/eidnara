//! Outside seat h521 (use, ergonomics; the source's statement O4.1). No ticket's test: it holds the sentence that the
//! seat's prototype adds to the contract document, on which words of a query the build searches, to the reference
//! function. The sentence answers the seat's finding "a query of words of one character finds nothing".

use portable_contract::query_terms;

/// The document says that a word of one UTF-16 code unit is no term, and lists four such words. The function takes
/// no term from each of them or from all four together, takes a word of two units, whether two characters or one
/// outside the Basic Multilingual Plane, and drops the short word beside a longer one. A function that kept a word
/// of one unit, or a document that listed a word the function keeps, fails here.
#[test]
fn the_document_says_that_a_word_of_one_utf_16_unit_is_no_term() {
    let document = include_str!("../../../docs/portable-contract.md");
    let joined = document.split_whitespace().collect::<Vec<_>>().join(" ");
    let (_, behind) = joined
        .split_once("that holds two UTF-16 code units or more: a word of one such unit, as ")
        .expect("the sentence stands");
    let (listed, _) = behind
        .split_once(", is no term, and a query of such words alone holds no term")
        .expect("the sentence ends its list");
    let words: Vec<&str> = listed.split('`').skip(1).step_by(2).collect();
    assert_eq!(words, ["c", "5", "é", "水"]);
    for word in &words {
        assert_eq!(word.encode_utf16().count(), 1, "{word}");
        assert_eq!(query_terms(word), [""; 0], "{word}");
    }
    assert_eq!(query_terms(&words.join(" ")), [""; 0]);
    assert_eq!(query_terms("go A4 日本 𠀀"), ["go", "a4", "日本", "𠀀"]);
    assert_eq!("𠀀".encode_utf16().count(), 2);
    assert_eq!(query_terms("vitamin c"), ["vitamin"]);
}
