//! A host under a user of its own and the callers of other users, with the kernel between them.
//!
//! The test needs root, which starts the host as one user and each caller as another. The numbers need no account.

mod support;

use std::io::Read as _;
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _, chown};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use host_runtime::person::Person;
use host_runtime::{
    Client, HostConfig, RequestOptions, RouteIdentity, RouteTarget, TargetKind,
    read_connection_file,
};

const ROLE: &str = "EIDNARA_TWO_USERS_ROLE";
const ROOM: &str = "EIDNARA_TWO_USERS_ROOM";
const SOCKET: &str = "EIDNARA_TWO_USERS_SOCKET";
const ROOT: u32 = 0;
const HOST: u32 = 61_001;
const ANN: u32 = 61_002;
const BOB: u32 = 61_003;

struct Room(tempfile::TempDir);

/// A process that ends with the test.
struct Ends(Child);

impl Drop for Ends {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Room {
    fn data(&self) -> PathBuf {
        self.0.path().join("data")
    }

    fn private(&self) -> PathBuf {
        self.data().join("eidnara/run")
    }

    fn door(&self) -> PathBuf {
        self.0.path().join("door/eidnara/run")
    }

    /// This test's program in the role `role`, as the user `uid`.
    fn role(&self, role: &str, uid: u32, at: &Path, socket: &Path) -> Child {
        Command::new(self.0.path().join("program"))
            .args([
                "--exact",
                "a_role",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(ROLE, role)
            .env(ROOM, at)
            .env(SOCKET, socket)
            .uid(uid)
            .gid(uid)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the role starts")
    }

    /// What the user `uid` hears by the connection file in `dir` or, where no client takes that, from `socket`.
    fn heard(&self, uid: u32, dir: &Path, socket: &Path) -> serde_json::Value {
        let caller = self
            .role("caller", uid, dir, socket)
            .wait_with_output()
            .unwrap();
        let said = String::from_utf8(caller.stdout).unwrap();
        let heard = said.lines().find_map(|line| line.strip_prefix("HEARD "));
        assert!(
            caller.status.success() && heard.is_some(),
            "user {uid}: {said}"
        );
        serde_json::from_str(heard.unwrap()).unwrap()
    }
}

#[test]
#[ignore = "needs root: the continuous integration runs it in a step of its own"]
fn each_socket_of_a_host_asks_the_kernel_who_dials() {
    assert!(rustix::process::geteuid().is_root(), "this test needs root");
    // Each of the users has to reach what the test makes.
    rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o022));
    let room = Room(tempfile::tempdir_in("/tmp").unwrap());
    let open = |path: &Path, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    open(room.0.path(), 0o755);
    std::fs::copy(
        std::env::current_exe().unwrap(),
        room.0.path().join("program"),
    )
    .unwrap();
    for (dir, mode) in [(room.data(), 0o700), (room.door(), 0o755)] {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o755)
            .create(&dir)
            .unwrap();
        open(&dir, mode);
        chown(&dir, Some(HOST), Some(HOST)).unwrap();
    }
    // A directory as the host's door is one, with `file` in it.
    let another_door = |name: &str, file: &serde_json::Value| {
        let dir = room.0.path().join(name);
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("connection.json"), file.to_string()).unwrap();
        for (path, mode) in [(dir.join("connection.json"), 0o644), (dir.clone(), 0o755)] {
            open(&path, mode);
            chown(&path, Some(HOST), Some(HOST)).unwrap();
        }
        dir
    };
    let keyed = serde_json::json!({
        "setup_socket": "/nowhere/setup.sock", "key": vec![7; 32], "daemon_id": vec![1; 16],
        "pid": 1, "daemon_ver": "eidnara-host/test",
    });
    let keyed = another_door("keyed", &keyed);
    let refused = room.heard(ANN, &keyed, &keyed.join("setup.sock"));
    assert_eq!(
        refused["code"], "discovery_insecure",
        "everyone can read that key"
    );

    let mut host = Ends(room.role("host", HOST, room.0.path(), Path::new("")));
    let started = Instant::now();
    while !room.door().join("connection.json").exists() {
        assert!(started.elapsed() < Duration::from_secs(20), "no door");
        std::thread::sleep(Duration::from_millis(10));
    }

    let person = serde_json::json!({
        "answer": "echoed", "outside": "host.outside_home", "stop": "host.operator_only",
    });
    let nobody = serde_json::json!({ "code": "authentication_failed", "bytes": 0 });
    let (door, private) = (room.door(), room.private());
    let (at_door, own) = (door.join("setup.sock"), private.join("setup.sock"));
    assert_eq!(room.heard(ANN, &door, &at_door), person);
    assert_eq!(room.heard(BOB, &door, &at_door), nobody);
    let shut = room.heard(ANN, &private, &own);
    let denied = rustix::io::Errno::ACCESS.raw_os_error();
    assert_eq!(shut["errno"], denied, "the host's own side is shut");

    // With every mode on the way opened, and a file that leads there, the kernel's word for the caller still stands.
    for dir in [room.data(), room.data().join("eidnara"), private.clone()] {
        open(&dir, 0o755);
    }
    open(&own, 0o666);
    let file = std::fs::read(private.join("connection.json")).unwrap();
    let copy = another_door("copy", &serde_json::from_slice(&file).unwrap());
    assert_eq!(room.heard(ANN, &copy, &own), person);
    assert_eq!(room.heard(BOB, &copy, &own), nobody);

    // Root is the operator, and its stop is taken.
    let operator = serde_json::json!({
        "answer": "echoed", "outside": "echoed", "stop": "taken",
    });
    assert_eq!(room.heard(ROOT, &door, &at_door), operator);
    assert!(host.0.wait().unwrap().success());
}

#[test]
#[ignore = "a child role that its parent test starts"]
fn a_role() {
    let Ok(role) = std::env::var(ROLE) else {
        return;
    };
    let at = PathBuf::from(std::env::var_os(ROOM).unwrap());
    let runtime = tokio::runtime::Runtime::new().unwrap();
    match role.as_str() {
        "host" => runtime.block_on(host(&at)),
        "caller" => {
            let heard = runtime.block_on(caller(&at));
            println!("\nHEARD {heard}");
        }
        other => panic!("no role {other}"),
    }
}

async fn host(room: &Path) {
    let config = HostConfig {
        data_dir: Some(room.join("data")),
        daemon_ver: "eidnara-host/test".to_owned(),
        person: Some(Person {
            uid: ANN,
            door: room.join("door/eidnara/run"),
            homes: vec!["/home/ann".into()],
            operator: None,
        }),
        ..HostConfig::default()
    };
    host_runtime::run(support::TestHandler::new(), config, Default::default())
        .await
        .expect("the host ends by a stop");
}

/// A client of this user by the connection file in `dir`: what it gets in a home, outside each home, and for a stop.
async fn caller(dir: &Path) -> serde_json::Value {
    let file = dir.join("connection.json");
    let client = match Client::connect(&file).await {
        Ok(client) => client,
        Err(error) => {
            let code = error.code();
            return match UnixStream::connect(std::env::var_os(SOCKET).unwrap()) {
                Err(error) => {
                    serde_json::json!({ "code": code, "errno": error.raw_os_error() })
                }
                Ok(mut stream) => {
                    // The zeros that everyone may read are all that there is to know of this host.
                    assert_eq!(read_connection_file(&file).unwrap().key, [0; 32]);
                    stream
                        .set_read_timeout(Some(Duration::from_secs(1)))
                        .unwrap();
                    let bytes = stream
                        .read_to_end(&mut Vec::new())
                        .expect("the host closes it");
                    serde_json::json!({ "code": code, "bytes": bytes })
                }
            };
        }
    };
    let mut answers = Vec::new();
    for root in ["/home/ann/work", "/etc"] {
        answers.push(echoed(&client, root).await);
    }
    let stop = match client.host_shutdown().await {
        Ok(()) => "taken".to_owned(),
        Err(error) => error.code().to_owned(),
    };
    serde_json::json!({ "answer": answers[0], "outside": answers[1], "stop": stop })
}

async fn echoed(client: &Client, root: &str) -> String {
    let target = RouteTarget {
        kind: TargetKind::ToolProvider,
        module_id: support::LINKED_MODULE_ID.to_owned(),
    };
    let identity = RouteIdentity {
        project_root: root.into(),
        harness: "opencode".to_owned(),
        session: "s".to_owned(),
        principal: None,
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: Default::default(),
        provider_addresses: Default::default(),
    };
    let route = match client.open_route(target, identity).await {
        Ok(route) => route,
        Err(error) => return error.code().to_owned(),
    };
    let body = support::echo_body("across two users");
    let answer = client
        .request(route, body.clone(), RequestOptions::default())
        .await;
    assert_eq!(answer.expect("an answer").body, body);
    "echoed".to_owned()
}
