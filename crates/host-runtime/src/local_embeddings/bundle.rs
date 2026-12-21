//! Bundle loading enforces a strict manifest schema.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use rustix::fs::{Mode, OFlags};

use super::protocol::sha256_hex;
use super::{LocalEmbeddingsLimits, jobs};

const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
/// MAX_MODEL_BYTES covers the ONNX graph and all external initializers.
pub const MAX_MODEL_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const MAX_SIDE_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_EXTERNAL_INITIALIZERS: usize = 16;
const MAX_ARTIFACT_NAME_BYTES: usize = 255;
const MAX_PROVENANCE_BYTES: usize = 8 * 1024;
pub(crate) const MAX_MODEL_NAME_BYTES: usize = 128;
/// Served vectors and corpus expectations are unit-normalized; an L2 norm farther than this from 1.0 is an invariant failure on output and a rejected corpus on input.
pub const UNIT_NORM_TOLERANCE: f64 = 1e-3;
pub(crate) const MAX_DIMS: u64 = 16_384;
const MAX_MAX_TOKENS: u64 = 1_048_576;
/// `MAX_TABLE_EPOCH` prevents TypeScript JSON-number rounding from changing `table_epoch`.
const MAX_TABLE_EPOCH: u64 = 9_007_199_254_740_991;
const MAX_CORPUS_ITEMS: usize = 256;
const MAX_CORPUS_TEXT_BYTES: usize = 1024 * 1024;

/// Manifest output names must be in `OUTPUT_NAME_ALLOWLIST`.
/// Manifest output indices must not exceed `MAX_OUTPUT_INDEX`.
const OUTPUT_NAME_ALLOWLIST: &[&str] = &[
    "text_embeds",
    "last_hidden_state",
    "sentence_embedding",
    "token_embeddings",
];
const MAX_OUTPUT_INDEX: u64 = 7;

/// Bundle errors omit artifact bytes.
#[derive(Debug, Clone)]
pub struct BundleError(pub String);

impl std::fmt::Display for BundleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid local_embeddings bundle: {}", self.0)
    }
}

impl std::error::Error for BundleError {}

fn err(reason: impl Into<String>) -> BundleError {
    BundleError(reason.into())
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRef {
    pub name: String,
    pub sha256: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenizerRefs {
    pub tokenizer: ArtifactRef,
    pub config: ArtifactRef,
    pub special_tokens_map: ArtifactRef,
    pub tokenizer_config: ArtifactRef,
}

impl TokenizerRefs {
    fn all(&self) -> [&ArtifactRef; 4] {
        [
            &self.tokenizer,
            &self.config,
            &self.special_tokens_map,
            &self.tokenizer_config,
        ]
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputSelector {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub index: Option<u64>,
    #[serde(default)]
    pub only_one: Option<bool>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecommendedBatch {
    pub rows: u32,
    pub token_budget: u32,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BundleManifest {
    pub schema_version: u64,
    pub model: String,
    pub fingerprint: String,
    pub table_epoch: u64,
    pub dims: u64,
    pub pooling: String,
    pub quantization: String,
    pub output: OutputSelector,
    pub max_tokens: u64,
    pub provenance: serde_json::Value,
    pub recommended_batch: RecommendedBatch,
    pub model_file: ArtifactRef,
    pub external_initializers: Vec<ArtifactRef>,
    pub tokenizer: TokenizerRefs,
    pub corpus: ArtifactRef,
}

#[derive(Debug, Clone)]
pub enum SelectedOutput {
    OnlyOne,
    ByOrder(usize),
    ByName(&'static str),
}

impl BundleManifest {
    /// `selected_output` maps the manifest's output selector onto the FastEmbed `OutputKey` vocabulary; names outside `OUTPUT_NAME_ALLOWLIST` and indices above `MAX_OUTPUT_INDEX` are rejected.
    pub fn selected_output(&self) -> Result<SelectedOutput, BundleError> {
        match (&self.output.name, self.output.index, self.output.only_one) {
            (Some(name), None, None) => OUTPUT_NAME_ALLOWLIST
                .iter()
                .find(|allowed| *allowed == name)
                .map(|allowed| SelectedOutput::ByName(allowed))
                .ok_or_else(|| err("output name is not allowlisted")),
            (None, Some(index), None) => {
                if index > MAX_OUTPUT_INDEX {
                    return Err(err("output index exceeds the bound"));
                }
                Ok(SelectedOutput::ByOrder(index as usize))
            }
            (None, None, Some(true)) => Ok(SelectedOutput::OnlyOne),
            _ => Err(err(
                "output selector must be exactly one of name, index, or only_one",
            )),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CorpusItem {
    pub text: String,
    pub expected: Vec<f32>,
}

#[derive(Debug, Clone)]
pub struct Corpus {
    pub tolerance: f32,
    pub items: Vec<CorpusItem>,
}

pub struct VerifiedBundle {
    pub manifest: BundleManifest,
    pub max_text_bytes: usize,
    /// The aggregate text a routed batch may carry; certification batches stay within it.
    pub max_batch_text_bytes: usize,
    /// Rows in the multi-row certification call: the largest batch the host admits, so a graph that misbehaves only at sizes above the recommended batch fails certification instead of an ordinary request.
    pub certification_rows: usize,
    pub onnx: Vec<u8>,
    pub initializers: Vec<(String, Vec<u8>)>,
    pub tokenizer_file: Vec<u8>,
    pub config_file: Vec<u8>,
    pub special_tokens_map_file: Vec<u8>,
    pub tokenizer_config_file: Vec<u8>,
    pub corpus: Corpus,
}

/// `expected_manifest_sha256` binds the parsed `manifest.json` to the outer trust root.
/// The outer manifest digest extends trust over every artifact named by `manifest.json`.
/// `expected_member_sha256` is the outer trust root's sha256 for each file directly in `dir`, keyed by file name.
/// Each artifact `manifest.json` names must carry the same sha256 there before any artifact is opened.
/// `None` for either permits callers that have no outer digest.
pub fn load_bundle(
    dir: &Path,
    limits: &LocalEmbeddingsLimits,
    expected_manifest_sha256: Option<&str>,
    expected_member_sha256: Option<&BTreeMap<String, String>>,
) -> Result<VerifiedBundle, BundleError> {
    // The bundle root is inspected without following symlinks, like every artifact under it, so a redirected root cannot swap the tree between the manifest read and the artifact opens.
    // Only `NotFound` reports absence; a permission or I/O failure keeps its error so it is not misread as a missing bundle.
    let metadata = std::fs::symlink_metadata(dir).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            err("bundle directory is missing")
        } else {
            err(format!("bundle directory is unreadable: {error}"))
        }
    })?;
    if !metadata.is_dir() {
        return Err(err("bundle path is not a directory"));
    }

    let manifest_bytes = read_artifact(dir, "manifest.json", MAX_MANIFEST_BYTES)?;
    // A later pathname replacement cannot substitute the manifest parsed by this call.
    if let Some(expected) = expected_manifest_sha256
        && sha256_hex(&manifest_bytes) != expected
    {
        return Err(err(
            "bundle manifest does not match the digest its generation committed",
        ));
    }
    let manifest = parse_manifest(&manifest_bytes)?;
    validate_manifest(&manifest)?;
    validate_serving_limits(
        manifest.dims as usize,
        manifest.recommended_batch.rows as usize,
        limits,
    )?;
    let mut listed: Vec<&ArtifactRef> = vec![&manifest.model_file, &manifest.corpus];
    listed.extend(manifest.external_initializers.iter());
    listed.extend(manifest.tokenizer.all());
    let mut seen_names: Vec<&str> = vec!["manifest.json"];
    for artifact in &listed {
        validate_artifact_ref(artifact)?;
        if seen_names.contains(&artifact.name.as_str()) {
            return Err(err("duplicate artifact name in manifest"));
        }
        if let Some(members) = expected_member_sha256
            && members.get(&artifact.name) != Some(&artifact.sha256)
        {
            return Err(err(format!(
                "artifact {} does not match its generation manifest entry",
                artifact.name
            )));
        }
        seen_names.push(&artifact.name);
    }
    reject_unlisted_entries(dir, &seen_names)?;

    let read_verified = |artifact: &ArtifactRef, cap: u64| -> Result<Vec<u8>, BundleError> {
        read_verified_open(open_artifact(dir, &artifact.name)?, artifact, cap)
    };

    // The pre-check rejects oversized total weights before reading them.
    // `MAX_MODEL_BYTES` bounds resident weight bytes, and each descriptor's length bounds its read.
    let mut weights = Vec::with_capacity(1 + manifest.external_initializers.len());
    weights.push(open_artifact(dir, &manifest.model_file.name)?);
    for artifact in &manifest.external_initializers {
        weights.push(open_artifact(dir, &artifact.name)?);
    }
    validate_weights_budget(weights.iter().map(|weight| weight.len), MAX_MODEL_BYTES)?;

    let mut weights = weights.into_iter();
    let onnx = read_verified_open(
        weights.next().expect("the model file is opened first"),
        &manifest.model_file,
        MAX_MODEL_BYTES,
    )?;
    let mut initializers = Vec::with_capacity(manifest.external_initializers.len());
    for artifact in &manifest.external_initializers {
        initializers.push((
            artifact.name.clone(),
            read_verified_open(
                weights
                    .next()
                    .expect("one descriptor is opened per initializer"),
                artifact,
                MAX_MODEL_BYTES,
            )?,
        ));
    }
    let tokenizer_file = read_verified(&manifest.tokenizer.tokenizer, MAX_SIDE_FILE_BYTES)?;
    let config_file = read_verified(&manifest.tokenizer.config, MAX_SIDE_FILE_BYTES)?;
    let special_tokens_map_file =
        read_verified(&manifest.tokenizer.special_tokens_map, MAX_SIDE_FILE_BYTES)?;
    let tokenizer_config_file =
        read_verified(&manifest.tokenizer.tokenizer_config, MAX_SIDE_FILE_BYTES)?;
    let corpus_bytes = read_verified(&manifest.corpus, MAX_SIDE_FILE_BYTES)?;

    validate_tokenizer_config(&tokenizer_config_file, manifest.max_tokens)?;
    // BPE dropout prevents admission from proving inference input fits the model window.
    if matches!(
        tokenizers::Tokenizer::from_bytes(&tokenizer_file)
            .map_err(|_| err("tokenizer.json is invalid"))?
            .get_model(),
        tokenizers::models::ModelWrapper::BPE(model)
            if model.dropout.is_some_and(|probability| probability > 0.0)
    ) {
        return Err(err(
            "tokenizer BPE dropout must be disabled for exact token counts",
        ));
    }
    let corpus = parse_corpus(&corpus_bytes, manifest.dims as usize)?;

    // The fingerprint must be derived from embedding-space fields, not manifest hashes.
    // Binding the fingerprint to verified artifact hashes prevents edits from preserving the lane identity.
    // Field checks run before fingerprint validation so each invalid field reports its own error.
    let expected = canonical_fingerprint(&manifest);
    if manifest.fingerprint != expected {
        return Err(err(format!(
            "manifest fingerprint does not match the canonical embedding-space fingerprint \
             (expected {expected})"
        )));
    }

    let certification_rows = limits.max_batch_items.max(1);
    // Every admitted position is certified with the shortest mismatching pair repeated across the batch, so that pair must fit `certification_rows` rows under the aggregate text cap; a corpus without one cannot certify the lane it ships with.
    let per_row_budget = limits.max_batch_text_bytes / certification_rows;
    let certifiable = shortest_mismatching_pair(&corpus)
        .is_some_and(|(a, b)| a.text.len().max(b.text.len()) <= per_row_budget);
    if !certifiable {
        return Err(err(format!(
            "corpus needs two items with differing expected vectors whose texts are at most \
             {per_row_budget} bytes each, so a {certification_rows}-row certification batch fits \
             max_batch_text_bytes"
        )));
    }
    Ok(VerifiedBundle {
        manifest,
        max_text_bytes: limits.max_text_bytes,
        max_batch_text_bytes: limits.max_batch_text_bytes,
        certification_rows,
        onnx,
        initializers,
        tokenizer_file,
        config_file,
        special_tokens_map_file,
        tokenizer_config_file,
        corpus,
    })
}

fn parse_manifest(bytes: &[u8]) -> Result<BundleManifest, BundleError> {
    // `serde_json::Value` retains the last duplicate key; the strict pass rejects duplicates instead.
    let value = crate::control::strict_json::parse(bytes)
        .map_err(|_| err("manifest is not strict JSON"))?;
    serde_json::from_value(value).map_err(|_| err("manifest schema invalid"))
}

/// The catalog-facing lane identity every published lane must satisfy, whether it comes from a manifest or from `ready_with_engine`.
/// These bounds also size the wire reservations: the model name and fingerprint lengths feed the vector-body reservation and the provenance cap bounds the `models.list` body.
pub(crate) fn validate_lane_identity(lane: &super::LaneInfo) -> Result<(), BundleError> {
    if lane.model.is_empty() || lane.model.len() > MAX_MODEL_NAME_BYTES {
        return Err(err("model name out of bounds"));
    }
    // The lane is CPU-only; the fixed provider string also bounds that field of the cached `models.list` body.
    if lane.execution_provider != "cpu" {
        return Err(err("execution provider must be cpu"));
    }
    validate_sha256_hex(&lane.fingerprint).map_err(err)?;
    if lane.dims == 0 || lane.dims as u64 > MAX_DIMS {
        return Err(err("dims out of bounds"));
    }
    if lane.max_tokens == 0 || u64::from(lane.max_tokens) > MAX_MAX_TOKENS {
        return Err(err("max_tokens out of bounds"));
    }
    if lane.table_epoch > MAX_TABLE_EPOCH {
        return Err(err("table_epoch out of bounds"));
    }
    if lane.recommended_rows == 0 || lane.recommended_token_budget == 0 {
        return Err(err("recommended batch policy must be nonzero"));
    }
    let provenance_bytes =
        serde_json::to_vec(&lane.provenance).map_err(|_| err("provenance serialization failed"))?;
    if provenance_bytes.len() > MAX_PROVENANCE_BYTES {
        return Err(err("provenance too large"));
    }
    Ok(())
}

fn validate_manifest(manifest: &BundleManifest) -> Result<(), BundleError> {
    if manifest.schema_version != 1 {
        return Err(err("unsupported manifest schema version"));
    }
    if manifest.model.is_empty() || manifest.model.len() > MAX_MODEL_NAME_BYTES {
        return Err(err("model name out of bounds"));
    }
    validate_sha256_hex(&manifest.fingerprint).map_err(err)?;
    if manifest.dims == 0 || manifest.dims > MAX_DIMS {
        return Err(err("dims out of bounds"));
    }
    if manifest.max_tokens == 0 || manifest.max_tokens > MAX_MAX_TOKENS {
        return Err(err("max_tokens out of bounds"));
    }
    if manifest.table_epoch > MAX_TABLE_EPOCH {
        return Err(err("table_epoch out of bounds"));
    }
    if !matches!(manifest.pooling.as_str(), "mean" | "cls") {
        return Err(err("unsupported pooling"));
    }
    if !matches!(
        manifest.quantization.as_str(),
        "none" | "static" | "dynamic"
    ) {
        return Err(err("unsupported quantization"));
    }
    manifest.selected_output()?;
    if manifest.recommended_batch.rows == 0 || manifest.recommended_batch.token_budget == 0 {
        return Err(err("recommended batch policy must be nonzero"));
    }
    if manifest.external_initializers.len() > MAX_EXTERNAL_INITIALIZERS {
        return Err(err("too many external initializers"));
    }
    let provenance_bytes = serde_json::to_vec(&manifest.provenance)
        .map_err(|_| err("provenance serialization failed"))?;
    if provenance_bytes.len() > MAX_PROVENANCE_BYTES {
        return Err(err("provenance too large"));
    }
    Ok(())
}

/// The full queue budget includes per-job key copies and per-item ID/hash charges in addition to item text.
/// `max_queued_request_bytes` counts text bytes only.
/// The startup budget must include `jobs::job_input_bytes` for each admitted job.
/// `jobs::job_input_bytes` includes both key copies, decoded ID/hash capacities, and admission-time metadata copies.
/// `max_queued_request_bytes` alone can permit scratch exhaustion because it excludes the per-job runtime charge.
/// The queue cap uses runtime accounting on worst-case-shaped inputs.
pub(crate) fn max_queued_input_bytes(limits: &LocalEmbeddingsLimits) -> Option<u64> {
    let worst_item = jobs::BatchItem {
        id: worst_decoded(jobs::MAX_ITEM_ID_BYTES),
        content_sha256: worst_decoded(jobs::CONTENT_SHA256_BYTES),
        // Text bytes are budgeted separately by `max_queued_request_bytes`.
        text: String::new(),
    };
    let key = canonical_key_shape();
    let per_item = u64::try_from(jobs::job_input_bytes("", std::slice::from_ref(&worst_item)))
        .expect("one item's charge fits u64");
    let per_job_key =
        u64::try_from(jobs::job_input_bytes(&key, &[])).expect("the key charge fits u64");
    let per_job = per_item
        .checked_mul(u64::try_from(limits.max_batch_items).ok()?)?
        .checked_add(per_job_key)?;
    let metadata = u64::try_from(limits.max_queued_jobs)
        .ok()?
        .checked_mul(per_job)?;
    limits.max_queued_request_bytes.checked_add(metadata)
}

/// The input charge includes `String` capacity, so decoded fields carry their worst retained capacity.
fn worst_decoded(len: usize) -> String {
    let mut decoded = String::with_capacity(len.saturating_mul(2));
    decoded.extend(std::iter::repeat_n('a', len));
    decoded
}

/// `protocol::is_lower_hex_64` admits only 64-byte request keys, so this shape has every admitted key's length.
fn canonical_key_shape() -> String {
    "a".repeat(super::protocol::CANONICAL_REQUEST_KEY_BYTES)
}

/// The worst retained charge for one completed job, computed by the runtime rule on the largest item shape.
fn max_retained_job_bytes(limits: &LocalEmbeddingsLimits) -> Option<u64> {
    jobs::max_retained_input_bytes(
        canonical_key_shape().len(),
        limits.max_batch_items,
        jobs::MAX_ITEM_ID_BYTES,
        jobs::CONTENT_SHA256_BYTES,
    )
    .and_then(|bytes| u64::try_from(bytes).ok())
}

pub(crate) fn max_retained_input_bytes(limits: &LocalEmbeddingsLimits) -> Option<u64> {
    u64::try_from(limits.max_retained_jobs)
        .ok()?
        .checked_mul(max_retained_job_bytes(limits)?)
}

/// The worst `embed.result` request charge, computed by the runtime rule on maximal decoded fields.
fn max_result_request_bytes() -> usize {
    super::owned_input_bytes(&super::protocol::Request::EmbedResult {
        job_id: worst_decoded(super::protocol::MAX_JOB_ID_BYTES),
        request_key: worst_decoded(canonical_key_shape().len()),
        cursor: Some(worst_decoded(super::protocol::MAX_CURSOR_BYTES)),
    })
}

pub(crate) fn validate_serving_limits(
    dims: usize,
    recommended_rows: usize,
    limits: &LocalEmbeddingsLimits,
) -> Result<(), BundleError> {
    validate_limits(limits)?;

    if recommended_rows > limits.max_batch_items {
        return Err(err(format!(
            "recommended batch rows ({recommended_rows}) exceed the host's max batch items ({})",
            limits.max_batch_items
        )));
    }

    let max_result_bytes = jobs::max_result_bytes(limits.max_batch_items, dims)
        .ok_or_else(|| err("maximum retained result size overflows"))?;
    if max_result_bytes > limits.max_retained_result_bytes {
        return Err(err(format!(
            "maximum batch result ({max_result_bytes} bytes) exceeds the host's retained-result \
             limit ({} bytes)",
            limits.max_retained_result_bytes
        )));
    }

    // `reserve_output` refuses any body above the frame limit, so a page the pager can build but the wire cannot carry would fail every `embed.result` poll with no cursor able to make progress.
    let wire_body_limit = crate::wire::MAX_BODY_LEN as usize;
    let worst_page_body = super::protocol::max_vector_body_bytes(dims, limits);
    if worst_page_body > wire_body_limit {
        return Err(err(format!(
            "worst-case result page ({worst_page_body} bytes) exceeds the wire body limit \
             ({wire_body_limit} bytes); lower max_page_encoded_bytes"
        )));
    }
    Ok(())
}

/// `LocalEmbeddingsLimits` validation is a pure function of the configured limits.
/// A `LocalEmbeddingsLimits` violation fails initialization as an operator configuration error.
/// Manifest dimensions or recommended rows that exceed configured limits degrade the lane.
pub(crate) fn validate_limits(limits: &LocalEmbeddingsLimits) -> Result<(), BundleError> {
    if limits.query_admission_permits().is_none() {
        return Err(err("query admission capacity exceeds the semaphore limit"));
    }
    if limits.max_text_bytes < 4 {
        return Err(err("host max text bytes must hold one UTF-8 code point"));
    }
    if limits.max_batch_items == 0 {
        return Err(err("host max batch items must be nonzero"));
    }
    if limits.max_batch_text_bytes < limits.max_text_bytes {
        return Err(err(
            "host max batch text bytes are below the advertised max text bytes",
        ));
    }
    if limits.max_retained_jobs == 0 {
        return Err(err("host retained job count must be nonzero"));
    }
    if limits.max_queued_jobs == 0 {
        return Err(err("host queued job count must be nonzero"));
    }
    if limits.retention.is_zero() {
        return Err(err("host result retention must be nonzero"));
    }
    if u64::try_from(limits.max_batch_text_bytes)
        .map(|max_batch_text_bytes| limits.max_queued_request_bytes < max_batch_text_bytes)
        .unwrap_or(true)
    {
        return Err(err(
            "host queued request bytes are below the max batch text bytes",
        ));
    }
    // Tokenizer tokens can span multiple UTF-8 bytes, so no universal token-to-byte conversion exists.

    // Retained metadata occupies a dedicated scratch-pool slice for the retention window.
    // The validator runs the retained-metadata reservation check after specific reservation checks so their diagnostics take precedence.
    let reservable_scratch =
        crate::config::SCRATCH_RESERVED_BYTES - crate::config::RETAINED_METADATA_RESERVED_BYTES;

    // Each embed.result request reserves result-page metadata from the scratch pool.
    // Result requests retain decoded job-ID and cursor capacity while reserving page metadata.
    // The validator rejects configurations whose result-page metadata and request charge exceed reservable_scratch; otherwise every embed.result poll returns queue_full.
    let page_meta_bytes = limits
        .page_item_bound()
        .saturating_mul(jobs::MAX_ITEM_ID_BYTES + jobs::CONTENT_SHA256_BYTES);
    let result_worst_case = page_meta_bytes.saturating_add(max_result_request_bytes());
    if result_worst_case as u64 > reservable_scratch {
        return Err(err(format!(
            "worst-case result-page metadata plus its request charge ({result_worst_case} \
             bytes) exceeds the reservable scratch ({} bytes); lower max_page_vectors \
             or max_batch_items",
            reservable_scratch
        )));
    }

    // Parse reservation precedes method decoding to avoid unaccounted allocations.
    // The parser applies the parse reservation's per-item term to every request because method decoding follows reservation.
    // JSON escaping expands one text byte to at most six bytes (`\u00XX`).
    // Each batch item adds an escaped ID, its hash, and field-skeleton overhead.
    // The preflight body maximum caps batch-item overhead.
    // The validator rejects configurations when the largest advertised body's parse reservation exceeds the scratch pool; otherwise an advertised request is unservable.
    const ESCAPED_BYTE_FACTOR: usize = 6;
    const ITEM_BODY_ENVELOPE_BYTES: usize = 2048;
    const BODY_ENVELOPE_BYTES: usize = 4096;
    let worst_query_body = super::protocol::MAX_BODY_BYTES.min(
        limits
            .max_text_bytes
            .saturating_mul(ESCAPED_BYTE_FACTOR)
            .saturating_add(BODY_ENVELOPE_BYTES),
    );
    let worst_batch_body = super::protocol::MAX_BODY_BYTES.min(
        limits
            .max_batch_text_bytes
            .saturating_mul(ESCAPED_BYTE_FACTOR)
            .saturating_add(
                limits
                    .max_batch_items
                    .saturating_mul(ITEM_BODY_ENVELOPE_BYTES),
            )
            .saturating_add(BODY_ENVELOPE_BYTES),
    );
    let mut worst_parse_reservation = 0u64;
    for worst_body in [worst_query_body, worst_batch_body] {
        let reservation = super::protocol::parse_reservation_bytes(worst_body, limits)
            .ok_or_else(|| err("the worst-case parse reservation overflows"))?;
        worst_parse_reservation = worst_parse_reservation.max(reservation as u64);
        if reservation as u64 > reservable_scratch {
            return Err(err(format!(
                "the parse reservation for a maximal advertised request ({reservation} bytes \
                 for a {worst_body}-byte body) exceeds the reservable scratch ({} bytes); \
                 lower max_batch_items or the text limits",
                reservable_scratch
            )));
        }
    }

    // The active query and every configured waiter must coexist with queued-batch memory and the largest parse reservation.
    // Queued-batch memory includes text bytes and the worst per-job key and metadata charge.
    let query_slots = limits
        .query_admission_permits()
        .and_then(|permits| u64::try_from(permits).ok())
        .ok_or_else(|| err("query admission capacity overflows"))?;
    let waiter_bound = limits
        .per_waiter_charge_bound()
        .ok_or_else(|| err("per-query resident charge bound overflows"))?;
    let queued_inputs = max_queued_input_bytes(limits)
        .ok_or_else(|| err("worst-case queued job input bytes overflow"))?;
    let required_scratch = query_slots
        .checked_mul(waiter_bound)
        .and_then(|queries| queries.checked_add(queued_inputs))
        .and_then(|used| used.checked_add(worst_parse_reservation))
        .ok_or_else(|| err("combined query and queue resident bound overflows"))?;
    if required_scratch > reservable_scratch {
        return Err(err(format!(
            "query admission capacity requires {required_scratch} scratch bytes but only \
             {reservable_scratch} are reservable; lower max_waiting_queries, \
             max_queued_jobs, max_queued_request_bytes, max_batch_items, or the text limits"
        )));
    }

    // The validator prevents retained metadata from exceeding its reserved scratch-pool slice.
    // Overflowing the retained-metadata reservation can starve the worst advertised request until expiry.
    // Completing batches can exhaust the retained-metadata reservation without new requests.
    let retained_worst = max_retained_input_bytes(limits)
        .ok_or_else(|| err("worst-case retained job metadata overflows"))?;
    if retained_worst > crate::config::RETAINED_METADATA_RESERVED_BYTES {
        return Err(err(format!(
            "worst-case retained job metadata ({retained_worst} bytes) exceeds its reserved \
             slice of the scratch pool ({} bytes); lower max_retained_jobs or max_batch_items",
            crate::config::RETAINED_METADATA_RESERVED_BYTES
        )));
    }
    let local_inputs = queued_inputs
        .checked_add(retained_worst)
        .ok_or_else(|| err("combined local input capacity overflows"))?;
    if local_inputs > tokio::sync::Semaphore::MAX_PERMITS as u64 {
        return Err(err(
            "combined local input capacity exceeds the permit limit",
        ));
    }
    local_inputs
        .checked_add(limits.max_retained_result_bytes)
        .ok_or_else(|| err("combined local input and retained result capacity overflows"))?;
    Ok(())
}

fn validate_artifact_ref(artifact: &ArtifactRef) -> Result<(), BundleError> {
    let name = &artifact.name;
    if name.is_empty() || name.len() > MAX_ARTIFACT_NAME_BYTES {
        return Err(err("artifact name out of bounds"));
    }
    // Artifact names must be bare file names because separators and dot-relative names could escape the bundle directory.
    // Such names are owner errors because request data cannot select them.
    if name.contains('/') || name.contains('\\') || name.contains('\0') {
        return Err(err("artifact name contains a path separator"));
    }
    if name == "." || name == ".." || name == "manifest.json" {
        return Err(err("artifact name is reserved"));
    }
    validate_sha256_hex(&artifact.sha256).map_err(err)
}

pub(crate) fn validate_sha256_hex(hash: &str) -> Result<(), &'static str> {
    if hash.len() != 64
        || !hash
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err("hash is not 64 lowercase hex characters");
    }
    if hash.bytes().all(|b| b == hash.as_bytes()[0]) {
        return Err("hash is a placeholder");
    }
    Ok(())
}

/// The lane fingerprint uses SHA-256 over a versioned, newline-joined `key=value` serialization.
/// The fingerprint excludes model name, provenance, and `recommended_batch` because they cannot change a served vector.
/// Length-prefixing initializer names prevents delimiters in legal filenames from forging fields.
pub fn canonical_fingerprint(manifest: &BundleManifest) -> String {
    let output = match (
        &manifest.output.name,
        manifest.output.index,
        manifest.output.only_one,
    ) {
        (Some(name), None, None) => format!("name:{name}"),
        (None, Some(index), None) => format!("index:{index}"),
        (None, None, Some(true)) => "only_one".to_owned(),
        _ => "unselected".to_owned(),
    };
    let mut lines = String::from("eidnara-local-embeddings-fingerprint-v1");
    let mut line = |key: &str, value: &str| {
        lines.push('\n');
        lines.push_str(key);
        lines.push('=');
        lines.push_str(value);
    };
    line("model_file", &manifest.model_file.sha256);
    for artifact in &manifest.external_initializers {
        line(
            "external_initializer",
            &format!(
                "{}:{}:{}",
                artifact.name.len(),
                artifact.name,
                artifact.sha256
            ),
        );
    }
    line("tokenizer", &manifest.tokenizer.tokenizer.sha256);
    line("config", &manifest.tokenizer.config.sha256);
    line(
        "special_tokens_map",
        &manifest.tokenizer.special_tokens_map.sha256,
    );
    line(
        "tokenizer_config",
        &manifest.tokenizer.tokenizer_config.sha256,
    );
    line("pooling", &manifest.pooling);
    line("quantization", &manifest.quantization);
    line("output", &output);
    line("max_tokens", &manifest.max_tokens.to_string());
    line("dims", &manifest.dims.to_string());
    line("table_epoch", &manifest.table_epoch.to_string());
    line("corpus", &manifest.corpus.sha256);
    sha256_hex(lines.as_bytes())
}

/// The reader must use the descriptor whose metadata was validated.
/// A second path lookup can read bytes whose type and length were never checked.
/// A path replacement can redirect the second lookup to a symlink or larger file.
#[derive(Debug)]
pub(crate) struct OpenRegularFile {
    pub(crate) file: std::fs::File,
    pub(crate) len: u64,
}

#[derive(Debug)]
pub(crate) enum OpenRegularFileError {
    /// The open or the descriptor stat failed; the errno separates absence (`ENOENT`) from a permission or descriptor-limit failure.
    Missing(rustix::io::Errno),
    NotRegular,
}

impl OpenRegularFile {
    pub(crate) fn read(self) -> std::io::Result<Vec<u8>> {
        let capacity = usize::try_from(self.len).map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::FileTooLarge,
                "file length exceeds the address space",
            )
        })?;
        let mut bytes = Vec::with_capacity(capacity);
        self.file.take(self.len).read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

/// Callers must read the checked descriptor so path replacement cannot change the bytes after validation.
pub(crate) fn open_regular_file(path: &Path) -> Result<OpenRegularFile, OpenRegularFileError> {
    let fd = rustix::fs::open(
        path,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
    )
    .map_err(|errno| {
        if errno == rustix::io::Errno::LOOP {
            OpenRegularFileError::NotRegular
        } else {
            OpenRegularFileError::Missing(errno)
        }
    })?;
    let file = std::fs::File::from(fd);
    let metadata = file.metadata().map_err(|error| {
        OpenRegularFileError::Missing(
            rustix::io::Errno::from_io_error(&error).unwrap_or(rustix::io::Errno::IO),
        )
    })?;
    if !metadata.is_file() {
        return Err(OpenRegularFileError::NotRegular);
    }
    Ok(OpenRegularFile {
        file,
        len: metadata.len(),
    })
}

fn open_artifact(dir: &Path, name: &str) -> Result<OpenRegularFile, BundleError> {
    let path: PathBuf = dir.join(name);
    // NOFOLLOW turns a symlink into an open failure rather than a redirect.
    // `O_NONBLOCK` prevents opening a planted FIFO from blocking.
    open_regular_file(&path).map_err(|error| match error {
        OpenRegularFileError::Missing(errno) => {
            err(format!("artifact is missing: {name} ({errno})"))
        }
        OpenRegularFileError::NotRegular => err(format!("artifact is not a regular file: {name}")),
    })
}

/// The reader limits reads to the checked length to bound allocation.
fn read_open_artifact(open: OpenRegularFile, name: &str) -> Result<Vec<u8>, BundleError> {
    open.read()
        .map_err(|_| err(format!("artifact read failed: {name}")))
}

fn read_verified_open(
    open: OpenRegularFile,
    artifact: &ArtifactRef,
    cap: u64,
) -> Result<Vec<u8>, BundleError> {
    let name = &artifact.name;
    if open.len > cap {
        return Err(err(format!("artifact exceeds its size bound: {name}")));
    }
    let bytes = read_open_artifact(open, name)?;
    if sha256_hex(&bytes) != artifact.sha256 {
        return Err(err(format!("artifact hash mismatch: {name}")));
    }
    Ok(bytes)
}

/// `total > budget` detects saturation only when `budget < u64::MAX`.
fn validate_weights_budget(
    lengths: impl IntoIterator<Item = u64>,
    budget: u64,
) -> Result<(), BundleError> {
    let mut total: u64 = 0;
    for length in lengths {
        total = total.saturating_add(length);
        if total > budget {
            return Err(err("model weights exceed the aggregate byte budget"));
        }
    }
    Ok(())
}

fn read_artifact(dir: &Path, name: &str, cap: u64) -> Result<Vec<u8>, BundleError> {
    let open = open_artifact(dir, name)?;
    if open.len > cap {
        return Err(err(format!("artifact exceeds its size bound: {name}")));
    }
    read_open_artifact(open, name)
}

fn reject_unlisted_entries(dir: &Path, listed: &[&str]) -> Result<(), BundleError> {
    let entries = std::fs::read_dir(dir).map_err(|_| err("bundle directory read failed"))?;
    for entry in entries {
        let entry = entry.map_err(|_| err("bundle directory read failed"))?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            return Err(err("bundle contains a non-UTF-8 entry"));
        };
        if !listed.contains(&name) {
            return Err(err(format!("bundle contains an unlisted entry: {name}")));
        }
    }
    Ok(())
}

fn validate_tokenizer_config(bytes: &[u8], max_tokens: u64) -> Result<(), BundleError> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| err("tokenizer_config is not JSON"))?;
    let declared = value
        .get("model_max_length")
        .and_then(serde_json::Value::as_number)
        .ok_or_else(|| err("tokenizer_config lacks model_max_length"))?;
    // Values at least `max_tokens` do not impose a stricter tokenizer limit.
    // The validator rejects lower tokenizer ceilings so the manifest defines the truncation limit.
    let below_manifest = match declared.as_u64() {
        Some(declared) => declared < max_tokens,
        // The validator rejects `8192.5` rather than treating it as at least `8192`.
        None => {
            let declared = declared
                .as_f64()
                .ok_or_else(|| err("tokenizer_config model_max_length is not a number"))?;
            if declared.is_finite() && declared.fract() != 0.0 {
                return Err(err("tokenizer_config model_max_length is not an integer"));
            }
            !declared.is_finite() || declared < max_tokens as f64
        }
    };
    if below_manifest {
        return Err(err(
            "tokenizer_config model_max_length is below manifest max_tokens",
        ));
    }
    if value
        .get("pad_token")
        .and_then(serde_json::Value::as_str)
        .is_none()
    {
        return Err(err("tokenizer_config lacks pad_token"));
    }
    Ok(())
}

fn parse_corpus(bytes: &[u8], dims: usize) -> Result<Corpus, BundleError> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawCorpus {
        tolerance: f32,
        items: Vec<RawItem>,
    }
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct RawItem {
        text: String,
        expected: Vec<f32>,
    }

    let raw: RawCorpus = serde_json::from_slice(bytes).map_err(|_| err("corpus schema invalid"))?;
    if !(raw.tolerance.is_finite() && raw.tolerance > 0.0 && raw.tolerance <= 0.1) {
        return Err(err("corpus tolerance out of bounds"));
    }
    if raw.items.is_empty() || raw.items.len() > MAX_CORPUS_ITEMS {
        return Err(err("corpus item count out of bounds"));
    }
    let mut items = Vec::with_capacity(raw.items.len());
    for item in raw.items {
        if item.text.is_empty() || item.text.len() > MAX_CORPUS_TEXT_BYTES {
            return Err(err("corpus text out of bounds"));
        }
        if item.expected.len() != dims || item.expected.iter().any(|v| !v.is_finite()) {
            return Err(err("corpus expected vector invalid"));
        }
        // A non-unit expectation cannot certify a unit-normalized output: at high dimensions an all-zero vector matches any dense unit vector elementwise within a loose tolerance.
        let norm = item
            .expected
            .iter()
            .map(|v| f64::from(*v).powi(2))
            .sum::<f64>()
            .sqrt();
        if (norm - 1.0).abs() > UNIT_NORM_TOLERANCE {
            return Err(err("corpus expected vector is not unit-normalized"));
        }
        items.push(CorpusItem {
            text: item.text,
            expected: item.expected,
        });
    }
    // Multi-row certification detects a row-permuting graph only when the batch holds two rows with different expectations; identical expectations would pass in any order.
    let distinct_pair_exists = items.iter().enumerate().any(|(index, first)| {
        items[index + 1..]
            .iter()
            .any(|second| certification_mismatch(&first.expected, &second.expected, raw.tolerance))
    });
    if !distinct_pair_exists {
        return Err(err(
            "corpus needs two items whose expected vectors differ beyond the tolerance",
        ));
    }
    Ok(Corpus {
        tolerance: raw.tolerance,
        items,
    })
}

/// The mismatching pair with the smallest longer text, so labeled batches fit the most rows under the aggregate cap.
pub(crate) fn shortest_mismatching_pair(corpus: &Corpus) -> Option<(&CorpusItem, &CorpusItem)> {
    let mut best: Option<(&CorpusItem, &CorpusItem)> = None;
    for (index, first) in corpus.items.iter().enumerate() {
        for second in &corpus.items[index + 1..] {
            if !certification_mismatch(&first.expected, &second.expected, corpus.tolerance) {
                continue;
            }
            let longer = first.text.len().max(second.text.len());
            if best.is_none_or(|(a, b)| longer < a.text.len().max(b.text.len())) {
                best = Some((first, second));
            }
        }
    }
    best
}

/// The certification criterion: two unit vectors match when every component is within `tolerance` and their cosine similarity is within `tolerance` of 1.
/// Componentwise drift alone admits orthogonal unit vectors at high dimensions, and cosine alone admits a few large single-component errors, so both must hold.
/// The cosine is normalized by both norms because each side may sit up to `UNIT_NORM_TOLERANCE` from 1.
/// The same criterion decides whether two corpus expectations are distinct enough to detect a row permutation.
pub(crate) fn certification_mismatch(got: &[f32], expected: &[f32], tolerance: f32) -> bool {
    if got.len() != expected.len() {
        return true;
    }
    let componentwise_drift = got
        .iter()
        .zip(expected)
        .any(|(g, e)| (g - e).abs() > tolerance);
    let (dot, got_sq, expected_sq) =
        got.iter()
            .zip(expected)
            .fold((0.0f64, 0.0f64, 0.0f64), |(dot, g_sq, e_sq), (g, e)| {
                let (g, e) = (f64::from(*g), f64::from(*e));
                (dot + g * e, g_sq + g * g, e_sq + e * e)
            });
    let cosine = dot / (got_sq.sqrt() * expected_sq.sqrt());
    componentwise_drift || cosine < 1.0 - f64::from(tolerance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizer_ceiling_must_be_an_integer_at_or_above_the_manifest_limit() {
        let cases: [(&[u8], Result<(), &str>); 5] = [
            (
                br#"{"model_max_length":1000000000000000019884624838656,"pad_token":"[PAD]"}"#,
                Ok(()),
            ),
            (
                br#"{"model_max_length":8192.0,"pad_token":"[PAD]"}"#,
                Ok(()),
            ),
            (
                br#"{"model_max_length":4096,"pad_token":"[PAD]"}"#,
                Err("tokenizer_config model_max_length is below manifest max_tokens"),
            ),
            (
                br#"{"model_max_length":8192.5,"pad_token":"[PAD]"}"#,
                Err("tokenizer_config model_max_length is not an integer"),
            ),
            (
                br#"{"model_max_length":16384.25,"pad_token":"[PAD]"}"#,
                Err("tokenizer_config model_max_length is not an integer"),
            ),
        ];
        for (body, expected) in cases {
            assert_eq!(
                validate_tokenizer_config(body, 8192).map_err(|error| error.0),
                expected.map_err(str::to_owned),
                "{}",
                String::from_utf8_lossy(body)
            );
        }
    }

    fn manifest() -> BundleManifest {
        let artifact = |name: &str| ArtifactRef {
            name: name.to_owned(),
            sha256: sha256_hex(name.as_bytes()),
        };
        BundleManifest {
            schema_version: 1,
            model: "test-model".to_owned(),
            fingerprint: sha256_hex(b"fingerprint"),
            table_epoch: 1,
            dims: 8,
            pooling: "mean".to_owned(),
            quantization: "none".to_owned(),
            output: OutputSelector {
                name: Some("last_hidden_state".to_owned()),
                index: None,
                only_one: None,
            },
            max_tokens: 8,
            provenance: serde_json::Value::Null,
            recommended_batch: RecommendedBatch {
                rows: 1,
                token_budget: 8,
            },
            model_file: artifact("model.onnx"),
            external_initializers: vec![artifact("first.bin"), artifact("second.bin")],
            tokenizer: TokenizerRefs {
                tokenizer: artifact("tokenizer.json"),
                config: artifact("config.json"),
                special_tokens_map: artifact("special_tokens_map.json"),
                tokenizer_config: artifact("tokenizer_config.json"),
            },
            corpus: artifact("corpus.json"),
        }
    }

    fn validate_test_serving(
        manifest: &BundleManifest,
        limits: &LocalEmbeddingsLimits,
    ) -> Result<(), BundleError> {
        validate_serving_limits(
            manifest.dims as usize,
            manifest.recommended_batch.rows as usize,
            limits,
        )
    }

    #[test]
    fn fingerprint_binds_initializer_names_to_their_hashes() {
        let mut manifest = manifest();

        let hashes_before: Vec<_> = manifest
            .external_initializers
            .iter()
            .map(|artifact| artifact.sha256.clone())
            .collect();
        let fingerprint_before = canonical_fingerprint(&manifest);
        let (first, rest) = manifest
            .external_initializers
            .split_first_mut()
            .expect("test manifest has initializers");
        std::mem::swap(&mut first.name, &mut rest[0].name);

        assert_eq!(
            hashes_before,
            manifest
                .external_initializers
                .iter()
                .map(|artifact| artifact.sha256.clone())
                .collect::<Vec<_>>()
        );
        assert_ne!(fingerprint_before, canonical_fingerprint(&manifest));
    }

    #[test]
    fn every_artifact_hash_and_embedding_scalar_participates_in_the_fingerprint() {
        let baseline = manifest();
        let before = canonical_fingerprint(&baseline);
        let replacement = sha256_hex(b"replaced");
        // Every field is named so a new field fails to compile until one of the two tables
        // below classifies it as a fingerprint input or as excluded.
        let BundleManifest {
            schema_version: _,
            model: _,
            fingerprint: _,
            table_epoch: _,
            dims: _,
            pooling: _,
            quantization: _,
            output: _,
            max_tokens: _,
            provenance: _,
            recommended_batch: _,
            model_file: _,
            external_initializers: _,
            tokenizer: _,
            corpus: _,
        } = &baseline;
        // Each entry changes one artifact hash, one initializer name, or one
        // embedding-space scalar and nothing else, so an input the pre-image omits leaves
        // the fingerprint equal to `before`.
        type Mutation = (&'static str, fn(&mut BundleManifest, &str));
        let fields: [Mutation; 20] = [
            ("model_file", |m, h| m.model_file.sha256 = h.to_owned()),
            ("external_initializers[0].sha256", |m, h| {
                m.external_initializers[0].sha256 = h.to_owned()
            }),
            ("external_initializers[1].sha256", |m, h| {
                m.external_initializers[1].sha256 = h.to_owned()
            }),
            ("external_initializers[0].name", |m, _| {
                m.external_initializers[0].name = "renamed-first.bin".to_owned()
            }),
            ("external_initializers[1].name", |m, _| {
                m.external_initializers[1].name = "renamed-second.bin".to_owned()
            }),
            // A non-ASCII name participates like an ASCII one. Its byte length (12) differs
            // from its character count (11), but with `:`-free hex hashes both prefixes are
            // injective, so this case pins participation, not the choice of prefix.
            ("external_initializers[0].name (multibyte)", |m, _| {
                let name = "w\u{eb}ights.bin";
                assert_eq!(name.len(), 12);
                assert_eq!(name.chars().count(), 11);
                m.external_initializers[0].name = name.to_owned();
            }),
            ("tokenizer.tokenizer", |m, h| {
                m.tokenizer.tokenizer.sha256 = h.to_owned()
            }),
            ("tokenizer.config", |m, h| {
                m.tokenizer.config.sha256 = h.to_owned()
            }),
            ("tokenizer.special_tokens_map", |m, h| {
                m.tokenizer.special_tokens_map.sha256 = h.to_owned()
            }),
            ("tokenizer.tokenizer_config", |m, h| {
                m.tokenizer.tokenizer_config.sha256 = h.to_owned()
            }),
            ("corpus", |m, h| m.corpus.sha256 = h.to_owned()),
            ("pooling", |m, _| m.pooling = "cls".to_owned()),
            ("quantization", |m, _| m.quantization = "static".to_owned()),
            ("output.name", |m, _| {
                m.output.name = Some("sentence_embedding".to_owned())
            }),
            ("output.index", |m, _| {
                m.output.name = None;
                m.output.index = Some(1);
            }),
            // The same selector tag with a different index value: the numeric value itself
            // must move the fingerprint, not only the tag.
            ("output.index=2", |m, _| {
                m.output.name = None;
                m.output.index = Some(2);
            }),
            ("output.only_one", |m, _| {
                m.output.name = None;
                m.output.only_one = Some(true);
            }),
            ("max_tokens", |m, _| m.max_tokens += 1),
            ("dims", |m, _| m.dims += 1),
            ("table_epoch", |m, _| m.table_epoch += 1),
        ];
        let mut seen = std::collections::BTreeSet::from([before.clone()]);
        for (name, mutate) in fields {
            let mut manifest = baseline.clone();
            mutate(&mut manifest, &replacement);
            // The test exercises manifest validation through `validate_manifest` on the
            // in-memory manifest.
            validate_manifest(&manifest)
                .unwrap_or_else(|error| panic!("{name} left the manifest invalid: {error:?}"));
            let after = canonical_fingerprint(&manifest);
            assert_ne!(
                before, after,
                "{name} does not participate in the fingerprint"
            );
            assert!(
                seen.insert(after),
                "{name} yields the same fingerprint as another field"
            );
        }

        // Fields the pre-image excludes by design: `fingerprint` is the value the pre-image
        // is compared against, `schema_version` is fixed by validation, artifact names
        // other than the initializers' are resolved from the bundle directory, and the
        // remaining fields describe serving, not the embedding space. Each entry changes
        // one excluded field and asserts the fingerprint is unchanged.
        let excluded: [Mutation; 12] = [
            ("schema_version", |m, _| m.schema_version += 1),
            ("model", |m, _| m.model.push('x')),
            ("fingerprint", |m, h| m.fingerprint = h.to_owned()),
            ("provenance", |m, _| {
                m.provenance = serde_json::json!({"source": "elsewhere"})
            }),
            ("recommended_batch.rows", |m, _| {
                m.recommended_batch.rows += 1
            }),
            ("recommended_batch.token_budget", |m, _| {
                m.recommended_batch.token_budget += 1
            }),
            ("model_file.name", |m, _| m.model_file.name.push('x')),
            ("tokenizer.tokenizer.name", |m, _| {
                m.tokenizer.tokenizer.name.push('x')
            }),
            ("tokenizer.config.name", |m, _| {
                m.tokenizer.config.name.push('x')
            }),
            ("tokenizer.special_tokens_map.name", |m, _| {
                m.tokenizer.special_tokens_map.name.push('x')
            }),
            ("tokenizer.tokenizer_config.name", |m, _| {
                m.tokenizer.tokenizer_config.name.push('x')
            }),
            ("corpus.name", |m, _| m.corpus.name.push('x')),
        ];
        for (name, mutate) in excluded {
            let mut manifest = baseline.clone();
            mutate(&mut manifest, &replacement);
            assert_eq!(
                before,
                canonical_fingerprint(&manifest),
                "{name} must not participate in the fingerprint"
            );
        }
    }

    #[test]
    fn maximum_batch_result_must_fit_retention() {
        let mut manifest = manifest();
        manifest.dims = MAX_DIMS;
        manifest.recommended_batch.rows = 64;
        let mut limits = LocalEmbeddingsLimits::default();
        let exact = jobs::max_result_bytes(limits.max_batch_items, manifest.dims as usize)
            .expect("bounded result size");

        assert!(limits.max_retained_result_bytes >= exact);
        assert!(validate_test_serving(&manifest, &limits).is_ok());

        limits.max_retained_result_bytes = exact;
        assert!(validate_test_serving(&manifest, &limits).is_ok());

        limits.max_retained_result_bytes = exact - 1;
        let error = validate_test_serving(&manifest, &limits)
            .expect_err("one byte below the maximum result is invalid");
        assert!(error.0.contains("maximum batch result"));
    }

    #[test]
    fn a_page_bound_above_the_scratch_pool_is_rejected() {
        let manifest = manifest();
        let per_item = (jobs::MAX_ITEM_ID_BYTES + jobs::CONTENT_SHA256_BYTES) as u64;
        let boundary = (crate::config::SCRATCH_RESERVED_BYTES / per_item) as usize;
        let limits = LocalEmbeddingsLimits {
            max_page_vectors: boundary,
            max_batch_items: boundary,
            max_retained_result_bytes: u64::MAX,
            ..LocalEmbeddingsLimits::default()
        };
        let error = validate_test_serving(&manifest, &limits)
            .expect_err("a page bound above the scratch pool is a permanent outage");
        assert!(error.0.contains("result-page metadata"));

        let limits = LocalEmbeddingsLimits {
            max_page_vectors: boundary,
            ..LocalEmbeddingsLimits::default()
        };
        assert!(validate_test_serving(&manifest, &limits).is_ok());
    }

    #[test]
    fn an_unservable_advertised_request_is_rejected_at_startup() {
        let manifest = manifest();
        let limits = LocalEmbeddingsLimits {
            max_text_bytes: 8 * 1024 * 1024,
            max_batch_items: 131_073,
            max_retained_result_bytes: u64::MAX,
            ..LocalEmbeddingsLimits::default()
        };
        let error = validate_test_serving(&manifest, &limits)
            .expect_err("an unservable advertised request is a permanent outage");
        assert!(error.0.contains("parse reservation"));

        let limits = LocalEmbeddingsLimits {
            max_text_bytes: 2 * 1024 * 1024,
            max_queued_jobs: 32,
            ..LocalEmbeddingsLimits::default()
        };
        assert!(validate_test_serving(&manifest, &limits).is_ok());
    }

    #[test]
    fn a_result_page_above_the_wire_body_limit_is_rejected_at_startup() {
        use super::super::protocol::max_vector_body_bytes;
        let mut manifest = manifest();
        manifest.dims = MAX_DIMS;
        let dims = MAX_DIMS as usize;
        let wire_limit = crate::wire::MAX_BODY_LEN as usize;

        let limits = LocalEmbeddingsLimits::default();
        assert!(max_vector_body_bytes(dims, &limits) < wire_limit);
        assert!(validate_test_serving(&manifest, &limits).is_ok());

        // A page cap equal to the frame leaves no room for the body envelope.
        let limits = LocalEmbeddingsLimits {
            max_page_encoded_bytes: wire_limit,
            ..LocalEmbeddingsLimits::default()
        };
        let error = validate_test_serving(&manifest, &limits)
            .expect_err("a page the wire cannot carry is a permanent outage");
        assert!(error.0.contains("wire body limit"), "{}", error.0);

        // The largest cap that still fits validates; one more byte fails.
        let fixed = max_vector_body_bytes(dims, &limits) - wire_limit;
        let limits = LocalEmbeddingsLimits {
            max_page_encoded_bytes: wire_limit - fixed,
            ..LocalEmbeddingsLimits::default()
        };
        assert!(validate_test_serving(&manifest, &limits).is_ok());
        let limits = LocalEmbeddingsLimits {
            max_page_encoded_bytes: wire_limit - fixed + 1,
            ..LocalEmbeddingsLimits::default()
        };
        assert!(validate_test_serving(&manifest, &limits).is_err());
    }

    #[test]
    fn an_oversized_retention_set_is_rejected_at_startup() {
        let manifest = manifest();
        let limits = LocalEmbeddingsLimits {
            max_batch_items: 150,
            max_batch_text_bytes: 1024 * 1024,
            ..LocalEmbeddingsLimits::default()
        };
        let error = validate_test_serving(&manifest, &limits)
            .expect_err("an oversized retention set is a permanent outage");
        assert!(error.0.contains("retained job metadata"));

        let limits = LocalEmbeddingsLimits {
            max_batch_items: 150,
            max_batch_text_bytes: 1024 * 1024,
            max_retained_jobs: 32,
            ..LocalEmbeddingsLimits::default()
        };
        assert!(validate_test_serving(&manifest, &limits).is_ok());
    }

    #[test]
    fn zero_job_and_retention_counts_are_rejected() {
        for (mutate, fragment) in [
            (
                (|limits: &mut LocalEmbeddingsLimits| limits.max_retained_jobs = 0)
                    as fn(&mut LocalEmbeddingsLimits),
                "retained job count",
            ),
            (|limits| limits.max_queued_jobs = 0, "queued job count"),
            (
                |limits| limits.retention = std::time::Duration::ZERO,
                "result retention",
            ),
        ] {
            let mut limits = LocalEmbeddingsLimits::default();
            mutate(&mut limits);
            let error = validate_limits(&limits).expect_err("a zero limit disables the lane");
            assert!(
                error.0.contains(fragment),
                "reason {:?} does not mention {fragment:?}",
                error.0
            );
        }
        assert!(validate_limits(&LocalEmbeddingsLimits::default()).is_ok());
    }

    #[test]
    fn weights_budget_accepts_up_to_and_rejects_over_the_cap() {
        assert!(validate_weights_budget([], 10).is_ok());
        assert!(validate_weights_budget([4, 6], 10).is_ok());
        assert!(validate_weights_budget([4, 7], 10).is_err());
        assert!(validate_weights_budget([11], 10).is_err());
        assert!(validate_weights_budget(vec![1u64; 16], 10).is_err());
        // The sum saturates instead of wrapping, so two maximal sizes stay over the cap.
        assert!(validate_weights_budget([u64::MAX, u64::MAX], u64::MAX - 1).is_err());
    }

    #[test]
    fn a_read_cannot_exceed_the_length_its_own_descriptor_validated() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("artifact.bin");
        std::fs::write(&path, b"small").expect("write");

        let open = open_artifact(dir.path(), "artifact.bin").expect("open");
        assert_eq!(open.len, 5);

        std::fs::write(&path, vec![b'x'; 1 << 20]).expect("grow");

        let bytes = read_open_artifact(open, "artifact.bin").expect("read");
        assert_eq!(bytes.len(), 5, "the read is capped at the validated length");
    }

    #[test]
    fn a_symlinked_artifact_never_opens() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::write(dir.path().join("target.bin"), b"payload").expect("write");
        std::os::unix::fs::symlink("target.bin", dir.path().join("artifact.bin")).expect("symlink");

        let error = open_artifact(dir.path(), "artifact.bin").expect_err("symlink is refused");
        assert!(
            error.0.contains("not a regular file"),
            "reason {:?} does not name the file-type refusal",
            error.0
        );
    }
}
