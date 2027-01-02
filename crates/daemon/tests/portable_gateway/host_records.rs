//! A Find of `memory` and `host_records` against the fixture daemon: another workspace's rows move no byte of its
//! answer, and a binding that reaches no memory still ranks the host's candidates.

use std::path::Path;

use portable_contract::{BindRequest, Candidate, FindRequest};
use serde_json::{Value, json};

use super::find::find_request;
use super::label::disposition;
use super::matching::take_admissions;
use super::memory_off::{KEPT, OFF, checkout, end, project_tier, switch_memory, user_tier};
use super::{
    ALPHA_ROOT, BETA_ROOT, Daemon, bind_request, decoded, find, handle_of, insert_decision, mapped,
    put, read_request, request_json, seeded, start,
};

/// `request` for a binding of both sources.
pub(super) fn of_both(request: BindRequest) -> BindRequest {
    BindRequest {
        sources: vec!["memory".to_owned(), "host_records".to_owned()],
        ..request
    }
}

/// A Find of both sources for `query` that carries the candidates `strong` and `weak`.
pub(super) fn find_both(handle: &str, query: &str, strong: &str, weak: &str) -> FindRequest {
    let candidate = |key: &str, text: &str| Candidate {
        source: "host_records".to_owned(),
        key: key.to_owned(),
        revision: 4,
        fields: vec![text.to_owned()],
    };
    FindRequest {
        sources: vec!["memory".to_owned(), "host_records".to_owned()],
        candidates: Some(vec![candidate("weak", weak), candidate("strong", strong)]),
        ..find_request(handle, query, 2)
    }
}

pub(super) fn hosted(key: &str) -> Value {
    json!({"source": "host_records", "key": key, "revision": 4})
}

pub(super) fn answer(results: Vec<Value>) -> Value {
    let complete =
        |source| json!({"source": source, "outcome": "complete", "freshness": "current"});
    json!({"request_id": "f-1", "results": results, "sources": [complete("memory"), complete("host_records")]})
}

/// Another workspace's newer rows, more than the first page of a scan asks for and each with more of the words than any
/// record of the answer, move no byte of it, and nor do four newer rows of the workspace's own that the store hides, one
/// `secret`, one rejected and two with no admission: a gateway or a page that gives one a place, or counts one, changes
/// it. A page asked for its best two ranks none: the two with no admission, which the walk of a page tests, are no more
/// candidates of it than the others, so one stands there.
#[tokio::test]
async fn a_find_of_both_sources_is_byte_equal_beside_another_workspaces_newer_rows() {
    let daemon = Daemon::start().await;
    let kept = seeded(&daemon, "ws-alpha", &put("kept", "harbor lantern")).await;
    // The one row of the workspace fills the scan bound, so a row of another that counted would pass it.
    let mut gateway = daemon.gateway().with_clock(start).with_scan_bound(1);
    let bound = gateway
        .bind(&of_both(bind_request("b-1", &[1], "ws-alpha", "p-1")))
        .await;
    let request = find_both(
        &handle_of(&bound),
        "harbor lantern quay beacon",
        "harbor lantern quay",
        "quay",
    );
    let before = find(&gateway, &request).await;
    let kept =
        json!({"source": "memory", "key": kept.object_id, "revision": 1, "label": "inferred"});
    assert_eq!(decoded(&before), answer(vec![hosted("strong"), kept]));

    let beta = Path::new(BETA_ROOT);
    for part in 0..3 {
        let rows = (0..200)
            .map(|row| {
                let id = format!("beta-{part}-{row}");
                insert_decision(&id, "harbor lantern quay beacon", json!({}))
            })
            .collect();
        daemon.commit(beta, &format!("beta-{part}"), rows).await;
    }
    let served = daemon.read(beta, None).await;
    let rows = served["rows"].as_array().expect("rows").len();
    assert!(
        rows > 512,
        "the other workspace's rows pass a first page: {rows}"
    );
    let hidden = [
        ("secret", json!({"sensitivity": "secret"})),
        ("rejected", json!({})),
        ("unadmitted-a", json!({})),
        ("unadmitted-b", json!({})),
    ];
    let mut hidden = hidden
        .map(|(id, extra)| insert_decision(id, "harbor lantern quay beacon", extra))
        .to_vec();
    hidden.push(disposition("rejected", "explicit_reject"));
    let alpha = Path::new(ALPHA_ROOT);
    daemon.commit(alpha, "hidden", hidden).await;
    let unadmitted = ["unadmitted-a", "unadmitted-b"].map(str::to_owned);
    take_admissions(&daemon, unadmitted.into_iter());
    let route = daemon.route(alpha, "opencode", "reader").await;
    let mut page = read_request(alpha, "reader", "explicit_search", None);
    page["matching"] = json!("harbor lantern quay beacon");
    page["decisions_of"] = json!("memory");
    (page["top"], page["room"]) = (json!(2), json!(1));
    let page = request_json(&daemon.client, route, page).await;
    let counts = ["ranked", "ranked_at_most"].map(|count| page.get(count));
    assert_eq!(counts, [None, None], "{page}");
    let after = find(&gateway, &request).await;
    assert_eq!(after, before, "{}", String::from_utf8_lossy(&after));
    gateway.close().await;
}

/// What a gateway newly bound to the project at `checkout` answers to a Find of both sources for a word of the kept
/// memory, which the stronger candidate holds too.
async fn found(daemon: &Daemon, checkout: &Path) -> Value {
    let mut gateway = daemon.unhurried().with_clock(start);
    let bound = gateway
        .bind(&of_both(mapped("b-1", "ws-switch", checkout)))
        .await;
    let request = find_both(
        &handle_of(&bound),
        "plugin",
        "a plugin",
        "none of the words",
    );
    let found = decoded(&find(&gateway, &request).await);
    // A Find of the candidates alone answers them whatever the binding reaches.
    let alone = FindRequest {
        sources: vec!["host_records".to_owned()],
        ..request
    };
    let alone = decoded(&find(&gateway, &alone).await);
    assert_eq!(alone["results"], json!([hosted("strong")]), "{alone}");
    assert_eq!(alone["sources"][0]["outcome"], "complete", "{alone}");
    end(daemon, gateway).await;
    found
}

/// A binding that reaches no memory, because the user or the project turned it off or because the user's file cannot be
/// read whole, answers a Find of both sources with the candidates and `complete` for each, and so one of the candidates
/// alone. The first Bind is the control
/// that the memory is there to find. A gateway that refuses the source where memory is off, or reports the memory as
/// missing, fails.
#[tokio::test]
async fn a_binding_that_reaches_no_memory_still_ranks_the_candidates() {
    for (name, tier, unread) in [
        (
            "the user's switch",
            user_tier as fn(&Daemon, &Path) -> _,
            false,
        ),
        ("the project's switch", project_tier, false),
        ("a file that is not read whole", user_tier, true),
    ] {
        let daemon = Daemon::start().await;
        let checkout = checkout(&daemon, "checkout");
        daemon.plugin_put(&checkout, KEPT).await;
        let kept = json!({"source": "memory", "key": KEPT, "revision": 1, "label": "inferred"});
        assert_eq!(
            found(&daemon, &checkout).await,
            answer(vec![kept, hosted("strong")]),
            "{name}"
        );
        let file = tier(&daemon, &checkout);
        if unread {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "").unwrap();
        } else {
            switch_memory(&daemon, &checkout, &file, OFF).await;
        }
        assert_eq!(
            found(&daemon, &checkout).await,
            answer(vec![hosted("strong")]),
            "{name}"
        );
    }
}
