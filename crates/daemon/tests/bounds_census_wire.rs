#![cfg(unix)]
#![forbid(unsafe_code)]

//! The bounds census of an outside seat (h413, explore/system, statement O2.3), over the wire: the page collector's one
//! series a session id, asked of a fixture daemon process through the managed client, as a plugin's route asks it.
//!
//! The test prints and asserts little: `cargo nextest run -p daemon --all-features --locked --test bounds_census_wire
//! --success-output final` prints one `WIRE` line a step. With `BOUNDS_CENSUS_WAIT` in the environment the test also
//! waits out the collector's ten minutes on the process's own clock.

mod support;

use std::time::{Duration, Instant};

use host_runtime::{ClientRoute, RouteTarget, TargetKind};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use support::direct_host::{FixtureProcess, identity, try_request_json, wait_for_store};

/// The canonical text that a page's digest is taken of, as the wire document gives it: keys in order, no white space.
fn canonical(value: &Value) -> String {
    match value {
        Value::Array(values) => {
            let inner: Vec<String> = values.iter().map(canonical).collect();
            format!("[{}]", inner.join(","))
        }
        Value::Object(map) => {
            let mut entries: Vec<_> = map.iter().collect();
            entries.sort_by_key(|(key, _)| *key);
            let inner: Vec<String> = entries
                .into_iter()
                .map(|(key, value)| {
                    format!(
                        "{}:{}",
                        serde_json::to_string(key).unwrap(),
                        canonical(value)
                    )
                })
                .collect();
            format!("{{{}}}", inner.join(","))
        }
        other => other.to_string(),
    }
}

fn message(mid: &str, ordinal: u64, text: &str) -> Value {
    json!({
        "mid": mid,
        "ordinal": ordinal,
        "ck": {
            "role": "user",
            "content": [{"kind": {"type": "text", "text": text}}],
            "meta": {"harness_id": mid}
        }
    })
}

fn pass(session: &str, messages: Vec<Value>) -> Value {
    json!({
        "kind": "transform",
        "boundary": null,
        "base_revision": "bounds-census-base",
        "session_id": session,
        "serializer_profile": "owned-llmrunner",
        "render_config": "bounds-census-config",
        "messages": messages,
    })
}

/// Page `index` of `total` of the series `id`: the last page carries the scalars of `full`.
fn page(full: &Value, messages: Value, id: &str, index: usize, total: usize) -> Value {
    let last = index + 1 == total;
    let mut page = if last {
        full.clone()
    } else {
        json!({ "method": "transform", "session_id": full["session_id"] })
    };
    page["messages"] = messages;
    let arrays = format!("{{\"messages\":{}}}", canonical(&page["messages"]));
    page["transform_page_id"] = json!(id);
    page["transform_generation"] = json!(0);
    page["transform_page_index"] = json!(index);
    page["transform_page_total"] = json!(total);
    page["transform_page_complete"] = json!(last);
    page["transform_page_digest"] = json!(format!("{:x}", Sha256::digest(arrays.as_bytes())));
    page
}

async fn said(client: &host_runtime::Client, route: ClientRoute, body: Value) -> String {
    let answer = match try_request_json(client, route, body).await {
        Ok(answer) => answer.to_string(),
        Err(error) => error.to_string(),
    };
    answer.chars().take(200).collect()
}

fn out(site: &str, step: &str, answer: &str) {
    println!("WIRE\t{site}\t{step}\t{answer}");
}

fn target() -> RouteTarget {
    RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    }
}

/// One site: the owner's route at the fixture's project, a foreign route under the same session id, and a control route
/// of another root and another session id.
async fn a_parked_first_page(
    site: &str,
    owner: Option<&str>,
    person: Option<&str>,
    second_root: bool,
) {
    let fixture = FixtureProcess::start();
    let client = fixture.client().await;
    let session = "bounds-census-twin";
    let mut own = identity(fixture.root(), "opencode", session);
    own.principal = owner.map(str::to_owned);
    let mut foreign = identity(fixture.root(), "opencode", session);
    foreign.principal = person.map(str::to_owned);
    if second_root {
        foreign.project_root = fixture.root().join("other-project");
    }
    let mut control = identity(fixture.root(), "opencode", "bounds-census-quiet");
    control.project_root = fixture.root().join("third-project");
    for root in [
        &own.project_root,
        &foreign.project_root,
        &control.project_root,
    ] {
        std::fs::create_dir_all(root).expect("a project root");
    }
    let own = client
        .open_route(target(), own)
        .await
        .expect("the owner's route opens");
    wait_for_store(&client, own, session).await;
    let first = said(&client, own, pass(session, vec![message("m1", 1, "a")])).await;
    out(site, "1 the owner's first pass", &first);
    assert!(first.contains("\"committed\":true"), "{first}");

    let foreign = client
        .open_route(target(), foreign)
        .await
        .expect("the foreign route opens");
    let control = client
        .open_route(target(), control)
        .await
        .expect("the control's route opens");
    let theirs = pass(session, vec![message("x1", 1, "another conversation")]);
    out(
        site,
        "2 the foreign route's own unpaged pass",
        &said(&client, foreign, theirs.clone()).await,
    );
    let parked = page(&theirs, theirs["messages"].clone(), "theirs", 0, 3);
    let started = Instant::now();
    out(
        site,
        "3 the foreign route's page 0 of 3",
        &said(&client, foreign, parked).await,
    );
    let next = pass(session, vec![message("m1", 1, "a"), message("m2", 2, "b")]);
    out(
        site,
        "4 the owner's unpaged pass behind it",
        &said(&client, own, next.clone()).await,
    );
    let quiet = pass("bounds-census-quiet", vec![message("q1", 1, "q")]);
    out(
        site,
        "5 the control's unpaged pass (another root, another id)",
        &said(&client, control, quiet).await,
    );
    if std::env::var_os("BOUNDS_CENSUS_WAIT").is_some() {
        tokio::time::sleep(Duration::from_secs(300).saturating_sub(started.elapsed())).await;
        let at = format!(
            "6 the owner's unpaged pass {} s behind the page",
            started.elapsed().as_secs()
        );
        out(site, &at, &said(&client, own, next.clone()).await);
        tokio::time::sleep(Duration::from_secs(602).saturating_sub(started.elapsed())).await;
        let at = format!(
            "7 the owner's unpaged pass {} s behind the page",
            started.elapsed().as_secs()
        );
        out(site, &at, &said(&client, own, next).await);
    }
    client.close().await.expect("managed client closes");
    fixture.shutdown();
}

#[tokio::test]
async fn bounds_census_wire_a_second_roots_first_page_parks_the_owners_passes() {
    a_parked_first_page("second root, no names", None, None, true).await;
}

#[tokio::test]
async fn bounds_census_wire_another_persons_first_page_parks_the_owners_passes() {
    a_parked_first_page(
        "same root, another person",
        Some("alice"),
        Some("bob"),
        false,
    )
    .await;
}
