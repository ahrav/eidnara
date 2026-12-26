//! The files that the claim materializer published from a record. The daemon of these tests runs no claim maintenance;
//! each test runs the production materializer on the daemon's store, as the search lifecycle's owner does.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use daemon::claim_sources::{
    CLAIM_CONSUMER, ClaimMaterializer, ClaimSubject, MaterializationEnd, claim_units,
};
use daemon::harness_sources::SourcePublisher;
use daemon::kernel_route_fixtures::{ingest_request, intent, sha256_hex};
use kernel::{
    ArtifactIngestRequest, ArtifactStorageStep, DecisionEventPayload, DecisionEventSpec,
    KernelStore, ProviderEgress, Sensitivity,
};
use serde_json::json;

use super::route::write;
use super::scene::*;
use super::support::kernel_daemon::{KernelDaemon, commit_request};
use super::support::query_route::commit_bounds;

const OBJECTS: &str = "eidnara/context/kernel/artifacts/objects";
pub const NOW: i64 = 1_700_000_000_000;

/// The daemon with the claim consumer registered ahead of every record.
async fn start() -> KernelDaemon {
    let daemon = KernelDaemon::start().await;
    ClaimMaterializer::register(&daemon.store(), NOW).unwrap();
    daemon
}

/// Runs episodes until the consumer has passed its own publications too.
pub fn materialize(store: &KernelStore) {
    loop {
        let report = ClaimMaterializer::new(store, ProviderEgress::LocalOnly)
            .run_episode(commit_bounds(), NOW)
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
fn object(daemon: &KernelDaemon, text: &str) -> PathBuf {
    let digest = sha256_hex(text.as_bytes());
    let objects = daemon.data_home().join(OBJECTS);
    objects.join(&digest[..2]).join(&digest[2..])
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

/// How many objects of `kind` are live.
fn live(root: &Path, kind: &str) -> i64 {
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
    write(&daemon, "note", vec![insert("note-1", "note")]).await;
    write(
        &daemon,
        "correct",
        vec![supersede("note-1", "note-2", 2, &prose("newer", 12))],
    )
    .await;
    materialize(&store);
    let texts = needles(root, &["note-1", "note-2"]);
    let published = [prose("note", 12), prose("notewhy", 12), prose("newer", 12)];
    for text in &published {
        assert_eq!(
            std::fs::read(object(&daemon, text)).unwrap(),
            text.as_bytes()
        );
    }

    let first = write(&daemon, "erase", vec![erase("note-2")]).await;
    assert_eq!(first["erase"], pending("claim_artifacts"));
    write(&daemon, "next", vec![insert("next", "next")]).await;
    materialize(&store);
    assert!(
        object(&daemon, &prose("next", 12)).is_file(),
        "the next record is published"
    );
    let again = write(&daemon, "erase", vec![erase("note-2")]).await;
    assert_eq!(again["erase"], done());
    assert_gone(root, &texts);
    let tip = daemon.tip();
    let settled = write(&daemon, "erase", vec![erase("note-2")]).await;
    assert_eq!((&settled["erase"], daemon.tip()), (&done(), tip));

    write(&daemon, "write-again", vec![insert("note-again", "note")]).await;
    materialize(&store);
    for text in &published[..2] {
        assert_eq!(
            std::fs::read(object(&daemon, text)).unwrap(),
            text.as_bytes()
        );
    }
    let served = daemon
        .read("explicit_search", None, Some(&["note-again"]))
        .await;
    let summary = &served["rows"][0]["decision"]["payload"]["summary"];
    assert_eq!(summary, &json!(prose("note", 12)));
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
    write(
        &daemon,
        "notes",
        vec![insert("note", "note"), insert("citer", "citer")],
    )
    .await;
    materialize(&store);
    let cited: String = {
        let sql = "SELECT evidence_id FROM evidence_meta WHERE artifact_digest=?1";
        let digest = sha256_hex(prose("notewhy", 12).as_bytes());
        kernel(root)
            .query_row(sql, [digest], |row| row.get(0))
            .unwrap()
    };
    let cite = store.commit(intent("cite"), |envelope| {
        let event = DecisionEventSpec {
            event_kind: "support".to_string(),
            payload: DecisionEventPayload {
                summary: "cited".to_string(),
            },
            evidence_id: Some(cited.clone()),
            recorded_at: NOW,
        };
        envelope.append_decision_event("dec-citer", event)?;
        Ok(String::new())
    });
    cite.unwrap();
    materialize(&store);
    let (descriptors, evidence) = (live(root, "observation"), live(root, "evidence"));
    let tip = daemon.tip();

    let answer = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(answer["erase"], pending("claim_artifacts"));
    assert_eq!(
        daemon.tip(),
        tip + 2,
        "the erase's commit and one for the claims"
    );
    let left = (live(root, "observation"), live(root, "evidence"));
    let citers = 2;
    assert_eq!((descriptors, evidence), (2 * citers, 2 * citers));
    assert_eq!(left, (citers, citers + 1));
    assert!(object(&daemon, &prose("notewhy", 12)).is_file());
    materialize(&store);
    let again = write(&daemon, "erase", vec![erase("note")]).await;
    assert_eq!(again["erase"], pending("claim_artifacts"));
    assert!(object(&daemon, &prose("notewhy", 12)).is_file());
    assert!(!object(&daemon, &prose("note", 12)).exists());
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
    let kept = prose("same", 12);
    assert_eq!(
        std::fs::read(object(&daemon, &kept)).unwrap(),
        kept.as_bytes()
    );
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
    assert!(
        !rustix::process::geteuid().is_root(),
        "root reads every directory"
    );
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
