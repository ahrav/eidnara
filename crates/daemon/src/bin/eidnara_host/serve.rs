//! `eidnara-host serve` runs as a daemon.
//!
//! The daemon reads one size-capped, strictly decoded startup envelope from the launcher's pipe.
//! The daemon revalidates the staged generation named by the envelope.
//! The daemon composes the fixed Eidnara, LocalEmbeddings, and ModelExecution profile.
//! `host_runtime::run` acquires the lifetime fence before the runtime lock and writes the `starting` record before publication.
//! `host_runtime::run` performs activation after publication.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fmt::Write as _;
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use daemon::memory_reviewer::activation::bedrock_credential_identity;
use daemon::memory_reviewer::model_request::{BEDROCK_CREDENTIAL_NAME, valid_region};
use hmac::{Hmac, Mac};
use host_runtime::generation::{GenerationStore, ValidatedGeneration};
use host_runtime::harness_closure::{
    ClosureCandidate, ClosureManifest, HarnessClosureStore, ValidatedHarnessClosure,
    manifest_digest,
};
use host_runtime::local_embeddings::LocalEmbeddingsComponent;
use host_runtime::model_execution::ModelExecutionComponent;
use host_runtime::model_execution::aws_helper::TEST_ORIGIN_ENV;
use host_runtime::model_execution::aws_refresh::{
    AwsDispatch, SourceOwner, SystemClock, TransactionRefresh,
};
use host_runtime::model_execution::aws_source::{
    AwsProfileSource, deserialize_present, validate_source_binding,
};
use host_runtime::model_execution::aws_transaction::{
    HelperLimits, OwnerSource, admit_owner_source,
};
use host_runtime::model_execution::backend::{
    BackendError, BackendFuture, BackendRequest, BackendTerminal, ErrorClass, EventSink, Harness,
    HarnessDispatchBackend, LlmExecutionBackend,
};
use host_runtime::model_execution::opencode::{OpenCodeBackend, OpenCodeRuntime};
use host_runtime::model_execution::pi::{PiBackend, PiRuntimeDescriptor};
use host_runtime::model_execution::source_health::{
    SourceHealthCell, SourceKind, SourceObservation,
};
use host_runtime::model_execution::subprocess::group_registry::StateRoot;
use host_runtime::model_execution::subprocess::{
    CREDENTIAL_VALUE_CAP_BYTES, CREDENTIAL_VARIABLES, CredentialMechanism, EnvSnapshot,
    credential_variable_mechanism,
};
use host_runtime::{CancellationToken, HostConfig, HostHandler, HostInit, StaticComposite};
use sha2::Sha256;

use crate::spawn::MAX_ENVELOPE_BYTES;

const ACTIVE_HARNESS_SELECTION: &str = "active-selection.json";
const MEMORY_REVIEWER_IDENTITIES: &str = "memory-reviewer-credential-identities.json";
const ACTIVE_SELECTION_CREDENTIAL_DOMAIN: &[u8] = b"eidnara-active-selection-credential-v1";
const MAX_DESCRIPTOR_ITEMS: usize = 32;
const MAX_DESCRIPTOR_ITEM_BYTES: usize = 4096;

/// The startup envelope is size-capped before decoding.
/// Startup-envelope decoding rejects unknown fields and requires absolute paths.
///
/// The launcher materializes qualified harness candidates before detaching.
/// The serve envelope carries retained closure digests or per-harness unavailability reasons.
/// The serve envelope carries no source paths.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartupEnvelope {
    pub schema: u32,
    pub data_dir: PathBuf,
    pub payload_manifest_digest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opencode: Option<HarnessSnapshot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pi: Option<HarnessSnapshot>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub credentials: BTreeMap<String, String>,
    #[serde(
        default,
        deserialize_with = "deserialize_present",
        skip_serializing_if = "Option::is_none"
    )]
    pub aws_source: Option<AwsProfileSource>,
}

/// The launcher receives parent input.
/// The launcher adds its admitted data root and selected generation digest before invoking `serve`.
/// The launcher sends the immutable snapshot only through stdin and the native pipe.
#[derive(Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LauncherEnvelope {
    pub schema: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opencode: Option<HarnessCandidate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pi: Option<HarnessCandidate>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub credentials: BTreeMap<String, String>,
    #[serde(
        default,
        deserialize_with = "deserialize_present",
        skip_serializing_if = "Option::is_none"
    )]
    pub aws_source: Option<AwsProfileSource>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HarnessCandidate {
    pub manifest_sha256: String,
    /// Empty where the session's install does not hold the pinned files. A start with no daemon running then takes the
    /// copy of the digest that the store has, or of another release that is pinned for the harness, and without one
    /// goes on as if the session had named none. A daemon that runs is not changed by it.
    pub source_roots: BTreeMap<String, PathBuf>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub enum HarnessSnapshot {
    Ready { manifest_sha256: String },
    Unavailable { reason: HarnessUnavailableReason },
}

/// The launcher may hand `serve` only the defined per-harness unavailability reasons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HarnessUnavailableReason {
    DescriptorInvalid,
    ClosureIncomplete,
    ArgumentVariantInvalid,
}

impl HarnessUnavailableReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DescriptorInvalid => "descriptor_invalid",
            Self::ClosureIncomplete => "closure_incomplete",
            Self::ArgumentVariantInvalid => "argument_variant_invalid",
        }
    }
}

pub const STARTUP_ENVELOPE_SCHEMA: u32 = 3;
pub const LAUNCHER_ENVELOPE_SCHEMA: u32 = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct HarnessSelection {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    opencode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pi: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    credential_identities: BTreeMap<String, String>,
    #[serde(
        default,
        deserialize_with = "deserialize_present",
        skip_serializing_if = "Option::is_none"
    )]
    aws_source: Option<AwsProfileSource>,
}

/// Validated launcher state ready to become a daemon startup envelope.
pub struct PreparedLauncherEnvelope {
    data_dir: PathBuf,
    closure_root: PathBuf,
    selection: HarnessSelection,
    opencode: Option<HarnessSnapshot>,
    pi: Option<HarnessSnapshot>,
    credentials: BTreeMap<String, String>,
    pub changed: bool,
}

/// Rules for merging supplied harnesses with the committed selection.
pub enum SelectionMode<'a> {
    Fresh,
    Running {
        credential_identity_key: &'a [u8; 32],
        require_previous_credentials: bool,
    },
}

impl PreparedLauncherEnvelope {
    /// Builds a startup envelope for one validated payload generation.
    pub fn to_startup(&self, payload_manifest_digest: String) -> StartupEnvelope {
        StartupEnvelope {
            schema: STARTUP_ENVELOPE_SCHEMA,
            data_dir: self.data_dir.clone(),
            payload_manifest_digest,
            opencode: self.opencode.clone(),
            pi: self.pi.clone(),
            credentials: self.credentials.clone(),
            aws_source: self.selection.aws_source.clone(),
        }
    }

    /// Persists selected closure digests and keyed credential identities.
    ///
    /// Returns an error when the connection key cannot be read or the selection
    /// cannot be written and synchronized.
    pub fn commit_selection(&self, publication: &Path) -> Result<(), &'static str> {
        let key = credential_identity_key(publication)?;
        commit_start_identities(
            &self.closure_root,
            self.selection.clone(),
            &self.credentials,
            &key,
        )
        .map(drop)
    }
}

impl StartupEnvelope {
    /// Validates schema, absolute data root, canonical digests, and credential bounds.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.schema != STARTUP_ENVELOPE_SCHEMA {
            return Err("unsupported startup envelope schema");
        }
        if !self.data_dir.is_absolute() {
            return Err("startup envelope data_dir must be absolute");
        }
        if !host_runtime::is_canonical_payload_digest(&self.payload_manifest_digest) {
            return Err("startup envelope payload digest is noncanonical");
        }
        validate_snapshot(self.opencode.as_ref())?;
        validate_snapshot(self.pi.as_ref())?;
        validate_credentials(&self.credentials)?;
        validate_source_binding(self.aws_source.as_ref(), &self.credentials)
            .map_err(|_| "startup envelope source conflicts with its credentials")
    }
}

impl LauncherEnvelope {
    pub fn empty() -> Self {
        Self {
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            ..Self::default()
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        if self.schema != LAUNCHER_ENVELOPE_SCHEMA {
            return Err("unsupported launcher envelope schema");
        }
        validate_candidate(self.opencode.as_ref())?;
        validate_candidate(self.pi.as_ref())?;
        validate_credentials(&self.credentials)?;
        validate_source_binding(self.aws_source.as_ref(), &self.credentials)
            .map_err(|_| "launcher envelope source conflicts with its credentials")
    }

    /// Materializes supplied closures and merges them with the active selection.
    ///
    /// Running mode rejects stale selections, unavailable supplied descriptors,
    /// forbidden selection changes, and loss of existing credential identities.
    /// A start that joins a running daemon withholds each supplied candidate whose
    /// digest its committed selection does not hold, so the join copies nothing
    /// for that harness and leaves the selection as it stands.
    /// Closure validation is memoized by digest during this call.
    pub fn prepare(
        self,
        data_dir: PathBuf,
        mode: SelectionMode<'_>,
    ) -> Result<PreparedLauncherEnvelope, &'static str> {
        let closure_root = closure_root(&data_dir);
        let store = HarnessClosureStore::open(&closure_root)
            .map_err(|_| "harness closure root is insecure")?;
        // The validator memoizes results because recorded, supplied, and merged selections can cite the same digest; each `validate` re-hashes the closure tree.
        // The recorded, supplied, and merged selections can cite the same digest.
        // Each `validate` re-hashes the entire closure tree.
        let mut validator = ClosureValidator::new(Some(&store));
        let running = matches!(mode, SelectionMode::Running { .. });
        // `committed` is true when the running daemon's selection file was read and validated.
        let mut committed = false;
        let (previous, mut credential_identities, require_previous_credentials) = match mode {
            SelectionMode::Fresh => {
                read_selection_file(&closure_root)?;
                (HarnessSelection::default(), BTreeMap::new(), false)
            }
            SelectionMode::Running {
                credential_identity_key,
                require_previous_credentials,
            } => (
                match read_selection(&closure_root, &mut validator)? {
                    SelectionState::Active(previous) => {
                        committed = true;
                        previous
                    }
                    SelectionState::Absent => HarnessSelection::default(),
                    // The validator rejects a committed selection whose closure this binary cannot qualify or validate.
                    // A committed selection cannot be merged when this binary cannot qualify or validate its closure.
                    // `stop` clears stale selections.
                    // A fresh start replaces stale selections.
                    SelectionState::Stale => return Err("active harness selection is stale"),
                },
                credential_identities(&self.credentials, credential_identity_key),
                require_previous_credentials,
            ),
        };
        if let Some(source) = &self.aws_source
            && !(running && !require_previous_credentials)
        {
            admit_owner_source(&OwnerSource::from_selector(source))
                .map_err(|_| "aws profile source is not admissible")?;
        }
        let mut aws_source = self.aws_source;
        if running
            && !require_previous_credentials
            && self.credentials.is_empty()
            && aws_source.is_none()
        {
            credential_identities = previous.credential_identities.clone();
            aws_source = previous.aws_source.clone();
        }
        let joining = running && !require_previous_credentials && committed;
        let (opencode_source, pi_source, candidate_digests) =
            join_candidates(self.opencode, self.pi, &previous, running, joining);
        let supplied_opencode = opencode_source.is_some();
        let supplied_pi = pi_source.is_some();
        // Trees the committed selection still cites may back a running backend, so the
        // store refuses to repair them in place instead of unlinking them.
        let protected: BTreeSet<String> = [previous.opencode.as_deref(), previous.pi.as_deref()]
            .into_iter()
            .flatten()
            .map(str::to_owned)
            .collect();
        let opencode_candidate =
            materialize_snapshot("opencode", opencode_source, &mut validator, &protected);
        let pi_candidate = materialize_snapshot("pi", pi_source, &mut validator, &protected);
        if running
            && ((supplied_opencode
                && matches!(
                    &opencode_candidate,
                    Some(HarnessSnapshot::Unavailable { .. })
                ))
                || (supplied_pi
                    && matches!(&pi_candidate, Some(HarnessSnapshot::Unavailable { .. }))))
        {
            return Err("new owner supplied an unavailable harness descriptor");
        }
        let next_opencode = match &opencode_candidate {
            Some(HarnessSnapshot::Ready { manifest_sha256 }) => Some(manifest_sha256.clone()),
            _ => None,
        };
        let next_pi = match &pi_candidate {
            Some(HarnessSnapshot::Ready { manifest_sha256 }) => Some(manifest_sha256.clone()),
            _ => None,
        };
        let (selection, changed) = merge_selection(
            &previous,
            next_opencode,
            next_pi,
            credential_identities,
            aws_source,
            require_previous_credentials,
        )?;
        let opencode = selected_snapshot(
            "opencode",
            selection.opencode.as_deref(),
            opencode_candidate,
            &mut validator,
        );
        let pi = selected_snapshot("pi", selection.pi.as_deref(), pi_candidate, &mut validator);
        // Pruning runs after validation and materialization.
        // The pruner protects every digest referenced by the active, candidate, or merged selection from pruning.
        // failed validation cannot delete the only recoverable closure.
        let mut protected = candidate_digests;
        protected.extend(previous.opencode.iter().cloned());
        protected.extend(previous.pi.iter().cloned());
        protected.extend(selection.opencode.iter().cloned());
        protected.extend(selection.pi.iter().cloned());
        // The copies that this release pins stay, whichever harness starts: the install that one was made from can
        // have been upgraded since.
        let pinned = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES.iter();
        protected.extend(pinned.map(|(_, digest, _)| (*digest).to_owned()));
        store
            .prune(&protected)
            .map_err(|_| "harness closure prune failed")?;
        Ok(PreparedLauncherEnvelope {
            data_dir,
            closure_root,
            selection,
            opencode,
            pi,
            credentials: self.credentials,
            changed,
        })
    }
}

/// A start that joins a running daemon keeps the harnesses of its committed selection: a candidate whose digest that
/// selection does not hold is withheld here, before any copy. A harness that the selection lacks has no daemon-side
/// model calls, which read `descriptor_absent`, until a fresh start; one that it holds with another qualified digest,
/// as behind an upgrade of Pi, goes on from the copy that the daemon was started with. A candidate without files is
/// withheld from every daemon that runs, at a restart too: it brings nothing, and a copy that the store has would
/// change the selection. The returned digests are those of every supplied candidate, withheld or not, so the prune
/// keeps a retained copy of a withheld digest.
fn join_candidates(
    opencode: Option<HarnessCandidate>,
    pi: Option<HarnessCandidate>,
    previous: &HarnessSelection,
    running: bool,
    joining: bool,
) -> (
    Option<HarnessCandidate>,
    Option<HarnessCandidate>,
    BTreeSet<String>,
) {
    let digests = [opencode.as_ref(), pi.as_ref()]
        .into_iter()
        .flatten()
        .map(|candidate| candidate.manifest_sha256.clone())
        .collect();
    let kept = |candidate: &HarnessCandidate, selected: &Option<String>| {
        !(running && candidate.source_roots.is_empty())
            && (!joining || selected.as_ref() == Some(&candidate.manifest_sha256))
    };
    let opencode = opencode.filter(|candidate| kept(candidate, &previous.opencode));
    let pi = pi.filter(|candidate| kept(candidate, &previous.pi));
    (opencode, pi, digests)
}

fn merge_selection(
    previous: &HarnessSelection,
    opencode: Option<String>,
    pi: Option<String>,
    credential_identities: BTreeMap<String, String>,
    aws_source: Option<AwsProfileSource>,
    require_previous_credentials: bool,
) -> Result<(HarnessSelection, bool), &'static str> {
    let mut selection = previous.clone();
    if let Some(opencode) = opencode {
        selection.opencode = Some(opencode);
    }
    if let Some(pi) = pi {
        selection.pi = Some(pi);
    }
    let changed = selection.opencode != previous.opencode
        || selection.pi != previous.pi
        || credential_identities != previous.credential_identities
        || aws_source != previous.aws_source;
    if require_previous_credentials && changed {
        return Err("restart cannot change the active harness selection");
    }
    let identity_lost = previous
        .credential_identities
        .iter()
        .any(|(name, identity)| credential_identities.get(name) != Some(identity));
    let source_replaced = previous.aws_source.is_some() && aws_source != previous.aws_source;
    if changed && (identity_lost || source_replaced) {
        return Err("new owner cannot preserve the active credential source");
    }
    selection.credential_identities = credential_identities;
    selection.aws_source = aws_source;
    Ok((selection, changed))
}

fn ready_digest(snapshot: Option<&HarnessSnapshot>) -> Option<String> {
    match snapshot {
        Some(HarnessSnapshot::Ready { manifest_sha256 }) => Some(manifest_sha256.clone()),
        Some(HarnessSnapshot::Unavailable { .. }) | None => None,
    }
}

fn credential_identities(
    credentials: &BTreeMap<String, String>,
    connection_key: &[u8; 32],
) -> BTreeMap<String, String> {
    let derived = hmac_sha256(connection_key, &[ACTIVE_SELECTION_CREDENTIAL_DOMAIN]);
    credentials
        .iter()
        // Static AWS credentials rotate; keying on them would refuse a start with rotated values.
        .filter(|(name, _)| {
            credential_variable_mechanism(name) == Some(CredentialMechanism::DirectApiKey)
        })
        .map(|(name, value)| {
            let name_len = (name.len() as u64).to_be_bytes();
            let value_len = (value.len() as u64).to_be_bytes();
            let digest = hmac_sha256(
                &derived,
                &[&name_len, name.as_bytes(), &value_len, value.as_bytes()],
            );
            let mut identity = String::with_capacity(digest.len() * 2);
            for byte in digest {
                write!(identity, "{byte:02x}").expect("writing to a String cannot fail");
            }
            (name.clone(), identity)
        })
        .collect()
}

fn bedrock_identity(
    credentials: &BTreeMap<String, String>,
    connection_key: &[u8; 32],
) -> Option<String> {
    let access_key_id = credentials.get(BEDROCK_CREDENTIAL_NAME)?;
    let region = credentials
        .get("AWS_REGION")
        .filter(|region| valid_region(region))?;
    Some(bedrock_credential_identity(
        connection_key,
        region,
        access_key_id,
    ))
}

fn commit_start_identities(
    closure_root: &Path,
    mut selection: HarnessSelection,
    credentials: &BTreeMap<String, String>,
    connection_key: &[u8; 32],
) -> Result<BTreeMap<String, String>, &'static str> {
    selection.credential_identities = credential_identities(credentials, connection_key);
    write_selection(closure_root, &selection)?;
    let bedrock = bedrock_identity(credentials, connection_key);
    match &bedrock {
        Some(identity) => {
            let bytes = serde_json::to_vec(&serde_json::json!({
                "schema": 1,
                "credential_identities": { BEDROCK_CREDENTIAL_NAME: identity },
            }))
            .map_err(|_| "memory reviewer identity serialization failed")?;
            write_private_file(closure_root, MEMORY_REVIEWER_IDENTITIES, &bytes)?;
        }
        None => match std::fs::remove_file(closure_root.join(MEMORY_REVIEWER_IDENTITIES)) {
            Ok(()) => std::fs::File::open(closure_root)
                .and_then(|dir| dir.sync_all())
                .map_err(|_| "memory reviewer identity fsync failed")?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err("memory reviewer identity removal failed"),
        },
    }
    let mut identities = selection.credential_identities;
    identities.extend(bedrock.map(|identity| (BEDROCK_CREDENTIAL_NAME.to_owned(), identity)));
    Ok(identities)
}

fn hmac_sha256(key: &[u8], segments: &[&[u8]]) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts any key length");
    for segment in segments {
        mac.update(segment);
    }
    mac.finalize().into_bytes().into()
}

/// The activation record names a credential by the identity the selection file shows for it, so the MemoryReviewer host receives the map from the same derivation that the selection commits.
fn selection_commit_hook(
    selection: HarnessSelection,
    credentials: BTreeMap<String, String>,
    selection_root: PathBuf,
    memory_reviewer_host: Arc<daemon::memory_reviewer::worker::MemoryReviewerHost>,
) -> daemon::ConnectionKeyHook {
    Box::new(move |key| {
        let identities = commit_start_identities(&selection_root, selection, &credentials, &key)?;
        let _ = memory_reviewer_host.credential_identities.set(identities);
        Ok(())
    })
}

/// Reads the 32-byte connection key used to derive credential identities.
///
/// Returns an error when the connection file is unavailable or carries a key of
/// another length.
pub fn credential_identity_key(publication: &Path) -> Result<[u8; 32], &'static str> {
    let info = host_runtime::read_connection_file(publication)
        .map_err(|_| "connection key is unavailable")?;
    info.key
        .as_slice()
        .try_into()
        .map_err(|_| "connection key is invalid")
}

fn validate_credentials(credentials: &BTreeMap<String, String>) -> Result<(), &'static str> {
    for (name, value) in credentials {
        if !CREDENTIAL_VARIABLES.contains(&name.as_str()) {
            return Err("credential source contains an unsupported variable");
        }
        if value.is_empty() {
            return Err("credential source contains an empty value");
        }
        // Unix environment entries cannot carry NUL, so `Command::env` would refuse the value at the first harness spawn.
        if value.contains('\0') {
            return Err("credential value contains a NUL byte");
        }
        if value.len() > CREDENTIAL_VALUE_CAP_BYTES {
            return Err("credential value exceeds its size cap");
        }
    }
    Ok(())
}

fn validate_candidate(candidate: Option<&HarnessCandidate>) -> Result<(), &'static str> {
    let Some(candidate) = candidate else {
        return Ok(());
    };
    if !host_runtime::is_canonical_payload_digest(&candidate.manifest_sha256) {
        return Err("harness manifest digest is noncanonical");
    }
    if candidate.source_roots.len() > MAX_DESCRIPTOR_ITEMS {
        return Err("harness source-root map is out of bounds");
    }
    for (name, path) in &candidate.source_roots {
        if name.is_empty()
            || name.len() > 128
            || !name.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-'
            })
        {
            return Err("harness source-root name is invalid");
        }
        if !path.is_absolute()
            || path.as_os_str().is_empty()
            || path.as_os_str().len() > MAX_DESCRIPTOR_ITEM_BYTES
        {
            return Err("harness source-root path is invalid");
        }
    }
    Ok(())
}

fn validate_snapshot(snapshot: Option<&HarnessSnapshot>) -> Result<(), &'static str> {
    match snapshot {
        None => Ok(()),
        Some(HarnessSnapshot::Ready { manifest_sha256 }) => {
            if host_runtime::is_canonical_payload_digest(manifest_sha256) {
                Ok(())
            } else {
                Err("harness snapshot digest is noncanonical")
            }
        }
        Some(HarnessSnapshot::Unavailable { .. }) => Ok(()),
    }
}

fn qualified_manifest(
    harness: &str,
    expected_digest: &str,
) -> Result<ClosureManifest, HarnessUnavailableReason> {
    let (_, _, bytes) = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES
        .iter()
        .find(|(name, digest, _)| *name == harness && *digest == expected_digest)
        .ok_or(HarnessUnavailableReason::DescriptorInvalid)?;
    let manifest: ClosureManifest =
        serde_json::from_str(bytes).map_err(|_| HarnessUnavailableReason::DescriptorInvalid)?;
    if manifest.harness != harness
        || manifest_digest(&manifest)
            .map_err(|_| HarnessUnavailableReason::DescriptorInvalid)?
            .as_str()
            != expected_digest
    {
        return Err(HarnessUnavailableReason::DescriptorInvalid);
    }
    // invalid descriptor.
    if manifest.argument_variant != "run_prompt" {
        return Err(HarnessUnavailableReason::ArgumentVariantInvalid);
    }
    Ok(manifest)
}

/// Memoizes closure validation results by manifest digest for one preparation pass.
struct ClosureValidator<'a> {
    store: Option<&'a HarnessClosureStore>,
    validated: BTreeMap<String, bool>,
}

impl<'a> ClosureValidator<'a> {
    fn new(store: Option<&'a HarnessClosureStore>) -> Self {
        Self {
            store,
            validated: BTreeMap::new(),
        }
    }

    fn store(&self) -> Option<&'a HarnessClosureStore> {
        self.store
    }

    fn is_valid(&mut self, digest: &str) -> bool {
        if let Some(known) = self.validated.get(digest) {
            return *known;
        }
        let valid = self
            .store
            .and_then(|store| store.validate(digest).ok())
            .is_some();
        self.validated.insert(digest.to_owned(), valid);
        valid
    }

    /// The validator records digests validated by `materialize`.
    fn note_valid(&mut self, digest: &str) {
        self.validated.insert(digest.to_owned(), true);
    }
}

/// The digests of the `closures` of `harness`, by the version that each manifest names. The lock begins with the
/// release that CI runs, so a place in the list says nothing of an age.
fn newest_first<'a>(closures: &'a [(&str, &str, &str)], harness: &str) -> Vec<&'a str> {
    #[derive(serde::Deserialize)]
    struct Release {
        version: String,
    }
    let numbers = |manifest: &str| -> Vec<u64> {
        serde_json::from_str::<Release>(manifest).map_or_else(
            |_| Vec::new(),
            |release| {
                let parts = release.version.split('.');
                parts.map(|part| part.parse().unwrap_or(0)).collect()
            },
        )
    };
    let mut releases: Vec<(Vec<u64>, &str)> = closures
        .iter()
        .filter(|(name, _, _)| *name == harness)
        .map(|(_, digest, manifest)| (numbers(manifest), *digest))
        .collect();
    releases.sort_by(|left, right| right.0.cmp(&left.0));
    releases.into_iter().map(|(_, digest)| digest).collect()
}

fn materialize_snapshot(
    harness: &str,
    candidate: Option<HarnessCandidate>,
    validator: &mut ClosureValidator<'_>,
    protected: &BTreeSet<String>,
) -> Option<HarnessSnapshot> {
    let candidate = candidate?;
    let manifest = match qualified_manifest(harness, &candidate.manifest_sha256) {
        Ok(manifest) => manifest,
        Err(reason) => return Some(HarnessSnapshot::Unavailable { reason }),
    };
    let Some(store) = validator.store() else {
        return Some(HarnessSnapshot::Unavailable {
            reason: HarnessUnavailableReason::ClosureIncomplete,
        });
    };
    if validator.is_valid(&candidate.manifest_sha256) {
        return Some(HarnessSnapshot::Ready {
            manifest_sha256: candidate.manifest_sha256,
        });
    }
    if candidate.source_roots.is_empty() {
        // The install is of no pinned release, so any copy of one serves.
        let pinned = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES;
        return newest_first(pinned, harness)
            .into_iter()
            .find(|digest| validator.is_valid(digest))
            .map(|digest| HarnessSnapshot::Ready {
                manifest_sha256: digest.to_owned(),
            });
    }
    let closure = ClosureCandidate {
        manifest,
        source_roots: candidate.source_roots,
    };
    match store.materialize(&closure, protected) {
        Ok(validated) => {
            validator.note_valid(validated.digest());
            Some(HarnessSnapshot::Ready {
                manifest_sha256: validated.digest().to_owned(),
            })
        }
        Err(_) => Some(HarnessSnapshot::Unavailable {
            reason: HarnessUnavailableReason::ClosureIncomplete,
        }),
    }
}

fn selected_snapshot(
    harness: &str,
    digest: Option<&str>,
    candidate: Option<HarnessSnapshot>,
    validator: &mut ClosureValidator<'_>,
) -> Option<HarnessSnapshot> {
    if matches!(candidate, Some(HarnessSnapshot::Unavailable { .. })) {
        return candidate;
    }
    let digest = digest?;
    if qualified_manifest(harness, digest).is_err() || !validator.is_valid(digest) {
        return Some(HarnessSnapshot::Unavailable {
            reason: HarnessUnavailableReason::ClosureIncomplete,
        });
    }
    Some(HarnessSnapshot::Ready {
        manifest_sha256: digest.to_owned(),
    })
}

/// Classification of the committed harness-selection file.
enum SelectionState {
    Absent,
    Active(HarnessSelection),
    Stale,
}

#[derive(Debug)]
enum SelectionFile {
    Absent,
    Valid(HarnessSelection),
    Invalid,
}

fn read_selection_file(closure_root: &Path) -> Result<SelectionFile, &'static str> {
    let path = closure_root.join(ACTIVE_HARNESS_SELECTION);
    let file = match std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(SelectionFile::Absent);
        }
        Err(_) => return Err("active harness selection is unreadable"),
    };
    let metadata = file
        .metadata()
        .map_err(|_| "active harness selection is unreadable")?;
    // `write_selection` promotes by `rename`, which cannot replace a directory, so a directory at this name blocks every later commit and must fail before a spawn rather than read as replaceable stale state.
    if metadata.is_dir() {
        return Err("active harness selection is a directory");
    }
    let root_metadata =
        std::fs::metadata(closure_root).map_err(|_| "active harness selection is unreadable")?;
    if !metadata.is_file()
        || metadata.len() == 0
        || metadata.len() > MAX_ENVELOPE_BYTES as u64
        || metadata.permissions().mode() & 0o077 != 0
        || metadata.nlink() != 1
        || metadata.uid() != root_metadata.uid()
    {
        return Ok(SelectionFile::Invalid);
    }
    // The size check above read the metadata, not the bytes; a file appended after it is bounded here too.
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    (&file)
        .take(MAX_ENVELOPE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "active harness selection is unreadable")?;
    if bytes.len() > MAX_ENVELOPE_BYTES {
        return Ok(SelectionFile::Invalid);
    }
    // Serde decodes a struct from a JSON array as well as an object; the selection is only an object.
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return Ok(SelectionFile::Invalid);
    };
    if !value.is_object() {
        return Ok(SelectionFile::Invalid);
    }
    let Ok(selection) = serde_json::from_value::<HarnessSelection>(value) else {
        return Ok(SelectionFile::Invalid);
    };
    if selection
        .credential_identities
        .iter()
        .any(|(name, identity)| {
            !CREDENTIAL_VARIABLES.contains(&name.as_str())
                || !host_runtime::is_canonical_payload_digest(identity)
        })
    {
        return Ok(SelectionFile::Invalid);
    }
    Ok(SelectionFile::Valid(selection))
}

/// Returns `Stale` when a selected harness no longer has a qualified, valid closure.
fn read_selection(
    closure_root: &Path,
    validator: &mut ClosureValidator<'_>,
) -> Result<SelectionState, &'static str> {
    let selection = match read_selection_file(closure_root)? {
        SelectionFile::Absent => return Ok(SelectionState::Absent),
        SelectionFile::Invalid => return Err("active harness selection is invalid"),
        SelectionFile::Valid(selection) => selection,
    };
    for (harness, digest) in [
        ("opencode", selection.opencode.as_deref()),
        ("pi", selection.pi.as_deref()),
    ] {
        if let Some(digest) = digest
            && (qualified_manifest(harness, digest).is_err() || !validator.is_valid(digest))
        {
            return Ok(SelectionState::Stale);
        }
    }
    Ok(SelectionState::Active(selection))
}

fn write_selection(closure_root: &Path, selection: &HarnessSelection) -> Result<(), &'static str> {
    let bytes = serde_json::to_vec(selection).map_err(|_| "selection serialization failed")?;
    write_private_file(closure_root, ACTIVE_HARNESS_SELECTION, &bytes)
}

fn write_private_file(closure_root: &Path, name: &str, bytes: &[u8]) -> Result<(), &'static str> {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "active harness selection clock failed")?
        .as_nanos();
    let temp = closure_root.join(format!(".{name}.{}.{nonce}.tmp", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(&temp)
        .map_err(|_| "active harness selection temp creation failed")?;
    // `open` applies the umask to `mode`, and a launcher inherited umask that masks owner bits would leave a selector no later invocation can open; `fchmod` through the descriptor restores the exact mode before promotion.
    file.set_permissions(std::fs::Permissions::from_mode(0o600))
        .map_err(|_| "active harness selection temp creation failed")?;
    let final_path = closure_root.join(name);
    let mut promoted = false;
    let result = (|| {
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|_| "active harness selection write failed")?;
        std::fs::rename(&temp, &final_path)
            .map_err(|_| "active harness selection promotion failed")?;
        promoted = true;
        #[cfg(debug_assertions)]
        if std::env::var_os("EIDNARA_HOST_TEST_FAIL_SELECTION_FSYNC").is_some() {
            return Err("injected active selection fsync failure");
        }
        std::fs::File::open(closure_root)
            .and_then(|dir| dir.sync_all())
            .map_err(|_| "active harness selection fsync failed")
    })();
    if !promoted {
        let _ = std::fs::remove_file(temp);
    } else if result.is_err() {
        let _ = std::fs::remove_file(&final_path);
        let _ = std::fs::File::open(closure_root).and_then(|dir| dir.sync_all());
    }
    result
}

pub fn clear_active_selection() -> Result<(), &'static str> {
    let data_dir = host_runtime::data_dir_path(None)
        .ok()
        .ok_or("active harness selection root is unavailable")?;
    clear_selection_at(&closure_root(&data_dir))
}

fn clear_selection_at(closure_root: &Path) -> Result<(), &'static str> {
    let path = closure_root.join(ACTIVE_HARNESS_SELECTION);
    match std::fs::symlink_metadata(&path) {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err("active harness selection is unreadable"),
    }
    HarnessClosureStore::open(closure_root)
        .map_err(|_| "active harness selection root is unavailable")?;
    read_selection_file(closure_root)?;
    #[cfg(debug_assertions)]
    if std::env::var_os("EIDNARA_HOST_TEST_FAIL_SELECTION_REMOVAL").is_some() {
        return Err("injected active selection removal failure");
    }
    match std::fs::remove_file(path) {
        Ok(()) => std::fs::File::open(closure_root)
            .and_then(|dir| dir.sync_all())
            .map_err(|_| "active harness selection fsync failed"),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("active harness selection removal failed"),
    }
}

struct UnavailableBackend {
    subreason: &'static str,
}

impl LlmExecutionBackend for UnavailableBackend {
    fn execute(
        &self,
        _request: BackendRequest,
        _events: EventSink,
        _cancel: CancellationToken,
    ) -> BackendFuture {
        let message = format!("harness_unavailable: {}", self.subreason);
        Box::pin(async move {
            BackendTerminal::Failed(BackendError {
                class: ErrorClass::Permanent,
                message,
                retry_after_secs: None,
                provider_code: None,
            })
        })
    }

    fn unavailable_reason(&self, _harness: Harness) -> Option<&'static str> {
        Some(self.subreason)
    }
}

/// `<data dir>/<managed dir>/harness-closures`, the closure store root the lifecycle
/// launcher stages into and the daemon reads from.
fn closure_root(data_dir: &Path) -> PathBuf {
    data_dir
        .join(host_runtime::MANAGED_DIR_NAME)
        .join("harness-closures")
}

/// The host's one profile source owner. Startup re-admits the selected graph, and that
/// identity is the baseline every later refresh must match.
fn aws_dispatch(
    selector: &AwsProfileSource,
    state_root: &StateRoot,
) -> Result<AwsDispatch, &'static str> {
    let source = OwnerSource::from_selector(selector);
    let admitted =
        admit_owner_source(&source).map_err(|_| "aws profile source is not admissible")?;
    let refresh = aws_refresh(source, state_root)?;
    let health = SourceHealthCell::new(SourceObservation::unknown(SourceKind::Profile));
    let owner = SourceOwner::new(refresh, SystemClock, admitted, health);
    Ok(AwsDispatch::new(owner, selector.region().to_owned()))
}

/// The refresh every credential demand runs. On Linux the helper executes `/proc/self/exe`, the image this daemon
/// runs, so removing or replacing the staged launcher's pathname after launch leaves the helper unchanged.
fn aws_refresh(
    source: OwnerSource,
    state_root: &StateRoot,
) -> Result<TransactionRefresh, &'static str> {
    #[cfg(target_os = "linux")]
    let executable = PathBuf::from("/proc/self/exe");
    #[cfg(not(target_os = "linux"))]
    let executable = std::env::current_exe().map_err(|_| "host executable path is unavailable")?;
    let test_origin = std::env::var(TEST_ORIGIN_ENV).ok();
    Ok(TransactionRefresh::new(
        source,
        executable,
        state_root.clone(),
        HelperLimits::default(),
        test_origin,
    ))
}

fn harness_backend(
    envelope: &StartupEnvelope,
    env: &EnvSnapshot,
    aws: Option<&AwsDispatch>,
    state_root: &StateRoot,
) -> Result<HarnessDispatchBackend, &'static str> {
    let closure_root = closure_root(&envelope.data_dir);
    let store = HarnessClosureStore::open(&closure_root).ok();

    // A snapshot the launcher marked `Ready` that no longer validates here is a startup failure: publishing would advertise a harness the daemon cannot execute while the committed selection records it as ready. Only an explicitly `Unavailable` or absent snapshot installs the unavailable backend.
    let ready = |snapshot: Option<&HarnessSnapshot>| {
        matches!(snapshot, Some(HarnessSnapshot::Ready { .. }))
    };
    let degraded = |harness: &str, snapshot: Option<&HarnessSnapshot>, reason: &'static str| {
        if ready(snapshot) {
            log_cause(&format_args!(
                "ready {harness} harness closure refused: {reason}"
            ));
            Err("ready harness closure failed revalidation")
        } else {
            Ok(unavailable(reason))
        }
    };
    let opencode: Arc<dyn LlmExecutionBackend> =
        match open_snapshot(envelope.opencode.as_ref(), "opencode", store.as_ref()) {
            Ok(closure) => match closure.manifest().executable.clone() {
                Some(executable_node) => Arc::new(
                    OpenCodeBackend::new(
                        OpenCodeRuntime {
                            closure,
                            executable_node,
                        },
                        env.clone(),
                        state_root.clone(),
                    )
                    .with_aws_source(aws.cloned()),
                ),
                None => degraded("opencode", envelope.opencode.as_ref(), "closure_incomplete")?,
            },
            Err(reason) => degraded("opencode", envelope.opencode.as_ref(), reason)?,
        };
    let pi: Arc<dyn LlmExecutionBackend> =
        match open_snapshot(envelope.pi.as_ref(), "pi", store.as_ref()) {
            Ok(closure) => {
                let manifest = closure.manifest();
                match (manifest.interpreter.clone(), manifest.entrypoint.clone()) {
                    (Some(interpreter_node), Some(entrypoint_node)) => {
                        let provider_extension_nodes = manifest.extensions.clone();
                        Arc::new(
                            PiBackend::new(
                                PiRuntimeDescriptor {
                                    closure,
                                    interpreter_node,
                                    entrypoint_node,
                                    provider_extension_nodes,
                                },
                                env.clone(),
                                state_root.clone(),
                            )
                            .with_aws_source(aws.cloned()),
                        )
                    }
                    _ => degraded("pi", envelope.pi.as_ref(), "closure_incomplete")?,
                }
            }
            Err(reason) => degraded("pi", envelope.pi.as_ref(), reason)?,
        };
    Ok(HarnessDispatchBackend::new(opencode, pi))
}

fn unavailable(reason: &'static str) -> Arc<dyn LlmExecutionBackend> {
    Arc::new(UnavailableBackend { subreason: reason })
}

fn open_snapshot(
    snapshot: Option<&HarnessSnapshot>,
    harness: &str,
    store: Option<&HarnessClosureStore>,
) -> Result<Arc<ValidatedHarnessClosure>, &'static str> {
    let Some(snapshot) = snapshot else {
        return Err("descriptor_absent");
    };
    match snapshot {
        HarnessSnapshot::Unavailable { reason } => Err(reason.as_str()),
        HarnessSnapshot::Ready { manifest_sha256 } => {
            // Serve opens only a closure its own build qualifies, with the reason a start gives an unqualified
            // candidate: a launcher of another build can name a digest this build does not qualify.
            qualified_manifest(harness, manifest_sha256)
                .map_err(HarnessUnavailableReason::as_str)?;
            let store = store.ok_or("closure_incomplete")?;
            let closure = store
                .validate(manifest_sha256)
                .map_err(|_| "closure_incomplete")?;
            if closure.manifest().harness != harness {
                return Err("descriptor_invalid");
            }
            if closure.manifest().argument_variant != "run_prompt" {
                return Err("argument_variant_invalid");
            }
            // The release that answers for as long as this daemon runs. A session that joins it can have another one installed.
            let ClosureManifest {
                package, version, ..
            } = closure.manifest();
            let _ = writeln!(
                std::io::stderr(),
                "eidnara-host serve: {harness} model calls run on {package} {version}, closure {manifest_sha256}"
            );
            Ok(Arc::new(closure))
        }
    }
}

fn verifies_claims(envelope: &StartupEnvelope) -> bool {
    !envelope.credentials.is_empty() || envelope.aws_source.is_some()
}

fn read_envelope() -> Result<StartupEnvelope, &'static str> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .lock()
        .take(MAX_ENVELOPE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "startup envelope read failed")?;
    if bytes.len() > MAX_ENVELOPE_BYTES {
        return Err("startup envelope exceeds size bound");
    }
    let envelope: StartupEnvelope =
        serde_json::from_slice(&bytes).map_err(|_| "startup envelope is malformed")?;
    envelope.validate()?;
    Ok(envelope)
}

/// The launcher writes the whole envelope and closes its end before the command's lifecycle work starts, so a read that is still open after this long has no writer that intends to finish.
const LAUNCHER_ENVELOPE_READ: std::time::Duration = std::time::Duration::from_secs(5);

/// Separates an envelope the launcher wrote incorrectly from one the command could not read, because the lifecycle result reports the first as `harness_unavailable` and the second as `internal_error`.
#[derive(Debug, PartialEq, Eq)]
pub enum LauncherEnvelopeError {
    /// The bytes never arrived, exceeded the size bound, were not JSON, or carry an unknown schema.
    Unreadable(&'static str),
    /// The envelope decoded as schema 1 but a harness descriptor or credential failed validation; `subreason` is the contract's closed `harness_unavailable` id for it.
    Invalid {
        message: &'static str,
        subreason: &'static str,
    },
}

impl LauncherEnvelopeError {
    pub fn message(&self) -> &'static str {
        match self {
            Self::Unreadable(message) | Self::Invalid { message, .. } => message,
        }
    }

    fn invalid(message: &'static str) -> Self {
        Self::Invalid {
            message,
            subreason: envelope_subreason(message),
        }
    }
}

/// Maps a `LauncherEnvelope::validate` message onto the contract's `harness_unavailable` subreason ids.
fn envelope_subreason(message: &'static str) -> &'static str {
    match message {
        "credential value exceeds its size cap" => "credential_value_too_large",
        "credential source contains an empty value" => "credential_missing",
        "credential source contains an unsupported variable" => "provider_unsupported",
        _ => "descriptor_invalid",
    }
}

/// Reads one size-capped launcher envelope from standard input.
///
/// A terminal, empty input yields [`LauncherEnvelope::empty`]. `Unreadable` covers
/// I/O failure, input above `MAX_ENVELOPE_BYTES`, malformed JSON, an unknown schema,
/// or a pipe that reaches neither end of file nor the size bound within
/// `LAUNCHER_ENVELOPE_READ`; `Invalid` covers a schema-1 envelope whose harness
/// descriptors or credentials fail validation. The read runs on a helper thread so a
/// writer that never closes its end cannot hold the command before it emits a result.
pub fn read_launcher_envelope() -> Result<LauncherEnvelope, LauncherEnvelopeError> {
    use LauncherEnvelopeError::Unreadable;
    if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
        return Ok(LauncherEnvelope::empty());
    }
    // A command whose data root does not resolve refuses that root, so it waits for no envelope.
    if host_runtime::data_dir_path(None).is_err() {
        return Ok(LauncherEnvelope::empty());
    }
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("launcher-envelope".to_owned())
        .spawn(move || {
            let mut bytes = Vec::new();
            let result = std::io::stdin()
                .lock()
                .take(MAX_ENVELOPE_BYTES as u64 + 1)
                .read_to_end(&mut bytes)
                .map(|_| bytes);
            // The receiver is gone only after a timeout, when the bytes are no longer wanted.
            let _ = sender.send(result);
        })
        .map_err(|_| Unreadable("launcher envelope reader thread failed"))?;
    let bytes = match receiver.recv_timeout(LAUNCHER_ENVELOPE_READ) {
        Ok(Ok(bytes)) => bytes,
        Ok(Err(_)) => return Err(Unreadable("launcher envelope read failed")),
        Err(_) => return Err(Unreadable("launcher envelope read timed out")),
    };
    if bytes.is_empty() {
        return Ok(LauncherEnvelope::empty());
    }
    if bytes.len() > MAX_ENVELOPE_BYTES {
        return Err(Unreadable("launcher envelope exceeds size bound"));
    }
    let envelope: LauncherEnvelope =
        serde_json::from_slice(&bytes).map_err(|_| Unreadable("launcher envelope is malformed"))?;
    if envelope.schema != LAUNCHER_ENVELOPE_SCHEMA {
        return Err(Unreadable("unsupported launcher envelope schema"));
    }
    envelope
        .validate()
        .map_err(LauncherEnvelopeError::invalid)?;
    Ok(envelope)
}

fn storage_init(root: &Path) -> Result<HostInit, &'static str> {
    let managed =
        host_runtime::managed_dir_path(Some(root)).map_err(|_| "managed directory path failed")?;
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&managed)
        .map_err(|_| "managed directory creation failed")?;
    let descriptor = daemon::managed_store_descriptor(root)?;
    Ok(HostInit {
        host_capabilities: Vec::new(),
        storage: Some(serde_json::to_value(descriptor).expect("storage descriptor serializes")),
    })
}

fn local_embeddings_component(generation: &ValidatedGeneration) -> LocalEmbeddingsComponent {
    #[cfg(target_os = "macos")]
    {
        let _ = generation;
        LocalEmbeddingsComponent::unsupported("local_embeddings_unsupported")
    }
    #[cfg(not(target_os = "macos"))]
    {
        local_embeddings_from_manifest(
            &generation.manifest.files,
            &generation.descriptor_root_path(),
        )
    }
}

#[cfg(not(target_os = "macos"))]
#[path = "payload_local_embeddings.rs"]
mod payload_local_embeddings;

/// Every Linux generation runs the embedding lane, so a validated generation that lacks the ORT
/// library or the bundle manifest is a broken payload: `degraded`, which status and doctor
/// surface. `unsupported` is reserved for platforms the host does not ship. The generation
/// manifest carries `bundle_manifest.sha256` forward because it authenticates the bundle;
/// otherwise, a replaced bundle can remain self-consistent while serving different embeddings.
#[cfg(not(target_os = "macos"))]
fn local_embeddings_from_manifest(
    files: &[host_runtime::generation::ManifestFile],
    descriptor_root: &Path,
) -> LocalEmbeddingsComponent {
    payload_local_embeddings::component(descriptor_root, |path| {
        files
            .iter()
            .find(|entry| entry.path == path)
            .map(|entry| entry.sha256.as_str())
    })
}

/// Writes the cause of a stable error on standard error, the daemon's log.
fn log_cause(error: &impl std::fmt::Display) {
    let _ = writeln!(std::io::stderr(), "eidnara-host serve: {error}");
}

/// Revalidates startup state and runs the fixed host profile until shutdown.
///
/// The Tokio runtime uses four worker threads. SIGTERM or SIGINT cancels the
/// host. Initialization, signal setup, and host failures return stable errors.
pub fn run() -> Result<(), &'static str> {
    daemon::process_memory::limit_c_heap_arenas();
    daemon::descriptor_table::reserve();
    let envelope = read_envelope()?;
    let root = envelope.data_dir.clone();

    // The daemon serves only the generation selected by the envelope. This is the one full validation of the
    // running generation: a warm demand reads only its manifest (`generation_staged_from` in `eidnara-host.rs`).
    // The embedding lane loads its staged files at most once, when something first needs it, and holds them to
    // their recorded digests then; the AWS credential helper runs the running image (`aws_refresh`).
    let store = GenerationStore::open_probe(Some(&root))
        .inspect_err(log_cause)
        .map_err(|_| "generation store probe failed")?
        .ok_or("generation store is missing")?;
    let generation = store
        .validate(&envelope.payload_manifest_digest)
        .map_err(|_| "staged generation failed revalidation")?;

    let publication = host_runtime::runtime_dir_path(Some(&root))
        .map_err(|_| "runtime directory resolution failed")?
        .join(host_runtime::CONNECTION_FILE_NAME);
    let init = storage_init(&root)?;
    daemon::name_sqlite_temporary_directory(&root)
        .inspect_err(log_cause)
        .map_err(|_| "SQLite temporary directory is unavailable")?;

    let env = EnvSnapshot::capture_from(
        envelope
            .credentials
            .iter()
            .map(|(name, value)| (OsString::from(name), OsString::from(value))),
    )
    .map_err(|_| "credential snapshot exceeds bounds")?;
    let local_embeddings = local_embeddings_component(&generation);
    let model_execution_state =
        StateRoot::resolve(Some(&root)).map_err(|_| "model_execution state root is unavailable")?;
    let aws = envelope
        .aws_source
        .as_ref()
        .map(|selector| aws_dispatch(selector, &model_execution_state))
        .transpose()?;
    let backend: Arc<dyn LlmExecutionBackend> = Arc::new(harness_backend(
        &envelope,
        &env,
        aws.as_ref(),
        &model_execution_state,
    )?);
    let capability_source = Arc::new(daemon::context_capabilities::BackendDeclarations::new(
        &backend,
    ));
    let model_execution = if !verifies_claims(&envelope) {
        ModelExecutionComponent::new(backend, model_execution_state)
    } else {
        ModelExecutionComponent::new_with_credentials(
            backend,
            env.clone(),
            envelope.aws_source.clone(),
            model_execution_state,
        )
        .with_source_owner(aws.as_ref().map(|aws| aws.owner().clone()))
    };
    // The daemon commits its own harness selection when the host hands it the bearer key, before publication, so a launcher killed after publication cannot leave a daemon serving harnesses that no selection on disk records. The launcher's later commit rewrites the same content.
    let selection_root = closure_root(&root);
    let selection = HarnessSelection {
        opencode: ready_digest(envelope.opencode.as_ref()),
        pi: ready_digest(envelope.pi.as_ref()),
        aws_source: envelope.aws_source.clone(),
        ..HarnessSelection::default()
    };
    let selection_credentials = envelope.credentials.clone();
    let memory_reviewer_host = Arc::new(daemon::memory_reviewer::worker::MemoryReviewerHost {
        supervisor: model_execution.supervisor(),
        credentials: envelope
            .credentials
            .iter()
            .map(|(name, value)| (name.clone(), zeroize::Zeroizing::new(value.clone())))
            .collect(),
        credential_identities: OnceLock::new(),
        worker_instance: format!(
            "memory_reviewer-worker:{}",
            &envelope.payload_manifest_digest[..envelope.payload_manifest_digest.len().min(16)]
        ),
    });
    let commit_selection = selection_commit_hook(
        selection,
        selection_credentials,
        selection_root,
        Arc::clone(&memory_reviewer_host),
    );
    let handler = daemon::Handler::new_with_connection_file(Some(publication))
        .with_connection_key_hook(commit_selection)
        .with_capability_source(capability_source)
        .with_source_health(model_execution.source_health())
        .with_local_embeddings(local_embeddings.clone())
        .with_memory_reviewer_host(memory_reviewer_host);
    // The query route serves under #825 D23's limits; admission still decides whether a request reaches the projection.
    handler
        .set_query_route_limits(Some(daemon::query_route::QueryRouteLimits::production()))
        .map_err(|_| "query route limits refused")?;
    let composite = StaticComposite::new(handler, local_embeddings, model_execution)
        .map_err(|_| "composite construction failed")?;

    let config = HostConfig {
        data_dir: Some(root),
        daemon_ver: daemon::release_contract::DAEMON_VERSION.to_owned(),
        payload_manifest_digest: envelope.payload_manifest_digest.clone(),
        init,
        limits: host_runtime::HostLimits {
            // The runtime deducts every linked component's declared retention from the resident budget, so the budget grows by the composite's own declarations; an unsupported or ORT-less local_embeddings declares zero.
            max_resident_bytes: host_runtime::HostLimits::default().max_resident_bytes
                + composite
                    .resource_declarations()
                    .iter()
                    .map(|declaration| declaration.retained_resident_bytes)
                    .sum::<u64>(),
            ..host_runtime::HostLimits::default()
        },
        ..HostConfig::default()
    };

    let open_files = host_runtime::OpenFiles::raise(&config.limits);
    if open_files.falls_short() {
        log_cause(&open_files);
    }

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .map_err(|_| "tokio runtime construction failed")?;
    let shutdown = CancellationToken::new();
    run_to_end(runtime, async {
        let signal_shutdown = shutdown.clone();
        // Install both handlers before starting the host so either signal cancels it.
        let mut terminate =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .map_err(|_| "SIGTERM handler installation failed")?;
        let mut interrupt =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())
                .map_err(|_| "SIGINT handler installation failed")?;
        let signal_task = tokio::spawn(async move {
            let received = tokio::select! {
                signal = terminate.recv() => signal,
                signal = interrupt.recv() => signal,
            };
            if received.is_some() {
                signal_shutdown.cancel();
            }
        });
        let result = host_runtime::run(composite, config, shutdown.clone()).await;
        signal_task.abort();
        let _ = signal_task.await;
        let result = result.inspect_err(log_cause);
        result.map_err(|_| "host runtime exited with an error")
    })
}

/// How long the end of the serving mode waits for the runtime's threads, such as one that removes the lifecycle record behind a failed shutdown. Blocking work that outlasts this is cut at the process's exit. A graceful shutdown has joined the tasks it tracks by then; a write whose request was cancelled can be outside them.
const RUNTIME_END: Duration = Duration::from_secs(1);

/// Runs `work` on `runtime` and ends the runtime within [`RUNTIME_END`]. Dropping the runtime would wait for every thread of its blocking pool, also for one that loads a route's open from files that do not answer.
fn run_to_end<T>(runtime: tokio::runtime::Runtime, work: impl Future<Output = T>) -> T {
    let ended = runtime.block_on(work);
    runtime.shutdown_timeout(RUNTIME_END);
    ended
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(target_os = "macos"))]
    use host_runtime::local_embeddings::LocalEmbeddingsLimits;

    /// A thread that does not return, as one that waits in a call on a file system that does not answer, does not hold the end of the serving mode.
    #[test]
    fn the_end_of_the_runtime_leaves_a_parked_thread_behind() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .build()
            .unwrap();
        let (parked, entered) = std::sync::mpsc::channel();
        let (release, held) = std::sync::mpsc::channel::<()>();
        let began = std::time::Instant::now();
        let ended = run_to_end(runtime, async move {
            tokio::task::spawn_blocking(move || {
                parked.send(()).unwrap();
                let _ = held.recv_timeout(Duration::from_secs(30));
            });
            entered.recv().unwrap();
            "ended"
        });
        assert_eq!(ended, "ended");
        assert!(
            began.elapsed() < Duration::from_secs(5),
            "{:?}",
            began.elapsed()
        );
        drop(release);
    }

    /// A task that the end of the runtime drops, as the one that holds the instance behind a failed shutdown, runs its destructor to its end.
    #[test]
    fn the_end_of_the_runtime_waits_for_the_destructor_of_a_dropped_task() {
        struct Record(Arc<std::sync::atomic::AtomicBool>);
        impl Drop for Record {
            fn drop(&mut self) {
                std::thread::sleep(Duration::from_millis(100));
                self.0.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        }
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .build()
            .unwrap();
        let removed = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let record = Record(Arc::clone(&removed));
        run_to_end(runtime, async move {
            tokio::spawn(async move {
                let _record = record;
                std::future::pending::<()>().await;
            });
        });
        assert!(removed.load(std::sync::atomic::Ordering::SeqCst));
    }

    /// The committed manifest of the bundle every Linux payload ships.
    #[cfg(not(target_os = "macos"))]
    fn shipped_manifest() -> host_runtime::local_embeddings::bundle::BundleManifest {
        let path = format!(
            "{}/../../release/local-embeddings/gte-modernbert-base-f32/manifest.json",
            env!("CARGO_MANIFEST_DIR")
        );
        serde_json::from_slice(&std::fs::read(path).expect("committed bundle manifest"))
            .expect("bundle manifest parses")
    }

    /// Startup certification runs `[max_batch_items, max_tokens]` token tensors through the f32
    /// graph, and serving admits the same shape. A 512-token single-row window certifies in
    /// seconds under 1.5 GB of RSS; one 8192-token row alone exceeds the 90 s hard
    /// certification budget at one intra-op thread, and 64 such rows exceed 150 GB.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn the_shipped_lane_certifies_and_serves_one_window_within_the_startup_envelope() {
        const QUALIFIED_TOKENS_PER_CALL: u64 = 512;
        let manifest = shipped_manifest();
        let limits = LocalEmbeddingsLimits::shipped_lane();
        let rows = u64::try_from(limits.max_batch_items).expect("row count fits u64");
        assert!(
            rows * manifest.max_tokens <= QUALIFIED_TOKENS_PER_CALL,
            "the largest certified call is [{rows}, {}]",
            manifest.max_tokens
        );
        assert!(u64::from(manifest.recommended_batch.rows) <= rows);
        assert!(u64::from(manifest.recommended_batch.token_budget) <= rows * manifest.max_tokens);
    }

    /// The shipped lane lets four queries wait behind the text the slot runs, and its limits pass the
    /// lane's own serving-limit validation for the shipped bundle, so the component the daemon
    /// builds starts rather than disabling at activation. The validation counts waiters against
    /// the scratch the host reserves: six overdraw it, so the check is not vacuous.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn the_shipped_lane_validates_its_four_waiting_queries_and_refuses_six() {
        use host_runtime::local_embeddings::inference::InferenceError;
        use host_runtime::local_embeddings::{
            EmbedTokens, EmbeddingEngine, LaneInfo, LocalEmbeddingsComponent,
        };
        struct Unused;
        impl EmbeddingEngine for Unused {
            fn embed(&self, _: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError> {
                unreachable!("validation runs no inference")
            }
            fn untruncated_token_len(&self, _: &str) -> Result<EmbedTokens, InferenceError> {
                unreachable!("validation counts no tokens")
            }
        }
        let manifest = shipped_manifest();
        let validate = |limits: LocalEmbeddingsLimits| {
            let lane = LaneInfo {
                model: manifest.model.clone(),
                fingerprint: manifest.fingerprint.clone(),
                table_epoch: manifest.table_epoch,
                dims: usize::try_from(manifest.dims).expect("dims fit usize"),
                execution_provider: "cpu",
                max_tokens: u32::try_from(manifest.max_tokens).expect("max tokens fit u32"),
                max_text_bytes: limits.max_text_bytes,
                provenance: serde_json::Value::Null,
                recommended_rows: manifest.recommended_batch.rows,
                recommended_token_budget: manifest.recommended_batch.token_budget,
            };
            LocalEmbeddingsComponent::ready_with_engine(lane, std::sync::Arc::new(Unused), limits)
        };
        let limits = LocalEmbeddingsLimits::shipped_lane();
        assert_eq!(limits.max_waiting_queries, 4);
        assert!(
            validate(limits.clone()).is_ok(),
            "the shipped lane limits validate"
        );
        let six = LocalEmbeddingsLimits {
            max_waiting_queries: 6,
            ..limits
        };
        let refused = validate(six).err().expect("six waiters overdraw scratch");
        assert!(
            refused.to_string().contains("max_waiting_queries"),
            "{refused}"
        );
    }

    /// A Linux generation without ORT or without the bundle manifest is degraded, never
    /// `unsupported`, so a packaging regression surfaces in status and doctor.
    #[cfg(not(target_os = "macos"))]
    #[tokio::test]
    async fn local_embeddings_manifest_reports_any_incomplete_payload_as_degraded() {
        use host_runtime::generation::ManifestFile;
        use host_runtime::local_embeddings::LocalEmbeddingsStatus;
        use host_runtime::{CompositeComponent, SecondaryComponent};
        let file = |path: &str| ManifestFile {
            path: path.to_owned(),
            mode: 0o644,
            size: 1,
            sha256: "ab".repeat(32),
        };
        let root = Path::new("/generation");
        for files in [
            vec![file("payload/other")],
            vec![file("payload/ort/libonnxruntime.so")],
            vec![file("payload/model/gte-modernbert-base-f32/manifest.json")],
        ] {
            let component = local_embeddings_from_manifest(&files, root);
            SecondaryComponent::initialize(&component)
                .await
                .expect("disabled lane initializes");
            assert!(matches!(
                component.status(),
                LocalEmbeddingsStatus::Disabled { reason } if reason == "no bundle configured"
            ));
            let health = CompositeComponent::health(&component).await;
            assert_eq!(
                health.metrics.expect("metrics")["local_embeddings_state"],
                "degraded"
            );
        }
        let complete = local_embeddings_from_manifest(
            &[
                file("payload/ort/libonnxruntime.so"),
                file("payload/model/gte-modernbert-base-f32/manifest.json"),
            ],
            root,
        );
        SecondaryComponent::initialize(&complete)
            .await
            .expect("configured lane initializes");
        assert!(matches!(complete.status(), LocalEmbeddingsStatus::Idle));
        let health = CompositeComponent::health(&complete).await;
        assert_eq!(health.status, host_runtime::HealthStatus::Ok);
        assert_eq!(
            health.metrics.expect("metrics")["local_embeddings_state"],
            "idle"
        );
    }

    #[test]
    fn the_daemon_commits_its_selection_when_the_host_installs_the_key() {
        use host_runtime::CompositeComponent;
        let root = tempfile::tempdir().expect("data root");
        let closure_root = closure_root(root.path());
        std::fs::create_dir_all(&closure_root).expect("closure root");
        std::fs::set_permissions(&closure_root, std::fs::Permissions::from_mode(0o700))
            .expect("closure root mode");
        let digest = "ab".repeat(32);
        let credentials =
            BTreeMap::from([("OPENAI_API_KEY".to_owned(), "owner-secret".to_owned())]);
        let selection = HarnessSelection {
            opencode: Some(digest.clone()),
            pi: None,
            credential_identities: BTreeMap::new(),
            aws_source: None,
        };
        let hook_root = closure_root.clone();
        let hook_credentials = credentials.clone();
        let handler = daemon::Handler::new_with_connection_file(None).with_connection_key_hook(
            Box::new(move |key| {
                let mut selection = selection;
                selection.credential_identities = credential_identities(&hook_credentials, &key);
                write_selection(&hook_root, &selection)
            }),
        );
        assert!(matches!(
            read_selection_file(&closure_root),
            Ok(SelectionFile::Absent)
        ));

        let key = [7u8; 32];
        handler.install_connection_key(key);
        let committed = match read_selection_file(&closure_root) {
            Ok(SelectionFile::Valid(selection)) => selection,
            other => panic!("the hook must commit a valid selection: {other:?}"),
        };
        assert_eq!(committed.opencode.as_deref(), Some(digest.as_str()));
        assert_eq!(
            committed.credential_identities,
            credential_identities(&credentials, &key)
        );
        // The hook runs once; a second install cannot rewrite the selection.
        std::fs::remove_file(closure_root.join(ACTIVE_HARNESS_SELECTION)).expect("remove");
        handler.install_connection_key([8u8; 32]);
        assert!(matches!(
            read_selection_file(&closure_root),
            Ok(SelectionFile::Absent)
        ));
    }

    #[test]
    fn credential_mac_matches_hmac_sha256() {
        let digest = hmac_sha256(b"key", &[b"The quick brown fox jumps over the lazy dog"]);
        let encoded: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(
            encoded,
            "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
        );
    }

    #[test]
    fn harness_selection_merges_without_losing_prior_credentials() {
        let key = [7; 32];
        let previous_credentials =
            BTreeMap::from([("ANTHROPIC_API_KEY".to_owned(), "shared-secret".to_owned())]);
        let previous = HarnessSelection {
            opencode: Some("a".repeat(64)),
            pi: None,
            credential_identities: credential_identities(&previous_credentials, &key),
            aws_source: None,
        };
        let credentials = BTreeMap::from([
            ("ANTHROPIC_API_KEY".to_owned(), "shared-secret".to_owned()),
            ("OPENAI_API_KEY".to_owned(), "second-secret".to_owned()),
        ]);
        let (merged, changed) = merge_selection(
            &previous,
            None,
            Some("b".repeat(64)),
            credential_identities(&credentials, &key),
            None,
            false,
        )
        .expect("qualified second owner merges");
        assert!(changed);
        assert_eq!(merged.opencode, previous.opencode);
        assert_eq!(merged.pi, Some("b".repeat(64)));
        assert!(
            merged
                .credential_identities
                .contains_key("ANTHROPIC_API_KEY")
        );
        assert!(merged.credential_identities.contains_key("OPENAI_API_KEY"));
    }

    #[test]
    fn harness_selection_requires_exact_prior_credentials() {
        let key = [9; 32];
        let previous_credentials =
            BTreeMap::from([("ANTHROPIC_API_KEY".to_owned(), "first-secret".to_owned())]);
        let previous = HarnessSelection {
            opencode: Some("a".repeat(64)),
            pi: None,
            credential_identities: credential_identities(&previous_credentials, &key),
            aws_source: None,
        };
        assert!(
            merge_selection(
                &previous,
                None,
                Some("b".repeat(64)),
                credential_identities(
                    &BTreeMap::from([("OPENAI_API_KEY".to_owned(), "other-secret".to_owned())]),
                    &key,
                ),
                None,
                false,
            )
            .is_err()
        );
        assert!(
            merge_selection(
                &previous,
                None,
                None,
                credential_identities(
                    &BTreeMap::from([(
                        "ANTHROPIC_API_KEY".to_owned(),
                        "different-secret".to_owned()
                    )]),
                    &key,
                ),
                None,
                true,
            )
            .is_err()
        );
    }

    #[test]
    fn harness_restart_refuses_a_new_descriptor_even_with_exact_credentials() {
        let key = [10; 32];
        let credentials =
            BTreeMap::from([("ANTHROPIC_API_KEY".to_owned(), "shared-secret".to_owned())]);
        let previous = HarnessSelection {
            opencode: Some("a".repeat(64)),
            pi: None,
            credential_identities: credential_identities(&credentials, &key),
            aws_source: None,
        };
        assert!(
            merge_selection(
                &previous,
                None,
                Some("b".repeat(64)),
                credential_identities(&credentials, &key),
                None,
                true,
            )
            .is_err()
        );
    }

    /// AWS credentials do not identify a running daemon because they can rotate.
    #[test]
    fn rotating_static_credentials_do_not_enter_the_active_selection_identity() {
        let key = [13; 32];
        let owned = |name: &str, value: &str| (name.to_owned(), value.to_owned());
        let previous_credentials = BTreeMap::from([
            owned("ANTHROPIC_API_KEY", "shared-secret"),
            owned("AWS_ACCESS_KEY_ID", "ASIA-first"),
            owned("AWS_SECRET_ACCESS_KEY", "first-secret"),
            owned("AWS_SESSION_TOKEN", "first-token"),
            owned("AWS_REGION", "us-west-2"),
        ]);
        let identities = credential_identities(&previous_credentials, &key);
        assert_eq!(
            identities.keys().collect::<Vec<_>>(),
            ["ANTHROPIC_API_KEY"],
            "only direct API keys form the daemon's identity"
        );
        let previous = HarnessSelection {
            opencode: Some("a".repeat(64)),
            pi: None,
            credential_identities: identities,
            aws_source: None,
        };
        let rotated = BTreeMap::from([
            owned("ANTHROPIC_API_KEY", "shared-secret"),
            owned("AWS_ACCESS_KEY_ID", "ASIA-second"),
            owned("AWS_SECRET_ACCESS_KEY", "second-secret"),
            owned("AWS_SESSION_TOKEN", "second-token"),
            owned("AWS_REGION", "eu-west-1"),
        ]);
        let (merged, changed) = merge_selection(
            &previous,
            None,
            None,
            credential_identities(&rotated, &key),
            None,
            false,
        )
        .expect("rotated AWS credentials merge with the running daemon");
        assert!(
            !changed,
            "rotated AWS credentials are not a selection change"
        );
        assert_eq!(merged.credential_identities, previous.credential_identities);
        let without_aws = BTreeMap::from([owned("ANTHROPIC_API_KEY", "shared-secret")]);
        let (_, changed) = merge_selection(
            &previous,
            None,
            None,
            credential_identities(&without_aws, &key),
            None,
            false,
        )
        .expect("dropping AWS credentials merges with the running daemon");
        assert!(!changed);
        let rotated_api_key = BTreeMap::from([owned("ANTHROPIC_API_KEY", "other-secret")]);
        assert!(
            merge_selection(
                &previous,
                None,
                None,
                credential_identities(&rotated_api_key, &key),
                None,
                false,
            )
            .is_err(),
            "a changed direct API key is still refused"
        );
    }

    /// The committed selection retains direct API-key identities for rollback compatibility with older binaries that compare the full map on restart; the Bedrock identity goes to the MemoryReviewer host and an owner-only sibling file.
    #[test]
    fn a_bedrock_start_commits_a_selection_an_older_binary_restarts_over() {
        let root = tempfile::tempdir().expect("selection root");
        std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700))
            .expect("selection root mode");
        let owned = |name: &str, value: &str| (name.to_owned(), value.to_owned());
        let credentials = BTreeMap::from([
            owned("ANTHROPIC_API_KEY", "shared-secret"),
            owned("AWS_ACCESS_KEY_ID", "AKID"),
            owned("AWS_SECRET_ACCESS_KEY", "secret"),
            owned("AWS_REGION", "us-east-1"),
        ]);
        let host_for = |credentials: &BTreeMap<String, String>| {
            Arc::new(daemon::memory_reviewer::worker::MemoryReviewerHost {
                supervisor: Arc::new(host_runtime::model_execution::supervisor::Supervisor::new(
                    Arc::new(UnavailableBackend { subreason: "test" }),
                )),
                credentials: credentials
                    .iter()
                    .map(|(name, value)| (name.clone(), zeroize::Zeroizing::new(value.clone())))
                    .collect(),
                credential_identities: OnceLock::new(),
                worker_instance: "memory_reviewer-worker:test".to_owned(),
            })
        };
        let commit = |credentials: &BTreeMap<String, String>| {
            let host = host_for(credentials);
            selection_commit_hook(
                HarnessSelection {
                    opencode: None,
                    pi: None,
                    credential_identities: BTreeMap::new(),
                    aws_source: None,
                },
                credentials.clone(),
                root.path().to_path_buf(),
                Arc::clone(&host),
            )([19; 32])
            .expect("commit");
            host
        };
        let host = commit(&credentials);

        let committed = match read_selection_file(root.path()) {
            Ok(SelectionFile::Valid(selection)) => selection,
            other => panic!("the hook must commit a valid selection: {other:?}"),
        };
        let direct_only: BTreeMap<String, String> = committed
            .credential_identities
            .iter()
            .filter(|(name, _)| {
                credential_variable_mechanism(name) == Some(CredentialMechanism::DirectApiKey)
            })
            .map(|(name, identity)| (name.clone(), identity.clone()))
            .collect();
        assert_eq!(committed.credential_identities, direct_only);
        assert_eq!(
            committed.credential_identities.keys().collect::<Vec<_>>(),
            ["ANTHROPIC_API_KEY"]
        );

        let bedrock = bedrock_credential_identity(&[19; 32], "us-east-1", "AKID");
        let identities = host
            .credential_identities
            .get()
            .expect("the hook hands the identities to the MemoryReviewer host");
        assert_eq!(identities[BEDROCK_CREDENTIAL_NAME], bedrock);
        assert_eq!(
            identities["ANTHROPIC_API_KEY"],
            committed.credential_identities["ANTHROPIC_API_KEY"]
        );

        let sibling = root
            .path()
            .join("memory-reviewer-credential-identities.json");
        let metadata = std::fs::metadata(&sibling).expect("the Bedrock identity file");
        assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
        let recorded: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&sibling).expect("read")).expect("json");
        assert_eq!(
            recorded,
            serde_json::json!({
                "schema": 1,
                "credential_identities": { BEDROCK_CREDENTIAL_NAME: bedrock },
            })
        );

        let mut invalid_region = credentials.clone();
        invalid_region.insert("AWS_REGION".to_owned(), "US_EAST_1".to_owned());
        let host = commit(&invalid_region);
        assert!(
            !host
                .credential_identities
                .get()
                .expect("identities")
                .contains_key(BEDROCK_CREDENTIAL_NAME)
        );
        assert!(
            !sibling.exists(),
            "a start with no Bedrock identity removes the file"
        );
    }

    #[test]
    fn harness_selection_persists_only_digests_and_keyed_credential_identities() {
        let root = tempfile::tempdir().expect("selection root");
        std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700))
            .expect("selection root mode");
        let store = HarnessClosureStore::open(root.path()).expect("closure store");
        let credentials = BTreeMap::from([(
            "ANTHROPIC_API_KEY".to_owned(),
            "credential-value".to_owned(),
        )]);
        let selection = HarnessSelection {
            opencode: None,
            pi: None,
            credential_identities: credential_identities(&credentials, &[11; 32]),
            aws_source: None,
        };
        write_selection(root.path(), &selection).expect("write selection");
        let loaded = match read_selection(root.path(), &mut ClosureValidator::new(Some(&store)))
            .expect("read selection")
        {
            SelectionState::Active(loaded) => loaded,
            _ => panic!("a committed selection must read back as active"),
        };
        assert_eq!(loaded, selection);
        let bytes =
            std::fs::read(root.path().join(ACTIVE_HARNESS_SELECTION)).expect("selection bytes");
        assert!(!String::from_utf8_lossy(&bytes).contains("credential-value"));
        assert!(!String::from_utf8_lossy(&bytes).contains("first-secret"));
        let mode = std::fs::metadata(root.path().join(ACTIVE_HARNESS_SELECTION))
            .expect("selection metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
    }

    /// The commit hook gives `MemoryReviewerHost` the same keyed credential identities written to the selection.
    #[test]
    fn the_memory_reviewer_host_receives_the_credential_identities_the_selection_commits() {
        let root = tempfile::tempdir().expect("selection root");
        std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700))
            .expect("selection root mode");
        let store = HarnessClosureStore::open(root.path()).expect("closure store");
        let credentials = BTreeMap::from([(
            "ANTHROPIC_API_KEY".to_owned(),
            "credential-value".to_owned(),
        )]);
        let memory_reviewer_host = Arc::new(daemon::memory_reviewer::worker::MemoryReviewerHost {
            supervisor: Arc::new(host_runtime::model_execution::supervisor::Supervisor::new(
                Arc::new(UnavailableBackend { subreason: "test" }),
            )),
            credentials: credentials
                .iter()
                .map(|(name, value)| (name.clone(), zeroize::Zeroizing::new(value.clone())))
                .collect(),
            credential_identities: OnceLock::new(),
            worker_instance: "memory_reviewer-worker:test".to_owned(),
        });
        assert!(memory_reviewer_host.credential_identities.get().is_none());
        let hook = selection_commit_hook(
            HarnessSelection {
                opencode: None,
                pi: None,
                credential_identities: BTreeMap::new(),
                aws_source: None,
            },
            credentials.clone(),
            root.path().to_path_buf(),
            Arc::clone(&memory_reviewer_host),
        );
        hook([11; 32]).expect("commit");

        let loaded = match read_selection(root.path(), &mut ClosureValidator::new(Some(&store)))
            .expect("read selection")
        {
            SelectionState::Active(loaded) => loaded,
            _ => panic!("a committed selection must read back as active"),
        };
        let identities = memory_reviewer_host
            .credential_identities
            .get()
            .expect("the hook hands the identities to the MemoryReviewer host");
        assert_eq!(identities, &loaded.credential_identities);
        assert_eq!(identities, &credential_identities(&credentials, &[11; 32]));
        let identity = &identities["ANTHROPIC_API_KEY"];
        let unkeyed = format!(
            "{:x}",
            <Sha256 as sha2::Digest>::digest(b"credential-value")
        );
        assert_ne!(identity, &unkeyed);
        assert_ne!(
            identities,
            &credential_identities(&credentials, &[12; 32]),
            "the identity depends on the incarnation key"
        );
    }

    fn plant_stale_selection(closure_root: &Path) {
        std::fs::create_dir_all(closure_root).expect("closure root");
        std::fs::set_permissions(closure_root, std::fs::Permissions::from_mode(0o700))
            .expect("closure root mode");
        write_selection(
            closure_root,
            &HarnessSelection {
                opencode: Some("f".repeat(64)),
                pi: None,
                credential_identities: BTreeMap::new(),
                aws_source: None,
            },
        )
        .expect("write stale selection");
    }

    #[test]
    fn a_selection_outside_the_one_shape_is_invalid_and_cleared() {
        let root = tempfile::tempdir().expect("selection root");
        let data_dir = root.path().to_path_buf();
        let closure_root = closure_root(&data_dir);
        std::fs::create_dir_all(&closure_root).expect("closure root");
        std::fs::set_permissions(&closure_root, std::fs::Permissions::from_mode(0o700))
            .expect("closure root mode");
        let path = closure_root.join(ACTIVE_HARNESS_SELECTION);
        let plant = |bytes: &[u8]| {
            std::fs::write(&path, bytes).expect("selection fixture");
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
                .expect("selection mode");
        };

        plant(b"{}");
        assert!(matches!(
            read_selection_file(&closure_root),
            Ok(SelectionFile::Valid(selection)) if selection == HarnessSelection::default()
        ));
        let with_digest = format!(
            "{{\"opencode\":\"{}\",\"credential_identities\":{{\"OPENAI_API_KEY\":\"{}\"}}}}",
            "a".repeat(64),
            "b".repeat(64)
        );
        for invalid in [
            format!("{{\"schema\":1,{}", &with_digest[1..]),
            "{\"schema\":2}".to_owned(),
            "{\"schema\":3,\"future\":true}".to_owned(),
            "{\"opencode\":\"abc\",\"unknown\":1}".to_owned(),
            "[]".to_owned(),
            "not json".to_owned(),
        ] {
            plant(invalid.as_bytes());
            assert!(
                matches!(
                    read_selection_file(&closure_root),
                    Ok(SelectionFile::Invalid)
                ),
                "{invalid:?} must read as invalid"
            );
            clear_selection_at(&closure_root).expect("stop clears an invalid selection");
            assert!(!path.exists(), "{invalid:?} must be cleared");
        }

        plant(format!("{{\"schema\":1,{}", &with_digest[1..]).as_bytes());
        write_selection(&closure_root, &HarnessSelection::default()).expect("fresh commit");
        assert!(matches!(
            read_selection_file(&closure_root),
            Ok(SelectionFile::Valid(selection)) if selection == HarnessSelection::default()
        ));
        let names: Vec<_> = std::fs::read_dir(&closure_root)
            .expect("list closure root")
            .map(|entry| entry.expect("entry").file_name())
            .collect();
        assert_eq!(
            names,
            [std::ffi::OsString::from(ACTIVE_HARNESS_SELECTION)],
            "a commit replaces the selection and keeps no other copy"
        );

        // A directory cannot be replaced by the selector's `rename` commit, so it is an error rather than replaceable state.
        std::fs::remove_file(&path).expect("remove fixture");
        std::fs::create_dir(&path).expect("directory fixture");
        assert_eq!(
            read_selection_file(&closure_root).err(),
            Some("active harness selection is a directory")
        );
        let envelope = LauncherEnvelope {
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: None,
        };
        assert_eq!(
            envelope.prepare(data_dir, SelectionMode::Fresh).err(),
            Some("active harness selection is a directory"),
            "a fresh prepare must refuse before any spawn"
        );
    }

    #[test]
    fn a_selection_citing_an_unqualified_closure_reads_as_stale_not_invalid() {
        let root = tempfile::tempdir().expect("selection root");
        let closure_root = root.path().join("closures");
        plant_stale_selection(&closure_root);
        let store = HarnessClosureStore::open(&closure_root).expect("closure store");
        assert!(matches!(
            read_selection(&closure_root, &mut ClosureValidator::new(Some(&store)))
                .expect("stale selection reads"),
            SelectionState::Stale
        ));
    }

    fn profile(name: &str, config_file: &str) -> AwsProfileSource {
        serde_json::from_value(serde_json::json!({
            "kind": "profile", "profile": name, "region": "us-east-1",
            "config_file": config_file, "credentials_file": "/home/u/.aws/credentials",
            "sso_cache_root": "/home/u/.aws/sso/cache",
        }))
        .expect("selector")
    }

    #[test]
    fn both_native_hops_refuse_conflicts_null_and_prior_schemas() {
        let source = profile("corp", "/home/u/.aws/config");
        let conflicting = BTreeMap::from([("AWS_ACCESS_KEY_ID".to_owned(), "AKIA".to_owned())]);
        let launcher = |schema, credentials: BTreeMap<String, String>| LauncherEnvelope {
            schema,
            opencode: None,
            pi: None,
            credentials,
            aws_source: Some(source.clone()),
        };
        assert_eq!(
            launcher(LAUNCHER_ENVELOPE_SCHEMA, conflicting.clone())
                .validate()
                .err(),
            Some("launcher envelope source conflicts with its credentials")
        );
        assert!(
            launcher(LAUNCHER_ENVELOPE_SCHEMA, BTreeMap::new())
                .validate()
                .is_ok()
        );
        assert_eq!(
            launcher(1, BTreeMap::new()).validate().err(),
            Some("unsupported launcher envelope schema")
        );
        let startup = |schema, credentials, aws_source| StartupEnvelope {
            schema,
            data_dir: PathBuf::from("/data"),
            payload_manifest_digest: "cd".repeat(32),
            opencode: None,
            pi: None,
            credentials,
            aws_source,
        };
        assert_eq!(
            startup(STARTUP_ENVELOPE_SCHEMA, conflicting, Some(source.clone()))
                .validate()
                .err(),
            Some("startup envelope source conflicts with its credentials")
        );
        assert_eq!(
            startup(2, BTreeMap::new(), None).validate().err(),
            Some("unsupported startup envelope schema")
        );
        assert!(verifies_claims(&startup(
            STARTUP_ENVELOPE_SCHEMA,
            BTreeMap::new(),
            Some(source)
        )));
        assert!(!verifies_claims(&startup(
            STARTUP_ENVELOPE_SCHEMA,
            BTreeMap::new(),
            None
        )));
        assert!(
            serde_json::from_str::<LauncherEnvelope>(r#"{"schema":2,"aws_source":null}"#).is_err()
        );
        assert!(
            serde_json::from_str::<HarnessSelection>(r#"{"schema":2,"aws_source":null}"#).is_err()
        );
        let startup_null = serde_json::json!({
            "schema": STARTUP_ENVELOPE_SCHEMA, "data_dir": "/data",
            "payload_manifest_digest": "cd".repeat(32), "aws_source": null,
        });
        assert!(serde_json::from_value::<StartupEnvelope>(startup_null).is_err());
    }

    #[test]
    fn a_running_selection_refuses_a_different_source() {
        let a = profile("a", "/home/u/.aws/config");
        let b = profile("b", "/home/u/.aws/config");
        let profile_host = HarnessSelection {
            aws_source: Some(a.clone()),
            ..HarnessSelection::default()
        };
        let merge = |previous: &HarnessSelection, identities, source, restart| {
            merge_selection(previous, None, None, identities, source, restart)
        };
        let (kept, changed) = merge(&profile_host, BTreeMap::new(), Some(a.clone()), false)
            .expect("the same selector joins");
        assert!(!changed);
        assert_eq!(kept.aws_source, Some(a.clone()));
        for (identities, source) in [
            (BTreeMap::new(), Some(b.clone())),
            (
                BTreeMap::from([("OPENAI_API_KEY".to_owned(), "f".repeat(64))]),
                None,
            ),
        ] {
            assert_eq!(
                merge(&profile_host, identities, source, false).err(),
                Some("new owner cannot preserve the active credential source")
            );
        }
        assert_eq!(
            merge(&profile_host, BTreeMap::new(), Some(b), true).err(),
            Some("restart cannot change the active harness selection")
        );
        let (_, changed) = merge(
            &HarnessSelection::default(),
            BTreeMap::new(),
            Some(a),
            false,
        )
        .expect("an environment selection reports the new source as a change");
        assert!(changed);
    }

    #[test]
    fn an_inadmissible_profile_refuses_prepare_before_any_selection() {
        let root = tempfile::tempdir().expect("data root");
        let missing = root.path().join("missing").join("config");
        let envelope = LauncherEnvelope {
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: Some(profile("corp", missing.to_str().expect("utf-8"))),
        };
        assert_eq!(
            envelope
                .prepare(root.path().to_path_buf(), SelectionMode::Fresh)
                .err(),
            Some("aws profile source is not admissible")
        );
        assert!(
            !closure_root(root.path())
                .join(ACTIVE_HARNESS_SELECTION)
                .exists()
        );
    }

    #[test]
    fn an_invalid_selection_refuses_a_join_before_profile_admission() {
        let root = tempfile::tempdir().expect("data root");
        let data_dir = root.path().to_path_buf();
        let closure_root = closure_root(&data_dir);
        std::fs::create_dir_all(&closure_root).expect("closure root");
        std::fs::set_permissions(&closure_root, std::fs::Permissions::from_mode(0o700))
            .expect("closure root mode");
        let path = closure_root.join(ACTIVE_HARNESS_SELECTION);
        let invalid = b"{\"schema\":3,\"future\":\"carried\"}";
        std::fs::write(&path, invalid).expect("invalid selection");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
            .expect("invalid selection mode");
        let missing = root.path().join("missing").join("config");
        let envelope = || LauncherEnvelope {
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: Some(profile("corp", missing.to_str().expect("utf-8"))),
        };
        assert_eq!(
            envelope()
                .prepare(data_dir.clone(), SelectionMode::Fresh)
                .err(),
            Some("aws profile source is not admissible"),
            "a fresh start replaces an invalid selection, so admission decides"
        );
        assert_eq!(
            envelope()
                .prepare(
                    data_dir,
                    SelectionMode::Running {
                        credential_identity_key: &[3; 32],
                        require_previous_credentials: true,
                    },
                )
                .err(),
            Some("active harness selection is invalid")
        );
    }

    #[test]
    fn a_running_join_keeps_its_selector_while_a_restart_readmits_it() {
        let root = tempfile::tempdir().expect("data root");
        let data_dir = root.path().to_path_buf();
        let closure_root = closure_root(&data_dir);
        std::fs::create_dir_all(&closure_root).expect("closure root");
        std::fs::set_permissions(&closure_root, std::fs::Permissions::from_mode(0o700))
            .expect("closure root mode");
        // The persisted selection models a running host whose admitted source config has been removed.
        let missing = root.path().join("missing").join("config");
        let source = profile("corp", missing.to_str().expect("utf-8"));
        let running = HarnessSelection {
            aws_source: Some(source.clone()),
            ..HarnessSelection::default()
        };
        write_selection(&closure_root, &running).expect("running selection");
        let envelope = || LauncherEnvelope {
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: Some(source.clone()),
        };
        let mode = |require_previous_credentials| SelectionMode::Running {
            credential_identity_key: &[3; 32],
            require_previous_credentials,
        };
        let joined = envelope()
            .prepare(data_dir.clone(), mode(false))
            .expect("an unchanged selector joins the running host");
        assert!(!joined.changed);
        assert_eq!(
            envelope().prepare(data_dir, mode(true)).err(),
            Some("aws profile source is not admissible")
        );
    }

    /// A join withholds each candidate for a harness the committed selection lacks, before any copy, and keeps that
    /// selection; it still refuses a changed credential set. A restart, and a join that finds no committed
    /// selection, refuse the same candidates when they cannot be copied.
    #[test]
    fn a_join_withholds_candidates_for_harnesses_the_committed_selection_lacks() {
        let root = tempfile::tempdir().expect("data root");
        let data_dir = root.path().to_path_buf();
        let closure_root = closure_root(&data_dir);
        std::fs::create_dir_all(&closure_root).expect("closure root");
        std::fs::set_permissions(&closure_root, std::fs::Permissions::from_mode(0o700))
            .expect("closure root mode");
        let key = [21; 32];
        let credentials =
            BTreeMap::from([("OPENAI_API_KEY".to_owned(), "owner-secret".to_owned())]);
        let running = HarnessSelection {
            credential_identities: credential_identities(&credentials, &key),
            ..HarnessSelection::default()
        };
        write_selection(&closure_root, &running).expect("running selection");
        // The qualified digests over sources that hold none of the pinned bytes, as a fitting Pi package run by
        // another Node binary presents them.
        let sources = root.path().join("sources");
        std::fs::create_dir_all(&sources).expect("sources");
        let candidate = |harness: &str| {
            let (_, digest, bytes) = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES
                .iter()
                .find(|(name, _, _)| *name == harness)
                .expect("qualified closure");
            let manifest: ClosureManifest = serde_json::from_str(bytes).expect("manifest");
            HarnessCandidate {
                manifest_sha256: (*digest).to_owned(),
                source_roots: manifest
                    .source_roots
                    .iter()
                    .map(|name| (name.clone(), sources.clone()))
                    .collect(),
            }
        };
        let envelope = |credentials: &BTreeMap<String, String>| LauncherEnvelope {
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: Some(candidate("opencode")),
            pi: Some(candidate("pi")),
            credentials: credentials.clone(),
            aws_source: None,
        };
        let mode = |require_previous_credentials| SelectionMode::Running {
            credential_identity_key: &key,
            require_previous_credentials,
        };
        let closure_trees = || -> Vec<String> {
            std::fs::read_dir(&closure_root)
                .expect("closure root")
                .map(|entry| {
                    entry
                        .expect("closure root entry")
                        .file_name()
                        .into_string()
                        .expect("UTF-8 name")
                })
                .filter(|name| host_runtime::is_canonical_payload_digest(name))
                .collect()
        };

        let joined = envelope(&credentials)
            .prepare(data_dir.clone(), mode(false))
            .expect("a join withholds both harnesses");
        assert!(!joined.changed);
        assert_eq!(joined.selection, running);
        assert!(joined.opencode.is_none() && joined.pi.is_none());
        assert!(
            closure_trees().is_empty(),
            "a withheld candidate is copied nowhere"
        );
        let other = BTreeMap::from([("OPENAI_API_KEY".to_owned(), "other-secret".to_owned())]);
        assert!(
            envelope(&other)
                .prepare(data_dir.clone(), mode(false))
                .is_err(),
            "a join still refuses a changed credential set"
        );
        assert_eq!(
            envelope(&credentials)
                .prepare(data_dir.clone(), mode(true))
                .err(),
            Some("new owner supplied an unavailable harness descriptor"),
            "a restart still refuses an added descriptor it cannot copy"
        );
        std::fs::remove_file(closure_root.join(ACTIVE_HARNESS_SELECTION))
            .expect("remove selection");
        assert_eq!(
            envelope(&credentials).prepare(data_dir, mode(false)).err(),
            Some("new owner supplied an unavailable harness descriptor"),
            "a join that finds no committed selection does not read it as one that lacks the harness"
        );
    }

    #[test]
    fn fresh_prepare_ignores_a_stale_selection_and_running_prepare_refuses_it() {
        let root = tempfile::tempdir().expect("data root");
        let data_dir = root.path().to_path_buf();
        let closure_root = closure_root(&data_dir);
        plant_stale_selection(&closure_root);

        let envelope = || LauncherEnvelope {
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: None,
        };
        let prepared = envelope()
            .prepare(data_dir.clone(), SelectionMode::Fresh)
            .expect("fresh start ignores a stale selection");
        assert!(!prepared.changed);
        match envelope().prepare(
            data_dir,
            SelectionMode::Running {
                credential_identity_key: &[12; 32],
                require_previous_credentials: true,
            },
        ) {
            Err(reason) => assert_eq!(reason, "active harness selection is stale"),
            Ok(_) => panic!("running merge must refuse a stale selection"),
        }
    }

    #[test]
    fn prepare_refuses_an_insecure_closure_root_instead_of_reading_its_selection() {
        let root = tempfile::tempdir().expect("data root");
        let data_dir = root.path().to_path_buf();
        let closure_root = closure_root(&data_dir);
        plant_stale_selection(&closure_root);
        std::fs::set_permissions(&closure_root, std::fs::Permissions::from_mode(0o777))
            .expect("closure root mode");
        assert!(
            HarnessClosureStore::open(&closure_root).is_err(),
            "an other-writable closure root fails the store's ownership check"
        );

        let envelope = || LauncherEnvelope {
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: None,
        };
        for mode in [
            SelectionMode::Fresh,
            SelectionMode::Running {
                credential_identity_key: &[12; 32],
                require_previous_credentials: false,
            },
        ] {
            match envelope().prepare(data_dir.clone(), mode) {
                Err(reason) => assert_eq!(reason, "harness closure root is insecure"),
                Ok(_) => panic!("prepare must not consult a selection under an insecure root"),
            }
        }
    }

    /// Builds a one-node executable closure candidate whose source tree lives under `source`.
    fn executable_closure_candidate(source: &Path) -> ClosureCandidate {
        use sha2::Digest as _;
        let bytes = b"#closure-tool-bytes";
        std::fs::create_dir_all(source.join("bin")).expect("source bin dir");
        std::fs::write(source.join("bin/tool"), bytes).expect("source tool");
        std::fs::set_permissions(
            source.join("bin/tool"),
            std::fs::Permissions::from_mode(0o700),
        )
        .expect("source tool mode");
        let sha256: String = Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        ClosureCandidate {
            manifest: ClosureManifest {
                schema: "eidnara.host-harness-closure/v1".to_owned(),
                harness: "opencode".to_owned(),
                package: "fixture".to_owned(),
                version: "1.0.0".to_owned(),
                argument_variant: "run".to_owned(),
                source_roots: vec!["install".to_owned()],
                executable: Some("bin/tool".to_owned()),
                interpreter: None,
                entrypoint: None,
                extensions: Vec::new(),
                nodes: vec![host_runtime::harness_closure::ClosureNode {
                    path: "bin/tool".to_owned(),
                    source_root: "install".to_owned(),
                    source_path: "bin/tool".to_owned(),
                    kind: host_runtime::harness_closure::NodeKind::Executable,
                    mode: 0o700,
                    size_bytes: bytes.len() as u64,
                    sha256,
                    dependencies: Vec::new(),
                }],
            },
            source_roots: BTreeMap::from([("install".to_owned(), source.to_path_buf())]),
        }
    }

    /// A join against a selection that holds one harness keeps the candidate for that harness and withholds the
    /// other's, in both directions. The prune, protecting what `prepare` protects, keeps the retained copy of the
    /// withheld digest and removes an unrelated tree.
    #[test]
    fn join_candidates_withhold_the_unselected_harness_and_protect_its_digest() {
        let root = tempfile::tempdir().expect("closure root");
        let closure_root = root.path().join("closures");
        std::fs::create_dir_all(&closure_root).expect("closure root");
        std::fs::set_permissions(&closure_root, std::fs::Permissions::from_mode(0o700))
            .expect("closure root mode");
        let store = HarnessClosureStore::open(&closure_root).expect("closure store");
        let retain = |name: &str, harness: &str| {
            let mut candidate = executable_closure_candidate(&root.path().join(name));
            candidate.manifest.harness = harness.to_owned();
            candidate.manifest.package = name.to_owned();
            store
                .materialize(&candidate, &BTreeSet::new())
                .expect("closure materializes")
                .digest()
                .to_owned()
        };
        let offer = |digest: &str| HarnessCandidate {
            manifest_sha256: digest.to_owned(),
            source_roots: BTreeMap::from([("runtime".to_owned(), PathBuf::from("/opt/harness"))]),
        };
        let digest = |candidate: Option<HarnessCandidate>| candidate.map(|c| c.manifest_sha256);
        for (selected, withheld) in [("opencode", "pi"), ("pi", "opencode")] {
            let kept = retain(&format!("{selected}-selected"), selected);
            let retained = retain(&format!("{withheld}-retained"), withheld);
            let unrelated = retain(&format!("{selected}-unrelated"), selected);
            let previous = HarnessSelection {
                opencode: (selected == "opencode").then(|| kept.clone()),
                pi: (selected == "pi").then(|| kept.clone()),
                ..HarnessSelection::default()
            };
            let (opencode_offer, pi_offer) = if selected == "opencode" {
                (&kept, &retained)
            } else {
                (&retained, &kept)
            };
            let (opencode, pi, mut protected) = join_candidates(
                Some(offer(opencode_offer)),
                Some(offer(pi_offer)),
                &previous,
                true,
                true,
            );
            let (expect_opencode, expect_pi) = if selected == "opencode" {
                (Some(kept.clone()), None)
            } else {
                (None, Some(kept.clone()))
            };
            assert_eq!(digest(opencode), expect_opencode, "{selected} selected");
            assert_eq!(digest(pi), expect_pi, "{selected} selected");
            protected.extend(previous.opencode.iter().chain(previous.pi.iter()).cloned());
            store.prune(&protected).expect("prune");
            assert!(store.validate(&kept).is_ok(), "the selected tree stays");
            assert!(
                store.validate(&retained).is_ok(),
                "the retained copy of the withheld {withheld} digest outlives the prune"
            );
            assert!(
                store.validate(&unrelated).is_err(),
                "the prune removes a tree nothing protects"
            );
            let (opencode, pi, _) = join_candidates(
                Some(offer(opencode_offer)),
                Some(offer(pi_offer)),
                &previous,
                true,
                false,
            );
            assert!(
                opencode.is_some() && pi.is_some(),
                "a restart withholds nothing that has files"
            );

            // A session of another qualified release of the selected harness joins the daemon as it is.
            let other = Some(offer(&unrelated));
            let (opencode, pi) = if selected == "opencode" {
                (other, None)
            } else {
                (None, other)
            };
            let (opencode, pi, protected) = join_candidates(opencode, pi, &previous, true, true);
            assert!(
                opencode.is_none() && pi.is_none(),
                "a join withholds another digest of {selected}"
            );
            assert!(
                protected.contains(&unrelated),
                "a retained copy of that digest outlives the prune"
            );
        }
    }

    /// A session whose install does not hold the pinned files names a digest alone. It counts where no daemon runs. A
    /// join and a restart go on with what the selection has, whether that is the same copy, another one or none.
    #[test]
    fn a_digest_without_files_is_withheld_from_every_daemon_that_runs() {
        let digest = "a".repeat(64);
        let alone = || HarnessCandidate {
            manifest_sha256: digest.clone(),
            source_roots: BTreeMap::new(),
        };
        for held in [None, Some(digest.clone()), Some("b".repeat(64))] {
            let previous = HarnessSelection {
                opencode: held.clone(),
                pi: held.clone(),
                ..HarnessSelection::default()
            };
            for (running, joining) in [(true, true), (true, false), (false, false)] {
                let (opencode, pi, named) =
                    join_candidates(Some(alone()), Some(alone()), &previous, running, joining);
                let case = format!("{held:?}, running {running}, joining {joining}");
                assert_eq!(opencode.is_some(), !running, "{case}");
                assert_eq!(pi.is_some(), !running, "{case}");
                assert!(named.contains(&digest), "the prune keeps its copy: {case}");
            }
        }
    }

    /// A Ready snapshot opens only when this build qualifies its digest. A closure the store validates, for the
    /// harness it names and with the `run_prompt` variant, is refused with `descriptor_invalid`, the reason a start
    /// records for a candidate whose digest this build does not qualify.
    #[test]
    fn open_snapshot_refuses_a_store_valid_closure_this_build_does_not_qualify() {
        let root = tempfile::tempdir().expect("closure root");
        let closure_root = root.path().join("closures");
        std::fs::create_dir_all(&closure_root).expect("closure root");
        std::fs::set_permissions(&closure_root, std::fs::Permissions::from_mode(0o700))
            .expect("closure root mode");
        let store = HarnessClosureStore::open(&closure_root).expect("closure store");
        for harness in ["opencode", "pi"] {
            let mut candidate = executable_closure_candidate(&root.path().join(harness));
            candidate.manifest.harness = harness.to_owned();
            candidate.manifest.argument_variant = "run_prompt".to_owned();
            let digest = store
                .materialize(&candidate, &BTreeSet::new())
                .expect("closure materializes")
                .digest()
                .to_owned();
            assert!(
                store.validate(&digest).is_ok(),
                "the store holds an intact {harness} tree"
            );
            let ready = HarnessSnapshot::Ready {
                manifest_sha256: digest,
            };
            assert_eq!(
                open_snapshot(Some(&ready), harness, Some(&store)).err(),
                Some("descriptor_invalid"),
                "an unqualified {harness} closure"
            );
        }
    }

    /// The memo must win over the on-disk state in both directions: a digest first seen absent stays
    /// invalid after its tree appears, and a digest noted valid stays valid after its tree is removed.
    #[test]
    fn the_closure_validator_answers_each_digest_once() {
        let root = tempfile::tempdir().expect("closure root");
        let closure_root = root.path().join("closures");
        std::fs::create_dir_all(&closure_root).expect("closure root");
        std::fs::set_permissions(&closure_root, std::fs::Permissions::from_mode(0o700))
            .expect("closure root mode");
        let store = HarnessClosureStore::open(&closure_root).expect("closure store");
        let candidate = executable_closure_candidate(&root.path().join("source"));
        let digest = store
            .materialize(&candidate, &BTreeSet::new())
            .expect("closure materializes")
            .digest()
            .to_owned();
        std::fs::remove_dir_all(closure_root.join(&digest)).expect("closure tree removal");
        assert!(store.validate(&digest).is_err());

        let mut validator = ClosureValidator::new(Some(&store));
        assert!(!validator.is_valid(&digest));
        store
            .materialize(&candidate, &BTreeSet::new())
            .expect("closure materializes again");
        assert!(store.validate(&digest).is_ok(), "the tree is valid on disk");
        assert!(
            !validator.is_valid(&digest),
            "a memoized invalid answer must not be re-validated against disk"
        );
        assert_eq!(validator.validated.get(&digest), Some(&false));

        validator.note_valid(&digest);
        std::fs::remove_dir_all(closure_root.join(&digest)).expect("closure tree removal");
        assert!(store.validate(&digest).is_err(), "the tree is gone on disk");
        assert!(
            validator.is_valid(&digest),
            "a noted-valid digest must not be re-validated against disk"
        );

        let mut storeless = ClosureValidator::new(None);
        assert!(!storeless.is_valid(&digest));
        assert!(storeless.store().is_none());
    }

    /// The parent test names the AWS helper role's directory through this variable.
    #[cfg(all(target_os = "linux", debug_assertions))]
    const AWS_HELPER_ROLE_DIR: &str = "EIDNARA_HOST_TEST_AWS_HELPER_ROLE_DIR";

    /// A credential refresh built at daemon startup executes the running image after the launcher pathname the
    /// daemon was executed from is replaced or removed. The role runs from a link or copy of this test binary at
    /// that pathname, so it can change the pathname while it runs. Release builds launch `/proc/self/exe` whatever
    /// executable a refresh names (`helper_spec` in `aws_transaction.rs`), so the pathname control runs in debug
    /// builds only.
    #[cfg(all(target_os = "linux", debug_assertions))]
    #[test]
    fn an_aws_refresh_runs_the_running_image_after_its_launcher_path_changes() {
        let dir = tempfile::tempdir().expect("role dir");
        let dir_path = dir.path().canonicalize().expect("canonical role dir");
        std::fs::set_permissions(&dir_path, std::fs::Permissions::from_mode(0o700))
            .expect("role dir mode");
        let this = std::env::current_exe().expect("test binary");
        let launcher = dir_path.join("eidnara-host");
        if std::fs::hard_link(&this, &launcher).is_err() {
            std::fs::copy(&this, &launcher).expect("copy the test binary");
        }
        let role = std::process::Command::new(&launcher)
            .args([
                "--exact",
                "--ignored",
                "--nocapture",
                "serve::tests::aws_helper_role",
            ])
            .env(AWS_HELPER_ROLE_DIR, &dir_path)
            .output()
            .expect("the role runs");
        let stdout = String::from_utf8_lossy(&role.stdout);
        assert!(
            role.status.success() && stdout.contains("1 passed"),
            "the role failed: {stdout} {}",
            String::from_utf8_lossy(&role.stderr)
        );
    }

    /// The role of `an_aws_refresh_runs_the_running_image_after_its_launcher_path_changes`, run from the launcher
    /// pathname that test prepares. The libtest image that runs as the helper prints no report, so a helper that
    /// ran ends as `HelperUnreported` and a pathname that no longer exists ends as `Spawn`.
    #[cfg(all(target_os = "linux", debug_assertions))]
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "a child role that its parent test starts"]
    async fn aws_helper_role() {
        use host_runtime::model_execution::aws_refresh::{Refresh, RefreshRequest};
        use host_runtime::model_execution::aws_transaction::TransactionFailure;

        let dir = PathBuf::from(
            std::env::var_os(AWS_HELPER_ROLE_DIR).expect("the parent test names the role dir"),
        );
        let launcher = dir.join("eidnara-host");
        assert_eq!(
            std::env::current_exe().expect("role executable"),
            launcher,
            "the role runs from the launcher pathname"
        );
        let aws = dir.join("home/.aws");
        let cache = aws.join("sso/cache");
        for path in [
            dir.join("home"),
            aws.clone(),
            aws.join("sso"),
            cache.clone(),
            dir.join("data"),
        ] {
            std::fs::DirBuilder::new()
                .mode(0o700)
                .create(&path)
                .expect("owner directory");
        }
        let write_private = |path: &Path, body: &[u8], mode: u32| {
            std::fs::write(path, body).expect("owner file");
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
                .expect("owner file mode");
        };
        write_private(
            &aws.join("config"),
            b"[profile dev]\nsso_session = corp\nsso_account_id = 111122223333\nsso_role_name = Dev\n\
              [sso-session corp]\nsso_region = us-east-1\nsso_start_url = https://d-1234567890.awsapps.com/start\n",
            0o600,
        );
        // The SSO cache names a session's token file by the SHA-1 of the session name `corp`.
        write_private(
            &cache.join("ee0bfd2552fbd840c02cc48b6e823320543c450f.json"),
            br#"{"accessToken":"owner-access","expiresAt":"2099-01-01T00:00:00Z","region":"us-east-1","startUrl":"https://d-1234567890.awsapps.com/start"}"#,
            0o600,
        );
        let source = OwnerSource {
            profile: "dev".into(),
            region: "us-west-2".into(),
            config_file: aws.join("config"),
            credentials_file: aws.join("credentials"),
            sso_cache_root: cache,
        };
        let admitted = admit_owner_source(&source).expect("the profile admits");
        let state = StateRoot::resolve(Some(&dir.join("data"))).expect("state root");
        let marker = dir.join("replacement-ran");
        let replacement = dir.join("replacement");
        write_private(
            &replacement,
            format!(
                "#!/bin/sh\necho ran > '{}'\n",
                marker.display().to_string().replace('\'', r"'\''")
            )
            .as_bytes(),
            0o700,
        );
        let failure = |refresh: &TransactionRefresh| {
            let request = RefreshRequest {
                admitted: admitted.clone(),
                predecessor: None,
                superseded: None,
            };
            let outcome = refresh.refresh(request, CancellationToken::new());
            async move { outcome.await.failure }
        };

        let startup = aws_refresh(source.clone(), &state).expect("the startup refresh");
        // A refresh that executes the launcher pathname is the positive control for the replacement's marker.
        let by_pathname = TransactionRefresh::new(
            source,
            launcher.clone(),
            state.clone(),
            HelperLimits::default(),
            None,
        );
        std::fs::rename(&replacement, &launcher).expect("replace the launcher pathname");
        assert_eq!(
            failure(&by_pathname).await,
            Some(TransactionFailure::HelperUnreported)
        );
        assert!(
            marker.exists(),
            "a helper executed by pathname runs the replacement"
        );
        std::fs::remove_file(&marker).expect("clear the marker");
        assert_eq!(
            failure(&startup).await,
            Some(TransactionFailure::HelperUnreported),
            "a helper ran"
        );
        assert!(
            !marker.exists(),
            "the startup refresh runs the running image"
        );

        std::fs::remove_file(&launcher).expect("remove the launcher pathname");
        assert_eq!(failure(&by_pathname).await, Some(TransactionFailure::Spawn));
        assert_eq!(
            failure(&startup).await,
            Some(TransactionFailure::HelperUnreported),
            "the startup refresh still runs the running image"
        );
    }

    /// A start by one harness names no copy of the other's. Those that this release pins stay all the same, and a
    /// tree of another release goes.
    #[test]
    fn a_start_keeps_the_copies_that_the_release_pins() {
        let root = tempfile::tempdir().expect("data root");
        let closures = closure_root(root.path());
        HarnessClosureStore::open(&closures).expect("closure store");
        let pinned: Vec<&str> = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES
            .iter()
            .map(|(_, digest, _)| *digest)
            .collect();
        let earlier = "0".repeat(64);
        for tree in pinned.iter().copied().chain([earlier.as_str()]) {
            std::fs::create_dir(closures.join(tree)).expect("a retained tree");
            std::fs::set_permissions(closures.join(tree), std::fs::Permissions::from_mode(0o700))
                .expect("tree mode");
        }
        let envelope = LauncherEnvelope {
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: None,
        };
        envelope
            .prepare(root.path().to_path_buf(), SelectionMode::Fresh)
            .expect("a start that names no harness");
        for tree in pinned {
            assert!(closures.join(tree).is_dir(), "{tree}");
        }
        assert!(!closures.join(earlier).exists());
    }

    /// OpenCode was upgraded since the daemon copied the pinned release, so the plugin offers another program under
    /// the pinned digest. A start goes on with the copy that it has. Without one it takes no other program. An install
    /// that names the digest alone has that copy too, and nothing to refuse without it.
    #[test]
    fn a_start_goes_on_with_its_copy_whatever_program_is_offered() {
        let root = tempfile::tempdir().expect("data root");
        let store = HarnessClosureStore::open(&closure_root(root.path())).expect("closure store");
        let program = root.path().join("opencode");
        std::fs::write(&program, b"another release").expect("offered program");
        let (harness, digest, _) = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES
            .iter()
            .find(|(harness, _, _)| *harness == "opencode")
            .expect("a qualified OpenCode closure");
        let snapshot = |held: bool, source_roots: &BTreeMap<String, PathBuf>| {
            let mut validator = ClosureValidator::new(Some(&store));
            if held {
                validator.note_valid(digest);
            }
            let candidate = HarnessCandidate {
                manifest_sha256: (*digest).to_owned(),
                source_roots: source_roots.clone(),
            };
            assert!(validate_candidate(Some(&candidate)).is_ok());
            materialize_snapshot(harness, Some(candidate), &mut validator, &BTreeSet::new())
        };
        let another = BTreeMap::from([("runtime".to_owned(), program)]);
        let digest_alone = BTreeMap::new();
        for source_roots in [&another, &digest_alone] {
            assert_eq!(
                ready_digest(snapshot(true, source_roots).as_ref()).as_deref(),
                Some(*digest)
            );
        }
        assert!(matches!(
            snapshot(false, &another),
            Some(HarnessSnapshot::Unavailable {
                reason: HarnessUnavailableReason::ClosureIncomplete
            })
        ));
        assert!(snapshot(false, &digest_alone).is_none());
    }

    /// The newest of three stands in the middle of the list, and its second number has two digits.
    #[test]
    fn the_newest_release_is_told_by_its_version() {
        let closures = [
            ("pi", "nine", r#"{"version":"1.9.0","harness":"pi"}"#),
            ("opencode", "other", r#"{"version":"2.0.0"}"#),
            ("pi", "eleven", r#"{"version":"1.11.0"}"#),
            ("pi", "ten", r#"{"version":"1.10.2"}"#),
        ];
        assert_eq!(newest_first(&closures, "pi"), ["eleven", "ten", "nine"]);
        // Each release that is pinned has a version of numbers alone.
        for (harness, digest, manifest) in daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES {
            let manifest: ClosureManifest = serde_json::from_str(manifest).expect("manifest");
            let is_number = |part: &str| part.parse::<u64>().is_ok();
            assert!(
                manifest.version.split('.').all(is_number),
                "{harness} {digest}"
            );
        }
    }

    /// Two releases of Pi are pinned. A session of a third names one of them alone, and the store can have the other.
    /// Files that do not fit their digest are no such question: they get no other copy.
    #[test]
    fn a_start_takes_any_pinned_copy_of_the_harness_for_a_digest_alone() {
        let root = tempfile::tempdir().expect("data root");
        let store = HarnessClosureStore::open(&closure_root(root.path())).expect("closure store");
        let pinned = |harness: &str| -> Vec<&str> {
            daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES
                .iter()
                .filter(|(name, _, _)| *name == harness)
                .map(|(_, digest, _)| *digest)
                .collect()
        };
        let pi = pinned("pi");
        let [first, .., other] = pi[..] else {
            panic!("the lock pins one release of Pi alone");
        };
        let taken = |held: &[&str], named: &str, source_roots: BTreeMap<String, PathBuf>| {
            let mut validator = ClosureValidator::new(Some(&store));
            for digest in held {
                validator.note_valid(digest);
            }
            let candidate = HarnessCandidate {
                manifest_sha256: named.to_owned(),
                source_roots,
            };
            let snapshot =
                materialize_snapshot("pi", Some(candidate), &mut validator, &BTreeSet::new());
            ready_digest(snapshot.as_ref())
        };
        let alone = BTreeMap::new;
        assert_eq!(taken(&[other], first, alone()).as_deref(), Some(other));
        assert_eq!(taken(&[first], other, alone()).as_deref(), Some(first));
        assert_eq!(taken(&pi, first, alone()).as_deref(), Some(first));
        assert_eq!(taken(&pinned("opencode"), first, alone()), None);
        let elsewhere = ["pi-install", "runtime"].map(|name| (name.to_owned(), root.path().into()));
        assert_eq!(taken(&[other], first, BTreeMap::from(elsewhere)), None);
    }
}
