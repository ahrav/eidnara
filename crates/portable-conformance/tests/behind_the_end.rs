//! The case `behind-the-end.json` holds calls on a gateway behind that gateway's own `unavailable` answer, which no
//! other case of the release set sends. A provider with one of three faults there passes every other case of the
//! set and fails this one at the step the fault reaches.

use std::collections::{HashMap, HashSet};

use portable_conformance::{
    CaseResult, Opened, Provider, ProviderError, ScriptedProvider, Sent, Statement, StoreState,
    Stored, fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Coverage, FindAnswer, FindBody, FindRequest, Freshness,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// A Find on a gateway behind its `unavailable` answer finds every source complete, with no result.
    LaterFindComplete,
    /// A Read on a gateway behind its `unavailable` answer answers `missing`.
    LaterReadMissing,
    /// A Bind on the name of a gateway closed while the store was lost is accepted with the binding it held.
    BindsAClosedName,
}

/// The scripted provider with one fault behind a gateway's own `unavailable` answer.
struct Behind {
    inner: ScriptedProvider,
    fault: Fault,
    lost: bool,
    /// The gateways that answered `unavailable`.
    ended: HashSet<String>,
    /// The gateways closed while the store was lost.
    closed_lost: HashSet<String>,
    bound: HashMap<String, BindAnswer>,
}

impl Provider for Behind {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.lost = false;
        self.ended.clear();
        self.closed_lost.clear();
        self.bound.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.lost |= *state == StoreState::Unavailable;
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        if self.fault == Fault::BindsAClosedName
            && self.closed_lost.contains(gateway)
            && let Some(answer) = self.bound.get(gateway)
        {
            let request_id = Some(request.request.request_id.clone());
            return Ok(BindAnswer {
                request_id,
                ..answer.clone()
            });
        }
        let answer = self.inner.bind(gateway, request)?;
        if matches!(answer.body, BindBody::Bound { .. }) {
            self.bound.insert(gateway.to_owned(), answer.clone());
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let mut answer = self.inner.find(gateway, request)?;
        let FindBody::Found { results, sources } = &mut answer.body else {
            return Ok(answer);
        };
        if self.fault == Fault::LaterFindComplete && self.ended.contains(gateway) {
            results.clear();
            let freshness = Freshness::Current;
            sources
                .iter_mut()
                .for_each(|report| report.coverage = Coverage::Complete { freshness });
        }
        if sources
            .iter()
            .any(|report| report.coverage == Coverage::Unavailable)
        {
            self.ended.insert(gateway.to_owned());
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut answer = self.inner.read(gateway, request)?;
        let unavailable = ReadBody::Answered(ReadOutcome::Unavailable);
        if self.fault == Fault::LaterReadMissing
            && self.ended.contains(gateway)
            && answer.body == unavailable
        {
            answer.body = ReadBody::Answered(ReadOutcome::Missing);
        }
        if answer.body == unavailable {
            self.ended.insert(gateway.to_owned());
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        if self.lost {
            self.closed_lost.insert(gateway.to_owned());
        }
        self.inner.close(gateway)
    }
}

/// Each fault passes the release set's other cases and fails `behind-the-end.json` at the step it reaches, from 0:
/// the second Find, the Read behind it, and the Bind behind the close.
#[test]
fn the_case_behind_the_end_fails_a_provider_each_of_whose_faults_the_other_cases_pass() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let file =
        std::fs::read_to_string(fixtures_dir().join("behind-the-end.json")).expect("the case file");
    let name = serde_json::from_str::<serde_json::Value>(&file).expect("a case")["name"].clone();
    let (case, others): (Vec<_>, Vec<_>) = cases.into_iter().partition(|case| case.name == name);
    assert_eq!((case.len(), others.len()), (1, 35));
    for (fault, step) in [
        (Fault::LaterFindComplete, 6),
        (Fault::LaterReadMissing, 7),
        (Fault::BindsAClosedName, 10),
    ] {
        let provider = || Behind {
            inner: ScriptedProvider::new(),
            fault,
            lost: false,
            ended: HashSet::new(),
            closed_lost: HashSet::new(),
            bound: HashMap::new(),
        };
        let report = run(&mut provider(), &others, "behind-the-end");
        assert!(report.passed, "{fault:?}: {report:?}");
        let report = run(&mut provider(), &case, "behind-the-end");
        assert!(
            matches!(report.cases[0].result, CaseResult::Fail { step: Some(at), .. } if at == step),
            "{fault:?}: {:?}",
            report.cases[0].result
        );
    }
}
