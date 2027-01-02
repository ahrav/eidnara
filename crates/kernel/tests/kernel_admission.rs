#![cfg(feature = "test-support")]

use kernel::{
    AdmissionDomainSpec, AdmissionEvent, AdmissionRequest, ArtifactIngestRequest, CommitIntent,
    DecisionPayload, DecisionSpec, DomainSpec, EventKind, KernelError, KernelStore, Maturity,
    ProjectScope, ProviderEgress, RepositoryProvenance, STAGING_RETENTION_MS, ScopeSpec,
    ScopeTermSpec, Sensitivity, SourceClass, StagingCandidateSpec, StagingTerminalState, Surface,
    TaintClass,
};
use rusqlite::{Connection, OpenFlags, params};
use sha2::{Digest, Sha256};

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "kernel-admission-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn stage(store: &KernelStore, candidate_id: &str) {
    stage_in_run(
        store,
        &format!("run-{candidate_id}"),
        candidate_id,
        &format!("source-{candidate_id}"),
    );
}

fn stage_in_run(store: &KernelStore, run_id: &str, candidate_id: &str, source_id: &str) {
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap();
    store
        .stage_candidate(StagingCandidateSpec {
            extraction_run_id: run_id.to_string(),
            candidate_id: candidate_id.to_string(),
            extractor: "fixture".to_string(),
            source_kind: "repo".to_string(),
            source_id: source_id.to_string(),
            source_revision: 1,
            candidate_kind: "domain".to_string(),
            payload: format!("name-{candidate_id}"),
            provenance: Some(RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: "abc123".to_string(),
            }),
            recorded_at: now,
            lease_expires_at: now + 60_000,
        })
        .unwrap();
}

fn request(candidate_id: &str) -> AdmissionRequest {
    AdmissionRequest {
        candidate_id: Some(candidate_id.to_string()),
        subject_object_id: None,
        source_class: Some(SourceClass::TrustedLocalCode),
        taint_class: Some(TaintClass::CurrentCode),
        event: AdmissionEvent {
            kind: EventKind::CodeObserved,
            trigger_object_id: Some(format!("observation-{candidate_id}")),
            approval_object_id: None,
            evidence_id: None,
            reason: "host observed current code".to_string(),
        },
    }
}

fn subject_request(object_id: &str, kind: EventKind) -> AdmissionRequest {
    AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object_id.to_string()),
        source_class: Some(SourceClass::TrustedLocalCode),
        taint_class: Some(TaintClass::CurrentCode),
        event: AdmissionEvent {
            kind,
            trigger_object_id: None,
            approval_object_id: None,
            evidence_id: None,
            reason: format!("{kind:?}"),
        },
    }
}

/// Ingests evidence `key` into `domain_id` at `sensitivity`. Replaying the same
/// request with a stricter class tightens the evidence in place.
fn ingest_evidence(store: &KernelStore, key: &str, domain_id: &str, sensitivity: Sensitivity) {
    let request = evidence_request(key, domain_id, sensitivity);
    store.ingest_artifact(request).unwrap();
}

fn evidence_request(key: &str, domain_id: &str, sensitivity: Sensitivity) -> ArtifactIngestRequest {
    let payload = format!("evidence {key}").into_bytes();
    let mut intent = intent(&format!("evidence-{key}"));
    intent.request_digest = format!("{:x}", Sha256::digest(&payload));
    ArtifactIngestRequest {
        intent,
        payload,
        evidence_id: format!("{key}-evidence"),
        object_id: format!("{key}-evidence-object"),
        object_kind: "evidence".to_string(),
        domain_id: domain_id.to_string(),
        source_kind: "fixture".to_string(),
        source_id: key.to_string(),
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
    }
}

/// Ingests `payload` as `holder`'s, declared at `sensitivity`.
fn ingest_evidence_of(
    store: &KernelStore,
    key: &str,
    payload: &str,
    holder: &ProjectScope,
    sensitivity: Sensitivity,
) {
    let mut intent = intent(&format!("{}:artifact_ingest:{key}", holder.digest()));
    intent.request_digest = format!("{:x}", Sha256::digest(payload));
    let request = ArtifactIngestRequest {
        payload: payload.as_bytes().to_vec(),
        intent,
        ..evidence_request(key, "domain", sensitivity)
    };
    store.ingest_artifact_held_by(request, holder).unwrap();
}

fn admit_as(store: &KernelStore, key: &str, request: AdmissionRequest) {
    let admitted = store.commit(intent(key), |envelope| {
        envelope.record_admission(request)?;
        Ok(String::new())
    });
    admitted.unwrap();
}

fn seed_record_domain(store: &KernelStore) {
    store
        .commit(intent("domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain".to_string(),
                object_id: "domain-object".to_string(),
                name: "domain".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
}

fn project_term(project: &ProjectScope) -> ScopeTermSpec {
    ScopeTermSpec {
        dimension: "project".to_string(),
        operator: "exact".to_string(),
        exact_value: Some(project.digest().to_string()),
        ..ScopeTermSpec::default()
    }
}

/// The decision `id` in the scope of the record `of`, as the revision `revision` of that record's source.
fn decision_of(id: &str, of: &str, revision: i64, evidence_id: Option<String>) -> DecisionSpec {
    DecisionSpec {
        decision_id: format!("decision-{id}"),
        object_id: id.to_string(),
        domain_id: "domain".to_string(),
        proposition_id: None,
        scope_id: Some(format!("scope-{of}")),
        anchor_id: None,
        evidence_id,
        decision_kind: "memory".to_string(),
        payload: DecisionPayload {
            summary: format!("made-up record {id}"),
            rationale: String::new(),
        },
        source_kind: "repo".to_string(),
        source_id: format!("source-{of}"),
        source_revision: revision,
        sensitivity: Sensitivity::Normal,
    }
}

/// The decision `id` in a scope of `term`, which cites `evidence_id`, and the observation `observation-{id}` of its source.
fn insert_record(
    envelope: &mut kernel::Envelope<'_>,
    id: &str,
    term: ScopeTermSpec,
    evidence_id: Option<String>,
) -> Result<(), KernelError> {
    envelope.insert_scope(ScopeSpec {
        scope_id: format!("scope-{id}"),
        object_id: format!("scope-object-{id}"),
        domain_id: "domain".to_string(),
        source_kind: "fixture".to_string(),
        source_id: format!("scope-{id}"),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
        terms: vec![term],
    })?;
    envelope.insert_decision(decision_of(id, id, 1, evidence_id))?;
    envelope.insert_admission_observation_for_test(
        &format!("observation-{id}"),
        "code_present",
        "domain",
        "repo",
        &format!("source-{id}"),
        1,
    )
}

fn served_ids(store: &KernelStore) -> std::collections::BTreeSet<String> {
    served_ids_at(store, store.tip().unwrap())
}

fn served_ids_at(store: &KernelStore, tip: i64) -> std::collections::BTreeSet<String> {
    store
        .visible_as_of(Surface::ExplicitSearch, tip)
        .unwrap()
        .rows
        .iter()
        .map(|row| row.object.object_id.clone())
        .collect()
}

fn inspect(root: &std::path::Path, sql: &str) -> i64 {
    Connection::open_with_flags(root.join("kernel.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap()
        .query_row(sql, [], |row| row.get(0))
        .unwrap()
}

fn inspect_text(root: &std::path::Path, sql: &str) -> String {
    Connection::open_with_flags(root.join("kernel.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap()
        .query_row(sql, [], |row| row.get(0))
        .unwrap()
}

fn seed_approval(root: &std::path::Path) {
    let store = KernelStore::open(root).unwrap();
    store
        .commit(intent("approval-domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "approval-domain".to_string(),
                object_id: "approval-domain-object".to_string(),
                name: "approval domain".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "approval-domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    drop(store);
    let connection = Connection::open(root.join("kernel.sqlite")).unwrap();
    connection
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

/// Seeds the approval object `id`, whose own admission cites the approval `behind`.
fn seed_approval_behind(root: &std::path::Path, id: &str, behind: &str) {
    let connection = Connection::open(root.join("kernel.sqlite")).unwrap();
    connection
        .execute_batch(&format!(
            "PRAGMA foreign_keys=ON;
             INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (
                 '{id}','decision','approval-domain','fixture','{id}',1,1,'normal'
             );
             INSERT INTO decisions(
                 decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                 sensitivity_class
             ) VALUES ('{id}-decision','{id}','adr_accepted',X'7b7d',1,'normal');
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                 outcome,sensitivity_class,policy_revision,reason,approval_object_id,
                 elevated_support,commit_seq,decided_at
             ) VALUES (
                 '{id}-admission','{id}','fixture','{id}',1,'explicit_user',
                 'user_explicit','approve','approved','approved','active','automatic','admit',
                 'normal',1,'fixture','{behind}',1,1,1
             );"
        ))
        .unwrap();
}

#[test]
fn candidate_admission_is_atomic_and_receipt_replay_is_effect_free() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "candidate");

    let first = store
        .commit(intent("admit"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-candidate",
                "code_present",
                "domain",
                "repo",
                "source-candidate",
                1,
            )?;
            let decision = envelope.admit_domain_candidate(
                request("candidate"),
                AdmissionDomainSpec {
                    domain_id: "domain".to_string(),
                    object_id: "object".to_string(),
                    name: "name-candidate".to_string(),
                },
            )?;
            Ok(decision.admission_decision_id)
        })
        .unwrap();
    let replay = store
        .commit(intent("admit"), |_| panic!("replay must not execute"))
        .unwrap();

    assert_eq!(replay.commit_seq, first.commit_seq);
    assert!(replay.replayed);
    assert_eq!(inspect(directory.path(), "SELECT COUNT(*) FROM domains"), 1);
    assert_eq!(
        inspect(directory.path(), "SELECT COUNT(*) FROM admission_decisions"),
        1
    );
    assert_eq!(
        inspect(directory.path(), "SELECT COUNT(*) FROM change_event"),
        2
    );
    assert_eq!(inspect(directory.path(), "SELECT COUNT(*) FROM outbox"), 2);
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT json_extract(payload,'$.audit.outcome')
             FROM outbox WHERE object_kind='admission_decision'"
        ),
        "admit"
    );
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT json_extract(payload,'$.audit.visibility')
             FROM outbox WHERE object_kind='admission_decision'"
        ),
        "automatic"
    );
}

#[test]
fn missing_classification_rolls_back_commit_and_all_effects() {
    for missing_source in [true, false] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        stage(&store, "unclassified");
        let mut request = request("unclassified");
        if missing_source {
            request.source_class = None;
        } else {
            request.taint_class = None;
        }

        let error = store
            .commit(intent("missing-class"), |envelope| {
                envelope.record_admission(request)?;
                Ok(String::new())
            })
            .unwrap_err();
        assert_eq!(error, KernelError::AdmissionPolicy);
        for table in [
            "commit_log",
            "domains",
            "object_registry",
            "admission_decisions",
            "change_event",
            "outbox",
            "operation_receipts",
        ] {
            assert_eq!(
                inspect(directory.path(), &format!("SELECT COUNT(*) FROM {table}")),
                0,
                "{table} missing_source={missing_source}"
            );
        }
    }
}

#[test]
fn duplicate_rejection_appends_and_keeps_the_first_audit_row() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "rejected");
    let rejected = AdmissionRequest {
        candidate_id: Some("rejected".to_string()),
        subject_object_id: None,
        source_class: Some(SourceClass::UntrustedRepoText),
        taint_class: Some(TaintClass::RepoUntrustedText),
        event: AdmissionEvent {
            kind: EventKind::ExplicitReject,
            trigger_object_id: None,
            approval_object_id: None,
            evidence_id: None,
            reason: "explicit rejection".to_string(),
        },
    };
    store
        .commit(intent("reject-1"), |envelope| {
            envelope.record_admission(rejected.clone())?;
            Ok(String::new())
        })
        .unwrap();
    let original = inspect_text(
        directory.path(),
        "SELECT json_array(
             admission_decision_id,candidate_id,subject_object_id,source_kind,source_id,
             source_revision,source_class,taint_class,maturity,disposition,visibility,
             policy_revision,reason,evidence_id,approval_object_id,commit_seq,decided_at
         ) FROM admission_decisions",
    );
    store
        .commit(intent("reject-2"), |envelope| {
            envelope.record_admission(rejected)?;
            Ok(String::new())
        })
        .unwrap();
    // The second rejection is a distinct attempt and gets its own row, but the
    // first row is immutable.
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT json_array(
                 admission_decision_id,candidate_id,subject_object_id,source_kind,source_id,
                 source_revision,source_class,taint_class,maturity,disposition,visibility,
                 policy_revision,reason,evidence_id,approval_object_id,commit_seq,decided_at
             ) FROM admission_decisions
             ORDER BY commit_seq,admission_decision_id LIMIT 1"
        ),
        original
    );

    assert_eq!(
        inspect(directory.path(), "SELECT COUNT(*) FROM admission_decisions"),
        2
    );
    assert_eq!(
        inspect(directory.path(), "SELECT COUNT(*) FROM change_event"),
        2
    );
    assert_eq!(inspect(directory.path(), "SELECT COUNT(*) FROM outbox"), 2);
    // Both rows describe the same rejected state.
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE disposition='rejected' AND outcome='reject'"
        ),
        2
    );
}

#[test]
fn replacement_preserves_predecessor_history_and_leaves_successor_unadmitted() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "original");
    store
        .commit(intent("original"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-original",
                "code_present",
                "domain-original",
                "repo",
                "source-original",
                1,
            )?;
            envelope.admit_domain_candidate(
                request("original"),
                AdmissionDomainSpec {
                    domain_id: "domain-original".to_string(),
                    object_id: "object-original".to_string(),
                    name: "name-original".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("replace"), |envelope| {
            envelope.supersede_domain(
                subject_request("object-original", EventKind::Replace),
                AdmissionDomainSpec {
                    domain_id: "domain-successor".to_string(),
                    object_id: "object-successor".to_string(),
                    name: "successor".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap();

    let live = store.known_as_of(2).unwrap();
    assert_eq!(
        live.objects
            .iter()
            .filter(|object| object.object_kind == "domain")
            .map(|object| object.object_id.as_str())
            .collect::<Vec<_>>(),
        vec!["object-successor"]
    );
    let history = store.object_history_as_of(2).unwrap();
    assert_eq!(
        history
            .objects
            .iter()
            .filter(|object| object.object_kind == "domain")
            .count(),
        2
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE subject_object_id='object-successor'"
        ),
        0
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE subject_object_id='object-original'"
        ),
        2
    );
}

#[test]
fn approval_revocation_fans_out_support_demotion_without_rewriting_history() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    for candidate in ["dependent-a", "dependent-b"] {
        stage(&store, candidate);
        let mut approved = request(candidate);
        approved.source_class = Some(SourceClass::ModelInference);
        approved.taint_class = Some(TaintClass::AssistantInference);
        approved.event.kind = EventKind::Verify;
        approved.event.approval_object_id = Some("approval".to_string());
        store
            .commit(intent(candidate), |envelope| {
                envelope.admit_domain_candidate(
                    approved,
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
    let mut laundered = subject_request("object-dependent-a", EventKind::Other);
    laundered.source_class = Some(SourceClass::TrustedLocalCode);
    laundered.taint_class = Some(TaintClass::CurrentCode);
    assert_eq!(
        store
            .commit(intent("launder"), |envelope| {
                envelope.record_admission(laundered)?;
                Ok(String::new())
            })
            .unwrap_err(),
        KernelError::AdmissionPolicy
    );
    store
        .commit(intent("neutral-before-revoke"), |envelope| {
            let mut neutral = subject_request("object-dependent-a", EventKind::Other);
            neutral.source_class = Some(SourceClass::ModelInference);
            neutral.taint_class = Some(TaintClass::AssistantInference);
            envelope.record_admission(neutral)?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE subject_object_id='object-dependent-a'
               AND commit_seq=4 AND approval_object_id='approval'"
        ),
        1
    );

    let receipt = store
        .commit(intent("revoke"), |envelope| {
            let decisions = envelope.revoke_approval("approval", "authority revoked")?;
            assert_eq!(decisions.len(), 2);
            assert!(
                decisions
                    .iter()
                    .all(|decision| decision.historical_maturity.as_str() == "verified")
            );
            assert!(
                decisions
                    .iter()
                    .all(|decision| decision.effective_maturity.as_str() == "candidate")
            );
            assert!(
                decisions
                    .iter()
                    .all(|decision| decision.outcome.as_str() == "demote_support")
            );
            Ok(String::new())
        })
        .unwrap();

    assert_eq!(receipt.commit_seq, 5);
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE commit_seq=5 AND maturity='verified' AND visibility='explicit_labeled'"
        ),
        2
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry
             WHERE object_id='approval' AND invalidated_commit_seq=5"
        ),
        1
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM change_event WHERE commit_seq=5"
        ),
        3
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM change_event
             WHERE commit_seq=5 AND change_kind='demote_support'"
        ),
        2
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM outbox WHERE commit_seq=5"
        ),
        3
    );
    store
        .commit(intent("after-revoke"), |envelope| {
            let mut later = subject_request("object-dependent-a", EventKind::Other);
            later.source_class = Some(SourceClass::ModelInference);
            later.taint_class = Some(TaintClass::AssistantInference);
            let decision = envelope.record_admission(later)?;
            assert_eq!(decision.historical_maturity.as_str(), "verified");
            assert_eq!(decision.effective_maturity.as_str(), "candidate");
            assert_eq!(decision.visibility.as_str(), "explicit_labeled");
            Ok(String::new())
        })
        .unwrap();
}

#[test]
fn injected_failure_rolls_back_domain_decision_events_outbox_and_receipt() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "fault");
    assert_eq!(
        store
            .commit_with_fault_after_events_for_test(intent("fault"), |envelope| {
                envelope.insert_admission_observation_for_test(
                    "observation-fault",
                    "code_present",
                    "fault-domain",
                    "repo",
                    "source-fault",
                    1,
                )?;
                envelope.admit_domain_candidate(
                    request("fault"),
                    AdmissionDomainSpec {
                        domain_id: "fault-domain".to_string(),
                        object_id: "fault-object".to_string(),
                        name: "name-fault".to_string(),
                    },
                )?;
                Ok(String::new())
            })
            .unwrap_err(),
        KernelError::Fault
    );
    for table in [
        "commit_log",
        "domains",
        "object_registry",
        "admission_decisions",
        "change_event",
        "outbox",
        "operation_receipts",
    ] {
        assert_eq!(
            inspect(directory.path(), &format!("SELECT COUNT(*) FROM {table}")),
            0,
            "{table}"
        );
    }
}

#[test]
fn unvalidated_observation_denies_without_materializing_candidate() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "unvalidated");
    let mut unvalidated = request("unvalidated");
    unvalidated.event.trigger_object_id = None;
    let receipt = store
        .commit(intent("unvalidated"), |envelope| {
            let decision = envelope.admit_domain_candidate(
                unvalidated,
                AdmissionDomainSpec {
                    domain_id: "domain-unvalidated".to_string(),
                    object_id: "object-unvalidated".to_string(),
                    name: "name-unvalidated".to_string(),
                },
            )?;
            assert_eq!(decision.outcome.as_str(), "deny");
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(receipt.commit_seq, 1);
    assert_eq!(inspect(directory.path(), "SELECT COUNT(*) FROM domains"), 0);
    assert_eq!(
        inspect(directory.path(), "SELECT COUNT(*) FROM admission_decisions"),
        1
    );
}

#[test]
fn observation_from_another_source_cannot_authorize_candidate() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "candidate-b");
    store
        .commit(intent("cross-source-trigger"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "trigger-domain".to_string(),
                object_id: "trigger-domain-object".to_string(),
                name: "trigger".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "trigger".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            envelope.insert_admission_observation_for_test(
                "observation-candidate-b",
                "code_present",
                "trigger-domain",
                "repo",
                "source-candidate-a",
                1,
            )?;
            let decision = envelope.admit_domain_candidate(
                request("candidate-b"),
                AdmissionDomainSpec {
                    domain_id: "domain-candidate-b".to_string(),
                    object_id: "object-candidate-b".to_string(),
                    name: "name-candidate-b".to_string(),
                },
            )?;
            assert_eq!(decision.outcome.as_str(), "deny");
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id='object-candidate-b'"
        ),
        0
    );
}

#[test]
fn candidate_payload_mismatch_rolls_back_admission() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "bound");
    let error = store
        .commit(intent("bound"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-bound",
                "code_present",
                "domain-bound",
                "repo",
                "source-bound",
                1,
            )?;
            envelope.admit_domain_candidate(
                request("bound"),
                AdmissionDomainSpec {
                    domain_id: "domain-bound".to_string(),
                    object_id: "object-bound".to_string(),
                    name: "different-content".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::AdmissionPolicy);
    assert_eq!(
        inspect(directory.path(), "SELECT COUNT(*) FROM admission_decisions"),
        0
    );
    assert_eq!(inspect(directory.path(), "SELECT COUNT(*) FROM domains"), 0);
}

#[test]
fn generic_object_replacement_is_rejected_without_canonical_effect() {
    for event in [EventKind::Correct, EventKind::Replace] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        store
            .commit(intent("replace-base"), |envelope| {
                envelope.insert_domain(DomainSpec {
                    domain_id: "replace-domain".to_string(),
                    object_id: "replace-object".to_string(),
                    name: "replace base".to_string(),
                    source_kind: "fixture".to_string(),
                    source_id: "replace".to_string(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?;
                Ok(String::new())
            })
            .unwrap();
        assert_eq!(
            store
                .commit(intent("replace-invalid"), |envelope| {
                    envelope.record_admission(subject_request("replace-object", event))?;
                    Ok(String::new())
                })
                .unwrap_err(),
            KernelError::AdmissionPolicy
        );
        assert_eq!(store.known_as_of(1).unwrap().objects.len(), 1);
    }
}

#[test]
fn correction_preserves_predecessor_history_and_emits_both_changes() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "corrected");
    store
        .commit(intent("corrected-base"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-corrected",
                "code_present",
                "corrected-domain",
                "repo",
                "source-corrected",
                1,
            )?;
            envelope.admit_domain_candidate(
                request("corrected"),
                AdmissionDomainSpec {
                    domain_id: "corrected-domain".to_string(),
                    object_id: "corrected-object".to_string(),
                    name: "name-corrected".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("correct"), |envelope| {
            envelope.supersede_domain(
                subject_request("corrected-object", EventKind::Correct),
                AdmissionDomainSpec {
                    domain_id: "successor-domain".to_string(),
                    object_id: "successor-object".to_string(),
                    name: "corrected successor".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap();

    assert_eq!(
        store
            .object_history_as_of(2)
            .unwrap()
            .objects
            .iter()
            .filter(|object| object.object_kind == "domain")
            .count(),
        2
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM change_event WHERE commit_seq=2"
        ),
        2
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM outbox WHERE commit_seq=2"
        ),
        2
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE subject_object_id='corrected-object' AND disposition='superseded'"
        ),
        1
    );
}

#[test]
fn same_envelope_prior_and_double_digit_ordinal_choose_the_last_decision() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("ordinal-base"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "ordinal-domain".to_string(),
                object_id: "ordinal-object".to_string(),
                name: "ordinal".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "ordinal".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("ordinal-decisions"), |envelope| {
            for ordinal in 0..11 {
                let event = if ordinal % 2 == 0 {
                    EventKind::MarkStale
                } else {
                    EventKind::MarkDisputed
                };
                let decision =
                    envelope.record_admission(subject_request("ordinal-object", event))?;
                assert_eq!(decision.admission_decision_id, format!("2:{ordinal:020}"));
            }
            let repeated = envelope
                .record_admission(subject_request("ordinal-object", EventKind::MarkStale))?;
            assert_eq!(
                repeated.admission_decision_id,
                format!("2:{:020}", 11),
                "a repeated event still consumes an ordinal"
            );
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("ordinal-latest"), |envelope| {
            let decision = envelope
                .record_admission(subject_request("ordinal-object", EventKind::MarkStale))?;
            assert_eq!(decision.admission_decision_id, "3:00000000000000000000");
            Ok(String::new())
        })
        .unwrap();
}

#[test]
fn candidate_scoped_correction_and_replacement_are_rejected() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "corrected");
    for kind in [EventKind::Correct, EventKind::Replace] {
        let mut succession = request("corrected");
        succession.event.kind = kind;
        succession.event.trigger_object_id = None;
        let error = store
            .commit(intent(&format!("candidate-{kind:?}")), |envelope| {
                envelope.record_admission(succession.clone())?;
                Ok(String::new())
            })
            .unwrap_err();
        assert_eq!(error, KernelError::AdmissionPolicy, "{kind:?}");
    }
    assert_eq!(
        inspect(directory.path(), "SELECT COUNT(*) FROM admission_decisions"),
        0
    );
    assert_eq!(
        inspect(directory.path(), "SELECT COUNT(*) FROM change_event"),
        0
    );
}

#[test]
fn candidates_sharing_an_extraction_run_admit_independently() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_in_run(&store, "shared-run", "cand-a", "shared-source");
    stage_in_run(&store, "shared-run", "cand-b", "shared-source");
    for candidate in ["cand-a", "cand-b"] {
        let mut admit = request(candidate);
        admit.event.trigger_object_id = Some("observation-shared".to_string());
        let receipt = store
            .commit(intent(candidate), |envelope| {
                if candidate == "cand-a" {
                    envelope.insert_admission_observation_for_test(
                        "observation-shared",
                        "code_present",
                        "domain-cand-a",
                        "repo",
                        "shared-source",
                        1,
                    )?;
                }
                let decision = envelope.admit_domain_candidate(
                    admit.clone(),
                    AdmissionDomainSpec {
                        domain_id: format!("domain-{candidate}"),
                        object_id: format!("object-{candidate}"),
                        name: format!("name-{candidate}"),
                    },
                )?;
                Ok(decision.outcome.as_str().to_string())
            })
            .unwrap();
        assert_eq!(receipt.result, "admit", "{candidate}");
    }
    assert_eq!(inspect(directory.path(), "SELECT COUNT(*) FROM domains"), 2);
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT candidate_kind FROM admission_decisions WHERE candidate_id='cand-a'"
        ),
        "domain"
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT length(candidate_payload_digest) FROM admission_decisions
             WHERE candidate_id='cand-a'"
        ),
        64
    );
}

#[test]
fn superseding_a_quarantined_predecessor_is_rejected() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "candidate");
    store
        .commit(intent("admit"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-candidate",
                "code_present",
                "domain",
                "repo",
                "source-candidate",
                1,
            )?;
            envelope.admit_domain_candidate(
                request("candidate"),
                AdmissionDomainSpec {
                    domain_id: "domain".to_string(),
                    object_id: "object".to_string(),
                    name: "name-candidate".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("quarantine"), |envelope| {
            envelope.record_admission(subject_request("object", EventKind::Quarantine))?;
            Ok(String::new())
        })
        .unwrap();
    let succession = subject_request("object", EventKind::Correct);
    let error = store
        .commit(intent("supersede-quarantined"), |envelope| {
            envelope.supersede_domain(
                succession.clone(),
                AdmissionDomainSpec {
                    domain_id: "domain-v2".to_string(),
                    object_id: "object-v2".to_string(),
                    name: "laundered".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::AdmissionPolicy);
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id='object-v2'"
        ),
        0
    );
}

#[test]
fn same_envelope_subject_decision_after_admission_uses_the_recorded_prior() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "candidate");
    store
        .commit(intent("admit-then-decide"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-candidate",
                "code_present",
                "domain",
                "repo",
                "source-candidate",
                1,
            )?;
            envelope.admit_domain_candidate(
                request("candidate"),
                AdmissionDomainSpec {
                    domain_id: "domain".to_string(),
                    object_id: "object".to_string(),
                    name: "name-candidate".to_string(),
                },
            )?;
            assert!(!envelope.contest_observation_marked("object")?);
            let decision =
                envelope.record_admission(subject_request("object", EventKind::MarkStale))?;
            assert_eq!(decision.historical_maturity, Maturity::Verified);
            assert_eq!(decision.sensitivity, Sensitivity::Normal);
            assert!(envelope.contest_observation_marked("object")?);
            Ok(String::new())
        })
        .unwrap();
    let ids = ["object".to_owned()];
    assert_eq!(
        store
            .contest_marked_ids_as_of(store.tip().unwrap(), &ids, None)
            .unwrap()
            .as_slice(),
        &ids
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE subject_object_id='object' AND sensitivity_class='secret'"
        ),
        0
    );
}

#[test]
fn approval_dependent_capacity_blocks_new_grants_and_keeps_revocation_possible() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    {
        let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        let mut registry = connection
            .prepare(
                "INSERT INTO object_registry(
                     object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                     created_commit_seq,sensitivity_class
                 ) VALUES (?1,'domain','approval-domain','fixture',?1,1,1,'normal')",
            )
            .unwrap();
        let mut admission = connection
            .prepare(
                "INSERT INTO admission_decisions(
                     admission_decision_id,subject_object_id,source_kind,source_id,
                     source_revision,source_class,taint_class,event_kind,maturity,effective_maturity,
                     disposition,visibility,outcome,sensitivity_class,policy_revision,reason,
                     approval_object_id,elevated_support,commit_seq,decided_at
                 ) VALUES (?1,?2,'fixture',?2,1,'model_inference','assistant_inference',
                           'verify','verified','verified','active','explicit_labeled','promote',
                           'normal',1,'fixture','approval',1,1,1)",
            )
            .unwrap();
        for dependent in 0..1_024 {
            let subject = format!("dependent-{dependent:04}");
            registry.execute([subject.as_str()]).unwrap();
            admission
                .execute([
                    format!("admission-{dependent:04}").as_str(),
                    subject.as_str(),
                ])
                .unwrap();
        }
    }
    let store = KernelStore::open(directory.path()).unwrap();

    let mut blocked = request("overflow");
    blocked.source_class = Some(SourceClass::ModelInference);
    blocked.taint_class = Some(TaintClass::AssistantInference);
    blocked.event.kind = EventKind::Verify;
    blocked.event.trigger_object_id = None;
    blocked.event.approval_object_id = Some("approval".to_string());
    stage(&store, "overflow");
    let error = store
        .commit(intent("overflow"), |envelope| {
            envelope.admit_domain_candidate(
                blocked.clone(),
                AdmissionDomainSpec {
                    domain_id: "domain-overflow".to_string(),
                    object_id: "object-overflow".to_string(),
                    name: "name-overflow".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::AdmissionPolicy);

    // A dependent whose latest decision no longer cites the approval releases its
    // slot, so obsolete ledger history cannot exhaust a live approval forever.
    drop(store);
    {
        let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        connection
            .execute(
                "INSERT INTO admission_decisions(
                     admission_decision_id,subject_object_id,source_kind,source_id,
                     source_revision,source_class,taint_class,event_kind,maturity,effective_maturity,
                     disposition,visibility,outcome,sensitivity_class,policy_revision,reason,
                     elevated_support,commit_seq,decided_at
                 ) VALUES ('admission-0000-moved','dependent-0000','fixture','dependent-0000',
                           1,'model_inference','assistant_inference','verify','verified',
                           'verified','active','explicit_labeled','promote','normal',1,
                           'moved on',0,1,2)",
                [],
            )
            .unwrap();
    }
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("overflow-after-release"), |envelope| {
            envelope.admit_domain_candidate(
                blocked,
                AdmissionDomainSpec {
                    domain_id: "domain-overflow".to_string(),
                    object_id: "object-overflow".to_string(),
                    name: "name-overflow".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap();

    store
        .commit(intent("revoke-at-capacity"), |envelope| {
            let decisions = envelope.revoke_approval("approval", "withdrawn at capacity")?;
            assert_eq!(decisions.len(), 1_024);
            Ok(String::new())
        })
        .unwrap();
}

#[test]
fn unreadable_ledger_rows_are_refused_not_defaulted() {
    for corruption in [
        "UPDATE admission_decisions SET policy_revision=2",
        "UPDATE admission_decisions SET sensitivity_class='mystery'",
    ] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        stage(&store, "candidate");
        store
            .commit(intent("admit"), |envelope| {
                envelope.insert_admission_observation_for_test(
                    "observation-candidate",
                    "code_present",
                    "domain",
                    "repo",
                    "source-candidate",
                    1,
                )?;
                envelope.admit_domain_candidate(
                    request("candidate"),
                    AdmissionDomainSpec {
                        domain_id: "domain".to_string(),
                        object_id: "object".to_string(),
                        name: "name-candidate".to_string(),
                    },
                )?;
                Ok(String::new())
            })
            .unwrap();
        drop(store);
        Connection::open(directory.path().join("kernel.sqlite"))
            .unwrap()
            .execute(corruption, [])
            .unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let error = store
            .commit(intent("unreadable-prior"), |envelope| {
                envelope.record_admission(subject_request("object", EventKind::MarkStale))?;
                Ok(String::new())
            })
            .unwrap_err();
        assert_eq!(error, KernelError::AdmissionPolicy, "{corruption}");
    }
}

/// Stages `candidate_id` and registers `kind` observation for its source at `revision`.
fn stage_with_observation(
    store: &KernelStore,
    candidate_id: &str,
    kind: &str,
    revision: i64,
    key: &str,
) {
    stage(store, candidate_id);
    store
        .commit(intent(key), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: format!("trigger-{candidate_id}"),
                object_id: format!("trigger-object-{candidate_id}"),
                name: format!("trigger {candidate_id}"),
                source_kind: "fixture".to_string(),
                source_id: format!("trigger-{candidate_id}"),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            envelope.insert_admission_observation_for_test(
                &format!("observation-{candidate_id}"),
                kind,
                &format!("trigger-{candidate_id}"),
                "repo",
                &format!("source-{candidate_id}"),
                revision,
            )?;
            Ok(String::new())
        })
        .unwrap();
}

fn admit(store: &KernelStore, request: AdmissionRequest, candidate_id: &str, key: &str) -> String {
    let outcome = std::cell::RefCell::new(String::new());
    store
        .commit(intent(key), |envelope| {
            let decision = envelope.admit_domain_candidate(
                request.clone(),
                AdmissionDomainSpec {
                    domain_id: format!("domain-{candidate_id}"),
                    object_id: format!("object-{candidate_id}"),
                    name: format!("name-{candidate_id}"),
                },
            )?;
            *outcome.borrow_mut() = decision.outcome.as_str().to_string();
            Ok(String::new())
        })
        .unwrap();
    outcome.into_inner()
}

#[test]
fn a_config_observation_authorizes_only_a_config_event() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "config", "config_present", 1, "config-trigger");

    // A `CodeObserved` event demands `code_present`, so a config observation cannot carry it.
    let mut mismatched = request("config");
    mismatched.taint_class = Some(TaintClass::CurrentConfig);
    assert_eq!(
        admit(&store, mismatched, "config", "config-as-code"),
        "deny"
    );

    let mut matched = request("config");
    matched.taint_class = Some(TaintClass::CurrentConfig);
    matched.event.kind = EventKind::ConfigObserved;
    assert_eq!(
        admit(&store, matched, "config", "config-as-config"),
        "promote"
    );
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='object-config'"
        ),
        "verified"
    );
}

#[test]
fn an_observation_at_another_source_revision_cannot_authorize() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    // `stage` pins the candidate at revision 1; the observation records revision 2.
    stage_with_observation(&store, "skewed", "code_present", 2, "skewed-trigger");
    assert_eq!(admit(&store, request("skewed"), "skewed", "skewed"), "deny");
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id='object-skewed'"
        ),
        0
    );
}

#[test]
fn an_invalidated_observation_cannot_authorize() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "stale-obs", "code_present", 1, "stale-obs-trigger");
    // `invalidated_commit_seq` must reference a commit later than the observation's own.
    store
        .commit(intent("stale-obs-later-commit"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "later".to_string(),
                object_id: "later-object".to_string(),
                name: "later".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "later".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "UPDATE observations
             SET invalidated_commit_seq=(SELECT MAX(commit_seq) FROM commit_log)
             WHERE observation_id='observation-stale-obs'",
            [],
        )
        .unwrap();
    drop(connection);

    assert_eq!(
        admit(&store, request("stale-obs"), "stale-obs", "stale-obs"),
        "deny"
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM domains WHERE domain_id='domain-stale-obs'"
        ),
        0
    );
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap()
}

/// `abandoned` is reached only by the lease sweep, so it has no `StagingTerminalState`.
#[derive(Debug, Clone, Copy)]
enum RunEnd {
    Terminal(StagingTerminalState),
    LeaseExpiry,
}

#[test]
fn a_candidate_from_a_terminated_run_cannot_reach_canonical_state() {
    for end in [
        RunEnd::Terminal(StagingTerminalState::Failed),
        RunEnd::Terminal(StagingTerminalState::Canceled),
        RunEnd::LeaseExpiry,
    ] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        stage_with_observation(&store, "doomed", "code_present", 1, "doomed-trigger");
        match end {
            RunEnd::Terminal(terminal) => {
                store
                    .finish_staging_run("run-doomed", terminal, now_ms() + 1_000)
                    .unwrap();
            }
            RunEnd::LeaseExpiry => {
                assert_eq!(
                    store
                        .abandon_expired_staging_runs(now_ms() + 120_000)
                        .unwrap(),
                    1
                );
            }
        }

        let error = store
            .commit(intent("doomed"), |envelope| {
                envelope.admit_domain_candidate(
                    request("doomed"),
                    AdmissionDomainSpec {
                        domain_id: "domain-doomed".to_string(),
                        object_id: "object-doomed".to_string(),
                        name: "name-doomed".to_string(),
                    },
                )?;
                Ok(String::new())
            })
            .unwrap_err();
        assert!(matches!(error, KernelError::NotFound), "{end:?}");
        assert_eq!(
            inspect(directory.path(), "SELECT COUNT(*) FROM admission_decisions"),
            0,
            "{end:?}"
        );
    }
}

#[test]
fn an_approval_from_another_policy_revision_cannot_authorize() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "UPDATE admission_decisions SET policy_revision=2
             WHERE admission_decision_id='approval-admission'",
            [],
        )
        .unwrap();
    drop(connection);

    stage(&store, "revision-skew");
    let mut approved = request("revision-skew");
    approved.event.kind = EventKind::Approve;
    approved.event.trigger_object_id = None;
    approved.event.approval_object_id = Some("approval".to_string());
    assert_eq!(
        admit(&store, approved, "revision-skew", "revision-skew"),
        "deny"
    );
}

#[test]
fn a_caller_cannot_manufacture_an_approval_revocation() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "victim", "code_present", 1, "victim-trigger");
    assert_eq!(
        admit(&store, request("victim"), "victim", "victim"),
        "admit"
    );

    let error = store
        .commit(intent("forged-revocation"), |envelope| {
            envelope
                .record_admission(subject_request("object-victim", EventKind::ApprovalRevoked))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::AdmissionPolicy);
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT visibility FROM admission_decisions
             WHERE subject_object_id='object-victim'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "automatic"
    );
}

#[test]
fn quarantining_an_approval_demotes_its_dependents_and_ends_its_authority() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "dependent");
    let mut promoted = request("dependent");
    promoted.source_class = Some(SourceClass::ModelInference);
    promoted.taint_class = Some(TaintClass::AssistantInference);
    promoted.event.kind = EventKind::Verify;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval".to_string());
    assert_eq!(admit(&store, promoted, "dependent", "promote"), "admit");
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT visibility FROM admission_decisions
             WHERE subject_object_id='object-dependent'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "automatic"
    );

    // Quarantining the approval breaks its authority, so the dependent cannot keep
    // the automatic visibility that authority bought.
    store
        .commit(intent("quarantine-approval"), |envelope| {
            let mut quarantine = subject_request("approval", EventKind::Quarantine);
            quarantine.source_class = Some(SourceClass::ExplicitUser);
            quarantine.taint_class = Some(TaintClass::UserExplicit);
            envelope.record_admission(quarantine)?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT visibility FROM admission_decisions
             WHERE subject_object_id='object-dependent'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "explicit_labeled"
    );
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT outcome FROM admission_decisions
             WHERE subject_object_id='object-dependent'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "demote_support"
    );

    // A quarantined approval grants nothing to a new candidate either.
    stage(&store, "blocked-by-quarantine");
    let mut approved = request("blocked-by-quarantine");
    approved.source_class = Some(SourceClass::ModelInference);
    approved.taint_class = Some(TaintClass::AssistantInference);
    approved.event.kind = EventKind::Verify;
    approved.event.trigger_object_id = None;
    approved.event.approval_object_id = Some("approval".to_string());
    assert_eq!(
        admit(
            &store,
            approved,
            "blocked-by-quarantine",
            "blocked-by-quarantine"
        ),
        "deny"
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id='object-blocked-by-quarantine'"
        ),
        0
    );
}

#[test]
fn revocation_cascades_through_dependent_approvals_and_strips_their_authority() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    seed_dependent_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();

    // `approval-b` is itself an approval whose authority descends from `approval`.
    stage(&store, "grandchild");
    let mut promoted = request("grandchild");
    promoted.source_class = Some(SourceClass::ModelInference);
    promoted.taint_class = Some(TaintClass::AssistantInference);
    promoted.event.kind = EventKind::Verify;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval-b".to_string());
    assert_eq!(admit(&store, promoted, "grandchild", "promote"), "admit");
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT visibility FROM admission_decisions
             WHERE subject_object_id='object-grandchild'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "automatic"
    );

    // Revoking the root must reach the grandchild, not stop at `approval-b`.
    store
        .commit(intent("revoke-root"), |envelope| {
            let decisions = envelope.revoke_approval("approval", "root authority withdrawn")?;
            assert!(decisions.len() >= 2, "{decisions:?}");
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT visibility FROM admission_decisions
             WHERE subject_object_id='object-grandchild'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "explicit_labeled"
    );

    // The cascade demoted `approval-b`'s own latest row, so `validate_approval` rejects it.
    stage(&store, "orphaned");
    let mut attempted = request("orphaned");
    attempted.source_class = Some(SourceClass::ModelInference);
    attempted.taint_class = Some(TaintClass::AssistantInference);
    attempted.event.kind = EventKind::Verify;
    attempted.event.trigger_object_id = None;
    attempted.event.approval_object_id = Some("approval-b".to_string());
    assert_eq!(admit(&store, attempted, "orphaned", "orphaned"), "deny");
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id='object-orphaned'"
        ),
        0
    );
}

#[test]
fn a_refused_decision_does_not_consume_approval_capacity() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "refused");

    // `missing-approval` never validates, so the decision is refused and must be
    // retained in the audit rather than rolled back by the dependent cap.
    let mut refused = request("refused");
    refused.source_class = Some(SourceClass::ModelInference);
    refused.taint_class = Some(TaintClass::AssistantInference);
    refused.event.kind = EventKind::Verify;
    refused.event.trigger_object_id = None;
    refused.event.approval_object_id = Some("approval-domain-object".to_string());
    store
        .commit(intent("refused"), |envelope| {
            let decision = envelope.record_admission(refused)?;
            assert_eq!(decision.outcome.as_str(), "deny");
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE candidate_id='refused' AND outcome='deny'"
        ),
        1
    );
}

#[test]
fn a_revocation_reason_survives_without_dependents() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("revoke-unused"), |envelope| {
            let decisions = envelope.revoke_approval("approval", "superseded by policy review")?;
            assert!(decisions.is_empty());
            Ok(String::new())
        })
        .unwrap();

    let payload = inspect_text(
        directory.path(),
        "SELECT CAST(payload AS TEXT) FROM change_event WHERE change_kind='approval_revoke'",
    );
    let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
    assert_eq!(
        payload["audit"]["approval_object_id"], "approval",
        "{payload}"
    );
    // The fan-out outcome is reported on the approval's own change, so demotions it
    // could not perform are observable rather than silent.
    assert_eq!(payload["audit"]["demoted"], 0, "{payload}");
    assert_eq!(payload["audit"]["deferred"], 0, "{payload}");
    assert!(
        payload.to_string().contains("superseded by policy review"),
        "{payload}"
    );
}

#[test]
fn a_candidate_materializes_at_most_one_canonical_object() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "once", "code_present", 1, "once-trigger");
    assert_eq!(admit(&store, request("once"), "once", "once"), "admit");

    // The second admission is not a no-op: the first stored `admit` while an
    // identical request now evaluates to `promote`.
    let error = store
        .commit(intent("once-again"), |envelope| {
            envelope.admit_domain_candidate(
                request("once"),
                AdmissionDomainSpec {
                    domain_id: "domain-once-again".to_string(),
                    object_id: "object-once-again".to_string(),
                    name: "name-once".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::AdmissionPolicy);
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id='object-once-again'"
        ),
        0
    );
}

#[test]
fn only_an_accepted_decision_object_self_approves() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();

    // `approval-domain-object` is a domain, not an `adr_accepted` decision, so the
    // automatic root exception must not apply to it.
    store
        .commit(intent("impostor-adr"), |envelope| {
            let mut impostor = subject_request("approval-domain-object", EventKind::AcceptedAdr);
            impostor.source_class = Some(SourceClass::ExplicitUser);
            impostor.taint_class = Some(TaintClass::UserExplicit);
            let decision = envelope.record_admission(impostor)?;
            assert_eq!(decision.outcome.as_str(), "deny");
            assert_ne!(decision.effective_maturity, Maturity::Approved);
            Ok(String::new())
        })
        .unwrap();
}

#[test]
fn a_successful_resubmission_with_new_evidence_is_recorded() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "evidenced", "code_present", 1, "evidenced-trigger");
    assert_eq!(
        admit(&store, request("evidenced"), "evidenced", "evidenced"),
        "admit"
    );
    let before = inspect(
        directory.path(),
        "SELECT COUNT(*) FROM admission_decisions WHERE subject_object_id='object-evidenced'",
    );

    // Re-observing with evidence attached carries information the resulting state
    // does not encode, so it must not fold into a replay.
    {
        let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection
            .execute_batch(
                "PRAGMA foreign_keys=ON;
                 INSERT INTO object_registry(
                     object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                     created_commit_seq,sensitivity_class
                 ) VALUES (
                     'evidence-object','evidence','trigger-evidenced','repo','evidence',1,1,
                     'normal'
                 );
                 INSERT INTO evidence_meta(
                     evidence_id,object_id,artifact_reference,artifact_digest,byte_length,
                     media_type,retention_class,provider_egress_class,redaction_metadata,
                     created_commit_seq,sensitivity_class
                 ) VALUES (
                     'evidence-1','evidence-object','local','digest',1,'text/plain','durable',
                     'local',X'',1,'normal'
                 );",
            )
            .unwrap();
    }
    store
        .commit(intent("more-evidence"), |envelope| {
            let mut again = subject_request("object-evidenced", EventKind::CodeObserved);
            again.event.trigger_object_id = Some("observation-evidenced".to_string());
            again.event.evidence_id = Some("evidence-1".to_string());
            envelope.record_admission(again)?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions WHERE subject_object_id='object-evidenced'"
        ),
        before + 1
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE subject_object_id='object-evidenced' AND evidence_id='evidence-1'"
        ),
        1
    );
}

#[test]
fn a_bogus_citation_neither_demotes_nor_replaces_the_supporting_approval() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "carried");
    let mut promoted = request("carried");
    promoted.source_class = Some(SourceClass::ModelInference);
    promoted.taint_class = Some(TaintClass::AssistantInference);
    promoted.event.kind = EventKind::Verify;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval".to_string());
    assert_eq!(admit(&store, promoted, "carried", "promote"), "admit");

    // A non-raising request with an unrelated approval citation cannot clamp the
    // subject's support or become its recorded supporting authority.
    store
        .commit(intent("bogus-citation"), |envelope| {
            let mut forged = subject_request("object-carried", EventKind::Other);
            forged.source_class = Some(SourceClass::ModelInference);
            forged.taint_class = Some(TaintClass::AssistantInference);
            forged.event.approval_object_id = Some("approval-domain-object".to_string());
            envelope.record_admission(forged)?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='object-carried'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "verified"
    );
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT visibility FROM admission_decisions
             WHERE subject_object_id='object-carried'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "automatic"
    );
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT approval_object_id FROM admission_decisions
             WHERE subject_object_id='object-carried'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "approval"
    );

    // The delayed poisoning path: an uncited follow-up must still see valid support.
    store
        .commit(intent("uncited-followup"), |envelope| {
            let mut followup = subject_request("object-carried", EventKind::Other);
            followup.source_class = Some(SourceClass::ModelInference);
            followup.taint_class = Some(TaintClass::AssistantInference);
            envelope.record_admission(followup)?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='object-carried'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "verified"
    );
}

#[test]
fn the_admission_payload_carries_the_subject_and_the_requested_event_kind() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "kinded", "config_present", 1, "kinded-trigger");
    let mut config = request("kinded");
    config.taint_class = Some(TaintClass::CurrentConfig);
    config.event.kind = EventKind::ConfigObserved;
    assert_eq!(admit(&store, config, "kinded", "kinded"), "admit");

    // `CodeObserved`, `ConfigObserved`, and `Verify` all resolve to the same state,
    // so the outcome alone cannot identify which request produced the row.
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT event_kind FROM admission_decisions
             WHERE subject_object_id='object-kinded'"
        ),
        "config_observed"
    );
    // `change_event` records the projector payload; `outbox` carries the same bytes.
    for table in ["change_event", "outbox"] {
        let payload = inspect_text(
            directory.path(),
            &format!(
                "SELECT CAST(payload AS TEXT) FROM {table}
                 WHERE CAST(payload AS TEXT) LIKE '%\"admission_decision\"%'"
            ),
        );
        let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
        let audit = &payload["audit"];
        assert_eq!(audit["subject_object_id"], "object-kinded", "{table}");
        assert_eq!(audit["candidate_id"], "kinded", "{table}");
        assert_eq!(audit["source_class"], "trusted_local_code", "{table}");
        assert_eq!(audit["event_kind"], "config_observed", "{table}");
    }
}

#[test]
fn a_materialization_binding_survives_staging_cleanup() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "reused", "code_present", 1, "reused-trigger");
    assert_eq!(
        admit(&store, request("reused"), "reused", "reused"),
        "admit"
    );

    // Retire the run and sweep it past the retention cutoff. `candidate_id` carries
    // ON DELETE SET NULL, so the sweep erases it from the historical decision.
    let terminal_at = now_ms() + 1_000;
    store
        .finish_staging_run("run-reused", StagingTerminalState::Completed, terminal_at)
        .unwrap();
    let mut swept = 0;
    while store
        .delete_aged_staging_runs(terminal_at + STAGING_RETENTION_MS)
        .unwrap()
        > 0
    {
        swept += 1;
        assert!(swept < 10, "the sweep should converge");
    }
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions WHERE candidate_id IS NULL"
        ),
        1,
        "the sweep must have cleared candidate_id"
    );

    // Re-staging the same candidate id must not mint a second canonical object.
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    let now = now_ms();
    connection
        .execute(
            "INSERT INTO extraction_runs(
                 extraction_run_id,extractor,source_kind,source_id,source_revision,
                 sensitivity_class,provenance_witness,redaction_metadata,started_at,
                 heartbeat_at,lease_expires_at
             ) VALUES ('run-reused-2','fixture','repo','source-reused',1,'normal',
                       ?1,X'7b7d',?2,?2,?3)",
            rusqlite::params![
                br#"{"kind":"repository","repository_id":"repo","revision":"abc123"}"#.to_vec(),
                now,
                now + 600_000
            ],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO candidates(
                 candidate_id,extraction_run_id,candidate_kind,payload,sensitivity_class,
                 provenance_witness,redaction_metadata,created_at,heartbeat_at,lease_expires_at
             ) VALUES ('reused','run-reused-2','domain',?1,'normal',?2,X'7b7d',?3,?3,?4)",
            rusqlite::params![
                b"name-reused".to_vec(),
                br#"{"kind":"repository","repository_id":"repo","revision":"abc123"}"#.to_vec(),
                now,
                now + 600_000
            ],
        )
        .unwrap();
    drop(connection);

    let error = store
        .commit(intent("reused-again"), |envelope| {
            envelope.admit_domain_candidate(
                request("reused"),
                AdmissionDomainSpec {
                    domain_id: "domain-reused-again".to_string(),
                    object_id: "object-reused-again".to_string(),
                    name: "name-reused".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::AdmissionPolicy);
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id='object-reused-again'"
        ),
        0
    );
}

#[test]
fn revocation_survives_a_dependent_on_a_superseded_policy_revision() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "legacy");
    let mut promoted = request("legacy");
    promoted.source_class = Some(SourceClass::ModelInference);
    promoted.taint_class = Some(TaintClass::AssistantInference);
    promoted.event.kind = EventKind::Verify;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval".to_string());
    assert_eq!(admit(&store, promoted, "legacy", "legacy"), "admit");

    // Age the dependent's latest decision into a superseded policy revision. It can
    // no longer be re-evaluated, and must not make the approval unrevokeable.
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "UPDATE admission_decisions SET policy_revision=policy_revision+1
             WHERE subject_object_id='object-legacy'",
            [],
        )
        .unwrap();
    drop(connection);

    store
        .commit(intent("revoke-with-legacy"), |envelope| {
            let decisions = envelope.revoke_approval("approval", "withdrawn")?;
            assert!(decisions.is_empty(), "{decisions:?}");
            Ok(String::new())
        })
        .unwrap();

    // The root invalidation stands, so the approval cannot authorize anything more.
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry
             WHERE object_id='approval' AND invalidated_commit_seq IS NOT NULL"
        ),
        1
    );
    let payload = inspect_text(
        directory.path(),
        "SELECT CAST(payload AS TEXT) FROM change_event WHERE change_kind='approval_revoke'",
    );
    let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
    assert_eq!(payload["audit"]["deferred"], 1, "{payload}");
}

#[test]
fn an_unvisited_descendant_of_a_revoked_root_grants_nothing() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    seed_dependent_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();

    stage(&store, "orphan");
    // `invalidated_commit_seq` must exceed the approval's own, so advance the log.
    store
        .commit(intent("orphan-advance-log"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "orphan-advance".to_string(),
                object_id: "orphan-advance-object".to_string(),
                name: "orphan advance".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "orphan-advance".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    // Invalidate the root directly, so no fan-out runs at all. Authority is derived
    // from the chain, so `approval-b` must lose its grant regardless.
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute_batch(
            "UPDATE object_registry
             SET invalidated_commit_seq=(SELECT MAX(commit_seq) FROM commit_log)
             WHERE object_id='approval';",
        )
        .unwrap();
    drop(connection);

    let mut attempted = request("orphan");
    attempted.source_class = Some(SourceClass::ModelInference);
    attempted.taint_class = Some(TaintClass::AssistantInference);
    attempted.event.kind = EventKind::Verify;
    attempted.event.trigger_object_id = None;
    attempted.event.approval_object_id = Some("approval-b".to_string());
    assert_eq!(admit(&store, attempted, "orphan", "orphan"), "deny");
}

#[test]
fn the_durable_candidate_binding_lookup_is_indexed() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "planned", "code_present", 1, "planned-trigger");
    assert_eq!(
        admit(&store, request("planned"), "planned", "planned"),
        "admit"
    );

    // The ledger is append-only, so this lookup must not degrade to a scan as it grows.
    let connection = Connection::open_with_flags(
        directory.path().join("kernel.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let mut statement = connection
        .prepare(
            "EXPLAIN QUERY PLAN
             SELECT 1 FROM admission_decisions
             WHERE candidate_ref='planned' AND subject_object_id IS NOT NULL
               AND commit_seq IS NOT NULL",
        )
        .unwrap();
    let plan = statement
        .query_map([], |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
        .join(" | ");
    assert!(
        plan.contains("idx_admission_candidate_ref"),
        "expected the candidate_ref index, planner chose: {plan}"
    );
}

#[test]
fn materialization_refuses_internal_and_succession_events() {
    for kind in [
        EventKind::ApprovalRevoked,
        EventKind::Correct,
        EventKind::Replace,
    ] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        stage(&store, "internal");
        let mut forged = request("internal");
        forged.event.kind = kind;
        forged.event.trigger_object_id = None;

        let error = store
            .commit(intent("internal"), |envelope| {
                envelope.admit_domain_candidate(
                    forged.clone(),
                    AdmissionDomainSpec {
                        domain_id: "domain-internal".to_string(),
                        object_id: "object-internal".to_string(),
                        name: "name-internal".to_string(),
                    },
                )?;
                Ok(String::new())
            })
            .unwrap_err();
        assert_eq!(error, KernelError::AdmissionPolicy, "{kind:?}");
        assert_eq!(
            inspect(directory.path(), "SELECT COUNT(*) FROM domains"),
            0,
            "{kind:?}"
        );
        assert_eq!(
            inspect(directory.path(), "SELECT COUNT(*) FROM admission_decisions"),
            0,
            "{kind:?}"
        );
    }
}

#[test]
fn quarantining_a_supported_subject_records_a_quarantine_not_a_demotion() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "supported-q");
    let mut promoted = request("supported-q");
    promoted.source_class = Some(SourceClass::ModelInference);
    promoted.taint_class = Some(TaintClass::AssistantInference);
    promoted.event.kind = EventKind::Verify;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval".to_string());
    assert_eq!(admit(&store, promoted, "supported-q", "promote"), "admit");

    store
        .commit(intent("quarantine-supported"), |envelope| {
            let mut quarantine = subject_request("object-supported-q", EventKind::Quarantine);
            quarantine.source_class = Some(SourceClass::ModelInference);
            quarantine.taint_class = Some(TaintClass::AssistantInference);
            quarantine.event.approval_object_id = Some("approval".to_string());
            let decision = envelope.record_admission(quarantine)?;
            assert_eq!(decision.disposition.as_str(), "quarantined");
            assert_eq!(decision.outcome.as_str(), "quarantine");
            Ok(String::new())
        })
        .unwrap();

    // The immutable ledger row and the projector payload must agree with it.
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT outcome FROM admission_decisions
             WHERE subject_object_id='object-supported-q'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "quarantine"
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM change_event WHERE change_kind='quarantine'"
        ),
        1
    );
}

/// `LATEST_SUBJECT_DECISION_PREDICATE` and `load_prior_decision`'s ordered seek are
/// two formulations of "latest decision for a subject". They must agree, including on
/// the tie-break between rows sharing a `commit_seq`, or a stale prior could drive one
/// path while the other reads the current row.
#[test]
fn both_latest_decision_formulations_choose_the_same_row() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();

    // Several decisions for one subject, including two in one commit so the
    // admission_decision_id tie-break is exercised rather than just commit_seq.
    stage(&store, "tied");
    let mut promoted = request("tied");
    promoted.source_class = Some(SourceClass::ModelInference);
    promoted.taint_class = Some(TaintClass::AssistantInference);
    promoted.event.kind = EventKind::Verify;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval".to_string());
    assert_eq!(admit(&store, promoted, "tied", "tied"), "admit");
    store
        .commit(intent("tied-pair"), |envelope| {
            for kind in [EventKind::MarkStale, EventKind::MarkDisputed] {
                let mut event = subject_request("object-tied", kind);
                event.source_class = Some(SourceClass::ModelInference);
                event.taint_class = Some(TaintClass::AssistantInference);
                event.event.approval_object_id = Some("approval".to_string());
                envelope.record_admission(event)?;
            }
            Ok(String::new())
        })
        .unwrap();

    let connection = Connection::open_with_flags(
        directory.path().join("kernel.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let by_predicate: String = connection
        .query_row(
            "SELECT a.admission_decision_id FROM admission_decisions a
             WHERE a.subject_object_id='object-tied' AND a.commit_seq IS NOT NULL
               AND NOT EXISTS (
                   SELECT 1 FROM admission_decisions newer
                   WHERE newer.subject_object_id=a.subject_object_id
                     AND newer.commit_seq IS NOT NULL
                     AND (
                         newer.commit_seq>a.commit_seq
                         OR (
                             newer.commit_seq=a.commit_seq
                             AND newer.admission_decision_id>a.admission_decision_id
                         )
                     )
               )",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let by_seek: String = connection
        .query_row(
            "SELECT admission_decision_id FROM admission_decisions
             WHERE subject_object_id='object-tied' AND commit_seq IS NOT NULL
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(by_predicate, by_seek);

    // The predicate must also select exactly one row, not merely agree on one.
    let matched: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM admission_decisions a
             WHERE a.subject_object_id='object-tied' AND a.commit_seq IS NOT NULL
               AND NOT EXISTS (
                   SELECT 1 FROM admission_decisions newer
                   WHERE newer.subject_object_id=a.subject_object_id
                     AND newer.commit_seq IS NOT NULL
                     AND (
                         newer.commit_seq>a.commit_seq
                         OR (
                             newer.commit_seq=a.commit_seq
                             AND newer.admission_decision_id>a.admission_decision_id
                         )
                     )
               )",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(matched, 1);
}

#[test]
fn a_materialized_candidate_cannot_receive_candidate_keyed_decisions() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "bound", "code_present", 1, "bound-trigger");
    assert_eq!(admit(&store, request("bound"), "bound", "bound"), "admit");

    // Decisions for a materialized candidate belong to its object; a candidate-keyed
    // one would be invisible to that object's chain.
    let error = store
        .commit(intent("bound-orphan"), |envelope| {
            let mut orphaned = request("bound");
            orphaned.event.kind = EventKind::Corroborate;
            orphaned.event.trigger_object_id = None;
            envelope.record_admission(orphaned)?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::AdmissionPolicy);
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions WHERE subject_object_id IS NULL"
        ),
        0
    );
}

#[test]
fn an_inert_citation_does_not_consume_approval_capacity() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();

    // A subject at candidate maturity citing a valid approval derives nothing from
    // it, so the audit row must not hold a dependent slot.
    store
        .commit(intent("inert-citation"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "inert".to_string(),
                object_id: "inert-object".to_string(),
                name: "inert".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "inert".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            let mut inert = subject_request("inert-object", EventKind::Other);
            inert.source_class = Some(SourceClass::ModelInference);
            inert.taint_class = Some(TaintClass::AssistantInference);
            inert.event.approval_object_id = Some("approval".to_string());
            let decision = envelope.record_admission(inert)?;
            assert_eq!(decision.effective_maturity, Maturity::Candidate);
            Ok(String::new())
        })
        .unwrap();

    // `approval_object_id` names the approval that supports the decision, so a
    // citation that supplied nothing does not occupy it.
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE subject_object_id='inert-object' AND approval_object_id IS NULL"
        ),
        1
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT elevated_support FROM admission_decisions
             WHERE subject_object_id='inert-object'"
        ),
        0
    );
    // What the caller cited is still attributable, from the event payload.
    let payload = inspect_text(
        directory.path(),
        "SELECT CAST(payload AS TEXT) FROM change_event
         WHERE CAST(payload AS TEXT) LIKE '%inert-object%'
           AND CAST(payload AS TEXT) LIKE '%cited_approval_object_id%'",
    );
    let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
    assert_eq!(
        payload["audit"]["cited_approval_object_id"], "approval",
        "{payload}"
    );
    // Revocation has nothing to demote for it either.
    store
        .commit(intent("revoke-after-inert"), |envelope| {
            let decisions = envelope.revoke_approval("approval", "withdrawn")?;
            assert!(decisions.is_empty(), "{decisions:?}");
            Ok(String::new())
        })
        .unwrap();
}

/// The chain walk expands one hop past `MAX_AUTHORITY_CHAIN_DEPTH` so the member
/// count can exceed what the gate permits. Stopping exactly at the bound caps the
/// count at the permitted value, and the gate then never fires — an over-long chain
/// would validate on a truncated prefix, leaving ancestors past the bound unchecked.
#[test]
fn an_authority_chain_past_the_depth_bound_is_refused() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    let hops = 70;
    {
        let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        // Each link is a live accepted decision approved by the previous one, so every
        // member qualifies on its own and only the chain's length can refuse it.
        for hop in 0..hops {
            let object = format!("chain-{hop:03}");
            let parent = if hop == 0 {
                "approval".to_string()
            } else {
                format!("chain-{:03}", hop - 1)
            };
            connection
                .execute(
                    "INSERT INTO object_registry(
                         object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                         created_commit_seq,sensitivity_class
                     ) VALUES (?1,'decision','approval-domain','fixture',?1,1,1,'normal')",
                    rusqlite::params![object],
                )
                .unwrap();
            connection
                .execute(
                    "INSERT INTO decisions(
                         decision_id,object_id,decision_kind,decision_payload,
                         created_commit_seq,sensitivity_class
                     ) VALUES (?1,?1,'adr_accepted',X'7b7d',1,'normal')",
                    rusqlite::params![object],
                )
                .unwrap();
            connection
                .execute(
                    "INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,
                         source_revision,source_class,taint_class,event_kind,maturity,
                         effective_maturity,disposition,visibility,outcome,sensitivity_class,
                         policy_revision,reason,approval_object_id,elevated_support,commit_seq,
                         decided_at
                     ) VALUES (?1,?1,'fixture',?1,1,'explicit_user','user_explicit','approve',
                               'approved','approved','active','automatic','admit','normal',1,
                               'fixture',?2,1,1,1)",
                    rusqlite::params![object, parent],
                )
                .unwrap();
        }
    }

    // A link inside the bound still authorizes.
    stage(&store, "shallow");
    let mut shallow = request("shallow");
    shallow.source_class = Some(SourceClass::ModelInference);
    shallow.taint_class = Some(TaintClass::AssistantInference);
    shallow.event.kind = EventKind::Verify;
    shallow.event.trigger_object_id = None;
    shallow.event.approval_object_id = Some("chain-000".to_string());
    assert_eq!(admit(&store, shallow, "shallow", "shallow"), "admit");

    // The deepest link sits past the bound, so its chain cannot be proven.
    stage(&store, "deep");
    let mut deep = request("deep");
    deep.source_class = Some(SourceClass::ModelInference);
    deep.taint_class = Some(TaintClass::AssistantInference);
    deep.event.kind = EventKind::Verify;
    deep.event.trigger_object_id = None;
    deep.event.approval_object_id = Some(format!("chain-{:03}", hops - 1));
    assert_eq!(admit(&store, deep, "deep", "deep"), "deny");
}

#[test]
fn an_unused_valid_citation_does_not_replace_the_supporting_approval() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    seed_dependent_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "held");
    let mut promoted = request("held");
    promoted.source_class = Some(SourceClass::ModelInference);
    promoted.taint_class = Some(TaintClass::AssistantInference);
    promoted.event.kind = EventKind::Verify;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval".to_string());
    assert_eq!(admit(&store, promoted, "held", "held"), "admit");

    // `approval-b` is valid but contributes nothing to a non-raising event, so it
    // must not become the recorded authority.
    store
        .commit(intent("unused-valid-citation"), |envelope| {
            let mut inert = subject_request("object-held", EventKind::Other);
            inert.source_class = Some(SourceClass::ModelInference);
            inert.taint_class = Some(TaintClass::AssistantInference);
            inert.event.approval_object_id = Some("approval-b".to_string());
            envelope.record_admission(inert)?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT approval_object_id FROM admission_decisions
             WHERE subject_object_id='object-held'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "approval"
    );

    // Revoking the uninvolved approval therefore leaves the subject supported.
    store
        .commit(intent("revoke-uninvolved"), |envelope| {
            envelope.revoke_approval("approval-b", "unrelated withdrawal")?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='object-held'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "verified"
    );
}

#[test]
fn a_retired_subject_cannot_acquire_new_visibility() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("retire-target"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "retired".to_string(),
                object_id: "retired-object".to_string(),
                name: "retired".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "retired".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    // Retire it through the public path so the invalidating commit really exists.
    store
        .commit(intent("retire-it"), |envelope| {
            envelope.retire_domain("retired-object")?;
            Ok(String::new())
        })
        .unwrap();

    let error = store
        .commit(intent("admit-retired"), |envelope| {
            envelope
                .record_admission(subject_request("retired-object", EventKind::CodeObserved))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::NotFound);
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions WHERE subject_object_id='retired-object'"
        ),
        0
    );
}

#[test]
fn retiring_an_approval_demotes_its_dependents() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "retire-dep");
    let mut promoted = request("retire-dep");
    promoted.source_class = Some(SourceClass::ModelInference);
    promoted.taint_class = Some(TaintClass::AssistantInference);
    promoted.event.kind = EventKind::Verify;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval".to_string());
    assert_eq!(admit(&store, promoted, "retire-dep", "promote"), "admit");

    // `retire_decision` is a separate invalidation route and must run the same
    // cascade that `revoke_approval` does.
    store
        .commit(intent("retire-approval"), |envelope| {
            envelope.retire_decision("approval")?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT visibility FROM admission_decisions
             WHERE subject_object_id='object-retire-dep'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "explicit_labeled"
    );
}

fn insert_subject(
    store: &KernelStore,
    key: &str,
    sensitivity: Sensitivity,
    event: Option<EventKind>,
) -> i64 {
    store
        .commit(intent(key), |envelope| {
            let domain_id = format!("domain-{key}");
            let object_id = format!("object-{key}");
            envelope.insert_domain(DomainSpec {
                domain_id: domain_id.clone(),
                object_id: object_id.clone(),
                name: key.to_string(),
                source_kind: "fixture".to_string(),
                source_id: format!("source-{key}"),
                source_revision: 1,
                sensitivity,
            })?;
            if let Some(event) = event {
                let mut request = subject_request(&object_id, event);
                if matches!(event, EventKind::CodeObserved | EventKind::ConfigObserved) {
                    let observation_id = format!("observation-{key}");
                    envelope.insert_admission_observation_for_test(
                        &observation_id,
                        if event == EventKind::CodeObserved {
                            "code_present"
                        } else {
                            "config_present"
                        },
                        &domain_id,
                        "fixture",
                        &format!("source-{key}"),
                        1,
                    )?;
                    request.event.trigger_object_id = Some(observation_id);
                }
                envelope.record_admission(request)?;
            }
            Ok(String::new())
        })
        .unwrap()
        .commit_seq
}

#[test]
fn visible_reads_exclude_decisionless_objects_and_apply_maturity_rows() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    insert_subject(&store, "undecided", Sensitivity::Normal, None);
    insert_subject(
        &store,
        "candidate",
        Sensitivity::Normal,
        Some(EventKind::Other),
    );
    insert_subject(
        &store,
        "verified",
        Sensitivity::Normal,
        Some(EventKind::CodeObserved),
    );

    let auto = store.visible_as_of(Surface::AutoInject, 3).unwrap();
    assert_eq!(auto.rows.len(), 1);
    assert_eq!(auto.rows[0].object.object_id, "object-verified");
    assert!(!auto.rows[0].labeled);
    let explicit = store.visible_as_of(Surface::ExplicitSearch, 3).unwrap();
    assert_eq!(
        explicit
            .rows
            .iter()
            .map(|row| (row.object.object_id.as_str(), row.labeled))
            .collect::<Vec<_>>(),
        vec![("object-candidate", true), ("object-verified", false)]
    );
    assert_eq!(
        store
            .known_as_of(3)
            .unwrap()
            .objects
            .iter()
            .filter(|object| object.object_kind == "domain")
            .count(),
        3
    );
}

#[test]
fn dispositions_and_sensitivity_only_reduce_visibility() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    insert_subject(
        &store,
        "stale",
        Sensitivity::Normal,
        Some(EventKind::CodeObserved),
    );
    store
        .commit(intent("mark-stale"), |envelope| {
            envelope.record_admission(subject_request("object-stale", EventKind::MarkStale))?;
            Ok(String::new())
        })
        .unwrap();
    insert_subject(
        &store,
        "sensitive",
        Sensitivity::Sensitive,
        Some(EventKind::CodeObserved),
    );
    insert_subject(
        &store,
        "secret",
        Sensitivity::Secret,
        Some(EventKind::CodeObserved),
    );

    assert!(
        store
            .visible_as_of(Surface::AutoSearch, 4)
            .unwrap()
            .rows
            .is_empty()
    );
    assert_eq!(
        store
            .visible_as_of(Surface::ExplicitSearch, 4)
            .unwrap()
            .rows
            .iter()
            .map(|row| (row.object.object_id.as_str(), row.labeled))
            .collect::<Vec<_>>(),
        vec![("object-sensitive", false), ("object-stale", true)]
    );
}

#[test]
fn taint_sensitivity_floor_applies_to_existing_canonical_objects() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("personal"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "personal-domain".to_string(),
                object_id: "personal-object".to_string(),
                name: "personal".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "personal".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            envelope.record_admission(AdmissionRequest {
                candidate_id: None,
                subject_object_id: Some("personal-object".to_string()),
                source_class: Some(SourceClass::ModelInference),
                taint_class: Some(TaintClass::Personal),
                event: AdmissionEvent {
                    kind: EventKind::Other,
                    trigger_object_id: None,
                    approval_object_id: None,
                    evidence_id: None,
                    reason: "personal".to_string(),
                },
            })?;
            Ok(String::new())
        })
        .unwrap();
    assert!(
        store
            .visible_as_of(Surface::AutoSearch, 1)
            .unwrap()
            .rows
            .is_empty()
    );
    assert_eq!(
        store
            .visible_as_of(Surface::ExplicitSearch, 1)
            .unwrap()
            .rows[0]
            .object
            .object_id,
        "personal-object"
    );
}

#[test]
fn visibility_is_time_travel_safe_across_support_loss() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "timed");
    let mut approved = request("timed");
    approved.source_class = Some(SourceClass::ModelInference);
    approved.taint_class = Some(TaintClass::AssistantInference);
    approved.event.kind = EventKind::Verify;
    approved.event.trigger_object_id = None;
    approved.event.approval_object_id = Some("approval".to_string());
    store
        .commit(intent("timed"), |envelope| {
            envelope.admit_domain_candidate(
                approved,
                AdmissionDomainSpec {
                    domain_id: "domain-timed".to_string(),
                    object_id: "object-timed".to_string(),
                    name: "name-timed".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("timed-revoke"), |envelope| {
            envelope.revoke_approval("approval", "revoked")?;
            Ok(String::new())
        })
        .unwrap();

    assert!(
        store
            .visible_as_of(Surface::AutoInject, 2)
            .unwrap()
            .rows
            .iter()
            .any(|row| row.object.object_id == "object-timed")
    );
    assert!(
        store
            .visible_as_of(Surface::AutoInject, 3)
            .unwrap()
            .rows
            .is_empty()
    );
    assert_eq!(
        store
            .visible_as_of(Surface::ExplicitSearch, 3)
            .unwrap()
            .rows[0]
            .object
            .object_id,
        "object-timed"
    );
}

#[test]
fn every_non_active_disposition_has_the_contracted_surface_row() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    for (key, event) in [
        ("disputed", EventKind::MarkDisputed),
        ("superseded", EventKind::Other),
        ("rejected", EventKind::ExplicitReject),
        ("contradicted", EventKind::Contradict),
        ("quarantined", EventKind::Quarantine),
    ] {
        insert_subject(&store, key, Sensitivity::Normal, Some(event));
    }
    drop(store);
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "UPDATE admission_decisions
             SET disposition='superseded',visibility='explicit_labeled'
             WHERE subject_object_id='object-superseded'",
            [],
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();

    assert!(
        store
            .visible_as_of(Surface::AutoSearch, 5)
            .unwrap()
            .rows
            .is_empty()
    );
    assert_eq!(
        store
            .visible_as_of(Surface::ExplicitSearch, 5)
            .unwrap()
            .rows
            .iter()
            .map(|row| row.object.object_id.as_str())
            .collect::<Vec<_>>(),
        vec!["object-disputed", "object-superseded"]
    );
}

#[test]
fn malformed_stored_policy_and_sensitivity_fail_closed_without_read_error() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    insert_subject(
        &store,
        "bad-policy",
        Sensitivity::Normal,
        Some(EventKind::CodeObserved),
    );
    insert_subject(
        &store,
        "null-sequence",
        Sensitivity::Normal,
        Some(EventKind::CodeObserved),
    );
    drop(store);
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "UPDATE admission_decisions
             SET maturity='future',effective_maturity='future',disposition='future',
                 visibility='future',policy_revision=0
             WHERE subject_object_id='object-bad-policy'",
            [],
        )
        .unwrap();
    connection
        .execute(
            "UPDATE admission_decisions SET commit_seq=NULL
             WHERE subject_object_id='object-null-sequence'",
            [],
        )
        .unwrap();
    connection
        .execute_batch(
            "INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (
                 'object-bad-sensitivity','fixture','domain-null-sequence','fixture',
                 'bad-sensitivity',1,2,'future'
             );
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                 outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'bad-sensitivity-decision','object-bad-sensitivity','fixture',
                 'bad-sensitivity',1,'trusted_local_code','current_code','other','verified','verified',
                 'active','automatic','admit','normal',1,'fixture',2,2
             );
             INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (
                 'object-inconsistent','fixture','domain-null-sequence','fixture',
                 'inconsistent',1,2,'normal'
             );
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                 outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'inconsistent-decision','object-inconsistent','fixture','inconsistent',1,
                 'trusted_local_code','current_code','other','verified','verified','rejected',
                 'automatic','reject','normal',1,'fixture',2,2
             );",
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();

    assert!(
        store
            .visible_as_of(Surface::ExplicitSearch, 2)
            .unwrap()
            .rows
            .is_empty()
    );
}

#[test]
fn rejection_survives_candidate_retention_and_applies_to_re_staged_source() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_in_run(
        &store,
        "run-old-candidate",
        "old-candidate",
        "stable-source",
    );
    let rejected = |candidate_id: &str| AdmissionRequest {
        candidate_id: Some(candidate_id.to_string()),
        subject_object_id: None,
        source_class: Some(SourceClass::UntrustedRepoText),
        taint_class: Some(TaintClass::RepoUntrustedText),
        event: AdmissionEvent {
            kind: EventKind::ExplicitReject,
            trigger_object_id: None,
            approval_object_id: None,
            evidence_id: None,
            reason: "remember rejection".to_string(),
        },
    };
    store
        .commit(intent("remember-rejection"), |envelope| {
            envelope.record_admission(rejected("old-candidate"))?;
            Ok(String::new())
        })
        .unwrap();
    let terminal_at: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap();
    store
        .finish_staging_run(
            "run-old-candidate",
            StagingTerminalState::Completed,
            terminal_at,
        )
        .unwrap();
    assert_eq!(
        store
            .delete_aged_staging_runs(terminal_at + STAGING_RETENTION_MS)
            .unwrap(),
        1
    );
    stage_in_run(
        &store,
        "run-new-candidate",
        "new-candidate",
        "stable-source",
    );
    store
        .commit(intent("remembered-rejection"), |envelope| {
            assert_eq!(
                envelope
                    .record_admission(rejected("new-candidate"))?
                    .disposition
                    .as_str(),
                "rejected"
            );
            Ok(String::new())
        })
        .unwrap();

    // Each candidate carries its own prior, so the re-staged one records a second
    // decision rather than folding into the first. Both are rejections, and the
    // retained first row has lost its purged candidate.
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE source_id='stable-source' AND disposition='rejected'"
        ),
        2
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE source_id='stable-source' AND candidate_id IS NULL"
        ),
        1
    );
}

#[test]
fn source_level_rejection_shadows_a_previously_admitted_object() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_in_run(&store, "run-first", "first", "shared-source");
    let admitted = store
        .commit(intent("admit-first"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-first",
                "code_present",
                "domain-shadowed",
                "repo",
                "shared-source",
                1,
            )?;
            envelope.admit_domain_candidate(
                request("first"),
                AdmissionDomainSpec {
                    domain_id: "domain-shadowed".to_string(),
                    object_id: "object-shadowed".to_string(),
                    name: "name-first".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;
    stage_in_run(&store, "run-second", "second", "shared-source");
    let rejected = store
        .commit(intent("reject-shared"), |envelope| {
            envelope.record_admission(AdmissionRequest {
                candidate_id: Some("second".to_string()),
                subject_object_id: None,
                source_class: Some(SourceClass::TrustedLocalCode),
                taint_class: Some(TaintClass::CurrentCode),
                event: AdmissionEvent {
                    kind: EventKind::ExplicitReject,
                    trigger_object_id: None,
                    approval_object_id: None,
                    evidence_id: None,
                    reason: "reject the shared source".to_string(),
                },
            })?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;

    let reobserved = store
        .commit(intent("observe-shadowed-again"), |envelope| {
            let mut request = subject_request("object-shadowed", EventKind::CodeObserved);
            request.event.trigger_object_id = Some("observation-first".to_string());
            envelope.record_admission(request)?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;

    assert!(
        store
            .visible_as_of(Surface::AutoInject, admitted)
            .unwrap()
            .rows
            .iter()
            .any(|row| row.object.object_id == "object-shadowed")
    );
    assert!(
        store
            .visible_as_of(Surface::AutoInject, rejected)
            .unwrap()
            .rows
            .is_empty()
    );
    assert!(
        store
            .visible_as_of(Surface::ExplicitSearch, rejected)
            .unwrap()
            .rows
            .is_empty()
    );
    assert!(
        store
            .visible_as_of(Surface::AutoInject, reobserved)
            .unwrap()
            .rows
            .is_empty()
    );
    assert!(
        store
            .visible_as_of(Surface::ExplicitSearch, reobserved)
            .unwrap()
            .rows
            .is_empty()
    );
    // Prior selection is per object, so the re-observation records `active` for
    // the object itself. The lineage rejection is what withholds every surface.
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT disposition FROM admission_decisions
             WHERE subject_object_id='object-shadowed'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "active"
    );
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT disposition FROM admission_decisions
             WHERE subject_object_id IS NULL AND source_id='shared-source'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "rejected"
    );
}

#[test]
fn superseded_replacement_serves_only_after_its_own_decision() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "original");
    let admitted = store
        .commit(intent("original"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-original",
                "code_present",
                "domain-original",
                "repo",
                "source-original",
                1,
            )?;
            envelope.admit_domain_candidate(
                request("original"),
                AdmissionDomainSpec {
                    domain_id: "domain-original".to_string(),
                    object_id: "object-original".to_string(),
                    name: "name-original".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;
    let replaced = store
        .commit(intent("replace"), |envelope| {
            envelope.supersede_domain(
                subject_request("object-original", EventKind::Replace),
                AdmissionDomainSpec {
                    domain_id: "domain-successor".to_string(),
                    object_id: "object-successor".to_string(),
                    name: "successor".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;
    let observed = store
        .commit(intent("observe-successor"), |envelope| {
            let mut request = subject_request("object-successor", EventKind::CodeObserved);
            request.event.trigger_object_id = Some("observation-original".to_string());
            envelope.record_admission(request)?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;

    assert!(
        store
            .visible_as_of(Surface::AutoInject, admitted)
            .unwrap()
            .rows
            .iter()
            .any(|row| row.object.object_id == "object-original")
    );
    assert!(
        store
            .visible_as_of(Surface::AutoInject, replaced)
            .unwrap()
            .rows
            .is_empty()
    );
    assert!(
        store
            .visible_as_of(Surface::ExplicitSearch, replaced)
            .unwrap()
            .rows
            .is_empty()
    );
    assert_eq!(
        store
            .visible_as_of(Surface::AutoInject, observed)
            .unwrap()
            .rows
            .iter()
            .map(|row| row.object.object_id.as_str())
            .collect::<Vec<_>>(),
        vec!["object-successor"]
    );
}

#[test]
fn stored_classifications_the_evaluator_forbids_never_serve() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let seq = insert_subject(
        &store,
        "anchor",
        Sensitivity::Normal,
        Some(EventKind::CodeObserved),
    );
    drop(store);
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute_batch(
            "INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (
                 'object-illegal-pair','fixture','domain-anchor','fixture','illegal-pair',1,1,
                 'normal'
             );
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                 outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'illegal-pair-decision','object-illegal-pair','fixture','illegal-pair',1,
                 'untrusted_web','current_code','other','verified','verified','active','automatic','admit',
                 'normal',1,'fixture',1,1
             );
             INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (
                 'object-unknown-source','fixture','domain-anchor','fixture','unknown-source',1,1,
                 'normal'
             );
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                 outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'unknown-source-decision','object-unknown-source','fixture','unknown-source',1,
                 'future_source','current_code','other','verified','verified','active','automatic','admit',
                 'normal',1,'fixture',1,1
             );",
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();

    for surface in [Surface::AutoInject, Surface::ExplicitSearch] {
        assert_eq!(
            store
                .visible_as_of(surface, seq)
                .unwrap()
                .rows
                .iter()
                .map(|row| row.object.object_id.clone())
                .collect::<Vec<_>>(),
            vec!["object-anchor".to_string()]
        );
    }
}

#[test]
fn newer_policy_revision_fails_closed_while_older_still_serves() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let older = insert_subject(
        &store,
        "older-revision",
        Sensitivity::Normal,
        Some(EventKind::CodeObserved),
    );
    let newer = insert_subject(
        &store,
        "newer-revision",
        Sensitivity::Normal,
        Some(EventKind::CodeObserved),
    );
    drop(store);
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute_batch(
            "UPDATE admission_decisions SET policy_revision=0
             WHERE subject_object_id='object-older-revision';
             UPDATE admission_decisions SET policy_revision=2
             WHERE subject_object_id='object-newer-revision';",
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();

    assert_eq!(
        store
            .visible_as_of(Surface::AutoInject, older)
            .unwrap()
            .rows
            .iter()
            .map(|row| row.object.object_id.clone())
            .collect::<Vec<_>>(),
        vec!["object-older-revision".to_string()]
    );
    assert_eq!(
        store
            .visible_as_of(Surface::ExplicitSearch, newer)
            .unwrap()
            .rows
            .iter()
            .map(|row| row.object.object_id.clone())
            .collect::<Vec<_>>(),
        vec!["object-older-revision".to_string()]
    );
}

#[test]
fn governing_decision_sensitivity_hides_an_object_the_registry_calls_normal() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_in_run(&store, "run-plain", "plain", "mixed-source");
    let admitted = store
        .commit(intent("admit-plain"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-plain",
                "code_present",
                "domain-mixed",
                "repo",
                "mixed-source",
                1,
            )?;
            envelope.admit_domain_candidate(
                request("plain"),
                AdmissionDomainSpec {
                    domain_id: "domain-mixed".to_string(),
                    object_id: "object-mixed".to_string(),
                    name: "name-plain".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap();
    store
        .stage_candidate(StagingCandidateSpec {
            extraction_run_id: "run-secret".to_string(),
            candidate_id: "secret".to_string(),
            extractor: "fixture".to_string(),
            source_kind: "repo".to_string(),
            source_id: "mixed-source".to_string(),
            source_revision: 1,
            candidate_kind: "domain".to_string(),
            payload: "name-secret".to_string(),
            provenance: Some(RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: "abc123".to_string(),
            }),
            recorded_at: now,
            lease_expires_at: now + 60_000,
        })
        .unwrap();
    drop(store);
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "UPDATE candidates SET sensitivity_class='secret' WHERE candidate_id='secret'",
            [],
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();
    let governed = store
        .commit(intent("observe-secret"), |envelope| {
            let mut request = request("secret");
            request.event.trigger_object_id = Some("observation-plain".to_string());
            envelope.record_admission(request)?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;

    // The registry row is still `normal`; only the governing decision is secret.
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT sensitivity_class FROM object_registry WHERE object_id='object-mixed'"
        ),
        "normal"
    );
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT sensitivity_class FROM admission_decisions
             WHERE subject_object_id IS NULL AND source_id='mixed-source'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "secret"
    );
    assert!(
        store
            .visible_as_of(Surface::AutoInject, admitted)
            .unwrap()
            .rows
            .iter()
            .any(|row| row.object.object_id == "object-mixed")
    );
    for surface in [Surface::AutoInject, Surface::ExplicitSearch] {
        assert!(
            store
                .visible_as_of(surface, governed)
                .unwrap()
                .rows
                .is_empty(),
            "a secret governing decision must hide the object it governs"
        );
    }
}

#[test]
fn decisions_bound_to_another_source_lineage_never_serve() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let seq = insert_subject(
        &store,
        "anchor",
        Sensitivity::Normal,
        Some(EventKind::CodeObserved),
    );
    drop(store);
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    // A decision naming the anchor object but a foreign source lineage must
    // neither govern it nor satisfy its own-decision gate.
    connection
        .execute_batch(
            "INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                 outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'alien-lineage-decision','object-anchor','fixture','not-the-anchor-source',9,
                 'trusted_local_code','current_code','other','enforced','enforced','active','automatic',
                 'admit','normal',1,'fixture',1,1
             );
             INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (
                 'object-alien-only','fixture','domain-anchor','fixture','alien-only',1,1,'normal'
             );
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                 outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'alien-only-decision','object-alien-only','fixture','some-other-source',1,
                 'trusted_local_code','current_code','other','verified','verified','active','automatic',
                 'admit','normal',1,'fixture',1,1
             );",
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();

    // The anchor still serves from its own correctly-bound decision, and the
    // object whose only decision is foreign never serves at all.
    assert_eq!(
        store
            .visible_as_of(Surface::AutoInject, seq)
            .unwrap()
            .rows
            .iter()
            .map(|row| row.object.object_id.clone())
            .collect::<Vec<_>>(),
        vec!["object-anchor".to_string()]
    );
}

#[test]
fn serving_reads_seek_source_decisions_by_lineage_not_by_null_subject() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    insert_subject(
        &store,
        "planned",
        Sensitivity::Normal,
        Some(EventKind::CodeObserved),
    );
    drop(store);
    let connection = Connection::open_with_flags(
        directory.path().join("kernel.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    // Without a lineage-ordered partial index SQLite seeks `subject_object_id IS
    // NULL` and then scans every source decision once per object.
    let mut statement = connection
        .prepare(
            "EXPLAIN QUERY PLAN
             SELECT a.admission_decision_id,a.commit_seq
             FROM admission_decisions a
             WHERE a.subject_object_id IS NULL
               AND a.source_kind=?1 AND a.source_id=?2 AND a.source_revision=?3
               AND a.commit_seq IS NOT NULL AND a.commit_seq<=?4",
        )
        .unwrap();
    let plan = statement
        .query_map(
            rusqlite::params!["fixture", "source-planned", 1_i64, 1_i64],
            |row| row.get::<_, String>(3),
        )
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();

    assert!(
        plan.iter()
            .any(|step| step.contains("idx_admission_source_latest")),
        "source-level lookup must seek the lineage index: {plan:?}"
    );
    assert!(
        !plan.iter().any(|step| step.contains("SCAN a")),
        "source-level lookup must not scan: {plan:?}"
    );
}

#[test]
fn lineage_rows_that_hide_an_approval_also_strip_its_authority() {
    // Each case seeds a row on the approval's own lineage ('fixture','approval',1)
    // that serving cannot honour. Serving hides the approval on `hidden_on`, and
    // authority reaches the same answer: a hidden approval cannot promote.
    struct Case {
        key: &'static str,
        seed_dependent: bool,
        ledger: &'static str,
        latest: Option<&'static str>,
        hidden_on: Surface,
    }
    for case in [
        Case {
            key: "source-rejection",
            seed_dependent: false,
            // A source-level rejection on the approval's own lineage. Staging cannot
            // produce this row: `validate_provenance` refuses `explicit_user` for both
            // witness kinds, and any other class would drift from the approval's
            // prior. A restored or imported database can still hold it.
            ledger: "INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                         outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                     ) VALUES (
                         'approval-lineage-rejection',NULL,'fixture','approval',1,'explicit_user',
                         'user_explicit','explicit_reject','approved','approved','rejected','review_only',
                         'reject','normal',1,'fixture',1,2
                     );",
            latest: None,
            hidden_on: Surface::ExplicitSearch,
        },
        Case {
            key: "rejected-lineage",
            seed_dependent: false,
            // The ADR is rejected at lineage scope, then records a newer own decision
            // that qualifies on every field. Serving still withholds it, so authority
            // must too.
            ledger: "INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                         visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                     ) VALUES (
                         'approval-a-lineage-reject',NULL,'fixture','approval',1,'explicit_user',
                         'user_explicit','explicit_reject','approved','approved','rejected','review_only',
                         'reject','normal',1,'fixture',1,2
                     );
                     INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                         visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                     ) VALUES (
                         'approval-z-own-later','approval','fixture','approval',1,'explicit_user',
                         'user_explicit','other','approved','approved','active','automatic','admit',
                         'normal',1,'fixture',1,3
                     );",
            latest: Some("approval-z-own-later"),
            hidden_on: Surface::ExplicitSearch,
        },
        Case {
            key: "hidden-approval",
            seed_dependent: false,
            // `explicit_user`/`current_code` is a pairing `source_allows_taint` refuses,
            // so the evaluator cannot have written this row. Every other field is
            // permissive.
            ledger: "INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                         outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                     ) VALUES (
                         'approval-lineage-illegal-pairing',NULL,'fixture','approval',1,'explicit_user',
                         'current_code','code_observed','approved','approved','active','automatic',
                         'admit','normal',1,'fixture',1,2
                     );",
            latest: None,
            hidden_on: Surface::ExplicitSearch,
        },
        Case {
            key: "bad-shape",
            seed_dependent: false,
            // Support can only clamp what history earned, so `candidate` history
            // carrying `verified` support is a shape the evaluator rejects. The pairing
            // is legal and every stored field is permissive, so only the shape marks
            // the row.
            ledger: "INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                         outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                     ) VALUES (
                         'approval-lineage-bad-shape',NULL,'fixture','approval',1,'explicit_user',
                         'user_explicit','approve','candidate','verified','active','automatic',
                         'admit','normal',1,'fixture',1,2
                     );",
            latest: None,
            hidden_on: Surface::ExplicitSearch,
        },
        Case {
            key: "declassified-approval",
            seed_dependent: false,
            // An earlier `sensitive` lineage decision followed by a newer `normal` one.
            // Both rows are otherwise permissive, and the newer one is the latest, so
            // only the history keeps the approval restricted.
            ledger: "INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                         visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                     ) VALUES (
                         'approval-lineage-a-sensitive',NULL,'fixture','approval',1,'explicit_user',
                         'user_explicit','approve','verified','verified','active','automatic',
                         'admit','sensitive',1,'fixture',1,2
                     );
                     INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                         visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                     ) VALUES (
                         'approval-lineage-b-normal',NULL,'fixture','approval',1,'explicit_user',
                         'user_explicit','approve','verified','verified','active','automatic',
                         'admit','normal',1,'fixture',1,3
                     );",
            latest: Some("approval-lineage-b-normal"),
            hidden_on: Surface::AutoInject,
        },
        Case {
            key: "candidate-lineage",
            seed_dependent: false,
            // `visibility_row` derives `explicit_labeled` from candidate support, so this
            // row withholds automatic serving however its `visibility` token reads.
            ledger: "INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                         outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                     ) VALUES (
                         'approval-lineage-candidate',NULL,'fixture','approval',1,'explicit_user',
                         'user_explicit','approve','candidate','candidate','active','automatic',
                         'admit','normal',1,'fixture',1,2
                     );",
            latest: None,
            hidden_on: Surface::AutoInject,
        },
        Case {
            key: "personal-lineage",
            seed_dependent: true,
            // `trusted_local_code`/`personal` is a legal pairing whose `sensitivity_floor`
            // is `sensitive`, so the stored `normal` understates what the row carries.
            // Naming an approval satisfies the support-backing test, leaving the floor
            // as the only restriction this row still carries.
            ledger: "INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                         outcome,sensitivity_class,policy_revision,reason,approval_object_id,
                         commit_seq,decided_at
                     ) VALUES (
                         'approval-lineage-personal',NULL,'fixture','approval',1,'trusted_local_code',
                         'personal','code_observed','verified','verified','active','automatic',
                         'admit','normal',1,'fixture','approval-b',1,2
                     );",
            latest: None,
            hidden_on: Surface::AutoInject,
        },
    ] {
        let directory = tempfile::tempdir().unwrap();
        seed_approval(directory.path());
        if case.seed_dependent {
            seed_dependent_approval(directory.path());
        }
        Connection::open(directory.path().join("kernel.sqlite"))
            .unwrap()
            .execute_batch(case.ledger)
            .unwrap();
        let store = KernelStore::open(directory.path()).unwrap();

        if let Some(latest) = case.latest {
            assert_eq!(
                inspect_text(
                    directory.path(),
                    "SELECT admission_decision_id FROM admission_decisions
                     WHERE source_id='approval'
                     ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
                ),
                latest,
                "{}: the governing rule picks the permissive row",
                case.key
            );
        }
        assert!(
            store
                .visible_as_of(case.hidden_on, 1)
                .unwrap()
                .rows
                .iter()
                .all(|row| row.object.object_id != "approval"),
            "{}: the lineage row must hide the approval on {:?}",
            case.key,
            case.hidden_on
        );

        let candidate = format!("promoted-by-{}", case.key);
        stage(&store, &candidate);
        let mut approved = request(&candidate);
        approved.source_class = Some(SourceClass::ModelInference);
        approved.taint_class = Some(TaintClass::AssistantInference);
        approved.event.kind = EventKind::Verify;
        approved.event.trigger_object_id = None;
        approved.event.approval_object_id = Some("approval".to_string());
        assert_eq!(
            admit(&store, approved, &candidate, &candidate),
            "deny",
            "{}",
            case.key
        );
        assert_eq!(
            inspect(
                directory.path(),
                &format!(
                    "SELECT COUNT(*) FROM object_registry WHERE object_id='object-{candidate}'"
                )
            ),
            0,
            "{}",
            case.key
        );
    }
}

#[test]
fn an_approval_restoring_clamped_support_becomes_the_recorded_authority() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    // An independent root, not a dependent of `approval`: revoking `approval` would
    // invalidate a descendant transitively, so it could not restore anything.
    {
        let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection
            .execute_batch(
                "PRAGMA foreign_keys=ON;
                 INSERT INTO object_registry(
                     object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                     created_commit_seq,sensitivity_class
                 ) VALUES (
                     'approval-c','decision','approval-domain','fixture','approval-c',1,1,'normal'
                 );
                 INSERT INTO decisions(
                     decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                     sensitivity_class
                 ) VALUES ('approval-c-decision','approval-c','adr_accepted',X'7b7d',1,'normal');
                 INSERT INTO admission_decisions(
                     admission_decision_id,subject_object_id,source_kind,source_id,
                     source_revision,source_class,taint_class,event_kind,maturity,
                     effective_maturity,disposition,visibility,outcome,sensitivity_class,
                     policy_revision,reason,elevated_support,commit_seq,decided_at
                 ) VALUES (
                     'approval-c-admission','approval-c','fixture','approval-c',1,'explicit_user',
                     'user_explicit','accepted_adr','approved','approved','active','automatic',
                     'admit','normal',1,'fixture',1,1,1
                 );",
            )
            .unwrap();
    }
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "restored", "code_present", 1, "restored-trigger");

    // Promote the unmaterialized candidate under `approval`, then revoke it so the
    // carried support is clamped.
    let mut promoted = request("restored");
    promoted.event.kind = EventKind::Approve;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval".to_string());
    store
        .commit(intent("restored-promote"), |envelope| {
            let decision = envelope.record_admission(promoted)?;
            assert_eq!(decision.effective_maturity, Maturity::Approved);
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("restored-revoke"), |envelope| {
            envelope.revoke_approval("approval", "withdrawn")?;
            Ok(String::new())
        })
        .unwrap();

    // Materializing with a different valid approval restores Approved, so that
    // approval — not the revoked one — is the recorded authority.
    let mut restored = request("restored");
    restored.event.kind = EventKind::Approve;
    restored.event.trigger_object_id = None;
    restored.event.approval_object_id = Some("approval-c".to_string());
    store
        .commit(intent("restored-materialize"), |envelope| {
            let decision = envelope.admit_domain_candidate(
                restored,
                AdmissionDomainSpec {
                    domain_id: "domain-restored".to_string(),
                    object_id: "object-restored".to_string(),
                    name: "name-restored".to_string(),
                },
            )?;
            assert_eq!(decision.effective_maturity, Maturity::Approved);
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT approval_object_id FROM admission_decisions
             WHERE subject_object_id='object-restored'"
        ),
        "approval-c"
    );

    // So revoking the approval that actually supports it reaches the object. The
    // automatic ceiling for this pair is `Verified`, which is still automatically
    // visible, so the demotion shows in effective maturity rather than visibility.
    store
        .commit(intent("restored-revoke-c"), |envelope| {
            let demoted = envelope.revoke_approval("approval-c", "second withdrawal")?;
            assert_eq!(demoted.len(), 1, "{demoted:?}");
            assert_eq!(demoted[0].effective_maturity, Maturity::Verified);
            assert_eq!(demoted[0].outcome.as_str(), "demote_support");
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='object-restored'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "verified"
    );
    // History is preserved: the object did reach Approved.
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT maturity FROM admission_decisions
             WHERE subject_object_id='object-restored'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "approved"
    );
}

#[test]
fn retiring_a_dependent_releases_approval_capacity() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "released");
    let mut promoted = request("released");
    promoted.source_class = Some(SourceClass::ModelInference);
    promoted.taint_class = Some(TaintClass::AssistantInference);
    promoted.event.kind = EventKind::Verify;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval".to_string());
    assert_eq!(admit(&store, promoted, "released", "promote"), "admit");

    let counted = |root: &std::path::Path| {
        inspect(
            root,
            "SELECT COUNT(DISTINCT a.subject_object_id) FROM admission_decisions a
             JOIN object_registry o ON o.object_id=a.subject_object_id
             WHERE a.approval_object_id='approval' AND a.elevated_support=1
               AND o.invalidated_commit_seq IS NULL",
        )
    };
    assert_eq!(counted(directory.path()), 1);

    // Retiring the dependent must return its slot, matching the fan-out which
    // already skips invalidated objects.
    store
        .commit(intent("retire-dependent"), |envelope| {
            envelope.retire_domain("object-released")?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(counted(directory.path()), 0);
}

#[test]
fn an_approval_needs_standing_of_its_own_not_its_lineage() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    // `borrowed` is an accepted ADR with no decision about itself, sharing a lineage
    // with an approved source-scoped decision. `illegal` has its own governing
    // decision, which pairs a source class the evaluator forbids with `user_explicit`.
    // `weak-adr` has its own decision with `effective_maturity = 'verified'`; its
    // newer lineage decision qualifies on every field.
    connection
        .execute_batch(
            "INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES ('borrowed','decision','approval-domain','fixture','borrowed',1,1,'normal');
             INSERT INTO decisions(
                 decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                 sensitivity_class
             ) VALUES ('borrowed-decision','borrowed','adr_accepted',X'7b7d',1,'normal');
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                 visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'borrowed-lineage',NULL,'fixture','borrowed',1,'explicit_user','user_explicit',
                 'other','approved','approved','active','automatic','admit','normal',1,'fixture',
                 1,1
             );
             INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES ('illegal','decision','approval-domain','fixture','illegal',1,1,'normal');
             INSERT INTO decisions(
                 decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                 sensitivity_class
             ) VALUES ('illegal-decision','illegal','adr_accepted',X'7b7d',1,'normal');
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                 visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'illegal-admission','illegal','fixture','illegal',1,'untrusted_web',
                 'user_explicit','other','approved','approved','active','automatic','admit',
                 'normal',1,'fixture',1,1
             );
             INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES ('weak-adr','decision','approval-domain','fixture','weak-adr',1,1,'normal');
             INSERT INTO decisions(
                 decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                 sensitivity_class
             ) VALUES ('weak-adr-decision','weak-adr','adr_accepted',X'7b7d',1,'normal');
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                 visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'weak-adr-own','weak-adr','fixture','weak-adr',1,'explicit_user','user_explicit',
                 'other','verified','verified','active','automatic','admit','normal',1,'fixture',
                 1,1
             );
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                 visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'weak-adr-zz-lineage',NULL,'fixture','weak-adr',1,'explicit_user',
                 'user_explicit','other','approved','approved','active','automatic','admit',
                 'normal',1,'fixture',1,2
             );",
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT admission_decision_id FROM admission_decisions
             WHERE source_id='weak-adr'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "weak-adr-zz-lineage",
        "the governing rule picks the weak ADR's lineage row"
    );

    for (authority, candidate, domain, object) in [
        (
            "borrowed",
            "borrows-standing",
            "borrowed-domain",
            "borrowed-object",
        ),
        (
            "illegal",
            "illegal-pairing",
            "illegal-domain",
            "illegal-object",
        ),
        ("weak-adr", "leans-on-weak", "weak-domain", "weak-object"),
    ] {
        stage(&store, candidate);
        let mut approved = request(candidate);
        approved.source_class = Some(SourceClass::ModelInference);
        approved.taint_class = Some(TaintClass::AssistantInference);
        approved.event.kind = EventKind::Verify;
        approved.event.trigger_object_id = None;
        approved.event.approval_object_id = Some(authority.to_string());
        store
            .commit(intent(candidate), |envelope| {
                let decision = envelope.admit_domain_candidate(
                    approved,
                    AdmissionDomainSpec {
                        domain_id: domain.to_string(),
                        object_id: object.to_string(),
                        name: format!("name-{candidate}"),
                    },
                )?;
                assert_eq!(decision.outcome.as_str(), "deny", "authority {authority}");
                Ok(String::new())
            })
            .unwrap();
        assert_eq!(
            inspect(
                directory.path(),
                &format!("SELECT COUNT(*) FROM object_registry WHERE object_id='{object}'")
            ),
            0
        );
    }
}

#[test]
fn an_admitted_object_carries_the_class_of_its_trigger_and_the_evidence_behind_it() {
    // The candidate is normal; admission derives its `sensitivity_class` from the
    // triggering observation or cited evidence.
    for (key, classified) in [
        (
            "classified",
            "UPDATE observations SET sensitivity_class='secret'
             WHERE observation_id='observation-classified';",
        ),
        (
            "backed",
            "PRAGMA foreign_keys=ON;
             INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES ('backing-object','evidence','trigger-backed','repo','backing',1,1,'secret');
             INSERT INTO evidence_meta(
                 evidence_id,object_id,artifact_reference,artifact_digest,byte_length,media_type,
                 retention_class,provider_egress_class,redaction_metadata,created_commit_seq,
                 sensitivity_class
             ) VALUES ('backing-1','backing-object','local','digest',1,'text/plain','durable',
                       'local',X'',1,'secret');
             UPDATE observations SET evidence_id='backing-1'
             WHERE observation_id='observation-backed';",
        ),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        stage_with_observation(&store, key, "code_present", 1, &format!("{key}-trigger"));
        let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection.execute_batch(classified).unwrap();
        drop(connection);

        assert_eq!(admit(&store, request(key), key, key), "admit", "{key}");
        // Both the decision and the object it materialized carry the trigger's class, so
        // the admitted content is not exposed below the classification that supported it.
        assert_eq!(
            inspect_text(
                directory.path(),
                &format!(
                    "SELECT sensitivity_class FROM admission_decisions
                     WHERE subject_object_id='object-{key}'"
                )
            ),
            "secret",
            "{key}"
        );
        assert_eq!(
            inspect_text(
                directory.path(),
                &format!(
                    "SELECT sensitivity_class FROM object_registry WHERE object_id='object-{key}'"
                )
            ),
            "secret",
            "{key}"
        );
    }
}

#[test]
fn a_trigger_whose_evidence_is_gone_cannot_admit() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "unbacked", "code_present", 1, "unbacked-trigger");

    // Back the observation with evidence, then invalidate the evidence while leaving
    // the observation live — the state a deletion or purge leaves behind.
    store
        .commit(intent("unbacked-evidence"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "unbacked-ev".to_string(),
                object_id: "unbacked-ev-object".to_string(),
                name: "unbacked ev".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "unbacked-ev".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute_batch(
            "PRAGMA foreign_keys=ON;
             INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES ('ev-object','evidence','trigger-unbacked','repo','ev',1,1,'normal');
             INSERT INTO evidence_meta(
                 evidence_id,object_id,artifact_reference,artifact_digest,byte_length,media_type,
                 retention_class,provider_egress_class,redaction_metadata,created_commit_seq,
                 sensitivity_class
             ) VALUES ('ev-1','ev-object','local','digest',1,'text/plain','durable','local',X'',
                       1,'normal');
             UPDATE observations SET evidence_id='ev-1'
             WHERE observation_id='observation-unbacked';
             UPDATE evidence_meta
             SET invalidated_commit_seq=(SELECT MAX(commit_seq) FROM commit_log)
             WHERE evidence_id='ev-1';",
        )
        .unwrap();
    drop(connection);

    assert_eq!(
        admit(&store, request("unbacked"), "unbacked", "unbacked"),
        "deny"
    );
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id='object-unbacked'"
        ),
        0
    );
}

#[test]
fn a_self_admitting_record_does_not_inherit_a_revoked_approval() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    seed_dependent_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();

    // `approval-b` drew its support from `approval`; revoking the root demotes it.
    store
        .commit(intent("revoke-root-for-self"), |envelope| {
            envelope.revoke_approval("approval", "root withdrawn")?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='approval-b'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "verified"
    );

    // A self-admitting AcceptedAdr must not inherit the revoked approval, or its own
    // root authority would stay hostage to an ancestor it no longer needs.
    store
        .commit(intent("self-admit"), |envelope| {
            let mut self_admit = subject_request("approval-b", EventKind::AcceptedAdr);
            self_admit.source_class = Some(SourceClass::ExplicitUser);
            self_admit.taint_class = Some(TaintClass::UserExplicit);
            let decision = envelope.record_admission(self_admit)?;
            assert_eq!(decision.effective_maturity, Maturity::Approved);
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT COALESCE(approval_object_id,'none') FROM admission_decisions
             WHERE subject_object_id='approval-b'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "none"
    );

    // Having regained root authority on its own, it can grant again.
    stage(&store, "regranted");
    let mut granted = request("regranted");
    granted.source_class = Some(SourceClass::ModelInference);
    granted.taint_class = Some(TaintClass::AssistantInference);
    granted.event.kind = EventKind::Verify;
    granted.event.trigger_object_id = None;
    granted.event.approval_object_id = Some("approval-b".to_string());
    assert_eq!(admit(&store, granted, "regranted", "regranted"), "admit");
}

#[test]
fn a_hidden_approval_is_not_authority() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    // Row-level `automatic` says nothing about sensitivity, so an accepted ADR can
    // be classified beyond every automatic surface and still look eligible.
    connection
        .execute_batch(
            "INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES ('secret-adr','decision','approval-domain','fixture','secret-adr',1,1,
                       'secret');
             INSERT INTO decisions(
                 decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                 sensitivity_class
             ) VALUES ('secret-adr-decision','secret-adr','adr_accepted',X'7b7d',1,'secret');
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                 visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'secret-adr-admission','secret-adr','fixture','secret-adr',1,'explicit_user',
                 'user_explicit','other','approved','approved','active','automatic','admit',
                 'secret',1,'fixture',1,1
             );",
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();
    // The stored row really does claim the automatic surface.
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT visibility||'/'||sensitivity_class FROM admission_decisions
             WHERE subject_object_id='secret-adr'"
        ),
        "automatic/secret"
    );
    // And serving withholds it everywhere.
    assert!(
        store
            .visible_as_of(Surface::ExplicitSearch, 1)
            .unwrap()
            .rows
            .iter()
            .all(|row| row.object.object_id != "secret-adr")
    );

    stage(&store, "blocked-by-secret-authority");
    let mut approved = request("blocked-by-secret-authority");
    approved.source_class = Some(SourceClass::ModelInference);
    approved.taint_class = Some(TaintClass::AssistantInference);
    approved.event.kind = EventKind::Verify;
    approved.event.trigger_object_id = None;
    approved.event.approval_object_id = Some("secret-adr".to_string());
    store
        .commit(intent("blocked-by-secret-authority"), |envelope| {
            let decision = envelope.admit_domain_candidate(
                approved,
                AdmissionDomainSpec {
                    domain_id: "secret-authority-domain".to_string(),
                    object_id: "secret-authority-object".to_string(),
                    name: "name-blocked-by-secret-authority".to_string(),
                },
            )?;
            assert_eq!(decision.outcome.as_str(), "deny");
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id='secret-authority-object'"
        ),
        0
    );
}

#[test]
fn an_own_history_the_evaluator_could_not_have_written_fails_closed_on_every_surface() {
    // Each ledger edit yields a history the evaluator never produces: support above
    // earned history; an own decision no binary reads beside a valid lineage row;
    // an earlier inference-tainted row under a later trusted-code row; a later
    // `normal` row under an earlier `secret` one.
    struct Case {
        key: &'static str,
        ledger: &'static str,
        latest: Option<(&'static str, &'static str)>,
    }
    for case in [
        Case {
            key: "impossible",
            // Support clamps history; it cannot exceed it. Every other field stays valid.
            ledger: "UPDATE admission_decisions SET maturity='candidate',effective_maturity='verified'
                     WHERE subject_object_id='object-impossible';",
            latest: Some((
                "SELECT disposition||'/'||visibility FROM admission_decisions
                 WHERE subject_object_id='object-impossible'",
                "active/automatic",
            )),
        },
        Case {
            key: "unreadable",
            // The object's only own decision becomes uninterpretable, while the
            // lineage gains a valid automatic decision that would otherwise carry it.
            ledger: "UPDATE admission_decisions SET policy_revision=99
                     WHERE subject_object_id='object-unreadable';
                     INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                         visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                     ) VALUES (
                         'unreadable-lineage',NULL,'fixture','source-unreadable',1,'trusted_local_code',
                         'current_code','other','verified','verified','active','automatic','admit',
                         'normal',1,'fixture',1,1
                     );",
            latest: None,
        },
        Case {
            key: "relabelled",
            // `evaluate_admission` refuses any change to a prior decision's source or
            // taint class. The id sorts before the real row, which stays latest.
            ledger: "INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                         visibility,outcome,sensitivity_class,policy_revision,reason,elevated_support,
                         commit_seq,decided_at
                     )
                     SELECT '0-earlier-inference-row',subject_object_id,source_kind,source_id,
                            source_revision,'model_inference','assistant_inference',event_kind,
                            'candidate','candidate',disposition,visibility,outcome,sensitivity_class,
                            policy_revision,reason,elevated_support,commit_seq,decided_at
                     FROM admission_decisions WHERE subject_object_id='object-relabelled';",
            latest: Some((
                "SELECT source_class||'/'||taint_class FROM admission_decisions
                 WHERE subject_object_id='object-relabelled'
                 ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1",
                "trusted_local_code/current_code",
            )),
        },
        Case {
            key: "declassify",
            // The evaluator maxes each decision's sensitivity with its prior's, so no
            // row it writes lowers one.
            ledger: "UPDATE admission_decisions SET sensitivity_class='secret'
                      WHERE subject_object_id='object-declassify';
                     INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                         visibility,outcome,sensitivity_class,policy_revision,reason,elevated_support,
                         commit_seq,decided_at
                     )
                     SELECT 'zz-declassifying-row',subject_object_id,source_kind,source_id,
                            source_revision,source_class,taint_class,event_kind,maturity,
                            effective_maturity,disposition,visibility,outcome,'normal',policy_revision,
                            reason,elevated_support,commit_seq,decided_at
                     FROM admission_decisions WHERE subject_object_id='object-declassify';",
            latest: Some((
                "SELECT sensitivity_class FROM admission_decisions
                 WHERE subject_object_id='object-declassify'
                 ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1",
                "normal",
            )),
        },
    ] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let seq = insert_subject(
            &store,
            case.key,
            Sensitivity::Normal,
            Some(EventKind::CodeObserved),
        );
        drop(store);
        Connection::open(directory.path().join("kernel.sqlite"))
            .unwrap()
            .execute_batch(case.ledger)
            .unwrap();
        let store = KernelStore::open(directory.path()).unwrap();

        // The stored latest row reads as permissive on its own; only history marks it.
        if let Some((sql, expected)) = case.latest {
            assert_eq!(inspect_text(directory.path(), sql), expected, "{}", case.key);
        }
        for surface in Surface::ALL {
            assert!(
                store.visible_as_of(*surface, seq).unwrap().rows.is_empty(),
                "{} must fail closed on {surface:?}",
                case.key
            );
        }
    }
}

#[test]
fn an_object_restriction_survives_a_later_lineage_admission() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_in_run(&store, "run-held", "held", "two-way-source");
    store
        .commit(intent("admit-held"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-held",
                "code_present",
                "domain-held",
                "repo",
                "two-way-source",
                1,
            )?;
            envelope.admit_domain_candidate(
                request("held"),
                AdmissionDomainSpec {
                    domain_id: "domain-held".to_string(),
                    object_id: "object-held".to_string(),
                    name: "name-held".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap();
    let quarantined = store
        .commit(intent("quarantine-held"), |envelope| {
            envelope.record_admission(subject_request("object-held", EventKind::Quarantine))?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;
    // An unrelated candidate on the same lineage is admitted afterwards, so its
    // source-scoped decision is the newest row on that lineage.
    stage_in_run(&store, "run-sibling", "sibling", "two-way-source");
    let sibling = store
        .commit(intent("admit-sibling"), |envelope| {
            let mut request = request("sibling");
            request.event.trigger_object_id = Some("observation-held".to_string());
            envelope.record_admission(request)?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;

    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT disposition||'/'||visibility FROM admission_decisions
             WHERE subject_object_id IS NULL AND source_id='two-way-source'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "active/automatic"
    );
    for seq in [quarantined, sibling] {
        for surface in [Surface::AutoInject, Surface::ExplicitSearch] {
            assert!(
                store
                    .visible_as_of(surface, seq)
                    .unwrap()
                    .rows
                    .iter()
                    .all(|row| row.object.object_id != "object-held"),
                "a quarantined object must not be relaxed by a lineage admission"
            );
        }
    }
}

#[test]
fn a_lineage_rejection_demotes_what_the_rejected_authority_supported() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    // A candidate promoted on the seeded approval's authority.
    stage(&store, "leans-on-approval");
    let mut approved = request("leans-on-approval");
    approved.source_class = Some(SourceClass::ModelInference);
    approved.taint_class = Some(TaintClass::AssistantInference);
    approved.event.kind = EventKind::Verify;
    approved.event.trigger_object_id = None;
    approved.event.approval_object_id = Some("approval".to_string());
    store
        .commit(intent("promote-on-approval"), |envelope| {
            let decision = envelope.admit_domain_candidate(
                approved,
                AdmissionDomainSpec {
                    domain_id: "leaning-domain".to_string(),
                    object_id: "leaning-object".to_string(),
                    name: "name-leans-on-approval".to_string(),
                },
            )?;
            assert_eq!(decision.effective_maturity, Maturity::Verified);
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='leaning-object'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "verified"
    );

    // Reject the approval's own lineage through a candidate, which names no
    // subject. The rejection becomes the approval's governing decision and its
    // classification cannot carry authority, so the approval is unseated.
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap();
    store
        .stage_candidate(StagingCandidateSpec {
            extraction_run_id: "run-reject-lineage".to_string(),
            candidate_id: "reject-lineage".to_string(),
            extractor: "fixture".to_string(),
            source_kind: "fixture".to_string(),
            source_id: "approval".to_string(),
            source_revision: 1,
            candidate_kind: "domain".to_string(),
            payload: "name-reject-lineage".to_string(),
            provenance: Some(RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: "abc123".to_string(),
            }),
            recorded_at: now,
            lease_expires_at: now + 60_000,
        })
        .unwrap();
    store
        .commit(intent("reject-approval-lineage"), |envelope| {
            envelope.record_admission(AdmissionRequest {
                candidate_id: Some("reject-lineage".to_string()),
                subject_object_id: None,
                source_class: Some(SourceClass::TrustedLocalCode),
                taint_class: Some(TaintClass::CurrentCode),
                event: AdmissionEvent {
                    kind: EventKind::ExplicitReject,
                    trigger_object_id: None,
                    approval_object_id: None,
                    evidence_id: None,
                    reason: "reject the approval's lineage".to_string(),
                },
            })?;
            Ok(String::new())
        })
        .unwrap();

    // The approval no longer authorizes anything new.
    stage(&store, "arrives-too-late");
    let mut late = request("arrives-too-late");
    late.source_class = Some(SourceClass::ModelInference);
    late.taint_class = Some(TaintClass::AssistantInference);
    late.event.kind = EventKind::Verify;
    late.event.trigger_object_id = None;
    late.event.approval_object_id = Some("approval".to_string());
    store
        .commit(intent("arrives-too-late"), |envelope| {
            let decision = envelope.admit_domain_candidate(
                late,
                AdmissionDomainSpec {
                    domain_id: "late-domain".to_string(),
                    object_id: "late-object".to_string(),
                    name: "name-arrives-too-late".to_string(),
                },
            )?;
            assert_eq!(decision.outcome.as_str(), "deny");
            Ok(String::new())
        })
        .unwrap();
    drop(store);

    // And what it already supported lost that support in the same commit as the
    // rejection, rather than being left standing on a rejected authority.
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='leaning-object'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "candidate"
    );
}

#[test]
fn a_failed_domain_admission_still_cascades_authority_loss() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    // Something promoted on the seeded approval's authority.
    stage(&store, "rests-on-approval");
    let mut approved = request("rests-on-approval");
    approved.source_class = Some(SourceClass::ModelInference);
    approved.taint_class = Some(TaintClass::AssistantInference);
    approved.event.kind = EventKind::Verify;
    approved.event.trigger_object_id = None;
    approved.event.approval_object_id = Some("approval".to_string());
    store
        .commit(intent("promote-on-approval"), |envelope| {
            envelope.admit_domain_candidate(
                approved,
                AdmissionDomainSpec {
                    domain_id: "resting-domain".to_string(),
                    object_id: "resting-object".to_string(),
                    name: "name-rests-on-approval".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='resting-object'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "verified"
    );

    // A rejection on the approval's lineage that never materializes an object still
    // writes a lineage decision, so it must run the same cascade.
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap();
    store
        .stage_candidate(StagingCandidateSpec {
            extraction_run_id: "run-reject-via-domain".to_string(),
            candidate_id: "reject-via-domain".to_string(),
            extractor: "fixture".to_string(),
            source_kind: "fixture".to_string(),
            source_id: "approval".to_string(),
            source_revision: 1,
            candidate_kind: "domain".to_string(),
            payload: "name-reject-via-domain".to_string(),
            provenance: Some(RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: "abc123".to_string(),
            }),
            recorded_at: now,
            lease_expires_at: now + 60_000,
        })
        .unwrap();
    store
        .commit(intent("reject-via-domain"), |envelope| {
            let decision = envelope.admit_domain_candidate(
                AdmissionRequest {
                    candidate_id: Some("reject-via-domain".to_string()),
                    subject_object_id: None,
                    source_class: Some(SourceClass::TrustedLocalCode),
                    taint_class: Some(TaintClass::CurrentCode),
                    event: AdmissionEvent {
                        kind: EventKind::ExplicitReject,
                        trigger_object_id: None,
                        approval_object_id: None,
                        evidence_id: None,
                        reason: "reject the approval's lineage".to_string(),
                    },
                },
                AdmissionDomainSpec {
                    domain_id: "never-made-domain".to_string(),
                    object_id: "never-made-object".to_string(),
                    name: "name-reject-via-domain".to_string(),
                },
            )?;
            assert_eq!(decision.outcome.as_str(), "reject");
            Ok(String::new())
        })
        .unwrap();
    drop(store);

    // No object was materialized, and the demotion still reached the dependent.
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM object_registry WHERE object_id='never-made-object'"
        ),
        0
    );
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='resting-object'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "candidate"
    );
}

#[test]
fn an_ordinary_lineage_observation_leaves_an_approval_and_its_dependents_alone() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "kept-on-approval");
    let mut approved = request("kept-on-approval");
    approved.source_class = Some(SourceClass::ModelInference);
    approved.taint_class = Some(TaintClass::AssistantInference);
    approved.event.kind = EventKind::Verify;
    approved.event.trigger_object_id = None;
    approved.event.approval_object_id = Some("approval".to_string());
    store
        .commit(intent("promote-kept"), |envelope| {
            envelope.admit_domain_candidate(
                approved,
                AdmissionDomainSpec {
                    domain_id: "kept-domain".to_string(),
                    object_id: "kept-object".to_string(),
                    name: "name-kept-on-approval".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap();

    // A harmless source-scoped observation on the approval's lineage.
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis()
        .try_into()
        .unwrap();
    store
        .stage_candidate(StagingCandidateSpec {
            extraction_run_id: "run-benign".to_string(),
            candidate_id: "benign".to_string(),
            extractor: "fixture".to_string(),
            source_kind: "fixture".to_string(),
            source_id: "approval".to_string(),
            source_revision: 1,
            candidate_kind: "domain".to_string(),
            payload: "name-benign".to_string(),
            provenance: Some(RepositoryProvenance {
                repository_id: "repo".to_string(),
                revision: "abc123".to_string(),
            }),
            recorded_at: now,
            lease_expires_at: now + 60_000,
        })
        .unwrap();
    store
        .commit(intent("benign-lineage-observation"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-benign",
                "code_present",
                "approval-domain",
                "fixture",
                "approval",
                1,
            )?;
            let mut request = request("benign");
            request.event.trigger_object_id = Some("observation-benign".to_string());
            envelope.record_admission(request)?;
            Ok(String::new())
        })
        .unwrap();
    drop(store);

    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT disposition||'/'||visibility FROM admission_decisions
             WHERE subject_object_id IS NULL AND source_id='approval'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "active/automatic"
    );
    // The approval kept its authority, so nothing it supported was demoted.
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='kept-object'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "verified"
    );
}

#[test]
fn a_decision_older_than_its_subject_grants_no_standing() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    insert_subject(
        &store,
        "anchor",
        Sensitivity::Normal,
        Some(EventKind::CodeObserved),
    );
    let seq = insert_subject(&store, "late", Sensitivity::Normal, None);
    drop(store);
    let created: i64 = {
        let connection = Connection::open_with_flags(
            directory.path().join("kernel.sqlite"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        connection
            .query_row(
                "SELECT created_commit_seq FROM object_registry WHERE object_id='object-late'",
                [],
                |row| row.get(0),
            )
            .unwrap()
    };
    assert!(created > 1, "the object must be created after commit 1");
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    // Correct lineage, correct subject, but recorded before the object existed.
    connection
        .execute(
            "INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                 visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'predates-subject','object-late','fixture','source-late',1,'trusted_local_code',
                 'current_code','other','verified','verified','active','automatic','admit',
                 'normal',1,'fixture',1,1
             )",
            [],
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();

    for surface in [Surface::AutoInject, Surface::ExplicitSearch] {
        assert!(
            store
                .visible_as_of(surface, seq)
                .unwrap()
                .rows
                .iter()
                .all(|row| row.object.object_id != "object-late"),
            "a decision older than its subject must not stand in for one"
        );
    }
}

#[test]
fn an_invalidated_approval_still_serves_at_its_own_snapshot() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    let admitted = 1;
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity||'/'||COALESCE(approval_object_id,'NULL')
             FROM admission_decisions WHERE subject_object_id='approval'"
        ),
        "approved/NULL",
        "an accepted decision reaches approved through `admission_ceiling` alone"
    );
    assert!(
        store
            .visible_as_of(Surface::AutoInject, admitted)
            .unwrap()
            .rows
            .iter()
            .any(|row| row.object.object_id == "approval"),
        "a root accepted ADR serves without citing an approval"
    );
    let revoked = store
        .commit(intent("revoke-for-time-travel"), |envelope| {
            envelope.revoke_approval("approval", "withdrawn")?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;

    // Self-authority is a property of the snapshot, not of the latest state, so the
    // earlier read must not change because the ADR was invalidated later.
    assert!(
        store
            .visible_as_of(Surface::AutoInject, admitted)
            .unwrap()
            .rows
            .iter()
            .any(|row| row.object.object_id == "approval"),
        "an ADR invalidated later must still serve at its own snapshot"
    );
    assert!(
        store
            .visible_as_of(Surface::AutoInject, revoked)
            .unwrap()
            .rows
            .iter()
            .all(|row| row.object.object_id != "approval")
    );
}

#[test]
fn a_cyclic_citation_is_denied_and_leaves_both_links_authority_and_visibility_intact() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    seed_dependent_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    let before = store
        .visible_as_of(Surface::AutoInject, 1)
        .unwrap()
        .rows
        .iter()
        .map(|row| row.object.object_id.clone())
        .collect::<Vec<_>>();
    assert_eq!(
        before,
        vec!["approval".to_string(), "approval-b".to_string()]
    );

    // `approval-b` cannot approve `approval`: it derives authority from `approval`,
    // so the citation would create a cycle. The denial records an admission row.
    let denied = store
        .commit(intent("cycle-attempt"), |envelope| {
            let mut cyclic = subject_request("approval", EventKind::Approve);
            cyclic.source_class = Some(SourceClass::ExplicitUser);
            cyclic.taint_class = Some(TaintClass::UserExplicit);
            cyclic.event.approval_object_id = Some("approval-b".to_string());
            let decision = envelope.record_admission(cyclic)?;
            assert_eq!(decision.outcome.as_str(), "deny");
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;

    // That row carries `approved` forward with no approval of its own, because the
    // approval that justified the level lives on the earlier row. Serving must not
    // read the carried level as support the subject never earned.
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT outcome||'/'||effective_maturity||'/'||COALESCE(approval_object_id,'NULL')
             FROM admission_decisions WHERE subject_object_id='approval'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "deny/approved/NULL"
    );
    assert_eq!(
        store
            .visible_as_of(Surface::AutoInject, denied)
            .unwrap()
            .rows
            .iter()
            .map(|row| row.object.object_id.clone())
            .collect::<Vec<_>>(),
        before,
        "a denial must not remove what was visible before it"
    );

    // The denied cyclic citation does not invalidate existing authority.
    stage(&store, "after-cycle");
    let mut granted = request("after-cycle");
    granted.source_class = Some(SourceClass::ModelInference);
    granted.taint_class = Some(TaintClass::AssistantInference);
    granted.event.kind = EventKind::Verify;
    granted.event.trigger_object_id = None;
    granted.event.approval_object_id = Some("approval-b".to_string());
    assert_eq!(
        admit(&store, granted, "after-cycle", "after-cycle"),
        "admit"
    );
}

#[test]
fn a_later_event_does_not_strip_an_adrs_self_earned_support() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    assert!(
        store
            .visible_as_of(Surface::AutoInject, 1)
            .unwrap()
            .rows
            .iter()
            .any(|row| row.object.object_id == "approval")
    );

    // A later ordinary event on the still-live ADR writes a row whose event kind is
    // not `accepted_adr`, while the support it carries remains legitimate.
    let observed = store
        .commit(intent("observe-the-adr"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-adr",
                "code_present",
                "approval-domain",
                "fixture",
                "approval",
                1,
            )?;
            let mut request = subject_request("approval", EventKind::CodeObserved);
            request.source_class = Some(SourceClass::ExplicitUser);
            request.taint_class = Some(TaintClass::UserExplicit);
            request.event.trigger_object_id = Some("observation-adr".to_string());
            envelope.record_admission(request)?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;

    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT event_kind||'/'||effective_maturity||'/'
                    ||COALESCE(approval_object_id,'NULL')
             FROM admission_decisions WHERE subject_object_id='approval'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "code_observed/approved/NULL"
    );
    assert!(
        store
            .visible_as_of(Surface::AutoInject, observed)
            .unwrap()
            .rows
            .iter()
            .any(|row| row.object.object_id == "approval"),
        "an ordinary later event must not strip an ADR's self-earned support"
    );
}

#[test]
fn unbacked_support_above_the_automatic_ceiling_never_serves_whatever_its_outcome() {
    // `model_inference`/`assistant_inference` tops out at `candidate`, so `verified`
    // support is a level the evaluator only reaches on a valid approval, and these
    // rows name none. `admit` is the outcome the observation wrote; a non-granting
    // outcome does not stand in for an approval, and neither does an outcome token
    // this binary cannot read.
    for outcome in ["admit", "deny", "demote_support", "mystery"] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let seq = insert_subject(
            &store,
            "unbacked",
            Sensitivity::Normal,
            Some(EventKind::CodeObserved),
        );
        drop(store);
        let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection
            .execute(
                "UPDATE admission_decisions
                 SET source_class='model_inference',taint_class='assistant_inference',
                     maturity='verified',effective_maturity='verified',
                     disposition='active',visibility='automatic',approval_object_id=NULL,
                     outcome=?1
                 WHERE subject_object_id='object-unbacked'",
                [outcome],
            )
            .unwrap();
        drop(connection);
        let store = KernelStore::open(directory.path()).unwrap();

        assert_eq!(
            inspect_text(
                directory.path(),
                "SELECT disposition||'/'||visibility||'/'||effective_maturity
                 FROM admission_decisions WHERE subject_object_id='object-unbacked'"
            ),
            "active/automatic/verified",
            "outcome {outcome}"
        );
        for surface in [Surface::AutoInject, Surface::ExplicitSearch] {
            assert!(
                store.visible_as_of(surface, seq).unwrap().rows.is_empty(),
                "outcome {outcome} must not buy unbacked support"
            );
        }
    }
}

#[test]
fn only_a_decision_object_holds_its_own_accepted_authority() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    // An `adr_accepted` record on an object the registry does not call a decision.
    // `subject_is_accepted_decision` and the authority predicate both require
    // `object_kind='decision'`, so the writer cannot produce this pair.
    connection
        .execute_batch(
            "PRAGMA foreign_keys=ON;
             INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (
                 'impostor','domain','approval-domain','fixture','impostor',1,1,'normal'
             );
             INSERT INTO decisions(
                 decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                 sensitivity_class
             ) VALUES ('impostor-decision','impostor','adr_accepted',X'7b7d',1,'normal');
             INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                 outcome,sensitivity_class,policy_revision,reason,elevated_support,commit_seq,
                 decided_at
             ) VALUES (
                 'impostor-admission','impostor','fixture','impostor',1,'explicit_user',
                 'user_explicit','accepted_adr','approved','approved','active','automatic',
                 'admit','normal',1,'fixture',1,1,1
             );",
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();

    // `approved` is above the pairing's `verified` automatic ceiling, and only an
    // accepted decision object reaches it without naming an approval.
    for surface in [Surface::AutoInject, Surface::ExplicitSearch] {
        assert!(
            store
                .visible_as_of(surface, 1)
                .unwrap()
                .rows
                .iter()
                .all(|row| row.object.object_id != "impostor"),
            "self-authority belongs to decision objects only"
        );
    }
}

#[test]
fn an_own_restriction_in_history_outranks_a_permissive_lineage_row() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let seq = insert_subject(
        &store,
        "own-strict",
        Sensitivity::Normal,
        Some(EventKind::CodeObserved),
    );
    drop(store);
    // The lineage branch is non-null, so the history fold must rank the own
    // branch higher rather than fall through to it.
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                 visibility,outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
             ) VALUES (
                 'own-strict-lineage-normal',NULL,'fixture','source-own-strict',1,
                 'trusted_local_code','current_code','other','verified','verified','active',
                 'automatic','admit','normal',1,'fixture',1,1
             )",
            [],
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();
    assert!(
        store
            .visible_as_of(Surface::AutoInject, seq)
            .unwrap()
            .rows
            .iter()
            .any(|row| row.object.object_id == "object-own-strict"),
        "with only normal rows on both branches the object serves automatically"
    );
    drop(store);

    // Insert an earlier `secret` own row, id-sorted below the real row, so the
    // latest own decision remains `normal` while history retains the restriction.
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                 visibility,outcome,sensitivity_class,policy_revision,reason,elevated_support,
                 commit_seq,decided_at
             )
             SELECT '0-earlier-secret-row',subject_object_id,source_kind,source_id,
                    source_revision,source_class,taint_class,event_kind,maturity,
                    effective_maturity,disposition,visibility,outcome,'secret',policy_revision,
                    reason,elevated_support,commit_seq,decided_at
             FROM admission_decisions WHERE subject_object_id='object-own-strict'",
            [],
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();

    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT sensitivity_class FROM admission_decisions
             WHERE subject_object_id='object-own-strict'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "normal"
    );
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT sensitivity_class FROM admission_decisions
             WHERE subject_object_id IS NULL AND source_id='source-own-strict'"
        ),
        "normal"
    );
    for surface in [
        Surface::AutoInject,
        Surface::AutoSearch,
        Surface::ExplicitSearch,
    ] {
        assert!(
            store
                .visible_as_of(surface, seq)
                .unwrap()
                .rows
                .iter()
                .all(|row| row.object.object_id != "object-own-strict"),
            "a permissive lineage row must not outrank a stricter own-object history"
        );
    }
}

#[test]
fn revocation_demotes_descendants_reached_through_a_deferred_dependent() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    seed_dependent_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();

    // `approval-b` (cited by `approval`) promotes a third subject at the current
    // policy revision: an authority chain approval -> approval-b -> object-leaf.
    stage(&store, "leaf");
    let mut promoted = request("leaf");
    promoted.source_class = Some(SourceClass::ModelInference);
    promoted.taint_class = Some(TaintClass::AssistantInference);
    promoted.event.kind = EventKind::Verify;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval-b".to_string());
    assert_eq!(admit(&store, promoted, "leaf", "leaf"), "admit");
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='object-leaf' ORDER BY commit_seq DESC LIMIT 1"
        ),
        "verified"
    );

    // Age only the middle link into a superseded policy revision, so the walk must
    // defer it rather than rewrite it.
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute(
            "UPDATE admission_decisions SET policy_revision=policy_revision+1
             WHERE subject_object_id='approval-b'",
            [],
        )
        .unwrap();
    drop(connection);

    store
        .commit(intent("revoke-through-deferred"), |envelope| {
            let decisions = envelope.revoke_approval("approval", "root authority withdrawn")?;
            assert_eq!(
                decisions.len(),
                1,
                "exactly the leaf below the deferred link is demoted: {decisions:?}"
            );
            Ok(String::new())
        })
        .unwrap();

    let payload = inspect_text(
        directory.path(),
        "SELECT CAST(payload AS TEXT) FROM change_event WHERE change_kind='approval_revoke'",
    );
    let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
    assert_eq!(payload["audit"]["deferred"], 1, "{payload}");
    assert_eq!(payload["audit"]["demoted"], 1, "{payload}");

    // The leaf's latest decision is the revocation, so it no longer serves with the
    // support the revoked root once granted.
    let (kind, effective): (String, String) = Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT event_kind,effective_maturity FROM admission_decisions
             WHERE subject_object_id='object-leaf' ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(kind, "approval_revoked");
    assert_ne!(effective, "verified");
    // The deferred link itself was left for re-evaluation rather than rewritten.
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT event_kind FROM admission_decisions
             WHERE subject_object_id='approval-b' ORDER BY commit_seq DESC LIMIT 1"
        ),
        "approve"
    );
    let tip = store.tip().unwrap();
    let served = store.visible_as_of(Surface::AutoInject, tip).unwrap();
    assert!(
        !served
            .rows
            .iter()
            .any(|row| row.object.object_id == "object-leaf"),
        "a descendant of the revoked root is still served on the elevated surface"
    );
}

#[test]
fn a_new_candidate_id_cannot_reset_a_lineage_rejection() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    // Two candidates from the same source lineage, staged in separate runs.
    stage_in_run(&store, "run-first", "first", "shared-source");
    stage_in_run(&store, "run-second", "second", "shared-source");

    // The lineage is rejected through the first candidate.
    store
        .commit(intent("reject-first"), |envelope| {
            envelope.record_admission(AdmissionRequest {
                candidate_id: Some("first".to_string()),
                subject_object_id: None,
                source_class: Some(SourceClass::TrustedLocalCode),
                taint_class: Some(TaintClass::CurrentCode),
                event: AdmissionEvent {
                    kind: EventKind::ExplicitReject,
                    trigger_object_id: None,
                    approval_object_id: None,
                    evidence_id: None,
                    reason: "source rejected".to_string(),
                },
            })?;
            Ok(String::new())
        })
        .unwrap();

    // The second candidate carries the same lineage, so its prior is that
    // rejection and an automatic admission cannot relax it.
    assert_eq!(admit(&store, request("second"), "second", "second"), "deny");
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT disposition FROM admission_decisions
             WHERE candidate_ref='second' ORDER BY commit_seq DESC LIMIT 1"
        ),
        "rejected"
    );
    // The lineage's governing decision is still a rejection, so nothing on it serves.
    let tip = store.tip().unwrap();
    let served = store.visible_as_of(Surface::ExplicitSearch, tip).unwrap();
    assert!(
        !served
            .rows
            .iter()
            .any(|row| row.object.object_id == "object-second"),
        "a rejected lineage served its next candidate: {served:?}"
    );
}

#[test]
fn revoking_an_approval_demotes_the_source_scoped_promotion_and_the_candidate_it_covered() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "lineage", "code_present", 1, "lineage-trigger");

    // The approval promotes the candidate while it is still unmaterialized, so the
    // promotion is a source-scoped row with no subject that governs the lineage.
    let mut approved = request("lineage");
    approved.event.kind = EventKind::Approve;
    approved.event.trigger_object_id = None;
    approved.event.approval_object_id = Some("approval".to_string());
    store
        .commit(intent("promote-lineage"), |envelope| {
            let decision = envelope.record_admission(approved)?;
            assert_eq!(decision.effective_maturity, Maturity::Approved);
            Ok(String::new())
        })
        .unwrap();

    store
        .commit(intent("revoke-lineage"), |envelope| {
            let decisions = envelope.revoke_approval("approval", "authority withdrawn")?;
            assert_eq!(decisions.len(), 1, "the source-scoped row is a dependent");
            assert_eq!(decisions[0].outcome, kernel::Outcome::DemoteSupport);
            Ok(String::new())
        })
        .unwrap();

    // The lineage's governing decision is now the revocation, with the support
    // clamped to what the classification earns on its own. It is recorded on
    // the lineage, not the candidate, so it names no candidate.
    let (kind, effective, candidate_ref): (String, String, Option<String>) =
        Connection::open(directory.path().join("kernel.sqlite"))
            .unwrap()
            .query_row(
                "SELECT event_kind,effective_maturity,candidate_ref FROM admission_decisions
             WHERE subject_object_id IS NULL
               AND source_kind='repo' AND source_id='source-lineage' AND source_revision=1
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
    assert_eq!(kind, "approval_revoked");
    assert_ne!(effective, "approved");
    assert_eq!(candidate_ref, None);
    let payload = inspect_text(
        directory.path(),
        "SELECT CAST(payload AS TEXT) FROM change_event WHERE change_kind='approval_revoke'",
    );
    let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
    assert_eq!(payload["audit"]["demoted"], 1, "{payload}");

    // Materialization preserves historical maturity and caps effective maturity at the automatic ceiling after revocation.
    store
        .commit(intent("materialize-lineage"), |envelope| {
            let decision = envelope.admit_domain_candidate(
                request("lineage"),
                AdmissionDomainSpec {
                    domain_id: "domain-lineage".to_string(),
                    object_id: "object-lineage".to_string(),
                    name: "name-lineage".to_string(),
                },
            )?;
            assert_eq!(decision.historical_maturity, Maturity::Approved);
            assert_eq!(decision.effective_maturity, Maturity::Verified);
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='object-lineage'"
        ),
        "verified"
    );
}

/// An unmaterialized candidate's elevated decision cites the approval through
/// its lineage, so it occupies the same capacity an object dependent does.
fn approved_lineage_request(candidate_id: &str) -> AdmissionRequest {
    let mut approved = request(candidate_id);
    approved.event.kind = EventKind::Approve;
    approved.event.trigger_object_id = None;
    approved.event.approval_object_id = Some("approval".to_string());
    approved
}

#[test]
fn staged_lineage_dependents_consume_approval_capacity() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    for lineage in 0..1_024 {
        stage_in_run(
            &store,
            &format!("run-{lineage:04}"),
            &format!("lineage-{lineage:04}"),
            &format!("lineage-source-{lineage:04}"),
        );
    }
    drop(store);
    {
        let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        // Source-scoped rows: a candidate but no subject, elevated by the approval.
        let mut admission = connection
            .prepare(
                "INSERT INTO admission_decisions(
                     admission_decision_id,candidate_id,candidate_ref,source_kind,source_id,
                     source_revision,source_class,taint_class,event_kind,maturity,effective_maturity,
                     disposition,visibility,outcome,sensitivity_class,policy_revision,reason,
                     approval_object_id,elevated_support,commit_seq,decided_at
                 ) VALUES (?1,?2,?2,'repo',?3,1,'trusted_local_code','current_code',
                           'approve','approved','approved','active','explicit_labeled','promote',
                           'normal',1,'fixture','approval',1,1,1)",
            )
            .unwrap();
        for lineage in 0..1_024 {
            admission
                .execute([
                    format!("admission-{lineage:04}").as_str(),
                    format!("lineage-{lineage:04}").as_str(),
                    format!("lineage-source-{lineage:04}").as_str(),
                ])
                .unwrap();
        }
    }
    let store = KernelStore::open(directory.path()).unwrap();

    // The 1,025th lineage is refused at admission time, not discovered at
    // revocation time.
    stage(&store, "overflow");
    let error = store
        .commit(intent("overflow"), |envelope| {
            envelope.record_admission(approved_lineage_request("overflow"))?;
            Ok(String::new())
        })
        .unwrap_err();
    assert_eq!(error, KernelError::AdmissionPolicy);
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions WHERE candidate_ref='overflow'"
        ),
        0
    );

    // A repeat decision on an existing lineage dependent is not a new dependent.
    store
        .commit(intent("repeat-lineage"), |envelope| {
            envelope.record_admission(approved_lineage_request("lineage-0000"))?;
            Ok(String::new())
        })
        .unwrap();

    store
        .commit(intent("revoke-at-lineage-capacity"), |envelope| {
            let decisions = envelope.revoke_approval("approval", "withdrawn at capacity")?;
            assert_eq!(decisions.len(), 1_024);
            Ok(String::new())
        })
        .unwrap();
}

#[test]
fn revocation_demotes_a_lineage_whose_run_has_since_ended() {
    for end in [
        RunEnd::Terminal(StagingTerminalState::Failed),
        RunEnd::Terminal(StagingTerminalState::Canceled),
        RunEnd::LeaseExpiry,
    ] {
        let directory = tempfile::tempdir().unwrap();
        seed_approval(directory.path());
        let store = KernelStore::open(directory.path()).unwrap();
        stage_with_observation(&store, "ended", "code_present", 1, "ended-trigger");
        store
            .commit(intent("promote-ended"), |envelope| {
                let decision = envelope.record_admission(approved_lineage_request("ended"))?;
                assert_eq!(decision.effective_maturity, Maturity::Approved, "{end:?}");
                Ok(String::new())
            })
            .unwrap();
        match end {
            RunEnd::Terminal(terminal) => {
                store
                    .finish_staging_run("run-ended", terminal, now_ms() + 1_000)
                    .unwrap();
            }
            RunEnd::LeaseExpiry => {
                assert_eq!(
                    store
                        .abandon_expired_staging_runs(now_ms() + 120_000)
                        .unwrap(),
                    1,
                    "{end:?}"
                );
            }
        }

        // The run's lifecycle is not the approval's: support already recorded
        // for the lineage is withdrawn whatever became of the staging run.
        store
            .commit(intent("revoke-ended"), |envelope| {
                let decisions = envelope.revoke_approval("approval", "authority withdrawn")?;
                assert_eq!(decisions.len(), 1, "{end:?}");
                assert_eq!(
                    decisions[0].outcome,
                    kernel::Outcome::DemoteSupport,
                    "{end:?}"
                );
                Ok(String::new())
            })
            .unwrap();
        assert_eq!(
            inspect_text(
                directory.path(),
                "SELECT event_kind FROM admission_decisions
                 WHERE subject_object_id IS NULL
                   AND source_kind='repo' AND source_id='source-ended' AND source_revision=1
                 ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
            ),
            "approval_revoked",
            "{end:?}"
        );
        // The ended candidate itself still cannot be admitted.
        let error = store
            .commit(intent("admit-ended"), |envelope| {
                envelope.admit_domain_candidate(
                    request("ended"),
                    AdmissionDomainSpec {
                        domain_id: "domain-ended".to_string(),
                        object_id: "object-ended".to_string(),
                        name: "name-ended".to_string(),
                    },
                )?;
                Ok(String::new())
            })
            .unwrap_err();
        assert!(matches!(error, KernelError::NotFound), "{end:?}: {error:?}");
    }
}

#[test]
fn a_materializing_decision_is_not_cached_as_its_lineage_prior() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    let supported = |candidate_id: &str| {
        let mut approved = request(candidate_id);
        approved.source_class = Some(SourceClass::ModelInference);
        approved.taint_class = Some(TaintClass::AssistantInference);
        approved.event.kind = EventKind::Verify;
        approved.event.trigger_object_id = None;
        approved.event.approval_object_id = Some("approval".to_string());
        approved
    };
    let unsupported = |candidate_id: &str| {
        let mut plain = supported(candidate_id);
        plain.event.approval_object_id = None;
        plain
    };
    let spec = |candidate_id: &str| AdmissionDomainSpec {
        domain_id: format!("domain-{candidate_id}"),
        object_id: format!("object-{candidate_id}"),
        name: format!("name-{candidate_id}"),
    };

    // Baseline: the second candidate of a lineage decided in its own transaction
    // finds no source-scoped prior, so it earns only what it brings itself.
    stage_in_run(&store, "run-apart-first", "apart-first", "apart-source");
    stage_in_run(&store, "run-apart-second", "apart-second", "apart-source");
    store
        .commit(intent("apart-first"), |envelope| {
            let first =
                envelope.admit_domain_candidate(supported("apart-first"), spec("apart-first"))?;
            assert_eq!(first.effective_maturity, Maturity::Verified);
            Ok(String::new())
        })
        .unwrap();
    let apart = std::cell::RefCell::new(None);
    store
        .commit(intent("apart-second"), |envelope| {
            let second = envelope
                .admit_domain_candidate(unsupported("apart-second"), spec("apart-second"))?;
            *apart.borrow_mut() = Some((second.outcome, second.effective_maturity));
            Ok(String::new())
        })
        .unwrap();
    let apart = apart.into_inner().unwrap();
    assert_ne!(apart.1, Maturity::Verified);

    // The same pair admitted in one envelope must reach the same answer: the
    // first object's decision is that object's prior, not the lineage's.
    stage_in_run(
        &store,
        "run-together-first",
        "together-first",
        "together-source",
    );
    stage_in_run(
        &store,
        "run-together-second",
        "together-second",
        "together-source",
    );
    store
        .commit(intent("together"), |envelope| {
            let first = envelope
                .admit_domain_candidate(supported("together-first"), spec("together-first"))?;
            assert_eq!(first.effective_maturity, Maturity::Verified);
            let second = envelope
                .admit_domain_candidate(unsupported("together-second"), spec("together-second"))?;
            assert_eq!((second.outcome, second.effective_maturity), apart);
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        inspect(
            directory.path(),
            "SELECT COUNT(*) FROM admission_decisions
             WHERE candidate_ref IN ('apart-second','together-second')
               AND approval_object_id IS NOT NULL"
        ),
        0
    );
}

#[test]
fn revocation_demotes_a_lineage_whose_candidate_the_sweep_removed() {
    use kernel::{STAGING_RETENTION_MS, StagingTerminalState};

    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "swept", "code_present", 1, "swept-trigger");
    store
        .commit(intent("promote-swept"), |envelope| {
            let decision = envelope.record_admission(approved_lineage_request("swept"))?;
            assert_eq!(decision.effective_maturity, Maturity::Approved);
            Ok(String::new())
        })
        .unwrap();

    // The run completes and ages out; the sweep deletes the candidate row, which
    // clears the decision's `candidate_id` and leaves the rest of the row durable.
    let finished_at = now_ms() + 1_000;
    store
        .finish_staging_run("run-swept", StagingTerminalState::Completed, finished_at)
        .unwrap();
    assert_eq!(
        store
            .run_staging_maintenance(finished_at + STAGING_RETENTION_MS)
            .unwrap()
            .deleted_runs,
        1
    );
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    let (candidates, candidate_id, candidate_ref): (i64, Option<String>, Option<String>) =
        connection
            .query_row(
                "SELECT (SELECT COUNT(*) FROM candidates),
                        (SELECT candidate_id FROM admission_decisions WHERE event_kind='approve'),
                        (SELECT candidate_ref FROM admission_decisions WHERE event_kind='approve')",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
    assert_eq!(
        (candidates, candidate_id, candidate_ref.as_deref()),
        (0, None, Some("swept"))
    );

    // The approval's support for the lineage is withdrawn all the same.
    store
        .commit(intent("revoke-swept"), |envelope| {
            let decisions = envelope.revoke_approval("approval", "authority withdrawn")?;
            assert_eq!(decisions.len(), 1, "the swept lineage is still a dependent");
            assert_eq!(decisions[0].outcome, kernel::Outcome::DemoteSupport);
            Ok(String::new())
        })
        .unwrap();
    let (kind, effective, elevated): (String, String, bool) = connection
        .query_row(
            "SELECT event_kind,effective_maturity,elevated_support FROM admission_decisions
             WHERE subject_object_id IS NULL
               AND source_kind='repo' AND source_id='source-swept' AND source_revision=1
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(kind, "approval_revoked");
    assert_ne!(effective, "approved");
    assert!(
        !elevated,
        "the revocation row derives nothing from the approval"
    );

    // A later candidate on the lineage inherits the withdrawal, not the approval.
    stage_in_run(&store, "run-later", "later", "source-swept");
    let outcome = admit(&store, request("later"), "later", "later");
    let later: (String, bool) = connection
        .query_row(
            "SELECT effective_maturity,elevated_support FROM admission_decisions
             WHERE candidate_ref='later' ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_ne!(later.0, "approved", "{outcome}");
    assert!(!later.1, "{outcome}");
}

/// Seeds, under `approval`, five intermediate approvals of a thousand objects
/// each, plus a deeper approval `zz-deep` hanging off `mid-0` and a leaf below
/// it: 5,007 dependents, more than one revocation may demote, spread so no
/// single approval exceeds its own dependent cap. The walk pops `mid-0` last,
/// so the cap is already reached when it meets `zz-deep`.
fn seed_wide_authority_tree(root: &std::path::Path) {
    let connection = Connection::open(root.join("kernel.sqlite")).unwrap();
    connection.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
    let mut approval_object = connection
        .prepare(
            "INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (?1,'decision','approval-domain','fixture',?1,1,1,'normal')",
        )
        .unwrap();
    let mut accepted = connection
        .prepare(
            "INSERT INTO decisions(
                 decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                 sensitivity_class
             ) VALUES (?1||'-decision',?1,'adr_accepted',X'7b7d',1,'normal')",
        )
        .unwrap();
    let mut approval_admission = connection
        .prepare(
            "INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                 visibility,outcome,sensitivity_class,policy_revision,reason,
                 approval_object_id,elevated_support,commit_seq,decided_at
             ) VALUES (?1||'-admission',?1,'fixture',?1,1,'explicit_user','user_explicit',
                       'approve','approved','approved','active','automatic','admit','normal',
                       1,'fixture',?2,1,1,1)",
        )
        .unwrap();
    let mut domain_object = connection
        .prepare(
            "INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (?1,'domain','approval-domain','fixture',?1,1,1,'normal')",
        )
        .unwrap();
    let mut domain_admission = connection
        .prepare(
            "INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                 visibility,outcome,sensitivity_class,policy_revision,reason,
                 approval_object_id,elevated_support,commit_seq,decided_at
             ) VALUES (?1||'-admission',?1,'fixture',?1,1,'model_inference',
                       'assistant_inference','verify','verified','verified','active',
                       'explicit_labeled','promote','normal',1,'fixture',?2,1,1,1)",
        )
        .unwrap();
    for mid in 0..5 {
        let approval = format!("mid-{mid}");
        approval_object.execute([approval.as_str()]).unwrap();
        accepted.execute([approval.as_str()]).unwrap();
        approval_admission
            .execute([approval.as_str(), "approval"])
            .unwrap();
        for dependent in 0..1_000 {
            let subject = format!("mid-{mid}-dependent-{dependent:04}");
            domain_object.execute([subject.as_str()]).unwrap();
            domain_admission
                .execute([subject.as_str(), approval.as_str()])
                .unwrap();
        }
    }
    approval_object.execute(["zz-deep"]).unwrap();
    accepted.execute(["zz-deep"]).unwrap();
    approval_admission.execute(["zz-deep", "mid-0"]).unwrap();
    domain_object.execute(["zz-deep-leaf"]).unwrap();
    domain_admission
        .execute(["zz-deep-leaf", "zz-deep"])
        .unwrap();
}

#[test]
fn a_revocation_past_the_demotion_cap_traverses_deferred_approvals_and_stops_serving_them() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    seed_wide_authority_tree(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();

    // Before the revocation every dependent serves on the labeled surface.
    let tip = store.tip().unwrap();
    let served = store.visible_as_of(Surface::ExplicitSearch, tip).unwrap();
    let served_ids = |served: &kernel::VisibleAsOf| -> std::collections::BTreeSet<String> {
        served
            .rows
            .iter()
            .map(|row| row.object.object_id.clone())
            .collect()
    };
    let before = served_ids(&served);
    assert!(before.contains("zz-deep-leaf"));
    assert!(before.contains("mid-0-dependent-0999"));
    assert!(before.contains("mid-4-dependent-0000"));

    store
        .commit(intent("revoke-root-at-cap"), |envelope| {
            let decisions = envelope.revoke_approval("approval", "root authority withdrawn")?;
            // The cap holds: exactly 4,096 rows are rewritten.
            assert_eq!(decisions.len(), 4_096, "{}", decisions.len());
            Ok(String::new())
        })
        .unwrap();
    // 4,096 of the 5,007 dependents are demoted. The rest are deferred, and the
    // leaf is among them: the cap deferred `zz-deep` but the walk still passed
    // through it, so the audit counts every row the revocation left elevated
    // rather than losing the ones below a deferred approval.
    let payload = inspect_text(
        directory.path(),
        "SELECT CAST(payload AS TEXT) FROM change_event WHERE change_kind='approval_revoke'",
    );
    let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
    assert_eq!(payload["audit"]["demoted"], 4_096, "{payload}");
    assert_eq!(payload["audit"]["deferred"], 5_007 - 4_096, "{payload}");
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT visibility FROM admission_decisions
             WHERE subject_object_id='zz-deep-leaf'
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
        ),
        "explicit_labeled",
        "a deferred row is left for later, not rewritten past the cap"
    );

    // A demoted dependent was rewritten to the support its own classification
    // earns, which still serves labeled. A deferred one was not rewritten, yet
    // it serves no better: its approval's chain is read at serving time, no
    // longer reaches a live root, and so grants nothing; without that grant its
    // stored support is one the evaluator could not have produced, and the row
    // is audit-only until the cascade's follow-up rewrites it.
    let tip = store.tip().unwrap();
    let served = store.visible_as_of(Surface::ExplicitSearch, tip).unwrap();
    let after = served_ids(&served);
    assert!(
        after.contains("mid-4-dependent-0000"),
        "a demoted row still serves labeled"
    );
    assert!(served.rows.iter().any(|row| {
        row.object.object_id == "mid-4-dependent-0000"
            && row.visibility == kernel::SurfaceVisibility::Labeled
    }));
    for deferred in ["zz-deep-leaf", "mid-0-dependent-0999"] {
        assert!(
            !after.contains(deferred),
            "{deferred} kept serving on an approval the revocation left unrewritten"
        );
    }
    // What left the served set is exactly the deferred object rows (909 under
    // `mid-0`, plus the leaf) and the revoked root itself. Every demoted row
    // stayed, labeled. The approvals stay too, `zz-deep` included: an accepted
    // decision object serves on its own accepted standing, and what it lost is
    // the authority to grant, which `validate_approval` reads from the chain.
    let gone: std::collections::BTreeSet<&String> = before.difference(&after).collect();
    assert_eq!(gone.len(), 909 + 1 + 1, "{gone:?}");
    assert!(gone.contains(&"approval".to_string()));
    assert!(gone.contains(&"zz-deep-leaf".to_string()));
    assert!(
        gone.iter()
            .filter(|id| id.starts_with("mid-0-dependent-"))
            .count()
            == 909
    );
    // The historical view at the earlier tip is unchanged: authority is read as
    // of the snapshot, not the present.
    let historical = served_ids(
        &store
            .visible_as_of(Surface::ExplicitSearch, tip - 1)
            .unwrap(),
    );
    assert_eq!(historical, before);
}

/// Seeds an accepted decision object `object_id` on lineage `(repo, source_id, 1)`
/// whose own decision has approval-grade standing without citing any approval.
fn seed_self_standing_bearer(connection: &Connection, object_id: &str, source_id: &str) {
    connection
        .execute(
            "INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES (?1,'decision','approval-domain','repo',?2,1,1,'normal')",
            params![object_id, source_id],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO decisions(
                 decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                 sensitivity_class
             ) VALUES (?1||'-decision',?1,'adr_accepted',X'7b7d',1,'normal')",
            [object_id],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO admission_decisions(
                 admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                 source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                 visibility,outcome,sensitivity_class,policy_revision,reason,elevated_support,
                 commit_seq,decided_at
             ) VALUES (?1||'-admission',?1,'repo',?2,1,'explicit_user','user_explicit',
                       'accepted_adr','approved','approved','active','automatic','admit',
                       'normal',1,'fixture',0,1,1)",
            params![object_id, source_id],
        )
        .unwrap();
}

#[test]
fn an_accepted_decision_grants_nothing_once_its_lineage_approval_is_gone() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    {
        let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        // `bearer` stands on its own accepted decision, but its lineage's
        // governing decision is a source-scoped promotion that holds elevated
        // support only through `approval`.
        seed_self_standing_bearer(&connection, "bearer", "promoted-lineage");
        connection
            .execute(
                "INSERT INTO admission_decisions(
                     admission_decision_id,candidate_ref,source_kind,source_id,source_revision,
                     source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                     visibility,outcome,sensitivity_class,policy_revision,reason,
                     approval_object_id,elevated_support,commit_seq,decided_at
                 ) VALUES ('lineage-promotion','swept','repo','promoted-lineage',1,
                           'model_inference','assistant_inference','verify','verified','verified',
                           'active','automatic','promote','normal',1,'fixture','approval',1,1,1)",
                [],
            )
            .unwrap();
    }
    let store = KernelStore::open(directory.path()).unwrap();
    let cite_bearer = |candidate_id: &str| {
        let mut request = request(candidate_id);
        request.source_class = Some(SourceClass::ModelInference);
        request.taint_class = Some(TaintClass::AssistantInference);
        request.event.kind = EventKind::Verify;
        request.event.trigger_object_id = None;
        request.event.approval_object_id = Some("bearer".to_string());
        request
    };

    // While `approval` is live the bearer's authority chain is intact and it
    // lifts a candidate above the automatic ceiling.
    stage(&store, "before");
    assert_eq!(
        admit(&store, cite_bearer("before"), "before", "before"),
        "admit"
    );
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT effective_maturity FROM admission_decisions
             WHERE subject_object_id='object-before'"
        ),
        "verified"
    );

    // The root is revoked, but the lineage promotion is left unrewritten, as a
    // cascade past its cap leaves it. The bearer's own row cites nothing; only
    // the lineage row ties it to the revoked root.
    let tip = store.tip().unwrap();
    Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE object_registry SET invalidated_commit_seq=?1 WHERE object_id='approval'",
            [tip],
        )
        .unwrap();
    stage(&store, "after");
    let outcome = admit(&store, cite_bearer("after"), "after", "after");
    let (effective, elevated): (String, bool) =
        Connection::open(directory.path().join("kernel.sqlite"))
            .unwrap()
            .query_row(
                "SELECT effective_maturity,elevated_support FROM admission_decisions
                 WHERE candidate_ref='after'
                 ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
    assert_ne!(
        effective, "verified",
        "the bearer still granted support ({outcome})"
    );
    assert!(!elevated, "{outcome}");
}

#[test]
fn the_lineage_bearer_bound_is_enforced_where_authority_is_granted_not_withdrawn() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    {
        let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        // The lineage carries exactly the bound in qualifying bearers, plus one
        // more accepted decision object that holds no approval-grade standing.
        for bearer in 0..64 {
            seed_self_standing_bearer(&connection, &format!("bearer-{bearer:02}"), "crowded");
        }
        connection
            .execute_batch(
                "INSERT INTO object_registry(
                     object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                     created_commit_seq,sensitivity_class
                 ) VALUES ('latent','decision','approval-domain','repo','crowded',1,1,'normal');
                 INSERT INTO decisions(
                     decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                     sensitivity_class
                 ) VALUES ('latent-decision','latent','adr_accepted',X'7b7d',1,'normal');
                 INSERT INTO admission_decisions(
                     admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                     source_class,taint_class,event_kind,maturity,effective_maturity,disposition,
                     visibility,outcome,sensitivity_class,policy_revision,reason,elevated_support,
                     commit_seq,decided_at
                 ) VALUES ('latent-admission','latent','repo','crowded',1,'explicit_user',
                           'user_explicit','other','verified','verified','active','automatic',
                           'admit','normal',1,'fixture',0,1,1);",
            )
            .unwrap();
    }
    let store = KernelStore::open(directory.path()).unwrap();

    // An accepted decision classified secret can reach approved maturity yet
    // never qualifies as an approval, so it is no bearer and the bound has
    // nothing to say about it.
    Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute_batch(
            "INSERT INTO object_registry(
                 object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                 created_commit_seq,sensitivity_class
             ) VALUES ('shadow','decision','approval-domain','repo','crowded',1,1,'secret');
             INSERT INTO decisions(
                 decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                 sensitivity_class
             ) VALUES ('shadow-decision','shadow','adr_accepted',X'7b7d',1,'secret');",
        )
        .unwrap();
    let mut approve_shadow = subject_request("shadow", EventKind::AcceptedAdr);
    approve_shadow.source_class = Some(SourceClass::ExplicitUser);
    approve_shadow.taint_class = Some(TaintClass::UserExplicit);
    store
        .commit(intent("approve-shadow"), |envelope| {
            let decision = envelope.record_admission(approve_shadow)?;
            assert_eq!(decision.effective_maturity, Maturity::Approved);
            assert_eq!(decision.sensitivity, Sensitivity::Secret);
            Ok(String::new())
        })
        .unwrap();

    // Granting a 65th bearer approval-grade standing is where the bound bites:
    // an accepted decision self-approves through `AcceptedAdr`, and that is the
    // decision that would make it an authority.
    let mut self_approve = subject_request("latent", EventKind::AcceptedAdr);
    self_approve.source_class = Some(SourceClass::ExplicitUser);
    self_approve.taint_class = Some(TaintClass::UserExplicit);
    let error = store
        .commit(intent("approve-latent"), |envelope| {
            let decision = envelope.record_admission(self_approve)?;
            // Reaching here means the bound did not bite; surface what was granted.
            Err::<String, _>(if decision.effective_maturity == Maturity::Approved {
                KernelError::Fault
            } else {
                KernelError::NotFound
            })
        })
        .unwrap_err();
    assert_eq!(error, KernelError::AdmissionPolicy);
    // With one fewer bearer the same grant goes through, so it is the bound and
    // not the shape of the request that refused it.
    let tip = store.tip().unwrap();
    Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE object_registry SET invalidated_commit_seq=?1 WHERE object_id='bearer-63'",
            [tip],
        )
        .unwrap();
    let mut self_approve = subject_request("latent", EventKind::AcceptedAdr);
    self_approve.source_class = Some(SourceClass::ExplicitUser);
    self_approve.taint_class = Some(TaintClass::UserExplicit);
    store
        .commit(intent("approve-latent-with-room"), |envelope| {
            let decision = envelope.record_admission(self_approve)?;
            assert_eq!(decision.effective_maturity, Maturity::Approved);
            Ok(String::new())
        })
        .unwrap();

    // Withdrawing authority from the lineage is a policy decision: with 64
    // qualifying bearers, a secret accepted decision, and a further accepted
    // object all on it, the rejection is never refused for their number.
    stage_in_run(&store, "run-reject", "reject", "crowded");
    store
        .commit(intent("reject-crowded"), |envelope| {
            envelope.record_admission(AdmissionRequest {
                candidate_id: Some("reject".to_string()),
                subject_object_id: None,
                source_class: Some(SourceClass::TrustedLocalCode),
                taint_class: Some(TaintClass::CurrentCode),
                event: AdmissionEvent {
                    kind: EventKind::ExplicitReject,
                    trigger_object_id: None,
                    approval_object_id: None,
                    evidence_id: None,
                    reason: "lineage rejected".to_string(),
                },
            })?;
            Ok(String::new())
        })
        .unwrap();
}

/// Seeds `approval-b`, an approval object whose own admission cites `approval`.
fn seed_dependent_approval(root: &std::path::Path) {
    seed_approval_behind(root, "approval-b", "approval");
}

/// The outcome of the admission of a new model-inferred object that takes its support from `approval`.
fn lean(store: &KernelStore, id: &str, approval: &str) -> String {
    stage(store, id);
    let mut leans = request(id);
    leans.source_class = Some(SourceClass::ModelInference);
    leans.taint_class = Some(TaintClass::AssistantInference);
    leans.event.kind = EventKind::Verify;
    leans.event.trigger_object_id = None;
    leans.event.approval_object_id = Some(approval.to_string());
    admit(store, leans, id, id)
}

/// Every stored column of each accepted decision, of its admissions and of the evidence that it cites.
fn stored_approvals(db: &Connection) -> Vec<Vec<rusqlite::types::Value>> {
    let mut statement = db
        .prepare(
            "SELECT * FROM object_registry o JOIN decisions d ON d.object_id=o.object_id
             JOIN admission_decisions a ON a.subject_object_id=o.object_id
             LEFT JOIN evidence_meta e ON e.evidence_id=d.evidence_id
             WHERE d.decision_kind='adr_accepted' ORDER BY a.admission_decision_id",
        )
        .unwrap();
    let columns = statement.column_count();
    let rows = statement.query_map([], |row| (0..columns).map(|at| row.get(at)).collect());
    rows.unwrap().map(Result::unwrap).collect()
}

#[test]
fn an_approval_over_evidence_tightened_since_grants_nothing() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    // The accepted decision cites evidence that is normal when it is cited.
    ingest_evidence(&store, "cited", "approval-domain", Sensitivity::Normal);
    Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE decisions SET evidence_id='cited-evidence' WHERE decision_id='approval-decision'",
            [],
        )
        .unwrap();
    // A model-inferred object takes elevated support from that approval.
    assert_eq!(lean(&store, "leans", "approval"), "admit");
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT visibility FROM admission_decisions
             WHERE subject_object_id='object-leans'"
        ),
        "automatic"
    );
    assert!(
        served_ids(&store).contains("object-leans"),
        "the dependent must serve while the approval's evidence is normal"
    );

    // An ingest replay tightens the cited evidence to secret. The approval's own
    // rows still read normal; the authority it grants is read at use.
    ingest_evidence(&store, "cited", "approval-domain", Sensitivity::Secret);
    assert!(
        !served_ids(&store).contains("object-leans"),
        "an approval citing now-secret evidence kept promoting"
    );

    // The row of evidence of no readable holder keeps its class where a project gives the same bytes another, so what the
    // approval vouches for turns on the class that its own project gave them. Each case names the scope and the citation of
    // the approval that a memory leans on, those of the last approval behind it, and who ingests which bytes afterwards. In
    // the last five the stored set of the scope stops being an array of strings instead, and names no project to ask about.
    let (normal, secret) = (Sensitivity::Normal, Sensitivity::Secret);
    let sensitive = Sensitivity::Sensitive;
    let (one, set, entity) = (Some("exact"), Some("set"), Some("entity"));
    let (first, range) = (Some("set, its own first"), Some("range"));
    let (cites, second) = (Some("cited-evidence"), Some("second-evidence"));
    let (own, two, sets, other) = ((one, cites), (one, second), (set, cites), (entity, cites));
    let (bare, scoped, cited) = ((None, None), (one, None), (None, cites));
    let (turned, ranged, unread) = ((first, cites), (range, cites), (set, None));
    let (bytes, more, bad, torn) = ("evidence cited", "evidence second", "damage", "no json");
    for (case, seed, behind, by, payload, class, stands) in [
        ("its own project", own, None, "1", bytes, secret, false),
        ("sensitive", own, None, "1", bytes, sensitive, false),
        ("one of its set", sets, None, "1", bytes, secret, false),
        ("first of its set", turned, None, "1", bytes, secret, false),
        ("behind it", bare, Some(own), "1", bytes, secret, false),
        ("two behind it", bare, Some(own), "1", bytes, secret, false),
        ("first of two", two, Some(own), "1", more, secret, false),
        ("last of two", two, Some(own), "1", bytes, secret, false),
        ("apart", scoped, Some(cited), "1", bytes, secret, true),
        ("another project", own, None, "2", bytes, secret, true),
        ("as normal", own, None, "1", bytes, normal, true),
        ("other bytes", own, None, "1", more, secret, true),
        ("nothing cited", scoped, None, "1", bytes, secret, true),
        ("no scope", cited, None, "1", bytes, secret, true),
        ("no project", other, None, "1", bytes, secret, true),
        ("a range", ranged, None, "1", bytes, secret, true),
        ("a string", sets, None, bad, r#""P""#, secret, false),
        ("an array", sets, None, bad, r#"[["P"]]"#, secret, false),
        ("an object", sets, None, bad, r#"{"1":"P"}"#, secret, false),
        ("no JSON", sets, None, bad, torn, secret, false),
        ("no JSON, uncited", unread, None, bad, torn, secret, true),
    ] {
        let directory = tempfile::tempdir().unwrap();
        seed_approval(directory.path());
        let store = KernelStore::open(directory.path()).unwrap();
        seed_record_domain(&store);
        for key in ["cited", "second"] {
            ingest_evidence(&store, key, "domain", Sensitivity::Normal);
        }
        let project = |digit: &str| ProjectScope::new(&digit.repeat(64)).unwrap();
        let ours = project("1");
        let mut term = project_term(&ours);
        if seed.0 == set || seed.0 == first {
            let mut members = vec!["3".repeat(64), ours.digest().to_string()];
            if seed.0 == first {
                members.reverse();
            }
            term.operator = "set".to_string();
            term.set_values = Some(members);
            term.exact_value = None;
        } else if seed.0 == range {
            term.operator = "range".to_string();
            (term.range_start, term.range_end) = (term.exact_value.take(), Some("2".repeat(64)));
        } else if seed.0 == entity {
            term.dimension = "entity".to_string();
        }
        store
            .commit(intent("scope"), |envelope| {
                insert_record(envelope, "ours", term, None)?;
                Ok(String::new())
            })
            .unwrap();
        let db = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        let approval = if behind.is_some() {
            seed_dependent_approval(directory.path());
            "approval-b"
        } else {
            "approval"
        };
        let approval = if case == "two behind it" {
            seed_approval_behind(directory.path(), "approval-c", approval);
            "approval-c"
        } else {
            approval
        };
        for (object_id, of) in [(approval, Some(seed)), ("approval", behind)] {
            let Some((scope, cited)) = of else { continue };
            let seeded = "UPDATE decisions SET scope_id=iif(?1,'scope-ours',NULL),evidence_id=?2
                          WHERE object_id=?3";
            let row = params![scope.is_some(), cited, object_id];
            assert_eq!(db.execute(seeded, row), Ok(1));
        }
        for id in ["leans", "carries"] {
            assert_eq!(lean(&store, id, approval), "admit", "{case}");
        }
        assert!(served_ids(&store).contains("object-leans"), "{case}");

        let (rows, ahead) = (stored_approvals(&db), store.tip().unwrap());
        if by == bad {
            let laid = "UPDATE scope_term SET set_values=CAST(?1 AS BLOB)";
            let set = payload.replace('P', ours.digest());
            assert_eq!(db.execute(laid, [set]), Ok(1));
        } else {
            ingest_evidence_of(&store, "again", payload, &project(by), class);
        }
        // A set that is no JSON is an error of each read of it: of the served rows, and of a new admission that names the
        // approval, whose commit does not stand. An approval that cites nothing reads no set.
        if case == "no JSON" {
            let (tip, io) = (store.tip().unwrap(), KernelError::Io);
            let read = store.visible_as_of(Surface::ExplicitSearch, tip);
            assert_eq!(read.err(), Some(io), "{case}");
            let mut names = subject_request("object-carries", EventKind::Verify);
            names.source_class = Some(SourceClass::ModelInference);
            names.taint_class = Some(TaintClass::AssistantInference);
            names.event.approval_object_id = Some(approval.to_string());
            let named = store.commit(intent("named"), |envelope| {
                envelope.record_admission(names)?;
                Ok(String::new())
            });
            assert_eq!(named.err(), Some(io), "{case}");
            assert_eq!(store.tip().unwrap(), tip, "{case}");
            continue;
        }
        assert_eq!(
            served_ids(&store).contains("object-leans"),
            stands,
            "{case}: whether the dependent is served"
        );
        // A class is today's, also for a read at a commit ahead of the ingest.
        let served = served_ids_at(&store, ahead).contains("object-leans");
        assert_eq!(served, stands, "{case}: ahead of the class");
        let outcome = if stands { "admit" } else { "deny" };
        assert_eq!(lean(&store, "later", approval), outcome, "{case}");
        // The next admission of a dependent, which names no approval that holds, is judged by the one that its row carries.
        let mut next = subject_request("object-carries", EventKind::Other);
        next.source_class = Some(SourceClass::ModelInference);
        next.taint_class = Some(TaintClass::AssistantInference);
        next.event.approval_object_id = Some("ours".to_string());
        admit_as(&store, "next", next);
        let carried = "SELECT effective_maturity FROM admission_decisions
                       WHERE subject_object_id='object-carries' ORDER BY commit_seq DESC LIMIT 1";
        let kept = if stands { "verified" } else { "candidate" };
        assert_eq!(inspect_text(directory.path(), carried), kept, "{case}");
        assert_eq!(stored_approvals(&db), rows, "{case}");

        // A withdrawal of the approval demotes its dependents, also where the class had ended their support, and an event
        // that leaves the approval's rows as good as they were demotes none.
        let decide = |kind| {
            let mut event = subject_request(approval, kind);
            event.source_class = Some(SourceClass::ExplicitUser);
            event.taint_class = Some(TaintClass::UserExplicit);
            admit_as(&store, &format!("{kind:?}"), event);
            let latest = "SELECT event_kind FROM admission_decisions
                          WHERE subject_object_id='object-leans' ORDER BY commit_seq DESC LIMIT 1";
            inspect_text(directory.path(), latest)
        };
        if behind.is_none() {
            assert_eq!(decide(EventKind::AcceptedAdr), "verify", "{case}");
        }
        let pinned = store.tip().unwrap();
        assert_eq!(decide(EventKind::Quarantine), "approval_revoked", "{case}");
        // A read at a snapshot walks the chain of that snapshot, which the withdrawal has ended since.
        let served = || served_ids_at(&store, pinned).contains("object-leans");
        assert_eq!(served(), stands, "{case}: at the snapshot");
        // Nor does it read the support back once the cited row, retired by then, has lost the address of its bytes.
        if case == "its own project" {
            store
                .commit(intent("forget"), |envelope| {
                    envelope.retire_decision("approval")?;
                    envelope.retire_evidence("cited-evidence-object")?;
                    assert!(store.forget_artifact_address(envelope, "cited-evidence-object")?);
                    Ok(String::new())
                })
                .unwrap();
            assert!(!served(), "behind the overwrite of the address");
        }
    }
}

#[test]
fn an_object_admitted_by_a_trigger_serves_no_lower_than_that_trigger_reads_today() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "later", "code_present", 1, "later-trigger");
    // The trigger observation is backed by evidence that is normal when the
    // admission is decided.
    ingest_evidence(&store, "backing", "trigger-later", Sensitivity::Normal);
    Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE observations SET evidence_id='backing-evidence'
             WHERE observation_id='observation-later'",
            [],
        )
        .unwrap();
    assert_eq!(admit(&store, request("later"), "later", "later"), "admit");
    assert_eq!(
        inspect_text(
            directory.path(),
            "SELECT sensitivity_class FROM object_registry WHERE object_id='object-later'"
        ),
        "normal"
    );
    assert!(served_ids(&store).contains("object-later"));

    // An ingest replay tightens the backing evidence. The admitted object's rows
    // are immutable and still say normal; serving reads the trigger's evidence.
    ingest_evidence(&store, "backing", "trigger-later", Sensitivity::Secret);
    assert!(
        !served_ids(&store).contains("object-later"),
        "an object admitted over now-secret evidence kept serving"
    );
}

/// The class that a record's own project gave the bytes behind it, where the evidence is no row of the project's, goes
/// where the cited row's own class goes: a record's citation, the observation behind its own latest admission and the one
/// behind its source's restrict it, and an observation that a later event left behind does not. Another project's record
/// on the same bytes is served beside it. It rejects a view that asks of each admission the object ever had, one that
/// passes over the source's admission, and one that keeps an answer by the bytes alone.
#[test]
fn a_projects_class_restricts_what_its_record_rests_on_today() {
    for (road, hidden) in [
        ("citation", true),
        ("citation of a record of two projects", true),
        ("citation of a damaged row", true),
        ("own trigger", true),
        ("own trigger, left behind", false),
        ("source's trigger", true),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let [ours, theirs] = ["1", "2"].map(|digit| ProjectScope::new(&digit.repeat(64)).unwrap());
        seed_record_domain(&store);
        for key in ["backing", "calm"] {
            ingest_evidence(&store, key, "domain", Sensitivity::Normal);
        }
        // Two commits under the project's own key: the row says that the second wrote it, and the registry the first.
        let normal = Sensitivity::Normal;
        for (key, payload) in [("damaged", "evidence backing"), ("other", "other evidence")] {
            ingest_evidence_of(&store, key, payload, &ours, normal);
        }
        let lay = "UPDATE evidence_meta SET created_commit_seq=(SELECT created_commit_seq FROM evidence_meta
                   WHERE evidence_id='other-evidence') WHERE evidence_id='damaged-evidence'";
        let db = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        assert_eq!(db.execute(lay, []), Ok(1));
        let record = |envelope: &mut kernel::Envelope<'_>, id: &str, project: &ProjectScope| {
            let mut term = project_term(project);
            if road.ends_with("two projects") {
                term.operator = "set".to_string();
                term.set_values = Some(vec![project.digest().to_string(), "3".repeat(64)]);
                term.exact_value = None;
            }
            let cited = match road {
                "citation of a damaged row" => "damaged-evidence",
                road if road.starts_with("citation") => "backing-evidence",
                _ => "calm-evidence",
            };
            // Where a trigger is all that a record rests on, nothing else has it asked about.
            let cited = (!road.ends_with("trigger")).then(|| cited.to_string());
            insert_record(envelope, id, term, cited)?;
            let observation = format!("observation-{id}");
            let mut admitted = subject_request(id, EventKind::CodeObserved);
            if road.starts_with("own trigger") {
                admitted.event.trigger_object_id = Some(observation);
            } else {
                admitted.event.kind = EventKind::Other;
                admitted.source_class = Some(SourceClass::ModelInference);
                admitted.taint_class = Some(TaintClass::AssistantInference);
            }
            envelope.record_admission(admitted)?;
            Ok(())
        };
        store
            .commit(intent("records"), |envelope| {
                record(envelope, "theirs", &theirs)?;
                record(envelope, "ours", &ours)?;
                Ok(String::new())
            })
            .unwrap();
        db.execute("UPDATE observations SET evidence_id='backing-evidence'", [])
            .unwrap();
        if road == "source's trigger" {
            for id in ["theirs", "ours"] {
                let sibling = format!("sibling-{id}");
                stage_in_run(&store, &sibling, &sibling, &format!("source-{id}"));
                let mut observed = request(&sibling);
                observed.event.trigger_object_id = Some(format!("observation-{id}"));
                admit_as(&store, &sibling, observed);
            }
        }
        let ahead_of_the_event = store.tip().unwrap();
        if road == "own trigger, left behind" {
            admit_as(
                &store,
                "stale",
                subject_request("ours", EventKind::MarkStale),
            );
        }
        let served = || ["theirs", "ours"].map(|id| served_ids(&store).contains(id));
        assert_eq!(served(), [true, true], "{road}, ahead of the class");
        let secret = Sensitivity::Secret;
        ingest_evidence_of(&store, "ours", "evidence backing", &ours, secret);
        assert_eq!(served(), [true, !hidden], "{road}");
        // At the snapshot ahead of the event the trigger was the latest admission's.
        let earlier = served_ids_at(&store, ahead_of_the_event);
        assert!(!earlier.contains("ours"), "{road}, ahead of the event");
        // The event would replace the own trigger's row, and no other class.
        let mut event = subject_request("ours", EventKind::MarkStale);
        if !road.starts_with("own trigger") {
            event.source_class = Some(SourceClass::ModelInference);
            event.taint_class = Some(TaintClass::AssistantInference);
        }
        let (_, projected) = store
            .preview(far_deadline(), |preview| {
                let served = preview.served_rows_for(&["ours"], None)?;
                let stale = preview.preview_admission(event)?;
                Ok(served["ours"].visibility_with(
                    stale.visibility,
                    stale.sensitivity,
                    Surface::ExplicitSearch,
                ))
            })
            .unwrap();
        let expected = if road.starts_with("own trigger") {
            kernel::SurfaceVisibility::Labeled
        } else {
            kernel::SurfaceVisibility::Hidden
        };
        assert_eq!(projected, expected, "{road}, projected");
        if road == "own trigger" {
            admit_as(
                &store,
                "replace",
                subject_request("ours", EventKind::MarkStale),
            );
            let (_, committed) = store
                .preview(far_deadline(), |preview| {
                    let served = preview.served_rows_for(&["ours"], None)?;
                    Ok(served["ours"].visibility(Surface::ExplicitSearch))
                })
                .unwrap();
            assert_eq!(committed, projected, "{road}, committed");
        }
        // A support on the bytes that comes behind a snapshot does not reach the read at it. The record cites other
        // evidence, so the read at the snapshot asks about it.
        if road == "own trigger, left behind" {
            let pinned = store.tip().unwrap();
            store
                .commit(intent("support"), |envelope| {
                    let event = kernel::DecisionEventSpec {
                        event_kind: "memory_reviewer_support".to_string(),
                        payload: kernel::DecisionEventPayload {
                            summary: "supported".to_string(),
                        },
                        evidence_id: Some("backing-evidence".to_string()),
                        recorded_at: 1,
                    };
                    envelope.append_decision_event("decision-ours", event)?;
                    Ok(String::new())
                })
                .unwrap();
            assert_eq!(served(), [true, false], "a support on the bytes");
            assert!(
                served_ids_at(&store, pinned).contains("ours"),
                "ahead of the support"
            );
        }
    }
}

/// A decision is told where evidence that it cites, that supports it, or that stands behind an observation that admitted it
/// or its lineage was classed `secret` behind the commit asked about, and not where it turned `sensitive`, for another
/// domain, or at the tip. So it is at the commit that made the evidence `sensitive`, whose change event is no word of
/// `secret`. Evidence that was `secret` at the commit is not told where its class changed since in what a provider may be
/// given. It rejects a look at the cited evidence alone, and one that goes by the change event of any class.
#[test]
fn a_decision_is_told_whose_evidence_was_classed_secret_behind_a_commit() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let project = ProjectScope::new(&"1".repeat(64)).unwrap();
    seed_record_domain(&store);
    let roads = ["cited", "support", "trigger", "lineage"];
    for key in [&roads[..], &["calm"]].concat() {
        ingest_evidence(&store, key, "domain", Sensitivity::Normal);
    }
    for road in roads {
        let cited = if road == "cited" { "cited" } else { "calm" };
        let written = store.commit(intent(&format!("record-{road}")), |envelope| {
            let cited = Some(format!("{cited}-evidence"));
            insert_record(envelope, road, project_term(&project), cited)?;
            if road == "support" {
                let event = kernel::DecisionEventSpec {
                    event_kind: "memory_reviewer_support".to_string(),
                    payload: kernel::DecisionEventPayload {
                        summary: "supported".to_string(),
                    },
                    evidence_id: Some("support-evidence".to_string()),
                    recorded_at: 1,
                };
                envelope.append_decision_event("decision-support", event)?;
            }
            Ok(String::new())
        });
        written.unwrap();
    }
    let db = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    for road in ["trigger", "lineage"] {
        let set = format!(
            "UPDATE observations SET evidence_id='{road}-evidence' WHERE object_id='observation-{road}'"
        );
        assert_eq!(db.execute(&set, []), Ok(1), "{road}");
    }
    let mut admitted = subject_request("trigger", EventKind::CodeObserved);
    admitted.event.trigger_object_id = Some("observation-trigger".to_string());
    admit_as(&store, "admit-trigger", admitted);
    stage_in_run(&store, "sibling", "sibling", "source-lineage");
    let mut observed = request("sibling");
    observed.event.trigger_object_id = Some("observation-lineage".to_string());
    admit_as(&store, "admit-lineage", observed);

    let budget = kernel::applicability::EvalBudget::unbounded();
    let told = |domain: &str, at| {
        let told = store.decisions_classed_since(domain, at, &budget);
        let mut told = Vec::from_iter(told.unwrap());
        told.sort();
        told
    };
    for road in roads {
        let pinned = store.tip().unwrap();
        ingest_evidence(&store, road, "domain", Sensitivity::Sensitive);
        let sensitive = store.tip().unwrap();
        assert_eq!(told("domain", pinned), [""; 0], "{road}, sensitive");
        ingest_evidence(&store, road, "domain", Sensitivity::Secret);
        assert!(!served_ids(&store).contains(road), "{road}");
        for at in [pinned, sensitive] {
            assert_eq!(told("domain", at), [road], "{road}");
            assert_eq!(told("another", at), [""; 0], "{road}, another domain");
        }
        let hidden = store.tip().unwrap();
        assert_eq!(told("domain", hidden), [""; 0], "{road}, at the tip");
        let mut local = evidence_request(road, "domain", Sensitivity::Secret);
        local.provider_egress = ProviderEgress::LocalOnly;
        store.ingest_artifact(local).unwrap();
        assert!(store.tip().unwrap() > hidden);
        assert_eq!(told("domain", hidden), [""; 0], "{road}, hidden already");
    }
}

/// An admission by an observation records the class that the subject's own project has given the bytes behind it, whose
/// row it need not be. So a later event that names no observation does not serve the record. Where another project gave
/// the bytes that class, the record is served. It rejects an admission that reads the class of the evidence's row alone.
#[test]
fn an_admission_records_the_class_that_its_project_gave_the_observed_bytes() {
    for declared_by_its_own in [true, false] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let [ours, theirs] = ["1", "2"].map(|digit| ProjectScope::new(&digit.repeat(64)).unwrap());
        seed_record_domain(&store);
        ingest_evidence(&store, "backing", "domain", Sensitivity::Normal);
        let holder = if declared_by_its_own { &ours } else { &theirs };
        let secret = Sensitivity::Secret;
        ingest_evidence_of(&store, "strict", "evidence backing", holder, secret);
        store
            .commit(intent("record"), |envelope| {
                insert_record(envelope, "ours", project_term(&ours), None)?;
                Ok(String::new())
            })
            .unwrap();
        Connection::open(directory.path().join("kernel.sqlite"))
            .unwrap()
            .execute("UPDATE observations SET evidence_id='backing-evidence'", [])
            .unwrap();
        let mut admitted = subject_request("ours", EventKind::CodeObserved);
        admitted.event.trigger_object_id = Some("observation-ours".to_string());
        for (key, event) in [
            ("admit", admitted),
            ("stale", subject_request("ours", EventKind::MarkStale)),
        ] {
            admit_as(&store, key, event);
            assert_eq!(
                served_ids(&store).contains("ours"),
                !declared_by_its_own,
                "{key}"
            );
        }
    }
}

/// A decision and an observation that cite evidence of no readable holder are stored at the class that their scope's
/// project has given the bytes, at an insert and at a correction, and another project's class is no part of it. It
/// rejects a row that is stored at the class of the cited row alone.
#[test]
fn a_new_row_is_stored_at_the_class_that_its_project_gave_the_cited_bytes() {
    let observation = |id: &str, source: &str, revision| kernel::ObservationSpec {
        observation_id: format!("observation-of-{id}"),
        object_id: id.to_string(),
        domain_id: "domain".to_string(),
        proposition_id: None,
        scope_id: Some("scope-ours".to_string()),
        anchor_id: None,
        evidence_id: Some("backing-evidence".to_string()),
        observation_kind: "note".to_string(),
        payload: kernel::ObservationPayload {
            summary: "made-up".to_string(),
            classification: "note".to_string(),
            detail: None,
        },
        observed_at: 1,
        dependencies: Vec::new(),
        source_kind: "repo".to_string(),
        source_id: source.to_string(),
        source_revision: revision,
        sensitivity: Sensitivity::Normal,
    };
    let cited = || Some("backing-evidence".to_string());
    for (declared_by, stored) in [("1", "secret"), ("2", "normal")] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let [ours, holder] =
            ["1", declared_by].map(|of| ProjectScope::new(&of.repeat(64)).unwrap());
        seed_record_domain(&store);
        ingest_evidence(&store, "backing", "domain", Sensitivity::Normal);
        let ahead = store.commit(intent("ahead"), |envelope| {
            insert_record(envelope, "ours", project_term(&ours), cited())?;
            envelope.insert_observation(observation("seen", "seen", 1))?;
            Ok(String::new())
        });
        ahead.unwrap();
        let secret = Sensitivity::Secret;
        ingest_evidence_of(&store, "strict", "evidence backing", &holder, secret);
        let committed = store.commit(intent("behind"), |envelope| {
            envelope.insert_decision(decision_of("next", "ours", 1, cited()))?;
            envelope.insert_observation(observation("next-seen", "next-seen", 1))?;
            envelope.correct_decision("ours", decision_of("corrected", "ours", 2, cited()))?;
            envelope.correct_observation("seen", observation("corrected-seen", "seen", 2))?;
            Ok(String::new())
        });
        committed.unwrap();
        let behind = ["next", "next-seen", "corrected", "corrected-seen"].map(|id| (id, stored));
        for (object_id, class) in [("ours", "normal"), ("seen", "normal")]
            .into_iter()
            .chain(behind)
        {
            let sql = format!(
                "SELECT sensitivity_class FROM object_registry WHERE object_id='{object_id}'"
            );
            assert_eq!(inspect_text(directory.path(), &sql), class, "{object_id}");
        }
    }
}

/// A preview envelope answers the readers a commit closure sees, judges an admission the way `record_admission` would, and uses each judged decision as the next admission's prior.
#[test]
fn preview_judges_like_a_commit_and_writes_nothing() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "candidate");
    let admitted = store
        .commit(intent("admit"), |envelope| {
            envelope.insert_admission_observation_for_test(
                "observation-candidate",
                "code_present",
                "domain",
                "repo",
                "source-candidate",
                1,
            )?;
            envelope.admit_domain_candidate(
                request("candidate"),
                AdmissionDomainSpec {
                    domain_id: "domain".to_string(),
                    object_id: "object".to_string(),
                    name: "name-candidate".to_string(),
                },
            )?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    let rows_before = inspect(directory.path(), "SELECT COUNT(*) FROM admission_decisions");
    let commits_before = inspect(directory.path(), "SELECT COUNT(*) FROM commit_log");

    let (seen_tip, ()) = store
        .preview(far_deadline(), |preview| {
            // A token minted at the tip is valid for the next commit, so the preview accepts it too.
            assert_eq!(
                preview.check_token("object", tip)?,
                kernel::TokenCheck::Unchanged
            );
            let stale =
                preview.preview_admission(subject_request("object", EventKind::MarkStale))?;
            assert_eq!(stale.disposition, kernel::Disposition::Stale);
            assert_eq!(stale.visibility, kernel::VisibilityRow::ExplicitLabeled);
            // Succession events are refused before evaluation, as `record_admission` refuses them.
            assert_eq!(
                preview.preview_admission(subject_request("object", EventKind::Correct)),
                Err(KernelError::AdmissionPolicy)
            );
            let served = preview.served_rows_for(&["object", "never-an-object"], None)?;
            assert_eq!(served.len(), 1);
            let served = &served["object"];
            assert_eq!(
                served.visibility(Surface::AutoInject),
                kernel::SurfaceVisibility::Visible
            );
            assert_eq!(
                served.visibility_with(stale.visibility, stale.sensitivity, Surface::AutoInject),
                kernel::SurfaceVisibility::Hidden
            );
            // Each previewed admission uses the preceding previewed decision as its prior, matching commit behavior: quarantine after stale is judged from stale, and relaxing back is denied without an approval.
            assert_eq!(
                preview
                    .subject_admission("object")?
                    .map(|(prior, _)| prior.disposition),
                Some(kernel::Disposition::Stale)
            );
            let quarantined =
                preview.preview_admission(subject_request("object", EventKind::Quarantine))?;
            assert_eq!(quarantined.disposition, kernel::Disposition::Quarantined);
            let relaxed =
                preview.preview_admission(subject_request("object", EventKind::MarkStale))?;
            assert_eq!(relaxed.outcome, kernel::Outcome::Deny);
            assert_eq!(relaxed.disposition, kernel::Disposition::Quarantined);
            assert_eq!(
                preview
                    .stored_receipt(intent("admit"))?
                    .map(|receipt| receipt.commit_seq),
                Some(admitted.commit_seq)
            );
            assert_eq!(preview.stored_receipt(intent("never-committed"))?, None);
            let mut reused = intent("admit");
            reused.request_digest = "b".repeat(64);
            assert_eq!(preview.stored_receipt(reused), Err(KernelError::Conflict));
            Ok(())
        })
        .unwrap();
    assert_eq!(seen_tip, tip);
    assert_eq!(store.tip().unwrap(), tip);
    assert_eq!(
        inspect(directory.path(), "SELECT COUNT(*) FROM admission_decisions"),
        rows_before
    );
    assert_eq!(
        inspect(directory.path(), "SELECT COUNT(*) FROM commit_log"),
        commits_before
    );
    // The stored prior is untouched by the previewed sequence.
    let (_, ()) = store
        .preview(far_deadline(), |preview| {
            assert_eq!(
                preview
                    .subject_admission("object")?
                    .map(|(prior, _)| prior.disposition),
                Some(kernel::Disposition::Active)
            );
            Ok(())
        })
        .unwrap();
}

fn far_deadline() -> std::time::Instant {
    std::time::Instant::now() + std::time::Duration::from_secs(30)
}

/// A row that its own first commit rejected is told from one that a later commit rejected, whatever came between and
/// whatever mark governs it now. A row that nothing rejected and an id that no row has are neither.
#[test]
fn a_row_rejected_by_the_commit_that_created_it_is_told_from_one_rejected_later() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let create = |id: &str, born: &[EventKind]| {
        store
            .commit(intent(&format!("create-{id}")), |envelope| {
                envelope.insert_domain(DomainSpec {
                    domain_id: format!("domain-{id}"),
                    object_id: id.to_string(),
                    name: format!("name-{id}"),
                    source_kind: "fixture".into(),
                    source_id: id.to_string(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?;
                for event in born {
                    envelope.record_admission(subject_request(id, *event))?;
                }
                Ok(String::new())
            })
            .unwrap();
    };
    let event = |id: &str, kind: EventKind| {
        store
            .commit(intent(&format!("{kind:?}-{id}")), |envelope| {
                envelope.record_admission(subject_request(id, kind))?;
                Ok(String::new())
            })
            .unwrap();
    };
    create("born", &[EventKind::Other, EventKind::ExplicitReject]);
    create("later", &[EventKind::Other]);
    create("standing", &[EventKind::Other]);
    create("stale", &[EventKind::Other]);
    event("born", EventKind::Quarantine);
    event("stale", EventKind::MarkStale);
    event("later", EventKind::ExplicitReject);
    let (_, told) = store
        .preview(far_deadline(), |preview| {
            ["born", "later", "standing", "stale", "nobody"]
                .into_iter()
                .map(|id| preview.is_rejected_at_birth(id))
                .collect::<Result<Vec<_>, _>>()
        })
        .unwrap();
    assert_eq!(told, [true, false, false, false, false]);
}

/// A held reader pool returns `Deadline` at the preview deadline.
#[test]
fn preview_stops_waiting_for_a_reader_at_its_deadline() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let held = std::sync::Barrier::new(2);
    let started = std::time::Instant::now();
    let (outcome, elapsed) = std::thread::scope(|threads| {
        threads
            .spawn(|| store.hold_readers_for_test(&held, std::time::Duration::from_millis(1_500)));
        held.wait();
        let outcome = store.preview(
            std::time::Instant::now() + std::time::Duration::from_millis(200),
            |_| Ok(()),
        );
        (outcome, started.elapsed())
    });
    assert_eq!(outcome, Err(KernelError::Deadline));
    assert!(
        elapsed < std::time::Duration::from_millis(1_400),
        "the preview returned when the holder released the pool rather than at its own deadline, took {elapsed:?}"
    );
    let (_, ()) = store.preview(far_deadline(), |_| Ok(())).unwrap();
}

/// A commit that quarantines an approval writes that row and demotes the
/// approval's dependents before it judges the next operation, so relaxing a
/// quarantined dependent in the same batch is denied. A preview reads the
/// approval's authority from the committed ledger, where the quarantine never
/// lands; rather than report the relaxation the commit denies, it refuses the
/// later operation. Operations that rest on no changed authority still preview.
#[test]
fn preview_refuses_an_operation_whose_authority_an_earlier_one_changed() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage(&store, "dependent");
    let mut promoted = request("dependent");
    promoted.source_class = Some(SourceClass::ModelInference);
    promoted.taint_class = Some(TaintClass::AssistantInference);
    promoted.event.kind = EventKind::Verify;
    promoted.event.trigger_object_id = None;
    promoted.event.approval_object_id = Some("approval".to_string());
    assert_eq!(admit(&store, promoted, "dependent", "promote"), "admit");
    let dependent_request = |kind| {
        let mut request = subject_request("object-dependent", kind);
        request.source_class = Some(SourceClass::ModelInference);
        request.taint_class = Some(TaintClass::AssistantInference);
        request
    };
    store
        .commit(intent("quarantine-dependent"), |envelope| {
            envelope.record_admission(dependent_request(EventKind::Quarantine))?;
            Ok(String::new())
        })
        .unwrap();
    let quarantine_approval = || {
        let mut request = subject_request("approval", EventKind::Quarantine);
        request.source_class = Some(SourceClass::ExplicitUser);
        request.taint_class = Some(TaintClass::UserExplicit);
        request
    };

    let (_, ()) = store
        .preview(far_deadline(), |preview| {
            let quarantined = preview.preview_admission(quarantine_approval())?;
            assert_eq!(quarantined.disposition, kernel::Disposition::Quarantined);
            assert_eq!(
                preview.preview_admission(dependent_request(EventKind::MarkStale)),
                Err(KernelError::PreviewAuthorityChanged)
            );
            // The approval itself rests on no other authority, so a second
            // operation on it is judged against the first.
            let again = preview.preview_admission(quarantine_approval())?;
            assert_eq!(again.disposition, kernel::Disposition::Quarantined);
            Ok(())
        })
        .unwrap();

    // Alone, the relaxation rests on an approval the ledger still holds valid.
    let (_, relaxed) = store
        .preview(far_deadline(), |preview| {
            preview.preview_admission(dependent_request(EventKind::MarkStale))
        })
        .unwrap();
    assert_eq!(relaxed.outcome, kernel::Outcome::Deny);
    assert_eq!(relaxed.disposition, kernel::Disposition::Stale);

    let mut committed = None;
    store
        .commit(intent("batch"), |envelope| {
            envelope.record_admission(quarantine_approval())?;
            let decision = envelope.record_admission(dependent_request(EventKind::MarkStale))?;
            committed = Some((decision.outcome, decision.disposition));
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        committed,
        Some((kernel::Outcome::Deny, kernel::Disposition::Quarantined))
    );

    // With the quarantine committed, the same relaxation previews alone as the denial the commit recorded.
    let (_, relaxed) = store
        .preview(far_deadline(), |preview| {
            preview.preview_admission(dependent_request(EventKind::MarkStale))
        })
        .unwrap();
    assert_eq!(relaxed.outcome, kernel::Outcome::Deny);
    assert_eq!(relaxed.disposition, kernel::Disposition::Quarantined);
}

/// A disposition event records a row without the trigger that admitted the
/// object, so serving stops folding the trigger's evidence class after the
/// event. The preview projects the row the commit writes: hidden today because
/// the trigger's evidence was tightened to secret, labeled on `explicit_search`
/// once the stale row replaces the admitting one, exactly what the commit then
/// serves.
#[test]
fn preview_projects_the_row_the_commit_writes_without_the_stored_trigger_fold() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "later", "code_present", 1, "later-trigger");
    ingest_evidence(&store, "backing", "trigger-later", Sensitivity::Normal);
    Connection::open(directory.path().join("kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE observations SET evidence_id='backing-evidence'
             WHERE observation_id='observation-later'",
            [],
        )
        .unwrap();
    assert_eq!(admit(&store, request("later"), "later", "later"), "admit");
    ingest_evidence(&store, "backing", "trigger-later", Sensitivity::Secret);
    let surfaces = |visibility: &dyn Fn(Surface) -> kernel::SurfaceVisibility| {
        Surface::ALL
            .iter()
            .map(|surface| visibility(*surface))
            .collect::<Vec<_>>()
    };

    let (_, (current, projected)) = store
        .preview(far_deadline(), |preview| {
            let served = preview.served_rows_for(&["object-later"], None)?;
            let served = &served["object-later"];
            let stale =
                preview.preview_admission(subject_request("object-later", EventKind::MarkStale))?;
            Ok((
                surfaces(&|surface| served.visibility(surface)),
                surfaces(&|surface| {
                    served.visibility_with(stale.visibility, stale.sensitivity, surface)
                }),
            ))
        })
        .unwrap();
    assert_eq!(current, [kernel::SurfaceVisibility::Hidden; 3]);
    assert_eq!(
        projected,
        [
            kernel::SurfaceVisibility::Hidden,
            kernel::SurfaceVisibility::Hidden,
            kernel::SurfaceVisibility::Labeled,
        ]
    );

    store
        .commit(intent("stale"), |envelope| {
            envelope.record_admission(subject_request("object-later", EventKind::MarkStale))?;
            Ok(String::new())
        })
        .unwrap();
    let (_, served) = store
        .preview(far_deadline(), |preview| {
            let served = preview.served_rows_for(&["object-later"], None)?;
            Ok(surfaces(&|surface| {
                served["object-later"].visibility(surface)
            }))
        })
        .unwrap();
    assert_eq!(
        served, projected,
        "the preview projected what the commit serves"
    );
}

/// A subject serves under its own row and its lineage's row. When the lineage
/// row was promoted through an approval, quarantining that approval makes the
/// commit demote the lineage row before it judges the next operation, so the
/// subject's `current` verdicts are the demoted ones. The preview cannot see
/// that demotion, so an operation on such a subject after the quarantine is
/// refused rather than compared against the stale lineage row.
#[test]
fn preview_refuses_an_operation_whose_lineage_authority_an_earlier_one_changed() {
    let directory = tempfile::tempdir().unwrap();
    seed_approval(directory.path());
    let store = KernelStore::open(directory.path()).unwrap();
    stage_with_observation(&store, "target", "code_present", 1, "target-trigger");
    assert_eq!(
        admit(&store, request("target"), "target", "target"),
        "admit"
    );
    // A sibling candidate on the target's lineage, approved while unmaterialized: the
    // approval is recorded on a source-scoped row the target serves under too.
    stage_in_run(&store, "run-sibling", "sibling", "source-target");
    let mut approved = request("sibling");
    approved.source_class = Some(SourceClass::ModelInference);
    approved.taint_class = Some(TaintClass::AssistantInference);
    approved.event.kind = EventKind::Approve;
    approved.event.trigger_object_id = None;
    approved.event.approval_object_id = Some("approval".to_string());
    store
        .commit(intent("approve-lineage"), |envelope| {
            envelope.record_admission(approved)?;
            Ok(String::new())
        })
        .unwrap();
    let quarantine_approval = || {
        let mut request = subject_request("approval", EventKind::Quarantine);
        request.source_class = Some(SourceClass::ExplicitUser);
        request.taint_class = Some(TaintClass::UserExplicit);
        request
    };
    let surfaces = |visibility: &dyn Fn(Surface) -> kernel::SurfaceVisibility| {
        Surface::ALL
            .iter()
            .map(|surface| visibility(*surface))
            .collect::<Vec<_>>()
    };

    let (_, before) = store
        .preview(far_deadline(), |preview| {
            let served = preview.served_rows_for(&["object-target"], None)?;
            let before = surfaces(&|surface| served["object-target"].visibility(surface));
            preview.preview_admission(quarantine_approval())?;
            assert_eq!(
                preview.preview_admission(subject_request("object-target", EventKind::MarkStale)),
                Err(KernelError::PreviewAuthorityChanged)
            );
            Ok(before)
        })
        .unwrap();
    assert_eq!(before, [kernel::SurfaceVisibility::Visible; 3]);

    // The commit's cascade demotes the lineage row, so the target already serves
    // labeled when the next operation is judged.
    store
        .commit(intent("quarantine-approval"), |envelope| {
            envelope.record_admission(quarantine_approval())?;
            Ok(String::new())
        })
        .unwrap();
    let (_, after) = store
        .preview(far_deadline(), |preview| {
            let served = preview.served_rows_for(&["object-target"], None)?;
            Ok(surfaces(&|surface| {
                served["object-target"].visibility(surface)
            }))
        })
        .unwrap();
    assert_eq!(
        after,
        [
            kernel::SurfaceVisibility::Hidden,
            kernel::SurfaceVisibility::Hidden,
            kernel::SurfaceVisibility::Labeled,
        ]
    );
}
