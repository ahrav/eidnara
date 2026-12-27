//! The kernel store behind the states a power cut may leave of its files.
//!
//! The crate `power-cut` records one run of a child role under `strace`, rebuilds the states a cut may leave
//! behind each of its file operations (`kill`, `bytes`, `names`, `dir`, `unsynced`), and runs a second child role
//! on each. The tests of the store's own files cut a process at a sync call, which loses no byte.
//!
//! The first run is a first open that makes the store's root and the directory above it, the domain, two artifacts with a commit behind each, and a close; then the same
//! on the root it left, and a purge of the first artifact. Behind each state the check role opens the root and
//! answers what the store fails to do: open; serve an artifact or hold a commit that the run had been answered
//! before the cut; leave no line of an artifact whose purge the run had been answered; serve the bytes of every
//! artifact its live rows name; take a commit and an artifact; hold that commit; and open again.
//!
//! The second run finds its root made and not synced, as an opener that ended between the two leaves it, and takes
//! one commit there.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};

use kernel::{
    ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest, ArtifactHandle,
    ArtifactIngestRequest, CommitIntent, DomainSpec, KernelStore, ProviderEgress,
    RepositoryProvenance, Sensitivity,
};
use power_cut::{acknowledge, answered};
use rusqlite::{Connection, OpenFlags};
use sha2::{Digest as _, Sha256};

const RUN_ROLE: &str = "a_process_takes_commits_and_artifacts_and_ends";
const CHECK_ROLE: &str = "a_process_opens_a_root_behind_a_cut";
const FOUND_ROOT_RUN_ROLE: &str = "a_process_finds_an_unsynced_root_and_takes_a_commit";
const FOUND_ROOT_CHECK_ROLE: &str = "a_process_opens_the_found_root_behind_a_cut";

/// The states of the first run are those behind every `EVERY`-th operation, so that the test takes the required lane
/// about a third of its whole time. `EIDNARA_TEST_POWER_CUT_EVERY=1` under `cargo test` checks them all, since nextest
/// ends this file's tests at the bound of `.config/nextest.toml`.
const EVERY: usize = 3;

/// The root of the first run stands two levels below the harness's directory, so its first open makes two
/// directories: an open that syncs the holder of the root alone loses the upper one.
fn nested_root() -> PathBuf {
    power_cut::root().join("kernel")
}

fn intent(key: &str, payload: &[u8]) -> CommitIntent {
    CommitIntent {
        producer: "kernel-power-cut-test".to_owned(),
        operation_key: key.to_owned(),
        request_digest: format!("{:x}", Sha256::digest(payload)),
        actor: "test".to_owned(),
        cause: "proof".to_owned(),
    }
}

/// The domain the artifacts name. A second call replays the first one's commit.
fn seed_domain(store: &KernelStore) -> Result<i64, String> {
    store
        .commit(intent("domain", b"domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain".to_owned(),
                object_id: "domain-object".to_owned(),
                name: "fixture".to_owned(),
                source_kind: "fixture".to_owned(),
                source_id: "domain".to_owned(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok("domain".to_owned())
        })
        .map(|receipt| receipt.commit_seq)
        .map_err(|error| error.to_string())
}

/// An artifact of about 16 KiB of plain text under `key`.
fn request(key: &str) -> ArtifactIngestRequest {
    let payload = (0..400)
        .map(|line| format!("{key}: line {line} of a recorded artifact\n"))
        .collect::<String>()
        .into_bytes();
    ArtifactIngestRequest {
        intent: intent(key, &payload),
        payload,
        evidence_id: format!("evidence-{key}"),
        object_id: format!("evidence-object-{key}"),
        object_kind: "evidence".to_owned(),
        domain_id: "domain".to_owned(),
        source_kind: "repository".to_owned(),
        source_id: format!("src/{key}"),
        source_revision: 1,
        media_type: "text/plain".to_owned(),
        retention_class: "canonical".to_owned(),
        retain_until: None,
        asserted_sensitivity: Sensitivity::Normal,
        provider_egress: ProviderEgress::RemoteAllowed,
        provenance: Some(RepositoryProvenance {
            repository_id: "repo".to_owned(),
            revision: "abc123".to_owned(),
        }),
    }
}

/// The child role under the trace: two rounds of an open, the domain, two artifacts with a commit behind each, and
/// a close. The second round purges the first round's first artifact before it closes.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_takes_commits_and_artifacts_and_ends() {
    let root = nested_root();
    let mut first_artifact = None;
    for round in ["first", "second"] {
        let store = KernelStore::open(&root).expect("an open");
        acknowledge("open");
        let domain = seed_domain(&store).expect("the domain");
        acknowledge(&format!("commit {domain} domain"));
        for key in ["a", "b"] {
            let handle = store
                .ingest_artifact(request(&format!("{round}-{key}")))
                .expect("an artifact");
            acknowledge(&format!(
                "artifact {} {}",
                handle.digest, handle.evidence_id
            ));
            first_artifact.get_or_insert(handle);
            let plain = format!("{round}-plain-{key}");
            let receipt = store
                .commit(intent(&plain, b"plain"), |_| Ok(String::new()))
                .expect("a commit");
            acknowledge(&format!("commit {} {plain}", receipt.commit_seq));
        }
        if round == "second" {
            let ArtifactHandle {
                digest,
                evidence_id,
            } = first_artifact.clone().expect("an artifact");
            acknowledge(&format!("purging {digest} {evidence_id}"));
            store
                .delete_artifact(ArtifactDeletionRequest {
                    intent: intent("purge", b"purge"),
                    identity: ArtifactDeletionIdentity::Digest(digest.clone()),
                    kind: ArtifactDeletionKind::Purge,
                    operator_id: Some("operator-1".to_owned()),
                    target_locator: Some("incident://one".to_owned()),
                    reason: Some("test".to_owned()),
                    deleted_at: 42,
                })
                .expect("a purge");
            acknowledge(&format!("purged {digest} {evidence_id}"));
        }
        drop(store);
        acknowledge("closed");
    }
}

/// The child role under the trace: the root made with no sync, an open of it, one commit, and a close.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_finds_an_unsynced_root_and_takes_a_commit() {
    let root = power_cut::root();
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&root)
        .expect("the root");
    let store = KernelStore::open(&root).expect("an open");
    let domain = seed_domain(&store).expect("the domain");
    acknowledge(&format!("commit {domain} domain"));
    drop(store);
    acknowledge("closed");
}

fn handle(digest: &str, evidence_id: &str) -> ArtifactHandle {
    ArtifactHandle {
        digest: digest.to_owned(),
        evidence_id: evidence_id.to_owned(),
    }
}

/// The files under `directory` that hold `needle`, by their paths below it.
fn files_holding(directory: &Path, needle: &[u8], found: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            files_holding(&entry.path(), needle, found)?;
        } else if std::fs::read(entry.path())?
            .windows(needle.len())
            .any(|window| window == needle)
        {
            found.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    Ok(())
}

/// The files below the root's artifacts that hold the start of any line of the artifact `evidence_id`.
fn bytes_of(root: &Path, evidence_id: &str) -> std::io::Result<Vec<String>> {
    let key = evidence_id.strip_prefix("evidence-").unwrap_or(evidence_id);
    let line = format!("{key}: line ");
    let (artifacts, mut found) = (root.join("artifacts"), Vec::new());
    if artifacts.try_exists()? {
        files_holding(&artifacts, line.as_bytes(), &mut found)?;
    }
    Ok(found)
}

/// The commits of this test's producer as `(commit_seq, operation_key)`, and the artifacts that live rows name.
type Rows = (Vec<(i64, String)>, Vec<(String, String)>);

fn rows(root: &Path) -> Result<Rows, rusqlite::Error> {
    let family =
        Connection::open_with_flags(root.join("kernel.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let commits = family
        .prepare("SELECT commit_seq,operation_key FROM commit_log WHERE producer='kernel-power-cut-test'")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let named = family
        .prepare(
            "SELECT artifact_digest,evidence_id FROM evidence_meta \
             WHERE invalidated_commit_seq IS NULL ORDER BY evidence_id",
        )?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    Ok((commits, named))
}

/// What the store fails to do on the root behind a cut, given the lines the run was answered before it.
fn faults_behind_the_cut(root: &Path, acknowledged: &str) -> Vec<String> {
    let mut faults = Vec::new();
    let purging: Vec<&str> = answered(acknowledged, "purging")
        .map(|(digest, _)| digest)
        .collect();
    // A purge the run was answered leaves none of the artifact's bytes, before the next open and behind it.
    let kept = |faults: &mut Vec<String>, when: &str| {
        for (_, evidence_id) in answered(acknowledged, "purged") {
            let found = bytes_of(root, evidence_id);
            let found = found.unwrap_or_else(|error| vec![format!("a file not read: {error}")]);
            for name in found {
                faults.push(format!(
                    "KEPT bytes of the purged {evidence_id} {when}, in {name}"
                ));
            }
        }
    };
    kept(&mut faults, "before an open");
    let store = match KernelStore::open(root) {
        Ok(store) => store,
        Err(error) => {
            faults.push(format!("REFUSED open: {error}"));
            return faults;
        }
    };
    kept(&mut faults, "behind an open");
    for (digest, evidence_id) in answered(acknowledged, "artifact") {
        if !purging.contains(&digest)
            && let Err(error) = store.read_artifact(&handle(digest, evidence_id))
        {
            faults.push(format!("LOST artifact {evidence_id}: {error}"));
        }
    }
    // The search above sees an artifact's bytes where they stand, so that finding none of a purged one says something.
    if let Some((_, evidence_id)) =
        answered(acknowledged, "artifact").find(|(digest, _)| !purging.contains(digest))
        && !bytes_of(root, evidence_id).is_ok_and(|found| !found.is_empty())
    {
        faults.push(format!("UNSEEN bytes of {evidence_id}"));
    }
    for (digest, evidence_id) in answered(acknowledged, "purged") {
        if store.read_artifact(&handle(digest, evidence_id)).is_ok() {
            faults.push(format!(
                "KEPT artifact {evidence_id}: served behind its purge"
            ));
        }
    }
    drop(store);
    let (commits, named) = match rows(root) {
        Ok(rows) => rows,
        Err(error) => {
            faults.push(format!("UNREAD rows: {error}"));
            return faults;
        }
    };
    for (commit, key) in answered(acknowledged, "commit") {
        let held =
            |(held, held_key): &(i64, String)| commit.parse() == Ok(*held) && key == held_key;
        if !commits.iter().any(held) {
            faults.push(format!("LOST commit {commit} {key}"));
        }
    }

    let store = match KernelStore::open(root) {
        Ok(store) => store,
        Err(error) => {
            faults.push(format!("REFUSED second open: {error}"));
            return faults;
        }
    };
    for (digest, evidence_id) in &named {
        if let Err(error) = store.read_artifact(&handle(digest, evidence_id)) {
            faults.push(format!("NAMED artifact {evidence_id} unserved: {error}"));
        }
    }
    let taken = seed_domain(&store).and_then(|_| {
        store
            .commit(intent("behind-the-cut", b"cut"), |_| Ok(String::new()))
            .map(|receipt| receipt.commit_seq)
            .map_err(|error| error.to_string())
    });
    if let Err(error) = &taken {
        faults.push(format!("REFUSED commit: {error}"));
    }
    if let Err(error) = store.ingest_artifact(request("artifact-behind-the-cut")) {
        faults.push(format!("REFUSED artifact: {error}"));
    }
    drop(store);
    match (taken, rows(root)) {
        (Ok(taken), Ok((commits, _)))
            if !commits.contains(&(taken, "behind-the-cut".to_owned())) =>
        {
            faults.push("LOST commit taken behind the cut".to_owned());
        }
        (_, Err(error)) => faults.push(format!("UNREAD rows behind a commit: {error}")),
        _ => {}
    }
    if let Err(error) = KernelStore::open(root) {
        faults.push(format!("REFUSED third open: {error}"));
    }
    faults
}

/// The child role behind each state: its answer is `OK` or one line for each fault.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_a_root_behind_a_cut() {
    power_cut::answer(faults_behind_the_cut(
        &nested_root(),
        &power_cut::acknowledged(),
    ));
}

/// The child role behind each state of the second run.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_the_found_root_behind_a_cut() {
    power_cut::answer(faults_behind_the_cut(
        &power_cut::root(),
        &power_cut::acknowledged(),
    ));
}

#[test]
fn the_states_a_power_cut_may_leave_open_and_hold_what_the_run_was_answered() {
    power_cut::check_the_states(RUN_ROLE, CHECK_ROLE, EVERY);
}

/// An open that syncs the holders of the directories it made alone fails here.
#[test]
fn the_states_behind_a_root_the_open_found_hold_what_the_run_was_answered() {
    power_cut::check_the_states(FOUND_ROOT_RUN_ROLE, FOUND_ROOT_CHECK_ROLE, 1);
}
