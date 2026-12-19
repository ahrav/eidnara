//! The expiry rule, by cases worked by hand against the plugins' reading of a rejected approach.

use portable_contract::{REJECTED_APPROACH, expired};

const REQUIRED: &str =
    "Trigger: deploy\nRejected strategy: force push\nRejection reason: loses history\n";

fn with_expiry(value: &str) -> String {
    format!("{REQUIRED}Expires at: {value}\n")
}

fn expired_at(text: &str, now_ms: u64) -> bool {
    expired(REJECTED_APPROACH, text, now_ms)
}

#[test]
fn expired_at_the_instant_and_not_one_millisecond_before() {
    let text = with_expiry("1000");
    assert!(expired_at(&text, 1000));
    assert!(expired_at(&text, 1001));
    assert!(!expired_at(&text, 999));
}

#[test]
fn no_expiry_line_never_expires() {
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
        format!("{REQUIRED}trigger: lower case\nExpires at: 1000\n"),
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
