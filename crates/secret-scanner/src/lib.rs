#![forbid(unsafe_code)]

//! Deterministic secret scanning backed by an embedded, shared rule set.
//!
//! Construction validates resource limits and binds a semantic digest to rules,
//! profile, and limits. Embedded rules and default-profile digests initialize
//! once and are shared across threads.

#[cfg(test)]
mod anchor_proof;
mod api;
mod evaluator;
mod rules;

pub use api::{
    ConstructionError, Finding, LimitExhausted, MAX_INPUT_BYTES, MAX_LOCAL_CONTEXT_BYTES,
    MAX_MATCH_BYTES, MAX_RULE_RADIUS, RuleSource, ScanError, ScanLimits, ScanProfile, ScanReport,
    ScannerRevision, TextSpan,
};
pub use rules::{CONSERVATIVE_OVERLAY_SHA256, UPSTREAM_CORPUS_SHA256};

use evaluator::{Build, evaluate, evaluate_as};
use rules::RuleSet;
use std::sync::{Arc, LazyLock};

static EMBEDDED_RULES: LazyLock<Result<Arc<RuleSet>, ConstructionError>> =
    LazyLock::new(|| RuleSet::from_embedded().map(Arc::new));
// Each profile owns its own cell, so constructing one profile never initializes the other profile's digest.
static CONSERVATIVE_DIGEST: LazyLock<Result<[u8; 32], ConstructionError>> =
    LazyLock::new(|| default_limits_digest(ScanProfile::Conservative));
static COMPREHENSIVE_DIGEST: LazyLock<Result<[u8; 32], ConstructionError>> =
    LazyLock::new(|| default_limits_digest(ScanProfile::Comprehensive));

fn default_limits_digest(profile: ScanProfile) -> Result<[u8; 32], ConstructionError> {
    let rules = EMBEDDED_RULES.as_ref().map_err(|error| *error)?;
    rules.semantic_digest(profile, ScanLimits::default())
}

pub struct Scanner {
    rules: Arc<RuleSet>,
    profile: ScanProfile,
    limits: ScanLimits,
    semantic_digest: [u8; 32],
}

impl Scanner {
    /// Uses default resource limits and the profile-specific cached semantic digest.
    ///
    /// Returns [`ConstructionError`] when embedded rules or their semantic digest
    /// cannot be constructed.
    pub fn new(profile: ScanProfile) -> Result<Self, ConstructionError> {
        Self::with_limits(profile, ScanLimits::default())
    }

    /// Validates resource limits before binding them into scanner semantics.
    ///
    /// Default limits reuse a lazily cached digest per profile. Custom limits
    /// compute their digest during construction. Invalid limits or rules return
    /// [`ConstructionError`].
    pub fn with_limits(
        profile: ScanProfile,
        limits: ScanLimits,
    ) -> Result<Self, ConstructionError> {
        limits.validate()?;
        let rules = EMBEDDED_RULES
            .as_ref()
            .map(Arc::clone)
            .map_err(|error| *error)?;
        let semantic_digest = if limits == ScanLimits::default() {
            let cached = match profile {
                ScanProfile::Conservative => &CONSERVATIVE_DIGEST,
                ScanProfile::Comprehensive => &COMPREHENSIVE_DIGEST,
            };
            cached.as_ref().copied().map_err(|error| *error)?
        } else {
            rules.semantic_digest(profile, limits)?
        };
        Ok(Self {
            rules,
            profile,
            limits,
            semantic_digest,
        })
    }

    /// Scans UTF-8 input under the configured profile and limits.
    ///
    /// Returns [`ScanError`] only for input over the byte ceiling or an invalid span.
    /// Exhausting `max_candidates` or `max_work_bytes`, or skipping a candidate over `MAX_MATCH_BYTES`, returns `Ok` with `ScanReport::limits_hit` set, so callers must inspect it before treating an empty finding list as clean.
    pub fn scan(&self, input: &str) -> Result<ScanReport, ScanError> {
        evaluate(
            &self.rules,
            self.profile,
            self.limits,
            self.semantic_digest,
            input,
        )
    }

    /// [`Self::scan`] of the beginning of a longer text. A named value in quotes that is still open
    /// at the end of `input` is in [`ScanReport::skipped`] as one that closes there would be, where it
    /// is over [`MAX_MATCH_BYTES`].
    pub fn scan_cut(&self, input: &str) -> Result<ScanReport, ScanError> {
        let mut report = self.scan(input)?;
        evaluator::skip_open_values(&self.rules, self.profile, self.limits, input, &mut report)?;
        Ok(report)
    }

    /// Scans as the build before this one did, down to the limits it stops at. The report
    /// carries this scanner's digest.
    pub fn scan_earlier(&self, input: &str) -> Result<ScanReport, ScanError> {
        evaluate_as(
            &self.rules,
            self.profile,
            self.limits,
            self.semantic_digest,
            Build::Earlier,
            input,
        )
    }

    /// Identifies the rule semantics, profile, and limits used for findings.
    #[must_use]
    pub fn semantic_digest(&self) -> [u8; 32] {
        self.semantic_digest
    }

    /// Reports which rule profile controls evaluation.
    #[must_use]
    pub fn profile(&self) -> ScanProfile {
        self.profile
    }

    /// Reports the scanner API and rule-semantics revision without running a
    /// scan; `context-core` writes it into durable audit receipts.
    #[must_use]
    pub const fn revision(&self) -> ScannerRevision {
        api::REVISION
    }
}

// The crate doc promises the rule set is shared across threads; a future non-`Sync` field would break that promise silently without this check.
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<Scanner>();
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanners_share_compiled_embedded_rules() {
        let first = Scanner::new(ScanProfile::Conservative).unwrap();
        let second = Scanner::new(ScanProfile::Comprehensive).unwrap();
        assert!(Arc::ptr_eq(&first.rules, &second.rules));
    }
}
