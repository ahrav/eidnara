//! The production MemoryReviewer worker against a real Kernel, Memory Store, and scripted TLS peer: a closed activation gate runs nothing and sends nothing; an open gate claims a History Summarizer job under the authority's lease and runs it through the coordinator, where the default-Sensitive staged subject reaches explicit policy-blocked abstention with zero provider connections and no canonical write; a settled job is not run again.

mod support;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use daemon::history_summarizer_producer::StatedAddresses;
use daemon::memory_reviewer::activation::{
    ACTIVATION_DIR, BEDROCK_IDENTITY_SCHEMA, IDENTITY_RECORD, bedrock_credential_identity,
};
use daemon::memory_reviewer::coordinator::{InvestigationPermits, Rejection};
use daemon::memory_reviewer::handoff::review_binding;
use daemon::memory_reviewer::lifecycle::{ActivationState, MemoryReviewerStatus};
use daemon::memory_reviewer::model_request::{Endpoint, Providers};
use daemon::memory_reviewer::selection::{MEMORY_CLASSES, PRODUCTION_SELECTION_OPEN};
use daemon::memory_reviewer::worker::{MemoryReviewerHost, ProjectRoute, RootScope, Worker};
use host_runtime::model_execution::provider_address::NOT_MOVED;
use host_runtime::model_execution::supervisor::Supervisor;
use kernel::KernelStore;
use kernel::source_identity::OccurrenceClass;
use memory_store::MemoryStore;
use memory_store::memory_reviewer_jobs::{
    CausalInputs, FrozenSelectionPage, MemoryReviewerJobInput, MemoryReviewerJobOutcome,
    MemoryReviewerJobState, ProducerBinding, ReserveOutcome, ReviewTarget,
};
use memory_store::memory_reviewer_ledger::{AbstainReason, MemoryReviewerReceiptTerminal};
use sha2::Digest;
use support::memory_reviewer_forms::{self as forms, stepping_as};
use support::memory_reviewer_gate::{
    Deployment, NoPublicModel, activation_record, write_activation_record,
};
use support::tls_peer::{Peer, json_response, text_response};
use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

const PROJECT: &str = "git:proj";
const PROJECT_DIGEST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const CREDENTIAL: &str = "ANTHROPIC_API_KEY";
const REGION: &str = "us-east-1";
const SECRET: &str = "sk-test-credential";
/// The keyed identity the host's selection file would record for `CREDENTIAL`.
const CREDENTIAL_IDENTITY: &str = "hmac-of-credential-under-the-incarnation-key";

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

/// What one open route states of where its harness calls each provider.
fn states(entries: &[(&str, &str)]) -> StatedAddresses {
    let owned = |(provider, entry): &(&str, &str)| (provider.to_string(), entry.to_string());
    StatedAddresses(entries.iter().map(owned).collect())
}

/// A route whose harness calls each of the reviewer's providers at the provider's own address.
fn unmoved() -> StatedAddresses {
    states(&[("anthropic", NOT_MOVED), ("amazon-bedrock", NOT_MOVED)])
}

/// Takes MODULE memories authority for `project` and returns its generation.
fn module_authority(store: &MemoryStore, project: &str) -> u64 {
    let preparing = store
        .authority_begin_prepare("ctx", project, "memories")
        .unwrap();
    let generation = preparing.generation;
    store
        .authority_finish_prepare("ctx", project, "memories", generation, "hash", "hash", true)
        .unwrap()
        .generation
}

struct Rig {
    _dirs: Vec<tempfile::TempDir>,
    home: std::path::PathBuf,
    kernel: Arc<KernelStore>,
    store: Arc<MemoryStore>,
    kernel_incarnation: String,
    generation: u64,
    status: Arc<MemoryReviewerStatus>,
    peer: Peer,
}

impl Rig {
    async fn open() -> Self {
        let home_dir = tempfile::tempdir().unwrap();
        let kernel_dir = tempfile::tempdir().unwrap();
        let kernel = Arc::new(KernelStore::open(kernel_dir.path()).unwrap());
        // The memory domain every production Kernel commits before a job can exist; holds pin the commit snapshot.
        kernel
            .commit(forms::intent("domain"), |envelope| {
                envelope.insert_domain(kernel::DomainSpec {
                    domain_id: "memory".to_string(),
                    object_id: "domain-memory".to_string(),
                    name: "memory".to_string(),
                    source_kind: "fixture".to_string(),
                    source_id: "memory".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                Ok("domain".to_string())
            })
            .unwrap();
        let kernel_incarnation = kernel
            .database_incarnation_id_within_budget(&kernel::applicability::EvalBudget::new(
                None,
                Arc::default(),
            ))
            .unwrap();
        let store_dir = tempfile::tempdir().unwrap();
        let store = Arc::new(
            MemoryStore::open(&MemoryStore::test_descriptor(
                store_dir.path(),
                "eidnara-memory_reviewer-worker-test",
            ))
            .unwrap(),
        );
        let generation = module_authority(&store, PROJECT);
        Rig {
            home: home_dir.path().to_path_buf(),
            _dirs: vec![home_dir, kernel_dir, store_dir],
            kernel,
            store,
            kernel_incarnation,
            generation,
            status: Arc::default(),
            peer: Peer::start().await,
        }
    }

    fn endpoint(&self) -> Endpoint {
        Endpoint::for_test("localhost", self.peer.port, self.peer.roots.clone()).unwrap()
    }

    /// Both providers on the rig's peer; Bedrock signs for `us-east-1`.
    fn providers(&self) -> Providers {
        Providers::at(self.endpoint(), self.endpoint(), REGION)
    }

    fn worker(&self) -> Arc<Worker> {
        self.worker_with_roots(vec![self.root("project", PROJECT_DIGEST)])
    }

    /// Creates the root directory so a project inspection can open it.
    fn root(&self, name: &str, digest: &str) -> RootScope {
        let project_root = self.home.join(name);
        std::fs::create_dir_all(&project_root).unwrap();
        RootScope {
            project_root,
            project_digest: digest.to_string(),
            scope_id: format!("project:{digest}"),
            bound: true,
        }
    }

    fn worker_with_roots(&self, roots: Vec<RootScope>) -> Arc<Worker> {
        self.worker_for(self.identified_host(), roots)
    }

    /// A worker over exactly `projects`, with the credential identities derived.
    fn worker_over(&self, projects: Vec<ProjectRoute>) -> Arc<Worker> {
        self.worker_with_projects(self.identified_host(), projects)
    }

    fn identified_host(&self) -> Arc<MemoryReviewerHost> {
        let host = self.host();
        host.credential_identities
            .set(BTreeMap::from([(
                CREDENTIAL.to_string(),
                CREDENTIAL_IDENTITY.to_string(),
            )]))
            .unwrap();
        host
    }

    fn host(&self) -> Arc<MemoryReviewerHost> {
        self.host_with(&[(CREDENTIAL, SECRET)])
    }

    fn host_with(&self, credentials: &[(&str, &str)]) -> Arc<MemoryReviewerHost> {
        Arc::new(MemoryReviewerHost {
            supervisor: Arc::new(Supervisor::new(Arc::new(NoPublicModel))),
            credentials: credentials
                .iter()
                .map(|(name, secret)| (name.to_string(), Zeroizing::new(secret.to_string())))
                .collect(),
            credential_identities: OnceLock::new(),
            worker_instance: "worker-a".to_string(),
            names_bedrock_endpoint: false,
        })
    }

    /// Binds every root to the project in the store, as the daemon does when a session binds, so the worker's dispatch-time route check finds the mapping its snapshot was taken from.
    fn worker_for(&self, host: Arc<MemoryReviewerHost>, roots: Vec<RootScope>) -> Arc<Worker> {
        for root in &roots {
            self.bind_route(&root.project_root, PROJECT);
        }
        self.worker_with_projects(
            host,
            vec![ProjectRoute {
                review: None,
                recorded: true,
                project: PROJECT.to_string(),
                authority_generation: self.generation,
                roots,
            }],
        )
    }

    /// The rig's project under one bound root.
    fn project(&self) -> ProjectRoute {
        let root = self.root("project", PROJECT_DIGEST);
        self.bind_route(&root.project_root, PROJECT);
        ProjectRoute {
            review: None,
            recorded: true,
            project: PROJECT.to_string(),
            authority_generation: self.generation,
            roots: vec![root],
        }
    }

    /// Whether the job stands as it was reserved: Ready, with no receipt and no claim, a returned one included.
    fn is_unclaimed(&self, project: &str, identity: &str) -> bool {
        let job = self.store.lookup_memory_reviewer_job(project, identity);
        let receipt = self.store.lookup_memory_reviewer_receipt(project, identity);
        let claims = self.claims(&format!(
            "note_id = (SELECT job_id FROM memory_reviewer_jobs WHERE causal_identity = '{identity}')"
        ));
        matches!(
            job.unwrap().unwrap().state,
            MemoryReviewerJobState::Ready(_)
        ) && receipt.unwrap().is_none()
            && claims == 0
    }

    /// The reviewer's claims in the lease ledger of which `condition` holds.
    fn claims(&self, condition: &str) -> i64 {
        let sql = format!(
            "SELECT count(*) FROM note_eval_claims WHERE task_kind = 'memory_reviewer_review' AND {condition}"
        );
        self.store
            .with_conn_for_test(|conn| conn.query_row(&sql, [], |row| row.get(0)))
            .unwrap()
    }

    /// A worker over `projects`, each with one open route that calls both providers at their own addresses.
    fn worker_with_projects(
        &self,
        host: Arc<MemoryReviewerHost>,
        projects: Vec<ProjectRoute>,
    ) -> Arc<Worker> {
        self.worker_stating(host, projects, |_| Some(vec![unmoved()]))
    }

    /// A worker over `projects`, whose open routes state what `open_routes` answers each time it is asked.
    fn worker_stating(
        &self,
        host: Arc<MemoryReviewerHost>,
        projects: Vec<ProjectRoute>,
        open_routes: impl Fn(&str) -> Option<Vec<StatedAddresses>> + Send + Sync + 'static,
    ) -> Arc<Worker> {
        let kernel = Arc::clone(&self.kernel);
        Arc::new(Worker {
            host,
            home: self.home.clone(),
            store: Arc::clone(&self.store),
            kernel: Arc::new(move || Some(Arc::clone(&kernel))),
            projects: Arc::new(move || projects.clone()),
            open_routes: Arc::new(open_routes),
            status: Arc::clone(&self.status),
            permits: Arc::new(InvestigationPermits::default()),
            providers: self.providers(),
            rejection: Default::default(),
            switched: Default::default(),
        })
    }

    fn bind_route(&self, root: &std::path::Path, project: &str) {
        self.store
            .bind_authority_route("ctx", project, root.to_str().unwrap())
            .unwrap();
    }

    /// The owner's activation record for exactly this deployment.
    fn write_activation(&self) {
        self.write_activation_record(self.activation_record());
    }

    fn write_activation_naming(&self, credential: &str, credential_fingerprint: &str) {
        self.write_activation_record(
            self.activation_record_naming(credential, credential_fingerprint),
        );
    }

    fn activation_record(&self) -> serde_json::Value {
        self.activation_record_naming(CREDENTIAL, CREDENTIAL_IDENTITY)
    }

    fn activation_record_naming(
        &self,
        credential: &str,
        credential_fingerprint: &str,
    ) -> serde_json::Value {
        activation_record(&Deployment {
            model: "claude-test",
            kernel_incarnation: &self.kernel_incarnation,
            memstore_incarnation: &self.store.memory_reviewer_store_incarnation().unwrap(),
            provider: &self.peer.sender().provider_identity(),
            credential,
            credential_fingerprint,
        })
    }

    fn write_activation_record(&self, record: serde_json::Value) {
        write_activation_record(&self.home, &record);
    }

    /// A Memory Classifier job whose subject is a Normal, remote-allowed commit published under this project's scope, so its run reaches the provider.
    fn ready_memory_job(&self, now: i64, message: &str) -> String {
        let (object_id, detail) = self.publish_memory(now, message);
        let target = ReviewTarget::Memory {
            object_id,
            source_revision: detail.revision.parse().unwrap(),
        };
        self.reserve_ready_in(PROJECT, now, message, target)
    }

    /// Commits the project scope every published memory lives under, once, and returns its id.
    fn ensure_scope(&self) -> String {
        let scope = format!("project:{PROJECT_DIGEST}");
        let (_, states) = self
            .kernel
            .object_states(std::slice::from_ref(&scope))
            .unwrap();
        if states[0].is_none() {
            self.kernel
                .commit(forms::intent("scope"), |envelope| {
                    envelope.insert_scope(kernel::ScopeSpec {
                        scope_id: scope.clone(),
                        object_id: scope.clone(),
                        source_id: scope.clone(),
                        domain_id: "memory".to_string(),
                        source_kind: "kernel_route".to_string(),
                        source_revision: 1,
                        sensitivity: kernel::Sensitivity::Normal,
                        terms: vec![kernel::ScopeTermSpec {
                            dimension: kernel::Dimension::Project.as_str().to_string(),
                            operator: "exact".to_string(),
                            exact_value: Some(PROJECT_DIGEST.to_string()),
                            ..kernel::ScopeTermSpec::default()
                        }],
                    })?;
                    Ok(String::new())
                })
                .unwrap();
        }
        scope
    }

    /// Publishes `message` as a commit through the Git publisher, the repository-backed path production uses, Normal and remote-allowed under this project's scope; returns its descriptor.
    fn publish_memory(&self, now: i64, message: &str) -> (String, kernel::SourceDescriptorDetail) {
        let scope = self.ensure_scope();
        let repo = self.home.join(format!("repo-{}", message.len()));
        std::fs::create_dir_all(&repo).unwrap();
        gix::init(&repo).unwrap();
        let git = gix::open_opts(&repo, gix::open::Options::isolated()).unwrap();
        let tree = git.write_object(gix::objs::Tree::empty()).unwrap().detach();
        let signature = gix::actor::Signature {
            name: "fixture".into(),
            email: "fixture@example.com".into(),
            time: gix::date::Time::new(1, 0),
        };
        let oid = git
            .write_object(&gix::objs::Commit {
                tree,
                parents: Default::default(),
                author: signature.clone(),
                committer: signature,
                encoding: None,
                message: message.into(),
                extra_headers: Vec::new(),
            })
            .unwrap()
            .detach()
            .to_string();
        let selection = daemon::git_sources::read_selection(
            &support::projection_gate::open_gate(),
            &daemon::git_sources::RepositoryBinding {
                repository_id: format!("repo-{}", message.len()),
                path: repo.clone(),
            },
            std::slice::from_ref(&oid),
            daemon::git_sources::GitReadBounds {
                max_commits: std::num::NonZeroUsize::new(1).unwrap(),
                max_object_bytes: std::num::NonZeroU64::new(8192).unwrap(),
                max_total_object_bytes: std::num::NonZeroU64::new(8192).unwrap(),
            },
        )
        .unwrap();
        let published = daemon::harness_sources::SourcePublisher {
            kernel: &self.kernel,
            domain_id: "memory",
            scope_id: Some(&scope),
            egress: kernel::ProviderEgress::RemoteAllowed,
            sensitivity: kernel::Sensitivity::Normal,
        }
        .publish(&selection.units[0], now)
        .unwrap();
        let tip = self.kernel.tip().unwrap();
        let row = self
            .kernel
            .observation_for_object_as_of(&published.object_id, tip)
            .unwrap()
            .unwrap();
        let detail: kernel::SourceDescriptorDetail =
            serde_json::from_str(row.payload.detail.as_deref().unwrap()).unwrap();
        (published.object_id, detail)
    }

    /// The production selector over `classes` from a fresh cursor, under the production policy versions.
    fn select(&self, classes: &[OccurrenceClass]) -> FrozenSelectionPage {
        forms::select(&self.kernel, &self.store, PROJECT, PROJECT_DIGEST, classes)
    }

    fn enqueue_selection(&self, page: &FrozenSelectionPage, now: i64) {
        forms::enqueue_selection(&self.store, PROJECT, page, now);
    }

    /// [`forms::materialize_decision`] under the project scope; the episode publishes the decision's three production forms.
    fn materialize_decision(&self, now: i64) -> String {
        let scope = self.ensure_scope();
        let (decision, published) = forms::materialize_decision(&self.kernel, &scope, now);
        assert_eq!(published, 3);
        decision
    }

    fn publish_fixture_forms(&self) -> (String, Vec<String>) {
        let scope = self.ensure_scope();
        forms::publish_fixture_forms(&self.kernel, &scope)
    }

    fn live_descriptors(
        &self,
        classes: &[OccurrenceClass],
    ) -> Vec<(OccurrenceClass, kernel::LiveDescriptor)> {
        forms::live_descriptors(&self.kernel, classes)
    }

    fn reserve_ready_in(
        &self,
        project: &str,
        now: i64,
        message: &str,
        target: ReviewTarget,
    ) -> String {
        let producer = ProducerBinding {
            producer: "memory-classifier".to_string(),
            firing_id: format!("firing-{}", message.len()),
            ordinal: 0,
        };
        let ReserveOutcome::Reserved(job) = self
            .store
            .reserve_memory_reviewer_job(
                project,
                &producer,
                &CausalInputs {
                    target: target.clone(),
                    question_template: "extracted_facts".to_string(),
                    signals: vec![],
                    required_evidence: vec![],
                    policy_versions: BTreeMap::new(),
                },
                now,
            )
            .unwrap()
        else {
            panic!("fresh inputs reserve")
        };
        self.store
            .activate_memory_reviewer_job(
                project,
                &job.causal_identity,
                &producer,
                &MemoryReviewerJobInput {
                    subject: target,
                    starting_references: vec![],
                    question_template: "extracted_facts".to_string(),
                },
                now,
            )
            .unwrap();
        job.causal_identity
    }

    /// A History Summarizer job as the handoff leaves it: a sealed staged subject, a reservation under the producer's identity, and activation with reference-only input.
    fn ready_history_summarizer_job(&self, now: i64) -> String {
        self.ready_history_summarizer_job_under(now, PROJECT_DIGEST)
    }

    fn ready_history_summarizer_job_under(&self, now: i64, project_digest: &str) -> String {
        self.ready_history_summarizer_job_tagged(now, project_digest, "ses-3")
    }

    /// `tag` distinguishes the staged payload and its staging run, so several jobs can coexist.
    fn ready_history_summarizer_job_tagged(
        &self,
        now: i64,
        project_digest: &str,
        tag: &str,
    ) -> String {
        let producer = ProducerBinding {
            producer: "history_summarizer".to_string(),
            // As the handoff records it: the hashed handoff key and the firing sequence, with the chunk ordinal the subject was staged under.
            firing_id: format!("{}#3", "5".repeat(32)),
            ordinal: 2,
        };
        let payload = kernel::ReviewPayload::Subject(kernel::ReviewSubject {
            facts: vec![kernel::ExtractedFact {
                text: format!("bun builds the workspace {tag}"),
                spans: vec![kernel::SourceSpan {
                    alias: "s1".to_string(),
                    start: 0,
                    end: 4,
                }],
            }],
            origins: vec![kernel::SubjectOrigin {
                alias: "s1".to_string(),
                message_id: "m2".to_string(),
                ordinal: 2,
                block_ids: vec!["m2#0".to_string()],
                block_hashes: vec!["0".repeat(64)],
                ranges: vec![kernel::ByteRange { start: 0, end: 4 }],
            }],
        });
        let payload_digest = payload.digest().unwrap();
        let candidate_id = format!("hs-ses-{}", &payload_digest[..32]);
        let inputs = CausalInputs {
            target: ReviewTarget::StagedSubject {
                kernel_incarnation: self.kernel_incarnation.clone(),
                candidate_id: candidate_id.clone(),
                payload_digest: payload_digest.clone(),
            },
            question_template: "extracted_facts".to_string(),
            signals: Vec::new(),
            required_evidence: Vec::new(),
            policy_versions: daemon::memory_reviewer::handoff::review_policy_versions(),
        };
        let ReserveOutcome::Reserved(job) = self
            .store
            .reserve_memory_reviewer_job(PROJECT, &producer, &inputs, now)
            .unwrap()
        else {
            panic!("fresh inputs reserve")
        };
        self.kernel
            .stage_review_input(kernel::ReviewStagingSpec {
                extraction_run_id: format!("hs-run-{tag}"),
                candidate_id,
                producer: "history_summarizer".to_string(),
                // The handoff stages under the real session id and the chunk ordinal; neither appears in the job row.
                binding: review_binding(
                    project_digest,
                    "memory",
                    "session-1",
                    2,
                    &job.causal_identity,
                ),
                payload,
                recorded_at: now,
                queue_deadline_at: job.queue_deadline_ms,
                dependencies: None,
            })
            .unwrap();
        self.kernel
            .finish_staging_run(
                &format!("hs-run-{tag}"),
                kernel::StagingTerminalState::Completed,
                now,
            )
            .unwrap();
        self.store
            .activate_memory_reviewer_job(
                PROJECT,
                &job.causal_identity,
                &producer,
                &MemoryReviewerJobInput {
                    subject: job.target.clone(),
                    starting_references: Vec::new(),
                    question_template: "extracted_facts".to_string(),
                },
                now,
            )
            .unwrap();
        job.causal_identity
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closed_gate_runs_nothing_and_an_open_gate_runs_the_job_to_policy_blocked_abstention() {
    let mut rig = Rig::open().await;
    let now = now_ms();
    let identity = rig.ready_history_summarizer_job(now);
    let worker = rig.worker();
    let cancel = CancellationToken::new();

    // No record: the gate is closed, the Ready job is untouched, and nothing connects to the provider.
    assert_eq!(worker.pass(&cancel).await, 0);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Closed("missing")
    );
    assert!(rig.is_unclaimed(PROJECT, &identity));
    assert_eq!(rig.peer.connection_count(), 0);

    // The owner's record opens the gate: the job is claimed under the authority lease and run; the default-Sensitive staged subject never reaches the remote model and the run settles as a policy-blocked abstention.
    rig.write_activation();
    assert_eq!(worker.pass(&cancel).await, 1);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Open
    );
    let receipt = rig
        .store
        .lookup_memory_reviewer_receipt(PROJECT, &identity)
        .unwrap()
        .expect("the run began a receipt");
    assert_eq!(
        receipt.terminal,
        Some(MemoryReviewerReceiptTerminal::Abstained)
    );
    assert_eq!(
        receipt.abstained_reason,
        Some(AbstainReason::OwnerSensitive)
    );
    assert_eq!(
        rig.store
            .lookup_memory_reviewer_job(PROJECT, &identity)
            .unwrap()
            .unwrap()
            .state,
        MemoryReviewerJobState::Terminal(MemoryReviewerJobOutcome::Abstained)
    );
    assert_eq!(rig.peer.connection_count(), 0, "nothing was sent");
    assert!(
        rig.store
            .list_memory_reviewer_attempts(PROJECT, &identity)
            .unwrap()
            .is_empty()
    );
    // The Kernel tip did not move: no canonical write and no invented provenance.
    let facts = rig.store.memory_reviewer_status_facts().unwrap();
    assert_eq!(facts.jobs_abstained, 1);
    assert_eq!(facts.jobs_ready, 0);
    assert_eq!(facts.receipts_complete, 1);
    assert_eq!(facts.attempts_attempted, 0);

    assert_eq!(
        worker.pass(&cancel).await,
        0,
        "a settled job is not run again"
    );
    assert_eq!(
        rig.store
            .memory_reviewer_status_facts()
            .unwrap()
            .receipts_complete,
        1
    );
}

/// A worker whose project view is empty, as it is when a project's only routes are observational, claims nothing with the gate open and a Ready Sensitive job waiting: no receipt begins and nothing is sent. Zero sends alone would not distinguish this from a policy-blocked run; the job stays Ready, and runs on the next pass over a view that names the project.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pass_over_a_view_without_the_project_leaves_its_ready_job_unclaimed() {
    let mut rig = Rig::open().await;
    let now = now_ms();
    let identity = rig.ready_history_summarizer_job(now);
    rig.write_activation();
    let worker = rig.worker_over(Vec::new());
    let cancel = CancellationToken::new();
    for _ in 0..2 {
        assert_eq!(worker.pass(&cancel).await, 0);
    }
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Open,
        "the gate is open; observation, not the gate, keeps the job waiting"
    );
    assert!(rig.is_unclaimed(PROJECT, &identity));
    assert_eq!(rig.peer.connection_count(), 0);
    // The same job under a participating route runs on the next pass.
    assert_eq!(rig.worker().pass(&cancel).await, 1);
    assert!(
        rig.store
            .lookup_memory_reviewer_receipt(PROJECT, &identity)
            .unwrap()
            .is_some()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_subject_staged_from_an_older_root_of_the_project_is_read_under_that_root() {
    // The staged row is keyed by the older root's digest. Reading it under the newest root would consume the job as a wrong-scope abstention.
    let mut rig = Rig::open().await;
    let now = now_ms();
    let identity = rig.ready_history_summarizer_job_under(now, PROJECT_DIGEST);
    let newest = rig.root("worktree", &"b".repeat(64));
    let older = rig.root("project", PROJECT_DIGEST);
    let worker = rig.worker_with_roots(vec![newest, older]);
    rig.write_activation();

    assert_eq!(worker.pass(&CancellationToken::new()).await, 1);
    let receipt = rig
        .store
        .lookup_memory_reviewer_receipt(PROJECT, &identity)
        .unwrap()
        .expect("the run began a receipt");
    assert_eq!(
        receipt.terminal,
        Some(MemoryReviewerReceiptTerminal::Abstained)
    );
    assert_eq!(
        receipt.abstained_reason,
        Some(AbstainReason::OwnerSensitive),
        "the subject was read under the root that staged it and settled on its own sensitivity, not on a scope refusal"
    );
    assert_eq!(rig.peer.connection_count(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ready_jobs_no_bound_root_owns_do_not_starve_the_jobs_behind_them() {
    // Unroutable jobs stay Ready for their queue deadline and sort first by deadline. A pass must still reach the routable job behind a full page of them.
    let rig = Rig::open().await;
    let now = now_ms();
    let unbound = "c".repeat(64);
    for index in 0..daemon::memory_reviewer::worker::JOBS_PER_PASS {
        rig.ready_history_summarizer_job_tagged(now, &unbound, &format!("orphan-{index}"));
    }
    let identity = rig.ready_history_summarizer_job_tagged(now + 1, PROJECT_DIGEST, "routable");
    let worker = rig.worker();
    rig.write_activation();

    assert_eq!(worker.pass(&CancellationToken::new()).await, 1);
    assert_eq!(
        rig.store
            .lookup_memory_reviewer_receipt(PROJECT, &identity)
            .unwrap()
            .expect("the routable job ran")
            .terminal,
        Some(MemoryReviewerReceiptTerminal::Abstained)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_record_naming_another_providers_credential_closes_the_gate() {
    // The sender speaks Anthropic's protocol and writes the named credential into `x-api-key`. A record naming the OpenAI secret, fingerprint and all, must close the gate rather than send that secret to Anthropic.
    let mut rig = Rig::open().await;
    let now = now_ms();
    let identity = rig.ready_history_summarizer_job(now);
    let host = rig.host_with(&[(CREDENTIAL, SECRET), ("OPENAI_API_KEY", "sk-openai")]);
    host.credential_identities
        .set(BTreeMap::from([
            (CREDENTIAL.to_string(), CREDENTIAL_IDENTITY.to_string()),
            ("OPENAI_API_KEY".to_string(), "hmac-of-openai".to_string()),
        ]))
        .unwrap();
    let worker = rig.worker_for(host, vec![rig.root("project", PROJECT_DIGEST)]);
    rig.write_activation_naming("OPENAI_API_KEY", "hmac-of-openai");

    assert_eq!(worker.pass(&CancellationToken::new()).await, 0);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Closed("unknown_credential")
    );
    assert!(
        rig.store
            .lookup_memory_reviewer_receipt(PROJECT, &identity)
            .unwrap()
            .is_none()
    );
    assert_eq!(rig.peer.connection_count(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_root_moved_to_another_project_after_the_pass_began_is_not_dispatched() {
    // The pass snapshots root-to-project routes once. A root rebound to another project before its job is claimed must not be read or staged under the stale project.
    let mut rig = Rig::open().await;
    let now = now_ms();
    let identity = rig.ready_history_summarizer_job(now);
    let root = rig.root("project", PROJECT_DIGEST);
    let worker = rig.worker_with_roots(vec![root.clone()]);
    rig.write_activation();
    rig.bind_route(&root.project_root, "git:other");

    assert_eq!(worker.pass(&CancellationToken::new()).await, 0);
    assert!(rig.is_unclaimed(PROJECT, &identity));
    assert_eq!(rig.peer.connection_count(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cancelled_worker_loop_returns_before_the_stores_are_released() {
    // The daemon joins the worker under its task tracker before it releases the stores; the loop must return on cancellation from its idle wait, not after the next interval.
    let rig = Rig::open().await;
    let worker = rig.worker();
    let cancel = CancellationToken::new();
    let running = tokio::spawn(daemon::memory_reviewer::worker::run(worker, cancel.clone()));
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    cancel.cancel();
    tokio::time::timeout(std::time::Duration::from_secs(5), running)
        .await
        .expect("the loop returns on cancellation")
        .unwrap();
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Closed("missing")
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_receipt_left_in_progress_is_taken_over_at_the_next_generation_and_settled() {
    // Another worker's run began the receipt a minute ago and never settled: its claim has lapsed, its receipt is in progress at generation 1. While that claim was live the job was fenced; once it lapsed, the next pass takes the receipt over under its own claim at generation 2 and settles it, so an abandoned run never wedges a job behind a stale fence.
    let mut rig = Rig::open().await;
    let now = now_ms() - 60_000;
    let identity = rig.ready_history_summarizer_job(now);
    let memory_store::LeaseAcquireOutcome::Claim { claim, .. } = rig
        .store
        .acquire_memory_reviewer_task(
            PROJECT,
            "acq-other",
            "worker-b",
            0,
            i64::try_from(rig.generation).unwrap(),
            &identity,
            now,
        )
        .unwrap()
    else {
        panic!("the job is claimed")
    };
    let memory_store::memory_reviewer_ledger::MemoryReviewerBeginOutcome::Begun(abandoned) = rig
        .store
        .begin_memory_reviewer_receipt(
            PROJECT,
            &identity,
            &rig.kernel_incarnation,
            &claim.claim_id,
            now,
        )
        .unwrap()
    else {
        panic!("the receipt begins")
    };
    assert_eq!(abandoned.generation, 1);
    let worker = rig.worker();
    rig.write_activation();
    assert_eq!(worker.pass(&CancellationToken::new()).await, 1);
    let receipt = rig
        .store
        .lookup_memory_reviewer_receipt(PROJECT, &identity)
        .unwrap()
        .unwrap();
    assert_eq!(
        receipt.generation, 2,
        "the takeover advanced the generation"
    );
    assert_ne!(
        receipt.claim_id, claim.claim_id,
        "under the taker's own claim"
    );
    assert_eq!(
        receipt.terminal,
        Some(MemoryReviewerReceiptTerminal::Abstained)
    );
    assert_eq!(rig.peer.connection_count(), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_closed_gate_reports_the_mismatched_term_and_its_live_value_once_per_change() {
    // The owner fills the record in against the running deployment, so a mismatch has to say which term differs and what the deployment's value is; the status block carries only the closed kind. The reason is reported when it changes, not on every pass, and a matching record clears it.
    let rig = Rig::open().await;
    let worker = rig.worker();
    let cancel = CancellationToken::new();
    let mut record = rig.activation_record();
    record["kernel_incarnation"] = serde_json::json!("another-kernel");
    rig.write_activation_record(record.clone());
    assert_eq!(worker.pass(&cancel).await, 0);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Closed("identity_mismatch")
    );
    let reason = format!(
        "activation record names another kernel incarnation; the live value is {}",
        rig.kernel_incarnation
    );
    assert_eq!(rig.status.closed_reason(), Some(reason.clone()));
    assert_eq!(worker.pass(&cancel).await, 0);
    assert_eq!(rig.status.closed_reason(), Some(reason));

    // The credential fingerprint is derived from the secret, so its live value is never reported.
    record["kernel_incarnation"] = serde_json::json!(rig.kernel_incarnation);
    record["credential_fingerprint"] = serde_json::json!("fp-other");
    rig.write_activation_record(record);
    assert_eq!(worker.pass(&cancel).await, 0);
    assert_eq!(
        rig.status.closed_reason(),
        Some("activation record names another credential".to_string())
    );

    rig.write_activation();
    assert_eq!(worker.pass(&cancel).await, 0, "no job is ready");
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Open
    );
    assert_eq!(rig.status.closed_reason(), None);
}

/// The Memory Store baseline digest of the preceding store baseline.
const PRIOR_MEMSTORE_BASELINE_DIGEST: &str =
    "70babc6b334441e5f52234100ff155c9d1a76d31c4f72c678b984d40a21b5d07";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_record_written_for_the_prior_memory_store_baseline_closes_the_gate_naming_the_term() {
    // The worker logs exactly the reason it records, once per change of reason.
    let rig = Rig::open().await;
    let worker = rig.worker();
    let cancel = CancellationToken::new();
    assert_ne!(
        memory_store::baseline_digest(),
        PRIOR_MEMSTORE_BASELINE_DIGEST
    );
    let mut record = rig.activation_record();
    record["memstore_baseline_digest"] = serde_json::json!(PRIOR_MEMSTORE_BASELINE_DIGEST);
    rig.write_activation_record(record);
    assert_eq!(worker.pass(&cancel).await, 0);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Closed("identity_mismatch")
    );
    assert_eq!(
        rig.status.closed_reason(),
        Some(format!(
            "activation record names another memory store baseline; the live value is {}",
            memory_store::baseline_digest()
        ))
    );

    rig.write_activation();
    assert_eq!(worker.pass(&cancel).await, 0, "no job is ready");
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Open
    );
}

/// The scanner ruleset version of the build before the rules for passphrases: the scanner's semantic
/// digest version was 13.
const PRIOR_SCANNER_RULESET_VERSION: &str = "0.1.0:13:3d2869011138cd7812a12f893dc93635a961b0d7";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_record_written_for_the_prior_scanner_ruleset_closes_the_gate_naming_the_term() {
    // A deployment that upgrades the daemon and keeps its activation record: the worker sends
    // nothing, the status reports the closed kind, and the log names the term and the live value.
    let mut rig = Rig::open().await;
    let identity = rig.ready_history_summarizer_job(now_ms());
    let worker = rig.worker();
    let cancel = CancellationToken::new();
    let live = context_core::redaction::detector_revision();
    assert_ne!(live, PRIOR_SCANNER_RULESET_VERSION);
    let mut record = rig.activation_record();
    record["scanner_ruleset_version"] = serde_json::json!(PRIOR_SCANNER_RULESET_VERSION);
    rig.write_activation_record(record);
    assert_eq!(worker.pass(&cancel).await, 0);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Closed("identity_mismatch")
    );
    assert_eq!(
        rig.status.closed_reason(),
        Some(format!(
            "activation record names another scanner ruleset version; the live value is {live}"
        ))
    );
    assert!(rig.is_unclaimed(PROJECT, &identity));
    assert_eq!(rig.peer.connection_count(), 0);

    rig.write_activation();
    assert_eq!(worker.pass(&cancel).await, 1, "the waiting job runs");
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Open
    );
    assert!(
        rig.store
            .lookup_memory_reviewer_receipt(PROJECT, &identity)
            .unwrap()
            .is_some()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_gate_stays_closed_until_the_host_has_derived_the_credential_identities() {
    // The record names the credential by the keyed identity the host derives once the incarnation key exists; before that nothing can vouch for the named credential, so a matching record must not open the gate.
    let rig = Rig::open().await;
    let now = now_ms();
    let identity = rig.ready_history_summarizer_job(now);
    let host = rig.host();
    let worker = rig.worker_for(Arc::clone(&host), vec![rig.root("project", PROJECT_DIGEST)]);
    rig.write_activation();
    let cancel = CancellationToken::new();

    assert_eq!(worker.pass(&cancel).await, 0);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Closed("unreadable")
    );
    assert!(
        rig.store
            .lookup_memory_reviewer_receipt(PROJECT, &identity)
            .unwrap()
            .is_none()
    );

    host.credential_identities
        .set(BTreeMap::from([(
            CREDENTIAL.to_string(),
            CREDENTIAL_IDENTITY.to_string(),
        )]))
        .unwrap();
    assert_eq!(worker.pass(&cancel).await, 1);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Open
    );
}

/// A scripted 401, 403, or another reported model ends its run after one charged attempt and latches the gate through the worker's own pass: the second Ready job is left unclaimed, a later pass under the still-valid record claims nothing, and passes with the status forced open and the record removed stay `unavailable` and connect to nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rejected_attempt_latches_the_gate_through_the_pass() {
    let unauthorized = json_response(
        "401 Unauthorized",
        r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#,
        "",
    );
    let forbidden = json_response(
        "403 Forbidden",
        r#"{"type":"error","error":{"type":"permission_error","message":"denied"}}"#,
        "",
    );
    // The record names `claude-test`; the peer reports `claude-canonical-1`.
    let substitute = text_response("unused");
    let cases = [
        (unauthorized, Rejection::Status(401)),
        (forbidden, Rejection::Status(403)),
        (
            substitute,
            Rejection::ModelMismatch {
                reported: Some("claude-canonical-1".to_string()),
                expected: "claude-test".to_string(),
            },
        ),
    ];
    for (response, rejection) in cases {
        let mut rig = Rig::open().await;
        let now = now_ms();
        let first = rig.ready_memory_job(now, "bun builds the workspace");
        let second = rig.ready_memory_job(now, "cargo builds the daemon crate");
        rig.write_activation();
        let worker = rig.worker();
        let cancel = CancellationToken::new();
        let server = rig.peer.serve_script(vec![response]);
        assert_eq!(worker.pass(&cancel).await, 0, "{rejection}");
        // The closed reason carries the rejection the log line names; the named scan below covers it.
        let reason = rig.status.closed_reason().unwrap_or_default();
        assert!(reason.contains("provider rejected an attempt"), "{reason}");
        assert_eq!(server.await.unwrap().len(), 1, "{rejection}");
        assert_eq!(worker.rejection.get(), Some(&rejection));
        assert_eq!(
            rig.status.reported().activation_state.0,
            ActivationState::Closed("unavailable")
        );
        let charged: Vec<_> = [&first, &second]
            .iter()
            .flat_map(|identity| {
                rig.store
                    .list_memory_reviewer_attempts(PROJECT, identity)
                    .unwrap()
            })
            .collect();
        assert_eq!(charged.len(), 1, "{rejection}");
        let untouched = [&first, &second]
            .iter()
            .filter(|identity| {
                rig.store
                    .lookup_memory_reviewer_receipt(PROJECT, identity)
                    .unwrap()
                    .is_none()
            })
            .count();
        assert_eq!(untouched, 1, "{rejection}: the other job is left unclaimed");

        // With the owner's record still valid, the latched pass claims nothing.
        rig.status.set_activation(ActivationState::Open);
        assert_eq!(worker.pass(&cancel).await, 0, "{rejection}");
        assert_eq!(
            rig.status.reported().activation_state.0,
            ActivationState::Closed("unavailable")
        );
        let begun = [&first, &second]
            .iter()
            .filter(|identity| {
                rig.store
                    .lookup_memory_reviewer_receipt(PROJECT, identity)
                    .unwrap()
                    .is_some()
            })
            .count();
        assert_eq!(begun, 1, "{rejection}: no further job is claimed");

        std::fs::remove_file(rig.home.join(ACTIVATION_DIR).join(IDENTITY_RECORD)).unwrap();
        for _ in 0..2 {
            rig.status.set_activation(ActivationState::Open);
            assert_eq!(worker.pass(&cancel).await, 0);
            assert_eq!(
                rig.status.reported().activation_state.0,
                ActivationState::Closed("unavailable"),
                "{rejection}: the latch is read before the record"
            );
        }
        assert_eq!(
            rig.peer.connections.load(Ordering::SeqCst),
            1,
            "{rejection}"
        );

        // A restarted worker reads the renewed record again and runs the jobs.
        rig.peer = Peer::start().await;
        rig.write_activation();
        let body = r#"{"id":"msg_1","type":"message","role":"assistant","model":"claude-test","content":[{"type":"text","text":"{\"v\":1,\"step\":{\"kind\":\"abstain\",\"reason\":\"enough\"}}"}],"stop_reason":"end_turn","usage":{"input_tokens":3,"output_tokens":4}}"#;
        let server = rig
            .peer
            .serve_script(vec![json_response("200 OK", body, "")]);
        let restarted = rig.worker();
        assert!(restarted.pass(&cancel).await > 0, "{rejection}");
        assert_eq!(server.await.unwrap().len(), 1, "{rejection}");
        assert_eq!(
            rig.status.reported().activation_state.0,
            ActivationState::Open,
            "{rejection}"
        );
        assert_no_secret_at_rest(&rig, &[SECRET]);
    }
}

const AWS_KEY_ID: &str = "AKIDEXAMPLE";
const AWS_SECRET: &str = "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY";
const AWS_TOKEN: &str = "session-token-example";
const BEDROCK_MODEL_ID: &str = "us.anthropic.claude-test-v1:0";
const CONNECTION_KEY: [u8; 32] = [7; 32];

impl Rig {
    /// A host whose envelope carries only the Bedrock row, with the identity the selection file records for it under `CONNECTION_KEY`.
    fn bedrock_host(&self, access_key_id: &str, secret: &str) -> Arc<MemoryReviewerHost> {
        let host = self.host_with(&[
            ("AWS_ACCESS_KEY_ID", access_key_id),
            ("AWS_SECRET_ACCESS_KEY", secret),
            ("AWS_SESSION_TOKEN", AWS_TOKEN),
            ("AWS_REGION", REGION),
        ]);
        host.credential_identities
            .set(BTreeMap::from([(
                "AWS_ACCESS_KEY_ID".to_string(),
                bedrock_credential_identity(&CONNECTION_KEY, REGION, access_key_id),
            )]))
            .unwrap();
        host
    }

    /// The owner's schema 2 record naming Bedrock on the rig's peer for `access_key_id`.
    fn write_bedrock_activation(&self, access_key_id: &str) {
        let mut record = self.activation_record_naming(
            "AWS_ACCESS_KEY_ID",
            &bedrock_credential_identity(&CONNECTION_KEY, REGION, access_key_id),
        );
        record["schema"] = serde_json::json!(BEDROCK_IDENTITY_SCHEMA);
        record["model_id"] = serde_json::json!(BEDROCK_MODEL_ID);
        record["provider"] = serde_json::json!(format!(
            "localhost/model/{BEDROCK_MODEL_ID}/invoke@bedrock-2023-05-31"
        ));
        self.write_activation_record(record);
    }
}

/// The named secret scan (SB-P31): no byte of any secret in any file under the rig's homes and stores, which hold every marker, ledger row, receipt, and record, nor in the status the worker reports.
fn assert_no_secret_at_rest(rig: &Rig, secrets: &[&str]) {
    fn walk(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, files);
            } else {
                files.push(path);
            }
        }
    }
    let mut files = Vec::new();
    for dir in &rig._dirs {
        walk(dir.path(), &mut files);
    }
    assert!(!files.is_empty());
    for file in files {
        let bytes = std::fs::read(&file).unwrap_or_default();
        for secret in secrets {
            assert!(
                !bytes
                    .windows(secret.len())
                    .any(|window| window == secret.as_bytes()),
                "{} holds a secret",
                file.display()
            );
        }
    }
    let status = format!(
        "{:?}{:?}",
        rig.status.reported(),
        rig.status.closed_reason()
    );
    for secret in secrets {
        assert!(!status.contains(secret), "the status names a secret");
    }
}

/// A response reporting `model` whose text is an abstain step, so the run settles after one send.
fn abstaining_as(model: &str) -> Vec<u8> {
    let body = format!(
        r#"{{"id":"msg_1","type":"message","role":"assistant","model":"{model}","content":[{{"type":"text","text":"{{\"v\":1,\"step\":{{\"kind\":\"abstain\",\"reason\":\"enough\"}}}}"}}],"stop_reason":"end_turn","usage":{{"input_tokens":3,"output_tokens":4}}}}"#
    );
    json_response("200 OK", &body, "")
}

/// With only the Bedrock row in the envelope and a schema 2 record, the gate opens and a review completes through a signed `InvokeModel`; nothing reads an Anthropic key, and the AWS secret never reaches the wire. A Bedrock 401 latches the gate after its one charged attempt.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bedrock_only_deployment_completes_a_review_through_invoke_model() {
    let mut rig = Rig::open().await;
    let now = now_ms();
    let first = rig.ready_memory_job(now, "bun builds the workspace");
    rig.write_bedrock_activation(AWS_KEY_ID);
    let worker = rig.worker_for(
        rig.bedrock_host(AWS_KEY_ID, AWS_SECRET),
        vec![rig.root("project", PROJECT_DIGEST)],
    );
    let cancel = CancellationToken::new();
    let server = rig.peer.serve_script(vec![abstaining_as("claude-test")]);
    assert_eq!(worker.pass(&cancel).await, 1);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Open
    );
    let observed = server.await.unwrap();
    assert_eq!(observed.len(), 1);
    let head = observed[0].head.to_ascii_lowercase();
    assert!(
        observed[0]
            .head
            .starts_with("POST /model/us.anthropic.claude-test-v1%3A0/invoke HTTP/1.1\r\n"),
        "{}",
        observed[0].head
    );
    assert!(head.contains("authorization: aws4-hmac-sha256 credential=akidexample/"));
    assert!(head.contains(&format!("x-amz-security-token: {AWS_TOKEN}")));
    assert!(!head.contains("x-api-key"));
    let wire = format!(
        "{}{}",
        observed[0].head,
        String::from_utf8_lossy(&observed[0].body)
    );
    assert!(!wire.contains(AWS_SECRET));
    let attempts = rig
        .store
        .list_memory_reviewer_attempts(PROJECT, &first)
        .unwrap();
    assert_eq!(attempts.len(), 1);
    assert_eq!(
        attempts[0].marker.provider,
        format!("localhost/model/{BEDROCK_MODEL_ID}/invoke@bedrock-2023-05-31")
    );
    assert_eq!(
        attempts[0].marker.credential_id,
        bedrock_credential_identity(&CONNECTION_KEY, REGION, AWS_KEY_ID)
    );

    // The signed digest is the marker's digest of the bytes sent.
    let content_sha = observed[0]
        .head
        .split("\r\n")
        .find_map(|line| line.strip_prefix("x-amz-content-sha256: "))
        .unwrap()
        .to_string();
    assert_eq!(content_sha, attempts[0].marker.body_digest);
    assert_eq!(
        format!("{:x}", sha2::Sha256::digest(&observed[0].body)),
        content_sha
    );
    assert_no_secret_at_rest(&rig, &[AWS_SECRET, AWS_TOKEN]);
}

/// A Bedrock 401, 403, another reported model, or none latches the gate after one charged attempt, with no secret at rest anywhere.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_bedrock_rejection_latches_the_gate_after_one_charged_attempt() {
    let cases = [
        (
            json_response(
                "401 Unauthorized",
                r#"{"message":"The security token included in the request is invalid."}"#,
                "",
            ),
            Rejection::Status(401),
        ),
        (
            json_response("403 Forbidden", r#"{"message":"denied"}"#, ""),
            Rejection::Status(403),
        ),
        (
            abstaining_as("claude-3-sonnet-20240229"),
            Rejection::ModelMismatch {
                reported: Some("claude-3-sonnet-20240229".to_string()),
                expected: "claude-test".to_string(),
            },
        ),
        // The record's `model` holds no version, and the path asks for `v1:0`.
        (
            abstaining_as("anthropic.claude-test-v2:1"),
            Rejection::ModelMismatch {
                reported: Some("anthropic.claude-test-v2:1".to_string()),
                expected: "claude-test".to_string(),
            },
        ),
    ];
    for (response, rejection) in cases {
        let mut rig = Rig::open().await;
        let now = now_ms();
        let first = rig.ready_memory_job(now, "bun builds the workspace");
        let second = rig.ready_memory_job(now, "cargo builds the daemon crate");
        rig.write_bedrock_activation(AWS_KEY_ID);
        let worker = rig.worker_for(
            rig.bedrock_host(AWS_KEY_ID, AWS_SECRET),
            vec![rig.root("project", PROJECT_DIGEST)],
        );
        let cancel = CancellationToken::new();
        let server = rig.peer.serve_script(vec![response]);
        assert_eq!(worker.pass(&cancel).await, 0, "{rejection}");
        // The closed reason carries the rejection the log line names; the named scan below covers it.
        let reason = rig.status.closed_reason().unwrap_or_default();
        assert!(reason.contains("provider rejected an attempt"), "{reason}");
        assert_eq!(server.await.unwrap().len(), 1, "{rejection}");
        assert_eq!(worker.rejection.get(), Some(&rejection));
        assert_eq!(
            rig.status.reported().activation_state.0,
            ActivationState::Closed("unavailable")
        );
        let charged: usize = [&first, &second]
            .iter()
            .map(|identity| {
                rig.store
                    .list_memory_reviewer_attempts(PROJECT, identity)
                    .unwrap()
                    .len()
            })
            .sum();
        assert_eq!(charged, 1, "{rejection}");
        assert_eq!(worker.pass(&cancel).await, 0);
        assert_eq!(
            rig.peer.connections.load(Ordering::SeqCst),
            1,
            "{rejection}"
        );
        assert_no_secret_at_rest(&rig, &[AWS_SECRET, AWS_TOKEN]);
        let error = format!("{:?} {rejection}", worker.rejection.get());
        assert!(!error.contains(AWS_SECRET) && !error.contains(AWS_TOKEN));
        rig.peer = Peer::start().await;
    }
}

/// An envelope with both rows pairs each record with its own provider: a schema 2 record signs with AWS keys and sends no `x-api-key`; a schema 1 record sends the Anthropic key and nothing of AWS's.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_envelope_with_both_rows_sends_each_provider_only_its_own_credential() {
    for bedrock in [true, false] {
        let mut rig = Rig::open().await;
        let now = now_ms();
        rig.ready_memory_job(now, "bun builds the workspace");
        let host = rig.host_with(&[
            (CREDENTIAL, SECRET),
            ("AWS_ACCESS_KEY_ID", AWS_KEY_ID),
            ("AWS_SECRET_ACCESS_KEY", AWS_SECRET),
            ("AWS_SESSION_TOKEN", AWS_TOKEN),
            ("AWS_REGION", REGION),
        ]);
        host.credential_identities
            .set(BTreeMap::from([
                (CREDENTIAL.to_string(), CREDENTIAL_IDENTITY.to_string()),
                (
                    "AWS_ACCESS_KEY_ID".to_string(),
                    bedrock_credential_identity(&CONNECTION_KEY, REGION, AWS_KEY_ID),
                ),
            ]))
            .unwrap();
        if bedrock {
            rig.write_bedrock_activation(AWS_KEY_ID);
        } else {
            rig.write_activation();
        }
        let worker = rig.worker_for(host, vec![rig.root("project", PROJECT_DIGEST)]);
        let server = rig.peer.serve_script(vec![abstaining_as("claude-test")]);
        assert_eq!(worker.pass(&CancellationToken::new()).await, 1, "{bedrock}");
        let observed = server.await.unwrap();
        let head = observed[0].head.to_ascii_lowercase();
        let wire = format!(
            "{}{}",
            observed[0].head,
            String::from_utf8_lossy(&observed[0].body)
        );
        assert!(!wire.contains(AWS_SECRET));
        if bedrock {
            assert!(
                !head.contains("x-api-key") && !wire.contains(SECRET),
                "{head}"
            );
            assert!(head.contains("authorization: aws4-hmac-sha256"));
        } else {
            assert!(
                !head.contains("authorization") && !head.contains("x-amz-"),
                "{head}"
            );
            assert!(!wire.contains(AWS_TOKEN) && !wire.contains(AWS_KEY_ID));
            assert!(head.contains(&format!("x-api-key: {SECRET}")));
        }
        rig.peer = Peer::start().await;
    }
}

/// A schema 2 record whose `model_id` names another model than its `provider` term closes the gate as an identity mismatch and dials nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_schema_2_record_whose_model_id_differs_from_its_provider_term_stays_closed() {
    let mut rig = Rig::open().await;
    rig.ready_memory_job(now_ms(), "bun builds the workspace");
    let mut record = rig.activation_record_naming(
        "AWS_ACCESS_KEY_ID",
        &bedrock_credential_identity(&CONNECTION_KEY, REGION, AWS_KEY_ID),
    );
    record["schema"] = serde_json::json!(BEDROCK_IDENTITY_SCHEMA);
    record["model_id"] = serde_json::json!("us.anthropic.claude-other-v1:0");
    record["provider"] = serde_json::json!(format!(
        "localhost/model/{BEDROCK_MODEL_ID}/invoke@bedrock-2023-05-31"
    ));
    rig.write_activation_record(record);
    let worker = rig.worker_for(
        rig.bedrock_host(AWS_KEY_ID, AWS_SECRET),
        vec![rig.root("project", PROJECT_DIGEST)],
    );
    assert_eq!(worker.pass(&CancellationToken::new()).await, 0);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Closed("identity_mismatch")
    );
    assert_eq!(rig.peer.connection_count(), 0);
}

/// The Bedrock identity is the region and access key id under the start's connection key: a rotated secret keeps the gate open, a rotated key id closes it as an identity mismatch, and a region outside `[a-z0-9-]` leaves Bedrock undialable, closing only the reviewer gate as `unavailable`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_bedrock_identity_follows_the_key_id_and_region() {
    let mut rig = Rig::open().await;
    rig.write_bedrock_activation(AWS_KEY_ID);
    let cancel = CancellationToken::new();
    let rotated_secret = rig.worker_for(
        rig.bedrock_host(AWS_KEY_ID, "a-rotated-secret"),
        vec![rig.root("project", PROJECT_DIGEST)],
    );
    assert_eq!(rotated_secret.pass(&cancel).await, 0);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Open
    );

    let rotated_key = rig.worker_for(
        rig.bedrock_host("AKIDROTATED", AWS_SECRET),
        vec![rig.root("project", PROJECT_DIGEST)],
    );
    assert_eq!(rotated_key.pass(&cancel).await, 0);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Closed("identity_mismatch")
    );

    let invalid_region = Arc::new(Worker {
        providers: Providers::at(rig.endpoint(), rig.endpoint(), "US_EAST_1"),
        ..Arc::into_inner(rig.worker_for(
            rig.bedrock_host(AWS_KEY_ID, AWS_SECRET),
            vec![rig.root("project", PROJECT_DIGEST)],
        ))
        .unwrap()
    });
    assert_eq!(invalid_region.pass(&cancel).await, 0);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Closed("unavailable")
    );
    assert_eq!(rig.peer.connection_count(), 0);
    // The derivation reads exactly the region and the key id.
    assert_ne!(
        bedrock_credential_identity(&CONNECTION_KEY, "us-west-2", AWS_KEY_ID),
        bedrock_credential_identity(&CONNECTION_KEY, REGION, AWS_KEY_ID)
    );
    assert_ne!(
        bedrock_credential_identity(&[8; 32], REGION, AWS_KEY_ID),
        bedrock_credential_identity(&CONNECTION_KEY, REGION, AWS_KEY_ID)
    );
}

/// U8's eligibility witness: a commit published through the Git publisher is repository-backed evidence the production policy makes Remote-eligible. The production selector function, given the test-only `git_commits` class because `MEMORY_CLASSES` walks only the decision-derived classes, picks it under production policy versions; the store primitives the scheduler's selection slot composes (its lease, frozen page, and atomic enqueue under the slot's own identities) admit it; and the production worker runs it through the coordinator to a scripted, non-abstaining `retain` that cites the subject. The completed receipt selects a readable proposal over the memory at its unchanged tokens, and the Kernel tip does not move. The production-class positive witness stays gated with `PRODUCTION_SELECTION_OPEN`; the production refusal and decision-derived fixture witnesses follow at the end of this file.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_selected_repository_commit_reaches_a_readable_non_abstaining_proposal() {
    let mut rig = Rig::open().await;
    let now = now_ms();
    let (object_id, detail) = rig.publish_memory(now, "bun builds the workspace");
    let tip_before = rig.kernel.tip().unwrap();
    let before = rig
        .kernel
        .observation_for_object_as_of(&object_id, tip_before)
        .unwrap();

    // The production selector over the repository-backed class, judged by the Remote fold.
    let page = rig.select(&[OccurrenceClass::GitCommits]);
    assert_eq!(page.references.len(), 1);
    rig.enqueue_selection(&page, now);
    let identity = page.references[0].causal_identity().unwrap();

    rig.write_activation();
    let worker = rig.worker();
    let server = rig.peer.serve_script(vec![stepping_as(
        "claude-test",
        r#"{"v":1,"step":{"kind":"propose","action":"retain","new_text":null,"support":[{"alias":"ref-1"}],"contradictions":[],"limitations":["only the commit itself was read"],"uncertainty":"medium"}}"#,
    )]);
    assert_eq!(worker.pass(&CancellationToken::new()).await, 1);
    assert_eq!(server.await.unwrap().len(), 1, "one physical request");
    let receipt = rig
        .store
        .lookup_memory_reviewer_receipt(PROJECT, &identity)
        .unwrap()
        .unwrap();
    assert_eq!(
        receipt.terminal,
        Some(MemoryReviewerReceiptTerminal::Complete),
        "a non-abstaining terminal"
    );
    let selected = daemon::memory_reviewer::settlement::read_selected_proposal(
        &rig.kernel,
        &rig.store,
        PROJECT,
        &identity,
        now_ms(),
    )
    .unwrap();
    let proposal = &selected.proposal;
    assert_eq!(proposal.action, kernel::ProposalAction::Retain);
    let kernel::ProposalTarget::Memory(target) = &proposal.target else {
        panic!("{:?}", proposal.target)
    };
    assert_eq!(target.object_id, object_id);
    assert_eq!(
        target.source_revision,
        detail.revision.parse::<i64>().unwrap()
    );
    assert_eq!(
        proposal
            .support
            .iter()
            .map(|reference| reference.evidence_id.as_str())
            .collect::<Vec<_>>(),
        vec![detail.evidence_id.as_str()],
        "the proposal cites the disclosed commit"
    );
    // No canonical change: the descriptor reads the same at the new tip as before the run.
    assert_eq!(rig.kernel.tip().unwrap(), tip_before, "no canonical commit");
    let after = rig
        .kernel
        .observation_for_object_as_of(&object_id, tip_before)
        .unwrap();
    assert_eq!(before, after);
}

/// The positive control validates the connection counter used by the zero-connection witnesses.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unserved_peer_counts_a_connection_it_never_answered() {
    let mut peer = Peer::start().await;
    assert_eq!(peer.connection_count(), 0);
    drop(std::net::TcpStream::connect(("127.0.0.1", peer.port)).unwrap());
    assert_eq!(peer.connection_count(), 1);
    assert_eq!(
        peer.connection_count(),
        1,
        "a drained connection is counted once"
    );
}

// Both witnesses below describe the closed production gate; opening it must rewrite them, and a constant assertion makes that a compile error rather than a silent pass.
const _: () = assert!(!PRODUCTION_SELECTION_OPEN);

/// #725's production refusal witness. Production `MEMORY_CLASSES`, with no class override, over the descriptors the production claim materializer publishes: two `canonical_claims` forms and one `promoted_memory` form of one decision. Each is live, permitted to a local reader, and denied the Remote destination because its artifact is `Sensitive`; the production selector judges by the Remote fold, so it admits none of them and the walk ends. Admitting the inputs the selector would have frozen anyway, through the selection slot's own frozen-page primitive, the production worker resolves every subject through its originating decision and settles `owner_sensitive` before any request: no attempt row, no connection, a `not_selected` read, and no Kernel commit.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn production_classes_are_refused_the_remote_model_at_selection_and_in_the_coordinator() {
    use daemon::memory_reviewer::settlement::ReadRefusal;
    let mut rig = Rig::open().await;
    let now = now_ms();
    let decision = rig.materialize_decision(now);
    let descriptors = rig.live_descriptors(MEMORY_CLASSES);
    assert_eq!(
        descriptors
            .iter()
            .map(|(class, row)| (class.code(), row.detail.representation.as_str()))
            .collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from([
            ("canonical_claims", "decision_summary"),
            ("canonical_claims", "rationale"),
            ("promoted_memory", "summary"),
        ]),
        "every production form of the decision is live"
    );
    for (class, row) in &descriptors {
        assert_eq!(
            daemon::memory_reviewer::broker::originating_decision(*class, &row.detail.identity),
            Some(decision.as_str()),
            "{class:?} names the decision it was materialized from"
        );
        let handle = kernel::ArtifactHandle {
            digest: row.detail.artifact_digest.clone(),
            evidence_id: row.detail.evidence_id.clone(),
        };
        assert_eq!(
            rig.kernel
                .artifact_eligibility(&handle, kernel::ArtifactDestination::Remote)
                .unwrap(),
            kernel::ArtifactEligibility::Denied(kernel::EligibilityDeniedReason::SensitiveRemote),
            "{class:?}"
        );
    }
    // The selector's own judgement over the same rows: every row is permitted locally and denied only for the Remote destination, so the empty page below is the Remote fold's refusal and nothing else.
    let candidates: Vec<kernel::EligibilityCandidate> = descriptors
        .iter()
        .map(|(_, row)| kernel::EligibilityCandidate {
            object_id: row.object_id.clone(),
            source_revision: row.detail.revision.parse().unwrap(),
            artifact_digest: Some(row.detail.artifact_digest.clone()),
        })
        .collect();
    let judge = |destination| {
        rig.kernel
            .judge_surface_eligibility_within_budget(
                &kernel::ProjectScope::new(PROJECT_DIGEST).unwrap(),
                destination,
                kernel::Surface::ExplicitSearch,
                &candidates,
                &kernel::applicability::EvalBudget::unbounded(),
            )
            .unwrap()
            .verdicts
    };
    assert!(
        judge(kernel::ArtifactDestination::Local)
            .iter()
            .all(|verdict| verdict.permits())
    );
    assert!(
        judge(kernel::ArtifactDestination::Remote)
            .iter()
            .all(|verdict| verdict.verdict == kernel::EligibilityVerdict::ProviderSensitive)
    );
    let mut objects = vec![decision.clone()];
    objects.extend(descriptors.iter().map(|(_, row)| row.object_id.clone()));
    let (tip_before, before) = rig.kernel.object_states(&objects).unwrap();

    let page = rig.select(MEMORY_CLASSES);
    assert!(page.references.is_empty(), "the Remote fold admits none");
    assert_eq!(
        page.next_cursor, None,
        "both classes were walked to the end"
    );

    // The inputs the selector freezes for a descriptor: its memory at its revision, the fixed question, its own evidence available, and the production policy versions. The decision cites no evidence, so no linked rows join them.
    assert!(
        rig.kernel
            .linked_decision_evidence_within_budget(
                &decision,
                tip_before,
                std::num::NonZeroUsize::new(8).unwrap(),
                &kernel::applicability::EvalBudget::unbounded(),
            )
            .unwrap()
            .is_empty()
    );
    let forced = forms::frozen_inputs(&descriptors);
    rig.enqueue_selection(&forced, now);
    rig.write_activation();
    assert_eq!(
        rig.worker().pass(&CancellationToken::new()).await,
        descriptors.len()
    );
    for inputs in &forced.references {
        let identity = inputs.causal_identity().unwrap();
        let receipt = rig
            .store
            .lookup_memory_reviewer_receipt(PROJECT, &identity)
            .unwrap()
            .unwrap();
        // `owner_sensitive` settles only from the broker's `PolicyBlocked`, which a subject that failed to resolve never reaches.
        assert_eq!(
            (receipt.terminal, receipt.abstained_reason),
            (
                Some(MemoryReviewerReceiptTerminal::Abstained),
                Some(AbstainReason::OwnerSensitive)
            ),
            "{:?}",
            inputs.target
        );
        assert!(
            rig.store
                .list_memory_reviewer_attempts(PROJECT, &identity)
                .unwrap()
                .is_empty(),
            "no request-ledger entry"
        );
        let read = daemon::memory_reviewer::settlement::read_selected_proposal(
            &rig.kernel,
            &rig.store,
            PROJECT,
            &identity,
            now_ms(),
        );
        assert!(
            matches!(read, Err(ReadRefusal::NotSelected)),
            "an owner-sensitive abstention has nothing to read: {:?}",
            read.map(|_| ())
        );
    }
    assert_eq!(
        rig.peer.connection_count(),
        0,
        "no connection, accepted or queued"
    );
    assert_eq!(
        rig.kernel.object_states(&objects).unwrap(),
        (tip_before, before),
        "no Kernel commit; the decision and its descriptors are unchanged"
    );
}

/// #725's fixture witness, not production eligibility: the evidence under each descriptor carries repository provenance the test supplies, which no production path issues to a decision's evidence. Through production `MEMORY_CLASSES`, the production selector, the selection slot's enqueue, and the production worker, a `canonical_claims` and a `promoted_memory` form of one decision each reach a selected receipt and a readable, non-abstaining proposal whose target is the originating decision at its exact tokens, never the descriptor. The Kernel tip does not move.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fixture_canonical_and_promoted_forms_reach_readable_proposals_targeting_their_decision() {
    let mut rig = Rig::open().await;
    let now = now_ms();
    let (decision, evidence) = rig.publish_fixture_forms();
    let page = rig.select(MEMORY_CLASSES);
    assert_eq!(page.references.len(), 2, "both forms are selected");
    assert_eq!(
        forms::frozen_inputs(&rig.live_descriptors(MEMORY_CLASSES)).references,
        page.references,
        "the inputs the production witnesses enqueue past the selector are the ones it freezes"
    );
    let mut objects = vec![decision.clone()];
    for inputs in &page.references {
        let ReviewTarget::Memory { object_id, .. } = &inputs.target else {
            panic!("{:?}", inputs.target)
        };
        assert_ne!(*object_id, decision, "the causal input is the descriptor");
        objects.push(object_id.clone());
    }
    let (tip_before, before) = rig.kernel.object_states(&objects).unwrap();
    let decision_state = before[0].as_ref().unwrap();
    let expected_target = (
        decision.as_str(),
        decision_state.object.source_revision,
        decision_state.latest_change_commit_seq.unwrap(),
        tip_before,
    );
    rig.enqueue_selection(&page, now);

    rig.write_activation();
    let retain = stepping_as("claude-test", forms::RETAIN_STEP);
    let server = rig.peer.serve_script(vec![retain.clone(), retain]);
    assert_eq!(rig.worker().pass(&CancellationToken::new()).await, 2);
    assert_eq!(
        server.await.unwrap().len(),
        2,
        "one physical request per job"
    );
    let mut cited = Vec::new();
    for inputs in &page.references {
        let identity = inputs.causal_identity().unwrap();
        let receipt = rig
            .store
            .lookup_memory_reviewer_receipt(PROJECT, &identity)
            .unwrap()
            .unwrap();
        assert_eq!(
            receipt.terminal,
            Some(MemoryReviewerReceiptTerminal::Complete)
        );
        let selected = daemon::memory_reviewer::settlement::read_selected_proposal(
            &rig.kernel,
            &rig.store,
            PROJECT,
            &identity,
            now_ms(),
        )
        .unwrap();
        let proposal = &selected.proposal;
        assert_eq!(proposal.action, kernel::ProposalAction::Retain);
        let kernel::ProposalTarget::Memory(target) = &proposal.target else {
            panic!("{:?}", proposal.target)
        };
        assert_eq!(
            (
                target.object_id.as_str(),
                target.source_revision,
                target.commit_token,
                target.known_as_of,
            ),
            expected_target,
            "{:?} targets the originating decision at its exact tokens",
            inputs.target
        );
        let cited_here: Vec<_> = proposal
            .support
            .iter()
            .map(|reference| reference.evidence_id.clone())
            .collect();
        let own_form: Vec<_> = inputs
            .required_evidence
            .iter()
            .map(|evidence| evidence.evidence_id.clone())
            .collect();
        assert_eq!(
            cited_here, own_form,
            "{:?} cites its own form's evidence",
            inputs.target
        );
        cited.extend(cited_here);
    }
    cited.sort();
    let mut expected_cited = evidence;
    expected_cited.sort();
    assert_eq!(cited, expected_cited, "the two forms cite the two fixtures");
    assert_eq!(
        rig.kernel.object_states(&objects).unwrap(),
        (tip_before, before),
        "no Kernel commit"
    );
}

/// The calls under the owner's record belong to no route, so a project's jobs run only while it has an open route of Pi or OpenCode and each of them states `not_moved` for the record's provider. Else the job stays Ready and unclaimed with the gate open, and nothing connects.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_recorded_review_runs_only_where_each_open_route_calls_the_provider_at_its_own_address()
{
    let mut rig = Rig::open().await;
    let job = rig.ready_memory_job(now_ms(), "bun builds the workspace");
    rig.write_activation();
    let cancel = CancellationToken::new();
    let nothing = states(&[]);
    let another = states(&[("openai", NOT_MOVED), ("amazon-bedrock", NOT_MOVED)]);
    let gateway = states(&[("anthropic", "https://gateway.test/key")]);
    let worker = |routes: Option<Vec<StatedAddresses>>| {
        rig.worker_stating(rig.identified_host(), vec![rig.project()], move |project| {
            assert_eq!(project, PROJECT);
            routes.clone()
        })
    };
    for (case, routes) in [
        ("nobody can tell", None),
        ("no route", Some(vec![])),
        ("a route that states nothing", Some(vec![nothing.clone()])),
        ("a route that states other providers", Some(vec![another])),
        ("a moved route", Some(vec![gateway.clone()])),
        (
            "one that agrees, then one without a word",
            Some(vec![unmoved(), nothing]),
        ),
        (
            "one that is moved, then one that agrees",
            Some(vec![gateway, unmoved()]),
        ),
    ] {
        assert_eq!(worker(routes).pass(&cancel).await, 0, "{case}");
        assert!(rig.is_unclaimed(PROJECT, &job), "{case}");
        assert_eq!(
            rig.status.reported().activation_state.0,
            ActivationState::Open,
            "{case}: the record stays open"
        );
    }
    // What a route states of another provider is no matter of this record.
    let elsewhere = states(&[
        ("anthropic", NOT_MOVED),
        ("openai", "https://gateway.test/o"),
    ]);
    let agreed = worker(Some(vec![unmoved(), elsewhere]));
    assert_eq!(rig.peer.connection_count(), 0);

    let server = rig.peer.serve_script(vec![abstaining_as("claude-test")]);
    assert_eq!(agreed.pass(&cancel).await, 1);
    assert_eq!(server.await.unwrap().len(), 1);
}

/// Each project goes by its own routes, and one that waits stops no other: the one listed behind it is reviewed in the same pass.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_that_waits_for_its_routes_stops_no_other() {
    let mut rig = Rig::open().await;
    let now = now_ms();
    let job = rig.ready_memory_job(now, "bun builds the workspace");
    let (of_waiting, waiting) = rig.other_project(now);
    rig.write_activation();
    let projects = vec![of_waiting, rig.project()];
    let worker = rig.worker_stating(rig.identified_host(), projects, |project| {
        Some(vec![if project == PROJECT {
            unmoved()
        } else {
            states(&[])
        }])
    });
    let server = rig.peer.serve_script(vec![abstaining_as("claude-test")]);
    assert_eq!(worker.pass(&CancellationToken::new()).await, 1);
    assert_eq!(server.await.unwrap().len(), 1);
    assert!(rig.is_unclaimed(OTHER_PROJECT, &waiting));
    assert!(!rig.is_unclaimed(PROJECT, &job));
}

/// Listed ahead of [`PROJECT`].
const OTHER_PROJECT: &str = "git:another";

impl Rig {
    /// Another project with an authority and a root of its own, and a Ready job of it.
    fn other_project(&self, now: i64) -> (ProjectRoute, String) {
        let root = self.root("another", &"b".repeat(64));
        let authority_generation = module_authority(&self.store, OTHER_PROJECT);
        self.bind_route(&root.project_root, OTHER_PROJECT);
        let target = ReviewTarget::Memory {
            object_id: "a-memory-of-the-other-project".to_string(),
            source_revision: 1,
        };
        let job = self.reserve_ready_in(OTHER_PROJECT, now, "another", target);
        let project = ProjectRoute {
            project: OTHER_PROJECT.to_string(),
            authority_generation,
            roots: vec![root],
            ..self.project()
        };
        (project, job)
    }
}

/// The reviewer's own connection dials Bedrock's public address. Where the start named another for the user's calls, a record that names Bedrock has no job run, whatever the routes state, and one that names Anthropic goes on.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_start_that_names_a_bedrock_endpoint_holds_the_recorded_review_of_bedrock_alone() {
    let with_endpoint = |host: Arc<MemoryReviewerHost>| {
        Arc::new(MemoryReviewerHost {
            names_bedrock_endpoint: true,
            ..Arc::into_inner(host).unwrap()
        })
    };
    let mut rig = Rig::open().await;
    let job = rig.ready_memory_job(now_ms(), "bun builds the workspace");
    let cancel = CancellationToken::new();
    let projects = || vec![rig.project()];
    let bedrock = || rig.bedrock_host(AWS_KEY_ID, AWS_SECRET);

    rig.write_bedrock_activation(AWS_KEY_ID);
    let of_bedrock = rig.worker_with_projects(with_endpoint(bedrock()), projects());
    let of_anthropic = rig.worker_with_projects(with_endpoint(rig.identified_host()), projects());
    // Without an endpoint the record's own provider is what the routes are asked for.
    let unstated = rig.worker_stating(bedrock(), projects(), |_| {
        Some(vec![states(&[("anthropic", NOT_MOVED)])])
    });
    assert_eq!(unstated.pass(&cancel).await, 0);
    assert_eq!(of_bedrock.pass(&cancel).await, 0);
    assert_eq!(
        rig.status.reported().activation_state.0,
        ActivationState::Open
    );
    assert!(rig.is_unclaimed(PROJECT, &job));
    assert_eq!(rig.peer.connection_count(), 0);

    rig.write_activation();
    let server = rig.peer.serve_script(vec![abstaining_as("claude-test")]);
    assert_eq!(of_anthropic.pass(&cancel).await, 1);
    assert_eq!(server.await.unwrap().len(), 1);
}

/// A route that opens under a pass counts at the next request, also while that one's connection is made: no request reaches the provider and none is charged, the project's other job stays unclaimed, and the project behind it goes on. The run gives its claim back, so behind the route's close the same worker makes it again, whether it had sent a request or not.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_route_that_opens_under_a_pass_ends_the_calls_at_the_next_request() {
    let answer = || abstaining_as("claude-test");
    let asks_again = || stepping_as("claude-test", "{}");
    const NEVER: usize = usize::MAX;
    struct Case {
        name: &'static str,
        /// The connection from which on the session at a gateway is open; a request opens it too.
        opens_with: usize,
        answers: Vec<Vec<u8>>,
        /// Ahead of the session's close: the runs that settle, the requests, and the receipt's end.
        settled: usize,
        sent: usize,
        ended: Option<MemoryReviewerReceiptTerminal>,
        /// Behind it.
        settled_behind: usize,
    }
    let abstained = Some(MemoryReviewerReceiptTerminal::Abstained);
    for case in [
        Case {
            name: "under the connection",
            opens_with: 1,
            answers: vec![answer()],
            settled: 0,
            sent: 0,
            ended: None,
            settled_behind: 2,
        },
        Case {
            name: "under a run's last request",
            opens_with: NEVER,
            answers: vec![answer()],
            settled: 1,
            sent: 1,
            ended: abstained,
            settled_behind: 1,
        },
        Case {
            name: "between two requests",
            opens_with: NEVER,
            answers: vec![asks_again(), answer()],
            settled: 0,
            sent: 1,
            ended: None,
            settled_behind: 2,
        },
    ] {
        let name = case.name;
        let mut rig = Rig::open().await;
        rig.peer.idle = std::time::Duration::from_secs(30);
        let now = now_ms();
        let jobs = [
            rig.ready_memory_job(now, "bun builds the workspace"),
            rig.ready_memory_job(now, "cargo builds the daemon crate"),
        ];
        let (behind, _) = rig.other_project(now);
        rig.write_activation();
        let cancel = CancellationToken::new();
        let open_from = Arc::new(AtomicUsize::new(case.opens_with));
        let asked_behind = Arc::new(AtomicUsize::new(0));
        let worker = rig.worker_stating(rig.identified_host(), vec![rig.project(), behind], {
            let (open_from, asked_behind) = (Arc::clone(&open_from), Arc::clone(&asked_behind));
            let connections = Arc::clone(&rig.peer.connections);
            move |project| {
                if project != PROJECT {
                    asked_behind.fetch_add(1, Ordering::SeqCst);
                    return Some(vec![]);
                }
                let open = connections.load(Ordering::SeqCst) >= open_from.load(Ordering::SeqCst);
                let gateway = open.then(|| states(&[]));
                Some([Some(unmoved()), gateway].into_iter().flatten().collect())
            }
        });
        let opens = Arc::clone(&open_from);
        let server = rig.peer.serve_script_with(case.answers, move |_| {
            opens.store(0, Ordering::SeqCst);
            Box::pin(async {})
        });
        assert_eq!(worker.pass(&cancel).await, case.settled, "{name}");
        assert_eq!(server.await.unwrap().len(), case.sent, "{name}");
        assert_eq!(
            asked_behind.load(Ordering::SeqCst),
            1,
            "{name}: the next project"
        );
        assert_eq!(
            rig.status.reported().activation_state.0,
            ActivationState::Open,
            "{name}"
        );
        let begun: Vec<&String> = (jobs.iter())
            .filter(|job| !rig.is_unclaimed(PROJECT, job))
            .collect();
        assert_eq!(begun.len(), 1, "{name}");
        let receipt = || rig.store.lookup_memory_reviewer_receipt(PROJECT, begun[0]);
        assert_eq!(receipt().unwrap().unwrap().terminal, case.ended, "{name}");
        let attempts = rig.store.list_memory_reviewer_attempts(PROJECT, begun[0]);
        assert_eq!(
            attempts.unwrap().len(),
            case.sent,
            "{name}: what is charged"
        );
        assert_eq!(
            rig.claims("terminal_kind IS NULL"),
            0,
            "{name}: the slot is free"
        );
        assert_eq!(worker.pass(&cancel).await, 0, "{name}: it waits");

        // The session closes. The worker is the same one, with the peer that answers from here on.
        open_from.store(NEVER, Ordering::SeqCst);
        rig.peer = Peer::start().await;
        let server = rig.peer.serve_script(vec![answer(); case.settled_behind]);
        let worker = Arc::new(Worker {
            providers: rig.providers(),
            ..Arc::into_inner(worker).unwrap()
        });
        assert_eq!(worker.drain(&cancel).await, case.settled_behind, "{name}");
        assert_eq!(server.await.unwrap().len(), case.settled_behind, "{name}");
        assert_eq!(receipt().unwrap().unwrap().terminal, abstained, "{name}");
    }
}

/// A checkout and its worktree are two roots of one project, each with an open route. An archive of the checkout under a
/// run of its job ends that run's calls at the next request, and its other job stays unclaimed, while the worktree's job
/// behind them settles. An archive of the worktree leaves its job unclaimed and holds no call of the checkout. Rejects a
/// worker that goes by what stands open in the project and not by the job's own root.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_archive_of_one_root_holds_its_own_jobs_and_no_job_of_another_root() {
    let worktree_digest = "b".repeat(64);
    // The archived root, the runs that settle, the requests, the checkout's jobs that are not claimed, and whether the
    // worktree's is.
    for (archived, settled, sent, unclaimed, takes_worktree) in [
        (PROJECT_DIGEST, 1, 1, 1, true),
        (worktree_digest.as_str(), 2, 3, 0, false),
    ] {
        let mut rig = Rig::open().await;
        rig.peer.idle = std::time::Duration::from_secs(30);
        let now = now_ms();
        let of_checkout = [
            rig.ready_memory_job(now, "bun builds the workspace"),
            rig.ready_memory_job(now, "cargo builds the daemon crate"),
        ];
        let of_worktree = rig.ready_history_summarizer_job_under(now + 1, &worktree_digest);
        rig.write_activation();
        // A job of a stored memory is read under the newest root, which is the first.
        let roots = vec![
            rig.root("project", PROJECT_DIGEST),
            rig.root("worktree", &worktree_digest),
        ];
        let worker = rig.worker_with_roots(roots);
        // As the daemon logs an operator's archive. It comes under the pass, with its first request.
        let (kernel, digest) = (Arc::clone(&rig.kernel), archived.to_owned());
        let archive = move |_| {
            let intent = kernel::CommitIntent {
                producer: "eidnara-daemon/kernel-archive".to_owned(),
                operation_key: format!("{digest}:archive_state:archived:0"),
                request_digest: "0".repeat(64),
                actor: "operator-1".to_owned(),
                cause: "test".to_owned(),
            };
            kernel.commit(intent, |_| Ok(String::new())).unwrap();
            Box::pin(async {}) as _
        };
        let answers = vec![
            stepping_as("claude-test", "{}"),
            abstaining_as("claude-test"),
            abstaining_as("claude-test"),
        ];
        let server = rig.peer.serve_script_with(answers, archive);
        assert_eq!(worker.pass(&CancellationToken::new()).await, settled);
        assert_eq!(server.await.unwrap().len(), sent, "{archived}: requests");
        let waits = |job: &String| rig.is_unclaimed(PROJECT, job);
        let waiting = of_checkout.iter().filter(|job| waits(job)).count();
        assert_eq!(waiting, unclaimed, "{archived}: the checkout's jobs");
        assert_eq!(!waits(&of_worktree), takes_worktree, "{archived}");
        assert_eq!(rig.claims("terminal_kind IS NULL"), 0, "the slot is free");
    }
    end_a_childs_log();
}

/// A stop that comes while the open routes are read ahead of a job ends the pass there: nothing is claimed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stop_under_the_reading_of_the_routes_claims_nothing() {
    let mut rig = Rig::open().await;
    let job = rig.ready_memory_job(now_ms(), "bun builds the workspace");
    rig.write_activation();
    let cancel = CancellationToken::new();
    let stop = cancel.clone();
    let worker = rig.worker_stating(rig.identified_host(), vec![rig.project()], move |_| {
        stop.cancel();
        Some(vec![unmoved()])
    });
    assert_eq!(worker.pass(&cancel).await, 0);
    assert!(rig.is_unclaimed(PROJECT, &job));
    assert_eq!(rig.peer.connection_count(), 0);
}

/// The log says once a pass that the recorded review waits, for however many projects, and names no address. A pass whose projects have no job says nothing. A pass whose run is refused ahead of a request says it as well.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_log_says_once_a_pass_that_the_recorded_review_waits() {
    const CHILD: &str = "EIDNARA_TEST_RECORDED_REVIEW_WAITS_CHILD";
    const END: &str = "the end of a pass";
    if std::env::var_os(CHILD).is_none() {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                stringify!(the_log_says_once_a_pass_that_the_recorded_review_waits),
                "--nocapture",
            ])
            .env(CHILD, "1")
            .stdin(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut log = std::io::BufReader::new(child.stderr.take().unwrap());
        let mut logged = String::new();
        while logged.matches(END).count() < 4 {
            if std::io::BufRead::read_line(&mut log, &mut logged).unwrap() == 0 {
                break;
            }
        }
        // `wait` closes the child's standard input, which it waits for.
        assert!(child.wait().unwrap().success(), "{logged}");
        let waits = "daemon: memory_reviewer the recorded review waits: anthropic is called";
        let passes = logged.split(END).take(4);
        let lines: Vec<usize> = passes.map(|pass| pass.matches(waits).count()).collect();
        assert_eq!(lines, [0, 1, 1, 1], "{logged}");
        assert!(!logged.contains("gateway.test"), "{logged}");
        return;
    }
    // The child's own bound: its parent reads until the last pass or the child's end.
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(30));
        std::process::exit(1);
    });
    let mut rig = Rig::open().await;
    rig.write_activation();
    let cancel = CancellationToken::new();
    let projects = ["git:one", "git:two"].map(|project| ProjectRoute {
        project: project.to_string(),
        ..rig.project()
    });
    let worker = rig.worker_stating(rig.identified_host(), projects.to_vec(), |_| {
        Some(vec![states(&[("anthropic", "https://gateway.test/key")])])
    });
    for pass in 0..3 {
        assert_eq!(worker.pass(&cancel).await, 0);
        host_runtime::stderr_line(END.to_string());
        for project in projects.iter().filter(|_| pass == 0) {
            let target = ReviewTarget::Memory {
                object_id: "a-memory".to_string(),
                source_revision: 1,
            };
            rig.reserve_ready_in(&project.project, now_ms(), "waits", target);
        }
    }
    // A session at a gateway opens once the job is taken: the run is refused its first request, and the pass says so.
    let job = rig.ready_memory_job(now_ms(), "bun builds the workspace");
    let connections = Arc::clone(&rig.peer.connections);
    let refused = rig.worker_stating(rig.identified_host(), vec![rig.project()], move |_| {
        let gateway = states(&[("anthropic", "https://gateway.test/key")]);
        let is_open = connections.load(Ordering::SeqCst) > 0;
        Some(vec![if is_open { gateway } else { unmoved() }])
    });
    let server = rig.peer.serve_script(vec![abstaining_as("claude-test")]);
    assert_eq!(refused.pass(&cancel).await, 0);
    assert!(!rig.is_unclaimed(PROJECT, &job), "the run began");
    assert_eq!(server.await.unwrap().len(), 0, "no request was sent");
    host_runtime::stderr_line(END.to_string());
    let _ = std::io::Read::read(&mut std::io::stdin(), &mut [0]);
}

/// Stands in the environment of a child of [`log_of_a_child`].
const LOG_CHILD: &str = "EIDNARA_TEST_LOG_CHILD";
/// The line that ends such a child's log.
const LOG_END: &str = "the end of a child's log";

/// What the test `test` of this file writes into the log, run alone in a process of its own, up to the line that
/// [`end_a_childs_log`] writes in it. A line reaches the log through a queue, and a process that ends drops what the
/// queue still holds, so the child stays until this has read its last line.
fn log_of_a_child(test: &str) -> String {
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env(LOG_CHILD, "1")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut log = std::io::BufReader::new(child.stderr.take().unwrap());
    let mut logged = String::new();
    while !logged.contains(LOG_END) {
        if std::io::BufRead::read_line(&mut log, &mut logged).unwrap() == 0 {
            break;
        }
    }
    // `wait` closes the child's standard input, which it waits for.
    assert!(child.wait().unwrap().success(), "{logged}");
    assert!(logged.contains(LOG_END), "the log has no end: {logged}");
    logged
}

/// In a child of [`log_of_a_child`]: ends the log, and waits until the parent has read it. Elsewhere it does nothing.
fn end_a_childs_log() {
    if std::env::var_os(LOG_CHILD).is_some() {
        host_runtime::stderr_line(LOG_END.to_string());
        let _ = std::io::Read::read(&mut std::io::stdin(), &mut [0]);
    }
}

/// The log names the archive for each job that its own root's archive holds: one that it ends between two requests and
/// one that it holds at the claim. It says nothing of the open routes, which state the provider's own address throughout.
/// The child is the case of the checkout and its worktree: the checkout's archive holds its two jobs, and the worktree's
/// archive the worktree's one. Rejects a worker that says of a run which the archive ended that the recorded review waits
/// for the open routes, and one that leaves a job at the claim with no line.
#[test]
fn the_log_names_the_archive_that_holds_a_job_and_no_open_route() {
    let child = stringify!(an_archive_of_one_root_holds_its_own_jobs_and_no_job_of_another_root);
    let logged = log_of_a_child(child);
    let is_held = |line: &&str| {
        line.contains("daemon: memory_reviewer job git:proj/")
            && line.ends_with(" waits: its root is archived")
    };
    assert_eq!(logged.lines().filter(is_held).count(), 3, "{logged}");
    assert!(!logged.contains("the recorded review waits"), "{logged}");
    assert!(!logged.contains("archive not read"), "{logged}");
}

/// Where the question about the archive of a job's root fails, the log has the store's failure for that job, and no line
/// about an archive or about the open routes. The column that the question reads goes away under the run's first request,
/// so the question ahead of the second one fails: that request is not sent, and the run gives its claim back. Rejects a
/// worker that takes a question which failed for an archive, or for a say of the open routes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_log_has_the_stores_failure_where_the_archive_is_not_read() {
    if std::env::var_os(LOG_CHILD).is_none() {
        let this = stringify!(the_log_has_the_stores_failure_where_the_archive_is_not_read);
        let logged = log_of_a_child(this);
        let of_a_job = |line: &&str| line.contains("daemon: memory_reviewer job git:proj/");
        let lines: Vec<&str> = logged.lines().filter(of_a_job).collect();
        let failure = format!(" waits: archive not read: {}", kernel::KernelError::Io);
        assert!(lines.len() == 1 && lines[0].ends_with(&failure), "{logged}");
        assert!(!logged.contains("the recorded review waits"), "{logged}");
        return;
    }
    let mut rig = Rig::open().await;
    rig.ready_memory_job(now_ms(), "bun builds the workspace");
    rig.write_activation();
    let worker = rig.worker();
    let kernel = rig._dirs[1].path().join("kernel.sqlite");
    let unreadable = move |_| {
        let log = rusqlite::Connection::open(&kernel).unwrap();
        log.execute_batch("ALTER TABLE commit_log RENAME COLUMN producer TO maker")
            .unwrap();
        Box::pin(async {}) as _
    };
    let answers = vec![
        stepping_as("claude-test", "{}"),
        abstaining_as("claude-test"),
    ];
    let server = rig.peer.serve_script_with(answers, unreadable);
    assert_eq!(worker.pass(&CancellationToken::new()).await, 0);
    assert_eq!(server.await.unwrap().len(), 1, "no second request");
    assert_eq!(rig.claims("terminal_kind IS NULL"), 0, "the slot is free");
    end_a_childs_log();
}

#[path = "../../kernel/tests/support/wal_recovery_lock.rs"]
mod wal_recovery_lock;

/// Where the question about the archive of a job's root meets a busy store, the log has the store's failure for that
/// job and says nothing of an archive: the project has none. A second connection takes the locks of a recovery of the
/// Kernel's log as the open routes are read ahead of the job, and holds them through the pass, past the wait of the
/// reader that asks at the claim. The job stays unclaimed. Rejects a worker that takes a store which is busy at the
/// question for an archive.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_log_has_the_busy_store_and_no_archive_where_the_question_meets_a_lock() {
    if std::env::var_os(LOG_CHILD).is_none() {
        let this =
            stringify!(the_log_has_the_busy_store_and_no_archive_where_the_question_meets_a_lock);
        let logged = log_of_a_child(this);
        let of_a_job = |line: &&str| line.contains("daemon: memory_reviewer job git:proj/");
        let lines: Vec<&str> = logged.lines().filter(of_a_job).collect();
        let failure = format!(" waits: archive not read: {}", kernel::KernelError::Busy);
        assert!(lines.len() == 1 && lines[0].ends_with(&failure), "{logged}");
        assert!(!logged.contains("archived"), "{logged}");
        return;
    }
    let mut rig = Rig::open().await;
    let job = rig.ready_memory_job(now_ms(), "bun builds the workspace");
    rig.write_activation();
    let kernel_root = rig._dirs[1].path().to_path_buf();
    let lock = Arc::new(std::sync::Mutex::new(None));
    let laid = Arc::clone(&lock);
    let worker = rig.worker_stating(rig.identified_host(), vec![rig.project()], move |_| {
        let mut laid = laid.lock().unwrap();
        laid.get_or_insert_with(|| wal_recovery_lock::WalRecoveryLock::hold(&kernel_root));
        Some(vec![unmoved()])
    });
    assert_eq!(worker.pass(&CancellationToken::new()).await, 0);
    lock.lock().unwrap().take().unwrap().release();
    assert!(rig.is_unclaimed(PROJECT, &job));
    assert_eq!(rig.peer.connection_count(), 0);
    end_a_childs_log();
}
