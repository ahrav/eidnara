//! The delete of one project's memory (`erase_project`, `docs/host-wire-protocol.md`, Section 7.17): the rows it
//! takes and in which commits, the captured messages that wait, what it answers, and the operator's command of it.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use daemon::claim_sources::{CLAIM_CONSUMER, ClaimMaterializer};
use daemon::harness_sources::{
    Harness, Representation, SessionIdentity, SourcePublisher, SourceUnit, pi_units,
};
use daemon::kernel_route_fixtures::{
    admission, decision_spec_in_domain, ensure_domain, ensure_route_scope, intent,
    memory_decision_spec, read_request, route_identity, sha256_hex,
};
use daemon::search_lifecycle_owner::CLAIM_SLICE_BOUNDS;
use daemon::search_seed::SeedVerification;
use host_runtime::{BindOutcome, CompositeComponent as _, HostConfig, RouteHandle};
use kernel::source_identity::OccurrenceClass;
use kernel::{
    ArtifactStorageStep, DecisionSpec, EventKind, KernelStore, ProviderEgress, Sensitivity,
    SessionRole, SourceClass, TaintClass, UseOutcomeSpec,
};
use portable_gateway::unmapped_root;
use rusqlite::Connection;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use super::claims::{
    NOW, behind, cite, erased_record, evidence_of, kept_rows, live, materialize_within, others,
    put_back, traces,
};
use super::command::{SOON, Scripted, printed};
use super::files::{commit, send, send_as, start};
use super::projection;
use super::references::pay;
use super::route::{approve, preview_under, reused, state, write, write_within};
use super::scene::*;
use super::support::data_files::{holding, rows_holding};
use super::support::direct_host::FixtureProcess;
use super::support::gateway_process::{
    GatewayProcess, bind, delete_command, ended, find, handle_of, private_dir, read,
    workspace_command,
};
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, retire_decision, state_kind, state_reason,
};
use super::workspaces::{OF_THE_STORE, answers, missing, parsed, rows};

/// The Memory Store, by its path below the data root.
pub const MEMORY_STORE: &str = "eidnara/context/store.db";
/// The producer of the daemon's own commits behind the request's.
const DAEMON: &str = "eidnara-daemon/kernel-erase";

pub fn delete() -> Value {
    json!({"op": "erase_project", "operator_id": OPERATOR})
}

/// The delete of what the route's person alone reads.
fn own_delete() -> Value {
    json!({"op": "erase_project", "operator_id": OPERATOR, "own": true})
}

/// The bounds of the daemon's own runner, since those of the erase's tests are smaller than one batch.
fn materialize(store: &KernelStore) {
    materialize_within(store, CLAIM_SLICE_BOUNDS.commits);
}

/// How many source descriptors and evidence objects are live.
fn published(root: &Path) -> [i64; 2] {
    ["observation", "evidence"].map(|kind| live(root, kind))
}

/// The decisions that hold another text than the marker or are live.
fn left(root: &Path) -> i64 {
    let sql = "SELECT COUNT(*) FROM decisions WHERE invalidated_commit_seq IS NULL
               OR json_extract(CAST(decision_payload AS TEXT),'$.summary')<>'[redacted:operator]'
               OR json_extract(CAST(decision_payload AS TEXT),'$.rationale')<>''";
    count(root, sql)
}

/// The decisions that each batch overwrote, oldest batch first.
fn batches(root: &Path) -> Vec<i64> {
    let store = kernel(root);
    let sql = "SELECT COUNT(*) FROM change_event e JOIN commit_log c ON c.commit_seq=e.commit_seq
               WHERE c.producer=?1 AND e.change_kind='operator_remediation'
               GROUP BY c.commit_seq ORDER BY c.commit_seq";
    let mut statement = store.prepare(sql).unwrap();
    let sizes = statement.query_map([DAEMON], |row| row.get(0)).unwrap();
    sizes.map(Result::unwrap).collect()
}

/// How many commits overwrote a text on the daemon's own behalf, and how many of them have a key with the project's one
/// prefix.
fn batch_keys(daemon: &KernelDaemon) -> (i64, i64) {
    let of = format!(
        "SELECT COUNT(*) FROM commit_log c WHERE producer='{DAEMON}' AND EXISTS(SELECT 1 FROM change_event e
         WHERE e.commit_seq=c.commit_seq AND e.change_kind='operator_remediation')"
    );
    let prefixed = format!(
        "{of} AND operation_key GLOB '{}:erase_batch:*'",
        daemon.project_digest()
    );
    let root = daemon.data_home();
    (count(root, &of), count(root, &prefixed))
}

/// Takes the Kernel store's one write lock as soon as `reached` holds, as behind the first batch and ahead of the last, so
/// that the daemon stands between two of its commits.
fn hold_behind(root: &Path, reached: impl Fn() -> bool) -> Connection {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !reached() {
        assert!(Instant::now() < deadline, "not reached");
        std::thread::sleep(Duration::from_millis(1));
    }
    let writer = Connection::open(root.join(KERNEL_STORE)).unwrap();
    writer.busy_timeout(Duration::ZERO).unwrap();
    while writer.execute_batch("BEGIN IMMEDIATE").is_err() {
        assert!(Instant::now() < deadline, "the lock is never free");
        std::hint::spin_loop();
    }
    writer
}

/// Writes the records `row-<n>` of the numbers `rows`, each with texts of its own.
async fn fill(daemon: &KernelDaemon, rows: std::ops::Range<usize>) {
    let rows: Vec<Value> = rows
        .map(|row| insert(&format!("row-{row}"), &format!("fill{row}x")))
        .collect();
    for part in rows.chunks(256) {
        let key = part[0]["spec"]["object_id"].as_str().unwrap();
        write(daemon, key, part.to_vec()).await;
    }
}

/// Binds the route `channel` of `session`, which names `principal`.
pub async fn bind_as(
    daemon: &KernelDaemon,
    channel: u16,
    root: &Path,
    harness: &str,
    session: &str,
    principal: Option<&str>,
) -> RouteHandle {
    let route = RouteHandle { channel, epoch: 1 };
    let mut identity = route_identity(root, harness, session);
    identity.principal = principal.map(str::to_owned);
    let bound = daemon.handler().bind(route, identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
    route
}

/// LC1 and I2: every record of the project goes, in each domain and under each principal's scope as well, live or not,
/// one whose own text is the marker's among them, with what the claim materializer published of it; a record of
/// another project keeps its row, its text and its
/// artifact. The whole answer is compared, so it holds no count. A repeat behind `done` writes nothing.
#[tokio::test]
async fn a_delete_takes_every_record_of_the_project_and_none_of_another() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "note", vec![insert("note-1", "note")]).await;
    let newer = supersede("note-1", "note-2", 2, &prose("newer", 12));
    write(&daemon, "correct", vec![newer]).await;
    write(&daemon, "retired", vec![insert("retired", "retired")]).await;
    write(&daemon, "retire", vec![retire_decision("retired")]).await;
    let mut hers = insert("hers", "hers");
    hers["spec"]["principal_only"] = json!(true);
    let alice = bind_as(&daemon, 8, daemon.project(), "test", SESSION, Some("alice")).await;
    let request = commit_request(daemon.project(), "hers", "hers", vec![hers]);
    let answer = daemon.call_on(alice, request).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    let mut own = insert("a-callers-own", "acallersown");
    own["spec"]["domain_id"] = json!("a-callers-own");
    write(&daemon, "own", vec![own]).await;
    // A record whose own text is the marker's stands live as any other: a batch takes a row by its state too.
    let marked = spec("marked", 1, "[redacted:operator]", "");
    let marked = json!({"op": "insert_decision", "spec": marked});
    write(&daemon, "marked", vec![marked]).await;
    assert_eq!(payload(root, "marked"), marker());
    let domains = ["user-statements", "named-files", "block-order"];
    let placed = store.commit(intent("domains"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        for domain in domains {
            ensure_domain(envelope, domain)?;
            let text = prose(&domain.replace('-', ""), 6);
            let spec = decision_spec_in_domain(domain, &scope, domain, "record", &text);
            envelope.insert_decision(spec)?;
        }
        Ok(String::new())
    });
    placed.unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let route = daemon.bind_root(9, elsewhere.path()).await;
    let theirs = vec![insert("theirs", "theirs")];
    let request = commit_request(elsewhere.path(), "theirs", "theirs", theirs);
    assert_eq!(
        state_kind(&daemon.call_on(route, request).await),
        "available"
    );
    materialize(&store);
    let mut ours = vec!["note-1", "note-2", "retired", "hers", "a-callers-own"];
    ours.extend(domains);
    let texts = needles(root, &ours);
    let other = needles(root, &["theirs"]);
    let marks = [
        "theirs".to_owned(),
        daemon.handler().project_digest_for_test(route).unwrap(),
        sha256_hex(prose("theirs", 12).as_bytes()),
        sha256_hex(prose("theirswhy", 12).as_bytes()),
    ];
    let row = || {
        let mut rows = rows(root);
        rows.retain(|_, lines| {
            lines.retain(|line| marks.iter().any(|mark| line.contains(mark)));
            !lines.is_empty()
        });
        (rows, standing(root, &other))
    };
    let stood = row();
    let objects = |files: &BTreeSet<(String, String)>| {
        let objects = files.iter().map(|(file, _)| file);
        let objects = objects.filter(|file| file.contains("artifacts/objects"));
        objects.collect::<BTreeSet<_>>().len()
    };
    assert_eq!(objects(&stood.1), 2);
    assert!(objects(&standing(root, &texts)) > 0);

    let tip = daemon.tip();
    let first = write(&daemon, "delete", vec![delete()]).await;
    let whole = |erase, replayed| {
        json!({
            "state": {"kind": "available"}, "known_as_of": tip + 1, "tokens": [], "merged": [],
            "receipt": {"commit_seq": tip + 1, "replayed": replayed}, "erase": erase,
        })
    };
    assert_eq!(first, whole(pending("claim_artifacts"), false));
    for id in &ours {
        assert_eq!(payload(root, id), marker(), "{id}");
    }
    assert_eq!(left(root), 1, "the other project's");
    materialize(&store);
    let again = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(again, whole(done(), true));
    assert_gone(root, &texts);
    let events = || count(root, "SELECT COUNT(*) FROM change_event");
    let settled = (daemon.tip(), events());
    let third = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(third, whole(done(), true));
    assert_eq!((daemon.tip(), events()), settled);
    // The store moved its log into its file since, so the text's places are not those of before.
    let (rows, files) = row();
    assert_eq!(rows, stood.0);
    assert_eq!(objects(&files), 2, "{files:?}");

    // Under a new key, over a route that names a principal: the consumer has to pass the newest commit of the two, and
    // the batch is keyed as every other of the project.
    write(&daemon, "later", vec![insert("later", "later")]).await;
    let anew = commit_request(daemon.project(), "anew", "anew", vec![delete()]);
    let answer = daemon.call_on(alice, anew.clone()).await;
    assert_eq!(erased(&answer), &pending("claim_artifacts"));
    materialize(&store);
    assert_eq!(erased(&daemon.call_on(alice, anew).await), &done());
    assert_eq!(batch_keys(&daemon), (2, 2));
}

/// The first call of a delete with time to wait answers `done`, and no file holds a text then: the consumer passes the
/// batch while the call waits for it. So does the first call of another delete, under a key of its own, with no row
/// left to take: the consumer has to pass that request's commit too. Ahead of each it has records of another project to
/// publish, so a call that looks once finds it behind.
#[tokio::test]
async fn a_delete_that_worked_answers_done_at_its_first_call() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    let texts = needles(root, &["note"]);
    assert_eq!(published(root), [2, 2]);
    let elsewhere = tempfile::tempdir().unwrap();
    let route = daemon.bind_root(9, elsewhere.path()).await;
    // The request's commit, and behind the first request's a batch.
    for (key, commits) in [("delete", 2), ("anew", 1)] {
        let theirs = commit_request(elsewhere.path(), key, key, others(key));
        let written = daemon.call_on(route, theirs).await;
        assert_eq!(state_kind(&written), "available", "{written}");
        let taken = daemon.tip() + commits;
        let consumer = behind(
            {
                let store = Arc::clone(&store);
                move || store.tip().unwrap() >= taken
            },
            {
                let store = Arc::clone(&store);
                move || materialize(&store)
            },
        );
        let first = write_within(&daemon, key, delete(), 30_000).await;
        assert_eq!(first["erase"], done(), "{key}");
        consumer.join().unwrap();
        assert_eq!(first["receipt"]["replayed"], false, "{key}");
        assert_gone(root, &texts);
    }
}

/// Where the consumer never passes the batch, the wait for it ends ahead of the deadline: the delete answers `pending`
/// with every row taken and the claims retired.
#[tokio::test]
async fn a_delete_whose_consumer_never_passes_is_pending_with_its_claims_retired() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    assert_eq!(published(root), [2, 2]);
    let answer = write_within(&daemon, "delete", delete(), 6_000).await;
    assert_eq!(answer["erase"], pending("claim_artifacts"));
    assert_eq!((left(root), published(root)), (0, [0, 0]));
}

/// Behind a delete's `done` no retired row holds the SHA-256 or the length of a deleted text, nor does the store's file or
/// its log, for more evidence than one commit of the step takes, and for a record whose own erase was `pending` ahead
/// of the delete; evidence of another project with the words of one of them keeps its row. A repeat writes nothing. It
/// rejects a step on the road of one record's erase alone, one that ends with its first commit, one that keys two commits
/// alike, and one that reaches the rows of this delete's batches alone.
#[tokio::test]
async fn behind_a_deletes_done_no_retired_row_holds_the_address_of_a_deleted_text() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    fill(&daemon, 0..70).await;
    let texts = (1..70).flat_map(|row| {
        let tag = format!("fill{row}x");
        [prose(&tag, 12), prose(&format!("{tag}why"), 12)]
    });
    let texts: Vec<String> = texts.collect();
    let elsewhere = tempfile::tempdir().unwrap();
    let route = daemon.bind_root(9, elsewhere.path()).await;
    let theirs = vec![insert("theirs", "fill0x")];
    let theirs = commit_request(elsewhere.path(), "theirs", "theirs", theirs);
    let answer = daemon.call_on(route, theirs).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    materialize(&store);
    assert!(traces(root, &texts).1 > 0);
    let first = write(&daemon, "erase", vec![erase("row-1")]).await;
    assert_eq!(first["erase"], pending("claim_artifacts"));

    write(&daemon, "delete", vec![delete()]).await;
    materialize(&store);
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(traces(root, &texts), (0, 0));
    evidence_of(root, &prose("fill0x", 12));
    assert_eq!(published(root), [2, 2], "the other project's");
    let tip = daemon.tip();
    let again = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!((&again["erase"], daemon.tip()), (&done(), tip));
}

/// The second commit of a delete's overwrite is refused, its operation key spent by a direct writer: the answer names the
/// claims, the first commit's rows are overwritten and the others hold the address. At a later tip the repeat takes them.
/// It rejects a `done` behind a commit that failed, and an overwrite in one commit.
#[tokio::test]
async fn a_later_commit_of_the_overwrite_that_failed_is_pending() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    fill(&daemon, 0..70).await;
    materialize(&store);
    write(&daemon, "delete", vec![delete()]).await;
    materialize(&store);
    let ended = count(root, "SELECT MAX(invalidated_commit_seq) FROM decisions");
    let mut spent = intent(&format!("addresses:{ended}@{}", daemon.tip() + 2));
    spent.producer = DAEMON.to_owned();
    store.commit(spent, |_| Ok(String::new())).unwrap();
    let refused = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(refused["erase"], pending("claim_artifacts"));
    assert_eq!(overwritten(root), [128, 12]);
    let later = store.commit(intent("later"), |_| Ok(String::new()));
    later.unwrap();
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(overwritten(root), [140, 0]);
}

/// How many rows of evidence are overwritten, and how many hold an address and a length.
fn overwritten(root: &Path) -> [i64; 2] {
    let forgotten = format!("GLOB '*{}'", "0".repeat(32));
    let sql = "SELECT COUNT(*) FROM evidence_meta WHERE byte_length";
    [
        count(root, &format!("{sql}=0 AND artifact_digest {forgotten}")),
        count(
            root,
            &format!("{sql}>0 AND artifact_digest NOT {forgotten}"),
        ),
    ]
}

/// A delete that a build ahead of the overwrite answered with `done` is cleared by the same delete under its own key, as
/// the README says.
#[tokio::test]
async fn a_delete_that_an_earlier_build_answered_is_cleared_by_its_repeat() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    write(&daemon, "delete", vec![delete()]).await;
    let earlier = kept_rows(root);
    materialize(&store);
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    put_back(earlier);
    let texts = [prose("note", 12), prose("notewhy", 12)];
    let (retired, found) = traces(root, &texts);
    assert!(retired == 2 && found > 0, "{retired} rows, {found} times");

    let again = write(&daemon, "delete", vec![delete()]).await;
    let answered = (&again["erase"], &again["receipt"]["replayed"]);
    assert_eq!(answered, (&done(), &json!(true)));
    assert_eq!(traces(root, &texts), (0, 0));
}

/// The clock of a batch's audit.
fn audited_at() -> u128 {
    let now = std::time::UNIX_EPOCH.elapsed();
    now.unwrap().as_millis()
}

/// More rows than one batch takes, and a record whose first revision falls into the first batch and whose second into
/// the last. Each batch is a commit of its own under a key of its own, all with one prefix.
#[tokio::test]
async fn a_delete_takes_its_rows_in_batches_of_at_most_256() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    fill(&daemon, 0..599).await;
    let newer = supersede("row-0", "row-599", 2, &prose("newer", 12));
    write(&daemon, "newer", vec![newer]).await;
    let texts = needles(root, &["row-0", "row-255", "row-256", "row-599"]);
    let begun = audited_at();
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    let audited = format!(
        "SELECT COUNT(*) FROM change_event WHERE change_kind='operator_remediation'
         AND json_extract(CAST(payload AS TEXT),'$.audit.operator_id')='{OPERATOR}'
         AND json_extract(CAST(payload AS TEXT),'$.audit.remediated_at') BETWEEN {begun} AND {}",
        audited_at()
    );
    assert_eq!(count(root, &audited), 600);
    assert_eq!((batches(root), left(root)), (vec![256, 256, 88], 0));
    assert_gone(root, &texts);
    let of = "SELECT COUNT(DISTINCT commit_seq) FROM change_event
              WHERE change_kind='operator_remediation' AND object_id IN ('row-0','row-599')";
    assert_eq!(count(root, of), 2);
    assert_eq!(batch_keys(&daemon), (3, 3));
    let tip = daemon.tip();
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!((&answer["erase"], daemon.tip()), (&done(), tip));
}

/// A project never written answers `done` by the request's one commit, which creates no scope and no domain.
#[tokio::test]
async fn the_delete_of_a_project_never_written_is_done_and_creates_nothing() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let objects = || count(root, "SELECT COUNT(*) FROM object_registry");
    let before = (daemon.tip() + 1, objects());
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!((daemon.tip(), objects()), before);
}

/// While another connection holds off the truncation of the Memory Store's log: a call whose deadline passes
/// meanwhile answers `records` and takes no row, no evidence and no descriptor; one with time left takes them, names a
/// cause of the Kernel's first, and names the log where no such cause is left. The abandoned message's text stands in
/// that log until the reader ends.
#[tokio::test]
async fn a_deadline_with_rows_left_and_a_held_off_log_are_pending() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        ..StartOptions::default()
    })
    .await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    // The record is retired already, so the batch that overwrites it retires nothing.
    write(&daemon, "note", vec![insert("note", "note")]).await;
    write(&daemon, "retire", vec![retire_decision("note")]).await;
    materialize(&store);
    let said = "The waiting message names port 4321zq.";
    capture(&daemon, "m-1", said).await;
    let reader = Connection::open(root.join(MEMORY_STORE)).unwrap();
    let snapshot = "BEGIN; SELECT COUNT(*) FROM memory_capture_jobs";
    reader.execute_batch(snapshot).unwrap();
    let within = async |deadline_ms: u64| {
        let mut request = commit_request(daemon.project(), "delete", "delete", vec![delete()]);
        request["deadline_ms"] = json!(deadline_ms);
        erased(&daemon.call(request).await).clone()
    };
    let evidence = live(root, "evidence");
    assert_eq!(evidence, 2);
    let tip = daemon.tip();
    assert_eq!(within(2_000).await, pending("records"));
    let stands = (daemon.tip(), left(root), live(root, "evidence"));
    assert_eq!(stands, (tip + 1, 1, evidence));

    // The consumer passes the request's commit here, and no batch: the newest batch is what it has to pass. The held-off
    // log takes five seconds of the deadline, and the steps behind the wait for the consumer have five.
    materialize(&store);
    assert_eq!(within(12_000).await, pending("claim_artifacts"));
    assert_eq!((left(root), live(root, "evidence")), (0, 0));
    materialize(&store);
    assert_eq!(within(30_000).await, pending("write_ahead_log"));
    // The Memory Store's log is a cause as the Kernel's is: no address is overwritten beside it.
    assert_eq!(
        traces(root, &[prose("note", 12), prose("notewhy", 12)]).0,
        2
    );
    assert_ne!(holding(root, &[said]), [Vec::<String>::new()]);
    drop(reader);
    assert_eq!(within(30_000).await, done());
    assert_eq!(holding(root, &[said]), [Vec::<String>::new()]);
}

/// A deadline that passes between two batches: the call answers `records` with some rows taken and others left, and
/// retires no evidence, also none of a row that it took, though the store is free again right behind the deadline. It runs
/// no checkpoint, and the store's maintenance takes the text of such a row out of the files. The next call takes the rest.
#[tokio::test]
async fn a_deadline_between_two_batches_leaves_rows_and_evidence() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    fill(&daemon, 0..2_047).await;
    let soon = Instant::now() + Duration::from_secs(20);
    assert_eq!(store.checkpoint_truncate(soon), Ok(true));
    // Its snapshot keeps what the batches write out of the store's file.
    let reader = kernel(root);
    let snapshot = "BEGIN; SELECT COUNT(*) FROM commit_log";
    reader.execute_batch(snapshot).unwrap();
    let begun = Instant::now();
    let holder = std::thread::spawn({
        let root = root.to_owned();
        move || {
            let _held = hold_behind(&root, || !batches(&root).is_empty());
            // Well behind the deadline, also where the call's budget began late.
            std::thread::sleep(Duration::from_millis(5_000).saturating_sub(begun.elapsed()));
            batches(&root)
        }
    });
    let mut request = commit_request(daemon.project(), "delete", "delete", vec![delete()]);
    request["deadline_ms"] = json!(3_000);
    assert_eq!(
        erased(&daemon.call(request.clone()).await),
        &pending("records")
    );
    let (taken, rest) = (holder.join().unwrap(), left(root));
    assert_eq!(batches(root), taken, "a batch behind the deadline");
    assert!(
        !taken.is_empty() && rest > 0,
        "{taken:?} batches, {rest} rows"
    );
    assert_eq!((payload(root, "note"), published(root)), (marker(), [2, 2]));
    // A word of `row-0`, which the first batch took.
    let word = ["fill0x0000"];
    assert_eq!(holding(root, &word), [[KERNEL_STORE]]);
    drop(reader);
    pay(&store, 0);
    assert_eq!(holding(root, &word), [[""; 0]]);
    // The call left rows, and the write of a row that it took is refused already.
    let again = daemon.commit("note", vec![insert("note", "note")]).await;
    assert_eq!(again, reused());
    request["deadline_ms"] = json!(30_000);
    assert_eq!(
        erased(&daemon.call(request).await),
        &pending("claim_artifacts")
    );
    assert_eq!((left(root), live(root, "evidence")), (0, 0));
}

/// Another writer that waits for the store gets it between two batches: with a second thread that commits one after the
/// other meanwhile, no more than half of the batches stand right behind another. One of its commits writes a record of the
/// project behind the first batch, and a later batch of the same call takes it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waiting_writer_commits_between_the_batches() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    fill(&daemon, 0..2_560).await;
    let ended = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let writer = std::thread::spawn({
        let ended = Arc::clone(&ended);
        let (root, project) = (root.to_owned(), daemon.project().to_owned());
        move || {
            let deadline = Instant::now() + Duration::from_secs(30);
            let mut late = false;
            for at in 0.. {
                if ended.load(std::sync::atomic::Ordering::SeqCst) {
                    return;
                }
                let now = !late && !batches(&root).is_empty();
                late |= now;
                let beside = intent(&format!("beside-{at}"));
                let written = store.commit_before(deadline, beside, |envelope| {
                    if now {
                        let (_, scope) = ensure_route_scope(envelope, &project)?;
                        let text = prose("late", 12);
                        let late = memory_decision_spec("late", &scope, "DECISION", &text);
                        envelope.insert_decision(late)?;
                    }
                    Ok(String::new())
                });
                written.unwrap();
            }
        }
    });
    let mut request = commit_request(daemon.project(), "delete", "delete", vec![delete()]);
    request["deadline_ms"] = json!(30_000);
    assert_eq!(erased(&daemon.call(request).await), &done());
    ended.store(true, std::sync::atomic::Ordering::SeqCst);
    writer.join().unwrap();
    assert_eq!((left(root), payload(root, "late")), (0, marker()));
    let batches = batches(root).len();
    // The batches that stand right behind another one.
    let back_to_back = "SELECT COUNT(*) FROM commit_log a JOIN commit_log b ON b.commit_seq=a.commit_seq+1
                        WHERE a.operation_key GLOB '*:erase_batch:*' AND b.operation_key GLOB '*:erase_batch:*'";
    let back_to_back = count(root, back_to_back);
    assert!(back_to_back <= 5, "{back_to_back} of {batches} batches");
}

/// Two calls of one request at once: each batch is taken by one of them, neither answers ahead of the last row, and the
/// request has one commit.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn two_deletes_at_once_take_each_row_once() {
    let daemon = KernelDaemon::start().await;
    fill(&daemon, 0..1_100).await;
    let asked = async || {
        let mut request = commit_request(daemon.project(), "delete", "delete", vec![delete()]);
        request["deadline_ms"] = json!(30_000);
        let answer = daemon.call(request).await;
        assert_eq!((erased(&answer), left(daemon.data_home())), (&done(), 0));
        answer
    };
    let both = tokio::join!(asked(), asked());
    assert_eq!(
        both.0["receipt"]["commit_seq"],
        both.1["receipt"]["commit_seq"]
    );
    let root = daemon.data_home();
    assert_eq!((left(root), batches(root).iter().sum::<i64>()), (0, 1_100));
}

/// A record that is written behind a delete and erased by itself ahead of the claim consumer: the erase is `pending`,
/// since a consumer that read the text can still publish it, and so is the repeat of the delete, which takes no row.
/// The same holds for a record that is retired ahead of the consumer and of the batch that overwrites it: that batch
/// retires nothing and is the project's newest, with an older one in the log, and the consumer has to pass it.
#[tokio::test]
async fn a_repeated_delete_is_pending_while_a_later_erase_is() {
    let daemon = KernelDaemon::start().await;
    let store = daemon.store();
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    write(&daemon, "delete", vec![delete()]).await;
    materialize(&store);
    assert_eq!(
        write(&daemon, "delete", vec![delete()]).await["erase"],
        done()
    );
    write(&daemon, "later", vec![insert("later", "later")]).await;
    let erase = write(&daemon, "erase", vec![erase("later")]).await;
    assert_eq!(erase["erase"], pending("claim_artifacts"));
    let again = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(again["erase"], pending("claim_artifacts"));
    materialize(&store);
    assert_eq!(
        write(&daemon, "delete", vec![delete()]).await["erase"],
        done()
    );
    write(&daemon, "last", vec![insert("last", "last")]).await;
    write(&daemon, "retire", vec![retire_decision("last")]).await;
    materialize(&store);
    let taken = batches(daemon.data_home()).len();
    let newest = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(newest["erase"], pending("claim_artifacts"));
    assert_eq!(batches(daemon.data_home()).len(), taken + 1);
    materialize(&store);
    assert_eq!(
        write(&daemon, "delete", vec![delete()]).await["erase"],
        done()
    );
}

/// A cancel that arrives while the artifacts are removed ends the call ahead of the next one, and the repeat removes
/// the rest.
#[tokio::test]
async fn a_cancel_ends_the_removal_of_artifacts_between_two() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    fill(&daemon, 0..3).await;
    let texts = needles(root, &["row-0", "row-1", "row-2"]);
    materialize(&store);
    let cancel = CancellationToken::new();
    let unlinks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    store.on_storage_step_for_test(ArtifactStorageStep::Unlink, {
        let (cancel, unlinks) = (cancel.clone(), Arc::clone(&unlinks));
        move || {
            unlinks.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            cancel.cancel();
            None
        }
    });
    let request = commit_request(daemon.project(), "delete", "delete", vec![delete()]);
    daemon.outcome_cancellable(request, cancel).await;
    let unlinks = || unlinks.load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!((left(root), unlinks()), (0, 1));
    let log = std::fs::metadata(daemon.kernel_log()).unwrap();
    assert!(log.len() > 0, "no checkpoint runs behind the cancel");
    materialize(&store);
    assert_eq!(
        write(&daemon, "delete", vec![delete()]).await["erase"],
        done()
    );
    assert_eq!(unlinks(), 6);
    assert_gone(root, &texts);
}

/// A cancel that arrives while the claims wait for the writer between two of their commits ends the call there, with the
/// writer still held: what the first commit retired stays retired, and the repeat retires the rest.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cancel_ends_the_claims_between_two_of_their_commits() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    fill(&daemon, 0..420).await;
    materialize(&store);
    // The call waits for no consumer where none is registered.
    let leave = store.commit(intent("leave"), |envelope| {
        envelope.deregister_outbox_consumer(CLAIM_CONSUMER, NOW)?;
        Ok(String::new())
    });
    leave.unwrap();
    let evidence = live(root, "evidence");
    let cancel = CancellationToken::new();
    let holder = std::thread::spawn({
        let (root, cancel) = (root.to_owned(), cancel.clone());
        move || {
            let writer = hold_behind(&root, || live(&root, "evidence") < evidence);
            cancel.cancel();
            (writer, live(&root, "evidence"), Instant::now())
        }
    });
    let mut request = commit_request(daemon.project(), "delete", "delete", vec![delete()]);
    request["deadline_ms"] = json!(30_000);
    daemon.outcome_cancellable(request, cancel).await;
    let (writer, standing, cancelled) = holder.join().unwrap();
    assert!(cancelled.elapsed() < Duration::from_secs(3));
    assert!((1..evidence).contains(&standing), "{standing}");
    assert_eq!((left(root), live(root, "evidence")), (0, standing));
    drop(writer);
    write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(live(root, "evidence"), 0);
}

/// Offers one message of the user's to capture on the daemon's route and returns its job.
pub async fn capture(daemon: &KernelDaemon, id: &str, text: &str) -> String {
    let answer = daemon.call(capture_request(id, text)).await;
    assert_eq!(answer["jobs"].as_array().map(Vec::len), Some(1), "{answer}");
    answer["jobs"][0].as_str().unwrap().to_owned()
}

fn capture_request(id: &str, text: &str) -> Value {
    let message = json!({"id": id, "role": "user", "text": text});
    json!({"method": "memory.capture", "session_id": SESSION, "messages": [message]})
}

/// The queue: a message with a frozen plan, one whose extraction is out with no plan yet, and one whose first extraction
/// failed lose text and plan and publish nothing, and the extraction that comes back stores no plan, while the same plan
/// of another project publishes its memory behind the call. The same message offered again is a replay, one captured
/// behind the call waits, and the status counts none as failed. The file scan found each text ahead of the call.
#[tokio::test]
async fn a_delete_abandons_the_messages_that_wait_with_their_text_and_plan() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        ..StartOptions::default()
    })
    .await;
    let root = daemon.data_home();
    let queue = daemon.memory_store().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let other = bind_as(&daemon, 8, elsewhere.path(), "pi", "theirs", None).await;
    let theirs = daemon.handler().project_digest_for_test(other).unwrap();
    let (planned, bare, kept) = (
        "Use port 4321zq for staging.",
        "The build runs on machine 8765zq.",
        "Use port 1234zq for staging.",
    );
    let failed = "The retry waits for host 2468zq.";
    let plan = |quote: &str| {
        let memory = json!({
            "category": "CONFIG_VALUES", "content": format!("User stated: {quote}"),
            "quote": quote, "speaker": "user",
        });
        json!({"version": 3, "model": "custom/model", "existing": [], "memories": [memory]})
            .to_string()
    };
    let jobs = [
        capture(&daemon, "m-planned", planned).await,
        capture(&daemon, "m-bare", bare).await,
        capture(&daemon, "m-failed", failed).await,
    ];
    let mut request = capture_request("m-kept", kept);
    request["session_id"] = json!("theirs");
    let answer = daemon.call_on(other, request).await;
    let their_job = answer["jobs"][0].as_str().unwrap();
    let ours = daemon.project_digest();
    for (project, job, quote) in [(&ours, &*jobs[0], planned), (&theirs, their_job, kept)] {
        let row = queue.capture_row_for_test(project, job);
        assert!(
            queue
                .prepare_memory_capture(row, &plan(quote))
                .unwrap()
                .is_some()
        );
    }
    // The provider gave this one no answer once, and it waits for its next extraction.
    let waits = queue.capture_row_for_test(&ours, &jobs[2]);
    let retry_at = i64::try_from(audited_at()).unwrap() + 3_600_000;
    queue
        .fail_memory_capture(waits, "provider_unavailable", retry_at, false, 1)
        .unwrap();
    // An extraction of the bare one is out and has frozen no plan yet.
    let out = queue.capture_row_for_test(&ours, &jobs[1]);
    queue.begin_memory_capture_attempt(out, 0).unwrap();
    let texts = [planned, bare, failed];
    for found in holding(root, &texts) {
        assert_ne!(found, Vec::<String>::new());
    }

    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(holding(root, &texts), [const { Vec::<String>::new() }; 3]);
    let memory = Connection::open(root.join(MEMORY_STORE)).unwrap();
    let ended = "SELECT COUNT(*) FROM memory_capture_jobs WHERE project=?1 AND text='' AND
                 prepared_json IS NULL AND commit_seq IS NULL AND last_error='project_deleted'";
    let ended: i64 = memory.query_row(ended, [&ours], |row| row.get(0)).unwrap();
    assert_eq!(ended, 3);
    // The extraction that was out comes back, and its plan is stored on no ended row.
    let late = queue.prepare_memory_capture(out, &plan(bare)).unwrap();
    assert_eq!(late, None);
    let next = |session: &str| json!({"method": "memory.capture.next", "session_id": session, "model": "custom/model"});
    daemon.call(next(SESSION)).await;
    assert_eq!(count(root, "SELECT COUNT(*) FROM decisions"), 0);
    daemon.call_on(other, next("theirs")).await;
    assert_ne!(
        rows_holding(&kernel(root), "1234zq"),
        [],
        "the other project's plan"
    );

    let status = json!({"method": "memory.capture.status", "session_id": SESSION});
    let counts = |pending: i64| json!({"state": "available", "pending": pending, "prepared": 0, "completed": 0, "failed": 0});
    assert_eq!(capture(&daemon, "m-planned", planned).await, jobs[0]);
    assert_eq!(daemon.call(status.clone()).await, counts(0));
    assert_eq!(rows_holding(&memory, "4321zq"), []);
    let later = "Said behind the delete.";
    capture(&daemon, "m-later", later).await;
    assert_eq!(daemon.call(status.clone()).await, counts(1));
    // The same request again takes it, with no commit.
    let tip = daemon.tip();
    let again = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!((&again["erase"], daemon.tip()), (&done(), tip));
    assert_eq!(daemon.call(status).await, counts(0));
    assert_eq!(rows_holding(&memory, later), []);
}

/// An erase of one memory takes no message that waits, also not one that holds the memory's words: behind its `done` the
/// message still counts and its text still stands in its row and in the store's files. The project's delete takes both.
/// Rejects an erase that takes the queue, or the messages with the erased words or their text, and a delete that leaves
/// them.
#[tokio::test]
async fn an_erase_leaves_a_waiting_message_that_the_delete_takes() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        ..StartOptions::default()
    })
    .await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    let stored = payload(root, "note");
    let said = stored["summary"].as_str().unwrap();
    let job = capture(&daemon, "m-1", said).await;
    let status = json!({"method": "memory.capture.status", "session_id": SESSION});

    erased_record(&daemon, "note").await;
    assert_eq!(payload(root, "note"), marker());
    let waiting = daemon.call(status.clone()).await;
    assert_eq!(waiting["pending"], 1, "{waiting}");
    let memory = Connection::open(root.join(MEMORY_STORE)).unwrap();
    let text = "SELECT text FROM memory_capture_jobs WHERE job_id=?1";
    let text: String = memory.query_row(text, [&job], |row| row.get(0)).unwrap();
    assert_eq!(text, said);
    assert_ne!(holding(root, &[said]), [Vec::<String>::new()]);

    write(&daemon, "delete", vec![delete()]).await;
    materialize(&store);
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    let waiting = daemon.call(status).await;
    assert_eq!(waiting["pending"], 0, "{waiting}");
    assert_eq!(holding(root, &[said]), [Vec::<String>::new()]);
}

/// An abandoning write that fails, or that ends well and changes no row, leaves the message, and the call says so though
/// every row is taken; it clears no claim. A repeat takes the message.
#[tokio::test]
async fn a_message_that_could_not_be_abandoned_is_pending() {
    let daemon = KernelDaemon::start_with(StartOptions {
        harness: "pi".to_owned(),
        ..StartOptions::default()
    })
    .await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    let said = "The waiting message names port 4321zq.";
    capture(&daemon, "m-1", said).await;
    let memory = Connection::open(root.join(MEMORY_STORE)).unwrap();
    for refusal in ["ABORT,'refused'", "IGNORE"] {
        let refuse = format!(
            "CREATE TRIGGER refuse BEFORE UPDATE OF abandoned_at_ms ON memory_capture_jobs
             BEGIN SELECT RAISE({refusal}); END"
        );
        memory.execute_batch(&refuse).unwrap();
        let refused = write(&daemon, "delete", vec![delete()]).await;
        assert_eq!(refused["erase"], pending("records"), "{refusal}");
        assert_eq!((left(root), published(root)), (0, [2, 2]));
        assert_eq!(rows_holding(&memory, said).len(), 1);
        memory.execute_batch("DROP TRIGGER refuse").unwrap();
    }
    write(&daemon, "delete", vec![delete()]).await;
    materialize(&store);
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(rows_holding(&memory, said), []);
}

/// A live observation of the project that cites `evidence`.
fn observe((at, evidence): (usize, &String)) -> Value {
    json!({"op": "insert_observation", "spec": {
        "observation_id": format!("saw-{at}"), "object_id": format!("saw-{at}"),
        "domain_id": "memory", "evidence_id": evidence, "observation_kind": "code_present",
        "payload": {"summary": "code present", "classification": "code_present"},
        "observed_at": 1, "source_id": "lineage", "source_revision": 1,
    }})
}

/// The citation of a live observation keeps the delete `pending` also where another project's record has the same
/// words, so that other live evidence names the bytes.
#[tokio::test]
async fn a_citation_keeps_the_delete_pending_beside_the_same_words_of_another_project() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "ours", vec![insert("ours", "same")]).await;
    materialize(&store);
    let cited = "SELECT evidence_id FROM evidence_meta LIMIT 1";
    let cited: String = (kernel(root).query_row(cited, [], |row| row.get(0))).unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let route = daemon.bind_root(9, elsewhere.path()).await;
    let theirs = vec![insert("theirs", "same")];
    let theirs = commit_request(elsewhere.path(), "theirs", "theirs", theirs);
    daemon.call_on(route, theirs).await;
    write(&daemon, "observe", vec![observe((0, &cited))]).await;
    materialize(&store);
    assert_eq!(live(root, "evidence"), 4);
    write(&daemon, "delete", vec![delete()]).await;
    materialize(&store);
    let held = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(held["erase"], pending("claim_artifacts"));
    let retire = store.commit(intent("retire"), |envelope| {
        envelope.retire_observation("saw-0")?;
        Ok(String::new())
    });
    retire.unwrap();
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!((&answer["erase"], live(root, "evidence")), (&done(), 2));
}

/// Evidence that a live observation of the project cites stays with its artifact, and the delete is `pending` with
/// `claim_artifacts` until the observation is retired. Two records hold the bytes, and their claims are retired in two
/// commits: neither takes the other's evidence for evidence that is not the project's. A third citation, of a record
/// whose claims a later commit retires and whose bytes no other holds, keeps the delete `pending` by itself.
#[tokio::test]
async fn evidence_that_a_live_observation_cites_keeps_the_delete_pending() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "one", vec![insert("one", "same")]).await;
    // A record of this kind publishes six objects, the most that one does. They are more than two commits of the
    // claims hold, so that one commit is of such records alone.
    let widest = (0..90).map(|row| {
        let mut rule = insert(&format!("row-{row}"), &format!("fill{row}x"));
        rule["spec"]["decision_kind"] = json!("PROJECT_RULES");
        rule
    });
    write(&daemon, "widest", widest.collect()).await;
    write(&daemon, "two", vec![insert("two", "same")]).await;
    materialize(&store);
    let same = sha256_hex(prose("same", 12).as_bytes());
    let alone = sha256_hex(prose("fill79xwhy", 12).as_bytes());
    let citing = |digest: &String| -> Vec<String> {
        let store = kernel(root);
        let sql = "SELECT evidence_id FROM evidence_meta WHERE artifact_digest=?1 ORDER BY 1";
        let mut statement = store.prepare(sql).unwrap();
        let ids = statement.query_map([digest], |row| row.get(0)).unwrap();
        ids.map(Result::unwrap).collect()
    };
    let mut cited = citing(&same);
    assert_eq!(cited.len(), 2);
    cited.extend(citing(&alone));
    assert_eq!(cited.len(), 3);
    let observations = cited.iter().enumerate().map(observe).collect();
    write(&daemon, "observe", observations).await;
    materialize(&store);

    write(&daemon, "delete", vec![delete()]).await;
    materialize(&store);
    let object = format!("artifacts/objects/{}/{}", &same[..2], &same[2..]);
    let object = root.join("eidnara/context/kernel").join(object);
    for retired in 0..3 {
        let held = write(&daemon, "delete", vec![delete()]).await;
        assert_eq!(
            held["erase"],
            pending("claim_artifacts"),
            "{retired} retired"
        );
        assert_eq!(live(root, "evidence"), 3 - retired);
        assert_eq!(object.is_file(), retired < 2);
        let retire = store.commit(intent(&format!("retire-{retired}")), |envelope| {
            envelope.retire_observation(&format!("saw-{retired}"))?;
            Ok(String::new())
        });
        retire.unwrap();
        materialize(&store);
        write(&daemon, "delete", vec![delete()]).await;
        materialize(&store);
    }
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    assert!(!object.exists());
    let widest = format!(
        "SELECT MAX(changes) FROM (SELECT COUNT(*) AS changes FROM change_event e
         JOIN commit_log c ON c.commit_seq=e.commit_seq
         WHERE c.producer='{DAEMON}' AND e.change_kind<>'operator_remediation'
           AND e.change_kind<>'decision_retire' GROUP BY c.commit_seq)"
    );
    assert!((200..=256).contains(&count(root, &widest)));
}

/// Each refusal of the request's shape writes nothing and is given ahead of the receipt, also under a key that a
/// delete has spent. The receipt of an erase under the same key and digest answers for no delete, and that of the delete
/// of what one person keeps for none of the project and for no erase of a record, one whose id is `own` among them. That delete is refused on a route that names nobody, where one that
/// fell back to the project would take everybody's.
#[tokio::test]
async fn a_delete_is_refused_ahead_of_the_receipt() {
    let daemon = KernelDaemon::start().await;
    let operations = vec![insert("note", "note"), insert("other", "other")];
    write(&daemon, "write", operations).await;
    write(&daemon, "erase", vec![erase("other")]).await;
    let elsewhere = tempfile::tempdir().unwrap();
    let elsewhere = std::fs::canonicalize(elsewhere.path()).unwrap();
    let route = daemon.bind_root(9, &elsewhere).await;
    // The key is spent in both families, since a request of several operations stands in the commits' one.
    for operation in [insert("theirs", "theirs"), delete()] {
        let spent = commit_request(&elsewhere, "spent", "spent", vec![operation]);
        assert_eq!(state_kind(&daemon.call_on(route, spent).await), "available");
    }
    let tip = daemon.tip();
    let by = |operator: &str| json!({"op": "erase_project", "operator_id": operator});
    let shapes = [
        vec![delete(), delete()],
        vec![delete(), erase("note")],
        vec![retire_decision("note"), delete()],
        vec![by("")],
        vec![by(" \t")],
        vec![by(&"\u{e9}".repeat(257))],
        vec![own_delete()],
    ];
    let invalid = json!({"state": {"kind": "invalid", "reason": "invalid_input"}});
    for (key, route, root) in [
        (
            "fresh",
            daemon.bind_another(10, "test").await,
            daemon.project(),
        ),
        ("spent", route, &elsewhere),
    ] {
        for operations in &shapes {
            let request = commit_request(root, key, key, operations.clone());
            assert_eq!(
                daemon.call_on(route, request).await,
                invalid,
                "{operations:?}"
            );
        }
        let mut preview = commit_request(root, key, key, vec![delete()]);
        preview["preview"] = json!(true);
        assert_eq!(daemon.call_on(route, preview).await, invalid);
    }
    let reused = daemon.commit("erase", vec![delete()]).await;
    assert_eq!(state_reason(&reused), Some("operation_key_reused"));
    assert_eq!((daemon.tip(), left(daemon.data_home())), (tip, 1));
    let his = bind_as(
        &daemon,
        11,
        daemon.project(),
        "test",
        SESSION,
        Some("tovik"),
    )
    .await;
    for (operation, reason) in [
        (own_delete(), None),
        (delete(), Some("operation_key_reused")),
    ] {
        let request = commit_request(daemon.project(), "his", "his", vec![operation]);
        let answer = daemon.call_on(his, request).await;
        assert_eq!(state_reason(&answer), reason, "{answer}");
        assert_eq!(left(daemon.data_home()), 1);
    }
    let mut kept = vec![insert("own", "own"), insert("beside", "beside")];
    for operation in &mut kept {
        operation["spec"]["principal_only"] = json!(true);
    }
    let asks = |key, operations| commit_request(daemon.project(), key, key, operations);
    erased(&daemon.call_on(his, asks("kept", kept)).await);
    for (key, operations) in [
        ("record-first", [erase("own"), own_delete()]),
        ("person-first", [own_delete(), erase("own")]),
    ] {
        let [first, second] = operations.map(|operation| asks(key, vec![operation]));
        erased(&daemon.call_on(his, first).await);
        let (tip, beside) = (daemon.tip(), payload(daemon.data_home(), "beside"));
        let reused = daemon.call_on(his, second).await;
        assert_eq!(state_reason(&reused), Some("operation_key_reused"), "{key}");
        let stands = (daemon.tip(), payload(daemon.data_home(), "beside"));
        assert_eq!(stands, (tip, beside), "{key}");
        assert_eq!(stands.1 == marker(), key == "person-first");
    }
    let longest = write(&daemon, "longest", vec![by(&"o".repeat(512))]).await;
    assert_eq!(longest["erase"], done());
}

/// A route that was opened through a link is pinned to what the link led to then. A delete that names the link is
/// refused, since it can lead elsewhere by now; one that names the pinned root is taken.
#[tokio::test]
async fn a_delete_names_the_root_that_its_route_is_pinned_to() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let links = tempfile::tempdir().unwrap();
    let link = links.path().join("link");
    std::os::unix::fs::symlink(daemon.project(), &link).unwrap();
    let route = daemon.bind_root(9, &link).await;
    let asked = async |root: &Path| {
        let request = commit_request(root, "delete", "delete", vec![delete()]);
        daemon.call_on(route, request).await
    };
    let tip = daemon.tip();
    let refused = json!({"state": {"kind": "invalid", "reason": "project_mismatch"}});
    assert_eq!(asked(&link).await, refused);
    assert_eq!((daemon.tip(), left(daemon.data_home())), (tip, 1));
    assert_eq!(erased(&asked(daemon.project()).await), &done());
}

/// An erase of one record names the root that its route is pinned to, as a delete does. A link leads to one project
/// when its caller looks and is turned to another ahead of the bind, so the route is pinned to the second. An erase
/// that names the link, the spelling that the route was opened with, is refused with the second project's record as
/// it stood; one that names the pinned root is taken.
///
/// Rejects an erase that is applied in the project that its route came to serve, under a name that led to another.
#[tokio::test]
async fn an_erase_names_the_root_that_its_route_is_pinned_to() {
    let daemon = KernelDaemon::start().await;
    let roots = tempfile::tempdir().unwrap();
    let roots = std::fs::canonicalize(roots.path()).unwrap();
    let [first, second, link] = ["first", "second", "link"].map(|name| roots.join(name));
    for root in [&first, &second] {
        std::fs::create_dir(root).unwrap();
    }
    std::os::unix::fs::symlink(&first, &link).unwrap();
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&second, &link).unwrap();
    let route = daemon.bind_root(9, &link).await;
    let asked = async |root: &Path, key: &str, operation: Value| {
        let request = commit_request(root, key, key, vec![operation]);
        daemon.call_on(route, request).await
    };
    let written = asked(&second, "note", insert("note", "note")).await;
    assert_eq!(state_kind(&written), "available", "{written}");
    let tip = daemon.tip();
    let refused = json!({"state": {"kind": "invalid", "reason": "project_mismatch"}});
    assert_eq!(asked(&link, "erase", erase("note")).await, refused);
    assert_eq!((daemon.tip(), left(daemon.data_home())), (tip, 1));
    let taken = asked(&second, "erase", erase("note")).await;
    assert_eq!(
        (state_kind(&taken), left(daemon.data_home())),
        ("available", 0),
        "{taken}"
    );
}

/// A decision admitted as explicit user text, which a `retire_decision` of the same route may not retire, goes with the
/// project's others.
#[tokio::test]
async fn a_delete_takes_a_decision_admitted_as_explicit_user_text() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let stated = daemon.store().commit(intent("stated"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        ensure_domain(envelope, "memory")?;
        envelope.insert_decision(DecisionSpec {
            source_kind: "user".to_owned(),
            ..memory_decision_spec("stated", &scope, "adr_accepted", &prose("stated", 12))
        })?;
        let user = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
        let accepted = admission("stated", EventKind::AcceptedAdr, None, user);
        envelope.record_admission(accepted)?;
        Ok(String::new())
    });
    stated.unwrap();
    let texts = needles(root, &["stated"]);
    let refused = daemon
        .commit("retire", vec![retire_decision("stated")])
        .await;
    assert_eq!(state_reason(&refused), Some("admission_policy"));
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!((&answer["erase"], left(root)), (&done(), 0));
    assert_gone(root, &texts);
}

/// A statement of the user's that approves two memories stands ahead of them in the batch, so that its retirement takes
/// their approval ahead of theirs. All three go, with their texts.
#[tokio::test]
async fn a_delete_takes_a_statement_and_the_memories_it_approved() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    ClaimMaterializer::register(&store, NOW).unwrap();
    let captured = store.commit(intent("captured"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        state(envelope, &scope, "stm", 1, &prose("said", 12))?;
        for memory in ["mem1", "mem2"] {
            envelope.insert_decision(DecisionSpec {
                source_kind: "model".to_owned(),
                ..memory_decision_spec(memory, &scope, "DECISION", &prose(memory, 12))
            })?;
            approve(envelope, memory, "stm")?;
        }
        Ok(String::new())
    });
    captured.unwrap();
    materialize(&store);
    let texts = needles(root, &["stm", "mem1", "mem2"]);
    write(&daemon, "delete", vec![delete()]).await;
    let revoked = "SELECT COUNT(*) FROM admission_decisions WHERE event_kind='approval_revoked'";
    assert_eq!((left(root), count(root, revoked)), (0, 2));
    materialize(&store);
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    assert_gone(root, &texts);
}

/// LC3 on the route: a deleted record takes no successor, and the write that made it, repeated under its operation key,
/// is refused as a reused key and stores nothing. So is the write of a record that an earlier erase took and the delete
/// passed over, and the retirement of a third is answered from its receipt. The next write is one as any. A record that
/// was folded into a live one ahead of the delete: the fold, repeated, is refused as well. So are a preview of a
/// disposition under the key of the write of `note`, and that write under another digest.
#[tokio::test]
async fn a_deleted_record_takes_no_successor_and_a_repeated_write_stores_nothing() {
    let daemon = KernelDaemon::start().await;
    for id in ["note", "erased", "retired"] {
        write(&daemon, id, vec![insert(id, id)]).await;
    }
    write(&daemon, "erase", vec![erase("erased")]).await;
    let retire = json!({"op": "retire_decision", "object_id": "retired"});
    write(&daemon, "retire", vec![retire.clone()]).await;
    let survivor = spec("survivor", 2, &prose("survivor", 12), "");
    let survivor = json!({"op": "insert_decision", "spec": survivor});
    write(&daemon, "pair", vec![insert("folded", "folded"), survivor]).await;
    let fold = vec![supersede("folded", "survivor", 2, "unused")];
    let folded = write(&daemon, "fold", fold.clone()).await;
    assert_eq!(folded["merged"], json!(["survivor"]), "{folded}");
    assert_eq!(
        write(&daemon, "delete", vec![delete()]).await["erase"],
        done()
    );
    let tip = daemon.tip();
    let successor = supersede("note", "note-2", 2, "a successor");
    let refused = daemon.commit("succeed", vec![successor]).await;
    assert_eq!(state_reason(&refused), Some("not_found"));
    let reused = reused();
    for id in ["note", "erased", "retired"] {
        let again = daemon.commit(id, vec![insert(id, id)]).await;
        assert_eq!(again, reused, "{id}");
    }
    assert_eq!(daemon.commit("fold", fold).await, reused);
    let previewed = daemon.call(preview_under(&daemon, "note", "note")).await;
    let guess = vec![insert("note", "guess")];
    let guessed = daemon.commit_with_digest_seed("note", "a guess", guess);
    assert_eq!([previewed, guessed.await], [reused.clone(), reused]);
    let again = daemon.commit("retire", vec![retire]).await;
    assert_eq!(again["receipt"]["replayed"], true, "{again}");
    assert_eq!(daemon.tip(), tip);
    assert_eq!(payload(daemon.data_home(), "note"), marker());
    write(&daemon, "anew", vec![insert("anew", "note")]).await;
    assert_eq!(left(daemon.data_home()), 1);
}

/// The key of a write whose record an erase took is refused to that write, and to no delete of the project: sent under
/// the write's producer and key, the delete is applied as a first request.
#[tokio::test]
async fn a_delete_under_the_key_of_an_erased_write_is_applied() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "write", vec![insert("note", "note")]).await;
    write(&daemon, "erase", vec![erase("note")]).await;
    let again = daemon.commit("write", vec![insert("note", "note")]).await;
    assert_eq!(again, reused());
    let deleted = write(&daemon, "write", vec![delete()]).await;
    assert_eq!(deleted["receipt"]["replayed"], false, "{deleted}");
}

pub async fn put(daemon: &FixtureProcess, to: &Path, key: &str, operations: Vec<Value>) {
    let answer = send(daemon, to, commit(to, key, operations)).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
}

/// LC2 and LC3 through a gateway: the rows of another workspace, and the lines that answer a fixed list of its Finds
/// and Reads, are equal byte for byte behind the delete, a first write to a new workspace, the first binding of a
/// workspace that none reached, and the whole data root moved. The deleted key answers as a retired and an unwritten
/// one do. A note that alice keeps for herself is read behind the move by her version 2 binding at the key and the
/// revision it had, and by no binding of bob's and none of hers at version 1.
#[tokio::test]
async fn another_workspace_stands_as_it_was_across_a_delete_a_creation_a_rebinding_and_a_move() {
    let state = tempfile::tempdir().expect("a state root");
    let state = std::fs::canonicalize(state.path()).expect("the root resolves");
    let (root, moved) = (state.join("a"), state.join("b"));
    let owner_only = std::os::unix::fs::PermissionsExt::from_mode(0o700);
    std::fs::create_dir(&root).unwrap();
    std::fs::set_permissions(&root, owner_only).unwrap();
    let daemon = start(&root);
    let words = "the shared words of both notes";
    let note =
        |id: &str, words: &str| json!({"op": "insert_decision", "spec": spec(id, 1, words, "")});
    for (workspace, id) in [("workspace-a", "ours"), ("workspace-b", "theirs")] {
        let project = unmapped_root(workspace);
        let id = |name: &str| format!("{id}-{name}");
        let notes = vec![
            note(&id("note"), words),
            note(&id("gone"), "the retired words"),
        ];
        put(&daemon, &project, "write", notes).await;
        put(
            &daemon,
            &project,
            "retire",
            vec![retire_decision(&id("gone"))],
        )
        .await;
        let newer = supersede(&id("note"), &id("note-2"), 2, "shared words, corrected");
        put(&daemon, &project, "correct", vec![newer]).await;
    }
    let archived = unmapped_root("workspace-archived");
    put(
        &daemon,
        &archived,
        "write",
        vec![note("archived-note", words)],
    )
    .await;
    let mut hers = note("alice-note", "the words that alice keeps");
    hers["spec"]["principal_only"] = json!(true);
    let hers = commit(&archived, "alice", vec![hers]);
    let written = send_as(&daemon, &archived, Some("alice"), hers).await;
    assert_eq!(written["state"]["kind"], "available", "{written}");
    let read_by = |root: &Path, principal: &str, version: u32| {
        let mut gateway = GatewayProcess::start(root, &[]);
        let mut request = bind("b-1", "workspace-archived");
        request["bind"]["versions"] = json!([version]);
        request["bind"]["principal"] = json!(principal);
        let handle = handle_of(&gateway.exchange(&request), "b-1");
        gateway.exchange(&read("r-1", &handle, "alice-note", 1))
    };
    let alices = read_by(&root, "alice", 2);
    let summary = &alices["content"]["summary"];
    assert_eq!(summary, "the words that alice keeps", "{alices}");

    // Every row that stands now, but for those of the store's own position, of its writer's epoch, which a start moves,
    // and of the workspace that is deleted.
    let mut stood = rows(&root);
    stood.retain(|table, _| table != "writer_fence" && !OF_THE_STORE.contains(&table.as_str()));
    for lines in stood.values_mut() {
        lines.retain(|line| !line.contains("ours-"));
    }
    let look = |root: &Path| {
        let keys = [("theirs-note", 1), ("theirs-note", 2), ("theirs-gone", 1)];
        let lines = answers(
            root,
            "workspace-b",
            &["shared words", "retired", "corrected"],
            &keys,
        );
        let mut rows = rows(root);
        rows.retain(|table, _| stood.contains_key(table));
        for (table, lines) in &mut rows {
            lines.retain(|line| line.contains("theirs-") || stood[table].contains(line));
        }
        (lines, rows)
    };
    let before = look(&root);
    let control = &parsed(&before.0)[0]["results"][0]["key"];
    assert_eq!(control, "theirs-note", "{before:?}");
    assert_eq!((&before.1, before.1["decisions"].len()), (&stood, 5));
    let served = answers(&root, "workspace-a", &["corrected"], &[("ours-note", 2)]);
    assert_eq!(parsed(&served)[1]["outcome"], "content", "{served:?}");

    let project = unmapped_root("workspace-a");
    let answer = send(
        &daemon,
        &project,
        commit(&project, "delete", vec![delete()]),
    )
    .await;
    assert_eq!(erased(&answer), &done());
    assert_eq!(look(&root), before, "behind the delete");
    let keys = [
        ("ours-note", 1),
        ("ours-note", 2),
        ("ours-gone", 1),
        ("ours-never", 1),
    ];
    let own = parsed(&answers(&root, "workspace-a", &["shared words"], &keys));
    assert_eq!(own[0]["results"], json!([]));
    assert!(own[1..].iter().all(missing), "{own:?}");

    put(
        &daemon,
        &unmapped_root("workspace-new"),
        "write",
        vec![note("new-note", words)],
    )
    .await;
    assert_eq!(look(&root), before, "behind a creation");
    let rebound = answers(
        &root,
        "workspace-archived",
        &["shared"],
        &[("archived-note", 1)],
    );
    assert_eq!(parsed(&rebound)[0]["results"][0]["key"], "archived-note");
    assert_eq!(look(&root), before, "behind a rebinding");
    daemon.shutdown();
    std::fs::rename(&root, &moved).unwrap();
    let daemon = start(&moved);
    // The first request waits until the store is open.
    send(
        &daemon,
        &archived,
        read_request(&archived, "operator", "explicit_search", None),
    )
    .await;
    assert_eq!(look(&moved), before, "behind a move");
    let again = answers(
        &moved,
        "workspace-archived",
        &["shared"],
        &[("archived-note", 1)],
    );
    assert_eq!(again, rebound);
    assert_eq!(read_by(&moved, "alice", 2), alices);
    for (principal, version) in [("bob", 2), ("alice", 1)] {
        let answer = read_by(&moved, principal, version);
        assert!(missing(&answer), "{principal} at {version}: {answer}");
    }
    daemon.shutdown();
}

const DONE: &str = "eidnara-host workspace: the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes, a stored source message of a session that stands, the kept copy of a listed project file, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file\n";
const PENDING: &str = "the memories that the delete took have their text replaced in the store; with the cause records memories or waiting messages can be left, and with another cause a file that the cause names may still hold a text; a delete does not reach the stored history and prompt text of a session, the project's notes, a stored source message of a session that stands, the kept copy of a listed project file, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file\n";

/// Runs the command: its status, the member `erase` it printed, `null` for none, and its standard error.
fn delete_in(root: &Path, args: &[&str]) -> (i32, Value, String) {
    let args = [args, &["--operator", OPERATOR]].concat();
    let (status, stdout, stderr) = ended_under(root, delete_command(root, &args));
    (status, printed(&stdout), stderr)
}

/// I4 by the command: the daemon is killed between two batches, with rows left. The outcome is unknown, and the same
/// command on the next daemon takes what is left, a row written since among it, with no further commit of the request.
/// The operation key is worked by `sha256sum`: the label, then the operator behind its length. The daemon's log, a file
/// under the data root, gains no line with a count of what the second run took.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_kill_between_two_batches_is_unknown_and_the_same_command_takes_the_rest() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let mut daemon = start(&root);
    let project = unmapped_root("workspace-a");
    for part in 0..8 {
        let row = |row: usize| insert(&format!("row-{row}"), &format!("part{row}x"));
        let rows = (part * 256..(part + 1) * 256).map(row).collect();
        put(&daemon, &project, &format!("part-{part}"), rows).await;
    }
    let texts = needles(&root, &["row-0", "row-1000", "row-2047"]);
    let command = std::thread::spawn({
        let root = root.clone();
        move || delete_in(&root, &["--workspace", "workspace-a"])
    });
    let writer = hold_behind(&root, || !batches(&root).is_empty());
    let (taken, rest) = (batches(&root), left(&root));
    assert!(
        !taken.is_empty() && rest > 0,
        "{taken:?} batches, {rest} rows"
    );
    daemon.kill();
    let (status, line, stderr) = command.join().unwrap();
    assert_eq!((status, line), (1, Value::Null), "{stderr}");
    let end = "; the delete may have begun, so run the same command again\n";
    let unknown = stderr.starts_with("eidnara-host workspace: delete outcome unknown (");
    assert!(unknown && stderr.ends_with(end), "{stderr}");
    drop(writer);

    let daemon = start(&root);
    put(&daemon, &project, "late", vec![insert("late", "late")]).await;
    let log = || std::fs::read_to_string(root.join("daemon.log")).unwrap();
    let logged = log();
    assert!(logged.contains(" daemon: "), "the daemon's lines: {logged}");
    let answer = delete_in(&root, &["--workspace", "workspace-a"]);
    assert_eq!(answer, (0, done(), DONE.to_owned()));
    // No line that the daemon wrote meanwhile holds a number behind its time, so none holds a count.
    let since = log();
    let numbered = |line: &&str| {
        let said = line.split_once(" daemon: ").map_or(*line, |(_, said)| said);
        said.bytes().any(|byte| byte.is_ascii_digit())
    };
    let numbered: Vec<&str> = since[logged.len()..].lines().filter(numbered).collect();
    assert_eq!(numbered, Vec::<&str>::new());
    assert_eq!((left(&root), payload(&root, "late")), (0, marker()));
    assert_gone(&root, &texts);
    let of =
        "SELECT group_concat(substr(operation_key,-71)||' '||actor||' '||cause) FROM commit_log
              WHERE producer='eidnara-host'";
    let of: String = kernel(&root).query_row(of, [], |row| row.get(0)).unwrap();
    let key = "delete-459b7419c61eecdb6f8399b48157b6cbd2ee399065686acde2a3a79463057c4f";
    assert_eq!(of, format!("{key} operator workspace_delete_memory"));
    daemon.shutdown();
}

/// The command works where the project's memory is off, and names the project by the directory alone; read with memory
/// on again, nothing of it is left. While a reader holds the log back it is `pending` with status 1.
#[tokio::test]
async fn the_command_deletes_a_mapped_project_whose_memory_is_off() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let checkout = std::fs::canonicalize(scratch.path())
        .unwrap()
        .join("checkout");
    for directory in [".git", ".eidnara"] {
        std::fs::create_dir_all(checkout.join(directory)).unwrap();
    }
    let tier = checkout.join(".eidnara/eidnara.jsonc");
    std::fs::write(&tier, json!({"memory": {"enabled": false}}).to_string()).unwrap();
    let daemon = start(&root);
    put(&daemon, &checkout, "note", vec![insert("note", "note")]).await;
    let texts = needles(&root, &["note"]);
    let reader = kernel(&root);
    let snapshot = "BEGIN; SELECT COUNT(*) FROM decisions";
    reader.execute_batch(snapshot).unwrap();
    let args = [
        "--workspace",
        "any id",
        "--directory",
        checkout.to_str().unwrap(),
    ];
    let held = delete_in(&root, &args);
    let line = format!("eidnara-host workspace: {SOON}; {PENDING}");
    assert_eq!(held, (1, pending("write_ahead_log"), line));
    drop(reader);
    assert_eq!(delete_in(&root, &args), (0, done(), DONE.to_owned()));
    assert_gone(&root, &texts);

    std::fs::remove_file(&tier).unwrap();
    put(&daemon, &checkout, "kept", vec![insert("kept", "kept")]).await;
    let mut gateway = GatewayProcess::start(&root, &[]);
    let mut mapped = bind("b-1", "any id");
    mapped["bind"]["directory"] = json!(checkout);
    mapped["bind"]["existing_project"] = json!(true);
    let handle = handle_of(&gateway.exchange(&mapped), "b-1");
    let found = |answer: Value| answer["results"].as_array().map(Vec::len);
    let kept = gateway.exchange(&find("f-1", &handle, "kept0001"));
    assert_eq!(found(kept), Some(1), "memory is on again");
    let gone = gateway.exchange(&find("f-2", &handle, "note0001"));
    assert_eq!(found(gone), Some(0));
    assert_eq!(gateway.finish().0, 0);
    daemon.shutdown();
}

/// A directory below a checkout's root names no memory for certain: OpenCode's plugin stores one of its own under it, and
/// the root's is another. The command refuses it and writes nothing, also where a link leads there. The line has the
/// directory as it was given and the root, with `?` for a control character. A second worktree and a directory outside a
/// repository are roots of their own, and lose their own memory alone. So does the checkout's root, by its path and by a
/// link to it. A path with `..` behind a link names one directory to a Bind and another one to every other program: it is
/// refused too.
#[tokio::test]
async fn a_directory_below_a_checkouts_root_is_refused_and_each_root_loses_its_own_memory() {
    let state = tempfile::tempdir().expect("a state root");
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let scratch = std::fs::canonicalize(scratch.path()).unwrap();
    let [checkout, worktree, plain, to_root, to_below] =
        ["checkout", "worktree", "plain", "to-root", "to-below"].map(|name| scratch.join(name));
    let (below, bell) = (checkout.join("api"), checkout.join("be\u{7}ll"));
    for directory in [&checkout.join(".git"), &below, &bell, &worktree, &plain] {
        std::fs::create_dir_all(directory).unwrap();
    }
    std::fs::write(worktree.join(".git"), "gitdir: elsewhere").unwrap();
    std::os::unix::fs::symlink(&checkout, &to_root).unwrap();
    std::os::unix::fs::symlink(&below, &to_below).unwrap();
    std::os::unix::fs::symlink(&below, plain.join("link")).unwrap();
    let daemon = start(&root);
    for (project, id) in [
        (&checkout, "of-root"),
        (&below, "of-below"),
        (&worktree, "of-worktree"),
        (&plain, "of-plain"),
    ] {
        put(&daemon, project, "note", vec![insert(id, id)]).await;
    }
    let named = |directory: &Path| {
        let directory = directory.to_str().unwrap();
        delete_in(&root, &["--workspace", "any id", "--directory", directory])
    };
    let stand = |ids: [&str; 4]| ids.map(|id| payload(&root, id) != marker());
    let ids = ["of-root", "of-below", "of-worktree", "of-plain"];
    let commits = || count(&root, "SELECT COUNT(*) FROM commit_log");

    let before = commits();
    let above = checkout.display();
    for (directory, shown) in [
        (&below, format!("{above}/api")),
        (&to_below, to_below.display().to_string()),
        (&bell, format!("{above}/be?ll")),
    ] {
        let refusal = format!(
            "eidnara-host workspace: delete refused: {shown} is inside {above}, and the delete would take all memory of {above}; give that folder if you mean it; nothing was written\n"
        );
        assert_eq!(named(directory), (1, Value::Null, refusal));
        assert_eq!((commits(), stand(ids)), (before, [true; 4]));
    }
    // The link leads into the checkout, whose root is then the parent of its target.
    let turned = plain.join("link/..");
    let refusal = format!(
        "eidnara-host workspace: delete refused: {} does not lead to {}, whose memory the delete would take; give the folder by its own path, without a link or ..; nothing was written\n",
        turned.display(),
        plain.display()
    );
    assert_eq!(named(&turned), (1, Value::Null, refusal));
    assert_eq!((commits(), stand(ids)), (before, [true; 4]));

    let taken = (0, done(), DONE.to_owned());
    assert_eq!(named(&worktree), taken);
    assert_eq!(stand(ids), [true, true, false, true]);
    assert_eq!(named(&plain), taken);
    assert_eq!(stand(ids), [true, true, false, false]);
    assert_eq!(named(&checkout), taken);
    assert_eq!(stand(ids), [false, true, false, false]);
    put(&daemon, &checkout, "later", vec![insert("later", "later")]).await;
    assert_eq!(named(&to_root), taken);
    let ids = ["of-root", "of-below", "later", "of-plain"];
    assert_eq!(stand(ids), [false, true, false, false]);
    daemon.shutdown();
}

/// A wrong argument is a usage error with status 2 that repeats no value, and `--key` is one here.
#[test]
fn a_wrong_argument_of_the_delete_is_a_usage_error() {
    let root = tempfile::tempdir().expect("a data root");
    let (workspace, operator) = (["--workspace", "zebrine"], ["--operator", "zebrine"]);
    let (long, wide) = ("o".repeat(513), "w".repeat(257));
    let deep = format!("/{}", "d".repeat(4096));
    let given = |rest: &[&'static str]| [&workspace[..], &operator[..], rest].concat();
    for (args, reason) in [
        (
            operator.to_vec(),
            "workspace delete-memory requires --workspace",
        ),
        (
            workspace.to_vec(),
            "workspace delete-memory requires --operator",
        ),
        (
            given(&["--key", "zebrine"]),
            "unknown workspace argument: --key",
        ),
        (
            given(&["--principal", "zebrine"]),
            "unknown workspace argument: --principal",
        ),
        (given(&["zebrine"]), "unknown workspace argument"),
        (given(&operator), "duplicate --operator"),
        (
            vec!["--workspace", "--operator", "zebrine"],
            "--workspace requires a value",
        ),
        (
            vec!["--workspace", "zebrine", "--operator", "--key"],
            "--operator requires a value",
        ),
        (
            vec!["--workspace", "zebrine", "--operator", "--principal"],
            "--operator requires a value",
        ),
        (
            vec!["--workspace", "", "--operator", "zebrine"],
            "--workspace requires a value",
        ),
        (
            vec!["--workspace", "zebrine", "--operator", "--help"],
            "--operator requires a value",
        ),
        (
            vec!["--workspace", "w", "--operator", "o", "--directory", &deep],
            "--directory requires an absolute path of at most 4096 bytes",
        ),
        (
            given(&["--directory", "zebrine"]),
            "--directory requires an absolute path of at most 4096 bytes",
        ),
        (
            vec!["--workspace", "w", "--operator", " \t"],
            "--operator requires 1 to 512 bytes that are not all blank",
        ),
        (
            vec!["--workspace", "w", "--operator", &long],
            "--operator requires 1 to 512 bytes that are not all blank",
        ),
        (
            vec!["--workspace", &wide, "--operator", "o"],
            "--workspace requires 1 to 256 bytes",
        ),
    ] {
        for act in ["delete-memory", "archive", "restore"] {
            let (status, stdout, stderr) = ended(workspace_command(root.path(), act, &args));
            assert_eq!(
                (status, stdout.as_str()),
                (2, ""),
                "{act} {args:?}: {stderr}"
            );
            let reason = reason.replace("delete-memory", act);
            let said = format!("eidnara-host: {reason}\nusage: eidnara-host <command>\n");
            assert!(stderr.starts_with(&said), "{act} {args:?}: {stderr}");
            assert!(
                !stderr.contains("zebrine") && !stderr.contains("data root: "),
                "{stderr}"
            );
        }
    }
}

/// The command for one person needs the name and sends nothing without it. Each line behind its arguments names the person
/// and the place, each quoted, a space at a name's end and a combining mark among it.
#[test]
fn the_delete_for_one_person_needs_a_name_and_says_it_again() {
    let root = tempfile::tempdir().expect("a data root");
    let root = std::fs::canonicalize(root.path()).expect("the root resolves");
    let run = |args: &[&str]| {
        let args = [&["--workspace", "ward", "--operator", "o"], args].concat();
        workspace_command(&root, "delete-person", &args)
    };
    for (args, reason) in [
        (&[][..], "workspace delete-person requires --principal"),
        (&["--principal", ""], "--principal requires a value"),
        (
            &["--principal", &"w".repeat(257)],
            "--principal requires 1 to 256 bytes",
        ),
    ] {
        let (status, stdout, stderr) = ended(run(args));
        let said = format!("eidnara-host: {reason}\nusage: eidnara-host <command>\n");
        assert_eq!((status, &*stdout), (2, ""), "{args:?}: {stderr}");
        assert!(stderr.starts_with(&said), "{args:?}: {stderr}");
    }
    let (checkout, below) = (root.join("app"), root.join("app/below"));
    std::fs::create_dir_all(checkout.join(".git")).expect("a checkout");
    std::fs::create_dir(&below).expect("a directory below its root");
    let (checkout, below) = (checkout.display(), below.to_str().expect("a UTF-8 path"));
    let inside = format!(
        "delete refused: {below} is inside {checkout}, and the delete would take all memory of {checkout}, as far as it is kept for that person alone; give that folder if you mean it; nothing was written; the person was \"jose\\u{{301}}\" in {below:?}"
    );
    let unreached = "delete refused with daemon_unreachable; nothing was written; the person was \"tovik \" in \"ward\"";
    for (args, reason) in [
        (&["--principal", "tovik "][..], unreached),
        (
            &["--principal", "jose\u{301}", "--directory", below],
            &inside,
        ),
    ] {
        let said = format!("eidnara-host workspace: {reason}\n");
        assert_eq!(ended_under(&root, run(args)), (1, String::new(), said));
    }
}

/// Each kind of end without a line on standard output has its one line on standard error and the status 1, and no
/// stream holds a value of the arguments. The run sends one request, the one that the ticket states but for its
/// `deadline_ms`, which the ruling on it set to 25,000 so that the answer comes within the client's 30 seconds. Its
/// digest is worked by `sha256sum` over the JSON text of the operator, the operation and the source kind.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_end_of_a_delete_without_a_line_says_whether_anything_was_written() {
    let state = private_dir();
    let root = std::fs::canonicalize(state.path()).expect("the root resolves");
    let args = [
        "--workspace",
        "zebrine-workspace",
        "--operator",
        "zebrine-op\u{e9}rator",
    ];
    let check = |line: &str| {
        let (status, stdout, stderr) = ended_under(&root, delete_command(&root, &args));
        let line = format!("eidnara-host workspace: {line}\n");
        assert_eq!((status, stdout.as_str(), stderr), (1, "", line));
    };
    check("delete refused with daemon_unreachable; nothing was written");
    let mut rootless = delete_command(&root, &args);
    rootless.env("XDG_DATA_HOME", "relative");
    let (status, _, stderr) = ended(rootless);
    let refused = "eidnara-host workspace: no data directory; nothing was written\n";
    assert_eq!((status, stderr.as_str()), (1, refused));

    let host = Scripted::answering(Value::Null);
    let publication = host_runtime::runtime_dir_path(Some(&root)).unwrap();
    let publication = publication.join(host_runtime::CONNECTION_FILE_NAME);
    let config = HostConfig {
        data_dir: Some(root.clone()),
        wire_digest: Some(host_runtime::wire_digest().to_owned()),
        ..HostConfig::default()
    };
    let stop = CancellationToken::new();
    let running = tokio::spawn(host_runtime::run(host.clone(), config, stop.clone()));
    let up = async {
        while host_runtime::Client::connect(&publication).await.is_err() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let up = tokio::time::timeout(Duration::from_secs(20), up).await;
    up.expect("the host answers");
    let state = |kind: &str, reason: &str| Ok(json!({"state": {"kind": kind, "reason": reason}}));
    let answer = |erase: Value| {
        Ok(
            json!({"state": {"kind": "available"}, "receipt": {"commit_seq": 7, "replayed": false},
            "known_as_of": 7, "tokens": [], "merged": [], "erase": erase}),
        )
    };
    let begun = "; the delete may have begun, so run the same command again";
    let unread = format!("delete outcome unknown (unrecognized_answer: reason_withheld){begun}");
    let holds = |member: &str, value: Value| {
        let mut changed = answer(done());
        changed.as_mut().unwrap()[member] = value;
        changed
    };
    let touched = json!([{"object_id": "other", "known_as_of": 7}]);
    for (given, line) in [
        (
            Err("invalid_params"),
            "delete rejected (host.invalid_params); nothing was written; a daemon older than this command answers so".to_owned(),
        ),
        (
            state("invalid", "invalid_input"),
            "delete rejected (invalid: invalid_input); nothing was written".to_owned(),
        ),
        (
            state("conflict", "zebrine-workspace"),
            "delete rejected (conflict: reason_withheld); nothing was written".to_owned(),
        ),
        (
            Err("server_busy"),
            "delete refused with host.server_busy; nothing was written".to_owned(),
        ),
        (
            state("unavailable", "store_busy"),
            format!("delete outcome unknown (unavailable: store_busy){begun}"),
        ),
        (
            Err("handler_failed"),
            format!("delete outcome unknown (host.handler_failed: reason_withheld){begun}"),
        ),
        (
            answer(json!({"state": "pending", "joined": []})),
            unread.clone(),
        ),
        (
            answer(json!({"state": "begun", "joined": []})),
            unread.clone(),
        ),
        (
            answer(json!({"state": "done", "joined": ["other"]})),
            unread.clone(),
        ),
        (holds("tokens", touched), unread.clone()),
        (holds("merged", json!(["other"])), unread.clone()),
        (holds("receipt", Value::Null), unread),
    ] {
        *host.answer.lock().unwrap() = given;
        check(&line);
    }
    // An operator in the form of a reason's word is withheld as the workspace's id is.
    *host.answer.lock().unwrap() = state("conflict", "zebrine-operator");
    let worded = ["--workspace", "zebrine", "--operator", "zebrine-operator"];
    let (status, stdout, stderr) = ended_under(&root, delete_command(&root, &worded));
    let line = "eidnara-host workspace: delete rejected (conflict: reason_withheld); nothing was written\n";
    assert_eq!((status, stdout.as_str(), stderr.as_str()), (1, "", line));
    *host.answer.lock().unwrap() = answer(pending("claim_artifacts"));
    let (status, stdout, stderr) = ended_under(&root, delete_command(&root, &args));
    let line = format!("eidnara-host workspace: {SOON}; {PENDING}");
    let printed = (status, printed(&stdout), stderr);
    assert_eq!(printed, (1, pending("claim_artifacts"), line));
    *host.answer.lock().unwrap() = answer(done());
    // The longest id and operator that the parser takes.
    let (id, operator) = ("w".repeat(256), "o".repeat(512));
    let longest = ["--workspace", &id, "--operator", &operator];
    assert_eq!(ended(delete_command(&root, &longest)).0, 0);
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let mut unread = delete_command(&root, &args);
    let output = unread.stdout(writer).output().unwrap();
    let line =
        "eidnara-host workspace: the delete has begun, and its line was not printed: broken pipe\n";
    let stderr = without_root(&root, &String::from_utf8(output.stderr).unwrap());
    assert_eq!((output.status.code(), stderr.as_str()), (Some(1), line));

    let mut requests = std::mem::take(&mut *host.requests.lock().unwrap());
    assert_eq!(requests.len(), 16, "one request a run");
    let mut request = requests.remove(15);
    let bound = request.as_object_mut().unwrap();
    assert!(bound.remove("session_id").is_some());
    let project = unmapped_root("zebrine-workspace");
    assert_eq!(bound.remove("project_root"), Some(json!(project)));
    assert_eq!(
        request,
        json!({
            "method": "kernel.commit",
            "intent": {
                "producer": "eidnara-host",
                "operation_key": "delete-4fe54e9878025b0c173022c6588a4f6b48aaa55b388fd2aa3fc5b8ad118e3746",
                "request_digest": "4409f7004a48375419cb9590fe4b4d7d772f97d7dc6fa6453b7a020023201a05",
                "actor": "operator",
                "cause": "workspace_delete_memory",
            },
            "tokens": [],
            "operations": [{"op": "erase_project", "operator_id": "zebrine-op\u{e9}rator"}],
            "source_kind": "assistant",
            "deadline_ms": 25_000,
        })
    );

    // An archive and a restore go through the same sender and end each in the act's own word.
    for act in ["archive", "restore"] {
        let unknown = |words: &str| {
            format!(
                "{act} outcome unknown ({words}); the {act} may have been written, so run the same command again"
            )
        };
        let mut carries = state("invalid", "not_found");
        carries.as_mut().unwrap()["archive"] = json!({"state": "open"});
        let other = if act == "archive" {
            json!({"state": "open"})
        } else {
            json!({"state": "archived", "operator_id": "other", "at_ms": 7})
        };
        let mut overtaken = answer(Value::Null);
        overtaken.as_mut().unwrap()["archive"] = other;
        for (given, line) in [
            (
                Err("invalid_params"),
                format!(
                    "{act} rejected (host.invalid_params); nothing was written; a daemon older than this command answers so"
                ),
            ),
            (
                state("invalid", "invalid_input"),
                format!("{act} rejected (invalid: invalid_input); nothing was written"),
            ),
            (
                state("unavailable", "store_busy"),
                unknown("unavailable: store_busy"),
            ),
            (carries, unknown("invalid: not_found")),
            (
                overtaken,
                format!(
                    "{act} applied, and another order has changed the state since; read it with `workspace show`"
                ),
            ),
        ] {
            *host.answer.lock().unwrap() = given;
            let line = format!("eidnara-host workspace: {line}\n");
            let ended = ended_under(&root, workspace_command(&root, act, &args));
            assert_eq!(ended, (1, String::new(), line));
        }
    }
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}

/// The delete for one person against a host that answers as told. The count comes ahead of it, and an answer that gives no
/// three numbers ends the command with no delete sent: no object, no `principal`, one without a number and ones with another
/// value than a whole number in a number's place. The three alone are printed, and `show` with no name prints none. An answer to the delete that does not
/// say whether anything was found leaves the outcome unknown. Each other line is compared whole, and the library sends
/// nothing for an order that names a person for another act, or none for this one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_persons_delete_is_sent_behind_a_whole_count_alone_and_says_what_it_found() {
    let root = private_dir();
    let root = std::fs::canonicalize(root.path()).expect("the root resolves");
    let host = Scripted::answering(Value::Null);
    let wire = host_runtime::wire_digest().to_owned();
    let (stop, running) = host.serve(&root, Some(wire)).await;
    let args = [
        "--workspace",
        "w",
        "--principal",
        "zebrine",
        "--operator",
        "o",
    ];
    let run = || ended_under(&root, workspace_command(&root, "delete-person", &args));
    let whose = "the person was \"zebrine\" in \"w\"\n";
    let counted = |answer: Value| {
        (host.answers.lock().unwrap()).insert("kernel.project.show", answer);
    };
    let count = |person: Value| {
        json!({
            "state": {"kind": "available"}, "memories": 9, "kept_for_one_principal": 5,
            "archive": {"state": "open"}, "principal": person,
        })
    };
    let refused = "delete refused with unrecognized_answer; nothing was written";
    for answer in [
        json!([]),
        count(Value::Null),
        count(json!({"kept": 3, "waiting": 1})),
        count(json!({"kept": -3, "waiting": 1, "written_for_all": 2})),
        count(json!({"kept": 3, "waiting": 0.5, "written_for_all": 2})),
        count(json!({"kept": 3, "waiting": 1, "written_for_all": "2"})),
    ] {
        counted(answer);
        let said = format!("eidnara-host workspace: {refused}; {whose}");
        assert_eq!(run(), (1, String::new(), said));
    }
    let sent = std::mem::take(&mut *host.requests.lock().unwrap());
    let is_count = |sent: &Value| sent["method"] == "kernel.project.show" && sent["own"] == true;
    assert!(sent.len() == 6 && sent.iter().all(is_count), "{sent:?}");

    let person = json!({"kept": 3, "waiting": 1, "written_for_all": 2});
    let mut further = person.clone();
    further["text"] = json!("further");
    counted(count(further));
    let shown = ended_under(&root, workspace_command(&root, "show", &args[..2]));
    let (line, read) = (
        "{\"memories\":9,\"kept_for_one_person\":5,\"state\":\"open\"}\n",
        "eidnara-host workspace: read; nothing was written\n",
    );
    assert_eq!(shown, (0, line.to_owned(), read.to_owned()));
    let plain = std::mem::take(&mut *host.requests.lock().unwrap());
    assert!(
        plain.len() == 1 && plain[0].get("own").is_none(),
        "{plain:?}"
    );
    let answers = |erase: &Value| {
        *host.answer.lock().unwrap() = Ok(json!({
            "state": {"kind": "available"}, "receipt": {"commit_seq": 7, "replayed": false},
            "known_as_of": 7, "tokens": [], "merged": [], "erase": erase,
        }));
    };
    let with = |mut erase: Value, member: &str, value: Value| {
        erase[member] = value;
        erase
    };
    for erase in [
        done(),
        pending("claim_artifacts"),
        with(done(), "cause", json!("records")),
        with(done(), "found", json!("true")),
        with(done(), "found", Value::Null),
        with(pending("records"), "found", json!(false)),
        with(pending("records"), "found", Value::Null),
        with(
            with(done(), "cause", json!("records")),
            "found",
            json!(true),
        ),
    ] {
        answers(&erase);
        let (status, stdout, stderr) = run();
        let unknown = "eidnara-host workspace: delete outcome unknown (unrecognized_answer: ";
        assert_eq!((status, &*stdout), (1, ""), "{stderr}");
        assert!(stderr.starts_with(unknown), "{stderr}");
    }
    let applied = "the delete is applied to what is kept for that person alone and to what waited under that name; it does not reach what that person wrote for the whole workspace, what a host or a harness that still runs under that name hands in from now on, or what a delete of the whole workspace's memory leaves, such as the stored history and prompt text of a session";
    let nothing = "this run dropped no waiting message of that name and met no record that is or was kept for that person alone; where no earlier run took what there was, look at how the host or the user file writes the name";
    let counts = "as the run began, memories kept for that person alone: 3, memories that the person wrote for the whole workspace: 2, waiting messages, a long one by its parts: 1";
    let left = format!("{SOON}; {}", PENDING.trim_end());
    let again = format!(
        "run the same command again to take what is left; {}",
        PENDING.trim_end()
    );
    let rebuild = format!(
        "this command starts no rebuild of search: run `eidnara-host search rebuild`, wait until `eidnara-host search status` reads `admitted` and `current`, and then run the same command again; where the rebuild is not recorded or the status does not get there, as while search is turned off or is built behind a start, the README says what to do; {}",
        PENDING.trim_end()
    );
    for (mut erase, found, status, said) in [
        (done(), Some(true), 0, applied.to_owned()),
        (done(), Some(false), 0, format!("{nothing}; {applied}")),
        (pending("claim_artifacts"), Some(true), 1, left),
        (pending("records"), None, 1, again),
        (pending("search_projection"), Some(false), 1, rebuild),
    ] {
        if let Some(found) = found {
            erase["found"] = json!(found);
        }
        answers(&erase);
        erase["person"] = person.clone();
        let (code, stdout, stderr) = run();
        assert_eq!((code, printed(&stdout)), (status, erase));
        assert_eq!(
            stderr,
            format!("eidnara-host workspace: {said}; {counts}; {whose}")
        );
    }
    let sent = std::mem::take(&mut *host.requests.lock().unwrap());
    assert_eq!(sent.len(), 2 * (8 + 5), "a count and a delete for each run");
    let operation = json!([{"op": "erase_project", "operator_id": "o", "own": true}]);
    for run in sent.chunks(2) {
        assert!(is_count(&run[0]), "{}", run[0]);
        assert_eq!(run[1]["method"], "kernel.commit");
        assert_eq!(run[1]["operations"], operation);
        assert_eq!(run[1]["intent"]["cause"], "workspace_delete_person");
    }

    let publication = host_runtime::runtime_dir_path(Some(&root)).unwrap();
    let publication = publication.join(host_runtime::CONNECTION_FILE_NAME);
    let config = portable_gateway::GatewayConfig::new(publication);
    let routes = host.routes.lock().unwrap().len();
    use portable_gateway::MemoryAct;
    for (act, principal) in [
        (MemoryAct::Delete, Some("zebrine")),
        (MemoryAct::Archive, Some("zebrine")),
        (MemoryAct::Restore, Some("zebrine")),
        (MemoryAct::DeletePerson, None),
    ] {
        let order = portable_gateway::MemoryOrder {
            act,
            workspace: "w".to_owned(),
            directory: None,
            principal: principal.map(str::to_owned),
            operator: "o".to_owned(),
        };
        let refused = order.send(&config).await.map(|(_, done)| done).unwrap_err();
        assert!(
            refused.contains("refused with malformed_request"),
            "{refused}"
        );
    }
    assert_eq!(
        host.routes.lock().unwrap().len(),
        routes,
        "a route was opened"
    );
    stop.cancel();
    running.await.unwrap().expect("the host ends");
}

/// Beside a search projection that was built ahead of the request, with the claim consumer behind: a project of which
/// the store holds nothing is `done`, since nothing of it was removed. One whose records a delete took is `pending`,
/// and stays so for the same request with no row left, until the projection is rebuilt and the consumer has run. So it is
/// for the delete of what one person alone reads, which leaves the workspace's note, and for a name that nothing is kept
/// under.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn only_a_project_never_written_is_done_beside_an_earlier_projection() {
    let daemon = projection::start().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let mut own = insert("his", "his");
    own["spec"]["principal_only"] = json!(true);
    let his = bind_as(
        &daemon,
        10,
        daemon.project(),
        "test",
        SESSION,
        Some("tovik"),
    )
    .await;
    let asks = |operation| commit_request(daemon.project(), "his", "his", vec![operation]);
    erased(&daemon.call_on(his, asks(own)).await);
    let his_texts = needles(daemon.data_home(), &["his"]);
    materialize(&store);
    projection::rebuild(&daemon).await;
    let texts = needles(daemon.data_home(), &["note"]);
    let elsewhere = tempfile::tempdir().unwrap();
    let elsewhere = std::fs::canonicalize(elsewhere.path()).unwrap();
    let route = daemon.bind_root(9, &elsewhere).await;
    let never = commit_request(&elsewhere, "delete", "delete", vec![delete()]);
    for _ in 0..2 {
        assert_eq!(erased(&daemon.call_on(route, never.clone()).await), &done());
    }
    // A family of a commit that the Kernel store has not reached, as a restore leaves one, can hold the texts of a
    // project that the store no longer knows.
    let families = daemon.data_home().join("search-families");
    let mut entries = std::fs::read_dir(&families).unwrap();
    let certificate = entries.find_map(|entry| {
        let certificate = entry.unwrap().path().join("bootstrap.json");
        certificate.is_file().then_some(certificate)
    });
    let certificate = certificate.unwrap();
    let mut foreign: Value = serde_json::from_slice(&std::fs::read(&certificate).unwrap()).unwrap();
    foreign["seed"]["snapshot_commit_seq"] = json!(daemon.tip() + 100);
    let seed: SeedVerification = serde_json::from_value(foreign["seed"].clone()).unwrap();
    let another = families.join(seed.stage_manifest().digest());
    std::fs::create_dir_all(another.join("search")).unwrap();
    std::fs::copy(&certificate, another.join("bootstrap.json")).unwrap();
    std::fs::write(another.join("bootstrap.json"), foreign.to_string()).unwrap();
    std::fs::write(another.join("search/search.sqlite"), b"").unwrap();
    let answer = daemon.call_on(route, never.clone()).await;
    assert_eq!(erased(&answer), &pending("search_projection"));
    std::fs::remove_dir_all(&another).unwrap();
    assert_eq!(erased(&daemon.call_on(route, never).await), &done());

    let found = |mut answer: Value, found: bool| {
        answer["found"] = json!(found);
        answer
    };
    let another = bind_as(
        &daemon,
        11,
        daemon.project(),
        "test",
        SESSION,
        Some("Tovik"),
    )
    .await;
    let waits = found(pending("search_projection"), true);
    for (route, answers) in [
        (another, found(done(), false)),
        (his, waits.clone()),
        (his, waits),
    ] {
        let answer = daemon.call_on(route, asks(own_delete())).await;
        assert_eq!(erased(&answer), &answers);
    }
    materialize(&store);
    projection::rebuild(&daemon).await;
    materialize(&store);
    let answer = daemon.call_on(his, asks(own_delete())).await;
    assert_eq!(erased(&answer), &found(done(), true));
    assert_gone(daemon.data_home(), &his_texts);
    assert_ne!(payload(daemon.data_home(), "note"), marker());

    for _ in 0..2 {
        let answer = write(&daemon, "delete", vec![delete()]).await;
        assert_eq!(answer["erase"], pending("search_projection"));
        assert_eq!(left(daemon.data_home()), 0);
    }
    materialize(&store);
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], pending("search_projection"));
    projection::rebuild(&daemon).await;
    materialize(&store);
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!(answer["erase"], done());
    assert_gone(daemon.data_home(), &texts);
    daemon.shutdown().await;
}

/// A caller spends the words of a batch's key ahead of time under the daemon's own producer, in the family of its own
/// erases. That is no batch's key: the delete is `done`, and its own batch takes the rows.
#[tokio::test]
async fn a_callers_intent_names_no_batch() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let notes = vec![insert("note", "note"), insert("other", "other")];
    write(&daemon, "notes", notes).await;
    let request = daemon.tip() + 2;
    let key = format!("batch:{request}@{request}");
    let mut ahead = commit_request(daemon.project(), &key, "ahead", vec![erase("other")]);
    ahead["intent"]["producer"] = json!(DAEMON);
    assert_eq!(erased(&daemon.call(ahead).await), &done());
    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!((&answer["erase"], left(root)), (&done(), 0));
    assert_eq!(answer["receipt"]["commit_seq"], request);
}

/// A stored batch that took nothing answers under the key of the next one, and no commit moves that key: the call ends
/// at once with `records`, and not at its deadline.
#[tokio::test]
async fn a_replayed_batch_ends_the_call() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let request = daemon.tip() + 2;
    let digest = daemon.project_digest();
    let key = format!("{digest}:erase_batch:{request}@{request}");
    let mut spent = intent(&key);
    (spent.producer, spent.request_digest) = (DAEMON.to_owned(), sha256_hex(key.as_bytes()));
    let spent = daemon.store().commit(spent, |_| Ok(String::new()));
    spent.unwrap();
    let mut request = commit_request(daemon.project(), "delete", "delete", vec![delete()]);
    request["deadline_ms"] = json!(30_000);
    let begun = Instant::now();
    assert_eq!(erased(&daemon.call(request).await), &pending("records"));
    assert!(begun.elapsed() < Duration::from_secs(15) && left(root) == 1);

    // Spent under another digest, the key refuses the batch. The answer is no rejection: the request's commit stands.
    let request = daemon.tip() + 2;
    let mut spent = intent(&format!("{digest}:erase_batch:{request}@{request}"));
    spent.producer = DAEMON.to_owned();
    let spent = daemon.store().commit(spent, |_| Ok(String::new()));
    spent.unwrap();
    let refused = daemon.commit("anew", vec![delete()]).await;
    let unavailable = json!({"state": {"kind": "unavailable", "reason": "store_unavailable"}});
    assert_eq!(refused, unavailable);
    assert_eq!((daemon.tip(), left(root)), (request, 1));
}

/// A key that a `done` delete spent under the resolved root answers for no request that names the link: the refusal
/// stands ahead of the receipt's look-up, so the link's spelling replays nothing, where the resolved form replays.
#[tokio::test]
async fn a_spent_key_under_the_links_spelling_is_refused_and_replays_nothing() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let links = tempfile::tempdir().unwrap();
    let link = links.path().join("link");
    std::os::unix::fs::symlink(daemon.project(), &link).unwrap();
    let route = daemon.bind_root(9, &link).await;
    let asked = async |root: &Path| {
        let request = commit_request(root, "delete", "delete", vec![delete()]);
        daemon.call_on(route, request).await
    };
    let spent = asked(daemon.project()).await;
    assert_eq!(erased(&spent), &done());
    let commit = &spent["receipt"]["commit_seq"];
    let replayed = asked(daemon.project()).await;
    assert_eq!(
        replayed["receipt"],
        json!({"commit_seq": commit, "replayed": true})
    );
    let tip = daemon.tip();
    let refused = json!({"state": {"kind": "invalid", "reason": "project_mismatch"}});
    assert_eq!(asked(&link).await, refused);
    assert_eq!(daemon.tip(), tip);
}

/// A live decision of another project that cites evidence of the deleted one keeps that evidence with its artifact, and
/// the delete `pending` with `claim_artifacts`, also where a record of the other project has the same words, so that
/// other live evidence names the bytes. Behind that decision's retirement the repeat is `done`, and the artifact stays
/// only where the other project's record holds its bytes.
#[tokio::test]
async fn a_citation_by_another_projects_decision_keeps_the_delete_pending() {
    for shared in [false, true] {
        let daemon = KernelDaemon::start().await;
        let (root, store) = (daemon.data_home(), daemon.store());
        ClaimMaterializer::register(&store, NOW).unwrap();
        write(&daemon, "ours", vec![insert("ours", "same")]).await;
        materialize(&store);
        let cited = evidence_of(root, &prose("same", 12));
        let elsewhere = tempfile::tempdir().unwrap();
        let route = daemon.bind_root(9, elsewhere.path()).await;
        let asked = async |key: &str, operations: Vec<Value>| {
            let request = commit_request(elsewhere.path(), key, key, operations);
            let answer = daemon.call_on(route, request).await;
            assert_eq!(state_kind(&answer), "available", "{answer}");
        };
        let mut theirs = vec![insert("citer", "citer")];
        if shared {
            theirs.push(insert("theirs", "same"));
        }
        asked("theirs", theirs).await;
        cite(&store, "dec-citer", &cited);
        materialize(&store);
        let same = sha256_hex(prose("same", 12).as_bytes());
        let object = format!("artifacts/objects/{}/{}", &same[..2], &same[2..]);
        let object = root.join("eidnara/context/kernel").join(object);
        let others = live(root, "evidence") - 2;

        write(&daemon, "delete", vec![delete()]).await;
        materialize(&store);
        let held = write(&daemon, "delete", vec![delete()]).await;
        assert_eq!(held["erase"], pending("claim_artifacts"), "{shared}");
        assert_eq!(live(root, "evidence"), others + 1, "{shared}");
        assert!(object.is_file(), "{shared}");
        asked("retire", vec![retire_decision("citer")]).await;
        materialize(&store);
        write(&daemon, "delete", vec![delete()]).await;
        materialize(&store);
        let answer = write(&daemon, "delete", vec![delete()]).await;
        assert_eq!(answer["erase"], done(), "{shared}");
        assert_eq!(object.exists(), shared);
    }
}

/// What a delete leaves (Section 7.17): a source message that source capture stored under the project's scope and the
/// kept copy of a listed project file, each with its descriptor, its evidence and its artifact, and the record that a
/// session was served a decision which the delete takes. Each row that names one of them, and each artifact's file,
/// stand unchanged behind `done`.
///
/// Rejects a delete that takes every source under the project's scope, and one that takes a document's copy with the
/// memories, which the delete's own line says that it does not reach.
#[tokio::test]
async fn a_delete_leaves_a_stored_source_message_and_a_record_of_what_was_served() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let said = "The stored source message names port 4321zq.";
    let entry = json!({
        "type": "message", "id": "m-1", "parentId": null, "timestamp": "2026-04-27T10:32:43.588Z",
        "message": {"role": "user", "content": said, "timestamp": 5_500},
    });
    let served_at = daemon.tip();
    let placed = std::cell::RefCell::new(Vec::new());
    let place = store.commit(intent("placed"), |envelope| {
        let (project_digest, scope) = ensure_route_scope(envelope, daemon.project())?;
        ensure_domain(envelope, "harness-capture")?;
        let served = envelope.insert_use_outcome(UseOutcomeSpec {
            project_digest: project_digest.clone(),
            harness: "pi".to_owned(),
            session_id: SESSION.to_owned(),
            served_set_digest: kernel::served_set_digest(["note"]),
            composition_revision: 1,
            served_commit_seq: served_at,
            session_role: SessionRole::Primary,
            recorded_at: NOW,
            decision_object_ids: vec!["note".to_owned()],
        })?;
        *placed.borrow_mut() = vec![project_digest, scope, served];
        Ok(String::new())
    });
    place.unwrap();
    let [project_id, scope, served] = placed.into_inner().try_into().unwrap();
    let session = SessionIdentity {
        project_id,
        harness: Harness::Pi,
        session_id: SESSION.to_owned(),
    };
    let publisher = SourcePublisher {
        kernel: &store,
        domain_id: "harness-capture",
        scope_id: Some(&scope),
        egress: ProviderEgress::LocalOnly,
        sensitivity: Sensitivity::Sensitive,
    };
    let units = pi_units(&session, &entry).unwrap();
    assert_eq!(units.len(), 1);
    let source = publisher.publish(&units[0], NOW).unwrap();
    // The copy of a listed file, as source capture publishes it: a document of the project, under the same scope.
    let listed = "The listed file names port 8765zq in its second chapter.";
    let document = SourceUnit {
        class: OccurrenceClass::RepositoryDocuments,
        identity: vec![
            ("project_id", session.project_id.clone()),
            ("repository_id", "a-repository".to_owned()),
            ("relative_path", "ARCHITECTURE.md".to_owned()),
        ],
        revision: "1".to_owned(),
        representation: Representation::Text,
        text: listed.to_owned(),
        role: "document".to_owned(),
        not_typed: false,
        outcome: None,
    };
    let copy = publisher.publish(&document, NOW).unwrap();
    let marks = [
        source.object_id,
        source.evidence_object_id,
        source.evidence_id,
        copy.object_id,
        copy.evidence_object_id,
        copy.evidence_id,
        served,
    ];
    let kept = || {
        let mut rows = rows(root);
        rows.retain(|_, lines| {
            lines.retain(|line| marks.iter().any(|mark| line.contains(mark)));
            !lines.is_empty()
        });
        let mut files = holding(root, &[said, listed]);
        for files in &mut files {
            files.retain(|file| file.contains("artifacts/objects"));
        }
        (rows, files)
    };
    // The decision that the delete takes cites the copy, which stands behind the end of that citation too.
    cite(&store, "dec-note", &marks[5]);
    let stood = kept();
    // Each of the two has rows of its own: the message's marks stand ahead of the document's.
    for (table, mark) in ["observations", "object_registry", "evidence_meta"]
        .into_iter()
        .cycle()
        .zip(&marks[..6])
    {
        let named = |line: &String| line.contains(mark.as_str());
        assert!(stood.0[table].iter().any(named), "{table}: {mark}");
    }
    let tables = [
        "observations",
        "evidence_meta",
        "use_outcomes",
        "use_outcome_decisions",
    ];
    for table in tables {
        assert!(stood.0.contains_key(table), "{table}: {stood:?}");
    }
    assert!(stood.1.iter().all(|files| files.len() == 1), "{stood:?}");
    assert_eq!((live(root, "observation"), live(root, "evidence")), (2, 2));

    let answer = write(&daemon, "delete", vec![delete()]).await;
    assert_eq!((&answer["erase"], left(root)), (&done(), 0));
    assert_eq!(kept(), stood);
    assert_eq!((live(root, "observation"), live(root, "evidence")), (2, 2));
}
