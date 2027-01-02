//! Four shared acceptance cases, 1 (a ranking over the host's own records), 2 (a correction across two harnesses), 3 (a
//! replay beside fresh work) and 4 (recovery and rollback), as far as a case file states the provider's half of each. The
//! tests here hold six files to one planted fault each, and one of them to two. The file of
//! case 2's delayed search fails a provider that answers a Read of the pair held from ahead of the correction out of the
//! copy that a lagging source searches; it does not hold which revision a `stale` result names. The file of case 3's hidden
//! record fails a provider whose hidden record takes a place of the limit. The four files of cases 1 and 4 have their
//! faults on the variants from `AnswersLate` on, and the loader's part of a pause has a test of its own.

mod own_cases;

use std::collections::{HashMap, HashSet};

use portable_conformance::{
    Case, CaseResult, Opened, Provider, ProviderError, ScriptedProvider, Sent, Statement,
    StoreState, Stored, fixtures_dir, fixtures_version_2_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindRequest, Coverage, FindAnswer, FindBody, FindRequest, Freshness, ReadAnswer,
    ReadBody, ReadOutcome, ReadRequest, WriteAnswer, WriteBody, WriteForm, WriteOutcome,
    WriteRequest,
};
use serde_json::{Value, json};

/// One planted fault of the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// A Read is answered from the copy that a lagging source searches: once a store state has put a source behind, a
    /// pair that was read ahead of it answers the same content again where the records answer `changed`.
    ReadsItsCopy,
    /// A hidden record is ranked and cut with the rest and taken out behind the limit: the provider is told of no hide,
    /// and each result of a hidden key is taken out of its Find and each Read of one answered `missing`.
    TakesAPlaceAtTheCut,
    /// A Find that met a paused store is worked once the store answers again, and its answer goes out under its own
    /// request id in the place of the next Find's.
    AnswersLate,
    /// A Find that met a paused store reports each source `complete` and `current` at its deadline.
    CompleteAtItsDeadline,
    /// No receipt is kept of a `write` that is answered `unavailable`: it takes its effect under another `write_id`, so
    /// the same one sent again writes a second time.
    WritesTwice,
    /// The receipt stands ahead of the effect: a `retire` that met a paused store is dropped, and sent again it is
    /// answered `written` with the pair it sent and retires nothing.
    ReceiptAheadOfTheEffect,
    /// A memory that one principal keeps for itself is stored as the workspace's.
    ServesAnothersOwn,
}

/// The scripted provider with at most one planted fault.
struct Planted {
    inner: ScriptedProvider,
    fault: Option<Fault>,
    behind: bool,
    /// The keys that the case hid, where `TakesAPlaceAtTheCut` keeps the hides from the provider.
    hidden: HashSet<String>,
    /// The content that each pair was read with ahead of the lag.
    copied: HashMap<(String, u64), ReadOutcome>,
    paused: bool,
    /// The Find that met the pause, with its gateway, and what it is answered behind the release.
    held: Option<(String, Sent<FindRequest>)>,
    late: Option<FindAnswer>,
    /// The `write_id` of each `write` that was dropped at the pause.
    dropped: HashSet<String>,
}

impl Provider for Planted {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.behind = false;
        self.hidden.clear();
        self.copied.clear();
        (self.paused, self.held, self.late) = (false, None, None);
        self.dropped.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        if let Statement::Hide { key, .. } = statement
            && self.fault == Some(Fault::TakesAPlaceAtTheCut)
        {
            self.hidden.insert(key.clone());
            return Ok(None);
        }
        if let Statement::Put { workspace, memory } = statement
            && self.fault == Some(Fault::ServesAnothersOwn)
        {
            let (workspace, mut memory) = (workspace.clone(), memory.clone());
            memory.own = false;
            return self.inner.seed(&Statement::Put { workspace, memory });
        }
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.behind |= matches!(state, StoreState::Behind { .. });
        self.paused = *state == StoreState::Paused;
        self.inner.set_store(state)?;
        if let Some((gateway, held)) = self.held.take().filter(|_| !self.paused) {
            self.late = Some(self.inner.find(&gateway, &held)?);
        }
        Ok(())
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.inner.bind(gateway, request)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        if let Some(late) = self.late.take() {
            return Ok(late);
        }
        let mut answer = self.inner.find(gateway, sent)?;
        if self.paused && self.fault == Some(Fault::AnswersLate) {
            self.held = Some((gateway.to_owned(), sent.clone()));
        }
        if let FindBody::Found { results, sources } = &mut answer.body {
            results.retain(|result| !self.hidden.contains(&result.key));
            if self.paused && self.fault == Some(Fault::CompleteAtItsDeadline) {
                let freshness = Freshness::Current;
                let reports = sources.iter_mut();
                reports.for_each(|report| report.coverage = Coverage::Complete { freshness });
            }
        }
        Ok(answer)
    }

    fn write(
        &mut self,
        gateway: &str,
        sent: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let mut sent = sent.clone();
        let request_id = Some(sent.request.request_id.clone());
        let dropped = self.dropped.contains(&sent.request.write_id);
        match (self.fault, &sent.request.form) {
            (Some(Fault::WritesTwice), _) if self.paused => {
                sent.request.write_id.push_str("-unkept");
            }
            (Some(Fault::ReceiptAheadOfTheEffect), WriteForm::Retire(retire)) => {
                let (key, revision) = (retire.key.clone(), retire.revision);
                let written = WriteOutcome::Written { key, revision };
                let outcome = match self.paused {
                    true => WriteOutcome::Unavailable,
                    false if dropped => written,
                    false => return self.inner.write(gateway, &sent),
                };
                self.dropped.insert(sent.request.write_id);
                let body = WriteBody::Answered(outcome);
                return Ok(WriteAnswer { request_id, body });
            }
            _ => {}
        }
        self.inner.write(gateway, &sent)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut answer = self.inner.read(gateway, sent)?;
        if self.hidden.contains(&sent.request.key) {
            answer.body = ReadBody::Answered(ReadOutcome::Missing);
        }
        let pair = (sent.request.key.clone(), sent.request.revision);
        match &answer.body {
            ReadBody::Answered(content @ ReadOutcome::Content { .. }) if !self.behind => {
                self.copied.insert(pair, content.clone());
            }
            ReadBody::Answered(ReadOutcome::Changed { .. })
                if self.behind && self.fault == Some(Fault::ReadsItsCopy) =>
            {
                if let Some(content) = self.copied.get(&pair) {
                    answer.body = ReadBody::Answered(content.clone());
                }
            }
            _ => {}
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
}

/// The result of the release's case whose name opens with `name`, on the scripted provider with this fault or with none.
fn result(name: &str, fault: Option<Fault>) -> CaseResult {
    let cases = load_cases(&fixtures_dir()).expect("the cases load");
    planted(&cases, name, ScriptedProvider::new(), fault)
}

/// The result of the one of `cases` whose name opens with `name`, on `inner` with this fault or with none.
fn planted(
    cases: &[Case],
    name: &str,
    inner: ScriptedProvider,
    fault: Option<Fault>,
) -> CaseResult {
    let case = (cases.iter())
        .find(|case| case.name.starts_with(name))
        .expect("the case");
    let mut provider = Planted {
        inner,
        fault,
        behind: false,
        hidden: HashSet::new(),
        copied: HashMap::new(),
        paused: false,
        held: None,
        late: None,
        dropped: HashSet::new(),
    };
    run(&mut provider, std::slice::from_ref(case), "shared-cases")
        .cases
        .remove(0)
        .result
}

/// The file sends the Read behind three Finds that answer `stale`, at step 13 from 0, and passes on the same wrapper
/// with no fault.
#[test]
fn the_delayed_search_fails_a_provider_that_reads_its_copy_at_the_read_behind_the_stale_finds() {
    let name = "shared case 2, a delayed search:";
    assert_eq!(result(name, None), CaseResult::Pass);
    let planted = result(name, Some(Fault::ReadsItsCopy));
    assert!(
        matches!(&planted, CaseResult::Fail { step: Some(13), reason }
            if reason.contains("the content's revision is not the memory's latest")),
        "{planted:?}"
    );
}

/// The file's last Find, behind the hide and the restart, asks for one result, at step 16 from 0: the memory beside the
/// hidden record, which is the earlier write of the two and holds the query's term as often, so the provider's own ranking
/// puts the hidden record in that one place. Each Find ahead of it asks for five, which leaves room for both.
#[test]
fn the_hidden_record_s_file_fails_a_provider_whose_hidden_record_takes_a_place_at_the_cut() {
    let name = "shared case 3, a fresh run behind a hide of the record:";
    assert_eq!(result(name, None), CaseResult::Pass);
    let planted = result(name, Some(Fault::TakesAPlaceAtTheCut));
    assert!(
        matches!(&planted, CaseResult::Fail { step: Some(16), reason }
            if reason.contains("the answer holds 0 results, not 1")),
        "{planted:?}"
    );
}

/// Each file of cases 1 and 4 passes on the wrapper with no fault and fails one wrong provider at the step that holds
/// it, counted from 0. The timeout's file fails two: at its paused Find one that reports `complete` at its deadline, and
/// at the first Find behind the release one whose late reply goes out in that Find's place. A provider that writes
/// twice is found by the Find behind both resends, which holds a record that no answer named. The rows name each file
/// of version 2 that this test holds in the place of `version_2.rs`.
#[test]
fn the_files_of_cases_1_and_4_fail_each_wrong_provider_at_the_step_that_holds_it() {
    let dir = fixtures_version_2_dir();
    let case_of = |file: &str| {
        let text = std::fs::read(dir.join(file).with_extension("json")).expect("the file reads");
        [serde_json::from_slice::<Case>(&text).expect("the file decodes")]
    };
    let unreached = "does not reach by the result's source";
    let [timeout, twice, deleted, ranked] = [
        "shared-case-4-timeout-and-late-reply",
        "shared-case-4-write-of-unknown-outcome",
        "shared-case-4-deletion-stays-absent",
        "shared-case-1-ranking-over-host-records",
    ];
    let faults = [
        (timeout, Fault::CompleteAtItsDeadline, 7, "the reports are"),
        (timeout, Fault::AnswersLate, 10, "the answer's request id"),
        (twice, Fault::WritesTwice, 8, "a key no put of the case"),
        (deleted, Fault::ReceiptAheadOfTheEffect, 10, unreached),
        (ranked, Fault::ServesAnothersOwn, 9, unreached),
    ];
    let serving = || ScriptedProvider::both_versions().with_write();
    for (file, fault, step, said) in faults {
        let passed = planted(&case_of(file), "", serving(), None);
        assert_eq!(passed, CaseResult::Pass, "{file}");
        let failed = planted(&case_of(file), "", serving(), Some(fault));
        assert!(
            matches!(&failed, CaseResult::Fail { step: Some(at), reason }
                if *at == step && reason.contains(said)),
            "{fault:?}: {failed:?}"
        );
    }
    let files = std::fs::read_dir(&dir).expect("the directory lists");
    let files = files.map(|entry| entry.expect("an entry").path());
    let mine = Some(own_cases::Holder::SharedCases);
    let held: HashSet<_> = files
        .filter(|file| own_cases::holder(file) == mine)
        .collect();
    let rows = faults.map(|row| dir.join(row.0).with_extension("json"));
    assert_eq!(held, rows.into(), "a file with no row");
}

/// The steps of the loader's test, each behind the word that it is written with there: on the gateway `g`, but for the
/// two Binds and the resend on `h`.
const STEPS: &str = r#"
bind {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [2], "sources": ["memory", "host_references"], "operations": ["find", "read", "write", "capture", "infer"], "expect": {"bound": {}}}}
other {"bind": {"gateway": "h", "workspace": "a", "principal": "q", "host_session": "s", "versions": [2], "sources": ["memory"], "operations": ["find", "read", "write"], "expect": {"bound": {}}}}
same {"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "t", "versions": [2], "sources": ["memory"], "operations": ["find", "read", "write"], "expect": {"bound": {}}}}
lost {"find": {"gateway": "g", "query": "delta", "sources": ["memory"], "limit": 5, "deadline_ms": 50, "expect": {"count": 0, "sources": [{"source": "memory", "outcome": "unavailable"}]}}}
found {"find": {"gateway": "g", "query": "delta", "sources": ["memory"], "limit": 5, "deadline_ms": 50, "expect": {"count": 1}}}
records {"find": {"gateway": "g", "query": "delta", "sources": ["host_records"], "limit": 5, "deadline_ms": 50, "expect": {"count": 0}}}
candidates {"find": {"gateway": "g", "query": "delta", "sources": ["memory"], "limit": 5, "deadline_ms": 50, "candidates": [], "expect": {"count": 0}}}
wordless {"find": {"gateway": "g", "query": "", "sources": ["memory"], "limit": 5, "deadline_ms": 50, "expect": {"count": 0}}}
read {"read": {"gateway": "g", "source": "memory", "key": "unwritten", "deadline_ms": 50, "expect": {"outcome": "unavailable"}}}
held {"write": {"gateway": "g", "source": "memory", "write_id": "a-first-lamp", "deadline_ms": 50, "form": {"put": {"content": {"category": "DECISION", "summary": "delta", "rationale": "r"}}}, "name": "held", "expect": "unavailable"}}
own {"write": {"gateway": "g", "source": "memory", "write_id": "a-first-lamp", "deadline_ms": 50, "form": {"put": {"content": {"category": "DECISION", "summary": "delta", "rationale": "r"}}}, "handle_of": "g", "name": "held", "expect": "unavailable"}}
second {"write": {"gateway": "g", "source": "memory", "write_id": "a-second-lamp", "deadline_ms": 50, "form": {"put": {"content": {"category": "DECISION", "summary": "delta", "rationale": "r"}}}, "name": "more", "expect": "unavailable"}}
unnamed {"write": {"gateway": "g", "source": "memory", "write_id": "a-first-lamp", "deadline_ms": 50, "form": {"put": {"content": {"category": "DECISION", "summary": "delta", "rationale": "r"}}}, "expect": "unavailable"}}
refer {"write": {"gateway": "g", "source": "host_references", "write_id": "a-first-lamp", "deadline_ms": 50, "form": {"refer": {"key": "doc-1", "revision": 7, "order": 1, "fields": ["delta"]}}, "name": "held", "expect": "unavailable"}}
put {"write": {"gateway": "g", "source": "memory", "write_id": "a-first-lamp", "deadline_ms": 50, "form": {"put": {"content": {"category": "DECISION", "summary": "delta", "rationale": "r"}}}, "name": "held", "expect": {"written": {"memory": "new"}}}}
again {"write": {"gateway": "g", "again": "held", "expect": {"written": {"memory": "new"}}}}
elsewhere {"write": {"gateway": "h", "again": "held", "expect": {"written": {"memory": "new"}}}}
denied {"write": {"gateway": "g", "again": "held", "expect": "denied"}}
statement {"put": {"memory": "m", "workspace": "a", "category": "DECISION", "summary": "delta", "rationale": "r", "writer": "assistant", "lineage": "m"}}
offer {"capture": {"gateway": "g", "deadline_ms": 50, "form": {"offer": {"parts": [{"id": "a-kite", "by": "user", "said_at_ms": 7, "text": "delta is a kite"}]}}, "expect": "accepted"}}
piece {"capture": {"gateway": "g", "deadline_ms": 50, "form": {"work": {"piece": "kite"}}, "expect": "work"}}
work {"capture": {"gateway": "g", "deadline_ms": 50, "form": {"work": {}}, "expect": "work"}}
taken {"capture": {"gateway": "g", "deadline_ms": 50, "form": {"result": {"piece": "kite", "answer": [{"id": "a-kite", "quote": "delta is a kite", "speaker": "user"}]}}, "expect": "taken"}}
"#;

/// The loader takes a pause that a later step lets go, with a Find, a Read and a named `write` between and the `write`
/// sent again behind the release, also on another binding of its principal where the first send named its own handle, and
/// a pause behind a lease that a `result` ended. It refuses each case that differs in the one way named: a case that ends
/// paused, a release with nothing paused, a second pause, a pause of a lost store or under a lease, named or not, each
/// other step at a paused store, a call there on a gateway that was bound ahead of a restart, a Find there of the host's
/// records, with candidates, with no term or that expects a result, a second `write` there, one with no name and one
/// of `host_references`, and a `write` that met the pause and is not sent again first, or is sent again as `denied` or
/// for another principal. Each row of the pause's own rule is held to that rule's words.
#[test]
fn the_loader_takes_a_pause_that_is_let_go_and_refuses_each_that_no_answer_can_meet() {
    let steps = || STEPS.lines().filter_map(|line| line.split_once(' '));
    let step = |word: &str| match steps().find(|(name, _)| *name == word) {
        Some((_, step)) => serde_json::from_str::<Value>(step).expect("a step"),
        None => json!({ "store": word }),
    };
    let check = |steps: &str| {
        let mut all = vec![json!({"workspace": {"name": "a"}})];
        all.extend(steps.split(' ').map(step));
        let case = json!({"name": "a pause", "steps": all});
        serde_json::from_value::<Case>(case)
            .expect("a case")
            .check()
    };
    for taken in [
        "bind paused lost read held resumed again",
        "bind same paused own resumed elsewhere",
        "bind offer piece taken paused lost resumed",
    ] {
        assert_eq!(check(taken), Ok(()), "{taken}");
    }
    let (sent, leased) = ("a paused store is sent", "a lease's time runs on");
    let refused = [
        ("bind paused lost", "ends at a paused store"),
        ("bind resumed", "a paused one resumed"),
        ("bind paused paused resumed", sent),
        ("bind unavailable paused", "a store that answers is paused"),
        ("bind offer piece paused lost resumed", leased),
        ("bind offer work paused lost resumed", leased),
        ("bind paused restarted", sent),
        ("bind restarted paused lost resumed", sent),
        ("bind restarted paused read resumed", sent),
        ("bind paused statement resumed", sent),
        ("bind paused other resumed", sent),
        ("bind paused put resumed", sent),
        ("bind paused records resumed", sent),
        ("bind paused candidates resumed", sent),
        ("bind paused wordless resumed", sent),
        ("bind paused unnamed resumed", sent),
        ("bind paused refer resumed", sent),
        ("bind paused held second resumed", sent),
        ("bind paused found resumed", "finds no memory"),
        ("bind paused held resumed", "leaves open"),
        ("bind paused held resumed lost again", "behind the release"),
        ("bind paused held resumed denied", "is Denied"),
        (
            "bind other paused held resumed elsewhere",
            "is then `written`",
        ),
    ];
    for (steps, said) in refused {
        let reason = check(steps).expect_err("no answer meets it");
        assert!(reason.contains(said), "{steps}: {reason}");
    }
}
