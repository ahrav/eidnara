//! Tests verify independent claim and promoted-memory inventories, distinct dual-class objects, non-resurrecting correction and retirement tombstones, replay after lost or skipped acknowledgements, and memory-domain-name-independent identities.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use daemon::claim_sources::{
    CLAIM_CONSUMER, ClaimBlocked, ClaimExclusion, ClaimMaterializer, ClaimProgress,
    ClaimSliceBounds, ClaimSubject, EpisodeFault, Expiring, MaterializationEnd,
    MaterializationReport, claim_units,
};
use daemon::harness_sources::{CANONICAL_ROLE, PublishError, Representation, SourcePublisher};
use daemon::search_catchup::{
    Blocked, CatchUpConsumer, EpisodeBounds, EpisodeEnd, EpisodeEvent, SearchCatchUp,
};
use daemon::search_projection::SearchProjection;
use kernel::applicability::EvalBudget;
use kernel::source_identity::{Occurrence, OccurrenceClass, encode_preserving_span};
use kernel::{
    AdmissionEvent, AdmissionRequest, AnchorSpec, AnchorValue, ArtifactDeletionIdentity,
    ArtifactDeletionKind, ArtifactDeletionRequest, ArtifactDestination, CausalClass,
    CausalEvidence, ClaimCausalityRequest, ClaimFactBounds, CommitIntent, CommitPageBounds,
    CommitReadError, DecisionPayload, DecisionRow, DecisionSpec, Dimension, DomainSpec,
    EligibilityCandidate, EligibilityVerdict, EventKind, ExportWindow, KernelError, KernelStore,
    ObservationPayload, ObservationSpec, ProjectScope, ProviderEgress, RemediationTarget,
    ScopeSpec, ScopeTermSpec, Sensitivity, SourceClass, SourceHold, SourceHoldAdmission,
    SourceHoldBinding, SourceHoldBounds, SourcePageBounds, SourceRow, Surface, TaintClass,
};
use retrieval::batch::{
    BatchBounds, MutationIdentity, VectorGeneration, batch_from_rows, read_checkpoint,
    register_generation, row_identities,
};
use retrieval::claims::{
    CandidateState, ClaimCandidate, ClaimCandidateBatch, ClaimCandidateBounds, ClaimCandidateError,
    SurfaceValidation, UseDenial, UseVerdict, classify_live_claims, judge_selected_for_surface,
    read_selected_claims, validate_for_surface,
};
use retrieval::exact::{
    Authority, CompletenessCertificate, Completion, Disqualification, EXTRACTION_VERSION,
    ExactQuery, RequestIntent, Resolution, ResolveBounds, ResolveRequest, resolve,
};
use retrieval::{PersistBounds, ProjectionError, ProjectionIdentity, install_identity};
use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};

const CONSUMER: &str = "search";
const POLICY: &str = "source-policy.v1";
const PROJECT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SCOPE: &str = "project:a";
const MEMORY: &str = "memory";
const OTHER: &str = "notes";
/// A domain whose name is the memory domain's id and whose id is not.
const NAMESAKE: &str = "memory-archive";
const DAY_MS: i64 = 24 * 60 * 60 * 1000;
const MODEL: &str = "tiny-test-model";
const FINGERPRINT: &str = "a2b4c6d8e0f01234a2b4c6d8e0f01234a2b4c6d8e0f01234a2b4c6d8e0f01234";
const GENERATION: &str = "gen-1";
const NOW: i64 = 1_000;
const CLASSES: (SourceClass, TaintClass) = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
const CONTRACT: &str = "Keep the public contract.";
/// The frozen positive-category taxonomy, copied here so a production edit moves the ledger, not the oracle.
const POSITIVE: [&str; 12] = [
    "PROJECT_RULES",
    "ARCHITECTURE",
    "CONSTRAINTS",
    "CONFIG_VALUES",
    "NAMING",
    "USER_DIRECTIVES",
    "USER_PREFERENCES",
    "CONFIG_DEFAULTS",
    "ARCHITECTURE_DECISIONS",
    "ENVIRONMENT",
    "WORKFLOW_RULES",
    "KNOWN_ISSUES",
];

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "daemon-claim-sources-test".to_string(),
        operation_key: key.to_string(),
        request_digest: format!("{:x}", Sha256::digest(key.as_bytes())),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn bounds() -> CommitPageBounds {
    CommitPageBounds {
        max_commits: NonZeroUsize::new(8).unwrap(),
        max_rows: NonZeroUsize::new(64).unwrap(),
        max_payload_bytes: NonZeroU64::new(1 << 20).unwrap(),
    }
}

fn batch_bounds() -> BatchBounds {
    BatchBounds {
        persist: PersistBounds {
            max_records: NonZeroUsize::new(64).unwrap(),
            max_payload_bytes: NonZeroUsize::new(1 << 16).unwrap(),
            max_tuple_bytes: NonZeroUsize::new(2048).unwrap(),
        },
        max_source_bytes: NonZeroUsize::new(1 << 16).unwrap(),
        max_local_mutations: NonZeroUsize::new(64).unwrap(),
        max_pending: NonZeroUsize::new(64).unwrap(),
    }
}

fn page_bounds() -> SourcePageBounds {
    SourcePageBounds {
        max_rows: NonZeroUsize::new(64).unwrap(),
        max_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
        max_decoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
        max_row_bytes: NonZeroU64::new(1 << 16).unwrap(),
    }
}

fn hold_admission() -> SourceHoldAdmission {
    SourceHoldAdmission {
        max_references: NonZeroUsize::new(64).unwrap(),
        max_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
    }
}

fn projection_identity(kernel_incarnation_id: &str) -> ProjectionIdentity {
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
        vector_dimension: 8,
        generation_epoch: 1,
    }
}

/// One occurrence as the independent ledger predicts it: class, identity field and object, revision, representation, exact text, and the domain and scope the row must be published under.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Expected {
    class: &'static str,
    field: &'static str,
    object_id: String,
    revision: i64,
    representation: &'static str,
    text: String,
    domain_id: String,
    scope_id: Option<String>,
}

impl Expected {
    fn occurrence_id(&self) -> String {
        encode_preserving_span(&Occurrence {
            class: self.class,
            identity: &[(self.field, &self.object_id)],
            revision: &self.revision.to_string(),
            representation: self.representation,
            span: None,
        })
        .unwrap()
        .occurrence_id
    }
}

/// One decision the ledger predicts from.
#[derive(Clone, Copy)]
struct Seed<'a> {
    object: &'a str,
    domain: &'a str,
    kind: &'a str,
    revision: i64,
    summary: &'a str,
    rationale: &'a str,
    scoped: bool,
}

impl Seed<'_> {
    const fn scoped(
        object: &'static str,
        domain: &'static str,
        kind: &'static str,
        revision: i64,
        summary: &'static str,
        rationale: &'static str,
    ) -> Seed<'static> {
        Seed {
            object,
            domain,
            kind,
            revision,
            summary,
            rationale,
            scoped: true,
        }
    }

    fn spec(&self) -> DecisionSpec {
        DecisionSpec {
            decision_id: format!("{}-decision-{}", self.object, self.revision),
            object_id: self.object.to_string(),
            domain_id: self.domain.to_string(),
            proposition_id: None,
            scope_id: self.scoped.then(|| SCOPE.to_string()),
            anchor_id: None,
            evidence_id: None,
            decision_kind: self.kind.to_string(),
            payload: DecisionPayload {
                summary: self.summary.to_string(),
                rationale: self.rationale.to_string(),
            },
            source_kind: "assistant".to_string(),
            source_id: format!("{}-lineage", self.object),
            source_revision: self.revision,
            sensitivity: Sensitivity::Normal,
        }
    }

    /// The ledger's mapping, written from the ticket's contract independently of the producer.
    fn ledger(&self) -> (Vec<Expected>, Vec<ClaimExclusion>) {
        let mut rows = Vec::new();
        let mut exclusions = Vec::new();
        if !self.scoped {
            return (rows, vec![ClaimExclusion::Unscoped]);
        }
        let promoted = if self.domain != MEMORY {
            exclusions.push(ClaimExclusion::OutsideMemoryDomain);
            false
        } else if !POSITIVE.contains(&self.kind) {
            exclusions.push(ClaimExclusion::NegativeCategory);
            false
        } else {
            true
        };
        let mut row = |class: &'static str,
                       field: &'static str,
                       representation: &'static str,
                       text: &str,
                       excluded: Representation| {
            if text.is_empty() {
                exclusions.push(ClaimExclusion::EmptyRepresentation(excluded));
            } else {
                rows.push(Expected {
                    class,
                    field,
                    object_id: self.object.to_string(),
                    revision: self.revision,
                    representation,
                    text: text.to_string(),
                    domain_id: self.domain.to_string(),
                    scope_id: Some(SCOPE.to_string()),
                });
            }
        };
        row(
            "canonical_claims",
            "object_id",
            "decision_summary",
            self.summary,
            Representation::DecisionSummary,
        );
        row(
            "canonical_claims",
            "object_id",
            "rationale",
            self.rationale,
            Representation::Rationale,
        );
        if promoted {
            row(
                "promoted_memory",
                "decision_object_id",
                "summary",
                self.summary,
                Representation::Summary,
            );
        }
        (rows, exclusions)
    }
}

fn admission(object_id: &str) -> AdmissionRequest {
    AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object_id.to_string()),
        source_class: Some(CLASSES.0),
        taint_class: Some(CLASSES.1),
        event: AdmissionEvent {
            kind: EventKind::Other,
            trigger_object_id: None,
            approval_object_id: None,
            evidence_id: None,
            reason: "fixture".to_string(),
        },
    }
}

/// A kernel and the projections built beside it.
struct Corpus {
    kernel: Arc<KernelStore>,
    root: PathBuf,
}

impl Corpus {
    fn open(root: &Path) -> Self {
        Self {
            kernel: Arc::new(KernelStore::open(root.join("kernel")).unwrap()),
            root: root.to_path_buf(),
        }
    }

    fn kernel_db(&self) -> Connection {
        Connection::open_with_flags(
            self.root.join("kernel/kernel.sqlite"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap()
    }

    fn kernel_incarnation_id(&self) -> String {
        self.kernel_db()
            .query_row(
                "SELECT database_incarnation_id FROM kernel_format_marker WHERE singleton=1",
                [],
                |row| row.get(0),
            )
            .unwrap()
    }

    /// Three domains (the memory domain, another, and one merely named after it), one project scope, the search consumer, and the claim consumer.
    fn seed(&self) {
        self.seed_kernel();
        ClaimMaterializer::register(&self.kernel, NOW).unwrap();
    }

    /// Omits the claim consumer registration so callers can create decisions before it.
    fn seed_kernel(&self) {
        self.kernel
            .commit(intent("seed"), |envelope| {
                for (domain, name) in [
                    (MEMORY, format!("The {MEMORY} domain")),
                    (OTHER, format!("The {OTHER} domain")),
                    (NAMESAKE, MEMORY.to_string()),
                ] {
                    envelope.insert_domain(DomainSpec {
                        domain_id: domain.to_string(),
                        object_id: format!("{domain}-object"),
                        name,
                        source_kind: "fixture".to_string(),
                        source_id: domain.to_string(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                    })?;
                }
                envelope.insert_scope(ScopeSpec {
                    scope_id: SCOPE.to_string(),
                    object_id: SCOPE.to_string(),
                    source_id: SCOPE.to_string(),
                    domain_id: MEMORY.to_string(),
                    source_kind: "kernel_route".to_string(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                    terms: vec![ScopeTermSpec {
                        dimension: Dimension::Project.as_str().to_string(),
                        operator: "exact".to_string(),
                        exact_value: Some(PROJECT.to_string()),
                        ..ScopeTermSpec::default()
                    }],
                })?;
                envelope.register_outbox_consumer(CONSUMER, 1)?;
                Ok(String::new())
            })
            .unwrap();
    }

    /// Inserts one admitted decision.
    fn decide(&self, seed: Seed<'_>) {
        let spec = seed.spec();
        self.kernel
            .commit(
                intent(&format!("decide:{}:{}", seed.object, seed.revision)),
                |envelope| {
                    envelope.insert_decision(spec.clone())?;
                    envelope.record_admission(admission(seed.object))?;
                    Ok(String::new())
                },
            )
            .unwrap();
    }

    fn correct(&self, replaced: &str, seed: Seed<'_>) {
        let spec = DecisionSpec {
            source_id: format!("{replaced}-lineage"),
            ..seed.spec()
        };
        self.kernel
            .commit(
                intent(&format!("correct:{replaced}:{}", seed.object)),
                |envelope| {
                    let outcome = envelope.correct_decision(replaced, spec.clone())?;
                    envelope.record_admission(admission(&outcome.object_id))?;
                    Ok(String::new())
                },
            )
            .unwrap();
    }

    fn retire(&self, object_id: &str) {
        self.kernel
            .commit(intent(&format!("retire:{object_id}")), |envelope| {
                envelope.retire_decision(object_id)?;
                Ok(String::new())
            })
            .unwrap();
    }

    fn materializer(&self) -> ClaimMaterializer<'_> {
        ClaimMaterializer::new(&self.kernel, ProviderEgress::LocalOnly)
    }

    fn materialize(&self) -> MaterializationReport {
        let report = self.materializer().run_episode(bounds(), NOW).unwrap();
        assert!(
            matches!(report.end, MaterializationEnd::ReachedTarget),
            "{report:?}"
        );
        report
    }

    fn checkpoint(&self) -> Option<i64> {
        self.kernel
            .outbox_consumer_checkpoint(CLAIM_CONSUMER)
            .unwrap()
    }

    fn binding(&self) -> SourceHoldBinding {
        SourceHoldBinding {
            consumer_id: CONSUMER.to_string(),
            lease_epoch: self.kernel.lease_epoch(),
            source_policy_version: POLICY.to_string(),
        }
    }

    fn capture(&self) -> SourceHold {
        self.kernel
            .capture_source_hold(
                &self.binding(),
                SourceHoldBounds {
                    max_descriptor_rows: NonZeroUsize::new(256).unwrap(),
                    admission: hold_admission(),
                    expiry_ms: NonZeroU64::new((20 * DAY_MS) as u64).unwrap(),
                },
            )
            .unwrap()
    }

    /// Every page of `window` under `hold`.
    fn export_window(&self, hold: &SourceHold, window: ExportWindow) -> Vec<SourceRow> {
        let binding = self.binding();
        let mut rows = Vec::new();
        let mut cursor = None;
        loop {
            let page = self
                .kernel
                .export_source_page(
                    &binding,
                    &hold.hold_id,
                    hold.captured_at,
                    window,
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

    /// Every descriptor live at a fresh S, with its text.
    fn export(&self) -> Vec<SourceRow> {
        let hold = self.capture();
        let rows = self.export_window(&hold, ExportWindow::Snapshot);
        self.kernel
            .release_source_hold(&self.binding(), &hold.hold_id, hold.captured_at)
            .unwrap();
        rows
    }

    /// The live inventory the kernel exports, as ledger rows; the scope is read from the descriptor object's registry state.
    fn inventory(&self) -> BTreeSet<Expected> {
        exported_ledger(self, &self.export())
    }

    /// The admission classes recorded for every live descriptor, one row per admission.
    fn descriptor_admissions(&self) -> Vec<(String, (String, String))> {
        self.kernel_db()
            .prepare(
                "SELECT a.subject_object_id,a.source_class,a.taint_class
                 FROM admission_decisions a
                 JOIN observations o ON o.object_id=a.subject_object_id
                 WHERE o.observation_kind=?1",
            )
            .unwrap()
            .query_map([kernel::SOURCE_DESCRIPTOR_KIND], |row| {
                Ok((row.get(0)?, (row.get(1)?, row.get(2)?)))
            })
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    /// Opens a projection bound to `hold` and applies the snapshot batch, queueing one pending job per dense-eligible occurrence.
    fn bootstrap(&self, data_home: &Path, hold: &SourceHold) -> (SearchProjection, Vec<SourceRow>) {
        let rows = self.export_window(hold, ExportWindow::Snapshot);
        let projection = SearchProjection::open(data_home).unwrap();
        let kernel_incarnation_id = self.kernel_incarnation_id();
        projection
            .write(|conn| {
                install_identity(conn, &projection_identity(&kernel_incarnation_id), 1)?;
                register_generation(
                    conn,
                    &VectorGeneration {
                        generation_id: GENERATION.to_string(),
                        embedding_model: MODEL.to_string(),
                        tokenizer_fingerprint: FINGERPRINT.to_string(),
                        vector_dimension: 8,
                        generation_epoch: 1,
                    },
                    1,
                )?;
                Ok(())
            })
            .unwrap();
        self.apply(&projection, hold, &rows, hold.snapshot);
        (projection, rows)
    }

    /// Applies `rows` as the batch through `through` under `hold`.
    fn apply(
        &self,
        projection: &SearchProjection,
        hold: &SourceHold,
        rows: &[SourceRow],
        through: i64,
    ) {
        let identities = row_identities(rows);
        let batch = batch_from_rows(
            rows,
            &identities,
            MutationIdentity {
                kernel_incarnation_id: self.kernel_incarnation_id(),
                hold_id: hold.hold_id.clone(),
                snapshot_commit_seq: hold.snapshot,
                through_commit_seq: through,
            },
            Some(GENERATION),
        )
        .unwrap();
        projection.apply_batch(&batch, batch_bounds(), 2).unwrap();
    }
}

/// Projection rows through an independent connection: (class, occurrence_id, payload_id, tombstoned, pending jobs).
fn projection_rows(data_home: &Path) -> BTreeSet<(String, String, String, bool, i64)> {
    Connection::open_with_flags(
        data_home.join("search").join("search.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
    .prepare(
        "SELECT o.class,o.occurrence_id,o.payload_id,t.occurrence_id IS NOT NULL,
                (SELECT COUNT(*) FROM embedding_jobs j
                 WHERE j.occurrence_id=o.occurrence_id AND j.state='pending')
         FROM occurrences o
         LEFT JOIN occurrence_tombstones t ON t.occurrence_id=o.occurrence_id",
    )
    .unwrap()
    .query_map([], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        ))
    })
    .unwrap()
    .collect::<rusqlite::Result<_>>()
    .unwrap()
}

fn live_rows(data_home: &Path) -> BTreeSet<(String, String, String, bool, i64)> {
    projection_rows(data_home)
        .into_iter()
        .filter(|row| !row.3)
        .collect()
}

fn occurrence_ids(units: &[daemon::harness_sources::SourceUnit]) -> BTreeSet<String> {
    units
        .iter()
        .map(|unit| {
            let identity: Vec<(&str, &str)> = unit
                .identity
                .iter()
                .map(|(name, value)| (*name, value.as_str()))
                .collect();
            encode_preserving_span(&Occurrence {
                class: unit.class.code(),
                identity: &identity,
                revision: &unit.revision,
                representation: unit.representation.as_str(),
                span: None,
            })
            .unwrap()
            .occurrence_id
        })
        .collect()
}

/// AC1, AC2, AC6: the independent ledger predicts every occurrence, exclusion, domain, and scope; a dual-class object keeps two occurrences over one payload; a negative category, another domain, a domain merely named "memory", an observation, an unscoped decision, an empty summary, and a legacy-kind decision create no promoted row; every descriptor carries its decision's admission classes; dense work is queued for every live occurrence; a second episode is a no-op.
#[test]
fn ledger_predicts_inventory_exclusions_and_dense_work() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let seeds = [
        Seed::scoped(
            "rule",
            MEMORY,
            "PROJECT_RULES",
            3,
            CONTRACT,
            "It is relied on.",
        ),
        Seed::scoped(
            "anti",
            MEMORY,
            "REJECTED_APPROACH",
            1,
            "Do not shelve the design.",
            "It failed once.",
        ),
        Seed::scoped(
            "note",
            OTHER,
            "PROJECT_RULES",
            2,
            CONTRACT,
            "Same words, other domain.",
        ),
        Seed::scoped(
            "namesake",
            NAMESAKE,
            "PROJECT_RULES",
            1,
            "Named like memory.",
            "The id decides.",
        ),
        Seed::scoped("bare", MEMORY, "NAMING", 5, "Name things by domain.", ""),
        Seed::scoped(
            "blank",
            MEMORY,
            "CONSTRAINTS",
            1,
            "",
            "A rationale without a summary.",
        ),
        Seed::scoped(
            "legacy",
            MEMORY,
            "memory",
            1,
            "A legacy-kind decision.",
            "Not a positive category.",
        ),
        Seed {
            scoped: false,
            ..Seed::scoped(
                "floating",
                MEMORY,
                "PROJECT_RULES",
                1,
                "No project.",
                "Serves nobody.",
            )
        },
    ];
    let mut expected_rows = BTreeSet::new();
    let mut expected_exclusions = Vec::new();
    for seed in seeds {
        corpus.decide(seed);
        let (rows, exclusions) = seed.ledger();
        expected_rows.extend(rows);
        expected_exclusions.extend(
            exclusions
                .into_iter()
                .map(|exclusion| (seed.object.to_string(), exclusion)),
        );
    }
    assert!(expected_exclusions.contains(&("floating".to_string(), ClaimExclusion::Unscoped)));
    assert!(expected_exclusions.contains(&(
        "blank".to_string(),
        ClaimExclusion::EmptyRepresentation(Representation::Summary)
    )));
    corpus
        .kernel
        .commit(intent("observe"), |envelope| {
            envelope.insert_observation(ObservationSpec {
                observation_id: "obs".to_string(),
                object_id: "obs-object".to_string(),
                domain_id: MEMORY.to_string(),
                proposition_id: None,
                scope_id: Some(SCOPE.to_string()),
                anchor_id: None,
                evidence_id: None,
                observation_kind: "note".to_string(),
                payload: ObservationPayload {
                    summary: CONTRACT.to_string(),
                    classification: "note".to_string(),
                    detail: None,
                },
                observed_at: 1,
                dependencies: Vec::new(),
                source_kind: "assistant".to_string(),
                source_id: "obs-lineage".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();

    let report = corpus.materialize();
    assert_eq!(report.published, expected_rows.len(), "{report:?}");
    assert_eq!(report.replayed, 0);
    assert_eq!(report.exclusions, expected_exclusions);
    assert_eq!(report.acknowledged_through, report.target);
    let inventory = corpus.inventory();
    assert_eq!(inventory, expected_rows);
    assert_eq!(
        inventory
            .iter()
            .map(|row| row.class)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(["canonical_claims", "promoted_memory"]),
        "the ledger names both classes, so an empty or one-class inventory fails"
    );
    assert!(
        inventory
            .iter()
            .filter(|row| row.class == "promoted_memory")
            .all(|row| row.domain_id == MEMORY)
    );
    let admissions = corpus.descriptor_admissions();
    assert_eq!(admissions.len(), expected_rows.len());
    assert!(
        admissions.iter().all(|(_, classes)| *classes
            == (
                CLASSES.0.as_str().to_string(),
                CLASSES.1.as_str().to_string()
            )),
        "every descriptor carries its decision's own admission classes: {admissions:?}"
    );

    let hold = corpus.capture();
    let _projection = corpus.bootstrap(dir.path(), &hold);
    let rows = live_rows(dir.path());
    let by_id: BTreeMap<&str, &(String, String, String, bool, i64)> =
        rows.iter().map(|row| (row.1.as_str(), row)).collect();
    assert_eq!(rows.len(), expected_rows.len());
    for expected in &expected_rows {
        let row = by_id
            .get(expected.occurrence_id().as_str())
            .unwrap_or_else(|| panic!("missing {expected:?}"));
        assert_eq!(row.0, expected.class);
        assert_eq!(row.4, 1, "exactly one pending job for {expected:?}");
    }
    let contract_rows: Vec<&Expected> = expected_rows
        .iter()
        .filter(|row| row.text == CONTRACT)
        .collect();
    assert_eq!(
        contract_rows.len(),
        3,
        "claim summary, promoted summary, and the other domain's claim are three occurrences"
    );
    let payloads: BTreeSet<&str> = contract_rows
        .iter()
        .map(|row| by_id[row.occurrence_id().as_str()].2.as_str())
        .collect();
    assert_eq!(payloads.len(), 1, "equal bytes share one payload row");

    let again = corpus.materialize();
    assert_eq!((again.published, again.retired), (0, 0), "{again:?}");
    assert_eq!(corpus.inventory(), expected_rows);
}

/// AC3, AC5: correction retires the predecessor's descriptors before publishing the successor's; retirement retires them; a live projection catching up over the window tombstones the old occurrences and queues exactly one job for the same-text successor, and re-applying the window adds nothing; a stale publication replays its receipt and revives no row.
#[test]
fn correction_retirement_and_replay_cannot_resurrect_stale_rows() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let rule = Seed::scoped("rule", MEMORY, "PROJECT_RULES", 1, CONTRACT, "Relied on.");
    let anti = Seed::scoped(
        "anti",
        MEMORY,
        "PROJECT_RULES",
        1,
        "Shelve the old design.",
        "",
    );
    corpus.decide(rule);
    corpus.decide(anti);
    let first = corpus.materialize();
    assert_eq!(first.published, 5, "{first:?}");
    let before = corpus.inventory();
    let (old_rule, _) = rule.ledger();
    let (old_anti, _) = anti.ledger();
    assert!(
        old_rule
            .iter()
            .chain(&old_anti)
            .all(|row| before.contains(row))
    );
    let hold = corpus.capture();
    let (projection, _) = corpus.bootstrap(dir.path(), &hold);
    assert_eq!(live_rows(dir.path()).len(), 5);

    let successor = Seed::scoped(
        "rule-v2",
        MEMORY,
        "PROJECT_RULES",
        2,
        CONTRACT,
        "Relied on.",
    );
    corpus.correct("rule", successor);
    corpus.retire("anti");
    let second = corpus.materialize();
    let (new_rule, _) = successor.ledger();
    assert_eq!(second.published, new_rule.len(), "{second:?}");
    assert_eq!(
        second.retired,
        old_rule.len() + old_anti.len(),
        "{second:?}"
    );
    let after = corpus.inventory();
    assert_eq!(after, new_rule.iter().cloned().collect());
    // Both revisions are live at a snapshot S exactly when `published_at <= S < retired_at`, so retirement commits no later than the successor's publication.
    let db = corpus.kernel_db();
    let commit_of = |object_id: &str, column: &str| -> i64 {
        db.query_row(
            &format!("SELECT {column} FROM object_registry WHERE object_id=?1"),
            [object_id],
            |row| row.get(0),
        )
        .unwrap()
    };
    let descriptor_object = |expected: &Expected| -> String {
        let encoded = encode_preserving_span(&Occurrence {
            class: expected.class,
            identity: &[(expected.field, &expected.object_id)],
            revision: &expected.revision.to_string(),
            representation: expected.representation,
            span: None,
        })
        .unwrap();
        kernel::descriptor_object_id(&encoded.lineage_id, &expected.revision.to_string())
    };
    let retired_at = old_rule
        .iter()
        .map(|row| commit_of(&descriptor_object(row), "invalidated_commit_seq"))
        .max()
        .unwrap();
    let published_at = new_rule
        .iter()
        .map(|row| commit_of(&descriptor_object(row), "created_commit_seq"))
        .min()
        .unwrap();
    assert!(retired_at <= published_at, "{retired_at} vs {published_at}");

    let replay = corpus.materialize();
    assert_eq!((replay.published, replay.retired), (0, 0), "{replay:?}");
    assert_eq!(corpus.inventory(), after);

    // Publishing the retired revision again answers from its receipt: the kernel writes nothing.
    let old = corpus
        .kernel
        .object_states(&["rule".to_string()])
        .unwrap()
        .1
        .remove(0)
        .unwrap();
    let invalidated = old.object.invalidated_commit_seq.unwrap();
    let old_decision = corpus
        .kernel
        .decisions_for_objects_as_of(&["rule".to_string()], invalidated - 1)
        .unwrap()
        .remove(0);
    let units = claim_units(
        &ClaimSubject::from_object(&old.object).unwrap(),
        &old_decision,
    )
    .unwrap();
    let publisher = SourcePublisher {
        kernel: &corpus.kernel,
        domain_id: MEMORY,
        scope_id: Some(SCOPE),
        egress: ProviderEgress::LocalOnly,
        sensitivity: Sensitivity::Normal,
    };
    let tip = corpus.kernel.tip().unwrap();
    for unit in &units.units {
        assert!(publisher.publish(unit, NOW).unwrap().replayed, "{unit:?}");
    }
    assert_eq!(corpus.kernel.tip().unwrap(), tip);
    assert_eq!(corpus.inventory(), after);

    // The live projection catches up over the window: old occurrences are tombstoned, the same-text successor is a new identity with one pending job, and the window applied twice adds nothing.
    let through = corpus.kernel.tip().unwrap();
    corpus
        .kernel
        .extend_source_hold(&corpus.binding(), &hold.hold_id, through, hold_admission())
        .unwrap();
    let delta = corpus.export_window(&hold, ExportWindow::CatchUp { through });
    corpus.apply(&projection, &hold, &delta, through);
    let rows = projection_rows(dir.path());
    let live: BTreeSet<String> = rows
        .iter()
        .filter(|row| !row.3)
        .map(|row| row.1.clone())
        .collect();
    assert_eq!(live, new_rule.iter().map(Expected::occurrence_id).collect());
    for stale in old_rule.iter().chain(&old_anti) {
        let row = rows
            .iter()
            .find(|row| row.1 == stale.occurrence_id())
            .unwrap();
        assert!(row.3, "the stale occurrence is tombstoned: {stale:?}");
        assert_eq!(
            row.4, 0,
            "no pending job survives on a tombstoned occurrence"
        );
    }
    for fresh in &new_rule {
        let row = rows
            .iter()
            .find(|row| row.1 == fresh.occurrence_id())
            .unwrap();
        assert_eq!(
            row.4, 1,
            "exactly one pending job for the successor {fresh:?}"
        );
    }
    corpus.apply(&projection, &hold, &delta, through);
    assert_eq!(
        projection_rows(dir.path()),
        rows,
        "an identical window replays without new work"
    );
}

/// AC3: a page whose acknowledgement reply is lost is reconciled from the durable checkpoint, and a page published but never acknowledged is re-driven on the next episode entirely from receipts; neither path writes a second descriptor or moves the inventory.
#[test]
fn lost_and_skipped_acknowledgements_replay_from_receipts() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    corpus.decide(Seed::scoped(
        "rule",
        MEMORY,
        "PROJECT_RULES",
        1,
        CONTRACT,
        "Relied on.",
    ));
    let lost = corpus
        .materializer()
        .run_episode_with_fault_for_test(bounds(), NOW, EpisodeFault::LoseAcknowledgementReply)
        .unwrap();
    assert!(
        matches!(lost.end, MaterializationEnd::ReachedTarget),
        "{lost:?}"
    );
    assert_eq!(lost.published, 3);
    assert_eq!(corpus.checkpoint(), Some(lost.target));
    let inventory = corpus.inventory();
    assert_eq!(inventory.len(), 3);

    corpus.decide(Seed::scoped(
        "other",
        MEMORY,
        "NAMING",
        1,
        "Name things.",
        "Because.",
    ));
    let skipped = corpus
        .materializer()
        .run_episode_with_fault_for_test(bounds(), NOW, EpisodeFault::SkipAcknowledgement)
        .unwrap();
    assert!(
        matches!(skipped.end, MaterializationEnd::ReachedTarget),
        "{skipped:?}"
    );
    assert_eq!(skipped.published, 3);
    assert_eq!(
        corpus.checkpoint(),
        Some(lost.target),
        "the checkpoint did not move"
    );
    let tip = corpus.kernel.tip().unwrap();
    let inventory = corpus.inventory();
    assert_eq!(inventory.len(), 6);

    let redriven = corpus.materialize();
    assert_eq!(redriven.published, 0, "{redriven:?}");
    assert_eq!(
        redriven.replayed, 3,
        "every descriptor of the unacknowledged page answers from its receipt"
    );
    assert_eq!(corpus.checkpoint(), Some(redriven.target));
    assert_eq!(
        corpus.kernel.tip().unwrap(),
        tip,
        "a replayed page commits nothing"
    );
    assert_eq!(corpus.inventory(), inventory);
    assert_eq!(
        corpus.descriptor_admissions().len(),
        6,
        "no descriptor is admitted twice"
    );
}

/// A fold into a live survivor that the same commit then retires publishes nothing for the survivor and retires every descriptor; the episode reaches its target instead of blocking on the survivor's invalidated row.
#[test]
fn fold_then_retire_in_one_commit_retires_and_reaches_target() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let a = Seed::scoped("a", MEMORY, "PROJECT_RULES", 1, CONTRACT, "First.");
    let b = Seed::scoped("b", MEMORY, "PROJECT_RULES", 2, CONTRACT, "Second.");
    corpus.decide(a);
    // `b` shares `a`'s source lineage at a later revision, so `a` can fold into it.
    let b_spec = DecisionSpec {
        source_id: "a-lineage".to_string(),
        ..b.spec()
    };
    corpus
        .kernel
        .commit(intent("decide:b"), |envelope| {
            envelope.insert_decision(b_spec.clone())?;
            envelope.record_admission(admission("b"))?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(corpus.materialize().published, 6);

    corpus
        .kernel
        .commit(intent("fold-and-retire"), |envelope| {
            envelope.correct_decision("a", b_spec.clone())?;
            envelope.retire_decision("b")?;
            Ok(String::new())
        })
        .unwrap();
    let report = corpus.materialize();
    assert_eq!((report.published, report.retired), (0, 6), "{report:?}");
    assert_eq!(corpus.checkpoint(), Some(report.target));
    assert!(corpus.inventory().is_empty());
}

/// A merge that supersedes several predecessors with one successor in a single commit retires every predecessor before the successor is published, so no commit holds a predecessor beside its successor.
#[test]
fn merge_retires_every_predecessor_before_publishing_the_successor() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let a = Seed::scoped("a", MEMORY, "PROJECT_RULES", 1, CONTRACT, "First.");
    let b = Seed::scoped("b", MEMORY, "PROJECT_RULES", 1, "Keep it.", "Second.");
    corpus.decide(a);
    // Both predecessors sit on one source lineage, as a merge requires.
    corpus
        .kernel
        .commit(intent("decide:b"), |envelope| {
            envelope.insert_decision(DecisionSpec {
                source_id: "a-lineage".to_string(),
                ..b.spec()
            })?;
            envelope.record_admission(admission("b"))?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(corpus.materialize().published, 6);
    let successor = Seed::scoped("c", MEMORY, "PROJECT_RULES", 2, CONTRACT, "Merged.");
    let c_spec = DecisionSpec {
        source_id: "a-lineage".to_string(),
        ..successor.spec()
    };
    corpus
        .kernel
        .commit(intent("merge"), |envelope| {
            let c = envelope.correct_decision("a", c_spec.clone())?;
            envelope.correct_decision("b", c_spec.clone())?;
            envelope.record_admission(admission(&c.object_id))?;
            Ok(String::new())
        })
        .unwrap();
    let report = corpus.materialize();
    assert_eq!((report.published, report.retired), (3, 6), "{report:?}");
    let (new_rows, _) = successor.ledger();
    assert_eq!(corpus.inventory(), new_rows.iter().cloned().collect());

    // Every predecessor descriptor is invalidated at a commit before the first successor descriptor is created.
    let db = corpus.kernel_db();
    let commit_of = |expected: &Expected, column: &str| -> i64 {
        let encoded = encode_preserving_span(&Occurrence {
            class: expected.class,
            identity: &[(expected.field, &expected.object_id)],
            revision: &expected.revision.to_string(),
            representation: expected.representation,
            span: None,
        })
        .unwrap();
        let object_id =
            kernel::descriptor_object_id(&encoded.lineage_id, &expected.revision.to_string());
        db.query_row(
            &format!("SELECT {column} FROM object_registry WHERE object_id=?1"),
            [object_id],
            |row| row.get(0),
        )
        .unwrap()
    };
    let last_retired = a
        .ledger()
        .0
        .iter()
        .chain(&b.ledger().0)
        .map(|row| commit_of(row, "invalidated_commit_seq"))
        .max()
        .unwrap();
    let first_published = new_rows
        .iter()
        .map(|row| commit_of(row, "created_commit_seq"))
        .min()
        .unwrap();
    assert!(
        last_retired < first_published,
        "predecessors retired at {last_retired}, successor published at {first_published}"
    );
}

/// AC3: an acknowledgement whose outcome is unknown and whose durable checkpoint still sits below the page blocks the episode; the published page stays, and the next episode re-drives it from receipts and acknowledges.
#[test]
fn unresolved_acknowledgement_blocks_and_the_next_episode_recovers() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    corpus.decide(Seed::scoped(
        "rule",
        MEMORY,
        "PROJECT_RULES",
        1,
        CONTRACT,
        "Relied on.",
    ));
    let before = corpus.checkpoint();
    let failed = corpus
        .materializer()
        .run_episode_with_fault_for_test(bounds(), NOW, EpisodeFault::FailAcknowledgement)
        .unwrap();
    assert!(
        matches!(
            failed.end,
            MaterializationEnd::Blocked(ClaimBlocked::AcknowledgementUnresolved { through, checkpoint })
                if through == failed.target && checkpoint == before
        ),
        "{failed:?}"
    );
    assert_eq!(failed.published, 3);
    assert_eq!(corpus.checkpoint(), before, "the checkpoint did not move");
    let inventory = corpus.inventory();
    assert_eq!(inventory.len(), 3);

    let tip = corpus.kernel.tip().unwrap();
    let recovered = corpus.materialize();
    assert_eq!(
        (recovered.published, recovered.replayed),
        (0, 3),
        "{recovered:?}"
    );
    assert_eq!(corpus.checkpoint(), Some(recovered.target));
    assert_eq!(
        corpus.kernel.tip().unwrap(),
        tip,
        "a replayed page commits nothing"
    );
    assert_eq!(corpus.inventory(), inventory);
}

/// AC2: a decision with no admission decision authorizes nothing: its descriptors are refused before any byte is retained and the checkpoint does not pass it.
#[test]
fn unadmitted_decision_publishes_nothing_and_blocks_the_episode() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let orphan = Seed::scoped("orphan", MEMORY, "PROJECT_RULES", 1, "Unadmitted.", "").spec();
    corpus
        .kernel
        .commit(intent("orphan"), |envelope| {
            envelope.insert_decision(orphan.clone())?;
            Ok(String::new())
        })
        .unwrap();
    let checkpoint = corpus.checkpoint();
    let report = corpus.materializer().run_episode(bounds(), NOW).unwrap();
    assert!(
        matches!(
            report.end,
            MaterializationEnd::Blocked(ClaimBlocked::Publish {
                ref object_id,
                error: PublishError::UnadmittedSource { evidence: None },
            }) if object_id == "orphan"
        ),
        "{report:?}"
    );
    assert_eq!(report.published, 0);
    assert!(corpus.inventory().is_empty());
    assert_eq!(corpus.checkpoint(), checkpoint);
    let evidence: i64 = corpus
        .kernel_db()
        .query_row(
            "SELECT COUNT(*) FROM object_registry WHERE object_kind='evidence'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        evidence, 0,
        "nothing was retained for the unadmitted decision"
    );
}

/// The legacy entry point does not perform controlled acquisitions.
#[test]
fn legacy_episode_reads_pages_without_a_budget() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    corpus.decide(Seed::scoped(
        "rule",
        MEMORY,
        "PROJECT_RULES",
        1,
        CONTRACT,
        "Relied on.",
    ));
    let before = corpus.kernel.controlled_acquisitions_for_test();
    let report = corpus.materialize();
    assert!(report.commits_consumed > 0, "{report:?}");
    assert_eq!(corpus.kernel.controlled_acquisitions_for_test(), before);
}

/// An episode against a kernel that never registered the consumer reports the unknown consumer and walks nothing.
#[test]
fn unregistered_consumer_blocks_the_episode() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    corpus.decide(Seed::scoped(
        "rule",
        MEMORY,
        "PROJECT_RULES",
        1,
        CONTRACT,
        "",
    ));
    let tip = corpus.kernel.tip().unwrap();
    let report = corpus.materializer().run_episode(bounds(), NOW).unwrap();
    assert!(
        matches!(
            report.end,
            MaterializationEnd::Blocked(ClaimBlocked::UnknownConsumer)
        ),
        "{report:?}"
    );
    assert_eq!((report.commits_consumed, report.published), (0, 0));
    assert_eq!(corpus.kernel.tip().unwrap(), tip, "nothing committed");
    assert_eq!(corpus.checkpoint(), None, "no implicit registration");
}

/// AC5: a name-only remediation of the memory domain changes no identity, tuple, or payload, and a second episode publishes nothing; a mapping that folded the name into the identity would move.
#[test]
fn domain_name_is_not_an_input() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    corpus.decide(Seed::scoped(
        "rule",
        MEMORY,
        "PROJECT_RULES",
        1,
        CONTRACT,
        "Relied on.",
    ));
    corpus.materialize();
    let before = corpus.inventory();
    let export = |corpus: &Corpus| -> Vec<(String, Vec<u8>, String)> {
        corpus
            .export()
            .into_iter()
            .map(|row| {
                (
                    row.detail.occurrence_id,
                    row.detail.occurrence_tuple,
                    row.detail.payload_id,
                )
            })
            .collect()
    };
    let export_before = export(&corpus);
    corpus
        .kernel
        .commit(intent("remediate"), |envelope| {
            envelope.remediate_text(
                RemediationTarget::CanonicalDomainName {
                    object_id: format!("{MEMORY}-object"),
                },
                "operator",
                5,
            )?;
            Ok(String::new())
        })
        .unwrap();
    let report = corpus.materialize();
    assert_eq!((report.published, report.retired), (0, 0), "{report:?}");
    assert_eq!(corpus.inventory(), before);
    assert_eq!(export(&corpus), export_before);

    let object = corpus
        .kernel
        .object_states(&["rule".to_string()])
        .unwrap()
        .1
        .remove(0)
        .unwrap()
        .object;
    let decision = corpus
        .kernel
        .decisions_for_objects_as_of(&["rule".to_string()], corpus.kernel.tip().unwrap())
        .unwrap()
        .remove(0);
    let recomputed = claim_units(&ClaimSubject::from_object(&object).unwrap(), &decision).unwrap();
    assert!(
        recomputed
            .units
            .iter()
            .all(|unit| unit.role == CANONICAL_ROLE)
    );
    let recomputed_ids = occurrence_ids(&recomputed.units);
    assert_eq!(
        recomputed_ids,
        before.iter().map(Expected::occurrence_id).collect()
    );
    let with_name = encode_preserving_span(&Occurrence {
        class: "canonical_claims",
        identity: &[("object_id", &format!("rule:The {MEMORY} domain"))],
        revision: "1",
        representation: "decision_summary",
        span: None,
    })
    .unwrap()
    .occurrence_id;
    assert!(!recomputed_ids.contains(&with_name));
}

/// Revoking an approval retires its published descriptors.
#[test]
fn approval_revocation_retires_descriptors() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    corpus.decide(Seed::scoped(
        "approval",
        MEMORY,
        "adr_accepted",
        1,
        "Accept the ADR.",
        "It was reviewed.",
    ));
    let report = corpus.materialize();
    assert_eq!(report.published, 2, "{report:?}");
    corpus
        .kernel
        .commit(intent("revoke:approval"), |envelope| {
            envelope.revoke_approval("approval", "the ADR was withdrawn")?;
            Ok(String::new())
        })
        .unwrap();
    let report = corpus.materialize();
    assert_eq!((report.published, report.retired), (0, 2), "{report:?}");
    assert!(corpus.inventory().is_empty());
    assert_eq!(corpus.checkpoint(), Some(report.target));
}

/// An erase of a live decision's text retires its descriptors by its own change, with no retirement beside it.
#[test]
fn an_overwritten_text_retires_descriptors() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    corpus.decide(Seed::scoped(
        "note",
        MEMORY,
        "DECISION",
        1,
        "The text.",
        "Its reason.",
    ));
    assert_eq!(corpus.materialize().published, 2);
    let overwritten = corpus.kernel.commit(intent("overwrite:note"), |envelope| {
        let object_id = "note".to_string();
        let target = kernel::RemediationTarget::DecisionPayload { object_id };
        envelope.remediate_text(target, "operator", 1)?;
        Ok(String::new())
    });
    overwritten.unwrap();
    let report = corpus.materialize();
    assert_eq!((report.published, report.retired), (0, 2), "{report:?}");
    assert!(corpus.inventory().is_empty());
}

/// The kernel accepts a decision object id the source-identity encoding refuses. Such a decision is an exclusion on insert and a no-op on retire; the episode reaches its target both times.
#[test]
fn malformed_object_id_is_excluded_on_insert_and_ignored_on_retire() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let long = "x".repeat(600);
    let seeds = [
        Seed::scoped(
            "tab\tbed",
            MEMORY,
            "PROJECT_RULES",
            1,
            "Control character.",
            "In the id.",
        ),
        Seed {
            object: &long,
            domain: MEMORY,
            kind: "PROJECT_RULES",
            revision: 1,
            summary: "Over the length bound.",
            rationale: "",
            scoped: true,
        },
    ];
    // The id of 600 bytes is one an earlier build admitted, before the commit bounded a decision's object id at 512
    // bytes.
    kernel::earlier_build_ids::admit(|| {
        for seed in seeds {
            corpus.decide(seed);
        }
    });
    let report = corpus.materialize();
    assert_eq!(report.published, 0, "{report:?}");
    assert_eq!(
        report.exclusions,
        seeds
            .iter()
            .map(|seed| (seed.object.to_string(), ClaimExclusion::MalformedIdentity))
            .collect::<Vec<_>>()
    );
    assert!(corpus.inventory().is_empty());
    for seed in seeds {
        corpus.retire(seed.object);
    }
    let report = corpus.materialize();
    assert_eq!((report.published, report.retired), (0, 0), "{report:?}");
    assert_eq!(corpus.checkpoint(), Some(report.target));
}

/// Registration acknowledges through its own commit: decisions committed before it are not walked, a decision after it is, and a repeated registration replays without moving the checkpoint back or forward.
#[test]
fn registration_starts_after_its_own_commit() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    corpus.decide(Seed::scoped(
        "before",
        MEMORY,
        "PROJECT_RULES",
        1,
        "Committed before registration.",
        "",
    ));
    ClaimMaterializer::register(&corpus.kernel, NOW).unwrap();
    let registered_at = corpus.kernel.tip().unwrap();
    assert_eq!(corpus.checkpoint(), Some(registered_at));
    let report = corpus.materialize();
    assert_eq!(
        (report.published, report.commits_consumed),
        (0, 0),
        "{report:?}"
    );
    assert!(corpus.inventory().is_empty());

    corpus.decide(Seed::scoped(
        "after",
        MEMORY,
        "PROJECT_RULES",
        1,
        "Committed after registration.",
        "",
    ));
    let report = corpus.materialize();
    assert_eq!(report.published, 2, "{report:?}");
    let advanced = corpus.checkpoint();
    assert!(advanced > Some(registered_at));

    ClaimMaterializer::register(&corpus.kernel, NOW + 1).unwrap();
    assert_eq!(corpus.checkpoint(), advanced);
}

/// The materializer consumes anchor-only commits with zero publications and publishes the `Seed::ledger` units for a decision committed with its anchor.
#[test]
fn anchor_commits_pass_through_the_claim_materializer() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let anchor = |name: &str| AnchorSpec {
        anchor_id: format!("anchor-{name}"),
        object_id: format!("anchor-object-{name}"),
        domain_id: MEMORY.to_string(),
        source_kind: "assistant".to_string(),
        source_id: "memory_capture".to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
        value: AnchorValue::ReachableFrom {
            oid: "ab".repeat(20),
            captures: Vec::new(),
        },
    };
    corpus
        .kernel
        .commit(intent("anchor-only"), |envelope| {
            Ok(envelope.insert_anchor(anchor("lone"))?.result_json())
        })
        .unwrap();
    let seed = Seed::scoped(
        "anchored",
        MEMORY,
        "PROJECT_RULES",
        1,
        "Anchored at the checkout head.",
        "",
    );
    let spec = DecisionSpec {
        anchor_id: Some("anchor-paired".to_string()),
        ..seed.spec()
    };
    let anchored = corpus
        .kernel
        .commit(intent("anchored"), |envelope| {
            envelope.insert_anchor(anchor("paired"))?;
            envelope.insert_decision(spec.clone())?;
            envelope.record_admission(admission(seed.object))?;
            Ok(String::new())
        })
        .unwrap();
    let report = corpus.materialize();
    assert_eq!(
        (report.published, report.commits_consumed),
        (2, 2),
        "{report:?}"
    );
    assert_eq!(corpus.checkpoint(), Some(anchored.commit_seq));
    assert_eq!(
        corpus.inventory(),
        seed.ledger().0.into_iter().collect::<BTreeSet<_>>()
    );
    for surface in [Surface::ExplicitSearch, Surface::AutoInject] {
        let kinds: BTreeSet<String> = corpus
            .kernel
            .visible_as_of(surface, anchored.commit_seq)
            .unwrap()
            .rows
            .into_iter()
            .map(|row| row.object.object_kind)
            .collect();
        assert!(!kinds.contains("anchor"), "{surface:?}: {kinds:?}");
    }
    assert!(
        corpus
            .kernel
            .visible_as_of(Surface::ExplicitSearch, anchored.commit_seq)
            .unwrap()
            .rows
            .iter()
            .any(|row| row.object.object_id == seed.object)
    );
}

/// A statement record repeats the text of the memory it approves, so it publishes no unit and records one exclusion; the memory publishes its canonical summary, canonical rationale, and promoted summary.
#[test]
fn a_statement_record_publishes_no_units_and_its_memory_publishes_all_three() {
    let units = |object_id: &str, domain_id: &str, kind: &str| {
        let object = kernel::ObjectRow {
            object_id: object_id.to_string(),
            object_kind: "decision".to_string(),
            domain_id: domain_id.to_string(),
            source_kind: "user".to_string(),
            source_id: "memory_capture_statement:0123456789abcdef0123456789abcdef".to_string(),
            source_revision: 1,
            created_commit_seq: 1,
            invalidated_commit_seq: None,
            superseded_by: None,
            sensitivity: Sensitivity::Normal,
        };
        let decision = DecisionRow {
            decision_id: format!("{object_id}-decision"),
            object_id: object_id.to_string(),
            proposition_id: None,
            scope_id: Some(SCOPE.to_string()),
            anchor_id: None,
            evidence_id: None,
            decision_kind: kind.to_string(),
            payload: DecisionPayload {
                summary: "User stated: Use pnpm for installs.".to_string(),
                rationale: r#"{"source":"memory_capture"}"#.to_string(),
            },
            attribution: Default::default(),
            created_commit_seq: 1,
            sensitivity: Sensitivity::Normal,
        };
        claim_units(&ClaimSubject::from_object(&object).unwrap(), &decision).unwrap()
    };
    let statement = units("stm-1", "user-statements", "adr_accepted");
    assert!(statement.units.is_empty(), "{:?}", statement.units);
    assert_eq!(statement.exclusions, [ClaimExclusion::OutsideMemoryDomain]);
    let named_file = units("nfu-1", "named-files", "named_file_use");
    assert!(named_file.units.is_empty(), "{:?}", named_file.units);
    assert_eq!(named_file.exclusions, [ClaimExclusion::OutsideMemoryDomain]);
    let standing_mark = units("bom-1", "block-order", "standing_mark");
    assert!(standing_mark.units.is_empty(), "{:?}", standing_mark.units);
    assert_eq!(
        standing_mark.exclusions,
        [ClaimExclusion::OutsideMemoryDomain]
    );
    let reference = units("hrp-1", "host-references", "host_reference");
    assert!(reference.units.is_empty(), "{:?}", reference.units);
    assert_eq!(reference.exclusions, [ClaimExclusion::OutsideMemoryDomain]);
    let memory = units("mem-1", MEMORY, "PROJECT_RULES");
    assert_eq!(memory.units.len(), 3);
    assert!(memory.exclusions.is_empty());
    let other = units("note-1", "notes", "PROJECT_RULES");
    assert_eq!(
        other.units.len(),
        2,
        "a decision of another domain keeps its canonical units"
    );
}

/// A subject and decision naming different objects, or a non-decision registry row, are refused rather than mapped.
#[test]
fn mismatched_object_and_decision_are_refused() {
    let object = kernel::ObjectRow {
        object_id: "a".to_string(),
        object_kind: "decision".to_string(),
        domain_id: MEMORY.to_string(),
        source_kind: "assistant".to_string(),
        source_id: "a-lineage".to_string(),
        source_revision: 1,
        created_commit_seq: 1,
        invalidated_commit_seq: None,
        superseded_by: None,
        sensitivity: Sensitivity::Normal,
    };
    let decision = DecisionRow {
        decision_id: "b-decision".to_string(),
        object_id: "b".to_string(),
        proposition_id: None,
        scope_id: Some(SCOPE.to_string()),
        anchor_id: None,
        evidence_id: None,
        decision_kind: "PROJECT_RULES".to_string(),
        payload: DecisionPayload {
            summary: "x".to_string(),
            rationale: String::new(),
        },
        attribution: Default::default(),
        created_commit_seq: 1,
        sensitivity: Sensitivity::Normal,
    };
    let subject = ClaimSubject::from_object(&object).unwrap();
    assert_eq!(
        claim_units(&subject, &decision).unwrap_err(),
        KernelError::InvalidInput
    );
    let observation = kernel::ObjectRow {
        object_kind: "observation".to_string(),
        object_id: "b".to_string(),
        ..object
    };
    assert_eq!(
        ClaimSubject::from_object(&observation).unwrap_err(),
        KernelError::InvalidInput
    );
}

fn candidate_bounds() -> ClaimCandidateBounds {
    ClaimCandidateBounds {
        max_rows: NonZeroUsize::new(256).unwrap(),
        facts: ClaimFactBounds {
            max_claims: NonZeroUsize::new(64).unwrap(),
            max_causal_payload_bytes: NonZeroU64::new(1 << 16).unwrap(),
        },
    }
}

/// Every live claim row with its state, keyed by occurrence id.
fn classified(
    projection: &SearchProjection,
    kernel: &KernelStore,
) -> BTreeMap<String, CandidateState> {
    let batch = projection
        .read(|conn| {
            Ok(
                classify_live_claims(conn, kernel, &EvalBudget::unbounded(), candidate_bounds())
                    .unwrap_or_else(|error| panic!("{error}")),
            )
        })
        .unwrap();
    batch
        .candidates
        .into_iter()
        .map(|candidate| (candidate.row.occurrence_id, candidate.state))
        .collect()
}

/// The state the ticket text assigns to every representation of each seed.
fn expected_states(assignments: &[(Seed<'_>, CandidateState)]) -> BTreeMap<String, CandidateState> {
    assignments
        .iter()
        .flat_map(|(seed, state)| {
            seed.ledger()
                .0
                .into_iter()
                .map(move |row| (row.occurrence_id(), *state))
        })
        .collect()
}

/// A1, A3, U2: the projection stores candidates and never a state. A retire, a
/// correction, a quarantine, and a stale mark the projection has not caught up
/// with classify from canonical facts as Retracted, Superseded, Hidden, and
/// Stale while their rows are still live; catch-up tombstones the retired and
/// corrected rows and the successor is Current; a rebuild from a fresh snapshot
/// classifies identically to the incremental projection; and a causality record
/// changes no state.
#[test]
fn lagging_projection_classifies_claims_from_canonical_facts_and_rebuild_agrees() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let rule = Seed::scoped("rule", MEMORY, "PROJECT_RULES", 1, CONTRACT, "Relied on.");
    let anti = Seed::scoped("anti", MEMORY, "PROJECT_RULES", 1, "Shelve it.", "");
    let quiet = Seed::scoped("quiet", MEMORY, "PROJECT_RULES", 1, "Keep quiet.", "");
    let aging = Seed::scoped("aging", MEMORY, "PROJECT_RULES", 1, "Getting old.", "");
    for seed in [rule, anti, quiet, aging] {
        corpus.decide(seed);
    }
    corpus.materialize();
    let hold = corpus.capture();
    let (projection, _) = corpus.bootstrap(dir.path(), &hold);
    let live = live_rows(dir.path());
    assert_eq!(live.len(), 9);
    assert_eq!(
        classified(&projection, &corpus.kernel),
        expected_states(&[
            (rule, CandidateState::Current),
            (anti, CandidateState::Current),
            (quiet, CandidateState::Current),
            (aging, CandidateState::Current),
        ])
    );

    // The kernel moves on; the projection has not caught up.
    let successor = Seed::scoped(
        "rule-v2",
        MEMORY,
        "PROJECT_RULES",
        2,
        CONTRACT,
        "Relied on.",
    );
    corpus.correct("rule", successor);
    corpus.retire("anti");
    for (object, kind) in [
        ("quiet", EventKind::Quarantine),
        ("aging", EventKind::MarkStale),
    ] {
        corpus
            .kernel
            .commit(intent(&format!("{kind:?}:{object}")), |envelope| {
                let mut request = admission(object);
                request.event.kind = kind;
                envelope.record_admission(request)?;
                Ok(String::new())
            })
            .unwrap();
    }
    assert_eq!(live_rows(dir.path()), live, "the projection has not moved");
    assert_eq!(
        classified(&projection, &corpus.kernel),
        expected_states(&[
            (rule, CandidateState::Superseded),
            (anti, CandidateState::Retracted),
            (quiet, CandidateState::Hidden),
            (aging, CandidateState::Stale),
        ])
    );

    // Catch-up tombstones the corrected and retired rows. Quarantine and stale
    // marks are admission-only dispositions: the materializer leaves those rows
    // live and the classifier keeps hiding or staling them from canonical facts.
    corpus.materialize();
    let through = corpus.kernel.tip().unwrap();
    corpus
        .kernel
        .extend_source_hold(&corpus.binding(), &hold.hold_id, through, hold_admission())
        .unwrap();
    let delta = corpus.export_window(&hold, ExportWindow::CatchUp { through });
    corpus.apply(&projection, &hold, &delta, through);
    let caught_up = classified(&projection, &corpus.kernel);
    assert_eq!(
        caught_up,
        expected_states(&[
            (successor, CandidateState::Current),
            (quiet, CandidateState::Hidden),
            (aging, CandidateState::Stale),
        ])
    );

    let (evidence_id, digest) = {
        let handle = corpus
            .kernel
            .ingest_exact_artifact(kernel::ArtifactIngestRequest {
                intent: intent("acquisition"),
                payload: b"observed".to_vec(),
                evidence_id: "evidence-acquisition".to_string(),
                object_id: "evidence-object-acquisition".to_string(),
                object_kind: "evidence".to_string(),
                domain_id: MEMORY.to_string(),
                source_kind: "tool_output".to_string(),
                source_id: "native/acquisition".to_string(),
                source_revision: 1,
                media_type: "text/plain".to_string(),
                retention_class: "canonical".to_string(),
                retain_until: None,
                asserted_sensitivity: Sensitivity::Normal,
                provider_egress: ProviderEgress::RemoteAllowed,
                provenance: None,
            })
            .unwrap();
        (handle.evidence_id, handle.digest)
    };
    corpus
        .kernel
        .commit(intent("causality:rule-v2"), |envelope| {
            envelope
                .record_claim_causality(&ClaimCausalityRequest {
                    subject_object_id: "rule-v2",
                    subject_revision: 2,
                    evidence: CausalEvidence::DirectObservation {
                        acquisition_evidence_id: evidence_id.clone(),
                        artifact_digest: digest.clone(),
                    },
                    observed_at: NOW,
                })
                .unwrap();
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        classified(&projection, &corpus.kernel),
        caught_up,
        "a causality record changes no state"
    );
    let mut bounds = candidate_bounds();
    bounds.facts.max_claims = NonZeroUsize::new(3).unwrap();
    let batch = projection
        .read(|conn| {
            Ok(
                classify_live_claims(conn, &corpus.kernel, &EvalBudget::unbounded(), bounds)
                    .unwrap(),
            )
        })
        .unwrap();
    assert_eq!(batch.known_as_of, corpus.kernel.tip().unwrap());
    assert!(batch.candidates.len() > 3, "multiple rows share an object");
    assert_eq!(batch.claims.len(), 3, "one facts entry per distinct object");
    let mut first_seen = Vec::new();
    for candidate in &batch.candidates {
        let id = candidate.row.object_id.as_str();
        if !first_seen.contains(&id) {
            first_seen.push(id);
        }
    }
    assert!(
        !first_seen.is_sorted(),
        "fixture must distinguish first-seen order from lexical order"
    );
    assert_eq!(
        batch
            .claims
            .iter()
            .map(|claim| claim.object.object_id.as_str())
            .collect::<Vec<_>>(),
        first_seen
    );
    for candidate in &batch.candidates {
        let facts = batch
            .claim(candidate)
            .expect("every live row names a registered object");
        let (causality, disposition) = match candidate.row.object_id.as_str() {
            "rule-v2" => (
                CausalClass::DirectObservation {
                    acquisition_evidence_id: evidence_id.clone(),
                    artifact_digest: digest.clone(),
                },
                kernel::Disposition::Active,
            ),
            "quiet" => (
                CausalClass::Unknown(kernel::UnknownReason::NoRecord),
                kernel::Disposition::Quarantined,
            ),
            "aging" => (
                CausalClass::Unknown(kernel::UnknownReason::NoRecord),
                kernel::Disposition::Stale,
            ),
            other => panic!("unexpected object {other}"),
        };
        assert_eq!(facts.causality, causality, "{:?}", candidate.row);
        assert_eq!(
            facts.own_admission.as_ref().map(|row| row.disposition),
            Some(disposition),
            "{:?}",
            candidate.row
        );
    }

    // A second projection built from a fresh snapshot classifies identically.
    let rebuilt_dir = tempfile::tempdir().unwrap();
    let rebuilt_hold = corpus.capture();
    let (rebuilt, _) = corpus.bootstrap(rebuilt_dir.path(), &rebuilt_hold);
    assert_eq!(classified(&rebuilt, &corpus.kernel), caught_up);
    assert_eq!(
        live_rows(rebuilt_dir.path()).len(),
        live_rows(dir.path()).len()
    );

    // Exact resolution agrees across both projections once each is certified at the tip, and matches the occurrences the seeds alone predict.
    let through = corpus.kernel.tip().unwrap();
    corpus
        .kernel
        .extend_source_hold(&corpus.binding(), &hold.hold_id, through, hold_admission())
        .unwrap();
    let delta = corpus.export_window(&hold, ExportWindow::CatchUp { through });
    corpus.apply(&projection, &hold, &delta, through);
    let predicted = |seed: Seed<'_>| -> BTreeSet<String> {
        seed.ledger()
            .0
            .iter()
            .map(Expected::occurrence_id)
            .collect()
    };
    for (object, seed) in [("rule-v2", successor), ("quiet", quiet), ("aging", aging)] {
        let incremental = resolve_exact(&projection, &corpus, object);
        let fresh = resolve_exact(&rebuilt, &corpus, object);
        assert_eq!(
            exact_outcome(&incremental),
            exact_outcome(&fresh),
            "{object}"
        );
        assert_eq!(
            exact_outcome(&fresh),
            (Completion::Complete, None, true, predicted(seed)),
            "{object} is egress-eligible"
        );
    }
    // Corrected and retired objects keep tombstoned rows only on the incremental projection; neither projection proves or retains them.
    for object in ["rule", "anti"] {
        let (completion, disqualified, proven, retained) =
            exact_outcome(&resolve_exact(&projection, &corpus, object));
        assert_eq!(completion, Completion::Complete, "{object}");
        assert!(
            matches!(disqualified, Some(Disqualification::Tombstoned(_))),
            "{object}: {disqualified:?}"
        );
        assert!(!proven && retained.is_empty(), "{object}");
        let rebuilt_outcome = exact_outcome(&resolve_exact(&rebuilt, &corpus, object));
        assert_eq!(
            rebuilt_outcome,
            (Completion::NoMatch, None, false, BTreeSet::new()),
            "{object}"
        );
    }
    for target in [&projection, &rebuilt] {
        assert_eq!(
            exact_outcome(&resolve_exact(target, &corpus, "absent")),
            (Completion::NoMatch, None, false, BTreeSet::new())
        );
        // The quarantined and stale objects hold egress proofs, yet surface validation still denies them by claim state.
        let (_, explicit) = validate(target, &corpus, Surface::ExplicitSearch);
        let verdicts = verdicts_by_object(&explicit);
        assert_eq!(
            verdicts["quiet"],
            UseVerdict::Denied(UseDenial::State(CandidateState::Hidden))
        );
        assert_eq!(
            verdicts["aging"],
            UseVerdict::Denied(UseDenial::State(CandidateState::Stale))
        );
    }
}

/// Resolves the whole-request exact query for `object` on `projection`, certified at its own checkpoint, under the corpus project.
fn resolve_exact(projection: &SearchProjection, corpus: &Corpus, object: &str) -> Resolution {
    let budget = EvalBudget::unbounded();
    let project = ProjectScope::new(PROJECT).unwrap();
    let canonical_incarnation_id = corpus.kernel_incarnation_id();
    let kernel_incarnation = corpus
        .kernel
        .capture_commit_read_target_within_budget(&budget)
        .unwrap()
        .incarnation;
    projection
        .read(|conn| {
            let checkpoint = read_checkpoint(conn, &canonical_incarnation_id)?.unwrap();
            let certificate = CompletenessCertificate {
                canonical_incarnation_id: canonical_incarnation_id.clone(),
                kernel_incarnation,
                inventory_epoch: EXACT_EPOCH.to_string(),
                identity_contract_version: "search-projection-identity-v5".to_string(),
                extraction_version: EXTRACTION_VERSION,
                complete_through_commit_seq: checkpoint.checkpoint_commit_seq,
                projection: checkpoint,
            };
            let request = ResolveRequest {
                query: ExactQuery::CanonicalObject(object.as_bytes()),
                intent: RequestIntent::WholeRequest,
                certificate: &certificate,
                authority: Authority {
                    project: &project,
                    destination: ArtifactDestination::Local,
                    inventory_epoch: EXACT_EPOCH,
                },
                bounds: EXACT_BOUNDS,
            };
            Ok(resolve(conn, &corpus.kernel, &request, &budget).unwrap())
        })
        .unwrap()
}

/// The attempt's completion and first disqualification, whether it proved, and the occurrences it retained after kernel judgement.
fn exact_outcome(
    resolution: &Resolution,
) -> (Completion, Option<Disqualification>, bool, BTreeSet<String>) {
    (
        resolution.completion,
        resolution.disqualified,
        resolution.proof.is_some(),
        resolution
            .retained
            .iter()
            .map(|row| row.occurrence_id.clone())
            .collect(),
    )
}

const EXACT_EPOCH: &str = "inventory-epoch-1";

const EXACT_BOUNDS: ResolveBounds = ResolveBounds {
    page_rows: NonZeroUsize::new(2).unwrap(),
    max_pages: NonZeroUsize::new(16).unwrap(),
    max_rows: NonZeroUsize::new(32).unwrap(),
    max_retained: NonZeroUsize::new(8).unwrap(),
    max_retained_bytes: NonZeroUsize::new(64 * 1024).unwrap(),
};

fn validate_scoped(
    projection: &SearchProjection,
    corpus: &Corpus,
    project: &str,
    destination: ArtifactDestination,
    surface: Surface,
) -> (ClaimCandidateBatch, SurfaceValidation) {
    let batch = projection
        .read(|conn| {
            Ok(classify_live_claims(
                conn,
                &corpus.kernel,
                &EvalBudget::unbounded(),
                candidate_bounds(),
            )
            .unwrap())
        })
        .unwrap();
    let validation = validate_for_surface(
        &corpus.kernel,
        &batch.candidates,
        &ProjectScope::new(project).unwrap(),
        destination,
        surface,
        candidate_bounds().facts,
        batch.incarnation,
        &EvalBudget::unbounded(),
    )
    .unwrap();
    assert_selected_judgement_agrees(
        projection,
        corpus,
        project,
        destination,
        surface,
        &validation,
    );
    (batch, validation)
}

/// The route's selected-claims judgement permits exactly the rows `validate_for_surface` permits, with the same visibility, when no commit lands between the two reads and no expiry is asked.
fn assert_selected_judgement_agrees(
    projection: &SearchProjection,
    corpus: &Corpus,
    project: &str,
    destination: ArtifactDestination,
    surface: Surface,
    validation: &SurfaceValidation,
) {
    let occurrence_ids: Vec<String> = validation
        .candidates
        .iter()
        .map(|validated| validated.candidate.row.occurrence_id.clone())
        .collect();
    if occurrence_ids.is_empty() {
        return;
    }
    let selected = projection
        .read(|conn| {
            Ok(read_selected_claims(
                conn,
                &corpus.kernel,
                &EvalBudget::unbounded(),
                candidate_bounds(),
                &occurrence_ids,
            )
            .unwrap())
        })
        .unwrap();
    let judgement = judge_selected_for_surface(
        &corpus.kernel,
        &selected,
        &ProjectScope::new(project).unwrap(),
        destination,
        surface,
        candidate_bounds().facts,
        &EvalBudget::unbounded(),
        |_, _| false,
    )
    .unwrap();
    let permitted = |verdict: UseVerdict| match verdict {
        UseVerdict::Permitted(visibility) => Some(visibility),
        UseVerdict::Denied(_) => None,
    };
    let expected: BTreeMap<&str, Option<kernel::SurfaceVisibility>> = validation
        .candidates
        .iter()
        .map(|validated| {
            (
                validated.candidate.row.occurrence_id.as_str(),
                permitted(validated.verdict),
            )
        })
        .collect();
    let judged: BTreeMap<&str, Option<kernel::SurfaceVisibility>> = selected
        .rows
        .iter()
        .zip(judgement.verdicts)
        .map(|(row, verdict)| (row.occurrence_id.as_str(), permitted(verdict)))
        .collect();
    assert_eq!(judged, expected, "{surface:?} {project} {destination:?}");
}

fn validate(
    projection: &SearchProjection,
    corpus: &Corpus,
    surface: Surface,
) -> (ClaimCandidateBatch, SurfaceValidation) {
    validate_scoped(
        projection,
        corpus,
        PROJECT,
        ArtifactDestination::Local,
        surface,
    )
}

/// Groups verdicts by object and rejects split verdicts, for fixtures whose
/// representations share one artifact policy.
fn verdicts_by_object(validation: &SurfaceValidation) -> BTreeMap<String, UseVerdict> {
    let mut out: BTreeMap<String, UseVerdict> = BTreeMap::new();
    for validated in &validation.candidates {
        let object_id = validated.candidate.row.object_id.clone();
        let previous = out.insert(object_id.clone(), validated.verdict);
        assert!(
            previous.is_none_or(|previous| previous == validated.verdict),
            "{object_id} split verdicts"
        );
    }
    out
}

/// U4, U5: final use is judged by current canonical policy per surface at a
/// fresh snapshot. A labeled claim is permitted on explicit search with its
/// label and denied on the automatic surfaces while an automatic one is
/// permitted everywhere, from one batch verdict; a foreign project sees
/// `WrongScope` and a remote destination `ProviderSensitive`; approve then
/// quarantine and correction deny use while the projection still holds the
/// rows; a known genuine claim and an Unknown one are permitted alike; rejected
/// and Unknown objects are counted separately and may overlap; ordered
/// duplicates keep their positions; two reads at one snapshot agree; and
/// revalidating a subset of earlier survivors denies what was restricted since.
#[test]
fn final_use_is_judged_per_surface_from_current_canonical_policy() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let rule = Seed::scoped("rule", MEMORY, "PROJECT_RULES", 1, CONTRACT, "Relied on.");
    let quiet = Seed::scoped("quiet", MEMORY, "PROJECT_RULES", 1, "Keep quiet.", "");
    let genuine = Seed::scoped("genuine", MEMORY, "PROJECT_RULES", 1, "Observed.", "");
    // An accepted decision record admits itself to Approved under an automatic
    // visibility row, so it is visible on every surface without a label.
    let auto = Seed::scoped("auto", MEMORY, "adr_accepted", 1, "Accepted rule.", "");
    for seed in [rule, quiet, genuine] {
        corpus.decide(seed);
    }
    corpus
        .kernel
        .commit(intent("decide:auto"), |envelope| {
            envelope.insert_decision(auto.spec())?;
            let mut request = admission("auto");
            request.event.kind = EventKind::AcceptedAdr;
            envelope.record_admission(request)?;
            Ok(String::new())
        })
        .unwrap();
    let (evidence_id, digest) = {
        let handle = corpus
            .kernel
            .ingest_exact_artifact(kernel::ArtifactIngestRequest {
                intent: intent("acquisition"),
                payload: b"observed".to_vec(),
                evidence_id: "evidence-acquisition".to_string(),
                object_id: "evidence-object-acquisition".to_string(),
                object_kind: "evidence".to_string(),
                domain_id: MEMORY.to_string(),
                source_kind: "tool_output".to_string(),
                source_id: "native/acquisition".to_string(),
                source_revision: 1,
                media_type: "text/plain".to_string(),
                retention_class: "canonical".to_string(),
                retain_until: None,
                asserted_sensitivity: Sensitivity::Normal,
                provider_egress: ProviderEgress::RemoteAllowed,
                provenance: None,
            })
            .unwrap();
        (handle.evidence_id, handle.digest)
    };
    corpus
        .kernel
        .commit(intent("causality:genuine"), |envelope| {
            envelope
                .record_claim_causality(&ClaimCausalityRequest {
                    subject_object_id: "genuine",
                    subject_revision: 1,
                    evidence: CausalEvidence::DirectObservation {
                        acquisition_evidence_id: evidence_id,
                        artifact_digest: digest,
                    },
                    observed_at: NOW,
                })
                .unwrap();
            Ok(String::new())
        })
        .unwrap();
    corpus.materialize();
    let hold = corpus.capture();
    let (projection, _) = corpus.bootstrap(dir.path(), &hold);
    let labeled = UseVerdict::Permitted(kernel::SurfaceVisibility::Labeled);
    let visible = UseVerdict::Permitted(kernel::SurfaceVisibility::Visible);
    let all: [&str; 4] = ["rule", "quiet", "genuine", "auto"];
    let expect = |verdict_for: &dyn Fn(&str) -> UseVerdict| -> BTreeMap<String, UseVerdict> {
        all.iter()
            .map(|object| (object.to_string(), verdict_for(object)))
            .collect()
    };

    // One batch verdict, three surfaces: labeled claims are permitted only on
    // explicit search and carry their label; the automatic one is visible on
    // every surface.
    let (batch, explicit) = validate(&projection, &corpus, Surface::ExplicitSearch);
    assert_eq!(
        verdicts_by_object(&explicit),
        expect(&|object| if object == "auto" { visible } else { labeled })
    );
    assert_eq!(explicit.snapshot.tip, batch.known_as_of);
    assert!(explicit.is_reusable());
    for surface in [Surface::AutoInject, Surface::AutoSearch] {
        let (_, automatic) = validate(&projection, &corpus, surface);
        assert_eq!(
            verdicts_by_object(&automatic),
            expect(&|object| if object == "auto" {
                visible
            } else {
                UseVerdict::Denied(UseDenial::SurfaceHidden)
            }),
            "{surface:?}"
        );
    }
    let kernel_batch = corpus
        .kernel
        .judge_eligibility(
            &ProjectScope::new(PROJECT).unwrap(),
            ArtifactDestination::Local,
            &[EligibilityCandidate {
                object_id: "rule".to_string(),
                source_revision: 1,
                artifact_digest: None,
            }],
        )
        .unwrap();
    assert_eq!(kernel_batch.verdicts, [EligibilityVerdict::Ok]);

    // The bound project and the destination travel with every judgement.
    let foreign = "b".repeat(64);
    let (_, elsewhere) = validate_scoped(
        &projection,
        &corpus,
        &foreign,
        ArtifactDestination::Local,
        Surface::ExplicitSearch,
    );
    assert_eq!(
        verdicts_by_object(&elsewhere),
        expect(&|_| UseVerdict::Denied(UseDenial::Verdict(EligibilityVerdict::WrongScope)))
    );
    let (_, remote) = validate_scoped(
        &projection,
        &corpus,
        PROJECT,
        ArtifactDestination::Remote,
        Surface::ExplicitSearch,
    );
    assert_eq!(
        verdicts_by_object(&remote),
        expect(&|_| UseVerdict::Denied(UseDenial::Verdict(EligibilityVerdict::ProviderSensitive))),
        "claim artifacts are retained LocalOnly, so the artifact gate denies remote egress"
    );

    // Unknown neutrality at the gate: the genuine claim and the Unknown ones are
    // permitted alike, and the accounting keeps the identities apart.
    assert_eq!(
        explicit.accounting.permitted_objects,
        all.iter().map(|object| object.to_string()).collect()
    );
    assert_eq!(
        explicit.accounting.unknown_objects,
        BTreeSet::from(["rule".to_string(), "quiet".to_string(), "auto".to_string()])
    );
    assert!(explicit.accounting.rejected_objects.is_empty());
    assert_eq!(explicit.accounting.attempted_rows, 8);

    // Ordered duplicates keep their positions and two reads at one snapshot agree.
    let doubled: Vec<_> = batch
        .candidates
        .iter()
        .chain(batch.candidates.iter())
        .cloned()
        .collect();
    let twice = || {
        validate_for_surface(
            &corpus.kernel,
            &doubled,
            &ProjectScope::new(PROJECT).unwrap(),
            ArtifactDestination::Local,
            Surface::ExplicitSearch,
            candidate_bounds().facts,
            batch.incarnation,
            &EvalBudget::unbounded(),
        )
        .unwrap()
    };
    let (first, second) = (twice(), twice());
    assert_eq!(first.candidates.len(), 16);
    for (position, validated) in first.candidates.iter().enumerate() {
        assert_eq!(validated.candidate, doubled[position]);
    }
    assert_eq!(first.candidates, second.candidates);
    assert_eq!(first.snapshot, second.snapshot);
    assert_eq!(first.accounting.attempted_rows, 16);
    assert_eq!(
        first.accounting.permitted_objects,
        explicit.accounting.permitted_objects
    );

    // Approve then quarantine, and correct, while the projection lags: the
    // stale projection cannot authorize use on any surface.
    corpus
        .kernel
        .commit(intent("quarantine:quiet"), |envelope| {
            let mut request = admission("quiet");
            request.event.kind = EventKind::Quarantine;
            envelope.record_admission(request)?;
            Ok(String::new())
        })
        .unwrap();
    let successor = Seed::scoped(
        "rule-v2",
        MEMORY,
        "PROJECT_RULES",
        2,
        CONTRACT,
        "Relied on.",
    );
    corpus.correct("rule", successor);
    let (_, lagging) = validate(&projection, &corpus, Surface::ExplicitSearch);
    assert!(lagging.snapshot.tip > explicit.snapshot.tip);
    assert_eq!(
        verdicts_by_object(&lagging),
        expect(&|object| match object {
            "rule" => UseVerdict::Denied(UseDenial::State(CandidateState::Superseded)),
            "quiet" => UseVerdict::Denied(UseDenial::State(CandidateState::Hidden)),
            "auto" => visible,
            _ => labeled,
        })
    );
    assert_eq!(
        lagging.accounting.rejected_objects,
        BTreeSet::from(["rule".to_string(), "quiet".to_string()])
    );
    assert_eq!(
        lagging.accounting.unknown_objects,
        BTreeSet::from(["rule".to_string(), "quiet".to_string(), "auto".to_string()]),
        "rejected and unknown overlap without merging"
    );
    assert_eq!(
        lagging.accounting.permitted_objects,
        BTreeSet::from(["genuine".to_string(), "auto".to_string()])
    );

    // Revalidating a subset of survivors selected at the earlier snapshot
    // denies the restricted ones: the kernel, not the earlier verdict, is
    // authority.
    let survivors: Vec<_> = batch
        .candidates
        .iter()
        .filter(|candidate| candidate.row.object_id != "genuine")
        .cloned()
        .collect();
    assert_eq!(survivors.len(), 6);
    let revalidated = validate_for_surface(
        &corpus.kernel,
        &survivors,
        &ProjectScope::new(PROJECT).unwrap(),
        ArtifactDestination::Local,
        Surface::ExplicitSearch,
        candidate_bounds().facts,
        batch.incarnation,
        &EvalBudget::unbounded(),
    )
    .unwrap();
    assert_eq!(
        verdicts_by_object(&revalidated),
        BTreeMap::from([
            (
                "rule".to_string(),
                UseVerdict::Denied(UseDenial::Verdict(EligibilityVerdict::Superseded))
            ),
            (
                "quiet".to_string(),
                UseVerdict::Denied(UseDenial::Verdict(EligibilityVerdict::Hidden))
            ),
            ("auto".to_string(), visible),
        ])
    );
    assert_eq!(revalidated.accounting.attempted_rows, 6);
}

/// Representations with one text share an artifact; purging a rationale's, whose text is its own, denies only its row.
/// Per-row verdicts remain distinct even when accounting sets contain the same
/// object.
#[test]
fn a_purged_representation_splits_row_verdicts_and_both_accounting_sets_keep_the_object() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    corpus.decide(Seed::scoped(
        "rule",
        MEMORY,
        "PROJECT_RULES",
        1,
        CONTRACT,
        "Relied on.",
    ));
    corpus.materialize();
    let hold = corpus.capture();
    let (projection, _) = corpus.bootstrap(dir.path(), &hold);
    let (batch, before) = validate(&projection, &corpus, Surface::ExplicitSearch);
    let labeled = UseVerdict::Permitted(kernel::SurfaceVisibility::Labeled);
    assert_eq!(batch.candidates.len(), 3);
    assert!(before.candidates.iter().all(|row| row.verdict == labeled));
    let rationale = batch
        .candidates
        .iter()
        .find(|candidate| candidate.row.representation == "rationale")
        .unwrap();
    assert!(
        batch
            .candidates
            .iter()
            .filter(|candidate| candidate.row.representation != "rationale")
            .all(|other| other.row.artifact_digest != rationale.row.artifact_digest),
        "the rationale is retained as its own artifact"
    );

    corpus
        .kernel
        .delete_artifact(ArtifactDeletionRequest {
            intent: intent("purge:rationale"),
            identity: ArtifactDeletionIdentity::Digest(rationale.row.artifact_digest.clone()),
            kind: ArtifactDeletionKind::Purge,
            operator_id: Some("operator-1".to_string()),
            target_locator: Some("incident://rationale".to_string()),
            reason: Some("purged".to_string()),
            deleted_at: NOW,
        })
        .unwrap();

    let after = validate_for_surface(
        &corpus.kernel,
        &batch.candidates,
        &ProjectScope::new(PROJECT).unwrap(),
        ArtifactDestination::Local,
        Surface::ExplicitSearch,
        candidate_bounds().facts,
        batch.incarnation,
        &EvalBudget::unbounded(),
    )
    .unwrap();
    assert!(after.snapshot.tip > before.snapshot.tip);
    for validated in &after.candidates {
        let expected = if validated.candidate.row.representation == "rationale" {
            UseVerdict::Denied(UseDenial::Verdict(EligibilityVerdict::ProviderSensitive))
        } else {
            labeled
        };
        assert_eq!(
            validated.verdict, expected,
            "{}",
            validated.candidate.row.representation
        );
    }
    let rule = BTreeSet::from(["rule".to_string()]);
    assert_eq!(after.accounting.attempted_rows, 3);
    assert_eq!(
        after.accounting.permitted_objects, rule,
        "the row whose artifact survives keeps the object permitted"
    );
    assert_eq!(
        after.accounting.rejected_objects, rule,
        "the row whose artifact was purged keeps the object rejected"
    );
    assert_eq!(after.accounting.unknown_objects, rule);
}

/// One decision with its three representations, materialized and validated
/// once so a test can change canonical state and validate the same batch again.
fn one_decision_validated(
    dir: &Path,
) -> (
    Corpus,
    SearchProjection,
    ClaimCandidateBatch,
    SurfaceValidation,
) {
    let corpus = Corpus::open(dir);
    corpus.seed();
    corpus.decide(Seed::scoped(
        "rule",
        MEMORY,
        "PROJECT_RULES",
        1,
        CONTRACT,
        "Relied on.",
    ));
    corpus.materialize();
    let hold = corpus.capture();
    let (projection, _) = corpus.bootstrap(dir, &hold);
    let (batch, before) = validate(&projection, &corpus, Surface::ExplicitSearch);
    assert_eq!(batch.candidates.len(), 3);
    let labeled = UseVerdict::Permitted(kernel::SurfaceVisibility::Labeled);
    assert!(before.candidates.iter().all(|row| row.verdict == labeled));
    (corpus, projection, batch, before)
}

fn revalidate(
    corpus: &Corpus,
    batch: &ClaimCandidateBatch,
    candidates: &[ClaimCandidate],
) -> SurfaceValidation {
    validate_for_surface(
        &corpus.kernel,
        candidates,
        &ProjectScope::new(PROJECT).unwrap(),
        ArtifactDestination::Local,
        Surface::ExplicitSearch,
        candidate_bounds().facts,
        batch.incarnation,
        &EvalBudget::unbounded(),
    )
    .unwrap()
}

#[test]
fn a_selected_read_refuses_a_selection_past_its_row_bound() {
    let dir = tempfile::tempdir().unwrap();
    let (corpus, projection, batch, _) = one_decision_validated(dir.path());
    let mut bounds = candidate_bounds();
    bounds.max_rows = NonZeroUsize::new(2).unwrap();
    let repeated = vec![batch.candidates[0].row.occurrence_id.clone(); 3];
    let refused = projection
        .read(|conn| {
            Ok(read_selected_claims(
                conn,
                &corpus.kernel,
                &EvalBudget::unbounded(),
                bounds,
                &repeated,
            ))
        })
        .unwrap();
    assert!(
        matches!(
            refused,
            Err(ClaimCandidateError::Projection(
                ProjectionError::TooManyRecords { count: 3 }
            ))
        ),
        "{refused:?}"
    );
    let within = projection
        .read(|conn| {
            Ok(read_selected_claims(
                conn,
                &corpus.kernel,
                &EvalBudget::unbounded(),
                bounds,
                &repeated[..2],
            ))
        })
        .unwrap()
        .unwrap();
    assert_eq!(within.rows.len(), 2);
}

/// A projection row naming an artifact other than the one its canonical
/// occurrence carries is not judged on the substituted artifact.
#[test]
fn a_row_whose_digest_disagrees_with_its_canonical_occurrence_is_not_permitted() {
    let dir = tempfile::tempdir().unwrap();
    let (corpus, _projection, batch, _) = one_decision_validated(dir.path());
    let mut forged = batch.candidates[0].clone();
    forged.row.artifact_digest = "a".repeat(64);
    let after = revalidate(&corpus, &batch, std::slice::from_ref(&forged));
    assert_eq!(
        after.candidates[0].verdict,
        UseVerdict::Denied(UseDenial::State(CandidateState::Stale)),
        "a digest with no evidence rows would otherwise pass the local artifact gate"
    );
    assert!(after.accounting.permitted_objects.is_empty());
}

/// A claim's row whose artifact another project alone holds is judged, in each class and behind a purge, as one whose
/// artifact nobody holds: a local reader finds it stale beside the claim's own occurrence, and a remote one is refused
/// it for bytes that carry no class. The project's own secret is refused to a local reader.
#[test]
fn bytes_the_project_does_not_hold_are_bytes_nobody_holds() {
    let dir = tempfile::tempdir().unwrap();
    let (corpus, _projection, batch, _) = one_decision_validated(dir.path());
    let ingest = |project: &str, key: &str, class: Sensitivity| {
        let payload = format!("made-up bytes, {key}");
        let ingested = corpus
            .kernel
            .ingest_artifact(kernel::ArtifactIngestRequest {
                intent: intent(&format!("{project}:artifact_ingest:{key}")),
                domain_id: MEMORY.to_string(),
                ..daemon::kernel_route_fixtures::ingest_request(key, payload.as_bytes(), class)
            });
        ingested.unwrap().digest
    };
    let judged = |digest: &str, destination| {
        let mut row = batch.candidates[0].clone();
        row.row.artifact_digest = digest.to_string();
        let validation = validate_for_surface(
            &corpus.kernel,
            &[row],
            &ProjectScope::new(PROJECT).unwrap(),
            destination,
            Surface::ExplicitSearch,
            candidate_bounds().facts,
            batch.incarnation,
            &EvalBudget::unbounded(),
        );
        validation.unwrap().candidates[0].verdict
    };
    let theirs = "b".repeat(64);
    let mut asked = vec![("nobody's", "d".repeat(64))];
    for (key, class) in [
        ("normal", Sensitivity::Normal),
        ("sensitive", Sensitivity::Sensitive),
        ("secret", Sensitivity::Secret),
        ("purged", Sensitivity::Normal),
    ] {
        asked.push((key, ingest(&theirs, key, class)));
    }
    let (_, digest) = asked.iter().find(|(key, _)| *key == "purged").unwrap();
    let purged = corpus.kernel.delete_artifact(ArtifactDeletionRequest {
        intent: intent("purge:theirs"),
        identity: ArtifactDeletionIdentity::Digest(digest.clone()),
        kind: ArtifactDeletionKind::Purge,
        operator_id: Some("operator-1".to_string()),
        target_locator: Some("incident://made-up".to_string()),
        reason: Some("purged".to_string()),
        deleted_at: NOW,
    });
    purged.unwrap();
    let handle = kernel::ArtifactHandle {
        digest: digest.clone(),
        evidence_id: "evidence-purged".to_string(),
    };
    let holder = ProjectScope::new(&theirs).unwrap();
    let told =
        corpus
            .kernel
            .artifact_egress_facts_for(&holder, &handle, ArtifactDestination::Local);
    let tombstoned =
        kernel::ArtifactEligibility::Denied(kernel::EligibilityDeniedReason::Tombstoned);
    assert_eq!(
        told.unwrap().eligibility,
        tombstoned,
        "the project that held them is told"
    );
    let withheld = UseVerdict::Denied(UseDenial::Verdict(EligibilityVerdict::ProviderSensitive));
    let stale = UseVerdict::Denied(UseDenial::State(CandidateState::Stale));
    let mut report = String::new();
    for (held, digest) in &asked {
        for (destination, expected) in [
            (ArtifactDestination::Local, stale),
            (ArtifactDestination::Remote, withheld),
            (ArtifactDestination::ConfiguredModel, withheld),
        ] {
            let verdict = judged(digest, destination);
            if verdict != expected {
                report += &format!("{held}, {destination:?}: {verdict:?}\n");
            }
        }
    }
    assert!(report.is_empty(), "{report}");
    let own_secret = ingest(PROJECT, "own-secret", Sensitivity::Secret);
    assert_eq!(judged(&own_secret, ArtifactDestination::Local), withheld);
}

/// Retiring one representation's descriptor after classification denies that
/// row at the validation snapshot while the projection still holds it.
#[test]
fn a_descriptor_retired_after_classification_is_denied_at_the_fresh_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let (corpus, _projection, batch, before) = one_decision_validated(dir.path());
    let retired = &batch.candidates[1];
    let descriptor = batch
        .claim(retired)
        .unwrap()
        .occurrences
        .iter()
        .find(|occurrence| occurrence.occurrence_id == retired.row.occurrence_id)
        .unwrap()
        .descriptor_object_id
        .clone();
    corpus
        .kernel
        .commit(intent("retire:descriptor"), |envelope| {
            envelope.retire_observation(&descriptor)?;
            Ok(String::new())
        })
        .unwrap();
    let after = revalidate(&corpus, &batch, &batch.candidates);
    assert!(after.snapshot.tip > before.snapshot.tip);
    let labeled = UseVerdict::Permitted(kernel::SurfaceVisibility::Labeled);
    for validated in &after.candidates {
        let expected = if validated.candidate.row.occurrence_id == retired.row.occurrence_id {
            UseVerdict::Denied(UseDenial::State(CandidateState::Retracted))
        } else {
            labeled
        };
        assert_eq!(
            validated.verdict, expected,
            "{}",
            validated.candidate.row.representation
        );
    }
}

/// The lineage accounting is read at the validation snapshot, not the
/// classification one.
#[test]
fn use_accounting_reads_causality_at_the_validation_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let (corpus, _projection, batch, before) = one_decision_validated(dir.path());
    assert_eq!(
        before.accounting.unknown_objects,
        BTreeSet::from(["rule".to_string()])
    );
    let handle = corpus
        .kernel
        .ingest_exact_artifact(kernel::ArtifactIngestRequest {
            intent: intent("acquisition"),
            payload: b"observed".to_vec(),
            evidence_id: "evidence-acquisition".to_string(),
            object_id: "evidence-object-acquisition".to_string(),
            object_kind: "evidence".to_string(),
            domain_id: MEMORY.to_string(),
            source_kind: "tool_output".to_string(),
            source_id: "native/acquisition".to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: None,
        })
        .unwrap();
    corpus
        .kernel
        .commit(intent("causality:rule"), |envelope| {
            envelope
                .record_claim_causality(&ClaimCausalityRequest {
                    subject_object_id: "rule",
                    subject_revision: 1,
                    evidence: CausalEvidence::DirectObservation {
                        acquisition_evidence_id: handle.evidence_id,
                        artifact_digest: handle.digest,
                    },
                    observed_at: NOW,
                })
                .unwrap();
            Ok(String::new())
        })
        .unwrap();
    let after = revalidate(&corpus, &batch, &batch.candidates);
    assert!(after.snapshot.tip > before.snapshot.tip);
    assert!(
        after.accounting.unknown_objects.is_empty(),
        "the verdicts are from the fresh snapshot; the accounting must be too"
    );
    // The class itself travels with the validation, so a caller reports it
    // from this snapshot rather than from the classification batch.
    assert!(batch.claims[0].causality.is_unknown());
    assert_eq!(after.claims.len(), 1);
    assert!(matches!(
        after.claims[0].causality,
        CausalClass::DirectObservation { .. }
    ));
}

/// `MarkStale` leaves the revision alone, so the kernel batch still says `Ok`;
/// the fresh classification denies the row.
#[test]
fn an_admission_marked_stale_after_classification_is_denied_at_the_fresh_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let (corpus, _projection, batch, before) = one_decision_validated(dir.path());
    corpus
        .kernel
        .commit(intent("stale:rule"), |envelope| {
            let mut request = admission("rule");
            request.event.kind = EventKind::MarkStale;
            envelope.record_admission(request)?;
            Ok(String::new())
        })
        .unwrap();
    let after = revalidate(&corpus, &batch, &batch.candidates);
    assert!(after.snapshot.tip > before.snapshot.tip);
    for validated in &after.candidates {
        assert_eq!(
            validated.verdict,
            UseVerdict::Denied(UseDenial::State(CandidateState::Stale)),
            "{}",
            validated.candidate.row.representation
        );
    }
    assert_eq!(
        after.accounting.rejected_objects,
        BTreeSet::from(["rule".to_string()])
    );
}

/// A batch classified against one kernel history is refused by a kernel of
/// another incarnation, so a restore between classification and handoff cannot
/// judge displaced candidates against reused identifiers.
#[test]
fn validation_refuses_a_kernel_of_another_incarnation() {
    let dir = tempfile::tempdir().unwrap();
    let (_corpus, _projection, batch, _) = one_decision_validated(dir.path());
    let other_dir = tempfile::tempdir().unwrap();
    let other = Corpus::open(other_dir.path());
    other.seed();
    other.decide(Seed::scoped(
        "rule",
        MEMORY,
        "PROJECT_RULES",
        1,
        CONTRACT,
        "Relied on.",
    ));
    let result = validate_for_surface(
        &other.kernel,
        &batch.candidates,
        &ProjectScope::new(PROJECT).unwrap(),
        ArtifactDestination::Local,
        Surface::ExplicitSearch,
        candidate_bounds().facts,
        batch.incarnation,
        &EvalBudget::unbounded(),
    );
    assert!(
        matches!(
            result,
            Err(retrieval::claims::ClaimCandidateError::Facts(
                kernel::ClaimFactsError::IncarnationMismatch
            ))
        ),
        "{result:?}"
    );
}

fn slice_bounds(decisions: usize) -> ClaimSliceBounds {
    batched_bounds(1, decisions)
}

/// Pages of `decisions` decisions or two commits, applied `batch` items per kernel commit.
fn batched_bounds(batch: usize, decisions: usize) -> ClaimSliceBounds {
    ClaimSliceBounds {
        decisions: NonZeroUsize::new(decisions).unwrap(),
        decision_bytes: NonZeroU64::new(1 << 20).unwrap(),
        commits: CommitPageBounds {
            max_commits: NonZeroUsize::new(2).unwrap(),
            max_rows: NonZeroUsize::new(64).unwrap(),
            max_payload_bytes: NonZeroU64::new(1 << 20).unwrap(),
        },
        batch: NonZeroUsize::new(batch).unwrap(),
    }
}

fn memory(object: &'static str, summary: &'static str) -> Seed<'static> {
    Seed::scoped(object, MEMORY, "PROJECT_RULES", 1, summary, "")
}

fn revised(object: &'static str, summary: &'static str) -> Seed<'static> {
    Seed::scoped(object, MEMORY, "PROJECT_RULES", 2, summary, "")
}

fn ledger(seeds: &[Seed<'_>]) -> BTreeSet<Expected> {
    seeds.iter().flat_map(|seed| seed.ledger().0).collect()
}

const fn scanning(after: Option<String>, changes_next: bool) -> ClaimProgress {
    ClaimProgress::Bootstrap {
        after,
        changes_next,
    }
}

impl Corpus {
    fn slice(
        &self,
        progress: &mut ClaimProgress,
        bounds: ClaimSliceBounds,
    ) -> MaterializationReport {
        self.materializer()
            .run_slice(progress, bounds, &EvalBudget::unbounded(), NOW)
            .unwrap()
    }

    /// Runs the registration and reconciliation slices, so the next slice reads the scan's first page.
    fn start(&self, progress: &mut ClaimProgress, bounds: ClaimSliceBounds) {
        for _ in 0..64 {
            let report = self.slice(progress, bounds);
            assert!(
                matches!(report.end, MaterializationEnd::Continues),
                "{report:?}"
            );
            if *progress == scanning(None, false) {
                return;
            }
        }
        panic!("reconciliation never finished: {progress:?}");
    }

    fn faulted_slice(
        &self,
        progress: &mut ClaimProgress,
        bounds: ClaimSliceBounds,
        fault: EpisodeFault,
    ) -> MaterializationReport {
        self.materializer()
            .run_slice_with_fault_for_test(progress, bounds, &EvalBudget::unbounded(), NOW, fault)
            .unwrap()
    }

    /// Runs slices until one reports the target reached, checking that every change slice reads at most one commit page and `invariant` after each; returns the reports.
    fn catch_up(
        &self,
        progress: &mut ClaimProgress,
        bounds: ClaimSliceBounds,
        mut invariant: impl FnMut(&Self),
    ) -> Vec<MaterializationReport> {
        let mut reports = Vec::new();
        loop {
            let report = self.slice(progress, bounds);
            invariant(self);
            assert!(
                report.commits_consumed <= bounds.commits.max_commits.get(),
                "{report:?}"
            );
            let end = matches!(report.end, MaterializationEnd::ReachedTarget);
            assert!(
                matches!(
                    report.end,
                    MaterializationEnd::ReachedTarget | MaterializationEnd::Continues
                ),
                "{report:?}"
            );
            reports.push(report);
            if end {
                return reports;
            }
            assert!(reports.len() < 64, "the runner never caught up");
        }
    }

    fn live_objects(&self) -> BTreeSet<String> {
        self.inventory()
            .into_iter()
            .map(|row| row.object_id)
            .collect()
    }
}

/// Memories committed before the consumer exists are published by the bootstrap scan a page at a time, and memories committed afterward by the same slices replaying their commits; no fixture call ingests either. Scan pages alternate with change pages, so the checkpoint moves while the scan runs.
#[test]
fn bootstrap_and_replay_publish_memories_from_before_and_after_registration() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    let before = [
        memory("m1", "First memory."),
        memory("m2", "Second memory."),
        memory("m3", "Third memory."),
        memory("m4", "Fourth memory."),
        memory("m5", "Fifth memory."),
    ];
    for seed in before {
        corpus.decide(seed);
    }
    let mut progress = ClaimProgress::default();
    corpus.start(&mut progress, slice_bounds(2));
    let registration = corpus.checkpoint();
    assert_eq!(registration, Some(corpus.kernel.tip().unwrap()));

    // Five decisions in pages of two take three scan slices; each publishes at most its page, moves the cursor, and is followed by a change slice that acknowledges the scan's own commits.
    let mut cursors = Vec::new();
    let mut checkpoints = Vec::new();
    while let ClaimProgress::Bootstrap {
        after,
        changes_next,
    } = progress.clone()
    {
        let report = corpus.slice(&mut progress, slice_bounds(2));
        assert!(
            matches!(report.end, MaterializationEnd::Continues),
            "{report:?}"
        );
        if changes_next {
            assert_eq!(report.bootstrapped, 0, "{report:?}");
            checkpoints.push(corpus.checkpoint());
        } else {
            assert!(report.bootstrapped <= 2, "{report:?}");
            cursors.push(after);
        }
    }
    assert_eq!(
        cursors,
        [None, Some("m2".to_string()), Some("m4".to_string())]
    );
    assert_eq!(checkpoints.len(), 2);
    assert!(
        checkpoints.windows(2).all(|pair| pair[0] < pair[1]) && checkpoints[0] > registration,
        "the checkpoint advances between scan pages: {checkpoints:?}"
    );
    assert_eq!(progress, ClaimProgress::Changes);
    assert_eq!(corpus.inventory(), ledger(&before));

    let after = [
        memory("m6", "Sixth memory."),
        memory("m7", "Seventh memory."),
        memory("m8", "Eighth memory."),
        memory("m9", "Ninth memory."),
        memory("m10", "Tenth memory."),
    ];
    for seed in after {
        corpus.decide(seed);
    }
    let decided = corpus.kernel.tip().unwrap();
    let mut previous = corpus.checkpoint();
    let reports = corpus.catch_up(&mut progress, slice_bounds(2), |corpus| {
        let checkpoint = corpus.checkpoint();
        assert!(checkpoint >= previous, "the checkpoint never moves back");
        previous = checkpoint;
    });
    let advancing: Vec<_> = reports
        .iter()
        .filter(|report| report.commits_consumed > 0)
        .collect();
    assert!(
        advancing.len() >= 3,
        "a backlog of more than two pages takes several bounded slices: {reports:?}"
    );
    assert_eq!(
        reports.iter().map(|report| report.published).sum::<usize>(),
        10
    );
    let mut all = ledger(&before);
    all.extend(ledger(&after));
    assert_eq!(corpus.inventory(), all);
    assert!(corpus.checkpoint() >= Some(decided));
}

/// Revisions, a retirement, and a recreation that race the scan converge to the currently admissible decisions, and no slice leaves a predecessor live beside its successor.
#[test]
fn changes_racing_the_bootstrap_converge_without_serving_two_revisions() {
    // Per-item commits and whole-page batches reach the same state.
    for batch in [1, 64] {
        changes_racing_the_bootstrap_converge_without_serving_two_revisions_at(batch);
    }
}

fn changes_racing_the_bootstrap_converge_without_serving_two_revisions_at(batch: usize) {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    for seed in [
        memory("a", "Alpha."),
        memory("b", "Beta."),
        memory("c", "Gamma."),
        memory("d", "Delta."),
    ] {
        corpus.decide(seed);
    }
    let mut progress = ClaimProgress::default();
    corpus.start(&mut progress, batched_bounds(batch, 2));
    corpus.slice(&mut progress, batched_bounds(batch, 2));
    assert_eq!(
        corpus.live_objects(),
        BTreeSet::from(["a".to_string(), "b".to_string()])
    );

    // `a` was published by the scan and `d` is still ahead of it; `z-alpha`, `a`'s successor, sorts ahead of the cursor, so the scan reaches it before the replay retires `a`. The object registry is append-only, so a recreation takes a new object id.
    corpus.correct("a", revised("z-alpha", "Alpha, revised."));
    corpus.correct("d", revised("d2", "Delta, revised."));
    corpus.retire("b");
    corpus.decide(memory("b-again", "Beta, recreated."));
    let pairs = [("a", "z-alpha"), ("d", "d2")];
    corpus.catch_up(&mut progress, batched_bounds(batch, 2), |corpus| {
        let live = corpus.live_objects();
        for (predecessor, successor) in pairs {
            assert!(
                !(live.contains(predecessor) && live.contains(successor)),
                "{predecessor} and {successor} are both live: {live:?}"
            );
        }
    });
    assert_eq!(
        corpus.inventory(),
        ledger(&[
            memory("b-again", "Beta, recreated."),
            memory("c", "Gamma."),
            revised("d2", "Delta, revised."),
            revised("z-alpha", "Alpha, revised."),
        ])
    );
}

/// A restart repeats the bootstrap from the first decision, and a restart after a page was applied without its acknowledgement replays it; both answer from receipts, lose no change, and leave the checkpoint behind every unacknowledged effect.
#[test]
fn restarts_during_bootstrap_and_before_acknowledgement_replay_idempotently() {
    // Per-item commits and whole-page batches reach the same state.
    for batch in [1, 64] {
        restarts_during_bootstrap_and_before_acknowledgement_replay_idempotently_at(batch);
    }
}

fn restarts_during_bootstrap_and_before_acknowledgement_replay_idempotently_at(batch: usize) {
    let dir = tempfile::tempdir().unwrap();
    let mut corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    let seeds = [
        memory("r1", "One."),
        memory("r2", "Two."),
        memory("r3", "Three."),
    ];
    for seed in seeds {
        corpus.decide(seed);
    }
    let mut progress = ClaimProgress::default();
    corpus.start(&mut progress, batched_bounds(batch, 2));
    corpus.slice(&mut progress, batched_bounds(batch, 2));
    assert_eq!(corpus.inventory(), ledger(&seeds[..2]));

    // A restart forgets the scan position; the registration answers from its receipt.
    let mut restarted = ClaimProgress::default();
    let reports = corpus.catch_up(&mut restarted, batched_bounds(batch, 2), |_| {});
    assert_eq!(
        reports.iter().map(|report| report.replayed).sum::<usize>(),
        4,
        "the repeated page answers from its receipts"
    );
    assert_eq!(corpus.inventory(), ledger(&seeds));
    let caught_up = corpus.checkpoint();

    corpus.decide(memory("r4", "Four."));
    let skipped = corpus.faulted_slice(
        &mut restarted,
        batched_bounds(batch, 2),
        EpisodeFault::SkipAcknowledgement,
    );
    assert_eq!(skipped.published, 2, "{skipped:?}");
    assert_eq!(
        corpus.checkpoint(),
        caught_up,
        "the checkpoint stays behind the unacknowledged page"
    );
    corpus.retire("r4");

    // The process dies here: the store reopens and the runner starts over.
    drop(corpus);
    corpus = Corpus::open(dir.path());
    let mut reopened = ClaimProgress::default();
    let registered = corpus.slice(&mut reopened, batched_bounds(batch, 2));
    assert!(matches!(registered.end, MaterializationEnd::Continues));
    assert_eq!(
        corpus.checkpoint(),
        caught_up,
        "a replayed registration acknowledges nothing"
    );
    let replayed = corpus.catch_up(&mut reopened, batched_bounds(batch, 2), |_| {});
    assert!(
        replayed.iter().map(|report| report.replayed).sum::<usize>() >= 8,
        "the repeated scan and the replayed page answer from receipts: {replayed:?}"
    );
    assert!(!corpus.live_objects().contains("r4"));
    assert_eq!(corpus.inventory(), ledger(&seeds));
    assert!(corpus.checkpoint() > caught_up);
}

/// A budget exhausted partway through a scan page or a change page stops at a decision or commit boundary, keeps every completed effect, acknowledges every fully applied commit, and leaves the rest to the next slice without republishing.
#[test]
fn an_exhausted_budget_stops_between_decisions_and_commits_and_keeps_completed_work() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    let seeds = [
        memory("x1", "One."),
        memory("x2", "Two."),
        memory("x3", "Three."),
    ];
    for seed in seeds {
        corpus.decide(seed);
    }
    let mut progress = ClaimProgress::default();
    corpus.start(&mut progress, slice_bounds(8));
    let report = corpus.faulted_slice(
        &mut progress,
        slice_bounds(8),
        EpisodeFault::ExhaustBudgetAfter(1),
    );
    assert!(
        matches!(report.end, MaterializationEnd::Exhausted),
        "{report:?}"
    );
    assert_eq!(report.bootstrapped, 1);
    assert!(report.advanced());
    assert_eq!(progress, scanning(Some("x1".to_string()), true));
    assert_eq!(corpus.inventory(), ledger(&seeds[..1]));
    let reports = corpus.catch_up(&mut progress, slice_bounds(8), |_| {});
    assert_eq!(
        reports.iter().map(|report| report.replayed).sum::<usize>(),
        0,
        "the next scan page starts after the completed decision"
    );
    assert_eq!(corpus.inventory(), ledger(&seeds));

    let more = [memory("x4", "Four."), memory("x5", "Five.")];
    for seed in more {
        corpus.decide(seed);
    }
    let before = corpus.checkpoint().unwrap();
    let report = corpus.faulted_slice(
        &mut progress,
        slice_bounds(8),
        EpisodeFault::ExhaustBudgetAfter(1),
    );
    assert!(
        matches!(report.end, MaterializationEnd::Exhausted),
        "{report:?}"
    );
    assert_eq!(report.commits_consumed, 1);
    let first = report.acknowledged_through;
    assert!(first > before, "the applied commit is acknowledged");
    assert_eq!(corpus.checkpoint(), Some(first));
    assert_eq!(corpus.inventory(), {
        let mut expected = ledger(&seeds);
        expected.extend(ledger(&more[..1]));
        expected
    });
    let reports = corpus.catch_up(&mut progress, slice_bounds(8), |_| {});
    assert_eq!(
        reports.iter().map(|report| report.replayed).sum::<usize>(),
        0,
        "the applied commit is not replayed"
    );
    let mut expected = ledger(&seeds);
    expected.extend(ledger(&more));
    assert_eq!(corpus.inventory(), expected);

    // A lost acknowledgement reply on the slice path is reconciled from the durable checkpoint.
    corpus.decide(memory("x6", "Six."));
    let prior = corpus.checkpoint().unwrap();
    let lost = corpus.faulted_slice(
        &mut progress,
        slice_bounds(8),
        EpisodeFault::LoseAcknowledgementReply,
    );
    assert!(
        matches!(lost.end, MaterializationEnd::ReachedTarget),
        "{lost:?}"
    );
    assert!(lost.acknowledged_through > prior);
    assert_eq!(corpus.checkpoint(), Some(lost.acknowledged_through));
    assert!(corpus.live_objects().contains("x6"));
    corpus.decide(memory("x7", "Seven."));
    let held = corpus.checkpoint();
    let failed = corpus.faulted_slice(
        &mut progress,
        slice_bounds(8),
        EpisodeFault::FailAcknowledgement,
    );
    assert!(
        matches!(
            failed.end,
            MaterializationEnd::Blocked(ClaimBlocked::AcknowledgementUnresolved { .. })
        ),
        "{failed:?}"
    );
    assert_eq!(
        corpus.checkpoint(),
        held,
        "a failed acknowledgement moves nothing"
    );
}

/// Who reads a decision is read from its scope's stored terms, never from the scope's id: a scan and a change page
/// leave out a decision under a scope with an `entity` term, whatever the scope is called, and publish one whose
/// project alone reads it under an id that looks like a principal's. What a build without the exclusion published of a
/// decision that is still live leaves the inventory at the first reconciliation, and its neighbour's stays.
#[test]
fn a_decision_that_one_principal_alone_reads_is_left_out_by_its_scopes_terms() {
    const PRIVATE: &str = "a-scope-by-another-name";
    const LOOKALIKE: &str = "project:a:principal:nobody";
    const DAMAGED: &str = "a-scope-that-does-not-load";
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    let term = |dimension: Dimension, value: &str| ScopeTermSpec {
        dimension: dimension.as_str().to_string(),
        operator: "exact".to_string(),
        exact_value: Some(value.to_string()),
        ..ScopeTermSpec::default()
    };
    let project = term(Dimension::Project, PROJECT);
    let hers = term(Dimension::Entity, "principal:hers");
    let scopes = [
        (PRIVATE, vec![project.clone(), hers.clone()]),
        (DAMAGED, vec![project.clone(), hers]),
        (LOOKALIKE, vec![project]),
    ];
    // Artifact ingestion takes no domain id longer than 1,024 bytes, so a decision of this domain is never published.
    let long: &'static str = Box::leak("d".repeat(1025).into_boxed_str());
    let domain = DomainSpec {
        domain_id: long.to_string(),
        object_id: "long-domain-object".to_string(),
        name: "A domain with a long id".to_string(),
        source_kind: "fixture".to_string(),
        source_id: "long-domain".to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    };
    let laid = corpus.kernel.commit(intent("scopes"), |envelope| {
        envelope.insert_domain(domain)?;
        for (id, terms) in scopes {
            envelope.insert_scope(ScopeSpec {
                scope_id: id.to_string(),
                object_id: id.to_string(),
                source_id: id.to_string(),
                domain_id: MEMORY.to_string(),
                source_kind: "kernel_route".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
                terms,
            })?;
        }
        Ok(String::new())
    });
    laid.unwrap();
    let decide = |seed: Seed<'_>, scope: &str| {
        let spec = DecisionSpec {
            scope_id: Some(scope.to_string()),
            ..seed.spec()
        };
        let written = corpus.kernel.commit(intent(seed.object), |envelope| {
            envelope.insert_decision(spec)?;
            envelope.record_admission(admission(seed.object))?;
            Ok(String::new())
        });
        written.unwrap();
    };
    decide(memory("k0", "Kept by the scan."), LOOKALIKE);
    decide(memory("k1", "Kept one."), LOOKALIKE);
    decide(memory("p1", "Hers one."), PRIVATE);
    decide(memory("d1", "Hers, damaged."), DAMAGED);
    let damaged = Connection::open(dir.path().join("kernel/kernel.sqlite")).unwrap();
    let damage = "UPDATE scope_term SET set_values=x'' WHERE scope_id=?1 AND dimension='entity'";
    assert_eq!(damaged.execute(damage, [DAMAGED]).unwrap(), 1);

    // An earlier build published two of them.
    let tip = corpus.kernel.tip().unwrap();
    let published = ["k1", "p1"].map(|object| {
        let ids = [object.to_string()];
        let state = corpus.kernel.object_states(&ids).unwrap().1.remove(0);
        let subject = ClaimSubject::from_object(&state.unwrap().object).unwrap();
        let decision = corpus.kernel.decisions_for_objects_as_of(&ids, tip);
        let decision = decision.unwrap().remove(0);
        let publisher = SourcePublisher {
            kernel: &corpus.kernel,
            domain_id: MEMORY,
            scope_id: decision.scope_id.as_deref(),
            egress: ProviderEgress::LocalOnly,
            sensitivity: Sensitivity::Normal,
        };
        let units = claim_units(&subject, &decision).unwrap().units;
        for unit in &units {
            publisher.publish(unit, NOW).unwrap();
        }
        occurrence_ids(&units)
    });
    let hold = corpus.capture();
    let (projection, _) = corpus.bootstrap(dir.path(), &hold);
    // How many occurrences of each the projection serves.
    let served = || {
        let live: BTreeSet<_> = live_rows(dir.path()).into_iter().map(|row| row.1).collect();
        [0, 1].map(|at| published[at].intersection(&live).count())
    };
    let all = published.each_ref().map(BTreeSet::len);
    assert_eq!((served(), all[1] > 1), (all, true));
    let live = |objects: &[&str]| objects.iter().map(ToString::to_string).collect();
    assert_eq!(corpus.live_objects(), live(&["k1", "p1"]));

    let mut progress = ClaimProgress::default();
    let mut reports = corpus.catch_up(&mut progress, slice_bounds(8), |_| {});
    assert_eq!(corpus.live_objects(), live(&["k0", "k1"]));
    // The projection takes the retirement with its next batch. The decision itself stays live, and is read by its
    // principal and by no reader of the project alone.
    let through = corpus.kernel.tip().unwrap();
    (corpus.kernel)
        .extend_source_hold(&corpus.binding(), &hold.hold_id, through, hold_admission())
        .unwrap();
    let delta = corpus.export_window(&hold, ExportWindow::CatchUp { through });
    corpus.apply(&projection, &hold, &delta, through);
    assert_eq!(served(), [all[0], 0]);
    let everyone = ProjectScope::new(PROJECT).unwrap();
    let hers = everyone.clone().with_entity("principal:hers");
    for (reader, reads) in [
        (everyone, EligibilityVerdict::WrongScope),
        (hers, EligibilityVerdict::Ok),
    ] {
        let asked = [("k1", 1), ("p1", 1)].map(|(id, source_revision)| EligibilityCandidate {
            object_id: id.to_string(),
            source_revision,
            artifact_digest: None,
        });
        let judged = (corpus.kernel).judge_eligibility(&reader, ArtifactDestination::Local, &asked);
        assert_eq!(judged.unwrap().verdicts, [EligibilityVerdict::Ok, reads]);
    }
    decide(memory("k2", "Kept two."), LOOKALIKE);
    decide(memory("p2", "Hers two."), PRIVATE);
    reports.extend(corpus.catch_up(&mut progress, slice_bounds(8), |_| {}));
    let mut restarted = ClaimProgress::default();
    corpus.catch_up(&mut restarted, slice_bounds(8), |_| {});
    assert_eq!(corpus.live_objects(), live(&["k0", "k1", "k2"]));
    // A batch that the kernel refuses is applied one decision at a time, and hers is left out there too. The two
    // commits make one page and one batch, and the refusal is of the decision beside hers.
    let refused = Seed::scoped("long", long, "PROJECT_RULES", 1, "Refused.", "");
    decide(refused, LOOKALIKE);
    decide(memory("p3", "Hers three."), PRIVATE);
    reports.extend(corpus.catch_up(&mut progress, batched_bounds(64, 8), |_| {}));
    assert_eq!(corpus.live_objects(), live(&["k0", "k1", "k2"]));
    let left_out = |reason: ClaimExclusion| -> BTreeSet<String> {
        let excluded = reports.iter().flat_map(|report| &report.exclusions);
        let excluded = excluded.filter(|(_, exclusion)| *exclusion == reason);
        excluded.map(|(object, _)| object.clone()).collect()
    };
    assert_eq!(
        left_out(ClaimExclusion::OnePrincipal),
        live(&["p1", "p2", "p3"])
    );
    assert_eq!(left_out(ClaimExclusion::Unscoped), live(&["d1"]));
    let refused = ClaimExclusion::PublicationRefused(Representation::DecisionSummary);
    assert_eq!(left_out(refused), live(&["long"]));
}

#[test]
fn a_slice_reads_through_the_free_reader_while_another_is_held() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    let seeds = [memory("h1", "One."), memory("h2", "Two.")];
    for seed in seeds {
        corpus.decide(seed);
    }
    let mut progress = ClaimProgress::default();
    corpus.start(&mut progress, slice_bounds(8));
    corpus.catch_up(&mut progress, slice_bounds(8), |_| {});
    assert_eq!(progress, ClaimProgress::Changes);
    let revisions = [
        revised("h1b", "One, revised."),
        revised("h2b", "Two, revised."),
    ];
    corpus.correct("h1", revisions[0]);
    corpus.correct("h2", revisions[1]);

    // A slice that waits on the held reader includes the remaining hold time in elapsed.
    let hold = Duration::from_secs(5);
    let held = std::sync::Barrier::new(2);
    let elapsed = std::thread::scope(|scope| {
        scope.spawn(|| {
            corpus
                .kernel
                .preview(Instant::now() + Duration::from_secs(30), |_| {
                    held.wait();
                    std::thread::sleep(hold);
                    Ok(())
                })
                .unwrap();
        });
        held.wait();
        let started = Instant::now();
        let report = corpus.slice(&mut progress, slice_bounds(8));
        assert_eq!(report.commits_consumed, 2, "{report:?}");
        started.elapsed()
    });
    assert!(
        elapsed < hold,
        "a slice waited {elapsed:?} on a held reader while the other was free"
    );
    assert_eq!(corpus.inventory(), ledger(&revisions));
}

/// A cancelled budget moves nothing; excluded decisions are reported with their exclusion; a decision of another project publishes under that project's own scope; a lost history boundary blocks without acknowledging past it, every time.
#[test]
fn cancellation_exclusions_and_missing_history_are_reported_not_completed() {
    // Per-item commits and whole-page batches reach the same state.
    for batch in [1, 64] {
        cancellation_exclusions_and_missing_history_are_reported_not_completed_at(batch);
    }
}

fn cancellation_exclusions_and_missing_history_are_reported_not_completed_at(batch: usize) {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    const FOREIGN: &str = "project:foreign";
    corpus
        .kernel
        .commit(intent("foreign-scope"), |envelope| {
            envelope.insert_scope(ScopeSpec {
                scope_id: FOREIGN.to_string(),
                object_id: FOREIGN.to_string(),
                source_id: FOREIGN.to_string(),
                domain_id: MEMORY.to_string(),
                source_kind: "kernel_route".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
                terms: vec![ScopeTermSpec {
                    dimension: Dimension::Project.as_str().to_string(),
                    operator: "exact".to_string(),
                    exact_value: Some("f".repeat(64)),
                    ..ScopeTermSpec::default()
                }],
            })?;
            Ok(String::new())
        })
        .unwrap();
    let kept = memory("kept", "Kept.");
    let unscoped = Seed {
        scoped: false,
        ..memory("unscoped", "No project.")
    };
    let note = Seed::scoped("note", OTHER, "PROJECT_RULES", 1, "Elsewhere.", "");
    let malformed = memory("bad\tid", "Malformed identity.");
    for seed in [kept, unscoped, note, malformed] {
        corpus.decide(seed);
    }
    let mut foreign = memory("foreign", "Another project's memory.").spec();
    foreign.scope_id = Some(FOREIGN.to_string());
    corpus
        .kernel
        .commit(intent("foreign-decision"), |envelope| {
            envelope.insert_decision(foreign.clone())?;
            envelope.record_admission(admission("foreign"))?;
            Ok(String::new())
        })
        .unwrap();

    let cancelled = EvalBudget::unbounded();
    cancelled.cancel();
    let mut progress = scanning(None, false);
    ClaimMaterializer::register(&corpus.kernel, NOW).unwrap();
    let report = corpus
        .materializer()
        .run_slice(&mut progress, batched_bounds(batch, 8), &cancelled, NOW)
        .unwrap();
    assert!(
        matches!(report.end, MaterializationEnd::Exhausted),
        "{report:?}"
    );
    assert!(!report.advanced());
    assert_eq!(
        progress,
        scanning(None, true),
        "the cursor stays put and the next slice is a change page"
    );
    assert!(corpus.inventory().is_empty());

    let reports = corpus.catch_up(&mut progress, batched_bounds(batch, 8), |_| {});
    let named =
        |object: &str, exclusion: ClaimExclusion| (object.to_string(), format!("{exclusion:?}"));
    let exclusions: BTreeSet<(String, String)> = reports
        .iter()
        .flat_map(|report| report.exclusions.iter())
        .map(|(object, exclusion)| named(object, *exclusion))
        .collect();
    let mut expected_exclusions = BTreeSet::new();
    for seed in [kept, unscoped, note] {
        for exclusion in seed.ledger().1 {
            expected_exclusions.insert(named(seed.object, exclusion));
        }
    }
    expected_exclusions.insert(named("bad\tid", ClaimExclusion::MalformedIdentity));
    expected_exclusions.insert(named(
        "foreign",
        ClaimExclusion::EmptyRepresentation(Representation::Rationale),
    ));
    assert_eq!(exclusions, expected_exclusions);
    let foreign_rows: Vec<_> = corpus
        .inventory()
        .into_iter()
        .filter(|row| row.object_id == "foreign")
        .collect();
    assert!(!foreign_rows.is_empty());
    assert!(
        foreign_rows
            .iter()
            .all(|row| row.scope_id.as_deref() == Some(FOREIGN)),
        "a foreign project's memory keeps its own scope: {foreign_rows:?}"
    );
    assert_eq!(
        corpus.live_objects(),
        BTreeSet::from([
            "foreign".to_string(),
            "kept".to_string(),
            "note".to_string()
        ])
    );

    corpus.decide(memory("late", "Late."));
    let late = corpus.kernel.tip().unwrap();
    let deleted = Connection::open(corpus.root.join("kernel/kernel.sqlite"))
        .unwrap()
        .execute("DELETE FROM outbox WHERE commit_seq=?1", [late])
        .unwrap();
    assert!(deleted > 0);
    let held = corpus.checkpoint();
    for _ in 0..2 {
        let report = corpus.slice(&mut progress, batched_bounds(batch, 8));
        assert!(
            matches!(&report.end, MaterializationEnd::Blocked(ClaimBlocked::Stream(blocked))
                if format!("{blocked:?}").contains("MissingHistory")),
            "{report:?}"
        );
        assert_eq!(
            corpus.checkpoint(),
            held,
            "no acknowledgement passes the gap"
        );
    }
    assert!(!corpus.live_objects().contains("late"));
}

/// A consumer removed after a registration is registered again by the next slice, however many times it was removed, and the scan republishes from receipts. A retirement committed while the consumer was absent is reconciled from the live inventory rather than replayed, so its descriptors do not outlive it.
#[test]
fn a_removed_consumer_is_registered_again_and_the_scan_resumes() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    let seeds = [memory("q1", "One."), memory("q2", "Two.")];
    for seed in seeds {
        corpus.decide(seed);
    }
    let mut progress = ClaimProgress::default();
    corpus.catch_up(&mut progress, slice_bounds(8), |_| {});
    assert_eq!(corpus.inventory(), ledger(&seeds));
    let deregister = |key: &str| {
        corpus
            .kernel
            .commit(intent(key), |envelope| {
                envelope.deregister_outbox_consumer(CLAIM_CONSUMER, NOW)?;
                Ok(String::new())
            })
            .unwrap();
        assert_eq!(corpus.checkpoint(), None);
    };
    deregister("deregister");
    let refused = corpus.slice(&mut progress, slice_bounds(8));
    assert!(
        matches!(
            refused.end,
            MaterializationEnd::Blocked(ClaimBlocked::UnknownConsumer)
        ),
        "{refused:?}"
    );
    assert_eq!(progress, ClaimProgress::Unregistered);
    corpus.decide(memory("q3", "Three."));
    corpus.catch_up(&mut progress, slice_bounds(8), |_| {});
    assert!(corpus.checkpoint().is_some());
    assert_eq!(
        corpus.inventory(),
        ledger(&[seeds[0], seeds[1], memory("q3", "Three.")])
    );

    deregister("deregister-again");
    corpus.retire("q1");
    let mut restarted = ClaimProgress::default();
    corpus.catch_up(&mut restarted, slice_bounds(8), |_| {});
    assert!(corpus.checkpoint().is_some());
    assert_eq!(
        corpus.inventory(),
        ledger(&[seeds[1], memory("q3", "Three.")])
    );
}

#[test]
fn a_failing_scan_read_still_lets_change_pages_advance_the_checkpoint() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    corpus.decide(memory("p1", "One."));
    let mut progress = ClaimProgress::default();
    corpus.start(&mut progress, slice_bounds(8));
    assert_eq!(progress, scanning(None, false));
    Connection::open(corpus.root.join("kernel/kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE decisions SET decision_payload=X'7b' WHERE object_id='p1'",
            [],
        )
        .unwrap();
    corpus.decide(memory("p2", "Two."));
    let decided = corpus.kernel.tip().unwrap();

    let mut failures = 0;
    for _ in 0..4 {
        match corpus.materializer().run_slice(
            &mut progress,
            slice_bounds(8),
            &EvalBudget::unbounded(),
            NOW,
        ) {
            Ok(_) => {}
            Err(error) => {
                assert_eq!(error, KernelError::CorruptCanonicalRow);
                failures += 1;
            }
        }
    }
    assert_eq!(
        failures, 2,
        "every other slice retries the failing scan page"
    );
    assert!(
        matches!(progress, ClaimProgress::Bootstrap { after: None, .. }),
        "the scan cursor stays before the failing page: {progress:?}"
    );
    assert!(
        corpus.checkpoint() >= Some(decided),
        "change pages ran between the failing scan pages"
    );
    assert!(corpus.live_objects().contains("p2"));
}

#[test]
fn a_fold_into_a_survivor_ahead_of_the_scan_never_serves_both_revisions() {
    // Per-item commits and whole-page batches reach the same state.
    for batch in [1, 64] {
        a_fold_into_a_survivor_ahead_of_the_scan_never_serves_both_revisions_at(batch);
    }
}

fn a_fold_into_a_survivor_ahead_of_the_scan_never_serves_both_revisions_at(batch: usize) {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    let survivor = revised("b", "Beta folds Alpha.");
    // `b` shares `a`'s source lineage so correcting `a` with `survivor_spec` folds `a` into the existing `b`.
    let survivor_spec = DecisionSpec {
        source_id: "a-lineage".to_string(),
        ..survivor.spec()
    };
    corpus.decide(memory("a", "Alpha."));
    corpus
        .kernel
        .commit(intent("decide:b"), |envelope| {
            envelope.insert_decision(survivor_spec.clone())?;
            envelope.record_admission(admission("b"))?;
            Ok(String::new())
        })
        .unwrap();
    let mut progress = ClaimProgress::default();
    corpus.start(&mut progress, batched_bounds(batch, 1));
    corpus.slice(&mut progress, batched_bounds(batch, 1));
    assert_eq!(corpus.live_objects(), BTreeSet::from(["a".to_string()]));

    corpus
        .kernel
        .commit(intent("fold:a:b"), |envelope| {
            envelope.correct_decision("a", survivor_spec.clone())?;
            Ok(String::new())
        })
        .unwrap();
    corpus.catch_up(&mut progress, batched_bounds(batch, 1), |corpus| {
        let live = corpus.live_objects();
        assert!(
            !(live.contains("a") && live.contains("b")),
            "the predecessor is live beside its survivor: {live:?}"
        );
    });
    assert_eq!(corpus.inventory(), ledger(&[survivor]));
}

#[test]
fn a_permanently_refused_publication_is_excluded_and_the_checkpoint_moves_past_it() {
    // Per-item commits and whole-page batches reach the same state.
    for batch in [1, 64] {
        a_permanently_refused_publication_is_excluded_and_the_checkpoint_moves_past_it_at(batch);
    }
}

fn a_permanently_refused_publication_is_excluded_and_the_checkpoint_moves_past_it_at(batch: usize) {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    // Artifact ingestion refuses a domain id longer than 1,024 bytes, which the decision write accepts.
    let long_domain = "d".repeat(1025);
    corpus
        .kernel
        .commit(intent("long-domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: long_domain.clone(),
                object_id: "long-domain-object".to_string(),
                name: "A domain with a long id".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "long-domain".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    let decide_long = |object: &str| {
        let spec = DecisionSpec {
            domain_id: long_domain.clone(),
            ..Seed::scoped("placeholder", OTHER, "PROJECT_RULES", 1, "Refused.", "").spec()
        };
        let spec = DecisionSpec {
            decision_id: format!("{object}-decision"),
            object_id: object.to_string(),
            source_id: format!("{object}-lineage"),
            ..spec
        };
        corpus
            .kernel
            .commit(intent(&format!("decide:{object}")), |envelope| {
                envelope.insert_decision(spec.clone())?;
                envelope.record_admission(admission(object))?;
                Ok(String::new())
            })
            .unwrap();
    };
    decide_long("long-before");
    corpus.decide(memory("kept-before", "Kept before."));
    let mut progress = ClaimProgress::default();
    corpus.slice(&mut progress, batched_bounds(batch, 8));
    decide_long("long-after");
    corpus.decide(memory("kept-after", "Kept after."));

    let reports = corpus.catch_up(&mut progress, batched_bounds(batch, 8), |_| {});
    let refused: BTreeSet<String> = reports
        .iter()
        .flat_map(|report| report.exclusions.iter())
        .filter(|(_, exclusion)| {
            *exclusion == ClaimExclusion::PublicationRefused(Representation::DecisionSummary)
        })
        .map(|(object, _)| object.clone())
        .collect();
    assert_eq!(
        refused,
        BTreeSet::from(["long-after".to_string(), "long-before".to_string()])
    );
    assert_eq!(
        corpus.inventory(),
        ledger(&[
            memory("kept-after", "Kept after."),
            memory("kept-before", "Kept before.")
        ])
    );
    assert_eq!(corpus.checkpoint(), Some(corpus.kernel.tip().unwrap()));
}

#[test]
fn a_released_consumer_catches_up_first_and_the_next_start_rebuilds_from_the_inventory() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    let seeds = [memory("s1", "One."), memory("s2", "Two.")];
    for seed in seeds {
        corpus.decide(seed);
    }
    let mut progress = ClaimProgress::default();
    let mut materializer = corpus.materializer();
    assert!(
        !materializer
            .release(
                &mut progress,
                slice_bounds(8),
                &EvalBudget::unbounded(),
                NOW
            )
            .unwrap(),
        "an unregistered runner has nothing to release"
    );
    corpus.catch_up(&mut progress, slice_bounds(8), |_| {});
    corpus.decide(memory("s3", "Three."));

    // Release applies the backlog before removing the consumer.
    assert!(
        materializer
            .release(
                &mut progress,
                slice_bounds(8),
                &EvalBudget::unbounded(),
                NOW
            )
            .unwrap()
    );
    assert_eq!(progress, ClaimProgress::Unregistered);
    assert_eq!(corpus.checkpoint(), None);
    assert!(corpus.live_objects().contains("s3"));

    corpus.retire("s1");
    corpus.decide(memory("s4", "Four."));
    corpus.catch_up(&mut progress, slice_bounds(8), |_| {});
    assert_eq!(
        corpus.inventory(),
        ledger(&[seeds[1], memory("s3", "Three."), memory("s4", "Four.")])
    );
}

/// The kernel commits that created and invalidated each descriptor `seed` could publish, in representation order; `None` for a representation it has no descriptor for.
fn descriptor_commits(corpus: &Corpus, seed: Seed<'_>) -> Vec<(i64, Option<i64>)> {
    let db = corpus.kernel_db();
    seed.ledger()
        .0
        .iter()
        .map(|expected| {
            let encoded = encode_preserving_span(&Occurrence {
                class: expected.class,
                identity: &[(expected.field, &expected.object_id)],
                revision: &expected.revision.to_string(),
                representation: expected.representation,
                span: None,
            })
            .unwrap();
            let object_id =
                kernel::descriptor_object_id(&encoded.lineage_id, &expected.revision.to_string());
            db.query_row(
                "SELECT created_commit_seq,invalidated_commit_seq FROM object_registry WHERE object_id=?1",
                [object_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap()
        })
        .collect()
}

/// A whole scan page publishes in one kernel commit, and a change page applies its commits together until one touches a decision an earlier commit of the batch touched; that commit starts the next batch, so a decision published and retired in one page is retired after the commit that published it.
#[test]
fn a_page_applies_in_one_commit_until_a_change_touches_a_decision_already_in_the_batch() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed_kernel();
    let seeds = [
        memory("p1", "One."),
        memory("p2", "Two."),
        memory("p3", "Three."),
    ];
    for seed in seeds {
        corpus.decide(seed);
    }
    let bounds = ClaimSliceBounds {
        commits: CommitPageBounds {
            max_commits: NonZeroUsize::new(8).unwrap(),
            ..bounds()
        },
        ..batched_bounds(64, 8)
    };
    let mut progress = ClaimProgress::default();
    corpus.start(&mut progress, bounds);
    let tip = corpus.kernel.tip().unwrap();
    let scan = corpus.slice(&mut progress, bounds);
    assert_eq!((scan.bootstrapped, scan.published), (3, 6), "{scan:?}");
    assert_eq!(
        corpus.kernel.tip().unwrap(),
        tip + 1,
        "the page is one commit"
    );
    let page_commit = tip + 1;
    for seed in seeds {
        assert!(
            descriptor_commits(&corpus, seed)
                .iter()
                .all(|commits| *commits == (page_commit, None))
        );
    }
    corpus.catch_up(&mut progress, bounds, |_| {});
    assert_eq!(corpus.checkpoint(), Some(corpus.kernel.tip().unwrap()));

    let inserted = memory("q1", "Inserted, then retired.");
    let kept = memory("q2", "Kept.");
    corpus.decide(inserted);
    corpus.retire("q1");
    corpus.decide(kept);
    let tip = corpus.kernel.tip().unwrap();
    let changes = corpus.slice(&mut progress, bounds);
    assert!(
        matches!(changes.end, MaterializationEnd::ReachedTarget),
        "{changes:?}"
    );
    assert_eq!(
        (changes.commits_consumed, changes.published, changes.retired),
        (3, 4, 2),
        "{changes:?}"
    );
    // The insert commits alone; the retirement and the unrelated insert commit together after it.
    assert_eq!(corpus.kernel.tip().unwrap(), tip + 2);
    assert!(
        descriptor_commits(&corpus, inserted)
            .iter()
            .all(|commits| *commits == (tip + 1, Some(tip + 2)))
    );
    assert!(
        descriptor_commits(&corpus, kept)
            .iter()
            .all(|commits| *commits == (tip + 2, None))
    );
    assert_eq!(corpus.checkpoint(), Some(tip), "{changes:?}");
    let settled = corpus.catch_up(&mut progress, bounds, |_| {});
    assert_eq!(
        settled.iter().map(|report| report.published).sum::<usize>(),
        0,
        "the batches' own commits change no decision"
    );
    assert_eq!(corpus.checkpoint(), Some(corpus.kernel.tip().unwrap()));
    let mut expected = ledger(&seeds);
    expected.extend(ledger(&[kept]));
    assert_eq!(corpus.inventory(), expected);
}

/// The selected-claims judgement reads facts for a permitted object or a required occurrence, and lists only the selected occurrences of each object it reads.
#[test]
fn a_selected_judgement_reads_permitted_objects_and_only_their_selected_occurrences() {
    let dir = tempfile::tempdir().unwrap();
    let (corpus, _projection, batch, _) = one_decision_validated(dir.path());
    let row = &batch.candidates[0].row;
    let candidate = EligibilityCandidate {
        object_id: row.object_id.clone(),
        source_revision: row.revision,
        artifact_digest: Some(row.artifact_digest.clone()),
    };
    let judge = |project: &str, required: bool| {
        corpus
            .kernel
            .judge_surface_eligibility_with_selected_claims(
                &ProjectScope::new(project).unwrap(),
                ArtifactDestination::Local,
                Surface::ExplicitSearch,
                std::slice::from_ref(&candidate),
                &[kernel::SelectedOccurrence {
                    object_id: &row.object_id,
                    class: row.class,
                    representation: &row.representation,
                    required,
                }],
                candidate_bounds().facts,
                batch.incarnation,
                &EvalBudget::unbounded(),
            )
            .unwrap()
    };
    let permitted = judge(PROJECT, false);
    assert!(permitted.batch.verdicts[0].permits());
    let [claim] = permitted.claims.as_slice() else {
        panic!("{:?}", permitted.claims);
    };
    let listed: Vec<&str> = claim
        .occurrences
        .iter()
        .map(|occurrence| occurrence.occurrence_id.as_str())
        .collect();
    assert_eq!(listed, [row.occurrence_id.as_str()]);
    let full = batch.claim(&batch.candidates[0]).unwrap();
    assert_eq!(full.occurrences.len(), batch.candidates.len());
    assert_eq!(
        (
            &claim.object,
            &claim.decision,
            &claim.served,
            &claim.causality
        ),
        (&full.object, &full.decision, &full.served, &full.causality)
    );

    let foreign = "b".repeat(64);
    let denied = judge(&foreign, false);
    assert!(!denied.batch.verdicts[0].permits());
    assert!(denied.claims.is_empty() && denied.missing.is_empty());
    let required = judge(&foreign, true);
    assert_eq!(required.claims.len(), 1);
    assert_eq!(required.claims[0].occurrences.len(), 1);
}

/// Both judgements for one project carry the summary of a rejected approach that they permit, from either form of stored payload, and of no other decision. For a project that they deny, the facts are read and the text is not: a payload that does not decode, or that is longer than a commit stores, is corruption where it is read.
#[test]
fn a_judgement_reads_no_rejected_approachs_text_for_a_project_it_denies() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    corpus.decide(Seed::scoped(
        "approach",
        MEMORY,
        "REJECTED_APPROACH",
        1,
        "Trigger: t",
        "",
    ));
    let incarnation = corpus
        .kernel
        .capture_commit_read_target()
        .unwrap()
        .incarnation;
    corpus.decide(Seed::scoped(
        "rule",
        MEMORY,
        "PROJECT_RULES",
        1,
        CONTRACT,
        "",
    ));
    let judge = |project: &str, object: &str, selected: bool| {
        let candidate = EligibilityCandidate {
            object_id: object.to_string(),
            source_revision: 1,
            artifact_digest: None,
        };
        let project = ProjectScope::new(project).unwrap();
        let (local, search) = (ArtifactDestination::Local, Surface::ExplicitSearch);
        let candidates = std::slice::from_ref(&candidate);
        let (bounds, budget) = (candidate_bounds().facts, EvalBudget::unbounded());
        let judged = if selected {
            let occurrence = kernel::SelectedOccurrence {
                object_id: object,
                class: OccurrenceClass::CanonicalClaims,
                representation: "decision_summary",
                required: true,
            };
            corpus
                .kernel
                .judge_surface_eligibility_with_selected_claims(
                    &project,
                    local,
                    search,
                    candidates,
                    &[occurrence],
                    bounds,
                    incarnation,
                    &budget,
                )
        } else {
            corpus.kernel.judge_surface_eligibility_with_claims(
                &project,
                local,
                search,
                candidates,
                &[object.to_string()],
                bounds,
                incarnation,
                &budget,
            )
        };
        judged.map(|judged| {
            let [claim] = judged.claims.as_slice() else {
                panic!("{:?}", judged.claims);
            };
            (
                judged.batch.verdicts[0].permits(),
                claim.rejected_approach_summary.clone(),
            )
        })
    };
    let store = |payload: &str| {
        Connection::open(corpus.root.join("kernel/kernel.sqlite"))
            .unwrap()
            .execute(
                "UPDATE decisions SET decision_payload=CAST(?1 AS BLOB)",
                [payload],
            )
            .unwrap();
    };
    let foreign = "b".repeat(64);
    let longer = format!(r#"["Trigger: t","{}"]"#, "b".repeat(16 << 20));
    let summary = Some("Trigger: t".to_string());
    for (payload, carried) in [
        (
            r#"{"summary":"Trigger: t","rationale":""}"#,
            Some(summary.clone()),
        ),
        (r#"["Trigger: t",""]"#, Some(summary)),
        ("{}", None),
        (&longer, None),
    ] {
        store(payload);
        for selected in [true, false] {
            let own = judge(PROJECT, "approach", selected);
            let corrupt = kernel::ClaimFactsError::Kernel(KernelError::CorruptCanonicalRow);
            let expected = carried.clone().map(|summary| (true, summary));
            assert_eq!(own, expected.ok_or(corrupt));
            assert_eq!(judge(PROJECT, "rule", selected).unwrap(), (true, None));
            assert_eq!(
                judge(&foreign, "approach", selected).unwrap(),
                (false, None)
            );
        }
    }
}

/// The ledger rows a snapshot export names, with each descriptor's scope as the registry held it when the export ran.
fn exported_ledger(corpus: &Corpus, rows: &[SourceRow]) -> BTreeSet<Expected> {
    let ids: Vec<String> = rows.iter().map(|row| row.object_id.clone()).collect();
    let states = corpus.kernel.object_states(&ids).unwrap().1;
    rows.iter()
        .zip(states)
        .filter(|(row, _)| row.invalidated_commit_seq.is_none())
        .map(|(row, state)| {
            let (field, object_id) = row.detail.identity[0].clone();
            Expected {
                class: OccurrenceClass::from_code(&row.detail.class)
                    .unwrap()
                    .code(),
                field: match field.as_str() {
                    "object_id" => "object_id",
                    "decision_object_id" => "decision_object_id",
                    other => panic!("unexpected identity field {other}"),
                },
                object_id,
                revision: row.revision,
                representation: match row.detail.representation.as_str() {
                    "decision_summary" => "decision_summary",
                    "rationale" => "rationale",
                    "summary" => "summary",
                    other => panic!("unexpected representation {other}"),
                },
                text: row.text.clone().unwrap(),
                domain_id: row.domain_id.clone(),
                scope_id: state.unwrap().scope_id,
            }
        })
        .collect()
}

/// A1: at one protected snapshot S, the exported claim rows equal the ledger the seeds predict, field by field, and every row was created at or before S. Writes committed after S, a correction, a retirement, a quarantine, and a new decision, all materialized, leave the export at S byte-identical. Once the hold is released, S can no longer be read, and the export refuses rather than returning a partial page.
#[test]
fn the_export_at_a_held_snapshot_matches_the_ledger_and_ignores_later_writes() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let rule = Seed::scoped("rule", MEMORY, "PROJECT_RULES", 1, CONTRACT, "Relied on.");
    let retired = Seed::scoped("retired", MEMORY, "PROJECT_RULES", 1, "Shelve it.", "");
    let quiet = Seed::scoped("quiet", MEMORY, "PROJECT_RULES", 1, "Keep quiet.", "");
    for seed in [rule, retired, quiet] {
        corpus.decide(seed);
    }
    corpus.materialize();
    let hold = corpus.capture();
    let at_s = corpus.export_window(&hold, ExportWindow::Snapshot);
    assert!(
        at_s.iter().all(|row| row.invalidated_commit_seq.is_none()),
        "every row at S is live at S"
    );
    assert_eq!(
        exported_ledger(&corpus, &at_s),
        ledger(&[rule, retired, quiet])
    );
    let snapshot = hold.snapshot;
    assert!(
        at_s.iter().all(|row| row.created_commit_seq <= snapshot),
        "every row exported at S was created at or before S"
    );

    let successor = Seed::scoped(
        "rule-v2",
        MEMORY,
        "PROJECT_RULES",
        2,
        CONTRACT,
        "Relied on.",
    );
    corpus.correct("rule", successor);
    corpus.retire("retired");
    corpus
        .kernel
        .commit(intent("quarantine:quiet"), |envelope| {
            let mut request = admission("quiet");
            request.event.kind = EventKind::Quarantine;
            envelope.record_admission(request)?;
            Ok(String::new())
        })
        .unwrap();
    corpus.decide(memory("late", "Arrived later."));
    corpus.materialize();
    assert!(corpus.kernel.tip().unwrap() > snapshot);
    assert_eq!(
        corpus.export_window(&hold, ExportWindow::Snapshot),
        at_s,
        "the export at S is unchanged by writes after S"
    );

    corpus
        .kernel
        .release_source_hold(&corpus.binding(), &hold.hold_id, hold.captured_at)
        .unwrap();
    let refused = corpus.kernel.export_source_page(
        &corpus.binding(),
        &hold.hold_id,
        hold.captured_at,
        ExportWindow::Snapshot,
        None,
        page_bounds(),
    );
    assert!(
        matches!(
            refused,
            Err(kernel::SourceExportError::Hold(
                kernel::SourceHoldError::Invalid(kernel::SourceHoldInvalidity::Released)
            ))
        ),
        "a released hold reads nothing: {refused:?}"
    );
}

/// A5: a claim whose canonical admission row carries an uninterpretable maturity is never classified: the classifier refuses the batch with an error instead of defaulting the claim to Current or dropping it from an otherwise complete answer.
#[test]
fn an_uninterpretable_canonical_maturity_refuses_classification_instead_of_defaulting() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let rule = Seed::scoped("rule", MEMORY, "PROJECT_RULES", 1, CONTRACT, "Relied on.");
    corpus.decide(rule);
    corpus.materialize();
    let hold = corpus.capture();
    let (projection, _) = corpus.bootstrap(dir.path(), &hold);
    assert_eq!(
        classified(&projection, &corpus.kernel),
        expected_states(&[(rule, CandidateState::Current)])
    );
    let changed = Connection::open(corpus.root.join("kernel/kernel.sqlite"))
        .unwrap()
        .execute(
            "UPDATE admission_decisions SET maturity='unheard-of' WHERE subject_object_id='rule'",
            [],
        )
        .unwrap();
    assert!(changed > 0, "the fixture admitted the claim");
    let outcome = projection
        .read(|conn| {
            Ok(classify_live_claims(
                conn,
                &corpus.kernel,
                &EvalBudget::unbounded(),
                candidate_bounds(),
            ))
        })
        .unwrap();
    assert!(
        matches!(
            outcome,
            Err(ClaimCandidateError::Facts(
                kernel::ClaimFactsError::MalformedRequiredField
            ))
        ),
        "an uninterpretable maturity refuses the batch: {outcome:?}"
    );
}

/// Catch-up bounds wide enough for the claim corpus; tests narrow one field at a time.
fn catch_up_bounds() -> EpisodeBounds {
    EpisodeBounds {
        commits: CommitPageBounds {
            max_commits: NonZeroUsize::new(64).unwrap(),
            max_rows: NonZeroUsize::new(64).unwrap(),
            max_payload_bytes: NonZeroU64::new(1 << 20).unwrap(),
        },
        hold_admission: hold_admission(),
        source_page: page_bounds(),
        max_source_pages: NonZeroUsize::new(8).unwrap(),
        max_source_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
        batch: batch_bounds(),
    }
}

fn kernel_db_writable(root: &Path) -> Connection {
    let connection = Connection::open_with_flags(
        root.join("kernel/kernel.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_WRITE,
    )
    .unwrap();
    connection.busy_timeout(Duration::from_secs(5)).unwrap();
    connection
}

#[test]
fn a_refused_claim_commit_leaves_rows_jobs_and_both_checkpoints_until_it_is_repaired() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let rule = Seed::scoped("rule", MEMORY, "PROJECT_RULES", 1, CONTRACT, "Relied on.");
    corpus.decide(rule);
    corpus.materialize();
    let hold = corpus.capture();
    let (projection, _) = corpus.bootstrap(dir.path(), &hold);
    corpus
        .kernel
        .acknowledge_through_source_hold(&corpus.binding(), &hold.hold_id, hold.snapshot, 2)
        .unwrap();
    let consumer = CatchUpConsumer {
        binding: corpus.binding(),
        hold_id: hold.hold_id.clone(),
        kernel_incarnation_id: corpus.kernel_incarnation_id(),
        generation_id: Some(GENERATION.to_string()),
    };

    // A correction makes the materializer publish one claim commit that retires the old descriptors and publishes the successor's.
    let successor = Seed::scoped(
        "rule-v2",
        MEMORY,
        "PROJECT_RULES",
        2,
        CONTRACT,
        "Relied on.",
    );
    corpus.correct("rule", successor);
    corpus.materialize();
    let (claim_commit, rows, payload_bytes): (i64, i64, i64) = corpus
        .kernel_db()
        .query_row(
            "SELECT commit_seq,COUNT(*),SUM(LENGTH(payload)) FROM outbox WHERE commit_seq>?1
             GROUP BY commit_seq HAVING COUNT(*)>=2 ORDER BY commit_seq DESC LIMIT 1",
            [hold.snapshot],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    let before = projection_rows(dir.path());
    let acknowledged = || corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap();
    assert_eq!(acknowledged(), Some(hold.snapshot));
    let kernel_incarnation_id = corpus.kernel_incarnation_id();
    let projected_through = || {
        projection
            .read(|conn| read_checkpoint(conn, &kernel_incarnation_id))
            .unwrap()
            .expect("the bootstrap installed a checkpoint")
            .checkpoint_commit_seq
    };
    assert_eq!(projected_through(), hold.snapshot);
    let mut driver = SearchCatchUp::new(&corpus.kernel, &projection);
    let mut refused = |name: &str, bounds: &EpisodeBounds| -> Blocked {
        let report = driver
            .run_episode(&consumer, bounds, 3, &mut |_| {})
            .unwrap();
        assert_eq!(
            projection_rows(dir.path()),
            before,
            "{name}: rows, tombstones and jobs: {report:?}"
        );
        assert!(
            acknowledged().is_some_and(|through| through < claim_commit),
            "{name}: the acknowledgement never covers the refused commit"
        );
        assert!(
            projected_through() < claim_commit,
            "{name}: the projection checkpoint never covers the refused commit"
        );
        match report.end {
            EpisodeEnd::Blocked(blocked) => blocked,
            EpisodeEnd::ReachedTarget => panic!("{name}: the episode was not blocked"),
        }
    };

    // The whole claim commit is refused when it cannot fit the payload allowance, which the correction's own commit before it fits; no part of the claim commit applies.
    let mut tiny = catch_up_bounds();
    tiny.commits.max_payload_bytes = NonZeroU64::new(payload_bytes as u64 - 1).unwrap();
    assert_eq!(
        refused("oversized", &tiny),
        Blocked::OversizedCommit {
            commit_seq: claim_commit,
            rows: rows as usize,
            payload_bytes: payload_bytes as u64,
        }
    );

    // A claim commit whose descriptor ordinals are no longer 0..n is refused whole.
    let last = rows - 1;
    let move_last = |from: i64, to: i64| {
        kernel_db_writable(dir.path())
            .execute(
                "UPDATE outbox SET ordinal=?3 WHERE commit_seq=?1 AND ordinal=?2",
                [claim_commit, from, to],
            )
            .unwrap();
    };
    move_last(last, last + 1);
    assert_eq!(
        refused("ordinals", &catch_up_bounds()),
        Blocked::Read(CommitReadError::MalformedOrdinals {
            commit_seq: claim_commit
        })
    );
    move_last(last + 1, last);

    // Once the commit reads whole again, catch-up applies it and the live rows are exactly the successor's ledger.
    let report = driver
        .run_episode(&consumer, &catch_up_bounds(), 3, &mut |_| {})
        .unwrap();
    assert_eq!(report.end, EpisodeEnd::ReachedTarget, "{report:?}");
    let live: BTreeSet<String> = live_rows(dir.path()).into_iter().map(|row| row.1).collect();
    let predicted: BTreeSet<String> = successor
        .ledger()
        .0
        .iter()
        .map(Expected::occurrence_id)
        .collect();
    assert_eq!(live, predicted);
    assert_eq!(acknowledged(), Some(report.acknowledged_through));
    assert_eq!(projected_through(), report.acknowledged_through);
}

#[test]
fn claim_facts_for_rows_projected_at_s_match_the_seed_ledger_despite_later_writes() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let rule = Seed::scoped("rule", MEMORY, "PROJECT_RULES", 1, CONTRACT, "Relied on.");
    let quiet = Seed::scoped("quiet", MEMORY, "PROJECT_RULES", 1, "Keep quiet.", "");
    for seed in [rule, quiet] {
        corpus.decide(seed);
    }
    corpus.materialize();
    let hold = corpus.capture();
    let (_projection, _) = corpus.bootstrap(dir.path(), &hold);
    let projected: BTreeSet<String> = live_rows(dir.path()).into_iter().map(|row| row.1).collect();
    let ids = vec!["rule".to_string(), "quiet".to_string()];
    let facts_at = |seq: i64| {
        corpus
            .kernel
            .claim_facts_as_of(&ids, seq, candidate_bounds().facts)
            .unwrap()
    };
    let at_s = facts_at(hold.snapshot);
    assert_eq!(at_s.known_as_of, hold.snapshot);
    assert!(at_s.missing.is_empty());

    // Every revisioned field the classifier reads for a projected row equals what the seeds alone predict at S.
    assert_eq!(at_s.claims.len(), 2);
    let mut covered = BTreeSet::new();
    for (facts, seed) in at_s.claims.iter().zip([rule, quiet]) {
        let object = &facts.object;
        assert_eq!(object.object_id, seed.object);
        assert_eq!(object.domain_id, seed.domain);
        assert_eq!(object.source_revision, seed.revision);
        assert_eq!(object.invalidated_commit_seq, None);
        assert_eq!(object.superseded_by, None);
        assert!(object.created_commit_seq <= hold.snapshot);
        assert_eq!(facts.decision.decision_kind, seed.kind);
        assert_eq!(facts.decision.scope_id.as_deref(), Some(SCOPE));
        assert_eq!(facts.lineage_admission, None);
        let admission = facts.own_admission.as_ref().expect("admitted");
        assert!(admission.commit_seq <= hold.snapshot);
        assert_eq!(admission.disposition, kernel::Disposition::Active);
        assert_eq!(
            (admission.source_class, admission.taint_class),
            CLASSES,
            "{}",
            seed.object
        );
        assert_eq!(
            facts.causality,
            CausalClass::Unknown(kernel::UnknownReason::NoRecord)
        );
        let occurrences: BTreeSet<String> = facts
            .occurrences
            .iter()
            .map(|occurrence| occurrence.occurrence_id.clone())
            .collect();
        let predicted: BTreeSet<String> = seed
            .ledger()
            .0
            .iter()
            .map(Expected::occurrence_id)
            .collect();
        assert_eq!(occurrences, predicted, "{}", seed.object);
        assert!(
            facts
                .occurrences
                .iter()
                .all(|occurrence| occurrence.descriptor_commit_seq <= hold.snapshot)
        );
        covered.extend(occurrences);
    }
    assert_eq!(
        covered, projected,
        "the facts name exactly the rows projected at S"
    );

    // Later writes touch both lineages: a correction and a quarantine.
    let successor = Seed::scoped(
        "rule-v2",
        MEMORY,
        "PROJECT_RULES",
        2,
        CONTRACT,
        "Relied on.",
    );
    corpus.correct("rule", successor);
    corpus
        .kernel
        .commit(intent("quarantine:quiet"), |envelope| {
            let mut request = admission("quiet");
            request.event.kind = EventKind::Quarantine;
            envelope.record_admission(request)?;
            Ok(String::new())
        })
        .unwrap();
    corpus.materialize();
    let tip = corpus.kernel.tip().unwrap();
    assert!(tip > hold.snapshot);

    let reread = facts_at(hold.snapshot);
    assert_eq!(reread.known_as_of, hold.snapshot);
    assert_eq!(reread.tip, tip);
    assert_eq!(
        reread.claims, at_s.claims,
        "S reads the same facts after later writes"
    );
    let now = facts_at(tip);
    assert!(now.claims[0].object.invalidated_commit_seq.is_some());
    assert_eq!(
        now.claims[1].own_admission.as_ref().unwrap().disposition,
        kernel::Disposition::Quarantined
    );
}

// ---- Claim catch-up process crashes ------------------------------------------

const CRASH_ROOT: &str = "EIDNARA_CLAIM_CRASH_ROOT";
const CRASH_CUT: &str = "EIDNARA_CLAIM_CRASH_CUT";
const CRASH_BARRIER: &str = "CLAIM-CRASH-BARRIER";
const CRASH_HOLD: &str = "CLAIM-CRASH-HOLD";

/// A catch-up boundary the child parks at until the parent kills it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClaimCut {
    /// The claim window's statements ran inside the open local transaction.
    Staged,
    /// The local transaction committed and released; the kernel has not acknowledged.
    Released,
    /// The kernel acknowledged the window.
    Acknowledged,
}

impl ClaimCut {
    const ALL: [Self; 3] = [Self::Staged, Self::Released, Self::Acknowledged];

    fn name(self) -> &'static str {
        match self {
            Self::Staged => "staged",
            Self::Released => "released",
            Self::Acknowledged => "acknowledged",
        }
    }

    fn reached(self, event: &EpisodeEvent) -> bool {
        matches!(
            (self, event),
            (Self::Staged, EpisodeEvent::LocalStaged { .. })
                | (Self::Released, EpisodeEvent::LocalReleased { .. })
                | (Self::Acknowledged, EpisodeEvent::Acknowledged { .. })
        )
    }
}

const SUCCESSOR: Seed<'static> = Seed::scoped(
    "rule-v2",
    MEMORY,
    "PROJECT_RULES",
    2,
    CONTRACT,
    "Relied on.",
);
const ORIGINAL: Seed<'static> =
    Seed::scoped("rule", MEMORY, "PROJECT_RULES", 1, CONTRACT, "Relied on.");

/// A projection bootstrapped and acknowledged at S over `ORIGINAL`, with `ORIGINAL` corrected to `SUCCESSOR` and materialized after S, so one claim commit awaits catch-up.
fn corrected_claim_corpus(root: &Path) -> (Corpus, SearchProjection, SourceHold, CatchUpConsumer) {
    let corpus = Corpus::open(root);
    corpus.seed();
    corpus.decide(ORIGINAL);
    corpus.materialize();
    let hold = corpus.capture();
    let (projection, _) = corpus.bootstrap(root, &hold);
    corpus
        .kernel
        .acknowledge_through_source_hold(&corpus.binding(), &hold.hold_id, hold.snapshot, 2)
        .unwrap();
    corpus.correct("rule", SUCCESSOR);
    corpus.materialize();
    let consumer = CatchUpConsumer {
        binding: corpus.binding(),
        hold_id: hold.hold_id.clone(),
        kernel_incarnation_id: corpus.kernel_incarnation_id(),
        generation_id: Some(GENERATION.to_string()),
    };
    (corpus, projection, hold, consumer)
}

/// The child builds a projection acknowledged at S, corrects the claim so the materializer publishes one claim commit after S, and parks inside catch-up at its cut until the parent kills it.
#[test]
#[ignore = "re-executed by the claim crash-cut test with its environment set"]
fn claim_crash_child_reexecuted_by_the_parent() {
    let (root, cut) = match (std::env::var(CRASH_ROOT), std::env::var(CRASH_CUT)) {
        (Err(std::env::VarError::NotPresent), Err(std::env::VarError::NotPresent)) => return,
        (Ok(root), Ok(cut)) => (PathBuf::from(root), cut),
        (root, cut) => panic!("incomplete child environment: {root:?}, {cut:?}"),
    };
    let cut = ClaimCut::ALL
        .into_iter()
        .find(|candidate| candidate.name() == cut)
        .unwrap();
    let (corpus, projection, hold, consumer) = corrected_claim_corpus(&root);
    let target = corpus.kernel.tip().unwrap();
    {
        let mut stdout = std::io::stdout().lock();
        writeln!(
            stdout,
            "{CRASH_HOLD} {} {} {target}",
            hold.hold_id, hold.snapshot
        )
        .unwrap();
        stdout.flush().unwrap();
    }
    let mut driver = SearchCatchUp::new(&corpus.kernel, &projection);
    let report = driver
        .run_episode(&consumer, &catch_up_bounds(), 3, &mut |event| {
            if cut.reached(&event) {
                let mut stdout = std::io::stdout().lock();
                writeln!(stdout, "{CRASH_BARRIER} {}", cut.name()).unwrap();
                stdout.flush().unwrap();
                drop(stdout);
                loop {
                    std::thread::park();
                }
            }
        })
        .unwrap();
    panic!("the child was not killed at its barrier: {report:?}");
}

/// Runs the child to `cut`, kills and reaps it, and returns the hold id, S, and the target it printed.
fn run_claim_crash_child(root: &Path, cut: ClaimCut) -> (String, i64, i64) {
    struct Reaped(std::process::Child);
    impl Drop for Reaped {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let mut child = Reaped(
        std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "claim_crash_child_reexecuted_by_the_parent",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(CRASH_ROOT, root)
            .env(CRASH_CUT, cut.name())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let stdout = child.0.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut hold = None;
        let mut barrier = None;
        for line in std::io::BufRead::lines(std::io::BufReader::new(stdout)).map_while(Result::ok) {
            if let Some(start) = line.find(CRASH_HOLD) {
                hold = Some(line[start..].to_string());
            } else if let Some(start) = line.find(CRASH_BARRIER) {
                barrier = Some(line[start..].to_string());
                break;
            }
        }
        let _ = tx.send((hold, barrier));
    });
    let (hold, barrier) = rx
        .recv_timeout(Duration::from_secs(120))
        .unwrap_or_else(|error| panic!("{cut:?}: the child never reached its barrier: {error}"));
    assert_eq!(
        barrier.as_deref(),
        Some(format!("{CRASH_BARRIER} {}", cut.name()).as_str())
    );
    drop(child);
    let hold = hold.expect("the child printed its hold");
    let fields: Vec<&str> = hold.split(' ').collect();
    (
        fields[1].to_string(),
        fields[2].parse().unwrap(),
        fields[3].parse().unwrap(),
    )
}

#[test]
fn claim_catch_up_crash_cuts_recover_to_the_seed_ledger_and_never_acknowledge_early() {
    let occurrences = |seed: Seed<'_>| -> BTreeSet<String> {
        seed.ledger()
            .0
            .iter()
            .map(Expected::occurrence_id)
            .collect()
    };
    for cut in ClaimCut::ALL {
        let dir = tempfile::tempdir().unwrap();
        let (hold_id, snapshot, target) = run_claim_crash_child(dir.path(), cut);
        assert!(target > snapshot);
        let (expected_rows, local, acknowledged) = match cut {
            ClaimCut::Staged => (occurrences(ORIGINAL), snapshot, snapshot),
            ClaimCut::Released => (occurrences(SUCCESSOR), target, snapshot),
            ClaimCut::Acknowledged => (occurrences(SUCCESSOR), target, target),
        };
        for reopen in 0..2 {
            let corpus = Corpus::open(dir.path());
            let projection = SearchProjection::open(dir.path()).unwrap();
            let incarnation = corpus.kernel_incarnation_id();
            let projected = projection
                .read(|conn| read_checkpoint(conn, &incarnation))
                .unwrap()
                .expect("the bootstrap installed a checkpoint")
                .checkpoint_commit_seq;
            let kernel_ack = corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap();
            let observe = || {
                let rows = projection_rows(dir.path());
                let live: BTreeSet<String> = rows
                    .iter()
                    .filter(|row| !row.3)
                    .map(|row| row.1.clone())
                    .collect();
                let tombstoned: BTreeSet<String> = rows
                    .iter()
                    .filter(|row| row.3)
                    .map(|row| row.1.clone())
                    .collect();
                (live, tombstoned)
            };
            let (live, tombstoned) = observe();
            assert_eq!(
                live, expected_rows,
                "{cut:?} reopen {reopen}: live occurrence ids"
            );
            if cut != ClaimCut::Staged {
                assert_eq!(
                    tombstoned,
                    occurrences(ORIGINAL),
                    "{cut:?} reopen {reopen}: the corrected claim's rows are tombstoned"
                );
            }
            assert_eq!(
                projected, local,
                "{cut:?} reopen {reopen}: local checkpoint"
            );
            assert_eq!(
                kernel_ack,
                Some(acknowledged),
                "{cut:?} reopen {reopen}: acknowledgement"
            );
            assert!(
                kernel_ack.is_some_and(|through| through <= projected),
                "the acknowledgement never exceeds the durable local prefix"
            );

            // The hold belongs to the crashed incarnation: an episode in the reopened one moves nothing, and an acknowledged window needs no further work.
            let consumer = CatchUpConsumer {
                binding: corpus.binding(),
                hold_id: hold_id.clone(),
                kernel_incarnation_id: incarnation.clone(),
                generation_id: Some(GENERATION.to_string()),
            };
            let report = SearchCatchUp::new(&corpus.kernel, &projection)
                .run_episode(&consumer, &catch_up_bounds(), 4, &mut |_| {})
                .unwrap();
            match cut {
                ClaimCut::Staged | ClaimCut::Released => assert_eq!(
                    report.end,
                    EpisodeEnd::Blocked(Blocked::HoldExtension(
                        kernel::SourceHoldError::BindingMismatch
                    )),
                    "{cut:?} reopen {reopen}: {report:?}"
                ),
                ClaimCut::Acknowledged => {
                    assert_eq!(report.end, EpisodeEnd::ReachedTarget, "{report:?}");
                    assert_eq!(report.batches_applied, 0);
                }
            }
            assert_eq!(
                observe().0,
                expected_rows,
                "{cut:?} reopen {reopen}: after the episode"
            );
            assert_eq!(
                corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
                Some(acknowledged)
            );
        }
    }
}

#[test]
fn cancelling_claim_catch_up_at_each_boundary_keeps_durable_work_and_replays_to_the_ledger() {
    let occurrences = |seed: Seed<'_>| -> BTreeSet<String> {
        seed.ledger()
            .0
            .iter()
            .map(Expected::occurrence_id)
            .collect()
    };
    for cut in ["hold", "staged", "released", "ack"] {
        let dir = tempfile::tempdir().unwrap();
        let (corpus, projection, hold, consumer) = corrected_claim_corpus(dir.path());
        let target = corpus.kernel.tip().unwrap();
        let live =
            || -> BTreeSet<String> { live_rows(dir.path()).into_iter().map(|row| row.1).collect() };
        let acknowledged = || corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap();
        let budget = EvalBudget::unbounded();
        let mut driver =
            SearchCatchUp::new(&corpus.kernel, &projection).with_budget(budget.clone());
        let mut hit = false;
        let report = driver
            .run_episode(&consumer, &catch_up_bounds(), 3, &mut |event| {
                let phase = match event {
                    EpisodeEvent::HoldExtensionRequested { .. } => "hold",
                    EpisodeEvent::LocalStaged { .. } => "staged",
                    EpisodeEvent::LocalReleased { .. } => "released",
                    EpisodeEvent::AcknowledgementRequested { .. } => "ack",
                    EpisodeEvent::Acknowledged { .. } => {
                        panic!("{cut}: a cancelled window was acknowledged")
                    }
                };
                if phase == cut {
                    hit = true;
                    budget.cancel();
                }
            })
            .unwrap();
        assert!(hit, "{cut}");
        assert_eq!(report.end, EpisodeEnd::Blocked(Blocked::Cancelled), "{cut}");
        assert_eq!(acknowledged(), Some(hold.snapshot), "{cut}");
        assert!(
            projection.quarantine().is_none(),
            "{cut}: cancellation never quarantines"
        );
        let kept = if matches!(cut, "released" | "ack") {
            SUCCESSOR
        } else {
            ORIGINAL
        };
        assert_eq!(live(), occurrences(kept), "{cut}: durable work");

        let replay = SearchCatchUp::new(&corpus.kernel, &projection)
            .run_episode(&consumer, &catch_up_bounds(), 3, &mut |_| {})
            .unwrap();
        assert_eq!(replay.end, EpisodeEnd::ReachedTarget, "{cut}: {replay:?}");
        assert_eq!(live(), occurrences(SUCCESSOR), "{cut}");
        assert_eq!(acknowledged(), Some(target), "{cut}");
    }
}

#[test]
fn a_corrupt_projection_or_a_foreign_identity_stops_claim_catch_up_without_acknowledging() {
    let occurrences = |seed: Seed<'_>| -> BTreeSet<String> {
        seed.ledger()
            .0
            .iter()
            .map(Expected::occurrence_id)
            .collect()
    };
    let rows = |root: &Path| projection_rows(root);

    // A consumer naming another kernel incarnation is refused before any window is read.
    let dir = tempfile::tempdir().unwrap();
    let (corpus, projection, hold, consumer) = corrected_claim_corpus(dir.path());
    let before = rows(dir.path());
    let foreign = CatchUpConsumer {
        kernel_incarnation_id: "another-kernel".to_string(),
        ..consumer.clone()
    };
    let report = SearchCatchUp::new(&corpus.kernel, &projection)
        .run_episode(&foreign, &catch_up_bounds(), 3, &mut |_| {})
        .unwrap();
    assert_eq!(
        report.end,
        EpisodeEnd::Blocked(Blocked::ProjectionIdentity),
        "{report:?}"
    );
    assert_eq!(rows(dir.path()), before);
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        Some(hold.snapshot)
    );
    assert!(
        projection.quarantine().is_none(),
        "an identity refusal is not corruption"
    );
    let report = SearchCatchUp::new(&corpus.kernel, &projection)
        .run_episode(&consumer, &catch_up_bounds(), 3, &mut |_| {})
        .unwrap();
    assert_eq!(report.end, EpisodeEnd::ReachedTarget, "{report:?}");

    // The original claim's occurrences vanish from the projection, so the correction's retirements name rows the checkpoint says exist.
    let dir = tempfile::tempdir().unwrap();
    let (corpus, projection, hold, consumer) = corrected_claim_corpus(dir.path());
    let corruptor = Connection::open(dir.path().join("search").join("search.sqlite")).unwrap();
    corruptor.busy_timeout(Duration::from_secs(5)).unwrap();
    corruptor
        .pragma_update(None, "foreign_keys", "OFF")
        .unwrap();
    let deleted = corruptor.execute("DELETE FROM occurrences", []).unwrap();
    assert_eq!(deleted, occurrences(ORIGINAL).len());
    drop(corruptor);
    let before = rows(dir.path());
    let mut driver = SearchCatchUp::new(&corpus.kernel, &projection);
    let error = driver
        .run_episode(&consumer, &catch_up_bounds(), 3, &mut |_| {})
        .unwrap_err();
    let daemon::search_catchup::CatchUpError::Quarantined(quarantine) = error else {
        panic!("{error:?}");
    };
    assert_eq!(
        quarantine.kind,
        daemon::search_catchup::QuarantineKind::Integrity
    );
    assert_eq!(
        corpus.kernel.outbox_consumer_checkpoint(CONSUMER).unwrap(),
        Some(hold.snapshot),
        "a quarantined projection is never acknowledged"
    );
    assert_eq!(rows(dir.path()), before);
    let again = driver
        .run_episode(&consumer, &catch_up_bounds(), 4, &mut |_| {
            panic!("a quarantined projection runs no work")
        })
        .unwrap_err();
    assert!(matches!(
        again,
        daemon::search_catchup::CatchUpError::Quarantined(repeated) if repeated == quarantine
    ));
}

/// An approach leaves the inventory at the first slice a day behind its expiry, each at its own instant and with one commit, though no commit tells of an expiry. One that was due ahead of its publication never enters it, one that its user retired ahead of that day costs no second commit, and a runner that starts anew retires what an earlier one published, also where an unrelated decision blocks its page of changes. A rule with such a text, and an approach of another domain, never expire. A materializer that retires nothing by time publishes what has expired as well.
#[test]
fn an_approach_leaves_the_inventory_a_day_behind_its_expiry() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let decide = |object, domain, kind, expires_at: i64| {
        corpus.decide(Seed {
            object,
            domain,
            kind,
            revision: 1,
            summary: &approach_text(object, expires_at),
            rationale: "because",
            scoped: true,
        });
    };
    let approach = "REJECTED_APPROACH";
    let (expired, start) = (10 * DAY_MS, 11 * DAY_MS);
    decide("spent", MEMORY, approach, expired);
    decide("soon", MEMORY, approach, expired + 10);
    decide("withdrawn", MEMORY, approach, expired + 10);
    decide("later", MEMORY, approach, expired + 20);
    decide("last", MEMORY, approach, expired + 30);
    decide("rule", MEMORY, "PROJECT_RULES", expired + 10);
    decide("elsewhere", OTHER, approach, expired + 10);
    // What the slices published, and what stands behind them, once they are at the tip or blocked.
    let run = |progress: &mut ClaimProgress, expiring: Option<&Expiring>, now: i64| {
        let mut published = 0;
        for _ in 0..64 {
            let slices = corpus.materializer();
            let mut slices = match expiring {
                Some(expiring) => slices.with_expiring(expiring),
                None => slices,
            };
            let bounds = slice_bounds(2);
            let report = slices.run_slice(progress, bounds, &EvalBudget::unbounded(), now);
            let report = report.unwrap();
            published += report.published;
            let blocked = match report.end {
                MaterializationEnd::ReachedTarget => false,
                MaterializationEnd::Blocked(ClaimBlocked::Publish { .. }) => true,
                MaterializationEnd::Continues => continue,
                end => panic!("{end:?}"),
            };
            return (published, corpus.live_objects(), blocked);
        }
        panic!("the runner never caught up");
    };
    let names = |names: &[&str]| -> BTreeSet<String> {
        names.iter().map(|name| name.to_string()).collect()
    };

    let (mut progress, expiring) = (ClaimProgress::default(), Expiring::default());
    let standing = names(&["elsewhere", "last", "later", "rule", "soon", "withdrawn"]);
    // Two texts of each approach and three of the rule, and none of the one that was due.
    let ran = run(&mut progress, Some(&expiring), start);
    assert_eq!(ran, (13, standing, false));
    corpus.retire("withdrawn");
    let standing = names(&["elsewhere", "last", "later", "rule", "soon"]);
    let ran = run(&mut progress, Some(&expiring), start + 9);
    assert_eq!(ran, (0, standing, false));

    let tip = corpus.kernel.tip().unwrap();
    let standing = names(&["elsewhere", "last", "later", "rule"]);
    let ran = run(&mut progress, Some(&expiring), start + 10);
    assert_eq!(ran, (0, standing, false));
    let ended = corpus.kernel.tip().unwrap();
    assert_eq!(ended, tip + 1, "one ended, one commit");

    let (mut progress, expiring) = (ClaimProgress::default(), Expiring::default());
    let standing = names(&["elsewhere", "last", "rule"]);
    let ran = run(&mut progress, Some(&expiring), start + 20);
    assert_eq!(ran, (0, standing, false));

    let standing = names(&["elsewhere", "last", "rule", "spent"]);
    let ran = run(&mut ClaimProgress::default(), None, start + 20);
    assert_eq!(ran, (2, standing, false));

    // A decision that nothing admitted blocks each page of changes.
    let stuck = memory("stuck", "Unadmitted.").spec();
    let written = corpus.kernel.commit(intent("stuck"), |envelope| {
        envelope.insert_decision(stuck)?;
        Ok(String::new())
    });
    written.unwrap();
    let standing = names(&["elsewhere", "last", "rule", "spent"]);
    let ran = run(&mut progress, Some(&expiring), start + 29);
    assert_eq!(ran, (0, standing, true));
    let checkpoint = corpus.checkpoint();
    let standing = names(&["elsewhere", "rule", "spent"]);
    let ran = run(&mut progress, Some(&expiring), start + 30);
    assert_eq!(ran, (0, standing, true));
    assert_eq!(corpus.checkpoint(), checkpoint, "the page stays blocked");
}

/// The text of a rejected approach that expires at `expires_at`.
fn approach_text(trigger: &str, expires_at: i64) -> String {
    format!(
        "Trigger: {trigger}\nRejected strategy: retry\nRejection reason: it loops\nExpires at: {expires_at}"
    )
}

/// The texts that [`expired_by`] was handed.
static HANDED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// A rule that calls each approach expired whose text names an instant at or ahead of `asked_at`.
fn expired_by(_: &str, summary: &str, asked_at: u64) -> bool {
    HANDED.lock().unwrap().push(summary.to_owned());
    let (_, at) = summary.rsplit_once(": ").unwrap();
    at.parse::<u64>().unwrap() <= asked_at
}

/// For a scope that asks at an instant, the Kernel judges the descriptor of an approach stale from its expiry on, and every other descriptor as for a scope that does not ask. The rule is handed no text of a hidden approach. A descriptor that names another decision than its own takes no expiry from there. It rejects a judgement that follows whatever a damaged descriptor names, and one that reads the text ahead of the approach's own standing.
#[test]
fn a_scope_that_asks_finds_the_descriptors_of_expired_approaches_alone_stale() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    let texts =
        [("ended", 50), ("quiet", 40), ("open", 60)].map(|(id, at)| (id, approach_text(id, at)));
    for (object, text) in &texts {
        corpus.decide(Seed {
            object,
            domain: MEMORY,
            kind: "REJECTED_APPROACH",
            revision: 1,
            summary: text,
            rationale: "",
            scoped: true,
        });
    }
    for object in ["misled", "rule"] {
        corpus.decide(memory(object, "Keep the public contract."));
    }
    corpus.materialize();
    let quarantined = corpus
        .kernel
        .commit(intent("quarantine:quiet"), |envelope| {
            let mut request = admission("quiet");
            request.event.kind = EventKind::Quarantine;
            envelope.record_admission(request)?;
            Ok(String::new())
        });
    quarantined.unwrap();
    let budget = EvalBudget::unbounded();
    let (claims, tip) = (
        OccurrenceClass::CanonicalClaims,
        corpus.kernel.tip().unwrap(),
    );
    let rows = NonZeroUsize::new(64).unwrap();
    let page = (corpus.kernel).live_source_descriptors(claims, tip, None, rows, &budget);
    let descriptors: BTreeMap<String, String> = (page.unwrap().rows.into_iter())
        .map(|row| (row.detail.identity[0].1.clone(), row.object_id))
        .collect();
    let judged = |asked_at: Option<u64>| -> BTreeMap<&str, EligibilityVerdict> {
        let scope = ProjectScope::new(PROJECT).unwrap();
        let scope = match asked_at {
            Some(asked_at) => scope.asking_at(asked_at, expired_by),
            None => scope,
        };
        let candidates: Vec<_> = (descriptors.values())
            .map(|object_id| EligibilityCandidate {
                object_id: object_id.clone(),
                source_revision: 1,
                artifact_digest: None,
            })
            .collect();
        let local = ArtifactDestination::Local;
        let batch = corpus.kernel.judge_eligibility(&scope, local, &candidates);
        let verdicts = batch.unwrap().verdicts;
        descriptors
            .keys()
            .map(String::as_str)
            .zip(verdicts)
            .collect()
    };
    let (ok, stale) = (EligibilityVerdict::Ok, EligibilityVerdict::Stale);
    let all = |ended| {
        let others = ["misled", "open", "quiet", "rule"].map(|id| (id, ok));
        BTreeMap::from_iter([("ended", ended)].into_iter().chain(others))
    };
    assert_eq!(judged(None), all(ok));
    assert_eq!(judged(Some(49)), all(ok));
    assert_eq!(judged(Some(50)), all(stale));

    let damaged = Connection::open(dir.path().join("kernel/kernel.sqlite")).unwrap();
    let mislead = "UPDATE observations SET observation_payload=CAST(replace(CAST(observation_payload AS TEXT),'misled','ended') AS BLOB)
                   WHERE object_id=?1";
    assert_eq!(
        damaged.execute(mislead, [&descriptors["misled"]]).unwrap(),
        1
    );
    assert_eq!(judged(Some(50)), all(stale));
    let handed: BTreeSet<String> = HANDED.lock().unwrap().iter().cloned().collect();
    let visible = [&texts[0], &texts[2]].map(|(_, text)| text.clone());
    assert_eq!(handed, BTreeSet::from(visible));
}

/// At final use a selected row of an approach is denied as stale where the rule calls it expired, and permitted where it does not, whatever the scope asks. It rejects a final use that trusts the lanes' judgement.
#[test]
fn final_use_denies_an_approach_that_has_expired() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.seed();
    corpus.decide(Seed {
        object: "approach",
        domain: MEMORY,
        kind: "REJECTED_APPROACH",
        revision: 1,
        summary: &approach_text("a slow call", 50),
        rationale: "because",
        scoped: true,
    });
    corpus.decide(memory("rule", "Keep the public contract."));
    corpus.materialize();
    let (projection, _) = corpus.bootstrap(dir.path(), &corpus.capture());
    let occurrences: Vec<String> = (live_rows(dir.path()).into_iter())
        .map(|row| row.1)
        .collect();
    let selected = projection.read(|conn| {
        let (kernel, budget) = (&corpus.kernel, EvalBudget::unbounded());
        Ok(read_selected_claims(conn, kernel, &budget, candidate_bounds(), &occurrences).unwrap())
    });
    let selected = selected.unwrap();
    let denied = |expired: bool| -> BTreeSet<String> {
        let judgement = judge_selected_for_surface(
            &corpus.kernel,
            &selected,
            &ProjectScope::new(PROJECT).unwrap(),
            ArtifactDestination::Local,
            Surface::ExplicitSearch,
            candidate_bounds().facts,
            &EvalBudget::unbounded(),
            |_, summary| {
                assert!(summary.starts_with("Trigger: a slow call"), "{summary}");
                expired
            },
        );
        let stale = UseVerdict::Denied(UseDenial::State(CandidateState::Stale));
        let verdicts = judgement.unwrap().verdicts.into_iter().zip(&selected.rows);
        let denied = verdicts.filter(|(verdict, _)| match verdict {
            UseVerdict::Permitted(_) => false,
            denied => {
                assert_eq!(*denied, stale);
                true
            }
        });
        denied.map(|(_, row)| row.object_id.clone()).collect()
    };
    assert_eq!(denied(false), BTreeSet::new());
    assert_eq!(denied(true), BTreeSet::from(["approach".to_string()]));
}
