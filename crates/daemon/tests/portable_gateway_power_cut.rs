//! An outside seat's probe (h83, attack, faults): the shipped daemon's stores behind a power cut, and what a
//! gateway bound to the daemon that starts on them then answers. Every party but the test seeder, which writes the
//! memory ahead of the cut, is a child process of this crate's own `eidnara-host` under a data root of the test's own.
//! The volume supports a rename that replaces nothing, which the kernel store's own directories need.
//!
//! The earlier fault probes ended and held processes, which leaves the page cache whole: every byte a process
//! wrote stands, synced or not. A power cut also takes the bytes that were written and not yet synced, while a
//! name made durable by a later sync of anything on the same volume stands. This host gives no way to cut power,
//! so the test builds the state on the disk from the daemon's own record: `strace` follows the daemon from its
//! first start on a fresh data root and writes each of its calls that writes, syncs or renames a file; a memory is
//! written through the test seeder; the daemon is ended with SIGKILL; and each file under the data root that
//! the record shows written and never synced, under any name it had, is left a name with no bytes. Every other
//! file keeps all the bytes the daemon wrote, which is the best a cut leaves them. The data root is new and the
//! record covers the daemon's whole life, so a file the daemon never synced held nothing durable before it
//! either.
//!
//! What the test holds: the daemon that starts on that state serves the memory whose write was acknowledged
//! before the cut, as `content` to a Read and as a result of a `complete` Find. The Read is sent again while it
//! answers `unavailable`, until 30 s behind the Bind. The control is the same steps with no byte taken, and a third
//! test empties the lease file of each store, and leaves a run record of no bytes, as a cut
//! left them for a build that named them with no sync. At the commit that added this file the test failed: the
//! files never synced are the log, the two SQLite shared-memory files, which SQLite makes again, and the lease
//! file of each store, whose epoch the `lease` crate writes with no sync; the memory store's open reads that
//! epoch under a shared lease, and the kernel store's open reads it at its first acquisition, each before it has
//! the floor from its database that `FileLeaseStore::acquire_above` recovers an empty file with, so each store's
//! open fails at this start and at every later one, `status` reads `running` and `healthy`, and every Find and
//! Read answers `unavailable`.
//!
//! The test needs `strace` on the `PATH`; where it is missing the test fails and says so. Like the lifecycle
//! tests that start the binary, this file compiles for Linux on x86-64 with glibc alone. Found by the outside
//! seat `outside-attack-faults` (h83) of the portable memory interface campaign; its commands and figures stand
//! in its finding `OUTSIDE-attack-empty-lease-file-behind-a-power-cut`.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use host_runtime::model_execution::subprocess::group_registry::StateRoot;
use rustix::io::Errno;
use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};
use serde_json::{Value, json};
use support::gateway_process::{GatewayProcess, bind, find, handle_of, read, seeding_command};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-h83";

/// How long the test repeats a request that a daemon answers while it opens its stores.
const STORES: Duration = Duration::from_secs(30);

/// A data root, a development payload and the commands of this crate's binary over them.
struct Build {
    scratch: tempfile::TempDir,
    /// The `strace` that follows the daemon of the first start, until that daemon ends.
    tracer: Option<Child>,
    /// The lifecycle record of the daemon that `end_daemon` ended last, which stands until the next daemon's.
    ended: Option<Value>,
}

impl Build {
    fn new() -> Self {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        Self {
            scratch,
            tracer: None,
            ended: None,
        }
    }

    fn data_root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }

    fn record(&self) -> PathBuf {
        self.scratch.path().join("calls.strace")
    }

    /// `program` with `args` under the data root and nothing else of the test's environment.
    fn command(&self, program: &Path, args: &[&str]) -> Command {
        let mut command = Command::new(program);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", self.data_root())
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            // The outside seat h453: the history of operations follows the process.
            .envs(std::env::var_os(op_history::VARIABLE).map(|file| (op_history::VARIABLE, file)));
        command
    }

    fn host(&self, args: &[&str]) -> Command {
        self.command(Path::new(BIN), args)
    }

    /// The daemon's first start, with `strace` on the command and on every process it starts. The record takes
    /// each call that writes a descriptor, syncs one or renames a file, with the descriptor's path beside it.
    fn start_recorded(&mut self) {
        let strace = std::env::var_os("PATH")
            .and_then(|path| {
                std::env::split_paths(&path)
                    .map(|directory| directory.join("strace"))
                    .find(|candidate| candidate.is_file())
            })
            .expect("the test needs `strace` on the PATH");
        let payload = self.scratch.path().join("payload");
        let record = self.record();
        let answer = self.scratch.path().join("start.json");
        let calls = "trace=write,pwrite64,writev,pwritev,pwritev2,fsync,fdatasync,rename,renameat,renameat2";
        let mut args = vec!["-f", "-y", "-qq", "-e", calls, "-e", "signal=none", "-o"];
        args.extend([
            record.to_str().expect("UTF-8"),
            BIN,
            "start",
            "--payload-dir",
        ]);
        args.push(payload.to_str().expect("UTF-8"));
        let tracer = (self.command(&strace, &args))
            .stdin(Stdio::null())
            .stdout(std::fs::File::create(&answer).expect("the start's answer file"))
            .stderr(Stdio::null())
            .spawn()
            .expect("strace starts");
        self.tracer = Some(tracer);
        let began = Instant::now();
        loop {
            let said = std::fs::read(&answer).unwrap_or_default();
            if let Ok(record) = serde_json::from_slice::<Value>(&said) {
                assert_eq!(record["state"], "running", "the first start: {record}");
                return;
            }
            assert!(
                began.elapsed() < Duration::from_secs(60),
                "`strace` gave no answer of the start; it needs leave to trace a child of its own"
            );
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// A start with no tracer, as an operator starts the daemon behind the cut.
    fn start(&self) -> Value {
        let payload = self.scratch.path().join("payload");
        let args = ["start", "--payload-dir", payload.to_str().expect("UTF-8")];
        let output = (self.host(&args).stdin(Stdio::null()).output()).expect("the start runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    fn lifecycle_record(&self) -> Option<Value> {
        let path = self.data_root().join("eidnara/run/host-lifecycle.json");
        serde_json::from_slice(&std::fs::read(path).ok()?).ok()
    }

    /// One put through the test seeder: the head it printed.
    fn seed(&self, name: &str, summary: &str) -> Value {
        let marker = self.data_root().join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
        let memory = json!({"category": "DECISION", "summary": summary, "rationale": "because",
            "source_kind": "user", "lineage": name});
        let statement =
            json!({"workspace": WORKSPACE, "write": {"put": {"name": name, "memory": memory}}});
        // The start answers ahead of the stores' open, and a put is answered `store_starting` until then. The
        // same statement sent again replays the first.
        // Made ahead of the clock, since the first use of the seeder in a process builds it.
        let mut seeding = seeding_command(&self.data_root(), &statement.to_string());
        let began = Instant::now();
        let output = loop {
            let output = seeding.output().expect("the test seeder runs");
            let said = String::from_utf8_lossy(&output.stderr);
            if !said.contains("store_starting") || began.elapsed() >= STORES {
                break output;
            }
            thread::sleep(Duration::from_millis(250));
        };
        assert!(output.status.success(), "the test seeder: {output:?}");
        serde_json::from_slice(&output.stdout).expect("the head the test seeder printed")
    }

    /// Ends the daemon as a cut ends it, with no step of its own, and waits until it and its tracer are gone, for
    /// ten seconds each. The answer is whether the
    /// kill ended the daemon and the tracer ended by itself with success, and so wrote a whole record.
    fn end_daemon(&mut self) -> bool {
        let killed = self.kill_recorded_daemon();
        let Some(mut tracer) = self.tracer.take() else {
            return killed;
        };
        let began = Instant::now();
        while began.elapsed() < Duration::from_secs(10) {
            match tracer.try_wait() {
                Ok(Some(status)) => return killed && status.success(),
                Ok(None) => thread::sleep(Duration::from_millis(20)),
                Err(_) => break,
            }
        }
        // The end of the tracer lets go of a daemon that still runs.
        let _ = tracer.kill();
        let _ = tracer.wait();
        self.kill_recorded_daemon();
        false
    }

    /// Kills the daemon that the lifecycle record names, unless it is the one ended before, and says whether a kill
    /// ended it. The process is held by a descriptor ahead of the check that it runs this crate's binary under this
    /// test's data root, so the signal reaches the process checked, and no daemon of another test. Only a process seen
    /// to be gone, or to be another one, counts as ended: behind any other answer the next call looks again.
    fn kill_recorded_daemon(&mut self) -> bool {
        let record = self.lifecycle_record();
        if record.is_none() || record == self.ended {
            return false;
        }
        let pid = (record.as_ref())
            .and_then(|record| i32::try_from(record["pid"].as_u64()?).ok())
            .and_then(Pid::from_raw);
        let Some(pid) = pid else {
            return false;
        };
        let daemon = match pidfd_open(pid, PidfdFlags::empty()) {
            Ok(daemon) => daemon,
            Err(error) => {
                if error == Errno::SRCH {
                    self.ended = record;
                }
                return false;
            }
        };
        let process = PathBuf::from(format!("/proc/{}", pid.as_raw_nonzero()));
        let ours = std::fs::canonicalize(BIN).expect("this crate's binary");
        let root = self.data_root();
        // The daemon holds the locks of its data root open from its first step to its last.
        let runs = || -> std::io::Result<bool> {
            Ok(std::fs::read_link(process.join("exe"))? == ours
                && (std::fs::read_dir(process.join("fd"))?.flatten())
                    .filter_map(|file| std::fs::read_link(file.path()).ok())
                    .any(|path| path.starts_with(&root)))
        };
        let (began, mut killed) = (Instant::now(), false);
        while began.elapsed() < Duration::from_secs(10) {
            match runs() {
                Ok(true) => killed |= pidfd_send_signal(&daemon, Signal::KILL).is_ok(),
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {}
                _ => {
                    self.ended = record;
                    return killed;
                }
            }
            thread::sleep(Duration::from_millis(20));
        }
        false
    }

    /// The files under the data root that the record shows written and never synced, and that stand now.
    fn never_synced(&self) -> Vec<PathBuf> {
        let record =
            std::fs::read_to_string(self.record()).expect("the record of the daemon's calls");
        let (written, synced) = written_and_synced(&record);
        assert!(
            synced
                .iter()
                .any(|path| path.ends_with("/kernel.sqlite-wal")),
            "the record holds no sync of the kernel store's log, so it does not cover the daemon"
        );
        let root = self.data_root();
        (written.difference(&synced).map(PathBuf::from))
            .filter(|path| path.starts_with(&root) && path.is_file())
            .collect()
    }

    /// The one lease file of each store, the memory store's and the kernel store's, each with its epoch in it.
    fn lease_files(&self) -> Vec<PathBuf> {
        ["eidnara/context", "eidnara/context/kernel/leases"]
            .map(|directory| {
                let mut leases: Vec<_> = std::fs::read_dir(self.data_root().join(directory))
                    .expect("a store's directory")
                    .map(|entry| entry.expect("a directory entry").path())
                    .filter(|path| path.extension().is_some_and(|end| end == "lease"))
                    .collect();
                assert_eq!(
                    leases.len(),
                    1,
                    "the lease files of {directory}: {leases:?}"
                );
                let lease = leases.remove(0);
                assert_eq!(std::fs::read(&lease).expect("a lease file").len(), 20);
                lease
            })
            .to_vec()
    }

    fn log(&self) -> String {
        let log = self.data_root().join(".eidnara-coordination/eidnara.log");
        String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).into_owned()
    }
}

impl Drop for Build {
    /// Leaves no daemon behind a failed assertion.
    fn drop(&mut self) {
        self.end_daemon();
    }
}

/// Each call of the record without its process id, at the place where it returned. `strace` writes a call that
/// another thread's call interrupts as an `<unfinished ...>` line and a `<... resumed>` line of the same process. A
/// call that the daemon's end cut short comes last and has no result.
fn calls(record: &str) -> Vec<String> {
    let (mut calls, mut unfinished) = (Vec::new(), BTreeMap::new());
    for (process, call) in record.lines().filter_map(|line| line.split_once(' ')) {
        let call = call.trim();
        if let Some(begun) = call.strip_suffix("<unfinished ...>") {
            unfinished.insert(process, begun.trim_end().to_owned());
        } else if let Some((_, rest)) = call
            .strip_prefix("<... ")
            .and_then(|resumed| resumed.split_once(" resumed>"))
        {
            calls.push(unfinished.remove(process).unwrap_or_default() + rest);
        } else {
            calls.push(call.to_owned());
        }
    }
    calls.extend(unfinished.into_values());
    calls
}

/// The files the record shows written, and those it shows synced with success. A file takes both across a rename,
/// and the file that stood under the new name is gone with its own. A write behind a file's sync does not take the
/// sync back: the cut takes whole files alone. A file removed and made again takes the marks its name had, and
/// a file whose directory is renamed keeps them under the old name, so the cut misses it.
fn written_and_synced(record: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut written, mut synced) = (BTreeSet::new(), BTreeSet::new());
    for call in calls(record) {
        if let Some((from, to)) = rename_of(&call) {
            for files in [&mut written, &mut synced] {
                if files.remove(&from) {
                    files.insert(to.clone());
                } else {
                    files.remove(&to);
                }
            }
        } else if let Some((name, path)) = call_of(&call) {
            match name {
                "fsync" | "fdatasync" if call.ends_with(" = 0") => synced.insert(path.to_owned()),
                "fsync" | "fdatasync" => false,
                _ => written.insert(path.to_owned()),
            };
        }
    }
    (written, synced)
}

/// The call's name and its descriptor's path, of a call such as `fsync(7</root/store.db-wal>) = 0`.
fn call_of(call: &str) -> Option<(&str, &str)> {
    let (name, rest) = call.split_once('(')?;
    let rest = rest.trim_start_matches(|digit: char| digit.is_ascii_digit());
    Some((name, rest.strip_prefix('<')?.split_once('>')?.0))
}

/// The two paths of a rename that succeeded, such as
/// `renameat(9</root/run>, ".connection.json.tmp", 9</root/run>, "connection.json") = 0`. A name that is not
/// absolute stands under its directory descriptor's path; a plain `rename` of such a name gives none.
fn rename_of(call: &str) -> Option<(String, String)> {
    let (name, rest) = call.strip_suffix(" = 0")?.split_once('(')?;
    if !["rename", "renameat", "renameat2"].contains(&name) {
        return None;
    }
    let mut parts = rest.split('"');
    let (before, from, between, to) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    let under = |directory: &str, entry: &str| {
        if entry.starts_with('/') {
            return Some(entry.to_owned());
        }
        let directory = directory.split_once('<')?.1.split_once('>')?.0;
        Some(format!("{}/{entry}", directory.trim_end_matches('/')))
    };
    Some((under(before, from)?, under(between, to)?))
}

/// What the cut takes from a record whose calls interrupt each other: a sync that failed or never returned holds
/// nothing, a rename in two lines carries the sync of the file it names, and a file renamed over a synced one
/// brings no sync of its own.
#[test]
fn a_record_gives_each_file_its_own_writes_and_syncs() {
    let record = r#"
7 write(3</d/.lease.tmp>, "0", 1) = 1
7 fsync(3</d/.lease.tmp>) = 0
7 renameat2(AT_FDCWD</>, "/d/.lease.tmp", AT_FDCWD</>, "/d/lease", RENAME_NOREPLACE <unfinished ...>
8 write(4</d/failed>, "0", 1) = 1
7 <... renameat2 resumed>) = 0
7 write(3</d/lease>, "1", 1) = 1
8 fsync(4</d/failed>) = -1 EIO (Input/output error)
8 write(5</d/split>, "0", 1) = 1
8 fsync(5</d/split> <unfinished ...>
7 write(6</d/config>, "0", 1) = 1
8 <... fsync resumed>)              = 0
7 fsync(6</d/config>) = 0
7 write(6</d/.config.tmp>, "1", 1) = 1
7 rename("/d/.config.tmp", "/d/config") = 0
7 write(9</d/cut>, "0", 1) = 1
7 fsync(9</d/cut> <unfinished ...>
"#;
    let (written, synced) = written_and_synced(record);
    let cut: Vec<_> = written.difference(&synced).collect();
    assert_eq!(cut, ["/d/config", "/d/cut", "/d/failed"]);
}

/// The bytes the end of the first daemon takes from the files whose names stand.
enum Cut {
    Nothing,
    /// Each file the daemon wrote and never synced.
    NeverSynced,
    /// The lease file of each store and a model run's record, as a cut left them for a build that named them with no
    /// sync.
    EarlierBuild,
}

/// A first start, one acknowledged memory and the daemon's end; then the cut; then a start, a Bind, and the
/// memory's Read and Find.
fn the_memory_is_served_behind_the_daemons_end(cut: Cut) {
    let summary = "the lantern rests under the third stair";
    let mut build = Build::new();
    build.start_recorded();
    let head = build.seed("lantern", summary);
    let key = head["object_id"]
        .as_str()
        .expect("the memory's key")
        .to_owned();
    let revision = head["revision"].as_u64().expect("the memory's revision");
    assert!(
        build.end_daemon(),
        "no kill ended the daemon, or its tracer wrote no whole record"
    );

    let registry = StateRoot::resolve(Some(&build.data_root())).expect("the run registry");
    let run = registry.path().join("41999-00c0ffee00c0ffee");
    let taken = match cut {
        Cut::Nothing => Vec::new(),
        Cut::NeverSynced => {
            let taken = build.never_synced();
            let is_lease = |path: &PathBuf| path.extension().is_some_and(|end| end == "lease");
            assert!(
                !taken.is_empty() && !taken.iter().any(is_lease),
                "{taken:?}"
            );
            taken
        }
        Cut::EarlierBuild => [build.lease_files(), vec![run.clone()]].concat(),
    };
    for path in &taken {
        std::fs::write(path, b"").expect("a file left with no bytes");
    }

    let started = build.start();
    assert_eq!(
        started["state"], "running",
        "the start behind the daemon's end: {started}"
    );
    assert!(!run.exists(), "the start left the run's record of no bytes");
    let mut gateway = GatewayProcess::spawn(build.host(&["gateway"]));
    let handle = handle_of(&gateway.exchange(&bind("b-1", WORKSPACE)), "b-1");
    let (began, mut reads) = (Instant::now(), 0);
    let read = loop {
        reads += 1;
        let read = gateway.exchange(&read(&format!("r-{reads}"), &handle, &key, revision));
        if read["outcome"] != "unavailable" || began.elapsed() >= STORES {
            break read;
        }
        thread::sleep(Duration::from_millis(250));
    };
    let found = gateway.exchange(&find("f-1", &handle, "lantern stair"));
    let status = (build.host(&["status"]).stdin(Stdio::null()).output())
        .map(|output| serde_json::from_slice::<Value>(&output.stdout).unwrap_or(Value::Null))
        .unwrap_or(Value::Null);
    let said = format!(
        "left with no bytes: {taken:?}; `status` reads {}/{}; the daemon's log:\n{}",
        status["state"],
        status["reason"],
        build.log()
    );
    assert_eq!(read["outcome"], "content", "the Read {read}; {said}");
    assert_eq!(
        read["content"]["summary"], summary,
        "the Read {read}; {said}"
    );
    let complete = json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    assert_eq!(found["sources"], complete, "the Find {found}; {said}");
    let results = found["results"].as_array().cloned().unwrap_or_default();
    assert!(
        results.iter().any(|result| result["key"] == key.as_str()),
        "the Find {found}; {said}"
    );
}

/// The control: the daemon ends with no step of its own and every byte it wrote stands, as behind a kill.
#[test]
fn an_acknowledged_memory_is_served_behind_a_daemon_that_was_killed() {
    the_memory_is_served_behind_the_daemons_end(Cut::Nothing);
}

/// The cut: the bytes the daemon wrote and never synced are gone, and the names of their files stand.
#[test]
fn an_acknowledged_memory_is_served_behind_a_cut_that_took_the_bytes_never_synced() {
    the_memory_is_served_behind_the_daemons_end(Cut::NeverSynced);
}

/// What a cut left of the lease files and of a run's record of an earlier build. A daemon whose store refuses either
/// lease file answers `unavailable` at every start, and one whose sweep refuses the record does not start, whatever
/// this build syncs.
#[test]
fn an_acknowledged_memory_is_served_behind_two_lease_files_of_no_bytes() {
    the_memory_is_served_behind_the_daemons_end(Cut::EarlierBuild);
}
