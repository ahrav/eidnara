//! The text of an answer line: the decoder takes a line only where it is JSON on one line, reads a string as
//! JSON defines it, and reads a text of any length alike. serde_json gives the expected reading of each text.

use portable_contract::{
    Answer, BindAnswer, BindBody, CaptureAnswer, EndAnswer, FindAnswer, ReachAnswer, ReadAnswer,
    ReadBody, ReadOutcome, WriteAnswer, decode_answer,
};
use serde::de::IgnoredAny;
use serde_json::Value;

/// One answer of each type with every member, and beside them members no shape defines that hold each kind of
/// value: numbers with a sign, a fraction and an exponent, the three names, escapes, lists and objects.
const BIND: &str = r#"{"request_id":"b-1","version":2,"handle":"h\u00e9","capabilities":[{"source":"memory","operations":["find","read"],"candidates":true,"retention":"transient","later":-0.5e+3}],"unsupported":[{"operation":"capture","reason":"needs_inference","later":1}],"scope":{"workspace":"ws","principal":"p"},"later":[true,false,null,{"a":[]},"\ud83d\ude00\n"]}"#;
const FIND: &str = r#"{"request_id":"r-1","results":[{"source":"memory","key":"a key of more than sixty-four bytes, so that a read of it takes every step of the reader","revision":10,"label":"inferred","provenance":{"scope":"principal","author":"a","applies_to":"b"}}],"sources":[{"source":"memory","outcome":"partial","gap":"deadline","freshness":"current"}],"took":1E2}"#;
const READ: &str = r#"{"request_id":"r-1","outcome":"content","revision":7,"content":{"category":"c","summary":"s \"quoted\"","rationale":"r\\"},"provenance":{"source_kind":"k","lineage":"l","label":"outdated","scope":"principal","author":"a","applies_to":"b"},"later":{"x":0,"y":[1,2]}}"#;
const REACH: &str = r#"{"request_id":"h-1","outcome":"reached","later":[-1,"\u00e9"]}"#;
const END: &str = r#"{"request_id":"h-2","outcome":"ended","later":{"x":"\u00e9"}}"#;
const WRITE: &str =
    r#"{"request_id":"w-1","outcome":"written","key":"k\u00e9","revision":7,"later":[null]}"#;
const CAPTURE: &str = r#"{"request_id":"c-1","outcome":"work","work_id":"w\u00e9","system":"s","prompt":"p\n","max_output_tokens":7,"lease_ms":80,"later":"\u00e9"}"#;

fn decoded<T: Answer>(line: &[u8]) -> Option<T> {
    decode_answer(line)
}

/// Whether `line`, given with or without its line feed, is one JSON value in UTF-8 with no line feed in it.
fn json_on_one_line(line: &[u8]) -> bool {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    let json = std::str::from_utf8(line)
        .is_ok_and(|line| serde_json::from_str::<IgnoredAny>(line).is_ok());
    json && !line.contains(&b'\n')
}

/// The JSON value of `line` without the members of the seed lines that no answer shape defines, at any depth.
fn defined(line: &[u8]) -> Option<Value> {
    fn strip(value: &mut Value) {
        match value {
            Value::Object(members) => {
                members.retain(|name, _| name != "later" && name != "took");
                members.values_mut().for_each(strip);
            }
            Value::Array(entries) => entries.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut value = serde_json::from_slice(line).ok()?;
    strip(&mut value);
    Some(value)
}

/// Checks `line`, an edit of `original`, as `T`: it decodes only where it is JSON on one line, and it decodes to
/// the answer of `original` where it is and its JSON value differs from that of `original` at most in members no
/// shape defines.
fn check_edit<T: Answer + PartialEq + std::fmt::Debug>(original: &str, line: &[u8]) {
    let answer = decoded::<T>(line);
    let shown = String::from_utf8_lossy(line);
    if !json_on_one_line(line) {
        assert_eq!(answer, None, "{shown:?} is no JSON on one line");
    } else if defined(line) == defined(original.as_bytes()) {
        assert_eq!(answer, decoded::<T>(original.as_bytes()), "{shown:?}");
    }
}

#[test]
fn a_line_with_one_byte_changed_decodes_only_where_it_is_still_json_on_one_line() {
    // White space of each kind, the bytes JSON gives a meaning, and bytes no JSON text holds outside a string.
    let bytes = b" \t\r\n\"\\,:{}[]01-+.eEux\x01\x1f\x7f\xc3";
    for original in [BIND, FIND, READ, REACH, END, WRITE, CAPTURE] {
        assert!(decoded::<BindAnswer>(BIND.as_bytes()).is_some());
        assert!(decoded::<FindAnswer>(FIND.as_bytes()).is_some());
        assert!(decoded::<ReadAnswer>(READ.as_bytes()).is_some());
        assert!(decoded::<ReachAnswer>(REACH.as_bytes()).is_some());
        assert!(decoded::<EndAnswer>(END.as_bytes()).is_some());
        assert!(decoded::<WriteAnswer>(WRITE.as_bytes()).is_some());
        assert!(decoded::<CaptureAnswer>(CAPTURE.as_bytes()).is_some());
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
                check_edit::<ReachAnswer>(original, &line);
                check_edit::<EndAnswer>(original, &line);
                check_edit::<WriteAnswer>(original, &line);
                check_edit::<CaptureAnswer>(original, &line);
            }
        }
    }
}

/// The summary of a `content` answer, which may be empty and longer than any text here, where it stands on the line
/// as `text`, between its quotes.
fn summary(text: &str) -> Option<String> {
    let line = format!(
        r#"{{"request_id":"r-1","outcome":"content","revision":1,"content":{{"category":"c","summary":"{text}","rationale":"r"}},"provenance":{{"source_kind":"k","lineage":"l","scope":"workspace"}}}}"#
    );
    match decoded::<ReadAnswer>(line.as_bytes())?.body {
        ReadBody::Answered(ReadOutcome::Content { content, .. }) => Some(content.summary),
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
        // Each hex digit of the upper case, and the first of the pairs: a reader that refuses `A`, `B`, `C` or `F`
        // of the upper case, or a pair at its lowest leading or trailing surrogate, reads every other text here
        // as JSON does.
        r"\uABCD\u00EF",
        r"\ud800\udc00",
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
            summary(text),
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
fn a_number_is_a_revision_or_a_version_where_json_reads_it_as_a_whole_number_within_their_bounds() {
    let numbers = [
        "0",
        "7",
        "4294967295",
        "4294967296",
        "9007199254740991",
        "9007199254740992",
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
        let whole = serde_json::from_str::<u64>(number).ok();
        assert_eq!(revision, whole.filter(|whole| *whole < 1 << 53), "{line}");
        let line = format!(
            r#"{{"request_id":"b-1","version":{number},"handle":"h","capabilities":[],"scope":{{"workspace":"ws","principal":"p"}}}}"#
        );
        let version = decoded::<BindAnswer>(line.as_bytes()).map(|answer| match answer.body {
            BindBody::Bound { version, .. } => version,
            body => panic!("{line} decodes as {body:?}"),
        });
        assert_eq!(version, serde_json::from_str::<u32>(number).ok(), "{line}");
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
    // A name that an escape makes longer than a defined one, one as long as a defined one, and the empty name
    // are no member the answer reads.
    let others = plain.replace(
        r#""revision":1"#,
        r#""revision":1,"key\u0030":2,"k\u0065z":3,"":4"#,
    );
    assert_eq!(
        decoded::<ReadAnswer>(others.as_bytes()),
        changed,
        "{others}"
    );
}

#[test]
fn an_escaped_spelling_of_a_report_s_outcome_is_that_outcome() {
    // A decoder that compares the outcome's bytes on the line reads the escaped spelling as a word it does not
    // know, and so reads a complete report as unavailable.
    let plain = r#"{"request_id":"r-1","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}"#;
    let complete = decoded::<FindAnswer>(plain.as_bytes());
    assert!(complete.is_some());
    let spelled = plain.replace(r#""complete""#, r#""comp\u006cete""#);
    assert_eq!(
        decoded::<FindAnswer>(spelled.as_bytes()),
        complete,
        "{spelled}"
    );
}

#[test]
fn a_text_reads_alike_at_every_length() {
    // The reader passes a text by steps of 8 and of 64 bytes; each length puts the text's end, an escape and a
    // byte no string holds at another place of a step.
    for length in 0..200 {
        let plain = "x".repeat(length);
        assert_eq!(summary(&plain), Some(plain.clone()), "{length}");
        let (tail, wide) = ("y".repeat(length), "\u{e9}".repeat(length));
        assert_eq!(
            summary(&format!(r"{plain}\n{tail}\u00e9{wide}")),
            Some(format!("{plain}\n{tail}\u{e9}{wide}")),
            "{length}"
        );
        assert_eq!(
            summary(&format!(r#"{plain}\"{tail}"#)),
            Some(format!("{plain}\"{tail}"))
        );
        assert_eq!(summary(&format!("{plain}\u{1}{tail}")), None, "{length}");
        assert_eq!(summary(&format!("{plain}\u{1f}{tail}")), None, "{length}");
        assert_eq!(summary(&format!("{plain}\"{tail}")), None, "{length}");
        // The byte above the control characters is a text's own.
        assert_eq!(
            summary(&format!("{plain} {tail}")),
            Some(format!("{plain} {tail}"))
        );
        // The same where the string ends the line, so that its last bytes are the line's last but two.
        let last = |text: &str| {
            let line = format!(
                r#"{{"request_id":"r-1","outcome":"changed","revision":1,"key":"{text}"}}"#
            );
            decoded::<ReadAnswer>(line.as_bytes()).map(|answer| answer.body)
        };
        let changed = |key: String| {
            Some(ReadBody::Answered(ReadOutcome::Changed {
                key,
                revision: 1,
            }))
        };
        assert_eq!(last(&format!("{plain}\u{1f}")), None, "{length}");
        assert_eq!(last(&format!("{plain}x\u{1}x")), None, "{length}");
        assert_eq!(
            last(&format!(r#"{plain}x\""#)),
            changed(format!("{plain}x\"")),
            "{length}"
        );
        assert_eq!(
            last(&format!("{plain}x ")),
            changed(format!("{plain}x ")),
            "{length}"
        );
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

#[test]
fn a_value_passed_over_closes_each_list_and_object_it_opens_at_any_depth() {
    // 150 lists and objects open in one value, their kinds in a pattern of period 21, so that the record of
    // each 64 of them differs from the next one's and holds both kinds.
    let kinds: Vec<bool> = (0..150)
        .map(|level| level % 3 == 0 || level % 7 == 0)
        .collect();
    let open = |object: &bool| if *object { r#"{"a":"# } else { "[" };
    let close = |object: &bool| if *object { "}" } else { "]" };
    let (open, close): (String, String) = (
        kinds.iter().map(open).collect(),
        kinds.iter().rev().map(close).collect(),
    );
    let line = |close: &str| {
        format!(
            r#"{{"request_id":"r-1","outcome":"changed","later":{open}0{close},"key":"k","revision":1}}"#
        )
    };
    let changed = decoded::<ReadAnswer>(
        br#"{"request_id":"r-1","outcome":"changed","key":"k","revision":1}"#,
    );
    assert!(changed.is_some());
    assert_eq!(decoded::<ReadAnswer>(line(&close).as_bytes()), changed);
    // Any one closing byte swapped for the other kind's makes the line no JSON.
    for at in 0..close.len() {
        let other = if &close[at..=at] == "}" { "]" } else { "}" };
        let swapped = format!("{}{other}{}", &close[..at], &close[at + 1..]);
        assert_eq!(
            decoded::<ReadAnswer>(line(&swapped).as_bytes()),
            None,
            "{at}"
        );
    }
}

/// Checks that `line` decodes as `T` with plain text in the place of `TEXT` and not with an escape of an unpaired
/// surrogate there.
fn fails_on_a_text_that_is_no_unicode<T: Answer>(line: &str) {
    let (plain, unpaired) = (
        line.replace("TEXT", "text"),
        line.replace("TEXT", r"\ud800"),
    );
    assert!(decoded::<T>(plain.as_bytes()).is_some(), "{plain}");
    assert!(decoded::<T>(unpaired.as_bytes()).is_none(), "{unpaired}");
}

#[test]
fn a_defined_string_that_is_no_unicode_text_fails_the_line_also_where_the_answer_takes_nothing_of_it()
 {
    // A member the outcome does not carry, and an entry that is left out for another reason.
    for line in [
        r#"{"request_id":"r-1","outcome":"missing","key":"TEXT"}"#,
        r#"{"request_id":"r-1","outcome":"missing","content":{"summary":"TEXT"}}"#,
        r#"{"request_id":"r-1","outcome":"missing","provenance":{"label":"TEXT"}}"#,
    ] {
        fails_on_a_text_that_is_no_unicode::<ReadAnswer>(line);
    }
    fails_on_a_text_that_is_no_unicode::<FindAnswer>(
        r#"{"request_id":"r-1","results":[],"sources":[{"source":"memory","outcome":"denied","gap":"TEXT"}]}"#,
    );
    for capability in [r#"{"source":"TEXT"}"#, r#"{"operations":["TEXT"]}"#] {
        fails_on_a_text_that_is_no_unicode::<BindAnswer>(&format!(
            r#"{{"request_id":"b-1","version":1,"handle":"h","capabilities":[{capability}],"scope":{{"workspace":"ws","principal":"p"}}}}"#
        ));
    }
}
