//! A host under a user of its own. The tests have one user, so they tell the host that its operator, or the person, is
//! another one; what the kernel answers between two users is asked on a machine that has two.

mod support;

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Duration;

use host_runtime::person::{NO_KEY, Person};
use support::raw_client::{self, Discovered, RawClient, TY_ERROR, TY_RESPONSE};
use support::{LINKED_MODULE_ID, TestHandler, TestHost};

const BUDGET: Duration = Duration::from_secs(5);

fn me() -> u32 {
    rustix::process::geteuid().as_raw()
}

fn door(mode: u32) -> tempfile::TempDir {
    let door = support::temp_data_root();
    std::fs::set_permissions(door.path(), std::fs::Permissions::from_mode(mode)).expect("mode");
    door
}

fn person(door: &Path, uid: u32, operator: Option<u32>) -> Person {
    Person {
        uid,
        door: door.to_path_buf(),
        homes: vec!["/home/ann".into(), "/srv/ann".into()],
        operator,
    }
}

/// The host, and what a client of each of its sockets reads.
async fn started(door: &Path, person: Person) -> (TestHost, [Discovered; 2]) {
    let host = TestHost::start_with(|config| config.person = Some(person)).await;
    let file = door.join(host_runtime::CONNECTION_FILE_NAME);
    let deadline = tokio::time::Instant::now() + BUDGET;
    while !file.exists() {
        assert!(tokio::time::Instant::now() < deadline, "no door");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let at_door = serde_json::from_slice(&std::fs::read(&file).expect("the door's file")).unwrap();
    let sides = [host.info.clone(), at_door];
    (host, sides)
}

/// The code of the error that answers `op`, or nothing where it is answered.
async fn refusal(client: &mut RawClient, op: serde_json::Value) -> Option<String> {
    let corr = client.control(&op).await.expect("send");
    let (_, frame) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("answer");
    assert!(matches!(frame.ty, TY_ERROR | TY_RESPONSE));
    (frame.ty == TY_ERROR).then(|| frame.error_code())
}

fn route(target: &str, root: &str) -> serde_json::Value {
    serde_json::json!({
        "op": "route.open",
        "target": {"kind": "tool_provider", "module_id": target},
        "identity": {"project_root": root, "harness": "opencode", "session": "s"},
    })
}

#[tokio::test]
async fn a_person_is_served_at_each_socket_and_gives_no_command_of_the_operator() {
    let door = door(0o755);
    let (host, sides) = started(door.path(), person(door.path(), me(), Some(me() + 1))).await;
    assert_ne!(sides[0].setup_socket, sides[1].setup_socket);
    for side in &sides {
        assert_eq!(side.key, NO_KEY);
        let mut client = RawClient::connect(side)
            .await
            .expect("a person's connection");
        for op in ["host.status", "host.projects", "catalog.list"] {
            assert_eq!(
                refusal(&mut client, serde_json::json!({ "op": op })).await,
                None,
                "{op}"
            );
        }
        let stop = serde_json::json!({"op": "host.shutdown"});
        assert_eq!(
            refusal(&mut client, stop).await.as_deref(),
            Some("operator_only")
        );
        for (root, refused) in [
            ("/home/ann", false),
            ("/home/ann/work/a", false),
            ("/srv/ann/b", false),
            ("/home/anna", true),
            ("/home", true),
            ("/home/ann/../bob", true),
            ("/etc", true),
        ] {
            let refused = refused.then_some("outside_home");
            let answer = refusal(&mut client, route(LINKED_MODULE_ID, root)).await;
            assert_eq!(answer.as_deref(), refused, "{root}");
        }
    }
    assert_eq!(
        host.handler.binds().len(),
        6,
        "no refused route reaches the handler"
    );
    let files =
        [host_runtime::CONNECTION_FILE_NAME, "setup.sock"].map(|name| door.path().join(name));
    let mode = |path: &Path| path.metadata().unwrap().permissions().mode() & 0o777;
    assert_eq!(files.each_ref().map(|path| mode(path)), [0o644, 0o666]);
    host.shutdown_gracefully().await;
    assert!(
        !files.iter().any(|path| path.exists()),
        "the door ends with its host"
    );
}

#[tokio::test]
async fn a_stranger_gets_no_byte_at_any_socket() {
    let door = door(0o755);
    let (host, sides) = started(door.path(), person(door.path(), me() + 1, Some(me() + 2))).await;
    for side in &sides {
        // The zeros make a right proof, and the kernel's word for the caller stands ahead of it.
        assert!(RawClient::connect(side).await.is_err());
        let stream = raw_client::connect_unauthenticated(side)
            .await
            .expect("dial");
        let mut heard = Vec::new();
        let mut stream = stream;
        let read = tokio::io::AsyncReadExt::read_to_end(&mut stream, &mut heard);
        let ended = tokio::time::timeout(Duration::from_secs(1), read).await;
        assert!(ended.is_ok_and(|end| end.unwrap_or(0) == 0) && heard.is_empty());
    }
    assert!(host.handler.binds().is_empty());
    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn the_operator_gives_every_command_at_each_socket() {
    for side in [0, 1] {
        let door = door(0o755);
        let (host, sides) = started(door.path(), person(door.path(), me() + 1, None)).await;
        let mut client = RawClient::connect(&sides[side])
            .await
            .expect("an operator's connection");
        assert_eq!(
            refusal(&mut client, route(LINKED_MODULE_ID, "/etc")).await,
            None
        );
        assert_eq!(
            refusal(&mut client, serde_json::json!({"op": "host.shutdown"})).await,
            None
        );
        host.ended().await.expect("the operator's stop");
    }
}

#[tokio::test]
async fn a_host_of_its_own_user_keeps_its_key_and_its_one_socket() {
    let host = TestHost::start().await;
    assert_ne!(host.info.key, NO_KEY);
    let mut wrong = host.info.clone();
    wrong.key = NO_KEY.into();
    assert!(RawClient::connect(&wrong).await.is_err());
    let mut client = host.client().await;
    assert_eq!(
        refusal(&mut client, route(LINKED_MODULE_ID, "/etc")).await,
        None
    );
    assert_eq!(
        refusal(&mut client, serde_json::json!({"op": "host.shutdown"})).await,
        None
    );
    host.ended().await.expect("the user's stop");
}

#[tokio::test]
async fn a_door_that_another_user_can_change_starts_no_host() {
    for mode in [0o775, 0o757] {
        let door = door(mode);
        let served = person(door.path(), me() + 1, None);
        let host = TestHost::try_start_with(TestHandler::new(), |config| {
            config.person = Some(served);
        });
        // The harness can see the private publication ahead of the door. The host ends with an error either way.
        if let Ok(host) = host.await {
            assert!(host.ended().await.is_err(), "{mode:o}");
        }
        assert_eq!(std::fs::read_dir(door.path()).unwrap().count(), 0);
    }
}

#[test]
fn the_operator_is_no_person() {
    for uid in [0, me()] {
        let refused = person(Path::new("/"), uid, None).check().unwrap_err();
        assert_eq!(
            refused.to_string(),
            "the person is root or the daemon's own user"
        );
    }
}

#[test]
fn a_home_whose_links_the_host_would_follow_is_refused() {
    // A plain mount: the host could write there, and a link would lead it anywhere.
    let home = support::temp_data_root();
    let mut served = person(home.path(), me() + 1, None);
    served.homes = vec![home.path().to_path_buf()];
    let refused = served.check().expect_err("not sealed").to_string();
    assert!(refused.contains("nosymfollow") && refused.contains(home.path().to_str().unwrap()));
    served.homes = vec![home.path().join("absent")];
    assert!(served.check().is_err());
}
