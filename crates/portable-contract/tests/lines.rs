//! The text of an answer line: the decoder takes a line only where it is JSON on one line, reads a string as
//! JSON defines it, and reads a text of any length alike. serde_json gives the expected reading of each text.

use portable_contract::{
    Answer, BindAnswer, FindAnswer, ReadAnswer, ReadBody, ReadOutcome, decode_answer,
};
use serde::de::IgnoredAny;
use serde_json::Value;

/// One answer of each type with every member, and beside them members no shape defines that hold each kind of
/// value: numbers with a sign, a fraction and an exponent, the three names, escapes, lists and objects.
const BIND: &str = r#"{"request_id":"b-1","version":1,"handle":"h\u00e9","capabilities":[{"source":"memory","operations":["find","read"],"candidates":true,"later":-0.5e+3}],"scope":{"workspace":"ws","principal":"p"},"later":[true,false,null,{"a":[]},"\ud83d\ude00\n"]}"#;
const FIND: &str = r#"{"request_id":"r-1","results":[{"source":"memory","key":"a key of more than sixty-four bytes, so that a read of it takes every step of the reader","revision":10,"label":"inferred"}],"sources":[{"source":"memory","outcome":"partial","gap":"deadline","freshness":"current"}],"took":1E2}"#;
const READ: &str = r#"{"request_id":"r-1","outcome":"content","revision":7,"content":{"category":"c","summary":"s \"quoted\"","rationale":"r\\"},"provenance":{"source_kind":"k","lineage":"l","label":"outdated","scope":"workspace"},"later":{"x":0,"y":[1,2]}}"#;

fn decoded<T: Answer>(line: &[u8]) -> Option<T> {
    decode_answer(line)
}

/// Whether `line`, given with or without its line feed, is one JSON value with no line feed in it.
fn json_on_one_line(line: &[u8]) -> bool {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    !line.contains(&b'\n') && serde_json::from_slice::<IgnoredAny>(line).is_ok()
}

/// Checks `line`, an edit of `original`, as `T`: it decodes only where it is JSON on one line, and where it is
/// and still holds the JSON value of `original` it decodes to the same answer.
fn check_edit<T: Answer + PartialEq + std::fmt::Debug>(original: &str, line: &[u8]) {
    let answer = decoded::<T>(line);
    let shown = String::from_utf8_lossy(line);
    if !json_on_one_line(line) {
        assert_eq!(answer, None, "{shown:?} is no JSON on one line");
    } else if serde_json::from_slice::<Value>(line).ok() == serde_json::from_str(original).ok() {
        assert_eq!(answer, decoded::<T>(original.as_bytes()), "{shown:?}");
    }
}

#[test]
fn a_line_with_one_byte_changed_decodes_only_where_it_is_still_json_on_one_line() {
    // White space of each kind, the bytes JSON gives a meaning, and bytes no JSON text holds outside a string.
    let bytes = b" \t\r\n\"\\,:{}[]01-+.eEux\x01\x1f\x7f\xc3";
    for original in [BIND, FIND, READ] {
        assert!(decoded::<BindAnswer>(BIND.as_bytes()).is_some());
        assert!(decoded::<FindAnswer>(FIND.as_bytes()).is_some());
        assert!(decoded::<ReadAnswer>(READ.as_bytes()).is_some());
        for at in 0..=original.len() {
            let (ahead, behind) = original.as_bytes().split_at(at);
            let mut edits = vec![[ahead, behind.get(1..).unwrap_or_default()].concat()];
            for byte in bytes {
                edits.push([ahead, &[*byte], behind].concat());
                edits.push([ahead, &[*byte], behind.get(1..).unwrap_or_default()].concat());
            }
            for line in edits {
                check_edit::<BindAnswer>(original, &line);
                check_edit::<FindAnswer>(original, &line);
                check_edit::<ReadAnswer>(original, &line);
            }
        }
    }
}

/// The key of a `changed` answer whose `key` stands on the line as `text`, between its quotes.
fn key(text: &str) -> Option<String> {
    let line = format!(r#"{{"request_id":"r-1","outcome":"changed","key":"{text}","revision":1}}"#);
    match decoded::<ReadAnswer>(line.as_bytes())?.body {
        ReadBody::Answered(ReadOutcome::Changed { key, .. }) => Some(key),
        body => panic!("{line} decodes as {body:?}"),
    }
}

#[test]
fn a_string_reads_as_json_reads_it_and_an_unread_one_is_weighed_by_its_form_alone() {
    let texts = [
        "",
        "plain",
        r#"\"\\\/\b\f\n\r\t"#,
        r"\u0041\u00e9\u20ac\u0000",
        r"\ud83d\ude00",
        r"\uD83D\uDE00",
        r"\udbff\udfff",
        "\u{e9}\u{20ac}\u{1f600}\u{7f}",
        // A surrogate with no partner, in each place one can stand.
        r"\ud800",
        r"\udc00",
        r"\ud800x",
        r"\ud800\n",
        r"\ud800\u0041",
        r"\ud800\ud800",
        r"\udc00\ud800",
        r"\ud83d \ude00",
        // No escape, and no text of a string.
        r"\x",
        r"\u12",
        r"\u12g4",
        r"\u+123",
        r"\",
        "tab\there",
        "\u{1}",
        "\u{1f}",
    ];
    for text in texts {
        let quoted = format!("\"{text}\"");
        assert_eq!(
            key(text),
            serde_json::from_str::<String>(&quoted).ok(),
            "{quoted}"
        );
        let unread = format!(r#"{{"request_id":"r-1","outcome":"missing","later":{quoted}}}"#);
        assert_eq!(
            decoded::<ReadAnswer>(unread.as_bytes()).is_some(),
            serde_json::from_str::<IgnoredAny>(&quoted).is_ok(),
            "{unread}"
        );
    }
}

#[test]
fn a_number_is_a_revision_where_json_reads_it_as_a_whole_number_of_64_bits() {
    let numbers = [
        "0",
        "7",
        "18446744073709551615",
        "18446744073709551616",
        "99999999999999999999999999",
        "-0",
        "-1",
        "1.0",
        "1e0",
        "1E2",
        "0.5",
        "10e-1",
    ];
    for number in numbers {
        let line =
            format!(r#"{{"request_id":"r-1","outcome":"changed","key":"k","revision":{number}}}"#);
        let revision = decoded::<ReadAnswer>(line.as_bytes()).map(|answer| match answer.body {
            ReadBody::Answered(ReadOutcome::Changed { revision, .. }) => revision,
            body => panic!("{line} decodes as {body:?}"),
        });
        assert_eq!(revision, serde_json::from_str::<u64>(number).ok(), "{line}");
    }
}

#[test]
fn an_escaped_spelling_of_a_member_s_name_is_that_name() {
    let plain = r#"{"request_id":"r-1","outcome":"changed","key":"k","revision":1}"#;
    let changed = decoded::<ReadAnswer>(plain.as_bytes());
    assert!(changed.is_some());
    let spelled = plain
        .replace(r#""key""#, r#""k\u0065y""#)
        .replace(r#""outcome""#, r#""\u006futcom\u0065""#);
    assert_eq!(
        decoded::<ReadAnswer>(spelled.as_bytes()),
        changed,
        "{spelled}"
    );
    // The two spellings are one member, which a line holds once.
    let twice = plain.replace(r#""revision":1"#, r#""revision":1,"k\u0065y":"k""#);
    assert_eq!(decoded::<ReadAnswer>(twice.as_bytes()), None, "{twice}");
    // A name that an escape makes longer than a defined one, and one as long as a defined one, are no member
    // the answer reads.
    let others = plain.replace(
        r#""revision":1"#,
        r#""revision":1,"key\u0030":2,"k\u0065z":3"#,
    );
    assert_eq!(
        decoded::<ReadAnswer>(others.as_bytes()),
        changed,
        "{others}"
    );
}

#[test]
fn a_text_reads_alike_at_every_length() {
    // The reader passes a text by steps of 8 and of 64 bytes; each length puts the text's end, an escape and a
    // byte no string holds at another place of a step.
    for length in 0..200 {
        let plain = "x".repeat(length);
        assert_eq!(key(&plain), Some(plain.clone()), "{length}");
        let (tail, wide) = ("y".repeat(length), "\u{e9}".repeat(length));
        assert_eq!(
            key(&format!(r"{plain}\n{tail}\u00e9{wide}")),
            Some(format!("{plain}\n{tail}\u{e9}{wide}")),
            "{length}"
        );
        assert_eq!(
            key(&format!(r#"{plain}\"{tail}"#)),
            Some(format!("{plain}\"{tail}"))
        );
        assert_eq!(key(&format!("{plain}\u{1}{tail}")), None, "{length}");
        assert_eq!(key(&format!("{plain}\"{tail}")), None, "{length}");
        let unread = format!(
            r#"{{"request_id":"r-1","outcome":"changed","later":"{plain}\"{tail}","key":"k","revision":1}}"#
        );
        let answer = decoded::<ReadAnswer>(unread.as_bytes()).map(|answer| answer.body);
        let changed = ReadOutcome::Changed {
            key: "k".to_owned(),
            revision: 1,
        };
        assert_eq!(answer, Some(ReadBody::Answered(changed)), "{length}");
    }
}
