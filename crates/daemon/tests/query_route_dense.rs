mod support;

use std::num::NonZeroUsize;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use daemon::query_route::{
    DenseLane, DenseLimits, DenseProducer, DenseRanking, DenseRefusal, DenseRequest,
    ExactAuthority, ExhaustiveProducer, LaneStatus, LimitsRefusal, Phase, QueryFailure,
    QueryOutcome, QueryRouteLimits, Terminal, execute,
};
use daemon::request_budget::SharedBudget;
use kernel::{ArtifactDestination, KernelStore, MAX_ELIGIBILITY_CANDIDATES};
use retrieval::dense::codec;
use retrieval::eligibility::Authority;
use retrieval::fusion::{Lane, RawScore};
use storage::GuardedConn;
use support::query_route::{
    DIMENSION, Fixture, GENERATION, NOW_MS, QUERY, dense_reference, entry_ids, limits,
    query_vector, request_budget, vector_for,
};
use tokio_util::sync::CancellationToken;

fn dense_limits() -> DenseLimits {
    support::query_route::dense_limits(8)
}

fn with_dense() -> QueryRouteLimits {
    let mut limits = limits();
    limits.dense = Some(dense_limits());
    limits
}

fn run(
    fixture: &Fixture,
    limits: &QueryRouteLimits,
    query_vector: &[f32],
    producer: &dyn DenseProducer,
    shared: &SharedBudget,
    before_phase: impl FnMut(Phase),
) -> Result<QueryOutcome, QueryFailure> {
    execute(
        &fixture.projection,
        &fixture.store,
        Authority {
            project: &fixture.project,
            destination: ArtifactDestination::Local,
        },
        ExactAuthority::NOT_SOUGHT,
        limits,
        shared,
        QUERY,
        DenseLane::Ready {
            query: query_vector,
            generation_id: GENERATION,
            producer,
        },
        NOW_MS,
        before_phase,
    )
}

fn degraded(fixture: &Fixture, shared: &SharedBudget, reason: &'static str) -> QueryOutcome {
    execute(
        &fixture.projection,
        &fixture.store,
        Authority {
            project: &fixture.project,
            destination: ArtifactDestination::Local,
        },
        ExactAuthority::NOT_SOUGHT,
        &with_dense(),
        shared,
        QUERY,
        DenseLane::Unavailable(reason),
        NOW_MS,
        |_| {},
    )
    .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dense_positions_follow_the_producer_and_the_fused_order_follows_the_oracle() {
    let fixture = Fixture::build().await;
    let rows = fixture.store_vectors(vector_for);
    assert!(rows.len() >= 3);
    let query = query_vector();
    let mut reference = dense_reference(&query, &rows);
    reference.truncate(dense_limits().k.get());
    let producer = ExhaustiveProducer {
        limits: dense_limits(),
    };
    let (_token, budget) = request_budget(10_000);
    let outcome = run(
        &fixture,
        &with_dense(),
        &query,
        &producer,
        budget.shared(),
        |_| {},
    )
    .unwrap();
    assert_eq!(outcome.body["degraded"], false, "{}", outcome.body);
    assert_eq!(outcome.statuses[2], LaneStatus::Complete);
    assert_eq!(outcome.body["lanes"]["dense"]["status"], "complete");
    let dense_positions: Vec<(String, usize, f64)> = outcome
        .fused
        .entries()
        .iter()
        .filter_map(|entry| {
            entry.lane(Lane::Dense).map(|contribution| {
                let RawScore::Dense(raw) = contribution.raw_score() else {
                    panic!("a dense contribution carries a dense score");
                };
                (
                    entry.occurrence().to_string(),
                    contribution.position().get(),
                    raw,
                )
            })
        })
        .collect();
    assert_eq!(dense_positions.len(), reference.len());
    for (id, position, raw) in &dense_positions {
        let (expected_id, expected_score) = &reference[*position - 1];
        assert_eq!(id, expected_id, "dense position {position}");
        assert_eq!(raw.to_bits(), expected_score.to_bits());
    }
    assert!(
        entry_ids(&outcome.body).len() >= reference.len(),
        "{}",
        outcome.body
    );
    let first = &outcome.body["entries"][0];
    assert_eq!(
        first["lanes"]["dense"]["raw"].as_f64().is_some(),
        outcome.fused.entries()[0].lane(Lane::Dense).is_some()
    );
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unavailable_embedding_lane_degrades_to_a_nonempty_exact_and_lexical_answer() {
    let fixture = Fixture::build().await;
    fixture.store_vectors(vector_for);
    let (_token, budget) = request_budget(10_000);
    let started = Instant::now();
    for reason in ["busy", "starting", "disabled", "failing", "input"] {
        let outcome = degraded(&fixture, budget.shared(), reason);
        assert_eq!(outcome.body["kind"], "fused");
        assert_eq!(outcome.body["degraded"], true);
        assert_eq!(outcome.statuses[2], LaneStatus::Unavailable(reason));
        assert_eq!(outcome.body["lanes"]["dense"]["status"], "unavailable");
        assert_eq!(outcome.body["lanes"]["dense"]["reason"], reason);
        assert!(!entry_ids(&outcome.body).is_empty(), "{}", outcome.body);
        assert!(
            outcome
                .fused
                .entries()
                .iter()
                .all(|entry| entry.lane(Lane::Dense).is_none())
        );
        assert!(
            outcome
                .fused
                .entries()
                .iter()
                .any(|entry| entry.lane(Lane::Exact).is_some())
        );
    }
    assert!(
        Instant::now() < budget.deadline(),
        "{:?}",
        started.elapsed()
    );
    assert!(!budget.is_exhausted());
    fixture.daemon.shutdown().await;
}

struct Cancelling {
    inner: ExhaustiveProducer,
    token: CancellationToken,
}

impl DenseProducer for Cancelling {
    fn rank(
        &self,
        conn: &GuardedConn<'_>,
        kernel: &KernelStore,
        request: DenseRequest<'_>,
    ) -> Result<DenseRanking, DenseRefusal> {
        self.token.cancel();
        self.inner.rank(conn, kernel, request)
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancellation_and_deadline_during_the_dense_scan_end_typed_without_a_ranking() {
    let fixture = Fixture::build().await;
    fixture.store_vectors(vector_for);
    let query = query_vector();
    let producer = ExhaustiveProducer {
        limits: dense_limits(),
    };
    let (token, budget) = request_budget(10_000);
    let mut reached = Vec::new();
    let outcome = run(
        &fixture,
        &with_dense(),
        &query,
        &producer,
        budget.shared(),
        |phase| {
            reached.push(phase);
            if phase == Phase::Dense {
                token.cancel();
            }
        },
    );
    assert_eq!(
        outcome.err(),
        Some(QueryFailure::Terminal(Terminal::Cancelled))
    );
    assert_eq!(reached.last(), Some(&Phase::Dense));

    let (_token, budget) = request_budget(600);
    let mut reached = Vec::new();
    let outcome = run(
        &fixture,
        &with_dense(),
        &query,
        &producer,
        budget.shared(),
        |phase| {
            reached.push(phase);
            if phase == Phase::Dense {
                std::thread::sleep(Duration::from_millis(700));
            }
        },
    );
    assert_eq!(
        outcome.err(),
        Some(QueryFailure::Terminal(Terminal::Deadline))
    );
    assert_eq!(reached.last(), Some(&Phase::Dense));

    let (token, budget) = request_budget(10_000);
    let cancelling = Cancelling {
        inner: ExhaustiveProducer {
            limits: dense_limits(),
        },
        token,
    };
    let outcome = run(
        &fixture,
        &with_dense(),
        &query,
        &cancelling,
        budget.shared(),
        |_| {},
    );
    assert_eq!(
        outcome.err(),
        Some(QueryFailure::Terminal(Terminal::Cancelled)),
        "a cancellation raised inside the producer is the budget's verdict"
    );
    fixture.daemon.shutdown().await;
}

struct Counting {
    inner: ExhaustiveProducer,
    calls: Arc<AtomicUsize>,
}

impl DenseProducer for Counting {
    fn rank(
        &self,
        conn: &GuardedConn<'_>,
        kernel: &KernelStore,
        request: DenseRequest<'_>,
    ) -> Result<DenseRanking, DenseRefusal> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.inner.rank(conn, kernel, request)
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn producer_corruption_is_typed_while_a_foreign_query_shape_degrades_the_lane() {
    let fixture = Fixture::build().await;
    let rows = fixture.store_vectors(vector_for);
    let producer = ExhaustiveProducer {
        limits: dense_limits(),
    };
    let (_token, budget) = request_budget(10_000);

    let wrong_shape = vec![1.0f32; DIMENSION as usize + 1];
    let outcome = run(
        &fixture,
        &with_dense(),
        &wrong_shape,
        &producer,
        budget.shared(),
        |_| {},
    )
    .unwrap();
    assert_eq!(outcome.statuses[2], LaneStatus::Unavailable("query_shape"));
    assert_eq!(outcome.body["degraded"], true);
    assert!(!entry_ids(&outcome.body).is_empty());

    let calls = Arc::new(AtomicUsize::new(0));
    let counting = Counting {
        inner: ExhaustiveProducer {
            limits: dense_limits(),
        },
        calls: Arc::clone(&calls),
    };
    let healthy = run(
        &fixture,
        &with_dense(),
        &query_vector(),
        &counting,
        budget.shared(),
        |_| {},
    )
    .unwrap();
    assert_eq!(healthy.body["degraded"], false);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let outcome = degraded(&fixture, budget.shared(), "busy");
    assert_eq!(outcome.body["degraded"], true);
    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "no producer runs without a query vector"
    );

    fixture.store_raw_vector(&rows[0].0, &codec::encode(&[0.0; DIMENSION as usize]));
    let outcome = run(
        &fixture,
        &with_dense(),
        &query_vector(),
        &producer,
        budget.shared(),
        |_| {},
    );
    assert_eq!(
        outcome.err(),
        Some(QueryFailure::Unavailable("dense_corruption")),
        "a corrupt stored vector ends the request typed"
    );

    let mut over = with_dense();
    over.dense = Some(DenseLimits {
        k: NonZeroUsize::new(MAX_ELIGIBILITY_CANDIDATES + 1).unwrap(),
        ..dense_limits()
    });
    assert_eq!(
        over.validate(),
        Err(LimitsRefusal::Dense {
            bound: "k",
            value: MAX_ELIGIBILITY_CANDIDATES + 1
        })
    );
    fixture.daemon.shutdown().await;
}

/// The dense lane embeds prose; a request that is one selector, or selectors and whitespace, has none, so a ready lane stays undeclared and no producer runs, as the lexical lane already does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_request_without_prose_leaves_a_ready_dense_lane_undeclared_and_runs_no_producer() {
    let fixture = Fixture::build().await;
    fixture.store_vectors(vector_for);
    let calls = Arc::new(AtomicUsize::new(0));
    let counting = Counting {
        inner: ExhaustiveProducer {
            limits: dense_limits(),
        },
        calls: Arc::clone(&calls),
    };
    let (_token, budget) = request_budget(10_000);
    for query in ["id:rule", "id:rule  id:other"] {
        let outcome = execute(
            &fixture.projection,
            &fixture.store,
            Authority {
                project: &fixture.project,
                destination: ArtifactDestination::Local,
            },
            ExactAuthority::NOT_SOUGHT,
            &with_dense(),
            budget.shared(),
            query,
            DenseLane::Ready {
                query: &query_vector(),
                generation_id: GENERATION,
                producer: &counting,
            },
            NOW_MS,
            |_| {},
        )
        .unwrap();
        assert_eq!(
            outcome.statuses[1..],
            [LaneStatus::Undeclared, LaneStatus::Undeclared],
            "{query}: {}",
            outcome.body
        );
        assert_eq!(outcome.body["lanes"]["dense"]["status"], "undeclared");
        assert_eq!(outcome.body["degraded"], false);
        assert!(!entry_ids(&outcome.body).is_empty(), "{}", outcome.body);
        assert!(
            outcome
                .fused
                .entries()
                .iter()
                .all(|entry| entry.lane(Lane::Dense).is_none())
        );
    }
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "no producer runs for a request without prose"
    );
    for query in ["!!!", "id:rule,id:other"] {
        let outcome = execute(
            &fixture.projection,
            &fixture.store,
            Authority {
                project: &fixture.project,
                destination: ArtifactDestination::Local,
            },
            ExactAuthority::NOT_SOUGHT,
            &with_dense(),
            budget.shared(),
            query,
            DenseLane::Ready {
                query: &query_vector(),
                generation_id: GENERATION,
                producer: &counting,
            },
            NOW_MS,
            |_| {},
        );
        match query {
            "!!!" => assert!(
                matches!(outcome, Err(QueryFailure::InvalidQuery(_))),
                "punctuation alone yields no probe: {:?}",
                outcome.err()
            ),
            _ => assert_eq!(
                outcome.unwrap().statuses[1..],
                [LaneStatus::Undeclared, LaneStatus::Undeclared],
                "{query}"
            ),
        }
    }
    assert_eq!(
        calls.load(Ordering::SeqCst),
        0,
        "residual punctuation between selectors is not prose"
    );

    let prose = run(
        &fixture,
        &with_dense(),
        &query_vector(),
        &counting,
        budget.shared(),
        |_| {},
    )
    .unwrap();
    assert_eq!(prose.statuses[2], LaneStatus::Complete);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    fixture.daemon.shutdown().await;
}

/// When lexical analysis refuses prose, a ready dense lane returns a degraded dense-only fusion instead of `no_lane`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_ready_dense_lane_serves_alone_when_the_lexical_lane_refuses_the_prose() {
    let fixture = Fixture::build().await;
    fixture.store_vectors(vector_for);
    let producer = ExhaustiveProducer {
        limits: dense_limits(),
    };
    let limits = with_dense();
    let words: Vec<String> = (0..=limits.probes.get())
        .map(|i| format!("word{i}"))
        .collect();
    let query = words.join(" ");
    let (_token, budget) = request_budget(10_000);
    let outcome = execute(
        &fixture.projection,
        &fixture.store,
        Authority {
            project: &fixture.project,
            destination: ArtifactDestination::Local,
        },
        ExactAuthority::NOT_SOUGHT,
        &limits,
        budget.shared(),
        &query,
        DenseLane::Ready {
            query: &query_vector(),
            generation_id: GENERATION,
            producer: &producer,
        },
        NOW_MS,
        |_| {},
    );
    let outcome = match outcome {
        Ok(outcome) => outcome,
        Err(failure) => panic!("a ready dense lane serves the query: {failure:?}"),
    };
    assert_eq!(
        outcome.statuses,
        [
            LaneStatus::Undeclared,
            LaneStatus::Unavailable("too_many_atoms"),
            LaneStatus::Complete
        ],
        "{}",
        outcome.body
    );
    assert_eq!(outcome.body["degraded"], true);
    assert!(!entry_ids(&outcome.body).is_empty(), "{}", outcome.body);
    assert!(
        outcome
            .fused
            .entries()
            .iter()
            .all(|entry| entry.lane(Lane::Dense).is_some())
    );

    let undeclared = execute(
        &fixture.projection,
        &fixture.store,
        Authority {
            project: &fixture.project,
            destination: ArtifactDestination::Local,
        },
        ExactAuthority::NOT_SOUGHT,
        &limits,
        budget.shared(),
        &query,
        DenseLane::Undeclared,
        NOW_MS,
        |_| {},
    );
    assert!(
        matches!(undeclared, Err(QueryFailure::Unavailable("no_lane"))),
        "every declared lane failing is still no_lane: {:?}",
        undeclared.err()
    );
    fixture.daemon.shutdown().await;
}

/// More messages than the production `k` lie nearer to the query than every memory, and one has no vector yet. The dense lane ranks the memories alone, so the whole answer is the one with no message stored, each raw score in it too, and the lane is complete.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nearer_messages_take_no_dense_place_from_a_memory() {
    let fixture = Fixture::build().await;
    let like = fixture.store_vectors(vector_for)[0].0.clone();
    let mut limits = QueryRouteLimits::production();
    let mut dense = limits.dense.unwrap();
    dense.unit_norm_tolerance = dense_limits().unit_norm_tolerance;
    limits.dense = Some(dense);
    let producer = ExhaustiveProducer { limits: dense };
    let search = || {
        let (_token, budget) = request_budget(10_000);
        let (query, shared) = (query_vector(), budget.shared());
        run(&fixture, &limits, &query, &producer, shared, |_| {}).unwrap()
    };
    let alone = search();
    assert_eq!(alone.statuses[2], LaneStatus::Complete);
    let ranked = (alone.fused.entries().iter()).filter(|entry| entry.lane(Lane::Dense).is_some());
    assert_eq!(ranked.count(), fixture.live_candidates().len());

    let messages = fixture.non_claim_rows(&like, "messages", "nearer words", 1..=65);
    for id in &messages[1..] {
        fixture.store_raw_vector(id, &codec::encode(&query_vector()));
    }
    assert_eq!(search().body, alone.body);
    fixture.daemon.shutdown().await;
}

/// The query's words stand in messages alone, so the dense lane alone finds the memories, and the messages rank between them. The memories take the answer's rows first in the order of their vectors. They are also the rows that validation reads: with a corrupt one in the place that marks the answer cut the search fails closed, and one row shorter it is unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn memories_that_only_their_vectors_find_keep_their_places_among_messages() {
    let fixture = Fixture::build().await;
    let vectors = fixture.store_vectors(vector_for);
    fixture.non_claim_rows(&vectors[0].0, "messages", "nearer words", 1..=64);
    let memories: Vec<String> = (dense_reference(&query_vector(), &vectors).into_iter())
        .take(dense_limits().k.get())
        .map(|(id, _)| id)
        .collect();
    let mut limits = QueryRouteLimits::production();
    limits.dense = Some(dense_limits());
    let search = |rows: usize| {
        let mut limits = limits.clone();
        limits.result_rows = NonZeroUsize::new(rows).unwrap();
        let (_token, budget) = request_budget(10_000);
        let producer = ExhaustiveProducer {
            limits: dense_limits(),
        };
        let authority = Authority {
            project: &fixture.project,
            destination: ArtifactDestination::Local,
        };
        let dense = DenseLane::Ready {
            query: &query_vector(),
            generation_id: GENERATION,
            producer: &producer,
        };
        execute(
            &fixture.projection,
            &fixture.store,
            authority,
            ExactAuthority::NOT_SOUGHT,
            &limits,
            budget.shared(),
            "nearer words",
            dense,
            NOW_MS,
            |_| {},
        )
        .map(|outcome| outcome.body)
    };
    for rows in 1..=memories.len() {
        let body = search(rows).unwrap();
        assert_eq!(entry_ids(&body), memories[..rows]);
        assert_eq!(body["truncated"], true);
    }
    // The eight memory rows and the 24 best messages are the 32 best rows, and the answer lists them as they rank.
    let full = search(32).unwrap();
    let positions =
        (full["entries"].as_array().unwrap().iter()).map(|entry| entry["position"].as_u64());
    assert!(positions.eq((1..=32).map(Some)), "{full}");
    assert!(memories.iter().all(|id| entry_ids(&full).contains(id)));
    let last = memories.len() - 1;
    let before = search(last - 1).unwrap();
    assert!(
        before["entries"][1]["position"].as_u64() > Some(2),
        "{before}"
    );
    fixture
        .projection
        .write(|conn| {
            conn.execute(
                "UPDATE exact_associations SET extraction_version=7 WHERE occurrence_id=?1",
                [&memories[last]],
            )?;
            Ok(())
        })
        .unwrap();
    let refused = QueryFailure::Unavailable("claim_validation");
    assert_eq!(search(last).err(), Some(refused));
    assert_eq!(search(last - 1).unwrap(), before);
    fixture.daemon.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_coverage_shortfall_and_a_row_bound_leave_the_dense_lane_incomplete() {
    let fixture = Fixture::build().await;
    let candidates = fixture.live_candidates();
    let withheld = candidates[0].occurrence_id.clone();
    let rows = fixture.store_vectors(vector_for);
    fixture
        .projection
        .write(|conn| {
            conn.execute(
                "DELETE FROM occurrence_vectors WHERE occurrence_id=?1",
                [withheld.as_str()],
            )?;
            Ok(())
        })
        .unwrap();
    let producer = ExhaustiveProducer {
        limits: dense_limits(),
    };
    let (_token, budget) = request_budget(10_000);
    let outcome = run(
        &fixture,
        &with_dense(),
        &query_vector(),
        &producer,
        budget.shared(),
        |_| {},
    )
    .unwrap();
    assert_eq!(
        outcome.statuses[2],
        LaneStatus::incomplete("coverage_shortfall"),
        "{}",
        outcome.body
    );
    assert_eq!(outcome.body["degraded"], true);
    assert!(
        outcome
            .fused
            .entries()
            .iter()
            .filter(|entry| entry.lane(Lane::Dense).is_some())
            .count()
            < rows.len()
    );

    fixture.store_vectors(vector_for);
    let mut bounded = with_dense();
    let narrow = DenseLimits {
        max_rows: NonZeroUsize::new(1).unwrap(),
        ..dense_limits()
    };
    bounded.dense = Some(narrow);
    let producer = ExhaustiveProducer { limits: narrow };
    let outcome = run(
        &fixture,
        &bounded,
        &query_vector(),
        &producer,
        budget.shared(),
        |_| {},
    )
    .unwrap();
    assert_eq!(
        outcome.statuses[2],
        LaneStatus::incomplete("row_bound"),
        "{}",
        outcome.body
    );
    assert_eq!(outcome.body["degraded"], true);

    let mut bad = with_dense();
    bad.dense = Some(DenseLimits {
        unit_norm_tolerance: f64::NAN,
        ..dense_limits()
    });
    assert_eq!(bad.validate(), Err(LimitsRefusal::DenseTolerance));
    fixture.daemon.shutdown().await;
}
