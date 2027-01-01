//! A connection key narrowed by a caveat (`host_runtime::scope`, a prototype of the outside seat h520), on a host of
//! this process. Each test rejects a wrong implementation that the unit tests of the caveats pass:
//!
//! - a host that derives the key and does not hold the connection's control requests to the caveat;
//! - a host that takes the caveats of the hello and verifies the proof under its own key, so that the holder of a
//!   narrowed key reaches a wider scope by naming it;
//! - a host that refuses the holder of its own key what it served before.

mod support;

use std::{os::unix::fs::PermissionsExt, path::PathBuf};

use host_runtime::{
    Client, ConnectionInfo, RouteIdentity, RouteTarget, TargetKind, read_connection_file,
};
use support::{LINKED_MODULE_ID, TestHost};

fn target() -> RouteTarget {
    RouteTarget {
        module_id: LINKED_MODULE_ID.to_owned(),
        kind: TargetKind::ToolProvider,
    }
}

fn identity(root: &str, harness: &str, principal: Option<&str>) -> RouteIdentity {
    RouteIdentity {
        project_root: PathBuf::from(root),
        harness: harness.to_owned(),
        session: "scoped-key".to_owned(),
        principal: principal.map(str::to_owned),
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: Default::default(),
        provider_addresses: Default::default(),
    }
}

/// The publication `info` in a directory of its own that the client's discovery takes.
fn published(info: &ConnectionInfo) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("a directory");
    std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).expect("its mode");
    let path = dir.path().join("connection.json");
    std::fs::write(&path, serde_json::to_vec(info).expect("a publication")).expect("the file");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("its mode");
    (dir, path)
}

const CAVEAT: &str = r#"{"project_root":"/srv/a","harness":"cli","principal":"alice"}"#;

#[tokio::test]
async fn a_narrowed_key_opens_the_route_of_its_caveat_and_no_other_and_stops_no_host() {
    let host = TestHost::start().await;
    let own = read_connection_file(host.publication_path()).expect("the host's publication");
    let (_dir, path) = published(&own.narrowed(CAVEAT));

    let client = Client::connect(&path)
        .await
        .expect("a narrowed key is proved");
    let route = client
        .open_route(target(), identity("/srv/a", "cli", Some("alice")))
        .await
        .expect("the route of the caveat opens");
    client.close_route(route).await.expect("the route closes");
    for (root, harness, principal) in [
        ("/srv/b", "cli", Some("alice")),
        ("/srv/a", "pi", Some("alice")),
        ("/srv/a", "cli", Some("bob")),
        ("/srv/a", "cli", None),
    ] {
        let refused = client
            .open_route(target(), identity(root, harness, principal))
            .await
            .expect_err("a route outside the caveat is refused");
        assert_eq!(
            refused.code(),
            "host.scope_denied",
            "{root} {harness} {principal:?}"
        );
    }
    let stop = client
        .host_shutdown()
        .await
        .expect_err("a narrowed key stops no host");
    assert_eq!(stop.code(), "host.scope_denied");
    client
        .host_status()
        .await
        .expect("the status is answered to a narrowed key");
    client.close().await.expect("the client closes");

    // The host serves on, and the holder of its own key is refused nothing.
    let whole = Client::connect(host.publication_path())
        .await
        .expect("the host's own key");
    for (root, harness, principal) in [("/srv/b", "pi", Some("bob")), ("/srv/a", "cli", None)] {
        let route = whole
            .open_route(target(), identity(root, harness, principal))
            .await
            .expect("every name opens under the host's own key");
        whole.close_route(route).await.expect("the route closes");
    }
    whole.close().await.expect("the client closes");
    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn a_narrowed_key_proves_no_other_caveat_than_its_own() {
    let host = TestHost::start().await;
    let own = read_connection_file(host.publication_path()).expect("the host's publication");
    let narrowed = own.narrowed(CAVEAT);

    // The holder names another project, or no caveat at all, beside the key that it holds.
    let mut renamed = narrowed.clone();
    renamed.scope = vec![CAVEAT.replace("/srv/a", "/srv/b")];
    let mut unnamed = narrowed.clone();
    unnamed.scope.clear();
    for widened in [renamed, unnamed] {
        let (_dir, path) = published(&widened);
        let refused = Client::connect(&path)
            .await
            .expect_err("the proof fails under any other caveat");
        assert_eq!(refused.code(), "authentication_failed");
    }

    // A second caveat narrows what the first left: the holder derives it without the host.
    let twice = narrowed.narrowed(r#"{"harness":"pi"}"#);
    let (_dir, path) = published(&twice);
    let client = Client::connect(&path)
        .await
        .expect("a key narrowed twice is proved");
    let refused = client
        .open_route(target(), identity("/srv/a", "cli", Some("alice")))
        .await
        .expect_err("the second caveat refuses what the first admits");
    assert_eq!(refused.code(), "host.scope_denied");
    client.close().await.expect("the client closes");

    // A caveat on the module holds the route's target as the others hold its identity.
    for (module, admitted) in [(LINKED_MODULE_ID, true), ("another_module", false)] {
        let caveat = format!(r#"{{"module":"{module}"}}"#);
        let (_dir, path) = published(&own.narrowed(&caveat));
        let client = Client::connect(&path)
            .await
            .expect("a narrowed key is proved");
        let asked = client
            .open_route(target(), identity("/srv/a", "cli", None))
            .await;
        match (asked, admitted) {
            (Ok(route), true) => client.close_route(route).await.expect("the route closes"),
            (Err(refused), false) => assert_eq!(refused.code(), "host.scope_denied"),
            (asked, _) => panic!("{module}: {:?}", asked.map(|_| "opened")),
        }
        client.close().await.expect("the client closes");
    }
    host.shutdown_gracefully().await;
}
