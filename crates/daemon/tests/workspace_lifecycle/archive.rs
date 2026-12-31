//! The archive of one workspace's memory and its end (`archive_project`, `docs/host-wire-protocol.md`, the section on
//! archiving a project's memory), by the operator's command and over a route: who is served what under it, what is
//! refused, and which commits the daemon makes.

use std::path::Path;

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::route_request;
use kernel::CommitIntent;
use portable_gateway::unmapped_root;
use rusqlite::Connection;
use serde_json::{Value, json};

use super::command::printed;
use super::files::{commit, send, start};
use super::scene::*;
use super::support::data_files::rows_holding;
use super::support::gateway_process::{
    GatewayProcess, bind, ended, erase_command, find, gateway_command, handle_of, put, read,
    show_command, text, workspace_command,
};
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, envelope, retire_decision, state_reason,
};
use super::workspaces::{answers, missing, parsed, rows};

const ARCHIVED: &str = "eidnara-host workspace: the workspace is archived; its memory is kept and its people are served as with memory off, but a mark of theirs is refused as well; `workspace restore` ends it\n";
const RESTORED: &str = "eidnara-host workspace: the workspace is open again; the memory that it holds is served as before the archive\n";
const OPEN: &str = "{\"state\":\"open\"}\n";
const SUBJECT: &str = "workspace-a";

/// Runs `workspace archive` or `workspace restore` as `operator`: its status and both of its streams.
fn act(root: &Path, act: &str, workspace: &str, operator: &str) -> (i32, String, String) {
    let args = ["--workspace", workspace, "--operator", operator];
    ended_under(root, workspace_command(root, act, &args))
}

pub fn archive(root: &Path, workspace: &str) {
    let (status, stdout, stderr) = act(root, "archive", workspace, OPERATOR);
    assert_eq!((status, stderr.as_str()), (0, ARCHIVED), "{stdout}");
    assert_eq!(printed(&stdout)["state"], "archived");
}

pub fn restore(root: &Path, workspace: &str) {
    let restored = act(root, "restore", workspace, OPERATOR);
    assert_eq!(restored, (0, OPEN.to_owned(), RESTORED.to_owned()));
}

/// The daemon's own commits of a state, oldest first: the state that the key names, the actor, and the time to the second
/// as SQLite prints it.
fn acts(root: &Path) -> Vec<[String; 3]> {
    let store = kernel(root);
    let sql = "SELECT substr(operation_key, 66), actor, strftime('%Y-%m-%dT%H:%M:%SZ', recorded_at / 1000, 'unixepoch')
               FROM commit_log WHERE producer = 'eidnara-daemon/kernel-archive' ORDER BY commit_seq";
    let mut statement = store.prepare(sql).unwrap();
    let rows = statement.query_map([], |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?]));
    let mut acts: Vec<[String; 3]> = rows.unwrap().map(Result::unwrap).collect();
    for [key, ..] in &mut acts {
        *key = key.split(':').nth(1).unwrap().to_owned();
    }
    acts
}

/// A daemon with two notes in each of two workspaces, and the marker behind which a seeding statement is taken.
async fn noted(root: &Path) -> super::support::direct_host::FixtureProcess {
    let daemon = start(root);
    std::fs::write(root.join("eidnara/portable-seeding.marker"), b"").expect("the marker");
    for (workspace, name) in [(SUBJECT, "ours"), ("workspace-b", "theirs")] {
        let project = unmapped_root(workspace);
        let notes = ["note", "other"].map(|note| {
            // Long enough for the scan of the files, which takes pieces of 40 bytes.
            let summary = format!("the shared words of {name} {note}, which no other note holds");
            let spec = spec(&format!("{name}-{note}"), 1, &summary, "");
            json!({"op": "insert_decision", "spec": spec})
        });
        let answer = send(&daemon, &project, commit(&project, "write", notes.into())).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    daemon
}

/// One reader: a gateway process with one binding.
struct Reader(GatewayProcess, String);

impl Reader {
    fn bound(root: &Path, workspace: &str) -> Self {
        let mut gateway = GatewayProcess::start(root, &[]);
        let handle = handle_of(&gateway.exchange(&bind("b-1", workspace)), "b-1");
        Self(gateway, handle)
    }

    /// The answer lines to a fixed list of Finds and Reads.
    fn look(&mut self) -> Vec<String> {
        let Self(gateway, handle) = self;
        [
            find("f-1", handle, "shared words"),
            find("f-2", handle, "other"),
            read("r-1", handle, "ours-note", 1),
            read("r-2", handle, "theirs-note", 1),
        ]
        .iter()
        .map(|request| {
            gateway.send(request.to_string().as_bytes());
            gateway.answer_line()
        })
        .collect()
    }
}

/// A reader bound ahead of the archive, one bound behind it and one bound behind a restart of the daemon are each
/// answered the bytes that a reader of a workspace that holds nothing is, and the last is served the records behind the
/// restore. A reader of another workspace is answered the same bytes meanwhile, and that workspace is written to. Rejects
/// a state that a Bind alone reads, one that stands in the daemon's memory alone, and one that the data root shares.
#[tokio::test]
async fn a_binding_made_before_the_archive_is_answered_the_same() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = noted(&root).await;
    let empty = Reader::bound(&root, "workspace-empty").look();
    let mut before = Reader::bound(&root, SUBJECT);
    let served = before.look();
    let mut other = Reader::bound(&root, "workspace-b");
    let theirs = other.look();
    assert!(theirs[0].contains("theirs-note"), "{theirs:?}");
    assert!(served[0].contains("ours-note"), "{served:?}");
    assert_ne!(served, empty);

    archive(&root, SUBJECT);
    assert_eq!(before.look(), empty, "bound ahead of the archive");
    assert_eq!(other.look(), theirs, "another workspace");
    assert_eq!(Reader::bound(&root, "workspace-b").look(), theirs);
    drop(other);
    assert_eq!(
        Reader::bound(&root, SUBJECT).look(),
        empty,
        "bound behind it"
    );
    drop(before);
    daemon.shutdown();
    let daemon = start(&root);
    // This request waits until the store is open.
    let project = unmapped_root("workspace-b");
    let retired = commit(&project, "retired", vec![retire_decision("theirs-other")]);
    let retired = send(&daemon, &project, retired).await;
    assert_eq!(retired["state"]["kind"], "available", "{retired}");
    let mut while_archived = Reader::bound(&root, SUBJECT);
    assert_eq!(while_archived.look(), empty, "bound behind a restart");

    restore(&root, SUBJECT);
    assert_eq!(while_archived.look(), served, "behind the restore");
    drop(while_archived);
    daemon.shutdown();
}

/// A binding of another workspace that reaches the archived one by an alias finds and reads nothing under that alias, as
/// under an alias of a workspace that holds nothing, while its own `memory` and the records that its host sends are
/// answered as before; behind the restore the alias serves what it did. The same holds for an alias of an existing
/// project, archived and restored with `--directory`. Rejects an archive that a `reach` does not meet, one that ends the
/// binding or its other sources, and one with `--directory` that takes the id's own workspace.
#[tokio::test]
async fn an_alias_of_an_archived_workspace_serves_nothing_and_the_rest_of_its_binding_stands() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = noted(&root).await;
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let [desk, bare] = ["desk", "bare"].map(|name| {
        let checkout = std::fs::canonicalize(scratch.path()).unwrap().join(name);
        std::fs::create_dir_all(checkout.join(".git")).unwrap();
        checkout
    });
    let summary = "the shared words of the desk";
    let note = json!({"op": "insert_decision", "spec": spec("desk-note", 1, summary, "")});
    let written = send(&daemon, &desk, commit(&desk, "write", vec![note])).await;
    assert_eq!(written["state"]["kind"], "available", "{written}");

    let bound = |team: &str, checkout: &Path| {
        let mut gateway = GatewayProcess::start(&root, &[]);
        let mut request = bind("b-1", "workspace-b");
        request["bind"]["versions"] = json!([2]);
        request["bind"]["sources"] = json!(["memory", "host_records", "team", "desk"]);
        request["bind"]["operations"] = json!(["find", "read", "reach"]);
        let handle = handle_of(&gateway.exchange(&request), "b-1");
        let sources = json!([
            {"source": "team", "workspace": team},
            {"source": "desk", "workspace": "desk", "directory": checkout, "existing_project": true},
        ]);
        let reach = json!({"reach": {"request_id": "h-1", "handle": handle, "sources": sources}});
        let reached = json!({"request_id": "h-1", "outcome": "reached"});
        assert_eq!(gateway.exchange(&reach), reached);
        (gateway, handle)
    };
    // The answer lines under each of the four sources: a Find, and a Read where the source takes one.
    let look = |(gateway, handle): &mut (GatewayProcess, String)| {
        let keys = [
            ("memory", Some("theirs-note")),
            ("host_records", None),
            ("team", Some("ours-note")),
            ("desk", Some("desk-note")),
        ];
        keys.map(|(source, key)| {
            let mut asked = find("f-1", handle, "shared words");
            asked["find"]["sources"] = json!([source]);
            if key.is_none() {
                let fields = ["the shared words of the host"];
                asked["find"]["candidates"] =
                    json!([{"source": source, "key": "h-1", "revision": 1, "fields": fields}]);
            }
            let mut requests = vec![asked];
            requests.extend(key.map(|key| {
                let mut asked = read("r-1", handle, key, 1);
                asked["read"]["source"] = json!(source);
                asked
            }));
            let answer = |request: Value| {
                gateway.send(request.to_string().as_bytes());
                gateway.answer_line()
            };
            requests.into_iter().map(answer).collect::<Vec<_>>()
        })
    };
    let mut empty = bound("workspace-empty", &bare);
    let [_, _, no_team, no_desk] = look(&mut empty);
    drop(empty);
    let mut reader = bound(SUBJECT, &desk);
    let first = look(&mut reader);
    let served = ["theirs-note", "h-1", "ours-note", "desk-note"];
    for (answers, key) in first.iter().zip(served) {
        assert!(answers[0].contains(key), "{answers:?}");
    }

    let on_desk = |name: &str| {
        let directory = desk.to_str().unwrap();
        let args = [
            "--workspace",
            SUBJECT,
            "--operator",
            OPERATOR,
            "--directory",
            directory,
        ];
        let (status, _, stderr) = ended(workspace_command(&root, name, &args));
        assert_eq!(status, 0, "{stderr}");
    };
    let [memory, host, team, desk_first] = first.clone();
    archive(&root, SUBJECT);
    let expected = [memory.clone(), host.clone(), no_team, desk_first];
    assert_eq!(look(&mut reader), expected, "the id's workspace");
    restore(&root, SUBJECT);
    assert_eq!(look(&mut reader), first, "behind its restore");
    // The id alone names a workspace of its own, and not the project that the harness works in.
    archive(&root, "desk");
    assert_eq!(look(&mut reader), first, "without --directory");
    restore(&root, "desk");
    on_desk("archive");
    assert_eq!(
        look(&mut reader),
        [memory, host, team, no_desk],
        "the project"
    );
    on_desk("restore");
    assert_eq!(look(&mut reader), first, "behind the project's restore");
    drop(reader);
    daemon.shutdown();
}

/// While the workspace is archived a seeding statement, a retirement, a mark and a write sent again are refused as on a
/// route whose memory is off, and the store holds what it held. An erase of one record is answered as on an open
/// workspace. Behind the restore the same statement is stored. Rejects a build in which a `cli` route writes into an
/// archived workspace as it does where a file turned memory off.
#[tokio::test]
async fn a_write_under_an_archive_is_refused_and_an_erase_passes() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = noted(&root).await;
    let seed_of = |statement: &str| ended(gateway_command(&root, &["--seed", statement]));
    let early = put(SUBJECT, "early", "the early words");
    assert_eq!(seed_of(&early).0, 0);
    archive(&root, SUBJECT);
    let stood = rows(&root);
    let statement = put(SUBJECT, "late", "the late words");
    let seed = || seed_of(&statement);
    let refused =
        "eidnara-host gateway: seeding rejected (invalid: admission_policy); nothing was written\n";
    let refused = (1, String::new(), refused.to_owned());
    assert_eq!(seed(), refused);
    assert_eq!(seed_of(&early), refused, "a statement sent again");
    let project = unmapped_root(SUBJECT);
    let mark = json!({"op": "disposition", "object_id": "ours-note", "event": "mark_stale"});
    for (key, operation) in [
        ("retire", retire_decision("ours-note")),
        ("mark", mark),
        ("write", insert("ours-note", "note")),
    ] {
        let answer = send(&daemon, &project, commit(&project, key, vec![operation])).await;
        let policy = json!({"state": {"kind": "invalid", "reason": "admission_policy"}});
        assert_eq!(answer, policy, "{key}");
    }
    assert_eq!(rows(&root), stood);

    let erase = |workspace: &str, key: &str| {
        let args = [
            "--workspace",
            workspace,
            "--key",
            key,
            "--operator",
            OPERATOR,
        ];
        ended_under(&root, erase_command(&root, &args))
    };
    let erased = erase(SUBJECT, "ours-other");
    assert_eq!((erased.0, printed(&erased.1)), (0, done()), "{erased:?}");
    assert_eq!(erased, erase("workspace-b", "theirs-other"));
    assert_eq!(payload(&root, "ours-other"), marker());

    restore(&root, SUBJECT);
    let stored = seed();
    assert_eq!((stored.0, stored.2.as_str()), (0, ""), "{stored:?}");
    let written = printed(&stored.1);
    let key = written["object_id"].as_str().expect("an object id");
    assert_eq!(
        payload(&root, key)["summary"],
        "the late words",
        "{written}"
    );
    let keys = [("ours-other", 1), ("ours-note", 1)];
    let looked = parsed(&answers(&root, SUBJECT, &[], &keys));
    assert!(missing(&looked[0]), "erased under the archive: {looked:?}");
    assert_eq!(looked[1]["outcome"], "content", "{looked:?}");
    daemon.shutdown();
}

/// A statement that names the operator under `under_archive` is staged: an open workspace refuses it, an archived one
/// stores it, and while the archive stands a binding finds nothing and reads each key as missing, behind the first
/// wording as behind its correction and behind a record's retirement. The restore then serves the corrected wording
/// under the record's key and nothing of the retired record, and a record staged for one person alone, the first write
/// of that person's scope, to her binding and to no other's. So the target of a hand-over from another data root is
/// served whole or not at all. Rejects a build that serves a staged workspace while it is written, as an open one is
/// served line by line, one that takes a staged statement where readers are served, and one that stages the
/// workspace's records and refuses a person's own.
#[tokio::test]
async fn a_statement_staged_under_an_archive_is_served_behind_the_restore_alone() {
    const TARGET: &str = "workspace-c";
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = noted(&root).await;
    let seed_of = |write: Value, own_of: Option<&str>| {
        let mut statement = json!({"workspace": TARGET, "write": write, "under_archive": OPERATOR});
        if let Some(author) = own_of {
            statement["author"] = json!(author);
            statement["own"] = json!(true);
        }
        ended(gateway_command(&root, &["--seed", &statement.to_string()]))
    };
    let stored = |write: Value, own_of: Option<&str>| {
        let (status, stdout, stderr) = seed_of(write, own_of);
        assert_eq!((status, stderr.as_str()), (0, ""), "{stdout}");
        let written = printed(&stdout);
        let key = written["object_id"].as_str().expect("an object id");
        json!({"object_id": key, "revision": written["revision"]})
    };
    // What a version 2 binding of `principal` reads under `key` at revision 1.
    let read_as = |principal: &str, key: &str| {
        let mut request = bind("b-1", TARGET);
        request["bind"]["versions"] = json!([2]);
        request["bind"]["principal"] = json!(principal);
        let mut gateway = GatewayProcess::start(&root, &[]);
        let handle = handle_of(&gateway.exchange(&request), "b-1");
        let answer = gateway.exchange(&read("r-1", &handle, key, 1));
        assert_eq!(gateway.finish().0, 0);
        answer
    };
    let first = json!({"put": {"name": "moved", "memory": text("the staged harbor opens at six")}});
    let refused =
        "eidnara-host gateway: seeding rejected (invalid: admission_policy); nothing was written\n";
    let open_rows = rows(&root);
    assert_eq!(
        seed_of(first.clone(), None),
        (1, String::new(), refused.to_owned()),
        "an open workspace takes no staged statement"
    );
    assert_eq!(rows(&root), open_rows);

    archive(&root, TARGET);
    let memory = text("the staged tide table is hers alone");
    let hers = stored(
        json!({"put": {"name": "hers", "memory": memory}}),
        Some("alice"),
    );
    let hers = hers["object_id"].as_str().expect("a key").to_owned();
    assert!(missing(&read_as("alice", &hers)), "under the archive");
    let moved = stored(first, None);
    let key = moved["object_id"].as_str().expect("a key").to_owned();
    let served = |revision: u64| {
        let keys = [(key.as_str(), revision)];
        parsed(&answers(&root, TARGET, &["staged"], &keys))
    };
    let nothing = |looked: &[Value]| {
        assert_eq!(looked[0]["results"], json!([]), "{looked:?}");
        assert!(missing(&looked[1]), "{looked:?}");
    };
    nothing(&served(1));
    let memory = text("the staged harbor opens at seven");
    let corrected = stored(
        json!({"correct": {"predecessor": moved, "memory": memory}}),
        None,
    );
    assert_eq!(corrected["revision"], 2);
    let memory = text("the staged ferry leaves at noon");
    let gone = stored(json!({"put": {"name": "gone", "memory": memory}}), None);
    nothing(&served(2));
    stored(json!({"retire": {"memory": gone.clone()}}), None);
    nothing(&served(2));

    restore(&root, TARGET);
    let looked = served(2);
    let results = looked[0]["results"].as_array().expect("results");
    assert_eq!(
        results.len(),
        1,
        "neither the retired record nor her own is a result: {looked:?}"
    );
    assert_eq!(
        (&results[0]["key"], &results[0]["revision"]),
        (&json!(key), &json!(2))
    );
    assert_eq!(looked[1]["outcome"], "content", "{looked:?}");
    assert_eq!(
        looked[1]["content"]["summary"],
        "the staged harbor opens at seven"
    );
    let gone_key = gone["object_id"].as_str().expect("a key");
    let retired = parsed(&answers(&root, TARGET, &[], &[(gone_key, 1)]));
    assert!(missing(&retired[0]), "{retired:?}");
    let read = read_as("alice", &hers);
    let served = (&read["content"]["summary"], &read["provenance"]["scope"]);
    let own = (
        &json!("the staged tide table is hers alone"),
        &json!("principal"),
    );
    assert_eq!(served, own, "{read}");
    assert!(missing(&read_as("bob", &hers)), "another person's binding");
    daemon.shutdown();
}

/// The first archive's time stands behind a second archive under another id, and a restore of an open workspace exits 0:
/// an act that changes nothing makes no commit of the daemon's own. Behind a restore the same id archives again. No act
/// changes a memory's row or adds a copy of its text. Rejects a build that answers a repeat from the request's receipt
/// alone, and one that writes the state again at each call.
#[tokio::test]
async fn archive_and_restore_sent_again_change_nothing() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = noted(&root).await;
    let texts = [
        "the shared words of ours note,",
        "the shared words of ours other,",
    ];
    let copies = || texts.map(|text| rows_holding(&kernel(&root), text));
    let (stood, decisions) = (copies(), rows(&root).remove("decisions"));
    let pieces = needles(&root, &["ours-note", "ours-other"]);
    // A checkpoint moves rows between the Kernel store's two files, whose rows `copies` counts.
    let elsewhere = || {
        let mut files = standing(&root, &pieces);
        files.retain(|(file, _)| ![KERNEL_STORE, KERNEL_LOG].contains(&file.as_str()));
        files
    };
    let held = elsewhere();
    assert!(stood.iter().all(|tables| !tables.is_empty()), "{stood:?}");

    let first = act(&root, "archive", SUBJECT, "operator-1");
    let [[state, actor, at]] = <[_; 1]>::try_from(acts(&root)).unwrap();
    assert_eq!([state.as_str(), actor.as_str()], ["archived", "operator-1"]);
    let line = format!("{{\"state\":\"archived\",\"at\":\"{at}\"}}\n");
    assert_eq!(first, (0, line, ARCHIVED.to_owned()));
    assert_eq!((copies(), elsewhere()), (stood.clone(), held.clone()));
    for operator in ["operator-2", "operator-1"] {
        assert_eq!(act(&root, "archive", SUBJECT, operator), first);
    }
    let restored = (0, OPEN.to_owned(), RESTORED.to_owned());
    assert_eq!(act(&root, "restore", "workspace-b", OPERATOR), restored);
    assert_eq!(acts(&root).len(), 1);
    for _ in 0..2 {
        assert_eq!(act(&root, "restore", SUBJECT, "operator-2"), restored);
    }
    assert_eq!(acts(&root).len(), 2);
    assert_eq!((copies(), elsewhere()), (stood.clone(), held.clone()));
    let again = act(&root, "archive", SUBJECT, "operator-1");
    assert_eq!((again.0, again.2.as_str()), (0, ARCHIVED));
    let states: Vec<String> = acts(&root)
        .iter()
        .map(|act| act[..2].join(" by "))
        .collect();
    let told = [
        "archived by operator-1",
        "open by operator-2",
        "archived by operator-1",
    ];
    assert_eq!(states, told);

    assert_eq!((copies(), elsewhere()), (stood, held));
    assert_eq!(rows(&root).remove("decisions"), decisions);
    daemon.shutdown();
}

/// An id under which nothing is stored is archived as one that holds memories is: the command prints the state and ends
/// with status 0, a `show` of the id then reads the archive over a count of zero, and the workspace that was meant stays
/// open. Rejects an archive that is stored only where a record of the workspace is, and one that prints it regardless.
#[tokio::test]
async fn an_id_under_which_nothing_is_stored_is_archived() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = noted(&root).await;
    let show = |workspace: &str| {
        let (status, stdout, stderr) = ended(show_command(&root, &["--workspace", workspace]));
        assert_eq!(status, 0, "{stderr}");
        let shown = printed(&stdout);
        [shown["memories"].clone(), shown["state"].clone()]
    };
    archive(&root, "workspace-mistyped");
    assert_eq!(show("workspace-mistyped"), [json!(0), json!("archived")]);
    assert_eq!(show(SUBJECT), [json!(2), json!("open")]);
    daemon.shutdown();
}

/// `workspace show` of an archived workspace prints its count, the operator's id as it was given and the first archive's
/// time, also behind a second archive under another id. `workspace delete-memory` answers for it as for an open one, and
/// the id stays archived behind it. Rejects a line that keeps the last caller's id, an archive that refuses the delete,
/// and a delete that ends the archive.
#[tokio::test]
async fn an_archived_workspace_is_shown_and_deleted() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = noted(&root).await;
    let texts = needles(&root, &["ours-other"]);
    let show = || ended_under(&root, show_command(&root, &["--workspace", SUBJECT]));
    let read = "eidnara-host workspace: read; nothing was written\n";
    let shown = |memories: usize, state: &str| {
        let line = format!("{{\"memories\":{memories},\"kept_for_one_person\":0,{state}}}\n");
        (0, line, read.to_owned())
    };
    assert_eq!(show(), shown(2, "\"state\":\"open\""));
    let operator = "op\u{e9}rator \"one\"";
    let archived = act(&root, "archive", SUBJECT, operator);
    let [[_, _, at]] = <[_; 1]>::try_from(acts(&root)).unwrap();
    let stands = format!(
        "\"state\":\"archived\",\"operator\":\"op\u{e9}rator \\\"one\\\"\",\"at\":\"{at}\""
    );
    assert_eq!(show(), shown(2, &stands));
    assert_eq!(act(&root, "archive", SUBJECT, "another"), archived);
    assert_eq!(show(), shown(2, &stands));
    let delete = |workspace: &str| act(&root, "delete-memory", workspace, OPERATOR);
    let deleted = delete(SUBJECT);
    assert_eq!((deleted.0, printed(&deleted.1)), (0, done()), "{deleted:?}");
    assert_gone(&root, &texts);
    assert_eq!(deleted, delete("workspace-b"));
    assert_eq!(show(), shown(0, &stands));
    assert_eq!(acts(&root).len(), 1);
    restore(&root, SUBJECT);
    assert_eq!(show(), shown(0, "\"state\":\"open\""));
    daemon.shutdown();
}

/// The producer of the daemon's own commits of a state.
const OWN: &str = "eidnara-daemon/kernel-archive";

/// Writes a commit into the daemon's open store, past the daemon.
fn log(daemon: &KernelDaemon, producer: &str, key: String) {
    let intent = CommitIntent {
        producer: producer.to_owned(),
        operation_key: key,
        request_digest: "0".repeat(64),
        actor: "operator-1".to_owned(),
        cause: "test".to_owned(),
    };
    let written = daemon.store().commit(intent, |_| Ok(String::new()));
    written.unwrap();
}

fn set(operator: &str, archived: bool) -> Value {
    json!({"op": "archive_project", "operator_id": operator, "archived": archived})
}

/// Each refusal of the request's shape writes nothing and is given ahead of the receipt. The answer to each call, a
/// replay among them, gives the state behind it, and a repeat under one key behind the opposite operation changes the
/// state again. One key and digest answer for one operation alone. Rejects a build that looks the receipt up first, and
/// one that acts on a fresh request alone.
#[tokio::test]
async fn an_archive_is_refused_ahead_of_the_receipt_and_acts_on_its_replay() {
    let daemon = KernelDaemon::start().await;
    daemon.commit("write", vec![insert("note", "note")]).await;
    let operator = daemon.bind_another(9, "cli").await;
    let ask = async |key: &str, operations: Vec<Value>| {
        let request = commit_request(daemon.project(), key, key, operations);
        daemon.call_on(operator, request).await
    };
    let first = ask("archive", vec![set("operator-1", true)]).await;
    let archive = &first["archive"];
    assert_eq!(archive["operator_id"], "operator-1", "{first}");
    let tip = daemon.tip();
    let recorded = |commit_seq: i64| daemon.store().commit_recorded_at(commit_seq).unwrap();
    assert!(recorded(tip).is_some());
    assert_eq!(archive["at_ms"].as_i64(), recorded(tip));
    let changed = format!("api_key={}", "Zx81".repeat(8));
    let long = "o".repeat(513);
    let invalid = json!({"state": {"kind": "invalid", "reason": "invalid_input"}});
    for operations in [
        vec![set("operator-1", true), set("operator-1", true)],
        vec![insert("late", "late"), set("operator-1", false)],
        vec![set("", true)],
        vec![set(" \t", true)],
        vec![set(&long, true)],
        vec![set(&changed, true)],
    ] {
        assert_eq!(
            ask("archive", operations.clone()).await,
            invalid,
            "{operations:?}"
        );
    }
    let mut preview = commit_request(daemon.project(), "p", "p", vec![set("operator-1", true)]);
    preview["preview"] = json!(true);
    assert_eq!(daemon.call_on(operator, preview).await, invalid);
    let reused = ask("archive", vec![set("operator-1", false)]).await;
    assert_eq!(state_reason(&reused), Some("operation_key_reused"));
    assert_eq!(daemon.tip(), tip);

    let restored = ask("restore", vec![set("operator-1", false)]).await;
    assert_eq!(restored["archive"], json!({"state": "open"}));
    let tip = daemon.tip();
    let again = ask("archive", vec![set("operator-1", true)]).await;
    assert_eq!(again["receipt"]["replayed"], true, "{again}");
    assert_eq!(again["archive"]["state"], "archived", "{again}");
    // The request replays, so the one new commit is the daemon's own.
    assert_eq!(daemon.tip(), tip + 1);
    assert_eq!(again["archive"]["at_ms"].as_i64(), recorded(tip + 1));
    let page = daemon.read("explicit_search", None, None).await;
    assert_eq!(page["rows"], json!([]), "{page}");
}

/// The whole answer to an archive or a restore that is applied, whose own commit stands at `commit_seq`.
fn applied(commit_seq: i64, archive: Value) -> Value {
    json!({
        "state": {"kind": "available"}, "known_as_of": commit_seq, "tokens": [], "merged": [],
        "receipt": {"commit_seq": commit_seq, "replayed": false}, "archive": archive,
    })
}

/// A project of which the store holds nothing is archived with no row but those of its two commits, so none of a scope,
/// and an archive under the key of a write whose text was erased since is applied. Rejects an archive that makes the
/// project's scope as a write does, and one that the erased write's key turns away.
#[tokio::test]
async fn an_archive_creates_no_scope_and_takes_the_key_of_an_erased_write() {
    let daemon = KernelDaemon::start().await;
    let ask = async |key: &str| {
        let tip = daemon.tip();
        let answer = daemon.commit(key, vec![set("operator-1", true)]).await;
        let archive = json!({"state": "archived", "operator_id": "operator-1", "at_ms": answer["archive"]["at_ms"]});
        assert!(answer["archive"]["at_ms"].is_i64(), "{answer}");
        assert_eq!(answer, applied(tip + 1, archive), "{key}");
    };
    let before = rows(daemon.data_home());
    ask("first").await;
    let mut behind = rows(daemon.data_home());
    behind.retain(|table, rows| before.get(table) != Some(rows));
    let grown: Vec<&str> = behind.keys().map(String::as_str).collect();
    assert_eq!(
        grown,
        ["commit_log", "operation_receipts", "sqlite_sequence"]
    );

    let operator = daemon.bind_another(9, "cli").await;
    let restore = commit_request(
        daemon.project(),
        "restore",
        "restore",
        vec![set("operator-1", false)],
    );
    let restored = daemon.call_on(operator, restore).await;
    assert_eq!(restored["archive"], json!({"state": "open"}));
    for (key, operation) in [("write", insert("note", "note")), ("erase", erase("note"))] {
        let written = daemon.commit(key, vec![operation]).await;
        assert_eq!(written["state"]["kind"], "available", "{written}");
    }
    ask("write").await;
}

/// While another connection holds the store of the captured messages, a restore answers `unavailable` at its deadline and
/// the project stays archived; the same request under the same key opens it once the store is free. Rejects a restore that
/// opens the project over messages it could not abandon, and one whose repeat answers from the receipt alone.
#[tokio::test]
async fn a_restore_over_a_held_message_store_leaves_the_archive_and_a_repeat_ends_it() {
    let daemon = KernelDaemon::start().await;
    let operator = daemon.bind_another(9, "cli").await;
    let project = daemon.project();
    let archive = commit_request(project, "archive", "archive", vec![set("operator-1", true)]);
    let archived = daemon.call_on(operator, archive).await;
    assert_eq!(archived["archive"]["state"], "archived", "{archived}");
    let mut restore = commit_request(
        project,
        "restore",
        "restore",
        vec![set("operator-1", false)],
    );
    // Long enough for the request's own commit on most hosts. Where it stands, the repeat replays its receipt.
    restore["deadline_ms"] = json!(3_000);
    let tip = daemon.tip();
    let writer = Connection::open(daemon.data_home().join(super::delete::MEMORY_STORE)).unwrap();
    writer.execute_batch("BEGIN IMMEDIATE").unwrap();
    let refused = daemon.call_on(operator, restore.clone()).await;
    assert_eq!(refused["state"]["kind"], "unavailable", "{refused}");
    let show = envelope("kernel.project.show", project, json!({}));
    let shown = daemon.call_on(operator, show).await;
    assert_eq!(shown["archive"], archived["archive"], "{shown}");
    let has_receipt = daemon.tip() > tip;
    writer.execute_batch("ROLLBACK").unwrap();
    restore["deadline_ms"] = json!(30_000);
    let restored = daemon.call_on(operator, restore).await;
    assert_eq!(restored["archive"], json!({"state": "open"}), "{restored}");
    if has_receipt {
        assert_eq!(restored["receipt"]["replayed"], true, "{restored}");
    }
}

/// A harness's route archives an open project and cannot end the archive, which a `cli` route does. Under the archive
/// that route answers the policy to a disposition's preview and to a write that was applied ahead of it, whose receipt
/// answers again behind the restore; a body of another shape is refused ahead of the policy. Rejects an archive that asks
/// for the harness `cli`, a restore that any route admits, and a policy that stands behind the receipt.
#[tokio::test]
async fn any_harness_archives_and_a_cli_route_alone_restores() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        ..StartOptions::default()
    })
    .await;
    let project = daemon.project();
    let write = commit_request(project, "write", "write", vec![insert("note", "note")]);
    let written = daemon.call(write.clone()).await;
    assert_eq!(written["receipt"]["replayed"], false, "{written}");
    let operator = daemon.bind_another(9, "cli").await;
    let archived = daemon
        .commit("archive", vec![set("operator-1", true)])
        .await;
    assert_eq!(archived["archive"]["state"], "archived", "{archived}");

    let tip = daemon.tip();
    let policy = json!({"state": {"kind": "invalid", "reason": "admission_policy"}});
    let restore = commit_request(
        project,
        "restore",
        "restore",
        vec![set("operator-1", false)],
    );
    assert_eq!(daemon.call(restore.clone()).await, policy);
    let mark = json!({"op": "disposition", "object_id": "note", "event": "mark_stale"});
    let mut preview = commit_request(project, "mark", "mark", vec![mark]);
    preview["preview"] = json!(true);
    for request in [&write, &preview] {
        assert_eq!(
            daemon.call_on(operator, request.clone()).await,
            policy,
            "{request}"
        );
    }
    for operations in [json!(7), json!(vec![insert("late", "late"); 257])] {
        let mut malformed = write.clone();
        malformed["operations"] = operations;
        let refused = daemon.outcome_on(operator, malformed).await;
        assert!(
            matches!(&refused, PreparedOutcome::Error { code, .. } if *code == "invalid_params"),
            "the body was answered"
        );
    }
    assert_eq!(daemon.tip(), tip);

    let restored = daemon.call_on(operator, restore).await;
    let open = applied(tip + 1, json!({"state": "open"}));
    assert_eq!(restored, open);
    let again = daemon.call_on(operator, write).await;
    assert_eq!(again["receipt"]["replayed"], true, "{again}");
    let previewed = daemon.call_on(operator, preview).await;
    assert_eq!(previewed["state"]["kind"], "available", "{previewed}");
}

/// An operation that names the root by another spelling than the resolved one is refused, as a delete is. Rejects a build
/// that archives whatever project the route was pinned to.
#[tokio::test]
async fn an_archive_names_the_root_that_its_route_is_pinned_to() {
    let daemon = KernelDaemon::start().await;
    let links = tempfile::tempdir().unwrap();
    let link = links.path().join("link");
    std::os::unix::fs::symlink(daemon.project(), &link).unwrap();
    let route = daemon.bind_root(9, &link).await;
    let tip = daemon.tip();
    let request = commit_request(&link, "archive", "archive", vec![set("operator-1", true)]);
    let refused = json!({"state": {"kind": "invalid", "reason": "project_mismatch"}});
    assert_eq!(daemon.call_on(route, request).await, refused);
    assert_eq!(daemon.tip(), tip);
}

/// A write that its route admitted ahead of the archive is refused inside its own commit. The archive is written past
/// the daemon here, so each route still reads as one of an open project. Such a key under another producer, and a key as
/// a caller's request makes one, say nothing of the state. Rejects a build that asks the route alone.
#[tokio::test]
async fn a_write_admitted_ahead_of_the_archive_is_refused_inside_its_commit() {
    let daemon = KernelDaemon::start().await;
    daemon.commit("write", vec![insert("note", "note")]).await;
    let digest = daemon.project_digest();
    log(
        &daemon,
        "another",
        format!("{digest}:archive_state:archived:0"),
    );
    log(
        &daemon,
        OWN,
        format!("{digest}:commit:archive_state:archived:0"),
    );
    log(&daemon, OWN, format!("{digest}:commit:archived:0"));
    let shown = async || {
        let ask = route_request("kernel.project.show", SESSION, daemon.project());
        daemon.call(ask).await["archive"]["state"].clone()
    };
    assert_eq!(shown().await, "open");
    let open = daemon.commit("open", vec![insert("open", "open")]).await;
    assert_eq!(open["state"]["kind"], "available", "{open}");
    log(&daemon, OWN, format!("{digest}:archive_state:archived:0"));
    log(&daemon, OWN, format!("{digest}:erase:open:0"));
    assert_eq!(shown().await, "archived");
    let tip = daemon.tip();
    let mark = json!({"op": "disposition", "object_id": "note", "event": "mark_stale"});
    let mut preview = commit_request(daemon.project(), "mark", "mark", vec![mark.clone()]);
    preview["preview"] = json!(true);
    let refused = daemon.call(preview).await;
    assert_eq!(
        state_reason(&refused),
        Some("admission_policy"),
        "a preview"
    );
    for (key, operation) in [
        ("late", insert("late", "late")),
        ("retire", retire_decision("note")),
        ("stale", mark),
    ] {
        let refused = daemon.commit(key, vec![operation]).await;
        assert_eq!(state_reason(&refused), Some("admission_policy"), "{key}");
    }
    assert_eq!(daemon.tip(), tip);
    let erased = daemon.commit("erase", vec![erase("note")]).await;
    assert_eq!(erased["state"]["kind"], "available", "{erased}");
    let tip = daemon.tip();
    // A harness's restore that was admitted ahead of the archive commits its request and ends nothing.
    let restored = daemon
        .commit("restore", vec![set("operator-1", false)])
        .await;
    assert_eq!(restored["archive"]["state"], "archived", "{restored}");
    assert_eq!(daemon.tip(), tip + 1);
    assert_eq!(shown().await, "archived");
}

/// A staged write that its route admitted while the archive stood is refused inside its own commit once the restore
/// stands. The restore is written past the daemon here, so each route still reads as one of an archived project, which
/// takes the staged write ahead of it. Rejects a build that asks the route alone, which would leave a line of a
/// hand-over in a workspace whose readers are served.
#[tokio::test]
async fn a_staged_write_admitted_ahead_of_the_restore_is_refused_inside_its_commit() {
    let daemon = KernelDaemon::start().await;
    let operator = daemon.bind_another(9, "cli").await;
    let archived = daemon
        .commit("archive", vec![set("operator-1", true)])
        .await;
    assert_eq!(archived["archive"]["state"], "archived", "{archived}");
    let staged = |key: &str| {
        let mut request = commit_request(daemon.project(), key, key, vec![insert(key, key)]);
        request["under_archive"] = json!("operator-1");
        request
    };
    let taken = daemon.call_on(operator, staged("early")).await;
    assert_eq!(taken["state"]["kind"], "available", "{taken}");
    let digest = daemon.project_digest();
    log(&daemon, OWN, format!("{digest}:archive_state:open:0"));
    let tip = daemon.tip();
    let refused = daemon.call_on(operator, staged("late")).await;
    assert_eq!(
        state_reason(&refused),
        Some("admission_policy"),
        "{refused}"
    );
    assert_eq!(daemon.tip(), tip);
}

/// A message's plan that was frozen ahead of the archive is published by the work that began then, whose binding still
/// reads as open: the publication is refused inside its commit, and the plan waits. The same plan of an open project is
/// published. Rejects a build that holds back `kernel.commit` alone.
#[tokio::test]
async fn a_plan_frozen_ahead_of_the_archive_publishes_no_memory_under_it() {
    for archived in [false, true] {
        let daemon = KernelDaemon::start_with(StartOptions {
            harness: "pi".to_owned(),
            ..StartOptions::default()
        })
        .await;
        let quote = "Use port 4321zq for staging.";
        let request = |method: &str, member: &str, value: Value| json!({"method": method, "session_id": SESSION, member: value});
        let message = json!([{"id": "m-1", "role": "user", "text": quote}]);
        let typed = request("memory.capture", "messages", message);
        let queued = daemon.call(typed).await;
        let digest = daemon.project_digest();
        let queue = daemon.memory_store().unwrap();
        let row = queue.capture_row_for_test(&digest, queued["jobs"][0].as_str().unwrap());
        let memory = json!({"category": "CONFIG_VALUES", "content": format!("User stated: {quote}"),
            "quote": quote, "speaker": "user"});
        let plan =
            json!({"version": 3, "model": "custom/model", "existing": [], "memories": [memory]});
        let frozen = queue.prepare_memory_capture(row, &plan.to_string());
        assert!(frozen.unwrap().is_some());

        if archived {
            log(&daemon, OWN, format!("{digest}:archive_state:archived:0"));
        }
        let next = request("memory.capture.next", "model", json!("custom/model"));
        daemon.call(next).await;
        let status = json!({"method": "memory.capture.status", "session_id": SESSION});
        let status = daemon.call(status).await;
        let left = [&status["prepared"], &status["completed"]];
        let expected = if archived { [1, 0] } else { [0, 1] };
        assert_eq!(left, expected.map(Value::from).each_ref(), "{archived}");
        let rows = rows_holding(&kernel(daemon.data_home()), "4321zq");
        assert_eq!(rows.is_empty(), archived, "{rows:?}");
    }
}

/// The daemon's own commit can stand where its acknowledgement cannot be recorded. The call then answers a failure of the
/// store, and the routes meet the archive all the same. Rejects a build that leaves them open until the command runs again.
#[tokio::test]
async fn an_archive_that_stands_behind_a_failure_reaches_the_routes() {
    let daemon = KernelDaemon::start().await;
    daemon.commit("write", vec![insert("note", "note")]).await;
    let operator = daemon.bind_another(9, "cli").await;
    let ask = async |key: &str, archived: bool| {
        let operations = vec![set("operator-1", archived)];
        let request = commit_request(daemon.project(), key, key, operations);
        daemon.call_on(operator, request).await
    };
    for (key, archived) in [("archive", true), ("restore", false)] {
        assert_eq!(ask(key, archived).await["state"]["kind"], "available");
    }
    let read = async || {
        let answer = daemon.read("explicit_search", None, None).await;
        answer["rows"].as_array().map(Vec::len)
    };
    assert_eq!(read().await, Some(1));
    // The request replays, so the daemon's own commit is the first one that meets the failure.
    daemon.store().fail_commit_record_writes_for_test(true);
    let failed = ask("archive", true).await;
    assert_eq!(failed["state"]["kind"], "unavailable", "{failed}");
    assert_eq!(read().await, Some(0));
    daemon.store().fail_commit_record_writes_for_test(false);
}

/// The lines of each act where no daemon answers, for a directory below a checkout's root and for a path that leads to
/// another directory than a Bind takes, each in the act's own words. Rejects a line that tells of a delete, and one that
/// says of a restore what an archive does.
#[tokio::test]
async fn a_refused_archive_and_a_refused_restore_say_what_they_would_have_done() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let above = std::fs::canonicalize(scratch.path()).unwrap();
    let (below, turned) = (above.join("api"), above.join("plain/link/.."));
    for directory in [".git", "api", "plain"] {
        std::fs::create_dir_all(above.join(directory)).unwrap();
    }
    std::fs::create_dir(above.join("plain/.git")).unwrap();
    std::os::unix::fs::symlink(&below, above.join("plain/link")).unwrap();
    let refused = |act: &str, directory: Option<&Path>, line: String| {
        let mut args = vec!["--workspace", "zebrine", "--operator", OPERATOR];
        if act == "export" {
            args.extend(["--to", "/nowhere/zebrine"]);
        }
        args.extend(
            directory
                .iter()
                .flat_map(|path| ["--directory", path.to_str().unwrap()]),
        );
        let line = format!("eidnara-host workspace: {act} {line}; nothing was written\n");
        let ended = ended_under(&root, workspace_command(&root, act, &args));
        assert_eq!(ended, (1, String::new(), line));
    };
    for act in ["archive", "restore", "export"] {
        refused(act, None, "refused with daemon_unreachable".to_owned());
    }
    let daemon = start(&root);
    let (from, to, below) = (turned.display(), above.join("plain"), below.as_path());
    let (given, above, to) = (below.display(), above.display(), to.display());
    for (act, takes, whose) in [
        (
            "archive",
            format!("take all memory of {above} out of use"),
            "take out of use",
        ),
        (
            "restore",
            format!("bring back all memory of {above}"),
            "bring back",
        ),
        (
            "export",
            format!("write all memory of {above} to a file"),
            "write to a file",
        ),
    ] {
        let line = format!(
            "refused: {given} is inside {above}, and the {act} would {takes}; give that folder if you mean it"
        );
        refused(act, Some(below), line);
        let line = format!(
            "refused: {from} does not lead to {to}, whose memory the {act} would {whose}; give the folder by its own path, without a link or .."
        );
        refused(act, Some(&turned), line);
    }
    daemon.shutdown();
}
