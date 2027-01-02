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
    fn role(&self, role: &str, uid: u32, at: &Path) -> Child {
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
            .uid(uid)
            .gid(uid)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the role starts")
    }

    /// What the user `uid` hears from the socket in `dir`.
    fn heard(&self, uid: u32, dir: &Path) -> serde_json::Value {
        let caller = self.role("caller", uid, dir).wait_with_output().unwrap();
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
    // A door whose file holds a key that everyone can read.
    let keyed = room.0.path().join("keyed");
    std::fs::create_dir(&keyed).unwrap();
    let file = serde_json::json!({
        "setup_socket": keyed.join("setup.sock"), "key": vec![7; 32],
        "daemon_id": vec![1; 16], "pid": 1, "daemon_ver": "eidnara-host/test",
    });
    std::fs::write(keyed.join("connection.json"), file.to_string()).unwrap();
    for (path, mode) in [
        (keyed.join("connection.json"), 0o644),
        (keyed.clone(), 0o755),
    ] {
        open(&path, mode);
        chown(&path, Some(HOST), Some(HOST)).unwrap();
    }
    assert_eq!(room.heard(ANN, &keyed)["code"], "discovery_insecure");

    let mut host = Ends(room.role("host", HOST, room.0.path()));
    let started = Instant::now();
    while !room.door().join("connection.json").exists() {
        assert!(started.elapsed() < Duration::from_secs(20), "no door");
        std::thread::sleep(Duration::from_millis(10));
    }

    let person = serde_json::json!({
        "answer": "echoed", "outside": "host.outside_home", "stop": "host.operator_only",
    });
    let nobody = serde_json::json!({ "code": "authentication_failed", "bytes": 0 });
    assert_eq!(room.heard(ANN, &room.door()), person);
    assert_eq!(room.heard(BOB, &room.door()), nobody);
    let shut = room.heard(ANN, &room.private());
    assert_eq!(
        shut["errno"],
        rustix::io::Errno::ACCESS.raw_os_error(),
        "the host's own side is shut"
    );
    // With every mode on the way opened the kernel's word for the caller still stands.
    for dir in [room.data(), room.data().join("eidnara"), room.private()] {
        open(&dir, 0o755);
    }
    open(&room.private().join("connection.json"), 0o644);
    open(&room.private().join("setup.sock"), 0o666);
    assert_eq!(room.heard(ANN, &room.private()), person);
    assert_eq!(room.heard(BOB, &room.private()), nobody);

    // Root is the operator, and its stop is taken.
    let operator = serde_json::json!({
        "answer": "echoed", "outside": "echoed", "stop": "taken",
    });
    assert_eq!(room.heard(ROOT, &room.door()), operator);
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

/// A client of this user at the socket in `dir`: what it gets in a home, outside each home, and for a stop.
async fn caller(dir: &Path) -> serde_json::Value {
    let file = dir.join("connection.json");
    let client = match Client::connect(&file).await {
        Ok(client) => client,
        Err(error) => {
            let code = error.code();
            return match UnixStream::connect(dir.join("setup.sock")) {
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
