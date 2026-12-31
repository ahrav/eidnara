//! The words of the contract that a run's answers held, which the report lists.
//!
//! A word is counted by its operation and its kind, as `find outcome complete` or `read label inferred`: a refusal word,
//! an outcome word, a gap, a freshness, a label, a scope, a retention class and the reason of an operation that a binding
//! does not serve. A word that this crate never encodes, as an unknown word's fallback, is not counted.

use std::collections::BTreeMap;
use std::time::Duration;

use portable_contract::{
    Attribution, BindAnswer, BindBody, BindRequest, CaptureAnswer, CaptureBody, CaptureOutcome,
    Coverage, EndAnswer, EndBody, EndRequest, FindAnswer, FindBody, FindRequest, Label, LeasedWork,
    ReachAnswer, ReachBody, ReachRequest, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal,
    WriteAnswer, WriteBody, WriteOutcome, WriteRequest,
};
use serde::Serialize;
use serde_json::Value;

use crate::case::Quotation;
use crate::provider::{
    Opened, Provider, ProviderError, Sent, SentCapture, Statement, StoreState, Stored,
};

/// A provider that hands each call on to the run's provider and counts the words of each answer.
pub(crate) struct Drawn<'p> {
    inner: &'p mut dyn Provider,
    /// For each word, by its operation and kind, the count of the places of the run's answers that held it.
    pub(crate) words: BTreeMap<String, u64>,
}

impl<'p> Drawn<'p> {
    pub(crate) fn new(inner: &'p mut dyn Provider) -> Self {
        let words = BTreeMap::new();
        Self { inner, words }
    }

    fn said(&mut self, operation: &str, kind: &str, word: &str) {
        let word = format!("{operation} {kind} {word}");
        *self.words.entry(word).or_default() += 1;
    }

    /// Counts a word as its line encodes it, and none where it is never encoded.
    fn word<T: Serialize>(&mut self, operation: &str, kind: &str, word: &T) {
        if let Ok(Value::String(word)) = serde_json::to_value(word) {
            self.said(operation, kind, &word);
        }
    }

    fn refusal(&mut self, operation: &str, refusal: Refusal) {
        self.word(operation, "refusal", &refusal);
    }

    fn label(&mut self, operation: &str, label: Option<Label>) {
        if let Some(label) = label {
            self.word(operation, "label", &label);
        }
    }

    fn scope(&mut self, operation: &str, attribution: &Attribution) {
        self.word(operation, "scope", &attribution.scope);
    }
}

impl Provider for Drawn<'_> {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn passed_over(&self) -> Vec<String> {
        self.inner.passed_over()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let answer = self.inner.bind(gateway, request)?;
        match &answer.body {
            BindBody::Refused { refusal, .. } => self.refusal("bind", *refusal),
            BindBody::Bound {
                capabilities,
                unsupported,
                ..
            } => {
                self.said("bind", "outcome", "bound");
                for capability in capabilities {
                    if let Some(retention) = capability.retention {
                        self.word("bind", "retention", &retention);
                    }
                }
                for entry in unsupported {
                    self.word("bind", "unsupported_reason", &entry.reason);
                }
            }
        }
        Ok(answer)
    }
    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let answer = self.inner.reach(gateway, request)?;
        match &answer.body {
            ReachBody::Refused { refusal } => self.refusal("reach", *refusal),
            ReachBody::Answered { outcome } => self.word("reach", "outcome", outcome),
        }
        Ok(answer)
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        let answer = self.inner.end(gateway, request)?;
        match &answer.body {
            EndBody::Refused { refusal } => self.refusal("end", *refusal),
            EndBody::Answered { outcome } => self.word("end", "outcome", outcome),
        }
        Ok(answer)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let answer = self.inner.write(gateway, request)?;
        match &answer.body {
            WriteBody::Refused { refusal } => self.refusal("write", *refusal),
            WriteBody::Answered(outcome) => {
                let word = match outcome {
                    WriteOutcome::Written { .. } => "written",
                    WriteOutcome::Changed { .. } => "changed",
                    WriteOutcome::Missing => "missing",
                    WriteOutcome::Denied => "denied",
                    _ => "unavailable",
                };
                self.said("write", "outcome", word);
            }
        }
        Ok(answer)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        let answer = self.inner.capture(gateway, request)?;
        match &answer.body {
            CaptureBody::Refused { refusal } => self.refusal("capture", *refusal),
            CaptureBody::Answered(outcome) => {
                let word = match outcome {
                    CaptureOutcome::Accepted => "accepted",
                    CaptureOutcome::Idle => "idle",
                    CaptureOutcome::Work(_) => "work",
                    CaptureOutcome::Taken => "taken",
                    CaptureOutcome::Expired => "expired",
                    CaptureOutcome::Denied => "denied",
                    _ => "unavailable",
                };
                self.said("capture", "outcome", word);
            }
        }
        Ok(answer)
    }

    fn infer(&mut self, work: &LeasedWork, said: &[Quotation]) -> Result<String, ProviderError> {
        self.inner.infer(work, said)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let answer = self.inner.find(gateway, request)?;
        match &answer.body {
            FindBody::Refused { refusal } => self.refusal("find", *refusal),
            FindBody::Found { results, sources } => {
                for report in sources {
                    let outcome = match report.coverage {
                        Coverage::Complete { freshness } => {
                            self.word("find", "freshness", &freshness);
                            "complete"
                        }
                        Coverage::Partial { gap, freshness } => {
                            self.word("find", "gap", &gap);
                            self.word("find", "freshness", &freshness);
                            "partial"
                        }
                        Coverage::Denied => "denied",
                        _ => "unavailable",
                    };
                    self.said("find", "outcome", outcome);
                }
                for result in results {
                    self.label("find", result.label);
                    if let Some(attribution) = &result.provenance {
                        self.scope("find", attribution);
                    }
                }
            }
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let answer = self.inner.read(gateway, request)?;
        match &answer.body {
            ReadBody::Refused { refusal } => self.refusal("read", *refusal),
            ReadBody::Answered(outcome) => {
                let word = match outcome {
                    ReadOutcome::Content { provenance, .. } => {
                        self.label("read", provenance.label);
                        self.scope("read", &provenance.attribution());
                        "content"
                    }
                    ReadOutcome::Changed { .. } => "changed",
                    ReadOutcome::Missing => "missing",
                    ReadOutcome::Denied => "denied",
                    _ => "unavailable",
                };
                self.said("read", "outcome", word);
            }
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        self.inner.bind_wait()
    }
}
