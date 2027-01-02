//! The operator's command `eidnara-host profile give` and the routed write behind it (`user_profile.give`,
//! `docs/host-wire-protocol.md`, Section 7.25): whose the lines of an earlier build become, and what it leaves.

use std::path::Path;
use std::process::Command;

use daemon::kernel_route_fixtures::route_request;
use rusqlite::{Connection, params};

use super::delete::MEMORY_STORE;
use super::files::{send, start};
use super::support::gateway_process::{ended, private_dir};

/// Runs the command with `args` under `root`: its status, its standard output and its standard error.
fn profile(root: &Path, args: &[&str]) -> (i32, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_eidnara-host"));
    command.arg("profile").args(args);
    command.env_clear().env("XDG_DATA_HOME", root);
    ended(command)
}

/// Each row of the table of profiles: its `status` and its line.
fn rows(store: &Connection) -> Vec<(String, String)> {
    let all = "SELECT status, content FROM user_memories ORDER BY status, promoted_at, id";
    let mut all = store.prepare(all).unwrap();
    let rows = all.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
    rows.unwrap().collect::<Result<_, _>>().unwrap()
}

/// Two lines that an earlier build stored name nobody. The command gives them to the person that it names, in their order,
/// and the unnamed rows stay. Behind it that person has a profile, which a second run leaves, and with no unnamed row there
/// is nothing to give. Rejects a command that takes the rows away from a name that was mistyped, one that puts the old
/// lines in the place of newer ones, and one that prints a line or a name.
#[tokio::test]
async fn give_makes_the_unnamed_lines_the_profile_of_the_person_that_it_names() {
    let root = private_dir();
    let root = root.path();
    let daemon = start(root);
    let project = root.join("project");
    std::fs::create_dir(&project).unwrap();
    // The answer comes once both of the daemon's stores are open.
    let show = route_request("kernel.project.show", "operator", &project);
    send(&daemon, &project, show).await;
    let store = Connection::open(root.join(MEMORY_STORE)).unwrap();
    for (place, line) in (0_i64..).zip(["Answers in Latin.", "Writes long letters."]) {
        let insert = "INSERT INTO user_memories (content, promoted_at) VALUES (?1, ?2)";
        store.execute(insert, params![line, place]).unwrap();
    }
    let give = || profile(root, &["give", "--principal", "alice"]);
    let answer = |status: i32, line: &str| (status, format!("{line}\n"), String::new());
    assert_eq!(give(), answer(0, r#"{"kind":"given","lines":2}"#));
    // `printf 'eidnara.principal.v1\0\0\0\0\0\0\0\5alice' | sha256sum`.
    let alice = "principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5";
    let given = ["active", alice].map(|whose| {
        ["Answers in Latin.", "Writes long letters."]
            .map(|line| (whose.to_owned(), line.to_owned()))
    });
    assert_eq!(rows(&store), given.concat());

    let newer = "UPDATE user_memories SET content = 'Answers in Danish.' WHERE status = ?1";
    store.execute(newer, [alice]).unwrap();
    let before = rows(&store);
    let kept = r#"{"kind":"terminal","terminal":"has_profile"}"#;
    assert_eq!(give(), answer(1, kept));
    assert_eq!(rows(&store), before);

    store.execute("DELETE FROM user_memories", []).unwrap();
    let none = r#"{"kind":"terminal","terminal":"no_unnamed_profile"}"#;
    assert_eq!(give(), answer(1, none));
    assert_eq!(rows(&store), []);
    drop(daemon);
}

/// A name that is left out, that is another option or that no route takes reaches no daemon, and is not repeated.
#[test]
fn give_takes_one_name_alone() {
    let root = private_dir();
    let long = "a".repeat(257);
    let (takes, name) = (
        "profile takes give --principal <name>",
        "--principal requires 1 to 256 bytes",
    );
    for (args, reason) in [
        (&[][..], takes),
        (&["give"], takes),
        (&["give", "--principal"], takes),
        (&["give", "--principal", "alice", "bob"], takes),
        (&["take", "--principal", "alice"], takes),
        (&["give", "--principal", ""], name),
        (&["give", "--principal", "--help"], name),
        (&["give", "--principal", &long], name),
    ] {
        let (status, stdout, stderr) = profile(root.path(), args);
        assert_eq!((status, &*stdout), (2, ""), "{args:?}: {stderr}");
        assert!(stderr.contains(reason), "{args:?}: {stderr}");
        assert!(
            !stderr.contains("alice") && !stderr.contains(&long),
            "{stderr}"
        );
    }
}
