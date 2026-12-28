//! The files that the claim materializer published from a record. The daemon of these tests runs no claim maintenance;
//! each test runs the production materializer on the daemon's store, as the search lifecycle's owner does.

use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use aho_corasick::AhoCorasick;
use daemon::claim_sources::{
    CLAIM_CONSUMER, ClaimMaterializer, ClaimSubject, MaterializationEnd, claim_units,
};
use daemon::harness_sources::SourcePublisher;
use daemon::kernel_route_fixtures::{egress_request, ingest_request, intent, sha256_hex};
use kernel::{
    ArtifactErrorKind, ArtifactIngestRequest, ArtifactStorageStep, CommitIntent, CommitPageBounds,
    DecisionEventPayload, DecisionEventSpec, KernelStore, ProviderEgress, Sensitivity,
};
use serde_json::json;

use super::route::write;
use super::scene::*;
use super::support::kernel_daemon::{KernelDaemon, SESSION, commit_request, retire_decision};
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
/// SHA-256 or the byte length of one, and how often the digits of such a digest stand in the store's file and its log,
/// also behind the `/` that splits the first two off in an artifact's reference.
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

/// Erases the record `object_id` and runs the claim consumer past the erase, until the erase answers `done`.
pub async fn erased_record(daemon: &KernelDaemon, object_id: &str) {
    write(daemon, "erase", vec![erase(object_id)]).await;
    materialize(&daemon.store());
    let answer = write(daemon, "erase", vec![erase(object_id)]).await;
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
/// descriptor's commit sends it, is refused, and the object that it published is gone. Neither leaves a file of the bytes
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
        let evidence_id = evidence_of(root, text);
        let sql = "SELECT producer,operation_key,request_digest FROM operation_receipts
                   WHERE CAST(result_payload AS TEXT)=?1";
        let sent = kernel(root).query_row(sql, [&evidence_id], |row| {
            Ok(CommitIntent {
                producer: row.get(0)?,
                operation_key: row.get(1)?,
                request_digest: row.get(2)?,
                ..intent("again")
            })
        });
        let request = ArtifactIngestRequest {
            intent: sent.unwrap(),
            ..ingest_request("again", text.as_bytes(), Sensitivity::Sensitive)
        };
        let replayed = store.ingest_exact_artifact(request.clone()).unwrap();
        assert_eq!(replayed.evidence_id, evidence_id);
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
    assert_eq!(traces(root, &texts).0, 0);
    // Each refused ingest wrote a reservation and removed it, which the log can hold until the next checkpoint.
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], done());
    assert_eq!(traces(root, &texts), (0, 0));
}

/// Behind `done` an ingest of the erased bytes for another object takes no class from the ended evidence, so the answer of
/// `kernel.egress.decide` no longer tells a right guess from a wrong one. It rejects the class that a retired row folds
/// into the next reference to its bytes.
#[tokio::test]
async fn behind_done_the_class_of_an_erased_text_tells_no_guess_from_another() {
    let daemon = start().await;
    let store = daemon.store();
    write(&daemon, "note", vec![insert("note", "note")]).await;
    materialize(&store);
    erased_record(&daemon, "note").await;
    let mut answers = Vec::new();
    for (key, guess) in [("right", prose("note", 12)), ("wrong", prose("other", 12))] {
        let request = ArtifactIngestRequest {
            domain_id: "memory".to_string(),
            ..ingest_request(key, guess.as_bytes(), Sensitivity::Normal)
        };
        store.ingest_artifact(request).unwrap();
        for destination in ["local", "remote"] {
            let digest = sha256_hex(guess.as_bytes());
            let ask = egress_request(
                daemon.project(),
                SESSION,
                &digest,
                destination,
                "normal",
                "note",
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

/// The request's deadline passes in the overwrite's commit, which runs to its end: the rows are overwritten, no second
/// checkpoint runs, and the answer names the log. The repeat is `done`. A trigger of the test's own, whose work is
/// measured on this host first, makes the commit outlast the deadline. It rejects a `done` by the commit alone where the
/// checkpoint could not run.
#[tokio::test]
async fn a_deadline_between_the_overwrite_and_its_checkpoint_is_pending() {
    let daemon = start().await;
    let (root, store) = (daemon.data_home(), daemon.store());
    let texts = [prose("note", 12)];
    let note = json!({"op": "insert_decision", "spec": spec("note", 1, &texts[0], "")});
    write(&daemon, "note", vec![note]).await;
    materialize(&store);
    write(&daemon, "erase", vec![erase("note")]).await;
    materialize(&store);
    let counting = |steps: u128| {
        format!(
            "SELECT (WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM n LIMIT {steps})
                     SELECT COUNT(*) FROM n)"
        )
    };
    let writer = rusqlite::Connection::open(root.join(KERNEL_STORE)).unwrap();
    let (begun, measured) = (std::time::Instant::now(), 1_000_000);
    let counted: i64 = writer
        .query_row(&counting(measured), [], |row| row.get(0))
        .unwrap();
    assert_eq!(counted as u128, measured);
    let steps = measured * 5_000 / begun.elapsed().as_millis().max(1);
    let slow = format!(
        "CREATE TRIGGER slow AFTER UPDATE OF byte_length ON evidence_meta BEGIN {}; END",
        counting(steps)
    );
    writer.execute_batch(&slow).unwrap();

    let mut request = commit_request(daemon.project(), "erase", "erase", vec![erase("note")]);
    request["deadline_ms"] = json!(2_000);
    let late = daemon.call(request).await;
    assert_eq!(erased(&late), &pending("write_ahead_log"));
    let (retired, found) = traces(root, &texts);
    assert!(retired == 0 && found > 0, "{retired} rows, {found} times");
    writer.execute_batch("DROP TRIGGER slow").unwrap();
    drop(writer);
    let tip = daemon.tip();
    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!((&answer["erase"], daemon.tip()), (&done(), tip));
    assert_eq!(traces(root, &texts), (0, 0));
}

/// The overwrite's own commit is refused, its operation key spent by a direct writer, behind the four facts: the answer
/// names the claims, and the address stands. At a later tip the repeat overwrites it, and a reader whose snapshot began
/// behind the first checkpoint and ahead of that commit holds the log: the answer names the log. The next repeat clears
/// both. It rejects a cause of its own for the overwrite, and a `done` without the second checkpoint.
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
        std::thread::sleep(std::time::Duration::from_millis(3_100));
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
