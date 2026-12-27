//! Version 2's cases, `tests/cases/version-2`, on the scripted provider that serves both versions: they pass there
//! beside the release's own, and each fails on that provider with one planted fault, at the step that holds the rule
//! the fault breaks. A fault keeps the word of the answer it stands behind wherever it can, so that what fails the case
//! is what the binding then reaches.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use portable_conformance::{
    CaseResult, Opened, Provider, ProviderError, ScriptedProvider, Sent, Statement, StoreState,
    Stored, fixtures_dir, load_cases, run, run_dir,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Coverage, FindAnswer, FindBody, FindRequest, ReachAnswer,
    ReachBody, ReachOutcome, ReachRequest, ReachSource, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest, Refusal,
};
use serde_json::{Value, json};

fn version_2() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/version-2")
}

/// The first Find of `four-workspaces` ranks four workspaces at once: it names a memory of each, and the judge takes each
/// under the alias that reaches it alone.
#[test]
fn version_2s_cases_pass_beside_the_release_whose_results_stand_as_on_the_provider_of_version_1() {
    let mut cases = load_cases(&version_2()).expect("the cases load");
    assert_eq!(cases.len(), 9);
    cases.extend(load_cases(&fixtures_dir()).expect("the release's cases load"));
    let both = run(&mut ScriptedProvider::both_versions(), &cases, "both");
    for case in &both.cases {
        assert_eq!(case.result, CaseResult::Pass, "{}", case.name);
    }
    assert!(both.passed, "{both:?}");
    let release = run_dir(&mut ScriptedProvider::new(), &fixtures_dir(), "one").unwrap();
    assert_eq!(both.cases[9..], release.cases);
}

/// One planted fault of the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// A Find or a Read is answered as if the members the contract does not define were left out.
    PassesOverMembersOfAFind,
    PassesOverMembersOfARead,
    /// The entries ahead of the one at fault are mapped by the refused `reach` of this number.
    MapsAheadOfRefusal(usize),
    /// A refused `reach` spends the binding's one.
    SpendsItsReachOnARefusal,
    /// Each maps its entries though it answers `denied`: a second `reach`, one under another gateway's handle, one
    /// ahead of Bind, one on a binding whose Bind listed no `reach`, and one that names an alias Bind did not list.
    MapsASecondReach,
    MapsUnderAnotherHandle,
    MapsAheadOfBind,
    MapsWithoutTheWord,
    MapsListedEntriesAlone,
    MapsOnVersion1,
    /// A Read of a source the binding does not reach answers `missing` for a key no record stands under.
    TellsAnUnwrittenKey,
    /// A Read finds its key in the memory of each source the binding reaches.
    ReadsAcrossSources,
    /// The limit is filled source by source, in the order of the Find's sources, before the results are ranked.
    FillsTheLimitBySource,
    KeepsOneResultOfEachSource,
    /// Bind's `operations` close nothing.
    AllowsEveryOperation,
    NamesTheFirstSource,
    /// Each source searched reports what the first of them does.
    ReportsOneCoverage,
    /// An entry's directory maps it with no statement, or never maps it.
    TakesADirectoryForAStatement,
    PassesOverTheStatement,
    NamesAnotherRevision,
    /// The store answers on behind its loss.
    PassesOverTheLoss,
}

#[test]
fn each_case_of_version_2_fails_on_a_provider_with_one_planted_fault() {
    let rows = [
        (
            Fault::PassesOverMembersOfAFind,
            "members-name-no-workspace",
            7,
        ),
        (
            Fault::PassesOverMembersOfARead,
            "members-name-no-workspace",
            9,
        ),
        (
            Fault::MapsAheadOfRefusal(1),
            "reach-refused-sets-nothing",
            13,
        ),
        (
            Fault::MapsAheadOfRefusal(2),
            "reach-refused-sets-nothing",
            15,
        ),
        (
            Fault::MapsAheadOfRefusal(3),
            "reach-refused-sets-nothing",
            17,
        ),
        (
            Fault::SpendsItsReachOnARefusal,
            "reach-refused-sets-nothing",
            14,
        ),
        (Fault::MapsASecondReach, "reach-once", 8),
        (Fault::MapsAheadOfBind, "reach-denied", 6),
        (Fault::MapsUnderAnotherHandle, "reach-denied", 9),
        (Fault::MapsWithoutTheWord, "reach-denied", 13),
        (Fault::MapsListedEntriesAlone, "reach-denied", 15),
        (Fault::TellsAnUnwrittenKey, "sources-not-reached", 14),
        (Fault::ReadsAcrossSources, "sources-not-reached", 22),
        (Fault::NamesTheFirstSource, "four-workspaces", 13),
        (Fault::KeepsOneResultOfEachSource, "four-workspaces", 13),
        (Fault::FillsTheLimitBySource, "four-workspaces", 14),
        (Fault::AllowsEveryOperation, "four-workspaces", 16),
        (Fault::ReportsOneCoverage, "coverage-of-each-source", 8),
        (Fault::MapsOnVersion1, "version-1-binding", 6),
        (Fault::PassesOverTheStatement, "existing-project", 7),
        (Fault::MapsAheadOfRefusal(1), "existing-project", 8),
        (Fault::TakesADirectoryForAStatement, "existing-project", 10),
    ];
    let mut files: BTreeSet<PathBuf> = (std::fs::read_dir(version_2()).unwrap())
        .map(|entry| entry.unwrap().path())
        .collect();
    for (fault, file, step) in rows {
        let result = one_result(&mut Faulty::new(Some(fault)), file);
        assert!(
            matches!(result, CaseResult::Fail { step: Some(at), .. } if at == step),
            "{fault:?} at step {step}: {result:?}"
        );
        files.remove(&version_2().join(file).with_extension("json"));
    }
    assert!(files.is_empty(), "cases with no planted fault: {files:?}");
}

/// The first `reach` of a case is answered wrong by one thing each time: its word, its kind, or the id it echoes.
#[test]
fn a_wrong_answer_to_a_reach_fails_its_case_at_that_step() {
    let refused = |refusal| ReachBody::Refused { refusal };
    let malformed = refused(Refusal::MalformedRequest);
    let reached = || answered(ReachOutcome::Reached);
    let denied = || answered(ReachOutcome::Denied);
    let word = "expected the `reach`";
    let rows = [
        ("reach-once", 6, denied(), word),
        ("reach-once", 6, malformed.clone(), word),
        (
            "reach-once",
            6,
            answered(ReachOutcome::Unrecognized),
            "never sends",
        ),
        ("reach-once", 6, reached(), "request id"),
        ("reach-refused-sets-nothing", 12, reached(), word),
        ("reach-refused-sets-nothing", 12, denied(), word),
        (
            "reach-refused-sets-nothing",
            12,
            refused(Refusal::DaemonBusy),
            word,
        ),
        ("reach-denied", 4, reached(), word),
        ("reach-denied", 4, malformed, word),
    ];
    for (file, step, body, words) in rows {
        let mut provider = Faulty::new(None);
        // The id is the first request's where the row plants a wrong one: `reach-once` sends its Bind ahead.
        provider.planted = Some((words != "request id", body));
        let result = one_result(&mut provider, file);
        assert!(
            matches!(&result, CaseResult::Fail { step: Some(at), reason } if *at == step && reason.contains(words)),
            "{file}, {words}: {result:?}"
        );
    }
}

fn one_result(provider: &mut Faulty, file: &str) -> CaseResult {
    let case = serde_json::from_value(text_of(file)).expect("the case file decodes");
    run(provider, &[case], "faulty").cases.remove(0).result
}

fn text_of(file: &str) -> Value {
    let file = version_2().join(file).with_extension("json");
    let text = std::fs::read(&file).expect("the case file reads");
    serde_json::from_slice(&text).expect("the case file parses")
}

/// The judge holds the answers of an alias to its records also where the case states no memory and no outcome: each row
/// puts calls that state less in the place of a case's own, from the step on that fails.
#[test]
fn an_answer_of_an_alias_is_held_to_its_records_where_the_case_states_less() {
    let find = |expect: Value| json!({"find": {"gateway": "g", "query": "delta", "sources": ["south"], "limit": 5, "deadline_ms": 1000, "expect": expect}});
    let read = |more: [(&str, Value); 2]| {
        let mut read = json!({"gateway": "g", "source": "south", "key": {"latest": "alone"}, "deadline_ms": 1000});
        more.into_iter()
            .for_each(|(member, value)| read[member] = value);
        json!({ "read": read })
    };
    let reads = vec![
        read([("name", json!("r")), ("expect", json!({}))]),
        read([("name", json!("s")), ("expect", json!({"equal_to": "r"}))]),
    ];
    let lost = Fault::PassesOverTheLoss;
    let rows = [
        (
            Fault::NamesAnotherRevision,
            8,
            vec![find(json!({"count": 1}))],
            "revision its memory never held",
        ),
        (
            lost,
            10,
            vec![find(json!({"excludes": ["older"]}))],
            "unavailable store finds no memory",
        ),
        (
            lost,
            10,
            reads,
            "behind the loss of the store answers unavailable",
        ),
    ];
    for (fault, step, calls, words) in rows {
        let mut case = text_of("coverage-of-each-source");
        let steps = case["steps"].as_array_mut().expect("the steps");
        steps.truncate(step);
        steps.extend(calls);
        let case = serde_json::from_value(case).expect("the case decodes");
        let report = run(&mut Faulty::new(Some(fault)), &[case], "faulty");
        let result = &report.cases[0].result;
        assert!(
            matches!(result, CaseResult::Fail { step: Some(at), reason } if *at == step && reason.contains(words)),
            "{fault:?}: {result:?}"
        );
    }
}

struct Faulty {
    inner: ScriptedProvider,
    fault: Option<Fault>,
    /// The Bind of each bound gateway, as the suite sent it, and its handle.
    binds: HashMap<String, (Sent<BindRequest>, String)>,
    /// The gateway and the handle that answer in a gateway's place once a second `reach` mapped it.
    moved: HashMap<String, (String, String)>,
    /// The `reach` that came ahead of Bind.
    waiting: Option<Sent<ReachRequest>>,
    refusals: usize,
    /// The answer to the case's first `reach`, and whether it echoes the request's id.
    planted: Option<(bool, ReachBody)>,
    /// The keys of the live memories.
    stored: HashSet<String>,
}

impl Faulty {
    fn new(fault: Option<Fault>) -> Self {
        Self {
            inner: ScriptedProvider::both_versions(),
            fault,
            binds: HashMap::new(),
            moved: HashMap::new(),
            waiting: None,
            refusals: 0,
            planted: None,
            stored: HashSet::new(),
        }
    }

    fn has(&self, fault: Fault) -> bool {
        self.fault == Some(fault)
    }

    fn map(&mut self, gateway: &str, sent: &Sent<ReachRequest>, sources: &[ReachSource]) {
        let mut sent = sent.clone();
        sent.request.handle.clone_from(&self.binds[gateway].1);
        sent.request.sources = sources.to_vec();
        let answer = self
            .inner
            .reach(gateway, &sent)
            .expect("the call completes");
        assert_eq!(
            answer.body,
            answered(ReachOutcome::Reached),
            "the fault maps"
        );
    }

    /// The gateway that answers a call, whose handle the call then carries.
    fn route(&self, gateway: &str, handle: &mut String) -> String {
        let Some((other, theirs)) = self.moved.get(gateway) else {
            return gateway.to_owned();
        };
        handle.clone_from(theirs);
        other.clone()
    }
}

fn answered(outcome: ReachOutcome) -> ReachBody {
    ReachBody::Answered { outcome }
}

impl Provider for Faulty {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        *self = Self {
            planted: self.planted.take(),
            ..Self::new(self.fault)
        };
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let stored = self.inner.seed(statement)?;
        self.stored
            .extend(stored.iter().map(|pair| pair.key.clone()));
        if let Statement::Retire { key, .. } = statement {
            self.stored.remove(key);
        }
        Ok(stored)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        if self.has(Fault::PassesOverTheLoss) && *state == StoreState::Unavailable {
            return Ok(());
        }
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let mut altered = sent.clone();
        if self.has(Fault::MapsOnVersion1) && sent.request.versions == [1] {
            altered.request.versions = vec![2];
        }
        let operations = &mut altered.request.operations;
        if self.fault == Some(Fault::MapsWithoutTheWord) && !operations.contains(&"reach".into()) {
            operations.push("reach".into());
        }
        if self.fault == Some(Fault::AllowsEveryOperation) {
            *operations = vec!["find".into(), "read".into(), "reach".into()];
        }
        let mut answer = self.inner.bind(gateway, &altered)?;
        if let BindBody::Bound {
            version, handle, ..
        } = &mut answer.body
        {
            if altered.request.versions != sent.request.versions {
                *version = 1;
            }
            (self.binds).insert(gateway.to_owned(), (sent.clone(), handle.clone()));
            if let Some(reach) = self.waiting.take() {
                self.map(gateway, &reach, &reach.request.sources);
            }
        }
        Ok(answer)
    }

    fn reach(
        &mut self,
        gateway: &str,
        sent: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        if let Some((echoes, body)) = self.planted.take() {
            let request_id = Some("conformance-1".to_owned());
            let request_id = request_id
                .filter(|_| !echoes)
                .or(Some(sent.request.request_id.clone()));
            return Ok(ReachAnswer { request_id, body });
        }
        let mut altered = sent.clone();
        for entry in &mut altered.request.sources {
            entry.existing_project = match self.fault {
                Some(Fault::PassesOverTheStatement) => false,
                Some(Fault::TakesADirectoryForAStatement) => entry.directory.is_some(),
                _ => entry.existing_project,
            };
        }
        let mut answer = self.inner.reach(gateway, &altered)?;
        let request = &sent.request;
        let bound = self.binds.get(gateway).cloned();
        let entries = request.sources.clone();
        if self.has(Fault::SpendsItsReachOnARefusal) && self.refusals > 0 {
            answer.body = answered(ReachOutcome::Denied);
        } else if matches!(answer.body, ReachBody::Refused { .. }) {
            self.refusals += 1;
            if self.has(Fault::MapsAheadOfRefusal(self.refusals)) {
                self.map(gateway, sent, &entries[..entries.len() - 1]);
            }
        }
        let denied = answer.body == answered(ReachOutcome::Denied);
        let Some((bind, handle)) = bound else {
            if self.has(Fault::MapsAheadOfBind) {
                self.waiting = Some(sent.clone());
            }
            return Ok(answer);
        };
        let listed = |entry: &ReachSource| bind.request.sources.contains(&entry.source);
        match self.fault {
            Some(Fault::MapsUnderAnotherHandle) if denied && request.handle != handle => {
                self.map(gateway, sent, &entries);
            }
            Some(Fault::MapsListedEntriesAlone) if denied && !entries.iter().all(listed) => {
                let entries: Vec<_> = entries.into_iter().filter(listed).collect();
                self.map(gateway, sent, &entries);
            }
            Some(Fault::MapsASecondReach) if denied => {
                let other = format!("{gateway}, again");
                self.bind(&other, &bind)?;
                self.map(&other, sent, &entries);
                let handle = self.binds[&other].1.clone();
                self.moved.insert(gateway.to_owned(), (other, handle));
            }
            Some(Fault::MapsOnVersion1) if bind.request.versions == [1] => {
                answer.body = answered(ReachOutcome::Denied);
            }
            Some(Fault::MapsWithoutTheWord)
                if !bind.request.operations.contains(&"reach".into()) =>
            {
                answer.body = answered(ReachOutcome::Denied);
            }
            _ => {}
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let mut sent = sent.clone();
        let gateway = self.route(gateway, &mut sent.request.handle);
        if self.has(Fault::PassesOverMembersOfAFind) {
            sent.extra.clear();
        }
        let limit = sent.request.limit as usize;
        let mut places = Vec::new();
        if self.has(Fault::FillsTheLimitBySource) {
            for source in &sent.request.sources {
                let mut one = sent.clone();
                one.request.sources = vec![source.clone()];
                if let FindBody::Found { results, .. } = self.inner.find(&gateway, &one)?.body {
                    places.extend(
                        results
                            .into_iter()
                            .map(|result| (result.source, result.key)),
                    );
                }
            }
            places.truncate(limit);
            sent.request.limit = 32;
        }
        let mut answer = self.inner.find(&gateway, &sent)?;
        if let FindBody::Found { results, sources } = &mut answer.body {
            if self.has(Fault::FillsTheLimitBySource) {
                results.retain(|r| places.contains(&(r.source.clone(), r.key.clone())));
            }
            if self.has(Fault::KeepsOneResultOfEachSource) {
                let mut kept = HashSet::new();
                results.retain(|result| kept.insert(result.source.clone()));
            }
            if self.has(Fault::NamesAnotherRevision) {
                results.iter_mut().for_each(|result| result.revision += 1);
            }
            if self.has(Fault::NamesTheFirstSource) {
                let first = &sent.request.sources[0];
                results
                    .iter_mut()
                    .for_each(|result| result.source.clone_from(first));
            }
            if self.has(Fault::ReportsOneCoverage) {
                let first = sources[0].coverage;
                let searched = sources
                    .iter_mut()
                    .filter(|r| r.coverage != Coverage::Denied);
                searched.for_each(|report| report.coverage = first);
            }
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut sent = sent.clone();
        let gateway = self.route(gateway, &mut sent.request.handle);
        if self.has(Fault::PassesOverMembersOfARead) {
            sent.extra.clear();
        }
        let mut answer = self.inner.read(&gateway, &sent)?;
        let ReadBody::Answered(outcome) = &mut answer.body else {
            return Ok(answer);
        };
        let unwritten = !self.stored.contains(&sent.request.key);
        if self.has(Fault::TellsAnUnwrittenKey) && *outcome == ReadOutcome::Denied && unwritten {
            *outcome = ReadOutcome::Missing;
        }
        if self.has(Fault::ReadsAcrossSources) && *outcome == ReadOutcome::Missing {
            for source in self.binds[&gateway].0.request.sources.clone() {
                let mut other = sent.clone();
                other.request.source = source;
                let theirs = self.inner.read(&gateway, &other)?;
                if matches!(theirs.body, ReadBody::Answered(ReadOutcome::Content { .. })) {
                    return Ok(theirs);
                }
            }
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
}
