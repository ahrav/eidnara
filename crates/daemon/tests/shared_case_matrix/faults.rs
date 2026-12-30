//! One wrong answer at a time, put between a provider and the suite: the answer to one operation changed in a way a client
//! would notice, whatever provider gave it. The wrapper holds no more of the store than what the answers it passed on
//! told it.

use std::collections::HashMap;
use std::time::Duration;

use portable_conformance::{
    Opened, Provider, ProviderError, Quotation, Sent, SentCapture, Statement, StoreState, Stored,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, CaptureAnswer, Coverage, EndAnswer, EndRequest, FindAnswer,
    FindBody, FindRequest, Freshness, Label, LeasedWork, MemoryContent, ReachAnswer, ReachRequest,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Retention, WriteAnswer, WriteRequest,
};

/// One wrong answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// A Find's last result is left out.
    FindDropsLast,
    /// A Find's results stand in the reverse order.
    FindReverses,
    /// Each source that was searched reports `complete` and `current`.
    FindOverclaims,
    /// Each source that was searched reports `stale`.
    FindSaysStale,
    /// Each result names the revision one above its own.
    FindRevisionAhead,
    /// Each result with no label carries `inferred`.
    FindLabelsInferred,
    /// No result carries a label.
    FindDropsLabels,
    /// A source that is `unavailable` reports `complete` and `current`: an outage reads as nothing found.
    FindUnavailableAsNothing,
    /// A source that is `denied` reports `complete` and `current`.
    FindDeniedAsNothing,
    /// A Read of a pair that was read before answers the content it answered then, where the records answer `changed`.
    ReadReplaysItsCopy,
    /// `changed` names the pair that was asked.
    ReadChangedNamesTheAskedPair,
    /// `changed` names the revision one below the one the records name.
    ReadChangedOneBehind,
    ReadMissingAsDenied,
    ReadDeniedAsMissing,
    /// An outage reads as an unwritten key.
    ReadUnavailableAsMissing,
    ReadMissingAsUnavailable,
    /// The provenance of a content names `assistant` where the records name `user`, and `user` elsewhere.
    ReadSwapsTheWriter,
    /// A content holds the text that its key was first read with, under the revision asked.
    ReadServesTheFirstText,
    /// A content with no label carries `inferred`.
    ReadLabelsInferred,
    /// No content carries a label.
    ReadDropsTheLabel,
    /// A Bind that cannot reach the daemon is refused with `daemon_busy`.
    BindRefusalWord,
    /// A bound answer names the other version.
    BindOtherVersion,
    /// A capability of the class `transient` names `durable`.
    BindSaysDurable,
}

/// Each fault with the name its rows carry.
pub const FAULTS: [(&str, Fault); 23] = [
    ("find-drops-last", Fault::FindDropsLast),
    ("find-reverses", Fault::FindReverses),
    ("find-overclaims", Fault::FindOverclaims),
    ("find-says-stale", Fault::FindSaysStale),
    ("find-revision-ahead", Fault::FindRevisionAhead),
    ("find-labels-inferred", Fault::FindLabelsInferred),
    ("find-drops-labels", Fault::FindDropsLabels),
    (
        "find-unavailable-as-nothing",
        Fault::FindUnavailableAsNothing,
    ),
    ("find-denied-as-nothing", Fault::FindDeniedAsNothing),
    ("read-replays-its-copy", Fault::ReadReplaysItsCopy),
    (
        "read-changed-names-the-asked-pair",
        Fault::ReadChangedNamesTheAskedPair,
    ),
    ("read-changed-one-behind", Fault::ReadChangedOneBehind),
    ("read-missing-as-denied", Fault::ReadMissingAsDenied),
    ("read-denied-as-missing", Fault::ReadDeniedAsMissing),
    (
        "read-unavailable-as-missing",
        Fault::ReadUnavailableAsMissing,
    ),
    (
        "read-missing-as-unavailable",
        Fault::ReadMissingAsUnavailable,
    ),
    ("read-swaps-the-writer", Fault::ReadSwapsTheWriter),
    ("read-serves-the-first-text", Fault::ReadServesTheFirstText),
    ("read-labels-inferred", Fault::ReadLabelsInferred),
    ("read-drops-the-label", Fault::ReadDropsTheLabel),
    ("bind-refusal-word", Fault::BindRefusalWord),
    ("bind-other-version", Fault::BindOtherVersion),
    ("bind-says-durable", Fault::BindSaysDurable),
];

/// A provider with at most one wrong answer.
pub struct Wrong<'a> {
    inner: &'a mut dyn Provider,
    fault: Option<Fault>,
    /// The content that each pair was first read with since the store opened.
    copies: HashMap<(String, u64), ReadOutcome>,
    /// The text that each key was first read with since the store opened.
    texts: HashMap<String, MemoryContent>,
}

impl<'a> Wrong<'a> {
    pub fn new(inner: &'a mut dyn Provider, fault: Option<Fault>) -> Self {
        Self {
            inner,
            fault,
            copies: HashMap::new(),
            texts: HashMap::new(),
        }
    }
}

impl Provider for Wrong<'_> {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.copies.clear();
        self.texts.clear();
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
        let mut answer = self.inner.bind(gateway, request)?;
        match (self.fault, &mut answer.body) {
            (Some(Fault::BindRefusalWord), BindBody::Refused { refusal, .. })
                if *refusal == Refusal::DaemonUnreachable =>
            {
                *refusal = Refusal::DaemonBusy;
            }
            (Some(Fault::BindOtherVersion), BindBody::Bound { version, .. }) => {
                *version = if *version == 1 { 2 } else { 1 };
            }
            (Some(Fault::BindSaysDurable), BindBody::Bound { capabilities, .. }) => {
                for capability in capabilities {
                    if capability.retention == Some(Retention::Transient) {
                        capability.retention = Some(Retention::Durable);
                    }
                }
            }
            _ => {}
        }
        Ok(answer)
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        self.inner.reach(gateway, request)
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        self.inner.end(gateway, request)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        self.inner.write(gateway, request)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        self.inner.capture(gateway, request)
    }

    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        self.inner.infer(work, answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        self.inner.bind_wait()
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let mut answer = self.inner.find(gateway, sent)?;
        let (Some(fault), FindBody::Found { results, sources }) = (self.fault, &mut answer.body)
        else {
            return Ok(answer);
        };
        let nothing = Coverage::Complete {
            freshness: Freshness::Current,
        };
        match fault {
            Fault::FindDropsLast => drop(results.pop()),
            Fault::FindReverses => results.reverse(),
            Fault::FindOverclaims => {
                for report in sources {
                    if matches!(
                        report.coverage,
                        Coverage::Complete { .. } | Coverage::Partial { .. }
                    ) {
                        report.coverage = nothing;
                    }
                }
            }
            Fault::FindSaysStale => {
                for report in sources {
                    if let Coverage::Complete { freshness } | Coverage::Partial { freshness, .. } =
                        &mut report.coverage
                    {
                        *freshness = Freshness::Stale;
                    }
                }
            }
            Fault::FindRevisionAhead => {
                for result in results {
                    result.revision += 1;
                }
            }
            Fault::FindLabelsInferred => {
                for result in results {
                    result.label.get_or_insert(Label::Inferred);
                }
            }
            Fault::FindDropsLabels => {
                for result in results {
                    result.label = None;
                }
            }
            Fault::FindUnavailableAsNothing => {
                for report in sources {
                    if report.coverage == Coverage::Unavailable {
                        report.coverage = nothing;
                    }
                }
            }
            Fault::FindDeniedAsNothing => {
                for report in sources {
                    if report.coverage == Coverage::Denied {
                        report.coverage = nothing;
                    }
                }
            }
            _ => {}
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut answer = self.inner.read(gateway, sent)?;
        let asked = (sent.request.key.clone(), sent.request.revision);
        let ReadBody::Answered(outcome) = &mut answer.body else {
            return Ok(answer);
        };
        let first_text = self.texts.get(&asked.0).cloned();
        if let ReadOutcome::Content { content, .. } = &*outcome {
            (self.copies.entry(asked.clone())).or_insert_with(|| outcome.clone());
            (self.texts.entry(asked.0.clone())).or_insert_with(|| content.clone());
        }
        let Some(fault) = self.fault else {
            return Ok(answer);
        };
        let wrong = match (fault, &*outcome) {
            (Fault::ReadReplaysItsCopy, ReadOutcome::Changed { .. }) => {
                self.copies.get(&asked).cloned()
            }
            (Fault::ReadChangedNamesTheAskedPair, ReadOutcome::Changed { .. }) => {
                let (key, revision) = asked;
                Some(ReadOutcome::Changed { key, revision })
            }
            (Fault::ReadChangedOneBehind, ReadOutcome::Changed { key, revision }) => {
                Some(ReadOutcome::Changed {
                    key: key.clone(),
                    revision: revision.saturating_sub(1),
                })
            }
            (Fault::ReadMissingAsDenied, ReadOutcome::Missing) => Some(ReadOutcome::Denied),
            (Fault::ReadDeniedAsMissing, ReadOutcome::Denied) => Some(ReadOutcome::Missing),
            (Fault::ReadUnavailableAsMissing, ReadOutcome::Unavailable) => {
                Some(ReadOutcome::Missing)
            }
            (Fault::ReadMissingAsUnavailable, ReadOutcome::Missing) => {
                Some(ReadOutcome::Unavailable)
            }
            (
                Fault::ReadSwapsTheWriter
                | Fault::ReadServesTheFirstText
                | Fault::ReadLabelsInferred
                | Fault::ReadDropsTheLabel,
                ReadOutcome::Content {
                    revision,
                    content,
                    provenance,
                },
            ) => {
                let (mut content, mut provenance) = (content.clone(), provenance.clone());
                match fault {
                    Fault::ReadSwapsTheWriter => {
                        let other = if provenance.source_kind == "user" {
                            "assistant"
                        } else {
                            "user"
                        };
                        provenance.source_kind = other.to_owned();
                    }
                    Fault::ReadServesTheFirstText => content = first_text.unwrap_or(content),
                    Fault::ReadLabelsInferred => {
                        provenance.label.get_or_insert(Label::Inferred);
                    }
                    _ => provenance.label = None,
                }
                Some(ReadOutcome::Content {
                    revision: *revision,
                    content,
                    provenance,
                })
            }
            _ => None,
        };
        if let Some(wrong) = wrong {
            *outcome = wrong;
        }
        Ok(answer)
    }
}
