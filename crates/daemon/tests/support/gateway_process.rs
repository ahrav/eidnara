//! An `eidnara-host gateway` process under a data root, driven by lines on its standard input, the request lines the
//! gateway tests send it, a run of the host's erase command, and the test seeder, which writes the tests' memories.

use std::io::{BufRead, BufReader, Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock, mpsc};
use std::time::{Duration, Instant};

use portable_contract::MAX_LINE_BYTES;
use rustix::process::{Pid, Signal, kill_process};
use serde_json::{Value, json};

use super::cargo_build::example_of;

/// A test's own reader of what passes at the gateway processes of its test process, set once by [`read_passing`]. Each
/// function takes the process's id as the name of its stream. Where none is set, nothing is read and each line is as
/// it was: a test that includes this file alone has none.
#[derive(Clone, Copy)]
pub struct Passing {
    /// A request line that the process is sent.
    pub sent: fn(&str, &str),
    /// An answer line that the process wrote; the test reads what this returns.
    pub answered: fn(&str, String) -> String,
    /// The process's standard error at its finish; the test reads what this returns.
    pub finished: fn(&str, String) -> String,
    /// The process's standard error once the process has ended.
    pub ended: fn(&str, &str),
}

static PASSING: OnceLock<Passing> = OnceLock::new();

/// Sets the reader of what passes at this test process's gateways. A second call changes nothing.
pub fn read_passing(passing: Passing) {
    let _ = PASSING.set(passing);
}

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The longest a test waits for one answer or for an exit.
pub const WAIT: Duration = Duration::from_secs(60);

/// `stderr_text` quotes at most the final 16 KiB of standard error.
const STDERR_TAIL: u64 = 16 * 1024;

/// The most standard error `finish` returns whole; the gateway writes one line for each request, so a log past this
/// bound is a fault of the process and fails the test with its tail alone.
const STDERR_CAP: u64 = 1024 * 1024;

/// The most answer lines that wait for a call to take them. The reader takes no more behind them and closes the output,
/// so a process that writes on ends, and the next call that takes a line fails.
const UNTAKEN_CAP: usize = 1024;

/// One `eidnara-host gateway` process; its standard error is kept in a file for the test to read.
pub struct GatewayProcess {
    child: Child,
    input: Option<ChildStdin>,
    answers: mpsc::Receiver<std::io::Result<String>>,
    untaken: Arc<AtomicUsize>,
    stderr: tempfile::NamedTempFile,
}

impl GatewayProcess {
    /// `eidnara-host gateway` with `args` under `data_root`, in an environment that holds nothing else.
    pub fn start(data_root: &Path, args: &[&str]) -> Self {
        Self::spawn(gateway_command(data_root, args))
    }

    /// Spawns `command`, a gateway command that the caller may have given more environment.
    pub fn spawn(mut command: Command) -> Self {
        let stderr = tempfile::NamedTempFile::new().expect("a file for standard error");
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(stderr.reopen().expect("standard error's file"))
            .spawn()
            .expect("eidnara-host gateway starts");
        let mut output = BufReader::new(child.stdout.take().expect("standard output"));
        let (sender, answers) = mpsc::channel();
        let untaken = Arc::new(AtomicUsize::new(0));
        let waiting = Arc::clone(&untaken);
        std::thread::spawn(move || {
            for line in std::iter::from_fn(|| next_line(&mut output)) {
                // The count then stays past the bound until `taken` reads it, ahead of any further line.
                if waiting.fetch_add(1, Ordering::Relaxed) == UNTAKEN_CAP {
                    break;
                }
                let failed = line.is_err();
                if sender.send(line).is_err() || failed {
                    break;
                }
            }
        });
        let input = child.stdin.take();
        Self {
            child,
            input,
            answers,
            untaken,
            stderr,
        }
    }

    /// Sends the process `signal`. It panics unless the process is seen to run, since the id of one that ended may by
    /// now name another.
    pub fn signal(&mut self, signal: Signal) {
        assert!(
            matches!(self.child.try_wait(), Ok(None)),
            "the process ended ahead of the signal"
        );
        kill_process(Pid::from_child(&self.child), signal).expect("the process takes the signal");
    }

    /// The process id, for reading the process's rows under `/proc`.
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    pub fn send(&mut self, line: &[u8]) {
        if let Some(passing) = PASSING.get() {
            (passing.sent)(&self.pid().to_string(), &String::from_utf8_lossy(line));
        }
        let input = self.input.as_mut().expect("the input is open");
        // One write of the line with its break: the process may end between two.
        let line = [line, b"\n"].concat();
        let written = input.write_all(&line).and_then(|()| input.flush());
        if let Err(error) = written {
            panic!(
                "a request line was not written ({error}); standard error: {}",
                self.stderr_text()
            );
        }
    }

    /// The answer line `line` as a call takes it. It panics, with the standard-error tail, on a read error and where
    /// more than [`UNTAKEN_CAP`] lines waited.
    fn taken(&self, line: std::io::Result<String>) -> String {
        let untaken = self.untaken.fetch_sub(1, Ordering::Relaxed);
        assert!(
            untaken <= UNTAKEN_CAP,
            "{untaken} answer lines waited, past the bound of {UNTAKEN_CAP}; standard error: {}",
            self.stderr_text()
        );
        let line = line.unwrap_or_else(|error| {
            panic!(
                "standard output was not read ({error}); standard error: {}",
                self.stderr_text()
            )
        });
        match PASSING.get() {
            Some(passing) => (passing.answered)(&self.pid().to_string(), line),
            None => line,
        }
    }

    /// `answer` parses the next line as JSON. On timeout, channel closure, or a line that [`Self::taken`] refuses,
    /// `answer` panics with the standard-error tail.
    pub fn answer(&self) -> Value {
        serde_json::from_str(&self.answer_line()).expect("an answer line is JSON")
    }

    /// The next line as it was written, with [`Self::answer`]'s panics.
    pub fn answer_line(&self) -> String {
        match self.answers.recv_timeout(WAIT) {
            Ok(line) => self.taken(line),
            Err(_) => panic!(
                "no answer line arrived; standard error: {}",
                self.stderr_text()
            ),
        }
    }

    pub fn exchange(&mut self, request: &Value) -> Value {
        self.send(request.to_string().as_bytes());
        self.answer()
    }

    /// Waits up to [`WAIT`] for the exit, the input still as it is; past the bound it panics with `why`.
    pub fn wait_for_exit(&mut self, why: &str) -> ExitStatus {
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(status) = self.child.try_wait().expect("the process's status") {
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "{why}; standard error: {}",
                self.stderr_text()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Closes the input, waits for the exit, and returns the exit code, the answer lines no call took, and the whole
    /// of standard error read strictly as UTF-8, which the callers' log checks need. It panics, quoting only the
    /// bounded tail of standard error, where [`Self::taken`] refuses a line, the process ended by a signal, or
    /// standard error passed [`STDERR_CAP`] or is not UTF-8.
    pub fn finish(mut self) -> (i32, Vec<String>, String) {
        drop(self.input.take());
        let status = self.wait_for_exit("the process never exited");
        // Ahead of the exit's check, since the output that a flood closes can end its writer by a signal.
        let left: Vec<String> = self.answers.iter().map(|line| self.taken(line)).collect();
        let Some(code) = status.code() else {
            panic!(
                "the process ended by {status}; standard error: {}",
                self.stderr_text()
            )
        };
        // One handle and a read limit of the bound plus one byte: the overflow is judged from the bytes read, so a
        // log that grows behind a check of its length is never read whole.
        let mut bytes = Vec::new();
        std::fs::File::open(self.stderr.path())
            .and_then(|log| log.take(STDERR_CAP + 1).read_to_end(&mut bytes))
            .expect("standard error reads");
        assert!(
            bytes.len() as u64 <= STDERR_CAP,
            "standard error passed {STDERR_CAP} bytes; its tail: {}",
            self.stderr_text()
        );
        let stderr = String::from_utf8(bytes).unwrap_or_else(|_| {
            panic!(
                "standard error is not UTF-8; its tail: {}",
                self.stderr_text()
            )
        });
        let stderr = match PASSING.get() {
            Some(passing) => (passing.finished)(&self.pid().to_string(), stderr),
            None => stderr,
        };
        (code, left, stderr)
    }

    fn stderr_text(&self) -> String {
        let mut tail = Vec::new();
        if let Ok(mut file) = std::fs::File::open(self.stderr.path()) {
            let length = file.metadata().map_or(0, |metadata| metadata.len());
            if file
                .seek(SeekFrom::Start(length.saturating_sub(STDERR_TAIL)))
                .is_ok()
            {
                let _ = file.take(STDERR_TAIL).read_to_end(&mut tail);
            }
        }
        String::from_utf8_lossy(&tail).into_owned()
    }
}

/// The next line of `output` without its line feed and a carriage return directly ahead of it, or the last line, which
/// may have no line feed. No more than the contract's bound is read of a line, and one that reaches the bound with no
/// line feed is an error.
fn next_line(output: &mut impl BufRead) -> Option<std::io::Result<String>> {
    let line = output.take(MAX_LINE_BYTES as u64).lines().next()?;
    Some(line.and_then(|line| {
        if line.len() < MAX_LINE_BYTES {
            return Ok(line);
        }
        let over = format!("an answer line has no end within {MAX_LINE_BYTES} bytes");
        Err(std::io::Error::other(over))
    }))
}

/// Whether `Drop` signals the child, from its read of the child's status. A child that has exited, or that the
/// process no longer has (`ECHILD`: its status was taken elsewhere), gets no signal: its process id may by now name
/// another process. A child that still runs, or whose status could not be read for another reason, is killed.
pub fn signals_child(status: &std::io::Result<Option<ExitStatus>>) -> bool {
    match status {
        Ok(exited) => exited.is_none(),
        Err(error) => error.raw_os_error() != Some(libc::ECHILD),
    }
}

impl Drop for GatewayProcess {
    fn drop(&mut self) {
        drop(self.input.take());
        // The status is read first, so that a process id whose child was already reaped is sent no signal.
        if signals_child(&self.child.try_wait()) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
        // The process has ended, so its standard error is whole: a reader keeps it as bytes that its host was given.
        if let Some(passing) = PASSING.get() {
            let mut bytes = Vec::new();
            if let Ok(log) = std::fs::File::open(self.stderr.path()) {
                let _ = log.take(STDERR_CAP).read_to_end(&mut bytes);
            }
            (passing.ended)(&self.pid().to_string(), &String::from_utf8_lossy(&bytes));
        }
    }
}

/// The row of a process's status with the kernel's flag for transparent huge pages, which a serving gateway sets for
/// itself and which passes from a process to each program it starts. A kernel ahead of 5.0 has no such row.
#[cfg(target_os = "linux")]
pub fn huge_page_flag(process: &str) -> Option<String> {
    let status = std::fs::read_to_string(format!("/proc/{process}/status"));
    let status = status.expect("the process's status");
    let row = status.lines().find(|row| row.starts_with("THP_enabled:"));
    row.map(str::to_owned)
}

/// Says where a comparison of a child's huge-page flag with the test's own shows nothing: where the test's own flag
/// is off or the kernel gives no row, each child reads as the test does whatever its program did. It fails there
/// where `CI` is set, so that no hosted run passes on an idle comparison.
#[cfg(target_os = "linux")]
pub fn require_own_huge_page_flag() {
    let own = huge_page_flag("self");
    if own.as_deref() != Some("THP_enabled:\t1") {
        let unexercised = format!(
            "this test's own huge-page flag reads {own:?}, so a comparison with it shows nothing"
        );
        assert!(std::env::var_os("CI").is_none(), "{unexercised}");
        eprintln!("{unexercised}");
    }
}

/// `eidnara-host gateway` with `args` under `data_root`, in an environment that holds nothing else.
pub fn gateway_command(data_root: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(BIN);
    command
        .arg("gateway")
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", data_root);
    command
}

/// `eidnara-host workspace erase-record` with `args` under `data_root`, in an environment that holds nothing else.
pub fn erase_command(data_root: &Path, args: &[&str]) -> Command {
    workspace_command(data_root, "erase-record", args)
}

/// `eidnara-host workspace delete-memory`, as [`erase_command`].
pub fn delete_command(data_root: &Path, args: &[&str]) -> Command {
    workspace_command(data_root, "delete-memory", args)
}

/// `eidnara-host workspace show`, as [`erase_command`].
pub fn show_command(data_root: &Path, args: &[&str]) -> Command {
    workspace_command(data_root, "show", args)
}

/// `eidnara-host workspace <act>` with `args` under `data_root`, in an environment that holds nothing else.
pub fn workspace_command(data_root: &Path, act: &str, args: &[&str]) -> Command {
    let mut command = Command::new(BIN);
    command
        .args(["workspace", act])
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", data_root);
    command
}

/// The test seeder, the daemon crate's example `test_seeder`: the one that [`TEST_SEEDER_BIN`] names, which starts no
/// cargo, or else one built once a process. The build takes the packages and features of the hosted run of the tests, so
/// that it compiles no second daemon library there; behind a run of `-p daemon` alone the first one does.
pub fn test_seeder() -> &'static Path {
    static FOUND: OnceLock<PathBuf> = OnceLock::new();
    FOUND.get_or_init(|| match std::env::var_os(TEST_SEEDER_BIN) {
        Some(path) => std::fs::canonicalize(path).expect("the test seeder that is named"),
        None => example_of(&["--workspace", "--all-features"], "test_seeder"),
    })
}

/// Names a prebuilt test seeder, by which a test also hands the one it built to a child process of its own.
pub const TEST_SEEDER_BIN: &str = "EIDNARA_TEST_SEEDER_BIN";

/// The test seeder with `statement` under `data_root`, in an environment that holds nothing else.
pub fn seeding_command(data_root: &Path, statement: &str) -> Command {
    let mut command = Command::new(test_seeder());
    command
        .args(["gateway", "--seed", statement])
        .env_clear()
        .env("XDG_DATA_HOME", data_root);
    command
}

/// `path` as one word of a shell's text.
pub fn shell_word(path: &str) -> String {
    format!("'{}'", path.replace('\'', r"'\''"))
}

/// Makes a launcher in `directory` that hands `gateway --seed` to the test seeder and every other call to
/// `eidnara-host`, and returns its path. The conformance crate's build provider seeds through the launcher it is given
/// and takes the SHA-256 of the launcher's bytes as the build's identity. So the launcher's text holds, beside the
/// binary's path, the SHA-256 that `sha256sum` gives the binary's bytes: another build at that path is another launcher.
pub fn seeding_launcher(directory: &Path) -> PathBuf {
    let seeder = shell_word(test_seeder().to_str().expect("a UTF-8 path"));
    let host = shell_word(BIN);
    let binary = std::fs::File::open(BIN).expect("the binary opens");
    let digest = Command::new("sha256sum").stdin(binary).output();
    let digest = digest.expect("`sha256sum` runs");
    assert!(digest.status.success(), "{digest:?}");
    let digest = String::from_utf8(digest.stdout).expect("a digest in UTF-8");
    let digest = digest.split_whitespace().next().expect("a digest");
    let text = format!(
        "#!/bin/sh\n# eidnara-host: sha256 {digest}\nif [ \"$1 $2\" = 'gateway --seed' ]; then\n  exec {seeder} \"$@\"\nfi\nexec {host} \"$@\"\n"
    );
    let (written, launcher) = (
        directory.join("seeding-launcher.sh"),
        directory.join("seeding-launcher"),
    );
    let staged = std::fs::File::create_new(&written);
    let staged = staged.and_then(|mut file| file.write_all(text.as_bytes()));
    staged.expect("the launcher's text");
    // Another process makes the program. A child that another thread starts holds this process's open files until its own
    // program runs, and a program that anyone holds open for writing does not start.
    let made = (Command::new("install").args(["-T", "-m", "700"]))
        .args([&written, &launcher])
        .status();
    assert!(made.expect("`install` runs").success());
    launcher
}

/// Runs `command` to its end with no input: its status, standard output and standard error.
pub fn ended(mut command: Command) -> (i32, String, String) {
    let output = command.stdin(Stdio::null()).output();
    let program = command.get_program();
    let output = output.unwrap_or_else(|error| panic!("{program:?}: {error}"));
    let status = output.status.code();
    let status = status.unwrap_or_else(|| panic!("{program:?}: {output:?}"));
    let text = |bytes| String::from_utf8(bytes).expect("UTF-8 output");
    (status, text(output.stdout), text(output.stderr))
}

/// A temporary directory that is closed to other users from its creation on, as discovery asks.
pub fn private_dir() -> tempfile::TempDir {
    let owner_only = std::os::unix::fs::PermissionsExt::from_mode(0o700);
    let made = tempfile::Builder::new().permissions(owner_only).tempdir();
    made.expect("a private directory")
}

/// A put of `summary` under `name` in `workspace`, as the memory tool writes one.
pub fn put(workspace: &str, name: &str, summary: &str) -> String {
    json!({"workspace": workspace, "write": {"put": {"name": name, "memory": text(summary)}}})
        .to_string()
}

pub fn text(summary: &str) -> Value {
    json!({"category": "FACT", "summary": summary, "rationale": "", "source_kind": "assistant",
        "lineage": "eidnara_memory"})
}

/// Two names that read alike and differ in bytes, with what tells them apart. The isolation target names two workspaces
/// and two people by each pair, and takes each pair through a plugin's route as well, in probes 1.15 to 1.18;
/// the gateway's tests hold the session of each name to them. No two pairs share a name.
pub const ALIKE: [(&str, &str, &str); 4] = [
    (
        "an accented letter, as a letter with a combining mark and composed",
        "Jose\u{301}",
        "Jos\u{e9}",
    ),
    (
        "one name with and without a space at its end",
        "alice\u{20}",
        "alice",
    ),
    ("one name in two letter cases", "\u{43}arol", "\u{63}arol"),
    (
        "a Cyrillic and a Latin letter of one shape",
        "\u{43e}scar",
        "\u{6f}scar",
    ),
];

pub fn bind(request_id: &str, workspace: &str) -> Value {
    json!({"bind": {"request_id": request_id, "versions": [1], "workspace": workspace, "principal": "p-1",
        "host_session": "s-1", "sources": ["memory"], "operations": ["find", "read"]}})
}

pub fn find(request_id: &str, handle: &str, query: &str) -> Value {
    json!({"find": {"request_id": request_id, "handle": handle, "query": query, "sources": ["memory"],
        "limit": 8, "deadline_ms": 5000}})
}

pub fn read(request_id: &str, handle: &str, key: &str, revision: u64) -> Value {
    json!({"read": {"request_id": request_id, "handle": handle, "source": "memory", "key": key,
        "revision": revision, "deadline_ms": 5000}})
}

/// The handle of a bound answer to the request `request_id`; an answer that carries a refusal is refused, whatever
/// else it holds.
pub fn handle_of(answer: &Value, request_id: &str) -> String {
    assert_eq!(answer["request_id"], request_id, "{answer}");
    assert!(
        answer.get("refusal").is_none(),
        "Bind was refused: {answer}"
    );
    answer["handle"]
        .as_str()
        .unwrap_or_else(|| panic!("Bind was refused: {answer}"))
        .to_owned()
}
