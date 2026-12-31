//! The operator's command, `eidnara-host workspace erase-record`, as a process: its line on standard output, its line
//! on standard error and its status, on the fixture daemon and on a host of the test's own that answers as told.

use std::collections::HashMap;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use daemon::kernel_route_fixtures::{ensure_route_scope, intent, read_request, route_identity};
use host_runtime::{
    BindOutcome, HealthReport, HostConfig, HostHandler, HostInit, InitError, ManifestSnapshot,
    RequestCtx, RequestOutcome, RouteHandle, RouteIdentity, RouteTarget, TargetKind,
};
use kernel::{Envelope, KernelError, KernelStore};
use portable_contract::BindRequest;
use portable_gateway::{
    GatewayConfig, SeedMemory, SeedStanding, SeedStatement, Written, seed_as, unmapped_root,
};
use rustix::process::Signal;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use super::files::{commit, send, start};
use super::scene::*;
use super::support::data_files::{holding, rows_holding};
use super::support::direct_host::{FixtureProcess, request_json, wait_for_store};
use super::support::gateway_process::{
    GatewayProcess, bind, delete_command, ended, erase_command, find, gateway_command, handle_of,
    put, read, workspace_command_with,
};

const DONE: &str = "eidnara-host workspace: the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed\n";
const PENDING: &str = "the memory's text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed\n";
const NO_MEMORY: &str = "eidnara-host workspace: no memory of that workspace has that key where this command reaches; nothing was written; a memory kept for one principal is reached only with --principal <name>. For a memory of a project that a harness works in, add --directory with a directory of that project.\n";
const NO_MEMORY_IN_DIRECTORY: &str = "eidnara-host workspace: no memory of that workspace or project has that key where this command reaches; nothing was written; a memory kept for one principal is reached only with --principal <name>\n";

/// Runs the command for `key` in `workspace`: its status, the member `erase` it printed, `null` for none, and its
/// standard error.
fn erase_in(root: &Path, workspace: &[&str], key: &str) -> (i32, Value, String) {
    let args = [workspace, &["--key", key, "--operator", OPERATOR]].concat();
    let (status, stdout, stderr) = ended_under(root, erase_command(root, &args));
    (status, printed(&stdout), stderr)
}

/// The one line of `stdout` as a JSON object, `null` where there is none.
pub fn printed(stdout: &str) -> Value {
    if stdout.is_empty() {
        return Value::Null;
    }
    let line = stdout.strip_suffix('\n').expect("a whole line");
    assert!(line.starts_with('{') && !line.contains('\n'), "{stdout}");
    serde_json::from_str(line).expect("a JSON line")
}

/// The first clause of the line under a `pending` answer with the cause `claim_artifacts` or `write_ahead_log`.
pub const SOON: &str = "run the same command again in a few seconds";

/// The run that printed `erase`, `done` or with a cause of [`SOON`].
fn applied(status: i32, erase: Value) -> (i32, Value, String) {
    let line = match status {
        0 => DONE.to_owned(),
        _ => format!("eidnara-host workspace: {SOON}; {PENDING}"),
    };
    (status, erase, line)
}

/// The commits of the Kernel store by the command's producer: the key as the command sent it, without the daemon's own
/// prefix of the project and of the principal that the route names, the actor and the cause of each.
fn commits(root: &Path) -> Vec<[String; 3]> {
    let store = kernel(root);
    let sql = "SELECT substr(operation_key, -70), actor, cause FROM commit_log WHERE producer = 'eidnara-host' ORDER BY commit_seq";
    let mut statement = store.prepare(sql).unwrap();
    let rows = statement.query_map([], |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?]));
    rows.unwrap().map(Result::unwrap).collect()
}

/// A workspace and a principal.
type Reader<'a> = (&'a str, &'a str);

/// Writes a note with `text` that `reader` alone reads. The daemon's store is open.
async fn own_note(daemon: &FixtureProcess, reader: Reader<'_>, text: &str) -> Written {
    let note = SeedStatement::Put {
        // The name stands in the key's digest alone; the text's own keeps two notes apart.
        name: text,
        memory: SeedMemory::tool("DECISION", text),
        writer: reader.1,
    };
    state_own(daemon, reader, note).await
}

/// Makes `statement` of a record that `reader` alone reads.
async fn state_own(
    daemon: &FixtureProcess,
    reader: Reader<'_>,
    statement: SeedStatement<'_>,
) -> Written {
    let config = GatewayConfig::new(daemon.connection_file());
    let request: BindRequest = serde_json::from_value(bound_as(reader)["bind"].take()).unwrap();
    let written = seed_as(&config, &request, &statement, SeedStanding::Own).await;
    written.expect("the statement is written")
}

/// A Bind of version 2 for `reader`.
fn bound_as((workspace, principal): Reader<'_>) -> Value {
    let mut request = bind("b-1", workspace);
    request["bind"]["versions"] = json!([2]);
    request["bind"]["principal"] = json!(principal);
    request
}

/// The answer to a Read of `key` at revision 1 under the binding of [`bound_as`].
fn read_as(root: &Path, reader: Reader<'_>, key: &str) -> Value {
    let mut gateway = GatewayProcess::start(root, &[]);
    let answer = gateway.exchange(&bound_as(reader));
    let answer = gateway.exchange(&read("r-1", &handle_of(&answer, "b-1"), key, 1));
    assert_eq!(gateway.finish().0, 0);
    answer
}

/// Asserts that `reader` is served `key` with `text`, as a record of its own.
fn assert_serves(root: &Path, reader: Reader<'_>, key: &str, text: &str) {
    let answer = read_as(root, reader, key);
    let served = (
        &answer["content"]["summary"],
        &answer["provenance"]["scope"],
    );
    assert_eq!(served, (&json!(text), &json!("principal")), "{answer}");
}

const ALICE: Reader<'static> = ("workspace-a", "alice");

/// The fixture daemon on `root` with an open store, which holds the shared record `shared` of `workspace-a`.
async fn start_with_shared(root: &Path) -> FixtureProcess {
    let daemon = start(root);
    let project = unmapped_root("workspace-a");
    let request = commit(&project, "shared", vec![insert("shared", "shared")]);
    let answer = send(&daemon, &project, request).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    daemon
}

/// LC1 and LC3: with the principal that two notes are kept for, the erase takes each: no file holds a piece of its text
/// and the principal reads it as missing. The same command again makes no second commit. Beside a reader in flight the
/// second note's erase is applied and `pending` while the store's file holds the text, and `done` behind the reader, by
/// one commit. The shared record, another principal's note and a note of hers in another workspace stand, each with its
/// text for its reader. The command without the name then answers as for a key never written, with no commit.
#[tokio::test]
async fn the_command_erases_a_principals_own_note_where_it_names_the_principal() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_with_shared(&root).await;
    let mut others = Vec::new();
    for (reader, tag) in [
        (("workspace-a", "bob"), "bobs"),
        (("workspace-b", "alice"), "elsewhere"),
    ] {
        let text = prose(tag, 12);
        let key = own_note(&daemon, reader, &text).await.object_id;
        assert_serves(&root, reader, &key, &text);
        others.push((reader, key, text));
    }
    let mut hers = Vec::new();
    for tag in ["own", "second"] {
        let text = prose(tag, 12);
        let key = own_note(&daemon, ALICE, &text).await.object_id;
        assert_serves(&root, ALICE, &key, &text);
        hers.push(key);
    }
    let live = "SELECT COUNT(*) FROM decisions WHERE invalidated_commit_seq IS NULL";
    assert_eq!(count(&root, live), 5);
    let before: Vec<_> = others
        .iter()
        .map(|(_, key, _)| payload(&root, key))
        .collect();
    let named = ["--workspace", "workspace-a", "--principal", "alice"];
    let missing = json!({"request_id": "r-1", "outcome": "missing"});
    for (made, key) in (1..).zip(&hers) {
        let texts = needles(&root, &[key]);
        if made == 2 {
            // The reader's snapshot holds the log back, so a file still holds the text and the erase says so.
            let reader = kernel(&root);
            let snapshot = "BEGIN; SELECT COUNT(*) FROM decisions";
            reader.execute_batch(snapshot).unwrap();
            let pending = applied(1, pending("write_ahead_log"));
            assert_eq!(erase_in(&root, &named, key), pending);
            assert_eq!(payload(&root, key), marker());
            assert_holds(&root, &texts, KERNEL_STORE);
        }
        for _ in 0..2 {
            assert_eq!(erase_in(&root, &named, key), applied(0, done()));
            assert_gone(&root, &texts);
            assert_eq!(commits(&root).len(), made);
        }
        assert_eq!(read_as(&root, ALICE, key), missing);
    }
    assert_eq!(count(&root, live), 3);
    assert_eq!(payload(&root, "shared")["summary"], prose("shared", 12));
    for ((reader, key, text), payload_before) in others.iter().zip(before) {
        assert_serves(&root, *reader, key, text);
        assert_eq!(payload(&root, key), payload_before);
    }
    let unnamed = erase_in(&root, &["--workspace", "workspace-a"], &hers[0]);
    assert_eq!(unnamed, (1, Value::Null, NO_MEMORY.to_owned()));
    assert_eq!(commits(&root).len(), 2);
    daemon.shutdown();
}

/// What an erase leaves of a principal's name: the scope of each revision, as it stood, and the key of the erase's commit
/// hold the digest of the name. It is worked outside the crate by `sha256sum`: the label, then the name behind its length.
#[tokio::test]
async fn an_erase_leaves_the_digest_of_the_name_in_each_revisions_scope_and_in_its_key() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_with_shared(&root).await;
    let first = own_note(&daemon, ALICE, &prose("first", 12)).await;
    let second = prose("second", 12);
    let correction = SeedStatement::Correct {
        predecessor: &first,
        memory: SeedMemory::tool("DECISION", &second),
        writer: "alice",
    };
    let second = state_own(&daemon, ALICE, correction).await;
    let revisions = [&first.object_id, &second.object_id];
    let scopes = || {
        let sql = "SELECT scope_id FROM decisions WHERE object_id=?1";
        let of = |id| kernel(&root).query_row(sql, [id], |row| row.get(0));
        revisions.map(|id| -> String { of(id).unwrap() })
    };
    let before = scopes();
    let alice = ":principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5";
    assert!(before.iter().all(|id| id.ends_with(alice)), "{before:?}");
    let named = ["--workspace", "workspace-a", "--principal", "alice"];
    let erase = erase_in(&root, &named, &first.object_id);
    assert_eq!(erase, applied(0, done()));
    assert_eq!(revisions.map(|id| payload(&root, id)), [marker(), marker()]);
    assert_eq!(scopes(), before);
    let made = "SELECT operation_key FROM commit_log WHERE producer='eidnara-host'";
    let made: String = (kernel(&root).query_row(made, [], |row| row.get(0))).unwrap();
    assert!(made.contains(alice), "{made}");
    daemon.shutdown();
}

/// RM1, RM4 and I2: the key of a note kept for a principal is answered, where the command names another principal, her
/// name in another case or with a blank ahead of it or behind it, none, or that one in another workspace, with the line
/// and the status of a key never written, and nothing is written. One note is kept for the principal of the command's
/// own Bind, which a command that names no principal does not name to the daemon either, and one for a name that is all
/// blank. Behind the refusals each note is served to its reader, and goes where the command names it.
#[tokio::test]
async fn a_key_under_another_principal_is_answered_as_a_key_that_does_not_exist() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_with_shared(&root).await;
    let hosts = ("workspace-a", "eidnara-host");
    // A name that is all blank is a name: its note goes where the command gives it, and nowhere else.
    let blank = ("workspace-a", " \t");
    let mut notes = Vec::new();
    for (reader, tag) in [(ALICE, "hers"), (hosts, "hosts"), (blank, "blanks")] {
        let text = prose(tag, 12);
        let key = own_note(&daemon, reader, &text).await.object_id;
        notes.push((reader, key, text));
    }
    let commits = || count(&root, "SELECT COUNT(*) FROM commit_log");
    let before = commits();
    let refused = (1, Value::Null, NO_MEMORY.to_owned());
    for args in [
        &["--workspace", "workspace-a"][..],
        &["--workspace", "workspace-a", "--principal", "bob"],
        &["--workspace", "workspace-a", "--principal", "Alice"],
        &["--workspace", "workspace-a", "--principal", " alice"],
        &["--workspace", "workspace-a", "--principal", "alice "],
        &["--workspace", "workspace-b", "--principal", "alice"],
    ] {
        let keys = notes.iter().map(|(_, key, _)| key.as_str());
        for key in keys.chain(["never-written"]) {
            assert_eq!(erase_in(&root, args, key), refused, "{args:?} {key}");
        }
    }
    // Her name left out, with the flag of the help in its place: a usage error, and no erase.
    let left_out = [
        "--key",
        &notes[0].1,
        "--operator",
        OPERATOR,
        "--principal",
        "--help",
    ];
    let left_out = [&["--workspace", "workspace-a"][..], &left_out].concat();
    assert_eq!(ended(erase_command(&root, &left_out)).0, 2);
    assert_eq!(commits(), before);
    for (reader, key, text) in &notes {
        assert_serves(&root, *reader, key, text);
        let texts = needles(&root, &[key]);
        let named = ["--workspace", reader.0, "--principal", reader.1];
        assert_eq!(erase_in(&root, &named, key), applied(0, done()));
        assert_gone(&root, &texts);
    }
    daemon.shutdown();
}

/// LC1 and LC3: a record of the whole workspace is erased with the argument as without it. Where one that was erased
/// without it is erased again with it, or the other way round, the two routes keep their receipts apart, so that run
/// commits once more, and it changes no row. On both routes the command sends one key for one record, with one actor and one
/// cause; the two keys are worked by `sha256sum`. The operator stands in the audit of the erase that changed the rows, and
/// the principal's name, which nothing but the command gives here, in no file.
#[tokio::test]
async fn with_a_principal_the_command_still_erases_a_record_of_the_whole_workspace() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_with_shared(&root).await;
    let project = unmapped_root("workspace-a");
    let request = commit(&project, "live", vec![insert("live", "live")]);
    let answer = send(&daemon, &project, request).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    let [texts, live] = ["shared", "live"].map(|key| needles(&root, &[key]));
    let workspace = ["--workspace", "workspace-a"];
    assert_eq!(erase_in(&root, &workspace, "shared"), applied(0, done()));
    assert_gone(&root, &texts);
    const NAME: &str = "quokka-principal";
    let changes = || count(&root, "SELECT COUNT(*) FROM change_event");
    let stored = || {
        let store = kernel(&root);
        let sql = "SELECT object_id, hex(decision_payload), invalidated_commit_seq FROM decisions ORDER BY object_id";
        let mut statement = store.prepare(sql).unwrap();
        let row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<(String, String, Option<i64>)> {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        };
        let rows = statement.query_map([], row).unwrap();
        (changes(), rows.map(Result::unwrap).collect::<Vec<_>>())
    };
    let before = stored();
    let named = [&workspace[..], &["--principal", NAME]].concat();
    for _ in 0..2 {
        assert_eq!(erase_in(&root, &named, "shared"), applied(0, done()));
    }
    assert_eq!(stored(), before);
    assert_eq!(erase_in(&root, &named, "live"), applied(0, done()));
    assert_gone(&root, &live);
    assert!(changes() > before.0);
    let audited = format!(
        "SELECT COUNT(*) FROM change_event WHERE change_kind='operator_remediation' AND object_id='live'
         AND json_extract(CAST(payload AS TEXT),'$.audit.operator_id')='{OPERATOR}'"
    );
    assert_eq!(count(&root, &audited), 1);
    let standing = "SELECT COUNT(*) FROM decisions WHERE invalidated_commit_seq IS NULL";
    assert_eq!(count(&root, standing), 0);
    let before = stored();
    assert_eq!(erase_in(&root, &workspace, "live"), applied(0, done()));
    assert_eq!(stored(), before);
    let [name, operator] = &holding(&root, &[NAME, OPERATOR])[..] else {
        panic!("two values are looked for");
    };
    assert!(
        name.is_empty() && !operator.is_empty(),
        "{name:?} {operator:?}"
    );
    let shared = "erase-ab1f756b14919d09986c90007d162ef3b62d6f399fc6387b36e04ff740378b95";
    let live = "erase-dad97f8ea3c71c5a69eb2b4b9a61b16bd57886bf2324084b726cfa4967c5cafb";
    let made = |key| [key, "operator", "workspace_erase_record"].map(str::to_owned);
    let whole = [shared, shared, live, live].map(made);
    assert_eq!(commits(&root), whole);
    daemon.shutdown();
}

/// Commits what `laying` writes through the Kernel while no daemon runs, and starts the next one, whose store is then open.
async fn lay(
    daemon: FixtureProcess,
    root: &Path,
    laying: impl FnOnce(&mut Envelope<'_>) -> Result<(), KernelError>,
) -> FixtureProcess {
    daemon.shutdown();
    let store = KernelStore::open(root.join(KERNEL_STORE).parent().unwrap()).unwrap();
    let laid = store.commit(intent("laid"), |envelope| {
        laying(envelope).map(|()| String::new())
    });
    laid.unwrap();
    drop(store);
    let daemon = start(root);
    let project = unmapped_root("workspace-a");
    let request = read_request(&project, "operator", "explicit_search", None);
    send(&daemon, &project, request).await;
    daemon
}

/// A statement of alice's own that an erase left, since the record that rested on it was the workspace's: a delete of the
/// workspace's memory takes it with its text.
#[tokio::test]
async fn a_delete_takes_a_principals_statement_that_an_erase_left() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start_with_shared(&root).await;
    let hers = own_note(&daemon, ALICE, &prose("hers", 12)).await.object_id;
    let daemon = lay(daemon, &root, |envelope| {
        let her_scope = envelope.object_state(&hers)?.unwrap().scope_id.unwrap();
        super::route::state(
            envelope,
            &her_scope,
            "her-statement",
            0,
            &prose("herwords", 12),
        )?;
        super::route::approve(envelope, "shared", "her-statement")
    })
    .await;
    let texts = needles(&root, &["her-statement"]);
    let live = "SELECT COUNT(*) FROM decisions
                WHERE object_id='her-statement' AND invalidated_commit_seq IS NULL";
    let named = ["--workspace", "workspace-a", "--principal", "alice"];
    // A route that names nobody does not read her statement, so the refusal shows that the record rests on it.
    let refused = (1, Value::Null, NO_MEMORY.to_owned());
    assert_eq!(erase_in(&root, &named[..2], "shared"), refused);
    assert_eq!(erase_in(&root, &named, "shared"), applied(0, done()));
    assert_eq!(payload(&root, "shared"), marker());
    assert_eq!(count(&root, live), 1);
    needles(&root, &["her-statement"]);

    let delete = ["--workspace", "workspace-a", "--operator", OPERATOR];
    let (status, stdout, stderr) = ended(delete_command(&root, &delete));
    assert_eq!((status, printed(&stdout)), (0, done()), "{stderr}");
    assert_eq!(payload(&root, "her-statement"), marker());
    assert_eq!(count(&root, live), 0);
    assert_gone(&root, &texts);
    daemon.shutdown();
}

/// What an erase leaves of another scope than its record's: alice's note and a shared record rest on one statement record
/// of the workspace's. Her note goes with its text; the statement keeps its text and stays live, and the shared record is
/// read as before, with the label that the statement gives it. A second shared record rests on a statement of alice's: an
/// erase that names nobody does not read that statement and is refused with nothing written, and one that names her takes
/// the record and leaves her statement. Her statement, named as the key, is refused by its kind where the command names
/// her, and is a key never written where it names nobody or another principal. The state is laid through the Kernel,
/// since capture writes a statement under the scope of its memory.
#[tokio::test]
async fn an_erase_leaves_a_statement_of_another_scope_than_its_records() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let project = unmapped_root("workspace-a");
    let daemon = start_with_shared(&root).await;
    let hers = own_note(&daemon, ALICE, &prose("hers", 12)).await.object_id;
    let bob = ("workspace-a", "bob");
    let unapproved = read_as(&root, bob, "shared");
    let request = commit(&project, "second", vec![insert("second", "second")]);
    let answer = send(&daemon, &project, request).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    let said = prose("said", 12);
    let her_scope: String = kernel(&root)
        .query_row(
            "SELECT scope_id FROM decisions WHERE object_id=?1",
            [&hers],
            |row| row.get(0),
        )
        .unwrap();
    let her_words = prose("herwords", 12);
    let daemon = lay(daemon, &root, |envelope| {
        let (_, scope) = ensure_route_scope(envelope, &project)?;
        super::route::state(envelope, &scope, "statement", 0, &said)?;
        super::route::state(envelope, &her_scope, "her-statement", 1, &her_words)?;
        for (id, statement) in [
            ("shared", "statement"),
            (&*hers, "statement"),
            ("second", "her-statement"),
        ] {
            super::route::approve(envelope, id, statement)?;
        }
        Ok(())
    })
    .await;
    let shared = read_as(&root, bob, "shared");
    assert_ne!(shared["content"], Value::Null, "{shared}");
    assert_ne!(
        shared["provenance"]["label"],
        unapproved["provenance"]["label"]
    );
    let live = || -> String {
        let sql = "SELECT group_concat(object_id) FROM (SELECT object_id FROM decisions
                   WHERE invalidated_commit_seq IS NULL ORDER BY object_id)";
        kernel(&root).query_row(sql, [], |row| row.get(0)).unwrap()
    };
    let texts = needles(&root, &[&hers]);
    let named = ["--workspace", "workspace-a", "--principal", "alice"];
    // Her statement is refused by its kind on the route that reads it, and is a key never written on one that does not.
    let refused = (1, Value::Null, NO_MEMORY.to_owned());
    let unnameable =
        "eidnara-host workspace: erase rejected (invalid: invalid_input); nothing was written\n";
    let unnameable = (1, Value::Null, unnameable.to_owned());
    assert_eq!(erase_in(&root, &named, "her-statement"), unnameable);
    for other in [
        &named[..2],
        &["--workspace", "workspace-a", "--principal", "bob"],
    ] {
        assert_eq!(erase_in(&root, other, "her-statement"), refused);
    }
    for _ in 0..2 {
        assert_eq!(erase_in(&root, &named, &hers), applied(0, done()));
        assert_gone(&root, &texts);
        assert_eq!(payload(&root, &hers), marker());
        assert_eq!(payload(&root, "statement")["summary"], said);
        assert_eq!(live(), "her-statement,second,shared,statement");
        assert_eq!(read_as(&root, bob, "shared"), shared);
    }

    let texts = needles(&root, &["second"]);
    assert_eq!(erase_in(&root, &named[..2], "second"), refused);
    assert_eq!(commits(&root).len(), 1);
    needles(&root, &["second"]);
    assert_eq!(erase_in(&root, &named, "second"), applied(0, done()));
    assert_gone(&root, &texts);
    assert_eq!(payload(&root, "her-statement")["summary"], her_words);
    assert_eq!(live(), "her-statement,shared,statement");
    daemon.shutdown();
}

/// LC1, LC3 and I2 by the command. The key of another workspace is refused in the words of a key never written, and
/// again so on a second run, and nothing is written. With a reader in flight the erase is applied and `pending`; the
/// same command behind the reader is `done`, and again on a third run, and the three runs made one commit. No file
/// holds the text then. The operation key is worked outside the crate by `sha256sum`: the label, then the key and the
/// operator, each behind its length.
#[tokio::test]
async fn the_command_erases_one_record_once_and_is_pending_beside_a_reader() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start(&root);
    let project = unmapped_root("workspace-a");
    for (key, operation) in [
        ("first", insert("note-1", "first")),
        (
            "second",
            supersede("note-1", "note-2", 2, &prose("second", 12)),
        ),
    ] {
        let answer = send(&daemon, &project, commit(&project, key, vec![operation])).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    let texts = needles(&root, &["note-1", "note-2"]);
    let (ours, theirs) = (
        ["--workspace", "workspace-a"],
        ["--workspace", "workspace-b"],
    );
    let refused = (1, Value::Null, NO_MEMORY.to_owned());
    assert_eq!(erase_in(&root, &theirs, "note-2"), refused);
    assert_eq!(erase_in(&root, &ours, "never-written"), refused);
    assert_eq!(erase_in(&root, &theirs, "note-2"), refused, "run again");
    assert_eq!(commits(&root), Vec::<[String; 3]>::new());
    assert_holds(&root, &texts, KERNEL_LOG);

    let reader = kernel(&root);
    reader.execute_batch("BEGIN").unwrap();
    let rows = "SELECT COUNT(*) FROM decisions";
    let held: i64 = reader.query_row(rows, [], |row| row.get(0)).unwrap();
    assert_eq!(held, 2);
    let pending = applied(1, pending("write_ahead_log"));
    assert_eq!(erase_in(&root, &ours, "note-2"), pending);
    assert_eq!(payload(&root, "note-2"), marker());
    assert_eq!(commits(&root).len(), 1);
    assert_holds(&root, &texts, KERNEL_LOG);
    drop(reader);
    for _ in 0..2 {
        assert_eq!(erase_in(&root, &ours, "note-2"), applied(0, done()));
        assert_gone(&root, &texts);
    }
    let key = "erase-5fb0c80de8efbcd351c9009d1507afd179392d78e85adf93df9e3ccab27bbd52";
    let once = [key, "operator", "workspace_erase_record"].map(str::to_owned);
    assert_eq!(commits(&root), [once]);
    daemon.shutdown();
}

/// I4: the daemon is killed behind the erase's commit and ahead of its answer, while a reader holds the log back. The
/// outcome is unknown, and the same command on the next daemon is `done` with no further commit.
#[tokio::test]
async fn an_answer_lost_behind_the_commit_is_unknown_and_the_same_command_settles_it() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let mut daemon = start(&root);
    let project = unmapped_root("workspace-a");
    let request = commit(&project, "note", vec![insert("note", "note")]);
    let answer = send(&daemon, &project, request).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    let texts = needles(&root, &["note"]);
    let reader = kernel(&root);
    let snapshot = "BEGIN; SELECT COUNT(*) FROM decisions";
    reader.execute_batch(snapshot).unwrap();

    let workspace = ["--workspace", "workspace-a"];
    let erase = std::thread::spawn({
        let root = root.clone();
        move || erase_in(&root, &workspace, "note")
    });
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while commits(&root).is_empty() {
        assert!(std::time::Instant::now() < deadline, "no commit");
        std::thread::sleep(Duration::from_millis(5));
    }
    daemon.kill();
    let (status, printed, stderr) = erase.join().unwrap();
    assert_eq!((status, printed), (1, Value::Null), "{stderr}");
    let end = "; the erase may be applied, so run the same command again\n";
    let unknown = stderr.starts_with("eidnara-host workspace: erase outcome unknown (");
    assert!(unknown && stderr.ends_with(end), "{stderr}");
    drop(reader);

    let daemon = start(&root);
    // The read waits until the store is open.
    let request = read_request(&project, "operator", "explicit_search", None);
    send(&daemon, &project, request).await;
    assert_eq!(erase_in(&root, &workspace, "note"), applied(0, done()));
    assert_eq!(commits(&root).len(), 1);
    assert_gone(&root, &texts);
    daemon.shutdown();
}

/// A record that two others were merged into is `done` with their ids in `joined`, and the status is 0. The erase of one
/// that was merged into it leaves its key `changed` with the survivor's key and revision, and the survivor's text.
#[tokio::test]
async fn a_done_erase_with_joined_records_exits_0() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start(&root);
    let project = unmapped_root("workspace-a");
    let merged = prose("merged", 12);
    let merge = |from: &str| supersede(from, "whole", 2, &merged);
    for (key, operations) in [
        ("write", vec![insert("one", "one"), insert("two", "two")]),
        ("spaced", vec![insert("a key/1", "spaced")]),
        ("merge", vec![merge("one"), merge("two")]),
    ] {
        let answer = send(&daemon, &project, commit(&project, key, operations)).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    let erased = |key, joined: &[&str]| {
        let erase = erase_in(&root, &["--workspace", "workspace-a"], key);
        assert_eq!(
            erase,
            applied(0, json!({"state": "done", "joined": joined}))
        );
        assert_eq!(payload(&root, key), marker());
    };
    // A key is taken as it stands: in its decoded form it is found, and percent-encoded, as a list can show it, it is not.
    let encoded = erase_in(&root, &["--workspace", "workspace-a"], "a%20key%2F1");
    assert_eq!(encoded, (1, Value::Null, NO_MEMORY.to_owned()));
    erased("a key/1", &[]);
    erased("one", &["whole"]);
    let mut gateway = GatewayProcess::start(&root, &[]);
    let handle = handle_of(&gateway.exchange(&bind("b-1", "workspace-a")), "b-1");
    let survivor = gateway.exchange(&read("r-1", &handle, "one", 1));
    let changed = json!({"request_id": "r-1", "outcome": "changed", "key": "whole", "revision": 2});
    assert_eq!(survivor, changed);
    let content = gateway.exchange(&read("r-2", &handle, "whole", 2));
    assert_eq!(content["content"]["summary"], merged, "{content}");
    assert_eq!(gateway.finish().0, 0);
    erased("whole", &["one", "two"]);
    assert_eq!(payload(&root, "two")["summary"], prose("two", 12));
    daemon.shutdown();
}

/// A seeding statement sent again prints what its first send printed. Behind the erase of the memory that it wrote it is
/// refused as a reused key, with status 1 and nothing on standard output, and the statement of a memory that stands
/// still prints its first line.
#[tokio::test]
async fn a_seeding_statement_is_refused_behind_the_erase_of_the_memory_it_wrote() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start(&root);
    std::fs::write(root.join("eidnara/portable-seeding.marker"), b"").expect("the marker");
    let project = unmapped_root("workspace-a");
    // The read waits until the store is open.
    let request = read_request(&project, "operator", "explicit_search", None);
    send(&daemon, &project, request).await;
    let seed = |name: &str| {
        let statement = put("workspace-a", name, &format!("the words of {name}"));
        ended(gateway_command(&root, &["--seed", &statement]))
    };
    let (first, stands) = (seed("first"), seed("stands"));
    assert_eq!((first.0, stands.0), (0, 0), "{first:?} {stands:?}");
    assert_eq!(seed("first"), first);

    let key = printed(&first.1)["object_id"].as_str().unwrap().to_owned();
    let erase = erase_in(&root, &["--workspace", "workspace-a"], &key);
    assert_eq!(erase, applied(0, done()));
    let refused = "eidnara-host gateway: seeding rejected (invalid: operation_key_reused); nothing was written\n";
    assert_eq!(seed("first"), (1, String::new(), refused.to_owned()));
    assert_eq!(seed("stands"), stands);
    daemon.shutdown();
}

/// With `--directory` the directory alone names the project: a directory below a checkout's root names the project at
/// that root, with any workspace id, also where the project's memory is turned off, as a Find of it shows. The home directory is refused as
/// Bind refuses it, and without `--directory` the same id names a workspace of its own. A key never written is refused
/// with `--directory` in a line that does not name the flag.
#[tokio::test]
async fn a_directory_alone_names_the_project() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let checkout = std::fs::canonicalize(scratch.path())
        .unwrap()
        .join("checkout");
    let below = checkout.join("deep/below");
    for directory in [&below, &checkout.join(".git"), &checkout.join(".eidnara")] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let off = json!({"memory": {"enabled": false}}).to_string();
    std::fs::write(checkout.join(".eidnara/eidnara.jsonc"), off).unwrap();
    let daemon = start(&root);
    let request = commit(&checkout, "note", vec![insert("note", "note")]);
    let answer = send(&daemon, &checkout, request).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    let texts = needles(&root, &["note"]);
    let mut gateway = GatewayProcess::start(&root, &[]);
    let mut mapped = bind("b-1", "any id");
    mapped["bind"]["directory"] = json!(checkout);
    mapped["bind"]["existing_project"] = json!(true);
    let handle = handle_of(&gateway.exchange(&mapped), "b-1");
    let off = gateway.exchange(&find("f-1", &handle, "note0001"));
    assert_eq!(off["results"], json!([]), "{off}");
    assert_eq!(gateway.finish().0, 0);

    let below = below.to_str().unwrap();
    let named = |home: &Path| {
        let mut command = erase_command(
            &root,
            &[
                "--workspace",
                "any id",
                "--directory",
                below,
                "--key",
                "note",
            ],
        );
        command.args(["--operator", OPERATOR]).env("HOME", home);
        let (status, stdout, stderr) = ended_under(&root, command);
        (status, printed(&stdout), stderr)
    };
    let refused =
        "eidnara-host workspace: erase refused with directory_unresolved; nothing was written\n";
    let refused = (1, Value::Null, refused.to_owned());
    assert_eq!(
        named(&checkout),
        refused,
        "the checkout is the home directory"
    );
    let unmapped = erase_in(&root, &["--workspace", "any id"], "note");
    assert_eq!(unmapped, (1, Value::Null, NO_MEMORY.to_owned()));
    let args = ["--workspace", "any id", "--directory", below];
    let unwritten = erase_in(&root, &args, "never-written");
    assert_eq!(
        unwritten,
        (1, Value::Null, NO_MEMORY_IN_DIRECTORY.to_owned())
    );
    assert_eq!(commits(&root), Vec::<[String; 3]>::new());
    assert_eq!(named(scratch.path()), applied(0, done()));
    assert_gone(&root, &texts);
    daemon.shutdown();
}

/// A project whose directory is gone, as one that has moved or was deleted leaves its path, is refused with nothing
/// written. An empty directory at that path names the project again, and the erase is applied. Where a directory above
/// it holds a `.git`, an empty one names that outer project, and one with an empty `.git` of its own names this one.
#[tokio::test]
async fn a_project_that_is_gone_is_named_once_a_directory_stands_at_its_path() {
    for is_nested in [false, true] {
        let state = tempfile::tempdir().expect("a state root");
        let root = std::fs::canonicalize(state.path()).expect("the root resolves");
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let outer = std::fs::canonicalize(scratch.path()).unwrap();
        let checkout = outer.join("checkout");
        std::fs::create_dir_all(checkout.join(".git")).unwrap();
        if is_nested {
            std::fs::create_dir(outer.join(".git")).unwrap();
        } else {
            let above = (outer.ancestors()).find(|above| above.join(".git").exists());
            assert_eq!(above, None, "point TMPDIR outside every checkout");
        }
        let daemon = start(&root);
        let request = commit(&checkout, "note", vec![insert("note", "note")]);
        let answer = send(&daemon, &checkout, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        let texts = needles(&root, &["note"]);
        std::fs::remove_dir_all(&checkout).unwrap();

        let path = checkout.to_str().unwrap();
        let named = ["--workspace", "any id", "--directory", path];
        let refused = "eidnara-host workspace: erase refused with directory_unresolved; nothing was written\n";
        let refused = (1, Value::Null, refused.to_owned());
        assert_eq!(erase_in(&root, &named, "note"), refused);
        std::fs::create_dir(&checkout).unwrap();
        if is_nested {
            let of_outer = (1, Value::Null, NO_MEMORY_IN_DIRECTORY.to_owned());
            assert_eq!(erase_in(&root, &named, "note"), of_outer);
            std::fs::create_dir(checkout.join(".git")).unwrap();
        }
        assert_eq!(commits(&root), Vec::<[String; 3]>::new());
        assert_holds(&root, &texts, KERNEL_LOG);
        assert_eq!(erase_in(&root, &named, "note"), applied(0, done()));
        assert_gone(&root, &texts);
        daemon.shutdown();
    }
}

/// What the daemon's capture writes: a statement and a correction whose sentence names the old value, each approved by
/// a statement record. Erased by the id of either revision, no row of the Kernel store holds the old value. What was
/// captured under a name, in a project of a harness, is erased where the command gives that name beside the directory, is
/// no memory where it gives another or none, with nothing written, and what was captured under none is erased on both
/// routes, its statement records with it.
#[tokio::test]
async fn a_captured_statement_and_its_correction_are_erased_by_the_id_of_either() {
    const STATED: &str = "The staging deploy port is 4321zq.";
    const CORRECTED: &str = "The staging deploy port is 8765zq, not 4321zq.";
    let named = Some("alice");
    for (erased, principal, eraser) in [
        (0, None, None),
        (1, None, None),
        (1, None, named),
        (1, named, named),
    ] {
        let state = tempfile::tempdir().expect("a state root");
        let root = std::fs::canonicalize(state.path()).expect("the root resolves");
        let daemon = FixtureProcess::start_folding_at(root.clone());
        let scratch = tempfile::tempdir().expect("a checkout");
        let checkout = std::fs::canonicalize(scratch.path()).expect("the checkout resolves");
        std::fs::create_dir(checkout.join(".git")).unwrap();
        let (project, mut args) = match principal {
            None => (
                unmapped_root("workspace-a"),
                vec!["--workspace", "workspace-a"],
            ),
            Some(_) => {
                let directory = checkout.to_str().unwrap();
                let args = vec!["--workspace", "any id", "--directory", directory];
                (checkout.clone(), args)
            }
        };
        let client = daemon.client().await;
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let mut identity = route_identity(&project, "pi", "typed");
        identity.principal = principal.map(str::to_owned);
        let route = client.open_route(target, identity).await;
        let route = route.expect("a route opens");
        wait_for_store(&client, route, "typed").await;
        let call = async |method: &str, state: &str, mut body: Value| {
            body["method"] = json!(method);
            body["session_id"] = json!("typed");
            let answer = request_json(&client, route, body).await;
            assert_eq!(answer["state"], state, "{answer}");
            answer
        };
        for (id, text) in [("m-1", STATED), ("m-2", CORRECTED)] {
            let message = json!({"id": id, "role": "user", "text": text});
            call("memory.capture", "accepted", json!({"messages": [message]})).await;
            let work = call("memory.capture.next", "work", json!({})).await;
            let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
            let mut memory = json!({
                "category": "CONFIG_VALUES", "content": text, "quote": text,
                "speaker": "user", "lifetime": "lasting",
            });
            if text == CORRECTED {
                memory["replaces"] = prompt["existing_memories"][0]["id"].clone();
            }
            let message = &prompt["messages"][0]["id"];
            let decisions = json!([{"message_id": message, "memories": [memory]}]);
            let output = json!({"version": 1, "decisions": decisions}).to_string();
            let answer = json!({"lease": work["lease"], "model": work["model"], "output": output});
            call("memory.capture.submit", "processed", answer).await;
        }
        // The two revisions, oldest first: the second replaced the first.
        let ids: Vec<(String, Option<String>)> = {
            let store = kernel(&root);
            let sql = "SELECT object_id, superseded_by FROM object_registry
                       WHERE source_id = 'memory_capture' ORDER BY created_commit_seq";
            let mut statement = store.prepare(sql).unwrap();
            let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
            rows.unwrap().map(Result::unwrap).collect()
        };
        assert_eq!(ids.len(), 2, "{ids:?}");
        assert_eq!(ids[0].1.as_ref(), Some(&ids[1].0), "{ids:?}");
        assert!(
            payload(&root, &ids[1].0)["summary"]
                .to_string()
                .contains("4321zq")
        );
        let held = rows_holding(&kernel(&root), "4321zq");
        assert_eq!(
            held,
            [("decisions".to_owned(), 4)],
            "two memories, two statement records"
        );
        // The correction and its statement record stand, and the erase retires both.
        let live = "SELECT COUNT(*) FROM decisions WHERE invalidated_commit_seq IS NULL";
        assert_eq!(count(&root, live), 2);

        // The read that the list of memories makes.
        let listed = async || {
            let request = read_request(&project, "typed", "explicit_search", None);
            request_json(&client, route, request).await["rows"].to_string()
        };
        assert!(listed().await.contains(CORRECTED));

        if principal.is_some() {
            let refused = (1, Value::Null, NO_MEMORY_IN_DIRECTORY.to_owned());
            assert_eq!(erase_in(&root, &args, &ids[erased].0), refused);
            let of_bob = [&args[..], &["--principal", "bob"]].concat();
            assert_eq!(erase_in(&root, &of_bob, &ids[erased].0), refused);
            assert_eq!(commits(&root), Vec::<[String; 3]>::new());
            assert_eq!(count(&root, live), 2);
            assert_eq!(rows_holding(&kernel(&root), "4321zq"), held);
        }
        if let Some(eraser) = eraser {
            args.extend(["--principal", eraser]);
        }
        let answer = erase_in(&root, &args, &ids[erased].0);
        assert_eq!(answer, applied(0, done()));
        assert_eq!(rows_holding(&kernel(&root), "4321zq"), []);
        assert_eq!(count(&root, live), 0);
        assert_eq!(listed().await, "[]", "no rule comes back");
        client.close().await.expect("the client closes");
        daemon.shutdown();
    }
}

/// The values of each run against a scripted host or none: every one holds the marked word, which no stream may hold.
const MARKED: [&str; 10] = [
    "--workspace",
    "zebrine-workspace",
    "--directory",
    "/zebrine-directory",
    "--key",
    "zebrine-key",
    "--operator",
    "zebrine-op\u{e9}rator",
    "--principal",
    "zebrine-principal",
];

/// The arguments of [`MARKED`] with `value` in the place of the value of `name`, and without the directory and the
/// principal that it does not name.
fn marked<'a>(name: &str, value: &'a str) -> Vec<&'a str> {
    let pairs = MARKED
        .chunks(2)
        .filter(|pair| !["--directory", "--principal"].contains(&pair[0]) || name == pair[0]);
    let set = |pair: &'a [&'a str]| [pair[0], if pair[0] == name { value } else { pair[1] }];
    pairs.flat_map(set).collect()
}

/// A wrong argument is a usage error: status 2, no line on standard output, and the reason with the usage behind it on
/// standard error. A value at its bound passes, and so does a principal that is all blank or begins with a hyphen; the
/// run then ends for want of a daemon or of the directory.
#[test]
fn a_wrong_argument_is_a_usage_error_with_no_value_repeated() {
    let root = tempfile::tempdir().expect("a data root");
    let run = |args: &[&str]| ended(erase_command(root.path(), args));
    // Each one byte past its bound, and within it in characters.
    let long = |count| format!("zebrine{}", "\u{e9}".repeat(count));
    let (long_operator, long_name) = (long(253), long(125));
    assert_eq!((long_operator.len(), long_name.len()), (513, 257));
    let long_directory = format!("/{}", "zebrine/".repeat(512));
    let directory = "--directory requires an absolute path of at most 4096 bytes";
    let blank = "--operator requires 1 to 512 bytes that are not all blank";
    let mut rows = vec![
        (marked("--operator", " \t"), blank),
        (marked("--operator", &long_operator), blank),
        (
            marked("--workspace", &long_name),
            "--workspace requires 1 to 256 bytes",
        ),
        (
            marked("--principal", &long_name),
            "--principal requires 1 to 256 bytes",
        ),
        (marked("--principal", ""), "--principal requires a value"),
        (
            marked("--principal", "--operator"),
            "--principal requires a value",
        ),
        (marked("--key", "--principal"), "--key requires a value"),
        (
            vec!["--principal", "zebrine", "--principal", "zebrine"],
            "duplicate --principal",
        ),
        (marked("--directory", "zebrine/below"), directory),
        (marked("--directory", &long_directory), directory),
        (
            marked("--operator", "--directory"),
            "--operator requires a value",
        ),
        (marked("--key", ""), "--key requires a value"),
        (marked("--key", "--help"), "--key requires a value"),
        (
            vec!["--key", "zebrine", "--key", "zebrine"],
            "duplicate --key",
        ),
        (vec!["zebrine"], "unknown workspace argument"),
        // A value joined to its option is no option of the command's, so no line repeats it.
        (vec!["--principal=zebrine"], "unknown workspace argument"),
        (
            vec!["--reason", "zebrine"],
            "unknown workspace argument: --reason",
        ),
    ];
    for left_out in ["--workspace", "--key", "--operator"] {
        let mut args = marked("", "");
        let at = args.iter().position(|arg| *arg == left_out).unwrap();
        args.drain(at..at + 2);
        let reason = ["workspace erase-record requires", left_out].join(" ");
        rows.push((args, reason.leak()));
    }
    // Each value spelled as an option of the command's, or as its help, is a value left out.
    for name in ["--workspace", "--key", "--operator", "--principal"] {
        for word in [
            "--workspace",
            "--directory",
            "--key",
            "--operator",
            "--principal",
            "--help",
            "-h",
        ] {
            rows.push((
                marked(name, word),
                format!("{name} requires a value").leak(),
            ));
        }
    }
    for (args, reason) in rows {
        let (status, stdout, stderr) = run(&args);
        assert_eq!((status, stdout.as_str()), (2, ""), "{args:?}: {stderr}");
        let said = format!("eidnara-host: {reason}\nusage: eidnara-host <command>\n");
        assert!(stderr.starts_with(&said), "{args:?}: {stderr}");
        assert!(!stderr.contains("zebrine"), "{args:?}: {stderr}");
        assert!(!stderr.contains("data root: "), "{args:?}: {stderr}");
    }
    let made = std::fs::read_dir(root.path()).unwrap().count();
    assert_eq!(made, 0, "a usage error lays nothing under the data root");
    // Each at its bound passes the parser, and the run ends where it would with any other value: a directory of one
    // name that long resolves to none, and no daemon runs.
    let unreachable = "daemon_unreachable";
    for (name, value, word) in [
        ("--operator", "o".repeat(512), unreachable),
        ("--workspace", "w".repeat(256), unreachable),
        ("--principal", "p".repeat(256), unreachable),
        // A name is held to its length alone, so one that is all blank passes the parser, where an operator's id does
        // not, and so does one that begins as an option does and is none of the command's.
        ("--principal", " \t".to_owned(), unreachable),
        ("--principal", "--p".to_owned(), unreachable),
        (
            "--directory",
            format!("/{}", "d".repeat(4095)),
            "directory_unresolved",
        ),
    ] {
        let (status, _, stderr) = run(&marked(name, &value));
        let refused =
            format!("eidnara-host workspace: erase refused with {word}; nothing was written\n");
        let line = without_root(root.path(), &stderr);
        assert_eq!((status, line), (1, refused), "{name}");
    }
}

/// A host in the daemon's place that answers each request with `answer` and keeps the requests and the harness of each
/// route it opened. The read that the gateway sends behind each route's open, `kernel.project.show`, it answers as a
/// daemon that resolved the root as its caller did, and keeps it out of the requests: `unshown` counts the routes whose
/// open that read has not followed yet.
#[derive(Clone)]
pub struct Scripted {
    pub answer: Arc<Mutex<Result<Value, &'static str>>>,
    /// The answers of single methods, each in the place of an `answer` that is no error.
    pub answers: Arc<Mutex<HashMap<&'static str, Value>>>,
    /// Whether a route that names a person is refused.
    pub refuses_persons: Arc<AtomicBool>,
    pub requests: Arc<Mutex<Vec<Value>>>,
    pub routes: Arc<Mutex<Vec<String>>>,
    pub unshown: Arc<Mutex<usize>>,
}

impl Scripted {
    pub fn answering(answer: Value) -> Self {
        Self {
            answer: Arc::new(Mutex::new(Ok(answer))),
            answers: Arc::default(),
            unshown: Arc::default(),
            refuses_persons: Arc::default(),
            requests: Arc::default(),
            routes: Arc::default(),
        }
    }

    /// Runs the host on the data root `root` with `wire` as its word for the wire it speaks: once it answers, the token
    /// that stops it and its task.
    pub async fn serve(
        &self,
        root: &Path,
        wire: Option<String>,
    ) -> (
        CancellationToken,
        tokio::task::JoinHandle<Result<(), host_runtime::HostError>>,
    ) {
        let config = HostConfig {
            data_dir: Some(root.to_owned()),
            wire_digest: wire,
            ..HostConfig::default()
        };
        let stop = CancellationToken::new();
        let running = tokio::spawn(host_runtime::run(self.clone(), config, stop.clone()));
        let publication = host_runtime::runtime_dir_path(Some(root)).unwrap();
        let publication = publication.join(host_runtime::CONNECTION_FILE_NAME);
        let up = async {
            while host_runtime::Client::connect(&publication).await.is_err() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        let up = tokio::time::timeout(Duration::from_secs(20), up).await;
        up.expect("the host answers");
        (stop, running)
    }
}

impl HostHandler for Scripted {
    fn manifests(&self) -> Vec<ManifestSnapshot> {
        vec![ManifestSnapshot {
            module_id: "context".to_owned(),
            module_version: "0.0.0".to_owned(),
            provides: vec![json!({
                "role": "tool_provider",
                "tools": [{"name": "scripted", "execution_mode": "pure", "schema": {"type": "object"}}],
                "identity_scope": ["session", "project"],
                "concurrency": "module_managed",
                "emits_push": false,
                "sub_supervises": false,
            })],
            control_ops: Vec::new(),
        }]
    }

    async fn initialize(&self, _init: HostInit) -> Result<(), InitError> {
        Ok(())
    }

    async fn bind(&self, _: RouteHandle, _: RouteTarget, identity: RouteIdentity) -> BindOutcome {
        self.routes.lock().unwrap().push(identity.harness);
        if identity.principal.is_some() && self.refuses_persons.load(Ordering::SeqCst) {
            return BindOutcome::Reject {
                code: "zebrine".to_owned(),
                message: "zebrine-key is not taken".to_owned(),
            };
        }
        *self.unshown.lock().unwrap() += 1;
        BindOutcome::Accept
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        let request: Value = serde_json::from_slice(&ctx.body).unwrap();
        let method = request["method"].as_str().unwrap_or_default();
        let of_the_method = self.answers.lock().unwrap().get(method).cloned();
        let follows_an_open = {
            let mut unshown = self.unshown.lock().unwrap();
            let follows = *unshown > 0 && method == "kernel.project.show";
            *unshown -= usize::from(follows);
            follows
        };
        let answer = if follows_an_open {
            json!({"state": {"kind": "available"}}).to_string()
        } else {
            self.requests.lock().unwrap().push(request);
            match &*self.answer.lock().unwrap() {
                Ok(answer) => of_the_method.as_ref().unwrap_or(answer).to_string(),
                Err(code) => return RequestOutcome::error(*code, "zebrine-key is not taken"),
            }
        };
        let mut body = ctx.reserve_output(answer.len()).await.unwrap();
        body.extend_from_slice(answer.as_bytes()).unwrap();
        RequestOutcome::Response {
            body,
            binary: false,
        }
    }

    async fn route_gone(&self, _: RouteHandle) {}

    async fn health(&self) -> HealthReport {
        HealthReport::ok()
    }

    async fn shutdown(&self) {}
}

/// Waits until `reached` holds.
fn until(what: &str, mut reached: impl FnMut() -> bool) {
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while !reached() {
        assert!(std::time::Instant::now() < deadline, "{what}: not reached");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// SIGINT that comes behind an act's request and ahead of its answer ends each act in a line of its own on standard
/// error, with nothing on standard output, and the process ends by it. It rejects the line of one act for another.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_signal_ahead_of_the_answer_ends_each_act_in_a_line_of_its_own() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let whole = ["--workspace", "workspace-a", "--operator", OPERATOR];
    let one = [&whole[..], &["--key", "note"]].concat();
    let file = root.join("memories");
    std::fs::write(&file, super::import::whole(&[])).unwrap();
    let from = [&whole[..], &["--from", file.to_str().unwrap()]].concat();
    for (act, args, said) in [
        (
            "import",
            &from[..],
            "the import, which may have stored a part of the file; run the same command again",
        ),
        (
            "erase-record",
            &one[..],
            "the erase, which may have been applied; run the same command again",
        ),
        (
            "archive",
            &whole,
            "the archive, which may have been written; read the workspace with `workspace show`",
        ),
        (
            "restore",
            &whole,
            "the restore, which may have been written; read the workspace with `workspace show`",
        ),
    ] {
        // A host for each act: a handler that waits for the lock holds a thread of the runtime.
        let host = Scripted::answering(Value::Null);
        let wire = host_runtime::wire_digest().to_owned();
        let (stop, running) = host.serve(&root, Some(wire)).await;
        let (end, stdout, stderr) = {
            // The host records a request and then takes this lock to answer it, so no answer comes meanwhile.
            let _held = host.answer.lock().unwrap();
            let mut command = workspace_command_with(&["--default-signal=INT"], &root, act, args);
            let command = command.spawn().expect("the command starts");
            until(act, || !host.requests.lock().unwrap().is_empty());
            send_signal(&command, Signal::INT);
            waited(&root, command)
        };
        let line = format!("eidnara-host workspace: SIGINT ended {said}\n");
        let ended = (end.signal(), stdout.as_str(), stderr);
        assert_eq!(ended, (Some(2), "", line), "{act}: {end}");
        stop.cancel();
        running.await.unwrap().expect("the host ends");
    }
}

/// A command whose print waits on a pipe that nobody reads still ends by a signal: behind the answer, and where the
/// signal's own line is what waits. It rejects a command that keeps its signals once the wait for the daemon is over.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_signal_ends_a_command_whose_print_nobody_reads() {
    use std::io::Write as _;

    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let erased = json!({"state": {"kind": "available"}, "receipt": {"commit_seq": 7, "replayed": false},
        "known_as_of": 7, "tokens": [], "merged": [], "erase": done()});
    for is_answered in [true, false] {
        let host = Scripted::answering(erased.clone());
        let wire = host_runtime::wire_digest().to_owned();
        let (stop, running) = host.serve(&root, Some(wire)).await;
        // Behind a timeout below the reader goes with the test, and the print that waits then fails.
        let (_reader, mut writer) = std::io::pipe().unwrap();
        let filled = vec![b'.'; rustix::pipe::fcntl_getpipe_size(&writer).unwrap()];
        writer.write_all(&filled).unwrap();
        let end = {
            let _held = (!is_answered).then(|| host.answer.lock().unwrap());
            let args = marked("", "");
            let taken = ["--default-signal=TERM"];
            let mut command = workspace_command_with(&taken, &root, "erase-record", &args)
                .stdout(writer.try_clone().unwrap())
                .stderr(writer)
                .spawn()
                .unwrap();
            until("a request", || !host.requests.lock().unwrap().is_empty());
            if is_answered {
                // The first argument of the call that the main thread waits in: standard output, which it writes to.
                let call = format!("/proc/{}/syscall", command.id());
                until("the print", || {
                    let call = std::fs::read_to_string(&call).unwrap();
                    call.split(' ').nth(1) == Some("0x1")
                });
            }
            send_signal(&command, Signal::TERM);
            let mut end = None;
            until("the end", || {
                end = command.try_wait().unwrap();
                end.is_some()
            });
            end.and_then(|end| end.signal())
        };
        assert_eq!(end, Some(15), "answered {is_answered}");
        stop.cancel();
        running.await.unwrap().expect("the host ends");
    }
}

/// Each answer that a daemon can give, and each end ahead of the request, has its one line on standard error with the
/// status 1 and no line on standard output, and neither stream holds a value of the arguments, also where the
/// text of an error or a reason holds one. An applied erase is printed as the daemon sent it, with a cause and a
/// member that this build does not know. Each run opens one route with the harness `cli` and sends, behind the read that follows the route's open, one request, the one the ticket states; its digest and its
/// session are worked by `sha256sum`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_end_without_a_line_says_whether_anything_was_written() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let nothing = |words: &str| format!("{words}; nothing was written");
    let unknown = |words: &str| {
        format!(
            "erase outcome unknown ({words}); the erase may be applied, so run the same command again"
        )
    };
    let check = |under: Option<&Path>, command, line: &str| {
        let (status, stdout, stderr) = match under {
            Some(root) => ended_under(root, command),
            None => ended(command),
        };
        let line = format!("eidnara-host workspace: {line}\n");
        assert_eq!((status, stdout.as_str(), stderr), (1, "", line));
    };
    let args = marked("", "");
    check(
        Some(&root),
        erase_command(&root, &args),
        &nothing("erase refused with daemon_unreachable"),
    );
    check(
        Some(&root),
        erase_command(&root, &MARKED),
        &nothing("erase refused with directory_unresolved"),
    );
    let mut rootless = erase_command(&root, &args);
    rootless.env("XDG_DATA_HOME", "relative");
    check(None, rootless, &nothing("no data directory"));
    // A line feed in the root's own name leaves the refusal one line.
    let open = tempfile::Builder::new().prefix("a\nb").tempdir().unwrap();
    let open = std::fs::canonicalize(open.path()).unwrap();
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).unwrap();
    let insecure = format!(
        "refusing insecure managed directory ancestor at {}: wrong type, owner, mode, or link count",
        open.display().to_string().replace('\n', "?")
    );
    // That refusal names the root already.
    check(None, erase_command(&open, &args), &nothing(&insecure));
    // What lies beneath an accepted root is the daemon's to judge. A runtime directory that others can read is a fault
    // there, which the look at the root's namespace reports; the command goes on and finds no daemon.
    let lower = tempfile::tempdir().unwrap();
    let lower = std::fs::canonicalize(lower.path()).unwrap();
    let runtime = host_runtime::runtime_dir_path(Some(&lower)).unwrap();
    std::fs::create_dir_all(&runtime).unwrap();
    for (directory, mode) in [(runtime.parent().unwrap(), 0o700), (&*runtime, 0o755)] {
        std::fs::set_permissions(directory, std::fs::Permissions::from_mode(mode)).unwrap();
    }
    let fault = host_runtime::NamespaceAnchor::capture(Some(&lower)).err();
    assert!(
        matches!(&fault, Some(host_runtime::InstanceError::Insecure { path, .. }) if *path == runtime),
        "{fault:?}"
    );
    check(
        Some(&lower),
        erase_command(&lower, &args),
        &nothing("erase refused with daemon_unreachable"),
    );

    let host = Scripted::answering(Value::Null);
    let publication = host_runtime::runtime_dir_path(Some(&root)).unwrap();
    let publication = publication.join(host_runtime::CONNECTION_FILE_NAME);
    // A daemon that names another wire, or none, is asked for no route, and neither is one that refuses the question.
    let own = Some(host_runtime::wire_digest().to_owned());
    for (wire, word) in [
        (Some("0".repeat(64)), "another_build"),
        (None, "another_build"),
        (own.clone(), "daemon_unreachable"),
    ] {
        let named = wire == own;
        let (stop, running) = host.serve(&root, wire).await;
        if named {
            let published = host_runtime::read_connection_file(&publication).unwrap();
            host_runtime::refuse_host_status_for_test(published.daemon_id);
        }
        check(
            Some(&root),
            erase_command(&root, &args),
            &nothing(&format!("erase refused with {word}")),
        );
        assert_eq!(*host.routes.lock().unwrap(), Vec::<String>::new());
        stop.cancel();
        running.await.unwrap().expect("the host ends");
    }
    let (stop, running) = host.serve(&root, own).await;

    let state = |kind: &str, reason: &str| Ok(json!({"state": {"kind": kind, "reason": reason}}));
    let whole = json!({"state": {"kind": "available"}, "receipt": {"commit_seq": 7, "replayed": false},
        "known_as_of": 7, "tokens": [], "merged": [], "erase": done()});
    // The whole answer with `value` at the pointer `at`.
    let with = |at: &str, value: Value| {
        let mut answer = whole.clone();
        *answer.pointer_mut(at).unwrap() = value;
        Ok(answer)
    };
    let applied = |erase: Value| with("/erase", erase);
    let rejected = |member: &str, value: Value| {
        Ok(json!({"state": {"kind": "invalid", "reason": "not_found"}, member: value}))
    };
    let withheld = "unrecognized_answer: reason_withheld";
    // One run against the scripted host: its line, its one request, and its one route with the harness `cli`.
    let answered = |args: &[&str], answer, line: &str| {
        *host.answer.lock().unwrap() = answer;
        host.requests.lock().unwrap().clear();
        host.routes.lock().unwrap().clear();
        check(Some(&root), erase_command(&root, args), line);
        assert_eq!(host.requests.lock().unwrap().len(), 1);
        assert_eq!(*host.routes.lock().unwrap(), ["cli"]);
    };
    for (answer, line) in [
        (
            state("invalid", "not_found"),
            nothing("no memory of that workspace has that key where this command reaches")
                + "; a memory kept for one principal is reached only with --principal <name>. For a memory of a project that a harness works in, add --directory with a directory of that project.",
        ),
        (
            Err("invalid_params"),
            nothing("erase rejected (host.invalid_params)"),
        ),
        (
            state("invalid", "invalid_input"),
            nothing("erase rejected (invalid: invalid_input)"),
        ),
        (
            state("conflict", "zebrine key"),
            nothing("erase rejected (conflict: reason_withheld)"),
        ),
        (
            state("conflict", "not_found"),
            nothing("erase rejected (conflict: not_found)"),
        ),
        (
            Err("server_busy"),
            nothing("erase refused with host.server_busy"),
        ),
        (
            state("unavailable", "store_busy"),
            unknown("unavailable: store_busy"),
        ),
        (
            state("unavailable", "Zebrine: zebrine-key"),
            unknown("unavailable: reason_withheld"),
        ),
        (state("invalid", "internal"), unknown("invalid: internal")),
        (
            state("invalid", "zebrine-key"),
            nothing("erase rejected (invalid: reason_withheld)"),
        ),
        (
            state("invalid", "zebrine-workspace"),
            nothing("erase rejected (invalid: reason_withheld)"),
        ),
        (
            rejected("receipt", json!({"commit_seq": 7})),
            unknown("invalid: not_found"),
        ),
        (rejected("erase", done()), unknown("invalid: not_found")),
        (
            Err("handler_failed"),
            unknown("host.handler_failed: reason_withheld"),
        ),
        (state("stale", "lag"), unknown(withheld)),
        (
            with(
                "/state",
                json!({"kind": "unavailable", "reason": "store_busy"}),
            ),
            unknown("unavailable: store_busy"),
        ),
        (with("/state", json!({"kind": "stale"})), unknown(withheld)),
        (with("/receipt", Value::Null), unknown(withheld)),
        (with("/receipt/replayed", Value::Null), unknown(withheld)),
        (with("/known_as_of", json!(8)), unknown(withheld)),
        (with("/tokens", Value::Null), unknown(withheld)),
        (with("/merged", json!("one")), unknown(withheld)),
        (
            applied(json!({"state": "done", "joined": [1]})),
            unknown(withheld),
        ),
        (applied(Value::Null), unknown(withheld)),
        (applied(json!({"state": "done"})), unknown(withheld)),
        (
            applied(json!({"state": "pending", "joined": []})),
            unknown(withheld),
        ),
        (
            applied(json!({"state": "begun", "joined": []})),
            unknown(withheld),
        ),
    ] {
        println!("{answer:?}");
        answered(&args, answer, &line);
    }

    // A reason or a failed call's code that is spelled as the operator's id or the principal is withheld, as one spelled
    // as the key or the workspace is. Each operator here is a word, which the one of the other runs is not.
    for (name, value, answer, line) in [
        (
            "--principal",
            "zebrine-principal",
            state("invalid", "zebrine-principal"),
            nothing("erase rejected (invalid: reason_withheld)"),
        ),
        (
            "--principal",
            "zebrine_busy",
            Err("zebrine_busy"),
            unknown("reason_withheld: reason_withheld"),
        ),
        (
            "--principal",
            "server_busy",
            Err("server_busy"),
            nothing("erase refused with reason_withheld"),
        ),
        (
            "--principal",
            "invalid_params",
            Err("invalid_params"),
            nothing("erase rejected (reason_withheld)"),
        ),
        (
            "--principal",
            "host.invalid_params",
            Err("invalid_params"),
            nothing("erase rejected (reason_withheld)"),
        ),
        (
            "--operator",
            "host.zebrine_busy",
            state("unavailable", "host.zebrine_busy"),
            unknown("unavailable: reason_withheld"),
        ),
        (
            "--operator",
            "host.zebrine_busy",
            Err("zebrine_busy"),
            unknown("reason_withheld: reason_withheld"),
        ),
        (
            "--operator",
            "host.server_busy",
            Err("server_busy"),
            nothing("erase refused with reason_withheld"),
        ),
    ] {
        answered(&marked(name, value), answer, &line);
    }

    let later = json!({"state": "pending", "cause": "a_later_cause", "joined": ["one"], "more": 1});
    for (erase, step) in [
        (later, "run the same command again"),
        (pending("claim_artifacts"), SOON),
    ] {
        *host.answer.lock().unwrap() = applied(erase.clone());
        let (status, stdout, stderr) = ended_under(&root, erase_command(&root, &args));
        let line = format!("eidnara-host workspace: {step}; {PENDING}");
        assert_eq!((status, printed(&stdout), stderr), (1, erase, line));
    }

    *host.answer.lock().unwrap() = applied(done());
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let output = erase_command(&root, &args).stdout(writer).output().unwrap();
    let line = "eidnara-host workspace: the erase was applied, and its line was not printed: broken pipe\n";
    let stderr = without_root(&root, &String::from_utf8(output.stderr).unwrap());
    assert_eq!((output.status.code(), stderr.as_str()), (Some(1), line));

    // The last run ahead of the applied ones, and those three.
    let mut requests = std::mem::take(&mut *host.requests.lock().unwrap());
    assert_eq!(requests.len(), 4);
    let mut request = requests.remove(3);
    let bound = request.as_object_mut().unwrap();
    let session = "gw-a32cd8239a8391f98ad08ca0daf1f329f9fdea7a6acbfb6691b160d3318e2200";
    assert_eq!(bound.remove("session_id"), Some(json!(session)));
    let project = unmapped_root("zebrine-workspace");
    assert_eq!(bound.remove("project_root"), Some(json!(project)));
    assert_eq!(
        request,
        json!({
            "method": "kernel.commit",
            "intent": {
                "producer": "eidnara-host",
                "operation_key": "erase-152f6a9c141c81bd13e72f5a45f499bc31a540726539df070127840053e0deb0",
                "request_digest": "83c35abf913868ae57abe50ddf33d8b32d3316a6fee6507f94bb3186ebbca844",
                "actor": "operator",
                "cause": "workspace_erase_record",
            },
            "tokens": [],
            "operations": [{
                "op": "erase_decision",
                "object_id": "zebrine-key",
                "operator_id": "zebrine-op\u{e9}rator",
            }],
            "source_kind": "assistant",
            "deadline_ms": 25_000,
        })
    );
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}
