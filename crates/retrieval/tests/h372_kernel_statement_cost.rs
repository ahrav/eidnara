//! Outside seat h372 (explore, fields): what the kernel's statement of its live source occurrences costs beside the
//! source export that a catch-up window already runs, timed on the host that runs it. A measurement of one operation,
//! ignored by default:
//! `cargo test -p retrieval --release --locked --test h372_kernel_statement_cost -- --ignored --nocapture`.

use std::num::{NonZeroU64, NonZeroUsize};
use std::time::{Duration, Instant};

use kernel::source_identity::{Occurrence, OccurrenceClass};
use kernel::{
    ArtifactIngestRequest, CommitIntent, DomainSpec, ExportWindow, KernelStore, ProviderEgress,
    RepositoryProvenance, Sensitivity, SourceDescriptorRequest, SourceHoldAdmission,
    SourceHoldBinding, SourceHoldBounds, SourcePageBounds,
};
use retrieval::live_set::LiveSet;
use sha2::{Digest, Sha256};

const CONSUMER: &str = "search";

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "retrieval-h372-statement-cost".to_string(),
        operation_key: key.to_string(),
        request_digest: format!("{:x}", Sha256::digest(key.as_bytes())),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn admission() -> SourceHoldAdmission {
    SourceHoldAdmission {
        max_references: NonZeroUsize::new(1 << 20).unwrap(),
        max_encoded_bytes: NonZeroU64::new(1 << 30).unwrap(),
    }
}

/// Publishes messages `from..to`, 32 a commit, each over an artifact of its own.
fn publish(kernel: &KernelStore, from: usize, to: usize) {
    let all: Vec<usize> = (from..to).collect();
    for chunk in all.chunks(32) {
        let handles: Vec<_> = chunk
            .iter()
            .map(|index| {
                kernel
                    .ingest_exact_artifact(ArtifactIngestRequest {
                        intent: intent(&format!("artifact-{index}")),
                        payload: format!("message {index} about module{} zq{index}", index % 97)
                            .into_bytes(),
                        evidence_id: format!("evidence-{index}"),
                        object_id: format!("evidence-object-{index}"),
                        object_kind: "evidence".to_string(),
                        domain_id: "domain".to_string(),
                        source_kind: "tool_output".to_string(),
                        source_id: format!("native/{index}"),
                        source_revision: 1,
                        media_type: "text/plain".to_string(),
                        retention_class: "canonical".to_string(),
                        retain_until: None,
                        asserted_sensitivity: Sensitivity::Normal,
                        provider_egress: ProviderEgress::RemoteAllowed,
                        provenance: Some(RepositoryProvenance {
                            repository_id: "repo".to_string(),
                            revision: "abc123".to_string(),
                        }),
                    })
                    .unwrap()
            })
            .collect();
        kernel
            .commit(intent(&format!("publish-{}", chunk[0])), |envelope| {
                for (index, handle) in chunk.iter().zip(&handles) {
                    let message_id = format!("msg-{index}");
                    let text = format!("message {index} about module{} zq{index}", index % 97);
                    let identity = [
                        ("project_id", "proj-a"),
                        ("harness", "opencode"),
                        ("session_id", "sess-01"),
                        ("message_id", message_id.as_str()),
                        ("block_index", "0"),
                    ];
                    envelope
                        .publish_source_descriptor(&SourceDescriptorRequest {
                            source_policy: kernel::SourceDescriptorPolicy::Native,
                            occurrence: Occurrence {
                                class: "messages",
                                identity: &identity,
                                revision: "1",
                                representation: "text",
                                span: None,
                            },
                            domain_id: "domain",
                            scope_id: None,
                            evidence_id: &handle.evidence_id,
                            artifact_digest: &handle.digest,
                            buffer: &text,
                            sensitivity: Sensitivity::Normal,
                            observed_at: 1,
                            expected_head: None,
                            outcome: None,
                        })
                        .unwrap();
                }
                Ok(String::new())
            })
            .unwrap();
    }
}

/// Every page of `window` under the hold, 64 rows a page, as a catch-up episode walks it; returns the row count.
fn export(
    kernel: &KernelStore,
    binding: &SourceHoldBinding,
    hold_id: &str,
    now: i64,
    window: ExportWindow,
) -> usize {
    let bounds = SourcePageBounds {
        max_rows: NonZeroUsize::new(64).unwrap(),
        max_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
        max_decoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
        max_row_bytes: NonZeroU64::new(1 << 16).unwrap(),
    };
    let (mut rows, mut cursor) = (0, None);
    loop {
        let page = kernel
            .export_source_page(binding, hold_id, now, window, cursor.as_ref(), bounds)
            .unwrap();
        rows += page.rows.len();
        match page.next {
            Some(next) => cursor = Some(next),
            None => return rows,
        }
    }
}

fn median(samples: &mut [Duration]) -> f64 {
    samples.sort();
    samples[samples.len() / 2].as_secs_f64() * 1e6
}

/// A kernel of `descriptors` live messages under a hold, then a window of one commit with eight new messages: the
/// kernel's statement of the whole live set at the window's end and its statement of the window's changes, beside the
/// export of that window, which the catch-up runs today, and beside the export a rebuild runs.
#[test]
#[ignore = "a timing of one operation; see the head of this file"]
fn what_the_kernels_statement_costs_beside_a_windows_export() {
    println!(
        "| live descriptors | statement of the whole live set (us, median of 21) | over the window's export | changes by the export's row source (us, median of 21) | over the window's export | changes by the commit history (us, median of 21) | over the window's export | export of a window of 8 rows (us, median of 7) | export of the whole snapshot (us, median of 3) |"
    );
    println!("|---|---|---|---|---|---|---|---|---|");
    for descriptors in [1_000usize, 5_000, 20_000] {
        let dir = tempfile::tempdir().unwrap();
        let kernel = KernelStore::open(dir.path().join("kernel")).unwrap();
        kernel
            .commit(intent("seed"), |envelope| {
                envelope.insert_domain(DomainSpec {
                    domain_id: "domain".to_string(),
                    object_id: "domain-object".to_string(),
                    name: "Name".to_string(),
                    source_kind: "fixture".to_string(),
                    source_id: "domain".to_string(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?;
                envelope.register_outbox_consumer(CONSUMER, 1)?;
                Ok(String::new())
            })
            .unwrap();
        publish(&kernel, 0, descriptors);
        let binding = SourceHoldBinding {
            consumer_id: CONSUMER.to_string(),
            lease_epoch: kernel.lease_epoch(),
            source_policy_version: "source-policy.v1".to_string(),
        };
        let hold = kernel
            .capture_source_hold(
                &binding,
                SourceHoldBounds {
                    max_descriptor_rows: NonZeroUsize::new(1 << 20).unwrap(),
                    admission: admission(),
                    expiry_ms: NonZeroU64::new(20 * 24 * 60 * 60 * 1000).unwrap(),
                },
            )
            .unwrap();
        publish(&kernel, descriptors, descriptors + 8);
        let through = kernel.tip().unwrap();
        kernel
            .extend_source_hold(&binding, &hold.hold_id, through, admission())
            .unwrap();

        let mut statement = Vec::new();
        for _ in 0..21 {
            let started = Instant::now();
            let live = kernel.live_source_occurrences(through).unwrap();
            let set = LiveSet::of(
                live.iter()
                    .map(|(class, id)| (OccurrenceClass::from_code(class).unwrap(), id.as_str())),
            )
            .unwrap();
            statement.push(started.elapsed());
            assert_eq!(
                set.class(OccurrenceClass::Messages).live as usize,
                descriptors + 8
            );
        }
        let window = ExportWindow::Delta {
            after: hold.snapshot,
            through,
        };
        let mut changes = Vec::new();
        for _ in 0..21 {
            let started = Instant::now();
            let found = kernel.live_source_changes(hold.snapshot, through).unwrap();
            let mut moved = LiveSet::default();
            for (class, id) in &found.arrived {
                moved
                    .insert(OccurrenceClass::from_code(class).unwrap(), id)
                    .unwrap();
            }
            changes.push(started.elapsed());
            assert_eq!((found.arrived.len(), found.left.len()), (8, 0));
        }
        let mut history = Vec::new();
        for _ in 0..21 {
            let started = Instant::now();
            let found = kernel
                .live_source_changes_by_history(hold.snapshot, through)
                .unwrap();
            let mut moved = LiveSet::default();
            for (class, id) in &found.arrived {
                moved
                    .insert(OccurrenceClass::from_code(class).unwrap(), id)
                    .unwrap();
            }
            history.push(started.elapsed());
            assert_eq!((found.arrived.len(), found.left.len()), (8, 0));
        }
        let mut delta = Vec::new();
        for _ in 0..7 {
            let started = Instant::now();
            let rows = export(&kernel, &binding, &hold.hold_id, hold.captured_at, window);
            delta.push(started.elapsed());
            assert_eq!(rows, 8);
        }
        let mut snapshot = Vec::new();
        for _ in 0..3 {
            let started = Instant::now();
            let rows = export(
                &kernel,
                &binding,
                &hold.hold_id,
                hold.captured_at,
                ExportWindow::Snapshot,
            );
            snapshot.push(started.elapsed());
            assert_eq!(rows, descriptors);
        }
        let (statement, changes, history, delta, snapshot) = (
            median(&mut statement),
            median(&mut changes),
            median(&mut history),
            median(&mut delta),
            median(&mut snapshot),
        );
        println!(
            "| {} | {statement:.0} | {:.2} | {changes:.0} | {:.2} | {history:.0} | {:.3} | {delta:.0} | {snapshot:.0} |",
            descriptors + 8,
            statement / delta,
            changes / delta,
            history / delta
        );
    }
}
