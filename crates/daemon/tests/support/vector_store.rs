//! A lifecycle store with one admitted gate, plus builders for layers and compositions over a fixed eight-dimensional corpus, shared by the composition and reader tests.

use std::collections::BTreeSet;
use std::fs;
use std::num::NonZeroUsize;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Arc;

use super::projection_gate::{identity, passing_evaluator};
use daemon::projection_gates::{
    ActivationGrant, Admission, CompressionRecord, EntryPoint, HookGate, InvalidationIdentity,
    ProjectionHook,
};
use daemon::vector_admission::Ledger;
use daemon::vector_composition::{
    COMPOSITION_FILE, Composition, CompositionRefusal, CompositionSpec, SelectorState, Unavailable,
    compose, publish, recover, verify_composition,
};
use daemon::vector_generation::{ExpectedVectors, Staging, VerifiedVectors, build, stage, verify};
use host_runtime::generation::{
    CurrentProfile, GENERATIONS_DIR_NAME, GenerationStore, MEMBERS_FILE_NAME, SourceSpec,
    StageMeta, WireMembers,
};
use host_runtime::lifecycle::LifecycleTransactionLock;
use retrieval::ProjectionIdentity;
use retrieval::batch::{ProjectionCheckpoint, VectorGeneration};
use retrieval::dense::codec::Metric;
use retrieval::dense::export::{ExportedRow, LiveRows};
use retrieval::dense::scalar::ScalarRecipe;

pub const DIMENSION: u32 = 8;
pub const TOLERANCE: f64 = 1e-3;
pub const KERNEL: &str = "test-incarnation";

pub fn generation() -> VectorGeneration {
    generation_of(DIMENSION)
}

/// The fixture's generation at `dimension`, so a wide fixture's exports name the generation they were read under.
pub fn generation_of(dimension: u32) -> VectorGeneration {
    let identity = identity(KERNEL, dimension);
    VectorGeneration {
        generation_id: "gen-vectors-1".to_owned(),
        embedding_model: identity.embedding_model,
        tokenizer_fingerprint: identity.tokenizer_fingerprint,
        vector_dimension: identity.vector_dimension,
        generation_epoch: identity.generation_epoch,
    }
}

pub fn unit(raw: [f32; 8]) -> Vec<f32> {
    let norm = raw
        .iter()
        .map(|value| f64::from(*value) * f64::from(*value))
        .sum::<f64>()
        .sqrt();
    raw.iter()
        .map(|value| (f64::from(*value) / norm) as f32)
        .collect()
}

pub fn rows(seed: u8) -> Vec<ExportedRow> {
    let mut rows: Vec<(String, Vec<f32>)> = (0..4u8)
        .map(|i| {
            let mut raw = [0.05f32; 8];
            raw[usize::from(i)] = 0.9;
            raw[7] = f32::from(seed) / 100.0;
            (format!("{:02x}", i + seed).repeat(32), unit(raw))
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows.into_iter()
        .map(|(occurrence_id, vector)| ExportedRow {
            occurrence_id,
            vector,
        })
        .collect()
}

pub fn export(seed: u8, checkpoint: i64) -> LiveRows {
    LiveRows {
        generation: generation(),
        kernel_incarnation_id: KERNEL.to_owned(),
        checkpoint: ProjectionCheckpoint {
            snapshot_commit_seq: checkpoint - 1,
            checkpoint_commit_seq: checkpoint,
            hold_id: "hold-7".to_owned(),
        },
        rows: rows(seed),
        tombstones: Vec::new(),
    }
}

/// The directory a fixture's store lives in: a temporary directory it owns and removes, or one another process left behind.
pub struct Root {
    path: PathBuf,
    dir: Option<tempfile::TempDir>,
}

impl Root {
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    /// Leaves the directory in place when the fixture drops, so another process can reopen the store.
    pub fn keep(&mut self) {
        if let Some(dir) = self.dir.take() {
            let _ = dir.keep();
        }
    }
}

pub struct Fixture {
    pub root: Root,
    pub store: GenerationStore,
    /// The exclusive lifecycle transaction the fixture stages and publishes under; `release_transaction` gives it up so a reader's shared protection can be taken.
    pub tx: Option<LifecycleTransactionLock>,
    pub gate: Arc<HookGate>,
    pub ledger: Arc<Ledger>,
    pub admission: Admission,
    pub identity: ProjectionIdentity,
    pub generation: VectorGeneration,
    pub protected: BTreeSet<String>,
    work_dirs: std::cell::Cell<usize>,
}

impl Fixture {
    pub fn new() -> Self {
        Self::with_dimension(DIMENSION)
    }

    pub fn with_dimension(dimension: u32) -> Self {
        Self::build(dimension, None)
    }

    /// A fixture whose identity, gate, ledger, and generation all name `model`, so a long name reaches every path that carries it.
    pub fn with_embedding_model(model: &str) -> Self {
        Self::build(DIMENSION, Some(model))
    }

    fn build(dimension: u32, model: Option<&str>) -> Self {
        let mut identity = identity(KERNEL, dimension);
        if let Some(model) = model {
            identity.embedding_model = model.to_owned();
        }
        let mut generation = generation_of(dimension);
        generation.embedding_model = identity.embedding_model.clone();
        Self::for_projection(identity, generation)
    }

    /// A lifecycle store whose gate, ledger, and layers all carry `identity` and `generation`, so its compositions serve a projection built under them.
    pub fn for_projection(identity: ProjectionIdentity, generation: VectorGeneration) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = Root {
            path: dir.path().to_owned(),
            dir: Some(dir),
        };
        Self::at(root, identity, generation)
    }

    /// The fixture's identity over a store another process left at `root`, with a fresh gate, admission, and ledger as a restarted daemon builds them; the caller removes `root`.
    pub fn reopen(root: &std::path::Path) -> Self {
        let identity = identity(KERNEL, DIMENSION);
        Self::at(
            Root {
                path: root.to_owned(),
                dir: None,
            },
            identity,
            generation(),
        )
    }

    fn at(root: Root, identity: ProjectionIdentity, generation: VectorGeneration) -> Self {
        let store = GenerationStore::open(Some(root.path())).unwrap();
        let tx = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
        let gate = Arc::new(HookGate::closed());
        gate.install(passing_evaluator(&identity, 0, &ProjectionHook::ALL));
        let admission = gate
            .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Explicit)
            .unwrap();
        let ledger = Ledger::new(Arc::clone(&gate), InvalidationIdentity::from(&identity));
        Self {
            root,
            store,
            tx: Some(tx),
            gate,
            ledger,
            admission,
            identity,
            generation,
            protected: BTreeSet::new(),
            work_dirs: std::cell::Cell::new(0),
        }
    }

    /// Reinstalls the passing evaluator with `limit` set to `value` and takes a fresh grant, since an install invalidates every grant before it.
    pub fn set_limit(&mut self, limit: &str, value: u64) {
        let mut evaluator = passing_evaluator(&self.identity, 0, &ProjectionHook::ALL);
        evaluator.manifest.limits.insert(limit.to_owned(), value);
        if let CompressionRecord::Campaign(compression) = &mut evaluator.evidence.compression {
            compression.limits.insert(limit.to_owned(), value);
        }
        self.gate.install(evaluator);
        self.admission = self
            .gate
            .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Explicit)
            .unwrap();
    }

    pub fn transaction(&self) -> &LifecycleTransactionLock {
        self.tx
            .as_ref()
            .expect("the fixture holds the lifecycle transaction")
    }

    pub fn release_transaction(&mut self) {
        self.tx = None;
    }

    pub fn reacquire_transaction(&mut self) {
        self.tx =
            Some(LifecycleTransactionLock::acquire_exclusive(Some(self.root.path())).unwrap());
    }

    /// The gate's compressed activation under the passing evaluator; [`Self::set_limit`] reinstalls the evaluator and withdraws it.
    pub fn activation(&self) -> ActivationGrant {
        self.gate.admit_compressed_activation().unwrap()
    }

    pub fn expected(&self) -> ExpectedVectors<'_> {
        ExpectedVectors {
            generation: &self.generation,
            kernel_incarnation_id: &self.identity.kernel_incarnation_id,
            metric: Metric::InnerProduct,
            unit_norm_tolerance: TOLERANCE,
            recipe: ScalarRecipe::SymmetricInt8V1,
            checkpoint: None,
        }
    }

    pub fn work_dir(&self) -> PathBuf {
        let index = self.work_dirs.get();
        self.work_dirs.set(index + 1);
        let dir = self.root.path().join(format!("work-{index}"));
        fs::create_dir(&dir).unwrap();
        dir
    }

    pub fn staging(&self) -> Staging<'_> {
        self.staging_on(&self.store, self.transaction(), &self.protected)
    }

    /// A stager over `store` under `transaction`, with this fixture's gate, admission, identity, and ledger, for a store reopened on a fresh handle.
    pub fn staging_on<'a>(
        &'a self,
        store: &'a GenerationStore,
        transaction: &'a LifecycleTransactionLock,
        protected: &'a BTreeSet<String>,
    ) -> Staging<'a> {
        Staging {
            store,
            transaction,
            gate: &self.gate,
            admission: &self.admission,
            identity: &self.identity,
            ledger: &self.ledger,
            protected,
        }
    }

    /// Builds, stages, and verifies one layer.
    pub fn layer(&self, seed: u8, checkpoint: i64) -> VerifiedVectors {
        self.layer_masking(seed, checkpoint, &[])
    }

    pub fn layer_masking(
        &self,
        seed: u8,
        checkpoint: i64,
        tombstones: &[String],
    ) -> VerifiedVectors {
        let mut export = export(seed, checkpoint);
        export.tombstones = tombstones.to_vec();
        self.layer_from(&export)
    }

    /// Builds, stages, and verifies one layer from an explicit export.
    pub fn layer_from(&self, export: &LiveRows) -> VerifiedVectors {
        let built = build(&self.expected(), export, &self.work_dir()).unwrap();
        let digest = stage(&built, &self.staging()).unwrap();
        verify(&self.store, &digest, &self.expected(), u64::MAX).unwrap()
    }

    pub fn compose(
        &self,
        sequence: u64,
        base: &VerifiedVectors,
        deltas: &[VerifiedVectors],
    ) -> Result<Composition, CompositionRefusal> {
        let expected = self.expected();
        compose(&CompositionSpec {
            expected: &expected,
            sequence,
            base,
            deltas,
            max_deltas: NonZeroUsize::new(4).unwrap(),
        })
    }

    /// The digest the vector selector names now: the predecessor a writer composing from the current selection hands to `publish`.
    pub fn predecessor(&self) -> Option<String> {
        match self.store.read_vector_current().unwrap() {
            CurrentProfile::Current(digest) => Some(digest),
            CurrentProfile::Absent | CurrentProfile::Quarantined => None,
        }
    }

    pub fn publish(&self, composition: &Composition) -> Result<String, CompositionRefusal> {
        publish(
            composition,
            self.predecessor().as_deref(),
            &self.staging(),
            Some(&self.activation()),
            &self.work_dir(),
            &mut |_| Ok(()),
        )
        .map_err(|failure| failure.refusal)
    }

    pub fn verify_composition(&self, digest: &str) -> Result<Vec<String>, CompositionRefusal> {
        verify_composition(
            &self.store,
            digest,
            &self.expected(),
            NonZeroUsize::new(4).unwrap(),
            u64::MAX,
        )
        .map(|verified| verified.composition.members())
    }

    pub fn lifecycle_dir(&self) -> PathBuf {
        self.root.path().join("eidnara").join("lifecycle")
    }

    pub fn generation_dir(&self, digest: &str) -> PathBuf {
        self.lifecycle_dir().join(GENERATIONS_DIR_NAME).join(digest)
    }

    pub fn generations(&self) -> BTreeSet<String> {
        fs::read_dir(self.lifecycle_dir().join(GENERATIONS_DIR_NAME))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    pub fn selector_bytes(&self, name: &str) -> Option<Vec<u8>> {
        fs::read(self.lifecycle_dir().join(name)).ok()
    }

    pub fn write_selector(&self, name: &str, bytes: &[u8]) {
        let path = self.lifecycle_dir().join(name);
        let _ = fs::remove_file(&path);
        fs::write(&path, bytes).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    }

    pub fn corrupt(&self, digest: &str, file: &str) {
        let path = self.generation_dir(digest).join(file);
        let mut bytes = fs::read(&path).unwrap();
        bytes[0] ^= 0xff;
        fs::write(&path, bytes).unwrap();
    }

    pub fn stage_search_seed(&self) -> String {
        self.stage_foreign(
            "search-projection-seed",
            "search.sqlite",
            b"not really a database",
        )
    }

    pub fn stage_foreign(&self, target: &str, rel_path: &str, bytes: &[u8]) -> String {
        let dir = self.work_dir();
        let path = dir.join(rel_path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        let meta = StageMeta {
            target: target.to_owned(),
            release_contract_sha256: "a".repeat(64),
            inputs_lock_sha256: "b".repeat(64),
            source_payload_manifest_sha256: "c".repeat(64),
        };
        self.store
            .stage(
                &[SourceSpec {
                    rel_path: rel_path.to_owned(),
                    source: path,
                    executable: false,
                    expected_size: None,
                    expected_sha256: None,
                }],
                &meta,
                &BTreeSet::new(),
            )
            .unwrap()
    }

    pub fn recover(&self) -> Result<(String, SelectorState), Unavailable> {
        self.recover_within(NonZeroUsize::new(8).unwrap())
    }

    /// Recovers with at most `bound` candidates beside the selected composition.
    pub fn recover_within(
        &self,
        bound: NonZeroUsize,
    ) -> Result<(String, SelectorState), Unavailable> {
        recover(
            &self.store,
            self.transaction(),
            &self.expected(),
            NonZeroUsize::new(4).unwrap(),
            u64::MAX,
            bound,
        )
        .map(|recovered| (recovered.composition.digest, recovered.selector))
    }

    /// Stages a record another build or a foreign stager could have written, bypassing `publish`'s canonical encoding.
    pub fn stage_record(&self, record: &[u8], template: &Composition) -> String {
        let dir = self.work_dir();
        fs::write(dir.join(COMPOSITION_FILE), record).unwrap();
        fs::write(
            dir.join(MEMBERS_FILE_NAME),
            serde_json::to_vec(&WireMembers {
                schema: 1,
                members: template.members(),
            })
            .unwrap(),
        )
        .unwrap();
        let sources: Vec<SourceSpec> = [COMPOSITION_FILE, MEMBERS_FILE_NAME]
            .into_iter()
            .map(|name| SourceSpec {
                rel_path: name.to_owned(),
                source: dir.join(name),
                executable: false,
                expected_size: None,
                expected_sha256: None,
            })
            .collect();
        self.store
            .stage(&sources, &template.stage_meta(), &BTreeSet::new())
            .unwrap()
    }
}

/// The inode of the directory at `dir`, which changes only when another directory takes its name.
pub fn occupant_inode(dir: &std::path::Path) -> u64 {
    std::os::unix::fs::MetadataExt::ino(&fs::metadata(dir).unwrap())
}
