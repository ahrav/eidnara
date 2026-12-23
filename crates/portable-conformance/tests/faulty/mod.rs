//! Planted faults of a client, each one wrong reading of the contract document that a client written from it could
//! hold, in front of the contract crate's client. The fault tests run the release set through each and take the
//! verdict from the comparison with the run at the interface.

use std::collections::HashSet;
use std::time::Duration;

use portable_conformance::{
    Case, CaseClient, CaseResult, Provider, Report, ThroughClient, comparison, fixtures_dir, run,
};
use portable_contract::{
    BindBody, BindReply, BindRequest, Client, Coverage, FindAnswer, FindBody, FindRequest,
    Freshness, Gap, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Reply, SourceReport,
};

pub const HOST_REVISION: &str = "client-faults";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    fn bind(&mut self, mut request: BindRequest, wait: Duration) -> BindReply {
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
        let mut answer = match self.client.bind(request, wait) {
            BindReply::Answer(answer) => answer,
            own => return own,
        };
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
        BindReply::Answer(answer)
    }

    fn find(&mut self, mut request: FindRequest) -> Reply<FindAnswer> {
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
        let Reply::Answer(mut answer) = self.client.find(request) else {
            return Reply::Unavailable;
        };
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
            return Reply::Answer(answer);
        };
        match fault {
            Fault::FindDropsItsLastResult => drop(results.pop()),
            Fault::FindReversesItsResults => results.reverse(),
            Fault::FindZeroesTheRevisions => {
                results.iter_mut().for_each(|result| result.revision = 0);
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
        Reply::Answer(answer)
    }

    fn read(&mut self, mut request: ReadRequest) -> Reply<ReadAnswer> {
        match self.fault {
            Fault::ReadAsksRevisionZero => request.revision = 0,
            Fault::ReadAsksTheMemorySourceAlways => request.source = "memory".to_owned(),
            _ => {}
        }
        let (key, revision) = (request.key.clone(), request.revision);
        let Reply::Answer(mut answer) = self.client.read(request) else {
            return Reply::Unavailable;
        };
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
                    ReadOutcome::Changed {
                        key,
                        revision,
                        head: None,
                    }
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
        Reply::Answer(answer)
    }
}

/// One run of `cases` through a client with `fault` in front of `provider`; the provider comes back for its stop.
/// The run fails where the client answered more than `own` steps with its own `unavailable` or left a step's route.
/// With `own` 0, as on the scripted provider, a load that moves an answer past its deadline names itself and changes
/// no list. A real build passes 3, the calls `behind-the-end.json` sends behind its gateway's own `unavailable`
/// answer: there the provider may wait for the gateway's exit longer than the client waits for the answer, and the
/// client's own `unavailable` is the answer the provider gives. At a step that expects another answer it fails the
/// case. One fault leaves a route by its own doing: a client that asks at most two results writes a line for the one
/// Find of the release set that the contract refuses for a limit above its range, in `out-of-range.json`, and the
/// adapter lists that step.
pub fn through<P: Provider + Send + 'static>(
    provider: P,
    fault: Fault,
    cases: &[Case],
    own: u64,
) -> (Report, P) {
    let mut provider = ThroughClient::new(provider, move |answers, requests| {
        let client = Client::new(answers, requests)?;
        Ok(Faulty { client, fault })
    });
    let report = run(&mut provider, cases, HOST_REVISION);
    let routes = provider.routes().clone();
    let inner = provider.into_inner();
    let answered = routes.unavailable;
    assert!(
        answered <= own,
        "{fault:?}: {answered} steps the client answered itself, over {own}"
    );
    let left = routes.left.iter();
    let left: Vec<_> = left.filter_map(|step| step.split(": ").last()).collect();
    let lines = usize::from(fault == Fault::FindAsksAtMostTwoResults);
    let expected = vec!["the client wrote a line for a request the contract refuses"; lines];
    assert_eq!(left, expected, "{fault:?}: {:?}", routes.left);
    for case in &report.cases {
        if let CaseResult::Fail { reason, .. } = &case.result {
            let provider = reason.starts_with("the provider failed: ");
            let failed = provider && !reason.contains("through the client");
            assert!(!failed, "{fault:?}: {}: {reason}", case.name);
        }
    }
    (report, inner)
}

/// The faults the comparison of each run with `at_interface` does not catch, and the faults under which the suite's
/// own word passes the run, each list in the order of [`FAULTS`]. `reports` holds one run for each of [`FAULTS`],
/// in its order, and no fault stands twice there.
pub fn lists(at_interface: &Report, reports: &[(Fault, Report)]) -> (Vec<Fault>, Vec<Fault>) {
    let distinct: HashSet<Fault> = FAULTS.into_iter().collect();
    assert_eq!(distinct.len(), FAULTS.len(), "a fault stands twice");
    let ran: Vec<Fault> = reports.iter().map(|(fault, _)| *fault).collect();
    assert_eq!(ran, FAULTS);
    let (mut uncaught, mut passing) = (Vec::new(), Vec::new());
    for (fault, report) in reports {
        let differ = comparison(at_interface, report);
        println!(
            "{fault:?}: the run {}; {} cases differ",
            if report.passed { "passes" } else { "fails" },
            differ.len()
        );
        if differ.is_empty() {
            uncaught.push(*fault);
        }
        if report.passed {
            passing.push(*fault);
        }
    }
    (uncaught, passing)
}

/// The names of the cases whose results differ between `at_interface` and the run of `fault` among `reports`.
pub fn caught_by(at_interface: &Report, reports: &[(Fault, Report)], fault: Fault) -> Vec<String> {
    let (_, report) = (reports.iter())
        .find(|(ran, _)| *ran == fault)
        .expect("the fault ran");
    comparison(at_interface, report)
}

/// The name of the release's case in its file `file`.
pub fn case_name(file: &str) -> String {
    let text = std::fs::read_to_string(fixtures_dir().join(file)).expect("the case file");
    let case: serde_json::Value = serde_json::from_str(&text).expect("a case");
    case["name"].as_str().expect("a case name").to_owned()
}
