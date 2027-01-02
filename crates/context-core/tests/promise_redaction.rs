//! The promise on stored text that `docs/promises.md` quotes, and nothing else. `promises.json` names each test here as
//! a rule, and each file of `promise_redaction_faults/` is a wrong edit that one of them has to refuse. What else the
//! README says of the scan stands in `readme_secret_kinds.rs`. Every value is made up and joined at run time, so no line
//! holds a key.

use context_core::redaction::{MAX_REDACTABLE_BYTES, redact_durable_text};

fn body(length: usize) -> String {
    "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc6Hd0Jf5Gs8".repeat(3)[..length].to_owned()
}

/// The kinds are those that the page names, each in a usual form. Shopify stands for the makers that go without a name.
/// The name of a mark is no part of the promise, so any one will do.
#[test]
fn a_secret_of_a_known_shape_is_stored_as_a_mark() {
    // The last six characters are the checksum of the 30 before them, which the rules for GitHub and npm read.
    let summed = ["A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat();
    let openai = ["sk-proj-", &body(74), "T3Blbk", "FJ", &body(74)].concat();
    let slack = ["xoxb", "123456789012", "210987654321", &body(24)].join("-");
    let letters = ["QwErTyUiOpAsDfGhJ", "kLzXcVbNmQwErTyUi"].concat();
    let hex = "0a1b2c3d4e5f60718293a4b5c6d7e8f9".repeat(2);
    let header = ["-----BEGIN ", "PRIVATE KEY-----\n{}"].concat();
    // The kind, the text around the value, and the value.
    for (kind, text, value) in [
        ("Anthropic", "{}", format!("sk-ant-api03-{}AA", body(93))),
        ("OpenAI", "{}", openai),
        ("Hugging Face", "{}", format!("hf_{letters}")),
        ("GitHub", "{}", format!("ghp_{summed}")),
        ("GitLab", "{}", format!("glpat-{}", body(20))),
        ("npm", "{}", format!("npm_{summed}")),
        ("Google", "{}", format!("AIza{}", body(35))),
        ("Slack", "{}", slack),
        ("Stripe", "{}", format!("sk_live_{}", body(24))),
        ("SendGrid", "{}", format!("SG.{}.{}", body(22), body(43))),
        ("DigitalOcean", "{}", format!("dop_v1_{hex}")),
        ("Shopify", "{}", format!("shpat_{}", &hex[..32])),
        ("AWS", "{}", ["AKIA", "Q7ZT3KP2LM4XW2VB"].concat()),
        ("bearer token", "Authorization: Bearer {}", body(30)),
        ("private key", &header, body(64)),
        ("URL password", "db://app:{}@db.internal/app", body(12)),
        ("key=", "key={}", body(24)),
        ("token:", "token: {}", body(24)),
        ("password=", "password={}", body(12)),
    ] {
        let text = format!("Use {text} for the upload job.");
        let (ahead, behind) = text.split_once("{}").unwrap();
        let stored = redact_durable_text(&[ahead, &value, behind].concat()).text;
        let name = (stored.strip_prefix(ahead))
            .and_then(|rest| rest.strip_suffix(behind))
            .and_then(|mark| mark.strip_prefix('<')?.strip_suffix('>'));
        assert!(name.is_some_and(|name| !name.contains('>')), "{kind}");
        assert!(!stored.contains(&value), "{kind} inside its mark");
    }
}

/// One rule of the scan alone knows each of the three, so each finding that is lost leaves its secret in the text.
#[test]
fn each_secret_of_a_text_that_holds_three_is_stored_as_a_mark() {
    let secrets = [
        format!("SG.{}.{}", body(22), body(43)),
        format!("sk_live_{}", body(24)),
        format!("dop_v1_{}", "0a1b2c3d4e5f60718293a4b5c6d7e8f9".repeat(2)),
    ];
    let stored = redact_durable_text(&secrets.join(" and ")).text;
    for secret in &secrets {
        assert!(!stored.contains(secret));
    }
    assert_eq!(stored.matches("> and <").count(), 2);
}

/// No maker gives a key of the first form, so no rule for a maker's keys comes to know it. The page says of the other two,
/// a client secret of Google and a webhook secret of Stripe, that they are stored word for word.
#[test]
fn a_key_of_an_unknown_shape_is_stored_as_it_stands() {
    for (form, length) in [("lantern-", 32), ("GOCSPX-", 28), ("whsec_", 32)] {
        let text = format!("Sign in with {form}{}.", body(length));
        assert_eq!(redact_durable_text(&text).text, text);
    }
}

/// The scan gives up on a text that is longer than it can inspect.
#[test]
fn a_secret_in_a_text_that_the_scan_gives_up_on_is_not_stored() {
    let value = format!("sk-ant-api03-{}AA", body(93));
    let text = format!("{value} {}", "x".repeat(MAX_REDACTABLE_BYTES));
    assert!(!redact_durable_text(&text).text.contains(&value));
}
