//! Outside seat h372 (explore, fields), for the source's statement O3.1: the live-set statement on the road the
//! product takes, a real kernel store, its source export and the daemon's catch-up episodes. The first test holds a
//! family that was caught up through a generated history against what the kernel states at each acknowledged window
//! and against a family built from the kernel at the tip. The second hands the writer a real window with a hole.
//! The fixture follows `tests/search_catchup.rs`. Run with `--nocapture`: each test prints its table.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::num::{NonZeroU64, NonZeroUsize};
use std::path::{Path, PathBuf};

use daemon::search_catchup::{
    CatchUpConsumer, EpisodeBounds, EpisodeEnd, EpisodeEvent, SearchCatchUp,
};
use daemon::search_projection::SearchProjection;
use kernel::source_identity::{Occurrence, OccurrenceClass};
use kernel::{
    ArtifactIngestRequest, CommitIntent, CommitPageBounds, DomainSpec, ExportWindow, KernelStore,
    ProviderEgress, RepositoryProvenance, Sensitivity, SourceDescriptorRequest, SourceHold,
    SourceHoldAdmission, SourceHoldBinding, SourceHoldBounds, SourcePageBounds, SourceRow,
};
use retrieval::batch::{
    BatchBounds, MutationIdentity, VectorGeneration, VerifiedBatchError, apply_batch_verified,
    batch_from_rows, register_generation, row_identities,
};
use retrieval::live_set::{self, LiveSet, LiveSetMismatch};
use retrieval::{PersistBounds, ProjectionError, ProjectionIdentity, install_identity};
use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};

const GENERATION: &str = "gen-1";
const POLICY: &str = "source-policy.v1";
const DAY_MS: i64 = 24 * 60 * 60 * 1000;

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "daemon-h372-live-set-test".to_string(),
        operation_key: key.to_string(),
        request_digest: format!("{:x}", Sha256::digest(key.as_bytes())),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn identity(kernel_incarnation_id: &str) -> ProjectionIdentity {
    ProjectionIdentity {
        schema_version: retrieval::SCHEMA_VERSION,
        kernel_incarnation_id: kernel_incarnation_id.to_string(),
        projection_policy_version: POLICY.to_string(),
        identity_contract_version: "search-projection-identity-v5".to_string(),
        limit_manifest_protocol_version: "limits.v1".to_string(),
        embedding_model: "model-a".to_string(),
        tokenizer_fingerprint: "fp-a".to_string(),
        analysis_identity: retrieval::lexical::AnalysisIdentity::current()
            .as_str()
            .to_string(),
        vector_dimension: 8,
        generation_epoch: 1,
    }
}

fn generation() -> VectorGeneration {
    VectorGeneration {
        generation_id: GENERATION.to_string(),
        embedding_model: "model-a".to_string(),
        tokenizer_fingerprint: "fp-a".to_string(),
        vector_dimension: 8,
        generation_epoch: 1,
    }
}

fn source_page_bounds(rows: usize) -> SourcePageBounds {
    SourcePageBounds {
        max_rows: NonZeroUsize::new(rows).unwrap(),
        max_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
        max_decoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
        max_row_bytes: NonZeroU64::new(1 << 16).unwrap(),
    }
}

fn hold_admission() -> SourceHoldAdmission {
    SourceHoldAdmission {
        max_references: NonZeroUsize::new(256).unwrap(),
        max_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
    }
}

fn batch_bounds() -> BatchBounds {
    BatchBounds {
        persist: PersistBounds {
            max_records: NonZeroUsize::new(256).unwrap(),
            max_payload_bytes: NonZeroUsize::new(1 << 16).unwrap(),
            max_tuple_bytes: NonZeroUsize::new(2048).unwrap(),
        },
        max_source_bytes: NonZeroUsize::new(1 << 16).unwrap(),
        max_local_mutations: NonZeroUsize::new(256).unwrap(),
        max_pending: NonZeroUsize::new(256).unwrap(),
    }
}

/// Two commits a window, so one target takes several windows.
fn bounds() -> EpisodeBounds {
    bounds_at(64, 8)
}

/// Two commits a window, at most `page_rows` source rows a page and `pages` pages a window.
fn bounds_at(page_rows: usize, pages: usize) -> EpisodeBounds {
    EpisodeBounds {
        commits: CommitPageBounds {
            max_commits: NonZeroUsize::new(2).unwrap(),
            max_rows: NonZeroUsize::new(64).unwrap(),
            max_payload_bytes: NonZeroU64::new(1 << 20).unwrap(),
        },
        hold_admission: hold_admission(),
        source_page: source_page_bounds(page_rows),
        max_source_pages: NonZeroUsize::new(pages).unwrap(),
        max_source_encoded_bytes: NonZeroU64::new(1 << 20).unwrap(),
        batch: batch_bounds(),
    }
}

fn inspect(path: &Path) -> Connection {
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap()
}

/// One source of any class: the key its identity is minted from, its revision and its text.
#[derive(Debug, Clone)]
struct Source {
    class: OccurrenceClass,
    key: String,
    revision: u32,
    text: String,
}

impl Source {
    fn message(message_id: &str, revision: u32, text: &str) -> Self {
        Self {
            class: OccurrenceClass::Messages,
            key: message_id.to_string(),
            revision,
            text: text.to_string(),
        }
    }

    /// An identity the descriptor encoder accepts, as `crates/kernel/tests/source_fixture` mints one for a class.
    fn identity(&self) -> Vec<(&'static str, String)> {
        let key = &self.key;
        match self.class {
            OccurrenceClass::Messages => vec![
                ("project_id", "proj-a".into()),
                ("harness", "opencode".into()),
                ("session_id", "sess-01".into()),
                ("message_id", key.clone()),
                ("block_index", "0".into()),
            ],
            OccurrenceClass::CanonicalClaims => vec![("object_id", format!("obj-{key}"))],
            OccurrenceClass::PromotedMemory => vec![("decision_object_id", format!("dec-{key}"))],
            OccurrenceClass::GitCommits => vec![
                ("repository_id", "repo-1".into()),
                ("object_format", "sha1".into()),
                (
                    "oid",
                    format!(
                        "{:040x}",
                        key.bytes().fold(0u128, |acc, byte| acc
                            .wrapping_mul(31)
                            .wrapping_add(u128::from(byte)))
                    ),
                ),
            ],
            OccurrenceClass::RawToolSpans => vec![
                ("project_id", "proj-a".into()),
                ("harness", "pi".into()),
                ("session_id", "sess-01".into()),
                ("parent_message_id", "msg-2".into()),
                ("tool_call_id", format!("call-{key}")),
                ("result_revision", "1".into()),
                ("block_index", "0".into()),
            ],
            OccurrenceClass::RepositoryDocuments => vec![
                ("project_id", "proj-a".into()),
                ("repository_id", "repo-1".into()),
                ("relative_path", format!("docs/{key}.md")),
            ],
        }
    }
}

/// A kernel store with one domain and two registered consumers, and what the test did to it: each text's descriptor
/// object and evidence object.
struct Corpus {
    root: PathBuf,
    kernel: KernelStore,
    objects: RefCell<BTreeMap<String, (String, String)>>,
}

impl Corpus {
    fn open(root: &Path) -> Self {
        let corpus = Self {
            root: root.to_path_buf(),
            kernel: KernelStore::open(root.join("kernel")).unwrap(),
            objects: RefCell::new(BTreeMap::new()),
        };
        corpus
            .kernel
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
                envelope.register_outbox_consumer("search", 1)?;
                envelope.register_outbox_consumer("search-rebuilt", 1)?;
                Ok(String::new())
            })
            .unwrap();
        corpus
    }

    fn tip(&self) -> i64 {
        self.kernel.tip().unwrap()
    }

    fn incarnation(&self) -> String {
        inspect(&self.root.join("kernel").join("kernel.sqlite"))
            .query_row(
                "SELECT database_incarnation_id FROM kernel_format_marker WHERE singleton=1",
                [],
                |row| row.get(0),
            )
            .unwrap()
    }

    /// Publishes every source in one commit; a source whose lineage has a live revision supersedes it in that commit.
    fn publish(&self, key: &str, sources: &[Source]) -> i64 {
        let handles: Vec<_> = sources
            .iter()
            .enumerate()
            .map(|(index, source)| {
                let text = &source.text;
                self.kernel
                    .ingest_exact_artifact(ArtifactIngestRequest {
                        intent: intent(&format!("artifact-{key}-{index}")),
                        payload: text.as_bytes().to_vec(),
                        evidence_id: format!("evidence-{key}-{index}"),
                        object_id: format!("evidence-object-{key}-{index}"),
                        object_kind: "evidence".to_string(),
                        domain_id: "domain".to_string(),
                        source_kind: "tool_output".to_string(),
                        source_id: format!("native/{key}-{index}"),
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
        let mut published = Vec::new();
        let receipt = self
            .kernel
            .commit(intent(&format!("publish-{key}")), |envelope| {
                published.clear();
                for (index, (source, handle)) in sources.iter().zip(&handles).enumerate() {
                    let identity = source.identity();
                    let identity: Vec<(&str, &str)> = identity
                        .iter()
                        .map(|(name, value)| (*name, value.as_str()))
                        .collect();
                    let revision = source.revision.to_string();
                    let text = &source.text;
                    let outcome = envelope
                        .publish_source_descriptor(&SourceDescriptorRequest {
                            source_policy: if source.class == OccurrenceClass::GitCommits {
                                kernel::SourceDescriptorPolicy::Git {
                                    version: POLICY.to_string(),
                                }
                            } else {
                                kernel::SourceDescriptorPolicy::Native
                            },
                            occurrence: Occurrence {
                                class: source.class.code(),
                                identity: &identity,
                                revision: &revision,
                                representation: source.class.representations()[0],
                                span: None,
                            },
                            domain_id: "domain",
                            scope_id: None,
                            evidence_id: &handle.evidence_id,
                            artifact_digest: &handle.digest,
                            buffer: text,
                            sensitivity: Sensitivity::Normal,
                            observed_at: 1,
                            // A repository document names the head it saw; its first revision saw none.
                            expected_head: (source.class == OccurrenceClass::RepositoryDocuments
                                && source.revision > 1)
                                .then(|| i64::from(source.revision) - 1),
                            outcome: None,
                        })
                        .unwrap();
                    published.push((
                        text.clone(),
                        (outcome.object_id, format!("evidence-object-{key}-{index}")),
                    ));
                }
                Ok(String::new())
            })
            .unwrap();
        self.objects.borrow_mut().extend(published);
        receipt.commit_seq
    }

    /// Retires the descriptor of `text` and, in the same commit, its evidence where no live row cites it: the pair
    /// by which the daemon's erase, its session delete and its harness-capture sweep take a source out
    /// (`retire_descriptors` and `retire_uncited_evidence` of `crates/daemon/src/harness_sources.rs`).
    fn retire(&self, key: &str, text: &str) -> i64 {
        let (object, evidence) = self.objects.borrow()[text].clone();
        self.kernel
            .commit(intent(&format!("retire-{key}")), |envelope| {
                envelope.retire_observation(&object)?;
                if envelope
                    .evidence_standing(&evidence)?
                    .is_some_and(|standing| standing.retirable)
                {
                    envelope.retire_evidence(&evidence)?;
                }
                Ok(String::new())
            })
            .unwrap()
            .commit_seq
    }

    fn empty(&self, key: &str) -> i64 {
        self.kernel
            .commit(intent(&format!("empty-{key}")), |_| Ok(String::new()))
            .unwrap()
            .commit_seq
    }

    /// A control commit: another consumer registers, which projects nothing.
    fn control(&self, consumer: &str) -> i64 {
        self.kernel
            .commit(intent(&format!("control-{consumer}")), |envelope| {
                envelope.register_outbox_consumer(consumer, 1)?;
                Ok(String::new())
            })
            .unwrap()
            .commit_seq
    }

    /// Marks every pending outbox row published, so the consumer reads published history.
    fn publish_outbox(&self) {
        let pending = self.kernel.pending_outbox(256).unwrap();
        if let Some(last) = pending.iter().rev().find(|entry| entry.commit_boundary) {
            self.kernel
                .mark_outbox_published_through(last.outbox_position, 1)
                .unwrap();
        }
    }

    fn binding(&self, consumer: &str) -> SourceHoldBinding {
        SourceHoldBinding {
            consumer_id: consumer.to_string(),
            lease_epoch: self.kernel.lease_epoch(),
            source_policy_version: POLICY.to_string(),
        }
    }

    /// Captures `consumer`'s hold at the tip, builds a family under `data_home` from the fixed-S export through the
    /// live-set statement, and acknowledges S: a family built from the kernel, where a catch-up episode begins.
    fn build(
        &self,
        data_home: &Path,
        consumer: &str,
    ) -> (SearchProjection, CatchUpConsumer, SourceHold) {
        let binding = self.binding(consumer);
        let hold = self
            .kernel
            .capture_source_hold(
                &binding,
                SourceHoldBounds {
                    max_descriptor_rows: NonZeroUsize::new(256).unwrap(),
                    admission: hold_admission(),
                    expiry_ms: NonZeroU64::new((20 * DAY_MS) as u64).unwrap(),
                },
            )
            .unwrap();
        let rows = export_all(
            &self.kernel,
            &binding,
            &hold.hold_id,
            hold.captured_at,
            ExportWindow::Snapshot,
            64,
        );
        let projection = SearchProjection::open(data_home).unwrap();
        let kernel_incarnation_id = self.incarnation();
        projection
            .write(|conn| {
                install_identity(conn, &identity(&kernel_incarnation_id), 1)?;
                register_generation(conn, &generation(), 1)?;
                Ok(())
            })
            .unwrap();
        let identities = row_identities(&rows);
        let batch = batch_from_rows(
            &rows,
            &identities,
            MutationIdentity {
                kernel_incarnation_id: kernel_incarnation_id.clone(),
                hold_id: hold.hold_id.clone(),
                snapshot_commit_seq: hold.snapshot,
                through_commit_seq: hold.snapshot,
            },
            Some(GENERATION),
        )
        .unwrap();
        let stated = stated(&self.kernel, hold.snapshot);
        assert_eq!(
            verified(&projection, &batch, 2, &stated),
            Ok(()),
            "the build holds what the kernel states live at S"
        );
        self.kernel
            .acknowledge_through_source_hold(&binding, &hold.hold_id, hold.snapshot, 2)
            .unwrap();
        let consumer = CatchUpConsumer {
            binding,
            hold_id: hold.hold_id.clone(),
            kernel_incarnation_id,
            generation_id: Some(GENERATION.to_string()),
        };
        (projection, consumer, hold)
    }
}

fn export_all(
    kernel: &KernelStore,
    binding: &SourceHoldBinding,
    hold_id: &str,
    now: i64,
    window: ExportWindow,
    page_rows: usize,
) -> Vec<SourceRow> {
    let mut rows = Vec::new();
    let mut cursor = None;
    loop {
        let page = kernel
            .export_source_page(
                binding,
                hold_id,
                now,
                window,
                cursor.as_ref(),
                source_page_bounds(page_rows),
            )
            .unwrap();
        rows.extend(page.rows);
        match page.next {
            Some(next) => cursor = Some(next),
            None => return rows,
        }
    }
}

/// What the kernel states live at `through`: one read of its registry rows, no page walk and no payload.
fn stated(kernel: &KernelStore, through: i64) -> LiveSet {
    let live = kernel.live_source_occurrences(through).unwrap();
    LiveSet::of(live.iter().map(|(class, occurrence_id)| {
        (
            OccurrenceClass::from_code(class).unwrap(),
            occurrence_id.as_str(),
        )
    }))
    .unwrap()
}

/// `set` moved by what the kernel states arrived and left.
fn moved_by(mut set: LiveSet, changes: &kernel::LiveSourceChanges) -> LiveSet {
    for (class, id) in &changes.arrived {
        set.insert(OccurrenceClass::from_code(class).unwrap(), id)
            .unwrap();
    }
    for (class, id) in &changes.left {
        set.remove(OccurrenceClass::from_code(class).unwrap(), id)
            .unwrap();
    }
    set
}

/// Applies `batch` through the statement in one write transaction of the family; a refusal rolls the window back.
fn verified(
    projection: &SearchProjection,
    batch: &retrieval::batch::ProjectionBatch<'_>,
    now: i64,
    stated: &LiveSet,
) -> Result<(), LiveSetMismatch> {
    let mut mismatch = None;
    let applied = projection.write(|conn| {
        match apply_batch_verified(conn, batch, batch_bounds(), now, stated) {
            Ok(_) => Ok(()),
            Err(VerifiedBatchError::Projection(error)) => Err(error),
            Err(VerifiedBatchError::LiveSet(found)) => {
                mismatch = Some(found);
                Err(ProjectionError::MutationConflict)
            }
        }
    });
    match mismatch {
        Some(found) => Err(found),
        None => {
            applied.unwrap();
            Ok(())
        }
    }
}

fn kept_and_scanned(projection: &SearchProjection) -> (LiveSet, LiveSet) {
    projection
        .read(|conn| Ok((live_set::kept(conn)?, live_set::scanned(conn)?)))
        .unwrap()
}

/// A small generator, so a history is named by its seed.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, bound: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % bound
    }
}

/// The generated histories of `seeds`, 36 commits each beyond a build of six sources: new sources of the six classes
/// by the generator's turns, corrections, retirements, empty commits and control commits, caught up by the daemon's
/// episodes six commits at a time under `episode`. At every acknowledged window the family's kept set is the scanned
/// one and the one the kernel states for that commit; at the tip it is also the set of a family built from the kernel
/// there. Prints the table and returns the windows acknowledged and those whose kept set is the kernel's.
fn histories(
    seeds: std::ops::RangeInclusive<u64>,
    episode: &EpisodeBounds,
    interval: i64,
) -> (usize, usize) {
    println!(
        "| seed | rows published | corrections | retirements | empty commits | control commits | windows acknowledged | windows whose kept set is the kernel's | live at the tip: messages/canonical_claims/promoted_memory/git_commits/raw_tool_spans/repository_documents | family built at the tip holds the same set |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|");
    let (mut all_windows, mut all_equal) = (0, 0);
    for seed in seeds {
        let dir = tempfile::tempdir().unwrap();
        let corpus = Corpus::open(dir.path());
        let mut rng = Lcg(seed);
        // Each live source by its class and key.
        let mut live: BTreeMap<(usize, String), Source> = BTreeMap::new();
        let mut minted = 0u32;
        let mut mint = |rng: &mut Lcg, live: &mut BTreeMap<(usize, String), Source>, many: u64| {
            (0..many)
                .map(|_| {
                    minted += 1;
                    let at = rng.next(OccurrenceClass::ALL.len() as u64) as usize;
                    let class = OccurrenceClass::ALL[at];
                    let source = Source {
                        class,
                        key: format!("k{minted}"),
                        revision: 1,
                        text: format!("{} {minted} first zq{minted}r1", class.code()),
                    };
                    live.insert((at, source.key.clone()), source.clone());
                    source
                })
                .collect::<Vec<_>>()
        };
        corpus.publish("built", &mint(&mut rng, &mut live, 6));
        let caught_home = dir.path().join("caught");
        std::fs::create_dir_all(&caught_home).unwrap();
        let (projection, consumer, hold) = corpus.build(&caught_home, "search");
        // The end of the window before, for the kernel's statement of what changed since.
        let mut before = hold.snapshot;
        let mut driver = SearchCatchUp::new(&corpus.kernel, &projection);
        let (mut published, mut corrected, mut retired, mut empty, mut control) = (0, 0, 0, 0, 0);
        let (mut windows, mut equal) = (0, 0);
        // The step behind the last commit runs one more episode, so the family stands at the tip.
        for step in 0..=36i64 {
            // A commit of a git object has one revision; every other class takes a correction.
            let correctable: Vec<(usize, String)> = live
                .keys()
                .filter(|(at, _)| OccurrenceClass::ALL[*at] != OccurrenceClass::GitCommits)
                .cloned()
                .collect();
            match if step < 36 { rng.next(20) } else { 99 } {
                0..=5 => {
                    let many = 1 + rng.next(3);
                    let rows = mint(&mut rng, &mut live, many);
                    published += rows.len();
                    corpus.publish(&format!("new-{step}"), &rows);
                }
                6..=10 if !correctable.is_empty() => {
                    let id = correctable[rng.next(correctable.len() as u64) as usize].clone();
                    let mut source = live[&id].clone();
                    source.revision += 1;
                    source.text = format!(
                        "{} {} corrected zq{}r{}",
                        source.class.code(),
                        source.key,
                        source.key,
                        source.revision
                    );
                    live.insert(id, source.clone());
                    corpus.publish(&format!("correct-{step}"), &[source]);
                    corrected += 1;
                }
                11..=14 if !live.is_empty() => {
                    let at = rng.next(live.len() as u64) as usize;
                    let id = live.keys().nth(at).unwrap().clone();
                    let source = live.remove(&id).unwrap();
                    corpus.retire(&format!("retire-{step}"), &source.text);
                    retired += 1;
                }
                99 => {}
                15..=17 => {
                    corpus.empty(&format!("{step}"));
                    empty += 1;
                }
                _ => {
                    corpus.control(&format!("audit-{step}"));
                    control += 1;
                }
            }
            if step < 36 && step % interval != interval - 1 {
                continue;
            }
            corpus.publish_outbox();
            let mut acknowledged = Vec::new();
            let report = driver
                .run_episode(&consumer, episode, 3 + step, &mut |event| {
                    if let EpisodeEvent::Acknowledged { through } = event {
                        acknowledged.push((through, kept_and_scanned(&projection)));
                    }
                })
                .unwrap();
            assert_eq!(
                report.end,
                EpisodeEnd::ReachedTarget,
                "seed {seed}: {report:?}"
            );
            for (through, (kept, scanned)) in acknowledged {
                assert_eq!(kept, scanned, "seed {seed} window {through}");
                windows += 1;
                // The kernel's statements agree: the live set at the window's start, moved by what it states
                // arrived and left in the window, is the live set it states at the window's end, whether the
                // changes are read from the export's row source or from the commit history.
                for changes in [
                    corpus.kernel.live_source_changes(before, through).unwrap(),
                    corpus
                        .kernel
                        .live_source_changes_by_history(before, through)
                        .unwrap(),
                ] {
                    assert_eq!(
                        moved_by(stated(&corpus.kernel, before), &changes),
                        stated(&corpus.kernel, through),
                        "seed {seed} window {through}"
                    );
                }
                before = through;
                if kept
                    .first_difference(&stated(&corpus.kernel, through))
                    .is_none()
                {
                    equal += 1;
                }
            }
        }
        let tip = corpus.tip();
        let (kept, _) = kept_and_scanned(&projection);
        let at_tip: Vec<String> = OccurrenceClass::ALL
            .iter()
            .enumerate()
            .map(|(at, class)| {
                let held = kept.class(*class).live;
                assert_eq!(
                    held as usize,
                    live.keys().filter(|(of, _)| *of == at).count(),
                    "seed {seed}: the test's own count of live {}",
                    class.code()
                );
                held.to_string()
            })
            .collect();
        let at_tip = at_tip.join("/");
        let rebuilt_home = dir.path().join("rebuilt");
        std::fs::create_dir_all(&rebuilt_home).unwrap();
        let (rebuilt, _, rebuilt_hold) = corpus.build(&rebuilt_home, "search-rebuilt");
        assert_eq!(rebuilt_hold.snapshot, tip);
        let (rebuilt_kept, rebuilt_scanned) = kept_and_scanned(&rebuilt);
        assert_eq!(rebuilt_kept, rebuilt_scanned);
        let same = rebuilt_kept == kept;
        println!(
            "| {seed} | {published} | {corrected} | {retired} | {empty} | {control} | {windows} | {equal} | {at_tip} | {} |",
            if same { "yes" } else { "no" }
        );
        assert!(same, "seed {seed}");
        all_windows += windows;
        all_equal += equal;
    }
    println!(
        "windows acknowledged {all_windows}; windows whose kept set is the kernel's {all_equal}"
    );
    (all_windows, all_equal)
}

#[test]
fn a_caught_up_family_holds_what_the_kernel_states_at_each_window_and_what_a_build_at_the_tip_holds()
 {
    let (windows, equal) = histories(1..=8, &bounds(), 6);
    assert_eq!(windows, equal);
}

/// The first four histories again with the export cut into pages of one row, so a window walks as many pages as it
/// has rows.
#[test]
fn the_same_holds_where_every_row_of_a_window_is_a_page_of_its_own() {
    let (windows, equal) = histories(1..=4, &bounds_at(1, 64), 6);
    assert_eq!(windows, equal);
}

/// Two hundred more histories, their episodes one to seven commits apart, one to three commits a window, and every
/// fifth at one row a page: a longer look for a window whose kept set is not the kernel's. Run with `--ignored`.
#[test]
#[ignore = "about two hundred seconds in a debug build"]
fn two_hundred_more_histories_hold() {
    let (mut windows, mut equal) = (0, 0);
    for seed in 9..=208u64 {
        let mut episode = bounds_at(if seed % 5 == 0 { 1 } else { 64 }, 64);
        episode.commits.max_commits = NonZeroUsize::new(1 + (seed % 3) as usize).unwrap();
        let (acknowledged, held) = histories(seed..=seed, &episode, 1 + (seed % 7) as i64);
        windows += acknowledged;
        equal += held;
    }
    println!(
        "histories 200; windows acknowledged {windows}; windows whose kept set is the kernel's {equal}"
    );
    assert_eq!(windows, equal);
}

/// What a real window is handed to the writer without.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hole {
    Nothing,
    /// The last page of the window's source export, at one row a page.
    LastPage,
    /// The row of the message that arrived in the window.
    NewRow,
    /// The invalidation row of the retired message.
    Retirement,
    /// The invalidation row of the corrected message's first revision.
    Supersession,
}

impl Hole {
    fn name(self) -> &'static str {
        match self {
            Self::Nothing => "nothing",
            Self::LastPage => "the last source page",
            Self::NewRow => "the new message's row",
            Self::Retirement => "the retirement's row",
            Self::Supersession => "the supersession's row",
        }
    }

    fn keeps(self, row: &SourceRow, last: bool) -> bool {
        match self {
            Self::Nothing => true,
            Self::LastPage => !last,
            Self::NewRow => row.text.as_deref() != Some("third message"),
            Self::Retirement => !(row.text.is_none() && row.superseded_by.is_none()),
            Self::Supersession => !(row.text.is_none() && row.superseded_by.is_some()),
        }
    }
}

/// A family built from two messages, then one window of the kernel's own export, at one row a page, with `hole` left
/// out: a new message, a correction of the first and the retirement of the second. The window goes to the writer by
/// today's road (`apply_batch`, then the acknowledgement) or through the statement. Returns the words of the table.
fn real_window(hole: Hole, through_statement: bool) -> String {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    let message = Source::message;
    corpus.publish(
        "first",
        &[
            message("msg-a", 1, "first message"),
            message("msg-b", 1, "second message"),
        ],
    );
    let (projection, consumer, hold) = corpus.build(dir.path(), "search");
    corpus.publish("new", &[message("msg-c", 1, "third message")]);
    corpus.publish("revise", &[message("msg-a", 2, "first message, revised")]);
    corpus.retire("second", "second message");
    corpus.publish_outbox();
    let through = corpus.tip();
    corpus
        .kernel
        .extend_source_hold(
            &consumer.binding,
            &consumer.hold_id,
            through,
            hold_admission(),
        )
        .unwrap();
    let whole = export_all(
        &corpus.kernel,
        &consumer.binding,
        &consumer.hold_id,
        hold.captured_at,
        ExportWindow::Delta {
            after: hold.snapshot,
            through,
        },
        1,
    );
    assert_eq!(whole.len(), 4, "two rows with text and two invalidations");
    let rows: Vec<SourceRow> = whole
        .iter()
        .enumerate()
        .filter(|(index, row)| hole.keeps(row, index + 1 == whole.len()))
        .map(|(_, row)| row.clone())
        .collect();
    assert_eq!(rows.len(), if hole == Hole::Nothing { 4 } else { 3 });
    let identities = row_identities(&rows);
    let batch = batch_from_rows(
        &rows,
        &identities,
        MutationIdentity {
            kernel_incarnation_id: consumer.kernel_incarnation_id.clone(),
            hold_id: consumer.hold_id.clone(),
            snapshot_commit_seq: hold.snapshot,
            through_commit_seq: through,
        },
        Some(GENERATION),
    )
    .unwrap();
    let stated = stated(&corpus.kernel, through);
    let applied = if through_statement {
        match verified(&projection, &batch, 3, &stated) {
            Ok(()) => "Ok".to_string(),
            Err(mismatch) => format!(
                "refused: the kernel states {} live {}, the family would hold {}",
                mismatch.stated, mismatch.class, mismatch.kept
            ),
        }
    } else {
        projection.apply_batch(&batch, batch_bounds(), 3).unwrap();
        "Ok".to_string()
    };
    // The driver acknowledges a window that the writer took, and no other.
    let acknowledged = if applied == "Ok" {
        corpus
            .kernel
            .acknowledge_through_source_hold(&consumer.binding, &consumer.hold_id, through, 3)
            .map(|_| "Ok")
            .unwrap_or("refused")
    } else {
        "not asked"
    };
    let checkpoint: i64 = inspect(&dir.path().join("kernel").join("kernel.sqlite"))
        .query_row(
            "SELECT checkpoint_commit_seq FROM outbox_consumers WHERE consumer_id='search'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let (kept, scanned) = kept_and_scanned(&projection);
    assert_eq!(kept, scanned);
    let family = projection
        .read(|conn| retrieval::batch::read_checkpoint(conn, &consumer.kernel_incarnation_id))
        .unwrap()
        .unwrap()
        .checkpoint_commit_seq;
    format!(
        "| {} | {applied} | {} | {acknowledged} | {} | {} | {} | {} |",
        hole.name(),
        if family == through {
            "the window's end"
        } else {
            "the build"
        },
        if checkpoint == through {
            "the window's end"
        } else {
            "the build"
        },
        stated.class(OccurrenceClass::Messages).live,
        kept.class(OccurrenceClass::Messages).live,
        if kept == stated { "yes" } else { "no" },
    )
}

/// A window of the kernel's own export with one page or one row left out: today's road applies it and the kernel
/// acknowledges it, four of four; through the statement the writer refuses it and no acknowledgement is asked.
#[test]
fn a_real_window_with_a_hole_is_acknowledged_today_and_refused_through_the_statement() {
    let header = "| left out | apply | family's checkpoint | kernel's acknowledgement | consumer's checkpoint in the kernel | live messages the kernel states | live messages the family holds | same set |\n|---|---|---|---|---|---|---|---|";
    let holes = [
        Hole::Nothing,
        Hole::LastPage,
        Hole::NewRow,
        Hole::Retirement,
        Hole::Supersession,
    ];
    println!("today's road: apply_batch, then the acknowledgement\n{header}");
    let mut acknowledged_with_a_hole = 0;
    for hole in holes {
        let line = real_window(hole, false);
        println!("{line}");
        if hole != Hole::Nothing
            && line.contains("| Ok | the window's end | Ok | the window's end |")
            && line.ends_with("| no |")
        {
            acknowledged_with_a_hole += 1;
        }
    }
    println!(
        "through the statement: apply_batch_verified against KernelStore::live_source_occurrences\n{header}"
    );
    let mut refused = 0;
    for hole in holes {
        let line = real_window(hole, true);
        println!("{line}");
        if hole == Hole::Nothing {
            assert!(
                line.contains("| Ok | the window's end | Ok | the window's end |")
                    && line.ends_with("| yes |"),
                "{line}"
            );
        } else if line.contains("| refused: ")
            && line.contains("| the build | not asked | the build |")
        {
            refused += 1;
        }
    }
    println!(
        "windows with a hole: acknowledged today {acknowledged_with_a_hole} of 4; refused through the statement {refused} of 4"
    );
    assert_eq!((acknowledged_with_a_hole, refused), (4, 4));
}

/// The kernel's artifact deletion (`KernelStore::delete_artifact`, which no road of the daemon calls at this commit)
/// in a history: the episode refuses the window that holds it (`Blocked::DeletionUnpropagated`, R11 of
/// `docs/evaluator.md`), so the family stands at the commit before it while five later commits wait, and the statement
/// numbers what the family holds beside what the kernel states. A family built at the tip holds the kernel's set.
#[test]
fn an_artifact_deletion_stops_the_family_and_a_build_at_the_tip_holds_the_kernels_set() {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    let message = Source::message;
    corpus.publish(
        "first",
        &[
            message("msg-a", 1, "first message"),
            message("msg-b", 1, "second message"),
            message("msg-c", 1, "third message"),
        ],
    );
    let caught_home = dir.path().join("caught");
    std::fs::create_dir_all(&caught_home).unwrap();
    let (projection, consumer, hold) = corpus.build(&caught_home, "search");
    corpus.publish("new", &[message("msg-d", 1, "fourth message")]);
    let before_deletion = corpus.tip();
    let digest: String = inspect(&dir.path().join("kernel").join("kernel.sqlite"))
        .query_row(
            "SELECT artifact_digest FROM evidence_meta WHERE evidence_id='evidence-first-1'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    corpus
        .kernel
        .delete_artifact(kernel::ArtifactDeletionRequest {
            intent: intent("delete-second"),
            identity: kernel::ArtifactDeletionIdentity::Digest(digest),
            kind: kernel::ArtifactDeletionKind::Delete,
            operator_id: None,
            target_locator: None,
            reason: None,
            deleted_at: 42,
        })
        .unwrap();
    let deletion = corpus.tip();
    corpus.publish("later", &[message("msg-e", 1, "fifth message")]);
    corpus.publish("revise", &[message("msg-a", 2, "first message, revised")]);
    corpus.retire("third", "third message");
    corpus.publish_outbox();
    let tip = corpus.tip();

    let mut driver = SearchCatchUp::new(&corpus.kernel, &projection);
    let mut ends = Vec::new();
    for round in 0..3 {
        let report = driver
            .run_episode(&consumer, &bounds(), 3 + round, &mut |_| {})
            .unwrap();
        ends.push(format!("{:?}", report.end));
    }
    let checkpoint = projection
        .read(|conn| retrieval::batch::read_checkpoint(conn, &consumer.kernel_incarnation_id))
        .unwrap()
        .unwrap()
        .checkpoint_commit_seq;
    let (kept, scanned) = kept_and_scanned(&projection);
    assert_eq!(kept, scanned);
    let at_tip = stated(&corpus.kernel, tip);
    let rebuilt_home = dir.path().join("rebuilt");
    std::fs::create_dir_all(&rebuilt_home).unwrap();
    let (rebuilt, _, _) = corpus.build(&rebuilt_home, "search-rebuilt");
    let (rebuilt_kept, _) = kept_and_scanned(&rebuilt);
    println!(
        "built at commit {}, deletion at commit {deletion}, tip {tip}",
        hold.snapshot
    );
    for (round, end) in ends.iter().enumerate() {
        println!("episode {}: {end}", round + 1);
    }
    println!(
        "family's checkpoint {checkpoint}; commits it has not applied {}; live messages it holds {}; live messages the kernel states at the tip {}; same set: {}",
        tip - checkpoint,
        kept.class(OccurrenceClass::Messages).live,
        at_tip.class(OccurrenceClass::Messages).live,
        if kept == at_tip { "yes" } else { "no" }
    );
    println!(
        "family built at the tip: live messages {}; the kernel's set: {}",
        rebuilt_kept.class(OccurrenceClass::Messages).live,
        if rebuilt_kept == at_tip { "yes" } else { "no" }
    );
    assert!(
        ends.iter().all(|end| end.contains("DeletionUnpropagated")),
        "{ends:?}"
    );
    assert!(checkpoint < deletion && checkpoint >= before_deletion - 1);
    assert_ne!(kept, at_tip);
    assert_eq!(rebuilt_kept, at_tip);
}

/// A window that holds the kernel's artifact deletion, handed to the writer by a caller without the driver's refusal
/// of such a window. The export carries no row for the deletion, so the batch is whole by the window's own row source
/// and the family keeps the deleted text live. Held against the kernel's whole live set at the window's end the window
/// is refused, and so it is against the window's changes as the kernel reads them from its commit history; held
/// against the changes as read from the export's row source it passes, since that row source has no row for it.
#[test]
fn a_deletion_in_a_window_is_refused_by_the_whole_set_and_by_the_history_and_passes_the_exports_row_source()
 {
    let dir = tempfile::tempdir().unwrap();
    let corpus = Corpus::open(dir.path());
    corpus.publish(
        "first",
        &[
            Source::message("msg-a", 1, "first message"),
            Source::message("msg-b", 1, "second message"),
        ],
    );
    let (projection, consumer, hold) = corpus.build(dir.path(), "search");
    let digest: String = inspect(&dir.path().join("kernel").join("kernel.sqlite"))
        .query_row(
            "SELECT artifact_digest FROM evidence_meta WHERE evidence_id='evidence-first-1'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    corpus
        .kernel
        .delete_artifact(kernel::ArtifactDeletionRequest {
            intent: intent("delete-second"),
            identity: kernel::ArtifactDeletionIdentity::Digest(digest),
            kind: kernel::ArtifactDeletionKind::Delete,
            operator_id: None,
            target_locator: None,
            reason: None,
            deleted_at: 42,
        })
        .unwrap();
    corpus.publish_outbox();
    let through = corpus.tip();
    corpus
        .kernel
        .extend_source_hold(
            &consumer.binding,
            &consumer.hold_id,
            through,
            hold_admission(),
        )
        .unwrap();
    let rows = export_all(
        &corpus.kernel,
        &consumer.binding,
        &consumer.hold_id,
        hold.captured_at,
        ExportWindow::Delta {
            after: hold.snapshot,
            through,
        },
        64,
    );
    let identities = row_identities(&rows);
    let batch = batch_from_rows(
        &rows,
        &identities,
        MutationIdentity {
            kernel_incarnation_id: consumer.kernel_incarnation_id.clone(),
            hold_id: consumer.hold_id.clone(),
            snapshot_commit_seq: hold.snapshot,
            through_commit_seq: through,
        },
        Some(GENERATION),
    )
    .unwrap();
    let whole = stated(&corpus.kernel, through);
    let changes = corpus
        .kernel
        .live_source_changes(hold.snapshot, through)
        .unwrap();
    let by_history = corpus
        .kernel
        .live_source_changes_by_history(hold.snapshot, through)
        .unwrap();
    let (built, _) = kept_and_scanned(&projection);
    let against_whole = verified(&projection, &batch, 3, &whole);
    let against_history = verified(&projection, &batch, 3, &moved_by(built, &by_history));
    let against_changes = verified(&projection, &batch, 3, &moved_by(built, &changes));
    println!(
        "rows the window's export carries: {}; changes the kernel states from the export's row source: {} arrived, {} left; from the commit history: {} arrived, {} left",
        rows.len(),
        changes.arrived.len(),
        changes.left.len(),
        by_history.arrived.len(),
        by_history.left.len()
    );
    println!(
        "live messages the kernel states at the window's end: {}; the family holds: {}",
        whole.class(OccurrenceClass::Messages).live,
        kept_and_scanned(&projection)
            .0
            .class(OccurrenceClass::Messages)
            .live
    );
    println!("held against the whole live set: {against_whole:?}");
    println!("held against the window's changes by the commit history: {against_history:?}");
    println!("held against the window's changes by the export's row source: {against_changes:?}");
    assert!(against_whole.is_err());
    assert_eq!(against_history, against_whole);
    assert_eq!(against_changes, Ok(()));
}
