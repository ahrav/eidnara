//! The second reference example, `reference_writer`, in the place of a host's task: what it writes, corrects, reads and
//! retires on a real build, and how often it sends a write whose outcome a scripted gateway leaves unknown.

use std::path::Path;
use std::process::Command;

use portable_conformance::Provider as _;
use serde_json::{Value, json};

use super::resumed::project;
use super::resumed_task::{ended, is_of_the_log};
use super::{BIN, Build, example, private_dir};

/// Runs the example with `args` ahead of the gateway of `eidnara-host` under `data_root`: its status, the JSON lines it
/// printed, less their request ids, and what it said beside its gateway's log. Nothing that it printed or that stands on
/// standard error holds a handle's form, 64 hexadecimal digits, and standard error no text of `args` with a space.
fn run(program: &Path, data_root: &Path, args: &[&str]) -> (i32, Vec<Value>, Vec<String>) {
    let mut command = Command::new(program);
    command
        .args(args)
        .args([BIN, "gateway"])
        .env_clear()
        .env("XDG_DATA_HOME", data_root);
    let (code, mut printed, mut said) = ended(command);
    for line in &mut printed {
        let members = line.as_object_mut().expect("an answer");
        assert!(
            members
                .remove("request_id")
                .is_some_and(|id| id.is_string())
        );
    }
    let shown = printed.iter().map(Value::to_string).chain(said.clone());
    let runs = shown.collect::<Vec<_>>().join("\n");
    let mut runs = runs.split(|letter: char| !letter.is_ascii_hexdigit());
    assert!(runs.all(|run| run.len() != 64), "a handle's form");
    for text in args.iter().filter(|text| text.contains(' ')) {
        assert!(said.iter().all(|line| !line.contains(text)), "{said:?}");
    }
    said.retain(|line| !is_of_the_log(line));
    (code, printed, said)
}

/// A `put` prints a pair that a Read answers; the same command again prints that pair; a `correct` of it prints the next
/// revision; a Read of the first pair follows `changed` to the correction; and behind a `retire` a Read of it is `missing`
/// and ends with 1. A second `correct` of the first pair is answered `changed` and ends with 1. With `--existing-project`
/// the record is the mapped project's, and a start without it does not reach it. Rejects an example that makes a
/// `write_id` of its own, one that stops at `changed`, and one that drops the statement of the directory.
#[test]
fn the_reference_writer_writes_corrects_reads_and_retires_on_a_real_build() {
    let build = Build::new();
    let data_root = build.data_root();
    let mut provider = build.provider();
    let root = provider.open(None).expect("the build starts").root;
    let program = example("reference_writer");
    let directory = project(&mut provider, &root, "quay", true);
    let directory = directory.to_str().expect("a UTF-8 path");
    for mapped in [&[][..], &["--existing-project", directory]] {
        let run = |args: &[&str]| {
            run(
                &program,
                &data_root,
                &[mapped, &["ws-writer"], args].concat(),
            )
        };
        let content = |summary: &str| json!({"category": "a free word", "summary": summary, "rationale": "a made-up reason"});
        let first = [
            "put",
            "a-lamp",
            "a free word",
            "a velvet harbor",
            "a made-up reason",
        ];
        let (code, printed, said) = run(&first);
        let [written] = printed.as_slice() else {
            panic!("one answer: {printed:?} {said:?}");
        };
        let key = written["key"].as_str().expect("a key").to_owned();
        assert_eq!(
            *written,
            json!({"outcome": "written", "key": key, "revision": 1})
        );
        assert_eq!((code, &said), (0, &vec![]));
        assert_eq!(run(&first), (0, printed.clone(), vec![]), "sent again");
        let (code, printed, _) = run(&["read", &key, "1"]);
        assert_eq!((code, printed.len()), (0, 1), "{printed:?}");
        assert_eq!(printed[0]["content"], content("a velvet harbor"));

        let correct = |write_id, summary| {
            run(&[
                "correct",
                write_id,
                &key,
                "1",
                "a free word",
                summary,
                "a made-up reason",
            ])
        };
        let corrected = json!({"outcome": "written", "key": key, "revision": 2});
        assert_eq!(
            correct("a-stool", "a velvet quay"),
            (0, vec![corrected], vec![])
        );
        let changed = json!({"outcome": "changed", "key": key, "revision": 2});
        let stale = correct("a-shelf", "a velvet pier");
        assert_eq!(stale, (1, vec![changed.clone()], vec![]));
        let (code, printed, said) = run(&["read", &key, "1"]);
        assert_eq!((code, said), (0, vec![]));
        assert_eq!((printed.len(), &printed[0]), (2, &changed), "{printed:?}");
        assert_eq!(printed[1]["content"], content("a velvet quay"));
        assert_eq!(printed[1]["provenance"]["author"], "reference-writer");
        if !mapped.is_empty() {
            let unmapped = self::run(&program, &data_root, &["ws-writer", "read", &key, "1"]);
            assert_eq!(unmapped, (1, vec![json!({"outcome": "missing"})], vec![]));
        }

        let retired = json!({"outcome": "written", "key": key, "revision": 2});
        assert_eq!(
            run(&["retire", "a-table", &key, "2"]),
            (0, vec![retired], vec![])
        );
        let missing = vec![json!({"outcome": "missing"})];
        assert_eq!(run(&["read", &key, "2"]), (1, missing, vec![]));
    }
    provider.stop().expect("the daemon stops");
}

/// What a start of the example did against a gateway that a shell plays.
struct Played {
    code: i32,
    printed: Vec<Value>,
    said: Vec<String>,
    /// The lines that the gateway got behind the Bind.
    sent: Vec<Value>,
}

/// Runs the example with `act` against a gateway that binds with the operations `served` of `memory`, answers each further
/// line with the next of `answers`, the members of an answer behind its request id, or not at all where that is empty, and
/// ends at a line for which none is left.
fn played(act: &[&str], served: &str, answers: &[&str]) -> Played {
    let scratch = private_dir();
    let lines = scratch.path().join("lines");
    std::fs::write(&lines, "").expect("a new file");
    // The example's request ids are `c1` for the Bind and one more for each later line.
    let plays = r#"read -r bind; echo "$1"; shift; at=1
while read -r line; do echo "$line" >> "$0"; [ $# -gt 0 ] || exit 0; at=$((at + 1))
[ -z "$1" ] || echo "{\"request_id\":\"c$at\",$1}"; shift; done"#;
    let bound = format!(
        r#"{{"request_id":"c1","version":2,"handle":"a-handle","capabilities":[{{"source":"memory","operations":{served}}}],"scope":{{"workspace":"ws","principal":"reference-writer"}}}}"#
    );
    let mut command = Command::new(example("reference_writer"));
    command
        .arg("ws")
        .args(act)
        .args(["sh", "-c", plays])
        .arg(&lines)
        .arg(&bound)
        .args(answers);
    let (code, printed, said) = ended(command);
    let sent = std::fs::read_to_string(&lines).expect("the lines");
    let sent = sent
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line of JSON"));
    Played {
        code,
        printed,
        said,
        sent: sent.collect(),
    }
}

const SERVES_WRITE: &str = r#"["read","write"]"#;

/// A write that is answered `unavailable` is sent again three times and no more, each time with the same members under
/// another request id. The example says that the outcome is unknown behind the last, behind a `denied`, a `missing` and a
/// `record_protected` that follow one, and where the gateway ends with no answer or gives none in time, and ends with 1; behind one of those three
/// alone it says nothing. One whose third send is answered `written` ends with 0. Against a build whose capability lists no `write` it
/// sends none. Rejects an example with no bound, one that gives up at the first answer, one that takes a new `write_id`,
/// one that sends behind a line that has no answer, and one that drops a write that may stand without a word.
#[test]
fn the_reference_writer_sends_an_unavailable_write_three_times_again_and_no_more() {
    let put = ["put", "a-lamp", "FACT", "a velvet harbor", ""];
    let retire = ["retire", "a-lamp", "k-1", "1"];
    let unavailable = r#""outcome":"unavailable""#;
    let written = r#""outcome":"written","key":"k-1","revision":1"#;
    let denied = r#""outcome":"denied""#;
    let missing = r#""outcome":"missing""#;
    let protected = r#""refusal":"record_protected""#;
    let unknown = "reference_writer: the write's outcome is unknown: it may stand";
    #[rustfmt::skip]
    let rows = [
        (&put[..], vec![unavailable; 9], 4, 4, 1, true),
        (&put, vec![unavailable, unavailable, written], 3, 3, 0, false),
        (&put, vec![unavailable, denied, written], 2, 2, 1, true),
        (&put, vec![denied, written], 1, 1, 1, false),
        (&put, vec![], 1, 0, 1, true),
        (&put, vec!["", written], 1, 0, 1, true),
        (&retire, vec![unavailable, missing, written], 2, 2, 1, true),
        (&retire, vec![missing, written], 1, 1, 1, false),
        (&retire, vec![unavailable, protected, written], 2, 2, 1, true),
        (&retire, vec![protected, written], 1, 1, 1, false),
    ];
    for (act, answers, sends, prints, code, is_unknown) in rows {
        let mut played = played(act, SERVES_WRITE, &answers);
        assert_eq!(
            (played.code, played.sent.len()),
            (code, sends),
            "{answers:?}: {:?}",
            played.said
        );
        let said = Vec::from_iter(is_unknown.then_some(unknown));
        assert_eq!(played.said, said, "{answers:?}");
        let expected: Vec<Value> = (answers[..prints].iter().zip(2..))
            .map(|(members, id)| {
                let line = format!(r#"{{"request_id":"c{id}",{members}}}"#);
                serde_json::from_str(&line).expect("an answer")
            })
            .collect();
        assert_eq!(played.printed, expected);
        let ids: Vec<Value> = (played.sent.iter_mut())
            .map(|line| line["write"]["request_id"].take())
            .collect();
        assert_eq!(ids, ["c2", "c3", "c4", "c5"][..sends]);
        let content = json!({"category": "FACT", "summary": "a velvet harbor", "rationale": ""});
        let (form, members) = if act == put {
            ("put", json!({"content": content}))
        } else {
            ("retire", json!({"key": "k-1", "revision": 1}))
        };
        let write = json!({"write": {"request_id": null, "handle": "a-handle", "source": "memory",
            "write_id": "a-lamp", "deadline_ms": 5000, form: members}});
        assert_eq!(played.sent, vec![write; sends]);
    }
    let unserved = played(&put, r#"["find","read"]"#, &[written]);
    let nothing = (1, vec![], vec![]);
    assert_eq!((unserved.code, unserved.printed, unserved.sent), nothing);
    assert_eq!(
        unserved.said,
        ["reference_writer: the build serves no `write` of `memory`"]
    );
}

/// A Read that is answered `changed` at each send is followed three times and ends with 1, and one that gets no answer is
/// said. Rejects a follow with no bound and one that asks for the first pair again.
#[test]
fn the_reference_writer_follows_changed_three_times_and_no_more() {
    let changed = [2, 3, 4, 5, 6, 7]
        .map(|revision| format!(r#""outcome":"changed","key":"k-1","revision":{revision}"#));
    let changed = changed.each_ref().map(String::as_str);
    let followed = played(&["read", "k-1", "1"], SERVES_WRITE, &changed);
    assert_eq!((followed.code, followed.printed.len()), (1, 4));
    let asked = followed.sent.iter().map(|line| &line["read"]["revision"]);
    assert_eq!(Vec::from_iter(asked), [1, 2, 3, 4]);
    let unanswered = played(&["read", "k-1", "1"], SERVES_WRITE, &[]);
    assert_eq!((unanswered.code, unanswered.printed), (1, vec![]));
    assert_eq!(
        unanswered.said,
        ["reference_writer: the Read got no answer"]
    );
}

/// A refused Bind is printed and ends with 1, a gateway that does not start is said, and a command line that states no act,
/// an act without one of its parts, a revision that is no number or no gateway ends with 2 and starts nothing.
#[test]
fn the_reference_writer_ends_with_1_unbound_and_with_2_for_a_usage_error() {
    let build = Build::new();
    let program = example("reference_writer");
    let refused = run(&program, &build.data_root(), &["ws", "read", "k-1", "1"]);
    assert_eq!(
        refused,
        (1, vec![json!({"refusal": "daemon_unreachable"})], vec![])
    );
    let mut nowhere = Command::new(&program);
    nowhere.args(["ws", "read", "k-1", "1", "/nowhere/at-all"]);
    let (code, printed, said) = ended(nowhere);
    assert_eq!((code, printed), (1, vec![]));
    assert!(
        said[0].starts_with("reference_writer: the gateway did not start: "),
        "{said:?}"
    );
    for args in [
        &["ws"][..],
        &["ws", "find", "k-1", "1", "sh", "-c", "echo started >&2"],
        &["ws", "read", "k-1", "one", "sh", "-c", "echo started >&2"],
        &["ws", "read", "k-1", "1"],
        &["ws", "put", "a-lamp", "FACT", "a velvet harbor"],
        &["--existing-project", "/quay"],
    ] {
        let mut command = Command::new(&program);
        command.args(args);
        let (code, printed, said) = ended(command);
        assert_eq!((code, printed), (2, vec![]), "{args:?}");
        assert!(said[0].starts_with("usage: reference_writer "), "{said:?}");
        assert!(!said.contains(&"started".to_owned()), "{args:?}: {said:?}");
    }
}
