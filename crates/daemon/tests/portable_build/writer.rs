//! The second reference example, `reference_writer`, in the place of a host's task: what it writes, corrects, reads and
//! retires on a real build, and how often it sends a write whose outcome a scripted gateway leaves unknown.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt as _;
use std::path::Path;
use std::process::{Command, Stdio};

use portable_conformance::Provider as _;
use serde_json::{Value, json};

use super::resumed::{project, put, scripted};
use super::resumed_task::{ended, is_of_the_log};
use super::{BIN, Build, example, private_dir};

/// Runs the example with `args` ahead of the gateway of `eidnara-host` under `data_root`: its status, the JSON lines it
/// printed, less their request ids, and what it said beside its gateway's log. Nothing that it printed or that stands on
/// standard error holds a handle's form, a run of 64 hexadecimal digits, but for the log's `data_root`, and standard error
/// holds no text of `args` with a space.
fn run(program: &Path, data_root: &Path, args: &[&str]) -> (i32, Vec<Value>, Vec<String>) {
    let mut command = Command::new(program);
    command
        .args(args)
        .args(["--", BIN, "gateway"])
        .env_clear()
        .env("XDG_DATA_HOME", data_root);
    let (code, mut printed, mut said) = ended(command);
    let shown = printed.iter().map(Value::to_string).chain(said.clone());
    let data_root = data_root.canonicalize().expect("the data root");
    let data_root = data_root.to_str().expect("a UTF-8 path");
    let runs = shown.collect::<Vec<_>>().join("\n").replace(data_root, "");
    let mut runs = runs.split(|letter: char| !letter.is_ascii_hexdigit());
    assert!(runs.all(|run| run.len() != 64), "a handle's form");
    for line in &mut printed {
        let members = line.as_object_mut().expect("an answer");
        assert!(
            members
                .remove("request_id")
                .is_some_and(|id| id.is_string())
        );
    }
    for text in args.iter().filter(|text| text.contains(' ')) {
        assert!(said.iter().all(|line| !line.contains(text)), "{said:?}");
    }
    said.retain(|line| !is_of_the_log(line));
    (code, printed, said)
}

/// A `put` prints a pair that a Read answers; the same command again prints that pair; a `correct` of it prints the next
/// revision; a Read of the first pair follows `changed` to the correction; and behind a `retire` a Read of it is `missing`
/// and ends with 1. A second `correct` of the first pair is answered `changed` and ends with 1. With `--existing-project`
/// the record is the mapped project's, and a start without it does not reach it; a record that the provider stated in that
/// project is read too. Rejects an example that makes a `write_id` of its own, one that stops at `changed`, one that drops
/// the statement of the directory and one that maps another.
#[test]
fn the_reference_writer_writes_corrects_reads_and_retires_on_a_real_build() {
    let build = Build::new();
    let data_root = build.data_root();
    let mut provider = build.provider();
    let root = provider.open(None).expect("the build starts").root;
    let program = example("reference_writer");
    let directory = project(&mut provider, &root, "quay", true);
    let directory = directory.to_str().expect("a UTF-8 path");
    let stated = put(&mut provider, "quay", "a copper lantern", None);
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
            let (code, printed, _) = run(&["read", &stated.key, &stated.revision.to_string()]);
            assert_eq!(code, 0, "{printed:?}");
            assert_eq!(printed[0]["content"]["summary"], "a copper lantern");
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

/// What a start of the example did against a scripted gateway.
struct Played {
    code: i32,
    printed: Vec<Value>,
    said: Vec<String>,
    /// The line of the Bind, and the lines that the gateway got behind it.
    bind: Value,
    sent: Vec<Value>,
}

/// Runs the example with `args` against a scripted gateway that answers the Bind with `binds` and each further line with the
/// next of `answers`, the members of an answer behind its request id, or not at all where that is empty. It ends at a line
/// for which none is left. The example prints to `printer`.
fn played_to(
    printer: Stdio,
    program: &Path,
    args: &[&str],
    binds: Option<String>,
    answers: &[&str],
) -> Played {
    let scratch = private_dir();
    let log = scratch.path().join("lines");
    // The example's request ids are `c1` for the Bind and one more for each later line.
    let answers = answers.iter().zip(2..).map(|(members, id)| match *members {
        "" => String::new(),
        members => format!(r#"{{"request_id":"c{id}",{members}}}"#),
    });
    let answers: Vec<String> = binds.into_iter().chain(answers).collect();
    let mut command = Command::new(program);
    command
        .args(args)
        .arg("--")
        .args(scripted(&log, &answers))
        .stdout(printer);
    let (code, printed, said) = ended(command);
    let sent = std::fs::read_to_string(&log).expect("the lines");
    let mut sent = (sent.lines())
        .map(|line| serde_json::from_str(line).expect("a line of JSON"))
        .collect::<Vec<Value>>();
    Played {
        code,
        printed,
        said,
        bind: sent.remove(0),
        sent,
    }
}

fn played(program: &Path, args: &[&str], binds: Option<String>, answers: &[&str]) -> Played {
    played_to(Stdio::piped(), program, args, binds, answers)
}

/// The answer to the Bind of a build that lists `operations` for `memory`, on a binding that does not serve `unsupported`.
fn bound(operations: &[&str], unsupported: &[&str]) -> Option<String> {
    let unsupported: Vec<Value> = (unsupported.iter())
        .map(|operation| json!({"operation": operation, "reason": "a_later_word"}))
        .collect();
    let bound = json!({"request_id": "c1", "version": 2, "handle": "a-handle",
        "capabilities": [{"source": "memory", "operations": operations}], "unsupported": unsupported,
        "scope": {"workspace": "ws", "principal": "reference-writer"}});
    Some(bound.to_string())
}

const PUT: [&str; 6] = ["ws", "put", "a-lamp", "FACT", "a velvet\nharbor", ""];
const UNAVAILABLE: &str = r#""outcome":"unavailable""#;
const WRITTEN: &str = r#""outcome":"written","key":"k-1","revision":1"#;
const DENIED: &str = r#""outcome":"denied""#;
const REUSED: &str = r#""refusal":"write_id_reused""#;
const UNKNOWN: &str = "reference_writer: the write's outcome is unknown: it may stand";
const EARLIER: &str =
    "reference_writer: the write was denied; where an earlier start sent it, that send may stand";
const UNREADABLE: &str = "reference_writer: an answer holds a word this client does not know";

/// A Read's content at revision 1, of the scope `scope`.
fn content(scope: &str) -> String {
    format!(
        r#""outcome":"content","revision":1,"content":{{"category":"FACT","summary":"a velvet harbor","rationale":""}},"provenance":{{"source_kind":"assistant","lineage":"l","scope":"{scope}"}}"#
    )
}

/// A write that is answered `unavailable` is sent again three times and no more, each time with the same members under
/// another request id. The example says that the outcome is unknown behind the last, behind a `denied` that follows one,
/// and where the gateway ends with no answer or gives none in time, and ends with 1; behind a `denied` alone it says
/// that a send of an earlier start may stand, and behind a refusal that settles the earlier send it says nothing. One whose
/// third send is answered `written` ends with 0. Rejects an example with no bound, one that gives up at the first answer,
/// one that takes a new `write_id`, one that sends behind a line that has no answer, one that drops a write that may stand
/// without a word, and one that calls a settled one unknown.
#[test]
fn the_reference_writer_sends_an_unavailable_write_three_times_again_and_no_more() {
    let program = example("reference_writer");
    let binds = bound(&["read", "write"], &[]);
    #[rustfmt::skip]
    let rows = [
        (vec![UNAVAILABLE; 9], 4, 4, 1, Some(UNKNOWN)),
        (vec![UNAVAILABLE, UNAVAILABLE, WRITTEN], 3, 3, 0, None),
        (vec![UNAVAILABLE, DENIED, WRITTEN], 2, 2, 1, Some(UNKNOWN)),
        (vec![UNAVAILABLE, REUSED, WRITTEN], 2, 2, 1, None),
        (vec![DENIED, WRITTEN], 1, 1, 1, Some(EARLIER)),
        (vec![], 1, 0, 1, Some(UNKNOWN)),
        (vec!["", WRITTEN], 1, 0, 1, Some(UNKNOWN)),
        (vec![r#""refusal":"a_later_word""#, WRITTEN], 1, 0, 1, Some(UNREADABLE)),
    ];
    for (answers, sends, prints, code, says) in rows {
        let mut played = played(&program, &PUT, binds.clone(), &answers);
        assert_eq!(
            (played.code, played.sent.len()),
            (code, sends),
            "{answers:?}: {:?}",
            played.said
        );
        assert_eq!(played.said, Vec::from_iter(says), "{answers:?}");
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
        let content = json!({"category": "FACT", "summary": "a velvet\nharbor", "rationale": ""});
        let write = json!({"write": {"request_id": null, "handle": "a-handle", "source": "memory",
            "write_id": "a-lamp", "deadline_ms": 5000, "put": {"content": content}}});
        assert_eq!(played.sent, vec![write; sends]);
    }
}

/// Where standard output takes no line, the example ends with 1, sends nothing more, and says what the answer says of the
/// write: that it took effect behind `written`, that its outcome is unknown behind `unavailable`, and that an earlier
/// start's send may stand behind a first `denied`. Rejects one that ends without a word of a write that stands or may stand.
#[test]
fn the_reference_writer_says_what_a_write_did_that_it_cannot_print() {
    let program = example("reference_writer");
    let unprinted = "reference_writer: an answer could not be printed";
    let took_effect = "reference_writer: the write took effect";
    for (answer, says) in [
        (WRITTEN, Some(took_effect)),
        (UNAVAILABLE, Some(UNKNOWN)),
        (DENIED, Some(EARLIER)),
    ] {
        // The reader of the pipe is gone.
        let (_, printer) = std::io::pipe().expect("a pipe");
        let binds = bound(&["read", "write"], &[]);
        let played = played_to(printer.into(), &program, &PUT, binds, &[answer, WRITTEN]);
        assert_eq!((played.code, played.sent.len()), (1, 1), "{answer}");
        let said = [unprinted].into_iter().chain(says);
        assert_eq!(played.said, Vec::from_iter(said), "{answer}");
    }
}

/// An act goes out only where the build lists its operation and the binding serves it: a Read is sent to a build that lists
/// no `write` and on a binding that serves none, and a write to neither. The Bind names the directory given, and none where
/// none is. Rejects an example that asks for `write` ahead of a Read, one that goes by the build's capability alone, and one
/// that binds another directory.
#[test]
fn the_reference_writer_sends_an_act_only_where_the_binding_serves_it() {
    let program = example("reference_writer");
    let mapped = ["--existing-project", "/quay"];
    for binds in [
        bound(&["find", "read"], &[]),
        bound(&["read", "write"], &["write"]),
    ] {
        let unserved = played(&program, &PUT, binds.clone(), &[WRITTEN]);
        let nothing = (1, vec![], vec![]);
        assert_eq!((unserved.code, unserved.printed, unserved.sent), nothing);
        assert_eq!(
            unserved.said,
            ["reference_writer: the binding serves no `write` of `memory`"]
        );
        let bind = &unserved.bind["bind"];
        assert_eq!(bind["operations"], json!(["read", "write"]), "{bind}");
        assert_eq!(bind["workspace"], "ws", "{bind}");
        assert!(bind.get("directory").is_none(), "{bind}");

        let read = [&mapped[..], &["ws", "read", "k-1", "1"]].concat();
        let served = played(&program, &read, binds, &[&content("workspace")]);
        assert_eq!(
            (served.code, served.sent.len()),
            (0, 1),
            "{:?}",
            served.said
        );
        assert_eq!(served.printed[0]["content"]["summary"], "a velvet harbor");
        let bind = &served.bind["bind"];
        assert_eq!(bind["directory"], "/quay", "{bind}");
        assert_eq!(bind["existing_project"], true, "{bind}");
    }
    let write_alone = played(
        &program,
        &["ws", "read", "k-1", "1"],
        bound(&["write"], &[]),
        &[&content("workspace")],
    );
    assert_eq!((write_alone.code, write_alone.sent), (1, vec![]));
}

/// A Read that is answered `changed` at each send is followed three times, each time by both members of the pair that the
/// answer names, and ends with 1; content behind a follow ends with 0. One that gets no answer, or content that has no line
/// since it holds a word of a later build, is said, and ends with 1. Rejects a follow with no bound, one that takes the key or
/// the revision alone, and one that ends with 0 behind content that it did not print.
#[test]
fn the_reference_writer_follows_changed_three_times_and_no_more() {
    let program = example("reference_writer");
    let read = ["ws", "read", "k-1", "1"];
    let binds = bound(&["read", "write"], &[]);
    let pairs = [("k-2", 1), ("k-2", 5), ("k-3", 4), ("k-3", 6), ("k-3", 7)];
    let changed = pairs.map(|(key, revision)| {
        format!(r#""outcome":"changed","key":"{key}","revision":{revision}"#)
    });
    let changed = changed.each_ref().map(String::as_str);
    let asked = |played: &Played| {
        let pair = |line: &Value| {
            (
                line["read"]["key"].clone(),
                line["read"]["revision"].clone(),
            )
        };
        Vec::from_iter(played.sent.iter().map(pair))
    };
    let named = |count: usize| {
        let pairs = [("k-1", 1)].into_iter().chain(pairs).take(count);
        Vec::from_iter(pairs.map(|(key, revision)| (json!(key), json!(revision))))
    };
    let followed = played(&program, &read, binds.clone(), &changed);
    assert_eq!((followed.code, followed.printed.len()), (1, 4));
    assert_eq!(asked(&followed), named(4));

    let answers = [changed[0], &content("workspace")];
    let found = played(&program, &read, binds.clone(), &answers);
    assert_eq!(
        (found.code, found.printed.len()),
        (0, 2),
        "{:?}",
        found.said
    );
    assert_eq!(asked(&found), named(2));
    let unreadable = played(&program, &read, binds.clone(), &[&content("a_later_word")]);
    assert_eq!((unreadable.code, unreadable.printed), (1, vec![]));
    assert_eq!(unreadable.said, [UNREADABLE]);

    let unanswered = played(&program, &read, binds, &[]);
    assert_eq!((unanswered.code, unanswered.printed), (1, vec![]));
    assert_eq!(
        unanswered.said,
        ["reference_writer: the Read got no answer"]
    );
}

/// A refused Bind is printed and ends with 1, a gateway that does not start or that ends ahead of the Bind's answer is said,
/// and a command line that states no act, an act without one of its parts, a revision that is no number, a text outside
/// UTF-8, a gateway with no `--` ahead of it or no gateway ends with 2 and starts nothing. Rejects an example that writes the
/// gateway's own launcher as the text that the command line left out.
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
    nowhere.args(["ws", "read", "k-1", "1", "--", "/nowhere/at-all"]);
    let (code, printed, said) = ended(nowhere);
    assert_eq!((code, printed), (1, vec![]));
    assert!(
        said[0].starts_with("reference_writer: the gateway did not start: "),
        "{said:?}"
    );
    let unbound = played(&program, &PUT, None, &[]);
    assert_eq!((unbound.code, unbound.sent), (1, vec![]));
    assert_eq!(
        unbound.said,
        ["reference_writer: the Bind got no usable answer"]
    );
    let starts = "echo started >&2";
    #[rustfmt::skip]
    let refused = [
        &["ws"][..],
        &["ws", "find", "k-1", "1", "--", "sh", "-c", starts],
        &["ws", "read", "k-1", "one", "--", "sh", "-c", starts],
        &["ws", "read", "k-\u{ff}", "1", "--", "sh", "-c", starts],
        &["ws", "read", "k-1", "1", "sh", "-c", starts],
        // A launcher ahead of the gateway would take the place of the text that is not there.
        &["ws", "put", "a-lamp", "FACT", "a velvet harbor", "--", "env", "sh", "-c", starts],
        &["ws", "correct", "a-lamp", "k-1", "1", "FACT", "a velvet harbor", "--", "env", "sh", "-c", starts],
        &["ws", "read", "k-1", "1"],
        &["ws", "put", "a-lamp", "FACT", "a velvet harbor"],
        &["--existing-project", "/quay"],
    ];
    for args in refused {
        let mut command = Command::new(&program);
        // U+00FF stands for the byte of that number, which is no UTF-8.
        command.args(args.iter().map(|arg| match arg.strip_suffix('\u{ff}') {
            Some(start) => OsString::from_vec([start.as_bytes(), b"\xff"].concat()),
            None => arg.into(),
        }));
        let (code, printed, said) = ended(command);
        assert_eq!((code, printed), (2, vec![]), "{args:?}");
        assert!(said[0].starts_with("usage: reference_writer "), "{said:?}");
        assert!(!said.contains(&"started".to_owned()), "{args:?}: {said:?}");
    }
}
