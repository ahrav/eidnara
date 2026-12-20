//! The portable gateway against the fixture daemon: Bind's answers and refusals, the identity of a mapped and an
//! unmapped workspace, the internal session, the handle, and the seeding function.
//!
//! Expected digests are reference vectors computed outside this code with `sha256sum` and Python's `hashlib`;
//! the scope id of a directory's own path is computed here over the path's bytes, the daemon's documented rule.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

#[path = "portable_gateway/conformance.rs"]
mod conformance;
#[path = "portable_gateway/differential.rs"]
mod differential;
#[path = "portable_gateway/find.rs"]
mod find;
#[path = "portable_gateway/label.rs"]
mod label;
#[path = "portable_gateway/read.rs"]
mod read;
#[path = "portable_gateway/scripted.rs"]
mod scripted;

use std::collections::BTreeSet;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;
use std::process::Command;

use host_runtime::{Client, ClientRoute, RouteIdentity, RouteTarget, TargetKind};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, FindAnswer, FindRequest, MAX_REVISION, Operation, Refusal,
};
use portable_gateway::{
    Denied, Gateway, GatewayConfig, Received, SeedError, SeedMemory, SeedStatement, Written,
    internal_session, seed, unmapped_root,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use support::direct_host::{FixtureProcess, request_json, wait_for_store, workspace_root};

/// `unmapped_root("ws-alpha")`: `printf 'eidnara.portable.workspace.v1\0ws-alpha' | sha256sum`.
const ALPHA_ROOT: &str =
    "/proc/eidnara-workspace/./ebe1a80826c08b9c0decc776f37f77dc62eb68e204108d2b704c025fc6aae1b2";
/// `printf '%s' "$ALPHA_ROOT" | sha256sum`, the daemon's project digest of that root.
const ALPHA_SCOPE: &str =
    "project:d55540f8e1256d64246d7583dda11799ada71cf7fab2f2f221532646d1468a0e";
const BETA_ROOT: &str =
    "/proc/eidnara-workspace/./7e74d5c1a3cc041353e93dc2450eb6d378fcb7c7d7d0f8a1288a8bb1fbc81e33";
const BETA_SCOPE: &str = "project:a8fd1279298605d569883dd1b969d1af3d84e8c7510e4e13ccfb0386e6cdc825";

/// The instant the fixture-daemon tests receive their Finds and Reads at, and where their gateways' clock stands, so
/// the fixture's own work spends none of a request's budget.
fn start() -> std::time::Instant {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    *START.get_or_init(std::time::Instant::now)
}

/// A fixture daemon whose stores are open, a client of the test's own, and a scratch directory.
struct Daemon {
    fixture: FixtureProcess,
    client: Client,
    scratch: tempfile::TempDir,
}

impl Daemon {
    async fn start() -> Self {
        Self::over(FixtureProcess::start()).await
    }

    /// A fixture daemon over the stores under `root`, which the caller keeps, so that a test can end the daemon
    /// and start another over the same stores.
    async fn start_at(root: std::path::PathBuf) -> Self {
        Self::over(FixtureProcess::start_at(root)).await
    }

    async fn over(fixture: FixtureProcess) -> Self {
        let client = fixture.client().await;
        let route = fixture
            .open_route(&client, "context", TargetKind::ToolProvider, "readiness")
            .await;
        wait_for_store(&client, route, "readiness").await;
        let scratch = tempfile::tempdir().expect("scratch directory");
        std::fs::create_dir(scratch.path().join("home")).expect("home directory");
        Self {
            fixture,
            client,
            scratch,
        }
    }

    /// A gateway on this daemon, its probe at an absent path and its home directory in the scratch directory.
    fn config(&self) -> GatewayConfig {
        GatewayConfig::new(self.fixture.connection_file())
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }

    fn gateway(&self) -> Gateway {
        Gateway::new(self.config())
    }

    /// A route a plugin opens at `root`, with harness `opencode`.
    async fn plugin_route(&self, root: &Path, session: &str) -> ClientRoute {
        let identity = RouteIdentity {
            project_root: root.to_path_buf(),
            harness: "opencode".to_owned(),
            session: session.to_owned(),
            consumer_module_id: None,
            consumer_launch_nonce: None,
            consumer_capabilities: Vec::new(),
            admission_facts: None,
            credential_fingerprints: Default::default(),
        };
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        self.client
            .open_route(target, identity)
            .await
            .expect("plugin route opens")
    }

    /// The row `object_id` as a route at `root` reads it, or `None` where the route is served no such row.
    async fn row(&self, root: &Path, object_id: &str) -> Option<Value> {
        let read = self.read(root, Some(&[object_id])).await;
        read["rows"].as_array().unwrap().first().cloned()
    }

    /// The store's tip, the sequence of its latest commit, as a read reports it.
    async fn tip(&self) -> i64 {
        let read = self
            .read(Path::new(ALPHA_ROOT), Some(&["no-such-object"]))
            .await;
        read["tip"].as_i64().expect("a read reports the tip")
    }

    async fn read(&self, root: &Path, object_ids: Option<&[&str]>) -> Value {
        let mut body = json!({
            "method": "kernel.read",
            "session_id": "reader",
            "project_root": root.to_str().unwrap(),
            "surface": "explicit_search",
            "gated": false,
        });
        if let Some(object_ids) = object_ids {
            body["object_ids"] = json!(object_ids);
        }
        let route = self.plugin_route(root, "reader").await;
        let read = request_json(&self.client, route, body).await;
        self.client.close_route(route).await.expect("route closes");
        assert_eq!(read["state"]["kind"], "available", "{read}");
        read
    }

    async fn commit(&self, root: &Path, key: &str, operations: Vec<Value>) -> Value {
        let route = self.plugin_route(root, "plugin-session").await;
        let answer = request_json(
            &self.client,
            route,
            json!({
                "method": "kernel.commit",
                "session_id": "plugin-session",
                "project_root": root.to_str().unwrap(),
                "intent": {
                    "producer": "plugin",
                    "operation_key": key,
                    "request_digest": hex(serde_json::to_string(&operations).unwrap().as_bytes()),
                    "actor": "agent:opencode",
                    "cause": "eidnara_memory",
                },
                "tokens": [],
                "operations": operations,
                "source_kind": "assistant",
            }),
        )
        .await;
        self.client.close_route(route).await.expect("route closes");
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        answer
    }

    /// The connections the daemon holds: those it activated less those that ended, as `host.status` reports them.
    /// A closed connection stays held for some milliseconds behind its close.
    async fn live_connections(&self) -> u64 {
        let status = self.client.host_status().await.expect("host.status");
        let count = |member: &str| {
            status.shared_memory[member]["completed"]
                .as_u64()
                .expect("host.status counts connections")
        };
        count("activation") - count("reclamation")
    }

    /// Waits until the daemon holds at most `held` connections, so a Bind that follows a close finds the closed
    /// connection released: a connection the daemon still counts can leave a Bind no room and refuse it
    /// `daemon_unreachable`.
    async fn await_live_connections(&self, held: u64) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while self.live_connections().await > held {
            assert!(
                std::time::Instant::now() < deadline,
                "a closed connection was never released"
            );
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    }

    /// Writes one memory through a plugin's route at `root`, as the memory tool does.
    async fn plugin_put(&self, root: &Path, object_id: &str) {
        let insert = insert_decision(object_id, "written by a plugin", json!({}));
        self.commit(root, object_id, vec![insert]).await;
    }
}

/// Fields in `extra` override matching fields in the spec.
fn insert_decision(object_id: &str, summary: &str, extra: Value) -> Value {
    let mut spec = json!({
        "decision_id": format!("dec-{object_id}"),
        "object_id": object_id,
        "domain_id": "memory",
        "decision_kind": "DECISION",
        "payload": {"summary": summary, "rationale": ""},
        "source_id": "eidnara_memory",
        "source_revision": 1,
    });
    spec.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    json!({"op": "insert_decision", "spec": spec})
}

fn hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// The daemon's scope id for a route bound at `path`: `project:` and the SHA-256 of the path's bytes.
fn scope_of(path: &Path) -> String {
    format!("project:{}", hex(path.as_os_str().as_bytes()))
}

/// `seed`, sent again while the daemon still ends the connection of the call before it: the daemon counts a closed
/// connection for some milliseconds behind its close, so a seed sent right after another's end can be refused
/// `daemon_unreachable` while nothing was sent.
async fn admitted(
    config: &GatewayConfig,
    request: &BindRequest,
    statement: &SeedStatement<'_>,
) -> Result<Written, SeedError> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        match seed(config, request, statement).await {
            Err(SeedError::Refused(Refusal::DaemonUnreachable))
                if std::time::Instant::now() < deadline =>
            {
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
            answer => return answer,
        }
    }
}

async fn seeded(config: &GatewayConfig, workspace: &str, statement: &SeedStatement<'_>) -> Written {
    admitted(
        config,
        &bind_request("s", &[1], workspace, "p-1"),
        statement,
    )
    .await
    .expect("seeded")
}

async fn find<D: portable_gateway::Daemon>(gateway: &Gateway<D>, request: &FindRequest) -> Vec<u8> {
    let received = Received {
        at: start(),
        ..Received::now()
    };
    let answer: FindAnswer = gateway.find(request, received).await;
    serde_json::to_vec(&answer).unwrap()
}

fn decoded(answer: &[u8]) -> Value {
    serde_json::from_slice(answer).unwrap()
}

fn bind_request(
    request_id: &str,
    versions: &[u32],
    workspace: &str,
    principal: &str,
) -> BindRequest {
    BindRequest {
        request_id: request_id.to_owned(),
        versions: versions.to_vec(),
        workspace: workspace.to_owned(),
        principal: principal.to_owned(),
        host_session: "s-1".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: None,
        existing_project: false,
    }
}

/// The Bind request of a workspace mapped to the existing project at `directory`.
fn mapped(request_id: &str, workspace: &str, directory: &Path) -> BindRequest {
    BindRequest {
        directory: Some(directory.to_str().unwrap().to_owned()),
        existing_project: true,
        ..bind_request(request_id, &[1], workspace, "p-1")
    }
}

/// The handle of a bound answer.
fn handle_of(answer: &BindAnswer) -> String {
    match &answer.body {
        BindBody::Bound { handle, .. } => handle.clone(),
        BindBody::Refused { refusal, .. } => panic!("Bind refused with {refusal:?}"),
    }
}

/// The refusal of a refused answer.
fn refusal_of(answer: &BindAnswer) -> Refusal {
    match &answer.body {
        BindBody::Refused { refusal, .. } => *refusal,
        BindBody::Bound { .. } => panic!("Bind was bound: {answer:?}"),
    }
}

/// PC1: Bind answers the highest version both sides list, the capabilities of release 1, a handle and the scope;
/// a host that offers only versions the build does not serve is refused with the served versions and gets no
/// handle, and the refused gateway stays open to another Bind.
#[tokio::test]
async fn bind_answers_the_common_version_or_refuses_an_unknown_one() {
    let daemon = Daemon::start().await;
    let mut gateway = daemon.gateway();
    let answer = gateway
        .bind(&bind_request("b-1", &[3, 1, 2], "ws-alpha", "p-1"))
        .await;
    let handle = handle_of(&answer);
    assert_eq!(
        serde_json::to_value(&answer).unwrap(),
        json!({
            "request_id": "b-1",
            "version": 1,
            "handle": handle,
            "capabilities": [{"source": "memory", "operations": ["find", "read"]}],
            "scope": {"workspace": "ws-alpha", "principal": "p-1"},
        })
    );
    let binding = gateway
        .binding(&handle)
        .expect("the handle names the binding");
    assert_eq!(binding.version(), 1);
    assert!(binding.allows("memory", Operation::Find));
    assert!(binding.allows("memory", Operation::Read));
    assert!(!binding.allows("other", Operation::Find));

    let mut other = daemon.gateway();
    let refused = other
        .bind(&bind_request("b-2", &[2, 7], "ws-alpha", "p-1"))
        .await;
    assert_eq!(
        serde_json::to_value(&refused).unwrap(),
        json!({"request_id": "b-2", "refusal": "unsupported_version", "versions": [1]})
    );
    assert_eq!(other.binding(&handle).unwrap_err(), Denied);
    let rebound = other
        .bind(&bind_request("b-3", &[1], "ws-alpha", "p-1"))
        .await;
    other
        .binding(&handle_of(&rebound))
        .expect("a refused Bind leaves the gateway open to another");
    gateway.close().await;
    other.close().await;
}

/// PC1: the binding serves what both the host allowed and the build serves, so an operation or a source the host
/// left out is not served, and a word the build does not know is allowed and served nowhere.
#[tokio::test]
async fn a_binding_serves_what_the_host_allowed_and_the_build_serves() {
    let daemon = Daemon::start().await;
    let cases = [
        (vec!["memory"], vec!["find"], [true, false]),
        (vec!["memory"], vec!["read", "write"], [false, true]),
        (vec!["other"], vec!["find", "read"], [false, false]),
    ];
    for (sources, operations, [find, read]) in cases {
        let request = BindRequest {
            sources: sources.iter().map(|word| word.to_string()).collect(),
            operations: operations.iter().map(|word| word.to_string()).collect(),
            ..bind_request("b-1", &[1], "ws-alpha", "p-1")
        };
        let mut gateway = daemon.gateway();
        let answer = gateway.bind(&request).await;
        let binding = gateway.binding(&handle_of(&answer)).unwrap();
        assert_eq!(
            binding.allows("memory", Operation::Find),
            find,
            "{operations:?}"
        );
        assert_eq!(
            binding.allows("memory", Operation::Read),
            read,
            "{operations:?}"
        );
        assert!(!binding.allows("other", Operation::Find));
        gateway.close().await;
    }
}

/// PC1, PC4: a second Bind is refused with `already_bound`, ahead of its versions, and leaves the first serving;
/// an unknown handle and a lookup before any Bind answer `denied`. The lookup is a synchronous read of the
/// gateway's own state, so none reaches the daemon; it answers the same after the daemon is gone.
#[tokio::test]
async fn a_second_bind_is_refused_and_a_lookup_needs_no_daemon() {
    let mut daemon = Daemon::start().await;
    let mut gateway = daemon.gateway();
    assert_eq!(gateway.binding("").unwrap_err(), Denied);
    let first = gateway
        .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
        .await;
    let handle = handle_of(&first);
    let second = gateway
        .bind(&bind_request("b-2", &[7], "ws-beta", "p-2"))
        .await;
    assert_eq!(
        serde_json::to_value(&second).unwrap(),
        json!({"request_id": "b-2", "refusal": "already_bound"})
    );
    let malformed = BindRequest {
        existing_project: true,
        ..bind_request("b-3", &[1], "ws-beta", "p-2")
    };
    assert_eq!(
        refusal_of(&gateway.bind(&malformed).await),
        Refusal::MalformedRequest,
        "a malformed Bind is refused as malformed ahead of already_bound"
    );
    let mut unknown = handle.clone().into_bytes();
    unknown[63] = if unknown[63] == b'0' { b'1' } else { b'0' };
    let unknown = String::from_utf8(unknown).unwrap();

    let mut before = Gateway::new(daemon.config());
    daemon.fixture.kill();
    assert_eq!(before.binding(&handle).unwrap_err(), Denied);
    assert_eq!(gateway.binding(&unknown).unwrap_err(), Denied);
    assert_eq!(gateway.binding("").unwrap_err(), Denied);
    let binding = gateway
        .binding(&handle)
        .expect("the first binding still serves");
    assert_eq!(binding.scope().workspace, "ws-alpha");
    assert_eq!(binding.scope().principal, "p-1");
    assert_eq!(
        refusal_of(
            &before
                .bind(&bind_request("b-3", &[1], "ws-alpha", "p-1"))
                .await
        ),
        Refusal::DaemonUnreachable
    );
}

/// ID3, CF3: an unmapped workspace binds the root a hand computes from its id, and the rows the seeding function
/// writes for it carry `project:` and the SHA-256 of that root. A `directory` without the statement changes
/// nothing of it; a second principal writes under the same scope with a session of its own; a second workspace
/// gets another scope, and its rows are not served to the first. Bind writes nothing, and a seed does.
#[tokio::test]
async fn an_unmapped_workspace_writes_under_the_hand_computed_root() {
    let daemon = Daemon::start().await;
    assert_eq!(unmapped_root("ws-alpha").as_os_str(), ALPHA_ROOT);
    let checkout = daemon.scratch.path().join("checkout");
    std::fs::create_dir_all(checkout.join(".git")).unwrap();
    let with_directory = BindRequest {
        directory: Some(checkout.to_str().unwrap().to_owned()),
        ..bind_request("b-1", &[1], "ws-alpha", "p-1")
    };
    let tip = daemon.tip().await;
    let mut gateway = daemon.gateway();
    let answer = gateway.bind(&with_directory).await;
    let binding = gateway.binding(&handle_of(&answer)).unwrap();
    assert_eq!(binding.project_root().as_os_str(), ALPHA_ROOT);
    assert_eq!(daemon.tip().await, tip, "Bind writes nothing");

    let config = daemon.config();
    let put = |name| SeedStatement::Put {
        name,
        memory: SeedMemory::tool("DECISION", "kept in one workspace"),
        writer: "agent:test",
    };
    let seeded = |workspace, principal| bind_request("s", &[1], workspace, principal);
    let alpha = seed(&config, &seeded("ws-alpha", "p-1"), &put("m"))
        .await
        .expect("seeded in ws-alpha");
    assert!(daemon.tip().await > tip, "a seed writes");
    let again = seed(&config, &with_directory, &put("m"))
        .await
        .expect("replayed");
    assert_eq!(again, alpha);
    let other_principal = seed(&config, &seeded("ws-alpha", "p-2"), &put("m"))
        .await
        .expect("seeded by a second principal");
    let beta = seed(&config, &seeded("ws-beta", "p-1"), &put("m"))
        .await
        .expect("seeded in ws-beta");
    assert_ne!(other_principal.object_id, alpha.object_id);
    assert_ne!(beta.object_id, alpha.object_id);

    for written in [&alpha, &other_principal] {
        let row = daemon
            .row(Path::new(ALPHA_ROOT), &written.object_id)
            .await
            .expect("ws-alpha's row is served at its root");
        assert_eq!(row["scope_id"], ALPHA_SCOPE);
    }
    let row = daemon
        .row(Path::new(BETA_ROOT), &beta.object_id)
        .await
        .expect("ws-beta's row is served at its root");
    assert_eq!(row["scope_id"], BETA_SCOPE);
    assert_eq!(
        daemon.row(Path::new(ALPHA_ROOT), &beta.object_id).await,
        None
    );
    gateway.close().await;
    // The daemon reads the unmapped root as a directory that is absent, so its bind logs no config warning.
    let Daemon {
        fixture, client, ..
    } = daemon;
    client.close().await.expect("client closes");
    let log = fixture.shutdown().stderr;
    assert!(!log.contains("config warning"), "{log}");
}

/// The unmapped root lies under the process file system, which holds only the names the kernel gives it: the
/// root does not resolve, and neither it nor the probed directory can be made, so no directory takes its
/// identity.
#[cfg(target_os = "linux")]
#[test]
fn the_unmapped_root_can_be_neither_resolved_nor_made() {
    let root = unmapped_root("ws-alpha");
    let resolved = std::fs::canonicalize(&root).expect_err("the root does not resolve");
    assert_eq!(resolved.kind(), std::io::ErrorKind::NotFound);
    let created = std::fs::create_dir_all(&root).expect_err("the root cannot be made");
    assert_eq!(created.kind(), std::io::ErrorKind::NotFound);
    let probe = GatewayConfig::new("/run/connection.json");
    let made = std::fs::create_dir(probe.reserved_probe())
        .expect_err("the probed directory cannot be made");
    assert_eq!(made.kind(), std::io::ErrorKind::NotFound);
    assert!(std::fs::symlink_metadata(probe.reserved_probe()).is_err());
}

/// ID3: while anything stands at the probed path, a directory or a link whose target is absent, an unmapped Bind
/// and an unmapped seed are refused with `reserved_path_present`, and a mapped Bind on the same gateway binds.
#[tokio::test]
async fn an_unmapped_bind_is_refused_while_the_probed_path_exists() {
    let daemon = Daemon::start().await;
    let reserved = daemon.scratch.path().join("reserved");
    std::fs::create_dir(&reserved).unwrap();
    let dangling = daemon.scratch.path().join("dangling");
    std::os::unix::fs::symlink(daemon.scratch.path().join("absent"), &dangling).unwrap();
    let statement = SeedStatement::Put {
        name: "m",
        memory: SeedMemory::tool("DECISION", "never written"),
        writer: "agent:test",
    };
    for probe in [&reserved, &dangling] {
        let config = daemon.config().with_reserved_probe(probe);
        let mut gateway = Gateway::new(config.clone());
        let refused = gateway
            .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
            .await;
        assert_eq!(refusal_of(&refused), Refusal::ReservedPathPresent);
        let request = bind_request("s", &[1], "ws-alpha", "p-1");
        assert_eq!(
            seed(&config, &request, &statement).await,
            Err(SeedError::Refused(Refusal::ReservedPathPresent))
        );

        let project = daemon.scratch.path().join("project");
        std::fs::create_dir_all(project.join(".git")).unwrap();
        let bound = gateway.bind(&mapped("b-2", "ws-alpha", &project)).await;
        let binding = gateway.binding(&handle_of(&bound)).unwrap();
        assert_eq!(
            binding.project_root(),
            std::fs::canonicalize(&project).unwrap()
        );
        gateway.close().await;
    }
}

/// The shape with no `.git` at or above a directory passes vacuously where a directory above the test's tree
/// holds one, so it checks first.
fn assert_no_git_above(tree: &Path) {
    for ancestor in tree.ancestors() {
        assert!(
            !ancestor.join(".git").exists(),
            "the test's tree lies beneath {}, which holds .git; point TMPDIR outside every checkout",
            ancestor.display()
        );
    }
}

/// ID2: a workspace mapped to a directory reaches the project a plugin binds there: the nearest directory at or
/// above the directory's real path that holds `.git` as a directory or a file, past a `.git` link whose target
/// is absent, or the real path itself where no `.git` stands at or above it.
#[tokio::test]
async fn a_mapped_workspace_takes_the_root_a_plugin_binds() {
    let daemon = Daemon::start().await;
    let tree = std::fs::canonicalize(daemon.scratch.path())
        .unwrap()
        .join("tree");
    assert_no_git_above(&tree);
    let dir_repo = tree.join("dir-repo");
    std::fs::create_dir_all(dir_repo.join(".git")).unwrap();
    std::fs::create_dir_all(dir_repo.join("a/b")).unwrap();
    let file_repo = tree.join("file-repo");
    std::fs::create_dir_all(file_repo.join("sub")).unwrap();
    std::fs::write(file_repo.join(".git"), "gitdir: ../elsewhere\n").unwrap();
    std::os::unix::fs::symlink(dir_repo.join("a/b"), file_repo.join("link-to-b")).unwrap();
    let nested = file_repo.join("nested");
    std::fs::create_dir_all(nested.join(".git")).unwrap();
    let plain = tree.join("plain/sub");
    std::fs::create_dir_all(&plain).unwrap();
    let dead_link_repo = tree.join("dead-link-repo");
    std::fs::create_dir_all(dead_link_repo.join(".git")).unwrap();
    std::fs::create_dir_all(dead_link_repo.join("inner")).unwrap();
    std::os::unix::fs::symlink(tree.join("absent"), dead_link_repo.join("inner/.git")).unwrap();

    let cases = [
        ("at-root", nested.clone(), nested.clone()),
        ("dir", dir_repo.join("a/b"), dir_repo.clone()),
        ("symlinked", file_repo.join("link-to-b"), dir_repo.clone()),
        ("file", file_repo.join("sub"), file_repo.clone()),
        ("plain", plain.clone(), plain.clone()),
        (
            "dead-link",
            dead_link_repo.join("inner"),
            dead_link_repo.clone(),
        ),
    ];
    for (case, directory, root) in cases {
        let workspace = format!("ws-{case}");
        let mut gateway = daemon.gateway();
        let bound = gateway.bind(&mapped("b-1", &workspace, &directory)).await;
        let binding = gateway.binding(&handle_of(&bound)).unwrap();
        assert_eq!(binding.project_root(), root, "{case}");
        gateway.close().await;

        let plugin_id = format!("plugin-{case}");
        daemon.plugin_put(&root, &plugin_id).await;
        let statement = SeedStatement::Put {
            name: "m",
            memory: SeedMemory::tool("DECISION", "seeded in a mapped workspace"),
            writer: "agent:test",
        };
        let seeded = seed(
            &daemon.config(),
            &mapped("s", &workspace, &directory),
            &statement,
        )
        .await
        .expect("seeded");
        let plugin_row = daemon.row(&root, &plugin_id).await.expect("plugin row");
        let seeded_row = daemon
            .row(&root, &seeded.object_id)
            .await
            .unwrap_or_else(|| panic!("{case}: the seeded row is served at the plugin's root"));
        assert_eq!(seeded_row["scope_id"], plugin_row["scope_id"], "{case}");
        let own = scope_of(&std::fs::canonicalize(&directory).unwrap());
        if case == "plain" || case == "at-root" {
            assert_eq!(seeded_row["scope_id"], own.as_str(), "{case}");
        } else {
            assert_ne!(seeded_row["scope_id"], own.as_str(), "{case}");
        }
    }

    let put = SeedStatement::Put {
        name: "m",
        memory: SeedMemory::tool("DECISION", "seeded in a mapped workspace"),
        writer: "agent:test",
    };
    let config = daemon.config();
    let mapped_seed = seed(&config, &mapped("s", "ws-dir", &dir_repo.join("a/b")), &put)
        .await
        .expect("the mapped statement replays");
    let unmapped_seed = seed(&config, &bind_request("s", &[1], "ws-dir", "p-1"), &put)
        .await
        .expect("the same names under another root write another memory");
    assert_ne!(mapped_seed.object_id, unmapped_seed.object_id);
}

/// ID2: a mapped Bind is refused with `directory_unresolved` where its directory does not resolve to a directory,
/// where its real path is the home directory, and where its project root is the home directory; a checkout of its
/// own beneath the home directory binds.
#[tokio::test]
async fn a_mapped_bind_is_refused_where_the_directory_does_not_resolve() {
    let daemon = Daemon::start().await;
    let scratch = daemon.scratch.path();
    let home = scratch.join("home");
    std::fs::create_dir(home.join(".git")).unwrap();
    std::fs::create_dir_all(home.join("notes/day")).unwrap();
    std::fs::create_dir_all(home.join("code/app/.git")).unwrap();
    std::fs::create_dir_all(home.join("code/app/src")).unwrap();
    std::fs::write(scratch.join("a-file"), "not a directory").unwrap();
    std::os::unix::fs::symlink(&home, scratch.join("home-link")).unwrap();

    let refused = [
        scratch.join("missing"),
        scratch.join("a-file"),
        home.clone(),
        scratch.join("home-link"),
        home.join("notes/day"),
    ];
    for directory in &refused {
        let mut gateway = daemon.gateway();
        let answer = gateway.bind(&mapped("b-1", "ws-alpha", directory)).await;
        assert_eq!(
            serde_json::to_value(&answer).unwrap(),
            json!({"request_id": "b-1", "refusal": "directory_unresolved"}),
            "{}",
            directory.display()
        );
    }
    let statement = SeedStatement::Put {
        name: "m",
        memory: SeedMemory::tool("DECISION", "never written"),
        writer: "agent:test",
    };
    assert_eq!(
        seed(
            &daemon.config(),
            &mapped("s", "ws-alpha", &home),
            &statement
        )
        .await,
        Err(SeedError::Refused(Refusal::DirectoryUnresolved))
    );

    let mut gateway = daemon.gateway();
    let bound = gateway
        .bind(&mapped("b-2", "ws-alpha", &home.join("code/app/src")))
        .await;
    let binding = gateway.binding(&handle_of(&bound)).unwrap();
    assert_eq!(
        binding.project_root(),
        std::fs::canonicalize(home.join("code/app")).unwrap()
    );
    gateway.close().await;

    // A home with no `.git` beneath a directory that holds one: the home's own real path is refused although its
    // root is the directory above, and that directory itself binds. The home is given through a link, so the
    // comparison is of real paths.
    let outer = scratch.join("outer");
    std::fs::create_dir_all(outer.join(".git")).unwrap();
    std::fs::create_dir_all(outer.join("home2")).unwrap();
    std::os::unix::fs::symlink(outer.join("home2"), scratch.join("home2-link")).unwrap();
    let config = daemon.config().with_home(Some(scratch.join("home2-link")));
    let mut gateway = Gateway::new(config.clone());
    let answer = gateway
        .bind(&mapped("b-3", "ws-alpha", &outer.join("home2")))
        .await;
    assert_eq!(refusal_of(&answer), Refusal::DirectoryUnresolved);
    let bound = gateway.bind(&mapped("b-4", "ws-alpha", &outer)).await;
    let binding = gateway.binding(&handle_of(&bound)).unwrap();
    assert_eq!(
        binding.project_root(),
        std::fs::canonicalize(&outer).unwrap()
    );
    gateway.close().await;
}

/// ID3: the internal session is a function of the workspace, the principal and the host session, so two Binds
/// that differ in any of the three get two sessions; the lengths keep `("ab", "c")` apart from `("a", "bc")`.
/// The vectors are Python's `hashlib` over the documented bytes.
#[test]
fn sessions_differ_by_workspace_principal_and_host_session() {
    let vectors = [
        (
            ("ws-alpha", "p-1", "s-1"),
            "gw-3911020ee9748c979a3cd81c5da5b02b9da097a36a06ac34bd1ce1156ba5e001",
        ),
        (
            ("ws-alpha", "p-2", "s-1"),
            "gw-f997faf1c9ef51cd63388062e97cf4ce615eeaee300aa2af36aba202f0774a0d",
        ),
        (
            ("ws-beta", "p-1", "s-1"),
            "gw-5b9d66f7a05d4e9dee2a614ced6c21653f376c6d71307f3714f20655c34c971c",
        ),
        (
            ("ws-alpha", "p-1", "s-2"),
            "gw-4f404da37bf2454dfcfa650297ffb1aad3b0d473f94d6698afc0d5924e18f244",
        ),
        (
            ("ab", "c", "s"),
            "gw-806390dc8805f6a1e8258ce2e29fe29de1ad4a4fc79bb948e9bed29e09d0bfff",
        ),
        (
            ("a", "bc", "s"),
            "gw-e819202479d182e64167e7992376188e71eb18345fc6b2eacae074d1fd9f5418",
        ),
    ];
    for ((workspace, principal, host_session), expected) in vectors {
        assert_eq!(
            internal_session(workspace, principal, host_session),
            expected
        );
    }
    let distinct: BTreeSet<_> = vectors.iter().map(|(_, session)| *session).collect();
    assert_eq!(distinct.len(), vectors.len());
}

/// ID1: two gateways issue different handles for equal Bind requests, each 64 lower-case hexadecimal characters,
/// and the gateway's debug form holds neither. The crate writes no log line at all; the gateway process's own
/// standard error is checked with that process.
#[tokio::test]
async fn equal_binds_get_different_handles_that_no_debug_form_holds() {
    let daemon = Daemon::start().await;
    let request = bind_request("b-1", &[1], "ws-alpha", "p-1");
    let mut first = daemon.gateway();
    let mut second = daemon.gateway();
    let handles = [
        handle_of(&first.bind(&request).await),
        handle_of(&second.bind(&request).await),
    ];
    assert_ne!(handles[0], handles[1]);
    for handle in &handles {
        assert_eq!(handle.len(), 64);
        assert!(
            handle
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        );
        for gateway in [&first, &second] {
            assert!(!format!("{gateway:?}").contains(handle.as_str()));
        }
    }
    first.close().await;
    second.close().await;
}

/// CF3: the seeding function writes under the scope of the binding Bind gives the workspace, with the memory
/// tool's values or the source kind, lineage and rationale a statement names; a correct keeps the lineage and
/// raises the revision under a new object id, a repeated statement replays, a reused name with other text or
/// another source kind is refused, and a retire invalidates.
#[tokio::test]
async fn seeding_puts_corrects_and_retires_under_the_binding_scope() {
    let daemon = Daemon::start().await;
    let request = bind_request("b-1", &[1], "ws-alpha", "p-1");
    let mut gateway = daemon.gateway();
    let bound = gateway.bind(&request).await;
    let root = gateway
        .binding(&handle_of(&bound))
        .unwrap()
        .project_root()
        .to_path_buf();
    gateway.close().await;
    let config = daemon.config();

    let put = SeedStatement::Put {
        name: "style",
        memory: SeedMemory::tool("DECISION", "tabs, not spaces"),
        writer: "agent:test",
    };
    let first = admitted(&config, &request, &put).await.expect("put");
    assert_eq!(first.revision, 1);
    assert_eq!(
        admitted(&config, &request, &put).await.expect("replay"),
        first
    );
    assert!(
        !format!("{put:?}").contains("tabs") && !format!("{put:?}").contains("style"),
        "the debug form holds neither the memory's name nor its text"
    );
    let other_text = SeedStatement::Put {
        name: "style",
        memory: SeedMemory::tool("DECISION", "a reused name with other text"),
        writer: "agent:test",
    };
    assert!(matches!(
        admitted(&config, &request, &other_text).await,
        Err(SeedError::Rejected(_))
    ));
    let other_kind = SeedStatement::Put {
        name: "style",
        memory: SeedMemory {
            source_kind: "user",
            ..SeedMemory::tool("DECISION", "tabs, not spaces")
        },
        writer: "agent:test",
    };
    assert!(
        matches!(
            admitted(&config, &request, &other_kind).await,
            Err(SeedError::Rejected(word)) if word == "invalid: operation_key_reused"
        ),
        "a reused name with another source kind is no replay"
    );
    let other_writer = SeedStatement::Put {
        name: "style",
        memory: SeedMemory::tool("DECISION", "tabs, not spaces"),
        writer: "agent:other",
    };
    assert!(
        matches!(
            admitted(&config, &request, &other_writer).await,
            Err(SeedError::Rejected(word)) if word == "invalid: operation_key_reused"
        ),
        "a reused name with another writer is no replay"
    );
    let row = daemon.row(&root, &first.object_id).await.expect("put row");
    assert_eq!(row["scope_id"], scope_of(&root).as_str());
    assert_eq!(row["scope_id"], ALPHA_SCOPE);
    assert_eq!(row["object"]["source_kind"], "assistant");
    assert_eq!(row["object"]["domain_id"], "memory");
    assert_eq!(row["object"]["source_id"], "eidnara_memory");
    assert_eq!(row["object"]["source_revision"], 1);
    assert_eq!(row["decision"]["decision_kind"], "DECISION");
    assert_eq!(row["decision"]["payload"]["summary"], "tabs, not spaces");
    assert_eq!(row["decision"]["payload"]["rationale"], "");

    let correct = SeedStatement::Correct {
        predecessor: &first,
        memory: SeedMemory::tool("DECISION", "spaces, after all"),
        writer: "agent:test",
    };
    let second = admitted(&config, &request, &correct)
        .await
        .expect("correct");
    assert_ne!(second.object_id, first.object_id);
    assert_eq!(second.revision, 2);
    let row = daemon
        .row(&root, &second.object_id)
        .await
        .expect("corrected row");
    assert_eq!(row["scope_id"], ALPHA_SCOPE);
    assert_eq!(row["object"]["source_id"], "eidnara_memory");
    assert_eq!(row["object"]["source_revision"], 2);
    assert_eq!(row["decision"]["payload"]["summary"], "spaces, after all");
    assert_eq!(daemon.row(&root, &first.object_id).await, None);

    let retire = SeedStatement::Retire {
        memory: &second,
        writer: "agent:test",
    };
    assert_eq!(
        admitted(&config, &request, &retire).await.expect("retire"),
        second
    );
    assert_eq!(daemon.row(&root, &second.object_id).await, None);
    let mark = SeedMemory {
        category: "PATTERN",
        summary: "a user's mark",
        rationale: "why it was marked",
        source_kind: "user",
        lineage: "marks",
    };
    let marked = SeedStatement::Put {
        name: "marked",
        memory: mark,
        writer: "agent:test",
    };
    let marked = admitted(&config, &request, &marked)
        .await
        .expect("a user's mark");
    let row = daemon
        .row(&root, &marked.object_id)
        .await
        .expect("the mark's row");
    assert_eq!(row["object"]["source_kind"], "user");
    assert_eq!(row["object"]["source_id"], "marks");
    assert_eq!(row["decision"]["decision_kind"], "PATTERN");
    assert_eq!(row["decision"]["payload"]["summary"], "a user's mark");
    assert_eq!(row["decision"]["payload"]["rationale"], "why it was marked");
    let revised = SeedStatement::Correct {
        predecessor: &marked,
        memory: SeedMemory {
            summary: "a user's mark, revised",
            ..mark
        },
        writer: "agent:test",
    };
    let revised = admitted(&config, &request, &revised)
        .await
        .expect("a revised mark");
    let row = daemon
        .row(&root, &revised.object_id)
        .await
        .expect("the revised mark's row");
    assert_eq!(
        row["object"]["source_kind"], "user",
        "a correct keeps the source kind it names"
    );
    assert_eq!(row["object"]["source_id"], "marks");
    assert_eq!(
        row["decision"]["payload"]["summary"],
        "a user's mark, revised"
    );
    let retire = SeedStatement::Retire {
        memory: &revised,
        writer: "agent:test",
    };
    admitted(&config, &request, &retire)
        .await
        .expect("a retired mark");
    assert_eq!(daemon.row(&root, &revised.object_id).await, None);
}

/// K9: with no daemon at the connection file, Bind is refused with `daemon_unreachable`, the gateway stays
/// unbound, and no daemon was started: the connection file is still absent. The refusals ahead of it come in
/// the contract's order and need no daemon.
#[tokio::test]
async fn bind_is_refused_where_no_daemon_runs() {
    let scratch = tempfile::tempdir().unwrap();
    let connection_file = scratch.path().join("runtime/connection.json");
    let config = GatewayConfig::new(&connection_file)
        .with_home(None)
        .with_reserved_probe(scratch.path().join("no-reserved-path"));
    let missing = scratch.path().join("missing");
    let statement_alone = BindRequest {
        existing_project: true,
        ..bind_request("b-1", &[7], "ws-alpha", "p-1")
    };
    let with_directory = |directory: String| BindRequest {
        directory: Some(directory),
        ..mapped("b-1", "ws-alpha", &missing)
    };
    let relative = with_directory("relative/project".to_owned());
    let with_nul = with_directory("/a\0b".to_owned());
    let too_long = with_directory(format!("/{}", "a".repeat(4096)));
    let longest = with_directory(format!("/{}", "a".repeat(4095)));
    let empty_workspace = bind_request("b-1", &[1], "", "p-1");
    let unknown_version = BindRequest {
        versions: vec![7],
        ..mapped("b-1", "ws-alpha", &missing)
    };
    let probed = config.clone().with_reserved_probe(scratch.path());
    let unmapped = bind_request("b-1", &[1], "ws-alpha", "p-1");
    let cases = [
        (statement_alone, &config, "malformed_request"),
        (relative, &config, "malformed_request"),
        (with_nul, &config, "malformed_request"),
        (too_long, &config, "malformed_request"),
        (empty_workspace, &config, "malformed_request"),
        (
            bind_request("b-1", &[1], "ws-alpha", ""),
            &config,
            "malformed_request",
        ),
        (
            BindRequest {
                host_session: String::new(),
                ..bind_request("b-1", &[1], "ws-alpha", "p-1")
            },
            &config,
            "malformed_request",
        ),
        (
            bind_request("b-1", &[1], &"w".repeat(257), "p-1"),
            &config,
            "malformed_request",
        ),
        (
            bind_request("b-1", &[1], &"w".repeat(256), "p-1"),
            &config,
            "daemon_unreachable",
        ),
        (unknown_version, &config, "unsupported_version"),
        (longest, &config, "directory_unresolved"),
        (
            mapped("b-1", "ws-alpha", &missing),
            &config,
            "directory_unresolved",
        ),
        (unmapped.clone(), &probed, "reserved_path_present"),
        (unmapped, &config, "daemon_unreachable"),
    ];
    for (request, config, refusal) in cases {
        let mut gateway = Gateway::new(config.clone());
        let answer = serde_json::to_value(gateway.bind(&request).await).unwrap();
        assert_eq!(answer["request_id"], "b-1", "{refusal}");
        assert_eq!(answer["refusal"], refusal);
        assert!(answer.get("handle").is_none(), "{refusal}");
        assert_eq!(gateway.binding("").unwrap_err(), Denied);
    }
    assert!(!connection_file.exists());
    assert_eq!(std::fs::read_dir(scratch.path()).unwrap().count(), 0);

    let at_the_bound = Written {
        object_id: "mem_0".to_owned(),
        revision: MAX_REVISION,
    };
    let correct = SeedStatement::Correct {
        predecessor: &at_the_bound,
        memory: SeedMemory::tool("DECISION", "past the range"),
        writer: "agent:test",
    };
    assert_eq!(
        seed(
            &config,
            &bind_request("s", &[1], "ws-alpha", "p-1"),
            &correct
        )
        .await,
        Err(SeedError::Rejected("revision_out_of_range".to_owned()))
    );
    let below_the_bound = Written {
        revision: MAX_REVISION - 1,
        ..at_the_bound.clone()
    };
    let correct = SeedStatement::Correct {
        predecessor: &below_the_bound,
        memory: SeedMemory::tool("DECISION", "the last revision in range"),
        writer: "agent:test",
    };
    assert_eq!(
        seed(
            &config,
            &bind_request("s", &[1], "ws-alpha", "p-1"),
            &correct
        )
        .await,
        Err(SeedError::Refused(Refusal::DaemonUnreachable)),
        "a correct below the bound goes on to the daemon"
    );
}

/// The production constructor probes `/proc/eidnara-workspace` itself and takes the home directory from `HOME`.
#[test]
fn the_production_configuration_probes_the_reserved_path() {
    let config = GatewayConfig::new("/run/connection.json");
    assert_eq!(config.connection_file(), Path::new("/run/connection.json"));
    assert_eq!(
        config.reserved_probe().as_os_str(),
        "/proc/eidnara-workspace"
    );
    if let Some(home) = std::env::var_os("HOME").filter(|home| !home.is_empty()) {
        assert_eq!(config.home(), Some(Path::new(&home)));
    }
}

/// The package names `cargo tree` prints for `args`, one per line.
fn tree_packages(args: &[&str]) -> BTreeSet<String> {
    let output = Command::new("cargo")
        .args([
            "tree",
            "--locked",
            "--all-features",
            "--edges",
            "normal",
            "--prefix",
            "none",
        ])
        .args(args)
        .current_dir(workspace_root())
        .output()
        .expect("cargo tree runs");
    assert!(
        output.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

/// ID4: the internal client crate is in the normal dependency tree of the gateway crate and the daemon alone.
#[test]
fn only_the_gateway_and_the_daemon_depend_on_the_internal_client() {
    let expected: BTreeSet<String> = ["daemon", "host-runtime", "portable-gateway"]
        .map(str::to_owned)
        .into();
    assert_eq!(
        tree_packages(&["--workspace", "--invert", "host-runtime"]),
        expected
    );
}

/// I5: the library writes no log line. Its root denies the print and debug macros, and it depends on no logging
/// crate of its own: its direct normal dependencies are these seven, none of which re-exports one, so no print or
/// debug macro and no logging crate compiles in it.
#[test]
fn the_gateway_depends_on_no_logging_crate() {
    let expected: BTreeSet<String> = [
        "getrandom",
        "host-runtime",
        "portable-contract",
        "portable-gateway",
        "serde",
        "serde_json",
        "sha2",
        "subtle",
    ]
    .map(str::to_owned)
    .into();
    assert_eq!(
        tree_packages(&["--package", "portable-gateway", "--depth", "1"]),
        expected
    );
}
