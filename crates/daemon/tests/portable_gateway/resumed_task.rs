//! The example `resumed_task` of the conformance crate as the tests of `portable_build` and `portable_gateway` run it:
//! stopped at its half-way line by its child's handle, and started again to its end. Nothing here waits by a clock.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::Value;

/// What the example says where it finds again behind a `missing`.
pub const FINDING_AGAIN: &str = "the record reads `missing`: it is gone, or this start reaches another memory than the first; finding again";

/// What it says where it follows a `changed`.
pub const CHANGED: &str = "the record changed; reading its current revision";

/// What it says where it sends a request again. A slow host can meet one of these in any run.
const RESENDING: [&str; 3] = [
    "the Bind found no daemon ready; sending it again",
    "the Find answered `unavailable`; sending it again",
    "the Read answered `unavailable`; sending it again",
];

/// What it says where it finds again behind content that is marked `outdated`.
pub const OUTDATED_AGAIN: &str = "the record is marked outdated; finding again";

/// What it says where it finds again behind content that has lapsed.
pub const LAPSED_AGAIN: &str = "the record has lapsed; finding again";

/// How it ends where nothing but what has lapsed is left.
pub const OVER: &str = "only a record that has lapsed is left; no result";

/// The absolute path of `state_file` as the example says it, with what does not print escaped.
fn shown(state_file: &Path) -> String {
    let path = std::path::absolute(state_file).expect("an absolute path");
    let path = path.to_str().expect("a UTF-8 path");
    path.escape_debug().to_string()
}

/// What a start says that finds no state at `state_file`.
pub fn beginning(state_file: &Path) -> String {
    format!("no state at `{}`; beginning the task", shown(state_file))
}

/// What a first half says at its end.
pub fn half_way(state_file: &Path) -> String {
    format!("half way; the state is in `{}`", shown(state_file))
}

/// The lines on standard error that hold `phrases`, one each.
pub fn said(phrases: &[&str]) -> Vec<String> {
    let line = |phrase| format!("resumed_task: {phrase}");
    phrases.iter().map(line).collect()
}

/// One task, as both of its starts state it.
pub struct Task<'a> {
    pub program: &'a Path,
    pub principal: Option<&'a str>,
    pub state_file: &'a Path,
    pub directory: &'a Path,
    pub query: &'a str,
    pub data_root: &'a Path,
}

impl Task<'_> {
    fn command(&self) -> Command {
        let mut command = Command::new(self.program);
        if let Some(principal) = self.principal {
            command.args(["--principal", principal]);
        }
        command
            .args([self.state_file, self.directory])
            .args([self.query, env!("CARGO_BIN_EXE_eidnara-host"), "gateway"])
            .env_clear()
            .env("XDG_DATA_HOME", self.data_root);
        command
    }

    /// Starts the task, reads its standard error to the half-way line, kills it there and returns the text of its state
    /// file. It can say there that it sends a request again. The gateway has logged the end of its input ahead of that line, so the kill leaves no gateway behind, and the
    /// first half prints nothing. The task reads its input there: it takes more than a pipe holds, which one that ended or
    /// sleeps does not. A failed check here ends the task too, by the end of its input.
    pub fn stopped_half_way(&self) -> String {
        let mut child = (self.command())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the task starts");
        let mut errors = BufReader::new(child.stderr.take().expect("standard error"));
        let half_way = format!("resumed_task: {}\n", half_way(self.state_file));
        let mut said = String::new();
        while !said.ends_with(&half_way) {
            let read = errors.read_line(&mut said).expect("standard error reads");
            assert_ne!(read, 0, "the task ended with no half-way line: {said}");
        }
        let log = said.strip_suffix(&half_way).expect("the half-way line");
        let begun = format!("resumed_task: {}\n", beginning(self.state_file));
        let log = log
            .strip_prefix(&*begun)
            .expect("the line of a start with no state");
        assert!(log.ends_with("{\"event\":\"input_ended\"}\n"), "{said}");
        let again = self::said(&RESENDING);
        let is_expected = |line: &str| is_of_the_log(line) || again.iter().any(|it| it == line);
        assert!(log.lines().all(is_expected), "{said}");
        let input = child.stdin.as_mut().expect("standard input");
        let read = input.write_all(&[b'\n'; 1 << 17]);
        read.expect("the task reads its input");
        child.kill().expect("the task takes the signal");
        let output = child.wait_with_output().expect("the task's status");
        assert_eq!(output.status.signal(), Some(9), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        std::fs::read_to_string(self.state_file).expect("the state file")
    }

    /// Runs the task to its end with no input: its status, the JSON lines it printed, and what it said on standard error
    /// beside its gateway's log and the lines of a request that it sent again.
    pub fn ended(&self) -> (i32, Vec<Value>, Vec<String>) {
        let (code, printed, mut said) = ended(self.command());
        let again = self::said(&RESENDING);
        said.retain(|line| !is_of_the_log(line) && !again.contains(line));
        (code, printed, said)
    }
}

/// Whether a line on standard error is one of the gateway's log. An answer or a state that is said there is none.
pub fn is_of_the_log(line: &str) -> bool {
    line.starts_with("{\"event\":")
}

/// [`Task::ended`] for a `command` of the caller's own.
pub fn ended(mut command: Command) -> (i32, Vec<Value>, Vec<String>) {
    let output = command.stdin(Stdio::null()).output();
    let output = output.expect("the task runs");
    let [printed, said] =
        [output.stdout, output.stderr].map(|bytes| String::from_utf8(bytes).expect("UTF-8 output"));
    let printed = (printed.lines())
        .map(|line| serde_json::from_str(line).expect("each line is JSON"))
        .collect();
    let said = said.lines().map(str::to_owned).collect();
    let code = output.status.code().expect("an exit code");
    (code, printed, said)
}
