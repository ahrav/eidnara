//! Inventory of production harness inputs, authored as source.
//!
//! The closure manifests and the lock file are committed under `release/`.
//! Every harness closure of the lock is qualified; the lock's `production_qualified`
//! stays `false` until offline oracle evidence is recorded. Each closure digest
//! is what `host_runtime::harness_closure::manifest_digest` computes for its
//! manifest, and `tests/release_contract_conformance.rs` holds the digests,
//! the lock, and the manifests together. The `eidnara-host` binary serves the
//! manifest bytes and publishes the lock digest.

use std::sync::OnceLock;

use sha2::{Digest, Sha256};

/// The committed production-inputs lock, byte for byte.
pub const PRODUCTION_INPUTS_LOCK_JSON: &str =
    include_str!("../../../release/production-inputs.lock.json");

/// SHA-256 hex digest of `release/production-inputs.lock.json` over its full
/// bytes, trailing newline included; release tooling digests the lock whole
/// and the contract trimmed.
pub fn production_inputs_lock_sha256() -> &'static str {
    static DIGEST: OnceLock<String> = OnceLock::new();
    DIGEST.get_or_init(|| {
        format!(
            "{:x}",
            Sha256::digest(PRODUCTION_INPUTS_LOCK_JSON.as_bytes())
        )
    })
}

/// `(harness, canonical manifest digest, manifest JSON)` for every qualified closure, in the lock's order: the first
/// of each harness, then its `also_qualified`.
pub const QUALIFIED_HARNESS_CLOSURES: &[(&str, &str, &str)] = &[
    (
        "opencode",
        "e6d62f8390f77c3f22b53484548fe001f93af11b711f536d838655a4c5a82390",
        include_str!("../../../release/harness-closures/opencode-linux-x64-1.19.6.json"),
    ),
    (
        "pi",
        "285c8a7ba623724392db6d3a2582e0f2f3082495f5dfc8d45d18cbb549314f72",
        include_str!("../../../release/harness-closures/pi-linux-x64-1.10.0-node-24.24.0.json"),
    ),
    (
        "pi",
        "e7863d2655eec9c876afb9a67e9f99c272df71f5217d3440c15ed30976775a29",
        include_str!("../../../release/harness-closures/pi-linux-x64-1.11.0-node-24.24.0.json"),
    ),
    (
        "pi",
        "216eca5d596de8012e477fa761e3e1728ffa62371ef060c510fee3e4495d4555",
        include_str!("../../../release/harness-closures/pi-linux-x64-1.12.0-node-24.24.0.json"),
    ),
];
