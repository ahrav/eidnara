//! A host under a user of its own. The tests have one user, so they tell the host that its operator, or the person, is
//! another one; what the kernel answers between two users is asked on a machine that has two.

mod support;

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use host_runtime::person::{NO_KEY, Person};
use support::raw_client::{self, Discovered, RawClient, TY_ERROR, TY_RESPONSE};
use support::{Event, LINKED_MODULE_ID, TestHandler, TestHost};

/// Ends a wait for what a host without a fault does at once, so a busy machine fails no test.
const BUDGET: Duration = Duration::from_secs(60);

fn me() -> u32 {
    rustix::process::geteuid().as_raw()
}

fn set_mode(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("mode");
}

/// A directory for a door, in one that is this user's alone.
struct Dir {
    above: tempfile::TempDir,
    door: PathBuf,
}

impl Dir {
    fn path(&self) -> &Path {
        &self.door
    }
}

fn door(mode: u32) -> Dir {
    let above = support::temp_data_root();
    let door = above.path().join("run");
    std::fs::create_dir(&door).expect("the door");
    set_mode(&door, mode);
    Dir { above, door }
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

/// Why a host for `person` does not start. It has served nobody by then, and its store was not opened.
async fn no_start(person: Person) -> String {
    let handler = TestHandler::new();
    let host = TestHost::try_start_with(handler.clone(), |config| config.person = Some(person));
    let refused = host.await.err().expect("no host").to_string();
    assert!(!handler.events().contains(&Event::Initialized), "{refused}");
    refused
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
    if me() == 0 {
        return; // Root is the operator of every host. The test of two users has its callers there.
    }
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
            // As the portable gateway names a workspace without a folder.
            ("/proc/eidnara-workspace/./00ff", false),
            ("/proc/eidnara-workspace/../1", true),
            ("/proc/eidnara-workspaces", true),
        ] {
            let refused = refused.then_some("outside_home");
            let answer = refusal(&mut client, route(LINKED_MODULE_ID, root)).await;
            assert_eq!(answer.as_deref(), refused, "{root}");
        }
    }
    assert_eq!(
        host.handler.binds().len(),
        8,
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
    if me() == 0 {
        return; // As above.
    }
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
        let ended = tokio::time::timeout(BUDGET, read).await;
        assert!(ended.is_ok_and(|end| end.unwrap_or(0) == 0) && heard.is_empty());
    }
    assert!(host.handler.binds().is_empty());
    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn the_operator_gives_every_command_at_each_socket() {
    for side in [0, 1] {
        let door = door(0o755);
        let (host, sides) = started(door.path(), person(door.path(), me() + 1, Some(me()))).await;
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
async fn a_door_where_another_user_can_put_a_name_starts_no_host() {
    let linked = door(0o755);
    let link = linked.above.path().join("link");
    std::os::unix::fs::symlink(linked.above.path(), &link).unwrap();
    // Nobody can rename what stands in a sticky directory, and anybody can have made it there.
    let sticky = door(0o755);
    set_mode(sticky.above.path(), 0o1777);
    let open = [door(0o775), door(0o757)];
    for at in [
        &open[0].door,
        &open[1].door,
        &sticky.door,
        &link.join("run"),
        &linked.door.join("absent"),
        Path::new("run"),
    ] {
        let refused = no_start(person(at, me() + 1, Some(me() + 2))).await;
        assert!(refused.contains("refusing insecure"), "{at:?}: {refused}");
    }
    for empty in open.iter().chain([&linked, &sticky]) {
        assert_eq!(std::fs::read_dir(empty.path()).unwrap().count(), 0);
    }
}

#[tokio::test]
async fn a_door_in_the_hosts_own_directory_starts_no_host() {
    let host = TestHost::try_start_with(TestHandler::new(), |config| {
        let own = config.data_dir.as_ref().unwrap().join("eidnara/run");
        std::fs::create_dir_all(&own).unwrap();
        for dir in [own.parent().unwrap(), &own] {
            set_mode(dir, 0o700);
        }
        config.person = Some(person(&own, me() + 1, Some(me() + 2)));
    });
    let refused = host.await.err().expect("no host").to_string();
    assert!(refused.contains("the daemon's own directory"), "{refused}");
}

/// What the door of a host holds, by name, with what each file says. A socket says nothing.
fn held(door: &Path) -> Vec<(String, Option<String>)> {
    let entries = std::fs::read_dir(door).unwrap().map(|entry| entry.unwrap());
    let mut held: Vec<_> = entries
        .map(|entry| {
            let name = entry.file_name().into_string().unwrap();
            (name, std::fs::read_to_string(entry.path()).ok())
        })
        .filter(|(name, _)| name != "door.lock")
        .collect();
    held.sort();
    held
}

#[tokio::test]
async fn a_host_that_gets_no_door_leaves_what_stands_there() {
    let door = door(0o755);
    for name in ["connection.json", "setup.sock"] {
        std::fs::write(door.path().join(name), "another's").unwrap();
    }
    let before = held(door.path());
    let served = person(door.path(), me() + 1, Some(me() + 2));
    let host = TestHost::try_start_with(TestHandler::new(), |config| config.person = Some(served));
    assert!(host.await.is_err());
    assert_eq!(held(door.path()), before);
}

#[tokio::test]
async fn a_door_has_one_host_at_a_time() {
    let door = door(0o755);
    let served = || person(door.path(), me(), Some(me() + 1));
    let (first, sides) = started(door.path(), served()).await;
    let before = held(door.path());
    // The second host has a data root of its own, so no lock there keeps it out.
    let second = TestHost::try_start_with(TestHandler::new(), |config| {
        config.person = Some(served());
    });
    let refused = second.await.err().expect("no second host").to_string();
    assert!(
        refused.contains("another daemon has this door"),
        "{refused}"
    );
    assert_eq!(held(door.path()), before);
    let client = RawClient::connect(&sides[1]).await;
    assert!(client.is_ok(), "the first host serves on at its door");
    drop(client);
    first.shutdown_gracefully().await;
    assert_eq!(held(door.path()), []);
    let (third, _) = started(door.path(), served()).await;
    third.shutdown_gracefully().await;
}

#[tokio::test]
async fn a_host_takes_over_what_a_dead_one_left_and_follows_no_link_to_it() {
    let door = door(0o755);
    let elsewhere = door.above.path().join("elsewhere");
    std::fs::write(&elsewhere, "the host's own").unwrap();
    set_mode(&elsewhere, 0o600);
    for name in ["connection.json", "connection.part"] {
        std::os::unix::fs::symlink(&elsewhere, door.path().join(name)).unwrap();
    }
    drop(std::os::unix::net::UnixListener::bind(door.path().join("setup.sock")).unwrap());
    let (host, sides) = started(door.path(), person(door.path(), me(), Some(me() + 1))).await;
    assert!(RawClient::connect(&sides[1]).await.is_ok());
    host.shutdown_gracefully().await;
    assert_eq!(
        std::fs::read_to_string(&elsewhere).unwrap(),
        "the host's own"
    );
    let mode = elsewhere.metadata().unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
}

#[tokio::test]
async fn a_host_that_ends_leaves_what_has_taken_the_place_of_its_own() {
    let door = door(0o755);
    let (host, _) = started(door.path(), person(door.path(), me(), Some(me() + 1))).await;
    for name in ["connection.json", "setup.sock"] {
        let next = door.above.path().join("next");
        std::fs::write(&next, "another's").unwrap();
        std::fs::rename(&next, door.path().join(name)).unwrap();
    }
    let replaced = held(door.path());
    host.shutdown_gracefully().await;
    assert_eq!(held(door.path()), replaced);
}

#[tokio::test]
async fn nobody_whom_the_kernel_does_not_tell_apart_is_served() {
    let door = door(0o755);
    for uid in [0, me()] {
        let refused = no_start(person(door.path(), uid, None)).await;
        let why = "the person is root or the daemon's own user";
        assert!(refused.contains(why), "{refused}");
    }
    // The kernel's number for each user whom a user namespace does not map.
    let overflow = std::fs::read_to_string("/proc/sys/kernel/overflowuid").unwrap();
    let overflow = overflow.trim().parse().unwrap();
    let refused = no_start(person(door.path(), overflow, None)).await;
    assert!(refused.contains("stands for many users"), "{refused}");
}

#[tokio::test]
async fn a_home_whose_links_the_host_would_follow_is_refused() {
    // A plain mount: the host could write there, and a link would lead it anywhere.
    let (door, home) = (door(0o755), support::temp_data_root());
    let mut served = person(door.path(), me() + 1, None);
    for folder in [home.path().to_path_buf(), home.path().join("absent")] {
        served.homes = vec![folder.clone()];
        let refused = no_start(served.clone()).await;
        assert!(refused.contains("nosymfollow"), "{refused}");
        assert!(refused.contains(folder.to_str().unwrap()), "{refused}");
    }
    assert_eq!(std::fs::read_dir(door.path()).unwrap().count(), 0);
}
