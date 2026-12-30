#![cfg(feature = "test-support")]
//! Memory-domain reads over a store whose other domains and approved dependents outnumber its memory decisions.

use std::collections::HashMap;

use kernel::{
    AdmissionDomainSpec, AdmissionEvent, AdmissionRequest, ArtifactIngestRequest, ChunkRow,
    CommitIntent, DecisionContent, DecisionPayload, DecisionRow, DecisionSpec, DomainSpec,
    EventKind, KernelError, KernelStore, ProviderEgress, RepositoryProvenance, Sensitivity,
    ServingPosition, SourceClass, StagingCandidateSpec, Surface, TaintClass, VisibleAsOf,
    VisibleRow,
};
use rusqlite::Connection;
use sha2::{Digest, Sha256};

const MEMORY: &str = "memory";

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "kernel-canonical-read-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn domain(domain_id: &str) -> DomainSpec {
    DomainSpec {
        domain_id: domain_id.to_string(),
        object_id: format!("{domain_id}-object"),
        name: domain_id.to_string(),
        source_kind: "fixture".to_string(),
        source_id: domain_id.to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

fn decision(object: &str, domain_id: &str, kind: &str) -> DecisionSpec {
    DecisionSpec {
        decision_id: format!("decision-{object}"),
        object_id: object.to_string(),
        domain_id: domain_id.to_string(),
        proposition_id: None,
        scope_id: None,
        anchor_id: None,
        evidence_id: None,
        decision_kind: kind.to_string(),
        payload: DecisionPayload {
            summary: format!("summary {object}"),
            rationale: format!("rationale {object}"),
        },
        source_kind: "repo".to_string(),
        source_id: format!("src/{object}"),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

fn explicit(object: &str) -> AdmissionRequest {
    AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object.to_string()),
        source_class: Some(SourceClass::ExplicitUser),
        taint_class: Some(TaintClass::UserExplicit),
        event: AdmissionEvent {
            kind: EventKind::Other,
            trigger_object_id: None,
            approval_object_id: None,
            evidence_id: None,
            reason: "fixture".to_string(),
        },
    }
}

/// The `approval` fixture has standing as an admitted, active, approved decision.
fn seed_approval(root: &std::path::Path) {
    let store = KernelStore::open(root).unwrap();
    store
        .commit(intent("approval-domain"), |envelope| {
            envelope.insert_domain(domain("approval-domain"))?;
            Ok(String::new())
        })
        .unwrap();
    drop(store);
    Connection::open(root.join("kernel.sqlite"))
        .unwrap()
        .execute_batch(
            "PRAGMA foreign_keys=ON;
             INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (
                 'approval','decision','approval-domain','fixture','approval',1,1,'normal'
             );
             INSERT INTO decisions(
                 decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                 sensitivity_class
             ) VALUES ('approval-decision','approval','adr_accepted',X'7b7d',1,'normal');
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                 outcome,sensitivity_class,policy_revision,reason,elevated_support,commit_seq,
                 decided_at
             ) VALUES (
                 'approval-admission','approval','fixture','approval',1,'explicit_user',
                 'user_explicit','accepted_adr','approved','approved','active','automatic',
                 'admit','normal',1,'fixture',1,1,1
             );",
        )
        .unwrap();
}

/// Admits `count` domain candidates whose admissions cite `approval`.
fn admit_approved_dependents(store: &KernelStore, count: usize) {
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap();
    for n in 0..count {
        let candidate = format!("dependent-{n}");
        store
            .stage_candidate(StagingCandidateSpec {
                extraction_run_id: format!("run-{candidate}"),
                candidate_id: candidate.clone(),
                extractor: "fixture".to_string(),
                source_kind: "repo".to_string(),
                source_id: format!("source-{candidate}"),
                source_revision: 1,
                candidate_kind: "domain".to_string(),
                payload: format!("name-{candidate}"),
                provenance: Some(RepositoryProvenance {
                    repository_id: "repo".to_string(),
                    revision: "abc123".to_string(),
                }),
                recorded_at: now,
                lease_expires_at: now + 600_000,
            })
            .unwrap();
        let request = AdmissionRequest {
            candidate_id: Some(candidate.clone()),
            subject_object_id: None,
            source_class: Some(SourceClass::ModelInference),
            taint_class: Some(TaintClass::AssistantInference),
            event: AdmissionEvent {
                kind: EventKind::Verify,
                trigger_object_id: Some(format!("observation-{candidate}")),
                approval_object_id: Some("approval".to_string()),
                evidence_id: None,
                reason: "fixture".to_string(),
            },
        };
        store
            .commit(intent(&candidate), |envelope| {
                envelope.admit_domain_candidate(
                    request,
                    AdmissionDomainSpec {
                        domain_id: format!("domain-{candidate}"),
                        object_id: format!("object-{candidate}"),
                        name: format!("name-{candidate}"),
                    },
                )?;
                Ok(String::new())
            })
            .unwrap();
    }
}

/// `memory` admitted decisions in the memory domain, `noise` admitted decisions of another domain, and
/// `dependents` approved domain objects that cite one approval.
fn store_with(
    root: &std::path::Path,
    memory: usize,
    noise: usize,
    dependents: usize,
) -> KernelStore {
    seed_approval(root);
    let store = KernelStore::open(root).unwrap();
    store
        .commit(intent("domains"), |envelope| {
            envelope.insert_domain(domain(MEMORY))?;
            envelope.insert_domain(domain("noise"))?;
            Ok(String::new())
        })
        .unwrap();
    for (prefix, domain_id, count) in [("memory", MEMORY, memory), ("noise", "noise", noise)] {
        for chunk in (0..count).collect::<Vec<_>>().chunks(256) {
            store
                .commit(intent(&format!("{prefix}-{}", chunk[0])), |envelope| {
                    for n in chunk {
                        let object = format!("{prefix}-{n}");
                        let kind = if n % 3 == 0 {
                            "constraint"
                        } else {
                            "preference"
                        };
                        envelope.insert_decision(decision(&object, domain_id, kind))?;
                        envelope.record_admission(explicit(&object))?;
                    }
                    Ok(String::new())
                })
                .unwrap();
        }
    }
    admit_approved_dependents(&store, dependents);
    store
}

fn ids(visible: &VisibleAsOf) -> Vec<(String, String)> {
    visible
        .rows
        .iter()
        .map(|row| {
            (
                row.object.object_id.clone(),
                format!("{:?}", row.visibility),
            )
        })
        .collect()
}

/// The domain selection returns exactly the rows a full read keeps after filtering to memory-domain decisions,
/// with the same visibility.
#[test]
fn the_domain_selection_equals_the_filtered_full_read() {
    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 40, 60, 12);
    let tip = store.tip().unwrap();
    for surface in [Surface::AutoInject, Surface::ExplicitSearch] {
        let all = store
            .visible_as_of_in_scope(surface, tip, None, None)
            .unwrap();
        let mut expected = all.clone();
        expected
            .rows
            .retain(|row| row.object.object_kind == "decision" && row.object.domain_id == MEMORY);
        let selected = store
            .visible_domain_decisions_as_of_in_scope(surface, tip, MEMORY, None)
            .unwrap();
        assert_eq!(ids(&selected), ids(&expected), "{surface:?}");
        assert_eq!(selected.rows, expected.rows, "{surface:?}");
        if surface == Surface::ExplicitSearch {
            assert_eq!(selected.rows.len(), 40);
        }
        assert_eq!(
            (selected.known_as_of, selected.tip),
            (all.known_as_of, all.tip)
        );
    }
}

fn ingest_decision_kind_artifact(store: &KernelStore, sensitivity: Sensitivity) -> String {
    let payload = b"an artifact registered as a decision".to_vec();
    let mut intent = intent("decision-kind-artifact");
    intent.request_digest = format!("{:x}", Sha256::digest(&payload));
    store
        .ingest_artifact(ArtifactIngestRequest {
            intent,
            payload,
            evidence_id: "decision-kind-evidence".to_string(),
            object_id: "decision-kind-artifact".to_string(),
            object_kind: "decision".to_string(),
            domain_id: MEMORY.to_string(),
            source_kind: "fixture".to_string(),
            source_id: "decision-kind-artifact".to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: sensitivity,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: Some(RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: "abc123".to_string(),
            }),
        })
        .unwrap()
        .evidence_id
}

/// Domain decision reads enforce artifact sensitivity even when the artifact's `object_kind` is `decision`: a replay
/// that tightens the artifact to secret withholds it from the full read and from the domain read alike.
#[test]
fn a_commit_reports_the_time_it_was_recorded() {
    let directory = tempfile::tempdir().unwrap();
    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let store = store_with(directory.path(), 1, 0, 0);
    let tip = store.tip().unwrap();
    assert!(tip >= 1);
    let mut previous = before;
    for commit_seq in 1..=tip {
        let recorded = store
            .commit_recorded_at(commit_seq)
            .unwrap()
            .expect("every commit in the log has a time");
        assert!(
            recorded >= previous,
            "commit {commit_seq} is recorded no earlier than the one before it"
        );
        previous = recorded;
    }
    assert_eq!(store.commit_recorded_at(tip + 1).unwrap(), None);
    assert_eq!(store.commit_recorded_at(0).unwrap(), None);
}

#[test]
fn the_domain_selection_folds_the_evidence_class_of_a_decision_kind_artifact() {
    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 3, 0, 0);
    let evidence_id = ingest_decision_kind_artifact(&store, Sensitivity::Normal);
    store
        .commit(intent("admit-decision-kind-artifact"), |envelope| {
            envelope.record_admission(AdmissionRequest {
                candidate_id: None,
                subject_object_id: Some("decision-kind-artifact".to_string()),
                source_class: Some(SourceClass::TrustedLocalCode),
                taint_class: Some(TaintClass::CurrentCode),
                event: AdmissionEvent {
                    kind: EventKind::Other,
                    trigger_object_id: None,
                    approval_object_id: None,
                    evidence_id: Some(evidence_id.clone()),
                    reason: "fixture".to_string(),
                },
            })?;
            Ok(String::new())
        })
        .unwrap();
    let served = |surface: Surface| {
        let tip = store.tip().unwrap();
        let mut full = store
            .visible_as_of_in_scope(surface, tip, None, None)
            .unwrap();
        full.rows
            .retain(|row| row.object.object_kind == "decision" && row.object.domain_id == MEMORY);
        let selected = store
            .visible_domain_decisions_as_of_in_scope(surface, tip, MEMORY, None)
            .unwrap();
        (full.rows, selected.rows)
    };
    let names_artifact = |rows: &[kernel::VisibleRow]| {
        rows.iter()
            .any(|row| row.object.object_id == "decision-kind-artifact")
    };
    let (full, selected) = served(Surface::ExplicitSearch);
    assert!(
        names_artifact(&full) && names_artifact(&selected),
        "the fixture must serve the artifact before the replay"
    );

    ingest_decision_kind_artifact(&store, Sensitivity::Secret);
    for surface in Surface::ALL {
        let (full, selected) = served(*surface);
        assert!(!names_artifact(&full), "{surface:?}");
        assert_eq!(selected, full, "{surface:?}");
    }
}

/// Under a scope term both domain reads serve an artifact registered as a decision, a registry object of kind
/// `decision` with no row of `decisions`, as the full read does, where the rule reads by commits: the memory
/// domain holds twelve decisions of another project's scope, which the term cannot keep, and the commit list
/// visits two rows of the store, the approval (a decision with no scope) and the artifact's evidence row. A
/// commit list drawn from `decisions` alone does not hold the artifact's commit, and the read drops the row.
#[test]
fn the_domain_read_by_a_scopes_commits_serves_a_decision_kind_artifact() {
    use kernel::{Dimension, ScopeSpec, ScopeTermFilter, ScopeTermSpec};

    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 0, 0, 0);
    ingest_decision_kind_artifact(&store, Sensitivity::Normal);
    store
        .commit(intent("other-project"), |envelope| {
            envelope.insert_scope(ScopeSpec {
                scope_id: "other".to_string(),
                object_id: "other-scope".to_string(),
                domain_id: MEMORY.to_string(),
                source_kind: "fixture".to_string(),
                source_id: "other-scope".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
                terms: vec![ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "exact".to_string(),
                    exact_value: Some("other".to_string()),
                    ..ScopeTermSpec::default()
                }],
            })?;
            for n in 0..12 {
                let object = format!("other-{n}");
                envelope.insert_decision(DecisionSpec {
                    scope_id: Some("other".to_string()),
                    ..decision(&object, MEMORY, "constraint")
                })?;
                envelope.record_admission(explicit(&object))?;
            }
            envelope.record_admission(explicit("decision-kind-artifact"))?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    let term = Some(ScopeTermFilter {
        dimension: Dimension::Project,
        value: "eidnara",
    });
    let mut full = store
        .visible_as_of_in_scope(Surface::ExplicitSearch, tip, None, term)
        .unwrap();
    full.rows
        .retain(|row| row.object.object_kind == "decision" && row.object.domain_id == MEMORY);
    assert_eq!(full.rows.len(), 1);
    assert_eq!(full.rows[0].object.object_id, "decision-kind-artifact");
    let plain = store
        .visible_domain_decisions_as_of_in_scope(Surface::ExplicitSearch, tip, MEMORY, term)
        .unwrap();
    let budget = kernel::applicability::EvalBudget::unbounded();
    let budgeted = store
        .visible_domain_decisions_as_of_in_scope_within_budget(
            Surface::ExplicitSearch,
            tip,
            MEMORY,
            term,
            &budget,
        )
        .unwrap();
    assert_eq!(plain.rows, full.rows);
    assert_eq!(budgeted.rows, full.rows);
}

/// Commits `count` admitted decisions of `domain_id` with summaries of `summary_bytes` bytes, after every row already
/// in the store, so they lead the newest-first serving order.
fn commit_decisions(
    store: &KernelStore,
    prefix: &str,
    domain_id: &str,
    count: usize,
    summary_bytes: usize,
) {
    for chunk in (0..count).collect::<Vec<_>>().chunks(256) {
        store
            .commit(intent(&format!("{prefix}-{}", chunk[0])), |envelope| {
                for n in chunk {
                    let object = format!("{prefix}-{n}");
                    let mut spec = decision(&object, domain_id, "preference");
                    spec.payload.summary = "s".repeat(summary_bytes);
                    envelope.insert_decision(spec)?;
                    envelope.record_admission(explicit(&object))?;
                }
                Ok(String::new())
            })
            .unwrap();
    }
}

/// The rank of `object` in the newest-first serving order (`created_commit_seq` descending, then `object_id`).
fn serving_rank(visible: &VisibleAsOf, object: &str) -> usize {
    let mut rows: Vec<(i64, &str)> = visible
        .rows
        .iter()
        .map(|row| (row.object.created_commit_seq, row.object.object_id.as_str()))
        .collect();
    rows.sort_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(right.1)));
    rows.iter().position(|(_, id)| *id == object).unwrap() + 1
}

/// Row pressure: more than 8,192 newer visible decisions of another domain put the memory target past rank 8,192 of
/// the unfiltered serving order, under 8 MiB of payload, while the domain selection returns it among its own rows.
#[test]
fn the_domain_selection_reaches_a_target_past_the_row_cap_of_the_unfiltered_order() {
    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 3, 0, 0);
    commit_decisions(&store, "pressure", "noise", 8_300, 16);
    let tip = store.tip().unwrap();
    let all = store
        .visible_as_of_in_scope(Surface::ExplicitSearch, tip, None, None)
        .unwrap();
    assert!(serving_rank(&all, "memory-0") > 8_192);
    let payload_bytes: i64 = Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT sum(length(decision_payload)) FROM decisions",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(payload_bytes < 8 * 1024 * 1024, "{payload_bytes}");
    let selected = store
        .visible_domain_decisions_as_of_in_scope(Surface::ExplicitSearch, tip, MEMORY, None)
        .unwrap();
    assert_eq!(selected.rows.len(), 3);
    assert_eq!(serving_rank(&selected, "memory-0"), 1);
}

/// Byte pressure: more than 8 MiB of stored payload in newer decisions of another domain precede the memory target
/// in serving order, under 8,192 rows, while the domain selection reads none of those rows.
#[test]
fn the_domain_selection_reads_no_row_of_another_domains_payload_pressure() {
    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 3, 0, 0);
    commit_decisions(&store, "bytes", "noise", 140, 64 * 1024);
    let tip = store.tip().unwrap();
    let all = store
        .visible_as_of_in_scope(Surface::ExplicitSearch, tip, None, None)
        .unwrap();
    assert!(all.rows.len() < 8_192);
    let noise_bytes: i64 = Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT sum(length(d.decision_payload)) FROM decisions d
             JOIN object_registry o ON o.object_id=d.object_id WHERE o.domain_id='noise'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(noise_bytes > 8 * 1024 * 1024, "{noise_bytes}");
    assert!(serving_rank(&all, "memory-0") > 140);
    let selected = store
        .visible_domain_decisions_as_of_in_scope(Surface::ExplicitSearch, tip, MEMORY, None)
        .unwrap();
    assert_eq!(selected.rows.len(), 3);
    assert!(
        selected
            .rows
            .iter()
            .all(|row| row.object.domain_id == MEMORY)
    );
}

/// The rows of a full read in serving order: newest commit first, then `object_id` ascending.
fn serving_order(visible: &VisibleAsOf) -> Vec<VisibleRow> {
    let mut rows = visible.rows.clone();
    rows.sort_by(|left, right| {
        right
            .object
            .created_commit_seq
            .cmp(&left.object.created_commit_seq)
            .then_with(|| left.object.object_id.cmp(&right.object.object_id))
    });
    rows
}

fn visible_rows(rows: &[ChunkRow]) -> Vec<VisibleRow> {
    rows.iter().map(|entry| entry.row.clone()).collect()
}

fn position(row: &VisibleRow) -> ServingPosition<'_> {
    ServingPosition {
        created_commit_seq: row.object.created_commit_seq,
        object_id: &row.object.object_id,
    }
}

/// The bytes of row text a chunk counts for `rows`, from the rows' own fields: each object's id, kind, domain, source
/// kind and lineage, its scope, and each decision's kind and payload. Every decision of `rows` holds its
/// content, as the rows of an unbounded read do.
fn text_bytes(rows: &[ChunkRow]) -> u64 {
    rows.iter()
        .map(|entry| {
            let object = &entry.row.object;
            let registry = [
                Some(&object.object_id),
                Some(&object.object_kind),
                Some(&object.domain_id),
                Some(&object.source_kind),
                Some(&object.source_id),
                entry.row.scope_id.as_ref(),
            ]
            .into_iter()
            .flatten()
            .map(|text| text.len() as u64)
            .sum::<u64>();
            registry
                + entry.decision.as_ref().map_or(0, |decision| {
                    let content = decision.content.as_ref().expect("a held decision");
                    decision.payload_bytes + content.decision_kind.len() as u64
                })
        })
        .sum()
}

/// Chunks read back to back serve the full read's rows in serving order at every chunk size. A chunk that leaves
/// rows unread ends with a whole commit, holds `min_rows` rows, and would hold fewer without its last commit.
#[test]
fn chunks_serve_the_full_read_in_serving_order_and_stop_at_a_commit_boundary() {
    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 40, 300, 4);
    let tip = store.tip().unwrap();
    for (surface, requested) in [
        (Surface::AutoInject, tip),
        (Surface::ExplicitSearch, tip),
        (Surface::ExplicitSearch, tip - 2),
    ] {
        let all = store
            .visible_as_of_in_scope(surface, requested, None, None)
            .unwrap();
        let expected = serving_order(&all);
        let mut commits: Vec<i64> = expected
            .iter()
            .map(|row| row.object.created_commit_seq)
            .collect();
        commits.dedup();
        assert!(commits.len() > 2, "{surface:?}: {commits:?}");
        // A request for no rows reads as a request for one.
        for min_rows in [0, 1, 2, 41, 257, 10_000] {
            let filled = min_rows.max(1);
            let mut served: Vec<VisibleRow> = Vec::new();
            let mut chunks = 0;
            loop {
                let chunk = store
                    .visible_chunk_as_of_in_scope(
                        surface,
                        requested,
                        served.last().map(position),
                        min_rows,
                        u64::MAX,
                        None,
                        None,
                        None,
                    )
                    .unwrap();
                assert_eq!(
                    (chunk.known_as_of, chunk.tip),
                    (all.known_as_of, all.tip),
                    "{surface:?} min_rows {min_rows}"
                );
                chunks += 1;
                let rows = visible_rows(&chunk.rows);
                let last_commit = rows.last().map(|row| row.object.created_commit_seq);
                let before_last_commit = rows
                    .iter()
                    .filter(|row| Some(row.object.created_commit_seq) != last_commit)
                    .count();
                let len = rows.len();
                served.extend(rows);
                // A chunk that repeats rows would grow the read past the snapshot's rows instead of ending it.
                assert!(
                    served.len() <= expected.len(),
                    "{surface:?} min_rows {min_rows}: {} rows of {}",
                    served.len(),
                    expected.len()
                );
                if chunk.exhausted {
                    break;
                }
                assert!(len >= filled, "{surface:?} min_rows {min_rows}: {len}");
                assert!(
                    before_last_commit < filled,
                    "{surface:?} min_rows {min_rows}: the chunk read past the commit that filled it"
                );
                if let Some(next) = expected.get(served.len()) {
                    assert!(
                        Some(next.object.created_commit_seq) < last_commit,
                        "{surface:?} min_rows {min_rows}: the chunk split a commit"
                    );
                }
            }
            assert_eq!(served, expected, "{surface:?} min_rows {min_rows}");
            if filled == 1 {
                assert!(
                    chunks >= commits.len(),
                    "{surface:?}: {chunks} chunks over {} commits",
                    commits.len()
                );
            }
        }
    }
}

/// A position inside a commit serves the rest of that commit by `object_id` and then every older commit; a
/// position ahead of every row serves the whole read, and the oldest row's position serves nothing.
#[test]
fn a_chunk_after_a_position_serves_exactly_the_rows_that_follow_it() {
    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 40, 300, 4);
    let tip = store.tip().unwrap();
    for surface in [Surface::AutoInject, Surface::ExplicitSearch] {
        let all = store
            .visible_as_of_in_scope(surface, tip, None, None)
            .unwrap();
        let expected = serving_order(&all);
        let after = |position: ServingPosition<'_>| {
            let chunk = store
                .visible_chunk_as_of_in_scope(
                    surface,
                    tip,
                    Some(position),
                    usize::MAX,
                    u64::MAX,
                    None,
                    None,
                    None,
                )
                .unwrap();
            assert!(chunk.exhausted);
            visible_rows(&chunk.rows)
        };
        let inside_a_commit = expected
            .windows(2)
            .position(|pair| pair[0].object.created_commit_seq == pair[1].object.created_commit_seq)
            .unwrap_or(0);
        if surface == Surface::ExplicitSearch {
            assert_eq!(
                expected[inside_a_commit].object.created_commit_seq,
                expected[inside_a_commit + 1].object.created_commit_seq,
                "the explicit-search rows hold a commit with two visible rows"
            );
        }
        for index in [inside_a_commit, expected.len() / 2, expected.len() - 1] {
            assert_eq!(
                after(position(&expected[index])),
                expected[index + 1..],
                "{surface:?} after {index}"
            );
        }
        let ahead = ServingPosition {
            created_commit_seq: tip + 1,
            object_id: "",
        };
        assert_eq!(after(ahead), expected, "{surface:?}");
        // A position names a row by commit and id, so an id no row carries still splits its commit.
        let first = &expected[inside_a_commit];
        let between = format!("{}\u{0}", first.object.object_id);
        let unnamed = ServingPosition {
            created_commit_seq: first.object.created_commit_seq,
            object_id: &between,
        };
        assert_eq!(
            after(unnamed),
            expected[inside_a_commit + 1..],
            "{surface:?}"
        );
    }
}

/// A chunk carries the decision of each decision object: its payload size as stored and, inside the payload
/// budget, its kind and the stored payload, which is the JSON `serde_json` encodes for the payload a read by id
/// returns. An object that is no decision carries none. A decision whose stored payload does not decode carries
/// those bytes too, so a caller that serves decoded payloads finds it and the read by id reports it.
#[test]
fn a_chunk_carries_each_decision_object_with_its_decision() {
    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 40, 300, 4);
    // One payload holds every kind of character the stored encoding treats differently.
    store
        .commit(intent("escaped"), |envelope| {
            let mut spec = decision("memory-escaped", MEMORY, "preference");
            spec.payload.summary = "quote \" slash \\ tab \t bell \u{7} é \u{1F600}".to_string();
            spec.payload.rationale = "line\nbreak \u{7f}".to_string();
            envelope.insert_decision(spec)?;
            envelope.record_admission(explicit("memory-escaped"))?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    let chunk = store
        .visible_chunk_as_of_in_scope(
            Surface::ExplicitSearch,
            tip,
            None,
            usize::MAX,
            u64::MAX,
            None,
            None,
            None,
        )
        .unwrap();
    assert!(chunk.exhausted);
    // The fixture's approval decision stores `{}`, which is no decision payload.
    let undecodable = "approval".to_string();
    assert_eq!(
        store.decisions_for_objects_as_of(std::slice::from_ref(&undecodable), tip),
        Err(KernelError::CorruptCanonicalRow)
    );
    let ids: Vec<String> = chunk
        .rows
        .iter()
        .filter(|entry| entry.row.object.object_kind == "decision")
        .map(|entry| entry.row.object.object_id.clone())
        .filter(|id| *id != undecodable)
        .collect();
    assert_eq!(ids.len(), 341);
    assert!(
        ids.len() + 1 < chunk.rows.len(),
        "the surface serves an object that is no decision"
    );
    let stored: HashMap<String, DecisionRow> = store
        .decisions_for_objects_as_of(&ids, tip)
        .unwrap()
        .into_iter()
        .map(|decision| (decision.object_id.clone(), decision))
        .collect();
    let sizes: HashMap<String, u64> = store
        .decision_payload_sizes_as_of(&ids, tip)
        .unwrap()
        .into_iter()
        .collect();
    for entry in &chunk.rows {
        let id = &entry.row.object.object_id;
        if entry.row.object.object_kind != "decision" {
            assert_eq!(entry.decision, None, "{id}");
            continue;
        }
        let decision = entry.decision.as_ref().expect(id);
        let stored_payload = decision
            .content
            .as_ref()
            .map(|content| &content.stored_payload);
        if *id == undecodable {
            assert_eq!(
                (decision.payload_bytes, stored_payload),
                (2, Some(&b"{}".to_vec()))
            );
            continue;
        }
        assert_eq!(decision.payload_bytes, sizes[id], "{id}");
        let content = DecisionContent {
            decision_kind: stored[id].decision_kind.clone(),
            stored_payload: serde_json::to_vec(&stored[id].payload).unwrap(),
        };
        assert_eq!(decision.content.as_ref(), Some(&content), "{id}");
    }
}

/// A decision reads as erased, by its id, in the full slice and in a chunk, at a commit at which it was live, where its
/// row is retired by now and holds the operator's marker to the byte; the chunk holds no content of it. It rejects each of
/// the two facts alone, a comparison of the payload's length alone, and one of the decoded texts.
#[test]
fn a_decision_is_erased_where_its_row_is_retired_and_holds_the_marker() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let rows = [
        ("erased", "a text", true),
        ("live-marker", "[redacted:operator]", false),
        ("live-rewritten", "a text", false),
        ("retired", "a text", false),
        ("retired-as-long", "[redacted:operatox]", false),
        ("retired-reordered", "a text", false),
    ];
    let written = store.commit(intent("rows"), |envelope| {
        envelope.insert_domain(domain(MEMORY))?;
        for (id, summary, _) in rows {
            let mut spec = decision(id, MEMORY, "preference");
            spec.payload.summary = summary.to_string();
            spec.payload.rationale = String::new();
            envelope.insert_decision(spec)?;
            envelope.record_admission(explicit(id))?;
        }
        Ok(String::new())
    });
    let noted = written.unwrap().commit_seq;
    let ended = store.commit(intent("end"), |envelope| {
        for id in ["erased", "live-rewritten"] {
            let object_id = id.to_string();
            let target = kernel::RemediationTarget::DecisionPayload { object_id };
            envelope.remediate_text(target, "operator", 1)?;
        }
        for id in ["erased", "retired", "retired-as-long", "retired-reordered"] {
            envelope.retire_decision(id)?;
        }
        Ok(String::new())
    });
    ended.unwrap();
    // The marker's two members in the other order: as long, and the same texts once decoded.
    let reordered = br#"{"rationale":"","summary":"[redacted:operator]"}"#;
    let written = Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE decisions SET decision_payload=?1 WHERE object_id='retired-reordered'",
            [reordered.as_slice()],
        );
    assert_eq!(written.unwrap(), 1);
    let expected: HashMap<String, bool> =
        rows.map(|(id, _, erased)| (id.to_string(), erased)).into();
    let ids: Vec<String> = expected.keys().cloned().collect();
    let by_id = store.decisions_for_objects_as_of(&ids, noted).unwrap();
    let by_id: HashMap<_, _> = (by_id.into_iter())
        .map(|row| (row.object_id, row.erased))
        .collect();
    assert_eq!(by_id, expected);
    let slice = store.slice_as_of(noted).unwrap().decisions.into_iter();
    let in_slice: HashMap<_, _> = slice.map(|row| (row.object_id, row.erased)).collect();
    assert_eq!(in_slice, expected);
    let surface = Surface::ExplicitSearch;
    let chunk = store
        .visible_chunk_as_of_in_scope(surface, noted, None, 64, u64::MAX, None, None, None)
        .unwrap();
    let in_chunk: HashMap<_, _> = (chunk.rows.into_iter())
        .filter_map(|entry| Some((entry.row.object.object_id, entry.decision?)))
        .inspect(|(id, decision)| assert_eq!(decision.content.is_none(), decision.erased, "{id}"))
        .map(|(id, decision)| (id, decision.erased))
        .collect();
    assert_eq!(in_chunk, expected);
}

/// A decision object's chunk row carries its decision while the decision row is live at the snapshot: created
/// at or before it and invalidated after it. At any other snapshot the row carries none, which a caller that
/// serves the object reads as a missing canonical row.
#[test]
fn a_chunk_carries_a_decision_only_while_its_row_is_live_at_the_snapshot() {
    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 2, 0, 0);
    let seeded = store.tip().unwrap();
    for name in ["later-one", "later-two"] {
        store
            .commit(intent(name), |envelope| {
                envelope.insert_domain(domain(name))?;
                Ok(String::new())
            })
            .unwrap();
    }
    drop(store);
    // The registry rows keep their commits; only the decision rows move, as a damaged store could hold them.
    Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute_batch(&format!(
            "UPDATE decisions SET created_commit_seq={} WHERE object_id='memory-0';
             UPDATE decisions SET invalidated_commit_seq={} WHERE object_id='memory-1';",
            seeded + 1,
            seeded + 2
        ))
        .unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let carried = |requested: i64, object_id: &str| {
        let chunk = store
            .visible_chunk_as_of_in_scope(
                Surface::ExplicitSearch,
                requested,
                None,
                usize::MAX,
                u64::MAX,
                None,
                None,
                None,
            )
            .unwrap();
        let row = chunk
            .rows
            .iter()
            .find(|entry| entry.row.object.object_id == object_id)
            .unwrap_or_else(|| panic!("{object_id} is visible at {requested}"));
        row.decision
            .as_ref()
            .map(|decision| decision.content.is_some())
    };
    assert_eq!(
        carried(seeded, "memory-0"),
        None,
        "created after the snapshot"
    );
    assert_eq!(
        carried(seeded + 1, "memory-0"),
        Some(true),
        "created at the snapshot"
    );
    assert_eq!(
        carried(seeded + 1, "memory-1"),
        Some(true),
        "invalidated after the snapshot"
    );
    assert_eq!(
        carried(seeded + 2, "memory-1"),
        None,
        "invalidated at the snapshot"
    );
}

/// A budget ends the chunk at the first commit boundary where the rows' text passes it. The payloads the chunk
/// holds stay within the budget, and every decision keeps its payload size.
#[test]
fn a_payload_budget_ends_the_chunk_at_a_commit_boundary_and_bounds_the_payloads_it_holds() {
    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 40, 300, 4);
    let tip = store.tip().unwrap();
    let read = |after: Option<ServingPosition<'_>>, budget: u64| {
        store
            .visible_chunk_as_of_in_scope(
                Surface::ExplicitSearch,
                tip,
                after,
                usize::MAX,
                budget,
                None,
                None,
                None,
            )
            .unwrap()
    };
    let all = read(None, u64::MAX);
    let total = text_bytes(&all.rows);
    let commit_of = |entry: &ChunkRow| entry.row.object.created_commit_seq;
    for budget in [0, 1, total / 7, total / 2] {
        let chunk = read(None, budget);
        assert!(!chunk.exhausted, "budget {budget}");
        assert_eq!(
            visible_rows(&chunk.rows),
            visible_rows(&all.rows[..chunk.rows.len()]),
            "budget {budget}"
        );
        let last_commit = commit_of(chunk.rows.last().unwrap());
        assert!(
            text_bytes(&all.rows[..chunk.rows.len()]) > budget,
            "budget {budget}"
        );
        let before_last_commit: Vec<ChunkRow> = chunk
            .rows
            .iter()
            .filter(|entry| commit_of(entry) != last_commit)
            .cloned()
            .collect();
        assert!(
            text_bytes(&all.rows[..before_last_commit.len()]) <= budget,
            "budget {budget}: the chunk read past the commit that passed the budget"
        );
        assert!(
            commit_of(&all.rows[chunk.rows.len()]) < last_commit,
            "budget {budget}: the chunk split a commit"
        );
        let held: u64 = chunk
            .rows
            .iter()
            .filter_map(|entry| entry.decision.as_ref())
            .filter(|decision| decision.content.is_some())
            .map(|decision| decision.payload_bytes)
            .sum();
        assert!(held <= budget, "budget {budget}: held {held}");
        for (entry, full) in chunk.rows.iter().zip(&all.rows) {
            let (decision, stored) = (entry.decision.as_ref(), full.decision.as_ref());
            assert_eq!(
                decision.map(|decision| decision.payload_bytes),
                stored.map(|decision| decision.payload_bytes)
            );
            if let Some(content) = decision.and_then(|decision| decision.content.as_ref()) {
                assert_eq!(
                    Some(content),
                    stored.and_then(|decision| decision.content.as_ref())
                );
            }
        }
        let rest = read(
            chunk.rows.last().map(|entry| position(&entry.row)),
            u64::MAX,
        );
        assert!(rest.exhausted);
        assert_eq!(
            visible_rows(&rest.rows),
            visible_rows(&all.rows[chunk.rows.len()..]),
            "budget {budget}"
        );
    }
    // A budget only the oldest commit passes leaves no commit boundary to stop at.
    for budget in [total - 1, total] {
        let chunk = read(None, budget);
        assert!(chunk.exhausted, "budget {budget}");
        assert_eq!(
            visible_rows(&chunk.rows),
            visible_rows(&all.rows),
            "budget {budget}"
        );
    }
    assert_eq!(read(None, total).rows, all.rows);
}

/// A chunk after a position inside a commit spends its budget on the rows it returns: with a budget of exactly
/// their text bytes it holds every one of their payloads, as the unbounded read does.
#[test]
fn a_chunk_after_a_position_spends_its_payload_budget_on_the_rows_it_returns() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    // An older commit holds `a`; a newer one holds `b-1` and `b-2`, which the statement reads in that commit ahead of
    // `a`. The payload of `b-1` fits the budget below beside the payload of `b-2`, but passes the row text of `b-2`
    // and `a` beside their payloads, so a chunk that spent its budget on the position's own payload would leave the
    // payload of `a` unheld.
    for (key, objects) in [("older", &["a"][..]), ("newer", &["b-1", "b-2"][..])] {
        store
            .commit(intent(key), |envelope| {
                if key == "older" {
                    envelope.insert_domain(domain(MEMORY))?;
                }
                for object in objects {
                    let mut spec = decision(object, MEMORY, "preference");
                    if *object == "b-1" {
                        spec.payload.summary = "s".repeat(60);
                    }
                    envelope.insert_decision(spec)?;
                    envelope.record_admission(explicit(object))?;
                }
                Ok(String::new())
            })
            .unwrap();
    }
    let tip = store.tip().unwrap();
    let read = |after: Option<ServingPosition<'_>>, budget: u64| {
        store
            .visible_chunk_as_of_in_scope(
                Surface::ExplicitSearch,
                tip,
                after,
                usize::MAX,
                budget,
                None,
                None,
                None,
            )
            .unwrap()
    };
    let all = read(None, u64::MAX).rows;
    let ids: Vec<&str> = all
        .iter()
        .map(|entry| entry.row.object.object_id.as_str())
        .collect();
    assert_eq!(ids, ["b-1", "b-2", "a"]);
    let rest = &all[1..];
    let budget = text_bytes(rest);
    let payload = |entry: &ChunkRow| entry.decision.as_ref().unwrap().payload_bytes;
    let slack = budget - payload(&all[1]) - payload(&all[2]);
    assert!(payload(&all[0]) > slack && payload(&all[0]) + payload(&all[1]) <= budget);
    let chunk = read(Some(position(&all[0].row)), budget);
    assert!(chunk.exhausted);
    assert_eq!(chunk.rows, rest);
}

/// The page statement returns a payload with its row up to 64 KiB. A chunk carries a larger decision by its
/// size alone under any budget, and holds the decisions at or under the limit against the budget, which counts a
/// held decision's kind with its payload.
#[test]
fn a_chunk_holds_a_payload_up_to_the_inline_size() {
    const INLINE_BYTES: u64 = 64 * 1024;
    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 0, 0, 0);
    // The larger payload has the greater object id, so the chunk reads it first.
    let sized = [("sized-a", INLINE_BYTES), ("sized-b", INLINE_BYTES + 1)];
    store
        .commit(intent("sized"), |envelope| {
            for (object, bytes) in sized {
                let mut spec = decision(object, MEMORY, "preference");
                spec.payload.rationale = "r".to_string();
                let framing = serde_json::to_vec(&DecisionPayload {
                    summary: String::new(),
                    rationale: spec.payload.rationale.clone(),
                })
                .unwrap()
                .len();
                spec.payload.summary = "s".repeat(bytes as usize - framing);
                envelope.insert_decision(spec)?;
                envelope.record_admission(explicit(object))?;
            }
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    for budget in [u64::MAX, INLINE_BYTES + "preference".len() as u64] {
        let chunk = store
            .visible_chunk_as_of_in_scope(
                Surface::ExplicitSearch,
                tip,
                None,
                usize::MAX,
                budget,
                None,
                None,
                None,
            )
            .unwrap();
        let held: Vec<(u64, bool)> = sized
            .iter()
            .map(|(object, _)| {
                let entry = chunk
                    .rows
                    .iter()
                    .find(|entry| entry.row.object.object_id == *object)
                    .unwrap_or_else(|| panic!("{object} is visible"));
                let decision = entry.decision.as_ref().expect(object);
                (decision.payload_bytes, decision.content.is_some())
            })
            .collect();
        assert_eq!(
            held,
            [(INLINE_BYTES, true), (INLINE_BYTES + 1, false)],
            "budget {budget}"
        );
    }
}

/// The batch read returns the time of each commit the log holds, equal to the single read's, and
/// no entry for a sequence the log does not hold or for an empty request.
#[test]
fn a_batch_of_commits_reports_the_time_each_was_recorded() {
    let directory = tempfile::tempdir().unwrap();
    let store = store_with(directory.path(), 2, 0, 0);
    // A commit written some milliseconds after the others has a time of its own.
    std::thread::sleep(std::time::Duration::from_millis(5));
    store
        .commit(intent("later"), |envelope| {
            envelope.insert_decision(decision("memory-later", MEMORY, "preference"))?;
            envelope.record_admission(explicit("memory-later"))?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    assert!(tip >= 2);
    assert_ne!(
        store.commit_recorded_at(1).unwrap(),
        store.commit_recorded_at(tip).unwrap()
    );
    let mut asked: Vec<i64> = (1..=tip).collect();
    asked.extend([tip, 0, tip + 1, -4]);
    let times = store.commits_recorded_at(&asked).unwrap();
    assert_eq!(times.len() as i64, tip);
    for commit_seq in 1..=tip {
        assert_eq!(
            times.get(&commit_seq).copied(),
            store.commit_recorded_at(commit_seq).unwrap(),
            "commit {commit_seq}"
        );
    }
    assert!(store.commits_recorded_at(&[]).unwrap().is_empty());
    assert!(store.commits_recorded_at(&[tip + 1]).unwrap().is_empty());
    // The budgeted read answers the same times under a budget with room.
    let budget = kernel::applicability::EvalBudget::unbounded();
    assert_eq!(
        store
            .commits_recorded_at_within_budget(&asked, &budget)
            .unwrap(),
        times
    );
}

#[cfg(unix)]
#[path = "support/wal_recovery_lock.rs"]
mod wal_recovery_lock;
#[cfg(unix)]
use wal_recovery_lock::WalRecoveryLock;

/// R4: a live read on the limited reader is not refused at a transient SQLite lock. The limited reader's busy
/// timeout is zero, so its snapshot's first statement, the one that takes the read lock, is tried again under the
/// read's budget: behind a WAL recovery lock a chunk read, a read by ids, the lookup's snapshot, the budgeted
/// outbox lag, the snapshot's tip, a scope's terms, and the decisions' payload sizes and the decisions each answer
/// what they answer alone once the lock goes; each,
/// with its budget raised while the lock stands, answers `Deadline`; and a lock that outlasts the reader's own busy
/// timeout of five seconds answers `Busy`, as a plain read's busy wait does. A limited read that ran its first
/// statement once answered `Busy` at the lock's first instant, and a tip read on the plain reader answers its
/// raised budget when the busy timeout ends.
#[cfg(unix)]
#[test]
fn a_limited_reads_first_statement_waits_out_a_wal_recovery_lock_under_its_budget() {
    use kernel::applicability::EvalBudget;
    use std::time::{Duration, Instant};

    const ROWS: usize = 300;
    const HELD: Duration = Duration::from_millis(300);
    // The busy timeout the store opens each pooled reader with.
    const READER_BUSY_TIMEOUT: Duration = Duration::from_secs(5);

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let store = store_with(root, ROWS, 0, 0);
    store
        .commit(intent("projector"), |envelope| {
            envelope.register_outbox_consumer("projector", 1)?;
            envelope.insert_scope(kernel::ScopeSpec {
                scope_id: "scope".to_string(),
                object_id: "scope-object".to_string(),
                domain_id: MEMORY.to_string(),
                source_kind: "fixture".to_string(),
                source_id: "scope".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
                terms: vec![kernel::ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "exact".to_string(),
                    exact_value: Some("eidnara".to_string()),
                    ..Default::default()
                }],
            })?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    let named: Vec<String> = (0..ROWS).map(|n| format!("memory-{n}")).collect();
    let surface = Surface::ExplicitSearch;
    let states = |preview: &mut kernel::Preview<'_>| {
        named
            .iter()
            .map(|id| Ok(format!("{:?}", preview.object_state(id)?)))
            .collect::<Result<Vec<String>, KernelError>>()
    };
    let object_ids = |rows: Vec<VisibleRow>| -> Vec<String> {
        rows.into_iter().map(|row| row.object.object_id).collect()
    };
    let chunk = |budget: &EvalBudget| {
        store
            .visible_chunk_as_of_in_scope_within_budget(
                surface,
                tip,
                None,
                ROWS,
                u64::MAX,
                None,
                None,
                None,
                budget,
            )
            .map(|chunk| object_ids(visible_rows(&chunk.rows)))
    };
    let by_ids = |budget: &EvalBudget| {
        store
            .visible_as_of_in_scope_within_budget(surface, tip, Some(&named), None, None, budget)
            .map(|visible| object_ids(visible.rows))
    };
    let lookup = |budget: &EvalBudget| {
        store
            .preview_within_budget(budget, states)
            .map(|(_, states)| states)
    };
    let lag = |budget: &EvalBudget| {
        store
            .outbox_lag_excluding_within_budget(1, &[], budget)
            .map(|lag| vec![format!("{lag:?}")])
    };
    let newest = |budget: &EvalBudget| {
        store
            .snapshot_tip_within_budget(budget)
            .map(|tip| vec![tip.to_string()])
    };
    let scope_terms = |budget: &EvalBudget| {
        store
            .scope_terms_within_budget("scope", budget)
            .map(|terms| vec![format!("{terms:?}")])
    };
    let sizes = |budget: &EvalBudget| {
        store
            .decision_payload_sizes_as_of_limited(&named, tip, budget)
            .map(|sizes| vec![format!("{sizes:?}")])
    };
    let decisions = |budget: &EvalBudget| {
        store
            .decisions_for_objects_as_of_limited(&named, tip, budget)
            .map(|rows| vec![format!("{rows:?}")])
    };
    let plain_chunk = store
        .visible_chunk_as_of_in_scope(surface, tip, None, ROWS, u64::MAX, None, None, None)
        .unwrap();
    let plain_by_ids = store
        .visible_as_of_in_scope(surface, tip, Some(&named), None)
        .unwrap();
    let plain_lookup = store
        .preview(Instant::now() + Duration::from_secs(60), states)
        .unwrap()
        .1;
    let plain_lag = store.outbox_lag_excluding(1, &[]).unwrap();
    assert_eq!(plain_lag.consumer_count, 1);
    let plain_scope_terms = Some(store.scope_terms("scope").unwrap());
    let plain_sizes = store.decision_payload_sizes_as_of(&named, tip).unwrap();
    let plain_decisions = store.decisions_for_objects_as_of(&named, tip).unwrap();
    assert_eq!((plain_sizes.len(), plain_decisions.len()), (ROWS, ROWS));
    type Read<'a> = &'a dyn Fn(&EvalBudget) -> Result<Vec<String>, KernelError>;
    let reads: [(&str, Read<'_>, Vec<String>); 8] = [
        ("chunk", &chunk, object_ids(visible_rows(&plain_chunk.rows))),
        ("by ids", &by_ids, object_ids(plain_by_ids.rows)),
        ("lookup", &lookup, plain_lookup),
        ("lag", &lag, vec![format!("{plain_lag:?}")]),
        ("tip", &newest, vec![tip.to_string()]),
        (
            "scope terms",
            &scope_terms,
            vec![format!("{plain_scope_terms:?}")],
        ),
        ("sizes", &sizes, vec![format!("{plain_sizes:?}")]),
        (
            "decisions",
            &decisions,
            vec![format!("{plain_decisions:?}")],
        ),
    ];
    for (name, _, alone) in &reads[..3] {
        assert_eq!(alone.len(), ROWS, "{name}");
    }

    for (name, read, alone) in &reads {
        let lock = WalRecoveryLock::hold(root);
        // The lock is a busy lock to SQLite: a connection with no busy wait is refused its first read.
        let outside = Connection::open(root.join("kernel.sqlite")).unwrap();
        outside.busy_timeout(Duration::ZERO).unwrap();
        let refused = outside
            .query_row("SELECT COUNT(*) FROM commit_log", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap_err();
        assert_eq!(
            refused.sqlite_error_code(),
            Some(rusqlite::ffi::ErrorCode::DatabaseBusy),
            "{name}: {refused}"
        );
        drop(outside);
        let started = Instant::now();
        let answer = std::thread::scope(|scope| {
            scope.spawn(move || {
                std::thread::sleep(HELD);
                lock.release();
            });
            read(&EvalBudget::unbounded())
        });
        let waited = started.elapsed();
        assert_eq!(answer.as_ref(), Ok(alone), "{name}");
        assert!(waited >= HELD, "{name}: answered after {waited:?}");
    }

    // A budget raised while the lock stands ends each read's wait with the deadline's word, well inside the busy
    // timeout.
    let lock = WalRecoveryLock::hold(root);
    for (name, read, _) in &reads {
        let budget = EvalBudget::unbounded();
        let raised = budget.clone();
        let started = Instant::now();
        let stopped = std::thread::scope(|scope| {
            scope.spawn(move || {
                std::thread::sleep(HELD);
                raised.cancel();
            });
            read(&budget)
        });
        let waited = started.elapsed();
        assert_eq!(stopped, Err(KernelError::Deadline), "{name}");
        assert!(
            store.readers_are_free_for_test(),
            "{name}: a stopped read gives its reader back"
        );
        assert!(
            waited >= HELD && waited < READER_BUSY_TIMEOUT / 2,
            "{name}: stopped after {waited:?}"
        );
    }

    // The lock still stands: a live read waits the reader's own busy timeout and no longer. Its budget's deadline
    // lies behind that timeout, so a read that tried on past it would answer `Deadline`.
    let started = Instant::now();
    let live = EvalBudget::new(Some(started + READER_BUSY_TIMEOUT * 2), Default::default());
    let refused = by_ids(&live);
    let waited = started.elapsed();
    assert_eq!(refused, Err(KernelError::Busy));
    assert!(
        waited >= READER_BUSY_TIMEOUT && waited < READER_BUSY_TIMEOUT * 2,
        "refused after {waited:?}"
    );

    // Both pooled readers serve again, and the index was recovered.
    lock.release();
    assert!(store.readers_are_free_for_test(), "both readers are free");
    for (name, read, alone) in &reads {
        for reader in 0..2 {
            assert_eq!(
                read(&EvalBudget::unbounded()).as_ref(),
                Ok(alone),
                "{name}, reader {reader}"
            );
        }
    }
}
