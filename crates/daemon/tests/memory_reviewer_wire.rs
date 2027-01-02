//! The context application protocol's review operations against a real daemon: `disabled` until the route's project holds MODULE memories authority, a bounded outcome page that lists an abstention from its row with its reason and no payload and omits a receipt still in progress, a keyset walk, a read that answers `not_selected` for an abstained, in-progress, or unknown receipt, the selected proposal of a published settlement field for field, and strict bodies.

mod support;

use daemon::dispatch::PreparedOutcome;
use kernel::{ProposalAction, ProposalTarget, ReviewProposal};
use serde_json::{Value, json};
use support::kernel_daemon::{KernelDaemon, commit_request, envelope, insert_decision, state_kind};
use support::memory_reviewer_publish::{
    PROJECT, abstain, activate_module_authority, begin_job, begin_job_again, commit_memory_domain,
    kernel_incarnation, now_ms, proposal, publish, publish_proposal,
};

#[tokio::test]
async fn review_operations_are_disabled_without_module_authority_and_list_and_read_receipts_under_it()
 {
    let daemon = KernelDaemon::start().await;
    let project = daemon.project().to_path_buf();
    let store = daemon
        .memory_store()
        .expect("the daemon installed its store");
    let kernel = daemon.store();
    let digest = daemon.project_digest();

    // No MODULE authority for the route's root: both operations are disabled, and nothing else is answered.
    for method in ["review.list", "review.read"] {
        let body = if method == "review.read" {
            json!({ "causal_identity": "a".repeat(64) })
        } else {
            json!({})
        };
        assert_eq!(
            daemon.call(envelope(method, &project, body)).await,
            json!({ "kind": "terminal", "terminal": "disabled" }),
            "{method}"
        );
    }

    let generation = activate_module_authority(&store, &project);
    commit_memory_domain(&kernel);
    let kernel_incarnation = kernel_incarnation(&kernel);
    assert_eq!(
        daemon
            .call(envelope("review.list", &project, json!({})))
            .await,
        json!({ "kind": "page", "items": [], "next": null })
    );
    let now = now_ms();
    let abstained = begin_job(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        generation,
        1,
        now,
    );
    abstain(&store, &kernel_incarnation, &abstained, now);
    let in_progress = begin_job(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        generation,
        2,
        now,
    );
    let published = begin_job(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        generation,
        3,
        now,
    );
    let expected_proposal = publish(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        &published,
        now,
    );

    // The two completed receipts list in causal-identity order, one per page at limit 1; the receipt still in progress is not an outcome; the abstention carries its reason and nothing else does; no payload appears anywhere.
    let mut identities = [
        (abstained.job.causal_identity.clone(), "abstained", true),
        (published.job.causal_identity.clone(), "complete", false),
    ];
    identities.sort();
    let expected_items: Vec<Value> = identities
        .iter()
        .map(|(identity, outcome, abstained)| {
            let mut item = json!({
                "causal_identity": identity,
                "generation": 1,
                "outcome": outcome,
                "selected": *outcome == "complete",
            });
            if *abstained {
                item["reason"] = json!("owner_sensitive");
            }
            item
        })
        .collect();
    let first = daemon
        .call(envelope("review.list", &project, json!({ "limit": 1 })))
        .await;
    assert_eq!(first["kind"], json!("page"));
    assert_eq!(first["items"], json!(expected_items[..1]));
    assert_eq!(first["next"], json!(identities[0].0));
    // A null cursor is the absent one: the spelling a response's `next` uses for the end of a walk starts the next walk.
    assert_eq!(
        daemon
            .call(envelope(
                "review.list",
                &project,
                json!({ "limit": 1, "after": null })
            ))
            .await,
        first
    );
    let second = daemon
        .call(envelope(
            "review.list",
            &project,
            json!({ "limit": 1, "after": identities[0].0 }),
        ))
        .await;
    assert_eq!(second["items"], json!(expected_items[1..]));
    assert_eq!(
        second["next"],
        json!(identities[1].0),
        "a full page always carries a cursor"
    );
    assert_eq!(
        daemon
            .call(envelope(
                "review.list",
                &project,
                json!({ "limit": 1, "after": identities[1].0 })
            ))
            .await,
        json!({ "kind": "page", "items": [], "next": null })
    );
    // An oversized limit is clamped, not refused; the whole set fits one clamped page, so it ends.
    let all = daemon
        .call(envelope(
            "review.list",
            &project,
            json!({ "limit": 10_000 }),
        ))
        .await;
    assert_eq!(all["items"], json!(expected_items));
    assert_eq!(all["next"], Value::Null);
    // A null limit is the absent one, clamped like an oversized one.
    assert_eq!(
        daemon
            .call(envelope("review.list", &project, json!({ "limit": null })))
            .await,
        all
    );
    let listed = serde_json::to_string(&all).unwrap();
    assert!(!listed.contains("bun"), "no payload text lists");
    assert!(
        !listed.contains(&in_progress.job.causal_identity),
        "a receipt in progress is not an outcome"
    );

    // Only the published receipt reads: its selected proposal as staged, its reference, and the live review hold's expiry. An abstained receipt, one in progress, and an unknown identity are all `not_selected`.
    let read = daemon
        .call(envelope(
            "review.read",
            &project,
            json!({ "causal_identity": published.job.causal_identity }),
        ))
        .await;
    assert_eq!(read["kind"], json!("proposal"));
    assert_eq!(
        read["causal_identity"],
        json!(published.job.causal_identity)
    );
    assert_eq!(
        read["reference"]["database_incarnation_id"],
        json!(kernel_incarnation)
    );
    assert_eq!(
        read["reference"]["payload_digest"].as_str().unwrap().len(),
        64
    );
    assert!(read["reference"]["candidate_id"].is_string());
    let staged: ReviewProposal = serde_json::from_value(read["proposal"].clone()).unwrap();
    assert_eq!(
        (
            staged.action,
            staged.target,
            staged.new_text,
            staged.limitations,
            staged.uncertainty
        ),
        (
            expected_proposal.action,
            expected_proposal.target,
            expected_proposal.new_text,
            expected_proposal.limitations,
            expected_proposal.uncertainty
        )
    );
    assert!(read["review_expires_at"].as_i64().unwrap() > now);
    assert_eq!(
        read.as_object().unwrap().keys().collect::<Vec<_>>(),
        [
            "causal_identity",
            "kind",
            "proposal",
            "reference",
            "review_expires_at"
        ]
    );
    for causal_identity in [
        abstained.job.causal_identity.clone(),
        in_progress.job.causal_identity.clone(),
        "b".repeat(64),
    ] {
        assert_eq!(
            daemon
                .call(envelope(
                    "review.read",
                    &project,
                    json!({ "causal_identity": causal_identity })
                ))
                .await,
            json!({ "kind": "terminal", "terminal": "not_selected" })
        );
    }

    // Bodies are strict: an unknown field and a malformed identity are transport errors, never a page.
    // A malformed cursor is refused too: `after` that is not a causal identity would otherwise compare
    // as text and skip or return every outcome.
    for (method, body) in [
        ("review.list", json!({ "limit": 1, "page": 2 })),
        ("review.list", json!({ "after": "z" })),
        ("review.list", json!({ "after": "0" })),
        ("review.read", json!({ "causal_identity": "not-a-digest" })),
        ("review.read", json!({})),
    ] {
        match daemon
            .outcome(envelope(method, &project, body.clone()))
            .await
        {
            PreparedOutcome::Error { code, .. } => assert_eq!(code, "invalid_params", "{body}"),
            other => panic!("{method} {body}: {other:?}"),
        }
    }
}

/// An observational route (harness `cli`) reads exactly what an ordinary route on the same project reads, byte for byte, and its malformed bodies keep the shared refusal shapes.
#[tokio::test]
async fn an_observational_route_reads_the_same_outcomes_as_an_ordinary_route() {
    let daemon = KernelDaemon::start().await;
    let root = daemon.project().to_path_buf();
    let store = daemon
        .memory_store()
        .expect("the daemon installed its store");
    let kernel = daemon.store();
    let generation = activate_module_authority(&store, &root);
    commit_memory_domain(&kernel);
    let kernel_incarnation = kernel_incarnation(&kernel);
    let now = now_ms();
    let digest = daemon.project_digest();
    let published = begin_job(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        generation,
        1,
        now,
    );
    publish(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        &published,
        now,
    );
    let observer = daemon.bind_another(9, daemon::OBSERVATIONAL_HARNESS).await;
    let requests = [
        envelope("review.list", &root, json!({ "limit": 1 })),
        envelope(
            "review.read",
            &root,
            json!({ "causal_identity": published.job.causal_identity }),
        ),
    ];
    for request in requests {
        let ordinary = daemon.call(request.clone()).await;
        let observed = daemon.call_on(observer, request.clone()).await;
        assert_eq!(observed, ordinary, "{request}");
    }
    let read = daemon
        .call_on(
            observer,
            envelope(
                "review.read",
                &root,
                json!({ "causal_identity": published.job.causal_identity }),
            ),
        )
        .await;
    assert_eq!(read["kind"], json!("proposal"), "{read}");
    // Malformed bodies keep the shared transport refusal through the observational route.
    for request in [
        envelope(
            "review.read",
            &root,
            json!({ "causal_identity": "not-a-digest" }),
        ),
        envelope("review.list", &root, json!({ "limit": 1, "page": 2 })),
    ] {
        let ordinary = daemon.outcome(request.clone()).await;
        let observed = daemon.outcome_on(observer, request.clone()).await;
        let (
            daemon::dispatch::PreparedOutcome::Error { code, message },
            daemon::dispatch::PreparedOutcome::Error {
                code: observed_code,
                message: observed_message,
            },
        ) = (&ordinary, &observed)
        else {
            panic!("{request}: {ordinary:?} / {observed:?}");
        };
        assert_eq!(code, "invalid_params");
        assert_eq!((code, message), (observed_code, observed_message));
    }
}

/// Proposal reads use the digest recorded when the proposal was staged, not the newest bound root's.
#[tokio::test]
async fn a_published_proposal_reads_from_every_root_after_a_newer_root_binds() {
    let daemon = KernelDaemon::start().await;
    let first_root = daemon.project().to_path_buf();
    let store = daemon
        .memory_store()
        .expect("the daemon installed its store");
    let kernel = daemon.store();
    let generation = activate_module_authority(&store, &first_root);
    commit_memory_domain(&kernel);
    let kernel_incarnation = kernel_incarnation(&kernel);
    let now = now_ms();
    let digest = daemon.project_digest();
    let published = begin_job(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        generation,
        1,
        now,
    );
    publish(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        &published,
        now,
    );

    let second_root = daemon.data_home().join("project-second");
    std::fs::create_dir_all(&second_root).unwrap();
    let second_route = daemon.bind_root(8, &second_root).await;
    store
        .bind_authority_route("ctx", PROJECT, second_root.to_str().unwrap())
        .unwrap();

    let body = json!({ "causal_identity": published.job.causal_identity });
    for (route, root) in [(None, &first_root), (Some(second_route), &second_root)] {
        let request = envelope("review.read", root, body.clone());
        let read = match route {
            Some(route) => daemon.call_on(route, request).await,
            None => daemon.call(request).await,
        };
        assert_eq!(
            read["kind"],
            json!("proposal"),
            "{}: {read}",
            root.display()
        );
        assert_eq!(read["causal_identity"], body["causal_identity"]);
    }
}

/// A route opened through a link reads the ledger of the project it was opened for once the link names another directory. The ledger is the one of the authority the bound spelling holds, which nothing changes here.
#[tokio::test]
async fn a_review_read_keeps_to_the_bound_projects_ledger_behind_a_retargeted_link() {
    let daemon = KernelDaemon::start().await;
    let store = daemon
        .memory_store()
        .expect("the daemon installed its store");
    let kernel = daemon.store();
    let link = daemon.data_home().join("link");
    std::os::unix::fs::symlink(daemon.project(), &link).unwrap();
    let route = daemon.bind_root(8, &link).await;
    let generation = activate_module_authority(&store, &link);
    commit_memory_domain(&kernel);
    let kernel_incarnation = kernel_incarnation(&kernel);
    let now = now_ms();
    let digest = daemon.project_digest();
    let published = begin_job(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        generation,
        1,
        now,
    );
    publish(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        &published,
        now,
    );
    let identity = &published.job.causal_identity;
    let requests = [
        envelope("review.read", &link, json!({ "causal_identity": identity })),
        envelope("review.list", &link, json!({})),
    ];
    let mut before = Vec::new();
    for request in &requests {
        before.push(daemon.call_on(route, request.clone()).await);
    }
    assert_eq!(before[0]["kind"], json!("proposal"), "{}", before[0]);
    assert_eq!(before[1]["items"][0]["causal_identity"], json!(identity));

    let other = daemon.data_home().join("project-other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&other, &link).unwrap();
    let bound = daemon.project().canonicalize().unwrap();
    for (request, before) in requests.into_iter().zip(before) {
        // The ledger follows the route, not the spelling of the request.
        let mut resolved = request.clone();
        resolved["project_root"] = json!(bound);
        assert_eq!(daemon.call_on(route, request).await, before);
        assert_eq!(daemon.call_on(route, resolved).await, before);
    }
}

/// Writes `name` under the owner-only activation directory of `home`, as the deployment owner does.
fn write_owner_record(home: &std::path::Path, name: &str, value: &Value) {
    use std::os::unix::fs::PermissionsExt;
    let dir = home.join(daemon::memory_reviewer::activation::ACTIVATION_DIR);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, serde_json::to_vec(value).unwrap()).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
}

/// Commits the bound project's scope as the kernel routes materialize it, in their own domain, and returns its id.
fn commit_project_scope(kernel: &kernel::KernelStore, digest: &str) -> String {
    let scope = format!("project:{digest}");
    kernel
        .commit(
            kernel::CommitIntent {
                producer: "memory_reviewer-test".to_string(),
                operation_key: "scope".to_string(),
                request_digest: "1".repeat(64),
                actor: "test".to_string(),
                cause: "fixture".to_string(),
            },
            |envelope| {
                // The project scope as the kernel routes materialize it, in their own domain.
                envelope.insert_domain(kernel::DomainSpec {
                    domain_id: "project-scopes".to_string(),
                    object_id: "domain-project-scopes".to_string(),
                    name: "project scopes".to_string(),
                    source_kind: "kernel_route".to_string(),
                    source_id: "project-scopes".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                envelope.insert_scope(kernel::ScopeSpec {
                    scope_id: scope.clone(),
                    object_id: scope.clone(),
                    source_id: scope.clone(),
                    domain_id: "project-scopes".to_string(),
                    source_kind: "kernel_route".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                    terms: vec![kernel::ScopeTermSpec {
                        dimension: kernel::Dimension::Project.as_str().to_string(),
                        operator: "exact".to_string(),
                        exact_value: Some(digest.to_string()),
                        ..kernel::ScopeTermSpec::default()
                    }],
                })?;
                Ok(String::new())
            },
        )
        .unwrap();
    scope
}

/// `review.accept` end to end: `disabled` until the owner's acceptance record names the live store pair, whatever the disclosure record says; then the selected create proposal settles through the Kernel into one decision, a second operation key replays the same settlement, the first key reused for another target conflicts, removing the record stops acceptance again, and bodies are strict.
#[tokio::test]
async fn review_accept_applies_the_selected_proposal_only_under_the_owners_acceptance_record() {
    let daemon = KernelDaemon::start().await;
    let project = daemon.project().to_path_buf();
    let store = daemon.memory_store().unwrap();
    let kernel = daemon.store();
    let digest = daemon.project_digest();
    let generation = activate_module_authority(&store, &project);
    commit_memory_domain(&kernel);
    let scope = commit_project_scope(&kernel, &digest);
    let kernel_incarnation = kernel_incarnation(&kernel);
    let now = now_ms();
    let begun = begin_job(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        generation,
        1,
        now,
    );
    let memory_store::memory_reviewer_jobs::ReviewTarget::StagedSubject { candidate_id, .. } =
        &begun.job.target
    else {
        panic!("{:?}", begun.job.target)
    };
    let created = publish_proposal(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        &begun,
        now,
        ReviewProposal {
            target: kernel::ProposalTarget::StagedCandidate {
                candidate_id: candidate_id.clone(),
            },
            ..proposal()
        },
    );
    let target = serde_json::to_value(&created.target).unwrap();
    let read = daemon
        .call(envelope(
            "review.read",
            &project,
            json!({ "causal_identity": begun.job.causal_identity }),
        ))
        .await;
    let reference = read["reference"].clone();
    assert!(reference.is_object(), "{read}");
    let accept_naming = |key: &str, reference: &Value, target: &Value| {
        envelope(
            "review.accept",
            &project,
            json!({
                "causal_identity": begun.job.causal_identity,
                "operation_key": key,
                "reference": reference,
                "target": target,
            }),
        )
    };
    let accept = |key: &str, target: &Value| accept_naming(key, &reference, target);
    // A reference that differs from the read's in any one member names another proposal than the receipt selects.
    let other_references: Vec<Value> = [
        ("database_incarnation_id", json!("0".repeat(32))),
        (
            "candidate_id",
            json!(
                kernel::provisional_result_identity(
                    &begun.job.causal_identity,
                    begun.receipt.generation + 1
                )
                .candidate_id
            ),
        ),
        ("payload_digest", json!("0".repeat(64))),
    ]
    .into_iter()
    .map(|(member, value)| {
        let mut other = reference.clone();
        other[member] = value;
        other
    })
    .collect();
    let disabled = json!({ "kind": "terminal", "terminal": "disabled" });

    // A disclosure record admits no acceptance; only the acceptance record does.
    write_owner_record(
        daemon.data_home(),
        daemon::memory_reviewer::activation::IDENTITY_RECORD,
        &json!({ "schema": 1 }),
    );
    let tip = kernel.tip().unwrap();
    assert_eq!(daemon.call(accept("caller-1", &target)).await, disabled);
    let memstore_incarnation = store.memory_reviewer_store_incarnation().unwrap();
    let record = |kernel_incarnation: &str| {
        json!({
            "schema": 1,
            "kernel_incarnation": kernel_incarnation,
            "memstore_incarnation": memstore_incarnation,
            "evidence": "owner review of the actual-evidence record",
        })
    };
    write_owner_record(
        daemon.data_home(),
        daemon::memory_reviewer::activation::ACCEPTANCE_RECORD,
        &record("another-incarnation"),
    );
    assert_eq!(
        daemon.call(accept("caller-1", &target)).await,
        disabled,
        "a record for another store pair is closed"
    );
    assert_eq!(
        daemon
            .call(accept_naming("caller-1", &other_references[1], &target))
            .await,
        disabled,
        "a closed gate answers before the reference is judged"
    );
    assert_eq!(kernel.tip().unwrap(), tip, "a closed gate writes nothing");
    write_owner_record(
        daemon.data_home(),
        daemon::memory_reviewer::activation::ACCEPTANCE_RECORD,
        &record(&kernel_incarnation),
    );

    for other in &other_references {
        assert_eq!(
            daemon.call(accept_naming("caller-0", other, &target)).await,
            json!({ "kind": "terminal", "terminal": "not_selected" }),
            "{other}"
        );
    }
    assert_eq!(
        kernel.tip().unwrap(),
        tip,
        "an acceptance that names another proposal writes nothing"
    );

    let read = || {
        daemon.call(envelope(
            "review.read",
            &project,
            json!({ "causal_identity": begun.job.causal_identity }),
        ))
    };
    let active_holds = || kernel.list_active_review_holds(now_ms(), 16).unwrap().len();
    assert_eq!(read().await["kind"], json!("proposal"));
    assert_eq!(
        active_holds(),
        1,
        "the refused acceptances left the proposal's review hold"
    );
    let settled = daemon.call(accept("caller-1", &target)).await;
    assert_eq!(
        (&settled["kind"], &settled["replayed"]),
        (&json!("settled"), &json!(false)),
        "{settled}"
    );
    // The settlement is the decision the review hold waited for: the hold ends with the acceptance, its place in the project's allowance returns, and the proposal reads as a review that ended.
    assert_eq!(active_holds(), 0, "the acceptance ended the review hold");
    assert_eq!(
        read().await,
        json!({ "kind": "terminal", "terminal": "review_expired" })
    );
    let settlement = &settled["settlement"];
    assert_eq!(settlement["action"], json!("create"));
    assert_eq!(settlement["target"], target);
    assert_eq!(settlement["effect"]["kind"], json!("created"));
    assert_eq!(
        settlement["effect"]["admission"]["effective_maturity"],
        json!("candidate")
    );
    let object_id = settlement["effect"]["object_id"].as_str().unwrap();
    let (_, states) = kernel.object_states(&[object_id.to_string()]).unwrap();
    let created_row = states[0].clone().unwrap();
    assert_eq!(
        (
            created_row.object.object_kind.as_str(),
            created_row.scope_id.as_deref()
        ),
        ("decision", Some(scope.as_str())),
        "the decision is scoped to the bound project"
    );

    // Another key replays the same settlement, and so does the committing key; the first key for another target conflicts.
    let replay = daemon.call(accept("caller-2", &target)).await;
    assert_eq!(replay["replayed"], json!(true));
    assert_eq!(&replay["settlement"], settlement);
    let credential_shaped = daemon.call(accept("AKIAQ7RSTUVWXYZ23456", &target)).await;
    assert_eq!(
        (
            &credential_shaped["replayed"],
            &credential_shaped["settlement"]
        ),
        (&json!(true), settlement),
        "a key shaped like a credential is an idempotency key like any other: {credential_shaped}"
    );
    let own = daemon.call(accept("caller-1", &target)).await;
    assert_eq!(
        (&own["replayed"], &own["settlement"]),
        (&json!(true), settlement)
    );
    let other = json!({ "kind": "staged_candidate", "candidate_id": "another" });
    assert_eq!(
        daemon.call(accept("caller-1", &other)).await,
        json!({ "kind": "terminal", "terminal": "conflict" })
    );
    assert_eq!(
        daemon.call(accept("caller-3", &other)).await,
        json!({ "kind": "terminal", "terminal": "changed" }),
        "a target that is not the proposal's cannot redirect the settlement"
    );

    // An unknown job has no selection; a settled proposal replays after its review hold ends.
    let unknown = envelope(
        "review.accept",
        &project,
        json!({ "causal_identity": "b".repeat(64), "operation_key": "k".repeat(128), "reference": reference, "target": target }),
    );
    assert_eq!(
        daemon.call(unknown).await,
        json!({ "kind": "terminal", "terminal": "not_selected" })
    );
    let review = kernel::MemoryReviewerHoldBinding {
        project_digest: digest.clone(),
        kernel_incarnation: kernel_incarnation.clone(),
        memstore_incarnation: memstore_incarnation.clone(),
        subject: settlement["proposal_id"].as_str().unwrap().to_string(),
        generation: 1,
    };
    assert_eq!(kernel.lookup_review_hold(&review, now).unwrap(), None);
    let after_hold = daemon.call(accept("caller-5", &target)).await;
    assert_eq!(
        (&after_hold["replayed"], &after_hold["settlement"]),
        (&json!(true), settlement)
    );

    // Removing the record is the stop path: acceptance is disabled again, and the recorded decision stands.
    std::fs::remove_file(
        daemon
            .data_home()
            .join(daemon::memory_reviewer::activation::ACTIVATION_DIR)
            .join(daemon::memory_reviewer::activation::ACCEPTANCE_RECORD),
    )
    .unwrap();
    assert_eq!(daemon.call(accept("caller-4", &target)).await, disabled);
    assert!(
        kernel.object_states(&[object_id.to_string()]).unwrap().1[0]
            .as_ref()
            .unwrap()
            .object
            .invalidated_commit_seq
            .is_none()
    );

    // Bodies are strict.
    for body in [
        json!({ "causal_identity": begun.job.causal_identity, "operation_key": "k", "reference": reference, "target": target, "extra": 1 }),
        json!({ "causal_identity": "z", "operation_key": "k", "reference": reference, "target": target }),
        json!({ "causal_identity": begun.job.causal_identity, "operation_key": "", "reference": reference, "target": target }),
        json!({ "causal_identity": begun.job.causal_identity, "operation_key": "with space", "reference": reference, "target": target }),
        json!({ "causal_identity": begun.job.causal_identity, "operation_key": "k", "reference": reference }),
        json!({ "causal_identity": begun.job.causal_identity, "operation_key": "k".repeat(129), "reference": reference, "target": target }),
        json!({ "causal_identity": begun.job.causal_identity, "operation_key": "ké", "reference": reference, "target": target }),
        json!({ "causal_identity": begun.job.causal_identity, "operation_key": "k", "reference": reference, "target": { "kind": "staged_candidate", "candidate_id": "c", "extra": 1 } }),
        json!({ "causal_identity": begun.job.causal_identity, "operation_key": "k", "reference": reference, "target": target, "v": 1 }),
        json!({ "causal_identity": begun.job.causal_identity, "operation_key": "k", "target": target }),
        json!({ "causal_identity": begun.job.causal_identity, "operation_key": "k", "reference": { "candidate_id": reference["candidate_id"], "payload_digest": reference["payload_digest"] }, "target": target }),
        json!({ "causal_identity": begun.job.causal_identity, "operation_key": "k", "reference": { "database_incarnation_id": reference["database_incarnation_id"], "candidate_id": reference["candidate_id"], "payload_digest": reference["payload_digest"], "extra": 1 }, "target": target }),
    ] {
        match daemon
            .outcome(envelope("review.accept", &project, body.clone()))
            .await
        {
            PreparedOutcome::Error { code, .. } => assert_eq!(code, "invalid_params", "{body}"),
            other => panic!("{body}: {other:?}"),
        }
    }
}

/// A daemon whose owner's record admits acceptances, with what the jobs of its reviews are begun under.
struct Accepting {
    daemon: KernelDaemon,
    project: std::path::PathBuf,
    store: std::sync::Arc<memory_store::MemoryStore>,
    kernel: std::sync::Arc<kernel::KernelStore>,
    digest: String,
    incarnation: String,
    generation: u64,
    now: i64,
}

impl Accepting {
    async fn start() -> Self {
        let daemon = KernelDaemon::start().await;
        let project = daemon.project().to_path_buf();
        let store = daemon.memory_store().unwrap();
        let kernel = daemon.store();
        let digest = daemon.project_digest();
        let generation = activate_module_authority(&store, &project);
        commit_memory_domain(&kernel);
        commit_project_scope(&kernel, &digest);
        let incarnation = kernel_incarnation(&kernel);
        write_owner_record(
            daemon.data_home(),
            daemon::memory_reviewer::activation::ACCEPTANCE_RECORD,
            &json!({
                "schema": 1,
                "kernel_incarnation": incarnation,
                "memstore_incarnation": store.memory_reviewer_store_incarnation().unwrap(),
                "evidence": "owner review of the actual-evidence record",
            }),
        );
        Self {
            daemon,
            project,
            store,
            kernel,
            digest,
            incarnation,
            generation,
            now: now_ms(),
        }
    }

    /// Publishes a proposal of the job of `firing`: a create over the job's own subject, or `action` on the live decision `memory`. Returns the body of its acceptance as the proposal's read gives it, but for the operation key.
    async fn publish(&self, firing: u64, change: Option<(ProposalAction, &str)>) -> Value {
        let (kernel, store) = (&self.kernel, &self.store);
        let begun = begin_job(
            kernel,
            store,
            &self.digest,
            &self.incarnation,
            self.generation,
            firing,
            self.now,
        );
        let memory_store::memory_reviewer_jobs::ReviewTarget::StagedSubject {
            candidate_id, ..
        } = &begun.job.target
        else {
            panic!("{:?}", begun.job.target)
        };
        let mut proposed = proposal();
        proposed.target = ProposalTarget::StagedCandidate {
            candidate_id: candidate_id.clone(),
        };
        if let Some((action, memory)) = change {
            let (tip, states) = kernel.object_states(&[memory.to_string()]).unwrap();
            let state = states[0].clone().unwrap();
            proposed.action = action;
            proposed.target = ProposalTarget::Memory(kernel::CanonicalTarget {
                object_id: memory.to_string(),
                source_revision: state.object.source_revision,
                known_as_of: tip,
                commit_token: state.latest_change_commit_seq.unwrap(),
            });
            proposed.new_text = proposed
                .new_text
                .filter(|_| action == ProposalAction::Revise);
        }
        publish_proposal(
            kernel,
            store,
            &self.digest,
            &self.incarnation,
            &begun,
            self.now,
            proposed,
        );
        let job = json!({ "causal_identity": begun.job.causal_identity });
        let read = envelope("review.read", &self.project, job);
        let read = self.daemon.call(read).await;
        json!({
            "causal_identity": begun.job.causal_identity,
            "reference": read["reference"],
            "target": read["proposal"]["target"],
        })
    }

    async fn accept(&self, key: &str, acceptance: &Value) -> Value {
        let mut body = acceptance.clone();
        body["operation_key"] = json!(key);
        let request = envelope("review.accept", &self.project, body);
        self.daemon.call(request).await
    }

    async fn erase(&self, memory: &Value) {
        let erase =
            json!({"op": "erase_decision", "object_id": memory, "operator_id": "operator-1"});
        let key = format!("erase {memory}");
        let erased = self.daemon.commit(&key, vec![erase]).await;
        assert_eq!(erased["receipt"]["replayed"], json!(false), "{erased}");
    }
}

fn terminal(word: &str) -> Value {
    json!({ "kind": "terminal", "terminal": word })
}

/// While the project is archived `review.accept` answers `disabled` and writes nothing, for a proposal that creates a memory, revises one or retires one, whatever the owner's record admits, and for one that settled ahead of the archive; a body with an unknown member or an empty key is refused ahead of it. Behind the restore each settles, and the settled one replays its whole settlement. Rejects a build whose archive stops `kernel.commit` alone, and one that replays a settlement under an archive.
#[tokio::test]
async fn no_proposal_of_an_archived_project_is_accepted() {
    let scene = Accepting::start().await;
    for index in 1..=2 {
        let mut insert = insert_decision(index);
        insert["spec"]["source_id"] = json!(format!("lineage-{index}"));
        let key = format!("write-{index}");
        let written = scene.daemon.commit(&key, vec![insert]).await;
        assert_eq!(state_kind(&written), "available", "{written}");
    }
    let revised = Some((ProposalAction::Revise, "decision-object-1"));
    let retired = Some((ProposalAction::Retire, "decision-object-2"));
    let selected = [
        ("created", scene.publish(1, None).await),
        ("revised", scene.publish(2, revised).await),
        ("retired", scene.publish(3, retired).await),
    ];
    let earlier = scene.publish(4, None).await;
    let mut replay = scene.accept("first", &earlier).await;
    assert_eq!(replay["replayed"], json!(false), "{replay}");
    replay["replayed"] = json!(true);
    let route = scene.daemon.bind_another(9, "cli").await;
    let set = async |archived: bool| {
        let operation =
            json!({"op": "archive_project", "operator_id": "operator-1", "archived": archived});
        let key = format!("archived {archived}");
        let request = commit_request(&scene.project, &key, &key, vec![operation]);
        let answer = scene.daemon.call_on(route, request).await;
        assert_eq!(state_kind(&answer), "available", "{answer}");
    };
    set(true).await;
    let tip = scene.kernel.tip().unwrap();
    for (effect, acceptance) in &selected {
        let refused = scene.accept("first", acceptance).await;
        assert_eq!(refused, terminal("disabled"), "{effect}");
    }
    let again = scene.accept("first", &earlier).await;
    assert_eq!(again, terminal("disabled"), "settled ahead of the archive");
    let mut unknown = earlier.clone();
    unknown["operation_key"] = json!("first");
    unknown["further"] = json!(true);
    let mut unkeyed = earlier.clone();
    unkeyed["operation_key"] = json!("");
    for body in [unknown, unkeyed] {
        let request = envelope("review.accept", &scene.project, body);
        let refused = scene.daemon.outcome(request).await;
        assert!(
            matches!(&refused, PreparedOutcome::Error { code, .. } if *code == "invalid_params"),
            "the body was answered"
        );
    }
    assert_eq!(scene.kernel.tip().unwrap(), tip);
    set(false).await;
    assert_eq!(scene.accept("first", &earlier).await, replay);
    for (effect, acceptance) in &selected {
        let settled = scene.accept("first", acceptance).await;
        assert_eq!(settled["replayed"], json!(false), "{settled}");
        assert_eq!(settled["settlement"]["effect"]["kind"], *effect);
    }
}

/// Behind the erase of the memory that an accepted proposal wrote, every `review.accept` of its job answers `not_selected`: with the selected reference as with another `payload_digest`, for the proposal's target as for another, and under the key that accepted as under a new one. No answer confirms the digest of the erased text, and no send commits to the Kernel store. Where the store cannot read the erase, or cannot record the commit that the answer rests on, the answer is the store's failure for either reference.
#[tokio::test]
async fn an_acceptance_sent_again_behind_the_erase_of_its_memory_answers_one_word_whatever_it_holds()
 {
    let scene = Accepting::start().await;
    let selected = scene.publish(1, None).await;
    let settled = scene.accept("first", &selected).await;
    assert_eq!(settled["replayed"], json!(false), "{settled}");

    // The version that SQLite gives this connection moves with each commit of another one, to any table.
    let db = rusqlite::Connection::open(scene.kernel.db_path_for_test()).unwrap();
    let version = || -> i64 {
        db.pragma_query_value(None, "data_version", |row| row.get(0))
            .unwrap()
    };
    let written = || (scene.kernel.tip().unwrap(), version());
    let stood = written();
    let memory = &settled["settlement"]["effect"]["object_id"];
    scene.erase(memory).await;
    // The erase owes the store's maintenance a write, which would else come at a time of its own.
    scene.kernel.run_staging_maintenance(0).unwrap();
    let behind = written();
    assert!(behind.0 > stood.0 && behind.1 != stood.1, "both show it");

    let mut guess = selected.clone();
    guess["reference"]["payload_digest"] = json!("0".repeat(64));
    let elsewhere = |acceptance: &Value| {
        let mut other = acceptance.clone();
        other["target"] = json!({ "kind": "staged_candidate", "candidate_id": "another" });
        other
    };
    let mut answers = Vec::new();
    for acceptance in [&selected, &guess] {
        for acceptance in [acceptance, &elsewhere(acceptance)] {
            for key in ["first", "new"] {
                answers.push(scene.accept(key, acceptance).await);
            }
        }
    }
    assert_eq!(answers, vec![terminal("not_selected"); 8]);
    assert_eq!(written(), behind);

    let refused_by_the_store = async || {
        for acceptance in [&selected, &guess] {
            for key in ["first", "new"] {
                let answer = scene.accept(key, acceptance).await;
                assert_eq!(answer, terminal("store_unavailable"), "{key}");
            }
        }
    };
    // The read of the erase itself fails, and nothing else that a replay of the settlement reads.
    db.execute_batch("ALTER TABLE change_event RENAME TO away")
        .unwrap();
    refused_by_the_store().await;
    db.execute_batch("ALTER TABLE away RENAME TO change_event")
        .unwrap();
    let again = scene.accept("new", &selected).await;
    assert_eq!(again, terminal("not_selected"));

    // A commit behind the erase that the store could not record leaves the tip an answer rests on unrecorded.
    scene.kernel.fail_commit_record_writes_for_test(true);
    let beside = scene.daemon.commit("beside", vec![insert_decision(1)]);
    let beside = beside.await;
    assert_eq!(state_kind(&beside), "unavailable", "{beside}");
    let behind = written();
    refused_by_the_store().await;
    scene.kernel.fail_commit_record_writes_for_test(false);
    let again = scene.accept("new", &selected).await;
    assert_eq!(again, terminal("not_selected"));
    assert_eq!(written(), behind);
}

/// The erase marks the settlement of the acceptance that wrote the memory, and no other: a revise sent again behind the erase of the revision it wrote is not selected, while a revise whose memory stands, and a retire whose target was erased, are answered with their first settlement. Once the sweep has retired the job of the second revise, its acceptance names a job without a receipt, and is not selected either.
#[tokio::test]
async fn only_the_erase_of_the_memory_that_an_acceptance_wrote_marks_its_settlement() {
    use memory_store::memory_reviewer_jobs::MEMORY_REVIEWER_SETTLED_RETENTION_MS;
    let scene = Accepting::start().await;
    for index in 1..=3 {
        let mut insert = insert_decision(index);
        insert["spec"]["source_id"] = json!(format!("lineage-{index}"));
        let key = format!("write-{index}");
        let written = scene.daemon.commit(&key, vec![insert]).await;
        assert_eq!(state_kind(&written), "available", "{written}");
    }
    let (revise, retire) = (ProposalAction::Revise, ProposalAction::Retire);
    let changes = [
        ("decision-object-1", revise, "revised"),
        ("decision-object-2", revise, "revised"),
        ("decision-object-3", retire, "retired"),
    ];
    let mut accepted = Vec::new();
    for (firing, (memory, action, effect)) in (1..).zip(changes) {
        let acceptance = scene.publish(firing, Some((action, memory))).await;
        let settled = scene.accept("first", &acceptance).await;
        assert_eq!(settled["replayed"], json!(false), "{settled}");
        let settlement = settled["settlement"].clone();
        assert_eq!(settlement["effect"]["kind"], effect, "{settlement}");
        accepted.push((acceptance, settlement));
    }
    let [erased, standing, retired] = &accepted[..] else {
        panic!("{accepted:?}")
    };
    // The revision that the first revise wrote, and the memory that the retire retired.
    for (_, settlement) in [erased, retired] {
        scene.erase(&settlement["effect"]["object_id"]).await;
    }
    let tip = scene.kernel.tip().unwrap();
    let again = scene.accept("first", &erased.0).await;
    assert_eq!(again, terminal("not_selected"));
    for (acceptance, settlement) in [standing, retired] {
        for key in ["first", "new"] {
            let again = scene.accept(key, acceptance).await;
            let replayed = json!({ "kind": "settled", "replayed": true, "settlement": settlement });
            assert_eq!(again, replayed, "{key}");
        }
    }

    let sweep_at = scene.now + 2 * MEMORY_REVIEWER_SETTLED_RETENTION_MS;
    scene.store.expire_memory_reviewer_work(sweep_at).unwrap();
    let swept = scene.store.retire_settled_memory_reviewer_jobs(sweep_at);
    assert_eq!(swept.unwrap(), 3);
    let again = scene.accept("first", &standing.0).await;
    assert_eq!(again, terminal("not_selected"));
    assert_eq!(scene.kernel.tip().unwrap(), tip);
}

/// An erase that commits while an acceptance of the same proposal waits for the writer is seen by it: the acceptance asked for the mark ahead of that commit, and answers `not_selected` in place of the settlement it finds, and in place of the refusal of another target. Where its second read of the mark gets no reader within its budget, it answers the store's failure and not the settlement: the third proposal's call waits out that budget, about five seconds. The scenes wait on counts of the whole store, so the daemon ends ahead of the first of them, and each acceptance is a call of the function that the daemon's handler calls.
#[tokio::test]
async fn an_acceptance_that_an_erase_overtakes_answers_as_behind_it() {
    use daemon::memory_reviewer::settlement::{
        AcceptRefusal, ReadRefusal, accept_selected_proposal,
    };
    let scene = Accepting::start().await;
    let (kernel, store) = (&scene.kernel, &scene.store);
    let memstore = store.memory_reviewer_store_incarnation().unwrap();
    let elsewhere = ProposalTarget::StagedCandidate {
        candidate_id: "another".to_string(),
    };
    let not_selected = Err(AcceptRefusal::Receipt(ReadRefusal::NotSelected));
    let late = kernel::AcceptanceError::Store(kernel::KernelError::Deadline).to_string();
    let no_reader = Err(AcceptRefusal::Receipt(ReadRefusal::Store(late)));
    let scenes = [
        (1, scene.publish(1, None).await, None, &not_selected),
        (
            2,
            scene.publish(2, None).await,
            Some(elsewhere),
            &not_selected,
        ),
        (3, scene.publish(3, None).await, None, &no_reader),
    ];
    // Shutdown joins every task of the daemon and every pass that a task runs on another thread, the MemoryReviewer's cleanup among them. From here on the threads of this test alone ask the store for a writer or a reader.
    let _data = scene.daemon.shutdown_keeping_data().await;
    for (firing, selected, other, expected) in scenes {
        let identity = selected["causal_identity"].as_str().unwrap();
        let receipt = store.lookup_memory_reviewer_receipt(PROJECT, identity);
        let receipt = receipt.unwrap();
        let reference = serde_json::from_value(selected["reference"].clone()).unwrap();
        let own: ProposalTarget = serde_json::from_value(selected["target"].clone()).unwrap();
        let accept_under = |key, target: &ProposalTarget| {
            let live = (scene.incarnation.as_str(), memstore.as_str());
            let receipt = receipt.clone();
            accept_selected_proposal(kernel, receipt, live, identity, key, &reference, target)
        };
        // From the second proposal on, another's memory was erased: a proposal that no acceptance took is not marked.
        let settled = accept_under("first", &own);
        assert!(
            matches!(&settled, Ok(first) if !first.replayed),
            "{settled:?}"
        );
        let kernel::SettlementEffect::Created { object_id, .. } =
            settled.unwrap().settlement.effect
        else {
            panic!("proposal {firing} wrote no memory")
        };
        let target = other.unwrap_or(own);
        let accept = || accept_under("new", &target);
        assert_ne!(accept(), not_selected, "ahead of the erase");
        let overtaken = std::thread::scope(|scope| {
            let (answer, answered) = std::sync::mpsc::channel();
            let (release, released) = std::sync::mpsc::channel::<()>();
            let intent = kernel::CommitIntent {
                producer: "memory_reviewer-test".to_string(),
                operation_key: format!("erase-{firing}"),
                request_digest: "2".repeat(64),
                actor: "test".to_string(),
                cause: "fixture".to_string(),
            };
            let erased = kernel.commit(intent, |envelope| {
                let target = kernel::RemediationTarget::DecisionPayload { object_id };
                envelope.remediate_text(target, "operator-1", scene.now)?;
                let taken = kernel.plain_reader_acquisitions_for_test();
                let asked = kernel.plain_writer_requests_for_test();
                let call = scope.spawn(move || answer.send(accept()).is_ok());
                // The call has asked for the mark once it takes a second reader; then it waits for the writer, which this commit holds. The bound ends a call that never takes one.
                let bound = std::time::Instant::now() + std::time::Duration::from_secs(30);
                while kernel.plain_reader_acquisitions_for_test() < taken + 2 {
                    let waits = !call.is_finished() && std::time::Instant::now() < bound;
                    assert!(waits, "the call took no second reader");
                    std::thread::yield_now();
                }
                if *expected == no_reader {
                    // The call asks for the writer with no reader in its hand, and this commit holds the writer. From that request on every reader is held until the call has answered, so its second read of the mark gets none.
                    while kernel.plain_writer_requests_for_test() == asked {
                        let waits = !call.is_finished() && std::time::Instant::now() < bound;
                        assert!(waits, "the call asked for no writer");
                        std::thread::yield_now();
                    }
                    let (held, is_held) = std::sync::mpsc::channel();
                    scope.spawn(move || {
                        kernel.with_readers_held_for_test(|| {
                            held.send(()).unwrap();
                            let _ = released.recv();
                        })
                    });
                    let all_held = is_held.recv_timeout(std::time::Duration::from_secs(30));
                    all_held.expect("a reader stayed taken behind the first reads of the call");
                }
                Ok(String::new())
            });
            erased.unwrap();
            // A call that waits for a reader past its budget fails here; the holder ends with `release`.
            let given = answered.recv_timeout(std::time::Duration::from_secs(30));
            drop(release);
            given.expect("the call has not answered")
        });
        assert_eq!(overtaken, *expected, "proposal {firing}");
    }
}

/// An acceptance names the proposal its caller read. A job retired ninety days after its queue deadline frees its causal identity, and a later job of the same inputs selects another proposal at the same target; an acceptance built from the read of the retired job's proposal answers `not_selected` and writes nothing, and an acceptance built from the read of the later proposal settles it.
#[tokio::test]
async fn an_accept_built_from_a_retired_jobs_read_is_not_selected_once_a_later_job_holds_the_identity()
 {
    use memory_store::memory_reviewer_jobs::MEMORY_REVIEWER_SETTLED_RETENTION_MS;
    let Accepting {
        daemon,
        project,
        store,
        kernel,
        digest,
        incarnation: kernel_incarnation,
        generation,
        now,
    } = Accepting::start().await;
    let first = begin_job(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        generation,
        1,
        now,
    );
    let identity = first.job.causal_identity.clone();
    let memory_store::memory_reviewer_jobs::ReviewTarget::StagedSubject { candidate_id, .. } =
        &first.job.target
    else {
        panic!("{:?}", first.job.target)
    };
    let subject_target = kernel::ProposalTarget::StagedCandidate {
        candidate_id: candidate_id.clone(),
    };
    publish_proposal(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        &first,
        now,
        ReviewProposal {
            target: subject_target.clone(),
            ..proposal()
        },
    );
    let read = || {
        envelope(
            "review.read",
            &project,
            json!({ "causal_identity": identity }),
        )
    };
    let read_first = daemon.call(read()).await;
    assert_eq!(read_first["kind"], json!("proposal"), "{read_first}");

    // The sweep deletes the settled job ninety days after its queue deadline, and its identity names no job.
    let retire_at = first.job.queue_deadline_ms + MEMORY_REVIEWER_SETTLED_RETENTION_MS;
    store.expire_memory_reviewer_work(retire_at).unwrap();
    assert_eq!(
        store
            .retire_settled_memory_reviewer_jobs(retire_at)
            .unwrap(),
        1
    );
    assert_eq!(
        daemon.call(read()).await,
        json!({ "kind": "terminal", "terminal": "not_selected" })
    );

    // The same inputs enqueue again and the later run selects another proposal at the same target.
    let second = begin_job_again(&store, &kernel_incarnation, generation, &first.job, now);
    assert!(second.receipt.generation > first.receipt.generation);
    publish_proposal(
        &kernel,
        &store,
        &digest,
        &kernel_incarnation,
        &second,
        now,
        ReviewProposal {
            target: subject_target,
            new_text: Some("the workspace builds with cargo".to_string()),
            ..proposal()
        },
    );
    let read_second = daemon.call(read()).await;
    assert_eq!(read_second["kind"], json!("proposal"), "{read_second}");
    assert_eq!(
        read_second["proposal"]["target"],
        read_first["proposal"]["target"]
    );
    assert_ne!(read_second["reference"], read_first["reference"]);

    let accept = |key: &str, read: &Value| {
        envelope(
            "review.accept",
            &project,
            json!({
                "causal_identity": identity,
                "operation_key": key,
                "reference": read["reference"],
                "target": read["proposal"]["target"],
            }),
        )
    };
    let tip = kernel.tip().unwrap();
    assert_eq!(
        daemon.call(accept("late", &read_first)).await,
        json!({ "kind": "terminal", "terminal": "not_selected" }),
        "an acceptance of the retired job's proposal applies nothing"
    );
    assert_eq!(kernel.tip().unwrap(), tip);
    // A route whose memory is off lists and reads none of what is stored, and settles the acceptance all the same: its
    // gate is the owner's record.
    std::fs::create_dir_all(project.join(".eidnara")).unwrap();
    let off = json!({"memory": {"enabled": false}}).to_string();
    std::fs::write(project.join(".eidnara/eidnara.jsonc"), off).unwrap();
    let off = daemon.bind_root(9, &project).await;
    for request in [read(), envelope("review.list", &project, json!({}))] {
        assert_eq!(
            daemon.call_on(off, request).await,
            json!({ "kind": "terminal", "terminal": "disabled" })
        );
    }
    let settled = daemon.call_on(off, accept("current", &read_second)).await;
    assert_eq!(
        (&settled["kind"], &settled["replayed"]),
        (&json!("settled"), &json!(false)),
        "{settled}"
    );
    assert_eq!(
        settled["settlement"]["proposal_id"],
        read_second["reference"]["candidate_id"]
    );

    // The delete of the project overwrites the decision that the settlement wrote, and the acceptance is answered as
    // behind an erase of that memory alone.
    let delete = json!({"op": "erase_project", "operator_id": "operator-1"});
    let mut delete = commit_request(&project, "delete", "delete", vec![delete]);
    delete["deadline_ms"] = json!(30_000);
    let deleted = daemon.call(delete).await;
    assert_eq!(deleted["state"]["kind"], "available", "{deleted}");
    // Under this cause a batch can have left the decision its text.
    assert_ne!(deleted["erase"]["cause"], "records", "{deleted}");
    assert_eq!(
        daemon.call(accept("current", &read_second)).await,
        json!({ "kind": "terminal", "terminal": "not_selected" })
    );
}

/// Records one serve of `objects` for `session` under `project_digest`, read at the current tip.
fn serve(
    daemon: &KernelDaemon,
    project_digest: &str,
    key: &str,
    session: &str,
    objects: &[&str],
    recorded_at: i64,
) {
    let kernel = daemon.store();
    let served_commit_seq = kernel.tip().unwrap();
    kernel
        .commit(daemon::kernel_route_fixtures::intent(key), |envelope| {
            envelope.insert_use_outcome(kernel::UseOutcomeSpec {
                project_digest: project_digest.to_owned(),
                harness: "test".to_owned(),
                session_id: session.to_owned(),
                served_set_digest: kernel::served_set_digest(objects.iter().copied()),
                composition_revision: 1,
                served_commit_seq,
                session_role: kernel::SessionRole::Primary,
                recorded_at,
                decision_object_ids: objects.iter().map(|id| (*id).to_owned()).collect(),
            })?;
            Ok(String::new())
        })
        .unwrap();
}

/// `review.use_outcome` counts the bound project's unretired serves of one decision and those a later `contradict` followed, at one snapshot: two serves with a contradiction between them answer (2, 1), a retired serve and another project's serve are not counted, and a decision never served answers (0, 0). A root the binding does not accept answers `project_mismatch` before the body is read. It reads through the kernel-route scope alone, so a root without MODULE memories authority, where `review.list` is `disabled`, still answers; an observational route receives the same answer; an unknown or misspelled field is `invalid_params`.
#[tokio::test]
async fn review_use_outcome_counts_serves_and_later_disputes_of_one_decision() {
    let daemon = KernelDaemon::start().await;
    let project = daemon.project().to_path_buf();
    let kernel = daemon.store();
    daemon::kernel_route_fixtures::seed_domain(&kernel);
    let created = daemon
        .commit("create", vec![support::kernel_daemon::insert_decision(1)])
        .await;
    assert_eq!(created["state"]["kind"], "available", "{created}");
    let decision = "decision-object-1";
    let now = now_ms();
    let digest = daemon.project_digest();
    serve(&daemon, &digest, "serve-1", "ses-1", &[decision], now);
    let contradicted = daemon
        .commit(
            "contradict",
            vec![json!({
                "op": "disposition",
                "object_id": decision,
                "event": "contradict",
                "evidence_ref": {
                    "path": "src/lib.rs",
                    "git_object_id": "0123456789abcdef0123456789abcdef01234567",
                },
            })],
        )
        .await;
    assert_eq!(contradicted["state"]["kind"], "available", "{contradicted}");
    serve(&daemon, &digest, "serve-2", "ses-2", &[decision], now);
    serve(&daemon, &digest, "serve-3", "ses-3", &[decision], 0);
    serve(
        &daemon,
        &"b".repeat(64),
        "foreign",
        "ses-4",
        &[decision],
        now,
    );
    assert_eq!(
        kernel
            .expire_use_outcomes(kernel::USE_OUTCOME_RETENTION_MS + 1)
            .unwrap()
            .retired,
        1
    );

    let counts = |object_id: &str| {
        envelope(
            "review.use_outcome",
            &project,
            json!({ "object_id": object_id }),
        )
    };
    assert_eq!(
        daemon
            .call(envelope("review.list", &project, json!({})))
            .await,
        json!({ "kind": "terminal", "terminal": "disabled" })
    );
    let answer = daemon.call(counts(decision)).await;
    assert_eq!(
        answer,
        json!({
            "kind": "counts",
            "object_id": decision,
            "served_sessions": 2,
            "disputed_after_serve": 1,
        })
    );
    assert_eq!(
        daemon.call(counts("never-served")).await,
        json!({
            "kind": "counts",
            "object_id": "never-served",
            "served_sessions": 0,
            "disputed_after_serve": 0,
        })
    );
    let observer = daemon.bind_another(9, daemon::OBSERVATIONAL_HARNESS).await;
    assert_eq!(daemon.call_on(observer, counts(decision)).await, answer);
    for body in [
        json!({ "object_id": decision, "limit": 1 }),
        json!({ "object": decision }),
        json!({ "object_id": "" }),
        json!({ "object_id": "x".repeat(513) }),
    ] {
        let request = envelope("review.use_outcome", &project, body.clone());
        let PreparedOutcome::Error { code, .. } = daemon.outcome(request).await else {
            panic!("{body}");
        };
        assert_eq!(code, "invalid_params", "{body}");
    }
    let elsewhere = daemon.data_home().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    for body in [
        json!({ "object_id": decision }),
        json!({ "object_id": "" }),
        json!({ "object": decision }),
    ] {
        let mismatch = daemon
            .call(envelope("review.use_outcome", &elsewhere, body.clone()))
            .await;
        assert_eq!(mismatch["state"]["kind"], "invalid", "{body}: {mismatch}");
        assert_eq!(mismatch["state"]["reason"], "project_mismatch", "{body}");
        assert!(mismatch.get("served_sessions").is_none(), "{body}");
    }
}

#[tokio::test]
async fn review_use_outcome_reads_the_kernel_under_a_bounded_budget() {
    let daemon = KernelDaemon::start().await;
    let project = daemon.project().to_path_buf();
    let kernel = daemon.store();
    let laid = daemon.commit("laid", vec![insert_decision(0)]).await;
    assert_eq!(state_kind(&laid), "available", "{laid}");
    let controlled = kernel.controlled_acquisitions_for_test();
    let answer = daemon
        .call(envelope(
            "review.use_outcome",
            &project,
            json!({ "object_id": "decision-object-0" }),
        ))
        .await;
    assert_eq!(answer["kind"], "counts", "{answer}");
    // One read holds the judgment of the row and its counts, so nothing is committed between the two.
    assert_eq!(
        kernel.controlled_acquisitions_for_test(),
        controlled + 1,
        "the count read took an unbounded reader or a second one"
    );
}
