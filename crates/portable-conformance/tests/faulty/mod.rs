//! Prototype of an outside seat: faults of a client, each one wrong reading of the contract document that a client
//! written from it could hold, planted in front of the contract crate's client. A test runs the case files through
//! each and reports which cases catch it.

use std::collections::HashMap;
use std::time::Duration;

use portable_conformance::{
    Case, CaseClient, CaseResult, Provider, Report, ThroughClient, fixtures_dir, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Client, Coverage, FindAnswer, FindBody, FindRequest,
    Freshness, Gap, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, SourceReport,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    // What the client writes.
    BindLeavesExistingProjectOut,
    BindLeavesDirectoryOut,
    BindOffersItsFirstVersionAlone,
    BindAllowsItsFirstOperationAlone,
    BindAllowsItsFirstSourceAlone,
    BindNamesAFixedPrincipal,
    BindNamesAFixedHostSession,
    FindAsksItsFirstSourceAlone,
    FindAsksAtMostTwoResults,
    FindSendsItsFirstTermAlone,
    ReadAsksRevisionZero,
    ReadAsksTheMemorySourceAlways,
    // What the client reads.
    BindReadsEveryRefusalAsDaemonUnreachable,
    BindDropsTheServedVersions,
    BindDropsTheCapabilities,
    FindDropsItsLastResult,
    FindReversesItsResults,
    FindZeroesTheRevisions,
    FindDropsTheLabels,
    FindReadsPartialAsComplete,
    FindReadsEveryGapAsDeadline,
    FindReadsDeniedAsUnavailable,
    FindReadsUnavailableAsDenied,
    FindReadsStaleAsCurrent,
    FindReadsARefusalAsNoMatch,
    ReadReadsChangedAsMissing,
    ReadNamesTheAskedPairInChanged,
    ReadReadsMissingAsDenied,
    ReadReadsDeniedAsMissing,
    ReadReadsUnavailableAsMissing,
    ReadReadsARefusalAsUnavailable,
    ReadDropsTheLabel,
    ReadDropsTheLineage,
    ReadDropsTheSourceKind,
    ReadDropsTheRationale,
}

pub const FAULTS: [Fault; 35] = [
    Fault::BindLeavesExistingProjectOut,
    Fault::BindLeavesDirectoryOut,
    Fault::BindOffersItsFirstVersionAlone,
    Fault::BindAllowsItsFirstOperationAlone,
    Fault::BindAllowsItsFirstSourceAlone,
    Fault::BindNamesAFixedPrincipal,
    Fault::BindNamesAFixedHostSession,
    Fault::FindAsksItsFirstSourceAlone,
    Fault::FindAsksAtMostTwoResults,
    Fault::FindSendsItsFirstTermAlone,
    Fault::ReadAsksRevisionZero,
    Fault::ReadAsksTheMemorySourceAlways,
    Fault::BindReadsEveryRefusalAsDaemonUnreachable,
    Fault::BindDropsTheServedVersions,
    Fault::BindDropsTheCapabilities,
    Fault::FindDropsItsLastResult,
    Fault::FindReversesItsResults,
    Fault::FindZeroesTheRevisions,
    Fault::FindDropsTheLabels,
    Fault::FindReadsPartialAsComplete,
    Fault::FindReadsEveryGapAsDeadline,
    Fault::FindReadsDeniedAsUnavailable,
    Fault::FindReadsUnavailableAsDenied,
    Fault::FindReadsStaleAsCurrent,
    Fault::FindReadsARefusalAsNoMatch,
    Fault::ReadReadsChangedAsMissing,
    Fault::ReadNamesTheAskedPairInChanged,
    Fault::ReadReadsMissingAsDenied,
    Fault::ReadReadsDeniedAsMissing,
    Fault::ReadReadsUnavailableAsMissing,
    Fault::ReadReadsARefusalAsUnavailable,
    Fault::ReadDropsTheLabel,
    Fault::ReadDropsTheLineage,
    Fault::ReadDropsTheSourceKind,
    Fault::ReadDropsTheRationale,
];

/// The contract crate's client with one fault in front of it.
pub struct Faulty {
    client: Client,
    fault: Fault,
}

impl CaseClient for Faulty {
    fn bind(
        &mut self,
        mut request: BindRequest,
        wait: Duration,
    ) -> Result<BindAnswer, &'static str> {
        match self.fault {
            Fault::BindLeavesExistingProjectOut => request.existing_project = false,
            Fault::BindLeavesDirectoryOut => {
                request.directory = None;
                request.existing_project = false;
            }
            Fault::BindOffersItsFirstVersionAlone => request.versions.truncate(1),
            Fault::BindAllowsItsFirstOperationAlone => request.operations.truncate(1),
            Fault::BindAllowsItsFirstSourceAlone => request.sources.truncate(1),
            Fault::BindNamesAFixedPrincipal => request.principal = "client".to_owned(),
            Fault::BindNamesAFixedHostSession => request.host_session = "client".to_owned(),
            _ => {}
        }
        let mut answer = CaseClient::bind(&mut self.client, request, wait)?;
        match (self.fault, &mut answer.body) {
            (
                Fault::BindReadsEveryRefusalAsDaemonUnreachable,
                BindBody::Refused { refusal, versions },
            ) => (*refusal, *versions) = (Refusal::DaemonUnreachable, None),
            (Fault::BindDropsTheServedVersions, BindBody::Refused { versions, .. }) => {
                *versions = None;
            }
            (Fault::BindDropsTheCapabilities, BindBody::Bound { capabilities, .. }) => {
                capabilities.clear();
            }
            _ => {}
        }
        Ok(answer)
    }

    fn find(&mut self, mut request: FindRequest) -> Option<FindAnswer> {
        match self.fault {
            Fault::FindAsksItsFirstSourceAlone => request.sources.truncate(1),
            Fault::FindAsksAtMostTwoResults => request.limit = request.limit.min(2),
            Fault::FindSendsItsFirstTermAlone => {
                let first = request.query.split_whitespace().next().unwrap_or_default();
                request.query = first.to_owned();
            }
            _ => {}
        }
        let asked = request.sources.clone();
        let mut answer = CaseClient::find(&mut self.client, request)?;
        let fault = self.fault;
        if fault == Fault::FindReadsARefusalAsNoMatch
            && matches!(answer.body, FindBody::Refused { .. })
        {
            let complete = |source: &String| SourceReport {
                source: source.clone(),
                coverage: Coverage::Complete {
                    freshness: Freshness::Current,
                },
            };
            answer.body = FindBody::Found {
                results: Vec::new(),
                sources: asked.iter().map(complete).collect(),
            };
        }
        let FindBody::Found { results, sources } = &mut answer.body else {
            return Some(answer);
        };
        match fault {
            Fault::FindDropsItsLastResult => drop(results.pop()),
            Fault::FindReversesItsResults => results.reverse(),
            Fault::FindZeroesTheRevisions => {
                results.iter_mut().for_each(|result| result.revision = 0)
            }
            Fault::FindDropsTheLabels => results.iter_mut().for_each(|result| result.label = None),
            _ => {}
        }
        for report in sources {
            report.coverage = match (fault, report.coverage) {
                (Fault::FindReadsPartialAsComplete, Coverage::Partial { freshness, .. }) => {
                    Coverage::Complete { freshness }
                }
                (Fault::FindReadsEveryGapAsDeadline, Coverage::Partial { freshness, .. }) => {
                    Coverage::Partial {
                        gap: Gap::Deadline,
                        freshness,
                    }
                }
                (Fault::FindReadsDeniedAsUnavailable, Coverage::Denied) => Coverage::Unavailable,
                (Fault::FindReadsUnavailableAsDenied, Coverage::Unavailable) => Coverage::Denied,
                (Fault::FindReadsStaleAsCurrent, Coverage::Complete { .. }) => Coverage::Complete {
                    freshness: Freshness::Current,
                },
                (Fault::FindReadsStaleAsCurrent, Coverage::Partial { gap, .. }) => {
                    Coverage::Partial {
                        gap,
                        freshness: Freshness::Current,
                    }
                }
                (_, coverage) => coverage,
            };
        }
        Some(answer)
    }

    fn read(&mut self, mut request: ReadRequest) -> Option<ReadAnswer> {
        match self.fault {
            Fault::ReadAsksRevisionZero => request.revision = 0,
            Fault::ReadAsksTheMemorySourceAlways => request.source = "memory".to_owned(),
            _ => {}
        }
        let (key, revision) = (request.key.clone(), request.revision);
        let mut answer = CaseClient::read(&mut self.client, request)?;
        let fault = self.fault;
        answer.body = match (fault, answer.body) {
            (Fault::ReadReadsARefusalAsUnavailable, ReadBody::Refused { .. }) => {
                ReadBody::Answered(ReadOutcome::Unavailable)
            }
            (_, ReadBody::Answered(outcome)) => ReadBody::Answered(match (fault, outcome) {
                (Fault::ReadReadsChangedAsMissing, ReadOutcome::Changed { .. }) => {
                    ReadOutcome::Missing
                }
                (Fault::ReadNamesTheAskedPairInChanged, ReadOutcome::Changed { .. }) => {
                    ReadOutcome::Changed { key, revision }
                }
                (Fault::ReadReadsMissingAsDenied, ReadOutcome::Missing) => ReadOutcome::Denied,
                (Fault::ReadReadsDeniedAsMissing, ReadOutcome::Denied) => ReadOutcome::Missing,
                (Fault::ReadReadsUnavailableAsMissing, ReadOutcome::Unavailable) => {
                    ReadOutcome::Missing
                }
                (_, outcome) => outcome,
            }),
            (_, body) => body,
        };
        if let ReadBody::Answered(ReadOutcome::Content {
            content,
            provenance,
            ..
        }) = &mut answer.body
        {
            match fault {
                Fault::ReadDropsTheLabel => provenance.label = None,
                Fault::ReadDropsTheLineage => provenance.lineage.clear(),
                Fault::ReadDropsTheSourceKind => provenance.source_kind.clear(),
                Fault::ReadDropsTheRationale => content.rationale.clear(),
                _ => {}
            }
        }
        Some(answer)
    }
}

/// One run of `cases` through a client with `fault`, in front of `provider`; the provider comes back for its stop.
pub fn through<P: Provider + Send + 'static>(
    provider: P,
    fault: Fault,
    cases: &[Case],
) -> (Report, P) {
    let mut provider = ThroughClient::new(provider, move |answers, requests| {
        let client = Client::new(answers, requests)?;
        Ok(Faulty { client, fault })
    });
    let report = run(&mut provider, cases, "client-faults-prototype");
    (report, provider.into_inner())
}

/// Each release case's name with the name of its file, without `.json`.
pub fn files() -> HashMap<String, String> {
    let entries = std::fs::read_dir(fixtures_dir()).expect("the release's directory");
    (entries.map(|entry| entry.expect("an entry").path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            let text = std::fs::read_to_string(&path).expect("a case file");
            let case: serde_json::Value = serde_json::from_str(&text).expect("a case");
            let file = path.file_stem().expect("a file name").to_string_lossy();
            (
                case["name"].as_str().expect("a case name").to_owned(),
                file.into_owned(),
            )
        })
        .collect()
}

/// What a run through a faulty client shows beside the run at the interface.
pub struct Verdict {
    /// Whether the suite's own word on the run through the faulty client is a pass.
    pub run_passes: bool,
    /// The files of the cases that fail through the faulty client.
    pub failed: Vec<String>,
    /// The files of the cases that do not fail and whose result differs from the run at the interface.
    pub differ: Vec<String>,
}

impl Verdict {
    pub fn of(at_interface: &Report, with_fault: &Report, files: &HashMap<String, String>) -> Self {
        let (mut failed, mut differ) = (Vec::new(), Vec::new());
        for (one, other) in at_interface.cases.iter().zip(&with_fault.cases) {
            let file = files
                .get(&one.name)
                .cloned()
                .unwrap_or_else(|| one.name.clone());
            if matches!(other.result, CaseResult::Fail { .. }) {
                failed.push(file);
            } else if one.result != other.result {
                differ.push(file);
            }
        }
        Self {
            run_passes: with_fault.passed,
            failed,
            differ,
        }
    }

    /// Whether a comparison with the run at the interface catches the fault.
    pub fn caught(&self) -> bool {
        !(self.failed.is_empty() && self.differ.is_empty())
    }

    /// The row of `fault`: its name, the suite's word on the run, and the files that catch it.
    pub fn row(&self, fault: Fault) -> String {
        let run = if self.run_passes {
            "the run passes"
        } else {
            "the run fails"
        };
        let failed = self.failed.join(" ");
        let differ = match self.differ.len() {
            0 => String::new(),
            count => format!(
                " ; {count} cases differ without failing: {}",
                self.differ.join(" ")
            ),
        };
        format!(
            "{fault:?} | {run} | {} fail: {failed}{differ}",
            self.failed.len()
        )
    }
}
