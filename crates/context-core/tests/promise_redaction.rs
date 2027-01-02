//! The promise on stored text that `docs/promises.md` quotes, and nothing else. `promises.json` names each test here as
//! a rule, and each file of `promise_redaction_faults/` is a wrong edit that one of them has to refuse. What else the
//! README says of the scan stands in `readme_secret_kinds.rs`. Every value is made up and joined at run time, so no line
//! holds a key.

use context_core::redaction::{MAX_REDACTABLE_BYTES, redact_durable_text};

fn body(length: usize) -> String {
    "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc6Hd0Jf5Gs8".repeat(3)[..length].to_owned()
}

/// Whether eight characters in a row of `secret` stand in `stored`. The public form of a key, such as `sk-ant-`, is no
/// part of its secret, and a mark may show it.
fn holds_a_part(stored: &str, secret: &str) -> bool {
    assert!(secret.is_ascii() && secret.len() >= 8);
    (8..=secret.len()).any(|end| stored.contains(&secret[end - 8..end]))
}

/// The kinds are those that the page names, each in a usual form. Shopify stands for the makers that go without a name.
/// The form of a mark is no part of the promise, so any one will do that holds no part of the secret.
#[test]
fn a_secret_of_a_known_shape_is_stored_as_a_mark() {
    // The last six characters are the checksum of the 30 before them, which the rules for GitHub and npm read.
    let summed = ["A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat();
    let openai = ["sk-proj-{}", "T3Blbk", "FJ", "{}"].concat();
    let slack = ["xoxb", "123456789012", "210987654321", "{}"].join("-");
    let letters = ["QwErTyUiOpAsDfGhJ", "kLzXcVbNmQwErTyUi"].concat();
    let hex = "0a1b2c3d4e5f60718293a4b5c6d7e8f9".repeat(2);
    let header = ["-----BEGIN ", "PRIVATE KEY-----\n{}"].concat();
    // The kind, the text around the secret, and the secret. Each letter ahead of the key of Stripe has two bytes.
    for (kind, text, secret) in [
        ("Anthropic", "sk-ant-api03-{}AA", body(93)),
        ("OpenAI", &openai, body(74)),
        ("Hugging Face", "hf_{}", letters),
        ("GitHub", "ghp_{}", summed.clone()),
        ("GitLab", "glpat-{}", body(20)),
        ("npm", "npm_{}", summed),
        ("Google", "AIza{}", body(35)),
        ("Slack", &slack, body(24)),
        ("Stripe", "ключ для ночной загрузки sk_live_{}", body(24)),
        ("SendGrid", "SG.{}", format!("{}.{}", body(22), body(43))),
        ("DigitalOcean", "dop_v1_{}", hex.clone()),
        ("Shopify", "shpat_{}", hex[..32].to_owned()),
        ("AWS", "AKIA{}", "Q7ZT3KP2LM4XW2VB".to_owned()),
        ("bearer token", "Authorization: Bearer {}", body(30)),
        ("private key", &header, body(64)),
        ("URL password", "db://app:{}@db.internal/app", body(12)),
        ("key=", "key={}", body(24)),
        ("token:", "token: {}", body(24)),
        ("password=", "password={}", body(12)),
    ] {
        let text = format!("Use {text} for the upload job.");
        let stored = redact_durable_text(&text.replace("{}", &secret)).text;
        assert!(!holds_a_part(&stored, &secret), "{kind}");
        assert!(stored.starts_with("Use ") && stored.ends_with(" for the upload job."));
    }
}

/// One rule of the scan alone knows each of the three, so each finding that is lost leaves its secret in the text.
#[test]
fn each_secret_of_a_text_that_holds_three_is_stored_as_a_mark() {
    let hex = "0a1b2c3d4e5f60718293a4b5c6d7e8f9".repeat(2);
    let secrets = [format!("{}.{}", body(22), body(43)), body(24), hex];
    let [sendgrid, stripe, digitalocean] = &secrets;
    let text = format!("SG.{sendgrid} and sk_live_{stripe} and dop_v1_{digitalocean}");
    let stored = redact_durable_text(&text).text;
    assert!(!secrets.iter().any(|secret| holds_a_part(&stored, secret)));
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
    let (secret, filler) = (body(93), "x".repeat(MAX_REDACTABLE_BYTES));
    let text = format!("sk-ant-api03-{secret}AA {filler} sk-ant-api03-{secret}AA");
    assert!(!holds_a_part(&redact_durable_text(&text).text, &secret));
}
