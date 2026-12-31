//! The data root in the log of `eidnara-host gateway`: which lines name it, and that they name the root that the launch
//! takes, the default one among them. The default root is that of a home directory of the test's own.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::Path;
use std::process::Command;

use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::process::run;
use super::{commit_answer, insert_decision, open_stores, route_on};
use crate::support::gateway_process::{
    GatewayProcess as Process, bind, find, gateway_command, handle_of, private_dir, read,
};

/// Each line of `log` by its outcome, or by its event where it has none, and the root that it names.
fn named(log: &str) -> Vec<(String, Option<Value>)> {
    let named = |line: &str| {
        let note: Value = serde_json::from_str(line).expect("a JSON line");
        let word = note.get("outcome").unwrap_or(&note["event"]);
        let word = word.as_str().expect("a word").to_owned();
        (word, note.get("data_root").cloned())
    };
    log.lines().map(named).collect()
}

/// A gateway launched without `XDG_DATA_HOME` names the default root, and one launched with it the root that it gives:
/// on the line of its bound Bind and on no other, those of a refused Bind ahead of it and behind it among them. The tool
/// mode names it on the line of its launch, bound or refused, and on no line of a call.
///
/// Each launch finds the memory of the root that its line names. Rejects a line that names one root over the memory of the
/// other, one that repeats the variable, which the default root's launch does not have, one that repeats the root as it
/// is spelled, through a link, a root on every line of the log, and a refused launch that leaves out where it looked.
#[tokio::test]
async fn the_line_of_a_bound_bind_and_of_a_tool_launch_names_the_launchs_own_root() {
    let kept = (private_dir(), private_dir());
    let [home, other] = [&kept.0, &kept.1].map(|kept| std::fs::canonicalize(kept.path()).unwrap());
    let default = home.join(".local/share");
    let mut private = std::fs::DirBuilder::new();
    private
        .recursive(true)
        .mode(0o700)
        .create(&default)
        .unwrap();
    // The home directory is named through a link, which the root that serves does not hold.
    let linked = other.join("home");
    std::os::unix::fs::symlink(&home, &linked).unwrap();
    let no_tier = home.join("no-user-tier");
    let mut serving = Vec::new();
    // One workspace id under both roots, with a memory of its own in each.
    for (root, key) in [(&*default, "of-default"), (&*other, "of-other")] {
        let (fixture, client) = open_stores(root, &no_tier).await;
        let project = unmapped_root("ws-1");
        let route = route_on(&client, &project, "opencode", "writer").await;
        let operations = vec![insert_decision(key, "a lantern", json!({}))];
        let answer = commit_answer(&client, route, &project, "writer", key, operations).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        client.close_route(route).await.unwrap();
        serving.push((fixture, client));
    }
    let unserved = {
        let mut unserved = bind("b-0", "ws-1");
        unserved["bind"]["versions"] = json!([3]);
        unserved
    };
    for (variable, root, key) in [
        (None, &*default, "of-default"),
        (Some(&*other), &*other, "of-other"),
    ] {
        let launch = |args: &[&str]| {
            let mut command: Command = gateway_command(root, args);
            command.env_remove("XDG_DATA_HOME").env("HOME", &linked);
            command.envs(variable.map(|root| ("XDG_DATA_HOME", root)));
            Process::spawn(command)
        };
        let root = Some(json!(root));
        let line = |word: &str, root: &Option<Value>| (word.to_owned(), root.clone());

        let mut gateway = launch(&[]);
        gateway.exchange(&unserved);
        let handle = handle_of(&gateway.exchange(&bind("b-1", "ws-1")), "b-1");
        let found = gateway.exchange(&find("f-1", &handle, "lantern"));
        assert_eq!(found["results"][0]["key"], key, "{variable:?}: {found}");
        gateway.exchange(&read("r-1", &handle, "no-such-key", 1));
        gateway.exchange(&bind("b-2", "ws-2"));
        let (_, _, log) = gateway.finish();
        let lines = [
            line("unsupported_version", &None),
            line("bound", &root),
            line("complete", &None),
            line("missing", &None),
            line("already_bound", &None),
            line("input_ended", &None),
        ];
        assert_eq!(named(&log), lines, "{variable:?}: {log}");

        let mut tools = launch(&["--tools", &bind("launch", "ws-1")["bind"].to_string()]);
        let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
            "name": "memory_find", "arguments": {"query": "lantern", "sources": ["memory"], "limit": 8}}});
        let found = tools.exchange(&call);
        let results = &found["result"]["structuredContent"]["results"];
        assert_eq!(results[0]["key"], key, "{variable:?}: {found}");
        let (_, _, log) = tools.finish();
        let lines = [
            line("bound", &root),
            line("complete", &None),
            line("input_ended", &None),
        ];
        assert_eq!(named(&log), lines, "{variable:?}: {log}");

        let refused = launch(&["--tools", &unserved["bind"].to_string()]);
        let (_, _, log) = refused.finish();
        let lines = [line("unsupported_version", &root)];
        assert_eq!(named(&log), lines, "{variable:?}: {log}");
    }
}

/// A root whose path holds a line feed is escaped, so the line stays one line, and one that is not UTF-8 is written with
/// the replacement character. A launch that takes no root names none.
#[test]
fn a_root_that_is_no_plain_text_leaves_the_line_whole_and_no_root_is_no_member() {
    let scratch = private_dir();
    let bind = bind("launch", "ws-1")["bind"].to_string();
    let log = |root: &Path| {
        let output = run(root, &["--tools", &bind], b"");
        assert_eq!(output.status.code(), Some(3), "{output:?}");
        String::from_utf8(output.stderr).expect("UTF-8 log")
    };
    let real = std::fs::canonicalize(scratch.path()).expect("its real path");
    let within = real.to_str().expect("a UTF-8 path");
    for (name, shown) in [(&b"a\nb"[..], "a\nb"), (b"a\xffb", "a\u{fffd}b")] {
        let root = real.join(OsStr::from_bytes(name));
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&root)
            .unwrap();
        let text = log(&root);
        let shown = json!(format!("{within}/{shown}"));
        let line = ("daemon_unreachable".to_owned(), Some(shown));
        assert_eq!(named(&text), [line], "{text}");
    }
    let text = log(Path::new("relative"));
    let (notice, line) = text.split_once('\n').expect("two lines");
    assert!(
        notice.starts_with("eidnara-host gateway: no data directory"),
        "{text}"
    );
    assert_eq!(named(line), [("daemon_unreachable".to_owned(), None)]);
}

/// A gateway with no `--tools` whose Bind reaches no daemon names, on that Bind's line, the root that it looked under, as
/// the tool mode's refused launch does: a launch that left the variable out reads there which root was meant. Rejects a
/// gateway that names a root behind `bound` alone.
#[test]
fn a_bind_that_reaches_no_daemon_names_the_root_it_looked_under() {
    let scratch = private_dir();
    let root = std::fs::canonicalize(scratch.path()).expect("its real path");
    let mut line = bind("b-1", "ws-1").to_string();
    line.push('\n');
    let output = run(&root, &[], line.as_bytes());
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let log = String::from_utf8(output.stderr).expect("UTF-8 log");
    let lines = [
        ("daemon_unreachable".to_owned(), Some(json!(root))),
        ("input_ended".to_owned(), None),
    ];
    assert_eq!(named(&log), lines, "{log}");
}
