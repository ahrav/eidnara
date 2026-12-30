//! The files that the claim materializer published from a record. The daemon of these tests runs no claim maintenance;
//! each test runs the production materializer on the daemon's store, as the search lifecycle's owner does.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use daemon::claim_sources::{
    CLAIM_CONSUMER, ClaimMaterializer, ClaimSubject, MaterializationEnd, claim_units,
};
use daemon::dispatch::PreparedOutcome;
use daemon::harness_sources::SourcePublisher;
use daemon::kernel_route_fixtures::{ingest_request, intent, sha256_hex};
use daemon::search_lifecycle_owner::CLAIM_SLICE_BOUNDS;
use kernel::{
    ArtifactIngestRequest, ArtifactStorageStep, CommitPageBounds, DecisionEventPayload,
    DecisionEventSpec, KernelStore, ProviderEgress, Sensitivity,
};
use serde_json::json;
use tokio_util::sync::CancellationToken;

use super::route::{write, write_within};
use super::scene::*;
use super::support::kernel_daemon::{KernelDaemon, commit_request, retire_decision};
use super::support::query_route::commit_bounds;

pub const OBJECTS: &str = "eidnara/context/kernel/artifacts/objects";
pub const NOW: i64 = 1_700_000_000_000;

/// The daemon with the claim consumer registered ahead of every record.
pub async fn start() -> KernelDaemon {
    let daemon = KernelDaemon::start().await;
    ClaimMaterializer::register(&daemon.store(), NOW).unwrap();
    daemon
}

/// Runs episodes until the consumer has passed its own publications too.
pub fn materialize(store: &KernelStore) {
    materialize_within(store, commit_bounds());
}

pub fn materialize_within(store: &KernelStore, bounds: CommitPageBounds) {
    loop {
        let report = ClaimMaterializer::new(store, ProviderEgress::LocalOnly)
            .run_episode(bounds, NOW)
            .unwrap();
        assert!(
            matches!(report.end, MaterializationEnd::ReachedTarget),
            "{report:?}"
        );
        if report.acknowledged_through == store.tip().unwrap() {
            return;
        }
    }
}

/// Waits in a thread of its own until `committed` holds and then takes `step`. A step of the claim consumer's stands in
/// for the daemon's own runner, which looks for new commits every few seconds.
pub fn behind(
    committed: impl Fn() -> bool + Send + 'static,
    step: impl FnOnce() + Send + 'static,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !committed() {
            assert!(Instant::now() < deadline, "never committed");
            std::thread::sleep(Duration::from_millis(1));
        }
        step();
    })
}

/// Records that the consumer has to publish ahead of a commit behind them, each with files of its own.
pub fn others(tag: &str) -> Vec<serde_json::Value> {
    (0..24)
        .map(|row| insert(&format!("{tag}-{row}"), &format!("{tag}{row}x")))
        .collect()
}

/// The object file of the artifact whose bytes are `text`.
pub fn object(daemon: &KernelDaemon, text: &str) -> PathBuf {
    let digest = sha256_hex(text.as_bytes());
    let objects = daemon.data_home().join(OBJECTS);
    objects.join(&digest[..2]).join(&digest[2..])
}

/// Whether an artifact of exactly the bytes `text` stands.
pub fn published(daemon: &KernelDaemon, text: &str) -> bool {
    std::fs::read(object(daemon, text)).is_ok_and(|bytes| bytes == text.as_bytes())
}

/// Reads the units of `object_id` now, as a materializer does ahead of its publication, and publishes them when called.
pub fn late_publisher(daemon: &KernelDaemon, object_id: &str) -> impl FnOnce() + use<> {
    let store = daemon.store();
    let ids = [object_id.to_string()];
    let decision = store
        .decisions_for_objects_as_of(&ids, daemon.tip())
        .unwrap()
        .remove(0);
    let (_, states) = store.object_states(&ids).unwrap();
    let subject = ClaimSubject::from_object(&states[0].as_ref().unwrap().object).unwrap();
    let units = claim_units(&subject, &decision).unwrap().units;
    move || {
        let publisher = SourcePublisher {
            kernel: &store,
            domain_id: &subject.domain_id,
            scope_id: decision.scope_id.as_deref(),
            egress: ProviderEgress::LocalOnly,
            sensitivity: subject.sensitivity,
        };
        for unit in &units {
            publisher.publish(unit, NOW).unwrap();
        }
    }
}

/// The one evidence that the materializer published for the bytes `text`.
pub fn evidence_of(root: &Path, text: &str) -> String {
    let sql = "SELECT evidence_id FROM evidence_meta WHERE artifact_digest=?1
               GROUP BY artifact_digest HAVING COUNT(*)=1";
    kernel(root)
        .query_row(sql, [sha256_hex(text.as_bytes())], |row| row.get(0))
        .unwrap()
}

/// Has the live decision `decision_id` cite the evidence.
pub fn cite(store: &KernelStore, decision_id: &str, evidence: &str) {
    let key = format!("cite:{decision_id}:{evidence}");
    let cite = store.commit(intent(&key), |envelope| {
        let event = DecisionEventSpec {
            event_kind: "support".to_string(),
            payload: DecisionEventPayload {
                summary: "cited".to_string(),
            },
            evidence_id: Some(evidence.to_string()),
            recorded_at: NOW,
        };
        envelope.append_decision_event(decision_id, event)?;
        Ok(String::new())
    });
    cite.unwrap();
}

/// How many objects of `kind` are live.
pub fn live(root: &Path, kind: &str) -> i64 {
    let sql = "SELECT COUNT(*) FROM object_registry
               WHERE object_kind=?1 AND invalidated_commit_seq IS NULL";
    kernel(root)
        .query_row(sql, [kind], |row| row.get(0))
        .unwrap()
}

/// LC1 over what a real build adds: each revision's texts stand as files of their own. The first erase answers
/// `pending`, since the consumer has yet to pass it; behind one more run of the materializer, which reads the erase's
/// changes and publishes the next record, the repeat answers `done` and no file holds a text. The same words written
/// again are published and served like any other memory.
#[tokio::test]
async fn an_erase_removes_what_the_claim_materializer_published() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    // Of a kind that is published as a promoted memory too: two units hold the summary.
    let kind = |mut operation: serde_json::Value| {
        operation["spec"]["decision_kind"] = json!("PROJECT_RULES");
        operation
    };
    write(&daemon, "note", vec![kind(insert("note-1", "note"))]).await;
    let newer = kind(supersede("note-1", "note-2", 2, &prose("newer", 12)));
    write(&daemon, "correct", vec![newer]).await;
    materialize(&store);
    let texts = needles(root, &["note-1", "note-2"]);
    let written = [prose("note", 12), prose("notewhy", 12), prose("newer", 12)];
    for text in &written {
        assert!(published(&daemon, text));
    }

    assert_eq!(live(root, "evidence"), 5, "three units and two");
    // A reader holds the log as well: the claims are named ahead of it.
    let reader = kernel(root);
    let snapshot = "BEGIN; SELECT COUNT(*) FROM commit_log;";
    reader.execute_batch(snapshot).unwrap();
    let first = write(&daemon, "erase", vec![erase("note-2")]).await;
    assert_eq!(first["erase"], pending("claim_artifacts"));
    drop(reader);
    write(&daemon, "next", vec![insert("next", "next")]).await;
    materialize(&store);
    assert!(published(&daemon, &prose("next", 12)));
    let again = write(&daemon, "erase", vec![erase("note-2")]).await;
    assert_eq!(again["erase"], done());
    assert_gone(root, &texts);
    let tip = daemon.tip();
    let settled = write(&daemon, "erase", vec![erase("note-2")]).await;
    assert_eq!((&settled["erase"], daemon.tip()), (&done(), tip));
    // A new key makes a new commit, and the consumer stands one commit short of it with no claim of the record left:
    // the erase is `pending` until the consumer stands at that commit, and `done` once it does.
    let anew = write(&daemon, "erase-anew", vec![erase("note-2")]).await;
    let short = (&pending("claim_artifacts"), tip + 1);
    assert_eq!((&anew["erase"], daemon.tip()), short);
    materialize(&store);
    let anew = write(&daemon, "erase-anew", vec![erase("note-2")]).await;
    assert_eq!((&anew["erase"], daemon.tip()), (&done(), tip + 1));

    write(&daemon, "write-again", vec![insert("note-again", "note")]).await;
    materialize(&store);
    for text in &written[..2] {
        assert!(published(&daemon, text));
    }
    let served = daemon
        .read("explicit_search", None, Some(&["note-again"]))
        .await;
    let summary = &served["rows"][0]["decision"]["payload"]["summary"];
    assert_eq!(summary, &json!(prose("note", 12)));
}

/// The first call of an erase with time to wait answers `done`, and no file holds a text then: the consumer passes the
/// erase's commit while the call waits for it. It has other records to publish ahead of that commit, so a call that
/// looks once, right behind the commit, finds it behind.
#[tokio::test]
async fn an_erase_that_worked_answers_done_at_its_first_call() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    let texts = needles(root, &["note"]);
    assert!(published(&daemon, &prose("note", 12)));
    write(&daemon, "others", others("others")).await;
    let tip = daemon.tip();
    let consumer = behind(
        {
            let store = Arc::clone(&store);
            move || store.tip().unwrap() > tip
        },
        move || materialize_within(&store, CLAIM_SLICE_BOUNDS.commits),
    );
    let first = write_within(&daemon, "erase", erase("note"), 30_000).await;
    assert_eq!(first["erase"], done());
    consumer.join().unwrap();
    assert_eq!(first["receipt"]["replayed"], false);
    assert_gone(root, &texts);
}

/// Where the consumer never passes the erase's commit, the wait for it ends ahead of the deadline: the call answers
/// `pending`, with the claims retired and no checkpoint missed. The same erase sent again, with a consumer that runs,
/// is `done` and makes no further commit of the request.
#[tokio::test]
async fn an_erase_whose_consumer_never_passes_is_pending_with_its_claims_retired() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    let stood = (live(root, "observation"), live(root, "evidence"));
    assert_eq!(stood, (2, 2));
    let tip = daemon.tip();
    let first = write_within(&daemon, "erase", erase("note"), 6_000).await;
    assert_eq!(first["erase"], pending("claim_artifacts"));
    let retired = (live(root, "observation"), live(root, "evidence"));
    assert_eq!(
        (retired, daemon.tip()),
        ((0, 0), tip + 2),
        "one more for the claims"
    );
    let log = std::fs::metadata(root.join(KERNEL_LOG)).unwrap();
    assert_eq!(log.len(), 0, "the checkpoint ran");

    // As above, a call that looks once finds the consumer behind.
    write(&daemon, "others", others("others")).await;
    let consumer =
        std::thread::spawn(move || materialize_within(&store, CLAIM_SLICE_BOUNDS.commits));
    let again = write_within(&daemon, "erase", erase("note"), 30_000).await;
    assert_eq!(again["erase"], done());
    consumer.join().unwrap();
    assert_eq!(
        again["receipt"],
        json!({"commit_seq": first["receipt"]["commit_seq"], "replayed": true})
    );
}

/// The consumer publishes the erased text while the call waits for it, from a read ahead of the erase, and passes behind
/// that. The first call clears that publication too: it is `done`, and no file holds the text. Other publications come
/// first, so a daemon that cleared the claims ahead of its wait had cleared them by then, and leaves this one.
#[tokio::test]
async fn a_publication_during_the_wait_is_cleared_by_the_same_call() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    write(&daemon, "others", others("others")).await;
    let texts = needles(root, &["note"]);
    let first: Vec<_> = (0..24)
        .map(|row| late_publisher(&daemon, &format!("others-{row}")))
        .collect();
    let late = late_publisher(&daemon, "note");
    let tip = daemon.tip();
    let consumer = behind(
        {
            let store = Arc::clone(&store);
            move || store.tip().unwrap() > tip
        },
        move || {
            first.into_iter().for_each(|publish| publish());
            late();
            materialize_within(&store, CLAIM_SLICE_BOUNDS.commits);
        },
    );
    let answer = write_within(&daemon, "erase", erase("note"), 30_000).await;
    assert_eq!(answer["erase"], done());
    consumer.join().unwrap();
    assert_gone(root, &texts);
}

/// A caller that is gone ends an erase's wait for a consumer that never passes, and no step behind the wait: the claims are
/// retired, and the answer that the erase computes is `pending`. The call ends ahead of one beside it, whose wait has less
/// time than its own.
#[tokio::test]
async fn a_cancel_ends_an_erases_wait_and_none_of_the_steps_behind_it() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    for id in ["note", "beside"] {
        write(&daemon, id, vec![insert(id, id)]).await;
    }
    materialize(&store);
    assert_eq!(live(root, "evidence"), 4);
    let gone = CancellationToken::new();
    let caller = behind(
        {
            let root = root.to_owned();
            move || payload(&root, "note") == marker()
        },
        {
            let gone = gone.clone();
            move || gone.cancel()
        },
    );
    let mut request = commit_request(daemon.project(), "erase", "erase", vec![erase("note")]);
    request["deadline_ms"] = json!(30_000);
    // Held past the last assertion: its drop is a cancel too, behind which it would retire its own claims.
    let beside = write_within(&daemon, "beside", erase("beside"), 20_000);
    let mut beside = std::pin::pin!(beside);
    let (ended, _) = tokio::select! {
        ended = daemon.outcome_cancellable(request, gone) => ended,
        _ = &mut beside => panic!("the wait goes on behind the cancel"),
    };
    let PreparedOutcome::Response(ended) = ended else {
        panic!("no answer of the erase's own");
    };
    let ended = ended.json_for_test().unwrap();
    assert_eq!(erased(ended), &pending("claim_artifacts"));
    caller.join().unwrap();
    assert_eq!(live(root, "evidence"), 2, "those of the other record");
}

/// A checkpoint above the tip, as damage leaves one, is no pass: the erase answers `pending` for the consumer alone. The
/// consumer published nothing of the record, so no artifact of it holds the answer back.
#[tokio::test]
async fn a_checkpoint_above_the_tip_is_no_pass() {
    let daemon = start().await;
    let root = daemon.data_home();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let sql = "UPDATE outbox_consumers SET checkpoint_commit_seq=?1 WHERE consumer_id=?2";
    let store = rusqlite::Connection::open(root.join(KERNEL_STORE)).unwrap();
    let damage = rusqlite::params![daemon.tip() + 100, CLAIM_CONSUMER];
    assert_eq!(store.execute(sql, damage), Ok(1));
    drop(store);
    let answer = write_within(&daemon, "erase", erase("note"), 30_000).await;
    assert_eq!(answer["erase"], pending("claim_artifacts"));
    assert_eq!(live(root, "evidence"), 0);
}

/// An erase waits for no consumer where none is registered. One that left behind its publication leaves an artifact
/// that a descriptor cites and no consumer can pass, and the erase says so.
#[tokio::test]
async fn an_erase_is_done_with_no_claim_consumer_and_no_artifact() {
    let daemon = KernelDaemon::start().await;
    write(&daemon, "early", vec![insert("early", "early")]).await;
    let answer = write(&daemon, "erase-early", vec![erase("early")]).await;
    assert_eq!(answer["erase"], done());

    let store = daemon.store();
    ClaimMaterializer::register(&store, NOW).unwrap();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    let leave = store.commit(intent("leave"), |envelope| {
        envelope.deregister_outbox_consumer(CLAIM_CONSUMER, NOW)?;
        Ok(String::new())
    });
    leave.unwrap();
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], pending("claim_artifacts"));
    assert!(object(&daemon, &prose("note", 12)).is_file());
}

/// A materializer that read the text ahead of the erase publishes it behind the erase. The erase ahead of that
/// publication answers `pending` though no file holds the text yet: the consumer's checkpoint alone tells. So does
/// one behind it, and a repeat behind the consumer's next run clears the late publication.
#[tokio::test]
async fn a_late_publication_is_pending_and_a_repeat_clears_it() {
    let daemon = start().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let texts = needles(daemon.data_home(), &["note"]);
    let publish = late_publisher(&daemon, "note");

    let first = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(first["erase"], pending("claim_artifacts"));
    assert_gone(daemon.data_home(), &texts);
    publish();
    assert!(object(&daemon, &prose("note", 12)).is_file());
    let second = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(second["erase"], pending("claim_artifacts"));
    materialize(&store);
    let again = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(again["erase"], done());
    assert_gone(daemon.data_home(), &texts);
}

/// Evidence that a live decision of another record cites stays with its artifact. Every other descriptor and evidence
/// of the record is retired in one commit, the tip moves once more for it, and the answer stays `pending`.
#[tokio::test]
async fn an_artifact_that_a_live_record_cites_stays() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let operations = vec![insert("note", "note"), insert("citer", "citer")];
    write(&daemon, "notes", operations).await;
    materialize(&store);
    let cited = evidence_of(root, &prose("notewhy", 12));
    cite(&store, "dec-citer", &cited);
    materialize(&store);
    let (descriptors, evidence) = (live(root, "observation"), live(root, "evidence"));
    let tip = daemon.tip();

    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], pending("claim_artifacts"));
    assert_eq!(daemon.tip(), tip + 2, "one more for the claims");
    let left = (live(root, "observation"), live(root, "evidence"));
    assert_eq!((descriptors, evidence, left), (4, 4, (2, 3)));
    assert!(object(&daemon, &prose("notewhy", 12)).is_file());
    materialize(&store);
    let tip = daemon.tip();
    let again = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(again["erase"], pending("claim_artifacts"));
    assert_eq!(daemon.tip(), tip, "nothing is left to retire");
    assert!(object(&daemon, &prose("notewhy", 12)).is_file());
    assert!(!object(&daemon, &prose("note", 12)).exists());
}

/// A dispute that names evidence of the record keeps none of it: the erase retires the evidence and is done.
#[tokio::test]
async fn evidence_that_only_a_dispute_names_goes_with_the_record() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let operations = vec![insert("note", "note"), insert("disputed", "disputed")];
    write(&daemon, "notes", operations).await;
    materialize(&store);
    let cited = evidence_of(root, &prose("notewhy", 12));
    let dispute = json!({
        "op": "disposition",
        "object_id": "disputed",
        "event": "mark_disputed",
        "evidence_id": cited,
    });
    let disputed = write(&daemon, "dispute", vec![dispute]).await;
    assert_eq!(disputed["dispositions"][0]["disposition"], "disputed");
    let named = "SELECT COUNT(*) FROM admission_decisions
                 WHERE evidence_id=?1 AND subject_object_id='disputed'";
    let named: i64 = kernel(root)
        .query_row(named, [&cited], |row| row.get(0))
        .unwrap();
    assert_eq!(named, 1, "the dispute's row names the evidence");
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert!(!object(&daemon, &prose("notewhy", 12)).exists());
}

/// A rejection of the decision that cites the evidence leaves it live, and the evidence stays with its artifact; the
/// decision's retirement releases it.
#[tokio::test]
async fn evidence_that_a_rejected_decision_cites_stays_until_the_decision_is_retired() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let operations = vec![insert("note", "note"), insert("citer", "citer")];
    write(&daemon, "notes", operations).await;
    materialize(&store);
    let cited = evidence_of(root, &prose("notewhy", 12));
    cite(&store, "dec-citer", &cited);
    let reject = json!({"op": "disposition", "object_id": "citer", "event": "explicit_reject"});
    let rejected = write(&daemon, "reject", vec![reject]).await;
    assert_eq!(rejected["dispositions"][0]["disposition"], "rejected");
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let held = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(held["erase"], pending("claim_artifacts"));
    assert!(object(&daemon, &prose("notewhy", 12)).is_file());
    assert!(!object(&daemon, &prose("note", 12)).exists());
    write(&daemon, "retire", vec![retire_decision("citer")]).await;
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert!(!object(&daemon, &prose("notewhy", 12)).exists());
}

/// The claims' own commit is refused, its operation key spent by a direct writer, while the log is clear and no
/// consumer has yet to pass the erase. The answer names the claims, and a repeat at a later tip clears them.
#[tokio::test]
async fn a_claims_commit_that_failed_is_pending() {
    let daemon = start().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    let next = daemon.tip() + 2;
    let mut spent = intent(&format!("claims:{next}@{next}"));
    spent.producer = "eidnara-daemon/kernel-erase".to_string();
    let leave = store.commit(spent, |envelope| {
        envelope.deregister_outbox_consumer(CLAIM_CONSUMER, NOW)?;
        Ok(String::new())
    });
    leave.unwrap();
    let published = live(daemon.data_home(), "evidence");
    let refused = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(refused["erase"], pending("claim_artifacts"));
    assert_eq!(live(daemon.data_home(), "evidence"), published);
    ClaimMaterializer::register(&store, NOW).unwrap();
    materialize(&store);
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let again = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(again["erase"], done());
}

/// Another record's live evidence that names the same bytes keeps the artifact, and the erase is done.
#[tokio::test]
async fn an_artifact_that_other_live_evidence_names_stays_and_the_erase_is_done() {
    let daemon = start().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "same")]).await;
    write(&daemon, "twin", vec![insert("twin", "same")]).await;
    materialize(&store);
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert!(published(&daemon, &prose("same", 12)));
}

/// An ingest of the same bytes for another object is between its staged file and its reference while the erase runs:
/// it completes, and the erase reads `pending` until it has.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ingest_in_flight_completes_across_the_erase() {
    let daemon = start().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);

    let text = prose("note", 12);
    let request = ArtifactIngestRequest {
        domain_id: "memory".to_string(),
        ..ingest_request("twin", text.as_bytes(), Sensitivity::Normal)
    };
    let (staged, wait) = std::sync::mpsc::channel();
    let (go_on, held) = std::sync::mpsc::channel::<()>();
    let ingest = std::thread::spawn({
        let store = Arc::clone(&store);
        move || {
            store.ingest_artifact_with_temp_hook_for_test(request, |_| {
                staged.send(()).unwrap();
                held.recv().unwrap();
            })
        }
    });
    wait.recv().unwrap();
    let during = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(during["erase"], pending("claim_artifacts"));
    go_on.send(()).unwrap();
    let handle = ingest.join().unwrap().expect("the ingest completes");
    assert_eq!(store.read_artifact(&handle).unwrap(), text.as_bytes());
    let behind = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(behind["erase"], done());
}

/// The step at the log counts against the request's `deadline_ms`: where a slow unlink used it up, no checkpoint runs
/// and the erase answers `pending`, its commit standing. The unlink is refused once ahead of it, and the artifact stands.
#[tokio::test]
async fn a_deadline_that_passed_ahead_of_the_checkpoint_is_pending() {
    let daemon = start().await;
    let store = daemon.store();
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &prose("note", 12), "")});
    write(&daemon, "note", vec![note]).await;
    materialize(&store);
    let mut unlinks = 0;
    store.on_storage_step_for_test(ArtifactStorageStep::Unlink, move || {
        unlinks += 1;
        if unlinks == 1 {
            return Some(rustix::io::Errno::NOSPC.raw_os_error());
        }
        std::thread::sleep(Duration::from_millis(3_100));
        None
    });
    let first = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(first["erase"], pending("claim_artifacts"));
    assert!(object(&daemon, &prose("note", 12)).is_file());
    materialize(&store);

    let mut request = commit_request(daemon.project(), "erase", "erase", vec![erase("note")]);
    request["deadline_ms"] = json!(3_000);
    let late = daemon.call(request).await;
    assert_eq!(erased(&late), &pending("write_ahead_log"));
    assert_eq!(late["receipt"]["replayed"], true);
    assert!(!object(&daemon, &prose("note", 12)).exists());
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
}

/// An object file whose directory cannot be read is one the daemon cannot tell to be gone.
#[tokio::test]
async fn an_object_file_that_cannot_be_read_is_pending() {
    let data = {
        let daemon = start().await;
        write(&daemon, "note", vec![insert("note", "note")]).await;
        materialize(&daemon.store());
        write(&daemon, "erase", vec![erase("note")]).await;
        daemon.shutdown_keeping_data().await
    };
    // A successor holds no descriptor of the directory yet.
    let daemon = KernelDaemon::start_in(data, None).await;
    materialize(&daemon.store());
    let shard = object(&daemon, &prose("note", 12));
    let shard = shard.parent().unwrap();
    let mode = |mode| {
        std::fs::set_permissions(shard, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    assert!(
        shard.is_dir(),
        "the erase ahead of the consumer's run left no artifact"
    );
    mode(0o000);
    let unread = write(&daemon, "erase", vec![erase("note")]).await;
    mode(0o700);
    assert_eq!(unread["erase"], pending("claim_artifacts"));
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
}
