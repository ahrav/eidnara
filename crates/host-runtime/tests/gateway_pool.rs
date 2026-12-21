//! The gateway pool through a live handshake: a client that names `host-gateway-pool` in its hello is admitted
//! beside five connections of the production profile, and its connection carries a request past the 8 MiB class
//! and a reply of the profile's frame bound.

#![cfg(unix)]

mod support;

use std::path::PathBuf;

use host_runtime::ring_transport::GATEWAY_RING_PROFILE;
use host_runtime::{Client, RequestOptions, RouteIdentity, RouteTarget, TargetKind};

fn identity(session: &str) -> RouteIdentity {
    RouteIdentity {
        project_root: PathBuf::from("/tmp/gateway-pool"),
        harness: "gateway-pool".to_owned(),
        session: session.to_owned(),
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: Default::default(),
    }
}

async fn echo_route(client: &Client, session: &str) -> host_runtime::ClientRoute {
    let target = RouteTarget {
        module_id: support::echo_host::ECHO_MODULE_ID.to_owned(),
        kind: TargetKind::ToolProvider,
    };
    client
        .open_route(target, identity(session))
        .await
        .unwrap_or_else(|error| panic!("open {session} route: {error}"))
}

async fn gateway_client(
    publication: &std::path::Path,
) -> Result<Client, host_runtime::ClientError> {
    Client::connect_asking(publication, |_| true, Some(GATEWAY_RING_PROFILE)).await
}

/// Five connections of the production profile take 5 x 191,668,296 of the ceiling's 2^30 bytes. A sixth that asks
/// for no pool is refused, and one that asks for the gateway pool, 95,198,688 bytes, is admitted and served. A host
/// that dropped the hello's member on the way to its pools would refuse the gateway's connection as it refuses the
/// sixth.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_client_that_asks_for_the_gateway_pool_is_admitted_beside_five_that_do_not() {
    let data_root = tempfile::tempdir().expect("data root");
    let host = support::echo_host::InProcessHost::start(data_root.path());
    let mut held = Vec::new();
    for index in 0..5 {
        let client = Client::connect(&host.publication)
            .await
            .unwrap_or_else(|error| panic!("production connection {index}: {error}"));
        held.push(client);
    }
    assert!(
        Client::connect(&host.publication).await.is_err(),
        "a sixth connection of the production profile"
    );
    let gateway = gateway_client(&host.publication)
        .await
        .expect("a connection of the gateway profile beside five of the production profile");
    let route = echo_route(&gateway, "beside-five").await;
    let body = support::mode_body(serde_json::json!({"mode": "echo"}));
    let response = gateway
        .request(route, body.clone(), RequestOptions::default())
        .await
        .expect("the gateway connection's request");
    assert_eq!(response.body, body);
    gateway.close().await.unwrap();
    for client in held {
        client.close().await.unwrap();
    }
}

/// The gateway profile's largest class holds 32 MiB + 4 KiB less the 20-byte header. A request of 9 MiB, past the
/// 8 MiB class, goes out and comes back whole, and a reply of 33,554,432 bytes, the profile's frame bound, arrives
/// whole: it lies above the 31 MiB that the daemon's page read states for the heaviest row a store holds. A profile
/// whose largest class stayed at 8 MiB or at 16 MiB would carry neither the request nor the reply, and a largest
/// block of 32 MiB with no room for the header would not carry the reply.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gateway_connection_carries_a_reply_of_its_frame_bound() {
    let host = support::TestHost::start().await;
    let gateway = gateway_client(&host.publication_path())
        .await
        .expect("a gateway connection");
    let target = RouteTarget {
        module_id: support::LINKED_MODULE_ID.to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let route = gateway
        .open_route(target, identity("bounds"))
        .await
        .expect("the route opens");
    let mut request = support::mode_body(serde_json::json!({"mode": "echo", "pad": ""}));
    request.resize(9 * 1024 * 1024, b' ');
    let response = gateway
        .request(route, request.clone(), RequestOptions::default())
        .await
        .expect("a request inside the frame bound");
    assert!(response.body == request, "the request came back whole");
    let bound = 32 * 1024 * 1024;
    let asked = support::mode_body(serde_json::json!({"mode": "response_bytes", "bytes": bound}));
    let response = gateway
        .request(route, asked, RequestOptions::default())
        .await
        .expect("a reply inside the frame bound");
    assert_eq!(response.body.len(), bound);
    gateway.close().await.unwrap();
    host.shutdown_gracefully().await;
}
