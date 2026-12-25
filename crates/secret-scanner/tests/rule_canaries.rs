use secret_scanner::{
    LimitExhausted, MAX_MATCH_BYTES, RuleSource, ScanLimits, ScanProfile, Scanner,
};

#[test]
fn provider_canaries_return_stable_rule_ids_and_value_spans() {
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let cases = [
        (
            "A3-0A1B2C-3D4E5F6G7H8-9I0J1-2K3L4-5M6N7",
            "1password-secret-key",
        ),
        (
            "AGE-SECRET-KEY-1QPZRY9X8GF2TVDW0S3JN54KHCE6MUA7LQPZRY9X8GF2TVDW0S3JN54KHCE",
            "age-secret-key",
        ),
    ];
    for (input, rule_id) in cases {
        assert_whole_input_is_the_value(&scanner, input, rule_id);
    }
}

/// Both letters the `facebook-page-access-token` character class accepts
/// still match; the embedded corpus spells that class in a different order
/// than the Gossip-rs corpus does.
#[test]
fn facebook_page_access_token_matches_both_prefix_letters() {
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let body = "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc6Hd0Jf5Gs8Aq1Te3Yu7Io2Pw9Dk4Lx6Zn0Bv5Cm8Fr1Gt3Hy7Ju2Kp9Lq4Mw6Nx0Oz5Pa8Rb1Sc3Td7Ue2Vf";
    assert_eq!(body.len(), 106);
    for prefix in ["EAAM", "EAAC"] {
        let input = format!("{prefix}{body}");
        assert_whole_input_is_the_value(&scanner, &input, "facebook-page-access-token");
    }
}

fn assert_whole_input_is_the_value(scanner: &Scanner, input: &str, rule_id: &str) {
    let report = scanner.scan(input).unwrap();
    let finding = report
        .findings
        .iter()
        .find(|finding| finding.rule_id == rule_id)
        .unwrap_or_else(|| panic!("missing canary rule {rule_id}"));
    assert_eq!(finding.rule_source, RuleSource::Upstream);
    assert_eq!(
        input.get(finding.value_span.start()..finding.value_span.end()),
        Some(input)
    );
}

#[test]
fn profile_and_finding_semantics_change_the_digest() {
    let conservative = Scanner::new(ScanProfile::Conservative).unwrap();
    let comprehensive = Scanner::new(ScanProfile::Comprehensive).unwrap();
    assert_ne!(
        conservative.semantic_digest(),
        comprehensive.semantic_digest()
    );
}

const GITLAB: &str = "magic-value-gitlab-token";
const GOOGLE: &str = "magic-value-google-oauth-token";
const NPM: &str = "magic-value-npm-token";

/// Where `rule_id` reports a value in `input`.
fn spans_of(scanner: &Scanner, input: &str, rule_id: &str) -> Vec<(usize, usize)> {
    let report = scanner.scan(input).unwrap();
    assert_eq!(report.limits_hit, None);
    report
        .findings
        .iter()
        .filter(|finding| finding.rule_id == rule_id)
        .map(|finding| (finding.value_span.start(), finding.value_span.end()))
        .collect()
}

const BODY: &str = "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc6Hd0Jf5";
const HEX: &str = "0a1b2c3d4e5f60718293a4b5c6d7e8f9";

/// Each GitLab family with the fewest characters its body has.
const GITLAB_FAMILIES: [(&str, usize); 13] = [
    ("glpat-", 20),
    ("gldt-", 20),
    ("glrt-", 20),
    ("glrtr-", 20),
    ("glft-", 20),
    ("glsoat-", 20),
    ("glffct-", 20),
    ("glwt-", 20),
    ("GR1348941", 20),
    ("glcbt-64_", 20),
    ("glimt-", 25),
    ("glagent-", 50),
    ("gloas-", 64),
];

/// Synthetic tokens of each shape the vendor rules know. They are assembled at
/// run time, so the source holds no credential-shaped literal.
fn vendor_tokens() -> Vec<(&'static str, String)> {
    let long = BODY.repeat(3);
    let mut tokens: Vec<_> = GITLAB_FAMILIES
        .iter()
        .flat_map(|(prefix, width)| [*width, width + 9].map(|length| (prefix, length)))
        .map(|(prefix, length)| (GITLAB, format!("{prefix}{}", &long[..length])))
        .collect();
    tokens.extend([
        (GITLAB, format!("glptt-{HEX}{}", &HEX[..8])),
        (GITLAB, format!("glpat-{}.0a1bcdefg", &BODY[..27])),
        (GITLAB, format!("glpat-{}.01.0a1bcdefg", &BODY[..27])),
        (GITLAB, format!("glrt-t1_{}.01.0a1bcdefg", &BODY[..27])),
        // The shortest body that begins as Google's do.
        (GOOGLE, format!("ya29.a0A{}", &BODY[..17])),
        (GOOGLE, format!("ya29.a0AfH6SMB{BODY}")),
        (GOOGLE, format!("ya29.c.b0Aaek{BODY}_-{BODY}")),
        // A run too long for a label of a host name, with no upper-case letter in it.
        (GOOGLE, format!("ya29.{}", &long.to_lowercase()[..64])),
        // Padding past the bytes the entropy floor reads.
        (
            GOOGLE,
            format!("ya29.c.b0Aaek{BODY}{}{BODY}", ".".repeat(300)),
        ),
        // The npm rule reads the last six characters as the checksum of the 30 before them.
        (
            NPM,
            ["npm_", "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat(),
        ),
    ]);
    tokens
}

/// Each token is reported whole, once, whatever stands before it and behind it:
/// words that clear a finding of the corpus rules, the letter of a serialized
/// line break, a long run of lower-case letters, and each mark of a sentence.
#[test]
fn a_bare_vendor_token_is_reported_whole_in_ordinary_text() {
    let lowercase = "a".repeat(600);
    let befores = [
        "",
        "The deploy token is ",
        "Our test token is ",
        "sha256: 0123456789abcdef *** ${TOKEN} https://example.com/ ",
        r#"{"note":"rotate\n"#,
        r"rotate\u000a",
        "[31m",
        "%0A",
        "_",
        &lowercase,
    ];
    let marks = [
        "",
        ".",
        ",",
        ":",
        "!",
        "?",
        ")",
        "]",
        "}",
        ">",
        "/",
        "|",
        "*",
        "&",
        "\\",
        "\\n",
        "。",
        "”",
        "\n",
        "\"",
        "'",
        "`",
        ";",
        " ",
        ". Rotate it.",
        ", please rotate it",
    ];
    for profile in [ScanProfile::Conservative, ScanProfile::Comprehensive] {
        let scanner = Scanner::new(profile).unwrap();
        for (rule_id, token) in vendor_tokens() {
            let sentences = befores.map(|before| (before, "."));
            let endings = marks.map(|mark| ("The deploy token is ", mark));
            for (before, mark) in sentences.into_iter().chain(endings) {
                let input = format!("{before}{token}{mark}");
                assert_eq!(
                    spans_of(&scanner, &input, rule_id),
                    [(before.len(), before.len() + token.len())],
                    "{profile:?}: {input}"
                );
            }
        }
    }
}

/// A name that only begins as a token does is none, one character under the width of each
/// family. Neither is a host name in any case of its letters, a file name or a slug of any length, or a
/// stand-in that repeats one character.
#[test]
fn a_name_with_the_prefix_of_a_vendor_token_is_not_reported() {
    let long = BODY.repeat(3);
    let npm = ["npm_", "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat();
    let mut names: Vec<_> = GITLAB_FAMILIES
        .iter()
        .map(|(prefix, width)| (GITLAB, format!("{prefix}{}", &long[..width - 1])))
        .collect();
    names.extend([
        (GITLAB, format!("glptt-{HEX}{}", &HEX[..7])),
        (GITLAB, "glagent-Production-cluster-eu-west-1".into()),
        (GITLAB, "feature/glimt-dashboard-export-v2".into()),
        (
            GITLAB,
            "bodo-glimt-2-1-rosenborg-match-highlights-and-table".into(),
        ),
        (GITLAB, "glpat-Rotation-2026-12-plan-for-admins".into()),
        (GITLAB, format!("glpat-{}", "x".repeat(20))),
        (GOOGLE, format!("ya29.a0A{}", &BODY[..16])),
        // The longest label a host name can have.
        (GOOGLE, format!("ya29.{}", &long[..63])),
        (GOOGLE, format!("ya29.{}", "x".repeat(64))),
        (
            GOOGLE,
            "ya29.storage-gateway-primary.example.internal".into(),
        ),
        (
            GOOGLE,
            "https://ya29.Storage-gateway-Primary-eu.example.internal/v1".into(),
        ),
        // A label that begins as a token does, and as long a one as a token.
        (
            GOOGLE,
            "https://ya29.a0AReleaseGatewayCanary2026.example.internal/health".into(),
        ),
        (GOOGLE, format!("wss://ya29.a0A{BODY}.internal:8443")),
        // An `@` in the path or in a later word is behind the end of the authority.
        (GOOGLE, format!("https://ya29.a0A{BODY}.internal/@ada")),
        (GOOGLE, format!("https://ya29.a0A{BODY}.internal or @ada")),
        (GOOGLE, "ya29.api.services.cluster.example.internal".into()),
        (
            GOOGLE,
            "Maya29.Presentation_Final_version_2026_export.pptx".into(),
        ),
        (
            GOOGLE,
            "priya29.First_Quarter_Report_reviewer@example.com".into(),
        ),
        (
            GOOGLE,
            "ya29.Release-notes-for-the-project-memory-and-session-restart-integration-tests.md"
                .into(),
        ),
        // Words that capitals join, and one stem of 64 letters or more in one case.
        (
            GOOGLE,
            "Maya29.ProjectMemory_SessionRestart_IntegrationTests_ReleaseNotes_FinalVersion.pptx"
                .into(),
        ),
        (
            GOOGLE,
            "Maya29.ProjectMemorySessionRestartIntegrationTestsReleaseNotesFinalVersionForReview.pptx"
                .into(),
        ),
        (
            GOOGLE,
            "ya29.projectmemorysessionrestartintegrationtestsreleasenotesfinalversionforreview.md"
                .into(),
        ),
        (NPM, npm[..npm.len() - 1].to_string()),
        (NPM, format!("{npm}A")),
        (NPM, format!("{npm}_NAME")),
        (NPM, npm.replace("0Zb5Hm", "0Zb5Hn")),
        (
            NPM,
            "npm_config_eidnara_registry_authentication_mode".into(),
        ),
    ]);
    for profile in [ScanProfile::Conservative, ScanProfile::Comprehensive] {
        let scanner = Scanner::new(profile).unwrap();
        for (rule_id, name) in &names {
            let input = format!("The name is {name}.");
            assert!(
                spans_of(&scanner, &input, rule_id).is_empty(),
                "{profile:?}: {input}"
            );
        }
    }
}

/// A Google token is no label of a host where it stands ahead of an `@`, also with a dot and a letter
/// between them, in a path or in a query, and a word behind its full stop makes no name of it.
#[test]
fn a_google_token_in_a_url_or_ahead_of_a_word_is_reported_whole() {
    for profile in [ScanProfile::Conservative, ScanProfile::Comprehensive] {
        let scanner = Scanner::new(profile).unwrap();
        for (_, token) in vendor_tokens()
            .into_iter()
            .filter(|(rule_id, _)| *rule_id == GOOGLE)
        {
            for (ahead, behind) in [
                ("https://", "@example.com/feed"),
                ("https://", ".x@example.com/feed"),
                ("https://example.com/", ".Then"),
                ("https://example.com/?t=", "&page=2"),
                ("It is ", ".Then rotate it"),
            ] {
                let input = format!("{ahead}{token}{behind}");
                assert_eq!(
                    spans_of(&scanner, &input, GOOGLE),
                    [(ahead.len(), ahead.len() + token.len())],
                    "{profile:?}: {input}"
                );
            }
        }
    }
}

/// A host has no label of more than 63 characters, and a file has an extension. A Google token of
/// that length is reported directly behind `://`, and so is one of letters in a single case that has
/// no extension behind it. The end of an authority is looked for in 256 bytes.
#[test]
fn a_google_token_too_long_for_a_host_or_with_no_extension_is_reported_whole() {
    let label = |length: usize| format!("ya29.a0A{}", &BODY.repeat(3)[..length - 3]);
    let letters = format!("ya29.{}", "qwzxkvjtrplhgfdnbscymuae".repeat(3));
    let port = |length: usize| format!(".internal:{}", "0".repeat(length - 10));
    for profile in [ScanProfile::Conservative, ScanProfile::Comprehensive] {
        let scanner = Scanner::new(profile).unwrap();
        for (ahead, token, behind, found) in [
            ("https://", label(63), ".internal/feed".into(), false),
            ("https://", label(64), ".internal/feed".into(), true),
            ("https://", label(63), port(256), false),
            ("https://", label(63), port(257), true),
            ("It is ", letters.clone(), ", rotate it".into(), true),
            ("It is ", letters.clone(), ".".into(), true),
            ("It is ", letters.clone(), ".md".into(), false),
        ] {
            let input = format!("{ahead}{token}{behind}");
            let whole = (ahead.len(), ahead.len() + token.len());
            let expected = if found { vec![whole] } else { vec![] };
            assert_eq!(
                spans_of(&scanner, &input, GOOGLE),
                expected,
                "{profile:?}: {input}"
            );
        }
    }
}

/// An underscore that closes italics ends the nine characters of a routable GitLab token, with a
/// version ahead of them or without. With a letter or a digit behind them they are a word, and
/// the token ends ahead of its first dot.
#[test]
fn a_routable_gitlab_token_ends_at_its_ninth_character() {
    for profile in [ScanProfile::Conservative, ScanProfile::Comprehensive] {
        let scanner = Scanner::new(profile).unwrap();
        for (family, version) in [
            ("glpat-", ".01"),
            ("glpat-", ""),
            ("gldt-", ""),
            ("glft-", ".01"),
        ] {
            let body = format!("{family}{}", &BODY[..27]);
            let token = format!("{body}{version}.0a1bcdefg");
            for (behind, end) in [
                ("_ for now", token.len()),
                ("_", token.len()),
                ("_.", token.len()),
                ("*", token.len()),
                ("_x", body.len()),
                ("_7", body.len()),
                ("h", body.len()),
            ] {
                let input = format!("_{token}{behind}");
                assert_eq!(
                    spans_of(&scanner, &input, GITLAB),
                    [(1, 1 + end)],
                    "{profile:?}: {input}"
                );
            }
        }
    }
}

/// A word behind the dot of a GitLab token is no part of it, unless it is the
/// nine characters that end a routable token.
#[test]
fn a_word_behind_the_dot_of_a_gitlab_token_stays() {
    let scanner = Scanner::new(ScanProfile::Conservative).unwrap();
    for (length, word) in [(20, "yesterday"), (27, "development"), (27, "it")] {
        let token = format!("glpat-{}", &BODY[..length]);
        assert_eq!(
            spans_of(&scanner, &format!("{token}.{word} we rotate"), GITLAB),
            [(0, token.len())],
            "{word}"
        );
    }
}

/// The marks of italics are no part of a token, and serialized lines end one and begin the next.
#[test]
fn a_token_in_italics_or_on_a_serialized_line_is_reported_alone() {
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let npm = ["npm_", "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat();
    let stripe = ["sk_live_", "Ab3dE5fGh7Jk9Lm2Np4Qr6St"].concat();
    for (rule_id, token) in [
        (NPM, &npm),
        ("npm-access-token", &npm),
        ("stripe-access-token", &stripe),
    ] {
        let end = token.len();
        assert_eq!(
            spans_of(&scanner, &format!("_{token}_ for now"), rule_id),
            [(1, 1 + end)],
            "{rule_id}"
        );
        assert_eq!(
            spans_of(&scanner, &format!(r"\n{token}\n{token}\n"), rule_id),
            [(2, 2 + end), (4 + end, 4 + 2 * end)],
            "{rule_id}"
        );
    }
}

/// An escape can end in a letter itself: the backspace and the form feed of JSON, a color of any
/// length, and what `grep` puts behind its color. A token behind one is found alone, and a letter
/// that is no escape goes on with a name.
#[test]
fn a_token_behind_an_escape_that_ends_in_a_letter_is_reported_alone() {
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let stripe = ["sk_live_", "Ab3dE5fGh7Jk9Lm2Np4Qr6St"].concat();
    let found = |ahead: &str| {
        let text = format!("line{ahead}{stripe} and more");
        spans_of(&scanner, &text, "stripe-access-token")
    };
    for ahead in [
        r"\b",
        r"\f",
        r"\n",
        "\x1b[m",
        "\x1b[31m",
        "\x1b[1;38;5;186m",
        "\x1b[38;2;16;32;48m",
        "\x1b[1;38;2;16;32;48;48;2;200;210;220m",
        "\x1b[38:2::16:32:48m",
        "\x1b[01;31m\x1b[K",
    ] {
        let start = "line".len() + ahead.len();
        assert_eq!(found(ahead), [(start, start + stripe.len())], "{ahead:?}");
    }
    for ahead in ["b", "f", "31m", "K", r"\x0a"] {
        assert!(found(ahead).is_empty(), "{ahead:?}");
    }
}

/// A SendGrid token can end, by the wider edges, at the full stop inside the next one. That one is
/// found whole ahead of a comma as well, where the corpus has no ending: behind a run that fails
/// the entropy floor of the rule, and behind one that passes it.
#[test]
fn a_token_that_begins_inside_another_match_is_found_whole() {
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let token = [
        "SG",
        "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc",
        "Hd0Jf5Gs6Tk2Pq9Wz3Lx7Mv1Bn4Cr8Dy5Fh0Jt6KuEi",
    ]
    .join(".");
    for run in ["A".repeat(40), "q8Zt3Kp1Lm9Xw2Vb7Ny4".repeat(2)] {
        for behind in [", now", " now"] {
            let ahead = format!("use SG.{run}.");
            let text = format!("{ahead}{token}{behind}");
            let whole = (ahead.len(), ahead.len() + token.len());
            assert!(
                spans_of(&scanner, &text, "sendgrid-api-token").contains(&whole),
                "{text}"
            );
        }
    }
}

/// The search behind a token reads it once more, and each time is charged. The wider edges alone make
/// both matches here, and the text holds an anchor of no other rule. It is charged seven times:
/// when the rules are chosen, for each of the two searches, and for the words around each match and
/// the keyword in them.
#[test]
fn each_token_between_the_wider_edges_is_charged_once_more() {
    let token = [
        "SG",
        "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc",
        "Hd0Jf5Gs6Tk2Pq9Wz3Lx7Mv1Bn4Cr8Dy5Fh0Jt6KuEi",
    ]
    .join(".");
    let ahead = format!("use SG.{}.", "q8Zt3Kp1Lm9Xw2Vb7Ny4".repeat(2));
    let text = format!("{ahead}{token}, now");
    let scan = |max_work_bytes: usize| {
        let limits = ScanLimits {
            max_work_bytes,
            ..ScanLimits::default()
        };
        let scanner = Scanner::with_limits(ScanProfile::Comprehensive, limits).unwrap();
        scanner.scan(&text).unwrap()
    };
    let cost = 7 * text.len() + 2 * token.len();

    assert_eq!(scan(cost - 1).limits_hit, Some(LimitExhausted::Work));
    let report = scan(cost);
    assert_eq!(report.limits_hit, None);
    let spans: Vec<_> = report
        .findings
        .iter()
        .map(|finding| (finding.value_span.start(), finding.value_span.end()))
        .collect();
    assert_eq!(
        spans,
        [4, ahead.len()].map(|start| (start, start + token.len()))
    );
}

/// Programs encode to runs in which `EAAA`, the beginning of a Square token, stands by chance. A
/// match that only the wider edges make, with 256 characters of the run or more on either side, is
/// left alone. The same letters in a sentence or in a URL are a token, also between two digests in
/// a path.
#[test]
fn a_match_inside_a_run_of_base64_is_left_alone() {
    const SQUARE: &str = "square-access-token";
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let token = ["EAAA", "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc6Hd0Jf5"].concat();
    let run = |length: usize| "f0VMRgIB+QAA/wBk".repeat(16)[..length].to_string();
    let digest = HEX.repeat(2);
    let (path, rest) = (
        format!("https://example.com/{digest}/"),
        format!("/{digest}"),
    );
    for (before, behind) in [("+", "+"), ("/", "/"), ("+", "/")] {
        let text = format!("{}{before}{token}{behind}{}", run(255), run(255));
        assert!(spans_of(&scanner, &text, SQUARE).is_empty(), "{text}");
        for (ahead, rest) in [(254, 255), (255, 254)] {
            let text = format!("{}{before}{token}{behind}{}", run(ahead), run(rest));
            let start = ahead + 1;
            assert_eq!(
                spans_of(&scanner, &text, SQUARE),
                [(start, start + token.len())],
                "{text}"
            );
        }
    }
    for (ahead, behind) in [
        ("Our token is ", ", rotate it"),
        ("https://example.com/hook/", "/run?wait=1"),
        ("https://example.com/hook?key=", "&wait=1"),
        (path.as_str(), rest.as_str()),
    ] {
        let text = format!("{ahead}{token}{behind}");
        assert_eq!(
            spans_of(&scanner, &text, SQUARE),
            [(ahead.len(), ahead.len() + token.len())],
            "{text}"
        );
    }
}

/// The run of base64 is a reason for the rule of Square's tokens alone. A token of another rule in
/// the same place is reported, here one that the corpus's own pattern does not find either.
#[test]
fn a_token_of_another_rule_inside_a_run_of_base64_is_reported() {
    const FACEBOOK: &str = "facebook-page-access-token";
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let token = [
        "EAAM",
        "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc6Hd0Jf5Gs8Aq1Te3Yu7Io2Pw9Dk4Lx6",
        "Zn0Bv5Cm8Fr1Gt3Hy7Ju2Kp9Lq4Mw6Nx0Oz5Pa8Rb1Sc3Td7Ue2Vf",
    ]
    .concat();
    let run = "f0VMRgIB+QAA/wBk".repeat(16);
    for (before, behind) in [("+", "+"), ("/", "/"), ("+", "/")] {
        let text = format!("{run}{before}{token}{behind}{run}");
        let start = run.len() + 1;
        assert_eq!(
            spans_of(&scanner, &text, FACEBOOK),
            [(start, start + token.len())],
            "{text}"
        );
        let earlier = scanner.scan_earlier(&text).unwrap().findings;
        assert!(
            earlier.iter().all(|finding| finding.rule_id != FACEBOOK),
            "{earlier:?}"
        );
    }
}

/// A stand-in from a manual and a function with the prefix of a token read as names. Where only
/// the wider edges end them they stay, in any words. Where the corpus ends them they are found, as
/// the build before found them.
#[test]
fn a_name_that_only_the_wider_edges_end_is_left_alone() {
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    for text in [
        "Use the key sk_test_yourownkeygoeshere, then run the suite.",
        "adapters.sk_test_serialization.run()",
    ] {
        let report = scanner.scan(text).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }
    let text = "Call sk_test_serialization now";
    let before = scanner.scan_earlier(text).unwrap().findings;
    assert_eq!(before.len(), 1);
    assert_eq!(scanner.scan(text).unwrap().findings, before);
}

/// The first two parts of a Stripe key are its beginning, so its body alone tells it from a name.
/// One in a single case is reported from 21 letters on, whatever ends it. A shorter one is taken
/// for a word where only the wider edges end it.
#[test]
fn a_stripe_key_in_a_single_case_is_no_name() {
    const STRIPE: &str = "stripe-access-token";
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let body = "QWZXKVJTRPLHGFDNBSCYMUAE";
    for body in [body.to_string(), body.to_lowercase()] {
        for (length, behind, found) in [
            (24, " ", true),
            (24, ",", true),
            (21, ",", true),
            (20, ",", false),
            (20, " ", true),
        ] {
            let key = format!("sk_live_{}", &body[..length]);
            let text = format!("Call {key}{behind} then stop");
            let expected = if found {
                vec![(5, 5 + key.len())]
            } else {
                vec![]
            };
            assert_eq!(spans_of(&scanner, &text, STRIPE), expected, "{text}");
        }
    }
}

/// A match over the limit is not read, so it is reported as skipped, also where its token would be
/// left alone as a name. The edge here is a terminal color of that length.
#[test]
fn a_name_behind_an_edge_over_the_limit_is_reported_as_skipped() {
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let limits_hit = |numbers: usize| {
        let color = format!("\x1b[{}0m", "0;".repeat(numbers));
        let report = scanner
            .scan(&format!("adapters{color}sk_test_serialization.run()"))
            .unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
        report.limits_hit
    };
    assert_eq!(limits_hit(8), None);
    assert_eq!(limits_hit(MAX_MATCH_BYTES / 2), Some(LimitExhausted::Match));
}

/// The checksum decides for the npm rule of the overlay, and no name has the right one. So a
/// hyphen ends its token, where the rules without a checksum take one for a part of a name.
#[test]
fn a_hyphen_behind_an_npm_token_leaves_it_a_token() {
    let npm = ["npm_", "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat();
    let wrong = npm.replace("0Zb5Hm", "0Zb5Hn");
    for profile in [ScanProfile::Conservative, ScanProfile::Comprehensive] {
        let scanner = Scanner::new(profile).unwrap();
        assert_eq!(
            spans_of(&scanner, &format!("{npm}-old"), NPM),
            [(0, npm.len())]
        );
        assert!(spans_of(&scanner, &format!("{wrong}-old"), NPM).is_empty());
    }
}

/// Vendors' tokens that only a rule of the corpus or its mirror in the overlay knows, each
/// with the rule. They are assembled at run time.
fn corpus_tokens() -> Vec<(&'static str, String)> {
    // The last six characters are the checksum of the 30 before them.
    let github = ["ghp_", "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat();
    let slack = [
        "xoxb-",
        "123456789012-1234567890123",
        "-Ab3dE5fGh7Jk9Lm2Np4Qr6Sv",
    ]
    .concat();
    vec![
        ("github-pat", github.clone()),
        ("magic-github-token", github),
        ("slack-bot-token", slack.clone()),
        ("magic-slack-token", slack),
        (
            "stripe-access-token",
            ["sk_live_", "Ab3dE5fGh7Jk9Lm2Np4Qr6St"].concat(),
        ),
        ("aws-access-token", ["AKIAQ7R3", "XM2ZT5WN6PBC"].concat()),
        (
            "shopify-access-token",
            ["shpat_", "0a1b2c3d4e5f60718293a4b5c6d7e8f9"].concat(),
        ),
    ]
}

/// The words around a token do not clear a finding of a rule that knows the token by its own
/// shape, and the build before this one let them.
#[test]
fn words_around_a_vendor_token_do_not_clear_it() {
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let found = |report: secret_scanner::ScanReport, rule_id: &str| {
        report
            .findings
            .iter()
            .any(|finding| finding.rule_id == rule_id)
    };
    for (rule_id, token) in corpus_tokens() {
        let plain = format!("Deploy with {token} now");
        assert!(found(scanner.scan(&plain).unwrap(), rule_id), "{plain}");
        assert!(
            found(scanner.scan_earlier(&plain).unwrap(), rule_id),
            "{plain}"
        );
        for around in [
            format!("Our test token is {token} until Friday"),
            format!("Not *** but {token} is used"),
            format!("Set ${{TOKEN}} to {token} first"),
            format!("See https://example.com/ and {token} there"),
        ] {
            assert!(found(scanner.scan(&around).unwrap(), rule_id), "{around}");
            assert!(
                !found(scanner.scan_earlier(&around).unwrap(), rule_id),
                "{around}"
            );
        }
    }
}

/// A rule that matches a public value still asks for the words around it: the beginning that
/// all short-lived Bedrock keys share, and Flutterwave's public key. The secret key beside the
/// same words is found.
#[test]
fn words_around_a_public_value_still_clear_it() {
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let bedrock = ["bedrock-api-key-", "YmVkcm9jay5hb", "WF6b25hd3MuY29t"].concat();
    let flutterwave = |kind: &str| format!("FLW{kind}_TEST-{HEX}-X");
    let beside_test = |value: &str| format!("Our test token is {value} until Friday");
    for (rule_id, value) in [
        ("aws-amazon-bedrock-api-key-short-lived", bedrock),
        ("flutterwave-public-key", flutterwave("PUBK")),
    ] {
        let plain = format!("Deploy with {value} now");
        assert_eq!(spans_of(&scanner, &plain, rule_id).len(), 1, "{plain}");
        let report = scanner.scan(&beside_test(&value)).unwrap();
        assert!(report.findings.is_empty(), "{:?}", report.findings);
    }
    let secret = beside_test(&flutterwave("SECK"));
    assert_eq!(
        spans_of(&scanner, &secret, "flutterwave-secret-key").len(),
        1,
        "{secret}"
    );
}

/// The scan of the build before this one knows neither the rules this build adds nor a
/// token of the corpus before a comma.
#[test]
fn the_earlier_scan_leaves_out_what_this_build_adds() {
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    for (rule_id, token) in vendor_tokens() {
        let report = scanner
            .scan_earlier(&format!("Deploy with {token} now"))
            .unwrap();
        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.rule_id != rule_id)
        );
    }
    let stripe = ["sk_live_", "Ab3dE5fGh7Jk9Lm2Np4Qr6St"].concat();
    let text = format!("Deploy with {stripe}, please");
    assert_eq!(
        spans_of(&scanner, &text, "stripe-access-token"),
        [(12, 12 + stripe.len())]
    );
    assert!(scanner.scan_earlier(&text).unwrap().findings.is_empty());
}

/// A value that is a known placeholder is none in any words, and the rule that reads a
/// command line still asks what stands in it.
#[test]
fn a_placeholder_is_still_no_token() {
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    let placeholder = "Deploy with AKIAIOSFODNN7EXAMPLE now";
    assert!(scanner.scan(placeholder).unwrap().findings.is_empty());
    let command = r#"curl -H "Authorization: Bearer ${API_TOKEN}" https://api.example.com/v1"#;
    assert!(spans_of(&scanner, command, "curl-auth-header").is_empty());
}
