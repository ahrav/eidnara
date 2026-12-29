//! The daemon reads `runtime-manifest.json` and `campaign-evidence.json` from `<home>/search-admission/` to renew one [`HookGate`] for the selected projection. Coverage is not a record: the daemon observes it on that projection and supplies it at every refresh. No selected projection, a missing or refused record, or a closed owner leaves the gate closed. A refresh keeps the grants the new evidence still admits and cancels the hooks it withdraws; neither record enables a hook by itself. Both records are read anew at every refresh, so a writer publishes each by rename, and a pair whose identities disagree is denied by the evaluator rather than installed as approval.

use std::collections::BTreeMap;
use std::os::fd::OwnedFd;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use host_runtime::InstanceError;
use retrieval::ProjectionIdentity;
use rustix::fs::{AtFlags, FlockOperation, Mode, OFlags, flock, openat, renameat, unlinkat};
use serde::Deserialize;

use crate::coverage::ProjectionCoverage;
use crate::projection_gates::{
    CAPABILITIES, CapabilityEvidence, CompressionRecord, Evidence, EvidenceEvaluator, HARNESSES,
    HarnessRun, HookGate, InvalidationIdentity, ManifestRefusal, Renewal, ResourceEvidence,
    RuntimeManifest,
};
use crate::projection_lifecycle::{RecordRead, read_owner_only_record_at};

pub const ADMISSION_DIR: &str = "search-admission";
pub const MANIFEST_RECORD: &str = "runtime-manifest.json";
pub const EVIDENCE_RECORD: &str = "campaign-evidence.json";
/// Longest record name echoed in a refusal; the rest of a name stays in the record.
const NAME_BYTES: usize = 64;

/// Why an admission record was not accepted. Variants name the record, the check, and at most `NAME_BYTES` of an offending key or version string, never record content. A [`ManifestRefusal`] is bounded the same way before it is stored here, so a refusal from either record is safe to log.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InputRefusal {
    #[error("{0} is absent")]
    Missing(&'static str),
    #[error("{record} could not be read: {reason}")]
    Unreadable {
        record: &'static str,
        reason: String,
    },
    #[error("{record} is refused: {reason}")]
    Refused {
        record: &'static str,
        reason: &'static str,
    },
    #[error("{0} is not a record of its schema")]
    Malformed(&'static str),
    #[error(transparent)]
    Manifest(ManifestRefusal),
    #[error("{0} is not a supported harness")]
    UnknownHarness(String),
    #[error("{0} is not a projection capability")]
    UnknownCapability(String),
}

impl InputRefusal {
    /// The stable code a status surface reports for records the daemon refused to read, never their content; `None` for absent records, which the gate reports as `no_manifest`.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            Self::Missing(_) => None,
            Self::Unreadable { .. } => Some("records_unreadable"),
            Self::Refused { .. } => Some("records_refused"),
            Self::Malformed(_)
            | Self::Manifest(_)
            | Self::UnknownHarness(_)
            | Self::UnknownCapability(_) => Some("records_malformed"),
        }
    }
}

/// A passed run records its `invalidation_identity` because each harness runs independently; a pass under an earlier identity cannot satisfy a record after its identity changes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case", deny_unknown_fields)]
enum HarnessRunRecord {
    Passed {
        invalidation_identity: InvalidationIdentity,
    },
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct CampaignRecord {
    invalidation_identity: InvalidationIdentity,
    resource: Option<ResourceEvidence>,
    capabilities: BTreeMap<String, BTreeMap<String, CapabilityEvidence>>,
    harness_runs: BTreeMap<String, HarnessRunRecord>,
    /// Read as raw JSON so that only [`CompressionRecord::parse`] judges its shape; a section this build cannot read denies compressed activation and nothing else.
    #[serde(default)]
    compression: Option<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionInputs {
    manifest: RuntimeManifest,
    campaign: CampaignRecord,
}

impl AdmissionInputs {
    pub fn manifest(&self) -> &RuntimeManifest {
        &self.manifest
    }

    /// Whether both records name `identity`, the same check the gate makes before it applies them: the manifest's and the campaign's invalidation identities and the manifest's protocol version all agree with it.
    pub fn applies_to(&self, identity: &ProjectionIdentity) -> bool {
        let expected = InvalidationIdentity::from(identity);
        self.manifest.identity == expected
            && self.campaign.invalidation_identity == expected
            && self.manifest.protocol_version == expected.limit_manifest_protocol_version
    }

    /// Reads both records under `<home>/search-admission/`.
    ///
    /// # Errors
    ///
    /// Returns the first [`InputRefusal`]: a missing, unreadable, refused, or malformed record; a [`ManifestRefusal`]; or an unknown harness or capability name.
    pub fn read(home: &Path) -> Result<Self, InputRefusal> {
        let dir = host_runtime::lifecycle::open_owner_only_dir(&home.join(ADMISSION_DIR))
            .map_err(|error| InputRefusal::Unreadable {
                record: MANIFEST_RECORD,
                reason: match error {
                    InstanceError::Insecure { what, .. } => what.to_owned(),
                    InstanceError::Io { op, source, .. } => format!("{op}: {:?}", source.kind()),
                    _ => "admission directory could not be opened safely".to_owned(),
                },
            })?
            .ok_or(InputRefusal::Missing(MANIFEST_RECORD))?;
        Self::parse(
            &read_record(&dir, MANIFEST_RECORD)?,
            read_record(&dir, EVIDENCE_RECORD)?,
        )
    }

    fn parse(
        manifest: &serde_json::Value,
        campaign: serde_json::Value,
    ) -> Result<Self, InputRefusal> {
        let manifest = RuntimeManifest::parse(manifest)
            .map_err(|refusal| InputRefusal::Manifest(bounded_manifest_refusal(refusal)))?;
        let campaign: CampaignRecord = serde_json::from_value(campaign)
            .map_err(|_| InputRefusal::Malformed(EVIDENCE_RECORD))?;
        for harness in campaign
            .capabilities
            .keys()
            .chain(campaign.harness_runs.keys())
        {
            if !HARNESSES.contains(&harness.as_str()) {
                return Err(InputRefusal::UnknownHarness(bounded_name(harness)));
            }
        }
        for capability in campaign.capabilities.values().flat_map(BTreeMap::keys) {
            if !CAPABILITIES.iter().any(|known| known.name == capability) {
                return Err(InputRefusal::UnknownCapability(bounded_name(capability)));
            }
        }
        Ok(Self { manifest, campaign })
    }

    /// The evaluator for the projection at `current` with the coverage the daemon observed on it.
    pub fn evaluator(
        self,
        current: &ProjectionIdentity,
        coverage: Option<ProjectionCoverage>,
    ) -> EvidenceEvaluator {
        let campaign = self.campaign;
        EvidenceEvaluator {
            manifest: self.manifest,
            current: InvalidationIdentity::from(current),
            evidence: Evidence {
                coverage,
                // An unapproved observer is echoed by `Denial::UnapprovedObserver`, so it is bounded as a refused key is; an approved name is unchanged.
                resource: campaign.resource.map(|resource| ResourceEvidence {
                    observer: bounded_name(&resource.observer),
                    ..resource
                }),
                capabilities: campaign
                    .capabilities
                    .into_iter()
                    .flat_map(|(harness, proved)| {
                        proved.into_iter().map(move |(capability, evidence)| {
                            ((harness.clone(), capability), evidence)
                        })
                    })
                    .collect(),
                harness_runs: campaign
                    .harness_runs
                    .into_iter()
                    .map(|(harness, record)| {
                        let run = match record {
                            HarnessRunRecord::Passed {
                                invalidation_identity,
                            } => HarnessRun::Passed {
                                identity: invalidation_identity,
                            },
                            HarnessRunRecord::Failed => HarnessRun::Failed,
                        };
                        (harness, run)
                    })
                    .collect(),
                identity: campaign.invalidation_identity,
                compression: CompressionRecord::parse(campaign.compression.as_ref()),
            },
            // Nothing here can name the daemon's own build, corpus, recipe, hardware, and harness versions, so compressed activation refuses as missing.
            binding: None,
        }
    }
}

/// Why an owner's records were not installed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InstallRefusal {
    #[error(transparent)]
    Inputs(#[from] InputRefusal),
    #[error("the manifest and the campaign name different invalidation identities")]
    IdentityMismatch,
    #[error("{record} exceeds {limit} bytes")]
    TooLarge { record: &'static str, limit: u64 },
    #[error("the admission directory is refused: {0}")]
    Directory(String),
    /// `replaced` names the records already renamed into place before the failure.
    #[error(
        "the admission directory could not be written ({replaced:?} already replaced): {reason}"
    )]
    Write {
        replaced: Vec<&'static str>,
        reason: String,
    },
}

/// Installs an owner's runtime manifest and campaign evidence under `<home>/search-admission/` using the daemon's refresh parser and requiring matching invalidation identities.
/// `home` is the already resolved data root; the destination walk follows no links. The directory's exclusive `flock` serializes pair publication across installers. Each record is written owner-only to a temporary file, synced, and renamed into place before the directory is synced; readers see either the prior record or its replacement. The daemon still binds both records to the running projection identity, coverage, and lane before any hook opens.
///
/// # Errors
///
/// Returns [`InstallRefusal`] for a refused directory or record, a mismatched pair, an oversized record, or a failed write.
pub fn install(home: &Path, manifest: &[u8], campaign: &[u8]) -> Result<(), InstallRefusal> {
    install_into(home, manifest, campaign, || {})
}

/// Installs the records, running `admitted` with the destination descriptor held before writing.
#[cfg(feature = "test-support")]
pub fn install_with_admitted_directory_for_test(
    home: &Path,
    manifest: &[u8],
    campaign: &[u8],
    admitted: impl FnOnce(),
) -> Result<(), InstallRefusal> {
    install_into(home, manifest, campaign, admitted)
}

fn install_into(
    home: &Path,
    manifest: &[u8],
    campaign: &[u8],
    admitted: impl FnOnce(),
) -> Result<(), InstallRefusal> {
    let limit = crate::projection_lifecycle::MAX_RECORD_BYTES;
    for (record, bytes) in [(MANIFEST_RECORD, manifest), (EVIDENCE_RECORD, campaign)] {
        if bytes.len() as u64 > limit {
            return Err(InstallRefusal::TooLarge { record, limit });
        }
    }
    let parsed = AdmissionInputs::parse(
        &serde_json::from_slice(manifest).map_err(|_| InputRefusal::Malformed(MANIFEST_RECORD))?,
        serde_json::from_slice(campaign).map_err(|_| InputRefusal::Malformed(EVIDENCE_RECORD))?,
    )?;
    if parsed.manifest.identity != parsed.campaign.invalidation_identity {
        return Err(InstallRefusal::IdentityMismatch);
    }
    let dir = home.join(ADMISSION_DIR);
    let mut replaced = Vec::new();
    let write = |replaced: &[&'static str], error: std::io::Error| InstallRefusal::Write {
        replaced: replaced.to_vec(),
        reason: error.kind().to_string(),
    };
    let directory =
        host_runtime::open_or_create_owner_only_dir(&dir).map_err(|error| match error {
            error @ InstanceError::Io { .. } => InstallRefusal::Write {
                replaced: Vec::new(),
                reason: error.to_string(),
            },
            other => InstallRefusal::Directory(other.to_string()),
        })?;
    admitted();
    flock(&directory, FlockOperation::LockExclusive).map_err(|error| write(&[], error.into()))?;
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    for (record, bytes) in [(MANIFEST_RECORD, manifest), (EVIDENCE_RECORD, campaign)] {
        let temp = format!(".{record}.{}-{unique}", std::process::id());
        let output = openat(
            &directory,
            temp.as_str(),
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::from_raw_mode(0o600),
        )
        .map_err(|error| write(&replaced, error.into()))?;
        let mut file = std::fs::File::from(output);
        let written = file
            .set_permissions(std::fs::Permissions::from_mode(0o600))
            .and_then(|()| std::io::Write::write_all(&mut file, bytes))
            .and_then(|()| file.sync_all());
        if let Err(error) = written.and_then(|()| {
            renameat(&directory, temp.as_str(), &directory, record).map_err(std::io::Error::from)
        }) {
            let _ = unlinkat(&directory, temp.as_str(), AtFlags::empty());
            return Err(write(&replaced, error));
        }
        replaced.push(record);
    }
    rustix::fs::fsync(&directory).map_err(|error| write(&replaced, error.into()))
}

fn bounded_name(name: &str) -> String {
    let end = name
        .char_indices()
        .map(|(index, _)| index)
        .nth(NAME_BYTES)
        .unwrap_or(name.len());
    name[..end].escape_debug().to_string()
}

/// Every string a manifest refusal carries is copied from the record, so each one is bounded and escaped as a campaign key is. Variants are matched exhaustively so a new string-bearing variant cannot reach a log unbounded.
fn bounded_manifest_refusal(refusal: ManifestRefusal) -> ManifestRefusal {
    match refusal {
        ManifestRefusal::Shape
        | ManifestRefusal::MissingProtocolVersion
        | ManifestRefusal::PackingUnapproved => refusal,
        ManifestRefusal::ProtocolMismatch { manifest, identity } => {
            ManifestRefusal::ProtocolMismatch {
                manifest: bounded_name(&manifest),
                identity: bounded_name(&identity),
            }
        }
        ManifestRefusal::MissingLimit(name) => ManifestRefusal::MissingLimit(bounded_name(&name)),
        ManifestRefusal::NonNumericLimit(name) => {
            ManifestRefusal::NonNumericLimit(bounded_name(&name))
        }
        ManifestRefusal::UnknownLimit(name) => ManifestRefusal::UnknownLimit(bounded_name(&name)),
        ManifestRefusal::UnknownHook(id) => ManifestRefusal::UnknownHook(bounded_name(&id)),
        ManifestRefusal::MalformedFlag(id) => ManifestRefusal::MalformedFlag(bounded_name(&id)),
    }
}

fn read_record(dir: &OwnedFd, record: &'static str) -> Result<serde_json::Value, InputRefusal> {
    let bytes = match read_owner_only_record_at(dir, record) {
        Ok(RecordRead::Bytes(bytes)) => bytes,
        Ok(RecordRead::Absent) => return Err(InputRefusal::Missing(record)),
        Ok(RecordRead::Refused(reason)) => return Err(InputRefusal::Refused { record, reason }),
        Err(unreadable) => {
            return Err(InputRefusal::Unreadable {
                record,
                reason: unreadable.0,
            });
        }
    };
    serde_json::from_slice(&bytes).map_err(|_| InputRefusal::Malformed(record))
}

/// The selected family's identity and the coverage observed on it; `None` coverage means the observation was unavailable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectedProjection<'a> {
    pub identity: &'a ProjectionIdentity,
    pub coverage: Option<&'a ProjectionCoverage>,
}

/// Why a refresh left the gate closed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Closed {
    #[error(transparent)]
    Inputs(#[from] InputRefusal),
    #[error("no projection is selected")]
    NoProjection,
    #[error("the admission owner is closed")]
    ShutDown,
}

/// What a refresh did to the gate.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use = "a Closed refresh has already closed the gate; report the reason"]
pub enum Refresh {
    Installed(Renewal),
    Closed(Closed),
}

/// The gate the daemon's hooks consult and the home its records are read from.
pub struct ProjectionAdmission {
    home: PathBuf,
    gate: Arc<HookGate>,
    /// Held across a whole refresh so two refreshes cannot install their records out of order, and set once the owner closes so no later refresh reopens the gate.
    closed: Mutex<bool>,
}

impl ProjectionAdmission {
    /// The gate starts closed; [`ProjectionAdmission::refresh`] opens it.
    pub fn for_home(home: &Path) -> Self {
        Self {
            home: home.to_owned(),
            gate: Arc::new(HookGate::for_home(home)),
            closed: Mutex::new(false),
        }
    }

    pub fn gate(&self) -> &Arc<HookGate> {
        &self.gate
    }

    /// Installs the evaluator the records describe for `selected`, or closes the gate when nothing is selected or either record is refused.
    pub fn refresh(&self, selected: Option<SelectedProjection<'_>>) -> Refresh {
        let closed = self.closed.lock().unwrap_or_else(|p| p.into_inner());
        if *closed {
            return Refresh::Closed(Closed::ShutDown);
        }
        let Some(SelectedProjection { identity, coverage }) = selected else {
            self.gate.close();
            return Refresh::Closed(Closed::NoProjection);
        };
        match AdmissionInputs::read(&self.home) {
            Ok(inputs) => Refresh::Installed(
                self.gate
                    .renew(inputs.evaluator(identity, coverage.cloned())),
            ),
            Err(refusal) => {
                self.gate.close();
                Refresh::Closed(Closed::Inputs(refusal))
            }
        }
    }

    /// [`Self::refresh`] from records already read, so the evidence installed and the bounds derived from `inputs` come from one read.
    pub fn refresh_with(
        &self,
        inputs: AdmissionInputs,
        selected: SelectedProjection<'_>,
    ) -> Refresh {
        let closed = self.closed.lock().unwrap_or_else(|p| p.into_inner());
        if *closed {
            return Refresh::Closed(Closed::ShutDown);
        }
        Refresh::Installed(
            self.gate
                .renew(inputs.evaluator(selected.identity, selected.coverage.cloned())),
        )
    }

    /// Closes the gate for good: every grant is cancelled and no refresh reopens it.
    pub fn close(&self) {
        let mut closed = self.closed.lock().unwrap_or_else(|p| p.into_inner());
        *closed = true;
        self.gate.close();
    }
}
