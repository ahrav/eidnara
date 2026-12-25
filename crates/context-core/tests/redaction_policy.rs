//! Pins replacement spelling, overlap precedence, UTF-8 byte spans, label
//! bounds, input limits, and placeholder suppression for durable redaction.
//! Every reported span must fall on a character boundary in the original text.

use std::sync::OnceLock;

use context_core::redaction::{
    DETECTOR_ID, EDGE_MARGIN_BYTES, FRAGMENT_CONTEXT_BYTES, MAX_REDACTION_LABEL_BYTES,
    RedactionErrorKind, Redactor, WINDOW_OVERLAP_BYTES, detect_windowed_durable_bytes,
    detect_windowed_durable_text, redact_durable_fragment, redact_durable_text,
    redact_transaction_durable_text, redact_windowed_durable_text, reject_secret_text,
    reject_transaction_secret_text,
};

fn redactor() -> &'static Redactor {
    static REDACTOR: OnceLock<Redactor> = OnceLock::new();
    REDACTOR.get_or_init(|| Redactor::new().unwrap())
}

/// A synthetic npm token, whose last six characters are the checksum of the 30 before them.
fn npm_token() -> String {
    ["npm_", "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat()
}

#[test]
fn established_replacement_spelling_remains_stable() {
    assert_eq!(
        redact_durable_text("Authorization: Bearer abc123def456ghi789").text,
        "Authorization: Bearer <REDACTED:bearer>"
    );
    for (input, expected) in [
        (
            "x_auth_token=hunter-two",
            "x_auth_token=<REDACTED:x_auth_token>",
        ),
        (
            "client_secret=hunter-two",
            "client_secret=<REDACTED:client_secret>",
        ),
        ("aws_secret=hunter-two", "aws_secret=<REDACTED:aws_secret>"),
    ] {
        assert_eq!(redact_durable_text(input).text, expected, "{input}");
    }
}

#[test]
fn concatenated_secret_keys_remain_redacted() {
    for input in [
        "apikey=hunter-two",
        "authtoken=hunter-two",
        r#"{"apikeys":"hunter-two"}"#,
    ] {
        let redaction = redact_durable_text(input);
        assert!(!redaction.detections.is_empty(), "{input}");
        assert!(!redaction.text.contains("hunter-two"), "{input}");
    }
}

#[test]
fn scalar_values_remain_visible() {
    for input in [
        "tokens.input=45000",
        "hasUsageTokens=true",
        "max_tokens=4096",
        r#"{"max_tokens":"4096"}"#,
    ] {
        assert_eq!(redact_durable_text(input).text, input);
    }
}

#[test]
fn dense_maximum_input_succeeds() {
    let mut input = "password=x ".repeat(secret_scanner::MAX_INPUT_BYTES / 11 + 1);
    input.truncate(secret_scanner::MAX_INPUT_BYTES);
    let redaction = redactor().redact(&input).unwrap();
    assert!(!redaction.detections.is_empty());
}

#[test]
fn transaction_ceilings_keep_a_body_the_default_work_budget_replaces_whole() {
    // Private-key matches and the Slack tokens nested in them are each charged
    // a full rule radius plus keyword probes, so this density exhausts the
    // default work budget but not the transaction budget.
    let body = "xoxs-0-0-0-0".repeat(5) + "-000";
    let unit = format!("-----BEGIN PRIVATE KEY-----{body}KEY----- plain\n");
    let mut input = unit.repeat(secret_scanner::MAX_INPUT_BYTES / unit.len() + 1);
    input.truncate(secret_scanner::MAX_INPUT_BYTES);

    let direct = redact_durable_text(&input);
    assert_eq!(direct.text, "<REDACTED:secret>");
    assert_eq!(direct.detections.len(), 1);
    assert_eq!(direct.detections[0].length, input.len());
    assert_eq!(
        redactor().redact(&input).map_err(|error| error.kind()),
        Err(RedactionErrorKind::WorkLimit)
    );

    let transaction = redact_transaction_durable_text(&input);
    assert!(transaction.detections.len() > 1);
    assert!(transaction.text.contains(" plain\n"));
    assert!(!transaction.text.contains("BEGIN PRIVATE KEY"));
    assert!(!transaction.text.contains("xoxs-"));
}

/// An AWS access key ID with a shape the corpus rule accepts and no safelisted word.
const AWS_KEY: &str = "AKIAQYLPMN5HGZ3ABCDE";
const AGE_KEY: &str = "AGE-SECRET-KEY-1QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7LQPZRY9X8GF2TVDW0S3JN54KHCE";

#[test]
fn overlapping_findings_collapse_to_one_placeholder_over_their_union() {
    // The key name states the operator's intent for the value, so it outranks a
    // provider shape that matches the same bytes. Without a declared precedence the
    // winner would follow incidental finding order and flip on a regex edit.
    //
    // A keyed value class admits `-`, so the keyed span reaches past the provider or
    // upstream shape nested inside it. Replacing per finding would emit a second
    // placeholder for the trailing bytes and leave them described as their own secret.
    for (input, expected, secret_type) in [
        (
            format!("token={AWS_KEY}"),
            "token=<REDACTED:token>",
            "token",
        ),
        (
            format!("token={AWS_KEY}-prod"),
            "token=<REDACTED:token>",
            "token",
        ),
        (
            format!("password={AGE_KEY}-prod"),
            "password=<REDACTED:password>",
            "password",
        ),
    ] {
        let redaction = redact_durable_text(&input);
        assert_eq!(redaction.text, expected, "{input}");
        assert_eq!(redaction.detections.len(), 1, "{input}");
        let detection = &redaction.detections[0];
        assert_eq!(detection.secret_type, secret_type, "{input}");
        // The detection covers the whole redacted region, so a consumer reading it
        // back against the pre-redaction text sees the bytes that were replaced.
        let value_start = input.find('=').unwrap() + 1;
        assert_eq!(detection.offset, value_start, "{input}");
        assert_eq!(detection.length, input.len() - value_start, "{input}");
        assert!(!redaction.text.contains("-prod"), "{input}");
    }
}

#[test]
fn a_value_shape_keeps_its_own_label_without_a_key_name() {
    // A provider shape carries its own label; an upstream shape with no provider
    // mapping falls back to the generic label. Every detection names the in-tree scanner.
    let google = ["ya29.", "a0AfH6SMBq7Zt3Kp1", "Lm9Xw2Vb7Ny4Rc6Hd0"].concat();
    let gitlab = ["glpat-", "q8Zt3Kp1Lm9Xw2Vb7Ny4"].concat();
    let npm = npm_token();
    for (input, expected, secret_type) in [
        (AWS_KEY, "<AWS_ACCESS_KEY_ID_REDACTED>", "aws_access_key_id"),
        (AGE_KEY, "<REDACTED:secret>", "secret"),
        (
            google.as_str(),
            "<GOOGLE_OAUTH_TOKEN_REDACTED>",
            "google_oauth_token",
        ),
        (gitlab.as_str(), "<GITLAB_TOKEN_REDACTED>", "gitlab_token"),
        (npm.as_str(), "<NPM_TOKEN_REDACTED>", "npm_token"),
    ] {
        let redaction = redact_durable_text(input);
        assert_eq!(redaction.text, expected, "{input}");
        assert_eq!(redaction.detections.len(), 1, "{input}");
        assert_eq!(redaction.detections[0].secret_type, secret_type, "{input}");
        assert_eq!(redaction.detections[0].detector_id, DETECTOR_ID, "{input}");
    }
}

/// Text that only begins as a vendor's token does is stored byte for byte: a host name in any
/// case of its letters, bare and in a URL, a file name, a slug, the public beginning of a key
/// beside the words `test token`, and a stand-in.
#[test]
fn a_name_behind_a_vendors_prefix_is_stored_as_it_is() {
    let bedrock = ["bedrock-api-key-", "YmVkcm9jay5hb", "WF6b25hd3MuY29t"].concat();
    for name in [
        "ya29.storage-gateway-primary.example.internal",
        "ya29.Storage-Gateway-Primary.example.internal",
        "https://ya29.Storage-Gateway-Primary.example.internal/health",
        "Maya29.Presentation_Final_version_2026.pptx",
        "priya29.First_Quarter_Report_reviewer@example.com",
        "glagent-Production-cluster-eu-west-1",
        "feature/glimt-dashboard-export-v2",
        "bodo-glimt-2-1-rosenborg-match-highlights-and-table",
        "ya29.release-notes-for-the-project-memory-and-session-restart-integration-tests.md",
        "sk_test_yourownkeygoeshere",
        "glpat-xxxxxxxxxxxxxxxxxxxx",
        "https://ya29.a0AReleaseGatewayCanary2026.example.internal/health",
        "Maya29.ProjectMemory_SessionRestart_IntegrationTests_ReleaseNotes_FinalVersion.pptx",
        "adapters.sk_test_serialization.run()",
        bedrock.as_str(),
    ] {
        let text = format!("Our test token has nothing to do with {name}, as I said.");
        let redaction = redact_durable_text(&text);
        assert_eq!(redaction.text, text);
        assert!(redaction.detections.is_empty(), "{name}");
    }
}

/// A token that begins inside another match leaves no byte in the text, and the marks beside a
/// token stay: a comma, the underscores of italics, and a color.
#[test]
fn no_byte_of_a_token_stays_beside_the_marks_around_it() {
    let sendgrid = [
        "SG",
        "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc",
        "Hd0Jf5Gs6Tk2Pq9Wz3Lx7Mv1Bn4Cr8Dy5Fh0Jt6KuEi",
    ]
    .join(".");
    let gitlab = ["glpat-", "q8Zt3Kp1Lm9Xw2Vb7Ny4", "Rc6Hd0J.01.0a1bcdefg"].concat();
    let stripe = ["sk_live_", "Ab3dE5fGh7Jk9Lm2Np4Qr6St"].concat();
    let (dull, sharp) = ("A".repeat(40), "q8Zt3Kp1Lm9Xw2Vb7Ny4".repeat(2));
    for (text, stored) in [
        (
            format!("use SG.{dull}.{sendgrid}, now"),
            format!("use SG.{dull}.<REDACTED:secret>, now"),
        ),
        (
            format!("use SG.{sharp}.{sendgrid}, now"),
            "use <REDACTED:secret>, now".to_string(),
        ),
        (
            format!("rotate _{gitlab}_ for now"),
            "rotate _<GITLAB_TOKEN_REDACTED>_ for now".to_string(),
        ),
        (
            format!("found \u{1b}[38;2;16;32;48m{stripe}\u{1b}[0m here"),
            "found \u{1b}[38;2;16;32;48m<REDACTED:secret>\u{1b}[0m here".to_string(),
        ),
    ] {
        assert_eq!(redact_durable_text(&text).text, stored);
    }
}

#[test]
fn only_the_value_span_is_replaced_around_an_assignment() {
    // The engine this replaces rewrote `key <ws> = <ws> value` as `key=<REDACTED:…>`,
    // collapsing the spacing because it replaced its whole match. Replacing only the
    // value span leaves the surrounding bytes, which are not secret, so the redacted
    // text is a minimal edit of the input rather than a reformatting of it. Pinned
    // here because the spelling of redacted text is a contract for anything that
    // parses or compares it.
    let redaction = redact_durable_text("secret = spaced-value");
    assert_eq!(redaction.text, "secret = <REDACTED:secret>");
    assert_eq!(redaction.detections.len(), 1);
    assert_eq!(redaction.detections[0].offset, 9);
    assert_eq!(redaction.detections[0].length, "spaced-value".len());
}

#[test]
fn a_structural_delimiter_ends_an_unquoted_value_and_quoting_covers_the_rest() {
    // An unquoted value ends at a shell delimiter. Accepting one as content would make a
    // trailing command or comment part of the candidate, and a suppressor word inside
    // that trailing text discards the whole finding, leaving the credential in place.
    // A credential holding a delimiter has to be quoted, and the quoted rules take it
    // whole, so this is where the two shapes divide rather than a gap in coverage.
    for delimiter in ['$', ';', '&', '|', '<', '>', '(', ')'] {
        let bare = format!("password=alpha{delimiter}bravo");
        let redaction = redact_durable_text(&bare);
        assert!(!redaction.detections.is_empty(), "{bare}");
        assert!(!redaction.text.contains("alpha"), "{bare}");

        let quoted = format!("password=\"alpha{delimiter}bravo\"");
        let redaction = redact_durable_text(&quoted);
        assert_eq!(
            redaction.text, "password=\"<REDACTED:password>\"",
            "{quoted}"
        );
    }
}

#[test]
fn trailing_text_cannot_suppress_a_credential() {
    // Suppressor words mark a placeholder value. If the candidate reached past the
    // value into a following command or comment, a suppressor word there would discard
    // the finding and publish the credential, which is worse than the truncation that
    // accepting the delimiter as content would have avoided.
    for suffix in [
        ";TODO",
        "|example",
        "&changeme",
        ";# placeholder",
        "|redacted",
    ] {
        let input = format!("password=alpha-bravo{suffix}");
        let redaction = redact_durable_text(&input);
        assert!(
            !redaction.text.contains("alpha-bravo"),
            "{input} published the credential as {:?}",
            redaction.text
        );
    }
}

#[test]
fn non_ascii_whitespace_around_a_separator_still_redacts() {
    // The scanner matches bytes with Unicode mode off, so `\s` covers only ASCII. A key
    // separated from its value by one of these would not match any rule, and an input
    // that matches nothing is returned unchanged, so the credential would survive.
    for separator in [
        '\u{a0}', '\u{1680}', '\u{2000}', '\u{2005}', '\u{200a}', '\u{2028}', '\u{2029}',
        '\u{202f}', '\u{205f}', '\u{3000}', '\u{feff}',
    ] {
        for input in [
            format!("password{separator}={separator}production-value"),
            format!("password{separator}=production-value"),
            format!(r#"{{"api_key"{separator}:{separator}"production-value"}}"#),
            format!("Authorization{separator}:{separator}Bearer{separator}abc123def456ghi789"),
        ] {
            let redaction = redact_durable_text(&input);
            assert!(
                !redaction.text.contains("production-value")
                    && !redaction.text.contains("abc123def456ghi789"),
                "U+{:04X} left the credential in {:?}",
                separator as u32,
                redaction.text
            );
        }
    }
}

#[test]
fn a_value_ends_at_the_same_whitespace_that_separates_it() {
    // A code point treated as a separator before the value must also end the value.
    // Accepting it as content makes the span run past the credential and replace the
    // text that follows, which is how an ASCII space and U+00A0 came to disagree.
    for separator in [
        '\u{a0}', '\u{1680}', '\u{2000}', '\u{2028}', '\u{202f}', '\u{3000}',
    ] {
        let input = format!("password=abc{separator}next");
        let redaction = redact_durable_text(&input);
        assert!(
            redaction.text.ends_with("next"),
            "U+{:04X} consumed the text after the value: {:?}",
            separator as u32,
            redaction.text
        );
        assert!(!redaction.text.contains("abc"), "{input}");
    }
    assert_eq!(
        redact_durable_text("password=abc next").text,
        "password=<REDACTED:password> next"
    );

    // U+0085 is Unicode `White_Space` but not whitespace to JavaScript, so it is content
    // here. Reading the Unicode set instead of the declared one would end the value at it
    // and publish the rest of the credential.
    assert_eq!(
        redact_durable_text("password=alpha\u{85}bravo").text,
        "password=<REDACTED:password>"
    );
}

#[test]
fn a_key_preceded_by_a_non_ascii_word_character_keeps_its_label() {
    // The leading word boundary is ASCII-only. A Unicode boundary does not hold between
    // a non-ASCII word character and the key name, so the key would go unrecognised and
    // the value would fall back to whatever less specific rule also matched it.
    for prefix in ['\u{3c0}', '\u{4e2d}', '\u{43f}', '\u{e9}'] {
        let input = format!("{prefix}password=production-value");
        let redaction = redact_durable_text(&input);
        assert_eq!(
            redaction.detections.first().map(|d| d.secret_type.as_str()),
            Some("password"),
            "{input} produced {:?}",
            redaction.text
        );
    }
}

#[test]
fn a_value_keeps_non_whitespace_characters_beyond_ascii() {
    // Ending a value at every multi-byte code point would truncate any credential
    // holding one, so only the whitespace set may end it.
    for value in [
        "abc\u{4e2d}\u{6587}",
        "abc\u{e9}def",
        "\u{5bc6}\u{7801}-1234",
    ] {
        let input = format!("password={value}");
        let redaction = redact_durable_text(&input);
        assert_eq!(redaction.text, "password=<REDACTED:password>", "{input}");
        assert_eq!(redaction.detections[0].length, value.len(), "{input}");
    }
}

#[test]
fn documentation_wording_near_a_credential_does_not_excuse_it() {
    // The safelist window spans 256 bytes, so a pattern matching only the mood of
    // the surrounding prose clears a live credential that merely sits near it.
    let secret = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678";
    for prose in [
        "for example: ",
        "sample config\n",
        "example config\n",
        "fixtures/live.env\n",
        "__tests__/live.env\n",
        "mocks/live.env\n",
    ] {
        let input = format!("{prose}{secret}");
        let redaction = redact_durable_text(&input);
        assert!(
            !redaction.text.contains(secret),
            "{input:?} produced {:?}",
            redaction.text
        );
    }
}

#[test]
fn a_placeholder_value_stays_unredacted_next_to_its_own_label() {
    // The value safelist, not the prose patterns above, is what keeps these quiet,
    // so removing a prose pattern must not start redacting them.
    for input in [
        "AKIAIOSFODNN7EXAMPLE",
        "aws_access_key_id = AKIAIOSFODNN7EXAMPLE",
        "password = ${DB_PASSWORD}",
        "example_key = ${DB_PASSWORD}",
        "api_token: changeme",
        "sha256 = abcdef0123456789abcdef0123456789",
    ] {
        let redaction = redact_durable_text(input);
        assert_eq!(
            redaction.text, input,
            "{input} produced {:?}",
            redaction.text
        );
    }
}

/// A key name is captured out of untrusted text and has no length bound, so the label
/// derived from it must stay inside the ceiling a store's label column enforces.
#[test]
fn labels_stay_bounded_for_key_names_built_from_many_label_words() {
    for key in [
        "x_api_access_private_client_session_refresh_service_openai_anthropic_key",
        "secret_secret_secret_secret_secret_secret_secret_secret_secret_secret_secret",
        "authorization_authorization_authorization_authorization_authorization",
        "aws_secret_access_key",
    ] {
        let redaction = redact_durable_text(&format!("{key}=Ax7Ke9QpZr2mLw8T"));
        assert!(
            !redaction.detections.is_empty(),
            "expected a keyed detection for {key}"
        );
        for detection in &redaction.detections {
            assert!(
                !detection.secret_type.is_empty()
                    && detection.secret_type.len() <= MAX_REDACTION_LABEL_BYTES,
                "label {:?} for {key} is {} bytes, outside 1..={MAX_REDACTION_LABEL_BYTES}",
                detection.secret_type,
                detection.secret_type.len()
            );
            assert!(
                detection
                    .secret_type
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_'),
                "label {:?} for {key} leaves the bounded shape",
                detection.secret_type
            );
        }
    }
}

/// Filler whose lines carry no secret vocabulary, sized so `target_offset`
/// falls at the start of a line, then `line` inserted there.
fn text_with_line_at(target_offset: usize, line: &str, total: usize) -> (String, usize) {
    const FILLER: &str = "plain filler line without any credential words 0123\n";
    let mut text = String::with_capacity(total + line.len() + FILLER.len());
    while text.len() + FILLER.len() <= target_offset {
        text.push_str(FILLER);
    }
    let offset = text.len();
    text.push_str(line);
    text.push('\n');
    while text.len() < total {
        text.push_str(FILLER);
    }
    (text, offset)
}

fn assert_single_windowed_detection(text: &str, secret_line: &str, line_offset: usize) {
    let redaction = redact_windowed_durable_text(text, usize::MAX).unwrap();
    assert_eq!(redaction.detections.len(), 1, "{:?}", redaction.detections);
    let value_start = line_offset + secret_line.find('=').unwrap() + 1;
    assert_eq!(redaction.detections[0].offset, value_start);
    assert_eq!(
        redaction.detections[0].length,
        secret_line.len() - secret_line.find('=').unwrap() - 1
    );
    assert!(!redaction.text.contains(AWS_KEY));
    assert!(redaction.text.contains("<REDACTED:token>"));
    // Everything outside the placeholder is unchanged.
    assert_eq!(
        redaction.text.len(),
        text.len() - AWS_KEY.len() + "<REDACTED:token>".len()
    );
}

#[test]
fn windowed_redaction_matches_direct_redaction_below_the_scan_limit() {
    let input = format!("token={AWS_KEY} and password=hunter-two");
    assert_eq!(
        redact_windowed_durable_text(&input, usize::MAX).unwrap(),
        redact_durable_text(&input)
    );
}

#[test]
fn windowed_redaction_redacts_a_secret_the_first_window_cuts_in_half() {
    let secret_line = format!("token={AWS_KEY}");
    let window = secret_scanner::MAX_INPUT_BYTES;
    // The first window ends exactly at `window`, inside the secret value; the
    // second window begins on an earlier line boundary and sees the whole line.
    let (text, offset) = text_with_line_at(
        window - secret_line.len() + AWS_KEY.len() / 2,
        &secret_line,
        window + window / 2,
    );
    assert!(offset < window && offset + secret_line.len() > window);
    assert_single_windowed_detection(&text, &secret_line, offset);
}

#[test]
fn a_secret_swept_across_the_first_window_boundary_is_reported_once() {
    let secret_line = format!("token={AWS_KEY}");
    let window = secret_scanner::MAX_INPUT_BYTES;
    let boundary = window - WINDOW_OVERLAP_BYTES;
    for delta in [
        0,
        1024,
        EDGE_MARGIN_BYTES - 1,
        EDGE_MARGIN_BYTES + 1,
        WINDOW_OVERLAP_BYTES - 1,
    ] {
        let (text, offset) = text_with_line_at(boundary + delta, &secret_line, window + window / 2);
        assert!(offset <= boundary + delta && text.len() > window, "{delta}");
        assert_single_windowed_detection(&text, &secret_line, offset);
        assert_eq!(detect_windowed_durable_text(&text), Ok(true), "{delta}");
    }
}

#[test]
fn byte_and_text_walks_agree_on_a_valid_utf8_multi_window_payload() {
    let window = secret_scanner::MAX_INPUT_BYTES;
    let secret_line = format!("token={AWS_KEY}");
    let (text, first) = text_with_line_at(
        3 * window - WINDOW_OVERLAP_BYTES / 2,
        &secret_line,
        4 * window - WINDOW_OVERLAP_BYTES / 2,
    );
    let mut text = text;
    let second = text.len();
    text.push_str(&secret_line);
    text.push('\n');
    while text.len() < 5 * window {
        text.push_str("plain filler line without any credential words 0123\n");
    }
    assert_eq!(detect_windowed_durable_text(&text), Ok(true));
    assert_eq!(detect_windowed_durable_bytes(text.as_bytes()), Ok(true));
    let redaction = redact_windowed_durable_text(&text, usize::MAX).unwrap();
    assert_eq!(
        redaction
            .detections
            .iter()
            .map(|detection| detection.offset)
            .collect::<Vec<_>>(),
        vec![first + "token=".len(), second + "token=".len()]
    );

    // A clean multi-window payload is returned unchanged by every walk.
    let (clean, _) = text_with_line_at(0, "first", 5 * window);
    let redaction = redact_windowed_durable_text(&clean, usize::MAX).unwrap();
    assert!(redaction.detections.is_empty());
    assert_eq!(redaction.text, clean);
    assert_eq!(detect_windowed_durable_text(&clean), Ok(false));
    assert_eq!(detect_windowed_durable_bytes(clean.as_bytes()), Ok(false));
}

#[test]
fn a_newline_free_payload_is_windowed_at_char_boundaries_and_scanned_whole() {
    let window = secret_scanner::MAX_INPUT_BYTES;
    // Spaces keep the key and value word-bounded without adding a newline.
    let splice = format!(" token={AWS_KEY} ");
    for position in [2 * window + 5000, 2 * window - EDGE_MARGIN_BYTES / 2] {
        let mut text = "y".repeat(3 * window);
        text.replace_range(position..position + splice.len(), &splice);
        assert!(!text.contains('\n'));

        let redaction = redact_windowed_durable_text(&text, usize::MAX).unwrap();
        assert_eq!(
            redaction.detections.len(),
            1,
            "{position}: {:?}",
            redaction.detections
        );
        assert_eq!(
            redaction.detections[0].offset,
            position + " token=".len(),
            "{position}"
        );
        assert_eq!(redaction.detections[0].length, AWS_KEY.len(), "{position}");
        assert!(!redaction.text.contains(AWS_KEY), "{position}");
        assert_eq!(detect_windowed_durable_text(&text), Ok(true), "{position}");
        assert_eq!(
            detect_windowed_durable_bytes(text.as_bytes()),
            Ok(true),
            "{position}"
        );
    }
}

#[test]
fn an_empty_input_is_one_empty_window_under_a_zero_detection_limit() {
    let redaction = redact_windowed_durable_text("", 0).unwrap();
    assert_eq!(redaction.text, "");
    assert!(redaction.detections.is_empty());
    assert_eq!(detect_windowed_durable_text(""), Ok(false));
    assert_eq!(detect_windowed_durable_bytes(b""), Ok(false));
}

#[test]
fn verbatim_fields_are_refused_when_any_detection_exists() {
    for reject in [reject_secret_text, reject_transaction_secret_text] {
        assert_eq!(
            reject(&format!("token={AWS_KEY}")).map_err(|error| error.kind()),
            Err(RedactionErrorKind::SecretDetected)
        );
        assert_eq!(reject("max_tokens=4096"), Ok(()));
        let oversized = "x".repeat(secret_scanner::MAX_INPUT_BYTES + 1);
        assert_eq!(
            reject(&oversized).map_err(|error| error.kind()),
            Err(RedactionErrorKind::SecretDetected)
        );
    }
}

const PEM_BODY_LINE: &str = "MIIEpAIBAAKCAQEA7bq2k0v9xR3sY1nQ4dJ6fH8zL2mW5cP0uT9eG7iK3oB1aV\n";

/// PEM private key whose body holds at least `body_bytes`.
fn pem_private_key(body_bytes: usize) -> String {
    let mut pem = String::from("-----BEGIN RSA PRIVATE KEY-----\n");
    let body_start = pem.len();
    while pem.len() - body_start < body_bytes {
        pem.push_str(PEM_BODY_LINE);
    }
    pem.push_str("-----END RSA PRIVATE KEY-----");
    pem
}

#[test]
fn windowed_redaction_redacts_a_private_key_straddling_a_window_edge() {
    let window = secret_scanner::MAX_INPUT_BYTES;
    // Longer than the overlap's neighbours would tolerate without the match
    // bound, shorter than the bound itself, and cut by the first window's end.
    let pem = pem_private_key(20 * 1024);
    assert!(pem.len() < secret_scanner::MAX_MATCH_BYTES);
    let (text, offset) = text_with_line_at(window - pem.len() / 2, &pem, 2 * window);
    assert!(offset < window && offset + pem.len() > window);

    let redaction = redact_windowed_durable_text(&text, usize::MAX).unwrap();
    assert_eq!(redaction.detections.len(), 1, "{:?}", redaction.detections);
    assert!(!redaction.text.contains("BEGIN RSA PRIVATE KEY"));
    assert!(!redaction.text.contains(PEM_BODY_LINE));
    assert_eq!(detect_windowed_durable_text(&text), Ok(true));
}

#[test]
fn a_match_past_the_scanner_bound_fails_closed_on_both_paths() {
    let pem = pem_private_key(secret_scanner::MAX_MATCH_BYTES);
    assert!(pem.len() > secret_scanner::MAX_MATCH_BYTES);
    assert!(pem.len() < secret_scanner::MAX_INPUT_BYTES);
    // Direct redaction cannot describe the match, so the whole field is replaced.
    let direct = redact_durable_text(&pem);
    assert_eq!(direct.text, "<REDACTED:secret>");
    assert_eq!(direct.detections.len(), 1);
    assert_eq!(direct.detections[0].length, pem.len());
    assert_eq!(
        redactor().redact(&pem).map_err(|error| error.kind()),
        Err(RedactionErrorKind::MatchLimit)
    );

    // A window containing the full match returns `MatchLimit`; windowed redaction does not replace the field.
    let window = secret_scanner::MAX_INPUT_BYTES;
    let (text, offset) = text_with_line_at(window / 4, &pem, 2 * window);
    assert!(offset + pem.len() < window);
    assert_eq!(
        redact_windowed_durable_text(&text, usize::MAX).map_err(|error| error.kind()),
        Err(RedactionErrorKind::MatchLimit)
    );
    assert_eq!(
        detect_windowed_durable_text(&text).map_err(|error| error.kind()),
        Err(RedactionErrorKind::MatchLimit)
    );
    assert_eq!(
        detect_windowed_durable_bytes(text.as_bytes()).map_err(|error| error.kind()),
        Err(RedactionErrorKind::MatchLimit)
    );

    let short = pem_private_key(4 * 1024);
    assert_eq!(redact_durable_text(&short).detections.len(), 1);
}

#[test]
fn a_match_past_the_scanner_bound_that_straddles_a_window_edge_is_still_refused() {
    // The match is longer than the scanner bound but shorter than the overlap,
    // so one window holds it whole and reports the limit.
    let pem = pem_private_key(secret_scanner::MAX_MATCH_BYTES);
    assert!(pem.len() < WINDOW_OVERLAP_BYTES);
    let window = secret_scanner::MAX_INPUT_BYTES;
    let (text, offset) = text_with_line_at(window - pem.len() / 2, &pem, 2 * window);
    assert!(offset < window && offset + pem.len() > window);
    assert_eq!(
        redact_windowed_durable_text(&text, usize::MAX).map_err(|error| error.kind()),
        Err(RedactionErrorKind::MatchLimit)
    );
}

#[test]
fn a_match_longer_than_the_overlap_that_straddles_a_window_edge_is_not_seen() {
    // The opening and closing quotes fall in different windows, so each window holds only a part of the match.
    let mut quoted = String::from("token=\"\n");
    while quoted.len() < WINDOW_OVERLAP_BYTES + 4 * 1024 {
        quoted.push_str("plain filler line without any credential words 0123\n");
    }
    quoted.push('"');
    assert_eq!(
        redactor().redact(&quoted).unwrap_err().kind(),
        RedactionErrorKind::MatchLimit
    );
    let window = secret_scanner::MAX_INPUT_BYTES;
    let second_window_start = window - WINDOW_OVERLAP_BYTES;
    let (text, offset) = text_with_line_at(second_window_start - 2 * 1024, &quoted, 3 * window);
    assert!(offset + 64 < second_window_start && offset + quoted.len() > window);
    let windowed = redact_windowed_durable_text(&text, usize::MAX).unwrap();
    assert!(windowed.detections.is_empty());
    assert_eq!(windowed.text, text);
}

#[test]
fn a_private_key_longer_than_the_overlap_that_straddles_a_window_edge_is_refused() {
    // The header and footer fall in different windows, yet both windowed operations return `MatchLimit`.
    let pem = pem_private_key(WINDOW_OVERLAP_BYTES + 4 * 1024);
    let window = secret_scanner::MAX_INPUT_BYTES;
    let second_window_start = window - WINDOW_OVERLAP_BYTES;
    let (text, offset) = text_with_line_at(second_window_start - 2 * 1024, &pem, 3 * window);
    assert!(offset + 64 < second_window_start && offset + pem.len() > window);
    assert_eq!(
        redact_windowed_durable_text(&text, usize::MAX)
            .unwrap_err()
            .kind(),
        RedactionErrorKind::MatchLimit
    );
    assert_eq!(
        detect_windowed_durable_text(&text).unwrap_err().kind(),
        RedactionErrorKind::MatchLimit
    );
}

#[test]
fn windowed_redaction_stops_at_the_finding_limit_instead_of_replacing() {
    let window = secret_scanner::MAX_INPUT_BYTES;
    let mut text = String::new();
    while text.len() < 2 * window {
        text.push_str("password=hunter-two-");
        text.push_str(&text.len().to_string());
        text.push('\n');
    }
    assert_eq!(
        redact_windowed_durable_text(&text, 8).map_err(|error| error.kind()),
        Err(RedactionErrorKind::DetectionLimit)
    );
    assert_eq!(detect_windowed_durable_text(&text), Ok(true));
}

/// Overlapping windows see the same secret line twice; the merged detections hold it once.
#[test]
fn windowed_redaction_merges_findings_from_every_window_once() {
    let window = secret_scanner::MAX_INPUT_BYTES;
    let stride = WINDOW_OVERLAP_BYTES / 4;
    let secret_line = format!("token={AWS_KEY}");
    let filler = "plain filler line without any credential words 0123\n";
    let mut text = String::new();
    let mut offsets = Vec::new();
    while text.len() < 4 * window {
        offsets.push(text.len());
        text.push_str(&secret_line);
        text.push('\n');
        while text.len() < offsets.last().unwrap() + stride {
            text.push_str(filler);
        }
    }
    let redaction = redact_windowed_durable_text(&text, usize::MAX).unwrap();
    assert_eq!(redaction.detections.len(), offsets.len());
    let value_start = secret_line.find('=').unwrap() + 1;
    for (detection, offset) in redaction.detections.iter().zip(&offsets) {
        assert_eq!(detection.offset, offset + value_start);
        assert_eq!(detection.length, AWS_KEY.len());
    }
    assert!(!redaction.text.contains(AWS_KEY));
    assert_eq!(
        redaction.text.matches("<REDACTED:token>").count(),
        offsets.len()
    );
}

#[test]
fn oversized_input_fails_closed_on_direct_paths() {
    // One byte over the scanner's input limit: the direct scan reports the limit, and
    // the durable wrapper replaces the whole field rather than passing any of it through.
    let input = "x".repeat(secret_scanner::MAX_INPUT_BYTES + 1);
    assert_eq!(
        redactor().redact(&input).unwrap_err().kind(),
        RedactionErrorKind::InputLimit
    );
    let redaction = redact_durable_text(&input);
    assert_eq!(redaction.text, "<REDACTED:secret>");
    assert_eq!(redaction.detections.len(), 1);
    assert_eq!(redaction.detections[0].length, input.len());
}

/// A Hugging Face token shape whose trailing `\b` is satisfied only by an end of input.
/// Assembled at run time so the source holds no token-shaped literal.
fn hf_prefix_and_body() -> String {
    format!(" hf_{}{}", "QwErTyUiOpAsDfGhJkLzXcVbNm", "QwErTyUi")
}

#[test]
fn a_window_end_does_not_fabricate_a_word_boundary() {
    let window = secret_scanner::MAX_INPUT_BYTES;
    let candidate = hf_prefix_and_body();
    // The candidate ends exactly where the first window ends, and letters
    // continue past it, so the whole input holds no `\b` there.
    let mut text = "a".repeat(window - candidate.len());
    text.push_str(&candidate);
    assert_eq!(text.len(), window);
    text.push_str(&"b".repeat(4096));

    let redaction = redact_windowed_durable_text(&text, usize::MAX).unwrap();
    assert!(
        redaction.detections.is_empty(),
        "{:?}",
        redaction.detections
    );
    assert_eq!(redaction.text, text);
    assert_eq!(detect_windowed_durable_text(&text), Ok(false));
    assert_eq!(detect_windowed_durable_bytes(text.as_bytes()), Ok(false));
}

#[test]
fn a_secret_inside_the_edge_margin_is_still_redacted_once() {
    let secret_line = format!("token={AWS_KEY}");
    let window = secret_scanner::MAX_INPUT_BYTES;
    // Deep inside the first window's right margin and well clear of the second
    // window's left margin, so only the second window may report it.
    let (text, offset) = text_with_line_at(
        window - EDGE_MARGIN_BYTES / 2,
        &secret_line,
        window + window / 2,
    );
    assert!(offset + secret_line.len() + EDGE_MARGIN_BYTES > window);
    assert!(offset + secret_line.len() < window);
    assert_single_windowed_detection(&text, &secret_line, offset);
    assert_eq!(detect_windowed_durable_bytes(text.as_bytes()), Ok(true));
}

#[test]
fn byte_detection_matches_the_lossy_text_verdict_on_a_wide_binary_payload() {
    let window = secret_scanner::MAX_INPUT_BYTES;
    // Every 0xff widens to three bytes, so the lossy text spans several windows
    // while the payload itself is under one.
    let mut clean = vec![0xff_u8; window];
    clean[window / 2] = b'\n';
    let lossy = String::from_utf8_lossy(&clean);
    assert!(lossy.len() > 2 * window);
    assert_eq!(detect_windowed_durable_text(&lossy), Ok(false));
    assert_eq!(detect_windowed_durable_bytes(&clean), Ok(false));

    for position in [0, window / 2 + 1, window - 30, window - AWS_KEY.len() - 7] {
        let mut leaking = clean.clone();
        let line = format!("token={AWS_KEY}\n");
        leaking[position..position + line.len()].copy_from_slice(line.as_bytes());
        let lossy = String::from_utf8_lossy(&leaking);
        assert_eq!(detect_windowed_durable_text(&lossy), Ok(true), "{position}");
        assert_eq!(
            detect_windowed_durable_bytes(&leaking),
            Ok(true),
            "{position}"
        );
    }
}

#[test]
fn byte_detection_handles_multibyte_characters_split_by_window_capacity() {
    let window = secret_scanner::MAX_INPUT_BYTES;
    // Three-byte characters never divide the window length evenly, so every
    // window boundary falls inside a character and must move back to fit.
    let mut text = "\u{20AC}".repeat(window);
    text.push_str("\ntoken=");
    text.push_str(AWS_KEY);
    text.push('\n');
    text.push_str(&"\u{20AC}".repeat(window / 3));
    assert_eq!(detect_windowed_durable_bytes(text.as_bytes()), Ok(true));
    assert_eq!(detect_windowed_durable_text(&text), Ok(true));

    let mut invalid = text.into_bytes();
    // Break one character in each third of the payload into invalid bytes.
    for index in [7usize, invalid.len() / 2, invalid.len() - 7] {
        invalid[index] = 0xff;
    }
    assert_eq!(detect_windowed_durable_bytes(&invalid), Ok(true));
    assert_eq!(
        detect_windowed_durable_text(&String::from_utf8_lossy(&invalid)),
        Ok(true)
    );
}

#[test]
fn a_finding_in_the_shared_overlap_counts_once_against_the_limit() {
    let secret_line = format!("token={AWS_KEY}");
    let window = secret_scanner::MAX_INPUT_BYTES;
    // Inside both windows and clear of both edge margins.
    let (text, offset) = text_with_line_at(
        window - WINDOW_OVERLAP_BYTES + 2 * EDGE_MARGIN_BYTES,
        &secret_line,
        window + window / 2,
    );
    assert!(offset + secret_line.len() + EDGE_MARGIN_BYTES < window);
    // One secret is several raw findings (a keyed rule and a provider rule over
    // the same bytes) but one detection, and the limit counts detections.
    let (single, _) = text_with_line_at(1024, &secret_line, 8 * 1024);
    assert!(redact_windowed_durable_text(&single, 1).is_ok());
    let redaction = redact_windowed_durable_text(&text, 1).unwrap();
    assert_eq!(redaction.detections.len(), 1, "{:?}", redaction.detections);
    assert_eq!(redaction.detections[0].offset, offset + "token=".len());
}

/// A text cut in two at any place, each half scanned with the other beside it,
/// reads as the text scanned whole. Only a cut inside a credential shows, by the
/// placeholder at the end of one half and at the start of the other.
#[test]
fn a_cut_leaves_no_part_of_a_credential_in_either_fragment() {
    let npm = npm_token();
    let key_line = "MIIEpAIBAAKCAQEA7bq2k0v9xR3sY1nQ4dJ6fH8zL2mW5cP0uT9eG7iK3oB1aV\n";
    let block = [
        "-----BEGIN RSA ",
        "PRIVATE KEY-----\n",
        key_line,
        key_line,
        "-----END RSA ",
        "PRIVATE KEY-----",
    ]
    .concat();
    for (credential, before, after) in [
        (npm.as_str(), "The deploy token is ", ", please rotate it."),
        (
            "hunter-two-hunter",
            "Run it with password=",
            " and π stays.",
        ),
        (block.as_str(), "This was pasted:\n", "\nand no more."),
    ] {
        let text = format!("{before}{credential}{after}");
        let whole = redact_durable_text(&text);
        let [detection] = whole.detections.as_slice() else {
            panic!("one credential: {:?}", whole.detections);
        };
        let span = detection.offset..detection.offset + detection.length;
        assert!(span.len() >= credential.len() / 2, "{before}");
        let (kept_before, kept_after) = (&text[..span.start], &text[span.end..]);
        let placeholder = &whole.text[span.start..whole.text.len() - kept_after.len()];
        for cut in (0..=text.len()).filter(|cut| text.is_char_boundary(*cut)) {
            let (left, right) = text.split_at(cut);
            let halves = [
                redact_durable_fragment("", left, right),
                redact_durable_fragment(left, right, ""),
            ];
            let times = if span.start < cut && cut < span.end {
                2
            } else {
                1
            };
            assert_eq!(
                halves.each_ref().map(|half| half.text.as_str()).concat(),
                format!("{kept_before}{}{kept_after}", placeholder.repeat(times)),
                "cut at {cut}"
            );
            let found: Vec<_> = halves.iter().flat_map(|half| &half.detections).collect();
            assert_eq!(found.len(), times, "cut at {cut}");
            assert!(
                found
                    .iter()
                    .all(|found| found.secret_type == detection.secret_type)
            );
        }
    }
}

/// A fragment that stands whole inside a credential is its placeholder, and the
/// text beside a fragment can be cut at the bound without a change to it.
#[test]
fn a_fragment_needs_no_more_than_its_bound_of_the_text_beside_it() {
    let npm = npm_token();
    let (head, rest) = npm.split_at(10);
    let (middle, end) = rest.split_at(10);
    assert_eq!(
        redact_durable_fragment(head, middle, end).text,
        "<NPM_TOKEN_REDACTED>"
    );
    let filler = "A plain line of prose.\n".repeat(8 * 1024);
    let lead = format!("{filler}The token is {head}");
    let tail = format!("{rest}, please rotate it.\n{filler}");
    let near = redact_durable_fragment(
        &lead[lead.len() - FRAGMENT_CONTEXT_BYTES..],
        middle,
        &tail[middle.len()..middle.len() + FRAGMENT_CONTEXT_BYTES],
    );
    assert_eq!(
        near,
        redact_durable_fragment(&lead, middle, &tail[middle.len()..])
    );
    assert_eq!(near.text, "<NPM_TOKEN_REDACTED>");
}

/// A value in quotes that goes on behind the end of `tail` has no closing quote that the scan could
/// see. It is withheld from its name on, as where its end is seen, and the text ahead of it stays.
#[test]
fn a_value_whose_quote_is_open_where_the_text_is_cut_is_withheld() {
    const FRAGMENT: usize = 16 * 1024;
    for words in ["plain words ", "plain wörds "] {
        for (name, sign, quote) in [
            ("{\"password\"", ": \"", "\""),
            ("api_key", " = '", "'"),
            ("{\"passphrase\"", ": \"", "\""),
            ("DB_PWD", "=\"", "\""),
        ] {
            let name = [name, sign].concat();
            let ahead = "A line ahead of it.\n".repeat(FRAGMENT / 20);
            let value = format!("{name}{}{quote}, and no more.\n", words.repeat(12_000));
            let scan = |text: &str| redact_durable_text(text).text;
            assert_eq!(scan(&value), "<REDACTED:secret>", "{name}");
            let cut = |at: usize| value.floor_char_boundary(at);
            for start in [0, FRAGMENT, 3 * FRAGMENT] {
                let (from, to) = (cut(start), cut(start + FRAGMENT));
                let tail = &value[to..cut(to + FRAGMENT_CONTEXT_BYTES)];
                assert!(!tail.contains(quote), "{name}");
                let withheld = redact_durable_fragment(&value[..from], &value[from..to], tail);
                assert_eq!(withheld.text, "<REDACTED:secret>", "{name} at {start}");
            }
            let tail = &value[..cut(FRAGMENT_CONTEXT_BYTES)];
            let before = redact_durable_fragment("", &ahead, tail);
            assert_eq!(before.text, ahead, "{name}");
            // A tail short of its bound ends with the message, so nothing closes the quote and it
            // opens no value.
            let (from, to) = (cut(3 * FRAGMENT), cut(4 * FRAGMENT));
            let tail = &value[to..cut(to + FRAGMENT)];
            let ended = redact_durable_fragment(&value[..from], &value[from..to], tail);
            assert_eq!(ended.text, value[from..to], "{name}");
        }
        // The name of a value that is no secret can hold `auth` as well.
        let bio = format!("\"author_bio\": \"{}", words.repeat(12_000));
        let (from, to) = (
            bio.floor_char_boundary(40_000),
            bio.floor_char_boundary(56_000),
        );
        let tail = &bio[to..bio.floor_char_boundary(to + FRAGMENT_CONTEXT_BYTES)];
        let kept = redact_durable_fragment(&bio[..from], &bio[from..to], tail);
        assert_eq!(kept.text, bio[from..to]);
    }
}

/// A candidate over the match limit withholds the fragments it reaches into and no other. One
/// whose end its reader did not find counts to the end of its line.
#[test]
fn an_overlong_candidate_beside_a_fragment_leaves_it_as_it_is() {
    let bio = format!("\"author_bio\": \"{}\"", "plain words ".repeat(2_900));
    assert_eq!(redact_durable_text(&bio).text, "<REDACTED:secret>");
    let text = &[
        "Deploy with password",
        "=",
        "hunter-two-hunter on Friday.\n",
    ]
    .concat();
    let redacted = redact_durable_text(text);
    assert_ne!(redacted.text, "<REDACTED:secret>");
    assert_eq!(redacted.detections.len(), 1);
    let (ahead, behind) = (format!("{bio},\n"), format!("\n{bio}"));
    assert_eq!(redact_durable_fragment(&ahead, text, "The end."), redacted);
    assert_eq!(
        redact_durable_fragment("A start.\n", text, &behind),
        redacted
    );
    assert_eq!(redact_durable_fragment(&ahead, text, &behind), redacted);
    let (head, rest) = bio.split_at(20_000);
    let (middle, end) = rest.split_at(10_000);
    assert_eq!(
        redact_durable_fragment(head, middle, end).text,
        "<REDACTED:secret>"
    );

    let line = "MIIEpAIBAAKCAQEA7bq2k0v9xR3sY1nQ4dJ6fH8zL2mW5cP0uT9eG7iK3oB1aV\n";
    let key = ["-----BEGIN RSA ", "PRIVATE KEY-----\n", &line.repeat(600)].concat();
    assert_eq!(
        redact_durable_fragment(&key, &line.repeat(4), &line.repeat(4)).text,
        "<REDACTED:secret>"
    );
}

/// The reader of an overlong word or quoted section stops ahead of its end. The lines behind it
/// are no part of it, nor are those behind an overlong key, so a fragment there stands as if
/// nothing were beside it.
#[test]
fn an_overlong_candidate_whose_end_is_not_read_leaves_the_lines_behind_it() {
    let text = &[
        "Deploy with password",
        "=",
        "hunter-two-hunter on Friday.\n",
    ]
    .concat();
    let redacted = redact_durable_text(text);
    assert_ne!(redacted.text, "<REDACTED:secret>");
    let line = "MIIEpAIBAAKCAQEA7bq2k0v9xR3sY1nQ4dJ6fH8zL2mW5cP0uT9eG7iK3oB1aV\n";
    let word = format!("deploy --password {}", "Ab3fGh1jKl".repeat(3_400));
    let section = format!("deploy --password \"{}\"", "a ".repeat(17_000));
    let key = [
        "-----BEGIN RSA ",
        "PRIVATE KEY-----\n",
        &line.repeat(600),
        "-----END RSA ",
        "PRIVATE KEY-----",
    ]
    .concat();
    for (name, candidate) in [("word", &word), ("section", &section), ("key", &key)] {
        let ahead = format!("{candidate}\nThat is all of it.\n");
        assert!(ahead.len() <= FRAGMENT_CONTEXT_BYTES, "{name}");
        assert_eq!(
            redact_durable_text(&ahead).text,
            "<REDACTED:secret>",
            "{name}: over the match limit"
        );
        assert_eq!(
            redact_durable_fragment(&ahead, text, ""),
            redacted,
            "{name}"
        );
    }
    for candidate in [&word, &section] {
        assert_eq!(
            redact_durable_fragment(candidate, " and the rest of its line\n", "").text,
            "<REDACTED:secret>"
        );
    }
}

/// A private key and Basic credentials are read to their end, whatever their length, so not even
/// what the user wrote directly behind one is withheld with it.
#[test]
fn a_sentence_directly_behind_an_overlong_value_that_was_read_to_its_end_stays() {
    let line = "MIIEpAIBAAKCAQEA7bq2k0v9xR3sY1nQ4dJ6fH8zL2mW5cP0uT9eG7iK3oB1aV\n";
    let key = ["-----BEGIN RSA ", "PRIVATE KEY-----\n", &line.repeat(600)].concat();
    let basic = ["Authorization: Basic ", &"Ab3fGh1jKl".repeat(3_400)].concat();
    for (value, text) in [
        (&key, "Please use staging for this and never prod\n"),
        (&basic, " and never on a Friday\n"),
    ] {
        assert_eq!(redact_durable_text(value).text, "<REDACTED:secret>");
        let behind = redact_durable_fragment(value, text, "");
        assert_eq!(behind.text, text);
        let (within, rest) = value.split_at(value.len() - 100);
        let across = redact_durable_fragment(within, &[rest, text].concat(), "");
        assert_eq!(across.text, "<REDACTED:secret>");
    }
}

/// What the scan of a fragment alone finds is withheld also where the text beside it moves the
/// search past it: a search over a row of names and values without a gap takes every second one.
#[test]
fn a_fragment_withholds_what_a_scan_of_it_alone_finds() {
    let row = "token= ".repeat(6);
    let text = &["token", "= ", "r9!vQ7zLm2\n"].concat();
    let alone = redact_durable_text(text);
    assert_eq!(alone.detections.len(), 1);
    for names in 0..=6 {
        let lead = &row[..7 * names];
        assert!(
            !redact_durable_fragment(lead, text, "The end.")
                .text
                .contains("r9!v"),
            "{names} names ahead"
        );
    }
}
