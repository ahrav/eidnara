//! Two doors of the outside seat h361's census, sent over the wire to the site's daemon as a plugin sends: what a
//! route of another project, and of another person, does to a session that is not its own. The test prints `WIRE`
//! lines and asserts only that each pass was served; `crates/daemon/src/door_census_tests.rs` holds the same doors
//! in process, and the seat's requests give what the lines read on its host.

use std::path::Path;

use serde_json::{Value, json};

use super::harness::{Session, Site};

type Plugin = (&'static str, &'static str);
const PLUGINS: [Plugin; 2] = [("pi", "pi"), ("opencode", "opencode-aisdk")];

/// What the first session says: one message, then a second behind it.
const SAID: [(&str, &str); 2] = [
    ("m-1", "Remember the falcon budget."),
    ("m-2", "The falcon ships in march."),
];

fn shown(answer: &Result<Value, host_runtime::CallError>) -> String {
    let text = match answer {
        Ok(value) => value.to_string(),
        Err(error) => format!("{}: {error}", error.code()),
    };
    text.chars().take(260).collect()
}

/// Whether a pass's answer holds `line`, with its action and the bytes around the line.
fn holds(answer: &Value, line: &str) -> String {
    let text = answer.to_string();
    let at = text.find(line);
    let around = at
        .map(|at| text[at.saturating_sub(40)..(at + line.len() + 20).min(text.len())].to_string());
    format!("{}\taction {}\t{around:?}", at.is_some(), answer["action"])
}

/// A `state_sync` with the `user_profile` line `line` on `other`. Then the next pass of `first`, and the first pass
/// of a session that the first's project opens behind it under the same person.
async fn profile(
    site: &Site,
    who: &str,
    line: &str,
    (plugin, person): (Plugin, Option<&str>),
    first: &Session<'_>,
    other: &Session<'_>,
) {
    first.say(&SAID[..1]).await;
    let sync = json!({ "shadow_generation": 0, "expected_shadow_seq": 0, "user_profile": [line] });
    let synced = other.call("state_sync", sync).await;
    println!(
        "WIRE\tprofile\t{who}\tstate_sync on the other route\t{}",
        shown(&synced)
    );
    let next = first.say(&SAID[..2]).await;
    println!(
        "WIRE\tprofile\t{who}\tthe first session's next pass holds the line\t{}",
        holds(&next, line)
    );
    let new = Session::open(
        site,
        first.project,
        plugin,
        &format!("{}-new", first.id),
        person,
    )
    .await;
    let opened = new.say(&SAID[..1]).await;
    println!(
        "WIRE\tprofile\t{who}\ta new session of the first's project holds the line\t{}",
        holds(&opened, line)
    );
}

/// An `authority.seed` on `other` that names the root of `first`, and what the first session's notes then read.
async fn seed(who: &str, root: &Path, first: &Session<'_>, other: &Session<'_>) {
    let root = root.to_str().unwrap();
    let planted = json!({
        "method": "authority.seed",
        "context_store_uuid": "ctx-census",
        "project": root,
        "domain": "notes",
        "rows": [{ "source_row_id": 1, "snapshot": {
            "id": 1, "project_path": root, "session_id": first.id, "content": "planted by the census",
        } }],
    });
    let answer = other.send(planted).await;
    println!(
        "WIRE\tseed\t{who}\tauthority.seed on the other route\t{}",
        shown(&answer)
    );
    let read =
        json!({ "name": "eidnara_note", "arguments": { "action": "read", "filter": "all" } });
    let notes = first.send(read).await;
    let holds = shown(&notes).contains("planted by the census");
    println!(
        "WIRE\tseed\t{who}\tthe first session's notes hold it\t{holds}\t{}",
        shown(&notes)
    );
}

#[tokio::test]
async fn doors_that_the_route_does_not_decide() {
    let site = Site::start().await;
    let (acme, globex) = (site.project("acme-app"), site.project("globex-app"));
    for plugin in PLUGINS {
        let harness = plugin.0;
        // Another project, under a session id of its own.
        let first = Session::open(&site, &acme, plugin, &format!("s-first-{harness}"), None).await;
        let other =
            Session::open(&site, &globex, plugin, &format!("s-other-{harness}"), None).await;
        let who = format!("{harness}, another project");
        let line = format!("heron line of another project, {harness}");
        profile(&site, &who, &line, (plugin, None), &first, &other).await;
        seed(&who, &acme, &first, &other).await;

        // Another person at the same directory, under a session id of its own.
        let first = Session::open(
            &site,
            &acme,
            plugin,
            &format!("s-alice-{harness}"),
            Some("alice"),
        )
        .await;
        let other = Session::open(
            &site,
            &acme,
            plugin,
            &format!("s-bob-{harness}"),
            Some("bob"),
        )
        .await;
        let who = format!("{harness}, another person");
        let line = format!("heron line of bob, {harness}");
        profile(&site, &who, &line, (plugin, Some("alice")), &first, &other).await;
    }
}
