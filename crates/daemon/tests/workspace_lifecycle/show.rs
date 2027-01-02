//! The operator's command `eidnara-host workspace show` and the routed read behind it (`kernel.project.show`,
//! `docs/host-wire-protocol.md`, Section 7.19): what of a workspace they count, and that they write nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{read_request, route_request, sha256_hex};
use portable_gateway::unmapped_root;
use rusqlite::{Connection, OpenFlags};
use serde_json::{Value, json};

use super::command::{Scripted, printed};
use super::delete::{MEMORY_STORE, bind_as, capture, put};
use super::export::revisions;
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

const READ: &str = "eidnara-host workspace: read; nothing was written\n";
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

/// 32 memories of the workspace, one of them corrected and one rejected, and 8 that two persons keep. Beside them stand
/// one person's retired memory, a row of another domain that she keeps and one that the workspace has, and another
/// workspace's memory. Both streams are compared whole, so neither holds a text, a key or a name.
///
/// Rejects a count through a Find, which returns 32 results at most and no rejected one; a count on one principal's
/// route, or on a route that names none, which reads no person's own records; a count of every domain, of every
/// revision or of every workspace; and a line that lists names.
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

    let line = "{\"memories\":40,\"kept_for_one_person\":8,\"state\":\"open\"}\n";
    assert_eq!(show_in(&root, &["--workspace", "workspace-a"]), shown(line));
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
        assert_eq!(show_in(&root, &["--workspace", "workspace-a"]), shown(two));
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

/// A project whose own file turns memory off reads its count, where a read behind the memory switch answers no row, and the
/// line names that file. Where the user's own file says no as well, that one is named, for a host's workspace too, which no
/// project's file reaches. Both say yes, and the line names none.
///
/// Rejects a read bound behind that switch, which would answer as for a project with no memory; a line that leaves the
/// operator to guess why nobody is served what it counts; and one that names a file that says yes.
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
    let line = |off: &str| {
        format!(
            "{{\"memories\":1,\"kept_for_one_person\":0,\"state\":\"open\",\"root\":{},\"project\":{}{off}}}\n",
            json!(checkout),
            json!(listed_name(&checkout))
        )
    };
    let by = |file: &Path| format!(",\"memory_off\":{}", json!(file));
    let own = checkout.join(".eidnara/eidnara.jsonc");
    assert_eq!(show_in(&root, &args), shown(&line(&by(&own))));
    // The fixture's daemon reads the user's file here.
    let users = root.join("no-user-tier/eidnara/eidnara.jsonc");
    std::fs::create_dir_all(users.parent().unwrap()).unwrap();
    let says = |enabled: bool| json!({"memory": {"enabled": enabled}}).to_string();
    std::fs::write(&users, says(false)).unwrap();
    assert_eq!(show_in(&root, &args), shown(&line(&by(&users))));
    let of_host = show_in(&root, &["--workspace", "any id"]);
    let nothing = NOTHING.replace("}\n", &format!("{}}}\n", by(&users)));
    assert_eq!(of_host, shown(&nothing));
    for file in [&users, &own] {
        std::fs::write(file, says(true)).unwrap();
    }
    assert_eq!(show_in(&root, &args), shown(&line("")));
    daemon.shutdown();
}

/// Behind a delete `show` prints who ordered it and when, as the store's change events hold both, which a folder that never
/// held a memory does not. A delete of the emptied project that finds nothing leaves the line as it was, and one that takes
/// a memory stored since takes its place. The project beside it, an erase of one memory and a delete that took only what
/// is kept for one person are told by no such member.
///
/// Rejects the build in which a deleted project and one that never was read the same; a line that goes by the last order
/// and not by the last that took something, by any erase, or by another project's; and one that tells a reader of the
/// workspace of a memory that is kept for somebody.
#[tokio::test]
async fn show_prints_who_deleted_the_memory_last_and_when() {
    let listed = Listed::start().await;
    let [atlas, nova] = [0, 1].map(|at: usize| listed.folders[at].to_str().unwrap());
    let show = |directory: &str| {
        let read = listed.run("show", &["--workspace", "any", "--directory", directory]);
        assert_eq!((read.0, read.2.as_str()), (0, READ));
        printed(&read.1)["deleted"].clone()
    };
    let delete = |directory: &str, operator: &str| {
        let args = ["--workspace", "any", "--directory", directory];
        let args = [&args[..], &["--operator", operator]].concat();
        let ended = ended(workspace_command(&listed.root, "delete-memory", &args));
        assert_eq!(ended.0, 0, "{}", ended.2);
    };
    let told = |operator: &str| {
        let sql = "SELECT strftime('%Y-%m-%dT%H:%M:%SZ', MAX(json_extract(CAST(payload AS TEXT),
                       '$.audit.remediated_at')) / 1000, 'unixepoch')
                   FROM change_event WHERE json_extract(CAST(payload AS TEXT),'$.audit.operator_id')=?1";
        let at: String =
            (kernel(&listed.root).query_row(sql, [operator], |row| row.get(0))).unwrap();
        json!({"operator": operator, "at": at})
    };
    let erase = ["--workspace", "any", "--directory", atlas, "--key", "rule0"];
    assert_eq!(listed.run("erase-record", &erase).0, 0);
    assert_eq!([show(atlas), show(nova)], [Value::Null, Value::Null]);
    delete(atlas, "fri\"day");
    let friday = told("fri\"day");
    assert_eq!([show(atlas), show(nova)], [friday.clone(), Value::Null]);
    let whole = listed
        .run("show", &["--workspace", "any", "--directory", atlas])
        .1;
    let tail = format!(",\"project\":{},\"deleted\":", json!(listed.names[0]));
    assert!(whole.contains(&tail), "{whole}");
    delete(atlas, "monday");
    assert_eq!(show(atlas), friday);
    put(&listed.daemon, &listed.folders[0], "late", rules("late", 1)).await;
    delete(atlas, "june");
    assert_eq!(show(atlas), told("june"));

    let kept = tempfile::tempdir().unwrap();
    let kept = std::fs::canonicalize(kept.path()).unwrap();
    put_for(&listed.daemon, &kept, "alice", &["hers".to_owned()]).await;
    delete(kept.to_str().unwrap(), "friday");
    assert_eq!(show(kept.to_str().unwrap()), Value::Null);
    assert_eq!(told("friday")["operator"], "friday");
    listed.daemon.shutdown();
}

/// The routed method's answer is the two numbers and the state, alike on a route that names no principal, on one that
/// names the person who keeps a record and on one that names a person who keeps none, which is told an archive too. A
/// body with a further member is refused.
///
/// Rejects a count that follows the route's principal, an answer that names an object or a principal, and a member
/// that is dropped in silence.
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
    assert_eq!(daemon.call(ask.clone()).await, numbers(2, 1));
    for route in [alice, boris] {
        assert_eq!(daemon.call_on(route, ask.clone()).await, numbers(2, 1));
    }
    let archive = json!({"op": "archive_project", "operator_id": OPERATOR, "archived": true});
    let archived = write(&daemon, "archive", vec![archive]).await;
    let at_ms = &archived["archive"]["at_ms"];
    let mut whole = numbers(2, 1);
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

/// Of two live memories one counts behind the erase of the other, and none behind the delete of the project, of which the
/// answer then says who ordered it and when. It says nothing of the erase.
///
/// Rejects a count of rows whose text an operator replaced, which stay in the store, and an erase told as a delete.
#[tokio::test]
async fn an_erased_and_a_deleted_memory_do_not_count() {
    let daemon = KernelDaemon::start().await;
    let ask = route_request(METHOD, SESSION, daemon.project());
    let both = vec![insert("one", "one"), insert("two", "two")];
    write(&daemon, "both", both).await;
    assert_eq!(daemon.call(ask.clone()).await, numbers(2, 0));
    write(&daemon, "erase", vec![erase("one")]).await;
    assert_eq!(daemon.call(ask.clone()).await, numbers(1, 0));
    let delete = json!({"op": "erase_project", "operator_id": "friday"});
    let clock = || std::time::UNIX_EPOCH.elapsed().unwrap().as_millis() as u64;
    let begun = clock();
    write(&daemon, "delete", vec![delete]).await;
    let ended = clock();
    let mut answer = daemon.call(ask).await;
    let deleted = answer.as_object_mut().unwrap().remove("deleted").unwrap();
    assert_eq!(answer, numbers(0, 0));
    let at_ms = deleted["at_ms"].as_u64().unwrap();
    assert!((begun..=ended).contains(&at_ms), "{at_ms}");
    assert_eq!(deleted, json!({"operator_id": "friday", "at_ms": at_ms}));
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

/// A word that the entry does not know is a usage error with status 2, whose line names the seven acts and not the word.
///
/// Rejects a refusal that names fewer acts, and one that repeats what was typed.
#[test]
fn an_unknown_word_behind_workspace_names_the_seven_acts() {
    let root = tempfile::tempdir().expect("a data root");
    let (status, stdout, stderr) = ended(workspace_command(root.path(), "zebrine", &[]));
    assert_eq!((status, stdout.as_str()), (2, ""), "{stderr}");
    let first = stderr.lines().next().unwrap();
    let acts = "workspace takes erase-record --workspace <id> [--directory <dir> [--project <name>]] --key <key> --operator <id> [--principal <name>], delete-memory --workspace <id> [--directory <dir> [--project <name>]] --operator <id>, show --workspace <id> [--directory <dir> [--project <name>]], archive --workspace <id> [--directory <dir> [--project <name>]] --operator <id>, restore --workspace <id> [--directory <dir> [--project <name>]] --operator <id>, export --workspace <id> [--directory <dir> [--project <name>]] --operator <id> --to <file>, or import --workspace <id> [--directory <dir> [--project <name>]] --operator <id> --from <file> [--principal <old>=<new>]... [--drop-unnamed-authors]";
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

/// What an act says of an id that stands alone and is spelled as the list prints a row with no path.
const ALONE: &str = "--workspace is taken as the id of a workspace that a host keeps; it is spelled as `eidnara projects` prints a row with no path, and reaches no project: for a project give its folder as --directory and that name as --project, and for a host's workspace on the list the id that the host binds";

/// What it says where `--workspace` holds such a name beside the folder of the project `taken`, which is another.
fn beside(taken: &str) -> String {
    format!(
        "the folder's project, which alone is meant, is {taken}; --workspace is spelled as `eidnara projects` prints another, and it is not read beside --directory"
    )
}

/// Whether `stderr` has `words` as a line of its own and first in the line behind it, or nothing of an id where there are
/// none; a `show` writes nothing, and has them in its one line.
fn is_said(act: &str, words: Option<&str>, stderr: &str) -> bool {
    let lines = Vec::from_iter(stderr.lines());
    let Some(words) = words else {
        return lines.len() == 1 && !stderr.contains("eidnara projects");
    };
    let words = format!("eidnara-host workspace: {words}");
    let behind = (lines.last()).is_some_and(|line| line.starts_with(&format!("{words}; ")));
    match &lines[..] {
        [_] => act == "show" && behind,
        [ahead, _] => act != "show" && behind && *ahead == words,
        _ => false,
    }
}

/// A project with six memories, and one with two, each of a root that the list shows by its digest alone, and a file of
/// each that an export wrote.
struct Listed {
    root: PathBuf,
    daemon: FixtureProcess,
    folders: [PathBuf; 2],
    names: [String; 2],
    files: [String; 2],
    /// Where the exports of a test go.
    out: PathBuf,
    _scratch: [tempfile::TempDir; 4],
}

/// The memories that a run of each act begins with, those of the file that its import takes, and one that its erase does.
struct Acted<'a> {
    held: u64,
    more: u64,
    from: &'a str,
    key: &'a str,
}

impl Listed {
    async fn start() -> Self {
        let scratch = [(); 4].map(|()| tempfile::tempdir().expect("a scratch directory"));
        let root = std::fs::canonicalize(scratch[0].path()).expect("the root resolves");
        let folders = [&scratch[1], &scratch[2]].map(|it| checkout_in(it.path())[0].clone());
        let daemon = start(&root);
        put(&daemon, &folders[0], "rules", rules("rule", 6)).await;
        put(&daemon, &folders[1], "others", rules("other", 2)).await;
        let names = folders.each_ref().map(|folder| listed_name(folder));
        // What the list reads (`projects_with_decisions`): the store holds these two projects.
        let digests =
            "SELECT group_concat(name, ' ') FROM (SELECT DISTINCT 'project:' || exact_value AS name
                       FROM scope_term WHERE dimension='project' ORDER BY 1)";
        let read: String = (kernel(&root).query_row(digests, [], |row| row.get(0))).unwrap();
        let mut sorted = names.each_ref().map(String::as_str);
        sorted.sort_unstable();
        assert_eq!(read, sorted.join(" "));
        let file = |folder: &PathBuf| folder.with_file_name("file").to_str().unwrap().to_owned();
        let listed = Self {
            files: folders.each_ref().map(file),
            out: scratch[3].path().to_owned(),
            root,
            daemon,
            folders,
            names,
            _scratch: scratch,
        };
        for at in [0, 1] {
            for (act, further) in [
                ("archive", vec![]),
                ("export", vec!["--to", &listed.files[at]]),
                ("restore", vec![]),
            ] {
                let of = ["--workspace", "x", "--directory", listed.folder(at)];
                let (status, _, stderr) = listed.run(act, &[&of[..], &further].concat());
                assert_eq!(status, 0, "{act}: {stderr}");
            }
        }
        listed
    }

    fn folder(&self, at: usize) -> &str {
        self.folders[at].to_str().unwrap()
    }

    /// The status, standard output and standard error of `act`, which an operator orders where it takes one.
    fn run(&self, act: &str, args: &[&str]) -> (i32, String, String) {
        let args = [args, by(act)].concat();
        ended_under(&self.root, workspace_command(&self.root, act, &args))
    }

    /// What `show` prints, less the last delete, which is the last member where no file turns memory off.
    fn show(&self, args: &[&str]) -> (i32, String, String) {
        let (status, mut line, said) = self.run("show", args);
        if let Some(at) = line.find(",\"deleted\":") {
            line.replace_range(at.., "}\n");
        }
        (status, line, said)
    }

    /// Each project's count by its folder alone.
    fn counted(&self, memories: [u64; 2]) {
        for at in [0, 1] {
            let of = ["--workspace", "any id", "--directory", self.folder(at)];
            assert_eq!(self.show(&of), shown(&self.line(memories[at], at)));
        }
    }

    fn line(&self, memories: u64, at: usize) -> String {
        let (root, name) = (json!(self.folders[at]), json!(self.names[at]));
        format!(
            "{{\"memories\":{memories},\"kept_for_one_person\":0,\"state\":\"open\",\"root\":{root},\"project\":{name}}}\n"
        )
    }

    /// Runs each of the seven acts on the memory that `of` names, with `words` of the id. Behind each, a `show` of `same`,
    /// which names that memory without `words`, prints what it holds, and `stands` looks at what the act must not reach.
    fn acted(
        &self,
        (of, words): (&[&str], Option<&str>),
        same: &[&str],
        Acted {
            held,
            more,
            from,
            key,
        }: Acted<'_>,
        stands: impl Fn(),
    ) {
        let to = self.out.join("exported");
        for (act, further, memories, state) in [
            ("show", vec![], held, "open"),
            ("archive", vec![], held, "archived"),
            (
                "export",
                vec!["--to", to.to_str().unwrap()],
                held,
                "archived",
            ),
            ("restore", vec![], held, "open"),
            ("import", vec!["--from", from], held + more, "open"),
            ("erase-record", vec!["--key", key], held + more - 1, "open"),
            ("delete-memory", vec![], 0, "open"),
        ] {
            let (status, stdout, stderr) = self.run(act, &[of, &further].concat());
            assert_eq!(status, 0, "{act}: {stderr}");
            assert!(is_said(act, words, &stderr), "{act}: {stderr}");
            assert!(!stderr.contains(of[1]), "{act}: {stderr}");
            assert_eq!(stdout.lines().count(), 1, "{act}: {stdout}");
            assert!(serde_json::from_str::<Value>(&stdout).unwrap().is_object());
            let counted = match act {
                "archive" | "restore" => Some(("memories", held)),
                "import" => Some(("written", more)),
                "delete-memory" => Some(("taken", held + more - 1)),
                _ => None,
            };
            // Each of these four lines names the memory that it reached behind its count, and holds no id elsewhere.
            let unnamed = counted.map_or(stdout.clone(), |(name, count)| {
                let (line, read) = less_names(of, [name], &stdout);
                assert_eq!(read, [count], "{act}");
                line
            });
            assert!(act == "show" || !unnamed.contains(of[1]), "{act}: {stdout}");
            if act == "export" {
                let records = format!("{{\"records\":{held},");
                assert!(stdout.starts_with(&records), "{stdout}");
                let rows = revisions(&std::fs::read_to_string(&to).expect("the export's file"));
                let keys =
                    BTreeSet::from_iter(rows.iter().map(|row| row["object_id"].as_str().unwrap()));
                assert_eq!((rows.len() as u64, keys.len() as u64), (held, held));
                assert!(keys.contains(key), "{keys:?}");
            }
            let count = format!(
                "{{\"memories\":{memories},\"kept_for_one_person\":0,\"state\":\"{state}\""
            );
            let (_, read, _) = self.run("show", same);
            assert!(read.starts_with(&count), "{act}: {read}");
            assert!(act != "show" || stdout == read, "{stdout}");
            stands();
        }
        std::fs::remove_file(to).expect("the export's file");
    }
}

/// The operator of `act`, where it takes one.
fn by(act: &str) -> &'static [&'static str] {
    if act == "show" {
        &[]
    } else {
        &["--operator", OPERATOR]
    }
}

fn rules(of: &str, count: usize) -> Vec<Value> {
    let ids = (0..count).map(|at| format!("{of}{at}"));
    ids.map(|id| insert(&id, &id)).collect()
}

/// A host keeps a workspace with two memories under an id that is, byte for byte, the name by which the list prints a
/// project with six. Given alone as `--workspace`, that id reaches the host's workspace by each of the seven acts, an
/// import of another project's two memories among them, and both projects stand behind each. The name of the other
/// project, under which no host keeps one, reads zeros as an id, and its delete answers `done`. Each act says that the id
/// is taken as a host's and reaches no project. An id of one digit less or more, with a digit in upper case or with a
/// letter past `f`, and an id that is spelled `--project`, get no such words.
///
/// Rejects an act that refuses the spelling, which leaves the host's operator without a way to her workspace; an act
/// that takes the project's memory for it; an act that answers in silence, as a delete printed `done` while the six
/// stood; and words that are said of the prefix alone, of any 64 characters behind it or of digits in either case.
#[tokio::test]
async fn an_id_spelled_as_a_listed_project_reaches_the_hosts_own_workspace_alone() {
    let listed = Listed::start().await;
    let [id, unwritten] = listed.names.each_ref().map(String::as_str);
    put(&listed.daemon, &unmapped_root(id), "own", rules("own", 2)).await;
    let stands = || listed.counted([6, 2]);
    let of_host = ["--workspace", id];
    let acted = Acted {
        held: 2,
        more: 2,
        from: &listed.files[1],
        key: "own0",
    };
    listed.acted((&of_host, Some(ALONE)), &of_host, acted, stands);

    let words = READ.replace("workspace: ", &format!("workspace: {ALONE}; "));
    let read = listed.run("show", &["--workspace", unwritten]);
    assert_eq!(read, (0, NOTHING.to_owned(), words));
    let (status, stdout, stderr) = listed.run("delete-memory", &["--workspace", unwritten]);
    let (line, taken) = less_names(&["--workspace", unwritten], ["taken"], &stdout);
    let whole = (0, format!("{}\n", done()), [0]);
    assert_eq!((status, line, taken), whole, "{stderr}");
    assert!(is_said("delete-memory", Some(ALONE), &stderr), "{stderr}");
    stands();
    let spelled = format!("project:{}", "0123456789abcdef".repeat(4));
    for id in [
        &spelled[..spelled.len() - 1],
        &format!("{spelled}0"),
        &spelled.replace('f', "F"),
        &spelled.replace('f', "g"),
        "--project",
    ] {
        assert_eq!(
            listed.run("show", &["--workspace", id]),
            shown(NOTHING),
            "{id}"
        );
    }
    listed.daemon.shutdown();
    // With no daemon to reach, the act says it all the same.
    let (status, _, stderr) = ended_under(
        &listed.root,
        workspace_command(
            &listed.root,
            "delete-memory",
            &[&of_host[..], by("delete-memory")].concat(),
        ),
    );
    assert_eq!(status, 1, "{stderr}");
    assert!(is_said("delete-memory", Some(ALONE), &stderr), "{stderr}");
}

/// Beside a folder no id is read, one that the list prints for another project among them: each act takes the folder's
/// project, which it names by the root that its route serves, and neither the other project nor a host's workspace under
/// that id. Of the folder's own name nothing is said. Given as `--project`, a name of the list is held to the folder:
/// each act refuses another project's with nothing written and no file left, and goes on under the folder's own. Each
/// act is given the folder by a link. `--project` with no folder, or with what the list prints for no project, is a
/// usage error that repeats no value.
///
/// Rejects an act that refuses an id for its spelling beside a folder; one that takes the project that the id names; one
/// that says nothing of it; an act that takes a folder's memory under another project's name as `--project`; a refusal of
/// the folder's own name; a name that is held to the path as it was given; and a `--project` that is read and dropped.
#[tokio::test]
async fn beside_a_folder_no_id_is_read_and_a_project_is_held_to_it() {
    let listed = Listed::start().await;
    let [own, another] = listed.names.each_ref().map(String::as_str);
    let [directory, elsewhere] = [0, 1].map(|at| listed.folder(at));
    let to = listed.out.join("to");
    let to = to.to_str().unwrap();
    let further = |act: &str| match act {
        "erase-record" => vec!["--key", "rule1"],
        "export" => vec!["--to", to],
        "import" => vec!["--from", &listed.files[1]],
        _ => vec![],
    };
    let acts = [
        "show",
        "archive",
        "restore",
        "delete-memory",
        "erase-record",
        "export",
        "import",
    ];
    let before = stored(&listed.root);
    for act in acts {
        for id in [&[][..], &["--workspace", "any id"]] {
            let held = ["--project", another, "--directory", directory];
            let ended = listed.run(act, &[id, &held, &further(act)].concat());
            let named = format!("the list of projects names that folder's project {own}");
            let why = match act.split('-').next().unwrap() {
                "show" => format!("show refused with another_project, since {named}"),
                act => format!("{act} refused: {named}, and --project holds another name"),
            };
            let line = format!("eidnara-host workspace: {why}; nothing was written\n");
            assert_eq!(ended, (1, String::new(), line));
        }
    }
    for (args, reason) in [
        (vec!["--project", own], "--project requires --directory"),
        (
            vec!["--project", own, "--workspace", "any id"],
            "--project requires --directory",
        ),
        (
            vec!["--project", &own[8..], "--directory", directory],
            "--project requires a name that `eidnara projects` prints",
        ),
    ] {
        for act in acts {
            let args = [&args[..], &further(act), by(act)].concat();
            let (status, stdout, stderr) = ended(workspace_command(&listed.root, act, &args));
            assert_eq!((status, stdout.as_str()), (2, ""), "{act}: {stderr}");
            let said = format!("eidnara-host: {reason}\nusage: eidnara-host <command>\n");
            assert!(stderr.starts_with(&said), "{act}: {stderr}");
            assert!(!stderr.contains(&own[8..]), "{act}: {stderr}");
        }
    }
    assert_eq!(stored(&listed.root), before);
    assert_eq!(std::fs::read_dir(&listed.out).unwrap().count(), 0);

    let own_id = ["--workspace", own, "--directory", directory];
    assert_eq!(listed.run("show", &own_id), shown(&listed.line(6, 0)));
    let words = beside(own);
    let links = listed.folders.each_ref().map(|folder| {
        let link = folder.with_file_name("link");
        std::os::unix::fs::symlink(folder, &link).unwrap();
        link.to_str().unwrap().to_owned()
    });
    let another_id = ["--workspace", another, "--directory", &links[0]];
    let acted = Acted {
        held: 6,
        more: 2,
        from: &listed.files[1],
        key: "rule0",
    };
    let stands = || {
        let of_host = listed.run("show", &["--workspace", another]);
        assert_eq!((of_host.0, of_host.1.as_str()), (0, NOTHING));
        let other = ["--workspace", "x", "--directory", elsewhere];
        assert_eq!(listed.run("show", &other), shown(&listed.line(2, 1)));
    };
    listed.acted((&another_id, Some(&words)), &own_id, acted, stands);

    let through = ["--project", another, "--directory", &links[1]];
    let with_id = [&["--workspace", "any id"], &through[..]].concat();
    let acted = Acted {
        held: 2,
        more: 6,
        from: &listed.files[0],
        key: "other0",
    };
    let stands = || assert_eq!(listed.show(&own_id), shown(&listed.line(0, 0)));
    listed.acted((&through, None), &with_id, acted, stands);
    listed.daemon.shutdown();
}

/// `eidnara projects` prints a project that a harness worked in by its path. That path typed as `--workspace` with no
/// directory is a host's id like every other, and each of the seven acts answers for that id. It says, ahead of what it
/// does, that the project is untouched, how many memories it holds and how it is reached, and the six stand behind each. So it is with a slash at the path's end, below the checkout's root, through a link, for a folder whose project
/// holds nothing, and once the folder is gone while the six stand. Nothing is said of a path at which neither stands, nor
/// beside a directory, and nothing once a memory is stored under the id.
///
/// Rejects the build that answers in silence, as a delete printed `done` and the check behind it read zeros while the six
/// stood; an act that refuses the id or takes the folder's project for it; words that go by the folder alone, or by the
/// store alone; and an archive, of which the operator's check then says nothing.
#[tokio::test]
async fn an_act_on_a_projects_path_as_the_id_says_that_the_project_is_untouched() {
    let listed = Listed::start().await;
    let folder = &listed.folders[0];
    let directory = folder.to_str().unwrap();
    let told = |memories: u64, once: &str| {
        format!(
            "--workspace is taken as the id of a workspace that a host keeps, and no memory is stored under it; nothing of the project at that path is touched, which holds memories: {memories}; to reach it, run the same command with that path as --directory{once}"
        )
    };
    let show = |path: &Path| listed.run("show", &["--workspace", path.to_str().unwrap()]);
    let says = |memories: u64, once: &str| {
        let words = format!("workspace: {}; ", told(memories, once));
        (0, NOTHING.to_owned(), READ.replace("workspace: ", &words))
    };

    let id = ["--workspace", directory];
    let archived = "{\"memories\":0,\"kept_for_one_person\":0,\"state\":\"archived\",";
    for (act, further, status, line) in [
        ("show", vec![], 0, NOTHING),
        ("erase-record", vec!["--key", "rule0"], 1, ""),
        ("export", vec!["--to", "/nowhere"], 1, ""),
        ("archive", vec![], 0, "{\"state\":\"archived\","),
        ("show", vec![], 0, archived),
        ("restore", vec![], 0, "{\"state\":\"open\",\"memories\":0,"),
        (
            "delete-memory",
            vec![],
            0,
            "{\"joined\":[],\"state\":\"done\",\"taken\":0,",
        ),
        (
            "import",
            vec!["--from", &listed.files[0]],
            0,
            "{\"records\":6,",
        ),
    ] {
        let ended = listed.run(act, &[&id[..], &further].concat());
        assert_eq!(ended.0, status, "{act}: {}", ended.2);
        assert!(ended.1.starts_with(line), "{act}: {}", ended.1);
        assert!(is_said(act, Some(&told(6, "")), &ended.2), "{}", ended.2);
        assert!(!ended.2.contains(directory), "{act}: {}", ended.2);
        listed.counted([6, 2]);
    }
    let six = "{\"memories\":6,\"kept_for_one_person\":0,\"state\":\"open\"}\n";
    assert_eq!(show(folder), shown(six));

    let other = &listed.folders[1];
    let link = other.with_file_name("link");
    std::os::unix::fs::symlink(other, &link).unwrap();
    for path in [&other.join(""), &other.join("deep/below"), &link] {
        assert_eq!(show(path), says(2, ""), "{}", path.display());
    }
    assert_eq!(show(&listed.out), says(0, ""));
    let beside = ["--workspace", directory, "--directory", directory];
    let line = listed.line(6, 0);
    assert_eq!(listed.run("show", &beside), shown(&line));
    std::fs::rename(other, other.with_file_name("away")).unwrap();
    let once = ", once an empty folder stands there";
    for path in [other, &other.join("")] {
        assert_eq!(show(path), says(2, once), "{}", path.display());
    }
    assert_eq!(show(&other.join("absent")), shown(NOTHING));
    listed.daemon.shutdown();
}

/// A host binds the path of a folder as its workspace's id and stores two memories under it. Each act reaches them by the
/// path alone and says nothing of the folder's project, also once the two are retired and once a delete took their text, so
/// that the second run of a delete reads as the first did.
///
/// Rejects words that go by the live memories under the id alone, which tell a host's operator behind each delete that
/// nothing was stored there.
#[tokio::test]
async fn nothing_is_said_of_a_folder_whose_path_is_the_id_of_a_workspace_that_holds_a_memory() {
    let listed = Listed::start().await;
    let id = listed.folders[0].to_str().unwrap();
    let alone = ["--workspace", id];
    let of_host = unmapped_root(id);
    put(&listed.daemon, &of_host, "own", rules("own", 2)).await;
    let count = |memories: u64| {
        let line =
            format!("{{\"memories\":{memories},\"kept_for_one_person\":0,\"state\":\"open\"}}\n");
        assert_eq!(listed.show(&alone), shown(&line));
        listed.counted([6, 2]);
    };
    count(2);
    let retired = vec![retire_decision("own0"), retire_decision("own1")];
    put(&listed.daemon, &of_host, "retire", retired).await;
    count(0);
    put(&listed.daemon, &of_host, "more", rules("more", 3)).await;
    for taken in [3, 0] {
        let (status, stdout, stderr) = listed.run("delete-memory", &alone);
        let (line, read) = less_names(&alone, ["taken"], &stdout);
        let whole = (0, format!("{}\n", done()), [taken]);
        assert_eq!((status, line, read), whole, "{stderr}");
        assert!(is_said("delete-memory", None, &stderr), "{stderr}");
        count(0);
    }
    listed.daemon.shutdown();
}

/// The first tries of an operator for a project with six memories, which ended with status 0 and the bytes of the right
/// act: a person's name and the folder's name as the id, the folder of another project behind the right id, and the
/// folder's name for a restore and for an import. Each line now holds what it met and where, as the right act's holds the
/// six and the folder, and standard error says first where nothing stood. The counts are worked by hand from the
/// memories that were laid.
///
/// Rejects the build whose lines hold neither a place nor a count, so that each of these is byte for byte the right act's;
/// one that names the id beside a directory, which it does not read; and one that says of a workspace that was open all
/// along that it is open again.
#[tokio::test]
async fn each_line_names_the_memory_that_its_act_reached_and_how_much_it_met() {
    let listed = Listed::start().await;
    let [atlas, nova] = listed
        .folders
        .each_ref()
        .map(|folder| folder.to_str().unwrap());
    let place = |at: usize| {
        let (root, name) = (json!(listed.folders[at]), json!(listed.names[at]));
        format!("\"root\":{root},\"project\":{name}}}\n")
    };
    let file = &*listed.files[0];
    // Standard output less the time of an archive, and standard error behind its first words.
    let run = |act: &str, args: &[&str]| {
        let (status, mut line, said) = listed.run(act, args);
        assert_eq!(status, 0, "{act}: {said}");
        if let Some(at) = line.find(",\"at\":") {
            line.replace_range(at..at + ",\"at\":\"2027-01-02T05:39:15Z\"".len(), "");
        }
        let said = said
            .strip_prefix("eidnara-host workspace: ")
            .unwrap()
            .to_owned();
        (line, said)
    };
    let is_first = |words: &str, said: &str, behind: &str| {
        let behind = format!("{words}{behind}");
        assert!(said.starts_with(&behind), "{said}");
    };
    let right = ["--workspace", "atlas", "--directory", atlas];
    let under = |id: &str| format!("\"workspace\":\"{id}\"}}\n");

    let (line, said) = run("archive", &["--workspace", "atlas"]);
    assert_eq!(
        line,
        format!("{{\"state\":\"archived\",\"memories\":0,{}", under("atlas"))
    );
    is_first(NOTHING_UNDER_ID, &said, "the workspace is archived; ");
    listed.counted([6, 2]);
    let (line, said) = run("archive", &right);
    assert_eq!(
        line,
        format!("{{\"state\":\"archived\",\"memories\":6,{}", place(0))
    );
    is_first("", &said, "the workspace is archived; ");

    let was_open = "the workspace was not archived as the command began, and it is open\n";
    let (line, said) = run("restore", &["--workspace", "checkout"]);
    assert_eq!(
        line,
        format!("{{\"state\":\"open\",\"memories\":0,{}", under("checkout"))
    );
    is_first(NOTHING_UNDER_ID, &said, was_open);
    let (line, said) = run("restore", &right);
    assert_eq!(
        line,
        format!("{{\"state\":\"open\",\"memories\":6,{}", place(0))
    );
    is_first("", &said, "the workspace is open again; ");
    run("restore", &["--workspace", "atlas"]);

    let carried = "{\"records\":6,\"revisions\":6,\"carried_for_one_person\":0,\"left_behind\":0,\"authors_dropped\":0,\"state\":\"done\",\"retired\":0";
    let (line, said) = run("import", &["--workspace", "atlas", "--from", file]);
    assert_eq!(line, format!("{carried},\"written\":6,{}", under("atlas")));
    let words = "the file's memories stand under the id of a workspace that a host keeps, which no session of a folder reads; for a project give its folder with --directory; ";
    is_first(words, &said, "each live memory ");
    let (line, said) = run("import", &[&right[..], &["--from", file]].concat());
    assert_eq!(line, format!("{carried},\"written\":0,{}", place(0)));
    is_first("", &said, "each live memory ");

    let erased = "{\"joined\":[],\"state\":\"done\"";
    let (line, said) = run("delete-memory", &["--workspace", "ben"]);
    assert_eq!(line, format!("{erased},\"taken\":0,{}", under("ben")));
    is_first(NOTHING_UNDER_ID, &said, "the delete is applied; ");
    listed.counted([6, 2]);
    let (line, said) = run(
        "delete-memory",
        &["--workspace", "atlas", "--directory", nova],
    );
    assert_eq!(line, format!("{erased},\"taken\":2,{}", place(1)));
    is_first("", &said, "the delete is applied; ");
    listed.counted([6, 0]);
    let (line, _) = run("delete-memory", &right);
    assert_eq!(line, format!("{erased},\"taken\":6,{}", place(0)));
    listed.counted([0, 0]);
    let (line, said) = run("delete-memory", &right);
    assert_eq!(line, format!("{erased},\"taken\":0,{}", place(0)));
    is_first(NOTHING_IN_PROJECT, &said, "the delete is applied; ");
    listed.daemon.shutdown();
}

/// Standard error is a pipe with no room left, so the act waits at its first line until the test reads: no request of its
/// has reached the host by then. So the words on an id alone and on one beside a folder both stand ahead of the delete.
///
/// Rejects an act that says what it took the id for once it has sent its request, or behind its end.
#[cfg(target_os = "linux")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_act_sends_nothing_until_it_has_said_what_it_takes_an_id_for() {
    use std::io::{BufRead as _, Write as _};
    let state = private_dir();
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let folder = checkout_in(scratch.path())[0].clone();
    let host = Scripted::answering(Value::Null);
    let own = host_runtime::wire_digest().to_owned();
    let (stop, running) = host.serve(&root, Some(own)).await;
    let id = listed_name(&root);
    let alone = vec!["--workspace", &id, "--operator", OPERATOR];
    let with_folder = [&alone[..], &["--directory", folder.to_str().unwrap()]].concat();
    for (args, words) in [
        (alone, ALONE.to_owned()),
        (with_folder, beside(&listed_name(&folder))),
    ] {
        host.requests.lock().unwrap().clear();
        let (reader, mut writer) = std::io::pipe().expect("a pipe");
        let room = rustix::pipe::fcntl_getpipe_size(&writer).expect("the pipe's room");
        writer.write_all(&vec![b'\n'; room]).expect("a full pipe");
        let mut command = workspace_command(&root, "delete-memory", &args);
        let mut act = (command.stdout(std::process::Stdio::null()).stderr(writer))
            .spawn()
            .expect("eidnara-host spawns");
        drop(command);
        // An act that sends first has sent by then; of one that does not, no length of the wait makes a failure.
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let sent = host.requests.lock().unwrap().len();
        let said = tokio::task::spawn_blocking(move || {
            let lines = std::io::BufReader::new(reader).lines().map(Result::unwrap);
            Vec::from_iter(lines.filter(|line| !line.is_empty()))
        });
        let said = said.await.unwrap();
        act.wait().expect("the act ends");
        assert_eq!((sent, said.len()), (0, 2), "{said:?}");
        assert_eq!(said[0], format!("eidnara-host workspace: {words}"));
        assert_eq!(host.requests.lock().unwrap().len(), 1, "the act's request");
    }
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}
