//! A host under a user of its own and the callers of other users, with the kernel between them.
//!
//! The tests need root, which mounts a home and starts the host as one user and each caller as another. The numbers need
//! no account.

mod support;

use std::io::Read as _;
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _, chown};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use host_runtime::person::{NO_FOLDER, Person};
use host_runtime::{
    Client, HostConfig, RequestOptions, RouteIdentity, RouteTarget, TargetKind,
    read_connection_file,
};
use rustix::mount::{MountFlags, UnmountFlags};

const ROLE: &str = "EIDNARA_TWO_USERS_ROLE";
const ROOM: &str = "EIDNARA_TWO_USERS_ROOM";
const SOCKET: &str = "EIDNARA_TWO_USERS_SOCKET";
const HOME: &str = "EIDNARA_TWO_USERS_HOME";
const ROOT: u32 = 0;
const HOST: u32 = 61_001;
const ANN: u32 = 61_002;
const BOB: u32 = 61_003;

/// How long a process of a machine under load has for its next step.
const PATIENCE: Duration = Duration::from_secs(60);

struct Room(tempfile::TempDir);

const SEALED: MountFlags = MountFlags::RDONLY.union(NO_LINKS);
/// `MS_NOSYMFOLLOW` of mount(2).
const NO_LINKS: MountFlags = MountFlags::from_bits_retain(0x100);

/// A file system of its own at a directory. It goes with the test.
struct Mounted(PathBuf);

impl Mounted {
    fn at(path: PathBuf) -> Self {
        std::fs::create_dir_all(&path).unwrap();
        rustix::mount::mount("none", &path, "tmpfs", MountFlags::empty(), None).unwrap();
        Self(path)
    }

    fn with(&self, flags: MountFlags) {
        rustix::mount::mount_remount(&self.0, MountFlags::BIND | flags, "").unwrap();
    }
}

impl Drop for Mounted {
    fn drop(&mut self) {
        let _ = rustix::mount::unmount(&self.0, UnmountFlags::DETACH);
    }
}

fn open(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
}

/// A room that each of the users can reach.
fn room() -> Room {
    assert!(rustix::process::geteuid().is_root(), "this test needs root");
    rustix::process::umask(rustix::fs::Mode::from_raw_mode(0o022));
    let room = Room(tempfile::tempdir_in("/tmp").unwrap());
    open(room.0.path(), 0o755);
    room
}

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

    fn home(&self) -> PathBuf {
        self.0.path().join("home/ann")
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
            .env(HOME, self.home())
            .uid(uid)
            // Another number than the user's, so that neither is taken for the other.
            .gid(uid + 1_000)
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
fn a_home_is_judged_with_every_mount_in_it() {
    let room = room();
    let door = room.0.path().join("door");
    std::fs::create_dir(&door).unwrap();
    let home = Mounted::at(room.home());
    for folder in ["work", "later"] {
        std::fs::create_dir(home.0.join(folder)).unwrap();
    }
    let person = Person {
        uid: ANN,
        door,
        homes: vec![home.0.clone()],
        #[cfg(feature = "test-support")]
        operator: None,
    };
    let refused = |open: &Path| {
        let why = person.check().expect_err("an open mount").to_string();
        let what = format!("{} is not mounted with ro and nosymfollow", open.display());
        assert_eq!(why, what);
    };
    for flags in [MountFlags::empty(), MountFlags::RDONLY, NO_LINKS] {
        home.with(flags);
        refused(&home.0);
    }
    home.with(SEALED);
    person.check().expect("a sealed home");
    let inner = Mounted::at(home.0.join("work"));
    for flags in [MountFlags::empty(), MountFlags::RDONLY, NO_LINKS] {
        inner.with(flags);
        refused(&inner.0);
    }
    inner.with(SEALED);
    person.check().expect("a sealed home in every part");
}

#[test]
#[ignore = "needs root: the continuous integration runs it in a step of its own"]
fn each_socket_of_a_host_asks_the_kernel_who_dials() {
    let room = room();
    let program = room.0.path().join("program");
    std::fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
    open(&program, 0o755);
    let home = Mounted::at(room.home());
    for folder in ["work", "later"] {
        std::fs::create_dir(home.0.join(folder)).unwrap();
    }
    std::os::unix::fs::symlink("/etc", home.0.join("link")).unwrap();
    home.with(SEALED);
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
        assert!(started.elapsed() < PATIENCE, "no door");
        std::thread::sleep(Duration::from_millis(10));
    }

    // A mount that the daemon has not seen at its start, as open as the one below it is sealed.
    let later = Mounted::at(home.0.join("later"));

    let person = serde_json::json!({
        "home": "echoed", "work": "echoed", "work/absent": "echoed", "no folder": "echoed",
        "etc": "host.outside_home", "link": "host.outside_home", "link/ssl": "host.outside_home",
        "later": "host.outside_home", "stop": "host.operator_only",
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

    // A door of the host's user whose file names a socket that somebody else serves.
    let theirs = room.0.path().join("theirs");
    std::fs::create_dir(&theirs).unwrap();
    chown(&theirs, Some(BOB), Some(BOB)).unwrap();
    let served = theirs.join("setup.sock");
    let server = room.role("server", BOB, &theirs, &served);
    let started = Instant::now();
    while !served.exists() {
        assert!(started.elapsed() < PATIENCE, "nobody serves");
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut file: serde_json::Value = serde_json::from_slice(&file).unwrap();
    file["setup_socket"] = served.to_str().unwrap().into();
    let astray = another_door("astray", &file);
    // The one dial of that socket is the client's.
    let heard = room.heard(ANN, &astray, &astray.join("absent"));
    assert_eq!(heard["code"], "authentication_failed");
    let server = server.wait_with_output().unwrap();
    let said = String::from_utf8(server.stdout).unwrap();
    assert!(
        said.contains("\nHEARD 0"),
        "the client says nothing: {said}"
    );

    // Root is the operator, and its stop is taken. It is asked for no home either.
    drop(later);
    let mut operator = person.clone();
    for (root, answer) in operator.as_object_mut().unwrap() {
        *answer = if root == "stop" { "taken" } else { "echoed" }.into();
    }
    assert_eq!(room.heard(ROOT, &door, &at_door), operator);
    let stopped = Instant::now();
    let ended = loop {
        if let Some(ended) = host.0.try_wait().unwrap() {
            break ended;
        }
        assert!(stopped.elapsed() < PATIENCE, "the host goes on");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(ended.success());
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
        "server" => {
            let socket = PathBuf::from(std::env::var_os(SOCKET).unwrap());
            let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
            open(&socket, 0o666);
            let (mut dialed, _) = listener.accept().unwrap();
            dialed.set_read_timeout(Some(PATIENCE)).unwrap();
            println!("\nHEARD {}", dialed.read(&mut [0; 1]).unwrap());
        }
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
            homes: vec![std::env::var_os(HOME).unwrap().into()],
            #[cfg(feature = "test-support")]
            operator: None,
        }),
        ..HostConfig::default()
    };
    host_runtime::run(support::TestHandler::new(), config, Default::default())
        .await
        .expect("the host ends by a stop");
}

/// A client of this user by the connection file in `dir`: what it gets for each root and for a stop.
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
                    stream.set_read_timeout(Some(PATIENCE)).unwrap();
                    let bytes = stream
                        .read_to_end(&mut Vec::new())
                        .expect("the host closes it");
                    serde_json::json!({ "code": code, "bytes": bytes })
                }
            };
        }
    };
    let home = PathBuf::from(std::env::var_os(HOME).unwrap());
    let folderless = format!("{NO_FOLDER}/./00ff");
    let mut answers = serde_json::Map::new();
    let inside = ["work", "work/absent", "link", "link/ssl", "later"];
    let inside = inside.map(|name| (name, home.join(name)));
    let others = [
        ("home", home),
        ("no folder", folderless.into()),
        ("etc", "/etc".into()),
    ];
    for (name, root) in inside.into_iter().chain(others) {
        let answer = echoed(&client, root.to_str().unwrap()).await;
        answers.insert(name.to_owned(), answer.into());
    }
    let stop = match client.host_shutdown().await {
        Ok(()) => "taken".to_owned(),
        Err(error) => error.code().to_owned(),
    };
    answers.insert("stop".to_owned(), stop.into());
    answers.into()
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
