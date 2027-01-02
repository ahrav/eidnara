//! The pieces of a record: cases worked by hand, and what holds of every record and every size.

use std::num::NonZeroU64;

use portable_contract::ReadOutcome;
use serde_json::{Value, json};

/// The three texts of the piece of a record of `texts` from `from`, the place of the next and the length.
fn piece(texts: [&str; 3], from: u64, most: usize) -> ([String; 3], Option<u64>, u64) {
    let [category, summary, rationale] = texts;
    let whole = json!({"outcome": "content", "revision": 4,
        "content": {"category": category, "summary": summary, "rationale": rationale},
        "provenance": {"source_kind": "k", "lineage": "l", "scope": "workspace"}});
    let whole: ReadOutcome = serde_json::from_value(whole).expect("a content");
    #[rustfmt::skip]
    let ReadOutcome::Piece { revision: 4, piece, next, length, .. } = whole.from_place(Some(from), most) else {
        panic!("no piece");
    };
    let texts = [piece.category, piece.summary, piece.rationale];
    (texts, next.map(NonZeroU64::get), length)
}

/// A cut that loses a byte, splits a character, counts characters, leaves escapes out of the size, gives no character where
/// the first is over the size, or puts a text's bytes into its neighbour fails.
#[test]
fn a_piece_is_cut_by_the_places_and_the_size_as_worked_by_hand() {
    // Places: A 0, B 1; é 2 to 3, c 4, " 5; d 6, 漢 7 to 9. Ten bytes in all.
    let texts = ["AB", "éc\"", "d漢"];
    for (from, most, expected, next) in [
        (0, 100, ["AB", "éc\"", "d漢"], None),
        (0, 1, ["A", "", ""], Some(1)),
        (0, 4, ["AB", "é", ""], Some(4)),
        (4, 2, ["", "c", ""], Some(5)),
        (4, 3, ["", "c\"", ""], Some(6)),
        (6, 4, ["", "", "d漢"], None),
        (6, 3, ["", "", "d"], Some(7)),
        // One character is given though it is over the size, and a place inside one is the place of its first byte.
        (7, 1, ["", "", "漢"], None),
        (3, 2, ["", "é", ""], Some(4)),
        (10, 100, ["", "", ""], None),
        (u64::MAX, 100, ["", "", ""], None),
    ] {
        let expected = (expected.map(str::to_owned), next, 10);
        assert_eq!(piece(texts, from, most), expected, "{from}, {most}");
    }
}

/// From 0 to the last `next`, for every size: joined, each text is the record's own, and a piece's texts take no more than
/// the size on the line, as the JSON encoder writes them, unless it is one character.
#[test]
fn the_pieces_of_a_record_are_its_three_texts() {
    let all: String = ('\0'..='\u{7f}').chain("éß漢🦀\u{2028}".chars()).collect();
    for texts in [["DECISION", &all, "why"], ["", "", &all], ["", "", ""]] {
        for most in 1..40 {
            let (mut joined, mut from) = (["", "", ""].map(str::to_owned), 0);
            loop {
                let (piece, next, length) = piece(texts, from, most);
                assert_eq!(length, texts.concat().len() as u64);
                let on_the_line = |text: &String| Value::from(text.as_str()).to_string().len() - 2;
                let bytes: usize = piece.iter().map(on_the_line).sum();
                let is_one = piece.concat().chars().count() == 1;
                assert!(bytes <= most || is_one, "{bytes} of {most} at {from}");
                for (text, more) in joined.iter_mut().zip(&piece) {
                    *text += more;
                }
                let Some(next) = next else { break };
                assert!(next > from, "no step from {from}");
                from = next;
            }
            assert_eq!(joined, texts, "pieces of {most}");
        }
    }
}
