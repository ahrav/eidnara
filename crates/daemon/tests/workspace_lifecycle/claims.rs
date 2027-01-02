//! The files that the claim materializer published from a record. The daemon of these tests runs no claim maintenance, but
//! for the one of them that says so; each other test runs the production materializer on the daemon's store, as the search
//! lifecycle's owner does.

use std::collections::BTreeSet;
use std::num::NonZeroUsize;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use aho_corasick::AhoCorasick;
use daemon::claim_sources::{
    CLAIM_CONSUMER, ClaimMaterializer, ClaimSubject, MaterializationEnd, claim_units,
};
use daemon::dispatch::PreparedOutcome;
use daemon::harness_sources::SourcePublisher;
use daemon::kernel_route_fixtures::{egress_request, ingest_request, intent, sha256_hex};
use daemon::search_lifecycle_owner::{CLAIM_SLICE_BOUNDS, SLICE_IDLE, SliceEvent};
use kernel::applicability::EvalBudget;
use kernel::{
    ArtifactErrorKind, ArtifactIngestRequest, ArtifactStorageStep, BackupRequest, CommitIntent,
    CommitPageBounds, DecisionEventPayload, DecisionEventSpec, KernelStore, ProjectScope,
    ProviderEgress, Sensitivity,
};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use super::delete::delete;
use super::route::{write, write_within};
use super::scene::*;
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, retire_decision,
};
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

/// What the Kernel store under `root` still tells of the deleted `texts`: how many retired rows of evidence hold the
/// SHA-256 or the byte length of one, a row counted for each text whose length it has, and how often the digits of such a
/// digest stand in the store's file and its log, also behind the `/` that splits the first two off in an artifact's
/// reference.
pub fn traces(root: &Path, texts: &[impl AsRef<str>]) -> (i64, usize) {
    let texts = texts.iter().map(AsRef::as_ref);
    let digests: Vec<String> = (texts.clone())
        .map(|text| sha256_hex(text.as_bytes()))
        .collect();
    let store = kernel(root);
    let sql = "SELECT COUNT(*) FROM evidence_meta
               WHERE invalidated_commit_seq IS NOT NULL AND (artifact_digest=?1 OR byte_length=?2)";
    let rows = digests.iter().zip(texts).map(|(digest, text)| -> i64 {
        let row = rusqlite::params![digest, text.len() as i64];
        store.query_row(sql, row, |row| row.get(0)).unwrap()
    });
    let digits = AhoCorasick::new(digests.iter().map(|digest| &digest[2..])).unwrap();
    let files = [KERNEL_STORE, KERNEL_LOG].map(|file| root.join(file));
    let files = files.iter().filter(|file| file.exists());
    let found = files.map(|file| digits.find_iter(&std::fs::read(file).unwrap()).count());
    (rows.sum(), found.sum())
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

/// Keeps the rows that the overwrite changes, as they stand now, for [`put_back`].
pub fn kept_rows(root: &Path) -> rusqlite::Connection {
    let writer = rusqlite::Connection::open(root.join(KERNEL_STORE)).unwrap();
    let keep = "CREATE TEMP TABLE rows_kept AS SELECT * FROM evidence_meta;
                CREATE TEMP TABLE payloads_kept AS SELECT object_id,observation_payload FROM observations;";
    writer.execute_batch(keep).unwrap();
    writer
}

/// Writes the rows of [`kept_rows`] back: behind a `done`, the store as a build ahead of the overwrite left it.
pub fn put_back(kept: rusqlite::Connection) {
    let put_back = "UPDATE evidence_meta SET (artifact_digest,artifact_reference,byte_length)=
                        (SELECT artifact_digest,artifact_reference,byte_length FROM rows_kept k
                         WHERE k.object_id=evidence_meta.object_id);
                    UPDATE observations SET observation_payload=
                        (SELECT observation_payload FROM payloads_kept k
                         WHERE k.object_id=observations.object_id);";
    kept.execute_batch(put_back).unwrap();
}

/// An erase and a delete have the claim consumer run behind their commit. It runs in the slices of the search lifecycle, which
/// run here, and has passed every record and gone to sleep. Of its own the loop starts no slice ahead of `SLICE_IDLE` behind
/// that, and the test wakes nothing, so an answer `done` ahead of it shows a wake. One behind it can be a machine that stood
/// still: each has four tries. Rejects an erase that waits for the consumer's next turn.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_erase_has_the_sleeping_claim_consumer_run_at_once() {
    let options = StartOptions {
        claim_sources: true,
        ..StartOptions::default()
    };
    let daemon = KernelDaemon::start_with(options).await;
    let (owner, store) = (daemon.handler().search_lifecycle(), daemon.store());
    let notes = (0..4).map(|at| insert(&format!("note-{at}"), "a word"));
    write(&daemon, "notes", notes.collect()).await;
    let written = daemon.tip();
    let (sleeps, mut asleep) = tokio::sync::mpsc::unbounded_channel();
    let tap = move |event: &SliceEvent| {
        if matches!(event, SliceEvent::Idle) {
            let _ = sleeps.send(Instant::now());
        }
    };
    owner
        .expect("the slices run")
        .tap_slice_events_for_test(tap);
    let passed = || {
        let read =
            store.capture_consumer_tip_within_budget(&EvalBudget::unbounded(), CLAIM_CONSUMER);
        read.unwrap().consumer_checkpoint >= Some(written)
    };
    let mut asleep_at = asleep.recv().await.expect("the loop runs");
    while !passed() {
        asleep_at = asleep.recv().await.expect("the loop runs");
    }
    for deletes in [false, true] {
        let mut took = Vec::new();
        while took.last().is_none_or(|took| *took >= SLICE_IDLE) {
            assert!(took.len() < 4, "deletes {deletes}: {took:?}");
            while let Ok(later) = asleep.try_recv() {
                asleep_at = later;
            }
            let note = format!("note-{}", took.len());
            let operation = if deletes { delete() } else { erase(&note) };
            let answer =
                write_within(&daemon, &format!("{note}-{deletes}"), operation, 30_000).await;
            took.push(asleep_at.elapsed());
            assert_eq!(answer["erase"], done(), "{note}: {answer}");
            asleep_at = asleep.recv().await.expect("the loop runs");
        }
    }
}

/// Erases the record `object_id` and runs the claim consumer past the erase, until the erase answers `done`.
pub async fn erased_record(daemon: &KernelDaemon, object_id: &str) {
    erased_under(daemon, "erase", object_id).await;
}

/// [`erased_record`] under the operation key `key`.
pub async fn erased_under(daemon: &KernelDaemon, key: &str, object_id: &str) {
    write(daemon, key, vec![erase(object_id)]).await;
    materialize(&daemon.store());
    let answer = write(daemon, key, vec![erase(object_id)]).await;
    assert_eq!(answer["erase"], done());
}

/// The one evidence that the materializer published for the bytes `text`.
pub fn evidence_of(root: &Path, text: &str) -> String {
    let sql = "SELECT evidence_id FROM evidence_meta WHERE artifact_digest=?1
               GROUP BY artifact_digest HAVING COUNT(*)=1";
    kernel(root)
        .query_row(sql, [sha256_hex(text.as_bytes())], |row| row.get(0))
        .unwrap()
}

/// The object id of [`evidence_of`].
fn evidence_object_of(root: &Path, text: &str) -> String {
    let sql = "SELECT object_id FROM evidence_meta WHERE evidence_id=?1";
    let of = kernel(root).query_row(sql, [evidence_of(root, text)], |row| row.get(0));
    of.unwrap()
}

/// The ingest of `text` under the receipt of the one that the materializer made.
fn receipted(root: &Path, text: &str) -> ArtifactIngestRequest {
    let sql = "SELECT producer,operation_key,request_digest FROM operation_receipts
               WHERE CAST(result_payload AS TEXT)=?1";
    let sent = kernel(root).query_row(sql, [evidence_of(root, text)], |row| {
        Ok(CommitIntent {
            producer: row.get(0)?,
            operation_key: row.get(1)?,
            request_digest: row.get(2)?,
            ..intent("again")
        })
    });
    ArtifactIngestRequest {
        intent: sent.unwrap(),
        ..ingest_request("again", text.as_bytes(), Sensitivity::Sensitive)
    }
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
    assert_eq!(traces(root, &written), (0, 0), "of either revision");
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
            // One page of every commit so far, so that the consumer passes the erase's commit and the late publication
            // at once: the call's wait cannot end between the two.
            let commits = usize::try_from(store.tip().unwrap()).unwrap();
            let whole = CommitPageBounds {
                max_commits: NonZeroUsize::new(commits).unwrap(),
                ..CLAIM_SLICE_BOUNDS.commits
            };
            materialize_within(&store, whole);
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

/// Behind an erase's `done` the Kernel's store holds nothing made from the text that tests a guess of it: no retired row
/// of evidence holds its SHA-256 or its length, and the digest's digits stand neither in the store's file nor in its log,
/// with the daemon at work and in a store opened again. The record is of a kind whose summary two evidence rows hold. It
/// rejects an overwrite that leaves the reference, the length or a descriptor's payload, and a `done` while the log holds
/// the rows as they were, or the store's file does.
#[tokio::test]
async fn behind_done_no_retired_row_holds_the_address_or_the_length_of_an_erased_text() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let texts = [
        "The staging gateway listens on port 48213.",
        "Another service took the old port in May.",
    ];
    let mut note = json!({"op": "insert_decision", "spec": spec("note", 1, texts[0], texts[1])});
    note["spec"]["decision_kind"] = json!("PROJECT_RULES");
    write(&daemon, "note", vec![note]).await;
    materialize(&store);
    let (retired, found) = traces(root, &texts);
    assert!(retired == 0 && found > 0, "{retired} rows, {found} times");
    erased_record(&daemon, "note").await;
    assert_eq!(traces(root, &texts), (0, 0));
    drop(store);
    let data = daemon.shutdown_keeping_data().await;
    let _again = KernelStore::open(data.path().join("eidnara/context/kernel")).unwrap();
    assert_eq!(traces(data.path(), &texts), (0, 0));
}

/// An erase that a build ahead of the overwrite answered with `done` left the rows as the retirement did. The same erase
/// under its own key is answered from its receipt, and clears them. It is what the README says of a memory that an earlier
/// release erased.
#[tokio::test]
async fn an_erase_that_an_earlier_build_answered_is_cleared_by_its_repeat() {
    let daemon = start().await;
    let root = daemon.data_home();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&daemon.store());
    write(&daemon, "erase", vec![erase("note")]).await;
    let earlier = kept_rows(root);
    erased_record(&daemon, "note").await;
    put_back(earlier);
    let texts = [prose("note", 12), prose("notewhy", 12)];
    let (retired, found) = traces(root, &texts);
    assert!(retired == 2 && found > 0, "{retired} rows, {found} times");

    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(
        (&answer["erase"], &answer["receipt"]["replayed"]),
        (&done(), &json!(true))
    );
    assert_eq!(traces(root, &texts), (0, 0));
}

/// A publication of an erased revision, sent again behind `done`: the whole one is answered from its receipt, and row and
/// descriptor still agree for that. The ingest of its bytes under its own receipt, as a publication that lost its
/// descriptor's commit sends it, is refused ahead of its publication. Neither leaves a file of the bytes
/// or a row with their address. It rejects an ingest that answers a handle by the receipt alone, and an overwrite of the
/// evidence's row alone. `kernel_cas.rs` holds the same of a row that an earlier build wrote.
#[tokio::test]
async fn a_publication_sent_again_behind_done_leaves_no_file_and_no_address() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    let publish = late_publisher(&daemon, "note");
    materialize(&store);
    let texts = [prose("note", 12), prose("notewhy", 12)];
    let requests = texts.each_ref().map(|text| {
        let request = receipted(root, text);
        let replayed = store.ingest_exact_artifact(request.clone()).unwrap();
        assert_eq!(replayed.evidence_id, evidence_of(root, text));
        request
    });
    erased_record(&daemon, "note").await;
    for request in &requests {
        let receipts = "SELECT COUNT(*) FROM operation_receipts WHERE request_digest=?1";
        let digest = [&request.intent.request_digest];
        let kept = kernel(root).query_row(receipts, digest, |row| row.get(0));
        assert!(
            kept.is_ok_and(|kept: i64| kept > 0),
            "the receipt's digest stays"
        );
    }

    publish();
    for request in requests {
        let refused = store.ingest_exact_artifact(request).unwrap_err();
        assert_eq!(refused.kind(), ArtifactErrorKind::InvalidInput);
    }
    assert!(texts.iter().all(|text| !object(&daemon, text).exists()));
    assert_eq!(traces(root, &texts), (0, 0));
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(traces(root, &texts), (0, 0));
}

/// Behind `done` an ingest of the erased bytes for another object takes no class from the ended evidence, so the answer of
/// `kernel.egress.decide` no longer tells a right guess from a wrong one, asked with an owner that lives and cites the
/// guess, since the class decides nothing for another. It rejects the class that a retired row folds into the next
/// reference to its bytes.
#[tokio::test]
async fn behind_done_the_class_of_an_erased_text_tells_no_guess_from_another() {
    let daemon = start().await;
    let store = daemon.store();
    let operations = vec![insert("note", "note"), insert("citer", "citer")];
    write(&daemon, "notes", operations).await;
    materialize(&store);
    erased_record(&daemon, "note").await;
    let mut answers = Vec::new();
    for (key, guess) in [("right", prose("note", 12)), ("wrong", prose("other", 12))] {
        let request = ArtifactIngestRequest {
            domain_id: "memory".to_string(),
            ..ingest_request(key, guess.as_bytes(), Sensitivity::Normal)
        };
        let guessed = store.ingest_artifact(request).unwrap();
        cite(&store, "dec-citer", &guessed.evidence_id);
        for destination in ["local", "remote"] {
            let digest = sha256_hex(guess.as_bytes());
            let ask = egress_request(
                daemon.project(),
                SESSION,
                &digest,
                destination,
                "normal",
                "citer",
            );
            answers.push(daemon.call(ask).await["decision"].clone());
        }
    }
    let refused = json!({"refused": "wrong_scope"});
    assert_eq!(answers, vec![refused; 4]);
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

/// The intent of a retirement that the daemon makes at the tip `tip` for the erase of the commit `erased_at`, under a
/// digest that is not the daemon's, so that the daemon's own commit is refused.
pub fn claims_intent(erased_at: i64, tip: i64) -> CommitIntent {
    CommitIntent {
        producer: "eidnara-daemon/kernel-erase".to_string(),
        ..intent(&format!("claims:{erased_at}@{tip}"))
    }
}

/// Spends the operation key of the claims' own commit behind the next erase, and has the claim consumer leave, so that no
/// checkpoint of it holds the erase at `pending`. A published file holds it there still, since the collector removes none
/// while no consumer is registered.
/// Answers the commit of that erase.
pub fn spend_claims_key(daemon: &KernelDaemon) -> i64 {
    let next = daemon.tip() + 2;
    let leave = daemon
        .store()
        .commit(claims_intent(next, next), |envelope| {
            envelope.deregister_outbox_consumer(CLAIM_CONSUMER, NOW)?;
            Ok(String::new())
        });
    leave.unwrap();
    next
}

/// The claims' own commit is refused, its operation key spent by a direct writer, while the log is clear and no
/// consumer has yet to pass the erase. The answer names the claims, and a repeat at a later tip clears them.
#[tokio::test]
async fn a_claims_commit_that_failed_is_pending() {
    let daemon = start().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    spend_claims_key(&daemon);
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

/// A reader holds the log where all else of an erase holds: the answer names the log, and nothing is overwritten ahead of
/// the four facts, so the tip stands and the rows hold the address. The repeat overwrites it. It rejects an overwrite
/// that does not wait for the first checkpoint.
#[tokio::test]
async fn a_log_that_is_held_leaves_the_address_until_the_repeat() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let reader = kernel(root);
    let snapshot = "BEGIN; SELECT COUNT(*) FROM commit_log;";
    reader.execute_batch(snapshot).unwrap();
    let texts = [prose("note", 12), prose("notewhy", 12)];
    let tip = daemon.tip();
    let held = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(held["erase"], pending("write_ahead_log"));
    assert_eq!((daemon.tip(), traces(root, &texts).0), (tip, 2));
    assert!(texts.iter().all(|text| !object(&daemon, text).exists()));
    drop(reader);
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(traces(root, &texts), (0, 0));
}

/// Has `act` run once in the next truncating checkpoint, which stands behind the settlement's reads and ahead of the
/// overwrite.
pub fn at_the_next_checkpoint(
    store: &Arc<KernelStore>,
    act: impl FnOnce(&KernelStore) + Send + 'static,
) {
    let (weak, mut act) = (Arc::downgrade(store), Some(act));
    store.on_storage_step_for_test(ArtifactStorageStep::LogTruncate, move || {
        if let Some(act) = act.take() {
            act(&weak.upgrade().unwrap());
        }
        None
    });
}

/// Between the settlement's reads and the overwrite the object is published again under its own receipt, or the other
/// live evidence that named it ends. The overwrite asks again in its own commit: the answer names the claims, the row
/// keeps the address, and the repeat finds the object by it and removes it. It rejects an overwrite that rests on the
/// reads ahead of it, which would answer `done` over a file that nothing finds any more.
#[tokio::test]
async fn an_object_that_nobody_names_at_the_overwrite_is_pending_and_a_repeat_removes_it() {
    for published_again in [true, false] {
        let daemon = start().await;
        let (root, store) = (daemon.data_home(), daemon.store());
        let texts = [prose("same", 12)];
        let note = |id: &str| json!({"op": "insert_decision", "spec": spec(id, 1, &texts[0], "")});
        write(&daemon, "note", vec![note("note")]).await;
        materialize(&store);
        let again = receipted(root, &texts[0]);
        if !published_again {
            write(&daemon, "twin", vec![note("twin")]).await;
            materialize(&store);
        }
        write(&daemon, "erase", vec![erase("note")]).await;
        materialize(&store);
        let live: Vec<String> = {
            let reader = kernel(root);
            let sql = "SELECT object_id FROM object_registry WHERE invalidated_commit_seq IS NULL
                       AND object_kind IN ('observation','evidence') ORDER BY object_kind DESC";
            let mut statement = reader.prepare(sql).unwrap();
            let ids = statement.query_map([], |row| row.get(0)).unwrap();
            ids.map(Result::unwrap).collect()
        };
        at_the_next_checkpoint(&store, move |store| {
            if published_again {
                store.ingest_exact_artifact(again).unwrap();
                return;
            }
            let [descriptor, evidence] = &live[..] else {
                panic!("{live:?}");
            };
            let ended = store.commit(intent("end-the-twin"), |envelope| {
                envelope.retire_observation(descriptor)?;
                envelope.retire_evidence(evidence)?;
                Ok(String::new())
            });
            ended.unwrap();
        });
        let kept = write(&daemon, "erase", vec![erase("note")]).await;
        assert_eq!(
            kept["erase"],
            pending("claim_artifacts"),
            "{published_again}"
        );
        assert!(published(&daemon, &texts[0]), "{published_again}");
        assert!(traces(root, &texts).0 > 0, "{published_again}");
        materialize(&store);
        let answer = write(&daemon, "erase", vec![erase("note")]).await;
        assert_eq!(answer["erase"], done(), "{published_again}");
        assert!(!object(&daemon, &texts[0]).exists(), "{published_again}");
    }
}

/// Another call overwrites the rows between this one's reads and its commit: the commit that has nothing left to change
/// is rolled back, and the answer is `done`.
#[tokio::test]
async fn an_overwrite_that_another_call_made_first_writes_nothing() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let texts = [prose("note", 12)];
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &texts[0], "")});
    write(&daemon, "note", vec![note]).await;
    materialize(&store);
    let evidence = evidence_object_of(root, &texts[0]);
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let tip = daemon.tip();
    at_the_next_checkpoint(&store, move |store| {
        let first = store.commit(intent("first"), |envelope| {
            assert!(store.forget_artifact_address(envelope, &evidence)?);
            Ok(String::new())
        });
        first.unwrap();
    });
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!((&answer["erase"], daemon.tip()), (&done(), tip + 1));
    assert_eq!(traces(root, &texts), (0, 0));
}

/// A receipt stands under the key and the very digest of the overwrite's commit, from ahead of it, so that the Kernel
/// answers it and runs nothing: the answer names the claims and the row keeps the address. It rejects a `done` that
/// takes any receipt for the step.
#[tokio::test]
async fn a_receipt_from_ahead_of_the_overwrite_stands_for_none() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let texts = [prose("note", 12)];
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &texts[0], "")});
    write(&daemon, "note", vec![note]).await;
    materialize(&store);
    let evidence = evidence_object_of(root, &texts[0]);
    let first = write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let erased_at = &first["receipt"]["commit_seq"];
    let mut spent = intent(&format!("addresses:{erased_at}@{}", daemon.tip() + 1));
    spent.producer = "eidnara-daemon/kernel-erase".to_string();
    spent.request_digest = sha256_hex(evidence.as_bytes());
    store.commit(spent, |_| Ok(String::new())).unwrap();
    let refused = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(refused["erase"], pending("claim_artifacts"));
    assert_eq!(traces(root, &texts).0, 1);
    write(&daemon, "next", vec![insert("next", "next")]).await;
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(traces(root, &texts), (0, 0));
}

/// A restore between the reads and the overwrite puts another history in the store: nothing of it is overwritten, and
/// the answer names the claims. The repeat reads that history and is `done`.
#[tokio::test]
async fn an_overwrite_touches_no_history_but_the_one_that_was_read() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let texts = [prose("note", 12)];
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &texts[0], "")});
    write(&daemon, "note", vec![note]).await;
    materialize(&store);
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let (directory, pin) = backup(&store);
    assert_eq!(pin, None, "no evidence is live");
    let taken = std::fs::read_dir(directory.path()).unwrap().next();
    let taken = taken.unwrap().unwrap().path();
    at_the_next_checkpoint(&store, move |store| {
        store.restore(&taken).unwrap();
    });
    let other = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(other["erase"], pending("claim_artifacts"));
    assert_eq!(traces(root, &texts).0, 1);
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(traces(root, &texts), (0, 0));
}

/// A backup in a directory of its own, and the pin that keeps the artifacts it needs.
fn backup(store: &KernelStore) -> (tempfile::TempDir, Option<String>) {
    let directory = tempfile::tempdir().unwrap();
    let private = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(directory.path(), private).unwrap();
    let request = BackupRequest {
        destination_directory: directory.path().to_owned(),
        deadline: std::time::Instant::now() + std::time::Duration::from_secs(30),
        capture_pin_expires_at: None,
    };
    let manifest = store.backup(request).unwrap();
    (directory, manifest.capture_pin_id)
}

/// A backup pins the record's evidence, and a record written behind it has the same words. Neither erase is `done` while
/// the pin stands, and the backup's artifact stays through both. Behind the pin's release both are, and nothing is left.
/// It rejects an overwrite that takes another's live evidence for enough: the collector finds a pin by the address.
#[tokio::test]
async fn a_backups_pin_keeps_the_address_and_the_artifact_beside_a_live_twin() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let texts = [prose("same", 12)];
    let note = |id: &str| json!({"op": "insert_decision", "spec": spec(id, 1, &texts[0], "")});
    write(&daemon, "note", vec![note("note")]).await;
    materialize(&store);
    let (_directory, pin) = backup(&store);
    write(&daemon, "twin", vec![note("twin")]).await;
    materialize(&store);
    let erased = async |id: &str| {
        write(&daemon, id, vec![erase(id)]).await;
        materialize(&store);
        write(&daemon, id, vec![erase(id)]).await["erase"].clone()
    };
    for id in ["note", "twin"] {
        assert_eq!(erased(id).await, pending("claim_artifacts"), "{id}");
        assert!(published(&daemon, &texts[0]), "{id}");
    }
    store.release_capture_pin(&pin.unwrap(), NOW).unwrap();
    for id in ["note", "twin"] {
        assert_eq!(erased(id).await, done(), "{id}");
    }
    assert!(!object(&daemon, &texts[0]).exists());
    assert_eq!(traces(root, &texts), (0, 0));
}

/// A caller made a decision's id of its text's digest. Behind `done` the id stands in the record's row and in the
/// descriptor's identity, and no member that addresses the artifact holds the digest. It rejects an overwrite of the
/// digest wherever it stands, which would leave a descriptor that no reader takes.
#[tokio::test]
async fn an_id_that_its_writer_made_of_the_text_stays_behind_done() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let text = prose("note", 12);
    let id = sha256_hex(text.as_bytes());
    write(&daemon, "note", vec![insert(&id, "note")]).await;
    materialize(&store);
    erased_record(&daemon, &id).await;
    assert_eq!(traces(root, &[&text]).0, 0);
    let of = |sql: &str| -> i64 {
        kernel(root)
            .query_row(sql, [&id], |row| row.get(0))
            .unwrap()
    };
    let row = "SELECT COUNT(*) FROM decisions WHERE object_id=?1";
    let held = |member: &str| {
        let detail = "json_extract(CAST(observation_payload AS TEXT),'$.detail')";
        format!(
            "SELECT COUNT(*) FROM observations WHERE invalidated_commit_seq IS NOT NULL
             AND instr(json_extract({detail},'$.{member}'),?1)>0"
        )
    };
    let reference = "SELECT COUNT(*) FROM evidence_meta
                     WHERE artifact_digest=?1 OR replace(artifact_reference,'/','') LIKE '%'||?1";
    assert_eq!((of(row), of(&held("identity"))), (1, 2));
    let addressed = [
        of(&held("artifact_digest")),
        of(&held("payload_id")),
        of(reference),
    ];
    assert_eq!(addressed, [0; 3]);
}

/// The class of live evidence is made stricter by its ingest sent again, and the record is erased. Behind `done` no retired
/// row holds the address; the change event and the receipt of the classification's own commit do.
#[tokio::test]
async fn a_classification_tells_the_address_behind_done() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let text = prose("note", 12);
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    let stricter = ArtifactIngestRequest {
        asserted_sensitivity: Sensitivity::Secret,
        ..receipted(root, &text)
    };
    store.ingest_exact_artifact(stricter).unwrap();
    materialize(&store);
    erased_record(&daemon, "note").await;
    assert_eq!(traces(root, &[&text]).0, 0);
    let digest = sha256_hex(text.as_bytes());
    for told in [
        "SELECT COUNT(*) FROM change_event WHERE change_kind='classify' AND instr(CAST(payload AS TEXT),?1)>0",
        "SELECT COUNT(*) FROM operation_receipts WHERE CAST(result_payload AS TEXT) LIKE 'classify:'||?1||':secret:%'",
    ] {
        let told: i64 = kernel(root)
            .query_row(told, [&digest], |row| row.get(0))
            .unwrap();
        assert_eq!(told, 1);
    }
}

/// Beside another record's live evidence of the same words, a registered consumer that has yet to pass the descriptor, or
/// no consumer at all, keeps the address: the erase is `pending` with the claims. Once each registered one has passed, the
/// repeat is `done`, and the other record keeps its artifact.
#[tokio::test]
async fn beside_a_twin_the_address_waits_for_each_consumer() {
    for registered in [true, false] {
        let daemon = start().await;
        let (root, store) = (daemon.data_home(), daemon.store());
        let texts = [prose("same", 12)];
        let note = |id: &str| json!({"op": "insert_decision", "spec": spec(id, 1, &texts[0], "")});
        if registered {
            let second = store.commit(intent("second"), |envelope| {
                envelope.register_outbox_consumer("second", NOW)?;
                Ok(String::new())
            });
            second.unwrap();
        }
        for id in ["note", "twin"] {
            write(&daemon, id, vec![note(id)]).await;
            materialize(&store);
        }
        if !registered {
            let leave = store.commit(intent("leave"), |envelope| {
                envelope.deregister_outbox_consumer(CLAIM_CONSUMER, NOW)?;
                Ok(String::new())
            });
            leave.unwrap();
        }
        write(&daemon, "erase", vec![erase("note")]).await;
        if registered {
            materialize(&store);
        }
        let waits = write(&daemon, "erase", vec![erase("note")]).await;
        assert_eq!(waits["erase"], pending("claim_artifacts"), "{registered}");
        assert_eq!(traces(root, &texts).0, 1, "{registered}");
        if registered {
            store
                .acknowledge_outbox("second", daemon.tip(), NOW)
                .unwrap();
        } else {
            ClaimMaterializer::register(&store, NOW).unwrap();
            materialize(&store);
        }
        let answer = write(&daemon, "erase", vec![erase("note")]).await;
        assert_eq!(answer["erase"], done(), "{registered}");
        assert_eq!(traces(root, &texts).0, 0, "{registered}");
        assert!(published(&daemon, &texts[0]), "{registered}");
    }
}

/// An entry at the object's path that is no regular file is one the daemon cannot take for a removed object.
#[tokio::test]
async fn an_entry_that_is_no_file_at_the_objects_path_is_pending() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let path = object(&daemon, &prose("note", 12));
    assert!(!path.exists(), "the first erase removed the object");
    std::fs::create_dir(&path).unwrap();
    let unread = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(unread["erase"], pending("claim_artifacts"));
    assert!(traces(root, &[prose("note", 12)]).0 > 0);
    std::fs::remove_dir(&path).unwrap();
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
}

/// The overwrite's own commit is refused, its operation key spent by a direct writer, behind the four facts: the answer
/// names the claims, and the address stands. At a later tip the repeat overwrites it, and a reader whose snapshot began
/// behind the first checkpoint and ahead of that commit holds the log: the answer names the log, whose truncation is owed
/// then. The next repeat clears both. It rejects a cause of its own for the overwrite, and a `done` without the second checkpoint.
#[tokio::test]
async fn an_overwrite_that_failed_and_a_log_that_holds_it_are_pending() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    let first = write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let erased_at = &first["receipt"]["commit_seq"];
    let mut spent = intent(&format!("addresses:{erased_at}@{}", daemon.tip() + 1));
    spent.producer = "eidnara-daemon/kernel-erase".to_string();
    store.commit(spent, |_| Ok(String::new())).unwrap();
    let refused = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(refused["erase"], pending("claim_artifacts"));
    let texts = [prose("note", 12), prose("notewhy", 12)];
    assert_eq!(traces(root, &texts).0, 2);
    assert!(texts.iter().all(|text| !object(&daemon, text).exists()));

    write(&daemon, "next", vec![insert("next", "next")]).await;
    let wait = std::time::Instant::now() + std::time::Duration::from_secs(5);
    assert_eq!(store.checkpoint_truncate(wait), Ok(true));
    let reader = kernel(root);
    let snapshot = "BEGIN; SELECT COUNT(*) FROM commit_log;";
    reader.execute_batch(snapshot).unwrap();
    let held = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(held["erase"], pending("write_ahead_log"));
    let (retired, found) = traces(root, &texts);
    assert!(retired == 0 && found > 0, "{retired} rows, {found} times");
    assert!(store.owes_log_truncation());
    drop(reader);
    let tip = daemon.tip();
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!((&answer["erase"], daemon.tip()), (&done(), tip));
    assert_eq!(traces(root, &texts), (0, 0));
}

/// Another record's live evidence that names the same bytes keeps the artifact, and the erase is done. That evidence's row
/// stands as it was, and the erase of the other record overwrites it.
#[tokio::test]
async fn an_artifact_that_other_live_evidence_names_stays_and_the_erase_is_done() {
    let daemon = start().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "same")]).await;
    write(&daemon, "twin", vec![insert("twin", "same")]).await;
    materialize(&store);
    let (root, texts) = (
        daemon.data_home(),
        [prose("same", 12), prose("samewhy", 12)],
    );
    let rows = |text: &str| -> BTreeSet<(String, String, i64, Option<i64>)> {
        let store = kernel(root);
        let sql = "SELECT object_id,artifact_reference,byte_length,invalidated_commit_seq
                   FROM evidence_meta WHERE artifact_digest=?1";
        let mut statement = store.prepare(sql).unwrap();
        let row =
            |row: &rusqlite::Row<'_>| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?));
        let rows = statement.query_map([sha256_hex(text.as_bytes())], row);
        rows.unwrap().map(Result::unwrap).collect()
    };
    let stood = texts.each_ref().map(|text| rows(text));
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert!(published(&daemon, &prose("same", 12)));
    for (text, stood) in texts.iter().zip(stood) {
        let left = rows(text);
        assert_eq!((stood.len(), left.len()), (2, 1), "{text}");
        assert!(left.is_subset(&stood), "{left:?} of {stood:?}");
    }
    write(&daemon, "erase-twin", vec![erase("twin")]).await;
    materialize(&store);
    let answer = write(&daemon, "erase-twin", vec![erase("twin")]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(traces(root, &texts), (0, 0));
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

/// The bytes of one text in the daemon's project.
struct Bytes<'a> {
    daemon: &'a KernelDaemon,
    text: &'a str,
}

/// What [`Bytes::later`] answers where the project's class for the bytes is `secret`, and where it is `normal`.
const HIDDEN: (&str, bool) = ("secret", false);
const SERVED: (&str, bool) = ("normal", true);

impl Bytes<'_> {
    /// Writes the record `id` of the text, declared at `class`, and has its text published.
    async fn record(&self, id: &str, class: &str) {
        let mut note = spec(id, 1, self.text, "");
        note["sensitivity"] = json!(class);
        let note = json!({"op": "insert_decision", "spec": note});
        write(self.daemon, id, vec![note]).await;
        materialize(&self.daemon.store());
    }

    async fn erase(&self, id: &str) -> Value {
        let answer = write(self.daemon, &format!("erase-{id}"), vec![erase(id)]).await;
        answer["erase"].clone()
    }

    /// Erases the record `id` until the answer is `done`.
    async fn erased(&self, id: &str) {
        self.erase(id).await;
        materialize(&self.daemon.store());
        assert_eq!(self.erase(id).await, done());
    }

    /// Ingests the bytes at `normal` as `principal`'s, and answers the class that the row then has.
    fn ingest(&self, key: &str, principal: &str) -> String {
        let project = ProjectScope::new(&self.daemon.project_digest()).unwrap();
        let project = project.with_entity(principal);
        let mut request = ingest_request(key, self.text.as_bytes(), Sensitivity::Normal);
        request.domain_id = "memory".to_string();
        request.intent.operation_key = format!("{}:artifact_ingest:{key}", project.digest());
        (self.daemon.store())
            .ingest_artifact_held_by(request, &project)
            .unwrap();
        let sql = "SELECT sensitivity_class FROM evidence_meta WHERE evidence_id=?1";
        let id = format!("evidence-{key}");
        let class = kernel(self.daemon.data_home()).query_row(sql, [id], |row| row.get(0));
        class.unwrap()
    }

    /// Ingests the bytes at `normal` and writes a record that cites them: the class of the row, and whether the record is
    /// served.
    async fn later(&self, key: &str) -> (String, bool) {
        let class = self.ingest(key, "principal:alice");
        let summary = format!("{key} cites the same bytes");
        let mut record = spec(key, 1, &summary, "");
        record["evidence_id"] = json!(format!("evidence-{key}"));
        let record = json!({"op": "insert_decision", "spec": record});
        write(self.daemon, key, vec![record]).await;
        let read = self.daemon.read_text("explicit_search").await;
        (class, read.contains(&summary))
    }

    async fn holds(&self, key: &str, (class, served): (&str, bool)) {
        assert_eq!(self.later(key).await, (class.to_owned(), served), "{key}");
    }
}

/// The class at which a record's own text was published goes with what an erase overwrites, where no other evidence of
/// the project still names those bytes: the same bytes ingested as `normal` are `normal` again, and a record that cites
/// them is served. Where another principal of the project had ingested them too, that evidence carries the class, live or
/// ended, and hides the record.
#[tokio::test]
async fn an_erase_takes_the_class_of_a_records_own_text_where_no_other_evidence_has_it() {
    for (other, expected) in [
        (None, SERVED),
        (Some("live"), HIDDEN),
        (Some("ended"), HIDDEN),
    ] {
        let daemon = start().await;
        let text = prose("note", 12);
        let bytes = Bytes {
            daemon: &daemon,
            text: &text,
        };
        bytes.record("note", "secret").await;
        let store = daemon.store();
        let holder = store.evidence_holder(&evidence_of(daemon.data_home(), &text));
        assert_eq!(holder.unwrap(), Some(daemon.project_digest()));
        if other.is_some() {
            assert_eq!(bytes.ingest("other", "principal:bob"), "secret");
        }
        if other == Some("ended") {
            let ended = store.commit(intent("end-other"), |envelope| {
                envelope.retire_evidence("evidence-object-other")?;
                Ok(String::new())
            });
            ended.unwrap();
        }
        bytes.erased("note").await;
        bytes.holds("later", expected).await;
    }
}

/// Two records of one text share the class of their bytes: behind the erase of one the other's evidence carries it, and
/// behind the erase of both, with no ingest between, nothing does. So it is where an earlier build's fold left the class
/// on both, laid here by hand. It rejects an overwrite that takes the class of a twin, and a class that is kept apart
/// from the rows.
#[tokio::test]
async fn the_class_of_a_text_stays_with_its_last_record() {
    for laid in [false, true] {
        for (erased, expected) in [(&["one"][..], HIDDEN), (&["one", "two"], SERVED)] {
            let daemon = start().await;
            let text = prose("note", 12);
            let bytes = Bytes {
                daemon: &daemon,
                text: &text,
            };
            bytes
                .record("one", if laid { "normal" } else { "secret" })
                .await;
            bytes.record("two", "normal").await;
            if laid {
                let store = rusqlite::Connection::open(daemon.data_home().join(KERNEL_STORE));
                let lay = "UPDATE evidence_meta SET sensitivity_class='secret'";
                assert_eq!(store.unwrap().execute(lay, []), Ok(2));
            }
            for id in erased {
                bytes.erased(id).await;
            }
            bytes.holds("later", expected).await;
        }
    }
}

/// The class stands until the overwrite and no longer, whatever the erase has answered: an erase that is `pending` ahead
/// of it leaves the class, which the reference that was ingested meanwhile carries past the repeat's `done`, and one that
/// is `pending` behind it, for a log that is held, has let go of the class already.
#[tokio::test]
async fn a_pending_erase_keeps_the_class_until_the_overwrite() {
    let daemon = start().await;
    let text = prose("note", 12);
    let bytes = Bytes {
        daemon: &daemon,
        text: &text,
    };
    bytes.record("note", "secret").await;
    assert_eq!(bytes.erase("note").await, pending("claim_artifacts"));
    bytes.holds("meanwhile", HIDDEN).await;
    materialize(&daemon.store());
    assert_eq!(bytes.erase("note").await, done());
    bytes.holds("later", HIDDEN).await;

    let daemon = start().await;
    let bytes = Bytes {
        daemon: &daemon,
        text: &text,
    };
    bytes.record("note", "secret").await;
    bytes.erase("note").await;
    materialize(&daemon.store());
    write(&daemon, "next", vec![insert("next", "next")]).await;
    let wait = std::time::Instant::now() + std::time::Duration::from_secs(5);
    assert_eq!(daemon.store().checkpoint_truncate(wait), Ok(true));
    let reader = kernel(daemon.data_home());
    let snapshot = "BEGIN; SELECT COUNT(*) FROM commit_log;";
    reader.execute_batch(snapshot).unwrap();
    assert_eq!(bytes.erase("note").await, pending("write_ahead_log"));
    assert_eq!(traces(daemon.data_home(), &[&text]).0, 0);
    bytes.holds("later", SERVED).await;
}

/// The delete of the project's memory lets go of the class as the erase of its one record does.
#[tokio::test]
async fn a_delete_takes_the_class_of_the_projects_own_texts() {
    let daemon = start().await;
    let text = prose("note", 12);
    let bytes = Bytes {
        daemon: &daemon,
        text: &text,
    };
    bytes.record("note", "secret").await;
    let delete = || vec![json!({"op": "erase_project", "operator_id": OPERATOR})];
    write(&daemon, "delete", delete()).await;
    materialize(&daemon.store());
    let answer = write(&daemon, "delete", delete()).await;
    assert_eq!(answer["erase"], done());
    bytes.holds("later", SERVED).await;
}
