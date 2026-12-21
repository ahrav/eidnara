//! The shipped host, `eidnara-host`, a debug build started in dev mode on a data root of its own as
//! `lifecycle_cli.rs` starts it, under faults of its store's files that a library preloaded into a process cannot
//! make: the host starts its daemon with an empty environment, and the kernel's artifact store writes through raw
//! system calls. Each fault is made by `strace`, which attaches to the daemon and fails the named system call on
//! the named file, and is lifted when `strace` detaches. `strace` must be installed and allowed to attach.
//!
//! From the outside seat h27 (attack, hardening), on d92f1a905 of eid/eid-1/1370-kernel-read-ends-with-request;
//! the way of starting the host and of tracing it follows the outside seat h08's `portable_gateway_host_probe.rs`
//! (09bac78f3). The gateway is the library on the host's connection file, the same code the `gateway` subcommand
//! runs.
//!
//! What a test observes of the daemon's own work is the count of files in its artifact store. Behind each seeding
//! commit the shipped host publishes the memory's text as a source of its own (producer
//! `eidnara-daemon/harness-sources`, cause `source publication`), which writes one artifact file and further
//! commits about a second later; the fixture daemon of the other gateway tests does not.
//!
//! ```text
//! cargo test --locked -p daemon --test portable_gateway_unwritable_host -- --nocapture --test-threads 1
//! ```

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use portable_contract::{BindAnswer, BindBody, BindRequest, FindRequest, ReadRequest};
use portable_gateway::{
    Gateway, GatewayConfig, Received, SeedError, SeedMemory, SeedStatement, Written, seed,
};
use serde_json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// Runs one command of the host under `data` and answers its exit status and its record.
fn run(data: &Path, args: &[&str]) -> (i32, Value) {
    let output = Command::new(BIN)
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", data)
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
        .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
        .stdin(Stdio::null())
        .output()
        .expect("eidnara-host runs");
    let record = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    (output.status.code().unwrap_or(-1), record)
}

/// A shipped host on a data root of its own.
struct Host {
    scratch: tempfile::TempDir,
    data: PathBuf,
    running: bool,
}

impl Drop for Host {
    fn drop(&mut self) {
        if self.running {
            let _ = run(&self.data, &["stop"]);
        }
    }
}

impl Host {
    /// A started host whose daemon answers `status` as healthy.
    fn start() -> Self {
        let scratch = tempfile::tempdir().expect("scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("payload directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("payload tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("payload notices");
        std::fs::create_dir(scratch.path().join("home")).expect("home directory");
        let data = scratch.path().join("data");
        let mut host = Self {
            scratch,
            data,
            running: false,
        };
        host.started();
        host
    }

    /// Runs `start` and holds it to a running daemon.
    fn started(&mut self) {
        let payload = self.scratch.path().join("payload");
        let (status, record) = run(
            &self.data,
            &["start", "--payload-dir", payload.to_str().unwrap()],
        );
        assert_eq!(
            (status, &record["state"]),
            (0, &Value::from("running")),
            "start answered {record}"
        );
        self.running = true;
    }

    fn stop(&mut self) {
        let (status, record) = run(&self.data, &["stop"]);
        assert_eq!(status, 0, "stop answered {record}");
        self.running = false;
    }

    /// The reason word of the host's `status`.
    fn status(&self) -> String {
        let (_, record) = run(&self.data, &["status"]);
        record["reason"].as_str().unwrap_or("no record").to_owned()
    }

    fn runtime_dir(&self) -> PathBuf {
        host_runtime::runtime_dir_path(Some(&self.data)).expect("runtime directory")
    }

    /// The daemon's process id, from the host's lifecycle record.
    fn pid(&self) -> u32 {
        let record = std::fs::read(self.runtime_dir().join("host-lifecycle.json")).expect("record");
        let record: Value = serde_json::from_slice(&record).expect("the record decodes");
        u32::try_from(record["pid"].as_u64().expect("a process id")).expect("a process id")
    }

    fn config(&self) -> GatewayConfig {
        GatewayConfig::new(self.runtime_dir().join(host_runtime::CONNECTION_FILE_NAME))
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }

    /// The kernel store's directory under the data root.
    fn kernel(&self) -> PathBuf {
        self.data.join("eidnara/context/kernel")
    }

    /// How many files the daemon's artifact store holds.
    fn artifacts(&self) -> usize {
        let shards = std::fs::read_dir(self.kernel().join("artifacts/objects"));
        (shards.into_iter().flatten().flatten())
            .map(|shard| {
                std::fs::read_dir(shard.path())
                    .into_iter()
                    .flatten()
                    .count()
            })
            .sum()
    }

    /// Waits until the artifact store holds `count` files, for at most `wait`, and answers how many it holds.
    async fn artifacts_within(&self, count: usize, wait: Duration) -> usize {
        let deadline = Instant::now() + wait;
        while self.artifacts() < count && Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
        self.artifacts()
    }
}

/// A `strace` attached to the daemon, which writes one file for each thread, so no line is split.
struct Tracer {
    child: Option<Child>,
    log: PathBuf,
}

impl Tracer {
    /// Attaches to the host's daemon with `args` beside the options that follow every thread, and waits three
    /// seconds for the attach to reach each of them.
    fn attach(host: &Host, name: &str, args: &[&str]) -> Self {
        let log = host.scratch.path().join(name);
        let mut child = Command::new("strace")
            .args([
                "-f",
                "-ff",
                "-qq",
                "-y",
                "-p",
                &host.pid().to_string(),
                "-o",
            ])
            .arg(&log)
            .args(args)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("strace starts");
        std::thread::sleep(Duration::from_secs(3));
        let ended = child.try_wait().expect("strace is waited for");
        assert!(
            ended.is_none(),
            "strace did not attach to the daemon: {ended:?}"
        );
        Self {
            child: Some(child),
            log,
        }
    }

    /// Detaches, which lifts the fault, and answers every line the trace wrote.
    fn end(&mut self) -> Vec<String> {
        let Some(mut child) = self.child.take() else {
            return Vec::new();
        };
        let _ = Command::new("kill")
            .args(["-INT", &child.id().to_string()])
            .status();
        let _ = child.wait();
        let prefix = self.log.file_name().unwrap().to_string_lossy().into_owned();
        let mut lines = Vec::new();
        for entry in std::fs::read_dir(self.log.parent().unwrap())
            .into_iter()
            .flatten()
            .flatten()
        {
            if entry.file_name().to_string_lossy().starts_with(&prefix) {
                let text = std::fs::read(entry.path()).unwrap_or_default();
                lines.extend(String::from_utf8_lossy(&text).lines().map(str::to_owned));
            }
        }
        lines
    }
}

impl Drop for Tracer {
    fn drop(&mut self) {
        self.end();
    }
}

fn bind_request(workspace: &str, directory: Option<&Path>) -> BindRequest {
    BindRequest {
        request_id: "b-1".to_owned(),
        versions: vec![1],
        workspace: workspace.to_owned(),
        principal: "p-1".to_owned(),
        host_session: "s-1".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: directory.map(|directory| directory.to_str().unwrap().to_owned()),
        existing_project: directory.is_some(),
    }
}

/// A gateway bound by `request`, with its handle, within ten seconds.
async fn bound(host: &Host, request: &BindRequest) -> (Gateway, String) {
    let mut gateway = Gateway::new(host.config());
    let answer: BindAnswer = tokio::time::timeout(Duration::from_secs(10), gateway.bind(request))
        .await
        .expect("Bind answers within 10 s");
    match answer.body {
        BindBody::Bound { handle, .. } => (gateway, handle),
        BindBody::Refused { refusal, .. } => panic!("Bind was refused with {refusal:?}"),
    }
}

/// The keys a Find of `query` answers and its report's outcome word, within ten seconds.
async fn found(gateway: &Gateway, handle: &str, query: &str) -> (Vec<String>, String) {
    let request = FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle.to_owned(),
        query: query.to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 32,
        deadline_ms: 5000,
        candidates: None,
    };
    let answer = tokio::time::timeout(
        Duration::from_secs(10),
        gateway.find(&request, Received::now()),
    )
    .await
    .expect("Find answers within 10 s");
    let answer = serde_json::to_value(answer).expect("an answer encodes");
    let keys = (answer["results"].as_array().into_iter().flatten())
        .filter_map(|result| result["key"].as_str().map(str::to_owned))
        .collect();
    let outcome = answer["sources"][0]["outcome"]
        .as_str()
        .unwrap_or("refused");
    (keys, outcome.to_owned())
}

/// The outcome word of a Read of `key` at `revision`, within ten seconds.
async fn read(gateway: &Gateway, handle: &str, key: &str, revision: u64) -> String {
    let request = ReadRequest {
        request_id: "r-1".to_owned(),
        handle: handle.to_owned(),
        source: "memory".to_owned(),
        key: key.to_owned(),
        revision,
        deadline_ms: 5000,
    };
    let answer = tokio::time::timeout(
        Duration::from_secs(10),
        gateway.read(&request, Instant::now()),
    )
    .await
    .expect("Read answers within 10 s");
    let answer = serde_json::to_value(answer).expect("an answer encodes");
    answer["outcome"].as_str().unwrap_or("refused").to_owned()
}

/// Seeds the memory `name` with `text` in the workspace `ws-alpha`.
async fn put(host: &Host, name: &str, text: &str) -> Result<Written, SeedError> {
    let statement = SeedStatement::Put {
        name,
        memory: SeedMemory::tool("DECISION", text),
        writer: "agent:test",
    };
    seed(&host.config(), &bind_request("ws-alpha", None), &statement).await
}

/// The system calls that can change a file, a directory or a file's times, traced where no fault is made.
const CHANGING_CALLS: &str = "trace=write,pwrite64,writev,pwritev,pwritev2,ftruncate,truncate,fallocate,fsync,\
    fdatasync,sync_file_range,rename,renameat,renameat2,unlink,unlinkat,mkdir,mkdirat,link,linkat,symlink,\
    symlinkat,open,openat,openat2,creat,fchmod,fchmodat,fchown,fchownat,utimensat,copy_file_range";

/// The lines of a trace that name a path under `data`, less each open that neither creates nor writes.
fn changes_under(lines: &[String], data: &Path) -> Vec<String> {
    let data = data.to_str().unwrap();
    let opens_to_read = |line: &str| {
        line.contains("open")
            && !["O_WRONLY", "O_RDWR", "O_CREAT", "O_TRUNC", "O_APPEND"]
                .iter()
                .any(|flag| line.contains(flag))
    };
    (lines.iter())
        .filter(|line| line.contains(data) && !opens_to_read(line))
        .map(|line| line.replace(data, "<data>"))
        .collect()
}

/// Every regular file under the managed directory with its length, its modification time and the SHA-256 of its
/// bytes, so a write through a memory map shows as well.
fn files(
    host: &Host,
) -> std::collections::BTreeMap<String, (u64, Option<std::time::SystemTime>, String)> {
    use sha2::{Digest as _, Sha256};
    fn walk(
        directory: &Path,
        root: &Path,
        found: &mut std::collections::BTreeMap<
            String,
            (u64, Option<std::time::SystemTime>, String),
        >,
    ) {
        for entry in std::fs::read_dir(directory).into_iter().flatten().flatten() {
            let path = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.is_dir() {
                walk(&path, root, found);
            } else if meta.is_file() {
                let digest = std::fs::read(&path).map_or_else(
                    |_| "unreadable".to_owned(),
                    |bytes| format!("{:x}", Sha256::digest(bytes)),
                );
                let name = path.strip_prefix(root).unwrap().display().to_string();
                found.insert(name, (meta.len(), meta.modified().ok(), digest));
            }
        }
    }
    let mut found = std::collections::BTreeMap::new();
    walk(&host.data.join("eidnara"), &host.data, &mut found);
    found
}

/// What each of Bind, Find and Read writes on a healthy daemon: nothing. The daemon is traced through an unmapped
/// Bind, a Bind mapped to a project directory, a Bind of a workspace it has not seen, Finds with and without
/// results, a Read of each memory and of an unwritten key, and fifteen idle seconds; no traced call changes a file
/// under the data root, and no file of the managed directory differs afterwards in bytes, length or time.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bind_find_and_read_change_no_file_of_a_healthy_daemon() {
    let host = Host::start();
    let mut kept = Vec::new();
    for name in ["one", "two", "three"] {
        kept.push(
            put(&host, name, &format!("alpha {name}"))
                .await
                .expect("seeded"),
        );
    }
    assert_eq!(
        host.artifacts_within(3, Duration::from_secs(30)).await,
        3,
        "the daemon's own publication"
    );
    // The publication's last commit comes about five seconds behind its artifact.
    tokio::time::sleep(Duration::from_secs(10)).await;
    let project = host.scratch.path().join("project");
    std::fs::create_dir_all(project.join(".git")).expect("project root");
    std::fs::create_dir(project.join("src")).expect("project directory");
    std::fs::write(
        project.join("AGENTS.md"),
        "# Rules\n\nAlways answer alpha.\n",
    )
    .expect("rules file");
    let before = files(&host);
    let mut tracer = Tracer::attach(&host, "reads.trace", &["-e", CHANGING_CALLS]);

    let (first, handle) = bound(&host, &bind_request("ws-alpha", None)).await;
    let (keys, outcome) = found(&first, &handle, "alpha").await;
    assert_eq!((keys.len(), outcome.as_str()), (3, "complete"));
    for memory in &kept {
        assert_eq!(
            read(&first, &handle, &memory.object_id, memory.revision).await,
            "content"
        );
    }
    assert_eq!(
        read(&first, &handle, "mem_00000000000000000000000000000000", 1).await,
        "missing"
    );
    let (mapped, mapped_handle) = bound(
        &host,
        &bind_request("ws-project", Some(&project.join("src"))),
    )
    .await;
    assert_eq!(
        found(&mapped, &mapped_handle, "alpha").await,
        (Vec::new(), "complete".to_owned())
    );
    let (fresh, fresh_handle) = bound(&host, &bind_request("ws-new", None)).await;
    assert_eq!(
        found(&fresh, &fresh_handle, "alpha").await,
        (Vec::new(), "complete".to_owned())
    );
    tokio::time::sleep(Duration::from_secs(15)).await;
    assert_eq!(found(&first, &handle, "alpha").await.0.len(), 3);
    for gateway in [first, mapped, fresh] {
        gateway.close().await;
    }
    tokio::time::sleep(Duration::from_secs(2)).await;

    let lines = tracer.end();
    let changes = changes_under(
        &lines,
        &std::fs::canonicalize(&host.data).expect("data root"),
    );
    let after = files(&host);
    let differing: Vec<&String> = (before.keys().chain(after.keys()))
        .filter(|name| before.get(*name) != after.get(*name))
        .collect();
    println!(
        "the trace holds {} calls; calls that change a file under the data root: {changes:#?}",
        lines.len()
    );
    println!("files of the managed directory that differ: {differing:?}");
    assert!(
        !lines.is_empty(),
        "the trace holds no call, so it shows nothing"
    );
    assert!(changes.is_empty() && differing.is_empty());
}

/// What the daemon's own publication did around a fault of its artifact store.
#[derive(Debug)]
struct Publication {
    /// How many calls the trace failed.
    injected: usize,
    /// The artifact files when the fault was lifted, of two memories seeded by then.
    at_the_lift: usize,
    /// The artifact files thirty seconds behind the lift and a third seeded memory.
    behind_the_lift: usize,
    /// The reason word of the host's `status` at that moment.
    status: String,
    /// The artifact files thirty seconds behind a stop and a start.
    behind_a_restart: usize,
    /// What the daemon's log said of its publication.
    log: Vec<String>,
    /// The state kinds of a gated `kernel.read` of `explicit_search` and of `auto_inject` through a route as an
    /// integration opens one, 65 s behind the second memory's commit: the reads the integrations' own search and
    /// their automatic delivery make, where the gateway's reads are ungated.
    gated: Vec<String>,
    /// The same reads behind the stop and the start, once the artifact store holds what it owes.
    gated_behind_a_restart: Vec<String>,
}

/// Seeds one memory and waits for its artifact; attaches `strace` with `fault` to the calls that name the artifact
/// store's temporary directory; seeds a second memory, whose commit must pass and whose Find must hold, and waits
/// ten seconds; lifts the fault; seeds a third memory and gives the daemon thirty seconds to publish all three;
/// then stops and starts the daemon and gives it thirty seconds more.
async fn publication_through(fault: &[&str]) -> Publication {
    let mut host = Host::start();
    put(&host, "one", "alpha one").await.expect("seeded");
    assert_eq!(
        host.artifacts_within(1, Duration::from_secs(30)).await,
        1,
        "the daemon's own publication"
    );
    let (gateway, handle) = bound(&host, &bind_request("ws-alpha", None)).await;
    let temporary =
        std::fs::canonicalize(host.kernel().join("artifacts/tmp")).expect("the store's directory");
    let mut tracer = Tracer::attach(
        &host,
        "fault.trace",
        &[&["-P", temporary.to_str().unwrap()], fault].concat(),
    );

    put(&host, "two", "alpha two")
        .await
        .expect("a seeding commit during the fault");
    let second_committed = Instant::now();
    let during = found(&gateway, &handle, "alpha").await;
    assert_eq!(
        (during.0.len(), during.1.as_str()),
        (2, "complete"),
        "a Find during the fault"
    );
    tokio::time::sleep(Duration::from_secs(10)).await;
    let lines = tracer.end();
    let injected = lines
        .iter()
        .filter(|line| line.contains("(INJECTED)"))
        .count();
    let at_the_lift = host.artifacts();

    put(&host, "three", "alpha three")
        .await
        .expect("a seeding commit behind the fault");
    let behind_the_lift = host.artifacts_within(3, Duration::from_secs(30)).await;
    let behind = found(&gateway, &handle, "alpha").await;
    assert_eq!(
        (behind.0.len(), behind.1.as_str()),
        (3, "complete"),
        "a Find behind the fault"
    );
    let status = host.status();
    let waited = second_committed + Duration::from_secs(65);
    tokio::time::sleep(waited.saturating_duration_since(Instant::now())).await;
    let gated = gated_reads(&host).await;
    let log = std::fs::read_to_string(host.data.join(".eidnara-coordination/eidnara.log"))
        .unwrap_or_default();
    let log = (log
        .lines()
        .filter(|line| line.contains("claim sources"))
        .map(str::to_owned))
    .collect();
    gateway.close().await;
    host.stop();
    host.started();
    let behind_a_restart = host.artifacts_within(3, Duration::from_secs(30)).await;
    let gated_behind_a_restart = gated_reads(&host).await;
    let seen = Publication {
        injected,
        at_the_lift,
        behind_the_lift,
        status,
        behind_a_restart,
        log,
        gated,
        gated_behind_a_restart,
    };
    println!("{fault:?}: {seen:#?}");
    seen
}

/// A full artifact store: while every create in the store's temporary directory fails with `ENOSPC`, seeding
/// commits and Finds hold and the daemon publishes nothing; once the fault is lifted it publishes what it owes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_daemons_publication_returns_behind_a_full_artifact_store() {
    let seen =
        publication_through(&["-e", "trace=openat", "-e", "inject=openat:error=ENOSPC"]).await;
    assert!(seen.injected >= 1, "the fault was not made");
    assert_eq!((seen.at_the_lift, seen.behind_the_lift), (1, 3));
    let available = |read: &String| read.contains("\"available\"");
    assert!(
        seen.gated.iter().take(2).all(available),
        "gated reads behind a full device: {:?}",
        seen.gated
    );
    let named = |line: &String| line.contains("StorageExhausted");
    assert!(
        seen.log.iter().any(named),
        "the log names no full device: {:?}",
        seen.log
    );
}

/// One failed sync: the first sync of the artifact store's temporary directory fails with `EIO`, once, and every
/// later call passes. A daemon that returned to its work would publish the three memories' artifacts within thirty
/// seconds of the third commit. On d92f1a905 it publishes none until it is stopped and started, and its `status`
/// reads `healthy` meanwhile: the kernel's artifact store latches any storage failure other than a full device
/// (`latch_cas_failure`), and nothing but a new process clears the latch. From a minute behind the second commit
/// a gated read of `explicit_search` answers `stale` and one of `auto_inject` answers `abstained`, both with no
/// rows, since the blocked claim consumer counts toward a gated read's freshness; the gateway's reads are
/// ungated and hold.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_daemons_publication_returns_behind_one_failed_sync_of_the_artifact_store() {
    let seen =
        publication_through(&["-e", "trace=fsync", "-e", "inject=fsync:error=EIO:when=1"]).await;
    assert_eq!(seen.injected, 1, "the fault was not made once");
    let available = |read: &String| read.contains("\"available\"");
    assert!(
        seen.gated_behind_a_restart.iter().take(2).all(available),
        "gated reads behind the restart: {:?}",
        seen.gated_behind_a_restart
    );
    assert_eq!(
        seen.behind_the_lift, 3,
        "thirty seconds behind one failed sync the artifact store holds {} of three artifacts, the host's status \
         reads `{}`, gated reads 65 s behind the second commit answer {:?}, behind a stop and a start it holds {}, \
         and its log says {:?}",
        seen.behind_the_lift, seen.status, seen.gated, seen.behind_a_restart, seen.log
    );
}

/// #1368 at the process: two seeding commits refused while every sync of the kernel's log fails are not served by
/// the daemon that refused them, nor by the next one after the first is killed with the fault still held, and the
/// first statement sent again is a first write.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn commits_refused_at_a_failed_sync_are_absent_behind_a_kill_and_a_start() {
    let mut host = Host::start();
    let kept = put(&host, "kept", "alpha kept").await.expect("seeded");
    let log =
        std::fs::canonicalize(host.kernel().join("kernel.sqlite-wal")).expect("the kernel's log");
    let fault = ["-P", log.to_str().unwrap(), "-e", "trace=fsync,fdatasync"];
    let mut tracer = Tracer::attach(
        &host,
        "sync.trace",
        &[&fault[..], &["-e", "inject=fsync,fdatasync:error=EIO"]].concat(),
    );
    let mut refused = Vec::new();
    for name in ["refused-one", "refused-two"] {
        refused.push(put(&host, name, &format!("alpha {name}")).await);
    }
    let (gateway, handle) = bound(&host, &bind_request("ws-alpha", None)).await;
    let during = found(&gateway, &handle, "alpha").await;
    gateway.close().await;
    let pid = host.pid();
    let _ = Command::new("kill").args(["-9", &pid.to_string()]).status();
    while Path::new(&format!("/proc/{pid}")).exists() {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let injected = tracer
        .end()
        .iter()
        .filter(|line| line.contains("(INJECTED)"))
        .count();
    host.started();
    let (gateway, handle) = bound(&host, &bind_request("ws-alpha", None)).await;
    let behind = found(&gateway, &handle, "alpha").await;
    let again = put(&host, "refused-one", "alpha refused-one").await;
    let resent = found(&gateway, &handle, "alpha").await;
    gateway.close().await;
    println!(
        "refused: {refused:?}; failed syncs: {injected}; during: {during:?}; behind the kill: {behind:?}"
    );
    println!("the first statement again: {again:?}; then: {resent:?}");

    let only_kept = (vec![kept.object_id.clone()], "complete".to_owned());
    assert!(
        refused
            .iter()
            .all(|answer| matches!(answer, Err(SeedError::Unknown(_)))),
        "{refused:?}"
    );
    assert!(injected >= 2, "the fault was not made");
    assert_eq!(during, only_kept, "the daemon that refused the commits");
    assert_eq!(behind, only_kept, "the daemon started behind the kill");
    let again = again.expect("the first refused statement is written when it is sent again");
    assert_eq!(resent.0.len(), 2, "{resent:?}");
    assert!(resent.0.contains(&again.object_id));
}

/// The state kinds of a gated `kernel.read` of `explicit_search` and of `auto_inject` at the workspace `ws-alpha`,
/// through a route of the harness `opencode`, and behind them the health the host's `host.status` route reports.
async fn gated_reads(host: &Host) -> Vec<String> {
    use daemon::kernel_route_fixtures::{read_request, route_identity};
    let root = portable_gateway::unmapped_root("ws-alpha");
    let connection_file = host.runtime_dir().join(host_runtime::CONNECTION_FILE_NAME);
    let client = host_runtime::Client::connect(connection_file)
        .await
        .expect("a client connects");
    let target = host_runtime::RouteTarget {
        module_id: "context".to_owned(),
        kind: host_runtime::TargetKind::ToolProvider,
    };
    let route = client
        .open_route(target, route_identity(&root, "opencode", "reader"))
        .await
        .expect("route opens");
    let mut kinds = Vec::new();
    for surface in ["explicit_search", "auto_inject"] {
        let mut request = read_request(&root, "reader", surface, None);
        request["gated"] = Value::Bool(true);
        let options = host_runtime::RequestOptions {
            timeout: Duration::from_secs(20),
            ..host_runtime::RequestOptions::default()
        };
        let body = serde_json::to_vec(&request).expect("request serializes");
        let answer = client
            .request(route, body, options)
            .await
            .expect("a gated read answers");
        let answer: Value = serde_json::from_slice(&answer.body).expect("response JSON");
        let rows = answer["rows"]
            .as_array()
            .map_or("no".to_owned(), |rows| rows.len().to_string());
        kinds.push(format!(
            "{surface}: {} with {rows} rows",
            answer["state"]["kind"]
        ));
    }
    // The host's own status route carries the kernel's lag sample among the component's metrics. The sample is
    // taken on the daemon's own period, so it can be older than the reads above. The route's health word reads
    // `Degraded` on this dev host with and without the fault, so it is recorded and held to nothing.
    let status = client.host_status().await.expect("host.status answers");
    let kernel = &status.metrics["components"]["context"]["metrics"]["kernel"];
    kinds.push(format!(
        "host.status: {:?}; kernel lag_threshold_tripped {}, oldest_unconsumed_age_ms {}",
        status.health, kernel["lag_threshold_tripped"], kernel["oldest_unconsumed_age_ms"]
    ));
    client.close().await.expect("the client closes");
    kinds
}
