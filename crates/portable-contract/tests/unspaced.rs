//! The terms of a query in Japanese or Chinese, which put no space between two words, by cases worked by hand, and
//! the two things the reading keeps for every query: one that holds no such letter is read as it was read while each
//! piece was one term, and no query loses a result that it had then.
//!
//! The pairs of the first test are those that the daemon's memory capture reads of the same texts
//! (`content_words_of_text_without_spaces_are_its_pairs_of_letters` in `crates/daemon/src/memory_capture.rs`), worked
//! by hand there; the runs of other letters differ where capture drops a short word that a query keeps.
//!
//! Wrong readings these tests reject, each planted by hand and run against them: one that keeps a question whole,
//! which finds no row; one that keeps the pairs of two hiragana, which `しま` and `ます` of any polite sentence share;
//! one that pairs across a letter of another script; one that drops a piece whose letters give no pair, so that `3月`
//! finds nothing; one that reads Korean by pairs; and one that takes a piece whole beside its pairs where each pair
//! was met before.

use portable_contract::{RankEntry, is_unspaced_letter, matched_terms, query_terms, rank};

/// What a query's terms were while each piece was one term: lowered, split on every character that is neither
/// alphanumeric nor `_`, a piece under two UTF-16 units and a repeat dropped.
fn pieces(query: &str) -> Vec<String> {
    let mut pieces: Vec<String> = Vec::new();
    for piece in query
        .to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
    {
        if piece.encode_utf16().count() >= 2 && !pieces.iter().any(|kept| kept == piece) {
            pieces.push(piece.to_owned());
        }
    }
    pieces
}

#[test]
fn a_stretch_of_japanese_or_chinese_letters_gives_its_pairs_and_ends_the_run_beside_it() {
    for (query, terms) in [
        (
            "テストは必ず桜サーバーで実行してください。",
            &[
                "テス", "スト", "トは", "は必", "必ず", "ず桜", "桜サ", "サー", "ーバ", "バー",
                "ーで", "で実", "実行", "行し",
            ][..],
        ),
        (
            "测试必须在樱花服务器上运行。",
            &[
                "测试", "试必", "必须", "须在", "在樱", "樱花", "花服", "服务", "务器", "器上",
                "上运", "运行",
            ],
        ),
        // The run of other letters ends at the stretch, and one such letter alone gives nothing.
        ("npmは使わない", &["npm", "は使", "使わ"]),
        ("mainにpushしてもよいですか", &["main", "push"]),
        ("DB接続", &["db", "接続"]),
        (
            "桜v2サーバーを使う",
            &["v2", "サー", "ーバ", "バー", "ーを", "を使", "使う"],
        ),
        ("テストをRUN", &["テス", "スト", "トを", "run"]),
        // A mark that repeats a letter is one, the long vowel mark is no hiragana, and the middle dot is no letter.
        ("人々", &["人々"]),
        ("学問のすゝめ", &["学問", "問の"]),
        ("らーめん", &["らー", "ーめ"]),
        (
            "サーバー・テスト",
            &["サー", "ーバ", "バー", "テス", "スト"],
        ),
        // One letter beyond the BMP is two UTF-16 units, and half-width kana are letters of the same text.
        ("𠮷野家", &["𠮷野", "野家"]),
        ("ﾃｽﾄ", &["ﾃｽ", "ｽﾄ"]),
        // A piece whose letters give no term stays whole.
        ("3月", &["3月"]),
        ("第2章", &["第2章"]),
        ("ありがとうございます", &["ありがとうございます"]),
        // A pair counts once, in the place it was first seen.
        ("テスト 実行 テスト", &["テス", "スト", "実行"]),
        // Korean and Thai are read as other text is.
        ("테스트를 실행", &["테스트를", "실행"]),
        ("ทดสอบบนระบบ", &["ทดสอบบนระบบ"]),
    ] {
        assert_eq!(query_terms(query), terms, "{query}");
    }
}

fn entry<'a>(text: &'a str, recency: u64, id: &'a str) -> RankEntry<'a> {
    RankEntry {
        text,
        recency,
        id: id.as_bytes(),
    }
}

#[test]
fn a_question_without_spaces_finds_the_row_it_asks_about() {
    let entries = [
        entry("テストは必ず桜サーバーで実行してください。", 1, "a"),
        entry("配布は毎週木曜日に行う。", 5, "b"),
        entry("鍵を必ず金庫に戻す。", 4, "c"),
        entry("Never deploy on Fridays.", 9, "d"),
        entry("テストも書く。", 7, "e"),
        entry("测试必须在樱花服务器上运行。", 8, "f"),
    ];
    // Of the question's eleven pairs the first row holds ten, all but `のサ`, and the fifth row two, `テス` and
    // `スト`; the fifth is the newer and stands behind. No other row holds one.
    let question = "テストはどのサーバーで実行しますか";
    assert_eq!(rank(question, 5, &entries), [0, 4]);
    // `に戻` alone of `鍵は`, `に戻` and `戻し`.
    assert_eq!(rank("鍵はどこに戻しますか", 5, &entries), [2]);
    // `测试`, `服务`, `务器`, `器上`, `上运` and `运行` of the question's twelve pairs.
    assert_eq!(rank("测试应该在哪台服务器上运行", 5, &entries), [5]);
    // Kept whole, none of the three finds a row: no row holds a whole question.
    for whole in [
        question,
        "鍵はどこに戻しますか",
        "测试应该在哪台服务器上运行",
    ] {
        for entry in &entries {
            assert_eq!(matched_terms(&[whole.to_owned()], entry.text), 0, "{whole}");
        }
    }
}

/// Every string of up to `most` letters of `alphabet`.
fn strings(alphabet: &[char], most: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut from = 0;
    for _ in 0..most {
        let upto = all.len();
        for at in from..upto {
            for &letter in alphabet {
                let mut longer = all[at].clone();
                longer.push(letter);
                all.push(longer);
            }
        }
        from = upto;
    }
    all
}

#[test]
fn a_query_is_read_as_before_without_such_a_letter_and_loses_no_result_with_one() {
    // Letters of four scripts, a digit, the underscore and two separators; 日, 本 and 语 are ideographs, あ and い
    // hiragana, ア katakana.
    let alphabet = [
        'a', 'B', 'é', '1', '_', ' ', '-', '日', '本', '语', 'あ', 'い', 'ア',
    ];
    let (mut plain, mut unspaced) = (0, 0);
    for query in strings(&alphabet, 5) {
        let (terms, before) = (query_terms(&query), pieces(&query));
        if !query.contains(is_unspaced_letter) {
            plain += 1;
            assert_eq!(terms, before, "{query:?}");
            continue;
        }
        unspaced += 1;
        assert_eq!(terms.is_empty(), before.is_empty(), "{query:?}");
        // A text that held a piece holds a term that stands inside the piece, so it is a result still.
        for piece in &before {
            assert!(
                terms.iter().any(|term| piece.contains(term.as_str())),
                "{piece:?} of {query:?} holds none of {terms:?}"
            );
        }
        // And no term stands across two pieces, or the count of a row could pass the count of its pieces' letters.
        for term in &terms {
            assert!(
                before.iter().any(|piece| piece.contains(term.as_str())),
                "{term:?} of {query:?} stands in none of {before:?}"
            );
            assert!(term.encode_utf16().count() >= 2, "{term:?} of {query:?}");
        }
    }
    // 7^0 to 7^5 strings hold none of the six letters; the count holds the generator to its alphabet.
    assert_eq!((plain, plain + unspaced), (19_608, 402_234));
}
