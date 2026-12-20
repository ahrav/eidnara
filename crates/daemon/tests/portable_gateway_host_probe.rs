//! A probe of the portable gateway against the shipped host binary, `eidnara-host`, a debug build started in dev
//! mode as `lifecycle_cli.rs` starts it, with a data root of its own. Each probe prints what it saw and asserts
//! next to nothing, so each is ignored by default; run one as
//!
//! ```text
//! cargo test --locked -p daemon --test portable_gateway_host_probe h1_ -- --ignored --nocapture
//! ```
//!
//! The probes and what each printed on the outside seat's host on 20 December:
//!
//! - `h1_`: a commit refused at a failed sync of the kernel log, and the host's end. `H08_SETTLE=10` waits for
//!   the host's own commits before the fault; `H08_END=kill` ends the host by SIGKILL, `stop` by its own stop;
//!   `H08_HOLD=1` holds the fault through the end; `H08_CALLS=pwrite64 H08_ERRNO=ENOSPC` fails the write in
//!   place of the sync. Ended by SIGKILL the refused memory was served after the next start; ended by `stop`,
//!   which commits once, it was gone.
//! - `h2_`: the host started while its store's directory is read-only. Every Find answered `unavailable` until
//!   a stop and a start, and `status` answered `healthy` throughout.
//! - `h3_`: eight gateways in a row. Five were bound.
//! - `h4_`: the kernel store's commit log while the host idles, across three gateway sessions and across a stop.
//! - `h5_`: whether a library preloaded into `start` reaches the daemon. It did not; `H08_SHIM` names it.
//! - `h6_`: the host killed under a bound gateway.
//! - `h7_`, `h8_`: the host's own `status`, `probe`, `start`, `stop` and `restart` while five gateways hold its
//!   connections.
//!
//! The failed sync is made by ptrace: `strace` injects the error into the host's own system call on the kernel
//! log, since the host starts its daemon with an empty environment and no preloaded library reaches it. The
//! commit log is read with the `sqlite3` command from a copy of the store's files. Both commands must be
//! installed.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]

use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use portable_contract::{BindAnswer, BindBody, BindRequest, FindRequest};
use portable_gateway::{Gateway, GatewayConfig, Received, SeedError, SeedStatement, seed};
use serde_json::Value;
use sha2::{Digest, Sha256};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

fn run(data: &Path, args: &[&str]) -> (i32, String, String) {
    let output = Command::new(BIN)
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", data)
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
        .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("eidnara-host runs");
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    )
}

fn brief(line: &str) -> String {
    let Ok(value) = serde_json::from_str::<Value>(line) else {
        return line.chars().take(200).collect();
    };
    line.chars().take(700).collect::<String>()
        + if value.is_object() {
            ""
        } else {
            " (no object)"
        }
}

fn write_payload(dir: &Path) {
    std::fs::create_dir_all(dir.join("bin")).expect("payload bin dir");
    std::fs::write(dir.join("bin/tool"), b"#dev-binary-bytes").expect("payload tool");
    std::fs::set_permissions(dir.join("bin/tool"), std::fs::Permissions::from_mode(0o700))
        .expect("mode");
    std::fs::write(dir.join("notices.txt"), b"dev notices").expect("payload notices");
}

struct Host {
    scratch: tempfile::TempDir,
    data: PathBuf,
    payload: PathBuf,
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
    fn new() -> Self {
        let scratch = tempfile::tempdir().expect("scratch");
        let data = scratch.path().join("data");
        let payload = scratch.path().join("payload");
        write_payload(&payload);
        std::fs::create_dir(scratch.path().join("home")).expect("home");
        Self {
            scratch,
            data,
            payload,
            running: false,
        }
    }

    fn start(&mut self) -> String {
        let (code, stdout, stderr) = run(
            &self.data,
            &["start", "--payload-dir", self.payload.to_str().unwrap()],
        );
        self.running = code == 0;
        format!(
            "exit {code}: {} {}",
            brief(&stdout),
            stderr.chars().take(300).collect::<String>()
        )
    }

    fn stop(&mut self) -> String {
        let (code, stdout, stderr) = run(&self.data, &["stop"]);
        self.running = false;
        format!(
            "exit {code}: {} {}",
            brief(&stdout),
            stderr.chars().take(300).collect::<String>()
        )
    }

    fn status(&self) -> String {
        let (code, stdout, _) = run(&self.data, &["status"]);
        format!("exit {code}: {}", brief(&stdout))
    }

    fn connection_file(&self) -> PathBuf {
        host_runtime::runtime_dir_path(Some(&self.data))
            .expect("runtime dir")
            .join(host_runtime::CONNECTION_FILE_NAME)
    }

    fn pid(&self) -> Option<u64> {
        let record = self.connection_file().with_file_name("host-lifecycle.json");
        let value: Value = serde_json::from_str(&std::fs::read_to_string(record).ok()?).ok()?;
        value["pid"].as_u64()
    }

    fn config(&self) -> GatewayConfig {
        GatewayConfig::new(self.connection_file())
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"))
    }

    fn files(&self, filter: &str) -> BTreeMap<String, (u64, String)> {
        fn walk(dir: &Path, root: &Path, out: &mut BTreeMap<String, (u64, String)>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let Ok(meta) = std::fs::symlink_metadata(&path) else {
                    continue;
                };
                if meta.is_dir() {
                    walk(&path, root, out);
                } else if meta.is_file() {
                    let digest = std::fs::read(&path).map_or_else(
                        |_| "unreadable".to_owned(),
                        |bytes| format!("{:x}", Sha256::digest(bytes)),
                    );
                    out.insert(
                        path.strip_prefix(root).unwrap().display().to_string(),
                        (meta.len(), digest),
                    );
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.data, &self.data, &mut out);
        out.into_iter()
            .filter(|(name, _)| name.contains(filter))
            .collect()
    }
}

/// A running `strace`, ended by an interrupt and reaped, also when its probe unwinds.
struct Tracer(Option<std::process::Child>);

impl Tracer {
    fn end(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = Command::new("kill")
                .args(["-INT", &child.id().to_string()])
                .status();
            let _ = child.wait();
        }
    }
}

impl Drop for Tracer {
    fn drop(&mut self) {
        self.end();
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

fn handle_of(answer: &BindAnswer) -> Option<String> {
    match &answer.body {
        BindBody::Bound { handle, .. } => Some(handle.clone()),
        BindBody::Refused { .. } => None,
    }
}

/// Seeds one memory, waiting while the daemon's connections are taken or its store is still opening.
async fn put(
    host: &Host,
    name: &str,
    text: &str,
    patient: bool,
) -> Result<portable_gateway::Written, SeedError> {
    let statement = SeedStatement::Put {
        name,
        category: "DECISION",
        text,
        writer: "agent:test",
    };
    let mut answer = seed(&host.config(), &bind_request("ws-alpha"), &statement).await;
    for _ in 0..200 {
        let again = match &answer {
            Err(SeedError::Refused(_)) => true,
            Err(SeedError::Rejected(words)) => patient && words.contains("store_starting"),
            _ => false,
        };
        if !again {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
        answer = seed(&host.config(), &bind_request("ws-alpha"), &statement).await;
    }
    answer
}

async fn find(host: &Host, label: &str) -> (Vec<String>, Value) {
    let mut gateway = Gateway::new(host.config());
    let mut answer = gateway.bind(&bind_request("ws-alpha")).await;
    for _ in 0..100 {
        if handle_of(&answer).is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        answer = gateway.bind(&bind_request("ws-alpha")).await;
    }
    let Some(handle) = handle_of(&answer) else {
        eprintln!(
            "  [{label}] BIND {}",
            serde_json::to_string(&answer).unwrap()
        );
        return (Vec::new(), Value::Null);
    };
    let request = FindRequest {
        request_id: "f-1".to_owned(),
        handle,
        query: "alpha".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 32,
        deadline_ms: 5000,
        candidates: None,
    };
    let value = serde_json::to_value(gateway.find(&request, Received::now()).await).unwrap();
    gateway.close().await;
    let keys: Vec<String> = value["results"]
        .as_array()
        .map(|results| {
            results
                .iter()
                .map(|result| result["key"].as_str().unwrap_or("?").to_owned())
                .collect()
        })
        .unwrap_or_default();
    eprintln!(
        "  [{label}] BIND bound; FIND {} results, {}",
        keys.len(),
        value["sources"][0]
    );
    (keys, value["sources"][0].clone())
}

/// H1: the refused commit on the shipped host, the sync failed by ptrace, and the host ended by its own `stop`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a probe: it prints what the shipped host does"]
async fn h1_the_refused_commit_on_the_shipped_host() {
    let end = std::env::var("H08_END").unwrap_or_else(|_| "stop".to_owned());
    let mut host = Host::new();
    eprintln!("  start: {}", host.start());
    for index in 0..3 {
        eprintln!(
            "  seed {:?}",
            put(
                &host,
                &format!("m-{index}"),
                &format!("alpha fact {index}"),
                true
            )
            .await
        );
    }
    let before = find(&host, "healthy").await;
    let settle: u64 = std::env::var("H08_SETTLE")
        .ok()
        .and_then(|settle| settle.parse().ok())
        .unwrap_or(0);
    tokio::time::sleep(Duration::from_secs(settle)).await;
    commit_log(&host, "before the fault");
    let pid = host.pid().expect("the host's pid");
    let log = host.data.join("eidnara/context/kernel/kernel.sqlite-wal");
    let out = host.scratch.path().join("strace.out");
    let calls = std::env::var("H08_CALLS").unwrap_or_else(|_| "fsync,fdatasync".to_owned());
    let errno = std::env::var("H08_ERRNO").unwrap_or_else(|_| "EIO".to_owned());
    let mut strace = Tracer(Some(
        Command::new("strace")
            .args(["-f", "-e"])
            .arg(format!("trace={calls}"))
            .arg("-e")
            .arg(format!("inject={calls}:error={errno}"))
            .arg("-P")
            .arg(&log)
            .arg("-o")
            .arg(&out)
            .args(["-p", &pid.to_string()])
            .stderr(Stdio::null())
            .spawn()
            .expect("strace"),
    ));
    tokio::time::sleep(Duration::from_secs(2)).await;
    eprintln!("== strace attached to pid {pid}: {calls} on the kernel log return {errno}");
    eprintln!(
        "  seed under fault: {:?}",
        put(&host, "m-ghost", "alpha ghost the daemon refused", false).await
    );
    let during = find(&host, "fault, after the refused commit").await;
    eprintln!(
        "  status under the fault: {}",
        host.status().chars().take(110).collect::<String>()
    );
    let hold = std::env::var("H08_HOLD").is_ok();
    if !hold {
        strace.end();
        eprintln!(
            "-- strace --\n{}",
            std::fs::read_to_string(&out).unwrap_or_default()
        );
    }
    let files_detached = host.files("kernel.sqlite");
    for (name, (size, digest)) in &files_detached {
        eprintln!("  at the detach:  {name} {size} {}", &digest[..12]);
    }
    let idle: u64 = std::env::var("H08_IDLE")
        .ok()
        .and_then(|idle| idle.parse().ok())
        .unwrap_or(4);
    tokio::time::sleep(Duration::from_secs(idle)).await;
    let files_before = host.files("kernel.sqlite");
    for (name, (size, digest)) in &files_before {
        eprintln!("  before the end: {name} {size} {}", &digest[..12]);
    }
    eprintln!(
        "  kernel store files equal over {idle} idle seconds: {}",
        files_detached == files_before
    );
    if end == "kill" {
        let _ = Command::new("kill")
            .args(["-KILL", &pid.to_string()])
            .status();
        tokio::time::sleep(Duration::from_secs(1)).await;
        eprintln!("== the host ended by SIGKILL; status: {}", host.status());
    } else {
        eprintln!("== the host's own stop: {}", host.stop());
    }
    if hold {
        strace.end();
        eprintln!(
            "-- strace, held through the end --\n{}",
            std::fs::read_to_string(&out).unwrap_or_default()
        );
    }
    let files_after = host.files("kernel.sqlite");
    for (name, (size, digest)) in &files_after {
        eprintln!("  after the end:  {name} {size} {}", &digest[..12]);
    }
    eprintln!(
        "  kernel store files equal across the end: {}",
        files_before == files_after
    );
    commit_log(&host, "after the end");
    eprintln!("  start again: {}", host.start());
    tokio::time::sleep(Duration::from_secs(2)).await;
    let after = find(&host, "restarted").await;
    commit_log(&host, "after the restart");
    eprintln!("  keys before  {:?}", before.0);
    eprintln!("  keys during  {:?}", during.0);
    eprintln!("  keys after   {:?}", after.0);
    eprintln!("  stop: {}", host.stop());
}

/// H2: the shipped host started while its store's directory is read-only, which is writable again afterward.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a probe: it prints what the shipped host does"]
async fn h2_the_shipped_host_started_on_a_read_only_store_directory() {
    let what = std::env::var("H08_CLOSED").unwrap_or_else(|_| "eidnara/context".to_owned());
    let mut host = Host::new();
    eprintln!("  start: {}", host.start());
    for index in 0..3 {
        eprintln!(
            "  seed {:?}",
            put(
                &host,
                &format!("m-{index}"),
                &format!("alpha fact {index}"),
                true
            )
            .await
        );
    }
    find(&host, "healthy").await;
    eprintln!("  stop: {}", host.stop());
    let closed = host.data.join(&what);
    let open_mode = std::fs::metadata(&closed).unwrap().permissions().mode() & 0o7777;
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o500)).unwrap();
    eprintln!("== {what} set from {open_mode:o} to 500");
    eprintln!("  start: {}", host.start());
    eprintln!("  status: {}", host.status());
    for second in 0..3 {
        find(&host, &format!("read-only t+{second}s")).await;
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(open_mode)).unwrap();
    eprintln!("== {what} set back to {open_mode:o}");
    for second in 0..12 {
        find(&host, &format!("writable again t+{second}s")).await;
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    eprintln!("  status: {}", host.status());
    let log = ".eidnara-coordination/eidnara.log";
    eprintln!(
        "-- {log} --\n{}",
        std::fs::read_to_string(host.data.join(log)).unwrap_or_else(|error| error.to_string())
    );
    eprintln!("  stop: {}", host.stop());
    eprintln!("  start: {}", host.start());
    tokio::time::sleep(Duration::from_secs(2)).await;
    find(&host, "after a stop and a start").await;
    eprintln!("  stop: {}", host.stop());
}

/// H3: how many gateways the shipped host holds bound at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a probe: it prints what the shipped host does"]
async fn h3_gateways_bound_at_once_on_the_shipped_host() {
    let mut host = Host::new();
    eprintln!("  start: {}", host.start());
    tokio::time::sleep(Duration::from_secs(2)).await;
    let mut held = Vec::new();
    let mut answers = Vec::new();
    for index in 0..8 {
        let mut gateway = Gateway::new(host.config());
        let answer = gateway.bind(&bind_request(&format!("ws-{index}"))).await;
        answers.push(match handle_of(&answer) {
            Some(_) => "bound".to_owned(),
            None => serde_json::to_value(&answer).unwrap()["refusal"].to_string(),
        });
        held.push(gateway);
    }
    eprintln!("  eight gateways in a row: {answers:?}");
    eprintln!("  status while they are held: {}", host.status());
    for gateway in held {
        gateway.close().await;
    }
    eprintln!("  stop: {}", host.stop());
}

/// The commit log of a copy of the kernel store: the tip, and each commit's producer, cause and actor.
fn commit_log(host: &Host, label: &str) -> i64 {
    let copy = host.scratch.path().join(format!("copy-{label}"));
    let _ = std::fs::remove_dir_all(&copy);
    std::fs::create_dir(&copy).expect("copy dir");
    for name in ["kernel.sqlite", "kernel.sqlite-wal", "kernel.sqlite-shm"] {
        let _ = std::fs::copy(
            host.data.join("eidnara/context/kernel").join(name),
            copy.join(name),
        );
    }
    let output = Command::new("sqlite3")
        .arg(copy.join("kernel.sqlite"))
        .arg("SELECT commit_seq || ' ' || producer || ' ' || cause || ' ' || actor FROM commit_log ORDER BY commit_seq;")
        .output()
        .expect("sqlite3");
    let text = String::from_utf8_lossy(&output.stdout).to_string();
    let rows: Vec<&str> = text.lines().collect();
    eprintln!("  [{label}] commit log, {} rows:", rows.len());
    for row in &rows {
        eprintln!("      {row}");
    }
    if !output.status.success() {
        eprintln!(
            "      sqlite3: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    rows.len() as i64
}

/// H4: who writes to the shipped host's kernel store while it idles, and whether a gateway session adds a commit.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a probe: it prints what the shipped host does"]
async fn h4_who_writes_to_the_shipped_hosts_kernel_store() {
    let mut host = Host::new();
    eprintln!("  start: {}", host.start());
    eprintln!("  seed {:?}", put(&host, "m-0", "alpha fact 0", true).await);
    tokio::time::sleep(Duration::from_secs(8)).await;
    let t0 = commit_log(&host, "8 s after the seed");
    tokio::time::sleep(Duration::from_secs(10)).await;
    let t1 = commit_log(&host, "10 idle seconds later");
    for session in 0..3 {
        find(&host, &format!("gateway session {session}")).await;
    }
    tokio::time::sleep(Duration::from_secs(8)).await;
    let t2 = commit_log(&host, "8 s after three gateway sessions");
    tokio::time::sleep(Duration::from_secs(10)).await;
    let t3 = commit_log(&host, "10 idle seconds later again");
    eprintln!("  rows: {t0} -> {t1} (idle) -> {t2} (three gateway sessions) -> {t3} (idle)");
    eprintln!("  stop: {}", host.stop());
    let t4 = commit_log(&host, "after the stop");
    eprintln!("  rows after the stop: {t4}");
}

/// H5: whether a library preloaded into `eidnara-host start` reaches the daemon it starts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a probe: it prints what the shipped host does"]
async fn h5_whether_a_preloaded_library_reaches_the_daemon() {
    let Ok(shim) = std::env::var("H08_SHIM") else {
        eprintln!("skipped: no H08_SHIM");
        return;
    };
    let mut host = Host::new();
    let flag = host.scratch.path().join("flag");
    let output = Command::new(BIN)
        .args(["start", "--payload-dir", host.payload.to_str().unwrap()])
        .env_clear()
        .env("XDG_DATA_HOME", &host.data)
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
        .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
        .env("LD_PRELOAD", &shim)
        .env("H08_FAULT_FLAG", &flag)
        .env("H08_FAULT_ROOT", &host.data)
        .env("H08_FAULT_LOG", host.scratch.path().join("fault.log"))
        .output()
        .expect("start");
    host.running = output.status.success();
    eprintln!(
        "  start: {}",
        String::from_utf8_lossy(&output.stdout)
            .chars()
            .take(120)
            .collect::<String>()
    );
    let pid = host.pid().expect("pid");
    let maps = std::fs::read_to_string(format!("/proc/{pid}/maps")).unwrap_or_default();
    let environ = std::fs::read(format!("/proc/{pid}/environ")).unwrap_or_default();
    let names: Vec<String> = environ
        .split(|byte| *byte == 0)
        .filter_map(|entry| std::str::from_utf8(entry).ok())
        .filter_map(|entry| entry.split('=').next().map(str::to_owned))
        .filter(|name| !name.is_empty())
        .collect();
    eprintln!(
        "  the daemon (pid {pid}) maps the library: {}",
        maps.contains("libh08fault")
    );
    eprintln!("  the daemon's environment names: {names:?}");
    eprintln!("  stop: {}", host.stop());
}

/// H6: the shipped host killed under a bound gateway: the bound gateway's Find, and a new gateway's Bind against
/// the dead host's connection file, each with its time.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a probe: it prints what the shipped host does"]
async fn h6_the_shipped_host_killed_under_a_gateway() {
    let mut host = Host::new();
    eprintln!(
        "  start: {}",
        host.start().chars().take(90).collect::<String>()
    );
    eprintln!("  seed {:?}", put(&host, "m-0", "alpha fact 0", true).await);
    let mut gateway = Gateway::new(host.config());
    let handle = handle_of(&gateway.bind(&bind_request("ws-alpha")).await).expect("bound");
    let request = FindRequest {
        request_id: "f-1".to_owned(),
        handle,
        query: "alpha".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 32,
        deadline_ms: 2000,
        candidates: None,
    };
    let value = serde_json::to_value(gateway.find(&request, Received::now()).await).unwrap();
    eprintln!("  before the kill: {}", value["sources"][0]);
    let pid = host.pid().expect("pid");
    let _ = Command::new("kill")
        .args(["-KILL", &pid.to_string()])
        .status();
    host.running = false;
    tokio::time::sleep(Duration::from_millis(300)).await;
    for attempt in 0..3 {
        let started = std::time::Instant::now();
        let value = serde_json::to_value(gateway.find(&request, Received::now()).await).unwrap();
        eprintln!(
            "  bound gateway, Find {attempt} after the kill: {} in {} ms",
            value["sources"][0],
            started.elapsed().as_millis()
        );
    }
    for attempt in 0..3 {
        let started = std::time::Instant::now();
        let mut fresh = Gateway::new(host.config());
        let answer = fresh.bind(&bind_request("ws-alpha")).await;
        eprintln!(
            "  new gateway, Bind {attempt} against the dead host: {} in {} ms",
            serde_json::to_string(&answer)
                .unwrap()
                .chars()
                .take(70)
                .collect::<String>(),
            started.elapsed().as_millis()
        );
        fresh.close().await;
    }
    gateway.close().await;
    eprintln!(
        "  status: {}",
        host.status().chars().take(140).collect::<String>()
    );
    eprintln!(
        "  start again: {}",
        host.start().chars().take(90).collect::<String>()
    );
    let (keys, report) = find(&host, "after the start").await;
    eprintln!("  {} keys, {report}", keys.len());
    eprintln!(
        "  stop: {}",
        host.stop().chars().take(80).collect::<String>()
    );
}

/// H7: the host's own commands while five gateways hold all of its connections.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a probe: it prints what the shipped host does"]
async fn h7_the_hosts_commands_at_the_connection_bound() {
    let mut host = Host::new();
    eprintln!(
        "  start: {}",
        host.start().chars().take(100).collect::<String>()
    );
    eprintln!("  seed {:?}", put(&host, "m-0", "alpha fact 0", true).await);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let pid_before = host.pid();
    let mut held = Vec::new();
    let mut handles = Vec::new();
    for index in 0..5 {
        let mut gateway = Gateway::new(host.config());
        let mut answer = gateway.bind(&bind_request("ws-alpha")).await;
        for _ in 0..40 {
            if handle_of(&answer).is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
            answer = gateway.bind(&bind_request("ws-alpha")).await;
        }
        eprintln!(
            "  gateway {index}: {}",
            if handle_of(&answer).is_some() {
                "bound"
            } else {
                "refused"
            }
        );
        handles.push(handle_of(&answer));
        held.push(gateway);
    }
    for command in [
        vec!["status"],
        vec!["probe"],
        vec!["start", "--payload-dir", host.payload.to_str().unwrap()],
        vec!["status"],
    ] {
        let started = std::time::Instant::now();
        let (code, stdout, stderr) = run(&host.data, &command);
        let value: Value = serde_json::from_str(&stdout).unwrap_or(Value::Null);
        eprintln!(
            "  `{}` at the bound: exit {code}, ok={} state={} reason={} remediation={} in {} ms {}",
            command[0],
            value["ok"],
            value["state"],
            value["reason"],
            value["remediation"],
            started.elapsed().as_millis(),
            stderr.chars().take(160).collect::<String>()
        );
    }
    eprintln!(
        "  the host's pid before {pid_before:?} and after {:?}",
        host.pid()
    );
    for (index, (gateway, handle)) in held.iter().zip(&handles).enumerate() {
        let Some(handle) = handle else { continue };
        let request = FindRequest {
            request_id: "f-1".to_owned(),
            handle: handle.clone(),
            query: "alpha".to_owned(),
            sources: vec!["memory".to_owned()],
            limit: 32,
            deadline_ms: 2000,
            candidates: None,
        };
        let value = serde_json::to_value(gateway.find(&request, Received::now()).await).unwrap();
        eprintln!(
            "  gateway {index} after the commands: {}",
            value["sources"][0]
        );
    }
    let (code, stdout, _) = run(
        &host.data,
        &["start", "--payload-dir", host.payload.to_str().unwrap()],
    );
    eprintln!("  `start` at the bound, whole answer: exit {code}: {stdout}");
    let last = held.pop().unwrap();
    last.close().await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let (code, stdout, _) = run(
        &host.data,
        &["start", "--payload-dir", host.payload.to_str().unwrap()],
    );
    let value: Value = serde_json::from_str(&stdout).unwrap_or(Value::Null);
    eprintln!(
        "  `start` with four gateways bound: exit {code}, ok={} state={} reason={}",
        value["ok"], value["state"], value["reason"]
    );
    for gateway in held {
        gateway.close().await;
    }
    host.running = true;
    eprintln!(
        "  stop: {}",
        host.stop().chars().take(100).collect::<String>()
    );
}

/// H8: the host's own `stop` and `restart` while five gateways hold all of its connections.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a probe: it prints what the shipped host does"]
async fn h8_stop_at_the_connection_bound() {
    let mut host = Host::new();
    eprintln!(
        "  start: {}",
        host.start().chars().take(100).collect::<String>()
    );
    tokio::time::sleep(Duration::from_secs(1)).await;
    let mut held = Vec::new();
    for index in 0..5 {
        let mut gateway = Gateway::new(host.config());
        let mut answer = gateway.bind(&bind_request(&format!("ws-{index}"))).await;
        for _ in 0..40 {
            if handle_of(&answer).is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
            answer = gateway.bind(&bind_request(&format!("ws-{index}"))).await;
        }
        assert!(handle_of(&answer).is_some(), "gateway {index} bound");
        held.push(gateway);
    }
    let show = |label: &str, (code, stdout, _): (i32, String, String), elapsed: u128| {
        let value: Value = serde_json::from_str(&stdout).unwrap_or(Value::Null);
        eprintln!(
            "  {label}: exit {code}, ok={} state={} reason={} remediation={} in {elapsed} ms",
            value["ok"], value["state"], value["reason"], value["remediation"]
        );
    };
    let payload = host.payload.to_str().unwrap().to_owned();
    let started = std::time::Instant::now();
    show(
        "`stop` with five gateways bound",
        run(&host.data, &["stop"]),
        started.elapsed().as_millis(),
    );
    let started = std::time::Instant::now();
    show(
        "`restart` with five gateways bound",
        run(&host.data, &["restart", "--payload-dir", &payload]),
        started.elapsed().as_millis(),
    );
    show("`status` after both", run(&host.data, &["status"]), 0);
    let last = held.pop().unwrap();
    last.close().await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let started = std::time::Instant::now();
    show(
        "`stop` with four gateways bound",
        run(&host.data, &["stop"]),
        started.elapsed().as_millis(),
    );
    host.running = false;
    show("`status` at the end", run(&host.data, &["status"]), 0);
    for gateway in held {
        gateway.close().await;
    }
}
