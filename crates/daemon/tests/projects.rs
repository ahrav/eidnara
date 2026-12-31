//! The read behind `eidnara projects` (`host.projects`, `docs/host-wire-protocol.md`, Section 7.24): what the daemon says
//! of each project that the stores of its data root hold, and that it writes nothing.
//!
//! The expected objects are written by hand from what each test put in. Every path, text and name is made up.

#![cfg(unix)]

mod support;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{MEMORY_DOMAIN, read_request, route_identity, sha256_hex};
use host_runtime::{BindOutcome, CompositeComponent as _, PrimaryComponent as _, RouteHandle};
use rusqlite::Connection;
use serde_json::{Value, json};
use support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, retire_decision,
};

/// The one route of these tests but for the daemon's own: each bind takes the place of the one before it.
const ROUTE: RouteHandle = RouteHandle {
    channel: 21,
    epoch: 1,
};

/// Opens the route as the session `session` of `harness` at `root`.
async fn open(
    daemon: &KernelDaemon,
    root: &Path,
    session: &str,
    harness: &str,
    principal: Option<&str>,
) {
    let mut identity = route_identity(root, harness, session);
    identity.principal = principal.map(str::to_owned);
    let bound = daemon.handler().bind(ROUTE, identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
}

/// A pass of `session`, behind which the store keeps the root of the route.
async fn pass(daemon: &KernelDaemon, session: &str) {
    let message = json!({"mid": "m1", "ordinal": 1, "ck": {"role": "user",
        "content": [{"kind": {"type": "text", "text": "a made-up message"}}],
        "meta": {"harness_id": "m1"}}});
    let request = json!({
        "method": "transform", "kind": "transform", "boundary": null, "base_revision": "r1",
        "serializer_profile": "owned-llmrunner", "session_id": session, "render_config": "made-up",
        "usage": {"current_total_input_tokens": 10, "context_limit_tokens": 100_000},
        "messages": [message],
    });
    let passed = daemon.call_on(ROUTE, request).await;
    assert_eq!(passed["committed"], true, "{passed}");
}

fn insert(id: &str) -> Value {
    json!({"op": "insert_decision", "spec": {
        "decision_id": id, "object_id": id, "domain_id": MEMORY_DOMAIN, "decision_kind": "memory",
        "payload": {"summary": format!("made-up text of {id}"), "rationale": "made up"},
        "source_id": "eidnara_memory", "source_revision": 1,
    }})
}

/// The operations that store the memories `of-0`, `of-1` and so on.
fn memories(of: &str, count: usize) -> Vec<Value> {
    (0..count).map(|at| insert(&format!("{of}-{at}"))).collect()
}

/// The same, each kept for the principal of the route that commits them.
fn own(of: &str, count: usize) -> Vec<Value> {
    let mut own = memories(of, count);
    for row in &mut own {
        row["spec"]["principal_only"] = json!(true);
    }
    own
}

/// Commits `operations` as `session`, under a key of its own for each `key`.
async fn commit(
    daemon: &KernelDaemon,
    root: &Path,
    session: &str,
    key: &str,
    operations: Vec<Value>,
) {
    let mut request = commit_request(root, key, key, operations);
    request["session_id"] = json!(session);
    let answer = daemon.call_on(ROUTE, request).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
}

/// Hands `count` messages of `session` in, which wait from then on.
async fn wait(daemon: &KernelDaemon, session: &str, count: usize) {
    let messages: Vec<Value> = (0..count)
        .map(|at| json!({"id": format!("w{at}"), "role": "user", "text": format!("Made-up rule {at}.")}))
        .collect();
    let request = json!({"method": "memory.capture", "session_id": session, "messages": messages});
    let offered = daemon.call_on(ROUTE, request).await;
    assert_eq!(
        offered["jobs"].as_array().map(Vec::len),
        Some(count),
        "{offered}"
    );
}

/// The daemon's answer: the objects, and how many projects it left out.
async fn listed(daemon: &KernelDaemon) -> Option<(Vec<Value>, usize)> {
    let deadline = Instant::now() + Duration::from_secs(30);
    let list = daemon.handler().projects(deadline).await?;
    let objects = list
        .projects
        .iter()
        .map(|project| serde_json::to_value(project).unwrap());
    Some((objects.collect(), list.more))
}

fn digest(root: &Path) -> String {
    sha256_hex(root.to_str().unwrap().as_bytes())
}

fn in_digest_order(mut objects: Vec<Value>) -> Vec<Value> {
    objects.sort_by_key(|object| object["digest"].as_str().unwrap().to_owned());
    objects
}

fn at_path(root: &Path, directory: &str, memories: usize, waiting: Value) -> Value {
    json!({"digest": digest(root), "path": root, "directory": directory, "memories": memories,
        "waiting": waiting})
}

fn memory_path(daemon: &KernelDaemon) -> String {
    let path = daemon.memory_store().unwrap().with_conn_for_test(|conn| {
        conn.query_row("SELECT file FROM pragma_database_list", [], |row| {
            row.get(0)
        })
    });
    path.unwrap()
}

fn home(daemon: &KernelDaemon) -> PathBuf {
    std::fs::canonicalize(daemon.data_home()).unwrap()
}

/// Thirteen roots with one session each, none of them open at the read: two whose directories are gone, a project that
/// was moved with the directory above it, which left a link, a folder below a root, and two roots of one repository, as from a host and
/// a container. A plain file stands where one of the directories stood.
///
/// Rejects a list of the roots with an open session, a count on one principal's route, one without the rejected rows
/// or with the retired ones, a queue of a principal that is shown as a project of its own, an answer that holds a
/// text, a session's id or a principal's name, and one that resolves the stored path again, by which the moved project
/// would lose its path or be said to stand where a session reaches another one.
#[tokio::test]
async fn each_project_of_the_data_root_is_one_object_whoever_has_a_session_open() {
    let daemon = KernelDaemon::start().await;
    let base = home(&daemon);
    let mut expected = Vec::new();
    for (at, name) in [
        "plain",
        "busy",
        "busy/folder",
        "old/app",
        "new/app",
        "gone",
        "repo",
        "workspace",
        "h",
        "i",
        "j",
        "k",
        "spelled \u{fffd}\u{1b}[2K",
    ]
    .iter()
    .enumerate()
    {
        let root = base.join(name);
        std::fs::create_dir_all(&root).unwrap();
        let session = format!("made-up-session-{at}");
        open(&daemon, &root, &session, "pi", None).await;
        pass(&daemon, &session).await;
        let count = if *name == "new/app" { 0 } else { at + 1 };
        if count > 0 {
            commit(&daemon, &root, &session, name, memories(name, count)).await;
        }
        let is_gone = ["old/app", "gone"].contains(name);
        if is_gone {
            std::fs::remove_dir(&root).unwrap();
        }
        let (stands, waiting) = (if is_gone { "absent" } else { "present" }, json!({}));
        expected.push(at_path(&root, stands, count, waiting));
    }
    std::fs::remove_dir(base.join("old")).unwrap();
    std::os::unix::fs::symlink(base.join("new"), base.join("old")).unwrap();
    std::fs::write(base.join("gone"), "made up").unwrap();
    // Of the two memories of `busy` one is rejected and one quarantined. A retired one goes from the stored count and is
    // counted apart, with its text, as `retired`; alice keeps two of her own and boris one.
    let busy = base.join("busy");
    open(&daemon, &busy, "made-up-session-1", "pi", None).await;
    let mark =
        |id: &str, event: &str| json!({"op": "disposition", "object_id": id, "event": event});
    let marks = vec![
        mark("busy-0", "explicit_reject"),
        mark("busy-1", "quarantine"),
        insert("retired"),
    ];
    commit(&daemon, &busy, "made-up-session-1", "reject", marks).await;
    commit(
        &daemon,
        &busy,
        "made-up-session-1",
        "retire",
        vec![retire_decision("retired")],
    )
    .await;
    wait(&daemon, "made-up-session-1", 2).await;
    open(&daemon, &busy, "of-opencode", "opencode", None).await;
    wait(&daemon, "of-opencode", 1).await;
    open(&daemon, &busy, "of-alice", "pi", Some("alice")).await;
    wait(&daemon, "of-alice", 3).await;
    commit(&daemon, &busy, "of-alice", "hers", own("hers", 2)).await;
    open(&daemon, &busy, "of-boris", "cli", Some("boris")).await;
    wait(&daemon, "of-boris", 1).await;
    commit(&daemon, &busy, "of-boris", "his", own("his", 1)).await;
    let waiting = json!({"cli": 1, "opencode": 1, "pi": 5});
    expected[1] = at_path(&busy, "present", 5, waiting);
    expected[1]["retired"] = json!(1);
    // A session elsewhere is the only one that is open.
    open(&daemon, &base.join("plain"), SESSION, "pi", None).await;

    assert_eq!(listed(&daemon).await, Some((in_digest_order(expected), 0)));

    // An empty directory at the path that is gone reaches its memories again.
    let gone = base.join("gone");
    std::fs::remove_file(&gone).unwrap();
    std::fs::create_dir(&gone).unwrap();
    open(&daemon, &gone, SESSION, "pi", None).await;
    let read = read_request(&gone, SESSION, "explicit_search", None);
    let read = daemon.call_on(ROUTE, read).await;
    assert_eq!(read["rows"].as_array().map(Vec::len), Some(6), "{read}");
    daemon.shutdown().await;
}

/// The store of another machine: none of its five directories ever stood on this one.
#[tokio::test]
async fn a_store_from_another_machine_lists_its_projects_with_every_directory_gone() {
    let daemon = KernelDaemon::start().await;
    let mut expected = Vec::new();
    for at in 0..5 {
        let root = PathBuf::from(format!("/made-up-home/another/project-{at}"));
        let session = format!("made-up-session-{at}");
        open(&daemon, &root, &session, "opencode", None).await;
        pass(&daemon, &session).await;
        commit(&daemon, &root, &session, &session, memories(&session, 31)).await;
        wait(&daemon, &session, 4).await;
        expected.push(at_path(&root, "absent", 31, json!({"opencode": 4})));
    }
    assert_eq!(listed(&daemon).await, Some((in_digest_order(expected), 0)));
    daemon.shutdown().await;
}

/// A root whose session row an earlier build's open pruned, one that only a tool's route wrote to, which never had a
/// row, one that holds one principal's memory alone, and one of which nothing but messages that wait is stored. A root
/// whose one memory was retired, as an agent's archive retires it, and which holds a row of another domain, is a project
/// of the list for as long as the store keeps the retired memory's text: it is counted apart, as `retired`, and no
/// longer once an erase has taken the text.
///
/// An earlier build pruned an idle session's row by the times alone and kept the session's state. This build's open keeps
/// the row beside that state, so the test takes the row out as that build left the store.
///
/// No session is open behind the restart. What was typed in OpenCode beside the stored memories, a correction of one as it
/// can be, is still counted for its harness.
///
/// Rejects a join from the session roots, which loses the first four, a list of the scopes, which shows the erased
/// one, a count that takes the retired memory for a stored one of `memories`, and a list without the project whose
/// only memory an archive retired, whose text the store still holds.
#[tokio::test]
async fn a_project_without_a_path_is_named_by_its_digest() {
    let daemon = KernelDaemon::start().await;
    let base = home(&daemon);
    let names = ["pruned", "tool", "kept", "ended", "recent", "queued"];
    let [pruned, tool, kept, ended, recent, queued] = names.map(|name| base.join(name));
    for root in [&pruned, &tool, &kept, &ended, &recent, &queued] {
        std::fs::create_dir(root).unwrap();
    }
    open(&daemon, &pruned, "old", "opencode", None).await;
    pass(&daemon, "old").await;
    commit(&daemon, &pruned, "old", "old", memories("old", 2)).await;
    wait(&daemon, "old", 1).await;
    open(&daemon, &kept, "of-carol", "cli", Some("carol")).await;
    commit(&daemon, &kept, "of-carol", "kept", own("kept", 1)).await;
    open(&daemon, &ended, "ended", "cli", None).await;
    let mut other = insert("other");
    other["spec"]["domain_id"] = json!("a-callers-own");
    commit(
        &daemon,
        &ended,
        "ended",
        "ended",
        vec![insert("ended"), other],
    )
    .await;
    commit(
        &daemon,
        &ended,
        "ended",
        "end",
        vec![retire_decision("ended")],
    )
    .await;
    open(&daemon, &tool, "of-the-tool", "cli", None).await;
    commit(&daemon, &tool, "of-the-tool", "tool", memories("tool", 3)).await;
    open(&daemon, &queued, "queued", "opencode", None).await;
    wait(&daemon, "queued", 2).await;
    open(&daemon, &recent, "recent", "pi", None).await;
    pass(&daemon, "recent").await;
    let store = daemon.memory_store().unwrap();
    let pruned_rows = store.with_fenced_conn_for_test(|conn| {
        conn.execute(
            "DELETE FROM transform_session_roots WHERE session_id='old'",
            [],
        )
    });
    assert_eq!(pruned_rows.unwrap(), 1);
    drop(store);
    let daemon = KernelDaemon::start_in(daemon.shutdown_keeping_data().await, None).await;
    let without_path = |root: &Path, memories: usize, waiting: Value| json!({"digest": digest(root), "memories": memories, "waiting": waiting});
    let expected = vec![
        without_path(&pruned, 2, json!({"opencode": 1})),
        without_path(&tool, 3, json!({})),
        without_path(&kept, 1, json!({})),
        without_path(&queued, 0, json!({"opencode": 2})),
        at_path(&recent, "present", 0, json!({})),
    ];
    let retired = json!({"digest": digest(&ended), "memories": 0, "retired": 1, "waiting": {}});
    let with_retired = [expected.clone(), vec![retired]].concat();
    assert_eq!(
        listed(&daemon).await,
        Some((in_digest_order(with_retired), 0))
    );
    // The operator's erase takes the text, and with it the project's place in the list.
    open(&daemon, &ended, "ended", "cli", None).await;
    let erase = json!({"op": "erase_decision", "object_id": "ended", "operator_id": "made-up"});
    commit(&daemon, &ended, "ended", "erase", vec![erase]).await;
    assert_eq!(listed(&daemon).await, Some((in_digest_order(expected), 0)));
    daemon.shutdown().await;
}

/// A pass on a route that names a person leaves the person's mark in the store beside the row of the root. The root is
/// one project, with what waits for that person, and no part of the answer holds the person's term.
///
/// Rejects a read that takes each stored root value for a root, by which the project is listed a second time, as gone
/// and with the person's term in its path.
#[tokio::test]
async fn the_mark_of_a_person_on_a_root_is_no_project() {
    let daemon = KernelDaemon::start().await;
    let root = home(&daemon).join("marked");
    std::fs::create_dir(&root).unwrap();
    open(&daemon, &root, "of-dana", "pi", Some("dana")).await;
    pass(&daemon, "of-dana").await;
    wait(&daemon, "of-dana", 2).await;
    let (objects, more) = listed(&daemon).await.unwrap();
    let answer = serde_json::to_string(&objects).unwrap();
    let expected = at_path(&root, "present", 0, json!({"pi": 2}));
    assert_eq!((objects, more), (vec![expected], 0));
    assert!(!answer.contains("principal:"), "{answer}");
    daemon.shutdown().await;
}

/// 258 projects answer 256 and two left out, whichever store holds them. The two that hold something, a memory in the
/// Kernel's store alone and a message that waits, are among the 256 whatever their digests, and of the 256 with a
/// session root alone the last two by digest are left out. The answer is in the digests' order.
///
/// The two projects are given names whose digests stand behind every root's, so a list of the first 256 by digest,
/// which shows 256 roots with nothing stored and leaves both out, is rejected.
#[tokio::test]
async fn projects_past_256_are_counted_and_those_that_hold_something_are_shown() {
    let daemon = KernelDaemon::start().await;
    let roots: Vec<String> = (0..256).map(|at| format!("/made-up/{at}")).collect();
    let store = daemon.memory_store().unwrap();
    let written = store.with_fenced_conn_for_test(|conn| {
        let row = "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES(?1,?1,1)";
        let mut statement = conn.prepare(row)?;
        roots.iter().try_for_each(|root| statement.execute([root]).map(drop))
    });
    written.unwrap();
    let mut digests: Vec<String> = roots.iter().map(|root| digest(Path::new(root))).collect();
    digests.sort();
    let behind_every_root = |name: &str| {
        let named = |at: usize| home(&daemon).join(format!("{name}-{at}"));
        (0..)
            .map(named)
            .find(|root| digest(root) > digests[255])
            .unwrap()
    };
    // One of the 258 stands in the Kernel's store alone, and one has nothing but a message that waits.
    let tool = behind_every_root("tool");
    open(&daemon, &tool, "of-the-tool", "cli", None).await;
    commit(&daemon, &tool, "of-the-tool", "tool", memories("tool", 1)).await;
    let queued = behind_every_root("queued");
    open(&daemon, &queued, "queued", "opencode", None).await;
    wait(&daemon, "queued", 1).await;
    let mut expected = digests[..254].to_vec();
    expected.extend([digest(&tool), digest(&queued)]);
    expected.sort();

    let (objects, more) = listed(&daemon).await.unwrap();
    let shown: Vec<&str> = objects
        .iter()
        .map(|object| object["digest"].as_str().unwrap())
        .collect();
    assert_eq!(shown, expected);
    assert_eq!(more, 2);
    daemon.shutdown().await;
}

/// Both stores are read and neither is written: a connection of the test's own sees no commit of another one behind the
/// read, and sees the one that follows. Rejects a look that settles or drops what waits.
#[tokio::test]
async fn the_read_writes_to_no_store() {
    let daemon = KernelDaemon::start().await;
    let root = home(&daemon).join("busy");
    open(&daemon, &root, "waits", "pi", None).await;
    pass(&daemon, "waits").await;
    wait(&daemon, "waits", 2).await;
    commit(&daemon, &root, "waits", "one", memories("one", 1)).await;
    let memory_path = memory_path(&daemon);
    let kernel_path = daemon.store().db_path_for_test().to_owned();
    let watched =
        [Connection::open(memory_path), Connection::open(kernel_path)].map(Result::unwrap);
    let versions = || {
        watched.each_ref().map(|conn| {
            conn.query_row("PRAGMA data_version", [], |row| row.get::<_, i64>(0))
                .unwrap()
        })
    };
    // The pass writes its trace from a job of its own, behind its answer.
    let traced = || {
        let traced = "SELECT COUNT(*) FROM pass_trace WHERE last_completed_at_ms>0";
        watched[0]
            .query_row(traced, [], |row| row.get::<_, i64>(0))
            .unwrap()
            == 1
    };
    let mut before = versions();
    let still = async {
        loop {
            tokio::time::sleep(Duration::from_millis(100)).await;
            // Asked first, so that versions which stand still are of behind the trace.
            let is_traced = traced();
            let now = versions();
            if is_traced && now == before {
                break;
            }
            before = now;
        }
    };
    let still = tokio::time::timeout(Duration::from_secs(30), still).await;
    still.expect("the stores stand still behind the pass");
    assert!(listed(&daemon).await.is_some());
    assert_eq!(versions(), before);
    commit(&daemon, &root, "waits", "two", memories("two", 1)).await;
    wait(&daemon, "waits", 3).await;
    let behind = versions();
    assert!(
        behind[0] != before[0] && behind[1] != before[1],
        "{before:?} {behind:?}"
    );
    daemon.shutdown().await;
}

/// Holds a store until what it is given returns.
type Hold<'a> = &'a (dyn Fn(&dyn Fn()) + Sync);

/// No list, and so no count that a person could take for the whole: where either store's read is held past the deadline,
/// with the Memory Store alone closed, and with both. The Kernel's store alone is closed in
/// `a_kernel_file_this_build_cannot_read_leaves_the_kernel_unavailable` of `kernel_routes.rs`.
#[tokio::test(flavor = "multi_thread")]
async fn there_is_no_list_where_a_store_cannot_be_read_in_time() {
    let daemon = KernelDaemon::start().await;
    let root = home(&daemon).join("one");
    open(&daemon, &root, SESSION, "pi", None).await;
    commit(&daemon, &root, SESSION, "one", memories("one", 1)).await;
    assert!(listed(&daemon).await.is_some());
    assert!(daemon.handler().projects(Instant::now()).await.is_none());
    // Each store's own read ends by the deadline, while the other store answers at once.
    let (kernel, memory) = (daemon.store(), daemon.memory_store().unwrap());
    let hold_kernel = |until_read: &dyn Fn()| kernel.with_readers_held_for_test(until_read);
    let hold_memory = |until_read: &dyn Fn()| {
        let held = memory.with_conn_for_test(|_| {
            until_read();
            Ok(())
        });
        held.unwrap();
    };
    let holds: [Hold; 2] = [&hold_kernel, &hold_memory];
    for hold in holds {
        let (held, release) = (std::sync::Barrier::new(2), std::sync::Barrier::new(2));
        std::thread::scope(|scope| {
            scope.spawn(|| {
                hold(&|| {
                    held.wait();
                    release.wait();
                });
            });
            held.wait();
            let short = Instant::now() + Duration::from_millis(100);
            // A read without that end waits for the store, and the test for it no longer than this.
            let read = daemon.handler().projects(short);
            let read = tokio::time::timeout(Duration::from_secs(20), read);
            let runtime = tokio::runtime::Handle::current();
            let list = tokio::task::block_in_place(|| runtime.block_on(read));
            release.wait();
            assert!(matches!(list, Ok(None)));
        });
    }
    drop(memory);

    assert!(listed(&daemon).await.is_some());
    // The Memory Store alone is not open.
    assert!(daemon.handler().take_memory_store_for_test().is_some());
    assert!(daemon.handler().kernel_store_for_test().is_some());
    assert_eq!(listed(&daemon).await, None);
    daemon.handler().shutdown().await.unwrap();
    assert_eq!(listed(&daemon).await, None);
}

/// A read whose caller is gone, as behind the host's bound, keeps its turn and stays a job of the stores until it ends. So
/// a client that asks again holds no second thread, and a stop waits for the store that the read holds.
///
/// The turn is the process's, and other tests of this file take it, so the test runs in a process of its own.
#[tokio::test(flavor = "multi_thread")]
async fn a_read_whose_caller_is_gone_keeps_its_turn_until_it_ends() {
    const CHILD: &str = "EIDNARA_TEST_PROJECTS_CALLER_GONE_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let test = stringify!(a_read_whose_caller_is_gone_keeps_its_turn_until_it_ends);
        support::user_tier_child::run_with_user_tier(test, CHILD, "{}");
        return;
    }
    let daemon = KernelDaemon::start().await;
    let kernel = daemon.store();
    let (held, release) = (std::sync::Barrier::new(2), std::sync::Barrier::new(2));
    let moment = Duration::from_millis(200);
    let far = Instant::now() + Duration::from_secs(60);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            kernel.with_readers_held_for_test(|| {
                held.wait();
                release.wait();
            });
        });
        held.wait();
        let left = async {
            let gone = tokio::time::timeout(moment, daemon.handler().projects(far)).await;
            // With its turn free, the read of a past deadline would end at once.
            let next = daemon.handler().projects(Instant::now());
            let next = tokio::time::timeout(moment, next).await;
            let jobs =
                tokio::time::timeout(moment, daemon::kernel_routes::store_jobs_ended()).await;
            (gone.is_err(), next.is_err(), jobs.is_err())
        };
        let runtime = tokio::runtime::Handle::current();
        let left = tokio::task::block_in_place(|| runtime.block_on(left));
        release.wait();
        assert_eq!(left, (true, true, true));
    });
    assert_eq!(listed(&daemon).await, Some((Vec::new(), 0)));
    daemon.shutdown().await;
}

fn is_pending<F: Future>(future: std::pin::Pin<&mut F>) -> bool {
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    future.poll(&mut context).is_pending()
}

/// A job that holds a blocking thread from when `started` answers until `release` is sent to.
struct HeldThread {
    started: tokio::sync::oneshot::Receiver<()>,
    release: std::sync::mpsc::Sender<()>,
}

impl HeldThread {
    fn queue() -> Self {
        let (starts, started) = tokio::sync::oneshot::channel();
        let (release, released) = std::sync::mpsc::channel();
        tokio::task::spawn_blocking(move || {
            let _ = starts.send(());
            let _ = released.recv();
        });
        Self { started, release }
    }
}

/// The look at the directories has the read's deadline and its turn. The runtime has one thread for the look and for the
/// stores' jobs, which takes them in the order in which they are queued. One job of this test holds it until the job of
/// the stores and a second one of the test are queued, so the look starts where the test lets it.
///
/// Rejects a look that goes on where nobody waits for it any more, and one without the turn, of which each request that
/// asks again would start a further one. The turn and the count of the stores' jobs are the process's, so the test runs in
/// a process of its own.
#[test]
fn a_look_that_starts_late_ends_and_one_without_a_caller_keeps_the_turn() {
    const CHILD: &str = "EIDNARA_TEST_PROJECTS_LATE_LOOK_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let test = stringify!(a_look_that_starts_late_ends_and_one_without_a_caller_keeps_the_turn);
        support::user_tier_child::run_with_user_tier(test, CHILD, "{}");
        return;
    }
    let mut runtime = tokio::runtime::Builder::new_multi_thread();
    let runtime = runtime
        .enable_all()
        .worker_threads(2)
        .max_blocking_threads(1);
    runtime.build().unwrap().block_on(async {
        let daemon = KernelDaemon::start().await;
        let root = home(&daemon).join("one");
        open(&daemon, &root, SESSION, "pi", None).await;
        commit(&daemon, &root, SESSION, "one", memories("one", 1)).await;
        assert!(listed(&daemon).await.is_some());

        for (is_caller_gone, bound) in [(false, 5), (true, 300)] {
            let first = HeldThread::queue();
            first.started.await.unwrap();
            let deadline = Instant::now() + Duration::from_secs(bound);
            let mut list = Box::pin(daemon.handler().projects(deadline));
            // Queues the job of the stores, which cannot run yet.
            assert!(is_pending(list.as_mut()));
            let second = HeldThread::queue();
            first.release.send(()).unwrap();
            second.started.await.unwrap();
            // The stores' job has ended, and what is queued from here on waits for the second job of the test.
            if is_caller_gone {
                // Takes what the stores gave and queues the look.
                assert!(is_pending(list.as_mut()));
                drop(list);
                let mut next = Box::pin(daemon.handler().projects(deadline));
                assert!(is_pending(next.as_mut()));
                // The next read waits for the turn: it has started no job of the stores.
                let jobs = daemon::kernel_routes::store_jobs_ended();
                let jobs = tokio::time::timeout(Duration::from_secs(1), jobs).await;
                second.release.send(()).unwrap();
                assert!(jobs.is_ok());
                assert!(next.await.is_some());
            } else if is_pending(list.as_mut()) {
                tokio::time::sleep_until(deadline.into()).await;
                second.release.send(()).unwrap();
                assert!(list.await.is_none());
            } else {
                // On a host this slow the stores' own job ended behind the deadline, and there is no look.
                assert!(Instant::now() >= deadline);
                second.release.send(()).unwrap();
            }
        }
        daemon.shutdown().await;
    });
}

/// The lines of the log `log` that name a read of the projects that failed.
fn failed_reads(log: &Path) -> usize {
    let text = std::fs::read_to_string(log).unwrap();
    text.matches("the data root's projects were not read")
        .count()
}

/// A read that fails gives no list, and the daemon's log says why, where the command sends its user. The daemon runs in a
/// child, whose standard error is read whole.
#[tokio::test]
async fn a_read_that_fails_gives_no_list_and_a_line_in_the_log() {
    const CHILD: &str = "EIDNARA_TEST_PROJECTS_FAILED_READ_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let test = stringify!(a_read_that_fails_gives_no_list_and_a_line_in_the_log);
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("log");
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test, "--nocapture"])
            .env(CHILD, &log)
            .stderr(std::fs::File::create(&log).unwrap())
            .status()
            .unwrap();
        let text = std::fs::read_to_string(&log).unwrap();
        assert!(
            child.success() && failed_reads(&log) == 4,
            "{child}: {text}"
        );
        return;
    }
    let daemon = KernelDaemon::start().await;
    let base = home(&daemon);
    for name in ["one", "two", "three"] {
        open(&daemon, &base.join(name), name, "cli", None).await;
        commit(&daemon, &base.join(name), name, name, memories(name, 1)).await;
    }
    // The projects of `names` hold their one memory live, and those of `ended` hold it retired with its text.
    let list = |names: &[&str], ended: &[&str]| {
        let live = |name| json!({"digest": digest(&base.join(name)), "memories": 1, "waiting": {}});
        let retired = |name| json!({"digest": digest(&base.join(name)), "memories": 0, "retired": 1, "waiting": {}});
        let objects = names.iter().map(live).chain(ended.iter().map(retired));
        Some((in_digest_order(objects.collect()), 0))
    };
    assert_eq!(listed(&daemon).await, list(&["one", "two", "three"], &[]));
    let raw = Connection::open(daemon.store().db_path_for_test()).unwrap();
    let row = |sql: &str| assert_eq!(raw.execute(sql, []), Ok(1), "{sql}");

    // A scope that names a second project makes neither the owner of its rows.
    row(&format!(
        "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
         SELECT scope_id,1,'project','exact','{}' FROM decisions WHERE object_id='two-0'",
        "0".repeat(64)
    ));
    assert_eq!(listed(&daemon).await, None);
    row("DELETE FROM scope_term WHERE ordinal=1");
    // A term of another form than a digest, which no route writes, names no project of the list.
    row("UPDATE scope_term SET exact_value='another'
         WHERE scope_id=(SELECT scope_id FROM decisions WHERE object_id='three-0')");
    assert_eq!(listed(&daemon).await, list(&["one", "two"], &[]));
    // A decision that one of its two tables alone holds as ended is neither counted nor passed over. It is ended once
    // both hold it so, and is counted as retired from then on: the row has no successor and still holds its text.
    for (name, first, then, left, ended) in [
        (
            "one",
            "decisions",
            "object_registry",
            &["two"][..],
            &["one"][..],
        ),
        ("two", "object_registry", "decisions", &[], &["one", "two"]),
    ] {
        let end = |table: &str| {
            row(&format!(
                "UPDATE {table} SET invalidated_commit_seq=created_commit_seq+1
                 WHERE object_id='{name}-0'"
            ));
        };
        end(first);
        assert_eq!(listed(&daemon).await, None, "{first}");
        end(then);
        assert_eq!(listed(&daemon).await, list(left, ended));
    }
    // A statement of the Memory Store that fails, well ahead of the deadline.
    let renamed = Connection::open(memory_path(&daemon))
        .unwrap()
        .execute_batch("ALTER TABLE transform_session_roots RENAME TO taken");
    renamed.unwrap();
    assert_eq!(listed(&daemon).await, None);
    // A thread of its own writes the log, and a line that is queued where the process ends is lost.
    let log = std::env::var_os(CHILD).unwrap();
    let written = async {
        while failed_reads(Path::new(&log)) < 4 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let written = tokio::time::timeout(Duration::from_secs(30), written).await;
    written.expect("a line for each read that failed");
    // The end of the process is the end of this store: its schema is another one now.
    std::mem::forget(daemon);
}

/// The path counts as standing where it resolves to itself and a directory stands there, whatever stood at the bind.
///
/// Rejects a look at the last name alone and one that follows a link, by which a project would stand where a session
/// reaches another one, and a comparison that passes over a slash at the end, which is of another digest.
#[tokio::test]
async fn a_directory_counts_where_the_stored_path_itself_names_it() {
    use std::os::unix::fs::PermissionsExt;
    let daemon = KernelDaemon::start().await;
    let base = home(&daemon);
    let paths = ["linked", "shut/app", "late", "slashed/"].map(|name| base.join(name));
    let [linked, shut, late, slashed] = &paths;
    for root in [linked, shut] {
        std::fs::create_dir_all(root).unwrap();
    }
    for (at, root) in paths.iter().enumerate() {
        let session = format!("made-up-{at}");
        open(&daemon, root, &session, "pi", None).await;
        pass(&daemon, &session).await;
        commit(
            &daemon,
            root,
            &session,
            &session,
            memories(&session, at + 1),
        )
        .await;
        wait(&daemon, &session, 1).await;
    }
    let mode = |mode| std::fs::set_permissions(base.join("shut"), PermissionsExt::from_mode(mode));
    std::fs::remove_dir(linked).unwrap();
    std::os::unix::fs::symlink(base.join("late"), linked).unwrap();
    std::fs::create_dir(late).unwrap();
    std::fs::create_dir(base.join("slashed")).unwrap();
    mode(0o000).unwrap();
    // Root searches a directory whatever its mode says.
    let is_shut = std::fs::metadata(shut).is_err();
    let list = listed(&daemon).await;
    mode(0o700).unwrap();
    let object = |root: &Path, stands: bool, memories: usize| {
        let directory = if stands { "present" } else { "absent" };
        at_path(root, directory, memories, json!({"pi": 1}))
    };
    let expected = vec![
        object(linked, false, 1),
        object(shut, !is_shut, 2),
        object(late, true, 3),
        object(slashed, false, 4),
    ];
    assert_eq!(list, Some((in_digest_order(expected), 0)));
    daemon.shutdown().await;
}

/// What waits under a root whose directory is gone is given to no session that is opened elsewhere on the machine. The
/// list between the two claims takes nothing of it either.
#[tokio::test]
async fn a_session_elsewhere_is_given_nothing_that_waits_under_a_directory_that_is_gone() {
    const CHILD: &str = "EIDNARA_TEST_PROJECTS_CHILD";
    if std::env::var_os(CHILD).is_none() {
        support::user_tier_child::run_with_user_tier(
            stringify!(
                a_session_elsewhere_is_given_nothing_that_waits_under_a_directory_that_is_gone
            ),
            CHILD,
            r#"{"history_summarizer": {"model": "test/model"}}"#,
        );
        return;
    }
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        user_tier: true,
        ..StartOptions::default()
    })
    .await;
    let [gone, elsewhere] = ["gone", "elsewhere"].map(|name| home(&daemon).join(name));
    for root in [&gone, &elsewhere] {
        std::fs::create_dir(root).unwrap();
    }
    open(&daemon, &gone, "waits", "pi", None).await;
    pass(&daemon, "waits").await;
    wait(&daemon, "waits", 1).await;
    std::fs::remove_dir(&gone).unwrap();
    let next = async |session: &str| {
        let request =
            json!({"method": "memory.capture.next", "session_id": session, "model": "test/model"});
        daemon.call_on(ROUTE, request).await
    };
    open(&daemon, &elsewhere, "another", "pi", None).await;
    let work = next("another").await;
    assert_eq!(
        (&work["state"], &work["pending"]),
        (&json!("ready"), &json!(0)),
        "{work}"
    );
    let expected = at_path(&gone, "absent", 0, json!({"pi": 1}));
    assert_eq!(listed(&daemon).await, Some((vec![expected], 0)));
    open(&daemon, &gone, "waits", "pi", None).await;
    // The row can be given: a session of that root, as one that was open ahead of the removal, gets it.
    assert_eq!(next("waits").await["state"], "work");
    daemon.shutdown().await;
}
