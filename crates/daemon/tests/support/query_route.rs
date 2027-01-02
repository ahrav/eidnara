//! A `KernelDaemon` whose kernel holds three decisions, a projection built from its snapshot, and the route limits the query-route tests share.

use std::collections::BTreeMap;
use std::num::{NonZeroU64, NonZeroUsize};
use std::sync::Arc;
use std::time::Duration;

use daemon::claim_sources::{ClaimMaterializer, MaterializationEnd};
use daemon::harness_sources::{
    Harness, SessionIdentity, SourcePublisher, UnitDisposition, opencode_units, publish_screened,
};
use daemon::kernel_route_fixtures::{ensure_domain, ensure_route_scope};
use daemon::projection_gates::{Admission, EntryPoint, ProjectionHook};
use daemon::query_route::{
    DenseLane, DenseLimits, ExactAuthority, ExactCertification, Phase, QueryFailure, QueryOutcome,
    QueryRouteLimits, execute,
};
use daemon::request_budget::{RequestBudget, SharedBudget};
use daemon::search_projection::SearchProjection;
use host_runtime::CancelSignal;
use kernel::source_identity::OCCURRENCE_ENCODING_VERSION;
use kernel::{
    ArtifactDestination, CommitIntent, CommitPageBounds, KernelStore, ProjectScope, ProviderEgress,
    SourceHold, SourceHoldAdmission, SourceHoldBinding, SourceHoldBounds, SourcePageBounds,
    SourceRow,
};
use retrieval::batch::read_checkpoint;
use retrieval::batch::{
    BatchBounds, MutationIdentity, VectorGeneration, batch_from_rows, register_generation,
    row_identities,
};
use retrieval::dense::codec;
use retrieval::eligibility::{Authority, OccurrenceCandidate, live_candidates};
use retrieval::exact::{
    CompletenessCertificate, EXTRACTION_VERSION, ExactQuery, Intent, LookupContext, SelectorBounds,
    SelectorValue, classify, page,
};
use retrieval::fusion::{
    FusionParameters, Lane, LaneHit, LaneRanking, LaneWeights, OccurrenceId, RawScore,
};
use retrieval::lexical::{LexicalBounds, analyze, analyze_segments, compile, retrieve};
use retrieval::{PersistBounds, ProjectionIdentity, install_identity};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;

use super::kernel_daemon::KernelDaemon;

pub const GENERATION: &str = "gen-1";
pub const DIMENSION: u32 = 8;
pub const CONSUMER: &str = "search";
pub const POLICY: &str = "source-policy.v1";
pub const FOREIGN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
pub const FINGERPRINT: &str = "a2b4c6d8e0f01234a2b4c6d8e0f01234a2b4c6d8e0f01234a2b4c6d8e0f01234";
pub const MEMORY: &str = "memory";
pub const DAY_MS: i64 = 24 * 60 * 60 * 1000;
pub const MODEL: &str = "tiny-test-model";
pub const NOW: i64 = 1_700_000_000_000;
/// [`NOW`] as the instant a request arrives.
pub const NOW_MS: u64 = NOW as u64;
pub const QUERY: &str = "id:rule explicit contract";
pub const WEIGHTS: LaneWeights = LaneWeights {
    exact: 2.0,
    lexical: 1.0,
    dense: 1.0,
};
pub const K: f64 = 7.0;
pub const ALL_PHASES: [Phase; 10] = [
    Phase::Probes,
    Phase::Exact,
    Phase::Lexical,
    Phase::Dense,
    Phase::Admission,
    Phase::Fusion,
    Phase::Revalidation,
    Phase::ClaimValidation,
    Phase::Materialization,
    Phase::Response,
];

pub fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "query-route-test".to_string(),
        operation_key: key.to_string(),
        request_digest: format!("{:x}", Sha256::digest(key.as_bytes())),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

pub fn commit_bounds() -> CommitPageBounds {
    CommitPageBounds {
        max_commits: NonZeroUsize::new(8).unwrap(),
        max_rows: NonZeroUsize::new(1024).unwrap(),
        max_payload_bytes: NonZeroU64::new(1 << 20).unwrap(),
    }
}

pub fn batch_bounds() -> BatchBounds {
    BatchBounds {
        persist: PersistBounds {
            max_records: NonZeroUsize::new(1024).unwrap(),
            max_payload_bytes: NonZeroUsize::new(1 << 16).unwrap(),
            max_tuple_bytes: NonZeroUsize::new(2048).unwrap(),
        },
        max_source_bytes: NonZeroUsize::new(1 << 16).unwrap(),
        max_local_mutations: NonZeroUsize::new(1024).unwrap(),
        max_pending: NonZeroUsize::new(1024).unwrap(),
    }
}

pub fn page_bounds() -> SourcePageBounds {
    SourcePageBounds {
        max_rows: NonZeroUsize::new(64).unwrap(),
        max_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
        max_decoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
        max_row_bytes: NonZeroU64::new(1 << 16).unwrap(),
    }
}

pub fn projection_identity(kernel_incarnation_id: &str) -> ProjectionIdentity {
    ProjectionIdentity {
        schema_version: retrieval::SCHEMA_VERSION,
        kernel_incarnation_id: kernel_incarnation_id.to_string(),
        projection_policy_version: POLICY.to_string(),
        identity_contract_version: "search-projection-identity-v5".to_string(),
        limit_manifest_protocol_version: "limits.v1".to_string(),
        embedding_model: MODEL.to_string(),
        tokenizer_fingerprint: FINGERPRINT.to_string(),
        analysis_identity: retrieval::lexical::AnalysisIdentity::current()
            .as_str()
            .to_string(),
        vector_dimension: DIMENSION,
        generation_epoch: 1,
    }
}

pub fn limits() -> QueryRouteLimits {
    QueryRouteLimits {
        query_bytes: NonZeroUsize::new(512).unwrap(),
        probes: NonZeroUsize::new(16).unwrap(),
        lexical_scan_rows: NonZeroUsize::new(256).unwrap(),
        lexical_accepted: NonZeroUsize::new(64).unwrap(),
        lexical_qualifying_matches: NonZeroUsize::new(10_000).unwrap(),
        lexical_rank_budget: NonZeroUsize::new(15_000).unwrap(),
        validation_batch: NonZeroUsize::new(16).unwrap(),
        exact_page_rows: NonZeroUsize::new(16).unwrap(),
        exact_pages: NonZeroUsize::new(4).unwrap(),
        fused_union: NonZeroUsize::new(64).unwrap(),
        result_rows: NonZeroUsize::new(32).unwrap(),
        response_bytes: NonZeroUsize::new(1 << 16).unwrap(),
        deadline_ceiling: Duration::from_secs(20),
        fusion: FusionParameters::new(WEIGHTS, K).unwrap(),
        dense: None,
    }
}

pub fn request_budget(remaining_ms: u64) -> (CancellationToken, RequestBudget) {
    let token = CancellationToken::new();
    let budget = RequestBudget::derive(
        CancelSignal::observing(token.clone()),
        Some(remaining_ms),
        Some(Duration::from_secs(20)),
    )
    .unwrap();
    (token, budget)
}

/// The operation that inserts a memory of `kind` under the object `id`.
pub fn insert(id: &str, kind: &str, summary: &str, rationale: &str) -> Value {
    json!({"op": "insert_decision", "spec": {
        "decision_id": format!("{id}-decision"),
        "object_id": id,
        "domain_id": MEMORY,
        "decision_kind": kind,
        "payload": {"summary": summary, "rationale": rationale},
        "source_id": format!("{id}-lineage"),
        "source_revision": 1,
    }})
}

pub struct Fixture {
    pub daemon: KernelDaemon,
    pub store: Arc<KernelStore>,
    /// The kernel incarnation the fixture projection is built for.
    pub kernel_incarnation: String,
    pub project: ProjectScope,
    pub projection: SearchProjection,
    _dir: tempfile::TempDir,
}

impl Fixture {
    pub async fn build() -> Self {
        Self::build_with(&[]).await
    }

    /// [`Self::build`] with each `(object, decision kind, summary)` in `extra` committed beside the three decisions.
    pub async fn build_with(extra: &[(&str, &str, &str)]) -> Self {
        let daemon = KernelDaemon::start().await;
        let store = daemon.store();
        let kernel_incarnation = store
            .database_incarnation_id_within_budget(&kernel::applicability::EvalBudget::unbounded())
            .unwrap();
        ClaimMaterializer::register(&store, NOW).unwrap();
        let decisions = [
            (
                "rule",
                "PROJECT_RULES",
                "Keep the public contract explicit.",
            ),
            ("other", "PROJECT_RULES", "Name things after the contract."),
            ("third", "PROJECT_RULES", "Short names win."),
        ]
        .iter()
        .chain(extra)
        .map(|(object, kind, summary)| insert(object, kind, summary, &format!("because {object}")))
        .collect();
        let created = daemon.commit("create", decisions).await;
        assert_eq!(created["state"]["kind"], "available", "{created}");
        let scope_id = daemon.read("explicit_search", None, None).await["rows"][0]["scope_id"]
            .as_str()
            .unwrap()
            .to_string();
        let project = ProjectScope::new(scope_id.strip_prefix("project:").unwrap()).unwrap();
        store
            .commit(intent("search"), |envelope| {
                envelope.register_outbox_consumer(CONSUMER, 1)?;
                Ok(String::new())
            })
            .unwrap();
        let mut materializer = ClaimMaterializer::new(&store, ProviderEgress::LocalOnly);
        let report = materializer.run_episode(commit_bounds(), NOW).unwrap();
        assert!(
            matches!(report.end, MaterializationEnd::ReachedTarget),
            "{report:?}"
        );
        let (projection, dir) = Self::empty_projection(&kernel_incarnation);
        let fixture = Self {
            daemon,
            store,
            kernel_incarnation,
            project,
            projection,
            _dir: dir,
        };
        fixture.project_snapshot(2);
        fixture
    }

    fn empty_projection(kernel_incarnation: &str) -> (SearchProjection, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let projection = SearchProjection::open(dir.path()).unwrap();
        projection
            .write(|conn| {
                install_identity(conn, &projection_identity(kernel_incarnation), 1)?;
                register_generation(conn, &generation(), 1).map(|_| ())
            })
            .unwrap();
        (projection, dir)
    }

    /// Publishes what the kernel holds now and builds the projection from it anew.
    pub fn rebuild_projection(&mut self) {
        ClaimMaterializer::new(&self.store, ProviderEgress::LocalOnly)
            .run_episode(commit_bounds(), NOW)
            .unwrap();
        (self.projection, self._dir) = Self::empty_projection(&self.kernel_incarnation);
        self.project_snapshot(2);
    }

    fn binding(&self) -> SourceHoldBinding {
        SourceHoldBinding {
            consumer_id: CONSUMER.to_string(),
            lease_epoch: self.store.lease_epoch(),
            source_policy_version: POLICY.to_string(),
        }
    }

    fn capture(&self) -> SourceHold {
        self.store
            .capture_source_hold(
                &self.binding(),
                SourceHoldBounds {
                    max_descriptor_rows: NonZeroUsize::new(1024).unwrap(),
                    admission: SourceHoldAdmission {
                        max_references: NonZeroUsize::new(1024).unwrap(),
                        max_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
                    },
                    expiry_ms: NonZeroU64::new((20 * DAY_MS) as u64).unwrap(),
                },
            )
            .unwrap()
    }

    fn export(&self, hold: &SourceHold) -> Vec<SourceRow> {
        let binding = self.binding();
        let mut rows = Vec::new();
        let mut cursor = None;
        loop {
            let page = self
                .store
                .export_source_page(
                    &binding,
                    &hold.hold_id,
                    hold.captured_at,
                    kernel::ExportWindow::Snapshot,
                    cursor.as_ref(),
                    page_bounds(),
                )
                .unwrap();
            rows.extend(page.rows);
            match page.next {
                Some(next) => cursor = Some(next),
                None => return rows,
            }
        }
    }

    pub fn project_snapshot(&self, now: i64) {
        let hold = self.capture();
        let rows = self.export(&hold);
        let identities = row_identities(&rows);
        let batch = batch_from_rows(
            &rows,
            &identities,
            MutationIdentity {
                kernel_incarnation_id: self.kernel_incarnation.clone(),
                hold_id: hold.hold_id.clone(),
                snapshot_commit_seq: hold.snapshot,
                through_commit_seq: hold.snapshot,
            },
            Some(GENERATION),
        )
        .unwrap();
        self.projection
            .apply_batch(&batch, batch_bounds(), now)
            .unwrap();
        self.store
            .release_source_hold(&self.binding(), &hold.hold_id, hold.captured_at)
            .unwrap();
    }

    /// Retires `object` in the kernel and materializes the retirement into the source descriptors the eligibility adapter judges, leaving the projection's rows in place.
    pub async fn retire(&self, object: &str) {
        let retired = self
            .daemon
            .commit(
                &format!("retire-{object}"),
                vec![json!({"op": "retire_decision", "object_id": object})],
            )
            .await;
        assert_eq!(retired["state"]["kind"], "available", "{retired}");
        let report = ClaimMaterializer::new(&self.store, ProviderEgress::LocalOnly)
            .run_episode(commit_bounds(), NOW)
            .unwrap();
        assert!(report.retired > 0, "{report:?}");
    }

    /// Advances the kernel tip without touching any decision the fixture queries.
    pub fn move_kernel_snapshot(&self) {
        self.store
            .commit(intent("move-snapshot"), |envelope| {
                envelope.retire_decision("third")?;
                Ok(String::new())
            })
            .unwrap();
    }

    /// Copies the occurrence behind `occurrence_id` under an identifier outside the contract spelling, with a lexical row so the lexical lane hits it.
    pub fn corrupt_lexical_copy(&self, occurrence_id: &str) {
        self.projection
            .write(|conn| {
                conn.execute(
                    "INSERT INTO occurrences(occurrence_id,tuple,lineage_id,class,revision,representation,
                         span_start,span_end,payload_id,domain_id,sensitivity,source_object_id,
                         source_evidence_id,source_artifact_digest,created_commit_seq,persisted_at)
                     SELECT 'not-an-occurrence-identifier',tuple,lineage_id,class,revision,representation,
                         span_start,span_end,payload_id,domain_id,sensitivity,source_object_id,
                         source_evidence_id,source_artifact_digest,created_commit_seq,persisted_at
                     FROM occurrences WHERE occurrence_id=?1",
                    [occurrence_id],
                )?;
                conn.execute(
                    "INSERT INTO lexical(rowid,original,parts,occurrence_id)
                     SELECT 1<<40,original,parts,'not-an-occurrence-identifier'
                     FROM lexical WHERE occurrence_id=?1",
                    [occurrence_id],
                )?;
                Ok(())
            })
            .unwrap();
    }

    /// Publishes `count` OpenCode messages of one session, each as `message` gives it for its number, through the daemon's own capture.
    pub fn capture_session(&self, count: usize, message: impl Fn(usize) -> Value) {
        let mut route = None;
        self.store
            .commit(intent("capture-scope"), |envelope| {
                ensure_domain(envelope, "harness-capture")?;
                route = Some(ensure_route_scope(envelope, self.daemon.project())?);
                Ok(String::new())
            })
            .unwrap();
        let (project_id, scope) = route.unwrap();
        let session = SessionIdentity {
            project_id,
            harness: Harness::OpenCode,
            session_id: "earlier".to_owned(),
        };
        let publisher = SourcePublisher {
            kernel: &self.store,
            domain_id: "harness-capture",
            scope_id: Some(&scope),
            egress: ProviderEgress::LocalOnly,
            sensitivity: kernel::Sensitivity::Normal,
        };
        let units: Vec<_> = (0..count)
            .flat_map(|number| opencode_units(&session, &message(number)).unwrap())
            .collect();
        for units in units.chunks(32) {
            for unit in publish_screened(&publisher, units, NOW, None).unwrap() {
                assert!(matches!(unit, UnitDisposition::Published(_)), "{unit:?}");
            }
        }
    }

    /// Stores a row of `class` that holds `text` for each of `numbers`, with the source of the claim `occurrence_id`, so the kernel judges it as it judges that claim. Their lexical rowids are their numbers. Returns their identifiers, which sort in order and ahead of every claim's.
    pub fn non_claim_rows(
        &self,
        occurrence_id: &str,
        class: &str,
        text: &str,
        numbers: std::ops::RangeInclusive<usize>,
    ) -> Vec<String> {
        let ids: Vec<String> = numbers.map(|number| format!("{number:064x}")).collect();
        let bounds = LexicalBounds {
            max_input_bytes: NonZeroUsize::new(512).unwrap(),
            max_atoms: NonZeroUsize::new(512).unwrap(),
        };
        let analysis = analyze(text, bounds).unwrap();
        let (original, parts) = (analysis.original_text(), analysis.parts_text());
        self.projection
            .write(|conn| {
                for id in &ids {
                    conn.execute(
                        "INSERT INTO occurrences(occurrence_id,tuple,lineage_id,class,revision,representation,
                             span_start,span_end,payload_id,domain_id,sensitivity,source_object_id,
                             source_evidence_id,source_artifact_digest,created_commit_seq,persisted_at)
                         SELECT ?2,tuple,lineage_id,?3,revision,representation,
                             span_start,span_end,payload_id,domain_id,sensitivity,source_object_id,
                             source_evidence_id,source_artifact_digest,created_commit_seq,persisted_at
                         FROM occurrences WHERE occurrence_id=?1",
                        [occurrence_id, id, class],
                    )?;
                    conn.execute(
                        "INSERT INTO lexical_others(rowid,original,parts,occurrence_id) VALUES (?1,?2,?3,?4)",
                        rusqlite::params![i64::from_str_radix(id, 16).unwrap(), original, parts, id],
                    )?;
                }
                Ok(())
            })
            .unwrap();
        ids
    }

    pub fn run(
        &self,
        limits: &QueryRouteLimits,
        shared: &SharedBudget,
        query: &str,
        before_phase: impl FnMut(Phase),
    ) -> Result<QueryOutcome, QueryFailure> {
        self.run_at(NOW_MS, limits, shared, query, before_phase)
    }

    /// [`Self::run`] for a request that arrived at `now_ms`.
    pub fn run_at(
        &self,
        now_ms: u64,
        limits: &QueryRouteLimits,
        shared: &SharedBudget,
        query: &str,
        before_phase: impl FnMut(Phase),
    ) -> Result<QueryOutcome, QueryFailure> {
        execute(
            &self.projection,
            &self.store,
            Authority {
                project: &self.project,
                destination: ArtifactDestination::Local,
            },
            ExactAuthority::NOT_SOUGHT,
            limits,
            shared,
            query,
            DenseLane::Undeclared,
            now_ms,
            before_phase,
        )
    }

    /// A completeness certificate for the projection's current checkpoint under [`INVENTORY_EPOCH`], as a pinned family at the kernel tip issues one.
    pub fn certificate(&self) -> CompletenessCertificate {
        let budget = kernel::applicability::EvalBudget::unbounded();
        let kernel_incarnation = self
            .store
            .capture_commit_read_target_within_budget(&budget)
            .unwrap()
            .incarnation;
        let checkpoint = self
            .projection
            .read(|conn| read_checkpoint(conn, &self.kernel_incarnation))
            .unwrap()
            .unwrap();
        CompletenessCertificate {
            canonical_incarnation_id: self.kernel_incarnation.clone(),
            kernel_incarnation,
            inventory_epoch: INVENTORY_EPOCH.to_string(),
            identity_contract_version: projection_identity(&self.kernel_incarnation)
                .identity_contract_version,
            extraction_version: EXTRACTION_VERSION,
            complete_through_commit_seq: checkpoint.checkpoint_commit_seq,
            projection: checkpoint,
        }
    }

    /// [`Self::run`] with the exact lane resolving under `certification`.
    pub fn run_certified(
        &self,
        limits: &QueryRouteLimits,
        shared: &SharedBudget,
        query: &str,
        certification: ExactCertification<'_>,
        before_phase: impl FnMut(Phase),
    ) -> Result<QueryOutcome, QueryFailure> {
        execute(
            &self.projection,
            &self.store,
            Authority {
                project: &self.project,
                destination: ArtifactDestination::Local,
            },
            ExactAuthority::Certified(&certification),
            limits,
            shared,
            query,
            DenseLane::Undeclared,
            NOW_MS,
            before_phase,
        )
    }

    pub fn run_with_scope(
        &self,
        project: &ProjectScope,
        shared: &SharedBudget,
    ) -> Result<QueryOutcome, QueryFailure> {
        execute(
            &self.projection,
            &self.store,
            Authority {
                project,
                destination: ArtifactDestination::Local,
            },
            ExactAuthority::NOT_SOUGHT,
            &limits(),
            shared,
            QUERY,
            DenseLane::Undeclared,
            NOW_MS,
            |_| {},
        )
    }

    pub fn oracle(&self, shared: &SharedBudget) -> Vec<String> {
        let limits = limits();
        let intent = classify(
            QUERY,
            SelectorBounds {
                max_input_bytes: limits.query_bytes,
                max_value_bytes: limits.query_bytes,
                max_selectors: limits.query_bytes,
            },
        )
        .unwrap();
        let Intent::Hybrid(mentions) = &intent else {
            panic!("the fixture query mixes a selector with prose");
        };
        let SelectorValue::Text(object_id) = &mentions[0].selector.value else {
            panic!("the fixture selector names an object");
        };
        self.projection
            .read(|conn| {
                let context = LookupContext {
                    kernel_incarnation_id: &self.kernel_incarnation,
                    page_rows: limits.exact_page_rows,
                    budget: shared.eval(),
                };
                let mut exact = Vec::new();
                let mut cursor = None;
                loop {
                    let page = page(
                        conn,
                        &context,
                        &ExactQuery::CanonicalObject(object_id.as_bytes()),
                        cursor.as_ref(),
                    )
                    .unwrap();
                    exact.extend(page.rows.iter().map(|row| LaneHit {
                        occurrence: OccurrenceId::parse(&row.occurrence_id).unwrap(),
                        raw_score: RawScore::Exact,
                    }));
                    cursor = page.next;
                    if cursor.is_none() {
                        break;
                    }
                }
                let analysis = analyze_segments(
                    &intent.lexical_segments(QUERY),
                    LexicalBounds {
                        max_input_bytes: limits.query_bytes,
                        max_atoms: limits.probes,
                    },
                )
                .unwrap();
                let retrieval = retrieve(
                    conn,
                    &self.store,
                    &compile(&analysis),
                    Authority {
                        project: &self.project,
                        destination: ArtifactDestination::Local,
                    },
                    limits.lexical_retrieval_bounds(),
                    shared.eval(),
                )
                .unwrap();
                let lexical = retrieval.contributions.iter().map(|c| LaneHit {
                    occurrence: OccurrenceId::parse(&c.occurrence_id).unwrap(),
                    raw_score: RawScore::Lexical(c.rank),
                });
                let exact =
                    LaneRanking::consolidate(Lane::Exact, OCCURRENCE_ENCODING_VERSION, exact)
                        .unwrap();
                let lexical =
                    LaneRanking::consolidate(Lane::Lexical, OCCURRENCE_ENCODING_VERSION, lexical)
                        .unwrap();
                assert!(!exact.entries().is_empty() && !lexical.entries().is_empty());
                let mut scores: BTreeMap<OccurrenceId, f64> = BTreeMap::new();
                for (ranking, weight) in [(&exact, WEIGHTS.exact), (&lexical, WEIGHTS.lexical)] {
                    for entry in ranking.entries() {
                        *scores.entry(*entry.occurrence()).or_insert(0.0) +=
                            weight / (K + entry.position().get() as f64);
                    }
                }
                let mut ordered: Vec<(OccurrenceId, f64)> = scores.into_iter().collect();
                ordered.sort_by(|(left_id, left), (right_id, right)| {
                    right
                        .partial_cmp(left)
                        .unwrap()
                        .then_with(|| left_id.cmp(right_id))
                });
                Ok(ordered.into_iter().map(|(id, _)| id.to_string()).collect())
            })
            .unwrap()
    }
}

/// The inventory epoch [`Fixture::certificate`] certifies under.
pub const INVENTORY_EPOCH: &str = "inventory-query-route";

/// The current inventory epoch a fixture certification reads: always [`INVENTORY_EPOCH`].
pub fn fixed_epoch() -> String {
    INVENTORY_EPOCH.to_string()
}

/// A reader's admission whose withdrawal `token` controls.
pub fn grant(token: CancellationToken) -> Admission {
    Admission {
        hook: ProjectionHook::EmbeddingBootstrap,
        entry: EntryPoint::Reload,
        invalidated: token,
    }
}

/// Each of an answer's `entries` as its identifier, position, score and decision.
pub fn places(entries: &[Value]) -> Vec<Value> {
    (entries.iter())
        .map(|entry| {
            json!([
                entry["occurrence_id"],
                entry["position"],
                entry["score"],
                entry["canonical"]["decision_object_id"]
            ])
        })
        .collect()
}

pub fn entry_ids(body: &Value) -> Vec<String> {
    body["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["occurrence_id"].as_str().unwrap().to_string())
        .collect()
}

pub fn generation() -> VectorGeneration {
    VectorGeneration {
        generation_id: GENERATION.to_string(),
        embedding_model: MODEL.to_string(),
        tokenizer_fingerprint: FINGERPRINT.to_string(),
        vector_dimension: DIMENSION,
        generation_epoch: 1,
    }
}

pub fn dense_limits(k: usize) -> DenseLimits {
    DenseLimits {
        k: NonZeroUsize::new(k).unwrap(),
        page_rows: NonZeroUsize::new(4).unwrap(),
        max_rows: NonZeroUsize::new(64).unwrap(),
        unit_norm_tolerance: 1e-3,
    }
}

/// A unit vector derived from the identifier alone, so rows differ by
/// occurrence and the reference order is reproducible.
pub fn vector_for(occurrence_id: &str) -> Vec<f32> {
    let seed = occurrence_id.bytes().fold(0u32, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(u32::from(b))
    });
    let mut raw = [0.0f32; DIMENSION as usize];
    for (i, slot) in raw.iter_mut().enumerate() {
        let bit = (seed >> (i * 3)) & 0b111;
        *slot = 0.2 + bit as f32 * 0.1;
    }
    unit(raw)
}

pub fn query_vector() -> Vec<f32> {
    unit([0.9, 0.1, 0.6, 0.2, 0.3, 0.7, 0.1, 0.4])
}

pub fn unit(raw: [f32; DIMENSION as usize]) -> Vec<f32> {
    let norm = raw.iter().map(|x| x * x).sum::<f32>().sqrt();
    raw.iter().map(|x| x / norm).collect()
}

impl Fixture {
    pub fn live_candidates(&self) -> Vec<OccurrenceCandidate> {
        self.projection
            .read(|conn| live_candidates(conn, None, NonZeroUsize::new(64).unwrap()))
            .unwrap()
    }

    /// Stores `vector_of(occurrence_id)` for every live occurrence under the fixture generation and marks its job embedded.
    pub fn store_vectors(&self, vector_of: impl Fn(&str) -> Vec<f32>) -> Vec<(String, Vec<f32>)> {
        let rows: Vec<(String, Vec<f32>)> = self
            .live_candidates()
            .into_iter()
            .map(|candidate| {
                let vector = vector_of(&candidate.occurrence_id);
                (candidate.occurrence_id, vector)
            })
            .collect();
        self.projection
            .write(|conn| {
                for (occurrence_id, vector) in &rows {
                    conn.execute(
                        "INSERT OR REPLACE INTO occurrence_vectors(occurrence_id,generation_id,vector,vector_dimension,input_bytes,input_tokens,completed_at) VALUES (?1,?2,?3,?4,1,1,1)",
                        rusqlite::params![occurrence_id, GENERATION, codec::encode(vector), DIMENSION],
                    )?;
                    conn.execute(
                        "UPDATE embedding_jobs SET state='embedded' WHERE occurrence_id=?1",
                        [occurrence_id],
                    )?;
                }
                Ok(())
            })
            .unwrap();
        rows
    }

    pub fn store_raw_vector(&self, occurrence_id: &str, bytes: &[u8]) {
        self.projection
            .write(|conn| {
                conn.execute(
                    "INSERT OR REPLACE INTO occurrence_vectors(occurrence_id,generation_id,vector,vector_dimension,input_bytes,input_tokens,completed_at) VALUES (?1,?2,?3,?4,1,1,1)",
                    rusqlite::params![occurrence_id, GENERATION, bytes, DIMENSION],
                )?;
                Ok(())
            })
            .unwrap();
    }
}

/// Inner-product order over `rows`, best first, ties by identifier bytes.
pub fn dense_reference(query: &[f32], rows: &[(String, Vec<f32>)]) -> Vec<(String, f64)> {
    let mut scored: Vec<(String, f64)> = rows
        .iter()
        .map(|(id, vector)| {
            (
                id.clone(),
                vector
                    .iter()
                    .zip(query)
                    .map(|(a, b)| f64::from(*a) * f64::from(*b))
                    .sum(),
            )
        })
        .collect();
    scored.sort_by(|(left_id, left), (right_id, right)| {
        right
            .partial_cmp(left)
            .unwrap()
            .then_with(|| left_id.cmp(right_id))
    });
    scored
}
