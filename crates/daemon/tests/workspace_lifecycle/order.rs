//! An order of an operator's import at the route (`kernel.project.import`, `docs/host-wire-protocol.md`, Section 7.26):
//! what the daemon refuses of it, what it compares ahead of its first write, and the commits that it makes, one for each
//! revision. A handler in the test's process answers them, but for the file of two runs, which the command sends to the
//! fixture daemon.

use std::path::Path;

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{route_identity, route_request};
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use super::export::*;
use super::files::{send_as, start};
use super::import::{ADA, NAMED, because, done, import_in, opened, roots, whole};
use super::route::write;
use super::scene::*;
use super::show::stored;
use super::support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, state_kind};
use super::workspaces::rows;

const METHOD: &str = "kernel.project.import";

/// The order that stores `lines`, lines of a file, in the project of `daemon`, with alice named `ada` and bob `bob`.
fn order(daemon: &KernelDaemon, lines: &[String], check: bool) -> Value {
    order_for((daemon.project(), SESSION), lines, check)
}

/// [`order`] for the project at `project`, over a route of `session`.
fn order_for((project, session): (&Path, &str), lines: &[String], check: bool) -> Value {
    let mut order = route_request(METHOD, session, project);
    let rows: Vec<Value> = (lines.iter())
        .map(|line| serde_json::from_str(line).expect("a line"))
        .collect();
    (order["operator_id"], order["lines"]) = (json!(OPERATOR), json!(rows));
    order["people"] = json!({ALICE: "ada", BOB: "bob"});
    (order["drops_unnamed_authors"], order["check"]) = (json!(false), json!(check));
    order
}

fn with(mut order: Value, member: &str, value: Value) -> Value {
    order[member] = value;
    order
}

/// A daemon whose own route is the operator's command's, which names nobody.
async fn served(project_config: Option<Value>) -> KernelDaemon {
    KernelDaemon::start_with(StartOptions {
        harness: "cli".to_owned(),
        project_config,
        ..StartOptions::default()
    })
    .await
}

/// A further route of the daemon's, of `harness` and for `principal`, in a session of its own that is named by the
/// channel's number, and for its project by the spelling `root`.
async fn bound(
    daemon: &KernelDaemon,
    channel: u16,
    (harness, principal): (&str, Option<&str>),
    root: &Path,
) -> RouteHandle {
    let route = RouteHandle { channel, epoch: 1 };
    let mut identity = route_identity(root, harness, &channel.to_string());
    identity.principal = principal.map(str::to_owned);
    let opened = daemon.handler().bind(route, identity).await;
    assert!(matches!(opened, BindOutcome::Accept));
    route
}

/// The author of `line`, a file's line.
fn by(line: &str, author: &str) -> String {
    let line = line.strip_suffix('}').unwrap();
    format!("{line},\"author\":\"{author}\"}}")
}

/// An order holds its five members and no other, each in its type. On a route whose memory is off it is refused as a
/// commit is, whatever its body, and the operator's route takes it there. One on a route that names a person, one with
/// no operator or a long one, and one that gives a person no name, a long one, one with a NUL or one that the scan
/// takes for a secret are refused as invalid
/// input; one under another spelling of the root than the resolved one as a mismatch; and one for an archived project,
/// one with a line that no export writes and one that holds an id twice by the
/// comparison's word. No row of the store changes behind any of them.
///
/// Rejects an order that is read ahead of the route's switch, one that takes its author from the route, a name that no
/// route takes stored as an author, a write into an archived project, and a line that is stored where its order is
/// none.
#[tokio::test]
async fn an_order_is_refused_by_its_body_its_route_and_its_lines() {
    let daemon = served(Some(json!({"memory": {"enabled": false}}))).await;
    let lines = [line("one", 1, "", "live", "")];
    let whole = order(&daemon, &lines, false);
    let project = daemon.project();
    let plugins = bound(&daemon, 11, ("test", None), project).await;
    let link = daemon.data_home().join("link");
    std::os::unix::fs::symlink(project, &link).unwrap();
    let before = rows(daemon.data_home());

    let mut less = whole.clone();
    less.as_object_mut().unwrap().remove("check");
    for untaken in [
        less,
        with(whole.clone(), "file", json!("")),
        with(whole.clone(), "lines", json!("")),
        with(whole.clone(), "people", json!([])),
        with(whole.clone(), "check", json!("no")),
    ] {
        let refused = daemon.outcome(untaken.clone()).await;
        assert!(
            matches!(&refused, PreparedOutcome::Error { code, .. } if *code == "invalid_params"),
            "{untaken} was taken"
        );
    }
    let invalid = |reason: &str| json!({"state": {"kind": "invalid", "reason": reason}});
    let off = invalid("admission_policy");
    let theirs = with(whole.clone(), "session_id", json!("11"));
    assert_eq!(daemon.call_on(plugins, theirs.clone()).await, off);
    let unread = with(theirs, "lines", json!(""));
    assert_eq!(daemon.call_on(plugins, unread).await, off);
    let input = invalid("invalid_input");
    let counted = json!({"state": {"kind": "available"}, "stored": 0, "authors_dropped": 0});
    assert_eq!(daemon.call(order(&daemon, &lines, true)).await, counted);
    let unnamed = [json!(""), json!("  "), json!("o".repeat(513))];
    for operator in unnamed {
        let order = with(whole.clone(), "operator_id", operator);
        assert_eq!(daemon.call(order).await, input);
    }
    // Put together here, so that no scan of this file finds a secret.
    let flagged = ["AKIA", "Q7RSTUVWXYZ23456"].concat();
    for name in ["", &"n".repeat(257), "a\0b", &flagged] {
        let order = with(whole.clone(), "people", json!({ALICE: name}));
        assert_eq!(daemon.call(order).await, input, "{name:?}");
    }
    // A route that names a person, and one that was opened by another spelling of the root.
    let hers = bound(&daemon, 12, ("cli", Some("ada")), project).await;
    let asked = with(whole.clone(), "session_id", json!("12"));
    assert_eq!(daemon.call_on(hers, asked).await, input);
    let linked = bound(&daemon, 13, ("cli", None), &link).await;
    let spelled = with(whole.clone(), "session_id", json!("13"));
    let spelled = with(spelled, "project_root", json!(link));
    let mismatch = invalid("project_mismatch");
    assert_eq!(daemon.call_on(linked, spelled).await, mismatch);

    let refused = |reason: &str| {
        let refused = json!({"reason": reason, "lines": []});
        json!({"state": {"kind": "available"}, "stored": 0, "authors_dropped": 0, "refused": refused})
    };
    let formless = refused("another_form");
    let one = &lines[0];
    let twice = [one.clone(), one.replace("\"one\"", "\"two\"")];
    let other = [one.clone(), one.replace("dec-one", "dec-two")];
    for unwritten in [
        &[one.replace("\"revision\":1", "\"revision\":-1")][..],
        &[one.replace("\"assistant\"", "\"zebrine\"")],
        &[one.replace("\"normal\"", "\"secret\"")],
        &[one.replace("\"DECISION\"", "\" \"")],
        &[by(one, "ada")],
        &twice,
        &other,
    ] {
        let order = order(&daemon, unwritten, false);
        assert_eq!(daemon.call(order).await, formless, "{unwritten:?}");
    }
    let archive = json!({"op": "archive_project", "operator_id": OPERATOR, "archived": true});
    write(&daemon, "archive", vec![archive]).await;
    let archived = daemon.call(whole).await;
    assert_eq!(archived, refused("archived"));
    let decisions = "SELECT count(*) FROM decisions WHERE object_id IN ('one','two')";
    assert_eq!(count(daemon.data_home(), decisions), 0);
    let behind = rows(daemon.data_home());
    assert!(before["decisions"] == behind["decisions"]);
    daemon.shutdown().await;
}

/// An order that only checks compares and writes nothing, to the row. The same order then stores each line that the
/// project lacks as one commit, the retirement behind its line as a further one, and the log names the operator with
/// each. A correction of a memory of another lineage than the memory tool's keeps the author whom the order names for
/// it, a memory that is kept for one person stands under that person, and the key and the digest of a line's commit
/// are those that an earlier build's import gave it, worked by `sha256sum`. The order sent again stores nothing and
/// makes no commit.
///
/// Rejects a check that writes, two revisions in one commit, a commit in another name than the one that the order
/// gives its line, a correction that loses its author, and a key that changes from build to build, behind which a line
/// that a mark hides would be stored as a new one.
#[tokio::test]
async fn an_order_stores_one_revision_a_commit_under_the_name_that_it_gives() {
    let daemon = served(None).await;
    let typed = |line: String| line.replacen("\"eidnara_memory\"", "\"memory_capture\"", 1);
    let mut one: Value = serde_json::from_str(&line("one", 1, "", "live", "")).unwrap();
    for (member, value) in [
        ("summary", "S"),
        ("author", ALICE),
        ("rationale", "R"),
        ("sensitivity", "sensitive"),
        ("source_kind", "model"),
    ] {
        one[member] = json!(value);
    }
    let one: portable_gateway::Revision = serde_json::from_value(one).unwrap();
    let lines = [
        serde_json::to_string(&one).unwrap(),
        by(&typed(line("typed", 1, "", "corrected", "")), ALICE),
        by(&typed(line("typed2", 2, "typed", "retired", "")), BOB),
        line("hers", 1, "", "live", ALICE),
    ];
    let before = rows(daemon.data_home());
    let counted = |stored: usize| json!({"state": {"kind": "available"}, "stored": stored, "authors_dropped": 0});
    assert_eq!(daemon.call(order(&daemon, &lines, true)).await, counted(0));
    assert!(rows(daemon.data_home()) == before, "a check wrote");
    assert_eq!(daemon.call(order(&daemon, &lines, false)).await, counted(4));
    let root = daemon.data_home();
    let commits = "SELECT count(*) FROM commit_log WHERE cause='workspace_import'";
    let operators = format!("{commits} AND actor='{OPERATOR}'");
    assert_eq!([count(root, commits), count(root, &operators)], [5, 5]);
    let keyed = "SELECT count(*) FROM commit_log WHERE operation_key LIKE
                 '%:import-761d72fe988beb06effd0900e06f7335e8767aa5d1550b96eb3a780e59cc40d5'
                 AND request_digest='4069950f965cd26df93c0cf808e88437ab2beba7e2568220f906073fce3ed80a'";
    assert_eq!(count(root, keyed), 1);
    let export = route_request("kernel.project.export", SESSION, daemon.project());
    let carried = daemon.call(export).await;
    let names = |row: &Value| {
        let term = |member: &str| row[member].as_str().unwrap_or("-").to_owned();
        [
            term("object_id"),
            term("state"),
            term("author"),
            term("own"),
        ]
    };
    let carried: Vec<[String; 4]> = carried["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(names)
        .collect();
    let (ada, bob) = (ADA, BOB);
    let expected = [
        ["one", "live", ada, "-"],
        ["typed", "corrected", ada, "-"],
        ["typed2", "retired", bob, "-"],
        ["hers", "live", ada, ada],
    ];
    assert_eq!(carried, expected.map(|row| row.map(str::to_owned)));
    let tip = daemon.tip();
    assert_eq!(daemon.call(order(&daemon, &lines, false)).await, counted(4));
    assert_eq!(daemon.tip(), tip);
    daemon.shutdown().await;
}

/// An order of 300 lines whose request is cancelled once three of them stand makes no further commit: each line that
/// stands is whole, with its row, its admission and its commit, and the others have none. The same order sent again
/// stores the rest and none of the first a second time.
///
/// Rejects an order that goes on behind its cancel, a line that stands in part, and a line stored twice.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_order_that_is_cut_leaves_whole_commits_and_goes_on_when_it_is_sent_again() {
    let daemon = served(None).await;
    let root = daemon.data_home().to_owned();
    let lines: Vec<String> = (0..300)
        .map(|at| line(&format!("cut{at:03}"), 1, "", "live", ""))
        .collect();
    let of = |table: &str, id: &str| format!("SELECT count(*) FROM {table} WHERE {id} LIKE 'cut%'");
    let standing = of("decisions", "object_id");
    let cancel = CancellationToken::new();
    let watcher = std::thread::spawn({
        let (root, cancel, standing) = (root.clone(), cancel.clone(), standing.clone());
        move || {
            while count(&root, &standing) < 3 {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            cancel.cancel();
        }
    });
    daemon
        .outcome_cancellable(order(&daemon, &lines, false), cancel)
        .await;
    watcher.join().unwrap();
    let stood = count(&root, &standing);
    assert!((3..300).contains(&stood), "{stood}");
    let commits = "SELECT count(*) FROM commit_log WHERE cause='workspace_import'";
    let whole = [
        count(&root, &of("object_registry", "object_id")),
        count(&root, &of("admission_decisions", "subject_object_id")),
        count(&root, commits),
    ];
    assert_eq!(whole, [stood; 3]);
    let again = daemon.call(order(&daemon, &lines, false)).await;
    assert_eq!(
        (state_kind(&again), &again["stored"]),
        ("available", &json!(300))
    );
    assert_eq!([count(&root, &standing), count(&root, commits)], [300, 300]);
    daemon.shutdown().await;
}

/// A file of two runs is compared, and its first run is stored. The workspace is then archived, and the second run is
/// refused with no row changed. Once the archive has ended, the import of the same file stores the second line and
/// makes no second commit for the first.
///
/// Rejects a run that is stored behind a change that its comparison would refuse, and a line that is stored twice.
#[tokio::test]
async fn an_import_goes_on_behind_a_run_that_the_workspace_refused_since_the_comparison() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let project = unmapped_root(SUBJECT);
    let lines = [wide("first"), wide("second")];
    let counted = |stored: usize| json!({"state": {"kind": "available"}, "stored": stored, "authors_dropped": 0});
    let run = |line: &String, check: bool| {
        // The fixture's routes are of the session `operator`.
        let order = order_for((&project, "operator"), std::slice::from_ref(line), check);
        send_as(&daemon, &project, None, order)
    };
    for line in &lines {
        assert_eq!(run(line, true).await, counted(0));
    }
    assert_eq!(run(&lines[0], false).await, counted(1));
    set(&roots.to, "archive", &NAMED);
    let before = stored(&roots.to);
    let mut refused = counted(0);
    refused["refused"] = json!({"reason": "archived", "lines": []});
    assert_eq!(run(&lines[1], false).await, refused);
    assert_eq!(stored(&roots.to), before);
    set(&roots.to, "restore", &NAMED);
    std::fs::write(&roots.file, whole(&lines)).unwrap();
    assert_eq!(import_in(&roots.to, &roots.file, &[]), done([2, 2, 0], 0));
    let commits = "SELECT count(*) FROM commit_log WHERE cause='workspace_import'";
    assert_eq!(count(&roots.to, commits), 2);
    daemon.shutdown();
}

/// A line of a file that is wide enough for two of them to be two runs.
fn wide(id: &str) -> String {
    let summary = json!(prose(id, 12)).to_string();
    let wide = json!("w".repeat(520_000)).to_string();
    line(id, 1, "", "live", "").replacen(&summary, &wide, 1)
}

/// A file whose two lines one request does not hold goes to the daemon as two runs. Where the workspace holds the
/// second line's memory with another text, the import is refused with nothing written: the store is as it was, to the
/// row, though the first run's line is one that it would take. With that memory gone from the file's way the import
/// stores both lines, and a second run finds them.
///
/// Rejects an import that stores the first run ahead of the comparison of the second.
#[tokio::test]
async fn a_file_of_two_runs_is_compared_whole_ahead_of_its_first_write() {
    let roots = roots();
    let daemon = opened(start(&roots.to)).await;
    let project = unmapped_root(SUBJECT);
    let theirs = vec![insert("second", "another text")];
    super::delete::put(&daemon, &project, "theirs", theirs).await;
    let import = |lines: &[String]| {
        std::fs::write(&roots.file, whole(lines)).unwrap();
        import_in(&roots.to, &roots.file, &[])
    };
    let before = stored(&roots.to);
    let unlike = because("the workspace holds a memory of the file with another text");
    assert_eq!(import(&[wide("first"), wide("second")]), unlike);
    assert_eq!(stored(&roots.to), before);
    let fits = [wide("first"), wide("third")];
    assert_eq!(import(&fits), done([2, 2, 0], 0));
    let behind = stored(&roots.to);
    assert_eq!(import(&fits), done([2, 2, 0], 0));
    assert_eq!(stored(&roots.to), behind);
    daemon.shutdown();
}
