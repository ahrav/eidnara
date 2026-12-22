//! What an ended portable gateway leaves in the daemon.
//!
//! Gateways of the real `eidnara-host gateway` bind the fixture daemon and end: at the end of their input behind a
//! Bind, a Find and a Read, and by a kill at instants swept over a Bind, over a Find and over the close of the input,
//! alone and four at once. Behind each end the daemon gives the connection back. Behind them all it holds the
//! descriptors it held and no more threads or mappings, every file of its state root has the bytes it had, and it
//! binds four gateways beside the test's own connection. A second test holds the daemon's log to the same length
//! behind few Binds and behind many while it refuses the user's configuration file.
//!
//! The daemon is the fixture's, since the shipped daemon starts on x86-64 with glibc alone; its host runtime, its
//! context module and its stores are the product's. The fixture writes its log to a pipe; the shipped daemon's
//! launcher opens `<data root>/.eidnara-coordination/eidnara.log` for appending, and nothing shortens that file.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, route_identity, sha256_hex};
use host_runtime::{Client, RouteTarget, TargetKind};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, Launch, request_json, wait_for_store};
use support::gateway_process::{GatewayProcess, find, handle_of, read};

/// The workspace whose memory the Finds and Reads of this file read.
const WORKSPACE: &str = "ws-ended";

/// How long the daemon has to give an ended gateway's connection back. On the host of the measurement it took at
/// most 11 ms behind 700 kills.
const RELEASE: Duration = Duration::from_secs(10);

/// A fixture daemon whose stores are open, and a client of the test's own.
struct Daemon {
    fixture: FixtureProcess,
    client: Client,
    _scratch: tempfile::TempDir,
    _state: tempfile::TempDir,
}

impl Daemon {
    /// A fixture daemon whose user configuration tier holds `user` as its file, or no file.
    async fn start(user: Option<&str>) -> Self {
        let state = tempfile::tempdir().expect("state root");
        let scratch = tempfile::tempdir().expect("scratch directory");
        let tier = scratch.path().join("config-home/eidnara");
        std::fs::create_dir_all(&tier).expect("user tier");
        if let Some(user) = user {
            std::fs::write(tier.join("eidnara.jsonc"), user).expect("the user's file");
        }
        let fixture = Launch::at(state.path().to_path_buf())
            .config_home(&scratch.path().join("config-home"))
            .start();
        let client = fixture.client().await;
        let route = fixture
            .open_route(&client, "context", TargetKind::ToolProvider, "readiness")
            .await;
        wait_for_store(&client, route, "readiness").await;
        client.close_route(route).await.expect("route closes");
        Self {
            fixture,
            client,
            _scratch: scratch,
            _state: state,
        }
    }

    /// Commits `count` memories of [`WORKSPACE`], 200 a commit, as a plugin's memory tool writes them. Each holds
    /// both terms of the query the Finds of this file send, and the first one's object id is `ended-0`.
    async fn fill(&self, count: usize) {
        let root = unmapped_root(WORKSPACE);
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let route = self
            .client
            .open_route(target, route_identity(&root, "opencode", "filler"))
            .await
            .expect("route opens");
        for batch in 0..count.div_ceil(200) {
            let operations: Vec<Value> = (batch * 200..count.min((batch + 1) * 200))
                .map(|index| {
                    json!({"op": "insert_decision", "spec": {
                        "decision_id": format!("dec-ended-{index}"),
                        "object_id": format!("ended-{index}"),
                        "domain_id": "memory",
                        "decision_kind": "DECISION",
                        "payload": {"summary": format!("the lantern {index} rests under the stair"), "rationale": ""},
                        "source_id": "eidnara_memory",
                        "source_revision": 1,
                    }})
                })
                .collect();
            let digest = sha256_hex(serde_json::to_string(&operations).unwrap().as_bytes());
            let mut request = commit_request(
                &root,
                "filler",
                &format!("fill-{batch}"),
                operations,
                vec![],
            );
            request["intent"]["actor"] = json!("agent:opencode");
            request["intent"]["request_digest"] = json!(digest);
            let answer = request_json(&self.client, route, request).await;
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
        }
        self.client.close_route(route).await.expect("route closes");
    }

    /// The connections the daemon holds, as `host.status` counts them: those it activated less those it reclaimed.
    async fn live_connections(&self) -> u64 {
        let status = self.client.host_status().await.expect("host.status");
        let count = |member: &str| {
            status.shared_memory[member]["completed"]
                .as_u64()
                .expect("host.status counts connections")
        };
        count("activation") - count("reclamation")
    }

    /// Waits until the daemon holds at most `held` connections, and fails with `end` where it holds more after
    /// [`RELEASE`].
    async fn await_release(&self, held: u64, end: &str) {
        let deadline = Instant::now() + RELEASE;
        loop {
            let live = self.live_connections().await;
            if live <= held {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "the daemon holds {live} connections {RELEASE:?} behind {end}"
            );
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    }

    fn counts(&self) -> Counts {
        let process = PathBuf::from(format!("/proc/{}", self.fixture.pid()));
        let status = std::fs::read_to_string(process.join("status")).expect("the daemon's status");
        let threads = status
            .lines()
            .find_map(|line| line.strip_prefix("Threads:"))
            .and_then(|count| count.trim().parse().ok())
            .expect("the daemon's thread count");
        Counts {
            descriptors: std::fs::read_dir(process.join("fd"))
                .expect("the daemon's descriptors")
                .count(),
            threads,
            mappings: std::fs::read_to_string(process.join("maps"))
                .expect("the daemon's mappings")
                .lines()
                .count(),
        }
    }

    /// The SHA-256 of each regular file under the state root.
    fn files(&self) -> BTreeMap<PathBuf, String> {
        let mut files = BTreeMap::new();
        digest_files(self.fixture.root(), self.fixture.root(), &mut files);
        files
    }
}

/// What the daemon's process holds at one instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Counts {
    descriptors: usize,
    threads: usize,
    mappings: usize,
}

fn digest_files(root: &Path, directory: &Path, files: &mut BTreeMap<PathBuf, String>) {
    for entry in std::fs::read_dir(directory).expect("a directory of the state root") {
        let entry = entry.expect("an entry of the state root");
        let kind = entry.file_type().expect("the entry's type");
        if kind.is_dir() {
            digest_files(root, &entry.path(), files);
        } else if kind.is_file() {
            let bytes = std::fs::read(entry.path()).expect("a file of the state root");
            let name = entry
                .path()
                .strip_prefix(root)
                .expect("under the root")
                .to_path_buf();
            files.insert(name, sha256_hex(&bytes));
        }
    }
}

/// A Bind of `workspace` for the principal and the host session `session`.
fn bind(workspace: &str, session: &str) -> Value {
    json!({"bind": {"request_id": "b", "versions": [1], "workspace": workspace, "principal": session,
        "host_session": session, "sources": ["memory"], "operations": ["find", "read"]}})
}

/// A gateway process bound to `workspace`, its handle, and how long its start and its Bind took together.
fn bound(root: &Path, workspace: &str, session: &str) -> (GatewayProcess, String, Duration) {
    let started = Instant::now();
    let mut process = GatewayProcess::start(root, &[]);
    let handle = handle_of(&process.exchange(&bind(workspace, session)), "b");
    (process, handle, started.elapsed())
}

/// A Find that every memory of [`WORKSPACE`] matches in both terms, so its scan settles on its first page.
fn find_all(handle: &str) -> Value {
    find("f", handle, "lantern stair")
}

/// Where a kill meets a gateway.
#[derive(Debug, Clone, Copy)]
enum At {
    /// Behind the Bind's line, written as the process starts: its start, its connect and its route's open.
    Bind,
    /// Behind a Find's line of a bound gateway.
    Find,
    /// Behind the close of a bound gateway's input, while it closes its route and its connection.
    Close,
}

/// Starts a gateway, brings it to `at`, and kills it `pause` later.
fn killed(root: &Path, at: At, session: &str, pause: Duration) {
    let process = match at {
        At::Bind => {
            let mut process = GatewayProcess::start(root, &[]);
            process.send(bind(WORKSPACE, session).to_string().as_bytes());
            process
        }
        At::Find => {
            let (mut process, handle, _) = bound(root, WORKSPACE, session);
            process.send(find_all(&handle).to_string().as_bytes());
            process
        }
        At::Close => {
            let (mut process, handle, _) = bound(root, WORKSPACE, session);
            let _ = process.exchange(&find_all(&handle));
            process.close_input();
            process
        }
    };
    std::thread::sleep(pause);
    // The drop kills a process that still runs and reaps it.
    drop(process);
}

/// One life that ends at the end of its input, behind a Bind, a Find and a Read: of [`WORKSPACE`], or of a workspace
/// of its own, which holds no memory.
fn clean_life(root: &Path, life: usize) {
    let own = format!("ws-once-{life}");
    let (workspace, outcome) = if life.is_multiple_of(2) {
        (WORKSPACE, "content")
    } else {
        (own.as_str(), "missing")
    };
    let (mut process, handle, _) = bound(root, workspace, &format!("clean-{life}"));
    let found = process.exchange(&find_all(&handle));
    assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
    let content = process.exchange(&read("r", &handle, "ended-0", 1));
    assert_eq!(content["outcome"], outcome, "{content}");
    let (status, left, _) = process.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
}

/// A wrong daemon this test rejects: one that keeps a connection, a descriptor, a thread or a mapping of a gateway
/// that ended, at any of the swept instants, and one that writes to a file of its state root for a Bind, a Find, a
/// Read or a connection's end.
#[tokio::test]
async fn an_ended_gateway_leaves_the_daemon_as_it_stood() {
    let daemon = Daemon::start(None).await;
    daemon.fill(2_000).await;
    let root = daemon.fixture.root().to_path_buf();
    // Ten lives bring the daemon to its working state and time a Bind and a Find on this host.
    let (mut bind_took, mut find_took) = (Duration::ZERO, Duration::ZERO);
    for life in 0..10 {
        daemon.await_release(1, "a clean end").await;
        let (mut process, handle, took) = bound(&root, WORKSPACE, &format!("warm-{life}"));
        bind_took = bind_took.max(took);
        let started = Instant::now();
        let found = process.exchange(&find_all(&handle));
        find_took = find_took.max(started.elapsed());
        assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
        assert_eq!(process.finish().0, 0);
    }
    daemon.await_release(1, "a clean end").await;
    let (counts, files) = (daemon.counts(), daemon.files());

    for life in 0..40 {
        clean_life(&root, life);
        daemon.await_release(1, "a clean end").await;
    }
    let sweeps = [
        (At::Bind, bind_took * 5 / 4, 120u32),
        (At::Find, find_took * 3 / 2, 60),
        (At::Close, Duration::from_millis(4), 60),
    ];
    for (at, span, steps) in sweeps {
        for step in 0..steps {
            let pause = span * step / steps;
            killed(&root, at, &format!("{at:?}-{step}"), pause);
            let end = format!("a kill {pause:?} into {at:?}");
            daemon.await_release(1, &end).await;
        }
    }
    // Four gateways at once, which with the test's own connection is the daemon's bound, killed together.
    for round in 0..15u32 {
        let mut lives = Vec::new();
        for slot in 0..4 {
            let mut process = GatewayProcess::start(&root, &[]);
            let session = format!("four-{round}-{slot}");
            process.send(bind(WORKSPACE, &session).to_string().as_bytes());
            lives.push(process);
        }
        std::thread::sleep(bind_took * 2 * round / 15);
        drop(lives);
        daemon.await_release(1, "four kills at once").await;
    }

    // Behind them all the daemon has its bound's four connections to give: four gateways bind and read.
    let mut last = Vec::new();
    for slot in 0..4 {
        let (mut process, handle, _) = bound(&root, WORKSPACE, &format!("last-{slot}"));
        let content = process.exchange(&read("r", &handle, "ended-0", 1));
        assert_eq!(content["outcome"], "content", "{content}");
        last.push(process);
    }
    assert_eq!(daemon.live_connections().await, 5);
    for process in last {
        assert_eq!(process.finish().0, 0);
    }
    daemon
        .await_release(1, "the last four gateways' ends")
        .await;

    // The daemon closes a connection's descriptors some milliseconds behind its count of the connection's end, and
    // its runtime ends an idle thread of its blocking pool after ten seconds: the counts are read behind both.
    tokio::time::sleep(Duration::from_secs(11)).await;
    let after = daemon.counts();
    assert_eq!(after.descriptors, counts.descriptors, "descriptors");
    // A thread of the blocking pool that a sampler of the daemon's own took at this instant is no thread of a
    // gateway's: one that stayed for each of the 344 ends would show as hundreds.
    assert!(
        after.threads <= counts.threads + 2 && after.mappings <= counts.mappings + 4,
        "the daemon held {counts:?} and holds {after:?}"
    );
    assert_eq!(daemon.live_connections().await, 1);
    let now = daemon.files();
    let changed: Vec<&PathBuf> = now
        .iter()
        .filter(|(file, digest)| files.get(*file) != Some(digest))
        .map(|(file, _)| file)
        .chain(files.keys().filter(|file| !now.contains_key(*file)))
        .collect();
    assert!(
        changed.is_empty(),
        "files of the state root changed: {changed:?}"
    );
}

/// The lines and bytes of the daemon's log behind `binds` gateways that each bind a workspace and a session of
/// their own and end at the end of their input, with `user` as the user's configuration file, or with none.
async fn log_behind(user: Option<&str>, binds: usize) -> (usize, usize) {
    let daemon = Daemon::start(user).await;
    for life in 0..binds {
        daemon.await_release(1, "a clean end").await;
        let workspace = format!("ws-log-{life}");
        let (process, _, _) = bound(daemon.fixture.root(), &workspace, &format!("log-{life}"));
        assert_eq!(process.finish().0, 0);
    }
    daemon.await_release(1, "a clean end").await;
    let Daemon {
        fixture, client, ..
    } = daemon;
    client.close().await.expect("client closes");
    let log = fixture.shutdown().stderr;
    (log.lines().count(), log.len())
}

/// The daemon reports a configuration file it refuses, and its log is no longer for more Binds: a hundred further
/// gateways that bind and end add no line. The test counts lines and bytes and reads no word of a warning: the
/// report shows as a log longer than the one of a daemon with no file to refuse. A wrong daemon this test rejects:
/// one that writes the refusal again at every route's open, so that its log, which the shipped daemon appends to a
/// file that nothing shortens, grows with the count of bindings ever made; and one that reports no refusal.
#[tokio::test]
async fn a_refused_configuration_file_is_logged_no_more_often_for_more_binds() {
    // A file that is no JSONC document: its member's name has no quotes.
    let refused = Some("{ memory: 1 }");
    let none = log_behind(None, 20).await;
    let few = log_behind(refused, 20).await;
    let many = log_behind(refused, 120).await;
    assert!(
        few.0 > none.0,
        "the daemon reports the refused file: {} lines with it and {} without",
        few.0,
        none.0
    );
    assert_eq!(
        many.0,
        few.0,
        "100 further Binds added {} lines and {} bytes to the daemon's log",
        many.0.abs_diff(few.0),
        many.1.abs_diff(few.1)
    );
}

/// Stops the process `pid`, which stays the test's child and is killed and reaped by its handle's drop.
fn stop(pid: u32) {
    let status = std::process::Command::new("kill")
        .args(["-STOP", &pid.to_string()])
        .status()
        .expect("kill runs");
    assert!(status.success(), "kill -STOP {pid}");
}

/// How many of four gateways started together bind: the connections the daemon has to give beside the test's own.
async fn bind_four(daemon: &Daemon, tag: &str) -> usize {
    let mut gateways = Vec::new();
    let mut bound = 0;
    for slot in 0..4 {
        let mut process = GatewayProcess::start(daemon.fixture.root(), &[]);
        let answer = process.exchange(&bind(WORKSPACE, &format!("{tag}-{slot}")));
        bound += usize::from(answer.get("handle").is_some());
        gateways.push(process);
    }
    for process in gateways {
        assert_eq!(process.finish().0, 0);
    }
    daemon.await_release(1, "four clean ends").await;
    bound
}

/// A gateway that stands still inside its connect for six seconds and is then killed costs the daemon none of its
/// connections: once it is gone, four gateways bind beside the test's own connection as before. Twelve gateways are
/// stopped at instants spread over the middle of a Bind, from 45 to 72 percent of the longest Bind timed on this
/// host, so that some stand between the daemon's grant of their rings and their activation. A wrong daemon this test
/// rejects: one that keeps charging a connection's rings to a peer that held them past its grace, also once that
/// peer has ended, so that each such peer takes one of the daemon's five connections for the daemon's life and
/// every Bind answers `daemon_busy` behind the fourth.
#[tokio::test]
async fn a_gateway_that_stalled_in_its_connect_and_ended_costs_the_daemon_no_connection() {
    let daemon = Daemon::start(None).await;
    daemon.fill(200).await;
    let root = daemon.fixture.root().to_path_buf();
    let mut bind_took = Duration::ZERO;
    for life in 0..10 {
        daemon.await_release(1, "a clean end").await;
        let (process, _, took) = bound(&root, WORKSPACE, &format!("warm-{life}"));
        bind_took = bind_took.max(took);
        assert_eq!(process.finish().0, 0);
    }
    daemon.await_release(1, "a clean end").await;
    assert_eq!(bind_four(&daemon, "before").await, 4);

    let mut stalled = Vec::new();
    for step in 0..12u32 {
        let mut process = GatewayProcess::start(&root, &[]);
        let session = format!("stalled-{step}");
        process.send(bind(WORKSPACE, &session).to_string().as_bytes());
        std::thread::sleep(bind_took * (180 + 9 * step) / 400);
        stop(process.pid());
        stalled.push(process);
    }
    // Longer than the daemon waits for a peer: its handshake's two seconds and two more for the rings' release.
    tokio::time::sleep(Duration::from_secs(6)).await;
    drop(stalled);
    daemon.await_release(1, "the stalled gateways' kills").await;

    let left = bind_four(&daemon, "behind").await;
    // A client of the internal library, as an integration's process makes one.
    let integration = match Client::connect(daemon.fixture.connection_file()).await {
        Ok(client) => {
            client.close().await.expect("client closes");
            "connects".to_owned()
        }
        Err(error) => format!("is refused with {}", error.code()),
    };
    let status = daemon.client.host_status().await.expect("host.status");
    assert_eq!(
        left,
        4,
        "behind twelve gateways that stalled in their connect and were killed, the daemon binds {left} of four \
         gateways and a further client of the internal library {integration}; its status holds {} as quarantined \
         and reads {}",
        status.shared_memory["accounting"]["quarantined"]["client_instances"],
        status.shared_memory["state"]
    );
}
