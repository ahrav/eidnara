//! The daemon's own handler behind the sockets of a host that serves one person: who the kernel says dials decides what
//! a routed request may do. One user runs the test, so the host is told that its operator is another one.

#![cfg(all(unix, feature = "test-support"))]

mod support;

use std::os::unix::fs::PermissionsExt as _;

use host_runtime::person::Person;
use host_runtime::{Client, RequestOptions, RouteTarget, TargetKind};
use support::in_process_host::{start_host_for, watchdog};
use tokio_util::sync::CancellationToken;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_callers_role_goes_with_a_routed_request_to_the_handler() {
    let me = rustix::process::geteuid().as_raw();
    if me == 0 {
        return; // Root is the operator of every host.
    }
    for (operator, refused) in [(me + 1, Some("host.operator_only")), (me, None)] {
        let scratch = tempfile::tempdir().unwrap();
        let at = std::fs::canonicalize(scratch.path()).unwrap();
        let (root, door, project) = (at.join("data"), at.join("door"), at.join("home/project"));
        for folder in [&root, &door, &project] {
            std::fs::create_dir_all(folder).unwrap();
            let mode = if *folder == root { 0o700 } else { 0o755 };
            std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        let person = Person {
            uid: if operator == me { me + 1 } else { me },
            door,
            homes: vec![at.join("home")],
            operator: Some(operator),
        };
        let stop = CancellationToken::new();
        let host = start_host_for(&root, daemon::Handler::new(), stop.clone(), Some(person)).await;
        let file = host_runtime::runtime_dir_path(Some(&root))
            .unwrap()
            .join(host_runtime::CONNECTION_FILE_NAME);
        let client = watchdog(Client::connect(file)).await.unwrap();
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let route = daemon::kernel_route_fixtures::route_identity(&project, "test", "ses");
        let route = watchdog(client.open_route(target, route)).await.unwrap();
        let code = async |method| {
            let body = serde_json::json!({ "method": method }).to_string().into();
            let answer = client.request(route, body, RequestOptions::default());
            watchdog(answer)
                .await
                .err()
                .map(|error| error.code().to_owned())
        };
        assert_eq!(code("echo").await.as_deref(), refused, "{operator}");
        // A person's own command goes through, to whatever answer the daemon has for it.
        let own = code("status").await;
        assert_ne!(own.as_deref(), Some("host.operator_only"), "{operator}");
        stop.cancel();
        watchdog(host).await.unwrap().expect("the host stops");
    }
}
