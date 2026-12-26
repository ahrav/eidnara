//! A restart of the daemon in the middle of a host's requests: what was stored before it answers as before, and no
//! request on either side of it commits to the store.

use portable_contract::{FindRequest, ReadRequest, Request};
use portable_gateway::{Gateway, Served, Written, serve};
use serde_json::{Value, json};

use super::find::find_request;
use super::host_records::{answer, find_both, hosted, of_both};
use super::{Daemon, bind_request, decoded, find, handle_of, put, seeded, start};

/// A gateway newly bound to both sources, and its handle.
async fn bound(daemon: &Daemon) -> (Gateway, String) {
    let mut gateway = daemon.gateway().with_clock(start);
    let request = of_both(bind_request("b-1", &[1], "ws-alpha", "p-1"));
    let handle = handle_of(&gateway.bind(&request).await);
    (gateway, handle)
}

/// The answers to a Find of `memory`, a Read of `kept`, a Find of `host_records` and a Find of both.
async fn answers(gateway: &Gateway, handle: &str, kept: &Written) -> [Value; 4] {
    let words = "harbor lantern quay";
    let both = find_both(handle, words, words, "beacon");
    let of_host = FindRequest {
        sources: vec!["host_records".to_owned()],
        ..both.clone()
    };
    let read = ReadRequest {
        request_id: "r-1".to_owned(),
        handle: handle.to_owned(),
        source: "memory".to_owned(),
        key: kept.object_id.clone(),
        revision: kept.revision,
        deadline_ms: 5000,
    };
    [
        decoded(&find(gateway, &find_request(handle, "harbor", 2)).await),
        serde_json::to_value(gateway.read(&read, start()).await).unwrap(),
        decoded(&find(gateway, &of_host).await),
        decoded(&find(gateway, &both).await),
    ]
}

/// CF4, I4: the store's tip stands where it stood behind a Find and a Read of `memory`, a Find of `host_records` and one
/// of both; the daemon's end under the bound gateway; the Find that meets it, which answers `unavailable` and ends the
/// gateway; another daemon's start over the same store; and a new Bind with the same requests, each answered as before.
/// Rejects a gateway that writes a request or a candidate to the store, and a daemon that brings the memory back under
/// another pair. The put at the end is the control that a commit moves the tip.
#[tokio::test]
async fn no_request_on_either_side_of_a_restart_moves_the_stores_tip() {
    let mut daemon = Daemon::start().await;
    let kept = seeded(&daemon, "ws-alpha", &put("kept", "harbor lantern")).await;
    let tip = daemon.tip().await;

    let (mut gateway, handle) = bound(&daemon).await;
    let before = answers(&gateway, &handle, &kept).await;
    let [of_memory, read, of_host, both] = &before;
    let memory =
        json!({"source": "memory", "key": kept.object_id, "revision": 1, "label": "inferred"});
    assert_eq!(of_memory["results"], json!([memory]), "{of_memory}");
    assert_eq!(read["content"]["summary"], "harbor lantern", "{read}");
    assert_eq!(of_host["results"], json!([hosted("strong")]), "{of_host}");
    assert_eq!(*both, answer(vec![hosted("strong"), memory]));
    assert_eq!(daemon.tip().await, tip, "ahead of the restart");

    daemon.fixture.kill();
    let meets_the_loss = Request::Find(find_both(&handle, "harbor", "harbor", "quay"));
    let mut line = serde_json::to_vec(&meets_the_loss).unwrap();
    line.push(b'\n');
    let mut output = Vec::new();
    let served = serve(&mut gateway, line.as_slice(), &mut output, std::io::sink()).await;
    assert_eq!(served.expect("the gateway answers"), Served::Lost);
    let unavailable = |source| json!({"source": source, "outcome": "unavailable"});
    let sources = [unavailable("memory"), unavailable("host_records")];
    assert_eq!(
        decoded(&output),
        json!({"request_id": "f-1", "results": [], "sources": sources})
    );
    gateway.close().await;

    let Daemon {
        fixture,
        client,
        _state: state,
        ..
    } = daemon;
    drop((client, fixture));
    let daemon = Daemon::start_over(state).await;
    let (gateway, handle) = bound(&daemon).await;
    assert_eq!(answers(&gateway, &handle, &kept).await, before);
    gateway.close().await;
    assert_eq!(daemon.tip().await, tip, "behind the restart");

    seeded(&daemon, "ws-alpha", &put("later", "a commit")).await;
    assert!(daemon.tip().await > tip, "a commit moves the tip");
}
