//! The expiry rule, by cases worked by hand against the plugins' reading of a rejected approach.

use portable_contract::{REJECTED_APPROACH, expired, expires_at};

/// The category the plugins store a rejected approach under, written out here, not taken from the crate.
const CATEGORY: &str = "REJECTED_APPROACH";

const REQUIRED: &str =
    "Trigger: deploy\nRejected strategy: force push\nRejection reason: loses history\n";

fn with_expiry(value: &str) -> String {
    format!("{REQUIRED}Expires at: {value}\n")
}

fn expired_at(text: &str, now_ms: u64) -> bool {
    expired(CATEGORY, text, now_ms)
}

#[test]
fn the_category_constant_is_the_plugins_word() {
    assert_eq!(REJECTED_APPROACH, CATEGORY);
}

/// A summary as the plugins render one, written out by hand: all eleven labels, no final line feed, expiry 1.
const RENDERED: &str = "Trigger: deploy\nRejected strategy: force push\nRejection reason: loses history\n\
                        Safer alternative: revert\nPreconditions: a shared branch\n\
                        Attempted approach: push --force\nObserved failure: lost commits\n\
                        Root cause: rewritten history\nRecovery: reflog\nNon-applicable when: a private branch\n\
                        Expires at: 1";

#[test]
fn a_rendered_summary_with_every_label_parses_and_a_bad_line_after_its_expiry_still_fails() {
    assert!(expired_at(RENDERED, 1));
    assert!(!expired_at(RENDERED, 0));
    for bad in [
        "Owner: someone",
        "Recovery: again",
        "just words",
        ": no label",
    ] {
        let text = format!("{RENDERED}\n{bad}");
        assert!(
            !expired_at(&text, u64::MAX),
            "{bad:?} after the expiry fails the parse"
        );
    }
}

#[test]
fn an_expiry_line_among_the_others_and_a_summary_with_no_final_line_feed_parse() {
    let text = "Trigger: deploy\nExpires at: 1000\nRejected strategy: force push\nRejection reason: loses history";
    assert!(expired_at(text, 1000));
    assert!(!expired_at(text, 999));
}

#[test]
fn expired_at_the_instant_and_not_one_millisecond_before() {
    let text = with_expiry("1000");
    assert!(expired_at(&text, 1000));
    assert!(expired_at(&text, 1001));
    assert!(!expired_at(&text, 999));
    assert_eq!(expires_at(CATEGORY, &text), Some(1000));
}

#[test]
fn no_expiry_line_never_expires() {
    assert_eq!(expires_at(CATEGORY, REQUIRED), None);
    assert!(!expired_at(REQUIRED, u64::MAX));
}

#[test]
fn another_category_never_expires() {
    let text = with_expiry("1000");
    assert!(!expired("DECISION", &text, 5000));
    assert!(!expired("rejected_approach", &text, 5000));
}

#[test]
fn an_unparsable_text_never_expires() {
    let texts = [
        format!("{REQUIRED}Owner: someone\nExpires at: 1000\n"),
        format!("{REQUIRED}Trigger: again\nExpires at: 1000\n"),
        "Trigger: deploy\nRejected strategy: force push\nExpires at: 1000\n".to_owned(),
        "Rejected strategy: force push\nRejection reason: loses history\nExpires at: 1000\n"
            .to_owned(),
        "Trigger: deploy\nRejection reason: loses history\nExpires at: 1000\n".to_owned(),
        // A case-blind match of labels would read this line as `Expires at`.
        format!("{REQUIRED}expires at: 1000\n"),
        // A label that begins with a known one, or that a known one begins with, is unknown.
        format!("{REQUIRED}Expires at ms: 1000\n"),
        format!("{REQUIRED}Expires: 1000\n"),
        "Trigger: deploy\nRejected strategy: force push\nRejection reason:   \nExpires at: 1000\n"
            .to_owned(),
        format!("{REQUIRED}just words\nExpires at: 1000\n"),
        format!("{REQUIRED}: no label\nExpires at: 1000\n"),
        with_expiry("10a"),
        with_expiry("+1000"),
        with_expiry("-1"),
        with_expiry("1e3"),
        with_expiry("1000.0"),
        with_expiry(""),
        with_expiry("0"),
        with_expiry("000"),
        // 2^53, one past the largest safe integer.
        with_expiry("9007199254740992"),
        with_expiry("99999999999999999999999"),
    ];
    for text in texts {
        assert!(!expired_at(&text, u64::MAX), "{text:?} does not parse");
    }
}

#[test]
fn the_largest_expiry_and_leading_zeros_parse() {
    assert!(expired_at(
        &with_expiry("9007199254740991"),
        9_007_199_254_740_991
    ));
    assert!(!expired_at(
        &with_expiry("9007199254740991"),
        9_007_199_254_740_990
    ));
    assert!(expired_at(&with_expiry("0001000"), 1000));
    assert!(!expired_at(&with_expiry("0001000"), 999));
    // ECMAScript's `Number` reads any count of leading zeros.
    assert!(expired_at(
        &with_expiry(&format!("{}1000", "0".repeat(30))),
        1000
    ));
}

#[test]
fn optional_labels_blank_lines_and_untrimmed_labels_parse() {
    let text = "\n  \t\nTrigger : deploy: on friday \n\
                Rejected strategy:force push\n\
                Rejection reason: loses history\n\
                Safer alternative:\n\
                Non-applicable when: never\n\
                \u{20}\u{20}Expires at  :  1000  \n";
    assert!(expired_at(text, 1000));
    assert!(!expired_at(text, 999));
}

#[test]
fn a_carriage_return_before_the_line_feed_parses() {
    let text = "Trigger: deploy\r\nRejected strategy: force push\r\nRejection reason: loses history\r\n\
                Expires at: 1000\r\n";
    assert!(expired_at(text, 1000));
    assert!(!expired_at(text, 999));
}

#[test]
fn trimming_removes_u_feff_and_keeps_u_0085() {
    // ECMAScript's trim removes U+FEFF, which Rust's does not.
    assert!(expired_at(&with_expiry("\u{feff}1000\u{feff}"), 1000));
    // ECMAScript's trim keeps U+0085, which Rust's removes, so the value holds a character that is no digit.
    assert!(!expired_at(&with_expiry("\u{85}1000\u{85}"), u64::MAX));
    assert!(!expired_at(&with_expiry("1000\u{85}"), u64::MAX));
    // The same trim decides labels and blank lines: a label after U+FEFF parses, and a line of U+0085 alone is
    // neither blank nor labelled.
    assert!(expired_at(
        &format!("\u{feff}{}", with_expiry("1000")),
        1000
    ));
    assert!(!expired_at(
        &format!("{REQUIRED}\u{85}\nExpires at: 1000\n"),
        u64::MAX
    ));
}

/// ECMAScript's WhiteSpace and LineTerminator code points, but the line feed, which splits lines: listed from the
/// ECMAScript specification and Unicode's category Zs, not from the function under test.
const ECMASCRIPT_TRIMMED: [char; 24] = [
    '\u{9}', '\u{b}', '\u{c}', '\u{d}', ' ', '\u{a0}', '\u{1680}', '\u{2000}', '\u{2001}',
    '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}',
    '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{feff}',
];

#[test]
fn trimming_removes_exactly_what_ecmascript_trims() {
    for c in ECMASCRIPT_TRIMMED {
        let text = with_expiry(&format!("{c}1000{c}"));
        assert!(expired_at(&text, 1000), "U+{:04X} is trimmed", u32::from(c));
    }
    // NEXT LINE, ZERO WIDTH SPACE and an information separator are no white space in ECMAScript.
    for c in ['\u{85}', '\u{200b}', '\u{1c}'] {
        let text = with_expiry(&format!("{c}1000{c}"));
        assert!(
            !expired_at(&text, u64::MAX),
            "U+{:04X} is kept",
            u32::from(c)
        );
    }
}
