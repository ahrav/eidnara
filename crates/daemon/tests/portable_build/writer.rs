//! The example `reference_writer` on a real build, where it writes, corrects, retires and reads through the contract's
//! client, and behind stand-in gateways, which show what it sends and how often.

use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

use portable_conformance::{Provider as _, Statement};
use serde_json::{Value, json};

use super::gateway_process::holds_a_handle;
use super::resumed_task::{ended, is_of_the_log};
use super::{BIN, Build, example};

const SUMMARY: &str = "a velvet harbor";
const CORRECTED: &str = "a velvet quay";

/// What the example says where the last answer leaves a write's outcome unknown.
const MAY_STAND: &str =
    "the write may stand; the same write settles it on a binding of this memory that allows it";

/// A decision, a correction and a retirement by the example alone, in a workspace of its own and in a project that a
/// directory maps, each by a new process and a new gateway: a `put` prints the pair that a read answers, and prints it
/// again where it is sent again; a `correct` prints the next revision; a read of the first pair follows `changed` to the
/// correction, and a second correction of that pair is told the pair that stands; behind the `retire` the record is
/// missing. Each answer is one line, Bind's holds its members but the handle, and no text of a write reaches the gateway's
/// log. An example that leaves the directory out finds the project's record in the other workspace, and one that makes
/// a new `write_id` for each start prints a second key.
#[test]
fn the_reference_writer_writes_corrects_retires_and_reads_on_a_real_build() {
    let build = Build::new();
    let data_root = build.data_root();
    let mut provider = build.provider();
    let root = provider.open(None).expect("the build starts").root;
    let program = example("reference_writer");
    let directory = format!("{root}/mapped");
    let stated = Statement::Workspace {
        workspace: "ws-writer".to_owned(),
        directory: Some(directory.clone()),
        existing_project: true,
        resolves: true,
        has_repository: true,
    };
    provider.seed(&stated).expect("the project is stated");
    let mut keys = Vec::new();
    for mapped in [None, Some(directory.as_str())] {
        // The example's status, its answers behind Bind's, and what it said.
        let run = |act: &[&str]| -> (i32, Vec<Value>, Vec<String>) {
            let mut command = Command::new(&program);
            if let Some(directory) = mapped {
                command.args(["--existing-project", directory]);
            }
            command
                .arg("ws-writer")
                .args(act)
                .args([BIN, "gateway"])
                .env_clear()
                .env("XDG_DATA_HOME", &data_root);
            let (code, mut answers, mut said) = ended(command);
            let printed = json!(answers).to_string();
            let log = said.join("\n");
            assert!(
                !holds_a_handle(&printed) && !holds_a_handle(&log),
                "{act:?}"
            );
            assert!(!log.contains("velvet"), "{log}");
            assert!(said.iter().any(|line| is_of_the_log(line)), "{act:?}");
            let bound = answers.remove(0);
            let members: Vec<&String> = bound.as_object().expect("an answer").keys().collect();
            assert_eq!(members, ["capabilities", "request_id", "scope", "version"]);
            assert_eq!(bound["version"], 2);
            for answer in &mut answers {
                let id = answer
                    .as_object_mut()
                    .expect("an answer")
                    .remove("request_id");
                assert!(id.is_some_and(|id| id.is_string()), "{answer}");
            }
            said.retain(|line| !is_of_the_log(line));
            (code, answers, said)
        };
        let pair = |outcome: &str, key: &str, revision: u64| json!({"outcome": outcome, "key": key, "revision": revision});
        let put = ["put", "a-lamp", "DECISION", SUMMARY, ""];
        let (code, written, said) = run(&put);
        assert_eq!((code, written.len(), said.len()), (0, 1, 0), "{written:?}");
        let key = written[0]["key"].as_str().expect("a key").to_owned();
        assert_eq!(written, [pair("written", &key, 1)]);
        assert_eq!(run(&put), (0, written, vec![]), "the same write again");

        let reads = |revision: &str| run(&["read", &key, revision]);
        let (code, read, _) = reads("1");
        assert_eq!((code, read.len()), (0, 1), "{read:?}");
        let content =
            |summary: &str| json!({"category": "DECISION", "summary": summary, "rationale": ""});
        assert_eq!(read[0]["content"], content(SUMMARY), "{read:?}");

        let correct = ["correct", "a-stool", &key, "1", "DECISION", CORRECTED, ""];
        let written = vec![pair("written", &key, 2)];
        assert_eq!(run(&correct), (0, written, vec![]));
        let (code, read, _) = reads("1");
        assert_eq!((code, read.len()), (0, 2), "{read:?}");
        assert_eq!(read[0], pair("changed", &key, 2));
        assert_eq!(read[1]["revision"], 2, "{read:?}");
        assert_eq!(read[1]["content"], content(CORRECTED), "{read:?}");

        let stale = [
            "correct",
            "a-shelf",
            &key,
            "1",
            "DECISION",
            "a velvet pier",
            "",
        ];
        let told = vec!["reference_writer: the write was not answered `written`".to_owned()];
        assert_eq!(run(&stale), (1, vec![pair("changed", &key, 2)], told));
        let retired = vec![pair("written", &key, 2)];
        assert_eq!(run(&["retire", "a-shelf", &key, "2"]), (0, retired, vec![]));
        let told = vec!["reference_writer: the Read was not answered `content`".to_owned()];
        let missing = vec![json!({"outcome": "missing"})];
        assert_eq!(reads("2"), (1, missing, told));
        keys.push(key);
    }
    assert_ne!(
        keys[0], keys[1],
        "the workspace and the project are two memories"
    );
    provider.stop().expect("the daemon stops");
}

/// A gateway in the shell: it binds version 2 with the operations `$1` and answers the n-th line behind the Bind with the
/// n-th of its further arguments and every later one with the last, each under the line's request id. It writes each line
/// that it reads to the file `$0`.
const STAND_IN: &str = r#"
operations=$1; shift
while read -r line; do
    printf '%s\n' "$line" >> "$0"
    id=${line#*\"request_id\":\"}; id=${id%%\"*}
    case $line in
    '{"bind"'*) echo "{\"request_id\":\"$id\",\"version\":2,\"handle\":\"a-long-handle\",\"capabilities\":[{\"source\":\"memory\",\"operations\":$operations}],\"scope\":{\"workspace\":\"ws\",\"principal\":\"p\"}}" ;;
    *) [ "$1" = end ] && exit; echo "{\"request_id\":\"$id\",$1}"; [ $# -gt 1 ] && shift ;;
    esac
done
"#;

/// Starts the example with `act` behind [`STAND_IN`], and returns its status, what it printed and said, and the lines that
/// the gateway read behind the Bind.
fn behind_a_stand_in(
    file: &Path,
    act: &[&str],
    arguments: &[&str],
) -> (i32, Vec<Value>, Vec<String>, Vec<Value>) {
    let mut command = Command::new(example("reference_writer"));
    command
        .arg("ws")
        .args(act)
        .args(["sh", "-c", STAND_IN])
        .arg(file)
        .args(arguments);
    let (code, printed, said) = ended(command);
    let sent = std::fs::read_to_string(file).expect("the gateway read a line");
    let mut sent: Vec<Value> = (sent.lines())
        .map(|line| serde_json::from_str(line).expect("a request line"))
        .collect();
    assert!(sent.remove(0)["bind"].is_object());
    (code, printed, said, sent)
}

/// A write answered `unavailable` is sent again three times and no more, each time the same line but for its request id,
/// and then the example says that it may stand. One that is answered `written` at its third send is sent no fourth time. A
/// `denied` ends the sends, and behind an `unavailable` the example still says that the write may stand, which it does not
/// say of a write that was `denied` at once. A write that gets no answer that fits it in its time is not sent again, since
/// its line may still occupy the gateway, and behind a gateway that ends the example says the same. To a gateway whose
/// capabilities list no `write` nothing is sent. An example that took `unavailable` for a refusal sends one line, one that
/// made a new `write_id` for a send sends another line, and one without a bound never ends. Bind's printed answer is the
/// gateway's less the handle.
#[test]
fn the_reference_writer_sends_an_unavailable_write_four_times_and_no_more() {
    let scratch = tempfile::tempdir().expect("a directory");
    let (serves, unavailable) = (r#"["read","write"]"#, r#""outcome":"unavailable""#);
    let written = r#""outcome":"written","key":"k-1","revision":1"#;
    let (denied, missing) = (r#""outcome":"denied""#, r#""outcome":"missing""#);
    let no_write = "the gateway's build serves no write";
    let not_written = "the write was not answered `written`";
    #[rustfmt::skip]
    let rows = [
        (vec![serves, unavailable], 1, 4, 4, Some(MAY_STAND)),
        (vec![serves, unavailable, unavailable, written], 0, 3, 3, None),
        (vec![serves, unavailable, denied, written], 1, 2, 2, Some(MAY_STAND)),
        (vec![serves, denied, written], 1, 1, 1, Some(not_written)),
        // No answer of a `put`, which the client discards.
        (vec![serves, missing, written], 1, 0, 1, Some(MAY_STAND)),
        (vec![serves, "end"], 1, 0, 1, Some(MAY_STAND)),
        (vec![r#"["find","read"]"#, written], 1, 0, 0, Some(no_write)),
    ];
    for (at, (arguments, status, answers, sends, why)) in rows.into_iter().enumerate() {
        let file = scratch.path().join(at.to_string());
        let put = ["put", "a-lamp", "FACT", SUMMARY, ""];
        let (code, printed, said, mut sent) = behind_a_stand_in(&file, &put, &arguments);
        let why: Vec<String> = why
            .iter()
            .map(|why| format!("reference_writer: {why}"))
            .collect();
        assert_eq!((code, &said), (status, &why), "{arguments:?}");
        let operations: Value = serde_json::from_str(arguments[0]).expect("a list");
        let bound = json!({"request_id": "c1", "version": 2, "scope": {"workspace": "ws", "principal": "p"},
            "capabilities": [{"source": "memory", "operations": operations}]});
        assert_eq!(printed[0], bound);
        assert_eq!(printed.len(), 1 + answers, "{printed:?}");
        let mut ids = HashSet::new();
        for line in &mut sent {
            let write = line["write"].as_object_mut().expect("a `write`");
            ids.insert(
                write
                    .remove("request_id")
                    .expect("a request id")
                    .to_string(),
            );
        }
        let content = json!({"category": "FACT", "summary": SUMMARY, "rationale": ""});
        let line = json!({"write": {"handle": "a-long-handle", "source": "memory", "write_id": "a-lamp",
            "deadline_ms": 5000, "put": {"content": content}}});
        assert_eq!(sent, vec![line; sends], "{arguments:?}");
        assert_eq!(ids.len(), sends, "{ids:?}");
    }
}

/// A read follows `changed` three times and no more, by the client rule's bound: behind a gateway that answers `changed` at
/// every Read it sends four, prints each answer and ends with 1.
#[test]
fn the_reference_writer_follows_changed_three_times_and_no_more() {
    let scratch = tempfile::tempdir().expect("a directory");
    let changed = r#""outcome":"changed","key":"k-2","revision":7"#;
    let other = r#""outcome":"changed","key":"k-1","revision":1"#;
    let answers = [r#"["read","write"]"#, changed, other, changed, other];
    let file = scratch.path().join("read");
    let (code, printed, said, sent) = behind_a_stand_in(&file, &["read", "k-1", "1"], &answers);
    let told = ["reference_writer: the Read was not answered `content`"];
    assert_eq!((code, printed.len()), (1, 5), "{printed:?}");
    assert_eq!(said, told);
    let pairs: Vec<Value> = (sent.iter())
        .map(|line| json!([line["read"]["key"], line["read"]["revision"]]))
        .collect();
    let [first, named] = [json!(["k-1", 1]), json!(["k-2", 7])];
    assert_eq!(pairs, [first.clone(), named.clone(), first, named]);
}

/// A `put` with too few arguments, a `retire` without its revision, an unknown act, a revision that is no number and an act
/// with no gateway behind it are usage errors, status 2, and start no gateway, which would leave a file.
#[test]
fn the_reference_writer_refuses_what_it_does_not_take() {
    let program = example("reference_writer");
    let scratch = tempfile::tempdir().expect("a directory");
    let started = scratch.path().join("started");
    let file = started.to_str().expect("a UTF-8 path");
    for arguments in [
        &[][..],
        &["ws"],
        &["ws", "put", "a-lamp", "FACT", SUMMARY, ""],
        &["ws", "put", "a-lamp", "FACT", SUMMARY],
        &["ws", "retire", "a-lamp", "k", "touch", file],
        &["ws", "retire", "a-lamp", "k", "one", "touch", file],
        &["ws", "read", "k", "1"],
        &["ws", "erase", "a-lamp", "k", "1", "touch", file],
        &["--existing-project", "/", "ws"],
    ] {
        let mut command = Command::new(&program);
        command.args(arguments);
        let output = command.output().expect("the example runs");
        let said = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "{arguments:?}: {said}");
        assert!(said.starts_with("usage: reference_writer ") && output.stdout.is_empty());
        assert!(!said.contains("velvet"), "{said}");
        assert!(!started.exists(), "{arguments:?}");
    }
}
