//! `retrieval.query` execution over a projection populated from a live kernel.

mod support;

use std::collections::BTreeSet;
use std::num::NonZeroUsize;
use std::time::Duration;

use daemon::query_route::{
    DenseLane, ExactAuthority, ExhaustiveProducer, LaneStatus, Phase, QueryFailure,
    QueryRouteLimits, Terminal, admit_lanes, execute, select,
};
use daemon::search_projection::SearchProjection;
use kernel::{ArtifactDestination, ProjectScope};
use retrieval::dense::codec;
use retrieval::eligibility::{Authority, live_candidates};
use retrieval::fusion::Lane;
use retrieval::install_identity;
use serde_json::{Value, json};
use support::query_route::{
    ALL_PHASES, DIMENSION, FOREIGN, Fixture, GENERATION, NOW_MS, QUERY, entry_ids, insert, intent,
    limits, projection_identity, query_vector, request_budget, unit,
};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_healthy_query_completes_fused_in_the_oracles_order() {
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let mut phases = Vec::new();
    let outcome = fixture
        .run(&limits(), budget.shared(), QUERY, |phase| {
            phases.push(phase)
        })
        .unwrap();
    assert_eq!(phases, ALL_PHASES.to_vec());
    assert_eq!(outcome.body["kind"], "fused");
    assert_eq!(outcome.body["degraded"], false);
    assert_eq!(outcome.body["truncated"], false);
    assert_eq!(
        outcome.statuses,
        [
            LaneStatus::Complete,
            LaneStatus::Complete,
            LaneStatus::Undeclared
        ]
    );
    let ids = entry_ids(&outcome.body);
    assert!(!ids.is_empty(), "{}", outcome.body);
    assert_eq!(ids, fixture.oracle(budget.shared()));
    assert!(
        ids.iter()
            .zip(outcome.fused.entries())
            .all(|(id, entry)| *id == entry.occurrence().to_string())
    );
    let first = &outcome.body["entries"][0];
    assert_eq!(first["position"], 1);
    assert!(
        outcome
            .fused
            .entries()
            .iter()
            .any(|entry| entry.lane(Lane::Exact).is_some()),
        "the id mention feeds the exact lane"
    );
    assert!(
        outcome
            .fused
            .entries()
            .iter()
            .any(|entry| entry.lane(Lane::Lexical).is_some()),
        "the prose feeds the lexical lane"
    );
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancellation_and_deadline_are_observed_in_every_phase() {
    let fixture = Fixture::build().await;
    for target in ALL_PHASES {
        let (token, budget) = request_budget(10_000);
        let mut reached = Vec::new();
        let outcome = fixture.run(&limits(), budget.shared(), QUERY, |phase| {
            reached.push(phase);
            if phase == target {
                token.cancel();
            }
        });
        assert_eq!(
            outcome.err(),
            Some(QueryFailure::Terminal(Terminal::Cancelled)),
            "cancelled at {target:?}"
        );
        assert_eq!(reached.last(), Some(&target), "{reached:?}");
    }
    for target in ALL_PHASES {
        let (_token, budget) = request_budget(600);
        let mut reached = Vec::new();
        let outcome = fixture.run(&limits(), budget.shared(), QUERY, |phase| {
            reached.push(phase);
            if phase == target {
                std::thread::sleep(Duration::from_millis(700));
            }
        });
        assert_eq!(
            outcome.err(),
            Some(QueryFailure::Terminal(Terminal::Deadline)),
            "deadline at {target:?}"
        );
        assert_eq!(reached.last(), Some(&target), "{reached:?}");
    }
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn claim_validation_stops_waiting_for_a_held_connection_when_the_budget_ends() {
    const HOLD: Duration = Duration::from_secs(3);
    let fixture = Fixture::build().await;
    let held_during_claim_validation = |budget_ms: u64, cancel_after: Option<Duration>| {
        let (token, budget) = request_budget(budget_ms);
        std::thread::scope(|scope| {
            let mut holding = false;
            let started = std::time::Instant::now();
            let outcome = fixture.run(&limits(), budget.shared(), QUERY, |phase| {
                if phase != Phase::ClaimValidation || holding {
                    return;
                }
                holding = true;
                let (acquired, wait) = std::sync::mpsc::channel();
                let projection = &fixture.projection;
                scope.spawn(move || {
                    projection
                        .read(|_| {
                            acquired.send(()).unwrap();
                            std::thread::sleep(HOLD);
                            Ok(())
                        })
                        .unwrap();
                });
                wait.recv().unwrap();
                if let Some(delay) = cancel_after {
                    let token = token.clone();
                    scope.spawn(move || {
                        std::thread::sleep(delay);
                        token.cancel();
                    });
                }
            });
            assert!(holding, "the query reached claim validation");
            (outcome.err(), started.elapsed())
        })
    };
    let (deadline, waited) = held_during_claim_validation(400, None);
    assert_eq!(deadline, Some(QueryFailure::Terminal(Terminal::Deadline)));
    assert!(waited < HOLD - Duration::from_secs(1), "{waited:?}");
    let (cancelled, waited) =
        held_during_claim_validation(10_000, Some(Duration::from_millis(200)));
    assert_eq!(cancelled, Some(QueryFailure::Terminal(Terminal::Cancelled)));
    assert!(waited < HOLD - Duration::from_secs(1), "{waited:?}");
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn revalidation_excludes_retired_and_foreign_occurrences() {
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let before = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    let before_ids = entry_ids(&before.body);
    fixture.retire("other").await;
    let after = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    let after_ids = entry_ids(&after.body);
    assert!(
        after_ids.len() < before_ids.len(),
        "{before_ids:?} vs {after_ids:?}"
    );
    assert!(after_ids.iter().all(|id| before_ids.contains(id)));
    assert_eq!(after.body["degraded"], false);

    let foreign = ProjectScope::new(FOREIGN).unwrap();
    let outcome = fixture.run_with_scope(&foreign, budget.shared()).unwrap();
    assert_eq!(outcome.body["kind"], "fused");
    assert!(entry_ids(&outcome.body).is_empty(), "{}", outcome.body);
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn revalidation_refuses_verdicts_joined_across_a_moved_kernel_snapshot() {
    let fixture = Fixture::build().await;
    let mut one_per_batch = limits();
    one_per_batch.validation_batch = NonZeroUsize::new(1).unwrap();
    let (_token, budget) = request_budget(10_000);
    let mut revalidation_checks = 0;
    let outcome = fixture.run(&one_per_batch, budget.shared(), QUERY, |phase| {
        if phase == Phase::Revalidation {
            revalidation_checks += 1;
            if revalidation_checks == 2 {
                fixture.move_kernel_snapshot();
            }
        }
    });
    assert_eq!(
        outcome.err(),
        Some(QueryFailure::Unavailable("snapshot_changed")),
        "verdicts from two kernel snapshots are never joined into one answer"
    );
    assert!(revalidation_checks >= 2, "{revalidation_checks}");
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn exact_lane_positions_and_bounds_count_only_eligible_rows() {
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let both = fixture
        .run(&limits(), budget.shared(), "id:rule id:other", |_| {})
        .unwrap();
    let rule_only = fixture
        .run(&limits(), budget.shared(), "id:rule", |_| {})
        .unwrap();
    let both_rows = entry_ids(&both.body).len();
    let rule_rows = entry_ids(&rule_only.body).len();
    assert!(rule_rows > 0 && rule_rows < both_rows, "{}", both.body);
    fixture.retire("other").await;

    let outcome = fixture
        .run(&limits(), budget.shared(), "id:rule id:other", |_| {})
        .unwrap();
    assert_eq!(entry_ids(&outcome.body), entry_ids(&rule_only.body));
    assert_eq!(outcome.fused.entries().len(), rule_rows);
    for (index, entry) in outcome.body["entries"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        let position = index + 1;
        assert_eq!(entry["position"], position, "{}", outcome.body);
        assert_eq!(
            entry["lanes"]["exact"]["position"], position,
            "a retired row earns no lane position: {}",
            outcome.body
        );
    }
    assert_eq!(outcome.body["degraded"], false);

    let mut union = limits();
    union.fused_union = NonZeroUsize::new(rule_rows).unwrap();
    let outcome = fixture
        .run(&union, budget.shared(), "id:rule id:other", |_| {})
        .unwrap();
    assert_eq!(
        entry_ids(&outcome.body).len(),
        rule_rows,
        "a retired row consumes no union slot: {}",
        outcome.body
    );
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_projection_connection_is_free_while_the_exact_lane_is_admitted() {
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let mut probed = Vec::new();
    let outcome = fixture.run(&limits(), budget.shared(), QUERY, |phase| {
        if matches!(
            phase,
            Phase::Admission | Phase::Fusion | Phase::Revalidation
        ) {
            let (_token, other) = request_budget(500);
            let read = fixture
                .projection
                .read_under(other.shared(), |conn| retrieval::read_identity(conn));
            probed.push((phase, read.is_ok()));
        }
    });
    outcome.unwrap();
    assert_eq!(
        probed,
        vec![
            (Phase::Admission, true),
            (Phase::Fusion, true),
            (Phase::Revalidation, true)
        ]
    );
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stored_identifier_outside_the_contract_makes_the_lane_unavailable() {
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let healthy = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    let lexical_id = healthy
        .fused
        .entries()
        .iter()
        .find(|entry| entry.lane(Lane::Lexical).is_some())
        .map(|entry| entry.occurrence().to_string())
        .unwrap();
    fixture.corrupt_lexical_copy(&lexical_id);

    let outcome = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    assert_eq!(
        outcome.statuses[1],
        LaneStatus::Unavailable("identity"),
        "{}",
        outcome.body
    );
    assert_eq!(outcome.statuses[0], LaneStatus::Complete);
    assert_eq!(outcome.body["degraded"], true);
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_bound_saturates_before_its_protected_work() {
    let fixture = Fixture::build().await;
    let run = |limits: &QueryRouteLimits, query: &str| {
        let (_token, budget) = request_budget(10_000);
        let mut reached = Vec::new();
        let outcome = fixture.run(limits, budget.shared(), query, |phase| reached.push(phase));
        (outcome, reached)
    };
    let (full, _) = run(&limits(), QUERY);
    let full = full.unwrap();
    let total = entry_ids(&full.body).len();
    assert!(total >= 2, "{}", full.body);
    let lexical_hits = full
        .fused
        .entries()
        .iter()
        .filter(|entry| entry.lane(Lane::Lexical).is_some())
        .count();
    assert!(lexical_hits >= 2, "{}", full.body);

    let mut rows = limits();
    rows.result_rows = NonZeroUsize::new(1).unwrap();
    let (outcome, _) = run(&rows, QUERY);
    let outcome = outcome.unwrap();
    assert_eq!(entry_ids(&outcome.body).len(), 1);
    assert!(outcome.truncated);
    assert_eq!(outcome.body["truncated"], true);
    assert_eq!(
        outcome.fused.entries().len(),
        2,
        "the ranking ends at the survivor that marks the answer truncated"
    );

    let mut bytes = limits();
    bytes.response_bytes = NonZeroUsize::new(200).unwrap();
    let (outcome, _) = run(&bytes, QUERY);
    let outcome = outcome.unwrap();
    assert!(entry_ids(&outcome.body).len() < total);
    assert!(outcome.truncated);
    assert!(serde_json::to_vec(&outcome.body).unwrap().len() <= 200);

    let mut union = limits();
    union.fused_union = NonZeroUsize::new(1).unwrap();
    let (outcome, reached) = run(&union, QUERY);
    assert_eq!(
        outcome.err(),
        Some(QueryFailure::Unavailable("fused_union"))
    );
    assert_eq!(reached.last(), Some(&Phase::Fusion), "{reached:?}");

    let mut pages = limits();
    pages.exact_page_rows = NonZeroUsize::new(1).unwrap();
    pages.exact_pages = NonZeroUsize::new(1).unwrap();
    let (outcome, _) = run(&pages, QUERY);
    let outcome = outcome.unwrap();
    assert_eq!(outcome.statuses[0], LaneStatus::incomplete("page_bound"));
    assert_eq!(outcome.body["degraded"], true);
    assert_eq!(outcome.body["lanes"]["exact"]["status"], "incomplete");

    let mut batches = limits();
    batches.validation_batch = NonZeroUsize::new(1).unwrap();
    let (outcome, _) = run(&batches, QUERY);
    assert_eq!(entry_ids(&outcome.unwrap().body), entry_ids(&full.body));

    let mut selectors = limits();
    selectors.probes = NonZeroUsize::new(1).unwrap();
    let (outcome, reached) = run(&selectors, "id:rule id:other");
    assert!(matches!(outcome, Err(QueryFailure::InvalidQuery(_))));
    assert_eq!(reached.last(), Some(&Phase::Exact), "{reached:?}");

    let mut accepted = limits();
    accepted.lexical_accepted = NonZeroUsize::new(1).unwrap();
    let (outcome, _) = run(&accepted, QUERY);
    let outcome = outcome.unwrap();
    assert_eq!(
        outcome.statuses[1],
        LaneStatus::incomplete("accepted_bound"),
        "{}",
        outcome.body
    );
    assert_eq!(outcome.body["degraded"], true);

    let mut scan = limits();
    scan.lexical_scan_rows = NonZeroUsize::new(1).unwrap();
    let (outcome, _) = run(&scan, QUERY);
    let outcome = outcome.unwrap();
    assert_eq!(
        outcome.statuses[1],
        LaneStatus::incomplete("scan_bound"),
        "{}",
        outcome.body
    );

    let mut probes = limits();
    probes.probes = NonZeroUsize::new(1).unwrap();
    let (outcome, _) = run(&probes, "id:rule explicit contract public");
    let outcome = outcome.unwrap();
    assert!(
        matches!(outcome.statuses[1], LaneStatus::Unavailable(_)),
        "{}",
        outcome.body
    );
    assert_eq!(outcome.body["degraded"], true);
    assert!(
        outcome
            .fused
            .entries()
            .iter()
            .all(|entry| entry.lane(Lane::Exact).is_some()),
        "the exact lane still serves"
    );

    let long = "x".repeat(600);
    let (outcome, _) = run(&limits(), &long);
    assert!(matches!(outcome, Err(QueryFailure::InvalidQuery(_))));
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lane_that_cannot_run_degrades_the_answer_while_the_other_serves() {
    let fixture = Fixture::build().await;
    let dir = tempfile::tempdir().unwrap();
    let projection = SearchProjection::open(dir.path()).unwrap();
    projection
        .write(|conn| {
            install_identity(conn, &projection_identity(&fixture.kernel_incarnation), 1).map(|_| ())
        })
        .unwrap();
    let (_token, budget) = request_budget(10_000);
    let outcome = execute(
        &projection,
        &fixture.store,
        Authority {
            project: &fixture.project,
            destination: ArtifactDestination::Local,
        },
        ExactAuthority::NOT_SOUGHT,
        &limits(),
        budget.shared(),
        QUERY,
        DenseLane::Undeclared,
        NOW_MS,
        |_| {},
    )
    .unwrap();
    assert!(
        matches!(outcome.statuses[0], LaneStatus::Unavailable(_)),
        "{}",
        outcome.body
    );
    assert_eq!(outcome.statuses[1], LaneStatus::Complete);
    assert_eq!(outcome.body["kind"], "fused");
    assert_eq!(outcome.body["degraded"], true);
    assert_eq!(outcome.body["lanes"]["exact"]["status"], "unavailable");
    assert_eq!(outcome.body["lanes"]["exact"]["reason"], "no_checkpoint");

    let mut floor = limits();
    floor.response_bytes = QueryRouteLimits::response_floor();
    floor.validate().unwrap();
    let outcome = execute(
        &projection,
        &fixture.store,
        Authority {
            project: &fixture.project,
            destination: ArtifactDestination::Local,
        },
        ExactAuthority::NOT_SOUGHT,
        &floor,
        budget.shared(),
        QUERY,
        DenseLane::Undeclared,
        NOW_MS,
        |_| {},
    );
    assert_eq!(
        outcome.err(),
        Some(QueryFailure::Unavailable("response_bytes")),
        "a degraded envelope over the bound is refused, never shipped over it"
    );
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_single_declared_lane_serves_and_no_lane_is_refused() {
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let direct = fixture
        .run(&limits(), budget.shared(), "id:rule", |_| {})
        .unwrap();
    assert_eq!(
        direct.statuses,
        [
            LaneStatus::Complete,
            LaneStatus::Undeclared,
            LaneStatus::Undeclared
        ]
    );
    assert!(!entry_ids(&direct.body).is_empty());
    assert_eq!(direct.body["degraded"], false);
    let prose = fixture
        .run(&limits(), budget.shared(), "explicit contract", |_| {})
        .unwrap();
    assert_eq!(prose.statuses[0], LaneStatus::Undeclared);
    assert_eq!(prose.statuses[1], LaneStatus::Complete);
    assert!(!entry_ids(&prose.body).is_empty());
    let none = fixture.run(&limits(), budget.shared(), "   ", |_| {});
    assert!(
        matches!(none, Err(QueryFailure::InvalidQuery(_))),
        "{:?}",
        none.err()
    );
    fixture.daemon.shutdown().await;
}

/// The daemon installs #825 D23's exact limit set, and the set passes the route's own validator.
#[test]
fn production_limits_are_the_d23_set() {
    let limits = QueryRouteLimits::production();
    limits.validate().unwrap();
    let sizes = [
        limits.query_bytes.get(),
        limits.probes.get(),
        limits.lexical_scan_rows.get(),
        limits.lexical_accepted.get(),
        limits.validation_batch.get(),
        limits.exact_page_rows.get(),
        limits.exact_pages.get(),
        limits.fused_union.get(),
        limits.result_rows.get(),
        limits.response_bytes.get(),
    ];
    assert_eq!(sizes, [4096, 16, 4096, 128, 128, 32, 4, 320, 32, 65_536]);
    assert_eq!(
        (
            limits.lexical_qualifying_matches.get(),
            limits.lexical_rank_budget.get()
        ),
        (10_000, 15_000)
    );
    // `lexical_scan_p99_at_one_million_occurrences` in the retrieval crate measures these bounds.
    let lexical = limits.lexical_retrieval_bounds();
    assert_eq!(
        [
            lexical.max_probes.get(),
            lexical.scan_rows.get(),
            lexical.max_accepted.get(),
            lexical.batch_rows.get(),
            lexical.qualifying_matches.get(),
            lexical.rank_budget.get(),
        ],
        [16, 4096, 128, 128, 10_000, 15_000]
    );
    assert_eq!(limits.deadline_ceiling, Duration::from_secs(5));
    let dense = limits.dense.unwrap();
    assert_eq!(
        (dense.k.get(), dense.page_rows.get(), dense.max_rows.get()),
        (64, 256, 1_500_000)
    );
    assert_eq!(dense.unit_norm_tolerance, 1e-3);
    let expected = retrieval::fusion::FusionParameters::new(
        retrieval::fusion::LaneWeights {
            exact: 1.0,
            lexical: 1.0,
            dense: 1.0,
        },
        60.0,
    )
    .unwrap();
    assert_eq!(format!("{:?}", limits.fusion), format!("{expected:?}"));
}

/// Every served claim occurrence carries the canonical decision and source revision it validates to now; occurrence and descriptor ids are never offered as memory ids.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn served_claims_carry_validated_canonical_decision_references() {
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let outcome = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    let entries = outcome.body["entries"].as_array().unwrap();
    assert!(!entries.is_empty());
    let decisions: std::collections::BTreeSet<&str> = entries
        .iter()
        .map(|entry| {
            let canonical = &entry["canonical"];
            assert_eq!(canonical["source_revision"], 1, "{entry}");
            assert!(
                ["visible", "labeled"].contains(&canonical["visibility"].as_str().unwrap()),
                "{entry}"
            );
            let decision = canonical["decision_object_id"].as_str().unwrap();
            assert_ne!(decision, entry["occurrence_id"].as_str().unwrap());
            assert!(
                ["rule", "other", "third"].contains(&decision),
                "a served reference names a seeded decision: {entry}"
            );
            decision
        })
        .collect();
    assert!(decisions.contains("rule"), "{decisions:?}");
    fixture.daemon.shutdown().await;
}

/// A decision retired after its descriptors were admitted is denied at final use: its occurrences leave the answer, and the survivors keep the fused positions and scores they had before the retirement.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_claim_changed_after_admission_is_dropped_without_renumbering_the_survivors() {
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let before = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    // The kernel retires the decision while its descriptors stay live in the projection and kernel.
    let retired = fixture
        .daemon
        .commit(
            "retire-without-sources",
            vec![serde_json::json!({"op": "retire_decision", "object_id": "rule"})],
        )
        .await;
    assert_eq!(retired["state"]["kind"], "available", "{retired}");
    let after = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    let retired: Vec<&str> = before.body["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["canonical"]["decision_object_id"] == "rule")
        .map(|entry| entry["occurrence_id"].as_str().unwrap())
        .collect();
    assert!(!retired.is_empty(), "{}", before.body);
    let survivors: Vec<&serde_json::Value> =
        after.body["entries"].as_array().unwrap().iter().collect();
    assert!(
        survivors.iter().all(|entry| {
            !retired.contains(&entry["occurrence_id"].as_str().unwrap())
                && entry["canonical"]["decision_object_id"].is_string()
        }),
        "{}",
        after.body
    );
    let earlier: std::collections::BTreeMap<&str, (&serde_json::Value, &serde_json::Value)> =
        before.body["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| {
                (
                    entry["occurrence_id"].as_str().unwrap(),
                    (&entry["position"], &entry["score"]),
                )
            })
            .collect();
    assert!(!survivors.is_empty());
    for entry in survivors {
        let (position, score) = earlier[entry["occurrence_id"].as_str().unwrap()];
        assert_eq!((&entry["position"], &entry["score"]), (position, score));
    }
    fixture.daemon.shutdown().await;
}

/// In the fixture, `explicit` matches two occurrences, `because` three, and `contract` four.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_lexical_ranking_bounds_report_every_scope_they_skip() {
    let fixture = Fixture::build().await;
    let run = |qualifying: usize, rank_budget: usize, query: &str| {
        let mut limits = limits();
        limits.lexical_qualifying_matches = NonZeroUsize::new(qualifying).unwrap();
        limits.lexical_rank_budget = NonZeroUsize::new(rank_budget).unwrap();
        let (_token, budget) = request_budget(10_000);
        let outcome = fixture
            .run(&limits, budget.shared(), query, |_| {})
            .unwrap();
        let lexical = outcome
            .fused
            .entries()
            .iter()
            .filter(|entry| entry.lane(Lane::Lexical).is_some())
            .count();
        (outcome.body["lanes"]["lexical"].clone(), lexical)
    };
    let query = "id:rule because contract explicit";
    assert_eq!(run(100, 100, query), (json!({"status": "complete"}), 7));

    // Every probe matches more than one row, so each is read unranked.
    let (lane, lexical) = run(1, 100, QUERY);
    assert_eq!(
        lane,
        json!({"status": "incomplete", "reason": "common_terms"})
    );
    assert!(lexical > 0);

    // The smallest qualifying probe is already over the budget, so nothing is ranked.
    let (lane, lexical) = run(100, 1, QUERY);
    assert_eq!(
        lane,
        json!({"status": "incomplete", "reason": "rank_budget"})
    );
    assert_eq!(lexical, 0);

    // `contract` is common and `because` does not fit the budget behind `explicit`; both skips are reported.
    let (lane, lexical) = run(3, 3, query);
    assert_eq!(
        lane,
        json!({"status": "incomplete", "reason": "common_terms", "also": ["rank_budget"]})
    );
    assert_eq!(lexical, 2);
    fixture.daemon.shutdown().await;
}

/// Claim validation reads only the claims the answer can serve plus its truncation witness: a corrupt claim row ranked past them fails the full answer closed and leaves an answer bounded to one row unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn claim_validation_reads_only_the_claims_the_answer_can_reach() {
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let full = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    let entries = full.body["entries"].as_array().unwrap();
    let corrupt = entries
        .iter()
        .skip(2)
        .rfind(|entry| entry["canonical"]["decision_object_id"] != "rule")
        .and_then(|entry| entry["occurrence_id"].as_str())
        .unwrap_or_else(|| {
            panic!(
                "a claim the exact lane never reads ranks third or later: {}",
                full.body
            )
        });
    let mut bounded = limits();
    bounded.result_rows = NonZeroUsize::MIN;
    let before = fixture
        .run(&bounded, budget.shared(), QUERY, |_| {})
        .unwrap();
    fixture
        .projection
        .write(|conn| {
            conn.execute(
                "UPDATE exact_associations SET extraction_version=7 WHERE occurrence_id=?1",
                [corrupt],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(
        fixture.run(&limits(), budget.shared(), QUERY, |_| {}).err(),
        Some(QueryFailure::Unavailable("claim_validation"))
    );
    let after = fixture
        .run(&bounded, budget.shared(), QUERY, |_| {})
        .unwrap();
    assert_eq!(after.body, before.body);
    fixture.daemon.shutdown().await;
}

/// A validation batch reads the claims within the ranked entries that fill the remaining result rows and the truncation witness. A non-claim entry fills the witness position, so a corrupt claim ranked past it leaves the bounded answer unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_non_claim_entry_counts_toward_the_claims_a_batch_reaches() {
    const COPY: &str = "0000000000000000000000000000000000000000000000000000000000000001";
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let healthy = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    let lexical_id = healthy
        .fused
        .entries()
        .iter()
        .find(|entry| entry.lane(Lane::Lexical).is_some())
        .map(|entry| entry.occurrence().to_string())
        .unwrap();
    fixture.non_claim_lexical_copy(&lexical_id, COPY);
    let full = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    let entries = full.body["entries"].as_array().unwrap();
    let witness = entries
        .iter()
        .position(|entry| entry["occurrence_id"] == COPY)
        .unwrap_or_else(|| panic!("the copy is served: {}", full.body));
    assert!(witness >= 1, "{}", full.body);
    assert!(entries[witness]["canonical"].is_null(), "{}", full.body);
    assert!(
        entries[..witness]
            .iter()
            .all(|entry| entry["canonical"]["decision_object_id"].is_string()),
        "{}",
        full.body
    );
    let corrupt = entries[witness + 1..]
        .iter()
        .find(|entry| {
            entry["canonical"]["decision_object_id"].is_string()
                && entry["canonical"]["decision_object_id"] != "rule"
        })
        .and_then(|entry| entry["occurrence_id"].as_str())
        .unwrap_or_else(|| {
            panic!(
                "a claim the exact lane never reads ranks past the copy: {}",
                full.body
            )
        });
    let mut bounded = limits();
    bounded.result_rows = NonZeroUsize::new(witness).unwrap();
    let before = fixture
        .run(&bounded, budget.shared(), QUERY, |_| {})
        .unwrap();
    assert_eq!(before.body["entries"].as_array().unwrap().len(), witness);
    assert_eq!(before.body["truncated"], true);
    fixture
        .projection
        .write(|conn| {
            conn.execute(
                "UPDATE exact_associations SET extraction_version=7 WHERE occurrence_id=?1",
                [corrupt],
            )?;
            Ok(())
        })
        .unwrap();
    assert_eq!(
        fixture.run(&limits(), budget.shared(), QUERY, |_| {}).err(),
        Some(QueryFailure::Unavailable("claim_validation"))
    );
    let after = fixture
        .run(&bounded, budget.shared(), QUERY, |_| {})
        .unwrap();
    assert_eq!(after.body, before.body);
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_largest_result_row_bound_serves_the_whole_surviving_ranking() {
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let mut wide = limits();
    wide.result_rows = wide.fused_union;
    let expected = fixture.run(&wide, budget.shared(), QUERY, |_| {}).unwrap();
    assert!(!entry_ids(&expected.body).is_empty(), "{}", expected.body);
    let mut unbounded = limits();
    unbounded.result_rows = NonZeroUsize::MAX;
    let outcome = fixture
        .run(&unbounded, budget.shared(), QUERY, |_| {})
        .unwrap();
    assert_eq!(outcome.body, expected.body);
    fixture.daemon.shutdown().await;
}

/// The text of a rejected approach with `expires_at` on its `Expires at` line. It says `zeta` more often than a live memory of these tests does, so the lexical lane ranks it ahead of one.
fn rejected_approach(expires_at: impl std::fmt::Display) -> String {
    format!(
        "Trigger: zeta zeta\nRejected strategy: zeta zeta\nRejection reason: zeta zeta\nExpires at: {expires_at}"
    )
}

/// The decisions that the entries of `body` name.
fn decisions(body: &Value) -> BTreeSet<&str> {
    body["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["canonical"]["decision_object_id"].as_str().unwrap())
        .collect()
}

/// The contract's Find leaves an expired rejected approach out ahead of its cut at the limit ("an expired memory never takes a place a live one would hold", `docs/portable-contract.md`), and so does the route: the one row of the answer goes to a live memory, though two expired ones rank ahead of each.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_expired_rejected_approach_takes_no_result_row_from_a_live_record() {
    let expired = rejected_approach(NOW_MS - 1);
    let lasting = format!(
        "Trigger: a slow zeta call\nRejected strategy: retry it at once\nRejection reason: it doubles the load\nExpires at: {}",
        NOW_MS + 60_000
    );
    let fixture = Fixture::build_with(&[
        ("expired-1", "REJECTED_APPROACH", &expired),
        ("expired-2", "REJECTED_APPROACH", &expired),
        ("lasting", "REJECTED_APPROACH", &lasting),
        (
            "live",
            "PROJECT_RULES",
            "The gateway retries a zeta call once.",
        ),
    ])
    .await;
    let (_token, budget) = request_budget(10_000);
    let mut narrow = limits();
    narrow.result_rows = NonZeroUsize::MIN;
    let search = |now_ms: u64, limits: &QueryRouteLimits| {
        let answer = fixture.run_at(now_ms, limits, budget.shared(), "zeta", |_| {});
        answer.unwrap().body["entries"].as_array().unwrap().clone()
    };
    let is_expired = |entry: &Value| {
        let decision = &entry["canonical"]["decision_object_id"];
        decision == "expired-1" || decision == "expired-2"
    };
    // Before they expire the two stand ahead of the live ones; behind it the live ones keep their rows, order, positions and scores.
    let mut entries = search(NOW_MS - 2, &limits());
    assert!(entries[..2].iter().all(is_expired), "{entries:?}");
    entries.retain(|entry| !is_expired(entry));
    assert!(entries.len() >= 2, "{entries:?}");
    assert_eq!(search(NOW_MS, &limits()), entries);
    assert_eq!(search(NOW_MS, &narrow), entries[..1]);
    fixture.daemon.shutdown().await;
}

/// At the production limits forty rejected approaches fill the answer's 32 rows and hide both live memories a millisecond before they expire; once they have expired the same search answers both live ones whole, while the store still holds the expired text.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn forty_expired_records_hide_neither_live_one_at_the_production_limits() {
    let text = rejected_approach(NOW_MS);
    let expired: Vec<String> = (0..40).map(|n| format!("expired-{n:02}")).collect();
    let mut extra: Vec<(&str, &str, &str)> = expired
        .iter()
        .map(|object| (object.as_str(), "REJECTED_APPROACH", text.as_str()))
        .collect();
    extra.push((
        "live-1",
        "PROJECT_RULES",
        "The gateway retries a zeta call once.",
    ));
    extra.push(("live-2", "NAMING", "A zeta handler ends in Handler."));
    let fixture = Fixture::build_with(&extra).await;
    let (_token, budget) = request_budget(10_000);
    let production = QueryRouteLimits::production();
    let search = |now_ms: u64| {
        fixture
            .run_at(now_ms, &production, budget.shared(), "zeta", |_| {})
            .unwrap()
            .body
    };

    let crowded = search(NOW_MS - 1);
    assert_eq!(crowded["entries"].as_array().unwrap().len(), 32);
    assert_eq!(crowded["truncated"], true);
    assert!(
        decisions(&crowded).is_disjoint(&BTreeSet::from(["live-1", "live-2"])),
        "{crowded}"
    );

    let answer = search(NOW_MS);
    assert_eq!(decisions(&answer), BTreeSet::from(["live-1", "live-2"]));
    assert_eq!(answer["truncated"], false);
    assert_eq!(search(NOW_MS - 1), crowded, "the index keeps their rows");

    let stored = fixture
        .daemon
        .read("explicit_search", None, Some(&["expired-00"]))
        .await;
    assert_eq!(
        stored["rows"][0]["decision"]["payload"]["summary"], text,
        "{stored}"
    );
    fixture.daemon.shutdown().await;
}

/// Only a rejected approach whose whole summary parses and whose `Expires at` lies at or before the request's instant is left out, whether words or an `id:` selector rank it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_memory_that_has_not_expired_keeps_its_row() {
    let past = rejected_approach(1);
    let at_the_instant = rejected_approach(NOW_MS);
    let a_millisecond_on = rejected_approach(NOW_MS + 1);
    let in_the_future = rejected_approach(NOW_MS + 60_000);
    let unparsed = rejected_approach("next spring");
    let repeats_a_label = format!("{past}\nTrigger: zeta");
    let fixture = Fixture::build_with(&[
        ("past", "REJECTED_APPROACH", &past),
        ("at-the-instant", "REJECTED_APPROACH", &at_the_instant),
        ("a-millisecond-on", "REJECTED_APPROACH", &a_millisecond_on),
        ("in-the-future", "REJECTED_APPROACH", &in_the_future),
        ("unparsed", "REJECTED_APPROACH", &unparsed),
        ("repeats-a-label", "REJECTED_APPROACH", &repeats_a_label),
        ("another-category", "PROJECT_RULES", &past),
    ])
    .await;
    let (_token, budget) = request_budget(10_000);
    let answer = fixture
        .run_at(NOW_MS, &limits(), budget.shared(), "zeta", |_| {})
        .unwrap();
    assert_eq!(
        decisions(&answer.body),
        BTreeSet::from([
            "a-millisecond-on",
            "another-category",
            "in-the-future",
            "repeats-a-label",
            "unparsed"
        ])
    );
    let named = fixture
        .run_at(
            NOW_MS,
            &limits(),
            budget.shared(),
            "id:past id:a-millisecond-on",
            |_| {},
        )
        .unwrap();
    assert_eq!(decisions(&named.body), BTreeSet::from(["a-millisecond-on"]));
    fixture.daemon.shutdown().await;
}

/// The contract's rule is of a memory: of two decisions with one kind and one expired text, the one of another domain keeps its row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_expired_text_of_another_domain_keeps_its_row() {
    let text = rejected_approach(NOW_MS);
    let mut fixture = Fixture::build_with(&[("memory", "REJECTED_APPROACH", &text)]).await;
    let mut note = insert("note", "REJECTED_APPROACH", &text, "");
    note["spec"]["domain_id"] = json!("notes");
    let created = fixture.daemon.commit("note", vec![note]).await;
    assert_eq!(created["state"]["kind"], "available", "{created}");
    fixture.rebuild_projection();
    let (_token, budget) = request_budget(10_000);
    for (now_ms, expected) in [
        (NOW_MS - 1, BTreeSet::from(["memory", "note"])),
        (NOW_MS, BTreeSet::from(["note"])),
    ] {
        let answer = fixture
            .run_at(now_ms, &limits(), budget.shared(), "zeta", |_| {})
            .unwrap();
        assert_eq!(decisions(&answer.body), expected);
    }
    fixture.daemon.shutdown().await;
}

/// The batches of one request are judged at the request's instant: these records expire a millisecond behind it, years before the test runs, so a batch that read a clock of its own would leave them out.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_validation_batch_judges_expiry_at_the_requests_instant() {
    let text = rejected_approach(NOW_MS + 1);
    let records: Vec<String> = (0..6).map(|n| format!("record-{n}")).collect();
    let extra: Vec<(&str, &str, &str)> = records
        .iter()
        .map(|object| (object.as_str(), "REJECTED_APPROACH", text.as_str()))
        .collect();
    let fixture = Fixture::build_with(&extra).await;
    let (_token, budget) = request_budget(10_000);
    let mut bounded = limits();
    bounded.validation_batch = NonZeroUsize::new(2).unwrap();
    for (now_ms, expected) in [
        (NOW_MS, records.iter().map(String::as_str).collect()),
        (NOW_MS + 1, BTreeSet::new()),
    ] {
        let mut batches = 0;
        let answer = fixture
            .run_at(now_ms, &bounded, budget.shared(), "zeta", |phase| {
                batches += usize::from(phase == Phase::ClaimValidation);
            })
            .unwrap();
        assert_eq!(batches, 3);
        assert_eq!(decisions(&answer.body), expected);
    }
    fixture.daemon.shutdown().await;
}

/// Claim validation batches for one answer share a kernel snapshot; a commit between batches yields `QueryFailure::Unavailable("snapshot_changed")`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_commit_between_claim_validation_batches_refuses_the_answer() {
    let bulk: Vec<String> = (0..12).map(|n| format!("bulk{n}")).collect();
    let extra: Vec<(&str, &str, &str)> = bulk
        .iter()
        .map(|object| {
            (
                object.as_str(),
                "PROJECT_RULES",
                "An explicit contract stays explicit.",
            )
        })
        .collect();
    let fixture = Fixture::build_with(&extra).await;
    let query = "explicit contract";
    let (_token, budget) = request_budget(10_000);
    let mut wide = limits();
    wide.result_rows = wide.fused_union;
    let ranking = fixture.run(&wide, budget.shared(), query, |_| {}).unwrap();
    let mut ordered: Vec<String> = Vec::new();
    for entry in ranking.body["entries"].as_array().unwrap() {
        let decision = entry["canonical"]["decision_object_id"]
            .as_str()
            .unwrap()
            .to_string();
        if !ordered.contains(&decision) {
            ordered.push(decision);
        }
    }
    assert!(ordered.len() >= 4, "{}", ranking.body);
    let kept = ordered[0].clone();
    // The kernel retires every ranked decision between the first and the last while their descriptors stay live, so the first batch permits `kept` and the denied run forces later batches.
    let retired: Vec<serde_json::Value> = ordered[1..ordered.len() - 1]
        .iter()
        .map(|object| serde_json::json!({"op": "retire_decision", "object_id": object}))
        .collect();
    let committed = fixture.daemon.commit("retire-middle", retired).await;
    assert_eq!(committed["state"]["kind"], "available", "{committed}");
    let mut bounded = limits();
    bounded.result_rows = NonZeroUsize::MIN;
    let mut batches = 0usize;
    let steady = fixture
        .run(&bounded, budget.shared(), query, |phase| {
            batches += usize::from(phase == Phase::ClaimValidation);
        })
        .unwrap();
    assert_eq!(
        steady.body["entries"][0]["canonical"]["decision_object_id"], kept,
        "{}",
        steady.body
    );
    assert!(batches >= 2, "{batches} batches: {}", steady.body);
    let mut seen = 0usize;
    let outcome = fixture.run(&bounded, budget.shared(), query, |phase| {
        if phase == Phase::ClaimValidation {
            seen += 1;
            if seen == 2 {
                fixture
                    .store
                    .commit(intent("revoke-between-batches"), |envelope| {
                        envelope.retire_decision(&kept)?;
                        Ok(String::new())
                    })
                    .unwrap();
            }
        }
    });
    assert_eq!(
        outcome.err(),
        Some(QueryFailure::Unavailable("snapshot_changed"))
    );
    fixture.daemon.shutdown().await;
}

/// A run of denied claims grows each validation batch to the claims validated before it, so the batches over the run stay logarithmic in its length while the answer stays the one a single wide validation gives.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_of_denied_claims_is_validated_in_logarithmically_many_batches() {
    let bulk: Vec<String> = (0..12).map(|n| format!("bulk{n}")).collect();
    let mut extra: Vec<(&str, &str, &str)> = bulk
        .iter()
        .map(|object| {
            (
                object.as_str(),
                "PROJECT_RULES",
                "An explicit contract stays explicit.",
            )
        })
        .collect();
    extra.push(("keeper", "PROJECT_RULES", "A contract."));
    let fixture = Fixture::build_with(&extra).await;
    // The kernel retires every matching decision but the keeper while their descriptors stay live, so revalidation admits their occurrences and claim validation denies them.
    let retired: Vec<serde_json::Value> = bulk
        .iter()
        .map(String::as_str)
        .chain(["rule", "other"])
        .map(|object| serde_json::json!({"op": "retire_decision", "object_id": object}))
        .collect();
    let committed = fixture
        .daemon
        .commit("retire-bulk-without-sources", retired)
        .await;
    assert_eq!(committed["state"]["kind"], "available", "{committed}");
    let query = "explicit contract";
    let (_token, budget) = request_budget(10_000);
    let mut wide = limits();
    wide.result_rows = wide.fused_union;
    let survivors = fixture.run(&wide, budget.shared(), query, |_| {}).unwrap();
    let first = &survivors.body["entries"][0];
    assert_eq!(
        first["canonical"]["decision_object_id"], "keeper",
        "{}",
        survivors.body
    );
    let denied = first["position"].as_u64().unwrap() as usize - 1;
    assert!(denied >= 16, "{}", survivors.body);
    let mut bounded = limits();
    bounded.result_rows = NonZeroUsize::MIN;
    let mut batches = 0usize;
    let answer = fixture
        .run(&bounded, budget.shared(), query, |phase| {
            batches += usize::from(phase == Phase::ClaimValidation);
        })
        .unwrap();
    assert_eq!(answer.body["entries"][0], *first, "{}", answer.body);
    // Batches of 2, 2, 4, 8, ... cover the run and the two answer rows; a batch of the remaining room alone would take one per two denials.
    let reach = bounded.result_rows.get() + 1;
    let bound = 2
        + (denied + reach)
            .div_ceil(reach)
            .next_power_of_two()
            .trailing_zeros() as usize;
    assert!(
        batches <= bound && batches < (denied + reach).div_ceil(reach),
        "{batches} batches over a run of {denied} denials, bound {bound}"
    );
    fixture.daemon.shutdown().await;
}

/// Every served claim reports its causal class at the validation snapshot: `unknown` until a causality record exists, then `direct_observation`. The class informs presentation only: recording it leaves every fused position and score unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn served_claims_report_their_causal_class_without_changing_the_ranking() {
    let fixture = Fixture::build().await;
    let (_token, budget) = request_budget(10_000);
    let before = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    let ranked = |body: &serde_json::Value| -> Vec<(String, u64, u64, String)> {
        body["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| {
                (
                    entry["occurrence_id"].as_str().unwrap().to_owned(),
                    entry["position"].as_u64().unwrap(),
                    entry["score"].as_f64().unwrap().to_bits(),
                    entry["canonical"]["decision_object_id"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned(),
                )
            })
            .collect()
    };
    let causality = |body: &serde_json::Value, decision: &str| -> Vec<String> {
        body["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|entry| entry["canonical"]["decision_object_id"] == decision)
            .map(|entry| entry["canonical"]["causality"].as_str().unwrap().to_owned())
            .collect()
    };
    let served = causality(&before.body, "rule");
    assert!(!served.is_empty(), "{}", before.body);
    assert!(
        before.body["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|entry| !entry["canonical"].is_null())
            .all(|entry| entry["canonical"]["causality"] == "unknown"),
        "no causality record exists yet: {}",
        before.body
    );

    let handle = fixture
        .store
        .ingest_exact_artifact(kernel::ArtifactIngestRequest {
            intent: intent("acquisition"),
            payload: b"observed".to_vec(),
            evidence_id: "evidence-acquisition".to_string(),
            object_id: "evidence-object-acquisition".to_string(),
            object_kind: "evidence".to_string(),
            domain_id: support::query_route::MEMORY.to_string(),
            source_kind: "tool_output".to_string(),
            source_id: "native/acquisition".to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: kernel::Sensitivity::Normal,
            provider_egress: kernel::ProviderEgress::RemoteAllowed,
            provenance: None,
        })
        .unwrap();
    fixture
        .store
        .commit(intent("causality:rule"), |envelope| {
            envelope
                .record_claim_causality(&kernel::ClaimCausalityRequest {
                    subject_object_id: "rule",
                    subject_revision: 1,
                    evidence: kernel::CausalEvidence::DirectObservation {
                        acquisition_evidence_id: handle.evidence_id.clone(),
                        artifact_digest: handle.digest.clone(),
                    },
                    observed_at: support::query_route::NOW,
                })
                .unwrap();
            Ok(String::new())
        })
        .unwrap();
    let after = fixture
        .run(&limits(), budget.shared(), QUERY, |_| {})
        .unwrap();
    assert_eq!(
        causality(&after.body, "rule"),
        vec!["direct_observation".to_owned(); served.len()],
        "{}",
        after.body
    );
    assert!(
        after.body["entries"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|entry| !entry["canonical"].is_null()
                && entry["canonical"]["decision_object_id"] != "rule")
            .all(|entry| entry["canonical"]["causality"] == "unknown")
    );
    assert_eq!(
        ranked(&after.body),
        ranked(&before.body),
        "the causal class changes no position or score"
    );
    fixture.daemon.shutdown().await;
}

// Outside seat h583 (explore, fields), 1 January 2027: the expiry rule at the lexical lane's cut. These two tests are
// the seat's evidence on its own branch; no ticket lands them.

/// `H583_SWEEP` as a list of counts, or the seat's own list.
fn h583_sweep() -> Vec<usize> {
    std::env::var("H583_SWEEP").ok().map_or_else(
        || vec![0, 40, 96, 124, 125, 126, 127, 128, 129, 160, 250],
        |list| list.split(',').map(|n| n.parse().unwrap()).collect(),
    )
}

/// A fixture of `count` rejected approaches that expire at `NOW_MS` beside the two live memories of
/// `forty_expired_records_hide_neither_live_one_at_the_production_limits`.
async fn h583_fixture(count: usize) -> Fixture {
    let text = rejected_approach(NOW_MS);
    let expired: Vec<String> = (0..count).map(|n| format!("expired-{n:03}")).collect();
    let mut extra: Vec<(&str, &str, &str)> = expired
        .iter()
        .map(|object| (object.as_str(), "REJECTED_APPROACH", text.as_str()))
        .collect();
    extra.push((
        "live-1",
        "PROJECT_RULES",
        "The gateway retries a zeta call once.",
    ));
    extra.push(("live-2", "NAMING", "A zeta handler ends in Handler."));
    Fixture::build_with(&extra).await
}

/// Runs the search `zeta` over `fixture` `runs` times at `now_ms` under `limits` and prints what the last run answered
/// with the least, the median and the greatest time.
fn h583_measure(
    fixture: &Fixture,
    count: usize,
    label: &str,
    now_ms: u64,
    limits: &QueryRouteLimits,
    runs: usize,
) {
    let mut micros = Vec::new();
    let mut last = None;
    for _ in 0..runs {
        let (_token, budget) = request_budget(10_000);
        let start = std::time::Instant::now();
        let outcome = fixture.run_at(now_ms, limits, budget.shared(), "zeta", |_| {});
        micros.push(start.elapsed().as_micros());
        last = Some(outcome);
    }
    micros.sort_unstable();
    match last.unwrap() {
        Ok(outcome) => {
            let named = decisions(&outcome.body);
            let live: Vec<&str> = ["live-1", "live-2"]
                .into_iter()
                .filter(|object| named.contains(object))
                .collect();
            println!(
                "H583 E={count} {label}: entries={} live={live:?} truncated={} degraded={} kind={} statuses={:?} runs={runs} us_min={} us_median={} us_max={}",
                outcome.body["entries"].as_array().unwrap().len(),
                outcome.body["truncated"],
                outcome.body["degraded"],
                outcome.body["kind"],
                outcome.statuses,
                micros[0],
                micros[runs / 2],
                micros[runs - 1],
            );
        }
        Err(failure) => println!("H583 E={count} {label}: failure={failure:?}"),
    }
}

/// Prints, for each count of the sweep, what the search `zeta` answers a millisecond before the approaches expire
/// (`before`), at the instant they have (`at`), at that instant with the lexical lane and the fused union each wider
/// by the count (`wider`), the seat's stand-in for a lane that accepts rows until as many as its bound have not
/// expired, and at that instant once the expired approaches are retired and the projection is built anew (`vacuumed`),
/// the seat's stand-in for an index that holds no row of what has expired. All but `wider` run at the production
/// limits. `H583_RUNS` is the number of runs of each, 7 where it is unset. It asserts nothing: its lines are the table.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn h583_expired_sweep_prints_what_a_search_answers() {
    let runs: usize = std::env::var("H583_RUNS").map_or(7, |n| n.parse().unwrap());
    let production = QueryRouteLimits::production();
    for count in h583_sweep() {
        let mut fixture = h583_fixture(count).await;
        let mut wider = QueryRouteLimits::production();
        wider.lexical_accepted = NonZeroUsize::new(wider.lexical_accepted.get() + count).unwrap();
        wider.fused_union = NonZeroUsize::new(wider.fused_union.get() + count).unwrap();
        h583_measure(&fixture, count, "before", NOW_MS - 1, &production, runs);
        h583_measure(&fixture, count, "at", NOW_MS, &production, runs);
        h583_measure(&fixture, count, "wider", NOW_MS, &wider, runs);
        // The fixture's materializer takes no commit of more than about 200 of these records a second time.
        if count <= 200 {
            for n in 0..count {
                fixture.retire(&format!("expired-{n:03}")).await;
            }
            fixture.rebuild_projection();
            h583_measure(&fixture, count, "vacuumed", NOW_MS, &production, runs);
        } else {
            println!(
                "H583 E={count} vacuumed: not run, the fixture refuses its commit at this size"
            );
        }
        fixture.daemon.shutdown().await;
    }
}

/// The sentence of `an_expired_rejected_approach_takes_no_result_row_from_a_live_record` ("an expired memory never
/// takes a place a live one would hold ... and so does the route"), held where the lexical lane accepts its rows: as
/// many expired approaches as `lexical_accepted` rank ahead of two live memories. At the tip `4660e6fa98` this fails:
/// the answer holds no entry. With the seat's prototype in `execute`, a second pass of the lanes where expired rows
/// filled the lexical lane, it holds.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn h583_as_many_expired_records_as_the_lexical_lane_accepts_hide_no_live_one() {
    let production = QueryRouteLimits::production();
    let fixture = h583_fixture(production.lexical_accepted.get()).await;
    let (_token, budget) = request_budget(10_000);
    let answer = fixture
        .run_at(NOW_MS, &production, budget.shared(), "zeta", |_| {})
        .unwrap()
        .body;
    assert_eq!(
        decisions(&answer),
        BTreeSet::from(["live-1", "live-2"]),
        "{answer}"
    );
    fixture.daemon.shutdown().await;
}

/// `H583_DENSE_SWEEP` as a list of counts, or the seat's own list.
fn h583_dense_sweep() -> Vec<usize> {
    std::env::var("H583_DENSE_SWEEP").ok().map_or_else(
        || vec![0, 40, 61, 62, 63, 64, 96, 124, 128, 160, 250],
        |list| list.split(',').map(|n| n.parse().unwrap()).collect(),
    )
}

/// The sweep of `h583_expired_sweep_prints_what_a_search_answers` at the instant of expiry with a dense lane beside the
/// lexical one, at the production limits (k of 64), over vectors that the seat made up. A search a millisecond before
/// the expiry, at wide limits, says which row of the projection belongs to which record. In the case `expired nearer`
/// the row of every expired approach that says `zeta` holds the query's own vector and every other row one far from
/// it; in the case `live nearer` the rows of the two live memories hold the query's vector and every other row the far
/// one; in the case `third by the dense lane alone` the expired approaches' rows hold the query's vector and the rows
/// of `third`, a live record that says no `zeta`, one between the two, so that no lane but the dense one can bring
/// it. For each case it prints what one pass of the lanes answers, which is the tip's `execute`, and what the seat's
/// prototype answers. It asserts nothing. It shows where the dense lane is cut, and says nothing of what a real
/// embedding model would rank.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn h583_expired_sweep_with_a_dense_lane() {
    let production = QueryRouteLimits::production();
    let producer = ExhaustiveProducer {
        limits: production
            .dense
            .expect("the production limits declare a dense lane"),
    };
    let mut wide = QueryRouteLimits::production();
    wide.lexical_accepted = NonZeroUsize::new(1024).unwrap();
    wide.fused_union = NonZeroUsize::new(2048).unwrap();
    wide.result_rows = NonZeroUsize::new(1024).unwrap();
    wide.response_bytes = NonZeroUsize::new(1 << 24).unwrap();
    wide.dense = None;
    let query = query_vector();
    let far = unit([0.1, 0.9, 0.1, 0.8, 0.7, 0.1, 0.9, 0.1]);
    // Between the two: nearer to the query than `far`, and farther than the query itself.
    let mid = unit([0.8, 0.2, 0.5, 0.3, 0.4, 0.6, 0.2, 0.4]);
    for count in h583_dense_sweep() {
        for case in [
            "expired nearer",
            "live nearer",
            "third by the dense lane alone",
        ] {
            let fixture = h583_fixture(count).await;
            let (_token, budget) = request_budget(10_000);
            let named = fixture
                .run_at(NOW_MS - 1, &wide, budget.shared(), "zeta", |_| {})
                .unwrap()
                .body;
            // `third` ("Short names win.") says no `zeta`: a second search names its rows.
            let (_token, budget) = request_budget(10_000);
            let third = fixture
                .run_at(NOW_MS - 1, &wide, budget.shared(), "names", |_| {})
                .unwrap()
                .body;
            let record_of: std::collections::BTreeMap<String, String> = named["entries"]
                .as_array()
                .unwrap()
                .iter()
                .chain(third["entries"].as_array().unwrap())
                .map(|entry| {
                    (
                        entry["occurrence_id"].as_str().unwrap().to_owned(),
                        entry["canonical"]["decision_object_id"]
                            .as_str()
                            .unwrap()
                            .to_owned(),
                    )
                })
                .collect();
            let rows = fixture
                .projection
                .read(|conn| live_candidates(conn, None, NonZeroUsize::new(4096).unwrap()))
                .unwrap();
            let (mut expired_rows, mut live_rows) = (0, 0);
            fixture
                .projection
                .write(|conn| {
                    for row in &rows {
                        let record = record_of.get(&row.occurrence_id).map_or("", String::as_str);
                        let (is_expired, is_live) =
                            (record.starts_with("expired-"), record.starts_with("live-"));
                        expired_rows += usize::from(is_expired);
                        live_rows += usize::from(is_live);
                        let vector = match case {
                            "expired nearer" if is_expired => &query,
                            "live nearer" if is_live => &query,
                            "third by the dense lane alone" if is_expired => &query,
                            "third by the dense lane alone" if record == "third" => &mid,
                            _ => &far,
                        };
                        conn.execute(
                            "INSERT OR REPLACE INTO occurrence_vectors(occurrence_id,generation_id,vector,vector_dimension,input_bytes,input_tokens,completed_at) VALUES (?1,?2,?3,?4,1,1,1)",
                            rusqlite::params![row.occurrence_id, GENERATION, codec::encode(vector), DIMENSION],
                        )?;
                        conn.execute(
                            "UPDATE embedding_jobs SET state='embedded' WHERE occurrence_id=?1",
                            [&row.occurrence_id],
                        )?;
                    }
                    Ok(())
                })
                .unwrap();
            let authority = Authority {
                project: &fixture.project,
                destination: ArtifactDestination::Local,
            };
            let lane = || DenseLane::Ready {
                query: &query,
                generation_id: GENERATION,
                producer: &producer,
            };
            let (_token, budget) = request_budget(10_000);
            let one_pass = admit_lanes(
                &fixture.projection,
                &fixture.store,
                authority,
                ExactAuthority::NOT_SOUGHT,
                &production,
                budget.shared(),
                "zeta",
                lane(),
                NOW_MS,
                |_| {},
            )
            .and_then(|admitted| select(admitted, |_| {}));
            let (_token, budget) = request_budget(10_000);
            let prototype = execute(
                &fixture.projection,
                &fixture.store,
                authority,
                ExactAuthority::NOT_SOUGHT,
                &production,
                budget.shared(),
                "zeta",
                lane(),
                NOW_MS,
                |_| {},
            );
            for (which, outcome) in [("one pass", one_pass), ("prototype", prototype)] {
                match outcome {
                    Ok(outcome) => {
                        let named = decisions(&outcome.body);
                        let live: Vec<&str> = ["live-1", "live-2", "third"]
                            .into_iter()
                            .filter(|object| named.contains(object))
                            .collect();
                        println!(
                            "H583-DENSE E={count} {case}, {which}: rows={} (of expired approaches that say zeta {expired_rows}, of live memories {live_rows}) entries={} names={live:?} truncated={} degraded={} statuses={:?} expired_dropped={}",
                            rows.len(),
                            outcome.body["entries"].as_array().unwrap().len(),
                            outcome.body["truncated"],
                            outcome.body["degraded"],
                            outcome.statuses,
                            outcome.expired,
                        );
                    }
                    Err(failure) => {
                        println!("H583-DENSE E={count} {case}, {which}: failure={failure:?}");
                    }
                }
            }
            fixture.daemon.shutdown().await;
        }
    }
}
