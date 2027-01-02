//! The portable gateway against the fixture daemon: Bind's answers and refusals, the identity of a mapped and an
//! unmapped workspace, the internal session, the handle, the seeding function, and the `gateway` subcommand of
//! `eidnara-host` as a process, its tool mode among them.
//!
//! Expected digests are reference vectors computed outside this code with `sha256sum` and Python's `hashlib`;
//! the scope id of a directory's own path is computed here over the path's bytes, the daemon's documented rule.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

#[path = "portable_gateway/bytes_in_common.rs"]
mod bytes_in_common;
#[path = "portable_gateway/captured.rs"]
mod captured;
#[path = "portable_gateway/captures.rs"]
mod captures;
#[path = "portable_gateway/class_in_workspace.rs"]
mod class_in_workspace;
#[path = "portable_gateway/config_faults.rs"]
mod config_faults;
#[path = "portable_gateway/config_log.rs"]
mod config_log;
#[path = "portable_gateway/conformance.rs"]
mod conformance;
#[path = "portable_gateway/data_root.rs"]
mod data_root;
#[path = "portable_gateway/dependency.rs"]
mod dependency;
#[path = "portable_gateway/draws.rs"]
mod draws;
#[path = "portable_gateway/end.rs"]
mod end;
#[path = "portable_gateway/find.rs"]
mod find;
#[path = "portable_gateway/held.rs"]
mod held;
#[path = "portable_gateway/host_records.rs"]
mod host_records;
#[path = "portable_gateway/host_references.rs"]
mod host_references;
#[path = "portable_gateway/label.rs"]
mod label;
#[path = "portable_gateway/leases.rs"]
mod leases;
#[path = "portable_gateway/live_question.rs"]
mod live_question;
#[path = "portable_gateway/masked.rs"]
mod masked;
#[path = "portable_gateway/matching.rs"]
mod matching;
#[path = "portable_gateway/memory_off.rs"]
mod memory_off;
#[path = "portable_gateway/own.rs"]
mod own;
#[path = "portable_gateway/pinned.rs"]
mod pinned;
#[path = "portable_gateway/planted.rs"]
mod planted;
#[path = "portable_gateway/process.rs"]
mod process;
#[path = "portable_gateway/questions.rs"]
mod questions;
#[path = "portable_gateway/race.rs"]
mod race;
#[path = "portable_gateway/reach.rs"]
mod reach;
#[path = "portable_gateway/read.rs"]
mod read;
#[path = "portable_gateway/recovery.rs"]
mod recovery;
#[path = "portable_gateway/reserved_rows.rs"]
mod reserved_rows;
#[path = "portable_gateway/resumed.rs"]
mod resumed;
#[path = "portable_gateway/resumed_task.rs"]
mod resumed_task;
#[path = "portable_gateway/scripted.rs"]
mod scripted;
#[path = "portable_gateway/seed_keys.rs"]
mod seed_keys;
#[path = "portable_gateway/seeder.rs"]
mod seeder;
#[path = "portable_gateway/sequences.rs"]
mod sequences;
#[path = "portable_gateway/settled.rs"]
mod settled;
#[path = "portable_gateway/six_scopes.rs"]
mod six_scopes;
#[path = "portable_gateway/tool_writes.rs"]
mod tool_writes;
#[path = "portable_gateway/tools.rs"]
mod tools;
#[path = "portable_gateway/version_2.rs"]
mod version_2;
#[path = "portable_gateway/words.rs"]
mod words;
#[path = "portable_gateway/write_calls.rs"]
mod write_calls;
#[path = "portable_gateway/write_effects.rs"]
mod write_effects;
#[path = "portable_gateway/write_receipts.rs"]
mod write_receipts;
#[path = "portable_gateway/writes.rs"]
mod writes;

use std::collections::BTreeSet;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, read_request, route_identity, sha256_hex};
use host_runtime::{
    BindOutcome, CancellationToken, Client, ClientRoute, HealthReport, HostConfig, HostHandler,
    HostInit, InitError, ManifestSnapshot, RequestCtx, RequestOutcome, RouteHandle, RouteIdentity,
    RouteTarget, TargetKind,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, FindAnswer, FindRequest, MAX_REVISION, Operation, Refusal,
    Request,
};
use portable_gateway::{
    ANOTHER_BUILD, Arrival, BUSY_WINDOW, CallFailed, Commit, Daemon as Seam, Denied, Gateway,
    GatewayConfig, HARNESS, RESERVED_PATH, Received, Route, Rows, SeedError, SeedMemory,
    SeedStatement, Served, ToolLaunch, Unreachable, Wire, Written, internal_session, seed, serve,
    serve_tools, unmapped_root,
};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, Launch, request_json, wait_for_store, workspace_root};
use support::gateway_process::WAIT;

/// `unmapped_root("ws-alpha")`: `printf 'eidnara.portable.workspace.v1\0ws-alpha' | sha256sum`.
const ALPHA_ROOT: &str =
    "/proc/eidnara-workspace/./ebe1a80826c08b9c0decc776f37f77dc62eb68e204108d2b704c025fc6aae1b2";
/// `printf '%s' "$ALPHA_ROOT" | sha256sum`, the daemon's project digest of that root.
const ALPHA_SCOPE: &str =
    "project:d55540f8e1256d64246d7583dda11799ada71cf7fab2f2f221532646d1468a0e";
const BETA_ROOT: &str =
    "/proc/eidnara-workspace/./7e74d5c1a3cc041353e93dc2450eb6d378fcb7c7d7d0f8a1288a8bb1fbc81e33";
const BETA_SCOPE: &str = "project:a8fd1279298605d569883dd1b969d1af3d84e8c7510e4e13ccfb0386e6cdc825";
/// `internal_session("ws-alpha", "p-1", "s-1")`, the first of the session vectors below.
const ALPHA_SESSION: &str = "gw-3911020ee9748c979a3cd81c5da5b02b9da097a36a06ac34bd1ce1156ba5e001";

/// `rows` with a scan's ask for whole pages, without `top` and `room`: each page then holds every row it reads.
fn whole_pages(mut rows: Rows<'_>) -> Rows<'_> {
    if let Rows::Tip(Some(asked)) | Rows::Next(_, Some(asked)) = &mut rows {
        asked.best = None;
    }
    rows
}

/// The position of the last of `rows`, which a double's truncated page answers as `next`; `null` where it holds none.
fn after_last(rows: &[Value]) -> Value {
    rows.last().map_or(Value::Null, |row| {
        json!({
            "created_commit_seq": row["object"]["created_commit_seq"],
            "object_id": row["object"]["object_id"],
        })
    })
}

/// The instant the fixture-daemon tests receive their Finds and Reads at, and where their gateways' clock stands, so
/// the fixture's own work spends none of a request's budget.
fn start() -> std::time::Instant {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    *START.get_or_init(std::time::Instant::now)
}

/// The fixture daemon's seam where no deadline is under test: each call has [`WAIT`] and not the time that the operation
/// has left, so no answer rests on how fast the daemon is.
struct Unhurried(Wire);

impl Seam for Unhurried {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.0.open(root, session, principal).await
    }

    async fn open_beside(
        &self,
        first: &Route,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.0.open_beside(first, root, session, principal).await
    }

    async fn held(&self, route: &Route) -> Result<(), Unreachable> {
        self.0.held(route).await
    }

    async fn close_beside(&self, route: &Route) -> bool {
        self.0.close_beside(route).await
    }

    async fn read(&self, on: &Route, rows: Rows<'_>, _: Duration) -> Result<Vec<u8>, CallFailed> {
        self.0.read(on, rows, WAIT).await
    }

    async fn chain(&self, on: &Route, ids: &[&str], _: Duration) -> Result<Vec<u8>, CallFailed> {
        self.0.chain(on, ids, WAIT).await
    }

    async fn chain_saying_hidden(
        &self,
        on: &Route,
        ids: &[&str],
        _: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.0.chain_saying_hidden(on, ids, WAIT).await
    }

    async fn commit(&self, on: &Route, it: Commit<'_>, _: Duration) -> Result<Vec<u8>, CallFailed> {
        self.0.commit(on, it, WAIT).await
    }
}

/// A fixture daemon whose stores are open, a client of the test's own, and a scratch directory.
struct Daemon {
    fixture: FixtureProcess,
    client: Client,
    scratch: tempfile::TempDir,
    _state: tempfile::TempDir,
}

impl Daemon {
    /// A fixture daemon whose user configuration tier is an empty directory of the test's own.
    async fn start() -> Self {
        Self::start_over(support::gateway_process::private_dir()).await
    }

    /// [`Daemon::start`] over the data root `state`, which may hold what an earlier daemon left.
    async fn start_over(state: tempfile::TempDir) -> Self {
        Self::start_with(state, None).await
    }

    /// [`Daemon::start`] with `user_file` as the user's `eidnara.jsonc`, or with none.
    async fn start_beside(user_file: Option<&str>) -> Self {
        Self::start_with(tempfile::tempdir().expect("state root"), user_file).await
    }

    async fn start_with(state: tempfile::TempDir, user_file: Option<&str>) -> Self {
        let scratch = tempfile::tempdir().expect("scratch directory");
        std::fs::create_dir(scratch.path().join("config-home")).expect("user tier");
        if let Some(content) = user_file {
            let tier = scratch.path().join("config-home/eidnara");
            std::fs::create_dir(&tier).expect("the user file's directory");
            std::fs::write(tier.join("eidnara.jsonc"), content).expect("the user's file");
        }
        let config_home = scratch.path().join("config-home");
        Self::start_in(state, scratch, &config_home).await
    }

    /// [`Daemon::start_over`] under the configuration directory `config_home` of the test's own, whether or not one
    /// stands there. The path is absolute and UTF-8, and `memory_off::user_tier` names no file under it.
    async fn start_under(state: tempfile::TempDir, config_home: &Path) -> Self {
        let scratch = tempfile::tempdir().expect("scratch directory");
        Self::start_in(state, scratch, config_home).await
    }

    async fn start_in(
        state: tempfile::TempDir,
        scratch: tempfile::TempDir,
        config_home: &Path,
    ) -> Self {
        std::fs::create_dir(scratch.path().join("home")).expect("home directory");
        let (fixture, client) = open_stores(state.path(), config_home).await;
        Self {
            fixture,
            client,
            scratch,
            _state: state,
        }
    }

    /// Ends the daemon and gives the state it leaves to the next one.
    async fn into_state(self) -> tempfile::TempDir {
        self.client.close().await.expect("client closes");
        self.fixture.shutdown();
        self._state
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

    /// [`Daemon::gateway`] over [`Unhurried`].
    fn unhurried(&self) -> Gateway<Unhurried> {
        let seam = Unhurried(Wire::at(self.fixture.connection_file().as_ref()));
        Gateway::with_daemon(self.config(), seam)
    }

    /// A route opened at `root` with `harness`, as a plugin opens one with `opencode`.
    async fn route(&self, root: &Path, harness: &str, session: &str) -> ClientRoute {
        route_on(&self.client, root, [harness, session], None).await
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

    /// A read through a route at `root` of the rows `object_ids`, or of the surface's first page with none.
    async fn read(&self, root: &Path, object_ids: Option<&[&str]>) -> Value {
        let route = self.route(root, "opencode", "reader").await;
        let mut request = read_request(root, "reader", "explicit_search", None);
        if let Some(object_ids) = object_ids {
            request["object_ids"] = json!(object_ids);
        }
        let read = request_json(&self.client, route, request).await;
        self.client.close_route(route).await.expect("route closes");
        assert_eq!(read["state"]["kind"], "available", "{read}");
        read
    }

    /// Writes one memory through a plugin's route at `root`, as the memory tool does.
    async fn plugin_put(&self, root: &Path, object_id: &str) {
        let route = self.route(root, "opencode", "plugin-session").await;
        self.commit_memory(route, root, "plugin-session", object_id)
            .await;
        self.client.close_route(route).await.expect("route closes");
    }

    /// Writes the memory `object_id` through `route` at `root`, as the memory tool does.
    async fn commit_memory(&self, route: ClientRoute, root: &Path, session: &str, object_id: &str) {
        let operation = insert_decision(object_id, "written by a plugin", json!({}));
        self.commit_through(route, root, session, object_id, vec![operation])
            .await;
    }

    /// Commits `operations` under `key` through a plugin's route at `root` and answers the daemon's answer.
    async fn commit(&self, root: &Path, key: &str, operations: Vec<Value>) -> Value {
        let route = self.route(root, "opencode", "plugin-session").await;
        let answer = self
            .commit_through(route, root, "plugin-session", key, operations)
            .await;
        self.client.close_route(route).await.expect("route closes");
        answer
    }

    /// Commits `operations` under `key` through `route` at `root` as the memory tool does, with a digest of the
    /// operations, and checks that the daemon took it.
    async fn commit_through(
        &self,
        route: ClientRoute,
        root: &Path,
        session: &str,
        key: &str,
        operations: Vec<Value>,
    ) -> Value {
        let answer = self
            .commit_answer(route, root, session, key, operations)
            .await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        answer
    }

    /// Commits `operations` under `key` through `route` at `root` as the memory tool does, with a digest of the
    /// operations, and answers the daemon's answer, whatever it is.
    async fn commit_answer(
        &self,
        route: ClientRoute,
        root: &Path,
        session: &str,
        key: &str,
        operations: Vec<Value>,
    ) -> Value {
        commit_answer(&self.client, route, root, session, key, operations).await
    }

    /// The object id and scope id of each row a read through `route` at `root` serves.
    async fn served(
        &self,
        route: ClientRoute,
        root: &Path,
        session: &str,
    ) -> Vec<(String, String)> {
        let request = read_request(root, session, "explicit_search", None);
        let read = request_json(&self.client, route, request).await;
        let rows = read["rows"].as_array().unwrap_or_else(|| panic!("{read}"));
        let text = |value: &Value| value.as_str().expect("a string").to_owned();
        rows.iter()
            .map(|row| (text(&row["object"]["object_id"]), text(&row["scope_id"])))
            .collect()
    }

    /// The daemon's count of the connections it has activated, as `host.status` reports it.
    async fn activated_connections(&self) -> u64 {
        let status = self.client.host_status().await.expect("host.status");
        status.shared_memory["activation"]["completed"]
            .as_u64()
            .expect("host.status counts activated connections")
    }

    /// The daemon's count of the connections that have ended, as `host.status` reports it.
    async fn ended_connections(&self) -> u64 {
        let status = self.client.host_status().await.expect("host.status");
        status.shared_memory["reclamation"]["completed"]
            .as_u64()
            .expect("host.status counts ended connections")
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

    /// Waits until the daemon holds at most `held` connections, so a gateway process that starts behind another's
    /// end finds the closed connection released and room for its own.
    async fn await_live_connections(&self, held: u64) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.live_connections().await > held {
            assert!(
                Instant::now() < deadline,
                "a closed connection was never released"
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    /// Waits until the daemon counts `count` ended connections, as it does once a gateway closed its route.
    async fn await_ended_connections(&self, count: u64) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.ended_connections().await < count {
            assert!(Instant::now() < deadline, "the route was never closed");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(self.ended_connections().await, count);
    }

    /// The kernel store's file.
    fn kernel_file(&self) -> PathBuf {
        let root = self.fixture.root();
        root.join("eidnara/context/kernel/kernel.sqlite")
    }

    /// The commit log's producer, actor and cause of the commit that created `object_id`, and the object that
    /// superseded it, read from the kernel's store.
    fn stored(&self, object_id: &str) -> (String, String, String, Option<String>) {
        let store = rusqlite::Connection::open_with_flags(
            self.kernel_file(),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .expect("the kernel's store opens");
        store
            .query_row(
                "SELECT c.producer, c.actor, c.cause, o.superseded_by FROM object_registry o \
                 JOIN commit_log c ON c.commit_seq = o.created_commit_seq WHERE o.object_id = ?1",
                [object_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .expect("the object is registered")
    }

    /// `seed`, sent once, with the store's tip held around a refusal. A seed sent right after another's end can find
    /// the daemon still ending that connection; the route's open behind `seed` sends its connect again within its
    /// window, so one call stands for the seed. A refused seed wrote nothing: the store's tip stands where it stood
    /// before it.
    async fn admitted(
        &self,
        config: &GatewayConfig,
        request: &BindRequest,
        statement: &SeedStatement<'_>,
    ) -> Result<Written, SeedError> {
        let tip = self.tip().await;
        let answer = seed(config, request, statement).await;
        if let Err(SeedError::Refused(_)) = answer {
            assert_eq!(self.tip().await, tip, "a refused seed wrote nothing");
        }
        answer
    }
}

/// A fixture daemon on the state under `state`, whose user configuration tier is under `config_home`, once its
/// stores are open, and a client on it.
async fn open_stores(state: &Path, config_home: &Path) -> (FixtureProcess, Client) {
    let fixture = Launch::at(state.to_path_buf())
        .config_home(config_home)
        .start();
    let client = fixture.client().await;
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, "readiness")
        .await;
    wait_for_store(&client, route, "readiness").await;
    (fixture, client)
}

/// [`Daemon::route`] on `client`, for `principal` where there is one.
async fn route_on(
    client: &Client,
    root: &Path,
    [harness, session]: [&str; 2],
    principal: Option<&str>,
) -> ClientRoute {
    let mut identity = route_identity(root, harness, session);
    identity.principal = principal.map(str::to_owned);
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    client
        .open_route(target, identity)
        .await
        .expect("route opens")
}

/// [`Daemon::commit_answer`] on `client`.
async fn commit_answer(
    client: &Client,
    route: ClientRoute,
    root: &Path,
    session: &str,
    key: &str,
    operations: Vec<Value>,
) -> Value {
    let digest = sha256_hex(serde_json::to_string(&operations).unwrap().as_bytes());
    let mut request = commit_request(root, session, key, operations, vec![]);
    request["intent"]["actor"] = json!("agent:opencode");
    request["intent"]["request_digest"] = json!(digest);
    request_json(client, route, request).await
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

/// The daemon's scope id for a route bound at `path`: `project:` and the SHA-256 of the path's bytes.
fn scope_of(path: &Path) -> String {
    format!("project:{}", sha256_hex(path.as_os_str().as_bytes()))
}

/// Seeds `statement` in the unmapped workspace `workspace` once, through the daemon's helper that holds the store's
/// tip around a refusal, and waits until the daemon has ended the seed's connection, so the call that follows finds
/// that connection released.
async fn seeded(daemon: &Daemon, workspace: &str, statement: &SeedStatement<'_>) -> Written {
    let ended = daemon.ended_connections().await;
    let request = bind_request("s", &[1], workspace, "p-1");
    let written = daemon
        .admitted(&daemon.config(), &request, statement)
        .await
        .expect("seeded");
    daemon.await_ended_connections(ended + 1).await;
    written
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

/// A Put of the memory `name` with `text`, as the tests write it.
fn put<'a>(name: &'a str, text: &'a str) -> SeedStatement<'a> {
    SeedStatement::Put {
        name,
        memory: SeedMemory::tool("DECISION", text),
        writer: "agent:test",
    }
}

/// The handle of a bound answer.
fn handle_of(answer: &BindAnswer) -> String {
    match &answer.body {
        BindBody::Bound { handle, .. } => handle.clone(),
        BindBody::Refused { refusal, .. } => panic!("Bind refused with {refusal:?}"),
    }
}

/// The refusal of a refused answer; a failure names no handle.
fn refusal_of(answer: &BindAnswer) -> Refusal {
    match &answer.body {
        BindBody::Refused { refusal, .. } => *refusal,
        BindBody::Bound { .. } => panic!("Bind was bound"),
    }
}

/// PC1: Bind answers the highest version both sides list, what the build serves, a handle and the scope;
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
            "version": 2,
            "handle": handle,
            "capabilities": served_under_version_2(),
            "scope": {"workspace": "ws-alpha", "principal": "p-1"},
        })
    );
    let binding = gateway
        .binding(&handle)
        .expect("the handle names the binding");
    assert_eq!(binding.version(), 2);
    assert!(binding.allows("memory", Operation::Find));
    assert!(binding.allows("memory", Operation::Read));
    assert!(!binding.allows("other", Operation::Find));
    assert!(!binding.allows("host_records", Operation::Find));

    let mut other = daemon.gateway();
    let refused = other
        .bind(&bind_request("b-2", &[3, 7], "ws-alpha", "p-1"))
        .await;
    assert_eq!(
        serde_json::to_value(&refused).unwrap(),
        json!({"request_id": "b-2", "refusal": "unsupported_version", "versions": [1, 2]})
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

/// The text of what the build lists at each Bind of version 1, whatever the request allowed: no retention class, which that
/// version does not define, `capture`, which no binding of version 1 has, and `write`, which a client of the release leaves
/// out as a word it does not know and a binding of version 1 is denied.
const SERVED: &str = r#"[{"source":"memory","operations":["find","read","capture","write"]},{"source":"host_records","operations":["find"],"candidates":true}]"#;

/// What the build lists at each Bind of version 2: the same, each with its retention class, and the references.
fn served_under_version_2() -> Value {
    json!([
        {"source": "memory", "operations": ["find", "read", "capture", "write"], "retention": "durable"},
        {"source": "host_records", "operations": ["find"], "candidates": true, "retention": "transient"},
        {"source": "host_references", "operations": ["find", "write"], "retention": "reference"},
    ])
}

/// What a launch of the tool mode lists under `version`: `memory` alone, whatever sources the launch names.
fn served_to_tools(version: u32) -> Value {
    let mut memory =
        json!({"source": "memory", "operations": ["find", "read", "capture", "write"]});
    if version == 2 {
        memory["retention"] = json!("durable");
    }
    json!([memory])
}

/// PC1: the binding serves what both the host allowed and the build serves, each operation on its own source, so an
/// operation or a source the host left out is not served, no Read is served on `host_records`, and a word the build
/// does not know is allowed and served nowhere.
#[tokio::test]
async fn a_binding_serves_what_the_host_allowed_and_the_build_serves() {
    let daemon = Daemon::start().await;
    let cases = [
        (vec!["memory"], vec!["find", "write"], [true, false], false),
        (vec!["memory"], vec!["read", "erase"], [false, true], false),
        (vec!["other"], vec!["find", "read"], [false, false], false),
        (
            vec!["host_records"],
            vec!["find", "read"],
            [false, false],
            true,
        ),
        (vec!["host_records"], vec!["read"], [false, false], false),
    ];
    for (sources, operations, [find, read], hosted) in cases {
        let request = BindRequest {
            sources: sources.iter().map(|word| word.to_string()).collect(),
            operations: operations.iter().map(|word| word.to_string()).collect(),
            ..bind_request("b-1", &[1], "ws-alpha", "p-1")
        };
        let mut gateway = daemon.gateway();
        let answer = gateway.bind(&request).await;
        let handle = handle_of(&answer);
        assert_eq!(
            serde_json::to_string(&answer).unwrap(),
            format!(
                r#"{{"request_id":"b-1","version":1,"handle":"{handle}","capabilities":{SERVED},"scope":{{"workspace":"ws-alpha","principal":"p-1"}}}}"#
            ),
            "{operations:?}"
        );
        let binding = gateway.binding(&handle).unwrap();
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
        assert_eq!(
            binding.allows("host_records", Operation::Find),
            hosted,
            "{sources:?} {operations:?}"
        );
        assert!(!binding.allows("host_records", Operation::Read));
        assert!(!binding.allows("other", Operation::Find));
        assert!(!binding.allows("other", Operation::Read));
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
    for second in [
        bind_request("b-2", &[1], "ws-beta", "p-2"),
        bind_request("b-2", &[7], "ws-beta", "p-2"),
    ] {
        assert_eq!(
            serde_json::to_value(gateway.bind(&second).await).unwrap(),
            json!({"request_id": "b-2", "refusal": "already_bound"})
        );
    }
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
    // A handle is its 64 characters and nothing near them: not a longer string that begins with it, not a
    // shorter one it begins with, and not its upper-case spelling.
    let near = [
        format!("{handle}0"),
        handle[..63].to_owned(),
        handle.to_uppercase(),
    ];

    let mut before = Gateway::new(daemon.config());
    daemon.fixture.kill();
    assert_eq!(before.binding(&handle).unwrap_err(), Denied);
    assert_eq!(gateway.binding(&unknown).unwrap_err(), Denied);
    for near in near.iter().filter(|near| **near != handle) {
        assert_eq!(gateway.binding(near).unwrap_err(), Denied, "{}", near.len());
    }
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
/// nothing of it; an equal statement of a second principal and of a second host session is the first one, replayed;
/// a second workspace gets another scope, and neither workspace is served the other's rows. Bind writes
/// nothing, and a seed does.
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
    let put = |name| put(name, "kept in one workspace");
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
        .expect("replayed for a second principal");
    let other_session = BindRequest {
        host_session: "s-2".to_owned(),
        ..seeded("ws-alpha", "p-1")
    };
    let other_session = seed(&config, &other_session, &put("m"))
        .await
        .expect("replayed in a second host session");
    let beta = seed(&config, &seeded("ws-beta", "p-1"), &put("m"))
        .await
        .expect("seeded in ws-beta");
    assert_eq!([&other_principal, &other_session], [&alpha; 2]);
    assert_ne!(beta.object_id, alpha.object_id);

    let row = daemon
        .row(Path::new(ALPHA_ROOT), &alpha.object_id)
        .await
        .expect("ws-alpha's row is served at its root");
    assert_eq!(row["scope_id"], ALPHA_SCOPE);
    assert_eq!(
        daemon.row(Path::new(BETA_ROOT), &alpha.object_id).await,
        None
    );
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

/// The warning of a refused config file names it by its project-relative path, behind mapped Binds and behind a plugin's route.
/// The routes' project has a fault position of its own, so its lines do not stand in for the Binds'.
/// Every project is loaded twice, by two Binds or by a route of each plugin harness, and a load writes its three lines once.
/// Every line of the daemon's standard error is one of those eighteen, the line that names the absent user's file, or the
/// memory reviewer's fixed line of a daemon with no activation record, each behind its time, and its standard output is
/// the readiness line alone.
#[tokio::test]
async fn a_mapped_bind_leaves_no_byte_of_its_directory_in_the_daemons_log() {
    let daemon = Daemon::start().await;
    let sent = std::fs::canonicalize(daemon.scratch.path())
        .unwrap()
        .join("directory-the-caller-sent");
    let malformed = sent.join("directory-the-caller-sent-malformed");
    let unreadable = sent.join("directory-the-caller-sent-unreadable");
    let plugins = sent.join("directory-the-caller-sent-plugin");
    for project in [&malformed, &unreadable, &plugins] {
        std::fs::create_dir_all(project.join(".git")).unwrap();
        std::fs::create_dir(project.join(".eidnara")).unwrap();
    }
    std::fs::write(malformed.join(".eidnara/eidnara.jsonc"), "{\n  memory: 1 }").unwrap();
    std::fs::create_dir(unreadable.join(".eidnara/eidnara.json")).unwrap();
    std::fs::write(plugins.join(".eidnara/eidnara.jsonc"), "{\n\n memory: 1 }").unwrap();
    for harness in ["opencode", "pi"] {
        let route = daemon.route(&plugins, harness, "plugin-session").await;
        daemon
            .client
            .close_route(route)
            .await
            .expect("route closes");
    }
    for (workspace, project) in [("ws-malformed", &malformed), ("ws-unreadable", &unreadable)] {
        for request_id in ["b-1", "b-2"] {
            let mut gateway = daemon.gateway();
            let answer = gateway.bind(&mapped(request_id, workspace, project)).await;
            let binding = gateway.binding(&handle_of(&answer)).unwrap();
            assert_eq!(binding.project_root(), project);
            gateway.close().await;
        }
    }
    let absent = format!(
        "daemon: the user's configuration file {} is absent and leaves memory on",
        memory_off::user_tier(&daemon, &sent).display()
    );
    let Daemon {
        fixture, client, ..
    } = daemon;
    client.close().await.expect("client closes");
    let output = fixture.shutdown();
    for stream in [&output.stdout, &output.stderr] {
        assert!(!stream.contains("directory-the-caller-sent"), "{stream}");
    }
    // The fixture's start read the first line of standard output as its readiness line, so one line is that line alone.
    assert_eq!(output.stdout.lines().count(), 1, "{}", output.stdout);
    let log = support::log_time::texts_of(&output.stderr);
    // The memory reviewer's first pass writes this line at a moment of its own, so it is read by its whole text and holds no place in the order.
    let written: Vec<&str> = log
        .lines()
        .filter(|line| {
            *line != "daemon: memory_reviewer activation gate closed: no activation record"
        })
        .collect();
    let expected: Vec<String> = [
        "config file .eidnara/eidnara.jsonc of the bound project is not valid JSONC (key must be a string at line 3 column 2); it turns memory off for every session that starts before it reads, unless an earlier version that this daemon accepted stands in for it",
        "config file .eidnara/eidnara.jsonc of the bound project is not valid JSONC (key must be a string at line 2 column 3); it turns memory off for every session that starts before it reads, unless an earlier version that this daemon accepted stands in for it",
        "config file .eidnara/eidnara.json of the bound project could not be read (not a regular file); it turns memory off for every session that starts before it reads, unless an earlier version that this daemon accepted stands in for it",
    ]
    .iter()
    .flat_map(|refused| [refused; 2])
    .flat_map(|refused| {
        let file = if refused.contains(".jsonc") { ".eidnara/eidnara.jsonc" } else { ".eidnara/eidnara.json" };
        [
            format!("daemon: config warning: the project tier ({file} of the bound project) gives no JSON object and may hold an opt-out; memory is off for every session bound before it reads"),
            format!("daemon: config warning: {refused}"),
            format!(
                "daemon: config warning: configuration unresolved ({refused}); no admitted document of the project tier is held, so its settings outside memory stand at their defaults; no session newly takes Eidnara's folding"
            ),
        ]
    })
    .collect();
    assert_eq!(written[0], absent, "{log}");
    assert_eq!(written[1..], expected, "{log}");
}

/// The unmapped root lies under the process file system, which holds only the names the kernel gives it: where
/// `/proc` is that file system, by its type, the root does not resolve, and neither it nor the probed directory
/// can be made. Nothing is tried under `/proc` where it is not.
#[cfg(target_os = "linux")]
#[test]
fn the_unmapped_root_can_be_neither_resolved_nor_made() {
    let procfs =
        rustix::fs::statfs("/proc").is_ok_and(|fs| fs.f_type == rustix::fs::PROC_SUPER_MAGIC);
    if !procfs {
        return;
    }
    let root = unmapped_root("ws-alpha");
    let resolved = std::fs::canonicalize(&root).expect_err("the root does not resolve");
    assert_eq!(resolved.kind(), std::io::ErrorKind::NotFound);
    let created = std::fs::create_dir_all(&root).expect_err("the root cannot be made");
    assert_eq!(created.kind(), std::io::ErrorKind::NotFound);
    let made = std::fs::create_dir(RESERVED_PATH).expect_err("the probed directory cannot be made");
    assert_eq!(made.kind(), std::io::ErrorKind::NotFound);
    assert!(std::fs::symlink_metadata(RESERVED_PATH).is_err());
}

/// ID3: while anything stands at the probed path, a directory, a file or a link whose target is absent, and where
/// the probe fails for another reason than absence, an unmapped Bind and an unmapped seed are refused with
/// `reserved_path_present` and no handle, ahead of any connection, so no route opens; a mapped Bind on the refused
/// gateway then binds.
#[tokio::test]
async fn an_unmapped_bind_is_refused_while_the_probed_path_exists() {
    let daemon = Daemon::start().await;
    let scratch = daemon.scratch.path();
    std::fs::create_dir(scratch.join("directory")).unwrap();
    std::fs::write(scratch.join("file"), "not a directory").unwrap();
    std::os::unix::fs::symlink(scratch.join("absent"), scratch.join("dead-link")).unwrap();
    let project = scratch.join("project");
    std::fs::create_dir_all(project.join(".git")).unwrap();
    let unmapped = bind_request("b-1", &[1], "ws-alpha", "p-1");
    let refused = json!({"request_id": "b-1", "refusal": "reserved_path_present"});
    for name in ["directory", "file", "dead-link", "file/under-a-file"] {
        let probe = scratch.join(name);
        let no_daemon =
            GatewayConfig::new(scratch.join("no-daemon.json")).with_reserved_probe(&probe);
        let answer = Gateway::new(no_daemon).bind(&unmapped).await;
        assert_eq!(serde_json::to_value(&answer).unwrap(), refused, "{name}");
        let config = daemon.config().with_reserved_probe(&probe);
        assert_eq!(
            seed(&config, &unmapped, &put("m", "never written")).await,
            Err(SeedError::Refused(Refusal::ReservedPathPresent)),
            "{name}"
        );
        let mut gateway = Gateway::new(config);
        let answer = gateway.bind(&unmapped).await;
        assert_eq!(serde_json::to_value(&answer).unwrap(), refused, "{name}");
        let bound = gateway.bind(&mapped("b-2", "ws-alpha", &project)).await;
        let binding = gateway.binding(&handle_of(&bound)).unwrap();
        assert_eq!(
            binding.project_root(),
            std::fs::canonicalize(&project).unwrap()
        );
        gateway.close().await;
    }
}

/// The gateway derives the identity again once the route stands. A mapped directory that resolves to another root
/// by then, and an unmapped workspace whose probed path appeared by then, are refused by Bind and by a seed, which
/// writes nothing; the daemon sees each route's connection end, and the gateway stays unbound.
#[tokio::test]
async fn a_change_between_the_two_resolutions_closes_the_route_and_refuses() {
    let daemon = Daemon::start().await;
    let scratch = std::fs::canonicalize(daemon.scratch.path()).unwrap();
    let (first, second) = (scratch.join("first"), scratch.join("second"));
    std::fs::create_dir_all(first.join(".git")).unwrap();
    std::fs::create_dir_all(second.join(".git")).unwrap();
    let link = scratch.join("project");
    std::os::unix::fs::symlink(&first, &link).unwrap();
    let swap = {
        let link = link.clone();
        move || {
            let target = if std::fs::read_link(&link).unwrap() == first {
                &second
            } else {
                &first
            };
            std::fs::remove_file(&link).unwrap();
            std::os::unix::fs::symlink(target, &link).unwrap();
        }
    };
    let probe = scratch.join("appears");
    let appear = {
        let probe = probe.clone();
        move || std::fs::create_dir(&probe).unwrap()
    };
    let cases = [
        (
            daemon.config().with_between_resolutions(swap),
            mapped("b-1", "ws-alpha", &link),
            Refusal::DirectoryUnresolved,
        ),
        (
            daemon
                .config()
                .with_reserved_probe(&probe)
                .with_between_resolutions(appear),
            bind_request("b-1", &[1], "ws-alpha", "p-1"),
            Refusal::ReservedPathPresent,
        ),
    ];
    for (config, request, refusal) in cases {
        let ended = daemon.ended_connections().await;
        let mut gateway = Gateway::new(config.clone());
        assert_eq!(refusal_of(&gateway.bind(&request).await), refusal);
        daemon.await_ended_connections(ended + 1).await;
        let unknown_version = BindRequest {
            versions: vec![7],
            ..request.clone()
        };
        assert_eq!(
            refusal_of(&gateway.bind(&unknown_version).await),
            Refusal::UnsupportedVersion,
            "the refused gateway holds no binding"
        );
        let _ = std::fs::remove_dir(&probe);
        let tip = daemon.tip().await;
        assert_eq!(
            seed(&config, &request, &put("m", "never written")).await,
            Err(SeedError::Refused(refusal))
        );
        daemon.await_ended_connections(ended + 2).await;
        assert_eq!(
            daemon.tip().await,
            tip,
            "a seed refused behind the open writes nothing"
        );
    }
}

/// How many gateways fill the daemon's connections: the fixture's own client holds one of them.
fn gateways_at_the_bound() -> usize {
    host_runtime::HostLimits::default().max_connections - 1
}

/// The daemon admits a fixed number of connections for all of its clients, and the fixture's own client holds one: a
/// gateway binds for each of the others, taking one connection. While they hold them, a further Bind tries its
/// connect again until the gateway's window has passed and answers `daemon_busy`, and so does a seed; neither writes.
/// The seeding mode connects as an operator's command, at once, and writes beside them, taking none of their connections.
/// Each bound gateway still answers a
/// Find for its own workspace, and the refused gateway binds once a bound one has closed.
#[tokio::test]
async fn at_the_daemons_bound_a_further_bind_is_busy_while_the_bound_gateways_serve() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let mut bound = Vec::new();
    for index in 0..gateways_at_the_bound() {
        let request = bind_request("b-1", &[1], &format!("ws-{index}"), "p-1");
        let text = format!("bounded memory {index}");
        let memory = seed(&config, &request, &put("m", &text))
            .await
            .expect("seeded");
        let activated = daemon.activated_connections().await;
        let mut gateway = daemon.gateway();
        let handle = handle_of(&gateway.bind(&request).await);
        assert_eq!(
            daemon.activated_connections().await,
            activated + 1,
            "a Bind takes one connection"
        );
        bound.push((gateway, handle, memory));
    }
    let tip = daemon.tip().await;
    let further = bind_request("b-2", &[1], "ws-further", "p-1");
    let mut refused = daemon.gateway();
    // The second Bind on the same gateway shows that a refused one leaves it open to another. I2: the refusal's line
    // holds the request's id and the word and no other member, `versions` among them.
    for _ in 0..2 {
        let started = Instant::now();
        assert_eq!(
            serde_json::to_value(refused.bind(&further).await).unwrap(),
            json!({"request_id": "b-2", "refusal": "daemon_busy"})
        );
        assert!(
            started.elapsed() >= BUSY_WINDOW,
            "the Bind tried its connect through the window"
        );
    }
    let started = Instant::now();
    assert_eq!(
        seed(&config, &further, &put("m", "never written")).await,
        Err(SeedError::Refused(Refusal::DaemonBusy))
    );
    assert!(
        started.elapsed() >= BUSY_WINDOW,
        "the seed tried its connect through the window"
    );
    assert_eq!(
        daemon.tip().await,
        tip,
        "a refused Bind and a refused seed write nothing"
    );
    let managed = process::place_marker(&daemon);
    let steps = Arc::new(AtomicUsize::new(0));
    let counted = config.clone().with_behind_the_latch({
        let steps = Arc::clone(&steps);
        move || {
            steps.fetch_add(1, Ordering::Relaxed);
        }
    });
    let line = support::gateway_process::put("ws-further", "m", "written beside them");
    let statement = portable_gateway::SeedLine::parse(&line).expect("the statement decodes");
    let written = statement.seed(&counted, &managed).await;
    written.expect("the seeding mode has a place beside the daemon's clients");
    assert_eq!(
        steps.load(Ordering::Relaxed),
        2,
        "the marker's step and one connect's"
    );
    // At the daemon's bound, bound gateways still serve Find requests even as a further Bind receives `daemon_busy`.
    let finds = async {
        for (gateway, handle, memory) in &bound {
            let request = FindRequest {
                request_id: "f-1".to_owned(),
                handle: handle.clone(),
                query: "bounded".to_owned(),
                sources: vec!["memory".to_owned()],
                limit: 32,
                deadline_ms: 5000,
                candidates: None,
            };
            let answer =
                serde_json::to_value(gateway.find(&request, Received::now()).await).unwrap();
            // A seeded memory is the assistant's, which the store serves as inferred.
            let result = json!({"source": "memory", "key": memory.object_id, "revision": memory.revision, "label": "inferred"});
            assert_eq!(answer["results"], json!([result]), "{answer}");
            let complete =
                json!({"source": "memory", "outcome": "complete", "freshness": "current"});
            assert_eq!(answer["sources"], json!([complete]), "{answer}");
        }
    };
    let (busy, ()) = tokio::join!(refused.bind(&further), finds);
    assert_eq!(refusal_of(&busy), Refusal::DaemonBusy);
    let (closed, ..) = bound.remove(0);
    closed.close().await;
    handle_of(&refused.bind(&further).await);
    refused.close().await;
    for (gateway, ..) in bound {
        gateway.close().await;
    }
}

/// With the daemon at its bound, a Bind sent at once behind another gateway's close is bound: the daemon releases
/// the closed connection a moment after the close returns, and the next Bind tries its connect again until then,
/// inside the gateway's window. Twenty cycles of a close and a Bind meet no refusal.
#[tokio::test]
async fn at_the_daemons_bound_a_bind_right_behind_a_close_is_bound() {
    let daemon = Daemon::start().await;
    let request = |index: usize| bind_request("b-1", &[1], &format!("ws-{index}"), "p-1");
    let mut bound = std::collections::VecDeque::new();
    for index in 0..gateways_at_the_bound() {
        let mut gateway = daemon.gateway();
        handle_of(&gateway.bind(&request(index)).await);
        bound.push_back(gateway);
    }
    let further = request(gateways_at_the_bound());
    assert_eq!(
        refusal_of(&daemon.gateway().bind(&further).await),
        Refusal::DaemonBusy,
        "the daemon is at its bound"
    );
    for cycle in 0..20 {
        bound.pop_front().unwrap().close().await;
        let mut gateway = daemon.gateway();
        if let BindBody::Refused { refusal, .. } = gateway.bind(&request(cycle)).await.body {
            panic!("cycle {cycle}: the Bind behind the close was refused with {refusal:?}");
        }
        bound.push_back(gateway);
    }
    for gateway in bound {
        gateway.close().await;
    }
}

/// Sixteen gateways are the most that one workspace has at once: the next Bind for it is `daemon_busy`, though as many
/// connections again are free, and each of those is another workspace's. A gateway counts for the workspace of its Bind and
/// not for one that it reaches, and one that closes gives its place back to its own workspace: twenty Binds, each right
/// behind such a close, are bound. Fails for a daemon whose connections go to whoever binds first, for a count of routes,
/// and for a place that a closed gateway keeps.
#[tokio::test]
async fn one_workspace_has_half_of_the_connections_and_leaves_the_other_half() {
    let daemon = Daemon::start().await;
    let reaching = |workspace: &str| BindRequest {
        sources: vec!["memory".to_owned(), "other".to_owned()],
        operations: vec!["find".to_owned(), "reach".to_owned()],
        ..bind_request("b-1", &[2], workspace, "p-1")
    };
    let mut held = Vec::new();
    for index in 0..16 {
        let mut gateway = daemon.gateway();
        let handle = handle_of(&gateway.bind(&reaching("ws-one")).await);
        if index == 0 {
            let reached = gateway
                .reach(&reach::reach_of(&handle, &[("other", "ws-two")]))
                .await;
            let reached = serde_json::to_value(reached).unwrap();
            assert_eq!(reached["outcome"], "reached", "{reached}");
        }
        held.push(gateway);
    }
    let busy = refusal_of(&daemon.gateway().bind(&reaching("ws-one")).await);
    assert_eq!(busy, Refusal::DaemonBusy);
    for _ in 0..20 {
        held.pop().unwrap().close().await;
        let mut gateway = daemon.gateway();
        handle_of(&gateway.bind(&reaching("ws-one")).await);
        held.push(gateway);
    }
    // The fixture's own client holds one of the other half's.
    for _ in 0..15 {
        let mut gateway = daemon.gateway();
        handle_of(&gateway.bind(&reaching("ws-two")).await);
        held.push(gateway);
    }
    let busy = refusal_of(&daemon.gateway().bind(&reaching("ws-two")).await);
    assert_eq!(busy, Refusal::DaemonBusy, "each connection is taken");
    held.remove(1).close().await;
    let mut sixteenth = daemon.gateway();
    handle_of(&sixteenth.bind(&reaching("ws-two")).await);
    held.push(sixteenth);
    held.remove(1).close().await;
    let busy = refusal_of(&daemon.gateway().bind(&reaching("ws-two")).await);
    assert_eq!(busy, Refusal::DaemonBusy, "its own half is taken");
    for gateway in held {
        gateway.close().await;
    }
}

/// A connect that runs past the internal client's time limit for a connect is no busy connect: the Bind answers
/// `daemon_unreachable`, which a gateway that reads every connect that failed behind its dial as a daemon with no
/// connection to give answers `daemon_busy`. The daemon here is stopped behind its publication, so the connect
/// passes its limit while it waits for the daemon's proof. The route's unit test of the connect's codes holds the
/// client's code for a passed limit, `handshake_timeout`, to an unreachable daemon; this test holds the Bind's refusal
/// and that the Bind took at least the limit.
#[tokio::test]
async fn a_connect_that_runs_past_its_time_limit_is_unreachable_and_not_busy() {
    use rustix::process::{Pid, Signal, kill_process};
    let daemon = Daemon::start().await;
    let tip = daemon.tip().await;
    let process = i32::try_from(daemon.fixture.pid()).expect("a process id");
    let process = Pid::from_raw(process).expect("a process id");
    kill_process(process, Signal::STOP).expect("the daemon is stopped");
    let started = Instant::now();
    let answer = daemon
        .gateway()
        .bind(&bind_request("b-1", &[1], "ws-late", "p-1"))
        .await;
    let took = started.elapsed();
    kill_process(process, Signal::CONT).expect("the daemon goes on");
    assert_eq!(refusal_of(&answer), Refusal::DaemonUnreachable);
    // The control: the connect ran to its limit, where a daemon that answers binds or refuses well inside it.
    assert!(
        took >= host_runtime::CLIENT_HANDSHAKE_TIMEOUT,
        "the connect ended {took:?} after its start"
    );
    assert_eq!(daemon.tip().await, tip, "a refused Bind writes nothing");
}

/// Why the unmapped root lies where no directory can stand: under a scratch directory that stands where an
/// ordinary `eidnara-workspace` directory would, a root keeps its `.` spelling and binds as the workspace's own
/// identity while nothing stands at its resolved path. A directory that appears there takes the identity of a later
/// bind under the same spelling, while the binding made before keeps its rows.
#[tokio::test]
async fn a_directory_at_a_roots_resolved_path_takes_a_later_binds_identity() {
    let daemon = Daemon::start().await;
    let reserved = std::fs::canonicalize(daemon.scratch.path())
        .unwrap()
        .join("eidnara-workspace");
    let hex = ALPHA_ROOT.rsplit('/').next().unwrap();
    let spelled = PathBuf::from(format!("{}/./{hex}", reserved.display()));
    let directory = reserved.join(hex);

    let before = daemon.route(&spelled, HARNESS, "before").await;
    daemon
        .commit_memory(before, &spelled, "before", "memory-before")
        .await;
    let kept = [("memory-before".to_owned(), scope_of(&spelled))];
    assert_eq!(daemon.served(before, &spelled, "before").await, kept);

    std::fs::create_dir_all(&directory).unwrap();
    assert_eq!(daemon.served(before, &spelled, "before").await, kept);
    let after = daemon.route(&spelled, HARNESS, "after").await;
    assert_eq!(daemon.served(after, &spelled, "after").await, []);
    daemon
        .commit_memory(after, &spelled, "after", "memory-after")
        .await;
    let taken = [("memory-after".to_owned(), scope_of(&directory))];
    assert_eq!(daemon.served(after, &spelled, "after").await, taken);
    let inside = daemon.route(&directory, "opencode", "plugin").await;
    assert_eq!(daemon.served(inside, &directory, "plugin").await, taken);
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
/// above the directory's real path that holds `.git` as a directory, a file or a link to a directory, past a `.git`
/// link whose target is absent, or the real path itself where no `.git` stands at or above it. A real path that is
/// not UTF-8 is refused with nothing written, also where the root above it is UTF-8. Two workspaces at one root
/// share its names. ID5: a mapped Bind leaves the store's tip as it was.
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
    let live_link_repo = tree.join("live-link-repo");
    std::fs::create_dir_all(live_link_repo.join("sub")).unwrap();
    std::os::unix::fs::symlink(dir_repo.join(".git"), live_link_repo.join(".git")).unwrap();

    let cases = vec![
        ("at-root", nested.clone(), nested.clone()),
        ("dir", dir_repo.join("a/b"), dir_repo.clone()),
        ("symlinked", file_repo.join("link-to-b"), dir_repo.clone()),
        ("dotdot", file_repo.join("link-to-b/.."), file_repo.clone()),
        ("file", file_repo.join("sub"), file_repo.clone()),
        ("plain", plain.clone(), plain.clone()),
        (
            "dead-link",
            dead_link_repo.join("inner"),
            dead_link_repo.clone(),
        ),
        (
            "live-link",
            live_link_repo.join("sub"),
            live_link_repo.clone(),
        ),
    ];
    let statement = put("m", "seeded in a mapped workspace");
    let mut seeded_ids = std::collections::BTreeMap::new();
    for (case, directory, root) in cases {
        let workspace = format!("ws-{case}");
        let tip = daemon.tip().await;
        let mut gateway = daemon.gateway();
        let bound = gateway.bind(&mapped("b-1", &workspace, &directory)).await;
        let binding = gateway.binding(&handle_of(&bound)).unwrap();
        assert_eq!(binding.project_root(), root, "{case}");
        gateway.close().await;
        daemon.await_live_connections(1).await;
        assert_eq!(daemon.tip().await, tip, "a mapped Bind wrote: {case}");

        let plugin_id = format!("plugin-{case}");
        daemon.plugin_put(&root, &plugin_id).await;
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
        seeded_ids.insert(case, seeded.object_id);
    }
    assert_eq!(
        seeded_ids["dir"], seeded_ids["symlinked"],
        "two workspaces at one root share its names"
    );

    let config = daemon.config();
    let mapped_seed = seed(
        &config,
        &mapped("s", "ws-dir", &dir_repo.join("a/b")),
        &statement,
    )
    .await
    .expect("the mapped statement replays");
    assert_eq!(mapped_seed.object_id, seeded_ids["dir"]);
    let unmapped_seed = seed(
        &config,
        &bind_request("s", &[1], "ws-dir", "p-1"),
        &statement,
    )
    .await
    .expect("the same names under another root write another memory");
    assert_ne!(mapped_seed.object_id, unmapped_seed.object_id);

    // A starting directory whose real path is not UTF-8 is refused, in Bind and in a seed, which writes nothing:
    // a directory with such a name beneath a checkout whose root is UTF-8, and a checkout beneath it whose own
    // root is not. The plugins read such a path with each invalid part replaced, so the two could name two roots.
    #[cfg(target_os = "linux")]
    {
        let not_utf8 = dir_repo.join(std::ffi::OsStr::from_bytes(b"not-utf8-\xff"));
        let checkout = not_utf8.join(std::ffi::OsStr::from_bytes(b"checkout-\xfe"));
        std::fs::create_dir_all(checkout.join(".git")).unwrap();
        std::fs::create_dir_all(checkout.join("sub")).unwrap();
        std::os::unix::fs::symlink(&not_utf8, tree.join("to-not-utf8")).unwrap();
        std::os::unix::fs::symlink(checkout.join("sub"), tree.join("to-checkout")).unwrap();
        let tip = daemon.tip().await;
        for link in ["to-not-utf8", "to-checkout"] {
            let request = mapped("b-1", "ws-not-utf8", &tree.join(link));
            let answer = daemon.gateway().bind(&request).await;
            assert_eq!(refusal_of(&answer), Refusal::DirectoryUnresolved, "{link}");
            assert_eq!(
                seed(&config, &request, &statement).await,
                Err(SeedError::Refused(Refusal::DirectoryUnresolved)),
                "{link}"
            );
        }
        assert_eq!(daemon.tip().await, tip, "a refused seed writes nothing");
    }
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
    assert_eq!(
        seed(
            &daemon.config(),
            &mapped("s", "ws-alpha", &home),
            &put("m", "never written")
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
        (("ws-alpha", "p-1", "s-1"), ALPHA_SESSION),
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
/// and the gateway's debug form holds neither, nor the workspace id, the principal or the workspace's root. The
/// crate writes no log line of its own; the gateway process's own standard error is checked with that process.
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
    let debug = format!("{first:?}");
    assert!(
        debug.contains("Binding"),
        "the debug form shows a bound gateway"
    );
    for word in ["ws-alpha", "p-1", ALPHA_ROOT.rsplit('/').next().unwrap()] {
        assert!(!debug.contains(word), "the debug form holds {word}");
    }
    first.close().await;
    second.close().await;
}

/// CF3: the seeding function writes under the scope of the binding Bind gives the workspace, with the memory
/// tool's values or the source kind, lineage and rationale a statement names, the statement's category and its
/// writer as the commit's actor; a correct supersedes its predecessor on the lineage at the next revision under a
/// new object id and keeps the source kind it names, and a retire invalidates. Each statement replays as sent and
/// is rejected under another writer, with another source kind or with other content.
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

    let style = |text, writer| SeedStatement::Put {
        name: "style",
        memory: SeedMemory::tool("PROJECT_RULES", text),
        writer,
    };
    let put = style("tabs, not spaces", "agent:seeder");
    let first = seed(&config, &request, &put).await.expect("put");
    assert_eq!(first.revision, 1);
    assert_eq!(seed(&config, &request, &put).await.expect("replay"), first);
    assert!(
        !format!("{put:?}").contains("tabs") && !format!("{put:?}").contains("style"),
        "the debug form holds neither the memory's name nor its text"
    );
    let reused = Err(SeedError::Rejected(
        "invalid: operation_key_reused".to_owned(),
    ));
    let tip = daemon.tip().await;
    let other_text = style("a reused name with other text", "agent:seeder");
    assert_eq!(seed(&config, &request, &other_text).await, reused);
    let other_writer = style("tabs, not spaces", "agent:other");
    assert_eq!(
        daemon.admitted(&config, &request, &other_writer).await,
        reused
    );
    let other_kind = SeedStatement::Put {
        name: "style",
        memory: SeedMemory {
            source_kind: "user",
            ..SeedMemory::tool("PROJECT_RULES", "tabs, not spaces")
        },
        writer: "agent:seeder",
    };
    assert_eq!(
        daemon.admitted(&config, &request, &other_kind).await,
        reused,
        "a reused name with another source kind is no replay"
    );
    assert_eq!(daemon.tip().await, tip, "a rejected put writes nothing");
    // A second name is a second memory, also with the first one's category, text and writer.
    let named_apart = SeedStatement::Put {
        name: "layout",
        memory: SeedMemory::tool("PROJECT_RULES", "tabs, not spaces"),
        writer: "agent:seeder",
    };
    let apart = seed(&config, &request, &named_apart)
        .await
        .expect("a put under a second name");
    assert_ne!(apart.object_id, first.object_id);
    assert!(daemon.row(&root, &apart.object_id).await.is_some());
    let row = daemon.row(&root, &first.object_id).await.expect("put row");
    assert_eq!(row["scope_id"], scope_of(&root).as_str());
    assert_eq!(row["scope_id"], ALPHA_SCOPE);
    assert_eq!(row["object"]["source_kind"], "assistant");
    assert_eq!(row["object"]["domain_id"], "memory");
    assert_eq!(row["object"]["source_id"], "eidnara_memory");
    assert_eq!(row["object"]["source_revision"], 1);
    assert_eq!(row["decision"]["decision_kind"], "PROJECT_RULES");
    assert_eq!(row["decision"]["payload"]["summary"], "tabs, not spaces");
    assert_eq!(row["decision"]["payload"]["rationale"], "");
    let (producer, actor, cause, _) = daemon.stored(&first.object_id);
    assert_eq!(
        [producer, actor, cause],
        ["plugin", "agent:seeder", "portable_seed"]
    );

    let correct = |predecessor, text, writer| SeedStatement::Correct {
        predecessor,
        memory: SeedMemory::tool("DECISION", text),
        writer,
    };
    let second = seed(
        &config,
        &request,
        &correct(&first, "spaces, after all", "agent:corrector"),
    )
    .await
    .expect("correct");
    let again = correct(&second, "tabs again", "agent:corrector");
    let third = seed(&config, &request, &again)
        .await
        .expect("a second correct");
    assert_eq!([second.revision, third.revision], [2, 3]);
    let row = daemon
        .row(&root, &third.object_id)
        .await
        .expect("corrected row");
    assert_eq!(row["scope_id"], ALPHA_SCOPE);
    assert_eq!(row["object"]["source_id"], "eidnara_memory");
    assert_eq!(row["object"]["source_revision"], 3);
    assert_eq!(row["decision"]["decision_kind"], "DECISION");
    assert_eq!(row["decision"]["payload"]["summary"], "tabs again");
    let ids: BTreeSet<_> = [&first, &second, &third]
        .map(|w| w.object_id.clone())
        .into();
    assert_eq!(ids.len(), 3, "each correct is served under a new object id");
    for (predecessor, successor) in [(&first, &second), (&second, &third)] {
        assert_eq!(daemon.row(&root, &predecessor.object_id).await, None);
        let superseded_by = daemon.stored(&predecessor.object_id).3;
        assert_eq!(superseded_by.as_deref(), Some(successor.object_id.as_str()));
        assert_eq!(daemon.stored(&successor.object_id).1, "agent:corrector");
    }

    let retire = |writer| SeedStatement::Retire {
        memory: &third,
        writer,
    };
    assert_eq!(
        seed(&config, &request, &retire("agent:retirer"))
            .await
            .expect("retire"),
        third
    );
    assert_eq!(daemon.row(&root, &third.object_id).await, None);

    // Each statement replays as it was sent, writes nothing more, and is rejected under another writer; the first
    // Put replays although its memory has since been corrected and retired.
    let tip = daemon.tip().await;
    assert_eq!(seed(&config, &request, &again).await, Ok(third.clone()));
    assert_eq!(
        seed(&config, &request, &retire("agent:retirer")).await,
        Ok(third.clone())
    );
    assert_eq!(seed(&config, &request, &put).await, Ok(first.clone()));
    assert_eq!(daemon.tip().await, tip, "replays write nothing");
    let other = correct(&second, "tabs again", "agent:other");
    assert_eq!(seed(&config, &request, &other).await, reused);
    assert_eq!(
        seed(&config, &request, &retire("agent:other")).await,
        reused
    );
    assert_eq!(
        daemon.tip().await,
        tip,
        "a rejected correction or retirement writes nothing"
    );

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
    let marked = daemon
        .admitted(&config, &request, &marked)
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
    let revised = daemon
        .admitted(&config, &request, &revised)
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
    let retired = SeedStatement::Retire {
        memory: &revised,
        writer: "agent:test",
    };
    daemon
        .admitted(&config, &request, &retired)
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
    // A statement of `false` is none: the missing directory is never resolved, and the Bind goes on to the daemon.
    let statement_false = BindRequest {
        existing_project: false,
        ..mapped("b-1", "ws-alpha", &missing)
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
        (statement_false, &config, "daemon_unreachable"),
        (relative, &config, "malformed_request"),
        (
            BindRequest {
                directory: Some("relative/project".to_owned()),
                ..bind_request("b-1", &[1], "ws-alpha", "p-1")
            },
            &config,
            "malformed_request",
        ),
        (
            bind_request("b-1", &[0, 1], "ws-alpha", "p-1"),
            &config,
            "malformed_request",
        ),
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
        let unknown_version = bind_request("b-2", &[7], "ws-alpha", "p-1");
        assert_eq!(
            refusal_of(&gateway.bind(&unknown_version).await),
            Refusal::UnsupportedVersion,
            "{refusal}: the refused gateway holds no binding"
        );
    }
    // A malformed request echoes its id only where the decoder found that id valid.
    for request_id in [String::new(), "r".repeat(129)] {
        let request = BindRequest {
            request_id,
            ..bind_request("b-1", &[1], "ws-alpha", "p-1")
        };
        let answer = Gateway::new(config.clone()).bind(&request).await;
        assert_eq!(
            serde_json::to_value(&answer).unwrap(),
            json!({"refusal": "malformed_request"})
        );
    }
    let malformed = [
        BindRequest {
            directory: Some("relative/project".to_owned()),
            ..bind_request("s", &[1], "ws-alpha", "p-1")
        },
        BindRequest {
            directory: Some("relative/project".to_owned()),
            existing_project: true,
            ..bind_request("s", &[1], "ws-alpha", "p-1")
        },
        BindRequest {
            existing_project: true,
            ..bind_request("s", &[1], "ws-alpha", "p-1")
        },
    ];
    for request in &malformed {
        assert_eq!(
            seed(&config, request, &put("m", "never written")).await,
            Err(SeedError::Refused(Refusal::MalformedRequest))
        );
    }
    assert!(!connection_file.exists());
    assert_eq!(std::fs::read_dir(scratch.path()).unwrap().count(), 0);
}

/// A correct whose predecessor stands at the contract's highest revision is rejected before anything is sent,
/// and one below it goes on to the daemon. CF3: the request's identity is derived first, so a correct at the highest
/// revision in a request the decoder refuses, one with a relative `directory`, is refused `malformed_request`.
#[tokio::test]
async fn a_correct_past_the_highest_revision_is_rejected_unsent() {
    let scratch = tempfile::tempdir().unwrap();
    let config = GatewayConfig::new(scratch.path().join("connection.json"))
        .with_reserved_probe(scratch.path().join("no-reserved-path"));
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
    let relative = BindRequest {
        directory: Some("relative/project".to_owned()),
        ..bind_request("s", &[1], "ws-alpha", "p-1")
    };
    assert_eq!(
        seed(&config, &relative, &correct).await,
        Err(SeedError::Refused(Refusal::MalformedRequest)),
        "a malformed request is refused ahead of the predecessor's revision"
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

/// The production constructor probes `/proc/eidnara-workspace` itself, the unmapped root lies beneath that same
/// path, and the home directory comes from `HOME`.
#[test]
fn the_production_configuration_probes_the_reserved_path() {
    let config = GatewayConfig::new("/run/connection.json");
    assert_eq!(config.connection_file(), Path::new("/run/connection.json"));
    assert_eq!(RESERVED_PATH, "/proc/eidnara-workspace");
    assert_eq!(config.reserved_probe().as_os_str(), RESERVED_PATH);
    assert!(
        unmapped_root("ws-alpha")
            .as_os_str()
            .as_bytes()
            .starts_with(format!("{RESERVED_PATH}/./").as_bytes())
    );
    if let Some(home) = std::env::var_os("HOME").filter(|home| !home.is_empty()) {
        assert_eq!(config.home(), Some(Path::new(&home)));
    }
}

/// I6: the harness the gateway's routes are opened with is `cli`, the harness the daemon keeps out of its
/// background work.
#[test]
fn the_gateway_harness_is_the_observational_harness() {
    assert_eq!(HARNESS, "cli");
    assert_eq!(HARNESS, daemon::OBSERVATIONAL_HARNESS);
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

/// I5: the library writes no log line. Its root denies the print and debug macros, and its direct normal
/// dependencies are the reviewed set below, none a logging crate: a change to that set fails here, so each new
/// dependency of the gateway is read once for what it writes.
#[test]
fn the_gateway_depends_on_no_logging_crate() {
    let expected: BTreeSet<String> = [
        "context-core",
        "getrandom",
        "host-runtime",
        "portable-contract",
        "portable-gateway",
        "serde",
        "serde_json",
        "sha2",
        "subtle",
        "tokio",
    ]
    .map(str::to_owned)
    .into();
    assert_eq!(
        tree_packages(&["--package", "portable-gateway", "--depth", "1"]),
        expected
    );
}

/// Whether the host refuses a request.
type Refuses = fn(&Value) -> bool;

/// What a scripted host is told to do at its admission boundary, and what it saw there.
#[derive(Default)]
struct Script {
    /// The target and the identity of each route the host was asked to open.
    opens: Mutex<Vec<(RouteTarget, RouteIdentity)>>,
    /// A step the host runs while it holds a route's open, before it answers it.
    before_answer: Mutex<Option<Box<dyn Fn() + Send>>>,
    /// Whether the host refuses the opens it is asked for.
    refuse: AtomicBool,
    /// The routes the host admitted, and those of them that have ended.
    admitted: Mutex<Vec<RouteHandle>>,
    ended: Mutex<Vec<RouteHandle>>,
    /// The body of each request, and the answer every request gets, as the bytes the host sends.
    requests: Mutex<Vec<Value>>,
    answer: Mutex<String>,
    /// The answer to the read that the gateway sends behind a route's open, `kernel.project.show`, where it is not the
    /// daemon's for a root that it resolved as its caller did.
    shown: Mutex<Option<String>>,
    /// While it is set, the host holds that read and answers it once it is unset.
    holds_shown: AtomicBool,
    /// The requests the host answers with `invalid_params`.
    refuses: Mutex<Option<Refuses>>,
    /// Whether the host takes requests yet.
    active: AtomicBool,
}

/// The scripted host's handler: the module `context` as a tool provider, as the daemon publishes it.
struct Scripted(Arc<Script>);

impl HostHandler for Scripted {
    fn opens_for_command(&self, _: &RouteTarget, _: &RouteIdentity) -> bool {
        true
    }

    fn manifests(&self) -> Vec<ManifestSnapshot> {
        vec![ManifestSnapshot {
            module_id: "context".to_owned(),
            module_version: "0.0.0".to_owned(),
            provides: vec![json!({
                "role": "tool_provider",
                "tools": [{"name": "scripted", "execution_mode": "pure", "schema": {"type": "object"}}],
                "identity_scope": ["session", "project"],
                "concurrency": "module_managed",
                "emits_push": false,
                "sub_supervises": false,
            })],
            control_ops: Vec::new(),
        }]
    }

    async fn initialize(&self, _init: HostInit) -> Result<(), InitError> {
        Ok(())
    }

    async fn activate(&self) -> Result<(), InitError> {
        self.0.active.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn bind(
        &self,
        route: RouteHandle,
        target: RouteTarget,
        identity: RouteIdentity,
    ) -> BindOutcome {
        self.0.opens.lock().unwrap().push((target, identity));
        if let Some(step) = self.0.before_answer.lock().unwrap().as_ref() {
            step();
        }
        if self.0.refuse.load(Ordering::SeqCst) {
            BindOutcome::Reject {
                code: "scripted_refusal".to_owned(),
                message: "the scripted host refuses this open".to_owned(),
            }
        } else {
            self.0.admitted.lock().unwrap().push(route);
            BindOutcome::Accept
        }
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        let request = serde_json::from_slice(&ctx.body).expect("a request is JSON");
        let refuses = *self.0.refuses.lock().unwrap();
        let refused = refuses.is_some_and(|refuses| refuses(&request));
        let is_shown = request["method"] == "kernel.project.show";
        self.0.requests.lock().unwrap().push(request);
        if refused {
            return RequestOutcome::error("invalid_params", "invalid kernel.read");
        }
        while is_shown && self.0.holds_shown.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let compared = || json!({"state": {"kind": "available"}}).to_string();
        let answer = match is_shown {
            true => (self.0.shown.lock().unwrap().clone()).unwrap_or_else(compared),
            false => self.0.answer.lock().unwrap().clone(),
        };
        let Ok(mut body) = ctx.reserve_output(answer.len()).await else {
            return RequestOutcome::error("internal_error", "no output buffer");
        };
        body.extend_from_slice(answer.as_bytes())
            .expect("the buffer holds the answer");
        RequestOutcome::Response {
            body,
            binary: false,
        }
    }

    async fn route_gone(&self, route: RouteHandle) {
        if self.0.admitted.lock().unwrap().contains(&route) {
            self.0.ended.lock().unwrap().push(route);
        }
    }

    async fn health(&self) -> HealthReport {
        HealthReport::ok()
    }

    async fn shutdown(&self) {}
}

/// A host of the test's own in the daemon's place, run in this process on a runtime of its own: it records each
/// route's open, can change the file system before it answers one, can refuse it, and answers every request as
/// its script says. It shows what the gateway sends across the admission boundary and what it does with each
/// answer the daemon can give there.
struct ScriptedHost {
    script: Arc<Script>,
    connection_file: PathBuf,
    scratch: tempfile::TempDir,
    stop: CancellationToken,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl ScriptedHost {
    fn start() -> Self {
        Self::of_wire(Some(host_runtime::wire_digest()))
    }

    fn of_wire(word: Option<&str>) -> Self {
        let wire_digest = word.map(str::to_owned);
        let scratch = tempfile::tempdir().expect("scratch directory");
        let data_dir = scratch.path().join("host");
        let connection_file = host_runtime::runtime_dir_path(Some(data_dir.as_path()))
            .expect("runtime directory")
            .join(host_runtime::CONNECTION_FILE_NAME);
        let script = Arc::new(Script::default());
        let stop = CancellationToken::new();
        let (handler, stopped) = (Scripted(Arc::clone(&script)), stop.clone());
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("host runtime");
            let config = HostConfig {
                data_dir: Some(data_dir),
                wire_digest,
                ..HostConfig::default()
            };
            let _ = runtime.block_on(host_runtime::run(handler, config, stopped));
        });
        let deadline = Instant::now() + Duration::from_secs(20);
        while !(connection_file.exists() && script.active.load(Ordering::SeqCst)) {
            assert!(Instant::now() < deadline, "the scripted host never served");
            std::thread::sleep(Duration::from_millis(20));
        }
        Self {
            script,
            connection_file,
            scratch,
            stop,
            thread: Some(thread),
        }
    }

    /// A gateway configuration on this host, with no home directory and its probe at an absent path.
    fn config(&self) -> GatewayConfig {
        GatewayConfig::new(&self.connection_file)
            .with_home(None)
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }

    /// The opens the host has been asked for.
    fn opens(&self) -> Vec<(RouteTarget, RouteIdentity)> {
        self.script.opens.lock().unwrap().clone()
    }

    /// Sets the answer every later request gets: a JSON value, or text sent as it stands.
    fn answer(&self, answer: impl ToString) {
        *self.script.answer.lock().unwrap() = answer.to_string();
    }

    /// Waits until `count` admitted routes have ended.
    async fn await_ended(&self, count: usize) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.script.ended.lock().unwrap().len() < count {
            assert!(Instant::now() < deadline, "the route never ended");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert_eq!(self.script.ended.lock().unwrap().len(), count);
    }
}

impl Drop for ScriptedHost {
    fn drop(&mut self) {
        self.stop.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

macro_rules! reached {
    ($host:expr, $call:expr) => {{
        let seen = $host.opens().len();
        let answer = $call;
        assert_eq!(
            $host.opens().len(),
            seen + 1,
            "one open reached the scripted host"
        );
        answer
    }};
}

/// The answers and the log of a gateway that serves `requests` on `host`.
async fn serve_all(gateway: &mut Gateway, requests: &[Request]) -> (Vec<Value>, Vec<Value>) {
    let mut input = Vec::new();
    for request in requests {
        serde_json::to_writer(&mut input, request).unwrap();
        input.push(b'\n');
    }
    let (mut answers, mut log) = (Vec::new(), Vec::new());
    let ended = serve(gateway, input.as_slice(), &mut answers, &mut log).await;
    assert_eq!(ended.unwrap(), Served::Ended);
    (scripted::json_lines(answers), scripted::json_lines(log))
}

fn named_another_build(log: &[Value]) -> usize {
    log.iter()
        .filter(|line| line["event"] == "another_build")
        .count()
}

#[tokio::test]
async fn bind_at_a_daemon_with_another_wire_word_or_none_asks_for_no_route_and_the_log_says_so_once()
 {
    let another = "0".repeat(64);
    for word in [Some(another.as_str()), Some("no digest"), None] {
        let host = ScriptedHost::of_wire(word);
        let mut gateway = Gateway::new(host.config());
        let bind = |id: &str| Request::Bind(bind_request(id, &[1], "ws-alpha", "p-1"));
        let (answers, log) = serve_all(&mut gateway, &[bind("b-1"), bind("b-2")]).await;
        for answer in &answers {
            assert_eq!(
                answer["refusal"], "daemon_unreachable",
                "{word:?}: {answer}"
            );
        }
        assert_eq!(answers.len(), 2);
        assert!(host.opens().is_empty(), "{word:?}: a route was asked for");
        assert_eq!(log[0]["cause"], "another_build", "{word:?}");
        assert_eq!(named_another_build(&log), 1, "{word:?}: {log:?}");
        let seeded = seed(
            &host.config(),
            &bind_request("b-3", &[1], "ws-alpha", "p-1"),
            &put("m", "never sent"),
        )
        .await;
        assert_eq!(seeded, Err(SeedError::Rejected(ANOTHER_BUILD.to_owned())));
        assert!(
            host.opens().is_empty(),
            "{word:?}: a seed asked for a route"
        );
    }
}

/// A Bind whose question for the daemon's word gets no usable answer asks for no route, as one that reads another
/// word. The host here serves a first gateway's open, and then refuses `host.status` alone.
#[tokio::test]
async fn bind_whose_question_for_the_wire_word_is_refused_asks_for_no_route() {
    let host = ScriptedHost::start();
    // The control: the host answers the question, and the open behind it is seen.
    let mut bound = Gateway::new(host.config());
    handle_of(
        &bound
            .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
            .await,
    );
    assert_eq!(host.opens().len(), 1);

    let published = host_runtime::read_connection_file(&host.connection_file).expect("publication");
    host_runtime::refuse_host_status_for_test(published.daemon_id);
    let mut gateway = Gateway::new(host.config());
    let bind = Request::Bind(bind_request("b-2", &[1], "ws-alpha", "p-1"));
    let (answers, log) = serve_all(&mut gateway, &[bind]).await;
    assert_eq!(answers[0]["refusal"], "daemon_unreachable", "{answers:?}");
    assert_eq!(log[0]["cause"], "route_not_opened", "{log:?}");
    assert_eq!(named_another_build(&log), 0, "{log:?}");
    assert_eq!(host.opens().len(), 1, "a route was asked for");
    bound.close().await;
}

#[tokio::test]
async fn a_page_request_the_daemon_does_not_take_answers_unavailable_and_is_logged_once() {
    let host = ScriptedHost::start();
    let mut gateway = Gateway::new(host.config());
    let bind = bind_request("b-1", &[1], "ws-alpha", "p-1");
    let handle = handle_of(&gateway.bind(&bind).await);
    let find = |handle: &str, id: &str| {
        Request::Find(FindRequest {
            request_id: id.to_owned(),
            handle: handle.to_owned(),
            query: "harbor lantern".to_owned(),
            sources: vec!["memory".to_owned()],
            limit: 5,
            deadline_ms: 5_000,
            candidates: None,
        })
    };
    // A store that gives no page is no other build.
    host.answer(json!({"state": {"kind": "unavailable", "reason": "store_busy"}}));
    let (answers, log) = serve_all(&mut gateway, &[find(&handle, "f-1")]).await;
    assert_eq!(answers[0]["sources"][0]["outcome"], "unavailable");
    assert_eq!(named_another_build(&log), 0, "{log:?}");

    // Nor is one that refuses `top` alone and answers the page asked for without it.
    *host.script.refuses.lock().unwrap() = Some(|request| request.get("top").is_some());
    host.answer(scripted::page(Vec::new(), false).expect("a page"));
    let (answers, log) = serve_all(&mut gateway, &[find(&handle, "f-1")]).await;
    assert_eq!(answers[0]["sources"][0]["outcome"], "complete");
    assert_eq!(named_another_build(&log), 0, "{log:?}");
    host.answer(json!({"state": {"kind": "unavailable", "reason": "store_busy"}}));
    let (_, log) = serve_all(&mut gateway, &[find(&handle, "f-1")]).await;
    assert_eq!(
        named_another_build(&log),
        1,
        "no page behind a refusal: {log:?}"
    );
    gateway.close().await;

    let mut gateway = Gateway::new(host.config());
    let handle = handle_of(&gateway.bind(&bind).await);
    host.script.requests.lock().unwrap().clear();
    *host.script.refuses.lock().unwrap() = Some(|_| true);
    let (answers, log) =
        serve_all(&mut gateway, &[find(&handle, "f-2"), find(&handle, "f-3")]).await;
    for answer in &answers {
        assert_eq!(answer["sources"][0]["outcome"], "unavailable", "{answer}");
    }
    let asked: Vec<bool> = (host.script.requests.lock().unwrap().iter())
        .map(|request| request.get("top").is_some())
        .collect();
    assert_eq!(
        asked,
        [true, false, true, false],
        "with `top`, then without"
    );
    assert_eq!(named_another_build(&log), 1, "{log:?}");
    assert_eq!(log[1]["event"], "another_build", "behind its Find's line");
    gateway.close().await;
}

/// The tool mode's log names a daemon of another build once and as a plain gateway's does: behind the launch's line
/// where the launch meets it, else behind the line of the first call whose page the daemon does not take.
#[tokio::test]
async fn a_tool_servers_log_names_a_daemon_of_another_build_once() {
    let another = "0".repeat(64);
    let bind = Request::Bind(bind_request("b-1", &[1], "ws-alpha", "p-1"));
    let bind = serde_json::to_value(bind).unwrap()["bind"].to_string();
    let launch = ToolLaunch::new(bind, 5_000).expect("a deadline in its range");
    let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "memory_find",
        "arguments": {"query": "harbor lantern", "sources": ["memory"], "limit": 5}}});
    let at_a_call = "answered answered another_build answered input_ended";
    for (word, ended, events) in [
        (another.as_str(), None, "answered another_build"),
        (host_runtime::wire_digest(), Some(Served::Ended), at_a_call),
    ] {
        let host = ScriptedHost::of_wire(Some(word));
        *host.script.refuses.lock().unwrap() =
            Some(|request| request["method"] != "kernel.project.show");
        let mut gateway = Gateway::new(host.config());
        let arrivals = [1, 2].map(|_| {
            let (line, at) = (Some(call.to_string().into_bytes()), Instant::now());
            Ok(Arrival { line, at })
        });
        let mut log = Vec::new();
        let served = serve_tools(&mut gateway, &launch, arrivals, std::io::sink(), &mut log).await;
        gateway.close().await;
        assert_eq!(served.unwrap(), ended);
        let log = scripted::json_lines(log);
        let named: Vec<&str> = log
            .iter()
            .filter_map(|line| line["event"].as_str())
            .collect();
        assert_eq!(named.join(" "), events, "{log:?}");
        let event = log.iter().find(|line| line["event"] == "another_build");
        assert_eq!(event.unwrap()["message"], ANOTHER_BUILD);
    }
}

/// A fresh commit's answer at sequence 7, as the daemon shapes it, whose tokens name `objects`.
fn fresh_commit(objects: &[&str]) -> Value {
    let tokens: Vec<Value> = objects
        .iter()
        .map(|object_id| json!({"object_id": object_id, "known_as_of": 7}))
        .collect();
    json!({
        "state": {"kind": "available"},
        "receipt": {"commit_seq": 7, "replayed": false},
        "known_as_of": 7,
        "tokens": tokens,
        "merged": [],
    })
}

/// ID3: a workspace id, a principal and a host session are each compared by their bytes, under version 1 and under
/// version 2. For each pair of `ALIKE`, at the opening of the route each name has a session of its own, and a name sent
/// again has its session again. The root is the workspace's, whatever the other two. Rejects a gateway that composes,
/// trims or folds one of the three names in the session it derives.
#[tokio::test]
async fn names_that_read_alike_open_two_sessions() {
    let host = ScriptedHost::start();
    type Member = fn(&mut BindRequest) -> &mut String;
    let members: [(&str, Member); 3] = [
        ("workspace", |bind| &mut bind.workspace),
        ("principal", |bind| &mut bind.principal),
        ("host_session", |bind| &mut bind.host_session),
    ];
    for (version, (what, member)) in [1, 2].into_iter().flat_map(|v| members.map(|of| (v, of))) {
        for (_, first, second) in support::gateway_process::ALIKE {
            let mut sessions = Vec::new();
            for name in [first, second, first] {
                let mut request = bind_request("b-1", &[version], "ws-alpha", "p-1");
                *member(&mut request) = name.to_owned();
                let mut gateway = Gateway::new(host.config());
                handle_of(&gateway.bind(&request).await);
                gateway.close().await;
                let (_, identity) = host.opens().pop().expect("an open");
                let root = unmapped_root(&request.workspace);
                assert_eq!(identity.project_root.as_os_str(), root.as_os_str());
                sessions.push(identity.session);
            }
            assert_ne!(
                sessions[0], sessions[1],
                "{what}, {version}: {first:?}, {second:?}"
            );
            assert_eq!(sessions[0], sessions[2], "{what}, {version}: {first:?}");
        }
    }
}

/// K9, I6, ID3, CF3: what a route of the gateway carries across the daemon's admission boundary, as a scripted
/// host reads it: the module `context` as a tool provider, the harness `cli`, the workspace's root in its own
/// bytes, the session of the request's workspace, principal and host session, and no other claim. A seed opens
/// the same route, and its commit is the memory tool's on that root and session. Its answer is judged as given:
/// `unavailable`, and a fresh commit whose tokens do not name the statement's memory, leave the outcome unknown,
/// and a fresh commit that names it returns the memory the commit sent.
#[tokio::test]
async fn a_route_carries_the_cli_harness_and_the_requests_identity() {
    let host = ScriptedHost::start();
    let config = host.config();
    let request = bind_request("b-1", &[1], "ws-alpha", "p-1");
    let carried = (
        RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        },
        route_identity(Path::new(ALPHA_ROOT), "cli", ALPHA_SESSION),
    );
    let mut gateway = Gateway::new(config.clone());
    handle_of(&gateway.bind(&request).await);
    let opens = host.opens();
    assert_eq!(opens.len(), 1);
    assert_eq!(opens[0].1.harness, "cli");
    assert_eq!(opens[0].1.session, ALPHA_SESSION);
    // `Path` equality skips a `.` component, so the root is compared by its bytes as well.
    assert_eq!(opens[0].1.project_root.as_os_str(), ALPHA_ROOT);
    assert!(opens[0] == carried, "the route carries no other claim");
    gateway.close().await;

    let unknown = |word: &str| Err(SeedError::Unknown(word.to_owned()));
    let statement = SeedStatement::Put {
        name: "m",
        memory: SeedMemory::tool("PROJECT_RULES", "sent to a scripted host"),
        writer: "agent:seeder",
    };
    host.answer(json!({"state": {"kind": "unavailable", "reason": "store_busy"}}));
    let unavailable = reached!(host, seed(&config, &request, &statement).await);
    assert_eq!(unavailable, unknown("unavailable: store_busy"));
    let opens = host.opens();
    assert_eq!(opens[1].1.project_root.as_os_str(), ALPHA_ROOT);
    assert!(
        opens[1] == carried,
        "a seed's route carries what Bind's does"
    );
    let sent = host.script.requests.lock().unwrap().clone();
    // Behind each of the two opens, Bind's and the seed's, goes the read that asks where the daemon resolved the root.
    let shown = |sent: &Value| {
        (sent["method"] == "kernel.project.show") && sent["project_root"] == ALPHA_ROOT
    };
    assert!(shown(&sent[0]) && shown(&sent[1]), "{sent:?}");
    assert_eq!(sent.len(), 3);
    let object_id = sent[2]["operations"][0]["spec"]["object_id"]
        .as_str()
        .expect("the commit names its memory")
        .to_owned();
    // The ids and the key are digests of the root and the statement; every other member is fixed.
    let mut commit = sent[2].clone();
    for derived in ["operation_key", "request_digest"] {
        assert!(commit["intent"][derived].is_string(), "{derived}");
        commit["intent"][derived] = Value::Null;
    }
    assert!(commit["operations"][0]["spec"]["decision_id"].is_string());
    commit["operations"][0]["spec"]["decision_id"] = Value::Null;
    assert_eq!(
        commit,
        json!({
            "method": "kernel.commit",
            "session_id": ALPHA_SESSION,
            "project_root": ALPHA_ROOT,
            "intent": {
                "producer": "plugin",
                "operation_key": null,
                "request_digest": null,
                "actor": "agent:seeder",
                "cause": "portable_seed",
            },
            "tokens": [],
            "operations": [{"op": "insert_decision", "spec": {
                "decision_id": null,
                "object_id": object_id,
                "domain_id": "memory",
                "decision_kind": "PROJECT_RULES",
                "payload": {"summary": "sent to a scripted host", "rationale": ""},
                "source_id": "eidnara_memory",
                "source_revision": 1,
            }}],
            "source_kind": "assistant",
        })
    );

    host.answer(fresh_commit(&["mem_of_another_statement"]));
    let other = reached!(host, seed(&config, &request, &statement).await);
    assert_eq!(other, unknown("unrecognized_answer"));
    host.answer(fresh_commit(&[object_id.as_str()]));
    let written = reached!(host, seed(&config, &request, &statement).await)
        .expect("a fresh commit that names the statement's memory is a write");
    assert_eq!(written.object_id, object_id);
    assert_eq!(written.revision, 1);
    // A correct's fresh answer names its predecessor too; that alone does not show the successor written.
    let correct = SeedStatement::Correct {
        predecessor: &written,
        memory: SeedMemory::tool("DECISION", "corrected"),
        writer: "agent:seeder",
    };
    let predecessor_alone = reached!(host, seed(&config, &request, &correct).await);
    assert_eq!(predecessor_alone, unknown("unrecognized_answer"));
    // An answer that is no JSON came behind the request's dispatch, so the commit may have been made.
    host.answer("no JSON");
    let unparsed = reached!(host, seed(&config, &request, &statement).await);
    assert_eq!(unparsed, unknown("unparsed_answer"));
}

/// K9: a route the daemon refuses to open, behind a connection it admitted, refuses Bind and a seed with
/// `daemon_unreachable`: no handle, no request, and the gateway stays open to another Bind. And the identity is
/// derived again behind an admitted route, not before it: a host that changes the file system while it holds the
/// open and then admits it sees that route end, and Bind answers what the second derivation found.
#[tokio::test]
async fn a_refused_open_and_a_change_behind_an_admitted_one_refuse_bind() {
    let host = ScriptedHost::start();
    let config = host.config();
    let request = bind_request("b-1", &[1], "ws-alpha", "p-1");
    host.script.refuse.store(true, Ordering::SeqCst);
    let mut gateway = Gateway::new(config.clone());
    // The gateway's log tells this Bind from one that found no daemon.
    let line = serde_json::to_vec(&Request::Bind(request.clone())).unwrap();
    let (mut answers, mut log) = (Vec::new(), Vec::new());
    let served = serve(&mut gateway, line.as_slice(), &mut answers, &mut log);
    assert_eq!(reached!(host, served.await).unwrap(), Served::Ended);
    let refusal = "{\"request_id\":\"b-1\",\"refusal\":\"daemon_unreachable\"}\n";
    assert_eq!(String::from_utf8(answers).unwrap(), refusal);
    let first = log.split(|&byte| byte == b'\n').next().unwrap();
    let note: Value = serde_json::from_slice(first).unwrap();
    assert_eq!(note["outcome"], "daemon_unreachable", "{note}");
    assert_eq!(note["cause"], "route_not_opened", "{note}");
    let never_sent = put("m", "never sent");
    let seeded = reached!(host, seed(&config, &request, &never_sent).await);
    assert_eq!(seeded, Err(SeedError::Refused(Refusal::DaemonUnreachable)));
    assert!(host.script.requests.lock().unwrap().is_empty());
    host.script.refuse.store(false, Ordering::SeqCst);
    let rebound = reached!(host, gateway.bind(&request).await);
    gateway
        .binding(&handle_of(&rebound))
        .expect("a refused open leaves the gateway open to another Bind");
    gateway.close().await;
    host.await_ended(1).await;

    let scratch = std::fs::canonicalize(host.scratch.path()).unwrap();
    let (first, second) = (scratch.join("first"), scratch.join("second"));
    std::fs::create_dir_all(first.join(".git")).unwrap();
    std::fs::create_dir_all(second.join(".git")).unwrap();
    let link = scratch.join("project");
    std::os::unix::fs::symlink(&first, &link).unwrap();
    let probe = scratch.join("appears");
    let swap = {
        let link = link.clone();
        move || {
            std::fs::remove_file(&link).unwrap();
            std::os::unix::fs::symlink(&second, &link).unwrap();
        }
    };
    let appear = {
        let probe = probe.clone();
        move || std::fs::create_dir(&probe).unwrap()
    };
    let cases: [(Box<dyn Fn() + Send>, _, _, _); 2] = [
        (
            Box::new(swap),
            mapped("b-1", "ws-alpha", &link),
            first.as_path(),
            Refusal::DirectoryUnresolved,
        ),
        (
            Box::new(appear),
            request.clone(),
            Path::new(ALPHA_ROOT),
            Refusal::ReservedPathPresent,
        ),
    ];
    let config = config.with_reserved_probe(&probe);
    for (ended, (step, request, admitted_root, refusal)) in (2..).zip(cases) {
        *host.script.before_answer.lock().unwrap() = Some(step);
        let mut gateway = Gateway::new(config.clone());
        let answer = reached!(host, gateway.bind(&request).await);
        *host.script.before_answer.lock().unwrap() = None;
        assert_eq!(refusal_of(&answer), refusal);
        let opens = host.opens();
        let (_, admitted) = opens.last().unwrap();
        assert_eq!(
            admitted.project_root.as_os_str(),
            admitted_root.as_os_str(),
            "the host admitted the route of the first derivation"
        );
        host.await_ended(ended).await;
        let unknown_version = BindRequest {
            versions: vec![7],
            ..request
        };
        assert_eq!(
            refusal_of(&gateway.bind(&unknown_version).await),
            Refusal::UnsupportedVersion,
            "the refused gateway holds no binding"
        );
    }
}
