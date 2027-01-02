//! The operator's command `eidnara-host workspace show` and the routed read behind it (`kernel.project.show`,
//! `docs/host-wire-protocol.md`, Section 7.19): what of a workspace they count, and that they write nothing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{read_request, route_request, sha256_hex};
use portable_gateway::unmapped_root;
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};

use super::command::Scripted;
use super::delete::{MEMORY_STORE, bind_as, capture, put};
use super::files::{commit, send_as, start};
use super::route::write;
use super::scene::*;
use super::support::data_files::listing;
use super::support::direct_host::FixtureProcess;
use super::support::gateway_process::{ended, private_dir, show_command, workspace_command};
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, retire_decision, state_kind,
};
use super::workspaces::{rows, rows_of};

pub const READ: &str = "eidnara-host workspace: read; nothing was written; a memory kept for one person is counted only where --principal names that person, and a delete takes it all the same\n";
const NOTHING: &str = "{\"memories\":0,\"kept_for_one_person\":0,\"state\":\"open\"}\n";
const METHOD: &str = "kernel.project.show";

/// The routed method's whole answer with the two numbers, for a project that is open.
fn numbers(memories: u64, kept_for_one_principal: u64) -> Value {
    json!({
        "state": {"kind": "available"}, "memories": memories,
        "kept_for_one_principal": kept_for_one_principal, "archive": {"state": "open"},
    })
}

/// Damages the one scope of the store under `root`, so that its terms name a second project.
fn name_a_second_project(root: &Path) {
    let damage = "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
                  SELECT scope_id,1,'project','exact','another' FROM scope_term";
    let raw = Connection::open(root.join(KERNEL_STORE)).unwrap();
    assert_eq!(raw.execute(damage, []), Ok(1));
}

/// Runs the command: its status, its standard output and its standard error, less the root.
fn show_in(root: &Path, args: &[&str]) -> (i32, String, String) {
    ended_under(root, show_command(root, args))
}

fn shown(line: &str) -> (i32, String, String) {
    (0, line.to_owned(), READ.to_owned())
}

fn refused(word: &str) -> (i32, String, String) {
    let line = format!("eidnara-host workspace: show refused with {word}; nothing was written\n");
    (1, String::new(), line)
}

/// Writes the records `ids`, which `principal` alone reads.
pub async fn put_for(daemon: &FixtureProcess, project: &Path, principal: &str, ids: &[String]) {
    let operations = ids.iter().map(|id| {
        let mut own = insert(id, id);
        own["spec"]["principal_only"] = json!(true);
        own
    });
    let request = commit(project, principal, operations.collect());
    let answer = send_as(daemon, project, Some(principal), request).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
}

/// 32 memories of the workspace, one of them corrected and one rejected, and 8 that two persons keep: a person's are in
/// the two numbers where the command names the person, and the line of a run that names nobody, or somebody for whom
/// nothing is kept, is that of a workspace without them. Beside them stand
/// one person's retired memory, a row of another domain that she keeps and one that the workspace has, and another
/// workspace's memory. Both streams are compared whole, so neither holds a text, a key or a name.
///
/// Rejects a count through a Find, which returns 32 results at most and no rejected one; a count of every principal's
/// records on a route that names nobody, which reads 40 and 8 in each run; one that counts the workspace's own once for
/// each person, and one that counts a person twice who is named twice; a count of every domain, of every
/// revision or of every workspace; a line that lists names; and a person whose name is an option's and cannot be given.
#[tokio::test]
async fn show_counts_a_workspace_and_its_own_records_and_prints_no_name() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start(&root);
    let project = unmapped_root("workspace-a");
    let ids = |of: &str, count: usize| -> Vec<String> {
        (0..count).map(|at| format!("{of}{at}")).collect()
    };
    let written = |ids: Vec<String>| ids.iter().map(|id| insert(id, id)).collect::<Vec<_>>();
    put(&daemon, &project, "shared", written(ids("shared", 32))).await;
    put_for(&daemon, &project, "alice", &ids("hers", 6)).await;
    put_for(&daemon, &project, "boris", &ids("his", 3)).await;
    put_for(&daemon, &project, "--key", &ids("its", 1)).await;
    let corrected = supersede("shared0", "corrected", 2, &prose("corrected", 12));
    put(&daemon, &project, "correct", vec![corrected]).await;
    let reject = json!({"op": "disposition", "object_id": "shared1", "event": "explicit_reject"});
    put(&daemon, &project, "reject", vec![reject]).await;
    let mut other = written(ids("other", 2));
    for row in &mut other {
        row["spec"]["domain_id"] = json!("a-callers-own");
    }
    other[0]["spec"]["principal_only"] = json!(true);
    other.push(retire_decision("hers5"));
    let request = commit(&project, "other", other);
    let answer = send_as(&daemon, &project, Some("alice"), request).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    let elsewhere = unmapped_root("workspace-b");
    put(&daemon, &elsewhere, "theirs", written(ids("theirs", 1))).await;
    let latest = "SELECT disposition FROM admission_decisions WHERE subject_object_id='shared1'
                  ORDER BY commit_seq DESC LIMIT 1";
    let latest: String = (kernel(&root).query_row(latest, [], |row| row.get(0))).unwrap();
    assert_eq!(latest, "rejected");

    for (persons, memories, kept) in [
        (&[][..], 32, 0),
        (&["Alice"], 32, 0),
        (&["alice"], 37, 5),
        (&["alice", "alice"], 37, 5),
        (&["boris", "alice", "eidnara-host"], 40, 8),
    ] {
        let named = persons.iter().flat_map(|name| ["--principal", name]);
        let args: Vec<&str> = ["--workspace", "workspace-a"]
            .into_iter()
            .chain(named)
            .collect();
        let line = format!(
            "{{\"memories\":{memories},\"kept_for_one_person\":{kept},\"state\":\"open\"}}\n"
        );
        assert_eq!(show_in(&root, &args), shown(&line), "{persons:?}");
    }
    let args = [
        "--principal=alice",
        "--workspace",
        "workspace-a",
        "--principal=--key",
    ];
    let line = "{\"memories\":38,\"kept_for_one_person\":6,\"state\":\"open\"}\n";
    assert_eq!(show_in(&root, &args), shown(line));
    daemon.shutdown();
}

/// An id under which nothing was ever written, and a right id asked of the daemon of another data root, read zeros in
/// equal bytes with status 0. Where no daemon answers, or one that cannot count, there is no line: here the workspace's
/// one scope is damaged and names a second project.
///
/// Rejects an error for an unknown id, which would tell a written id from an unwritten one by the status, and zeros
/// that stand for a daemon that was not reached or gave no number.
#[tokio::test]
async fn an_id_never_written_and_the_wrong_data_root_read_zeros() {
    let states = [(); 2].map(|()| tempfile::tempdir().expect("a state root"));
    let [root, wrong] = (states.each_ref())
        .map(|state| std::fs::canonicalize(state.path()).expect("the root resolves"));
    let (daemon, other) = (start(&root), start(&wrong));
    let project = unmapped_root("workspace-a");
    put(&daemon, &project, "note", vec![insert("note", "note")]).await;
    let right = ["--workspace", "workspace-a"];
    let one = "{\"memories\":1,\"kept_for_one_person\":0,\"state\":\"open\"}\n";
    assert_eq!(show_in(&root, &right), shown(one));
    let never = ["--workspace", "workspace-never"];
    assert_eq!(show_in(&root, &never), shown(NOTHING));
    // A read waits until the store of the daemon that was sent nothing yet is open.
    let read = read_request(&project, "operator", "explicit_search", None);
    send_as(&other, &project, None, read).await;
    assert_eq!(show_in(&wrong, &right), shown(NOTHING));
    other.shutdown();
    assert_eq!(show_in(&wrong, &right), refused("daemon_unreachable"));
    name_a_second_project(&root);
    assert_eq!(show_in(&root, &right), refused("store_unsupported"));
    daemon.shutdown();
}

/// The rows of every table of the Kernel store and of the Memory Store, and the name of every file and directory under
/// the data root.
pub fn stored(root: &Path) -> ([BTreeMap<String, Vec<String>>; 2], Vec<PathBuf>) {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY;
    let memory = Connection::open_with_flags(root.join(MEMORY_STORE), flags);
    let rows = [
        rows(root),
        rows_of(&memory.expect("the Memory Store opens")),
    ];
    let names = listing(root).expect("the entries stand while they are listed");
    (rows, names.into_keys().collect())
}

/// Each row of both stores stands byte for byte behind two runs of the command, for a workspace that holds memories and
/// for an id never written, and behind a run whose line cannot be printed, which says so and ends with status 1; and the
/// data root holds the files and directories that it held, by their names. A write behind them changes the Kernel's rows
/// that the same comparison reads, and the daemon's end takes a file that the same listing names.
///
/// Rejects a read that commits, that creates a scope for the id it is asked of, or that stores what it answered, in a
/// row or in a file of its own, and a status 0 beside no line.
#[tokio::test]
async fn show_writes_nothing() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let daemon = start(&root);
    let project = unmapped_root("workspace-a");
    put(&daemon, &project, "note", vec![insert("note", "note")]).await;
    put_for(&daemon, &project, "alice", &["hers".to_owned()]).await;
    let before = stored(&root);
    let two = "{\"memories\":2,\"kept_for_one_person\":1,\"state\":\"open\"}\n";
    for _ in 0..2 {
        let hers = ["--workspace", "workspace-a", "--principal", "alice"];
        assert_eq!(show_in(&root, &hers), shown(two));
        let never = show_in(&root, &["--workspace", "workspace-never"]);
        assert_eq!(never, shown(NOTHING));
    }
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let mut unread = show_command(&root, &["--workspace", "workspace-a"]);
    let output = unread.stdout(writer).output().unwrap();
    let stderr = without_root(&root, &String::from_utf8(output.stderr).unwrap());
    let ended = (output.status.code().unwrap(), String::new(), stderr);
    assert_eq!(ended, refused("line_not_printed"));
    assert_eq!(stored(&root), before);
    put(&daemon, &project, "later", vec![insert("later", "later")]).await;
    assert_ne!(stored(&root).0[0], before.0[0]);
    daemon.shutdown();
    assert_ne!(stored(&root).1, before.1);
}

/// A checkout and a directory below its root.
fn checkout_in(scratch: &Path) -> [PathBuf; 2] {
    let checkout = std::fs::canonicalize(scratch).unwrap().join("checkout");
    let below = checkout.join("deep/below");
    for directory in [&below, &checkout.join(".git"), &checkout.join(".eidnara")] {
        std::fs::create_dir_all(directory).unwrap();
    }
    [checkout, below]
}

/// The name under which `eidnara projects` lists the project at `root` while the store keeps no path for it, as
/// `printf %s '<root>' | sha256sum` gives its digest.
fn listed_name(root: &Path) -> String {
    format!("project:{}", sha256_hex(root.to_str().unwrap().as_bytes()))
}

/// With `--directory` the directory alone names the project, as a Bind resolves it: one below a checkout's root is
/// counted and printed as that root, whatever the workspace's id, with the name that the list of projects gives that
/// root. One that does not resolve is refused.
///
/// Rejects the refusal that a delete gives such a directory, a line that repeats the argument in the root's place, a
/// count of the workspace that `--workspace` names, a line for a directory that is not there, and a name made from the
/// directory given or from the workspace's id.
#[tokio::test]
async fn show_with_a_directory_prints_the_resolved_root() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let [checkout, below] = checkout_in(scratch.path());
    let daemon = start(&root);
    let written = ["one", "two"].map(|id| insert(id, id));
    put(&daemon, &checkout, "notes", written.to_vec()).await;
    let unmapped = unmapped_root("any id");
    put(&daemon, &unmapped, "note", vec![insert("note", "note")]).await;
    let named = |directory: &Path| {
        let directory = directory.to_str().unwrap();
        show_in(&root, &["--workspace", "any id", "--directory", directory])
    };
    let line = format!(
        "{{\"memories\":2,\"kept_for_one_person\":0,\"state\":\"open\",\"root\":{},\"project\":{}}}\n",
        json!(checkout),
        json!(listed_name(&checkout))
    );
    assert_eq!(named(&below), shown(&line));
    assert_eq!(named(&checkout), shown(&line));
    let absent = named(&checkout.join("absent"));
    assert_eq!(absent, refused("directory_unresolved"));
    daemon.shutdown();
}

/// A project whose own file turns memory off reads its count, where a read behind the memory switch answers no row.
///
/// Rejects a read bound behind that switch, which would answer as for a project with no memory.
#[tokio::test]
async fn show_counts_where_memory_is_off() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let [checkout, _] = checkout_in(scratch.path());
    let off = json!({"memory": {"enabled": false}}).to_string();
    std::fs::write(checkout.join(".eidnara/eidnara.jsonc"), off).unwrap();
    let daemon = start(&root);
    put(&daemon, &checkout, "note", vec![insert("note", "note")]).await;
    let read = read_request(&checkout, "operator", "explicit_search", None);
    let read = send_as(&daemon, &checkout, None, read).await;
    assert_eq!((&read["rows"], &read["tip"]), (&json!([]), &json!(0)));
    let directory = checkout.to_str().unwrap();
    let args = ["--workspace", "any id", "--directory", directory];
    let line = format!(
        "{{\"memories\":1,\"kept_for_one_person\":0,\"state\":\"open\",\"root\":{},\"project\":{}}}\n",
        json!(checkout),
        json!(listed_name(&checkout))
    );
    assert_eq!(show_in(&root, &args), shown(&line));
    daemon.shutdown();
}

/// The routed method's answer is the two numbers and the state: a record that is kept for one person is in both on the
/// route that names the person and in neither on one that names nobody or a person who keeps none, which is told an
/// archive too. A body with a further member is refused.
///
/// Rejects a count of every principal's records on any route, one of the project's own alone on the person's, an answer
/// that names an object or a principal, and a member that is dropped in silence.
#[tokio::test]
async fn the_routed_read_answers_two_numbers_and_takes_no_member() {
    let daemon = KernelDaemon::start().await;
    let project = daemon.project();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let mut hers = insert("hers", "hers");
    hers["spec"]["principal_only"] = json!(true);
    let alice = bind_as(&daemon, 8, project, "test", SESSION, Some("alice")).await;
    let boris = bind_as(&daemon, 9, project, "test", SESSION, Some("boris")).await;
    let request = commit_request(project, "hers", "hers", vec![hers]);
    let answer = daemon.call_on(alice, request).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");

    let ask = route_request(METHOD, SESSION, project);
    assert_eq!(daemon.call(ask.clone()).await, numbers(1, 0));
    assert_eq!(daemon.call_on(alice, ask.clone()).await, numbers(2, 1));
    assert_eq!(daemon.call_on(boris, ask.clone()).await, numbers(1, 0));
    let archive = json!({"op": "archive_project", "operator_id": OPERATOR, "archived": true});
    let archived = write(&daemon, "archive", vec![archive]).await;
    let at_ms = &archived["archive"]["at_ms"];
    let mut whole = numbers(1, 0);
    whole["archive"] = json!({"state": "archived", "operator_id": OPERATOR, "at_ms": at_ms});
    assert!(at_ms.is_i64(), "{archived}");
    assert_eq!(daemon.call_on(boris, ask.clone()).await, whole);
    let mut further = ask;
    further["ids"] = json!([]);
    let refused = daemon.outcome(further).await;
    assert!(
        matches!(&refused, PreparedOutcome::Error { code, .. } if *code == "invalid_params"),
        "the member was taken"
    );
}

/// An answer without the numbers is its state alone: another project's root is refused ahead of the body, whose further
/// member no answer names, and a scope that names a second project leaves the count unread. An unready Kernel is asked in
/// `kernel_routes.rs`.
///
/// Rejects a body read ahead of the route's state, and zeros or a partial count beside a state that is not `available`.
#[tokio::test]
async fn a_routed_read_without_the_numbers_answers_its_state_alone() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let elsewhere = tempfile::tempdir().unwrap();
    let mut further = route_request(METHOD, SESSION, elsewhere.path());
    further["ids"] = json!([]);
    let mismatch = json!({"kind": "invalid", "reason": "project_mismatch"});
    assert_eq!(daemon.call(further).await, json!({"state": mismatch}));

    name_a_second_project(daemon.data_home());
    let damaged = json!({"kind": "unavailable", "reason": "store_unsupported"});
    let ask = route_request(METHOD, SESSION, daemon.project());
    assert_eq!(daemon.call(ask).await, json!({"state": damaged}));
}

/// The routed method's answer to a count that names another root than the one its route is pinned to.
fn mismatch() -> Value {
    json!({"state": {"kind": "invalid", "reason": "project_mismatch"}})
}

/// A route is pinned to the project that its root resolved to at the bind, and a count names that root byte for byte.
/// One that names the link through which its route was opened is refused, behind its body, and still once a directory
/// stands in the link's place; so is one under a spelling of the pinned root that its route was opened with, with `/.`
/// or with `/` at its end. The command prints the root that its request names beside the numbers. A count that names
/// the pinned root is answered.
///
/// Rejects the numbers of the pinned project under the name of a root that is not its own, and a check against the
/// spelling that the route was opened with, by the path's components, by where the name leads at the request, or
/// behind the slashes at the name's end.
#[tokio::test]
async fn a_count_names_the_root_that_its_route_is_pinned_to() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let links = tempfile::tempdir().unwrap();
    let link = links.path().join("link");
    std::os::unix::fs::symlink(daemon.project(), &link).unwrap();
    let dotted = daemon.project().join(".");
    let slashed = daemon.project().join("");
    let linked = daemon.bind_root(9, &link).await;
    let spelled = daemon.bind_root(10, &dotted).await;
    let ended = daemon.bind_root(11, &slashed).await;
    let mismatch = mismatch();
    let named = route_request(METHOD, SESSION, &link);
    assert_eq!(daemon.call_on(linked, named.clone()).await, mismatch);
    let mut further = named.clone();
    further["ids"] = json!([]);
    let refused = daemon.outcome_on(linked, further).await;
    assert!(
        matches!(&refused, PreparedOutcome::Error { code, .. } if *code == "invalid_params"),
        "the member was taken"
    );
    std::fs::remove_file(&link).unwrap();
    std::fs::create_dir(&link).unwrap();
    assert_eq!(daemon.call_on(linked, named).await, mismatch);
    for (route, spelling) in [(spelled, &dotted), (ended, &slashed)] {
        let spelling = route_request(METHOD, SESSION, spelling);
        assert_eq!(daemon.call_on(route, spelling).await, mismatch);
    }
    let pinned = route_request(METHOD, SESSION, daemon.project());
    for route in [linked, spelled, ended] {
        assert_eq!(daemon.call_on(route, pinned.clone()).await, numbers(1, 0));
    }
}

/// A route opened through a link to a directory whose name is not UTF-8 is pinned to a root that no JSON string names.
/// A count under the link's name and one under the lossy string of the directory's path each answer the state alone.
///
/// Rejects a check that is skipped where the pinned root has no UTF-8 form.
#[tokio::test]
async fn a_count_of_a_root_that_no_string_names_answers_its_state_alone() {
    use std::os::unix::ffi::OsStrExt;
    let daemon = KernelDaemon::start().await;
    let roots = tempfile::tempdir().unwrap();
    let roots = std::fs::canonicalize(roots.path()).unwrap();
    let unnamed = roots.join(std::ffi::OsStr::from_bytes(b"caf\xe9"));
    let link = roots.join("link");
    std::fs::create_dir(&unnamed).unwrap();
    std::os::unix::fs::symlink(&unnamed, &link).unwrap();
    let route = daemon.bind_root(9, &link).await;
    let lossy = unnamed.to_string_lossy().into_owned();
    for name in [link.as_path(), Path::new(&lossy)] {
        let named = route_request(METHOD, SESSION, name);
        assert_eq!(daemon.call_on(route, named).await, mismatch());
    }
}

/// A route keeps the root that its bind resolved, also once that path leads elsewhere. The directory of a project with
/// one memory is renamed, and a link to the directory of a project with two stands in its place. On the first route the
/// old path still answers one, and the other directory's path answers the state alone; on the other project's route
/// its own path answers two.
///
/// Rejects a check that resolves the pinned root again at the request.
#[tokio::test]
async fn a_count_holds_the_root_that_its_bind_resolved() {
    let daemon = KernelDaemon::start().await;
    let roots = tempfile::tempdir().unwrap();
    let roots = std::fs::canonicalize(roots.path()).unwrap();
    let [bound, moved, other] = ["bound", "moved", "other"].map(|name| roots.join(name));
    let written = async |channel: u16, root: &Path, ids: &[&str]| {
        std::fs::create_dir(root).unwrap();
        let route = daemon.bind_root(channel, root).await;
        let operations = ids.iter().map(|id| insert(id, id)).collect();
        let request = commit_request(root, ids[0], ids[0], operations);
        let answer = daemon.call_on(route, request).await;
        assert_eq!(state_kind(&answer), "available", "{answer}");
        route
    };
    let first = written(9, &bound, &["one"]).await;
    let second = written(10, &other, &["two", "three"]).await;
    std::fs::rename(&bound, &moved).unwrap();
    std::os::unix::fs::symlink(&other, &bound).unwrap();
    let ask = |root: &Path| route_request(METHOD, SESSION, root);
    assert_eq!(daemon.call_on(first, ask(&bound)).await, numbers(1, 0));
    assert_eq!(daemon.call_on(first, ask(&other)).await, mismatch());
    assert_eq!(daemon.call_on(second, ask(&other)).await, numbers(2, 0));
}

/// Of two live memories one counts behind the erase of the other, and none behind the delete of the project.
///
/// Rejects a count of rows whose text an operator replaced, which stay in the store.
#[tokio::test]
async fn an_erased_and_a_deleted_memory_do_not_count() {
    let daemon = KernelDaemon::start().await;
    let ask = route_request(METHOD, SESSION, daemon.project());
    let both = vec![insert("one", "one"), insert("two", "two")];
    write(&daemon, "both", both).await;
    assert_eq!(daemon.call(ask.clone()).await, numbers(2, 0));
    write(&daemon, "erase", vec![erase("one")]).await;
    assert_eq!(daemon.call(ask.clone()).await, numbers(1, 0));
    let delete = json!({"op": "erase_project", "operator_id": OPERATOR});
    write(&daemon, "delete", vec![delete]).await;
    assert_eq!(daemon.call(ask).await, numbers(0, 0));
}

/// A message that waits to become a record stands behind the read as it stood, with its text; the capture ahead of the
/// read shows that the comparison sees a write of the Memory Store.
///
/// Rejects a read that abandons the project's waiting messages, as the delete on the same route does.
#[tokio::test]
async fn the_routed_read_leaves_a_waiting_message() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        ..StartOptions::default()
    });
    let daemon = daemon.await;
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let bare = stored(daemon.data_home());
    let text = "Use port 4321 for staging.";
    capture(&daemon, "m-1", text).await;
    let waiting = stored(daemon.data_home());
    assert_ne!(waiting.0[1], bare.0[1]);
    let jobs = &waiting.0[1]["memory_capture_jobs"];
    assert!(jobs.iter().any(|job| job.contains(text)), "{jobs:?}");
    let ask = route_request(METHOD, SESSION, daemon.project());
    assert_eq!(daemon.call(ask).await, numbers(1, 0));
    assert_eq!(stored(daemon.data_home()), waiting);
}

/// The command against a host that answers as told. A host that names another wire than the command's is asked for no
/// route and refused as another build. An answer without the two numbers, one that names another state
/// beside them, an error and a free-form reason each end with status 1, their word and no line; so does a run with no
/// data root. The run that is answered prints the two numbers. Each run sends one request, which has no member but the
/// envelope's.
///
/// Rejects a missing number read as 0, a number taken beside a refusal, a daemon's free text on the operator's
/// screen, a request that is sent twice or with an operation key, and a count asked of a daemon of another build or its
/// refusal under another word.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn show_prints_the_numbers_of_an_available_answer_alone() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let host = Scripted::answering(Value::Null);
    let args = ["--workspace", "workspace-a"];
    let (stop, running) = host.serve(&root, Some("0".repeat(64))).await;
    assert_eq!(show_in(&root, &args), refused("another_build"));
    assert_eq!(*host.routes.lock().unwrap(), Vec::<String>::new());
    stop.cancel();
    running.await.unwrap().expect("the host ends");
    let own = host_runtime::wire_digest().to_owned();
    let (stop, running) = host.serve(&root, Some(own)).await;

    let beside = |kind: &str, reason: &str| {
        let mut answer = numbers(7, 2);
        answer["state"] = json!({"kind": kind, "reason": reason});
        answer
    };
    let mut halved = numbers(7, 2);
    halved.as_object_mut().unwrap().remove("memories");
    let line = "{\"memories\":7,\"kept_for_one_person\":2,\"state\":\"open\"}\n";
    let runs = [
        (Ok(halved), refused("unrecognized_answer")),
        (
            Ok(beside("unavailable", "store_busy")),
            refused("store_busy"),
        ),
        (
            Ok(beside("invalid", "The staging port")),
            refused("reason_withheld"),
        ),
        (Err("server_busy"), refused("host.server_busy")),
        (Ok(numbers(7, 2)), shown(line)),
    ];
    for (answer, printed) in runs {
        *host.answer.lock().unwrap() = answer;
        assert_eq!(show_in(&root, &args), printed);
    }
    let mut rootless = show_command(&root, &args);
    rootless.env("XDG_DATA_HOME", "relative");
    let nowhere = "eidnara-host workspace: no data directory; nothing was written\n";
    assert_eq!(ended(rootless), (1, String::new(), nowhere.to_owned()));

    let requests = std::mem::take(&mut *host.requests.lock().unwrap());
    assert_eq!(requests.len(), 5, "one request a run");
    for mut request in requests {
        let session = request.as_object_mut().unwrap().remove("session_id");
        assert!(session.is_some_and(|session| session.is_string()));
        let project = unmapped_root("workspace-a");
        let envelope = json!({"method": METHOD, "project_root": project});
        assert_eq!(request, envelope);
    }
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}

/// A count that names a person comes from several answers. It is printed once two in a row agree, and where the workspace
/// changes under each of them the run is refused.
///
/// Rejects a sum of two times: one memory of the workspace that was retired before alice kept hers counts as two. Rejects
/// also a run that holds a route for each person at one time, of which the daemon gives no more than its bound.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn show_sums_the_numbers_of_one_state_alone() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let host = Scripted::answering(Value::Null);
    let own = host_runtime::wire_digest().to_owned();
    let (stop, running) = host.serve(&root, Some(own)).await;
    let args = ["--workspace", "workspace-a", "--principal", "alice"];
    let run = |answers: &[(u64, u64)]| {
        let answers = answers.iter().map(|&(all, hers)| numbers(all, hers));
        *host.coming.lock().unwrap() = answers.collect();
        let printed = show_in(&root, &args);
        assert_eq!(host.coming.lock().unwrap().len(), 0);
        printed
    };
    let one = "{\"memories\":1,\"kept_for_one_person\":1,\"state\":\"open\"}\n";
    // The workspace's own answer and then alice's, for each count.
    let moved = [(1, 0), (1, 1), (0, 0), (1, 1), (0, 0), (1, 1)];
    assert_eq!(run(&moved), shown(one));
    let restless: Vec<_> = (0..5).flat_map(|at| [(at, 0), (at, 0)]).collect();
    assert_eq!(run(&restless), refused("workspace_changed"));
    *host.coming.lock().unwrap() = [(0, 0); 8].map(|(all, hers)| numbers(all, hers)).into();
    let persons = ["alice", "bob", "carol"].map(|name| ["--principal", name]);
    let args = [&args[..2], &persons.concat()].concat();
    assert_eq!(show_in(&root, &args), shown(NOTHING));
    assert_eq!(host.standing.lock().unwrap()[1], 2);
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}

/// A word that the entry does not know is a usage error with status 2, whose line names the seven acts and not the word.
///
/// Rejects a refusal that names fewer acts, and one that repeats what was typed.
#[test]
fn an_unknown_word_behind_workspace_names_the_seven_acts() {
    let root = tempfile::tempdir().expect("a data root");
    let (status, stdout, stderr) = ended(workspace_command(root.path(), "zebrine", &[]));
    assert_eq!((status, stdout.as_str()), (2, ""), "{stderr}");
    let first = stderr.lines().next().unwrap();
    let acts = "workspace takes erase-record --workspace <id> [--directory <dir>] --key <key> --operator <id> [--principal <name>], delete-memory --workspace <id> [--directory <dir>] --operator <id>, show --workspace <id> [--directory <dir>] [--principal <name>]..., archive --workspace <id> [--directory <dir>] --operator <id>, restore --workspace <id> [--directory <dir>] --operator <id>, export --workspace <id> [--directory <dir>] --operator <id> --to <file> and [--principal <name>]... or --no-principal, or import --workspace <id> [--directory <dir>] --operator <id> --from <file> [--principal <old>=<new>]... [--drop-unnamed-authors]";
    assert_eq!(first, format!("eidnara-host: {acts}"));
    assert!(!stderr.contains("zebrine"), "{stderr}");
}

/// A wrong argument is a usage error with status 2 that repeats no value; a name of another act is one here. The
/// longest id and the longest directory that a Bind takes are none: their runs go on, to a daemon that is not there and
/// to a directory that is not.
///
/// Rejects a parser that takes the delete's `--operator` in silence, or that reads zeros for a value left out, and a
/// bound that stands one byte below a Bind's.
#[test]
fn a_wrong_argument_of_show_is_a_usage_error() {
    // The command refuses a data root that others can write before it looks for a daemon.
    let root = private_dir();
    let root = std::fs::canonicalize(root.path()).expect("the root resolves");
    let root = root.as_path();
    let wide = "w".repeat(257);
    for (args, reason) in [
        (vec![], "workspace show requires --workspace"),
        (
            vec!["--workspace", "zebrine", "--operator", "zebrine"],
            "unknown workspace argument: --operator",
        ),
        (
            vec!["--workspace", "zebrine", "--workspace", "zebrine"],
            "duplicate --workspace",
        ),
        (
            vec!["--workspace", "--key", "--directory", "/zebrine"],
            "--workspace requires a value",
        ),
        (
            vec!["--workspace", "zebrine", "--directory", "zebrine"],
            "--directory requires an absolute path of at most 4096 bytes",
        ),
        (
            vec!["--workspace", &wide],
            "--workspace requires 1 to 256 bytes",
        ),
        (
            vec!["--workspace", "zebrine", "--principal", &wide],
            "--principal requires 1 to 256 bytes",
        ),
        (
            vec!["--principal", "--directory", "--workspace", "zebrine"],
            "--principal requires a value",
        ),
        (
            vec!["--workspace", "zebrine", "--principal"],
            "--principal requires a value",
        ),
    ] {
        let (status, stdout, stderr) = ended(show_command(root, &args));
        assert_eq!((status, stdout.as_str()), (2, ""), "{args:?}: {stderr}");
        let said = format!("eidnara-host: {reason}\nusage: eidnara-host <command>\n");
        assert!(stderr.starts_with(&said), "{args:?}: {stderr}");
        assert!(!stderr.contains("zebrine"), "{stderr}");
        assert!(!stderr.contains("data root: "), "{stderr}");
    }
    let (longest, deepest) = ("w".repeat(256), "/d".repeat(2048));
    let unreached = show_in(root, &["--workspace", &longest]);
    assert_eq!(unreached, refused("daemon_unreachable"));
    let unresolved = show_in(root, &["--workspace", "w", "--directory", &deepest]);
    assert_eq!(unresolved, refused("directory_unresolved"));
}

/// What each act says to a name that `eidnara projects` prints, given as `--workspace` with no directory.
const LISTED: &str = "--workspace holds a name that `eidnara projects` prints, which is no workspace's id: for a project add --directory with its folder, and for a workspace that a host keeps give the id that the host binds; an id of this spelling that is your host's own is refused alone by every `workspace` command, and beside a folder `show` takes it and prints the folder's project, not that workspace";

/// Two projects that a route of no harness wrote to, one with six memories and one with two, stand under the digests of
/// their roots alone, which the list of projects reads from the store and prints behind `project:`. Given as
/// `--workspace` with no directory, the name of the six is a usage error of each of the seven acts: status 2 and a line
/// that repeats no value. An id of one digit less or more, with a digit in upper case or with a letter past `f` is an id
/// as before and reads zeros. Beside the directory of the six, the other project's name is refused by each act that
/// writes, with a line that holds the folder's own name and not the one given, and `show` prints the six under their own
/// name. Behind all of these every row of both stores, every file's name and the export's directory stand as before,
/// and both projects count what they counted. An id of another spelling beside a folder goes on, as the other project's
/// archive, export and restore do here. The folder's own name goes on too, also through a link to the folder: an erase
/// takes one of the six, the delete takes the rest, and the two stand.
///
/// Rejects an act that reads the name as the id of a host's workspace and answers for that one with status 0, as a
/// delete printed `done` while the six stood; a refusal that one of the acts lacks; a refusal of the prefix alone, of
/// any 64 characters behind it or of digits in either case; an act that takes a folder's memory under another
/// project's name; a refusal of a folder's own name; and a name that is held to the path as it was given.
#[tokio::test]
async fn each_act_refuses_the_listed_name_and_the_six_memories_stand() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let [scratch, far, out] = [(); 3].map(|()| tempfile::tempdir().expect("a scratch directory"));
    let ([checkout, _], [other, _]) = (checkout_in(scratch.path()), checkout_in(far.path()));
    let (file, to) = (far.path().join("exported"), out.path().join("file"));
    let [directory, elsewhere, file, to] =
        [&checkout, &other, &file, &to].map(|path| path.to_str().unwrap());
    let daemon = start(&root);
    let run = |act: &str, args: &[&str]| ended(workspace_command(&root, act, args));
    let rules = |of: &str, count: usize| -> Vec<Value> {
        let ids = (0..count).map(|at| format!("{of}{at}"));
        ids.map(|id| insert(&id, &id)).collect()
    };
    put(&daemon, &checkout, "rules", rules("rule", 6)).await;
    put(&daemon, &other, "others", rules("other", 2)).await;
    // A file of the other project for the import's runs: an export takes an archived project alone.
    let of_other = ["--workspace", "x", "--directory", elsewhere];
    for (act, further) in [
        ("archive", vec![]),
        ("export", vec!["--to", file, "--no-principal"]),
        ("restore", vec![]),
    ] {
        let args = [&of_other[..], &["--operator", OPERATOR], &further].concat();
        let (status, _, stderr) = run(act, &args);
        assert_eq!(status, 0, "{act}: {stderr}");
    }
    let (listed, another) = (listed_name(&checkout), listed_name(&other));
    // What the list reads (`projects_with_decisions`): the store holds these two projects.
    let digests =
        "SELECT group_concat(name, ' ') FROM (SELECT DISTINCT 'project:' || exact_value AS name
                   FROM scope_term WHERE dimension='project' ORDER BY 1)";
    let read: String = (kernel(&root).query_row(digests, [], |row| row.get(0))).unwrap();
    let mut names = [listed.as_str(), another.as_str()];
    names.sort_unstable();
    assert_eq!(read, names.join(" "));
    let before = stored(&root);
    let unwritten = || {
        assert_eq!(stored(&root), before);
        assert_eq!(std::fs::read_dir(out.path()).unwrap().count(), 0);
    };
    let acts = [
        ("show", vec![]),
        ("archive", vec!["--operator", "o"]),
        ("restore", vec!["--operator", "o"]),
        ("delete-memory", vec!["--operator", "o"]),
        ("erase-record", vec!["--operator", "o", "--key", "rule0"]),
        (
            "export",
            vec!["--operator", "o", "--to", to, "--no-principal"],
        ),
        ("import", vec!["--operator", "o", "--from", file]),
    ];
    for (act, further) in &acts {
        let (status, stdout, stderr) =
            run(act, &[&["--workspace", &listed], &further[..]].concat());
        assert_eq!((status, stdout.as_str()), (2, ""), "{act}: {stderr}");
        let said = format!("eidnara-host: {LISTED}\nusage: eidnara-host <command>\n");
        assert!(stderr.starts_with(&said), "{act}: {stderr}");
        assert!(!stderr.contains(&listed), "{act}: {stderr}");
    }
    unwritten();
    let spelled = format!("project:{}", "0123456789abcdef".repeat(4));
    let refused = run("show", &["--workspace", &spelled]);
    assert_eq!(refused.0, 2, "{refused:?}");
    for id in [
        &spelled[..spelled.len() - 1],
        &format!("{spelled}0"),
        &spelled.replace('f', "F"),
        &spelled.replace('f', "g"),
    ] {
        let (status, stdout, stderr) = run("show", &["--workspace", id]);
        assert_eq!((status, stdout.as_str()), (0, NOTHING), "{id}: {stderr}");
    }
    let beside = |name: &'static str| ["--workspace", name, "--directory", directory];
    let (listed, another): (&'static str, &'static str) = (listed.leak(), another.leak());
    let line = |memories: u8, root: &Path, name: &str| {
        let (root, name) = (json!(root), json!(name));
        shown(&format!(
            "{{\"memories\":{memories},\"kept_for_one_person\":0,\"state\":\"open\",\"root\":{root},\"project\":{name}}}\n"
        ))
    };
    // Both projects' memories, each counted by its folder under an id of another spelling.
    let counted = |six: u8| {
        let of = |folder| show_in(&root, &["--workspace", "any id", "--directory", folder]);
        assert_eq!(of(directory), line(six, &checkout, listed));
        assert_eq!(of(elsewhere), line(2, &other, another));
    };
    counted(6);
    for (act, further) in &acts[1..] {
        let command = workspace_command(&root, act, &[&beside(another), &further[..]].concat());
        let act = act.split('-').next().unwrap();
        let line = format!(
            "eidnara-host workspace: {act} refused: the list of projects names that folder's project {listed}, and --workspace holds another name of the list; nothing was written\n"
        );
        assert_eq!(ended_under(&root, command), (1, String::new(), line));
    }
    assert_eq!(show_in(&root, &beside(another)), line(6, &checkout, listed));
    unwritten();
    counted(6);
    // The folder's own name goes on: `show` prints the six under it, an erase takes one of them, and through a link to
    // the folder the delete takes the rest. The name is held to the root that the route serves, and not to the path as
    // it was given.
    assert_eq!(show_in(&root, &beside(listed)), line(6, &checkout, listed));
    let erase = [&beside(listed)[..], &["--operator", "o", "--key", "rule0"]].concat();
    let (status, _, stderr) = run("erase-record", &erase);
    assert_eq!(status, 0, "{stderr}");
    counted(5);
    let link = checkout.with_file_name("link");
    std::os::unix::fs::symlink(&checkout, &link).unwrap();
    let linked = ["--workspace", listed, "--directory", link.to_str().unwrap()];
    assert_eq!(show_in(&root, &linked), line(5, &checkout, listed));
    let delete = [&linked[..], &["--operator", OPERATOR]].concat();
    assert_eq!(run("delete-memory", &delete).0, 0);
    counted(0);
    daemon.shutdown();
}
