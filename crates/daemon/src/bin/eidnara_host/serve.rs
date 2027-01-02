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
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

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
    BackendError, BackendFuture, BackendRequest, BackendTerminal, ContextCapabilities, ErrorClass,
    EventSink, Harness, HarnessDispatchBackend, LlmExecutionBackend,
};
use host_runtime::model_execution::bedrock::BedrockSettings;
use host_runtime::model_execution::config::AVAILABILITY_PROBE_BUDGET;
use host_runtime::model_execution::network::NetworkSettings;
use host_runtime::model_execution::opencode::{OpenCodeBackend, OpenCodeRuntime};
use host_runtime::model_execution::pi::{PiBackend, PiRuntimeDescriptor, RefusedModels};
use host_runtime::model_execution::source_health::{
    SourceHealthCell, SourceKind, SourceObservation,
};
use host_runtime::model_execution::subprocess::group_registry::StateRoot;
use host_runtime::model_execution::subprocess::{
    CREDENTIAL_VALUE_CAP_BYTES, CREDENTIAL_VARIABLES, CredentialMechanism, EnvSnapshot,
    credential_variable_mechanism,
};
use host_runtime::person::{NO_KEY, Person};
use host_runtime::{
    CancellationToken, HostConfig, HostHandler, HostInit, RunnerQuestion, StaticComposite,
};
use sha2::Sha256;
use storage::StorageBackend;

use crate::network;
use crate::spawn::MAX_ENVELOPE_BYTES;

const ACTIVE_HARNESS_SELECTION: &str = "active-selection.json";
/// Around the id of the daemon in the name of a [`JoinedHarnesses`] file.
const JOINED_HARNESSES: (&str, &str) = ("joined-harnesses-", ".json");
/// Why a start left out the harness that the session offers and the daemon lacks. The copy, or the file that names it,
/// could not be written.
const HARNESS_COPY_UNWRITABLE: &str = "harness_copy_unwritable";
/// The session does not show the credentials that the daemon was started with.
const HARNESS_CREDENTIALS_DIFFER: &str = "harness_credentials_differ";
/// The daemon runs a generation of other production inputs than this launcher's.
const HARNESS_INPUTS_DIFFER: &str = "harness_inputs_differ";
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
    #[serde(default, skip_serializing_if = "BedrockSettings::is_empty")]
    pub bedrock: BedrockSettings,
    /// The user's network settings, as the launcher got them.
    #[serde(default, skip_serializing_if = "NetworkSettings::is_empty")]
    pub network: NetworkSettings,
    /// The person whom the daemon serves under a user of its own; see `HostConfig::person`. Absent for none, and never
    /// `null`.
    #[serde(
        default,
        deserialize_with = "deserialize_present",
        skip_serializing_if = "Option::is_none"
    )]
    pub person: Option<Person>,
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
    /// How the user's Pi reaches Bedrock. A start that joins a running daemon does not change the
    /// daemon's.
    #[serde(default, skip_serializing_if = "BedrockSettings::is_empty")]
    pub bedrock: BedrockSettings,
    /// The network settings of the environment the user's harness was started with. A start that
    /// joins a running daemon changes none of the daemon's.
    #[serde(default, skip_serializing_if = "NetworkSettings::is_empty")]
    pub network: NetworkSettings,
    /// The person whom the daemon serves under a user of its own; see `HostConfig::person`. Absent for none, and never
    /// `null`. A start that names another person than the daemon that it joins is refused, and so is a restart that no
    /// longer names the person whom the daemon serves.
    #[serde(
        default,
        deserialize_with = "deserialize_present",
        skip_serializing_if = "Option::is_none"
    )]
    pub person: Option<Person>,
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HarnessCandidate {
    pub manifest_sha256: String,
    /// Empty where the session's install does not hold the pinned files. A start with no daemon running then takes the
    /// copy of the digest that the store has, or of another release that is pinned for the harness, and without one
    /// goes on as if the session had named none. So does a join that brings the daemon a harness it lacks. No harness that
    /// a running daemon has is changed by it.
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

/// What the starts that joined a running daemon have brought it: the closures of the harnesses that its own start selected
/// none for. It has a file of its own, whose name holds the id of that daemon. So a start that comes late writes nothing
/// that another daemon reads, and a launcher of a release without such files finds the selection in its one shape.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct JoinedHarnesses {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    opencode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pi: Option<String>,
}

impl JoinedHarnesses {
    fn file_name(daemon: u128) -> String {
        let (before, behind) = JOINED_HARNESSES;
        format!("{before}{daemon:032x}{behind}")
    }

    /// What `daemon` has got. A file that is missing, or that no start can have written, says nothing.
    fn of(daemon: u128, closure_root: &Path) -> Self {
        let read = || {
            let file = open_private_file(&closure_root.join(Self::file_name(daemon))).ok()?;
            let object = read_private_object(&file, closure_root).ok()??;
            serde_json::from_value(object).ok()
        };
        read().unwrap_or_default()
    }

    /// Removes the files of every daemon but `running`. Only a start that holds the lifecycle lock writes one, and for the
    /// daemon that runs, so under that lock the others are of daemons that are gone. A removal that fails is the next one's.
    fn forget_all_but(running: Option<u128>, closure_root: &Path) {
        let kept = running.map(Self::file_name);
        let (before, behind) = JOINED_HARNESSES;
        for entry in std::fs::read_dir(closure_root)
            .into_iter()
            .flatten()
            .flatten()
        {
            let name = entry.file_name();
            let is_one = name.to_str().is_some_and(|name| {
                let id = name
                    .strip_prefix(before)
                    .and_then(|id| id.strip_suffix(behind));
                id.is_some_and(|id| id.len() == 32 && Some(name) != kept.as_deref())
            });
            if is_one {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

/// Validated launcher state ready to become a daemon startup envelope.
pub struct PreparedLauncherEnvelope {
    data_dir: PathBuf,
    closure_root: PathBuf,
    selection: HarnessSelection,
    opencode: Option<HarnessSnapshot>,
    pi: Option<HarnessSnapshot>,
    credentials: BTreeMap<String, String>,
    bedrock: BedrockSettings,
    network: NetworkSettings,
    person: Option<Person>,
    pub changed: bool,
    /// What the running daemon has got from joins with this one, where this one brings a harness and changes nothing else.
    joined: Option<JoinedHarnesses>,
    /// Why a start leaves the offered harness out, where the user can do something about it.
    pub left_out: Option<&'static str>,
}

/// Rules for merging supplied harnesses with the committed selection.
pub enum SelectionMode<'a> {
    Fresh,
    Running {
        /// The daemon that this start authenticated.
        daemon: u128,
        credential_identity_key: &'a [u8; 32],
        require_previous_credentials: bool,
        /// Whether a join may bring the daemon a harness it lacks: the daemon runs a generation of this launcher's own
        /// production inputs lock.
        takes_harnesses: bool,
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
            bedrock: self.bedrock.clone(),
            network: self.network.clone(),
            person: self.person.clone(),
        }
    }

    /// Persists selected closure digests and keyed credential identities for the daemon `started`.
    ///
    /// Writes nothing where `publication` is of another daemon by now: that one has written its own selection.
    /// Returns an error when the connection key cannot be read or the selection
    /// cannot be written and synchronized.
    pub fn commit_selection(
        &self,
        publication: &Path,
        started: Option<u128>,
    ) -> Result<(), &'static str> {
        let (key, published) = credential_identity_key(publication)?;
        if started != Some(published) {
            return Ok(());
        }
        commit_start_identities(
            &self.closure_root,
            self.selection.clone(),
            &self.credentials,
            &key,
        )
        .map(drop)
    }

    /// Writes down the harness that a join brings to `daemon`, the one that the start authenticated. That daemon takes it
    /// in at its next question for the harness. No other one reads the file, so it does no harm where `daemon` is gone by
    /// now. The file is not synchronized, since the session waits for the start: it is read while this daemon runs, and
    /// later starts remove it. Where the write fails, the join stands without the harness. The answer is why it goes
    /// without one, also where the harness was left out before.
    pub fn commit_joined_harness(&self, daemon: u128) -> Option<&'static str> {
        let Some(joined) = &self.joined else {
            return self.left_out;
        };
        let bytes = serde_json::to_vec(joined).ok()?;
        let name = JoinedHarnesses::file_name(daemon);
        promote_private_file(&self.closure_root, &name, &bytes, false)
            .err()
            .map(|_| HARNESS_COPY_UNWRITABLE)
    }
}

impl StartupEnvelope {
    /// Leaves the network settings out where they do not fit [`MAX_ENVELOPE_BYTES`] beside the
    /// rest, by name where the names fit, so that they stop no start that would go without them.
    pub fn fit_network(&mut self) {
        let fits = |envelope: &Self| {
            serde_json::to_vec(envelope).is_ok_and(|bytes| bytes.len() <= MAX_ENVELOPE_BYTES)
        };
        if self.network.is_empty() || fits(self) {
            return;
        }
        self.network = self.network.without_room();
        if !fits(self) {
            self.network = NetworkSettings::default();
        }
    }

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
        self.network.validate()?;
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
        self.network.validate()?;
        validate_source_binding(self.aws_source.as_ref(), &self.credentials)
            .map_err(|_| "launcher envelope source conflicts with its credentials")
    }

    /// Refuses a person whom a daemon on `data_dir` cannot serve, and a person who differs from the running daemon's
    /// without a word of it in the answer. It comes ahead of a restart's stop, so a setting that is wrong by then stops
    /// no daemon; the started daemon looks again, for what has changed since.
    fn judge_person(&self, data_dir: &Path, mode: &SelectionMode<'_>) -> Result<(), &'static str> {
        let refuse = |why: &dyn std::fmt::Display| {
            // The answer's own words have none for it.
            errln!("eidnara-host: {why}");
            Err("the person of the start cannot be served")
        };
        if let SelectionMode::Running {
            credential_identity_key,
            require_previous_credentials,
            ..
        } = mode
        {
            let keyless = **credential_identity_key == NO_KEY;
            let served = match keyless.then(|| served_person(&closure_root(data_dir))) {
                Some(served) => served?,
                None => None,
            };
            let named = |person: &Option<Person>| match person {
                Some(Person {
                    uid, door, homes, ..
                }) => {
                    format!("the user {uid} by {} in {homes:?}", door.display())
                }
                None => "nobody but its own user".to_owned(),
            };
            let restarts = *require_previous_credentials;
            if self.person != served && (self.person.is_some() != restarts) {
                let (runs, asked) = (named(&served), named(&self.person));
                return refuse(&format!(
                    "the running daemon serves {runs} and this envelope names {asked}; stop that daemon first"
                ));
            }
            if !restarts {
                return Ok(());
            }
        }
        match &self.person {
            Some(person) => can_serve(person, data_dir).or_else(|why| refuse(&why)),
            None => Ok(()),
        }
    }

    /// Materializes supplied closures and merges them with the active selection.
    ///
    /// Running mode rejects stale selections, unavailable supplied descriptors,
    /// and forbidden selection changes. A start that joins keeps the running daemon's credentials and source.
    /// It brings a harness that the committed selection does not hold where the daemon runs a generation of this
    /// launcher's inputs lock and the session shows each API key and the AWS profile that the daemon was started with.
    /// Static AWS keys are renewed and are not compared, here or at a restart. A harness it gets no copy of, or that the
    /// daemon might not know, is left out, and so is another digest of a harness that the selection holds. The
    /// join stands without it.
    /// Closure validation is memoized by digest during this call.
    pub fn prepare(
        self,
        data_dir: PathBuf,
        mode: SelectionMode<'_>,
    ) -> Result<PreparedLauncherEnvelope, &'static str> {
        self.judge_person(&data_dir, &mode)?;
        let closure_root = closure_root(&data_dir);
        let joins = matches!(
            mode,
            SelectionMode::Running {
                require_previous_credentials: false,
                ..
            }
        );
        let store = HarnessClosureStore::open(&closure_root)
            .map_err(|_| "harness closure root is insecure")?;
        // The validator memoizes results because recorded, supplied, and merged selections can cite the same digest; each `validate` re-hashes the closure tree.
        // The recorded, supplied, and merged selections can cite the same digest.
        // Each `validate` re-hashes the entire closure tree.
        let mut validator = ClosureValidator::new(Some(&store));
        validator.trusts_committed = joins;
        let running = matches!(mode, SelectionMode::Running { .. });
        let takes_harnesses = matches!(
            mode,
            SelectionMode::Running {
                takes_harnesses: true,
                ..
            }
        );
        // `committed` is true when the running daemon's selection file was read and validated.
        let mut committed = false;
        // What the running daemon has got since its start, and its own start's selection. `previous` holds both.
        let mut joined = JoinedHarnesses::default();
        let mut started = HarnessSelection::default();
        let running_daemon = match mode {
            SelectionMode::Running { daemon, .. } => Some(daemon),
            SelectionMode::Fresh => None,
        };
        let (previous, mut credential_identities, require_previous_credentials) = match mode {
            SelectionMode::Fresh => {
                read_selection_file(&closure_root)?;
                (HarnessSelection::default(), BTreeMap::new(), false)
            }
            SelectionMode::Running {
                daemon,
                credential_identity_key,
                require_previous_credentials,
                ..
            } => (
                match read_selection(&closure_root, &mut validator)? {
                    SelectionState::Active(selection) => {
                        committed = true;
                        joined = JoinedHarnesses::of(daemon, &closure_root);
                        started = selection;
                        with_joined(&started, &joined, &closure_root, &mut validator)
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
            && !joins
        {
            admit_owner_source(&OwnerSource::from_selector(source))
                .map_err(|_| "aws profile source is not admissible")?;
        }
        // One key more is no hindrance: the session shows what the daemon has.
        let shows_them_all = previous
            .credential_identities
            .iter()
            .all(|(name, identity)| credential_identities.get(name) == Some(identity))
            && (previous.aws_source.is_none() || self.aws_source == previous.aws_source);
        let mut aws_source = self.aws_source;
        // A start that joins a running daemon does not change that daemon's credentials. Each route claims the
        // credentials of its session, and the daemon makes no model call for a session whose claim differs.
        if joins {
            credential_identities = previous.credential_identities.clone();
            aws_source = previous.aws_source.clone();
        }
        let joining = joins && committed;
        let offers_more = joining
            && (self.opencode.is_some() && previous.opencode.is_none()
                || self.pi.is_some() && previous.pi.is_none());
        let mut left_out = match (takes_harnesses, shows_them_all) {
            _ if !offers_more => None,
            (false, _) => Some(HARNESS_INPUTS_DIFFER),
            (_, false) => Some(HARNESS_CREDENTIALS_DIFFER),
            _ => None,
        };
        // A session that lacks one of the daemon's credentials joins without its harness, so nothing is copied for it. What
        // the session shows is compared, and not what was filled in for it above. Static AWS keys rotate and are not among
        // what is compared.
        let takes_harnesses = takes_harnesses && shows_them_all;
        let (opencode_source, pi_source, candidate_digests) = join_candidates(
            self.opencode,
            self.pi,
            &previous,
            running,
            joining,
            takes_harnesses,
        );
        // A join brings a harness that the committed selection does not hold.
        let brings = |held: &Option<String>| joining && held.is_none();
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
        if (offers_more || !running) && validator.is_unwritable {
            left_out = Some(HARNESS_COPY_UNWRITABLE);
        }
        let kept = |candidate: Option<HarnessSnapshot>, held: &Option<String>| {
            candidate.filter(|snapshot| {
                !brings(held) || matches!(snapshot, HarnessSnapshot::Ready { .. })
            })
        };
        let opencode_candidate = kept(opencode_candidate, &previous.opencode);
        let pi_candidate = kept(pi_candidate, &previous.pi);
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
        let adds_harness = joining && adds_only_harnesses(&previous, &selection);
        let brought = adds_harness.then(|| JoinedHarnesses {
            opencode: selection
                .opencode
                .clone()
                .filter(|_| started.opencode.is_none()),
            pi: selection.pi.clone().filter(|_| started.pi.is_none()),
        });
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
        // Also one that this build does not qualify: the daemon that runs can be of another.
        protected.extend(joined.opencode.into_iter().chain(joined.pi));
        // The copies that this release pins stay, whichever harness starts: the install that one was made from can
        // have been upgraded since.
        let pinned = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES.iter();
        protected.extend(pinned.map(|(_, digest, _)| (*digest).to_owned()));
        store
            .prune(&protected)
            .map_err(|_| "harness closure prune failed")?;
        JoinedHarnesses::forget_all_but(running_daemon, &closure_root);
        Ok(PreparedLauncherEnvelope {
            data_dir,
            closure_root,
            selection,
            opencode,
            pi,
            credentials: self.credentials,
            bedrock: self.bedrock,
            network: self.network,
            person: self.person,
            changed: changed && !adds_harness,
            joined: brought,
            left_out,
        })
    }
}

/// A start that joins a running daemon goes on with the harnesses of its committed selection. One that the selection
/// holds with another qualified digest, as behind an upgrade of Pi, runs on from the copy that the daemon was started
/// with, so the candidate is withheld here, before any copy. One that the selection lacks is taken where the join
/// `brings` harnesses. The join of a daemon that runs a generation of another inputs lock stands without the harness, and
/// so does one whose session lacks an API key or the AWS profile of the daemon. A candidate without files is withheld from
/// every other start on a daemon that runs, a restart too: it has nothing to put in the place of what is in use, and a
/// copy that the store has would change the selection. The returned digests are those of every supplied candidate,
/// withheld or not, so the prune keeps a retained copy of a withheld digest.
fn join_candidates(
    opencode: Option<HarnessCandidate>,
    pi: Option<HarnessCandidate>,
    previous: &HarnessSelection,
    running: bool,
    joining: bool,
    brings: bool,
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
    let kept = |candidate: &HarnessCandidate, selected: &Option<String>| match selected {
        None if joining => brings,
        _ if running && candidate.source_roots.is_empty() => false,
        _ => !joining || selected.as_ref() == Some(&candidate.manifest_sha256),
    };
    let opencode = opencode.filter(|candidate| kept(candidate, &previous.opencode));
    let pi = pi.filter(|candidate| kept(candidate, &previous.pi));
    (opencode, pi, digests)
}

/// The selection of the daemon's start with what joins have brought it since. A closure that this build does not qualify,
/// or whose copy does not validate, is left out: a restart goes on without that harness, and its next start brings it. A
/// join reads no copy, but one that is gone is left out there too, so that a start with its files copies it again. A
/// launcher that does not know this file can have removed it.
fn with_joined(
    started: &HarnessSelection,
    joined: &JoinedHarnesses,
    closure_root: &Path,
    validator: &mut ClosureValidator<'_>,
) -> HarnessSelection {
    let mut usable = |harness: &str, digest: &Option<String>| {
        let digest = digest.clone()?;
        let is_there = closure_root.join(&digest).is_dir();
        (is_there && validator.is_usable(harness, &digest)).then_some(digest)
    };
    HarnessSelection {
        opencode: started
            .opencode
            .clone()
            .or_else(|| usable("opencode", &joined.opencode)),
        pi: started.pi.clone().or_else(|| usable("pi", &joined.pi)),
        ..started.clone()
    }
}

/// Whether `selection` is `previous` with a harness more and nothing else changed.
fn adds_only_harnesses(previous: &HarnessSelection, selection: &HarnessSelection) -> bool {
    let base = HarnessSelection {
        opencode: previous.opencode.clone().or(selection.opencode.clone()),
        pi: previous.pi.clone().or(selection.pi.clone()),
        ..previous.clone()
    };
    selection != previous && *selection == base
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
/// `committed` gets the id of this daemon once the selection is written; until then a harness that joins later is not looked for.
/// The file that names the person whom a daemon last served from its data root, beside the active selection. It outlives
/// that daemon, as the rows do that it wrote for the person.
const SERVED_PERSON: &str = "person.json";

fn served_person(closure_root: &Path) -> Result<Option<Person>, &'static str> {
    const UNREADABLE: &str = "the file that names the person of this data root is unreadable";
    let file = match open_private_file(&closure_root.join(SERVED_PERSON)) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(UNREADABLE),
    };
    let object = read_private_object(&file, closure_root)?.ok_or(UNREADABLE)?;
    serde_json::from_value(object).map_err(|_| UNREADABLE)
}

/// Whether a daemon on `data_dir` can serve `person`, by what stands there at this instant, and why not. A data root is
/// one person's for good: each list and each count of a daemon is over all of its rows.
fn can_serve(person: &Person, data_dir: &Path) -> Result<(), String> {
    person.check().map_err(|why| why.to_string())?;
    let is_the_persons = match served_person(&closure_root(data_dir))? {
        Some(before) => before.uid == person.uid,
        None => {
            let store = daemon::managed_store_descriptor(data_dir)?.backend;
            !matches!(store, StorageBackend::Sqlite { path } if Path::new(&path).exists())
        }
    };
    is_the_persons.then_some(()).ok_or_else(|| {
        let root = data_dir.display();
        format!("{root} holds the memory of another account; the user {} needs a data root of their own", person.uid)
    })
}

/// Writes down whom the daemon serves. The host holds the instance by then, so the file is that of the daemon that runs.
fn keep_person(closure_root: &Path, person: &Person) -> Result<(), &'static str> {
    let bytes = serde_json::to_vec(person).map_err(|_| "person serialization failed")?;
    promote_private_file(closure_root, SERVED_PERSON, &bytes, true)?;
    let synced = std::fs::File::open(closure_root).and_then(|directory| directory.sync_all());
    synced.map_err(|_| PRIVATE_FILE_SYNC_FAILED)
}

fn selection_commit_hook(
    person: Option<Person>,
    selection: HarnessSelection,
    credentials: BTreeMap<String, String>,
    selection_root: PathBuf,
    memory_reviewer_host: Arc<daemon::memory_reviewer::worker::MemoryReviewerHost>,
    committed: Arc<OnceLock<u128>>,
) -> daemon::ConnectionKeyHook {
    Box::new(move |key, daemon| {
        if let Some(person) = &person {
            keep_person(&selection_root, person)?;
        }
        let identities = commit_start_identities(&selection_root, selection, &credentials, &key)?;
        let _ = committed.set(daemon);
        let _ = memory_reviewer_host.credential_identities.set(identities);
        Ok(())
    })
}

/// Reads the 32-byte connection key used to derive credential identities, with the id of the daemon whose key it is.
///
/// Returns an error when the connection file is unavailable or carries a key of
/// another length.
pub fn credential_identity_key(publication: &Path) -> Result<([u8; 32], u128), &'static str> {
    let info = host_runtime::read_connection_file(publication)
        .map_err(|_| "connection key is unavailable")?;
    let key = info
        .key
        .as_slice()
        .try_into()
        .map_err(|_| "connection key is invalid")?;
    Ok((key, u128::from_be_bytes(info.daemon_id)))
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
    /// Set for a start that joins a running daemon: the closures of the committed selection count as valid unread. The
    /// daemon verifies a closure before each launch, so a damaged closure fails the daemon's model calls, and the
    /// session that joins still has its memory.
    trusts_committed: bool,
    /// Set once a copy failed where the files to copy were not at fault.
    is_unwritable: bool,
    validated: BTreeMap<String, bool>,
}

impl<'a> ClosureValidator<'a> {
    fn new(store: Option<&'a HarnessClosureStore>) -> Self {
        Self {
            store,
            trusts_committed: false,
            is_unwritable: false,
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

    /// Whether this build qualifies the closure that a running daemon's files name for `harness`, and its copy is whole.
    fn is_usable(&mut self, harness: &str, digest: &str) -> bool {
        if self.trusts_committed {
            self.note_valid(digest);
        }
        qualified_manifest(harness, digest).is_ok() && self.is_valid(digest)
    }

    /// Records a digest that `materialize` has just validated, or that a join takes unread.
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

/// The newest pinned copy of `harness` that the store has whole.
fn newest_copy(harness: &str, validator: &mut ClosureValidator<'_>) -> Option<HarnessSnapshot> {
    let pinned = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES;
    newest_first(pinned, harness)
        .into_iter()
        .find(|digest| validator.is_valid(digest))
        .map(|digest| HarnessSnapshot::Ready {
            manifest_sha256: digest.to_owned(),
        })
}

/// The copy that `candidate` names, made from its install where the store lacks it. Where a file of the install is not what
/// the manifest says, or cannot be read, the newest copy of another pinned release serves in its place. The copy that a
/// running daemon uses stays: [`join_candidates`] withholds another one from a join, and
/// [`merge_selection`] refuses it to a restart.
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
        return newest_copy(harness, validator);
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
        Err(error) => {
            let is_of_source = error.is_of_source();
            validator.is_unwritable |= !is_of_source;
            let copy = is_of_source.then(|| newest_copy(harness, validator));
            copy.flatten().or(Some(HarnessSnapshot::Unavailable {
                reason: HarnessUnavailableReason::ClosureIncomplete,
            }))
        }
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

/// Opens a file that a start or the daemon wrote with [`promote_private_file`]. A link at its name is not followed.
fn open_private_file(path: &Path) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
}

fn read_selection_file(closure_root: &Path) -> Result<SelectionFile, &'static str> {
    let file = match open_private_file(&closure_root.join(ACTIVE_HARNESS_SELECTION)) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(SelectionFile::Absent);
        }
        // A link at this name is not followed. `stop` removes the link itself, and a fresh start renames over it.
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => {
            return Ok(SelectionFile::Invalid);
        }
        Err(_) => return Err("active harness selection is unreadable"),
    };
    read_open_selection(&file, closure_root)
}

/// Reads the selection from a file that is open. One without a link was replaced or removed behind its open: a promoted
/// file never changes in place, so it is whole and says what the selection was then. One with a second link is refused.
fn read_open_selection(
    file: &std::fs::File,
    closure_root: &Path,
) -> Result<SelectionFile, &'static str> {
    let Some(object) = read_private_object(file, closure_root)? else {
        return Ok(SelectionFile::Invalid);
    };
    let Ok(selection) = serde_json::from_value::<HarnessSelection>(object) else {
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

/// The JSON object in a file that [`promote_private_file`] can have written, `None` for any other content.
fn read_private_object(
    file: &std::fs::File,
    closure_root: &Path,
) -> Result<Option<serde_json::Value>, &'static str> {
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
        || metadata.nlink() > 1
        || metadata.uid() != root_metadata.uid()
    {
        return Ok(None);
    }
    // The size check above read the metadata, not the bytes; a file appended after it is bounded here too.
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(MAX_ENVELOPE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "active harness selection is unreadable")?;
    if bytes.len() > MAX_ENVELOPE_BYTES {
        return Ok(None);
    }
    // Serde decodes a struct from a JSON array as well as an object; the selection is only an object.
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return Ok(None);
    };
    Ok(Some(value).filter(serde_json::Value::is_object))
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
        let Some(digest) = digest else { continue };
        if !validator.is_usable(harness, digest) {
            return Ok(SelectionState::Stale);
        }
    }
    Ok(SelectionState::Active(selection))
}

fn write_selection(closure_root: &Path, selection: &HarnessSelection) -> Result<(), &'static str> {
    let bytes = serde_json::to_vec(selection).map_err(|_| "selection serialization failed")?;
    // The shared texts name no file, and a start fails on this one.
    write_private_file(closure_root, ACTIVE_HARNESS_SELECTION, &bytes).map_err(
        |error| match error {
            PRIVATE_FILE_TEMP_FAILED => "active harness selection temp creation failed",
            PRIVATE_FILE_WRITE_FAILED => "active harness selection write failed",
            PRIVATE_FILE_PROMOTION_FAILED => "active harness selection promotion failed",
            PRIVATE_FILE_SYNC_FAILED => "active harness selection fsync failed",
            other => other,
        },
    )
}

/// How [`write_private_file`] fails. It writes several files, so its caller names the one that a reader has to know.
const PRIVATE_FILE_TEMP_FAILED: &str = "private file temp creation failed";
const PRIVATE_FILE_WRITE_FAILED: &str = "private file write failed";
const PRIVATE_FILE_PROMOTION_FAILED: &str = "private file promotion failed";
const PRIVATE_FILE_SYNC_FAILED: &str = "private file fsync failed";

/// Writes `bytes` to a file of its own and renames it to `name`. Where this fails, the file at `name` is as it was.
/// `syncs` waits for the disk ahead of the rename, for a file that is read once the daemon is gone.
pub fn promote_private_file(
    closure_root: &Path,
    name: &str,
    bytes: &[u8],
    syncs: bool,
) -> Result<(), &'static str> {
    let temp = stage_private_file(closure_root, bytes, syncs)?;
    std::fs::rename(&temp, closure_root.join(name)).map_err(|_| {
        let _ = std::fs::remove_file(&temp);
        PRIVATE_FILE_PROMOTION_FAILED
    })
}

/// Writes `bytes` to a new file in `closure_root`, whole. It has the name of a temporary of the closure store, whose sweep
/// removes it where the process ends ahead of the rename.
fn stage_private_file(
    closure_root: &Path,
    bytes: &[u8],
    syncs: bool,
) -> Result<PathBuf, &'static str> {
    let temp = HarnessClosureStore::temp_name().map_err(|_| PRIVATE_FILE_TEMP_FAILED)?;
    let temp = closure_root.join(temp);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(&temp)
        .map_err(|_| PRIVATE_FILE_TEMP_FAILED)?;
    // `open` applies the umask to `mode`, and a launcher inherited umask that masks owner bits would leave a file no later invocation can open; `fchmod` through the descriptor restores the exact mode before promotion.
    let written = file
        .set_permissions(std::fs::Permissions::from_mode(0o600))
        .and_then(|()| file.write_all(bytes))
        .and_then(|()| if syncs { file.sync_all() } else { Ok(()) });
    if written.is_err() {
        let _ = std::fs::remove_file(temp);
        return Err(PRIVATE_FILE_WRITE_FAILED);
    }
    Ok(temp)
}

fn write_private_file(closure_root: &Path, name: &str, bytes: &[u8]) -> Result<(), &'static str> {
    promote_private_file(closure_root, name, bytes, true)?;
    let result = (|| {
        #[cfg(debug_assertions)]
        if std::env::var_os("EIDNARA_HOST_TEST_FAIL_SELECTION_FSYNC").is_some() {
            return Err("injected active selection fsync failure");
        }
        std::fs::File::open(closure_root)
            .and_then(|dir| dir.sync_all())
            .map_err(|_| PRIVATE_FILE_SYNC_FAILED)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(closure_root.join(name));
        let _ = std::fs::File::open(closure_root).and_then(|dir| dir.sync_all());
    }
    result
}

/// Removes the selection of a stopped daemon, and what joins had brought it.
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
    JoinedHarnesses::forget_all_but(None, closure_root);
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

fn unavailable_terminal(subreason: &str) -> BackendTerminal {
    BackendTerminal::Failed(BackendError {
        class: ErrorClass::Permanent,
        message: format!("harness_unavailable: {subreason}"),
        retry_after_secs: None,
        provider_code: None,
    })
}

type BuildBackend = dyn Fn(Option<&HarnessSnapshot>) -> Result<Arc<dyn LlmExecutionBackend>, &'static str>
    + Send
    + Sync;

/// Where the closure of a harness that a start brings later is named: this daemon's [`JoinedHarnesses`]. The daemon only
/// reads them; the start writes them under the lifecycle lock.
#[derive(Clone)]
struct SelectedHarness {
    harness: Harness,
    closure_root: PathBuf,
    /// The id of this daemon, once it has written its own selection.
    committed: Arc<OnceLock<u128>>,
}

impl SelectedHarness {
    /// The closure of the harness that a join has brought this daemon.
    fn digest(&self) -> Option<String> {
        let joined = JoinedHarnesses::of(*self.committed.get()?, &self.closure_root);
        match self.harness {
            Harness::OpenCode => joined.opencode,
            Harness::Pi => joined.pi,
        }
    }
}

/// A harness that the daemon started without. A start that joins later can bring it
/// ([`PreparedLauncherEnvelope::commit_joined_harness`]), so each question looks there until a closure of the
/// harness is named and opens. The backend built from it is kept, and a failure is not.
struct JoinedHarness {
    selected: SelectedHarness,
    /// Why the daemon started without the harness; the answer until a join brings it.
    absent: &'static str,
    build: Box<BuildBackend>,
    /// Whether a closure opens now. An opening that outlasts its question goes on, and the next question waits for it.
    opening: Mutex<bool>,
    opened: Condvar,
    /// How long a question waits for the opening of another one: the time that its caller gives it.
    patience: Duration,
    taken_in: OnceLock<Arc<dyn LlmExecutionBackend>>,
}

/// Ends an opening, however it ends, and wakes who waits for it.
struct Opening<'a>(&'a JoinedHarness);

impl Drop for Opening<'_> {
    fn drop(&mut self) {
        *self
            .0
            .opening
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = false;
        self.0.opened.notify_all();
    }
}

impl JoinedHarness {
    /// Reads and hashes files, so it runs off the runtime's workers. A question that has waited its time for another
    /// one's opening opens nothing, since nobody hears it.
    fn backend(&self) -> Result<Arc<dyn LlmExecutionBackend>, &'static str> {
        let asked = Instant::now();
        let opening = self.opening.lock().unwrap_or_else(PoisonError::into_inner);
        let (mut opening, _) = self
            .opened
            .wait_timeout_while(opening, self.patience, |opening| *opening)
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(backend) = self.taken_in.get() {
            return Ok(Arc::clone(backend));
        }
        if asked.elapsed() >= self.patience {
            return Err("closure_unverified");
        }
        *opening = true;
        drop(opening);
        let _opening = Opening(self);
        let manifest_sha256 = self.selected.digest().ok_or(self.absent)?;
        let backend = (self.build)(Some(&HarnessSnapshot::Ready { manifest_sha256 }))?;
        Ok(Arc::clone(self.taken_in.get_or_init(|| backend)))
    }
}

struct JoinedBackend(Arc<JoinedHarness>);

impl LlmExecutionBackend for JoinedBackend {
    fn execute(
        &self,
        request: BackendRequest,
        events: EventSink,
        cancel: CancellationToken,
    ) -> BackendFuture {
        if let Some(backend) = self.0.taken_in.get() {
            return backend.execute(request, events, cancel);
        }
        let joined = Arc::clone(&self.0);
        Box::pin(async move {
            // The bound of the availability question, with its answer where the opening outlasts it.
            let opening = tokio::time::timeout(
                AVAILABILITY_PROBE_BUDGET,
                tokio::task::spawn_blocking(move || joined.backend()),
            );
            let opened = tokio::select! {
                biased;
                () = cancel.cancelled() => Err("closure_unverified"),
                opened = opening => match opened {
                    Ok(Ok(opened)) => opened,
                    Ok(Err(_)) | Err(_) => Err("closure_unverified"),
                },
            };
            match opened {
                Ok(backend) => backend.execute(request, events, cancel).await,
                Err(subreason) => unavailable_terminal(subreason),
            }
        })
    }

    /// The question that takes the harness in answers from that opening, which hashed the closure.
    fn unavailable_reason(&self, harness: Harness) -> Option<&'static str> {
        match self.0.taken_in.get() {
            Some(backend) => backend.unavailable_reason(harness),
            None => self.0.backend().err(),
        }
    }

    fn standing_reason(&self, harness: Harness) -> Option<&'static str> {
        match self.0.taken_in.get() {
            Some(backend) => backend.standing_reason(harness),
            None => self.0.backend().err(),
        }
    }

    /// No edit class before the harness is taken in.
    fn context_capabilities(&self, harness: Harness) -> ContextCapabilities {
        self.0
            .taken_in
            .get()
            .map_or(ContextCapabilities::NONE, |backend| {
                backend.context_capabilities(harness)
            })
    }

    fn taken_in_capabilities(&self, harness: Harness) -> Option<ContextCapabilities> {
        let backend = self.0.taken_in.get()?;
        Some(backend.context_capabilities(harness))
    }

    /// A harness that a join has brought is there for the next question to take in. The question reads that one small
    /// file, opens no closure, and keeps nothing of this backend.
    fn missing_runner(&self, _harness: Harness) -> Option<RunnerQuestion> {
        if self.0.taken_in.get().is_some() {
            return None;
        }
        let (selected, absent) = (self.0.selected.clone(), self.0.absent);
        Some(Box::new(move || {
            selected.digest().is_none().then_some(absent)
        }))
    }
}

/// `<data dir>/<managed dir>/harness-closures`, the closure store root the lifecycle
/// launcher stages into and the daemon reads from.
pub fn closure_root(data_dir: &Path) -> PathBuf {
    data_dir
        .join(host_runtime::MANAGED_DIR_NAME)
        .join("harness-closures")
}

/// The host's one profile source owner. Startup re-admits the selected graph, and that
/// identity is the baseline every later refresh must match.
fn aws_dispatch(
    selector: &AwsProfileSource,
    state_root: &StateRoot,
    network: &Arc<NetworkSettings>,
) -> Result<AwsDispatch, &'static str> {
    let source = OwnerSource::from_selector(selector);
    let admitted =
        admit_owner_source(&source).map_err(|_| "aws profile source is not admissible")?;
    let refresh = aws_refresh(source, state_root, Arc::clone(network))?;
    let health = SourceHealthCell::new(SourceObservation::unknown(SourceKind::Profile));
    let owner = SourceOwner::new(refresh, SystemClock, admitted, health);
    Ok(AwsDispatch::new(owner, selector.region().to_owned()))
}

/// The refresh every credential demand runs. On Linux the helper executes `/proc/self/exe`, the image this daemon
/// runs, so removing or replacing the staged launcher's pathname after launch leaves the helper unchanged.
fn aws_refresh(
    source: OwnerSource,
    state_root: &StateRoot,
    network: Arc<NetworkSettings>,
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
        network,
    ))
}

/// What Pi's backend is given beside its closure, also where a later join brings that.
#[derive(Clone)]
struct PiSettings {
    bedrock: BedrockSettings,
    /// The backend writes here which models Pi does not have.
    refused_models: RefusedModels,
}

fn harness_backend(
    envelope: &StartupEnvelope,
    env: &EnvSnapshot,
    aws: Option<&AwsDispatch>,
    state_root: &StateRoot,
    refused_models: &RefusedModels,
    committed: &Arc<OnceLock<u128>>,
) -> Result<HarnessDispatchBackend, &'static str> {
    let closure_root = closure_root(&envelope.data_dir);
    let backend = |harness: Harness, snapshot: Option<&HarnessSnapshot>| {
        let build = {
            let (root, env, aws, state_root) = (
                closure_root.clone(),
                env.clone(),
                aws.cloned(),
                state_root.clone(),
            );
            let pi = PiSettings {
                bedrock: envelope.bedrock.clone(),
                refused_models: refused_models.clone(),
            };
            move |snapshot: Option<&HarnessSnapshot>| {
                open_backend(
                    harness,
                    snapshot,
                    &root,
                    &env,
                    aws.as_ref(),
                    &pi,
                    &state_root,
                )
            }
        };
        match build(snapshot) {
            Ok(backend) => Ok(backend),
            // A snapshot the launcher marked `Ready` that no longer validates here is a startup failure: publishing would advertise a harness the daemon cannot execute while the committed selection records it as ready. Only an explicitly `Unavailable` or absent snapshot leaves the harness to a later join.
            Err(reason) if matches!(snapshot, Some(HarnessSnapshot::Ready { .. })) => {
                log_line(&format_args!(
                    "ready {} harness closure refused: {reason}",
                    harness.as_str()
                ));
                Err("ready harness closure failed revalidation")
            }
            Err(reason) => {
                let joined: Arc<dyn LlmExecutionBackend> =
                    Arc::new(JoinedBackend(Arc::new(JoinedHarness {
                        selected: SelectedHarness {
                            harness,
                            closure_root: closure_root.clone(),
                            committed: Arc::clone(committed),
                        },
                        absent: reason,
                        build: Box::new(build),
                        opening: Mutex::new(false),
                        opened: Condvar::new(),
                        patience: AVAILABILITY_PROBE_BUDGET,
                        taken_in: OnceLock::new(),
                    })));
                Ok(joined)
            }
        }
    };
    Ok(HarnessDispatchBackend::new(
        backend(Harness::OpenCode, envelope.opencode.as_ref())?,
        backend(Harness::Pi, envelope.pi.as_ref())?,
    ))
}

/// Opens the closure `snapshot` names and builds the backend that runs `harness` from it.
fn open_backend(
    harness: Harness,
    snapshot: Option<&HarnessSnapshot>,
    closure_root: &Path,
    env: &EnvSnapshot,
    aws: Option<&AwsDispatch>,
    pi: &PiSettings,
    state_root: &StateRoot,
) -> Result<Arc<dyn LlmExecutionBackend>, &'static str> {
    let store = HarnessClosureStore::open(closure_root).ok();
    let closure = open_snapshot(snapshot, harness.as_str(), store.as_ref())?;
    let manifest = closure.manifest();
    let backend: Arc<dyn LlmExecutionBackend> = match harness {
        Harness::OpenCode => {
            let executable_node = manifest.executable.clone().ok_or("closure_incomplete")?;
            Arc::new(
                OpenCodeBackend::new(
                    OpenCodeRuntime {
                        closure,
                        executable_node,
                    },
                    env.clone(),
                    state_root.clone(),
                )
                .with_aws_source(aws.cloned()),
            )
        }
        Harness::Pi => {
            let (Some(interpreter_node), Some(entrypoint_node)) =
                (manifest.interpreter.clone(), manifest.entrypoint.clone())
            else {
                return Err("closure_incomplete");
            };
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
                .with_aws_source(aws.cloned())
                .with_bedrock(pi.bedrock.clone())
                .with_refused_models(pi.refused_models.clone()),
            )
        }
    };
    Ok(backend)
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
            log_line(&format_args!(
                "{harness} model calls run on {package} {version}, closure {manifest_sha256}"
            ));
            Ok(Arc::new(closure))
        }
    }
}

fn verifies_claims(envelope: &StartupEnvelope) -> bool {
    !envelope.credentials.is_empty() || envelope.aws_source.is_some()
}

fn model_execution_component(
    envelope: &StartupEnvelope,
    backend: Arc<dyn LlmExecutionBackend>,
    env: EnvSnapshot,
    state_root: StateRoot,
) -> ModelExecutionComponent {
    if !verifies_claims(envelope) {
        return ModelExecutionComponent::new(backend, state_root).without_credentials();
    }
    ModelExecutionComponent::new_with_credentials(
        backend,
        env,
        envelope.aws_source.clone(),
        state_root,
    )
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

/// The launcher writes the whole envelope and closes its end before the command's lifecycle work starts, so a read that has not ended after this long has a writer that holds its end open, or a process that stood still.
const LAUNCHER_ENVELOPE_READ: std::time::Duration = std::time::Duration::from_secs(5);

/// Separates an envelope the launcher wrote incorrectly from one the command could not read and from one that did not come in time, because the result of a `start` has a reason for each.
#[derive(Debug, PartialEq, Eq)]
pub enum LauncherEnvelopeError {
    /// The read had not ended when `LAUNCHER_ENVELOPE_READ` was over.
    TimedOut,
    /// The read failed, or its bytes exceeded the size bound, were not JSON, or carry an unknown schema.
    Unreadable(&'static str),
    /// The envelope decoded with the schema `LAUNCHER_ENVELOPE_SCHEMA` but failed `LauncherEnvelope::validate`; `subreason` is the contract's closed `harness_unavailable` id for it.
    Invalid {
        message: &'static str,
        subreason: &'static str,
    },
}

impl LauncherEnvelopeError {
    pub fn message(&self) -> &'static str {
        match self {
            Self::TimedOut => "launcher envelope read timed out",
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
/// I/O failure, input above `MAX_ENVELOPE_BYTES`, malformed JSON, or an unknown schema;
/// `TimedOut` covers a read that has not ended within `LAUNCHER_ENVELOPE_READ`;
/// `Invalid` covers an envelope of the schema `LAUNCHER_ENVELOPE_SCHEMA` that fails
/// `LauncherEnvelope::validate`. The read runs on a helper thread so a
/// writer that never closes its end cannot hold the command before it emits a result.
pub fn read_launcher_envelope() -> Result<LauncherEnvelope, LauncherEnvelopeError> {
    use LauncherEnvelopeError::{TimedOut, Unreadable};
    use std::sync::mpsc::RecvTimeoutError;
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
        Ok(Err(_)) | Err(RecvTimeoutError::Disconnected) => {
            return Err(Unreadable("launcher envelope read failed"));
        }
        Err(RecvTimeoutError::Timeout) => return Err(TimedOut),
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

fn local_embeddings_component(
    generation: &ValidatedGeneration,
    store: GenerationStore,
    deferred: bool,
) -> LocalEmbeddingsComponent {
    #[cfg(target_os = "macos")]
    {
        let _ = (generation, store, deferred);
        LocalEmbeddingsComponent::unsupported("local_embeddings_unsupported")
    }
    #[cfg(not(target_os = "macos"))]
    {
        let deferred_model = if deferred {
            let Some(model) = generation
                .manifest
                .files
                .iter()
                .find(|file| file.path == host_runtime::generation::DEFERRED_MODEL)
            else {
                return LocalEmbeddingsComponent::new(None);
            };
            Some(model.clone())
        } else {
            None
        };
        // A full check can leave a stamp too: the launcher just wrote it, or restart ignored it.
        let generation_check = host_runtime::local_embeddings::GenerationLoadCheck {
            generation: generation.digest.clone(),
            deferred_model,
            store,
        };
        local_embeddings_from_manifest(
            &generation.manifest.files,
            &generation.descriptor_root_path(),
            Some(generation_check),
        )
    }
}

#[cfg(not(target_os = "macos"))]
#[path = "payload_local_embeddings.rs"]
mod payload_local_embeddings;

/// A generation whose manifest lists neither the ORT library nor the bundle manifest ships no embedding model and
/// reports `unsupported`, as a platform without one does. One that lists a single one of the two is a broken payload:
/// `degraded`, which status and doctor surface. The generation
/// manifest carries `bundle_manifest.sha256` forward because it authenticates the bundle;
/// otherwise, a replaced bundle can remain self-consistent while serving different embeddings.
#[cfg(not(target_os = "macos"))]
fn local_embeddings_from_manifest(
    files: &[host_runtime::generation::ManifestFile],
    descriptor_root: &Path,
    generation_check: Option<host_runtime::local_embeddings::GenerationLoadCheck>,
) -> LocalEmbeddingsComponent {
    payload_local_embeddings::component(
        descriptor_root,
        |path| {
            files
                .iter()
                .find(|entry| entry.path == path)
                .map(|entry| entry.sha256.as_str())
        },
        generation_check,
    )
}

/// Writes one line of `serve` on standard error, the daemon's log, behind its time.
pub fn log_line(text: &impl std::fmt::Display) {
    let line = format!("eidnara-host serve: {text}");
    errln!("{}", host_runtime::dated_line(&line));
}

fn prepare_running_generation(
    store: GenerationStore,
    digest: &str,
    reuse_check: bool,
) -> Result<(ValidatedGeneration, LocalEmbeddingsComponent), &'static str> {
    // The child rechecks the stamp and generation itself. Only a hit defers the two embedding hashes to first use.
    let (generation, deferred) = match reuse_check
        .then(|| store.validate_checked_start(digest))
        .flatten()
    {
        Some(generation) => (generation, true),
        None => (
            store
                .validate_full_start(digest)
                .inspect_err(log_line)
                .map_err(|_| "staged generation failed revalidation")?,
            false,
        ),
    };
    let embeddings = local_embeddings_component(&generation, store, deferred);
    Ok((generation, embeddings))
}

/// Revalidates startup state and runs the fixed host profile until shutdown.
///
/// The Tokio runtime uses four worker threads. SIGTERM or SIGINT cancels the
/// host. Initialization, signal setup, and host failures return stable errors.
pub fn run() -> Result<(), &'static str> {
    daemon::panic_words::keep_words_out_of_the_log();
    daemon::process_memory::limit_c_heap_arenas();
    daemon::descriptor_table::reserve();
    let envelope = read_envelope()
        .inspect_err(log_line)
        .map_err(|_| "start hands it that envelope; run: eidnara-host start")?;
    let root = envelope.data_dir.clone();
    if let Some(person) = &envelope.person {
        can_serve(person, &root)
            .inspect_err(log_line)
            .map_err(|_| "the start names a person whom it cannot serve")?;
    }

    let store = GenerationStore::open_probe(Some(&root))
        .inspect_err(log_line)
        .map_err(|_| "generation store probe failed")?
        .ok_or("generation store is missing")?;
    let reuse_check =
        std::env::var_os(super::spawn::CHECKED_START_ENV).is_some_and(|value| value == "1");
    // Keep the descriptor behind the embedding lane's paths open through shutdown.
    let (_generation, local_embeddings) =
        prepare_running_generation(store, &envelope.payload_manifest_digest, reuse_check)?;

    let publication = host_runtime::runtime_dir_path(Some(&root))
        .map_err(|_| "runtime directory resolution failed")?
        .join(host_runtime::CONNECTION_FILE_NAME);
    let init = storage_init(&root)?;
    daemon::name_sqlite_temporary_directory(&root)
        .inspect_err(log_line)
        .map_err(|_| "SQLite temporary directory is unavailable")?;

    let mut network = envelope.network.clone();
    let certificates = network::take_certificates(&mut network, &closure_root(&root));
    let network = Arc::new(network);
    let env = EnvSnapshot::capture_from(
        envelope
            .credentials
            .iter()
            .map(|(name, value)| (OsString::from(name), OsString::from(value))),
    )
    .map_err(|_| "credential snapshot exceeds bounds")?
    .with_network(Arc::clone(&network));
    let model_execution_state =
        StateRoot::resolve(Some(&root)).map_err(|_| "model_execution state root is unavailable")?;
    let aws = envelope
        .aws_source
        .as_ref()
        .map(|selector| aws_dispatch(selector, &model_execution_state, &network))
        .transpose()?;
    let committed = Arc::new(OnceLock::new());
    let refused_models = RefusedModels::default();
    let backend: Arc<dyn LlmExecutionBackend> = Arc::new(harness_backend(
        &envelope,
        &env,
        aws.as_ref(),
        &model_execution_state,
        &refused_models,
        &committed,
    )?);
    let capability_source = Arc::new(daemon::context_capabilities::BackendDeclarations::new(
        &backend,
    ));
    let model_execution =
        model_execution_component(&envelope, backend, env.clone(), model_execution_state)
            .with_source_owner(aws.as_ref().map(|aws| aws.owner().clone()))
            .with_bedrock_endpoint(envelope.bedrock.endpoint.as_ref())
            .with_network(Arc::clone(&network));
    // The daemon commits its own harness selection when the host hands it the bearer key, before publication, so a launcher killed after publication cannot leave a daemon serving harnesses that no selection on disk records. The launcher's later commit rewrites the same content.
    let selection_root = closure_root(&root);
    let selection = HarnessSelection {
        opencode: ready_digest(envelope.opencode.as_ref()),
        pi: ready_digest(envelope.pi.as_ref()),
        aws_source: envelope.aws_source.clone(),
        ..HarnessSelection::default()
    };
    let selection_credentials = envelope.credentials.clone();
    let memory_reviewer_host = Arc::new(memory_reviewer_host(
        &envelope,
        model_execution.supervisor(),
    ));
    let commit_selection = selection_commit_hook(
        envelope.person.clone(),
        selection,
        selection_credentials,
        selection_root,
        Arc::clone(&memory_reviewer_host),
        committed,
    );
    // The host hands out the key once it holds the instance, and no route is served before.
    let on_instance =
        network::commit_ahead_of_copy(commit_selection, certificates, closure_root(&root));
    let handler = daemon::Handler::new_with_connection_file(Some(publication))
        .with_connection_key_hook(on_instance)
        .with_capability_source(capability_source)
        .with_source_health(model_execution.source_health())
        .with_refused_models(refused_models)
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
        person: envelope.person.clone(),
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
    // The first act reserved under the soft limit of that moment, 1,024 slots at the most. A limit raised here gets its
    // table here as well, with the runtime's threads still to start; one that stands finds the table grown.
    daemon::descriptor_table::reserve();
    if open_files.falls_short() {
        log_line(&open_files);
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
        let result = result.inspect_err(log_line);
        result.map_err(|_| "host runtime exited with an error")
    })
}

/// How long the end of the serving mode waits for the runtime's threads, such as one that removes the lifecycle record behind a failed shutdown. Blocking work that outlasts this is cut at the process's exit. A graceful shutdown has joined the tasks it tracks by then; a write whose request was cancelled can be outside them.
const RUNTIME_END: Duration = Duration::from_secs(1);

fn memory_reviewer_host(
    envelope: &StartupEnvelope,
    supervisor: Arc<host_runtime::model_execution::supervisor::Supervisor>,
) -> daemon::memory_reviewer::worker::MemoryReviewerHost {
    daemon::memory_reviewer::worker::MemoryReviewerHost {
        supervisor,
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
        names_bedrock_endpoint: envelope.bedrock.endpoint.is_some(),
    }
}

/// Runs `work` on `runtime` and ends the runtime within [`RUNTIME_END`]. Dropping the runtime would wait for every thread of its blocking pool, also for one that loads a route's open from files that do not answer.
fn run_to_end<T>(runtime: tokio::runtime::Runtime, work: impl Future<Output = T>) -> T {
    let ended = runtime.block_on(work);
    runtime.shutdown_timeout(RUNTIME_END);
    ended
}

#[cfg(test)]
mod tests {
    use super::*;
    use host_runtime::harness_closure::STALE_TEMP_AFTER;
    #[cfg(not(target_os = "macos"))]
    use host_runtime::local_embeddings::LocalEmbeddingsLimits;
    use host_runtime::model_execution::backend::{
        FinishReason, OPENCODE_CONTEXT_CAPABILITIES, SinkStatus,
    };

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

    /// A Linux generation with neither ORT nor the bundle manifest is a launcher alone, `unsupported`; one of the two
    /// alone is degraded, so a packaging regression surfaces in status and doctor.
    #[cfg(not(target_os = "macos"))]
    #[tokio::test]
    async fn local_embeddings_manifest_tells_a_launcher_alone_from_an_incomplete_payload() {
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
        for (files, disabled, state) in [
            (
                vec![file("payload/other")],
                "local_embeddings_unsupported",
                "unsupported",
            ),
            (
                vec![file("payload/ort/libonnxruntime.so")],
                "no bundle configured",
                "degraded",
            ),
            (
                vec![file("payload/model/gte-modernbert-base-f32/manifest.json")],
                "no bundle configured",
                "degraded",
            ),
        ] {
            let component = local_embeddings_from_manifest(&files, root, None);
            SecondaryComponent::initialize(&component)
                .await
                .expect("disabled lane initializes");
            assert!(matches!(
                component.status(),
                LocalEmbeddingsStatus::Disabled { reason } if reason == disabled
            ));
            let health = CompositeComponent::health(&component).await;
            assert_eq!(
                health.metrics.expect("metrics")["local_embeddings_state"],
                state
            );
        }
        let complete = local_embeddings_from_manifest(
            &[
                file("payload/ort/libonnxruntime.so"),
                file("payload/model/gte-modernbert-base-f32/manifest.json"),
            ],
            root,
            None,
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

    /// A first start leaves a new stamp; restart can leave an older one. Neither child skips
    /// its full check, but a later first-use refusal must still retire the stamp.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_full_child_forgets_its_stamp_when_first_use_refuses_an_asset() {
        use host_runtime::SecondaryComponent;
        use host_runtime::generation::{
            DEFERRED_MODEL, DEFERRED_ORT, EMBEDDING_BUNDLE, SourceSpec, StageMeta,
        };
        use host_runtime::lifecycle::LifecycleTransactionLock;
        use host_runtime::local_embeddings::LocalEmbeddingsStatus;

        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("host-runtime/tests/fixtures/local_embeddings-tiny");
        let bundle = Path::new(DEFERRED_MODEL).parent().unwrap();
        // Only the batch recommendation differs from the shared tiny fixture. The shipped lane
        // admits one item; the recommendation is not part of the embedding fingerprint.
        let mut manifest: serde_json::Value =
            serde_json::from_slice(&std::fs::read(fixture.join("manifest.json")).unwrap()).unwrap();
        let max_tokens = manifest["max_tokens"].as_u64().unwrap();
        manifest["recommended_batch"] =
            serde_json::json!({ "rows": 1, "token_budget": max_tokens });
        let single_row_manifest = serde_json::to_vec(&manifest).unwrap();
        for (restart, asset, mismatch) in [
            (false, DEFERRED_MODEL, "artifact hash mismatch: model.onnx"),
            (true, DEFERRED_ORT, "ONNX Runtime library hash mismatch"),
        ] {
            let root = tempfile::tempdir().unwrap();
            let tx = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
            let store = GenerationStore::open(Some(root.path())).unwrap();
            let source = |rel_path, source, executable| SourceSpec {
                rel_path,
                source,
                executable,
                expected_size: None,
                expected_sha256: None,
            };
            let mut files: Vec<_> = std::fs::read_dir(&fixture)
                .unwrap()
                .map(|entry| {
                    let entry = entry.unwrap();
                    source(
                        bundle.join(entry.file_name()).to_str().unwrap().to_owned(),
                        entry.path(),
                        false,
                    )
                })
                .collect();
            let manifest_path = root.path().join("single-row-manifest.json");
            std::fs::write(&manifest_path, &single_row_manifest).unwrap();
            files
                .iter_mut()
                .find(|file| file.rel_path == EMBEDDING_BUNDLE)
                .unwrap()
                .source = manifest_path;
            let stub = root.path().join("stub");
            std::fs::write(&stub, b"verified as fixture bytes, never executed").unwrap();
            files.push(source(DEFERRED_ORT.to_owned(), stub.clone(), false));
            files.push(source("payload/bin/eidnara-host".to_owned(), stub, true));
            let digest = store
                .stage_and_promote(
                    &files,
                    &StageMeta {
                        target: "linux-x64-gnu".into(),
                        release_contract_sha256: "a".repeat(64),
                        inputs_lock_sha256: "b".repeat(64),
                        source_payload_manifest_sha256: "c".repeat(64),
                    },
                    &BTreeSet::new(),
                )
                .unwrap();
            let stamp = store
                .root()
                .join("generation-checks")
                .join(format!("{digest}.v1"));
            assert!(!stamp.exists());
            let first =
                crate::resolved_launcher(&store, store.validate(&digest).unwrap(), &tx, true)
                    .unwrap();
            let recorded = std::fs::read(&stamp).expect("first start records a check");
            let launch = if restart {
                crate::resolved_launcher(&store, store.validate(&digest).unwrap(), &tx, false)
                    .unwrap()
            } else {
                first
            };
            let child_store = GenerationStore::open_probe(Some(root.path()))
                .unwrap()
                .unwrap();
            let (generation, lane) =
                prepare_running_generation(child_store, &digest, launch.reused_check).unwrap();
            assert!(
                !launch.reused_check && generation.has_full_start_check(),
                "restart={restart}"
            );
            assert_eq!(std::fs::read(&stamp).unwrap(), recorded);
            SecondaryComponent::initialize(&lane).await.unwrap();
            assert!(matches!(lane.status(), LocalEmbeddingsStatus::Idle));

            let path = generation.descriptor_root_path().join(asset);
            let mut changed = std::fs::read(&path).unwrap();
            changed[0] ^= 1;
            std::fs::write(&path, &changed).unwrap();
            lane.load_for_test().await;
            let status = lane.status();
            assert!(
                matches!(&status, LocalEmbeddingsStatus::Disabled { reason } if reason.contains(mismatch)),
                "{status:?}"
            );
            assert!(
                !stamp.exists(),
                "first-use failure must forget the stamp (restart={restart})"
            );
            assert_eq!(std::fs::read(path).unwrap(), changed);
            assert!(
                tx.is_exclusive(),
                "the load does not need the lifecycle lock"
            );
        }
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
            Box::new(move |key, _daemon| {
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
        handler.install_connection_key(key, [1; 16]);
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
        handler.install_connection_key([8u8; 32], [2; 16]);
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
    fn a_restart_requires_exact_prior_credentials() {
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
    }

    fn reviewer_host(
        credentials: &BTreeMap<String, String>,
    ) -> Arc<daemon::memory_reviewer::worker::MemoryReviewerHost> {
        reviewer_host_beside(credentials, serde_json::json!({}))
    }

    /// The reviewer's host of a start whose envelope holds `bedrock`.
    fn reviewer_host_beside(
        credentials: &BTreeMap<String, String>,
        bedrock: serde_json::Value,
    ) -> Arc<daemon::memory_reviewer::worker::MemoryReviewerHost> {
        let envelope = serde_json::from_value(serde_json::json!({
            "schema": 1,
            "data_dir": "/nonexistent",
            "payload_manifest_digest": "test",
            "credentials": credentials,
            "bedrock": bedrock,
        }))
        .expect("a startup envelope");
        let backend = joined_backend(Path::new("/nonexistent"), |_| Err("test"));
        let supervisor =
            host_runtime::model_execution::supervisor::Supervisor::new(Arc::new(backend));
        Arc::new(memory_reviewer_host(&envelope, Arc::new(supervisor)))
    }

    /// The reviewer's own connection dials Bedrock's public address, so its host says whether the start names another for the user's calls. HTTP/1.1 is no address.
    #[test]
    fn the_memory_reviewer_host_says_whether_the_start_names_a_bedrock_endpoint() {
        for (bedrock, names) in [
            (serde_json::json!({}), false),
            (serde_json::json!({"force_http1": true}), false),
            (
                serde_json::json!({"endpoint": "https://gateway.test/b"}),
                true,
            ),
        ] {
            let host = reviewer_host_beside(&BTreeMap::new(), bedrock.clone());
            assert_eq!(host.names_bedrock_endpoint, names, "{bedrock}");
        }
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
        let commit = |credentials: &BTreeMap<String, String>| {
            let host = reviewer_host(credentials);
            selection_commit_hook(
                None,
                HarnessSelection {
                    opencode: None,
                    pi: None,
                    credential_identities: BTreeMap::new(),
                    aws_source: None,
                },
                credentials.clone(),
                root.path().to_path_buf(),
                Arc::clone(&host),
                Arc::default(),
            )([19; 32], OWN_DAEMON)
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
        let memory_reviewer_host = reviewer_host(&credentials);
        assert!(memory_reviewer_host.credential_identities.get().is_none());
        let hook = selection_commit_hook(
            None,
            HarnessSelection {
                opencode: None,
                pi: None,
                credential_identities: BTreeMap::new(),
                aws_source: None,
            },
            credentials.clone(),
            root.path().to_path_buf(),
            Arc::clone(&memory_reviewer_host),
            Arc::default(),
        );
        hook([11; 32], OWN_DAEMON).expect("commit");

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

    /// A selection that cannot be written is told by its name, and any other private file by the operation alone.
    #[test]
    fn a_failed_write_names_the_selection_and_no_other_file() {
        let root = tempfile::tempdir().expect("root");
        let selection = HarnessSelection::default();
        let absent = root.path().join("absent");
        // A directory cannot be replaced by a file.
        std::fs::create_dir(root.path().join(ACTIVE_HARNESS_SELECTION)).expect("a directory");
        std::fs::create_dir(root.path().join("other")).expect("a directory");
        for (at, operation) in [
            (absent.as_path(), "temp creation failed"),
            (root.path(), "promotion failed"),
        ] {
            assert_eq!(
                write_selection(at, &selection),
                Err(format!("active harness selection {operation}").as_str())
            );
            assert_eq!(
                write_private_file(at, "other", b"{}"),
                Err(format!("private file {operation}").as_str())
            );
        }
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

        // A link is not followed: a stop removes it, a fresh start puts its own file in its place, and a start that joins
        // a running daemon refuses it. What it names stays as it is, also where that is not there.
        let target = root.path().join("target");
        std::fs::write(&target, b"{}").expect("the link's target");
        for target in [&target, &root.path().join("missing")] {
            let link = || {
                let _ = std::fs::remove_file(&path);
                std::os::unix::fs::symlink(target, &path).expect("a link at the name");
            };
            let before = std::fs::read(target).ok();
            link();
            assert!(matches!(
                read_selection_file(&closure_root),
                Ok(SelectionFile::Invalid)
            ));
            clear_selection_at(&closure_root).expect("a stop removes the link");
            assert!(std::fs::symlink_metadata(&path).is_err());
            link();
            let join = LauncherEnvelope::empty().prepare(
                data_dir.clone(),
                SelectionMode::Running {
                    daemon: OWN_DAEMON,
                    credential_identity_key: &[23; 32],
                    require_previous_credentials: false,
                    takes_harnesses: true,
                },
            );
            assert_eq!(join.err(), Some("active harness selection is invalid"));
            LauncherEnvelope::empty()
                .prepare(data_dir.clone(), SelectionMode::Fresh)
                .expect("a fresh start goes on");
            write_selection(&closure_root, &HarnessSelection::default()).expect("fresh commit");
            let metadata = std::fs::symlink_metadata(&path).expect("the selection");
            assert!(metadata.is_file());
            assert_eq!(metadata.permissions().mode() & 0o777, 0o600);
            assert_eq!(
                std::fs::read(target).ok(),
                before,
                "the target is untouched"
            );
        }

        // A directory cannot be replaced by the selector's `rename` commit, so it is an error rather than replaceable state.
        std::fs::remove_file(&path).expect("remove fixture");
        std::fs::create_dir(&path).expect("directory fixture");
        assert_eq!(
            read_selection_file(&closure_root).err(),
            Some("active harness selection is a directory")
        );
        let envelope = LauncherEnvelope {
            person: None,
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: None,
            bedrock: BedrockSettings::default(),
            network: Default::default(),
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
        let is_stale = || {
            let mut validator = ClosureValidator::new(Some(&store));
            let state = read_selection(&closure_root, &mut validator).expect("the selection reads");
            matches!(state, SelectionState::Stale)
        };
        assert!(is_stale(), "no copy of it");

        // Behind an update that names a release no more, its copy is still there and whole.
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
                "the {harness} copy is whole"
            );
            let is_pi = harness == "pi";
            let selection = HarnessSelection {
                opencode: (!is_pi).then(|| digest.clone()),
                pi: is_pi.then(|| digest.clone()),
                credential_identities: BTreeMap::new(),
                aws_source: None,
            };
            write_selection(&closure_root, &selection).expect("write the selection");
            assert!(
                is_stale(),
                "a whole {harness} copy that this build does not name"
            );
        }
    }

    fn profile(name: &str, config_file: &str) -> AwsProfileSource {
        serde_json::from_value(serde_json::json!({
            "kind": "profile", "profile": name, "region": "us-east-1",
            "config_file": config_file, "credentials_file": "/home/u/.aws/credentials",
            "sso_cache_root": "/home/u/.aws/sso/cache",
        }))
        .expect("selector")
    }

    /// The serve envelope can be longer than the launcher's, so the launcher measures it again.
    #[test]
    fn network_settings_that_do_not_fit_the_serve_envelope_are_left_out_by_name() {
        let variables = BTreeMap::from([("NO_PROXY".to_owned(), "x".repeat(4_096))]);
        let network = NetworkSettings {
            variables,
            extra_ca_file: Some(PathBuf::from("/data/extra-ca.pem")),
            ..NetworkSettings::default()
        };
        let named = network.without_room();
        assert!(named.validate().is_ok() && named.left_out.len() == 2);
        let with_key = |length: usize, network: &NetworkSettings| StartupEnvelope {
            person: None,
            schema: STARTUP_ENVELOPE_SCHEMA,
            data_dir: PathBuf::from("/data"),
            payload_manifest_digest: "cd".repeat(32),
            opencode: None,
            pi: None,
            credentials: BTreeMap::from([("OPENAI_API_KEY".to_owned(), "k".repeat(length))]),
            aws_source: None,
            bedrock: BedrockSettings::default(),
            network: network.clone(),
        };
        let size = |envelope: &StartupEnvelope| serde_json::to_vec(envelope).unwrap().len();
        // The longest key beside which `added` still fits.
        let longest = |added| MAX_ENVELOPE_BYTES - size(&with_key(0, added));
        for (length, expected) in [
            (longest(&network), &network),
            (longest(&network) + 1, &named),
            (longest(&named), &named),
            (longest(&named) + 1, &NetworkSettings::default()),
        ] {
            let mut envelope = with_key(length, &network);
            envelope.fit_network();
            assert!(envelope.network == *expected, "{length}");
            assert!(size(&envelope) <= MAX_ENVELOPE_BYTES, "{length}");
        }
    }

    #[test]
    fn maximum_size_bypass_lists_fit_both_hops_or_are_left_out_by_name() {
        let root = tempfile::tempdir().expect("data root");
        let network = NetworkSettings {
            variables: BTreeMap::from([
                ("NO_PROXY".to_owned(), "é".repeat(8_192)),
                ("no_proxy".to_owned(), "x".repeat(16_384)),
                (
                    "HTTPS_PROXY".to_owned(),
                    "http://one.proxy.invalid:3128".to_owned(),
                ),
                (
                    "http_proxy".to_owned(),
                    "http://two.proxy.invalid:3128".to_owned(),
                ),
            ]),
            extra_ca_file: Some(PathBuf::from("/fixtures/extra-ca.pem")),
            ..NetworkSettings::default()
        };
        let with_padding = |length: usize| LauncherEnvelope {
            credentials: BTreeMap::from([
                (
                    "OPENAI_API_KEY".to_owned(),
                    "a".repeat(CREDENTIAL_VALUE_CAP_BYTES),
                ),
                ("ANTHROPIC_API_KEY".to_owned(), "b".repeat(length)),
            ]),
            network: network.clone(),
            ..LauncherEnvelope::empty()
        };
        let to_serve = |launcher: LauncherEnvelope| {
            launcher
                .prepare(root.path().to_path_buf(), SelectionMode::Fresh)
                .expect("prepare a fresh launch")
                .to_startup("cd".repeat(32))
        };
        // Keep each credential within its own bound while crossing the combined envelope ceiling.
        let launcher_room =
            MAX_ENVELOPE_BYTES - serde_json::to_vec(&with_padding(1)).unwrap().len() + 1;
        let serve_room = MAX_ENVELOPE_BYTES
            - serde_json::to_vec(&to_serve(with_padding(1)))
                .unwrap()
                .len()
            + 1;
        assert!(
            0 < serve_room
                && serve_room < launcher_room
                && launcher_room <= CREDENTIAL_VALUE_CAP_BYTES
        );
        let omitted = network.without_room();
        assert_eq!(omitted.left_out.len(), 5);
        for (length, expected) in [(serve_room, &network), (launcher_room, &omitted)] {
            let input = serde_json::to_vec(&with_padding(length)).unwrap();
            if length == launcher_room {
                assert_eq!(input.len(), MAX_ENVELOPE_BYTES);
            } else {
                assert!(input.len() < MAX_ENVELOPE_BYTES);
            }
            let launcher: LauncherEnvelope = serde_json::from_slice(&input).unwrap();
            assert_eq!(launcher.validate(), Ok(()));
            let mut serve = to_serve(launcher);
            let bytes_before_fit = serde_json::to_vec(&serve).unwrap().len();
            if length == serve_room {
                assert_eq!(bytes_before_fit, MAX_ENVELOPE_BYTES);
            } else {
                assert!(bytes_before_fit > MAX_ENVELOPE_BYTES);
            }
            serve.fit_network();
            let output = serde_json::to_vec(&serve).unwrap();
            assert!(output.len() <= MAX_ENVELOPE_BYTES);
            let received: StartupEnvelope = serde_json::from_slice(&output).unwrap();
            assert_eq!(received.validate(), Ok(()));
            assert_eq!(&received.network, expected);
        }
    }

    #[test]
    fn both_native_hops_refuse_conflicts_null_and_prior_schemas() {
        let source = profile("corp", "/home/u/.aws/config");
        let conflicting = BTreeMap::from([("AWS_ACCESS_KEY_ID".to_owned(), "AKIA".to_owned())]);
        let launcher = |schema, credentials: BTreeMap<String, String>| LauncherEnvelope {
            person: None,
            schema,
            opencode: None,
            pi: None,
            credentials,
            aws_source: Some(source.clone()),
            bedrock: BedrockSettings::default(),
            network: Default::default(),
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
            person: None,
            schema,
            data_dir: PathBuf::from("/data"),
            payload_manifest_digest: "cd".repeat(32),
            opencode: None,
            pi: None,
            credentials,
            aws_source,
            bedrock: BedrockSettings::default(),
            network: Default::default(),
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

    /// What a launcher takes about Bedrock, a daemon takes from it in the same words.
    #[test]
    fn both_native_hops_carry_the_closed_bedrock_member() {
        let hops = |bedrock: serde_json::Value| {
            let launcher = serde_json::from_value::<LauncherEnvelope>(
                serde_json::json!({"schema": 2, "bedrock": bedrock}),
            );
            let startup = serde_json::from_value::<StartupEnvelope>(serde_json::json!({
                "schema": STARTUP_ENVELOPE_SCHEMA, "data_dir": "/data",
                "payload_manifest_digest": "cd".repeat(32), "bedrock": bedrock,
            }));
            (launcher.ok(), startup.ok())
        };
        let given = serde_json::json!({"endpoint": "https://gw.corp/v1", "force_http1": true});
        let (Some(launcher), Some(startup)) = hops(given.clone()) else {
            panic!("a hop refused {given}");
        };
        assert_eq!(serde_json::to_value(&launcher).unwrap()["bedrock"], given);
        assert_eq!(serde_json::to_value(&startup).unwrap()["bedrock"], given);
        for refused in [
            serde_json::Value::Null,
            serde_json::json!({"endpoint": ""}),
            serde_json::json!({"force_http1": "1"}),
            serde_json::json!({"skip_auth": true}),
        ] {
            assert!(matches!(hops(refused.clone()), (None, None)), "{refused}");
        }
        let bare = serde_json::to_value(LauncherEnvelope::empty()).unwrap();
        assert!(bare.get("bedrock").is_none());
    }

    #[test]
    fn a_restart_refuses_a_different_source() {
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

    /// A person of the user `uid` with a door below `at`, whom a daemon of another user than that serves. The homes count
    /// as sealed.
    #[cfg(feature = "test-support")]
    fn person(at: &Path, uid: u32, home: &str) -> Person {
        let door = at.join("door").join("run");
        std::fs::create_dir_all(&door).expect("the door");
        for folder in [door.parent().unwrap(), &door] {
            std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        Person {
            uid,
            door,
            homes: vec![home.into()],
            operator: Some(4_000_000),
        }
    }

    /// An administrator who means a person and writes nobody gets no daemon that serves nobody.
    #[test]
    #[cfg(feature = "test-support")]
    fn a_person_goes_through_both_hops_whole_or_is_refused() {
        let root = tempfile::tempdir().expect("data root");
        let ann = person(root.path(), 7_001, "/home/ann");
        let schema = LAUNCHER_ENVELOPE_SCHEMA;
        let launcher = |person: serde_json::Value| {
            let mut envelope = serde_json::json!({ "schema": schema });
            envelope["person"] = person;
            serde_json::from_value::<LauncherEnvelope>(envelope)
        };
        let whole = serde_json::to_value(&ann).unwrap();
        let mut envelope = launcher(whole.clone()).expect("a person");
        envelope.person.as_mut().unwrap().operator = ann.operator;
        let startup = envelope
            .prepare(root.path().join("data"), SelectionMode::Fresh)
            .expect("a start")
            .to_startup("cd".repeat(32));
        let startup = serde_json::to_value(&startup).unwrap();
        assert_eq!(startup["person"], whole);

        let mut short = whole.clone();
        short.as_object_mut().unwrap().remove("homes");
        let mut more = whole;
        more["name"] = "ann".into();
        for bad in [serde_json::Value::Null, short, more] {
            assert!(launcher(bad.clone()).is_err(), "{bad}");
            let mut serve = startup.clone();
            serve["person"] = bad.clone();
            assert!(
                serde_json::from_value::<StartupEnvelope>(serve).is_err(),
                "{bad}"
            );
        }
        let mut nobody = startup;
        nobody.as_object_mut().unwrap().remove("person");
        let nobody = serde_json::from_value::<StartupEnvelope>(nobody).expect("no person");
        assert_eq!(nobody.person, None);
    }

    /// A data root is one person's for good. One that a daemon without a person wrote in has the memory of somebody whom
    /// nothing there names.
    #[test]
    #[cfg(feature = "test-support")]
    fn a_data_root_with_the_memory_of_another_account_serves_nobody_else() {
        let root = tempfile::tempdir().expect("data root");
        let data = root.path().join("data");
        let (ann, bob) = (
            person(root.path(), 7_001, "/home/ann"),
            person(root.path(), 7_002, "/home/bob"),
        );
        assert_eq!(can_serve(&ann, &data), Ok(()));
        let store = data.join("eidnara").join("context").join("store.db");
        std::fs::create_dir_all(store.parent().unwrap()).unwrap();
        std::fs::write(&store, "rows").unwrap();
        let refused = can_serve(&ann, &data).expect_err("rows of nobody that is named");
        assert!(
            refused.contains("the memory of another account"),
            "{refused}"
        );

        let closure_root = closure_root(&data);
        drop(HarnessClosureStore::open(&closure_root).expect("closure root"));
        keep_person(&closure_root, &ann).expect("the first start");
        assert_eq!(can_serve(&ann, &data), Ok(()));
        let moved = person(root.path(), 7_001, "/srv/ann");
        assert_eq!(
            can_serve(&moved, &data),
            Ok(()),
            "other folders of the same person"
        );
        assert!(can_serve(&bob, &data).is_err());
        std::fs::write(closure_root.join(SERVED_PERSON), "ann").unwrap();
        assert!(can_serve(&ann, &data).is_err(), "a file that names nobody");
    }

    /// Each pair of whom the running daemon serves and whom a command names, by what the command would do about it.
    #[test]
    #[cfg(feature = "test-support")]
    fn a_running_daemon_of_another_person_is_neither_joined_nor_replaced_without_a_word() {
        let root = tempfile::tempdir().expect("data root");
        let data = root.path().join("data");
        let closure_root = closure_root(&data);
        drop(HarnessClosureStore::open(&closure_root).expect("closure root"));
        let ann = person(root.path(), 7_001, "/home/ann");
        let moved = person(root.path(), 7_001, "/srv/ann");
        let bob = person(root.path(), 7_002, "/home/bob");
        let mut shut = ann.clone();
        shut.door = root.path().join("absent");
        // As the daemon writes it: without what the test alone puts in.
        keep_person(&closure_root, &ann).expect("the daemon's own file");
        let plain = |person: &Person| {
            let whole = serde_json::to_value(person).unwrap();
            serde_json::from_value::<Person>(whole).unwrap()
        };
        let judged = |person: Option<&Person>, key: [u8; 32], restarts| {
            let envelope = LauncherEnvelope {
                // A join compares and looks at nothing else. A restart looks at the machine.
                person: person.map(|person| {
                    if restarts {
                        person.clone()
                    } else {
                        plain(person)
                    }
                }),
                ..LauncherEnvelope::empty()
            };
            let mode = SelectionMode::Running {
                daemon: OWN_DAEMON,
                credential_identity_key: &key,
                require_previous_credentials: restarts,
                takes_harnesses: false,
            };
            envelope.judge_person(&data, &mode).is_ok()
        };
        let (keyless, keyed) = (NO_KEY, [3; 32]);
        for (named, key, joins, restarts) in [
            (None, keyless, true, false),
            (Some(&ann), keyless, true, true),
            (Some(&moved), keyless, false, true),
            (Some(&bob), keyless, false, false),
            (Some(&shut), keyless, false, false),
            (None, keyed, true, true),
            (Some(&ann), keyed, false, true),
        ] {
            let case = format!("{named:?}, key {}", key[0]);
            assert_eq!(judged(named, key, false), joins, "a join of {case}");
            assert_eq!(judged(named, key, true), restarts, "a restart for {case}");
        }
    }

    #[test]
    fn an_inadmissible_profile_refuses_prepare_before_any_selection() {
        let root = tempfile::tempdir().expect("data root");
        let missing = root.path().join("missing").join("config");
        let envelope = LauncherEnvelope {
            person: None,
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: Some(profile("corp", missing.to_str().expect("utf-8"))),
            bedrock: BedrockSettings::default(),
            network: Default::default(),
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
            person: None,
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: Some(profile("corp", missing.to_str().expect("utf-8"))),
            bedrock: BedrockSettings::default(),
            network: Default::default(),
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
                        daemon: OWN_DAEMON,
                        credential_identity_key: &[3; 32],
                        require_previous_credentials: true,
                        takes_harnesses: false,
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
            person: None,
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: Some(source.clone()),
            bedrock: BedrockSettings::default(),
            network: Default::default(),
        };
        let mode = |require_previous_credentials| SelectionMode::Running {
            daemon: OWN_DAEMON,
            credential_identity_key: &[3; 32],
            require_previous_credentials,
            takes_harnesses: true,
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

    /// A backend that a taken-in closure stands for. `damaged` is the reason its own availability check answers.
    #[derive(Default)]
    struct TakenIn {
        damaged: Option<&'static str>,
    }

    impl LlmExecutionBackend for TakenIn {
        fn execute(
            &self,
            _request: BackendRequest,
            _events: EventSink,
            _cancel: CancellationToken,
        ) -> BackendFuture {
            Box::pin(async {
                BackendTerminal::Completed {
                    finish_reason: FinishReason::Completed,
                }
            })
        }

        fn unavailable_reason(&self, _harness: Harness) -> Option<&'static str> {
            self.damaged
        }

        /// No call has found the damage yet.
        fn standing_reason(&self, _harness: Harness) -> Option<&'static str> {
            None
        }

        fn context_capabilities(&self, _harness: Harness) -> ContextCapabilities {
            OPENCODE_CONTEXT_CAPABILITIES
        }
    }

    /// Where the daemon with the id in `committed` looks for the OpenCode that it lacks.
    fn selected_by(
        closure_root: &Path,
        committed: impl Into<Arc<OnceLock<u128>>>,
    ) -> SelectedHarness {
        SelectedHarness {
            harness: Harness::OpenCode,
            closure_root: closure_root.to_path_buf(),
            committed: committed.into(),
        }
    }

    /// OpenCode as a running daemon holds it that started without one.
    fn joined_harness(
        closure_root: &Path,
        build: impl Fn(Option<&HarnessSnapshot>) -> Result<Arc<dyn LlmExecutionBackend>, &'static str>
        + Send
        + Sync
        + 'static,
    ) -> JoinedHarness {
        JoinedHarness {
            selected: selected_by(closure_root, OnceLock::from(OWN_DAEMON)),
            absent: "descriptor_absent",
            build: Box::new(build),
            opening: Mutex::new(false),
            opened: Condvar::new(),
            patience: AVAILABILITY_PROBE_BUDGET,
            taken_in: OnceLock::new(),
        }
    }

    fn joined_backend(
        closure_root: &Path,
        build: impl Fn(Option<&HarnessSnapshot>) -> Result<Arc<dyn LlmExecutionBackend>, &'static str>
        + Send
        + Sync
        + 'static,
    ) -> JoinedBackend {
        JoinedBackend(Arc::new(joined_harness(closure_root, build)))
    }

    fn private_root() -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("closure root");
        std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700))
            .expect("closure root mode");
        root
    }

    /// The daemon of these tests.
    const OWN_DAEMON: u128 = 0x5e1f;

    /// Writes down what joins have brought `daemon`.
    fn bring(closure_root: &Path, daemon: u128, opencode: Option<&str>, pi: Option<&str>) {
        let joined = JoinedHarnesses {
            opencode: opencode.map(str::to_owned),
            pi: pi.map(str::to_owned),
        };
        let bytes = serde_json::to_vec(&joined).expect("JSON");
        let name = JoinedHarnesses::file_name(daemon);
        promote_private_file(closure_root, &name, &bytes, false).expect("a join");
    }

    fn selection_of(opencode: Option<&str>, pi: Option<&str>) -> HarnessSelection {
        HarnessSelection {
            opencode: opencode.map(str::to_owned),
            pi: pi.map(str::to_owned),
            ..HarnessSelection::default()
        }
    }

    fn run_on(backend: &JoinedBackend, cancel: &CancellationToken) -> BackendFuture {
        backend.execute(
            BackendRequest {
                prompt: "fold".to_owned(),
                system: None,
                provider: "anthropic".to_owned(),
                model: "claude".to_owned(),
                max_output_tokens: 64,
                harness: Harness::OpenCode,
                session: "session".to_owned(),
                run_id: "run".to_owned(),
            },
            EventSink::new(Arc::new(|_| SinkStatus::Accepted)),
            cancel.clone(),
        )
    }

    /// The message a run failed with, or `None` for one that completed.
    fn failure(terminal: BackendTerminal) -> Option<String> {
        match terminal {
            BackendTerminal::Completed { .. } => None,
            BackendTerminal::Failed(error) => Some(error.message),
            other => panic!("neither completed nor failed: {other:?}"),
        }
    }

    /// The daemon looks at each question for a harness it lacks whether a join has brought it. No file, a damaged file, and
    /// one with the other harness alone all read as absent and open nothing. A closure that does not open is
    /// asked for again. One that opens is kept, and later questions are its backend's.
    #[test]
    fn a_harness_the_daemon_lacks_is_taken_in_once_a_join_selects_it() {
        let root = private_root();
        let builds = Arc::new(Mutex::new(Vec::new()));
        let backend = joined_backend(root.path(), {
            let builds = Arc::clone(&builds);
            move |snapshot| {
                let mut builds = builds.lock().expect("builds");
                builds.push(ready_digest(snapshot));
                if builds.len() == 1 {
                    return Err("closure_incomplete");
                }
                Ok(Arc::new(TakenIn {
                    damaged: Some("argument_variant_invalid"),
                }))
            }
        });
        let ask = || backend.unavailable_reason(Harness::OpenCode);
        let classes = || backend.context_capabilities(Harness::OpenCode);
        let missing = || {
            let ask = backend.missing_runner(Harness::OpenCode)?;
            ask()
        };

        assert_eq!(ask(), Some("descriptor_absent"), "no join");
        assert_eq!(missing(), Some("descriptor_absent"));
        let path = root.path().join(JoinedHarnesses::file_name(OWN_DAEMON));
        std::fs::write(&path, b"{\"opencode\":").expect("a damaged file");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).expect("its mode");
        assert_eq!(ask(), Some("descriptor_absent"), "a damaged file");
        assert_eq!(missing(), Some("descriptor_absent"));
        std::fs::remove_file(&path).expect("remove the damaged file");
        std::fs::create_dir(&path).expect("a directory in its place");
        assert_eq!(ask(), Some("descriptor_absent"), "an unreadable file");
        assert_eq!(missing(), Some("descriptor_absent"));
        std::fs::remove_dir(&path).expect("remove the directory");
        let (own, other) = ("a".repeat(64), "b".repeat(64));
        bring(root.path(), OWN_DAEMON, None, Some(&other));
        assert_eq!(ask(), Some("descriptor_absent"), "the other harness alone");
        assert_eq!(missing(), Some("descriptor_absent"));
        assert!(builds.lock().expect("builds").is_empty());
        assert_eq!(classes(), ContextCapabilities::NONE);

        bring(root.path(), OWN_DAEMON, Some(&own), Some(&other));
        assert_eq!(
            missing(),
            None,
            "the answer to a route that opens behind the join"
        );
        assert!(
            builds.lock().expect("builds").is_empty(),
            "it opened nothing"
        );
        assert_eq!(ask(), Some("closure_incomplete"), "it does not open");
        assert_eq!(classes(), ContextCapabilities::NONE);
        assert_eq!(ask(), None, "it opens at the next question");
        assert_eq!(classes(), OPENCODE_CONTEXT_CAPABILITIES);
        // The host asks through its dispatch, which keeps one harness's answer from the other's.
        let dispatch = HarnessDispatchBackend::new(
            Arc::new(JoinedBackend(Arc::clone(&backend.0))),
            Arc::new(TakenIn::default()),
        );
        assert_eq!(
            [Harness::OpenCode, Harness::Pi].map(|harness| dispatch.taken_in_capabilities(harness)),
            [Some(OPENCODE_CONTEXT_CAPABILITIES), None],
            "Pi was there from the start"
        );
        assert_eq!(
            *builds.lock().expect("builds"),
            [Some(own.clone()), Some(own)]
        );

        std::fs::remove_file(&path).expect("remove the file");
        assert_eq!(missing(), None, "the kept backend is a runner");
        assert_eq!(
            ask(),
            Some("argument_variant_invalid"),
            "the kept backend answers"
        );
        assert_eq!(
            dispatch.standing_reason(Harness::OpenCode),
            None,
            "the health asks the kept backend for less"
        );
        assert_eq!(builds.lock().expect("builds").len(), 2);
    }

    /// A harness that an earlier daemon's selection names, or that a join brought that daemon, is not looked for, by a
    /// question or by a run, and each harness keeps the reason of the start. Behind the commit of its own selection a
    /// join of this daemon is seen.
    #[tokio::test]
    async fn the_selection_of_an_earlier_daemon_brings_no_harness() {
        let root = private_root();
        let state_root = StateRoot::resolve(Some(root.path())).expect("state root");
        let qualified = |harness: &str| {
            let (_, digest, _) = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES
                .iter()
                .find(|(name, _, _)| *name == harness)
                .expect("qualified closure");
            *digest
        };
        // Neither digest has a tree, so a question that reads the file answers `closure_incomplete`.
        let named = [Some(qualified("opencode")), Some(qualified("pi"))];
        let selection_root = closure_root(root.path());
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&selection_root)
            .expect("closure root");
        write_selection(&selection_root, &selection_of(named[0], named[1]))
            .expect("the earlier daemon's selection");
        bring(&selection_root, OWN_DAEMON + 1, named[0], named[1]);
        let envelope = StartupEnvelope {
            person: None,
            schema: STARTUP_ENVELOPE_SCHEMA,
            data_dir: root.path().to_path_buf(),
            payload_manifest_digest: "a".repeat(64),
            opencode: None,
            pi: Some(HarnessSnapshot::Unavailable {
                reason: HarnessUnavailableReason::ArgumentVariantInvalid,
            }),
            credentials: BTreeMap::new(),
            aws_source: None,
            bedrock: BedrockSettings::default(),
            network: Default::default(),
        };
        let env = EnvSnapshot::capture_from(Vec::new()).expect("empty snapshot");
        let written = Arc::new(OnceLock::new());
        let backend: Arc<dyn LlmExecutionBackend> = Arc::new(
            harness_backend(
                &envelope,
                &env,
                None,
                &state_root,
                &RefusedModels::default(),
                &written,
            )
            .expect("backends"),
        );
        let ask =
            || [Harness::OpenCode, Harness::Pi].map(|harness| backend.unavailable_reason(harness));
        let of_the_start = [Some("descriptor_absent"), Some("argument_variant_invalid")];
        assert_eq!(ask(), of_the_start);

        // The same of a closure that would open.
        let harness = JoinedHarness {
            selected: selected_by(&selection_root, Arc::clone(&written)),
            ..joined_harness(&selection_root, |_| Ok(Arc::new(TakenIn::default())))
        };
        let openable = JoinedBackend(Arc::new(harness));
        let cancel = CancellationToken::new();
        assert_eq!(
            openable.unavailable_reason(Harness::OpenCode),
            Some("descriptor_absent")
        );
        assert_eq!(
            openable
                .missing_runner(Harness::OpenCode)
                .and_then(|ask| ask()),
            Some("descriptor_absent")
        );
        assert_eq!(
            failure(run_on(&openable, &cancel).await).as_deref(),
            Some("harness_unavailable: descriptor_absent")
        );

        let commit = |selection_root: &Path| {
            let none = BTreeMap::new();
            selection_commit_hook(
                None,
                HarnessSelection::default(),
                none.clone(),
                selection_root.to_path_buf(),
                reviewer_host(&none),
                Arc::clone(&written),
            )([19; 32], OWN_DAEMON)
        };
        commit(&selection_root).expect("the daemon's own selection");
        assert_eq!(ask(), of_the_start, "its own selection names neither");
        bring(&selection_root, OWN_DAEMON, named[0], named[1]);
        assert_eq!(ask(), [Some("closure_incomplete"); 2]);
        let ask = openable
            .missing_runner(Harness::OpenCode)
            .expect("a harness that is not taken in yet");
        assert_eq!(ask(), None);
        assert_eq!(openable.unavailable_reason(Harness::OpenCode), None);
    }

    /// A start that ends between the write and the rename leaves its file behind. The sweep of the closure store, which each
    /// start runs, removes it once it is old, and leaves a young one and the selection.
    #[test]
    fn the_sweep_of_the_store_removes_an_old_file_that_an_interrupted_write_left() {
        let root = private_root();
        write_selection(root.path(), &HarnessSelection::default()).expect("the selection");
        let entries = || -> BTreeSet<OsString> {
            std::fs::read_dir(root.path())
                .expect("closure root")
                .map(|entry| entry.expect("entry").file_name())
                .collect()
        };
        let before = entries();
        std::fs::create_dir(root.path().join("taken")).expect("a directory at a name");
        promote_private_file(root.path(), "taken", b"{}", true)
            .expect_err("no file takes its place");
        std::fs::remove_dir(root.path().join("taken")).expect("the directory goes");
        assert_eq!(entries(), before, "a write that fails leaves nothing");

        let [old, young] = [(); 2].map(|()| {
            stage_private_file(root.path(), b"{}", true)
                .expect("a write that ends ahead of its rename")
        });
        let long_ago = std::time::SystemTime::now() - 2 * STALE_TEMP_AFTER;
        std::fs::File::options()
            .write(true)
            .open(&old)
            .and_then(|file| file.set_modified(long_ago))
            .expect("an old file");
        let store = HarnessClosureStore::open(root.path()).expect("closure store");
        store.prune(&BTreeSet::new()).expect("the sweep");
        assert!(!old.exists());
        assert!(young.exists());
        assert!(root.path().join(ACTIVE_HARNESS_SELECTION).exists());
    }

    /// A start writes the selection for the daemon that it began. Where another one has published by then, it writes
    /// none, and the other's own stays.
    #[test]
    fn a_start_writes_no_selection_for_a_daemon_that_it_did_not_begin() {
        let root = private_root();
        let publication = root.path().join("connection.json");
        let info = host_runtime::ConnectionInfo {
            setup_socket: "/run/setup.sock".to_owned(),
            key: vec![7; host_runtime::KEY_LEN],
            daemon_id: OWN_DAEMON.to_be_bytes(),
            pid: std::process::id(),
            daemon_ver: daemon::release_contract::DAEMON_VERSION.to_owned(),
            wire_digest: Some(host_runtime::wire_digest().to_owned()),
        };
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&publication)
            .and_then(|mut file| file.write_all(&serde_json::to_vec(&info).expect("JSON")))
            .expect("the publication");
        let closure_root = root.path().join("harness-closures");
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&closure_root)
            .expect("closure root");
        let start = PreparedLauncherEnvelope {
            person: None,
            data_dir: root.path().to_path_buf(),
            closure_root: closure_root.clone(),
            selection: HarnessSelection::default(),
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            bedrock: BedrockSettings::default(),
            network: Default::default(),
            changed: false,
            joined: None,
            left_out: None,
        };
        for started in [None, Some(OWN_DAEMON + 1)] {
            start
                .commit_selection(&publication, started)
                .expect("nothing to write");
            assert!(matches!(
                read_selection_file(&closure_root),
                Ok(SelectionFile::Absent)
            ));
        }
        start
            .commit_selection(&publication, Some(OWN_DAEMON))
            .expect("the daemon that it began");
        assert!(matches!(
            read_selection_file(&closure_root),
            Ok(SelectionFile::Valid(_))
        ));
    }

    /// A start can replace the selection, and a join the file of the joined harnesses, between its open and its read. The
    /// file that is open is whole and says what the other one was, so a harness that both name is found. A file with a
    /// second name is still none.
    #[test]
    fn a_selection_replaced_behind_its_open_is_read() {
        let root = private_root();
        let path = root.path().join(ACTIVE_HARNESS_SELECTION);
        let (own, other) = ("a".repeat(64), "b".repeat(64));
        let before = selection_of(Some(&own), None);
        write_selection(root.path(), &before).expect("the running selection");
        let file = std::fs::File::open(&path).expect("the open");
        write_selection(root.path(), &selection_of(Some(&own), Some(&other)))
            .expect("the next one");
        match read_open_selection(&file, root.path()) {
            Ok(SelectionFile::Valid(selection)) => assert_eq!(selection, before),
            other => panic!("not read as a selection: {other:?}"),
        }
        std::fs::hard_link(&path, root.path().join("second")).expect("a second name");
        assert!(matches!(
            read_selection_file(root.path()),
            Ok(SelectionFile::Invalid)
        ));
    }

    /// A run that no question went ahead of takes the harness in itself, or fails with the reason of the question.
    #[tokio::test]
    async fn a_run_takes_the_joined_harness_in_or_names_why_not() {
        let root = private_root();
        let cancel = CancellationToken::new();
        let backend = joined_backend(root.path(), |_| Ok(Arc::new(TakenIn::default())));
        assert_eq!(
            failure(run_on(&backend, &cancel).await).as_deref(),
            Some("harness_unavailable: descriptor_absent")
        );
        bring(root.path(), OWN_DAEMON, Some(&"a".repeat(64)), None);
        assert_eq!(failure(run_on(&backend, &cancel).await), None);
    }

    /// An opening that outlasts its run goes on and serves the next question, which starts no second one. A cancelled
    /// run does not wait for it.
    #[tokio::test(start_paused = true)]
    async fn an_opening_that_outlasts_its_question_serves_the_next_one() {
        let root = private_root();
        bring(root.path(), OWN_DAEMON, Some(&"a".repeat(64)), None);
        let (opens, mut opened) = tokio::sync::mpsc::unbounded_channel();
        let (release, held) = std::sync::mpsc::channel::<()>();
        let held = Mutex::new(held);
        let backend = joined_backend(root.path(), move |_| {
            opens.send(()).expect("the test counts openings");
            held.lock().expect("held").recv().expect("the release");
            Ok(Arc::new(TakenIn::default()))
        });
        let unverified = Some("harness_unavailable: closure_unverified".to_owned());

        let cancel = CancellationToken::new();
        let (cancelled, ()) = tokio::join!(run_on(&backend, &cancel), async {
            opened.recv().await.expect("the closure opens");
            cancel.cancel();
        });
        assert_eq!(failure(cancelled), unverified);

        let cancel = CancellationToken::new();
        let (outlasted, ()) = tokio::join!(run_on(&backend, &cancel), async {
            tokio::time::advance(AVAILABILITY_PROBE_BUDGET + std::time::Duration::from_millis(1))
                .await;
        });
        assert_eq!(failure(outlasted), unverified);

        release.send(()).expect("the opening still runs");
        // A second opening would find no release and fail the test.
        drop(release);
        assert_eq!(backend.unavailable_reason(Harness::OpenCode), None);
        assert!(opened.try_recv().is_err(), "one opening served all three");
    }

    /// Questions that wait for one stalled opening leave the pool's slots when their time is over. With more of them than
    /// the pool has slots, the other harness still answers and the health stays ready. When the opening fails behind
    /// them, none of them opens the closure again; a new question does.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn questions_that_outwait_an_opening_hold_no_slot_and_open_nothing() {
        use host_runtime::CompositeComponent;
        let root = private_root();
        bring(root.path(), OWN_DAEMON, Some(&"a".repeat(64)), None);
        let (opens, mut opened) = tokio::sync::mpsc::unbounded_channel();
        let (release, held) = std::sync::mpsc::channel::<Result<(), &'static str>>();
        let held = Mutex::new(held);
        let harness = JoinedHarness {
            patience: Duration::from_millis(500),
            ..joined_harness(root.path(), move |_| {
                opens.send(()).expect("the test counts openings");
                held.lock().expect("held").recv().expect("the release")?;
                Ok(Arc::new(TakenIn::default()))
            })
        };
        let harness = Arc::new(harness);
        let ask = || {
            let backend = JoinedBackend(Arc::clone(&harness));
            tokio::task::spawn_blocking(move || backend.unavailable_reason(Harness::OpenCode))
        };
        let stalled = ask();
        opened.recv().await.expect("the closure opens");

        let component = Arc::new(ModelExecutionComponent::new(
            Arc::new(HarnessDispatchBackend::new(
                Arc::new(JoinedBackend(Arc::clone(&harness))),
                Arc::new(TakenIn::default()),
            )),
            StateRoot::resolve(Some(root.path())).expect("state root"),
        ));
        let mut asked = tokio::task::JoinSet::new();
        for _ in 0..40 {
            let component = Arc::clone(&component);
            asked.spawn(async move { component.health().await });
        }
        while let Some(report) = asked.join_next().await {
            assert_eq!(
                report.expect("a report").metrics.expect("metrics")["model_execution_state"],
                "ready",
                "Pi runs"
            );
        }

        release
            .send(Err("closure_incomplete"))
            .expect("the opening still runs");
        assert_eq!(
            stalled.await.expect("an answer"),
            Some("closure_incomplete")
        );
        assert!(opened.try_recv().is_err(), "nobody opened it again");
        release.send(Ok(())).expect("the harness is not taken in");
        assert_eq!(ask().await.expect("an answer"), None);
        assert!(opened.try_recv().is_ok(), "a new question opens it");
    }

    /// A daemon that was started without a credential can hold a runner, and still serves no model call. Neither it nor one
    /// with a key takes the claim of a session whose harness calls the provider elsewhere for a key like its own.
    #[tokio::test]
    async fn a_daemon_without_a_credential_reports_no_harness_as_ready() {
        use host_runtime::CompositeComponent;
        let root = private_root();
        for (key, state) in [(None, "unavailable"), (Some("owner-secret"), "ready")] {
            let credentials: BTreeMap<String, String> = key
                .map(|key| ("OPENAI_API_KEY".to_owned(), key.to_owned()))
                .into_iter()
                .collect();
            let row = |(name, value): (&String, &String)| (name.into(), value.into());
            let component = model_execution_component(
                &StartupEnvelope {
                    person: None,
                    schema: STARTUP_ENVELOPE_SCHEMA,
                    data_dir: root.path().to_path_buf(),
                    payload_manifest_digest: "cd".repeat(32),
                    opencode: None,
                    pi: None,
                    credentials: credentials.clone(),
                    bedrock: BedrockSettings::default(),
                    network: Default::default(),
                    aws_source: None,
                },
                Arc::new(TakenIn::default()),
                EnvSnapshot::capture_from(credentials.iter().map(row)).expect("snapshot"),
                StateRoot::resolve(Some(root.path())).expect("state root"),
            );
            let metrics = component.health().await.metrics.expect("metrics");
            assert_eq!(metrics["model_execution_state"], state, "{key:?}");
            component.install_connection_key([7; 32], [0; 16]);
            let moved = host_runtime::RouteIdentity {
                project_root: root.path().to_path_buf(),
                harness: "pi".to_owned(),
                session: "moved".to_owned(),
                principal: None,
                consumer_module_id: None,
                consumer_launch_nonce: None,
                consumer_capabilities: Vec::new(),
                admission_facts: None,
                credential_fingerprints: [("openai".to_owned(), "0".repeat(64))].into(),
                provider_addresses: Default::default(),
            };
            let found = component.route_differences(&moved).expect("compared");
            let words = (found.credentials["openai"], found.addresses["openai"]);
            let expected = (
                host_runtime::CredentialDifference::Differs,
                host_runtime::AddressDifference::AbsentOnRoute,
            );
            assert_eq!(words, expected, "{key:?}");
        }
    }

    /// A waiter can wake at the end of its time to an opening that has just failed. It opens nothing then either.
    #[test]
    fn a_question_whose_time_is_over_opens_nothing() {
        let root = private_root();
        bring(root.path(), OWN_DAEMON, Some(&"a".repeat(64)), None);
        let harness = JoinedHarness {
            patience: Duration::ZERO,
            ..joined_harness(root.path(), |_| panic!("nobody hears the answer"))
        };
        assert_eq!(harness.backend().err(), Some("closure_unverified"));
    }

    /// A join writes down what it brings where a harness more is the whole difference to what the daemon has.
    #[test]
    fn a_join_adds_a_harness_and_changes_nothing_else() {
        let identity =
            |digit: &str| BTreeMap::from([("OPENAI_API_KEY".to_owned(), digit.repeat(64))]);
        let previous = HarnessSelection {
            credential_identities: identity("1"),
            ..selection_of(None, Some("pi"))
        };
        let both = HarnessSelection {
            opencode: Some("opencode".to_owned()),
            ..previous.clone()
        };
        assert!(adds_only_harnesses(&previous, &both));
        for (what, next) in [
            ("nothing new", previous.clone()),
            (
                "another release of the held harness",
                HarnessSelection {
                    pi: Some("another pi".to_owned()),
                    ..both.clone()
                },
            ),
            (
                "other credentials",
                HarnessSelection {
                    credential_identities: identity("2"),
                    ..both.clone()
                },
            ),
            (
                "another AWS source",
                HarnessSelection {
                    aws_source: Some(profile("corp", "/home/user/.aws/config")),
                    ..both.clone()
                },
            ),
            (
                "the held harness gone",
                HarnessSelection {
                    pi: None,
                    ..both.clone()
                },
            ),
        ] {
            assert!(!adds_only_harnesses(&previous, &next), "{what}");
        }
    }

    /// What joins have brought a daemon stands in a file of that daemon, beside the selection of its start and not in it.
    /// Another daemon reads none of it, also where the join comes late and that one has the root by then. The next start
    /// removes the files of daemons that are gone, a stop removes all, and nothing else of the store goes.
    #[test]
    fn what_a_join_brings_one_daemon_is_seen_by_no_other() {
        const SUCCESSOR: u128 = OWN_DAEMON + 1;
        let root = private_root();
        let selection = root.path().join(ACTIVE_HARNESS_SELECTION);
        write_selection(root.path(), &selection_of(None, Some("pi"))).expect("the selection");
        let before = std::fs::read(&selection).expect("the selection");
        let brought = JoinedHarnesses {
            opencode: Some("a".repeat(64)),
            pi: None,
        };
        let join = |joined, closure_root: &Path| {
            PreparedLauncherEnvelope {
                person: None,
                data_dir: root.path().to_path_buf(),
                closure_root: closure_root.to_path_buf(),
                selection: selection_of(None, Some("pi")),
                opencode: None,
                pi: None,
                credentials: BTreeMap::new(),
                bedrock: BedrockSettings::default(),
                network: Default::default(),
                changed: false,
                joined,
                left_out: Some(HARNESS_INPUTS_DIFFER),
            }
            .commit_joined_harness(OWN_DAEMON)
        };
        let names = || -> BTreeSet<String> {
            std::fs::read_dir(root.path())
                .expect("closure root")
                .map(|entry| {
                    entry
                        .expect("entry")
                        .file_name()
                        .into_string()
                        .expect("a name")
                })
                .collect()
        };
        let alone = names();
        assert_eq!(join(None, root.path()), Some(HARNESS_INPUTS_DIFFER));
        assert_eq!(names(), alone, "a start that brings none writes nothing");
        assert_eq!(
            join(Some(brought.clone()), &root.path().join("gone")),
            Some(HARNESS_COPY_UNWRITABLE)
        );
        assert_eq!(join(Some(brought.clone()), root.path()), None);
        assert_eq!(names().len(), 2, "one file more");
        assert_eq!(std::fs::read(&selection).expect("the selection"), before);
        assert_eq!(JoinedHarnesses::of(OWN_DAEMON, root.path()), brought);
        let none = JoinedHarnesses::default();
        let asked_by = |daemon: u128| selected_by(root.path(), OnceLock::from(daemon)).digest();
        assert_eq!(asked_by(OWN_DAEMON), brought.opencode);
        assert_eq!(asked_by(SUCCESSOR), None, "the harness of another daemon");

        let lookalike = root.path().join("joined-harnesses-notes.json");
        std::fs::write(&lookalike, b"{}").expect("a file of the user's");
        bring(root.path(), SUCCESSOR, None, Some("pi"));
        JoinedHarnesses::forget_all_but(Some(SUCCESSOR), root.path());
        assert_eq!(JoinedHarnesses::of(OWN_DAEMON, root.path()), none);
        assert_ne!(JoinedHarnesses::of(SUCCESSOR, root.path()), none);
        clear_selection_at(root.path()).expect("a stop");
        assert_eq!(
            names(),
            BTreeSet::from(["joined-harnesses-notes.json".to_owned()])
        );
    }

    /// The next join and a restart go by the selection of the start and what joins have brought since. A closure that this
    /// build does not qualify is not theirs to use, and its copy stays while its daemon runs, since that can be of
    /// another build. A restart leaves one out whose copy is damaged, and a join one whose copy is gone.
    #[test]
    fn a_later_start_reads_what_joins_have_brought() {
        let digest_of = |harness: &str| {
            let mut closures = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES.iter();
            let (_, digest, _) = closures
                .find(|(name, _, _)| *name == harness)
                .expect("closure");
            (*digest).to_owned()
        };
        let (opencode, pi) = (digest_of("opencode"), digest_of("pi"));
        let started = selection_of(None, Some(&pi));
        let copies = private_root();
        let joined = |opencode: &str| JoinedHarnesses {
            opencode: Some(opencode.to_owned()),
            pi: Some("b".repeat(64)),
        };
        let held = |joined: &JoinedHarnesses, is_join| {
            let mut validator = ClosureValidator::new(None);
            validator.trusts_committed = is_join;
            with_joined(&started, joined, copies.path(), &mut validator)
        };
        assert_eq!(held(&joined(&opencode), true), started, "the copy is gone");
        for digest in [opencode.clone(), "a".repeat(64)] {
            std::fs::create_dir(copies.path().join(digest)).expect("a copy");
        }
        let both = selection_of(Some(&opencode), Some(&pi));
        assert_eq!(held(&joined(&opencode), true), both);
        assert_eq!(
            held(&joined(&"a".repeat(64)), true),
            started,
            "not qualified"
        );
        assert_eq!(
            held(&joined(&opencode), false),
            started,
            "no copy that is whole"
        );

        let data = tempfile::tempdir().expect("data root");
        let closure_root = closure_root(data.path());
        HarnessClosureStore::open(&closure_root).expect("closure store");
        write_selection(&closure_root, &HarnessSelection::default()).expect("the selection");
        let copy = closure_root.join("c".repeat(64));
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&copy)
            .expect("another build's copy");
        bring(&closure_root, OWN_DAEMON, Some(&"c".repeat(64)), None);
        let start = |mode| {
            let prepared = LauncherEnvelope::empty().prepare(data.path().to_path_buf(), mode);
            assert!(!prepared.expect("the start goes on").changed);
        };
        for is_restart in [false, true] {
            start(SelectionMode::Running {
                daemon: OWN_DAEMON,
                credential_identity_key: &[23; 32],
                require_previous_credentials: is_restart,
                takes_harnesses: true,
            });
            assert!(copy.is_dir(), "its daemon runs, restart: {is_restart}");
        }
        start(SelectionMode::Fresh);
        assert!(!copy.exists());
        assert_eq!(
            JoinedHarnesses::of(OWN_DAEMON, &closure_root),
            JoinedHarnesses::default()
        );
    }

    /// A join that brings a harness it cannot copy stands without it and keeps the committed selection, also for a
    /// session with other credentials and for one that names a digest alone. A restart, and a join that finds no
    /// committed selection, refuse the same candidates.
    #[test]
    fn a_join_stands_without_a_harness_it_cannot_copy() {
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
            person: None,
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: Some(candidate("opencode")),
            pi: Some(candidate("pi")),
            credentials: credentials.clone(),
            aws_source: None,
            bedrock: BedrockSettings::default(),
            network: Default::default(),
        };
        let mode = |require_previous_credentials| SelectionMode::Running {
            daemon: OWN_DAEMON,
            credential_identity_key: &key,
            require_previous_credentials,
            takes_harnesses: true,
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
            .expect("a join stands without both harnesses");
        assert!(!joined.changed);
        assert_eq!(joined.selection, running);
        assert!(joined.joined.is_none(), "nothing to commit");
        assert!(joined.opencode.is_none() && joined.pi.is_none());
        assert!(
            closure_trees().is_empty(),
            "a copy that fails leaves no tree"
        );
        assert_eq!(joined.left_out, None, "the install is at fault");

        // Each session joins, and the daemon keeps what it has. One that lacks a credential of the daemon tries no copy, and
        // neither does one of another build. A copy that is tried leaves its trace in the time of the store's directory.
        let corp = Some(profile("corp", "/home/user/.aws/config"));
        let by_profile = HarnessSelection {
            aws_source: corp.clone(),
            ..HarnessSelection::default()
        };
        let other_corp = Some(profile("other", "/home/user/.aws/config"));
        let none = BTreeMap::new();
        let shown = |name: &str, key: &str| BTreeMap::from([(name.to_owned(), key.to_owned())]);
        let another_key = shown("OPENAI_API_KEY", "other-secret");
        let another_provider = shown("ANTHROPIC_API_KEY", "other-secret");
        let one_key_more: BTreeMap<_, _> = credentials
            .clone()
            .into_iter()
            .chain(another_provider.clone())
            .collect();
        let differ = Some(HARNESS_CREDENTIALS_DIFFER);
        for (selection, shown, aws_source, takes_harnesses, left_out) in [
            (&running, &none, None, true, differ),
            (&running, &another_key, None, true, differ),
            (&running, &another_provider, None, true, differ),
            (&running, &one_key_more, None, true, None),
            (&running, &credentials, corp.clone(), true, None),
            (&by_profile, &none, None, true, differ),
            (&by_profile, &none, other_corp, true, differ),
            (&by_profile, &none, corp.clone(), true, None),
            (&HarnessSelection::default(), &none, None, true, None),
            (&running, &credentials, None, true, None),
            (
                &running,
                &credentials,
                None,
                false,
                Some(HARNESS_INPUTS_DIFFER),
            ),
        ] {
            write_selection(&closure_root, selection).expect("running selection");
            let directory = std::fs::File::open(&closure_root).expect("closure root");
            let long_ago = std::time::UNIX_EPOCH + Duration::from_secs(1);
            directory.set_modified(long_ago).expect("an early time");
            let joined = LauncherEnvelope {
                aws_source,
                ..envelope(shown)
            }
            .prepare(
                data_dir.clone(),
                SelectionMode::Running {
                    daemon: OWN_DAEMON,
                    credential_identity_key: &key,
                    require_previous_credentials: false,
                    takes_harnesses,
                },
            )
            .expect("the session joins");
            assert_eq!(joined.left_out, left_out);
            assert!(!joined.changed && joined.joined.is_none());
            assert_eq!(&joined.selection, selection);
            let modified = directory
                .metadata()
                .and_then(|metadata| metadata.modified());
            let tried = modified.expect("the store's time") != long_ago;
            assert_eq!(tried, left_out.is_none(), "{left_out:?}");
        }
        write_selection(&closure_root, &running).expect("running selection");
        // An install without the pinned files asks for a copy from before, and the store has none.
        let mut alone = envelope(&credentials);
        for candidate in [&mut alone.opencode, &mut alone.pi].into_iter().flatten() {
            candidate.source_roots.clear();
        }
        let joined = alone
            .prepare(data_dir.clone(), mode(false))
            .expect("a session that names a digest alone joins");
        assert!(!joined.changed && joined.joined.is_none());
        assert_eq!(joined.selection, running);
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

    /// The committed selection names qualified closures that are gone from disk. A join keeps the selection, with and
    /// without candidates for the same closures, and copies nothing. A restart refuses the selection, and so does a
    /// join where this build does not qualify the closure.
    #[test]
    fn a_join_does_not_read_the_selected_closures_and_a_restart_does() {
        let root = tempfile::tempdir().expect("data root");
        let data_dir = root.path().to_path_buf();
        let closure_root = closure_root(&data_dir);
        // Creates the closure root, and is overwritten below.
        plant_stale_selection(&closure_root);
        let qualified = |harness: &str| {
            let (_, digest, _) = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES
                .iter()
                .find(|(name, _, _)| *name == harness)
                .expect("qualified closure");
            (*digest).to_owned()
        };
        let candidate = |harness: &str| HarnessCandidate {
            manifest_sha256: qualified(harness),
            source_roots: BTreeMap::from([("runtime".to_owned(), data_dir.clone())]),
        };
        let envelope = |supplied: bool| LauncherEnvelope {
            opencode: supplied.then(|| candidate("opencode")),
            pi: supplied.then(|| candidate("pi")),
            ..LauncherEnvelope::empty()
        };
        let mode = |require_previous_credentials| SelectionMode::Running {
            daemon: OWN_DAEMON,
            credential_identity_key: &[7; 32],
            require_previous_credentials,
            takes_harnesses: false,
        };
        assert_eq!(
            envelope(false).prepare(data_dir.clone(), mode(false)).err(),
            Some("active harness selection is stale"),
            "a join refuses a closure that this build does not qualify"
        );

        let running = HarnessSelection {
            opencode: Some(qualified("opencode")),
            pi: Some(qualified("pi")),
            ..HarnessSelection::default()
        };
        write_selection(&closure_root, &running).expect("running selection");
        for supplied in [false, true] {
            let joined = envelope(supplied)
                .prepare(data_dir.clone(), mode(false))
                .expect("a join does not read the selected closures");
            assert!(!joined.changed);
            assert_eq!(joined.selection, running);
            assert!(!closure_root.join(qualified("opencode")).exists());
            assert_eq!(
                envelope(supplied)
                    .prepare(data_dir.clone(), mode(true))
                    .err(),
                Some("active harness selection is stale"),
                "a restart reads the closures that the next daemon would run"
            );
        }
    }

    #[test]
    fn fresh_prepare_ignores_a_stale_selection_and_running_prepare_refuses_it() {
        let root = tempfile::tempdir().expect("data root");
        let data_dir = root.path().to_path_buf();
        let closure_root = closure_root(&data_dir);
        plant_stale_selection(&closure_root);

        let envelope = || LauncherEnvelope {
            person: None,
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: None,
            bedrock: BedrockSettings::default(),
            network: Default::default(),
        };
        let prepared = envelope()
            .prepare(data_dir.clone(), SelectionMode::Fresh)
            .expect("fresh start ignores a stale selection");
        assert!(!prepared.changed);
        match envelope().prepare(
            data_dir,
            SelectionMode::Running {
                daemon: OWN_DAEMON,
                credential_identity_key: &[12; 32],
                require_previous_credentials: true,
                takes_harnesses: false,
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
            person: None,
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: None,
            bedrock: BedrockSettings::default(),
            network: Default::default(),
        };
        for mode in [
            SelectionMode::Fresh,
            SelectionMode::Running {
                daemon: OWN_DAEMON,
                credential_identity_key: &[12; 32],
                require_previous_credentials: false,
                takes_harnesses: false,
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

    /// A join that may bring no harness, against a selection that holds one, keeps the candidate for that harness
    /// and withholds the other's, in both directions. The prune, protecting what `prepare` protects, keeps the retained
    /// copy of the withheld digest and removes an unrelated tree.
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
                false,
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
                true,
                true,
            );
            assert!(
                opencode.is_some() && pi.is_some(),
                "a join that may bring a harness takes the one that the selection lacks"
            );
            let (opencode, pi, _) = join_candidates(
                Some(offer(opencode_offer)),
                Some(offer(pi_offer)),
                &previous,
                true,
                false,
                true,
            );
            assert!(
                opencode.is_some() && pi.is_some(),
                "a restart withholds nothing that has files"
            );

            // A session of another qualified release of the selected harness joins the daemon as it is.
            for brings in [false, true] {
                let other = Some(offer(&unrelated));
                let (opencode, pi) = if selected == "opencode" {
                    (other, None)
                } else {
                    (None, other)
                };
                let (opencode, pi, protected) =
                    join_candidates(opencode, pi, &previous, true, true, brings);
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
    }

    /// A session whose install does not hold the pinned files names a digest alone. It counts where no daemon runs, and
    /// where a join may bring the daemon a harness that it lacks. Every other join and a restart go on with what the
    /// selection has, whether that is the same copy, another one or none.
    #[test]
    fn a_digest_without_files_changes_no_harness_of_a_daemon_that_runs() {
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
            for (running, joining, brings) in [
                (true, true, false),
                (true, true, true),
                (true, false, false),
                (true, false, true),
                (false, false, false),
            ] {
                let (opencode, pi, named) = join_candidates(
                    Some(alone()),
                    Some(alone()),
                    &previous,
                    running,
                    joining,
                    brings,
                );
                let case =
                    format!("{held:?}, running {running}, joining {joining}, brings {brings}");
                let counts = !running || (joining && brings && held.is_none());
                assert_eq!(opencode.is_some(), counts, "{case}");
                assert_eq!(pi.is_some(), counts, "{case}");
                assert!(named.contains(&digest), "the prune keeps its copy: {case}");
            }
        }
    }

    /// A session names a digest alone, and its join may fill the empty slot. The store holds a whole tree under a digest
    /// that this build does not pin, then one under the pinned digest whose program is not the pinned one, then none.
    /// Each join is admitted, and the slot stays empty, which is what the answer to the session's route goes by.
    #[test]
    fn a_join_fills_no_slot_by_a_digest_that_is_not_pinned_or_whose_copy_does_not_check() {
        let root = tempfile::tempdir().expect("data root");
        let data_dir = root.path().to_path_buf();
        let closure_root = closure_root(&data_dir);
        let store = HarnessClosureStore::open(&closure_root).expect("closure store");
        let running = selection_of(None, None);
        write_selection(&closure_root, &running).expect("running selection");
        let join = |digest: &str, case: &str| {
            let envelope = LauncherEnvelope {
                person: None,
                schema: LAUNCHER_ENVELOPE_SCHEMA,
                opencode: Some(HarnessCandidate {
                    manifest_sha256: digest.to_owned(),
                    source_roots: BTreeMap::new(),
                }),
                pi: None,
                credentials: BTreeMap::new(),
                aws_source: None,
                bedrock: BedrockSettings::default(),
                network: Default::default(),
            };
            let mode = SelectionMode::Running {
                daemon: OWN_DAEMON,
                credential_identity_key: &[23; 32],
                require_previous_credentials: false,
                takes_harnesses: true,
            };
            let joined = envelope
                .prepare(data_dir.clone(), mode)
                .unwrap_or_else(|reason| panic!("{case}: the join is refused: {reason}"));
            assert!(!joined.changed && joined.joined.is_none(), "{case}");
            assert_eq!(joined.selection, running, "{case}");
        };

        let mut other = executable_closure_candidate(&root.path().join("source"));
        other.manifest.argument_variant = "run_prompt".to_owned();
        let other = store
            .materialize(&other, &BTreeSet::new())
            .expect("closure materializes");
        join(other.digest(), "a digest that is not pinned");
        assert!(store.validate(other.digest()).is_ok(), "its tree is whole");

        let &(_, pinned, manifest) = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES
            .iter()
            .find(|(harness, _, _)| *harness == "opencode")
            .expect("a qualified OpenCode closure");
        let manifest: ClosureManifest = serde_json::from_str(manifest).expect("manifest");
        let canonical = serde_json::to_value(&manifest).expect("manifest value");
        let tree = closure_root.join(pinned);
        let program = tree.join("files").join(&manifest.nodes[0].path);
        let programs = program.parent().expect("the directory of the program");
        std::fs::create_dir_all(programs).expect("the tree of the pinned digest");
        std::fs::write(
            tree.join("manifest.json"),
            serde_json::to_vec_pretty(&canonical).expect("manifest bytes"),
        )
        .expect("the pinned manifest");
        std::fs::write(&program, b"another program").expect("another program");
        for (path, mode) in [
            (tree.clone(), 0o700),
            (tree.join("files"), 0o700),
            (programs.to_path_buf(), 0o700),
            (tree.join("manifest.json"), 0o600),
            (program.clone(), 0o700),
        ] {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("mode");
        }
        assert_eq!(
            store
                .validate(pinned)
                .expect_err("another program")
                .detail(),
            "closure node size diverges from manifest"
        );
        join(pinned, "a copy that does not check");
        std::fs::remove_dir_all(&tree).expect("remove the copy");
        join(pinned, "no copy");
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

    /// Hands the role the words to panic with, so that it reads them at run time.
    const PANIC_WORDS: &str = "EIDNARA_HOST_TEST_PANIC_WORDS";

    /// The serving process names the place of a panic and none of its words, from its first step on. The next one reads
    /// the envelope, and there is none here.
    #[test]
    fn a_panic_in_the_serving_process_is_logged_by_its_place_alone() {
        let role = std::process::Command::new(std::env::current_exe().expect("test binary"))
            .args([
                "--exact",
                "--ignored",
                "--nocapture",
                "serve::tests::panic_role",
            ])
            .env(PANIC_WORDS, "a rule that somebody typed")
            .stdin(std::process::Stdio::null())
            .output()
            .expect("the role runs");
        let stdout = String::from_utf8_lossy(&role.stdout);
        let stderr = String::from_utf8_lossy(&role.stderr);
        assert!(
            role.status.success() && stdout.contains("1 passed"),
            "the role failed: {stdout} {stderr}"
        );
        assert!(
            stderr.contains(concat!("daemon: panicked at ", file!(), ":")),
            "{stderr}"
        );
        assert!(!stderr.contains("somebody typed"), "{stderr}");
    }

    /// The role of `a_panic_in_the_serving_process_is_logged_by_its_place_alone`.
    #[test]
    #[ignore = "a child role that its parent test starts"]
    fn panic_role() {
        let words = std::env::var(PANIC_WORDS).expect("the parent test names the words");
        assert!(run().is_err(), "there is no envelope");
        let ended: std::thread::Result<()> = std::thread::spawn(move || panic!("{words}")).join();
        assert!(ended.is_err());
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

        let startup =
            aws_refresh(source.clone(), &state, Arc::default()).expect("the startup refresh");
        // A refresh that executes the launcher pathname is the positive control for the replacement's marker.
        let by_pathname = TransactionRefresh::new(
            source,
            launcher.clone(),
            state.clone(),
            HelperLimits::default(),
            None,
            Arc::default(),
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
            person: None,
            schema: LAUNCHER_ENVELOPE_SCHEMA,
            opencode: None,
            pi: None,
            credentials: BTreeMap::new(),
            aws_source: None,
            bedrock: BedrockSettings::default(),
            network: Default::default(),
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

    /// Several releases of Pi are pinned. A session of another one names one of them alone, and the store can have a
    /// different one. So it is where the install has a file that does not fit its digest.
    #[test]
    fn a_start_takes_any_pinned_copy_of_the_harness_that_is_whole() {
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
        let elsewhere =
            ["pi-install", "runtime"].map(|name| (name.to_owned(), PathBuf::from(root.path())));
        let unfit = || BTreeMap::from(elsewhere.clone());
        assert_eq!(taken(&[other], first, unfit()).as_deref(), Some(other));
        assert_eq!(taken(&pinned("opencode"), first, unfit()), None);
        std::fs::remove_dir_all(closure_root(root.path())).expect("the store goes");
        let none = taken(&[other], first, unfit());
        assert_eq!(none, None, "the store is at fault and not the install");
    }
}
