//! Outside seat h193 (explore, system): one digest under several references at the kernel's own interface.
//!
//! `outside_h193_delete_and_purge_reach_every_holder` prints, as `H193K|` lines, what a deletion that names one
//! reference's evidence id does to another reference of the same bytes. It is a measurement and asserts nothing
//! about the answers.
//!
//! `outside_h193_cost` (ignored; run it in release with `--ignored --nocapture`) prints, as `H193C|` lines, the time
//! of one ingest and of one read on a store of `H193_ROWS` evidence rows (10,000 by default), once with a digest a
//! row and once with one digest under every row.

#![cfg(feature = "test-support")]

use std::time::{Duration, Instant};

use kernel::{
    ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest, ArtifactDestination,
    ArtifactHandle, ArtifactIngestRequest, CommitIntent, DecisionPayload, DecisionSpec, DomainSpec,
    KernelStore, ProviderEgress, RepositoryProvenance, Sensitivity,
};
use sha2::{Digest, Sha256};

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "outside-h193".to_string(),
        operation_key: key.to_string(),
        request_digest: format!("{:x}", Sha256::digest(key.as_bytes())),
        actor: "test".to_string(),
        cause: "measurement".to_string(),
    }
}

fn seed_domain(store: &KernelStore) {
    store
        .commit(intent("domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain".to_string(),
                object_id: "domain-object".to_string(),
                name: "fixture".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok("domain".to_string())
        })
        .unwrap();
}

fn request(key: &str, payload: &[u8], class: Sensitivity) -> ArtifactIngestRequest {
    ArtifactIngestRequest {
        intent: intent(&format!("ingest-{key}")),
        payload: payload.to_vec(),
        evidence_id: format!("evidence-{key}"),
        object_id: format!("evidence-object-{key}"),
        object_kind: "evidence".to_string(),
        domain_id: "domain".to_string(),
        source_kind: "repository".to_string(),
        source_id: format!("src/{key}"),
        source_revision: 1,
        media_type: "text/plain".to_string(),
        retention_class: "canonical".to_string(),
        retain_until: None,
        asserted_sensitivity: class,
        provider_egress: ProviderEgress::RemoteAllowed,
        provenance: Some(RepositoryProvenance {
            repository_id: "repo".to_string(),
            revision: "abc123".to_string(),
        }),
    }
}

fn deletion(key: &str, evidence_id: &str, kind: ArtifactDeletionKind) -> ArtifactDeletionRequest {
    let purge = kind == ArtifactDeletionKind::Purge;
    ArtifactDeletionRequest {
        intent: intent(&format!("deletion-{key}")),
        identity: ArtifactDeletionIdentity::EvidenceId(evidence_id.to_string()),
        kind,
        operator_id: purge.then(|| "operator-x".to_string()),
        target_locator: purge.then(|| "incident://h193".to_string()),
        reason: purge.then(|| "made-up".to_string()),
        deleted_at: 42,
    }
}

fn said<T: std::fmt::Debug, E: std::fmt::Debug>(result: &Result<T, E>) -> String {
    match result {
        Ok(value) => format!("Ok({value:?})"),
        Err(error) => format!("Err({error:?})"),
    }
}

#[test]
fn outside_h193_delete_and_purge_reach_every_holder() {
    for kind in [ArtifactDeletionKind::Delete, ArtifactDeletionKind::Purge] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        seed_domain(&store);
        let bytes = b"h193 made-up bytes two references share\n";
        let w = store
            .ingest_artifact(request("w", bytes, Sensitivity::Normal))
            .unwrap();
        let x = store
            .ingest_artifact(request("x", bytes, Sensitivity::Normal))
            .unwrap();
        assert_eq!(w.digest, x.digest);
        let label = format!("{kind:?} by X's evidence id");
        println!(
            "H193K|{label}|W before: read_artifact|{}",
            said(&store.read_artifact(&w).map(|b| b.len()))
        );
        let result = store.delete_artifact(deletion(&format!("{kind:?}"), &x.evidence_id, kind));
        println!(
            "H193K|{label}|result.affected_object_ids|{}",
            said(
                &result
                    .as_ref()
                    .map(|result| result.affected_object_ids.clone())
            )
        );
        println!(
            "H193K|{label}|W after: read_artifact|{}",
            said(&store.read_artifact(&w).map(|b| b.len()))
        );
        println!(
            "H193K|{label}|W after: artifact_egress_facts local|{}",
            said(&store.artifact_egress_facts(&w, ArtifactDestination::Local))
        );
        let again = store.ingest_artifact(request("w-again", bytes, Sensitivity::Normal));
        println!(
            "H193K|{label}|W ingests the bytes again|{}",
            said(&again.map(|handle| handle.evidence_id))
        );
        let never = ArtifactHandle {
            digest: w.digest.clone(),
            evidence_id: "evidence-never".to_string(),
        };
        println!(
            "H193K|{label}|a caller that never held them: artifact_egress_facts remote|{}",
            said(&store.artifact_egress_facts(&never, ArtifactDestination::Remote))
        );
    }
}

/// A store that stands with the class the digest-wide fold wrote: the first reference's row carries `secret`, as a
/// second holder's ingest left it. Prints what a reader of that row and what the next reference to the bytes are
/// answered.
#[test]
fn outside_h193_rows_of_a_store_with_the_merged_class() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    seed_domain(&store);
    let bytes = b"h193 made-up bytes of a store that stands\n";
    let first = store
        .ingest_artifact(request("old", bytes, Sensitivity::Normal))
        .unwrap();
    let written = rusqlite::Connection::open(root.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE evidence_meta SET sensitivity_class='secret' WHERE artifact_digest=?1",
            [&first.digest],
        )
        .unwrap();
    println!("H193S|rows the fold's update is written onto by hand|{written}");
    println!(
        "H193S|the old reference, read as it stands|{}",
        said(&store.artifact_egress_facts(&first, ArtifactDestination::Local))
    );
    let next = store
        .ingest_artifact(request("new", bytes, Sensitivity::Normal))
        .unwrap();
    println!(
        "H193S|the next reference to the same bytes, declared normal|{}",
        said(&store.artifact_egress_facts(&next, ArtifactDestination::Local))
    );
    println!(
        "H193S|the old reference after it|{}",
        said(&store.artifact_egress_facts(&first, ArtifactDestination::Local))
    );
}

fn decision(object_id: &str, evidence_id: &str) -> DecisionSpec {
    DecisionSpec {
        decision_id: format!("{object_id}-decision"),
        object_id: object_id.to_string(),
        domain_id: "domain".to_string(),
        proposition_id: None,
        scope_id: None,
        anchor_id: None,
        evidence_id: Some(evidence_id.to_string()),
        decision_kind: "memory".to_string(),
        payload: DecisionPayload {
            summary: "a made-up fact".to_string(),
            rationale: String::new(),
        },
        source_kind: "repo".to_string(),
        source_id: format!("{object_id}-lineage"),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

fn micros(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1e6
}

/// Median, 10th and 90th percentile of `samples`, in microseconds.
fn spread(samples: &mut [f64]) -> String {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let at = |q: f64| samples[((samples.len() - 1) as f64 * q).round() as usize];
    format!(
        "median_us={:.1} p10_us={:.1} p90_us={:.1} n={}",
        at(0.5),
        at(0.1),
        at(0.9),
        samples.len()
    )
}

fn timed_ingests(store: &KernelStore, keys: impl Iterator<Item = (String, Vec<u8>)>) -> Vec<f64> {
    keys.map(|(key, payload)| {
        let request = request(&key, &payload, Sensitivity::Normal);
        let start = Instant::now();
        store.ingest_artifact(request).unwrap();
        micros(start.elapsed())
    })
    .collect()
}

fn timed_reads(store: &KernelStore, owners: &[(String, ArtifactHandle)]) -> (Vec<f64>, Vec<f64>) {
    let mut facts = Vec::new();
    let mut candidates = Vec::new();
    for (owner, handle) in owners {
        let start = Instant::now();
        store
            .artifact_egress_facts(handle, ArtifactDestination::Remote)
            .unwrap();
        facts.push(micros(start.elapsed()));
        let named = [(owner.clone(), Some(handle.digest.clone()))];
        let start = Instant::now();
        store
            .egress_candidates(&named, ArtifactDestination::Remote)
            .unwrap();
        candidates.push(micros(start.elapsed()));
    }
    (facts, candidates)
}

fn owners(
    store: &KernelStore,
    layout: &str,
    handles: &[ArtifactHandle],
) -> Vec<(String, ArtifactHandle)> {
    handles
        .iter()
        .enumerate()
        .map(|(index, handle)| {
            let object_id = format!("owner-{layout}-{index}");
            store
                .commit(intent(&format!("owner-{layout}-{index}")), |envelope| {
                    envelope.insert_decision(decision(&object_id, &handle.evidence_id))?;
                    Ok(String::new())
                })
                .unwrap();
            (object_id, handle.clone())
        })
        .collect()
}

#[test]
#[ignore = "a measurement of seat h193; run in release with --ignored --nocapture"]
fn outside_h193_cost() {
    let rows: usize = std::env::var("H193_ROWS")
        .ok()
        .and_then(|rows| rows.parse().ok())
        .unwrap_or(10_000);
    let base = std::env::var_os("H193_BENCH_ROOT").map(std::path::PathBuf::from);
    let scratch = match &base {
        Some(base) => tempfile::tempdir_in(base).unwrap(),
        None => tempfile::tempdir().unwrap(),
    };
    const SAMPLES: usize = 200;

    // A digest a row.
    let store = KernelStore::open(&scratch.path().join("distinct")).unwrap();
    seed_domain(&store);
    let mut handles = Vec::new();
    let build = Instant::now();
    for index in 0..rows {
        let payload = format!("h193 made-up distinct payload number {index}\n").into_bytes();
        let handle = store
            .ingest_artifact(request(&format!("d{index}"), &payload, Sensitivity::Normal))
            .unwrap();
        if index < SAMPLES {
            handles.push(handle);
        }
    }
    println!(
        "H193C|distinct|build of {rows} rows|seconds={:.2}",
        build.elapsed().as_secs_f64()
    );
    let mut fresh = timed_ingests(
        &store,
        (0..SAMPLES).map(|index| {
            (
                format!("dn{index}"),
                format!("h193 made-up new payload {index}\n").into_bytes(),
            )
        }),
    );
    println!(
        "H193C|distinct|ingest of a new digest at {rows} rows|{}",
        spread(&mut fresh)
    );
    let mut again = timed_ingests(
        &store,
        (0..SAMPLES).map(|index| {
            (
                format!("dr{index}"),
                format!("h193 made-up distinct payload number {index}\n").into_bytes(),
            )
        }),
    );
    println!(
        "H193C|distinct|ingest of a second reference to a held digest at {rows} rows|{}",
        spread(&mut again)
    );
    let owners_distinct = owners(&store, "distinct", &handles);
    let (mut facts, mut candidates) = timed_reads(&store, &owners_distinct);
    println!(
        "H193C|distinct|artifact_egress_facts at {rows} rows|{}",
        spread(&mut facts)
    );
    println!(
        "H193C|distinct|egress_candidates of one owner at {rows} rows|{}",
        spread(&mut candidates)
    );
    drop(store);

    // One digest under every row.
    let store = KernelStore::open(&scratch.path().join("shared")).unwrap();
    seed_domain(&store);
    let bytes = b"h193 made-up bytes that every reference shares\n".to_vec();
    let mut handles = Vec::new();
    let mut marks: Vec<(usize, Vec<f64>)> = [1, 10, 100, 1_000, 10_000, 100_000]
        .into_iter()
        .filter(|mark| *mark <= rows)
        .map(|mark| (mark, Vec::new()))
        .collect();
    let build = Instant::now();
    for index in 0..rows {
        let request = request(&format!("s{index}"), &bytes, Sensitivity::Normal);
        let start = Instant::now();
        let handle = store.ingest_artifact(request).unwrap();
        let took = micros(start.elapsed());
        for (mark, samples) in &mut marks {
            // The twenty ingests that end at the mark, so the last of them is the mark's own.
            if index < *mark && index + 20 >= *mark {
                samples.push(took);
            }
        }
        if index < SAMPLES {
            handles.push(handle);
        }
    }
    println!(
        "H193C|shared|build of {rows} references|seconds={:.2}",
        build.elapsed().as_secs_f64()
    );
    for (mark, samples) in &mut marks {
        println!(
            "H193C|shared|ingest of reference number {mark} to one digest|{}",
            spread(samples)
        );
    }
    let mut more = timed_ingests(
        &store,
        (0..SAMPLES).map(|index| (format!("sn{index}"), bytes.clone())),
    );
    println!(
        "H193C|shared|ingest of one more reference at {rows} references|{}",
        spread(&mut more)
    );
    let owners_shared = owners(&store, "shared", &handles);
    let (mut facts, mut candidates) = timed_reads(&store, &owners_shared);
    println!(
        "H193C|shared|artifact_egress_facts at {rows} references|{}",
        spread(&mut facts)
    );
    println!(
        "H193C|shared|egress_candidates of one owner at {rows} references|{}",
        spread(&mut candidates)
    );
}
