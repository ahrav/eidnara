//! The kinds of secret that the README's paragraph on the one local store names, each with the scan's rules that take it.
//! A kind stands in that paragraph as its row shows it taken, so a rule that is new in either file belongs to a row or to
//! [`UNNAMED`]. Every value is made up and joined at run time, so no line holds a key.

use context_core::redaction::redact_durable_text;
use secret_scanner::{ScanProfile, Scanner};

/// One row a kind: its name, the mark of each of its samples below, and the rules that take such a value.
const KINDS: &str = "
Anthropic | <ANTHROPIC_API_KEY_REDACTED> | anthropic-admin-api-key anthropic-api-key magic-anthropic-api-key
OpenAI | <OPENAI_API_KEY_REDACTED> | openai-api-key magic-openai-api-key
Hugging Face | <HUGGINGFACE_TOKEN_REDACTED> | huggingface-access-token huggingface-organization-api-token \
    magic-huggingface-token
GitHub | <GITHUB_TOKEN_REDACTED> | github-app-token github-fine-grained-pat github-oauth github-pat \
    github-refresh-token magic-github-pat magic-github-token
GitLab | <GITLAB_TOKEN_REDACTED> | gitlab-cicd-job-token gitlab-deploy-token gitlab-feature-flag-client-token \
    gitlab-feed-token gitlab-incoming-mail-token gitlab-kubernetes-agent-token gitlab-oauth-app-secret gitlab-pat \
    gitlab-pat-routable gitlab-ptt gitlab-rrt gitlab-runner-authentication-token gitlab-scim-token \
    gitlab-runner-authentication-token-routable magic-value-gitlab-token
npm | <NPM_TOKEN_REDACTED> | npm-access-token magic-value-npm-token
Google | <GOOGLE_API_KEY_REDACTED> | gcp-api-key magic-google-api-key magic-value-google-oauth-token
Slack | <SLACK_TOKEN_REDACTED> | slack-app-token slack-bot-token slack-config-access-token \
    slack-config-refresh-token slack-legacy-bot-token slack-legacy-token slack-legacy-workspace-token \
    slack-user-token magic-slack-token
Stripe | <REDACTED:secret> | stripe-access-token
SendGrid | <REDACTED:secret> | sendgrid-api-token
DigitalOcean | <REDACTED:secret> | digitalocean-access-token digitalocean-pat digitalocean-refresh-token
Shopify | <REDACTED:secret> | shopify-access-token shopify-custom-access-token \
    shopify-private-app-access-token shopify-shared-secret
AWS access key ID | <AWS_ACCESS_KEY_ID_REDACTED> | aws-access-token magic-aws-access-key-id
bearer token | <REDACTED:bearer> | magic-bearer-token
private key | <REDACTED:private_key> | private-key magic-value-private-key-body
URL password | <REDACTED:url_password> | magic-value-url-userinfo
named value | <REDACTED:key> <REDACTED:token> <REDACTED:password> | generic-api-key magic-keyed-assignment \
    magic-keyed-assignment-double-quoted magic-keyed-assignment-single-quoted magic-keyed-double-quoted \
    magic-keyed-double-single magic-keyed-single-double magic-keyed-single-quoted magic-value-digits \
    magic-value-digits-quoted magic-value-field magic-value-passphrase-assignment magic-value-passphrase-digits \
    magic-value-passphrase-field magic-value-passphrase-quoted magic-value-password-assignment \
    magic-value-pwd-assignment
named value, cut off | <REDACTED:password> | magic-value-open-quoted";

/// The other rules: those of another maker, and forms that are no key of a named one, such as a cookie or a webhook.
const UNNAMED: &str = "
1password-secret-key 1password-service-account-token adafruit-api-key adobe-client-id adobe-client-secret age-secret-key
airtable-api-key airtable-personnal-access-token algolia-api-key alibaba-access-key-id alibaba-secret-key
artifactory-api-key artifactory-reference-token asana-client-id asana-client-secret atlassian-api-token
authress-service-client-access-key aws-amazon-bedrock-api-key-long-lived aws-amazon-bedrock-api-key-short-lived
azure-ad-client-secret beamer-api-token bitbucket-client-id bitbucket-client-secret bittrex-access-key
bittrex-secret-key cisco-meraki-api-key clickhouse-cloud-api-secret-key clojars-api-token cloudflare-api-key
cloudflare-global-api-key cloudflare-origin-ca-key codecov-access-token cohere-api-token coinbase-access-token
confluent-access-token confluent-secret-key contentful-delivery-api-token curl-auth-header curl-auth-user
databricks-api-token datadog-access-token defined-networking-api-token discord-api-token discord-client-id
discord-client-secret doppler-api-token droneci-access-token dropbox-api-token dropbox-long-lived-api-token
dropbox-short-lived-api-token duffel-api-token dynatrace-api-token easypost-api-token easypost-test-api-token
etsy-access-token facebook-access-token facebook-page-access-token facebook-secret fastly-api-token finicity-api-token
finicity-client-secret finnhub-access-token flickr-access-token flutterwave-encryption-key flutterwave-public-key
flutterwave-secret-key flyio-access-token frameio-api-token freemius-secret-key freshbooks-access-token
gitlab-session-cookie gitter-access-token gocardless-api-token grafana-api-key grafana-cloud-api-token
grafana-service-account-token harness-api-key hashicorp-tf-api-token hashicorp-tf-password heroku-api-key
heroku-api-key-v2 hubspot-api-key infracost-api-token intercom-api-key intra42-client-secret jfrog-api-key
jfrog-identity-token jwt jwt-base64 kraken-access-token kubernetes-secret-yaml kucoin-access-token kucoin-secret-key
launchdarkly-access-token linear-api-key linear-client-secret linkedin-client-id linkedin-client-secret lob-api-key
lob-pub-api-key looker-client-id looker-client-secret magic-jwt magic-value-basic-authorization
magic-value-client-attached magic-value-client-option magic-value-option magic-value-passphrase-option mailchimp-api-key
mailgun-private-api-token mailgun-pub-key mailgun-signing-key mapbox-api-token mattermost-access-token
maxmind-license-key messagebird-api-token messagebird-client-id microsoft-teams-webhook netlify-access-token
new-relic-browser-api-token new-relic-insert-key new-relic-user-api-id new-relic-user-api-key notion-api-token
nuget-config-password nytimes-access-token octopus-deploy-api-key okta-access-token openshift-user-token
perplexity-api-key pkcs12-file plaid-api-token plaid-client-id plaid-secret-key planetscale-api-token
planetscale-oauth-token planetscale-password postman-api-token prefect-api-token privateai-api-token pulumi-api-token
pypi-upload-token rapidapi-access-token readme-api-token rubygems-api-token scalingo-api-token sendbird-access-id
sendbird-access-token sendinblue-api-token sentry-access-token sentry-org-token sentry-user-token
settlemint-application-access-token settlemint-personal-access-token settlemint-service-access-token shippo-api-token
sidekiq-secret sidekiq-sensitive-url slack-webhook-url snyk-api-token sonar-api-token sourcegraph-access-token
square-access-token squarespace-access-token sumologic-access-id sumologic-access-token telegram-bot-api-token
travisci-access-token twilio-api-key twitch-api-token twitter-access-secret twitter-access-token twitter-api-key
twitter-api-secret twitter-bearer-token typeform-api-token vault-batch-token vault-service-token
vault-service-token-legacy yandex-access-token yandex-api-key yandex-aws-access-token zendesk-secret-key";

fn rows() -> impl Iterator<Item = [&'static str; 3]> {
    let rows = KINDS.lines().skip(1).map(|row| row.splitn(3, " | "));
    rows.map(|mut row| std::array::from_fn(|_| row.next().expect("a name, a mark and rules")))
}

#[test]
fn every_rule_that_scans_a_stored_text_stands_in_one_row_or_is_listed_as_unnamed() {
    let files = [
        include_str!("../../secret-scanner/default_rules.yaml"),
        include_str!("../../secret-scanner/conservative_overlay.yaml"),
    ];
    let lines = files.iter().flat_map(|file| file.lines());
    let member = |line: &'static str| line.trim_start_matches([' ', '-']).strip_prefix("name:");
    let names: Vec<&str> = (lines.filter_map(member))
        .map(|name| name.trim().trim_matches(['"', '\'']))
        .collect();
    let lists = rows().map(|[_, _, rules]| rules).chain([UNNAMED]);
    let placed: Vec<&str> = lists.flat_map(str::split_whitespace).collect();
    let places = |name: &str| placed.iter().filter(|placed| **placed == name).count();
    let unplaced: Vec<_> = names.iter().filter(|name| places(name) != 1).collect();
    let gone: Vec<_> = (placed.iter().filter(|name| !names.contains(name))).collect();
    assert!(unplaced.is_empty(), "no place or two: {unplaced:?}");
    assert!(gone.is_empty(), "in neither file: {gone:?}");
}

const HEX: &str = "0a1b2c3d4e5f60718293a4b5c6d7e8f9";

fn body(length: usize) -> String {
    "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc6Hd0Jf5Gs8".repeat(3)[..length].to_owned()
}

#[test]
fn each_kind_that_the_readme_names_is_stored_as_a_mark_by_a_rule_of_its_row() {
    // The last six characters are the checksum of the 30 before them, which the rules for GitHub and npm read.
    let summed = ["A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat();
    let openai = ["sk-proj-", &body(74), "T3Blbk", "FJ", &body(74)].concat();
    let slack = ["xoxb", "123456789012", "210987654321", &body(24)].join("-");
    let letters = ["QwErTyUiOpAsDfGhJ", "kLzXcVbNmQwErTyUi"].concat();
    let header = ["-----BEGIN ", "PRIVATE KEY-----\n"].concat();
    let aws = ["AKIA", "Q7ZT3KP2LM4XW2VB"].concat();
    let [key, token, password] =
        [["key", "="], ["token", ": "], ["password", "="]].map(|name| name.concat());
    let cut = ["password", "='"].concat();
    // The kind, the text ahead of the value, and the value. Shopify stands for the makers that go without a name.
    let samples = [
        ("Anthropic", "", format!("sk-ant-api03-{}AA", body(93))),
        ("OpenAI", "", openai),
        ("Hugging Face", "", format!("hf_{letters}")),
        ("GitHub", "", format!("ghp_{summed}")),
        ("GitLab", "", format!("glpat-{}", body(20))),
        ("npm", "", format!("npm_{summed}")),
        ("Google", "", format!("AIza{}", body(35))),
        ("Slack", "", slack),
        ("Stripe", "", format!("sk_live_{}", body(24))),
        ("SendGrid", "", format!("SG.{}.{}", body(22), body(43))),
        ("DigitalOcean", "", format!("dop_v1_{HEX}{HEX}")),
        ("Shopify", "", format!("shpat_{HEX}")),
        ("AWS access key ID", "", aws),
        ("bearer token", "Authorization: Bearer ", body(30)),
        ("private key", &header, body(64)),
        ("URL password", "db://app:", body(12)),
        ("named value", &key, body(24)),
        ("named value", &token, body(24)),
        ("named value", &password, "lantern4482".to_owned()),
        (
            "named value, cut off",
            &cut,
            "lantern4482 for the upload job.".to_owned(),
        ),
    ];
    let mut samples = samples.into_iter();
    let scanner = Scanner::new(ScanProfile::Comprehensive).unwrap();
    for [kind, marks, rules] in rows() {
        for mark in marks.split(' ') {
            let (named, ahead, value) = samples.next().expect("a sample for each mark");
            assert_eq!(kind, named);
            let end = [" ", "@db.internal/app "][usize::from(kind == "URL password")];
            let end = [end, "\n"][usize::from(kind == "named value, cut off")];
            let text = |value: &str| format!("Use {ahead}{value}{end}for the upload job.");
            let stored = redact_durable_text(&text(&value)).text;
            assert!(stored == text(mark), "{kind}: not stored as {mark}");
            let mut found = scanner.scan(&text(&value)).unwrap().findings;
            found.retain(|one| one.value_span.start() == "Use ".len() + ahead.len());
            let fired = |rule: &str| found.iter().any(|one| *one.rule_id == *rule);
            assert!(
                rules.split_whitespace().any(fired),
                "{kind}: no rule of its row"
            );
        }
    }
    assert!(samples.next().is_none(), "a sample with no mark");
}

#[test]
fn what_the_readme_says_that_the_scan_leaves_is_stored_whole() {
    // Keys whose form no rule knows, with no word such as `key=` ahead of them.
    let bare = [("GOCSPX-", 28), ("whsec_", 32)]
        .map(|(form, length)| format!("Sign in with {form}{}.", body(length)));
    let long = format!(": {}, for the upload job", body(24));
    let uuid = [": 3f2b8c1e", "-7a4d-4e09-9b6c-", "5d8e1f0a2b7c for it"].concat();
    // A text is its name from this line and the rest, joined below, so no literal holds a name with its value.
    let [header, url, token, key, word] = ["Authorization", "db://app", "token", "key", "password"];
    // One that the scan misses of a named kind, no space ahead of a value, a comma or more text behind it, a sign at its
    // start or in it, plain words, and a number.
    let others = [
        [header, ": Bearer short7"],
        [url, ":$lantern4482@db.internal/app"],
        [word, "=Lantern-todo-4482"],
        [word, ":lantern4482"],
        [token, &long],
        [token, &uuid],
        [word, ": !lantern4482"],
        [word, ": @lantern4482"],
        [word, ": $lantern4482"],
        [word, ": lantern(4482"],
        [token, ": lantern;4482"],
        [word, ": lantern"],
        [word, "=blue.lantern.river"],
        [url, ":blue-lantern@db.internal/app"],
        [key, "=48213907"],
        [token, ": 48213907"],
    ];
    let texts = bare.into_iter().chain(others.map(|parts| parts.concat()));
    for (case, text) in texts.enumerate() {
        assert!(redact_durable_text(&text).text == text, "text {case}");
    }
}

/// The scan takes each of these for the value itself. It ends one without quotes behind `=` at a sign such as `;`, but not
/// under each name, and a quoted name takes a plain word.
#[test]
fn what_stands_in_the_place_of_a_value_is_marked() {
    for (name, sign, value, end, kind) in [
        ("token", ": ", "lantern4482", "", "token"),
        ("token", "=", "lantern", ";4482", "token"),
        ("token", "=", "lantern", "&4482", "token"),
        ("token", "=", "lantern", "$4482", "token"),
        ("token", "=", "UPLOAD_VAR", "", "token"),
        ("token", "=", "/run/secrets/upload", "", "token"),
        ("token", "=\"", "$UPLOAD_VAR", "\"", "token"),
        ("PGPASSWORD", "=", "lantern;4482", "", "password"),
        ("\"password\"", ": \"", "lantern", "\"", "password"),
    ] {
        let stored = redact_durable_text(&[name, sign, value, end].concat()).text;
        assert_eq!(stored, format!("{name}{sign}<REDACTED:{kind}>{end}"));
    }
}
