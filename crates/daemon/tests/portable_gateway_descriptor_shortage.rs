//! The shipped host's source publication behind eight seconds in which the operating system gives the daemon no new
//! descriptor.
//!
//! The daemon publishes each committed memory's sources into its artifact store from a loop of its own. An ingest of
//! that loop inside the shortage is refused at the create of its temporary file, having written nothing, and behind
//! the shortage the loop publishes the memory it was refused and every later one. A store that latches at the
//! refusal publishes none of them until the daemon is started again.
//!
//! The shortage is the daemon's soft `RLIMIT_NOFILE`, lowered from outside to the lowest number the process does not
//! hold: each call that needs a new descriptor fails with `EMFILE`, and what it holds keeps working. A lowered hard
//! limit and a full table of the system (`ENFILE`) are left out.
//!
//! Found by the outside seat `outside-attack-faults` (h50) of the portable memory interface campaign.
//!
//! The file also holds the daemon to the descriptor table it starts with. Linux gives a process whose parent holds its
//! descriptors low a table of 64, doubles it at the first descriptor past its end, and where threads share the table
//! holds the call that opens that descriptor for an RCU grace period. One of the daemon's first three connections opens
//! such a descriptor, so the daemon grows its table in its start: as the first act of its process, while it is one
//! thread, to 1,024 slots or to those that its soft limit on open files takes, and once more behind the raise of a soft
//! limit below what it needs, with the runtime's threads still to start. The kernel reports the table's size as
//! `FDSize` in `/proc/<pid>/status`. The tests' fixture daemon raises no limit: it makes the first reservation alone
//! and is held to that table, and to a start that goes on where the reservation is refused. Found by the outside seat
//! `outside-explore-system` (h102) of the same campaign.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::os::fd::AsRawFd as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use rustix::process::{Pid, Resource, Rlimit, getrlimit, prlimit};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use support::direct_host::{
    FixtureProcess, Launch, under_descriptor_limit, under_descriptor_limits,
};
use support::gateway_process::{GatewayProcess, bind, gateway_command, handle_of, put};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// Past the five seconds the daemon's loop idles between two slices, so that a slice runs inside the shortage.
const SHORTAGE: Duration = Duration::from_secs(8);

/// The bound on publication, at rest and behind the shortage.
const PUBLISHED_WITHIN: Duration = Duration::from_secs(30);

/// The limits on open files that a shell sets ahead of the host, which its daemon inherits.
#[derive(Clone, Copy, Debug)]
struct Limit {
    /// The soft limit, which the daemon raises where it is below what the daemon needs.
    soft: u64,
    /// The hard limit, which the daemon cannot raise; the test's own where the shell sets none.
    hard: Option<u64>,
}

impl Limit {
    /// A soft limit under the test's own hard limit.
    const fn soft(soft: u64) -> Self {
        Self { soft, hard: None }
    }

    /// A soft limit under a hard limit that the shell lowers to `hard`.
    const fn under(soft: u64, hard: u64) -> Self {
        let hard = Some(hard);
        Self { soft, hard }
    }
}

/// A shipped host with a daemon started on a data root of its own.
struct Host {
    _scratch: tempfile::TempDir,
    data: PathBuf,
}

impl Host {
    fn start() -> Self {
        Self::start_under(None)
    }

    /// A host whose `start` runs under `limit` on open files.
    fn start_under(limit: Option<Limit>) -> Self {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        let data = std::fs::canonicalize(scratch.path().join("data")).expect("the data root");
        let host = Self {
            _scratch: scratch,
            data,
        };
        let payload = payload.to_str().expect("a UTF-8 path");
        let started = host.run_under(limit, &["start", "--payload-dir", payload]);
        assert_eq!(started["state"], "running", "start answered {started}");
        let open = within(Duration::from_secs(60), || {
            let status = host.run(&["search", "status"]);
            status["kind"] == "status" && status["state"]["reason"] != "store_starting"
        });
        assert!(open, "the store did not open within 60 s of the start");
        let marker = host.data.join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
        host
    }

    /// Runs a command of the host and returns its record.
    fn run(&self, args: &[&str]) -> Value {
        self.run_under(None, args)
    }

    /// [`Self::run`] under `limit` on open files.
    fn run_under(&self, limit: Option<Limit>, args: &[&str]) -> Value {
        let mut command = match limit {
            None => Command::new(BIN),
            Some(Limit { soft, hard }) => under_descriptor_limits(soft, hard, Path::new(BIN)),
        };
        let output = command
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

    /// Commits a memory of `summary`.
    fn commit(&self, summary: &str) {
        let output = gateway_command(&self.data, &["--seed", &put("ws", summary, summary)])
            .stdin(Stdio::null())
            .output()
            .expect("the seeding mode runs");
        assert!(output.status.success(), "{summary}: {output:?}");
    }

    /// The test counts `text` as published when a live `canonical_claims` source descriptor cites evidence whose artifact
    /// digest matches the SHA-256 digest of `text`.
    fn published(&self, text: &str) -> bool {
        let kernel = rusqlite::Connection::open_with_flags(
            self.data.join("eidnara/context/kernel/kernel.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .expect("the kernel's database opens");
        let query = "SELECT EXISTS(SELECT 1 FROM observations o
            JOIN object_registry r ON r.object_id=o.object_id
            JOIN evidence_meta e ON e.evidence_id=o.evidence_id
            WHERE o.observation_kind='source_descriptor' AND r.source_kind='canonical_claims'
                AND o.invalidated_commit_seq IS NULL AND e.artifact_digest=?1)";
        let digest = format!("{:x}", Sha256::digest(text));
        kernel
            .query_row(query, [digest], |row| row.get(0))
            .expect("the source descriptors are read")
    }

    /// The daemon's log lines about the publication of sources.
    fn said(&self) -> Vec<String> {
        let log = std::fs::read(self.data.join(".eidnara-coordination/eidnara.log"));
        let log = String::from_utf8_lossy(&log.expect("the daemon's log")).into_owned();
        let lines = log.lines().filter(|line| line.contains("claim sources"));
        lines.map(str::to_owned).collect()
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.run(&["stop"]);
    }
}

/// Whether `condition` holds within `bound`, asked every 100 ms.
fn within(bound: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + bound;
    loop {
        if condition() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// A process that gets no new descriptor. Dropping it raises the limit back, also behind a failed assertion, so that
/// the daemon can be stopped.
struct Shortage {
    process: Pid,
    whole: Rlimit,
}

impl Shortage {
    fn of(process: Pid) -> Self {
        let descriptors = PathBuf::from(format!("/proc/{}/fd", process.as_raw_nonzero()));
        let held = |number: &u64| descriptors.join(number.to_string()).exists();
        let short = Rlimit {
            current: (0..).find(|number| !held(number)),
            // The daemon inherited the test's hard limit, which the shortage leaves as it stands.
            maximum: getrlimit(Resource::Nofile).maximum,
        };
        let whole = prlimit(Some(process), Resource::Nofile, short).expect("the limit lowers");
        Self { process, whole }
    }
}

impl Drop for Shortage {
    fn drop(&mut self) {
        // A daemon that has ended has no limit to raise.
        let _ = prlimit(Some(self.process), Resource::Nofile, self.whole);
    }
}

#[test]
fn sources_committed_around_a_descriptor_shortage_are_published_without_a_restart() {
    let host = Host::start();
    let daemon = host.daemon();
    host.commit("at rest");
    assert!(
        within(PUBLISHED_WITHIN, || host.published("at rest")),
        "at rest the daemon publishes a memory's sources"
    );

    // A slice may publish the memory between its commit and the shortage; such an attempt shows nothing.
    let ahead = (1..=5)
        .map(|attempt| format!("right ahead of shortage {attempt}"))
        .find(|summary| {
            let before = host.said().len();
            host.commit(summary);
            // The daemon closes the descriptors of the commit's connection behind the exit of its process; a limit set
            // above them would leave them free.
            std::thread::sleep(Duration::from_millis(100));
            let shortage = Shortage::of(daemon);
            std::thread::sleep(SHORTAGE);
            let refused = |line: &String| line.contains("IngestionFailClosed");
            let missed = host.said()[before..].iter().any(refused) && !host.published(summary);
            drop(shortage);
            assert!(
                missed || within(PUBLISHED_WITHIN, || host.published(summary)),
                "{summary}: neither refused inside its shortage nor published behind it; the daemon said {:?}",
                host.said()
            );
            missed
        })
        .expect("no slice was refused inside a shortage that began ahead of its publication");

    let ended = Instant::now();
    host.commit("behind the shortage");
    let bound = PUBLISHED_WITHIN.saturating_sub(ended.elapsed());
    let caught_up = within(bound, || {
        host.published(&ahead) && host.published("behind the shortage")
    });
    assert!(
        caught_up,
        "{PUBLISHED_WITHIN:?} behind a shortage of {SHORTAGE:?}: {ahead:?} published {}, the memory committed behind \
         it published {}; the daemon said {:?}",
        host.published(&ahead),
        host.published("behind the shortage"),
        host.said()
    );
    assert_eq!(host.daemon(), daemon, "the daemon was started again");
}

/// The size of `process`'s descriptor table, as the kernel reports it.
fn table_slots(process: Pid) -> u64 {
    let status = std::fs::read_to_string(format!("/proc/{}/status", process.as_raw_nonzero()));
    let status = status.expect("the process's status");
    let slots = status.lines().find_map(|line| line.strip_prefix("FDSize:"));
    slots
        .and_then(|slots| slots.trim().parse().ok())
        .expect("the table's size")
}

/// The daemon starts with a table of 1,024 descriptors, above what it holds with every connection it admits taken
/// and each of the 256 shard directories of its artifact store open. Three bound gateways, whose connections take
/// the daemon past the 64 descriptors a process starts with, leave the table as it was: no call of their Binds waited
/// for the table to grow. A daemon that grows no table starts with 64 and fails the first assertion, as does one that
/// takes the whole of a higher limit.
#[test]
fn a_daemon_starts_with_a_descriptor_table_that_its_third_connection_does_not_grow() {
    // Only a limit above 1,024 tells a table of 1,024 from one of the whole limit.
    let host = Host::start_under(Some(Limit::soft(2048)));
    let daemon = host.daemon();
    let started_with = table_slots(daemon);
    assert_eq!(
        started_with, 1024,
        "the daemon started with a table of {started_with} descriptors"
    );

    let gateways: Vec<GatewayProcess> = (0..3)
        .map(|place| {
            let mut gateway = GatewayProcess::start(&host.data, &[]);
            let request = format!("b-{place}");
            let answer = gateway.exchange(&bind(&request, &format!("ws-{place}")));
            handle_of(&answer, &request);
            gateway
        })
        .collect();
    let held = std::fs::read_dir(format!("/proc/{}/fd", daemon.as_raw_nonzero()))
        .expect("the daemon's descriptors")
        .count();
    assert!(
        held > 64,
        "three connections left the daemon at {held} descriptors, inside the table a process starts with"
    );
    assert_eq!(table_slots(daemon), started_with, "the table grew");
    drop(gateways);
}

/// Starts a daemon under the limits of each row and holds it to the row's table. The slot that the daemon asked for
/// first, the last of the soft limit it was started under, is closed again.
fn starts_with_the_table(rows: &[(Limit, u64)]) {
    for &(limit, slots) in rows {
        let host = Host::start_under(Some(limit));
        let daemon = host.daemon();
        let started_with = table_slots(daemon);
        assert_eq!(started_with, slots, "under {limit:?}");
        let last = format!("/proc/{}/fd/{}", daemon.as_raw_nonzero(), limit.soft - 1);
        let read = std::fs::symlink_metadata(&last).map_err(|error| error.kind());
        assert!(
            matches!(read, Err(std::io::ErrorKind::NotFound)),
            "the daemon holds {last}: {read:?}"
        );
    }
}

/// The daemon starts with the table that covers a limit on open files below 1,024 that it cannot raise, the soft limit
/// and the hard one alike: the power of two at or above the limit, 256 for a limit of 256 and 512 for one of 257. A
/// start that asked for a descriptor past the limit would be refused it and leave the table at 64, and one that asked
/// for the last but one would leave it at 256 under 257.
#[test]
fn a_daemon_under_a_lower_descriptor_limit_starts_with_a_table_of_that_limit() {
    starts_with_the_table(&[(Limit::under(256, 256), 256), (Limit::under(257, 257), 512)]);
}

/// A daemon that raises its soft limit starts with the table that covers the raised one. It raises a soft limit of 256
/// to the descriptors it needs for every connection it admits, or as far as its hard limit lets it, and reserves again:
/// 512 slots under a hard limit of 400, and 1,024 under one of 600 and under the test's own. A daemon that reserves
/// under the limit it was started with alone keeps 256 slots in every row and doubles them while it serves; one that
/// reserves again only where the raise reached what it needs keeps them under 400 and 600, and one that does so only
/// above a limit of 512 keeps them under 400. The 600 stand above 512, the last limit that a table of 512 slots
/// covers, and below what the daemon needs, so that its raise falls short.
#[test]
fn a_daemon_that_raises_a_lower_descriptor_limit_starts_with_the_table_of_the_raised_limit() {
    let needed = host_runtime::OpenFiles::read(&host_runtime::HostLimits::default()).needed;
    assert!(needed > 600, "the daemon needs {needed} descriptors");
    starts_with_the_table(&[
        (Limit::under(256, 400), 512),
        (Limit::under(256, 600), 1024),
        (Limit::soft(256), 1024),
    ]);
}

/// The daemon reserves its table as the first act of its process. `serve` is started directly, under a soft limit of
/// 2,048 and with its standard input held open, so that it waits for its envelope behind that act and ahead of the
/// rest of its start, the raise of its limit and the second reservation among them: there its table has 1,024 slots.
/// A `serve` that reserves behind the raise alone waits with the table it was given.
#[test]
fn a_daemon_reserves_its_descriptor_table_ahead_of_its_envelope() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let mut serve = under_descriptor_limit(2048, Path::new(BIN))
        .arg("serve")
        .env_clear()
        .env("XDG_DATA_HOME", scratch.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("serve starts");
    let process = Pid::from_raw(serve.id().cast_signed()).expect("a process id");
    let reserved = within(Duration::from_secs(30), || table_slots(process) == 1024);
    let waited_with = table_slots(process);
    serve.kill().expect("serve is ended");
    serve.wait().expect("serve is reaped");
    assert!(
        reserved,
        "serve waited for its envelope with a table of {waited_with} descriptors"
    );
}

/// The fixture daemon's process.
fn process_of(fixture: &FixtureProcess) -> Pid {
    Pid::from_raw(fixture.pid().cast_signed()).expect("a process id")
}

/// The tests' fixture daemon starts with a table of 1,024 descriptors, as the shipped daemon does, under a soft limit
/// above them that the test sets on its own child. A fixture that grows no table starts with the 64 of a process whose
/// parent holds its descriptors low.
#[test]
fn the_fixture_daemon_starts_with_a_descriptor_table_of_1024_slots() {
    let root = tempfile::tempdir().expect("a state root");
    let launch = Launch::at(root.path().to_owned());
    let fixture = launch.descriptor_limit(2048).start();
    let started_with = table_slots(process_of(&fixture));
    assert_eq!(
        started_with, 1024,
        "the fixture daemon started with a table of {started_with} descriptors"
    );
    fixture.shutdown();
}

/// The descriptor table that this machine gives a process that reserves nothing: a program that only waits, started
/// as the fixture daemon is, from this process, through the same shell and under the same soft limit of `limit`
/// descriptors. Linux sizes it by the highest descriptor this process holds at the fork, among them each one that the
/// test's own parent left it.
fn table_given_under(limit: u64) -> u64 {
    let mut control = under_descriptor_limit(limit, Path::new("sleep"))
        .arg("60")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the control starts");
    let process = Pid::from_raw(control.id().cast_signed()).expect("a process id");
    let slots = table_slots(process);
    control.kill().expect("the control is ended");
    control.wait().expect("the control is reaped");
    slots
}

/// A daemon that is refused its slot starts with the table it was given. The fixture daemon starts under a soft limit
/// of 128 with slot 127 taken, which it inherits from the test, so that the limit's last slot has no free one behind
/// it: it gets ready, holds slot 127, keeps the table it was given, and ends with no error. A start that fails on the
/// refused duplication writes no readiness. The table it was given is the one that a control gets, a program that only
/// waits and is started the same way right before the fixture and right after it: 128 slots where this process holds
/// no descriptor above 127, and more where the test's own parent left it one, so the test names no size of its own.
/// Two controls that differ mean that this process opened or closed a descriptor between them, and the launch is made
/// again, three times at the most.
#[test]
fn a_daemon_whose_reserved_slot_is_taken_starts_with_the_table_it_was_given() {
    // Built ahead of the slot, so that no build inherits it.
    support::direct_host::fixture_binary();
    // The duplicate is made close-on-exec; without that flag the shell and the fixture inherit it.
    let taken = rustix::io::fcntl_dupfd_cloexec(std::io::stderr(), 127).expect("a descriptor");
    assert_eq!(taken.as_raw_fd(), 127, "slot 127 was not free");
    rustix::io::fcntl_setfd(&taken, rustix::io::FdFlags::empty()).expect("the slot is inherited");
    let mut launches = Vec::new();
    for _ in 0..3 {
        let before = table_given_under(128);
        let root = tempfile::tempdir().expect("a state root");
        let launch = Launch::at(root.path().to_owned());
        let fixture = launch.descriptor_limit(128).start();
        let after = table_given_under(128);
        let inherited = format!("/proc/{}/fd/127", fixture.pid());
        assert!(
            std::fs::symlink_metadata(&inherited).is_ok(),
            "the fixture daemon does not hold {inherited}"
        );
        let started_with = table_slots(process_of(&fixture));
        fixture.shutdown();
        if before == after {
            assert_eq!(started_with, before, "the table changed");
            return;
        }
        launches.push((before, started_with, after));
    }
    panic!(
        "the controls ahead of and behind the daemon differed in each of three launches; the tables of the control \
         ahead, the daemon and the control behind were {launches:?}"
    );
}
