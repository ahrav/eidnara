//! An outside seat's test (h109, attack, faults): a gateway of one build of the default branch at a daemon of
//! another.
//!
//! Nothing in a Bind tells a gateway which build its daemon is. The two share the internal host wire, which
//! carries no version, and the lifecycle's own words for the daemon (`eidnara-host/0.1.0`, the module versions)
//! are equal for every commit of the default branch. A gateway installed beside a daemon that was started by an
//! earlier build therefore binds it. Each test here starts the daemon of one build under a data root of its own,
//! seeds three memories through that daemon's own seeding mode, and holds a gateway of the other build to one of
//! two outcomes: its Bind is refused, or its Find and its Read answer what the store holds.
//!
//! The other build is an `eidnara-host` built from another commit of the default branch, named by the variable
//! `EIDNARA_OTHER_HOST`; where the variable names no file the tests print that and return. For one:
//!
//! ```text
//! git worktree add --detach "$TMPDIR/other" 42fe8162c
//! (cd "$TMPDIR/other" && CARGO_TARGET_DIR="$TMPDIR/other-target" cargo build --locked -p daemon --bin eidnara-host)
//! EIDNARA_OTHER_HOST="$TMPDIR/other-target/debug/eidnara-host" \
//!     cargo test --locked -p daemon --test portable_gateway_other_build -- --test-threads 1
//! ```
//!
//! What fails on 0f252fe30 with the other build at 42fe8162c or 3d70d80b2: this build's gateway binds the older
//! daemon, and each of its Finds that holds a term answers `unavailable` for as long as that daemon runs, while
//! its Reads answer `content`. This build's gateway asks `kernel.read` for a matching page (`decisions_of`,
//! `matching` and `max_rows` in `Wire::read`, `crates/portable-gateway/src/route.rs`), the older daemon's request
//! type refuses a member it does not know (`deny_unknown_fields` on `ReadRequest`,
//! `crates/daemon/src/kernel_routes/read.rs`), and the gateway answers a refused page as a store that gave none.
//! Neither log names a cause, and `status` and `start` of this build answer `running/healthy` and
//! `running/already_running` for that daemon.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use support::gateway_process::{GatewayProcess, bind, find, put, read};

const OWN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-other-build";

/// The memories every test seeds: two hold both terms of the query `harbor lantern`, one holds neither.
const MEMORIES: [(&str, &str); 3] = [
    ("one", "the harbor lantern is lit at dusk"),
    ("two", "the harbor master keeps the lantern oil"),
    ("three", "a ledger of tides hangs by the door"),
];

/// The other build's binary, or `None` with a line that says why the test runs nothing.
fn other_build() -> Option<PathBuf> {
    let named = std::env::var_os("EIDNARA_OTHER_HOST").map(PathBuf::from);
    match named {
        Some(path) if path.is_file() => Some(path),
        _ => {
            eprintln!(
                "EIDNARA_OTHER_HOST names no eidnara-host of another build; the test ran nothing"
            );
            None
        }
    }
}

/// A data root with a development payload, and the daemon of one build that the test starts under it.
struct Host {
    _scratch: tempfile::TempDir,
    data: PathBuf,
    daemon: PathBuf,
    running: bool,
    /// The key and the revision of the first memory seeded, as the seeding mode printed them.
    first: Option<(String, u64)>,
}

impl Drop for Host {
    fn drop(&mut self) {
        if self.running {
            let _ = self.run(&self.daemon, &["stop"]);
        }
    }
}

impl Host {
    /// Starts the daemon of `daemon` and seeds [`MEMORIES`] through that build's own seeding mode.
    fn started(daemon: &Path) -> Self {
        let scratch = tempfile::tempdir().expect("scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("payload directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("payload tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("payload notices");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        let data = std::fs::canonicalize(scratch.path().join("data")).expect("the data root");
        let mut host = Self {
            _scratch: scratch,
            data,
            daemon: daemon.to_path_buf(),
            running: false,
            first: None,
        };
        let payload = payload.to_str().expect("a UTF-8 path").to_owned();
        let started = host.run(daemon, &["start", "--payload-dir", &payload]);
        assert_eq!(Self::words(&started), "running/started", "{started}");
        host.running = true;
        std::fs::write(host.data.join("eidnara/portable-seeding.marker"), b"").expect("the marker");
        for (name, text) in MEMORIES {
            let written = host.seed(name, text);
            host.first.get_or_insert(written);
        }
        host
    }

    /// Runs one command of the build at `bin` under the data root and answers its record.
    fn run(&self, bin: &Path, args: &[&str]) -> Value {
        let output = Command::new(bin)
            .args(args)
            .stdin(Stdio::null())
            .env_clear()
            .env("XDG_DATA_HOME", &self.data)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .output()
            .expect("eidnara-host runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    /// `state` and `reason` of a lifecycle record, as `running/started`.
    fn words(record: &Value) -> String {
        let word = |name: &str| record[name].as_str().unwrap_or("none").to_owned();
        format!("{}/{}", word("state"), word("reason"))
    }

    /// Commits one memory through the daemon's own build, sent again while the store starts, and answers the key
    /// and the revision the seeding mode printed.
    fn seed(&self, name: &str, text: &str) -> (String, u64) {
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let output = self
                .gateway_command(&self.daemon, &["--seed", &put(WORKSPACE, name, text)])
                .stdin(Stdio::null())
                .output()
                .expect("the seeding mode runs");
            if output.status.success() {
                let written: Value = serde_json::from_slice(&output.stdout)
                    .expect("the seeding mode prints a record");
                let key = written["object_id"]
                    .as_str()
                    .expect("an object id")
                    .to_owned();
                return (key, written["revision"].as_u64().expect("a revision"));
            }
            let said = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            assert!(Instant::now() < deadline, "a seed stays refused: {said}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// `gateway` of the build at `bin` under the data root, in an environment that holds nothing else.
    fn gateway_command(&self, bin: &Path, args: &[&str]) -> Command {
        let mut command = Command::new(bin);
        command
            .arg("gateway")
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", &self.data);
        command
    }

    /// What a gateway of the build at `bin` answers: its Bind's refusal, or the outcome and the count of results
    /// of a Find of `harbor lantern` and the outcome of a Read of the first memory seeded, at the key and the
    /// revision the seeding mode printed. The gateway's log follows, and what this build's `status` says of the
    /// daemon.
    fn asked(&self, bin: &Path) -> Asked {
        let mut gateway = GatewayProcess::spawn(self.gateway_command(bin, &[]));
        let bound = gateway.exchange(&bind("b-1", WORKSPACE));
        if let Some(refusal) = bound["refusal"].as_str() {
            let (_, _, log) = gateway.finish();
            return Asked {
                bind: refusal.to_owned(),
                find: None,
                read: None,
                log,
                status: Self::words(&self.run(Path::new(OWN), &["status"])),
            };
        }
        let handle = bound["handle"]
            .as_str()
            .expect("a bound answer names a handle")
            .to_owned();
        let found = gateway.exchange(&find("f-1", &handle, "harbor lantern"));
        let outcome = found["sources"][0]["outcome"]
            .as_str()
            .unwrap_or("none")
            .to_owned();
        let results = found["results"].as_array().map_or(0, Vec::len);
        let (key, revision) = self.first.as_ref().expect("a seeded memory");
        let content = gateway.exchange(&read("r-1", &handle, key, *revision));
        let (_, _, log) = gateway.finish();
        Asked {
            bind: "bound".to_owned(),
            find: Some((outcome, results)),
            read: content["outcome"].as_str().map(str::to_owned),
            log,
            status: Self::words(&self.run(Path::new(OWN), &["status"])),
        }
    }
}

/// What one gateway answered a Bind, a Find and a Read.
struct Asked {
    bind: String,
    find: Option<(String, usize)>,
    read: Option<String>,
    log: String,
    status: String,
}

impl Asked {
    /// The answers, what this build's `status` says of the daemon, and the gateway's log.
    fn said(&self) -> String {
        format!(
            "Bind {}, Find {:?}, Read {:?}; this build's status reads the daemon as {}; the gateway's log:\n{}",
            self.bind, self.find, self.read, self.status, self.log
        )
    }

    /// Holds the answers to the store: a refused Bind, or a `complete` Find of the two memories that hold the
    /// query's terms and a Read of the first that answers `content`.
    fn holds(&self) -> bool {
        self.bind != "bound"
            || (self.find == Some(("complete".to_owned(), 2))
                && self.read.as_deref() == Some("content"))
    }
}

#[test]
fn the_control_a_gateway_at_the_daemon_of_its_own_build_finds_and_reads_the_store() {
    let host = Host::started(Path::new(OWN));
    let asked = host.asked(Path::new(OWN));
    assert_eq!(
        (asked.bind.as_str(), &asked.find, asked.read.as_deref()),
        ("bound", &Some(("complete".to_owned(), 2)), Some("content")),
        "{}",
        asked.said()
    );
}

#[test]
fn a_gateway_of_this_build_at_a_daemon_of_another_build_is_refused_or_answers_what_the_store_holds()
{
    let Some(other) = other_build() else { return };
    let host = Host::started(&other);
    let asked = host.asked(Path::new(OWN));
    assert!(
        asked.holds(),
        "this build's gateway bound the other build's daemon and did not answer what its store holds: {}",
        asked.said()
    );
}

#[test]
fn a_gateway_of_another_build_at_a_daemon_of_this_build_is_refused_or_answers_what_the_store_holds()
{
    let Some(other) = other_build() else { return };
    let host = Host::started(Path::new(OWN));
    let asked = host.asked(&other);
    assert!(
        asked.holds(),
        "the other build's gateway bound this build's daemon and did not answer what its store holds: {}",
        asked.said()
    );
}
