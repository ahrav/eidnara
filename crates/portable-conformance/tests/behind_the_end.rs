//! The case `behind-the-end.json` holds calls on a gateway behind that gateway's own `unavailable` answer, which no
//! other case of the release set sends. A provider with one of three faults there passes every other case of the
//! set and fails this one at the step the fault reaches.
//!
//! The cases `return-behind-a-loss.json` and `restart-under-a-binding.json` hold calls behind the store's return, on a
//! gateway bound ahead of it and on one bound behind it. A provider with one of seven faults there fails each of them that
//! the fault reaches, at a step named here.

use std::collections::{HashMap, HashSet};

use portable_conformance::{
    Case, CaseResult, Opened, Provider, ProviderError, ScriptedProvider, Sent, Statement,
    StoreState, Stored, fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Coverage, FindAnswer, FindBody, FindRequest, Freshness,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal,
};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// A Find on a gateway behind its `unavailable` answer finds every source complete, with no result.
    LaterFindComplete,
    /// A Read on a gateway behind its `unavailable` answer answers `missing`.
    LaterReadMissing,
    /// A Bind on the name of a gateway closed while the store was lost is accepted with the binding it held.
    BindsAClosedName,
    /// A restart leaves the store as it is, so a lost one stays lost.
    IgnoresTheReturn,
    /// A Bind behind a restart is refused, as one behind a loss is.
    RefusesANewBind,
    /// A binding goes on serving behind a restart, as ahead of it.
    OldBindingServes,
    /// The same of a Read alone.
    OldReadServes,
    /// A restart ends each binding, so that a Find on its gateway is denied.
    OldBindingDenied,
    /// A Find on a gateway bound behind a restart leaves out each label, which no rule but `equal_to` holds it to.
    NewFindDiffers,
    /// The same of a Read.
    NewReadDiffers,
}

/// The scripted provider with one fault behind a gateway's own `unavailable` answer or behind the store's return.
struct Behind {
    inner: ScriptedProvider,
    fault: Fault,
    lost: bool,
    /// The gateways that answered `unavailable`.
    ended: HashSet<String>,
    /// The gateways closed while the store was lost.
    closed_lost: HashSet<String>,
    bound: HashMap<String, BindAnswer>,
    /// The gateways bound ahead of a restart.
    old: HashSet<String>,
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
        self.old.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        match state {
            StoreState::Unavailable => self.lost = true,
            StoreState::Restarted => {
                self.lost = false;
                self.old.extend(self.bound.keys().cloned());
            }
            StoreState::Behind { .. } | StoreState::Paused | StoreState::Resumed => {}
        }
        // A binding that is to serve behind the return never learns of an outage; `find` answers for the lost store.
        match self.fault {
            Fault::OldBindingServes | Fault::OldReadServes => Ok(()),
            Fault::IgnoresTheReturn if *state == StoreState::Restarted => Ok(()),
            _ => self.inner.set_store(state),
        }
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
        if self.fault == Fault::RefusesANewBind && !self.old.is_empty() {
            let body = BindBody::Refused {
                refusal: Refusal::DaemonUnreachable,
                versions: None,
            };
            let request_id = Some(request.request.request_id.clone());
            return Ok(BindAnswer { request_id, body });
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
        let freshness = Freshness::Current;
        let is_old = self.old.contains(gateway);
        let planted = match self.fault {
            Fault::LaterFindComplete if self.ended.contains(gateway) => {
                Some(Coverage::Complete { freshness })
            }
            Fault::OldBindingServes if self.lost => Some(Coverage::Unavailable),
            Fault::OldReadServes if is_old => Some(Coverage::Unavailable),
            Fault::OldBindingDenied if is_old => Some(Coverage::Denied),
            _ => None,
        };
        if self.fault == Fault::NewFindDiffers && !self.old.is_empty() && !is_old {
            (results.iter_mut()).for_each(|result| result.label = None);
        }
        if let Some(coverage) = planted {
            results.clear();
            (sources.iter_mut()).for_each(|report| report.coverage = coverage);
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
        if self.fault == Fault::NewReadDiffers
            && !(self.old.is_empty() || self.old.contains(gateway))
            && let ReadBody::Answered(ReadOutcome::Content { provenance, .. }) = &mut answer.body
        {
            provenance.label = None;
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

/// The scripted provider with the fault.
fn behind(fault: Fault) -> Behind {
    Behind {
        inner: ScriptedProvider::new(),
        fault,
        lost: false,
        ended: HashSet::new(),
        closed_lost: HashSet::new(),
        bound: HashMap::new(),
        old: HashSet::new(),
    }
}

/// The release set's cases, the one of `file` apart from the others.
fn parted(file: &str) -> (Vec<Case>, Vec<Case>) {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let file = std::fs::read_to_string(fixtures_dir().join(file)).expect("the case file");
    let name = serde_json::from_str::<Value>(&file).expect("a case")["name"].clone();
    cases.into_iter().partition(|case| case.name == name)
}

/// Each fault passes the release set's other cases and fails `behind-the-end.json` at the step it reaches, from 0:
/// the second Find, the Read behind it, and the Bind behind the close.
#[test]
fn the_case_behind_the_end_fails_a_provider_each_of_whose_faults_the_other_cases_pass() {
    let (case, others) = parted("behind-the-end.json");
    assert_eq!((case.len(), others.len()), (1, 50));
    for (fault, step) in [
        (Fault::LaterFindComplete, 6),
        (Fault::LaterReadMissing, 7),
        (Fault::BindsAClosedName, 10),
    ] {
        let report = run(&mut behind(fault), &others, "behind-the-end");
        assert!(report.passed, "{fault:?}: {report:?}");
        let report = run(&mut behind(fault), &case, "behind-the-end");
        assert!(
            matches!(report.cases[0].result, CaseResult::Fail { step: Some(at), .. } if at == step),
            "{fault:?}: {:?}",
            report.cases[0].result
        );
    }
}

/// Each case of a return from an outage fails at the step that the fault reaches, from 0, for what the fault does there. In
/// the case of a loss the new gateway's Bind stands at 9 and its Find at 10, the old gateway's first line behind the return
/// at 11 and the new gateway's Read at 14; in the case of a restart alone they stand at 7, 8 and 13, and the two old
/// gateways' lines at 9 and 11. Rejects a file that passes a provider whose return leaves the store lost, whose new Bind is
/// refused, whose old binding goes on serving or is denied, or whose new gateway answers otherwise than ahead of the
/// outage.
#[test]
fn each_case_of_a_return_from_an_outage_fails_a_provider_whose_return_leaves_another_state() {
    let [loss, restart] = ["return-behind-a-loss.json", "restart-under-a-binding.json"]
        .map(|file| (file, parted(file).0));
    let refused = "DaemonUnreachable";
    let serves = "holds 1 results, not 0";
    let denied = "reported denied exactly where";
    let differs = "the answer differs from the answer of";
    for (fault, (file, case), step, words) in [
        (Fault::IgnoresTheReturn, &loss, 9, refused),
        (Fault::IgnoresTheReturn, &restart, 9, serves),
        (Fault::RefusesANewBind, &loss, 9, refused),
        (Fault::RefusesANewBind, &restart, 7, refused),
        (Fault::OldBindingServes, &loss, 11, serves),
        (Fault::OldBindingServes, &restart, 9, serves),
        (
            Fault::OldReadServes,
            &restart,
            11,
            "loss of the store answers unavailable",
        ),
        (Fault::OldBindingDenied, &loss, 11, denied),
        (Fault::OldBindingDenied, &restart, 9, denied),
        (Fault::NewFindDiffers, &loss, 10, differs),
        (Fault::NewFindDiffers, &restart, 8, differs),
        (Fault::NewReadDiffers, &loss, 14, differs),
        (Fault::NewReadDiffers, &restart, 13, differs),
    ] {
        let report = run(&mut behind(fault), case, "behind-the-return");
        assert!(
            matches!(&report.cases[0].result, CaseResult::Fail { step: Some(at), reason } if *at == step && reason.contains(words)),
            "{fault:?}, {file}: {:?}",
            report.cases[0].result
        );
    }
}

/// A gateway `g` bound to the workspace `a`, for Find and Read of `memory`.
fn bind_g() -> Value {
    json!({"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
        "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}})
}

/// A case that loads of one memory `kept`, a gateway `g` and a restart of the store under its binding, with these steps
/// behind it, the first of them step 4 from 0.
fn restarted(steps: Vec<Value>) -> Case {
    let put = json!({"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "lantern",
        "rationale": "", "writer": "assistant", "lineage": "kept"}});
    let ahead = [
        json!({"workspace": {"name": "a"}}),
        put,
        bind_g(),
        json!({"store": "restarted"}),
    ];
    let steps: Vec<Value> = ahead.into_iter().chain(steps).collect();
    let case: Case =
        serde_json::from_value(json!({"name": "inline", "steps": steps})).expect("a case");
    assert_eq!(case.check(), Ok(()));
    case
}

/// A close ends the loss that a restart left to a gateway: behind it a Read on the name is denied, as one ahead of any
/// Bind is, a Bind takes the name again, and the Read on it is answered whole. Rejects a run that holds a loss to a
/// gateway's name and not to its binding, and one that keeps what a lost binding allowed past the close.
#[test]
fn a_name_that_was_closed_behind_a_restart_is_bound_and_served_again() {
    let read = |expect: Value| {
        json!({"read": {"gateway": "g", "source": "memory", "key": {"latest": "kept"}, "deadline_ms": 1000,
            "expect": expect}})
    };
    let case = restarted(vec![
        json!({"close": {"gateway": "g"}}),
        read(json!({"outcome": "denied"})),
        bind_g(),
        read(json!({"outcome": "content", "memory": "kept"})),
    ]);
    let report = run(&mut ScriptedProvider::new(), &[case], "bound-again");
    assert_eq!(report.cases[0].result, CaseResult::Pass);
}

/// Where a case states nothing of an old gateway's answer behind the return but that two are alike, the run itself holds
/// each to the lost store. Rejects a run that ends the loss for every gateway at once.
#[test]
fn an_answer_that_a_case_leaves_open_on_an_old_gateway_is_held_to_the_lost_store() {
    let find = json!({"gateway": "g", "query": "lantern", "sources": ["memory"], "limit": 5, "deadline_ms": 1000});
    let read =
        json!({"gateway": "g", "source": "memory", "key": {"latest": "kept"}, "deadline_ms": 1000});
    for (call, line, reason) in [
        (
            "find",
            find,
            "a Find of an unavailable store finds no memory",
        ),
        (
            "read",
            read,
            "a Read of memory behind the loss of the store answers unavailable",
        ),
    ] {
        let line = |members: Value| {
            let mut line = line.clone();
            (line.as_object_mut().expect("members"))
                .extend(members.as_object().expect("members").clone());
            json!({call: line})
        };
        let case = restarted(vec![
            line(json!({"name": "one", "expect": {}})),
            line(json!({"expect": {"equal_to": "one"}})),
        ]);
        let report = run(&mut behind(Fault::OldBindingServes), &[case], "left-open");
        assert!(
            matches!(&report.cases[0].result, CaseResult::Fail { step: Some(4), reason: said } if said.contains(reason)),
            "{call}: {:?}",
            report.cases[0].result
        );
    }
}
