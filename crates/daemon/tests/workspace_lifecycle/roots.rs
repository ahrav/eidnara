//! The data root that the line of each `workspace` command ends with: two roots that hold one workspace id each, and the
//! roots whose path or whose refusal is no plain one. The other modules hold the end of every line that they compare, a
//! `pending` one among them, by [`ended_under`].

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use portable_gateway::unmapped_root;
use serde_json::Value;

use super::command::printed;
use super::files::{commit, send, start};
use super::scene::*;
use super::support::gateway_process::{
    GatewayProcess, bind, ended, handle_of, private_dir, show_command, workspace_command,
};

const WORKSPACE: [&str; 2] = ["--workspace", "ws-1"];

/// The status of each command under `root`, its line on standard output, less the time of an archive, and its line on
/// standard error, less the root.
fn each_command(root: &Path) -> Vec<(i32, Value, String)> {
    let commands: [(&str, &[&str]); 5] = [
        ("show", &[]),
        ("erase-record", &["--key", "note", "--operator", OPERATOR]),
        ("delete-memory", &["--operator", OPERATOR]),
        ("archive", &["--operator", OPERATOR]),
        ("restore", &["--operator", OPERATOR]),
    ];
    let run = |(name, rest): (&str, &[&str])| {
        let args = [&WORKSPACE[..], rest].concat();
        let (status, stdout, line) = ended_under(root, workspace_command(root, name, &args));
        let mut answer = printed(&stdout);
        if let Some(answer) = answer.as_object_mut() {
            answer.remove("at");
        }
        (status, answer, line)
    };
    commands.map(run).to_vec()
}

/// Two data roots with one workspace id each, as two organizations that chose one name have them: the gateway's line of
/// its bound Bind and the line of each command, applied and refused, differ in the root that they name, and beside the
/// two times in nothing else.
///
/// Rejects a line that names no root, one that names it for an applied act alone, and one that names another root than
/// the launch's own.
#[tokio::test]
async fn two_data_roots_with_one_workspace_id_are_told_apart_by_the_root_of_each_line() {
    let homes = [private_dir(), private_dir()];
    let roots = homes.map(|home| {
        let root = std::fs::canonicalize(home.path()).expect("the root resolves");
        (home, root)
    });
    let mut told = Vec::new();
    for (_, root) in &roots {
        let daemon = start(root);
        let project = unmapped_root("ws-1");
        let request = commit(&project, "note", vec![insert("note", "note")]);
        let answer = send(&daemon, &project, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");

        let mut gateway = GatewayProcess::start(root, &[]);
        handle_of(&gateway.exchange(&bind("b-1", "ws-1")), "b-1");
        let (_, _, log) = gateway.finish();
        let line = log.lines().next().expect("the Bind's line");
        let mut line: Value = serde_json::from_str(line).expect("a JSON line");
        let members = line.as_object_mut().expect("an object");
        let named = members.remove("data_root");
        assert_eq!(named, Some(Value::from(root.to_str().unwrap())), "{log}");
        for time in ["duration_us", "wait_us"] {
            assert!(members.remove(time).is_some(), "{log}");
        }

        let applied = each_command(root);
        daemon.shutdown();
        let refused = each_command(root);
        let statuses = |runs: &[(i32, Value, String)]| -> Vec<i32> {
            runs.iter().map(|(status, ..)| *status).collect()
        };
        assert_eq!(statuses(&applied), [0; 5], "{applied:?}");
        assert_eq!(statuses(&refused), [1; 5], "{refused:?}");
        told.push((line, applied, refused));
    }
    assert_eq!(told[0], told[1], "a line differs in more than its root");
}

/// Makes `directory` and what is missing above it, closed to other users.
fn private_dirs(directory: &Path) {
    let mut private = std::fs::DirBuilder::new();
    std::os::unix::fs::DirBuilderExt::mode(&mut private, 0o700);
    private.recursive(true).create(directory).unwrap();
}

/// A root whose path holds a line feed leaves the line one line, with `?` in its place, as the refusal of such a root has
/// it, and one that a link leads to is named by its own path. Where a directory above the root is refused, the refusal
/// names that directory alone, so the line names the root behind it; where the root itself is, by its mode or by a denied
/// open and however it is spelled, the refusal has named it. A directory that the caller gave and whose path holds the
/// root's with a colon behind it is no such refusal.
#[test]
fn a_line_stays_one_line_and_names_a_root_that_its_refusal_does_not() {
    let scratch = private_dir();
    let scratch = std::fs::canonicalize(scratch.path()).unwrap();
    let (broken, open) = (scratch.join("a\nb"), scratch.join("open"));
    let (below, plain) = (open.join("data"), scratch.join("plain"));
    let checkout = scratch.join("plain: old");
    for (directory, mode) in [
        (&broken, 0o700),
        (&open, 0o777),
        (&below, 0o700),
        (&plain, 0o700),
        (&checkout, 0o700),
        (&checkout.join(".git"), 0o700),
        (&checkout.join("api"), 0o700),
    ] {
        std::fs::create_dir(directory).unwrap();
        std::fs::set_permissions(directory, std::fs::Permissions::from_mode(mode)).unwrap();
    }
    let ends = |root: &Path, line: String| {
        let line = format!("eidnara-host workspace: {line}\n");
        let ended = ended(show_command(root, &WORKSPACE));
        assert_eq!(ended, (1, String::new(), line), "{root:?}");
    };
    let shown = broken.display().to_string().replace('\n', "?");
    let unreachable = format!("show refused with {NO_DAEMON}; nothing was written");
    ends(&broken, format!("{unreachable}; data root: {shown}"));
    let linked = scratch.join("linked");
    std::os::unix::fs::symlink(&plain, &linked).unwrap();
    ends(
        &linked,
        format!("{unreachable}; data root: {}", plain.display()),
    );
    let insecure = format!(
        "refusing insecure managed directory ancestor at {}: wrong type, owner, mode, or link count; nothing was written",
        open.display()
    );
    ends(
        &below,
        format!("{insecure}; data root: {}", below.display()),
    );
    ends(&open.join(""), insecure);

    // The default root, by the variable's absence, below a home directory of the test's own.
    let default = scratch.join(".local/share");
    private_dirs(&default);
    let mut unnamed = show_command(&plain, &WORKSPACE);
    unnamed.env_remove("XDG_DATA_HOME").env("HOME", &scratch);
    let (_, _, line) = ended_under(&default, unnamed);
    assert_eq!(line, format!("eidnara-host workspace: {unreachable}\n"));

    // The superuser opens a directory of mode 0000 all the same.
    if !rustix::process::geteuid().is_root() {
        let closed = scratch.join("closed");
        let within = closed.join("data");
        private_dirs(&within);
        let set = |mode| {
            std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        set(0o000);
        let lines = [&closed, &within].map(|root| ended(show_command(root, &WORKSPACE)).2);
        set(0o700);
        let denied = format!(
            "eidnara-host workspace: instance open_component failed for {}: Permission denied (os error 13); nothing was written",
            closed.display()
        );
        let named = format!("{denied}; data root: {}\n", within.display());
        assert_eq!(lines, [format!("{denied}\n"), named]);
    }

    let given = checkout.join("api");
    let given = given.to_str().unwrap();
    let args = [
        &WORKSPACE[..],
        &["--directory", given, "--operator", OPERATOR],
    ]
    .concat();
    let (status, _, line) = ended_under(&plain, workspace_command(&plain, "delete-memory", &args));
    let refused = format!("eidnara-host workspace: delete refused: {given} is inside ");
    assert!(status == 1 && line.starts_with(&refused), "{line}");
}
