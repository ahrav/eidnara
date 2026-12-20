//! The portable gateway over a fixture daemon at three of its bounds that no other test reaches: the daemon's
//! connection bound, a commit the daemon refuses at a failed sync of its commit log, and a daemon whose store
//! did not open when it started.
//!
//! The first two tests fail on the daemon's bound of five live connections, which every client of the daemon
//! shares: a gateway holds one connection for its binding's life, and the daemon releases a closed connection a
//! moment after the client's close returns. The third test fails on a commit that the daemon answers
//! `unavailable` with `store_unavailable` and that a daemon started later on the same store serves. The fourth
//! fails on a daemon that opens its store once, when it starts, and serves no memory for the rest of its life
//! when that open fails.
//!
//! The sync fault is made in the fixture process alone: the library `support/storage_fault.c`, built here with
//! the C compiler the workspace's own build already needs and preloaded into the fixture, refuses `fsync` and
//! `fdatasync` under the fixture's state root while a flag file holds the word `fsync`. Nothing outside that
//! state root is touched.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

mod support;

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use host_runtime::TargetKind;
use portable_contract::{BindAnswer, BindBody, BindRequest, FindRequest, Refusal};
use portable_gateway::{Gateway, GatewayConfig, Received, SeedError, SeedStatement, Written, seed};
use support::direct_host::{FixtureProcess, Launch, wait_for_store};

/// The storage-fault library's source; its head states its words and its limits.
const STORAGE_FAULT_SOURCE: &str = include_str!("support/storage_fault.c");

/// Builds the storage-fault library in `directory` and answers its path.
fn storage_fault_library(directory: &Path) -> PathBuf {
    let source = directory.join("storage_fault.c");
    let library = directory.join("libstorage_fault.so");
    std::fs::write(&source, STORAGE_FAULT_SOURCE).expect("the library's source is written");
    let output = Command::new("cc")
        .args(["-shared", "-fPIC", "-O1", "-o"])
        .arg(&library)
        .arg(&source)
        .arg("-ldl")
        .output()
        .expect("the C compiler runs");
    assert!(
        output.status.success(),
        "the storage-fault library did not build:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    library
}

/// A fixture daemon on a state root of its own, with the storage-fault library preloaded.
struct Daemon {
    fixture: FixtureProcess,
    scratch: tempfile::TempDir,
}

impl Daemon {
    /// Starts a daemon on the state root under `scratch`. With `ready` it waits until the daemon's stores are
    /// open, through a client of the test's own that is closed again, so the daemon's connections are all free
    /// for gateways.
    async fn start_in(scratch: tempfile::TempDir, ready: bool) -> Self {
        let root = scratch.path().join("state");
        let _ = std::fs::create_dir(&root);
        let _ = std::fs::create_dir(scratch.path().join("home"));
        let library = scratch.path().join("libstorage_fault.so");
        let library = if library.is_file() {
            library
        } else {
            storage_fault_library(scratch.path())
        };
        let fixture = Launch::at(root.clone())
            .env("LD_PRELOAD", library.to_str().unwrap())
            .env(
                "EIDNARA_TEST_FAULT_FLAG",
                scratch.path().join("fault").to_str().unwrap(),
            )
            .env("EIDNARA_TEST_FAULT_ROOT", root.to_str().unwrap())
            .start();
        if ready {
            let client = fixture.client().await;
            let route = fixture
                .open_route(&client, "context", TargetKind::ToolProvider, "readiness")
                .await;
            wait_for_store(&client, route, "readiness").await;
            client.close().await.expect("the readiness client closes");
            // The daemon releases a closed connection a moment after the close returns.
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        Self { fixture, scratch }
    }

    async fn start() -> Self {
        Self::start_in(tempfile::tempdir().expect("scratch directory"), true).await
    }

    fn config(&self) -> GatewayConfig {
        GatewayConfig::new(self.fixture.connection_file())
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }

    /// Makes every sync under the state root fail, or pass again.
    fn fail_syncs(&self, fail: bool) {
        let flag = self.scratch.path().join("fault");
        if fail {
            std::fs::write(&flag, b"fsync").expect("the flag is written");
        } else {
            std::fs::remove_file(&flag).expect("the flag is removed");
        }
    }

    /// Ends the daemon with SIGKILL and answers its scratch directory, which holds the state root.
    fn ended(self) -> tempfile::TempDir {
        let Self {
            mut fixture,
            scratch,
        } = self;
        fixture.kill();
        scratch
    }
}

fn bind_request(workspace: &str) -> BindRequest {
    BindRequest {
        request_id: "b-1".to_owned(),
        versions: vec![1],
        workspace: workspace.to_owned(),
        principal: "p-1".to_owned(),
        host_session: "s-1".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: None,
        existing_project: false,
    }
}

/// The handle of a bound answer, or the refusal.
fn bound(answer: &BindAnswer) -> Result<String, Refusal> {
    match &answer.body {
        BindBody::Bound { handle, .. } => Ok(handle.clone()),
        BindBody::Refused { refusal, .. } => Err(*refusal),
    }
}

/// A host that keeps eight principals' memory apart binds eight workspaces, each through a gateway of its own,
/// since a gateway process holds one binding. The daemon runs and no other client is connected, so each Bind is
/// bound: Bind's closed list holds no refusal for a daemon that runs and is reached.
#[tokio::test]
async fn eight_gateways_bind_on_one_daemon_at_once() {
    let daemon = Daemon::start().await;
    let mut gateways = Vec::new();
    let mut answers = Vec::new();
    for index in 0..8 {
        let mut gateway = Gateway::new(daemon.config());
        let answer = gateway.bind(&bind_request(&format!("ws-{index}"))).await;
        answers.push(bound(&answer).map(|_| "bound"));
        gateways.push(gateway);
    }
    for gateway in gateways {
        gateway.close().await;
    }
    assert_eq!(answers, vec![Ok("bound"); 8]);
}

/// A client that sees its gateway end starts a new gateway and binds again, as the client rules give. One gateway
/// is bound at a time here and each is closed before the next Bind, so each Bind is bound.
#[tokio::test]
async fn a_gateway_binds_right_after_another_closed() {
    let daemon = Daemon::start().await;
    let mut refused = Vec::new();
    for cycle in 0..40 {
        let mut gateway = Gateway::new(daemon.config());
        let answer = gateway.bind(&bind_request(&format!("ws-{cycle}"))).await;
        if let Err(refusal) = bound(&answer) {
            refused.push((cycle, refusal));
        }
        gateway.close().await;
    }
    assert_eq!(refused, Vec::new(), "cycles whose Bind was refused");
}

/// Seeds `text` under `name` in the workspace `ws-alpha`, waiting out the daemon's connection bound.
async fn put(daemon: &Daemon, name: &str, text: &str) -> Result<Written, SeedError> {
    let statement = SeedStatement::Put {
        name,
        category: "DECISION",
        text,
        writer: "agent:test",
    };
    loop {
        match seed(&daemon.config(), &bind_request("ws-alpha"), &statement).await {
            Err(SeedError::Refused(Refusal::DaemonUnreachable)) => {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            answer => return answer,
        }
    }
}

/// The keys a Find of `query` answers in the workspace `ws-alpha`, with its report of the memory source.
async fn found(daemon: &Daemon, query: &str) -> (Vec<String>, serde_json::Value) {
    let mut gateway = Gateway::new(daemon.config());
    let handle = loop {
        match bound(&gateway.bind(&bind_request("ws-alpha")).await) {
            Ok(handle) => break handle,
            Err(Refusal::DaemonUnreachable) => tokio::time::sleep(Duration::from_millis(50)).await,
            Err(refusal) => panic!("Bind refused with {refusal:?}"),
        }
    };
    let request = FindRequest {
        request_id: "f-1".to_owned(),
        handle,
        query: query.to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 32,
        deadline_ms: 5000,
        candidates: None,
    };
    let answer = serde_json::to_value(gateway.find(&request, Received::now()).await).unwrap();
    gateway.close().await;
    let keys = answer["results"]
        .as_array()
        .expect("a found answer")
        .iter()
        .map(|result| result["key"].as_str().unwrap().to_owned())
        .collect();
    (keys, answer["sources"][0].clone())
}

/// A commit that the daemon answers as not written stays unwritten. The sync of the commit log fails once, the
/// daemon refuses the commit, and the seeding function reports that the daemon wrote nothing; the same daemon's
/// Find does not serve the memory. The daemon then ends before its next write, and a daemon started on the same
/// store must not serve the memory either: no write that anyone was told of lies between the two Finds.
#[tokio::test]
async fn a_commit_the_daemon_refused_at_a_failed_sync_is_not_served_after_a_restart() {
    let daemon = Daemon::start().await;
    let kept = put(&daemon, "kept", "alpha kept").await.expect("seeded");
    let complete =
        serde_json::json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    assert_eq!(
        found(&daemon, "alpha").await,
        (vec![kept.object_id.clone()], complete.clone())
    );

    daemon.fail_syncs(true);
    let refused = put(&daemon, "refused", "alpha refused").await;
    daemon.fail_syncs(false);
    match refused {
        // An answer that the commit may have taken effect promises nothing about a later Find.
        Err(SeedError::Unknown(_)) => return,
        Err(SeedError::Rejected(_)) => {}
        answer => panic!("a commit whose sync failed answered {answer:?}"),
    }
    assert_eq!(
        found(&daemon, "alpha").await,
        (vec![kept.object_id.clone()], complete.clone()),
        "the daemon that refused the commit"
    );

    let daemon = Daemon::start_in(daemon.ended(), true).await;
    assert_eq!(
        found(&daemon, "alpha").await,
        (vec![kept.object_id], complete),
        "a daemon started on the same store after the refused commit"
    );
}

/// Sets a directory's mode back when the test ends, so the scratch directory can be removed.
struct Mode<'a>(&'a Path, u32);

impl Drop for Mode<'_> {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(self.0, std::fs::Permissions::from_mode(self.1));
    }
}

/// A Find answers again once what kept the daemon's store from opening is gone. A daemon is started while the
/// directory of its store cannot be written, as a data root whose permissions are set a moment too late, and the
/// directory is made writable again. The caller's action for `unavailable` is to resend later, so within ten
/// seconds a Find answers the workspace's memory.
#[tokio::test]
async fn a_find_answers_again_once_the_store_directory_is_writable() {
    let daemon = Daemon::start().await;
    let kept = put(&daemon, "kept", "alpha kept").await.expect("seeded");
    let complete =
        serde_json::json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    assert_eq!(
        found(&daemon, "alpha").await,
        (vec![kept.object_id.clone()], complete.clone())
    );

    let scratch = daemon.ended();
    let store_directory = scratch.path().join("state/eidnara/context");
    let writable = std::fs::metadata(&store_directory)
        .expect("the store's directory")
        .permissions()
        .mode()
        & 0o7777;
    std::fs::set_permissions(&store_directory, std::fs::Permissions::from_mode(0o500))
        .expect("the directory is made read-only");
    let restore = Mode(&store_directory, writable);
    let daemon = Daemon::start_in(scratch, false).await;
    // The daemon's one attempt to open its store ends within this time.
    tokio::time::sleep(Duration::from_secs(2)).await;
    drop(restore);

    let mut answer = found(&daemon, "alpha").await;
    for _ in 0..20 {
        if answer.1 == complete {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
        answer = found(&daemon, "alpha").await;
    }
    assert_eq!(
        answer,
        (vec![kept.object_id], complete),
        "ten seconds after the store's directory was writable again"
    );
}
