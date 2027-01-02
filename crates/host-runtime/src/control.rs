//!
//! Byte limits are enforced before handler callbacks, route reservation, and filesystem work.
//! The bearer key, not metadata, grants authority.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::handler::{
    AddressDifferences, CredentialDifferences, ManifestSnapshot, RouteClass, RouteDifferences,
    RouteIdentity, RouteTarget, TargetKind,
};
use crate::model_execution::{bedrock, network, provider_address, source_health};
use crate::person::{Caller, Place};

pub const CODE_INVALID_CONTROL_REQUEST: &str = "invalid_control_request";
pub const CODE_UNSUPPORTED_OPERATION: &str = "unsupported_operation";
pub const CODE_UNKNOWN_MODULE: &str = "unknown_module";
pub const CODE_TARGET_UNAVAILABLE: &str = "target_unavailable";
pub const CODE_UNKNOWN_CHANNEL: &str = "unknown_channel";
pub const CODE_SERVER_BUSY: &str = "server_busy";
pub const CODE_CANCELLED: &str = "cancelled";
pub const CODE_INTERNAL_ERROR: &str = "internal_error";

pub const OP_ROUTE_OPEN: &str = "route.open";
pub const OP_CATALOG_LIST: &str = "catalog.list";
pub const OP_HOST_SHUTDOWN: &str = "host.shutdown";
pub const OP_HOST_STATUS: &str = "host.status";
pub const OP_HOST_PROJECTS: &str = "host.projects";

/// `TargetIndex` restricts `route.open` targets to listed `(module, kind)`
/// pairs.
pub struct TargetIndex {
    entries: Vec<(Box<str>, Vec<TargetKind>, RouteClass)>,
}

impl TargetIndex {
    pub(crate) fn new(entries: Vec<(Box<str>, Vec<TargetKind>, RouteClass)>) -> Self {
        Self { entries }
    }

    fn kinds_of(&self, module_id: &str) -> Option<&[TargetKind]> {
        self.entries
            .iter()
            .find(|(id, _, _)| id.as_ref() == module_id)
            .map(|(_, kinds, _)| kinds.as_slice())
    }

    pub(crate) fn class_of(&self, module_id: &str) -> Option<RouteClass> {
        self.entries
            .iter()
            .find(|(id, _, _)| id.as_ref() == module_id)
            .map(|(_, _, class)| *class)
    }
}

const MAX_OP_LEN: usize = 64;
pub(crate) const MAX_MODULE_ID_LEN: usize = 128;
pub(crate) const MAX_PROJECT_ROOT_LEN: usize = 4096;
pub(crate) const MAX_HARNESS_LEN: usize = 128;
pub(crate) const MAX_SESSION_LEN: usize = 256;
pub(crate) const MAX_PRINCIPAL_LEN: usize = 256;
pub(crate) const MAX_LAUNCH_NONCE_LEN: usize = 256;
pub(crate) const MAX_CAPABILITY_LEN: usize = 64;
pub(crate) const MAX_CAPABILITIES: usize = 32;
/// Provider keys `identity.credential_fingerprints` may carry, matching `EnvSnapshot::SUPPORTED_PROVIDERS`.
pub(crate) const CREDENTIAL_FINGERPRINT_PROVIDERS: [&str; 4] =
    ["amazon-bedrock", "anthropic", "google", "openai"];
/// One entry per admitted provider.
pub(crate) const MAX_CREDENTIAL_FINGERPRINTS: usize = CREDENTIAL_FINGERPRINT_PROVIDERS.len();
pub(crate) const MAX_ADMISSION_FACTS_BYTES: usize = 8192;
pub(crate) const MAX_ADMISSION_FACTS_DEPTH: usize = 32;
/// Whole-request nesting bound: the root object plus a maximal
/// `admission_facts` subtree. Unknown fields count toward nesting limits
/// (protocol §7.1), so the bound applies to the complete control object
pub(crate) const MAX_CONTROL_DEPTH: usize = MAX_ADMISSION_FACTS_DEPTH + 1;

/// The direct-linked profile cannot change catalog content at runtime, so the generation is always 1.
pub const CATALOG_GENERATION: u64 = 1;

#[derive(Debug, PartialEq)]
pub enum ControlAction {
    CatalogList {
        module_id_filter: Option<String>,
    },
    RouteOpen {
        target: RouteTarget,
        identity: Box<RouteIdentity>,
    },
    HostShutdown,
    HostStatus,
    HostProjects,
    /// Semantic rejection with a trustworthy correlation; one terminal.
    Reject {
        code: &'static str,
        message: String,
    },
}

impl ControlAction {
    /// The action, or its refusal where `caller` may not give it.
    pub(crate) fn given_by(self, caller: Caller) -> Self {
        let (command, target) = match &self {
            Self::CatalogList { .. } => (OP_CATALOG_LIST, None),
            Self::RouteOpen { target, .. } => (OP_ROUTE_OPEN, Some(&*target.module_id)),
            Self::HostShutdown => (OP_HOST_SHUTDOWN, None),
            Self::HostStatus => (OP_HOST_STATUS, None),
            Self::HostProjects => (OP_HOST_PROJECTS, None),
            Self::Reject { .. } => return self,
        };
        let may_go = |target| caller.may(Place::Target, target);
        if caller.may(Place::Control, command) && target.is_none_or(may_go) {
            return self;
        }
        Self::Reject {
            code: crate::person::OPERATOR_ONLY,
            message: format!("{} is the operator's", target.unwrap_or(command)),
        }
    }
}

fn invalid(message: &str) -> ControlAction {
    ControlAction::Reject {
        code: CODE_INVALID_CONTROL_REQUEST,
        message: message.to_owned(),
    }
}

/// Validates and classifies one complete channel-0 `Request` body.
///
/// `binary` is the frame's encoding bit: channel 0 accepts JSON only.
pub fn parse_control(body: &[u8], binary: bool, targets: &TargetIndex) -> ControlAction {
    if binary {
        return invalid("control channel accepts JSON only");
    }
    let root = match strict_json::parse(body) {
        Ok(value) => value,
        Err(err) => return invalid(err.as_str()),
    };
    let serde_json::Value::Object(fields) = root else {
        return invalid("control request must be a JSON object");
    };
    if fields
        .values()
        .map(value_depth)
        .max()
        .unwrap_or(0)
        .saturating_add(1)
        > MAX_CONTROL_DEPTH
    {
        return invalid("control request too deeply nested");
    }

    let Some(op) = fields.get("op") else {
        return invalid("missing op");
    };
    let Some(op) = op.as_str() else {
        return invalid("op must be a string");
    };
    if let Err(err) = check_string("op", op, MAX_OP_LEN, true) {
        return invalid(&err);
    }

    match op {
        OP_CATALOG_LIST => parse_catalog_list(&fields),
        OP_ROUTE_OPEN => parse_route_open(&fields, targets),
        OP_HOST_SHUTDOWN => ControlAction::HostShutdown,
        OP_HOST_STATUS => ControlAction::HostStatus,
        OP_HOST_PROJECTS => ControlAction::HostProjects,
        _ => ControlAction::Reject {
            code: CODE_UNSUPPORTED_OPERATION,
            message: "operation is not supported by this host".to_owned(),
        },
    }
}

fn parse_catalog_list(fields: &serde_json::Map<String, serde_json::Value>) -> ControlAction {
    let filter = match fields.get("module_id") {
        None | Some(serde_json::Value::Null) => None,
        Some(serde_json::Value::String(id)) => {
            if let Err(err) = check_string("module_id", id, MAX_MODULE_ID_LEN, true) {
                return invalid(&err);
            }
            Some(id.clone())
        }
        Some(_) => return invalid("module_id must be a string"),
    };
    ControlAction::CatalogList {
        module_id_filter: filter,
    }
}

fn parse_route_open(
    fields: &serde_json::Map<String, serde_json::Value>,
    targets: &TargetIndex,
) -> ControlAction {
    let Some(serde_json::Value::Object(target)) = fields.get("target") else {
        return invalid("target must be an object");
    };
    let Some(serde_json::Value::String(kind)) = target.get("kind") else {
        return invalid("target.kind must be a string");
    };
    let Some(serde_json::Value::String(module_id)) = target.get("module_id") else {
        return invalid("target.module_id must be a string");
    };
    if let Err(err) = check_string("target.module_id", module_id, MAX_MODULE_ID_LEN, true) {
        return invalid(&err);
    }

    let Some(serde_json::Value::Object(identity)) = fields.get("identity") else {
        return invalid("identity must be an object");
    };
    let Some(serde_json::Value::String(project_root)) = identity.get("project_root") else {
        return invalid("identity.project_root must be a string");
    };
    if let Err(err) = check_string("project_root", project_root, MAX_PROJECT_ROOT_LEN, true) {
        return invalid(&err);
    }
    if !project_root.starts_with('/') {
        return invalid("project_root must be an absolute path");
    }
    let Some(serde_json::Value::String(harness)) = identity.get("harness") else {
        return invalid("identity.harness must be a string");
    };
    if let Err(err) = check_string("harness", harness, MAX_HARNESS_LEN, true) {
        return invalid(&err);
    }
    let Some(serde_json::Value::String(session)) = identity.get("session") else {
        return invalid("identity.session must be a string");
    };
    if let Err(err) = check_string("session", session, MAX_SESSION_LEN, true) {
        return invalid(&err);
    }
    let principal = match identity.get("principal") {
        None => None,
        Some(serde_json::Value::String(principal)) => {
            if let Err(err) = check_string("identity.principal", principal, MAX_PRINCIPAL_LEN, true)
            {
                return invalid(&err);
            }
            Some(principal.clone())
        }
        Some(_) => return invalid("identity.principal must be a string"),
    };

    let (consumer_module_id, consumer_launch_nonce) = match fields.get("consumer_identity") {
        None | Some(serde_json::Value::Null) => (None, None),
        Some(serde_json::Value::Object(ci)) => {
            let Some(serde_json::Value::String(module)) = ci.get("module_id") else {
                return invalid("consumer_identity.module_id must be a string");
            };
            if let Err(err) = check_string(
                "consumer_identity.module_id",
                module,
                MAX_MODULE_ID_LEN,
                true,
            ) {
                return invalid(&err);
            }
            let Some(serde_json::Value::String(nonce)) = ci.get("launch_nonce") else {
                return invalid("consumer_identity.launch_nonce must be a string");
            };
            if let Err(err) = check_string(
                "consumer_identity.launch_nonce",
                nonce,
                MAX_LAUNCH_NONCE_LEN,
                true,
            ) {
                return invalid(&err);
            }
            (Some(module.clone()), Some(nonce.clone()))
        }
        Some(_) => return invalid("consumer_identity must be an object"),
    };

    let consumer_capabilities = match fields.get("consumer_capabilities") {
        None | Some(serde_json::Value::Null) => Vec::new(),
        Some(serde_json::Value::Array(entries)) => {
            if entries.len() > MAX_CAPABILITIES {
                return invalid("too many consumer capabilities");
            }
            let mut out = Vec::with_capacity(entries.len());
            for entry in entries {
                let Some(capability) = entry.as_str() else {
                    return invalid("consumer capability must be a string");
                };
                if let Err(err) =
                    check_string("consumer capability", capability, MAX_CAPABILITY_LEN, true)
                {
                    return invalid(&err);
                }
                out.push(capability.to_owned());
            }
            out
        }
        Some(_) => return invalid("consumer_capabilities must be an array"),
    };

    let admission_facts = match fields.get("admission_facts") {
        None | Some(serde_json::Value::Null) => None,
        Some(facts) => {
            let compact = serde_json::to_vec(facts).expect("Value serialization cannot fail");
            if compact.len() > MAX_ADMISSION_FACTS_BYTES {
                return invalid("admission_facts too large");
            }
            if value_depth(facts) > MAX_ADMISSION_FACTS_DEPTH {
                return invalid("admission_facts too deeply nested");
            }
            Some(facts.clone())
        }
    };

    let credential_fingerprints = match identity.get("credential_fingerprints") {
        None | Some(serde_json::Value::Null) => BTreeMap::new(),
        Some(serde_json::Value::Object(entries)) => {
            if entries.len() > MAX_CREDENTIAL_FINGERPRINTS {
                return invalid("too many credential fingerprints");
            }
            let mut out = BTreeMap::new();
            for (provider, value) in entries {
                if !CREDENTIAL_FINGERPRINT_PROVIDERS.contains(&provider.as_str()) {
                    return invalid("credential fingerprint provider is unsupported");
                }
                let Some(fingerprint) = value.as_str() else {
                    return invalid("credential fingerprint must be a string");
                };
                if fingerprint.len() != 64
                    || !fingerprint
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
                {
                    return invalid("credential fingerprint must be 64 lowercase hex");
                }
                out.insert(provider.clone(), fingerprint.to_owned());
            }
            out
        }
        Some(_) => return invalid("credential_fingerprints must be an object"),
    };

    let provider_addresses = match identity.get("provider_addresses") {
        None | Some(serde_json::Value::Null) => BTreeMap::new(),
        Some(serde_json::Value::Object(entries)) => {
            let mut out = BTreeMap::new();
            for (provider, value) in entries {
                let Some(entry) = value
                    .as_str()
                    .filter(|entry| provider_address::is_entry(provider, entry))
                else {
                    return invalid("provider address is outside its form");
                };
                out.insert(provider.clone(), entry.to_owned());
            }
            out
        }
        Some(_) => return invalid("provider_addresses must be an object"),
    };

    let Some(parsed_kind) = TargetKind::parse(kind) else {
        return ControlAction::Reject {
            code: CODE_TARGET_UNAVAILABLE,
            message: "target kind is not routable on this host".to_owned(),
        };
    };
    let Some(kinds) = targets.kinds_of(module_id) else {
        return ControlAction::Reject {
            code: CODE_UNKNOWN_MODULE,
            message: format!("module {module_id} is unavailable"),
        };
    };
    if !kinds.contains(&parsed_kind) {
        return ControlAction::Reject {
            code: CODE_TARGET_UNAVAILABLE,
            message: format!("module {module_id} does not serve this target kind"),
        };
    }

    ControlAction::RouteOpen {
        target: RouteTarget {
            module_id: module_id.clone(),
            kind: parsed_kind,
        },
        identity: Box::new(RouteIdentity {
            project_root: PathBuf::from(project_root),
            harness: harness.clone(),
            session: session.clone(),
            principal,
            consumer_module_id,
            consumer_launch_nonce,
            consumer_capabilities,
            admission_facts,
            credential_fingerprints,
            provider_addresses,
        }),
    }
}

/// Startup validation applies the `route.open` `target.module_id` constraints to manifest module IDs.
/// Startup rejects a manifest that advertises a module ID no conforming `route.open` request can bind.
pub(crate) fn validate_manifest_module_id(module_id: &str) -> Result<(), String> {
    check_string("manifest module_id", module_id, MAX_MODULE_ID_LEN, true)
}

pub(crate) fn check_string(
    field: &str,
    value: &str,
    max_bytes: usize,
    require_nonempty: bool,
) -> Result<(), String> {
    if require_nonempty && value.is_empty() {
        return Err(format!("{field} must be nonempty"));
    }
    if value.len() > max_bytes {
        return Err(format!("{field} exceeds {max_bytes} bytes"));
    }
    if value.contains('\0') {
        return Err(format!("{field} contains NUL"));
    }
    Ok(())
}

/// `value_depth` is shared with negotiation decoding to enforce one depth-counting rule.
/// Each object or array adds 1 to the maximum child depth; scalars contribute 0.
pub(crate) fn value_depth(value: &serde_json::Value) -> usize {
    match value {
        serde_json::Value::Array(items) => 1 + items.iter().map(value_depth).max().unwrap_or(0),
        serde_json::Value::Object(map) => 1 + map.values().map(value_depth).max().unwrap_or(0),
        _ => 0,
    }
}

///
/// An absent filter returns `full`; an unmatched filter returns `empty`.
pub struct CatalogCache {
    full: Box<[u8]>,
    per_module: Vec<(Box<str>, Box<[u8]>)>,
    empty: Box<[u8]>,
}

impl CatalogCache {
    /// The capped writer rejects a catalog that exceeds `limit` before a full body is materialized.
    pub fn new_bounded(manifests: &[ManifestSnapshot], limit: usize) -> Result<Self, ()> {
        let mut per_module = Vec::with_capacity(manifests.len());
        for manifest in manifests {
            per_module.push((
                manifest.module_id.clone().into_boxed_str(),
                serialize_catalog_response(std::slice::from_ref(manifest), limit)?,
            ));
        }
        Ok(Self {
            full: serialize_catalog_response(manifests, limit)?,
            per_module,
            empty: serialize_catalog_response(&[], limit)?,
        })
    }

    pub fn body(&self, module_id_filter: Option<&str>) -> &[u8] {
        let Some(filter) = module_id_filter else {
            return &self.full;
        };
        self.per_module
            .iter()
            .find(|(id, _)| id.as_ref() == filter)
            .map(|(_, body)| body.as_ref())
            .unwrap_or(&self.empty)
    }

    pub fn resident_len(&self) -> usize {
        self.full.len()
            + self.empty.len()
            + self
                .per_module
                .iter()
                .map(|(id, body)| id.len() + body.len())
                .sum::<usize>()
    }
}

struct CappedWriter {
    buf: Vec<u8>,
    limit: usize,
}

impl std::io::Write for CappedWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.buf.len() + bytes.len() > self.limit {
            return Err(std::io::Error::new(
                std::io::ErrorKind::WriteZero,
                "catalog exceeds limit",
            ));
        }
        self.buf.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn serialize_catalog_response(
    manifests: &[ManifestSnapshot],
    limit: usize,
) -> Result<Box<[u8]>, ()> {
    #[derive(serde::Serialize)]
    struct CatalogModule<'a> {
        module_id: &'a str,
        module_version: &'a str,
        roles: &'a [serde_json::Value],
        control_ops: &'a [String],
    }

    #[derive(serde::Serialize)]
    struct CatalogResponse<'a> {
        op: &'static str,
        generation: u64,
        modules: &'a [CatalogModule<'a>],
        host_ops: [&'static str; 5],
    }

    let modules: Vec<CatalogModule<'_>> = manifests
        .iter()
        .map(|manifest| CatalogModule {
            module_id: &manifest.module_id,
            module_version: &manifest.module_version,
            roles: &manifest.provides,
            control_ops: &manifest.control_ops,
        })
        .collect();
    let mut writer = CappedWriter {
        buf: Vec::new(),
        limit,
    };
    serde_json::to_writer(
        &mut writer,
        &CatalogResponse {
            op: OP_CATALOG_LIST,
            generation: CATALOG_GENERATION,
            modules: &modules,
            host_ops: [
                OP_ROUTE_OPEN,
                OP_CATALOG_LIST,
                OP_HOST_SHUTDOWN,
                OP_HOST_STATUS,
                OP_HOST_PROJECTS,
            ],
        },
    )
    .map_err(|_| ())?;
    Ok(writer.buf.into_boxed_slice())
}

#[derive(serde::Serialize)]
#[serde(tag = "op")]
enum ClientControlResponse {
    #[serde(rename = "route.open")]
    RouteOpen {
        route_channel: u16,
        route_epoch: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        credential_differences: Option<CredentialDifferences>,
        #[serde(skip_serializing_if = "Option::is_none")]
        address_differences: Option<AddressDifferences>,
        #[serde(skip_serializing_if = "Option::is_none")]
        harness_unavailable: Option<&'static str>,
    },
}

pub fn route_open_response_json(
    channel: u16,
    epoch: u32,
    differences: Option<RouteDifferences>,
    harness_unavailable: Option<&'static str>,
) -> Vec<u8> {
    let (credential_differences, address_differences) = differences
        .map(|found| (found.credentials, found.addresses))
        .unzip();
    serde_json::to_vec(&ClientControlResponse::RouteOpen {
        route_channel: channel,
        route_epoch: epoch,
        credential_differences,
        address_differences,
        harness_unavailable,
    })
    .expect("route response serialization cannot fail")
}

/// Component key whose metrics carry the render epochs and the kernel health block.
const CONTEXT_COMPONENT: &str = "context";
const MODEL_EXECUTION_COMPONENT: &str = "model_execution";
pub(crate) const KERNEL_KEY: &str = "kernel";
pub(crate) const KERNEL_STATE_KEY: &str = "kernel_state";
pub(crate) const STORAGE_STATE_KEY: &str = "storage_state";
pub(crate) const LOCAL_EMBEDDINGS_STATE_KEY: &str = "local_embeddings_state";
/// State reported by `storage_state`, `local_embeddings_state`, and `kernel_state` while a store is still opening.
pub(crate) const STATE_STARTING: &str = "starting";
/// State reported by `storage_state`, `kernel_state`, and `model_execution_state` when the subsystem cannot serve.
const STATE_UNAVAILABLE: &str = "unavailable";
/// `storage_state` values, fixed by the wire protocol (`docs/host-wire-protocol.md`, `host.status`).
const STORAGE_STATES: [&str; 3] = ["ready", STATE_STARTING, STATE_UNAVAILABLE];
/// `kernel_state` values. Kept separate from `STORAGE_STATES` because the kernel sampler owns this
/// set and may grow it without widening the spec-frozen `storage_state` set.
const KERNEL_STATES: [&str; 3] = ["ready", STATE_STARTING, STATE_UNAVAILABLE];

pub(crate) fn components(
    report: &crate::handler::HealthReport,
) -> Option<&serde_json::Map<String, serde_json::Value>> {
    report
        .metrics
        .as_ref()
        .and_then(|metrics| metrics.get("components"))
        .and_then(serde_json::Value::as_object)
}

/// Retains only kernel health fields with declared types and ranges.
///
/// An invalid field is dropped independently, a cause with the flag it stands beside, while the rest of the block survives.
/// A block without a recognized `kernel_state` is dropped whole so a consumer renders the kernel as unknown rather than reading a half-valid block.
/// An invalid numeric or boolean field is dropped to absent rather than replaced by `null` so a consumer's numeric test never sees a `null` in its place.
/// `unavailable_reason` is permitted only when `kernel_state` is `unavailable`, and `commit_refusal_cause` only beside `commit_refused_for_storage` `true` and as `no_space` or `io_error`; a wrong cause drops the cause alone.
fn sanitize_kernel_block(raw: &serde_json::Value) -> Option<serde_json::Value> {
    // 2^53 is the largest N such that every integer in [0, N] is exactly representable as an IEEE 754 double.
    let raw = raw.as_object()?;
    let state = raw
        .get(KERNEL_STATE_KEY)
        .and_then(serde_json::Value::as_str)?;
    if !KERNEL_STATES.contains(&state) {
        return None;
    }
    let mut block = serde_json::Map::new();
    block.insert(
        KERNEL_STATE_KEY.to_owned(),
        serde_json::Value::String(state.to_owned()),
    );
    if let Some(reason) = raw
        .get("unavailable_reason")
        .and_then(serde_json::Value::as_str)
        .filter(|reason| {
            state == STATE_UNAVAILABLE
                && matches!(*reason, "store_unavailable" | "store_unsupported")
        })
    {
        block.insert(
            "unavailable_reason".to_owned(),
            serde_json::Value::String(reason.to_owned()),
        );
    }
    // `null` is a declared value only for the sample time and the two lag fields.
    // On any other counter it is a type error and is dropped.
    for (name, nullable) in [
        ("sampled_at_ms", true),
        ("core_file_bytes", false),
        ("artifact_usage_bytes", false),
        ("artifact_cap_bytes", false),
        ("outbox_position_lag", true),
        ("oldest_unconsumed_age_ms", true),
        ("retained_outbox_rows", false),
        ("required_consumer_count", false),
    ] {
        match raw.get(name) {
            Some(serde_json::Value::Null) if nullable => {
                block.insert(name.to_owned(), serde_json::Value::Null);
            }
            Some(value) => {
                if let Some(value) = value.as_u64().filter(|value| *value <= MAX_COUNTER) {
                    block.insert(name.to_owned(), serde_json::Value::from(value));
                }
            }
            None => {}
        }
    }
    for name in [
        "core_file_warn",
        "artifact_warn",
        "artifact_ingestion_fail_closed",
        "lag_threshold_tripped",
        "commit_refused_for_storage",
    ] {
        if let Some(value) = raw.get(name).and_then(serde_json::Value::as_bool) {
            block.insert(name.to_owned(), serde_json::Value::Bool(value));
        }
    }
    if block.get("commit_refused_for_storage") == Some(&serde_json::Value::Bool(true))
        && let Some(cause @ ("no_space" | "io_error")) = raw
            .get("commit_refusal_cause")
            .and_then(serde_json::Value::as_str)
    {
        block.insert("commit_refusal_cause".to_owned(), cause.into());
    }
    Some(serde_json::Value::Object(block))
}

pub(crate) const MEMORY_REVIEWER_KEY: &str = "memory_reviewer";
const MEMORY_REVIEWER_STATE_KEY: &str = "memory_reviewer_state";
const MEMORY_REVIEWER_STATES: [&str; 3] = ["ready", STATE_STARTING, STATE_UNAVAILABLE];
/// `activation_state` values: the gate is open, or closed for one of the record's closed reasons, or not yet evaluated.
const MEMORY_REVIEWER_ACTIVATION_STATES: [&str; 12] = [
    "open",
    "unknown",
    "stale",
    "missing",
    "refused",
    "unreadable",
    "malformed",
    "identity_mismatch",
    "unacknowledged",
    "unknown_credential",
    "unavailable",
    "store",
];
/// Every MemoryReviewer counter the wire contract names (`docs/host-wire-protocol.md`, `metrics.memory_reviewer`); an unknown field is dropped.
const MEMORY_REVIEWER_COUNTERS: [&str; 40] = [
    "swept_jobs",
    "swept_selections",
    "jobs_reserved",
    "jobs_ready",
    "jobs_expired",
    "jobs_expired_unseen",
    "jobs_nonadmitted",
    "jobs_failed",
    "jobs_unknown",
    "jobs_completed",
    "jobs_abstained",
    "selections_frozen",
    "selections_enqueued",
    "selections_expired",
    "selections_failed_slot",
    "attempts_attempted",
    "attempts_acknowledged",
    "attempts_failed",
    "attempts_cancelled",
    "attempts_unknown",
    "attempts_not_dispatched",
    "attempts_open",
    "receipts_in_progress",
    "receipts_complete",
    "receipt_charge_bytes",
    "allowance_bytes",
    "metadata_bytes",
    "metadata_quota_bytes",
    "metadata_headroom_bytes",
    "projects_at_metadata_quota",
    "nonadmissions",
    "sessions_with_reservation",
    "latest_nonadmission_memory_reviewer_unavailable",
    "latest_nonadmission_capacity_full",
    "latest_nonadmission_evidence_unavailable",
    "latest_nonadmission_fact_set_rejected",
    "latest_nonadmission_subject_refused",
    "session_passes",
    "session_requests",
    "sessions_given_up",
];

/// Retains only MemoryReviewer counters with declared types and ranges, field by field, the way the kernel block is kept. A block without a recognized `memory_reviewer_state` is dropped whole; every counter is an unsigned integer no greater than 2^53 or it is dropped to absent; the two times, `sampled_at_ms` and `session_given_up_at_ms`, alone may be `null`.
fn sanitize_memory_reviewer_block(raw: &serde_json::Value) -> Option<serde_json::Value> {
    let raw = raw.as_object()?;
    let state = raw
        .get(MEMORY_REVIEWER_STATE_KEY)
        .and_then(serde_json::Value::as_str)?;
    if !MEMORY_REVIEWER_STATES.contains(&state) {
        return None;
    }
    let mut block = serde_json::Map::new();
    block.insert(
        MEMORY_REVIEWER_STATE_KEY.to_owned(),
        serde_json::Value::String(state.to_owned()),
    );
    if let Some(activation) = raw
        .get("activation_state")
        .and_then(serde_json::Value::as_str)
        .filter(|value| MEMORY_REVIEWER_ACTIVATION_STATES.contains(value))
    {
        block.insert(
            "activation_state".to_owned(),
            serde_json::Value::String(activation.to_owned()),
        );
    }
    for name in ["sampled_at_ms", "session_given_up_at_ms"] {
        if let Some(value) = raw.get(name).filter(|value| {
            value.is_null() || value.as_u64().is_some_and(|value| value <= MAX_COUNTER)
        }) {
            block.insert(name.to_owned(), value.clone());
        }
    }
    for name in MEMORY_REVIEWER_COUNTERS {
        if let Some(value) = raw
            .get(name)
            .and_then(serde_json::Value::as_u64)
            .filter(|value| *value <= MAX_COUNTER)
        {
            block.insert(name.to_owned(), serde_json::Value::from(value));
        }
    }
    Some(serde_json::Value::Object(block))
}

/// The largest integer a forwarded counter may hold: the exact-integer range of a JSON double.
const MAX_COUNTER: u64 = 1 << 53;

pub(crate) const SOURCE_CAPTURE_KEY: &str = "source_capture";
/// `SOURCE_CAPTURE_COUNTERS` defines the counter allowlist for `metrics.source_capture` in `docs/host-wire-protocol.md`.
const SOURCE_CAPTURE_COUNTERS: [&str; 47] = [
    "admitted",
    "refused_queue_full",
    "refused_resident_short",
    "refused_window_too_large",
    "refused_shutting_down",
    "completed",
    "discarded",
    "session_invalidated",
    "kernel_unavailable",
    "deadline",
    "kernel_error",
    "worker_panicked",
    "adapter_refused",
    "transient_source_capture",
    "transient_failed_command",
    "units_published",
    "units_replayed",
    "units_memo_skipped",
    "units_deferred",
    "units_unit_too_large",
    "units_identity_conflict",
    "units_refused_terminal",
    "units_refused_retryable",
    "units_superseded",
    "active",
    "draining",
    "retained_bytes",
    "publish_ms_last",
    "publish_ms_max",
    "documents_unchanged",
    "documents_retired",
    "documents_missing",
    "documents_not_regular",
    "documents_oversize",
    "documents_not_utf8",
    "documents_unreadable",
    "documents_refused",
    "expiry_retired",
    "expiry_retained",
    "decisions_cited",
    "decisions_source_capture_off",
    "decisions_source_id_unjoinable",
    "decisions_publish_budget_expired",
    "decisions_descriptor_not_found",
    "decisions_anchored",
    "decisions_head_unavailable",
    "decisions_approval_refused",
];
const SOURCE_CAPTURE_OLDEST_DEFERRED_KEY: &str = "oldest_deferred_age_ms";

pub(crate) const CONTRADICTION_CANDIDATES_KEY: &str = "contradiction_candidates";
/// `CONTRADICTION_CANDIDATES_COUNTERS` defines the counter allowlist for `metrics.contradiction_candidates` in `docs/host-wire-protocol.md`.
const CONTRADICTION_CANDIDATES_COUNTERS: [&str; 27] = [
    "offered",
    "admitted",
    "refused_pass_busy",
    "refused_shutting_down",
    "store_unavailable",
    "kernel_unavailable",
    "descriptors_analyzed",
    "descriptors_refused_oversize",
    "descriptors_unscored",
    "candidates_truncated",
    "summaries_loaded",
    "summaries_cut_bytes",
    "summaries_unscorable",
    "budget_exhausted",
    "rows_written",
    "dropped_at_cap",
    "sweep_examined",
    "sweep_dropped",
    "sweep_skipped_kernel_unavailable",
    "read_filtered_stale",
    "completed",
    "deadline",
    "worker_panicked",
    "active",
    "retained_bytes",
    "pass_ms_last",
    "pass_ms_max",
];

/// Keeps each of `names` whose value is an integer no greater than 2^53 and drops every other field; `None` when `raw` is not an object.
fn sanitize_counters(
    raw: &serde_json::Value,
    names: &[&str],
) -> Option<serde_json::Map<String, serde_json::Value>> {
    let raw = raw.as_object()?;
    Some(
        names
            .iter()
            .filter_map(|name| {
                let value = raw
                    .get(*name)
                    .and_then(serde_json::Value::as_u64)
                    .filter(|value| *value <= MAX_COUNTER)?;
                Some(((*name).to_owned(), serde_json::Value::from(value)))
            })
            .collect(),
    )
}

fn sanitize_source_capture_block(raw: &serde_json::Value) -> Option<serde_json::Value> {
    let mut block = sanitize_counters(raw, &SOURCE_CAPTURE_COUNTERS)?;
    match raw.get(SOURCE_CAPTURE_OLDEST_DEFERRED_KEY) {
        Some(serde_json::Value::Null) => {
            block.insert(
                SOURCE_CAPTURE_OLDEST_DEFERRED_KEY.to_owned(),
                serde_json::Value::Null,
            );
        }
        Some(value) => {
            if let Some(value) = value.as_u64().filter(|value| *value <= MAX_COUNTER) {
                block.insert(
                    SOURCE_CAPTURE_OLDEST_DEFERRED_KEY.to_owned(),
                    serde_json::Value::from(value),
                );
            }
        }
        None => {}
    }
    Some(serde_json::Value::Object(block))
}

/// The epoch set is all-or-nothing: an unexpected key or an out-of-range value drops the whole `epochs` object so a consumer never compares a partial epoch vector.
fn sanitize_context_metrics(
    metrics: Option<&serde_json::Map<String, serde_json::Value>>,
    sanitized_metrics: &mut serde_json::Map<String, serde_json::Value>,
) {
    let epoch_names = [
        "memory_render_epoch",
        "history_segment_render_epoch",
        "profile_epoch",
        "tagger_epoch",
        "state_sync_epoch",
    ];
    if let Some(raw_epochs) = metrics
        .and_then(|metrics| metrics.get("epochs"))
        .and_then(serde_json::Value::as_object)
    {
        let keys_valid = raw_epochs.len() == epoch_names.len()
            && raw_epochs
                .keys()
                .all(|key| epoch_names.contains(&key.as_str()));
        if keys_valid {
            let values = epoch_names
                .iter()
                .map(|name| {
                    raw_epochs
                        .get(*name)
                        .and_then(serde_json::Value::as_u64)
                        .filter(|value| *value <= u32::MAX as u64)
                        .map(|value| ((*name).to_owned(), serde_json::Value::from(value)))
                })
                .collect::<Option<serde_json::Map<String, serde_json::Value>>>();
            if let Some(values) = values {
                sanitized_metrics.insert("epochs".to_owned(), serde_json::Value::Object(values));
            }
        }
    }
    if let Some(kernel) = metrics
        .and_then(|metrics| metrics.get(KERNEL_KEY))
        .and_then(sanitize_kernel_block)
    {
        sanitized_metrics.insert(KERNEL_KEY.to_owned(), kernel);
    }
    if let Some(memory_reviewer) = metrics
        .and_then(|metrics| metrics.get(MEMORY_REVIEWER_KEY))
        .and_then(sanitize_memory_reviewer_block)
    {
        sanitized_metrics.insert(MEMORY_REVIEWER_KEY.to_owned(), memory_reviewer);
    }
    if let Some(source_capture) = metrics
        .and_then(|metrics| metrics.get(SOURCE_CAPTURE_KEY))
        .and_then(sanitize_source_capture_block)
    {
        sanitized_metrics.insert(SOURCE_CAPTURE_KEY.to_owned(), source_capture);
    }
    if let Some(queue) = metrics
        .and_then(|metrics| metrics.get(MEMORY_CAPTURE_KEY))
        .and_then(|raw| sanitize_counters(raw, &MEMORY_CAPTURE_COUNTERS))
    {
        sanitized_metrics.insert(
            MEMORY_CAPTURE_KEY.to_owned(),
            serde_json::Value::Object(queue),
        );
    }
    if let Some(candidates) = metrics
        .and_then(|metrics| metrics.get(CONTRADICTION_CANDIDATES_KEY))
        .and_then(|raw| sanitize_counters(raw, &CONTRADICTION_CANDIDATES_COUNTERS))
    {
        sanitized_metrics.insert(
            CONTRADICTION_CANDIDATES_KEY.to_owned(),
            serde_json::Value::Object(candidates),
        );
    }
    if let Some(verifier) = metrics
        .and_then(|metrics| metrics.get(VERIFIER_KEY))
        .and_then(|raw| sanitize_counters(raw, &VERIFIER_COUNTERS))
    {
        sanitized_metrics.insert(VERIFIER_KEY.to_owned(), serde_json::Value::Object(verifier));
    }
    if let Some(failures) = metrics
        .and_then(|metrics| metrics.get(SUMMARIZER_FAILURES_KEY))
        .and_then(sanitize_summarizer_failures)
    {
        sanitized_metrics.insert(SUMMARIZER_FAILURES_KEY.to_owned(), failures);
    }
    if let Some(sessions) = metrics
        .and_then(|metrics| metrics.get(UNSUPPORTED_SESSIONS_KEY))
        .filter(|value| {
            value
                .as_u64()
                .is_some_and(|count| count <= MAX_UNSUPPORTED_SESSIONS as u64)
        })
    {
        sanitized_metrics.insert(UNSUPPORTED_SESSIONS_KEY.to_owned(), sessions.clone());
    }
}

pub(crate) const SUMMARIZER_FAILURES_KEY: &str = "summarizer_failures";
/// The most models of one run in `summarizer_failures`.
pub const MAX_FAILED_MODELS: usize = 4;
pub(crate) const UNSUPPORTED_SESSIONS_KEY: &str = "session_state_unsupported_sessions";
/// The most sessions that `session_state_unsupported_sessions` tells apart (`docs/host-wire-protocol.md`, Section 7.6).
pub const MAX_UNSUPPORTED_SESSIONS: usize = 1024;
/// The largest place in a chain that every consumer reads exactly, 2^53 - 1.
const MAX_MODEL_POSITION: u64 = 9_007_199_254_740_991;
/// The causes that the wire contract names (`docs/host-wire-protocol.md`, `metrics.summarizer_failures`).
const SUMMARIZER_FAILURE_CAUSES: [&str; 11] = [
    "credential_missing",
    "credential_refused",
    "aws_login",
    "aws_credentials",
    "provider_unsupported",
    "unavailable",
    "refused",
    "harness_unavailable",
    "too_long",
    "unusable_answer",
    "unknown",
];

/// The block is all-or-nothing: one value outside the contract drops it, so a consumer never takes a part of the failures for the whole. No name of a model is in the contract.
fn sanitize_summarizer_failures(raw: &serde_json::Value) -> Option<serde_json::Value> {
    /// The members `names` of `raw`, which has no other.
    fn members<'a, const N: usize>(
        raw: &'a serde_json::Value,
        names: [&str; N],
    ) -> Option<[&'a serde_json::Value; N]> {
        let object = raw.as_object().filter(|object| object.len() == N)?;
        let mut found = [raw; N];
        for (slot, name) in found.iter_mut().zip(names) {
            *slot = object.get(name)?;
        }
        Some(found)
    }
    let is_failure = |failure: &serde_json::Value| {
        members(failure, ["position", "cause"]).is_some_and(|[position, cause]| {
            position
                .as_u64()
                .is_some_and(|position| (1..=MAX_MODEL_POSITION).contains(&position))
                && cause
                    .as_str()
                    .is_some_and(|cause| SUMMARIZER_FAILURE_CAUSES.contains(&cause))
        })
    };
    let is_run = |run: &serde_json::Value| {
        members(run, ["model_chain_digest", "models"]).is_some_and(|[digest, models]| {
            digest.as_str().is_some_and(|digest| {
                digest.len() == 64
                    && digest
                        .bytes()
                        .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
            }) && models.as_array().is_some_and(|models| {
                (1..=MAX_FAILED_MODELS).contains(&models.len())
                    && models.iter().all(is_failure)
                    && models
                        .windows(2)
                        .all(|pair| pair[0]["position"].as_u64() < pair[1]["position"].as_u64())
            })
        })
    };
    let runs = raw.as_object().filter(|runs| !runs.is_empty())?;
    runs.iter()
        .all(|(harness, run)| matches!(harness.as_str(), "opencode" | "pi") && is_run(run))
        .then(|| raw.clone())
}

pub fn host_shutdown_response_json() -> Vec<u8> {
    br#"{"op":"host.shutdown"}"#.to_vec()
}

/// Serializes host health with only allowlisted component metrics.
///
/// Handler detail is omitted because it may contain sensitive failure text.
pub fn host_status_response_json(
    report: &crate::handler::HealthReport,
    shared_memory: serde_json::Value,
    wire_digest: Option<&str>,
) -> Vec<u8> {
    let health = report.status.as_str();
    let mut components = serde_json::Map::new();
    let raw_components = self::components(report);
    for (module, state_key, allowed) in [
        (CONTEXT_COMPONENT, STORAGE_STATE_KEY, &STORAGE_STATES[..]),
        (
            "local_embeddings",
            LOCAL_EMBEDDINGS_STATE_KEY,
            &["ready", "idle", STATE_STARTING, "degraded", "unsupported"][..],
        ),
        (
            MODEL_EXECUTION_COMPONENT,
            "model_execution_state",
            &["ready", STATE_UNAVAILABLE][..],
        ),
    ] {
        let Some(component) = raw_components.and_then(|all| all.get(module)) else {
            continue;
        };
        let Some(status) = component.get("status").and_then(serde_json::Value::as_str) else {
            continue;
        };
        if crate::handler::HealthStatus::parse(status).is_none() {
            continue;
        }
        // A component whose health check panicked reports no metrics; its allowlisted status still names it in the response so a failing subsystem is never hidden.
        let mut sanitized_metrics = serde_json::Map::new();
        let metrics = component
            .get("metrics")
            .and_then(serde_json::Value::as_object);
        if let Some(state) = metrics
            .and_then(|metrics| metrics.get(state_key))
            .and_then(serde_json::Value::as_str)
            .filter(|state| allowed.contains(state))
        {
            sanitized_metrics.insert(
                state_key.to_owned(),
                serde_json::Value::String(state.to_owned()),
            );
        }
        if module == CONTEXT_COMPONENT {
            sanitize_context_metrics(metrics, &mut sanitized_metrics);
        }
        if module == MODEL_EXECUTION_COMPONENT
            && let Some(network) = metrics
                .and_then(|metrics| metrics.get(network::NETWORK_KEY))
                .and_then(network::sanitize)
        {
            sanitized_metrics.insert(network::NETWORK_KEY.to_owned(), network);
        }
        if module == MODEL_EXECUTION_COMPONENT
            && let Some(aws_credentials) = metrics
                .and_then(|metrics| metrics.get(source_health::AWS_CREDENTIALS_KEY))
                .and_then(source_health::sanitize)
        {
            sanitized_metrics.insert(
                source_health::AWS_CREDENTIALS_KEY.to_owned(),
                aws_credentials,
            );
        }
        if module == MODEL_EXECUTION_COMPONENT
            && let Some(shown) = metrics
                .and_then(|metrics| metrics.get(bedrock::BEDROCK_ENDPOINT_KEY))
                .and_then(bedrock::sanitize)
        {
            sanitized_metrics.insert(bedrock::BEDROCK_ENDPOINT_KEY.to_owned(), shown);
        }
        if module == MODEL_EXECUTION_COMPONENT
            && let Some(shown) = metrics
                .and_then(|metrics| metrics.get(provider_address::PROVIDER_ADDRESSES_KEY))
                .and_then(provider_address::sanitize)
        {
            sanitized_metrics.insert(provider_address::PROVIDER_ADDRESSES_KEY.to_owned(), shown);
        }
        components.insert(
            module.to_owned(),
            serde_json::json!({
                "status": status,
                "metrics": sanitized_metrics,
            }),
        );
    }
    let mut response = serde_json::json!({
        "op": OP_HOST_STATUS,
        "health": health,
        "metrics": {"components": components},
        "shared_memory": shared_memory,
    });
    if let Some(word) = wire_digest {
        response["wire_digest"] = word.into();
    }
    serde_json::to_vec(&response).expect("host status serialization cannot fail")
}

/// `serde_json` accepts only UTF-8; reject duplicate keys to prevent order-dependent field handling.
pub(crate) mod strict_json {
    use serde::de::{DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
    use serde_json::Value;
    use std::fmt;

    pub fn parse(bytes: &[u8]) -> Result<Value, ParseError> {
        let mut deserializer = serde_json::Deserializer::from_slice(bytes);
        let value = StrictValue
            .deserialize(&mut deserializer)
            .map_err(|_| ParseError)?;
        deserializer.end().map_err(|_| ParseError)?;
        Ok(value)
    }

    pub struct ParseError;

    impl ParseError {
        pub fn as_str(&self) -> &'static str {
            "malformed control JSON"
        }
    }

    struct StrictValue;

    impl<'de> DeserializeSeed<'de> for StrictValue {
        type Value = Value;

        fn deserialize<D>(self, deserializer: D) -> Result<Value, D::Error>
        where
            D: Deserializer<'de>,
        {
            deserializer.deserialize_any(StrictVisitor)
        }
    }

    struct StrictVisitor;

    impl<'de> Visitor<'de> for StrictVisitor {
        type Value = Value;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "a JSON value without duplicate object keys")
        }

        fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
            Ok(Value::Bool(v))
        }

        fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
            Ok(Value::from(v))
        }

        fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
            Ok(Value::from(v))
        }

        fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
            Ok(Value::from(v))
        }

        fn visit_str<E>(self, v: &str) -> Result<Value, E> {
            Ok(Value::String(v.to_owned()))
        }

        fn visit_string<E>(self, v: String) -> Result<Value, E> {
            Ok(Value::String(v))
        }

        fn visit_unit<E>(self) -> Result<Value, E> {
            Ok(Value::Null)
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Value, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let mut items = Vec::new();
            while let Some(item) = seq.next_element_seed(StrictValue)? {
                items.push(item);
            }
            Ok(Value::Array(items))
        }

        fn visit_map<A>(self, mut map: A) -> Result<Value, A::Error>
        where
            A: MapAccess<'de>,
        {
            let mut object = serde_json::Map::new();
            while let Some(key) = map.next_key::<String>()? {
                let value = map.next_value_seed(StrictValue)?;
                if object.insert(key, value).is_some() {
                    return Err(serde::de::Error::custom("duplicate object key"));
                }
            }
            Ok(Value::Object(object))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINKED: &str = "context";
    const LOCAL_EMBEDDINGS: &str = "local_embeddings";
    const MODEL_EXECUTION: &str = "model_execution";

    fn two_target_index() -> TargetIndex {
        TargetIndex::new(vec![
            (
                LINKED.into(),
                vec![TargetKind::ToolProvider],
                RouteClass::General,
            ),
            (
                LOCAL_EMBEDDINGS.into(),
                vec![TargetKind::ManagementSurface],
                RouteClass::General,
            ),
            (
                MODEL_EXECUTION.into(),
                vec![TargetKind::ManagementSurface],
                RouteClass::Reserved,
            ),
        ])
    }

    fn reject_code(action: ControlAction) -> &'static str {
        match action {
            ControlAction::Reject { code, .. } => code,
            other => panic!("expected rejection, got {other:?}"),
        }
    }

    /// The one target that is a person's is the daemon's own. The other two serve the operator's diagnostics, one with the
    /// daemon's provider keys.
    #[test]
    fn a_person_opens_no_route_to_a_management_surface() {
        for (module, kind, refused) in [
            (LINKED, "tool_provider", false),
            (LOCAL_EMBEDDINGS, "management_surface", true),
            (MODEL_EXECUTION, "management_surface", true),
        ] {
            let mut open = minimal_route_open();
            open["target"] = serde_json::json!({ "kind": kind, "module_id": module });
            let body = serde_json::to_vec(&open).unwrap();
            let parsed = || parse_control(&body, false, &two_target_index());
            let asks = |action: &ControlAction| matches!(action, ControlAction::RouteOpen { .. });
            assert!(asks(&parsed().given_by(Caller::Operator)), "{module}");
            let given = parsed().given_by(Caller::Person);
            if refused {
                assert_eq!(reject_code(given), crate::person::OPERATOR_ONLY, "{module}");
            } else {
                assert!(asks(&given), "{module}");
            }
        }
    }

    fn minimal_route_open() -> serde_json::Value {
        serde_json::json!({
            "op": "route.open",
            "target": {"kind": "tool_provider", "module_id": LINKED},
            "identity": {
                "project_root": "/workspace/project",
                "harness": "opencode",
                "session": "session-1"
            }
        })
    }

    fn parse(value: &serde_json::Value) -> ControlAction {
        parse_control(
            &serde_json::to_vec(value).unwrap(),
            false,
            &two_target_index(),
        )
    }

    #[test]
    fn canonical_route_open_parses() {
        let ControlAction::RouteOpen { target, identity } = parse(&minimal_route_open()) else {
            panic!("expected route open");
        };
        assert_eq!(target.module_id, LINKED);
        assert_eq!(target.kind, TargetKind::ToolProvider);
        assert_eq!(identity.project_root, PathBuf::from("/workspace/project"));
        assert_eq!(identity.harness, "opencode");
        assert_eq!(identity.session, "session-1");
        assert!(identity.consumer_capabilities.is_empty());
        assert!(identity.admission_facts.is_none());
        assert!(identity.credential_fingerprints.is_empty());
    }

    #[test]
    fn credential_fingerprints_are_closed_and_bounded() {
        assert_eq!(
            CREDENTIAL_FINGERPRINT_PROVIDERS,
            crate::model_execution::subprocess::EnvSnapshot::SUPPORTED_PROVIDERS,
            "route.open admits exactly the providers a credential row can be built for"
        );
        let mut request = minimal_route_open();
        request["identity"]["credential_fingerprints"] = serde_json::json!({
            "amazon-bedrock": "0".repeat(64),
            "anthropic": "a".repeat(64),
            "openai": "b".repeat(64),
        });
        let ControlAction::RouteOpen { identity, .. } = parse(&request) else {
            panic!("expected credential-bound route open");
        };
        assert_eq!(
            identity.credential_fingerprints["anthropic"],
            "a".repeat(64)
        );

        for invalid in [
            serde_json::json!({"custom": "a".repeat(64)}),
            serde_json::json!({"anthropic": "A".repeat(64)}),
            serde_json::json!({"anthropic": "a".repeat(63)}),
            serde_json::json!({
                "amazon-bedrock": "a".repeat(64),
                "anthropic": "b".repeat(64),
                "google": "c".repeat(64),
                "openai": "d".repeat(64),
                "extra": "e".repeat(64),
            }),
        ] {
            let mut request = minimal_route_open();
            request["identity"]["credential_fingerprints"] = invalid;
            assert_eq!(reject_code(parse(&request)), CODE_INVALID_CONTROL_REQUEST);
        }
    }

    /// A refused member refuses the whole `route.open`, and the message is fixed: it holds nothing that the caller wrote.
    #[test]
    fn provider_addresses_are_closed_and_bounded() {
        let stated = |member: serde_json::Value| {
            let mut request = minimal_route_open();
            request["identity"]["provider_addresses"] = member;
            match parse(&request) {
                ControlAction::RouteOpen { identity, .. } => Ok(identity.provider_addresses),
                ControlAction::Reject { code, message } => Err((code, message)),
                _ => panic!("a route.open is taken or refused"),
            }
        };
        for nothing in [serde_json::Value::Null, serde_json::json!({})] {
            assert_eq!(stated(nothing), Ok(BTreeMap::new()));
        }
        let every = serde_json::json!({
            "amazon-bedrock": "not_moved",
            "anthropic": "https://gw.corp:8443/hunter-two",
            "google": "http://[::1]/v1",
            "openai": "not_moved",
        });
        let taken = stated(every.clone()).expect("one entry for each provider");
        assert_eq!(serde_json::json!(taken), every);

        let no_object = "provider_addresses must be an object";
        let no_entry = "provider address is outside its form";
        for (refused, expected) in [
            (serde_json::json!("hunter-two"), no_object),
            (serde_json::json!(["hunter-two"]), no_object),
            (serde_json::json!(false), no_object),
            (serde_json::json!({"hunter-two": "not_moved"}), no_entry),
            (
                serde_json::json!({"anthropic": "not_moved", "openai-codex": "not_moved"}),
                no_entry,
            ),
            (serde_json::json!({"anthropic": null}), no_entry),
            (
                serde_json::json!({"anthropic": {"url": "https://gw.corp/hunter-two"}}),
                no_entry,
            ),
            (
                serde_json::json!({"anthropic": "https://gw.corp?key=hunter-two"}),
                no_entry,
            ),
            (
                serde_json::json!({"amazon-bedrock": "https://gw.corp/hunter-two"}),
                no_entry,
            ),
        ] {
            let answer = stated(refused.clone()).expect_err("outside the form");
            let expected = (CODE_INVALID_CONTROL_REQUEST, expected.to_owned());
            assert_eq!(answer, expected, "{refused}");
        }
        for (member, is_taken) in [
            (r#""provider_addresses":{"openai":"not_moved"}"#, true),
            (
                r#""provider_addresses":{"openai":"not_moved","openai":"not_moved"}"#,
                false,
            ),
            (r#""provider_addresses":{},"provider_addresses":{}"#, false),
        ] {
            let body = minimal_route_open()
                .to_string()
                .replace(r#""harness":"#, &format!(r#"{member},"harness":"#));
            let action = parse_control(body.as_bytes(), false, &two_target_index());
            if is_taken {
                assert!(matches!(action, ControlAction::RouteOpen { .. }), "{body}");
            } else {
                let refused = ControlAction::Reject {
                    code: CODE_INVALID_CONTROL_REQUEST,
                    message: "malformed control JSON".to_owned(),
                };
                assert_eq!(action, refused, "{body}");
            }
        }
    }

    #[test]
    fn management_surface_targets_parse_with_their_declared_classes() {
        for (module, class) in [
            (LOCAL_EMBEDDINGS, RouteClass::General),
            (MODEL_EXECUTION, RouteClass::Reserved),
        ] {
            let mut request = minimal_route_open();
            request["target"]["kind"] = serde_json::Value::String("management_surface".to_owned());
            request["target"]["module_id"] = serde_json::Value::String(module.to_owned());
            let ControlAction::RouteOpen { target, .. } = parse(&request) else {
                panic!("expected route open for {module}");
            };
            assert_eq!(target.module_id, module);
            assert_eq!(target.kind, TargetKind::ManagementSurface);
            assert_eq!(two_target_index().class_of(module), Some(class));
        }
        assert_eq!(
            two_target_index().class_of(LINKED),
            Some(RouteClass::General)
        );
    }

    #[test]
    fn malformed_json_and_non_object_roots_are_rejected() {
        for body in [&b"{"[..], b"[1,2]", b"\xff\xfe", b"null", b"{} trailing"] {
            let action = parse_control(body, false, &two_target_index());
            assert_eq!(reject_code(action), CODE_INVALID_CONTROL_REQUEST);
        }
    }

    #[test]
    fn duplicate_recognized_field_is_rejected_before_classification() {
        let body = br#"{"op":"route.open","op":"catalog.list","target":{},"identity":{}}"#;
        let action = parse_control(body, false, &two_target_index());
        assert_eq!(reject_code(action), CODE_INVALID_CONTROL_REQUEST);
    }

    #[test]
    fn op_bounds_are_structural_and_unknown_ops_are_unsupported() {
        let long_op = "x".repeat(MAX_OP_LEN + 1);
        for op in [String::new(), long_op, "bad\0op".to_owned()] {
            let action = parse(&serde_json::json!({"op": op}));
            assert_eq!(reject_code(action), CODE_INVALID_CONTROL_REQUEST);
        }
        // Well-formed unknown operations return unsupported even at MAX_OP_LEN.
        for op in ["server.describe".to_owned(), "y".repeat(MAX_OP_LEN)] {
            let action = parse(&serde_json::json!({"op": op}));
            assert_eq!(reject_code(action), CODE_UNSUPPORTED_OPERATION);
        }
    }

    #[test]
    fn string_bounds_accept_max_and_reject_max_plus_one() {
        let mut request = minimal_route_open();
        request["identity"]["session"] = serde_json::Value::String("s".repeat(MAX_SESSION_LEN));
        assert!(matches!(parse(&request), ControlAction::RouteOpen { .. }));

        request["identity"]["session"] = serde_json::Value::String("s".repeat(MAX_SESSION_LEN + 1));
        assert_eq!(reject_code(parse(&request)), CODE_INVALID_CONTROL_REQUEST);

        request["identity"]["session"] = serde_json::Value::String("se\0ssion".to_owned());
        assert_eq!(reject_code(parse(&request)), CODE_INVALID_CONTROL_REQUEST);
    }

    /// The member's row of the limits table, literal by literal: a name of 256 bytes is the longest, counted in bytes.
    #[test]
    fn a_principal_is_an_optional_bounded_string_of_the_identity() {
        let parsed = |principal: Option<serde_json::Value>| {
            let mut request = minimal_route_open();
            if let Some(principal) = principal {
                request["identity"]["principal"] = principal;
            }
            parse(&request)
        };
        let named = |action| match action {
            ControlAction::RouteOpen { identity, .. } => identity.principal,
            other => panic!("{}", reject_code(other)),
        };
        assert_eq!(named(parsed(None)), None);
        for principal in ["alice".to_owned(), "p".repeat(256), "\u{e9}".repeat(128)] {
            let request = Some(serde_json::json!(principal));
            assert_eq!(named(parsed(request)), Some(principal));
        }
        for refused in [
            serde_json::json!(""),
            serde_json::json!("p".repeat(257)),
            serde_json::json!("\u{e9}".repeat(129)),
            serde_json::json!("al\0ice"),
            serde_json::json!(7),
            serde_json::json!(["alice"]),
            serde_json::json!(null),
        ] {
            let action = parsed(Some(refused.clone()));
            assert_eq!(
                reject_code(action),
                CODE_INVALID_CONTROL_REQUEST,
                "{refused}"
            );
        }
        // A member that the identity does not know is ignored, as before.
        let mut request = minimal_route_open();
        request["identity"]["principals"] = serde_json::json!([null]);
        assert_eq!(named(parse(&request)), None);
    }

    #[test]
    fn relative_project_root_is_rejected() {
        let mut request = minimal_route_open();
        request["identity"]["project_root"] = serde_json::Value::String("relative/path".to_owned());
        assert_eq!(reject_code(parse(&request)), CODE_INVALID_CONTROL_REQUEST);
    }

    #[test]
    fn a_project_root_with_a_nul_is_rejected() {
        let mut request = minimal_route_open();
        let marked = "/workspace/project\0principal:00".to_owned();
        request["identity"]["project_root"] = serde_json::Value::String(marked);
        assert_eq!(reject_code(parse(&request)), CODE_INVALID_CONTROL_REQUEST);
    }

    #[test]
    fn capability_bounds_are_exact() {
        let mut request = minimal_route_open();
        request["consumer_capabilities"] = serde_json::Value::Array(vec![
            serde_json::Value::String(
                "c".repeat(MAX_CAPABILITY_LEN)
            );
            MAX_CAPABILITIES
        ]);
        assert!(matches!(parse(&request), ControlAction::RouteOpen { .. }));

        request["consumer_capabilities"] =
            serde_json::Value::Array(vec![
                serde_json::Value::String("c".to_owned());
                MAX_CAPABILITIES + 1
            ]);
        assert_eq!(reject_code(parse(&request)), CODE_INVALID_CONTROL_REQUEST);

        request["consumer_capabilities"] =
            serde_json::Value::Array(vec![serde_json::Value::String(
                "c".repeat(MAX_CAPABILITY_LEN + 1),
            )]);
        assert_eq!(reject_code(parse(&request)), CODE_INVALID_CONTROL_REQUEST);
    }

    #[test]
    fn consumer_identity_and_capability_strings_must_be_nonempty() {
        let mut request = minimal_route_open();
        request["consumer_identity"] = serde_json::json!({"module_id": "mod", "launch_nonce": "n"});
        request["consumer_capabilities"] = serde_json::json!(["cap"]);
        let ControlAction::RouteOpen { identity, .. } = parse(&request) else {
            panic!("expected route open with consumer identity");
        };
        assert_eq!(identity.consumer_module_id.as_deref(), Some("mod"));
        assert_eq!(identity.consumer_launch_nonce.as_deref(), Some("n"));
        assert_eq!(identity.consumer_capabilities, ["cap"]);

        for (path, value) in [
            (
                "consumer_identity",
                serde_json::json!({"module_id": "", "launch_nonce": "n"}),
            ),
            (
                "consumer_identity",
                serde_json::json!({"module_id": "mod", "launch_nonce": ""}),
            ),
            ("consumer_capabilities", serde_json::json!([""])),
        ] {
            let mut request = minimal_route_open();
            request[path] = value;
            assert_eq!(
                reject_code(parse(&request)),
                CODE_INVALID_CONTROL_REQUEST,
                "an empty {path} string is not an identifier"
            );
        }
    }

    #[test]
    fn admission_facts_null_is_absent_and_bounds_are_exact() {
        fn nested(depth: usize) -> serde_json::Value {
            let mut value = serde_json::json!(1);
            for _ in 0..depth {
                value = serde_json::json!([value]);
            }
            value
        }
        let mut request = minimal_route_open();

        request["admission_facts"] = serde_json::Value::Null;
        let ControlAction::RouteOpen { identity, .. } = parse(&request) else {
            panic!("expected route open");
        };
        assert!(identity.admission_facts.is_none());

        request["admission_facts"] = nested(MAX_ADMISSION_FACTS_DEPTH);
        assert!(matches!(parse(&request), ControlAction::RouteOpen { .. }));

        request["admission_facts"] = nested(MAX_ADMISSION_FACTS_DEPTH + 1);
        assert_eq!(reject_code(parse(&request)), CODE_INVALID_CONTROL_REQUEST);

        request["admission_facts"] =
            serde_json::Value::String("f".repeat(MAX_ADMISSION_FACTS_BYTES - 2));
        assert!(matches!(parse(&request), ControlAction::RouteOpen { .. }));

        request["admission_facts"] =
            serde_json::Value::String("f".repeat(MAX_ADMISSION_FACTS_BYTES - 1));
        assert_eq!(reject_code(parse(&request)), CODE_INVALID_CONTROL_REQUEST);
    }

    #[test]
    fn ignored_field_nesting_is_bounded() {
        fn nested(depth: usize) -> serde_json::Value {
            let mut value = serde_json::json!(1);
            for _ in 0..depth {
                value = serde_json::json!([value]);
            }
            value
        }

        // rejected.
        let mut request = minimal_route_open();
        request["forward_compat"] = nested(MAX_ADMISSION_FACTS_DEPTH);
        assert!(matches!(parse(&request), ControlAction::RouteOpen { .. }));

        request["forward_compat"] = nested(MAX_ADMISSION_FACTS_DEPTH + 1);
        assert_eq!(reject_code(parse(&request)), CODE_INVALID_CONTROL_REQUEST);

        let mut catalog = serde_json::json!({ "op": OP_CATALOG_LIST });
        catalog["ignored"] = nested(MAX_ADMISSION_FACTS_DEPTH + 1);
        assert_eq!(reject_code(parse(&catalog)), CODE_INVALID_CONTROL_REQUEST);
    }

    #[test]
    fn wrong_role_or_unsupported_kind_is_target_unavailable() {
        // A known module under the wrong role, and kinds the host does not serve.
        for (module, kind) in [
            (LINKED, "management_surface"),
            (LOCAL_EMBEDDINGS, "tool_provider"),
            (MODEL_EXECUTION, "tool_provider"),
            (LINKED, "internal_service"),
            (LINKED, "mystery_kind"),
        ] {
            let mut request = minimal_route_open();
            request["target"]["module_id"] = serde_json::Value::String(module.to_owned());
            request["target"]["kind"] = serde_json::Value::String(kind.to_owned());
            if kind == "internal_service" {
                request["target"]["service_id"] = serde_json::Value::String("svc".to_owned());
            }
            assert_eq!(
                reject_code(parse(&request)),
                CODE_TARGET_UNAVAILABLE,
                "{module} as {kind}"
            );
        }
    }

    #[test]
    fn unknown_module_id_is_unknown_module() {
        for kind in ["tool_provider", "management_surface"] {
            let mut request = minimal_route_open();
            request["target"]["kind"] = serde_json::Value::String(kind.to_owned());
            request["target"]["module_id"] = serde_json::Value::String("thalamus".to_owned());
            assert_eq!(reject_code(parse(&request)), CODE_UNKNOWN_MODULE);
        }
    }

    #[test]
    fn host_shutdown_parses_and_binary_is_rejected() {
        assert_eq!(
            parse(&serde_json::json!({"op": "host.shutdown"})),
            ControlAction::HostShutdown
        );
        assert_eq!(
            parse(&serde_json::json!({"op": "host.shutdown", "future": {"a": 1}})),
            ControlAction::HostShutdown
        );
        let action = parse_control(br#"{"op":"host.shutdown"}"#, true, &two_target_index());
        assert_eq!(reject_code(action), CODE_INVALID_CONTROL_REQUEST);
        let duplicate = br#"{"op":"host.shutdown","op":"host.shutdown"}"#;
        let action = parse_control(duplicate, false, &two_target_index());
        assert_eq!(reject_code(action), CODE_INVALID_CONTROL_REQUEST);
    }

    #[test]
    fn host_status_is_an_authenticated_control_operation() {
        assert_eq!(
            parse(&serde_json::json!({"op": "host.status"})),
            ControlAction::HostStatus
        );
        let report = crate::handler::HealthReport {
            status: crate::handler::HealthStatus::Degraded,
            detail: Some("secret detail".to_owned()),
            metrics: Some(serde_json::json!({
                "components": {
                    "context": {
                        "status": "degraded",
                        "metrics": {
                            "storage_state": "starting",
                            "epochs": {
                                "memory_render_epoch": 2,
                                "history_segment_render_epoch": 2,
                                "profile_epoch": 2,
                                "tagger_epoch": 3,
                                "state_sync_epoch": 1
                            }
                        }
                    }
                }
            })),
        };
        let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
            &report,
            serde_json::json!({"state": "healthy"}),
            None,
        ))
        .expect("status JSON");
        assert_eq!(response["op"], "host.status");
        assert_eq!(response["health"], "degraded");
        assert_eq!(
            response["metrics"]["components"]["context"]["metrics"]["storage_state"],
            "starting"
        );
        assert_eq!(
            response["metrics"]["components"]["context"]["metrics"]["epochs"],
            serde_json::json!({
                "memory_render_epoch": 2,
                "history_segment_render_epoch": 2,
                "profile_epoch": 2,
                "tagger_epoch": 3,
                "state_sync_epoch": 1,
            })
        );
        assert!(
            !String::from_utf8(host_status_response_json(
                &report,
                serde_json::json!({"state": "healthy"}),
                None
            ))
            .expect("UTF-8")
            .contains("secret detail"),
            "handler detail is tainted and never exposed"
        );
    }

    #[test]
    fn host_status_keeps_only_a_closed_aws_credentials_block() {
        let status = |aws_credentials: serde_json::Value| {
            let report = crate::handler::HealthReport {
                status: crate::handler::HealthStatus::Ok,
                detail: None,
                metrics: Some(serde_json::json!({
                    "components": {"model_execution": {"status": "ok", "metrics": {
                        "model_execution_state": "ready",
                        "aws_credentials": aws_credentials,
                    }}}
                })),
            };
            let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
                &report,
                serde_json::json!({"state": "healthy"}),
                None,
            ))
            .expect("status JSON");
            response["metrics"]["components"]["model_execution"]["metrics"].clone()
        };
        let block = serde_json::json!({
            "kind": "profile", "state": "login_required",
            "next_retry_in_seconds": 30, "consecutive_failures": 2,
        });
        assert_eq!(status(block.clone())["aws_credentials"], block);
        let canary = serde_json::json!({
            "kind": "profile", "state": "ready", "consecutive_failures": 0,
            "profile": "canary-profile",
        });
        let metrics = status(canary);
        assert!(metrics.get("aws_credentials").is_none());
        assert!(!metrics.to_string().contains("canary-profile"));
        assert_eq!(metrics["model_execution_state"], "ready");
    }

    #[test]
    fn host_status_passes_the_summarizer_failures_whole_or_not_at_all() {
        let status = |summarizer_failures: serde_json::Value| {
            let report = crate::handler::HealthReport {
                status: crate::handler::HealthStatus::Ok,
                detail: None,
                metrics: Some(serde_json::json!({
                    "components": {"context": {"status": "ok", "metrics": {
                        "storage_state": "ready",
                        "summarizer_failures": summarizer_failures,
                    }}}
                })),
            };
            let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
                &report,
                serde_json::json!({"state": "healthy"}),
                None,
            ))
            .expect("status JSON");
            response["metrics"]["components"]["context"]["metrics"]
                .get("summarizer_failures")
                .cloned()
        };
        // The plugins' decoder is held to both of these files as well.
        let shapes: serde_json::Value =
            serde_json::from_str(include_str!("../../daemon/assets/summarizer-failures.json"))
                .unwrap();
        for good in shapes["accepted"].as_array().unwrap() {
            assert_eq!(status(good.clone()).as_ref(), Some(good));
        }
        for bad in shapes["refused"].as_array().unwrap() {
            assert_eq!(status(bad.clone()), None, "{bad}");
        }
        let causes: Vec<String> =
            serde_json::from_str(include_str!("../../daemon/assets/summarizer-causes.json"))
                .unwrap();
        assert_eq!(causes, SUMMARIZER_FAILURE_CAUSES);
    }

    #[test]
    fn host_status_keeps_a_count_of_unsupported_sessions_within_its_bound_alone() {
        let count = |sessions: serde_json::Value| {
            let report = crate::handler::HealthReport {
                status: crate::handler::HealthStatus::Ok,
                detail: None,
                metrics: Some(serde_json::json!({"components": {"context": {
                    "status": "ok",
                    "metrics": {"session_state_unsupported_sessions": sessions},
                }}})),
            };
            let shared_memory = serde_json::json!({"state": "healthy"});
            let response = host_status_response_json(&report, shared_memory, None);
            let response: serde_json::Value = serde_json::from_slice(&response).unwrap();
            response["metrics"]["components"]["context"]["metrics"]
                .get("session_state_unsupported_sessions")
                .cloned()
        };
        for kept in [0, 1, 1_024] {
            assert_eq!(count(kept.into()), Some(kept.into()));
        }
        for dropped in [
            1_025.into(),
            (-1).into(),
            1.5.into(),
            "ses-1".into(),
            serde_json::Value::Null,
        ] {
            assert_eq!(count(dropped), None);
        }
    }

    #[test]
    fn host_status_shows_no_more_of_a_bedrock_address_than_its_host() {
        let status = |address: &str| {
            let report = crate::handler::HealthReport {
                status: crate::handler::HealthStatus::Ok,
                detail: None,
                metrics: Some(serde_json::json!({
                    "components": {"model_execution": {"status": "ok", "metrics": {
                        "model_execution_state": "ready",
                        "bedrock_endpoint": address,
                    }}}
                })),
            };
            let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
                &report,
                serde_json::json!({"state": "healthy"}),
                None,
            ))
            .expect("status JSON");
            response["metrics"]["components"]["model_execution"]["metrics"].clone()
        };
        assert_eq!(
            status("https://gw.corp:8443")["bedrock_endpoint"],
            "https://gw.corp:8443"
        );
        assert_eq!(
            status("https://user:canary@gw.corp"),
            serde_json::json!({"model_execution_state": "ready"})
        );
    }

    #[test]
    fn host_status_shows_no_more_of_a_kept_address_than_its_host() {
        let status = |kept: serde_json::Value| {
            let report = crate::handler::HealthReport {
                status: crate::handler::HealthStatus::Ok,
                detail: None,
                metrics: Some(serde_json::json!({
                    "components": {"model_execution": {"status": "ok", "metrics": {
                        "model_execution_state": "ready",
                        "provider_addresses": kept,
                    }}}
                })),
            };
            let shared_memory = serde_json::json!({"state": "healthy"});
            let response = host_status_response_json(&report, shared_memory, None);
            let response: serde_json::Value = serde_json::from_slice(&response).expect("JSON");
            response["metrics"]["components"]["model_execution"]["metrics"]
                .get("provider_addresses")
                .cloned()
        };
        let whole = serde_json::json!({
            "opencode": {"anthropic": "https://gw.corp:8443", "amazon-bedrock": "not_moved"},
            "pi": {"google": "not_shown", "openai": "http://[::1]"},
        });
        assert_eq!(status(whole.clone()), Some(whole));
        let in_part = serde_json::json!({
            "opencode": {
                "amazon-bedrock": "https://gw.corp",
                "anthropic": "https://gw.corp/canary",
                "google": "canary",
                "mistral": "not_moved",
                "openai": "not_moved",
            },
            "pi": {"openai": "https://user:canary@gw.corp"},
            "cli": {"openai": "not_moved"},
        });
        let kept = serde_json::json!({"opencode": {"openai": "not_moved"}});
        assert_eq!(status(in_part), Some(kept));
        for port in ["0", "0443", "65536", "99999"] {
            let of = |port: &str| serde_json::json!({"pi": {"openai": format!("https://gw.corp:{port}")}});
            assert_eq!(status(of(port)), None, "{port}");
            assert_eq!(status(of("65535")), Some(of("65535")));
        }
        let long = format!(
            "https://{}",
            "a".repeat(provider_address::MAX_ADDRESS_BYTES)
        );
        assert_eq!(status(serde_json::json!({"pi": {"openai": long}})), None);
        assert_eq!(
            status(serde_json::json!({"pi": {"openai": "https://GW.corp"}})),
            None
        );
        assert_eq!(
            status(serde_json::json!({"pi": {"amazon-bedrock": "not_shown"}})),
            None
        );
        for nothing in [
            serde_json::json!({}),
            serde_json::json!({"pi": {}}),
            serde_json::json!({"pi": ["not_moved"]}),
            serde_json::json!("not_moved"),
        ] {
            assert_eq!(status(nothing.clone()), None, "{nothing}");
        }
    }

    #[test]
    fn host_status_names_the_network_settings_and_holds_no_value() {
        let status = |network: serde_json::Value| {
            let report = crate::handler::HealthReport {
                status: crate::handler::HealthStatus::Ok,
                detail: None,
                metrics: Some(serde_json::json!({
                    "components": {"model_execution": {"status": "ok", "metrics": {
                        "model_execution_state": "ready",
                        "network": network,
                    }}}
                })),
            };
            let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
                &report,
                serde_json::json!({"state": "healthy"}),
                None,
            ))
            .expect("status JSON");
            response["metrics"]["components"]["model_execution"]["metrics"].clone()
        };
        let block = serde_json::json!({
            "taken": ["HTTPS_PROXY"],
            "left_out": {"NODE_EXTRA_CA_CERTS": "file_missing"},
        });
        assert_eq!(status(block.clone())["network"], block);
        for other in [
            serde_json::Value::Null,
            serde_json::json!({"taken": ["http://user:canary@proxy"], "left_out": {}}),
        ] {
            assert_eq!(
                status(other),
                serde_json::json!({"model_execution_state": "ready"})
            );
        }
    }

    #[test]
    fn host_status_names_a_failing_component_without_metrics() {
        let report = crate::handler::HealthReport {
            status: crate::handler::HealthStatus::Failing,
            detail: None,
            metrics: Some(serde_json::json!({
                "components": {
                    "context": {"status": "ok", "metrics": {"storage_state": "ready"}},
                    "local_embeddings": {"status": "failing", "metrics": null},
                    "model_execution": {"status": "degraded", "metrics": {"model_execution_state": "unexpected"}}
                }
            })),
        };
        let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
            &report,
            serde_json::json!({"state": "healthy"}),
            None,
        ))
        .expect("status JSON");
        assert_eq!(response["health"], "failing");
        let components = &response["metrics"]["components"];
        assert_eq!(components["context"]["metrics"]["storage_state"], "ready");
        assert_eq!(
            components["local_embeddings"],
            serde_json::json!({"status": "failing", "metrics": {}}),
            "a component whose health check produced no metrics keeps its status"
        );
        assert_eq!(
            components["model_execution"],
            serde_json::json!({"status": "degraded", "metrics": {}}),
            "an unrecognized state is dropped without dropping the component"
        );
    }

    #[test]
    fn status_drops_a_storage_state_outside_the_wire_protocol_set() {
        let context_of = |state: &str| -> serde_json::Value {
            let report = crate::handler::HealthReport {
                status: crate::handler::HealthStatus::Ok,
                detail: None,
                metrics: Some(serde_json::json!({
                    "components": {
                        "context": {"status": "ok", "metrics": {"storage_state": state}}
                    }
                })),
            };
            let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
                &report,
                serde_json::json!({"state": "healthy"}),
                None,
            ))
            .expect("status JSON");
            response["metrics"]["components"]["context"].clone()
        };
        for state in ["ready", "starting", "unavailable"] {
            assert_eq!(
                context_of(state),
                serde_json::json!({"status": "ok", "metrics": {"storage_state": state}}),
                "`{state}` is in the wire protocol's `storage_state` set"
            );
        }
        // Includes states admitted by another component's allowlist to verify `storage_state` drops them.
        for state in ["idle", "degraded", "unsupported", "broken"] {
            assert_eq!(
                context_of(state),
                serde_json::json!({"status": "ok", "metrics": {}}),
                "`{state}` is outside the `storage_state` set and is dropped"
            );
        }
    }

    #[test]
    fn status_reports_each_state_of_the_embedding_lane() {
        for state in ["ready", "idle", "starting", "degraded", "unsupported"] {
            let lane = serde_json::json!({
                "status": "ok",
                "metrics": {"local_embeddings_state": state},
            });
            let report = crate::handler::HealthReport {
                status: crate::handler::HealthStatus::Ok,
                detail: None,
                metrics: Some(serde_json::json!({
                    "components": {"local_embeddings": lane.clone()}
                })),
            };
            let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
                &report,
                serde_json::json!({"state": "healthy"}),
                None,
            ))
            .expect("status JSON");
            assert_eq!(response["metrics"]["components"]["local_embeddings"], lane);
        }
    }

    #[test]
    fn status_passes_valid_kernel_fields_and_drops_invalid_ones() {
        let report = |kernel: serde_json::Value| crate::handler::HealthReport {
            status: crate::handler::HealthStatus::Ok,
            detail: None,
            metrics: Some(serde_json::json!({
                "components": {
                    "context": {
                        "status": "ok",
                        "metrics": { "storage_state": "ready", "kernel": kernel }
                    }
                }
            })),
        };
        // `Option` distinguishes an omitted `kernel` key from a present `null`: indexing a
        // missing key with `[]` also yields `Value::Null`, so `is_null()` alone cannot tell them apart.
        let kernel_of = |report: &crate::handler::HealthReport| -> Option<serde_json::Value> {
            let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
                report,
                serde_json::json!({"state": "healthy"}),
                None,
            ))
            .expect("status JSON");
            let metrics = response["metrics"]["components"]["context"]["metrics"]
                .as_object()
                .expect("context metrics object");
            assert_eq!(metrics["storage_state"], "ready", "sibling field survives");
            metrics.get("kernel").cloned()
        };

        let full = kernel_of(&report(serde_json::json!({
            "kernel_state": "ready",
            "sampled_at_ms": 1_700_000_000_000_u64,
            "core_file_bytes": 4096,
            "core_file_warn": false,
            "artifact_usage_bytes": 10,
            "artifact_cap_bytes": 100,
            "artifact_warn": false,
            "outbox_position_lag": 3,
            "oldest_unconsumed_age_ms": null,
            "retained_outbox_rows": 8,
            "required_consumer_count": 1,
            "lag_threshold_tripped": true,
            "extra_field": "dropped",
        })))
        .expect("kernel block kept");
        assert_eq!(
            full,
            serde_json::json!({
                "kernel_state": "ready",
                "sampled_at_ms": 1_700_000_000_000_u64,
                "core_file_bytes": 4096,
                "core_file_warn": false,
                "artifact_usage_bytes": 10,
                "artifact_cap_bytes": 100,
                "artifact_warn": false,
                "outbox_position_lag": 3,
                "oldest_unconsumed_age_ms": null,
                "retained_outbox_rows": 8,
                "required_consumer_count": 1,
                "lag_threshold_tripped": true,
            }),
            "every allowlisted field passes and only the unknown field is dropped"
        );

        // Out-of-range and mistyped fields vanish; the block and its state stay.
        let partial = kernel_of(&report(serde_json::json!({
            "kernel_state": "unavailable",
            "unavailable_reason": "store_unsupported",
            "core_file_bytes": -1,
            "artifact_usage_bytes": "many",
            "retained_outbox_rows": 1_u64 << 60,
            "lag_threshold_tripped": "yes",
        })))
        .expect("kernel block kept");
        assert_eq!(partial["kernel_state"], "unavailable");
        assert_eq!(partial["unavailable_reason"], "store_unsupported");
        assert!(partial.get("core_file_bytes").is_none());
        assert!(partial.get("artifact_usage_bytes").is_none());
        assert!(partial.get("retained_outbox_rows").is_none());
        assert!(partial.get("lag_threshold_tripped").is_none());

        // `null` survives only on the three nullable fields.
        let nulls = kernel_of(&report(serde_json::json!({
            "kernel_state": "ready",
            "sampled_at_ms": null,
            "outbox_position_lag": null,
            "oldest_unconsumed_age_ms": null,
            "core_file_bytes": null,
            "required_consumer_count": null,
        })))
        .expect("kernel block kept");
        // Whole-object comparison: indexing a missing key also yields `Null`, so a per-key
        // `nulls["k"] == Null` check cannot tell a kept `null` from a dropped field.
        assert_eq!(
            nulls,
            serde_json::json!({
                "kernel_state": "ready",
                "sampled_at_ms": null,
                "outbox_position_lag": null,
                "oldest_unconsumed_age_ms": null,
            }),
            "null survives only on the three nullable fields; the two non-nullable nulls are dropped"
        );

        // A contradictory `unavailable_reason` is dropped; other fields remain.
        for state in ["ready", "starting"] {
            let contradictory = kernel_of(&report(serde_json::json!({
                "kernel_state": state,
                "unavailable_reason": "store_unavailable",
                "retained_outbox_rows": 2,
            })))
            .expect("kernel block kept");
            assert_eq!(contradictory["kernel_state"], state);
            assert!(contradictory.get("unavailable_reason").is_none());
            assert_eq!(contradictory["retained_outbox_rows"], 2);
        }

        // An unrecognized `kernel_state` omits the kernel key entirely; it is never `null`.
        let missing = kernel_of(&report(serde_json::json!({ "kernel_state": "broken" })));
        assert!(missing.is_none());
        let absent = kernel_of(&report(serde_json::json!(7)));
        assert!(absent.is_none());
        let no_state = kernel_of(&report(serde_json::json!({ "core_file_bytes": 4096 })));
        assert!(
            no_state.is_none(),
            "an object without `kernel_state` is dropped whole, not passed half-valid"
        );
        let non_string_state = kernel_of(&report(serde_json::json!({ "kernel_state": 5 })));
        assert!(non_string_state.is_none());
        let null_block = kernel_of(&report(serde_json::Value::Null));
        assert!(
            null_block.is_none(),
            "a `null` kernel value is dropped, not echoed"
        );

        // Both allowlisted reasons survive alongside the `unavailable` state.
        for reason in ["store_unavailable", "store_unsupported"] {
            let unavailable = kernel_of(&report(serde_json::json!({
                "kernel_state": "unavailable",
                "unavailable_reason": reason,
            })));
            assert_eq!(
                unavailable,
                Some(serde_json::json!({
                    "kernel_state": "unavailable",
                    "unavailable_reason": reason,
                })),
                "`{reason}` is an allowlisted reason for the `unavailable` state"
            );
        }

        // An unknown `unavailable_reason` is dropped while the `unavailable` state is kept.
        let unknown_reason = kernel_of(&report(serde_json::json!({
            "kernel_state": "unavailable",
            "unavailable_reason": "nope",
        })));
        assert_eq!(
            unknown_reason,
            Some(serde_json::json!({ "kernel_state": "unavailable" }))
        );

        // Counters pass at exactly 2^53 and drop one above it.
        let boundary = kernel_of(&report(serde_json::json!({
            "kernel_state": "ready",
            "core_file_bytes": 1_u64 << 53,
            "artifact_usage_bytes": (1_u64 << 53) + 1,
        })))
        .expect("kernel block kept");
        assert_eq!(boundary["core_file_bytes"], 1_u64 << 53);
        assert!(boundary.get("artifact_usage_bytes").is_none());
    }

    #[test]
    fn catalog_filters() {
        assert_eq!(
            parse(&serde_json::json!({"op": "catalog.list"})),
            ControlAction::CatalogList {
                module_id_filter: None
            }
        );
        assert_eq!(
            parse(&serde_json::json!({"op": "catalog.list", "module_id": "not-linked"})),
            ControlAction::CatalogList {
                module_id_filter: Some("not-linked".to_owned())
            }
        );
        let action = parse(&serde_json::json!({"op": "catalog.list", "module_id": 7}));
        assert_eq!(reject_code(action), CODE_INVALID_CONTROL_REQUEST);
    }

    #[test]
    fn route_open_response_keeps_its_tag() {
        // If the host compared no credentials and has a runner, the answer has the bytes that a host without the members sends.
        assert_eq!(
            route_open_response_json(7, 77, None, None),
            br#"{"op":"route.open","route_channel":7,"route_epoch":77}"#
        );
        assert_eq!(
            route_open_response_json(7, 77, None, Some("descriptor_absent")),
            br#"{"op":"route.open","route_channel":7,"route_epoch":77,"harness_unavailable":"descriptor_absent"}"#
        );
        let credentials = CredentialDifferences::from([
            (
                "anthropic",
                crate::handler::CredentialDifference::AbsentOnHost,
            ),
            (
                "openai",
                crate::handler::CredentialDifference::AbsentOnRoute,
            ),
        ]);
        let addresses = AddressDifferences::from([
            ("google", crate::handler::AddressDifference::AbsentOnRoute),
            ("openai", crate::handler::AddressDifference::Differs),
        ]);
        let differences = RouteDifferences {
            credentials,
            addresses,
        };
        let decoded: serde_json::Value =
            serde_json::from_slice(&route_open_response_json(7, 77, Some(differences), None))
                .unwrap();
        assert_eq!(
            decoded["credential_differences"],
            serde_json::json!({"anthropic": "absent_on_host", "openai": "absent_on_route"})
        );
        assert_eq!(
            decoded["address_differences"],
            serde_json::json!({"google": "absent_on_route", "openai": "differs"})
        );
        assert_eq!(decoded["op"], "route.open");
        assert_eq!(decoded["route_channel"], 7);
        assert_eq!(decoded["route_epoch"], 77);
    }

    #[test]
    fn catalog_response_is_lossless_and_truthful() {
        let role = serde_json::json!({
            "role": "tool_provider",
            "tools": [{"name": "eidnara_reduce", "schema": {"type": "object"}}]
        });
        let local_embeddings_role = serde_json::json!({"role": "management_surface"});
        let manifests = [
            ManifestSnapshot {
                module_id: LINKED.to_owned(),
                module_version: "9.9.9".to_owned(),
                provides: vec![role.clone()],
                control_ops: vec!["context.reload".to_owned()],
            },
            ManifestSnapshot {
                module_id: LOCAL_EMBEDDINGS.to_owned(),
                module_version: "0.1.0".to_owned(),
                provides: vec![local_embeddings_role.clone()],
                control_ops: Vec::new(),
            },
        ];
        let catalog = CatalogCache::new_bounded(&manifests, crate::wire::MAX_BODY_LEN as usize)
            .expect("test manifests fit the frame limit");
        let unfiltered_body = catalog.body(None);
        assert!(
            std::ptr::eq(unfiltered_body, catalog.body(None)),
            "repeated catalog requests must reuse startup serialization"
        );
        let unfiltered: serde_json::Value = serde_json::from_slice(unfiltered_body).unwrap();
        assert_eq!(unfiltered["op"], "catalog.list");
        assert_eq!(unfiltered["generation"], CATALOG_GENERATION);
        assert_eq!(unfiltered["modules"].as_array().unwrap().len(), 2);
        assert_eq!(unfiltered["modules"][0]["module_id"], LINKED);
        assert_eq!(unfiltered["modules"][0]["module_version"], "9.9.9");
        assert_eq!(unfiltered["modules"][0]["roles"], serde_json::json!([role]));
        assert_eq!(
            unfiltered["modules"][0]["control_ops"],
            serde_json::json!(["context.reload"])
        );
        assert_eq!(unfiltered["modules"][1]["module_id"], LOCAL_EMBEDDINGS);
        assert_eq!(
            unfiltered["modules"][1]["roles"],
            serde_json::json!([local_embeddings_role])
        );
        assert_eq!(
            unfiltered["host_ops"],
            serde_json::json!([
                "route.open",
                "catalog.list",
                "host.shutdown",
                "host.status",
                "host.projects"
            ])
        );
        // wake.create must stay absent until implemented (protocol AE10).
        assert!(!unfiltered.to_string().contains("wake.create"));

        for (module, version) in [(LINKED, "9.9.9"), (LOCAL_EMBEDDINGS, "0.1.0")] {
            let filtered: serde_json::Value =
                serde_json::from_slice(catalog.body(Some(module))).unwrap();
            let modules = filtered["modules"].as_array().unwrap();
            assert_eq!(modules.len(), 1);
            assert_eq!(modules[0]["module_id"], module);
            assert_eq!(modules[0]["module_version"], version);
        }

        let unknown_body = catalog.body(Some("nope"));
        assert!(
            std::ptr::eq(unknown_body, catalog.body(Some("also-nope"))),
            "all unknown filters must reuse one empty catalog serialization"
        );
        let unknown: serde_json::Value = serde_json::from_slice(unknown_body).unwrap();
        assert_eq!(unknown["modules"].as_array().unwrap().len(), 0);
    }
}

#[cfg(test)]
mod memory_reviewer_block_tests {
    use super::*;

    fn report(memory_reviewer: serde_json::Value) -> crate::handler::HealthReport {
        crate::handler::HealthReport {
            status: crate::handler::HealthStatus::Ok,
            detail: None,
            metrics: Some(serde_json::json!({
                "components": {
                    "context": {
                        "status": "ok",
                        "metrics": { "storage_state": "ready", "memory_reviewer": memory_reviewer }
                    }
                }
            })),
        }
    }

    fn memory_reviewer_of(report: &crate::handler::HealthReport) -> Option<serde_json::Value> {
        let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
            report,
            serde_json::json!({"state": "healthy"}),
            None,
        ))
        .expect("status JSON");
        response["metrics"]["components"]["context"]["metrics"]
            .as_object()
            .expect("context metrics object")
            .get("memory_reviewer")
            .cloned()
    }

    /// Every declared counter passes; unknown, negative, oversized, string, and `null` counters are dropped to absent; the two times alone may be `null`; a block without a valid state is dropped whole.
    #[test]
    fn memory_reviewer_block_is_sanitized_field_by_field() {
        let mut full = serde_json::Map::new();
        full.insert("memory_reviewer_state".into(), "ready".into());
        full.insert("activation_state".into(), "identity_mismatch".into());
        full.insert("sampled_at_ms".into(), 1_700_000_000_000_u64.into());
        full.insert(
            "session_given_up_at_ms".into(),
            1_700_000_000_001_u64.into(),
        );
        for (index, name) in MEMORY_REVIEWER_COUNTERS.iter().enumerate() {
            full.insert((*name).to_owned(), (index as u64).into());
        }
        full.insert("job_ids".into(), serde_json::json!(["a", "b"]));
        let kept =
            memory_reviewer_of(&report(serde_json::Value::Object(full.clone()))).expect("kept");
        let kept = kept.as_object().unwrap();
        assert_eq!(kept.len(), 4 + MEMORY_REVIEWER_COUNTERS.len());
        assert_eq!(kept["session_given_up_at_ms"], 1_700_000_000_001_u64);
        assert_eq!(kept["activation_state"], "identity_mismatch");
        assert!(kept.get("job_ids").is_none(), "unknown fields are dropped");
        for (index, name) in MEMORY_REVIEWER_COUNTERS.iter().enumerate() {
            assert_eq!(kept[*name], serde_json::Value::from(index as u64), "{name}");
        }

        let partial = memory_reviewer_of(&report(serde_json::json!({
            "memory_reviewer_state": "starting",
            "activation_state": "because I said so",
            "sampled_at_ms": null,
            "session_given_up_at_ms": null,
            "jobs_ready": -1,
            "jobs_reserved": "many",
            "nonadmissions": 1_u64 << 60,
            "attempts_open": null,
            "metadata_headroom_bytes": 1_u64 << 53,
        })))
        .expect("kept");
        assert_eq!(
            partial,
            serde_json::json!({
                "memory_reviewer_state": "starting",
                "sampled_at_ms": null,
                "session_given_up_at_ms": null,
                "metadata_headroom_bytes": 1_u64 << 53,
            })
        );
        for (time, count) in [
            (serde_json::json!("1700000000001"), serde_json::json!("one")),
            (serde_json::json!(-1), serde_json::json!(-1)),
            (
                serde_json::json!((1_u64 << 53) + 1),
                serde_json::Value::Null,
            ),
        ] {
            assert_eq!(
                memory_reviewer_of(&report(serde_json::json!({
                    "memory_reviewer_state": "ready",
                    "session_given_up_at_ms": time,
                    "session_passes": count,
                    "session_requests": count,
                    "sessions_given_up": count,
                }))),
                Some(serde_json::json!({ "memory_reviewer_state": "ready" })),
                "{time}"
            );
        }

        assert!(
            memory_reviewer_of(&report(
                serde_json::json!({ "memory_reviewer_state": "broken" })
            ))
            .is_none()
        );
        assert!(memory_reviewer_of(&report(serde_json::json!({ "jobs_ready": 1 }))).is_none());
        assert!(memory_reviewer_of(&report(serde_json::json!("ready"))).is_none());
        assert_eq!(
            memory_reviewer_of(&report(
                serde_json::json!({ "memory_reviewer_state": "unavailable" })
            )),
            Some(serde_json::json!({ "memory_reviewer_state": "unavailable" }))
        );
    }

    /// The allowlist forwards exactly the counters the wire document lists for `metrics.memory_reviewer`, in its order, so a counter the daemon adds reaches an operator.
    #[test]
    fn the_wire_document_names_exactly_the_forwarded_counters() {
        let doc = include_str!("../../../docs/host-wire-protocol.md");
        let lines: Vec<&str> = doc.lines().collect();
        let first = lines
            .iter()
            .position(|line| line.starts_with("| `memory_reviewer_state` |"))
            .expect("the memory_reviewer table");
        let documented: Vec<&str> = lines[first..]
            .iter()
            .take_while(|line| line.starts_with('|'))
            .flat_map(|line| {
                line.split(" | ")
                    .next()
                    .unwrap_or_default()
                    .split('`')
                    .skip(1)
                    .step_by(2)
            })
            .collect();
        assert_eq!(
            documented[..4],
            [
                "memory_reviewer_state",
                "activation_state",
                "sampled_at_ms",
                "session_given_up_at_ms",
            ]
        );
        assert_eq!(documented[4..], MEMORY_REVIEWER_COUNTERS);
    }
}

#[cfg(test)]
mod source_capture_block_tests {
    use super::*;

    fn source_capture_of(block: serde_json::Value) -> Option<serde_json::Value> {
        let report = crate::handler::HealthReport {
            status: crate::handler::HealthStatus::Ok,
            detail: None,
            metrics: Some(serde_json::json!({
                "components": {
                    "context": {
                        "status": "ok",
                        "metrics": { "storage_state": "ready", "source_capture": block }
                    }
                }
            })),
        };
        let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
            &report,
            serde_json::json!({"state": "healthy"}),
            None,
        ))
        .expect("status JSON");
        response["metrics"]["components"]["context"]["metrics"]
            .as_object()
            .expect("context metrics object")
            .get(SOURCE_CAPTURE_KEY)
            .cloned()
    }

    #[test]
    fn source_capture_block_is_sanitized_field_by_field() {
        let mut full = serde_json::Map::new();
        for (index, name) in SOURCE_CAPTURE_COUNTERS.iter().enumerate() {
            full.insert((*name).to_owned(), (index as u64).into());
        }
        full.insert(SOURCE_CAPTURE_OLDEST_DEFERRED_KEY.into(), 7_u64.into());
        full.insert("session_ids".into(), serde_json::json!(["a"]));
        let kept = source_capture_of(serde_json::Value::Object(full)).expect("kept");
        let kept = kept.as_object().unwrap();
        assert_eq!(kept.len(), SOURCE_CAPTURE_COUNTERS.len() + 1);
        assert!(
            kept.get("session_ids").is_none(),
            "unknown fields are dropped"
        );
        for (index, name) in SOURCE_CAPTURE_COUNTERS.iter().enumerate() {
            assert_eq!(kept[*name], serde_json::Value::from(index as u64), "{name}");
        }
        assert_eq!(kept[SOURCE_CAPTURE_OLDEST_DEFERRED_KEY], 7);

        assert_eq!(
            source_capture_of(serde_json::json!({
                "admitted": -1,
                "completed": "many",
                "kernel_error": null,
                "units_published": 1_u64 << 60,
                "retained_bytes": 1_u64 << 53,
                "oldest_deferred_age_ms": null,
            })),
            Some(serde_json::json!({
                "retained_bytes": 1_u64 << 53,
                "oldest_deferred_age_ms": null,
            }))
        );
        assert!(source_capture_of(serde_json::json!("ready")).is_none());
    }

    #[test]
    fn the_candidate_block_is_sanitized_field_by_field_and_documented() {
        let block_of = |block: serde_json::Value| {
            let report = crate::handler::HealthReport {
                status: crate::handler::HealthStatus::Ok,
                detail: None,
                metrics: Some(serde_json::json!({
                    "components": { "context": { "status": "ok",
                        "metrics": { "storage_state": "ready", "contradiction_candidates": block } } }
                })),
            };
            let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
                &report,
                serde_json::json!({"state": "healthy"}),
                None,
            ))
            .expect("status JSON");
            response["metrics"]["components"]["context"]["metrics"]
                .get(CONTRADICTION_CANDIDATES_KEY)
                .cloned()
        };
        let mut full = serde_json::Map::new();
        for (index, name) in CONTRADICTION_CANDIDATES_COUNTERS.iter().enumerate() {
            full.insert((*name).to_owned(), (index as u64).into());
        }
        full.insert("evidence_ids".into(), serde_json::json!(["a"]));
        let kept = block_of(serde_json::Value::Object(full)).expect("kept");
        let kept = kept.as_object().unwrap();
        assert_eq!(kept.len(), CONTRADICTION_CANDIDATES_COUNTERS.len());
        for (index, name) in CONTRADICTION_CANDIDATES_COUNTERS.iter().enumerate() {
            assert_eq!(kept[*name], serde_json::Value::from(index as u64), "{name}");
        }
        assert_eq!(
            block_of(serde_json::json!({
                "offered": -1, "completed": "many", "rows_written": 1_u64 << 60,
                "retained_bytes": 1_u64 << 53,
            })),
            Some(serde_json::json!({ "retained_bytes": 1_u64 << 53 }))
        );
        assert!(block_of(serde_json::json!("ready")).is_none());

        let doc = include_str!("../../../docs/host-wire-protocol.md");
        let lines: Vec<&str> = doc.lines().collect();
        let first = lines
            .iter()
            .position(|line| line.starts_with("| `offered`"))
            .expect("the contradiction_candidates table");
        let documented: std::collections::BTreeSet<&str> = lines[first..]
            .iter()
            .take_while(|line| line.starts_with('|'))
            .flat_map(|line| {
                line.split(" | ")
                    .next()
                    .unwrap_or_default()
                    .split('`')
                    .skip(1)
                    .step_by(2)
            })
            .collect();
        assert_eq!(
            documented,
            CONTRADICTION_CANDIDATES_COUNTERS.into_iter().collect()
        );
    }

    #[test]
    fn the_wire_document_names_exactly_the_forwarded_fields() {
        let doc = include_str!("../../../docs/host-wire-protocol.md");
        let lines: Vec<&str> = doc.lines().collect();
        let first = lines
            .iter()
            .position(|line| line.starts_with("| `admitted` |"))
            .expect("the source_capture table");
        let mut documented = std::collections::BTreeSet::new();
        for line in lines[first..]
            .iter()
            .take_while(|line| line.starts_with('|'))
        {
            let name_cell = line.split(" | ").next().unwrap_or_default();
            for (position, part) in name_cell.split('`').enumerate() {
                if position % 2 == 1 {
                    documented.insert(part.to_owned());
                }
            }
        }
        let forwarded: std::collections::BTreeSet<String> = SOURCE_CAPTURE_COUNTERS
            .iter()
            .copied()
            .chain([SOURCE_CAPTURE_OLDEST_DEFERRED_KEY])
            .map(str::to_owned)
            .collect();
        assert_eq!(documented, forwarded);
    }
}

pub(crate) const VERIFIER_KEY: &str = "verifier";
/// `VERIFIER_COUNTERS` defines the counter allowlist for `metrics.verifier` in `docs/host-wire-protocol.md`.
const VERIFIER_COUNTERS: [&str; 40] = [
    "considered",
    "match",
    "mismatch",
    "unavailable_path_absent",
    "unavailable_not_a_blob",
    "unavailable_object_unreadable",
    "unavailable_over_budget",
    "unavailable_deadline",
    "unavailable_repository_unbound",
    "unavailable_repository_unopenable",
    "unverifiable_no_anchor",
    "unverifiable_anchor_not_git",
    "unverifiable_no_citation",
    "unverifiable_citation_not_document",
    "unverifiable_evidence_retired",
    "unverifiable_descriptor_retired",
    "unverifiable_digest_missing",
    "unverifiable_self_source",
    "unverifiable_invalid_document_path",
    "skipped_attested",
    "skipped_stale",
    "attestation_committed",
    "attestation_replayed",
    "stale_committed",
    "commit_refused_changed",
    "commit_refused_invalid_write_set",
    "commit_refused_busy",
    "commit_refused_deadline",
    "commit_refused_io",
    "commit_refused_other",
    "commit_conflict",
    "witness_degraded",
    "witness_degraded_skipped",
    "unavailable_skipped",
    "applicability_stale",
    "applicability_current",
    "applicability_unavailable",
    "bytes_read",
    "passes",
    "last_pass_ms",
];

#[cfg(test)]
mod verifier_block_tests {
    use super::*;

    fn verifier_of(block: serde_json::Value) -> Option<serde_json::Value> {
        let report = crate::handler::HealthReport {
            status: crate::handler::HealthStatus::Ok,
            detail: None,
            metrics: Some(serde_json::json!({
                "components": { "context": { "status": "ok",
                    "metrics": { "storage_state": "ready", "verifier": block } } }
            })),
        };
        let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
            &report,
            serde_json::json!({"state": "healthy"}),
            None,
        ))
        .expect("status JSON");
        response["metrics"]["components"]["context"]["metrics"]
            .get(VERIFIER_KEY)
            .cloned()
    }

    #[test]
    fn the_verifier_block_is_sanitized_field_by_field_and_documented() {
        let mut full = serde_json::Map::new();
        for (index, name) in VERIFIER_COUNTERS.iter().enumerate() {
            full.insert((*name).to_owned(), (index as u64).into());
        }
        full.insert("unit".into(), serde_json::json!("ms"));
        full.insert("object_ids".into(), serde_json::json!(["mem_a"]));
        let kept = verifier_of(serde_json::Value::Object(full)).expect("kept");
        let kept = kept.as_object().unwrap();
        assert_eq!(kept.len(), VERIFIER_COUNTERS.len());
        for (index, name) in VERIFIER_COUNTERS.iter().enumerate() {
            assert_eq!(kept[*name], serde_json::Value::from(index as u64), "{name}");
        }
        assert_eq!(
            verifier_of(serde_json::json!({
                "considered": -1, "match": "1", "mismatch": 1.5, "passes": null,
                "bytes_read": 1_u64 << 60, "last_pass_ms": 1_u64 << 53,
                "unavailable_unknown_reason": 1,
            })),
            Some(serde_json::json!({ "last_pass_ms": 1_u64 << 53 }))
        );
        assert!(verifier_of(serde_json::json!("ready")).is_none());
        assert!(verifier_of(serde_json::json!([1])).is_none());

        let doc = include_str!("../../../docs/host-wire-protocol.md");
        let lines: Vec<&str> = doc.lines().collect();
        let first = lines
            .iter()
            .position(|line| line.starts_with("| `considered`"))
            .expect("the verifier table");
        let documented: std::collections::BTreeSet<&str> = lines[first..]
            .iter()
            .take_while(|line| line.starts_with('|'))
            .flat_map(|line| {
                line.split(" | ")
                    .next()
                    .unwrap_or_default()
                    .split('`')
                    .skip(1)
                    .step_by(2)
            })
            .collect();
        assert_eq!(documented, VERIFIER_COUNTERS.into_iter().collect());
    }
}

pub(crate) const MEMORY_CAPTURE_KEY: &str = "memory_capture";
/// `MEMORY_CAPTURE_COUNTERS` defines the allowlist for `metrics.memory_capture` in `docs/host-wire-protocol.md`: the
/// capture queue as counts, ages and waits, with no text and no identity.
const MEMORY_CAPTURE_COUNTERS: [&str; 12] = [
    "waiting",
    "leased",
    "retrying",
    "paused",
    "prepared",
    "oldest_pending_age_ms",
    "next_pause_end_in_ms",
    "stored",
    "given_up",
    "ended",
    "refused",
    "sampled_at_ms",
];

#[cfg(test)]
mod memory_capture_block_tests {
    use super::*;

    fn queue_of(block: serde_json::Value) -> Option<serde_json::Value> {
        let report = crate::handler::HealthReport {
            status: crate::handler::HealthStatus::Ok,
            detail: None,
            metrics: Some(serde_json::json!({
                "components": { "context": { "status": "ok",
                    "metrics": { "storage_state": "ready", "memory_capture": block } } }
            })),
        };
        let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
            &report,
            serde_json::json!({"state": "healthy"}),
            None,
        ))
        .expect("status JSON");
        response["metrics"]["components"]["context"]["metrics"]
            .get(MEMORY_CAPTURE_KEY)
            .cloned()
    }

    /// A host that passed the block through as the component wrote it would let a project's name, a session's id, an
    /// error text or a typed word that a later daemon put beside the counts reach every reader of `host.status`.
    #[test]
    fn the_capture_queue_block_keeps_its_documented_counts_and_nothing_else() {
        assert_eq!(
            queue_of(serde_json::json!({
                "waiting": 3, "leased": 1, "retrying": 2, "paused": 1, "prepared": 0,
                "oldest_pending_age_ms": 93_600_000_u64, "next_pause_end_in_ms": 1_740_000,
                "stored": 12, "given_up": 1, "ended": 0, "refused": 16,
                "sampled_at_ms": 1_798_337_218_984_u64,
                "sources_of_one_project": 3,
                "project": "/home/user/secret-project", "session_id": "ses-1",
                "last_error": "model_failed", "text": "Always run the linter.",
                "oldest": {"message_id": "m1"},
            })),
            Some(serde_json::json!({
                "waiting": 3, "leased": 1, "retrying": 2, "paused": 1, "prepared": 0,
                "oldest_pending_age_ms": 93_600_000_u64, "next_pause_end_in_ms": 1_740_000,
                "stored": 12, "given_up": 1, "ended": 0, "refused": 16,
                "sampled_at_ms": 1_798_337_218_984_u64,
            }))
        );
        assert_eq!(
            queue_of(serde_json::json!({
                "waiting": -1, "leased": "1", "retrying": 1.5, "paused": null,
                "stored": 1_u64 << 60, "given_up": 1_u64 << 53,
            })),
            Some(serde_json::json!({ "given_up": 1_u64 << 53 }))
        );
        assert!(queue_of(serde_json::json!("ready")).is_none());
        assert!(queue_of(serde_json::json!([1])).is_none());

        let doc = include_str!("../../../docs/host-wire-protocol.md");
        let lines: Vec<&str> = doc.lines().collect();
        let first = lines
            .iter()
            .position(|line| line.starts_with("| `waiting`"))
            .expect("the capture queue table");
        let documented: std::collections::BTreeSet<&str> = lines[first..]
            .iter()
            .take_while(|line| line.starts_with('|'))
            .flat_map(|line| {
                line.split(" | ")
                    .next()
                    .unwrap_or_default()
                    .split('`')
                    .skip(1)
                    .step_by(2)
            })
            .collect();
        assert_eq!(documented, MEMORY_CAPTURE_COUNTERS.into_iter().collect());
    }
}

#[cfg(test)]
mod kernel_block_tests {
    use super::*;

    /// The latch's member passes as the boolean it is and is dropped as anything else, so a consumer reads `true`,
    /// `false` or absent, never a string or a number in its place.
    #[test]
    fn status_keeps_the_latch_member_as_a_boolean_only() {
        let kernel_of = |value: serde_json::Value| {
            let report = crate::handler::HealthReport {
                status: crate::handler::HealthStatus::Ok,
                detail: None,
                metrics: Some(
                    serde_json::json!({"components": {"context": {"status": "ok", "metrics": {
                        "kernel": {"kernel_state": "ready", "artifact_ingestion_fail_closed": value},
                    }}}}),
                ),
            };
            let response: serde_json::Value = serde_json::from_slice(&host_status_response_json(
                &report,
                serde_json::json!({"state": "healthy"}),
                None,
            ))
            .expect("status JSON");
            response["metrics"]["components"]["context"]["metrics"]["kernel"]
                .get("artifact_ingestion_fail_closed")
                .cloned()
        };
        assert_eq!(
            kernel_of(serde_json::json!(true)),
            Some(serde_json::json!(true))
        );
        assert_eq!(
            kernel_of(serde_json::json!(false)),
            Some(serde_json::json!(false))
        );
        for wrong in [
            serde_json::json!("true"),
            serde_json::json!(1),
            serde_json::Value::Null,
        ] {
            assert_eq!(kernel_of(wrong.clone()), None, "{wrong} is dropped");
        }
    }

    /// The refused commit's member passes as the boolean it is and is dropped as anything else; its cause passes
    /// beside `true` alone and as one of the two closed words alone.
    #[test]
    fn status_keeps_a_refused_commits_cause_beside_true_alone() {
        let both = |refused: serde_json::Value, cause: serde_json::Value| {
            let block = sanitize_kernel_block(&serde_json::json!({
                "kernel_state": "ready",
                "commit_refused_for_storage": refused,
                "commit_refusal_cause": cause,
            }));
            let mut block = block.expect("the block survives");
            block.as_object_mut().unwrap().remove("kernel_state");
            block
        };
        use serde_json::json;
        for cause in ["no_space", "io_error"] {
            assert_eq!(
                both(json!(true), json!(cause)),
                json!({"commit_refused_for_storage": true, "commit_refusal_cause": cause})
            );
            assert_eq!(
                both(json!(false), json!(cause)),
                json!({"commit_refused_for_storage": false})
            );
            for wrong in [json!("true"), json!(1), json!(null)] {
                assert_eq!(both(wrong, json!(cause)), json!({}));
            }
        }
        for wrong in [
            json!("disk_full"),
            json!(""),
            json!(1),
            json!(true),
            json!(null),
        ] {
            assert_eq!(
                both(json!(true), wrong),
                json!({"commit_refused_for_storage": true})
            );
        }
    }
}
