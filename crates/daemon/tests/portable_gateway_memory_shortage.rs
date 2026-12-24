//! An outside seat's probe (h115, attack, faults): the shipped host's daemon in a moment in which the operating system
//! gives it no new memory, and what an end inside such a moment leaves.
//!
//! The moment is the daemon's soft `RLIMIT_AS`, lowered from outside to what the process holds plus a stated room and
//! lifted again: each `mmap`, `brk` and `mremap` that would pass the limit fails with `ENOMEM`, and what the process
//! holds keeps working, as on a host at its commit limit or under `ulimit -v`. The hard limit stays as it stands. The
//! earlier probes ran the same form for descriptors (`portable_gateway_descriptor_shortage.rs`) and for threads.
//!
//! What a daemon of this build maps in such a moment, read with `strace` on this host. A connect starts one thread,
//! which maps 12 KiB for its signal stack (the standard library's, for its stack-overflow message) and then two
//! regions of 95,825,920 bytes each for the connection's rings. Every 30 s the store's health sample walks the
//! artifact store on one new thread for each shard that holds an artifact, past the first and up to 63, and a
//! commit's publication starts up to 16 threads at once; each maps its 12 KiB. A Find and a Read of a bound gateway,
//! a Read of 400 KiB among them, map nothing.
//!
//! The four tests:
//!
//! - With room for the signal stacks and not for the rings (1 MiB), a Bind inside the moment answers `daemon_busy`,
//!   a gateway bound before it is served, and behind the moment the daemon gives all five connections and takes a
//!   commit. This passes: the refused rings cost the daemon nothing.
//! - With no room, a Bind inside the moment answers `daemon_busy` as well and the daemon lives. At the commit that
//!   added this file the test failed: the connection's thread starts on a stack the C library kept from an earlier
//!   thread, the standard library is refused the 12 KiB of its signal stack and ends the process (`failed to allocate
//!   an alternative stack`, then `failed to initiate panic`), so the Bind answers `daemon_unreachable` and every
//!   workspace loses its daemon. No allocation of the daemon's own is refused in this test, and the branch that
//!   answers a refused thread as a refused ring (`spawned.is_err()` in `crates/host-runtime/src/ring_transport.rs`) is
//!   never reached.
//! - With no room, a daemon at rest behind eight commits lives through 40 s. At the commit that added this file the
//!   test failed for the same cause, with no client, at the helper threads of the walk, whose own fallback for a
//!   helper that cannot be created (`regular_file_bytes_on_workers` in `crates/kernel/src/cas/ingest.rs`) is never
//!   reached either.
//! - What an end inside the moment leaves, which passes: the gateway bound before it answers its next Find
//!   `unavailable` and exits with 1, a new gateway's Bind answers `daemon_unreachable`, `start` answers `running`,
//!   a Find behind it is `complete` within [`SERVED_AGAIN_WITHIN`], and every memory whose write was acknowledged
//!   before the end reads as `content`.
//!
//! The prototype that follows this file on its branch keeps no signal stack for a thread
//! (`NO_SIGNAL_STACK_FOR_A_THREAD` in `crates/daemon/src/bin/eidnara_host/spawn.rs`); with it the four tests pass.
//!
//! ```text
//! cargo test --locked -p daemon --test portable_gateway_memory_shortage -- --test-threads 1
//! ```
//!
//! Like the lifecycle tests that start the binary, this file compiles for Linux on x86-64 with glibc alone, and the
//! binary takes its development payload on a debug build alone. Found by the outside seat `outside-attack-faults`
//! (h115) of the portable memory interface campaign; its sweeps and figures stand in its findings
//! `OUTSIDE-attack-signal-stack-refused-ends-the-daemon` and `OUTSIDE-attack-result`.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use rustix::process::{Pid, Resource, Rlimit, Signal, kill_process, prlimit, test_kill_process};
use serde_json::Value;
use support::gateway_process::{GatewayProcess, bind, find, gateway_command, handle_of, put, read};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// Room for some eighty signal stacks of 12 KiB and for no ring region of 91 MiB.
const ROOM_FOR_SIGNAL_STACKS_KIB: u64 = 1024;

/// Past the 30 s between two threads that a daemon at rest starts.
const AT_REST: Duration = Duration::from_secs(40);

/// Past the ten seconds for which the threads of the daemon's start stay.
const SETTLED: Duration = Duration::from_secs(15);

/// The bound on a `complete` Find behind the `start` that follows an end; on this host it came within 0.6 s in 15
/// rounds.
const SERVED_AGAIN_WITHIN: Duration = Duration::from_secs(15);

/// A shipped host with a daemon started on a data root of its own.
struct Host {
    scratch: tempfile::TempDir,
    data: PathBuf,
}

impl Host {
    fn start() -> Self {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        let data = std::fs::canonicalize(scratch.path().join("data")).expect("the data root");
        let host = Self { scratch, data };
        let started = host.start_daemon();
        assert_eq!(started["state"], "running", "start answered {started}");
        let marker = host.data.join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
        host
    }

    /// `start`, and the wait for the store's open behind it.
    fn start_daemon(&self) -> Value {
        let payload = self.scratch.path().join("payload");
        let started = self.run(&["start", "--payload-dir", payload.to_str().expect("UTF-8")]);
        let open = within(Duration::from_secs(60), || {
            let status = self.run(&["search", "status"]);
            status["kind"] == "status" && status["state"]["reason"] != "store_starting"
        });
        assert!(open, "the store did not open within 60 s of {started}");
        started
    }

    /// Runs a command of the host and returns its record.
    fn run(&self, args: &[&str]) -> Value {
        let output = Command::new(BIN)
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", &self.data)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .stdin(Stdio::null())
            .output()
            .expect("eidnara-host runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    fn daemon(&self) -> Pid {
        let record = std::fs::read(self.data.join("eidnara/run/host-lifecycle.json"));
        let record: Value =
            serde_json::from_slice(&record.expect("the lifecycle record")).expect("JSON");
        let pid = record["pid"].as_i64().expect("the daemon's process id");
        Pid::from_raw(i32::try_from(pid).expect("a process id")).expect("a process id")
    }

    /// Commits a memory of `summary` through the seeding mode and returns its key and revision, or `None` where the
    /// run was not acknowledged.
    fn commit(&self, summary: &str) -> Option<(String, u64)> {
        let output = gateway_command(&self.data, &["--seed", &put("ws", summary, summary)])
            .stdin(Stdio::null())
            .output()
            .expect("the seeding mode runs");
        if !output.status.success() {
            return None;
        }
        let written: Value = serde_json::from_slice(&output.stdout).ok()?;
        Some((
            written["object_id"].as_str()?.to_owned(),
            written["revision"].as_u64()?,
        ))
    }

    /// A gateway and the handle of its Bind, or the refusal's word.
    fn bound(&self) -> Result<(GatewayProcess, String), String> {
        let mut gateway = GatewayProcess::start(&self.data, &[]);
        let answer = gateway.exchange(&bind("b", "ws"));
        match answer["refusal"].as_str() {
            Some(refusal) => Err(refusal.to_owned()),
            None => Ok((gateway, handle_of(&answer, "b"))),
        }
    }

    /// What the daemon's log holds that is no line of a start at rest.
    fn said(&self) -> Vec<String> {
        let log = std::fs::read(self.data.join(".eidnara-coordination/eidnara.log"));
        let log = String::from_utf8_lossy(&log.unwrap_or_default()).into_owned();
        let at_rest = |line: &&str| {
            line.is_empty() || line.contains("gate closed") || line.contains("admission closed")
        };
        let lines = log.lines().filter(|line| !at_rest(line));
        lines.map(str::to_owned).collect()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.run(&["stop"]);
    }
}

/// Whether `condition` holds within `bound`, asked every 20 ms.
fn within(bound: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + bound;
    loop {
        if condition() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn lives(process: Pid) -> bool {
    test_kill_process(process).is_ok()
}

/// The address space `process` holds, in KiB, from the `VmSize` line of its status.
fn held_kib(process: Pid) -> u64 {
    let status = std::fs::read_to_string(format!("/proc/{}/status", process.as_raw_nonzero()))
        .expect("the process's status");
    let line = status.lines().find_map(|line| line.strip_prefix("VmSize:"));
    let kib = line.and_then(|line| line.split_whitespace().next());
    kib.and_then(|kib| kib.parse().ok()).expect("a VmSize line")
}

/// A process that gets no new memory past `room_kib` above `held_kib`. Dropping it lifts the limit, also behind a
/// failed assertion, so that the daemon can be stopped.
struct Shortage {
    process: Pid,
    whole: Rlimit,
}

impl Shortage {
    fn of(process: Pid, held_kib: u64, room_kib: u64) -> Self {
        let unlimited = Rlimit {
            current: None,
            maximum: None,
        };
        // The read of the limit as it stands: the daemon inherited the test's, which the shortage leaves as its hard
        // limit.
        let whole = prlimit(Some(process), Resource::As, unlimited).unwrap_or(unlimited);
        let short = Rlimit {
            current: Some((held_kib + room_kib) * 1024),
            maximum: whole.maximum,
        };
        prlimit(Some(process), Resource::As, short).expect("the limit lowers");
        Self { process, whole }
    }
}

impl Drop for Shortage {
    fn drop(&mut self) {
        // A daemon that has ended has no limit to lift.
        let _ = prlimit(Some(self.process), Resource::As, self.whole);
    }
}

/// The outcome of a Find's one source, and how many results it holds.
fn outcome(answer: &Value) -> (String, usize) {
    let word = answer["sources"][0]["outcome"].as_str().unwrap_or("none");
    let results = answer["results"].as_array().map_or(0, Vec::len);
    (word.to_owned(), results)
}

fn complete(results: usize) -> (String, usize) {
    ("complete".to_owned(), results)
}

#[test]
fn rings_refused_for_memory_are_answered_busy_and_cost_the_daemon_nothing() {
    let host = Host::start();
    let daemon = host.daemon();
    host.commit("harbor crane").expect("a commit at rest");
    let (mut reader, handle) = host.bound().expect("a Bind at rest");
    assert_eq!(
        outcome(&reader.exchange(&find("f0", &handle, "harbor"))),
        complete(1)
    );

    let shortage = Shortage::of(daemon, held_kib(daemon), ROOM_FOR_SIGNAL_STACKS_KIB);
    let inside: Vec<_> = (0..6).map(|_| host.bound().err()).collect();
    let served = outcome(&reader.exchange(&find("f1", &handle, "harbor")));
    let status = host.run(&["status"]);
    let lived = lives(daemon);
    drop(shortage);

    assert!(
        lived,
        "the daemon ended inside the shortage; it said {:?}",
        host.said()
    );
    assert_eq!(
        inside,
        vec![Some("daemon_busy".to_owned()); 6],
        "six Binds inside the shortage"
    );
    assert_eq!(
        served,
        complete(1),
        "the gateway bound before the shortage, inside it"
    );
    assert_eq!(
        status["state"], "running",
        "status inside the shortage: {status}"
    );

    // Behind the shortage the daemon gives every connection it has: the reader's and four more.
    let more: Vec<_> = (0..4).map(|_| host.bound()).collect();
    for bound in more {
        let (mut gateway, handle) = bound.expect("a Bind behind the shortage");
        assert_eq!(
            outcome(&gateway.exchange(&find("f2", &handle, "harbor"))),
            complete(1)
        );
    }
    // The four gateways are ended by now, and the daemon releases a closed connection a moment behind its close.
    let mut written = None;
    let committed = within(Duration::from_secs(5), || {
        written = host.commit("harbor pilot");
        written.is_some()
    });
    assert!(
        committed,
        "no commit was acknowledged within 5 s behind the shortage"
    );
    let (key, revision) = written.expect("an acknowledged commit");
    let content = reader.exchange(&read("r", &handle, &key, revision));
    assert!(
        content.get("content").is_some(),
        "the commit behind the shortage reads as {content}"
    );
    assert_eq!(host.daemon(), daemon, "the daemon was started again");
}

#[test]
fn a_connect_with_no_room_for_its_threads_signal_stack_is_answered_busy_and_the_daemon_lives() {
    let host = Host::start();
    let daemon = host.daemon();
    host.commit("harbor crane").expect("a commit at rest");
    let (mut reader, handle) = host.bound().expect("a Bind at rest");

    // The threads of the daemon's start and of the commit's publication end within ten seconds, and each gives back
    // the 12 KiB of its signal stack: a limit read ahead of that would leave the connection's thread room.
    std::thread::sleep(SETTLED);
    let held = held_kib(daemon);
    let shortage = Shortage::of(daemon, held, 0);
    let inside = host.bound().err();
    // The process's end follows the Bind's answer by a moment.
    let ended = within(Duration::from_secs(2), || !lives(daemon));
    drop(shortage);

    assert!(
        !ended,
        "one Bind inside a shortage with no room, at {held} KiB held, ended the daemon; the Bind answered {inside:?} \
         and the daemon said {:?}",
        host.said()
    );
    assert_eq!(
        inside.as_deref(),
        Some("daemon_busy"),
        "the Bind inside the shortage"
    );
    assert_eq!(
        outcome(&reader.exchange(&find("f", &handle, "harbor"))),
        complete(1)
    );
}

#[test]
fn a_daemon_at_rest_lives_through_the_walk_of_its_artifacts_in_a_shortage_with_no_room() {
    let host = Host::start();
    let daemon = host.daemon();
    // Eight memories leave artifacts in more than one of the store's 256 shards, so that the walk of the store's
    // health sample, every 30 s, starts a helper thread for each shard past the first (up to 63).
    for number in 0..8 {
        host.commit(&format!("harbor ledger {number}"))
            .expect("a commit at rest");
    }
    // The threads of the daemon's start and of the commits' publication end within ten seconds, and each gives back
    // the 12 KiB of its signal stack: a limit read ahead of that would leave the daemon room.
    std::thread::sleep(SETTLED);
    let held = held_kib(daemon);
    let shortage = Shortage::of(daemon, held, 0);
    let began = Instant::now();
    let ended = within(AT_REST, || !lives(daemon));
    let after = began.elapsed();
    drop(shortage);
    assert!(
        !ended,
        "a daemon at rest, with no client, ended {after:?} into a shortage with no room at {held} KiB held; it said \
         {:?}",
        host.said()
    );
}

#[test]
fn an_end_inside_a_shortage_leaves_every_acknowledged_write_and_a_daemon_that_starts() {
    let host = Host::start();
    let daemon = host.daemon();
    let mut acknowledged: Vec<_> = ["harbor crane", "harbor pilot", "harbor tug"]
        .iter()
        .map(|summary| host.commit(summary).expect("a commit at rest"))
        .collect();
    let (mut reader, handle) = host.bound().expect("a Bind at rest");
    assert_eq!(
        outcome(&reader.exchange(&find("f0", &handle, "harbor"))),
        complete(3)
    );

    // A writer commits one memory after another across the end; each acknowledged write is kept.
    let stop = std::sync::atomic::AtomicBool::new(false);
    let ended = std::thread::scope(|scope| {
        let writer = scope.spawn(|| {
            let mut written = Vec::new();
            let mut number = 0;
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                number += 1;
                written.extend(host.commit(&format!("harbor ledger {number}")));
            }
            written
        });
        std::thread::sleep(Duration::from_millis(500));
        let shortage = Shortage::of(daemon, held_kib(daemon), 0);
        // Today the writer's next connect ends the daemon; a daemon that outlives it is ended as an abort ends one.
        std::thread::sleep(Duration::from_millis(200));
        let _ = kill_process(daemon, Signal::ABORT);
        let ended = within(Duration::from_secs(5), || !lives(daemon));
        drop(shortage);
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        acknowledged.extend(writer.join().expect("the writer"));
        ended
    });
    assert!(ended, "the daemon did not end within 5 s of SIGABRT");

    // The bound gateway answers its next Find as a lost store answers and exits; a new one finds no daemon.
    assert_eq!(
        outcome(&reader.exchange(&find("f1", &handle, "harbor"))),
        ("unavailable".to_owned(), 0),
        "the bound gateway's Find behind the daemon's end"
    );
    let exit = reader.wait_for_exit("the gateway did not exit behind its lost daemon");
    assert_eq!(
        exit.code(),
        Some(1),
        "the gateway's exit behind its lost daemon"
    );
    assert_eq!(
        host.bound().err().as_deref(),
        Some("daemon_unreachable"),
        "a Bind with no daemon"
    );

    let began = Instant::now();
    let started = host.start_daemon();
    assert_eq!(
        started["state"], "running",
        "start behind the end answered {started}"
    );
    let mut gateway = None;
    let served = within(SERVED_AGAIN_WITHIN, || {
        let Ok((mut bound, handle)) = host.bound() else {
            return false;
        };
        let found = outcome(&bound.exchange(&find("f2", &handle, "harbor")));
        gateway = Some((bound, handle));
        found.0 == "complete" && found.1 >= 3
    });
    assert!(
        served,
        "no complete Find within {SERVED_AGAIN_WITHIN:?} of the start; the daemon said {:?}",
        host.said()
    );
    println!(
        "a complete Find {:?} behind the start's begin; {} acknowledged writes",
        began.elapsed(),
        acknowledged.len()
    );
    let (mut gateway, handle) = gateway.expect("a bound gateway");
    for (number, (key, revision)) in acknowledged.iter().enumerate() {
        let answer = gateway.exchange(&read(&format!("r{number}"), &handle, key, *revision));
        assert!(
            answer.get("content").is_some(),
            "the acknowledged write {key} at revision {revision} reads as {answer} behind the end"
        );
    }
}
