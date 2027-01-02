//! The operator's command `eidnara-host workspace export` and the routed read behind it (`kernel.project.export`,
//! `docs/host-wire-protocol.md`, Section 7.23): what of a workspace its file holds and leaves out, and what is refused.

use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use daemon::attestation_verifier::attest::Identity;
use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{
    ensure_route_scope, ingest_request, intent, memory_decision_spec, route_identity,
    route_request, sha256_hex,
};
use daemon::memory_reviewer::settlement::accept_selected_proposal;
use host_runtime::{RouteTarget, TargetKind};
use kernel::{
    AdmissionEvent, AdmissionRequest, ArtifactIngestRequest, DecisionSpec, EventKind,
    ProposalAction, ProposalTarget, Sensitivity, SettlementEffect, SourceClass, TaintClass,
};
use portable_gateway::unmapped_root;
use rusqlite::Connection;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::command::Scripted;
use super::delete::{bind_as, put};
use super::files::{commit, send_as, start};
use super::import::{done, headed, import_in};
use super::route::write;
use super::scene::*;
use super::show::{put_for, stored};
use super::support::direct_host::{FixtureProcess, request_json, wait_for_store};
use super::support::gateway_process::{ended, private_dir, workspace_command};
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, envelope, retire_decision, state_kind,
};
use super::support::memory_reviewer_publish::{
    PROJECT, activate_module_authority, begin_job, kernel_incarnation, now_ms, proposal,
    publish_proposal,
};

pub const SUBJECT: &str = "workspace-a";
/// The term of the subject as `sha256sum` gives it, over the bytes of its root, whose last digest is that of
/// `printf 'eidnara.portable.workspace.v1\0workspace-a'`.
const SUBJECT_TERM: &str =
    "project:d75c684cf50052de4bc73c4a5ce46d3463deb053f1a95850fc649a89b53da738";
const METHOD: &str = "kernel.project.export";
/// The most revisions that one export carries.
pub const BOUND: usize = 8192;
/// The line behind a file that names persons, and behind one that names nobody.
const WRITTEN: [&str; 2] = [
    "eidnara-host workspace: the file holds this workspace's memories and nothing of another; keep it as you keep the data root. Memories of anyone you did not name are not in this file, and this command does not say whether there are any. Do not delete the workspace before you know.\n",
    "eidnara-host workspace: the file holds this workspace's memories and nothing of another; keep it as you keep the data root. Memories that are kept for one person are not in this file, and this command does not say whether there are any. Do not delete the workspace before you know.\n",
];

/// The terms of two persons as `sha256sum` gives them: `printf 'eidnara.principal.v1\0\0\0\0\0\0\0\5alice'` and
/// `printf 'eidnara.principal.v1\0\0\0\0\0\0\0\3bob'`.
pub const ALICE: &str =
    "principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5";
pub const BOB: &str = "principal:7ad01cc4f26b8562fec5952d4870a35c1480dc092762e5cfad59019fa360d78b";

/// A status, a standard output and a standard error.
pub type Ended = (i32, String, String);

/// Runs the command for the memory that `named` names, with `to` as the file's place. Where `named` holds no person the
/// command is told so.
pub fn export_of(root: &Path, named: &[&str], to: &Path) -> Ended {
    let to = to.to_str().unwrap();
    let mut args = [named, &["--operator", OPERATOR, "--to", to]].concat();
    if !named.contains(&"--principal") {
        args.push("--no-principal");
    }
    ended_under(root, workspace_command(root, "export", &args))
}

/// Runs the command that hands the whole workspace over, as it names neither a person nor nobody.
pub fn export_whole(root: &Path, named: &[&str], to: &Path) -> Ended {
    let to = to.to_str().unwrap();
    let args = [named, &["--operator", OPERATOR, "--to", to]].concat();
    ended_under(root, workspace_command(root, "export", &args))
}

/// The line behind a file of a whole workspace that holds memories of `persons` persons' own.
pub fn written_whole(persons: usize) -> String {
    let whose = match persons {
        0 => "No memory in it is kept for one person.".to_owned(),
        _ => format!(
            "Memories that are kept for one person are in it too, for {persons} in all, each under a digest of the name."
        ),
    };
    format!(
        "eidnara-host workspace: the file holds this workspace's memories and nothing of another; keep it as you keep the data root. {whose}\n"
    )
}

/// The persons for whom these tests keep memories, as the command takes them.
pub const PERSONS: [&str; 6] = [
    "--principal",
    "alice",
    "--principal",
    "bob",
    "--principal",
    "ada",
];

/// [`export_of`] with each of [`PERSONS`] named.
pub fn export_all(root: &Path, named: &[&str], to: &Path) -> Ended {
    export_of(root, &[named, &PERSONS].concat(), to)
}

pub fn export_in(root: &Path, to: &Path) -> Ended {
    export_of(root, &["--workspace", SUBJECT], to)
}

/// Runs `workspace archive` or `workspace restore`.
pub fn set(root: &Path, act: &str, named: &[&str]) {
    let args = [named, &["--operator", OPERATOR]].concat();
    let (status, stdout, stderr) = ended(workspace_command(root, act, &args));
    assert_eq!(status, 0, "{act}: {stdout}{stderr}");
}

fn archive(root: &Path) {
    set(root, "archive", &["--workspace", SUBJECT]);
}

pub fn refused(line: &str) -> Ended {
    let line = format!("eidnara-host workspace: {line}; nothing was written\n");
    (1, String::new(), line)
}

/// The names in the directory `directory`.
pub fn names(directory: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(directory).unwrap();
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// A line that cannot be printed ends an export whose file another one replaced by then, or whose directory gives nothing
/// back: the file that stands there stays, and the operator is told to look for this one. Where the directory cannot be
/// synced, since it can be written and not read, the file is taken back.
///
/// Rejects a file that is taken away by its name alone, one that stays behind a directory that was not synced, and a line
/// that says that nothing was written where a whole copy of the memories remains.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_export_that_cannot_take_its_file_back_says_so() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let daemon = start(&root);
    let project = unmapped_root(SUBJECT);
    put(&daemon, &project, "note", vec![insert("note", "note")]).await;
    archive(&root);
    let config = portable_gateway::GatewayConfig::new(root.join("eidnara/run/connection.json"));
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let mode = |bits: u32| {
        let mode = std::fs::Permissions::from_mode(bits);
        std::fs::set_permissions(scratch.path(), mode).unwrap();
    };
    let remains = "export refused with line_not_printed; a file of this export may remain at the place that --to names or beside it: delete it";
    let export = |name: &str| portable_gateway::WorkspaceExport {
        workspace: SUBJECT.to_owned(),
        directory: None,
        principals: Some(BTreeSet::new()),
        to: scratch.path().join(name),
    };
    let unprinted = || Err(std::io::Error::other("no reader"));
    let replaced = export("replaced");
    let said = replaced.send(&config, |_| {
        std::fs::remove_file(&replaced.to).unwrap();
        std::fs::write(&replaced.to, "theirs").unwrap();
        unprinted()
    });
    assert_eq!(said.await, Err(remains.to_owned()));
    assert_eq!(std::fs::read(&replaced.to).unwrap(), b"theirs");
    if rustix::process::geteuid().is_root() {
        eprintln!("the modes below stop no act of root's, so the cases behind them are left out");
        daemon.shutdown();
        return;
    }
    let held = export("held");
    let said = held.send(&config, |_| {
        mode(0o500);
        unprinted()
    });
    let said = said.await;
    mode(0o700);
    assert_eq!(said, Err(remains.to_owned()));
    let file = std::fs::read_to_string(&held.to).unwrap();
    assert_eq!(revisions(&file).len(), 1);
    let unlisted = export("unlisted");
    mode(0o300);
    let said = unlisted.send(&config, |_| panic!("a line for no file"));
    let said = said.await;
    mode(0o700);
    let unwritten = "export refused with file_not_written; nothing was written";
    assert_eq!(said, Err(unwritten.to_owned()));
    assert_eq!(names(scratch.path()), ["held", "replaced"]);
    daemon.shutdown();
}

/// The member `archive` for the newest archive under `root`, as the Kernel's log has it.
fn archived(root: &Path) -> Value {
    let sql =
        "SELECT actor,recorded_at FROM commit_log WHERE producer='eidnara-daemon/kernel-archive'
               ORDER BY commit_seq DESC LIMIT 1";
    let (operator, at): (String, i64) = kernel(root)
        .query_row(sql, [], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap();
    assert_eq!(operator, OPERATOR);
    json!({"state": "archived", "operator_id": operator, "at_ms": at})
}

pub fn root_of(state: &tempfile::TempDir) -> PathBuf {
    std::fs::canonicalize(state.path()).expect("the root resolves")
}

/// The term of the workspace or the project at `root`, in the form of a scope id of the stores.
pub fn term_of(root: &Path) -> String {
    "project:".to_owned() + &sha256_hex(root.as_os_str().as_encoded_bytes())
}

/// The first line of a file that was written from the workspace of the term `term`.
pub fn head(term: &str) -> String {
    format!(r#"{{"form":"eidnara-workspace-memory","version":1,"workspace":"{term}"}}"#)
}

/// The file's line for a revision whose words [`insert`] or [`supersede`] made of its own id: the members in the order of
/// the file's form, `replaces` and the two terms only where they are given.
pub fn line(id: &str, revision: u64, replaces: &str, state: &str, person: &str) -> String {
    let member = |name: &str, value: &str| match value {
        "" => String::new(),
        value => format!(r#""{name}":"{value}","#),
    };
    let own = member("own", person) + &member("author", person);
    let own = own
        .strip_suffix(',')
        .map_or(String::new(), |own| format!(",{own}"));
    let rationale = if revision == 1 {
        prose(&format!("{id}why"), 12)
    } else {
        String::new()
    };
    format!(
        r#"{{"object_id":"{id}","decision_id":"dec-{id}",{}"revision":{revision},"lineage":"eidnara_memory","source_kind":"assistant","category":"DECISION","sensitivity":"normal","summary":"{}","rationale":"{rationale}","state":"{state}"{own}}}"#,
        member("replaces", replaces),
        prose(id, 12),
    )
}

/// The lines of `file` between its first and its last.
pub fn revisions(file: &str) -> Vec<Value> {
    let lines: Vec<Value> = (file.lines())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    lines[1..lines.len() - 1].to_vec()
}

/// The ids of `count` memories.
fn ids(of: &str, count: usize) -> Vec<String> {
    (0..count).map(|at| format!("{of}{at}")).collect()
}

/// Lays 15 memories of the subject in 17 revisions: seven of the workspace, one of them corrected and one corrected and
/// then retired, and four that each of two persons keeps.
pub async fn lay_fifteen(daemon: &FixtureProcess) {
    let project = unmapped_root(SUBJECT);
    // Rows of one commit stand in the order of their ids, whatever the order in which it wrote them.
    let shared = ids("shared", 7);
    let written = shared.iter().rev().map(|id| insert(id, id)).collect();
    put(daemon, &project, "shared", written).await;
    put_for(daemon, &project, "alice", &ids("hers", 4)).await;
    put_for(daemon, &project, "bob", &ids("his", 4)).await;
    for (key, operation) in [
        (
            "correct",
            supersede("shared0", "corrected", 2, &prose("corrected", 12)),
        ),
        (
            "again",
            supersede("shared1", "retired", 2, &prose("retired", 12)),
        ),
        ("retire", retire_decision("retired")),
    ] {
        put(daemon, &project, key, vec![operation]).await;
    }
}

/// Seven memories of the workspace, one of them corrected and one corrected and then retired, and four that each of two
/// persons keeps, beside another workspace's. The printed line and the file are compared whole: for a run that names both
/// persons, for one that names one of them, and for one that names nobody, whose file and counts are those of a workspace
/// without their records. A run with no word of a person writes the file of the first, and says for how many it is.
///
/// Rejects a copy through Find and Read, which has neither the retired record nor an earlier text and gives each record a
/// new key at revision 1; a file that names a person; one that takes the rows of every workspace of the root; one that
/// holds or counts a record of a person whom the run does not name; a run with no word that is refused, or that leaves
/// out what two persons keep and says nothing of it; and one that holds the workspace's own records once for each
/// person, or a person's behind them all.
#[tokio::test]
async fn an_export_holds_every_record_with_its_keys_and_revisions() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let to = scratch.path().join("memories.jsonl");
    let daemon = start(&root);
    lay_fifteen(&daemon).await;
    let elsewhere = unmapped_root("workspace-b");
    put(
        &daemon,
        &elsewhere,
        "theirs",
        vec![insert("zebrine0", "zebrine")],
    )
    .await;
    put_for(&daemon, &elsewhere, "alice", &["zebrine1".to_owned()]).await;
    let gone = vec![
        insert("zebrine2", "zebrine"),
        mark("zebrine2", "explicit_reject"),
    ];
    for (key, operation) in ["gone", "reject"].into_iter().zip(gone) {
        put(&daemon, &elsewhere, key, vec![operation]).await;
    }
    archive(&root);

    let runs = [
        (false, &["alice", "bob"][..], [15, 17, 8]),
        (true, &["alice", "bob"], [15, 17, 8]),
        (false, &["bob"], [11, 13, 4]),
        (false, &[], [7, 9, 0]),
    ];
    for (is_whole, persons, [records, revisions, kept]) in runs {
        let named = persons.iter().flat_map(|name| ["--principal", name]);
        let args: Vec<&str> = ["--workspace", SUBJECT].into_iter().chain(named).collect();
        let (status, stdout, stderr) = match is_whole {
            true => export_whole(&root, &args[..2], &to),
            false => export_of(&root, &args, &to),
        };
        let written = match is_whole {
            true => written_whole(2),
            false => WRITTEN[usize::from(persons.is_empty())].to_owned(),
        };
        assert_eq!((status, stderr), (0, written), "{stdout}");
        let told = format!(
            r#"{{"records":{records},"revisions":{revisions},"retired":1,"kept_for_one_person":{kept},"left_out":{{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0}},"state":"written"}}"#
        );
        assert_eq!(stdout, format!("{told}\n"));

        let mut lines = Vec::new();
        for (at, id) in ids("shared", 7).iter().enumerate() {
            let state = if at < 2 { "corrected" } else { "live" };
            lines.push(line(id, 1, "", state, ""));
        }
        for (name, of, person) in [("alice", "hers", ALICE), ("bob", "his", BOB)] {
            let kept = if persons.contains(&name) { 4 } else { 0 };
            lines.extend(
                ids(of, kept)
                    .iter()
                    .map(|id| line(id, 1, "", "live", person)),
            );
        }
        lines.push(line("corrected", 2, "shared0", "live", ""));
        lines.push(line("retired", 2, "shared1", "retired", ""));
        let file = std::fs::read_to_string(&to).unwrap();
        assert_eq!(file, headed(&head(SUBJECT_TERM), &lines));
        assert!(!file.contains("zebrine"), "{file}");
        let mode = std::fs::metadata(&to).unwrap().permissions().mode();
        assert_eq!(mode & 0o7777, 0o600);
        assert_eq!(names(scratch.path()), ["memories.jsonl"]);
        std::fs::remove_file(&to).unwrap();
    }
    daemon.shutdown();
}

/// A workspace that was never archived and one whose archive has ended are refused alike, and no file is made. The route
/// answers an archived one with who archived it and when. An archived id under which nothing is stored gives a file of two
/// lines.
///
/// Rejects a command that exports what a write can still change, one that takes an archive which has ended for one, and one
/// that fails where no scope stands.
#[tokio::test]
async fn an_export_of_an_open_workspace_is_refused() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let to = scratch.path().join("memories");
    let daemon = start(&root);
    let project = unmapped_root(SUBJECT);
    put(&daemon, &project, "note", vec![insert("note", "note")]).await;
    let open = refused("archive the workspace first");
    assert_eq!(export_in(&root, &to), open);
    archive(&root);
    // A bare name is taken from the working directory.
    let args = [
        "--workspace",
        SUBJECT,
        "--operator",
        OPERATOR,
        "--to",
        "archived",
        "--no-principal",
    ];
    let mut bare = workspace_command(&root, "export", &args);
    bare.current_dir(scratch.path());
    assert_eq!(ended(bare).0, 0);
    let ask = route_request(METHOD, "operator", &project);
    let answer = send_as(&daemon, &project, None, ask).await;
    assert_eq!(answer["archive"], archived(&root));
    assert_eq!(answer["rows"][0]["object_id"], "note");
    let nothing = ["--workspace", "never-written"];
    set(&root, "archive", &nothing);
    let empty = scratch.path().join("empty");
    let (status, stdout, _) = export_of(&root, &nothing, &empty);
    let told = r#"{"records":0,"revisions":0,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}"#;
    assert_eq!((status, stdout), (0, format!("{told}\n")));
    let whole = headed(&head(&term_of(&unmapped_root(nothing[1]))), &[]);
    assert_eq!(std::fs::read_to_string(&empty).unwrap(), whole);
    std::fs::remove_file(&empty).unwrap();
    set(&root, "restore", &["--workspace", SUBJECT]);
    assert_eq!(export_in(&root, &to), open);
    assert_eq!(names(scratch.path()), ["archived"]);
    daemon.shutdown();
}

/// Each row of both stores and each name under the data root stands behind three exports and one that is refused, and the
/// files are equal. The last one is made under a mask that takes every right away, and its owner alone can read it as
/// well. The restore behind them changes the Kernel's rows that the same comparison reads.
///
/// Rejects a read that commits, a command that stores that it ran, one that writes over the first file, a file that
/// differs from run to run or that its owner cannot read, and a line that counts a person's revisions in the place of
/// their records.
#[tokio::test]
async fn an_export_changes_no_byte_of_the_store() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let to = scratch.path().join("memories");
    let daemon = start(&root);
    let project = unmapped_root(SUBJECT);
    put(&daemon, &project, "note", vec![insert("note", "note")]).await;
    put_for(&daemon, &project, "alice", &["hers".to_owned()]).await;
    let mut corrected = supersede("hers", "hers2", 2, "hers, corrected");
    corrected["spec"]["principal_only"] = json!(true);
    let request = commit(&project, "correct", vec![corrected]);
    let answer = send_as(&daemon, &project, Some("alice"), request).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    archive(&root);
    let before = stored(&root);
    let named = ["--workspace", SUBJECT];
    let (status, stdout, stderr) = export_all(&root, &named, &to);
    let told: Value = serde_json::from_str(&stdout).expect(&stderr);
    let counts = ["records", "revisions", "kept_for_one_person"].map(|count| &told[count]);
    assert_eq!((status, counts), (0, [&json!(2), &json!(3), &json!(1)]));
    let first = std::fs::read(&to).unwrap();
    assert_eq!(export_all(&root, &named, &to), refused("the file exists"));
    assert_eq!(std::fs::read(&to).unwrap(), first);
    let beside = scratch.path().join("beside");
    assert_eq!(export_all(&root, &named, &beside).0, 0);
    assert_eq!(std::fs::read(&beside).unwrap(), first);
    let masked = scratch.path().join("masked");
    let args = ["--workspace", SUBJECT, "--operator", OPERATOR, "--to"];
    let args = [&args[..], &[masked.to_str().unwrap()], &PERSONS].concat();
    let command = workspace_command(&root, "export", &args);
    let mut shell = std::process::Command::new("/bin/sh");
    shell
        .args(["-c", "umask 0777 && exec \"$0\" \"$@\""])
        .arg(command.get_program())
        .args(command.get_args())
        .env_clear()
        .env("XDG_DATA_HOME", &root);
    let (status, _, stderr) = ended(shell);
    assert_eq!(status, 0, "{stderr}");
    let mode = std::fs::metadata(&masked).unwrap().permissions().mode();
    assert_eq!(mode & 0o7777, 0o600);
    assert_eq!(std::fs::read(&masked).unwrap(), first);
    assert_eq!(stored(&root), before);
    set(&root, "restore", &["--workspace", SUBJECT]);
    assert_ne!(stored(&root).0[0], before.0[0]);
    daemon.shutdown();
}

/// Writes the memories `row<n>` of the numbers `rows` in groups of 256, each group in one commit.
async fn lay_rows(daemon: &FixtureProcess, rows: std::ops::Range<usize>) {
    let project = unmapped_root(SUBJECT);
    let rows: Vec<Value> = rows
        .map(|at| {
            let spec = spec(&format!("row{at}"), 1, &format!("row {at}"), "");
            json!({"op": "insert_decision", "spec": spec})
        })
        .collect();
    for part in rows.chunks(256) {
        let key = part[0]["spec"]["object_id"].as_str().unwrap();
        put(daemon, &project, key, part.to_vec()).await;
    }
}

/// A file that stands, a link that leads nowhere, a directory that is not there, a line that nobody reads, a workspace of
/// one revision past the bound of rows, one past the bound of bytes, a store that this build cannot use and a daemon that
/// is gone: each is refused in its line and leaves the directory as it was. At the bound of rows, beside a memory that is
/// left out, and close under that of bytes the export passes. The revision past the bound corrects a memory, so the records
/// stay at it, and the texts of the wide workspace pass the bound as JSON alone. The route's answer past a bound holds no
/// row and no count.
///
/// Rejects a write over a file or through a link, a temporary file that stays, a file whose command ends with status 1, a
/// page that is cut at the bound and read as whole, and a bound that counts what is left out, records in the place of
/// revisions or a text's bytes in the place of its JSON.
#[tokio::test]
async fn an_export_that_fails_leaves_no_file() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let place = |name: &str| scratch.path().join(name);
    let daemon = start(&root);
    lay_rows(&daemon, 0..BOUND).await;
    let project = unmapped_root(SUBJECT);
    let rejected = json!({"op": "disposition", "object_id": "beside", "event": "explicit_reject"});
    put(
        &daemon,
        &project,
        "beside",
        vec![insert("beside", "beside")],
    )
    .await;
    put(&daemon, &project, "reject", vec![rejected]).await;
    archive(&root);

    std::fs::write(place("stands"), "kept").unwrap();
    std::os::unix::fs::symlink(place("nowhere"), place("link")).unwrap();
    let stood = names(scratch.path());
    let exists = refused("the file exists");
    assert_eq!(export_in(&root, &place("stands")), exists);
    assert_eq!(export_in(&root, &place("link")), exists);
    assert_eq!(std::fs::read_to_string(place("stands")).unwrap(), "kept");
    let unwritten = refused("export refused with file_not_written");
    assert_eq!(export_in(&root, &place("absent/memories")), unwritten);
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let to = place("unprinted");
    let args = [
        "--workspace",
        SUBJECT,
        "--operator",
        OPERATOR,
        "--to",
        to.to_str().unwrap(),
        "--no-principal",
    ];
    let output = workspace_command(&root, "export", &args)
        .stdout(writer)
        .output()
        .unwrap();
    let unprinted = (
        output.status.code().unwrap(),
        without_root(&root, &String::from_utf8(output.stderr).unwrap()),
    );
    let (status, _, line) = refused("export refused with line_not_printed");
    assert_eq!(unprinted, (status, line));
    assert_eq!(names(scratch.path()), stood);

    let fits = export_in(&root, &place("fits"));
    let told: Value = serde_json::from_str(&fits.1).expect(&fits.2);
    assert_eq!(
        (&told["records"], &told["left_out"]["hidden"]),
        (&json!(BOUND), &json!(1))
    );
    set(&root, "restore", &["--workspace", SUBJECT]);
    let corrected = supersede("row0", "row0-again", 2, "again");
    put(&daemon, &project, "past", vec![corrected]).await;
    let ask = |project: &Path| route_request(METHOD, "operator", project);
    let past = |over: &str| json!({"state": {"kind": "available"}, "over": over, "archive": {"state": "open"}});
    let answer = send_as(&daemon, &project, None, ask(&project)).await;
    assert_eq!(answer, past("rows"));
    // The import reads its target in pages, and each line of the file stands there.
    let stands = done([BOUND, BOUND, 0], 0);
    assert_eq!(import_in(&root, &place("fits"), &[]), stands);
    archive(&root);
    let stood = names(scratch.path());
    // The memory of two revisions and those behind it fill the first file, and the last memory stands in the second.
    let told = |records: usize, revisions: usize, hidden: u8| {
        let line = format!(
            "{{\"records\":{records},\"revisions\":{revisions},\"retired\":0,\"kept_for_one_person\":0,\"left_out\":{{\"hidden\":{hidden},\"disputed\":0,\"stale\":0,\"erased\":0,\"joined\":0,\"daemon_written\":0}},\"files\":2,\"state\":\"written\"}}\n"
        );
        (0, line, WRITTEN[1].to_owned())
    };
    let more = export_in(&root, &place("more"));
    assert_eq!(more, told(BOUND, BOUND + 1, 1));
    let part = |name: &str| std::fs::read(place(name)).unwrap();
    let digest = |name: &str| format!("{:x}", Sha256::digest(part(name)));
    let list: Value = serde_json::from_slice(&part("more")).unwrap();
    let files = json!([digest("more.1"), digest("more.2")]);
    assert_eq!((&list["count"], &list["files"]), (&json!(2), &files));
    let lines = |name: &str| revisions(&String::from_utf8(part(name)).unwrap());
    let (first, second) = (lines("more.1"), lines("more.2"));
    assert_eq!((first.len(), second.len()), (BOUND, 1));
    assert_eq!(
        (&first[BOUND - 1]["replaces"], &second[0]["object_id"]),
        (&json!("row0"), &json!("row8191"))
    );
    // A file at the name of a set's second file ends the export: its first file is taken back and no list is written.
    std::fs::write(place("taken.2"), "kept").unwrap();
    assert_eq!(export_in(&root, &place("taken")), exists);
    assert_eq!(part("taken.2"), b"kept");

    let wide = unmapped_root("wide");
    let named = ["--workspace", "wide"];
    for at in 0..19 {
        if at == 18 {
            set(&root, "archive", &named);
            assert_eq!(export_of(&root, &named, &place("light")).0, 0);
            set(&root, "restore", &named);
        }
        let text = "\" ".repeat(150_000);
        let spec = spec(&format!("wide{at}"), 1, &text, "");
        let insert = json!({"op": "insert_decision", "spec": spec});
        put(&daemon, &wide, &format!("wide{at}"), vec![insert]).await;
    }
    set(&root, "archive", &named);
    let written = [
        "light", "more", "more.1", "more.2", "taken.2", "heavy", "heavy.1", "heavy.2",
    ];
    let stood = [stood, written.map(str::to_owned).to_vec()].concat();
    let heavy = export_of(&root, &named, &place("heavy"));
    assert_eq!(heavy, told(19, 19, 0));
    assert_eq!((lines("heavy.1").len(), lines("heavy.2").len()), (18, 1));
    let mut past = past("bytes");
    past["archive"] = archived(&root);
    assert_eq!(send_as(&daemon, &wide, None, ask(&wide)).await, past);
    let torn = "UPDATE decisions SET decision_payload=x'7b' WHERE object_id='wide0'";
    let raw = Connection::open(root.join(KERNEL_STORE)).unwrap();
    assert_eq!(raw.execute(torn, []), Ok(1));
    drop(raw);
    let unread = export_of(&root, &named, &place("unread"));
    let unusable = "export refused with store_unsupported";
    assert_eq!(unread, refused(unusable));
    daemon.shutdown();
    let unreached = refused("export refused with daemon_unreachable");
    assert_eq!(export_in(&root, &place("unreached")), unreached);
    let left: BTreeSet<_> = names(scratch.path()).into_iter().collect();
    assert_eq!(left, stood.into_iter().collect());
}

/// Two persons' memories fit one page each and one file together up to its bound of rows. One more of his passes it, and
/// then the run that names both writes two files and their list, and one that names him alone writes one.
///
/// Rejects a bound that holds each person's page alone, whose file the import does not take, and one that counts a record of
/// a person whom the run does not name.
#[tokio::test]
async fn the_persons_of_one_export_share_the_bound_of_one_file() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let daemon = start(&root);
    let project = unmapped_root(SUBJECT);
    let keep = async |person: &str, rows: std::ops::Range<usize>| {
        for from in rows.clone().step_by(256) {
            let kept = (from..rows.end.min(from + 256)).map(|at| {
                let mut own = insert(&format!("{person}{at}"), "kept");
                own["spec"]["principal_only"] = json!(true);
                own
            });
            let request = commit(&project, &format!("{person}{from}"), kept.collect());
            let answer = send_as(&daemon, &project, Some(person), request).await;
            assert_eq!(state_kind(&answer), "available", "{answer}");
        }
    };
    keep("alice", 0..BOUND / 2).await;
    keep("bob", 0..BOUND / 2).await;
    let export = |persons: &[&str], name: &str| {
        let named = persons.iter().flat_map(|person| ["--principal", person]);
        let args: Vec<&str> = ["--workspace", SUBJECT].into_iter().chain(named).collect();
        let (status, stdout, stderr) = export_of(&root, &args, &scratch.path().join(name));
        let told = serde_json::from_str(&stdout).unwrap_or(Value::Null);
        (status, told["records"].clone(), stderr)
    };
    archive(&root);
    let whole = (0, json!(BOUND), WRITTEN[0].to_owned());
    assert_eq!(export(&["alice", "bob"], "both"), whole);
    set(&root, "restore", &["--workspace", SUBJECT]);
    keep("bob", BOUND / 2..BOUND / 2 + 1).await;
    archive(&root);
    let more = (0, json!(BOUND + 1), WRITTEN[0].to_owned());
    assert_eq!(export(&["alice", "bob"], "more"), more);
    let his = (0, json!(BOUND / 2 + 1), WRITTEN[0].to_owned());
    assert_eq!(export(&["bob"], "his"), his);
    assert_eq!(
        names(scratch.path()),
        ["both", "his", "more", "more.1", "more.2"]
    );
    daemon.shutdown();
}

/// The pages of one export are of one archive and of one state of the workspace's own records, or there is no file: the
/// state of the first is the same once more behind the last person's.
///
/// Rejects an export that asks the archive of the first page alone, whose file holds what alice wrote behind a restore; one
/// that tells two archives apart by their second; and one that takes the counts of her page less those of the first, which
/// counts a record of the workspace twice that was hidden at the first page and erased by hers.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_export_of_a_workspace_that_changes_under_it_leaves_no_file() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let host = Scripted::answering(Value::Null);
    let own = host_runtime::wire_digest().to_owned();
    let (stop, running) = host.serve(&root, Some(own)).await;
    let archived = |at_ms: u64| json!({"state": "archived", "operator_id": "o", "at_ms": at_ms});
    let page = |rows: &[&str], [hidden, erased]: [u64; 2], archive: &Value| {
        let rows = rows.iter().map(|id| {
            let person = if *id == "hers" { ALICE } else { "" };
            serde_json::from_str::<Value>(&line(id, 1, "", "live", person)).unwrap()
        });
        json!({
            "state": {"kind": "available"}, "archive": archive, "rows": rows.collect::<Vec<_>>(),
            "snapshot": format!("{hidden}{erased}{archive}"),
            "left_out": {
                "hidden": hidden, "disputed": 0, "stale": 0, "erased": erased, "joined": 0, "daemon_written": 0,
            },
        })
    };
    let [then, again] = [1_000, 1_001].map(archived);
    let ours = |left_out, archive| page(&["ours"], left_out, archive);
    let hers = |left_out, archive| page(&["ours", "hers"], left_out, archive);
    let args = ["--workspace", SUBJECT, "--principal", "alice"];
    let run = |name: &str, answers: [Value; 3]| {
        *host.queue.lock().unwrap() = answers.into();
        export_of(&root, &args, &scratch.path().join(name))
    };
    let whole = run(
        "whole",
        [
            ours([1, 0], &then),
            hers([2, 0], &then),
            ours([1, 0], &then),
        ],
    );
    let told: Value = serde_json::from_str(&whole.1).expect(&whole.2);
    assert_eq!(
        (&told["records"], &told["left_out"]["hidden"]),
        (&json!(2), &json!(2))
    );
    let changed = "eidnara-host workspace: the workspace changed while it was read; nothing was written; run the command again when nothing is changed there\n";
    let changed = (1, String::new(), changed.to_owned());
    let open = json!({"state": "open"});
    for (name, answers) in [
        (
            "restored",
            [
                ours([1, 0], &then),
                hers([1, 0], &open),
                ours([1, 0], &open),
            ],
        ),
        (
            "archived-again",
            [
                ours([1, 0], &then),
                hers([1, 0], &again),
                ours([1, 0], &again),
            ],
        ),
        (
            "erased",
            [
                ours([1, 0], &then),
                hers([1, 1], &then),
                ours([0, 1], &then),
            ],
        ),
        (
            "behind-hers",
            [
                ours([1, 0], &then),
                hers([1, 0], &then),
                ours([1, 0], &again),
            ],
        ),
    ] {
        assert_eq!(run(name, answers), changed, "{name}");
    }
    assert_eq!(names(scratch.path()), ["whole"]);
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}

/// Has the Memory Reviewer propose a revision of `memory` and accepts it, by the acceptance's own writer: no other commit
/// can store a row under such an id. Returns that id.
async fn accept_revision(daemon: &KernelDaemon, memory: &str) -> String {
    let (kernel, store) = (daemon.store(), daemon.memory_store().unwrap());
    let digest = daemon.project_digest();
    let generation = activate_module_authority(&store, daemon.project());
    let (incarnation, now) = (kernel_incarnation(&kernel), now_ms());
    let begun = begin_job(&kernel, &store, &digest, &incarnation, generation, 1, now);
    let (tip, states) = kernel.object_states(&[memory.to_owned()]).unwrap();
    let state = states[0].clone().unwrap();
    let mut revision = proposal();
    revision.action = ProposalAction::Revise;
    revision.new_text = Some(prose("reviewed", 12));
    revision.target = ProposalTarget::Memory(kernel::CanonicalTarget {
        object_id: memory.to_owned(),
        source_revision: state.object.source_revision,
        known_as_of: tip,
        commit_token: state.latest_change_commit_seq.unwrap(),
    });
    let target = revision.target.clone();
    publish_proposal(
        &kernel,
        &store,
        &digest,
        &incarnation,
        &begun,
        now,
        revision,
    );
    let identity = begun.job.causal_identity;
    let body = json!({"causal_identity": identity});
    let read = daemon
        .call(envelope("review.read", daemon.project(), body))
        .await;
    let reference = serde_json::from_value(read["reference"].clone()).unwrap();
    let receipt = store
        .lookup_memory_reviewer_receipt(PROJECT, &identity)
        .unwrap();
    let memstore = store.memory_reviewer_store_incarnation().unwrap();
    let live = (incarnation.as_str(), memstore.as_str());
    let accepted = accept_selected_proposal(
        &kernel, receipt, live, &identity, "accept", &reference, &target,
    );
    match accepted.map(|accepted| accepted.settlement.effect) {
        Ok(SettlementEffect::Revised { object_id, .. }) => object_id,
        other => panic!("the review's revision was not accepted: {other:?}"),
    }
}

/// A memory of the review's own writer that is folded into another.
const FOLDED_REVIEW: &str = "memreview-decision-folded";

/// An id in which the running scan finds a secret, put together here so that no scan of this file finds one.
fn flagged() -> String {
    ["AKIA", "Q7RSTUVWXYZ23456"].concat()
}

/// Lays what a store of an earlier build can hold and no routed commit of this one writes: three copies of the memory
/// `kept`, of which one has a flagged object id, one a flagged lineage and one a lineage longer than a scan reads; a copy
/// of the folded `foldee` under an id of the review's own writer, folded into `survivor2`; a flagged second id for
/// `flaggedfirst`, admissions of an earlier policy for `olderpolicy` and `staleolder`, one with a word that this build does
/// not know for `unknownword`, one that keeps `auditonly` from the search, and none for `unadmitted`.
fn lay_as_an_older_build(root: &Path) {
    let flagged = flagged();
    let long = "unread ".repeat(80_000);
    let copies = [
        ["kept", "copied-long", "a-fourth-id", &long],
        ["foldee", FOLDED_REVIEW, "a-fifth-id", "eidnara_memory"],
        ["kept", &flagged, "a-second-id", "eidnara_memory"],
        ["kept", "copied", "a-third-id", &flagged],
    ];
    let raw = Connection::open(root.join(KERNEL_STORE)).unwrap();
    for [from, object_id, decision_id, lineage] in copies {
        let copy = format!(
            "CREATE TEMP TABLE o AS SELECT * FROM object_registry WHERE object_id='{from}';
             UPDATE o SET object_id='{object_id}', source_id='{lineage}';
             UPDATE o SET superseded_by='survivor2' WHERE superseded_by='survivor';
             INSERT INTO object_registry SELECT * FROM o;
             CREATE TEMP TABLE d AS SELECT * FROM decisions WHERE object_id='{from}';
             UPDATE d SET object_id='{object_id}', decision_id='{decision_id}';
             INSERT INTO decisions SELECT * FROM d;
             CREATE TEMP TABLE a AS SELECT * FROM admission_decisions WHERE subject_object_id='{from}';
             UPDATE a SET subject_object_id='{object_id}', source_id='{lineage}',
                          admission_decision_id=admission_decision_id||'{decision_id}';
             INSERT INTO admission_decisions SELECT * FROM a;
             DROP TABLE o; DROP TABLE d; DROP TABLE a;"
        );
        raw.execute_batch(&copy).unwrap();
    }
    let policy = "UPDATE admission_decisions SET policy_revision=0 WHERE subject_object_id=?1";
    assert_eq!(raw.execute(policy, ["olderpolicy"]), Ok(1));
    assert_eq!(raw.execute(policy, ["staleolder"]), Ok(2));
    let word = "UPDATE admission_decisions SET outcome='of-a-later-build' WHERE subject_object_id='unknownword'";
    assert_eq!(raw.execute(word, []), Ok(1));
    let audited = "UPDATE admission_decisions SET visibility='audit_only' WHERE subject_object_id='auditonly'";
    assert_eq!(raw.execute(audited, []), Ok(1));
    let earlier = "UPDATE decisions SET decision_id=?1 WHERE object_id='flaggedfirst'";
    assert_eq!(raw.execute(earlier, [&flagged]), Ok(1));
    let admission = "DELETE FROM admission_decisions WHERE subject_object_id='unadmitted'";
    assert_eq!(raw.execute(admission, []), Ok(1));
}

/// The operation that gives the memory `id` the word of `event`.
pub fn mark(id: &str, event: &str) -> Value {
    let mut mark = json!({"op": "disposition", "object_id": id, "event": event});
    if ["mark_disputed", "contradict"].contains(&event) {
        mark["evidence_ref"] = json!({"path": "src/lib.rs", "git_object_id": "a".repeat(40)});
    }
    mark
}

/// One record or more of each kind that is left out, a retired one that was rejected among them, and the three signs of a
/// daemon's own writer: a source kind, an id, which a later correction does not take away, and a lineage. The attestation
/// of a carried memory is counted nowhere, and the record that a merge made and the one that another was folded into are
/// carried under their own keys as first revisions. An erased record that was merged counts as erased. A row that a build
/// of an earlier policy admitted counts as disputed, and one with an id that the running scan flags, or behind an earlier
/// revision with such an id or without an admission, as hidden. Behind its retirement a record still takes the class of the
/// evidence that it cites, and a word of the commit that retired it counts. A mark on the last revision of a corrected
/// record counts. An admission with a word that this build does not know reads as a dispute, and a live memory whose text is
/// the one that an erase leaves is carried.
///
/// Rejects a file that holds a text which no read serves or an id that is a secret, one that drops a record in silence, a
/// retired record that is carried whatever hid it, an attestation that stands in the file as a memory of its own, a folded
/// record that stands as an earlier revision of another, and an export that one row of an older build refuses whole.
#[tokio::test]
async fn an_export_leaves_out_and_counts_what_it_cannot_carry() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "cli".to_owned(),
        ..StartOptions::default()
    })
    .await;
    let kinds = [
        "rejected",
        "contradicted",
        "quarantined",
        "retiredone",
        "disputed",
        "staleroot",
        "erased",
        "one",
        "two",
        "three",
        "foldee",
        "reviewable",
        "olderpolicy",
        "staleolder",
        "unknownword",
        "unadmitted",
        "auditonly",
        "flaggedfirst",
        "markedlast",
        "rejectedlast",
        "contradictedlast",
        "quarantinedlast",
        "kept",
    ];
    write(
        &daemon,
        "write",
        kinds.iter().map(|id| insert(id, id)).collect(),
    )
    .await;
    let mut secret = insert("secret", "secret");
    secret["spec"]["sensitivity"] = json!("secret");
    let merged = prose("merged", 12);
    let marks = [
        mark("rejected", "explicit_reject"),
        mark("retiredone", "explicit_reject"),
        mark("contradicted", "contradict"),
        mark("quarantined", "quarantine"),
        mark("staleolder", "mark_stale"),
    ];
    let merge = ["one", "two", "three"].map(|from| supersede(from, "merged", 2, &merged));
    // Each is live when an older memory is folded into it, and no other goes into it.
    let survivors = ["survivor", "survivor2"]
        .map(|id| json!({"op": "insert_decision", "spec": spec(id, 2, id, "")}));
    let literal = marker()["summary"].as_str().unwrap().to_owned();
    let literal = json!({"op": "insert_decision", "spec": spec("literal", 1, &literal, "")});
    for (key, operations) in [
        ("secret", vec![secret]),
        (
            "stalehead",
            vec![supersede(
                "staleroot",
                "stalehead",
                2,
                &prose("stalehead", 12),
            )],
        ),
        ("marks", marks.to_vec()),
        ("retire", vec![retire_decision("retiredone")]),
        ("merge", merge.to_vec()),
        ("survivor", survivors.to_vec()),
        ("fold", vec![supersede("foldee", "survivor", 2, "unused")]),
        ("erase", vec![erase("erased")]),
        ("erase-joined", vec![erase("two")]),
        ("literal", vec![literal]),
        (
            "admitted",
            vec![supersede(
                "unadmitted",
                "admitted",
                2,
                &prose("admitted", 12),
            )],
        ),
        (
            "cleanhead",
            vec![supersede(
                "flaggedfirst",
                "cleanhead",
                2,
                &prose("cleanhead", 12),
            )],
        ),
    ] {
        write(&daemon, key, operations).await;
    }
    for (id, event) in [
        ("markedlast", "mark_disputed"),
        ("rejectedlast", "explicit_reject"),
        ("contradictedlast", "contradict"),
        ("quarantinedlast", "quarantine"),
    ] {
        write(&daemon, id, vec![mark(id, event), retire_decision(id)]).await;
    }
    // The same words by an agent of a harness, and by the daemon itself.
    let agent = bind_as(&daemon, 8, daemon.project(), "pi", SESSION, None).await;
    let doubt = vec![mark("disputed", "mark_disputed")];
    let doubt = commit_request(daemon.project(), "doubt", "doubt", doubt);
    let answer = daemon.call_on(agent, doubt).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    let faded = daemon.store().commit(intent("fade"), |envelope| {
        envelope.record_admission(AdmissionRequest {
            candidate_id: None,
            subject_object_id: Some("stalehead".to_owned()),
            source_class: Some(SourceClass::ModelInference),
            taint_class: Some(TaintClass::AssistantInference),
            event: AdmissionEvent {
                kind: EventKind::MarkStale,
                trigger_object_id: None,
                approval_object_id: None,
                evidence_id: None,
                reason: "a review of the daemon".to_owned(),
            },
        })?;
        Ok(String::new())
    });
    faded.unwrap();
    let reviewed = accept_revision(&daemon, "reviewable").await;
    let behind = supersede(&reviewed, "behindreview", 9, &prose("behindreview", 12));
    write(&daemon, "behind", vec![behind]).await;
    let evidence = |key: &str, class: Sensitivity| ArtifactIngestRequest {
        domain_id: "memory".to_owned(),
        ..ingest_request(key, b"the bytes that a memory cites", class)
    };
    daemon
        .store()
        .ingest_artifact(evidence("first", Sensitivity::Normal))
        .unwrap();
    let mut cites = insert("cites", "cites");
    let mut ended = insert("citedretired", "citedretired");
    for cites in [&mut cites, &mut ended] {
        cites["spec"]["evidence_id"] = json!("evidence-first");
    }
    write(&daemon, "cite", vec![cites, ended]).await;
    write(&daemon, "end", vec![retire_decision("citedretired")]).await;
    let uncited = supersede("cites", "uncited", 2, &prose("uncited", 12));
    write(&daemon, "uncite", vec![uncited]).await;
    write(&daemon, "mark-uncited", vec![mark("uncited", "mark_stale")]).await;
    daemon
        .store()
        .ingest_artifact(evidence("again", Sensitivity::Secret))
        .unwrap();
    let attestation = Identity::of("kept", &"a".repeat(40));
    let laid = daemon.store().commit(intent("laid"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        let row = |id: &str, source_kind: &str, source_id: &str| DecisionSpec {
            source_kind: source_kind.to_owned(),
            source_id: source_id.to_owned(),
            ..memory_decision_spec(id, &scope, "DECISION", &prose(&id.replace(':', ""), 12))
        };
        envelope.insert_decision(row("created", "memory_reviewer_proposal", "proposal-1"))?;
        envelope.insert_decision(row("failure", "assistant", "tool_failure:4321"))?;
        envelope.insert_decision(row(
            &attestation.object_id,
            "verifier",
            &attestation.source_id,
        ))?;
        Ok(String::new())
    });
    laid.unwrap();
    lay_as_an_older_build(daemon.data_home());
    let kept = payload(daemon.data_home(), "kept");
    let data = daemon.shutdown_keeping_data().await;

    let root = root_of(&data);
    let project = root.join("project");
    let named = [
        "--workspace",
        "any id",
        "--directory",
        project.to_str().unwrap(),
    ];
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let to = scratch.path().join("memories");
    let daemon = start(&root);
    put(
        &daemon,
        &unmapped_root("workspace-b"),
        "open",
        vec![insert("open", "open")],
    )
    .await;
    set(&root, "archive", &named);
    let (status, stdout, stderr) = export_of(&root, &named, &to);
    assert_eq!((status, stderr.as_str()), (0, WRITTEN[1]), "{stdout}");
    // No two counts are equal, so no two reasons can stand in each other's place.
    let told = r#"{"records":5,"revisions":5,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":16,"disputed":5,"stale":1,"erased":2,"joined":4,"daemon_written":3},"state":"written"}"#;
    assert_eq!(stdout, format!("{told}\n"));
    let file = std::fs::read_to_string(&to).unwrap();
    let carried = revisions(&file);
    let shown: Vec<_> = carried
        .iter()
        .map(|row| ["object_id", "revision", "summary", "rationale"].map(|name| row[name].clone()))
        .collect();
    let whole = [
        json!(["kept", 1, kept["summary"], kept["rationale"]]),
        json!(["merged", 2, merged, ""]),
        json!(["survivor", 2, "survivor", ""]),
        json!(["survivor2", 2, "survivor2", ""]),
        json!(["literal", 1, marker()["summary"], ""]),
    ];
    assert_eq!(json!(shown), json!(whole));
    for row in &carried {
        assert_eq!(row["state"], "live");
        assert!(row.get("replaces").is_none(), "{file}");
    }
    let left_out = kinds.iter().filter(|kind| **kind != "kept");
    let flagged = flagged();
    let laid = [
        "secret0",
        "admitted0",
        "cleanhead0",
        "citedretired0",
        "cites0",
        "uncited0",
        "reviewed0",
        "behindreview0",
        "created0",
        "failure0",
        "verattest",
        "stalehead0",
        "memreview",
        "unread",
        &flagged,
    ];
    for tag in left_out
        .flat_map(|kind| [format!("{kind}0"), format!("{kind}why0")])
        .chain(laid.map(str::to_owned))
    {
        assert!(
            !file.contains(&tag) && !stderr.contains(&tag),
            "{tag} in {file}"
        );
    }
    daemon.shutdown();
}

/// Has `person` type `text`, which becomes a memory of theirs in the place of the one that says `replaced`, and
/// [`WAITING`], which stays in the queue.
pub async fn capture_one_and_leave_one(
    daemon: &FixtureProcess,
    project: &Path,
    person: &str,
    text: &str,
    replaced: Option<&str>,
) {
    let client = daemon.client().await;
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let mut identity = route_identity(project, "pi", "typed");
    identity.principal = Some(person.to_owned());
    let route = client
        .open_route(target, identity)
        .await
        .expect("a route opens");
    wait_for_store(&client, route, "typed").await;
    let call = async |method: &str, state: &str, mut body: Value| {
        body["method"] = json!(method);
        body["session_id"] = json!("typed");
        let answer = request_json(&client, route, body).await;
        assert_eq!(answer["state"], state, "{answer}");
        answer
    };
    let typed =
        |id: &str, text: &str| json!({"messages": [{"id": id, "role": "user", "text": text}]});
    call("memory.capture", "accepted", typed("m-1", text)).await;
    let work = call("memory.capture.next", "work", json!({})).await;
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let mut offered = prompt["existing_memories"].as_array().unwrap().iter();
    let replaced = offered.find(|memory| memory["content"].as_str() == replaced);
    let memory = json!({
        "category": "CONFIG_VALUES", "content": text, "quote": text,
        "speaker": "user", "lifetime": "lasting", "replaces": replaced.map(|memory| &memory["id"]),
    });
    let message = &prompt["messages"][0]["id"];
    let decisions = json!([{"message_id": message, "memories": [memory]}]);
    let output = json!({"version": 1, "decisions": decisions}).to_string();
    let answer = json!({"lease": work["lease"], "model": work["model"], "output": output});
    call("memory.capture.submit", "processed", answer).await;
    call("memory.capture", "accepted", typed("m-2", WAITING)).await;
    client.close().await.expect("the client closes");
}

pub const CAPTURED: &str = "The staging deploy port is 4321zq.";
pub const WAITING: &str = "The waiting message names harbor 8765zq.";

/// The file holds the captured memory and two others and no further line, no word of a hidden memory, of a message that
/// waits or of another workspace. Its first line names the workspace by a digest. Behind that line,
/// less the texts of its lines, it is searched for the daemon's key, the ids of another
/// workspace, the root's path, the workspace's id and digest and a person's name in any case. The store holds the waiting
/// message, the name and the secret. A captured memory's text stands whole, with its session and its message, and a secret
/// that an earlier build stored stands masked.
///
/// Rejects a head that says more of where the file came from, a name in the place of a term, a line that takes a row's scope or
/// commit along, an export of the statement records or of the queue, and a text given out past the running build's scan.
#[tokio::test]
async fn the_file_never_holds_what_it_must_not() {
    let state = tempfile::tempdir().expect("a state root");
    let root = root_of(&state);
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let to = scratch.path().join("memories");
    let daemon = FixtureProcess::start_folding_at(root.clone());
    let project = unmapped_root(SUBJECT);
    capture_one_and_leave_one(&daemon, &project, "Zelda Quill", CAPTURED, None).await;
    let notes = ["note", "older", "rejected"].map(|id| insert(id, id));
    put(&daemon, &project, "notes", notes.to_vec()).await;
    put(
        &daemon,
        &project,
        "reject",
        vec![mark("rejected", "explicit_reject")],
    )
    .await;
    let elsewhere = unmapped_root("workspace-b");
    put(
        &daemon,
        &elsewhere,
        "theirs",
        vec![insert("theirs", "zebrine")],
    )
    .await;
    daemon.shutdown();
    let secret = ["Zx9", "!kq7"].concat();
    let holds = |by: &str, secret: &str| format!("{by} with GPG_PASSPHRASE={secret} set");
    let unjudged = format!(
        "deploy --password \"{secret} {}\" --verbose",
        "two ".repeat(10 * 1024)
    );
    // A capture's record in its form: of its members the note and the long text alone hold what a scan masks.
    let record = |note: &str, long: &str| {
        json!({"citation_evidence": ["evidence-first"], "stated_seq": 7, "note": note, "long": long,
               "quote": "never push to main", "source": "memory_capture"})
        .to_string()
    };
    let older = json!({
        "summary": holds("summed", &secret),
        "rationale": record(&holds("noted", &secret), &unjudged),
    });
    let raw = Connection::open(root.join(KERNEL_STORE)).unwrap();
    let sql = "UPDATE decisions SET decision_payload=CAST(?1 AS BLOB),decision_kind=?2 WHERE object_id='older'";
    let kind = holds("kind", &secret);
    assert_eq!(raw.execute(sql, [&older.to_string(), &kind]), Ok(1));
    drop(raw);
    let daemon = start(&root);
    put(&daemon, &elsewhere, "open", vec![insert("open", "open")]).await;
    archive(&root);
    let log = root.join("daemon.log");
    let logged = std::fs::read(&log).unwrap().len();
    let named = ["--workspace", SUBJECT, "--principal", "Zelda Quill"];
    let (status, stdout, stderr) = export_all(&root, &named, &to);
    assert_eq!((status, stderr.as_str()), (0, WRITTEN[0]), "{stdout}");
    let file = std::fs::read_to_string(&to).unwrap();

    let rows = revisions(&file);
    let row = |lineage: &str| rows.iter().find(|row| row["lineage"] == lineage).unwrap();
    let captured = row("memory_capture");
    let kept = payload(&root, captured["object_id"].as_str().unwrap());
    assert_eq!(
        [&captured["summary"], &captured["rationale"]],
        [&kept["summary"], &kept["rationale"]]
    );
    let said = captured["rationale"].as_str().unwrap();
    assert!(said.contains("typed") && said.contains("m-1"), "{said}");
    assert_eq!(
        (&captured["own"], captured["own"].as_str().unwrap().len()),
        (&captured["author"], 74)
    );
    let masked = rows.iter().find(|row| row["object_id"] == "older").unwrap();
    let holds = |by: &str| holds(by, "<REDACTED:password>");
    assert_eq!(masked["category"], holds("kind"));
    assert_eq!(masked["summary"], holds("summed"));
    assert_eq!(
        masked["rationale"],
        record(&holds("noted"), "<REDACTED:secret>")
    );

    let logged = String::from_utf8_lossy(&std::fs::read(&log).unwrap()[logged..]).into_owned();
    for never in ["4321zq", "note", "older", "rejected", "Zelda", SUBJECT] {
        assert!(!logged.contains(never), "{never} in {logged}");
    }
    let mut held_ids: Vec<_> = rows.iter().map(|row| &row["object_id"]).collect();
    held_ids.retain(|id| *id != &captured["object_id"]);
    assert_eq!(held_ids, [&json!("note"), &json!("older")]);
    assert_eq!(rows.len(), 3);
    for never in ["8765zq", "zebrine", "rejected0"] {
        assert!(!file.contains(never), "{never} in {file}");
    }
    let (first, others) = file.split_once('\n').unwrap();
    assert_eq!(first, head(SUBJECT_TERM));
    let mut left: Vec<Value> = (others.lines())
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    for line in &mut left {
        for text in ["summary", "rationale"] {
            line.as_object_mut().unwrap().remove(text);
        }
    }
    let left = json!(left).to_string();
    assert!(!left.contains("4321zq") && !left.contains("m-1"), "{left}");
    let published = std::fs::read(root.join("eidnara/run/connection.json")).unwrap();
    let published: Value = serde_json::from_slice(&published).unwrap();
    let key: Vec<u8> = serde_json::from_value(published["key"].clone()).unwrap();
    assert_eq!(key.len(), 32);
    let hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
    let digest = sha256_hex(project.as_os_str().as_encoded_bytes());
    let left = left.to_lowercase();
    for never in [
        &hex,
        &published["key"].to_string(),
        &secret.to_lowercase(),
        &digest,
        "zebrine",
        "theirs",
        "workspace-a",
        "workspace-b",
        &root.to_str().unwrap().to_lowercase(),
        "rejected",
        "8765zq",
        "zelda",
        "quill",
        OPERATOR,
        "user-statements",
        "scope",
        "commit_seq",
    ] {
        assert!(!left.contains(never), "{never} in {left}");
        assert!(
            !stdout.to_lowercase().contains(never),
            "{never} in {stdout}"
        );
    }
    let held = |needle: &str| super::support::data_files::holding(&root, &[needle])[0].len();
    assert!(held("8765zq") > 0 && held("Zelda Quill") > 0 && held(&secret) > 0);
    daemon.shutdown();
}

/// The routed answer whole, for an open project whose own file turns memory off: a memory corrected twice, one whose
/// admission raised its class, one of the project that alice wrote, and one of two revisions of which the first
/// is marked and raised; and on bob's own route alone one that is kept for him, in its place among them, with a count of
/// the stale one that is. A further member, another project's root, whose refusal comes
/// ahead of the body's, a scope with a term that the daemon writes into none, one that names a second project and a row on
/// which two tables disagree are each answered without a row.
///
/// Rejects a read bound behind the memory switch, one that refuses an open project, one that answers a record of bob's or a
/// count of one on any route but his, one that lets damage of his scope fail another's read, a memory of the project that is handed over as its author's own, a revision that names the record's first in the place
/// of the one before it, and a part of the rows beside a state that is not `available`.
#[tokio::test]
async fn an_export_is_read_through_a_route_whose_memory_is_off() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "cli".to_owned(),
        project_config: Some(json!({"memory": {"enabled": false}})),
        ..StartOptions::default()
    })
    .await;
    let project = daemon.project();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    write(
        &daemon,
        "correct",
        vec![supersede("note", "noted", 2, "as corrected")],
    )
    .await;
    let personal = vec![insert("personal", "personal")];
    let mut request = commit_request(project, "personal", "personal", personal);
    request["asserted_taint_class"] = json!("personal");
    assert_eq!(state_kind(&daemon.call(request).await), "available");
    let alice = bind_as(&daemon, 8, project, "cli", SESSION, Some("alice")).await;
    let bob = bind_as(&daemon, 9, project, "cli", SESSION, Some("bob")).await;
    let mut his = insert("his", "his");
    his["spec"]["principal_only"] = json!(true);
    let written = vec![insert("written", "written")];
    let again = vec![supersede("noted", "again", 3, "as corrected again")];
    for (route, key, operations) in [(alice, "written", written), (bob, "his", vec![his])] {
        let request = commit_request(project, key, key, operations);
        let answer = daemon.call_on(route, request).await;
        assert_eq!(state_kind(&answer), "available", "{answer}");
    }
    write(&daemon, "again", again).await;
    write(&daemon, "doubted", vec![insert("doubted", "doubted")]).await;
    let doubt = vec![mark("doubted", "mark_disputed")];
    write(&daemon, "doubt", doubt).await;
    let settled = vec![supersede("doubted", "settled", 2, "as settled")];
    write(&daemon, "settled", settled).await;
    let raw = Connection::open(daemon.data_home().join(KERNEL_STORE)).unwrap();
    let class = "UPDATE admission_decisions SET sensitivity_class='sensitive'
                 WHERE subject_object_id='doubted' AND event_kind='mark_disputed'";
    assert_eq!(raw.execute(class, []), Ok(1));
    let mut faded = insert("faded", "faded");
    faded["spec"]["principal_only"] = json!(true);
    for (key, operation) in [("faded", faded), ("fade", mark("faded", "mark_stale"))] {
        let request = commit_request(project, key, key, vec![operation]);
        let answer = daemon.call_on(bob, request).await;
        assert_eq!(state_kind(&answer), "available", "{answer}");
    }
    let read = daemon.read("explicit_search", None, None).await;
    assert_eq!((&read["rows"], &read["tip"]), (&json!([]), &json!(0)));

    let ask = route_request(METHOD, SESSION, project);
    let row = |id: &str, revision: i64, [summary, rationale]: [String; 2], state: &str| {
        json!({
            "object_id": id, "decision_id": format!("dec-{id}"), "revision": revision,
            "lineage": "eidnara_memory", "source_kind": "assistant", "category": "DECISION",
            "sensitivity": "normal", "summary": summary, "rationale": rationale, "state": state,
        })
    };
    let first = row(
        "note",
        1,
        [prose("note", 12), prose("notewhy", 12)],
        "corrected",
    );
    let mut second = row(
        "noted",
        2,
        ["as corrected".to_owned(), String::new()],
        "corrected",
    );
    second["replaces"] = json!("note");
    let texts = |id: &str| [prose(id, 12), prose(&format!("{id}why"), 12)];
    let mut third = row("personal", 1, texts("personal"), "live");
    third["sensitivity"] = json!("sensitive");
    let mut hers = row("written", 1, texts("written"), "live");
    hers["author"] = json!(ALICE);
    let mut his = row("his", 1, texts("his"), "live");
    (his["own"], his["author"]) = (json!(BOB), json!(BOB));
    let last = ["as corrected again".to_owned(), String::new()];
    let mut last = row("again", 3, last, "live");
    last["replaces"] = json!("noted");
    let mut doubted = row("doubted", 1, texts("doubted"), "corrected");
    doubted["sensitivity"] = json!("sensitive");
    let settled = ["as settled".to_owned(), String::new()];
    let mut settled = row("settled", 2, settled, "live");
    settled["replaces"] = json!("doubted");
    let one = json!({"hidden": 0, "disputed": 0, "stale": 1, "erased": 0, "joined": 0, "daemon_written": 0});
    let whole = json!({
        "state": {"kind": "available"}, "rows": [first, second, third, hers, his, last, doubted, settled], "left_out": one,
        "archive": {"state": "open"},
    });
    let mut without_his = whole.clone();
    without_his["rows"].as_array_mut().unwrap().remove(4);
    without_his["left_out"]["stale"] = json!(0);
    let (whole, without_his) = (whole, without_his);
    assert_eq!(daemon.call_on(bob, ask.clone()).await, whole);
    assert_eq!(daemon.call_on(alice, ask.clone()).await, without_his);
    assert_eq!(daemon.call(ask.clone()).await, without_his);

    let mut further = ask.clone();
    further["ids"] = json!([]);
    let further = daemon.outcome(further).await;
    assert!(
        matches!(&further, PreparedOutcome::Error { code, .. } if *code == "invalid_params"),
        "the member was taken"
    );
    let elsewhere = tempfile::tempdir().unwrap();
    let mismatch = json!({"kind": "invalid", "reason": "project_mismatch"});
    let mut astray = route_request(METHOD, SESSION, elsewhere.path());
    astray["ids"] = json!([]);
    let answer = daemon.call(astray).await;
    assert_eq!(answer, json!({"state": mismatch}));
    let further = "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
                   SELECT scope_id,2,'branch','exact','main' FROM scope_term WHERE dimension='entity'";
    assert_eq!(raw.execute(further, []), Ok(1));
    let damaged = json!({"kind": "unavailable", "reason": "store_unsupported"});
    assert_eq!(
        daemon.call_on(bob, ask.clone()).await,
        json!({"state": damaged})
    );
    assert_eq!(daemon.call(ask.clone()).await, without_his);
    let second =
        "UPDATE scope_term SET dimension='project',exact_value='another' WHERE dimension='branch'";
    assert_eq!(raw.execute(second, []), Ok(1));
    assert_eq!(
        daemon.call_on(bob, ask.clone()).await,
        json!({"state": damaged})
    );
    assert_eq!(daemon.call(ask.clone()).await, without_his);
    let healed = "DELETE FROM scope_term WHERE exact_value='another'";
    assert_eq!(raw.execute(healed, []), Ok(1));
    assert_eq!(daemon.call_on(bob, ask.clone()).await, whole);
    // A person's scope without its `entity` term keeps its id: its rows are no one's to hand over as the project's.
    let lost =
        "DELETE FROM scope_term WHERE dimension='entity' RETURNING scope_id,ordinal,exact_value";
    let term = |row: &rusqlite::Row<'_>| Ok((row.get(0)?, row.get(1)?, row.get(2)?));
    let (scope, ordinal, own): (String, i64, String) = raw.query_row(lost, [], term).unwrap();
    assert_eq!(
        daemon.call_on(bob, ask.clone()).await,
        json!({"state": damaged})
    );
    assert_eq!(daemon.call(ask.clone()).await, without_his);
    let back = "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
                VALUES(?1,?2,'entity','exact',?3)";
    assert_eq!(
        raw.execute(back, rusqlite::params![scope, ordinal, own]),
        Ok(1)
    );
    assert_eq!(daemon.call_on(bob, ask.clone()).await, whole);
    let torn = "UPDATE decisions SET invalidated_commit_seq=NULL WHERE object_id='note'";
    assert_eq!(raw.execute(torn, []), Ok(1));
    assert_eq!(daemon.call(ask).await, json!({"state": damaged}));
}

/// A live and a retired memory whose evidence became `sensitive` stand in the answer with that class and with no member for
/// the evidence. The retired one has the class that an explicit search gives it as of the commit ahead of its retirement.
///
/// Rejects a line with the class that the row was stored at, one that reads an ended row's evidence as it was, and one that
/// says what a memory cites.
#[tokio::test]
async fn a_row_is_handed_over_at_the_present_class_of_its_evidence() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "cli".to_owned(),
        ..StartOptions::default()
    })
    .await;
    let ingest = |key: &str, class: Sensitivity| {
        let request = ArtifactIngestRequest {
            domain_id: "memory".to_owned(),
            ..ingest_request(key, b"what two memories cite", class)
        };
        daemon.store().ingest_artifact(request).unwrap();
    };
    // The first write makes the domain that the evidence stands in.
    write(&daemon, "note", vec![insert("note", "note")]).await;
    ingest("first", Sensitivity::Normal);
    let cite = ["cited", "ended"].map(|id| {
        let mut cites = insert(id, id);
        cites["spec"]["evidence_id"] = json!("evidence-first");
        cites
    });
    write(&daemon, "cite", cite.to_vec()).await;
    write(&daemon, "end", vec![retire_decision("ended")]).await;
    ingest("again", Sensitivity::Sensitive);

    let answer = daemon
        .call(route_request(METHOD, SESSION, daemon.project()))
        .await;
    let row = |id: &str, class: &str, state: &str| {
        json!({
            "object_id": id, "decision_id": format!("dec-{id}"), "revision": 1,
            "lineage": "eidnara_memory", "source_kind": "assistant", "category": "DECISION",
            "sensitivity": class, "summary": prose(id, 12),
            "rationale": prose(&format!("{id}why"), 12), "state": state,
        })
    };
    assert_eq!(
        answer["rows"],
        json!([
            row("note", "normal", "live"),
            row("cited", "sensitive", "live"),
            row("ended", "sensitive", "retired"),
        ])
    );
    let none = json!({"hidden": 0, "disputed": 0, "stale": 0, "erased": 0, "joined": 0, "daemon_written": 0});
    assert_eq!(answer["left_out"], none);
    let ended = count(
        daemon.data_home(),
        "SELECT invalidated_commit_seq FROM object_registry WHERE object_id='ended'",
    );
    let read = daemon
        .read("explicit_search", Some(ended - 1), Some(&["ended"]))
        .await;
    let rows = read["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{read}");
    assert_eq!(rows[0]["object"]["sensitivity"], "sensitive", "{read}");
}

/// A route opened through a link is pinned to the project that the link led to, and an export that names the link is
/// refused with the state alone, behind its body. So is one under a spelling of the pinned root with `/` at its end, by
/// which its route was opened. One that names the pinned root is answered. Once that root's directory is renamed and a link
/// to another project's stands in its place, the old path still answers the first project's memory, and the other
/// directory's path the state alone.
///
/// Rejects the memories of the pinned project under the name of a root that is not its own, a check ahead of the body, one
/// by the path's components, and one that resolves the pinned root again at the request.
#[tokio::test]
async fn an_export_names_the_root_that_its_route_is_pinned_to() {
    let daemon = KernelDaemon::start().await;
    let roots = tempfile::tempdir().unwrap();
    let roots = std::fs::canonicalize(roots.path()).unwrap();
    let [bound, moved, other, link] =
        ["bound", "moved", "other", "link"].map(|name| roots.join(name));
    for (channel, root, id) in [(9, &bound, "first"), (10, &other, "second")] {
        std::fs::create_dir(root).unwrap();
        let route = daemon.bind_root(channel, root).await;
        let request = commit_request(root, id, id, vec![insert(id, id)]);
        let answer = daemon.call_on(route, request).await;
        assert_eq!(state_kind(&answer), "available", "{answer}");
    }
    std::os::unix::fs::symlink(&bound, &link).unwrap();
    let slashed = bound.join("");
    let linked = daemon.bind_root(11, &link).await;
    let ended = daemon.bind_root(12, &slashed).await;
    let ask = |root: &Path| route_request(METHOD, SESSION, root);
    let mismatch = json!({"state": {"kind": "invalid", "reason": "project_mismatch"}});
    for (route, spelling) in [(linked, &link), (ended, &slashed)] {
        assert_eq!(daemon.call_on(route, ask(spelling)).await, mismatch);
        let answer = daemon.call_on(route, ask(&bound)).await;
        assert_eq!(answer["rows"][0]["object_id"], "first", "{answer}");
    }
    let mut further = ask(&link);
    further["ids"] = json!([]);
    let refused = daemon.outcome_on(linked, further).await;
    assert!(
        matches!(&refused, PreparedOutcome::Error { code, .. } if *code == "invalid_params"),
        "the member was taken"
    );
    std::fs::rename(&bound, &moved).unwrap();
    std::os::unix::fs::symlink(&other, &bound).unwrap();
    let answer = daemon.call_on(linked, ask(&bound)).await;
    assert_eq!(answer["rows"][0]["object_id"], "first", "{answer}");
    assert_eq!(answer["rows"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(daemon.call_on(linked, ask(&other)).await, mismatch);
}

/// A user's file that turns Eidnara off closes a search of the project's memory and not the export's read. Once the project
/// is archived, a body with a further member is still refused for that member.
///
/// Rejects a read bound behind that switch, and an archive that is answered ahead of the body.
#[tokio::test]
async fn an_export_is_read_while_eidnara_is_disabled() {
    let user = tempfile::tempdir().expect("a user's configuration");
    std::fs::create_dir(user.path().join("eidnara")).unwrap();
    let off = json!({"enabled": false}).to_string();
    std::fs::write(user.path().join("eidnara/eidnara.jsonc"), off).unwrap();
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "cli".to_owned(),
        config_home: Some(user.path().to_owned()),
        ..StartOptions::default()
    })
    .await;
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let read = daemon.read("explicit_search", None, None).await;
    assert_eq!((&read["rows"], &read["tip"]), (&json!([]), &json!(0)));
    let mut ask = route_request(METHOD, SESSION, daemon.project());
    let answer = daemon.call(ask.clone()).await;
    assert_eq!(answer["rows"][0]["object_id"], "note", "{answer}");
    let archive = json!({"op": "archive_project", "operator_id": OPERATOR, "archived": true});
    write(&daemon, "archive", vec![archive]).await;
    let answer = daemon.call(ask.clone()).await;
    assert_eq!(answer["archive"]["state"], "archived", "{answer}");
    ask["ids"] = json!([]);
    let further = daemon.outcome(ask).await;
    assert!(
        matches!(&further, PreparedOutcome::Error { code, .. } if *code == "invalid_params"),
        "the member was taken"
    );
}

/// A wrong argument is a usage error with status 2 that repeats no value; `--to` in the place of another value is a value
/// left out. For an act that takes no `--to` it is a value as any other, which a workspace can have for its id.
///
/// Rejects a parser that takes the operator for given where none is, and one that keeps a workspace of that id from an
/// erase.
#[test]
fn a_wrong_argument_of_export_is_a_usage_error() {
    let state = private_dir();
    let root = root_of(&state);
    let whole = ["--workspace", "zebrine", "--operator", "zebrine"];
    let named = [&whole[..], &["--to", "zebrine"]].concat();
    for (args, reason) in [
        (&whole[..2], "workspace export requires --operator"),
        (&whole[..], "workspace export requires --to"),
        (
            &["--workspace", "zebrine", "--operator", "--to", "zebrine"],
            "--operator requires a value",
        ),
        (
            &[
                "--workspace",
                "zebrine",
                "--operator",
                " ",
                "--to",
                "zebrine",
            ],
            "--operator requires 1 to 512 bytes that are not all blank",
        ),
        (
            &["--workspace", "zebrine", "--key", "zebrine"],
            "unknown workspace argument: --key",
        ),
        // One that names nobody names nobody.
        (
            &[&named[..], &["--no-principal", "--principal", "zebrine"]].concat(),
            "--no-principal stands beside no --principal",
        ),
        (
            &[&named[..], &["--principal", "--no-principal"]].concat(),
            "--principal requires a value",
        ),
        (
            &[&whole[..], &["--to", "--no-principal"]].concat(),
            "--to requires a value",
        ),
    ] {
        let (status, stdout, stderr) = ended(workspace_command(&root, "export", args));
        assert_eq!((status, stdout.as_str()), (2, ""), "{args:?}: {stderr}");
        let said = format!("eidnara-host: {reason}\nusage: eidnara-host <command>\n");
        assert!(stderr.starts_with(&said), "{args:?}: {stderr}");
        assert!(!stderr.contains("zebrine"), "{stderr}");
        assert!(!stderr.contains("data root: "), "{stderr}");
    }
    let taken = [
        "--workspace",
        "--to",
        "--key",
        "zebrine",
        "--operator",
        "--to",
    ];
    let without_key = [&taken[..2], &taken[4..]].concat();
    for (act, args) in [
        ("erase-record", &taken[..]),
        ("delete-memory", &without_key),
    ] {
        let (status, _, stderr) = ended(workspace_command(&root, act, args));
        assert!(
            status == 1 && stderr.contains("daemon_unreachable"),
            "{act}: {stderr}"
        );
    }
}
